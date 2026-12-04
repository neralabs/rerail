//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `consolidate_ranks_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc902bb42fef93fa(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: R<2>;
	let mut v52: R<1>;
	let mut v54: R<2>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v62: u64;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v69: R<1>;
	let mut v72: R<2>;
	let mut v76: R<2>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v87: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v94: R<2>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	'b3: {
		v3 = k;
		v10 = fla(cx.fp as u64 + 7424, 208);
		v11 = fla(cx.fp as u64 + 14080, 208);
		i639179d85ab46c6b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, a0, a1, a2, true);
		v13 = fla(cx.fp as u64 + 58880, 208);
		cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 58880), iota(0), 208), &v3, 208);
		cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v3, 208);
		v16 = fla(cx.fp as u64 + 20736, 64);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, a0, splat(v18 as u32));
		v20 = fla(cx.fp as u64 + 7628, 208);
		v21 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v22 = fla(cx.fp as u64 + 22784, 64);
		v23 = (l64(v19)[first(&v3)] as u64);
		v25 = eq64(v19, splat64(v23 as u64));
		v26 = bic_r(v3, v25);
		v27 = any(&v26);
		if v27 {
			iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, v19, v21);
			v30 = fla(cx.fp as u64 + 42496, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v3, 64);
			break 'b3;
		} else {
			i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, v23, v21);
			v34 = fla(cx.fp as u64 + 42496, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v3, 64);
			break 'b3;
		}
	}
	'b8: {
		cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v3, 64);
		v38 = (((v17 as u64)) as *const u32).read_unaligned();
		v39 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v3, a0, splat(v38 as u32));
		v40 = fla(cx.fp as u64 + 39424, 64);
		cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v3, 64);
		v42 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
		v44 = lda_u32(add64(v42, splat64(8u64 as u64)), v3);
		v46 = cne_r(v44, splat(0u32 as u32));
		v47 = bic_r(v3, v46);
		v48 = any(&v47);
		if v48 {
			'b9: {
				v50 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
				v52 = lda_u32(add64(v50, splat64(20u64 as u64)), v47);
				cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v47, 64);
				v54 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
				v56 = lda_u32(add64(v54, splat64(0u64 as u64)), v47);
				v58 = cgt_r(v52, v56);
				v59 = bic_r(v47, v58);
				v60 = bsl_r(v59, v56, v52);
				v61 = fla(cx.fp as u64 + 25088, 216);
				v62 = (l64(v10)[first(&v47)] as u64);
				v64 = eq64(v10, splat64(v62 as u64));
				v65 = bic_r(v47, v64);
				v66 = any(&v65);
				if v66 {
					i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v47, v10);
					v72 = fla(cx.fp as u64 + 54784, 216);
					cpy(at((cx.fp as u64 + 25088), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v47, 216);
					break 'b9;
				} else {
					i3fac0fbcf16674f2(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v47, v62);
					v76 = fla(cx.fp as u64 + 54784, 216);
					cpy(at((cx.fp as u64 + 25088), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v47, 216);
					break 'b9;
				}
			}
			'b12: {
				v79 = ld_u32(((cx.fp as u64 + 25088)) as *const u8, iota(0), 216);
				v80 = fla(cx.fp as u64 + 32000, 216);
				if v66 {
					i49eab3b52e810efc(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v47, v10);
					v83 = fla(cx.fp as u64 + 54784, 216);
					cpy(at((cx.fp as u64 + 32000), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v47, 216);
					break 'b12;
				} else {
					i3fac0fbcf16674f2(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v47, v62);
					v87 = fla(cx.fp as u64 + 54784, 216);
					cpy(at((cx.fp as u64 + 32000), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v47, 216);
					break 'b12;
				}
			}
			v91 = ld_u32(((cx.fp as u64 + 32000).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v92 = add_r(v79, v91);
			cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v47, 64);
			v94 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
			v96 = lda_u32(add64(v94, splat64(4u64 as u64)), v47);
			v97 = mul_r(v92, v96);
			v99 = cgt_r(v60, v97);
			v100 = bic_r(v47, v99);
			v102 = bsl_r(v47, bsl_r(v100, v97, v60), splat(0u32 as u32));
			v69 = v102;
			break 'b8;
		} else {
			v69 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v69;
}

/// `wave_head_scan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idcee41cb7ae0553f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v101: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v138: R<1>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v148: R<1>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	v6 = k;
	v36 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v56 = cne_r(a27, splat(0u32 as u32));
		v57 = and_r(v6, v56);
		v58 = bic_r(v6, v57);
		v59 = any(&v58);
		if v59 {
			'b9: {
				v63 = lda_u32(a3, v58);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = any(&v66);
				if v67 {
					v70 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v66, 176);
					v72 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(v72, v75, splat(0u32 as u32));
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v86 = any(&v82);
					if v86 {
						v91 = lda_u32(add64(a3, splat64(8u64 as u64)), v82);
						v93 = clt_r(v83, v91);
						v94 = and_r(v82, v93);
						v95 = any(&v94);
						if v95 {
							'b17: {
								v101 = mul_r(v83, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v104 = add64(splat64(a4 as u64), v103);
								v105 = add64(splat64(a5 as u64), v103);
								v106 = lda_u32(a3, v94);
								v111 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(32u32 as u32), v106), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v94);
								v112 = cne_r(v111, splat(0u32 as u32));
								v113 = v112;
								v114 = and_r(v94, v113);
								v115 = any(&v114);
								if v115 {
									v119 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v114, v101), 4);
									v120 = cne_r(v119, splat(0u32 as u32));
									v121 = v120;
									v122 = bic_r(v114, v121);
									v124 = ld_u32(base_on(&v122, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v122, v101), 4);
									v127 = bsl_r(v114, orr_r(v120, cne_r(v124, splat(0u32 as u32))), v84);
									v129 = bsl_r(v114, ceq_r(v127, R([vdupq_n_u32(0); 1])), v112);
									(v132, v133) = (v129, v127);
									break 'b17;
								} else {
									(v132, v133) = (v112, v84);
									break 'b17;
								}
							}
							'b20: {
								v134 = v132;
								v135 = and_r(v94, v134);
								v136 = any(&v135);
								if v136 {
									v138 = lda_u32(a3, v135);
									v142 = add64(v104, mul64(cat_w(add_r(splat(160u32 as u32), v138), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v143 = lda_u32(v142, v135);
									sta_u32(v142, v135, add_r(v143, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v148 = bic_r(v94, v134);
								if v136 {
									v150 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v135, 176);
									v152 = bsl_r(v135, splat(1u32 as u32), v85);
									v155 = v152;
									break 'b23;
								} else {
									v155 = v85;
									break 'b23;
								}
							}
							v156 = bsl_r(v148, splat(0u32 as u32), v155);
							v157 = (l64(v104)[first(&v94)] as u64);
							v158 = (words1(v156)[first(&v94)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
							v160 = bic_r(v94, v57);
							v161 = any(&v160);
							if v161 {
								v164 = bsl_r(v160, add_r(v83, splat(1u32 as u32)), v83);
								(v82, v83, v84, v85) = (v160, v164, v133, v156);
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
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		if8e255a6dbf0409e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `house_hash_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idcfb3eb64252d0f6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v8: u32;
	let mut v9: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	v3 = k;
	v8 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v9 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v3, a0, splat(v8 as u32));
	v10 = (((a2 as u64)) as *const u64).read_unaligned();
	v12 = add64(v9, splat64(((v10 as u64)) as u64));
	v14 = lda_u32(add64(v12, splat64(336u64 as u64)), v3);
	v16 = lda_u32(add64(v12, splat64(332u64 as u64)), v3);
	v18 = clt_r(v14, v16);
	v19 = bic_r(v3, v18);
	return bsl_r(v19, v16, v14);
}

/// `clif_f16_start_stated`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd06028fe1e47b34(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v8: R<1>;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: u32;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v43: R<2>;
	let mut v44: u64;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v70: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v68: bool;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v121: R<1>;
	'b5: {
		v8 = k;
		v23 = R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32)))));
		v24 = i6d588046934a5d80(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v8, a0, a1, a2, v23);
		v25 = mul_r(v23, splat(8u32 as u32));
		v26 = sub_r(a3, v25);
		v28 = ceq_r(v26, splat(0u32 as u32));
		v29 = and_r(v8, v28);
		v30 = lo::<1, 2>(v24);
		v31 = bic_r(v8, v29);
		v32 = any(&v31);
		if v32 {
			'b8: {
				v34 = ic563ab86ad1ba2d8(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v31, a0, a1, a2, 1u32);
				if ((v34 == 1u32)) {
					'b9: {
						v41 = i9db702c17d04c86a(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v31, a0, a1, a2, 2u32, R(core::array::from_fn(|r| vshlq_u32(v25.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
						v43 = i9e9dcfc9885bd09f(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v31, a0, v41, and_r(v25, splat(1023u32 as u32)), 8u32);
						v44 = (!0u64);
						v48 = shrv64(splat64(v44 as u64), and_r(lo::<1, 2>(cat_w(mul_r(sub_r(splat(7u32 as u32), v26), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
						v50 = and_r(v48, splat64(((!255u64)) as u64));
						v51 = and_r(v43, v50);
						v52 = mvn_r(v51);
						v60 = eq64(and_r(and_r(mvn_r(orr_r(add64(and_r(v52, splat64(9187201950435737471u64 as u64)), splat64(9187201950435737471u64 as u64)), v52)), splat64(9259542123273814144u64 as u64)), v50), splat64(0u64 as u64));
						v61 = and_r(v31, v60);
						v62 = any(&v61);
						if v62 {
							v70 = and_r(v51, splat64(71777214294589695u64 as u64));
							v74 = bsl_w(v61, add64(v70, and_r(shr64(v51, (8u64 as u32) % 64), splat64(71777214294589695u64 as u64))), v51);
							v75 = and_r(v74, splat64(281470681808895u64 as u64));
							v79 = bsl_w(v61, add64(v75, and_r(shr64(v74, (16u64 as u32) % 64), splat64(281470681808895u64 as u64))), v51);
							v80 = and_r(v79, splat64(4294967295u64 as u64));
							v86 = bsl_r(v61, (lo::<1, 2>(add64(v24, bsl_w(v61, add64(v80, shr64(v79, (32u64 as u32) % 64)), v51)))), v30);
							v87 = orr_r(v29, v61);
							(v90, v91) = (v87, v86);
							break 'b9;
						} else {
							(v90, v91) = (v29, v30);
							break 'b9;
						}
					}
					v92 = bic_r(v31, v90);
					(v65, v66, v67) = (v92, v90, v91);
					break 'b8;
				} else {
					(v65, v66, v67) = (v31, v29, v30);
					break 'b8;
				}
			}
			v68 = any(&v65);
			if v68 {
				v94 = add_r(v25, splat(1u32 as u32));
				(v97, v98, v99) = (v65, v94, v24);
				'l12: loop {
					'b17: {
						v100 = any(&v97);
						if v100 {
							v108 = cle_r(v98, a3);
							v109 = and_r(v97, v108);
							v110 = any(&v109);
							if v110 {
								v113 = i149a0c3e68f84eb6(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v109, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), 1u32, v98);
								v115 = bsl_w(v109, add64(v99, v113), v99);
								v116 = bic_r(v109, v66);
								v117 = any(&v116);
								if v117 {
									v121 = bsl_r(v116, add_r(v98, splat(1u32 as u32)), v98);
									(v97, v98, v99) = (v116, v121, v115);
									continue 'l12;
								} else {
									v102 = v115;
									break 'b17;
								}
							} else {
								v102 = v99;
								break 'b17;
							}
						} else {
							v102 = v99;
							break 'b17;
						}
					}
					v103 = bic_r(v65, v66);
					v105 = bsl_r(v103, (lo::<1, 2>(v102)), v67);
					v38 = v105;
					break 'b5;
				}
			} else {
				v38 = v67;
				break 'b5;
			}
		} else {
			v38 = v30;
			break 'b5;
		}
	}
	return v38;
}

/// `enc_word`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd269bb5e2a2fefc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u64, a4: R<1>, a5: R<1>, a6: R<1>) -> R<2> {
	let mut v7: R<1>;
	let mut v16: u32;
	let mut v22: i64;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v40: u64;
	let mut v42: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v80: R<2>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v95: R<1>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v123: bool;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v209: R<2>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v125: R<2>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v219: R<1>;
	let mut v220: R<2>;
	let mut v222: R<2>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v228: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v231: R<1>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v126: R<2>;
	let mut v127: R<1>;
	let mut v243: bool;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v154: R<2>;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v245: R<2>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v169: R<2>;
	let mut v171: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<2>;
	let mut v178: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v187: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v195: R<2>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: bool;
	let mut v246: R<1>;
	let mut v247: R<2>;
	let mut v248: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v319: R<1>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v200: R<1>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v266: R<2>;
	let mut v269: R<2>;
	let mut v326: R<2>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v329: R<1>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v271: R<2>;
	let mut v273: R<2>;
	let mut v275: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<2>;
	let mut v282: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v291: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v299: R<2>;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v338: bool;
	let mut v332: R<1>;
	let mut v333: bool;
	let mut v746: R<1>;
	let mut v747: R<1>;
	let mut v748: bool;
	let mut v304: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: bool;
	let mut v752: u64;
	let mut v756: R<2>;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v760: bool;
	let mut v763: R<1>;
	let mut v764: R<2>;
	let mut v350: R<1>;
	let mut v353: R<1>;
	let mut v356: R<2>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v340: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v552: R<1>;
	let mut v553: R<2>;
	let mut v555: R<2>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v561: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v564: R<2>;
	let mut v769: R<2>;
	let mut v770: R<2>;
	let mut v772: R<1>;
	let mut v773: R<2>;
	let mut v775: R<2>;
	let mut v778: R<1>;
	let mut v779: R<1>;
	let mut v781: R<1>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v792: R<2>;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v784: R<1>;
	let mut v785: R<2>;
	let mut v786: R<2>;
	let mut v765: R<1>;
	let mut v766: R<2>;
	let mut v379: bool;
	let mut v588: bool;
	let mut v565: R<2>;
	let mut v571: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: R<2>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: bool;
	let mut v795: bool;
	let mut v787: R<1>;
	let mut v788: bool;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: bool;
	let mut v381: R<2>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v593: bool;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v644: bool;
	let mut v803: R<1>;
	let mut v804: R<1>;
	let mut v805: bool;
	let mut v797: R<2>;
	let mut v852: R<2>;
	let mut v853: R<2>;
	let mut v855: R<1>;
	let mut v856: R<2>;
	let mut v858: R<2>;
	let mut v861: R<1>;
	let mut v862: R<1>;
	let mut v864: R<1>;
	let mut v867: R<1>;
	let mut v868: R<1>;
	let mut v869: R<2>;
	let mut v870: R<2>;
	let mut v871: R<2>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: bool;
	let mut v382: R<2>;
	let mut v383: R<1>;
	let mut v597: R<2>;
	let mut v599: R<1>;
	let mut v602: R<2>;
	let mut v603: R<2>;
	let mut v605: R<2>;
	let mut v607: R<1>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v613: R<2>;
	let mut v614: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v623: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v631: R<2>;
	let mut v632: R<1>;
	let mut v633: bool;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v650: R<1>;
	let mut v653: R<1>;
	let mut v809: R<2>;
	let mut v813: R<2>;
	let mut v814: R<2>;
	let mut v816: R<2>;
	let mut v818: R<1>;
	let mut v822: R<1>;
	let mut v823: R<1>;
	let mut v824: R<2>;
	let mut v825: R<1>;
	let mut v827: R<1>;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v834: R<2>;
	let mut v839: R<2>;
	let mut v840: R<2>;
	let mut v842: R<2>;
	let mut v843: R<1>;
	let mut v844: bool;
	let mut v798: R<1>;
	let mut v799: R<2>;
	let mut v800: R<1>;
	let mut v872: bool;
	let mut v409: R<2>;
	let mut v410: R<1>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v419: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: bool;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v637: R<1>;
	let mut v654: R<1>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v660: R<1>;
	let mut v662: R<1>;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v672: R<2>;
	let mut v848: R<1>;
	let mut v879: R<1>;
	let mut v880: R<1>;
	let mut v881: bool;
	let mut v874: R<2>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: bool;
	let mut v673: bool;
	let mut v884: R<2>;
	let mut v885: R<2>;
	let mut v888: R<1>;
	let mut v889: R<1>;
	let mut v890: R<1>;
	let mut v875: R<2>;
	let mut v876: R<1>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v463: R<1>;
	let mut v466: R<1>;
	let mut v539: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v682: bool;
	let mut v675: R<2>;
	let mut v891: bool;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v472: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v694: R<2>;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v699: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v705: R<2>;
	let mut v706: R<2>;
	let mut v708: R<2>;
	let mut v711: R<2>;
	let mut v712: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v718: R<2>;
	let mut v719: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v728: R<2>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v736: R<2>;
	let mut v737: R<1>;
	let mut v738: bool;
	let mut v676: R<2>;
	let mut v677: R<1>;
	let mut v926: R<1>;
	let mut v927: R<1>;
	let mut v928: bool;
	let mut v490: bool;
	let mut v742: R<1>;
	let mut v932: R<1>;
	let mut v936: R<2>;
	let mut v939: R<1>;
	let mut v940: R<1>;
	let mut v941: R<1>;
	let mut v943: R<1>;
	let mut v944: R<1>;
	let mut v945: R<1>;
	let mut v893: R<1>;
	let mut v895: R<2>;
	let mut v896: R<2>;
	let mut v898: R<1>;
	let mut v902: R<1>;
	let mut v903: R<1>;
	let mut v904: R<2>;
	let mut v905: R<1>;
	let mut v907: R<1>;
	let mut v908: R<1>;
	let mut v909: R<1>;
	let mut v914: R<2>;
	let mut v919: R<2>;
	let mut v920: R<2>;
	let mut v922: R<2>;
	let mut v923: bool;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: bool;
	let mut v949: R<1>;
	let mut v499: R<2>;
	let mut v501: R<2>;
	let mut v504: R<2>;
	let mut v505: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<2>;
	let mut v512: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v521: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v529: R<2>;
	let mut v530: R<1>;
	let mut v531: bool;
	let mut v535: R<1>;
	'b5: {
		v7 = k;
		v16 = 0u32;
		v22 = 0i64;
		v25 = 0u64;
		v27 = R([vdupq_n_u32(0); 1]);
		v40 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		v42 = (((a3.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v44 = (((a3.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v46 = (((a0.wrapping_add(296u64) as u64)) as *const u32).read_unaligned();
		v48 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v49 = add_r(a2, splat(0u32 as u32));
		v52 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v49), 1);
		v53 = add_r(a2, splat(4u32 as u32));
		v56 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v53), 1);
		v57 = add_r(a2, splat(8u32 as u32));
		v60 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v57), 1);
		v61 = add_r(a2, splat(12u32 as u32));
		v64 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v61), 1);
		v65 = add_r(a2, splat(16u32 as u32));
		v68 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v65), 1);
		v69 = add_r(a2, splat(24u32 as u32));
		v72 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v69), 1);
		v73 = add_r(a2, splat(32u32 as u32));
		v76 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v73), 1);
		v77 = add_r(a2, splat(40u32 as u32));
		v80 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v77), 1);
		v81 = ceq_r(v52, splat(1u32 as u32));
		v82 = ceq_r(v52, splat(3u32 as u32));
		v84 = orr_r(v81, v82);
		v85 = and_r(v7, v84);
		v86 = any(&v85);
		if v86 {
			v89 = ceq_r(v56, splat(0u32 as u32));
			v90 = and_r(v85, v89);
			v91 = bic_r(v85, v90);
			v92 = any(&v91);
			if v92 {
				v102 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
				v103 = cat_w(v56, R([vdupq_n_u32(0); 1]));
				v105 = lo::<1, 2>(bsl_w(v91, { let w0 = l64(v102); let w1 = l64(v103); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
				v106 = add64(v102, splat64(63u64 as u64));
				v108 = add64(bsl_w(v91, { let w0 = l64(v106); let w1 = l64(v103); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
				v111 = lt64(v108, cat_w(v60, R([vdupq_n_u32(0); 1])));
				v112 = bic_r(v91, v111);
				v114 = bsl_r(v112, v60, (lo::<1, 2>(v108)));
				(v117, v118, v119, v120, v121, v122) = (v91, v105, splat64(v22 as u64), splat64(v25 as u64), splat64(v25 as u64), splat64(0u64 as u64));
				'l6: loop {
					'b16: {
						v123 = any(&v117);
						if v123 {
							v130 = clt_r(v118, v114);
							v131 = and_r(v117, v130);
							v132 = any(&v131);
							if v132 {
								'b25: {
									v135 = i345519a93bfb1636(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v131, a0, a3, v118);
									v136 = v135;
									v138 = sub64(v136, v72);
									v139 = v82;
									v140 = and_r(v131, v139);
									v141 = any(&v140);
									if v141 {
										v144 = cat_w(v118, R([vdupq_n_u32(0); 1]));
										v147 = mul64(v144, cat_w((lo::<1, 2>(v76)), R([vdupq_n_u32(0); 1])));
										v148 = cat_w(v118, R([vdupq_n_u32(0); 1]));
										v154 = shl64(mul64(v148, sar64(v76, ((32i64 as i64) as u32) % 64)), (16u64 as u32) % 64);
										v158 = bsl_w(v140, add64(v154, shr64(v147, (16u64 as u32) % 64)), v119);
										v160 = sub64(v138, v158);
										v163 = bsl_w(v140, sub64(v160, v80), v138);
										(v166, v167) = (v163, v158);
										break 'b25;
									} else {
										(v166, v167) = (v138, v119);
										break 'b25;
									}
								}
								v169 = mul64(cat_w(v118, R([vdupq_n_u32(0); 1])), v103);
								v171 = ge64(v169, add64(v102, splat64(64u64 as u64)));
								v175 = orr_r(v171, ge64(v102, add64(v169, v103)));
								v176 = and_r(v131, v175);
								v177 = bsl_w(v176, splat64(0u64 as u64), v120);
								v178 = bic_r(v131, v176);
								v180 = ge64(v169, v102);
								v181 = and_r(v178, v180);
								v182 = bic_r(v178, v180);
								v187 = bsl_w(v181, shlv64(v166, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v169, v102))), R([vdupq_n_u32(0); 1]))), splat(63))), v121);
								v192 = bsl_w(v182, shrv64(v166, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v102, v169))), R([vdupq_n_u32(0); 1]))), splat(63))), v187);
								v193 = bsl_w(v178, v192, v177);
								v195 = bsl_w(v131, orr_r(v122, v193), v122);
								v196 = bic_r(v131, v90);
								v197 = any(&v196);
								if v197 {
									v200 = bsl_r(v196, add_r(v118, splat(1u32 as u32)), v118);
									(v117, v118, v119, v120, v121, v122) = (v196, v200, v167, v193, v192, v195);
									continue 'l6;
								} else {
									v125 = v195;
									break 'b16;
								}
							} else {
								v125 = v122;
								break 'b16;
							}
						} else {
							v125 = v122;
							break 'b16;
						}
					}
					v126 = bsl_w(v91, v125, splat64(0u64 as u64));
					v127 = orr_r(v90, v91);
					(v95, v96, v97) = (v127, v125, v126);
					break 'b5;
				}
			} else {
				(v95, v96, v97) = (v90, splat64(0u64 as u64), splat64(0u64 as u64));
				break 'b5;
			}
		} else {
			(v95, v96, v97) = (v27, splat64(0u64 as u64), splat64(v25 as u64));
			break 'b5;
		}
	}
	'b13: {
		v98 = bic_r(v7, v95);
		v99 = any(&v98);
		if v99 {
			'b18: {
				v204 = ceq_r(v52, splat(2u32 as u32));
				v205 = and_r(v98, v204);
				v206 = any(&v205);
				if v206 {
					v212 = ceq_r(a4, splat(0u32 as u32));
					v213 = bic_r(v205, v212);
					v214 = bsl_r(v213, v64, v56);
					v216 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
					v217 = cat_w(v214, R([vdupq_n_u32(0); 1]));
					v219 = lo::<1, 2>(bsl_w(v205, { let w0 = l64(v216); let w1 = l64(v217); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
					v220 = add64(v216, splat64(63u64 as u64));
					v222 = add64(bsl_w(v205, { let w0 = l64(v220); let w1 = l64(v217); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
					v225 = lt64(v222, cat_w(v68, R([vdupq_n_u32(0); 1])));
					v226 = bic_r(v205, v225);
					v228 = bsl_r(v226, v68, (lo::<1, 2>(v222)));
					(v237, v238, v239, v240, v241, v242) = (v205, v219, splat64(v25 as u64), splat64(v25 as u64), splat64(v25 as u64), v96);
					'l17: loop {
						'b28: {
							v243 = any(&v237);
							if v243 {
								v251 = clt_r(v238, v228);
								v252 = and_r(v237, v251);
								v253 = any(&v252);
								if v253 {
									'b38: {
										v256 = i6da1b4dbf841b9fa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v252, a0, a3, v238);
										v257 = and_r(v252, v212);
										v258 = bic_r(v252, v212);
										v259 = any(&v257);
										if v259 {
											v262 = i345519a93bfb1636(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v257, a0, a3, v256);
											v263 = v262;
											v266 = bsl_w(v257, sub64(v263, v72), v239);
											v269 = v266;
											break 'b38;
										} else {
											v269 = v239;
											break 'b38;
										}
									}
									v271 = bsl_w(v258, cat_w(v256, R([vdupq_n_u32(0); 1])), v269);
									v273 = mul64(cat_w(v238, R([vdupq_n_u32(0); 1])), v217);
									v275 = ge64(v273, add64(v216, splat64(64u64 as u64)));
									v279 = orr_r(v275, ge64(v216, add64(v273, v217)));
									v280 = and_r(v252, v279);
									v281 = bsl_w(v280, splat64(0u64 as u64), v240);
									v282 = bic_r(v252, v280);
									v284 = ge64(v273, v216);
									v285 = and_r(v282, v284);
									v286 = bic_r(v282, v284);
									v291 = bsl_w(v285, shlv64(v271, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v273, v216))), R([vdupq_n_u32(0); 1]))), splat(63))), v241);
									v296 = bsl_w(v286, shrv64(v271, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v216, v273))), R([vdupq_n_u32(0); 1]))), splat(63))), v291);
									v297 = bsl_w(v282, v296, v281);
									v299 = bsl_w(v252, orr_r(v242, v297), v242);
									v300 = bic_r(v252, v95);
									v301 = any(&v300);
									if v301 {
										v304 = bsl_r(v300, add_r(v238, splat(1u32 as u32)), v238);
										(v237, v238, v239, v240, v241, v242) = (v300, v304, v271, v297, v296, v299);
										continue 'l17;
									} else {
										v245 = v299;
										break 'b28;
									}
								} else {
									v245 = v242;
									break 'b28;
								}
							} else {
								v245 = v242;
								break 'b28;
							}
						}
						v246 = bic_r(v205, v95);
						v247 = bsl_w(v246, v245, v97);
						v248 = orr_r(v95, v246);
						(v231, v232, v233) = (v248, v245, v247);
						break 'b18;
					}
				} else {
					(v231, v232, v233) = (v95, v96, v97);
					break 'b18;
				}
			}
			v234 = bic_r(v98, v231);
			v235 = any(&v234);
			if v235 {
				'b37: {
					v308 = ceq_r(v52, splat(4u32 as u32));
					v309 = and_r(v234, v308);
					v310 = any(&v309);
					if v310 {
						'b40: {
							v314 = ceq_r(a4, splat(0u32 as u32));
							v315 = and_r(v309, v314);
							v316 = any(&v315);
							if v316 {
								v326 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
								(v335, v336, v337) = (v315, v68, splat(0u32 as u32));
								'l39: loop {
									'b53: {
										v338 = any(&v335);
										if v338 {
											v344 = cgt_r(sub_r(v336, v337), splat(1u32 as u32));
											v345 = and_r(v335, v344);
											v346 = any(&v345);
											if v346 {
												v350 = R(core::array::from_fn(|r| vshlq_u32(add_r(v337, v336).0[r], vdupq_n_s32(-1))));
												v353 = add_r(add_r(splat(v42 as u32), mul_r(v350, splat(v44 as u32))), splat(48u32 as u32));
												v356 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v345, v353), 1);
												v358 = ge64(v326, v356);
												v359 = and_r(v345, v358);
												v360 = bic_r(v345, v358);
												v361 = bsl_r(v359, v350, v337);
												v362 = bsl_r(v360, v350, v336);
												v363 = bic_r(v345, v231);
												(v335, v336, v337) = (v363, v362, v361);
												continue 'l39;
											} else {
												break 'b53;
											}
										} else {
											break 'b53;
										}
									}
									v340 = bic_r(v315, v231);
									(v366, v367, v368, v369, v370, v371, v372, v373, v374, v375, v376, v377, v378) = (v340, v337, v27, splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat64(v25 as u64), splat64(v25 as u64), v232);
									'l59: loop {
										'b76: {
											v379 = any(&v366);
											if v379 {
												v386 = clt_r(v367, v68);
												v387 = and_r(v366, v386);
												v388 = any(&v387);
												if v388 {
													'b96: {
														v392 = add_r(splat(v42 as u32), mul_r(v367, splat(v44 as u32)));
														v393 = add_r(v392, splat(48u32 as u32));
														v396 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v387, v393), 1);
														v397 = add64(v326, splat64(64u64 as u64));
														v399 = ge64(v396, v397);
														v400 = and_r(v387, v399);
														v401 = orr_r(v368, v400);
														v402 = bic_r(v387, v401);
														v403 = bic_r(v402, v231);
														v404 = any(&v403);
														if v404 {
															v409 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v403, v392), 1);
															v410 = add_r(v392, splat(8u32 as u32));
															v413 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v403, v410), 1);
															v414 = v413;
															v415 = v409;
															v416 = sub64(v414, v415);
															v417 = { let w0 = l64(v416); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
															v419 = bsl_r(v403, (lo::<1, 2>(v417)), v369);
															v421 = bsl_r(v403, sub_r(splat(64u32 as u32), v419), v370);
															v422 = mul_r(v367, splat(128u32 as u32));
															v423 = sub_r(v60, v422);
															v425 = clt_r(splat(128u32 as u32), v423);
															v426 = and_r(v403, v425);
															v427 = bic_r(v403, v425);
															v429 = bsl_r(v427, v423, bsl_r(v426, splat(128u32 as u32), v371));
															v430 = bsl_r(v403, v429, v372);
															v432 = ceq_r(v421, splat(0u32 as u32));
															v433 = and_r(v403, v432);
															v434 = bic_r(v403, v401);
															v435 = bic_r(v434, v433);
															v436 = bic_r(v435, v231);
															v437 = any(&v436);
															if v437 {
																'b108: {
																	v452 = ge64(v396, v326);
																	v453 = and_r(v436, v452);
																	v454 = bic_r(v436, v452);
																	v455 = bsl_r(v453, splat(0u32 as u32), v373);
																	v456 = any(&v454);
																	if v456 {
																		v459 = sub64(v326, v396);
																		v460 = cat_w(v421, R([vdupq_n_u32(0); 1]));
																		v463 = bsl_r(v454, (lo::<1, 2>(bsl_w(v454, { let w0 = l64(v459); let w1 = l64(v460); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), v455);
																		v466 = v463;
																		break 'b108;
																	} else {
																		v466 = v455;
																		break 'b108;
																	}
																}
																v467 = add64(v326, splat64(63u64 as u64));
																v468 = sub64(v467, v396);
																v469 = cat_w(v421, R([vdupq_n_u32(0); 1]));
																v472 = add_r((lo::<1, 2>(bsl_w(v436, { let w0 = l64(v468); let w1 = l64(v469); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), splat(1u32 as u32));
																v474 = clt_r(v430, v472);
																v475 = and_r(v436, v474);
																v476 = bic_r(v436, v474);
																v478 = bsl_r(v476, v472, bsl_r(v475, v430, v374));
																v479 = bsl_r(v436, v478, v375);
																v481 = lt64(v467, v396);
																v482 = and_r(v436, v481);
																v483 = bsl_r(v482, splat(0u32 as u32), v479);
																(v485, v486, v487, v488, v489) = (v436, v466, v376, v377, v378);
																'l114: loop {
																	v490 = any(&v485);
																	if v490 {
																		v493 = clt_r(v486, v483);
																		v494 = and_r(v485, v493);
																		v495 = any(&v494);
																		if v495 {
																			v499 = i345519a93bfb1636(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v494, a0, a3, add_r(v422, v486));
																			v501 = sub64(v499, v415);
																			v504 = add64(v396, mul64(cat_w(v486, R([vdupq_n_u32(0); 1])), v469));
																			v505 = ge64(v504, v397);
																			v509 = orr_r(v505, ge64(v326, add64(v504, v469)));
																			v510 = and_r(v494, v509);
																			v511 = bsl_w(v510, splat64(0u64 as u64), v487);
																			v512 = bic_r(v494, v510);
																			v514 = ge64(v504, v326);
																			v515 = and_r(v512, v514);
																			v516 = bic_r(v512, v514);
																			v521 = bsl_w(v515, shlv64(v501, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v504, v326))), R([vdupq_n_u32(0); 1]))), splat(63))), v488);
																			v526 = bsl_w(v516, shrv64(v501, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v326, v504))), R([vdupq_n_u32(0); 1]))), splat(63))), v521);
																			v527 = bsl_w(v512, v526, v511);
																			v529 = bsl_w(v494, orr_r(v489, v527), v489);
																			v530 = bic_r(v494, v231);
																			v531 = any(&v530);
																			if v531 {
																				v535 = bsl_r(v530, add_r(v486, splat(1u32 as u32)), v486);
																				(v485, v486, v487, v488, v489) = (v530, v535, v527, v526, v529);
																				continue 'l114;
																			} else {
																				(v440, v441, v442, v443, v444, v445, v446, v447, v448, v449) = (v419, v421, v429, v430, v466, v478, v479, v527, v526, v529);
																				break 'b96;
																			}
																		} else {
																			(v440, v441, v442, v443, v444, v445, v446, v447, v448, v449) = (v419, v421, v429, v430, v466, v478, v479, v487, v488, v489);
																			break 'b96;
																		}
																	} else {
																		(v440, v441, v442, v443, v444, v445, v446, v447, v448, v449) = (v419, v421, v429, v430, v466, v478, v479, v487, v488, v489);
																		break 'b96;
																	}
																}
															} else {
																(v440, v441, v442, v443, v444, v445, v446, v447, v448, v449) = (v419, v421, v429, v430, v373, v374, v375, v376, v377, v378);
																break 'b96;
															}
														} else {
															(v440, v441, v442, v443, v444, v445, v446, v447, v448, v449) = (v369, v370, v371, v372, v373, v374, v375, v376, v377, v378);
															break 'b96;
														}
													}
													if v404 {
														v539 = bsl_r(v403, add_r(v367, splat(1u32 as u32)), v367);
														(v366, v367, v368, v369, v370, v371, v372, v373, v374, v375, v376, v377, v378) = (v403, v539, v401, v440, v441, v442, v443, v444, v445, v446, v447, v448, v449);
														continue 'l59;
													} else {
														v381 = v449;
														break 'b76;
													}
												} else {
													v381 = v378;
													break 'b76;
												}
											} else {
												v381 = v378;
												break 'b76;
											}
										}
										v382 = bsl_w(v340, v381, v233);
										v383 = orr_r(v231, v340);
										(v329, v330, v331) = (v383, v381, v382);
										break 'b40;
									}
								}
							} else {
								(v329, v330, v331) = (v231, v232, v233);
								break 'b40;
							}
						}
						v332 = bic_r(v309, v329);
						v333 = any(&v332);
						if v333 {
							'b61: {
								v543 = cgt_r(v56, splat(0u32 as u32));
								v544 = and_r(v332, v543);
								v545 = any(&v544);
								if v545 {
									v549 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
									v550 = cat_w(v56, R([vdupq_n_u32(0); 1]));
									v552 = lo::<1, 2>(bsl_w(v544, { let w0 = l64(v549); let w1 = l64(v550); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
									v553 = add64(v549, splat64(63u64 as u64));
									v555 = add64(bsl_w(v544, { let w0 = l64(v553); let w1 = l64(v550); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
									v558 = lt64(v555, cat_w(v68, R([vdupq_n_u32(0); 1])));
									v559 = bic_r(v544, v558);
									v561 = bsl_r(v559, v68, (lo::<1, 2>(v555)));
									(v583, v584, v585, v586, v587) = (v544, v552, splat64(v25 as u64), splat64(v25 as u64), v330);
									'l60: loop {
										v588 = any(&v583);
										if v588 {
											v591 = clt_r(v584, v561);
											v592 = and_r(v583, v591);
											v593 = any(&v592);
											if v593 {
												v597 = mul64(cat_w(v584, R([vdupq_n_u32(0); 1])), v550);
												v599 = add_r(splat(v42 as u32), mul_r(v584, splat(v44 as u32)));
												v602 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v592, v599), 1);
												v603 = v602;
												v605 = sub64(v603, v72);
												v607 = ge64(v597, add64(v549, splat64(64u64 as u64)));
												v611 = orr_r(v607, ge64(v549, add64(v597, v550)));
												v612 = and_r(v592, v611);
												v613 = bsl_w(v612, splat64(0u64 as u64), v585);
												v614 = bic_r(v592, v612);
												v616 = ge64(v597, v549);
												v617 = and_r(v614, v616);
												v618 = bic_r(v614, v616);
												v623 = bsl_w(v617, shlv64(v605, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v597, v549))), R([vdupq_n_u32(0); 1]))), splat(63))), v586);
												v628 = bsl_w(v618, shrv64(v605, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v549, v597))), R([vdupq_n_u32(0); 1]))), splat(63))), v623);
												v629 = bsl_w(v614, v628, v613);
												v631 = bsl_w(v592, orr_r(v587, v629), v587);
												v632 = bic_r(v592, v329);
												v633 = any(&v632);
												if v633 {
													v637 = bsl_r(v632, add_r(v584, splat(1u32 as u32)), v584);
													(v583, v584, v585, v586, v587) = (v632, v637, v629, v628, v631);
													continue 'l60;
												} else {
													v564 = v631;
													break 'b61;
												}
											} else {
												v564 = v587;
												break 'b61;
											}
										} else {
											v564 = v587;
											break 'b61;
										}
									}
								} else {
									v564 = v330;
									break 'b61;
								}
							}
							v565 = cat_w(v68, R([vdupq_n_u32(0); 1]));
							v571 = mul64(add64(shr64(add64(mul64(v565, cat_w(v56, R([vdupq_n_u32(0); 1]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(64u64 as u64));
							v573 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
							v574 = add64(v573, splat64(64u64 as u64));
							v576 = ge64(v571, v574);
							v577 = and_r(v332, v576);
							v578 = bsl_w(v577, v564, v331);
							v579 = orr_r(v329, v577);
							v580 = bic_r(v332, v579);
							v581 = any(&v580);
							if v581 {
								'b89: {
									v641 = lt64(v571, v573);
									v642 = and_r(v580, v641);
									v643 = bic_r(v580, v641);
									v644 = any(&v642);
									if v644 {
										v647 = sub64(v573, v571);
										v648 = cat_w(v64, R([vdupq_n_u32(0); 1]));
										v650 = lo::<1, 2>(bsl_w(v642, { let w0 = l64(v647); let w1 = l64(v648); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
										v653 = v650;
										break 'b89;
									} else {
										v653 = splat(v16 as u32);
										break 'b89;
									}
								}
								v654 = bsl_r(v643, splat(0u32 as u32), v653);
								v656 = sub64(add64(v573, splat64(63u64 as u64)), v571);
								v657 = cat_w(v64, R([vdupq_n_u32(0); 1]));
								v660 = add_r((lo::<1, 2>(bsl_w(v580, { let w0 = l64(v656); let w1 = l64(v657); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), splat(1u32 as u32));
								v662 = clt_r(v68, v660);
								v663 = bic_r(v580, v662);
								v664 = bsl_r(v663, v660, v68);
								(v666, v667, v668, v669, v670, v671, v672) = (v580, v654, splat(v16 as u32), splat(v16 as u32), splat64(v25 as u64), splat64(v25 as u64), v564);
								'l97: loop {
									'b111: {
										v673 = any(&v666);
										if v673 {
											v680 = clt_r(v667, v664);
											v681 = and_r(v666, v680);
											v682 = any(&v681);
											if v682 {
												v686 = add_r(splat(v42 as u32), mul_r(v667, splat(v44 as u32)));
												v687 = add_r(v686, splat(8u32 as u32));
												v690 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v681, v687), 1);
												v691 = v690;
												v694 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v681, v686), 1);
												v696 = sub64(v691, v694);
												v697 = { let w0 = l64(v696); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
												v699 = bsl_r(v681, (lo::<1, 2>(v697)), v668);
												v701 = bsl_r(v681, sub_r(splat(64u32 as u32), v699), v669);
												v702 = add_r(v686, splat(48u32 as u32));
												v705 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v681, v702), 1);
												v706 = shl64(v705, (7u64 as u32) % 64);
												v708 = orr_r(v706, cat_w(v701, R([vdupq_n_u32(0); 1])));
												v711 = add64(v571, mul64(cat_w(v667, R([vdupq_n_u32(0); 1])), v657));
												v712 = ge64(v711, v574);
												v716 = orr_r(v712, ge64(v573, add64(v711, v657)));
												v717 = and_r(v681, v716);
												v718 = bsl_w(v717, splat64(0u64 as u64), v670);
												v719 = bic_r(v681, v717);
												v721 = ge64(v711, v573);
												v722 = and_r(v719, v721);
												v723 = bic_r(v719, v721);
												v728 = bsl_w(v722, shlv64(v708, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v711, v573))), R([vdupq_n_u32(0); 1]))), splat(63))), v671);
												v733 = bsl_w(v723, shrv64(v708, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v573, v711))), R([vdupq_n_u32(0); 1]))), splat(63))), v728);
												v734 = bsl_w(v719, v733, v718);
												v736 = bsl_w(v681, orr_r(v672, v734), v672);
												v737 = bic_r(v681, v579);
												v738 = any(&v737);
												if v738 {
													v742 = bsl_r(v737, add_r(v667, splat(1u32 as u32)), v667);
													(v666, v667, v668, v669, v670, v671, v672) = (v737, v742, v699, v701, v734, v733, v736);
													continue 'l97;
												} else {
													v675 = v736;
													break 'b111;
												}
											} else {
												v675 = v672;
												break 'b111;
											}
										} else {
											v675 = v672;
											break 'b111;
										}
									}
									v676 = bsl_w(v580, v675, v578);
									v677 = orr_r(v579, v580);
									(v319, v320, v321) = (v677, v675, v676);
									break 'b37;
								}
							} else {
								(v319, v320, v321) = (v579, v564, v578);
								break 'b37;
							}
						} else {
							(v319, v320, v321) = (v329, v330, v331);
							break 'b37;
						}
					} else {
						(v319, v320, v321) = (v231, v232, v233);
						break 'b37;
					}
				}
				v322 = bic_r(v234, v319);
				v323 = any(&v322);
				if v323 {
					'b58: {
						v746 = ceq_r(v52, splat(5u32 as u32));
						v747 = and_r(v322, v746);
						v748 = any(&v747);
						if v748 {
							'b63: {
								v752 = v40.wrapping_add(((v46 as u64)));
								v756 = add64(splat64(v752 as u64), cat_w(mul_r(mul_r(splat(8u32 as u32), a5), splat(v48 as u32)), R([vdupq_n_u32(0); 1])));
								v758 = ceq_r(a4, splat(1u32 as u32));
								v759 = and_r(v747, v758);
								v760 = any(&v759);
								if v760 {
									v769 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
									v770 = cat_w(v56, R([vdupq_n_u32(0); 1]));
									v772 = lo::<1, 2>(bsl_w(v759, { let w0 = l64(v769); let w1 = l64(v770); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
									v773 = add64(v769, splat64(63u64 as u64));
									v775 = add64(bsl_w(v759, { let w0 = l64(v773); let w1 = l64(v770); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
									v778 = lt64(v775, cat_w(v68, R([vdupq_n_u32(0); 1])));
									v779 = bic_r(v759, v778);
									v781 = bsl_r(v779, v68, (lo::<1, 2>(v775)));
									(v790, v791, v792, v793, v794) = (v759, v772, splat64(v25 as u64), splat64(v25 as u64), v320);
									'l62: loop {
										'b83: {
											v795 = any(&v790);
											if v795 {
												v803 = clt_r(v791, v781);
												v804 = and_r(v790, v803);
												v805 = any(&v804);
												if v805 {
													v809 = mul64(cat_w(v791, R([vdupq_n_u32(0); 1])), v770);
													v813 = lda_u64(add64(v756, cat_w(mul_r(splat(8u32 as u32), v791), R([vdupq_n_u32(0); 1]))), v804);
													v814 = v813;
													v816 = sub64(v814, v72);
													v818 = ge64(v809, add64(v769, splat64(64u64 as u64)));
													v822 = orr_r(v818, ge64(v769, add64(v809, v770)));
													v823 = and_r(v804, v822);
													v824 = bsl_w(v823, splat64(0u64 as u64), v792);
													v825 = bic_r(v804, v823);
													v827 = ge64(v809, v769);
													v828 = and_r(v825, v827);
													v829 = bic_r(v825, v827);
													v834 = bsl_w(v828, shlv64(v816, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v809, v769))), R([vdupq_n_u32(0); 1]))), splat(63))), v793);
													v839 = bsl_w(v829, shrv64(v816, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v769, v809))), R([vdupq_n_u32(0); 1]))), splat(63))), v834);
													v840 = bsl_w(v825, v839, v824);
													v842 = bsl_w(v804, orr_r(v794, v840), v794);
													v843 = bic_r(v804, v319);
													v844 = any(&v843);
													if v844 {
														v848 = bsl_r(v843, add_r(v791, splat(1u32 as u32)), v791);
														(v790, v791, v792, v793, v794) = (v843, v848, v840, v839, v842);
														continue 'l62;
													} else {
														v797 = v842;
														break 'b83;
													}
												} else {
													v797 = v794;
													break 'b83;
												}
											} else {
												v797 = v794;
												break 'b83;
											}
										}
										v798 = bic_r(v759, v319);
										v799 = bsl_w(v798, v797, v321);
										v800 = orr_r(v319, v798);
										(v784, v785, v786) = (v800, v797, v799);
										break 'b63;
									}
								} else {
									(v784, v785, v786) = (v319, v320, v321);
									break 'b63;
								}
							}
							v787 = bic_r(v747, v784);
							v788 = any(&v787);
							if v788 {
								v852 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
								v853 = cat_w(v64, R([vdupq_n_u32(0); 1]));
								v855 = lo::<1, 2>(bsl_w(v787, { let w0 = l64(v852); let w1 = l64(v853); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
								v856 = add64(v852, splat64(63u64 as u64));
								v858 = add64(bsl_w(v787, { let w0 = l64(v856); let w1 = l64(v853); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
								v861 = lt64(v858, cat_w(v60, R([vdupq_n_u32(0); 1])));
								v862 = bic_r(v787, v861);
								v864 = bsl_r(v862, v60, (lo::<1, 2>(v858)));
								(v867, v868, v869, v870, v871) = (v787, v855, splat64(v25 as u64), splat64(v25 as u64), v785);
								'l84: loop {
									'b100: {
										v872 = any(&v867);
										if v872 {
											v879 = clt_r(v868, v864);
											v880 = and_r(v867, v879);
											v881 = any(&v880);
											if v881 {
												v884 = i345519a93bfb1636(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v880, a0, a3, v868);
												v885 = v884;
												(v888, v889, v890) = (v880, splat(0u32 as u32), v68);
												'l107: loop {
													'b119: {
														v891 = any(&v888);
														if v891 {
															v926 = clt_r(v889, v890);
															v927 = and_r(v888, v926);
															v928 = any(&v927);
															if v928 {
																v932 = R(core::array::from_fn(|r| vshlq_u32(add_r(v889, v890).0[r], vdupq_n_s32(-1))));
																v936 = lda_u64(add64(v756, cat_w(mul_r(splat(8u32 as u32), v932), R([vdupq_n_u32(0); 1]))), v927);
																v939 = lt64s(v936, v885);
																v940 = and_r(v927, v939);
																v941 = bic_r(v927, v939);
																v943 = bsl_r(v940, add_r(v932, splat(1u32 as u32)), v889);
																v944 = bsl_r(v941, v932, v890);
																v945 = bic_r(v927, v784);
																(v888, v889, v890) = (v945, v943, v944);
																continue 'l107;
															} else {
																break 'b119;
															}
														} else {
															break 'b119;
														}
													}
													v893 = bic_r(v880, v784);
													v895 = mul64(cat_w(v868, R([vdupq_n_u32(0); 1])), v853);
													v896 = cat_w(v889, R([vdupq_n_u32(0); 1]));
													v898 = ge64(v895, add64(v852, splat64(64u64 as u64)));
													v902 = orr_r(v898, ge64(v852, add64(v895, v853)));
													v903 = and_r(v893, v902);
													v904 = bsl_w(v903, splat64(0u64 as u64), v869);
													v905 = bic_r(v893, v903);
													v907 = ge64(v895, v852);
													v908 = and_r(v905, v907);
													v909 = bic_r(v905, v907);
													v914 = bsl_w(v908, shlv64(v896, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v895, v852))), R([vdupq_n_u32(0); 1]))), splat(63))), v870);
													v919 = bsl_w(v909, shrv64(v896, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v852, v895))), R([vdupq_n_u32(0); 1]))), splat(63))), v914);
													v920 = bsl_w(v905, v919, v904);
													v922 = bsl_w(v893, orr_r(v871, v920), v871);
													v923 = any(&v893);
													if v923 {
														v949 = bsl_r(v893, add_r(v868, splat(1u32 as u32)), v868);
														(v867, v868, v869, v870, v871) = (v893, v949, v920, v919, v922);
														continue 'l84;
													} else {
														v874 = v922;
														break 'b100;
													}
												}
											} else {
												v874 = v871;
												break 'b100;
											}
										} else {
											v874 = v871;
											break 'b100;
										}
									}
									v875 = bsl_w(v787, v874, v786);
									v876 = orr_r(v784, v787);
									(v763, v764) = (v876, v875);
									break 'b58;
								}
							} else {
								(v763, v764) = (v784, v786);
								break 'b58;
							}
						} else {
							(v763, v764) = (v319, v321);
							break 'b58;
						}
					}
					v765 = bic_r(v322, v763);
					v766 = bsl_w(v765, splat64(0u64 as u64), v764);
					v209 = v766;
					break 'b13;
				} else {
					v209 = v321;
					break 'b13;
				}
			} else {
				v209 = v233;
				break 'b13;
			}
		} else {
			v209 = v97;
			break 'b13;
		}
	}
	return v209;
}

/// `wave_head_clear`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iddb6218f02846af1(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<1>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i3561d1841f19c551(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_given`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ide006d38ffbd763f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v11: u32;
	let mut v27: i64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u32;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v47: u32;
	let mut v54: u32;
	let mut v61: u32;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v71: u64;
	let mut v73: u32;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v100: u32;
	let mut v107: u32;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v116: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v166: R<2>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<2>;
	let mut v193: R<2>;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v198: R<2>;
	let mut v199: R<1>;
	let mut v202: R<1>;
	let mut v207: R<2>;
	let mut v209: R<1>;
	let mut v212: R<1>;
	let mut v213: R<2>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v220: R<1>;
	'b3: {
		v4 = k;
		v11 = 0u32;
		v27 = 0i64;
		v29 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v31 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v33 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v35 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v36 = add_r(a2, splat(4u32 as u32));
		v39 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v4, v36), 1);
		v40 = i64cda75132e2cb7e(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v4, v29, v39);
		v41 = ceq_r(v40, splat(4294967295u32 as u32));
		v42 = v41;
		v43 = bic_r(v4, v42);
		v44 = any(&v43);
		if v44 {
			v47 = (((v33.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v54 = (((v33.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v47.wrapping_mul(v35).wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v61 = (((a1.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v54).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v63 = bsl_r(v43, cne_r(splat(v61 as u32), v40), v41);
			v66 = v63;
			break 'b3;
		} else {
			v66 = v41;
			break 'b3;
		}
	}
	'b6: {
		v67 = v66;
		v68 = bic_r(v4, v67);
		v69 = any(&v68);
		if v69 {
			v71 = a0.wrapping_add(208u64);
			v73 = (((v33.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v80 = (((v33.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v73.wrapping_mul(v35).wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v81 = icd57392b283eeafe(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v68, v71, splat(v80 as u32));
			v83 = bsl_r(v68, ceq_r(v81, R([vdupq_n_u32(0); 1])), v66);
			v86 = v83;
			break 'b6;
		} else {
			v86 = v66;
			break 'b6;
		}
	}
	'b11: {
		v87 = v86;
		v88 = and_r(v4, v87);
		v89 = bic_r(v4, v88);
		v90 = any(&v89);
		if v90 {
			v95 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v40), splat(2u32 as u32))));
			v98 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v89, v95), 1);
			v100 = (((v33.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v107 = (((v33.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v100.wrapping_mul(v35).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v109 = ceq_r(v98, splat(4294967295u32 as u32));
			v110 = and_r(v89, v109);
			v111 = orr_r(v88, v110);
			v112 = bic_r(v89, v111);
			v113 = any(&v112);
			if v113 {
				(v120, v121, v122, v123, v124, v125, v126) = (v112, splat(0u32 as u32), splat(v11 as u32), splat(v11 as u32), splat(if false { u32::MAX } else { 0 }), v111, splat64(v27 as u64));
				'l12: loop {
					'b17: {
						v127 = any(&v120);
						if v127 {
							v134 = add_r(a2, splat(8u32 as u32));
							v137 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v120, v134), 1);
							v138 = bsl_r(v120, v137, v122);
							v140 = clt_r(v121, v138);
							v141 = and_r(v120, v140);
							v142 = any(&v141);
							if v142 {
								'b20: {
									v149 = bsl_r(v141, add_r(a2, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v121)))), v123);
									v152 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v141, v149), 1);
									v153 = ceq_r(v152, splat(3u32 as u32));
									v154 = v153;
									v155 = and_r(v141, v154);
									v156 = any(&v155);
									if v156 {
										v159 = i3e3d6eef2f7b647f(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v155, a0, v29, v40, v98, splat(v107 as u32), v121);
										v160 = add_r(v149, splat(4u32 as u32));
										v163 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v155, v160), 1);
										v166 = i3e3d6eef2f7b647f(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v155, a0, v29, v40, v98, splat(v107 as u32), and_r(R(core::array::from_fn(|r| vshlq_u32(v163.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
										v168 = bsl_r(v155, ne64(v159, v166), v153);
										v171 = v168;
										break 'b20;
									} else {
										v171 = v153;
										break 'b20;
									}
								}
								'b25: {
									v172 = v171;
									v173 = and_r(v141, v172);
									v174 = bsl_r(v173, splat(if false { u32::MAX } else { 0 }), v124);
									v175 = orr_r(v125, v173);
									v176 = bic_r(v141, v175);
									v177 = any(&v176);
									if v177 {
										'b26: {
											v179 = ceq_r(v152, splat(4u32 as u32));
											v181 = orr_r(v179, ceq_r(v152, splat(5u32 as u32)));
											v182 = v181;
											v183 = and_r(v176, v182);
											v184 = any(&v183);
											if v184 {
												v193 = i3e3d6eef2f7b647f(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v183, a0, v29, v40, v98, splat(v107 as u32), v121);
												v194 = add_r(v149, splat(8u32 as u32));
												v197 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v183, v194), 1);
												v198 = cat_w(v197, R([vdupq_n_u32(0); 1]));
												v199 = add_r(v149, splat(12u32 as u32));
												v202 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v183, v199), 1);
												v207 = bsl_w(v183, orr_r(v198, shl64(cat_w(v202, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v126);
												v209 = bsl_r(v183, ne64(v193, v207), v181);
												(v212, v213) = (v209, v207);
												break 'b26;
											} else {
												(v212, v213) = (v181, v126);
												break 'b26;
											}
										}
										v214 = v212;
										v215 = and_r(v176, v214);
										v216 = bsl_r(v215, splat(if false { u32::MAX } else { 0 }), v174);
										v217 = orr_r(v175, v215);
										(v187, v188, v189) = (v217, v216, v213);
										break 'b25;
									} else {
										(v187, v188, v189) = (v175, v174, v126);
										break 'b25;
									}
								}
								v190 = bic_r(v141, v187);
								v191 = any(&v190);
								if v191 {
									v220 = bsl_r(v190, add_r(v121, splat(1u32 as u32)), v121);
									(v120, v121, v122, v123, v124, v125, v126) = (v190, v220, v138, v149, v188, v187, v189);
									continue 'l12;
								} else {
									(v129, v130) = (v187, v188);
									break 'b17;
								}
							} else {
								(v129, v130) = (v125, v124);
								break 'b17;
							}
						} else {
							(v129, v130) = (v125, v124);
							break 'b17;
						}
					}
					v131 = bic_r(v112, v129);
					v132 = bsl_r(v131, splat(if true { u32::MAX } else { 0 }), v130);
					v116 = v132;
					break 'b11;
				}
			} else {
				v116 = splat(if false { u32::MAX } else { 0 });
				break 'b11;
			}
		} else {
			v116 = splat(if false { u32::MAX } else { 0 });
			break 'b11;
		}
	}
	return v116;
}

/// `wave_gate_lowest_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ide121a1c743e5a3c(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v47: u32;
	let mut v48: bool;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	'b5: {
		v4 = k;
		v16 = 0u32;
		v17 = (l64(a0)[first(&v4)] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v4, v19);
		v21 = (l64(a3)[first(&v4)] as u64);
		v23 = eq64(a3, splat64(v21 as u64));
		v24 = bic_r(v4, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v29 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v30 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, splat(v29 as u32));
				v32 = lda_u32(add64(v30, splat64(352u64 as u64)), v4);
				v33 = cne_r(v32, splat(0u32 as u32));
				v34 = v33;
				v35 = and_r(v4, v34);
				v37 = lda_u32(add64(v30, splat64(356u64 as u64)), v35);
				v39 = and_r(v33, ceq_r(v37, splat(0u32 as u32)));
				v40 = v39;
				v41 = and_r(v4, v40);
				v43 = lda_u32(add64(v30, splat64(364u64 as u64)), v41);
				v45 = and_r(v39, ceq_r(v43, splat(1u32 as u32)));
				v47 = (((a2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v48 = (v47 == 4u32);
				if v48 {
					v56 = v45;
					break 'b6;
				} else {
					v56 = splat(if v48 { u32::MAX } else { 0 });
					break 'b6;
				}
			}
			'b9: {
				v57 = v56;
				v58 = and_r(v4, v57);
				v59 = bic_r(v4, v57);
				v60 = any(&v58);
				if v60 {
					v63 = lda_u32(add64(v30, splat64(320u64 as u64)), v58);
					v66 = v63;
					break 'b9;
				} else {
					v66 = splat(v16 as u32);
					break 'b9;
				}
			}
			v67 = bsl_r(v59, splat(0u32 as u32), v66);
			v52 = v67;
			break 'b5;
		} else {
			v50 = ibc03fb5ed10d2256(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v17, a1, a2, v21, a4, a5);
			v52 = v50;
			break 'b5;
		}
	}
	return v52;
}


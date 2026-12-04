//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `ord_of`, called.
pub(super) unsafe fn i5f79f815a7db2ca9(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64) {
	let mut v2: R<2>;
	let mut v8: u32;
	let mut v20: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: R<4>;
	let mut v27: u32;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v33: R<4>;
	let mut v34: u64;
	let mut v35: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v40: R<4>;
	let mut v42: u64;
	let mut v43: R<4>;
	let mut v44: u32;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: u64;
	let mut v56: u32;
	let mut v58: bool;
	let mut v120: u32;
	let mut v60: R<4>;
	let mut v61: u64;
	let mut v62: u32;
	let mut v64: R<4>;
	let mut v65: u32;
	let mut v66: R<4>;
	let mut v68: R<4>;
	let mut v69: R<2>;
	let mut v70: R<4>;
	let mut v71: u32;
	let mut v72: R<2>;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v77: R<2>;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v82: R<4>;
	let mut v83: R<2>;
	let mut v88: R<4>;
	let mut v90: u64;
	let mut v94: R<4>;
	let mut v95: R<2>;
	let mut v98: R<4>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v107: R<4>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v113: R<4>;
	let mut v114: R<2>;
	let mut v117: R<4>;
	v2 = k;
	v8 = 0u32;
	v20 = (cx.fp as u64 + 6144);
	{ let f = [(a2 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v20 as u64) as *mut u8, 16); }
	v23 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v24 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, a0, v23);
	v25 = fla(cx.fp as u64 + 6912, 144);
	v27 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v28 = fla(cx.fp as u64 + 11520, 80);
	i2a0b774dcd9e11fe(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, a0, v27);
	v30 = fla(cx.fp as u64 + 27648, 80);
	cpy(at((cx.fp as u64 + 11520), iota(0), 80), at((cx.fp as u64 + 27648), iota(0), 80), &v2, 80);
	cpy(at((cx.fp as u64 + 6912), iota(0), 144), at((cx.fp as u64 + 11520), iota(0), 80), &v2, 80);
	v33 = fla(cx.fp as u64 + 7008, 144);
	v34 = (cx.fp as u64 + 6152);
	v35 = (((v34 as u64)) as *const u32).read_unaligned();
	{ let i = words2(iota(0)); stj_u32(v2, splat(v35 as u32), |j| (((cx.fp as u64 + 7008)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
	(v38, v39) = (0u32, v8);
	'l1: loop {
		'b6: {
			v40 = add64(v25, splat64(80u64 as u64));
			v42 = ((v38 as u64)).wrapping_mul(4u64);
			v43 = add64(v40, splat64(v42 as u64));
			v44 = (((v34 as u64)) as *const u32).read_unaligned();
			v46 = splat(if ((v38 < v44)) { u32::MAX } else { 0 });
			v47 = and_r(v2, v46);
			v48 = bic_r(v2, v46);
			v49 = (((base_on(&v47, (v20 as u64)) as u64)) as *const u64).read_unaligned();
			v56 = if any(&v48) { 0u32 } else { (if any(&v47) { ((((v49.wrapping_shr(((16u32.wrapping_mul(v38) as u64)) as u32) as u32)) & 65535u32)) } else { v39 }) };
			{ let i = words2(iota(0)); stj_u32(v2, splat(v56 as u32), |j| (((cx.fp as u64 + 6912).wrapping_add(80u64).wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
			v58 = any(&v2);
			if v58 {
				v120 = v38.wrapping_add(1u32);
				if v58 {
					if ((v120 < 4u32)) {
						(v38, v39) = (v120, v56);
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
		v60 = fla(cx.fp as u64 + 7016, 144);
		v61 = (cx.fp as u64 + 6156);
		v62 = (((v61 as u64)) as *const u32).read_unaligned();
		{ let i = words2(iota(0)); stj_u32(v2, splat(v62 as u32), |j| (((cx.fp as u64 + 7016)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v64 = fla(cx.fp as u64 + 7048, 144);
		v65 = (((v61 as u64)) as *const u32).read_unaligned();
		v66 = fla(cx.fp as u64 + 19456, 104);
		cpy(at((cx.fp as u64 + 19456), iota(0), 104), at((cx.fp as u64 + 6912), iota(0), 144), &v2, 104);
		v68 = fla(cx.fp as u64 + 19552, 104);
		v69 = ld_u32(((cx.fp as u64 + 19552)) as *const u8, iota(0), 104);
		v70 = add64(v66, splat64(80u64 as u64));
		v71 = (((cx.fp as u64 + 19552).wrapping_add(first(&v2) as u64 * 104)) as *const u32).read_unaligned();
		v72 = iebbf5e867a242f9d(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v2, v24, splat(v65 as u32), v71, v70);
		{ let i = words2(iota(0)); stj_u8(v2, and_r(cne_r(v72, splat(4294967295u32 as u32)), splat(1)), |j| (((cx.fp as u64 + 7048)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v75 = fla(cx.fp as u64 + 7020, 144);
		v76 = fla(cx.fp as u64 + 6960, 144);
		v77 = ld_u32(((cx.fp as u64 + 6960)) as *const u8, iota(0), 144);
		v78 = fla(cx.fp as u64 + 6956, 144);
		v79 = ld_u32(((cx.fp as u64 + 6956)) as *const u8, iota(0), 144);
		{ let i = words2(iota(0)); stj_u32(v2, sub_r(v77, v79), |j| (((cx.fp as u64 + 7020)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v82 = fla(cx.fp as u64 + 7024, 144);
		v83 = ld_u32(((cx.fp as u64 + 7020)) as *const u8, iota(0), 144);
		{ let i = words2(iota(0)); stj_u32(v2, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v83, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))), |j| (((cx.fp as u64 + 7024)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v88 = fla(cx.fp as u64 + 7028, 144);
		v90 = (((v24.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		{ let i = words2(iota(0)); stj_u32(v2, splat(384u32.wrapping_add(((v90 as u32))) as u32), |j| (((cx.fp as u64 + 7028)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v94 = fla(cx.fp as u64 + 7032, 144);
		v95 = ld_u32(((cx.fp as u64 + 7028)) as *const u8, iota(0), 144);
		{ let i = words2(iota(0)); stj_u32(v2, add_r(v95, splat(32u32 as u32)), |j| (((cx.fp as u64 + 7032)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v98 = fla(cx.fp as u64 + 7036, 144);
		v99 = ld_u32(((cx.fp as u64 + 7032)) as *const u8, iota(0), 144);
		v100 = ld_u32(((cx.fp as u64 + 7020)) as *const u8, iota(0), 144);
		v102 = add_r(mul_r(splat(4u32 as u32), v100), splat(7u32 as u32));
		{ let i = words2(iota(0)); stj_u32(v2, add_r(v99, and_r(v102, splat(((!7u32)) as u32))), |j| (((cx.fp as u64 + 7036)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v107 = fla(cx.fp as u64 + 7040, 144);
		v108 = ld_u32(((cx.fp as u64 + 7036)) as *const u8, iota(0), 144);
		v109 = ld_u32(((cx.fp as u64 + 7024)) as *const u8, iota(0), 144);
		{ let i = words2(iota(0)); stj_u32(v2, add_r(v108, mul_r(splat(8u32 as u32), v109)), |j| (((cx.fp as u64 + 7040)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v113 = fla(cx.fp as u64 + 7044, 144);
		v114 = ld_u32(((cx.fp as u64 + 7040)) as *const u8, iota(0), 144);
		{ let i = words2(iota(0)); stj_u32(v2, add_r(v114, splat(16u32 as u32)), |j| (((cx.fp as u64 + 7044)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v117 = fla(cx.fp as u64 + 14336, 144);
		cpy(at((cx.fp as u64 + 14336), iota(0), 144), at((cx.fp as u64 + 6912), iota(0), 144), &v2, 144);
		return ;
	}
}

/// `seq_val`, called.
pub(super) unsafe fn i5fa3080a2d8c1c38(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) -> R<4> {
	let mut v0: R<2>;
	let mut v7: u32;
	let mut v9: u32;
	let mut v10: R<4>;
	let mut v14: R<4>;
	let mut v15: R<4>;
	let mut v18: R<4>;
	'b3: {
		v0 = k;
		v7 = (((a1 as u64)) as *const u32).read_unaligned();
		v9 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v10 = i7b801980cdc4edc1(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, a1, a2);
		if ((v7 == 0u32)) {
			v14 = i386b03cd7dd5bbbd(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, a1, a2, ((v9 >= 3u32)));
			v15 = i1b7299066cb59223(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, v9, v10, v14);
			v18 = v15;
			break 'b3;
		} else {
			v18 = v10;
			break 'b3;
		}
	}
	return v18;
}

/// `merge_encwords_items_inner`, called.
pub(super) unsafe fn i5fc235ff4f531960(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v103: R<2>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v108: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v140: R<2>;
	let mut v144: R<4>;
	let mut v145: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v157: R<4>;
	let mut v159: R<2>;
	let mut v162: R<4>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v180: R<2>;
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
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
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
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v68, 176);
					v74 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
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
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v96);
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
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 2])), v114);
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
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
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
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 2])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = i17ac96f82d38f1f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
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
							v174 = (words2(v172)[first(&v96)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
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
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i955f373440b658d3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `wave_head_header_inner`, called.
pub(super) unsafe fn i5fc740e364f713f4(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v13: R<2>;
	let mut v61: u64;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v67: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v82: u32;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v90: R<4>;
	let mut v92: R<2>;
	let mut v96: R<4>;
	let mut v102: R<4>;
	let mut v104: R<4>;
	let mut v106: R<4>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v141: R<4>;
	let mut v142: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v151: R<4>;
	let mut v152: R<2>;
	let mut v153: R<4>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v161: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v164: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: bool;
	let mut v217: R<4>;
	let mut v218: R<2>;
	let mut v219: R<4>;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v227: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v196: R<2>;
	let mut v197: R<4>;
	let mut v198: R<2>;
	let mut v201: R<4>;
	let mut v202: R<2>;
	let mut v203: R<4>;
	let mut v207: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v176: R<2>;
	let mut v177: R<4>;
	let mut v178: R<2>;
	let mut v179: R<4>;
	let mut v180: u64;
	let mut v181: R<2>;
	let mut v182: R<4>;
	let mut v184: R<4>;
	let mut v185: u64;
	let mut v186: u64;
	let mut v240: bool;
	let mut v230: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v214: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v283: R<4>;
	let mut v284: R<2>;
	let mut v285: R<4>;
	let mut v287: R<2>;
	let mut v289: R<2>;
	let mut v293: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v262: R<2>;
	let mut v263: R<4>;
	let mut v264: R<2>;
	let mut v267: R<4>;
	let mut v268: R<2>;
	let mut v269: R<4>;
	let mut v273: R<2>;
	let mut v275: R<2>;
	let mut v276: bool;
	let mut v242: R<2>;
	let mut v243: R<4>;
	let mut v244: R<2>;
	let mut v245: R<4>;
	let mut v246: u64;
	let mut v247: R<2>;
	let mut v248: R<4>;
	let mut v250: R<4>;
	let mut v251: u64;
	let mut v252: u64;
	let mut v306: bool;
	let mut v296: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: bool;
	let mut v280: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: bool;
	let mut v349: R<4>;
	let mut v350: R<2>;
	let mut v351: R<4>;
	let mut v353: R<2>;
	let mut v355: R<2>;
	let mut v359: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v328: R<2>;
	let mut v329: R<4>;
	let mut v330: R<2>;
	let mut v333: R<4>;
	let mut v334: R<2>;
	let mut v335: R<4>;
	let mut v339: R<2>;
	let mut v341: R<2>;
	let mut v342: bool;
	let mut v308: R<2>;
	let mut v309: R<4>;
	let mut v310: R<2>;
	let mut v311: R<4>;
	let mut v312: u64;
	let mut v313: R<2>;
	let mut v314: R<4>;
	let mut v316: R<4>;
	let mut v317: u64;
	let mut v318: u64;
	let mut v372: bool;
	let mut v362: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: bool;
	let mut v346: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: bool;
	let mut v415: R<4>;
	let mut v416: R<2>;
	let mut v417: R<4>;
	let mut v419: R<2>;
	let mut v421: R<2>;
	let mut v425: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v394: R<2>;
	let mut v395: R<4>;
	let mut v396: R<2>;
	let mut v399: R<4>;
	let mut v400: R<2>;
	let mut v401: R<4>;
	let mut v405: R<2>;
	let mut v407: R<2>;
	let mut v408: bool;
	let mut v374: R<2>;
	let mut v375: R<4>;
	let mut v376: R<2>;
	let mut v377: R<4>;
	let mut v378: u64;
	let mut v379: R<2>;
	let mut v380: R<4>;
	let mut v382: R<4>;
	let mut v383: u64;
	let mut v384: u64;
	let mut v438: bool;
	let mut v428: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: bool;
	let mut v412: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: bool;
	let mut v481: R<4>;
	let mut v482: R<2>;
	let mut v483: R<4>;
	let mut v485: R<2>;
	let mut v487: R<2>;
	let mut v491: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v460: R<2>;
	let mut v461: R<4>;
	let mut v462: R<2>;
	let mut v465: R<4>;
	let mut v466: R<2>;
	let mut v467: R<4>;
	let mut v471: R<2>;
	let mut v473: R<2>;
	let mut v474: bool;
	let mut v440: R<2>;
	let mut v441: R<4>;
	let mut v442: R<2>;
	let mut v443: R<4>;
	let mut v444: u64;
	let mut v445: R<2>;
	let mut v446: R<4>;
	let mut v448: R<4>;
	let mut v449: u64;
	let mut v450: u64;
	let mut v504: bool;
	let mut v494: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: bool;
	let mut v478: R<2>;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v522: bool;
	let mut v547: R<4>;
	let mut v548: R<2>;
	let mut v549: R<4>;
	let mut v551: R<2>;
	let mut v553: R<2>;
	let mut v557: R<2>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v526: R<2>;
	let mut v527: R<4>;
	let mut v528: R<2>;
	let mut v531: R<4>;
	let mut v532: R<2>;
	let mut v533: R<4>;
	let mut v537: R<2>;
	let mut v539: R<2>;
	let mut v540: bool;
	let mut v506: R<2>;
	let mut v507: R<4>;
	let mut v508: R<2>;
	let mut v509: R<4>;
	let mut v510: u64;
	let mut v511: R<2>;
	let mut v512: R<4>;
	let mut v514: R<4>;
	let mut v515: u64;
	let mut v516: u64;
	let mut v570: bool;
	let mut v560: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v566: bool;
	let mut v544: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: bool;
	let mut v613: R<4>;
	let mut v614: R<2>;
	let mut v615: R<4>;
	let mut v617: R<2>;
	let mut v619: R<2>;
	let mut v623: R<2>;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v592: R<2>;
	let mut v593: R<4>;
	let mut v594: R<2>;
	let mut v597: R<4>;
	let mut v598: R<2>;
	let mut v599: R<4>;
	let mut v603: R<2>;
	let mut v605: R<2>;
	let mut v606: bool;
	let mut v572: R<2>;
	let mut v573: R<4>;
	let mut v574: R<2>;
	let mut v575: R<4>;
	let mut v576: u64;
	let mut v577: R<2>;
	let mut v578: R<4>;
	let mut v580: R<4>;
	let mut v581: u64;
	let mut v582: u64;
	let mut v628: bool;
	let mut v610: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v646: bool;
	let mut v650: R<2>;
	let mut v651: R<4>;
	let mut v652: R<2>;
	let mut v655: R<4>;
	let mut v656: R<2>;
	let mut v657: R<4>;
	let mut v661: R<2>;
	let mut v663: R<2>;
	let mut v664: bool;
	let mut v630: R<2>;
	let mut v631: R<4>;
	let mut v632: R<2>;
	let mut v633: R<4>;
	let mut v634: u64;
	let mut v635: R<2>;
	let mut v636: R<4>;
	let mut v638: R<4>;
	let mut v639: u64;
	let mut v640: u64;
	let mut v668: R<2>;
	v13 = k;
	v61 = (l64(a3)[first(&v13)] as u64);
	v63 = eq64(a3, splat64(v61 as u64));
	v64 = bic_r(v13, v63);
	v65 = any(&v64);
	if v65 {
		v67 = (cx.fp as u64 + 7936);
		v68 = (cx.fp as u64 + 13568);
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v70 = (cx.fp as u64 + 37888);
		{ let f = [(v70 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v68 as u64) as *mut u8, 176); }
		{ let f = [(v68 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v67 as u64) as *mut u8, 176); }
		v73 = i5f040e32f8734f57(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v13, a5, a3, a27);
		v75 = ceq_r(v73, splat(4294967295u32 as u32));
		v76 = and_r(v13, v75);
		v77 = bic_r(v13, v76);
		v78 = any(&v77);
		if v78 {
			'b7: {
				v82 = (words2(v73)[first(&v77)] as u32);
				v83 = i4bd5df363171e283(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v77, a5, a3, v82);
				v85 = lda_u32(add64(a3, splat64(12u64 as u64)), v77);
				v90 = bsl_w(v77, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v73, v85), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(a1 as u64));
				v92 = lda_u32(add64(a3, splat64(16u64 as u64)), v77);
				v96 = bsl_w(v77, add64(splat64(a2 as u64), cat_w(mul_r(v73, v92), R([vdupq_n_u32(0); 2]))), splat64(a2 as u64));
				v102 = mul64(cat_w(mul_r(v73, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
				v104 = bsl_w(v77, add64(splat64(a4 as u64), v102), splat64(a4 as u64));
				v106 = bsl_w(v77, add64(splat64(a5 as u64), v102), splat64(a5 as u64));
				v109 = add_r(mul_r(sub_r(splat(a27 as u32), v83), splat(8u32 as u32)), a28);
				v110 = lda_u32(a3, v77);
				v115 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(0u32 as u32), v110), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v77);
				v116 = cge_r(v109, v115);
				v117 = v116;
				v118 = bic_r(v77, v117);
				v119 = any(&v118);
				if v119 {
					v123 = lda_u32(add64(v106, splat64(360u64 as u64)), v118);
					v124 = cne_r(v123, splat(0u32 as u32));
					v125 = v124;
					v126 = bic_r(v118, v125);
					v128 = lda_u32(add64(v106, splat64(364u64 as u64)), v126);
					v131 = bsl_r(v118, orr_r(v124, cne_r(v128, splat(0u32 as u32))), v116);
					v134 = v131;
					break 'b7;
				} else {
					v134 = v116;
					break 'b7;
				}
			}
			v135 = v134;
			v136 = and_r(v77, v135);
			v137 = orr_r(v76, v136);
			v138 = bic_r(v77, v137);
			v139 = any(&v138);
			if v139 {
				'b13: {
					v141 = add64(v96, splat64(16u64 as u64));
					v142 = lda_u32(v141, v138);
					v146 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v142.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
					v147 = and_r(v138, v146);
					v148 = any(&v147);
					if v148 {
						v151 = add64(v90, splat64(52u64 as u64));
						v152 = lda_u32(v151, v147);
						v153 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v147, v67, v152);
						v155 = lda_u32(add64(v153, splat64(324u64 as u64)), v147);
						v157 = lda_u32(add64(v96, splat64(12u64 as u64)), v147);
						v161 = add_r(v155, mul_r(splat(128u32 as u32), add_r(mul_r(v157, splat(8u32 as u32)), splat(0u32 as u32))));
						(v172, v173) = (v147, splat(0u32 as u32));
						'l12: loop {
							'b20: {
								v174 = any(&v172);
								if v174 {
									v190 = clt_r(v173, splat(32u32 as u32));
									v191 = and_r(v172, v190);
									v192 = any(&v191);
									if v192 {
										v196 = lda_u32(add64(v90, splat64(20u64 as u64)), v191);
										v197 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v191, v67, v196);
										v198 = mul_r(splat(4u32 as u32), v173);
										v201 = add64(v197, cat_w(add_r(splat(344u32 as u32), v198), R([vdupq_n_u32(0); 2])));
										v202 = lda_u32(v151, v191);
										v203 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v191, v67, v202);
										v207 = lda_u32(add64(v203, cat_w(add_r(v161, v198), R([vdupq_n_u32(0); 2]))), v191);
										sta_u32(v201, v191, v207);
										v209 = bic_r(v191, v137);
										v210 = any(&v209);
										if v210 {
											v214 = bsl_r(v209, add_r(v173, splat(1u32 as u32)), v173);
											(v172, v173) = (v209, v214);
											continue 'l12;
										} else {
											break 'b20;
										}
									} else {
										break 'b20;
									}
								} else {
									break 'b20;
								}
							}
							v176 = bic_r(v147, v137);
							v177 = add64(v90, splat64(20u64 as u64));
							v178 = lda_u32(v177, v176);
							v179 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v176, v67, v178);
							v180 = (((base_on(&v176, (v67 as u64)) as u64)) as *const u64).read_unaligned();
							v181 = lda_u32(v177, v176);
							v182 = i3c16e5f1a633fd5b(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v176, v180, v181);
							v184 = lda_u64(add64(v182, splat64(24u64 as u64)), v176);
							v185 = (l64(v179)[first(&v176)] as u64);
							v186 = (l64(v184)[first(&v176)] as u64);
							i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v176, v185, v186);
							break 'b13;
						}
					} else {
						break 'b13;
					}
				}
				'b22: {
					v164 = lda_u32(v141, v138);
					v168 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v164.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
					v169 = and_r(v138, v168);
					v170 = any(&v169);
					if v170 {
						v217 = add64(v90, splat64(52u64 as u64));
						v218 = lda_u32(v217, v169);
						v219 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v169, v67, v218);
						v221 = lda_u32(add64(v219, splat64(324u64 as u64)), v169);
						v223 = lda_u32(add64(v96, splat64(12u64 as u64)), v169);
						v227 = add_r(v221, mul_r(splat(128u32 as u32), add_r(mul_r(v223, splat(8u32 as u32)), splat(1u32 as u32))));
						(v238, v239) = (v169, splat(0u32 as u32));
						'l21: loop {
							'b31: {
								v240 = any(&v238);
								if v240 {
									v256 = clt_r(v239, splat(32u32 as u32));
									v257 = and_r(v238, v256);
									v258 = any(&v257);
									if v258 {
										v262 = lda_u32(add64(v90, splat64(24u64 as u64)), v257);
										v263 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v257, v67, v262);
										v264 = mul_r(splat(4u32 as u32), v239);
										v267 = add64(v263, cat_w(add_r(splat(344u32 as u32), v264), R([vdupq_n_u32(0); 2])));
										v268 = lda_u32(v217, v257);
										v269 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v257, v67, v268);
										v273 = lda_u32(add64(v269, cat_w(add_r(v227, v264), R([vdupq_n_u32(0); 2]))), v257);
										sta_u32(v267, v257, v273);
										v275 = bic_r(v257, v137);
										v276 = any(&v275);
										if v276 {
											v280 = bsl_r(v275, add_r(v239, splat(1u32 as u32)), v239);
											(v238, v239) = (v275, v280);
											continue 'l21;
										} else {
											break 'b31;
										}
									} else {
										break 'b31;
									}
								} else {
									break 'b31;
								}
							}
							v242 = bic_r(v169, v137);
							v243 = add64(v90, splat64(24u64 as u64));
							v244 = lda_u32(v243, v242);
							v245 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v242, v67, v244);
							v246 = (((base_on(&v242, (v67 as u64)) as u64)) as *const u64).read_unaligned();
							v247 = lda_u32(v243, v242);
							v248 = i3c16e5f1a633fd5b(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v242, v246, v247);
							v250 = lda_u64(add64(v248, splat64(24u64 as u64)), v242);
							v251 = (l64(v245)[first(&v242)] as u64);
							v252 = (l64(v250)[first(&v242)] as u64);
							i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v242, v251, v252);
							break 'b22;
						}
					} else {
						break 'b22;
					}
				}
				'b33: {
					v230 = lda_u32(v141, v138);
					v234 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v230.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
					v235 = and_r(v138, v234);
					v236 = any(&v235);
					if v236 {
						v283 = add64(v90, splat64(52u64 as u64));
						v284 = lda_u32(v283, v235);
						v285 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v235, v67, v284);
						v287 = lda_u32(add64(v285, splat64(324u64 as u64)), v235);
						v289 = lda_u32(add64(v96, splat64(12u64 as u64)), v235);
						v293 = add_r(v287, mul_r(splat(128u32 as u32), add_r(mul_r(v289, splat(8u32 as u32)), splat(2u32 as u32))));
						(v304, v305) = (v235, splat(0u32 as u32));
						'l32: loop {
							'b42: {
								v306 = any(&v304);
								if v306 {
									v322 = clt_r(v305, splat(32u32 as u32));
									v323 = and_r(v304, v322);
									v324 = any(&v323);
									if v324 {
										v328 = lda_u32(add64(v90, splat64(28u64 as u64)), v323);
										v329 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v323, v67, v328);
										v330 = mul_r(splat(4u32 as u32), v305);
										v333 = add64(v329, cat_w(add_r(splat(344u32 as u32), v330), R([vdupq_n_u32(0); 2])));
										v334 = lda_u32(v283, v323);
										v335 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v323, v67, v334);
										v339 = lda_u32(add64(v335, cat_w(add_r(v293, v330), R([vdupq_n_u32(0); 2]))), v323);
										sta_u32(v333, v323, v339);
										v341 = bic_r(v323, v137);
										v342 = any(&v341);
										if v342 {
											v346 = bsl_r(v341, add_r(v305, splat(1u32 as u32)), v305);
											(v304, v305) = (v341, v346);
											continue 'l32;
										} else {
											break 'b42;
										}
									} else {
										break 'b42;
									}
								} else {
									break 'b42;
								}
							}
							v308 = bic_r(v235, v137);
							v309 = add64(v90, splat64(28u64 as u64));
							v310 = lda_u32(v309, v308);
							v311 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v308, v67, v310);
							v312 = (((base_on(&v308, (v67 as u64)) as u64)) as *const u64).read_unaligned();
							v313 = lda_u32(v309, v308);
							v314 = i3c16e5f1a633fd5b(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v308, v312, v313);
							v316 = lda_u64(add64(v314, splat64(24u64 as u64)), v308);
							v317 = (l64(v311)[first(&v308)] as u64);
							v318 = (l64(v316)[first(&v308)] as u64);
							i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v308, v317, v318);
							break 'b33;
						}
					} else {
						break 'b33;
					}
				}
				'b44: {
					v296 = lda_u32(v141, v138);
					v300 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v296.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
					v301 = and_r(v138, v300);
					v302 = any(&v301);
					if v302 {
						v349 = add64(v90, splat64(52u64 as u64));
						v350 = lda_u32(v349, v301);
						v351 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v301, v67, v350);
						v353 = lda_u32(add64(v351, splat64(324u64 as u64)), v301);
						v355 = lda_u32(add64(v96, splat64(12u64 as u64)), v301);
						v359 = add_r(v353, mul_r(splat(128u32 as u32), add_r(mul_r(v355, splat(8u32 as u32)), splat(3u32 as u32))));
						(v370, v371) = (v301, splat(0u32 as u32));
						'l43: loop {
							'b53: {
								v372 = any(&v370);
								if v372 {
									v388 = clt_r(v371, splat(32u32 as u32));
									v389 = and_r(v370, v388);
									v390 = any(&v389);
									if v390 {
										v394 = lda_u32(add64(v90, splat64(32u64 as u64)), v389);
										v395 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v389, v67, v394);
										v396 = mul_r(splat(4u32 as u32), v371);
										v399 = add64(v395, cat_w(add_r(splat(344u32 as u32), v396), R([vdupq_n_u32(0); 2])));
										v400 = lda_u32(v349, v389);
										v401 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v389, v67, v400);
										v405 = lda_u32(add64(v401, cat_w(add_r(v359, v396), R([vdupq_n_u32(0); 2]))), v389);
										sta_u32(v399, v389, v405);
										v407 = bic_r(v389, v137);
										v408 = any(&v407);
										if v408 {
											v412 = bsl_r(v407, add_r(v371, splat(1u32 as u32)), v371);
											(v370, v371) = (v407, v412);
											continue 'l43;
										} else {
											break 'b53;
										}
									} else {
										break 'b53;
									}
								} else {
									break 'b53;
								}
							}
							v374 = bic_r(v301, v137);
							v375 = add64(v90, splat64(32u64 as u64));
							v376 = lda_u32(v375, v374);
							v377 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v374, v67, v376);
							v378 = (((base_on(&v374, (v67 as u64)) as u64)) as *const u64).read_unaligned();
							v379 = lda_u32(v375, v374);
							v380 = i3c16e5f1a633fd5b(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v374, v378, v379);
							v382 = lda_u64(add64(v380, splat64(24u64 as u64)), v374);
							v383 = (l64(v377)[first(&v374)] as u64);
							v384 = (l64(v382)[first(&v374)] as u64);
							i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v374, v383, v384);
							break 'b44;
						}
					} else {
						break 'b44;
					}
				}
				'b55: {
					v362 = lda_u32(v141, v138);
					v366 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v362.0[r], vdupq_n_s32(-(((4u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
					v367 = and_r(v138, v366);
					v368 = any(&v367);
					if v368 {
						v415 = add64(v90, splat64(52u64 as u64));
						v416 = lda_u32(v415, v367);
						v417 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v367, v67, v416);
						v419 = lda_u32(add64(v417, splat64(324u64 as u64)), v367);
						v421 = lda_u32(add64(v96, splat64(12u64 as u64)), v367);
						v425 = add_r(v419, mul_r(splat(128u32 as u32), add_r(mul_r(v421, splat(8u32 as u32)), splat(4u32 as u32))));
						(v436, v437) = (v367, splat(0u32 as u32));
						'l54: loop {
							'b64: {
								v438 = any(&v436);
								if v438 {
									v454 = clt_r(v437, splat(32u32 as u32));
									v455 = and_r(v436, v454);
									v456 = any(&v455);
									if v456 {
										v460 = lda_u32(add64(v90, splat64(36u64 as u64)), v455);
										v461 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v455, v67, v460);
										v462 = mul_r(splat(4u32 as u32), v437);
										v465 = add64(v461, cat_w(add_r(splat(344u32 as u32), v462), R([vdupq_n_u32(0); 2])));
										v466 = lda_u32(v415, v455);
										v467 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v455, v67, v466);
										v471 = lda_u32(add64(v467, cat_w(add_r(v425, v462), R([vdupq_n_u32(0); 2]))), v455);
										sta_u32(v465, v455, v471);
										v473 = bic_r(v455, v137);
										v474 = any(&v473);
										if v474 {
											v478 = bsl_r(v473, add_r(v437, splat(1u32 as u32)), v437);
											(v436, v437) = (v473, v478);
											continue 'l54;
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
							v440 = bic_r(v367, v137);
							v441 = add64(v90, splat64(36u64 as u64));
							v442 = lda_u32(v441, v440);
							v443 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v440, v67, v442);
							v444 = (((base_on(&v440, (v67 as u64)) as u64)) as *const u64).read_unaligned();
							v445 = lda_u32(v441, v440);
							v446 = i3c16e5f1a633fd5b(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v440, v444, v445);
							v448 = lda_u64(add64(v446, splat64(24u64 as u64)), v440);
							v449 = (l64(v443)[first(&v440)] as u64);
							v450 = (l64(v448)[first(&v440)] as u64);
							i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v440, v449, v450);
							break 'b55;
						}
					} else {
						break 'b55;
					}
				}
				'b66: {
					v428 = lda_u32(v141, v138);
					v432 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v428.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
					v433 = and_r(v138, v432);
					v434 = any(&v433);
					if v434 {
						v481 = add64(v90, splat64(52u64 as u64));
						v482 = lda_u32(v481, v433);
						v483 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v433, v67, v482);
						v485 = lda_u32(add64(v483, splat64(324u64 as u64)), v433);
						v487 = lda_u32(add64(v96, splat64(12u64 as u64)), v433);
						v491 = add_r(v485, mul_r(splat(128u32 as u32), add_r(mul_r(v487, splat(8u32 as u32)), splat(5u32 as u32))));
						(v502, v503) = (v433, splat(0u32 as u32));
						'l65: loop {
							'b75: {
								v504 = any(&v502);
								if v504 {
									v520 = clt_r(v503, splat(32u32 as u32));
									v521 = and_r(v502, v520);
									v522 = any(&v521);
									if v522 {
										v526 = lda_u32(add64(v90, splat64(40u64 as u64)), v521);
										v527 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v521, v67, v526);
										v528 = mul_r(splat(4u32 as u32), v503);
										v531 = add64(v527, cat_w(add_r(splat(344u32 as u32), v528), R([vdupq_n_u32(0); 2])));
										v532 = lda_u32(v481, v521);
										v533 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v521, v67, v532);
										v537 = lda_u32(add64(v533, cat_w(add_r(v491, v528), R([vdupq_n_u32(0); 2]))), v521);
										sta_u32(v531, v521, v537);
										v539 = bic_r(v521, v137);
										v540 = any(&v539);
										if v540 {
											v544 = bsl_r(v539, add_r(v503, splat(1u32 as u32)), v503);
											(v502, v503) = (v539, v544);
											continue 'l65;
										} else {
											break 'b75;
										}
									} else {
										break 'b75;
									}
								} else {
									break 'b75;
								}
							}
							v506 = bic_r(v433, v137);
							v507 = add64(v90, splat64(40u64 as u64));
							v508 = lda_u32(v507, v506);
							v509 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v506, v67, v508);
							v510 = (((base_on(&v506, (v67 as u64)) as u64)) as *const u64).read_unaligned();
							v511 = lda_u32(v507, v506);
							v512 = i3c16e5f1a633fd5b(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v506, v510, v511);
							v514 = lda_u64(add64(v512, splat64(24u64 as u64)), v506);
							v515 = (l64(v509)[first(&v506)] as u64);
							v516 = (l64(v514)[first(&v506)] as u64);
							i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v506, v515, v516);
							break 'b66;
						}
					} else {
						break 'b66;
					}
				}
				'b77: {
					v494 = lda_u32(v141, v138);
					v498 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v494.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
					v499 = and_r(v138, v498);
					v500 = any(&v499);
					if v500 {
						v547 = add64(v90, splat64(52u64 as u64));
						v548 = lda_u32(v547, v499);
						v549 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v499, v67, v548);
						v551 = lda_u32(add64(v549, splat64(324u64 as u64)), v499);
						v553 = lda_u32(add64(v96, splat64(12u64 as u64)), v499);
						v557 = add_r(v551, mul_r(splat(128u32 as u32), add_r(mul_r(v553, splat(8u32 as u32)), splat(6u32 as u32))));
						(v568, v569) = (v499, splat(0u32 as u32));
						'l76: loop {
							'b86: {
								v570 = any(&v568);
								if v570 {
									v586 = clt_r(v569, splat(32u32 as u32));
									v587 = and_r(v568, v586);
									v588 = any(&v587);
									if v588 {
										v592 = lda_u32(add64(v90, splat64(44u64 as u64)), v587);
										v593 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v587, v67, v592);
										v594 = mul_r(splat(4u32 as u32), v569);
										v597 = add64(v593, cat_w(add_r(splat(344u32 as u32), v594), R([vdupq_n_u32(0); 2])));
										v598 = lda_u32(v547, v587);
										v599 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v587, v67, v598);
										v603 = lda_u32(add64(v599, cat_w(add_r(v557, v594), R([vdupq_n_u32(0); 2]))), v587);
										sta_u32(v597, v587, v603);
										v605 = bic_r(v587, v137);
										v606 = any(&v605);
										if v606 {
											v610 = bsl_r(v605, add_r(v569, splat(1u32 as u32)), v569);
											(v568, v569) = (v605, v610);
											continue 'l76;
										} else {
											break 'b86;
										}
									} else {
										break 'b86;
									}
								} else {
									break 'b86;
								}
							}
							v572 = bic_r(v499, v137);
							v573 = add64(v90, splat64(44u64 as u64));
							v574 = lda_u32(v573, v572);
							v575 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v572, v67, v574);
							v576 = (((base_on(&v572, (v67 as u64)) as u64)) as *const u64).read_unaligned();
							v577 = lda_u32(v573, v572);
							v578 = i3c16e5f1a633fd5b(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v572, v576, v577);
							v580 = lda_u64(add64(v578, splat64(24u64 as u64)), v572);
							v581 = (l64(v575)[first(&v572)] as u64);
							v582 = (l64(v580)[first(&v572)] as u64);
							i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v572, v581, v582);
							break 'b77;
						}
					} else {
						break 'b77;
					}
				}
				v560 = lda_u32(v141, v138);
				v564 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v560.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
				v565 = and_r(v138, v564);
				v566 = any(&v565);
				if v566 {
					v613 = add64(v90, splat64(52u64 as u64));
					v614 = lda_u32(v613, v565);
					v615 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v565, v67, v614);
					v617 = lda_u32(add64(v615, splat64(324u64 as u64)), v565);
					v619 = lda_u32(add64(v96, splat64(12u64 as u64)), v565);
					v623 = add_r(v617, mul_r(splat(128u32 as u32), add_r(mul_r(v619, splat(8u32 as u32)), splat(7u32 as u32))));
					(v626, v627) = (v565, splat(0u32 as u32));
					'l87: loop {
						'b94: {
							v628 = any(&v626);
							if v628 {
								v644 = clt_r(v627, splat(32u32 as u32));
								v645 = and_r(v626, v644);
								v646 = any(&v645);
								if v646 {
									v650 = lda_u32(add64(v90, splat64(48u64 as u64)), v645);
									v651 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v645, v67, v650);
									v652 = mul_r(splat(4u32 as u32), v627);
									v655 = add64(v651, cat_w(add_r(splat(344u32 as u32), v652), R([vdupq_n_u32(0); 2])));
									v656 = lda_u32(v613, v645);
									v657 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v645, v67, v656);
									v661 = lda_u32(add64(v657, cat_w(add_r(v623, v652), R([vdupq_n_u32(0); 2]))), v645);
									sta_u32(v655, v645, v661);
									v663 = bic_r(v645, v137);
									v664 = any(&v663);
									if v664 {
										v668 = bsl_r(v663, add_r(v627, splat(1u32 as u32)), v627);
										(v626, v627) = (v663, v668);
										continue 'l87;
									} else {
										break 'b94;
									}
								} else {
									break 'b94;
								}
							} else {
								break 'b94;
							}
						}
						v630 = bic_r(v565, v137);
						v631 = add64(v90, splat64(48u64 as u64));
						v632 = lda_u32(v631, v630);
						v633 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v630, v67, v632);
						v634 = (((base_on(&v630, (v67 as u64)) as u64)) as *const u64).read_unaligned();
						v635 = lda_u32(v631, v630);
						v636 = i3c16e5f1a633fd5b(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v630, v634, v635);
						v638 = lda_u64(add64(v636, splat64(24u64 as u64)), v630);
						v639 = (l64(v633)[first(&v630)] as u64);
						v640 = (l64(v638)[first(&v630)] as u64);
						i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v630, v639, v640);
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
		i2b3110205de104fa(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v13, a0, a1, a2, v61, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `wv_index`, called.
pub(super) unsafe fn i60587a5e29abfcd1(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v30: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<4>;
	let mut v53: R<4>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v10 = (l64(a0)[first(&v1)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v16 = add64(a0, splat64(8u64 as u64));
			v17 = lda_u64(v16, v1);
			v18 = add64(a0, splat64(32u64 as u64));
			v19 = lda_u64(v16, v1);
			v20 = ieec14a7304f7d4a5(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v17, v18, v19, a1);
			(v26, v27, v28, v29) = (v1, v20, v5, splat64((0i64 as i64) as u64));
			'l3: loop {
				v30 = any(&v26);
				if v30 {
					v33 = cne_r(v27, splat(4294967295u32 as u32));
					v34 = and_r(v26, v33);
					v35 = any(&v34);
					if v35 {
						'b11: {
							v39 = ceq_r(v27, a2);
							v40 = and_r(v34, v39);
							v41 = orr_r(v28, v40);
							v42 = bic_r(v34, v41);
							v43 = any(&v42);
							if v43 {
								v46 = i708ba7a2face432e(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v42, a0, v27);
								v47 = v46;
								v48 = and_r(v42, v47);
								v50 = bsl_w(v48, add64(v29, splat64((1i64 as i64) as u64)), v29);
								v53 = v50;
								break 'b11;
							} else {
								v53 = v29;
								break 'b11;
							}
						}
						if v43 {
							v55 = i86b3ec673fa41e38(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v42, a0, a1, v27);
							v56 = bsl_r(v42, v55, v27);
							(v26, v27, v28, v29) = (v42, v56, v41, v53);
							continue 'l3;
						} else {
							v24 = v53;
							break 'b4;
						}
					} else {
						v24 = v29;
						break 'b4;
					}
				} else {
					v24 = v29;
					break 'b4;
				}
			}
		} else {
			v22 = i5aeb7e793909466e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v10, a1, a2);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `runs_net_at`, called.
#[inline]
pub(super) unsafe fn i608a6bcb7616946d(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: u64;
	let mut v8: u64;
	let mut v12: R<2>;
	v1 = k;
	v6 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
	v8 = a0.wrapping_add(((v6 as u64)));
	v12 = { let a = at(0u64.wrapping_add((v8 as u64)), a1, 4); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v1); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
	return v12;
}

/// `replace_rows_clear_items_inner`, called.
pub(super) unsafe fn i60cf08140ae853f1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
								v145 = i38ea60f592ff8f1c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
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

/// `clif_rel_group`, called.
pub(super) unsafe fn i60f67929296d798f(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: u32, a3: R<4>) -> R<4> {
	let mut v3: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v25: u32;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: u32;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<4>;
	let mut v51: R<4>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<4>;
	let mut v82: R<4>;
	'b5: {
		v3 = k;
		v18 = (l64(a0)[first(&v3)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v3, v20);
		v22 = any(&v21);
		if v22 {
			v24 = lo::<2, 4>(a3);
			v25 = a1.wrapping_add(112u32);
			v28 = lda_u32(add64(a0, splat64(((v25 as u64)) as u64)), v3);
			v30 = v28;
			v32 = (v25 & ((18446744073709551608u64 as u32)));
			v34 = add_r(splat(v32 as u32), mul_r(v30, splat(8u32 as u32)));
			v36 = add_r(v34, splat(a2.wrapping_mul(120u32) as u32));
			v40 = lda_u32(add64(a0, cat_w(add_r(v36, splat(36u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
			v45 = cne_r(and_r(eq64(cat_w(v40, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
			v46 = bic_r(v3, v45);
			v47 = any(&v46);
			if v47 {
				v56 = lda_u32(add64(a0, cat_w(add_r(v36, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v46);
				v57 = and_r(v24, v56);
				v58 = add_r(v36, splat(32u32 as u32));
				v61 = lda_u32(add64(a0, cat_w(v58, R([vdupq_n_u32(0); 2]))), v46);
				v63 = v61;
				v65 = and_r(v58, splat(((18446744073709551612u64 as u32)) as u32));
				v67 = add_r(v65, mul_r(v63, splat(4u32 as u32)));
				v69 = add_r(v67, R(core::array::from_fn(|r| vshlq_u32(v57.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))));
				v72 = lda_u32(add64(a0, cat_w(v69, R([vdupq_n_u32(0); 2]))), v46);
				v76 = lda_u32(add64(a0, cat_w(add_r(v69, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v46);
				v77 = sub_r(v76, v72);
				v79 = shl64(cat_w(v72, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
				v82 = bsl_w(v46, orr_r(v79, cat_w(v77, R([vdupq_n_u32(0); 2]))), splat64(0u64 as u64));
				v51 = v82;
				break 'b5;
			} else {
				v51 = splat64(0u64 as u64);
				break 'b5;
			}
		} else {
			v49 = i26df07c3fba1f1ee(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v18, a1, a2, a3);
			v51 = v49;
			break 'b5;
		}
	}
	return v51;
}

/// `order_open_items_inner`, called.
pub(super) unsafe fn i612f4cde66bb8350(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<4>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v103: R<2>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v108: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v140: R<2>;
	let mut v144: R<4>;
	let mut v145: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v157: R<4>;
	let mut v159: R<2>;
	let mut v162: R<4>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v180: R<2>;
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
		ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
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
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v68, 176);
					v74 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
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
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v96);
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
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 2])), v114);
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
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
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
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 2])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = ia5cbe01a05f5f331(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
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
							v174 = (words2(v172)[first(&v96)] as u32);
							ibf5136c66a4350a4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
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
				i19600c61c2351d0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i4f5ecc3dfe0ec84c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `semi_change_header_inner`, called.
pub(super) unsafe fn i6133db56c08ecc8d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v36: R<2>;
	let mut v76: u32;
	let mut v78: u32;
	let mut v79: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v83: u64;
	let mut v86: u32;
	let mut v90: u32;
	let mut v94: u64;
	let mut v97: u64;
	let mut v103: u64;
	let mut v104: u64;
	let mut v105: u64;
	let mut v108: R<2>;
	let mut v113: u32;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v120: u32;
	let mut v121: bool;
	let mut v124: R<2>;
	let mut v136: R<2>;
	let mut v132: u32;
	let mut v134: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v137: R<2>;
	let mut v139: u64;
	let mut v140: u32;
	let mut v146: u64;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u64;
	let mut v152: u64;
	let mut v154: u32;
	let mut v155: u64;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v160: u64;
	let mut v164: u32;
	let mut v169: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v174: u32;
	let mut v175: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v190: u32;
	let mut v191: u64;
	let mut v194: u32;
	let mut v195: u64;
	let mut v198: u32;
	let mut v199: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v222: u32;
	let mut v223: u64;
	let mut v226: u32;
	let mut v227: u64;
	let mut v230: u32;
	let mut v231: u64;
	let mut v234: u32;
	let mut v235: u64;
	let mut v238: u32;
	let mut v239: u64;
	let mut v242: u32;
	let mut v243: u64;
	let mut v246: u32;
	let mut v247: u64;
	let mut v250: u32;
	let mut v251: u64;
	let mut v254: u32;
	let mut v255: u64;
	let mut v258: u32;
	let mut v259: u64;
	let mut v262: u32;
	let mut v263: u64;
	let mut v266: u32;
	let mut v267: u64;
	let mut v270: u32;
	let mut v271: u64;
	let mut v274: u32;
	let mut v275: u64;
	let mut v278: u32;
	let mut v279: u64;
	let mut v282: u32;
	let mut v283: u64;
	let mut v286: u32;
	let mut v287: u64;
	let mut v290: u32;
	let mut v291: u64;
	let mut v294: u32;
	let mut v295: u64;
	let mut v298: u32;
	let mut v299: u64;
	let mut v300: u64;
	let mut v301: u32;
	let mut v302: u64;
	let mut v304: u64;
	v36 = k;
	v76 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v78 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v79 = (((a3 as u64)) as *const u32).read_unaligned();
	v80 = (cx.fp as u64 + 7936);
	v81 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v83 = (cx.fp as u64 + 37376);
	{ let f = [(v83 as u64); 8]; core::ptr::copy(f[first(&v36)] as *const u8, (v81 as u64) as *mut u8, 176); }
	{ let f = [(v81 as u64); 8]; core::ptr::copy(f[first(&v36)] as *const u8, (v80 as u64) as *mut u8, 176); }
	v86 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, a27);
	if ((v86 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v90 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, v86);
			v94 = a1.wrapping_add((((v86.wrapping_mul(v76) as u64)).wrapping_mul(4u64)));
			v97 = a2.wrapping_add(((v86.wrapping_mul(v78) as u64)));
			v103 = ((v86.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v104 = a4.wrapping_add(v103);
			v105 = a5.wrapping_add(v103);
			v108 = add_r(splat(a27.wrapping_sub(v90).wrapping_mul(8u32) as u32), a28);
			v113 = (((v104.wrapping_add((((0u32.wrapping_add(v79) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v114 = cge_r(v108, splat(v113 as u32));
			v115 = v114;
			v116 = bic_r(v36, v115);
			v117 = any(&v116);
			if v117 {
				'b8: {
					v120 = (((v105.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v121 = (v120 != 0u32);
					if v121 {
						v136 = splat(if v121 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v132 = (((v105.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v134 = bsl_r(v116, splat(if ((v132 != 0u32)) { u32::MAX } else { 0 }), splat(if v121 { u32::MAX } else { 0 }));
						v136 = v134;
						break 'b8;
					}
				}
				v137 = bsl_r(v116, v136, v114);
				v124 = v137;
				break 'b7;
			} else {
				v124 = v114;
				break 'b7;
			}
		}
		v125 = v124;
		v126 = and_r(v36, v125);
		v127 = bic_r(v36, v126);
		v128 = any(&v127);
		if v128 {
			'b13: {
				v139 = v97.wrapping_add(56u64);
				v140 = (((v139 as u64)) as *const u32).read_unaligned();
				if ((((v140.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v146 = v94.wrapping_add(8u64);
					v147 = (((v146 as u64)) as *const u32).read_unaligned();
					v148 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v147);
					v150 = (((v97.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
					v152 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, ((v150 as u32)));
					ifc2f35ed6fb87714(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v148, v152);
					v154 = (((v146 as u64)) as *const u32).read_unaligned();
					v155 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v154);
					v156 = (((v80 as u64)) as *const u64).read_unaligned();
					v157 = (((v146 as u64)) as *const u32).read_unaligned();
					v158 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v156, v157);
					v160 = (((v158.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v155, v160);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			v164 = (((v139 as u64)) as *const u32).read_unaligned();
			if ((((v164.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
				v169 = v94.wrapping_add(16u64);
				v170 = (((v169 as u64)) as *const u32).read_unaligned();
				v171 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v170);
				(((v171.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(1u32);
				v174 = (((v169 as u64)) as *const u32).read_unaligned();
				v175 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v174);
				(((v175.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
				v178 = (((v169 as u64)) as *const u32).read_unaligned();
				v179 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v178);
				(((v179.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
				v182 = (((v169 as u64)) as *const u32).read_unaligned();
				v183 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v182);
				(((v183.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
				v186 = (((v169 as u64)) as *const u32).read_unaligned();
				v187 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v186);
				(((v187.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
				v190 = (((v169 as u64)) as *const u32).read_unaligned();
				v191 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v190);
				(((v191.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
				v194 = (((v169 as u64)) as *const u32).read_unaligned();
				v195 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v194);
				(((v195.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
				v198 = (((v169 as u64)) as *const u32).read_unaligned();
				v199 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v198);
				(((v199.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
				v202 = (((v169 as u64)) as *const u32).read_unaligned();
				v203 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v202);
				(((v203.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
				v206 = (((v169 as u64)) as *const u32).read_unaligned();
				v207 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v206);
				(((v207.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
				v210 = (((v169 as u64)) as *const u32).read_unaligned();
				v211 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v210);
				(((v211.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
				v214 = (((v169 as u64)) as *const u32).read_unaligned();
				v215 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v214);
				(((v215.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
				v218 = (((v169 as u64)) as *const u32).read_unaligned();
				v219 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v218);
				(((v219.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(0u32);
				v222 = (((v169 as u64)) as *const u32).read_unaligned();
				v223 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v222);
				(((v223.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
				v226 = (((v169 as u64)) as *const u32).read_unaligned();
				v227 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v226);
				(((v227.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
				v230 = (((v169 as u64)) as *const u32).read_unaligned();
				v231 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v230);
				(((v231.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
				v234 = (((v169 as u64)) as *const u32).read_unaligned();
				v235 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v234);
				(((v235.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
				v238 = (((v169 as u64)) as *const u32).read_unaligned();
				v239 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v238);
				(((v239.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
				v242 = (((v169 as u64)) as *const u32).read_unaligned();
				v243 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v242);
				(((v243.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
				v246 = (((v169 as u64)) as *const u32).read_unaligned();
				v247 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v246);
				(((v247.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
				v250 = (((v169 as u64)) as *const u32).read_unaligned();
				v251 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v250);
				(((v251.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
				v254 = (((v169 as u64)) as *const u32).read_unaligned();
				v255 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v254);
				(((v255.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
				v258 = (((v169 as u64)) as *const u32).read_unaligned();
				v259 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v258);
				(((v259.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
				v262 = (((v169 as u64)) as *const u32).read_unaligned();
				v263 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v262);
				(((v263.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
				v266 = (((v169 as u64)) as *const u32).read_unaligned();
				v267 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v266);
				(((v267.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
				v270 = (((v169 as u64)) as *const u32).read_unaligned();
				v271 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v270);
				(((v271.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
				v274 = (((v169 as u64)) as *const u32).read_unaligned();
				v275 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v274);
				(((v275.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
				v278 = (((v169 as u64)) as *const u32).read_unaligned();
				v279 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v278);
				(((v279.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
				v282 = (((v169 as u64)) as *const u32).read_unaligned();
				v283 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v282);
				(((v283.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
				v286 = (((v169 as u64)) as *const u32).read_unaligned();
				v287 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v286);
				(((v287.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
				v290 = (((v169 as u64)) as *const u32).read_unaligned();
				v291 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v290);
				(((v291.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
				v294 = (((v169 as u64)) as *const u32).read_unaligned();
				v295 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v294);
				(((v295.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
				v298 = (((v169 as u64)) as *const u32).read_unaligned();
				v299 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v80, v298);
				v300 = (((v80 as u64)) as *const u64).read_unaligned();
				v301 = (((v169 as u64)) as *const u32).read_unaligned();
				v302 = i3c0dacc9cd1ff5cb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v300, v301);
				v304 = (((v302.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				i24c0686000203aaf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, v299, v304);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `sk_count`, called.
pub(super) unsafe fn i6138a34b74782fe1(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: i64) {
	let mut v4: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	v4 = k;
	v14 = lo::<2, 4>(and_r(shr64(a1, (8u64 as u32) % 64), splat64(255u64 as u64)));
	v15 = a0.wrapping_add(336u64);
	v18 = add64(splat64(v15 as u64), mul64(cat_w(v14, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
	v19 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v4, v14), 4);
	v20 = v19;
	v23 = eq64(and_r(a1, splat64(1u64 as u64)), splat64(0u64 as u64));
	v24 = bic_r(v4, v23);
	v26 = bsl_r(v24, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
	{ let i = words2(v14); stj_u32(v4, add_r(v20, mul_r(v26, splat(((a2 as u32)) as u32))), |j| ((0u64.wrapping_add((v15 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
	return ;
}


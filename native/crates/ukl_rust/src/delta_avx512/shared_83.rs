//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `cache_hash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaeafdec4065a955c(cx: Cx, k: R<1>, a0: R<1>, a1: u32, a2: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v26: u32;
	let mut v27: R<2>;
	let mut v39: R<2>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v34: u64;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v50: R<1>;
	let mut v54: u32;
	'b5: {
		v4 = k;
		v14 = (l64(a2)[first(&v4)] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = any(&v17);
		if v18 {
			'b7: {
				if ((0u32 < a1)) {
					(v26, v27) = (0u32, splat64(0u64 as u64));
					'l6: loop {
						v31 = lda_u32(add64(a2, splat64((((v26 as u64)).wrapping_mul(4u64)) as u64)), v4);
						v32 = cat_w(v31, R([vdupq_n_u32(0); 1]));
						v34 = (16u32.wrapping_mul(v26) as u64);
						v36 = orr_r(v27, shl64(v32, (v34 as u32) % 64));
						v37 = any(&v4);
						if v37 {
							v54 = v26.wrapping_add(1u32);
							if v37 {
								if ((v54 < a1)) {
									(v26, v27) = (v54, v36);
									continue 'l6;
								} else {
									v39 = v36;
									break 'b7;
								}
							} else {
								v39 = v36;
								break 'b7;
							}
						} else {
							v39 = v36;
							break 'b7;
						}
					}
				} else {
					v39 = splat64(0u64 as u64);
					break 'b7;
				}
			}
			v40 = cat_w(a0, R([vdupq_n_u32(0); 1]));
			v44 = mul64(eor_r(v40, splat64((((a1 as u64)).wrapping_shl(40u64 as u32)) as u64)), splat64(11400714819323198485u64 as u64));
			v46 = eor_r(v44, mul64(v39, splat64(14029467366897019727u64 as u64)));
			v50 = lo::<1, 2>(shr64(eor_r(v46, shr64(v46, (29u64 as u32) % 64)), (32u64 as u32) % 64));
			v24 = v50;
			break 'b5;
		} else {
			v22 = id95f822006b66a4e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, a0, a1, v14);
			v24 = v22;
			break 'b5;
		}
	}
	return v24;
}

/// `merge_xpasses_more`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaeed6366fab3b9dd(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v6: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v46: R<2>;
	let mut v47: u64;
	let mut v48: u32;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v64: R<2>;
	let mut v68: u32;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v95: R<1>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: u64;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v115: R<2>;
	let mut v119: R<2>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v130: R<2>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v137: R<2>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v149: R<1>;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v156: R<1>;
	let mut v159: R<1>;
	let mut v161: R<1>;
	'b5: {
		v6 = k;
		v18 = (l64(a0)[first(&v6)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v6, v20);
		v22 = (l64(a3)[first(&v6)] as u64);
		v24 = eq64(a3, splat64(v22 as u64));
		v25 = bic_r(v6, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = fla(cx.fp as u64 + 7424, 216);
				v30 = fla(cx.fp as u64 + 14336, 216);
				v31 = any(&v21);
				if v31 {
					i7021436d777a9890(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, a0, a1, a2, false);
					v38 = fla(cx.fp as u64 + 60416, 216);
					cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 60416), iota(0), 216), &v6, 216);
					break 'b6;
				} else {
					i53bcfe37238d97ab(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, v18, a1, a2, false);
					v42 = fla(cx.fp as u64 + 60416, 216);
					cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 60416), iota(0), 216), &v6, 216);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v6, 216);
				v46 = fla(cx.fp as u64 + 21248, 64);
				v47 = a1.wrapping_add(4u64);
				v48 = (((v47 as u64)) as *const u32).read_unaligned();
				v49 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, a0, splat(v48 as u32));
				v50 = fla(cx.fp as u64 + 7636, 216);
				v51 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
				v52 = fla(cx.fp as u64 + 23296, 64);
				v53 = (l64(v49)[first(&v6)] as u64);
				v55 = eq64(v49, splat64(v53 as u64));
				v56 = bic_r(v6, v55);
				v57 = any(&v56);
				if v57 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, v49, v51);
					v60 = fla(cx.fp as u64 + 43520, 64);
					cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 43520), iota(0), 64), &v6, 64);
					break 'b9;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, v53, v51);
					v64 = fla(cx.fp as u64 + 43520, 64);
					cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 43520), iota(0), 64), &v6, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v6, 64);
			v68 = (((v47 as u64)) as *const u32).read_unaligned();
			v69 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, a0, splat(v68 as u32));
			v70 = fla(cx.fp as u64 + 40448, 64);
			cpy(at((cx.fp as u64 + 40448), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v6, 64);
			v72 = ld_u64(((cx.fp as u64 + 40448)) as *const u8, iota(0), 64);
			v74 = lda_u32(add64(v72, splat64(8u64 as u64)), v6);
			v76 = cne_r(v74, splat(0u32 as u32));
			v77 = and_r(v6, v76);
			v78 = bic_r(v6, v77);
			v79 = any(&v78);
			if v79 {
				'b14: {
					v81 = ld_u64(((cx.fp as u64 + 21248)) as *const u8, iota(0), 64);
					cpy(at((cx.fp as u64 + 40448), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v78, 64);
					v83 = ld_u64(((cx.fp as u64 + 40448)) as *const u8, iota(0), 64);
					v85 = lda_u32(add64(v83, splat64(0u64 as u64)), v78);
					v86 = add64(v81, splat64(24u64 as u64));
					v87 = lda_u32(v86, v78);
					v89 = cge_r(v87, v85);
					v90 = and_r(v78, v89);
					v91 = bic_r(v78, v90);
					v92 = any(&v91);
					if v92 {
						v95 = mul_r(splat(16u32 as u32), v87);
						sta_u32(v86, v91, v95);
						v97 = add64(v81, splat64(28u64 as u64));
						v98 = lda_u32(v97, v91);
						sta_u32(v97, v91, eor_r(v98, splat(1u32 as u32)));
						v102 = bsl_r(v91, clt_r(v95, v85), splat(if false { u32::MAX } else { 0 }));
						v105 = v102;
						break 'b14;
					} else {
						v105 = splat(if false { u32::MAX } else { 0 });
						break 'b14;
					}
				}
				'b17: {
					v106 = ld_u64(((cx.fp as u64 + 21248)) as *const u8, iota(0), 64);
					v107 = fla(cx.fp as u64 + 26112, 216);
					v108 = (l64(v29)[first(&v78)] as u64);
					v110 = eq64(v29, splat64(v108 as u64));
					v111 = bic_r(v78, v110);
					v112 = any(&v111);
					if v112 {
						i340c94a7d510101f(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v78, v29);
						v115 = fla(cx.fp as u64 + 56320, 216);
						cpy(at((cx.fp as u64 + 26112), iota(0), 216), at((cx.fp as u64 + 56320), iota(0), 216), &v78, 216);
						break 'b17;
					} else {
						i7f1844a86b64a491(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v78, v108);
						v119 = fla(cx.fp as u64 + 56320, 216);
						cpy(at((cx.fp as u64 + 26112), iota(0), 216), at((cx.fp as u64 + 56320), iota(0), 216), &v78, 216);
						break 'b17;
					}
				}
				'b20: {
					v122 = ld_u32(((cx.fp as u64 + 26112)) as *const u8, iota(0), 216);
					v123 = fla(cx.fp as u64 + 33024, 216);
					if v112 {
						i340c94a7d510101f(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v78, v29);
						v126 = fla(cx.fp as u64 + 56320, 216);
						cpy(at((cx.fp as u64 + 33024), iota(0), 216), at((cx.fp as u64 + 56320), iota(0), 216), &v78, 216);
						break 'b20;
					} else {
						i7f1844a86b64a491(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v78, v108);
						v130 = fla(cx.fp as u64 + 56320, 216);
						cpy(at((cx.fp as u64 + 33024), iota(0), 216), at((cx.fp as u64 + 56320), iota(0), 216), &v78, 216);
						break 'b20;
					}
				}
				'b23: {
					v134 = ld_u32(((cx.fp as u64 + 33024).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v135 = add_r(v122, v134);
					cpy(at((cx.fp as u64 + 40448), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v78, 64);
					v137 = ld_u64(((cx.fp as u64 + 40448)) as *const u8, iota(0), 64);
					v139 = lda_u32(add64(v137, splat64(4u64 as u64)), v78);
					v140 = mul_r(v135, v139);
					v141 = add64(v106, splat64(32u64 as u64));
					v142 = lda_u32(v141, v78);
					v144 = cge_r(v142, v140);
					v145 = and_r(v78, v144);
					v146 = bic_r(v78, v145);
					v147 = any(&v146);
					if v147 {
						v149 = mul_r(splat(16u32 as u32), v142);
						sta_u32(v141, v146, v149);
						v151 = add64(v106, splat64(36u64 as u64));
						v152 = lda_u32(v151, v146);
						sta_u32(v151, v146, eor_r(v152, splat(1u32 as u32)));
						v156 = bsl_r(v146, clt_r(v149, v140), splat(if false { u32::MAX } else { 0 }));
						v159 = v156;
						break 'b23;
					} else {
						v159 = splat(if false { u32::MAX } else { 0 });
						break 'b23;
					}
				}
				v161 = bsl_r(v78, orr_r(v105, v159), splat(if false { u32::MAX } else { 0 }));
				v35 = v161;
				break 'b5;
			} else {
				v35 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v33 = ie924f44b1e966dd3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v18, a1, a2, v22, a4, a5);
			v35 = v33;
			break 'b5;
		}
	}
	return v35;
}

/// `wave_filter_scan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaeee08a6175b423c(cx: Cx) {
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
	ieae64e053e30b73d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `enc_form`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaef2f9e7b7d3d837(cx: Cx, k: R<1>, a0: R<1>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<2>;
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

/// `merge_xpasses_again_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf08136bafe6775c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v5: R<1>;
	let mut v34: R<1>;
	let mut v36: u32;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v84: R<1>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v118: u64;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v127: R<2>;
	let mut v128: R<1>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<1>;
	let mut v137: R<2>;
	let mut v138: u64;
	let mut v139: u64;
	let mut v140: u64;
	let mut v141: u64;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v154: bool;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v162: R<1>;
	let mut v166: R<2>;
	let mut v167: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v196: R<1>;
	let mut v173: R<1>;
	let mut v177: R<2>;
	let mut v178: R<1>;
	let mut v181: R<2>;
	let mut v182: u64;
	let mut v183: u64;
	let mut v184: u64;
	let mut v185: u64;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: u32;
	v5 = k;
	v34 = R([vdupq_n_u32(0); 1]);
	v36 = 0u32;
	v44 = (l64(a3)[first(&v5)] as u64);
	v46 = eq64(a3, splat64(v44 as u64));
	v47 = bic_r(v5, v46);
	v48 = any(&v47);
	if v48 {
		v50 = (cx.fp as u64 + 7680);
		v51 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v53 = (cx.fp as u64 + 37376);
		{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v51 as u64) as *mut u8, 176); }
		{ let f = [(v51 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v50 as u64) as *mut u8, 176); }
		v57 = cne_r(a27, splat(0u32 as u32));
		v58 = and_r(v5, v57);
		v59 = bic_r(v5, v58);
		v60 = any(&v59);
		if v60 {
			(v66, v67, v68, v69) = (v59, splat(0u32 as u32), splat(v36 as u32), splat(v36 as u32));
			'l5: loop {
				'b10: {
					v70 = any(&v66);
					if v70 {
						v74 = lda_u32(add64(a3, splat64(8u64 as u64)), v66);
						v76 = clt_r(v67, v74);
						v77 = and_r(v66, v76);
						v78 = any(&v77);
						if v78 {
							'b15: {
								v84 = mul_r(v67, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v86 = mul64(cat_w(v84, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v87 = add64(splat64(a4 as u64), v86);
								v88 = add64(splat64(a5 as u64), v86);
								v89 = lda_u32(a3, v77);
								v94 = lda_u32(add64(v87, mul64(cat_w(add_r(splat(32u32 as u32), v89), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v77);
								v95 = ceq_r(v94, splat(0u32 as u32));
								v96 = v95;
								v97 = bic_r(v77, v96);
								v98 = any(&v97);
								if v98 {
									v102 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v97, v84), 4);
									v103 = cne_r(v102, splat(0u32 as u32));
									v104 = v103;
									v105 = bic_r(v97, v104);
									v107 = ld_u32(base_on(&v105, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v105, v84), 4);
									v110 = bsl_r(v97, orr_r(v103, cne_r(v107, splat(0u32 as u32))), v95);
									v113 = v110;
									break 'b15;
								} else {
									v113 = v95;
									break 'b15;
								}
							}
							'b18: {
								v114 = v113;
								v115 = and_r(v77, v114);
								v116 = any(&v115);
								if v116 {
									v118 = (l64(v87)[first(&v115)] as u64);
									i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v115, v118, a3, 0u32);
									v122 = v115;
									break 'b18;
								} else {
									v122 = v34;
									break 'b18;
								}
							}
							'b23: {
								v123 = bic_r(v77, v122);
								v124 = bic_r(v123, v58);
								v125 = any(&v124);
								if v125 {
									'b24: {
										v127 = add64(a3, splat64(12u64 as u64));
										v128 = lda_u32(v127, v124);
										v132 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v67, v128), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										v133 = add64(a3, splat64(16u64 as u64));
										v134 = lda_u32(v133, v124);
										v137 = add64(splat64(a2 as u64), cat_w(mul_r(v67, v134), R([vdupq_n_u32(0); 1])));
										v138 = (l64(v132)[first(&v124)] as u64);
										v139 = (l64(v137)[first(&v124)] as u64);
										v140 = (l64(v87)[first(&v124)] as u64);
										v141 = (l64(v88)[first(&v124)] as u64);
										v142 = iaeed6366fab3b9dd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v124, splat64(v50 as u64), v138, v139, a3, v140, v141);
										v143 = lda_u32(a3, v124);
										v147 = add64(v87, mul64(cat_w(add_r(splat(32u32 as u32), v143), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										v148 = v142;
										v149 = and_r(v124, v148);
										v150 = bic_r(v124, v148);
										v152 = bsl_r(v150, splat(0u32 as u32), bsl_r(v149, splat(1u32 as u32), v68));
										sta_u32(v147, v124, v152);
										v154 = any(&v149);
										if v154 {
											v162 = lda_u32(a3, v149);
											v166 = add64(v87, mul64(cat_w(add_r(splat(160u32 as u32), v162), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											v167 = lda_u32(v166, v149);
											sta_u32(v166, v149, add_r(v167, splat(1u32 as u32)));
											break 'b24;
										} else {
											break 'b24;
										}
									}
									'b29: {
										if v154 {
											v173 = lda_u32(v127, v149);
											v177 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v67, v173), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											v178 = lda_u32(v133, v149);
											v181 = add64(splat64(a2 as u64), cat_w(mul_r(v67, v178), R([vdupq_n_u32(0); 1])));
											v182 = (l64(v177)[first(&v149)] as u64);
											v183 = (l64(v181)[first(&v149)] as u64);
											v184 = (l64(v87)[first(&v149)] as u64);
											v185 = (l64(v88)[first(&v149)] as u64);
											v186 = i1dfb350156000b4d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v149, splat64(v50 as u64), v182, v183, a3, v184, v185);
											v187 = bsl_r(v149, v186, v69);
											v190 = v187;
											break 'b29;
										} else {
											v190 = v69;
											break 'b29;
										}
									}
									v191 = bsl_r(v150, splat(0u32 as u32), v190);
									v192 = (words1(v191)[first(&v124)] as u32);
									i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v124, v140, a3, v192);
									(v157, v158) = (v152, v191);
									break 'b23;
								} else {
									(v157, v158) = (v68, v69);
									break 'b23;
								}
							}
							v159 = bic_r(v77, v58);
							v160 = any(&v159);
							if v160 {
								v196 = bsl_r(v159, add_r(v67, splat(1u32 as u32)), v67);
								(v66, v67, v68, v69) = (v159, v196, v157, v158);
								continue 'l5;
							} else {
								break 'b10;
							}
						} else {
							break 'b10;
						}
					} else {
						break 'b10;
					}
				}
				if v60 {
					i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v59, a5, a3);
					return ;
				} else {
					return ;
				}
			}
		} else {
			return ;
		}
	} else {
		iaaac327efdb498b5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, a1, a2, v44, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `ic_run_start`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf50a313f1e82a51(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v7: R<1>;
	let mut v10: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v26: u32;
	let mut v29: u32;
	let mut v30: bool;
	let mut v32: u64;
	let mut v33: R<2>;
	let mut v34: u64;
	let mut v35: R<2>;
	let mut v39: R<1>;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v66: R<1>;
	let mut v68: u64;
	let mut v71: u64;
	'b3: {
		v7 = k;
		v10 = 0u32;
		v16 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v20 = cge_r(a1, splat(v18 as u32));
		v21 = and_r(v7, v20);
		v22 = bic_r(v7, v20);
		v23 = any(&v21);
		if v23 {
			v26 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v29 = v26;
			break 'b3;
		} else {
			v29 = v10;
			break 'b3;
		}
	}
	'b8: {
		v30 = any(&v22);
		if v30 {
			'b9: {
				v32 = ie43f0ca3111f43ba(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v22, a0);
				v33 = cat_w(a1, R([vdupq_n_u32(0); 1]));
				v34 = (v16 as u64);
				v35 = mul64(v33, splat64(v34 as u64));
				if ((v16 == 0u32)) {
					v44 = 0u64;
					break 'b9;
				} else {
					if ((v16 >= 64u32)) {
						v68 = (!0u64);
						v44 = v68;
						break 'b9;
					} else {
						v71 = 1u64.wrapping_shl(v34 as u32).wrapping_sub(1u64);
						v44 = v71;
						break 'b9;
					}
				}
			}
			v46 = lo::<1, 2>(shr64(v35, (6u64 as u32) % 64));
			v48 = lo::<1, 2>(and_r(v35, splat64(63u64 as u64)));
			v49 = mul_r(splat(8u32 as u32), v46);
			v52 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v22, v49), 1);
			v53 = add_r(v49, splat(8u32 as u32));
			v56 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v22, v53), 1);
			v58 = shrv64(v52, and_r(lo::<1, 2>(cat_w(v48, R([vdupq_n_u32(0); 1]))), splat(63)));
			v59 = shl64(v56, (1u64 as u32) % 64);
			v66 = bsl_r(v22, (lo::<1, 2>(and_r(orr_r(v58, shlv64(v59, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v48), R([vdupq_n_u32(0); 1]))), splat(63)))), splat64(v44 as u64)))), splat(v29 as u32));
			v39 = v66;
			break 'b8;
		} else {
			v39 = splat(v29 as u32);
			break 'b8;
		}
	}
	return v39;
}

/// `wave_head_write`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf5706066652848a(cx: Cx) {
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
	i0319d6521ebcba9a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `cache_commit_commit_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf5f174ff4cf4366(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v8: R<1>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v78: R<1>;
	let mut v83: u32;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<1>;
	let mut v106: R<1>;
	let mut v102: u32;
	let mut v104: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v107: R<1>;
	let mut v110: u32;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u64;
	v8 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64 + 7936);
	v51 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64 + 37888);
	{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v51 as u64) as *mut u8, 176); }
	{ let f = [(v51 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v50 as u64) as *mut u8, 176); }
	v56 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v8, a5, a3, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v60 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v8, a5, a3, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v78 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(16u32) as u32), a28);
			v83 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v84 = cge_r(v78, splat(v83 as u32));
			v85 = v84;
			v86 = bic_r(v8, v85);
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
		v96 = and_r(v8, v95);
		v97 = bic_r(v8, v96);
		v98 = any(&v97);
		if v98 {
			v110 = (((v64.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v111 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v97, v50, v110);
			v112 = v111.wrapping_add(328u64);
			v113 = (((v67 as u64)) as *const u64).read_unaligned();
			(((v112 as u64)) as *mut u64).write_unaligned(v113);
			(((v111.wrapping_add(336u64) as u64)) as *mut u64).write_unaligned(0u64);
			return ;
		} else {
			return ;
		}
	}
}

/// `wv_map_holds`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf8891b17b282ec9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: R<1>, a5: u64, a6: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v14: R<1>;
	let mut v21: bool;
	let mut v25: u64;
	let mut v26: u64;
	let mut v28: u32;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v68: bool;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v100: R<1>;
	let mut v104: R<1>;
	let mut v105: R<2>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v108: R<1>;
	let mut v82: R<2>;
	let mut v86: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v114: bool;
	let mut v97: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v127: R<2>;
	let mut v131: R<2>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v142: R<1>;
	'b4: {
		v2 = k;
		v14 = R([vdupq_n_u32(0); 1]);
		v21 = false;
		v25 = (((a2.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v26 = (((a2 as u64)) as *const u64).read_unaligned();
		v28 = (((a2.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v30 = sub_r(and_r(a4, splat(268435455u32 as u32)), splat(1u32 as u32));
		v33 = cne_r(and_r(a4, splat(2147483648u32 as u32)), splat(0u32 as u32));
		v34 = and_r(v2, v33);
		v35 = any(&v34);
		if v35 {
			v37 = mul_r(splat(8u32 as u32), v30);
			v40 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v37, splat(0u32 as u32))));
			v43 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v34, v40), 1);
			v47 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v43), splat(2u32 as u32))));
			v50 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v34, v47), 1);
			v53 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v37, splat(1u32 as u32))));
			v56 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v34, v53), 1);
			(v64, v65, v66, v67) = (v34, splat(0u32 as u32), splat(if v21 { u32::MAX } else { 0 }), v14);
			'l3: loop {
				'b11: {
					v68 = any(&v64);
					if v68 {
						v77 = clt_r(v65, a6);
						v78 = and_r(v64, v77);
						v79 = any(&v78);
						if v79 {
							v82 = i49105800d14d184e(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v78, splat64(a0 as u64), splat64(a1 as u64), v43, v50, v56, v65);
							v86 = ld_u64((0u64.wrapping_add((a5 as u64))) as *const u8, ix_on(v78, v65), 8);
							v88 = ne64(v82, v86);
							v89 = and_r(v78, v88);
							v90 = bsl_r(v89, splat(if false { u32::MAX } else { 0 }), v66);
							v91 = orr_r(v67, v89);
							v92 = bic_r(v78, v91);
							v93 = any(&v92);
							if v93 {
								v97 = bsl_r(v92, add_r(v65, splat(1u32 as u32)), v65);
								(v64, v65, v66, v67) = (v92, v97, v90, v91);
								continue 'l3;
							} else {
								(v70, v71) = (v91, v90);
								break 'b11;
							}
						} else {
							(v70, v71) = (v67, v66);
							break 'b11;
						}
					} else {
						(v70, v71) = (v67, v66);
						break 'b11;
					}
				}
				v72 = bic_r(v34, v70);
				v73 = bsl_r(v72, splat(if true { u32::MAX } else { 0 }), v71);
				v74 = orr_r(v70, v72);
				(v59, v60) = (v74, v73);
				break 'b4;
			}
		} else {
			(v59, v60) = (v14, splat(if v21 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	'b13: {
		v61 = bic_r(v2, v59);
		v62 = any(&v61);
		if v62 {
			v100 = add_r(splat(v28 as u32), a3);
			v104 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v61, v100), 4);
			v105 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v61, a0, v104);
			(v110, v111, v112, v113) = (v61, splat(0u32 as u32), v60, v59);
			'l12: loop {
				'b20: {
					v114 = any(&v110);
					if v114 {
						v122 = clt_r(v111, a6);
						v123 = and_r(v110, v122);
						v124 = any(&v123);
						if v124 {
							v127 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v123, v105, v30, v111);
							v131 = ld_u64((0u64.wrapping_add((a5 as u64))) as *const u8, ix_on(v123, v111), 8);
							v133 = ne64(v127, v131);
							v134 = and_r(v123, v133);
							v135 = bsl_r(v134, splat(if false { u32::MAX } else { 0 }), v112);
							v136 = orr_r(v113, v134);
							v137 = bic_r(v123, v136);
							v138 = any(&v137);
							if v138 {
								v142 = bsl_r(v137, add_r(v111, splat(1u32 as u32)), v111);
								(v110, v111, v112, v113) = (v137, v142, v135, v136);
								continue 'l12;
							} else {
								(v116, v117) = (v136, v135);
								break 'b20;
							}
						} else {
							(v116, v117) = (v113, v112);
							break 'b20;
						}
					} else {
						(v116, v117) = (v113, v112);
						break 'b20;
					}
				}
				v118 = bic_r(v61, v116);
				v119 = bsl_r(v118, splat(if true { u32::MAX } else { 0 }), v117);
				v108 = v119;
				break 'b13;
			}
		} else {
			v108 = v60;
			break 'b13;
		}
	}
	return v108;
}

/// `merge_enckeys_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf94a994e62306bd(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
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
				v23 = fla(cx.fp as u64 + 7424, 216);
				v24 = fla(cx.fp as u64 + 14336, 216);
				v25 = any(&v15);
				if v25 {
					i7021436d777a9890(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, a1, a2, false);
					v32 = fla(cx.fp as u64 + 52736, 216);
					cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 52736), iota(0), 216), &v2, 216);
					break 'b6;
				} else {
					i53bcfe37238d97ab(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v12, a1, a2, false);
					v36 = fla(cx.fp as u64 + 52736, 216);
					cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 52736), iota(0), 216), &v2, 216);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v2, 216);
				v40 = fla(cx.fp as u64 + 21248, 64);
				v41 = a1.wrapping_add(4u64);
				v42 = (((v41 as u64)) as *const u32).read_unaligned();
				v43 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, splat(v42 as u32));
				v44 = fla(cx.fp as u64 + 7636, 216);
				v45 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
				v46 = fla(cx.fp as u64 + 23296, 64);
				v47 = (l64(v43)[first(&v2)] as u64);
				v49 = eq64(v43, splat64(v47 as u64));
				v50 = bic_r(v2, v49);
				v51 = any(&v50);
				if v51 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v43, v45);
					v54 = fla(cx.fp as u64 + 35840, 64);
					cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v2, 64);
					break 'b9;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v47, v45);
					v58 = fla(cx.fp as u64 + 35840, 64);
					cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v2, 64);
					break 'b9;
				}
			}
			'b12: {
				cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v2, 64);
				v62 = (((v41 as u64)) as *const u32).read_unaligned();
				v63 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, splat(v62 as u32));
				v64 = fla(cx.fp as u64 + 25600, 104);
				v66 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v67 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, splat(v66 as u32));
				v68 = fla(cx.fp as u64 + 32768, 64);
				cpy(at((cx.fp as u64 + 32768), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v2, 64);
				v70 = ld_u64(((cx.fp as u64 + 32768)) as *const u8, iota(0), 64);
				v72 = lda_u32(add64(v70, splat64(4u64 as u64)), v2);
				v73 = fla(cx.fp as u64 + 28928, 104);
				v74 = (l64(v67)[first(&v2)] as u64);
				v76 = eq64(v67, splat64(v74 as u64));
				v77 = bic_r(v2, v76);
				v78 = (l64(v23)[first(&v2)] as u64);
				v80 = eq64(v23, splat64(v78 as u64));
				v81 = bic_r(v2, v80);
				v82 = orr_r(v77, v81);
				v83 = any(&v82);
				if v83 {
					i71baf4180ce35681(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v67, v23, v72);
					v86 = fla(cx.fp as u64 + 58880, 104);
					cpy(at((cx.fp as u64 + 28928), iota(0), 104), at((cx.fp as u64 + 58880), iota(0), 104), &v2, 104);
					break 'b12;
				} else {
					i5eacafd75abd4e11(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v74, v78, v72);
					v90 = fla(cx.fp as u64 + 58880, 104);
					cpy(at((cx.fp as u64 + 28928), iota(0), 104), at((cx.fp as u64 + 58880), iota(0), 104), &v2, 104);
					break 'b12;
				}
			}
			cpy(at((cx.fp as u64 + 25600), iota(0), 104), at((cx.fp as u64 + 28928), iota(0), 104), &v2, 104);
			cpy(at((cx.fp as u64 + 32768), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v2, 64);
			v95 = ld_u64(((cx.fp as u64 + 32768)) as *const u8, iota(0), 64);
			v97 = lda_u32(add64(v95, splat64(8u64 as u64)), v2);
			v99 = cne_r(v97, splat(0u32 as u32));
			v100 = bic_r(v2, v99);
			v101 = fla(cx.fp as u64 + 25676, 104);
			v102 = ld_u32(((cx.fp as u64 + 25676)) as *const u8, iota(0), 104);
			v103 = mul_r(splat(2u32 as u32), v102);
			v104 = fla(cx.fp as u64 + 25692, 104);
			v105 = ld_u32(((cx.fp as u64 + 25692)) as *const u8, iota(0), 104);
			v107 = bsl_r(v100, mul_r(v103, v105), splat(0u32 as u32));
			v29 = v107;
			break 'b5;
		} else {
			v27 = i13903eefdf25b489(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v12, a1, a2, v16, a4, a5);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `sk_reading`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf9f0a7c57289811(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u64) -> R<1> {
	let mut v8: R<1>;
	let mut v14: u32;
	let mut v15: u64;
	let mut v20: i64;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v48: R<1>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: u32;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v82: u32;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: u32;
	let mut v122: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v134: u32;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v164: R<1>;
	let mut v165: R<2>;
	let mut v166: R<1>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v160: bool;
	let mut v169: bool;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v220: R<2>;
	let mut v229: R<1>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<2>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v190: R<2>;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v235: bool;
	let mut v227: bool;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: bool;
	let mut v203: R<2>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<2>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v444: u64;
	let mut v449: R<1>;
	let mut v254: R<2>;
	let mut v256: R<2>;
	let mut v257: R<1>;
	let mut v259: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v240: R<1>;
	let mut v242: R<2>;
	let mut v297: R<1>;
	let mut v298: R<2>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v270: R<2>;
	let mut v273: R<2>;
	let mut v276: R<2>;
	let mut v303: bool;
	let mut v295: bool;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: bool;
	let mut v279: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v340: R<2>;
	let mut v343: R<2>;
	let mut v344: bool;
	let mut v309: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v367: R<1>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v348: R<2>;
	let mut v372: bool;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: bool;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v389: R<2>;
	let mut v391: R<2>;
	let mut v392: R<1>;
	let mut v394: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: bool;
	let mut v376: R<1>;
	let mut v377: bool;
	let mut v405: R<2>;
	let mut v413: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v425: R<2>;
	let mut v410: R<2>;
	'b5: {
		v8 = k;
		v14 = 0u32;
		v15 = 0u64;
		v20 = 0i64;
		v27 = fla(cx.fp as u64 + 1024, 24);
		{ let i = words1(iota(0)); stj_u64(v8, splat64(a0 as u64), |j| (((cx.fp as u64 + 1024)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v29 = fla(cx.fp as u64 + 1032, 24);
		{ let i = words1(iota(0)); stj_u32(v8, a1, |j| (((cx.fp as u64 + 1032)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v31 = fla(cx.fp as u64 + 1036, 24);
		{ let i = words1(iota(0)); stj_u32(v8, a2, |j| (((cx.fp as u64 + 1036)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v33 = fla(cx.fp as u64 + 1040, 24);
		{ let i = words1(iota(0)); stj_u8(v8, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 1040)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v35 = i0780e4356237e18f(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v8, v27);
		v38 = cne_r(v35, splat(1u32 as u32));
		v39 = and_r(v8, v38);
		v40 = bic_r(v8, v39);
		v41 = any(&v40);
		if v41 {
			'b7: {
				v43 = i0780e4356237e18f(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v40, v27);
				v44 = v43;
				v45 = i2cd14cb68ea2a79e(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v40, v27);
				if v41 {
					(v50, v51, v52, v53, v54, v55) = (splat64(v15 as u64), splat64(v15 as u64), splat64(0u64 as u64), splat(v14 as u32), splat(0u32 as u32), 0u32);
					'l6: loop {
						v56 = i0780e4356237e18f(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v40, v27);
						v57 = v56;
						v59 = cgt_r(v57, splat(40u32 as u32));
						v60 = and_r(v40, v59);
						v61 = bic_r(v40, v59);
						v62 = bsl_w(v60, splat64(0u64 as u64), v50);
						v66 = bsl_w(v61, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(sub_r(splat(40u32 as u32), v57), R([vdupq_n_u32(0); 1]))), splat(63))), v62);
						v67 = bsl_w(v40, v66, v51);
						v68 = add64(v52, v67);
						v70 = ceq_r(v57, splat(0u32 as u32));
						v71 = and_r(v40, v70);
						v72 = bic_r(v40, v70);
						v74 = bsl_r(v72, splat(0u32 as u32), bsl_r(v71, splat(1u32 as u32), v53));
						v75 = add_r(v54, v74);
						if v41 {
							v82 = v55.wrapping_add(1u32);
							if v41 {
								if ((v82 < 256u32)) {
									(v50, v51, v52, v53, v54, v55) = (v66, v67, v68, v74, v75, v82);
									continue 'l6;
								} else {
									(v77, v78) = (v68, v75);
									break 'b7;
								}
							} else {
								(v77, v78) = (v68, v75);
								break 'b7;
							}
						} else {
							(v77, v78) = (v68, v75);
							break 'b7;
						}
					}
				} else {
					(v77, v78) = (splat64(0u64 as u64), splat(0u32 as u32));
					break 'b7;
				}
			}
			'b15: {
				if v41 {
					(v90, v91, v92, v93, v94) = (splat64(v20 as u64), splat64(v20 as u64), splat64(0u64 as u64), splat64(v15 as u64), 0u32);
					'l14: loop {
						v95 = i2cd14cb68ea2a79e(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v40, v27);
						v97 = shr64(v95, (1u64 as u32) % 64);
						v102 = bsl_w(v40, eor_r(v97, sub64(R([vdupq_n_u32(0); 2]), and_r(v95, splat64(1u64 as u64)))), v90);
						v104 = sx64((lo::<1, 2>(v102)));
						v106 = lt64s(v104, splat64((0i64 as i64) as u64));
						v107 = and_r(v40, v106);
						v108 = bic_r(v40, v106);
						v111 = bsl_w(v108, v104, bsl_w(v107, sub64(R([vdupq_n_u32(0); 2]), v104), v91));
						v112 = v111;
						v114 = add64(v92, mul64(v112, v112));
						v116 = lt64(v114, v92);
						v117 = and_r(v40, v116);
						v118 = bic_r(v40, v116);
						v120 = bsl_w(v118, v114, bsl_w(v117, splat64(18446744073709551615u64 as u64), v93));
						if v41 {
							v134 = v94.wrapping_add(1u32);
							if v41 {
								if ((v134 < 256u32)) {
									(v90, v91, v92, v93, v94) = (v102, v111, v120, v120, v134);
									continue 'l14;
								} else {
									v122 = v120;
									break 'b15;
								}
							} else {
								v122 = v120;
								break 'b15;
							}
						} else {
							v122 = v120;
							break 'b15;
						}
					}
				} else {
					v122 = splat64(0u64 as u64);
					break 'b15;
				}
			}
			v123 = i2cd14cb68ea2a79e(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v40, v27);
			v124 = cne_r(ld_u8(((cx.fp as u64 + 1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
			v126 = ceq_r(v124, R([vdupq_n_u32(0); 1]));
			v127 = and_r(v40, v126);
			v128 = orr_r(v39, v127);
			v129 = bic_r(v40, v128);
			v130 = any(&v129);
			if v130 {
				'b30: {
					v143 = ceq_r(v44, splat(0u32 as u32));
					v144 = and_r(v129, v143);
					v145 = bic_r(v129, v143);
					v146 = any(&v144);
					if v146 {
						v150 = lt64(splat64(64u64 as u64), v123);
						v151 = and_r(v144, v150);
						v152 = orr_r(v128, v151);
						v153 = bic_r(v144, v152);
						v154 = any(&v153);
						if v154 {
							(v164, v165, v166, v167, v168) = (v153, splat64(0u64 as u64), splat(v14 as u32), splat64((0i64 as i64) as u64), splat64(0u64 as u64));
							'l31: loop {
								v169 = any(&v164);
								if v169 {
									v171 = lt64(v165, v123);
									v172 = v171;
									v173 = and_r(v164, v172);
									v174 = cne_r(ld_u8(((cx.fp as u64 + 1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
									v176 = and_r(v171, v174);
									v177 = and_r(v164, v176);
									v178 = any(&v177);
									if v178 {
										v181 = i2cd14cb68ea2a79e(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v177, v27);
										v182 = i2cd14cb68ea2a79e(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v177, v27);
										v185 = lt64s(splat64((0i64 as i64) as u64), v182);
										v186 = and_r(v177, v185);
										v187 = bic_r(v177, v185);
										v189 = bsl_r(v187, splat(0u32 as u32), bsl_r(v186, splat(1u32 as u32), v166));
										v190 = cat_w(v189, R([vdupq_n_u32(0); 1]));
										v194 = bsl_w(v177, add64(v167, v190), v167);
										v197 = bsl_w(v177, add64(v168, mul64(v182, v182)), v168);
										v198 = bic_r(v177, v152);
										v199 = any(&v198);
										if v199 {
											v203 = bsl_w(v198, add64(v165, splat64(1u64 as u64)), v165);
											(v164, v165, v166, v167, v168) = (v198, v203, v189, v194, v197);
											continue 'l31;
										} else {
											(v157, v158, v159) = (v152, v197, v194);
											break 'b30;
										}
									} else {
										(v157, v158, v159) = (v152, v168, v167);
										break 'b30;
									}
								} else {
									(v157, v158, v159) = (v152, v168, v167);
									break 'b30;
								}
							}
						} else {
							(v157, v158, v159) = (v152, splat64(0u64 as u64), splat64((0i64 as i64) as u64));
							break 'b30;
						}
					} else {
						(v157, v158, v159) = (v128, splat64(0u64 as u64), splat64((0i64 as i64) as u64));
						break 'b30;
					}
				}
				'b38: {
					v160 = any(&v145);
					if v160 {
						'b42: {
							v207 = ceq_r(v44, splat(1u32 as u32));
							v208 = and_r(v145, v207);
							v209 = bic_r(v145, v207);
							v210 = any(&v208);
							if v210 {
								v220 = i2cd14cb68ea2a79e(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v208, v27);
								(v229, v230, v231, v232, v233, v234) = (v208, splat64(0u64 as u64), splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v157, v158);
								'l41: loop {
									'b55: {
										v235 = any(&v229);
										if v235 {
											v244 = lt64(v230, v123);
											v245 = v244;
											v246 = and_r(v229, v245);
											v247 = cne_r(ld_u8(((cx.fp as u64 + 1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
											v249 = and_r(v244, v247);
											v250 = and_r(v229, v249);
											v251 = any(&v250);
											if v251 {
												'b62: {
													v254 = i2cd14cb68ea2a79e(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v250, v27);
													v256 = bsl_w(v250, add64(v231, v254), v231);
													v257 = lt64(splat64(0u64 as u64), v230);
													v259 = and_r(v257, eq64(v254, splat64(0u64 as u64)));
													v262 = orr_r(v259, ge64(v256, splat64(4096u64 as u64)));
													v263 = and_r(v250, v262);
													v264 = bsl_r(v263, splat(if false { u32::MAX } else { 0 }), v232);
													v265 = orr_r(v233, v263);
													v266 = bic_r(v250, v265);
													v267 = any(&v266);
													if v267 {
														v270 = i2cd14cb68ea2a79e(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v266, v27);
														v273 = bsl_w(v266, add64(v234, mul64(v270, v270)), v234);
														v276 = v273;
														break 'b62;
													} else {
														v276 = v234;
														break 'b62;
													}
												}
												if v267 {
													v279 = bsl_w(v266, add64(v230, splat64(1u64 as u64)), v230);
													(v229, v230, v231, v232, v233, v234) = (v266, v279, v256, v264, v265, v276);
													continue 'l41;
												} else {
													(v237, v238, v239) = (v265, v264, v276);
													break 'b55;
												}
											} else {
												(v237, v238, v239) = (v233, v232, v234);
												break 'b55;
											}
										} else {
											(v237, v238, v239) = (v233, v232, v234);
											break 'b55;
										}
									}
									v240 = bic_r(v208, v237);
									v242 = bsl_w(v240, v123, v159);
									(v223, v224, v225, v226) = (v238, v237, v242, v239);
									break 'b42;
								}
							} else {
								(v223, v224, v225, v226) = (splat(if false { u32::MAX } else { 0 }), v157, v159, v158);
								break 'b42;
							}
						}
						v227 = any(&v209);
						if v227 {
							'b61: {
								v283 = ceq_r(v44, splat(2u32 as u32));
								v284 = and_r(v209, v283);
								v285 = bic_r(v209, v283);
								v286 = any(&v284);
								if v286 {
									(v297, v298, v299, v300, v301, v302) = (v284, splat64(0u64 as u64), v223, v224, v225, v226);
									'l60: loop {
										'b71: {
											v303 = any(&v297);
											if v303 {
												v316 = lt64(v298, v123);
												v317 = v316;
												v318 = and_r(v297, v317);
												v319 = cne_r(ld_u8(((cx.fp as u64 + 1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
												v321 = and_r(v316, v319);
												v322 = and_r(v297, v321);
												v323 = any(&v322);
												if v323 {
													v326 = i2cd14cb68ea2a79e(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v322, v27);
													v327 = i2cd14cb68ea2a79e(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v322, v27);
													v329 = ge64(v326, splat64(4294967296u64 as u64));
													v330 = and_r(v322, v329);
													v331 = bsl_r(v330, splat(if false { u32::MAX } else { 0 }), v299);
													v332 = orr_r(v300, v330);
													v333 = bic_r(v322, v332);
													v335 = lt64(splat64(0u64 as u64), v327);
													v336 = and_r(v333, v335);
													v340 = bsl_w(v336, add64(v301, splat64(1u64 as u64)), v301);
													v343 = bsl_w(v336, add64(v302, mul64(v327, v327)), v302);
													v344 = any(&v333);
													if v344 {
														v348 = bsl_w(v333, add64(v298, splat64(1u64 as u64)), v298);
														(v297, v298, v299, v300, v301, v302) = (v333, v348, v331, v332, v340, v343);
														continue 'l60;
													} else {
														(v305, v306, v307, v308) = (v332, v331, v340, v343);
														break 'b71;
													}
												} else {
													(v305, v306, v307, v308) = (v300, v299, v301, v302);
													break 'b71;
												}
											} else {
												(v305, v306, v307, v308) = (v300, v299, v301, v302);
												break 'b71;
											}
										}
										v309 = bic_r(v284, v305);
										v311 = lt64(splat64(1024u64 as u64), v123);
										v312 = and_r(v309, v311);
										v313 = bsl_r(v312, splat(if false { u32::MAX } else { 0 }), v306);
										v314 = orr_r(v305, v312);
										(v291, v292, v293, v294) = (v313, v314, v307, v308);
										break 'b61;
									}
								} else {
									(v291, v292, v293, v294) = (v223, v224, v225, v226);
									break 'b61;
								}
							}
							v295 = any(&v285);
							if v295 {
								'b77: {
									v352 = ceq_r(v44, splat(3u32 as u32));
									v353 = and_r(v285, v352);
									v354 = bic_r(v285, v352);
									v355 = any(&v353);
									if v355 {
										(v367, v368, v369, v370, v371) = (v353, splat64(0u64 as u64), splat64(0u64 as u64), v291, v292);
										'l76: loop {
											'b82: {
												v372 = any(&v367);
												if v372 {
													v379 = lt64(v368, v123);
													v380 = v379;
													v381 = and_r(v367, v380);
													v382 = cne_r(ld_u8(((cx.fp as u64 + 1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
													v384 = and_r(v379, v382);
													v385 = and_r(v367, v384);
													v386 = any(&v385);
													if v386 {
														'b87: {
															v389 = i2cd14cb68ea2a79e(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v385, v27);
															v391 = bsl_w(v385, add64(v369, v389), v369);
															v392 = lt64(splat64(0u64 as u64), v368);
															v394 = and_r(v392, eq64(v389, splat64(0u64 as u64)));
															v397 = orr_r(v394, ge64(v391, splat64(8192u64 as u64)));
															v398 = and_r(v385, v397);
															v399 = bsl_r(v398, splat(if false { u32::MAX } else { 0 }), v370);
															v400 = orr_r(v371, v398);
															v401 = bic_r(v385, v400);
															v402 = any(&v401);
															if v402 {
																v405 = i2cd14cb68ea2a79e(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v401, v27);
																break 'b87;
															} else {
																break 'b87;
															}
														}
														if v402 {
															v410 = bsl_w(v401, add64(v368, splat64(1u64 as u64)), v368);
															(v367, v368, v369, v370, v371) = (v401, v410, v391, v399, v400);
															continue 'l76;
														} else {
															(v374, v375) = (v400, v399);
															break 'b82;
														}
													} else {
														(v374, v375) = (v371, v370);
														break 'b82;
													}
												} else {
													(v374, v375) = (v371, v370);
													break 'b82;
												}
											}
											v376 = bic_r(v353, v374);
											v377 = any(&v376);
											if v377 {
												v413 = i2a22520c3af79eb6(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v376, v77, v78, v45);
												v415 = bsl_w(v376, v413, v293);
												v416 = ifc6067230678ab99(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v376, v45, v45);
												v418 = lt64(v122, v45);
												v419 = bic_r(v376, v418);
												v421 = lt64(v416, v122);
												v422 = bic_r(v419, v421);
												v425 = bsl_w(v376, bsl_w(v419, bsl_w(v422, v122, v416), v45), v294);
												(v360, v361, v362, v363) = (v375, v374, v415, v425);
												break 'b77;
											} else {
												(v360, v361, v362, v363) = (v375, v374, v293, v294);
												break 'b77;
											}
										}
									} else {
										(v360, v361, v362, v363) = (v291, v292, v293, v294);
										break 'b77;
									}
								}
								v364 = bsl_r(v354, splat(if false { u32::MAX } else { 0 }), v360);
								v365 = orr_r(v361, v354);
								(v213, v214, v215, v216) = (v365, v364, v362, v363);
								break 'b38;
							} else {
								(v213, v214, v215, v216) = (v292, v291, v293, v294);
								break 'b38;
							}
						} else {
							(v213, v214, v215, v216) = (v224, v223, v225, v226);
							break 'b38;
						}
					} else {
						(v213, v214, v215, v216) = (v157, splat(if false { u32::MAX } else { 0 }), v159, v158);
						break 'b38;
					}
				}
				v217 = bic_r(v129, v213);
				v218 = any(&v217);
				if v218 {
					v428 = cne_r(ld_u8(((cx.fp as u64 + 1040)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
					v429 = ceq_r(v428, R([vdupq_n_u32(0); 1]));
					v430 = v429;
					v431 = bic_r(v217, v430);
					v432 = ld_u32(((cx.fp as u64 + 1032)) as *const u8, iota(0), 24);
					v435 = orr_r(v429, cne_r(v432, a2));
					v436 = and_r(v217, v435);
					v437 = bsl_r(v436, splat(if false { u32::MAX } else { 0 }), v214);
					v438 = orr_r(v213, v436);
					v439 = bic_r(v217, v438);
					v440 = any(&v439);
					if v440 {
						(((a3 as u64)) as *mut u64).write_unaligned((l64(v45)[last(&v439)] as u64));
						v444 = a3.wrapping_add(8u64);
						(((v444 as u64)) as *mut u64).write_unaligned((l64(v215)[last(&v439)] as u64));
						(((a3.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned((l64(v216)[last(&v439)] as u64));
						v449 = bsl_r(v439, splat(if true { u32::MAX } else { 0 }), v437);
						v48 = v449;
						break 'b5;
					} else {
						v48 = v437;
						break 'b5;
					}
				} else {
					v48 = v214;
					break 'b5;
				}
			} else {
				v48 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v48 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v48;
}

/// `cache_reindex`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iafb448053266864c(cx: Cx, k: R<1>, a0: u64) {
	let mut v6: R<1>;
	let mut v21: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u32;
	let mut v37: u32;
	let mut v35: u32;
	let mut v42: u64;
	let mut v43: u32;
	let mut v52: u32;
	let mut v50: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u32;
	let mut v62: u32;
	let mut v64: u64;
	let mut v71: u32;
	let mut v72: u64;
	let mut v77: bool;
	let mut v89: u32;
	let mut v97: u32;
	let mut v98: u32;
	let mut v105: u32;
	let mut v118: u32;
	let mut v126: u32;
	let mut v130: u32;
	let mut v138: u32;
	let mut v148: u32;
	let mut v152: u32;
	let mut v153: u32;
	let mut v155: u32;
	let mut v158: u32;
	let mut v160: u32;
	'b3: {
		v6 = k;
		v21 = a0.wrapping_add(368u64);
		v22 = (((v21 as u64)) as *const u64).read_unaligned();
		v25 = 2u32.wrapping_mul((((v22 as u32)).wrapping_add(1u32)));
		v26 = a0.wrapping_add(360u64);
		v27 = (((v26 as u64)) as *const u64).read_unaligned();
		v28 = (v27 as u32);
		if ((v28 == 0u32)) {
			v37 = 0u32;
			break 'b3;
		} else {
			v35 = (((a0.wrapping_add(((v28.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v37 = v35;
			break 'b3;
		}
	}
	if ((!((v25 > v37)))) {
		return ;
	} else {
		'b8: {
			v42 = (((v26 as u64)) as *const u64).read_unaligned();
			v43 = (v42 as u32);
			if ((v43 == 0u32)) {
				v52 = 0u32;
				break 'b8;
			} else {
				v50 = (((a0.wrapping_add(((v43.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
				v52 = v50;
				break 'b8;
			}
		}
		'b11: {
			v53 = 2u32.wrapping_mul(v52);
			v54 = a0.wrapping_add(352u64);
			v55 = (((v54 as u64)) as *const u64).read_unaligned();
			v57 = 384u32.wrapping_add(((v55 as u32)));
			if ((v53 > 16u32)) {
				v62 = v53;
				break 'b11;
			} else {
				v62 = 16u32;
				break 'b11;
			}
		}
		v64 = a0.wrapping_add(((v57 as u64)));
		(((v64 as u64)) as *mut u32).write_unaligned(0u32);
		(((a0.wrapping_add(((v57.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(5u32);
		v71 = 0u32;
		'l12: loop {
			'b17: {
				v72 = v64.wrapping_add(8u64);
				(((v72.wrapping_add(((2u32.wrapping_mul(v71) as u64))) as u64)) as *mut u16).write_unaligned(0u16);
				v77 = any(&v6);
				if v77 {
					v89 = v71.wrapping_add(1u32);
					if v77 {
						if ((v89 < 4u32)) {
							v71 = v89;
							continue 'l12;
						} else {
							break 'b17;
						}
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			'b23: {
				(((a0.wrapping_add(((v57.wrapping_add(24u32) as u64))) as u64)) as *mut u32).write_unaligned(v62);
				(((a0.wrapping_add(((v57.wrapping_add(28u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
				if ((0u32 < v62)) {
					v97 = 0u32;
					'l22: loop {
						v98 = v57.wrapping_add(32u32);
						(((a0.wrapping_add(((v98.wrapping_add(4u32.wrapping_mul(v97)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
						if v77 {
							v118 = v97.wrapping_add(1u32);
							if v77 {
								if ((v118 < v62)) {
									v97 = v118;
									continue 'l22;
								} else {
									break 'b23;
								}
							} else {
								break 'b23;
							}
						} else {
							break 'b23;
						}
					}
				} else {
					break 'b23;
				}
			}
			v105 = v57.wrapping_add(32u32);
			(((v54 as u64)) as *mut u64).write_unaligned(((v105.wrapping_add(4u32.wrapping_mul(v62)).wrapping_sub(384u32) as u64)));
			(((v26 as u64)) as *mut u64).write_unaligned(((v57 as u64)));
			(((v21 as u64)) as *mut u64).write_unaligned(0u64);
			if ((384u32 < v57)) {
				v126 = 384u32;
				'l30: loop {
					'b37: {
						v130 = (((a0.wrapping_add(((v126.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						if ((v130 <= 4u32)) {
							v138 = (((a0.wrapping_add(((v126 as u64))) as u64)) as *const u32).read_unaligned();
							if ((v138 != 4294967295u32)) {
								id199b45ac830ff2e(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v6, a0, v126);
								break 'b37;
							} else {
								break 'b37;
							}
						} else {
							break 'b37;
						}
					}
					if v77 {
						v148 = (((a0.wrapping_add(((v126.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
						v152 = (((a0.wrapping_add(((v126.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
						v153 = v126.wrapping_add(32u32);
						v155 = 4u32.wrapping_mul(v148).wrapping_add(7u32);
						v158 = v153.wrapping_add(((v155 & ((!7u32)))));
						v160 = v158.wrapping_add(8u32.wrapping_mul(v152));
						if v77 {
							if ((v160 < v57)) {
								v126 = v160;
								continue 'l30;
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
	}
}

/// `layer_kept`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iafb5e3da2e2fb64a(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v5: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: bool;
	let mut v41: R<1>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v58: R<2>;
	let mut v59: u32;
	let mut v61: i64;
	let mut v63: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v88: R<1>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	'b5: {
		v5 = k;
		v16 = (l64(a0)[first(&v5)] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v5, v18);
		v20 = (l64(a2)[first(&v5)] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v5, v22);
		v24 = orr_r(v19, v23);
		v25 = (l64(a3)[first(&v5)] as u64);
		v27 = eq64(a3, splat64(v25 as u64));
		v28 = bic_r(v5, v27);
		v29 = orr_r(v24, v28);
		v30 = any(&v29);
		if v30 {
			v33 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v5), R([vdupq_n_u32(0); 1]));
			v34 = v33;
			v35 = and_r(v5, v34);
			v36 = bic_r(v5, v35);
			v37 = any(&v36);
			if v37 {
				v43 = lda_u64(a0, v36);
				v45 = lda_u32(add64(v43, splat64(220u64 as u64)), v36);
				v46 = ceq_r(v45, splat(0u32 as u32));
				v51 = orr_r(v46, cgt_r(splat(8u32.wrapping_mul(a1.wrapping_add(1u32)) as u32), v45));
				v52 = and_r(v36, v51);
				v53 = orr_r(v35, v52);
				v54 = bic_r(v36, v53);
				v55 = any(&v54);
				if v55 {
					v58 = lda_u64(a0, v54);
					v59 = (!0u32);
					v61 = (((216u32 & v59)) as i64);
					v63 = lda_u32(add64(v58, splat64(216u64 as u64)), v54);
					v67 = lo::<1, 2>(add64(splat64(v61 as u64), mul64(sx64(v63), splat64((1i64 as i64) as u64))));
					v69 = add_r(v67, splat(8u32.wrapping_mul(a1) as u32));
					v70 = lda_u64(a0, v54);
					v74 = lda_u32(add64(v70, cat_w(add_r(v69, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v54);
					v76 = ceq_r(v74, splat(0u32 as u32));
					v77 = and_r(v54, v76);
					v78 = orr_r(v53, v77);
					v79 = bic_r(v54, v78);
					v80 = any(&v79);
					if v80 {
						v83 = lda_u64(a0, v79);
						v85 = cat_w(and_r(v69, splat(v59 as u32)), R([vdupq_n_u32(0); 1]));
						v88 = lda_u32(add64(v83, cat_w(v69, R([vdupq_n_u32(0); 1]))), v79);
						sta_u32(a2, v79, (lo::<1, 2>(add64(v85, mul64(sx64(v88), splat64((1i64 as i64) as u64))))));
						v94 = lda_u32(a2, v79);
						sta_u32(a3, v79, add_r(v94, v74));
						v97 = bsl_r(v79, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
						v41 = v97;
						break 'b5;
					} else {
						v41 = splat(if false { u32::MAX } else { 0 });
						break 'b5;
					}
				} else {
					v41 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v41 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v39 = i9d20d5f585ecb6b3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v16, a1, v20, v25);
			v41 = splat(if v39 { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v41;
}

/// `runs_index`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib042596540107bef(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) {
	let mut v18: R<1>;
	let mut v22: u64;
	let mut v23: R<1>;
	let mut v24: u32;
	let mut v40: R<2>;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u32;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v106: u64;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v118: u32;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v192: u32;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v140: R<1>;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v236: bool;
	let mut v196: u64;
	let mut v198: u64;
	let mut v201: R<2>;
	let mut v203: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v222: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v161: R<1>;
	let mut v164: R<2>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<2>;
	let mut v176: R<2>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<2>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v321: u64;
	let mut v323: R<1>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<1>;
	let mut v249: R<1>;
	let mut v251: R<1>;
	let mut v252: R<2>;
	let mut v254: R<2>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v259: R<1>;
	let mut v263: R<1>;
	let mut v267: R<1>;
	let mut v268: u64;
	let mut v269: R<1>;
	let mut v271: R<2>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v327: R<2>;
	let mut v328: u64;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: u64;
	let mut v340: R<1>;
	let mut v188: R<1>;
	let mut v280: R<1>;
	let mut v283: R<2>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v291: R<1>;
	let mut v294: R<2>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v302: R<1>;
	let mut v305: R<2>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v313: R<1>;
	let mut v318: R<1>;
	v18 = k;
	v22 = 0u64;
	v23 = R([vdupq_n_u32(0); 1]);
	v24 = 0u32;
	v40 = id049b8827b302248(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, a0, a1);
	v42 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v44 = a0.wrapping_add(((v42 as u64)));
	v46 = (((a0.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v48 = and_r((lo::<1, 2>(v40)), splat(v46 as u32));
	(v50, v51, v52, v53, v54) = (v18, v48, splat(v24 as u32), splat(if false { u32::MAX } else { 0 }), v23);
	'l1: loop {
		'b4: {
			v57 = add64(splat64(v44 as u64), mul64(cat_w(v51, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v58 = { let a = at(0u64.wrapping_add((v44 as u64)), v51, 4); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v50); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
			v59 = bsl_r(v50, v58, v52);
			v61 = ceq_r(v59, splat(0u32 as u32));
			v62 = and_r(v50, v61);
			v63 = any(&v62);
			if v63 {
				v66 = { let a = at(0u64.wrapping_add((v44 as u64)), v51, 4); let xs = words1(splat(0u32 as u32)); let ys = words1(add_r(a1, splat(1u32 as u32))); let b = bits(&v62); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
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
				v88 = ibf1e5c8b01e139a5(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v84, splat64(a0 as u64), sub_r(v81, splat(1u32 as u32)), a1);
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
			'b13: {
				v106 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
				v107 = mul_r(splat(4u32 as u32), a1);
				v108 = cat_w(v107, R([vdupq_n_u32(0); 1]));
				{ let i = words1(v107); stj_u32(v18, v100, |j| ((0u64.wrapping_add((v106 as u64)).wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v113 = v82;
				v114 = and_r(v18, v113);
				v115 = any(&v114);
				if v115 {
					v118 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
					(v126, v127, v128, v129, v130) = (v114, splat(0u32 as u32), splat(v24 as u32), splat(v24 as u32), splat64(v22 as u64));
					'l12: loop {
						v131 = any(&v126);
						if v131 {
							v134 = clt_r(v127, splat(v118 as u32));
							v135 = and_r(v126, v134);
							v136 = any(&v135);
							if v136 {
								'b28: {
									v140 = add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), v127));
									v143 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v135, v140), 1);
									v145 = eq64(v143, splat64(0u64 as u64));
									v146 = and_r(v135, v145);
									v147 = bic_r(v135, v146);
									v148 = any(&v147);
									if v148 {
										v151 = v143;
										v152 = add64(splat64(a0 as u64), v151);
										v153 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v147, splat64(a0 as u64), a1, v127);
										v161 = bsl_r(v147, and_r((lo::<1, 2>(shr64(mul64(v153, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), splat(v46 as u32)), v128);
										v164 = add64(v152, mul64(cat_w(v161, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										v166 = { let a = l64(v164); let xs = words1(add_r(a1, splat(1u32 as u32))); let ys = [0; 16]; let b = bits(&v147); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
										v167 = bsl_r(v147, v166, v129);
										v168 = v151;
										v176 = bsl_w(v147, mul64(shr64(add64(add64(v168, splat64(4u64.wrapping_mul((((v46 as u64)).wrapping_add(1u64))) as u64)), splat64(63u64 as u64)), 6), splat64(64u64 as u64)), v130);
										sta_u32(add64(splat64(a0 as u64), add64(v176, v108)), v147, v167);
										(v183, v184, v185) = (v161, v167, v176);
										break 'b28;
									} else {
										(v183, v184, v185) = (v128, v129, v130);
										break 'b28;
									}
								}
								if v136 {
									v188 = bsl_r(v135, add_r(v127, splat(1u32 as u32)), v127);
									(v126, v127, v128, v129, v130) = (v135, v188, v183, v184, v185);
									continue 'l12;
								} else {
									break 'b13;
								}
							} else {
								break 'b13;
							}
						} else {
							break 'b13;
						}
					}
				} else {
					break 'b13;
				}
			}
			'b21: {
				v122 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a2.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
				v123 = and_r(v18, v122);
				v124 = any(&v123);
				if v124 {
					v192 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
					(v228, v229, v230, v231, v232, v233, v234, v235) = (v123, splat(0u32 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32));
					'l20: loop {
						v236 = any(&v228);
						if v236 {
							v239 = clt_r(v229, splat(v192 as u32));
							v240 = and_r(v228, v239);
							v241 = any(&v240);
							if v241 {
								'b36: {
									v244 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v240, splat64(a0 as u64), a1, v229);
									v245 = v244;
									v246 = add_r(splat(376u32 as u32), v229);
									v249 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v240, v246), 1);
									v251 = ceq_r(v249, splat(1u32 as u32));
									v252 = v245;
									v254 = eor_r(v252, splat64(9223372036854775808u64 as u64));
									v255 = v251;
									v256 = and_r(v240, v255);
									v257 = bic_r(v240, v255);
									v259 = bsl_r(v256, (lo::<1, 2>(v254)), v230);
									v263 = bsl_r(v257, eor_r(((lo::<1, 2>(v252))), splat(2147483648u32 as u32)), v259);
									v267 = bsl_r(v257, splat(0u32 as u32), bsl_r(v256, (lo::<1, 2>(shr64(v254, (32u64 as u32) % 64))), v231));
									v268 = a0.wrapping_add(776u64);
									v269 = mul_r(splat(16u32 as u32), v229);
									v271 = add64(splat64(v268 as u64), cat_w(v269, R([vdupq_n_u32(0); 1])));
									v272 = { let a = at(0u64.wrapping_add((v268 as u64)), v269, 1); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v240); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
									v273 = bsl_r(v240, v272, v232);
									v275 = clt_r(v263, v273);
									v276 = and_r(v240, v275);
									v277 = any(&v276);
									if v277 {
										{ let a = at(0u64.wrapping_add((v268 as u64)), v269, 1); let xs = words1(v263); let ys = [0; 16]; let b = bits(&v276); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_min((xs[j] as u32), Relaxed) as _; } } regs1(o) };
										break 'b36;
									} else {
										break 'b36;
									}
								}
								'b39: {
									v283 = add64(v271, splat64(4u64 as u64));
									v284 = { let a = at(0u64.wrapping_add((v268 as u64)).wrapping_add(4u64), v269, 1); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v240); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
									v285 = bsl_r(v240, v284, v233);
									v287 = cgt_r(v263, v285);
									v288 = and_r(v240, v287);
									v289 = any(&v288);
									if v289 {
										{ let a = at(0u64.wrapping_add((v268 as u64)).wrapping_add(4u64), v269, 1); let xs = words1(v263); let ys = [0; 16]; let b = bits(&v288); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs1(o) };
										break 'b39;
									} else {
										break 'b39;
									}
								}
								'b42: {
									v294 = add64(v271, splat64(8u64 as u64));
									v295 = { let a = at(0u64.wrapping_add((v268 as u64)).wrapping_add(8u64), v269, 1); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v240); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
									v296 = bsl_r(v240, v295, v234);
									v298 = clt_r(v267, v296);
									v299 = and_r(v240, v298);
									v300 = any(&v299);
									if v300 {
										{ let a = at(0u64.wrapping_add((v268 as u64)).wrapping_add(8u64), v269, 1); let xs = words1(v267); let ys = [0; 16]; let b = bits(&v299); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_min((xs[j] as u32), Relaxed) as _; } } regs1(o) };
										break 'b42;
									} else {
										break 'b42;
									}
								}
								'b45: {
									v305 = add64(v271, splat64(12u64 as u64));
									v306 = { let a = at(0u64.wrapping_add((v268 as u64)).wrapping_add(12u64), v269, 1); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v240); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
									v307 = bsl_r(v240, v306, v235);
									v309 = cgt_r(v267, v307);
									v310 = and_r(v240, v309);
									v311 = any(&v310);
									if v311 {
										{ let a = at(0u64.wrapping_add((v268 as u64)).wrapping_add(12u64), v269, 1); let xs = words1(v267); let ys = [0; 16]; let b = bits(&v310); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs1(o) };
										break 'b45;
									} else {
										break 'b45;
									}
								}
								if v241 {
									v318 = bsl_r(v240, add_r(v229, splat(1u32 as u32)), v229);
									(v228, v229, v230, v231, v232, v233, v234, v235) = (v240, v318, v263, v267, v273, v285, v296, v307);
									continue 'l20;
								} else {
									break 'b21;
								}
							} else {
								break 'b21;
							}
						} else {
							break 'b21;
						}
					}
				} else {
					break 'b21;
				}
			}
			'b31: {
				v196 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
				v198 = a0.wrapping_add(((v196 as u64)));
				v201 = add64(splat64(v198 as u64), mul64(cat_w(v100, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v203 = { let a = at(0u64.wrapping_add((v198 as u64)), v100, 4); let xs = words1(a2); let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				v206 = v203;
				v207 = ceq_r(v206, splat((0i64 as i32) as u32));
				v210 = and_r(v207, cne_r(a2, splat((0i64 as i32) as u32)));
				v211 = bic_r(v18, v210);
				v212 = bsl_r(v211, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32));
				v213 = cne_r(v206, splat((0i64 as i32) as u32));
				v217 = and_r(v213, ceq_r(add_r(v206, a2), splat((0i64 as i32) as u32)));
				v218 = bic_r(v18, v217);
				v222 = sub_r(v212, bsl_r(v218, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)));
				v224 = cne_r(v222, splat((0i64 as i32) as u32));
				v225 = and_r(v18, v224);
				v226 = any(&v225);
				if v226 {
					v321 = a0.wrapping_add(644u64);
					{ let a = [(v321 as u64); 16]; let xs = words1(v222); let ys = [0; 16]; let b = bits(&v225); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b31;
				} else {
					break 'b31;
				}
			}
			v327 = mul64(v40, sx64(a2));
			v328 = a0.wrapping_add(636u64);
			v329 = lo::<1, 2>(v327);
			v330 = { let a = [(v328 as u64); 16]; let xs = words1(v329); let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
			v333 = clt_r(add_r(v330, v329), v330);
			v334 = bic_r(v18, v333);
			v335 = bsl_r(v334, splat(0u32 as u32), splat(1u32 as u32));
			v336 = a0.wrapping_add(640u64);
			{ let a = [(v336 as u64); 16]; let xs = words1(add_r((lo::<1, 2>(shr64(v327, (32u64 as u32) % 64))), v335)); let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
			return ;
		}
	}
}

/// `consolidate_count`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib07e7b6138137d05(cx: Cx) {
	let mut v6: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u32;
	let mut v40: u64;
	let mut v41: u32;
	let mut v50: i32;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v58: u32;
	let mut v62: u32;
	let mut v67: u32;
	let mut v72: u32;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v88: u32;
	let mut v89: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v95: u32;
	let mut v76: u32;
	let mut v81: u32;
	let mut v99: u32;
	let mut v103: u64;
	let mut v106: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v120: u64;
	let mut v125: u32;
	let mut v126: bool;
	let mut v140: R<1>;
	let mut v137: u32;
	let mut v138: bool;
	let mut v131: u32;
	let mut v132: bool;
	let mut v141: bool;
	let mut v149: R<1>;
	let mut v145: u32;
	let mut v147: R<1>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v168: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: R<2>;
	let mut v172: R<1>;
	let mut v173: u32;
	let mut v174: R<2>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v157: u32;
	let mut v151: i32;
	let mut v153: R<1>;
	let mut v181: R<2>;
	let mut v185: R<2>;
	let mut v189: u32;
	let mut v190: u64;
	let mut v192: u32;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: u32;
	let mut v196: R<1>;
	let mut v197: u32;
	let mut v200: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<1>;
	let mut v216: R<1>;
	let mut v218: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: u32;
	let mut v227: bool;
	let mut v229: u32;
	let mut v236: u32;
	let mut v231: u32;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v237: u32;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v242: R<1>;
	let mut v279: u32;
	let mut v286: u32;
	let mut v281: u32;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v287: u32;
	let mut v288: u32;
	let mut v255: bool;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v257: R<1>;
	let mut v328: R<2>;
	let mut v329: u64;
	let mut v330: R<2>;
	let mut v331: R<1>;
	let mut v332: u32;
	let mut v333: u32;
	let mut v338: R<2>;
	let mut v339: u64;
	let mut v340: R<2>;
	let mut v341: R<1>;
	let mut v342: u32;
	let mut v302: bool;
	let mut v270: R<1>;
	let mut v272: R<1>;
	let mut v258: u32;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v304: R<1>;
	let mut v276: R<1>;
	let mut v317: R<1>;
	let mut v319: R<1>;
	let mut v305: u32;
	let mut v323: R<1>;
	'b5: {
		v6 = R([vdupq_n_u32(u32::MAX); 1]);
		v7 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(3) as u64);
		v11 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v40 = (cx.tg as u64 + 0);
		v41 = 0u32;
		v50 = 0i32;
		v52 = (((v10.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v54 = (((v10.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v55 = (((v10 as u64)) as *const u32).read_unaligned();
		if ((v34 != 0)) {
			v58 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v62 = (((v34.wrapping_add((((v35 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v58 >= v62)) {
				return;
			} else {
				v67 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v72 = (((v34.wrapping_add((((v35.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v67 >= v72)) {
					return;
				} else {
					v76 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v81 = (((v34.wrapping_add((((v35.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v76 >= v81)) {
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
	v86 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v87 = iota(cx.lid0);
	v88 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v89 = (cx.fp as u64 + 16896);
	v90 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(49152), ..cx }, v6, v7, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33);
	v92 = (cx.fp as u64 + 66048);
	{ let f = [(v92 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v90 as u64) as *mut u8, 176); }
	{ let f = [(v90 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v89 as u64) as *mut u8, 176); }
	v95 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(49152), ..cx }, v6, v12, v10, v86);
	if ((v95 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v99 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(49152), ..cx }, v6, v12, v10, v95);
			v103 = v8.wrapping_add((((v95.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v106 = v9.wrapping_add(((v95.wrapping_mul(v54) as u64)));
			v112 = ((v95.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v113 = v11.wrapping_add(v112);
			v114 = v12.wrapping_add(v112);
			v115 = v86.wrapping_sub(v99);
			v117 = ceq_r(v87, splat(0u32 as u32));
			v118 = any(&v117);
			if v118 {
				'b17: {
					v120 = v40.wrapping_add(0u64);
					v125 = (((v113.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v126 = (v115 >= v125);
					if v126 {
						v140 = splat(if v126 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v137 = (((v114.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v138 = (v137 != 0u32);
							if v138 {
								v149 = splat(if v138 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v145 = (((v114.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v147 = bsl_r(v117, splat(if ((v145 != 0u32)) { u32::MAX } else { 0 }), splat(if v138 { u32::MAX } else { 0 }));
								v149 = v147;
								break 'b24;
							}
						}
						v151 = (words1(and_r(v149, splat(1)))[first(&v117)] as i32);
						v153 = bsl_r(v117, splat(if ((v151 != 0)) { u32::MAX } else { 0 }), splat(if v126 { u32::MAX } else { 0 }));
						v140 = v153;
						break 'b17;
					}
				}
				'b27: {
					v141 = (words1(v140)[first(&v117)] != 0);
					if v141 {
						v157 = 1u32;
						break 'b27;
					} else {
						v157 = 0u32;
						break 'b27;
					}
				}
				(((v120 as u64)) as *mut u32).write_unaligned(v157);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v131 = (((v40.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v132 = (v131 != 0u32);
		if v132 {
			return;
		} else {
			'b28: {
				v161 = fla(cx.fp as u64 + 29184, 216);
				v162 = fla(cx.fp as u64 + 36096, 216);
				i53bcfe37238d97ab(Cx { fp: cx.fp.wrapping_add(49152), ..cx }, v6, v89, v103, v106, true);
				v164 = fla(cx.fp as u64 + 69120, 216);
				cpy(at((cx.fp as u64 + 36096), iota(0), 216), at((cx.fp as u64 + 69120), iota(0), 216), &v6, 216);
				cpy(at((cx.fp as u64 + 29184), iota(0), 216), at((cx.fp as u64 + 36096), iota(0), 216), &v6, 216);
				v167 = fla(cx.fp as u64 + 43008, 64);
				v168 = v103.wrapping_add(4u64);
				v169 = (((v168 as u64)) as *const u32).read_unaligned();
				v170 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(49152), ..cx }, v6, v89, v169);
				v171 = fla(cx.fp as u64 + 29396, 216);
				v172 = ld_u32(((cx.fp as u64 + 29396)) as *const u8, iota(0), 216);
				v173 = (((cx.fp as u64 + 29396).wrapping_add(first(&v6) as u64 * 216)) as *const u32).read_unaligned();
				v174 = fla(cx.fp as u64 + 45056, 64);
				v176 = splat(if ((v170 == v170)) { u32::MAX } else { 0 });
				v177 = bic_r(v6, v176);
				v178 = any(&v177);
				if v178 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(49152), ..cx }, v6, splat64(v170 as u64), splat(v173 as u32));
					v181 = fla(cx.fp as u64 + 52224, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 52224), iota(0), 64), &v6, 64);
					break 'b28;
				} else {
					ia271358698530942(Cx { fp: cx.fp.wrapping_add(49152), ..cx }, v6, v170, v173);
					v185 = fla(cx.fp as u64 + 52224, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 52224), iota(0), 64), &v6, 64);
					break 'b28;
				}
			}
			cpy(at((cx.fp as u64 + 43008), iota(0), 64), at((cx.fp as u64 + 45056), iota(0), 64), &v6, 64);
			v189 = (((v168 as u64)) as *const u32).read_unaligned();
			v190 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(49152), ..cx }, v6, v89, v189);
			(v192, v193, v194, v195, v196, v197) = (0u32, splat(v50 as u32), splat(v41 as u32), 0u32, splat(v41 as u32), 0u32);
			'l29: loop {
				'b32: {
					v200 = add_r(splat(v115.wrapping_mul(64u32).wrapping_add(v192) as u32), v87);
					v202 = clt_r(add_r(splat(v192 as u32), v87), splat(64u32 as u32));
					v203 = v202;
					v204 = ld_u32(((cx.fp as u64 + 29396)) as *const u8, iota(0), 216);
					v207 = and_r(v202, clt_r(v200, v204));
					v208 = bic_r(v6, v207);
					v209 = ld_u64(((cx.fp as u64 + 43008)) as *const u8, iota(0), 64);
					v210 = fla(cx.fp as u64 + 43032, 64);
					v211 = ld_u32(((cx.fp as u64 + 43032)) as *const u8, iota(0), 64);
					v216 = lda_u32(add64(v209, cat_w(add_r(v211, mul_r(splat(4u32 as u32), v200)), R([vdupq_n_u32(0); 1]))), v207);
					v218 = bsl_r(v208, splat((0i64 as i32) as u32), bsl_r(v207, v216, v193));
					v220 = cne_r(v218, splat((0i64 as i32) as u32));
					v221 = bic_r(v6, v220);
					v223 = bsl_r(v221, splat(0u32 as u32), bsl_r(v220, splat(1u32 as u32), v194));
					v224 = and_r(v87, splat(15));
					v225 = R(core::array::from_fn(|r| vshlq_u32(v87.0[r], vdupq_n_s32(-4))));
					v226 = v88.checked_div(16u32).unwrap_or(0);
					v227 = (v226 <= 1u32);
					if v227 {
						v229 = { let v = words1(v223); let b = bits(&v6); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
						v236 = v229;
						break 'b32;
					} else {
						'b37: {
							v231 = { let v = words1(v223); let b = bits(&v6); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v233 = ceq_r(v224, splat(0u32 as u32));
							v234 = any(&v233);
							if v234 {
								{ let i = words1(v225); stj_u32(v233, splat(v231 as u32), |j| ((0u64.wrapping_add((v40 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								break 'b37;
							} else {
								break 'b37;
							}
						}
						(v252, v253, v254) = (v6, v224, splat(0u32 as u32));
						'l41: loop {
							'b52: {
								v255 = any(&v252);
								if v255 {
									v262 = clt_r(v253, splat(v226 as u32));
									v263 = and_r(v252, v262);
									v264 = any(&v263);
									if v264 {
										v270 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v263, v253), 4);
										v272 = bsl_r(v263, add_r(v254, v270), v254);
										if v264 {
											v276 = bsl_r(v263, add_r(v253, splat(16u32 as u32)), v253);
											(v252, v253, v254) = (v263, v276, v272);
											continue 'l41;
										} else {
											v257 = v272;
											break 'b52;
										}
									} else {
										v257 = v254;
										break 'b52;
									}
								} else {
									v257 = v254;
									break 'b52;
								}
							}
							v258 = { let v = words1(v257); let b = bits(&v6); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v236 = v258;
							break 'b32;
						}
					}
				}
				'b38: {
					v237 = v195.wrapping_add(v236);
					v239 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v218.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v240 = bic_r(v6, v239);
					v242 = bsl_r(v240, splat(0u32 as u32), bsl_r(v239, splat(1u32 as u32), v196));
					if v227 {
						v279 = { let v = words1(v242); let b = bits(&v6); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
						v286 = v279;
						break 'b38;
					} else {
						'b44: {
							v281 = { let v = words1(v242); let b = bits(&v6); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v283 = ceq_r(v224, splat(0u32 as u32));
							v284 = any(&v283);
							if v284 {
								{ let i = words1(v225); stj_u32(v283, splat(v281 as u32), |j| ((0u64.wrapping_add((v40 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								break 'b44;
							} else {
								break 'b44;
							}
						}
						(v299, v300, v301) = (v6, v224, splat(0u32 as u32));
						'l49: loop {
							'b59: {
								v302 = any(&v299);
								if v302 {
									v309 = clt_r(v300, splat(v226 as u32));
									v310 = and_r(v299, v309);
									v311 = any(&v310);
									if v311 {
										v317 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v310, v300), 4);
										v319 = bsl_r(v310, add_r(v301, v317), v301);
										if v311 {
											v323 = bsl_r(v310, add_r(v300, splat(16u32 as u32)), v300);
											(v299, v300, v301) = (v310, v323, v319);
											continue 'l49;
										} else {
											v304 = v319;
											break 'b59;
										}
									} else {
										v304 = v301;
										break 'b59;
									}
								} else {
									v304 = v301;
									break 'b59;
								}
							}
							v305 = { let v = words1(v304); let b = bits(&v6); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v286 = v305;
							break 'b38;
						}
					}
				}
				v287 = v197.wrapping_add(v286);
				v288 = v192.wrapping_add(v88);
				if ((v288 < 64u32)) {
					(v192, v193, v194, v195, v196, v197) = (v288, v218, v223, v237, v242, v287);
					continue 'l29;
				} else {
					if v118 {
						v328 = ld_u64(((cx.fp as u64 + 43008)) as *const u8, iota(0), 64);
						v329 = (((cx.fp as u64 + 43008).wrapping_add(first(&v117) as u64 * 64)) as *const u64).read_unaligned();
						v330 = fla(cx.fp as u64 + 43036, 64);
						v331 = ld_u32(((cx.fp as u64 + 43036)) as *const u8, iota(0), 64);
						v332 = (((cx.fp as u64 + 43036).wrapping_add(first(&v117) as u64 * 64)) as *const u32).read_unaligned();
						v333 = 4u32.wrapping_mul(v115);
						(((v329.wrapping_add(((v332.wrapping_add(v333) as u64))) as u64)) as *mut u32).write_unaligned(v237);
						v338 = ld_u64(((cx.fp as u64 + 43008)) as *const u8, iota(0), 64);
						v339 = (((cx.fp as u64 + 43008).wrapping_add(first(&v117) as u64 * 64)) as *const u64).read_unaligned();
						v340 = fla(cx.fp as u64 + 43040, 64);
						v341 = ld_u32(((cx.fp as u64 + 43040)) as *const u8, iota(0), 64);
						v342 = (((cx.fp as u64 + 43040).wrapping_add(first(&v117) as u64 * 64)) as *const u32).read_unaligned();
						(((v339.wrapping_add(((v342.wrapping_add(v333) as u64))) as u64)) as *mut u32).write_unaligned(v287);
						return;
					} else {
						return;
					}
				}
			}
		}
	}
}

/// `clif_bloom_mask`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib07f444418e51258(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<2>) -> R<2> {
	let mut v14: R<2>;
	let mut v21: R<2>;
	let mut v28: R<2>;
	let mut v35: R<2>;
	v14 = orr_r(splat64(0u64 as u64), shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (0u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	v21 = orr_r(v14, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (6u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	v28 = orr_r(v21, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (12u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	v35 = orr_r(v28, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (18u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	return orr_r(v35, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (24u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
}

/// `house_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib097ade2c7923f0d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v35: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: u32;
	let mut v145: u32;
	v6 = k;
	v35 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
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
								v122 = bsl_r(v53, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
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
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v110, 176);
								v137 = bsl_r(v110, splat(1u32 as u32), v79);
								v140 = v137;
								break 'b25;
							} else {
								v140 = v79;
								break 'b25;
							}
						}
						v141 = bsl_r(v133, splat(0u32 as u32), v140);
						v142 = (words1(v141)[first(&v53)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v86, a3, v142);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}


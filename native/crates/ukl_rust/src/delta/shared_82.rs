//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `consolidate_sort_inner`, called.
pub(super) unsafe fn ie348ee767961dfab(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v76: R<2>;
	let mut v81: u32;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v104: R<2>;
	let mut v100: u32;
	let mut v102: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v110: R<4>;
	let mut v113: R<4>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<4>;
	let mut v118: R<2>;
	let mut v119: R<4>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v127: R<4>;
	let mut v131: R<4>;
	let mut v135: u32;
	let mut v136: u64;
	let mut v137: R<4>;
	let mut v138: R<4>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7936);
	v49 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 55808);
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v54 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v5, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v89 = (v88 != 0u32);
					if v89 {
						v104 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v84, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v89 { u32::MAX } else { 0 }));
						v104 = v102;
						break 'b8;
					}
				}
				v105 = bsl_r(v84, v104, v82);
				v92 = v105;
				break 'b7;
			} else {
				v92 = v82;
				break 'b7;
			}
		}
		v93 = v92;
		v94 = and_r(v5, v93);
		v95 = bic_r(v5, v94);
		v96 = any(&v95);
		if v96 {
			'b13: {
				v107 = fla(cx.fp as u64 + 19968, 216);
				v108 = fla(cx.fp as u64 + 26880, 216);
				i3adfb3ce3120c4a1(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v48, v62, v65, true);
				v110 = fla(cx.fp as u64 + 58880, 216);
				cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 58880), iota(0), 216), &v95, 216);
				cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v95, 216);
				v113 = fla(cx.fp as u64 + 33792, 64);
				v114 = v62.wrapping_add(4u64);
				v115 = (((v114 as u64)) as *const u32).read_unaligned();
				v116 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v48, v115);
				v117 = fla(cx.fp as u64 + 20180, 216);
				v118 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
				v119 = fla(cx.fp as u64 + 35840, 64);
				v121 = splat(if ((v116 == v116)) { u32::MAX } else { 0 });
				v122 = bic_r(v95, v121);
				v123 = any(&v122);
				if v123 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, splat64(v116 as u64), v118);
					v127 = fla(cx.fp as u64 + 41984, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 41984), iota(0), 64), &v95, 64);
					break 'b13;
				} else {
					i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v116, v118);
					v131 = fla(cx.fp as u64 + 41984, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 41984), iota(0), 64), &v95, 64);
					break 'b13;
				}
			}
			cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v95, 64);
			v135 = (((v114 as u64)) as *const u32).read_unaligned();
			v136 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v48, v135);
			v137 = ld_u64(((cx.fp as u64 + 33792)) as *const u8, iota(0), 64);
			v138 = fla(cx.fp as u64 + 33808, 64);
			v139 = ld_u32(((cx.fp as u64 + 33808)) as *const u8, iota(0), 64);
			v140 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
			v141 = ic4be79c60a5b2ac7(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v107, v140, v76);
			sta_u32(add64(v137, cat_w(add_r(v139, mul_r(splat(4u32 as u32), v141)), R([vdupq_n_u32(0); 2]))), v95, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `chains_names_items_inner`, called.
pub(super) unsafe fn ie35398379e164870(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v115: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64 + 7680);
	v44 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64 + 37376);
	{ let f = [(v46 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	{ let f = [(v44 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v43 as u64) as *mut u8, 176); }
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = i713e395c30bed966(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words2(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `state_owner`, called.
pub(super) unsafe fn ie394f7b1042c852d(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v6: u32;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v14: R<2>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v6 = 0u32;
	(v8, v9, v10, v11) = (v0, splat(a1 as u32), splat(v6 as u32), v4);
	'l1: loop {
		'b6: {
			v12 = any(&v8);
			if v12 {
				v18 = cne_r(v9, splat(4294967295u32 as u32));
				v19 = and_r(v8, v18);
				v20 = any(&v19);
				if v20 {
					v23 = fla(cx.fp as u64 + 6400, 80);
					v24 = fla(cx.fp as u64 + 8960, 80);
					i6a5bc85b45ae10d0(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v19, a0, v9);
					v26 = fla(cx.fp as u64 + 20992, 80);
					cpy(at((cx.fp as u64 + 8960), iota(0), 80), at((cx.fp as u64 + 20992), iota(0), 80), &v19, 80);
					cpy(at((cx.fp as u64 + 6400), iota(0), 80), at((cx.fp as u64 + 8960), iota(0), 80), &v19, 80);
					v29 = fla(cx.fp as u64 + 6444, 80);
					v30 = ld_u32(((cx.fp as u64 + 6444)) as *const u8, iota(0), 80);
					v32 = cge_r(splat(a2 as u32), v30);
					v33 = and_r(v19, v32);
					v34 = fla(cx.fp as u64 + 6448, 80);
					v35 = ld_u32(((cx.fp as u64 + 6448)) as *const u8, iota(0), 80);
					v37 = clt_r(splat(a2 as u32), v35);
					v38 = bic_r(v33, v37);
					v40 = bsl_r(v33, bsl_r(v38, splat(4294967295u32 as u32), v9), v10);
					v41 = orr_r(v11, v33);
					v42 = bic_r(v19, v41);
					v43 = fla(cx.fp as u64 + 6452, 80);
					v44 = ld_u32(((cx.fp as u64 + 6452)) as *const u8, iota(0), 80);
					v45 = bsl_r(v42, v44, v9);
					(v8, v9, v10, v11) = (v42, v45, v40, v41);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v14 = bic_r(v0, v11);
		return bsl_r(v14, splat(4294967295u32 as u32), v10);
	}
}

/// `po_drawn`, called.
pub(super) unsafe fn ie3a99a40cc19eb4f(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: R<2>) {
	let mut v4: R<2>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v20: u32;
	let mut v21: R<4>;
	let mut v24: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: u64;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v45: bool;
	let mut v47: u32;
	v4 = k;
	ibfa429f3e0cb4575(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1);
	v17 = eor_r(splat64(a2 as u64), mul64(cat_w(a3, R([vdupq_n_u32(0); 2])), splat64(11400714819323198485u64 as u64)));
	(v19, v20) = (v17, 63u32);
	'l1: loop {
		v21 = add64(v19, splat64(11400714819323198485u64 as u64));
		v24 = mul64(eor_r(v21, shr64(v21, (30u64 as u32) % 64)), splat64(13787848793156543929u64 as u64));
		v27 = mul64(eor_r(v24, shr64(v24, (27u64 as u32) % 64)), splat64(10723151780598845931u64 as u64));
		v29 = eor_r(v27, shr64(v27, (31u64 as u32) % 64));
		v31 = (v20.wrapping_add(1u32) as u64);
		v33 = lo::<2, 4>(bsl_w(v4, { let w0 = l64(v29); let w1 = l64(splat64(v31 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_rem(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
		v34 = add_r(a1, splat(24u32 as u32));
		v35 = add_r(v34, splat(v20 as u32));
		v37 = add64(splat64(a0 as u64), cat_w(v35, R([vdupq_n_u32(0); 2])));
		v38 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v35), 1);
		v39 = add_r(v34, v33);
		v41 = add64(splat64(a0 as u64), cat_w(v39, R([vdupq_n_u32(0); 2])));
		v42 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v39), 1);
		{ let i = words2(v35); stj_u8(v4, v42, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		{ let i = words2(v39); stj_u8(v4, v38, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v45 = any(&v4);
		if v45 {
			v47 = v20.wrapping_sub(1u32);
			if v45 {
				if ((v47 >= 1u32)) {
					(v19, v20) = (v21, v47);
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

/// `consolidate_enckeys_items`'s chunk of every lane.
pub(super) unsafe fn ie3d89d6aa961ccdf(cx: Cx) {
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
	i7f097f423c2533b4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_head_clear_inner`, called.
pub(super) unsafe fn ie3ff9edb75f6713e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v14: R<2>;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v92: R<2>;
	let mut v97: u32;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v108: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v121: R<2>;
	let mut v123: u64;
	let mut v124: u32;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u32;
	let mut v137: u32;
	let mut v139: u32;
	let mut v142: u32;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v148: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v154: u32;
	let mut v156: R<2>;
	let mut v162: u32;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v179: u32;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v185: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v188: u32;
	let mut v189: u64;
	let mut v191: u32;
	let mut v193: R<2>;
	let mut v199: u32;
	let mut v205: u32;
	let mut v206: u64;
	let mut v208: u32;
	let mut v209: u32;
	let mut v211: u32;
	let mut v213: u32;
	let mut v216: u32;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: bool;
	let mut v222: u64;
	let mut v223: u32;
	let mut v224: u64;
	let mut v225: u32;
	let mut v226: u64;
	let mut v228: u32;
	let mut v230: R<2>;
	let mut v236: u32;
	let mut v242: u32;
	let mut v243: u64;
	let mut v245: u32;
	let mut v246: u32;
	let mut v248: u32;
	let mut v250: u32;
	let mut v253: u32;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: bool;
	let mut v259: u64;
	let mut v260: u32;
	let mut v261: u64;
	let mut v262: u32;
	let mut v263: u64;
	let mut v265: u32;
	let mut v267: R<2>;
	let mut v273: u32;
	let mut v279: u32;
	let mut v280: u64;
	let mut v282: u32;
	let mut v283: u32;
	let mut v285: u32;
	let mut v287: u32;
	let mut v290: u32;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v296: u64;
	let mut v297: u32;
	let mut v298: u64;
	let mut v299: u32;
	let mut v300: u64;
	let mut v302: u32;
	let mut v304: R<2>;
	let mut v310: u32;
	let mut v316: u32;
	let mut v317: u64;
	let mut v319: u32;
	let mut v320: u32;
	let mut v322: u32;
	let mut v324: u32;
	let mut v327: u32;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v333: u64;
	let mut v334: u32;
	let mut v335: u64;
	let mut v336: u32;
	let mut v337: u64;
	let mut v339: u32;
	let mut v341: R<2>;
	let mut v347: u32;
	let mut v353: u32;
	let mut v354: u64;
	let mut v356: u32;
	let mut v357: u32;
	let mut v359: u32;
	let mut v361: u32;
	let mut v364: u32;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: bool;
	let mut v370: u64;
	let mut v371: u32;
	let mut v372: u64;
	let mut v373: u32;
	let mut v374: u64;
	let mut v376: u32;
	let mut v378: R<2>;
	let mut v384: u32;
	let mut v390: u32;
	let mut v391: u64;
	let mut v393: u32;
	let mut v394: u32;
	let mut v396: u32;
	let mut v398: u32;
	let mut v401: u32;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: bool;
	let mut v407: u64;
	let mut v408: u32;
	let mut v409: u64;
	let mut v410: u32;
	let mut v411: u64;
	let mut v413: u32;
	let mut v415: R<2>;
	v14 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64 + 7936);
	v65 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64 + 37376);
	{ let f = [(v67 as u64); 8]; core::ptr::copy(f[first(&v14)] as *const u8, (v65 as u64) as *mut u8, 176); }
	{ let f = [(v65 as u64); 8]; core::ptr::copy(f[first(&v14)] as *const u8, (v64 as u64) as *mut u8, 176); }
	v70 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a5, a3, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v74 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a5, a3, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v92 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v97 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v92, splat(v97 as u32));
			v99 = v98;
			v100 = bic_r(v14, v99);
			v101 = any(&v100);
			if v101 {
				'b8: {
					v104 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v105 = (v104 != 0u32);
					if v105 {
						v120 = splat(if v105 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v118 = bsl_r(v100, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
						v120 = v118;
						break 'b8;
					}
				}
				v121 = bsl_r(v100, v120, v98);
				v108 = v121;
				break 'b7;
			} else {
				v108 = v98;
				break 'b7;
			}
		}
		v109 = v108;
		v110 = and_r(v14, v109);
		v111 = bic_r(v14, v110);
		v112 = any(&v111);
		if v112 {
			'b13: {
				v123 = v81.wrapping_add(20u64);
				v124 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v124.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v131 = (((v78.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v132 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v131);
					v134 = (((v132.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v135 = 320u32.wrapping_add(v134);
					v137 = (((v132.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v139 = v135.wrapping_sub(v137).checked_div(4u32).unwrap_or(0);
					v142 = v139;
					break 'b13;
				} else {
					v142 = 0u32;
					break 'b13;
				}
			}
			'b16: {
				v144 = clt_r(v92, splat(v142 as u32));
				v145 = and_r(v111, v144);
				v146 = any(&v145);
				if v146 {
					v148 = v78.wrapping_add(20u64);
					v149 = (((v148 as u64)) as *const u32).read_unaligned();
					v150 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v64, v149);
					v151 = (((v148 as u64)) as *const u32).read_unaligned();
					v152 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v64, v151);
					v154 = (((v152.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v156 = add_r(splat(v154 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words2(v156); stj_u32(v145, splat(0u32 as u32), |j| ((0u64.wrapping_add((v150 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v162 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v162.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
					v168 = (((v78.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v169 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v168);
					v171 = (((v169.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v172 = 320u32.wrapping_add(v171);
					v174 = (((v169.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v176 = v172.wrapping_sub(v174).checked_div(4u32).unwrap_or(0);
					v179 = v176;
					break 'b19;
				} else {
					v179 = 0u32;
					break 'b19;
				}
			}
			'b22: {
				v181 = clt_r(v92, splat(v179 as u32));
				v182 = and_r(v111, v181);
				v183 = any(&v182);
				if v183 {
					v185 = v78.wrapping_add(24u64);
					v186 = (((v185 as u64)) as *const u32).read_unaligned();
					v187 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v182, v64, v186);
					v188 = (((v185 as u64)) as *const u32).read_unaligned();
					v189 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v182, v64, v188);
					v191 = (((v189.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v193 = add_r(splat(v191 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words2(v193); stj_u32(v182, splat(0u32 as u32), |j| ((0u64.wrapping_add((v187 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v199 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v199.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
					v205 = (((v78.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
					v206 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v205);
					v208 = (((v206.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v209 = 320u32.wrapping_add(v208);
					v211 = (((v206.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v213 = v209.wrapping_sub(v211).checked_div(4u32).unwrap_or(0);
					v216 = v213;
					break 'b25;
				} else {
					v216 = 0u32;
					break 'b25;
				}
			}
			'b28: {
				v218 = clt_r(v92, splat(v216 as u32));
				v219 = and_r(v111, v218);
				v220 = any(&v219);
				if v220 {
					v222 = v78.wrapping_add(28u64);
					v223 = (((v222 as u64)) as *const u32).read_unaligned();
					v224 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v219, v64, v223);
					v225 = (((v222 as u64)) as *const u32).read_unaligned();
					v226 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v219, v64, v225);
					v228 = (((v226.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v230 = add_r(splat(v228 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words2(v230); stj_u32(v219, splat(0u32 as u32), |j| ((0u64.wrapping_add((v224 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b28;
				} else {
					break 'b28;
				}
			}
			'b31: {
				v236 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v236.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
					v242 = (((v78.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
					v243 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v242);
					v245 = (((v243.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v246 = 320u32.wrapping_add(v245);
					v248 = (((v243.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v250 = v246.wrapping_sub(v248).checked_div(4u32).unwrap_or(0);
					v253 = v250;
					break 'b31;
				} else {
					v253 = 0u32;
					break 'b31;
				}
			}
			'b34: {
				v255 = clt_r(v92, splat(v253 as u32));
				v256 = and_r(v111, v255);
				v257 = any(&v256);
				if v257 {
					v259 = v78.wrapping_add(32u64);
					v260 = (((v259 as u64)) as *const u32).read_unaligned();
					v261 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v256, v64, v260);
					v262 = (((v259 as u64)) as *const u32).read_unaligned();
					v263 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v256, v64, v262);
					v265 = (((v263.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v267 = add_r(splat(v265 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words2(v267); stj_u32(v256, splat(0u32 as u32), |j| ((0u64.wrapping_add((v261 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b34;
				} else {
					break 'b34;
				}
			}
			'b37: {
				v273 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v273.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
					v279 = (((v78.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v280 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v279);
					v282 = (((v280.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v283 = 320u32.wrapping_add(v282);
					v285 = (((v280.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v287 = v283.wrapping_sub(v285).checked_div(4u32).unwrap_or(0);
					v290 = v287;
					break 'b37;
				} else {
					v290 = 0u32;
					break 'b37;
				}
			}
			'b40: {
				v292 = clt_r(v92, splat(v290 as u32));
				v293 = and_r(v111, v292);
				v294 = any(&v293);
				if v294 {
					v296 = v78.wrapping_add(36u64);
					v297 = (((v296 as u64)) as *const u32).read_unaligned();
					v298 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v293, v64, v297);
					v299 = (((v296 as u64)) as *const u32).read_unaligned();
					v300 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v293, v64, v299);
					v302 = (((v300.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v304 = add_r(splat(v302 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words2(v304); stj_u32(v293, splat(0u32 as u32), |j| ((0u64.wrapping_add((v298 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b40;
				} else {
					break 'b40;
				}
			}
			'b43: {
				v310 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v310.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
					v316 = (((v78.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v317 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v316);
					v319 = (((v317.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v320 = 320u32.wrapping_add(v319);
					v322 = (((v317.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v324 = v320.wrapping_sub(v322).checked_div(4u32).unwrap_or(0);
					v327 = v324;
					break 'b43;
				} else {
					v327 = 0u32;
					break 'b43;
				}
			}
			'b46: {
				v329 = clt_r(v92, splat(v327 as u32));
				v330 = and_r(v111, v329);
				v331 = any(&v330);
				if v331 {
					v333 = v78.wrapping_add(40u64);
					v334 = (((v333 as u64)) as *const u32).read_unaligned();
					v335 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v330, v64, v334);
					v336 = (((v333 as u64)) as *const u32).read_unaligned();
					v337 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v330, v64, v336);
					v339 = (((v337.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v341 = add_r(splat(v339 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words2(v341); stj_u32(v330, splat(0u32 as u32), |j| ((0u64.wrapping_add((v335 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b46;
				} else {
					break 'b46;
				}
			}
			'b49: {
				v347 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v347.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
					v353 = (((v78.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v354 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v353);
					v356 = (((v354.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v357 = 320u32.wrapping_add(v356);
					v359 = (((v354.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v361 = v357.wrapping_sub(v359).checked_div(4u32).unwrap_or(0);
					v364 = v361;
					break 'b49;
				} else {
					v364 = 0u32;
					break 'b49;
				}
			}
			'b52: {
				v366 = clt_r(v92, splat(v364 as u32));
				v367 = and_r(v111, v366);
				v368 = any(&v367);
				if v368 {
					v370 = v78.wrapping_add(44u64);
					v371 = (((v370 as u64)) as *const u32).read_unaligned();
					v372 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v367, v64, v371);
					v373 = (((v370 as u64)) as *const u32).read_unaligned();
					v374 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v367, v64, v373);
					v376 = (((v374.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v378 = add_r(splat(v376 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words2(v378); stj_u32(v367, splat(0u32 as u32), |j| ((0u64.wrapping_add((v372 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b52;
				} else {
					break 'b52;
				}
			}
			'b55: {
				v384 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v384.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
					v390 = (((v78.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v391 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v390);
					v393 = (((v391.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v394 = 320u32.wrapping_add(v393);
					v396 = (((v391.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v398 = v394.wrapping_sub(v396).checked_div(4u32).unwrap_or(0);
					v401 = v398;
					break 'b55;
				} else {
					v401 = 0u32;
					break 'b55;
				}
			}
			v403 = clt_r(v92, splat(v401 as u32));
			v404 = and_r(v111, v403);
			v405 = any(&v404);
			if v405 {
				v407 = v78.wrapping_add(48u64);
				v408 = (((v407 as u64)) as *const u32).read_unaligned();
				v409 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v404, v64, v408);
				v410 = (((v407 as u64)) as *const u32).read_unaligned();
				v411 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v404, v64, v410);
				v413 = (((v411.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v415 = add_r(splat(v413 as u32), mul_r(splat(4u32 as u32), v92));
				{ let i = words2(v415); stj_u32(v404, splat(0u32 as u32), |j| ((0u64.wrapping_add((v409 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `atom_is`, called.
pub(super) unsafe fn ie4093282014ee5c5(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v8: R<2>;
	let mut v11: u32;
	let mut v15: bool;
	let mut v17: u32;
	let mut v18: u64;
	let mut v20: u32;
	let mut v21: u32;
	let mut v24: i32;
	let mut v27: i32;
	let mut v29: i32;
	let mut v30: u32;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v53: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v78: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v82: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	'b3: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v15 = false;
		v17 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v21 = v17.wrapping_add(88u32);
		v24 = (((v21 & ((!0u32)))) as i32);
		v27 = (((v18.wrapping_add(((v21 as u64))) as u64)) as *const i32).read_unaligned();
		v29 = v24.wrapping_add(v27.wrapping_mul((1i64 as i32)));
		v30 = (v29 as u32);
		v32 = ceq_r(a1, splat(0u32 as u32));
		v33 = bic_r(v2, v32);
		v34 = any(&v33);
		if v34 {
			v37 = i78cffbd15f5a8ecb(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v33, a0, sub_r(a1, splat(1u32 as u32)));
			v38 = bsl_r(v33, v37, splat(0u32 as u32));
			v41 = v38;
			break 'b3;
		} else {
			v41 = splat(0u32 as u32);
			break 'b3;
		}
	}
	v42 = i78cffbd15f5a8ecb(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, a0, a1);
	v43 = fla(cx.fp as u64 + 2304, 4);
	{ let i = words2(iota(0)); stj_u32(v2, splat(v20 as u32), |j| (((cx.fp as u64 + 2304)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
	(v46, v47, v48, v49, v50) = (v2, splat(v11 as u32), v41, splat(if v15 { u32::MAX } else { 0 }), v8);
	'l4: loop {
		'b9: {
			v51 = any(&v46);
			if v51 {
				v60 = fla(cx.fp as u64 + 2560, 4);
				v61 = i68c13b0f5aa23acc(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v46, splat64(a2 as u64), v43, v60);
				v62 = bsl_r(v46, v61, v47);
				v63 = cne_r(v61, splat(0u32 as u32));
				v66 = and_r(v63, cne_r(v62, splat(4294967295u32 as u32)));
				v67 = and_r(v46, v66);
				v68 = any(&v67);
				if v68 {
					(v73, v74, v75, v76, v77) = (v67, splat(0u32 as u32), v48, v49, v50);
					'l10: loop {
						'b15: {
							v78 = any(&v73);
							if v78 {
								v85 = clt_r(v74, v62);
								v86 = and_r(v73, v85);
								v87 = any(&v86);
								if v87 {
									v90 = cge_r(v75, v42);
									v91 = v90;
									v92 = bic_r(v86, v91);
									v93 = add_r(splat(v30 as u32), v75);
									v96 = ld_u8(base_on(&v92, 0u64.wrapping_add((v18 as u64))), ix_on(v92, v93), 1);
									v97 = v96;
									v98 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 2560)) as *const u32).add(4 * r))));
									v104 = orr_r(v90, cne_r(v97, and_r(R(core::array::from_fn(|r| vshlq_u32(v98.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(mul_r(splat(8u32 as u32), v74).0[r], vdupq_n_u32(31))))))), splat(255u32 as u32))));
									v105 = and_r(v86, v104);
									v106 = bsl_r(v105, splat(if false { u32::MAX } else { 0 }), v76);
									v107 = orr_r(v77, v105);
									v108 = bic_r(v86, v107);
									v109 = any(&v108);
									if v109 {
										v113 = bsl_r(v108, add_r(v74, splat(1u32 as u32)), v74);
										v115 = bsl_r(v108, add_r(v75, splat(1u32 as u32)), v75);
										(v73, v74, v75, v76, v77) = (v108, v113, v115, v106, v107);
										continue 'l10;
									} else {
										(v80, v81) = (v107, v106);
										break 'b15;
									}
								} else {
									(v80, v81) = (v77, v76);
									break 'b15;
								}
							} else {
								(v80, v81) = (v77, v76);
								break 'b15;
							}
						}
						v82 = bic_r(v67, v80);
						(v46, v47, v48, v49, v50) = (v82, v62, v75, v81, v80);
						continue 'l4;
					}
				} else {
					v53 = v62;
					break 'b9;
				}
			} else {
				v53 = v47;
				break 'b9;
			}
		}
		v54 = bic_r(v2, v50);
		v55 = ceq_r(v53, splat(0u32 as u32));
		return bsl_r(v54, and_r(v55, ceq_r(v48, v42)), v49);
	}
}

/// `state_get`, called.
pub(super) unsafe fn ie420ce587c95dfaf(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: u32) -> R<4> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<4>;
	let mut v8: R<4>;
	let mut v10: R<4>;
	v0 = k;
	v5 = iea5deb9681374e7e(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
	v6 = fla(cx.fp as u64 + 6400, 80);
	i6a5bc85b45ae10d0(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v5);
	v8 = fla(cx.fp as u64 + 18432, 80);
	cpy(at((cx.fp as u64 + 6400), iota(0), 80), at((cx.fp as u64 + 18432), iota(0), 80), &v0, 80);
	v10 = idaec5f4dc577cf04(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, v6, splat(a2 as u32), splat(a3 as u32));
	return v10;
}

/// `ranged_get`, called.
pub(super) unsafe fn ie43a7af2a7bc4c16(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v8: R<2>;
	let mut v13: R<2>;
	let mut v19: i64;
	let mut v23: i64;
	let mut v25: i32;
	let mut v31: u64;
	let mut v32: R<2>;
	let mut v34: R<4>;
	let mut v37: i64;
	let mut v39: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: R<2>;
	let mut v70: R<4>;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v78: R<2>;
	let mut v80: R<4>;
	let mut v84: R<4>;
	let mut v87: R<4>;
	'b3: {
		v8 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v19 = 0i64;
		v23 = (((8u32 & ((!3u32)))) as i64);
		v25 = (((a0.wrapping_add(8u64) as u64)) as *const i32).read_unaligned();
		v31 = a0.wrapping_add(((((v23.wrapping_add((((v25 as i64)).wrapping_mul((4i64 as i64)))) as u32)) as u64)));
		v32 = mul_r(a2, splat(24u32 as u32));
		v34 = add64(splat64(v31 as u64), cat_w(v32, R([vdupq_n_u32(0); 2])));
		v37 = (((16u32 & ((!7u32)))) as i64);
		v39 = ld_u32((0u64.wrapping_add((v31 as u64)).wrapping_add(16u64)) as *const u8, ix_on(v8, v32), 1);
		v45 = add64(v34, cat_w((lo::<2, 4>(add64(splat64(v37 as u64), mul64(sx64(v39), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
		v46 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))));
		v47 = and_r(a1, splat(4095u32 as u32));
		v49 = ld_u32((0u64.wrapping_add((v31 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v8, v32), 1);
		v51 = ceq_r(v49, splat(1u32 as u32));
		v52 = and_r(v8, v51);
		v53 = any(&v52);
		if v53 {
			v58 = ie7699f0798434d09(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v52, add64(v45, cat_w(mul_r(v46, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v47);
			(v61, v62) = (v52, v58);
			break 'b3;
		} else {
			(v61, v62) = (v13, splat64(v19 as u64));
			break 'b3;
		}
	}
	'b6: {
		v63 = bic_r(v8, v61);
		v64 = any(&v63);
		if v64 {
			v66 = mul_r(splat(2u32 as u32), v46);
			v70 = ie7699f0798434d09(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v63, add64(v45, cat_w(mul_r(v66, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v47);
			v75 = ie7699f0798434d09(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v63, add64(v45, cat_w(mul_r(add_r(v66, splat(1u32 as u32)), splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v47);
			v76 = v70;
			v78 = ld_u32((0u64.wrapping_add((v31 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v63, v32), 1);
			v80 = shlv64(v76, and_r(lo::<2, 4>(cat_w(v78, R([vdupq_n_u32(0); 2]))), splat(63)));
			v84 = bsl_w(v63, orr_r(v80, v75), v62);
			v87 = v84;
			break 'b6;
		} else {
			v87 = v62;
			break 'b6;
		}
	}
	return v87;
}

/// `packed_perm`, called.
pub(super) unsafe fn ie48652b40c73f82e(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v5: R<2>;
	let mut v8: R<2>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v22: i64;
	let mut v24: R<2>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v42: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v57: R<4>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v70: R<2>;
	'b4: {
		v5 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v13 = 0u64;
		v14 = (l64(a0)[first(&v5)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v5, v16);
		v18 = any(&v17);
		if v18 {
			v22 = (((40u32 & ((!7u32)))) as i64);
			v24 = lda_u32(add64(a0, splat64(40u64 as u64)), v5);
			v30 = add64(a0, cat_w((lo::<2, 4>(add64(splat64(v22 as u64), mul64(sx64(v24), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
			v32 = lda_u32(add64(a0, splat64(12u64 as u64)), v5);
			(v38, v39, v40, v41) = (v5, splat(0u32 as u32), splat64(v13 as u64), v8);
			'l3: loop {
				'b9: {
					v42 = any(&v38);
					if v42 {
						v50 = clt_r(v39, v32);
						v51 = and_r(v38, v50);
						v52 = any(&v51);
						if v52 {
							v57 = add64(v30, cat_w(mul_r(v39, splat(200u32 as u32)), R([vdupq_n_u32(0); 2])));
							v59 = lda_u32(add64(v57, splat64(0u64 as u64)), v51);
							v61 = ceq_r(v59, a1);
							v62 = and_r(v51, v61);
							v63 = bsl_w(v62, v57, v40);
							v64 = orr_r(v41, v62);
							v65 = bic_r(v51, v64);
							v66 = any(&v65);
							if v66 {
								v70 = bsl_r(v65, add_r(v39, splat(1u32 as u32)), v39);
								(v38, v39, v40, v41) = (v65, v70, v63, v64);
								continue 'l3;
							} else {
								(v44, v45) = (v64, v63);
								break 'b9;
							}
						} else {
							(v44, v45) = (v41, v40);
							break 'b9;
						}
					} else {
						(v44, v45) = (v41, v40);
						break 'b9;
					}
				}
				v46 = bic_r(v5, v44);
				v47 = bsl_w(v46, splat64(0u64 as u64), v45);
				v36 = v47;
				break 'b4;
			}
		} else {
			v34 = iac4e731d5a718a47(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v14, a1);
			v36 = v34;
			break 'b4;
		}
	}
	return v36;
}

/// `sk_clear_form`, called.
pub(super) unsafe fn ie4d226916d1d958e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: R<2>, a5: u32) {
	let mut v1: R<2>;
	let mut v23: u8;
	let mut v24: u32;
	let mut v27: u32;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v44: u64;
	let mut v59: bool;
	let mut v52: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v67: u64;
	let mut v75: R<2>;
	'b3: {
		v1 = k;
		if ((a3.wrapping_sub(a2) >= 2u32)) {
			v23 = (((a1.wrapping_add(((a2.wrapping_add(1u32) as u64))) as u64)) as *const u8).read_unaligned();
			v24 = (v23 as u32);
			v27 = v24;
			break 'b3;
		} else {
			v27 = 4294967295u32;
			break 'b3;
		}
	}
	'b7: {
		if ((v27 == 1u32)) {
			(v34, v35) = (v1, a4);
			'l6: loop {
				v36 = any(&v34);
				if v36 {
					v39 = clt_r(v35, splat(4096u32 as u32));
					v40 = and_r(v34, v39);
					v41 = any(&v40);
					if v41 {
						v44 = a0.wrapping_add(2384u64);
						{ let i = words2(v35); stj_u32(v40, splat(0u32 as u32), |j| ((0u64.wrapping_add((v44 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						if v41 {
							v52 = bsl_r(v40, add_r(v35, splat(a5 as u32)), v35);
							(v34, v35) = (v40, v52);
							continue 'l6;
						} else {
							break 'b7;
						}
					} else {
						break 'b7;
					}
				} else {
					break 'b7;
				}
			}
		} else {
			break 'b7;
		}
	}
	if ((v27 == 3u32)) {
		(v57, v58) = (v1, a4);
		'l14: loop {
			v59 = any(&v57);
			if v59 {
				v62 = clt_r(v58, splat(8192u32 as u32));
				v63 = and_r(v57, v62);
				v64 = any(&v63);
				if v64 {
					v67 = a0.wrapping_add(51536u64);
					{ let i = words2(v58); stj_u32(v63, splat(0u32 as u32), |j| ((0u64.wrapping_add((v67 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					if v64 {
						v75 = bsl_r(v63, add_r(v58, splat(a5 as u32)), v58);
						(v57, v58) = (v63, v75);
						continue 'l14;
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

/// `sk_atomic_less`, called.
pub(super) unsafe fn ie4f908601c4040bf(cx: Cx, k: R<2>, a0: R<4>) {
	let mut v0: R<2>;
	let mut v2: R<2>;
	let mut v5: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v11: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	v0 = k;
	v2 = R([vdupq_n_u32(0); 2]);
	v5 = (l64(a0)[first(&v0)] as u64);
	v7 = eq64(a0, splat64(v5 as u64));
	v8 = bic_r(v0, v7);
	v9 = any(&v8);
	if v9 {
		v11 = lda_u32(a0, v0);
		(v15, v16, v17) = (v0, v11, v2);
		'l3: loop {
			v18 = any(&v15);
			if v18 {
				v21 = cne_r(v16, splat(0u32 as u32));
				v22 = and_r(v15, v21);
				v23 = any(&v22);
				if v23 {
					v27 = { let a = l64(a0); let xs = words2(v16); let ys = words2(sub_r(v16, splat(1u32 as u32))); let b = bits(&v22); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
					v29 = ceq_r(v27, v16);
					v30 = and_r(v22, v29);
					v31 = orr_r(v17, v30);
					v32 = bic_r(v22, v31);
					v33 = bsl_r(v32, v27, v16);
					(v15, v16, v17) = (v32, v33, v31);
					continue 'l3;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	} else {
		i8176c696d7c3fcb7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v5);
		return ;
	}
}

/// `phase_freeze`, called.
pub(super) unsafe fn ie58a8ff19eb02d10(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v4: R<2>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v16: u8;
	let mut v17: u32;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v23: u32;
	let mut v25: u64;
	let mut v29: u64;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v37: u64;
	let mut v41: u64;
	v4 = k;
	v11 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v12 = a1.wrapping_add(336u64);
	v13 = (((v12 as u64)) as *const u64).read_unaligned();
	v14 = (v13 as u32);
	v16 = (((v11.wrapping_add(48u64) as u64)) as *const u8).read_unaligned();
	v17 = (v16 as u32);
	v18 = fla(cx.fp as u64 + 7168, 216);
	i7620dd76b51c5a36(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, a0);
	v20 = fla(cx.fp as u64 + 38400, 216);
	cpy(at((cx.fp as u64 + 7168), iota(0), 216), at((cx.fp as u64 + 38400), iota(0), 216), &v4, 216);
	v22 = ld_u32(((cx.fp as u64 + 7168)) as *const u8, iota(0), 216);
	v23 = (((cx.fp as u64 + 7168).wrapping_add(first(&v4) as u64 * 216)) as *const u32).read_unaligned();
	ic988518b04cff925(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, a1, v14, v17, v23);
	v25 = (((v12 as u64)) as *const u64).read_unaligned();
	v29 = a1.wrapping_add((((((v25 as u32)).wrapping_add(12u32)) as u64)));
	v30 = fla(cx.fp as u64 + 14080, 248);
	i81b40c7811845cb2(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, a0, a1);
	v32 = fla(cx.fp as u64 + 39936, 248);
	cpy(at((cx.fp as u64 + 14080), iota(0), 248), at((cx.fp as u64 + 39936), iota(0), 248), &v4, 248);
	v34 = i036c0f0f6bc93d2d(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, v30);
	(((v29 as u64)) as *mut u32).write_unaligned((words2(v34)[last(&v4)] as u32));
	v37 = (((a1.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
	ic988518b04cff925(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, a1, ((v37 as u32)), 0u32, 0u32);
	v41 = (((a1.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
	ic988518b04cff925(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, a1, ((v41 as u32)), 0u32, 0u32);
	return ;
}

/// `merge_ranks_items_inner`, called.
pub(super) unsafe fn ie59405a93d41a429(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v66: R<4>;
	let mut v68: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<2>;
	let mut v123: R<2>;
	let mut v119: u32;
	let mut v121: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v150: u32;
	let mut v153: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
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
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v60, 176);
				v68 = i713e395c30bed966(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				v70 = ne64(v68, splat64(0u64 as u64));
				v71 = and_r(v60, v70);
				v72 = any(&v71);
				if v72 {
					sta_u32(add64(v68, splat64(0u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(4u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(8u64 as u64)), v71, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v84 = 0u32;
					'l13: loop {
						'b18: {
							v90 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v60, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v60, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v60, v113);
							if v115 {
								v141 = a1.wrapping_add((((v84.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v145 = i74e681c7cf128e5c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v43 as u32);
								break 'b25;
							}
						}
						v150 = (words2(bsl_r(v136, splat(0u32 as u32), v148))[first(&v60)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
						if v61 {
							v153 = v84.wrapping_add(1u32);
							if v61 {
								if ((v153 < v46)) {
									v84 = v153;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `po_kind`, called.
pub(super) unsafe fn ie5f0f89984feacb7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) -> R<4> {
	let mut v0: R<2>;
	let mut v9: u32;
	let mut v11: i64;
	let mut v13: i64;
	let mut v14: R<2>;
	let mut v15: R<4>;
	v0 = k;
	v9 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v11 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
	v13 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
	v14 = i6070b0325f56dc25(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v11, v13, a2);
	v15 = iff72d96e81eea049(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v9, v14, 4u32);
	return v15;
}

/// `consolidate_stats`'s chunk of every lane.
pub(super) unsafe fn ie60f55f6b2affc2f(cx: Cx) {
	let mut v9: R<2>;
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
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u32;
	let mut v42: u64;
	let mut v43: u64;
	let mut v49: u32;
	let mut v56: i64;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v66: u32;
	let mut v70: u32;
	let mut v75: u32;
	let mut v80: u32;
	let mut v94: u32;
	let mut v95: R<2>;
	let mut v96: u32;
	let mut v97: u64;
	let mut v98: u64;
	let mut v100: u64;
	let mut v103: u32;
	let mut v84: u32;
	let mut v89: u32;
	let mut v107: u32;
	let mut v111: u64;
	let mut v114: u64;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u32;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v128: u64;
	let mut v133: u32;
	let mut v134: bool;
	let mut v148: R<2>;
	let mut v145: u32;
	let mut v146: bool;
	let mut v139: u32;
	let mut v140: bool;
	let mut v149: bool;
	let mut v157: R<2>;
	let mut v153: u32;
	let mut v155: R<2>;
	let mut v169: R<4>;
	let mut v170: R<4>;
	let mut v172: R<4>;
	let mut v175: R<4>;
	let mut v176: u64;
	let mut v177: u32;
	let mut v178: u64;
	let mut v179: R<4>;
	let mut v180: R<2>;
	let mut v181: R<4>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v165: u32;
	let mut v159: i32;
	let mut v161: R<2>;
	let mut v188: R<4>;
	let mut v192: R<4>;
	let mut v196: u32;
	let mut v197: u64;
	let mut v198: R<4>;
	let mut v200: u32;
	let mut v201: u64;
	let mut v202: R<4>;
	let mut v204: R<4>;
	let mut v206: R<2>;
	let mut v207: R<4>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: u64;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v219: R<4>;
	let mut v223: R<4>;
	let mut v227: R<4>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v235: R<4>;
	let mut v239: R<4>;
	let mut v242: R<4>;
	let mut v244: R<4>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v265: R<4>;
	let mut v267: R<4>;
	let mut v268: R<4>;
	let mut v269: R<2>;
	let mut v271: R<4>;
	let mut v272: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v284: R<2>;
	let mut v286: R<2>;
	let mut v252: R<4>;
	let mut v254: R<4>;
	let mut v255: R<4>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: bool;
	let mut v290: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v297: R<2>;
	let mut v299: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v306: R<2>;
	let mut v308: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: i64;
	let mut v315: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<4>;
	let mut v320: R<4>;
	let mut v321: bool;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: bool;
	let mut v323: R<4>;
	let mut v324: R<4>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: bool;
	let mut v325: R<4>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: u32;
	let mut v372: R<4>;
	let mut v373: u32;
	let mut v342: R<4>;
	let mut v345: R<4>;
	let mut v374: R<2>;
	let mut v375: u32;
	let mut v376: R<2>;
	let mut v379: R<2>;
	let mut v381: R<4>;
	let mut v383: R<4>;
	let mut v384: R<4>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: R<4>;
	let mut v390: u32;
	let mut v346: bool;
	let mut v394: bool;
	let mut v349: R<2>;
	let mut v351: R<4>;
	let mut v353: R<4>;
	let mut v356: R<4>;
	let mut v401: R<4>;
	let mut v398: R<2>;
	let mut v399: bool;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v361: R<4>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v366: R<4>;
	let mut v402: R<4>;
	let mut v403: R<4>;
	let mut v464: R<4>;
	let mut v465: u32;
	let mut v405: R<2>;
	let mut v408: R<4>;
	let mut v411: R<2>;
	let mut v414: R<4>;
	let mut v369: R<2>;
	let mut v466: R<2>;
	let mut v467: u32;
	let mut v468: R<2>;
	let mut v471: R<2>;
	let mut v473: R<4>;
	let mut v475: R<4>;
	let mut v476: R<4>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: R<4>;
	let mut v482: u32;
	let mut v422: u32;
	let mut v424: u64;
	let mut v426: u32;
	let mut v428: u64;
	let mut v431: u64;
	let mut v432: u32;
	let mut v451: u64;
	let mut v492: R<4>;
	let mut v489: R<2>;
	let mut v490: bool;
	let mut v433: u32;
	let mut v438: u32;
	let mut v440: u64;
	let mut v444: u32;
	let mut v446: u64;
	let mut v447: i64;
	let mut v493: R<4>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: bool;
	let mut v499: R<2>;
	let mut v502: R<4>;
	let mut v505: R<2>;
	let mut v508: R<4>;
	let mut v456: u64;
	let mut v558: R<4>;
	let mut v559: R<4>;
	let mut v560: R<2>;
	let mut v561: u32;
	let mut v566: R<4>;
	let mut v567: R<2>;
	let mut v516: u32;
	let mut v518: u64;
	let mut v520: u32;
	let mut v522: u64;
	let mut v457: u32;
	let mut v525: u64;
	let mut v526: u32;
	let mut v545: u64;
	let mut v527: u32;
	let mut v532: u32;
	let mut v534: u64;
	let mut v538: u32;
	let mut v540: u64;
	let mut v541: i64;
	let mut v550: u64;
	let mut v551: u32;
	'b5: {
		v9 = R([vdupq_n_u32(u32::MAX); 2]);
		v10 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(3) as u64);
		v14 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v42 = (cx.tg as u64 + 0);
		v43 = (cx.tg as u64 + 528);
		v49 = 0u32;
		v56 = 0i64;
		v60 = (((v13.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v62 = (((v13.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v63 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v37 != 0)) {
			v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v70 = (((v37.wrapping_add((((v38 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v66 >= v70)) {
				return;
			} else {
				v75 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v80 = (((v37.wrapping_add((((v38.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v75 >= v80)) {
					return;
				} else {
					v84 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v89 = (((v37.wrapping_add((((v38.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v84 >= v89)) {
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
	v94 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v95 = iota(cx.lid0);
	v96 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v97 = (cx.fp as u64 + 16896);
	v98 = (cx.fp as u64 + 22528);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v9, v10, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36);
	v100 = (cx.fp as u64 + 80896);
	{ let f = [(v100 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v98 as u64) as *mut u8, 176); }
	{ let f = [(v98 as u64); 8]; core::ptr::copy(f[first(&v9)] as *const u8, (v97 as u64) as *mut u8, 176); }
	v103 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v9, v15, v13, v94);
	if ((v103 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v107 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v9, v15, v13, v103);
			v111 = v11.wrapping_add((((v103.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v114 = v12.wrapping_add(((v103.wrapping_mul(v62) as u64)));
			v120 = ((v103.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v121 = v14.wrapping_add(v120);
			v122 = v15.wrapping_add(v120);
			v123 = v94.wrapping_sub(v107);
			v125 = ceq_r(v95, splat(0u32 as u32));
			v126 = any(&v125);
			if v126 {
				'b17: {
					v128 = v42.wrapping_add(0u64);
					v133 = (((v121.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v134 = (v123 >= v133);
					if v134 {
						v148 = splat(if v134 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v145 = (((v122.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v146 = (v145 != 0u32);
							if v146 {
								v157 = splat(if v146 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v153 = (((v122.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v155 = bsl_r(v125, splat(if ((v153 != 0u32)) { u32::MAX } else { 0 }), splat(if v146 { u32::MAX } else { 0 }));
								v157 = v155;
								break 'b24;
							}
						}
						v159 = (words2(and_r(v157, splat(1)))[first(&v125)] as i32);
						v161 = bsl_r(v125, splat(if ((v159 != 0)) { u32::MAX } else { 0 }), splat(if v134 { u32::MAX } else { 0 }));
						v148 = v161;
						break 'b17;
					}
				}
				'b27: {
					v149 = (words2(v148)[first(&v125)] != 0);
					if v149 {
						v165 = 1u32;
						break 'b27;
					} else {
						v165 = 0u32;
						break 'b27;
					}
				}
				(((v128 as u64)) as *mut u32).write_unaligned(v165);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v139 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v140 = (v139 != 0u32);
		if v140 {
			return;
		} else {
			'b28: {
				v169 = fla(cx.fp as u64 + 29184, 216);
				v170 = fla(cx.fp as u64 + 36096, 216);
				i3adfb3ce3120c4a1(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v9, v97, v111, v114, true);
				v172 = fla(cx.fp as u64 + 83968, 216);
				cpy(at((cx.fp as u64 + 36096), iota(0), 216), at((cx.fp as u64 + 83968), iota(0), 216), &v9, 216);
				cpy(at((cx.fp as u64 + 29184), iota(0), 216), at((cx.fp as u64 + 36096), iota(0), 216), &v9, 216);
				v175 = fla(cx.fp as u64 + 43008, 64);
				v176 = v111.wrapping_add(4u64);
				v177 = (((v176 as u64)) as *const u32).read_unaligned();
				v178 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v9, v97, v177);
				v179 = fla(cx.fp as u64 + 29396, 216);
				v180 = ld_u32(((cx.fp as u64 + 29396)) as *const u8, iota(0), 216);
				v181 = fla(cx.fp as u64 + 45056, 64);
				v183 = splat(if ((v178 == v178)) { u32::MAX } else { 0 });
				v184 = bic_r(v9, v183);
				v185 = any(&v184);
				if v185 {
					ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v9, splat64(v178 as u64), v180);
					v188 = fla(cx.fp as u64 + 67072, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 67072), iota(0), 64), &v9, 64);
					break 'b28;
				} else {
					i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v9, v178, v180);
					v192 = fla(cx.fp as u64 + 67072, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 67072), iota(0), 64), &v9, 64);
					break 'b28;
				}
			}
			'b31: {
				cpy(at((cx.fp as u64 + 43008), iota(0), 64), at((cx.fp as u64 + 45056), iota(0), 64), &v9, 64);
				v196 = (((v176 as u64)) as *const u32).read_unaligned();
				v197 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v9, v97, v196);
				v198 = fla(cx.fp as u64 + 47360, 104);
				v200 = (((v111.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v201 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v9, v97, v200);
				v202 = fla(cx.fp as u64 + 64000, 64);
				cpy(at((cx.fp as u64 + 64000), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v9, 64);
				v204 = ld_u64(((cx.fp as u64 + 64000)) as *const u8, iota(0), 64);
				v206 = lda_u32(add64(v204, splat64(4u64 as u64)), R([vdupq_n_u32(u32::MAX); 2]));
				v207 = fla(cx.fp as u64 + 50688, 104);
				v209 = splat(if ((v201 == v201)) { u32::MAX } else { 0 });
				v210 = bic_r(v9, v209);
				v211 = (l64(v169)[first(&v9)] as u64);
				v213 = eq64(v169, splat64(v211 as u64));
				v214 = bic_r(v9, v213);
				v215 = orr_r(v210, v214);
				v216 = any(&v215);
				if v216 {
					ife8fc054dac84810(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v9, splat64(v201 as u64), v169, v206);
					v219 = fla(cx.fp as u64 + 90112, 104);
					cpy(at((cx.fp as u64 + 50688), iota(0), 104), at((cx.fp as u64 + 90112), iota(0), 104), &v9, 104);
					break 'b31;
				} else {
					i897e1a8cd2db1416(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v9, v201, v211, v206);
					v223 = fla(cx.fp as u64 + 90112, 104);
					cpy(at((cx.fp as u64 + 50688), iota(0), 104), at((cx.fp as u64 + 90112), iota(0), 104), &v9, 104);
					break 'b31;
				}
			}
			'b34: {
				cpy(at((cx.fp as u64 + 47360), iota(0), 104), at((cx.fp as u64 + 50688), iota(0), 104), &v9, 104);
				v227 = fla(cx.fp as u64 + 54016, 288);
				v229 = splat(if ((v197 == v197)) { u32::MAX } else { 0 });
				v230 = bic_r(v9, v229);
				v231 = orr_r(v214, v230);
				v232 = any(&v231);
				if v232 {
					i73f047181c8b16e8(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v9, v169, splat64(v197 as u64));
					v235 = fla(cx.fp as u64 + 89088, 288);
					cpy(at((cx.fp as u64 + 54016), iota(0), 288), at((cx.fp as u64 + 89088), iota(0), 288), &v9, 288);
					break 'b34;
				} else {
					i24d625fa75795bec(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v9, v211, v197);
					v239 = fla(cx.fp as u64 + 89088, 288);
					cpy(at((cx.fp as u64 + 54016), iota(0), 288), at((cx.fp as u64 + 89088), iota(0), 288), &v9, 288);
					break 'b34;
				}
			}
			v242 = fla(cx.fp as u64 + 64256, 104);
			cpy(at((cx.fp as u64 + 64256), iota(0), 104), at((cx.fp as u64 + 47360), iota(0), 104), &v9, 104);
			v244 = fla(cx.fp as u64 + 67584, 288);
			cpy(at((cx.fp as u64 + 67584), iota(0), 288), at((cx.fp as u64 + 54016), iota(0), 288), &v9, 288);
			(v247, v248, v249) = (v9, splat(v123 as u32), splat(0u32 as u32));
			'l35: loop {
				'b40: {
					v250 = any(&v247);
					if v250 {
						v265 = add64(v244, splat64(12u64 as u64));
						v267 = mul64(cat_w(v249, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
						v268 = add64(v265, v267);
						v269 = lda_u32(v268, v247);
						v271 = add64(add64(v244, splat64(24u64 as u64)), v267);
						v272 = lda_u32(v271, v247);
						v275 = cge_r(v248, mul_r(v269, v272));
						v276 = and_r(v247, v275);
						v277 = any(&v276);
						if v277 {
							v280 = lda_u32(v268, v276);
							v281 = lda_u32(v271, v276);
							v284 = bsl_r(v276, sub_r(v248, mul_r(v280, v281)), v248);
							v286 = bsl_r(v276, add_r(v249, splat(1u32 as u32)), v249);
							(v247, v248, v249) = (v276, v284, v286);
							continue 'l35;
						} else {
							break 'b40;
						}
					} else {
						break 'b40;
					}
				}
				'b43: {
					v252 = add64(v244, splat64(24u64 as u64));
					v254 = mul64(cat_w(v249, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
					v255 = add64(v252, v254);
					v256 = lda_u32(v255, R([vdupq_n_u32(u32::MAX); 2]));
					v257 = { let w0 = words2(v248); let w1 = words2(v256); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) };
					v258 = lda_u32(v255, R([vdupq_n_u32(u32::MAX); 2]));
					v259 = { let w0 = words2(v248); let w1 = words2(v258); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) };
					v261 = ceq_r(v249, splat(0u32 as u32));
					v262 = bic_r(v9, v261);
					v263 = any(&v261);
					if v263 {
						v290 = i036c0f0f6bc93d2d(Cx { fp: cx.fp.wrapping_add(80896), ..cx }, v261, add64(v244, splat64(40u64 as u64)));
						v293 = v290;
						break 'b43;
					} else {
						v293 = splat(v49 as u32);
						break 'b43;
					}
				}
				'b46: {
					v294 = any(&v262);
					if v294 {
						v297 = lda_u32(add64(v244, v254), v262);
						v299 = add_r(add_r(v297, splat(40u32 as u32)), splat(0u32 as u32));
						v302 = ld_u32((0u64.wrapping_add((v197 as u64))) as *const u8, ix_on(v262, v299), 1);
						v303 = bsl_r(v262, v302, v293);
						v306 = v303;
						break 'b46;
					} else {
						v306 = v293;
						break 'b46;
					}
				}
				v308 = mul_r(add_r(v259, splat(1u32 as u32)), splat(1024u32 as u32));
				v310 = clt_r(v308, v306);
				v311 = bic_r(v9, v310);
				v312 = bsl_r(v311, v306, v308);
				v313 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
				v315 = add_r(mul_r(v259, splat(1024u32 as u32)), v95);
				(v317, v318, v319, v320) = (v9, v315, splat64((9223372036854775807i64 as i64) as u64), splat64(v313 as u64));
				'l47: loop {
					'b52: {
						v321 = any(&v317);
						if v321 {
							v331 = clt_r(v318, v312);
							v332 = and_r(v317, v331);
							v333 = any(&v332);
							if v333 {
								'b56: {
									v336 = and_r(v332, v261);
									v337 = bic_r(v332, v261);
									v338 = any(&v336);
									if v338 {
										v342 = i04adf98e4e40460d(Cx { fp: cx.fp.wrapping_add(80896), ..cx }, v336, add64(v244, splat64(40u64 as u64)), v318, v257);
										v345 = v342;
										break 'b56;
									} else {
										v345 = splat64(v56 as u64);
										break 'b56;
									}
								}
								'b63: {
									v346 = any(&v337);
									if v346 {
										v349 = lda_u32(add64(v244, v254), v337);
										v351 = id4be633739f42e2a(Cx { fp: cx.fp.wrapping_add(82432), ..cx }, v337, splat64(v197 as u64), add_r(v349, splat(40u32 as u32)), v318, v257);
										v353 = bsl_w(v337, v351, v345);
										v356 = v353;
										break 'b63;
									} else {
										v356 = v345;
										break 'b63;
									}
								}
								v358 = lt64s(v356, v319);
								v359 = bic_r(v332, v358);
								v361 = bsl_w(v332, bsl_w(v359, v319, v356), v319);
								v363 = lt64s(v320, v356);
								v364 = bic_r(v332, v363);
								v366 = bsl_w(v332, bsl_w(v364, v320, v356), v320);
								if v333 {
									v369 = bsl_r(v332, add_r(v318, splat(v96 as u32)), v318);
									(v317, v318, v319, v320) = (v332, v369, v361, v366);
									continue 'l47;
								} else {
									(v323, v324) = (v361, v366);
									break 'b52;
								}
							} else {
								(v323, v324) = (v319, v320);
								break 'b52;
							}
						} else {
							(v323, v324) = (v319, v320);
							break 'b52;
						}
					}
					v325 = v323;
					v326 = and_r(v95, splat(7));
					v327 = R(core::array::from_fn(|r| vshlq_u32(v95.0[r], vdupq_n_s32(-3))));
					v328 = v96.checked_div(8u32).unwrap_or(0);
					(v372, v373) = (v325, 1u32);
					'l55: loop {
						v374 = lo::<2, 4>(v372);
						v375 = (v373 & 7u32);
						v376 = { let v = words2(v374); let l = words2(splat(v375 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
						v379 = { let v = words2((lo::<2, 4>(shr64(v372, (32u64 as u32) % 64)))); let l = words2(splat(v375 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
						v381 = shl64(cat_w(v379, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
						v383 = orr_r(v381, cat_w(v376, R([vdupq_n_u32(0); 2])));
						v384 = v372;
						v387 = lt64s(v384, v383);
						v388 = bic_r(v9, v387);
						v389 = bsl_w(v388, v383, v372);
						v390 = v373.wrapping_shl(1u32 as u32);
						if ((v390 < 8u32)) {
							(v372, v373) = (v389, v390);
							continue 'l55;
						} else {
							'b64: {
								v394 = (v328 <= 1u32);
								if v394 {
									v401 = v389;
									break 'b64;
								} else {
									'b70: {
										v398 = ceq_r(v326, splat(0u32 as u32));
										v399 = any(&v398);
										if v399 {
											v405 = mul_r(splat(2u32 as u32), v327);
											v408 = add64(splat64(v43 as u64), mul64(cat_w(v405, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
											{ let i = words2(v405); stj_u32(v398, (lo::<2, 4>(v389)), |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v411 = add_r(v405, splat(1u32 as u32));
											v414 = add64(splat64(v43 as u64), mul64(cat_w(v411, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
											{ let i = words2(v411); stj_u32(v398, (lo::<2, 4>(shr64(v389, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											break 'b70;
										} else {
											break 'b70;
										}
									}
									'b78: {
										v422 = (((v43.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
										v424 = ((v422 as u64)).wrapping_shl(32u64 as u32);
										v426 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
										v428 = (v424 | ((v426 as u64)));
										if ((1u32 < v328)) {
											(v431, v432) = (v428, 1u32);
											'l77: loop {
												'b87: {
													v433 = 2u32.wrapping_mul(v432);
													v438 = (((v43.wrapping_add((((v433.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v440 = ((v438 as u64)).wrapping_shl(32u64 as u32);
													v444 = (((v43.wrapping_add((((v433 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v446 = (v440 | ((v444 as u64)));
													v447 = (v431 as i64);
													if ((v447 < ((v446 as i64)))) {
														v456 = v431;
														break 'b87;
													} else {
														v456 = v446;
														break 'b87;
													}
												}
												v457 = v432.wrapping_add(1u32);
												if ((v457 < v328)) {
													(v431, v432) = (v456, v457);
													continue 'l77;
												} else {
													v451 = v456;
													break 'b78;
												}
											}
										} else {
											v451 = v428;
											break 'b78;
										}
									}
									v401 = splat64(v451 as u64);
									break 'b64;
								}
							}
							v402 = v401;
							v403 = v324;
							(v464, v465) = (v403, 1u32);
							'l69: loop {
								v466 = lo::<2, 4>(v464);
								v467 = (v465 & 7u32);
								v468 = { let v = words2(v466); let l = words2(splat(v467 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
								v471 = { let v = words2((lo::<2, 4>(shr64(v464, (32u64 as u32) % 64)))); let l = words2(splat(v467 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
								v473 = shl64(cat_w(v471, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
								v475 = orr_r(v473, cat_w(v468, R([vdupq_n_u32(0); 2])));
								v476 = v464;
								v479 = lt64s(v476, v475);
								v480 = bic_r(v9, v479);
								v481 = bsl_w(v480, v464, v475);
								v482 = v465.wrapping_shl(1u32 as u32);
								if ((v482 < 8u32)) {
									(v464, v465) = (v481, v482);
									continue 'l69;
								} else {
									'b79: {
										if v394 {
											v492 = v481;
											break 'b79;
										} else {
											'b86: {
												v489 = ceq_r(v326, splat(0u32 as u32));
												v490 = any(&v489);
												if v490 {
													v499 = mul_r(splat(2u32 as u32), v327);
													v502 = add64(splat64(v43 as u64), mul64(cat_w(v499, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
													{ let i = words2(v499); stj_u32(v489, (lo::<2, 4>(v481)), |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													v505 = add_r(v499, splat(1u32 as u32));
													v508 = add64(splat64(v43 as u64), mul64(cat_w(v505, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
													{ let i = words2(v505); stj_u32(v489, (lo::<2, 4>(shr64(v481, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b86;
												} else {
													break 'b86;
												}
											}
											'b93: {
												v516 = (((v43.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
												v518 = ((v516 as u64)).wrapping_shl(32u64 as u32);
												v520 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
												v522 = (v518 | ((v520 as u64)));
												if ((1u32 < v328)) {
													(v525, v526) = (v522, 1u32);
													'l92: loop {
														'b96: {
															v527 = 2u32.wrapping_mul(v526);
															v532 = (((v43.wrapping_add((((v527.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v534 = ((v532 as u64)).wrapping_shl(32u64 as u32);
															v538 = (((v43.wrapping_add((((v527 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v540 = (v534 | ((v538 as u64)));
															v541 = (v525 as i64);
															if ((v541 < ((v540 as i64)))) {
																v550 = v540;
																break 'b96;
															} else {
																v550 = v525;
																break 'b96;
															}
														}
														v551 = v526.wrapping_add(1u32);
														if ((v551 < v328)) {
															(v525, v526) = (v550, v551);
															continue 'l92;
														} else {
															v545 = v550;
															break 'b93;
														}
													}
												} else {
													v545 = v522;
													break 'b93;
												}
											}
											v492 = splat64(v545 as u64);
											break 'b79;
										}
									}
									v493 = v492;
									v495 = cne_r(v95, splat(0u32 as u32));
									v496 = bic_r(v9, v495);
									v497 = any(&v496);
									if v497 {
										v558 = ld_u64(((cx.fp as u64 + 64256)) as *const u8, iota(0), 104);
										v559 = fla(cx.fp as u64 + 64272, 104);
										v560 = ld_u32(((cx.fp as u64 + 64272)) as *const u8, iota(0), 104);
										v561 = 16u32.wrapping_mul(v123);
										sta_u64(add64(v558, cat_w(add_r(v560, splat(v561 as u32)), R([vdupq_n_u32(0); 2]))), v496, v402);
										v566 = ld_u64(((cx.fp as u64 + 64256)) as *const u8, iota(0), 104);
										v567 = ld_u32(((cx.fp as u64 + 64272)) as *const u8, iota(0), 104);
										sta_u64(add64(v566, cat_w(add_r(add_r(v567, splat(v561 as u32)), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v496, v493);
										return;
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
	}
}

/// `enc_row`, called.
pub(super) unsafe fn ie617dacd6d95b37b(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v21: R<2>;
	let mut v24: R<2>;
	v0 = k;
	v10 = (((a0.wrapping_add(248u64) as u64)) as *const u64).read_unaligned();
	v12 = (((a0.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
	v14 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
	v16 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
	v21 = add_r(splat(v12 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(add_r(splat(v14 as u32), a1), splat(v16 as u32)), a2)));
	v24 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, ix_on(v0, v21), 1);
	return bsl_r(v0, { let w0 = words2(v24); let w1 = words2(splat(v16 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
}

/// `house_clear_items_n`, called.
pub(super) unsafe fn ie648a3f02155970e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<2>;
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
		v13 = (((a2.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, v19);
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

/// `wave_retract_scan_inner`, called.
pub(super) unsafe fn ie66187bfff40bad7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v10: R<2>;
	let mut v61: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v65: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: u32;
	let mut v75: u32;
	let mut v79: u64;
	let mut v82: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v93: R<2>;
	let mut v98: u32;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v122: R<2>;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v135: u32;
	let mut v136: bool;
	let mut v140: u32;
	let mut v141: bool;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v145: u32;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v160: u32;
	let mut v162: u32;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v157: bool;
	let mut v167: bool;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<4>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v246: bool;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v180: R<4>;
	let mut v181: R<2>;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v199: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v248: R<4>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v220: bool;
	let mut v264: bool;
	let mut v469: u64;
	let mut v470: u64;
	let mut v222: bool;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: bool;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v277: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: bool;
	let mut v268: R<2>;
	let mut v269: bool;
	let mut v238: R<2>;
	let mut v289: R<2>;
	let mut v292: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v308: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v322: R<4>;
	let mut v313: R<2>;
	let mut v314: bool;
	let mut v325: R<2>;
	let mut v317: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: bool;
	let mut v466: R<2>;
	let mut v338: R<2>;
	let mut v342: R<2>;
	let mut v343: R<4>;
	let mut v344: u32;
	let mut v345: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v352: u32;
	let mut v353: R<2>;
	let mut v354: R<4>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: R<4>;
	let mut v362: bool;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v370: bool;
	let mut v364: R<2>;
	let mut v365: R<4>;
	let mut v373: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: bool;
	let mut v382: R<2>;
	let mut v385: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v392: R<2>;
	let mut v393: bool;
	let mut v396: R<2>;
	let mut v397: R<4>;
	let mut v457: u32;
	let mut v402: R<2>;
	let mut v407: R<2>;
	let mut v405: R<2>;
	let mut v398: R<2>;
	let mut v399: bool;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: bool;
	let mut v454: R<2>;
	let mut v418: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: bool;
	let mut v429: R<2>;
	let mut v435: bool;
	let mut v439: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v449: R<2>;
	let mut v451: R<4>;
	v10 = k;
	v61 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3 as u64)) as *const u32).read_unaligned();
	v65 = (cx.fp as u64 + 7936);
	v66 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v68 = (cx.fp as u64 + 41472);
	{ let f = [(v68 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v66 as u64) as *mut u8, 176); }
	{ let f = [(v66 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v65 as u64) as *mut u8, 176); }
	v71 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, a27);
	if ((v71 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v75 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, v71);
			v79 = a1.wrapping_add((((v71.wrapping_mul(v61) as u64)).wrapping_mul(4u64)));
			v82 = a2.wrapping_add(((v71.wrapping_mul(v63) as u64)));
			v88 = ((v71.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v89 = a4.wrapping_add(v88);
			v90 = a5.wrapping_add(v88);
			v93 = add_r(splat(a27.wrapping_sub(v75).wrapping_mul(8u32) as u32), a28);
			v98 = (((v89.wrapping_add((((0u32.wrapping_add(v64) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v99 = cge_r(v93, splat(v98 as u32));
			v100 = v99;
			v101 = bic_r(v10, v100);
			v102 = any(&v101);
			if v102 {
				'b8: {
					v105 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v106 = (v105 != 0u32);
					if v106 {
						v121 = splat(if v106 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v119 = bsl_r(v101, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
						v121 = v119;
						break 'b8;
					}
				}
				v122 = bsl_r(v101, v121, v99);
				v109 = v122;
				break 'b7;
			} else {
				v109 = v99;
				break 'b7;
			}
		}
		v110 = v109;
		v111 = and_r(v10, v110);
		v112 = bic_r(v10, v111);
		v113 = any(&v112);
		if v113 {
			'b15: {
				v125 = (((v79.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v126 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v112, v65, v125);
				v128 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v129 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v112, v65, v128);
				v131 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v133 = (((v82.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v135 = (((v129.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v136 = (v133 == 4u32);
				if v136 {
					v140 = (((v129.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
					v141 = (v140 == 0u32);
					v142 = splat(if v141 { u32::MAX } else { 0 });
					v143 = bic_r(v112, v142);
					v145 = (((base_on(&v143, (v129.wrapping_add(356u64) as u64)) as u64)) as *const u32).read_unaligned();
					v148 = splat(if ((v141 | ((v145 != 0u32)))) { u32::MAX } else { 0 });
					v149 = and_r(v112, v148);
					v150 = orr_r(v111, v149);
					v151 = bic_r(v112, v150);
					v152 = any(&v151);
					if v152 {
						v160 = (((v129.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v162 = (((v129.wrapping_add(368u64) as u64)) as *const u32).read_unaligned();
						(v165, v166) = (v151, splat(0u32 as u32));
						'l16: loop {
							v167 = any(&v165);
							if v167 {
								v170 = clt_r(v166, splat(v135 as u32));
								v171 = and_r(v165, v170);
								v172 = any(&v171);
								if v172 {
									'b31: {
										v175 = mul_r(splat(8u32 as u32), v166);
										v178 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v175, splat(5u32 as u32))));
										v180 = add64(splat64(v129 as u64), cat_w(v178, R([vdupq_n_u32(0); 2])));
										v181 = ld_u32((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v171, v178), 1);
										v184 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v175, splat(2u32 as u32))));
										v187 = ld_u32((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v171, v184), 1);
										v188 = cne_r(v187, splat(0u32 as u32));
										v189 = (v160 == 1u32);
										v191 = and_r(splat(if v189 { u32::MAX } else { 0 }), ceq_r(v181, splat(1u32 as u32)));
										v192 = v191;
										v193 = and_r(v171, v192);
										v196 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v175, splat(4u32 as u32))));
										v199 = ld_u32(base_on(&v193, 0u64.wrapping_add((v129 as u64))), ix_on(v193, v196), 1);
										v202 = and_r(v191, ceq_r(v199, splat(v162 as u32)));
										v203 = and_r(v171, v202);
										v204 = bic_r(v171, v202);
										v205 = any(&v203);
										if v205 {
											v209 = ceq_r(v188, R([vdupq_n_u32(0); 2]));
											v210 = bic_r(v203, v209);
											v213 = cle_r(sub_r(splat(4294967295u32 as u32), v187), splat(v162 as u32));
											v214 = bic_r(v210, v213);
											{ let i = words2(v178); stj_u32(v203, bsl_r(v210, bsl_r(v214, splat(7u32 as u32), splat(2u32 as u32)), splat(5u32 as u32)), |j| ((0u64.wrapping_add((v129 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b31;
										} else {
											break 'b31;
										}
									}
									'b41: {
										v220 = any(&v204);
										if v220 {
											v222 = (v160 == 2u32);
											v226 = and_r(and_r(splat(if v222 { u32::MAX } else { 0 }), ceq_r(v181, splat(3u32 as u32))), v188);
											v227 = and_r(v204, v226);
											v228 = any(&v227);
											if v228 {
												{ let i = words2(v178); stj_u32(v227, splat(6u32 as u32), |j| ((0u64.wrapping_add((v129 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												break 'b41;
											} else {
												break 'b41;
											}
										} else {
											break 'b41;
										}
									}
									v231 = bic_r(v171, v150);
									v232 = any(&v231);
									if v232 {
										v238 = bsl_r(v231, add_r(v166, splat(1u32 as u32)), v166);
										(v165, v166) = (v231, v238);
										continue 'l16;
									} else {
										(v155, v156) = (v151, v150);
										break 'b15;
									}
								} else {
									(v155, v156) = (v151, v150);
									break 'b15;
								}
							} else {
								(v155, v156) = (v151, v150);
								break 'b15;
							}
						}
					} else {
						(v155, v156) = (v151, v150);
						break 'b15;
					}
				} else {
					(v155, v156) = (v112, v111);
					break 'b15;
				}
			}
			v157 = any(&v155);
			if v157 {
				(v243, v244, v245) = (v155, splat(0u32 as u32), splat64(0u64 as u64));
				'l21: loop {
					'b30: {
						v246 = any(&v243);
						if v246 {
							v253 = clt_r(v244, splat(8u32 as u32));
							v254 = and_r(v243, v253);
							v255 = any(&v254);
							if v255 {
								(v260, v261, v262, v263) = (v254, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
								'l32: loop {
									'b44: {
										v264 = any(&v260);
										if v264 {
											v272 = clt_r(v261, splat(v135 as u32));
											v273 = and_r(v260, v272);
											v274 = any(&v273);
											if v274 {
												'b51: {
													v277 = i2567b3c28247c5c0(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v273, splat64(v126 as u64), splat64(v129 as u64), v261, v131, v133);
													v279 = cne_r(v277, v244);
													v280 = and_r(v273, v279);
													v281 = bic_r(v273, v280);
													v282 = bic_r(v281, v156);
													v283 = any(&v282);
													if v283 {
														v289 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v261), splat(5u32 as u32))));
														v292 = ld_u32((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v282, v289), 1);
														v294 = cne_r(v292, splat(6u32 as u32));
														v295 = bic_r(v282, v294);
														v296 = bsl_r(v295, splat(0u32 as u32), splat(1u32 as u32));
														v297 = ceq_r(v292, splat(6u32 as u32));
														v300 = orr_r(v297, ceq_r(v292, splat(7u32 as u32)));
														v301 = bic_r(v282, v300);
														v305 = bsl_r(v282, add_r(v262, add_r(v296, bsl_r(v301, splat(0u32 as u32), splat(1u32 as u32)))), v262);
														v306 = and_r(v282, v300);
														v308 = bsl_r(v306, add_r(v263, splat(1u32 as u32)), v263);
														(v311, v312) = (v305, v308);
														break 'b51;
													} else {
														(v311, v312) = (v262, v263);
														break 'b51;
													}
												}
												v313 = bic_r(v273, v156);
												v314 = any(&v313);
												if v314 {
													v317 = bsl_r(v313, add_r(v261, splat(1u32 as u32)), v261);
													(v260, v261, v262, v263) = (v313, v317, v311, v312);
													continue 'l32;
												} else {
													(v266, v267) = (v312, v311);
													break 'b44;
												}
											} else {
												(v266, v267) = (v263, v262);
												break 'b44;
											}
										} else {
											(v266, v267) = (v263, v262);
											break 'b44;
										}
									}
									'b54: {
										v268 = bic_r(v254, v156);
										v269 = any(&v268);
										if v269 {
											'b57: {
												if v136 {
													v325 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), v244));
													{ let i = words2(v325); stj_u32(v268, v266, |j| ((0u64.wrapping_add((v129 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													break 'b57;
												} else {
													break 'b57;
												}
											}
											v332 = ceq_r(v267, splat(0u32 as u32));
											v333 = and_r(v268, v332);
											v334 = bic_r(v268, v333);
											v335 = bic_r(v334, v156);
											v336 = any(&v335);
											if v336 {
												v338 = add_r(splat(2u32 as u32), v244);
												v342 = ld_u32((0u64.wrapping_add((v79 as u64))) as *const u8, ix_on(v335, v338), 4);
												v343 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v335, v65, v342);
												v344 = (words2(v267)[first(&v335)] as u32);
												v345 = i7d74189e460cf18f(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v335, v343, v344);
												v347 = ceq_r(v345, splat(4294967295u32 as u32));
												v348 = bic_r(v335, v347);
												v349 = bsl_r(v348, v345, splat(268435455u32 as u32));
												if v336 {
													(v352, v353, v354) = (0u32, v349, v245);
													'l64: loop {
														(v358, v359, v360, v361) = (v335, splat(0u32 as u32), v353, v354);
														'l65: loop {
															'b70: {
																v362 = any(&v358);
																if v362 {
																	v368 = clt_r(v359, splat(v135 as u32));
																	v369 = and_r(v358, v368);
																	v370 = any(&v369);
																	if v370 {
																		'b77: {
																			v373 = i2567b3c28247c5c0(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v369, splat64(v126 as u64), splat64(v129 as u64), v359, v131, v133);
																			v375 = cne_r(v373, v244);
																			v376 = and_r(v369, v375);
																			v377 = bic_r(v369, v376);
																			v378 = bic_r(v377, v156);
																			v379 = any(&v378);
																			if v379 {
																				'b80: {
																					v382 = mul_r(splat(8u32 as u32), v359);
																					v385 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v382, splat(5u32 as u32))));
																					v388 = ld_u32((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v378, v385), 1);
																					v389 = cne_r(v388, splat(6u32 as u32));
																					v390 = ceq_r(v388, splat(6u32 as u32));
																					v392 = orr_r(v390, ceq_r(v388, splat(7u32 as u32)));
																					v393 = (v352 != 0u32);
																					if v393 {
																						v402 = and_r(ceq_r(v392, R([vdupq_n_u32(0); 2])), splat(1));
																						v407 = v402;
																						break 'b80;
																					} else {
																						v405 = and_r(ceq_r(v389, R([vdupq_n_u32(0); 2])), splat(1));
																						v407 = v405;
																						break 'b80;
																					}
																				}
																				v409 = cne_r(v407, R([vdupq_n_u32(0); 2]));
																				v410 = and_r(v378, v409);
																				v411 = orr_r(v376, v410);
																				v412 = bic_r(v378, v411);
																				v413 = bic_r(v412, v156);
																				v414 = any(&v413);
																				if v414 {
																					'b89: {
																						if v393 {
																							v418 = bsl_r(v413, v389, splat(if v393 { u32::MAX } else { 0 }));
																							v421 = v418;
																							break 'b89;
																						} else {
																							v421 = splat(if v393 { u32::MAX } else { 0 });
																							break 'b89;
																						}
																					}
																					'b92: {
																						v422 = v421;
																						v423 = and_r(v413, v422);
																						v424 = bic_r(v413, v422);
																						v425 = any(&v423);
																						if v425 {
																							v429 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v382, splat(6u32 as u32))));
																							{ let i = words2(v429); stj_u32(v423, v360, |j| ((0u64.wrapping_add((v129 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							break 'b92;
																						} else {
																							break 'b92;
																						}
																					}
																					'b95: {
																						v435 = any(&v424);
																						if v435 {
																							v439 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v382, splat(3u32 as u32))));
																							{ let i = words2(v439); stj_u32(v424, v360, |j| ((0u64.wrapping_add((v129 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							break 'b95;
																						} else {
																							break 'b95;
																						}
																					}
																					v446 = cne_r(v360, splat(268435455u32 as u32));
																					v447 = and_r(v413, v446);
																					v449 = bsl_r(v447, add_r(v360, splat(1u32 as u32)), v360);
																					v451 = bsl_w(v447, add64(v361, splat64(1u64 as u64)), v361);
																					(v396, v397) = (v449, v451);
																					break 'b77;
																				} else {
																					(v396, v397) = (v360, v361);
																					break 'b77;
																				}
																			} else {
																				(v396, v397) = (v360, v361);
																				break 'b77;
																			}
																		}
																		v398 = bic_r(v369, v156);
																		v399 = any(&v398);
																		if v399 {
																			v454 = bsl_r(v398, add_r(v359, splat(1u32 as u32)), v359);
																			(v358, v359, v360, v361) = (v398, v454, v396, v397);
																			continue 'l65;
																		} else {
																			(v364, v365) = (v396, v397);
																			break 'b70;
																		}
																	} else {
																		(v364, v365) = (v360, v361);
																		break 'b70;
																	}
																} else {
																	(v364, v365) = (v360, v361);
																	break 'b70;
																}
															}
															if v336 {
																v457 = v352.wrapping_add(1u32);
																if v336 {
																	if ((v457 < 2u32)) {
																		(v352, v353, v354) = (v457, v364, v365);
																		continue 'l64;
																	} else {
																		v322 = v365;
																		break 'b54;
																	}
																} else {
																	v322 = v365;
																	break 'b54;
																}
															} else {
																v322 = v365;
																break 'b54;
															}
														}
													}
												} else {
													v322 = v245;
													break 'b54;
												}
											} else {
												v322 = v245;
												break 'b54;
											}
										} else {
											v322 = v245;
											break 'b54;
										}
									}
									if v269 {
										v466 = bsl_r(v268, add_r(v244, splat(1u32 as u32)), v244);
										(v243, v244, v245) = (v268, v466, v322);
										continue 'l21;
									} else {
										v248 = v322;
										break 'b30;
									}
								}
							} else {
								v248 = v245;
								break 'b30;
							}
						} else {
							v248 = v245;
							break 'b30;
						}
					}
					v249 = bic_r(v155, v156);
					v250 = any(&v249);
					if v250 {
						v469 = v129.wrapping_add(344u64);
						v470 = (((v469 as u64)) as *const u64).read_unaligned();
						(((v469 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v470 as u64), v248))[last(&v249)] as u64));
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
	}
}

/// `plan_order_patterns`'s chunk of every lane.
pub(super) unsafe fn ie6c93f3dc54740bc(cx: Cx) {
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
	i931bf83ab7a3da23(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ch_rule_row`, called.
pub(super) unsafe fn ie6cc8aa9dd10ba01(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: u32;
	let mut v7: bool;
	let mut v13: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	'b3: {
		v0 = k;
		v6 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v7 = (v6 == 4294967295u32);
		if v7 {
			v13 = splat(if v7 { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v10 = i957df15146270f00(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v0, a0, v6);
			v11 = cge_r(a1, v10);
			v13 = v11;
			break 'b3;
		}
	}
	'b6: {
		v14 = v13;
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = idcc83c02d1cc97d4(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v15, a0, v6, a1);
			v20 = bsl_r(v15, ceq_r(v18, R([vdupq_n_u32(0); 2])), v13);
			v23 = v20;
			break 'b6;
		} else {
			v23 = v13;
			break 'b6;
		}
	}
	v24 = v23;
	v25 = and_r(v0, v24);
	v26 = bic_r(v0, v25);
	return bsl_r(v26, a1, splat(4294967295u32 as u32));
}


//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `k0_pass_docs_items_inner`, called.
pub(super) unsafe fn i24f60bba89daf850(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: R<4>;
	let mut v65: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v120: R<2>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<2>;
	let mut v135: u64;
	let mut v136: R<4>;
	let mut v138: R<4>;
	let mut v140: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v143: u64;
	let mut v145: u64;
	let mut v146: u32;
	let mut v149: u32;
	let mut v151: u32;
	let mut v154: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v57, 176);
				v65 = (l64(v63)[first(&v57) & 7] as u64);
				v66 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v65);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v57, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v57, ceq_r(v118, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v57, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v57, v108);
							if v110 {
								v135 = a2.wrapping_add(((v79.wrapping_mul(v47) as u64)));
								v136 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v109, 176);
								v138 = fla((cx.fp as u64).wrapping_add(28672), 176);
								cpyb((cx.fp as u64).wrapping_add(28672), (cx.fp as u64).wrapping_add(20480), &v109, 176);
								v140 = (((v135 as u64)) as *const u64).read_unaligned();
								v141 = (v140 as u32);
								v142 = (l64(v138)[first(&v109) & 7] as u64);
								v143 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v109, v142, v141);
								v145 = (((v143.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
								v146 = (v145 as u32);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v42;
								break 'b25;
							}
						}
						v151 = (words2(bsl_r(v131, splat(0u32 as u32), splat(v149 as u32)))[first(&v57) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v86, a3, v151);
						if v58 {
							v154 = v79.wrapping_add(1u32);
							if v58 {
								if ((v154 < v45)) {
									v79 = v154;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ch_next_step`, called.
pub(super) unsafe fn i24fb37576e5185e7(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: bool, a4: R<4>, a5: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v14: u32;
	let mut v40: R<2>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v56: R<4>;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v64: R<4>;
	let mut v65: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v89: R<2>;
	let mut v90: R<4>;
	let mut v91: R<4>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v98: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v108: R<2>;
	'b3: {
		v2 = k;
		v14 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v14 == 4294967295u32)) {
			v40 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v18 = fla((cx.fp as u64).wrapping_add(8960), 368);
			v19 = fla((cx.fp as u64).wrapping_add(40704), 368);
			v20 = fla((cx.fp as u64).wrapping_add(52480), 368);
			ic978fda851c43683(Cx { fp: cx.fp.wrapping_add(76288), ..cx }, v2, a0, splat(v14 as u32));
			v22 = fla((cx.fp as u64).wrapping_add(94208), 368);
			cpyb((cx.fp as u64).wrapping_add(52480), (cx.fp as u64).wrapping_add(94208), &v2, 368);
			cpyb((cx.fp as u64).wrapping_add(40704), (cx.fp as u64).wrapping_add(52480), &v2, 368);
			v25 = fla((cx.fp as u64).wrapping_add(41008), 368);
			{ let i = words2(iota(0)); stj_u32(v2, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(41008)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v27 = fla((cx.fp as u64).wrapping_add(40984), 368);
			{ let i = words2(iota(0)); stj_u64(v2, splat64(16u64 as u64), |j| (((cx.fp as u64).wrapping_add(40984)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v29 = fla((cx.fp as u64).wrapping_add(40968), 368);
			{ let i = words2(iota(0)); stj_u64(v2, a1, |j| (((cx.fp as u64).wrapping_add(40968)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v31 = fla((cx.fp as u64).wrapping_add(40976), 368);
			{ let i = words2(iota(0)); stj_u64(v2, a2, |j| (((cx.fp as u64).wrapping_add(40976)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v33 = fla((cx.fp as u64).wrapping_add(64512), 368);
			cpyb((cx.fp as u64).wrapping_add(64512), (cx.fp as u64).wrapping_add(40704), &v2, 368);
			v35 = fla((cx.fp as u64).wrapping_add(20736), 368);
			cpyb((cx.fp as u64).wrapping_add(20736), (cx.fp as u64).wrapping_add(64512), &v2, 368);
			cpyb((cx.fp as u64).wrapping_add(8960), (cx.fp as u64).wrapping_add(20736), &v2, 368);
			v38 = i97f44eed320163f9(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v2, v18);
			(v42, v43, v44, v45, v46) = (v2, v38, splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			'l4: loop {
				v47 = any(&v42);
				if v47 {
					v50 = cne_r(v43, splat(4294967295u32 as u32));
					v51 = and_r(v42, v50);
					v52 = any(&v51);
					if v52 {
						'b11: {
							v55 = i43031069ae5f5d92(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v51, a0, v14, v43);
							v56 = fla((cx.fp as u64).wrapping_add(40192), 80);
							i100902b3b6838ee9(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v51, a0, v55);
							v58 = fla((cx.fp as u64).wrapping_add(52224), 80);
							cpyb((cx.fp as u64).wrapping_add(40192), (cx.fp as u64).wrapping_add(52224), &v51, 80);
							v60 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v51, v56, v43, splat(2u32 as u32));
							v61 = i43031069ae5f5d92(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v51, a0, v14, v43);
							i100902b3b6838ee9(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v51, a0, v61);
							cpyb((cx.fp as u64).wrapping_add(40192), (cx.fp as u64).wrapping_add(52224), &v51, 80);
							v64 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v51, v56, v43, splat(3u32 as u32));
							v65 = (!a3);
							if v65 {
								v68 = lt64s(a4, v60);
								v69 = eq64(a4, v60);
								v74 = bsl_r(v51, ceq_r(orr_r(v68, and_r(v69, lt64s(a5, v64))), R([vdupq_n_u32(0); 2])), splat(if v65 { u32::MAX } else { 0 }));
								v77 = v74;
								break 'b11;
							} else {
								v77 = splat(if v65 { u32::MAX } else { 0 });
								break 'b11;
							}
						}
						'b16: {
							v78 = v77;
							v79 = and_r(v51, v78);
							v80 = bic_r(v51, v79);
							v81 = any(&v80);
							if v81 {
								'b17: {
									v83 = ceq_r(v44, splat(4294967295u32 as u32));
									v84 = v83;
									v85 = bic_r(v80, v84);
									v86 = any(&v85);
									if v86 {
										v93 = lt64s(v60, v45);
										v94 = eq64(v60, v45);
										v98 = bsl_r(v85, orr_r(v93, and_r(v94, lt64s(v64, v46))), v83);
										v101 = v98;
										break 'b17;
									} else {
										v101 = v83;
										break 'b17;
									}
								}
								v102 = v101;
								v103 = and_r(v80, v102);
								v104 = bsl_r(v103, v43, v44);
								v105 = bsl_w(v103, v60, v45);
								v106 = bsl_w(v103, v64, v46);
								(v89, v90, v91) = (v104, v105, v106);
								break 'b16;
							} else {
								(v89, v90, v91) = (v44, v45, v46);
								break 'b16;
							}
						}
						if v52 {
							v108 = i97f44eed320163f9(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v51, v18);
							(v42, v43, v44, v45, v46) = (v51, v108, v89, v90, v91);
							continue 'l4;
						} else {
							v40 = v89;
							break 'b3;
						}
					} else {
						v40 = v44;
						break 'b3;
					}
				} else {
					v40 = v44;
					break 'b3;
				}
			}
		}
	}
	return v40;
}

/// `po_colset`, called.
pub(super) unsafe fn i24fbebba1c03e912(cx: Cx, k: R<2>, a0: R<2>, a1: R<2>, a2: R<4>) -> R<4> {
	let mut v1: R<2>;
	let mut v11: R<2>;
	let mut v12: u32;
	let mut v13: R<4>;
	let mut v14: bool;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v16: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v34: u64;
	let mut v35: R<2>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v46: R<4>;
	let mut v48: u32;
	v1 = k;
	sta_u32(a2, v1, splat(0u32 as u32));
	(v11, v12, v13) = (v1, 0u32, splat64(0u64 as u64));
	'l1: loop {
		'b6: {
			v14 = any(&v11);
			if v14 {
				v18 = clt_r(splat(v12 as u32), a0);
				v21 = and_r(v18, splat(if ((v12 < 16u32)) { u32::MAX } else { 0 }));
				v22 = and_r(v11, v21);
				v23 = any(&v22);
				if v23 {
					'b9: {
						v29 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((v12 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
						v30 = and_r(v22, v29);
						v31 = any(&v30);
						if v31 {
							v34 = (v12 as u64);
							v35 = lda_u32(a2, v30);
							v40 = bsl_w(v30, orr_r(v13, shlv64(splat64(v34 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v35), R([vdupq_n_u32(0); 2]))), splat(63)))), v13);
							v41 = lda_u32(a2, v30);
							sta_u32(a2, v30, add_r(v41, splat(1u32 as u32)));
							v46 = v40;
							break 'b9;
						} else {
							v46 = v13;
							break 'b9;
						}
					}
					if v23 {
						v48 = v12.wrapping_add(1u32);
						(v11, v12, v13) = (v22, v48, v46);
						continue 'l1;
					} else {
						v16 = v46;
						break 'b6;
					}
				} else {
					v16 = v13;
					break 'b6;
				}
			} else {
				v16 = v13;
				break 'b6;
			}
		}
		return v16;
	}
}

/// `sk_label_slot`, called.
pub(super) unsafe fn i25043b7f8aa4ed06(cx: Cx, k: R<2>, a0: u64, a1: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v11: u64;
	let mut v13: u32;
	let mut v15: R<4>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: u64;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v42: R<2>;
	v1 = k;
	v11 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
	v13 = ((v11 as u32)).wrapping_sub(1u32);
	v15 = id2275f79c83e4f82(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, 0u64, 0u32, a1);
	v17 = and_r((lo::<2, 4>(v15)), splat(v13 as u32));
	(v19, v20) = (v1, v17);
	'l1: loop {
		v21 = any(&v19);
		if v21 {
			v23 = a0.wrapping_add(18768u64);
			v27 = add64(add64(splat64(v23 as u64), mul64(cat_w(v20, R([vdupq_n_u32(0); 2])), splat64(16u64 as u64))), splat64(0u64 as u64));
			v28 = ld_u64((0u64.wrapping_add((v23 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v19, v20), 16);
			v29 = ne64(v28, splat64((-1i64 as i64) as u64));
			v30 = v29;
			v31 = and_r(v19, v30);
			v32 = ld_u64(base_on(&v31, 0u64.wrapping_add((v23 as u64)).wrapping_add(0u64)), ix_on(v31, v20), 16);
			v35 = and_r(v29, ne64(v32, a1));
			v36 = and_r(v19, v35);
			v37 = any(&v36);
			if v37 {
				v42 = bsl_r(v36, and_r(add_r(v20, splat(1u32 as u32)), splat(v13 as u32)), v20);
				(v19, v20) = (v36, v42);
				continue 'l1;
			} else {
				return v20;
			}
		} else {
			return v20;
		}
	}
}

/// `cache_is_key`, called.
pub(super) unsafe fn i2522f2f6aa20215f(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u64) -> bool {
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v15: bool;
	let mut v17: u64;
	let mut v18: u32;
	let mut v31: bool;
	let mut v25: u32;
	let mut v33: u32;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v36: u64;
	let mut v40: u16;
	let mut v41: u32;
	let mut v45: u32;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v63: u32;
	'b3: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v15 = false;
		v17 = a0.wrapping_add(((a1 as u64)));
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		if ((v18 != a2)) {
			v31 = false;
			break 'b3;
		} else {
			v25 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((v25 != a3)) {
				v31 = false;
				break 'b3;
			} else {
				'b9: {
					if ((0u32 < a3)) {
						(v33, v34, v35) = (0u32, v10, v15);
						'l8: loop {
							'b12: {
								v36 = v17.wrapping_add(8u64);
								v40 = (((v36.wrapping_add(((2u32.wrapping_mul(v33) as u64))) as u64)) as *const u16).read_unaligned();
								v41 = (v40 as u32);
								v45 = (((a4.wrapping_add((((v33 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								if ((v41 != v45)) {
									v55 = orr_r(v34, v3);
									(v58, v59) = (v55, false);
									break 'b12;
								} else {
									(v58, v59) = (v34, v35);
									break 'b12;
								}
							}
							v60 = bic_r(v3, v58);
							v61 = any(&v60);
							if v61 {
								v63 = v33.wrapping_add(1u32);
								if v61 {
									if ((v63 < a3)) {
										(v33, v34, v35) = (v63, v58, v59);
										continue 'l8;
									} else {
										(v48, v49) = (v58, v59);
										break 'b9;
									}
								} else {
									(v48, v49) = (v58, v59);
									break 'b9;
								}
							} else {
								(v48, v49) = (v58, v59);
								break 'b9;
							}
						}
					} else {
						(v48, v49) = (v10, v15);
						break 'b9;
					}
				}
				v50 = bic_r(v3, v48);
				v51 = if any(&v50) { true } else { v49 };
				v31 = v51;
				break 'b3;
			}
		}
	}
	return v31;
}

/// `wv_port`, called.
pub(super) unsafe fn i253d3e44ca9b0cb1(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: u32, a5: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	'b5: {
		v1 = k;
		v15 = (l64(a0)[first(&v1) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = (l64(a1)[first(&v1) & 7] as u64);
		v21 = eq64(a1, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = orr_r(v18, v22);
		v24 = (l64(a2)[first(&v1) & 7] as u64);
		v26 = eq64(a2, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			'b6: {
				v31 = ife1850fa2a99512a(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a0, a1, a2, a3, a4, a5);
				v33 = lda_u32(add64(a2, splat64(324u64 as u64)), v1);
				v40 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v33, a3), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
				v42 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v40.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
				v43 = v42;
				v44 = and_r(v1, v43);
				v45 = any(&v44);
				if v45 {
					v51 = i73af444c292f0304(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v44, a0, a1, a2, a3, a4);
					v53 = bsl_r(v44, ceq_r(v51, splat(4294967295u32 as u32)), v42);
					v56 = v53;
					break 'b6;
				} else {
					v56 = v42;
					break 'b6;
				}
			}
			v57 = v56;
			v58 = bic_r(v1, v57);
			v60 = orr_r(v31, bsl_r(v58, splat(0u32 as u32), splat(2147483648u32 as u32)));
			v49 = v60;
			break 'b5;
		} else {
			v47 = ie85c5aab841888e6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v15, v19, v24, a3, a4, a5);
			v49 = v47;
			break 'b5;
		}
	}
	return v49;
}

/// `clif_f17_number`, called.
pub(super) unsafe fn i25455b9a99609644(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v1: R<2>;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u32;
	let mut v23: u32;
	let mut v38: u32;
	let mut v27: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v35: u32;
	let mut v36: u32;
	'b3: {
		v1 = k;
		v16 = (((a1.wrapping_add((((28u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v17 = i499a1d1447ef29ab(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v16, a3, 1u32);
		v18 = (v17 as u32);
		v23 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v18 < v23)) {
			v38 = v18;
			break 'b3;
		} else {
			v27 = v18.wrapping_sub(v23);
			v32 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v34 = v23.wrapping_add(v27.wrapping_mul(v32));
			v35 = ic4fce85fa540715a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, 0u32, a3);
			v36 = v34.wrapping_add(v35);
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `sk_remove_rows`, called.
pub(super) unsafe fn i256acb80c20c66c7(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32) {
	let mut v1: R<2>;
	let mut v14: u32;
	let mut v16: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v30: R<4>;
	let mut v34: R<4>;
	let mut v37: R<4>;
	let mut v39: bool;
	let mut v41: u32;
	v1 = k;
	if ((a6 < a7)) {
		v14 = a6;
		'l3: loop {
			'b6: {
				v16 = i7fcb8437cff69f39(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a3, a4.wrapping_add(40u32), v14, 1u32);
				v18 = lo::<2, 4>(v16);
				v19 = ia786b1f75653a7c3(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a1, splat(a2 as u32), v18);
				v20 = fla((cx.fp as u64).wrapping_add(14592), 80);
				v21 = (l64(a1)[first(&v1) & 7] as u64);
				v23 = eq64(a1, splat64(v21 as u64));
				v24 = bic_r(v1, v23);
				v25 = any(&v24);
				if v25 {
					i958e6aca58f3a9f1(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a1, v19);
					v30 = fla((cx.fp as u64).wrapping_add(26624), 80);
					cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v1, 80);
					break 'b6;
				} else {
					i100902b3b6838ee9(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, v21, v19);
					v34 = fla((cx.fp as u64).wrapping_add(26624), 80);
					cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(26624), &v1, 80);
					break 'b6;
				}
			}
			v37 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, v20, v18, splat(a5 as u32));
			i8a5e440ffac12e52(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a0, v37, 1u64);
			v39 = any(&v1);
			if v39 {
				v41 = v14.wrapping_add(1u32);
				if v39 {
					if ((v41 < a7)) {
						v14 = v41;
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

/// `wv_rhead`, called.
pub(super) unsafe fn i2577028a3f5ec68a(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: i32) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v12: u32;
	let mut v17: u64;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v47: u32;
	let mut v48: bool;
	let mut v51: R<2>;
	let mut v58: bool;
	let mut v54: u64;
	let mut v55: u32;
	let mut v56: bool;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	'b3: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v12 = 0u32;
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v18 = mul_r(splat(8u32 as u32), a1);
		v21 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(4u32 as u32))));
		v24 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v0, v21), 1);
		v26 = cne_r(v24, splat(4294967295u32 as u32));
		v27 = and_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			v32 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32))));
			v35 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v27, v32), 1);
			(v38, v39) = (v27, v35);
			break 'b3;
		} else {
			(v38, v39) = (v7, splat(v12 as u32));
			break 'b3;
		}
	}
	'b8: {
		v40 = bic_r(v0, v38);
		v41 = any(&v40);
		if v41 {
			'b9: {
				v43 = a0.wrapping_add(208u64);
				v44 = (cx.fp as u64).wrapping_add(10752);
				core::ptr::copy((v43 as u64) as *const u8, (v44 as u64) as *mut u8, 56);
				v46 = (cx.fp as u64).wrapping_add(10792);
				v47 = (((v46 as u64)) as *const u32).read_unaligned();
				v48 = (v47 <= 1u32);
				if v48 {
					v58 = v48;
					break 'b9;
				} else {
					v54 = (cx.fp as u64).wrapping_add(10796);
					v55 = (((v54 as u64)) as *const u32).read_unaligned();
					v56 = (v55 == 2u32);
					v58 = v56;
					break 'b9;
				}
			}
			if ((!v58)) {
				v63 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(3u32 as u32))));
				v66 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v40, v63), 1);
				v67 = bsl_r(v40, v66, v39);
				v51 = v67;
				break 'b8;
			} else {
				if v41 {
					v70 = i7e4d62c3db61ef72(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v40, v17, a1, a2, a3);
					v71 = bsl_r(v40, v70, v39);
					v51 = v71;
					break 'b8;
				} else {
					v51 = v39;
					break 'b8;
				}
			}
		} else {
			v51 = v39;
			break 'b8;
		}
	}
	return v51;
}

/// `wv_xfits`, called.
pub(super) unsafe fn i258dea500545317f(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v9: R<2>;
	let mut v18: bool;
	let mut v20: u64;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v47: u32;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v32: R<2>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v66: R<4>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v89: R<4>;
	let mut v90: R<4>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v101: u32;
	v2 = k;
	v9 = R([vdupq_n_u32(0); 2]);
	v18 = false;
	v20 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v22 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	(v24, v25, v26, v27) = (v2, 0u32, splat(if v18 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v28 = any(&v24);
			if v28 {
				v35 = add_r(a1, splat(8u32 as u32));
				v38 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v24, v35), 1);
				v40 = clt_r(splat(v25 as u32), v38);
				v41 = and_r(v24, v40);
				v42 = any(&v41);
				if v42 {
					'b9: {
						v47 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v25)));
						v48 = add_r(a1, splat(v47 as u32));
						v51 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v41, v48), 1);
						v53 = ceq_r(v51, splat(3u32 as u32));
						v54 = and_r(v41, v53);
						v55 = bic_r(v41, v53);
						v56 = any(&v54);
						if v56 {
							v59 = i4a11dd3736fa7ea7(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v54, a0, v22, a2, a3, a4, v25);
							v60 = add_r(v48, splat(4u32 as u32));
							v63 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v54, v60), 1);
							v66 = i89522954c9990fa8(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v54, a0, v22, a2, a3, a4, and_r(R(core::array::from_fn(|r| vshlq_u32(v63.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
							v68 = ne64(v59, v66);
							v69 = and_r(v54, v68);
							v70 = bsl_r(v69, splat(if false { u32::MAX } else { 0 }), v26);
							v71 = orr_r(v27, v69);
							(v74, v75) = (v70, v71);
							break 'b9;
						} else {
							(v74, v75) = (v26, v27);
							break 'b9;
						}
					}
					'b14: {
						v76 = any(&v55);
						if v76 {
							'b15: {
								v78 = i00b2648c02f8eec9(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v55, a0, a1, v25);
								v79 = v78;
								v80 = and_r(v55, v79);
								v81 = any(&v80);
								if v81 {
									v89 = i4a11dd3736fa7ea7(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v80, a0, v22, a2, a3, a4, v25);
									v90 = i74c19393e838c94a(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v80, a0, a1, v25);
									v92 = bsl_r(v80, ne64(v89, v90), v78);
									v95 = v92;
									break 'b15;
								} else {
									v95 = v78;
									break 'b15;
								}
							}
							v96 = v95;
							v97 = and_r(v55, v96);
							v98 = bsl_r(v97, splat(if false { u32::MAX } else { 0 }), v74);
							v99 = orr_r(v75, v97);
							(v84, v85) = (v99, v98);
							break 'b14;
						} else {
							(v84, v85) = (v75, v74);
							break 'b14;
						}
					}
					v86 = bic_r(v41, v84);
					v87 = any(&v86);
					if v87 {
						v101 = v25.wrapping_add(1u32);
						(v24, v25, v26, v27) = (v86, v101, v85, v84);
						continue 'l1;
					} else {
						(v30, v31) = (v84, v85);
						break 'b6;
					}
				} else {
					(v30, v31) = (v27, v26);
					break 'b6;
				}
			} else {
				(v30, v31) = (v27, v26);
				break 'b6;
			}
		}
		v32 = bic_r(v2, v30);
		return bsl_r(v32, splat(if true { u32::MAX } else { 0 }), v31);
	}
}

/// `wv_owner`, called.
pub(super) unsafe fn i2598ec7b571f82f5(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v11: R<4>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	'b3: {
		v0 = k;
		v11 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 2])));
		v12 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, a1), 1);
		v13 = ceq_r(v12, splat(6u32 as u32));
		v16 = orr_r(v13, ceq_r(v12, splat(8u32 as u32)));
		v17 = bic_r(v0, v16);
		v18 = any(&v17);
		if v18 {
			v20 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v17, a1), 1);
			v22 = ceq_r(v20, splat(4u32 as u32));
			v23 = bic_r(v17, v22);
			v25 = ceq_r(v20, splat(7u32 as u32));
			v26 = bic_r(v23, v25);
			v28 = ceq_r(v20, splat(8u32 as u32));
			v29 = bic_r(v26, v28);
			v33 = bsl_r(v17, bsl_r(v23, bsl_r(v26, bsl_r(v29, v20, splat(6u32 as u32)), splat(1u32 as u32)), splat(3u32 as u32)), splat(5u32 as u32));
			v36 = v33;
			break 'b3;
		} else {
			v36 = splat(5u32 as u32);
			break 'b3;
		}
	}
	return v36;
}

/// `consolidate_places_inner`, called.
pub(super) unsafe fn i259afe47b8414acc(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v84: R<2>;
	let mut v89: u32;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v113: R<2>;
	let mut v115: R<4>;
	let mut v116: R<4>;
	let mut v118: R<4>;
	let mut v122: R<4>;
	let mut v124: R<2>;
	let mut v125: R<4>;
	let mut v126: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: R<4>;
	let mut v131: R<4>;
	let mut v135: R<4>;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: R<4>;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: R<4>;
	let mut v144: R<4>;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v149: R<4>;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v164: R<4>;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v174: R<4>;
	let mut v176: R<4>;
	let mut v182: R<4>;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v193: R<4>;
	let mut v195: R<4>;
	let mut v197: R<2>;
	let mut v198: R<4>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v205: R<4>;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v214: R<4>;
	let mut v216: R<4>;
	let mut v221: R<4>;
	let mut v224: R<2>;
	let mut v225: R<4>;
	let mut v227: R<4>;
	let mut v230: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v238: R<4>;
	v6 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (cx.fp as u64).wrapping_add(7936);
	v57 = (cx.fp as u64).wrapping_add(13568);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v59 = (cx.fp as u64).wrapping_add(144896);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v6, a5, a3, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v66 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v6, a5, a3, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v84 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v89 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v90 = cge_r(v84, splat(v89 as u32));
			v91 = v90;
			v92 = bic_r(v6, v91);
			v93 = any(&v92);
			if v93 {
				'b8: {
					v96 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v97 = (v96 != 0u32);
					if v97 {
						v112 = splat(if v97 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v110 = bsl_r(v92, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
						v112 = v110;
						break 'b8;
					}
				}
				v113 = bsl_r(v92, v112, v90);
				v100 = v113;
				break 'b7;
			} else {
				v100 = v90;
				break 'b7;
			}
		}
		v101 = v100;
		v102 = and_r(v6, v101);
		v103 = bic_r(v6, v102);
		v104 = any(&v103);
		if v104 {
			'b13: {
				v115 = fla((cx.fp as u64).wrapping_add(19968), 216);
				v116 = fla((cx.fp as u64).wrapping_add(26880), 216);
				ia3971b5ce5c0acda(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, v56, v70, v73, true);
				v118 = fla((cx.fp as u64).wrapping_add(147968), 216);
				cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(147968), &v103, 216);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v103, 216);
				v122 = ld_u64(((cx.fp as u64).wrapping_add(26880).wrapping_add(184u64)) as *const u8, iota(0), 216);
				v124 = ld_u32(((cx.fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v125 = fla((cx.fp as u64).wrapping_add(33792), 64);
				v126 = v70.wrapping_add(4u64);
				v127 = (((v126 as u64)) as *const u32).read_unaligned();
				v128 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, v56, v127);
				v129 = fla((cx.fp as u64).wrapping_add(35840), 64);
				i48db5d7714964cb4(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, v128, v124);
				v131 = fla((cx.fp as u64).wrapping_add(131072), 64);
				cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(131072), &v103, 64);
				cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v103, 64);
				v135 = ld_u64(((cx.fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
				v136 = (((v126 as u64)) as *const u32).read_unaligned();
				v137 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, v56, v136);
				v138 = fla((cx.fp as u64).wrapping_add(38144), 104);
				v140 = (((v70.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v141 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, v56, v140);
				v142 = fla((cx.fp as u64).wrapping_add(128000), 64);
				cpyb((cx.fp as u64).wrapping_add(128000), (cx.fp as u64).wrapping_add(33792), &v103, 64);
				v144 = ld_u64(((cx.fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
				v146 = lda_u32(add64(v144, splat64(4u64 as u64)), v103);
				v147 = fla((cx.fp as u64).wrapping_add(41472), 104);
				i5d46a516a578dc24(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, splat64(v141 as u64), v115, v146);
				v149 = fla((cx.fp as u64).wrapping_add(154112), 104);
				cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(154112), &v103, 104);
				cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(41472), &v103, 104);
				v153 = ld_u32(((cx.fp as u64).wrapping_add(41472).wrapping_add(24u64)) as *const u8, iota(0), 104);
				v155 = ld_u32(((cx.fp as u64).wrapping_add(41472).wrapping_add(28u64)) as *const u8, iota(0), 104);
				v157 = lda_u32(add64(v135, splat64(36u64 as u64)), v103);
				v159 = cne_r(v157, splat(0u32 as u32));
				v160 = bic_r(v103, v159);
				v161 = bsl_r(v160, v153, v155);
				v162 = iea22d3136f54a87d(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, v122);
				cpyb((cx.fp as u64).wrapping_add(128000), (cx.fp as u64).wrapping_add(33792), &v103, 64);
				v164 = ld_u64(((cx.fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
				v166 = lda_u32(add64(v164, splat64(4u64 as u64)), v103);
				v169 = clt_r(v84, mul_r(v162, v166));
				v170 = and_r(v103, v169);
				v171 = any(&v170);
				if v171 {
					v174 = fla((cx.fp as u64).wrapping_add(45056), 480);
					i6144dca0f4d74296(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v170, v115, splat64(v137 as u64));
					v176 = fla((cx.fp as u64).wrapping_add(165376), 480);
					cpyb((cx.fp as u64).wrapping_add(45056), (cx.fp as u64).wrapping_add(165376), &v170, 480);
					i2317292b74b96d04(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v170, v115, splat64(v137 as u64), v174, v84);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				cpyb((cx.fp as u64).wrapping_add(128000), (cx.fp as u64).wrapping_add(33792), &v103, 64);
				v182 = ld_u64(((cx.fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
				v184 = lda_u32(add64(v182, splat64(0u64 as u64)), v103);
				v186 = clt_r(v84, v184);
				v187 = and_r(v103, v186);
				v188 = any(&v187);
				if v188 {
					i37c85bbcc2ebd1c6(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v187, v115, v125, splat64(v137 as u64), v84);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v193 = fla((cx.fp as u64).wrapping_add(60416), 216);
				i66d42459f518dd3a(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, v115);
				v195 = fla((cx.fp as u64).wrapping_add(143872), 216);
				cpyb((cx.fp as u64).wrapping_add(60416), (cx.fp as u64).wrapping_add(143872), &v103, 216);
				v197 = ld_u32(((cx.fp as u64).wrapping_add(60416)) as *const u8, iota(0), 216);
				v198 = fla((cx.fp as u64).wrapping_add(67328), 216);
				i66d42459f518dd3a(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, v115);
				cpyb((cx.fp as u64).wrapping_add(67328), (cx.fp as u64).wrapping_add(143872), &v103, 216);
				v202 = ld_u32(((cx.fp as u64).wrapping_add(67328).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v203 = add_r(v197, v202);
				cpyb((cx.fp as u64).wrapping_add(128000), (cx.fp as u64).wrapping_add(33792), &v103, 64);
				v205 = ld_u64(((cx.fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
				v207 = lda_u32(add64(v205, splat64(4u64 as u64)), v103);
				v210 = clt_r(v84, mul_r(v203, v207));
				v211 = and_r(v103, v210);
				v212 = any(&v211);
				if v212 {
					v214 = fla((cx.fp as u64).wrapping_add(74240), 480);
					i6144dca0f4d74296(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v211, v115, splat64(v137 as u64));
					v216 = fla((cx.fp as u64).wrapping_add(165376), 480);
					cpyb((cx.fp as u64).wrapping_add(74240), (cx.fp as u64).wrapping_add(165376), &v211, 480);
					i2874f3cea1ca68ca(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v211, splat64(v137 as u64), v138, v214, v161, v84);
					break 'b19;
				} else {
					break 'b19;
				}
			}
			v221 = fla((cx.fp as u64).wrapping_add(89600), 216);
			i66d42459f518dd3a(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, v115);
			cpyb((cx.fp as u64).wrapping_add(89600), (cx.fp as u64).wrapping_add(143872), &v103, 216);
			v224 = ld_u32(((cx.fp as u64).wrapping_add(89600)) as *const u8, iota(0), 216);
			v225 = fla((cx.fp as u64).wrapping_add(96512), 480);
			i6144dca0f4d74296(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, v115, splat64(v137 as u64));
			v227 = fla((cx.fp as u64).wrapping_add(165376), 480);
			cpyb((cx.fp as u64).wrapping_add(96512), (cx.fp as u64).wrapping_add(165376), &v103, 480);
			v230 = ld_u32(((cx.fp as u64).wrapping_add(96512).wrapping_add(228u64)) as *const u8, iota(0), 480);
			v234 = clt_r(v84, mul_r(v224, add_r(v230, splat(1u32 as u32))));
			v235 = and_r(v103, v234);
			v236 = any(&v235);
			if v236 {
				v238 = fla((cx.fp as u64).wrapping_add(111872), 480);
				i6144dca0f4d74296(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v235, v115, splat64(v137 as u64));
				cpyb((cx.fp as u64).wrapping_add(111872), (cx.fp as u64).wrapping_add(165376), &v235, 480);
				id17ded6b8dda642a(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v235, splat64(v137 as u64), v138, v238, v161, v84);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `merge_encruns_items_n`, called.
pub(super) unsafe fn i261d44f8edd8642c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v29: u32;
	let mut v30: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u32;
	let mut v39: u64;
	let mut v41: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u64;
	let mut v50: u32;
	let mut v56: u32;
	let mut v60: u32;
	let mut v61: u32;
	'b3: {
		v2 = k;
		v12 = (cx.fp as u64).wrapping_add(7424);
		v13 = (cx.fp as u64).wrapping_add(14336);
		iaa1062a0ffeed513(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, a1, a2, false);
		v15 = (cx.fp as u64).wrapping_add(52736);
		core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		core::ptr::copy((v13 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		v19 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v20 = (cx.fp as u64).wrapping_add(21248);
		v21 = a1.wrapping_add(4u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v22);
		v24 = (cx.fp as u64).wrapping_add(23296);
		i68215ad20cd77c31(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v23, v19);
		v26 = (cx.fp as u64).wrapping_add(35840);
		core::ptr::copy((v26 as u64) as *const u8, (v24 as u64) as *mut u8, 64);
		core::ptr::copy((v24 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		v29 = (((v21 as u64)) as *const u32).read_unaligned();
		v30 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v29);
		v32 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v33 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v32);
		v34 = (cx.fp as u64).wrapping_add(32768);
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v36 = (((v34 as u64)) as *const u64).read_unaligned();
		v38 = (((v36.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v39 = (cx.fp as u64).wrapping_add(28928);
		i7c4f28e1d926af4a(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v33, v12, v38);
		v41 = (cx.fp as u64).wrapping_add(58880);
		core::ptr::copy((v41 as u64) as *const u8, (v39 as u64) as *mut u8, 104);
		v44 = (((v39.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v46 = (((v39.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v48 = (((v34 as u64)) as *const u64).read_unaligned();
		v50 = (((v48.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v50 != 0u32)) {
			v56 = 0u32;
			break 'b3;
		} else {
			'b6: {
				if ((v46 > 1u32)) {
					v60 = v46;
					break 'b6;
				} else {
					v60 = 1u32;
					break 'b6;
				}
			}
			v61 = v44.wrapping_mul(v60);
			v56 = v61;
			break 'b3;
		}
	}
	return v56;
}

/// `wave_head_scan_inner`, called.
pub(super) unsafe fn i263246d74f82430d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v25: R<2>;
	let mut v83: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v93: u32;
	let mut v97: u32;
	let mut v101: u64;
	let mut v104: u64;
	let mut v110: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v115: R<2>;
	let mut v120: u32;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v127: u32;
	let mut v128: bool;
	let mut v131: R<2>;
	let mut v143: R<2>;
	let mut v139: u32;
	let mut v141: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v155: u32;
	let mut v156: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v167: u32;
	let mut v168: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v177: u64;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v185: u32;
	let mut v186: u64;
	let mut v187: u64;
	let mut v189: u64;
	let mut v194: R<2>;
	let mut v195: u32;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v199: R<2>;
	let mut v215: u32;
	let mut v216: bool;
	let mut v200: u32;
	let mut v201: u64;
	let mut v203: u32;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v219: bool;
	let mut v220: R<2>;
	let mut v223: R<2>;
	let mut v238: u64;
	let mut v239: bool;
	let mut v241: R<2>;
	let mut v244: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v231: u32;
	let mut v251: u32;
	let mut v252: u64;
	let mut v254: u32;
	let mut v255: bool;
	let mut v259: u32;
	let mut v260: bool;
	let mut v263: bool;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v270: R<2>;
	let mut v274: R<2>;
	let mut v275: u32;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v279: u32;
	let mut v281: u32;
	let mut v287: u32;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v298: R<2>;
	let mut v299: bool;
	let mut v303: R<2>;
	let mut v308: u32;
	let mut v309: u64;
	let mut v311: u32;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v336: R<2>;
	let mut v337: u32;
	let mut v338: R<2>;
	let mut v788: u32;
	let mut v789: R<4>;
	let mut v791: R<4>;
	let mut v321: u32;
	let mut v323: R<2>;
	let mut v317: R<2>;
	let mut v318: bool;
	let mut v339: bool;
	let mut v795: R<2>;
	let mut v796: u32;
	let mut v797: R<2>;
	let mut v326: u32;
	let mut v347: u32;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: bool;
	let mut v341: R<2>;
	let mut v798: bool;
	let mut v949: R<2>;
	let mut v950: u32;
	let mut v951: R<2>;
	let mut v354: u32;
	let mut v360: u32;
	let mut v361: bool;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: bool;
	let mut v809: R<2>;
	let mut v810: R<2>;
	let mut v811: bool;
	let mut v800: R<2>;
	let mut v952: bool;
	let mut v366: R<2>;
	let mut v369: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v814: u32;
	let mut v815: bool;
	let mut v802: R<2>;
	let mut v803: R<2>;
	let mut v804: R<2>;
	let mut v805: R<2>;
	let mut v806: bool;
	let mut v957: R<2>;
	let mut v958: R<2>;
	let mut v959: bool;
	let mut v954: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: bool;
	let mut v431: bool;
	let mut v818: u32;
	let mut v825: u32;
	let mut v828: R<2>;
	let mut v831: R<2>;
	let mut v852: u32;
	let mut v853: u64;
	let mut v854: u32;
	let mut v855: u32;
	let mut v859: R<4>;
	let mut v962: u32;
	let mut v963: bool;
	let mut v375: u32;
	let mut v381: u32;
	let mut v383: R<2>;
	let mut v386: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: bool;
	let mut v832: R<2>;
	let mut v833: R<2>;
	let mut v834: bool;
	let mut v863: R<2>;
	let mut v864: u32;
	let mut v865: R<2>;
	let mut v866: R<4>;
	let mut v971: R<2>;
	let mut v967: bool;
	let mut v969: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: bool;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v433: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v439: u32;
	let mut v441: u32;
	let mut v442: u32;
	let mut v456: R<2>;
	let mut v457: u32;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v836: u32;
	let mut v838: R<2>;
	let mut v841: R<2>;
	let mut v867: bool;
	let mut v939: u32;
	let mut v972: R<2>;
	let mut v973: R<2>;
	let mut v974: R<2>;
	let mut v975: R<2>;
	let mut v976: bool;
	let mut v1003: u32;
	let mut v1004: R<4>;
	let mut v1006: R<4>;
	let mut v396: u32;
	let mut v397: R<4>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: bool;
	let mut v405: R<2>;
	let mut v460: bool;
	let mut v842: R<2>;
	let mut v843: bool;
	let mut v870: R<2>;
	let mut v871: R<2>;
	let mut v872: bool;
	let mut v979: u32;
	let mut v985: u64;
	let mut v989: R<2>;
	let mut v992: R<2>;
	let mut v1010: R<2>;
	let mut v1011: u32;
	let mut v1012: R<2>;
	let mut v409: R<4>;
	let mut v410: u64;
	let mut v412: u64;
	let mut v415: R<2>;
	let mut v416: u32;
	let mut v417: R<2>;
	let mut v420: R<2>;
	let mut v406: R<2>;
	let mut v407: bool;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: bool;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v845: u32;
	let mut v875: u32;
	let mut v876: bool;
	let mut v993: R<2>;
	let mut v994: bool;
	let mut v1013: bool;
	let mut v1126: u64;
	let mut v1127: u64;
	let mut v422: R<2>;
	let mut v424: u32;
	let mut v472: u32;
	let mut v474: u32;
	let mut v479: u32;
	let mut v483: u32;
	let mut v486: R<2>;
	let mut v487: u32;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v464: bool;
	let mut v892: R<2>;
	let mut v880: u32;
	let mut v887: u32;
	let mut v890: R<2>;
	let mut v996: u32;
	let mut v1024: R<2>;
	let mut v1025: R<2>;
	let mut v1026: bool;
	let mut v1015: R<2>;
	let mut v490: bool;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v570: bool;
	let mut v893: R<2>;
	let mut v894: R<2>;
	let mut v895: bool;
	let mut v1029: u32;
	let mut v1030: bool;
	let mut v1017: R<2>;
	let mut v1018: R<2>;
	let mut v1019: R<2>;
	let mut v1020: R<2>;
	let mut v1021: bool;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: bool;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v574: R<2>;
	let mut v575: u64;
	let mut v578: R<2>;
	let mut v581: R<2>;
	let mut v897: u32;
	let mut v899: R<2>;
	let mut v902: R<2>;
	let mut v1033: bool;
	let mut v1035: R<2>;
	let mut v1038: R<2>;
	let mut v1053: u32;
	let mut v1054: u64;
	let mut v1055: u32;
	let mut v1056: u32;
	let mut v1060: R<4>;
	let mut v503: u32;
	let mut v494: R<2>;
	let mut v495: bool;
	let mut v582: R<2>;
	let mut v583: bool;
	let mut v903: R<2>;
	let mut v904: R<2>;
	let mut v905: R<2>;
	let mut v906: R<2>;
	let mut v907: bool;
	let mut v1039: R<2>;
	let mut v1040: R<2>;
	let mut v1042: R<2>;
	let mut v1043: R<2>;
	let mut v1044: bool;
	let mut v1064: R<2>;
	let mut v1065: u32;
	let mut v1066: R<2>;
	let mut v1067: R<4>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v508: bool;
	let mut v564: u32;
	let mut v586: u64;
	let mut v587: bool;
	let mut v917: R<2>;
	let mut v918: R<2>;
	let mut v919: bool;
	let mut v922: R<2>;
	let mut v923: R<4>;
	let mut v1046: u32;
	let mut v1068: bool;
	let mut v1118: u32;
	let mut v515: R<2>;
	let mut v516: bool;
	let mut v591: R<2>;
	let mut v927: u32;
	let mut v929: R<2>;
	let mut v930: u32;
	let mut v933: R<4>;
	let mut v924: R<2>;
	let mut v925: bool;
	let mut v1071: R<2>;
	let mut v1072: R<2>;
	let mut v1073: bool;
	let mut v561: u32;
	let mut v524: u32;
	let mut v525: u64;
	let mut v527: u32;
	let mut v594: u32;
	let mut v595: u64;
	let mut v598: R<2>;
	let mut v599: u32;
	let mut v936: u32;
	let mut v1076: u32;
	let mut v1077: bool;
	let mut v532: u32;
	let mut v535: u32;
	let mut v600: bool;
	let mut v1084: R<2>;
	let mut v1081: bool;
	let mut v1082: R<2>;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v611: bool;
	let mut v1085: R<2>;
	let mut v1086: R<2>;
	let mut v1087: R<2>;
	let mut v1088: R<2>;
	let mut v1089: bool;
	let mut v539: bool;
	let mut v619: R<2>;
	let mut v620: bool;
	let mut v626: R<2>;
	let mut v627: u32;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v1092: u32;
	let mut v1098: u64;
	let mut v1102: R<2>;
	let mut v1103: R<2>;
	let mut v1105: R<2>;
	let mut v1107: R<4>;
	let mut v1110: R<2>;
	let mut v1111: R<4>;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v553: bool;
	let mut v623: u32;
	let mut v630: bool;
	let mut v1112: R<2>;
	let mut v1113: bool;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v541: R<2>;
	let mut v543: R<2>;
	let mut v547: R<2>;
	let mut v634: R<2>;
	let mut v635: R<2>;
	let mut v636: bool;
	let mut v1115: u32;
	let mut v639: u32;
	let mut v641: u32;
	let mut v646: u32;
	let mut v650: u32;
	let mut v653: R<2>;
	let mut v654: u32;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v657: bool;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v667: bool;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v670: u32;
	let mut v661: R<2>;
	let mut v662: bool;
	let mut v680: R<2>;
	let mut v681: R<2>;
	let mut v675: bool;
	let mut v779: u32;
	let mut v682: R<2>;
	let mut v683: bool;
	let mut v776: u32;
	let mut v685: u32;
	let mut v686: u32;
	let mut v688: R<2>;
	let mut v693: u32;
	let mut v694: u64;
	let mut v696: u32;
	let mut v701: u32;
	let mut v704: u32;
	let mut v706: R<2>;
	let mut v707: R<2>;
	let mut v708: bool;
	let mut v737: R<2>;
	let mut v738: R<2>;
	let mut v739: bool;
	let mut v743: R<2>;
	let mut v744: R<2>;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v715: R<2>;
	let mut v717: R<4>;
	let mut v720: R<2>;
	let mut v724: R<2>;
	let mut v728: R<2>;
	let mut v730: R<4>;
	let mut v747: R<2>;
	let mut v748: u32;
	let mut v749: bool;
	let mut v759: R<2>;
	let mut v760: R<2>;
	let mut v761: bool;
	let mut v764: u32;
	let mut v765: R<2>;
	let mut v769: R<2>;
	let mut v770: bool;
	let mut v754: R<2>;
	let mut v756: R<2>;
	let mut v773: u32;
	v25 = k;
	v83 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3 as u64)) as *const u32).read_unaligned();
	v87 = (cx.fp as u64).wrapping_add(7936);
	v88 = (cx.fp as u64).wrapping_add(13568);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v25, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v90 = (cx.fp as u64).wrapping_add(49152);
	core::ptr::copy((v90 as u64) as *const u8, (v88 as u64) as *mut u8, 176);
	core::ptr::copy((v88 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	v93 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v25, a5, a3, a27);
	if ((v93 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v97 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v25, a5, a3, v93);
			v101 = a1.wrapping_add((((v93.wrapping_mul(v83) as u64)).wrapping_mul(4u64)));
			v104 = a2.wrapping_add(((v93.wrapping_mul(v85) as u64)));
			v110 = ((v93.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v111 = a4.wrapping_add(v110);
			v112 = a5.wrapping_add(v110);
			v115 = add_r(splat(a27.wrapping_sub(v97).wrapping_mul(8u32) as u32), a28);
			v120 = (((v111.wrapping_add((((0u32.wrapping_add(v86) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v121 = cge_r(v115, splat(v120 as u32));
			v122 = v121;
			v123 = bic_r(v25, v122);
			v124 = any(&v123);
			if v124 {
				'b8: {
					v127 = (((v112.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v128 = (v127 != 0u32);
					if v128 {
						v143 = splat(if v128 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v139 = (((v112.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v141 = bsl_r(v123, splat(if ((v139 != 0u32)) { u32::MAX } else { 0 }), splat(if v128 { u32::MAX } else { 0 }));
						v143 = v141;
						break 'b8;
					}
				}
				v144 = bsl_r(v123, v143, v121);
				v131 = v144;
				break 'b7;
			} else {
				v131 = v121;
				break 'b7;
			}
		}
		v132 = v131;
		v133 = and_r(v25, v132);
		v134 = bic_r(v25, v133);
		v135 = any(&v134);
		if v135 {
			v147 = cne_r(v115, splat(0u32 as u32));
			v148 = and_r(v134, v147);
			v149 = orr_r(v133, v148);
			v150 = bic_r(v134, v149);
			v151 = any(&v150);
			if v151 {
				v155 = (((v101.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v156 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v87, v155);
				v158 = (((v101.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v159 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v87, v158);
				v161 = (((v101.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v162 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v87, v161);
				v164 = (((v101.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v165 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v87, v164);
				v167 = (((v101.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v168 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v87, v167);
				v170 = (((v101.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v171 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v87, v170);
				v172 = (((v104 as u64)) as *const u32).read_unaligned();
				v174 = (((v104.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v176 = (((v168.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v177 = (cx.fp as u64).wrapping_add(22528);
				v178 = v101.wrapping_add(56u64);
				v179 = (((v178 as u64)) as *const u32).read_unaligned();
				v180 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v87, v179);
				v181 = v101.wrapping_add(60u64);
				v182 = (((v181 as u64)) as *const u32).read_unaligned();
				v183 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v87, v182);
				v185 = (((v101.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
				v186 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v87, v185);
				v187 = (cx.fp as u64).wrapping_add(24320);
				i61c823f52504b3f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v101, v180, v183, 5u32, v174, 2u32, v186);
				v189 = (cx.fp as u64).wrapping_add(35840);
				core::ptr::copy((v189 as u64) as *const u8, (v187 as u64) as *mut u8, 56);
				core::ptr::copy((v187 as u64) as *const u8, (v177 as u64) as *mut u8, 56);
				(v194, v195, v196) = (v150, 0u32, splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v197 = any(&v194);
						if v197 {
							v210 = splat(if ((v195 < v176)) { u32::MAX } else { 0 });
							v211 = and_r(v194, v210);
							v212 = any(&v211);
							if v212 {
								'b23: {
									v215 = i5188cd22a9fdf119(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v211, v156, v165, v168, v195, v172, v174);
									v216 = (v215 != 4294967295u32);
									if v216 {
										v219 = i478410cd4117bdd7(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v211, v156, v165, v168, v195, v172);
										v220 = bsl_r(v211, splat(if v219 { u32::MAX } else { 0 }), splat(if v216 { u32::MAX } else { 0 }));
										v223 = v220;
										break 'b23;
									} else {
										v223 = splat(if v216 { u32::MAX } else { 0 });
										break 'b23;
									}
								}
								v224 = v223;
								v225 = and_r(v211, v224);
								v227 = bsl_r(v225, add_r(v196, splat(1u32 as u32)), v196);
								v228 = bic_r(v211, v149);
								v229 = any(&v228);
								if v229 {
									v231 = v195.wrapping_add(1u32);
									(v194, v195, v196) = (v228, v231, v227);
									continue 'l13;
								} else {
									v199 = v227;
									break 'b18;
								}
							} else {
								v199 = v196;
								break 'b18;
							}
						} else {
							v199 = v196;
							break 'b18;
						}
					}
					'b24: {
						v200 = (((v178 as u64)) as *const u32).read_unaligned();
						v201 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v150, v87, v200);
						v203 = (((v201.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v204 = cgt_r(v199, splat(0u32 as u32));
						v205 = v204;
						v206 = and_r(v150, v205);
						v207 = any(&v206);
						if v207 {
							v238 = (l64(cat_w(add_r(splat(480u32 as u32), mul_r(splat(32u32 as u32), add_r(splat(v203 as u32), v199))), R([vdupq_n_u32(0); 2])))[first(&v206) & 7] as u64);
							v239 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v206, v112, 14u32, v238);
							v241 = bsl_r(v206, splat(if ((!v239)) { u32::MAX } else { 0 }), v204);
							v244 = v241;
							break 'b24;
						} else {
							v244 = v204;
							break 'b24;
						}
					}
					v245 = v244;
					v246 = and_r(v150, v245);
					v247 = orr_r(v149, v246);
					v248 = bic_r(v150, v247);
					v249 = any(&v248);
					if v249 {
						'b31: {
							v251 = (((v178 as u64)) as *const u32).read_unaligned();
							v252 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v248, v87, v251);
							v254 = (((v252.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
							v255 = (v254 != 0u32);
							if v255 {
								v259 = (((v252.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
								v260 = (v259 == 0u32);
								v263 = v260;
								break 'b31;
							} else {
								v263 = v255;
								break 'b31;
							}
						}
						'b36: {
							v264 = splat(if v263 { u32::MAX } else { 0 });
							v265 = and_r(v248, v264);
							v266 = any(&v265);
							if v266 {
								'b38: {
									if v266 {
										(v274, v275, v276, v277) = (v265, 0u32, splat(if false { u32::MAX } else { 0 }), splat(0u32 as u32));
										'l37: loop {
											'b49: {
												v279 = v174.wrapping_mul(8u32).wrapping_add(v275);
												v281 = (((base_on(&v274, (v165.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
												v287 = (((base_on(&v274, (v165.wrapping_add(((v281.wrapping_add(128u32.wrapping_mul(v279)).wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
												v290 = splat(if ((!((v287 != 0u32)))) { u32::MAX } else { 0 });
												v291 = and_r(v274, v290);
												v292 = bic_r(v274, v291);
												v293 = bic_r(v292, v247);
												v294 = any(&v293);
												if v294 {
													v303 = bsl_r(v293, splat(if true { u32::MAX } else { 0 }), v276);
													v308 = (((v101.wrapping_add((((5u32.wrapping_add(v275) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v309 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v293, v87, v308);
													v311 = (((v309.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
													if ((v311 == 810440018u32)) {
														v321 = (((v309.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
														v323 = bsl_r(v293, add_r(v277, splat(v321 as u32)), v277);
														(v315, v316) = (v303, v323);
														break 'b49;
													} else {
														(v315, v316) = (v303, v277);
														break 'b49;
													}
												} else {
													(v315, v316) = (v276, v277);
													break 'b49;
												}
											}
											v317 = bic_r(v274, v247);
											v318 = any(&v317);
											if v318 {
												v326 = v275.wrapping_add(1u32);
												if v318 {
													if ((v326 < 8u32)) {
														(v274, v275, v276, v277) = (v317, v326, v315, v316);
														continue 'l37;
													} else {
														(v296, v297) = (v316, v315);
														break 'b38;
													}
												} else {
													(v296, v297) = (v316, v315);
													break 'b38;
												}
											} else {
												(v296, v297) = (v316, v315);
												break 'b38;
											}
										}
									} else {
										(v296, v297) = (splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
										break 'b38;
									}
								}
								v298 = bic_r(v265, v247);
								v299 = any(&v298);
								if v299 {
									(v336, v337, v338) = (v298, 0u32, v296);
									'l50: loop {
										'b64: {
											v339 = any(&v336);
											if v339 {
												v347 = (((v165.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
												v349 = splat(if ((v337 < v347)) { u32::MAX } else { 0 });
												v350 = and_r(v336, v349);
												v351 = any(&v350);
												if v351 {
													'b79: {
														v354 = 8u32.wrapping_mul(v337);
														v360 = (((v165.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v354.wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
														v361 = (v360 != 4294967295u32);
														if v361 {
															v366 = bsl_r(v350, splat(if ((v360.checked_div(8u32).unwrap_or(0) == v174)) { u32::MAX } else { 0 }), splat(if v361 { u32::MAX } else { 0 }));
															v369 = v366;
															break 'b79;
														} else {
															v369 = splat(if v361 { u32::MAX } else { 0 });
															break 'b79;
														}
													}
													'b100: {
														v370 = v369;
														v371 = and_r(v350, v370);
														v372 = any(&v371);
														if v372 {
															v375 = (((v165.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
															v381 = (((v165.wrapping_add(((v375.wrapping_add(128u32.wrapping_mul(v360)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
															v383 = bsl_r(v371, splat(if ((v381 != 0u32)) { u32::MAX } else { 0 }), v369);
															v386 = v383;
															break 'b100;
														} else {
															v386 = v369;
															break 'b100;
														}
													}
													'b126: {
														v387 = v386;
														v388 = and_r(v350, v387);
														v389 = any(&v388);
														if v389 {
															'b139: {
																v396 = (((v165.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v354.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
																v397 = fla((cx.fp as u64).wrapping_add(32256), 176);
																cpy(at((cx.fp as u64).wrapping_add(32256), iota(0), 176), [(v87 as u64); 8], &v388, 176);
																v400 = splat(if ((v396 == 4294967295u32)) { u32::MAX } else { 0 });
																v401 = bic_r(v388, v400);
																v402 = any(&v401);
																if v402 {
																	v409 = fla((cx.fp as u64).wrapping_add(38144), 80);
																	v410 = (l64(v397)[first(&v401) & 7] as u64);
																	ibf258b9b68f78b71(Cx { fp: cx.fp.wrapping_add(41472), ..cx }, v401, v410, v396);
																	v412 = (cx.fp as u64).wrapping_add(50176);
																	cpy(at((cx.fp as u64).wrapping_add(38144), iota(0), 80), [(v412 as u64); 8], &v401, 80);
																	v415 = ld_u32(((cx.fp as u64).wrapping_add(38144).wrapping_add(48u64)) as *const u8, iota(0), 80);
																	v416 = (((cx.fp as u64).wrapping_add(38144).wrapping_add(48u64).wrapping_add(first(&v401) as u64 * 80)) as *const u32).read_unaligned();
																	v417 = bsl_r(v401, splat(v416 as u32), splat(0u32 as u32));
																	v420 = v417;
																	break 'b139;
																} else {
																	v420 = splat(0u32 as u32);
																	break 'b139;
																}
															}
															v422 = bsl_r(v388, add_r(v338, v420), v338);
															v405 = v422;
															break 'b126;
														} else {
															v405 = v338;
															break 'b126;
														}
													}
													v406 = bic_r(v350, v247);
													v407 = any(&v406);
													if v407 {
														v424 = v337.wrapping_add(1u32);
														(v336, v337, v338) = (v406, v424, v405);
														continue 'l50;
													} else {
														v341 = v405;
														break 'b64;
													}
												} else {
													v341 = v338;
													break 'b64;
												}
											} else {
												v341 = v338;
												break 'b64;
											}
										}
										v342 = v297;
										v343 = and_r(v298, v342);
										v344 = any(&v343);
										if v344 {
											(v429, v430) = (v343, splat(16u32 as u32));
											'l80: loop {
												'b103: {
													v431 = any(&v429);
													if v431 {
														v446 = clt_r(v430, mul_r(splat(2u32 as u32), v341));
														v447 = and_r(v429, v446);
														v448 = any(&v447);
														if v448 {
															v452 = bsl_r(v447, mul_r(v430, splat(2u32 as u32)), v430);
															v453 = bic_r(v447, v247);
															(v429, v430) = (v453, v452);
															continue 'l80;
														} else {
															break 'b103;
														}
													} else {
														break 'b103;
													}
												}
												v433 = bic_r(v343, v247);
												v435 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v430));
												v436 = add_r(v435, splat(4u32 as u32));
												v437 = add_r(v436, splat(160u32 as u32));
												v439 = (((base_on(&v433, (v156.wrapping_add(520u64) as u64)) as u64)) as *const u32).read_unaligned();
												v441 = (((base_on(&v433, (v156.wrapping_add(528u64) as u64)) as u64)) as *const u32).read_unaligned();
												v442 = v439.wrapping_add(v441);
												(v456, v457, v458, v459) = (v433, 0u32, splat(0u32 as u32), v437);
												'l114: loop {
													'b144: {
														v460 = any(&v456);
														if v460 {
															v467 = splat(if ((v457 < v442)) { u32::MAX } else { 0 });
															v468 = and_r(v456, v467);
															v469 = any(&v468);
															if v469 {
																v472 = i7af7547b0a3ef9cb(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v468, v156, v457);
																v474 = (((v156.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																v479 = (((v156.wrapping_add(((v474.wrapping_add(4u32.wrapping_mul(v472)) as u64))) as u64)) as *const u32).read_unaligned();
																v483 = (((v156.wrapping_add(((v479.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																(v486, v487, v488, v489) = (v468, 1u32, v458, v459);
																'l151: loop {
																	'b170: {
																		v490 = any(&v486);
																		if v490 {
																			v498 = splat(if ((v487 < v483)) { u32::MAX } else { 0 });
																			v499 = and_r(v486, v498);
																			v500 = any(&v499);
																			if v500 {
																				'b190: {
																					v503 = if8ccae57ef3a679a(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v499, v156, v165, v174, v457, v487);
																					if ((v503 == 0u32)) {
																						(v513, v514) = (v488, v489);
																						break 'b190;
																					} else {
																						v508 = i439de435abb822a0(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v499, v156, v165, v174, v457, v487, v503);
																						if ((!v508)) {
																							(v513, v514) = (v488, v489);
																							break 'b190;
																						} else {
																							if v500 {
																								'b219: {
																									v524 = (((v101.wrapping_add((((5u32.wrapping_add(((v503.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																									v525 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v499, v87, v524);
																									v527 = (((v525.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																									if ((v527 == 810440018u32)) {
																										v532 = (((v525.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																										v535 = v532;
																										break 'b219;
																									} else {
																										v535 = 0u32;
																										break 'b219;
																									}
																								}
																								(v537, v538) = (v499, splat(16u32 as u32));
																								'l223: loop {
																									'b237: {
																										v539 = any(&v537);
																										if v539 {
																											v551 = clt_r(v538, splat(2u32.wrapping_mul(v535) as u32));
																											v552 = and_r(v537, v551);
																											v553 = any(&v552);
																											if v553 {
																												v557 = bsl_r(v552, mul_r(v538, splat(2u32 as u32)), v538);
																												v558 = bic_r(v552, v247);
																												(v537, v538) = (v558, v557);
																												continue 'l223;
																											} else {
																												break 'b237;
																											}
																										} else {
																											break 'b237;
																										}
																									}
																									v541 = bic_r(v499, v247);
																									v543 = bsl_r(v541, add_r(v488, splat(1u32 as u32)), v488);
																									v547 = bsl_r(v541, add_r(v489, mul_r(splat(4u32 as u32), add_r(v538, splat(v535 as u32)))), v489);
																									(v513, v514) = (v543, v547);
																									break 'b190;
																								}
																							} else {
																								(v513, v514) = (v488, v489);
																								break 'b190;
																							}
																						}
																					}
																				}
																				v515 = bic_r(v499, v247);
																				v516 = any(&v515);
																				if v516 {
																					v561 = v487.wrapping_add(1u32);
																					(v486, v487, v488, v489) = (v515, v561, v513, v514);
																					continue 'l151;
																				} else {
																					(v492, v493) = (v513, v514);
																					break 'b170;
																				}
																			} else {
																				(v492, v493) = (v488, v489);
																				break 'b170;
																			}
																		} else {
																			(v492, v493) = (v488, v489);
																			break 'b170;
																		}
																	}
																	v494 = bic_r(v468, v247);
																	v495 = any(&v494);
																	if v495 {
																		v564 = v457.wrapping_add(1u32);
																		(v456, v457, v458, v459) = (v494, v564, v492, v493);
																		continue 'l114;
																	} else {
																		(v462, v463) = (v492, v493);
																		break 'b144;
																	}
																}
															} else {
																(v462, v463) = (v458, v459);
																break 'b144;
															}
														} else {
															(v462, v463) = (v458, v459);
															break 'b144;
														}
													}
													v464 = any(&v433);
													if v464 {
														'b171: {
															v568 = cgt_r(v462, splat(8u32 as u32));
															v569 = and_r(v433, v568);
															v570 = any(&v569);
															if v570 {
																{ let a = [(v252.wrapping_add(324u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(5u32 as u32)); let b = bits(&v569); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
																v575 = v112.wrapping_add(360u64);
																(((v575 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 5u32)));
																v578 = orr_r(v247, v569);
																v581 = v578;
																break 'b171;
															} else {
																v581 = v247;
																break 'b171;
															}
														}
														v582 = bic_r(v433, v581);
														v583 = any(&v582);
														if v583 {
															v586 = (l64(cat_w(v463, R([vdupq_n_u32(0); 2])))[first(&v582) & 7] as u64);
															v587 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v582, v112, 15u32, v586);
															if ((!v587)) {
																v591 = orr_r(v581, v582);
																v270 = v591;
																break 'b36;
															} else {
																if v583 {
																	v594 = (((v181 as u64)) as *const u32).read_unaligned();
																	v595 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v582, v87, v594);
																	(v598, v599) = (v582, 0u32);
																	'l216: loop {
																		'b226: {
																			v600 = any(&v598);
																			if v600 {
																				v609 = clt_r(splat(v599 as u32), v430);
																				v610 = and_r(v598, v609);
																				v611 = any(&v610);
																				if v611 {
																					(((v595.wrapping_add(((328u32.wrapping_add(4u32.wrapping_mul(v599)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
																					v619 = bic_r(v610, v581);
																					v620 = any(&v619);
																					if v620 {
																						v623 = v599.wrapping_add(1u32);
																						(v598, v599) = (v619, v623);
																						continue 'l216;
																					} else {
																						break 'b226;
																					}
																				} else {
																					break 'b226;
																				}
																			} else {
																				break 'b226;
																			}
																		}
																		(((v595.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v430)[last(&v582)] as u32));
																		{ let i = words2(v435); stj_u32(v582, v462, |j| ((0u64.wrapping_add((v595 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		(v626, v627, v628, v629) = (v582, 0u32, splat(0u32 as u32), v437);
																		'l233: loop {
																			'b244: {
																				v630 = any(&v626);
																				if v630 {
																					v634 = splat(if ((v627 < v442)) { u32::MAX } else { 0 });
																					v635 = and_r(v626, v634);
																					v636 = any(&v635);
																					if v636 {
																						v639 = i7af7547b0a3ef9cb(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v635, v156, v627);
																						v641 = (((v156.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																						v646 = (((v156.wrapping_add(((v641.wrapping_add(4u32.wrapping_mul(v639)) as u64))) as u64)) as *const u32).read_unaligned();
																						v650 = (((v156.wrapping_add(((v646.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																						(v653, v654, v655, v656) = (v635, 1u32, v628, v629);
																						'l245: loop {
																							'b252: {
																								v657 = any(&v653);
																								if v657 {
																									v665 = splat(if ((v654 < v650)) { u32::MAX } else { 0 });
																									v666 = and_r(v653, v665);
																									v667 = any(&v666);
																									if v667 {
																										'b257: {
																											v670 = if8ccae57ef3a679a(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v666, v156, v165, v174, v627, v654);
																											if ((v670 == 0u32)) {
																												(v680, v681) = (v655, v656);
																												break 'b257;
																											} else {
																												v675 = i439de435abb822a0(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v666, v156, v165, v174, v627, v654, v670);
																												if ((!v675)) {
																													(v680, v681) = (v655, v656);
																													break 'b257;
																												} else {
																													if v667 {
																														'b266: {
																															v685 = v670.wrapping_sub(1u32);
																															v686 = (v685 & 255u32);
																															v688 = add_r(v436, mul_r(splat(20u32 as u32), v655));
																															v693 = (((v101.wrapping_add((((5u32.wrapping_add(v686) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																															v694 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v666, v87, v693);
																															v696 = (((v694.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																															if ((v696 == 810440018u32)) {
																																v701 = (((v694.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																																v704 = v701;
																																break 'b266;
																															} else {
																																v704 = 0u32;
																																break 'b266;
																															}
																														}
																														(v706, v707) = (v666, splat(16u32 as u32));
																														'l267: loop {
																															'b272: {
																																v708 = any(&v706);
																																if v708 {
																																	v737 = clt_r(v707, splat(2u32.wrapping_mul(v704) as u32));
																																	v738 = and_r(v706, v737);
																																	v739 = any(&v738);
																																	if v739 {
																																		v743 = bsl_r(v738, mul_r(v707, splat(2u32 as u32)), v707);
																																		v744 = bic_r(v738, v581);
																																		(v706, v707) = (v744, v743);
																																		continue 'l267;
																																	} else {
																																		break 'b272;
																																	}
																																} else {
																																	break 'b272;
																																}
																															}
																															v710 = bic_r(v666, v581);
																															v711 = add_r(v688, splat(0u32 as u32));
																															{ let i = words2(v711); stj_u32(v710, splat(v686 as u32), |j| ((0u64.wrapping_add((v595 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v715 = add_r(v688, splat(4u32 as u32));
																															v717 = add64(splat64(v595 as u64), cat_w(v715, R([vdupq_n_u32(0); 2])));
																															{ let i = words2(v715); stj_u32(v710, splat(v685.wrapping_shr(8u32 as u32) as u32), |j| ((0u64.wrapping_add((v595 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v720 = add_r(v688, splat(8u32 as u32));
																															{ let i = words2(v720); stj_u32(v710, v707, |j| ((0u64.wrapping_add((v595 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v724 = add_r(v688, splat(12u32 as u32));
																															{ let i = words2(v724); stj_u32(v710, v656, |j| ((0u64.wrapping_add((v595 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															v728 = add_r(v688, splat(16u32 as u32));
																															v730 = add64(splat64(v595 as u64), cat_w(v728, R([vdupq_n_u32(0); 2])));
																															{ let i = words2(v728); stj_u32(v710, add_r(v656, mul_r(splat(4u32 as u32), v707)), |j| ((0u64.wrapping_add((v595 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																															(v747, v748) = (v710, 0u32);
																															'l273: loop {
																																'b278: {
																																	v749 = any(&v747);
																																	if v749 {
																																		v759 = clt_r(splat(v748 as u32), v707);
																																		v760 = and_r(v747, v759);
																																		v761 = any(&v760);
																																		if v761 {
																																			v764 = 4u32.wrapping_mul(v748);
																																			v765 = add_r(v656, splat(v764 as u32));
																																			{ let i = words2(v765); stj_u32(v760, splat(0u32 as u32), |j| ((0u64.wrapping_add((v595 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																			v769 = bic_r(v760, v581);
																																			v770 = any(&v769);
																																			if v770 {
																																				v773 = v748.wrapping_add(1u32);
																																				(v747, v748) = (v769, v773);
																																				continue 'l273;
																																			} else {
																																				break 'b278;
																																			}
																																		} else {
																																			break 'b278;
																																		}
																																	} else {
																																		break 'b278;
																																	}
																																}
																																v754 = bsl_r(v710, add_r(v656, mul_r(splat(4u32 as u32), add_r(v707, splat(v704 as u32)))), v656);
																																v756 = bsl_r(v710, add_r(v655, splat(1u32 as u32)), v655);
																																(v680, v681) = (v756, v754);
																																break 'b257;
																															}
																														}
																													} else {
																														(v680, v681) = (v655, v656);
																														break 'b257;
																													}
																												}
																											}
																										}
																										v682 = bic_r(v666, v581);
																										v683 = any(&v682);
																										if v683 {
																											v776 = v654.wrapping_add(1u32);
																											(v653, v654, v655, v656) = (v682, v776, v680, v681);
																											continue 'l245;
																										} else {
																											(v659, v660) = (v680, v681);
																											break 'b252;
																										}
																									} else {
																										(v659, v660) = (v655, v656);
																										break 'b252;
																									}
																								} else {
																									(v659, v660) = (v655, v656);
																									break 'b252;
																								}
																							}
																							v661 = bic_r(v635, v581);
																							v662 = any(&v661);
																							if v662 {
																								v779 = v627.wrapping_add(1u32);
																								(v626, v627, v628, v629) = (v661, v779, v659, v660);
																								continue 'l233;
																							} else {
																								break 'b244;
																							}
																						}
																					} else {
																						break 'b244;
																					}
																				} else {
																					break 'b244;
																				}
																			}
																			if v583 {
																				(((v252.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned((words2(v430)[last(&v582)] as u32));
																				v270 = v581;
																				break 'b36;
																			} else {
																				v270 = v581;
																				break 'b36;
																			}
																		}
																	}
																} else {
																	v270 = v581;
																	break 'b36;
																}
															}
														} else {
															v270 = v581;
															break 'b36;
														}
													} else {
														v270 = v247;
														break 'b36;
													}
												}
											}
										} else {
											v270 = v247;
											break 'b36;
										}
									}
								} else {
									v270 = v247;
									break 'b36;
								}
							} else {
								v270 = v247;
								break 'b36;
							}
						}
						v271 = bic_r(v248, v270);
						v272 = any(&v271);
						if v272 {
							'b52: {
								if v272 {
									(v788, v789) = (0u32, splat64(0u64 as u64));
									'l51: loop {
										(v795, v796, v797) = (v271, 0u32, splat(0u32 as u32));
										'l57: loop {
											'b76: {
												v798 = any(&v795);
												if v798 {
													v809 = splat(if ((v796 < v176)) { u32::MAX } else { 0 });
													v810 = and_r(v795, v809);
													v811 = any(&v810);
													if v811 {
														'b92: {
															v814 = i116beb37a261cd35(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v810, v87, v156, v159, v162, v165, v177, v168, v171, v796, v172, v174);
															v815 = (v814 != 4294967295u32);
															if v815 {
																v818 = i4169d8f9ef8486f9(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v810, v156, v165, v168, v796, v172);
																v825 = (((v165.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v818).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
																v828 = bsl_r(v810, splat(if ((v825.checked_rem(8u32).unwrap_or(0) == v788)) { u32::MAX } else { 0 }), splat(if v815 { u32::MAX } else { 0 }));
																v831 = v828;
																break 'b92;
															} else {
																v831 = splat(if v815 { u32::MAX } else { 0 });
																break 'b92;
															}
														}
														'b115: {
															v832 = v831;
															v833 = and_r(v810, v832);
															v834 = any(&v833);
															if v834 {
																v836 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v833, v171, v814);
																v838 = bsl_r(v833, add_r(v797, splat(v836 as u32)), v797);
																v841 = v838;
																break 'b115;
															} else {
																v841 = v797;
																break 'b115;
															}
														}
														v842 = bic_r(v810, v270);
														v843 = any(&v842);
														if v843 {
															v845 = v796.wrapping_add(1u32);
															(v795, v796, v797) = (v842, v845, v841);
															continue 'l57;
														} else {
															v800 = v841;
															break 'b76;
														}
													} else {
														v800 = v797;
														break 'b76;
													}
												} else {
													v800 = v797;
													break 'b76;
												}
											}
											'b95: {
												v802 = ceq_r(v800, splat(0u32 as u32));
												v803 = and_r(v271, v802);
												v804 = bic_r(v271, v803);
												v805 = bic_r(v804, v270);
												v806 = any(&v805);
												if v806 {
													'b106: {
														v852 = (((v101.wrapping_add((((5u32.wrapping_add(v788) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														v853 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v805, v87, v852);
														v854 = (words2(v800)[first(&v805) & 7] as u32);
														v855 = i58460acb6f53e4a7(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v805, v853, v854);
														if ((v855 == 4294967295u32)) {
															(v863, v864, v865, v866) = (v805, 0u32, splat(268435455u32 as u32), v789);
															break 'b106;
														} else {
															(v863, v864, v865, v866) = (v805, 0u32, splat(v855 as u32), v789);
															break 'b106;
														}
													}
													'l106: loop {
														v867 = any(&v863);
														if v867 {
															v870 = splat(if ((v864 < v176)) { u32::MAX } else { 0 });
															v871 = and_r(v863, v870);
															v872 = any(&v871);
															if v872 {
																'b154: {
																	v875 = i116beb37a261cd35(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v871, v87, v156, v159, v162, v165, v177, v168, v171, v864, v172, v174);
																	v876 = (v875 == 4294967295u32);
																	if v876 {
																		v892 = splat(if v876 { u32::MAX } else { 0 });
																		break 'b154;
																	} else {
																		v880 = i4169d8f9ef8486f9(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v871, v156, v165, v168, v864, v172);
																		v887 = (((v165.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v880).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
																		v890 = bsl_r(v871, splat(if ((v887.checked_rem(8u32).unwrap_or(0) != v788)) { u32::MAX } else { 0 }), splat(if v876 { u32::MAX } else { 0 }));
																		v892 = v890;
																		break 'b154;
																	}
																}
																'b172: {
																	v893 = v892;
																	v894 = bic_r(v871, v893);
																	v895 = any(&v894);
																	if v895 {
																		v897 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v894, v171, v875);
																		v899 = bsl_r(v894, splat(if ((v897 == 0u32)) { u32::MAX } else { 0 }), v892);
																		v902 = v899;
																		break 'b172;
																	} else {
																		v902 = v892;
																		break 'b172;
																	}
																}
																'b197: {
																	v903 = v902;
																	v904 = and_r(v871, v903);
																	v905 = bic_r(v871, v904);
																	v906 = bic_r(v905, v270);
																	v907 = any(&v906);
																	if v907 {
																		(((v171.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(v875).wrapping_add(3u32))) as u64))) as u64)) as *mut u32).write_unaligned((words2(v865)[last(&v906)] as u32));
																		v917 = cne_r(v865, splat(268435455u32 as u32));
																		v918 = and_r(v906, v917);
																		v919 = any(&v918);
																		if v919 {
																			v927 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v918, v171, v875);
																			v929 = bsl_r(v918, add_r(v865, splat(v927 as u32)), v865);
																			v930 = i49d0be3367254e01(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v918, v171, v875);
																			v933 = bsl_w(v918, add64(v866, splat64(((v930 as u64)) as u64)), v866);
																			(v922, v923) = (v929, v933);
																			break 'b197;
																		} else {
																			(v922, v923) = (v865, v866);
																			break 'b197;
																		}
																	} else {
																		(v922, v923) = (v865, v866);
																		break 'b197;
																	}
																}
																v924 = bic_r(v871, v270);
																v925 = any(&v924);
																if v925 {
																	v936 = v864.wrapping_add(1u32);
																	(v863, v864, v865, v866) = (v924, v936, v922, v923);
																	continue 'l106;
																} else {
																	v859 = v923;
																	break 'b95;
																}
															} else {
																v859 = v866;
																break 'b95;
															}
														} else {
															v859 = v866;
															break 'b95;
														}
													}
												} else {
													v859 = v789;
													break 'b95;
												}
											}
											if v272 {
												v939 = v788.wrapping_add(1u32);
												if v272 {
													if ((v939 < 8u32)) {
														(v788, v789) = (v939, v859);
														continue 'l51;
													} else {
														v791 = v859;
														break 'b52;
													}
												} else {
													v791 = v859;
													break 'b52;
												}
											} else {
												v791 = v859;
												break 'b52;
											}
										}
									}
								} else {
									v791 = splat64(0u64 as u64);
									break 'b52;
								}
							}
							if v272 {
								(v949, v950, v951) = (v271, 0u32, splat(v203 as u32));
								'l67: loop {
									'b87: {
										v952 = any(&v949);
										if v952 {
											v957 = splat(if ((v950 < v176)) { u32::MAX } else { 0 });
											v958 = and_r(v949, v957);
											v959 = any(&v958);
											if v959 {
												'b109: {
													v962 = i5188cd22a9fdf119(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v958, v156, v165, v168, v950, v172, v174);
													v963 = (v962 == 4294967295u32);
													if v963 {
														v971 = splat(if v963 { u32::MAX } else { 0 });
														break 'b109;
													} else {
														v967 = i478410cd4117bdd7(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v958, v156, v165, v168, v950, v172);
														v969 = bsl_r(v958, splat(if ((!v967)) { u32::MAX } else { 0 }), splat(if v963 { u32::MAX } else { 0 }));
														v971 = v969;
														break 'b109;
													}
												}
												'b135: {
													v972 = v971;
													v973 = and_r(v958, v972);
													v974 = bic_r(v958, v973);
													v975 = bic_r(v974, v270);
													v976 = any(&v975);
													if v976 {
														v979 = (((v168.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
														v985 = v168.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v979.wrapping_mul(v950).wrapping_add(3u32))) as u64)));
														(((v985 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(1610612736u32 as u32), v951))[last(&v975)] as u32));
														v989 = bsl_r(v975, add_r(v951, splat(1u32 as u32)), v951);
														v992 = v989;
														break 'b135;
													} else {
														v992 = v951;
														break 'b135;
													}
												}
												v993 = bic_r(v958, v270);
												v994 = any(&v993);
												if v994 {
													v996 = v950.wrapping_add(1u32);
													(v949, v950, v951) = (v993, v996, v992);
													continue 'l67;
												} else {
													v954 = v992;
													break 'b87;
												}
											} else {
												v954 = v951;
												break 'b87;
											}
										} else {
											v954 = v951;
											break 'b87;
										}
									}
									if v272 {
										'b123: {
											(((v252.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v954)[last(&v271)] as u32));
											if v272 {
												(v1003, v1004) = (0u32, v791);
												'l122: loop {
													(v1010, v1011, v1012) = (v271, 0u32, splat(0u32 as u32));
													'l136: loop {
														'b157: {
															v1013 = any(&v1010);
															if v1013 {
																v1024 = splat(if ((v1011 < v176)) { u32::MAX } else { 0 });
																v1025 = and_r(v1010, v1024);
																v1026 = any(&v1025);
																if v1026 {
																	'b173: {
																		v1029 = i5188cd22a9fdf119(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v1025, v156, v165, v168, v1011, v172, v174);
																		v1030 = (v1029 == v1003);
																		if v1030 {
																			v1033 = i478410cd4117bdd7(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v1025, v156, v165, v168, v1011, v172);
																			v1035 = bsl_r(v1025, splat(if ((!v1033)) { u32::MAX } else { 0 }), splat(if v1030 { u32::MAX } else { 0 }));
																			v1038 = v1035;
																			break 'b173;
																		} else {
																			v1038 = splat(if v1030 { u32::MAX } else { 0 });
																			break 'b173;
																		}
																	}
																	v1039 = v1038;
																	v1040 = and_r(v1025, v1039);
																	v1042 = bsl_r(v1040, add_r(v1012, splat(1u32 as u32)), v1012);
																	v1043 = bic_r(v1025, v270);
																	v1044 = any(&v1043);
																	if v1044 {
																		v1046 = v1011.wrapping_add(1u32);
																		(v1010, v1011, v1012) = (v1043, v1046, v1042);
																		continue 'l136;
																	} else {
																		v1015 = v1042;
																		break 'b157;
																	}
																} else {
																	v1015 = v1012;
																	break 'b157;
																}
															} else {
																v1015 = v1012;
																break 'b157;
															}
														}
														'b176: {
															v1017 = ceq_r(v1015, splat(0u32 as u32));
															v1018 = and_r(v271, v1017);
															v1019 = bic_r(v271, v1018);
															v1020 = bic_r(v1019, v270);
															v1021 = any(&v1020);
															if v1021 {
																'b187: {
																	v1053 = (((v101.wrapping_add((((5u32.wrapping_add(v1003) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																	v1054 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v1020, v87, v1053);
																	v1055 = (words2(v1015)[first(&v1020) & 7] as u32);
																	v1056 = i58460acb6f53e4a7(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v1020, v1054, v1055);
																	if ((v1056 == 4294967295u32)) {
																		(v1064, v1065, v1066, v1067) = (v1020, 0u32, splat(268435455u32 as u32), v1004);
																		break 'b187;
																	} else {
																		(v1064, v1065, v1066, v1067) = (v1020, 0u32, splat(v1056 as u32), v1004);
																		break 'b187;
																	}
																}
																'l187: loop {
																	v1068 = any(&v1064);
																	if v1068 {
																		v1071 = splat(if ((v1065 < v176)) { u32::MAX } else { 0 });
																		v1072 = and_r(v1064, v1071);
																		v1073 = any(&v1072);
																		if v1073 {
																			'b222: {
																				v1076 = i5188cd22a9fdf119(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v1072, v156, v165, v168, v1065, v172, v174);
																				v1077 = (v1076 != v1003);
																				if v1077 {
																					v1084 = splat(if v1077 { u32::MAX } else { 0 });
																					break 'b222;
																				} else {
																					v1081 = i478410cd4117bdd7(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v1072, v156, v165, v168, v1065, v172);
																					v1082 = bsl_r(v1072, splat(if v1081 { u32::MAX } else { 0 }), splat(if v1077 { u32::MAX } else { 0 }));
																					v1084 = v1082;
																					break 'b222;
																				}
																			}
																			'b234: {
																				v1085 = v1084;
																				v1086 = and_r(v1072, v1085);
																				v1087 = bic_r(v1072, v1086);
																				v1088 = bic_r(v1087, v270);
																				v1089 = any(&v1088);
																				if v1089 {
																					v1092 = (((v168.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																					v1098 = v168.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v1092.wrapping_mul(v1065).wrapping_add(3u32))) as u64)));
																					(((v1098 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(1610612736u32 as u32), v1066))[last(&v1088)] as u32));
																					v1102 = cne_r(v1066, splat(268435455u32 as u32));
																					v1103 = and_r(v1088, v1102);
																					v1105 = bsl_r(v1103, add_r(v1066, splat(1u32 as u32)), v1066);
																					v1107 = bsl_w(v1103, add64(v1067, splat64(1u64 as u64)), v1067);
																					(v1110, v1111) = (v1105, v1107);
																					break 'b234;
																				} else {
																					(v1110, v1111) = (v1066, v1067);
																					break 'b234;
																				}
																			}
																			v1112 = bic_r(v1072, v270);
																			v1113 = any(&v1112);
																			if v1113 {
																				v1115 = v1065.wrapping_add(1u32);
																				(v1064, v1065, v1066, v1067) = (v1112, v1115, v1110, v1111);
																				continue 'l187;
																			} else {
																				v1060 = v1111;
																				break 'b176;
																			}
																		} else {
																			v1060 = v1067;
																			break 'b176;
																		}
																	} else {
																		v1060 = v1067;
																		break 'b176;
																	}
																}
															} else {
																v1060 = v1004;
																break 'b176;
															}
														}
														if v272 {
															v1118 = v1003.wrapping_add(1u32);
															if v272 {
																if ((v1118 < 8u32)) {
																	(v1003, v1004) = (v1118, v1060);
																	continue 'l122;
																} else {
																	v1006 = v1060;
																	break 'b123;
																}
															} else {
																v1006 = v1060;
																break 'b123;
															}
														} else {
															v1006 = v1060;
															break 'b123;
														}
													}
												}
											} else {
												v1006 = v791;
												break 'b123;
											}
										}
										if v272 {
											v1126 = v252.wrapping_add(344u64);
											v1127 = (((v1126 as u64)) as *const u64).read_unaligned();
											(((v1126 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v1127 as u64), v1006))[last(&v271)] as u64));
											return ;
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
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `ch_step_arg`, called.
pub(super) unsafe fn i26ca5d6fdb41ed31(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v15: u32;
	let mut v16: R<2>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v40: u32;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: i64;
	let mut v52: R<2>;
	'b3: {
		v1 = k;
		v15 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v16 = i43031069ae5f5d92(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v1, a0, v15, a4);
		v17 = fla((cx.fp as u64).wrapping_add(23808), 80);
		i100902b3b6838ee9(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v1, a0, v16);
		v19 = fla((cx.fp as u64).wrapping_add(35840), 80);
		cpyb((cx.fp as u64).wrapping_add(23808), (cx.fp as u64).wrapping_add(35840), &v1, 80);
		v21 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v1, v17, a4, splat(2u32 as u32));
		v22 = i43031069ae5f5d92(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v1, a0, v15, a4);
		i100902b3b6838ee9(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v1, a0, v22);
		cpyb((cx.fp as u64).wrapping_add(23808), (cx.fp as u64).wrapping_add(35840), &v1, 80);
		v25 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v1, v17, a4, splat(3u32 as u32));
		v26 = add_r(a5, splat(1u32 as u32));
		v27 = id5678075fcc5eaaf(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a0, a2, a3, v21, v25);
		v28 = ceq_r(v26, v27);
		v29 = v28;
		v30 = and_r(v1, v29);
		v31 = any(&v30);
		if v31 {
			v33 = i43031069ae5f5d92(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v30, a0, v15, a4);
			v34 = fla((cx.fp as u64).wrapping_add(16128), 80);
			i100902b3b6838ee9(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v30, a0, v33);
			v36 = fla((cx.fp as u64).wrapping_add(28160), 80);
			cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v30, 80);
			v38 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v30, v34, a4, splat(4u32 as u32));
			v40 = (((a1.wrapping_add(440u64) as u64)) as *const u32).read_unaligned();
			v43 = bsl_r(v30, eq64(v38, splat64(((v40 as i64)) as u64)), v28);
			v46 = v43;
			break 'b3;
		} else {
			v46 = v28;
			break 'b3;
		}
	}
	v47 = v46;
	v48 = bic_r(v1, v47);
	v49 = ((-1i64 as i32) as i64);
	v52 = i823b29a3e6947811(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a0, a2, a3, v21, v25, bsl_w(v48, cat_w(a5, R([vdupq_n_u32(0); 2])), splat64(v49 as u64)));
	return v52;
}

/// `plan_lines_fold_items`'s chunk of every lane.
pub(super) unsafe fn i26cec6db2bd0aae6(cx: Cx) {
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
	if5af5defeae66368(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_rel_group`, called.
pub(super) unsafe fn i26df07c3fba1f1ee(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: R<4>) -> R<4> {
	let mut v3: R<2>;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v71: R<4>;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v46: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: R<4>;
	let mut v69: R<4>;
	'b3: {
		v3 = k;
		v18 = lo::<2, 4>(a3);
		v19 = a1.wrapping_add(112u32);
		v22 = (((a0.wrapping_add(((v19 as u64))) as u64)) as *const u32).read_unaligned();
		v24 = (((v22 as i32)) as u32);
		v26 = (v19 & ((18446744073709551608u64 as u32)));
		v28 = v26.wrapping_add(v24.wrapping_mul(8u32));
		v30 = v28.wrapping_add(a2.wrapping_mul(120u32));
		v34 = (((a0.wrapping_add(((v30.wrapping_add(36u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((((((((v34 as u64)) == 0u64)) as i32)) != (0i64 as i32))) {
			v71 = splat64(0u64 as u64);
			break 'b3;
		} else {
			v44 = (((a0.wrapping_add(((v30.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v45 = and_r(v18, splat(v44 as u32));
			v46 = v30.wrapping_add(32u32);
			v49 = (((a0.wrapping_add(((v46 as u64))) as u64)) as *const u32).read_unaligned();
			v51 = (((v49 as i32)) as u32);
			v53 = (v46 & ((18446744073709551612u64 as u32)));
			v55 = v53.wrapping_add(v51.wrapping_mul(4u32));
			v57 = add_r(splat(v55 as u32), R(core::array::from_fn(|r| vshlq_u32(v45.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))));
			v60 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v57), 1);
			v61 = add_r(v57, splat(4u32 as u32));
			v64 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v61), 1);
			v65 = sub_r(v64, v60);
			v67 = shl64(cat_w(v60, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
			v69 = orr_r(v67, cat_w(v65, R([vdupq_n_u32(0); 2])));
			v71 = v69;
			break 'b3;
		}
	}
	return v71;
}


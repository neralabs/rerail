//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `house_probe_items_inner`, called.
pub(super) unsafe extern "C" fn if8f643a07c02bfaf(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<4>;
	let mut v48: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
	let mut v128: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v6[0], v6[1], v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 7] as u64);
	core::ptr::copy((v48 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v40 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i8de33ad058794304(cx, fp.wrapping_add(27136), v53[0], v53[1], v59);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v42)) {
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v53, v103);
							if v105 {
								v128 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v128 as u64) as *mut u8, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v53[0], v53[1], v81, v134);
						if v54 {
							v137 = v74.wrapping_add(1u32);
							if v54 {
								if ((v137 < v42)) {
									v74 = v137;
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v53[0], v53[1]);
		return ;
	} else {
		return ;
	}
}

/// `sk_label_put`, called.
pub(super) unsafe extern "C" fn if8f66ef7334bead1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: i64, a2: u64) {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v17: u32;
	let mut v18: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: i64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v33: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	v2 = k;
	if ((a2 == 0u64)) {
		return ;
	} else {
		'b5: {
			idc9c8c7917124dfa(cx, fp.wrapping_add(1536), v2[0], v2[1], a0);
			v17 = i981e926d5dbd5f7d(cx, fp.wrapping_add(1536), v2[0], v2[1], a0, a1);
			v18 = a0.wrapping_add(18768u64);
			v21 = v18.wrapping_add((((v17 as u64)).wrapping_mul(16u64)));
			v22 = v21.wrapping_add(0u64);
			v23 = (((v22 as u64)) as *const i64).read_unaligned();
			if ((v23 == (-1i64 as i64))) {
				v26 = a0.wrapping_add(56u64);
				v27 = (((v26 as u64)) as *const u64).read_unaligned();
				(((v26 as u64)) as *mut u64).write_unaligned(v27.wrapping_add(1u64));
				break 'b5;
			} else {
				break 'b5;
			}
		}
		(((v22 as u64)) as *mut i64).write_unaligned(a1);
		v33 = v21.wrapping_add(8u64);
		(((v33 as u64)) as *mut i64).write_unaligned(((a2 as i64)));
		v36 = a0.wrapping_add(64u64);
		v37 = a2.wrapping_mul(a2);
		v38 = (((v36 as u64)) as *const u64).read_unaligned();
		(((v36 as u64)) as *mut u64).write_unaligned(v38.wrapping_add(v37));
		return ;
	}
}

/// `phase_ixhash`, called.
pub(super) unsafe extern "C" fn if8fd976764b4d128(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v1: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: u64;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v49: R<4>;
	'b3: {
		v1 = k;
		v13 = (((a2.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a1 as u64)) as *const u64).read_unaligned();
		v16 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a2 as u64)) as *const u32).read_unaligned();
		v18 = { let w0 = words2(a3); let w1 = words2(splat(v13 as u32)); let mut _o = [0u32; 8]; let mut _m = bits(&v1); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) };
		v20 = add_r(splat(v16 as u32), mul_r(splat(8u32 as u32), a3));
		v22 = add64(splat64(v14 as u64), cat_w(v20, R([vdupq_n_u32(0); 2])));
		v23 = cge_r(v18, splat(v17 as u32));
		v24 = v23;
		v25 = bic_r(v1, v24);
		v26 = any(&v25);
		if v26 {
			v28 = i29cf13b7318e6cb5(cx, fp.wrapping_add(24064), v25[0], v25[1], a0, a2, v18[0], v18[1]);
			v29 = add_r(v28, splat(4u32 as u32));
			v32 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v25, v29), 1);
			v34 = bsl_r(v25, cne_r(v32, splat(0u32 as u32)), v23);
			v37 = v34;
			break 'b3;
		} else {
			v37 = v23;
			break 'b3;
		}
	}
	'b6: {
		v38 = v37;
		v39 = bic_r(v1, v38);
		v40 = any(&v39);
		if v40 {
			v42 = a2.wrapping_add(40u64);
			v43 = { let w0 = words2(a3); let w1 = words2(splat(v13 as u32)); let mut _o = [0u32; 8]; let mut _m = bits(&v39); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) };
			v44 = i29cf13b7318e6cb5(cx, fp.wrapping_add(13824), v39[0], v39[1], a0, a2, v18[0], v18[1]);
			v45 = i91f1ac949666b57d(cx, fp.wrapping_add(13824), v39[0], v39[1], v42, v43[0], v43[1], a0, v44[0], v44[1]);
			v46 = bsl_w(v39, v45, splat64(0u64 as u64));
			v49 = v46;
			break 'b6;
		} else {
			v49 = splat64(0u64 as u64);
			break 'b6;
		}
	}
	stg_u64_o((0u64.wrapping_add((v14 as u64))) as *mut u8, v20, 1, v1, v49);
	return ;
}

/// `sw_of`, called.
pub(super) unsafe extern "C" fn if90de104be2fec94(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u64) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v7: R<2>;
	let mut v52: R<4>;
	let mut v53: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v59: u64;
	let mut v60: u64;
	let mut v64: u64;
	let mut v65: u64;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: u32;
	let mut v81: u32;
	let mut v84: R<2>;
	let mut v88: R<2>;
	let mut v93: R<2>;
	let mut v100: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v111: R<2>;
	let mut v112: R<4>;
	let mut v113: R<4>;
	let mut v115: R<2>;
	let mut v116: R<4>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v151: R<2>;
	let mut v156: R<2>;
	let mut v161: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v171: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v181: R<2>;
	let mut v182: R<4>;
	let mut v183: R<4>;
	'b3: {
		v7 = k;
		v52 = fla((fp as u64).wrapping_add(11520), 20);
		v53 = (l64(a1)[first(&v7) & 7] as u64);
		v55 = eq64(a1, splat64(v53 as u64));
		v56 = bic_r(v7, v55);
		v57 = any(&v56);
		if v57 {
			v59 = (fp as u64).wrapping_add(11520);
			v60 = (fp as u64).wrapping_add(27136);
			i7d9e44ef9245ee9c(cx, fp.wrapping_add(17408), v7[0], v7[1], a1[0], a1[1], a1[2], a1[3], v59.wrapping_sub(v60));
			break 'b3;
		} else {
			v64 = (fp as u64).wrapping_add(11520);
			v65 = (fp as u64).wrapping_add(27136);
			ie13c54272c833206(cx, fp.wrapping_add(17408), v7[0], v7[1], v53, v64.wrapping_sub(v65));
			break 'b3;
		}
	}
	'b6: {
		v70 = ld_u32(((fp as u64).wrapping_add(11520).wrapping_add(0u64)) as *const u8, iota(0), 20);
		v72 = ld_u32(((fp as u64).wrapping_add(11520).wrapping_add(8u64)) as *const u8, iota(0), 20);
		v74 = ld_u32(((fp as u64).wrapping_add(11520).wrapping_add(12u64)) as *const u8, iota(0), 20);
		v76 = lda_u32(add64(a1, splat64(212u64 as u64)), v7);
		v78 = mul_r(add_r(v70, v72), a2);
		v79 = (!63u32);
		v81 = ((383u32 & v79)).wrapping_add(4194304u32);
		v84 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(add_r(v76, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)); r += 1; } R(_o) };
		v88 = and_r(add_r(add_r(splat(v81 as u32), mul_r(splat(8u32 as u32), v76)), splat(63u32 as u32)), splat(v79 as u32));
		v93 = and_r(add_r(add_r(v88, mul_r(splat(8u32 as u32), add_r(v84, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v79 as u32));
		v100 = and_r(add_r(add_r(v93, mul_r(splat(16u32 as u32), mul_r(splat(24u32 as u32), add_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v76.0[r], vdupq_n_s32(-10)); r += 1; } R(_o) }), splat(1u32 as u32))))), splat(63u32 as u32)), splat(v79 as u32));
		v104 = and_r(add_r(add_r(v100, mul_r(splat(8u32 as u32), v78)), splat(63u32 as u32)), splat(v79 as u32));
		v105 = mul_r(splat(4u32 as u32), v78);
		v108 = and_r(add_r(add_r(v104, v105), splat(63u32 as u32)), splat(v79 as u32));
		v111 = and_r(add_r(add_r(v108, v105), splat(63u32 as u32)), splat(v79 as u32));
		v112 = add64(a1, splat64(184u64 as u64));
		v113 = lda_u64(v112, v7);
		v115 = lda_u32_o(add64(v113, splat64(0u64 as u64)), v7);
		v116 = lda_u64(v112, v7);
		v118 = lda_u32_o(add64(v116, splat64(12u64 as u64)), v7);
		v119 = add_r(a2, splat(128u32 as u32));
		v121 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(v119, splat(1u32 as u32)).0[r], vdupq_n_s32(-7)); r += 1; } R(_o) };
		v122 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v119.0[r], vdupq_n_s32(-7)); r += 1; } R(_o) };
		v124 = ceq_r(v118, splat(2u32 as u32));
		v125 = bic_r(v7, v124);
		v129 = bsl_r(v125, splat(1u32 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(add_r(a2, splat(4096u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
		v131 = ceq_r(v118, splat(0u32 as u32));
		v132 = bic_r(v7, v131);
		v135 = bsl_r(v132, add_r(v115, mul_r(splat(2u32 as u32), v72)), splat(0u32 as u32));
		v137 = mul_r(mul_r(splat(2u32 as u32), v115), v129);
		v138 = any(&v125);
		if v138 {
			v140 = mul_r(splat(4u32 as u32), v115);
			v143 = bsl_r(v125, add_r(v140, mul_r(splat(6u32 as u32), v74)), v137);
			v146 = v143;
			break 'b6;
		} else {
			v146 = v137;
			break 'b6;
		}
	}
	v151 = and_r(add_r(add_r(v111, mul_r(mul_r(splat(384u32 as u32), v135), v121)), splat(63u32 as u32)), splat(v79 as u32));
	v156 = and_r(add_r(add_r(v151, mul_r(mul_r(splat(768u32 as u32), v135), v129)), splat(63u32 as u32)), splat(v79 as u32));
	v161 = and_r(add_r(add_r(v156, mul_r(mul_r(splat(128u32 as u32), v74), v122)), splat(63u32 as u32)), splat(v79 as u32));
	v165 = and_r(add_r(add_r(v161, mul_r(splat(256u32 as u32), v74)), splat(63u32 as u32)), splat(v79 as u32));
	v166 = mul_r(splat(4u32 as u32), v72);
	v171 = and_r(add_r(add_r(v165, mul_r(v166, add_r(a2, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v79 as u32));
	v176 = and_r(add_r(add_r(v171, mul_r(mul_r(splat(8u32 as u32), v72), a2)), splat(63u32 as u32)), splat(v79 as u32));
	v177 = add_r(v176, splat(64u32 as u32));
	v181 = and_r(add_r(add_r(v177, mul_r(splat(32u32 as u32), v146)), splat(63u32 as u32)), splat(v79 as u32));
	v182 = fla((fp as u64).wrapping_add(13824), 104);
	v183 = add64(splat64(a3 as u64), v182);
	stj_u64(v7, a0, |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(v81 as u32), |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v88, |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(12u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v93, |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v100, |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(20u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v104, |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v108, |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(28u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v181, |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(32u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v111, |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(36u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v151, |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(40u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v156, |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(44u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v161, |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(48u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v165, |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(52u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v171, |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(56u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v176, |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(60u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, a2, |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(64u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v115, |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(68u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v118, |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(72u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v74, |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(76u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v72, |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(80u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v70, |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(84u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v121, |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(88u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v122, |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(92u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v129, |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(96u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v135, |j| (((fp as u64).wrapping_add(13824).wrapping_add((a3 as u64)).wrapping_add(100u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	return ;
}

/// `ow_same_at`, called.
pub(super) unsafe extern "C" fn if920ff3db8932604(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1]);
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v13: bool;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v38: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v27: R<2>;
	let mut v55: u32;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 2]);
	v13 = false;
	v17 = lda_u32_o(add64(a3, cat_w(add_r(a4, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
	(v19, v20, v21, v22) = (v3, 0u32, splat(if v13 { u32::MAX } else { 0 }), v10);
	'l1: loop {
		'b6: {
			v23 = any(&v19);
			if v23 {
				v31 = clt_r(splat(v20 as u32), v17);
				v32 = and_r(v19, v31);
				v33 = any(&v32);
				if v33 {
					v38 = add64(add64(a3, cat_w(a4, R([vdupq_n_u32(0); 2]))), splat64(8u64 as u64));
					v42 = lda_u16(add64(v38, splat64(((2u32.wrapping_mul(v20) as u64)) as u64)), v32);
					v43 = v42;
					v44 = iff42f3be10bc96c4(cx, fp.wrapping_add(10240), v32[0], v32[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v43[0], v43[1]);
					v45 = iff42f3be10bc96c4(cx, fp.wrapping_add(10240), v32[0], v32[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], v43[0], v43[1]);
					v47 = ne64(v44, v45);
					v48 = and_r(v32, v47);
					v49 = bsl_r(v48, splat(if false { u32::MAX } else { 0 }), v21);
					v50 = orr_r(v22, v48);
					v51 = bic_r(v32, v50);
					v52 = any(&v51);
					if v52 {
						v55 = v20.wrapping_add(1u32);
						(v19, v20, v21, v22) = (v51, v55, v49, v50);
						continue 'l1;
					} else {
						(v25, v26) = (v50, v49);
						break 'b6;
					}
				} else {
					(v25, v26) = (v22, v21);
					break 'b6;
				}
			} else {
				(v25, v26) = (v22, v21);
				break 'b6;
			}
		}
		v27 = bic_r(v3, v25);
		return bsl_r(v27, splat(if true { u32::MAX } else { 0 }), v26);
	}
}

/// `k0_doc`, called.
pub(super) unsafe extern "C" fn if92a652a624ae6d0(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32, a4: u64) {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v14: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v28: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v42: u64;
	let mut v48: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v57: R<4>;
	let mut v58: u64;
	let mut v59: u64;
	let mut v62: R<4>;
	v0 = k;
	v14 = 8u32.wrapping_mul(a3);
	v20 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(1u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v22 = ifb64803d849ff25c(cx, fp.wrapping_add(18432), v0[0], v0[1], a0, ((v20 as u32)));
	v28 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(4u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v34 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v36 = ifb64803d849ff25c(cx, fp.wrapping_add(18432), v0[0], v0[1], a0, ((v34 as u32)));
	v42 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v48 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(7u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v54 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(3u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v56 = ifb64803d849ff25c(cx, fp.wrapping_add(18432), v0[0], v0[1], a0, ((v54 as u32)));
	v57 = fla((fp as u64).wrapping_add(6400), 184);
	v58 = (fp as u64).wrapping_add(6400);
	v59 = (fp as u64).wrapping_add(26112);
	i6130d4987383928b(cx, fp.wrapping_add(18432), v0[0], v0[1], v22, v28, v36, v42, v48, v56, a2, v58.wrapping_sub(v59));
	v62 = fla((fp as u64).wrapping_add(12288), 184);
	cpyb((fp as u64).wrapping_add(12288).wrapping_add((a4 as u64)), (fp as u64).wrapping_add(6400), &v0, 184);
	return ;
}

/// `sk_byte`, called.
pub(super) unsafe extern "C" fn if95332dc8d48f442(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let mut v2: R<2>;
	let mut v4: R<2>;
	let mut v8: u8;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: u8;
	let mut v27: R<2>;
	let mut v33: R<2>;
	let mut v34: u8;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	'b5: {
		v2 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v8 = 0u8;
		v10 = (l64(a0)[first(&v2) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			'b6: {
				v16 = add64(a0, splat64(8u64 as u64));
				v17 = lda_u32(v16, v2);
				v19 = lda_u32(add64(a0, splat64(12u64 as u64)), v2);
				v21 = cge_r(v17, v19);
				v22 = and_r(v2, v21);
				v23 = any(&v22);
				if v23 {
					sta_u8(add64(a0, splat64(16u64 as u64)), v22, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)));
					(v33, v34) = (v22, 0u8);
					break 'b6;
				} else {
					(v33, v34) = (v4, v8);
					break 'b6;
				}
			}
			v35 = bic_r(v2, v33);
			v36 = any(&v35);
			if v36 {
				v38 = lda_u64(a0, v35);
				v39 = lda_u32(v16, v35);
				sta_u32(v16, v35, add_r(v39, splat(1u32 as u32)));
				v44 = lda_u8_o(add64(v38, cat_w(v39, R([vdupq_n_u32(0); 2]))), v35);
				v45 = bsl_r(v35, v44, splat(v34 as u32));
				v27 = v45;
				break 'b5;
			} else {
				v27 = splat(v34 as u32);
				break 'b5;
			}
		} else {
			v25 = i8b4d71804fbdb45d(cx, fp.wrapping_add(0), v2[0], v2[1], v10);
			v27 = splat(v25 as u32);
			break 'b5;
		}
	}
	return v27;
}

/// `i128_line`, called.
pub(super) unsafe extern "C" fn if95d7daad2277ee3(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2: u64) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let mut v5: R<2>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v25: R<4>;
	let mut v26: R<4>;
	v5 = k;
	v11 = cat_w(a0, R([vdupq_n_u32(0); 2]));
	v12 = a1;
	v13 = mul64(v11, v12);
	v14 = { let w0 = l64(v11); let w1 = l64(v12); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = (((((((w0[j] as u64)) as u128) * (((w1[j] as u64)) as u128)) >> 64) as u64) as u64); j += 1; } _o }) };
	v16 = lt64s(a1, splat64((0i64 as i64) as u64));
	v17 = bic_r(v5, v16);
	v19 = sub64(v14, bsl_w(v17, splat64(0u64 as u64), v11));
	v20 = shr64(v13, (16u64 as u32) % 64);
	v22 = orr_r(v20, shl64(v19, (48u64 as u32) % 64));
	v24 = sar64(v19, ((16i64 as i64) as u32) % 64);
	v25 = fla((fp as u64).wrapping_add(1536), 16);
	v26 = add64(splat64(a2 as u64), v25);
	stj_u64(v5, v22, |j| (((fp as u64).wrapping_add(1536).wrapping_add((a2 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
	stj_u64(v5, v24, |j| (((fp as u64).wrapping_add(1536).wrapping_add((a2 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
	return ;
}

/// `wave_retract_clear_items_inner`, called.
pub(super) unsafe extern "C" fn if9b5220d5f943d76(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v6[0], v6[1], v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i8de33ad058794304(cx, fp.wrapping_add(27136), v61[0], v61[1], v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = icbc605e5943d07d9(cx, fp.wrapping_add(20480), v112[0], v112[1], v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v61[0], v61[1], v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v61[0], v61[1]);
		return ;
	} else {
		return ;
	}
}

/// `runs_set`, called.
pub(super) unsafe extern "C" fn if9cf7d82670453b4(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v0: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v21: R<4>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v43: bool;
	let mut v49: R<4>;
	v0 = k;
	v11 = (l64(a0)[first(&v0) & 7] as u64);
	v13 = eq64(a0, splat64(v11 as u64));
	v14 = bic_r(v0, v13);
	v15 = any(&v14);
	if v15 {
		'b5: {
			v21 = lda_u64_o(add64(a0, cat_w(add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v0);
			v25 = lda_u8_o(add64(a0, cat_w(add_r(splat(376u32 as u32), a2), R([vdupq_n_u32(0); 2]))), v0);
			v28 = cne_r(v25, splat(0u32 as u32));
			v29 = and_r(v0, v28);
			v30 = bic_r(v0, v28);
			v31 = any(&v29);
			if v31 {
				sta_u64_o(add64(a0, add64(v21, mul64(splat64(8u64 as u64), cat_w(a1, R([vdupq_n_u32(0); 2]))))), v29, a3);
				break 'b5;
			} else {
				break 'b5;
			}
		}
		v43 = any(&v30);
		if v43 {
			v49 = add64(a0, add64(v21, mul64(splat64(4u64 as u64), cat_w(a1, R([vdupq_n_u32(0); 2])))));
			sta_u32_o(v49, v30, (lo::<2, 4>(a3)));
			return ;
		} else {
			return ;
		}
	} else {
		ifad9378d78969afc(cx, fp.wrapping_add(0), v0[0], v0[1], v11, a1[0], a1[1], a2[0], a2[1], a3[0], a3[1], a3[2], a3[3]);
		return ;
	}
}

/// `merge_passes_inner`, called.
pub(super) unsafe extern "C" fn if9e0b3c596d4e1a1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v5: R<2>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v79: u32;
	let mut v80: bool;
	let mut v87: bool;
	let mut v84: u32;
	let mut v85: bool;
	let mut v92: R<2>;
	let mut v97: u32;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v104: R<4>;
	let mut v105: u64;
	let mut v106: u64;
	let mut v110: R<2>;
	let mut v111: u64;
	let mut v112: u32;
	let mut v113: u64;
	let mut v114: R<4>;
	let mut v115: u64;
	let mut v116: u64;
	let mut v120: R<4>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v125: u32;
	let mut v126: u64;
	let mut v127: u32;
	v5 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7936);
	v52 = (fp as u64).wrapping_add(55808);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(38912), v5[0], v5[1], v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7936), 176);
	v56 = (l64(v55)[first(&v5) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = i21caf6f2fed31640(cx, fp.wrapping_add(38912), v5[0], v5[1], a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v62 = i7ae4700ab417ae6a(cx, fp.wrapping_add(38912), v5[0], v5[1], v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v49) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v79 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v80 = (v79 != 0u32);
			if v80 {
				v87 = v80;
				break 'b5;
			} else {
				v84 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v85 = (v84 != 0u32);
				v87 = v85;
				break 'b5;
			}
		}
		if v87 {
			return ;
		} else {
			v92 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(8u32) as u32), a28);
			v97 = (((v76.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v99 = cge_r(v92, splat(v97 as u32));
			v100 = and_r(v5, v99);
			v101 = bic_r(v5, v100);
			v102 = any(&v101);
			if v102 {
				v104 = fla((fp as u64).wrapping_add(19968), 216);
				v105 = (fp as u64).wrapping_add(19968);
				v106 = (fp as u64).wrapping_add(58880);
				i767a4e028e321af8(cx, fp.wrapping_add(38912), v101[0], v101[1], v51, v66, v69, false, v105.wrapping_sub(v106));
				v110 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v111 = v66.wrapping_add(4u64);
				v112 = (((v111 as u64)) as *const u32).read_unaligned();
				v113 = ifb64803d849ff25c(cx, fp.wrapping_add(38912), v101[0], v101[1], v51, v112);
				v114 = fla((fp as u64).wrapping_add(35840), 64);
				v115 = (fp as u64).wrapping_add(35840);
				v116 = (fp as u64).wrapping_add(41984);
				i7489e3539928ab5c(cx, fp.wrapping_add(38912), v101[0], v101[1], v113, v110[0], v110[1], v115.wrapping_sub(v116));
				v120 = ld_u64(((fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
				v122 = ld_u32(((fp as u64).wrapping_add(35840).wrapping_add(16u64)) as *const u8, iota(0), 64);
				v124 = ld_u32(((fp as u64).wrapping_add(35840).wrapping_add(20u64)) as *const u8, iota(0), 64);
				v125 = (((v111 as u64)) as *const u32).read_unaligned();
				v126 = ifb64803d849ff25c(cx, fp.wrapping_add(38912), v101[0], v101[1], v51, v125);
				v127 = (((fp as u64).wrapping_add(35840).wrapping_add(16u64).wrapping_add(first(&v101) as u64 * 64)) as *const u32).read_unaligned();
				i1f1fcd04f8417133(cx, fp.wrapping_add(38912), v101[0], v101[1], v104[0], v104[1], v104[2], v104[3], v120[0], v120[1], v120[2], v120[3], 12u32, v120[0], v120[1], v120[2], v120[3], v127, v124[0], v124[1], v110[0], v110[1], v92[0], v92[1]);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `change_rows_clear`'s chunk of every lane.
pub(super) unsafe fn if9fad5026b6810f6(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	ic4461fc104141a21(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `runs_set`, called.
pub(super) unsafe extern "C" fn ifad9378d78969afc(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v0: R<2>;
	let mut v12: R<2>;
	let mut v15: R<4>;
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v35: bool;
	let mut v41: R<4>;
	'b3: {
		v0 = k;
		v12 = add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2));
		v15 = ldg_u64_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v12), 1);
		v16 = add_r(splat(376u32 as u32), a2);
		v19 = ldg_u8_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v16), 1);
		v22 = cne_r(v19, splat(0u32 as u32));
		v23 = and_r(v0, v22);
		v24 = bic_r(v0, v22);
		v25 = any(&v23);
		if v25 {
			sta_u64_o(add64(splat64(a0 as u64), add64(v15, mul64(splat64(8u64 as u64), cat_w(a1, R([vdupq_n_u32(0); 2]))))), v23, a3);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v35 = any(&v24);
	if v35 {
		v41 = add64(splat64(a0 as u64), add64(v15, mul64(splat64(4u64 as u64), cat_w(a1, R([vdupq_n_u32(0); 2])))));
		sta_u32_o(v41, v24, (lo::<2, 4>(a3)));
		return ;
	} else {
		return ;
	}
}

/// `clif_f16_side`, called.
pub(super) unsafe extern "C" fn ifaefbe2eb6e9bcf6(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u64 {
	let k = R([k_0, k_1]);
	let mut v6: R<2>;
	let mut v13: R<2>;
	let mut v22: u64;
	let mut v30: u32;
	let mut v36: u32;
	let mut v42: u32;
	let mut v43: u32;
	let mut v44: u32;
	let mut v45: u64;
	let mut v46: u32;
	let mut v48: u64;
	let mut v49: u32;
	let mut v54: u32;
	let mut v58: u64;
	let mut v63: R<2>;
	let mut v64: u64;
	let mut v65: R<2>;
	let mut v66: u32;
	let mut v67: u32;
	let mut v72: u32;
	let mut v68: bool;
	let mut v77: u32;
	let mut v86: u32;
	let mut v89: u64;
	let mut v91: u64;
	let mut v95: u64;
	let mut v97: u64;
	let mut v101: u32;
	let mut v106: u64;
	let mut v107: u32;
	let mut v109: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v115: u32;
	let mut v126: u32;
	let mut v123: u64;
	let mut v129: u64;
	let mut v134: u64;
	let mut v141: u64;
	let mut v136: u64;
	let mut v137: u32;
	let mut v143: u64;
	let mut v144: u32;
	let mut v147: u64;
	let mut v150: u64;
	let mut v159: u32;
	let mut v152: R<2>;
	let mut v153: u32;
	let mut v154: u32;
	let mut v160: R<2>;
	let mut v161: u32;
	let mut v166: u32;
	let mut v170: u32;
	let mut v174: u64;
	let mut v156: u64;
	let mut v227: u64;
	let mut v184: u64;
	let mut v229: u64;
	let mut v232: u64;
	let mut v233: u64;
	let mut v236: u64;
	let mut v186: u64;
	let mut v187: u64;
	let mut v190: u64;
	let mut v192: u64;
	let mut v194: u64;
	let mut v198: u64;
	let mut v199: u32;
	let mut v241: u64;
	let mut v209: u64;
	let mut v207: u64;
	let mut v243: u64;
	let mut v210: u64;
	let mut v213: u32;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v246: u64;
	let mut v253: u64;
	let mut v251: u64;
	let mut v217: u32;
	let mut v255: u64;
	'b5: {
		v6 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v22 = 0u64;
		v30 = 4u32.wrapping_mul(a3);
		v36 = (((a1.wrapping_add((((44u32.wrapping_add(v30).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v42 = (((a1.wrapping_add((((60u32.wrapping_add(v30).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v43 = a4.wrapping_shr(10u32 as u32);
		v44 = v43.wrapping_mul(4u32);
		v45 = ia8e0026196548ce1(cx, fp.wrapping_add(10240), v6[0], v6[1], a0, v42, v44, 4u32);
		v46 = (v45 as u32);
		v48 = ia8e0026196548ce1(cx, fp.wrapping_add(10240), v6[0], v6[1], a0, v42, v44.wrapping_add(4u32), 4u32);
		v49 = (v48 as u32);
		v54 = (((a1.wrapping_add((((136u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v54 != 0u32)) {
			v58 = ((v36 as u64)).wrapping_add(8u64);
			if ((v58 > ((v54 as u64)))) {
				(v63, v64, v65, v66, v67) = (v13, 0u64, v6, v46, v49);
				break 'b5;
			} else {
				'b10: {
					v72 = v54.wrapping_sub(v36).wrapping_sub(8u32);
					if ((v49 < v72)) {
						v77 = v49;
						break 'b10;
					} else {
						v77 = v72;
						break 'b10;
					}
				}
				if ((v46 < v77)) {
					(v63, v64, v65, v66, v67) = (v6, v22, v13, v46, v77);
					break 'b5;
				} else {
					(v63, v64, v65, v66, v67) = (v6, v22, v13, v77, v77);
					break 'b5;
				}
			}
		} else {
			(v63, v64, v65, v66, v67) = (v6, v22, v13, v46, v49);
			break 'b5;
		}
	}
	'b13: {
		v68 = any(&v63);
		if v68 {
			'b18: {
				v86 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v89 = (((v86 as u64)).wrapping_add(255u64)).wrapping_shr(8u64 as u32);
				v91 = ((v43 as u64)).wrapping_mul(4u64);
				if ((v89 > v91)) {
					'b19: {
						v97 = v89.wrapping_sub(v91);
						if ((4u64 < v97)) {
							v106 = 4u64;
							break 'b19;
						} else {
							v106 = v97;
							break 'b19;
						}
					}
					v107 = (v106 as u32);
					v101 = v107;
					break 'b18;
				} else {
					v101 = 0u32;
					break 'b18;
				}
			}
			if ((v101 == 0u32)) {
				v109 = if any(&v63) { 0u64 } else { v64 };
				v95 = v109;
				break 'b13;
			} else {
				if v68 {
					'b26: {
						v112 = (v66 as u64);
						v113 = (v67 as u64);
						v115 = (a4.wrapping_shr(8u32 as u32) & 3u32);
						if ((v115 == 0u32)) {
							v126 = 0u32;
							break 'b26;
						} else {
							'b31: {
								v123 = v112.wrapping_add(2u64.wrapping_mul(((v115.wrapping_sub(1u32) as u64))));
								if ((v123 < v113)) {
									v134 = v123;
									break 'b31;
								} else {
									v134 = v113;
									break 'b31;
								}
							}
							v136 = ia8e0026196548ce1(cx, fp.wrapping_add(10240), v63[0], v63[1], a0, v36, ((v134 as u32)), 2u32);
							v137 = (v136 as u32);
							v126 = v137;
							break 'b26;
						}
					}
					'b32: {
						v129 = v112.wrapping_add(2u64.wrapping_mul(((v115 as u64))));
						if ((v129 < v113)) {
							v141 = v129;
							break 'b32;
						} else {
							v141 = v113;
							break 'b32;
						}
					}
					'b37: {
						v143 = ia8e0026196548ce1(cx, fp.wrapping_add(10240), v63[0], v63[1], a0, v36, ((v141 as u32)), 2u32);
						v144 = (v143 as u32);
						v147 = v112.wrapping_add(2u64.wrapping_mul(((v101 as u64))));
						v150 = ((((a4 & 255u32)) as u64)).wrapping_mul(72340172838076673u64);
						if v68 {
							if ((v126 < v144)) {
								(v152, v153, v154) = (v63, v126, v126);
								'l38: loop {
									'b44: {
										v156 = v147.wrapping_add(((v153 as u64)));
										if ((v156 < v113)) {
											v184 = v156;
											break 'b44;
										} else {
											v184 = v113;
											break 'b44;
										}
									}
									'b50: {
										v186 = ia8e0026196548ce1(cx, fp.wrapping_add(10240), v152[0], v152[1], a0, v36, ((v184 as u32)), 8u32);
										v187 = (v186 | 9259542123273814144u64);
										v190 = v187.wrapping_sub(((v150 & ((!9259542123273814144u64)))));
										v192 = (((!v186)) & v150);
										v194 = (!((v186 ^ v150)));
										v198 = (9259542123273814144u64 & ((v192 | ((v194 & ((!v190)))))));
										v199 = v144.wrapping_sub(v153);
										if ((v199 >= 8u32)) {
											v209 = v198;
											break 'b50;
										} else {
											v207 = (v198 & 1u64.wrapping_shl(((8u32.wrapping_mul(v199) as u64)) as u32).wrapping_sub(1u64));
											v209 = v207;
											break 'b50;
										}
									}
									v210 = (v209.count_ones() as u64);
									v213 = if any(&v152) { v154.wrapping_add(((v210 as u32))) } else { v154 };
									v214 = bic_r(v152, v65);
									v215 = any(&v214);
									if v215 {
										v217 = v153.wrapping_add(8u32);
										if v215 {
											if ((v217 < v144)) {
												(v152, v153, v154) = (v214, v217, v213);
												continue 'l38;
											} else {
												v159 = v213;
												break 'b37;
											}
										} else {
											v159 = v213;
											break 'b37;
										}
									} else {
										v159 = v213;
										break 'b37;
									}
								}
							} else {
								v159 = v126;
								break 'b37;
							}
						} else {
							v159 = v126;
							break 'b37;
						}
					}
					'b43: {
						v160 = bic_r(v63, v65);
						v161 = if any(&v160) { v159 } else { v126 };
						v166 = (((base_on(&v160, (a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
						v170 = (v166.wrapping_shr(((v30.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
						v174 = v112.wrapping_add(2u64.wrapping_mul(((v101.wrapping_sub(1u32) as u64))));
						if ((v174 < v113)) {
							v227 = v174;
							break 'b43;
						} else {
							v227 = v113;
							break 'b43;
						}
					}
					'b49: {
						v229 = ia8e0026196548ce1(cx, fp.wrapping_add(10240), v160[0], v160[1], a0, v36, ((v227 as u32)), 2u32);
						v232 = v147.wrapping_add(((((v229 as u32)) as u64)));
						v233 = (v161 as u64);
						v236 = v232.wrapping_add(v233.wrapping_mul(((v170 as u64))));
						if ((v236 < v113)) {
							v241 = v236;
							break 'b49;
						} else {
							v241 = v113;
							break 'b49;
						}
					}
					'b55: {
						v243 = ia8e0026196548ce1(cx, fp.wrapping_add(10240), v160[0], v160[1], a0, v36, ((v241 as u32)), 8u32);
						if ((v170 >= 8u32)) {
							v246 = (!0u64);
							v253 = v246;
							break 'b55;
						} else {
							v251 = 1u64.wrapping_shl(((v170.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
							v253 = v251;
							break 'b55;
						}
					}
					v255 = if any(&v160) { ((v243 & v253)) } else { v64 };
					v95 = v255;
					break 'b13;
				} else {
					v95 = v64;
					break 'b13;
				}
			}
		} else {
			v95 = v64;
			break 'b13;
		}
	}
	return v95;
}

/// `replace_rows_clear`'s chunk of every lane.
pub(super) unsafe fn ifb05d706b0170bdf(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i1bf8d9bf9c3e907a(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `bloom_word_at`, called.
pub(super) unsafe extern "C" fn ifb1ed543f1d5944c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v15: R<4>;
	let mut v16: R<2>;
	let mut v19: R<4>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	v2 = k;
	v10 = { let c0: R<2> = ({ let w0 = words2(a3); let w1 = words2(a2); let mut _o = [0u32; 8]; let mut _m = bits(&v2); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) }); i63afc867738b5961(cx, fp.wrapping_add(2048), v2[0], v2[1], a1, c0[0], c0[1]) };
	v12 = add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v10));
	v15 = ldg_u64_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v12), 1);
	v16 = lo::<2, 4>(v15);
	v19 = cat_w(and_r(v16, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
	v22 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v16), 1);
	v26 = lo::<2, 4>(add64(v19, mul64(sx64(v22), splat64((8i64 as i64) as u64))));
	return add_r(v26, mul_r(splat(8u32 as u32), ({ let w0 = words2(a3); let w1 = words2(a2); let mut _o = [0u32; 8]; let mut _m = bits(&v2); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) })));
}

/// `wv_xbound`, called.
pub(super) unsafe extern "C" fn ifb248f15801bb6f5(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<4>;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	'b5: {
		v0 = k;
		v12 = (l64(a0)[first(&v0) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = i67ea9f573190aa78(cx, fp.wrapping_add(10752), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1]);
			v19 = add64(a0, splat64(176u64 as u64));
			v20 = lda_u64(v19, v0);
			v22 = cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]));
			v24 = lda_u32_o(add64(v20, v22), v0);
			v27 = ceq_r(and_r(v24, splat(536870912u32 as u32)), splat(0u32 as u32));
			v28 = and_r(v0, v27);
			v29 = bic_r(v0, v28);
			v30 = any(&v29);
			if v30 {
				v36 = lda_u64(v19, v29);
				v38 = lda_u32_o(add64(v36, v22), v29);
				v42 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v38.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(2u32 as u32));
				v43 = bic_r(v29, v42);
				v44 = mul_r(splat(2u32 as u32), v18);
				v47 = bsl_r(v29, bsl_r(v43, add_r(v18, splat(1u32 as u32)), v44), v18);
				v34 = v47;
				break 'b5;
			} else {
				v34 = v18;
				break 'b5;
			}
		} else {
			v32 = if2084e8bf479cf52(cx, fp.wrapping_add(0), v0[0], v0[1], v12, a1[0], a1[1], a2[0], a2[1]);
			v34 = v32;
			break 'b5;
		}
	}
	return v34;
}

/// `blk`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn ifb64803d849ff25c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> u64 {
	let k = R([k_0, k_1]);
	let mut v21: R<2>;
	let mut v47: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v71: u64;
	let mut v73: u64;
	let mut v75: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v81: u64;
	let mut v83: u64;
	let mut v85: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: u32;
	let mut v96: u32;
	let mut v100: u32;
	let mut v102: u64;
	let mut v107: u64;
	let mut v104: u32;
	let mut v113: u64;
	let mut v114: u32;
	let mut v118: u32;
	let mut v120: u64;
	let mut v122: u32;
	let mut v126: u64;
	let mut v127: u32;
	let mut v131: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v144: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v152: u64;
	let mut v153: u32;
	let mut v157: u32;
	let mut v159: u64;
	let mut v161: u32;
	let mut v165: u64;
	let mut v166: u32;
	let mut v170: u32;
	let mut v172: u64;
	let mut v174: u32;
	let mut v178: u64;
	let mut v179: u32;
	let mut v183: u32;
	let mut v185: u64;
	let mut v187: u32;
	let mut v191: u64;
	let mut v192: u32;
	let mut v196: u32;
	let mut v198: u64;
	let mut v200: u32;
	let mut v204: u64;
	let mut v205: u32;
	let mut v209: u32;
	let mut v211: u64;
	let mut v213: u32;
	let mut v217: u64;
	let mut v218: u32;
	let mut v222: u32;
	let mut v224: u64;
	let mut v226: u32;
	let mut v230: u64;
	let mut v231: u32;
	let mut v235: u32;
	let mut v237: u64;
	let mut v239: u32;
	let mut v243: u64;
	let mut v244: u32;
	let mut v248: u32;
	let mut v250: u64;
	let mut v252: u32;
	let mut v256: u64;
	let mut v257: u32;
	let mut v261: u32;
	let mut v263: u64;
	let mut v265: u32;
	let mut v269: u64;
	let mut v270: u32;
	let mut v274: u32;
	let mut v276: u64;
	let mut v278: u32;
	let mut v282: u64;
	let mut v283: u32;
	let mut v287: u32;
	let mut v289: u64;
	let mut v291: u32;
	let mut v295: u64;
	let mut v296: u32;
	let mut v300: u32;
	let mut v302: u64;
	let mut v304: u32;
	let mut v308: u64;
	let mut v309: u32;
	let mut v313: u32;
	let mut v315: u64;
	let mut v317: u32;
	let mut v321: u64;
	let mut v322: u32;
	let mut v326: u32;
	let mut v328: u64;
	let mut v330: u32;
	let mut v334: u64;
	let mut v335: u32;
	let mut v339: u32;
	let mut v341: u64;
	let mut v343: u32;
	let mut v348: u32;
	let mut v352: u32;
	let mut v354: u64;
	'b3: {
		v21 = k;
		v47 = (((a0 as u64)) as *const u64).read_unaligned();
		v49 = (((a0.wrapping_add(168u64) as u64)) as *const u64).read_unaligned();
		v51 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v53 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v55 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v57 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v59 = (((a0.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v61 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v63 = (((a0.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v65 = (((a0.wrapping_add(64u64) as u64)) as *const u64).read_unaligned();
		v67 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v69 = (((a0.wrapping_add(80u64) as u64)) as *const u64).read_unaligned();
		v71 = (((a0.wrapping_add(88u64) as u64)) as *const u64).read_unaligned();
		v73 = (((a0.wrapping_add(96u64) as u64)) as *const u64).read_unaligned();
		v75 = (((a0.wrapping_add(104u64) as u64)) as *const u64).read_unaligned();
		v77 = (((a0.wrapping_add(112u64) as u64)) as *const u64).read_unaligned();
		v79 = (((a0.wrapping_add(120u64) as u64)) as *const u64).read_unaligned();
		v81 = (((a0.wrapping_add(128u64) as u64)) as *const u64).read_unaligned();
		v83 = (((a0.wrapping_add(136u64) as u64)) as *const u64).read_unaligned();
		v85 = (((a0.wrapping_add(144u64) as u64)) as *const u64).read_unaligned();
		v87 = (((a0.wrapping_add(152u64) as u64)) as *const u64).read_unaligned();
		v89 = (((a0.wrapping_add(160u64) as u64)) as *const u64).read_unaligned();
		v90 = i4a68305c56d001ea(cx, fp.wrapping_add(6656), v21[0], v21[1], v47, a1);
		v92 = (((v90.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v93 = v49.wrapping_add(0u64);
		v94 = (((v93 as u64)) as *const u32).read_unaligned();
		v96 = (v92.wrapping_shr(32u64 as u32) as u32);
		if ((v94 == v96)) {
			v100 = (((v49.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v102 = v51.wrapping_sub(((v100 as u64)));
			v107 = v102;
			break 'b3;
		} else {
			v104 = (((v93 as u64)) as *const u32).read_unaligned();
			if ((v104 == 0u32)) {
				v107 = 0u64;
				break 'b3;
			} else {
				v113 = v49.wrapping_add(8u64);
				v114 = (((v113 as u64)) as *const u32).read_unaligned();
				if ((v114 == v96)) {
					v118 = (((v49.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v120 = v53.wrapping_sub(((v118 as u64)));
					v107 = v120;
					break 'b3;
				} else {
					v122 = (((v113 as u64)) as *const u32).read_unaligned();
					if ((v122 == 0u32)) {
						v107 = 0u64;
						break 'b3;
					} else {
						v126 = v49.wrapping_add(16u64);
						v127 = (((v126 as u64)) as *const u32).read_unaligned();
						if ((v127 == v96)) {
							v131 = (((v49.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
							v133 = v55.wrapping_sub(((v131 as u64)));
							v107 = v133;
							break 'b3;
						} else {
							v135 = (((v126 as u64)) as *const u32).read_unaligned();
							if ((v135 == 0u32)) {
								v107 = 0u64;
								break 'b3;
							} else {
								v139 = v49.wrapping_add(24u64);
								v140 = (((v139 as u64)) as *const u32).read_unaligned();
								if ((v140 == v96)) {
									v144 = (((v49.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
									v146 = v57.wrapping_sub(((v144 as u64)));
									v107 = v146;
									break 'b3;
								} else {
									v148 = (((v139 as u64)) as *const u32).read_unaligned();
									if ((v148 == 0u32)) {
										v107 = 0u64;
										break 'b3;
									} else {
										v152 = v49.wrapping_add(32u64);
										v153 = (((v152 as u64)) as *const u32).read_unaligned();
										if ((v153 == v96)) {
											v157 = (((v49.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
											v159 = v59.wrapping_sub(((v157 as u64)));
											v107 = v159;
											break 'b3;
										} else {
											v161 = (((v152 as u64)) as *const u32).read_unaligned();
											if ((v161 == 0u32)) {
												v107 = 0u64;
												break 'b3;
											} else {
												v165 = v49.wrapping_add(40u64);
												v166 = (((v165 as u64)) as *const u32).read_unaligned();
												if ((v166 == v96)) {
													v170 = (((v49.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
													v172 = v61.wrapping_sub(((v170 as u64)));
													v107 = v172;
													break 'b3;
												} else {
													v174 = (((v165 as u64)) as *const u32).read_unaligned();
													if ((v174 == 0u32)) {
														v107 = 0u64;
														break 'b3;
													} else {
														v178 = v49.wrapping_add(48u64);
														v179 = (((v178 as u64)) as *const u32).read_unaligned();
														if ((v179 == v96)) {
															v183 = (((v49.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
															v185 = v63.wrapping_sub(((v183 as u64)));
															v107 = v185;
															break 'b3;
														} else {
															v187 = (((v178 as u64)) as *const u32).read_unaligned();
															if ((v187 == 0u32)) {
																v107 = 0u64;
																break 'b3;
															} else {
																v191 = v49.wrapping_add(56u64);
																v192 = (((v191 as u64)) as *const u32).read_unaligned();
																if ((v192 == v96)) {
																	v196 = (((v49.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																	v198 = v65.wrapping_sub(((v196 as u64)));
																	v107 = v198;
																	break 'b3;
																} else {
																	v200 = (((v191 as u64)) as *const u32).read_unaligned();
																	if ((v200 == 0u32)) {
																		v107 = 0u64;
																		break 'b3;
																	} else {
																		v204 = v49.wrapping_add(64u64);
																		v205 = (((v204 as u64)) as *const u32).read_unaligned();
																		if ((v205 == v96)) {
																			v209 = (((v49.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
																			v211 = v67.wrapping_sub(((v209 as u64)));
																			v107 = v211;
																			break 'b3;
																		} else {
																			v213 = (((v204 as u64)) as *const u32).read_unaligned();
																			if ((v213 == 0u32)) {
																				v107 = 0u64;
																				break 'b3;
																			} else {
																				v217 = v49.wrapping_add(72u64);
																				v218 = (((v217 as u64)) as *const u32).read_unaligned();
																				if ((v218 == v96)) {
																					v222 = (((v49.wrapping_add(76u64) as u64)) as *const u32).read_unaligned();
																					v224 = v69.wrapping_sub(((v222 as u64)));
																					v107 = v224;
																					break 'b3;
																				} else {
																					v226 = (((v217 as u64)) as *const u32).read_unaligned();
																					if ((v226 == 0u32)) {
																						v107 = 0u64;
																						break 'b3;
																					} else {
																						v230 = v49.wrapping_add(80u64);
																						v231 = (((v230 as u64)) as *const u32).read_unaligned();
																						if ((v231 == v96)) {
																							v235 = (((v49.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
																							v237 = v71.wrapping_sub(((v235 as u64)));
																							v107 = v237;
																							break 'b3;
																						} else {
																							v239 = (((v230 as u64)) as *const u32).read_unaligned();
																							if ((v239 == 0u32)) {
																								v107 = 0u64;
																								break 'b3;
																							} else {
																								v243 = v49.wrapping_add(88u64);
																								v244 = (((v243 as u64)) as *const u32).read_unaligned();
																								if ((v244 == v96)) {
																									v248 = (((v49.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
																									v250 = v73.wrapping_sub(((v248 as u64)));
																									v107 = v250;
																									break 'b3;
																								} else {
																									v252 = (((v243 as u64)) as *const u32).read_unaligned();
																									if ((v252 == 0u32)) {
																										v107 = 0u64;
																										break 'b3;
																									} else {
																										v256 = v49.wrapping_add(96u64);
																										v257 = (((v256 as u64)) as *const u32).read_unaligned();
																										if ((v257 == v96)) {
																											v261 = (((v49.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
																											v263 = v75.wrapping_sub(((v261 as u64)));
																											v107 = v263;
																											break 'b3;
																										} else {
																											v265 = (((v256 as u64)) as *const u32).read_unaligned();
																											if ((v265 == 0u32)) {
																												v107 = 0u64;
																												break 'b3;
																											} else {
																												v269 = v49.wrapping_add(104u64);
																												v270 = (((v269 as u64)) as *const u32).read_unaligned();
																												if ((v270 == v96)) {
																													v274 = (((v49.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
																													v276 = v77.wrapping_sub(((v274 as u64)));
																													v107 = v276;
																													break 'b3;
																												} else {
																													v278 = (((v269 as u64)) as *const u32).read_unaligned();
																													if ((v278 == 0u32)) {
																														v107 = 0u64;
																														break 'b3;
																													} else {
																														v282 = v49.wrapping_add(112u64);
																														v283 = (((v282 as u64)) as *const u32).read_unaligned();
																														if ((v283 == v96)) {
																															v287 = (((v49.wrapping_add(116u64) as u64)) as *const u32).read_unaligned();
																															v289 = v79.wrapping_sub(((v287 as u64)));
																															v107 = v289;
																															break 'b3;
																														} else {
																															v291 = (((v282 as u64)) as *const u32).read_unaligned();
																															if ((v291 == 0u32)) {
																																v107 = 0u64;
																																break 'b3;
																															} else {
																																v295 = v49.wrapping_add(120u64);
																																v296 = (((v295 as u64)) as *const u32).read_unaligned();
																																if ((v296 == v96)) {
																																	v300 = (((v49.wrapping_add(124u64) as u64)) as *const u32).read_unaligned();
																																	v302 = v81.wrapping_sub(((v300 as u64)));
																																	v107 = v302;
																																	break 'b3;
																																} else {
																																	v304 = (((v295 as u64)) as *const u32).read_unaligned();
																																	if ((v304 == 0u32)) {
																																		v107 = 0u64;
																																		break 'b3;
																																	} else {
																																		v308 = v49.wrapping_add(128u64);
																																		v309 = (((v308 as u64)) as *const u32).read_unaligned();
																																		if ((v309 == v96)) {
																																			v313 = (((v49.wrapping_add(132u64) as u64)) as *const u32).read_unaligned();
																																			v315 = v83.wrapping_sub(((v313 as u64)));
																																			v107 = v315;
																																			break 'b3;
																																		} else {
																																			v317 = (((v308 as u64)) as *const u32).read_unaligned();
																																			if ((v317 == 0u32)) {
																																				v107 = 0u64;
																																				break 'b3;
																																			} else {
																																				v321 = v49.wrapping_add(136u64);
																																				v322 = (((v321 as u64)) as *const u32).read_unaligned();
																																				if ((v322 == v96)) {
																																					v326 = (((v49.wrapping_add(140u64) as u64)) as *const u32).read_unaligned();
																																					v328 = v85.wrapping_sub(((v326 as u64)));
																																					v107 = v328;
																																					break 'b3;
																																				} else {
																																					v330 = (((v321 as u64)) as *const u32).read_unaligned();
																																					if ((v330 == 0u32)) {
																																						v107 = 0u64;
																																						break 'b3;
																																					} else {
																																						v334 = v49.wrapping_add(144u64);
																																						v335 = (((v334 as u64)) as *const u32).read_unaligned();
																																						if ((v335 == v96)) {
																																							v339 = (((v49.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
																																							v341 = v87.wrapping_sub(((v339 as u64)));
																																							v107 = v341;
																																							break 'b3;
																																						} else {
																																							v343 = (((v334 as u64)) as *const u32).read_unaligned();
																																							if ((v343 == 0u32)) {
																																								v107 = 0u64;
																																								break 'b3;
																																							} else {
																																								v348 = (((v49.wrapping_add(152u64) as u64)) as *const u32).read_unaligned();
																																								if ((v348 == v96)) {
																																									v352 = (((v49.wrapping_add(156u64) as u64)) as *const u32).read_unaligned();
																																									v354 = v89.wrapping_sub(((v352 as u64)));
																																									v107 = v354;
																																									break 'b3;
																																								} else {
																																									v107 = 0u64;
																																									break 'b3;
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
	return v107.wrapping_add(((((v92 as u32)) as u64)));
}

/// `layer_of`, called.
pub(super) unsafe extern "C" fn ifb83bfaadca1cf06(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u64) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v39: R<4>;
	let mut v40: u64;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<4>;
	let mut v78: R<4>;
	let mut v79: R<4>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v113: R<4>;
	let mut v115: R<4>;
	let mut v117: R<4>;
	let mut v119: R<4>;
	let mut v121: R<4>;
	let mut v123: R<4>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<4>;
	let mut v132: R<4>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<4>;
	let mut v141: R<4>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<4>;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v157: R<4>;
	let mut v158: R<4>;
	let mut v159: R<4>;
	'b3: {
		v16 = k;
		v20 = R([vdupq_n_u32(0); 2]);
		v39 = if29bf7ac1a461212(cx, fp.wrapping_add(11264), v16[0], v16[1], a0, a1[0], a1[1]);
		v40 = i8de33ad058794304(cx, fp.wrapping_add(11264), v16[0], v16[1], a0);
		v42 = lda_u32(add64(v39, splat64(328u64 as u64)), v16);
		v44 = ceq_r(v42, splat(810440018u32 as u32));
		v45 = and_r(v16, v44);
		v46 = any(&v45);
		if v46 {
			v49 = lda_u32(add64(v39, splat64(64u64 as u64)), v45);
			v50 = ceq_r(v49, splat(809911634u32 as u32));
			v51 = v50;
			v52 = and_r(v45, v51);
			v54 = lda_u32(add64(v39, splat64(68u64 as u64)), v52);
			v57 = and_r(v50, cgt_r(v54, splat(0u32 as u32)));
			v58 = and_r(v45, v57);
			v59 = bic_r(v45, v57);
			v61 = lda_u32(add64(v39, splat64(72u64 as u64)), v58);
			v62 = bsl_r(v59, splat(4294967295u32 as u32), v61);
			v63 = i283b8f60283a49a8(cx, fp.wrapping_add(11264), v45[0], v45[1], a0, v62[0], v62[1]);
			v65 = lda_u32(add64(v39, splat64(336u64 as u64)), v45);
			v67 = lda_u32(add64(v39, splat64(332u64 as u64)), v45);
			v69 = clt_r(v65, v67);
			v70 = bic_r(v45, v69);
			v72 = add_r(v63, bsl_r(v70, v67, v65));
			v73 = add64(v39, splat64(344u64 as u64));
			v74 = lda_u32(v73, v45);
			v76 = lda_u32(add64(v39, splat64(348u64 as u64)), v45);
			v77 = add64(v73, splat64(48u64 as u64));
			v78 = fla((fp as u64).wrapping_add(8704), 80);
			v79 = add64(splat64(a2 as u64), v78);
			stj_u64(v45, v39, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v45, v39, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v45, v39, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v45, v77, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v45, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(32u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v45, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(40u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v45, v63, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(44u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v45, v72, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(48u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v45, v62, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(52u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v45, v74, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(56u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v45, v76, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(60u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u8(v45, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(64u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v45, splat64(v40 as u64), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(72u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			v108 = v45;
			break 'b3;
		} else {
			v108 = v20;
			break 'b3;
		}
	}
	v109 = bic_r(v16, v108);
	v110 = any(&v109);
	if v110 {
		v113 = lda_u64(add64(v39, splat64(336u64 as u64)), v109);
		v115 = add64(v39, v113);
		v117 = lda_u64(add64(v39, splat64(344u64 as u64)), v109);
		v119 = add64(v39, v117);
		v121 = lda_u64(add64(v39, splat64(352u64 as u64)), v109);
		v123 = add64(v39, v121);
		v125 = lda_u32(add64(v115, splat64(8u64 as u64)), v109);
		v127 = lda_u32(add64(v39, splat64(444u64 as u64)), v109);
		v128 = cne_r(v127, splat(0u32 as u32));
		v129 = v128;
		v130 = and_r(v109, v129);
		v131 = add64(v39, splat64(392u64 as u64));
		v132 = lda_u64(v131, v130);
		v135 = and_r(v128, ne64(v132, splat64(0u64 as u64)));
		v136 = and_r(v109, v135);
		v137 = bic_r(v109, v135);
		v138 = lda_u64(v131, v136);
		v141 = bsl_w(v137, splat64(0u64 as u64), add64(v39, v138));
		v142 = i53756064951ef786(cx, fp.wrapping_add(11264), v109[0], v109[1], v39[0], v39[1], v39[2], v39[3]);
		v144 = lda_u32(add64(v115, splat64(4u64 as u64)), v109);
		v147 = cne_r(and_r(v144, splat(64u32 as u32)), splat(0u32 as u32));
		v148 = and_r(v109, v147);
		v149 = bic_r(v109, v147);
		v151 = lda_u32(add64(v115, splat64(208u64 as u64)), v148);
		v152 = bsl_r(v149, splat(4294967295u32 as u32), v151);
		v153 = add64(v39, splat64(432u64 as u64));
		v154 = lda_u32(v153, v109);
		v156 = lda_u32(add64(v39, splat64(436u64 as u64)), v109);
		v157 = add64(v153, splat64(48u64 as u64));
		v158 = fla((fp as u64).wrapping_add(8704), 80);
		v159 = add64(splat64(a2 as u64), v158);
		stj_u64(v109, v115, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v109, v119, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v109, v123, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v109, v157, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v109, v141, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(32u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v109, v127, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(40u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v109, v125, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(44u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v109, v142, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(48u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v109, v152, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(52u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v109, v154, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(56u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v109, v156, |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(60u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u8(v109, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(64u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v109, splat64(v40 as u64), |j| (((fp as u64).wrapping_add(8704).wrapping_add((a2 as u64)).wrapping_add(72u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		return ;
	} else {
		return ;
	}
}

/// `room_of_room_of_inner`, called.
pub(super) unsafe extern "C" fn ifb96411260aac1aa(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u64, a28: u64, a29: u32, a30_0: uint32x4_t, a30_1: uint32x4_t, a31: u32) {
	let k = R([k_0, k_1]);
	let a30 = R([a30_0, a30_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v8: R<2>;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v56: R<4>;
	let mut v57: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v102: R<2>;
	let mut v99: u32;
	let mut v100: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v106: u32;
	let mut v115: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v116: R<2>;
	let mut v133: R<4>;
	let mut v206: u64;
	let mut v135: u64;
	let mut v205: u64;
	let mut v138: bool;
	let mut v144: u32;
	let mut v141: u64;
	let mut v142: u32;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v167: R<2>;
	let mut v170: R<4>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v178: u32;
	let mut v175: R<2>;
	let mut v180: u64;
	let mut v208: u64;
	let mut v182: R<2>;
	let mut v183: u32;
	let mut v189: u64;
	let mut v190: u64;
	let mut v196: u32;
	v8 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(8704);
	v53 = (fp as u64).wrapping_add(41984);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(25088), v8[0], v8[1], v52.wrapping_sub(v53));
	v56 = fla((fp as u64).wrapping_add(8704), 176);
	v57 = (l64(v56)[first(&v8) & 7] as u64);
	core::ptr::copy((v57 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = i21caf6f2fed31640(cx, fp.wrapping_add(25088), v8[0], v8[1], a29);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i7ae4700ab417ae6a(cx, fp.wrapping_add(25088), v8[0], v8[1], v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v73 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v76 = a29.wrapping_sub(v63);
			v78 = ceq_r(a30, splat(0u32 as u32));
			v79 = and_r(v8, v78);
			v80 = any(&v79);
			if v80 {
				'b8: {
					v82 = a27.wrapping_add(0u64);
					v87 = (((v74.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v88 = (v76 >= v87);
					if v88 {
						v102 = splat(if v88 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v99 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v100 = (v99 != 0u32);
							if v100 {
								v115 = splat(if v100 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v111 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v113 = bsl_r(v79, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v100 { u32::MAX } else { 0 }));
								v115 = v113;
								break 'b13;
							}
						}
						v116 = bsl_r(v79, v115, splat(if v88 { u32::MAX } else { 0 }));
						v102 = v116;
						break 'b8;
					}
				}
				v103 = v102;
				v104 = bic_r(v79, v103);
				v106 = (words2(bsl_r(v104, splat(0u32 as u32), splat(1u32 as u32)))[first(&v79) & 7] as u32);
				(((v82 as u64)) as *mut u32).write_unaligned(v106);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v93 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v94 = (v93 != 0u32);
		if v94 {
			return ;
		} else {
			v120 = (((v67.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v121 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v8[0], v8[1], v52, v120);
			v123 = (((v67.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v124 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v8[0], v8[1], v52, v123);
			v126 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v127 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v8[0], v8[1], v52, v126);
			v129 = (((v67.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v130 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v8[0], v8[1], v52, v129);
			v132 = 0u32;
			'l14: loop {
				'b19: {
					v133 = fla((fp as u64).wrapping_add(22016), 4);
					v206 = (fp as u64).wrapping_add(22016);
					v135 = ((v132 as u64)).wrapping_mul(4u64);
					v205 = v135.wrapping_shl(5u64 as u32);
					{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(22016).wrapping_add((v205 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v8, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(22016).wrapping_add((v205 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v138 = any(&v8);
					if v138 {
						v144 = v132.wrapping_add(1u32);
						if v138 {
							if ((v144 < 9u32)) {
								v132 = v144;
								continue 'l14;
							} else {
								break 'b19;
							}
						} else {
							break 'b19;
						}
					} else {
						break 'b19;
					}
				}
				v141 = (((v124.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v142 = (v141 as u32);
				(v152, v153) = (v8, a30);
				'l22: loop {
					'b27: {
						v154 = any(&v152);
						if v154 {
							v161 = clt_r(v153, splat(v142 as u32));
							v162 = and_r(v152, v161);
							v163 = any(&v162);
							if v163 {
								v167 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v153));
								v170 = ld_u64((0u64.wrapping_add((v124 as u64))) as *const u8, ix_on(v162, v167), 1);
								{ let c0: R<2> = (lo::<2, 4>(v170)); ib06f61f5bc516724(cx, fp.wrapping_add(25088), v162[0], v162[1], v121, c0[0], c0[1], v206) };
								if v163 {
									v175 = add_r(v153, splat(a31 as u32));
									(v152, v153) = (v162, v175);
									continue 'l22;
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						} else {
							break 'b27;
						}
					}
					v157 = (((v127.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
					v158 = (v157 as u32);
					v178 = 0u32;
					'l30: loop {
						'b33: {
							v180 = ((v178 as u64)).wrapping_mul(4u64);
							v208 = v180.wrapping_shl(5u64 as u32);
							v182 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(22016).wrapping_add((v208 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v183 = ie37235c5b47f07a6(cx, fp.wrapping_add(25088), v8[0], v8[1], v182[0], v182[1], a30[0], a30[1], a31, a27);
							if v80 {
								v189 = v130.wrapping_add(((320u32.wrapping_add(8u32.wrapping_mul(v178)) as u64)));
								v190 = (v183 as u64);
								(((v189 as u64)) as *mut u64).write_unaligned(v190.wrapping_add(((v158 as u64))));
								break 'b33;
							} else {
								break 'b33;
							}
						}
						if v138 {
							v196 = v178.wrapping_add(1u32);
							if v138 {
								if ((v196 < 9u32)) {
									v178 = v196;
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
				}
			}
		}
	}
}

/// `clif_rows_get`, called.
pub(super) unsafe extern "C" fn ifba6021e176b9b2e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u32) -> R<4> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v10: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v33: u32;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v40: u64;
	let mut v41: R<4>;
	let mut v42: R<2>;
	v1 = k;
	v9 = 0u64;
	v10 = add_r(a1, splat(8u32 as u32));
	v13 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v10), 1);
	v14 = add_r(a1, splat(24u32 as u32));
	v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v14), 1);
	v19 = v17;
	v21 = and_r(v14, splat(((18446744073709551608u64 as u32)) as u32));
	v23 = add_r(v21, mul_r(v19, splat(8u32 as u32)));
	v25 = add_r(v23, splat(a3.wrapping_mul(776u32) as u32));
	(v27, v28, v29) = (v1, v1, splat64(v9 as u64));
	'l1: loop {
		v30 = any(&v27);
		if v30 {
			v32 = iota(cx.lid0 % 32);
			v33 = (words2(v32)[first(&v27) & 7] as u32);
			v35 = ceq_r(v32, splat(v33 as u32));
			v36 = and_r(v27, v35);
			v37 = (words2(v25)[first(&v36) & 7] as u32);
			v38 = (words2(v13)[first(&v36) & 7] as u32);
			v39 = (words2(a2)[first(&v36) & 7] as u32);
			v40 = if5a479f45ff6f6ce(cx, fp.wrapping_add(3072), v36[0], v36[1], a0, v37, v38, v39);
			v41 = bsl_w(v36, splat64(v40 as u64), v29);
			v42 = bic_r(v27, v36);
			(v27, v28, v29) = (v42, v36, v41);
			continue 'l1;
		} else {
			return v29;
		}
	}
}

/// `merge_places_items`'s chunk of every lane.
pub(super) unsafe fn ifbfdcf274f2df1f1(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	ie54deca66701616d(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `enc_join`, called.
pub(super) unsafe extern "C" fn ifc0115045953b0e8(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u32) {
	let k = R([k_0, k_1]);
	let mut v4: R<2>;
	let mut v35: u64;
	let mut v37: u32;
	let mut v39: u32;
	let mut v41: u32;
	let mut v42: i64;
	let mut v43: u64;
	let mut v44: u64;
	let mut v45: u64;
	let mut v46: u64;
	let mut v47: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u64;
	let mut v57: u64;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u32;
	let mut v65: i64;
	let mut v66: i64;
	let mut v67: i64;
	let mut v68: bool;
	let mut v75: i64;
	let mut v76: i64;
	let mut v77: u64;
	let mut v78: u32;
	let mut v79: i64;
	let mut v80: bool;
	let mut v70: u32;
	let mut v72: u32;
	let mut v81: bool;
	let mut v87: u32;
	let mut v187: i64;
	let mut v185: i64;
	let mut v90: i64;
	let mut v94: i64;
	let mut v95: u64;
	let mut v99: u64;
	let mut v101: u64;
	let mut v105: i64;
	let mut v107: u64;
	let mut v111: u64;
	let mut v113: u64;
	let mut v117: i64;
	let mut v122: u32;
	let mut v135: i64;
	let mut v194: i64;
	let mut v191: i64;
	let mut v192: i64;
	let mut v204: u64;
	let mut v205: u64;
	let mut v206: u64;
	let mut v210: u64;
	let mut v211: u64;
	let mut v212: i64;
	let mut v216: u64;
	let mut v217: u64;
	let mut v218: u64;
	let mut v222: u64;
	let mut v223: u64;
	let mut v224: i64;
	let mut v252: u64;
	let mut v140: i64;
	let mut v256: u32;
	let mut v145: i64;
	let mut v146: u64;
	let mut v147: u64;
	let mut v151: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v158: u64;
	let mut v161: u64;
	let mut v166: u64;
	let mut v172: bool;
	let mut v170: bool;
	let mut v173: bool;
	let mut v175: u32;
	'b4: {
		v4 = k;
		v35 = (((a0.wrapping_add(248u64) as u64)) as *const u64).read_unaligned();
		v37 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v41 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v42 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		v43 = (fp as u64).wrapping_add(13056);
		v44 = v43.wrapping_add(40u64);
		v45 = (!0u64);
		v46 = (fp as u64).wrapping_add(22016);
		v47 = v46.wrapping_add(0u64);
		(((v47 as u64)) as *mut u64).write_unaligned(v45);
		v49 = v46.wrapping_add(8u64);
		(((v49 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v51 = (fp as u64).wrapping_add(15872);
		core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 16);
		v54 = v43.wrapping_add(56u64);
		(((v47 as u64)) as *mut u64).write_unaligned(0u64);
		(((v49 as u64)) as *mut i64).write_unaligned(v42);
		v57 = (fp as u64).wrapping_add(16384);
		core::ptr::copy((v46 as u64) as *const u8, (v54 as u64) as *mut u8, 16);
		if ((0u32 < v37)) {
			(v62, v63, v64, v65, v66, v67, v68) = (0u32, 0u64, 0u32, (9223372036854775807i64 as i64), v42, v42, false);
			'l3: loop {
				'b9: {
					v70 = v39.wrapping_add(v62.wrapping_mul(v41));
					v72 = v37.wrapping_sub(v62.wrapping_mul(128u32));
					if ((128u32 < v72)) {
						v87 = 128u32;
						break 'b9;
					} else {
						v87 = v72;
						break 'b9;
					}
				}
				'b15: {
					v90 = (((v35.wrapping_add(((v70 as u64))) as u64)) as *const i64).read_unaligned();
					v94 = (((v35.wrapping_add(((v70.wrapping_add(8u32) as u64))) as u64)) as *const i64).read_unaligned();
					v95 = (fp as u64).wrapping_add(18432);
					v99 = (((v35.wrapping_add(((v70.wrapping_add(16u32) as u64))) as u64)) as *const u64).read_unaligned();
					(((v95 as u64)) as *mut u64).write_unaligned(v99);
					v101 = (fp as u64).wrapping_add(18440);
					v105 = (((v35.wrapping_add(((v70.wrapping_add(24u32) as u64))) as u64)) as *const i64).read_unaligned();
					(((v101 as u64)) as *mut i64).write_unaligned(v105);
					v107 = (fp as u64).wrapping_add(18944);
					v111 = (((v35.wrapping_add(((v70.wrapping_add(32u32) as u64))) as u64)) as *const u64).read_unaligned();
					(((v107 as u64)) as *mut u64).write_unaligned(v111);
					v113 = (fp as u64).wrapping_add(18952);
					v117 = (((v35.wrapping_add(((v70.wrapping_add(40u32) as u64))) as u64)) as *const i64).read_unaligned();
					(((v113 as u64)) as *mut i64).write_unaligned(v117);
					v122 = (((v35.wrapping_add(((v70.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
					(((v35.wrapping_add(((v70.wrapping_add(48u32) as u64))) as u64)) as *mut u64).write_unaligned(v63);
					(((v35.wrapping_add(((v70.wrapping_add(60u32) as u64))) as u64)) as *mut u32).write_unaligned(v64);
					if ((v90 < v65)) {
						v135 = v90;
						break 'b15;
					} else {
						v135 = v65;
						break 'b15;
					}
				}
				'b21: {
					if ((v94 > v66)) {
						v140 = v94;
						break 'b21;
					} else {
						v140 = v66;
						break 'b21;
					}
				}
				'b25: {
					if ((v90 > v67)) {
						v145 = v90;
						break 'b25;
					} else {
						v145 = v67;
						break 'b25;
					}
				}
				'b28: {
					v146 = (fp as u64).wrapping_add(19712);
					v147 = (fp as u64).wrapping_add(23040);
					i5a25d3183665e808(cx, fp.wrapping_add(21504), v4[0], v4[1], v44, v95, v146.wrapping_sub(v147));
					core::ptr::copy((v146 as u64) as *const u8, (v44 as u64) as *mut u8, 16);
					v151 = (fp as u64).wrapping_add(20224);
					i4c3f045725bc170c(cx, fp.wrapping_add(21504), v4[0], v4[1], v54, v107, v151.wrapping_sub(v147));
					core::ptr::copy((v151 as u64) as *const u8, (v54 as u64) as *mut u8, 16);
					v156 = v64.wrapping_add(((v122 & 65535u32)));
					v157 = (v87 as u64);
					v158 = (v94 as u64);
					v161 = (v158.wrapping_sub(((v90 as u64))).leading_zeros() as u64);
					v166 = v63.wrapping_add(v157.wrapping_mul(((64u32.wrapping_sub(((v161 as u32))) as u64))));
					if v68 {
						v172 = v68;
						break 'b28;
					} else {
						v170 = (v122.wrapping_shr(16u32 as u32) != 0u32);
						v172 = v170;
						break 'b28;
					}
				}
				v173 = any(&v4);
				if v173 {
					v175 = v62.wrapping_add(1u32);
					if v173 {
						if ((v175.wrapping_mul(128u32) < v37)) {
							(v62, v63, v64, v65, v66, v67, v68) = (v175, v166, v156, v135, v140, v145, v172);
							continue 'l3;
						} else {
							(v75, v76, v77, v78, v79, v80) = (v135, v140, v166, v156, v145, v172);
							break 'b4;
						}
					} else {
						(v75, v76, v77, v78, v79, v80) = (v135, v140, v166, v156, v145, v172);
						break 'b4;
					}
				} else {
					(v75, v76, v77, v78, v79, v80) = (v135, v140, v166, v156, v145, v172);
					break 'b4;
				}
			}
		} else {
			(v75, v76, v77, v78, v79, v80) = ((9223372036854775807i64 as i64), v42, 0u64, 0u32, v42, false);
			break 'b4;
		}
	}
	'b10: {
		v81 = (v37 == 0u32);
		if v81 {
			v187 = (0i64 as i64);
			break 'b10;
		} else {
			v185 = id7fcd2e5811c9912(cx, fp.wrapping_add(21504), v4[0], v4[1], a0, a1, 0u32);
			v187 = v185;
			break 'b10;
		}
	}
	'b16: {
		if v81 {
			v194 = (0i64 as i64);
			break 'b16;
		} else {
			v191 = id7fcd2e5811c9912(cx, fp.wrapping_add(21504), v4[0], v4[1], a0, a1, v37.wrapping_sub(1u32));
			v192 = ic6d7eb114028e5c5(cx, fp.wrapping_add(21504), v4[0], v4[1], v187, v191, v37);
			v194 = v192;
			break 'b16;
		}
	}
	'b22: {
		(((v35.wrapping_add(((a2 as u64))) as u64)) as *mut i64).write_unaligned(v75);
		(((v35.wrapping_add(((a2.wrapping_add(8u32) as u64))) as u64)) as *mut i64).write_unaligned(v76);
		v204 = v35.wrapping_add(((a2.wrapping_add(16u32) as u64)));
		v205 = (fp as u64).wrapping_add(13096);
		v206 = (((v205 as u64)) as *const u64).read_unaligned();
		(((v204 as u64)) as *mut u64).write_unaligned(v206);
		v210 = v35.wrapping_add(((a2.wrapping_add(24u32) as u64)));
		v211 = (fp as u64).wrapping_add(13104);
		v212 = (((v211 as u64)) as *const i64).read_unaligned();
		(((v210 as u64)) as *mut i64).write_unaligned(v212);
		v216 = v35.wrapping_add(((a2.wrapping_add(32u32) as u64)));
		v217 = (fp as u64).wrapping_add(13112);
		v218 = (((v217 as u64)) as *const u64).read_unaligned();
		(((v216 as u64)) as *mut u64).write_unaligned(v218);
		v222 = v35.wrapping_add(((a2.wrapping_add(40u32) as u64)));
		v223 = (fp as u64).wrapping_add(13120);
		v224 = (((v223 as u64)) as *const i64).read_unaligned();
		(((v222 as u64)) as *mut i64).write_unaligned(v224);
		(((v35.wrapping_add(((a2.wrapping_add(48u32) as u64))) as u64)) as *mut u64).write_unaligned(v77);
		(((v35.wrapping_add(((a2.wrapping_add(56u32) as u64))) as u64)) as *mut u32).write_unaligned(v78);
		(((v35.wrapping_add(((a2.wrapping_add(60u32) as u64))) as u64)) as *mut u32).write_unaligned(v37);
		(((v35.wrapping_add(((a2.wrapping_add(64u32) as u64))) as u64)) as *mut i64).write_unaligned(v79);
		(((v35.wrapping_add(((a2.wrapping_add(72u32) as u64))) as u64)) as *mut i64).write_unaligned(v187);
		(((v35.wrapping_add(((a2.wrapping_add(80u32) as u64))) as u64)) as *mut i64).write_unaligned(v194);
		v252 = v35.wrapping_add(((a2.wrapping_add(88u32) as u64)));
		if v80 {
			v256 = 1u32;
			break 'b22;
		} else {
			v256 = 0u32;
			break 'b22;
		}
	}
	(((v252 as u64)) as *mut u32).write_unaligned(v256);
	return ;
}

/// `clif_f16_end_of`, called.
#[inline]
pub(super) unsafe extern "C" fn ifc1e12c005430b44(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v5: u32;
	let mut v6: u32;
	v0 = k;
	v5 = ie8e33101c0a96f8d(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3);
	v6 = ifdfb37873c6ce703(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3, v5);
	return v6;
}

/// `clif_f16_get`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn ifc413ca3544a6afd(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u64 {
	let k = R([k_0, k_1]);
	let mut v4: R<2>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v18: u64;
	let mut v25: u64;
	let mut v23: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v33: u64;
	let mut v36: u64;
	'b3: {
		v4 = k;
		v12 = i714a28c407b99ab6(cx, fp.wrapping_add(3072), v4[0], v4[1], a0, a1, a2, a3);
		v13 = 1u32.wrapping_add(a3);
		v15 = i9a43700f62befa2c(cx, fp.wrapping_add(3072), v4[0], v4[1], a0, a1, a2, v13, a4.wrapping_shr(10u32 as u32));
		if ((v12 >= 8u32)) {
			v18 = (!0u64);
			v25 = v18;
			break 'b3;
		} else {
			v23 = 1u64.wrapping_shl(((v12.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v25 = v23;
			break 'b3;
		}
	}
	'b6: {
		v28 = ia8e0026196548ce1(cx, fp.wrapping_add(5120), v4[0], v4[1], a0, v15, (((a4 & 1023u32)).wrapping_mul(v12)), 8u32);
		v29 = (v28 & v25);
		if ((v29 == v25)) {
			v33 = ifaefbe2eb6e9bcf6(cx, fp.wrapping_add(3072), v4[0], v4[1], a0, a1, a2, a3.wrapping_add(1u32), a4);
			v36 = v33;
			break 'b6;
		} else {
			v36 = v29;
			break 'b6;
		}
	}
	return v36;
}


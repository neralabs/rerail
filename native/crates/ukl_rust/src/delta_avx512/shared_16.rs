//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `ukl_tg_reduce64`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i35938c68ab343c7f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u32, a1: R<2>, a2: R<1>, a3: u32, a4: u64) -> R<2> {
	let mut v3: R<1>;
	let mut v11: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u32;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v21: R<1>;
	let mut v22: u32;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v37: bool;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v56: u32;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v70: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v72: R<1>;
	let mut v75: R<2>;
	let mut v78: R<1>;
	let mut v81: R<2>;
	let mut v89: u32;
	let mut v91: u64;
	let mut v93: u32;
	let mut v95: u64;
	let mut v98: u64;
	let mut v99: u32;
	let mut v115: u64;
	let mut v100: u32;
	let mut v105: u32;
	let mut v107: u64;
	let mut v111: u32;
	let mut v113: u64;
	let mut v120: u64;
	let mut v127: u64;
	let mut v122: i64;
	let mut v124: bool;
	let mut v135: u32;
	v3 = k;
	v11 = 0u64;
	v15 = and_r(a2, splat(15));
	v16 = R([{ let r = 0usize; vshlq_u32(a2.0[r], vdupq_n_s32(-4)) }]);
	v17 = a3.checked_div(16u32).unwrap_or(0);
	(v19, v20) = (a1, 1u32);
	'l1: loop {
		'b4: {
			v21 = lo::<1, 2>(v19);
			v22 = (v20 & 15u32);
			v23 = { let (_d, _v, _k) = ((v22) as u32, v21, v3); match _d { 1 => and_r(R([{ let r = 0usize; vshuf_xor1_u32(_k.0[r]) }]), R([{ let r = 0usize; vshuf_xor1_u32(_v.0[r]) }])), 2 => and_r(R([{ let r = 0usize; vshuf_xor2_u32(_k.0[r]) }]), R([{ let r = 0usize; vshuf_xor2_u32(_v.0[r]) }])), 4 => and_r(R([{ let r = 0usize; vshuf_xor4_u32(_k.0[r]) }]), R([{ let r = 0usize; vshuf_xor4_u32(_v.0[r]) }])), 8 => and_r(R([{ let r = 0usize; vshuf_xor8_u32(_k.0[r]) }]), R([{ let r = 0usize; vshuf_xor8_u32(_v.0[r]) }])), _ => { let v = words1(_v); let b = bits(&_k); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = { let s = ((j as u32 ^ _d) as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; j += 1; } _o }) } } };
			v26 = { let (_d, _v, _k) = ((v22) as u32, (lo::<1, 2>(shr64(v19, (32u64 as u32) % 64))), v3); match _d { 1 => and_r(R([{ let r = 0usize; vshuf_xor1_u32(_k.0[r]) }]), R([{ let r = 0usize; vshuf_xor1_u32(_v.0[r]) }])), 2 => and_r(R([{ let r = 0usize; vshuf_xor2_u32(_k.0[r]) }]), R([{ let r = 0usize; vshuf_xor2_u32(_v.0[r]) }])), 4 => and_r(R([{ let r = 0usize; vshuf_xor4_u32(_k.0[r]) }]), R([{ let r = 0usize; vshuf_xor4_u32(_v.0[r]) }])), 8 => and_r(R([{ let r = 0usize; vshuf_xor8_u32(_k.0[r]) }]), R([{ let r = 0usize; vshuf_xor8_u32(_v.0[r]) }])), _ => { let v = words1(_v); let b = bits(&_k); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = { let s = ((j as u32 ^ _d) as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; j += 1; } _o }) } } };
			v28 = shl64(cat_w(v26, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
			v30 = orr_r(v28, cat_w(v23, R([vdupq_n_u32(0); 1])));
			v31 = (a0 == 0u32);
			if v31 {
				v35 = add64(v19, v30);
				v39 = v35;
				break 'b4;
			} else {
				v37 = any(&v3);
				if v37 {
					v42 = v19;
					v44 = lt64s(v42, v30);
					if ((a0 == 1u32)) {
						v48 = v44;
						v49 = bic_r(v3, v48);
						v50 = bsl_w(v49, v30, v19);
						v39 = v50;
						break 'b4;
					} else {
						v52 = v44;
						v53 = bic_r(v3, v52);
						v54 = bsl_w(v53, v19, v30);
						v39 = v54;
						break 'b4;
					}
				} else {
					v39 = splat64(v11 as u64);
					break 'b4;
				}
			}
		}
		'b13: {
			v40 = any(&v3);
			if v40 {
				v56 = v20.wrapping_shl(1u32 as u32);
				if v40 {
					if ((v56 < 16u32)) {
						(v19, v20) = (v39, v56);
						continue 'l1;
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
		'b18: {
			if ((v17 <= 1u32)) {
				v70 = v39;
				break 'b18;
			} else {
				'b21: {
					v66 = ceq_r(v15, splat(0u32 as u32));
					v67 = and_r(v3, v66);
					v68 = any(&v67);
					if v68 {
						v72 = mul_r(splat(2u32 as u32), v16);
						v75 = add64(splat64(a4 as u64), mul64(cat_w(v72, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
						{ let (v, ix, km): (R<1>, R<1>, R<1>) = ((lo::<1, 2>(v39)), v72, v67); for r in 0..1 { scatter_u32((0u64.wrapping_add((a4 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
						v78 = add_r(v72, splat(1u32 as u32));
						v81 = add64(splat64(a4 as u64), mul64(cat_w(v78, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
						{ let (v, ix, km): (R<1>, R<1>, R<1>) = ((lo::<1, 2>(shr64(v39, (32u64 as u32) % 64))), v78, v67); for r in 0..1 { scatter_u32((0u64.wrapping_add((a4 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
						break 'b21;
					} else {
						break 'b21;
					}
				}
				'b25: {
					v89 = (((a4.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v91 = ((v89 as u64)).wrapping_shl(32u64 as u32);
					v93 = (((a4.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v95 = (v91 | ((v93 as u64)));
					if ((1u32 < v17)) {
						(v98, v99) = (v95, 1u32);
						'l24: loop {
							'b28: {
								v100 = 2u32.wrapping_mul(v99);
								v105 = (((a4.wrapping_add((((v100.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								v107 = ((v105 as u64)).wrapping_shl(32u64 as u32);
								v111 = (((a4.wrapping_add((((v100 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								v113 = (v107 | ((v111 as u64)));
								if v31 {
									v120 = v98.wrapping_add(v113);
									v127 = v120;
									break 'b28;
								} else {
									v122 = (v98 as i64);
									v124 = (v122 < ((v113 as i64)));
									if ((a0 == 1u32)) {
										if v124 {
											v127 = v98;
											break 'b28;
										} else {
											v127 = v113;
											break 'b28;
										}
									} else {
										if v124 {
											v127 = v113;
											break 'b28;
										} else {
											v127 = v98;
											break 'b28;
										}
									}
								}
							}
							if v40 {
								v135 = v99.wrapping_add(1u32);
								if v40 {
									if ((v135 < v17)) {
										(v98, v99) = (v127, v135);
										continue 'l24;
									} else {
										v115 = v127;
										break 'b25;
									}
								} else {
									v115 = v127;
									break 'b25;
								}
							} else {
								v115 = v127;
								break 'b25;
							}
						}
					} else {
						v115 = v95;
						break 'b25;
					}
				}
				v70 = splat64(v115 as u64);
				break 'b18;
			}
		}
		return v70;
	}
}

/// `consolidate_places`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i35a4408b85bd4cfc(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i4d8b1052382a2491(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `ix_entry`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i35b49719782add1d(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v14: R<2>;
	let mut v17: R<1>;
	let mut v21: R<1>;
	v2 = k;
	v10 = lda_u32_o(add64(a1, splat64(20u64 as u64)), v2);
	v11 = add_r(v10, splat(112u32 as u32));
	v14 = cat_w(and_r(v11, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
	v17 = lda_u32_o(add64(a0, cat_w(v11, R([vdupq_n_u32(0); 1]))), v2);
	v21 = lo::<1, 2>(add64(v14, mul64(sx64(v17), splat64((8i64 as i64) as u64))));
	return add_r(v21, mul_r(a2, splat(120u32 as u32)));
}

/// `probe_cmp_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i35bef18e0c0e1cfb(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v10: u32;
	let mut v12: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	v0 = k;
	v7 = a0.wrapping_add(184u64);
	v8 = (((v7 as u64)) as *const u64).read_unaligned();
	v10 = (((a0.wrapping_add(340u64) as u64)) as *const u32).read_unaligned();
	v12 = add_r(splat(v10 as u32), mul_r(splat(4u32 as u32), a1));
	v15 = ldg_u32_o((0u64.wrapping_add((v8 as u64))) as *const u8, ix_on(v0, v12), 1);
	v16 = ifb616dce69cdc660(cx, fp.wrapping_add(1536), v0, a0, v7, v15, a2);
	return v16;
}

/// `sk_remove`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i35c2569b4bad95af(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v9: R<1>;
	let mut v24: u64;
	let mut v30: u64;
	let mut v28: u64;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<2>;
	let mut v67: R<1>;
	let mut v46: R<1>;
	let mut v47: i64;
	let mut v50: u64;
	let mut v53: u64;
	let mut v54: u64;
	let mut v72: u64;
	let mut v77: u64;
	let mut v80: R<2>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: u64;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: u64;
	let mut v114: R<2>;
	let mut v115: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v215: R<1>;
	let mut v125: u32;
	let mut v126: u64;
	let mut v134: u32;
	let mut v152: u64;
	let mut v153: u64;
	let mut v142: R<1>;
	let mut v143: u32;
	let mut v144: u64;
	let mut v147: u64;
	let mut v149: i64;
	let mut v163: bool;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v166: i64;
	let mut v168: u64;
	let mut v170: u32;
	let mut v172: u64;
	let mut v205: u32;
	let mut v180: u32;
	let mut v208: u64;
	let mut v209: u64;
	let mut v175: u64;
	let mut v176: u32;
	let mut v181: u32;
	let mut v182: u64;
	let mut v184: u64;
	let mut v185: u8;
	let mut v177: u64;
	let mut v178: u32;
	'b3: {
		v9 = k;
		v24 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((a2 < v24)) {
			v30 = a2;
			break 'b3;
		} else {
			v28 = (((a0 as u64)) as *const u64).read_unaligned();
			v30 = v28;
			break 'b3;
		}
	}
	if ((v30 == 0u64)) {
		return ;
	} else {
		v35 = i2c64bfe8a08053a5(cx, fp.wrapping_add(4096), v9, 0u64, 0u32, a1);
		v37 = lo::<1, 2>(shr64(v35, (56u64 as u32) % 64));
		v39 = orr_r(shl64(v35, (8u64 as u32) % 64), splat64(128u64 as u64));
		(v41, v42, v43) = (v9, v39, splat(0u32 as u32));
		'l6: loop {
			'b11: {
				v44 = any(&v41);
				if v44 {
					v59 = eq64(and_r(v42, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
					v60 = and_r(v41, v59);
					v61 = any(&v60);
					if v61 {
						v65 = bsl_w(v60, shl64(v42, (1u64 as u32) % 64), v42);
						v67 = bsl_r(v60, add_r(v43, splat(1u32 as u32)), v43);
						(v41, v42, v43) = (v60, v65, v67);
						continue 'l6;
					} else {
						break 'b11;
					}
				} else {
					break 'b11;
				}
			}
			v46 = add_r(v43, splat(1u32 as u32));
			v47 = (v30 as i64);
			i93be5f3166631d70(cx, fp.wrapping_add(3072), v9, a0, v35, v47.wrapping_neg());
			v50 = (((a0 as u64)) as *const u64).read_unaligned();
			(((a0 as u64)) as *mut u64).write_unaligned(v50.wrapping_sub(v30));
			v53 = a0.wrapping_add(8u64);
			v54 = (((v53 as u64)) as *const u64).read_unaligned();
			if ((v54 == 2u64)) {
				i697e1e0cfb53ffb3(cx, fp.wrapping_add(3072), v9, a0, a1, v30);
				return ;
			} else {
				v72 = (((v53 as u64)) as *const u64).read_unaligned();
				if ((v72 == 1u64)) {
					i30e147bda19cd169(cx, fp.wrapping_add(3072), v9, a0, a1, v30);
					return ;
				} else {
					v77 = (((v53 as u64)) as *const u64).read_unaligned();
					if ((v77 == 0u64)) {
						v80 = ibe07842d751779da(cx, fp.wrapping_add(3072), v9, a0, a1, v47);
						v82 = ne64(v80, splat64((0i64 as i64) as u64));
						v83 = and_r(v9, v82);
						v84 = bic_r(v9, v83);
						v85 = any(&v84);
						if v85 {
							'b25: {
								if v85 {
									v125 = 0u32;
									'l24: loop {
										v126 = a0.wrapping_add(80u64);
										(((v126.wrapping_add(((v125 as u64))) as u64)) as *mut u8).write_unaligned(0u8);
										if v85 {
											v134 = v125.wrapping_add(1u32);
											if v85 {
												if ((v134 < 256u32)) {
													v125 = v134;
													continue 'l24;
												} else {
													break 'b25;
												}
											} else {
												break 'b25;
											}
										} else {
											break 'b25;
										}
									}
								} else {
									break 'b25;
								}
							}
							if v85 {
								v152 = a0.wrapping_add(16u64);
								v153 = (((v152 as u64)) as *const u64).read_unaligned();
								if ((0u64 < v153)) {
									(v142, v143) = (v84, 0u32);
									'l36: loop {
										'b39: {
											v144 = a0.wrapping_add(1360u64);
											v147 = v144.wrapping_add((((v143 as u64)).wrapping_mul(16u64)));
											v149 = (((base_on(&v142, (v147.wrapping_add(8u64) as u64)) as u64)) as *const i64).read_unaligned();
											if ((v149 <= (0i64 as i64))) {
												break 'b39;
											} else {
												v163 = any(&v142);
												if v163 {
													'b50: {
														v166 = (((v147.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
														v168 = ia52996a63c6bf5dc(cx, fp.wrapping_add(4096), v142, 0u64, 0u32, ((v166 as u64)));
														v170 = (v168.wrapping_shr(56u64 as u32) as u32);
														v172 = (v168.wrapping_shl(8u64 as u32) | 128u64);
														if v163 {
															if ((((v172 & 9223372036854775808u64)) == 0u64)) {
																(v175, v176) = (v172, 0u32);
																'l53: loop {
																	v177 = v175.wrapping_shl(1u64 as u32);
																	v178 = v176.wrapping_add(1u32);
																	if v163 {
																		if ((((v177 & 9223372036854775808u64)) == 0u64)) {
																			(v175, v176) = (v177, v178);
																			continue 'l53;
																		} else {
																			v180 = v178;
																			break 'b50;
																		}
																	} else {
																		v180 = v178;
																		break 'b50;
																	}
																}
															} else {
																v180 = 0u32;
																break 'b50;
															}
														} else {
															v180 = 0u32;
															break 'b50;
														}
													}
													v181 = v180.wrapping_add(1u32);
													v182 = a0.wrapping_add(80u64);
													v184 = v182.wrapping_add(((v170 as u64)));
													v185 = (((v184 as u64)) as *const u8).read_unaligned();
													if ((v181 > ((v185 as u32)))) {
														(((v184 as u64)) as *mut u8).write_unaligned(((v181 as u8)));
														break 'b39;
													} else {
														break 'b39;
													}
												} else {
													break 'b39;
												}
											}
										}
										v159 = bic_r(v142, v83);
										v160 = any(&v159);
										if v160 {
											v205 = v143.wrapping_add(1u32);
											if v160 {
												v208 = (v205 as u64);
												v209 = (((v152 as u64)) as *const u64).read_unaligned();
												if ((v208 < v209)) {
													(v142, v143) = (v159, v205);
													continue 'l36;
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
					} else {
						v87 = mul_r(v37, splat(32u32 as u32));
						v89 = clt_r(v46, splat(32u32 as u32));
						v90 = bic_r(v9, v89);
						v91 = bsl_r(v90, splat(32u32 as u32), v46);
						v93 = sub_r(add_r(v87, v91), splat(1u32 as u32));
						v94 = a0.wrapping_add(51536u64);
						v97 = add64(splat64(v94 as u64), mul64(cat_w(v93, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
						v98 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v94 as u64))) as *const u32, v93.0[r], v9.0[r]) }]);
						v99 = (v30 as u32);
						v101 = cgt_r(v98, splat(v99 as u32));
						v102 = and_r(v9, v101);
						v103 = bic_r(v9, v101);
						v104 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v94 as u64))) as *const u32, v93.0[r], v102.0[r]) }]);
						{ let (v, ix, km): (R<1>, R<1>, R<1>) = (bsl_r(v103, splat(0u32 as u32), sub_r(v104, splat(v99 as u32))), v93, v9); for r in 0..1 { scatter_u32((0u64.wrapping_add((v94 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
						v108 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v94 as u64))) as *const u32, v93.0[r], v9.0[r]) }]);
						v109 = ceq_r(v108, splat(0u32 as u32));
						v110 = v109;
						v111 = and_r(v9, v110);
						v112 = a0.wrapping_add(80u64);
						v114 = add64(splat64(v112 as u64), cat_w(v37, R([vdupq_n_u32(0); 1])));
						v115 = ld_u8(base_on(&v111, 0u64.wrapping_add((v112 as u64))), ix_on(v111, v37), 1);
						v119 = and_r(v109, cge_r(v91, v115));
						v120 = and_r(v9, v119);
						v121 = any(&v120);
						if v121 {
							v215 = i5350a8bb73a25424(cx, fp.wrapping_add(3072), v120, a0, v37);
							{ let i = words1(v37); stj_u8(v120, v215, |j| ((0u64.wrapping_add((v112 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							return ;
						} else {
							return ;
						}
					}
				}
			}
		}
	}
}

/// `rl_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i35eeb4bfdc4f7521(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v18: R<1>;
	let mut v44: u64;
	let mut v45: u32;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v20: R<1>;
	let mut v21: u32;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v30: u32;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v51: u32;
	let mut v54: u32;
	'b5: {
		v1 = k;
		v11 = ceq_r(a1, splat(0u32 as u32));
		v12 = and_r(v1, v11);
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			'b8: {
				if v14 {
					v44 = a0.wrapping_add(320u64);
					v45 = (((v44 as u64)) as *const u32).read_unaligned();
					if ((0u32 < v45)) {
						(v20, v21, v22, v23) = (v13, 0u32, splat(4294967295u32 as u32), v12);
						'l9: loop {
							v30 = (((base_on(&v20, (a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v21).wrapping_add(0u32))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
							v32 = ceq_r(splat(v30 as u32), a1);
							v33 = and_r(v20, v32);
							v34 = bsl_r(v33, splat(v21 as u32), v22);
							v35 = orr_r(v23, v33);
							v36 = bic_r(v20, v35);
							v37 = any(&v36);
							if v37 {
								v51 = v21.wrapping_add(1u32);
								if v37 {
									v54 = (((v44 as u64)) as *const u32).read_unaligned();
									if ((v51 < v54)) {
										(v20, v21, v22, v23) = (v36, v51, v34, v35);
										continue 'l9;
									} else {
										(v39, v40) = (v35, v34);
										break 'b8;
									}
								} else {
									(v39, v40) = (v35, v34);
									break 'b8;
								}
							} else {
								(v39, v40) = (v35, v34);
								break 'b8;
							}
						}
					} else {
						(v39, v40) = (v12, splat(4294967295u32 as u32));
						break 'b8;
					}
				} else {
					(v39, v40) = (v12, splat(4294967295u32 as u32));
					break 'b8;
				}
			}
			v41 = bic_r(v13, v39);
			v42 = bsl_r(v41, splat(4294967295u32 as u32), v40);
			v18 = v42;
			break 'b5;
		} else {
			v18 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v18;
}

/// `bloom_x`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3639ad5c009ed406(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v8: u32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v22: R<1>;
	let mut v23: u32;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v27: bool;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v62: u32;
	'b4: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v11 = (l64(a0)[first(&v1) & 15] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = any(&v14);
		if v15 {
			(v22, v23, v24, v25, v26) = (v1, 0u32, a1, splat(v8 as u32), v4);
			'l3: loop {
				'b9: {
					v27 = any(&v22);
					if v27 {
						v35 = lda_u32(add64(a0, splat64(24u64 as u64)), v22);
						v37 = clt_r(splat(v23 as u32), v35);
						v38 = and_r(v22, v37);
						v39 = any(&v38);
						if v39 {
							v46 = lda_u32(add64(a0, splat64(((64u32.wrapping_add(v23.wrapping_mul(16u32)) as u64)) as u64)), v38);
							v47 = ceq_r(v46, splat(16u32 as u32));
							v48 = v47;
							v49 = and_r(v38, v48);
							v51 = bsl_r(v49, sub_r(v24, splat(1u32 as u32)), v24);
							v54 = bsl_r(v49, ceq_r(v24, splat(0u32 as u32)), v47);
							v55 = and_r(v38, v54);
							v56 = bsl_r(v55, splat(v23 as u32), v25);
							v57 = orr_r(v26, v55);
							v58 = bic_r(v38, v57);
							v59 = any(&v58);
							if v59 {
								v62 = v23.wrapping_add(1u32);
								(v22, v23, v24, v25, v26) = (v58, v62, v51, v56, v57);
								continue 'l3;
							} else {
								(v29, v30) = (v57, v56);
								break 'b9;
							}
						} else {
							(v29, v30) = (v26, v25);
							break 'b9;
						}
					} else {
						(v29, v30) = (v26, v25);
						break 'b9;
					}
				}
				v31 = bic_r(v1, v29);
				v32 = bsl_r(v31, splat(4294967295u32 as u32), v30);
				v20 = v32;
				break 'b4;
			}
		} else {
			v18 = iadcfcae475e3f02f(cx, fp.wrapping_add(0), v1, v11, a1);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `runs_row_digest`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i368f24582f976576(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u64 {
	let mut v3: R<1>;
	let mut v10: u32;
	let mut v13: u64;
	let mut v14: u32;
	let mut v20: u64;
	let mut v15: i64;
	let mut v17: u64;
	let mut v18: bool;
	let mut v21: u64;
	let mut v25: u32;
	'b4: {
		v3 = k;
		v10 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v10)) {
			(v13, v14) = (2611923443488327891u64, 0u32);
			'l3: loop {
				v15 = i268fd943359c15b0(cx, fp.wrapping_add(2048), v3, a0, a1, v14);
				v17 = if2b98c307ce79191(cx, fp.wrapping_add(2048), v3, 0u64, 0u32, v13, ((v15 as u64)));
				v18 = any(&v3);
				if v18 {
					v25 = v14.wrapping_add(1u32);
					if v18 {
						if ((v25 < v10)) {
							(v13, v14) = (v17, v25);
							continue 'l3;
						} else {
							v20 = v17;
							break 'b4;
						}
					} else {
						v20 = v17;
						break 'b4;
					}
				} else {
					v20 = v17;
					break 'b4;
				}
			}
		} else {
			v20 = 2611923443488327891u64;
			break 'b4;
		}
	}
	v21 = if2b98c307ce79191(cx, fp.wrapping_add(2048), v3, 0u64, 0u32, v20, 24301u64);
	return v21;
}

/// `consolidate_ranges_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3694ee59f9f2189a(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i622faf802bc4b4c8(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `order_passes`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i36b1a604e255b7e2(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i08fb929067b24dcd(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wv_proposed`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i36e530e4f2973171(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: u64, a5: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v21: u32;
	let mut v24: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v61: u32;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v77: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v118: R<2>;
	let mut v119: u64;
	let mut v120: u64;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: u64;
	let mut v112: u64;
	let mut v116: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v133: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v134: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v152: R<1>;
	let mut v159: R<1>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v165: R<1>;
	let mut v168: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v178: R<1>;
	let mut v182: R<1>;
	let mut v190: R<2>;
	let mut v192: R<2>;
	let mut v195: R<1>;
	let mut v197: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v200: R<1>;
	'b5: {
		v2 = k;
		v21 = 0u32;
		v24 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v26 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v29 = add_r(a3, splat(4u32 as u32));
		v32 = ldg_u32_o((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v2, v29), 1);
		v33 = i35eeb4bfdc4f7521(cx, fp.wrapping_add(66560), v2, v24, v32);
		v34 = add_r(a3, splat(12u32 as u32));
		v37 = ldg_u32_o((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v2, v34), 1);
		v39 = and_r(R([{ let r = 0usize; vshlq_u32(v37.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32));
		v40 = add_r(a2, splat(24u32 as u32));
		v42 = add64(splat64(v26 as u64), cat_w(v40, R([vdupq_n_u32(0); 1])));
		v43 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v2, v40), 1);
		v44 = fla((fp as u64).wrapping_add(66560), 296);
		cpy(at((fp as u64).wrapping_add(66560), iota(0), 296), [(a0 as u64); 16], &v2, 296);
		v46 = fla((fp as u64).wrapping_add(66816), 296);
		stj_u32(v2, v43, |j| (((fp as u64).wrapping_add(66816)).wrapping_add(j as u64 * 296)) as *mut u8);
		v48 = fla((fp as u64).wrapping_add(66820), 296);
		stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(66820)).wrapping_add(j as u64 * 296)) as *mut u8);
		v50 = fla((fp as u64).wrapping_add(66824), 296);
		stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(66824)).wrapping_add(j as u64 * 296)) as *mut u8);
		v52 = fla((fp as u64).wrapping_add(66828), 296);
		stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(66828)).wrapping_add(j as u64 * 296)) as *mut u8);
		v54 = fla((fp as u64).wrapping_add(66832), 296);
		stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(66832)).wrapping_add(j as u64 * 296)) as *mut u8);
		v56 = fla((fp as u64).wrapping_add(66836), 296);
		stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(66836)).wrapping_add(j as u64 * 296)) as *mut u8);
		v58 = fla((fp as u64).wrapping_add(11520), 296);
		cpyb((fp as u64).wrapping_add(11520), (fp as u64).wrapping_add(66560), &v2, 296);
		v61 = (((v28.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v65 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v61 as u32), a1), splat(2u32 as u32))));
		v68 = ldg_u32_o((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v2, v65), 1);
		v70 = i80816d4a2262e308(cx, fp.wrapping_add(66560), v2, v58, a1, v33, v39, v68);
		v72 = ceq_r(v70, splat(4294967295u32 as u32));
		v73 = and_r(v2, v72);
		v74 = bic_r(v2, v73);
		v75 = any(&v74);
		if v75 {
			v77 = ceq_r(v39, splat(4u32 as u32));
			v81 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v33), splat(2u32 as u32))));
			v84 = ldg_u32_o((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v74, v81), 1);
			v85 = ceq_r(v84, splat(4294967295u32 as u32));
			v87 = and_r(v77, v85);
			v88 = and_r(v74, v87);
			v89 = orr_r(v73, v88);
			v90 = bic_r(v74, v89);
			v91 = any(&v90);
			if v91 {
				'b10: {
					v96 = v77;
					v97 = and_r(v90, v96);
					v98 = bic_r(v90, v96);
					v99 = any(&v97);
					if v99 {
						v102 = v85;
						v103 = bic_r(v97, v102);
						v104 = any(&v103);
						if v104 {
							v118 = fla((fp as u64).wrapping_add(72448), 80);
							v119 = (fp as u64).wrapping_add(72448);
							v120 = (fp as u64).wrapping_add(84480);
							i66d9b3ba0075fbd4(cx, fp.wrapping_add(75776), v103, a0, v84, v119.wrapping_sub(v120));
							v124 = ld_u32(((fp as u64).wrapping_add(72448).wrapping_add(48u64)) as *const u8, iota(0), 80);
							v125 = bsl_r(v103, v124, splat(0u32 as u32));
							v107 = v125;
							break 'b10;
						} else {
							v107 = splat(0u32 as u32);
							break 'b10;
						}
					} else {
						v107 = splat(v21 as u32);
						break 'b10;
					}
				}
				v108 = bsl_r(v98, splat(0u32 as u32), v107);
				v109 = fla((fp as u64).wrapping_add(31488), 384);
				v110 = fla((fp as u64).wrapping_add(43776), 384);
				v111 = (fp as u64).wrapping_add(43776);
				v112 = (fp as u64).wrapping_add(102912);
				ia36f48400955b90b(cx, fp.wrapping_add(66560), v90, v58, a1, a3, v33, v70, v111.wrapping_sub(v112));
				cpyb((fp as u64).wrapping_add(31488), (fp as u64).wrapping_add(43776), &v90, 384);
				v116 = id8de6f534f9a2dfd(cx, fp.wrapping_add(66560), v90, v109);
				(v128, v129, v130) = (v90, v116, splat(0u32 as u32));
				'l11: loop {
					'b16: {
						v131 = any(&v128);
						if v131 {
							v137 = cne_r(v129, splat(4294967295u32 as u32));
							v138 = and_r(v128, v137);
							v139 = any(&v138);
							if v139 {
								'b21: {
									v142 = and_r(v138, v96);
									v143 = any(&v142);
									if v143 {
										'b22: {
											v146 = cge_r(v129, v108);
											v147 = v146;
											v148 = bic_r(v142, v147);
											v149 = any(&v148);
											if v149 {
												v159 = ifa56e1817c612e5b(cx, fp.wrapping_add(66560), v148, a0, v84, v129);
												v161 = bsl_r(v148, ceq_r(v159, R([vdupq_n_u32(0); 1])), v146);
												v164 = v161;
												break 'b22;
											} else {
												v164 = v146;
												break 'b22;
											}
										}
										v165 = bsl_r(v142, v164, v77);
										v152 = v165;
										break 'b21;
									} else {
										v152 = v77;
										break 'b21;
									}
								}
								'b27: {
									v153 = v152;
									v154 = and_r(v138, v153);
									v155 = bic_r(v138, v154);
									v156 = bic_r(v155, v89);
									v157 = any(&v156);
									if v157 {
										cpyb((fp as u64).wrapping_add(66560), (fp as u64).wrapping_add(11520), &v156, 296);
										v168 = ic9c863c4601e0f39(cx, fp.wrapping_add(77824), v156, v44, a1, a3, v33, v70, v129, splat(4294967295u32 as u32));
										v170 = ceq_r(v168, R([vdupq_n_u32(0); 1]));
										v171 = and_r(v156, v170);
										v172 = orr_r(v154, v171);
										v173 = bic_r(v156, v172);
										v174 = bic_r(v173, v89);
										v175 = any(&v174);
										if v175 {
											v182 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v174, v40), 1);
											cpy(at((fp as u64).wrapping_add(66560), iota(0), 296), [(a0 as u64); 16], &v174, 296);
											stj_u32(v174, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(66816)).wrapping_add(j as u64 * 296)) as *mut u8);
											stj_u32(v174, a3, |j| (((fp as u64).wrapping_add(66820)).wrapping_add(j as u64 * 296)) as *mut u8);
											stj_u32(v174, v33, |j| (((fp as u64).wrapping_add(66824)).wrapping_add(j as u64 * 296)) as *mut u8);
											stj_u32(v174, v70, |j| (((fp as u64).wrapping_add(66828)).wrapping_add(j as u64 * 296)) as *mut u8);
											stj_u32(v174, v129, |j| (((fp as u64).wrapping_add(66832)).wrapping_add(j as u64 * 296)) as *mut u8);
											stj_u32(v174, v182, |j| (((fp as u64).wrapping_add(66836)).wrapping_add(j as u64 * 296)) as *mut u8);
											v190 = fla((fp as u64).wrapping_add(77824), 4);
											v192 = fla((fp as u64).wrapping_add(56320), 296);
											cpyb((fp as u64).wrapping_add(56320), (fp as u64).wrapping_add(66560), &v174, 296);
											v195 = i50c27b1fb4f00f62(cx, fp.wrapping_add(66560), v174, v192, a1, a2, false, splat64(a4 as u64), add_r(splat(a5 as u32), v130));
											v197 = bsl_r(v174, add_r(v130, v195), v130);
											v178 = v197;
											break 'b27;
										} else {
											v178 = v130;
											break 'b27;
										}
									} else {
										v178 = v130;
										break 'b27;
									}
								}
								v179 = bic_r(v138, v89);
								v180 = any(&v179);
								if v180 {
									v200 = id8de6f534f9a2dfd(cx, fp.wrapping_add(66560), v179, v109);
									(v128, v129, v130) = (v179, v200, v178);
									continue 'l11;
								} else {
									v133 = v178;
									break 'b16;
								}
							} else {
								v133 = v130;
								break 'b16;
							}
						} else {
							v133 = v130;
							break 'b16;
						}
					}
					v134 = bsl_r(v90, v133, splat(0u32 as u32));
					v94 = v134;
					break 'b5;
				}
			} else {
				v94 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v94 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v94;
}

/// `atoms_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i371aa226d885f4dc(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v2: R<1>;
	let mut v8: u64;
	let mut v10: u32;
	let mut v11: u32;
	let mut v14: i64;
	let mut v17: i32;
	let mut v21: u32;
	let mut v26: u32;
	v2 = k;
	v8 = (((a0 as u64)) as *const u64).read_unaligned();
	v10 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v11 = v10.wrapping_add(64u32);
	v14 = (((v11 & ((!7u32)))) as i64);
	v17 = (((v8.wrapping_add(((v11 as u64))) as u64)) as *const i32).read_unaligned();
	v21 = (v14.wrapping_add((((v17 as i64)).wrapping_mul((8i64 as i64)))) as u32);
	v26 = (((v8.wrapping_add(((v21.wrapping_add(8u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
	return v26;
}

/// `chains_finish_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i37378c564f57d726(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	ib816c92a2623f76e(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `merge_encsum_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i375a31d84fd2228c(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i06a01cd50b7cb38b(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `rl_col`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3763008b054b76ad(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v0: R<1>;
	let mut v17: u32;
	let mut v23: u32;
	'b3: {
		v0 = k;
		v17 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(5u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v17 != 1u32)) {
			v23 = a2;
			break 'b3;
		} else {
			if ((a2 == 0u32)) {
				v23 = 0u32;
				break 'b3;
			} else {
				if ((a2 == 1u32)) {
					v23 = 1u32;
					break 'b3;
				} else {
					v23 = 4294967295u32;
					break 'b3;
				}
			}
		}
	}
	return v23;
}

/// `semi_change_header`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3775aca7de990e7c(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i57469e08e323c362(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `layer_get`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i378be8cc976de694(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v15: u64;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v27: R<1>;
	let mut v32: i64;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v44: i64;
	let mut v47: i64;
	'b3: {
		v2 = k;
		v15 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v17 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		if ((v15 != 0u64)) {
			{ let b = bits(&v2); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		if v17 {
			v32 = i268fd943359c15b0(cx, fp.wrapping_add(3584), v2, v18, a1.wrapping_sub(v20), a2);
			v36 = splat64(v32 as u64);
			break 'b6;
		} else {
			if ((v22 == 0u64)) {
				v38 = i81363ebb57e2fcf2(cx, fp.wrapping_add(5120), v2, v18, 0u32, a1, a2, 0u64);
				v39 = v38;
				v36 = v39;
				break 'b6;
			} else {
				if ((v24 == 2u32)) {
					v44 = i79a0e85f4926d8a4(cx, fp.wrapping_add(3584), v2, v22, a1.wrapping_sub(v20), a2);
					v36 = splat64(v44 as u64);
					break 'b6;
				} else {
					v47 = i068dbb0c62177c18(cx, fp.wrapping_add(3584), v2, v22, a1.wrapping_sub(v20), a2);
					v36 = splat64(v47 as u64);
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `ukl_stc_window`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i37f55169e66b75bf(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32) {
	let mut v3: R<1>;
	let mut v13: R<2>;
	let mut v17: R<1>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v23: u64;
	let mut v29: u64;
	let mut v27: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v39: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	'b3: {
		v3 = k;
		v13 = add64(a0, a1);
		v17 = lo::<1, 2>(and_r(add64(a0, a1), splat64(7u64 as u64)));
		v19 = sub64(v13, cat_w(v17, R([vdupq_n_u32(0); 1])));
		v20 = mul_r(v17, splat(8u32 as u32));
		if ((a3 >= 64u32)) {
			v23 = (!0u64);
			v29 = v23;
			break 'b3;
		} else {
			v27 = 1u64.wrapping_shl(((a3 as u64)) as u32).wrapping_sub(1u64);
			v29 = v27;
			break 'b3;
		}
	}
	v30 = and_r(a2, splat64(v29 as u64));
	v31 = lda_u64(v19, v3);
	v32 = cat_w(v20, R([vdupq_n_u32(0); 1]));
	v35 = and_r(v31, mvn_r(shlv64(splat64(v29 as u64), and_r(lo::<1, 2>(v32), splat(63)))));
	sta_u64(v19, v3, orr_r(v35, shlv64(v30, and_r(lo::<1, 2>(v32), splat(63)))));
	v39 = cne_r(v20, splat(0u32 as u32));
	v43 = and_r(v39, cgt_r(add_r(v20, splat(a3 as u32)), splat(64u32 as u32)));
	v44 = and_r(v3, v43);
	v45 = any(&v44);
	if v45 {
		v47 = sub_r(splat(64u32 as u32), v20);
		v48 = add64(v19, splat64(8u64 as u64));
		v49 = lda_u64(v48, v44);
		v50 = cat_w(v47, R([vdupq_n_u32(0); 1]));
		v53 = and_r(v49, mvn_r(shrv64(splat64(v29 as u64), and_r(lo::<1, 2>(v50), splat(63)))));
		sta_u64(v48, v44, orr_r(v53, shrv64(v30, and_r(lo::<1, 2>(v50), splat(63)))));
		return ;
	} else {
		return ;
	}
}

/// `clif_f17_first_child`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i380b62cc8724453a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v9: bool;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u32;
	let mut v23: u32;
	let mut v26: R<1>;
	let mut v27: R<1>;
	'b3: {
		v0 = k;
		v9 = (a3 != 4294967295u32);
		if v9 {
			v11 = i2503821094462708(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v12 = cgt_r(v11, splat(1u32 as u32));
			v15 = v12;
			break 'b3;
		} else {
			v15 = splat(if v9 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	v16 = v15;
	v17 = and_r(v0, v16);
	v18 = a3.wrapping_add(1u32);
	v23 = (((base_on(&v17, (a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
	v26 = and_r(v15, splat(if ((v18 < v23)) { u32::MAX } else { 0 }));
	v27 = bic_r(v0, v26);
	return bsl_r(v27, splat(4294967295u32 as u32), splat(v18 as u32));
}

/// `wv_run_bucket`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i388e9d9e49d7e00c(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>, a4: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v186: R<2>;
	let mut v187: u64;
	let mut v188: u64;
	let mut v189: R<2>;
	let mut v25: R<2>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v48: R<1>;
	let mut v49: u32;
	let mut v50: R<1>;
	let mut v46: R<1>;
	let mut v51: bool;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v53: R<1>;
	let mut v69: R<1>;
	let mut v70: u32;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v109: u32;
	let mut v110: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v111: bool;
	let mut v100: u32;
	let mut v143: R<2>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v113: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v123: R<1>;
	let mut v130: R<1>;
	let mut v136: R<1>;
	let mut v141: R<1>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v171: R<1>;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v183: u32;
	'b4: {
		v2 = k;
		v186 = fla((fp as u64).wrapping_add(0), 4);
		v187 = (fp as u64).wrapping_add(0);
		v188 = a4.wrapping_sub(v187);
		v189 = add64(v186, splat64(v188 as u64));
		v25 = lda_u64(add64(a0, splat64(208u64 as u64)), v2);
		v27 = lda_u32_o(add64(v25, splat64(360u64 as u64)), v2);
		v29 = ceq_r(v27, splat(0u32 as u32));
		v30 = and_r(v2, v29);
		v31 = bic_r(v2, v30);
		v32 = any(&v31);
		if v32 {
			v35 = lda_u64(add64(a0, splat64(216u64 as u64)), v31);
			v36 = add64(a0, splat64(176u64 as u64));
			v37 = lda_u64(v36, v31);
			v38 = i558db112042ec9af(cx, fp.wrapping_add(12800), v31, v37, a2);
			v40 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v27));
			v43 = lda_u32_o(add64(v35, cat_w(v40, R([vdupq_n_u32(0); 1]))), v31);
			(v48, v49, v50) = (v31, 0u32, splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v51 = any(&v48);
					if v51 {
						v61 = clt_r(splat(v49 as u32), v43);
						v64 = and_r(v61, ceq_r(v50, splat(4294967295u32 as u32)));
						v65 = and_r(v48, v64);
						v66 = any(&v65);
						if v66 {
							'b14: {
								v69 = add_r(v40, splat(4u32 as u32));
								v70 = 5u32.wrapping_mul(v49);
								v76 = lda_u32(add64(v35, cat_w(add_r(v69, splat(4u32.wrapping_mul(v70.wrapping_add(0u32)) as u32)), R([vdupq_n_u32(0); 1]))), v65);
								v77 = ceq_r(v76, a3);
								v78 = v77;
								v79 = and_r(v65, v78);
								v80 = any(&v79);
								if v80 {
									v88 = lda_u32(add64(v35, cat_w(add_r(v69, splat(4u32.wrapping_mul(v70.wrapping_add(1u32)) as u32)), R([vdupq_n_u32(0); 1]))), v79);
									v90 = bsl_r(v79, ceq_r(v88, v38), v77);
									v93 = v90;
									break 'b14;
								} else {
									v93 = v77;
									break 'b14;
								}
							}
							v94 = v93;
							v95 = and_r(v65, v94);
							v96 = bsl_r(v95, splat(v49 as u32), v50);
							v97 = bic_r(v65, v30);
							v98 = any(&v97);
							if v98 {
								v100 = v49.wrapping_add(1u32);
								(v48, v49, v50) = (v97, v100, v96);
								continue 'l3;
							} else {
								v53 = v96;
								break 'b9;
							}
						} else {
							v53 = v50;
							break 'b9;
						}
					} else {
						v53 = v50;
						break 'b9;
					}
				}
				v55 = ceq_r(v53, splat(4294967295u32 as u32));
				v56 = and_r(v31, v55);
				v57 = orr_r(v30, v56);
				v58 = bic_r(v31, v57);
				v59 = any(&v58);
				if v59 {
					v105 = eor_r(splat(2654435769u32 as u32), orr_r(a3, R([{ let r = 0usize; vshlq_u32(v38.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))) }])));
					(v108, v109, v110) = (v58, 0u32, v105);
					'l15: loop {
						'b22: {
							v111 = any(&v108);
							if v111 {
								v143 = lda_u64(v36, v108);
								v147 = lda_u32(add64(v143, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v108);
								v149 = clt_r(splat(v109 as u32), v147);
								v150 = and_r(v108, v149);
								v151 = any(&v150);
								if v151 {
									'b25: {
										v157 = cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v38.0[r], vdupq_n_s32(-(((v109 as u32) % 32) as i32))) }]), splat(1u32 as u32)), splat(0u32 as u32));
										v158 = and_r(v150, v157);
										v159 = any(&v158);
										if v159 {
											v166 = i58319dbf3d08b281(cx, fp.wrapping_add(12800), v158, a0, a1, add_r(a2, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v109))) as u32)));
											v167 = v166;
											v171 = bsl_r(v158, mul_r(eor_r(v110, (lo::<1, 2>(v167))), splat(2246822519u32 as u32)), v110);
											v176 = bsl_r(v158, mul_r(eor_r(v171, (lo::<1, 2>(shr64(v167, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v110);
											v179 = v176;
											break 'b25;
										} else {
											v179 = v110;
											break 'b25;
										}
									}
									v180 = bic_r(v150, v57);
									v181 = any(&v180);
									if v181 {
										v183 = v109.wrapping_add(1u32);
										(v108, v109, v110) = (v180, v183, v179);
										continue 'l15;
									} else {
										v113 = v179;
										break 'b22;
									}
								} else {
									v113 = v110;
									break 'b22;
								}
							} else {
								v113 = v110;
								break 'b22;
							}
						}
						v115 = eor_r(v113, R([{ let r = 0usize; vshlq_u32(v113.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))) }]));
						v116 = add_r(v40, splat(4u32 as u32));
						v117 = mul_r(splat(5u32 as u32), v53);
						v123 = lda_u32_o(add64(v35, cat_w(add_r(v116, mul_r(splat(4u32 as u32), add_r(v117, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v58);
						{ let v = v123; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v188 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v58, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v188 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
						v130 = lda_u32_o(add64(v35, cat_w(add_r(v116, mul_r(splat(4u32 as u32), add_r(v117, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v58);
						v136 = lda_u32_o(add64(v35, cat_w(add_r(v116, mul_r(splat(4u32 as u32), add_r(v117, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v58);
						v141 = bsl_r(v58, add_r(v130, mul_r(splat(4u32 as u32), and_r(v115, sub_r(v136, splat(1u32 as u32))))), splat(4294967295u32 as u32));
						v46 = v141;
						break 'b4;
					}
				} else {
					v46 = splat(4294967295u32 as u32);
					break 'b4;
				}
			}
		} else {
			v46 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v46;
}

/// `clif_bloom_mask`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i38a0b7ffb7640063(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<2>) -> R<2> {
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

/// `clif_f17_first_child`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i38a35fe69a5722c1(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v27: u32;
	let mut v30: R<1>;
	let mut v31: R<1>;
	'b3: {
		v0 = k;
		v9 = cne_r(a3, splat(4294967295u32 as u32));
		v10 = v9;
		v11 = and_r(v0, v10);
		v12 = any(&v11);
		if v12 {
			v14 = i9dd0629650f3fa60(cx, fp.wrapping_add(1536), v11, a0, a1, a2, a3);
			v16 = bsl_r(v11, cgt_r(v14, splat(1u32 as u32)), v9);
			v19 = v16;
			break 'b3;
		} else {
			v19 = v9;
			break 'b3;
		}
	}
	v20 = v19;
	v21 = and_r(v0, v20);
	v22 = add_r(a3, splat(1u32 as u32));
	v27 = (((base_on(&v21, (a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
	v30 = and_r(v19, clt_r(v22, splat(v27 as u32)));
	v31 = bic_r(v0, v30);
	return bsl_r(v31, splat(4294967295u32 as u32), v22);
}

/// `wave_head_window_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i38bc8c0cd025de2c(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v17: R<1>;
	let mut v70: u32;
	let mut v72: u32;
	let mut v73: u32;
	let mut v74: u64;
	let mut v75: u64;
	let mut v78: R<2>;
	let mut v79: u64;
	let mut v81: u32;
	let mut v85: u32;
	let mut v89: u64;
	let mut v92: u64;
	let mut v98: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v102: u32;
	let mut v103: bool;
	let mut v110: bool;
	let mut v107: u32;
	let mut v108: bool;
	let mut v115: R<1>;
	let mut v120: u32;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v148: u32;
	let mut v150: u32;
	let mut v152: u32;
	let mut v154: u32;
	let mut v155: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v161: u64;
	let mut v162: u64;
	let mut v163: u64;
	let mut v166: R<2>;
	let mut v167: u64;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v179: R<2>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v192: R<2>;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v199: R<2>;
	let mut v202: R<2>;
	let mut v203: R<1>;
	let mut v206: R<1>;
	let mut v209: R<2>;
	let mut v210: R<1>;
	let mut v213: R<1>;
	let mut v216: R<2>;
	let mut v218: R<2>;
	let mut v219: R<1>;
	let mut v222: R<1>;
	let mut v225: R<2>;
	let mut v226: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v235: bool;
	let mut v241: bool;
	let mut v239: bool;
	let mut v246: bool;
	let mut v244: bool;
	let mut v249: R<1>;
	let mut v251: u32;
	let mut v253: u32;
	let mut v255: u32;
	let mut v256: u32;
	let mut v258: R<1>;
	let mut v260: R<1>;
	let mut v263: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<1>;
	let mut v265: R<2>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v279: R<1>;
	let mut v282: R<1>;
	let mut v284: R<2>;
	let mut v286: R<2>;
	let mut v293: R<1>;
	let mut v296: R<1>;
	let mut v300: R<1>;
	let mut v303: R<1>;
	let mut v305: R<2>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v318: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v324: R<1>;
	let mut v325: u64;
	let mut v326: u64;
	let mut v329: R<2>;
	let mut v624: u64;
	let mut v330: R<1>;
	let mut v331: u64;
	let mut v332: u32;
	let mut v333: u32;
	let mut v335: R<1>;
	let mut v338: R<1>;
	let mut v340: R<2>;
	let mut v341: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: bool;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: bool;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: bool;
	let mut v380: R<2>;
	let mut v381: R<1>;
	let mut v383: u32;
	let mut v385: u32;
	let mut v387: u32;
	let mut v388: u32;
	let mut v390: R<1>;
	let mut v392: R<1>;
	let mut v395: R<2>;
	let mut v397: R<1>;
	let mut v400: R<1>;
	let mut v403: R<1>;
	let mut v404: R<2>;
	let mut v407: R<1>;
	let mut v410: R<1>;
	let mut v413: R<2>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: bool;
	let mut v360: u32;
	let mut v361: u32;
	let mut v363: R<1>;
	let mut v365: R<2>;
	let mut v366: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: bool;
	let mut v422: R<2>;
	let mut v625: u64;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v432: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: bool;
	let mut v443: R<1>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: bool;
	let mut v533: R<1>;
	let mut v456: R<1>;
	let mut v457: R<2>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: u32;
	let mut v462: u32;
	let mut v463: R<1>;
	let mut v466: R<1>;
	let mut v469: R<2>;
	let mut v471: R<2>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v476: R<2>;
	let mut v446: R<1>;
	let mut v447: R<2>;
	let mut v448: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: bool;
	let mut v534: bool;
	let mut v479: R<1>;
	let mut v480: u32;
	let mut v482: u32;
	let mut v483: R<1>;
	let mut v485: R<2>;
	let mut v539: bool;
	let mut v558: R<2>;
	let mut v626: u64;
	let mut v560: R<2>;
	let mut v627: u64;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v568: u32;
	let mut v569: u32;
	let mut v571: R<1>;
	let mut v573: R<2>;
	let mut v574: R<1>;
	let mut v576: u32;
	let mut v577: u32;
	let mut v579: R<1>;
	let mut v581: R<2>;
	let mut v584: u32;
	let mut v585: u32;
	let mut v587: R<1>;
	let mut v589: R<2>;
	let mut v592: u32;
	let mut v593: u32;
	let mut v595: R<1>;
	let mut v599: u32;
	let mut v600: u32;
	let mut v602: R<1>;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v607: u32;
	let mut v608: u32;
	let mut v610: R<1>;
	let mut v612: R<2>;
	let mut v613: u32;
	let mut v614: u32;
	let mut v616: R<1>;
	let mut v619: R<1>;
	let mut v490: bool;
	let mut v541: u32;
	let mut v542: u32;
	let mut v544: R<1>;
	let mut v548: u32;
	let mut v549: u32;
	let mut v551: R<1>;
	let mut v553: R<2>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: bool;
	let mut v498: R<2>;
	let mut v505: R<2>;
	let mut v506: R<1>;
	let mut v507: R<2>;
	let mut v508: R<1>;
	let mut v510: R<1>;
	let mut v511: R<2>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v502: R<2>;
	let mut v503: R<1>;
	let mut v517: R<2>;
	v17 = k;
	v70 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v72 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v73 = (((a3 as u64)) as *const u32).read_unaligned();
	v74 = (fp as u64).wrapping_add(7936);
	v75 = (fp as u64).wrapping_add(50176);
	i9698089b3dd3cd53(cx, fp.wrapping_add(33280), v17, v74.wrapping_sub(v75));
	v78 = fla((fp as u64).wrapping_add(7936), 176);
	v79 = (l64(v78)[first(&v17) & 15] as u64);
	core::ptr::copy((v79 as u64) as *const u8, (v74 as u64) as *mut u8, 176);
	v81 = iaa5f307f01ec3341(cx, fp.wrapping_add(33280), v17, a27);
	if ((v81 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v85 = id1ba8af78dbc54b1(cx, fp.wrapping_add(33280), v17, v81);
			v89 = a1.wrapping_add((((v81.wrapping_mul(v70) as u64)).wrapping_mul(4u64)));
			v92 = a2.wrapping_add(((v81.wrapping_mul(v72) as u64)));
			v98 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v99 = a4.wrapping_add(v98);
			v100 = a5.wrapping_add(v98);
			v102 = (((v100.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v103 = (v102 != 0u32);
			if v103 {
				v110 = v103;
				break 'b5;
			} else {
				v107 = (((v100.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v108 = (v107 != 0u32);
				v110 = v108;
				break 'b5;
			}
		}
		if v110 {
			return ;
		} else {
			v115 = add_r(splat(a27.wrapping_sub(v85).wrapping_mul(16u32) as u32), a28);
			v120 = (((v99.wrapping_add((((0u32.wrapping_add(v73) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v122 = cge_r(v115, splat(v120 as u32));
			v123 = and_r(v17, v122);
			v124 = bic_r(v17, v123);
			v125 = any(&v124);
			if v125 {
				v128 = (((v89.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v129 = i69bb0c54529c180e(cx, fp.wrapping_add(33280), v124, v74, v128);
				v131 = (((v89.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v132 = i69bb0c54529c180e(cx, fp.wrapping_add(33280), v124, v74, v131);
				v134 = (((v89.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v135 = i69bb0c54529c180e(cx, fp.wrapping_add(33280), v124, v74, v134);
				v137 = (((v89.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v138 = i69bb0c54529c180e(cx, fp.wrapping_add(33280), v124, v74, v137);
				v140 = (((v89.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v141 = i69bb0c54529c180e(cx, fp.wrapping_add(33280), v124, v74, v140);
				v143 = (((v89.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v144 = i69bb0c54529c180e(cx, fp.wrapping_add(33280), v124, v74, v143);
				v146 = (((v89.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
				v147 = i69bb0c54529c180e(cx, fp.wrapping_add(33280), v124, v74, v146);
				v148 = (((v92 as u64)) as *const u32).read_unaligned();
				v150 = (((v92.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v152 = (((v92.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v154 = (((v89.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v155 = i69bb0c54529c180e(cx, fp.wrapping_add(33280), v124, v74, v154);
				v157 = (((v89.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
				v158 = i69bb0c54529c180e(cx, fp.wrapping_add(33280), v124, v74, v157);
				v160 = (((v89.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
				v161 = i69bb0c54529c180e(cx, fp.wrapping_add(33280), v124, v74, v160);
				v162 = (fp as u64).wrapping_add(22528);
				v163 = (fp as u64).wrapping_add(36864);
				id0567631421cdd28(cx, fp.wrapping_add(33280), v124, v89, v155, v158, 5u32, v150, 2u32, v161, v162.wrapping_sub(v163));
				v166 = fla((fp as u64).wrapping_add(22528), 56);
				v167 = (l64(v166)[first(&v124) & 15] as u64);
				core::ptr::copy((v167 as u64) as *const u8, (v162 as u64) as *mut u8, 56);
				v169 = fla((fp as u64).wrapping_add(26112), 24);
				v170 = i122b1e93dcb0c15b(cx, fp.wrapping_add(33280), v124, splat64(v74 as u64), splat64(v129 as u64), splat64(v132 as u64), splat64(v135 as u64), splat64(v138 as u64), splat64(v162 as u64), splat64(v141 as u64), splat64(v144 as u64), v115, v148, v150, v169);
				v172 = ceq_r(v170, splat(4294967295u32 as u32));
				v173 = and_r(v124, v172);
				v174 = orr_r(v123, v173);
				v175 = bic_r(v124, v174);
				v176 = any(&v175);
				if v176 {
					'b14: {
						v179 = fla((fp as u64).wrapping_add(26116), 24);
						v180 = ld_u32(((fp as u64).wrapping_add(26116)) as *const u8, iota(0), 24);
						v181 = ld_u32(((fp as u64).wrapping_add(26112)) as *const u8, iota(0), 24);
						v182 = i76ef80cba76f4c9a(cx, fp.wrapping_add(33280), v175, v144, v170);
						v183 = i76ef80cba76f4c9a(cx, fp.wrapping_add(33280), v175, v144, v170);
						v186 = add_r(v183, mul_r(splat(8u32 as u32), add_r(v180, splat(1u32 as u32))));
						v189 = ldg_u64_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v175, v186), 1);
						v190 = v189;
						v192 = cat_w((lo::<1, 2>(v190)), R([vdupq_n_u32(0); 1]));
						v193 = i0da6a8a93c22623d(cx, fp.wrapping_add(33280), v175, v144, v170, 1u32);
						v196 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v175, v193), 1);
						v199 = add64(v192, sx64(v196));
						v202 = cat_w((lo::<1, 2>(shr64(v190, (32u64 as u32) % 64))), R([vdupq_n_u32(0); 1]));
						v203 = i0da6a8a93c22623d(cx, fp.wrapping_add(33280), v175, v144, v170, 2u32);
						v206 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v175, v203), 1);
						v209 = add64(v202, sx64(v206));
						v210 = i76ef80cba76f4c9a(cx, fp.wrapping_add(33280), v175, v144, v170);
						v213 = add_r(v210, mul_r(splat(8u32 as u32), add_r(v180, splat(5u32 as u32))));
						v216 = ldg_u64_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v175, v213), 1);
						v218 = cat_w((lo::<1, 2>(v216)), R([vdupq_n_u32(0); 1]));
						v219 = i76ef80cba76f4c9a(cx, fp.wrapping_add(33280), v175, v144, v170);
						v222 = add_r(v219, mul_r(splat(8u32 as u32), add_r(v180, splat(2u32 as u32))));
						v225 = ldg_u64_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v175, v222), 1);
						v226 = i0da6a8a93c22623d(cx, fp.wrapping_add(33280), v175, v144, v170, 3u32);
						v229 = ldg_u32_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v175, v226), 1);
						v230 = i68796a5fe8377dd0(cx, fp.wrapping_add(33280), v175, v144, v229, v180, v181);
						v231 = i0da6a8a93c22623d(cx, fp.wrapping_add(33280), v175, v144, v170, 3u32);
						stg_u32_o((0u64.wrapping_add((v144 as u64))) as *mut u8, v231, 1, v175, v230);
						v235 = (v152 == 2u32);
						if v235 {
							v241 = v235;
							break 'b14;
						} else {
							v239 = (v152 == 5u32);
							v241 = v239;
							break 'b14;
						}
					}
					'b17: {
						if v241 {
							v246 = v241;
							break 'b17;
						} else {
							v244 = (v152 == 6u32);
							v246 = v244;
							break 'b17;
						}
					}
					'b20: {
						if ((!v246)) {
							v249 = sub_r(v230, splat(1u32 as u32));
							v251 = (((v144.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v253 = 384u32.wrapping_add(16u32.wrapping_mul(v251));
							v255 = (((v144.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v256 = 8u32.wrapping_mul(v255);
							v258 = add_r(splat(v253 as u32), mul_r(splat(v256 as u32), v249));
							v260 = add_r(v258, mul_r(splat(8u32 as u32), v180));
							v263 = ldg_u64_o((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v175, v260), 1);
							(v275, v276, v277, v278) = (v199, v209, v263, splat(0u32 as u32));
							break 'b20;
						} else {
							'b23: {
								v265 = fla((fp as u64).wrapping_add(26120), 24);
								v266 = ld_u32(((fp as u64).wrapping_add(26120)) as *const u8, iota(0), 24);
								v267 = iebe573670a0e1b74(cx, fp.wrapping_add(33280), v175, v147, v144, v182, v266, v180);
								v268 = cne_r(v267, splat(4294967295u32 as u32));
								v271 = and_r(v268, splat(if ((v152 == 5u32)) { u32::MAX } else { 0 }));
								v272 = and_r(v175, v271);
								v273 = any(&v272);
								if v273 {
									i6836ef2391ca4fe4(cx, fp.wrapping_add(33280), v272, v147, v267, (lo::<1, 2>(v225)));
									break 'b23;
								} else {
									break 'b23;
								}
							}
							'b26: {
								v314 = ceq_r(v267, splat(4294967295u32 as u32));
								v315 = and_r(v175, v314);
								v316 = any(&v315);
								if v316 {
									v318 = ld_u32(((fp as u64).wrapping_add(26120)) as *const u8, iota(0), 24);
									v320 = iaf403c8311937812(cx, fp.wrapping_add(33280), v315, v147, v144, v182, v318, v180, (lo::<1, 2>(v225)));
									v321 = bsl_r(v315, v320, v267);
									v324 = v321;
									break 'b26;
								} else {
									v324 = v267;
									break 'b26;
								}
							}
							'b29: {
								v325 = (fp as u64).wrapping_add(30464);
								v326 = (fp as u64).wrapping_add(34304);
								i943412cef7bc8859(cx, fp.wrapping_add(33280), v175, v147, v324, v181, v325.wrapping_sub(v326));
								v329 = fla((fp as u64).wrapping_add(30976), 4);
								v624 = (fp as u64).wrapping_add(30976);
								v330 = add_r(v324, splat(8u32 as u32));
								v331 = v147.wrapping_add(384u64);
								v332 = (((v331 as u64)) as *const u32).read_unaligned();
								v333 = 8u32.wrapping_mul(v332);
								v335 = add_r(add_r(v330, splat(v333 as u32)), splat(20u32 as u32));
								v338 = ldg_u32_o((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v175, v335), 1);
								{ let v = v338; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(30976)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v175, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(30976)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
								v340 = sub64(v199, v218);
								v341 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(30976)).wrapping_add(0) as *const u32).add(16 * r)) }]);
								v345 = lt64s(v340, sub64(cat_w(v341, R([vdupq_n_u32(0); 1])), v340));
								v346 = and_r(v175, v345);
								v347 = any(&v346);
								if v347 {
									v349 = ld_u32(((fp as u64).wrapping_add(26120)) as *const u8, iota(0), 24);
									v350 = ifb8b26d11b86e5ee(cx, fp.wrapping_add(33280), v346, splat64(v147 as u64), v144, v182, v324, v181, v349, v180);
									{ let v = v350; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(30976)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v346, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(30976)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
									(v354, v355, v356, v357) = (v175, v230, v340, v209);
									break 'b29;
								} else {
									(v354, v355, v356, v357) = (v175, v230, v340, v209);
									break 'b29;
								}
							}
							'l29: loop {
								'b34: {
									v358 = any(&v354);
									if v358 {
										v375 = cne_r(v355, splat(0u32 as u32));
										v376 = and_r(v354, v375);
										v377 = any(&v376);
										if v377 {
											'b41: {
												v380 = fla((fp as u64).wrapping_add(31488), 4);
												v381 = sub_r(v355, splat(1u32 as u32));
												v383 = (((v144.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
												v385 = 384u32.wrapping_add(16u32.wrapping_mul(v383));
												v387 = (((v144.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
												v388 = 8u32.wrapping_mul(v387);
												v390 = add_r(splat(v385 as u32), mul_r(splat(v388 as u32), v381));
												v392 = add_r(v390, mul_r(splat(8u32 as u32), v180));
												v395 = ld_u64((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v376, v392), 1);
												{ let v: R<2> = v395; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v376, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v376, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
												v397 = mul_r(splat(4u32 as u32), v381);
												v400 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v397, splat(2u32 as u32))));
												v403 = ld_u32((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v376, v400), 1);
												v404 = cat_w(v403, R([vdupq_n_u32(0); 1]));
												v407 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v397, splat(1u32 as u32))));
												v410 = ld_u32((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v376, v407), 1);
												v413 = add64(v404, sx64(v410));
												v414 = ibb8e3aacc3249639(cx, fp.wrapping_add(33280), v376, v144, v355, v180);
												v415 = lt64s(v356, v225);
												v417 = ceq_r(v415, R([vdupq_n_u32(0); 1]));
												v418 = and_r(v376, v417);
												v419 = any(&v418);
												if v419 {
													v422 = fla((fp as u64).wrapping_add(32256), 4);
													v625 = (fp as u64).wrapping_add(32256);
													{ let v: R<2> = splat64((0i64 as i64) as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(32256)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v418, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(32256)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(32256)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v418, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(32256)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
													v424 = ld_u32(((fp as u64).wrapping_add(26120)) as *const u8, iota(0), 24);
													v425 = i4ced6b211d72a5b1(cx, fp.wrapping_add(33280), v418, splat64(v147 as u64), splat64(v144 as u64), v182, v324, v181, v424, v180, false, v624, v625);
													v426 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
													v427 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(32256)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(32256)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
													v429 = ceq_r(v181, splat(3u32 as u32));
													v430 = bic_r(v418, v429);
													v432 = and_r(lt64s(v426, v427), splat(1));
													v437 = bsl_r(v418, cne_r(bsl_r(v430, and_r(lt64s(v427, v426), splat(1)), v432), R([vdupq_n_u32(0); 1])), v415);
													v438 = v437;
													v439 = and_r(v418, v438);
													v440 = any(&v439);
													if v440 {
														v456 = ld_u32(((fp as u64).wrapping_add(26120)) as *const u8, iota(0), 24);
														v457 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(32256)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(32256)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
														v458 = i651619036a092d82(cx, fp.wrapping_add(33280), v439, v147, v144, v182, v456, v180, v457);
														v459 = add_r(v458, splat(8u32 as u32));
														v460 = (((v331 as u64)) as *const u32).read_unaligned();
														v462 = 8u32.wrapping_mul(v460.wrapping_add(1u32));
														v463 = add_r(v459, splat(v462 as u32));
														v466 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v439, v463), 1);
														v469 = bsl_w(v439, add64(v357, cat_w(v466, R([vdupq_n_u32(0); 1]))), v357);
														i17c566ef08fb7dcf(cx, fp.wrapping_add(33280), v439, v147, v458);
														v471 = fla((fp as u64).wrapping_add(30464), 8);
														v472 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(30976)).wrapping_add(0) as *const u32).add(16 * r)) }]);
														v473 = iee6536888b594129(cx, fp.wrapping_add(33280), v439, splat64(v147 as u64), v471, v472);
														{ let v = v473; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(30976)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v439, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(30976)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
														v476 = bsl_w(v439, sub64(v356, splat64((1i64 as i64) as u64)), v356);
														(v443, v444, v445) = (v437, v469, v476);
														break 'b41;
													} else {
														(v443, v444, v445) = (v437, v357, v356);
														break 'b41;
													}
												} else {
													(v443, v444, v445) = (v415, v357, v356);
													break 'b41;
												}
											}
											'b50: {
												v446 = ld_u32(((fp as u64).wrapping_add(26120)) as *const u8, iota(0), 24);
												v447 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
												v448 = i651619036a092d82(cx, fp.wrapping_add(33280), v376, v147, v144, v182, v446, v180, v447);
												v451 = and_r(v443, cne_r(v448, splat(4294967295u32 as u32)));
												v452 = and_r(v376, v451);
												v453 = bic_r(v376, v451);
												v454 = any(&v452);
												if v454 {
													v479 = add_r(v448, splat(8u32 as u32));
													v480 = (((v331 as u64)) as *const u32).read_unaligned();
													v482 = 8u32.wrapping_mul(v480.wrapping_add(1u32));
													v483 = add_r(v479, splat(v482 as u32));
													v485 = add64(splat64(v147 as u64), cat_w(v483, R([vdupq_n_u32(0); 1])));
													{ let i = words1(v483); stj_u32(v452, (lo::<1, 2>(v413)), |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													break 'b50;
												} else {
													break 'b50;
												}
											}
											'b57: {
												v490 = any(&v453);
												if v490 {
													'b58: {
														v492 = v443;
														v493 = and_r(v453, v492);
														v494 = bic_r(v453, v492);
														v495 = any(&v493);
														if v495 {
															v505 = fla((fp as u64).wrapping_add(30464), 8);
															v506 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(30976)).wrapping_add(0) as *const u32).add(16 * r)) }]);
															v507 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
															v508 = i78b6cb62aee71fe2(cx, fp.wrapping_add(33280), v493, splat64(v147 as u64), v505, v506, v507);
															{ let v = v508; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(30976)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v493, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(30976)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
															v510 = ld_u32(((fp as u64).wrapping_add(26120)) as *const u8, iota(0), 24);
															v511 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
															i27f5ef2d5ce323ed(cx, fp.wrapping_add(33280), v493, splat64(v147 as u64), v144, v182, v510, v180, v511, (lo::<1, 2>(v413)));
															break 'b58;
														} else {
															break 'b58;
														}
													}
													v517 = bsl_w(v494, add64(v444, v413), v444);
													v498 = v517;
													break 'b57;
												} else {
													v498 = v444;
													break 'b57;
												}
											}
											v499 = v443;
											v500 = and_r(v376, v499);
											v502 = bsl_w(v500, add64(v445, splat64((1i64 as i64) as u64)), v445);
											v503 = bic_r(v376, v174);
											(v354, v355, v356, v357) = (v503, v414, v502, v498);
											continue 'l29;
										} else {
											break 'b34;
										}
									} else {
										break 'b34;
									}
								}
								'b44: {
									v360 = (((v331 as u64)) as *const u32).read_unaligned();
									v361 = 8u32.wrapping_mul(v360);
									v363 = add_r(add_r(v330, splat(v361 as u32)), splat(20u32 as u32));
									v365 = add64(splat64(v147 as u64), cat_w(v363, R([vdupq_n_u32(0); 1])));
									v366 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(30976)).wrapping_add(0) as *const u32).add(16 * r)) }]);
									stg_u32_o((0u64.wrapping_add((v147 as u64))) as *mut u8, v363, 1, v175, v366);
									v369 = eq64(v356, splat64((0i64 as i64) as u64));
									v370 = and_r(v175, v369);
									v371 = bic_r(v175, v369);
									v372 = any(&v370);
									if v372 {
										'b47: {
											v520 = eq64(v357, splat64((0i64 as i64) as u64));
											v521 = bic_r(v370, v520);
											v523 = bsl_r(v370, bsl_r(v521, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
											v524 = ld_u32(((fp as u64).wrapping_add(26120)) as *const u8, iota(0), 24);
											i8f0ef36238d8c072(cx, fp.wrapping_add(33280), v370, splat64(v147 as u64), v144, v182, v324, v181, v524, v180);
											v527 = ceq_r(v523, splat(1u32 as u32));
											v528 = and_r(v370, v527);
											v529 = bic_r(v370, v527);
											v530 = any(&v528);
											if v530 {
												i7d56d107bc485021(cx, fp.wrapping_add(33280), v528, v147, v324);
												break 'b47;
											} else {
												break 'b47;
											}
										}
										v539 = any(&v529);
										if v539 {
											v541 = (((v331 as u64)) as *const u32).read_unaligned();
											v542 = 8u32.wrapping_mul(v541);
											v544 = add_r(add_r(v330, splat(v542 as u32)), splat(0u32 as u32));
											stg_u32_o((0u64.wrapping_add((v147 as u64))) as *mut u8, v544, 1, v529, splat(0u32 as u32));
											v548 = (((v331 as u64)) as *const u32).read_unaligned();
											v549 = 8u32.wrapping_mul(v548);
											v551 = add_r(add_r(v330, splat(v549 as u32)), splat(4u32 as u32));
											v553 = add64(splat64(v147 as u64), cat_w(v551, R([vdupq_n_u32(0); 1])));
											stg_u32_o((0u64.wrapping_add((v147 as u64))) as *mut u8, v551, 1, v529, (lo::<1, 2>(v357)));
											v533 = v523;
											break 'b44;
										} else {
											v533 = v523;
											break 'b44;
										}
									} else {
										v533 = splat(0u32 as u32);
										break 'b44;
									}
								}
								v534 = any(&v371);
								if v534 {
									v558 = fla((fp as u64).wrapping_add(31232), 4);
									v626 = (fp as u64).wrapping_add(31232);
									{ let v: R<2> = splat64((0i64 as i64) as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(31232)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v371, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(31232)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(31232)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v371, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(31232)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
									v560 = fla((fp as u64).wrapping_add(31488), 4);
									v627 = (fp as u64).wrapping_add(31488);
									{ let v: R<2> = splat64((0i64 as i64) as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v371, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v371, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
									v562 = ld_u32(((fp as u64).wrapping_add(26120)) as *const u8, iota(0), 24);
									v563 = i4ced6b211d72a5b1(cx, fp.wrapping_add(33280), v371, splat64(v147 as u64), splat64(v144 as u64), v182, v324, v181, v562, v180, true, v624, v626);
									v564 = ld_u32(((fp as u64).wrapping_add(26120)) as *const u8, iota(0), 24);
									v565 = i4ced6b211d72a5b1(cx, fp.wrapping_add(33280), v371, splat64(v147 as u64), splat64(v144 as u64), v182, v324, v181, v564, v180, false, v624, v627);
									v566 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(31232)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(31232)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
									v567 = bsl_w(v371, v566, splat64((0i64 as i64) as u64));
									v568 = (((v331 as u64)) as *const u32).read_unaligned();
									v569 = 8u32.wrapping_mul(v568);
									v571 = add_r(add_r(v330, splat(v569 as u32)), splat(20u32 as u32));
									v573 = add64(splat64(v147 as u64), cat_w(v571, R([vdupq_n_u32(0); 1])));
									v574 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(30976)).wrapping_add(0) as *const u32).add(16 * r)) }]);
									stg_u32_o((0u64.wrapping_add((v147 as u64))) as *mut u8, v571, 1, v371, v574);
									v576 = (((v331 as u64)) as *const u32).read_unaligned();
									v577 = 8u32.wrapping_mul(v576);
									v579 = add_r(add_r(v330, splat(v577 as u32)), splat(0u32 as u32));
									v581 = add64(splat64(v147 as u64), cat_w(v579, R([vdupq_n_u32(0); 1])));
									stg_u32_o((0u64.wrapping_add((v147 as u64))) as *mut u8, v579, 1, v371, (lo::<1, 2>(v356)));
									v584 = (((v331 as u64)) as *const u32).read_unaligned();
									v585 = 8u32.wrapping_mul(v584);
									v587 = add_r(add_r(v330, splat(v585 as u32)), splat(4u32 as u32));
									v589 = add64(splat64(v147 as u64), cat_w(v587, R([vdupq_n_u32(0); 1])));
									stg_u32_o((0u64.wrapping_add((v147 as u64))) as *mut u8, v587, 1, v371, (lo::<1, 2>(v357)));
									v592 = (((v331 as u64)) as *const u32).read_unaligned();
									v593 = 8u32.wrapping_mul(v592);
									v595 = add_r(add_r(v330, splat(v593 as u32)), splat(32u32 as u32));
									stg_u64_o((0u64.wrapping_add((v147 as u64))) as *mut u8, v595, 1, v371, v567);
									v599 = (((v331 as u64)) as *const u32).read_unaligned();
									v600 = 8u32.wrapping_mul(v599);
									v602 = add_r(add_r(v330, splat(v600 as u32)), splat(40u32 as u32));
									v604 = add64(splat64(v147 as u64), cat_w(v602, R([vdupq_n_u32(0); 1])));
									v605 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(31488)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
									stg_u64_o((0u64.wrapping_add((v147 as u64))) as *mut u8, v602, 1, v371, v605);
									v607 = (((v331 as u64)) as *const u32).read_unaligned();
									v608 = 8u32.wrapping_mul(v607);
									v610 = add_r(add_r(v330, splat(v608 as u32)), splat(24u32 as u32));
									v612 = add64(splat64(v147 as u64), cat_w(v610, R([vdupq_n_u32(0); 1])));
									v613 = (((v331 as u64)) as *const u32).read_unaligned();
									v614 = 8u32.wrapping_mul(v613);
									v616 = add_r(add_r(v330, splat(v614 as u32)), splat(24u32 as u32));
									v619 = ldg_u32_o((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v371, v616), 1);
									stg_u32_o((0u64.wrapping_add((v147 as u64))) as *mut u8, v610, 1, v371, orr_r(v619, splat(1u32 as u32)));
									(v275, v276, v277, v278) = (v356, v357, v567, v533);
									break 'b20;
								} else {
									(v275, v276, v277, v278) = (v356, v357, splat64((0i64 as i64) as u64), v533);
									break 'b20;
								}
							}
						}
					}
					v279 = i76ef80cba76f4c9a(cx, fp.wrapping_add(33280), v175, v144, v170);
					v282 = add_r(v279, mul_r(splat(8u32 as u32), add_r(v180, splat(6u32 as u32))));
					v284 = add64(splat64(v144 as u64), cat_w(v282, R([vdupq_n_u32(0); 1])));
					v286 = cat_w((lo::<1, 2>(v275)), R([vdupq_n_u32(0); 1]));
					stg_u64_o((0u64.wrapping_add((v144 as u64))) as *mut u8, v282, 1, v175, orr_r(v286, shl64(cat_w((lo::<1, 2>(v276)), R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)));
					v293 = i76ef80cba76f4c9a(cx, fp.wrapping_add(33280), v175, v144, v170);
					v296 = add_r(v293, mul_r(splat(8u32 as u32), add_r(v180, splat(7u32 as u32))));
					stg_u64_o((0u64.wrapping_add((v144 as u64))) as *mut u8, v296, 1, v175, v277);
					v300 = i76ef80cba76f4c9a(cx, fp.wrapping_add(33280), v175, v144, v170);
					v303 = add_r(v300, mul_r(splat(8u32 as u32), add_r(v180, splat(8u32 as u32))));
					v305 = add64(splat64(v144 as u64), cat_w(v303, R([vdupq_n_u32(0); 1])));
					stg_u64_o((0u64.wrapping_add((v144 as u64))) as *mut u8, v303, 1, v175, cat_w(v278, R([vdupq_n_u32(0); 1])));
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `clif_f16_number`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i38bf1b9ccf10443b(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v56: R<1>;
	let mut v60: R<1>;
	'b5: {
		v2 = k;
		v13 = (l64(a0)[first(&v2) & 15] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = (l64(a1)[first(&v2) & 15] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v2) & 15] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v2, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v30 = iec5f194f25237f69(cx, fp.wrapping_add(2560), v2, a0, a1, a2, 0u32, R([{ let r = 0usize; vshlq_u32(a3.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))) }]));
			v32 = i089d5870496c1a8a(cx, fp.wrapping_add(4608), v2, a0, v30, and_r(a3, splat(1023u32 as u32)), 1u32);
			v33 = lo::<1, 2>(v32);
			v38 = lda_u32(add64(a1, splat64((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
			v40 = clt_r(v33, v38);
			v41 = and_r(v2, v40);
			v42 = bic_r(v2, v41);
			v43 = any(&v42);
			if v43 {
				v49 = ifc1e52a0a47cded1(cx, fp.wrapping_add(2560), v42, a0, a1, a2, 0u32, a3);
				v50 = lo::<1, 2>(v49);
				v51 = sub_r(v33, v38);
				v56 = lda_u32(add64(a1, splat64((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v42);
				v60 = bsl_r(v42, add_r(add_r(v38, mul_r(v51, v56)), v50), v33);
				v47 = v60;
				break 'b5;
			} else {
				v47 = v33;
				break 'b5;
			}
		} else {
			v45 = i67b19fc18cce5e01(cx, fp.wrapping_add(0), v2, v13, v17, v22, a3);
			v47 = v45;
			break 'b5;
		}
	}
	return v47;
}

/// `clif_f16_checkpoint`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i38df7c223bcd5a2f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v13: u32;
	let mut v15: R<1>;
	let mut v20: R<2>;
	let mut v23: u64;
	let mut v30: u64;
	let mut v28: u64;
	'b3: {
		v3 = k;
		v13 = i2b821173200051c5(cx, fp.wrapping_add(2048), v3, a0, a1, a2, 3u32);
		v15 = i4356ecfdc4708c04(cx, fp.wrapping_add(2048), v3, a0, a1, a2, 4u32, R([{ let r = 0usize; vshlq_u32(a3.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))) }]));
		v20 = idaf61db6e1ebc9f5(cx, fp.wrapping_add(4096), v3, a0, v15, mul_r(and_r(a3, splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32) as u32)), splat(v13 as u32)), 8u32);
		if ((v13 >= 8u32)) {
			v23 = (!0u64);
			v30 = v23;
			break 'b3;
		} else {
			v28 = 1u64.wrapping_shl(((v13.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v30 = v28;
			break 'b3;
		}
	}
	return and_r(v20, splat64(v30 as u64));
}

/// `layer_get`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i38f263d6c783b924(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v2: R<1>;
	let mut v15: u64;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v27: R<1>;
	let mut v32: i64;
	let mut v36: i64;
	let mut v38: u64;
	let mut v39: i64;
	let mut v44: i64;
	let mut v47: i64;
	'b3: {
		v2 = k;
		v15 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v17 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		if ((v15 != 0u64)) {
			{ let b = bits(&v2); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		if v17 {
			v32 = i268fd943359c15b0(cx, fp.wrapping_add(3584), v2, v18, a1.wrapping_sub(v20), a2);
			v36 = v32;
			break 'b6;
		} else {
			if ((v22 == 0u64)) {
				v38 = ib8ddacc0cc2d976c(cx, fp.wrapping_add(5120), v2, v18, 0u32, a1, a2, 0u64);
				v39 = (v38 as i64);
				v36 = v39;
				break 'b6;
			} else {
				if ((v24 == 2u32)) {
					v44 = i79a0e85f4926d8a4(cx, fp.wrapping_add(3584), v2, v22, a1.wrapping_sub(v20), a2);
					v36 = v44;
					break 'b6;
				} else {
					v47 = i068dbb0c62177c18(cx, fp.wrapping_add(3584), v2, v22, a1.wrapping_sub(v20), a2);
					v36 = v47;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `clif_f16_width`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i39024929c7ba6638(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v29: R<1>;
	let mut v30: u32;
	let mut v32: R<1>;
	let mut v36: R<1>;
	let mut v34: u32;
	'b3: {
		v0 = k;
		v9 = (l64(a0)[first(&v0) & 15] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = (l64(a1)[first(&v0) & 15] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = orr_r(v12, v16);
		v18 = (l64(a2)[first(&v0) & 15] as u64);
		v20 = eq64(a2, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			v29 = lda_u32_o(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v30 = 4u32.wrapping_mul(a3);
			v32 = and_r(R([{ let r = 0usize; vshlq_u32(v29.0[r], vdupq_n_s32(-(((v30 as u32) % 32) as i32))) }]), splat(15u32 as u32));
			v36 = v32;
			break 'b3;
		} else {
			v34 = i2b821173200051c5(cx, fp.wrapping_add(0), v0, v9, v13, v18, a3);
			v36 = splat(v34 as u32);
			break 'b3;
		}
	}
	return v36;
}


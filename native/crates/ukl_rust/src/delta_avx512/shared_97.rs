//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `order_seal_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if0542baa5e31da98(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v14: u32;
	let mut v15: u64;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	v0 = k;
	v7 = fla(cx.fp as u64 + 7424, 144);
	v8 = fla(cx.fp as u64 + 12032, 144);
	i7fcdb18a2f8fe4bb(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, a1, a2);
	v10 = fla(cx.fp as u64 + 31744, 144);
	cpy(at((cx.fp as u64 + 12032), iota(0), 144), at((cx.fp as u64 + 31744), iota(0), 144), &v0, 144);
	cpy(at((cx.fp as u64 + 7424), iota(0), 144), at((cx.fp as u64 + 12032), iota(0), 144), &v0, 144);
	v14 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v15 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v14);
	v16 = fla(cx.fp as u64 + 7560, 144);
	v17 = cne_r(ld_u8(((cx.fp as u64 + 7560)) as *const u8, iota(0), 144), R([vdupq_n_u32(0); 1]));
	v18 = v17;
	v19 = bic_r(v0, v18);
	return bsl_r(v19, splat(1u32 as u32), splat(0u32 as u32));
}

/// `wv_held_before`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if0766ad5c08ccfe3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<1>, a8: R<1>, a9: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	v0 = k;
	v18 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a9), splat(2u32 as u32))));
	v21 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v0, v18), 1);
	v22 = i7b86c32bba7f19de(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2, a3, a4, a5, a6, a7, a8, v21);
	return v22;
}

/// `src_rank`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if07d1125ec7a1cc4(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v24: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	v1 = k;
	v7 = 0u32;
	v11 = and_r(a2, splat(((!63u32)) as u32));
	v12 = add_r(v11, splat(64u32 as u32));
	v14 = clt_r(v12, a1);
	v15 = bic_r(v1, v14);
	v16 = bsl_r(v15, a1, v12);
	(v18, v19, v20, v21) = (v1, v11, splat(v7 as u32), v11);
	'l1: loop {
		'b6: {
			v22 = any(&v18);
			if v22 {
				v27 = clt_r(v19, v16);
				v28 = and_r(v18, v27);
				v29 = any(&v28);
				if v29 {
					'b9: {
						v32 = cne_r(v19, a2);
						v33 = v32;
						v34 = and_r(v28, v33);
						v35 = any(&v34);
						if v35 {
							v38 = ie018804718af464b(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v34, a0, v19, a2);
							v39 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v38.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
							v40 = ceq_r(v38, splat((0i64 as i32) as u32));
							v44 = bsl_r(v34, orr_r(v39, and_r(v40, clt_r(v19, a2))), v32);
							v47 = v44;
							break 'b9;
						} else {
							v47 = v32;
							break 'b9;
						}
					}
					v48 = v47;
					v49 = and_r(v28, v48);
					v50 = bic_r(v28, v48);
					v52 = bsl_r(v50, splat(0u32 as u32), bsl_r(v49, splat(1u32 as u32), v20));
					v54 = bsl_r(v28, add_r(v21, v52), v21);
					if v29 {
						v57 = bsl_r(v28, add_r(v19, splat(1u32 as u32)), v19);
						(v18, v19, v20, v21) = (v28, v57, v52, v54);
						continue 'l1;
					} else {
						v24 = v54;
						break 'b6;
					}
				} else {
					v24 = v21;
					break 'b6;
				}
			} else {
				v24 = v21;
				break 'b6;
			}
		}
		return v24;
	}
}

/// `probe_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if08aec889a52c5de(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: i64) {
	let mut v0: R<1>;
	let mut v6: u64;
	let mut v7: u64;
	let mut v9: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v17: u64;
	let mut v19: u64;
	v0 = k;
	v6 = (cx.fp as u64 + 6400);
	v7 = (cx.fp as u64 + 17664);
	ibbf0c3036f5b2256(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v0, a0, a1);
	v9 = (cx.fp as u64 + 57856);
	{ let f = [(v9 as u64); 16]; core::ptr::copy(f[first(&v0)] as *const u8, (v7 as u64) as *mut u8, 352); }
	{ let f = [(v7 as u64); 16]; core::ptr::copy(f[first(&v0)] as *const u8, (v6 as u64) as *mut u8, 352); }
	v12 = (cx.fp as u64 + 6700);
	(((v12 as u64)) as *mut u32).write_unaligned(1u32);
	v14 = (cx.fp as u64 + 6680);
	(((v14 as u64)) as *mut u64).write_unaligned(((a2 as u64)));
	v17 = (cx.fp as u64 + 6664);
	(((v17 as u64)) as *mut i64).write_unaligned(a3);
	v19 = (cx.fp as u64 + 29184);
	{ let f = [(v6 as u64); 16]; core::ptr::copy(f[first(&v0)] as *const u8, (v19 as u64) as *mut u8, 352); }
	return ;
}

/// `ukl_stc_u32`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if0992b9e795ea068(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>) {
	let mut v2: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v20: R<2>;
	let mut v25: bool;
	'b3: {
		v2 = k;
		v14 = ceq_r(and_r((lo::<1, 2>(and_r(add64(splat64(((a0 as u64)) as u64), a1), splat64(7u64 as u64)))), splat(3u32 as u32)), splat(0u32 as u32));
		v15 = and_r(v2, v14);
		v16 = bic_r(v2, v14);
		v17 = any(&v15);
		if v17 {
			v20 = add64(splat64(a0 as u64), a1);
			sta_u32(v20, v15, (lo::<1, 2>(a2)));
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v25 = any(&v16);
	if v25 {
		i00aaa0637410a674(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v16, a0, a1, a2, 32u32);
		return ;
	} else {
		return ;
	}
}

/// `sk_label_slot`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if0c6b6f72458a80c(cx: Cx, k: R<1>, a0: u64, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: u64;
	let mut v13: u32;
	let mut v15: R<2>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: u64;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v42: R<1>;
	v1 = k;
	v11 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
	v13 = ((v11 as u32)).wrapping_sub(1u32);
	v15 = i5a040fc981a5d854(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, 0u64, 0u32, a1);
	v17 = and_r((lo::<1, 2>(v15)), splat(v13 as u32));
	(v19, v20) = (v1, v17);
	'l1: loop {
		v21 = any(&v19);
		if v21 {
			v23 = a0.wrapping_add(18768u64);
			v27 = add64(add64(splat64(v23 as u64), mul64(cat_w(v20, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64))), splat64(0u64 as u64));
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

/// `phase_ixopen`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if0f41ffbd3aedecf(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v2: R<1>;
	let mut v7: u32;
	let mut v8: R<1>;
	let mut v26: u64;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: u32;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v45: u64;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v80: u64;
	let mut v82: R<2>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v60: R<1>;
	let mut v61: u64;
	let mut v62: u32;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v94: R<1>;
	let mut v97: u64;
	let mut v99: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v116: u64;
	let mut v117: u32;
	let mut v121: R<1>;
	let mut v124: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v125: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v134: R<1>;
	let mut v135: u32;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: u64;
	let mut v169: u32;
	let mut v173: u32;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: u32;
	let mut v182: u16;
	let mut v183: u32;
	let mut v184: u64;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v152: R<1>;
	let mut v156: R<1>;
	let mut v157: u32;
	let mut v201: R<1>;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v264: R<1>;
	let mut v213: u64;
	let mut v214: u32;
	let mut v217: R<1>;
	let mut v218: u64;
	let mut v219: u32;
	let mut v223: u32;
	let mut v224: R<1>;
	let mut v228: R<1>;
	let mut v226: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v241: R<1>;
	let mut v243: R<2>;
	let mut v244: u32;
	let mut v248: R<1>;
	let mut v249: u32;
	let mut v252: R<1>;
	let mut v253: u32;
	let mut v255: R<1>;
	let mut v256: u32;
	let mut v258: R<1>;
	let mut v259: u32;
	v2 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 1]);
	v26 = (cx.fp as u64 + 256);
	{ let f = [(a1 as u64); 16]; core::ptr::copy(f[first(&v2)] as *const u8, (v26 as u64) as *mut u8, 472); }
	(v29, v30, v31, v32, v33, v34) = (v2, splat(0u32 as u32), v8, splat(v7 as u32), splat(v7 as u32), splat(v7 as u32));
	'l1: loop {
		v35 = any(&v29);
		if v35 {
			v37 = (((v26 as u64)) as *const u32).read_unaligned();
			v39 = clt_r(v30, splat(v37 as u32));
			v40 = and_r(v29, v39);
			v41 = any(&v40);
			if v41 {
				v44 = ic18e96fb0b877668(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v40, splat64(a0 as u64), splat64(v26 as u64), v30);
				v45 = v26.wrapping_add(16u64);
				v46 = cat_w(v30, R([vdupq_n_u32(0); 1]));
				v47 = mul64(v46, splat64(4u64 as u64));
				v49 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, ix_on(v40, v30), 4);
				v50 = add_r(v44, splat(0u32 as u32));
				{ let i = words1(v50); stj_u32(v40, v49, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				(v56, v57) = (v40, splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v58 = any(&v56);
						if v58 {
							v69 = clt_r(v57, v49);
							v70 = and_r(v56, v69);
							v71 = any(&v70);
							if v71 {
								v76 = add64(add64(splat64(a0 as u64), cat_w(v44, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
								v79 = add64(v76, cat_w(mul_r(splat(2u32 as u32), v57), R([vdupq_n_u32(0); 1])));
								v80 = v26.wrapping_add(56u64);
								v82 = add64(splat64(v80 as u64), mul64(v46, splat64(32u64 as u64)));
								v86 = lda_u32(add64(v82, mul64(cat_w(v57, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v70);
								sta_u16(v79, v70, and_r(v86, splat(0xffff)));
								v89 = bic_r(v70, v31);
								v90 = any(&v89);
								if v90 {
									v94 = bsl_r(v89, add_r(v57, splat(1u32 as u32)), v57);
									(v56, v57) = (v89, v94);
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
						v60 = bic_r(v40, v31);
						v61 = (cx.fp as u64 + 260);
						v62 = (((base_on(&v60, (v61 as u64)) as u64)) as *const u32).read_unaligned();
						v64 = cge_r(v30, splat(v62 as u32));
						v65 = and_r(v60, v64);
						v66 = any(&v65);
						if v66 {
							'b19: {
								v97 = v26.wrapping_add(36u64);
								v99 = ld_u32((0u64.wrapping_add((v97 as u64))) as *const u8, ix_on(v65, v30), 4);
								v102 = cne_r(and_r(v99, splat(2u32 as u32)), splat(0u32 as u32));
								v103 = and_r(v65, v102);
								v104 = bic_r(v65, v102);
								v105 = any(&v103);
								if v105 {
									v116 = (cx.fp as u64 + 476);
									v117 = (((v116 as u64)) as *const u32).read_unaligned();
									v121 = bsl_r(v103, splat(v117.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0) as u32), v32);
									v124 = v121;
									break 'b19;
								} else {
									v124 = v32;
									break 'b19;
								}
							}
							v125 = bsl_r(v104, splat(0u32 as u32), v124);
							v128 = cne_r(and_r(v99, splat(4u32 as u32)), splat(0u32 as u32));
							v129 = and_r(v65, v128);
							v130 = bic_r(v65, v128);
							v131 = (cx.fp as u64 + 476);
							v132 = (((base_on(&v129, (v131 as u64)) as u64)) as *const u32).read_unaligned();
							v134 = bsl_r(v130, splat(0u32 as u32), bsl_r(v129, splat(v132 as u32), v33));
							v135 = (((v131 as u64)) as *const u32).read_unaligned();
							v137 = i51d8653eda2a1eff(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v65, a2, 1u32, splat(4u32.wrapping_mul(v135) as u32), splat(8u32 as u32));
							v139 = i7caa12d1a3f24fa3(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v65, a2, 1u32, mul_r(splat(8u32 as u32), v125), 8u32);
							v140 = i7caa12d1a3f24fa3(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v65, a2, 1u32, v134, 8u32);
							v141 = ceq_r(v137, splat(4294967295u32 as u32));
							v143 = orr_r(v141, ceq_r(v139, splat(4294967295u32 as u32)));
							v146 = orr_r(v143, ceq_r(v140, splat(4294967295u32 as u32)));
							v147 = and_r(v65, v146);
							v148 = orr_r(v31, v147);
							v149 = bic_r(v65, v148);
							v150 = any(&v149);
							if v150 {
								v152 = add_r(v44, splat(4u32 as u32));
								{ let i = words1(v152); stj_u32(v149, splat(2u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v156 = add_r(v44, splat(40u32 as u32));
								v157 = (((v131 as u64)) as *const u32).read_unaligned();
								ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v149, a0, v156, v137, splat(v157 as u32), 4u32);
								ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v149, a0, add_r(v44, splat(56u32 as u32)), v139, v125, 8u32);
								ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v149, a0, add_r(v44, splat(72u32 as u32)), v140, v134, 1u32);
								(v108, v109, v110, v111) = (v149, v148, v125, v134);
								break 'b18;
							} else {
								(v108, v109, v110, v111) = (v8, v148, v125, v134);
								break 'b18;
							}
						} else {
							(v108, v109, v110, v111) = (v8, v31, v32, v33);
							break 'b18;
						}
					}
					'b26: {
						v112 = bic_r(v60, v108);
						v113 = bic_r(v112, v109);
						v114 = any(&v113);
						if v114 {
							'b27: {
								v165 = ceq_r(v49, splat(1u32 as u32));
								v166 = v165;
								v167 = and_r(v113, v166);
								v168 = (cx.fp as u64 + 472);
								v169 = (((base_on(&v167, (v168 as u64)) as u64)) as *const u32).read_unaligned();
								v173 = (((base_on(&v167, (a0.wrapping_add(((v169.wrapping_add(32u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v175 = and_r(v165, splat(if ((v173 == 1u32)) { u32::MAX } else { 0 }));
								v176 = v175;
								v177 = and_r(v113, v176);
								v178 = (((base_on(&v177, (v168 as u64)) as u64)) as *const u32).read_unaligned();
								v182 = (((base_on(&v177, (a0.wrapping_add(((v178 as u64))).wrapping_add(16u64) as u64)) as u64)) as *const u16).read_unaligned();
								v183 = (v182 as u32);
								v184 = v26.wrapping_add(56u64);
								v188 = ld_u32(base_on(&v177, 0u64.wrapping_add((v184 as u64)).wrapping_add(0u64)), ix_on(v177, v30), 32);
								v191 = and_r(v175, ceq_r(splat(v183 as u32), v188));
								v192 = and_r(v113, v191);
								v193 = any(&v192);
								if v193 {
									v201 = add_r(v44, splat(4u32 as u32));
									{ let i = words1(v201); stj_u32(v192, splat(1u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v205 = orr_r(v108, v192);
									v208 = v205;
									break 'b27;
								} else {
									v208 = v108;
									break 'b27;
								}
							}
							v209 = bic_r(v113, v208);
							v210 = bic_r(v209, v109);
							v211 = any(&v210);
							if v211 {
								'b34: {
									v213 = (cx.fp as u64 + 484);
									v214 = (((v213 as u64)) as *const u32).read_unaligned();
									v217 = i51d8653eda2a1eff(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v210, a2, 1u32, splat(4u32.wrapping_mul(v214.wrapping_add(1u32)) as u32), splat(8u32 as u32));
									v218 = (cx.fp as u64 + 476);
									v219 = (((v218 as u64)) as *const u32).read_unaligned();
									if ((v219 > 1u32)) {
										v223 = (((v218 as u64)) as *const u32).read_unaligned();
										v224 = bsl_r(v210, splat(v223 as u32), v34);
										v228 = v224;
										break 'b34;
									} else {
										v226 = bsl_r(v210, splat(1u32 as u32), v34);
										v228 = v226;
										break 'b34;
									}
								}
								v230 = i7caa12d1a3f24fa3(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v210, a2, 1u32, mul_r(splat(8u32 as u32), v228), 8u32);
								v231 = ceq_r(v217, splat(4294967295u32 as u32));
								v234 = orr_r(v231, ceq_r(v230, splat(4294967295u32 as u32)));
								v235 = and_r(v210, v234);
								v236 = orr_r(v109, v235);
								v237 = bic_r(v210, v208);
								v238 = bic_r(v237, v236);
								v239 = any(&v238);
								if v239 {
									v241 = add_r(v44, splat(24u32 as u32));
									v243 = add64(splat64(a0 as u64), cat_w(v241, R([vdupq_n_u32(0); 1])));
									v244 = (((v213 as u64)) as *const u32).read_unaligned();
									{ let i = words1(v241); stj_u64(v238, splat64(((v244.wrapping_sub(1u32) as u64)) as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v248 = add_r(v44, splat(32u32 as u32));
									v249 = (((v213 as u64)) as *const u32).read_unaligned();
									ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v238, a0, v248, v217, splat(v249.wrapping_add(1u32) as u32), 4u32);
									v252 = add_r(v44, splat(40u32 as u32));
									v253 = (((v218 as u64)) as *const u32).read_unaligned();
									ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v238, a0, v252, v230, splat(v253 as u32), 4u32);
									v255 = add_r(v44, splat(48u32 as u32));
									v256 = (((v218 as u64)) as *const u32).read_unaligned();
									v258 = add_r(v230, splat(4u32.wrapping_mul(v256) as u32));
									v259 = (((v218 as u64)) as *const u32).read_unaligned();
									ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v238, a0, v255, v258, splat(v259 as u32), 4u32);
									(v196, v197) = (v236, v228);
									break 'b26;
								} else {
									(v196, v197) = (v236, v228);
									break 'b26;
								}
							} else {
								(v196, v197) = (v109, v34);
								break 'b26;
							}
						} else {
							(v196, v197) = (v109, v34);
							break 'b26;
						}
					}
					v198 = bic_r(v40, v196);
					v199 = any(&v198);
					if v199 {
						v264 = bsl_r(v198, add_r(v30, splat(1u32 as u32)), v30);
						(v29, v30, v31, v32, v33, v34) = (v198, v264, v196, v110, v111, v197);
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

/// `order_passes_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if0fd24c4e629206a(cx: Cx) {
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
	ib79864c51ce9f5f4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `sk_vput`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if11fbbc777158c4f(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64) -> u32 {
	let mut v2: R<1>;
	let mut v9: u32;
	let mut v10: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v11: u32;
	let mut v13: u64;
	let mut v17: bool;
	let mut v21: u32;
	let mut v23: u64;
	let mut v29: u64;
	'b4: {
		v2 = k;
		if ((a2 >= 128u64)) {
			(v9, v10) = (a1, a2);
			'l3: loop {
				v11 = v9.wrapping_add(1u32);
				v13 = a0.wrapping_add(((v9 as u64)));
				(((v13 as u64)) as *mut u8).write_unaligned(((((v10 | 128u64)) as u8)));
				v17 = any(&v2);
				if v17 {
					v29 = v10.wrapping_shr(7u64 as u32);
					if v17 {
						if ((v29 >= 128u64)) {
							(v9, v10) = (v11, v29);
							continue 'l3;
						} else {
							(v19, v20) = (v11, v29);
							break 'b4;
						}
					} else {
						(v19, v20) = (v11, v29);
						break 'b4;
					}
				} else {
					(v19, v20) = (v11, v10);
					break 'b4;
				}
			}
		} else {
			(v19, v20) = (a1, a2);
			break 'b4;
		}
	}
	v21 = v19.wrapping_add(1u32);
	v23 = a0.wrapping_add(((v19 as u64)));
	(((v23 as u64)) as *mut u8).write_unaligned(((v20 as u8)));
	return v21;
}

/// `clif_f16_start`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if123c3cc96167612(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v37: R<1>;
	let mut v35: R<1>;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0)] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v0)] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v0, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v24 = idece3e8ee54aac7f(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v29 = lda_u32(add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v31 = clt_r(v24, v29);
			v32 = bic_r(v0, v31);
			v33 = bsl_r(v32, v29, v24);
			v37 = v33;
			break 'b3;
		} else {
			v35 = i8ec7e98e00f81ec7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, v17, a3);
			v37 = v35;
			break 'b3;
		}
	}
	return v37;
}

/// `wv_run_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if164e9b0e1239784(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v32: R<2>;
	'b3: {
		v0 = k;
		v9 = (l64(a0)[first(&v0)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = (l64(a1)[first(&v0)] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			v20 = lda_u64(a1, v0);
			v22 = lda_u32(add64(a1, splat64(24u64 as u64)), v0);
			v27 = lda_u32(add64(v20, mul64(cat_w(add_r(v22, a2), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v0);
			v28 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v0, a0, v27);
			v30 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v0, v28, and_r(a3, splat(268435455u32 as u32)), a4);
			v34 = v30;
			break 'b3;
		} else {
			v32 = i36deb95b7157b0dd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v9, v13, a2, a3, a4);
			v34 = v32;
			break 'b3;
		}
	}
	return v34;
}

/// `state_first`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if1a17fa33deb1494(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v11: R<1>;
	v0 = k;
	v5 = fla(cx.fp as u64 + 6400, 352);
	v6 = fla(cx.fp as u64 + 17664, 352);
	i0dc98b8be465136f(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v0, a0, a1, a2, a3);
	v8 = fla(cx.fp as u64 + 58880, 352);
	cpy(at((cx.fp as u64 + 17664), iota(0), 352), at((cx.fp as u64 + 58880), iota(0), 352), &v0, 352);
	cpy(at((cx.fp as u64 + 6400), iota(0), 352), at((cx.fp as u64 + 17664), iota(0), 352), &v0, 352);
	v11 = i338a55e5292903b3(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v0, v5);
	return v11;
}

/// `consolidate_seal_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if1b18e1ffe2ccbaa(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v34: u32;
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
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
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
					sta_u32(v61, v64, splat(0u32 as u32));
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
					(v72, v73, v74) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v80 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v114 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v110 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v112 = bsl_r(v53, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v114 = v112;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, v114, v73);
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								(v102, v103) = (v117, v115);
								break 'b18;
							} else {
								(v102, v103) = (splat(if v88 { u32::MAX } else { 0 }), v73);
								break 'b18;
							}
						}
						'b22: {
							v104 = v102;
							v105 = and_r(v53, v104);
							v106 = any(&v105);
							if v106 {
								v122 = v81.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v104);
							if v106 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words1(v136)[first(&v53)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
						if v54 {
							v140 = v72.wrapping_add(1u32);
							if v54 {
								if ((v140 < v43)) {
									(v72, v73, v74) = (v140, v103, v136);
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

/// `rl_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if1f2063f8d3cb79c(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: u32;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v19: R<1>;
	let mut v27: bool;
	let mut v35: u32;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v61: R<1>;
	'b4: {
		v1 = k;
		v6 = 0u32;
		v12 = ceq_r(a1, splat(0u32 as u32));
		v13 = and_r(v1, v12);
		v14 = bic_r(v1, v13);
		v15 = any(&v14);
		if v15 {
			(v21, v22, v23, v24, v25, v26) = (v14, splat(0u32 as u32), splat(v6 as u32), splat(v6 as u32), splat(4294967295u32 as u32), v13);
			'l3: loop {
				'b9: {
					v27 = any(&v21);
					if v27 {
						v35 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v36 = bsl_r(v21, splat(v35 as u32), v23);
						v38 = clt_r(v22, v36);
						v39 = and_r(v21, v38);
						v40 = any(&v39);
						if v40 {
							v46 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v22), splat(0u32 as u32))));
							v49 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v39, v46), 1);
							v50 = bsl_r(v39, v49, v24);
							v52 = ceq_r(v50, a1);
							v53 = and_r(v39, v52);
							v54 = bsl_r(v53, v22, v25);
							v55 = orr_r(v26, v53);
							v56 = bic_r(v39, v55);
							v57 = any(&v56);
							if v57 {
								v61 = bsl_r(v56, add_r(v22, splat(1u32 as u32)), v22);
								(v21, v22, v23, v24, v25, v26) = (v56, v61, v36, v50, v54, v55);
								continue 'l3;
							} else {
								(v29, v30) = (v55, v54);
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
				v31 = bic_r(v14, v29);
				v32 = bsl_r(v31, splat(4294967295u32 as u32), v30);
				v19 = v32;
				break 'b4;
			}
		} else {
			v19 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v19;
}

/// `ic_lower_bound`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if2065f961cc2fef9(cx: Cx, k: R<1>, a0: u64, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: u32;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	v1 = k;
	v8 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	(v10, v11, v12) = (v1, splat(0u32 as u32), splat(v8 as u32));
	'l1: loop {
		v13 = any(&v10);
		if v13 {
			v16 = clt_r(v11, v12);
			v17 = and_r(v10, v16);
			v18 = any(&v17);
			if v18 {
				v22 = R(core::array::from_fn(|r| vshlq_u32(add_r(v11, v12).0[r], vdupq_n_s32(-1))));
				v23 = i15f4a15dea194d71(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v17, splat64(a0 as u64), v22);
				v25 = lt64s(v23, a1);
				v26 = and_r(v17, v25);
				v27 = bic_r(v17, v25);
				v29 = bsl_r(v26, add_r(v22, splat(1u32 as u32)), v11);
				v30 = bsl_r(v27, v22, v12);
				(v10, v11, v12) = (v17, v29, v30);
				continue 'l1;
			} else {
				return v11;
			}
		} else {
			return v11;
		}
	}
}

/// `k0_item`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if216cbdc8c591801(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<1>, a4: R<2>, a5: R<2>) -> R<1> {
	let mut v8: R<1>;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: u64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: u64;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: u32;
	let mut v43: R<2>;
	let mut v44: u64;
	let mut v46: R<2>;
	let mut v48: u32;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: u64;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: u64;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v90: R<2>;
	let mut v94: R<2>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v106: R<2>;
	let mut v109: R<2>;
	let mut v111: R<1>;
	let mut v114: R<2>;
	let mut v116: R<1>;
	let mut v119: R<2>;
	let mut v121: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v132: R<1>;
	'b5: {
		v8 = k;
		v25 = (l64(a0)[first(&v8)] as u64);
		v27 = eq64(a0, splat64(v25 as u64));
		v28 = bic_r(v8, v27);
		v29 = (l64(a4)[first(&v8)] as u64);
		v31 = eq64(a4, splat64(v29 as u64));
		v32 = bic_r(v8, v31);
		v33 = orr_r(v28, v32);
		v34 = (l64(a5)[first(&v8)] as u64);
		v36 = eq64(a5, splat64(v34 as u64));
		v37 = bic_r(v8, v36);
		v38 = orr_r(v33, v37);
		v39 = any(&v38);
		if v39 {
			'b6: {
				v42 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v43 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v8, a0, splat(v42 as u32));
				v44 = (((a2 as u64)) as *const u64).read_unaligned();
				v46 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, splat(((v44 as u32)) as u32));
				v48 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v49 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v8, a0, splat(v48 as u32));
				v51 = lda_u64(add64(v46, splat64(328u64 as u64)), v8);
				v52 = lo::<1, 2>(v51);
				v55 = add_r(splat(400u32 as u32), mul_r(splat(4u32 as u32), add_r(v52, splat(1u32 as u32))));
				v59 = add64(v43, cat_w(add_r(splat(400u32 as u32), mul_r(splat(4u32 as u32), v52)), R([vdupq_n_u32(0); 1])));
				v60 = lda_u32(v59, v8);
				v62 = add_r(v55, mul_r(splat(32u32 as u32), v60));
				v63 = mul_r(splat(2u32 as u32), a3);
				v69 = lda_u32(add64(v43, cat_w(add_r(v62, mul_r(splat(4u32 as u32), add_r(v63, splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v8);
				sta_u32(a5, v8, v69);
				v71 = lda_u32(a5, v8);
				v72 = fla(cx.fp as u64 + 7936, 168);
				v73 = (l64(v46)[first(&v8)] as u64);
				v75 = eq64(v46, splat64(v73 as u64));
				v76 = bic_r(v8, v75);
				v77 = orr_r(v28, v76);
				v78 = (l64(v49)[first(&v8)] as u64);
				v80 = eq64(v49, splat64(v78 as u64));
				v81 = bic_r(v8, v80);
				v82 = orr_r(v77, v81);
				v83 = any(&v82);
				if v83 {
					i220ac9354d16e072(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v8, a0, v46, v49, v71);
					v90 = fla(cx.fp as u64 + 25600, 168);
					cpy(at((cx.fp as u64 + 7936), iota(0), 168), at((cx.fp as u64 + 25600), iota(0), 168), &v8, 168);
					break 'b6;
				} else {
					i6388ad1f10de0491(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v8, v25, v73, v78, v71);
					v94 = fla(cx.fp as u64 + 25600, 168);
					cpy(at((cx.fp as u64 + 7936), iota(0), 168), at((cx.fp as u64 + 25600), iota(0), 168), &v8, 168);
					break 'b6;
				}
			}
			cpy(l64(a4), at((cx.fp as u64 + 7936), iota(0), 168), &v8, 168);
			v98 = add64(a4, splat64(168u64 as u64));
			v99 = lda_u32(a5, v8);
			v106 = lda_u64(add64(v46, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v99), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v8);
			sta_u64(v98, v8, v106);
			v109 = add64(a4, splat64(176u64 as u64));
			v111 = lda_u32(add64(v43, splat64(384u64 as u64)), v8);
			sta_u64(v109, v8, cat_w(v111, R([vdupq_n_u32(0); 1])));
			v114 = add64(a4, splat64(184u64 as u64));
			v116 = lda_u32(add64(v43, splat64(388u64 as u64)), v8);
			sta_u64(v114, v8, cat_w(v116, R([vdupq_n_u32(0); 1])));
			v119 = add64(a4, splat64(192u64 as u64));
			v121 = lda_u32(add64(v43, splat64(392u64 as u64)), v8);
			sta_u64(v119, v8, cat_w(v121, R([vdupq_n_u32(0); 1])));
			v124 = lda_u32(v59, v8);
			v126 = add_r(v55, mul_r(splat(32u32 as u32), v124));
			v132 = lda_u32(add64(v43, cat_w(add_r(v126, mul_r(splat(4u32 as u32), add_r(v63, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v8);
			v87 = v132;
			break 'b5;
		} else {
			v85 = i998315ba69462841(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, v25, a1, a2, a3, v29, v34);
			v87 = v85;
			break 'b5;
		}
	}
	return v87;
}

/// `wave_retract_header`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if21e9fda7dcdfed7(cx: Cx) {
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
	i4a09ac4d43380d5c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `text_hex`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if24c8772202b89ac(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v11: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v22: u8;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v38: R<1>;
	let mut v47: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v102: R<1>;
	'b4: {
		v4 = k;
		v11 = 0u32;
		v17 = clt_r(splat(a1 as u32), a2);
		v18 = v17;
		v19 = and_r(v4, v18);
		v22 = (((base_on(&v19, (a0.wrapping_add(((a1 as u64))) as u64)) as u64)) as *const u8).read_unaligned();
		v26 = and_r(v17, splat(if ((((v22 as i32)) == (43i64 as i32))) { u32::MAX } else { 0 }));
		v27 = and_r(v4, v26);
		v29 = bsl_r(v27, splat(a1.wrapping_add(1u32) as u32), splat(a1 as u32));
		v31 = ceq_r(v29, a2);
		v32 = and_r(v4, v31);
		v33 = bic_r(v4, v32);
		v34 = any(&v33);
		if v34 {
			(v40, v41, v42, v43, v44, v45, v46) = (v33, v29, splat(v11 as u32), splat(v11 as u32), splat(4294967295u32 as u32), v32, splat64(0u64 as u64));
			'l3: loop {
				'b9: {
					v47 = any(&v40);
					if v47 {
						v57 = clt_r(v41, a2);
						v58 = and_r(v40, v57);
						v59 = any(&v58);
						if v59 {
							v64 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v58, v41), 1);
							v65 = v64;
							v66 = sub_r(v65, splat(48u32 as u32));
							v68 = clt_r(v66, splat(10u32 as u32));
							v69 = and_r(v58, v68);
							v70 = bic_r(v58, v68);
							v71 = bsl_r(v69, v66, v42);
							v73 = sub_r(orr_r(v65, splat(32u32 as u32)), splat(97u32 as u32));
							v75 = clt_r(v73, splat(6u32 as u32));
							v76 = and_r(v70, v75);
							v77 = bic_r(v70, v75);
							v80 = bsl_r(v77, splat(16u32 as u32), bsl_r(v76, add_r(v73, splat(10u32 as u32)), v43));
							v81 = bsl_r(v70, v80, v71);
							v83 = ceq_r(v81, splat(16u32 as u32));
							v84 = and_r(v58, v83);
							v85 = bsl_r(v84, splat(4294967295u32 as u32), v44);
							v86 = orr_r(v45, v84);
							v87 = bic_r(v58, v86);
							v88 = mul64(v46, splat64(16u64 as u64));
							v91 = bsl_w(v87, add64(v88, cat_w(v81, R([vdupq_n_u32(0); 1]))), v46);
							v93 = lt64(splat64(4294967295u64 as u64), v91);
							v94 = and_r(v87, v93);
							v95 = bsl_r(v94, splat(4294967295u32 as u32), v85);
							v96 = orr_r(v86, v94);
							v97 = bic_r(v58, v96);
							v98 = any(&v97);
							if v98 {
								v102 = bsl_r(v97, add_r(v41, splat(1u32 as u32)), v41);
								(v40, v41, v42, v43, v44, v45, v46) = (v97, v102, v81, v80, v95, v96, v91);
								continue 'l3;
							} else {
								(v49, v50, v51) = (v96, v91, v95);
								break 'b9;
							}
						} else {
							(v49, v50, v51) = (v45, v46, v44);
							break 'b9;
						}
					} else {
						(v49, v50, v51) = (v45, v46, v44);
						break 'b9;
					}
				}
				v52 = bic_r(v33, v49);
				v54 = bsl_r(v52, (lo::<1, 2>(v50)), v51);
				v38 = v54;
				break 'b4;
			}
		} else {
			v38 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v38;
}

/// `consolidate_places_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if28cc4e309e1c918(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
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
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 16], &v61, 176);
				v69 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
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
								v145 = ib077de04aa2f440a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v61)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_col_sealed`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if2a6487992fad5c1(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v8: R<1>;
	let mut v12: R<1>;
	let mut v14: u32;
	let mut v15: u64;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v41: R<2>;
	let mut v44: R<1>;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: u32;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v97: R<2>;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v106: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v137: R<2>;
	let mut v143: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v161: R<2>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v168: R<2>;
	let mut v138: R<2>;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v179: R<2>;
	let mut v183: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v169: bool;
	let mut v201: R<2>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v212: R<2>;
	let mut v218: R<1>;
	let mut v220: R<2>;
	let mut v225: R<2>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v232: R<2>;
	let mut v236: R<1>;
	let mut v237: R<2>;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v247: R<1>;
	let mut v248: R<2>;
	let mut v251: R<2>;
	let mut v213: R<2>;
	let mut v254: R<1>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<1>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<1>;
	let mut v273: R<2>;
	let mut v252: bool;
	let mut v264: R<2>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: bool;
	let mut v367: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v281: R<1>;
	let mut v283: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v289: R<2>;
	let mut v293: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v311: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: R<1>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v330: R<2>;
	let mut v332: R<1>;
	let mut v334: R<1>;
	let mut v336: R<1>;
	let mut v339: R<2>;
	let mut v343: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v355: R<2>;
	let mut v373: R<1>;
	let mut v374: R<2>;
	let mut v378: R<2>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v387: R<1>;
	let mut v389: R<1>;
	let mut v391: R<1>;
	let mut v394: R<2>;
	let mut v398: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v408: R<2>;
	let mut v409: R<1>;
	let mut v412: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v417: R<1>;
	let mut v418: R<2>;
	let mut v420: R<1>;
	let mut v422: R<1>;
	let mut v424: R<1>;
	let mut v427: R<2>;
	let mut v431: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v443: R<2>;
	let mut v446: R<2>;
	let mut v368: R<2>;
	let mut v323: R<2>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: bool;
	let mut v447: bool;
	let mut v452: R<1>;
	let mut v453: R<2>;
	let mut v457: R<2>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: R<2>;
	let mut v467: R<1>;
	let mut v468: R<2>;
	let mut v469: R<1>;
	let mut v472: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v477: R<1>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v486: R<1>;
	let mut v488: R<1>;
	let mut v490: R<1>;
	let mut v493: R<2>;
	let mut v497: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v507: R<2>;
	let mut v509: R<2>;
	let mut v511: R<1>;
	let mut v513: R<1>;
	let mut v515: R<1>;
	let mut v518: R<2>;
	let mut v522: R<2>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v537: R<2>;
	let mut v542: R<2>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: R<2>;
	let mut v550: R<1>;
	let mut v552: R<1>;
	let mut v554: R<1>;
	let mut v557: R<2>;
	let mut v561: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v571: R<2>;
	let mut v574: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	'b5: {
		v8 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v14 = 0u32;
		v15 = 0u64;
		v35 = (l64(a0)[first(&v8)] as u64);
		v37 = eq64(a0, splat64(v35 as u64));
		v38 = bic_r(v8, v37);
		v39 = any(&v38);
		if v39 {
			v41 = cat_w(a2, R([vdupq_n_u32(0); 1]));
			v44 = lda_u32(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 1]))), v8);
			v48 = lda_u32(add64(a0, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v8);
			v49 = cat_w(v48, R([vdupq_n_u32(0); 1]));
			v53 = lda_u64(add64(a0, cat_w(add_r(a1, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v8);
			v57 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v48, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64));
			v61 = cne_r(and_r(ge64(v49, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
			v62 = bic_r(v8, v61);
			v63 = bsl_w(v62, v57, splat64(18446744073709551615u64 as u64));
			v67 = cne_r(and_r(ceq_r(v44, splat(0u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
			v68 = and_r(v8, v67);
			v69 = bic_r(v8, v67);
			v70 = bsl_w(v68, v53, splat64(0u64 as u64));
			v71 = any(&v69);
			if v71 {
				'b8: {
					v77 = add_r(a1, splat(48u32 as u32));
					v80 = lda_u32(add64(a0, cat_w(v77, R([vdupq_n_u32(0); 1]))), v69);
					v82 = v80;
					v83 = (18446744073709551608u64 as u32);
					v84 = and_r(v77, splat(v83 as u32));
					v87 = bsl_r(v69, add_r(v84, mul_r(v82, splat(8u32 as u32))), splat(0u32 as u32));
					v91 = cne_r(and_r(ceq_r(v44, splat(1u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
					v92 = and_r(v69, v91);
					v93 = bic_r(v69, v91);
					v94 = any(&v92);
					if v94 {
						v97 = mul64(v41, v49);
						v99 = lo::<1, 2>(shr64(v97, (6u64 as u32) % 64));
						v101 = and_r((lo::<1, 2>(v97)), splat(63u32 as u32));
						v103 = add_r(v87, R(core::array::from_fn(|r| vshlq_u32(v99.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
						v106 = lda_u64(add64(a0, cat_w(v103, R([vdupq_n_u32(0); 1]))), v92);
						v110 = lda_u64(add64(a0, cat_w(add_r(v103, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v92);
						v113 = shrv64(v106, and_r(lo::<1, 2>(cat_w(and_r(v101, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
						v114 = shl64(v110, (1u64 as u32) % 64);
						v122 = bsl_w(v92, add64(v53, and_r(orr_r(v113, shlv64(v114, and_r(lo::<1, 2>(cat_w(and_r(sub_r(splat(63u32 as u32), v101), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))), v63)), splat64(0u64 as u64));
						v125 = v122;
						break 'b8;
					} else {
						v125 = splat64(0u64 as u64);
						break 'b8;
					}
				}
				'b13: {
					v126 = any(&v93);
					if v126 {
						'b16: {
							v131 = cne_r(and_r(ceq_r(v44, splat(3u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
							v132 = and_r(v93, v131);
							v133 = bic_r(v93, v131);
							v134 = any(&v132);
							if v134 {
								'b17: {
									v143 = lda_u64(add64(a0, cat_w(add_r(a1, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v132);
									v147 = lda_u64(add64(a0, cat_w(add_r(a1, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v132);
									v148 = bsl_w(v132, v147, splat64(0u64 as u64));
									v151 = sar64(v143, ((16i64 as i64) as u32) % 64);
									v152 = and_r(v143, splat64(65535u64 as u64));
									v153 = mul64(v41, v151);
									v157 = bsl_w(v132, add64(v153, shr64(mul64(v41, v152), (16u64 as u32) % 64)), splat64(0u64 as u64));
									v159 = and_r(eq64(v49, splat64(0u64 as u64)), splat(1));
									v161 = bsl_w(v132, mul64(v41, v49), splat64(0u64 as u64));
									v163 = cne_r(v159, splat((0i64 as i32) as u32));
									v164 = bic_r(v132, v163);
									v165 = any(&v164);
									if v165 {
										v172 = lo::<1, 2>(shr64(v161, (6u64 as u32) % 64));
										v174 = and_r((lo::<1, 2>(v161)), splat(63u32 as u32));
										v176 = add_r(v87, R(core::array::from_fn(|r| vshlq_u32(v172.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
										v179 = lda_u64(add64(a0, cat_w(v176, R([vdupq_n_u32(0); 1]))), v164);
										v183 = lda_u64(add64(a0, cat_w(add_r(v176, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v164);
										v186 = shrv64(v179, and_r(lo::<1, 2>(cat_w(and_r(v174, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
										v187 = shl64(v183, (1u64 as u32) % 64);
										v194 = bsl_w(v164, and_r(orr_r(v186, shlv64(v187, and_r(lo::<1, 2>(cat_w(and_r(sub_r(splat(63u32 as u32), v174), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))), v63), splat64(0u64 as u64));
										v197 = v194;
										break 'b17;
									} else {
										v197 = splat64(0u64 as u64);
										break 'b17;
									}
								}
								v201 = bsl_w(v132, add64(add64(add64(v53, v157), v148), v197), splat64(0u64 as u64));
								v168 = v201;
								break 'b16;
							} else {
								v168 = splat64(0u64 as u64);
								break 'b16;
							}
						}
						'b22: {
							v169 = any(&v133);
							if v169 {
								'b25: {
									v206 = cne_r(and_r(ceq_r(v44, splat(2u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
									v207 = and_r(v133, v206);
									v208 = bic_r(v133, v206);
									v209 = any(&v207);
									if v209 {
										'b27: {
											v218 = lda_u32(add64(a0, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v207);
											v220 = bsl_w(v207, cat_w(v218, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64));
											v225 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r((lo::<1, 2>(v220)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64));
											v229 = cne_r(and_r(ge64(v220, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
											v230 = bic_r(v207, v229);
											v232 = bsl_w(v207, bsl_w(v230, v225, splat64(18446744073709551615u64 as u64)), splat64(0u64 as u64));
											v236 = lda_u32(add64(a0, cat_w(add_r(a1, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v207);
											v237 = cat_w(v236, R([vdupq_n_u32(0); 1]));
											v238 = add_r(a1, splat(56u32 as u32));
											v241 = lda_u32(add64(a0, cat_w(v238, R([vdupq_n_u32(0); 1]))), v207);
											v243 = v241;
											v244 = and_r(v238, splat(v83 as u32));
											v247 = bsl_r(v207, add_r(v244, mul_r(v243, splat(8u32 as u32))), splat(0u32 as u32));
											v248 = bsl_w(v207, v237, splat64(0u64 as u64));
											if v209 {
												(v254, v255, v256, v257, v258, v259, v260, v261, v262) = (v207, v248, splat64(0u64 as u64), splat64(0u64 as u64), splat(v14 as u32), splat64(v15 as u64), splat64(v15 as u64), splat64(0u64 as u64), v12);
												'l26: loop {
													'b37: {
														v264 = bsl_w(v254, sub64(v255, v256), v257);
														v268 = cne_r(and_r(lt64(splat64(1u64 as u64), v264), splat(1)), splat((0i64 as i32) as u32));
														v269 = and_r(v254, v268);
														v270 = bic_r(v254, v268);
														v271 = any(&v269);
														if v271 {
															v278 = add64(v256, shr64(v264, (1u64 as u32) % 64));
															v279 = mul64(v278, v220);
															v281 = lo::<1, 2>(shr64(v279, (6u64 as u32) % 64));
															v283 = and_r((lo::<1, 2>(v279)), splat(63u32 as u32));
															v285 = bsl_r(v269, R(core::array::from_fn(|r| vshlq_u32(v281.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))), v258);
															v286 = add_r(v247, v285);
															v289 = lda_u64(add64(a0, cat_w(v286, R([vdupq_n_u32(0); 1]))), v269);
															v293 = lda_u64(add64(a0, cat_w(add_r(v286, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v269);
															v296 = shrv64(v289, and_r(lo::<1, 2>(cat_w(and_r(v283, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
															v297 = shl64(v293, (1u64 as u32) % 64);
															v307 = cne_r(and_r(ge64(v41, and_r(orr_r(v296, shlv64(v297, and_r(lo::<1, 2>(cat_w(and_r(sub_r(splat(63u32 as u32), v283), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))), v232)), splat(1)), splat((0i64 as i32) as u32));
															v308 = and_r(v269, v307);
															v309 = bic_r(v269, v307);
															v311 = bsl_w(v309, v256, bsl_w(v308, v278, v259));
															v313 = bsl_w(v309, v278, bsl_w(v308, v255, v260));
															v314 = bsl_w(v269, v311, v256);
															v315 = bsl_w(v269, v313, v255);
															(v318, v319, v320, v321, v322) = (v314, v315, v285, v311, v313);
															break 'b37;
														} else {
															(v318, v319, v320, v321, v322) = (v256, v255, v258, v259, v260);
															break 'b37;
														}
													}
													v323 = bsl_w(v270, v318, v261);
													v324 = orr_r(v262, v270);
													v325 = bic_r(v254, v324);
													v326 = any(&v325);
													if v326 {
														(v254, v255, v256, v257, v258, v259, v260, v261, v262) = (v325, v319, v318, v264, v320, v321, v322, v323, v324);
														continue 'l26;
													} else {
														v273 = v323;
														break 'b27;
													}
												}
											} else {
												v273 = splat64(0u64 as u64);
												break 'b27;
											}
										}
										if v209 {
											v330 = mul64(v273, v49);
											v332 = lo::<1, 2>(shr64(v330, (6u64 as u32) % 64));
											v334 = and_r((lo::<1, 2>(v330)), splat(63u32 as u32));
											v336 = add_r(v87, R(core::array::from_fn(|r| vshlq_u32(v332.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
											v339 = lda_u64(add64(a0, cat_w(v336, R([vdupq_n_u32(0); 1]))), v207);
											v343 = lda_u64(add64(a0, cat_w(add_r(v336, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v207);
											v346 = shrv64(v339, and_r(lo::<1, 2>(cat_w(and_r(v334, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
											v347 = shl64(v343, (1u64 as u32) % 64);
											v355 = bsl_w(v207, add64(v53, and_r(orr_r(v346, shlv64(v347, and_r(lo::<1, 2>(cat_w(and_r(sub_r(splat(63u32 as u32), v334), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))), v63)), splat64(0u64 as u64));
											v251 = v355;
											break 'b25;
										} else {
											v251 = splat64(0u64 as u64);
											break 'b25;
										}
									} else {
										v251 = splat64(0u64 as u64);
										break 'b25;
									}
								}
								'b36: {
									v252 = any(&v208);
									if v252 {
										'b38: {
											v361 = cne_r(and_r(ceq_r(v44, splat(5u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
											v362 = and_r(v208, v361);
											v363 = bic_r(v208, v361);
											v364 = any(&v362);
											if v364 {
												v373 = lda_u32(add64(a0, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v362);
												v374 = cat_w(v373, R([vdupq_n_u32(0); 1]));
												v378 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v373, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64));
												v382 = cne_r(and_r(ge64(v374, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
												v383 = bic_r(v362, v382);
												v384 = bsl_w(v383, v378, splat64(18446744073709551615u64 as u64));
												v385 = mul64(v41, v374);
												v387 = lo::<1, 2>(shr64(v385, (6u64 as u32) % 64));
												v389 = and_r((lo::<1, 2>(v385)), splat(63u32 as u32));
												v391 = add_r(v87, R(core::array::from_fn(|r| vshlq_u32(v387.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
												v394 = lda_u64(add64(a0, cat_w(v391, R([vdupq_n_u32(0); 1]))), v362);
												v398 = lda_u64(add64(a0, cat_w(add_r(v391, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v362);
												v401 = shrv64(v394, and_r(lo::<1, 2>(cat_w(and_r(v389, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
												v402 = shl64(v398, (1u64 as u32) % 64);
												v408 = and_r(orr_r(v401, shlv64(v402, and_r(lo::<1, 2>(cat_w(and_r(sub_r(splat(63u32 as u32), v389), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))), v384);
												v409 = add_r(a1, splat(56u32 as u32));
												v412 = lda_u32(add64(a0, cat_w(v409, R([vdupq_n_u32(0); 1]))), v362);
												v414 = v412;
												v415 = and_r(v409, splat(v83 as u32));
												v417 = add_r(v415, mul_r(v414, splat(8u32 as u32)));
												v418 = mul64(v408, v49);
												v420 = lo::<1, 2>(shr64(v418, (6u64 as u32) % 64));
												v422 = and_r((lo::<1, 2>(v418)), splat(63u32 as u32));
												v424 = add_r(v417, R(core::array::from_fn(|r| vshlq_u32(v420.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
												v427 = lda_u64(add64(a0, cat_w(v424, R([vdupq_n_u32(0); 1]))), v362);
												v431 = lda_u64(add64(a0, cat_w(add_r(v424, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v362);
												v434 = shrv64(v427, and_r(lo::<1, 2>(cat_w(and_r(v422, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
												v435 = shl64(v431, (1u64 as u32) % 64);
												v443 = bsl_w(v362, add64(v53, and_r(orr_r(v434, shlv64(v435, and_r(lo::<1, 2>(cat_w(and_r(sub_r(splat(63u32 as u32), v422), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))), v63)), splat64(0u64 as u64));
												v446 = v443;
												break 'b38;
											} else {
												v446 = splat64(0u64 as u64);
												break 'b38;
											}
										}
										'b43: {
											v447 = any(&v363);
											if v447 {
												v452 = lda_u32(add64(a0, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v363);
												v453 = cat_w(v452, R([vdupq_n_u32(0); 1]));
												v457 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v452, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64));
												v461 = cne_r(and_r(ge64(v453, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
												v462 = bic_r(v363, v461);
												v463 = bsl_w(v462, v457, splat64(18446744073709551615u64 as u64));
												v467 = lda_u32(add64(a0, cat_w(add_r(a1, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v363);
												v468 = cat_w(v467, R([vdupq_n_u32(0); 1]));
												v469 = add_r(a1, splat(56u32 as u32));
												v472 = lda_u32(add64(a0, cat_w(v469, R([vdupq_n_u32(0); 1]))), v363);
												v474 = v472;
												v475 = and_r(v469, splat(v83 as u32));
												v477 = add_r(v475, mul_r(v474, splat(8u32 as u32)));
												v482 = shl64(add64(shr64(add64(mul64(v468, v49), splat64(63u64 as u64)), (6u64 as u32) % 64), splat64(1u64 as u64)), (6u64 as u32) % 64);
												v483 = shr64(v41, (7u64 as u32) % 64);
												v484 = mul64(v483, v49);
												v486 = lo::<1, 2>(shr64(v484, (6u64 as u32) % 64));
												v488 = and_r((lo::<1, 2>(v484)), splat(63u32 as u32));
												v490 = add_r(v477, R(core::array::from_fn(|r| vshlq_u32(v486.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
												v493 = lda_u64(add64(a0, cat_w(v490, R([vdupq_n_u32(0); 1]))), v363);
												v497 = lda_u64(add64(a0, cat_w(add_r(v490, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v363);
												v500 = shrv64(v493, and_r(lo::<1, 2>(cat_w(and_r(v488, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
												v501 = shl64(v497, (1u64 as u32) % 64);
												v507 = and_r(orr_r(v500, shlv64(v501, and_r(lo::<1, 2>(cat_w(and_r(sub_r(splat(63u32 as u32), v488), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))), v63);
												v509 = add64(v482, mul64(v483, v453));
												v511 = lo::<1, 2>(shr64(v509, (6u64 as u32) % 64));
												v513 = and_r((lo::<1, 2>(v509)), splat(63u32 as u32));
												v515 = add_r(v477, R(core::array::from_fn(|r| vshlq_u32(v511.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
												v518 = lda_u64(add64(a0, cat_w(v515, R([vdupq_n_u32(0); 1]))), v363);
												v522 = lda_u64(add64(a0, cat_w(add_r(v515, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v363);
												v525 = shrv64(v518, and_r(lo::<1, 2>(cat_w(and_r(v513, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
												v526 = shl64(v522, (1u64 as u32) % 64);
												v532 = and_r(orr_r(v525, shlv64(v526, and_r(lo::<1, 2>(cat_w(and_r(sub_r(splat(63u32 as u32), v513), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))), v463);
												v533 = and_r(v532, splat64(127u64 as u64));
												v534 = shr64(v532, (7u64 as u32) % 64);
												v537 = add64(v534, mul64(and_r(v41, splat64(127u64 as u64)), v533));
												v542 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r((lo::<1, 2>(v533)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64));
												v546 = cne_r(and_r(ge64(v533, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
												v547 = bic_r(v363, v546);
												v548 = bsl_w(v547, v542, splat64(18446744073709551615u64 as u64));
												v550 = lo::<1, 2>(shr64(v537, (6u64 as u32) % 64));
												v552 = and_r((lo::<1, 2>(v537)), splat(63u32 as u32));
												v554 = add_r(v87, R(core::array::from_fn(|r| vshlq_u32(v550.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
												v557 = lda_u64(add64(a0, cat_w(v554, R([vdupq_n_u32(0); 1]))), v363);
												v561 = lda_u64(add64(a0, cat_w(add_r(v554, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v363);
												v564 = shrv64(v557, and_r(lo::<1, 2>(cat_w(and_r(v552, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
												v565 = shl64(v561, (1u64 as u32) % 64);
												v571 = and_r(orr_r(v564, shlv64(v565, and_r(lo::<1, 2>(cat_w(and_r(sub_r(splat(63u32 as u32), v552), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))), v548);
												v574 = bsl_w(v363, add64(add64(v53, v507), v571), v446);
												v577 = v574;
												break 'b43;
											} else {
												v577 = v446;
												break 'b43;
											}
										}
										v578 = bsl_w(v208, v577, v251);
										v367 = v578;
										break 'b36;
									} else {
										v367 = v251;
										break 'b36;
									}
								}
								v368 = bsl_w(v133, v367, v168);
								v212 = v368;
								break 'b22;
							} else {
								v212 = v168;
								break 'b22;
							}
						}
						v213 = bsl_w(v93, v212, v125);
						v137 = v213;
						break 'b13;
					} else {
						v137 = v125;
						break 'b13;
					}
				}
				v138 = bsl_w(v69, v137, v70);
				v75 = v138;
				break 'b5;
			} else {
				v75 = v70;
				break 'b5;
			}
		} else {
			v73 = i0cea48b05781b5c0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, v35, a1, a2);
			v75 = v73;
			break 'b5;
		}
	}
	return v75;
}

/// `sk_remove_rows`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if2a78a532c251274(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32) {
	let mut v1: R<1>;
	let mut v14: u32;
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v21: bool;
	let mut v25: u32;
	v1 = k;
	if ((a6 < a7)) {
		v14 = a6;
		'l3: loop {
			v16 = i12f46a0b3b36863d(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, splat64(a3 as u64), splat(a4.wrapping_add(40u32) as u32), splat(v14 as u32), splat(1u32 as u32));
			v19 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a1, a2, (lo::<1, 2>(v16)), a5);
			i0233bc8110493a2a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a0, v19, 1u64);
			v21 = any(&v1);
			if v21 {
				v25 = v14.wrapping_add(1u32);
				if v21 {
					if ((v25 < a7)) {
						v14 = v25;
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

/// `k0_pass_stmts_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if2ce2962022f8ecf(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<1>;
	let mut v12: u32;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v25: u32;
	let mut v26: u32;
	let mut v35: u32;
	let mut v31: u32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v44: u32;
	'b4: {
		v4 = k;
		v12 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v13 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v4, a0, v12);
		v14 = (((a2 as u64)) as *const u64).read_unaligned();
		v16 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v4, a0, ((v14 as u32)));
		v18 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v19 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v4, a0, v18);
		v21 = (((v16.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
		v22 = (v21 as u32);
		if ((0u32 < v22)) {
			(v25, v26) = (0u32, 0u32);
			'l3: loop {
				v31 = (((v13.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v25)) as u64))) as u64)) as *const u32).read_unaligned();
				v32 = v26.wrapping_add(v31);
				v33 = any(&v4);
				if v33 {
					v44 = v25.wrapping_add(1u32);
					if v33 {
						if ((v44 < v22)) {
							(v25, v26) = (v44, v32);
							continue 'l3;
						} else {
							v35 = v32;
							break 'b4;
						}
					} else {
						v35 = v32;
						break 'b4;
					}
				} else {
					v35 = v32;
					break 'b4;
				}
			}
		} else {
			v35 = 0u32;
			break 'b4;
		}
	}
	(((v13.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v22)) as u64))) as u64)) as *mut u32).write_unaligned(v35);
	return v22;
}

/// `text_unicode`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if2d0270709a109c8(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v5: u32;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u32;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v63: bool;
	let mut v59: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v79: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: u32;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v91: R<1>;
	let mut v113: R<2>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v139: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<2>;
	let mut v148: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: R<2>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v172: R<2>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	'b5: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v5 = 0u32;
		v20 = (l64(a0)[first(&v1)] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = (l64(a1)[first(&v1)] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			'b7: {
				v31 = lda_u32(a1, v1);
				v32 = add64(a0, splat64(12u64 as u64));
				v33 = lda_u32(v32, v1);
				v34 = clt_r(v31, v33);
				v35 = v34;
				v36 = and_r(v1, v35);
				v37 = lda_u64(a0, v36);
				v40 = lda_u8(add64(v37, cat_w(v31, R([vdupq_n_u32(0); 1]))), v36);
				v44 = and_r(v34, ceq_r(v40, splat((123i64 as i32) as u32)));
				v45 = and_r(v1, v44);
				v46 = bic_r(v1, v44);
				v47 = any(&v45);
				if v47 {
					v53 = add_r(v31, splat(1u32 as u32));
					(v61, v62) = (v45, v53);
					'l6: loop {
						'b14: {
							v63 = any(&v61);
							if v63 {
								v72 = lda_u32(v32, v61);
								v73 = clt_r(v62, v72);
								v74 = v73;
								v75 = and_r(v61, v74);
								v76 = lda_u64(a0, v75);
								v79 = lda_u8(add64(v76, cat_w(v62, R([vdupq_n_u32(0); 1]))), v75);
								v83 = and_r(v73, cne_r(v79, splat((125i64 as i32) as u32)));
								v84 = and_r(v61, v83);
								v85 = any(&v84);
								if v85 {
									if v85 {
										v91 = bsl_r(v84, add_r(v62, splat(1u32 as u32)), v62);
										(v61, v62) = (v84, v91);
										continue 'l6;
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
						v65 = lda_u32(v32, v45);
						v67 = clt_r(v62, v65);
						v68 = bic_r(v45, v67);
						v70 = bsl_r(v68, v62, add_r(v62, splat(1u32 as u32)));
						(v56, v57, v58) = (v53, v70, v62);
						break 'b7;
					}
				} else {
					(v56, v57, v58) = (splat(v5 as u32), splat(v5 as u32), splat(v5 as u32));
					break 'b7;
				}
			}
			'b15: {
				v59 = any(&v46);
				if v59 {
					v94 = bsl_r(v46, v31, v56);
					v95 = lda_u64(a0, v46);
					v96 = lda_u32(v32, v46);
					v97 = i8de4ce011f2a9a5b(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v46, v95, v31, v96, 4u32);
					v98 = bsl_r(v46, v97, v57);
					v99 = bsl_r(v46, v97, v58);
					v101 = ceq_r(v99, splat(4294967295u32 as u32));
					v102 = and_r(v46, v101);
					(v105, v106, v107, v108, v109) = (v102, v94, v99, v98, 4294967295u32);
					break 'b15;
				} else {
					(v105, v106, v107, v108, v109) = (v4, v56, v58, v57, v5);
					break 'b15;
				}
			}
			v110 = bic_r(v1, v105);
			v111 = any(&v110);
			if v111 {
				v113 = lda_u64(a0, v110);
				v114 = i9532e5e2c0df4568(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v110, v113, v106, v107);
				sta_u32(a1, v110, v108);
				v117 = ceq_r(v114, splat(4294967295u32 as u32));
				v118 = and_r(v110, v117);
				v119 = bsl_r(v118, splat(4294967295u32 as u32), splat(v109 as u32));
				v120 = orr_r(v105, v118);
				v121 = bic_r(v110, v120);
				v122 = any(&v121);
				if v122 {
					'b26: {
						v125 = cge_r(v114, splat(55296u32 as u32));
						v127 = and_r(v125, clt_r(v114, splat(56320u32 as u32)));
						v128 = v127;
						v129 = and_r(v121, v128);
						v130 = add_r(v108, splat(1u32 as u32));
						v131 = lda_u32(v32, v129);
						v133 = and_r(v127, clt_r(v130, v131));
						v134 = v133;
						v135 = and_r(v121, v134);
						v136 = lda_u64(a0, v135);
						v139 = lda_u8(add64(v136, cat_w(v108, R([vdupq_n_u32(0); 1]))), v135);
						v142 = and_r(v133, ceq_r(v139, splat((92i64 as i32) as u32)));
						v143 = v142;
						v144 = and_r(v121, v143);
						v145 = lda_u64(a0, v144);
						v148 = lda_u8(add64(v145, cat_w(v130, R([vdupq_n_u32(0); 1]))), v144);
						v152 = and_r(v142, ceq_r(v148, splat((117i64 as i32) as u32)));
						v153 = and_r(v121, v152);
						v154 = any(&v153);
						if v154 {
							'b27: {
								v157 = lda_u64(a0, v153);
								v158 = add_r(v108, splat(2u32 as u32));
								v159 = lda_u32(v32, v153);
								v160 = i8de4ce011f2a9a5b(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v153, v157, v158, v159, 4u32);
								v162 = ceq_r(v160, splat(4294967295u32 as u32));
								v163 = bic_r(v153, v162);
								v164 = any(&v163);
								if v164 {
									v172 = lda_u64(a0, v163);
									v173 = i9532e5e2c0df4568(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v163, v172, v158, v160);
									v174 = bsl_r(v163, v173, splat(4294967295u32 as u32));
									v177 = v174;
									break 'b27;
								} else {
									v177 = splat(4294967295u32 as u32);
									break 'b27;
								}
							}
							v178 = cge_r(v177, splat(56320u32 as u32));
							v181 = and_r(v178, clt_r(v177, splat(57344u32 as u32)));
							v182 = and_r(v153, v181);
							v183 = any(&v182);
							if v183 {
								sta_u32(a1, v182, v160);
								v188 = add_r(splat(65536u32 as u32), R(core::array::from_fn(|r| vshlq_u32(sub_r(v114, splat(55296u32 as u32)).0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
								v191 = bsl_r(v182, add_r(v188, sub_r(v177, splat(56320u32 as u32))), v119);
								v192 = orr_r(v120, v182);
								(v167, v168) = (v192, v191);
								break 'b26;
							} else {
								(v167, v168) = (v120, v119);
								break 'b26;
							}
						} else {
							(v167, v168) = (v120, v119);
							break 'b26;
						}
					}
					v169 = bic_r(v121, v167);
					v170 = any(&v169);
					if v170 {
						v195 = clt_r(v114, splat(55296u32 as u32));
						v196 = cge_r(v114, splat(57344u32 as u32));
						v200 = orr_r(v195, and_r(v196, cle_r(v114, splat(1114111u32 as u32))));
						v201 = bic_r(v169, v200);
						v203 = bsl_r(v169, bsl_r(v201, splat(4294967295u32 as u32), v114), v168);
						v51 = v203;
						break 'b5;
					} else {
						v51 = v168;
						break 'b5;
					}
				} else {
					v51 = v119;
					break 'b5;
				}
			} else {
				v51 = splat(v109 as u32);
				break 'b5;
			}
		} else {
			v49 = i349d20310ea7d6e7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v20, v24);
			v51 = splat(v49 as u32);
			break 'b5;
		}
	}
	return v51;
}

/// `scan_item`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if3011138688cbccf(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<1>, a4: R<1>) {
	let mut v4: R<1>;
	let mut v11: R<1>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: u64;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v51: R<1>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v63: u32;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v79: R<2>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v95: u32;
	let mut v96: u32;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v112: R<2>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v145: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: u64;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v186: R<2>;
	let mut v190: R<2>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<2>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<2>;
	let mut v200: R<1>;
	let mut v207: R<2>;
	let mut v211: R<2>;
	'b3: {
		v4 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v22 = fla(cx.fp as u64 + 1304, 32);
		{ let i = words1(iota(0)); stj_u8(v4, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 1304)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v24 = fla(cx.fp as u64 + 1305, 32);
		{ let i = words1(iota(0)); stj_u8(v4, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 1305)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v26 = fla(cx.fp as u64 + 1308, 32);
		{ let i = words1(iota(0)); stj_u32(v4, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v29 = clt_r(a4, a3);
		v30 = and_r(v4, v29);
		v31 = any(&v30);
		if v31 {
			v33 = fla(cx.fp as u64 + 1280, 32);
			v35 = lda_u64(add64(a0, splat64(24u64 as u64)), v30);
			v36 = fla(cx.fp as u64 + 2304, 24);
			v37 = (l64(v35)[first(&v30)] as u64);
			i6b160cc2acb95006(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v30, v37, a4);
			v39 = fla(cx.fp as u64 + 11264, 24);
			cpy(at((cx.fp as u64 + 2304), iota(0), 24), at((cx.fp as u64 + 11264), iota(0), 24), &v30, 24);
			cpy(at((cx.fp as u64 + 1280), iota(0), 32), at((cx.fp as u64 + 2304), iota(0), 24), &v30, 24);
			v42 = fla(cx.fp as u64 + 7680, 32);
			cpy(at((cx.fp as u64 + 7680), iota(0), 32), at((cx.fp as u64 + 1280), iota(0), 32), &v30, 32);
			v46 = v30;
			break 'b3;
		} else {
			v46 = v11;
			break 'b3;
		}
	}
	v47 = bic_r(v4, v46);
	v48 = any(&v47);
	if v48 {
		'b8: {
			v51 = bsl_r(v47, sub_r(a4, a3), a4);
			v53 = (((a2.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v55 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v57 = ceq_r(v51, splat(0u32 as u32));
			v58 = and_r(v47, v57);
			v59 = any(&v58);
			if v59 {
				v62 = fla(cx.fp as u64 + 1280, 32);
				v63 = 328u32.wrapping_add(v53);
				v64 = fla(cx.fp as u64 + 9472, 24);
				zro(at((cx.fp as u64 + 9472), iota(0), 24), &v58, 24);
				{ let i = words1(iota(0)); stj_u64(v58, splat64(a2 as u64), |j| (((cx.fp as u64 + 9472)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v67 = fla(cx.fp as u64 + 9480, 24);
				{ let i = words1(iota(0)); stj_u32(v58, splat(328u32 as u32), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v69 = fla(cx.fp as u64 + 9484, 24);
				{ let i = words1(iota(0)); stj_u32(v58, splat(v63 as u32), |j| (((cx.fp as u64 + 9484)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v71 = fla(cx.fp as u64 + 9488, 24);
				{ let i = words1(iota(0)); stj_u8(v58, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v73 = fla(cx.fp as u64 + 10240, 24);
				cpy(at((cx.fp as u64 + 10240), iota(0), 24), at((cx.fp as u64 + 9472), iota(0), 24), &v58, 24);
				v75 = fla(cx.fp as u64 + 2816, 24);
				cpy(at((cx.fp as u64 + 2816), iota(0), 24), at((cx.fp as u64 + 10240), iota(0), 24), &v58, 24);
				cpy(at((cx.fp as u64 + 1280), iota(0), 32), at((cx.fp as u64 + 2816), iota(0), 24), &v58, 24);
				{ let i = words1(iota(0)); stj_u32(v58, splat(320u32 as u32), |j| (((cx.fp as u64 + 1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v79 = fla(cx.fp as u64 + 7680, 32);
				cpy(at((cx.fp as u64 + 7680), iota(0), 32), at((cx.fp as u64 + 1280), iota(0), 32), &v58, 32);
				v81 = orr_r(v46, v58);
				v84 = v81;
				break 'b8;
			} else {
				v84 = v46;
				break 'b8;
			}
		}
		v85 = bic_r(v47, v84);
		v86 = any(&v85);
		if v86 {
			'b13: {
				v89 = ceq_r(v51, splat(1u32 as u32));
				v90 = and_r(v85, v89);
				v91 = any(&v90);
				if v91 {
					v94 = fla(cx.fp as u64 + 1280, 32);
					v95 = 328u32.wrapping_add(v53);
					v96 = v95.wrapping_add(v55);
					v97 = fla(cx.fp as u64 + 9472, 24);
					zro(at((cx.fp as u64 + 9472), iota(0), 24), &v90, 24);
					{ let i = words1(iota(0)); stj_u64(v90, splat64(a2 as u64), |j| (((cx.fp as u64 + 9472)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v100 = fla(cx.fp as u64 + 9480, 24);
					{ let i = words1(iota(0)); stj_u32(v90, splat(v95 as u32), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v102 = fla(cx.fp as u64 + 9484, 24);
					{ let i = words1(iota(0)); stj_u32(v90, splat(v96 as u32), |j| (((cx.fp as u64 + 9484)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v104 = fla(cx.fp as u64 + 9488, 24);
					{ let i = words1(iota(0)); stj_u8(v90, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v106 = fla(cx.fp as u64 + 10240, 24);
					cpy(at((cx.fp as u64 + 10240), iota(0), 24), at((cx.fp as u64 + 9472), iota(0), 24), &v90, 24);
					v108 = fla(cx.fp as u64 + 2816, 24);
					cpy(at((cx.fp as u64 + 2816), iota(0), 24), at((cx.fp as u64 + 10240), iota(0), 24), &v90, 24);
					cpy(at((cx.fp as u64 + 1280), iota(0), 32), at((cx.fp as u64 + 2816), iota(0), 24), &v90, 24);
					{ let i = words1(iota(0)); stj_u32(v90, splat(324u32 as u32), |j| (((cx.fp as u64 + 1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v112 = fla(cx.fp as u64 + 7680, 32);
					cpy(at((cx.fp as u64 + 7680), iota(0), 32), at((cx.fp as u64 + 1280), iota(0), 32), &v90, 32);
					v114 = orr_r(v84, v90);
					v117 = v114;
					break 'b13;
				} else {
					v117 = v84;
					break 'b13;
				}
			}
			v118 = bic_r(v85, v117);
			v119 = any(&v118);
			if v119 {
				'b18: {
					v121 = sub_r(v51, splat(2u32 as u32));
					v122 = R(core::array::from_fn(|r| vshlq_u32(v121.0[r], vdupq_n_s32(-1))));
					v124 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v122));
					v125 = and_r(v121, splat(1));
					v127 = add_r(v124, mul_r(splat(4u32 as u32), v125));
					v130 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v118, v127), 1);
					v131 = ceq_r(v125, splat(1u32 as u32));
					v132 = v131;
					v133 = bic_r(v118, v132);
					{ let i = words1(iota(0)); stj_u32(v118, add_r(v124, bsl_r(v133, splat(0u32 as u32), splat(4u32 as u32))), |j| (((cx.fp as u64 + 1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v137 = ceq_r(v130, splat(4294967295u32 as u32));
					v138 = and_r(v137, splat(1));
					{ let i = words1(iota(0)); stj_u8(v118, and_r(cne_r(bsl_r(v133, and_r(orr_r(v137, ceq_r(v130, splat(4294967294u32 as u32))), splat(1)), v138), R([vdupq_n_u32(0); 1])), splat(1)), |j| (((cx.fp as u64 + 1304)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v145 = cne_r(ld_u8(((cx.fp as u64 + 1304)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
					v147 = ceq_r(v145, R([vdupq_n_u32(0); 1]));
					v148 = and_r(v118, v147);
					v149 = any(&v148);
					if v149 {
						v152 = fla(cx.fp as u64 + 1280, 32);
						v153 = fla(cx.fp as u64 + 9472, 24);
						zro(at((cx.fp as u64 + 9472), iota(0), 24), &v148, 24);
						{ let i = words1(iota(0)); stj_u64(v148, splat64(a1 as u64), |j| (((cx.fp as u64 + 9472)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v156 = fla(cx.fp as u64 + 9480, 24);
						{ let i = words1(iota(0)); stj_u32(v148, splat(0u32 as u32), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v158 = fla(cx.fp as u64 + 9484, 24);
						{ let i = words1(iota(0)); stj_u32(v148, splat(0u32 as u32), |j| (((cx.fp as u64 + 9484)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v160 = fla(cx.fp as u64 + 9488, 24);
						{ let i = words1(iota(0)); stj_u8(v148, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v162 = fla(cx.fp as u64 + 10240, 24);
						cpy(at((cx.fp as u64 + 10240), iota(0), 24), at((cx.fp as u64 + 9472), iota(0), 24), &v148, 24);
						v164 = fla(cx.fp as u64 + 3840, 24);
						cpy(at((cx.fp as u64 + 3840), iota(0), 24), at((cx.fp as u64 + 10240), iota(0), 24), &v148, 24);
						cpy(at((cx.fp as u64 + 1280), iota(0), 32), at((cx.fp as u64 + 3840), iota(0), 24), &v148, 24);
						v167 = fla(cx.fp as u64 + 7680, 32);
						cpy(at((cx.fp as u64 + 7680), iota(0), 32), at((cx.fp as u64 + 1280), iota(0), 32), &v148, 32);
						v169 = orr_r(v117, v148);
						v172 = v169;
						break 'b18;
					} else {
						v172 = v117;
						break 'b18;
					}
				}
				v173 = bic_r(v118, v172);
				v174 = any(&v173);
				if v174 {
					'b23: {
						v176 = fla(cx.fp as u64 + 3840, 56);
						v177 = fla(cx.fp as u64 + 5632, 56);
						v178 = (l64(a0)[first(&v173)] as u64);
						v180 = eq64(a0, splat64(v178 as u64));
						v181 = bic_r(v173, v180);
						v182 = any(&v181);
						if v182 {
							i7b94f94818702cb9(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v173, a0, v122);
							v186 = fla(cx.fp as u64 + 12288, 56);
							cpy(at((cx.fp as u64 + 5632), iota(0), 56), at((cx.fp as u64 + 12288), iota(0), 56), &v173, 56);
							break 'b23;
						} else {
							idf6c9c3da145bd6a(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v173, v178, v122);
							v190 = fla(cx.fp as u64 + 12288, 56);
							cpy(at((cx.fp as u64 + 5632), iota(0), 56), at((cx.fp as u64 + 12288), iota(0), 56), &v173, 56);
							break 'b23;
						}
					}
					cpy(at((cx.fp as u64 + 3840), iota(0), 56), at((cx.fp as u64 + 5632), iota(0), 56), &v173, 56);
					v194 = and_r(v173, v132);
					v195 = bic_r(v173, v132);
					v196 = fla(cx.fp as u64 + 3890, 56);
					v197 = cne_r(ld_u8(((cx.fp as u64 + 3890)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
					v198 = and_r(v197, splat(1));
					v199 = fla(cx.fp as u64 + 3888, 56);
					v200 = cne_r(ld_u8(((cx.fp as u64 + 3888)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
					{ let i = words1(iota(0)); stj_u8(v173, and_r(cne_r(bsl_r(v195, and_r(v200, splat(1)), v198), R([vdupq_n_u32(0); 1])), splat(1)), |j| (((cx.fp as u64 + 1304)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					{ let i = words1(iota(0)); stj_u8(v173, and_r(orr_r(v131, v137), splat(1)), |j| (((cx.fp as u64 + 1305)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v207 = fla(cx.fp as u64 + 1280, 32);
					cpy(at((cx.fp as u64 + 1280), iota(0), 32), l64(bsl_w(v195, v176, add64(v176, splat64(24u64 as u64)))), &v173, 24);
					v211 = fla(cx.fp as u64 + 7680, 32);
					cpy(at((cx.fp as u64 + 7680), iota(0), 32), at((cx.fp as u64 + 1280), iota(0), 32), &v173, 32);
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
	} else {
		return ;
	}
}

/// `merge_ranges_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if31d9dfcd4fc06d9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v57: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v64: R<1>;
	let mut v67: R<2>;
	let mut v71: R<2>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v82: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	'b3: {
		v2 = k;
		v10 = fla(cx.fp as u64 + 7424, 208);
		v11 = fla(cx.fp as u64 + 14080, 208);
		i5021e769131be813(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, a1, a2, false);
		v13 = fla(cx.fp as u64 + 58880, 208);
		cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 58880), iota(0), 208), &v2, 208);
		cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v2, 208);
		v16 = fla(cx.fp as u64 + 20736, 64);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, v18);
		v20 = fla(cx.fp as u64 + 7628, 208);
		v21 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v22 = fla(cx.fp as u64 + 22784, 64);
		v24 = splat(if ((v19 == v19)) { u32::MAX } else { 0 });
		v25 = bic_r(v2, v24);
		v26 = any(&v25);
		if v26 {
			i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, splat64(v19 as u64), v21);
			v29 = fla(cx.fp as u64 + 42496, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v2, 64);
			break 'b3;
		} else {
			i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v19, v21);
			v33 = fla(cx.fp as u64 + 42496, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v2, 64);
			break 'b3;
		}
	}
	'b8: {
		cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v2, 64);
		v37 = (((v17 as u64)) as *const u32).read_unaligned();
		v38 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, v37);
		v39 = fla(cx.fp as u64 + 39424, 64);
		cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
		v41 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
		v43 = lda_u32(add64(v41, splat64(8u64 as u64)), v2);
		v45 = cne_r(v43, splat(0u32 as u32));
		v46 = bic_r(v2, v45);
		v47 = any(&v46);
		if v47 {
			'b9: {
				v49 = fla(cx.fp as u64 + 39424, 208);
				cpy(at((cx.fp as u64 + 39424), iota(0), 208), at((cx.fp as u64 + 7424), iota(0), 208), &v46, 208);
				v51 = fla(cx.fp as u64 + 39608, 208);
				v52 = ld_u64(((cx.fp as u64 + 39608)) as *const u8, iota(0), 208);
				v54 = lda_u32(add64(v52, splat64(0u64 as u64)), v46);
				v55 = add_r(v54, splat(8u32 as u32));
				v56 = fla(cx.fp as u64 + 25088, 216);
				v57 = (l64(v10)[first(&v46)] as u64);
				v59 = eq64(v10, splat64(v57 as u64));
				v60 = bic_r(v46, v59);
				v61 = any(&v60);
				if v61 {
					id6b7b29ada36098a(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v46, v10);
					v67 = fla(cx.fp as u64 + 54784, 216);
					cpy(at((cx.fp as u64 + 25088), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v46, 216);
					break 'b9;
				} else {
					ia6aa0775d6b99888(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v46, v57);
					v71 = fla(cx.fp as u64 + 54784, 216);
					cpy(at((cx.fp as u64 + 25088), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v46, 216);
					break 'b9;
				}
			}
			'b12: {
				v74 = ld_u32(((cx.fp as u64 + 25088)) as *const u8, iota(0), 216);
				v75 = fla(cx.fp as u64 + 32000, 216);
				if v61 {
					id6b7b29ada36098a(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v46, v10);
					v78 = fla(cx.fp as u64 + 54784, 216);
					cpy(at((cx.fp as u64 + 32000), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v46, 216);
					break 'b12;
				} else {
					ia6aa0775d6b99888(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v46, v57);
					v82 = fla(cx.fp as u64 + 54784, 216);
					cpy(at((cx.fp as u64 + 32000), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v46, 216);
					break 'b12;
				}
			}
			v86 = ld_u32(((cx.fp as u64 + 32000).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v87 = add_r(v74, v86);
			cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v46, 64);
			v89 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
			v91 = lda_u32(add64(v89, splat64(4u64 as u64)), v46);
			v92 = mul_r(v87, v91);
			v94 = cgt_r(v55, v92);
			v95 = bic_r(v46, v94);
			v97 = bsl_r(v46, bsl_r(v95, v92, v55), splat(0u32 as u32));
			v64 = v97;
			break 'b8;
		} else {
			v64 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v64;
}

/// `merge_places_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if33f1540580e1db1(cx: Cx) {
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
	i994c235c1f67a226(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `cand_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if33f70154cf6c1f9(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32, a4: R<1>, a5: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u32;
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
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	'b5: {
		v0 = k;
		v8 = 0u32;
		v11 = (l64(a0)[first(&v0)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0)] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0)] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = (l64(a5)[first(&v0)] as u64);
		v27 = eq64(a5, splat64(v25 as u64));
		v28 = bic_r(v0, v27);
		v29 = orr_r(v24, v28);
		v30 = any(&v29);
		if v30 {
			'b6: {
				v33 = lda_u32(add64(a1, splat64(16u64 as u64)), v0);
				v35 = clt_r(a4, v33);
				v36 = and_r(v0, v35);
				v37 = bic_r(v0, v35);
				v38 = any(&v36);
				if v38 {
					v44 = i6d8597e9cb32de03(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v36, a0, a1, a4);
					v47 = v44;
					break 'b6;
				} else {
					v47 = splat(v8 as u32);
					break 'b6;
				}
			}
			v48 = bsl_r(v37, splat(4294967295u32 as u32), v47);
			v50 = ceq_r(v48, splat(4294967295u32 as u32));
			v51 = bic_r(v0, v50);
			v52 = any(&v51);
			if v52 {
				v54 = iae020a8b15c2f3ad(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v51, a0, a2, a3, v48, a5);
				v55 = bsl_r(v51, v54, splat((0i64 as i32) as u32));
				v42 = v55;
				break 'b5;
			} else {
				v42 = splat((0i64 as i32) as u32);
				break 'b5;
			}
		} else {
			v40 = i641b6a1efdc59cc0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, v20, a3, a4, v25);
			v42 = v40;
			break 'b5;
		}
	}
	return v42;
}


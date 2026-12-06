//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wv_port`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5a947e1a9248cdfe(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u32, a5: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v15: R<1>;
	let mut v17: u32;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	'b3: {
		v1 = k;
		v15 = ibc3594eae077f997(cx, fp.wrapping_add(2560), v1, a0, a1, a2, a3, a4, a5);
		v17 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v21 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v17 as u32), a3), splat(2u32 as u32))));
		v24 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v1, v21), 1);
		v26 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v24.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
		v27 = v26;
		v28 = and_r(v1, v27);
		v29 = any(&v28);
		if v29 {
			v31 = i860427cd393c593f(cx, fp.wrapping_add(2560), v28, splat64(a0 as u64), a1, a2, a3, a4);
			v33 = bsl_r(v28, ceq_r(v31, splat(4294967295u32 as u32)), v26);
			v36 = v33;
			break 'b3;
		} else {
			v36 = v26;
			break 'b3;
		}
	}
	v37 = v36;
	v38 = bic_r(v1, v37);
	return orr_r(v15, bsl_r(v38, splat(0u32 as u32), splat(2147483648u32 as u32)));
}

/// `clif_f17_end_stated`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ac9e97eb37c2d3b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<1>;
	v0 = k;
	v5 = i3dd3fc1f89bfaeb4(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
	v6 = id64020dafefefe14(cx, fp.wrapping_add(1536), v0, splat64(a0 as u64), a1, a2, a3);
	return add_r(v5, v6);
}

/// `ukl_tg_min`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5aea125540127e37(cx: &Cx, fp: *mut u8, k: R<1>, a0: u32, a1: R<1>, a2: u32, a3: u64) -> u32 {
	let mut v0: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u32;
	let mut v15: u32;
	let mut v23: u32;
	let mut v17: u32;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v38: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v39: u32;
	let mut v61: R<1>;
	'b3: {
		v0 = k;
		v10 = and_r(a1, splat(15));
		v11 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-4))));
		v12 = a2.checked_div(16u32).unwrap_or(0);
		if ((v12 <= 1u32)) {
			v15 = { let v = words1(splat(a0 as u32)); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
			v23 = v15;
			break 'b3;
		} else {
			'b6: {
				v17 = { let v = words1(splat(a0 as u32)); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
				v19 = ceq_r(v10, splat(0u32 as u32));
				v20 = and_r(v0, v19);
				v21 = any(&v20);
				if v21 {
					{ let (v, ix, km): (R<1>, R<1>, R<1>) = (splat(v17 as u32), v11, v20); for r in 0..1 { scatter_u32((0u64.wrapping_add((a3 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
					break 'b6;
				} else {
					break 'b6;
				}
			}
			(v33, v34, v35) = (v0, v10, splat(4294967295u32 as u32));
			'l7: loop {
				'b12: {
					v36 = any(&v33);
					if v36 {
						v43 = clt_r(v34, splat(v12 as u32));
						v44 = and_r(v33, v43);
						v45 = any(&v44);
						if v45 {
							v50 = add64(splat64(a3 as u64), mul64(cat_w(v34, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v51 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a3 as u64))) as *const u32, v34.0[r], v44.0[r])));
							v53 = clt_r(v51, v35);
							v54 = and_r(v44, v53);
							v55 = bic_r(v44, v53);
							v56 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a3 as u64))) as *const u32, v34.0[r], v54.0[r])));
							v58 = bsl_r(v44, bsl_r(v55, v35, v56), v35);
							if v45 {
								v61 = add_r(v34, splat(16u32 as u32));
								(v33, v34, v35) = (v44, v61, v58);
								continue 'l7;
							} else {
								v38 = v58;
								break 'b12;
							}
						} else {
							v38 = v35;
							break 'b12;
						}
					} else {
						v38 = v35;
						break 'b12;
					}
				}
				v39 = { let v = words1(v38); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
				v23 = v39;
				break 'b3;
			}
		}
	}
	return v23;
}

/// `wv_room_entry`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5af25874126be52f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u64, a5: u64) -> bool {
	let mut v3: R<1>;
	let mut v19: u64;
	let mut v20: u32;
	let mut v27: u32;
	let mut v50: bool;
	let mut v36: u32;
	let mut v43: u32;
	let mut v44: u32;
	let mut v47: u32;
	let mut v55: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v71: u32;
	'b3: {
		v3 = k;
		v19 = a1.wrapping_add(324u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		v27 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v20.wrapping_mul(a2).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v27.wrapping_shr(28u32 as u32) != 9u32)) {
			v50 = false;
			break 'b3;
		} else {
			if ((((v27 & 268435455u32)) == 0u32)) {
				v50 = false;
				break 'b3;
			} else {
				v36 = (((v19 as u64)) as *const u32).read_unaligned();
				v43 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v36.wrapping_mul(a2).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v44 = i7896aaca1c2df671(cx, fp.wrapping_add(2560), v3, a0, v43, a3);
				v47 = (((a0.wrapping_add(((v44 as u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 != 9u32)) {
					v50 = false;
					break 'b3;
				} else {
					v55 = a0.wrapping_add(((v44.wrapping_add(24u32) as u64)));
					v56 = (((v55 as u64)) as *const u32).read_unaligned();
					if ((v56 == 4294967295u32)) {
						v50 = false;
						break 'b3;
					} else {
						v60 = (((v55 as u64)) as *const u32).read_unaligned();
						(((a4 as u64)) as *mut u32).write_unaligned(v60);
						v62 = (((a4 as u64)) as *const u32).read_unaligned();
						v63 = 4u32.wrapping_add(v62);
						v64 = (((v19 as u64)) as *const u32).read_unaligned();
						v71 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v64.wrapping_mul(a2).wrapping_add(v63))) as u64))) as u64)) as *const u32).read_unaligned();
						(((a5 as u64)) as *mut u32).write_unaligned(v71);
						v50 = true;
						break 'b3;
					}
				}
			}
		}
	}
	return v50;
}

/// `merge_encplan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b25bf509310b5f2(cx: Cx) {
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
	i82708971f1b6d83d(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `ukl_sg_shuffle_up_u64`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b5c379e923fdcf2(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v5: R<1>;
	let mut v6: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v16: R<2>;
	v1 = k;
	v4 = lo::<1, 2>(a0);
	v5 = { let v = words1(v4); let l = words1(splat(a1 as u32)); let b = bits(&v1); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
	v6 = iota(cx.lid0 % 32);
	v8 = cge_r(v6, splat(a1 as u32));
	v9 = bic_r(v1, v8);
	v10 = bsl_r(v9, v4, v5);
	v12 = lo::<1, 2>(shr64(a0, (32u64 as u32) % 64));
	v13 = { let v = words1(v12); let l = words1(splat(a1 as u32)); let b = bits(&v1); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
	v16 = shl64(cat_w(bsl_r(v9, v12, v13), R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
	return orr_r(v16, cat_w(v10, R([vdupq_n_u32(0); 1])));
}

/// `phase_stats`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b650c0d3c6e0371(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32, a4: R<1>, a5: u32, a6: u64) {
	let mut v1: R<1>;
	let mut v15: u32;
	let mut v20: i64;
	let mut v25: R<2>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v79: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: i64;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<1>;
	let mut v163: u32;
	let mut v168: R<2>;
	let mut v169: R<1>;
	let mut v135: bool;
	let mut v138: R<1>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v155: R<2>;
	let mut v157: R<1>;
	v1 = k;
	v15 = 0u32;
	v20 = 0i64;
	v25 = fla((fp as u64).wrapping_add(3584), 288);
	cpy(at((fp as u64).wrapping_add(3584), iota(0), 288), l64(a2), &v1, 288);
	(v28, v29, v30) = (v1, splat(a3 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v31 = any(&v28);
			if v31 {
				v47 = add64(v25, splat64(12u64 as u64));
				v49 = mul64(cat_w(v30, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v50 = add64(v47, v49);
				v51 = lda_u32(v50, v28);
				v53 = add64(add64(v25, splat64(24u64 as u64)), v49);
				v54 = lda_u32(v53, v28);
				v57 = cge_r(v29, mul_r(v51, v54));
				v58 = and_r(v28, v57);
				v59 = any(&v58);
				if v59 {
					v62 = lda_u32(v50, v58);
					v63 = lda_u32(v53, v58);
					v66 = bsl_r(v58, sub_r(v29, mul_r(v62, v63)), v29);
					v68 = bsl_r(v58, add_r(v30, splat(1u32 as u32)), v30);
					(v28, v29, v30) = (v58, v66, v68);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v33 = add64(v25, splat64(24u64 as u64));
			v35 = mul64(cat_w(v30, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
			v36 = add64(v33, v35);
			v37 = lda_u32(v36, v1);
			v38 = bsl_r(v1, { let w0 = words1(v29); let w1 = words1(v37); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
			v39 = lda_u32(v36, v1);
			v40 = bsl_r(v1, { let w0 = words1(v29); let w1 = words1(v39); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
			v42 = ceq_r(v30, splat(0u32 as u32));
			v43 = and_r(v1, v42);
			v44 = bic_r(v1, v42);
			v45 = any(&v43);
			if v45 {
				v72 = i2518744a83e6cff4(cx, fp.wrapping_add(16896), v43, add64(v25, splat64(40u64 as u64)));
				v75 = v72;
				break 'b9;
			} else {
				v75 = splat(v15 as u32);
				break 'b9;
			}
		}
		'b12: {
			v76 = any(&v44);
			if v76 {
				v79 = lda_u32_o(add64(v25, v35), v44);
				v84 = lda_u32_o(add64(a0, cat_w(add_r(add_r(v79, splat(40u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v44);
				v85 = bsl_r(v44, v84, v75);
				v88 = v85;
				break 'b12;
			} else {
				v88 = v75;
				break 'b12;
			}
		}
		v90 = mul_r(add_r(v40, splat(1u32 as u32)), splat(1024u32 as u32));
		v92 = clt_r(v90, v88);
		v93 = bic_r(v1, v92);
		v94 = bsl_r(v93, v88, v90);
		v95 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		v97 = add_r(mul_r(v40, splat(1024u32 as u32)), a4);
		(v99, v100, v101, v102) = (v1, v97, splat64((9223372036854775807i64 as i64) as u64), splat64(v95 as u64));
		'l13: loop {
			'b18: {
				v103 = any(&v99);
				if v103 {
					v120 = clt_r(v100, v94);
					v121 = and_r(v99, v120);
					v122 = any(&v121);
					if v122 {
						'b23: {
							v125 = and_r(v121, v42);
							v126 = bic_r(v121, v42);
							v127 = any(&v125);
							if v127 {
								v131 = i4157fe2938b7f55d(cx, fp.wrapping_add(16896), v125, add64(v25, splat64(40u64 as u64)), v100, v38);
								v134 = v131;
								break 'b23;
							} else {
								v134 = splat64(v20 as u64);
								break 'b23;
							}
						}
						'b26: {
							v135 = any(&v126);
							if v135 {
								v138 = lda_u32(add64(v25, v35), v126);
								v140 = i1b83606d16d627f7(cx, fp.wrapping_add(18432), v126, a0, add_r(v138, splat(40u32 as u32)), v100, v38);
								v142 = bsl_w(v126, v140, v134);
								v145 = v142;
								break 'b26;
							} else {
								v145 = v134;
								break 'b26;
							}
						}
						v147 = lt64s(v145, v101);
						v148 = bic_r(v121, v147);
						v150 = bsl_w(v121, bsl_w(v148, v101, v145), v101);
						v152 = lt64s(v102, v145);
						v153 = bic_r(v121, v152);
						v155 = bsl_w(v121, bsl_w(v153, v102, v145), v102);
						if v122 {
							v157 = add_r(v100, splat(a5 as u32));
							(v99, v100, v101, v102) = (v121, v157, v150, v155);
							continue 'l13;
						} else {
							(v105, v106) = (v150, v155);
							break 'b18;
						}
					} else {
						(v105, v106) = (v101, v102);
						break 'b18;
					}
				} else {
					(v105, v106) = (v101, v102);
					break 'b18;
				}
			}
			v108 = ib62efb389e93b82f(cx, fp.wrapping_add(16896), v1, 1u32, v105, a4, a5, a6);
			v109 = v108;
			v111 = ib62efb389e93b82f(cx, fp.wrapping_add(16896), v1, 2u32, v106, a4, a5, a6);
			v112 = v111;
			v114 = cne_r(a4, splat(0u32 as u32));
			v115 = and_r(v1, v114);
			v116 = bic_r(v1, v115);
			v117 = any(&v116);
			if v117 {
				v160 = lda_u64(a1, v116);
				v161 = add64(a1, splat64(16u64 as u64));
				v162 = lda_u32(v161, v116);
				v163 = 16u32.wrapping_mul(a3);
				sta_u64_o(add64(v160, cat_w(add_r(v162, splat(v163 as u32)), R([vdupq_n_u32(0); 1]))), v116, v109);
				v168 = lda_u64(a1, v116);
				v169 = lda_u32(v161, v116);
				sta_u64_o(add64(v168, cat_w(add_r(add_r(v169, splat(v163 as u32)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v116, v112);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `wv_pcol`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b671ebffba4986f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> u32 {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u64;
	let mut v21: u32;
	let mut v31: u32;
	let mut v27: u64;
	let mut v28: u32;
	let mut v33: u32;
	let mut v34: R<1>;
	let mut v35: u32;
	let mut v49: R<1>;
	let mut v50: u32;
	let mut v39: u32;
	let mut v43: u32;
	let mut v46: u32;
	let mut v51: R<1>;
	let mut v52: u32;
	let mut v68: R<1>;
	let mut v69: u32;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v65: R<1>;
	let mut v73: u32;
	let mut v76: u32;
	'b3: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v15 = 0u32;
		v17 = (((a0.wrapping_add(260u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v21 = (((a0.wrapping_add(276u64) as u64)) as *const u32).read_unaligned();
		if ((v17 == 4294967295u32)) {
			v31 = 4294967295u32;
			break 'b3;
		} else {
			'b7: {
				v27 = v19.wrapping_add(((v17.wrapping_add(8u32) as u64)));
				v28 = (((v27 as u64)) as *const u32).read_unaligned();
				if ((0u32 < v28)) {
					(v33, v34, v35) = (0u32, v5, v15);
					'l6: loop {
						'b12: {
							v39 = v17.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v33))));
							v43 = (((v19.wrapping_add(((v39.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							v46 = (((v19.wrapping_add(((v39 as u64))) as u64)) as *const u32).read_unaligned();
							if ((v46 == 2u32)) {
								if ((((v43 & 255u32)) == v21)) {
									if ((((v43.wrapping_shr(16u32 as u32) & 255u32)) == a2)) {
										v65 = orr_r(v34, v0);
										(v68, v69) = (v65, v33);
										break 'b12;
									} else {
										(v68, v69) = (v34, v35);
										break 'b12;
									}
								} else {
									(v68, v69) = (v34, v35);
									break 'b12;
								}
							} else {
								(v68, v69) = (v34, v35);
								break 'b12;
							}
						}
						v70 = bic_r(v0, v68);
						v71 = any(&v70);
						if v71 {
							v73 = v33.wrapping_add(1u32);
							if v71 {
								v76 = (((v27 as u64)) as *const u32).read_unaligned();
								if ((v73 < v76)) {
									(v33, v34, v35) = (v73, v68, v69);
									continue 'l6;
								} else {
									(v49, v50) = (v68, v69);
									break 'b7;
								}
							} else {
								(v49, v50) = (v68, v69);
								break 'b7;
							}
						} else {
							(v49, v50) = (v68, v69);
							break 'b7;
						}
					}
				} else {
					(v49, v50) = (v5, v15);
					break 'b7;
				}
			}
			v51 = bic_r(v0, v49);
			v52 = if any(&v51) { 4294967295u32 } else { v50 };
			v31 = v52;
			break 'b3;
		}
	}
	return v31;
}

/// `consolidate_places_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b783d7afcef04b2(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	if62cd387a848791b(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i5cbde5dde234a015(cx, fp.wrapping_add(27136), v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = id111cf038be89f58(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v60, v88, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `merge_passes_again`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5bcc1980c63093cb(cx: Cx) {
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
	i00b18ead6e2b3c9c(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5c4d6d7d1129e3cb(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: u32, a5: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v15: u32;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: u64;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v82: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v94: R<1>;
	let mut v98: R<1>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v133: R<1>;
	let mut v135: R<1>;
	let mut v138: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v179: R<1>;
	let mut v182: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v218: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v231: R<1>;
	'b5: {
		v2 = k;
		v15 = 0u32;
		v24 = (l64(a0)[first(&v2) & 15] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v2, v26);
		v28 = (l64(a1)[first(&v2) & 15] as u64);
		v30 = eq64(a1, splat64(v28 as u64));
		v31 = bic_r(v2, v30);
		v32 = orr_r(v27, v31);
		v33 = (l64(a2)[first(&v2) & 15] as u64);
		v35 = eq64(a2, splat64(v33 as u64));
		v36 = bic_r(v2, v35);
		v37 = orr_r(v32, v36);
		v38 = any(&v37);
		if v38 {
			v41 = lda_u32_o(add64(a2, splat64(324u64 as u64)), v2);
			v48 = lda_u32_o(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v41, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v2);
			v49 = i315b0e7f3c779852(cx, fp.wrapping_add(3584), v2, a0, v48, splat(a4 as u32));
			v51 = add64(a0, cat_w(v49, R([vdupq_n_u32(0); 1])));
			v52 = lda_u32(v51, v2);
			v53 = ceq_r(v52, splat(6u32 as u32));
			v57 = ceq_r(orr_r(v53, ceq_r(v52, splat(8u32 as u32))), R([vdupq_n_u32(0); 1]));
			v58 = and_r(v2, v57);
			v59 = bic_r(v2, v58);
			v60 = any(&v59);
			if v60 {
				v66 = lda_u32(v51, v59);
				v68 = ceq_r(v66, splat(8u32 as u32));
				v69 = and_r(v59, v68);
				v70 = bsl_r(v69, splat(4294967294u32 as u32), splat(4294967295u32 as u32));
				v71 = orr_r(v58, v69);
				v72 = bic_r(v59, v71);
				v73 = any(&v72);
				if v73 {
					'b10: {
						v76 = add64(a0, splat64(488u64 as u64));
						v77 = lda_u32(v76, v72);
						v78 = mul_r(splat(4u32 as u32), v48);
						v82 = lda_u32_o(add64(a0, cat_w(add_r(v77, v78), R([vdupq_n_u32(0); 1]))), v72);
						v86 = lda_u32_o(add64(a0, cat_w(add_r(v82, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v72);
						v88 = ceq_r(v86, splat(0u32 as u32));
						v89 = and_r(v72, v88);
						v90 = bic_r(v72, v88);
						v91 = any(&v89);
						if v91 {
							v94 = lda_u32(v76, v89);
							v98 = lda_u32_o(add64(a0, cat_w(add_r(v94, v78), R([vdupq_n_u32(0); 1]))), v89);
							v102 = lda_u32_o(add64(a0, cat_w(add_r(v98, splat(44u32 as u32)), R([vdupq_n_u32(0); 1]))), v89);
							v105 = v102;
							break 'b10;
						} else {
							v105 = splat(v15 as u32);
							break 'b10;
						}
					}
					'b15: {
						v106 = any(&v90);
						if v106 {
							'b16: {
								v111 = lda_u32_o(add64(a0, cat_w(add_r(v49, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v90);
								v112 = ic9a7e615e60473cf(cx, fp.wrapping_add(3584), v90, a1, v111);
								v113 = bsl_r(v90, v112, splat(4294967295u32 as u32));
								v114 = ceq_r(v113, splat(4294967295u32 as u32));
								v115 = v114;
								v116 = bic_r(v90, v115);
								v117 = any(&v116);
								if v117 {
									v133 = lda_u32_o(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v113), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v116);
									v135 = bsl_r(v116, ceq_r(v133, splat(4294967295u32 as u32)), v114);
									v138 = v135;
									break 'b16;
								} else {
									v138 = v114;
									break 'b16;
								}
							}
							v139 = v138;
							v140 = and_r(v90, v139);
							v141 = bsl_r(v140, splat(4294967293u32 as u32), v70);
							v142 = orr_r(v71, v140);
							v143 = bic_r(v90, v142);
							v144 = any(&v143);
							if v144 {
								v152 = lda_u32_o(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v113), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v143);
								v153 = bsl_r(v143, v152, v105);
								(v120, v121, v122, v123) = (v142, v153, v141, v113);
								break 'b15;
							} else {
								(v120, v121, v122, v123) = (v142, v105, v141, v113);
								break 'b15;
							}
						} else {
							(v120, v121, v122, v123) = (v71, v105, v70, splat(4294967295u32 as u32));
							break 'b15;
						}
					}
					v124 = bic_r(v72, v120);
					v125 = any(&v124);
					if v125 {
						v156 = ceq_r(v121, splat(4294967295u32 as u32));
						v157 = v156;
						v158 = bic_r(v124, v157);
						v162 = orr_r(v156, cne_r(R(core::array::from_fn(|r| vshlq_u32(v121.0[r], vdupq_n_s32(-3)))), splat(a5 as u32)));
						v163 = and_r(v124, v162);
						v164 = bsl_r(v163, splat(4294967295u32 as u32), v122);
						v165 = orr_r(v120, v163);
						v166 = bic_r(v124, v165);
						v167 = any(&v166);
						if v167 {
							'b25: {
								v170 = cne_r(v123, splat(4294967295u32 as u32));
								v171 = v170;
								v172 = and_r(v166, v171);
								v173 = any(&v172);
								if v173 {
									v179 = lda_u32_o(add64(a0, cat_w(add_r(v49, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v172);
									v182 = bsl_r(v172, cne_r(and_r(v179, splat(16777216u32 as u32)), splat(0u32 as u32)), v170);
									v185 = v182;
									break 'b25;
								} else {
									v185 = v170;
									break 'b25;
								}
							}
							'b30: {
								v186 = v185;
								v187 = and_r(v166, v186);
								v188 = any(&v187);
								if v188 {
									'b31: {
										v196 = lda_u32_o(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v123), splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v187);
										v198 = ceq_r(v196, splat(4294967295u32 as u32));
										v199 = bic_r(v187, v198);
										v200 = any(&v199);
										if v200 {
											v214 = lda_u32_o(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v196), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v199);
											v215 = bsl_r(v199, v214, splat(4294967295u32 as u32));
											v218 = v215;
											break 'b31;
										} else {
											v218 = splat(4294967295u32 as u32);
											break 'b31;
										}
									}
									v219 = ceq_r(v218, splat(4294967295u32 as u32));
									v220 = v219;
									v221 = bic_r(v187, v220);
									v225 = orr_r(v219, cne_r(R(core::array::from_fn(|r| vshlq_u32(v218.0[r], vdupq_n_s32(-3)))), splat(a5 as u32)));
									v226 = and_r(v187, v225);
									v227 = bsl_r(v226, splat(4294967292u32 as u32), v164);
									v228 = orr_r(v165, v226);
									(v203, v204) = (v228, v227);
									break 'b30;
								} else {
									(v203, v204) = (v165, v164);
									break 'b30;
								}
							}
							v205 = bic_r(v166, v203);
							v206 = any(&v205);
							if v206 {
								v231 = bsl_r(v205, and_r(v121, splat(7)), v204);
								v64 = v231;
								break 'b5;
							} else {
								v64 = v204;
								break 'b5;
							}
						} else {
							v64 = v164;
							break 'b5;
						}
					} else {
						v64 = v122;
						break 'b5;
					}
				} else {
					v64 = v70;
					break 'b5;
				}
			} else {
				v64 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v62 = ibc3594eae077f997(cx, fp.wrapping_add(0), v2, v24, v28, v33, a3, a4, a5);
			v64 = v62;
			break 'b5;
		}
	}
	return v64;
}

/// `order_passes_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5c53f5e7127138cc(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v4: R<1>;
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
	let mut v75: u32;
	let mut v76: bool;
	let mut v83: bool;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: R<1>;
	let mut v93: u32;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: u32;
	let mut v116: u32;
	let mut v117: u32;
	let mut v118: u32;
	v4 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(13568);
	if62cd387a848791b(cx, fp.wrapping_add(30208), v4);
	v51 = (fp as u64).wrapping_add(47104);
	core::ptr::copy((v51 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = if762121b01fc084b(cx, fp.wrapping_add(30208), v4, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = id2ad57e00e046617(cx, fp.wrapping_add(30208), v4, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v75 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v76 = (v75 != 0u32);
			if v76 {
				v83 = v76;
				break 'b5;
			} else {
				v80 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v81 = (v80 != 0u32);
				v83 = v81;
				break 'b5;
			}
		}
		if v83 {
			return ;
		} else {
			v88 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(16u32) as u32), a28);
			v93 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v95 = cge_r(v88, splat(v93 as u32));
			v96 = and_r(v4, v95);
			v97 = bic_r(v4, v96);
			v98 = any(&v97);
			if v98 {
				v100 = fla((fp as u64).wrapping_add(19968), 144);
				v101 = fla((fp as u64).wrapping_add(24576), 144);
				i7d5038b156b2137f(cx, fp.wrapping_add(30208), v97, v48, v62, v65);
				v103 = fla((fp as u64).wrapping_add(44544), 144);
				cpyb((fp as u64).wrapping_add(24576), (fp as u64).wrapping_add(44544), &v97, 144);
				cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(44544), &v97, 144);
				v107 = ld_u32(((fp as u64).wrapping_add(24576).wrapping_add(108u64)) as *const u8, iota(0), 144);
				v109 = ld_u32(((fp as u64).wrapping_add(24576).wrapping_add(128u64)) as *const u8, iota(0), 144);
				v111 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v112 = icf4e1a1928d3c175(cx, fp.wrapping_add(30208), v97, v48, v111);
				v113 = i572424a6c4b87f35(cx, fp.wrapping_add(30208), v97, v100);
				v114 = iba63aa404a87c97a(cx, fp.wrapping_add(30208), v97, v100);
				v115 = (((fp as u64).wrapping_add(24576).wrapping_add(128u64).wrapping_add(first(&v97) as u64 * 144)) as *const u32).read_unaligned();
				v116 = (words1(v113)[first(&v97) & 15] as u32);
				v117 = (words1(v114)[first(&v97) & 15] as u32);
				v118 = (((fp as u64).wrapping_add(24576).wrapping_add(108u64).wrapping_add(first(&v97) as u64 * 144)) as *const u32).read_unaligned();
				i49a207907eb8de84(cx, fp.wrapping_add(30208), v97, v100, v112, v115, v112, v116, v117, v118, v88);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `consolidate_ranks_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5c7b8fb1168a3028(cx: Cx) {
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
	iccbddcdf0ffb822c(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `delta_work`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5cbde5dde234a015(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) -> u64 {
	let mut v24: R<1>;
	let mut v50: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v72: u64;
	let mut v74: u64;
	let mut v76: u64;
	let mut v78: u64;
	let mut v80: u64;
	let mut v82: u64;
	let mut v84: u64;
	let mut v86: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v98: u64;
	let mut v114: u64;
	let mut v102: u32;
	let mut v106: u64;
	let mut v107: u32;
	let mut v108: u64;
	let mut v109: u64;
	let mut v117: u32;
	let mut v119: u64;
	let mut v124: u64;
	let mut v121: u32;
	let mut v125: u64;
	let mut v129: u64;
	let mut v132: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v140: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v148: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v156: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v164: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v172: u32;
	let mut v174: u64;
	let mut v176: u32;
	let mut v180: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v188: u32;
	let mut v190: u64;
	let mut v192: u32;
	let mut v196: u64;
	let mut v197: u32;
	let mut v198: u64;
	let mut v204: u32;
	let mut v206: u64;
	let mut v208: u32;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v220: u32;
	let mut v222: u64;
	let mut v224: u32;
	let mut v228: u64;
	let mut v229: u32;
	let mut v230: u64;
	let mut v236: u32;
	let mut v238: u64;
	let mut v240: u32;
	let mut v244: u64;
	let mut v245: u32;
	let mut v246: u64;
	let mut v252: u32;
	let mut v254: u64;
	let mut v256: u32;
	let mut v260: u64;
	let mut v261: u32;
	let mut v262: u64;
	let mut v268: u32;
	let mut v270: u64;
	let mut v272: u32;
	let mut v276: u64;
	let mut v277: u32;
	let mut v278: u64;
	let mut v284: u32;
	let mut v286: u64;
	let mut v288: u32;
	let mut v292: u64;
	let mut v293: u32;
	let mut v294: u64;
	let mut v300: u32;
	let mut v302: u64;
	let mut v304: u32;
	let mut v308: u64;
	let mut v309: u32;
	let mut v310: u64;
	let mut v316: u32;
	let mut v318: u64;
	let mut v320: u32;
	let mut v324: u64;
	let mut v325: u32;
	let mut v326: u64;
	let mut v332: u32;
	let mut v334: u64;
	let mut v336: u32;
	let mut v340: u64;
	let mut v341: u32;
	let mut v342: u64;
	let mut v348: u32;
	let mut v350: u64;
	let mut v352: u32;
	let mut v356: u64;
	let mut v357: u32;
	let mut v358: u64;
	let mut v364: u32;
	let mut v366: u64;
	let mut v368: u32;
	let mut v372: u64;
	let mut v373: u32;
	let mut v374: u64;
	let mut v380: u32;
	let mut v382: u64;
	let mut v384: u32;
	let mut v388: u64;
	let mut v389: u32;
	let mut v390: u64;
	let mut v396: u32;
	let mut v398: u64;
	let mut v400: u32;
	let mut v404: u64;
	let mut v405: u32;
	let mut v406: u64;
	let mut v412: u32;
	let mut v414: u64;
	let mut v416: u32;
	let mut v421: u32;
	let mut v422: u64;
	let mut v428: u32;
	let mut v430: u64;
	'b3: {
		v24 = k;
		v50 = (((a0 as u64)) as *const u64).read_unaligned();
		v52 = (((a0.wrapping_add(168u64) as u64)) as *const u64).read_unaligned();
		v54 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v56 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v58 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v60 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v62 = (((a0.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v64 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v66 = (((a0.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v68 = (((a0.wrapping_add(64u64) as u64)) as *const u64).read_unaligned();
		v70 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v72 = (((a0.wrapping_add(80u64) as u64)) as *const u64).read_unaligned();
		v74 = (((a0.wrapping_add(88u64) as u64)) as *const u64).read_unaligned();
		v76 = (((a0.wrapping_add(96u64) as u64)) as *const u64).read_unaligned();
		v78 = (((a0.wrapping_add(104u64) as u64)) as *const u64).read_unaligned();
		v80 = (((a0.wrapping_add(112u64) as u64)) as *const u64).read_unaligned();
		v82 = (((a0.wrapping_add(120u64) as u64)) as *const u64).read_unaligned();
		v84 = (((a0.wrapping_add(128u64) as u64)) as *const u64).read_unaligned();
		v86 = (((a0.wrapping_add(136u64) as u64)) as *const u64).read_unaligned();
		v88 = (((a0.wrapping_add(144u64) as u64)) as *const u64).read_unaligned();
		v90 = (((a0.wrapping_add(152u64) as u64)) as *const u64).read_unaligned();
		v92 = (((a0.wrapping_add(160u64) as u64)) as *const u64).read_unaligned();
		v93 = (((v50 as u64)) as *const u64).read_unaligned();
		v94 = v50.wrapping_add(8u64);
		v98 = v94.wrapping_add((((v93.wrapping_sub(1u64) as u64)).wrapping_mul(32u64)));
		if ((v93 == 0u64)) {
			v114 = 0u64;
			break 'b3;
		} else {
			v102 = (((v98 as u64)) as *const u32).read_unaligned();
			if ((v102 != 4294967295u32)) {
				v114 = 0u64;
				break 'b3;
			} else {
				'b8: {
					v106 = v52.wrapping_add(0u64);
					v107 = (((v106 as u64)) as *const u32).read_unaligned();
					v108 = v98.wrapping_add(16u64);
					v109 = (((v108 as u64)) as *const u64).read_unaligned();
					if ((v107 == ((v109.wrapping_shr(32u64 as u32) as u32)))) {
						v117 = (((v52.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v119 = v54.wrapping_sub(((v117 as u64)));
						v124 = v119;
						break 'b8;
					} else {
						v121 = (((v106 as u64)) as *const u32).read_unaligned();
						if ((v121 == 0u32)) {
							v124 = 0u64;
							break 'b8;
						} else {
							v132 = v52.wrapping_add(8u64);
							v133 = (((v132 as u64)) as *const u32).read_unaligned();
							v134 = (((v108 as u64)) as *const u64).read_unaligned();
							if ((v133 == ((v134.wrapping_shr(32u64 as u32) as u32)))) {
								v140 = (((v52.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v142 = v56.wrapping_sub(((v140 as u64)));
								v124 = v142;
								break 'b8;
							} else {
								v144 = (((v132 as u64)) as *const u32).read_unaligned();
								if ((v144 == 0u32)) {
									v124 = 0u64;
									break 'b8;
								} else {
									v148 = v52.wrapping_add(16u64);
									v149 = (((v148 as u64)) as *const u32).read_unaligned();
									v150 = (((v108 as u64)) as *const u64).read_unaligned();
									if ((v149 == ((v150.wrapping_shr(32u64 as u32) as u32)))) {
										v156 = (((v52.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
										v158 = v58.wrapping_sub(((v156 as u64)));
										v124 = v158;
										break 'b8;
									} else {
										v160 = (((v148 as u64)) as *const u32).read_unaligned();
										if ((v160 == 0u32)) {
											v124 = 0u64;
											break 'b8;
										} else {
											v164 = v52.wrapping_add(24u64);
											v165 = (((v164 as u64)) as *const u32).read_unaligned();
											v166 = (((v108 as u64)) as *const u64).read_unaligned();
											if ((v165 == ((v166.wrapping_shr(32u64 as u32) as u32)))) {
												v172 = (((v52.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
												v174 = v60.wrapping_sub(((v172 as u64)));
												v124 = v174;
												break 'b8;
											} else {
												v176 = (((v164 as u64)) as *const u32).read_unaligned();
												if ((v176 == 0u32)) {
													v124 = 0u64;
													break 'b8;
												} else {
													v180 = v52.wrapping_add(32u64);
													v181 = (((v180 as u64)) as *const u32).read_unaligned();
													v182 = (((v108 as u64)) as *const u64).read_unaligned();
													if ((v181 == ((v182.wrapping_shr(32u64 as u32) as u32)))) {
														v188 = (((v52.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
														v190 = v62.wrapping_sub(((v188 as u64)));
														v124 = v190;
														break 'b8;
													} else {
														v192 = (((v180 as u64)) as *const u32).read_unaligned();
														if ((v192 == 0u32)) {
															v124 = 0u64;
															break 'b8;
														} else {
															v196 = v52.wrapping_add(40u64);
															v197 = (((v196 as u64)) as *const u32).read_unaligned();
															v198 = (((v108 as u64)) as *const u64).read_unaligned();
															if ((v197 == ((v198.wrapping_shr(32u64 as u32) as u32)))) {
																v204 = (((v52.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																v206 = v64.wrapping_sub(((v204 as u64)));
																v124 = v206;
																break 'b8;
															} else {
																v208 = (((v196 as u64)) as *const u32).read_unaligned();
																if ((v208 == 0u32)) {
																	v124 = 0u64;
																	break 'b8;
																} else {
																	v212 = v52.wrapping_add(48u64);
																	v213 = (((v212 as u64)) as *const u32).read_unaligned();
																	v214 = (((v108 as u64)) as *const u64).read_unaligned();
																	if ((v213 == ((v214.wrapping_shr(32u64 as u32) as u32)))) {
																		v220 = (((v52.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																		v222 = v66.wrapping_sub(((v220 as u64)));
																		v124 = v222;
																		break 'b8;
																	} else {
																		v224 = (((v212 as u64)) as *const u32).read_unaligned();
																		if ((v224 == 0u32)) {
																			v124 = 0u64;
																			break 'b8;
																		} else {
																			v228 = v52.wrapping_add(56u64);
																			v229 = (((v228 as u64)) as *const u32).read_unaligned();
																			v230 = (((v108 as u64)) as *const u64).read_unaligned();
																			if ((v229 == ((v230.wrapping_shr(32u64 as u32) as u32)))) {
																				v236 = (((v52.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																				v238 = v68.wrapping_sub(((v236 as u64)));
																				v124 = v238;
																				break 'b8;
																			} else {
																				v240 = (((v228 as u64)) as *const u32).read_unaligned();
																				if ((v240 == 0u32)) {
																					v124 = 0u64;
																					break 'b8;
																				} else {
																					v244 = v52.wrapping_add(64u64);
																					v245 = (((v244 as u64)) as *const u32).read_unaligned();
																					v246 = (((v108 as u64)) as *const u64).read_unaligned();
																					if ((v245 == ((v246.wrapping_shr(32u64 as u32) as u32)))) {
																						v252 = (((v52.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
																						v254 = v70.wrapping_sub(((v252 as u64)));
																						v124 = v254;
																						break 'b8;
																					} else {
																						v256 = (((v244 as u64)) as *const u32).read_unaligned();
																						if ((v256 == 0u32)) {
																							v124 = 0u64;
																							break 'b8;
																						} else {
																							v260 = v52.wrapping_add(72u64);
																							v261 = (((v260 as u64)) as *const u32).read_unaligned();
																							v262 = (((v108 as u64)) as *const u64).read_unaligned();
																							if ((v261 == ((v262.wrapping_shr(32u64 as u32) as u32)))) {
																								v268 = (((v52.wrapping_add(76u64) as u64)) as *const u32).read_unaligned();
																								v270 = v72.wrapping_sub(((v268 as u64)));
																								v124 = v270;
																								break 'b8;
																							} else {
																								v272 = (((v260 as u64)) as *const u32).read_unaligned();
																								if ((v272 == 0u32)) {
																									v124 = 0u64;
																									break 'b8;
																								} else {
																									v276 = v52.wrapping_add(80u64);
																									v277 = (((v276 as u64)) as *const u32).read_unaligned();
																									v278 = (((v108 as u64)) as *const u64).read_unaligned();
																									if ((v277 == ((v278.wrapping_shr(32u64 as u32) as u32)))) {
																										v284 = (((v52.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
																										v286 = v74.wrapping_sub(((v284 as u64)));
																										v124 = v286;
																										break 'b8;
																									} else {
																										v288 = (((v276 as u64)) as *const u32).read_unaligned();
																										if ((v288 == 0u32)) {
																											v124 = 0u64;
																											break 'b8;
																										} else {
																											v292 = v52.wrapping_add(88u64);
																											v293 = (((v292 as u64)) as *const u32).read_unaligned();
																											v294 = (((v108 as u64)) as *const u64).read_unaligned();
																											if ((v293 == ((v294.wrapping_shr(32u64 as u32) as u32)))) {
																												v300 = (((v52.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
																												v302 = v76.wrapping_sub(((v300 as u64)));
																												v124 = v302;
																												break 'b8;
																											} else {
																												v304 = (((v292 as u64)) as *const u32).read_unaligned();
																												if ((v304 == 0u32)) {
																													v124 = 0u64;
																													break 'b8;
																												} else {
																													v308 = v52.wrapping_add(96u64);
																													v309 = (((v308 as u64)) as *const u32).read_unaligned();
																													v310 = (((v108 as u64)) as *const u64).read_unaligned();
																													if ((v309 == ((v310.wrapping_shr(32u64 as u32) as u32)))) {
																														v316 = (((v52.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
																														v318 = v78.wrapping_sub(((v316 as u64)));
																														v124 = v318;
																														break 'b8;
																													} else {
																														v320 = (((v308 as u64)) as *const u32).read_unaligned();
																														if ((v320 == 0u32)) {
																															v124 = 0u64;
																															break 'b8;
																														} else {
																															v324 = v52.wrapping_add(104u64);
																															v325 = (((v324 as u64)) as *const u32).read_unaligned();
																															v326 = (((v108 as u64)) as *const u64).read_unaligned();
																															if ((v325 == ((v326.wrapping_shr(32u64 as u32) as u32)))) {
																																v332 = (((v52.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
																																v334 = v80.wrapping_sub(((v332 as u64)));
																																v124 = v334;
																																break 'b8;
																															} else {
																																v336 = (((v324 as u64)) as *const u32).read_unaligned();
																																if ((v336 == 0u32)) {
																																	v124 = 0u64;
																																	break 'b8;
																																} else {
																																	v340 = v52.wrapping_add(112u64);
																																	v341 = (((v340 as u64)) as *const u32).read_unaligned();
																																	v342 = (((v108 as u64)) as *const u64).read_unaligned();
																																	if ((v341 == ((v342.wrapping_shr(32u64 as u32) as u32)))) {
																																		v348 = (((v52.wrapping_add(116u64) as u64)) as *const u32).read_unaligned();
																																		v350 = v82.wrapping_sub(((v348 as u64)));
																																		v124 = v350;
																																		break 'b8;
																																	} else {
																																		v352 = (((v340 as u64)) as *const u32).read_unaligned();
																																		if ((v352 == 0u32)) {
																																			v124 = 0u64;
																																			break 'b8;
																																		} else {
																																			v356 = v52.wrapping_add(120u64);
																																			v357 = (((v356 as u64)) as *const u32).read_unaligned();
																																			v358 = (((v108 as u64)) as *const u64).read_unaligned();
																																			if ((v357 == ((v358.wrapping_shr(32u64 as u32) as u32)))) {
																																				v364 = (((v52.wrapping_add(124u64) as u64)) as *const u32).read_unaligned();
																																				v366 = v84.wrapping_sub(((v364 as u64)));
																																				v124 = v366;
																																				break 'b8;
																																			} else {
																																				v368 = (((v356 as u64)) as *const u32).read_unaligned();
																																				if ((v368 == 0u32)) {
																																					v124 = 0u64;
																																					break 'b8;
																																				} else {
																																					v372 = v52.wrapping_add(128u64);
																																					v373 = (((v372 as u64)) as *const u32).read_unaligned();
																																					v374 = (((v108 as u64)) as *const u64).read_unaligned();
																																					if ((v373 == ((v374.wrapping_shr(32u64 as u32) as u32)))) {
																																						v380 = (((v52.wrapping_add(132u64) as u64)) as *const u32).read_unaligned();
																																						v382 = v86.wrapping_sub(((v380 as u64)));
																																						v124 = v382;
																																						break 'b8;
																																					} else {
																																						v384 = (((v372 as u64)) as *const u32).read_unaligned();
																																						if ((v384 == 0u32)) {
																																							v124 = 0u64;
																																							break 'b8;
																																						} else {
																																							v388 = v52.wrapping_add(136u64);
																																							v389 = (((v388 as u64)) as *const u32).read_unaligned();
																																							v390 = (((v108 as u64)) as *const u64).read_unaligned();
																																							if ((v389 == ((v390.wrapping_shr(32u64 as u32) as u32)))) {
																																								v396 = (((v52.wrapping_add(140u64) as u64)) as *const u32).read_unaligned();
																																								v398 = v88.wrapping_sub(((v396 as u64)));
																																								v124 = v398;
																																								break 'b8;
																																							} else {
																																								v400 = (((v388 as u64)) as *const u32).read_unaligned();
																																								if ((v400 == 0u32)) {
																																									v124 = 0u64;
																																									break 'b8;
																																								} else {
																																									v404 = v52.wrapping_add(144u64);
																																									v405 = (((v404 as u64)) as *const u32).read_unaligned();
																																									v406 = (((v108 as u64)) as *const u64).read_unaligned();
																																									if ((v405 == ((v406.wrapping_shr(32u64 as u32) as u32)))) {
																																										v412 = (((v52.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
																																										v414 = v90.wrapping_sub(((v412 as u64)));
																																										v124 = v414;
																																										break 'b8;
																																									} else {
																																										v416 = (((v404 as u64)) as *const u32).read_unaligned();
																																										if ((v416 == 0u32)) {
																																											v124 = 0u64;
																																											break 'b8;
																																										} else {
																																											v421 = (((v52.wrapping_add(152u64) as u64)) as *const u32).read_unaligned();
																																											v422 = (((v108 as u64)) as *const u64).read_unaligned();
																																											if ((v421 == ((v422.wrapping_shr(32u64 as u32) as u32)))) {
																																												v428 = (((v52.wrapping_add(156u64) as u64)) as *const u32).read_unaligned();
																																												v430 = v92.wrapping_sub(((v428 as u64)));
																																												v124 = v430;
																																												break 'b8;
																																											} else {
																																												v124 = 0u64;
																																												break 'b8;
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
				v125 = (((v108 as u64)) as *const u64).read_unaligned();
				v129 = v124.wrapping_add(((((v125 as u32)) as u64))).wrapping_add(320u64);
				v114 = v129;
				break 'b3;
			}
		}
	}
	return v114;
}

/// `state_owner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5cc911fb0fd165f3(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v9: u32;
	let mut v12: u32;
	let mut v13: R<1>;
	let mut v14: u32;
	let mut v27: R<1>;
	let mut v28: u32;
	let mut v15: u64;
	let mut v17: u64;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v29: R<1>;
	let mut v42: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v39: u32;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v40: R<1>;
	'b4: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v9 = 0u32;
		if ((a1 != 4294967295u32)) {
			(v12, v13, v14) = (a1, v4, v9);
			'l3: loop {
				'b9: {
					v15 = (fp as u64).wrapping_add(8960);
					iee9670ae01b24017(cx, fp.wrapping_add(12288), v0, a0, v12);
					v17 = (fp as u64).wrapping_add(20992);
					core::ptr::copy((v17 as u64) as *const u8, (v15 as u64) as *mut u8, 80);
					v20 = (((v15.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v22 = (((v15.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v24 = (((v15.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					if ((a2 >= v20)) {
						'b10: {
							if ((a2 < v22)) {
								v39 = v12;
								break 'b10;
							} else {
								v39 = 4294967295u32;
								break 'b10;
							}
						}
						v40 = orr_r(v13, v0);
						(v42, v43, v44) = (v40, v12, v39);
						break 'b9;
					} else {
						(v42, v43, v44) = (v13, v24, v14);
						break 'b9;
					}
				}
				v45 = bic_r(v0, v42);
				v46 = any(&v45);
				if v46 {
					if ((v43 != 4294967295u32)) {
						(v12, v13, v14) = (v43, v42, v44);
						continue 'l3;
					} else {
						(v27, v28) = (v42, v44);
						break 'b4;
					}
				} else {
					(v27, v28) = (v42, v44);
					break 'b4;
				}
			}
		} else {
			(v27, v28) = (v4, v9);
			break 'b4;
		}
	}
	v29 = bic_r(v0, v27);
	return (if any(&v29) { 4294967295u32 } else { v28 });
}

/// `clif_f17_start`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5d044ca07795d64c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v8: u32;
	let mut v13: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v8 = iae25c1856c45f0b2(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
		v13 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v8 < v13)) {
			v18 = v8;
			break 'b3;
		} else {
			v18 = v13;
			break 'b3;
		}
	}
	return v18;
}

/// `anti_rows_header`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5d135896b447d5ee(cx: Cx) {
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
	ic33a7a9aaadc084a(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `text_ascii`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5d47fe6e1d662898(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v9: u32;
	let mut v10: u32;
	let mut v15: u32;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v20: u32;
	let mut v27: R<1>;
	let mut v28: u32;
	let mut v23: u8;
	let mut v29: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: u32;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: u32;
	'b3: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v9 = 0u32;
		v10 = a1.wrapping_add(a3);
		if ((v10 < a2)) {
			v15 = v10;
			break 'b3;
		} else {
			v15 = a2;
			break 'b3;
		}
	}
	'b7: {
		if ((a1 < v15)) {
			(v18, v19, v20) = (a1, v5, v9);
			'l6: loop {
				'b10: {
					v23 = (((a0.wrapping_add(((v18 as u64))) as u64)) as *const u8).read_unaligned();
					if ((((v23 as u32)) >= 128u32)) {
						v34 = orr_r(v19, v0);
						(v37, v38) = (v34, 4294967295u32);
						break 'b10;
					} else {
						(v37, v38) = (v19, v20);
						break 'b10;
					}
				}
				v39 = bic_r(v0, v37);
				v40 = any(&v39);
				if v40 {
					v42 = v18.wrapping_add(1u32);
					if v40 {
						if ((v42 < v15)) {
							(v18, v19, v20) = (v42, v37, v38);
							continue 'l6;
						} else {
							(v27, v28) = (v37, v38);
							break 'b7;
						}
					} else {
						(v27, v28) = (v37, v38);
						break 'b7;
					}
				} else {
					(v27, v28) = (v37, v38);
					break 'b7;
				}
			}
		} else {
			(v27, v28) = (v5, v9);
			break 'b7;
		}
	}
	v29 = bic_r(v0, v27);
	return (if any(&v29) { v15 } else { v28 });
}

/// `delta_start`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5d606e96ba9cc048(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v6: R<1>;
	let mut v9: R<1>;
	let mut v13: u32;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v31: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	'b4: {
		v6 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v13 = 0u32;
		v15 = (l64(a0)[first(&v6) & 15] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v6, v17);
		v19 = any(&v18);
		if v19 {
			(v26, v27, v28, v29, v30) = (v6, a1, splat(0u32 as u32), splat(v13 as u32), v9);
			'l3: loop {
				'b9: {
					v31 = any(&v26);
					if v31 {
						v37 = cne_r(v27, splat(4294967295u32 as u32));
						v38 = and_r(v26, v37);
						v39 = any(&v38);
						if v39 {
							'b12: {
								v42 = i7ff1abb7f3b124a0(cx, fp.wrapping_add(7168), v38, a0, v27);
								v44 = lda_u32(add64(v42, splat64(328u64 as u64)), v38);
								v47 = ceq_r(ceq_r(v44, splat(810440018u32 as u32)), R([vdupq_n_u32(0); 1]));
								v48 = and_r(v38, v47);
								v49 = any(&v48);
								if v49 {
									v52 = ib3620f85b849fb06(cx, fp.wrapping_add(7168), v48, v42);
									v54 = bsl_r(v48, add_r(v28, v52), v29);
									v55 = orr_r(v30, v48);
									(v58, v59) = (v55, v54);
									break 'b12;
								} else {
									(v58, v59) = (v30, v29);
									break 'b12;
								}
							}
							v60 = bic_r(v38, v58);
							v61 = any(&v60);
							if v61 {
								v64 = lda_u32(add64(v42, splat64(336u64 as u64)), v60);
								v66 = lda_u32(add64(v42, splat64(332u64 as u64)), v60);
								v68 = clt_r(v64, v66);
								v69 = bic_r(v60, v68);
								v72 = bsl_r(v60, add_r(v28, bsl_r(v69, v66, v64)), v28);
								v74 = lda_u32(add64(v42, splat64(64u64 as u64)), v60);
								v75 = ceq_r(v74, splat(809911634u32 as u32));
								v76 = v75;
								v77 = and_r(v60, v76);
								v79 = lda_u32(add64(v42, splat64(68u64 as u64)), v77);
								v82 = and_r(v75, cgt_r(v79, splat(0u32 as u32)));
								v83 = and_r(v60, v82);
								v84 = bic_r(v60, v82);
								v86 = lda_u32(add64(v42, splat64(72u64 as u64)), v83);
								v88 = bsl_r(v60, bsl_r(v84, splat(4294967295u32 as u32), v86), v27);
								(v26, v27, v28, v29, v30) = (v60, v88, v72, v59, v58);
								continue 'l3;
							} else {
								(v26, v27, v28, v29, v30) = (v60, v27, v28, v59, v58);
								continue 'l3;
							}
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v33 = bic_r(v6, v30);
				v34 = bsl_r(v33, v28, v29);
				v24 = v34;
				break 'b4;
			}
		} else {
			v22 = i7b57a10ee8c43999(cx, fp.wrapping_add(0), v6, v15, a1);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `ch_bound`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5dd39f49f1dc9e57(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v14: u32;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: u32;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v22: R<1>;
	let mut v43: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v47: R<1>;
	let mut v51: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v93: R<2>;
	let mut v97: R<1>;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v112: u32;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v14 = 0u32;
	(v16, v17, v18, v19) = (v1, splat(12u32 as u32), splat(v14 as u32), v7);
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v26 = clt_r(v17, a2);
				v27 = and_r(v16, v26);
				v28 = any(&v27);
				if v28 {
					v36 = lda_u32(add64(a0, cat_w(add_r(a1, mul_r(splat(4u32 as u32), add_r(v17, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v27);
					(v39, v40, v41, v42) = (v27, 0u32, v18, v19);
					'l7: loop {
						'b12: {
							v43 = any(&v39);
							if v43 {
								v54 = clt_r(splat(v40 as u32), v36);
								v55 = and_r(v39, v54);
								v56 = any(&v55);
								if v56 {
									'b17: {
										v59 = add_r(v17, splat(8u32 as u32));
										v61 = add_r(v59, splat(4u32.wrapping_mul(v40) as u32));
										v63 = cge_r(v61, a2);
										v64 = and_r(v55, v63);
										v65 = bsl_r(v64, splat(4294967295u32 as u32), v41);
										v66 = orr_r(v42, v64);
										v67 = bic_r(v55, v66);
										v68 = any(&v67);
										if v68 {
											'b18: {
												v75 = lda_u32(add64(a0, cat_w(add_r(a1, mul_r(splat(4u32 as u32), v61)), R([vdupq_n_u32(0); 1]))), v67);
												v76 = ceq_r(v75, splat(1u32 as u32));
												v77 = v76;
												v78 = and_r(v67, v77);
												v79 = any(&v78);
												if v79 {
													v89 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v61, splat(2u32 as u32))));
													v92 = lda_u32(add64(a0, cat_w(v89, R([vdupq_n_u32(0); 1]))), v78);
													v93 = cat_w(v92, R([vdupq_n_u32(0); 1]));
													v97 = lda_u32(add64(a0, cat_w(add_r(v89, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v78);
													v103 = bsl_r(v78, eq64(orr_r(v93, shl64(cat_w(v97, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), a3), v76);
													v106 = v103;
													break 'b18;
												} else {
													v106 = v76;
													break 'b18;
												}
											}
											v107 = v106;
											v108 = and_r(v67, v107);
											v109 = bsl_r(v108, v61, v65);
											v110 = orr_r(v66, v108);
											(v82, v83) = (v110, v109);
											break 'b17;
										} else {
											(v82, v83) = (v66, v65);
											break 'b17;
										}
									}
									v84 = bic_r(v55, v82);
									v85 = any(&v84);
									if v85 {
										v112 = v40.wrapping_add(1u32);
										(v39, v40, v41, v42) = (v84, v112, v83, v82);
										continue 'l7;
									} else {
										(v45, v46) = (v82, v83);
										break 'b12;
									}
								} else {
									(v45, v46) = (v42, v41);
									break 'b12;
								}
							} else {
								(v45, v46) = (v42, v41);
								break 'b12;
							}
						}
						v47 = bic_r(v27, v45);
						v51 = bsl_r(v47, add_r(v17, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v36))), v17);
						(v16, v17, v18, v19) = (v47, v51, v46, v45);
						continue 'l1;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v22 = bic_r(v1, v19);
		return bsl_r(v22, splat(4294967295u32 as u32), v18);
	}
}

/// `ch_arg`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5e2f85447e0e5e14(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: i64) -> R<1> {
	let mut v1: R<1>;
	let mut v10: R<1>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v43: R<1>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: u64;
	let mut v25: u64;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v41: R<1>;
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
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v79: R<2>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v100: R<1>;
	'b3: {
		v1 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v15 = 0u32;
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v17 == 4294967295u32)) {
			v43 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v21 = fla((fp as u64).wrapping_add(8192), 368);
			v22 = fla((fp as u64).wrapping_add(39680), 368);
			v23 = (fp as u64).wrapping_add(51456);
			i2e8ee27b6599c040(cx, fp.wrapping_add(75264), v1, a0, v17);
			v25 = (fp as u64).wrapping_add(93184);
			cpy(at((fp as u64).wrapping_add(39680), iota(0), 368), [(v25 as u64); 16], &v1, 368);
			v28 = fla((fp as u64).wrapping_add(39984), 368);
			stj_u32(v1, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(39984)).wrapping_add(j as u64 * 368)) as *mut u8);
			v30 = fla((fp as u64).wrapping_add(39960), 368);
			stj_u64(v1, splat64(16u64 as u64), |j| (((fp as u64).wrapping_add(39960)).wrapping_add(j as u64 * 368)) as *mut u8);
			v32 = fla((fp as u64).wrapping_add(39944), 368);
			stj_u64(v1, a1, |j| (((fp as u64).wrapping_add(39944)).wrapping_add(j as u64 * 368)) as *mut u8);
			v34 = fla((fp as u64).wrapping_add(39952), 368);
			stj_u64(v1, a2, |j| (((fp as u64).wrapping_add(39952)).wrapping_add(j as u64 * 368)) as *mut u8);
			v36 = fla((fp as u64).wrapping_add(63488), 4);
			v38 = fla((fp as u64).wrapping_add(19968), 4);
			cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(39680), &v1, 368);
			v41 = i97c31c9a2bd62152(cx, fp.wrapping_add(32768), v1, v21);
			(v45, v46, v47, v48) = (v1, v41, splat(v15 as u32), v10);
			'l4: loop {
				'b9: {
					v49 = any(&v45);
					if v49 {
						v57 = cne_r(v46, splat(4294967295u32 as u32));
						v58 = and_r(v45, v57);
						v59 = any(&v58);
						if v59 {
							'b12: {
								v62 = ib970d53ed4c37558(cx, fp.wrapping_add(32768), v58, a0, splat(v17 as u32), v46, splat(2u32 as u32));
								v63 = eq64(v62, a3);
								v64 = v63;
								v65 = and_r(v58, v64);
								v66 = any(&v65);
								if v66 {
									v69 = ib970d53ed4c37558(cx, fp.wrapping_add(32768), v65, a0, splat(v17 as u32), v46, splat(3u32 as u32));
									v71 = bsl_r(v65, eq64(v69, a4), v63);
									v74 = v71;
									break 'b12;
								} else {
									v74 = v63;
									break 'b12;
								}
							}
							'b15: {
								v75 = v74;
								v76 = and_r(v58, v75);
								v77 = any(&v76);
								if v77 {
									v79 = ib970d53ed4c37558(cx, fp.wrapping_add(32768), v76, a0, splat(v17 as u32), v46, splat(4u32 as u32));
									v81 = bsl_r(v76, eq64(v79, splat64(a5 as u64)), v74);
									v84 = v81;
									break 'b15;
								} else {
									v84 = v74;
									break 'b15;
								}
							}
							'b18: {
								v85 = v84;
								v86 = and_r(v58, v85);
								v87 = any(&v86);
								if v87 {
									v89 = ib970d53ed4c37558(cx, fp.wrapping_add(32768), v86, a0, splat(v17 as u32), v46, splat(5u32 as u32));
									v91 = bsl_r(v86, (lo::<1, 2>(v89)), v47);
									v92 = orr_r(v48, v86);
									(v95, v96) = (v92, v91);
									break 'b18;
								} else {
									(v95, v96) = (v48, v47);
									break 'b18;
								}
							}
							v97 = bic_r(v58, v95);
							v98 = any(&v97);
							if v98 {
								v100 = i97c31c9a2bd62152(cx, fp.wrapping_add(32768), v97, v21);
								(v45, v46, v47, v48) = (v97, v100, v96, v95);
								continue 'l4;
							} else {
								(v51, v52) = (v95, v96);
								break 'b9;
							}
						} else {
							(v51, v52) = (v48, v47);
							break 'b9;
						}
					} else {
						(v51, v52) = (v48, v47);
						break 'b9;
					}
				}
				v53 = bic_r(v1, v51);
				v54 = bsl_r(v53, splat(4294967295u32 as u32), v52);
				v43 = v54;
				break 'b3;
			}
		}
	}
	return v43;
}

/// `ic_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5e965338c0b00807(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> i64 {
	let mut v17: R<1>;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v36: i64;
	let mut v42: i64;
	let mut v44: u64;
	let mut v45: u64;
	let mut v46: u64;
	let mut v47: u64;
	let mut v55: u64;
	let mut v85: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v63: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v77: i64;
	let mut v79: u64;
	let mut v82: u64;
	let mut v91: u32;
	let mut v92: u32;
	let mut v98: u32;
	let mut v151: bool;
	let mut v94: u32;
	let mut v95: u32;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v102: u64;
	let mut v161: u64;
	let mut v156: u64;
	let mut v157: u64;
	let mut v158: u64;
	let mut v159: u64;
	let mut v215: u64;
	let mut v216: u64;
	let mut v217: u32;
	let mut v219: u32;
	let mut v220: u64;
	let mut v221: u64;
	let mut v226: u64;
	let mut v227: u64;
	let mut v228: u64;
	let mut v229: u64;
	let mut v232: u64;
	let mut v233: u64;
	let mut v234: u64;
	let mut v235: u64;
	let mut v109: u32;
	let mut v110: u32;
	let mut v122: u64;
	let mut v163: i64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: i64;
	let mut v169: u64;
	let mut v170: i64;
	let mut v174: u64;
	let mut v178: i64;
	let mut v180: i64;
	let mut v181: i64;
	let mut v183: i64;
	let mut v188: u64;
	let mut v241: u64;
	let mut v349: u64;
	let mut v111: bool;
	let mut v124: u32;
	let mut v126: u32;
	let mut v127: u32;
	let mut v130: u64;
	let mut v134: u64;
	let mut v136: u64;
	let mut v137: u64;
	let mut v144: i64;
	let mut v146: u64;
	let mut v149: u64;
	let mut v190: u32;
	let mut v192: u32;
	let mut v193: u32;
	let mut v196: u64;
	let mut v200: u64;
	let mut v202: u64;
	let mut v203: u64;
	let mut v208: u64;
	let mut v210: u64;
	let mut v213: u64;
	let mut v243: u32;
	let mut v245: u32;
	let mut v246: u32;
	let mut v249: u64;
	let mut v253: u64;
	let mut v255: u64;
	let mut v256: u64;
	let mut v261: u64;
	let mut v262: u64;
	let mut v264: u64;
	let mut v267: u64;
	let mut v270: u64;
	let mut v351: u32;
	let mut v353: u32;
	let mut v354: u32;
	let mut v357: u64;
	let mut v361: u64;
	let mut v363: u64;
	let mut v364: u64;
	let mut v369: u64;
	let mut v370: u64;
	let mut v371: u64;
	let mut v372: u64;
	let mut v375: u64;
	let mut v378: u64;
	let mut v275: u64;
	let mut v383: u64;
	let mut v277: u32;
	let mut v279: u32;
	let mut v280: u32;
	let mut v283: u64;
	let mut v287: u64;
	let mut v289: u64;
	let mut v290: u64;
	let mut v295: u64;
	let mut v297: u32;
	let mut v298: u64;
	let mut v299: u64;
	let mut v301: u64;
	let mut v302: u64;
	let mut v304: u64;
	let mut v307: u64;
	let mut v310: u64;
	let mut v385: u32;
	let mut v387: u32;
	let mut v388: u32;
	let mut v391: u64;
	let mut v395: u64;
	let mut v397: u64;
	let mut v398: u64;
	let mut v405: i64;
	let mut v407: u64;
	let mut v410: u64;
	let mut v315: u64;
	let mut v317: u32;
	let mut v319: u32;
	let mut v320: u32;
	let mut v323: u64;
	let mut v327: u64;
	let mut v329: u64;
	let mut v330: u64;
	let mut v335: u64;
	let mut v337: i64;
	let mut v339: i64;
	let mut v341: u64;
	let mut v344: u64;
	'b3: {
		v17 = k;
		v30 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v36 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		if ((v30 == 0u32)) {
			v42 = v36;
			break 'b3;
		} else {
			if ((v30 == 1u32)) {
				'b10: {
					v44 = i235bd4e8db1c3139(cx, fp.wrapping_add(4096), v17, a0);
					v45 = (a1 as u64);
					v46 = (v32 as u64);
					v47 = v45.wrapping_mul(v46);
					if ((v32 == 0u32)) {
						v55 = 0u64;
						break 'b10;
					} else {
						if ((v32 >= 64u32)) {
							v79 = (!0u64);
							v55 = v79;
							break 'b10;
						} else {
							v82 = 1u64.wrapping_shl(v46 as u32).wrapping_sub(1u64);
							v55 = v82;
							break 'b10;
						}
					}
				}
				v57 = (v47.wrapping_shr(6u64 as u32) as u32);
				v59 = (((v47 & 63u64)) as u32);
				v60 = 8u32.wrapping_mul(v57);
				v63 = (((v44.wrapping_add(((v60 as u64))) as u64)) as *const u64).read_unaligned();
				v67 = (((v44.wrapping_add(((v60.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
				v69 = v63.wrapping_shr(((v59 as u64)) as u32);
				v70 = v67.wrapping_shl(1u64 as u32);
				v77 = v36.wrapping_add(((((((v69 | v70.wrapping_shl(((63u32.wrapping_sub(v59) as u64)) as u32))) & v55)) as i64)));
				v42 = v77;
				break 'b3;
			} else {
				if ((v30 == 2u32)) {
					'b18: {
						v85 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
						if ((v85.wrapping_sub(0u32) > 1u32)) {
							(v91, v92) = (0u32, v85);
							'l17: loop {
								'b34: {
									v94 = v91.wrapping_add(v92).checked_div(2u32).unwrap_or(0);
									v95 = i8e02a017fcbbf78f(cx, fp.wrapping_add(4096), v17, a0, v94);
									if ((v95 <= a1)) {
										(v109, v110) = (v92, v94);
										break 'b34;
									} else {
										(v109, v110) = (v94, v91);
										break 'b34;
									}
								}
								v111 = any(&v17);
								if v111 {
									if ((v109.wrapping_sub(v110) > 1u32)) {
										(v91, v92) = (v110, v109);
										continue 'l17;
									} else {
										v98 = v110;
										break 'b18;
									}
								} else {
									v98 = v110;
									break 'b18;
								}
							}
						} else {
							v98 = 0u32;
							break 'b18;
						}
					}
					'b35: {
						v99 = i235bd4e8db1c3139(cx, fp.wrapping_add(4096), v17, a0);
						v100 = (v98 as u64);
						v101 = (v32 as u64);
						v102 = v100.wrapping_mul(v101);
						if ((v32 == 0u32)) {
							v122 = 0u64;
							break 'b35;
						} else {
							if ((v32 >= 64u32)) {
								v146 = (!0u64);
								v122 = v146;
								break 'b35;
							} else {
								v149 = 1u64.wrapping_shl(v101 as u32).wrapping_sub(1u64);
								v122 = v149;
								break 'b35;
							}
						}
					}
					v124 = (v102.wrapping_shr(6u64 as u32) as u32);
					v126 = (((v102 & 63u64)) as u32);
					v127 = 8u32.wrapping_mul(v124);
					v130 = (((v99.wrapping_add(((v127 as u64))) as u64)) as *const u64).read_unaligned();
					v134 = (((v99.wrapping_add(((v127.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
					v136 = v130.wrapping_shr(((v126 as u64)) as u32);
					v137 = v134.wrapping_shl(1u64 as u32);
					v144 = v36.wrapping_add(((((((v136 | v137.wrapping_shl(((63u32.wrapping_sub(v126) as u64)) as u32))) & v122)) as i64)));
					v42 = v144;
					break 'b3;
				} else {
					if ((v30 == 3u32)) {
						'b27: {
							v151 = (v32 == 0u32);
							if v151 {
								v161 = 0u64;
								break 'b27;
							} else {
								'b38: {
									v156 = i235bd4e8db1c3139(cx, fp.wrapping_add(4096), v17, a0);
									v157 = (a1 as u64);
									v158 = (v32 as u64);
									v159 = v157.wrapping_mul(v158);
									if v151 {
										v188 = 0u64;
										break 'b38;
									} else {
										if ((v32 >= 64u32)) {
											v210 = (!0u64);
											v188 = v210;
											break 'b38;
										} else {
											v213 = 1u64.wrapping_shl(v158 as u32).wrapping_sub(1u64);
											v188 = v213;
											break 'b38;
										}
									}
								}
								v190 = (v159.wrapping_shr(6u64 as u32) as u32);
								v192 = (((v159 & 63u64)) as u32);
								v193 = 8u32.wrapping_mul(v190);
								v196 = (((v156.wrapping_add(((v193 as u64))) as u64)) as *const u64).read_unaligned();
								v200 = (((v156.wrapping_add(((v193.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v202 = v196.wrapping_shr(((v192 as u64)) as u32);
								v203 = v200.wrapping_shl(1u64 as u32);
								v208 = (((v202 | v203.wrapping_shl(((63u32.wrapping_sub(v192) as u64)) as u32))) & v188);
								v161 = v208;
								break 'b27;
							}
						}
						v163 = (((a0.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
						v164 = (v163 as u64);
						v165 = (a1 as u64);
						v166 = (v164 as i64);
						v169 = v165.wrapping_mul(((((v166 as u32)) as u64)));
						v170 = (a1 as i64);
						v174 = ((v170.wrapping_mul(v166.wrapping_shr((32i64 as i64) as u32)) as u64)).wrapping_shl(16u64 as u32);
						v178 = v36.wrapping_add(((v174.wrapping_add(v169.wrapping_shr(16u64 as u32)) as i64)));
						v180 = (((a0.wrapping_add(40u64) as u64)) as *const i64).read_unaligned();
						v181 = v178.wrapping_add(v180);
						v183 = v181.wrapping_add(((v161 as i64)));
						v42 = v183;
						break 'b3;
					} else {
						if ((v30 == 4u32)) {
							'b41: {
								v215 = i1c86176e51c8829d(cx, fp.wrapping_add(4096), v17, a0);
								v216 = (v215 as u64);
								v217 = a1.wrapping_shr(7u32 as u32);
								v219 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v220 = (v219 as u64);
								v221 = (v32 as u64);
								v226 = v220.wrapping_mul(v221).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64).wrapping_mul(64u64);
								v227 = (v216 as u64);
								v228 = (v217 as u64);
								v229 = v228.wrapping_mul(v221);
								if ((v32 == 0u32)) {
									v241 = 0u64;
									break 'b41;
								} else {
									if ((v32 >= 64u32)) {
										v267 = (!0u64);
										v241 = v267;
										break 'b41;
									} else {
										v270 = 1u64.wrapping_shl(v221 as u32).wrapping_sub(1u64);
										v241 = v270;
										break 'b41;
									}
								}
							}
							'b55: {
								v243 = (v229.wrapping_shr(6u64 as u32) as u32);
								v245 = (((v229 & 63u64)) as u32);
								v246 = 8u32.wrapping_mul(v243);
								v249 = (((v227.wrapping_add(((v246 as u64))) as u64)) as *const u64).read_unaligned();
								v253 = (((v227.wrapping_add(((v246.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v255 = v249.wrapping_shr(((v245 as u64)) as u32);
								v256 = v253.wrapping_shl(1u64 as u32);
								v261 = (((v255 | v256.wrapping_shl(((63u32.wrapping_sub(v245) as u64)) as u32))) & v241);
								v262 = (v34 as u64);
								v264 = v226.wrapping_add(v228.wrapping_mul(v262));
								if ((v34 == 0u32)) {
									v275 = 0u64;
									break 'b55;
								} else {
									if ((v34 >= 64u32)) {
										v307 = (!0u64);
										v275 = v307;
										break 'b55;
									} else {
										v310 = 1u64.wrapping_shl(v262 as u32).wrapping_sub(1u64);
										v275 = v310;
										break 'b55;
									}
								}
							}
							'b63: {
								v277 = (v264.wrapping_shr(6u64 as u32) as u32);
								v279 = (((v264 & 63u64)) as u32);
								v280 = 8u32.wrapping_mul(v277);
								v283 = (((v227.wrapping_add(((v280 as u64))) as u64)) as *const u64).read_unaligned();
								v287 = (((v227.wrapping_add(((v280.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v289 = v283.wrapping_shr(((v279 as u64)) as u32);
								v290 = v287.wrapping_shl(1u64 as u32);
								v295 = (((v289 | v290.wrapping_shl(((63u32.wrapping_sub(v279) as u64)) as u32))) & v275);
								v297 = (((v295 & 127u64)) as u32);
								v298 = i235bd4e8db1c3139(cx, fp.wrapping_add(4096), v17, a0);
								v299 = v295.wrapping_shr(7u64 as u32);
								v301 = (((a1 & 127u32)) as u64);
								v302 = (v297 as u64);
								v304 = v299.wrapping_add(v301.wrapping_mul(v302));
								if ((v297 == 0u32)) {
									v315 = 0u64;
									break 'b63;
								} else {
									if ((v297 >= 64u32)) {
										v341 = (!0u64);
										v315 = v341;
										break 'b63;
									} else {
										v344 = 1u64.wrapping_shl(v302 as u32).wrapping_sub(1u64);
										v315 = v344;
										break 'b63;
									}
								}
							}
							v317 = (v304.wrapping_shr(6u64 as u32) as u32);
							v319 = (((v304 & 63u64)) as u32);
							v320 = 8u32.wrapping_mul(v317);
							v323 = (((v298.wrapping_add(((v320 as u64))) as u64)) as *const u64).read_unaligned();
							v327 = (((v298.wrapping_add(((v320.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
							v329 = v323.wrapping_shr(((v319 as u64)) as u32);
							v330 = v327.wrapping_shl(1u64 as u32);
							v335 = (((v329 | v330.wrapping_shl(((63u32.wrapping_sub(v319) as u64)) as u32))) & v315);
							v337 = v36.wrapping_add(((v261 as i64)));
							v339 = v337.wrapping_add(((v335 as i64)));
							v42 = v339;
							break 'b3;
						} else {
							'b44: {
								v232 = i235bd4e8db1c3139(cx, fp.wrapping_add(4096), v17, a0);
								v233 = (a1 as u64);
								v234 = (v34 as u64);
								v235 = v233.wrapping_mul(v234);
								if ((v34 == 0u32)) {
									v349 = 0u64;
									break 'b44;
								} else {
									if ((v34 >= 64u32)) {
										v375 = (!0u64);
										v349 = v375;
										break 'b44;
									} else {
										v378 = 1u64.wrapping_shl(v234 as u32).wrapping_sub(1u64);
										v349 = v378;
										break 'b44;
									}
								}
							}
							'b58: {
								v351 = (v235.wrapping_shr(6u64 as u32) as u32);
								v353 = (((v235 & 63u64)) as u32);
								v354 = 8u32.wrapping_mul(v351);
								v357 = (((v232.wrapping_add(((v354 as u64))) as u64)) as *const u64).read_unaligned();
								v361 = (((v232.wrapping_add(((v354.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v363 = v357.wrapping_shr(((v353 as u64)) as u32);
								v364 = v361.wrapping_shl(1u64 as u32);
								v369 = (((v363 | v364.wrapping_shl(((63u32.wrapping_sub(v353) as u64)) as u32))) & v349);
								v370 = i1c86176e51c8829d(cx, fp.wrapping_add(4096), v17, a0);
								v371 = (v32 as u64);
								v372 = v369.wrapping_mul(v371);
								if ((v32 == 0u32)) {
									v383 = 0u64;
									break 'b58;
								} else {
									if ((v32 >= 64u32)) {
										v407 = (!0u64);
										v383 = v407;
										break 'b58;
									} else {
										v410 = 1u64.wrapping_shl(v371 as u32).wrapping_sub(1u64);
										v383 = v410;
										break 'b58;
									}
								}
							}
							v385 = (v372.wrapping_shr(6u64 as u32) as u32);
							v387 = (((v372 & 63u64)) as u32);
							v388 = 8u32.wrapping_mul(v385);
							v391 = (((v370.wrapping_add(((v388 as u64))) as u64)) as *const u64).read_unaligned();
							v395 = (((v370.wrapping_add(((v388.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
							v397 = v391.wrapping_shr(((v387 as u64)) as u32);
							v398 = v395.wrapping_shl(1u64 as u32);
							v405 = v36.wrapping_add(((((((v397 | v398.wrapping_shl(((63u32.wrapping_sub(v387) as u64)) as u32))) & v383)) as i64)));
							v42 = v405;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v42;
}

/// `sk_group_remove`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5e9fc431107a7ae2(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: u32, a3: u64, a4: u32, a5: u32, a6: R<1>, a7: u32, a8: u64) {
	let mut v8: R<1>;
	let mut v30: u32;
	let mut v34: u32;
	let mut v39: u64;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: u64;
	let mut v56: u32;
	let mut v59: u32;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v84: R<2>;
	let mut v85: u64;
	let mut v87: R<2>;
	let mut v90: R<1>;
	let mut v93: R<2>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v101: R<1>;
	let mut v102: u64;
	let mut v104: R<1>;
	let mut v106: R<2>;
	let mut v109: R<1>;
	let mut v110: R<2>;
	let mut v111: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v112: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v140: R<1>;
	let mut v156: bool;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: u64;
	let mut v166: R<2>;
	let mut v167: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v175: R<1>;
	let mut v180: R<1>;
	v8 = k;
	v30 = a4.wrapping_add(40u32);
	v34 = (((a3.wrapping_add(((v30.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
	if ((v34 == 0u32)) {
		return ;
	} else {
		v39 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		if ((v39 != 3u64)) {
			'b9: {
				v43 = ceq_r(a6, splat(0u32 as u32));
				v44 = and_r(v8, v43);
				v45 = any(&v44);
				if v45 {
					ie16f70e4bf0d56b8(cx, fp.wrapping_add(9728), v44, a0, a1, a2, a3, a4, a5, 0u32, v34);
					break 'b9;
				} else {
					break 'b9;
				}
			}
			return ;
		} else {
			'b10: {
				v47 = (((a0 as u64)) as *const u64).read_unaligned();
				if ((v47 < ((v34 as u64)))) {
					v56 = (v47 as u32);
					v59 = v56;
					break 'b10;
				} else {
					v59 = v34;
					break 'b10;
				}
			}
			(v61, v62) = (v8, a6);
			'l11: loop {
				'b16: {
					v63 = any(&v61);
					if v63 {
						v72 = clt_r(v62, splat(v59 as u32));
						v73 = and_r(v61, v72);
						v74 = any(&v73);
						if v74 {
							v77 = i0897d5631ca9f083(cx, fp.wrapping_add(11264), v73, a3, splat(v30 as u32), v62, splat(1u32 as u32));
							v80 = i9713e780f8a96329(cx, fp.wrapping_add(9728), v73, a1, splat(a2 as u32), (lo::<1, 2>(v77)), splat(a5 as u32));
							v84 = i9adbae628bffef8b(cx, fp.wrapping_add(10752), v73, 0u64, 0u32, v80);
							v85 = a0.wrapping_add(336u64);
							v87 = v84;
							v90 = lo::<1, 2>(and_r(shr64(v87, (8u64 as u32) % 64), splat64(255u64 as u64)));
							v93 = add64(splat64(v85 as u64), mul64(cat_w(v90, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v96 = eq64(and_r(v87, splat64(1u64 as u64)), splat64(0u64 as u64));
							v97 = bic_r(v73, v96);
							{ let a = at(0u64.wrapping_add((v85 as u64)), v90, 4); let xs = words1(sub_r(R([vdupq_n_u32(0); 1]), bsl_r(v97, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32)))); let ys = [0; 16]; let b = bits(&v73); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
							v102 = a0.wrapping_add(51536u64);
							v104 = lo::<1, 2>(shr64(v87, (56u64 as u32) % 64));
							v106 = orr_r(shl64(v87, (8u64 as u32) % 64), splat64(128u64 as u64));
							(v109, v110, v111) = (v73, v106, splat(0u32 as u32));
							'l17: loop {
								'b25: {
									v112 = any(&v109);
									if v112 {
										v129 = eq64(and_r(v110, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
										v130 = and_r(v109, v129);
										v131 = any(&v130);
										if v131 {
											v135 = bsl_w(v130, shl64(v110, (1u64 as u32) % 64), v110);
											v137 = bsl_r(v130, add_r(v111, splat(1u32 as u32)), v111);
											(v109, v110, v111) = (v130, v135, v137);
											continue 'l17;
										} else {
											break 'b25;
										}
									} else {
										break 'b25;
									}
								}
								v114 = add_r(v111, splat(1u32 as u32));
								v115 = mul_r(v104, splat(32u32 as u32));
								v117 = clt_r(v114, splat(32u32 as u32));
								v118 = bic_r(v73, v117);
								iee87e46bdc67ce59(cx, fp.wrapping_add(9728), v73, add64(splat64(v102 as u64), mul64(cat_w(sub_r(add_r(v115, bsl_r(v118, splat(32u32 as u32), v114)), splat(1u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))));
								if v74 {
									v140 = add_r(v62, splat(a7 as u32));
									(v61, v62) = (v73, v140);
									continue 'l11;
								} else {
									break 'b16;
								}
							}
						} else {
							break 'b16;
						}
					} else {
						break 'b16;
					}
				}
				'b22: {
					v67 = ceq_r(a6, splat(0u32 as u32));
					v68 = and_r(v8, v67);
					v69 = any(&v68);
					if v69 {
						(((a0 as u64)) as *mut u64).write_unaligned(v47.wrapping_sub(((v59 as u64))));
						break 'b22;
					} else {
						break 'b22;
					}
				}
				'b31: {
					if ((v59 != 0u32)) {
						(v154, v155) = (v8, a6);
						'l30: loop {
							v156 = any(&v154);
							if v156 {
								v159 = clt_r(v155, splat(256u32 as u32));
								v160 = and_r(v154, v159);
								v161 = any(&v160);
								if v161 {
									'b38: {
										v164 = a0.wrapping_add(80u64);
										v166 = add64(splat64(v164 as u64), cat_w(v155, R([vdupq_n_u32(0); 1])));
										v167 = ld_u8((0u64.wrapping_add((v164 as u64))) as *const u8, ix_on(v160, v155), 1);
										v170 = cle_r(v167, splat(32u32 as u32));
										v171 = and_r(v160, v170);
										v172 = any(&v171);
										if v172 {
											v175 = i8445819991f0af2a(cx, fp.wrapping_add(9728), v171, a0, v155);
											{ let i = words1(v155); stj_u8(v171, v175, |j| ((0u64.wrapping_add((v164 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b38;
										} else {
											break 'b38;
										}
									}
									if v161 {
										v180 = add_r(v155, splat(a7 as u32));
										(v154, v155) = (v160, v180);
										continue 'l30;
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
					} else {
						break 'b31;
					}
				}
				return ;
			}
		}
	}
}


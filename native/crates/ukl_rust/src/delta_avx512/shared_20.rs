//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `k0_pass_stmts_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f556b883ff576d3(cx: Cx) {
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
	i62b377caf755d0ed(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_xprobe`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f69c46f7bf87a4c(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) {
	let mut v2: R<1>;
	let mut v15: R<1>;
	let mut v16: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v38: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: u64;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v107: R<2>;
	let mut v111: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v89: R<1>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v103: u32;
	let mut v93: R<1>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v101: R<1>;
	v2 = k;
	(v15, v16, v17, v18, v19, v20, v21) = (v2, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v22 = any(&v15);
			if v22 {
				v38 = lda_u64(add64(a0, splat64(176u64 as u64)), v15);
				v42 = lda_u32(add64(v38, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v15);
				v43 = clt_r(splat(v16 as u32), v42);
				v46 = and_r(v43, clt_r(v17, splat(2u32 as u32)));
				v47 = and_r(v15, v46);
				v48 = any(&v47);
				if v48 {
					'b11: {
						v52 = lda_u64(add64(a0, splat64(184u64 as u64)), v47);
						v53 = ifc51fee8fee337db(cx, fp.wrapping_add(47616), v47, v52, a2, splat(v16 as u32));
						v54 = ceq_r(v53, splat(4294967295u32 as u32));
						v55 = v54;
						v56 = bic_r(v47, v55);
						v57 = any(&v56);
						if v57 {
							v60 = i3aeb3ca8119edaa5(cx, fp.wrapping_add(47616), v56, a0, a1, splat(v16 as u32));
							v62 = bsl_r(v56, ceq_r(v60, R([vdupq_n_u32(0); 1])), v54);
							v65 = v62;
							break 'b11;
						} else {
							v65 = v54;
							break 'b11;
						}
					}
					'b17: {
						v66 = v65;
						v67 = and_r(v47, v66);
						v68 = bic_r(v47, v67);
						v69 = any(&v68);
						if v69 {
							'b18: {
								v72 = ceq_r(v17, splat(0u32 as u32));
								v73 = and_r(v68, v72);
								v74 = bic_r(v68, v72);
								v75 = any(&v73);
								if v75 {
									v84 = bsl_r(v73, v53, v18);
									v85 = iec92abaca2332f2b(cx, fp.wrapping_add(47616), v73, a0, a1, splat(v16 as u32));
									v86 = bsl_w(v73, v85, v19);
									(v89, v90) = (v84, v86);
									break 'b18;
								} else {
									(v89, v90) = (v18, v19);
									break 'b18;
								}
							}
							'b23: {
								v91 = any(&v74);
								if v91 {
									v93 = bsl_r(v74, v53, v20);
									v94 = iec92abaca2332f2b(cx, fp.wrapping_add(47616), v74, a0, a1, splat(v16 as u32));
									v95 = bsl_w(v74, v94, v21);
									(v98, v99) = (v93, v95);
									break 'b23;
								} else {
									(v98, v99) = (v20, v21);
									break 'b23;
								}
							}
							v101 = bsl_r(v68, add_r(v17, splat(1u32 as u32)), v17);
							(v78, v79, v80, v81, v82) = (v101, v89, v90, v98, v99);
							break 'b17;
						} else {
							(v78, v79, v80, v81, v82) = (v17, v18, v19, v20, v21);
							break 'b17;
						}
					}
					if v48 {
						v103 = v16.wrapping_add(1u32);
						(v15, v16, v17, v18, v19, v20, v21) = (v47, v103, v78, v79, v80, v81, v82);
						continue 'l1;
					} else {
						(v24, v25, v26, v27, v28) = (v78, v79, v81, v80, v82);
						break 'b6;
					}
				} else {
					(v24, v25, v26, v27, v28) = (v17, v18, v20, v19, v21);
					break 'b6;
				}
			} else {
				(v24, v25, v26, v27, v28) = (v17, v18, v20, v19, v21);
				break 'b6;
			}
		}
		'b12: {
			v29 = fla((fp as u64).wrapping_add(11264), 376);
			v30 = fla((fp as u64).wrapping_add(23296), 376);
			v31 = (l64(a0)[first(&v2) & 15] as u64);
			v33 = eq64(a0, splat64(v31 as u64));
			v34 = bic_r(v2, v33);
			v35 = any(&v34);
			if v35 {
				i0a6f6ce25140bde8(cx, fp.wrapping_add(47616), v2, a0, a3);
				v107 = fla((fp as u64).wrapping_add(65536), 376);
				cpyb((fp as u64).wrapping_add(23296), (fp as u64).wrapping_add(65536), &v2, 376);
				break 'b12;
			} else {
				icb4a6b1717348632(cx, fp.wrapping_add(47616), v2, v31, a3);
				v111 = fla((fp as u64).wrapping_add(65536), 376);
				cpyb((fp as u64).wrapping_add(23296), (fp as u64).wrapping_add(65536), &v2, 376);
				break 'b12;
			}
		}
		cpyb((fp as u64).wrapping_add(11264), (fp as u64).wrapping_add(23296), &v2, 376);
		v115 = fla((fp as u64).wrapping_add(11568), 376);
		stj_u32(v2, v24, |j| (((fp as u64).wrapping_add(11568)).wrapping_add(j as u64 * 376)) as *mut u8);
		v117 = fla((fp as u64).wrapping_add(11544), 376);
		v118 = cat_w(v25, R([vdupq_n_u32(0); 1]));
		stj_u64(v2, orr_r(v118, shl64(cat_w(v26, R([vdupq_n_u32(0); 1])), (4u64 as u32) % 64)), |j| (((fp as u64).wrapping_add(11544)).wrapping_add(j as u64 * 376)) as *mut u8);
		v123 = fla((fp as u64).wrapping_add(11528), 376);
		stj_u64(v2, v27, |j| (((fp as u64).wrapping_add(11528)).wrapping_add(j as u64 * 376)) as *mut u8);
		v125 = fla((fp as u64).wrapping_add(11536), 376);
		stj_u64(v2, v28, |j| (((fp as u64).wrapping_add(11536)).wrapping_add(j as u64 * 376)) as *mut u8);
		v127 = fla((fp as u64).wrapping_add(35328), 376);
		cpyb((fp as u64).wrapping_add(35328), (fp as u64).wrapping_add(11264), &v2, 376);
		return ;
	}
}

/// `wv_flips`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3fd1e994d1c9be42(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>, a4: i32) -> R<1> {
	let mut v1: R<1>;
	let mut v21: R<2>;
	let mut v25: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<1>;
	let mut v44: u32;
	let mut v45: R<1>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v56: u32;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	'b5: {
		v1 = k;
		v21 = lda_u64(add64(a0, splat64(176u64 as u64)), v1);
		v25 = lda_u32_o(add64(v21, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
		v30 = ceq_r(cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v25.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(1u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
		v31 = and_r(v1, v30);
		v32 = bic_r(v1, v31);
		v33 = any(&v32);
		if v33 {
			'b6: {
				v35 = add64(a0, splat64(184u64 as u64));
				v36 = lda_u64(v35, v32);
				v37 = (a4 > (0i64 as i32));
				if v37 {
					v44 = 3u32;
					break 'b6;
				} else {
					v44 = 2u32;
					break 'b6;
				}
			}
			'b9: {
				v45 = mul_r(splat(8u32 as u32), a2);
				v51 = lda_u32_o(add64(v36, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v45, splat(v44 as u32)))), R([vdupq_n_u32(0); 1]))), v32);
				v52 = lda_u64(v35, v32);
				if v37 {
					v56 = 2u32;
					break 'b9;
				} else {
					v56 = 3u32;
					break 'b9;
				}
			}
			'b12: {
				v62 = lda_u32_o(add64(v52, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v45, splat(v56 as u32)))), R([vdupq_n_u32(0); 1]))), v32);
				v63 = ifbfa2664722340cd(cx, fp.wrapping_add(11264), v32, a0, a1, a2, v51, a3, v62);
				v64 = ceq_r(v63, splat(4294967295u32 as u32));
				v65 = v64;
				v66 = and_r(v32, v65);
				v67 = any(&v66);
				if v67 {
					v69 = ifbfa2664722340cd(cx, fp.wrapping_add(11264), v66, a0, a1, a2, v51, a3, v51);
					v71 = bsl_r(v66, ceq_r(v69, a3), v64);
					v74 = v71;
					break 'b12;
				} else {
					v74 = v64;
					break 'b12;
				}
			}
			v75 = bsl_r(v32, v74, splat(if true { u32::MAX } else { 0 }));
			v40 = v75;
			break 'b5;
		} else {
			v40 = splat(if true { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v40;
}

/// `consolidate_enckeys_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3fd52b67e6280cbe(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
								v142 = i479607ddfb6c7f21(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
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

/// `po_bound`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i403b28b76992f1ef(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v9: R<1>;
	let mut v17: bool;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: i64;
	let mut v47: R<1>;
	let mut v55: R<1>;
	let mut v56: u32;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v59: bool;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v104: R<1>;
	let mut v105: u32;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v108: bool;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v116: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v123: u64;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v99: u32;
	let mut v134: R<1>;
	let mut v142: R<1>;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v146: bool;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v177: u32;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v174: u32;
	'b5: {
		v4 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v17 = false;
		v20 = (l64(a0)[first(&v4) & 15] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v4, v22);
		v24 = (l64(a1)[first(&v4) & 15] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v4, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			'b7: {
				v32 = lda_u32(add64(a1, splat64(48u64 as u64)), v4);
				v34 = cne_r(v32, splat(0u32 as u32));
				v35 = and_r(v4, v34);
				v36 = any(&v35);
				if v36 {
					v42 = add64(a1, splat64(24u64 as u64));
					v43 = lda_u64(v42, v35);
					v44 = add64(a1, splat64(32u64 as u64));
					v45 = lda_u64(v44, v35);
					v46 = ((-1i64 as i32) as i64);
					v47 = ie1b4053892cc6088(cx, fp.wrapping_add(13312), v35, a0, v43, v45, splat64(v46 as u64), splat64(v46 as u64));
					(v55, v56, v57, v58) = (v35, 0u32, splat(if v17 { u32::MAX } else { 0 }), v9);
					'l6: loop {
						v59 = any(&v55);
						if v59 {
							v62 = clt_r(splat(v56 as u32), v47);
							v63 = and_r(v55, v62);
							v64 = any(&v63);
							if v64 {
								'b19: {
									v67 = lda_u64(v42, v63);
									v68 = lda_u64(v44, v63);
									v70 = i21f4b12fb5a48388(cx, fp.wrapping_add(13312), v63, a0, v67, v68, splat64(v46 as u64), splat64(v46 as u64), splat64(((v56 as i64)) as u64));
									v71 = cne_r(v70, splat(4294967295u32 as u32));
									v72 = v71;
									v73 = and_r(v63, v72);
									v74 = any(&v73);
									if v74 {
										v77 = lda_u64(v42, v73);
										v78 = cat_w(v70, R([vdupq_n_u32(0); 1]));
										v79 = fla((fp as u64).wrapping_add(12288), 8);
										v80 = i11a99f94c9be7376(cx, fp.wrapping_add(13312), v73, a0, v77, v78, v79);
										v82 = bsl_r(v73, ceq_r(v80, splat(1u32 as u32)), v71);
										v85 = v82;
										break 'b19;
									} else {
										v85 = v71;
										break 'b19;
									}
								}
								v86 = v85;
								v87 = and_r(v63, v86);
								v88 = fla((fp as u64).wrapping_add(12288), 8);
								v89 = ld64n((fp as u64).wrapping_add(12288) as u64);
								v92 = and_r(v85, eq64(v89, a2));
								v93 = and_r(v63, v92);
								v94 = bsl_r(v93, splat(if true { u32::MAX } else { 0 }), v57);
								v95 = orr_r(v58, v93);
								v96 = bic_r(v63, v95);
								v97 = any(&v96);
								if v97 {
									v99 = v56.wrapping_add(1u32);
									(v55, v56, v57, v58) = (v96, v99, v94, v95);
									continue 'l6;
								} else {
									(v50, v51) = (v95, v94);
									break 'b7;
								}
							} else {
								(v50, v51) = (v58, v57);
								break 'b7;
							}
						} else {
							(v50, v51) = (v58, v57);
							break 'b7;
						}
					}
				} else {
					(v50, v51) = (v9, splat(if v17 { u32::MAX } else { 0 }));
					break 'b7;
				}
			}
			v52 = bic_r(v4, v50);
			v53 = any(&v52);
			if v53 {
				(v104, v105, v106, v107) = (v52, 0u32, v50, v51);
				'l14: loop {
					'b22: {
						v108 = any(&v104);
						if v108 {
							v116 = lda_u32(add64(a1, splat64(52u64 as u64)), v104);
							v118 = clt_r(splat(v105 as u32), v116);
							v119 = and_r(v104, v118);
							v120 = any(&v119);
							if v120 {
								'b28: {
									v123 = (v105 as u64);
									v127 = eq64(and_r(shr64(a3, (v123 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
									v128 = and_r(v119, v127);
									v129 = bic_r(v119, v128);
									v130 = bic_r(v129, v106);
									v131 = any(&v130);
									if v131 {
										v134 = ic8c62067d8556b27(cx, fp.wrapping_add(13312), v130, a0, a1, splat(v105 as u32));
										(v142, v143, v144, v145) = (v130, 0u32, v107, v106);
										'l27: loop {
											v146 = any(&v142);
											if v146 {
												v149 = clt_r(splat(v143 as u32), v134);
												v150 = and_r(v142, v149);
												v151 = any(&v150);
												if v151 {
													v154 = fla((fp as u64).wrapping_add(12288), 8);
													v155 = lda_u64(a1, v150);
													v156 = add64(a1, splat64(72u64 as u64));
													v157 = lda_u64(a1, v150);
													v158 = i190297cd66dbeb50(cx, fp.wrapping_add(25600), v150, a0, v157, v156, splat(v105 as u32));
													v159 = ic5493950e0920a33(cx, fp.wrapping_add(25600), v150, a0, v155, v156, v158, splat(v143 as u32), v154);
													v160 = ceq_r(v159, splat(1u32 as u32));
													v161 = v160;
													v162 = and_r(v150, v161);
													v163 = ld64n((fp as u64).wrapping_add(12288) as u64);
													v166 = and_r(v160, eq64(v163, a2));
													v167 = and_r(v150, v166);
													v168 = bsl_r(v167, splat(if true { u32::MAX } else { 0 }), v144);
													v169 = orr_r(v145, v167);
													v170 = bic_r(v150, v169);
													v171 = any(&v170);
													if v171 {
														v174 = v143.wrapping_add(1u32);
														(v142, v143, v144, v145) = (v170, v174, v168, v169);
														continue 'l27;
													} else {
														(v137, v138) = (v169, v168);
														break 'b28;
													}
												} else {
													(v137, v138) = (v145, v144);
													break 'b28;
												}
											} else {
												(v137, v138) = (v145, v144);
												break 'b28;
											}
										}
									} else {
										(v137, v138) = (v106, v107);
										break 'b28;
									}
								}
								v139 = bic_r(v119, v137);
								v140 = any(&v139);
								if v140 {
									v177 = v105.wrapping_add(1u32);
									(v104, v105, v106, v107) = (v139, v177, v137, v138);
									continue 'l14;
								} else {
									(v110, v111) = (v137, v138);
									break 'b22;
								}
							} else {
								(v110, v111) = (v106, v107);
								break 'b22;
							}
						} else {
							(v110, v111) = (v106, v107);
							break 'b22;
						}
					}
					v112 = bic_r(v52, v110);
					v113 = bsl_r(v112, splat(if false { u32::MAX } else { 0 }), v111);
					v40 = v113;
					break 'b5;
				}
			} else {
				v40 = v51;
				break 'b5;
			}
		} else {
			v38 = i54bb5562cbf41814(cx, fp.wrapping_add(0), v4, v20, v24, a2, a3);
			v40 = v38;
			break 'b5;
		}
	}
	return v40;
}

/// `rg_bounds`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i407c0a0216ca7934(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<1>, a1: R<1>, a2: R<2>, a3: R<2>, a4: R<2>) {
	let mut v1: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: i64;
	let mut v25: i64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v58: bool;
	let mut v64: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v80: bool;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: bool;
	let mut v102: bool;
	v1 = k;
	v13 = (l64(a3)[first(&v1) & 15] as u64);
	v15 = eq64(a3, splat64(v13 as u64));
	v16 = bic_r(v1, v15);
	v17 = (l64(a4)[first(&v1) & 15] as u64);
	v19 = eq64(a4, splat64(v17 as u64));
	v20 = bic_r(v1, v19);
	v21 = orr_r(v16, v20);
	v22 = any(&v21);
	if v22 {
		'b7: {
			v24 = (9223372036854775808u64 as i64);
			v25 = (9223372036854775807u64 as i64);
			v26 = a1;
			v27 = bic_r(v1, v26);
			v29 = ceq_r(a0, splat(2u32 as u32));
			v30 = bic_r(v27, v29);
			v32 = ceq_r(a0, splat(3u32 as u32));
			v33 = bic_r(v30, v32);
			v35 = ceq_r(a0, splat(4u32 as u32));
			v36 = bic_r(v33, v35);
			v40 = bsl_r(v27, bsl_r(v30, bsl_r(v33, bsl_r(v36, splat(3u32 as u32), splat(2u32 as u32)), splat(5u32 as u32)), splat(4u32 as u32)), a0);
			sta_u64(a3, v1, splat64(v24 as u64));
			sta_u64(a4, v1, splat64(v25 as u64));
			v44 = ceq_r(v40, splat(2u32 as u32));
			v45 = and_r(v1, v44);
			v46 = bic_r(v1, v44);
			v47 = any(&v45);
			if v47 {
				'b8: {
					v52 = eq64(a2, splat64(v24 as u64));
					v53 = and_r(v45, v52);
					v54 = bic_r(v45, v52);
					v55 = any(&v53);
					if v55 {
						sta_u64(a3, v53, splat64(v25 as u64));
						sta_u64(a4, v53, splat64(v24 as u64));
						break 'b8;
					} else {
						break 'b8;
					}
				}
				v64 = any(&v54);
				if v64 {
					sta_u64(a4, v54, sub64(a2, splat64((1i64 as i64) as u64)));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		v58 = any(&v46);
		if v58 {
			'b15: {
				v71 = ceq_r(v40, splat(3u32 as u32));
				v72 = and_r(v46, v71);
				v73 = bic_r(v46, v71);
				v74 = any(&v72);
				if v74 {
					sta_u64(a4, v72, a2);
					break 'b15;
				} else {
					break 'b15;
				}
			}
			v80 = any(&v73);
			if v80 {
				'b22: {
					v83 = ceq_r(v40, splat(4u32 as u32));
					v84 = and_r(v73, v83);
					v85 = bic_r(v73, v83);
					v86 = any(&v84);
					if v86 {
						'b23: {
							v90 = eq64(a2, splat64(v25 as u64));
							v91 = and_r(v84, v90);
							v92 = bic_r(v84, v90);
							v93 = any(&v91);
							if v93 {
								sta_u64(a3, v91, splat64(v25 as u64));
								sta_u64(a4, v91, splat64(v24 as u64));
								break 'b23;
							} else {
								break 'b23;
							}
						}
						v102 = any(&v92);
						if v102 {
							sta_u64(a3, v92, add64(a2, splat64((1i64 as i64) as u64)));
							break 'b22;
						} else {
							break 'b22;
						}
					} else {
						break 'b22;
					}
				}
				v96 = any(&v85);
				if v96 {
					sta_u64(a3, v85, a2);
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
		i590584051d582612(cx, fp.wrapping_add(0), v1, a0, a1, a2, v13, v17);
		return ;
	}
}

/// `wv_proposed`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4089f72bd8e03f04(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>, a4: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v22: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v54: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: u64;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: u64;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: u64;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: u64;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v81: R<2>;
	let mut v85: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v109: R<1>;
	let mut v110: R<2>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v140: R<1>;
	let mut v150: R<2>;
	let mut v151: u64;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v141: R<1>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v148: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v159: R<2>;
	let mut v163: R<2>;
	let mut v173: bool;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v175: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v176: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v194: R<1>;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v206: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v207: R<1>;
	let mut v209: R<2>;
	let mut v211: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v221: R<1>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<1>;
	let mut v229: R<2>;
	let mut v231: R<1>;
	let mut v232: R<2>;
	let mut v233: u64;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: u64;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: u64;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: u64;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: u64;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: bool;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v261: R<2>;
	let mut v265: R<2>;
	let mut v273: R<1>;
	let mut v269: R<1>;
	let mut v271: R<1>;
	'b3: {
		v2 = k;
		v22 = 0u32;
		v24 = add64(a0, splat64(184u64 as u64));
		v25 = lda_u64(v24, v2);
		v26 = add64(a0, splat64(176u64 as u64));
		v27 = lda_u64(v26, v2);
		v31 = lda_u32_o(add64(v27, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
		v32 = ic9a7e615e60473cf(cx, fp.wrapping_add(64512), v2, v25, v31);
		v33 = lda_u64(v26, v2);
		v37 = lda_u32_o(add64(v33, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
		v39 = and_r(R([{ let r = 0usize; vshlq_u32(v37.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32));
		v40 = fla((fp as u64).wrapping_add(11008), 288);
		v41 = lda_u64(v26, v2);
		v42 = lda_u64(v24, v2);
		v43 = add64(a0, splat64(192u64 as u64));
		v44 = lda_u64(v43, v2);
		v45 = add64(a0, splat64(200u64 as u64));
		v46 = lda_u32(v45, v2);
		v47 = add64(a0, splat64(208u64 as u64));
		v48 = lda_u64(v26, v2);
		v50 = cat_w(add_r(a1, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]));
		v52 = lda_u32_o(add64(v48, v50), v2);
		v53 = fla((fp as u64).wrapping_add(20224), 288);
		v54 = (l64(a0)[first(&v2) & 15] as u64);
		v56 = eq64(a0, splat64(v54 as u64));
		v57 = bic_r(v2, v56);
		v58 = (l64(v41)[first(&v2) & 15] as u64);
		v60 = eq64(v41, splat64(v58 as u64));
		v61 = bic_r(v2, v60);
		v62 = orr_r(v57, v61);
		v63 = (l64(v42)[first(&v2) & 15] as u64);
		v65 = eq64(v42, splat64(v63 as u64));
		v66 = bic_r(v2, v65);
		v67 = orr_r(v62, v66);
		v68 = (l64(v44)[first(&v2) & 15] as u64);
		v70 = eq64(v44, splat64(v68 as u64));
		v71 = bic_r(v2, v70);
		v72 = orr_r(v67, v71);
		v73 = (l64(v47)[first(&v2) & 15] as u64);
		v75 = eq64(v47, splat64(v73 as u64));
		v76 = bic_r(v2, v75);
		v77 = orr_r(v72, v76);
		v78 = any(&v77);
		if v78 {
			i527201510294aa60(cx, fp.wrapping_add(64512), v2, a0, v41, v42, v44, v46, v47, v52, splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
			v81 = fla((fp as u64).wrapping_add(83968), 288);
			cpyb((fp as u64).wrapping_add(20224), (fp as u64).wrapping_add(83968), &v2, 288);
			break 'b3;
		} else {
			i5b9cb80e766d4f9e(cx, fp.wrapping_add(64512), v2, v54, v58, v63, v68, v46, v73, v52, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
			v85 = fla((fp as u64).wrapping_add(83968), 288);
			cpyb((fp as u64).wrapping_add(20224), (fp as u64).wrapping_add(83968), &v2, 288);
			break 'b3;
		}
	}
	'b8: {
		cpyb((fp as u64).wrapping_add(11008), (fp as u64).wrapping_add(20224), &v2, 288);
		v89 = lda_u64(v43, v2);
		v90 = lda_u64(v43, v2);
		v91 = lda_u32(v45, v2);
		v93 = lda_u32_o(add64(v90, splat64(324u64 as u64)), v2);
		v100 = lda_u32_o(add64(v89, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v93, v91), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v2);
		v102 = i6a402cdad0950251(cx, fp.wrapping_add(64512), v2, v40, v32, v39, v100);
		v104 = ceq_r(v102, splat(4294967295u32 as u32));
		v105 = and_r(v2, v104);
		v106 = bic_r(v2, v105);
		v107 = any(&v106);
		if v107 {
			v109 = ceq_r(v39, splat(4u32 as u32));
			v110 = lda_u64(v24, v106);
			v117 = lda_u32_o(add64(v110, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v32), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v106);
			v118 = ceq_r(v117, splat(4294967295u32 as u32));
			v120 = and_r(v109, v118);
			v121 = and_r(v106, v120);
			v122 = orr_r(v105, v121);
			v123 = bic_r(v106, v122);
			v124 = any(&v123);
			if v124 {
				'b13: {
					v129 = v109;
					v130 = and_r(v123, v129);
					v131 = bic_r(v123, v129);
					v132 = any(&v130);
					if v132 {
						v135 = v118;
						v136 = bic_r(v130, v135);
						v137 = any(&v136);
						if v137 {
							'b17: {
								v150 = fla((fp as u64).wrapping_add(70400), 80);
								v151 = (l64(a0)[first(&v136) & 15] as u64);
								v153 = eq64(a0, splat64(v151 as u64));
								v154 = bic_r(v136, v153);
								v155 = any(&v154);
								if v155 {
									i7be600293075a3b6(cx, fp.wrapping_add(73728), v136, a0, v117);
									v159 = fla((fp as u64).wrapping_add(82432), 80);
									cpyb((fp as u64).wrapping_add(70400), (fp as u64).wrapping_add(82432), &v136, 80);
									break 'b17;
								} else {
									i026a0bc39dc77f50(cx, fp.wrapping_add(73728), v136, v151, v117);
									v163 = fla((fp as u64).wrapping_add(82432), 80);
									cpyb((fp as u64).wrapping_add(70400), (fp as u64).wrapping_add(82432), &v136, 80);
									break 'b17;
								}
							}
							v167 = ld_u32(((fp as u64).wrapping_add(70400).wrapping_add(48u64)) as *const u8, iota(0), 80);
							v168 = bsl_r(v136, v167, splat(0u32 as u32));
							v140 = v168;
							break 'b13;
						} else {
							v140 = splat(0u32 as u32);
							break 'b13;
						}
					} else {
						v140 = splat(v22 as u32);
						break 'b13;
					}
				}
				v141 = bsl_r(v131, splat(0u32 as u32), v140);
				v142 = fla((fp as u64).wrapping_add(30464), 376);
				v143 = fla((fp as u64).wrapping_add(42496), 4);
				i3f69c46f7bf87a4c(cx, fp.wrapping_add(64512), v123, v40, a2, v32, v102);
				v145 = fla((fp as u64).wrapping_add(99840), 376);
				cpyb((fp as u64).wrapping_add(30464), (fp as u64).wrapping_add(99840), &v123, 376);
				v148 = ic28d88d251fa432d(cx, fp.wrapping_add(64512), v123, v142);
				(v170, v171, v172) = (v123, v148, splat(0u32 as u32));
				'l16: loop {
					'b22: {
						v173 = any(&v170);
						if v173 {
							v179 = cne_r(v171, splat(4294967295u32 as u32));
							v180 = and_r(v170, v179);
							v181 = any(&v180);
							if v181 {
								'b27: {
									v184 = and_r(v180, v129);
									v185 = any(&v184);
									if v185 {
										'b28: {
											v188 = cge_r(v171, v141);
											v189 = v188;
											v190 = bic_r(v184, v189);
											v191 = any(&v190);
											if v191 {
												v201 = ifcca75fec36dbc9b(cx, fp.wrapping_add(64512), v190, a0, v117, v171);
												v203 = bsl_r(v190, ceq_r(v201, R([vdupq_n_u32(0); 1])), v188);
												v206 = v203;
												break 'b28;
											} else {
												v206 = v188;
												break 'b28;
											}
										}
										v207 = bsl_r(v184, v206, v109);
										v194 = v207;
										break 'b27;
									} else {
										v194 = v109;
										break 'b27;
									}
								}
								'b33: {
									v195 = v194;
									v196 = and_r(v180, v195);
									v197 = bic_r(v180, v196);
									v198 = bic_r(v197, v122);
									v199 = any(&v198);
									if v199 {
										v209 = fla((fp as u64).wrapping_add(64512), 288);
										cpyb((fp as u64).wrapping_add(64512), (fp as u64).wrapping_add(11008), &v198, 288);
										v211 = i570b9f464b7cfab2(cx, fp.wrapping_add(75264), v198, v209, a2, v32, v102, v171, splat(4294967295u32 as u32));
										v213 = ceq_r(v211, R([vdupq_n_u32(0); 1]));
										v214 = and_r(v198, v213);
										v215 = orr_r(v196, v214);
										v216 = bic_r(v198, v215);
										v217 = bic_r(v216, v122);
										v218 = any(&v217);
										if v218 {
											'b38: {
												v225 = lda_u64(v26, v217);
												v226 = lda_u64(v24, v217);
												v227 = lda_u64(v43, v217);
												v228 = lda_u32(v45, v217);
												v229 = lda_u64(v26, v217);
												v231 = lda_u32(add64(v229, v50), v217);
												v232 = fla((fp as u64).wrapping_add(54784), 288);
												v233 = (l64(a0)[first(&v217) & 15] as u64);
												v235 = eq64(a0, splat64(v233 as u64));
												v236 = bic_r(v217, v235);
												v237 = (l64(v225)[first(&v217) & 15] as u64);
												v239 = eq64(v225, splat64(v237 as u64));
												v240 = bic_r(v217, v239);
												v241 = orr_r(v236, v240);
												v242 = (l64(v226)[first(&v217) & 15] as u64);
												v244 = eq64(v226, splat64(v242 as u64));
												v245 = bic_r(v217, v244);
												v246 = orr_r(v241, v245);
												v247 = (l64(v227)[first(&v217) & 15] as u64);
												v249 = eq64(v227, splat64(v247 as u64));
												v250 = bic_r(v217, v249);
												v251 = orr_r(v246, v250);
												v252 = (l64(v47)[first(&v217) & 15] as u64);
												v254 = eq64(v47, splat64(v252 as u64));
												v255 = bic_r(v217, v254);
												v256 = orr_r(v251, v255);
												v257 = any(&v256);
												if v257 {
													i527201510294aa60(cx, fp.wrapping_add(64512), v217, a0, v225, v226, v227, v228, v47, splat(4294967295u32 as u32), a2, v32, v102, v171, v231);
													v261 = fla((fp as u64).wrapping_add(83968), 288);
													cpyb((fp as u64).wrapping_add(54784), (fp as u64).wrapping_add(83968), &v217, 288);
													break 'b38;
												} else {
													ib86854dfa6c02dfc(cx, fp.wrapping_add(64512), v217, v233, v237, v242, v247, v228, v252, splat(4294967295u32 as u32), a2, v32, v102, v171, v231);
													v265 = fla((fp as u64).wrapping_add(83968), 288);
													cpyb((fp as u64).wrapping_add(54784), (fp as u64).wrapping_add(83968), &v217, 288);
													break 'b38;
												}
											}
											v269 = i371f26c6880074c4(cx, fp.wrapping_add(64512), v217, v232, a1, false, a3, add_r(a4, v172));
											v271 = bsl_r(v217, add_r(v172, v269), v172);
											v221 = v271;
											break 'b33;
										} else {
											v221 = v172;
											break 'b33;
										}
									} else {
										v221 = v172;
										break 'b33;
									}
								}
								v222 = bic_r(v180, v122);
								v223 = any(&v222);
								if v223 {
									v273 = ic28d88d251fa432d(cx, fp.wrapping_add(64512), v222, v142);
									(v170, v171, v172) = (v222, v273, v221);
									continue 'l16;
								} else {
									v175 = v221;
									break 'b22;
								}
							} else {
								v175 = v172;
								break 'b22;
							}
						} else {
							v175 = v172;
							break 'b22;
						}
					}
					v176 = bsl_r(v123, v175, splat(0u32 as u32));
					v127 = v176;
					break 'b8;
				}
			} else {
				v127 = splat(0u32 as u32);
				break 'b8;
			}
		} else {
			v127 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v127;
}

/// `consolidate_sketch_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i409f3b21eb0c770e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<1>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v13: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v24: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v44: u32;
	let mut v37: u64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v42: u32;
	'b3: {
		v3 = k;
		v10 = (fp as u64).wrapping_add(7424);
		v11 = (fp as u64).wrapping_add(14336);
		i26cf2f84b2f47a66(cx, fp.wrapping_add(26112), v3, a0, a1, a2, true);
		v13 = (fp as u64).wrapping_add(46080);
		core::ptr::copy((v13 as u64) as *const u8, (v11 as u64) as *mut u8, 216);
		core::ptr::copy((v13 as u64) as *const u8, (v10 as u64) as *mut u8, 216);
		v17 = (((v11.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v18 = (fp as u64).wrapping_add(21248);
		v19 = a1.wrapping_add(4u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		v21 = icf4e1a1928d3c175(cx, fp.wrapping_add(26112), v3, a0, v20);
		v22 = (fp as u64).wrapping_add(23296);
		ib6f89b729b1e0310(cx, fp.wrapping_add(26112), v3, v21, v17);
		v24 = (fp as u64).wrapping_add(29184);
		core::ptr::copy((v24 as u64) as *const u8, (v18 as u64) as *mut u8, 64);
		v27 = (((v19 as u64)) as *const u32).read_unaligned();
		v28 = icf4e1a1928d3c175(cx, fp.wrapping_add(26112), v3, a0, v27);
		v29 = (fp as u64).wrapping_add(26112);
		core::ptr::copy((v18 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
		v31 = (((v29 as u64)) as *const u64).read_unaligned();
		v33 = (((v31.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v33 != 0u32)) {
			v44 = 0u32;
			break 'b3;
		} else {
			v37 = (fp as u64).wrapping_add(26112);
			core::ptr::copy((v10 as u64) as *const u8, (v37 as u64) as *mut u8, 216);
			v39 = (fp as u64).wrapping_add(26296);
			v40 = (((v39 as u64)) as *const u64).read_unaligned();
			v42 = (((v40.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v44 = v42;
			break 'b3;
		}
	}
	return v44;
}

/// `merge_encplan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i40a666347531f58f(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: u32;
	let mut v77: bool;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: R<1>;
	let mut v94: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v109: u64;
	let mut v110: u64;
	let mut v112: u64;
	let mut v116: u32;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: u64;
	let mut v123: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u64;
	let mut v142: u64;
	let mut v144: u64;
	v6 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7936);
	v50 = (fp as u64).wrapping_add(13568);
	if62cd387a848791b(cx, fp.wrapping_add(56832), v6);
	v52 = (fp as u64).wrapping_add(73728);
	core::ptr::copy((v52 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = if762121b01fc084b(cx, fp.wrapping_add(56832), v6, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = id2ad57e00e046617(cx, fp.wrapping_add(56832), v6, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v47) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v76 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v77 = (v76 != 0u32);
			if v77 {
				v84 = v77;
				break 'b5;
			} else {
				v81 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v82 = (v81 != 0u32);
				v84 = v82;
				break 'b5;
			}
		}
		if v84 {
			return ;
		} else {
			v89 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(16u32) as u32), a28);
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v6, v96);
			v98 = bic_r(v6, v97);
			v99 = any(&v98);
			if v99 {
				v102 = cne_r(v89, splat(0u32 as u32));
				v103 = and_r(v98, v102);
				v104 = orr_r(v97, v103);
				v105 = bic_r(v98, v104);
				v106 = any(&v105);
				if v106 {
					v109 = (fp as u64).wrapping_add(19968);
					v110 = (fp as u64).wrapping_add(26880);
					i26cf2f84b2f47a66(cx, fp.wrapping_add(56832), v105, v49, v63, v66, false);
					v112 = (fp as u64).wrapping_add(76800);
					core::ptr::copy((v112 as u64) as *const u8, (v110 as u64) as *mut u8, 216);
					core::ptr::copy((v112 as u64) as *const u8, (v109 as u64) as *mut u8, 216);
					v116 = (((v110.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
					v117 = (fp as u64).wrapping_add(33792);
					v118 = v63.wrapping_add(4u64);
					v119 = (((v118 as u64)) as *const u32).read_unaligned();
					v120 = icf4e1a1928d3c175(cx, fp.wrapping_add(56832), v105, v49, v119);
					v121 = (fp as u64).wrapping_add(35840);
					ib6f89b729b1e0310(cx, fp.wrapping_add(56832), v105, v120, v116);
					v123 = (fp as u64).wrapping_add(59904);
					core::ptr::copy((v123 as u64) as *const u8, (v117 as u64) as *mut u8, 64);
					v126 = (((v118 as u64)) as *const u32).read_unaligned();
					v127 = icf4e1a1928d3c175(cx, fp.wrapping_add(56832), v105, v49, v126);
					v128 = (fp as u64).wrapping_add(38144);
					v130 = (((v63.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v131 = icf4e1a1928d3c175(cx, fp.wrapping_add(56832), v105, v49, v130);
					v132 = (fp as u64).wrapping_add(56832);
					core::ptr::copy((v117 as u64) as *const u8, (v132 as u64) as *mut u8, 64);
					v134 = (((v132 as u64)) as *const u64).read_unaligned();
					v136 = (((v134.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v137 = (fp as u64).wrapping_add(41472);
					ibc47fd26fe4b20c9(cx, fp.wrapping_add(56832), v105, v131, v109, v136);
					v139 = (fp as u64).wrapping_add(82944);
					core::ptr::copy((v139 as u64) as *const u8, (v128 as u64) as *mut u8, 104);
					v142 = (fp as u64).wrapping_add(44800);
					i14131e62b1819023(cx, fp.wrapping_add(56832), v105, v109, v117, v127, v128);
					v144 = (fp as u64).wrapping_add(89088);
					core::ptr::copy((v144 as u64) as *const u8, (v142 as u64) as *mut u8, 360);
					idb8bf63938528495(cx, fp.wrapping_add(56832), v105, v142, v127, v74);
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

/// `merge_enckeys`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i40c1dc8d3eb277fb(cx: Cx) {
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
	i1c5a05655ba9969c(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `desc_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i40caffad00e5e5f7(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u64 {
	let mut v2: R<1>;
	let mut v9: u32;
	let mut v10: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v23: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v24: bool;
	let mut v28: u32;
	let mut v31: u32;
	let mut v32: u32;
	let mut v43: u32;
	let mut v44: bool;
	let mut v47: bool;
	let mut v33: bool;
	let mut v51: u64;
	let mut v54: u64;
	'b4: {
		v2 = k;
		v9 = (((a0 as u64)) as *const u32).read_unaligned();
		v10 = a0.wrapping_add(8u64);
		if ((0u32 < v9)) {
			(v13, v14) = (0u32, v9);
			'l3: loop {
				'b9: {
					v16 = v13.wrapping_add(v14).checked_div(2u32).unwrap_or(0);
					v20 = (((v10.wrapping_add((((v16 as u64)).wrapping_mul(32u64))) as u64)) as *const u32).read_unaligned();
					if ((v20 < a1)) {
						v28 = v16.wrapping_add(1u32);
						(v31, v32) = (v28, v14);
						break 'b9;
					} else {
						(v31, v32) = (v13, v16);
						break 'b9;
					}
				}
				v33 = any(&v2);
				if v33 {
					if ((v31 < v32)) {
						(v13, v14) = (v31, v32);
						continue 'l3;
					} else {
						v23 = v31;
						break 'b4;
					}
				} else {
					v23 = v31;
					break 'b4;
				}
			}
		} else {
			v23 = 0u32;
			break 'b4;
		}
	}
	'b10: {
		v24 = (v23 < v9);
		if v24 {
			v43 = (((v10.wrapping_add((((v23 as u64)).wrapping_mul(32u64))) as u64)) as *const u32).read_unaligned();
			v44 = (v43 == a1);
			v47 = v44;
			break 'b10;
		} else {
			v47 = v24;
			break 'b10;
		}
	}
	'b17: {
		if v47 {
			v51 = v10.wrapping_add((((v23 as u64)).wrapping_mul(32u64)));
			v54 = v51;
			break 'b17;
		} else {
			v54 = 0u64;
			break 'b17;
		}
	}
	return v54;
}

/// `order_passes_again_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i40e373404f87764d(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v5: R<1>;
	let mut v35: R<1>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v64: u32;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v76: u64;
	let mut v77: u32;
	let mut v78: bool;
	let mut v92: R<1>;
	let mut v89: u32;
	let mut v90: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v103: R<1>;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v109: R<1>;
	let mut v104: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v117: u64;
	let mut v120: u64;
	let mut v121: bool;
	let mut v126: u32;
	let mut v145: u32;
	let mut v132: u64;
	let mut v133: u32;
	let mut v139: u32;
	let mut v142: u32;
	v5 = k;
	v35 = R([vdupq_n_u32(0); 1]);
	v44 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7680);
	v51 = (fp as u64).wrapping_add(13312);
	if62cd387a848791b(cx, fp.wrapping_add(20480), v5);
	v53 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v53 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v57 = cne_r(a27, splat(0u32 as u32));
	v58 = and_r(v5, v57);
	v59 = bic_r(v5, v58);
	v60 = any(&v59);
	if v60 {
		'b7: {
			if v60 {
				if ((0u32 < v44)) {
					v64 = 0u32;
					'l8: loop {
						'b13: {
							v70 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v71 = a4.wrapping_add(v70);
							v72 = a5.wrapping_add(v70);
							v76 = v71.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
							v77 = (((v76 as u64)) as *const u32).read_unaligned();
							v78 = (v77 == 0u32);
							if v78 {
								v92 = splat(if v78 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								'b18: {
									v89 = (((v72.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v90 = (v89 != 0u32);
									if v90 {
										v103 = splat(if v90 { u32::MAX } else { 0 });
										break 'b18;
									} else {
										v99 = (((v72.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v101 = bsl_r(v59, splat(if ((v99 != 0u32)) { u32::MAX } else { 0 }), splat(if v90 { u32::MAX } else { 0 }));
										v103 = v101;
										break 'b18;
									}
								}
								v104 = bsl_r(v59, v103, splat(if v78 { u32::MAX } else { 0 }));
								v92 = v104;
								break 'b13;
							}
						}
						'b19: {
							v93 = v92;
							v94 = and_r(v59, v93);
							v95 = any(&v94);
							if v95 {
								i0473b65f59e811e9(cx, fp.wrapping_add(20480), v94, v71, 0u32);
								v109 = v94;
								break 'b19;
							} else {
								v109 = v35;
								break 'b19;
							}
						}
						'b24: {
							v110 = bic_r(v59, v109);
							v111 = bic_r(v110, v58);
							v112 = any(&v111);
							if v112 {
								'b25: {
									v117 = a1.wrapping_add((((v64.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
									v120 = a2.wrapping_add(((v64.wrapping_mul(v49) as u64)));
									v121 = i422f03f8dab736fb(cx, fp.wrapping_add(20480), v111, v50, v117, v120, v71, v72);
									if v121 {
										v126 = 1u32;
										break 'b25;
									} else {
										v126 = 0u32;
										break 'b25;
									}
								}
								'b32: {
									(((v76 as u64)) as *mut u32).write_unaligned(v126);
									if v121 {
										v132 = v71.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
										v133 = (((v132 as u64)) as *const u32).read_unaligned();
										(((v132 as u64)) as *mut u32).write_unaligned(v133.wrapping_add(1u32));
										break 'b32;
									} else {
										break 'b32;
									}
								}
								'b37: {
									if v121 {
										v139 = i03854221cb9c5380(cx, fp.wrapping_add(20480), v111, v50, v117, v120, v71, v72);
										v142 = v139;
										break 'b37;
									} else {
										v142 = 0u32;
										break 'b37;
									}
								}
								i0473b65f59e811e9(cx, fp.wrapping_add(20480), v111, v71, v142);
								break 'b24;
							} else {
								break 'b24;
							}
						}
						if v60 {
							v145 = v64.wrapping_add(1u32);
							if v60 {
								if ((v145 < v44)) {
									v64 = v145;
									continue 'l8;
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
			} else {
				break 'b7;
			}
		}
		if v60 {
			i0fe80873dfae2586(cx, fp.wrapping_add(20480), v59);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `k0_walk`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i410edb117fd26bfa(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v7: u32;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v91: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v109: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v139: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v156: R<2>;
	let mut v295: u64;
	let mut v157: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v192: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v202: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v243: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v252: R<2>;
	let mut v296: u64;
	let mut v253: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v269: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v292: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v290: R<1>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
		v32 = i220144d84d78fef3(cx, fp.wrapping_add(4096), v1, a0, a2);
		v33 = v32;
		v34 = and_r(v1, v33);
		v35 = any(&v34);
		if v35 {
			v37 = ia7acf90dbc2e0a1e(cx, fp.wrapping_add(4096), v34, a0, a1, a2, a3);
			(v40, v41) = (v34, v37);
			break 'b3;
		} else {
			(v40, v41) = (v6, splat(v7 as u32));
			break 'b3;
		}
	}
	'b8: {
		v42 = bic_r(v1, v40);
		v43 = any(&v42);
		if v43 {
			'b9: {
				v45 = ic493714f68298c62(cx, fp.wrapping_add(5120), v42, a0, a2);
				v48 = cne_r(and_r(v45, splat(65535u32 as u32)), splat(21u32 as u32));
				v49 = and_r(v42, v48);
				v50 = any(&v49);
				if v50 {
					sta_u32(a3, v49, a2);
					v56 = bsl_r(v49, splat(4u32 as u32), v41);
					v57 = orr_r(v40, v49);
					(v60, v61) = (v57, v56);
					break 'b9;
				} else {
					(v60, v61) = (v40, v41);
					break 'b9;
				}
			}
			v62 = bic_r(v42, v60);
			v63 = any(&v62);
			if v63 {
				v65 = add64(a0, splat64(8u64 as u64));
				v66 = lda_u64(v65, v62);
				v67 = add64(a0, splat64(40u64 as u64));
				v68 = lda_u64(v65, v62);
				v69 = id37e96ebc7eb350d(cx, fp.wrapping_add(5120), v62, v66, v67, v68, a2);
				(v72, v73, v74, v75) = (v62, v69, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l12: loop {
					'b17: {
						v76 = any(&v72);
						if v76 {
							v86 = cne_r(v73, splat(4294967295u32 as u32));
							v87 = and_r(v72, v86);
							v88 = any(&v87);
							if v88 {
								v91 = ic493714f68298c62(cx, fp.wrapping_add(5120), v87, a0, v73);
								v96 = ceq_r(R([{ let r = 0usize; vshlq_u32(and_r(v91, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(26u32 as u32));
								v97 = and_r(v87, v96);
								v99 = ceq_r(v74, splat(0u32 as u32));
								v100 = bic_r(v97, v99);
								v102 = bsl_r(v97, bsl_r(v100, v75, v73), v75);
								v104 = bsl_r(v97, add_r(v74, splat(1u32 as u32)), v74);
								v105 = bic_r(v87, v60);
								v106 = any(&v105);
								if v106 {
									v109 = i4217bfbdacd4a50c(cx, fp.wrapping_add(4096), v105, a0, a2, v73);
									(v72, v73, v74, v75) = (v105, v109, v104, v102);
									continue 'l12;
								} else {
									(v78, v79) = (v104, v102);
									break 'b17;
								}
							} else {
								(v78, v79) = (v74, v75);
								break 'b17;
							}
						} else {
							(v78, v79) = (v74, v75);
							break 'b17;
						}
					}
					'b22: {
						v81 = cne_r(v78, splat(1u32 as u32));
						v82 = and_r(v62, v81);
						v83 = any(&v82);
						if v83 {
							sta_u32(a3, v82, a2);
							v113 = bsl_r(v82, splat(5u32 as u32), v61);
							v114 = orr_r(v60, v82);
							(v117, v118) = (v114, v113);
							break 'b22;
						} else {
							(v117, v118) = (v60, v61);
							break 'b22;
						}
					}
					v119 = bic_r(v62, v117);
					v120 = any(&v119);
					if v120 {
						'b27: {
							v122 = id3611b78641c3289(cx, fp.wrapping_add(4096), v119, a0, v79, 29u32);
							v124 = cne_r(v122, splat(4294967295u32 as u32));
							v125 = and_r(v119, v124);
							v126 = any(&v125);
							if v126 {
								sta_u32(a3, v125, v79);
								v130 = bsl_r(v125, splat(6u32 as u32), v118);
								v131 = orr_r(v117, v125);
								(v134, v135) = (v131, v130);
								break 'b27;
							} else {
								(v134, v135) = (v117, v118);
								break 'b27;
							}
						}
						v136 = bic_r(v119, v134);
						v137 = any(&v136);
						if v137 {
							'b32: {
								v139 = id3611b78641c3289(cx, fp.wrapping_add(4096), v136, a0, a2, 28u32);
								v141 = cne_r(v139, splat(4294967295u32 as u32));
								v142 = and_r(v136, v141);
								v143 = any(&v142);
								if v143 {
									sta_u32(a3, v142, a2);
									v147 = bsl_r(v142, splat(7u32 as u32), v135);
									v148 = orr_r(v134, v142);
									(v151, v152) = (v148, v147);
									break 'b32;
								} else {
									(v151, v152) = (v134, v135);
									break 'b32;
								}
							}
							v153 = bic_r(v136, v151);
							v154 = any(&v153);
							if v154 {
								v156 = fla((fp as u64).wrapping_add(1792), 4);
								v295 = (fp as u64).wrapping_add(1792);
								v157 = ibba06ed09bf5444f(cx, fp.wrapping_add(4096), v153, a0, v79, v295, a3);
								v159 = cne_r(v157, splat(4294967295u32 as u32));
								v160 = and_r(v153, v159);
								v161 = bsl_r(v160, v157, v152);
								v162 = orr_r(v151, v160);
								v163 = bic_r(v153, v162);
								v164 = any(&v163);
								if v164 {
									'b39: {
										v168 = lda_u64(add64(a0, splat64(176u64 as u64)), v163);
										v169 = cat_w(a2, R([vdupq_n_u32(0); 1]));
										v170 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1792)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1792)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
										i1fcf063c9e35e5e4(cx, fp.wrapping_add(4096), v163, a1, 0u32, v168, v169, v170, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
										v172 = id3611b78641c3289(cx, fp.wrapping_add(4096), v163, a0, v79, 30u32);
										v174 = cne_r(v172, splat(4294967295u32 as u32));
										v175 = and_r(v163, v174);
										v176 = any(&v175);
										if v176 {
											v179 = ibbc78270f611206b(cx, fp.wrapping_add(4096), v175, a0, a1, a2, splat((-1i64 as i32) as u32), splat((-1i64 as i32) as u32), v172, a3);
											v181 = cne_r(v179, splat(4294967295u32 as u32));
											v182 = and_r(v175, v181);
											v183 = bsl_r(v182, v179, v161);
											v184 = orr_r(v162, v182);
											(v187, v188) = (v184, v183);
											break 'b39;
										} else {
											(v187, v188) = (v162, v161);
											break 'b39;
										}
									}
									v189 = bic_r(v163, v187);
									v190 = any(&v189);
									if v190 {
										v192 = id3611b78641c3289(cx, fp.wrapping_add(4096), v189, a0, a2, 27u32);
										v194 = ceq_r(v192, splat(4294967295u32 as u32));
										v195 = and_r(v189, v194);
										v196 = bsl_r(v195, splat(4294967295u32 as u32), v188);
										v197 = orr_r(v187, v195);
										v198 = bic_r(v189, v197);
										v199 = any(&v198);
										if v199 {
											'b46: {
												v202 = ic493714f68298c62(cx, fp.wrapping_add(5120), v198, a0, v192);
												v205 = cne_r(and_r(v202, splat(65535u32 as u32)), splat(23u32 as u32));
												v206 = and_r(v198, v205);
												v207 = any(&v206);
												if v207 {
													sta_u32(a3, v206, v192);
													v211 = bsl_r(v206, splat(8u32 as u32), v196);
													v212 = orr_r(v197, v206);
													(v215, v216) = (v212, v211);
													break 'b46;
												} else {
													(v215, v216) = (v197, v196);
													break 'b46;
												}
											}
											v217 = bic_r(v198, v215);
											v218 = any(&v217);
											if v218 {
												v220 = lda_u64(v65, v217);
												v221 = lda_u64(v65, v217);
												v222 = id37e96ebc7eb350d(cx, fp.wrapping_add(5120), v217, v220, v67, v221, v192);
												(v225, v226, v227, v228, v229) = (v217, v222, v215, splat((0i64 as i32) as u32), v216);
												'l49: loop {
													'b54: {
														v230 = any(&v225);
														if v230 {
															v238 = cne_r(v226, splat(4294967295u32 as u32));
															v239 = and_r(v225, v238);
															v240 = any(&v239);
															if v240 {
																'b59: {
																	v243 = i451c7399dc8a6803(cx, fp.wrapping_add(4096), v239, a0, v226);
																	v245 = ceq_r(v243, R([vdupq_n_u32(0); 1]));
																	v246 = and_r(v239, v245);
																	v247 = bic_r(v239, v246);
																	v248 = bic_r(v247, v227);
																	v249 = any(&v248);
																	if v249 {
																		v252 = fla((fp as u64).wrapping_add(3072), 4);
																		v296 = (fp as u64).wrapping_add(3072);
																		v253 = iaf5d12e11c0e4a2b(cx, fp.wrapping_add(4096), v248, a0, a1, a2, v228, splat((-1i64 as i32) as u32), v226, v296, a3);
																		v255 = cne_r(v253, splat(4294967295u32 as u32));
																		v256 = and_r(v248, v255);
																		v257 = bsl_r(v256, v253, v229);
																		v258 = orr_r(v227, v256);
																		v259 = bic_r(v248, v258);
																		v260 = any(&v259);
																		if v260 {
																			'b64: {
																				v269 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(3072)).wrapping_add(0) as *const u32).add(16 * r)) }]);
																				v271 = cne_r(v269, splat(4294967295u32 as u32));
																				v272 = and_r(v259, v271);
																				v273 = any(&v272);
																				if v273 {
																					v276 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(3072)).wrapping_add(0) as *const u32).add(16 * r)) }]);
																					v277 = ie90ba2333d8c39a6(cx, fp.wrapping_add(4096), v272, a0, a1, a2, v228, v276, a3);
																					v279 = cne_r(v277, splat(4294967295u32 as u32));
																					v280 = and_r(v272, v279);
																					v281 = bsl_r(v280, v277, v257);
																					v282 = orr_r(v258, v280);
																					(v285, v286) = (v282, v281);
																					break 'b64;
																				} else {
																					(v285, v286) = (v258, v257);
																					break 'b64;
																				}
																			}
																			v287 = bic_r(v259, v246);
																			v288 = bic_r(v287, v285);
																			v290 = bsl_r(v288, add_r(v228, splat((1i64 as i32) as u32)), v228);
																			(v263, v264, v265) = (v285, v290, v286);
																			break 'b59;
																		} else {
																			(v263, v264, v265) = (v258, v228, v257);
																			break 'b59;
																		}
																	} else {
																		(v263, v264, v265) = (v227, v228, v229);
																		break 'b59;
																	}
																}
																v266 = bic_r(v239, v263);
																v267 = any(&v266);
																if v267 {
																	v292 = i4217bfbdacd4a50c(cx, fp.wrapping_add(4096), v266, a0, v192, v226);
																	(v225, v226, v227, v228, v229) = (v266, v292, v263, v264, v265);
																	continue 'l49;
																} else {
																	(v232, v233) = (v263, v265);
																	break 'b54;
																}
															} else {
																(v232, v233) = (v227, v229);
																break 'b54;
															}
														} else {
															(v232, v233) = (v227, v229);
															break 'b54;
														}
													}
													v234 = bic_r(v217, v232);
													v235 = bsl_r(v234, splat(4294967295u32 as u32), v233);
													v53 = v235;
													break 'b8;
												}
											} else {
												v53 = v216;
												break 'b8;
											}
										} else {
											v53 = v196;
											break 'b8;
										}
									} else {
										v53 = v188;
										break 'b8;
									}
								} else {
									v53 = v161;
									break 'b8;
								}
							} else {
								v53 = v152;
								break 'b8;
							}
						} else {
							v53 = v135;
							break 'b8;
						}
					} else {
						v53 = v118;
						break 'b8;
					}
				}
			} else {
				v53 = v61;
				break 'b8;
			}
		} else {
			v53 = v41;
			break 'b8;
		}
	}
	return v53;
}

/// `enc_pick`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i41306e0fd97d56e2(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v11: u64;
	let mut v12: bool;
	let mut v14: u64;
	let mut v15: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: i64;
	let mut v22: u64;
	let mut v24: u64;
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
	let mut v43: u64;
	let mut v44: u64;
	let mut v45: u64;
	let mut v48: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v53: u64;
	let mut v56: u64;
	let mut v61: u64;
	let mut v62: u64;
	let mut v63: u32;
	let mut v65: u64;
	let mut v66: u64;
	let mut v67: u32;
	let mut v69: u64;
	let mut v70: u32;
	let mut v75: u64;
	let mut v76: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u64;
	let mut v85: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u32;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u32;
	let mut v97: u64;
	let mut v98: u64;
	let mut v99: u32;
	let mut v101: u64;
	let mut v102: u64;
	let mut v104: u64;
	let mut v105: u64;
	let mut v107: u64;
	let mut v110: u64;
	let mut v111: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u32;
	let mut v124: u64;
	let mut v125: u64;
	let mut v126: i64;
	let mut v128: u64;
	let mut v129: u64;
	let mut v130: i64;
	let mut v132: u64;
	let mut v133: u64;
	let mut v134: i64;
	let mut v136: u64;
	let mut v137: u64;
	let mut v139: u64;
	let mut v144: u64;
	let mut v145: u64;
	let mut v146: u32;
	let mut v148: u64;
	let mut v149: u64;
	let mut v151: u64;
	v1 = k;
	v9 = (fp as u64).wrapping_add(0);
	core::ptr::copy((a0 as u64) as *const u8, (v9 as u64) as *mut u8, 248);
	v11 = (fp as u64).wrapping_add(88);
	v12 = ((((v11 as u64)) as *const u8).read_unaligned() != 0);
	if v12 {
		v14 = v9.wrapping_add(96u64);
		v15 = (fp as u64).wrapping_add(12800);
		core::ptr::copy((v14 as u64) as *const u8, (v15 as u64) as *mut u8, 64);
		return ;
	} else {
		'b5: {
			v18 = (fp as u64).wrapping_add(7936);
			v19 = (fp as u64).wrapping_add(84);
			v20 = (((v19 as u64)) as *const u32).read_unaligned();
			v21 = (((v9 as u64)) as *const i64).read_unaligned();
			v22 = (fp as u64).wrapping_add(9984);
			i72fb375f5b94c571(cx, fp.wrapping_add(14848), v1, v20, v21);
			v24 = (fp as u64).wrapping_add(17408);
			core::ptr::copy((v24 as u64) as *const u8, (v18 as u64) as *mut u8, 64);
			v27 = (fp as u64).wrapping_add(200);
			v28 = (((v27 as u64)) as *const u64).read_unaligned();
			v29 = (fp as u64).wrapping_add(208);
			v30 = (((v29 as u64)) as *const u64).read_unaligned();
			v31 = v28.wrapping_add(v30);
			v32 = (fp as u64).wrapping_add(216);
			v33 = (((v32 as u64)) as *const u64).read_unaligned();
			v34 = (fp as u64).wrapping_add(224);
			v35 = (((v34 as u64)) as *const u64).read_unaligned();
			v36 = v33.wrapping_add(v35);
			v37 = (fp as u64).wrapping_add(192);
			v38 = (((v37 as u64)) as *const u64).read_unaligned();
			if ((v31 < v38)) {
				v43 = v31;
				break 'b5;
			} else {
				v43 = v38;
				break 'b5;
			}
		}
		'b8: {
			v44 = (fp as u64).wrapping_add(232);
			v45 = (((v44 as u64)) as *const u64).read_unaligned();
			if ((v45 < v43)) {
				v48 = (((v44 as u64)) as *const u64).read_unaligned();
				v51 = v48;
				break 'b8;
			} else {
				v51 = v43;
				break 'b8;
			}
		}
		'b13: {
			v52 = (fp as u64).wrapping_add(240);
			v53 = (((v52 as u64)) as *const u64).read_unaligned();
			if ((v53 == v36)) {
				v56 = (((v52 as u64)) as *const u64).read_unaligned();
				if ((v56 < v51)) {
					(((v18 as u64)) as *mut u32).write_unaligned(4u32);
					v61 = (fp as u64).wrapping_add(7940);
					v62 = (fp as u64).wrapping_add(168);
					v63 = (((v62 as u64)) as *const u32).read_unaligned();
					(((v61 as u64)) as *mut u32).write_unaligned(v63);
					v65 = (fp as u64).wrapping_add(7944);
					v66 = (fp as u64).wrapping_add(172);
					v67 = (((v66 as u64)) as *const u32).read_unaligned();
					(((v65 as u64)) as *mut u32).write_unaligned(v67);
					v69 = (fp as u64).wrapping_add(7948);
					v70 = (((v19 as u64)) as *const u32).read_unaligned();
					(((v69 as u64)) as *mut u32).write_unaligned(v70.wrapping_add(128u32).wrapping_sub(1u32).wrapping_shr(7u32 as u32));
					v75 = (fp as u64).wrapping_add(7984);
					v76 = (((v32 as u64)) as *const u64).read_unaligned();
					(((v75 as u64)) as *mut u64).write_unaligned(v76);
					v78 = (fp as u64).wrapping_add(7992);
					v79 = (((v34 as u64)) as *const u64).read_unaligned();
					(((v78 as u64)) as *mut u64).write_unaligned(v79);
					v81 = (fp as u64).wrapping_add(12800);
					core::ptr::copy((v18 as u64) as *const u8, (v81 as u64) as *mut u8, 64);
					return ;
				} else {
					break 'b13;
				}
			} else {
				break 'b13;
			}
		}
		v85 = (((v52 as u64)) as *const u64).read_unaligned();
		if ((v85 == v31)) {
			(((v18 as u64)) as *mut u32).write_unaligned(2u32);
			v89 = (fp as u64).wrapping_add(7940);
			v90 = (fp as u64).wrapping_add(160);
			v91 = (((v90 as u64)) as *const u32).read_unaligned();
			(((v89 as u64)) as *mut u32).write_unaligned(v91);
			v93 = (fp as u64).wrapping_add(7944);
			v94 = (fp as u64).wrapping_add(164);
			v95 = (((v94 as u64)) as *const u32).read_unaligned();
			(((v93 as u64)) as *mut u32).write_unaligned(v95);
			v97 = (fp as u64).wrapping_add(7948);
			v98 = (fp as u64).wrapping_add(80);
			v99 = (((v98 as u64)) as *const u32).read_unaligned();
			(((v97 as u64)) as *mut u32).write_unaligned(v99);
			v101 = (fp as u64).wrapping_add(7984);
			v102 = (((v27 as u64)) as *const u64).read_unaligned();
			(((v101 as u64)) as *mut u64).write_unaligned(v102);
			v104 = (fp as u64).wrapping_add(7992);
			v105 = (((v29 as u64)) as *const u64).read_unaligned();
			(((v104 as u64)) as *mut u64).write_unaligned(v105);
			v107 = (fp as u64).wrapping_add(12800);
			core::ptr::copy((v18 as u64) as *const u8, (v107 as u64) as *mut u8, 64);
			return ;
		} else {
			'b20: {
				v110 = (((v52 as u64)) as *const u64).read_unaligned();
				v111 = (((v44 as u64)) as *const u64).read_unaligned();
				if ((v110 == v111)) {
					v114 = (((v44 as u64)) as *const u64).read_unaligned();
					v115 = (((v37 as u64)) as *const u64).read_unaligned();
					if ((v114 < v115)) {
						(((v18 as u64)) as *mut u32).write_unaligned(3u32);
						v120 = (fp as u64).wrapping_add(7940);
						v121 = (fp as u64).wrapping_add(176);
						v122 = (((v121 as u64)) as *const u32).read_unaligned();
						(((v120 as u64)) as *mut u32).write_unaligned(v122);
						v124 = (fp as u64).wrapping_add(7960);
						v125 = (fp as u64).wrapping_add(24);
						v126 = (((v125 as u64)) as *const i64).read_unaligned();
						(((v124 as u64)) as *mut i64).write_unaligned(v126);
						v128 = (fp as u64).wrapping_add(7968);
						v129 = (fp as u64).wrapping_add(32);
						v130 = (((v129 as u64)) as *const i64).read_unaligned();
						(((v128 as u64)) as *mut i64).write_unaligned(v130);
						v132 = (fp as u64).wrapping_add(7976);
						v133 = (fp as u64).wrapping_add(184);
						v134 = (((v133 as u64)) as *const i64).read_unaligned();
						(((v132 as u64)) as *mut i64).write_unaligned(v134);
						v136 = (fp as u64).wrapping_add(7984);
						v137 = (((v44 as u64)) as *const u64).read_unaligned();
						(((v136 as u64)) as *mut u64).write_unaligned(v137);
						v139 = (fp as u64).wrapping_add(12800);
						core::ptr::copy((v18 as u64) as *const u8, (v139 as u64) as *mut u8, 64);
						return ;
					} else {
						break 'b20;
					}
				} else {
					break 'b20;
				}
			}
			(((v18 as u64)) as *mut u32).write_unaligned(1u32);
			v144 = (fp as u64).wrapping_add(7940);
			v145 = (fp as u64).wrapping_add(160);
			v146 = (((v145 as u64)) as *const u32).read_unaligned();
			(((v144 as u64)) as *mut u32).write_unaligned(v146);
			v148 = (fp as u64).wrapping_add(7984);
			v149 = (((v37 as u64)) as *const u64).read_unaligned();
			(((v148 as u64)) as *mut u64).write_unaligned(v149);
			v151 = (fp as u64).wrapping_add(12800);
			core::ptr::copy((v18 as u64) as *const u8, (v151 as u64) as *mut u8, 64);
			return ;
		}
	}
}

/// `merge_seal_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4139d832ab695f3d(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v8: R<1>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: bool;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: R<1>;
	let mut v98: u32;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v113: u64;
	let mut v114: u64;
	let mut v116: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v125: u64;
	let mut v127: u64;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: u64;
	let mut v136: u64;
	let mut v138: u32;
	let mut v148: u64;
	let mut v150: u32;
	let mut v154: u64;
	let mut v156: u64;
	let mut v162: u64;
	let mut v164: u32;
	let mut v168: u32;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(13568);
	if62cd387a848791b(cx, fp.wrapping_add(38912), v8);
	v56 = (fp as u64).wrapping_add(55808);
	core::ptr::copy((v56 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = if762121b01fc084b(cx, fp.wrapping_add(38912), v8, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = id2ad57e00e046617(cx, fp.wrapping_add(38912), v8, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v79 = v78.wrapping_add(360u64);
			v80 = (((v79 as u64)) as *const u32).read_unaligned();
			v81 = (v80 != 0u32);
			if v81 {
				v88 = v81;
				break 'b5;
			} else {
				v85 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v86 = (v85 != 0u32);
				v88 = v86;
				break 'b5;
			}
		}
		if v88 {
			return ;
		} else {
			v93 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(16u32) as u32), a28);
			v98 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v93, splat(v98 as u32));
			v101 = and_r(v8, v100);
			v102 = bic_r(v8, v101);
			v103 = any(&v102);
			if v103 {
				v106 = cne_r(v93, splat(0u32 as u32));
				v107 = and_r(v102, v106);
				v108 = orr_r(v101, v107);
				v109 = bic_r(v102, v108);
				v110 = any(&v109);
				if v110 {
					'b14: {
						v113 = (fp as u64).wrapping_add(19968);
						v114 = (fp as u64).wrapping_add(26880);
						i26cf2f84b2f47a66(cx, fp.wrapping_add(38912), v109, v53, v67, v70, false);
						v116 = (fp as u64).wrapping_add(58880);
						core::ptr::copy((v116 as u64) as *const u8, (v114 as u64) as *mut u8, 216);
						core::ptr::copy((v116 as u64) as *const u8, (v113 as u64) as *mut u8, 216);
						v120 = (((v114.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
						v121 = (fp as u64).wrapping_add(33792);
						v122 = v67.wrapping_add(4u64);
						v123 = (((v122 as u64)) as *const u32).read_unaligned();
						v124 = icf4e1a1928d3c175(cx, fp.wrapping_add(38912), v109, v53, v123);
						v125 = (fp as u64).wrapping_add(35840);
						ib6f89b729b1e0310(cx, fp.wrapping_add(38912), v109, v124, v120);
						v127 = (fp as u64).wrapping_add(41984);
						core::ptr::copy((v127 as u64) as *const u8, (v125 as u64) as *mut u8, 64);
						core::ptr::copy((v127 as u64) as *const u8, (v121 as u64) as *mut u8, 64);
						v131 = (((v125.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
						v132 = (((v122 as u64)) as *const u32).read_unaligned();
						v133 = icf4e1a1928d3c175(cx, fp.wrapping_add(38912), v109, v53, v132);
						v134 = (fp as u64).wrapping_add(38912);
						core::ptr::copy((v121 as u64) as *const u8, (v134 as u64) as *mut u8, 64);
						v136 = (((v134 as u64)) as *const u64).read_unaligned();
						v138 = (((v136.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						if ((!((v138 != 0u32)))) {
							i623db132660250aa(cx, fp.wrapping_add(38912), v109, v113, v133);
							break 'b14;
						} else {
							break 'b14;
						}
					}
					'b17: {
						i10ef56e27c56fbc6(cx, fp.wrapping_add(38912), v109, v113, v121, v133, 0u64);
						core::ptr::copy((v121 as u64) as *const u8, (v134 as u64) as *mut u8, 64);
						v148 = (((v134 as u64)) as *const u64).read_unaligned();
						v150 = (((v148.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						if ((!((v150 != 0u32)))) {
							v154 = v78.wrapping_add(372u64);
							v156 = (((v133.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
							(((v154 as u64)) as *mut u32).write_unaligned(((v156 as u32)));
							break 'b17;
						} else {
							break 'b17;
						}
					}
					core::ptr::copy((v121 as u64) as *const u8, (v134 as u64) as *mut u8, 64);
					v162 = (((v134 as u64)) as *const u64).read_unaligned();
					v164 = (((v162.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					if ((v164 != 0u32)) {
						v168 = (((v131.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						(((v79 as u64)) as *mut u32).write_unaligned(((2147483648u32 | v168)));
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
		}
	}
}

/// `reach`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i413b360c1f28e939(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64) -> bool {
	let mut v3: R<1>;
	let mut v15: u32;
	let mut v26: bool;
	let mut v23: u64;
	let mut v31: u32;
	let mut v29: u32;
	let mut v32: R<1>;
	'b3: {
		v3 = k;
		v15 = (((a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((a2 <= ((v15 as u64)))) {
			v26 = true;
			break 'b3;
		} else {
			'b6: {
				v23 = a0.wrapping_add((((30u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
				if ((a2 > 4294967295u64)) {
					v31 = 4294967295u32;
					break 'b6;
				} else {
					v29 = (a2 as u32);
					v31 = v29;
					break 'b6;
				}
			}
			{ let b = bits(&v3); let xs = words1(splat(v31 as u32)); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v23 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
			(((a0.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
			v26 = false;
			break 'b3;
		}
	}
	return v26;
}

/// `ord_rank`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i41505b976cfdc2b1(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: u32;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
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
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	v1 = k;
	v10 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
	v12 = and_r(a2, splat(((!63u32)) as u32));
	v13 = add_r(v12, splat(64u32 as u32));
	v15 = clt_r(v13, splat(a1 as u32));
	v16 = bic_r(v1, v15);
	v17 = bsl_r(v16, splat(a1 as u32), v13);
	(v19, v20, v21) = (v1, v12, v12);
	'l1: loop {
		'b6: {
			v22 = any(&v19);
			if v22 {
				v27 = clt_r(v20, v17);
				v28 = and_r(v19, v27);
				v29 = any(&v28);
				if v29 {
					'b9: {
						v32 = cne_r(v20, a2);
						v33 = v32;
						v34 = and_r(v28, v33);
						v35 = any(&v34);
						if v35 {
							v38 = add_r(splat(v10 as u32), v20);
							v40 = i2f0ba0704d9fe89d(cx, fp.wrapping_add(10240), v34, a0, v38, add_r(splat(v10 as u32), a2));
							v41 = bsl_r(v34, v40, v32);
							v44 = v41;
							break 'b9;
						} else {
							v44 = v32;
							break 'b9;
						}
					}
					v45 = v44;
					v46 = bic_r(v28, v45);
					v49 = bsl_r(v28, add_r(v21, bsl_r(v46, splat(0u32 as u32), splat(1u32 as u32))), v21);
					if v29 {
						v51 = add_r(v20, splat(1u32 as u32));
						(v19, v20, v21) = (v28, v51, v49);
						continue 'l1;
					} else {
						v24 = v49;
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

/// `clif_f17_first_child`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4155a4b661cf8fbe(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v7: u32;
	let mut v10: u32;
	let mut v13: u32;
	'b3: {
		v0 = k;
		v7 = ibe1f4e50460fdfa6(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
		if ((v7 > 1u32)) {
			v10 = a3.wrapping_add(1u32);
			v13 = v10;
			break 'b3;
		} else {
			v13 = 4294967295u32;
			break 'b3;
		}
	}
	return v13;
}

/// `wv_same`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i41627ecdcf383030(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<1>, a8: R<1>, a9: R<1>, a10: R<1>, a11: u32, a12: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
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
	let mut v39: u64;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v57: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v99: u32;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v122: R<1>;
	let mut v125: u32;
	'b5: {
		v1 = k;
		v20 = (l64(a0)[first(&v1) & 15] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = (l64(a1)[first(&v1) & 15] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = (l64(a2)[first(&v1) & 15] as u64);
		v31 = eq64(a2, splat64(v29 as u64));
		v32 = bic_r(v1, v31);
		v33 = orr_r(v28, v32);
		v34 = (l64(a3)[first(&v1) & 15] as u64);
		v36 = eq64(a3, splat64(v34 as u64));
		v37 = bic_r(v1, v36);
		v38 = orr_r(v33, v37);
		v39 = (l64(a4)[first(&v1) & 15] as u64);
		v41 = eq64(a4, splat64(v39 as u64));
		v42 = bic_r(v1, v41);
		v43 = orr_r(v38, v42);
		v44 = (l64(a5)[first(&v1) & 15] as u64);
		v46 = eq64(a5, splat64(v44 as u64));
		v47 = bic_r(v1, v46);
		v48 = orr_r(v43, v47);
		v49 = (l64(a6)[first(&v1) & 15] as u64);
		v51 = eq64(a6, splat64(v49 as u64));
		v52 = bic_r(v1, v51);
		v53 = orr_r(v48, v52);
		v54 = any(&v53);
		if v54 {
			'b6: {
				v57 = lda_u32_o(add64(a6, splat64(324u64 as u64)), v1);
				v64 = lda_u32_o(add64(a6, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v57, a10), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
				v65 = i0116569496edc7f7(cx, fp.wrapping_add(11776), v1, a1, v64, splat(a11 as u32));
				v66 = i180565aafcdee2d9(cx, fp.wrapping_add(11776), v1, a1, a4, a6, a10, a11, a12);
				v67 = ceq_r(v66, a9);
				v68 = v67;
				v69 = and_r(v1, v68);
				v70 = any(&v69);
				if v70 {
					v79 = lda_u32_o(add64(a1, cat_w(add_r(v65, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v69);
					v80 = iec854fe1d9fa94de(cx, fp.wrapping_add(12800), v69, a1, v65);
					v81 = v80;
					v82 = bic_r(v69, v81);
					v84 = sub_r(v79, bsl_r(v82, splat(0u32 as u32), splat(1u32 as u32)));
					v88 = lda_u32_o(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v69);
					v89 = iec854fe1d9fa94de(cx, fp.wrapping_add(12800), v69, a1, a8);
					v90 = v89;
					v91 = bic_r(v69, v90);
					v95 = bsl_r(v69, ceq_r(v84, sub_r(v88, bsl_r(v91, splat(0u32 as u32), splat(1u32 as u32)))), v67);
					(v98, v99, v100) = (v1, 0u32, v95);
					break 'b6;
				} else {
					(v98, v99, v100) = (v1, 0u32, v67);
					break 'b6;
				}
			}
			'l6: loop {
				v101 = any(&v98);
				if v101 {
					v106 = lda_u32(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v98);
					v107 = iec854fe1d9fa94de(cx, fp.wrapping_add(12800), v98, a1, a8);
					v108 = v107;
					v109 = bic_r(v98, v108);
					v114 = and_r(clt_r(splat(v99 as u32), sub_r(v106, bsl_r(v109, splat(0u32 as u32), splat(1u32 as u32)))), v100);
					v115 = and_r(v98, v114);
					v116 = any(&v115);
					if v116 {
						v119 = i969787eb3ce193b8(cx, fp.wrapping_add(11776), v115, a0, a1, a2, a3, a4, a5, a6, a7, a8, splat(v99 as u32));
						v120 = i969787eb3ce193b8(cx, fp.wrapping_add(11776), v115, a0, a1, a2, a3, a4, a5, a6, a10, v65, splat(v99 as u32));
						v122 = bsl_r(v115, eq64(v119, v120), v100);
						if v116 {
							v125 = v99.wrapping_add(1u32);
							(v98, v99, v100) = (v115, v125, v122);
							continue 'l6;
						} else {
							v74 = v122;
							break 'b5;
						}
					} else {
						v74 = v100;
						break 'b5;
					}
				} else {
					v74 = v100;
					break 'b5;
				}
			}
		} else {
			v72 = icc4d0696127e4511(cx, fp.wrapping_add(0), v1, v20, v24, v29, v34, v39, v44, v49, a7, a8, a9, a10, a11, a12);
			v74 = v72;
			break 'b5;
		}
	}
	return v74;
}

/// `anti_rows_anti`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i41b4a5e5a98f37e3(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(272);
		if ((v29 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v56 >= v61)) {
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
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v67 = iota(cx.lid0);
	v68 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	i31718bbb855166e2(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}


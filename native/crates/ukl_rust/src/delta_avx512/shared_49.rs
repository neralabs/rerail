//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `ch_sk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5e6bd63189f13b9(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v6: u32;
	let mut v7: R<1>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	v0 = k;
	v6 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v7 = i195bb8a0cee1480a(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v6, a1);
	v8 = fla((cx.fp as u64).wrapping_add(14080), 80);
	idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v7);
	v10 = fla((cx.fp as u64).wrapping_add(26112), 80);
	cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(26112), &v0, 80);
	v12 = i535ffa59dac29037(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, v8, a1, splat(2u32 as u32));
	return v12;
}

/// `consolidate_encwords_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6117965bb1b0bc3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v67: u64;
	let mut v69: u64;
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
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words1(v120)[first(&v61) & 15] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = ia5d21fa3ff6d511a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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

/// `clif_f16_parent_step`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6b7a92838e18abc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v32: R<2>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v63: R<2>;
	'b5: {
		v4 = k;
		v13 = ceq_r(a3, splat(0u32 as u32));
		v14 = and_r(v4, v13);
		v15 = (4294967295u32 as u64);
		v16 = bic_r(v4, v14);
		v17 = any(&v16);
		if v17 {
			v19 = sub_r(a3, splat(1u32 as u32));
			v20 = ie754d57690744eb2(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v16, a0, a1, a2, 0u32, v19);
			v23 = eq64(and_r(v20, splat64(1u64 as u64)), splat64(0u64 as u64));
			v24 = and_r(v16, v23);
			v26 = bsl_w(v24, cat_w(v19, R([vdupq_n_u32(0); 1])), splat64(v15 as u64));
			v27 = orr_r(v14, v24);
			v28 = bic_r(v16, v27);
			v29 = any(&v28);
			if v29 {
				v35 = lo::<1, 2>(shr64(v20, (2u64 as u32) % 64));
				v38 = cge_r(sub_r(v35, splat(1u32 as u32)), a3);
				v39 = and_r(v28, v38);
				v40 = bsl_w(v39, splat64(v15 as u64), v26);
				v41 = orr_r(v27, v39);
				v42 = bic_r(v28, v41);
				v43 = any(&v42);
				if v43 {
					v46 = sub_r(a3, v35);
					v49 = ne64(and_r(v20, splat64(2u64 as u64)), splat64(0u64 as u64));
					v50 = and_r(v42, v49);
					v51 = cat_w(v46, R([vdupq_n_u32(0); 1]));
					v52 = bsl_w(v50, v51, v40);
					v53 = orr_r(v41, v50);
					v54 = bic_r(v42, v53);
					v56 = ceq_r(v46, splat(0u32 as u32));
					v57 = and_r(v54, v56);
					v58 = bsl_w(v57, splat64(v15 as u64), v52);
					v59 = orr_r(v53, v57);
					v60 = bic_r(v54, v59);
					v63 = bsl_w(v60, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v51), v58);
					v32 = v63;
					break 'b5;
				} else {
					v32 = v40;
					break 'b5;
				}
			} else {
				v32 = v26;
				break 'b5;
			}
		} else {
			v32 = splat64(v15 as u64);
			break 'b5;
		}
	}
	return v32;
}

/// `k0_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic79363dd5a5fe2ba(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: i64, a3: R<2>, a4: i64, a5: i64, a6: i64, a7: i64) {
	let mut v1: R<1>;
	let mut v25: bool;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u64;
	let mut v57: u64;
	let mut v58: u32;
	let mut v60: u64;
	let mut v61: u32;
	let mut v68: u64;
	let mut v69: u32;
	let mut v73: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u32;
	let mut v83: u64;
	let mut v84: u32;
	let mut v86: u64;
	let mut v87: u32;
	let mut v91: u64;
	let mut v92: u32;
	let mut v94: i32;
	let mut v96: u64;
	let mut v104: u32;
	'b5: {
		v1 = k;
		v25 = ((((a0.wrapping_add(128u64) as u64)) as *const u8).read_unaligned() != 0);
		if v25 {
			v27 = a0.wrapping_add(32u64);
			v28 = (a1 as u64);
			v29 = v28.wrapping_mul(4u64);
			v30 = v27.wrapping_add(v29);
			v31 = (((v30 as u64)) as *const u32).read_unaligned();
			if ((v31 != 4294967295u32)) {
				'b8: {
					v35 = (cx.fp as u64).wrapping_add(3328);
					core::ptr::write_bytes((v35 as u64) as *mut u8, 0, 32);
					(((v35 as u64)) as *mut u32).write_unaligned(3u32);
					v38 = (cx.fp as u64).wrapping_add(3332);
					(((v38 as u64)) as *mut u32).write_unaligned(6u32);
					v40 = (cx.fp as u64).wrapping_add(3336);
					(((v40 as u64)) as *mut u32).write_unaligned(6u32);
					v42 = (cx.fp as u64).wrapping_add(3340);
					(((v42 as u64)) as *mut u32).write_unaligned(3u32);
					v44 = (cx.fp as u64).wrapping_add(3344);
					(((v44 as u64)) as *mut u32).write_unaligned(3u32);
					v46 = (cx.fp as u64).wrapping_add(3348);
					(((v46 as u64)) as *mut u32).write_unaligned(3u32);
					v48 = (cx.fp as u64).wrapping_add(3352);
					(((v48 as u64)) as *mut u32).write_unaligned(2u32);
					v50 = (cx.fp as u64).wrapping_add(3356);
					(((v50 as u64)) as *mut u32).write_unaligned(2u32);
					v53 = (((v35.wrapping_add(v29) as u64)) as *const u32).read_unaligned();
					v54 = a0.wrapping_add(64u64);
					v56 = v54.wrapping_add(v28.wrapping_mul(8u64));
					v57 = (((v56 as u64)) as *const u64).read_unaligned();
					v58 = (((v30 as u64)) as *const u32).read_unaligned();
					ic55b8b1c56a9480a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v57, v58, 0u32, a2);
					v60 = (((v56 as u64)) as *const u64).read_unaligned();
					v61 = (((v30 as u64)) as *const u32).read_unaligned();
					i72744d8e944deeac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v60, v61, 1u32, a3);
					if ((v53 > 2u32)) {
						v73 = (((v56 as u64)) as *const u64).read_unaligned();
						v74 = (((v30 as u64)) as *const u32).read_unaligned();
						ic55b8b1c56a9480a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v73, v74, 2u32, a4);
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b11: {
					if ((v53 > 3u32)) {
						v80 = (((v56 as u64)) as *const u64).read_unaligned();
						v81 = (((v30 as u64)) as *const u32).read_unaligned();
						ic55b8b1c56a9480a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v80, v81, 3u32, a5);
						v83 = (((v56 as u64)) as *const u64).read_unaligned();
						v84 = (((v30 as u64)) as *const u32).read_unaligned();
						ic55b8b1c56a9480a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v83, v84, 4u32, a6);
						v86 = (((v56 as u64)) as *const u64).read_unaligned();
						v87 = (((v30 as u64)) as *const u32).read_unaligned();
						ic55b8b1c56a9480a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v86, v87, 5u32, a7);
						break 'b11;
					} else {
						break 'b11;
					}
				}
				v91 = (((v56 as u64)) as *const u64).read_unaligned();
				v92 = (((v30 as u64)) as *const u32).read_unaligned();
				v94 = (((a0.wrapping_add(132u64) as u64)) as *const i32).read_unaligned();
				v96 = (((v91.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
				(((v91.wrapping_add(((v96.wrapping_add(((4u32.wrapping_mul(v92) as u64))) as u64))) as u64)) as *mut i32).write_unaligned(v94);
				if7e7cc3b3dd90cf2(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v91, v92, v94);
				v104 = (((v30 as u64)) as *const u32).read_unaligned();
				(((v30 as u64)) as *mut u32).write_unaligned(v104.wrapping_add(1u32));
				break 'b5;
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v68 = a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64)));
	v69 = (((v68 as u64)) as *const u32).read_unaligned();
	(((v68 as u64)) as *mut u32).write_unaligned(v69.wrapping_add(1u32));
	return ;
}

/// `kill_place_pass`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7a31dc2ac8ac342(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32, a3: R<2>, a4: u32, a5: R<1>, a6: R<1>, a7: R<1>) {
	let mut v0: R<1>;
	let mut v13: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v31: R<2>;
	let mut v36: R<1>;
	v0 = k;
	v13 = add64(a1, splat64(((a2.wrapping_add(4u32) as u64)) as u64));
	v14 = lda_u32(v13, v0);
	v16 = cne_r(v14, splat(0u32 as u32));
	v17 = bic_r(v0, v16);
	v18 = bsl_r(v17, splat(a4 as u32), a5);
	v19 = lda_u32(v13, v0);
	v21 = cne_r(v19, splat(0u32 as u32));
	v22 = bic_r(v0, v21);
	v23 = bsl_r(v22, a5, splat(a4 as u32));
	v26 = lda_u32(add64(a1, splat64(((a2 as u64)) as u64)), v0);
	v27 = i6095ffa75028b283(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v0, a0, a3, v18, a6, v26, a7);
	v31 = add64(a3, cat_w(add_r(v23, mul_r(splat(4u32 as u32), v27)), R([vdupq_n_u32(0); 1])));
	v36 = lda_u32(add64(a3, cat_w(add_r(v18, mul_r(splat(4u32 as u32), a7)), R([vdupq_n_u32(0); 1]))), v0);
	sta_u32(v31, v0, v36);
	return ;
}

/// `merge_enc`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7a7deb4acfde256(cx: Cx) {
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
	i95cae117bd9c7d9e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `cache_commit_commit_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7d09f8eadb0a1f5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v133: u32;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: u32;
	let mut v143: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 15] as u64);
				v62 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
				if ((v62 != 0u64)) {
					(((v62 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v70, v71, v72, v73) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v79 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v113 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v114 = bsl_r(v53, v113, v71);
								v115 = (words1(v114)[first(&v53) & 15] != 0);
								v117 = bsl_r(v53, splat(if ((!v115)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
								(v101, v102) = (v117, v114);
								break 'b18;
							} else {
								(v101, v102) = (splat(if v87 { u32::MAX } else { 0 }), v71);
								break 'b18;
							}
						}
						'b22: {
							v103 = v101;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v122 = v80.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v103);
							if v105 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v104, 176);
								v132 = bsl_r(v104, splat(1u32 as u32), v72);
								v133 = 1u32;
								v134 = bsl_r(v104, splat(v133 as u32), v73);
								(v137, v138) = (v134, v132);
								break 'b25;
							} else {
								(v137, v138) = (v73, v72);
								break 'b25;
							}
						}
						v139 = bsl_r(v128, splat(0u32 as u32), v137);
						v140 = (words1(v139)[first(&v53) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
						if v54 {
							v143 = v70.wrapping_add(1u32);
							if v54 {
								if ((v143 < v43)) {
									(v70, v71, v72, v73) = (v143, v102, v138, v139);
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

/// `clif_f17_parent`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic803651fd5c953df(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v2: R<1>;
	let mut v16: u64;
	let mut v18: u32;
	let mut v19: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u32;
	let mut v30: bool;
	let mut v32: bool;
	let mut v35: bool;
	let mut v37: u32;
	let mut v40: u32;
	let mut v41: u32;
	let mut v43: u64;
	let mut v44: u32;
	let mut v47: u32;
	let mut v50: u32;
	let mut v51: bool;
	let mut v56: bool;
	let mut v54: bool;
	let mut v61: u32;
	let mut v59: u32;
	'b3: {
		v2 = k;
		v16 = i1ec06c078bd0d199(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, a3);
		v18 = (v16.wrapping_shr(32u64 as u32) as u32);
		v19 = (v16 as u32);
		v24 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v27 = 4u32.wrapping_add(3u32.wrapping_mul(v24)).wrapping_add(v19);
		v28 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v18, v27, 1u32);
		v29 = (v28 as u32);
		v30 = (v29 >= 240u32);
		if v30 {
			v32 = (v29 != 255u32);
			v35 = v32;
			break 'b3;
		} else {
			v35 = v30;
			break 'b3;
		}
	}
	'b6: {
		if v35 {
			v37 = v29.wrapping_sub(239u32);
			v40 = v37;
			break 'b6;
		} else {
			v40 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v41 = a3.wrapping_sub(v40);
		v43 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v18, v27.wrapping_sub(v40), 1u32);
		v44 = (v43 as u32);
		if ((v44 == 255u32)) {
			v47 = ia79eee62d022a8d6(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, 4u32, v41);
			v50 = v47;
			break 'b9;
		} else {
			v50 = v44;
			break 'b9;
		}
	}
	'b12: {
		v51 = (v50 == 0u32);
		if v51 {
			v56 = v51;
			break 'b12;
		} else {
			v54 = (v50 > v41);
			v56 = v54;
			break 'b12;
		}
	}
	'b15: {
		if v56 {
			v61 = 4294967295u32;
			break 'b15;
		} else {
			v59 = v41.wrapping_sub(v50);
			v61 = v59;
			break 'b15;
		}
	}
	return v61;
}

/// `rel_create`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic80a8a8061a8da64(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<2>, a4: u32, a5: u32, a6: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: u64;
	let mut v37: R<1>;
	let mut v53: u32;
	let mut v57: u32;
	let mut v58: R<1>;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v64: u32;
	let mut v71: u32;
	let mut v74: R<1>;
	let mut v76: R<2>;
	let mut v80: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: u32;
	let mut v88: R<1>;
	let mut v92: R<1>;
	'b4: {
		v2 = k;
		v25 = 256u32.wrapping_add(a4.wrapping_add(1u32).wrapping_mul(776u32));
		v26 = i17e42f4adafc5751(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a1, a2, v25, 64u32);
		v28 = ceq_r(v26, splat(4294967295u32 as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			v33 = (cx.fp as u64).wrapping_add(2304);
			(((v33 as u64)) as *mut u32).write_unaligned(0u32);
			'l3: loop {
				'b9: {
					if v31 {
						v53 = (((v33 as u64)) as *const u32).read_unaligned();
						if ((v53 < v25)) {
							v57 = (((v33 as u64)) as *const u32).read_unaligned();
							v58 = add_r(v26, splat(v57 as u32));
							{ let i = words1(v58); stj_u64(v30, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							if v31 {
								v64 = (((v33 as u64)) as *const u32).read_unaligned();
								(((v33 as u64)) as *mut u32).write_unaligned(v64.wrapping_add(8u32));
								continue 'l3;
							} else {
								break 'b9;
							}
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				'b14: {
					v40 = add_r(v26, splat(0u32 as u32));
					{ let i = words1(v40); stj_u32(v30, splat(a4 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v44 = add_r(v26, splat(208u32 as u32));
					{ let i = words1(v44); stj_u32(v30, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v50 = add64(add64(splat64(a0 as u64), cat_w(v26, R([vdupq_n_u32(0); 1]))), splat64(16u64 as u64));
					v51 = (a5 == 4294967295u32);
					if v51 {
						v71 = 0u32;
						break 'b14;
					} else {
						v71 = a5;
						break 'b14;
					}
				}
				'b17: {
					{ let i = words1(v26); stj_u16(v30, splat(((v71 as u16)) as u32), |j| ((0u64.wrapping_add((a0 as u64)).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v74 = add_r(v26, splat(32u32 as u32));
					v76 = add64(splat64(a0 as u64), cat_w(v74, R([vdupq_n_u32(0); 1])));
					if v51 {
						v80 = 0u32;
						break 'b17;
					} else {
						v80 = 1u32;
						break 'b17;
					}
				}
				{ let i = words1(v74); stj_u32(v30, splat(v80 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v82 = add_r(v26, splat(40u32 as u32));
				v83 = add_r(v26, splat(256u32 as u32));
				v84 = i4b5a4faf4d8cc5f2(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a6);
				i16991ac752908d46(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a0, v82, v83, a3, a4, v84);
				core::ptr::write_bytes((v33 as u64) as *mut u8, 0, 4);
				(((v33 as u64)) as *mut u32).write_unaligned(4u32);
				v88 = add_r(v26, splat(72u32 as u32));
				i27653806b75e39bd(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a0, v88, add_r(v83, splat(a4.wrapping_mul(776u32) as u32)), v33, 1u32, 6u32);
				v92 = bsl_r(v30, v26, splat(4294967295u32 as u32));
				v37 = v92;
				break 'b4;
			}
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v37;
}

/// `runs_row_digest`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic85e1d3ee3fc890c(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v10: u32;
	let mut v13: R<2>;
	let mut v14: u32;
	let mut v20: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v21: R<2>;
	let mut v25: u32;
	'b4: {
		v3 = k;
		v10 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v10)) {
			(v13, v14) = (splat64(2611923443488327891u64 as u64), 0u32);
			'l3: loop {
				v15 = if04dad1af271f43a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, v14);
				v17 = i30d0b6efbffa2ea9(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, 0u64, 0u32, v13, v15);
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
			v20 = splat64(2611923443488327891u64 as u64);
			break 'b4;
		}
	}
	v21 = i9396a7b51992598c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, 0u64, 0u32, v20, 24301u64);
	return v21;
}

/// `k0_pass_count`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic8a5fa26124119d5(cx: Cx) {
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
	ib7daddd280c65c0a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_xwalk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic8c6468705b32069(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: bool, a3: R<2>, a4: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v11: u32;
	let mut v27: i32;
	let mut v31: u64;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v65: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v330: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v335: R<1>;
	let mut v338: R<1>;
	let mut v340: R<2>;
	let mut v344: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: bool;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v360: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v364: R<1>;
	let mut v369: R<1>;
	let mut v370: R<2>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v357: R<1>;
	let mut v358: bool;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v379: bool;
	let mut v431: R<2>;
	let mut v433: R<2>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<2>;
	let mut v439: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: bool;
	let mut v164: R<1>;
	let mut v165: R<2>;
	let mut v166: R<1>;
	let mut v167: R<2>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: bool;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v451: R<2>;
	let mut v452: R<1>;
	let mut v458: R<1>;
	let mut v459: R<2>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<2>;
	let mut v469: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: bool;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v394: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: bool;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v488: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: bool;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: u64;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v404: R<2>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: u64;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: bool;
	let mut v502: R<1>;
	let mut v503: bool;
	let mut v204: R<2>;
	let mut v208: R<2>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v420: R<1>;
	let mut v421: bool;
	let mut v515: R<2>;
	let mut v519: R<2>;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v585: bool;
	let mut v212: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v428: R<1>;
	let mut v523: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v588: R<1>;
	let mut v591: R<1>;
	let mut v219: bool;
	let mut v530: bool;
	let mut v592: R<1>;
	let mut v594: R<1>;
	let mut v595: R<1>;
	let mut v596: R<1>;
	let mut v597: R<1>;
	let mut v598: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: bool;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v599: bool;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: bool;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v610: bool;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v243: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v552: R<1>;
	let mut v554: R<1>;
	let mut v557: R<1>;
	let mut v613: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: bool;
	let mut v604: R<1>;
	let mut v605: bool;
	let mut v250: R<1>;
	let mut v252: R<1>;
	let mut v255: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v313: R<1>;
	let mut v316: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v562: bool;
	let mut v620: R<1>;
	let mut v622: R<1>;
	let mut v625: R<1>;
	let mut v660: R<1>;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: bool;
	let mut v256: R<1>;
	let mut v258: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v570: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v628: bool;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v571: R<1>;
	let mut v572: bool;
	let mut v630: R<1>;
	let mut v632: R<1>;
	let mut v635: R<1>;
	let mut v675: bool;
	let mut v280: R<2>;
	let mut v281: R<1>;
	let mut v283: R<1>;
	let mut v286: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v640: bool;
	let mut v682: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: bool;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v690: R<2>;
	let mut v691: u64;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: bool;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v680: bool;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v649: R<1>;
	let mut v650: bool;
	let mut v699: R<2>;
	let mut v703: R<2>;
	let mut v711: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v657: R<1>;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v725: bool;
	let mut v717: R<1>;
	let mut v718: bool;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v734: bool;
	let mut v841: R<1>;
	let mut v842: R<1>;
	let mut v843: R<1>;
	let mut v844: R<1>;
	let mut v845: R<1>;
	let mut v737: R<2>;
	let mut v738: R<2>;
	let mut v739: u64;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v743: bool;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v846: bool;
	let mut v747: R<2>;
	let mut v751: R<2>;
	let mut v855: R<1>;
	let mut v856: R<1>;
	let mut v857: bool;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v850: R<1>;
	let mut v755: R<1>;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v860: R<1>;
	let mut v861: R<1>;
	let mut v862: R<1>;
	let mut v863: R<1>;
	let mut v864: bool;
	let mut v851: R<1>;
	let mut v852: R<1>;
	let mut v762: bool;
	let mut v867: R<1>;
	let mut v868: R<1>;
	let mut v871: R<1>;
	let mut v773: R<1>;
	let mut v774: R<1>;
	let mut v775: bool;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v872: R<1>;
	let mut v873: R<1>;
	let mut v874: bool;
	let mut v778: R<1>;
	let mut v779: R<1>;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v784: bool;
	let mut v767: R<1>;
	let mut v768: R<2>;
	let mut v769: R<1>;
	let mut v770: R<1>;
	let mut v876: R<1>;
	let mut v878: R<1>;
	let mut v881: R<1>;
	let mut v787: R<2>;
	let mut v788: R<1>;
	let mut v789: R<1>;
	let mut v791: R<1>;
	let mut v794: R<1>;
	let mut v882: R<1>;
	let mut v883: R<1>;
	let mut v884: bool;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v797: bool;
	let mut v886: R<1>;
	let mut v888: R<1>;
	let mut v891: R<1>;
	let mut v799: R<1>;
	let mut v801: R<1>;
	let mut v804: R<1>;
	let mut v892: R<1>;
	let mut v893: R<1>;
	let mut v894: R<1>;
	let mut v895: R<1>;
	let mut v896: bool;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v807: bool;
	let mut v898: R<1>;
	let mut v899: R<1>;
	let mut v902: R<1>;
	let mut v903: R<1>;
	let mut v904: R<1>;
	let mut v809: R<1>;
	let mut v811: R<1>;
	let mut v814: R<1>;
	let mut v908: R<1>;
	let mut v909: R<1>;
	let mut v905: R<1>;
	let mut v906: bool;
	let mut v815: R<1>;
	let mut v816: R<1>;
	let mut v817: R<1>;
	let mut v818: R<1>;
	let mut v819: bool;
	let mut v913: R<1>;
	let mut v821: R<1>;
	let mut v822: R<1>;
	let mut v825: R<1>;
	let mut v826: R<1>;
	let mut v827: R<1>;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v828: R<1>;
	let mut v829: bool;
	let mut v836: R<1>;
	'b5: {
		v2 = k;
		v11 = 0u32;
		v27 = 0i32;
		v31 = (l64(a0)[first(&v2) & 15] as u64);
		v33 = eq64(a0, splat64(v31 as u64));
		v34 = bic_r(v2, v33);
		v35 = (l64(a3)[first(&v2) & 15] as u64);
		v37 = eq64(a3, splat64(v35 as u64));
		v38 = bic_r(v2, v37);
		v39 = orr_r(v34, v38);
		v40 = any(&v39);
		if v40 {
			v42 = add64(a0, splat64(184u64 as u64));
			v43 = lda_u64(v42, v2);
			v44 = add64(a0, splat64(176u64 as u64));
			v45 = lda_u64(v44, v2);
			v49 = lda_u32(add64(v45, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v50 = ie8e579b2d0c171e0(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v2, v43, v49);
			v52 = ceq_r(v50, splat(4294967295u32 as u32));
			v53 = and_r(v2, v52);
			v54 = bic_r(v2, v53);
			v55 = any(&v54);
			if v55 {
				'b10: {
					v61 = lda_u64(v44, v54);
					v63 = cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]));
					v65 = lda_u32(add64(v61, v63), v54);
					v69 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v65.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
					v70 = and_r(v54, v69);
					v71 = any(&v70);
					if v71 {
						'b13: {
							v74 = lda_u64(v44, v70);
							v76 = lda_u32(add64(v74, v63), v70);
							v78 = and_r(R(core::array::from_fn(|r| vshlq_u32(v76.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
							v79 = add64(a0, splat64(192u64 as u64));
							v80 = lda_u64(v79, v70);
							v81 = lda_u64(v79, v70);
							v82 = add64(a0, splat64(200u64 as u64));
							v83 = lda_u32(v82, v70);
							v85 = lda_u32(add64(v81, splat64(324u64 as u64)), v70);
							v92 = lda_u32(add64(v80, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v85, v83), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v70);
							v94 = id292c335a51e7b53(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v70, a0, v50, v78, v92);
							v95 = lda_u64(v42, v70);
							v96 = add64(a0, splat64(208u64 as u64));
							v97 = i4b0785911263206c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v70, v95, v96, v50);
							v99 = ceq_r(v94, splat(4294967295u32 as u32));
							v100 = and_r(v70, v99);
							v101 = any(&v100);
							if v101 {
								'b16: {
									v111 = cne_r(v97, splat(4294967295u32 as u32));
									v112 = and_r(v100, v111);
									v113 = bic_r(v100, v111);
									v114 = any(&v112);
									if v114 {
										v122 = ia7e78401b4e2b330(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v112, a0, a1, v97, a2, a3, a4, splat(0u32 as u32));
										v125 = v122;
										break 'b16;
									} else {
										v125 = splat(v11 as u32);
										break 'b16;
									}
								}
								v127 = bsl_r(v100, bsl_r(v113, splat(0u32 as u32), v125), splat(0u32 as u32));
								v128 = orr_r(v53, v100);
								(v117, v118) = (v128, v127);
								break 'b13;
							} else {
								(v117, v118) = (v53, splat(0u32 as u32));
								break 'b13;
							}
						}
						v119 = bic_r(v70, v117);
						v120 = any(&v119);
						if v120 {
							v130 = lda_u64(v44, v119);
							v132 = lda_u32(add64(v130, v63), v119);
							v135 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v132.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
							v136 = lda_u64(v42, v119);
							v143 = lda_u32(add64(v136, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v50), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v119);
							v146 = and_r(v135, ceq_r(v143, splat(4294967295u32 as u32)));
							v147 = and_r(v119, v146);
							v148 = bsl_r(v147, splat(0u32 as u32), v118);
							v149 = orr_r(v117, v147);
							v150 = bic_r(v119, v149);
							v151 = any(&v150);
							if v151 {
								'b31: {
									v154 = v135;
									v155 = and_r(v150, v154);
									v156 = bic_r(v150, v154);
									v157 = any(&v155);
									if v157 {
										v160 = id16fd08e41e6cb1f(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v155, a0, v143);
										v163 = v160;
										break 'b31;
									} else {
										v163 = splat(v11 as u32);
										break 'b31;
									}
								}
								'b43: {
									v164 = bsl_r(v156, splat(0u32 as u32), v163);
									v165 = lda_u64(v42, v150);
									v166 = i4b0785911263206c(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v150, v165, v96, v50);
									v167 = lda_u64(v44, v150);
									v169 = lda_u32(add64(v167, v63), v150);
									v172 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v169.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
									v173 = v172;
									v174 = and_r(v150, v173);
									v175 = any(&v174);
									if v175 {
										v177 = lda_u64(v79, v174);
										v178 = lda_u64(v79, v174);
										v179 = lda_u32(v82, v174);
										v181 = lda_u32(add64(v178, splat64(324u64 as u64)), v174);
										v188 = lda_u32(add64(v177, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v181, v179), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v174);
										v191 = bsl_r(v174, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v188.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v172);
										v194 = v191;
										break 'b43;
									} else {
										v194 = v172;
										break 'b43;
									}
								}
								'b58: {
									v195 = fla((cx.fp as u64).wrapping_add(11520), 352);
									v196 = fla((cx.fp as u64).wrapping_add(22784), 352);
									v197 = (l64(a0)[first(&v150) & 15] as u64);
									v199 = eq64(a0, splat64(v197 as u64));
									v200 = bic_r(v150, v199);
									v201 = any(&v200);
									if v201 {
										i6bbe14d60febbefd(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v150, a0, a1, v50, v94);
										v204 = fla((cx.fp as u64).wrapping_add(68096), 352);
										cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(68096), &v150, 352);
										break 'b58;
									} else {
										i9eb04f121e87472b(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v150, v197, a1, v50, v94);
										v208 = fla((cx.fp as u64).wrapping_add(68096), 352);
										cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(68096), &v150, 352);
										break 'b58;
									}
								}
								cpyb((cx.fp as u64).wrapping_add(11520), (cx.fp as u64).wrapping_add(22784), &v150, 352);
								v212 = i46bc443e66757aa6(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v150, v195);
								(v214, v215, v216, v217, v218) = (v150, v212, v149, splat(0u32 as u32), v148);
								'l64: loop {
									'b74: {
										v219 = any(&v214);
										if v219 {
											v228 = cne_r(v215, splat(4294967295u32 as u32));
											v229 = and_r(v214, v228);
											v230 = any(&v229);
											if v230 {
												'b91: {
													v233 = and_r(v229, v154);
													v234 = any(&v233);
													if v234 {
														'b99: {
															v237 = cge_r(v215, v164);
															v238 = v237;
															v239 = bic_r(v233, v238);
															v240 = any(&v239);
															if v240 {
																v250 = iff9601ed49fb8b93(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v239, a0, v143, v215);
																v252 = bsl_r(v239, ceq_r(v250, R([vdupq_n_u32(0); 1])), v237);
																v255 = v252;
																break 'b99;
															} else {
																v255 = v237;
																break 'b99;
															}
														}
														v256 = bsl_r(v233, v255, v135);
														v243 = v256;
														break 'b91;
													} else {
														v243 = v135;
														break 'b91;
													}
												}
												'b110: {
													v244 = v243;
													v245 = and_r(v229, v244);
													v246 = bic_r(v229, v245);
													v247 = bic_r(v246, v216);
													v248 = any(&v247);
													if v248 {
														v258 = i0fd612b0e1bcf0c7(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v247, a0, a1, v50, v94, v215);
														v260 = ceq_r(v258, R([vdupq_n_u32(0); 1]));
														v261 = and_r(v247, v260);
														v262 = orr_r(v245, v261);
														v263 = bic_r(v247, v262);
														v264 = bic_r(v263, v216);
														v265 = any(&v264);
														if v265 {
															'b126: {
																v274 = cne_r(v166, splat(4294967295u32 as u32));
																v275 = v274;
																v276 = and_r(v264, v275);
																v277 = any(&v276);
																if v277 {
																	v280 = lda_u64(v42, v276);
																	v281 = i1cd7b84214fecac4(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v276, a0, v280, v96, v50, v166, v94, v215, v194);
																	v283 = bsl_r(v276, ceq_r(v281, R([vdupq_n_u32(0); 1])), v274);
																	v286 = v283;
																	break 'b126;
																} else {
																	v286 = v274;
																	break 'b126;
																}
															}
															v287 = v286;
															v288 = and_r(v264, v287);
															v289 = orr_r(v262, v288);
															v290 = bic_r(v264, v289);
															v291 = bic_r(v290, v216);
															v292 = any(&v291);
															if v292 {
																v294 = i700d78ff4df89b26(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v291, a0, a1, v215, splat((1i64 as i32) as u32), a3, a4, v217);
																v295 = bsl_r(v291, v294, v217);
																if a2 {
																	v298 = bsl_r(v291, v294, v218);
																	v299 = orr_r(v216, v291);
																	(v268, v269, v270) = (v299, v295, v298);
																	break 'b110;
																} else {
																	(v268, v269, v270) = (v216, v295, v218);
																	break 'b110;
																}
															} else {
																(v268, v269, v270) = (v216, v217, v218);
																break 'b110;
															}
														} else {
															(v268, v269, v270) = (v216, v217, v218);
															break 'b110;
														}
													} else {
														(v268, v269, v270) = (v216, v217, v218);
														break 'b110;
													}
												}
												v271 = bic_r(v229, v268);
												v272 = any(&v271);
												if v272 {
													v302 = i46bc443e66757aa6(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v271, v195);
													v303 = bsl_r(v271, v302, v215);
													(v214, v215, v216, v217, v218) = (v271, v303, v268, v269, v270);
													continue 'l64;
												} else {
													(v221, v222, v223) = (v268, v269, v270);
													break 'b74;
												}
											} else {
												(v221, v222, v223) = (v216, v217, v218);
												break 'b74;
											}
										} else {
											(v221, v222, v223) = (v216, v217, v218);
											break 'b74;
										}
									}
									v224 = bic_r(v150, v221);
									v225 = any(&v224);
									if v225 {
										'b102: {
											v307 = cne_r(v166, splat(4294967295u32 as u32));
											v308 = and_r(v224, v307);
											v309 = bic_r(v224, v307);
											v310 = any(&v308);
											if v310 {
												v313 = ia7e78401b4e2b330(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v308, a0, a1, v166, a2, a3, a4, v222);
												v316 = v313;
												break 'b102;
											} else {
												v316 = splat(v11 as u32);
												break 'b102;
											}
										}
										v318 = bsl_r(v224, bsl_r(v309, v222, v316), v223);
										v319 = orr_r(v221, v224);
										(v104, v105, v106) = (v319, v318, v222);
										break 'b10;
									} else {
										(v104, v105, v106) = (v221, v223, v222);
										break 'b10;
									}
								}
							} else {
								(v104, v105, v106) = (v149, v148, splat(0u32 as u32));
								break 'b10;
							}
						} else {
							(v104, v105, v106) = (v117, v118, splat(0u32 as u32));
							break 'b10;
						}
					} else {
						(v104, v105, v106) = (v53, splat(0u32 as u32), splat(0u32 as u32));
						break 'b10;
					}
				}
				v107 = bic_r(v54, v104);
				v108 = any(&v107);
				if v108 {
					'b25: {
						v321 = lda_u64(v42, v107);
						v322 = add64(a0, splat64(208u64 as u64));
						v323 = i159bdcc782ae4616(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v107, v321, v322, v50);
						v325 = cne_r(v323, splat(4294967295u32 as u32));
						v326 = and_r(v107, v325);
						v327 = any(&v326);
						if v327 {
							v330 = fla((cx.fp as u64).wrapping_add(35328), 48);
							cpy(at((cx.fp as u64).wrapping_add(35328), iota(0), 48), l64(v322), &v326, 48);
							v332 = fla((cx.fp as u64).wrapping_add(35336), 48);
							v333 = ld_u64(((cx.fp as u64).wrapping_add(35336)) as *const u8, iota(0), 48);
							v335 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v323));
							v338 = lda_u32(add64(v333, cat_w(v335, R([vdupq_n_u32(0); 1]))), v326);
							cpy(at((cx.fp as u64).wrapping_add(35328), iota(0), 48), l64(v322), &v326, 48);
							v340 = ld_u64(((cx.fp as u64).wrapping_add(35336)) as *const u8, iota(0), 48);
							v344 = lda_u32(add64(v340, cat_w(add_r(v335, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v326);
							v346 = cge_r(v338, v344);
							v347 = and_r(v326, v346);
							v348 = bsl_r(v347, splat(0u32 as u32), v105);
							v349 = orr_r(v104, v347);
							v350 = bic_r(v326, v349);
							v351 = any(&v350);
							if v351 {
								v360 = fla((cx.fp as u64).wrapping_add(40960), 48);
								cpy(at((cx.fp as u64).wrapping_add(40960), iota(0), 48), l64(v322), &v350, 48);
								v362 = ld_u64(((cx.fp as u64).wrapping_add(40960)) as *const u8, iota(0), 48);
								v363 = fla((cx.fp as u64).wrapping_add(40984), 48);
								v364 = ld_u32(((cx.fp as u64).wrapping_add(40984)) as *const u8, iota(0), 48);
								v369 = lda_u32(add64(v362, mul64(cat_w(add_r(v364, v323), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v350);
								v370 = ib39937a8f77e561c(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v350, a0, v369);
								(v373, v374, v375, v376, v377, v378) = (v350, v338, v349, splat(v27 as u32), v106, v348);
								'l28: loop {
									'b40: {
										v379 = any(&v373);
										if v379 {
											v389 = clt_r(v374, v344);
											v390 = and_r(v373, v389);
											v391 = any(&v390);
											if v391 {
												'b53: {
													v394 = ic993af58393f62b5(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v390, a0, a1, v370, v374);
													v396 = ceq_r(v394, R([vdupq_n_u32(0); 1]));
													v397 = and_r(v390, v396);
													v398 = bic_r(v390, v397);
													v399 = bic_r(v398, v375);
													v400 = any(&v399);
													if v400 {
														v404 = lda_u64(add64(v370, splat64(600u64 as u64)), v399);
														v410 = lda_u32(add64(v370, add64(v404, cat_w(mul_r(splat(4u32 as u32), v374), R([vdupq_n_u32(0); 1])))), v399);
														v411 = bsl_r(v399, v410, v376);
														v412 = i700d78ff4df89b26(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v399, a0, a1, v374, v411, a3, a4, v377);
														v413 = bsl_r(v399, v412, v377);
														if a2 {
															v423 = bsl_r(v399, v412, v378);
															v424 = orr_r(v375, v399);
															(v416, v417, v418, v419) = (v424, v411, v413, v423);
															break 'b53;
														} else {
															(v416, v417, v418, v419) = (v375, v411, v413, v378);
															break 'b53;
														}
													} else {
														(v416, v417, v418, v419) = (v375, v376, v377, v378);
														break 'b53;
													}
												}
												v420 = bic_r(v390, v416);
												v421 = any(&v420);
												if v421 {
													v428 = bsl_r(v420, add_r(v374, splat(1u32 as u32)), v374);
													(v373, v374, v375, v376, v377, v378) = (v420, v428, v416, v417, v418, v419);
													continue 'l28;
												} else {
													(v381, v382, v383) = (v416, v418, v419);
													break 'b40;
												}
											} else {
												(v381, v382, v383) = (v375, v377, v378);
												break 'b40;
											}
										} else {
											(v381, v382, v383) = (v375, v377, v378);
											break 'b40;
										}
									}
									v384 = bic_r(v350, v381);
									v385 = bsl_r(v384, v382, v383);
									v386 = orr_r(v381, v384);
									(v354, v355, v356) = (v386, v385, v382);
									break 'b25;
								}
							} else {
								(v354, v355, v356) = (v349, v348, v106);
								break 'b25;
							}
						} else {
							(v354, v355, v356) = (v104, v105, v106);
							break 'b25;
						}
					}
					v357 = bic_r(v107, v354);
					v358 = any(&v357);
					if v358 {
						v431 = fla((cx.fp as u64).wrapping_add(35328), 48);
						cpy(at((cx.fp as u64).wrapping_add(35328), iota(0), 48), l64(v322), &v357, 48);
						v433 = fla((cx.fp as u64).wrapping_add(35360), 48);
						v434 = ld_u32(((cx.fp as u64).wrapping_add(35360)) as *const u8, iota(0), 48);
						v435 = cle_r(v434, splat(1u32 as u32));
						v436 = v435;
						v437 = bic_r(v357, v436);
						v438 = fla((cx.fp as u64).wrapping_add(35364), 48);
						v439 = ld_u32(((cx.fp as u64).wrapping_add(35364)) as *const u8, iota(0), 48);
						v443 = ceq_r(orr_r(v435, ceq_r(v439, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
						v444 = and_r(v357, v443);
						v445 = bsl_r(v444, splat(0u32 as u32), v355);
						v446 = orr_r(v354, v444);
						v447 = bic_r(v357, v446);
						v448 = any(&v447);
						if v448 {
							'b48: {
								v451 = lda_u64(v42, v447);
								v452 = mul_r(splat(8u32 as u32), v50);
								v458 = lda_u32(add64(v451, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v452, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v447);
								v459 = lda_u64(v42, v447);
								v465 = lda_u32(add64(v459, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v452, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v447);
								v466 = id16fd08e41e6cb1f(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v447, a0, v458);
								v467 = lda_u64(v44, v447);
								v469 = lda_u32(add64(v467, v63), v447);
								v473 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v469.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
								v474 = bic_r(v447, v473);
								v476 = bsl_r(v474, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
								v477 = i05a28c95b49fc566(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v447, a0);
								v478 = v476;
								v479 = i323c276acf11c24d(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v447, v322, v478, v477);
								v480 = sub_r(R([vdupq_n_u32(0); 1]), v478);
								v481 = i323c276acf11c24d(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v447, v322, v480, v477);
								v483 = ceq_r(v465, splat(4294967295u32 as u32));
								v484 = and_r(v447, v483);
								v485 = any(&v484);
								if v485 {
									v488 = ceq_r(v458, splat(4294967295u32 as u32));
									v491 = orr_r(v488, ceq_r(v481, R([vdupq_n_u32(0); 1])));
									v492 = and_r(v484, v491);
									v493 = bsl_r(v492, splat(0u32 as u32), v445);
									v494 = orr_r(v446, v492);
									v495 = bic_r(v484, v494);
									v496 = any(&v495);
									if v496 {
										'b61: {
											v505 = fla((cx.fp as u64).wrapping_add(11776), 352);
											v506 = fla((cx.fp as u64).wrapping_add(23040), 352);
											v507 = (l64(a0)[first(&v495) & 15] as u64);
											v509 = eq64(a0, splat64(v507 as u64));
											v510 = bic_r(v495, v509);
											v511 = any(&v510);
											if v511 {
												i323494ad6e2f9389(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v495, a0, v458);
												v515 = fla((cx.fp as u64).wrapping_add(52736), 352);
												cpyb((cx.fp as u64).wrapping_add(23040), (cx.fp as u64).wrapping_add(52736), &v495, 352);
												break 'b61;
											} else {
												i9148c3092aca6e5b(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v495, v507, v458);
												v519 = fla((cx.fp as u64).wrapping_add(52736), 352);
												cpyb((cx.fp as u64).wrapping_add(23040), (cx.fp as u64).wrapping_add(52736), &v495, 352);
												break 'b61;
											}
										}
										cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(23040), &v495, 352);
										v523 = i46bc443e66757aa6(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v495, v505);
										(v525, v526, v527, v528, v529) = (v495, v523, v494, v356, v493);
										'l65: loop {
											'b77: {
												v530 = any(&v525);
												if v530 {
													v540 = cne_r(v526, splat(4294967295u32 as u32));
													v541 = and_r(v525, v540);
													v542 = any(&v541);
													if v542 {
														'b94: {
															v545 = i0fd612b0e1bcf0c7(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v541, a0, a1, v50, v458, v526);
															v546 = ceq_r(v545, R([vdupq_n_u32(0); 1]));
															v547 = v546;
															v548 = bic_r(v541, v547);
															v549 = any(&v548);
															if v549 {
																v552 = i657ab0f6c7823959(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v548, a0, a1, v50, v526, (-1i64 as i32));
																v554 = bsl_r(v548, ceq_r(v552, R([vdupq_n_u32(0); 1])), v546);
																v557 = v554;
																break 'b94;
															} else {
																v557 = v546;
																break 'b94;
															}
														}
														'b113: {
															v558 = v557;
															v559 = and_r(v541, v558);
															v560 = bic_r(v541, v559);
															v561 = bic_r(v560, v527);
															v562 = any(&v561);
															if v562 {
																v564 = i700d78ff4df89b26(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v561, a0, a1, v526, v480, a3, a4, v528);
																v565 = bsl_r(v561, v564, v528);
																if a2 {
																	v574 = bsl_r(v561, v564, v529);
																	v575 = orr_r(v527, v561);
																	(v568, v569, v570) = (v575, v565, v574);
																	break 'b113;
																} else {
																	(v568, v569, v570) = (v527, v565, v529);
																	break 'b113;
																}
															} else {
																(v568, v569, v570) = (v527, v528, v529);
																break 'b113;
															}
														}
														v571 = bic_r(v541, v568);
														v572 = any(&v571);
														if v572 {
															v578 = i46bc443e66757aa6(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v571, v505);
															v579 = bsl_r(v571, v578, v526);
															(v525, v526, v527, v528, v529) = (v571, v579, v568, v569, v570);
															continue 'l65;
														} else {
															(v532, v533, v534) = (v568, v569, v570);
															break 'b77;
														}
													} else {
														(v532, v533, v534) = (v527, v528, v529);
														break 'b77;
													}
												} else {
													(v532, v533, v534) = (v527, v528, v529);
													break 'b77;
												}
											}
											v535 = bic_r(v495, v532);
											v536 = bsl_r(v535, v533, v534);
											v537 = orr_r(v532, v535);
											(v499, v500, v501) = (v537, v533, v536);
											break 'b48;
										}
									} else {
										(v499, v500, v501) = (v494, v356, v493);
										break 'b48;
									}
								} else {
									(v499, v500, v501) = (v446, v356, v445);
									break 'b48;
								}
							}
							v502 = bic_r(v447, v499);
							v503 = any(&v502);
							if v503 {
								'b66: {
									v582 = v479;
									v583 = and_r(v502, v582);
									v584 = bic_r(v502, v582);
									v585 = any(&v583);
									if v585 {
										v588 = id16fd08e41e6cb1f(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v583, a0, v465);
										v591 = v588;
										break 'b66;
									} else {
										v591 = splat(v11 as u32);
										break 'b66;
									}
								}
								v592 = bsl_r(v584, v466, v591);
								(v594, v595, v596, v597, v598) = (v502, v466, v499, v500, v501);
								'l71: loop {
									'b88: {
										v599 = any(&v594);
										if v599 {
											v608 = clt_r(v595, v592);
											v609 = and_r(v594, v608);
											v610 = any(&v609);
											if v610 {
												'b105: {
													v613 = iff9601ed49fb8b93(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v609, a0, v465, v595);
													v614 = ceq_r(v613, R([vdupq_n_u32(0); 1]));
													v615 = v614;
													v616 = bic_r(v609, v615);
													v617 = any(&v616);
													if v617 {
														v620 = i0fd612b0e1bcf0c7(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v616, a0, a1, v50, v465, v595);
														v622 = bsl_r(v616, ceq_r(v620, R([vdupq_n_u32(0); 1])), v614);
														v625 = v622;
														break 'b105;
													} else {
														v625 = v614;
														break 'b105;
													}
												}
												'b123: {
													v626 = v625;
													v627 = bic_r(v609, v626);
													v628 = any(&v627);
													if v628 {
														v630 = i657ab0f6c7823959(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v627, a0, a1, v50, v595, (1i64 as i32));
														v632 = bsl_r(v627, ceq_r(v630, R([vdupq_n_u32(0); 1])), v625);
														v635 = v632;
														break 'b123;
													} else {
														v635 = v625;
														break 'b123;
													}
												}
												'b136: {
													v636 = v635;
													v637 = and_r(v609, v636);
													v638 = bic_r(v609, v637);
													v639 = bic_r(v638, v596);
													v640 = any(&v639);
													if v640 {
														v642 = i700d78ff4df89b26(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v639, a0, a1, v595, v478, a3, a4, v597);
														v643 = bsl_r(v639, v642, v597);
														if a2 {
															v652 = bsl_r(v639, v642, v598);
															v653 = orr_r(v596, v639);
															(v646, v647, v648) = (v653, v643, v652);
															break 'b136;
														} else {
															(v646, v647, v648) = (v596, v643, v598);
															break 'b136;
														}
													} else {
														(v646, v647, v648) = (v596, v597, v598);
														break 'b136;
													}
												}
												v649 = bic_r(v609, v646);
												v650 = any(&v649);
												if v650 {
													v657 = bsl_r(v649, add_r(v595, splat(1u32 as u32)), v595);
													(v594, v595, v596, v597, v598) = (v649, v657, v646, v647, v648);
													continue 'l71;
												} else {
													(v601, v602, v603) = (v646, v647, v648);
													break 'b88;
												}
											} else {
												(v601, v602, v603) = (v596, v597, v598);
												break 'b88;
											}
										} else {
											(v601, v602, v603) = (v596, v597, v598);
											break 'b88;
										}
									}
									v604 = bic_r(v502, v601);
									v605 = any(&v604);
									if v605 {
										v660 = ceq_r(v458, splat(4294967295u32 as u32));
										v663 = orr_r(v660, ceq_r(v481, R([vdupq_n_u32(0); 1])));
										v664 = and_r(v604, v663);
										v665 = bsl_r(v664, v602, v603);
										v666 = orr_r(v601, v664);
										v667 = bic_r(v604, v666);
										v668 = any(&v667);
										if v668 {
											(v673, v674) = (v667, v465);
											'l116: loop {
												'b131: {
													v675 = any(&v673);
													if v675 {
														v682 = cne_r(v674, splat(4294967295u32 as u32));
														v685 = and_r(v682, cne_r(v674, v458));
														v686 = and_r(v673, v685);
														v687 = any(&v686);
														if v687 {
															'b145: {
																v690 = fla((cx.fp as u64).wrapping_add(12032), 80);
																v691 = (l64(a0)[first(&v686) & 15] as u64);
																v693 = eq64(a0, splat64(v691 as u64));
																v694 = bic_r(v686, v693);
																v695 = any(&v694);
																if v695 {
																	i589a37badf349cf0(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v686, a0, v674);
																	v699 = fla((cx.fp as u64).wrapping_add(44032), 80);
																	cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(44032), &v686, 80);
																	break 'b145;
																} else {
																	idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v686, v691, v674);
																	v703 = fla((cx.fp as u64).wrapping_add(44032), 80);
																	cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(44032), &v686, 80);
																	break 'b145;
																}
															}
															v707 = ld_u32(((cx.fp as u64).wrapping_add(12032).wrapping_add(52u64)) as *const u8, iota(0), 80);
															v708 = bsl_r(v686, v707, v674);
															v709 = bic_r(v686, v666);
															(v673, v674) = (v709, v708);
															continue 'l116;
														} else {
															break 'b131;
														}
													} else {
														break 'b131;
													}
												}
												'b147: {
													v678 = ceq_r(v674, v458);
													v679 = and_r(v667, v678);
													v680 = any(&v679);
													if v680 {
														v711 = bsl_r(v679, v465, v674);
														(v720, v721, v722, v723, v724) = (v679, v711, v666, v602, v665);
														'l146: loop {
															'b154: {
																v725 = any(&v720);
																if v725 {
																	v732 = cne_r(v721, v458);
																	v733 = and_r(v720, v732);
																	v734 = any(&v733);
																	if v734 {
																		'b160: {
																			v737 = fla((cx.fp as u64).wrapping_add(12032), 80);
																			v738 = fla((cx.fp as u64).wrapping_add(14592), 80);
																			v739 = (l64(a0)[first(&v733) & 15] as u64);
																			v741 = eq64(a0, splat64(v739 as u64));
																			v742 = bic_r(v733, v741);
																			v743 = any(&v742);
																			if v743 {
																				i589a37badf349cf0(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v733, a0, v721);
																				v747 = fla((cx.fp as u64).wrapping_add(44032), 80);
																				cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(44032), &v733, 80);
																				break 'b160;
																			} else {
																				idd053d03638f465b(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v733, v739, v721);
																				v751 = fla((cx.fp as u64).wrapping_add(44032), 80);
																				cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(44032), &v733, 80);
																				break 'b160;
																			}
																		}
																		cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(14592), &v733, 80);
																		v755 = i59e1472cc10d892e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v733, v737);
																		(v757, v758, v759, v760, v761) = (v733, splat(0u32 as u32), v722, v723, v724);
																		'l164: loop {
																			'b172: {
																				v762 = any(&v757);
																				if v762 {
																					v773 = clt_r(v758, v755);
																					v774 = and_r(v757, v773);
																					v775 = any(&v774);
																					if v775 {
																						'b178: {
																							v778 = ib0dfe51a746da608(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v774, a0, v737, v758);
																							v779 = ceq_r(v778, splat(4294967295u32 as u32));
																							v781 = orr_r(v779, cge_r(v778, v466));
																							v782 = v781;
																							v783 = bic_r(v774, v782);
																							v784 = any(&v783);
																							if v784 {
																								v787 = fla((cx.fp as u64).wrapping_add(12084), 80);
																								v788 = ld_u32(((cx.fp as u64).wrapping_add(12084)) as *const u8, iota(0), 80);
																								v789 = iff9601ed49fb8b93(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v783, a0, v788, v778);
																								v791 = bsl_r(v783, ceq_r(v789, R([vdupq_n_u32(0); 1])), v781);
																								v794 = v791;
																								break 'b178;
																							} else {
																								v794 = v781;
																								break 'b178;
																							}
																						}
																						'b184: {
																							v795 = v794;
																							v796 = bic_r(v774, v795);
																							v797 = any(&v796);
																							if v797 {
																								v799 = i0fd612b0e1bcf0c7(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v796, a0, a1, v50, v458, v778);
																								v801 = bsl_r(v796, ceq_r(v799, R([vdupq_n_u32(0); 1])), v794);
																								v804 = v801;
																								break 'b184;
																							} else {
																								v804 = v794;
																								break 'b184;
																							}
																						}
																						'b192: {
																							v805 = v804;
																							v806 = bic_r(v774, v805);
																							v807 = any(&v806);
																							if v807 {
																								v809 = i657ab0f6c7823959(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v806, a0, a1, v50, v778, (-1i64 as i32));
																								v811 = bsl_r(v806, ceq_r(v809, R([vdupq_n_u32(0); 1])), v804);
																								v814 = v811;
																								break 'b192;
																							} else {
																								v814 = v804;
																								break 'b192;
																							}
																						}
																						'b199: {
																							v815 = v814;
																							v816 = and_r(v774, v815);
																							v817 = bic_r(v774, v816);
																							v818 = bic_r(v817, v759);
																							v819 = any(&v818);
																							if v819 {
																								v821 = i700d78ff4df89b26(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v818, a0, a1, v778, v480, a3, a4, v760);
																								v822 = bsl_r(v818, v821, v760);
																								if a2 {
																									v831 = bsl_r(v818, v821, v761);
																									v832 = orr_r(v759, v818);
																									(v825, v826, v827) = (v832, v822, v831);
																									break 'b199;
																								} else {
																									(v825, v826, v827) = (v759, v822, v761);
																									break 'b199;
																								}
																							} else {
																								(v825, v826, v827) = (v759, v760, v761);
																								break 'b199;
																							}
																						}
																						v828 = bic_r(v774, v825);
																						v829 = any(&v828);
																						if v829 {
																							v836 = bsl_r(v828, add_r(v758, splat(1u32 as u32)), v758);
																							(v757, v758, v759, v760, v761) = (v828, v836, v825, v826, v827);
																							continue 'l164;
																						} else {
																							(v764, v765, v766) = (v825, v826, v827);
																							break 'b172;
																						}
																					} else {
																						(v764, v765, v766) = (v759, v760, v761);
																						break 'b172;
																					}
																				} else {
																					(v764, v765, v766) = (v759, v760, v761);
																					break 'b172;
																				}
																			}
																			v767 = bic_r(v733, v764);
																			v768 = fla((cx.fp as u64).wrapping_add(12084), 80);
																			v769 = ld_u32(((cx.fp as u64).wrapping_add(12084)) as *const u8, iota(0), 80);
																			v770 = bsl_r(v767, v769, v721);
																			(v720, v721, v722, v723, v724) = (v767, v770, v764, v765, v766);
																			continue 'l146;
																		}
																	} else {
																		break 'b154;
																	}
																} else {
																	break 'b154;
																}
															}
															v727 = bic_r(v679, v722);
															v728 = bsl_r(v727, v723, v724);
															v729 = orr_r(v722, v727);
															(v714, v715, v716) = (v729, v723, v728);
															break 'b147;
														}
													} else {
														(v714, v715, v716) = (v666, v602, v665);
														break 'b147;
													}
												}
												v717 = bic_r(v667, v714);
												v718 = any(&v717);
												if v718 {
													(v841, v842, v843, v844, v845) = (v717, splat(0u32 as u32), v714, v715, v716);
													'l155: loop {
														'b163: {
															v846 = any(&v841);
															if v846 {
																v855 = clt_r(v842, v466);
																v856 = and_r(v841, v855);
																v857 = any(&v856);
																if v857 {
																	'b169: {
																		v860 = iff9601ed49fb8b93(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v856, a0, v458, v842);
																		v861 = ceq_r(v860, R([vdupq_n_u32(0); 1]));
																		v862 = v861;
																		v863 = bic_r(v856, v862);
																		v864 = any(&v863);
																		if v864 {
																			v867 = iff9601ed49fb8b93(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v863, a0, v465, v842);
																			v868 = bsl_r(v863, v867, v861);
																			v871 = v868;
																			break 'b169;
																		} else {
																			v871 = v861;
																			break 'b169;
																		}
																	}
																	'b177: {
																		v872 = v871;
																		v873 = bic_r(v856, v872);
																		v874 = any(&v873);
																		if v874 {
																			v876 = i0fd612b0e1bcf0c7(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v873, a0, a1, v50, v458, v842);
																			v878 = bsl_r(v873, ceq_r(v876, R([vdupq_n_u32(0); 1])), v871);
																			v881 = v878;
																			break 'b177;
																		} else {
																			v881 = v871;
																			break 'b177;
																		}
																	}
																	'b183: {
																		v882 = v881;
																		v883 = bic_r(v856, v882);
																		v884 = any(&v883);
																		if v884 {
																			v886 = i657ab0f6c7823959(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v883, a0, a1, v50, v842, (-1i64 as i32));
																			v888 = bsl_r(v883, ceq_r(v886, R([vdupq_n_u32(0); 1])), v881);
																			v891 = v888;
																			break 'b183;
																		} else {
																			v891 = v881;
																			break 'b183;
																		}
																	}
																	'b191: {
																		v892 = v891;
																		v893 = and_r(v856, v892);
																		v894 = bic_r(v856, v893);
																		v895 = bic_r(v894, v843);
																		v896 = any(&v895);
																		if v896 {
																			v898 = i700d78ff4df89b26(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v895, a0, a1, v842, v480, a3, a4, v844);
																			v899 = bsl_r(v895, v898, v844);
																			if a2 {
																				v908 = bsl_r(v895, v898, v845);
																				v909 = orr_r(v843, v895);
																				(v902, v903, v904) = (v909, v899, v908);
																				break 'b191;
																			} else {
																				(v902, v903, v904) = (v843, v899, v845);
																				break 'b191;
																			}
																		} else {
																			(v902, v903, v904) = (v843, v844, v845);
																			break 'b191;
																		}
																	}
																	v905 = bic_r(v856, v902);
																	v906 = any(&v905);
																	if v906 {
																		v913 = bsl_r(v905, add_r(v842, splat(1u32 as u32)), v842);
																		(v841, v842, v843, v844, v845) = (v905, v913, v902, v903, v904);
																		continue 'l155;
																	} else {
																		(v848, v849, v850) = (v902, v903, v904);
																		break 'b163;
																	}
																} else {
																	(v848, v849, v850) = (v843, v844, v845);
																	break 'b163;
																}
															} else {
																(v848, v849, v850) = (v843, v844, v845);
																break 'b163;
															}
														}
														v851 = bic_r(v717, v848);
														v852 = bsl_r(v851, v849, v850);
														v59 = v852;
														break 'b5;
													}
												} else {
													v59 = v716;
													break 'b5;
												}
											}
										} else {
											v59 = v665;
											break 'b5;
										}
									} else {
										v59 = v603;
										break 'b5;
									}
								}
							} else {
								v59 = v501;
								break 'b5;
							}
						} else {
							v59 = v445;
							break 'b5;
						}
					} else {
						v59 = v355;
						break 'b5;
					}
				} else {
					v59 = v105;
					break 'b5;
				}
			} else {
				v59 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v57 = ibe70e67ef2ee80bc(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v31, a1, a2, v35, a4);
			v59 = v57;
			break 'b5;
		}
	}
	return v59;
}

/// `wave_head_scan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic8f0867a55bafc0d(cx: Cx) {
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
	i5f75daeba93d5536(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `fx_wants`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic8f9758e33e93afa(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	'b3: {
		v1 = k;
		v12 = (((a0.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 0u32)) {
			v20 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		} else {
			if ((v12 == 1u32)) {
				v22 = ceq_r(a2, R([vdupq_n_u32(0); 1]));
				v24 = orr_r(v22, splat(if ((v14 != 1u32)) { u32::MAX } else { 0 }));
				v26 = orr_r(v24, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
				v20 = v26;
				break 'b3;
			} else {
				v29 = and_r(a2, splat(if ((v14 == 2u32)) { u32::MAX } else { 0 }));
				v31 = and_r(v29, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
				v20 = v31;
				break 'b3;
			}
		}
	}
	return v20;
}

/// `clif_rows_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic929b00e78169635(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v40: bool;
	let mut v42: R<1>;
	let mut v43: u32;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: u64;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: R<2>;
	let mut v53: R<1>;
	'b4: {
		v1 = k;
		v9 = 0u64;
		v10 = (l64(a0)[first(&v1) & 15] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v19 = lda_u32(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
			v20 = add_r(a1, splat(24u32 as u32));
			v23 = lda_u32(add64(a0, cat_w(v20, R([vdupq_n_u32(0); 1]))), v1);
			v25 = v23;
			v27 = and_r(v20, splat(((18446744073709551608u64 as u32)) as u32));
			v29 = add_r(v27, mul_r(v25, splat(8u32 as u32)));
			v31 = add_r(v29, mul_r(a3, splat(776u32 as u32)));
			(v37, v38, v39) = (v1, v1, splat64(v9 as u64));
			'l3: loop {
				v40 = any(&v37);
				if v40 {
					v42 = iota(cx.lid0 % 32);
					v43 = (words1(v42)[first(&v37) & 15] as u32);
					v45 = ceq_r(v42, splat(v43 as u32));
					v46 = and_r(v37, v45);
					v47 = (l64(a0)[first(&v46) & 15] as u64);
					v48 = (words1(v31)[first(&v46) & 15] as u32);
					v49 = (words1(v19)[first(&v46) & 15] as u32);
					v50 = (words1(a2)[first(&v46) & 15] as u32);
					v51 = i8badc6a6cf92ea70(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v46, v47, v48, v49, v50);
					v52 = bsl_w(v46, splat64(v51 as u64), v39);
					v53 = bic_r(v37, v46);
					(v37, v38, v39) = (v53, v46, v52);
					continue 'l3;
				} else {
					v35 = v39;
					break 'b4;
				}
			}
		} else {
			v33 = i8ba8426da3ca6900(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v10, a1, a2, a3);
			v35 = v33;
			break 'b4;
		}
	}
	return v35;
}

/// `probe_order`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9333acb9b3cb68b(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v6: R<1>;
	let mut v12: R<1>;
	let mut v29: u64;
	let mut v30: i64;
	let mut v34: u32;
	let mut v35: u32;
	let mut v39: u32;
	let mut v40: u32;
	let mut v44: u32;
	let mut v45: u64;
	let mut v48: i64;
	let mut v51: i32;
	let mut v61: i64;
	let mut v64: i32;
	let mut v68: u32;
	let mut v69: bool;
	let mut v72: u32;
	let mut v73: u32;
	let mut v93: i64;
	let mut v94: i64;
	let mut v95: bool;
	let mut v98: bool;
	let mut v75: u32;
	let mut v76: u32;
	let mut v80: u32;
	let mut v165: u32;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v83: u32;
	let mut v87: u32;
	let mut v311: bool;
	let mut v84: u32;
	let mut v85: bool;
	let mut v88: bool;
	let mut v172: u64;
	let mut v173: u32;
	let mut v180: u64;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v102: bool;
	let mut v129: i64;
	let mut v130: i64;
	let mut v131: bool;
	let mut v134: bool;
	let mut v174: i64;
	let mut v177: u64;
	let mut v178: bool;
	let mut v183: i64;
	let mut v186: i32;
	let mut v190: u32;
	let mut v192: u32;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v320: R<1>;
	let mut v322: u32;
	let mut v323: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v335: bool;
	let mut v109: i64;
	let mut v110: i64;
	let mut v111: bool;
	let mut v114: bool;
	let mut v196: u32;
	let mut v208: bool;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: bool;
	let mut v118: u32;
	let mut v122: u32;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v210: R<1>;
	let mut v349: u32;
	let mut v350: R<1>;
	let mut v352: R<1>;
	let mut v355: R<1>;
	let mut v119: u32;
	let mut v120: bool;
	let mut v222: R<1>;
	let mut v225: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: bool;
	let mut v138: bool;
	let mut v154: u32;
	let mut v157: u32;
	let mut v233: R<1>;
	let mut v235: R<1>;
	let mut v238: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v254: R<1>;
	let mut v361: R<1>;
	let mut v145: i64;
	let mut v146: i64;
	let mut v147: bool;
	let mut v150: bool;
	let mut v158: u32;
	let mut v159: u32;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v262: bool;
	let mut v247: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v270: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v280: R<1>;
	let mut v285: bool;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: bool;
	let mut v294: R<1>;
	let mut v296: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: bool;
	let mut v305: R<1>;
	'b5: {
		v6 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v29 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v30 = (a1 as i64);
		v34 = (v30.wrapping_sub(((v29 as i64))).checked_div((1i64 as i64)).unwrap_or(0) as u32);
		v35 = v34.wrapping_add(40u32);
		v39 = (((v29.wrapping_add(((v35.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		v40 = v34.wrapping_add(56u32);
		v44 = (((v29.wrapping_add(((v40.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		v45 = a0.wrapping_add(336u64);
		v48 = (((v35 & ((!3u32)))) as i64);
		v51 = (((v29.wrapping_add(((v35 as u64))) as u64)) as *const i32).read_unaligned();
		(((v45 as u64)) as *mut u32).write_unaligned(((v48.wrapping_add((((v51 as i64)).wrapping_mul((4i64 as i64)))) as u32)));
		if ((v44 != 0u32)) {
			'b6: {
				v61 = (((v40 & ((!7u32)))) as i64);
				v64 = (((v29.wrapping_add(((v40 as u64))) as u64)) as *const i32).read_unaligned();
				v68 = (v61.wrapping_add((((v64 as i64)).wrapping_mul((8i64 as i64)))) as u32);
				v69 = (0u32 < v44);
				if v69 {
					v93 = (((v29.wrapping_add(((v68.wrapping_add(0u32) as u64))) as u64)) as *const i64).read_unaligned();
					v94 = ieff710029ae68919(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v6, a0, 0u32);
					v95 = (v93 < v94);
					v98 = v95;
					break 'b6;
				} else {
					v98 = v69;
					break 'b6;
				}
			}
			'b15: {
				if v98 {
					v83 = 0u32;
					'l14: loop {
						v84 = v83.wrapping_add(1u32);
						v85 = any(&v6);
						if v85 {
							'b37: {
								v102 = (v84 < v44);
								if v102 {
									v109 = (((v29.wrapping_add(((v68.wrapping_add(8u32.wrapping_mul(v84)) as u64))) as u64)) as *const i64).read_unaligned();
									v110 = ieff710029ae68919(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v6, a0, 0u32);
									v111 = (v109 < v110);
									v114 = v111;
									break 'b37;
								} else {
									v114 = v102;
									break 'b37;
								}
							}
							if v114 {
								v83 = v84;
								continue 'l14;
							} else {
								v87 = v84;
								break 'b15;
							}
						} else {
							v87 = v84;
							break 'b15;
						}
					}
				} else {
					v87 = 0u32;
					break 'b15;
				}
			}
			'b31: {
				v88 = (v87 < v44);
				if v88 {
					v129 = (((v29.wrapping_add(((v68.wrapping_add(8u32.wrapping_mul(v87)) as u64))) as u64)) as *const i64).read_unaligned();
					v130 = ieff710029ae68919(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v6, a0, 0u32);
					v131 = (v129 == v130);
					v134 = v131;
					break 'b31;
				} else {
					v134 = v88;
					break 'b31;
				}
			}
			'b50: {
				if v134 {
					v118 = v87;
					'l49: loop {
						v119 = v118.wrapping_add(1u32);
						v120 = any(&v6);
						if v120 {
							'b73: {
								v138 = (v119 < v44);
								if v138 {
									v145 = (((v29.wrapping_add(((v68.wrapping_add(8u32.wrapping_mul(v119)) as u64))) as u64)) as *const i64).read_unaligned();
									v146 = ieff710029ae68919(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v6, a0, 0u32);
									v147 = (v145 == v146);
									v150 = v147;
									break 'b73;
								} else {
									v150 = v138;
									break 'b73;
								}
							}
							if v150 {
								v118 = v119;
								continue 'l49;
							} else {
								v122 = v119;
								break 'b50;
							}
						} else {
							v122 = v119;
							break 'b50;
						}
					}
				} else {
					v122 = v87;
					break 'b50;
				}
			}
			'b69: {
				if ((v87 > 0u32)) {
					v154 = v87.wrapping_sub(1u32);
					v157 = v154;
					break 'b69;
				} else {
					v157 = 0u32;
					break 'b69;
				}
			}
			v158 = v157.wrapping_mul(64u32);
			v159 = v122.wrapping_mul(64u32);
			if ((v159 < v39)) {
				(v72, v73) = (v159, v158);
				break 'b5;
			} else {
				(v72, v73) = (v39, v158);
				break 'b5;
			}
		} else {
			(v72, v73) = (v39, 0u32);
			break 'b5;
		}
	}
	'b13: {
		v75 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v76 = v34.wrapping_add(72u32);
		v80 = (((v29.wrapping_add(((v76.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v80 != 0u32)) {
			v165 = (((a0.wrapping_add(300u64) as u64)) as *const u32).read_unaligned();
			if ((v165 >= v75)) {
				'b25: {
					if ((0u32 < v75)) {
						(v172, v173) = (2685821657736338717u64, 0u32);
						'l24: loop {
							v174 = ieff710029ae68919(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v6, a0, v173);
							v177 = ((v172 ^ ((v174 as u64)))).wrapping_mul(15485907386658061715u64);
							v178 = any(&v6);
							if v178 {
								v196 = v173.wrapping_add(1u32);
								if v178 {
									if ((v196 < v75)) {
										(v172, v173) = (v177, v196);
										continue 'l24;
									} else {
										v180 = v177;
										break 'b25;
									}
								} else {
									v180 = v177;
									break 'b25;
								}
							} else {
								v180 = v177;
								break 'b25;
							}
						}
					} else {
						v180 = 2685821657736338717u64;
						break 'b25;
					}
				}
				v183 = (((v76 & ((!0u32)))) as i64);
				v186 = (((v29.wrapping_add(((v76 as u64))) as u64)) as *const i32).read_unaligned();
				v190 = (v183.wrapping_add((((v186 as i64)).wrapping_mul((1i64 as i64)))) as u32);
				v192 = (v180.wrapping_shr(56u64 as u32) as u32);
				(v204, v205, v206, v207) = (v6, splat(v73 as u32), splat(v72 as u32), v12);
				'l34: loop {
					'b55: {
						v208 = any(&v204);
						if v208 {
							v217 = clt_r(v205, splat(v72 as u32));
							v218 = and_r(v204, v217);
							v219 = any(&v218);
							if v219 {
								'b70: {
									v222 = add_r(splat(v190 as u32), v205);
									v225 = ld_u8((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v218, v222), 1);
									v227 = ceq_r(v225, splat(v192 as u32));
									v228 = v227;
									v229 = and_r(v218, v228);
									v230 = any(&v229);
									if v230 {
										v233 = i7dfa653d3270fffb(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v229, a0, v205, v75);
										v235 = bsl_r(v229, ceq_r(v233, splat((0i64 as i32) as u32)), v227);
										v238 = v235;
										break 'b70;
									} else {
										v238 = v227;
										break 'b70;
									}
								}
								v239 = v238;
								v240 = and_r(v218, v239);
								v241 = bsl_r(v240, v205, v206);
								v242 = orr_r(v207, v240);
								v243 = bic_r(v218, v242);
								v244 = any(&v243);
								if v244 {
									v247 = bsl_r(v243, add_r(v205, splat(1u32 as u32)), v205);
									(v204, v205, v206, v207) = (v243, v247, v241, v242);
									continue 'l34;
								} else {
									v210 = v241;
									break 'b55;
								}
							} else {
								v210 = v206;
								break 'b55;
							}
						} else {
							v210 = v206;
							break 'b55;
						}
					}
					'b72: {
						v212 = clt_r(v210, splat(v72 as u32));
						v213 = and_r(v6, v212);
						v214 = any(&v213);
						if v214 {
							v250 = add_r(v210, splat(1u32 as u32));
							v251 = bsl_r(v213, v250, v210);
							(v260, v261) = (v213, v251);
							'l71: loop {
								'b84: {
									v262 = any(&v260);
									if v262 {
										v264 = clt_r(v261, splat(v72 as u32));
										v265 = v264;
										v266 = and_r(v260, v265);
										v267 = add_r(splat(v190 as u32), v261);
										v270 = ld_u8(base_on(&v266, 0u64.wrapping_add((v29 as u64))), ix_on(v266, v267), 1);
										v274 = and_r(v264, ceq_r(v270, splat(v192 as u32)));
										v275 = and_r(v260, v274);
										v276 = any(&v275);
										if v276 {
											v280 = bsl_r(v275, add_r(v261, splat(1u32 as u32)), v261);
											(v260, v261) = (v275, v280);
											continue 'l71;
										} else {
											(v283, v284) = (v213, v261);
											break 'b84;
										}
									} else {
										(v283, v284) = (v213, v261);
										break 'b84;
									}
								}
								'l84: loop {
									v285 = any(&v283);
									if v285 {
										'b89: {
											v287 = cgt_r(v284, v250);
											v288 = v287;
											v289 = and_r(v283, v288);
											v290 = any(&v289);
											if v290 {
												v294 = i7dfa653d3270fffb(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v289, a0, sub_r(v284, splat(1u32 as u32)), v75);
												v296 = bsl_r(v289, cne_r(v294, splat((0i64 as i32) as u32)), v287);
												v299 = v296;
												break 'b89;
											} else {
												v299 = v287;
												break 'b89;
											}
										}
										v300 = v299;
										v301 = and_r(v283, v300);
										v302 = any(&v301);
										if v302 {
											v305 = bsl_r(v301, sub_r(v284, splat(1u32 as u32)), v284);
											(v283, v284) = (v301, v305);
											continue 'l84;
										} else {
											v254 = v284;
											break 'b72;
										}
									} else {
										v254 = v284;
										break 'b72;
									}
								}
							}
						} else {
							v254 = v210;
							break 'b72;
						}
					}
					(((a0.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned((words1(v210)[last(&v6)] as u32));
					(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned((words1(v254)[last(&v6)] as u32));
					return ;
				}
			} else {
				(v308, v309, v310) = (v6, splat(v73 as u32), splat(v72 as u32));
				break 'b13;
			}
		} else {
			(v308, v309, v310) = (v6, splat(v73 as u32), splat(v72 as u32));
			break 'b13;
		}
	}
	'l13: loop {
		'b28: {
			v311 = any(&v308);
			if v311 {
				v314 = clt_r(v309, v310);
				v315 = and_r(v308, v314);
				v316 = any(&v315);
				if v316 {
					v320 = R(core::array::from_fn(|r| vshlq_u32(add_r(v309, v310).0[r], vdupq_n_s32(-1))));
					v322 = (((a0.wrapping_add(300u64) as u64)) as *const u32).read_unaligned();
					v323 = i7dfa653d3270fffb(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v315, a0, v320, v322);
					v325 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v323.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v326 = and_r(v315, v325);
					v327 = bic_r(v315, v325);
					v329 = bsl_r(v326, add_r(v320, splat(1u32 as u32)), v309);
					v330 = bsl_r(v327, v320, v310);
					(v308, v309, v310) = (v315, v329, v330);
					continue 'l13;
				} else {
					(v333, v334) = (v6, v309);
					break 'b28;
				}
			} else {
				(v333, v334) = (v6, v309);
				break 'b28;
			}
		}
		'l28: loop {
			'b46: {
				v335 = any(&v333);
				if v335 {
					'b56: {
						v342 = clt_r(v334, splat(v39 as u32));
						v343 = v342;
						v344 = and_r(v333, v343);
						v345 = any(&v344);
						if v345 {
							v349 = (((a0.wrapping_add(300u64) as u64)) as *const u32).read_unaligned();
							v350 = i7dfa653d3270fffb(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v344, a0, v334, v349);
							v352 = bsl_r(v344, ceq_r(v350, splat((0i64 as i32) as u32)), v342);
							v355 = v352;
							break 'b56;
						} else {
							v355 = v342;
							break 'b56;
						}
					}
					v356 = v355;
					v357 = and_r(v333, v356);
					v358 = any(&v357);
					if v358 {
						v361 = bsl_r(v357, add_r(v334, splat(1u32 as u32)), v334);
						(v333, v334) = (v357, v361);
						continue 'l28;
					} else {
						break 'b46;
					}
				} else {
					break 'b46;
				}
			}
			(((a0.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned((words1(v309)[last(&v6)] as u32));
			(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned((words1(v334)[last(&v6)] as u32));
			return ;
		}
	}
}

/// `wv_rfits`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic993af58393f62b5(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v7: R<1>;
	let mut v9: u32;
	let mut v19: bool;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v43: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v84: R<1>;
	let mut v87: R<2>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v99: R<2>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	'b4: {
		v2 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v9 = 0u32;
		v19 = false;
		v20 = (l64(a0)[first(&v2) & 15] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v2, v22);
		v24 = (l64(a2)[first(&v2) & 15] as u64);
		v26 = eq64(a2, splat64(v24 as u64));
		v27 = bic_r(v2, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			(v36, v37, v38, v39, v40, v41, v42) = (v2, splat(0u32 as u32), splat(v9 as u32), splat(v9 as u32), splat(if v19 { u32::MAX } else { 0 }), v7, splat(if v19 { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v43 = any(&v36);
					if v43 {
						v50 = add64(a0, splat64(176u64 as u64));
						v51 = lda_u64(v50, v36);
						v55 = lda_u32(add64(v51, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v36);
						v56 = bsl_r(v36, v55, v38);
						v58 = clt_r(v37, v56);
						v59 = and_r(v36, v58);
						v60 = any(&v59);
						if v60 {
							'b12: {
								v67 = bsl_r(v59, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v37)))), v39);
								v68 = lda_u64(v50, v59);
								v69 = cat_w(v67, R([vdupq_n_u32(0); 1]));
								v71 = lda_u32(add64(v68, v69), v59);
								v73 = ceq_r(v71, splat(3u32 as u32));
								v74 = and_r(v59, v73);
								v75 = bic_r(v59, v73);
								v76 = any(&v74);
								if v76 {
									v79 = i83065181902e7d68(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v74, a2, a3, v37);
									v80 = lda_u64(v50, v74);
									v84 = lda_u32(add64(v80, cat_w(add_r(v67, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v74);
									v87 = i83065181902e7d68(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v74, a2, a3, and_r(R(core::array::from_fn(|r| vshlq_u32(v84.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
									v89 = ne64(v79, v87);
									v90 = and_r(v74, v89);
									v91 = bsl_r(v90, splat(if false { u32::MAX } else { 0 }), v40);
									v92 = orr_r(v41, v90);
									(v95, v96) = (v91, v92);
									break 'b12;
								} else {
									(v95, v96) = (v40, v41);
									break 'b12;
								}
							}
							'b17: {
								v97 = any(&v75);
								if v97 {
									'b18: {
										v99 = lda_u64(v50, v75);
										v101 = lda_u32(add64(v99, v69), v75);
										v102 = ceq_r(v101, splat(2u32 as u32));
										v104 = orr_r(v102, ceq_r(v101, splat(4u32 as u32)));
										v107 = bsl_r(v75, orr_r(v104, ceq_r(v101, splat(5u32 as u32))), v42);
										v108 = v107;
										v109 = and_r(v75, v108);
										v110 = any(&v109);
										if v110 {
											v119 = i83065181902e7d68(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v109, a2, a3, v37);
											v120 = ief109e71d069fdfc(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v109, a0, v67);
											v122 = bsl_r(v109, ne64(v119, v120), v107);
											v125 = v122;
											break 'b18;
										} else {
											v125 = v107;
											break 'b18;
										}
									}
									v126 = v125;
									v127 = and_r(v75, v126);
									v128 = bsl_r(v127, splat(if false { u32::MAX } else { 0 }), v95);
									v129 = orr_r(v96, v127);
									(v113, v114, v115) = (v129, v128, v107);
									break 'b17;
								} else {
									(v113, v114, v115) = (v96, v95, v42);
									break 'b17;
								}
							}
							v116 = bic_r(v59, v113);
							v117 = any(&v116);
							if v117 {
								v132 = bsl_r(v116, add_r(v37, splat(1u32 as u32)), v37);
								(v36, v37, v38, v39, v40, v41, v42) = (v116, v132, v56, v67, v114, v113, v115);
								continue 'l3;
							} else {
								(v45, v46) = (v113, v114);
								break 'b9;
							}
						} else {
							(v45, v46) = (v41, v40);
							break 'b9;
						}
					} else {
						(v45, v46) = (v41, v40);
						break 'b9;
					}
				}
				v47 = bic_r(v2, v45);
				v48 = bsl_r(v47, splat(if true { u32::MAX } else { 0 }), v46);
				v34 = v48;
				break 'b4;
			}
		} else {
			v32 = i7190e26e27b2dd5a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v20, a1, v24, a3);
			v34 = v32;
			break 'b4;
		}
	}
	return v34;
}


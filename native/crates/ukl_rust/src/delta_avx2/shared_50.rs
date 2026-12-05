//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `own_bloom_hash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id387489bf2754175(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v15: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v24: R<1>;
	let mut v26: R<2>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v38: R<1>;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v34: R<2>;
	let mut v41: bool;
	let mut v36: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v43: R<2>;
	let mut v57: R<1>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v65: u32;
	'b4: {
		v2 = k;
		v15 = add_r(splat(64u32 as u32), mul_r(a2, splat(16u32 as u32)));
		v19 = lda_u32(add64(a1, cat_w(add_r(v15, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
		v20 = add_r(v15, splat(8u32 as u32));
		v24 = lda_u8(add64(a1, cat_w(add_r(v20, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
		v26 = id25332c0ef08b1f6(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v2, a0, a3, v24);
		v28 = cgt_r(v19, splat(1u32 as u32));
		v29 = and_r(v2, v28);
		v30 = any(&v29);
		if v30 {
			(v38, v39, v40) = (v29, 0u32, splat64(2611923443488327891u64 as u64));
			'l3: loop {
				'b9: {
					v41 = any(&v38);
					if v41 {
						v49 = clt_r(splat(v39 as u32), v19);
						v50 = and_r(v38, v49);
						v51 = any(&v50);
						if v51 {
							v57 = lda_u8(add64(a1, cat_w(add_r(v20, splat(v39 as u32)), R([vdupq_n_u32(0); 1]))), v50);
							v59 = id25332c0ef08b1f6(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v50, a0, a3, v57);
							v61 = i48104c4e96b69729(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v50, 0u64, 0u32, v40, v59);
							v62 = bsl_w(v50, v61, v40);
							if v51 {
								v65 = v39.wrapping_add(1u32);
								(v38, v39, v40) = (v50, v65, v62);
								continue 'l3;
							} else {
								v43 = v62;
								break 'b9;
							}
						} else {
							v43 = v40;
							break 'b9;
						}
					} else {
						v43 = v40;
						break 'b9;
					}
				}
				v44 = ibfbca435a49c6f0c(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v29, 0u64, 0u32, v43, 24301u64);
				v46 = bsl_w(v29, v44, v26);
				v34 = v46;
				break 'b4;
			}
		} else {
			v34 = v26;
			break 'b4;
		}
	}
	v36 = i9c29ab97f6da6034(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v2, 0u64, 0u32, v34);
	return v36;
}

/// `consolidate_enckeys_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id387a544170c31ad(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<1>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v13: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v24: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u32;
	let mut v38: u64;
	let mut v40: u64;
	let mut v44: u64;
	let mut v46: u32;
	let mut v57: u32;
	let mut v50: u64;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u32;
	let mut v55: u32;
	'b3: {
		v3 = k;
		v10 = (cx.fp as u64).wrapping_add(7424);
		v11 = (cx.fp as u64).wrapping_add(14080);
		ida5c69d67c6401e2(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, a1, a2, true);
		v13 = (cx.fp as u64).wrapping_add(51712);
		core::ptr::copy((v13 as u64) as *const u8, (v11 as u64) as *mut u8, 208);
		core::ptr::copy((v11 as u64) as *const u8, (v10 as u64) as *mut u8, 208);
		v16 = (cx.fp as u64).wrapping_add(20736);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v18);
		v20 = (cx.fp as u64).wrapping_add(7628);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v22 = (cx.fp as u64).wrapping_add(22784);
		iacf2a98d995d8097(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v19, v21);
		v24 = (cx.fp as u64).wrapping_add(35328);
		core::ptr::copy((v24 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
		core::ptr::copy((v22 as u64) as *const u8, (v16 as u64) as *mut u8, 64);
		v27 = (((v17 as u64)) as *const u32).read_unaligned();
		v28 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v27);
		v29 = (cx.fp as u64).wrapping_add(25088);
		v31 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v32 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v31);
		v33 = (cx.fp as u64).wrapping_add(32256);
		core::ptr::copy((v16 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
		v35 = (((v33 as u64)) as *const u64).read_unaligned();
		v37 = (((v35.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v38 = (cx.fp as u64).wrapping_add(28416);
		i5de16987410d3910(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v32, v10, v37);
		v40 = (cx.fp as u64).wrapping_add(57856);
		core::ptr::copy((v40 as u64) as *const u8, (v38 as u64) as *mut u8, 104);
		core::ptr::copy((v38 as u64) as *const u8, (v29 as u64) as *mut u8, 104);
		core::ptr::copy((v16 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
		v44 = (((v33 as u64)) as *const u64).read_unaligned();
		v46 = (((v44.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v46 != 0u32)) {
			v57 = 0u32;
			break 'b3;
		} else {
			v50 = (cx.fp as u64).wrapping_add(25164);
			v51 = (((v50 as u64)) as *const u32).read_unaligned();
			v52 = 2u32.wrapping_mul(v51);
			v53 = (cx.fp as u64).wrapping_add(25180);
			v54 = (((v53 as u64)) as *const u32).read_unaligned();
			v55 = v52.wrapping_mul(v54);
			v57 = v55;
			break 'b3;
		}
	}
	return v57;
}

/// `own_alive`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id3d4437db440b77e(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: bool;
	let mut v10: u32;
	let mut v11: u64;
	let mut v21: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v23: R<1>;
	let mut v25: R<1>;
	'b3: {
		v1 = k;
		v8 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v10 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v11 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((!v8)) {
			v21 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v15 = sub_r(a1, splat(v10 as u32));
			v16 = i1e6ecc623586b89d(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, v11, v15);
			v17 = v16;
			v18 = and_r(v1, v17);
			v19 = any(&v18);
			if v19 {
				v23 = i3273add54b1f5b3e(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v18, v11, v15);
				v25 = bsl_r(v18, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v23.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v16);
				v21 = v25;
				break 'b3;
			} else {
				v21 = v16;
				break 'b3;
			}
		}
	}
	return v21;
}

/// `square_map_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id452d5e211eea4f8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v73: u32;
	let mut v74: R<1>;
	let mut v79: u32;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: u32;
	let mut v87: bool;
	let mut v90: R<1>;
	let mut v102: R<1>;
	let mut v98: u32;
	let mut v100: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v103: R<1>;
	let mut v106: u32;
	let mut v107: u64;
	let mut v109: u32;
	let mut v110: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v119: u64;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v124: u64;
	let mut v125: R<2>;
	v10 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7936);
	v50 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(38400);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v10, a5, a3, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v59 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v10, a5, a3, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v69 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v70 = a4.wrapping_add(v69);
			v71 = a5.wrapping_add(v69);
			v73 = a27.wrapping_sub(v59).wrapping_mul(8u32);
			v74 = add_r(splat(v73 as u32), a28);
			v79 = (((v70.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v80 = cge_r(v74, splat(v79 as u32));
			v81 = v80;
			v82 = bic_r(v10, v81);
			v83 = any(&v82);
			if v83 {
				'b8: {
					v86 = (((v71.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v87 = (v86 != 0u32);
					if v87 {
						v102 = splat(if v87 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v98 = (((v71.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v100 = bsl_r(v82, splat(if ((v98 != 0u32)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
						v102 = v100;
						break 'b8;
					}
				}
				v103 = bsl_r(v82, v102, v80);
				v90 = v103;
				break 'b7;
			} else {
				v90 = v80;
				break 'b7;
			}
		}
		v91 = v90;
		v92 = and_r(v10, v91);
		v93 = bic_r(v10, v92);
		v94 = any(&v93);
		if v94 {
			v106 = (((v63.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v107 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v93, v49, v106);
			v109 = (((v63.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v110 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v93, v49, v109);
			v112 = (((v107.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v113 = v110.wrapping_add(320u64);
			(((v113 as u64)) as *mut u64).write_unaligned(16u64.wrapping_add(8u64.wrapping_mul(v112)));
			(((v110.wrapping_add(328u64) as u64)) as *mut u64).write_unaligned(v112);
			v119 = v107.wrapping_add(336u64);
			v121 = mul64(cat_w(v74, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
			v123 = ld_u64((0u64.wrapping_add((v119 as u64))) as *const u8, ix_on(v93, v74), 8);
			v124 = v110.wrapping_add(336u64);
			v125 = add64(splat64(v124 as u64), v121);
			{ let i = words1(v74); stj_u64(v93, mul64(mul64(v123, v123), v123), |j| ((0u64.wrapping_add((v124 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			return ;
		} else {
			return ;
		}
	}
}

/// `k0_pass_place`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5289af30d800808(cx: Cx) {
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
	ie884cf2c7a4a34e3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_live`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id55381279804ec3f(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v34: R<1>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v47: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v118: R<2>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v140: R<2>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v154: R<2>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v159: R<1>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	'b5: {
		v2 = k;
		v23 = cle_r(a1, splat(1u32 as u32));
		v24 = and_r(v2, v23);
		v25 = bic_r(v2, v24);
		v26 = any(&v25);
		if v26 {
			'b8: {
				v29 = ceq_r(a1, splat(2u32 as u32));
				v30 = and_r(v25, v29);
				v31 = any(&v30);
				if v31 {
					'b9: {
						v37 = lda_u64(add64(a0, splat64(24u64 as u64)), v30);
						v38 = add64(a0, splat64(8u64 as u64));
						v39 = lda_u64(v38, v30);
						v40 = add64(a0, splat64(32u64 as u64));
						v41 = lda_u64(v38, v30);
						v42 = i070790afb4fd0ab8(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v30, v39, v40, v41, a2);
						v47 = lda_u32(add64(v37, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v42)), R([vdupq_n_u32(0); 1]))), v30);
						v51 = cne_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v47, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(0u32 as u32));
						v52 = v51;
						v53 = and_r(v30, v52);
						v54 = any(&v53);
						if v54 {
							v62 = lda_u64(v38, v53);
							v63 = lda_u64(v38, v53);
							v64 = ib3e9b24d53af343b(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v53, v62, v40, v63, a2);
							v66 = ceq_r(v64, splat(4294967295u32 as u32));
							v67 = bic_r(v53, v66);
							v70 = bsl_r(v53, cne_r(bsl_r(v67, v64, splat(4294967295u32 as u32)), splat(4294967295u32 as u32)), v51);
							v73 = v70;
							break 'b9;
						} else {
							v73 = v51;
							break 'b9;
						}
					}
					v74 = bsl_r(v30, v73, splat(if true { u32::MAX } else { 0 }));
					v75 = orr_r(v24, v30);
					(v57, v58) = (v75, v74);
					break 'b8;
				} else {
					(v57, v58) = (v24, splat(if true { u32::MAX } else { 0 }));
					break 'b8;
				}
			}
			v59 = bic_r(v25, v57);
			v60 = any(&v59);
			if v60 {
				'b16: {
					v78 = ceq_r(a1, splat(3u32 as u32));
					v79 = and_r(v59, v78);
					v80 = any(&v79);
					if v80 {
						'b17: {
							v83 = i693caf8ca09f42cc(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v79, a0, a2);
							v84 = v83;
							v85 = and_r(v79, v84);
							v86 = any(&v85);
							if v86 {
								v94 = add64(a0, splat64(8u64 as u64));
								v95 = lda_u64(v94, v85);
								v96 = add64(a0, splat64(32u64 as u64));
								v97 = lda_u64(v94, v85);
								v98 = ib3e9b24d53af343b(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v85, v95, v96, v97, a2);
								v100 = ceq_r(v98, splat(4294967295u32 as u32));
								v101 = bic_r(v85, v100);
								v104 = bsl_r(v85, cne_r(bsl_r(v101, v98, splat(4294967295u32 as u32)), splat(4294967295u32 as u32)), v83);
								v107 = v104;
								break 'b17;
							} else {
								v107 = v83;
								break 'b17;
							}
						}
						v108 = bsl_r(v79, v107, v58);
						v109 = orr_r(v57, v79);
						(v89, v90) = (v109, v108);
						break 'b16;
					} else {
						(v89, v90) = (v57, v58);
						break 'b16;
					}
				}
				v91 = bic_r(v59, v89);
				v92 = any(&v91);
				if v92 {
					'b22: {
						v112 = ceq_r(a1, splat(4u32 as u32));
						v113 = and_r(v91, v112);
						v114 = any(&v113);
						if v114 {
							v118 = lda_u64(add64(a0, splat64(16u64 as u64)), v113);
							v123 = lda_u32(add64(v118, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v113);
							v125 = bsl_r(v113, cne_r(v123, splat(0u32 as u32)), v90);
							v126 = orr_r(v89, v113);
							(v129, v130) = (v126, v125);
							break 'b22;
						} else {
							(v129, v130) = (v89, v90);
							break 'b22;
						}
					}
					v131 = bic_r(v91, v129);
					v132 = any(&v131);
					if v132 {
						'b29: {
							v135 = ceq_r(a1, splat(5u32 as u32));
							v136 = and_r(v131, v135);
							v137 = any(&v136);
							if v137 {
								'b30: {
									v140 = fla((cx.fp as u64).wrapping_add(768), 8);
									{ let i = words1(iota(0)); stj_u64(v136, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(768)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
									v142 = i7eacab85adb90ea3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v136, a0, a2, v140);
									v143 = v142;
									v144 = bic_r(v136, v143);
									v145 = any(&v144);
									if v145 {
										v154 = fla((cx.fp as u64).wrapping_add(1024), 24);
										v155 = i6e2ca03b8cb9a339(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v144, a0, a2, v154);
										v156 = bsl_r(v144, v155, v142);
										v159 = v156;
										break 'b30;
									} else {
										v159 = v142;
										break 'b30;
									}
								}
								v160 = bsl_r(v136, v159, v130);
								v161 = orr_r(v129, v136);
								(v148, v149) = (v161, v160);
								break 'b29;
							} else {
								(v148, v149) = (v129, v130);
								break 'b29;
							}
						}
						v150 = bic_r(v131, v148);
						v152 = bsl_r(v150, ceq_r(a2, splat(0u32 as u32)), v149);
						v34 = v152;
						break 'b5;
					} else {
						v34 = v130;
						break 'b5;
					}
				} else {
					v34 = v90;
					break 'b5;
				}
			} else {
				v34 = v58;
				break 'b5;
			}
		} else {
			v34 = splat(if true { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v34;
}

/// `wave_semi_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id556b4eebad68e7f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v12: R<1>;
	let mut v57: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v61: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v67: u32;
	let mut v71: u32;
	let mut v75: u64;
	let mut v78: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v89: R<1>;
	let mut v94: u32;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v105: R<1>;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v118: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v137: u32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v142: R<1>;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v160: u32;
	let mut v167: u32;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v177: bool;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v200: u32;
	let mut v188: R<1>;
	let mut v192: R<1>;
	let mut v194: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v211: u32;
	let mut v206: u32;
	let mut v207: u64;
	let mut v209: u32;
	let mut v196: u32;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v216: u32;
	let mut v217: u32;
	let mut v222: u64;
	let mut v223: bool;
	let mut v232: u64;
	let mut v233: bool;
	let mut v240: u32;
	let mut v241: u64;
	let mut v242: u32;
	let mut v243: u64;
	let mut v245: u32;
	let mut v246: u64;
	let mut v249: R<1>;
	let mut v250: u32;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: bool;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v264: u64;
	let mut v265: u32;
	let mut v272: u32;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v282: bool;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v327: u64;
	let mut v328: R<2>;
	let mut v329: u64;
	let mut v290: u32;
	let mut v296: u64;
	let mut v301: R<1>;
	let mut v303: u32;
	let mut v309: u64;
	let mut v314: R<1>;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v316: u32;
	v12 = k;
	v57 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v59 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3 as u64)) as *const u32).read_unaligned();
	v61 = (cx.fp as u64).wrapping_add(7936);
	v62 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v64 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v64 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	core::ptr::copy((v62 as u64) as *const u8, (v61 as u64) as *mut u8, 176);
	v67 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a5, a3, a27);
	if ((v67 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v71 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a5, a3, v67);
			v75 = a1.wrapping_add((((v67.wrapping_mul(v57) as u64)).wrapping_mul(4u64)));
			v78 = a2.wrapping_add(((v67.wrapping_mul(v59) as u64)));
			v84 = ((v67.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v85 = a4.wrapping_add(v84);
			v86 = a5.wrapping_add(v84);
			v89 = add_r(splat(a27.wrapping_sub(v71).wrapping_mul(8u32) as u32), a28);
			v94 = (((v85.wrapping_add((((0u32.wrapping_add(v60) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v95 = cge_r(v89, splat(v94 as u32));
			v96 = v95;
			v97 = bic_r(v12, v96);
			v98 = any(&v97);
			if v98 {
				'b8: {
					v101 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v102 = (v101 != 0u32);
					if v102 {
						v117 = splat(if v102 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v113 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v115 = bsl_r(v97, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
						v117 = v115;
						break 'b8;
					}
				}
				v118 = bsl_r(v97, v117, v95);
				v105 = v118;
				break 'b7;
			} else {
				v105 = v95;
				break 'b7;
			}
		}
		v106 = v105;
		v107 = and_r(v12, v106);
		v108 = bic_r(v12, v107);
		v109 = any(&v108);
		if v109 {
			v121 = cne_r(v89, splat(0u32 as u32));
			v122 = and_r(v108, v121);
			v123 = orr_r(v107, v122);
			v124 = bic_r(v108, v123);
			v125 = any(&v124);
			if v125 {
				v129 = (((v75.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v130 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v124, v61, v129);
				v132 = (((v75.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v133 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v124, v61, v132);
				v135 = (((v133.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v137 = (((v130.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
				v138 = 4u32.wrapping_add(v137);
				v139 = (((v78 as u64)) as *const u32).read_unaligned();
				(v142, v143, v144, v145, v146) = (v124, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v147 = any(&v142);
						if v147 {
							v154 = splat(if ((v143 < v135)) { u32::MAX } else { 0 });
							v155 = and_r(v142, v154);
							v156 = any(&v155);
							if v156 {
								'b25: {
									v160 = (((v133.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v167 = (((v133.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v160.wrapping_mul(v143).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
									v170 = splat(if ((v167.wrapping_shr(28u32 as u32) != 3u32)) { u32::MAX } else { 0 });
									v171 = and_r(v155, v170);
									v172 = bic_r(v155, v171);
									v173 = bic_r(v172, v123);
									v174 = any(&v173);
									if v174 {
										v177 = ibca6ea9c43aae223(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v173, v130, v133, v143, v139);
										if v177 {
											v188 = bsl_r(v173, add_r(v144, splat(((v167 & 268435455u32)) as u32)), v144);
											(v180, v181, v182) = (v188, v145, v146);
											break 'b25;
										} else {
											v192 = bsl_r(v173, add_r(v145, splat(((v167 & 268435455u32)) as u32)), v145);
											v194 = bsl_r(v173, add_r(v146, splat(1u32 as u32)), v146);
											(v180, v181, v182) = (v144, v192, v194);
											break 'b25;
										}
									} else {
										(v180, v181, v182) = (v144, v145, v146);
										break 'b25;
									}
								}
								v183 = bic_r(v155, v123);
								v184 = any(&v183);
								if v184 {
									v196 = v143.wrapping_add(1u32);
									(v142, v143, v144, v145, v146) = (v183, v196, v180, v181, v182);
									continue 'l13;
								} else {
									(v149, v150, v151) = (v181, v180, v182);
									break 'b18;
								}
							} else {
								(v149, v150, v151) = (v145, v144, v146);
								break 'b18;
							}
						} else {
							(v149, v150, v151) = (v145, v144, v146);
							break 'b18;
						}
					}
					if v125 {
						'b30: {
							v200 = (((v78.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							if ((v200 != 0u32)) {
								v211 = 0u32;
								break 'b30;
							} else {
								v206 = (((v75.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v207 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v124, v61, v206);
								v209 = (((v207.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v211 = v209;
								break 'b30;
							}
						}
						v212 = v75.wrapping_add(28u64);
						v213 = (((v212 as u64)) as *const u32).read_unaligned();
						v214 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v124, v61, v213);
						v216 = (((v214.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v217 = 4u32.wrapping_mul(v138);
						v222 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v217 as u32), add_r(splat(v211 as u32), v149))), R([vdupq_n_u32(0); 1])))[first(&v124) & 7] as u64);
						v223 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v124, v86, 4u32, v222);
						if ((!v223)) {
							return ;
						} else {
							if v125 {
								v232 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v217 as u32), add_r(splat(v216 as u32), v150))), R([vdupq_n_u32(0); 1])))[first(&v124) & 7] as u64);
								v233 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v124, v86, 7u32, v232);
								if ((!v233)) {
									return ;
								} else {
									if v125 {
										v240 = (((v75.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
										v241 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v124, v61, v240);
										v242 = (((v212 as u64)) as *const u32).read_unaligned();
										v243 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v124, v61, v242);
										v245 = (((v75.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
										v246 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v124, v61, v245);
										(v249, v250, v251, v252) = (v124, 0u32, splat(v216 as u32), splat(v211 as u32));
										'l39: loop {
											'b44: {
												v253 = any(&v249);
												if v253 {
													v259 = splat(if ((v250 < v135)) { u32::MAX } else { 0 });
													v260 = and_r(v249, v259);
													v261 = any(&v260);
													if v261 {
														'b51: {
															v264 = v133.wrapping_add(324u64);
															v265 = (((v264 as u64)) as *const u32).read_unaligned();
															v272 = (((v133.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v265.wrapping_mul(v250).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
															v275 = splat(if ((v272.wrapping_shr(28u32 as u32) != 3u32)) { u32::MAX } else { 0 });
															v276 = and_r(v260, v275);
															v277 = bic_r(v260, v276);
															v278 = bic_r(v277, v123);
															v279 = any(&v278);
															if v279 {
																v282 = ibca6ea9c43aae223(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v278, v130, v133, v250, v139);
																if v282 {
																	v290 = (((v264 as u64)) as *const u32).read_unaligned();
																	v296 = v133.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v290.wrapping_mul(v250).wrapping_add(3u32))) as u64)));
																	(((v296 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(805306368u32 as u32), v251))[last(&v278)] as u32));
																	v301 = bsl_r(v278, add_r(v251, splat(((v272 & 268435455u32)) as u32)), v251);
																	(v285, v286) = (v301, v252);
																	break 'b51;
																} else {
																	v303 = (((v264 as u64)) as *const u32).read_unaligned();
																	v309 = v133.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v303.wrapping_mul(v250).wrapping_add(3u32))) as u64)));
																	(((v309 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(805306368u32 as u32), v252))[last(&v278)] as u32));
																	v314 = bsl_r(v278, add_r(v252, splat(((v272 & 268435455u32)) as u32)), v252);
																	(v285, v286) = (v251, v314);
																	break 'b51;
																}
															} else {
																(v285, v286) = (v251, v252);
																break 'b51;
															}
														}
														v287 = bic_r(v260, v123);
														v288 = any(&v287);
														if v288 {
															v316 = v250.wrapping_add(1u32);
															(v249, v250, v251, v252) = (v287, v316, v285, v286);
															continue 'l39;
														} else {
															(v255, v256) = (v286, v285);
															break 'b44;
														}
													} else {
														(v255, v256) = (v252, v251);
														break 'b44;
													}
												} else {
													(v255, v256) = (v252, v251);
													break 'b44;
												}
											}
											if v125 {
												(((v241.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v255)[last(&v124)] as u32));
												(((v241.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v138);
												(((v243.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v256)[last(&v124)] as u32));
												(((v243.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v138);
												v327 = v246.wrapping_add(336u64);
												v328 = cat_w(v151, R([vdupq_n_u32(0); 1]));
												v329 = (((v327 as u64)) as *const u64).read_unaligned();
												(((v327 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v329 as u64), v328))[last(&v124)] as u64));
												return ;
											} else {
												return ;
											}
										}
									} else {
										return ;
									}
								}
							} else {
								return ;
							}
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

/// `extra_col`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id55fd9ea7bfa53bd(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v8: u32;
	let mut v12: u64;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v17: u32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v22: u32;
	let mut v25: u32;
	let mut v26: bool;
	let mut v31: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v49: u8;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v56: u32;
	let mut v59: u32;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v12 = a0.wrapping_add(24u64);
		v13 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v13)) {
			(v16, v17, v18, v19, v20) = (v1, 0u32, a1, splat(v8 as u32), v5);
			'l3: loop {
				'b7: {
					v22 = 64u32.wrapping_add(v17.wrapping_mul(16u32));
					v25 = (((base_on(&v16, (a0.wrapping_add(((v22 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v26 = (v25 == 32u32);
					if v26 {
						v37 = bsl_r(v16, sub_r(v18, splat(1u32 as u32)), v18);
						v39 = bsl_r(v16, ceq_r(v18, splat(0u32 as u32)), splat(if v26 { u32::MAX } else { 0 }));
						(v42, v43) = (v39, v37);
						break 'b7;
					} else {
						(v42, v43) = (splat(if v26 { u32::MAX } else { 0 }), v18);
						break 'b7;
					}
				}
				v44 = v42;
				v45 = and_r(v16, v44);
				v49 = (((base_on(&v45, (a0.wrapping_add(((v22.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u8).read_unaligned();
				v51 = bsl_r(v45, splat(((v49 as u32)) as u32), v19);
				v52 = orr_r(v20, v45);
				v53 = bic_r(v16, v52);
				v54 = any(&v53);
				if v54 {
					v56 = v17.wrapping_add(1u32);
					if v54 {
						v59 = (((v12 as u64)) as *const u32).read_unaligned();
						if ((v56 < v59)) {
							(v16, v17, v18, v19, v20) = (v53, v56, v43, v51, v52);
							continue 'l3;
						} else {
							(v28, v29, v30) = (v52, v43, v51);
							break 'b4;
						}
					} else {
						(v28, v29, v30) = (v52, v43, v51);
						break 'b4;
					}
				} else {
					(v28, v29, v30) = (v52, v43, v51);
					break 'b4;
				}
			}
		} else {
			(v28, v29, v30) = (v5, a1, splat(v8 as u32));
			break 'b4;
		}
	}
	v31 = bic_r(v1, v28);
	return bsl_r(v31, v29, v30);
}

/// `merge_sort_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id577550114046d75(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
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
	let mut v76: R<1>;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v104: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(55296);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, v54);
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
			v107 = fla((cx.fp as u64).wrapping_add(19968), 208);
			v108 = fla((cx.fp as u64).wrapping_add(26624), 208);
			i3fbec4cf582b17d6(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v48, v62, v65, false);
			v110 = fla((cx.fp as u64).wrapping_add(57856), 208);
			cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(57856), &v95, 208);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26624), &v95, 208);
			v113 = fla((cx.fp as u64).wrapping_add(33280), 64);
			v114 = v62.wrapping_add(4u64);
			v115 = (((v114 as u64)) as *const u32).read_unaligned();
			v116 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v48, v115);
			v117 = fla((cx.fp as u64).wrapping_add(20172), 208);
			v118 = ld_u32(((cx.fp as u64).wrapping_add(20172)) as *const u8, iota(0), 208);
			v119 = fla((cx.fp as u64).wrapping_add(35328), 64);
			i509a421c3f9c10dd(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v116, v118);
			v121 = fla((cx.fp as u64).wrapping_add(41472), 64);
			cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(41472), &v95, 64);
			cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v95, 64);
			v124 = (((v114 as u64)) as *const u32).read_unaligned();
			v125 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v48, v124);
			v126 = ld_u64(((cx.fp as u64).wrapping_add(33280)) as *const u8, iota(0), 64);
			v127 = fla((cx.fp as u64).wrapping_add(33296), 64);
			v128 = ld_u32(((cx.fp as u64).wrapping_add(33296)) as *const u8, iota(0), 64);
			v129 = ld_u32(((cx.fp as u64).wrapping_add(20172)) as *const u8, iota(0), 208);
			v130 = i8ebf5d86643a8a41(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v107, v129, v76);
			sta_u32(add64(v126, cat_w(add_r(v128, mul_r(splat(4u32 as u32), v130)), R([vdupq_n_u32(0); 1]))), v95, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `wv_given`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id580af316a4c1e5b(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v53: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v96: R<2>;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v126: R<1>;
	let mut v130: R<1>;
	let mut v131: u32;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v141: R<2>;
	let mut v145: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v155: R<1>;
	let mut v156: R<2>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v173: R<1>;
	let mut v176: R<2>;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v189: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v213: R<1>;
	let mut v219: R<1>;
	let mut v222: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v228: u32;
	'b3: {
		v4 = k;
		v26 = add64(a0, splat64(184u64 as u64));
		v27 = lda_u64(v26, v4);
		v28 = add64(a0, splat64(176u64 as u64));
		v29 = lda_u64(v28, v4);
		v33 = lda_u32(add64(v29, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v4);
		v34 = i48f87df6c69c9240(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v4, v27, v33);
		v35 = ceq_r(v34, splat(4294967295u32 as u32));
		v36 = v35;
		v37 = bic_r(v4, v36);
		v38 = any(&v37);
		if v38 {
			v40 = add64(a0, splat64(192u64 as u64));
			v41 = lda_u64(v40, v37);
			v42 = lda_u64(v40, v37);
			v44 = lda_u32(add64(a0, splat64(200u64 as u64)), v37);
			v46 = lda_u32(add64(v42, splat64(324u64 as u64)), v37);
			v53 = lda_u32(add64(v41, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v46, v44), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v37);
			v60 = lda_u32(add64(a1, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v53), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v37);
			v62 = bsl_r(v37, cne_r(v60, v34), v35);
			v65 = v62;
			break 'b3;
		} else {
			v65 = v35;
			break 'b3;
		}
	}
	'b6: {
		v66 = v65;
		v67 = bic_r(v4, v66);
		v68 = any(&v67);
		if v68 {
			v70 = add64(a0, splat64(208u64 as u64));
			v71 = add64(a0, splat64(192u64 as u64));
			v72 = lda_u64(v71, v67);
			v73 = lda_u64(v71, v67);
			v75 = lda_u32(add64(a0, splat64(200u64 as u64)), v67);
			v77 = lda_u32(add64(v73, splat64(324u64 as u64)), v67);
			v84 = lda_u32(add64(v72, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v77, v75), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v67);
			v85 = i098006360dbcb82c(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v67, v70, v84);
			v87 = bsl_r(v67, ceq_r(v85, R([vdupq_n_u32(0); 1])), v65);
			v90 = v87;
			break 'b6;
		} else {
			v90 = v65;
			break 'b6;
		}
	}
	'b11: {
		v91 = v90;
		v92 = and_r(v4, v91);
		v93 = bic_r(v4, v92);
		v94 = any(&v93);
		if v94 {
			v96 = lda_u64(v26, v93);
			v103 = lda_u32(add64(v96, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v34), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v93);
			v104 = add64(a0, splat64(192u64 as u64));
			v105 = lda_u64(v104, v93);
			v106 = lda_u64(v104, v93);
			v108 = lda_u32(add64(a0, splat64(200u64 as u64)), v93);
			v110 = lda_u32(add64(v106, splat64(324u64 as u64)), v93);
			v117 = lda_u32(add64(v105, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v110, v108), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v93);
			v119 = ceq_r(v103, splat(4294967295u32 as u32));
			v120 = and_r(v93, v119);
			v121 = orr_r(v92, v120);
			v122 = bic_r(v93, v121);
			v123 = any(&v122);
			if v123 {
				(v130, v131, v132, v133) = (v122, 0u32, splat(if false { u32::MAX } else { 0 }), v121);
				'l12: loop {
					'b17: {
						v134 = any(&v130);
						if v134 {
							v141 = lda_u64(v28, v130);
							v145 = lda_u32(add64(v141, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v130);
							v147 = clt_r(splat(v131 as u32), v145);
							v148 = and_r(v130, v147);
							v149 = any(&v148);
							if v149 {
								'b20: {
									v155 = add_r(a2, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v131))) as u32));
									v156 = lda_u64(v28, v148);
									v159 = lda_u32(add64(v156, cat_w(v155, R([vdupq_n_u32(0); 1]))), v148);
									v160 = ceq_r(v159, splat(3u32 as u32));
									v161 = v160;
									v162 = and_r(v148, v161);
									v163 = any(&v162);
									if v163 {
										v166 = lda_u64(v26, v162);
										v167 = i893ac5035749d69c(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v162, a0, v166, v34, v103, v117, splat(v131 as u32));
										v168 = lda_u64(v26, v162);
										v169 = lda_u64(v28, v162);
										v173 = lda_u32(add64(v169, cat_w(add_r(v155, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v162);
										v176 = i893ac5035749d69c(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v162, a0, v168, v34, v103, v117, and_r(R(core::array::from_fn(|r| vshlq_u32(v173.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
										v178 = bsl_r(v162, ne64(v167, v176), v160);
										v181 = v178;
										break 'b20;
									} else {
										v181 = v160;
										break 'b20;
									}
								}
								'b25: {
									v182 = v181;
									v183 = and_r(v148, v182);
									v184 = bsl_r(v183, splat(if false { u32::MAX } else { 0 }), v132);
									v185 = orr_r(v133, v183);
									v186 = bic_r(v148, v185);
									v187 = any(&v186);
									if v187 {
										'b26: {
											v189 = ceq_r(v159, splat(4u32 as u32));
											v191 = orr_r(v189, ceq_r(v159, splat(5u32 as u32)));
											v192 = v191;
											v193 = and_r(v186, v192);
											v194 = any(&v193);
											if v194 {
												v202 = lda_u64(v26, v193);
												v203 = i893ac5035749d69c(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v193, a0, v202, v34, v103, v117, splat(v131 as u32));
												v204 = lda_u64(v28, v193);
												v208 = lda_u32(add64(v204, cat_w(add_r(v155, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v193);
												v209 = cat_w(v208, R([vdupq_n_u32(0); 1]));
												v213 = lda_u32(add64(v204, cat_w(add_r(v155, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v193);
												v219 = bsl_r(v193, ne64(v203, orr_r(v209, shl64(cat_w(v213, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64))), v191);
												v222 = v219;
												break 'b26;
											} else {
												v222 = v191;
												break 'b26;
											}
										}
										v223 = v222;
										v224 = and_r(v186, v223);
										v225 = bsl_r(v224, splat(if false { u32::MAX } else { 0 }), v184);
										v226 = orr_r(v185, v224);
										(v197, v198) = (v226, v225);
										break 'b25;
									} else {
										(v197, v198) = (v185, v184);
										break 'b25;
									}
								}
								v199 = bic_r(v148, v197);
								v200 = any(&v199);
								if v200 {
									v228 = v131.wrapping_add(1u32);
									(v130, v131, v132, v133) = (v199, v228, v198, v197);
									continue 'l12;
								} else {
									(v136, v137) = (v197, v198);
									break 'b17;
								}
							} else {
								(v136, v137) = (v133, v132);
								break 'b17;
							}
						} else {
							(v136, v137) = (v133, v132);
							break 'b17;
						}
					}
					v138 = bic_r(v122, v136);
					v139 = bsl_r(v138, splat(if true { u32::MAX } else { 0 }), v137);
					v126 = v139;
					break 'b11;
				}
			} else {
				v126 = splat(if false { u32::MAX } else { 0 });
				break 'b11;
			}
		} else {
			v126 = splat(if false { u32::MAX } else { 0 });
			break 'b11;
		}
	}
	return v126;
}

/// `delta_runs_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id59d64ae54d79e40(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64) -> u64 {
	let mut v6: R<1>;
	let mut v16: u64;
	let mut v17: bool;
	let mut v19: u64;
	let mut v20: u32;
	let mut v28: u64;
	let mut v24: u8;
	let mut v29: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v45: u32;
	let mut v62: u64;
	let mut v66: u64;
	let mut v51: u64;
	let mut v52: bool;
	let mut v63: u64;
	let mut v64: bool;
	let mut v67: u64;
	let mut v75: u64;
	let mut v54: u32;
	let mut v84: u32;
	let mut v85: u64;
	let mut v88: u64;
	let mut v86: bool;
	let mut v99: u64;
	let mut v102: u64;
	let mut v103: bool;
	let mut v105: u32;
	'b4: {
		v6 = k;
		v16 = 1095u64.checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		v17 = (0u32 < a1);
		if v17 {
			(v19, v20) = (v16, 0u32);
			'l3: loop {
				'b9: {
					v24 = (((a0.wrapping_add(((376u32.wrapping_add(v20) as u64))) as u64)) as *const u8).read_unaligned();
					if ((((v24 as u32)) == 1u32)) {
						v45 = 8u32;
						break 'b9;
					} else {
						v45 = 4u32;
						break 'b9;
					}
				}
				v51 = v19.wrapping_add((((v45 as u64)).wrapping_mul(a2))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
				v52 = any(&v6);
				if v52 {
					v54 = v20.wrapping_add(1u32);
					if v52 {
						if ((v54 < a1)) {
							(v19, v20) = (v51, v54);
							continue 'l3;
						} else {
							v28 = v51;
							break 'b4;
						}
					} else {
						v28 = v51;
						break 'b4;
					}
				} else {
					v28 = v51;
					break 'b4;
				}
			}
		} else {
			v28 = v16;
			break 'b4;
		}
	}
	'b11: {
		v29 = 4u64.wrapping_mul(a2);
		v37 = v28.wrapping_add(v29).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v29).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		v38 = 2u64.wrapping_mul(a2);
		if ((16u64 < v38)) {
			v62 = 16u64;
			'l10: loop {
				v63 = v62.wrapping_mul(2u64);
				v64 = any(&v6);
				if v64 {
					if ((v63 < v38)) {
						v62 = v63;
						continue 'l10;
					} else {
						v66 = v63;
						break 'b11;
					}
				} else {
					v66 = v63;
					break 'b11;
				}
			}
		} else {
			v66 = 16u64;
			break 'b11;
		}
	}
	'b23: {
		v67 = 4u64.wrapping_mul(v66);
		v75 = v37.wrapping_add(v67).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v67).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		if v17 {
			(v84, v85) = (0u32, v75);
			'l22: loop {
				'b28: {
					v86 = if2aa2b305fc1644e(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v6, a0, v84);
					if v86 {
						v99 = v85.wrapping_add(v67).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v29).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
						v102 = v99;
						break 'b28;
					} else {
						v102 = v85;
						break 'b28;
					}
				}
				v103 = any(&v6);
				if v103 {
					v105 = v84.wrapping_add(1u32);
					if v103 {
						if ((v105 < a1)) {
							(v84, v85) = (v105, v102);
							continue 'l22;
						} else {
							v88 = v102;
							break 'b23;
						}
					} else {
						v88 = v102;
						break 'b23;
					}
				} else {
					v88 = v102;
					break 'b23;
				}
			}
		} else {
			v88 = v75;
			break 'b23;
		}
	}
	return v88;
}

/// `uglycl_gate_run_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5d5c91cae1bf5b3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v36: R<1>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v85: R<1>;
	let mut v90: u32;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v116: u32;
	let mut v118: u32;
	let mut v120: u32;
	let mut v122: u32;
	let mut v141: R<1>;
	let mut v128: u32;
	let mut v130: u32;
	let mut v135: u32;
	let mut v136: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: bool;
	let mut v148: bool;
	let mut v383: u64;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v289: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v218: bool;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v233: R<1>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v240: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v319: R<2>;
	let mut v323: R<2>;
	let mut v324: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v317: bool;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v332: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: bool;
	let mut v271: R<2>;
	let mut v274: R<2>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v278: R<1>;
	let mut v281: R<1>;
	let mut v285: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: bool;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v359: R<1>;
	let mut v360: R<2>;
	let mut v364: R<2>;
	let mut v365: R<1>;
	let mut v369: R<1>;
	let mut v370: u32;
	let mut v371: u32;
	let mut v372: u32;
	let mut v373: u32;
	let mut v355: R<1>;
	let mut v356: R<1>;
	v5 = k;
	v36 = R([vdupq_n_u32(0); 1]);
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (cx.fp as u64).wrapping_add(7936);
	v58 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v60 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v5, a5, a3, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v5, a5, a3, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v85 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v90 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v91 = cge_r(v85, splat(v90 as u32));
			v92 = v91;
			v93 = bic_r(v5, v92);
			v94 = any(&v93);
			if v94 {
				'b8: {
					v97 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v98 = (v97 != 0u32);
					if v98 {
						v113 = splat(if v98 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v111 = bsl_r(v93, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
						v113 = v111;
						break 'b8;
					}
				}
				v114 = bsl_r(v93, v113, v91);
				v101 = v114;
				break 'b7;
			} else {
				v101 = v91;
				break 'b7;
			}
		}
		v102 = v101;
		v103 = and_r(v5, v102);
		v104 = bic_r(v5, v103);
		v105 = any(&v104);
		if v105 {
			'b13: {
				v116 = (((v74 as u64)) as *const u32).read_unaligned();
				v118 = (((v74.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v120 = 320u32.wrapping_add(4u32.wrapping_mul(v116));
				v122 = (((v82.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				if ((v120 > v122)) {
					v141 = splat(4u32 as u32);
					break 'b13;
				} else {
					v128 = 320u32.wrapping_add(4u32.wrapping_mul(v118));
					v130 = (((v82.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					if ((v128 > v130)) {
						v141 = splat(4u32 as u32);
						break 'b13;
					} else {
						v135 = (((v71.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v136 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v104, v57, v135);
						v138 = (((v71.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v139 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v104, v57, v138);
						(v143, v144, v145, v146, v147) = (v104, splat(0u32 as u32), splat(0u32 as u32), v36, splat(0u32 as u32));
						'l18: loop {
							v148 = any(&v143);
							if v148 {
								v151 = clt_r(v144, splat(v116 as u32));
								v152 = and_r(v143, v151);
								v153 = any(&v152);
								if v153 {
									'b29: {
										v157 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v144));
										v160 = ld_u32((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v152, v157), 1);
										v161 = ceq_r(v160, splat(1u32 as u32));
										v162 = ceq_r(v160, splat(2u32 as u32));
										v163 = orr_r(v161, v162);
										v164 = ceq_r(v160, splat(3u32 as u32));
										v166 = orr_r(v163, v164);
										v167 = and_r(v152, v166);
										v168 = any(&v167);
										if v168 {
											v171 = add_r(v144, splat(1u32 as u32));
											v173 = cge_r(v171, splat(v116 as u32));
											v174 = and_r(v167, v173);
											v175 = bsl_r(v174, splat(2u32 as u32), v145);
											v176 = orr_r(v146, v174);
											v177 = bic_r(v167, v176);
											v178 = bic_r(v177, v103);
											v179 = any(&v178);
											if v179 {
												'b36: {
													v193 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v171));
													v196 = ld_u32((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v178, v193), 1);
													v198 = bsl_r(v178, add_r(v144, splat(2u32 as u32)), v144);
													v199 = v164;
													v200 = and_r(v178, v199);
													v201 = bic_r(v178, v199);
													v202 = any(&v200);
													if v202 {
														v206 = ceq_r(v147, splat(0u32 as u32));
														v207 = and_r(v200, v206);
														v208 = bsl_r(v207, splat(3u32 as u32), v175);
														v209 = orr_r(v176, v207);
														v210 = bic_r(v200, v209);
														v211 = bic_r(v210, v103);
														v212 = any(&v211);
														if v212 {
															v221 = bsl_r(v211, sub_r(v147, splat(1u32 as u32)), v147);
															v223 = cge_r(v196, splat(v118 as u32));
															v224 = and_r(v211, v223);
															v225 = bsl_r(v224, splat(4u32 as u32), v208);
															v226 = orr_r(v209, v224);
															v227 = bic_r(v211, v226);
															v228 = bic_r(v227, v103);
															v229 = any(&v228);
															if v229 {
																v233 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v196));
																v235 = add64(splat64(v139 as u64), cat_w(v233, R([vdupq_n_u32(0); 1])));
																v236 = fla((cx.fp as u64).wrapping_add(21248), 64);
																v240 = lda_u32(add64(v236, mul64(cat_w(v221, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v228);
																{ let i = words1(v233); stj_u32(v228, v240, |j| ((0u64.wrapping_add((v139 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																(v215, v216, v217) = (v221, v225, v226);
																break 'b36;
															} else {
																(v215, v216, v217) = (v221, v225, v226);
																break 'b36;
															}
														} else {
															(v215, v216, v217) = (v147, v208, v209);
															break 'b36;
														}
													} else {
														(v215, v216, v217) = (v147, v175, v176);
														break 'b36;
													}
												}
												'b49: {
													v218 = any(&v201);
													if v218 {
														v245 = ceq_r(v215, splat(16u32 as u32));
														v246 = and_r(v201, v245);
														v247 = bsl_r(v246, splat(3u32 as u32), v216);
														v248 = orr_r(v217, v246);
														v249 = bic_r(v201, v248);
														v250 = bic_r(v249, v103);
														v251 = any(&v250);
														if v251 {
															v262 = and_r(v162, cge_r(v196, splat(v118 as u32)));
															v263 = and_r(v250, v262);
															v264 = bsl_r(v263, splat(4u32 as u32), v247);
															v265 = orr_r(v248, v263);
															v266 = bic_r(v250, v265);
															v267 = bic_r(v266, v103);
															v268 = any(&v267);
															if v268 {
																v271 = fla((cx.fp as u64).wrapping_add(21248), 64);
																v274 = add64(v271, mul64(cat_w(v215, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																v275 = v161;
																v276 = bic_r(v267, v275);
																v278 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v196));
																v281 = ld_u32(base_on(&v276, 0u64.wrapping_add((v139 as u64))), ix_on(v276, v278), 1);
																sta_u32(v274, v267, bsl_r(v276, v281, v196));
																v285 = bsl_r(v267, add_r(v215, splat(1u32 as u32)), v215);
																(v254, v255, v256) = (v265, v285, v264);
																break 'b49;
															} else {
																(v254, v255, v256) = (v265, v215, v264);
																break 'b49;
															}
														} else {
															(v254, v255, v256) = (v248, v215, v247);
															break 'b49;
														}
													} else {
														(v254, v255, v256) = (v217, v215, v216);
														break 'b49;
													}
												}
												v257 = bic_r(v178, v254);
												v258 = bic_r(v257, v103);
												(v182, v183, v184, v185, v186) = (v254, v258, v198, v255, v256);
												break 'b29;
											} else {
												(v182, v183, v184, v185, v186) = (v176, v36, v144, v147, v175);
												break 'b29;
											}
										} else {
											(v182, v183, v184, v185, v186) = (v146, v36, v144, v147, v145);
											break 'b29;
										}
									}
									'b39: {
										v187 = bic_r(v152, v182);
										v188 = bic_r(v187, v183);
										v189 = bic_r(v188, v103);
										v190 = any(&v189);
										if v190 {
											'b46: {
												v289 = bsl_r(v189, add_r(v184, splat(1u32 as u32)), v184);
												v291 = ceq_r(v160, splat(19u32 as u32));
												v292 = and_r(v189, v291);
												v293 = bic_r(v189, v291);
												v294 = any(&v292);
												if v294 {
													v305 = ceq_r(v185, splat(0u32 as u32));
													v306 = and_r(v292, v305);
													v307 = bsl_r(v306, splat(3u32 as u32), v186);
													v308 = orr_r(v182, v306);
													v309 = bic_r(v292, v308);
													v310 = bic_r(v309, v183);
													v311 = bic_r(v310, v103);
													v312 = any(&v311);
													if v312 {
														v319 = fla((cx.fp as u64).wrapping_add(21248), 64);
														v323 = add64(v319, mul64(cat_w(sub_r(v185, splat(1u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v324 = lda_u32(v323, v311);
														v326 = ceq_r(v324, splat(0u32 as u32));
														v327 = bic_r(v311, v326);
														sta_u32(v323, v311, bsl_r(v327, splat(0u32 as u32), splat(1u32 as u32)));
														(v315, v316) = (v307, v308);
														break 'b46;
													} else {
														(v315, v316) = (v307, v308);
														break 'b46;
													}
												} else {
													(v315, v316) = (v186, v182);
													break 'b46;
												}
											}
											v317 = any(&v293);
											if v317 {
												'b58: {
													v332 = cge_r(v160, splat(4u32 as u32));
													v335 = and_r(v332, cle_r(v160, splat(18u32 as u32)));
													v336 = and_r(v293, v335);
													v337 = bic_r(v293, v335);
													v338 = any(&v336);
													if v338 {
														v342 = clt_r(v185, splat(2u32 as u32));
														v343 = and_r(v336, v342);
														v344 = bsl_r(v343, splat(3u32 as u32), v315);
														v345 = orr_r(v316, v343);
														v346 = bic_r(v336, v345);
														v347 = bic_r(v346, v183);
														v348 = bic_r(v347, v103);
														v349 = any(&v348);
														if v349 {
															v359 = bsl_r(v348, sub_r(v185, splat(1u32 as u32)), v185);
															v360 = fla((cx.fp as u64).wrapping_add(21248), 64);
															v364 = add64(v360, mul64(cat_w(sub_r(v359, splat(1u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v365 = lda_u32(v364, v348);
															v369 = lda_u32(add64(v360, mul64(cat_w(v359, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v348);
															v370 = (words1(v160)[first(&v348) & 7] as u32);
															v371 = (words1(v365)[first(&v348) & 7] as u32);
															v372 = (words1(v369)[first(&v348) & 7] as u32);
															v373 = i79e0aa8681ae9cbf(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v348, v370, v371, v372);
															sta_u32(v364, v348, splat(v373 as u32));
															(v352, v353, v354) = (v344, v345, v359);
															break 'b58;
														} else {
															(v352, v353, v354) = (v344, v345, v185);
															break 'b58;
														}
													} else {
														(v352, v353, v354) = (v315, v316, v185);
														break 'b58;
													}
												}
												v355 = bsl_r(v337, splat(1u32 as u32), v352);
												v356 = orr_r(v353, v337);
												(v297, v298, v299, v300) = (v356, v289, v355, v354);
												break 'b39;
											} else {
												(v297, v298, v299, v300) = (v316, v289, v315, v185);
												break 'b39;
											}
										} else {
											(v297, v298, v299, v300) = (v182, v184, v186, v185);
											break 'b39;
										}
									}
									v301 = bic_r(v152, v297);
									v302 = bic_r(v301, v103);
									(v143, v144, v145, v146, v147) = (v302, v298, v299, v297, v300);
									continue 'l18;
								} else {
									v141 = v145;
									break 'b13;
								}
							} else {
								v141 = v145;
								break 'b13;
							}
						}
					}
				}
			}
			if v105 {
				v378 = cne_r(v141, splat(0u32 as u32));
				v379 = and_r(v104, v378);
				v380 = any(&v379);
				if v380 {
					v383 = v82.wrapping_add(360u64);
					(((v383 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v141))[last(&v379)] as u32));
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

/// `merge_seal`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id69bd15bfd712de7(cx: Cx) {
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
	i0f8e44cd38557656(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `reach`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6a1981a3f0faec3(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v15: u32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	'b3: {
		v3 = k;
		v15 = (((a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v18 = ge64(splat64(((v15 as u64)) as u64), a2);
		v19 = and_r(v3, v18);
		v20 = bic_r(v3, v19);
		v21 = any(&v20);
		if v21 {
			v26 = a0.wrapping_add((((30u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
			v28 = lt64(splat64(4294967295u64 as u64), a2);
			v29 = bic_r(v20, v28);
			{ let b = bits(&v20); let xs = words1(bsl_r(v29, (lo::<1, 2>(a2)), splat(4294967295u32 as u32))); let mut t = 0u32; for j in 0..8 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v26 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
			(((a0.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
			v35 = bsl_r(v20, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
			v38 = v35;
			break 'b3;
		} else {
			v38 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v38;
}

/// `merge_passes`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6b13ffc8b96da53(cx: Cx) {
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
	ic8e38106660f23ea(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}


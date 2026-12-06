//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `drop_parts_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd30e8cfb129e5af(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v57: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v80: R<1>;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v108: R<1>;
	let mut v104: u32;
	let mut v106: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v109: R<1>;
	let mut v112: u32;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v122: u64;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u64;
	v5 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64).wrapping_add(7936);
	v51 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v57 = (((v51.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v58 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v48) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v80 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(16u32) as u32), a28);
			v85 = (((v76.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v86 = cge_r(v80, splat(v85 as u32));
			v87 = v86;
			v88 = bic_r(v5, v87);
			v89 = any(&v88);
			if v89 {
				'b8: {
					v92 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v93 = (v92 != 0u32);
					if v93 {
						v108 = splat(if v93 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v106 = bsl_r(v88, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
						v108 = v106;
						break 'b8;
					}
				}
				v109 = bsl_r(v88, v108, v86);
				v96 = v109;
				break 'b7;
			} else {
				v96 = v86;
				break 'b7;
			}
		}
		v97 = v96;
		v98 = and_r(v5, v97);
		v99 = bic_r(v5, v98);
		v100 = any(&v99);
		if v100 {
			v112 = (((v69.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			if ((((v112.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
				v118 = v66.wrapping_add(8u64);
				v119 = (((v118 as u64)) as *const u32).read_unaligned();
				v120 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v50, v119);
				v122 = (((v69.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
				v124 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v50, ((v122 as u32)));
				ide32142bb6bfe12b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v120, v124);
				v126 = (((v118 as u64)) as *const u32).read_unaligned();
				v127 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v50, v126);
				v128 = (((v118 as u64)) as *const u32).read_unaligned();
				v129 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v57, v128);
				v131 = (((v129.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				i329c01642d368504(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v127, v131);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `ukl_ld_window`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd3e8c2a9215eed4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> u64 {
	let mut v1: R<1>;
	let mut v16: u64;
	let mut v20: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v31: u16;
	let mut v32: u64;
	let mut v38: u8;
	let mut v39: u64;
	let mut v42: u64;
	let mut v46: u32;
	let mut v48: u64;
	let mut v49: u32;
	let mut v50: u64;
	let mut v52: u64;
	let mut v53: bool;
	let mut v57: bool;
	let mut v60: bool;
	let mut v63: u64;
	let mut v67: u64;
	'b3: {
		v1 = k;
		if ((a2 == 8u32)) {
			v16 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u64).read_unaligned();
			v20 = v16;
			break 'b3;
		} else {
			if ((a2 == 4u32)) {
				v24 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
				v25 = (v24 as u64);
				v20 = v25;
				break 'b3;
			} else {
				if ((a2 == 2u32)) {
					v31 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u16).read_unaligned();
					v32 = (v31 as u64);
					v20 = v32;
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v38 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u8).read_unaligned();
						v39 = (v38 as u64);
						v20 = v39;
						break 'b3;
					} else {
						'b12: {
							v42 = a0.wrapping_add(((a1 as u64)));
							v46 = ((((((a0 as u64)).wrapping_add(a1)) & 7u64)) as u32);
							v48 = v42.wrapping_sub(((v46 as u64)));
							v49 = v46.wrapping_mul(8u32);
							v50 = (((v48 as u64)) as *const u64).read_unaligned();
							v52 = v50.wrapping_shr(((v49 as u64)) as u32);
							v53 = (v49 != 0u32);
							if v53 {
								v57 = (v49.wrapping_add(a2.wrapping_mul(8u32)) > 64u32);
								v60 = v57;
								break 'b12;
							} else {
								v60 = v53;
								break 'b12;
							}
						}
						if v60 {
							v63 = (((v48.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
							v67 = (v52 | v63.wrapping_shl(((64u32.wrapping_sub(v49) as u64)) as u32));
							v20 = v67;
							break 'b3;
						} else {
							v20 = v52;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v20;
}

/// `consolidate_encruns`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd471f0a3032dd85(cx: Cx) {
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
	ie84f5152fa92e9d9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `enc_raw`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife0f4686b6012874(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v8: i64;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v53: R<2>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<2>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<1>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v92: R<1>;
	let mut v94: R<2>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v101: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v129: R<2>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v135: R<1>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<2>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v153: R<2>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v159: R<1>;
	let mut v167: R<1>;
	let mut v169: R<2>;
	'b3: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v8 = 0i64;
		v22 = lda_u32(a1, v0);
		v24 = ceq_r(v22, splat(0u32 as u32));
		v25 = and_r(v0, v24);
		v26 = any(&v25);
		if v26 {
			v29 = lda_u32(add64(a1, splat64(16u64 as u64)), v25);
			v30 = add_r(v29, a2);
			v32 = lda_u32(add64(a1, splat64(4u64 as u64)), v25);
			v33 = ica4fe76c874bed8c(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v25, a0, v30, v32);
			(v36, v37) = (v25, v33);
			break 'b3;
		} else {
			(v36, v37) = (v5, splat64(v8 as u64));
			break 'b3;
		}
	}
	'b8: {
		v38 = bic_r(v0, v36);
		v39 = any(&v38);
		if v39 {
			'b9: {
				v41 = lda_u32(a1, v38);
				v43 = ceq_r(v41, splat(1u32 as u32));
				v44 = and_r(v38, v43);
				v45 = any(&v44);
				if v45 {
					v50 = add64(a1, splat64(12u64 as u64));
					v51 = lda_u32(v50, v44);
					v53 = lda_u64(add64(a0, splat64(248u64 as u64)), v44);
					v55 = lda_u32(add64(a0, splat64(352u64 as u64)), v44);
					v57 = lda_u32(add64(a0, splat64(332u64 as u64)), v44);
					v58 = add_r(v57, v51);
					v59 = add64(a0, splat64(312u64 as u64));
					v60 = lda_u32(v59, v44);
					v67 = lda_u32(add64(v53, cat_w(add_r(v55, mul_r(splat(4u32 as u32), add_r(mul_r(v58, v60), a2))), R([vdupq_n_u32(0); 1]))), v44);
					v68 = lda_u32(v59, v44);
					v69 = bsl_r(v44, { let w0 = words1(v67); let w1 = words1(v68); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
					v71 = lda_u64(add64(a0, splat64(216u64 as u64)), v44);
					v72 = lda_u32(v50, v44);
					v73 = i7416af8404aff6dd(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v44, v71, v72);
					v74 = ica4fe76c874bed8c(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v44, a0, v69, v73);
					v75 = bsl_w(v44, v74, v37);
					v76 = orr_r(v36, v44);
					(v79, v80) = (v76, v75);
					break 'b9;
				} else {
					(v79, v80) = (v36, v37);
					break 'b9;
				}
			}
			v81 = bic_r(v38, v79);
			v82 = any(&v81);
			if v82 {
				'b14: {
					v84 = lda_u32(a1, v81);
					v86 = ceq_r(v84, splat(2u32 as u32));
					v87 = and_r(v81, v86);
					v88 = any(&v87);
					if v88 {
						v92 = lda_u32(add64(a1, splat64(12u64 as u64)), v87);
						v94 = lda_u64(add64(a0, splat64(248u64 as u64)), v87);
						v96 = lda_u32(add64(a0, splat64(352u64 as u64)), v87);
						v98 = lda_u32(add64(a0, splat64(332u64 as u64)), v87);
						v99 = add_r(v98, v92);
						v100 = add64(a0, splat64(312u64 as u64));
						v101 = lda_u32(v100, v87);
						v108 = lda_u32(add64(v94, cat_w(add_r(v96, mul_r(splat(4u32 as u32), add_r(mul_r(v99, v101), a2))), R([vdupq_n_u32(0); 1]))), v87);
						v109 = lda_u32(v100, v87);
						v112 = bsl_w(v87, cat_w(bsl_r(v87, { let w0 = words1(v108); let w1 = words1(v109); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), R([vdupq_n_u32(0); 1])), v80);
						v113 = orr_r(v79, v87);
						(v116, v117) = (v113, v112);
						break 'b14;
					} else {
						(v116, v117) = (v79, v80);
						break 'b14;
					}
				}
				v118 = bic_r(v81, v116);
				v119 = any(&v118);
				if v119 {
					'b19: {
						v121 = lda_u32(a1, v118);
						v123 = ceq_r(v121, splat(3u32 as u32));
						v124 = and_r(v118, v123);
						v125 = any(&v124);
						if v125 {
							v129 = lda_u64(add64(a0, splat64(248u64 as u64)), v124);
							v131 = lda_u32(add64(a0, splat64(304u64 as u64)), v124);
							v133 = lda_u32(add64(a1, splat64(12u64 as u64)), v124);
							v135 = lda_u32(add64(a0, splat64(312u64 as u64)), v124);
							v142 = lda_u64(add64(v129, cat_w(add_r(v131, mul_r(splat(8u32 as u32), add_r(mul_r(v133, v135), a2))), R([vdupq_n_u32(0); 1]))), v124);
							v143 = bsl_w(v124, v142, v117);
							v144 = orr_r(v116, v124);
							(v147, v148) = (v144, v143);
							break 'b19;
						} else {
							(v147, v148) = (v116, v117);
							break 'b19;
						}
					}
					v149 = bic_r(v118, v147);
					v150 = any(&v149);
					if v150 {
						v153 = lda_u64(add64(a0, splat64(248u64 as u64)), v149);
						v155 = lda_u32(add64(a0, splat64(300u64 as u64)), v149);
						v157 = lda_u32(add64(a1, splat64(12u64 as u64)), v149);
						v159 = lda_u32(add64(a0, splat64(312u64 as u64)), v149);
						v167 = lda_u32(add64(v153, cat_w(add_r(v155, mul_r(splat(4u32 as u32), add_r(mul_r(v157, add_r(v159, splat(1u32 as u32))), a2))), R([vdupq_n_u32(0); 1]))), v149);
						v169 = bsl_w(v149, cat_w(v167, R([vdupq_n_u32(0); 1])), v148);
						v48 = v169;
						break 'b8;
					} else {
						v48 = v148;
						break 'b8;
					}
				} else {
					v48 = v117;
					break 'b8;
				}
			} else {
				v48 = v80;
				break 'b8;
			}
		} else {
			v48 = v37;
			break 'b8;
		}
	}
	return v48;
}

/// `consolidate_passes_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife307b3495f8a8b9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v79: R<1>;
	let mut v84: u32;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v91: u32;
	let mut v92: bool;
	let mut v95: R<1>;
	let mut v107: R<1>;
	let mut v103: u32;
	let mut v105: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v108: R<1>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v117: R<1>;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u32;
	v5 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7936);
	v52 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(55808);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a5, a3, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a5, a3, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v79 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(16u32) as u32), a28);
			v84 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v85 = cge_r(v79, splat(v84 as u32));
			v86 = v85;
			v87 = bic_r(v5, v86);
			v88 = any(&v87);
			if v88 {
				'b8: {
					v91 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v92 = (v91 != 0u32);
					if v92 {
						v107 = splat(if v92 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v103 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v105 = bsl_r(v87, splat(if ((v103 != 0u32)) { u32::MAX } else { 0 }), splat(if v92 { u32::MAX } else { 0 }));
						v107 = v105;
						break 'b8;
					}
				}
				v108 = bsl_r(v87, v107, v85);
				v95 = v108;
				break 'b7;
			} else {
				v95 = v85;
				break 'b7;
			}
		}
		v96 = v95;
		v97 = and_r(v5, v96);
		v98 = bic_r(v5, v97);
		v99 = any(&v98);
		if v99 {
			v110 = fla((cx.fp as u64).wrapping_add(19968), 216);
			v111 = fla((cx.fp as u64).wrapping_add(26880), 216);
			i730500f4f1d11f52(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v98, v51, v65, v68, true);
			v113 = fla((cx.fp as u64).wrapping_add(58880), 216);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(58880), &v98, 216);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v98, 216);
			v117 = ld_u32(((cx.fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v118 = v65.wrapping_add(4u64);
			v119 = (((v118 as u64)) as *const u32).read_unaligned();
			v120 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v98, v51, v119);
			v121 = fla((cx.fp as u64).wrapping_add(35840), 64);
			i6ffc1a6bd12ee7a2(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v98, v120, v117);
			v123 = fla((cx.fp as u64).wrapping_add(41984), 64);
			cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(41984), &v98, 64);
			v126 = ld_u64(((cx.fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
			v128 = ld_u32(((cx.fp as u64).wrapping_add(35840).wrapping_add(16u64)) as *const u8, iota(0), 64);
			v130 = ld_u32(((cx.fp as u64).wrapping_add(35840).wrapping_add(20u64)) as *const u8, iota(0), 64);
			v131 = (((v118 as u64)) as *const u32).read_unaligned();
			v132 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v98, v51, v131);
			v133 = (((cx.fp as u64).wrapping_add(35840).wrapping_add(16u64).wrapping_add(first(&v98) as u64 * 64)) as *const u32).read_unaligned();
			i088b7ae513d5f93d(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v98, v110, v126, 12u32, v126, v133, v130, v117, v79);
			return ;
		} else {
			return ;
		}
	}
}

/// `sk_vput`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife79387ed113f9a1(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v9: R<1>;
	let mut v10: u64;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v11: R<1>;
	let mut v13: R<2>;
	let mut v17: bool;
	let mut v21: R<1>;
	let mut v23: R<2>;
	let mut v29: u64;
	'b4: {
		v2 = k;
		if ((a2 >= 128u64)) {
			(v9, v10) = (a1, a2);
			'l3: loop {
				v11 = add_r(v9, splat(1u32 as u32));
				v13 = add64(splat64(a0 as u64), cat_w(v9, R([vdupq_n_u32(0); 1])));
				{ let i = words1(v9); stj_u8(v2, splat(((((v10 | 128u64)) as u8)) as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
	v21 = add_r(v19, splat(1u32 as u32));
	v23 = add64(splat64(a0 as u64), cat_w(v19, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v19); stj_u8(v2, splat(((v20 as u8)) as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return v21;
}

/// `merge_enckeys_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife7fe440c45b11a6(cx: Cx) {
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
	ie595cb7b9bd89350(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_f17_group`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifeb2945ae28a2716(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<2> {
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
	let mut v29: R<2>;
	let mut v34: R<1>;
	let mut v38: R<1>;
	let mut v43: R<1>;
	let mut v47: R<2>;
	let mut v52: R<1>;
	let mut v56: R<2>;
	let mut v60: R<2>;
	let mut v58: R<2>;
	'b3: {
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
			v29 = cat_w(a3, R([vdupq_n_u32(0); 1]));
			v34 = lda_u32(add64(a1, splat64((((44u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
			v38 = lo::<1, 2>(shr64(mul64(v29, cat_w(v34, R([vdupq_n_u32(0); 1]))), (35u64 as u32) % 64));
			v43 = lda_u32(add64(a1, splat64((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
			v47 = shl64(cat_w(add_r(v43, mul_r(v38, splat(64u32 as u32))), R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
			v52 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
			v56 = orr_r(v47, cat_w(sub_r(a3, mul_r(v38, v52)), R([vdupq_n_u32(0); 1])));
			v60 = v56;
			break 'b3;
		} else {
			v58 = icb311cbd66d6183c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v13, v17, v22, a3);
			v60 = v58;
			break 'b3;
		}
	}
	return v60;
}

/// `ch_karity`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifec50d5a509aed52(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u64, a4: R<1>, a5: R<1>, a6: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	'b3: {
		v0 = k;
		v15 = cne_r(a4, splat(4294967295u32 as u32));
		v18 = and_r(v15, clt_r(a5, splat(64u32 as u32)));
		v19 = and_r(v0, v18);
		v20 = bic_r(v0, v18);
		v22 = add_r(add_r(a4, splat(256u32 as u32)), a5);
		v25 = ld_u8(base_on(&v19, 0u64.wrapping_add((a3 as u64))), ix_on(v19, v22), 1);
		v27 = bsl_r(v20, splat(255u32 as u32), v25);
		v29 = cne_r(v27, splat(255u32 as u32));
		v30 = bic_r(v0, v29);
		v31 = any(&v30);
		if v31 {
			v33 = add64(a0, splat64(180u64 as u64));
			v34 = lda_u32(v33, v30);
			v35 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v30, a0, v34, a6, splat(2u32 as u32));
			v36 = lda_u32(v33, v30);
			v37 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v30, a0, v36, a6, splat(3u32 as u32));
			v38 = i8e52061ce7b80010(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v30, a0, a1, a2, v35, v37);
			v39 = bsl_r(v30, v38, v27);
			v42 = v39;
			break 'b3;
		} else {
			v42 = v27;
			break 'b3;
		}
	}
	return v42;
}

/// `semi_group`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff10676dc0f0ef6b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: bool, a3: u64, a4: u64, a5: u64, a6: R<1>, a7: u32, a8: u64, a9: u64) {
	let mut v3: R<1>;
	let mut v21: u32;
	let mut v29: i32;
	let mut v35: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v51: u64;
	let mut v54: u64;
	let mut v58: u64;
	let mut v62: u64;
	let mut v65: u64;
	let mut v66: u32;
	let mut v67: bool;
	let mut v69: bool;
	let mut v72: bool;
	let mut v76: u64;
	let mut v77: u32;
	let mut v78: bool;
	let mut v73: bool;
	let mut v80: u64;
	let mut v81: u32;
	let mut v82: bool;
	let mut v85: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v102: R<1>;
	let mut v106: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v117: R<1>;
	let mut v122: bool;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v129: i32;
	let mut v130: u32;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v170: bool;
	let mut v150: R<2>;
	let mut v151: R<1>;
	let mut v153: R<1>;
	let mut v156: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v188: u32;
	let mut v189: R<2>;
	let mut v190: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v174: u32;
	let mut v175: u32;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v163: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v227: u64;
	let mut v207: u32;
	let mut v238: u32;
	let mut v241: u32;
	let mut v232: u32;
	let mut v233: R<2>;
	let mut v235: u32;
	let mut v251: R<1>;
	let mut v252: u32;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v224: R<1>;
	let mut v243: u64;
	let mut v255: bool;
	let mut v215: u32;
	let mut v217: u32;
	let mut v218: R<2>;
	let mut v219: R<1>;
	let mut v221: R<1>;
	let mut v245: u32;
	let mut v248: u32;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v383: R<1>;
	let mut v384: u32;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v263: R<1>;
	let mut v264: R<2>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v388: bool;
	let mut v273: R<1>;
	let mut v276: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: bool;
	let mut v390: R<1>;
	let mut v277: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v401: R<2>;
	let mut v403: R<2>;
	let mut v405: u32;
	let mut v407: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v412: u32;
	let mut v413: bool;
	let mut v414: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: bool;
	let mut v392: u32;
	let mut v393: R<1>;
	let mut v284: R<1>;
	let mut v287: R<1>;
	let mut v433: u32;
	let mut v435: u32;
	let mut v436: R<2>;
	let mut v438: R<1>;
	let mut v441: R<1>;
	let mut v288: R<1>;
	let mut v289: R<2>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<2>;
	let mut v296: R<2>;
	let mut v299: R<2>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<2>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: bool;
	let mut v443: R<1>;
	let mut v444: R<2>;
	let mut v446: R<1>;
	let mut v448: R<1>;
	let mut v451: R<1>;
	let mut v342: u64;
	let mut v343: u32;
	let mut v318: R<1>;
	let mut v319: bool;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: R<2>;
	let mut v457: R<2>;
	let mut v460: R<2>;
	let mut v461: R<1>;
	let mut v462: R<2>;
	let mut v466: R<2>;
	let mut v467: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: R<2>;
	let mut v321: u32;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v333: u64;
	let mut v334: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v362: u32;
	let mut v363: R<2>;
	let mut v365: R<1>;
	let mut v478: R<1>;
	let mut v480: R<1>;
	let mut v483: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<2>;
	let mut v371: R<2>;
	let mut v372: R<1>;
	let mut v374: R<1>;
	let mut v375: R<2>;
	let mut v376: R<1>;
	let mut v378: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: bool;
	let mut v349: u32;
	let mut v380: u32;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: R<2>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v505: u64;
	let mut v506: R<1>;
	let mut v352: u32;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: bool;
	let mut v521: u32;
	let mut v523: u32;
	let mut v524: R<2>;
	let mut v543: u64;
	let mut v528: R<2>;
	let mut v529: R<1>;
	let mut v531: R<1>;
	let mut v532: R<2>;
	let mut v533: R<1>;
	let mut v535: R<1>;
	let mut v536: R<2>;
	let mut v537: R<1>;
	let mut v539: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v549: R<1>;
	let mut v551: u32;
	'b5: {
		v3 = k;
		v21 = 0u32;
		v29 = 0i32;
		v35 = (cx.fp as u64).wrapping_add(7936);
		v36 = (cx.fp as u64).wrapping_add(19200);
		core::ptr::write_bytes((v36 as u64) as *mut u8, 0, 8);
		v38 = (((a1 as u64)) as *const u64).read_unaligned();
		(((v36 as u64)) as *mut u32).write_unaligned(((v38 as u32)));
		v41 = (cx.fp as u64).wrapping_add(19204);
		v43 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		(((v41 as u64)) as *mut u32).write_unaligned(((v43 as u32)));
		v46 = (cx.fp as u64).wrapping_add(19456);
		core::ptr::copy((v36 as u64) as *const u8, (v46 as u64) as *mut u8, 8);
		v48 = (cx.fp as u64).wrapping_add(8192);
		core::ptr::copy((v46 as u64) as *const u8, (v48 as u64) as *mut u8, 8);
		core::ptr::copy((v48 as u64) as *const u8, (v35 as u64) as *mut u8, 8);
		v51 = (cx.fp as u64).wrapping_add(8448);
		core::ptr::write_bytes((v36 as u64) as *mut u8, 0, 8);
		v54 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		(((v36 as u64)) as *mut u32).write_unaligned(((v54 as u32)));
		v58 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		(((v41 as u64)) as *mut u32).write_unaligned(((v58 as u32)));
		core::ptr::copy((v36 as u64) as *const u8, (v46 as u64) as *mut u8, 8);
		v62 = (cx.fp as u64).wrapping_add(8704);
		core::ptr::copy((v46 as u64) as *const u8, (v62 as u64) as *mut u8, 8);
		core::ptr::copy((v62 as u64) as *const u8, (v51 as u64) as *mut u8, 8);
		v65 = (cx.fp as u64).wrapping_add(7940);
		v66 = (((v65 as u64)) as *const u32).read_unaligned();
		v67 = (v66 != 4294967295u32);
		if v67 {
			v69 = (!a2);
			if v69 {
				v72 = v69;
				break 'b5;
			} else {
				v76 = (cx.fp as u64).wrapping_add(8452);
				v77 = (((v76 as u64)) as *const u32).read_unaligned();
				v78 = (v77 != 4294967295u32);
				v72 = v78;
				break 'b5;
			}
		} else {
			v72 = v67;
			break 'b5;
		}
	}
	'b8: {
		v73 = (a5 != 0u64);
		if v73 {
			v80 = (cx.fp as u64).wrapping_add(8452);
			v81 = (((v80 as u64)) as *const u32).read_unaligned();
			v82 = (v81 != 4294967295u32);
			v85 = v82;
			break 'b8;
		} else {
			v85 = v73;
			break 'b8;
		}
	}
	'b11: {
		v86 = fla((cx.fp as u64).wrapping_add(9472), 24);
		v87 = fla((cx.fp as u64).wrapping_add(10240), 24);
		i727b99648ae5c63b(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, splat64(a0 as u64), v35);
		v89 = fla((cx.fp as u64).wrapping_add(31232), 24);
		cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(31232), &v3, 24);
		cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(10240), &v3, 24);
		v93 = ld_u32(((cx.fp as u64).wrapping_add(10240).wrapping_add(16u64)) as *const u8, iota(0), 24);
		v95 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(10240).wrapping_add(20u64)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
		v96 = fla((cx.fp as u64).wrapping_add(11008), 24);
		v97 = fla((cx.fp as u64).wrapping_add(11776), 24);
		i727b99648ae5c63b(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, splat64(a0 as u64), v51);
		cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(31232), &v3, 24);
		cpyb((cx.fp as u64).wrapping_add(11008), (cx.fp as u64).wrapping_add(11776), &v3, 24);
		v102 = ld_u32(((cx.fp as u64).wrapping_add(11776).wrapping_add(16u64)) as *const u8, iota(0), 24);
		if v72 {
			v106 = v93;
			break 'b11;
		} else {
			v106 = splat(0u32 as u32);
			break 'b11;
		}
	}
	'b16: {
		if a2 {
			if v85 {
				v110 = splat(if v85 { u32::MAX } else { 0 });
				break 'b16;
			} else {
				if v72 {
					v117 = ceq_r(v95, R([vdupq_n_u32(0); 1]));
					v110 = v117;
					break 'b16;
				} else {
					v110 = splat(if v72 { u32::MAX } else { 0 });
					break 'b16;
				}
			}
		} else {
			v110 = splat(if a2 { u32::MAX } else { 0 });
			break 'b16;
		}
	}
	'b21: {
		v111 = v110;
		v112 = bic_r(v3, v111);
		v113 = bsl_r(v112, splat(0u32 as u32), v102);
		if v72 {
			v122 = a2;
			break 'b21;
		} else {
			v122 = v72;
			break 'b21;
		}
	}
	'b24: {
		if v122 {
			v124 = ceq_r(v95, R([vdupq_n_u32(0); 1]));
			v127 = v124;
			break 'b24;
		} else {
			v127 = splat(if v122 { u32::MAX } else { 0 });
			break 'b24;
		}
	}
	v129 = (((a1.wrapping_add(52u64) as u64)) as *const i32).read_unaligned();
	v130 = (v129 as u32);
	(v132, v133, v134) = (v3, a6, splat(0u32 as u32));
	'l25: loop {
		'b30: {
			v135 = any(&v132);
			if v135 {
				v138 = clt_r(v133, v106);
				v139 = and_r(v132, v138);
				v140 = any(&v139);
				if v140 {
					'b35: {
						v143 = ied35c4edd66b4087(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v139, splat64(a0 as u64), v86, v133);
						v144 = cne_r(v143, splat(4294967295u32 as u32));
						v145 = v144;
						v146 = and_r(v139, v145);
						v147 = any(&v146);
						if v147 {
							v150 = fla((cx.fp as u64).wrapping_add(14336), 4);
							v151 = iea9803d41cc48a9e(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v146, splat64(a0 as u64), a1, a2, v143, v150);
							v153 = bsl_r(v146, cne_r(v151, splat((0i64 as i32) as u32)), v144);
							v156 = v153;
							break 'b35;
						} else {
							v156 = v144;
							break 'b35;
						}
					}
					v157 = v156;
					v158 = bic_r(v139, v157);
					v161 = bsl_r(v139, add_r(v134, bsl_r(v158, splat(0u32 as u32), splat(1u32 as u32))), v134);
					if v140 {
						v163 = add_r(v133, splat(a7 as u32));
						(v132, v133, v134) = (v139, v163, v161);
						continue 'l25;
					} else {
						(v166, v167, v168, v169) = (v3, a6, splat(0u32 as u32), v161);
						break 'b30;
					}
				} else {
					(v166, v167, v168, v169) = (v3, a6, splat(0u32 as u32), v134);
					break 'b30;
				}
			} else {
				(v166, v167, v168, v169) = (v3, a6, splat(0u32 as u32), v134);
				break 'b30;
			}
		}
		'l30: loop {
			'b38: {
				v170 = any(&v166);
				if v170 {
					v182 = clt_r(v167, v113);
					v183 = and_r(v166, v182);
					v184 = any(&v183);
					if v184 {
						'b47: {
							v188 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v189 = fla((cx.fp as u64).wrapping_add(14336), 8);
							v190 = i74d8c102920e209c(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v183, splat64(a0 as u64), v96, splat64(v51 as u64), v188, v167, v189);
							v194 = ceq_r(v190, splat((0i64 as i32) as u32));
							v195 = and_r(v183, v194);
							v196 = bic_r(v183, v195);
							v197 = any(&v196);
							if v197 {
								'b51: {
									if v85 {
										v207 = 1u32;
										break 'b51;
									} else {
										v207 = 0u32;
										break 'b51;
									}
								}
								v209 = bsl_r(v196, add_r(v168, splat(v207 as u32)), v168);
								v210 = v127;
								v211 = and_r(v196, v210);
								v212 = any(&v211);
								if v212 {
									v215 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v217 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v218 = ld64n((cx.fp as u64).wrapping_add(14336) as u64);
									v219 = i6dc902d6659a91ee(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v211, a0, v35, v215, v217, v218, (0i64 as i32), 0u64, 0u32, 0u64, 0u32, v130);
									v221 = bsl_r(v211, add_r(v169, v219), v169);
									(v202, v203) = (v209, v221);
									break 'b47;
								} else {
									(v202, v203) = (v209, v169);
									break 'b47;
								}
							} else {
								(v202, v203) = (v168, v169);
								break 'b47;
							}
						}
						if v184 {
							v224 = add_r(v167, splat(a7 as u32));
							(v166, v167, v168, v169) = (v183, v224, v202, v203);
							continue 'l30;
						} else {
							(v172, v173) = (v203, v202);
							break 'b38;
						}
					} else {
						(v172, v173) = (v169, v168);
						break 'b38;
					}
				} else {
					(v172, v173) = (v169, v168);
					break 'b38;
				}
			}
			'b50: {
				v174 = i9e4f6d1bdc0cedb9(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, v172, a6, a7, a8);
				v175 = i9e4f6d1bdc0cedb9(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, v173, a6, a7, a8);
				v177 = ceq_r(a6, splat(0u32 as u32));
				v178 = and_r(v3, v177);
				v179 = any(&v178);
				if v179 {
					'b54: {
						v227 = a9.wrapping_add(0u64);
						if v72 {
							v238 = i0409a5a0feefe2a0(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v178, a3, v174);
							v241 = v238;
							break 'b54;
						} else {
							v241 = 4294967295u32;
							break 'b54;
						}
					}
					'b62: {
						(((v227 as u64)) as *mut u32).write_unaligned(v241);
						v243 = a9.wrapping_add(4u64);
						if v85 {
							v245 = i0409a5a0feefe2a0(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v178, a5, v175);
							v248 = v245;
							break 'b62;
						} else {
							v248 = 4294967295u32;
							break 'b62;
						}
					}
					(((v243 as u64)) as *mut u32).write_unaligned(v248);
					break 'b50;
				} else {
					break 'b50;
				}
			}
			v232 = (((a9.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v233 = fla((cx.fp as u64).wrapping_add(14336), 4);
			v235 = (((a9.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			{ let i = words1(iota(0)); stj_u32(v3, splat(v235 as u32), |j| (((cx.fp as u64).wrapping_add(14336)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			(v251, v252, v253, v254) = (v3, 0u32, splat(0u32 as u32), splat(0u32 as u32));
			'l55: loop {
				'b65: {
					v255 = any(&v251);
					if v255 {
						v258 = clt_r(splat(v252 as u32), v106);
						v259 = and_r(v251, v258);
						v260 = any(&v259);
						if v260 {
							'b70: {
								v263 = add_r(splat(v252 as u32), a6);
								v264 = fla((cx.fp as u64).wrapping_add(15872), 4);
								{ let i = words1(iota(0)); stj_u32(v259, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(15872)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v267 = clt_r(v263, v106);
								v268 = and_r(v259, v267);
								v269 = bic_r(v259, v267);
								v270 = any(&v268);
								if v270 {
									v273 = ied35c4edd66b4087(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v268, splat64(a0 as u64), v86, v263);
									v276 = v273;
									break 'b70;
								} else {
									v276 = splat(v21 as u32);
									break 'b70;
								}
							}
							'b78: {
								v277 = bsl_r(v269, splat(4294967295u32 as u32), v276);
								v279 = cne_r(v277, splat(4294967295u32 as u32));
								v280 = and_r(v259, v279);
								v281 = bic_r(v259, v279);
								v282 = any(&v280);
								if v282 {
									v284 = iea9803d41cc48a9e(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v280, splat64(a0 as u64), a1, a2, v277, v264);
									v287 = v284;
									break 'b78;
								} else {
									v287 = splat(v29 as u32);
									break 'b78;
								}
							}
							'b86: {
								v288 = bsl_r(v281, splat((0i64 as i32) as u32), v287);
								v289 = fla((cx.fp as u64).wrapping_add(16640), 8);
								v290 = cne_r(v288, splat((0i64 as i32) as u32));
								v291 = v290;
								v292 = bic_r(v259, v291);
								v293 = bsl_r(v292, splat(0u32 as u32), splat(1u32 as u32));
								v294 = fla((cx.fp as u64).wrapping_add(16896), 8);
								i6c64b8fab33e10a2(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v259, v293, a6, a7, a8);
								v296 = fla((cx.fp as u64).wrapping_add(22016), 8);
								cpyb((cx.fp as u64).wrapping_add(16896), (cx.fp as u64).wrapping_add(22016), &v259, 8);
								cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(16896), &v259, 8);
								v299 = fla((cx.fp as u64).wrapping_add(17152), 8);
								v303 = and_r(v290, ceq_r(v288, splat(v130 as u32)));
								v304 = bic_r(v259, v303);
								v305 = bsl_r(v304, splat(0u32 as u32), splat(1u32 as u32));
								v306 = fla((cx.fp as u64).wrapping_add(17408), 8);
								i6c64b8fab33e10a2(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v259, v305, a6, a7, a8);
								cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(22016), &v259, 8);
								cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(17408), &v259, 8);
								v312 = and_r(v290, splat(if ((v232 != 4294967295u32)) { u32::MAX } else { 0 }));
								v313 = and_r(v259, v312);
								v314 = any(&v313);
								if v314 {
									'b90: {
										if v314 {
											v342 = a1.wrapping_add(32u64);
											v343 = (((v342 as u64)) as *const u32).read_unaligned();
											if ((0u32 < v343)) {
												v321 = 0u32;
												'l95: loop {
													v322 = add_r(splat(v232 as u32), v253);
													v323 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
													v324 = add_r(v322, v323);
													v325 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(16 * r))));
													v326 = idc32a63bafe44b84(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v313, a0, v325, v277, v321);
													ic5aab574a8154650(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v313, a3, v324, v321, v326);
													if v314 {
														v349 = v321.wrapping_add(1u32);
														if v314 {
															v352 = (((v342 as u64)) as *const u32).read_unaligned();
															if ((v349 < v352)) {
																v321 = v349;
																continue 'l95;
															} else {
																break 'b90;
															}
														} else {
															break 'b90;
														}
													} else {
														break 'b90;
													}
												}
											} else {
												break 'b90;
											}
										} else {
											break 'b90;
										}
									}
									v329 = add_r(splat(v232 as u32), v253);
									v330 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
									v331 = add_r(v329, v330);
									v333 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v334 = mul_r(splat(4u32 as u32), v331);
									{ let i = words1(v334); stj_u32(v313, v288, |j| ((0u64.wrapping_add((v333 as u64)).wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									ib1de856d83d93ed0(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v313, a3, v331, v288);
									break 'b86;
								} else {
									break 'b86;
								}
							}
							'b96: {
								v318 = and_r(v259, v303);
								v319 = any(&v318);
								if v319 {
									v358 = ld_u32(((cx.fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
									v359 = add_r(v254, v358);
									v360 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(16 * r))));
									v362 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v363 = idc32a63bafe44b84(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v318, a0, v360, v277, v362);
									v365 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v359));
									{ let i = words1(v365); stj_u64(v318, v363, |j| ((0u64.wrapping_add((a4 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b96;
								} else {
									break 'b96;
								}
							}
							v371 = fla((cx.fp as u64).wrapping_add(16644), 8);
							v372 = ld_u32(((cx.fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
							v374 = bsl_r(v259, add_r(v253, v372), v253);
							v375 = fla((cx.fp as u64).wrapping_add(17156), 8);
							v376 = ld_u32(((cx.fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
							v378 = bsl_r(v259, add_r(v254, v376), v254);
							if v260 {
								v380 = v252.wrapping_add(a7);
								(v251, v252, v253, v254) = (v259, v380, v374, v378);
								continue 'l55;
							} else {
								(v383, v384, v385, v386, v387) = (v3, 0u32, splat(0u32 as u32), v374, v378);
								break 'b65;
							}
						} else {
							(v383, v384, v385, v386, v387) = (v3, 0u32, splat(0u32 as u32), v253, v254);
							break 'b65;
						}
					} else {
						(v383, v384, v385, v386, v387) = (v3, 0u32, splat(0u32 as u32), v253, v254);
						break 'b65;
					}
				}
				'l65: loop {
					'b73: {
						v388 = any(&v383);
						if v388 {
							v396 = clt_r(splat(v384 as u32), v113);
							v397 = and_r(v383, v396);
							v398 = any(&v397);
							if v398 {
								'b79: {
									v401 = fla((cx.fp as u64).wrapping_add(15616), 8);
									{ let i = words1(iota(0)); stj_u64(v397, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(15616)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
									v403 = fla((cx.fp as u64).wrapping_add(15872), 4);
									v405 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v407 = i74d8c102920e209c(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v397, splat64(a0 as u64), v96, splat64(v51 as u64), v405, add_r(splat(v384 as u32), a6), v401);
									{ let i = words1(iota(0)); stj_u32(v397, v407, |j| (((cx.fp as u64).wrapping_add(15872)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v409 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(16 * r))));
									v410 = ceq_r(v409, splat((1i64 as i32) as u32));
									v412 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
									v413 = (v412 != 0u32);
									v414 = and_r(v410, splat(1));
									v417 = cne_r(v414, splat(((v413 as i32)) as u32));
									v418 = bic_r(v397, v417);
									v420 = bsl_r(v418, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
									v421 = v127;
									v422 = and_r(v397, v421);
									v423 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(16 * r))));
									v426 = and_r(v127, cne_r(v423, splat((0i64 as i32) as u32)));
									v427 = and_r(v397, v426);
									v428 = bic_r(v397, v426);
									v429 = any(&v427);
									if v429 {
										v433 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
										v435 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
										v436 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
										v438 = i7e5f7dd4c0cbe864(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v427, a0, v35, v433, v435, v436, v420, 0u64, 0u32, 0u64, 0u32, v130);
										v441 = v438;
										break 'b79;
									} else {
										v441 = splat(v21 as u32);
										break 'b79;
									}
								}
								'b87: {
									v443 = bsl_r(v428, splat(0u32 as u32), v441);
									v444 = fla((cx.fp as u64).wrapping_add(16640), 8);
									if v85 {
										v446 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(16 * r))));
										v448 = bsl_r(v397, cne_r(v446, splat((0i64 as i32) as u32)), splat(if v85 { u32::MAX } else { 0 }));
										v451 = v448;
										break 'b87;
									} else {
										v451 = splat(if v85 { u32::MAX } else { 0 });
										break 'b87;
									}
								}
								'b97: {
									v452 = v451;
									v453 = bic_r(v397, v452);
									v454 = bsl_r(v453, splat(0u32 as u32), splat(1u32 as u32));
									v455 = fla((cx.fp as u64).wrapping_add(16896), 8);
									i6c64b8fab33e10a2(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v397, v454, a6, a7, a8);
									v457 = fla((cx.fp as u64).wrapping_add(22016), 8);
									cpyb((cx.fp as u64).wrapping_add(16896), (cx.fp as u64).wrapping_add(22016), &v397, 8);
									cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(16896), &v397, 8);
									v460 = fla((cx.fp as u64).wrapping_add(17152), 8);
									v461 = v443;
									v462 = fla((cx.fp as u64).wrapping_add(17408), 8);
									i6c64b8fab33e10a2(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v397, v461, a6, a7, a8);
									cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(22016), &v397, 8);
									cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(17408), &v397, 8);
									v466 = fla((cx.fp as u64).wrapping_add(17664), 8);
									v467 = v420;
									v470 = ceq_r(v467, splat(v130 as u32));
									v471 = bic_r(v397, v470);
									v472 = bsl_r(v471, splat(0u32 as u32), v461);
									v473 = fla((cx.fp as u64).wrapping_add(17920), 8);
									i6c64b8fab33e10a2(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v397, v472, a6, a7, a8);
									cpyb((cx.fp as u64).wrapping_add(17920), (cx.fp as u64).wrapping_add(22016), &v397, 8);
									cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(17920), &v397, 8);
									if v85 {
										v478 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(16 * r))));
										v480 = bsl_r(v397, cne_r(v478, splat((0i64 as i32) as u32)), splat(if v85 { u32::MAX } else { 0 }));
										v483 = v480;
										break 'b97;
									} else {
										v483 = splat(if v85 { u32::MAX } else { 0 });
										break 'b97;
									}
								}
								'b106: {
									v484 = v483;
									v485 = and_r(v397, v484);
									v486 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(14336)) as *const u32).add(16 * r))));
									v489 = and_r(v483, cne_r(v486, splat(4294967295u32 as u32)));
									v490 = and_r(v397, v489);
									v491 = any(&v490);
									if v491 {
										v493 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(14336)) as *const u32).add(16 * r))));
										v494 = add_r(v493, v385);
										v495 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
										v496 = add_r(v494, v495);
										v497 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
										ic5aab574a8154650(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v490, a5, v496, 0u32, v497);
										v499 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(14336)) as *const u32).add(16 * r))));
										v500 = add_r(v499, v385);
										v501 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
										v502 = add_r(v500, v501);
										v503 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(16 * r))));
										v505 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v506 = mul_r(splat(4u32 as u32), v502);
										{ let i = words1(v506); stj_u32(v490, v503, |j| ((0u64.wrapping_add((v505 as u64)).wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										ib1de856d83d93ed0(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v490, a5, v502, v503);
										break 'b106;
									} else {
										break 'b106;
									}
								}
								'b113: {
									v516 = cne_r(v461, splat(0u32 as u32));
									v517 = and_r(v397, v516);
									v518 = any(&v517);
									if v518 {
										'b114: {
											v521 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
											v523 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
											v524 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
											if ((v232 != 4294967295u32)) {
												v543 = a3;
												break 'b114;
											} else {
												v543 = 0u64;
												break 'b114;
											}
										}
										v544 = add_r(splat(v232 as u32), v386);
										v545 = ld_u32(((cx.fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
										v546 = add_r(v544, v545);
										v547 = ld_u32(((cx.fp as u64).wrapping_add(17664)) as *const u8, iota(0), 8);
										v549 = i87cd6c6f15f994b5(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v517, a0, v35, v521, v523, v524, v467, v543, v546, a4, add_r(v387, v547), v130);
										break 'b113;
									} else {
										break 'b113;
									}
								}
								v528 = fla((cx.fp as u64).wrapping_add(16644), 8);
								v529 = ld_u32(((cx.fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
								v531 = bsl_r(v397, add_r(v385, v529), v385);
								v532 = fla((cx.fp as u64).wrapping_add(17156), 8);
								v533 = ld_u32(((cx.fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
								v535 = bsl_r(v397, add_r(v386, v533), v386);
								v536 = fla((cx.fp as u64).wrapping_add(17668), 8);
								v537 = ld_u32(((cx.fp as u64).wrapping_add(17668)) as *const u8, iota(0), 8);
								v539 = bsl_r(v397, add_r(v387, v537), v387);
								if v398 {
									v551 = v384.wrapping_add(a7);
									(v383, v384, v385, v386, v387) = (v397, v551, v531, v535, v539);
									continue 'l65;
								} else {
									v390 = v539;
									break 'b73;
								}
							} else {
								v390 = v387;
								break 'b73;
							}
						} else {
							v390 = v387;
							break 'b73;
						}
					}
					v392 = (words1(v390)[first(&v3) & 15] as u32);
					v393 = i7046b51db5579c80(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, a4, v392, a6, a7, a8);
					return ;
				}
			}
		}
	}
}

/// `ch_kderived`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff544273093748d1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v10: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	'b3: {
		v0 = k;
		v10 = cne_r(a2, splat(4294967295u32 as u32));
		v13 = and_r(v10, clt_r(a3, splat(64u32 as u32)));
		v14 = and_r(v0, v13);
		v15 = bic_r(v0, v13);
		v17 = add_r(add_r(a2, splat(2712u32 as u32)), a3);
		v20 = ld_u8(base_on(&v14, 0u64.wrapping_add((a1 as u64))), ix_on(v14, v17), 1);
		v23 = and_r(cne_r(v20, splat(0u32 as u32)), splat(1));
		v24 = any(&v15);
		if v24 {
			v26 = ia549178c95e48606(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v15, a0, a4);
			v28 = bsl_r(v15, and_r(v26, splat(1)), v23);
			v31 = v28;
			break 'b3;
		} else {
			v31 = v23;
			break 'b3;
		}
	}
	return cne_r(v31, R([vdupq_n_u32(0); 1]));
}

/// `merge_enckeys`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff6eb7ff23f7bfdd(cx: Cx) {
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
	i947f53ca9af49b72(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_xpasses`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff7233ab1e5e960f(cx: Cx) {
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
	ie53200d0bae2ee16(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_xv`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff8ff7c0590e904a(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v26: u32;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	'b3: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v13 = 0i64;
		v15 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(272u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(276u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(280u64) as u64)) as *const u32).read_unaligned();
		v26 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a2)));
		v27 = add_r(a1, splat(v26 as u32));
		v30 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v0, v27), 1);
		v32 = ceq_r(v30, splat(1u32 as u32));
		v33 = and_r(v0, v32);
		v34 = any(&v33);
		if v34 {
			v36 = ib52d0d0680f4bb64(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v33, splat64(a0 as u64), a2);
			v37 = i69ba9fbf46d6675c(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v33, a0, v17, v19, v21, v23, v36);
			(v40, v41) = (v33, v37);
			break 'b3;
		} else {
			(v40, v41) = (v4, splat64(v13 as u64));
			break 'b3;
		}
	}
	'b6: {
		v42 = bic_r(v0, v40);
		v43 = any(&v42);
		if v43 {
			v45 = i1b636987f57f628d(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v42, a0, v27);
			v46 = bsl_w(v42, v45, v41);
			v49 = v46;
			break 'b6;
		} else {
			v49 = v41;
			break 'b6;
		}
	}
	return v49;
}

/// `po_rows`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iffbf90dacfc8c0e9(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	'b5: {
		v1 = k;
		v7 = fla((cx.fp as u64).wrapping_add(9216), 4);
		v8 = fla((cx.fp as u64).wrapping_add(9472), 4);
		v9 = iaa53f178508045ee(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a0, a1, splat(a2 as u32), v7, v8);
		v11 = ceq_r(v9, splat(4294967295u32 as u32));
		v12 = and_r(v1, v11);
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			'b6: {
				v16 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(9472)) as *const u32).add(16 * r))));
				v18 = cne_r(v16, splat(4294967295u32 as u32));
				v19 = and_r(v13, v18);
				v20 = bic_r(v13, v18);
				v21 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(9472)) as *const u32).add(16 * r))));
				v22 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(9216)) as *const u32).add(16 * r))));
				v23 = bsl_r(v20, v22, v21);
				v25 = ceq_r(v23, splat(4294967295u32 as u32));
				v26 = bic_r(v13, v25);
				v27 = any(&v26);
				if v27 {
					v32 = i5a01ade2bc39ade1(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v26, a0, v23, splat64(0u64 as u64), splat(0u32 as u32));
					v33 = bsl_w(v26, v32, splat64(0u64 as u64));
					v36 = v33;
					break 'b6;
				} else {
					v36 = splat64(0u64 as u64);
					break 'b6;
				}
			}
			v37 = bsl_w(v13, v36, splat64(0u64 as u64));
			v30 = v37;
			break 'b5;
		} else {
			v30 = splat64(0u64 as u64);
			break 'b5;
		}
	}
	return v30;
}


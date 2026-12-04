//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `k0_pass_keep_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i192db99ac02b27d4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v101: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v138: R<1>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v148: R<1>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	v6 = k;
	v36 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v56 = cne_r(a27, splat(0u32 as u32));
		v57 = and_r(v6, v56);
		v58 = bic_r(v6, v57);
		v59 = any(&v58);
		if v59 {
			'b9: {
				v63 = lda_u32(a3, v58);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = any(&v66);
				if v67 {
					v70 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v66, 176);
					v72 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(v72, v75, splat(0u32 as u32));
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v86 = any(&v82);
					if v86 {
						v91 = lda_u32(add64(a3, splat64(8u64 as u64)), v82);
						v93 = clt_r(v83, v91);
						v94 = and_r(v82, v93);
						v95 = any(&v94);
						if v95 {
							'b17: {
								v101 = mul_r(v83, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v104 = add64(splat64(a4 as u64), v103);
								v105 = add64(splat64(a5 as u64), v103);
								v106 = lda_u32(a3, v94);
								v111 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(32u32 as u32), v106), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v94);
								v112 = cne_r(v111, splat(0u32 as u32));
								v113 = v112;
								v114 = and_r(v94, v113);
								v115 = any(&v114);
								if v115 {
									v119 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v114, v101), 4);
									v120 = cne_r(v119, splat(0u32 as u32));
									v121 = v120;
									v122 = bic_r(v114, v121);
									v124 = ld_u32(base_on(&v122, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v122, v101), 4);
									v127 = bsl_r(v114, orr_r(v120, cne_r(v124, splat(0u32 as u32))), v84);
									v129 = bsl_r(v114, ceq_r(v127, R([vdupq_n_u32(0); 1])), v112);
									(v132, v133) = (v129, v127);
									break 'b17;
								} else {
									(v132, v133) = (v112, v84);
									break 'b17;
								}
							}
							'b20: {
								v134 = v132;
								v135 = and_r(v94, v134);
								v136 = any(&v135);
								if v136 {
									v138 = lda_u32(a3, v135);
									v142 = add64(v104, mul64(cat_w(add_r(splat(160u32 as u32), v138), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v143 = lda_u32(v142, v135);
									sta_u32(v142, v135, add_r(v143, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v148 = bic_r(v94, v134);
								if v136 {
									v150 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v135, 176);
									v152 = bsl_r(v135, splat(1u32 as u32), v85);
									v155 = v152;
									break 'b23;
								} else {
									v155 = v85;
									break 'b23;
								}
							}
							v156 = bsl_r(v148, splat(0u32 as u32), v155);
							v157 = (l64(v104)[first(&v94)] as u64);
							v158 = (words1(v156)[first(&v94)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
							v160 = bic_r(v94, v57);
							v161 = any(&v160);
							if v161 {
								v164 = bsl_r(v160, add_r(v83, splat(1u32 as u32)), v83);
								(v82, v83, v84, v85) = (v160, v164, v133, v156);
								continue 'l9;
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
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i38dace3ef8c1389e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `ch_rule_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i19818a32f43e3fdb(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v11: R<2>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	'b5: {
		v0 = k;
		v5 = (l64(a0)[first(&v0)] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			'b6: {
				v11 = add64(a0, splat64(176u64 as u64));
				v12 = lda_u32(v11, v0);
				v13 = ceq_r(v12, splat(4294967295u32 as u32));
				v14 = v13;
				v15 = bic_r(v0, v14);
				v16 = any(&v15);
				if v16 {
					v22 = lda_u32(v11, v15);
					v23 = i806f05a96d054f16(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v15, a0, v22);
					v25 = bsl_r(v15, cge_r(a1, v23), v13);
					v28 = v25;
					break 'b6;
				} else {
					v28 = v13;
					break 'b6;
				}
			}
			'b9: {
				v29 = v28;
				v30 = bic_r(v0, v29);
				v31 = any(&v30);
				if v31 {
					v33 = lda_u32(v11, v30);
					v34 = i221083ca9faad13f(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v30, a0, v33, a1);
					v36 = bsl_r(v30, ceq_r(v34, R([vdupq_n_u32(0); 1])), v28);
					v39 = v36;
					break 'b9;
				} else {
					v39 = v28;
					break 'b9;
				}
			}
			v40 = v39;
			v41 = and_r(v0, v40);
			v42 = bic_r(v0, v41);
			v43 = bsl_r(v42, a1, splat(4294967295u32 as u32));
			v20 = v43;
			break 'b5;
		} else {
			v18 = i084fe97c0116720b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v5, a1);
			v20 = v18;
			break 'b5;
		}
	}
	return v20;
}

/// `ch_single`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i19f96b0af2483977(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v9: bool;
	let mut v10: i64;
	let mut v11: R<1>;
	let mut v21: u32;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v56: u32;
	let mut v58: R<2>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v40: R<1>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<2>;
	let mut v84: R<1>;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<2>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	v4 = k;
	v9 = false;
	v10 = 0i64;
	v11 = R([vdupq_n_u32(0); 1]);
	v21 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v22 = i921358e3540ef149(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v4, a0, a2, a3, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
	(v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34) = (v4, v22, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat64(v10 as u64), v11, splat(if v9 { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat(if false { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v35 = any(&v24);
			if v35 {
				v44 = cne_r(v25, splat(4294967295u32 as u32));
				v45 = and_r(v24, v44);
				v46 = any(&v45);
				if v46 {
					'b11: {
						v49 = icc7208cc5994c874(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v45, a0, splat(v21 as u32), v25, splat(2u32 as u32));
						v50 = bsl_w(v45, v49, v26);
						v51 = icc7208cc5994c874(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v45, a0, splat(v21 as u32), v25, splat(3u32 as u32));
						v52 = bsl_w(v45, v51, v27);
						v53 = bsl_r(v45, splat(if false { u32::MAX } else { 0 }), v28);
						v54 = icc7208cc5994c874(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v45, a0, splat(v21 as u32), v25, splat(4u32 as u32));
						v56 = (((a1.wrapping_add(412u64) as u64)) as *const u32).read_unaligned();
						v58 = bsl_w(v45, splat64(((v56 as i64)) as u64), v29);
						v60 = eq64(v54, v58);
						v61 = and_r(v45, v60);
						v62 = bic_r(v45, v61);
						v63 = bic_r(v62, v30);
						v64 = any(&v63);
						if v64 {
							v67 = icc7208cc5994c874(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v63, a0, splat(v21 as u32), v25, splat(5u32 as u32));
							v68 = i364614792984b256(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v63, a0, a2, a3, v50, v52);
							v69 = i84b340e7d997daa9(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v63, splat64(a1 as u64), v67, v68);
							v71 = ceq_r(v69, splat(4294967295u32 as u32));
							v72 = and_r(v63, v71);
							v73 = bsl_r(v72, splat(if false { u32::MAX } else { 0 }), v31);
							v74 = orr_r(v30, v72);
							v75 = bic_r(v63, v61);
							v76 = bic_r(v75, v74);
							v77 = any(&v76);
							if v77 {
								v88 = i4a6a61340aecfc78(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v76, a0, a2, a3, v50, v52, splat(0u32 as u32));
								v90 = ceq_r(v88, splat(4294967295u32 as u32));
								v91 = and_r(v76, v90);
								v92 = bsl_r(v91, splat(if false { u32::MAX } else { 0 }), v73);
								v93 = orr_r(v74, v91);
								v94 = bic_r(v76, v61);
								v95 = bic_r(v94, v93);
								v96 = any(&v95);
								if v96 {
									v99 = cat_w(v88, R([vdupq_n_u32(0); 1]));
									v100 = fla(cx.fp as u64 + 9472, 8);
									v101 = i3ce6542ec9f25fce(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v95, splat64(a0 as u64), a2, v99, v100);
									v103 = cne_r(v101, splat(1u32 as u32));
									v104 = and_r(v95, v103);
									v105 = bsl_r(v104, splat(if false { u32::MAX } else { 0 }), v92);
									v106 = orr_r(v93, v104);
									v107 = bic_r(v95, v61);
									v108 = bic_r(v107, v106);
									v109 = v32;
									v110 = and_r(v108, v109);
									v111 = ld64n((cx.fp as u64 + 9472) as u64);
									v114 = and_r(v32, ne64(v33, v111));
									v115 = and_r(v108, v114);
									v116 = bsl_r(v115, splat(if false { u32::MAX } else { 0 }), v105);
									v117 = orr_r(v106, v115);
									v118 = bic_r(v108, v61);
									v119 = bic_r(v118, v117);
									v120 = bsl_r(v119, splat(if true { u32::MAX } else { 0 }), v34);
									v121 = bsl_r(v119, splat(if true { u32::MAX } else { 0 }), v32);
									v122 = ld64n((cx.fp as u64 + 9472) as u64);
									v123 = bsl_w(v119, v122, v33);
									(v80, v81, v82, v83, v84) = (v117, v116, v121, v123, v120);
									break 'b11;
								} else {
									(v80, v81, v82, v83, v84) = (v93, v92, v32, v33, v34);
									break 'b11;
								}
							} else {
								(v80, v81, v82, v83, v84) = (v74, v73, v32, v33, v34);
								break 'b11;
							}
						} else {
							(v80, v81, v82, v83, v84) = (v30, v31, v32, v33, v34);
							break 'b11;
						}
					}
					v85 = bic_r(v45, v80);
					v86 = any(&v85);
					if v86 {
						v126 = i921358e3540ef149(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v85, a0, a2, a3, v53, v50, v52);
						v127 = bsl_r(v85, v126, v25);
						(v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34) = (v85, v127, v50, v52, v53, v58, v80, v81, v82, v83, v84);
						continue 'l1;
					} else {
						(v37, v38, v39) = (v80, v84, v81);
						break 'b6;
					}
				} else {
					(v37, v38, v39) = (v30, v34, v31);
					break 'b6;
				}
			} else {
				(v37, v38, v39) = (v30, v34, v31);
				break 'b6;
			}
		}
		v40 = bic_r(v4, v37);
		return bsl_r(v40, v38, v39);
	}
}

/// `consolidate_encruns_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a84fe726277f0e3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v43: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v57: u32;
	let mut v61: u64;
	let mut v64: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v75: R<1>;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v91: R<1>;
	let mut v103: R<1>;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v104: R<1>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v119: u64;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v127: R<2>;
	let mut v131: R<2>;
	let mut v135: u32;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v139: u32;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v146: R<2>;
	let mut v147: u64;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u64;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v159: R<2>;
	let mut v163: R<2>;
	let mut v167: R<2>;
	let mut v168: u64;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: u64;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: u64;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v186: R<2>;
	let mut v190: R<2>;
	v5 = k;
	v43 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64 + 7936);
	v48 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64 + 73216);
	{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v48 as u64) as *mut u8, 176); }
	{ let f = [(v48 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v47 as u64) as *mut u8, 176); }
	v53 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v57 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, v53);
			v61 = a1.wrapping_add((((v53.wrapping_mul(v43) as u64)).wrapping_mul(4u64)));
			v64 = a2.wrapping_add(((v53.wrapping_mul(v45) as u64)));
			v70 = ((v53.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v71 = a4.wrapping_add(v70);
			v72 = a5.wrapping_add(v70);
			v75 = add_r(splat(a27.wrapping_sub(v57).wrapping_mul(16u32) as u32), a28);
			v80 = (((v71.wrapping_add((((0u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v81 = cge_r(v75, splat(v80 as u32));
			v82 = v81;
			v83 = bic_r(v5, v82);
			v84 = any(&v83);
			if v84 {
				'b8: {
					v87 = (((v72.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v88 = (v87 != 0u32);
					if v88 {
						v103 = splat(if v88 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v99 = (((v72.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v101 = bsl_r(v83, splat(if ((v99 != 0u32)) { u32::MAX } else { 0 }), splat(if v88 { u32::MAX } else { 0 }));
						v103 = v101;
						break 'b8;
					}
				}
				v104 = bsl_r(v83, v103, v81);
				v91 = v104;
				break 'b7;
			} else {
				v91 = v81;
				break 'b7;
			}
		}
		v92 = v91;
		v93 = and_r(v5, v92);
		v94 = bic_r(v5, v93);
		v95 = any(&v94);
		if v95 {
			'b13: {
				v106 = fla(cx.fp as u64 + 19968, 208);
				v107 = fla(cx.fp as u64 + 26624, 208);
				i9a4b7297137c0c57(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v47, v61, v64, true);
				v109 = fla(cx.fp as u64 + 75776, 208);
				cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 75776), iota(0), 208), &v94, 208);
				cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v94, 208);
				v112 = fla(cx.fp as u64 + 33280, 64);
				v113 = v61.wrapping_add(4u64);
				v114 = (((v113 as u64)) as *const u32).read_unaligned();
				v115 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v47, splat(v114 as u32));
				v116 = fla(cx.fp as u64 + 20172, 208);
				v117 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v118 = fla(cx.fp as u64 + 35328, 64);
				v119 = (l64(v115)[first(&v94)] as u64);
				v121 = eq64(v115, splat64(v119 as u64));
				v122 = bic_r(v94, v121);
				v123 = any(&v122);
				if v123 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v115, v117);
					v127 = fla(cx.fp as u64 + 59392, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 59392), iota(0), 64), &v94, 64);
					break 'b13;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v119, v117);
					v131 = fla(cx.fp as u64 + 59392, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 59392), iota(0), 64), &v94, 64);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v94, 64);
				v135 = (((v113 as u64)) as *const u32).read_unaligned();
				v136 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v47, splat(v135 as u32));
				v137 = fla(cx.fp as u64 + 37632, 104);
				v139 = (((v61.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v140 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v47, splat(v139 as u32));
				v141 = fla(cx.fp as u64 + 56320, 64);
				cpy(at((cx.fp as u64 + 56320), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v94, 64);
				v143 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 64);
				v145 = lda_u32(add64(v143, splat64(4u64 as u64)), v94);
				v146 = fla(cx.fp as u64 + 40960, 104);
				v147 = (l64(v140)[first(&v94)] as u64);
				v149 = eq64(v140, splat64(v147 as u64));
				v150 = bic_r(v94, v149);
				v151 = (l64(v106)[first(&v94)] as u64);
				v153 = eq64(v106, splat64(v151 as u64));
				v154 = bic_r(v94, v153);
				v155 = orr_r(v150, v154);
				v156 = any(&v155);
				if v156 {
					iea75c9095b1e2fb3(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v140, v106, v145);
					v159 = fla(cx.fp as u64 + 81920, 104);
					cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 81920), iota(0), 104), &v94, 104);
					break 'b16;
				} else {
					ic23d58b507615ccd(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v147, v151, v145);
					v163 = fla(cx.fp as u64 + 81920, 104);
					cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 81920), iota(0), 104), &v94, 104);
					break 'b16;
				}
			}
			'b19: {
				cpy(at((cx.fp as u64 + 37632), iota(0), 104), at((cx.fp as u64 + 40960), iota(0), 104), &v94, 104);
				v167 = fla(cx.fp as u64 + 44288, 352);
				v168 = (l64(v112)[first(&v94)] as u64);
				v170 = eq64(v112, splat64(v168 as u64));
				v171 = bic_r(v94, v170);
				v172 = orr_r(v154, v171);
				v173 = (l64(v136)[first(&v94)] as u64);
				v175 = eq64(v136, splat64(v173 as u64));
				v176 = bic_r(v94, v175);
				v177 = orr_r(v172, v176);
				v178 = (l64(v137)[first(&v94)] as u64);
				v180 = eq64(v137, splat64(v178 as u64));
				v181 = bic_r(v94, v180);
				v182 = orr_r(v177, v181);
				v183 = any(&v182);
				if v183 {
					ia7de1ffda967d1d5(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v106, v112, v136, v137);
					v186 = fla(cx.fp as u64 + 87552, 352);
					cpy(at((cx.fp as u64 + 44288), iota(0), 352), at((cx.fp as u64 + 87552), iota(0), 352), &v94, 352);
					break 'b19;
				} else {
					ib98b3f0be987ad79(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v151, v168, v173, v178);
					v190 = fla(cx.fp as u64 + 87552, 352);
					cpy(at((cx.fp as u64 + 44288), iota(0), 352), at((cx.fp as u64 + 87552), iota(0), 352), &v94, 352);
					break 'b19;
				}
			}
			id7a24d0c82a72eb5(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v167, v75);
			return ;
		} else {
			return ;
		}
	}
}

/// `cache_index_room`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ad8c7c19faa572f(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u32;
	let mut v22: u32;
	let mut v20: u32;
	let mut v23: u32;
	let mut v25: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u32;
	let mut v39: u32;
	let mut v37: u32;
	let mut v45: u32;
	let mut v49: u32;
	let mut v51: u32;
	'b3: {
		v2 = k;
		v11 = a0.wrapping_add(360u64);
		v12 = (((v11 as u64)) as *const u64).read_unaligned();
		v13 = (v12 as u32);
		if ((v13 == 0u32)) {
			v22 = 0u32;
			break 'b3;
		} else {
			v20 = (((a0.wrapping_add(((v13.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v22 = v20;
			break 'b3;
		}
	}
	'b6: {
		v23 = 2u32.wrapping_mul(v22);
		v25 = (((a0.wrapping_add(368u64) as u64)) as *const u64).read_unaligned();
		v28 = 2u32.wrapping_mul((((v25 as u32)).wrapping_add(1u32)));
		v29 = (((v11 as u64)) as *const u64).read_unaligned();
		v30 = (v29 as u32);
		if ((v30 == 0u32)) {
			v39 = 0u32;
			break 'b6;
		} else {
			v37 = (((a0.wrapping_add(((v30.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v39 = v37;
			break 'b6;
		}
	}
	'b11: {
		if ((v28 > v39)) {
			'b12: {
				if ((v23 > 16u32)) {
					v49 = v23;
					break 'b12;
				} else {
					v49 = 16u32;
					break 'b12;
				}
			}
			v51 = 32u32.wrapping_add(4u32.wrapping_mul(v49));
			v45 = v51;
			break 'b11;
		} else {
			v45 = 0u32;
			break 'b11;
		}
	}
	return v45;
}

/// `kill_rank`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b21656e8074bc51(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v23: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	v1 = k;
	v7 = 0u32;
	v10 = and_r(a2, splat(((!63u32)) as u32));
	v11 = add_r(v10, splat(64u32 as u32));
	v13 = clt_r(v11, a1);
	v14 = bic_r(v1, v13);
	v15 = bsl_r(v14, a1, v11);
	(v17, v18, v19, v20) = (v1, v10, splat(v7 as u32), v10);
	'l1: loop {
		'b6: {
			v21 = any(&v17);
			if v21 {
				v26 = clt_r(v18, v15);
				v27 = and_r(v17, v26);
				v28 = any(&v27);
				if v28 {
					'b9: {
						v31 = cne_r(v18, a2);
						v32 = v31;
						v33 = and_r(v27, v32);
						v34 = any(&v33);
						if v34 {
							v37 = i4cfd90d907d7be76(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v33, a0, v18, a2);
							v38 = bsl_r(v33, v37, v31);
							v41 = v38;
							break 'b9;
						} else {
							v41 = v31;
							break 'b9;
						}
					}
					v42 = v41;
					v43 = and_r(v27, v42);
					v44 = bic_r(v27, v42);
					v46 = bsl_r(v44, splat(0u32 as u32), bsl_r(v43, splat(1u32 as u32), v19));
					v48 = bsl_r(v27, add_r(v20, v46), v20);
					if v28 {
						v51 = bsl_r(v27, add_r(v18, splat(1u32 as u32)), v18);
						(v17, v18, v19, v20) = (v27, v51, v46, v48);
						continue 'l1;
					} else {
						v23 = v48;
						break 'b6;
					}
				} else {
					v23 = v20;
					break 'b6;
				}
			} else {
				v23 = v20;
				break 'b6;
			}
		}
		return v23;
	}
}

/// `consolidate_pscan_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b7036e322618cea(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v37: u32;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	'b3: {
		v2 = k;
		v9 = fla(cx.fp as u64 + 7424, 208);
		v10 = fla(cx.fp as u64 + 14080, 208);
		i9a4b7297137c0c57(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, a1, a2, true);
		v12 = fla(cx.fp as u64 + 45056, 208);
		cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 45056), iota(0), 208), &v2, 208);
		cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v2, 208);
		v15 = fla(cx.fp as u64 + 20736, 64);
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, splat(v17 as u32));
		v19 = fla(cx.fp as u64 + 7628, 208);
		v20 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v21 = fla(cx.fp as u64 + 22784, 64);
		v22 = (l64(v18)[first(&v2)] as u64);
		v24 = eq64(v18, splat64(v22 as u64));
		v25 = bic_r(v2, v24);
		v26 = any(&v25);
		if v26 {
			i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v18, v20);
			v29 = fla(cx.fp as u64 + 28672, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v2, 64);
			break 'b3;
		} else {
			i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, v22, v20);
			v33 = fla(cx.fp as u64 + 28672, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v2, 64);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v2, 64);
	v37 = (((v16 as u64)) as *const u32).read_unaligned();
	v38 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v2, a0, splat(v37 as u32));
	v39 = fla(cx.fp as u64 + 25600, 64);
	cpy(at((cx.fp as u64 + 25600), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
	v41 = ld_u64(((cx.fp as u64 + 25600)) as *const u8, iota(0), 64);
	v43 = lda_u32(add64(v41, splat64(8u64 as u64)), v2);
	v45 = cne_r(v43, splat(0u32 as u32));
	v46 = bic_r(v2, v45);
	return bsl_r(v46, splat(1u32 as u32), splat(0u32 as u32));
}

/// `merge_encplan_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1b9ec50ab735f974(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v37: u32;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: u32;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: R<2>;
	let mut v65: R<2>;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	'b3: {
		v2 = k;
		v9 = fla(cx.fp as u64 + 7424, 208);
		v10 = fla(cx.fp as u64 + 14080, 208);
		i9a4b7297137c0c57(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, a1, a2, false);
		v12 = fla(cx.fp as u64 + 51712, 208);
		cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 51712), iota(0), 208), &v2, 208);
		cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v2, 208);
		v15 = fla(cx.fp as u64 + 20736, 64);
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v17 as u32));
		v19 = fla(cx.fp as u64 + 7628, 208);
		v20 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v21 = fla(cx.fp as u64 + 22784, 64);
		v22 = (l64(v18)[first(&v2)] as u64);
		v24 = eq64(v18, splat64(v22 as u64));
		v25 = bic_r(v2, v24);
		v26 = any(&v25);
		if v26 {
			i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v18, v20);
			v29 = fla(cx.fp as u64 + 35328, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v2, 64);
			break 'b3;
		} else {
			i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v22, v20);
			v33 = fla(cx.fp as u64 + 35328, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v2, 64);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v2, 64);
		v37 = (((v16 as u64)) as *const u32).read_unaligned();
		v38 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v37 as u32));
		v39 = fla(cx.fp as u64 + 25088, 104);
		v41 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v42 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v41 as u32));
		v43 = fla(cx.fp as u64 + 32256, 64);
		cpy(at((cx.fp as u64 + 32256), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
		v45 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
		v47 = lda_u32(add64(v45, splat64(4u64 as u64)), v2);
		v48 = fla(cx.fp as u64 + 28416, 104);
		v49 = (l64(v42)[first(&v2)] as u64);
		v51 = eq64(v42, splat64(v49 as u64));
		v52 = bic_r(v2, v51);
		v53 = (l64(v9)[first(&v2)] as u64);
		v55 = eq64(v9, splat64(v53 as u64));
		v56 = bic_r(v2, v55);
		v57 = orr_r(v52, v56);
		v58 = any(&v57);
		if v58 {
			iea75c9095b1e2fb3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v42, v9, v47);
			v61 = fla(cx.fp as u64 + 57856, 104);
			cpy(at((cx.fp as u64 + 28416), iota(0), 104), at((cx.fp as u64 + 57856), iota(0), 104), &v2, 104);
			break 'b6;
		} else {
			ic23d58b507615ccd(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v49, v53, v47);
			v65 = fla(cx.fp as u64 + 57856, 104);
			cpy(at((cx.fp as u64 + 28416), iota(0), 104), at((cx.fp as u64 + 57856), iota(0), 104), &v2, 104);
			break 'b6;
		}
	}
	cpy(at((cx.fp as u64 + 25088), iota(0), 104), at((cx.fp as u64 + 28416), iota(0), 104), &v2, 104);
	cpy(at((cx.fp as u64 + 32256), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
	v70 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
	v72 = lda_u32(add64(v70, splat64(8u64 as u64)), v2);
	v74 = cne_r(v72, splat(0u32 as u32));
	v75 = bic_r(v2, v74);
	v76 = fla(cx.fp as u64 + 25188, 104);
	v77 = ld_u32(((cx.fp as u64 + 25188)) as *const u8, iota(0), 104);
	v79 = cne_r(v77, splat(0u32 as u32));
	v80 = bic_r(v75, v79);
	return bsl_r(v75, bsl_r(v80, splat(0u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
}

/// `wave_head_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1bdbf413b3a3c888(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v101: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v138: R<1>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v148: R<1>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	v6 = k;
	v36 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v56 = cne_r(a27, splat(0u32 as u32));
		v57 = and_r(v6, v56);
		v58 = bic_r(v6, v57);
		v59 = any(&v58);
		if v59 {
			'b9: {
				v63 = lda_u32(a3, v58);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = any(&v66);
				if v67 {
					v70 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v66, 176);
					v72 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(v72, v75, splat(0u32 as u32));
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v86 = any(&v82);
					if v86 {
						v91 = lda_u32(add64(a3, splat64(8u64 as u64)), v82);
						v93 = clt_r(v83, v91);
						v94 = and_r(v82, v93);
						v95 = any(&v94);
						if v95 {
							'b17: {
								v101 = mul_r(v83, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v104 = add64(splat64(a4 as u64), v103);
								v105 = add64(splat64(a5 as u64), v103);
								v106 = lda_u32(a3, v94);
								v111 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(32u32 as u32), v106), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v94);
								v112 = cne_r(v111, splat(0u32 as u32));
								v113 = v112;
								v114 = and_r(v94, v113);
								v115 = any(&v114);
								if v115 {
									v119 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v114, v101), 4);
									v120 = cne_r(v119, splat(0u32 as u32));
									v121 = v120;
									v122 = bic_r(v114, v121);
									v124 = ld_u32(base_on(&v122, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v122, v101), 4);
									v127 = bsl_r(v114, orr_r(v120, cne_r(v124, splat(0u32 as u32))), v84);
									v129 = bsl_r(v114, ceq_r(v127, R([vdupq_n_u32(0); 1])), v112);
									(v132, v133) = (v129, v127);
									break 'b17;
								} else {
									(v132, v133) = (v112, v84);
									break 'b17;
								}
							}
							'b20: {
								v134 = v132;
								v135 = and_r(v94, v134);
								v136 = any(&v135);
								if v136 {
									v138 = lda_u32(a3, v135);
									v142 = add64(v104, mul64(cat_w(add_r(splat(160u32 as u32), v138), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v143 = lda_u32(v142, v135);
									sta_u32(v142, v135, add_r(v143, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v148 = bic_r(v94, v134);
								if v136 {
									v150 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v135, 176);
									v152 = bsl_r(v135, splat(1u32 as u32), v85);
									v155 = v152;
									break 'b23;
								} else {
									v155 = v85;
									break 'b23;
								}
							}
							v156 = bsl_r(v148, splat(0u32 as u32), v155);
							v157 = (l64(v104)[first(&v94)] as u64);
							v158 = (words1(v156)[first(&v94)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
							v160 = bic_r(v94, v57);
							v161 = any(&v160);
							if v161 {
								v164 = bsl_r(v160, add_r(v83, splat(1u32 as u32)), v83);
								(v82, v83, v84, v85) = (v160, v164, v133, v156);
								continue 'l9;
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
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		idcb12620026ea1d1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `wv_level`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c311b6b4d9b76b0(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v12: R<1>;
	let mut v16: u32;
	let mut v19: i64;
	let mut v32: bool;
	let mut v33: u64;
	let mut v34: u64;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: u64;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v75: R<1>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<2>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v130: bool;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v132: R<2>;
	let mut v141: R<1>;
	let mut v143: R<2>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v133: R<2>;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<2>;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<2>;
	let mut v194: R<1>;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v431: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v210: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v241: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v259: R<1>;
	let mut v265: R<1>;
	let mut v267: R<1>;
	let mut v269: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v297: R<2>;
	let mut v298: R<1>;
	let mut v301: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v323: R<1>;
	let mut v325: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: bool;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<2>;
	let mut v338: R<1>;
	let mut v343: R<1>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: R<1>;
	let mut v357: bool;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: bool;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v378: R<2>;
	let mut v380: R<1>;
	let mut v385: R<1>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: R<2>;
	let mut v399: bool;
	let mut v401: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v411: R<1>;
	let mut v414: R<1>;
	let mut v416: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	'b4: {
		v5 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v16 = 0u32;
		v19 = 0i64;
		v32 = false;
		v33 = 0u64;
		v34 = (l64(a0)[first(&v5)] as u64);
		v36 = eq64(a0, splat64(v34 as u64));
		v37 = bic_r(v5, v36);
		v38 = (l64(a1)[first(&v5)] as u64);
		v40 = eq64(a1, splat64(v38 as u64));
		v41 = bic_r(v5, v40);
		v42 = orr_r(v37, v41);
		v43 = (l64(a2)[first(&v5)] as u64);
		v45 = eq64(a2, splat64(v43 as u64));
		v46 = bic_r(v5, v45);
		v47 = orr_r(v42, v46);
		v48 = (l64(a3)[first(&v5)] as u64);
		v50 = eq64(a3, splat64(v48 as u64));
		v51 = bic_r(v5, v50);
		v52 = orr_r(v47, v51);
		v53 = (l64(a4)[first(&v5)] as u64);
		v55 = eq64(a4, splat64(v53 as u64));
		v56 = bic_r(v5, v55);
		v57 = orr_r(v52, v56);
		v58 = any(&v57);
		if v58 {
			v60 = add64(a4, splat64(324u64 as u64));
			v61 = lda_u32(v60, v5);
			v68 = lda_u32(add64(a4, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v61, a5), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v5);
			v70 = lda_u32(add64(a1, splat64(488u64 as u64)), v5);
			v75 = lda_u32(add64(a1, cat_w(add_r(v70, mul_r(splat(4u32 as u32), v68)), R([vdupq_n_u32(0); 1]))), v5);
			v79 = lda_u32(add64(a1, cat_w(add_r(v75, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v5);
			v80 = fla(cx.fp as u64 + 8704, 256);
			v81 = fla(cx.fp as u64 + 35840, 256);
			cpy(at((cx.fp as u64 + 35840), iota(0), 256), l64(a0), &v5, 176);
			v83 = fla(cx.fp as u64 + 36016, 256);
			{ let i = words1(iota(0)); stj_u64(v5, a1, |j| (((cx.fp as u64 + 36016)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
			v85 = fla(cx.fp as u64 + 36024, 256);
			{ let i = words1(iota(0)); stj_u64(v5, a2, |j| (((cx.fp as u64 + 36024)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
			v87 = fla(cx.fp as u64 + 36032, 256);
			{ let i = words1(iota(0)); stj_u64(v5, a4, |j| (((cx.fp as u64 + 36032)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
			v89 = fla(cx.fp as u64 + 36040, 256);
			{ let i = words1(iota(0)); stj_u32(v5, a5, |j| (((cx.fp as u64 + 36040)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
			cpy(at((cx.fp as u64 + 35840).wrapping_add(208u64), iota(0), 256), l64(a3), &v5, 48);
			v93 = fla(cx.fp as u64 + 44032, 256);
			cpy(at((cx.fp as u64 + 44032), iota(0), 256), at((cx.fp as u64 + 35840), iota(0), 256), &v5, 256);
			v95 = fla(cx.fp as u64 + 16896, 256);
			cpy(at((cx.fp as u64 + 16896), iota(0), 256), at((cx.fp as u64 + 44032), iota(0), 256), &v5, 256);
			cpy(at((cx.fp as u64 + 8704), iota(0), 256), at((cx.fp as u64 + 16896), iota(0), 256), &v5, 256);
			(v103, v104, v105, v106, v107, v108, v109, v110, v111, v112, v113, v114, v115, v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127, v128, v129) = (v5, splat(0u32 as u32), splat(v16 as u32), splat(if v32 { u32::MAX } else { 0 }), v12, splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(if v32 { u32::MAX } else { 0 }), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat64(v33 as u64), splat(v16 as u32), splat64(v19 as u64), splat64(v33 as u64), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat64((0i64 as i64) as u64));
			'l3: loop {
				'b9: {
					v130 = any(&v103);
					if v130 {
						v136 = clt_r(v104, v79);
						v137 = and_r(v103, v136);
						v138 = any(&v137);
						if v138 {
							'b14: {
								v141 = ia40d695ef8e57a18(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v137, a1, v68, v104);
								v143 = add64(a1, cat_w(v141, R([vdupq_n_u32(0); 1])));
								v144 = lda_u32(v143, v137);
								v145 = bsl_r(v137, v144, v105);
								v146 = ceq_r(v145, splat(6u32 as u32));
								v149 = bsl_r(v137, orr_r(v146, ceq_r(v145, splat(8u32 as u32))), v106);
								v150 = v149;
								v151 = and_r(v137, v150);
								v152 = orr_r(v107, v151);
								v153 = bic_r(v137, v152);
								v154 = any(&v153);
								if v154 {
									'b15: {
										v159 = add64(a1, cat_w(add_r(v141, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
										v160 = lda_u32(v159, v153);
										v161 = bsl_r(v153, v160, v108);
										v162 = ceq_r(v161, splat(4294967295u32 as u32));
										v163 = v162;
										v164 = bic_r(v153, v163);
										v165 = any(&v164);
										if v165 {
											v194 = lda_u32(add64(a1, cat_w(add_r(v141, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v164);
											v196 = bsl_r(v164, and_r(v194, splat(255u32 as u32)), v109);
											v198 = bsl_r(v164, cne_r(v196, splat(255u32 as u32)), v162);
											(v201, v202) = (v198, v196);
											break 'b15;
										} else {
											(v201, v202) = (v162, v109);
											break 'b15;
										}
									}
									'b20: {
										v203 = v201;
										v204 = bic_r(v153, v203);
										v205 = any(&v204);
										if v205 {
											v207 = lda_u32(v143, v204);
											v208 = bsl_r(v204, v207, v110);
											v210 = bsl_r(v204, ceq_r(v208, splat(7u32 as u32)), v201);
											(v213, v214) = (v210, v208);
											break 'b20;
										} else {
											(v213, v214) = (v201, v110);
											break 'b20;
										}
									}
									v215 = v213;
									v216 = and_r(v153, v215);
									v217 = bic_r(v153, v216);
									v218 = any(&v217);
									if v218 {
										'b25: {
											v223 = lda_u32(add64(a1, cat_w(add_r(v141, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v217);
											v224 = bsl_r(v217, v223, v111);
											v225 = i0edc04eb6a76f480(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v217, a2, v224);
											v226 = ceq_r(v225, splat(4294967295u32 as u32));
											v227 = v226;
											v228 = bic_r(v217, v227);
											v229 = any(&v228);
											if v229 {
												v238 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v225), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v228);
												v239 = bsl_r(v228, v238, v112);
												v241 = bsl_r(v228, ceq_r(v239, splat(4294967295u32 as u32)), v226);
												(v244, v245) = (v241, v239);
												break 'b25;
											} else {
												(v244, v245) = (v226, v112);
												break 'b25;
											}
										}
										'b28: {
											v246 = v244;
											v247 = bic_r(v217, v246);
											v248 = any(&v247);
											if v248 {
												v256 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v225), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v247);
												v257 = bsl_r(v247, v256, v113);
												v259 = lda_u32(add64(a2, splat64(324u64 as u64)), v247);
												v265 = lda_u32(add64(a2, cat_w(add_r(add_r(v259, mul_r(splat(128u32 as u32), v257)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v247);
												v267 = bsl_r(v247, cne_r(v265, splat(0u32 as u32)), v114);
												v269 = bsl_r(v247, ceq_r(v267, R([vdupq_n_u32(0); 1])), v244);
												(v272, v273, v274) = (v269, v257, v267);
												break 'b28;
											} else {
												(v272, v273, v274) = (v244, v113, v114);
												break 'b28;
											}
										}
										v275 = v272;
										v276 = and_r(v217, v275);
										v277 = orr_r(v216, v276);
										v278 = bic_r(v217, v152);
										v279 = bic_r(v278, v277);
										v280 = any(&v279);
										if v280 {
											'b33: {
												v282 = lda_u32(v159, v279);
												v283 = bsl_r(v279, v282, v115);
												v284 = add_r(splat(4u32 as u32), v283);
												v285 = lda_u32(v60, v279);
												v286 = bsl_r(v279, v285, v116);
												v291 = bsl_r(v279, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v286, a5), v284))), v117);
												v294 = lda_u32(add64(a4, cat_w(v291, R([vdupq_n_u32(0); 1]))), v279);
												v297 = add64(a1, cat_w(add_r(v141, splat(12u32 as u32)), R([vdupq_n_u32(0); 1])));
												v298 = lda_u32(v297, v279);
												v301 = bsl_r(v279, and_r(R(core::array::from_fn(|r| vshlq_u32(v298.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v118);
												v303 = ceq_r(v301, splat(2u32 as u32));
												v304 = and_r(v279, v303);
												v305 = bic_r(v279, v303);
												v306 = any(&v304);
												if v306 {
													v309 = i30c6e2184892dbae(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v304, a2, a3, v225);
													v310 = bsl_r(v304, v309, v119);
													v313 = v310;
													break 'b33;
												} else {
													v313 = v119;
													break 'b33;
												}
											}
											'b36: {
												v314 = bsl_r(v305, splat(4294967295u32 as u32), v313);
												v315 = ceq_r(v314, splat(4294967295u32 as u32));
												v318 = and_r(v315, cne_r(and_r(v294, splat(2147483648u32 as u32)), splat(0u32 as u32)));
												v319 = v318;
												v320 = and_r(v279, v319);
												v321 = any(&v320);
												if v321 {
													v323 = ia662f2caeddb5c7a(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v320, a2, a3, v225);
													v325 = bsl_r(v320, cne_r(v323, splat(4294967295u32 as u32)), v318);
													v328 = v325;
													break 'b36;
												} else {
													v328 = v318;
													break 'b36;
												}
											}
											'b39: {
												v329 = v328;
												v330 = and_r(v279, v329);
												v331 = bic_r(v279, v329);
												v332 = any(&v330);
												if v332 {
													v334 = ia662f2caeddb5c7a(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v330, a2, a3, v225);
													v335 = ia662f2caeddb5c7a(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v330, a2, a3, v225);
													v336 = lda_u64(a3, v330);
													v338 = lda_u32(add64(a3, splat64(24u64 as u64)), v330);
													v343 = lda_u32(add64(v336, mul64(cat_w(add_r(v338, v335), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v330);
													v344 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v330, a0, v343);
													v345 = bsl_w(v330, v344, v120);
													v347 = lda_u32(add64(v345, splat64(344u64 as u64)), v330);
													v348 = bsl_r(v330, v347, v121);
													v350 = if164e9b0e1239784(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v330, a0, a3, v334, v294, sub_r(v348, splat(1u32 as u32)));
													v351 = bsl_w(v330, v350, v122);
													(v354, v355, v356) = (v351, v345, v348);
													break 'b39;
												} else {
													(v354, v355, v356) = (v122, v120, v121);
													break 'b39;
												}
											}
											'b44: {
												v357 = any(&v331);
												if v357 {
													'b45: {
														v360 = cne_r(v314, splat(4294967295u32 as u32));
														v361 = and_r(v331, v360);
														v362 = bic_r(v331, v360);
														v363 = any(&v361);
														if v363 {
															v378 = lda_u64(a3, v361);
															v380 = lda_u32(add64(a3, splat64(24u64 as u64)), v361);
															v385 = lda_u32(add64(v378, mul64(cat_w(add_r(v380, v314), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v361);
															v386 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v361, a0, v385);
															v387 = bsl_w(v361, v386, v123);
															v389 = lda_u32(add64(v387, splat64(344u64 as u64)), v361);
															v390 = bsl_r(v361, v389, v124);
															v392 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v361, v387, v294, sub_r(v390, splat(1u32 as u32)));
															v393 = bsl_w(v361, v392, v354);
															(v396, v397, v398) = (v393, v387, v390);
															break 'b45;
														} else {
															(v396, v397, v398) = (v354, v123, v124);
															break 'b45;
														}
													}
													v399 = any(&v362);
													if v399 {
														v401 = lda_u32(v297, v362);
														v404 = bsl_r(v362, and_r(R(core::array::from_fn(|r| vshlq_u32(v401.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v125);
														v405 = lda_u32(v60, v362);
														v406 = bsl_r(v362, v405, v126);
														v411 = bsl_r(v362, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v406, a5), splat(2u32 as u32)))), v127);
														v414 = lda_u32(add64(a4, cat_w(v411, R([vdupq_n_u32(0); 1]))), v362);
														v416 = i985c5da37faf2a20(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v362, v80, v225, v404, v414);
														v423 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v225), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v362);
														v424 = bsl_r(v362, v423, v128);
														v426 = ia80ed9764a92c818(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v362, a0, v416, v294, sub_r(v424, splat(1u32 as u32)));
														v427 = bsl_w(v362, v426, v396);
														(v366, v367, v368, v369, v370, v371, v372) = (v427, v397, v398, v404, v406, v411, v424);
														break 'b44;
													} else {
														(v366, v367, v368, v369, v370, v371, v372) = (v396, v397, v398, v125, v126, v127, v128);
														break 'b44;
													}
												} else {
													(v366, v367, v368, v369, v370, v371, v372) = (v354, v123, v124, v125, v126, v127, v128);
													break 'b44;
												}
											}
											v374 = lt64s(v129, v366);
											v375 = and_r(v279, v374);
											v376 = bsl_w(v375, v366, v129);
											(v168, v169, v170, v171, v172, v173, v174, v175, v176, v177, v178, v179, v180, v181, v182, v183, v184, v185, v186, v187, v188, v189) = (v161, v202, v214, v224, v245, v273, v274, v283, v286, v291, v301, v314, v355, v356, v366, v367, v368, v369, v370, v371, v372, v376);
											break 'b14;
										} else {
											(v168, v169, v170, v171, v172, v173, v174, v175, v176, v177, v178, v179, v180, v181, v182, v183, v184, v185, v186, v187, v188, v189) = (v161, v202, v214, v224, v245, v273, v274, v115, v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127, v128, v129);
											break 'b14;
										}
									} else {
										(v168, v169, v170, v171, v172, v173, v174, v175, v176, v177, v178, v179, v180, v181, v182, v183, v184, v185, v186, v187, v188, v189) = (v161, v202, v214, v111, v112, v113, v114, v115, v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127, v128, v129);
										break 'b14;
									}
								} else {
									(v168, v169, v170, v171, v172, v173, v174, v175, v176, v177, v178, v179, v180, v181, v182, v183, v184, v185, v186, v187, v188, v189) = (v108, v109, v110, v111, v112, v113, v114, v115, v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127, v128, v129);
									break 'b14;
								}
							}
							if v154 {
								v431 = bsl_r(v153, add_r(v104, splat(1u32 as u32)), v104);
								(v103, v104, v105, v106, v107, v108, v109, v110, v111, v112, v113, v114, v115, v116, v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127, v128, v129) = (v153, v431, v145, v149, v152, v168, v169, v170, v171, v172, v173, v174, v175, v176, v177, v178, v179, v180, v181, v182, v183, v184, v185, v186, v187, v188, v189);
								continue 'l3;
							} else {
								v132 = v189;
								break 'b9;
							}
						} else {
							v132 = v129;
							break 'b9;
						}
					} else {
						v132 = v129;
						break 'b9;
					}
				}
				v133 = add64(v132, splat64((1i64 as i64) as u64));
				v101 = v133;
				break 'b4;
			}
		} else {
			v99 = i1d08c192dda26da6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v34, v38, v43, v48, v53, a5);
			v101 = v99;
			break 'b4;
		}
	}
	return v101;
}

/// `wave_gate_pick_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c78dd3c45a1075b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
								v145 = ifc56a648fa0df150(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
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

/// `ch_derived`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c9e90207cc1b63c(cx: Cx, k: R<1>, a0: u64, a1: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v7: bool;
	let mut v8: R<1>;
	let mut v13: u32;
	let mut v19: R<1>;
	let mut v17: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v58: R<1>;
	'b3: {
		v2 = k;
		v7 = false;
		v8 = R([vdupq_n_u32(0); 1]);
		v13 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		if ((v13 == 4294967295u32)) {
			v19 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v17 = ieefa27d5ebd14d36(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v2, a0, splat(v13 as u32));
			(v21, v22, v23, v24) = (v2, splat(0u32 as u32), splat(if v7 { u32::MAX } else { 0 }), v8);
			'l4: loop {
				'b9: {
					v25 = any(&v21);
					if v25 {
						v33 = clt_r(v22, v17);
						v34 = and_r(v21, v33);
						v35 = any(&v34);
						if v35 {
							'b12: {
								v38 = idc95f60d15671f04(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v34, a0, splat(v13 as u32), v22);
								v39 = v38;
								v40 = and_r(v34, v39);
								v41 = any(&v40);
								if v41 {
									v44 = icc7208cc5994c874(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v40, a0, splat(v13 as u32), v22, splat(2u32 as u32));
									v46 = bsl_r(v40, eq64(v44, a1), v38);
									v49 = v46;
									break 'b12;
								} else {
									v49 = v38;
									break 'b12;
								}
							}
							v50 = v49;
							v51 = and_r(v34, v50);
							v52 = bsl_r(v51, splat(if true { u32::MAX } else { 0 }), v23);
							v53 = orr_r(v24, v51);
							v54 = bic_r(v34, v53);
							v55 = any(&v54);
							if v55 {
								v58 = bsl_r(v54, add_r(v22, splat(1u32 as u32)), v22);
								(v21, v22, v23, v24) = (v54, v58, v52, v53);
								continue 'l4;
							} else {
								(v27, v28) = (v53, v52);
								break 'b9;
							}
						} else {
							(v27, v28) = (v24, v23);
							break 'b9;
						}
					} else {
						(v27, v28) = (v24, v23);
						break 'b9;
					}
				}
				v29 = bic_r(v2, v27);
				v30 = bsl_r(v29, splat(if false { u32::MAX } else { 0 }), v28);
				v19 = v30;
				break 'b3;
			}
		}
	}
	return v19;
}

/// `clif_f16_parent`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1ca0a3f61b00d510(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<2>;
	let mut v10: R<1>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	v3 = k;
	v8 = i2fedad6a91d7ed7b(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, a3);
	(v10, v11) = (v3, v8);
	'l1: loop {
		'b6: {
			v12 = any(&v10);
			if v12 {
				v19 = ne64(and_r(v11, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
				v20 = and_r(v10, v19);
				v21 = any(&v20);
				if v21 {
					v25 = idd65e110078f18d9(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v20, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), (lo::<1, 2>(v11)));
					v26 = bsl_w(v20, v25, v11);
					(v10, v11) = (v20, v26);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		return (lo::<1, 2>(v11));
	}
}

/// `chains_count_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1cb6eb4a954302be(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v80: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v128: R<2>;
	let mut v129: u64;
	let mut v130: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v139: R<2>;
	let mut v140: u64;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v148: R<2>;
	let mut v152: u64;
	let mut v156: R<1>;
	let mut v157: R<2>;
	v5 = k;
	v45 = (l64(a3)[first(&v5)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v5, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7936);
		v52 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 44032);
		{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v57 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v5, a5, a3, a27);
		v59 = ceq_r(v57, splat(4294967295u32 as u32));
		v60 = and_r(v5, v59);
		v61 = bic_r(v5, v60);
		v62 = any(&v61);
		if v62 {
			'b7: {
				v66 = (words1(v57)[first(&v61)] as u32);
				v67 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, a5, a3, v66);
				v69 = lda_u32(add64(a3, splat64(12u64 as u64)), v61);
				v74 = bsl_w(v61, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v57, v69), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v76 = lda_u32(add64(a3, splat64(16u64 as u64)), v61);
				v80 = bsl_w(v61, add64(splat64(a2 as u64), cat_w(mul_r(v57, v76), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v86 = mul64(cat_w(mul_r(v57, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v88 = bsl_w(v61, add64(splat64(a4 as u64), v86), splat64(a4 as u64));
				v90 = bsl_w(v61, add64(splat64(a5 as u64), v86), splat64(a5 as u64));
				v93 = add_r(mul_r(sub_r(splat(a27 as u32), v67), splat(16u32 as u32)), a28);
				v94 = lda_u32(a3, v61);
				v99 = lda_u32(add64(v88, mul64(cat_w(add_r(splat(0u32 as u32), v94), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v61);
				v100 = cge_r(v93, v99);
				v101 = v100;
				v102 = bic_r(v61, v101);
				v103 = any(&v102);
				if v103 {
					v107 = lda_u32(add64(v90, splat64(360u64 as u64)), v102);
					v108 = cne_r(v107, splat(0u32 as u32));
					v109 = v108;
					v110 = bic_r(v102, v109);
					v112 = lda_u32(add64(v90, splat64(364u64 as u64)), v110);
					v115 = bsl_r(v102, orr_r(v108, cne_r(v112, splat(0u32 as u32))), v100);
					v118 = v115;
					break 'b7;
				} else {
					v118 = v100;
					break 'b7;
				}
			}
			v119 = v118;
			v120 = and_r(v61, v119);
			v121 = orr_r(v60, v120);
			v122 = bic_r(v61, v121);
			v123 = any(&v122);
			if v123 {
				v128 = cat_w(add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), add_r(v93, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]));
				v129 = (l64(v90)[first(&v122)] as u64);
				v130 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v122, v129, 10u32, v128);
				v132 = ceq_r(v130, R([vdupq_n_u32(0); 1]));
				v133 = and_r(v122, v132);
				v134 = orr_r(v121, v133);
				v135 = bic_r(v122, v134);
				v136 = any(&v135);
				if v136 {
					'b14: {
						v139 = fla(cx.fp as u64 + 19968, 208);
						v140 = (l64(v80)[first(&v135)] as u64);
						v142 = eq64(v80, splat64(v140 as u64));
						v143 = bic_r(v135, v142);
						v144 = any(&v143);
						if v144 {
							ibe391e235b19dddc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v135, splat64(v51 as u64), v80);
							v148 = fla(cx.fp as u64 + 41472, 208);
							cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 41472), iota(0), 208), &v135, 208);
							break 'b14;
						} else {
							ic14b71609b8cce63(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v135, v51, v140);
							v152 = (cx.fp as u64 + 41472);
							cpy(at((cx.fp as u64 + 19968), iota(0), 208), [(v152 as u64); 16], &v135, 208);
							break 'b14;
						}
					}
					v156 = lda_u32(add64(v74, splat64(40u64 as u64)), v135);
					v157 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v135, v51, v156);
					id8ecabcf95762a56(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v135, v139, v157, v93);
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
		ia6536c7bcf4013d3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `clif_rel_group_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1cb9e34412f77df3(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v12: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	v3 = k;
	v12 = a1.wrapping_add(112u32);
	v15 = (((a0.wrapping_add(((v12 as u64))) as u64)) as *const u32).read_unaligned();
	v17 = (((v15 as i32)) as u32);
	v19 = (v12 & ((18446744073709551608u64 as u32)));
	v21 = v19.wrapping_add(v17.wrapping_mul(8u32));
	v24 = add_r(add_r(splat(v21 as u32), mul_r(a2, splat(120u32 as u32))), splat(40u32 as u32));
	v27 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v24), 1);
	v29 = v27;
	v31 = and_r(v24, splat(((18446744073709551612u64 as u32)) as u32));
	v33 = add_r(v31, mul_r(v29, splat(4u32 as u32)));
	v35 = add_r(v33, mul_r(a3, splat(4u32 as u32)));
	v38 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v35), 1);
	return v38;
}

/// `house_adds`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1cbaa9ca5d3c45f8(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: u32, a5: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v18: bool;
	let mut v19: i64;
	let mut v20: i32;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: u64;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v49: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v69: bool;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v137: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v111: R<1>;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v126: R<1>;
	let mut v151: R<2>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<2>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v166: bool;
	let mut v122: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v168: R<1>;
	let mut v169: R<2>;
	let mut v220: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v223: R<2>;
	let mut v225: R<1>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: u64;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v189: R<2>;
	let mut v191: R<1>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v200: R<1>;
	let mut v203: R<1>;
	let mut v204: R<2>;
	let mut v214: R<1>;
	let mut v240: R<2>;
	let mut v244: R<2>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v248: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<2>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v210: R<1>;
	let mut v255: bool;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<2>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v274: bool;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v276: R<1>;
	let mut v277: R<2>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v297: R<2>;
	let mut v302: R<2>;
	let mut v304: R<2>;
	let mut v306: R<1>;
	let mut v309: R<1>;
	let mut v310: R<2>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: bool;
	let mut v316: R<1>;
	'b4: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v18 = false;
		v19 = 0i64;
		v20 = 0i32;
		v22 = (l64(a0)[first(&v3)] as u64);
		v24 = eq64(a0, splat64(v22 as u64));
		v25 = bic_r(v3, v24);
		v26 = (l64(a1)[first(&v3)] as u64);
		v28 = eq64(a1, splat64(v26 as u64));
		v29 = bic_r(v3, v28);
		v30 = orr_r(v25, v29);
		v31 = (l64(a2)[first(&v3)] as u64);
		v33 = eq64(a2, splat64(v31 as u64));
		v34 = bic_r(v3, v33);
		v35 = orr_r(v30, v34);
		v36 = any(&v35);
		if v36 {
			(v43, v44, v45, v46, v47, v48) = (v3, splat(0u32 as u32), splat64(v19 as u64), splat64(v19 as u64), v10, splat(if v18 { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v49 = any(&v43);
					if v49 {
						v57 = clt_r(v44, a5);
						v58 = and_r(v43, v57);
						v59 = any(&v58);
						if v59 {
							(v64, v65, v66, v67, v68) = (v58, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), v45, v46);
							'l10: loop {
								'b18: {
									v69 = any(&v64);
									if v69 {
										v83 = clt_r(v65, splat(4u32 as u32));
										v84 = and_r(v64, v83);
										v85 = any(&v84);
										if v85 {
											'b28: {
												v88 = v66;
												v89 = and_r(v84, v88);
												v90 = any(&v89);
												if v90 {
													v94 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v44));
													v95 = mul_r(splat(8u32 as u32), v65);
													v99 = lda_u64(add64(a1, cat_w(add_r(v94, v95), R([vdupq_n_u32(0); 1]))), v89);
													v101 = bsl_w(v89, v99, v67);
													v107 = lda_u64(add64(a1, cat_w(add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5)), v95), R([vdupq_n_u32(0); 1]))), v89);
													v109 = bsl_w(v89, v107, v68);
													v111 = bsl_r(v89, eq64(v101, v109), v66);
													(v114, v115, v116) = (v111, v101, v109);
													break 'b28;
												} else {
													(v114, v115, v116) = (v66, v67, v68);
													break 'b28;
												}
											}
											v117 = bsl_r(v84, v114, v66);
											v118 = bic_r(v84, v47);
											v119 = any(&v118);
											if v119 {
												v122 = bsl_r(v118, add_r(v65, splat(1u32 as u32)), v65);
												(v64, v65, v66, v67, v68) = (v118, v122, v117, v115, v116);
												continue 'l10;
											} else {
												(v71, v72, v73) = (v117, v115, v116);
												break 'b18;
											}
										} else {
											(v71, v72, v73) = (v66, v67, v68);
											break 'b18;
										}
									} else {
										(v71, v72, v73) = (v66, v67, v68);
										break 'b18;
									}
								}
								v74 = bic_r(v58, v47);
								v75 = v71;
								v76 = and_r(v74, v75);
								v77 = bsl_r(v76, splat(if false { u32::MAX } else { 0 }), v48);
								v78 = orr_r(v47, v76);
								v79 = bic_r(v58, v78);
								v80 = any(&v79);
								if v80 {
									v126 = bsl_r(v79, add_r(v44, splat(1u32 as u32)), v44);
									(v43, v44, v45, v46, v47, v48) = (v79, v126, v72, v73, v78, v77);
									continue 'l3;
								} else {
									(v51, v52) = (v78, v77);
									break 'b9;
								}
							}
						} else {
							(v51, v52) = (v47, v48);
							break 'b9;
						}
					} else {
						(v51, v52) = (v47, v48);
						break 'b9;
					}
				}
				v53 = bic_r(v3, v51);
				v54 = any(&v53);
				if v54 {
					(v131, v132, v133, v134, v135, v136) = (v53, splat(0u32 as u32), splat(v20 as u32), splat64(v19 as u64), v51, v52);
					'l15: loop {
						'b27: {
							v137 = any(&v131);
							if v137 {
								v145 = clt_r(v132, a3);
								v146 = and_r(v131, v145);
								v147 = any(&v146);
								if v147 {
									v151 = lda_u64(add64(a2, splat64(600u64 as u64)), v146);
									v157 = lda_u32(add64(a2, add64(v151, cat_w(mul_r(splat(4u32 as u32), v132), R([vdupq_n_u32(0); 1])))), v146);
									v158 = bsl_r(v146, v157, v133);
									v159 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v158.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									(v162, v163, v164, v165) = (v146, splat(0u32 as u32), v159, v134);
									'l29: loop {
										'b40: {
											v166 = any(&v162);
											if v166 {
												v179 = clt_r(v163, splat(4u32 as u32));
												v180 = and_r(v162, v179);
												v181 = any(&v180);
												if v181 {
													'b49: {
														v184 = v164;
														v185 = and_r(v180, v184);
														v186 = any(&v185);
														if v186 {
															v189 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v185, a2, v132, v163);
															v191 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
															v196 = lda_u64(add64(a1, cat_w(add_r(v191, mul_r(splat(8u32 as u32), v163)), R([vdupq_n_u32(0); 1]))), v185);
															v198 = bsl_w(v185, v196, v165);
															v200 = bsl_r(v185, eq64(v189, v198), v164);
															(v203, v204) = (v200, v198);
															break 'b49;
														} else {
															(v203, v204) = (v164, v165);
															break 'b49;
														}
													}
													v205 = bsl_r(v180, v203, v164);
													v206 = bic_r(v180, v135);
													v207 = any(&v206);
													if v207 {
														v210 = bsl_r(v206, add_r(v163, splat(1u32 as u32)), v163);
														(v162, v163, v164, v165) = (v206, v210, v205, v204);
														continue 'l29;
													} else {
														(v168, v169) = (v205, v204);
														break 'b40;
													}
												} else {
													(v168, v169) = (v164, v165);
													break 'b40;
												}
											} else {
												(v168, v169) = (v164, v165);
												break 'b40;
											}
										}
										v170 = bic_r(v146, v135);
										v171 = v168;
										v172 = and_r(v170, v171);
										v173 = bsl_r(v172, splat(if false { u32::MAX } else { 0 }), v136);
										v174 = orr_r(v135, v172);
										v175 = bic_r(v146, v174);
										v176 = any(&v175);
										if v176 {
											v214 = bsl_r(v175, add_r(v132, splat(1u32 as u32)), v132);
											(v131, v132, v133, v134, v135, v136) = (v175, v214, v158, v169, v174, v173);
											continue 'l15;
										} else {
											(v139, v140) = (v174, v173);
											break 'b27;
										}
									}
								} else {
									(v139, v140) = (v135, v136);
									break 'b27;
								}
							} else {
								(v139, v140) = (v135, v136);
								break 'b27;
							}
						}
						v141 = bic_r(v53, v139);
						v142 = any(&v141);
						if v142 {
							if ((a4 == 4294967295u32)) {
								v220 = bsl_r(v141, splat(if true { u32::MAX } else { 0 }), v140);
								v41 = v220;
								break 'b4;
							} else {
								if v142 {
									'b50: {
										v223 = fla(cx.fp as u64 + 6912, 352);
										v225 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
										v229 = lda_u64(add64(a1, cat_w(add_r(v225, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v141);
										v230 = v229;
										v231 = fla(cx.fp as u64 + 18176, 352);
										v232 = (l64(a0)[first(&v141)] as u64);
										v234 = eq64(a0, splat64(v232 as u64));
										v235 = bic_r(v141, v234);
										v236 = any(&v235);
										if v236 {
											ic551e52ca5dde0fe(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v141, a0, splat(a4 as u32), 0u32, v230);
											v240 = fla(cx.fp as u64 + 59904, 352);
											cpy(at((cx.fp as u64 + 18176), iota(0), 352), at((cx.fp as u64 + 59904), iota(0), 352), &v141, 352);
											break 'b50;
										} else {
											i64088c01dd904585(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v141, v232, splat(a4 as u32), 0u32, v230);
											v244 = fla(cx.fp as u64 + 59904, 352);
											cpy(at((cx.fp as u64 + 18176), iota(0), 352), at((cx.fp as u64 + 59904), iota(0), 352), &v141, 352);
											break 'b50;
										}
									}
									cpy(at((cx.fp as u64 + 6912), iota(0), 352), at((cx.fp as u64 + 18176), iota(0), 352), &v141, 352);
									v248 = i739f5f982da4a70d(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v141, v223);
									(v250, v251, v252, v253, v254) = (v141, v248, splat64(v19 as u64), v139, v140);
									'l53: loop {
										'b58: {
											v255 = any(&v250);
											if v255 {
												v263 = cne_r(v251, splat(4294967295u32 as u32));
												v264 = and_r(v250, v263);
												v265 = any(&v264);
												if v265 {
													(v270, v271, v272, v273) = (v264, splat(1u32 as u32), splat(if true { u32::MAX } else { 0 }), v252);
													'l59: loop {
														'b64: {
															v274 = any(&v270);
															if v274 {
																v287 = clt_r(v271, splat(4u32 as u32));
																v288 = and_r(v270, v287);
																v289 = any(&v288);
																if v289 {
																	'b69: {
																		v292 = v272;
																		v293 = and_r(v288, v292);
																		v294 = any(&v293);
																		if v294 {
																			v297 = ia80ed9764a92c818(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v293, a0, splat(a4 as u32), v251, v271);
																			v302 = lda_u64(add64(a1, cat_w(add_r(v225, mul_r(splat(8u32 as u32), v271)), R([vdupq_n_u32(0); 1]))), v293);
																			v304 = bsl_w(v293, v302, v273);
																			v306 = bsl_r(v293, eq64(v297, v304), v272);
																			(v309, v310) = (v306, v304);
																			break 'b69;
																		} else {
																			(v309, v310) = (v272, v273);
																			break 'b69;
																		}
																	}
																	v311 = bsl_r(v288, v309, v272);
																	v312 = bic_r(v288, v253);
																	v313 = any(&v312);
																	if v313 {
																		v316 = bsl_r(v312, add_r(v271, splat(1u32 as u32)), v271);
																		(v270, v271, v272, v273) = (v312, v316, v311, v310);
																		continue 'l59;
																	} else {
																		(v276, v277) = (v311, v310);
																		break 'b64;
																	}
																} else {
																	(v276, v277) = (v272, v273);
																	break 'b64;
																}
															} else {
																(v276, v277) = (v272, v273);
																break 'b64;
															}
														}
														v278 = bic_r(v264, v253);
														v279 = v276;
														v280 = and_r(v278, v279);
														v281 = bsl_r(v280, splat(if false { u32::MAX } else { 0 }), v254);
														v282 = orr_r(v253, v280);
														v283 = bic_r(v264, v282);
														v284 = any(&v283);
														if v284 {
															v319 = i739f5f982da4a70d(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v283, v223);
															v320 = bsl_r(v283, v319, v251);
															(v250, v251, v252, v253, v254) = (v283, v320, v277, v282, v281);
															continue 'l53;
														} else {
															(v257, v258) = (v282, v281);
															break 'b58;
														}
													}
												} else {
													(v257, v258) = (v253, v254);
													break 'b58;
												}
											} else {
												(v257, v258) = (v253, v254);
												break 'b58;
											}
										}
										v259 = bic_r(v141, v257);
										v260 = bsl_r(v259, splat(if true { u32::MAX } else { 0 }), v258);
										v41 = v260;
										break 'b4;
									}
								} else {
									v41 = v140;
									break 'b4;
								}
							}
						} else {
							v41 = v140;
							break 'b4;
						}
					}
				} else {
					v41 = v52;
					break 'b4;
				}
			}
		} else {
			v39 = ib39252b90de177f7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v22, v26, v31, a3, a4, a5);
			v41 = v39;
			break 'b4;
		}
	}
	return v41;
}

/// `phase_kill`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1cd5218099af8950(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) {
	let mut v2: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: u32;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v57: R<2>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v83: R<2>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v102: R<2>;
	let mut v104: R<1>;
	let mut v107: R<2>;
	let mut v109: R<1>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	v2 = k;
	v18 = (l64(a0)[first(&v2)] as u64);
	v20 = eq64(a0, splat64(v18 as u64));
	v21 = bic_r(v2, v20);
	v22 = (l64(a1)[first(&v2)] as u64);
	v24 = eq64(a1, splat64(v22 as u64));
	v25 = bic_r(v2, v24);
	v26 = orr_r(v21, v25);
	v27 = any(&v26);
	if v27 {
		'b5: {
			v29 = lda_u64(a1, v2);
			v31 = lda_u32(add64(a1, splat64(36u64 as u64)), v2);
			v32 = mul_r(splat(4u32 as u32), a2);
			v36 = lda_u32(add64(v29, cat_w(add_r(v31, v32), R([vdupq_n_u32(0); 1]))), v2);
			v38 = lda_u32(add64(a0, splat64(200u64 as u64)), v2);
			v39 = (words1(v38)[first(&v2)] as u32);
			v40 = i10c93fc4237d9112(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v2, a0, v39, v36);
			v41 = lda_u64(a1, v2);
			v43 = lda_u32(add64(a1, splat64(40u64 as u64)), v2);
			v47 = lda_u32(add64(v41, cat_w(add_r(v43, v32), R([vdupq_n_u32(0); 1]))), v2);
			v48 = cne_r(v47, splat(1u32 as u32));
			v51 = and_r(v48, ceq_r(v40, splat(4294967295u32 as u32)));
			v52 = and_r(v2, v51);
			v53 = any(&v52);
			if v53 {
				v57 = lda_u64(a1, v52);
				{ let a = l64(add64(v57, splat64(8u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(2u32 as u32)); let b = bits(&v52); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				break 'b5;
			} else {
				break 'b5;
			}
		}
		'b8: {
			v62 = ceq_r(v48, R([vdupq_n_u32(0); 1]));
			v65 = and_r(v62, cne_r(v40, splat(4294967295u32 as u32)));
			v66 = and_r(v2, v65);
			v67 = any(&v66);
			if v67 {
				v69 = lda_u64(a1, v66);
				{ let a = l64(add64(v69, splat64(8u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(3u32 as u32)); let b = bits(&v66); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				break 'b8;
			} else {
				break 'b8;
			}
		}
		'b11: {
			v74 = v62;
			v75 = and_r(v2, v74);
			v77 = lda_u64(add64(a0, splat64(176u64 as u64)), v75);
			v79 = and_r(v62, ne64(v77, splat64(0u64 as u64)));
			v80 = v79;
			v81 = and_r(v2, v80);
			v83 = lda_u64(add64(a0, splat64(184u64 as u64)), v81);
			v85 = lda_u32(add64(v83, splat64(8u64 as u64)), v81);
			v87 = and_r(v79, cne_r(v85, splat(0u32 as u32)));
			v88 = v87;
			v89 = and_r(v2, v88);
			v90 = any(&v89);
			if v90 {
				v92 = ibbf144aa4277f3e7(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v89, a0, a1, a2);
				v94 = bsl_r(v89, ceq_r(v92, R([vdupq_n_u32(0); 1])), v87);
				v97 = v94;
				break 'b11;
			} else {
				v97 = v87;
				break 'b11;
			}
		}
		'b14: {
			v98 = v97;
			v99 = and_r(v2, v98);
			v100 = any(&v99);
			if v100 {
				v102 = lda_u64(a1, v99);
				{ let a = l64(add64(v102, splat64(8u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(4u32 as u32)); let b = bits(&v99); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				break 'b14;
			} else {
				break 'b14;
			}
		}
		v107 = lda_u64(a1, v2);
		v109 = lda_u32(add64(a1, splat64(44u64 as u64)), v2);
		v112 = add64(v107, cat_w(add_r(v109, v32), R([vdupq_n_u32(0); 1])));
		v113 = v48;
		v114 = bic_r(v2, v113);
		sta_u32(v112, v2, bsl_r(v114, splat(4294967295u32 as u32), v40));
		return ;
	} else {
		ide25ad601a7b793a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v18, v22, a2);
		return ;
	}
}


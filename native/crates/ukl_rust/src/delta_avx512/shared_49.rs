//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `cands_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7da518f62a53f11b(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v0: R<1>;
	let mut v4: u32;
	let mut v7: R<2>;
	let mut v8: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<1>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v99: R<2>;
	v0 = k;
	v4 = 0u32;
	v7 = fla(cx.fp as u64 + 5888, 24);
	v8 = lda_u32(a1, v0);
	{ let i = words1(iota(0)); stj_u32(v0, v8, |j| (((cx.fp as u64 + 5888)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v10 = fla(cx.fp as u64 + 5892, 24);
	v11 = add64(a1, splat64(4u64 as u64));
	v12 = lda_u32(v11, v0);
	{ let i = words1(iota(0)); stj_u32(v0, v12, |j| (((cx.fp as u64 + 5892)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v14 = fla(cx.fp as u64 + 5896, 24);
	v15 = lda_u32(a1, v0);
	v16 = i806f05a96d054f16(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v15);
	{ let i = words1(iota(0)); stj_u32(v0, v16, |j| (((cx.fp as u64 + 5896)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v18 = fla(cx.fp as u64 + 5900, 24);
	v19 = lda_u32(v11, v0);
	v20 = i806f05a96d054f16(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, v19);
	{ let i = words1(iota(0)); stj_u32(v0, v20, |j| (((cx.fp as u64 + 5900)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v22 = lda_u32(v11, v0);
	(v24, v25, v26) = (v0, v22, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v27 = any(&v24);
			if v27 {
				v45 = cne_r(v25, splat(4294967295u32 as u32));
				v46 = v45;
				v47 = and_r(v24, v46);
				v48 = lda_u32(a1, v47);
				v51 = and_r(v45, cne_r(v25, v48));
				v52 = and_r(v24, v51);
				v53 = any(&v52);
				if v53 {
					'b11: {
						v56 = fla(cx.fp as u64 + 7168, 80);
						v57 = fla(cx.fp as u64 + 9728, 80);
						v58 = (l64(a0)[first(&v52)] as u64);
						v60 = eq64(a0, splat64(v58 as u64));
						v61 = bic_r(v52, v60);
						v62 = any(&v61);
						if v62 {
							i410364107f662e32(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v52, a0, v25);
							v66 = fla(cx.fp as u64 + 22016, 80);
							cpy(at((cx.fp as u64 + 9728), iota(0), 80), at((cx.fp as u64 + 22016), iota(0), 80), &v52, 80);
							break 'b11;
						} else {
							i49ce6bbdf664cac9(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v52, v58, v25);
							v70 = fla(cx.fp as u64 + 22016, 80);
							cpy(at((cx.fp as u64 + 9728), iota(0), 80), at((cx.fp as u64 + 22016), iota(0), 80), &v52, 80);
							break 'b11;
						}
					}
					cpy(at((cx.fp as u64 + 7168), iota(0), 80), at((cx.fp as u64 + 9728), iota(0), 80), &v52, 80);
					v74 = if7c1dd5b07e0a47f(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v52, v56);
					v76 = bsl_r(v52, add_r(v26, v74), v26);
					v77 = fla(cx.fp as u64 + 7220, 80);
					v78 = ld_u32(((cx.fp as u64 + 7220)) as *const u8, iota(0), 80);
					v79 = bsl_r(v52, v78, v25);
					(v24, v25, v26) = (v52, v79, v76);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b12: {
			v29 = fla(cx.fp as u64 + 5908, 24);
			v30 = lda_u32(a1, v0);
			v31 = ceq_r(v30, splat(4294967295u32 as u32));
			v32 = v31;
			v33 = bic_r(v0, v32);
			v34 = lda_u32(a1, v33);
			{ let i = words1(iota(0)); stj_u8(v0, and_r(orr_r(v31, cne_r(v25, v34)), splat(1)), |j| (((cx.fp as u64 + 5908)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v38 = fla(cx.fp as u64 + 5904, 24);
			v39 = cne_r(ld_u8(((cx.fp as u64 + 5908)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
			v40 = v39;
			v41 = and_r(v0, v40);
			v42 = bic_r(v0, v40);
			v43 = any(&v41);
			if v43 {
				v81 = ld_u32(((cx.fp as u64 + 5896)) as *const u8, iota(0), 24);
				v82 = ld_u32(((cx.fp as u64 + 5900)) as *const u8, iota(0), 24);
				v84 = cgt_r(v81, v82);
				v85 = and_r(v41, v84);
				v86 = bic_r(v41, v84);
				v87 = ld_u32(((cx.fp as u64 + 5896)) as *const u8, iota(0), 24);
				v88 = ld_u32(((cx.fp as u64 + 5900)) as *const u8, iota(0), 24);
				v89 = bsl_r(v86, v88, v87);
				v92 = v89;
				break 'b12;
			} else {
				v92 = splat(v4 as u32);
				break 'b12;
			}
		}
		v93 = ld_u32(((cx.fp as u64 + 5900)) as *const u8, iota(0), 24);
		v94 = ld_u32(((cx.fp as u64 + 5896)) as *const u8, iota(0), 24);
		{ let i = words1(iota(0)); stj_u32(v0, bsl_r(v42, add_r(sub_r(v93, v94), v26), v92), |j| (((cx.fp as u64 + 5904)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v99 = fla(cx.fp as u64 + 12288, 24);
		cpy(at((cx.fp as u64 + 12288), iota(0), 24), at((cx.fp as u64 + 5888), iota(0), 24), &v0, 24);
		return ;
	}
}

/// `wave_source_write_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ddb66b3a2c6dcbd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v36: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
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
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v139: R<2>;
	let mut v142: u32;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v7 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64 + 7680);
	v50 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64 + 37376);
	{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v50 as u64) as *mut u8, 176); }
	{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v49 as u64) as *mut u8, 176); }
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v58, 176);
				v66 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v64);
				v68 = ne64(v66, splat64(0u64 as u64));
				v69 = and_r(v58, v68);
				v70 = any(&v69);
				if v70 {
					sta_u32(v66, v69, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v46)) {
					(v77, v78, v79) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v58, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, v119, v78);
								v122 = bsl_r(v58, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v58, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v58, v109);
							if v111 {
								v138 = a1.wrapping_add((((v77.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v139 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v110, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v110, v139, splat(v142 as u32));
								v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v110);
								v146 = bsl_r(v110, v145, v79);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v79;
								break 'b25;
							}
						}
						v150 = bsl_r(v133, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v58)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v86, a3, v151);
						if v59 {
							v154 = v77.wrapping_add(1u32);
							if v59 {
								if ((v154 < v46)) {
									(v77, v78, v79) = (v154, v108, v150);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_places_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7de12e8c3f919d47(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v63: R<1>;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v81: R<2>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v88: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v103: R<2>;
	let mut v106: R<1>;
	let mut v107: R<2>;
	let mut v108: u64;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v116: R<2>;
	let mut v120: R<2>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<1>;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v143: R<1>;
	'b3: {
		v2 = k;
		v11 = fla(cx.fp as u64 + 7424, 208);
		v12 = fla(cx.fp as u64 + 14080, 208);
		i9a4b7297137c0c57(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, a0, a1, a2, false);
		v14 = fla(cx.fp as u64 + 80896, 208);
		cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 80896), iota(0), 208), &v2, 208);
		cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v2, 208);
		v17 = fla(cx.fp as u64 + 20736, 64);
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, a0, splat(v19 as u32));
		v21 = fla(cx.fp as u64 + 7628, 208);
		v22 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v23 = fla(cx.fp as u64 + 22784, 64);
		v24 = (l64(v20)[first(&v2)] as u64);
		v26 = eq64(v20, splat64(v24 as u64));
		v27 = bic_r(v2, v26);
		v28 = any(&v27);
		if v28 {
			i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, v20, v22);
			v31 = fla(cx.fp as u64 + 64512, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 64512), iota(0), 64), &v2, 64);
			break 'b3;
		} else {
			i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, v24, v22);
			v35 = fla(cx.fp as u64 + 64512, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 64512), iota(0), 64), &v2, 64);
			break 'b3;
		}
	}
	'b8: {
		cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v2, 64);
		v39 = (((v18 as u64)) as *const u32).read_unaligned();
		v40 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v2, a0, splat(v39 as u32));
		v41 = fla(cx.fp as u64 + 61440, 64);
		cpy(at((cx.fp as u64 + 61440), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
		v43 = ld_u64(((cx.fp as u64 + 61440)) as *const u8, iota(0), 64);
		v45 = lda_u32(add64(v43, splat64(8u64 as u64)), v2);
		v47 = cne_r(v45, splat(0u32 as u32));
		v48 = bic_r(v2, v47);
		v49 = any(&v48);
		if v49 {
			'b9: {
				cpy(at((cx.fp as u64 + 61440), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v48, 64);
				v52 = ld_u64(((cx.fp as u64 + 61440)) as *const u8, iota(0), 64);
				v54 = lda_u32(add64(v52, splat64(0u64 as u64)), v48);
				v55 = fla(cx.fp as u64 + 25088, 216);
				v56 = (l64(v11)[first(&v48)] as u64);
				v58 = eq64(v11, splat64(v56 as u64));
				v59 = bic_r(v48, v58);
				v60 = any(&v59);
				if v60 {
					id6b7b29ada36098a(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v48, v11);
					v66 = fla(cx.fp as u64 + 76800, 216);
					cpy(at((cx.fp as u64 + 25088), iota(0), 216), at((cx.fp as u64 + 76800), iota(0), 216), &v48, 216);
					break 'b9;
				} else {
					ia6aa0775d6b99888(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v48, v56);
					v70 = fla(cx.fp as u64 + 76800, 216);
					cpy(at((cx.fp as u64 + 25088), iota(0), 216), at((cx.fp as u64 + 76800), iota(0), 216), &v48, 216);
					break 'b9;
				}
			}
			'b12: {
				v73 = ld_u32(((cx.fp as u64 + 25088)) as *const u8, iota(0), 216);
				v74 = fla(cx.fp as u64 + 32000, 216);
				if v60 {
					id6b7b29ada36098a(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v48, v11);
					v77 = fla(cx.fp as u64 + 76800, 216);
					cpy(at((cx.fp as u64 + 32000), iota(0), 216), at((cx.fp as u64 + 76800), iota(0), 216), &v48, 216);
					break 'b12;
				} else {
					ia6aa0775d6b99888(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v48, v56);
					v81 = fla(cx.fp as u64 + 76800, 216);
					cpy(at((cx.fp as u64 + 32000), iota(0), 216), at((cx.fp as u64 + 76800), iota(0), 216), &v48, 216);
					break 'b12;
				}
			}
			'b15: {
				v85 = ld_u32(((cx.fp as u64 + 32000).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v86 = add_r(v73, v85);
				cpy(at((cx.fp as u64 + 61440), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v48, 64);
				v88 = ld_u64(((cx.fp as u64 + 61440)) as *const u8, iota(0), 64);
				v90 = lda_u32(add64(v88, splat64(4u64 as u64)), v48);
				v91 = mul_r(v86, v90);
				v93 = cgt_r(v54, v91);
				v94 = bic_r(v48, v93);
				v95 = bsl_r(v94, v91, v54);
				v96 = fla(cx.fp as u64 + 38912, 216);
				if v60 {
					id6b7b29ada36098a(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v48, v11);
					v99 = fla(cx.fp as u64 + 76800, 216);
					cpy(at((cx.fp as u64 + 38912), iota(0), 216), at((cx.fp as u64 + 76800), iota(0), 216), &v48, 216);
					break 'b15;
				} else {
					ia6aa0775d6b99888(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v48, v56);
					v103 = fla(cx.fp as u64 + 76800, 216);
					cpy(at((cx.fp as u64 + 38912), iota(0), 216), at((cx.fp as u64 + 76800), iota(0), 216), &v48, 216);
					break 'b15;
				}
			}
			'b18: {
				v106 = ld_u32(((cx.fp as u64 + 38912)) as *const u8, iota(0), 216);
				v107 = fla(cx.fp as u64 + 45824, 472);
				v108 = (l64(v40)[first(&v48)] as u64);
				v110 = eq64(v40, splat64(v108 as u64));
				v111 = bic_r(v48, v110);
				v112 = orr_r(v59, v111);
				v113 = any(&v112);
				if v113 {
					icd90bafd3a7bf594(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v48, v11, v40);
					v116 = fla(cx.fp as u64 + 98304, 472);
					cpy(at((cx.fp as u64 + 45824), iota(0), 472), at((cx.fp as u64 + 98304), iota(0), 472), &v48, 472);
					break 'b18;
				} else {
					i2a5175db0ec3e0bc(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v48, v56, v108);
					v120 = fla(cx.fp as u64 + 98304, 472);
					cpy(at((cx.fp as u64 + 45824), iota(0), 472), at((cx.fp as u64 + 98304), iota(0), 472), &v48, 472);
					break 'b18;
				}
			}
			v124 = ld_u32(((cx.fp as u64 + 45824).wrapping_add(228u64)) as *const u8, iota(0), 472);
			v126 = mul_r(v106, add_r(v124, splat(1u32 as u32)));
			v128 = cgt_r(v95, v126);
			v129 = bic_r(v48, v128);
			v130 = bsl_r(v129, v126, v95);
			v131 = fla(cx.fp as u64 + 7608, 208);
			v132 = ld_u64(((cx.fp as u64 + 7608)) as *const u8, iota(0), 208);
			v133 = i03152cf326a982eb(Cx { fp: cx.fp.wrapping_add(61440), ..cx }, v48, v132);
			cpy(at((cx.fp as u64 + 61440), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v48, 64);
			v135 = ld_u64(((cx.fp as u64 + 61440)) as *const u8, iota(0), 64);
			v137 = lda_u32(add64(v135, splat64(4u64 as u64)), v48);
			v138 = mul_r(v133, v137);
			v140 = cgt_r(v130, v138);
			v141 = bic_r(v48, v140);
			v143 = bsl_r(v48, bsl_r(v141, v138, v130), splat(0u32 as u32));
			v63 = v143;
			break 'b8;
		} else {
			v63 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v63;
}

/// `consolidate_xpasses_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7de71cc9b3f5286a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v47: u64;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v68: u32;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v76: R<2>;
	let mut v78: R<1>;
	let mut v82: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: u64;
	let mut v130: u64;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<1>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v142: u64;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v150: R<2>;
	let mut v154: R<2>;
	let mut v158: R<1>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v168: R<1>;
	let mut v169: R<2>;
	let mut v170: u64;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: u64;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v182: R<2>;
	let mut v186: R<2>;
	let mut v190: R<2>;
	let mut v192: R<2>;
	let mut v194: R<1>;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<1>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<1>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<1>;
	let mut v227: R<2>;
	let mut v228: R<1>;
	let mut v230: R<2>;
	let mut v232: R<1>;
	let mut v233: u32;
	let mut v237: bool;
	let mut v239: R<2>;
	let mut v240: u64;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: u64;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v253: R<2>;
	let mut v257: R<2>;
	let mut v260: R<2>;
	let mut v261: u64;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: u64;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v274: R<2>;
	let mut v278: u64;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<1>;
	let mut v285: R<2>;
	let mut v286: R<1>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v291: R<2>;
	let mut v295: R<2>;
	let mut v298: R<1>;
	let mut v299: R<2>;
	let mut v302: R<2>;
	let mut v306: R<2>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v313: R<2>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	v7 = k;
	v47 = (l64(a3)[first(&v7)] as u64);
	v49 = eq64(a3, splat64(v47 as u64));
	v50 = bic_r(v7, v49);
	v51 = any(&v50);
	if v51 {
		v53 = (cx.fp as u64 + 7936);
		v54 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v56 = (cx.fp as u64 + 100352);
		{ let f = [(v56 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v54 as u64) as *mut u8, 176); }
		{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
		v59 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v7, a5, a3, a27);
		v61 = ceq_r(v59, splat(4294967295u32 as u32));
		v62 = and_r(v7, v61);
		v63 = bic_r(v7, v62);
		v64 = any(&v63);
		if v64 {
			'b7: {
				v68 = (words1(v59)[first(&v63)] as u32);
				v69 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v63, a5, a3, v68);
				v71 = lda_u32(add64(a3, splat64(12u64 as u64)), v63);
				v76 = bsl_w(v63, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v59, v71), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v78 = lda_u32(add64(a3, splat64(16u64 as u64)), v63);
				v82 = bsl_w(v63, add64(splat64(a2 as u64), cat_w(mul_r(v59, v78), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v88 = mul64(cat_w(mul_r(v59, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v90 = bsl_w(v63, add64(splat64(a4 as u64), v88), splat64(a4 as u64));
				v92 = bsl_w(v63, add64(splat64(a5 as u64), v88), splat64(a5 as u64));
				v95 = add_r(mul_r(sub_r(splat(a27 as u32), v69), splat(16u32 as u32)), a28);
				v96 = lda_u32(a3, v63);
				v101 = lda_u32(add64(v90, mul64(cat_w(add_r(splat(0u32 as u32), v96), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v63);
				v102 = cge_r(v95, v101);
				v103 = v102;
				v104 = bic_r(v63, v103);
				v105 = any(&v104);
				if v105 {
					v109 = lda_u32(add64(v92, splat64(360u64 as u64)), v104);
					v110 = cne_r(v109, splat(0u32 as u32));
					v111 = v110;
					v112 = bic_r(v104, v111);
					v114 = lda_u32(add64(v92, splat64(364u64 as u64)), v112);
					v117 = bsl_r(v104, orr_r(v110, cne_r(v114, splat(0u32 as u32))), v102);
					v120 = v117;
					break 'b7;
				} else {
					v120 = v102;
					break 'b7;
				}
			}
			v121 = v120;
			v122 = and_r(v63, v121);
			v123 = orr_r(v62, v122);
			v124 = bic_r(v63, v123);
			v125 = any(&v124);
			if v125 {
				'b12: {
					v127 = fla(cx.fp as u64 + 19968, 208);
					v128 = fla(cx.fp as u64 + 26624, 208);
					v129 = (l64(v76)[first(&v124)] as u64);
					v130 = (l64(v82)[first(&v124)] as u64);
					i9a4b7297137c0c57(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v53, v129, v130, true);
					v132 = fla(cx.fp as u64 + 102912, 208);
					cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 102912), iota(0), 208), &v124, 208);
					cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v124, 208);
					v135 = fla(cx.fp as u64 + 33280, 64);
					v136 = add64(v76, splat64(4u64 as u64));
					v137 = lda_u32(v136, v124);
					v138 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v53, v137);
					v139 = fla(cx.fp as u64 + 20172, 208);
					v140 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
					v141 = fla(cx.fp as u64 + 35328, 64);
					v142 = (l64(v138)[first(&v124)] as u64);
					v144 = eq64(v138, splat64(v142 as u64));
					v145 = bic_r(v124, v144);
					v146 = any(&v145);
					if v146 {
						i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v138, v140);
						v150 = fla(cx.fp as u64 + 86528, 64);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 86528), iota(0), 64), &v124, 64);
						break 'b12;
					} else {
						i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v142, v140);
						v154 = fla(cx.fp as u64 + 86528, 64);
						cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 86528), iota(0), 64), &v124, 64);
						break 'b12;
					}
				}
				'b15: {
					cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v124, 64);
					v158 = lda_u32(v136, v124);
					v159 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v53, v158);
					v160 = fla(cx.fp as u64 + 37632, 104);
					v162 = lda_u32(add64(v76, splat64(12u64 as u64)), v124);
					v163 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v53, v162);
					v164 = fla(cx.fp as u64 + 83456, 64);
					cpy(at((cx.fp as u64 + 83456), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v124, 64);
					v166 = ld_u64(((cx.fp as u64 + 83456)) as *const u8, iota(0), 64);
					v168 = lda_u32(add64(v166, splat64(4u64 as u64)), v124);
					v169 = fla(cx.fp as u64 + 40960, 104);
					v170 = (l64(v163)[first(&v124)] as u64);
					v172 = eq64(v163, splat64(v170 as u64));
					v173 = bic_r(v124, v172);
					v174 = (l64(v127)[first(&v124)] as u64);
					v176 = eq64(v127, splat64(v174 as u64));
					v177 = bic_r(v124, v176);
					v178 = orr_r(v173, v177);
					v179 = any(&v178);
					if v179 {
						iea75c9095b1e2fb3(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v163, v127, v168);
						v182 = fla(cx.fp as u64 + 109056, 104);
						cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 109056), iota(0), 104), &v124, 104);
						break 'b15;
					} else {
						ic23d58b507615ccd(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v124, v170, v174, v168);
						v186 = fla(cx.fp as u64 + 109056, 104);
						cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 109056), iota(0), 104), &v124, 104);
						break 'b15;
					}
				}
				'b18: {
					cpy(at((cx.fp as u64 + 37632), iota(0), 104), at((cx.fp as u64 + 40960), iota(0), 104), &v124, 104);
					v190 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
					cpy(at((cx.fp as u64 + 83456), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v124, 64);
					v192 = ld_u64(((cx.fp as u64 + 83456)) as *const u8, iota(0), 64);
					v194 = lda_u32(add64(v192, splat64(0u64 as u64)), v124);
					v196 = lda_u32(add64(v190, splat64(24u64 as u64)), v124);
					v198 = clt_r(v196, v194);
					v199 = bic_r(v124, v198);
					v200 = bsl_r(v199, splat(0u32 as u32), v194);
					v202 = clt_r(v95, v200);
					v203 = and_r(v124, v202);
					v204 = bic_r(v124, v202);
					v205 = any(&v203);
					if v205 {
						cpy(at((cx.fp as u64 + 83456), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v203, 64);
						v208 = fla(cx.fp as u64 + 85504, 16);
						v209 = ld_u64(((cx.fp as u64 + 83456)) as *const u8, iota(0), 64);
						{ let i = words1(iota(0)); stj_u64(v203, v209, |j| (((cx.fp as u64 + 85504)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v211 = fla(cx.fp as u64 + 85512, 16);
						v212 = fla(cx.fp as u64 + 83480, 64);
						v213 = ld_u32(((cx.fp as u64 + 83480)) as *const u8, iota(0), 64);
						{ let i = words1(iota(0)); stj_u32(v203, v213, |j| (((cx.fp as u64 + 85512)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v215 = fla(cx.fp as u64 + 85516, 16);
						v216 = fla(cx.fp as u64 + 83500, 64);
						v217 = ld_u32(((cx.fp as u64 + 83500)) as *const u8, iota(0), 64);
						{ let i = words1(iota(0)); stj_u32(v203, v217, |j| (((cx.fp as u64 + 85516)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v219 = fla(cx.fp as u64 + 86016, 16);
						cpy(at((cx.fp as u64 + 86016), iota(0), 16), at((cx.fp as u64 + 85504), iota(0), 16), &v203, 16);
						v221 = fla(cx.fp as u64 + 44544, 16);
						cpy(at((cx.fp as u64 + 44544), iota(0), 16), at((cx.fp as u64 + 86016), iota(0), 16), &v203, 16);
						v223 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
						v224 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
						v225 = fla(cx.fp as u64 + 33296, 64);
						v226 = ld_u32(((cx.fp as u64 + 33296)) as *const u8, iota(0), 64);
						v227 = fla(cx.fp as u64 + 33300, 64);
						v228 = ld_u32(((cx.fp as u64 + 33300)) as *const u8, iota(0), 64);
						cpy(at((cx.fp as u64 + 83456), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v203, 64);
						v230 = ld_u64(((cx.fp as u64 + 83456)) as *const u8, iota(0), 64);
						v232 = lda_u32(add64(v230, splat64(0u64 as u64)), v203);
						v233 = (((cx.fp as u64 + 33296).wrapping_add(first(&v203) as u64 * 64)) as *const u32).read_unaligned();
						i71322bc4ca3a2198(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v203, v221, v223, 24u32, v224, v233, v228, v232, v95);
						break 'b18;
					} else {
						break 'b18;
					}
				}
				v237 = any(&v204);
				if v237 {
					'b23: {
						v239 = fla(cx.fp as u64 + 54016, 472);
						v240 = (l64(v127)[first(&v204)] as u64);
						v242 = eq64(v127, splat64(v240 as u64));
						v243 = bic_r(v204, v242);
						v244 = (l64(v159)[first(&v204)] as u64);
						v246 = eq64(v159, splat64(v244 as u64));
						v247 = bic_r(v204, v246);
						v248 = orr_r(v243, v247);
						v249 = any(&v248);
						if v249 {
							icd90bafd3a7bf594(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v127, v159);
							v253 = fla(cx.fp as u64 + 120320, 472);
							cpy(at((cx.fp as u64 + 54016), iota(0), 472), at((cx.fp as u64 + 120320), iota(0), 472), &v204, 472);
							break 'b23;
						} else {
							i2a5175db0ec3e0bc(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v240, v244);
							v257 = fla(cx.fp as u64 + 120320, 472);
							cpy(at((cx.fp as u64 + 54016), iota(0), 472), at((cx.fp as u64 + 120320), iota(0), 472), &v204, 472);
							break 'b23;
						}
					}
					'b26: {
						v260 = fla(cx.fp as u64 + 45056, 280);
						v261 = (l64(v160)[first(&v204)] as u64);
						v263 = eq64(v160, splat64(v261 as u64));
						v264 = bic_r(v204, v263);
						v265 = (l64(v239)[first(&v204)] as u64);
						v267 = eq64(v239, splat64(v265 as u64));
						v268 = bic_r(v204, v267);
						v269 = orr_r(v264, v268);
						v270 = orr_r(v269, v247);
						v271 = any(&v270);
						if v271 {
							i5e27b1c11fa3d46e(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v160, v239, v159);
							v274 = fla(cx.fp as u64 + 111104, 280);
							cpy(at((cx.fp as u64 + 45056), iota(0), 280), at((cx.fp as u64 + 111104), iota(0), 280), &v204, 280);
							break 'b26;
						} else {
							i98ce5c6c4580df03(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v261, v265, v244);
							v278 = (cx.fp as u64 + 111104);
							cpy(at((cx.fp as u64 + 45056), iota(0), 280), [(v278 as u64); 16], &v204, 280);
							break 'b26;
						}
					}
					'b29: {
						v281 = ld_u64(((cx.fp as u64 + 33280)) as *const u8, iota(0), 64);
						v282 = ld_u64(((cx.fp as u64 + 37632)) as *const u8, iota(0), 104);
						v283 = fla(cx.fp as u64 + 37656, 104);
						v284 = ld_u32(((cx.fp as u64 + 37656)) as *const u8, iota(0), 104);
						v285 = fla(cx.fp as u64 + 37660, 104);
						v286 = ld_u32(((cx.fp as u64 + 37660)) as *const u8, iota(0), 104);
						v287 = fla(cx.fp as u64 + 69120, 216);
						v288 = any(&v243);
						if v288 {
							id6b7b29ada36098a(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v127);
							v291 = fla(cx.fp as u64 + 98816, 216);
							cpy(at((cx.fp as u64 + 69120), iota(0), 216), at((cx.fp as u64 + 98816), iota(0), 216), &v204, 216);
							break 'b29;
						} else {
							ia6aa0775d6b99888(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v240);
							v295 = fla(cx.fp as u64 + 98816, 216);
							cpy(at((cx.fp as u64 + 69120), iota(0), 216), at((cx.fp as u64 + 98816), iota(0), 216), &v204, 216);
							break 'b29;
						}
					}
					'b32: {
						v298 = ld_u32(((cx.fp as u64 + 69120)) as *const u8, iota(0), 216);
						v299 = fla(cx.fp as u64 + 76032, 216);
						if v288 {
							id6b7b29ada36098a(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v127);
							v302 = fla(cx.fp as u64 + 98816, 216);
							cpy(at((cx.fp as u64 + 76032), iota(0), 216), at((cx.fp as u64 + 98816), iota(0), 216), &v204, 216);
							break 'b32;
						} else {
							ia6aa0775d6b99888(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v240);
							v306 = fla(cx.fp as u64 + 98816, 216);
							cpy(at((cx.fp as u64 + 76032), iota(0), 216), at((cx.fp as u64 + 98816), iota(0), 216), &v204, 216);
							break 'b32;
						}
					}
					v310 = ld_u32(((cx.fp as u64 + 76032).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v311 = add_r(v298, v310);
					cpy(at((cx.fp as u64 + 83456), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v204, 64);
					v313 = ld_u64(((cx.fp as u64 + 83456)) as *const u8, iota(0), 64);
					v315 = lda_u32(add64(v313, splat64(4u64 as u64)), v204);
					v316 = mul_r(v311, v315);
					i20f9cea8a1fb8715(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v204, v260, v281, 32u32, v282, v284, v286, v316, sub_r(v95, v200));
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
		iefd5717cb60ce443(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v47, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `merge_digests`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e072c1f9a07e91d(cx: Cx) {
	let mut v9: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u32;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: u32;
	let mut v51: u64;
	let mut v56: u32;
	let mut v58: u32;
	let mut v59: u32;
	let mut v62: u32;
	let mut v66: u32;
	let mut v71: u32;
	let mut v76: u32;
	let mut v90: u32;
	let mut v91: R<1>;
	let mut v92: u32;
	let mut v93: u64;
	let mut v94: u64;
	let mut v96: u64;
	let mut v99: u32;
	let mut v80: u32;
	let mut v85: u32;
	let mut v103: u32;
	let mut v107: u64;
	let mut v110: u64;
	let mut v116: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v124: u64;
	let mut v129: u32;
	let mut v130: bool;
	let mut v144: R<1>;
	let mut v141: u32;
	let mut v142: bool;
	let mut v135: u32;
	let mut v136: bool;
	let mut v145: bool;
	let mut v153: R<1>;
	let mut v149: u32;
	let mut v151: R<1>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: u64;
	let mut v173: u32;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<1>;
	let mut v177: R<2>;
	let mut v178: u64;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v161: u32;
	let mut v155: i32;
	let mut v157: R<1>;
	let mut v185: R<2>;
	let mut v189: R<2>;
	let mut v193: u32;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v197: u32;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v201: R<2>;
	let mut v203: R<1>;
	let mut v204: R<2>;
	let mut v205: u64;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: u64;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v217: R<2>;
	let mut v221: R<2>;
	let mut v225: R<2>;
	let mut v227: R<2>;
	let mut v229: R<2>;
	let mut v231: R<2>;
	let mut v233: R<2>;
	let mut v235: R<1>;
	let mut v237: u32;
	let mut v238: R<2>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<2>;
	let mut v242: u64;
	let mut v245: R<1>;
	let mut v247: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v260: R<1>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<1>;
	let mut v269: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: u32;
	let mut v287: R<2>;
	let mut v288: u32;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v298: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v303: R<1>;
	let mut v305: R<2>;
	let mut v307: R<2>;
	let mut v309: R<1>;
	let mut v311: R<2>;
	let mut v312: u32;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v320: R<1>;
	let mut v323: R<2>;
	let mut v326: R<1>;
	let mut v329: R<2>;
	let mut v338: u32;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: u64;
	let mut v366: R<2>;
	let mut v367: u64;
	let mut v368: R<2>;
	let mut v342: u32;
	let mut v347: u32;
	let mut v349: u64;
	let mut v353: u32;
	let mut v355: u64;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: u64;
	let mut v363: u32;
	let mut v370: R<2>;
	let mut v374: R<2>;
	let mut v376: R<2>;
	let mut v378: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v388: R<1>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: u64;
	let mut v401: u64;
	let mut v402: u32;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v409: R<1>;
	'b5: {
		v9 = R([vdupq_n_u32(u32::MAX); 1]);
		v10 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(3) as u64);
		v14 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v42 = (cx.tg as u64 + 0);
		v43 = (cx.tg as u64 + 272);
		v44 = 0u32;
		v51 = 0u64;
		v56 = (((v13.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v58 = (((v13.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v59 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v37 != 0)) {
			v62 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v66 = (((v37.wrapping_add((((v38 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v62 >= v66)) {
				return;
			} else {
				v71 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v76 = (((v37.wrapping_add((((v38.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v71 >= v76)) {
					return;
				} else {
					v80 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v85 = (((v37.wrapping_add((((v38.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v80 >= v85)) {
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
	v90 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v91 = iota(cx.lid0);
	v92 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v93 = (cx.fp as u64 + 16896);
	v94 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v10, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36);
	v96 = (cx.fp as u64 + 71168);
	{ let f = [(v96 as u64); 16]; core::ptr::copy(f[first(&v9)] as *const u8, (v94 as u64) as *mut u8, 176); }
	{ let f = [(v94 as u64); 16]; core::ptr::copy(f[first(&v9)] as *const u8, (v93 as u64) as *mut u8, 176); }
	v99 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v15, v13, v90);
	if ((v99 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v103 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v15, v13, v99);
			v107 = v11.wrapping_add((((v99.wrapping_mul(v56) as u64)).wrapping_mul(4u64)));
			v110 = v12.wrapping_add(((v99.wrapping_mul(v58) as u64)));
			v116 = ((v99.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v117 = v14.wrapping_add(v116);
			v118 = v15.wrapping_add(v116);
			v119 = v90.wrapping_sub(v103);
			v121 = ceq_r(v91, splat(0u32 as u32));
			v122 = any(&v121);
			if v122 {
				'b17: {
					v124 = v42.wrapping_add(0u64);
					v129 = (((v117.wrapping_add((((0u32.wrapping_add(v59) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v130 = (v119 >= v129);
					if v130 {
						v144 = splat(if v130 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v141 = (((v118.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v142 = (v141 != 0u32);
							if v142 {
								v153 = splat(if v142 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v149 = (((v118.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v151 = bsl_r(v121, splat(if ((v149 != 0u32)) { u32::MAX } else { 0 }), splat(if v142 { u32::MAX } else { 0 }));
								v153 = v151;
								break 'b24;
							}
						}
						v155 = (words1(and_r(v153, splat(1)))[first(&v121)] as i32);
						v157 = bsl_r(v121, splat(if ((v155 != 0)) { u32::MAX } else { 0 }), splat(if v130 { u32::MAX } else { 0 }));
						v144 = v157;
						break 'b17;
					}
				}
				'b27: {
					v145 = (words1(v144)[first(&v121)] != 0);
					if v145 {
						v161 = 1u32;
						break 'b27;
					} else {
						v161 = 0u32;
						break 'b27;
					}
				}
				(((v124 as u64)) as *mut u32).write_unaligned(v161);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v135 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v136 = (v135 != 0u32);
		if v136 {
			return;
		} else {
			'b28: {
				v165 = fla(cx.fp as u64 + 29184, 208);
				v166 = fla(cx.fp as u64 + 35840, 208);
				i9a4b7297137c0c57(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v93, v107, v110, false);
				v168 = fla(cx.fp as u64 + 73728, 208);
				cpy(at((cx.fp as u64 + 35840), iota(0), 208), at((cx.fp as u64 + 73728), iota(0), 208), &v9, 208);
				cpy(at((cx.fp as u64 + 29184), iota(0), 208), at((cx.fp as u64 + 35840), iota(0), 208), &v9, 208);
				v171 = fla(cx.fp as u64 + 42496, 64);
				v172 = v107.wrapping_add(4u64);
				v173 = (((v172 as u64)) as *const u32).read_unaligned();
				v174 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v93, splat(v173 as u32));
				v175 = fla(cx.fp as u64 + 29388, 208);
				v176 = ld_u32(((cx.fp as u64 + 29388)) as *const u8, iota(0), 208);
				v177 = fla(cx.fp as u64 + 44544, 64);
				v178 = (l64(v174)[first(&v9)] as u64);
				v180 = eq64(v174, splat64(v178 as u64));
				v181 = bic_r(v9, v180);
				v182 = any(&v181);
				if v182 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v174, v176);
					v185 = fla(cx.fp as u64 + 57344, 64);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), at((cx.fp as u64 + 57344), iota(0), 64), &v9, 64);
					break 'b28;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v178, v176);
					v189 = fla(cx.fp as u64 + 57344, 64);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), at((cx.fp as u64 + 57344), iota(0), 64), &v9, 64);
					break 'b28;
				}
			}
			'b31: {
				cpy(at((cx.fp as u64 + 42496), iota(0), 64), at((cx.fp as u64 + 44544), iota(0), 64), &v9, 64);
				v193 = (((v172 as u64)) as *const u32).read_unaligned();
				v194 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v93, splat(v193 as u32));
				v195 = fla(cx.fp as u64 + 46848, 104);
				v197 = (((v107.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v198 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v93, splat(v197 as u32));
				v199 = fla(cx.fp as u64 + 54272, 64);
				cpy(at((cx.fp as u64 + 54272), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v9, 64);
				v201 = ld_u64(((cx.fp as u64 + 54272)) as *const u8, iota(0), 64);
				v203 = lda_u32(add64(v201, splat64(4u64 as u64)), R([vdupq_n_u32(u32::MAX); 1]));
				v204 = fla(cx.fp as u64 + 50176, 104);
				v205 = (l64(v198)[first(&v9)] as u64);
				v207 = eq64(v198, splat64(v205 as u64));
				v208 = bic_r(v9, v207);
				v209 = (l64(v165)[first(&v9)] as u64);
				v211 = eq64(v165, splat64(v209 as u64));
				v212 = bic_r(v9, v211);
				v213 = orr_r(v208, v212);
				v214 = any(&v213);
				if v214 {
					iea75c9095b1e2fb3(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v198, v165, v203);
					v217 = fla(cx.fp as u64 + 79872, 104);
					cpy(at((cx.fp as u64 + 50176), iota(0), 104), at((cx.fp as u64 + 79872), iota(0), 104), &v9, 104);
					break 'b31;
				} else {
					ic23d58b507615ccd(Cx { fp: cx.fp.wrapping_add(54272), ..cx }, v9, v205, v209, v203);
					v221 = fla(cx.fp as u64 + 79872, 104);
					cpy(at((cx.fp as u64 + 50176), iota(0), 104), at((cx.fp as u64 + 79872), iota(0), 104), &v9, 104);
					break 'b31;
				}
			}
			cpy(at((cx.fp as u64 + 46848), iota(0), 104), at((cx.fp as u64 + 50176), iota(0), 104), &v9, 104);
			v225 = fla(cx.fp as u64 + 54272, 208);
			cpy(at((cx.fp as u64 + 54272), iota(0), 208), at((cx.fp as u64 + 29184), iota(0), 208), &v9, 208);
			v227 = fla(cx.fp as u64 + 60928, 64);
			cpy(at((cx.fp as u64 + 60928), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v9, 64);
			v229 = fla(cx.fp as u64 + 62976, 104);
			cpy(at((cx.fp as u64 + 62976), iota(0), 104), at((cx.fp as u64 + 46848), iota(0), 104), &v9, 104);
			v231 = fla(cx.fp as u64 + 70656, 64);
			cpy(at((cx.fp as u64 + 70656), iota(0), 64), at((cx.fp as u64 + 60928), iota(0), 64), &v9, 64);
			v233 = ld_u64(((cx.fp as u64 + 70656)) as *const u8, iota(0), 64);
			v235 = lda_u32(add64(v233, splat64(0u64 as u64)), R([vdupq_n_u32(u32::MAX); 1]));
			(v237, v238, v239, v240, v241, v242) = (0u32, splat64(v51 as u64), splat(v44 as u32), splat(v44 as u32), splat64(v51 as u64), 0u64);
			'l32: loop {
				'b35: {
					v245 = add_r(splat(v119.wrapping_mul(64u32).wrapping_add(v237) as u32), v91);
					v247 = clt_r(add_r(splat(v237 as u32), v91), splat(64u32 as u32));
					v250 = and_r(v247, clt_r(v245, v235));
					v251 = any(&v250);
					if v251 {
						v253 = ld_u64(((cx.fp as u64 + 60928)) as *const u8, iota(0), 64);
						v254 = fla(cx.fp as u64 + 60964, 64);
						v255 = ld_u32(((cx.fp as u64 + 60964)) as *const u8, iota(0), 64);
						v256 = mul_r(splat(4u32 as u32), v245);
						v260 = lda_u32(add64(v253, cat_w(add_r(v255, v256), R([vdupq_n_u32(0); 1]))), v250);
						v261 = i0129bef851116a23(Cx { fp: cx.fp.wrapping_add(70656), ..cx }, v250, v225, v260);
						v262 = bsl_w(v250, v261, splat64(0u64 as u64));
						v263 = ld_u64(((cx.fp as u64 + 60928)) as *const u8, iota(0), 64);
						v264 = fla(cx.fp as u64 + 60968, 64);
						v265 = ld_u32(((cx.fp as u64 + 60968)) as *const u8, iota(0), 64);
						v269 = lda_u32(add64(v263, cat_w(add_r(v265, v256), R([vdupq_n_u32(0); 1]))), v250);
						v271 = ceq_r(v269, splat(1u32 as u32));
						v272 = and_r(v250, v271);
						v273 = bic_r(v250, v271);
						v274 = bsl_w(v272, v262, v238);
						v276 = bsl_w(v273, sub64(splat64(0u64 as u64), v262), v274);
						v277 = bsl_w(v250, v276, splat64(0u64 as u64));
						(v280, v281) = (v277, v276);
						break 'b35;
					} else {
						(v280, v281) = (splat64(0u64 as u64), v238);
						break 'b35;
					}
				}
				v282 = fla(cx.fp as u64 + 68864, 16);
				v283 = and_r(v91, splat(15));
				v284 = R(core::array::from_fn(|r| vshlq_u32(v91.0[r], vdupq_n_s32(-4))));
				v285 = v92.checked_div(16u32).unwrap_or(0);
				(v287, v288, v289, v290) = (v280, 1u32, v239, v240);
				'l36: loop {
					v291 = lo::<1, 2>(v287);
					v292 = { let v = words1(v291); let l = words1(splat(v288 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
					v293 = iota(cx.lid0 % 32);
					v295 = cge_r(v293, splat(v288 as u32));
					v296 = bic_r(v9, v295);
					v298 = bsl_r(v296, v291, bsl_r(v295, v292, v289));
					v300 = lo::<1, 2>(shr64(v287, (32u64 as u32) % 64));
					v301 = { let v = words1(v300); let l = words1(splat(v288 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
					v303 = bsl_r(v296, v300, bsl_r(v295, v301, v290));
					v305 = shl64(cat_w(v303, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
					v307 = orr_r(v305, cat_w(v298, R([vdupq_n_u32(0); 1])));
					v309 = cge_r(v283, splat(v288 as u32));
					v311 = bsl_w(v309, add64(v287, v307), v287);
					v312 = v288.wrapping_shl(1u32 as u32);
					if ((v312 < 16u32)) {
						(v287, v288, v289, v290) = (v311, v312, v298, v303);
						continue 'l36;
					} else {
						'b41: {
							v317 = ceq_r(v283, splat(15u32 as u32));
							v318 = any(&v317);
							if v318 {
								v320 = mul_r(splat(2u32 as u32), v284);
								v323 = add64(splat64(v43 as u64), mul64(cat_w(v320, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
								{ let i = words1(v320); stj_u32(v317, (lo::<1, 2>(v311)), |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v326 = add_r(v320, splat(1u32 as u32));
								v329 = add64(splat64(v43 as u64), mul64(cat_w(v326, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
								{ let i = words1(v326); stj_u32(v317, (lo::<1, 2>(shr64(v311, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								break 'b41;
							} else {
								break 'b41;
							}
						}
						'b45: {
							if ((0u32 < v285)) {
								(v338, v339, v340, v341) = (0u32, v241, splat64(0u64 as u64), 0u64);
								'l44: loop {
									v342 = 2u32.wrapping_mul(v338);
									v347 = (((v43.wrapping_add((((v342.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									v349 = ((v347 as u64)).wrapping_shl(32u64 as u32);
									v353 = (((v43.wrapping_add((((v342 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									v355 = (v349 | ((v353 as u64)));
									v357 = clt_r(splat(v338 as u32), v284);
									v358 = bic_r(v9, v357);
									v360 = bsl_w(v358, splat64(0u64 as u64), bsl_w(v357, splat64(v355 as u64), v339));
									v361 = add64(v340, v360);
									v362 = v341.wrapping_add(v355);
									v363 = v338.wrapping_add(1u32);
									if ((v363 < v285)) {
										(v338, v339, v340, v341) = (v363, v360, v361, v362);
										continue 'l44;
									} else {
										(v366, v367, v368) = (v361, v362, v360);
										break 'b45;
									}
								}
							} else {
								(v366, v367, v368) = (splat64(0u64 as u64), 0u64, v241);
								break 'b45;
							}
						}
						'b50: {
							v370 = fla(cx.fp as u64 + 73216, 16);
							{ let i = words1(iota(0)); stjf_u64(sub64(add64(v366, v311), v280), |j| (((cx.fp as u64 + 73216)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
							v374 = fla(cx.fp as u64 + 73224, 16);
							{ let i = words1(iota(0)); stjf_u64(splat64(v367 as u64), |j| (((cx.fp as u64 + 73224)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
							v376 = fla(cx.fp as u64 + 73728, 16);
							cpy(at((cx.fp as u64 + 73728), iota(0), 16), at((cx.fp as u64 + 73216), iota(0), 16), &v9, 16);
							v378 = fla(cx.fp as u64 + 69376, 16);
							cpy(at((cx.fp as u64 + 69376), iota(0), 16), at((cx.fp as u64 + 73728), iota(0), 16), &v9, 16);
							cpy(at((cx.fp as u64 + 68864), iota(0), 16), at((cx.fp as u64 + 69376), iota(0), 16), &v9, 16);
							if v251 {
								v386 = ld_u64(((cx.fp as u64 + 62976)) as *const u8, iota(0), 104);
								v387 = fla(cx.fp as u64 + 62984, 104);
								v388 = ld_u32(((cx.fp as u64 + 62984)) as *const u8, iota(0), 104);
								v392 = add64(v386, cat_w(add_r(v388, mul_r(splat(8u32 as u32), v245)), R([vdupq_n_u32(0); 1])));
								v393 = ld_u64(((cx.fp as u64 + 68864)) as *const u8, iota(0), 16);
								sta_u64(v392, v250, add64(splat64(v242 as u64), v393));
								break 'b50;
							} else {
								break 'b50;
							}
						}
						v398 = fla(cx.fp as u64 + 68872, 16);
						v399 = ld_u64(((cx.fp as u64 + 68872)) as *const u8, iota(0), 16);
						v400 = (((cx.fp as u64 + 68872).wrapping_add(first(&v9) as u64 * 16)) as *const u64).read_unaligned();
						v401 = v242.wrapping_add(v400);
						v402 = v237.wrapping_add(v92);
						if ((v402 < 64u32)) {
							(v237, v238, v239, v240, v241, v242) = (v402, v281, v298, v303, v368, v401);
							continue 'l32;
						} else {
							if v122 {
								v407 = ld_u64(((cx.fp as u64 + 62976)) as *const u8, iota(0), 104);
								v408 = fla(cx.fp as u64 + 62988, 104);
								v409 = ld_u32(((cx.fp as u64 + 62988)) as *const u8, iota(0), 104);
								sta_u64(add64(v407, cat_w(add_r(v409, splat(8u32.wrapping_mul(v119) as u32)), R([vdupq_n_u32(0); 1]))), v121, splat64(v401 as u64));
								return;
							} else {
								return;
							}
						}
					}
				}
			}
		}
	}
}

/// `wave_gate_pick_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e17e9a32568011e(cx: Cx) {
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
	i1c78dd3c45a1075b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_enc_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e3d0de6b41f69ee(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
								v145 = i9c4e25e10fcb728e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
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

/// `ord_a0`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e6da63c492acce0(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v2: R<1>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v16: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v24: u32;
	let mut v21: u32;
	let mut v22: bool;
	let mut v30: u64;
	let mut v40: u32;
	'b4: {
		v2 = k;
		v11 = (((a0.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
		v13 = (((a0.wrapping_add(120u64) as u64)) as *const u32).read_unaligned();
		v15 = (((a0.wrapping_add(132u64) as u64)) as *const u32).read_unaligned();
		v16 = (v11 as u64);
		if ((64u64 < v16)) {
			(v19, v20) = (0u32, 64u64);
			'l3: loop {
				v21 = v19.wrapping_add(1u32);
				v22 = any(&v2);
				if v22 {
					v30 = v20.wrapping_mul(16u64);
					if v22 {
						if ((v30 < v16)) {
							(v19, v20) = (v21, v30);
							continue 'l3;
						} else {
							v24 = v21;
							break 'b4;
						}
					} else {
						v24 = v21;
						break 'b4;
					}
				} else {
					v24 = v21;
					break 'b4;
				}
			}
		} else {
			v24 = 0u32;
			break 'b4;
		}
	}
	'b11: {
		if ((v24.checked_rem(2u32).unwrap_or(0) == 0u32)) {
			v40 = v13;
			break 'b11;
		} else {
			v40 = v15;
			break 'b11;
		}
	}
	return v40;
}

/// `delta_wide_grid`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e9a1fe775a52a1f(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v5: R<1>;
	let mut v15: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v23: u64;
	let mut v27: u64;
	let mut v30: u32;
	let mut v31: u32;
	let mut v49: u32;
	let mut v39: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: bool;
	let mut v64: u32;
	'b4: {
		v5 = k;
		v15 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a1 as u64)) as *const u32).read_unaligned();
		v18 = (137u32 & ((!15u32)));
		v19 = v18.wrapping_add(192u32);
		v23 = a0.wrapping_add((((v15.wrapping_mul(v19) as u64)).wrapping_mul(4u64)));
		v27 = v23.wrapping_add((((v16.wrapping_mul(36u32) as u64)).wrapping_mul(4u64)));
		if ((0u32 < v15)) {
			(v30, v31) = (0u32, 0u32);
			'l3: loop {
				(((v27.wrapping_add((((3u32.wrapping_add(v30) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v31);
				v39 = v30.wrapping_mul(v19).wrapping_add(v18).wrapping_add(64u32);
				v45 = (((a0.wrapping_add((((v39.wrapping_add(3u32.wrapping_mul(v16)) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v46 = v31.wrapping_add(v45);
				v47 = any(&v5);
				if v47 {
					v64 = v30.wrapping_add(1u32);
					if v47 {
						if ((v64 < v15)) {
							(v30, v31) = (v64, v46);
							continue 'l3;
						} else {
							v49 = v46;
							break 'b4;
						}
					} else {
						v49 = v46;
						break 'b4;
					}
				} else {
					v49 = v46;
					break 'b4;
				}
			}
		} else {
			v49 = 0u32;
			break 'b4;
		}
	}
	(((v27.wrapping_add((((3u32.wrapping_add(v15) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v49);
	(((v27.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(v49);
	(((v27.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(1u32);
	(((v27.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(1u32);
	return ;
}

/// `consolidate_ranges_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ea1991b6320d5e0(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v42: u64;
	let mut v43: u32;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v59: R<2>;
	let mut v63: u32;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v83: u64;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v91: R<2>;
	let mut v95: R<2>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v102: R<2>;
	let mut v106: R<2>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<2>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	'b5: {
		v2 = k;
		v13 = (l64(a0)[first(&v2)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = (l64(a3)[first(&v2)] as u64);
		v19 = eq64(a3, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			'b6: {
				v24 = fla(cx.fp as u64 + 7424, 208);
				v25 = fla(cx.fp as u64 + 14080, 208);
				v26 = any(&v16);
				if v26 {
					i6daeba1c0a4be76b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, a1, a2, true);
					v33 = fla(cx.fp as u64 + 58880, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 58880), iota(0), 208), &v2, 208);
					break 'b6;
				} else {
					i9a4b7297137c0c57(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v13, a1, a2, true);
					v37 = fla(cx.fp as u64 + 58880, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 58880), iota(0), 208), &v2, 208);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v2, 208);
				v41 = fla(cx.fp as u64 + 20736, 64);
				v42 = a1.wrapping_add(4u64);
				v43 = (((v42 as u64)) as *const u32).read_unaligned();
				v44 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, splat(v43 as u32));
				v45 = fla(cx.fp as u64 + 7628, 208);
				v46 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v47 = fla(cx.fp as u64 + 22784, 64);
				v48 = (l64(v44)[first(&v2)] as u64);
				v50 = eq64(v44, splat64(v48 as u64));
				v51 = bic_r(v2, v50);
				v52 = any(&v51);
				if v52 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v44, v46);
					v55 = fla(cx.fp as u64 + 42496, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v2, 64);
					break 'b9;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v48, v46);
					v59 = fla(cx.fp as u64 + 42496, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 42496), iota(0), 64), &v2, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v2, 64);
			v63 = (((v42 as u64)) as *const u32).read_unaligned();
			v64 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, splat(v63 as u32));
			v65 = fla(cx.fp as u64 + 39424, 64);
			cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
			v67 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
			v69 = lda_u32(add64(v67, splat64(8u64 as u64)), v2);
			v71 = cne_r(v69, splat(0u32 as u32));
			v72 = bic_r(v2, v71);
			v73 = any(&v72);
			if v73 {
				'b14: {
					v75 = fla(cx.fp as u64 + 39424, 208);
					cpy(at((cx.fp as u64 + 39424), iota(0), 208), at((cx.fp as u64 + 7424), iota(0), 208), &v72, 208);
					v77 = fla(cx.fp as u64 + 39608, 208);
					v78 = ld_u64(((cx.fp as u64 + 39608)) as *const u8, iota(0), 208);
					v80 = lda_u32(add64(v78, splat64(0u64 as u64)), v72);
					v81 = add_r(v80, splat(8u32 as u32));
					v82 = fla(cx.fp as u64 + 25088, 216);
					v83 = (l64(v24)[first(&v72)] as u64);
					v85 = eq64(v24, splat64(v83 as u64));
					v86 = bic_r(v72, v85);
					v87 = any(&v86);
					if v87 {
						id6b7b29ada36098a(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v72, v24);
						v91 = fla(cx.fp as u64 + 54784, 216);
						cpy(at((cx.fp as u64 + 25088), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v72, 216);
						break 'b14;
					} else {
						ia6aa0775d6b99888(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v72, v83);
						v95 = fla(cx.fp as u64 + 54784, 216);
						cpy(at((cx.fp as u64 + 25088), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v72, 216);
						break 'b14;
					}
				}
				'b17: {
					v98 = ld_u32(((cx.fp as u64 + 25088)) as *const u8, iota(0), 216);
					v99 = fla(cx.fp as u64 + 32000, 216);
					if v87 {
						id6b7b29ada36098a(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v72, v24);
						v102 = fla(cx.fp as u64 + 54784, 216);
						cpy(at((cx.fp as u64 + 32000), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v72, 216);
						break 'b17;
					} else {
						ia6aa0775d6b99888(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v72, v83);
						v106 = fla(cx.fp as u64 + 54784, 216);
						cpy(at((cx.fp as u64 + 32000), iota(0), 216), at((cx.fp as u64 + 54784), iota(0), 216), &v72, 216);
						break 'b17;
					}
				}
				v110 = ld_u32(((cx.fp as u64 + 32000).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v111 = add_r(v98, v110);
				cpy(at((cx.fp as u64 + 39424), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v72, 64);
				v113 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
				v115 = lda_u32(add64(v113, splat64(4u64 as u64)), v72);
				v116 = mul_r(v111, v115);
				v118 = cgt_r(v81, v116);
				v119 = bic_r(v72, v118);
				v121 = bsl_r(v72, bsl_r(v119, v116, v81), splat(0u32 as u32));
				v30 = v121;
				break 'b5;
			} else {
				v30 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v28 = ie9146200f7a947da(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v13, a1, a2, v17, a4, a5);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `merge_encsum_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ef6b634b72a6fc4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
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
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v120: u64;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v128: R<2>;
	let mut v132: R<2>;
	let mut v136: u32;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v140: u32;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v146: R<1>;
	let mut v147: R<2>;
	let mut v148: u64;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: u64;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v160: R<2>;
	let mut v164: R<2>;
	let mut v168: R<2>;
	let mut v169: u64;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: u64;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: u64;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v187: R<2>;
	let mut v191: R<2>;
	v6 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7936);
	v49 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 73216);
	{ let f = [(v51 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v54 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(16u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v6, v83);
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
		v94 = and_r(v6, v93);
		v95 = bic_r(v6, v94);
		v96 = any(&v95);
		if v96 {
			'b13: {
				v107 = fla(cx.fp as u64 + 19968, 208);
				v108 = fla(cx.fp as u64 + 26624, 208);
				i9a4b7297137c0c57(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v62, v65, false);
				v110 = fla(cx.fp as u64 + 75776, 208);
				cpy(at((cx.fp as u64 + 26624), iota(0), 208), at((cx.fp as u64 + 75776), iota(0), 208), &v95, 208);
				cpy(at((cx.fp as u64 + 19968), iota(0), 208), at((cx.fp as u64 + 26624), iota(0), 208), &v95, 208);
				v113 = fla(cx.fp as u64 + 33280, 64);
				v114 = v62.wrapping_add(4u64);
				v115 = (((v114 as u64)) as *const u32).read_unaligned();
				v116 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, splat(v115 as u32));
				v117 = fla(cx.fp as u64 + 20172, 208);
				v118 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v119 = fla(cx.fp as u64 + 35328, 64);
				v120 = (l64(v116)[first(&v95)] as u64);
				v122 = eq64(v116, splat64(v120 as u64));
				v123 = bic_r(v95, v122);
				v124 = any(&v123);
				if v124 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v116, v118);
					v128 = fla(cx.fp as u64 + 59392, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 59392), iota(0), 64), &v95, 64);
					break 'b13;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v120, v118);
					v132 = fla(cx.fp as u64 + 59392, 64);
					cpy(at((cx.fp as u64 + 35328), iota(0), 64), at((cx.fp as u64 + 59392), iota(0), 64), &v95, 64);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 33280), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v95, 64);
				v136 = (((v114 as u64)) as *const u32).read_unaligned();
				v137 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, splat(v136 as u32));
				v138 = fla(cx.fp as u64 + 37632, 104);
				v140 = (((v62.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v141 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, splat(v140 as u32));
				v142 = fla(cx.fp as u64 + 56320, 64);
				cpy(at((cx.fp as u64 + 56320), iota(0), 64), at((cx.fp as u64 + 33280), iota(0), 64), &v95, 64);
				v144 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 64);
				v146 = lda_u32(add64(v144, splat64(4u64 as u64)), v95);
				v147 = fla(cx.fp as u64 + 40960, 104);
				v148 = (l64(v141)[first(&v95)] as u64);
				v150 = eq64(v141, splat64(v148 as u64));
				v151 = bic_r(v95, v150);
				v152 = (l64(v107)[first(&v95)] as u64);
				v154 = eq64(v107, splat64(v152 as u64));
				v155 = bic_r(v95, v154);
				v156 = orr_r(v151, v155);
				v157 = any(&v156);
				if v157 {
					iea75c9095b1e2fb3(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v141, v107, v146);
					v160 = fla(cx.fp as u64 + 81920, 104);
					cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 81920), iota(0), 104), &v95, 104);
					break 'b16;
				} else {
					ic23d58b507615ccd(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v148, v152, v146);
					v164 = fla(cx.fp as u64 + 81920, 104);
					cpy(at((cx.fp as u64 + 40960), iota(0), 104), at((cx.fp as u64 + 81920), iota(0), 104), &v95, 104);
					break 'b16;
				}
			}
			'b19: {
				cpy(at((cx.fp as u64 + 37632), iota(0), 104), at((cx.fp as u64 + 40960), iota(0), 104), &v95, 104);
				v168 = fla(cx.fp as u64 + 44288, 352);
				v169 = (l64(v113)[first(&v95)] as u64);
				v171 = eq64(v113, splat64(v169 as u64));
				v172 = bic_r(v95, v171);
				v173 = orr_r(v155, v172);
				v174 = (l64(v137)[first(&v95)] as u64);
				v176 = eq64(v137, splat64(v174 as u64));
				v177 = bic_r(v95, v176);
				v178 = orr_r(v173, v177);
				v179 = (l64(v138)[first(&v95)] as u64);
				v181 = eq64(v138, splat64(v179 as u64));
				v182 = bic_r(v95, v181);
				v183 = orr_r(v178, v182);
				v184 = any(&v183);
				if v184 {
					ia7de1ffda967d1d5(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v107, v113, v137, v138);
					v187 = fla(cx.fp as u64 + 87552, 352);
					cpy(at((cx.fp as u64 + 44288), iota(0), 352), at((cx.fp as u64 + 87552), iota(0), 352), &v95, 352);
					break 'b19;
				} else {
					ib98b3f0be987ad79(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v152, v169, v174, v179);
					v191 = fla(cx.fp as u64 + 87552, 352);
					cpy(at((cx.fp as u64 + 44288), iota(0), 352), at((cx.fp as u64 + 87552), iota(0), 352), &v95, 352);
					break 'b19;
				}
			}
			id997faa18dbe5cad(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v168, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `k0_nodes`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f404a319580f778(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v15: u32;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v29: u64;
	let mut v33: R<1>;
	let mut v37: R<1>;
	let mut v35: R<1>;
	'b3: {
		v1 = k;
		v9 = (l64(a0)[first(&v1)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = any(&v12);
		if v13 {
			v15 = 8u32.wrapping_mul(a2);
			v21 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
			v23 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v1, a0, splat(((v21 as u32)) as u32));
			v29 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
			v33 = lda_u32(add64(add64(v23, splat64(((v29 as u64)) as u64)), splat64(24u64 as u64)), v1);
			v37 = v33;
			break 'b3;
		} else {
			v35 = i7bae9655b2cd17f1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, a1, a2);
			v37 = v35;
			break 'b3;
		}
	}
	return v37;
}

/// `consolidate_xpasses`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f4b265963c616a2(cx: Cx) {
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
	iefd5717cb60ce443(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_xpasses_again_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f8256aad1115790(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v5: R<1>;
	let mut v34: R<1>;
	let mut v36: u32;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v84: R<1>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v118: u64;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v127: R<2>;
	let mut v128: R<1>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<1>;
	let mut v137: R<2>;
	let mut v138: u64;
	let mut v139: u64;
	let mut v140: u64;
	let mut v141: u64;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v154: bool;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v162: R<1>;
	let mut v166: R<2>;
	let mut v167: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v196: R<1>;
	let mut v173: R<1>;
	let mut v177: R<2>;
	let mut v178: R<1>;
	let mut v181: R<2>;
	let mut v182: u64;
	let mut v183: u64;
	let mut v184: u64;
	let mut v185: u64;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: u32;
	v5 = k;
	v34 = R([vdupq_n_u32(0); 1]);
	v36 = 0u32;
	v44 = (l64(a3)[first(&v5)] as u64);
	v46 = eq64(a3, splat64(v44 as u64));
	v47 = bic_r(v5, v46);
	v48 = any(&v47);
	if v48 {
		v50 = (cx.fp as u64 + 7680);
		v51 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v53 = (cx.fp as u64 + 37376);
		{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v51 as u64) as *mut u8, 176); }
		{ let f = [(v51 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v50 as u64) as *mut u8, 176); }
		v57 = cne_r(a27, splat(0u32 as u32));
		v58 = and_r(v5, v57);
		v59 = bic_r(v5, v58);
		v60 = any(&v59);
		if v60 {
			(v66, v67, v68, v69) = (v59, splat(0u32 as u32), splat(v36 as u32), splat(v36 as u32));
			'l5: loop {
				'b10: {
					v70 = any(&v66);
					if v70 {
						v74 = lda_u32(add64(a3, splat64(8u64 as u64)), v66);
						v76 = clt_r(v67, v74);
						v77 = and_r(v66, v76);
						v78 = any(&v77);
						if v78 {
							'b15: {
								v84 = mul_r(v67, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v86 = mul64(cat_w(v84, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v87 = add64(splat64(a4 as u64), v86);
								v88 = add64(splat64(a5 as u64), v86);
								v89 = lda_u32(a3, v77);
								v94 = lda_u32(add64(v87, mul64(cat_w(add_r(splat(32u32 as u32), v89), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v77);
								v95 = ceq_r(v94, splat(0u32 as u32));
								v96 = v95;
								v97 = bic_r(v77, v96);
								v98 = any(&v97);
								if v98 {
									v102 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v97, v84), 4);
									v103 = cne_r(v102, splat(0u32 as u32));
									v104 = v103;
									v105 = bic_r(v97, v104);
									v107 = ld_u32(base_on(&v105, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v105, v84), 4);
									v110 = bsl_r(v97, orr_r(v103, cne_r(v107, splat(0u32 as u32))), v95);
									v113 = v110;
									break 'b15;
								} else {
									v113 = v95;
									break 'b15;
								}
							}
							'b18: {
								v114 = v113;
								v115 = and_r(v77, v114);
								v116 = any(&v115);
								if v116 {
									v118 = (l64(v87)[first(&v115)] as u64);
									i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v115, v118, a3, 0u32);
									v122 = v115;
									break 'b18;
								} else {
									v122 = v34;
									break 'b18;
								}
							}
							'b23: {
								v123 = bic_r(v77, v122);
								v124 = bic_r(v123, v58);
								v125 = any(&v124);
								if v125 {
									'b24: {
										v127 = add64(a3, splat64(12u64 as u64));
										v128 = lda_u32(v127, v124);
										v132 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v67, v128), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										v133 = add64(a3, splat64(16u64 as u64));
										v134 = lda_u32(v133, v124);
										v137 = add64(splat64(a2 as u64), cat_w(mul_r(v67, v134), R([vdupq_n_u32(0); 1])));
										v138 = (l64(v132)[first(&v124)] as u64);
										v139 = (l64(v137)[first(&v124)] as u64);
										v140 = (l64(v87)[first(&v124)] as u64);
										v141 = (l64(v88)[first(&v124)] as u64);
										v142 = i3c369d847fae118e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v124, splat64(v50 as u64), v138, v139, a3, v140, v141);
										v143 = lda_u32(a3, v124);
										v147 = add64(v87, mul64(cat_w(add_r(splat(32u32 as u32), v143), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										v148 = v142;
										v149 = and_r(v124, v148);
										v150 = bic_r(v124, v148);
										v152 = bsl_r(v150, splat(0u32 as u32), bsl_r(v149, splat(1u32 as u32), v68));
										sta_u32(v147, v124, v152);
										v154 = any(&v149);
										if v154 {
											v162 = lda_u32(a3, v149);
											v166 = add64(v87, mul64(cat_w(add_r(splat(160u32 as u32), v162), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											v167 = lda_u32(v166, v149);
											sta_u32(v166, v149, add_r(v167, splat(1u32 as u32)));
											break 'b24;
										} else {
											break 'b24;
										}
									}
									'b29: {
										if v154 {
											v173 = lda_u32(v127, v149);
											v177 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v67, v173), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											v178 = lda_u32(v133, v149);
											v181 = add64(splat64(a2 as u64), cat_w(mul_r(v67, v178), R([vdupq_n_u32(0); 1])));
											v182 = (l64(v177)[first(&v149)] as u64);
											v183 = (l64(v181)[first(&v149)] as u64);
											v184 = (l64(v87)[first(&v149)] as u64);
											v185 = (l64(v88)[first(&v149)] as u64);
											v186 = i17e609757a5b7f3e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v149, splat64(v50 as u64), v182, v183, a3, v184, v185);
											v187 = bsl_r(v149, v186, v69);
											v190 = v187;
											break 'b29;
										} else {
											v190 = v69;
											break 'b29;
										}
									}
									v191 = bsl_r(v150, splat(0u32 as u32), v190);
									v192 = (words1(v191)[first(&v124)] as u32);
									i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v124, v140, a3, v192);
									(v157, v158) = (v152, v191);
									break 'b23;
								} else {
									(v157, v158) = (v68, v69);
									break 'b23;
								}
							}
							v159 = bic_r(v77, v58);
							v160 = any(&v159);
							if v160 {
								v196 = bsl_r(v159, add_r(v67, splat(1u32 as u32)), v67);
								(v66, v67, v68, v69) = (v159, v196, v157, v158);
								continue 'l5;
							} else {
								break 'b10;
							}
						} else {
							break 'b10;
						}
					} else {
						break 'b10;
					}
				}
				if v60 {
					i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v59, a5, a3);
					return ;
				} else {
					return ;
				}
			}
		} else {
			return ;
		}
	} else {
		ib3ee712e6a57c5c9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, a1, a2, v44, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `k0_pass_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7fc5f6973939a062(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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

/// `same_cols`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7fd7c0d6215f838e(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<1>, a3: R<2>, a4: R<1>, a5: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v9: R<1>;
	let mut v12: bool;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v33: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v58: R<1>;
	'b4: {
		v2 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v12 = false;
		v13 = (l64(a0)[first(&v2)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = (l64(a3)[first(&v2)] as u64);
		v19 = eq64(a3, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			(v29, v30, v31, v32) = (v2, splat(0u32 as u32), splat(if v12 { u32::MAX } else { 0 }), v9);
			'l3: loop {
				'b9: {
					v33 = any(&v29);
					if v33 {
						v41 = clt_r(v30, splat(a5 as u32));
						v42 = and_r(v29, v41);
						v43 = any(&v42);
						if v43 {
							v46 = ia80ed9764a92c818(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v42, a0, splat(a1 as u32), a2, v30);
							v47 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v42, a3, a4, v30);
							v49 = ne64(v46, v47);
							v50 = and_r(v42, v49);
							v51 = bsl_r(v50, splat(if false { u32::MAX } else { 0 }), v31);
							v52 = orr_r(v32, v50);
							v53 = bic_r(v42, v52);
							v54 = any(&v53);
							if v54 {
								v58 = bsl_r(v53, add_r(v30, splat(1u32 as u32)), v30);
								(v29, v30, v31, v32) = (v53, v58, v51, v52);
								continue 'l3;
							} else {
								(v35, v36) = (v52, v51);
								break 'b9;
							}
						} else {
							(v35, v36) = (v32, v31);
							break 'b9;
						}
					} else {
						(v35, v36) = (v32, v31);
						break 'b9;
					}
				}
				v37 = bic_r(v2, v35);
				v38 = bsl_r(v37, splat(if true { u32::MAX } else { 0 }), v36);
				v27 = v38;
				break 'b4;
			}
		} else {
			v25 = if7112e3d2a8febdd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v13, a1, a2, v17, a4, a5);
			v27 = v25;
			break 'b4;
		}
	}
	return v27;
}

/// `ukl_blocks`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7fdada940bb3c188(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64) {
	let mut v0: R<1>;
	let mut v22: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v64: u64;
	v0 = k;
	v22 = (cx.fp as u64 + 5376);
	(((v22 as u64)) as *mut u64).write_unaligned(a0);
	v24 = (cx.fp as u64 + 5384);
	(((v24 as u64)) as *mut u64).write_unaligned(a1);
	v26 = (cx.fp as u64 + 5392);
	(((v26 as u64)) as *mut u64).write_unaligned(a2);
	v28 = (cx.fp as u64 + 5400);
	(((v28 as u64)) as *mut u64).write_unaligned(a3);
	v30 = (cx.fp as u64 + 5408);
	(((v30 as u64)) as *mut u64).write_unaligned(a4);
	v32 = (cx.fp as u64 + 5416);
	(((v32 as u64)) as *mut u64).write_unaligned(a5);
	v34 = (cx.fp as u64 + 5424);
	(((v34 as u64)) as *mut u64).write_unaligned(a6);
	v36 = (cx.fp as u64 + 5432);
	(((v36 as u64)) as *mut u64).write_unaligned(a7);
	v38 = (cx.fp as u64 + 5440);
	(((v38 as u64)) as *mut u64).write_unaligned(a8);
	v40 = (cx.fp as u64 + 5448);
	(((v40 as u64)) as *mut u64).write_unaligned(a9);
	v42 = (cx.fp as u64 + 5456);
	(((v42 as u64)) as *mut u64).write_unaligned(a10);
	v44 = (cx.fp as u64 + 5464);
	(((v44 as u64)) as *mut u64).write_unaligned(a11);
	v46 = (cx.fp as u64 + 5472);
	(((v46 as u64)) as *mut u64).write_unaligned(a12);
	v48 = (cx.fp as u64 + 5480);
	(((v48 as u64)) as *mut u64).write_unaligned(a13);
	v50 = (cx.fp as u64 + 5488);
	(((v50 as u64)) as *mut u64).write_unaligned(a14);
	v52 = (cx.fp as u64 + 5496);
	(((v52 as u64)) as *mut u64).write_unaligned(a15);
	v54 = (cx.fp as u64 + 5504);
	(((v54 as u64)) as *mut u64).write_unaligned(a16);
	v56 = (cx.fp as u64 + 5512);
	(((v56 as u64)) as *mut u64).write_unaligned(a17);
	v58 = (cx.fp as u64 + 5520);
	(((v58 as u64)) as *mut u64).write_unaligned(a18);
	v60 = (cx.fp as u64 + 5528);
	(((v60 as u64)) as *mut u64).write_unaligned(a19);
	v62 = (cx.fp as u64 + 5536);
	(((v62 as u64)) as *mut u64).write_unaligned(a20);
	v64 = (cx.fp as u64 + 10752);
	{ let f = [(v22 as u64); 16]; core::ptr::copy(f[first(&v0)] as *const u8, (v64 as u64) as *mut u8, 168); }
	return ;
}

/// `sort_items`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8001fc7989b94c01(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) -> u32 {
	let mut v8: R<1>;
	let mut v16: u64;
	let mut v18: u32;
	let mut v19: bool;
	let mut v40: u32;
	'b3: {
		v8 = k;
		v16 = (((a1 as u64)) as *const u64).read_unaligned();
		v18 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v19 = ic9f04f01bdb36707(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, a0);
		if ((!v19)) {
			(((a2.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(1u32);
			v40 = 0u32;
			break 'b3;
		} else {
			(((v16.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v16.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(64u32);
			(((v16.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v16.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(64u32);
			(((v16.wrapping_add(28u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v16.wrapping_add(32u64) as u64)) as *mut u32).write_unaligned(64u32);
			(((v16.wrapping_add(36u64) as u64)) as *mut u32).write_unaligned(0u32);
			v40 = v18;
			break 'b3;
		}
	}
	return v40;
}

/// `consolidate_encruns_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i801d466f6f93278c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: u32;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v50: u64;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	'b3: {
		v3 = k;
		v10 = fla(cx.fp as u64 + 7424, 208);
		v11 = fla(cx.fp as u64 + 14080, 208);
		i9a4b7297137c0c57(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, a1, a2, true);
		v13 = fla(cx.fp as u64 + 51712, 208);
		cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 51712), iota(0), 208), &v3, 208);
		cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v3, 208);
		v16 = fla(cx.fp as u64 + 20736, 64);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, splat(v18 as u32));
		v20 = fla(cx.fp as u64 + 7628, 208);
		v21 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v22 = fla(cx.fp as u64 + 22784, 64);
		v23 = (l64(v19)[first(&v3)] as u64);
		v25 = eq64(v19, splat64(v23 as u64));
		v26 = bic_r(v3, v25);
		v27 = any(&v26);
		if v27 {
			i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v19, v21);
			v30 = fla(cx.fp as u64 + 35328, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v3, 64);
			break 'b3;
		} else {
			i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v23, v21);
			v34 = fla(cx.fp as u64 + 35328, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v3, 64);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v3, 64);
		v38 = (((v17 as u64)) as *const u32).read_unaligned();
		v39 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, splat(v38 as u32));
		v40 = fla(cx.fp as u64 + 25088, 104);
		v42 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v43 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, splat(v42 as u32));
		v44 = fla(cx.fp as u64 + 32256, 64);
		cpy(at((cx.fp as u64 + 32256), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v3, 64);
		v46 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
		v48 = lda_u32(add64(v46, splat64(4u64 as u64)), v3);
		v49 = fla(cx.fp as u64 + 28416, 104);
		v50 = (l64(v43)[first(&v3)] as u64);
		v52 = eq64(v43, splat64(v50 as u64));
		v53 = bic_r(v3, v52);
		v54 = (l64(v10)[first(&v3)] as u64);
		v56 = eq64(v10, splat64(v54 as u64));
		v57 = bic_r(v3, v56);
		v58 = orr_r(v53, v57);
		v59 = any(&v58);
		if v59 {
			iea75c9095b1e2fb3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v43, v10, v48);
			v62 = fla(cx.fp as u64 + 57856, 104);
			cpy(at((cx.fp as u64 + 28416), iota(0), 104), at((cx.fp as u64 + 57856), iota(0), 104), &v3, 104);
			break 'b6;
		} else {
			ic23d58b507615ccd(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v50, v54, v48);
			v66 = fla(cx.fp as u64 + 57856, 104);
			cpy(at((cx.fp as u64 + 28416), iota(0), 104), at((cx.fp as u64 + 57856), iota(0), 104), &v3, 104);
			break 'b6;
		}
	}
	'b9: {
		cpy(at((cx.fp as u64 + 25088), iota(0), 104), at((cx.fp as u64 + 28416), iota(0), 104), &v3, 104);
		cpy(at((cx.fp as u64 + 32256), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v3, 64);
		v71 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
		v73 = lda_u32(add64(v71, splat64(8u64 as u64)), v3);
		v75 = cne_r(v73, splat(0u32 as u32));
		v76 = bic_r(v3, v75);
		v77 = any(&v76);
		if v77 {
			v79 = fla(cx.fp as u64 + 25168, 104);
			v80 = ld_u32(((cx.fp as u64 + 25168)) as *const u8, iota(0), 104);
			v81 = fla(cx.fp as u64 + 25176, 104);
			v82 = ld_u32(((cx.fp as u64 + 25176)) as *const u8, iota(0), 104);
			v84 = cgt_r(v82, splat(1u32 as u32));
			v85 = and_r(v76, v84);
			v86 = bic_r(v76, v84);
			v87 = ld_u32(((cx.fp as u64 + 25176)) as *const u8, iota(0), 104);
			v90 = bsl_r(v76, mul_r(v80, bsl_r(v86, splat(1u32 as u32), v87)), splat(0u32 as u32));
			v93 = v90;
			break 'b9;
		} else {
			v93 = splat(0u32 as u32);
			break 'b9;
		}
	}
	return v93;
}


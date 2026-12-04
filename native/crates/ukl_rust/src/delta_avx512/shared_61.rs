//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `consolidate_xpasses_more`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9d4590cac9f3962a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v7: R<1>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v23: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: u64;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v96: R<2>;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v107: R<2>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: R<2>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v126: R<1>;
	let mut v128: R<2>;
	let mut v129: R<1>;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v138: R<1>;
	'b3: {
		v7 = k;
		v16 = fla(cx.fp as u64 + 7424, 216);
		v17 = fla(cx.fp as u64 + 14336, 216);
		if1e0436c498d59a7(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v7, a0, a1, a2, true);
		v19 = fla(cx.fp as u64 + 60416, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 60416), iota(0), 216), &v7, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v7, 216);
		v22 = fla(cx.fp as u64 + 21248, 64);
		v23 = a1.wrapping_add(4u64);
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		v25 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v7, a0, v24);
		v26 = fla(cx.fp as u64 + 7636, 216);
		v27 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v28 = fla(cx.fp as u64 + 23296, 64);
		v30 = splat(if ((v25 == v25)) { u32::MAX } else { 0 });
		v31 = bic_r(v7, v30);
		v32 = any(&v31);
		if v32 {
			i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v7, splat64(v25 as u64), v27);
			v35 = fla(cx.fp as u64 + 43520, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 43520), iota(0), 64), &v7, 64);
			break 'b3;
		} else {
			i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v7, v25, v27);
			v39 = fla(cx.fp as u64 + 43520, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 43520), iota(0), 64), &v7, 64);
			break 'b3;
		}
	}
	'b8: {
		cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v7, 64);
		v43 = (((v23 as u64)) as *const u32).read_unaligned();
		v44 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v7, a0, v43);
		v45 = fla(cx.fp as u64 + 40448, 64);
		cpy(at((cx.fp as u64 + 40448), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v7, 64);
		v47 = ld_u64(((cx.fp as u64 + 40448)) as *const u8, iota(0), 64);
		v49 = lda_u32(add64(v47, splat64(8u64 as u64)), v7);
		v51 = cne_r(v49, splat(0u32 as u32));
		v52 = and_r(v7, v51);
		v53 = bic_r(v7, v52);
		v54 = any(&v53);
		if v54 {
			'b9: {
				v56 = ld_u64(((cx.fp as u64 + 21248)) as *const u8, iota(0), 64);
				cpy(at((cx.fp as u64 + 40448), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v53, 64);
				v58 = ld_u64(((cx.fp as u64 + 40448)) as *const u8, iota(0), 64);
				v60 = lda_u32(add64(v58, splat64(0u64 as u64)), v53);
				v61 = add64(v56, splat64(24u64 as u64));
				v62 = lda_u32(v61, v53);
				v64 = cge_r(v62, v60);
				v65 = and_r(v53, v64);
				v66 = bic_r(v53, v65);
				v67 = any(&v66);
				if v67 {
					v72 = mul_r(splat(16u32 as u32), v62);
					sta_u32(v61, v66, v72);
					v74 = add64(v56, splat64(28u64 as u64));
					v75 = lda_u32(v74, v66);
					sta_u32(v74, v66, eor_r(v75, splat(1u32 as u32)));
					v79 = bsl_r(v66, clt_r(v72, v60), splat(if false { u32::MAX } else { 0 }));
					v82 = v79;
					break 'b9;
				} else {
					v82 = splat(if false { u32::MAX } else { 0 });
					break 'b9;
				}
			}
			'b12: {
				v83 = ld_u64(((cx.fp as u64 + 21248)) as *const u8, iota(0), 64);
				v84 = fla(cx.fp as u64 + 26112, 216);
				v85 = (l64(v16)[first(&v53)] as u64);
				v87 = eq64(v16, splat64(v85 as u64));
				v88 = bic_r(v53, v87);
				v89 = any(&v88);
				if v89 {
					ic7bdcc9b2de7ea79(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v53, v16);
					v92 = fla(cx.fp as u64 + 56320, 216);
					cpy(at((cx.fp as u64 + 26112), iota(0), 216), at((cx.fp as u64 + 56320), iota(0), 216), &v53, 216);
					break 'b12;
				} else {
					ice990deb45193a4d(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v53, v85);
					v96 = fla(cx.fp as u64 + 56320, 216);
					cpy(at((cx.fp as u64 + 26112), iota(0), 216), at((cx.fp as u64 + 56320), iota(0), 216), &v53, 216);
					break 'b12;
				}
			}
			'b15: {
				v99 = ld_u32(((cx.fp as u64 + 26112)) as *const u8, iota(0), 216);
				v100 = fla(cx.fp as u64 + 33024, 216);
				if v89 {
					ic7bdcc9b2de7ea79(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v53, v16);
					v103 = fla(cx.fp as u64 + 56320, 216);
					cpy(at((cx.fp as u64 + 33024), iota(0), 216), at((cx.fp as u64 + 56320), iota(0), 216), &v53, 216);
					break 'b15;
				} else {
					ice990deb45193a4d(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v53, v85);
					v107 = fla(cx.fp as u64 + 56320, 216);
					cpy(at((cx.fp as u64 + 33024), iota(0), 216), at((cx.fp as u64 + 56320), iota(0), 216), &v53, 216);
					break 'b15;
				}
			}
			'b18: {
				v111 = ld_u32(((cx.fp as u64 + 33024).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v112 = add_r(v99, v111);
				cpy(at((cx.fp as u64 + 40448), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v53, 64);
				v114 = ld_u64(((cx.fp as u64 + 40448)) as *const u8, iota(0), 64);
				v116 = lda_u32(add64(v114, splat64(4u64 as u64)), v53);
				v117 = mul_r(v112, v116);
				v118 = add64(v83, splat64(32u64 as u64));
				v119 = lda_u32(v118, v53);
				v121 = cge_r(v119, v117);
				v122 = and_r(v53, v121);
				v123 = bic_r(v53, v122);
				v124 = any(&v123);
				if v124 {
					v126 = mul_r(splat(16u32 as u32), v119);
					sta_u32(v118, v123, v126);
					v128 = add64(v83, splat64(36u64 as u64));
					v129 = lda_u32(v128, v123);
					sta_u32(v128, v123, eor_r(v129, splat(1u32 as u32)));
					v133 = bsl_r(v123, clt_r(v126, v117), splat(if false { u32::MAX } else { 0 }));
					v136 = v133;
					break 'b18;
				} else {
					v136 = splat(if false { u32::MAX } else { 0 });
					break 'b18;
				}
			}
			v138 = bsl_r(v53, orr_r(v82, v136), splat(if false { u32::MAX } else { 0 }));
			v70 = v138;
			break 'b8;
		} else {
			v70 = splat(if false { u32::MAX } else { 0 });
			break 'b8;
		}
	}
	return v70;
}

/// `square_map_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9d4b3c7bdb2b25aa(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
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
	let mut v139: R<2>;
	let mut v142: u32;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7680);
	v49 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 37376);
	{ let f = [(v51 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v48 as u64); 16], &v57, 176);
				v65 = i005c5798a67d6c93(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v63);
				v67 = ne64(v65, splat64(0u64 as u64));
				v68 = and_r(v57, v67);
				v69 = any(&v68);
				if v69 {
					sta_u32(add64(v65, splat64(0u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(4u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(8u64 as u64)), v68, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v118 = bsl_r(v57, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v57, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v57, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v57, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v139 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v48 as u64); 16], &v111, 176);
								v142 = (((v138.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
								v143 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v111, v139, splat(v142 as u32));
								v145 = lda_u64(add64(v143, splat64(328u64 as u64)), v111);
								v146 = lo::<1, 2>(v145);
								v149 = v146;
								break 'b25;
							} else {
								v149 = splat(v42 as u32);
								break 'b25;
							}
						}
						v151 = (words1(bsl_r(v133, splat(0u32 as u32), v149))[first(&v57)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v88, a3, v151);
						if v58 {
							v154 = v81.wrapping_add(1u32);
							if v58 {
								if ((v154 < v45)) {
									v81 = v154;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `replace_rows_header`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9d7670a02819650f(cx: Cx) {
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
	ie92899bffccae4e6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `k0_pass_header_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9d822926e1f58092(cx: Cx) {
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
	ifbba0991f3387c2f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `plan_lines_fold`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9d875cc8e1ca0e25(cx: Cx) {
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
	i177521653a312747(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_claimant`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9d8b3b106474cf98(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<2>, a8: R<1>, a9: u32, a10: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: u64;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: u64;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: u64;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: u64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v92: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v112: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	'b5: {
		v1 = k;
		v21 = (l64(a0)[first(&v1)] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v1, v23);
		v25 = (l64(a1)[first(&v1)] as u64);
		v27 = eq64(a1, splat64(v25 as u64));
		v28 = bic_r(v1, v27);
		v29 = orr_r(v24, v28);
		v30 = (l64(a2)[first(&v1)] as u64);
		v32 = eq64(a2, splat64(v30 as u64));
		v33 = bic_r(v1, v32);
		v34 = orr_r(v29, v33);
		v35 = (l64(a3)[first(&v1)] as u64);
		v37 = eq64(a3, splat64(v35 as u64));
		v38 = bic_r(v1, v37);
		v39 = orr_r(v34, v38);
		v40 = (l64(a4)[first(&v1)] as u64);
		v42 = eq64(a4, splat64(v40 as u64));
		v43 = bic_r(v1, v42);
		v44 = orr_r(v39, v43);
		v45 = (l64(a5)[first(&v1)] as u64);
		v47 = eq64(a5, splat64(v45 as u64));
		v48 = bic_r(v1, v47);
		v49 = orr_r(v44, v48);
		v50 = (l64(a6)[first(&v1)] as u64);
		v52 = eq64(a6, splat64(v50 as u64));
		v53 = bic_r(v1, v52);
		v54 = orr_r(v49, v53);
		v55 = (l64(a7)[first(&v1)] as u64);
		v57 = eq64(a7, splat64(v55 as u64));
		v58 = bic_r(v1, v57);
		v59 = orr_r(v54, v58);
		v60 = any(&v59);
		if v60 {
			'b6: {
				v62 = add64(a6, splat64(324u64 as u64));
				v63 = lda_u32(v62, v1);
				v70 = lda_u32(add64(a6, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v63, a8), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
				v72 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v70.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
				v73 = v72;
				v74 = bic_r(v1, v73);
				v75 = any(&v74);
				if v75 {
					v81 = ibcb28ad13f584b50(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v74, a1, a4, a6, a8, a9);
					v83 = bsl_r(v74, ceq_r(v81, splat(4294967295u32 as u32)), v72);
					v86 = v83;
					break 'b6;
				} else {
					v86 = v72;
					break 'b6;
				}
			}
			v87 = v86;
			v88 = and_r(v1, v87);
			v89 = bic_r(v1, v88);
			v90 = any(&v89);
			if v90 {
				v92 = lda_u32(v62, v89);
				v99 = lda_u32(add64(a6, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v92, a8), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v89);
				v100 = ia40d695ef8e57a18(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v89, a1, v99, splat(a9 as u32));
				v101 = ie1311c0603058baf(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v89, a1, a4, a6, a8, a9, a10);
				v102 = ia26dbc0acc7a063e(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v89, a0, a1, a2, a3, a4, a5, a6, a7, a8, v100, v101, a9, a10);
				v103 = cne_r(v102, splat(4294967295u32 as u32));
				v104 = v103;
				v105 = and_r(v89, v104);
				v112 = lda_u32(add64(a7, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v102), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v105);
				v116 = and_r(v103, ceq_r(v112, add_r(a8, splat(1u32 as u32))));
				v117 = bic_r(v89, v116);
				v119 = bsl_r(v89, bsl_r(v117, splat(4294967295u32 as u32), v102), splat(4294967295u32 as u32));
				v79 = v119;
				break 'b5;
			} else {
				v79 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v77 = i4f280abd28f31c54(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v21, v25, v30, v35, v40, v45, v50, v55, a8, a9, a10);
			v79 = v77;
			break 'b5;
		}
	}
	return v79;
}

/// `probe_price`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9d98b1bcccfea947(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<2>, a3: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v45: R<2>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	v3 = k;
	(v13, v14, v15) = (v3, a1, splat64(0u64 as u64));
	'l1: loop {
		v16 = any(&v13);
		if v16 {
			v19 = cne_r(v14, splat(4294967295u32 as u32));
			v20 = and_r(v13, v19);
			v21 = any(&v20);
			if v21 {
				'b8: {
					v24 = fla(cx.fp as u64 + 6912, 80);
					v25 = fla(cx.fp as u64 + 9472, 80);
					ib9d12298cde722a6(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v20, a0, v14);
					v27 = fla(cx.fp as u64 + 22016, 80);
					cpy(at((cx.fp as u64 + 9472), iota(0), 80), at((cx.fp as u64 + 22016), iota(0), 80), &v20, 80);
					cpy(at((cx.fp as u64 + 6912), iota(0), 80), at((cx.fp as u64 + 9472), iota(0), 80), &v20, 80);
					v31 = and_r((lo::<1, 2>(a2)), splat(15u32 as u32));
					v32 = fla(cx.fp as u64 + 6976, 80);
					v33 = cne_r(ld_u8(((cx.fp as u64 + 6976)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
					v34 = v33;
					v35 = and_r(v20, v34);
					v36 = bic_r(v20, v34);
					v37 = cgt_r(a3, splat(0u32 as u32));
					v38 = v37;
					v39 = and_r(v35, v38);
					v40 = ld_u64(((cx.fp as u64 + 6912)) as *const u8, iota(0), 80);
					v45 = lda_u64(add64(v40, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), v31)), R([vdupq_n_u32(0); 1]))), v39);
					v48 = and_r(and_r(v37, ne64(v45, splat64(0u64 as u64))), splat(1));
					v49 = any(&v36);
					if v49 {
						v52 = i58ab2e9d8d167b8d(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v36, v24, a2, a3);
						v54 = bsl_r(v36, and_r(v52, splat(1)), v48);
						v57 = v54;
						break 'b8;
					} else {
						v57 = v48;
						break 'b8;
					}
				}
				v59 = cne_r(v57, R([vdupq_n_u32(0); 1]));
				v60 = bic_r(v20, v59);
				v61 = fla(cx.fp as u64 + 6960, 80);
				v62 = ld_u32(((cx.fp as u64 + 6960)) as *const u8, iota(0), 80);
				v63 = fla(cx.fp as u64 + 6956, 80);
				v64 = ld_u32(((cx.fp as u64 + 6956)) as *const u8, iota(0), 80);
				v69 = bsl_w(v20, add64(v15, bsl_w(v60, cat_w(sub_r(v62, v64), R([vdupq_n_u32(0); 1])), splat64(1u64 as u64))), v15);
				v70 = fla(cx.fp as u64 + 6964, 80);
				v71 = ld_u32(((cx.fp as u64 + 6964)) as *const u8, iota(0), 80);
				v72 = bsl_r(v20, v71, v14);
				(v13, v14, v15) = (v20, v72, v69);
				continue 'l1;
			} else {
				return v15;
			}
		} else {
			return v15;
		}
	}
}

/// `ord_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9d9b11dc78aa477f(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64) {
	let mut v2: R<1>;
	let mut v19: u64;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: u32;
	let mut v27: R<2>;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v44: u64;
	let mut v45: u32;
	let mut v48: u32;
	let mut v49: R<2>;
	let mut v51: u64;
	let mut v52: R<2>;
	let mut v53: u32;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: u64;
	let mut v66: bool;
	let mut v129: u32;
	let mut v68: R<2>;
	let mut v69: u64;
	let mut v70: u32;
	let mut v72: R<2>;
	let mut v73: u32;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v79: u64;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<1>;
	let mut v87: R<2>;
	let mut v88: R<1>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v103: R<2>;
	let mut v104: R<1>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v111: R<1>;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v126: R<2>;
	'b3: {
		v2 = k;
		v19 = (cx.fp as u64 + 6144);
		{ let f = [(a2 as u64); 16]; core::ptr::copy(f[first(&v2)] as *const u8, (v19 as u64) as *mut u8, 16); }
		v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v23 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, a0, splat(v22 as u32));
		v24 = fla(cx.fp as u64 + 6912, 144);
		v26 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v27 = fla(cx.fp as u64 + 11520, 80);
		v28 = (l64(a0)[first(&v2)] as u64);
		v30 = eq64(a0, splat64(v28 as u64));
		v31 = bic_r(v2, v30);
		v32 = any(&v31);
		if v32 {
			id71e5632ebc0cf52(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, a0, splat(v26 as u32));
			v35 = fla(cx.fp as u64 + 27648, 80);
			cpy(at((cx.fp as u64 + 11520), iota(0), 80), at((cx.fp as u64 + 27648), iota(0), 80), &v2, 80);
			break 'b3;
		} else {
			i74a805bde1a97b90(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v2, v28, v26);
			v39 = fla(cx.fp as u64 + 27648, 80);
			cpy(at((cx.fp as u64 + 11520), iota(0), 80), at((cx.fp as u64 + 27648), iota(0), 80), &v2, 80);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64 + 6912), iota(0), 144), at((cx.fp as u64 + 11520), iota(0), 80), &v2, 80);
	v43 = fla(cx.fp as u64 + 7008, 144);
	v44 = (cx.fp as u64 + 6152);
	v45 = (((v44 as u64)) as *const u32).read_unaligned();
	{ let i = words1(iota(0)); stj_u32(v2, splat(v45 as u32), |j| (((cx.fp as u64 + 7008)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
	v48 = 0u32;
	'l4: loop {
		'b9: {
			v49 = add64(v24, splat64(80u64 as u64));
			v51 = ((v48 as u64)).wrapping_mul(4u64);
			v52 = add64(v49, splat64(v51 as u64));
			v53 = (((v44 as u64)) as *const u32).read_unaligned();
			v55 = splat(if ((v48 < v53)) { u32::MAX } else { 0 });
			v56 = and_r(v2, v55);
			v57 = bic_r(v2, v55);
			v58 = (((base_on(&v56, (v19 as u64)) as u64)) as *const u64).read_unaligned();
			{ let i = words1(iota(0)); stj_u32(v2, splat((if any(&v57) { 0u32 } else { ((((v58.wrapping_shr(((16u32.wrapping_mul(v48) as u64)) as u32) as u32)) & 65535u32)) }) as u32), |j| (((cx.fp as u64 + 6912).wrapping_add(80u64).wrapping_add((v51 as u64))).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
			v66 = any(&v2);
			if v66 {
				v129 = v48.wrapping_add(1u32);
				if v66 {
					if ((v129 < 4u32)) {
						v48 = v129;
						continue 'l4;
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
		v68 = fla(cx.fp as u64 + 7016, 144);
		v69 = (cx.fp as u64 + 6156);
		v70 = (((v69 as u64)) as *const u32).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v2, splat(v70 as u32), |j| (((cx.fp as u64 + 7016)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v72 = fla(cx.fp as u64 + 7048, 144);
		v73 = (((v69 as u64)) as *const u32).read_unaligned();
		v74 = fla(cx.fp as u64 + 19456, 104);
		cpy(at((cx.fp as u64 + 19456), iota(0), 104), at((cx.fp as u64 + 6912), iota(0), 144), &v2, 104);
		v76 = fla(cx.fp as u64 + 19552, 104);
		v77 = ld_u32(((cx.fp as u64 + 19552)) as *const u8, iota(0), 104);
		v78 = add64(v74, splat64(80u64 as u64));
		v79 = (l64(v23)[first(&v2)] as u64);
		v80 = (((cx.fp as u64 + 19552).wrapping_add(first(&v2) as u64 * 104)) as *const u32).read_unaligned();
		v81 = i1c1b166ce79aa1be(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v2, v79, splat(v73 as u32), v80, v78);
		{ let i = words1(iota(0)); stj_u8(v2, and_r(cne_r(v81, splat(4294967295u32 as u32)), splat(1)), |j| (((cx.fp as u64 + 7048)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v84 = fla(cx.fp as u64 + 7020, 144);
		v85 = fla(cx.fp as u64 + 6960, 144);
		v86 = ld_u32(((cx.fp as u64 + 6960)) as *const u8, iota(0), 144);
		v87 = fla(cx.fp as u64 + 6956, 144);
		v88 = ld_u32(((cx.fp as u64 + 6956)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, sub_r(v86, v88), |j| (((cx.fp as u64 + 7020)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v91 = fla(cx.fp as u64 + 7024, 144);
		v92 = ld_u32(((cx.fp as u64 + 7020)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v92, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))), |j| (((cx.fp as u64 + 7024)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v97 = fla(cx.fp as u64 + 7028, 144);
		v99 = lda_u64(add64(v23, splat64(352u64 as u64)), v2);
		{ let i = words1(iota(0)); stj_u32(v2, add_r(splat(384u32 as u32), (lo::<1, 2>(v99))), |j| (((cx.fp as u64 + 7028)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v103 = fla(cx.fp as u64 + 7032, 144);
		v104 = ld_u32(((cx.fp as u64 + 7028)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, add_r(v104, splat(32u32 as u32)), |j| (((cx.fp as u64 + 7032)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v107 = fla(cx.fp as u64 + 7036, 144);
		v108 = ld_u32(((cx.fp as u64 + 7032)) as *const u8, iota(0), 144);
		v109 = ld_u32(((cx.fp as u64 + 7020)) as *const u8, iota(0), 144);
		v111 = add_r(mul_r(splat(4u32 as u32), v109), splat(7u32 as u32));
		{ let i = words1(iota(0)); stj_u32(v2, add_r(v108, and_r(v111, splat(((!7u32)) as u32))), |j| (((cx.fp as u64 + 7036)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v116 = fla(cx.fp as u64 + 7040, 144);
		v117 = ld_u32(((cx.fp as u64 + 7036)) as *const u8, iota(0), 144);
		v118 = ld_u32(((cx.fp as u64 + 7024)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, add_r(v117, mul_r(splat(8u32 as u32), v118)), |j| (((cx.fp as u64 + 7040)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v122 = fla(cx.fp as u64 + 7044, 144);
		v123 = ld_u32(((cx.fp as u64 + 7040)) as *const u8, iota(0), 144);
		{ let i = words1(iota(0)); stj_u32(v2, add_r(v123, splat(16u32 as u32)), |j| (((cx.fp as u64 + 7044)).wrapping_add(i[j] as u64 * 144)) as *mut u8); }
		v126 = fla(cx.fp as u64 + 14336, 144);
		cpy(at((cx.fp as u64 + 14336), iota(0), 144), at((cx.fp as u64 + 6912), iota(0), 144), &v2, 144);
		return ;
	}
}

/// `intern_place`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9db8667517b8b784(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32, a6: u32) {
	let mut v2: R<1>;
	let mut v18: u64;
	let mut v20: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v32: i32;
	let mut v35: i32;
	let mut v38: u32;
	let mut v43: u64;
	let mut v45: bool;
	let mut v47: u32;
	let mut v50: u64;
	let mut v53: u32;
	let mut v56: u64;
	let mut v61: u64;
	let mut v67: u32;
	v2 = k;
	v18 = (((a0 as u64)) as *const u64).read_unaligned();
	v20 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	if ((a3 == 0u32)) {
		return ;
	} else {
		'b6: {
			v24 = a2.wrapping_add(a3);
			if ((a2 < v24)) {
				v27 = a2;
				'l5: loop {
					v28 = a1.wrapping_add(v27);
					v29 = v20.wrapping_add(72u32);
					v32 = (((v29 & ((!7u32)))) as i32);
					v35 = (((v18.wrapping_add(((v29 as u64))) as u64)) as *const i32).read_unaligned();
					v38 = (v32.wrapping_add(v35.wrapping_mul((8i64 as i32))) as u32);
					v43 = (((v18.wrapping_add(((v38.wrapping_add(8u32.wrapping_mul(v27)) as u64))) as u64)) as *const u64).read_unaligned();
					ibb3286920a987ed7(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, v28, v43);
					v45 = any(&v2);
					if v45 {
						v67 = v27.wrapping_add(1u32);
						if v45 {
							if ((v67 < v24)) {
								v27 = v67;
								continue 'l5;
							} else {
								break 'b6;
							}
						} else {
							break 'b6;
						}
					} else {
						break 'b6;
					}
				}
			} else {
				break 'b6;
			}
		}
		v47 = a4.wrapping_add(a3);
		v50 = v18.wrapping_add(((v20.wrapping_add(56u32) as u64)));
		(((v50 as u64)) as *mut u64).write_unaligned(((v47 as u64)));
		v53 = a5.wrapping_add(a6);
		v56 = v18.wrapping_add(((v20.wrapping_add(40u32) as u64)));
		(((v56 as u64)) as *mut u64).write_unaligned(((v53 as u64)));
		v61 = v18.wrapping_add(((v20.wrapping_add(32u32) as u64)));
		(((v61 as u64)) as *mut u64).write_unaligned(((v24 as u64)));
		return ;
	}
}

/// `order_passes_again_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9dc0fb43a3ec2aea(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v5: R<1>;
	let mut v35: R<1>;
	let mut v43: u32;
	let mut v45: u32;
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
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v79: R<1>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v86: u64;
	let mut v87: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v112: u64;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v128: u64;
	let mut v129: u64;
	let mut v130: u64;
	let mut v131: u64;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v146: u64;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v167: R<1>;
	let mut v154: u64;
	let mut v155: u64;
	let mut v156: u64;
	let mut v157: u64;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v163: u32;
	v5 = k;
	v35 = R([vdupq_n_u32(0); 1]);
	v43 = 0u32;
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7680);
	v52 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v5, v58);
	v60 = bic_r(v5, v59);
	v61 = any(&v60);
	if v61 {
		(v65, v66) = (v60, splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v67 = any(&v65);
				if v67 {
					v71 = clt_r(v66, splat(v45 as u32));
					v72 = and_r(v65, v71);
					v73 = any(&v72);
					if v73 {
						'b13: {
							v79 = mul_r(v66, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
							v81 = mul64(cat_w(v79, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
							v82 = add64(splat64(a4 as u64), v81);
							v83 = add64(splat64(a5 as u64), v81);
							v86 = ((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64);
							v87 = add64(v82, splat64(v86 as u64));
							v88 = ld_u32((0u64.wrapping_add((a4 as u64)).wrapping_add((v86 as u64))) as *const u8, ix_on(v72, v79), 4);
							v89 = ceq_r(v88, splat(0u32 as u32));
							v90 = v89;
							v91 = bic_r(v72, v90);
							v92 = any(&v91);
							if v92 {
								v96 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v91, v79), 4);
								v97 = cne_r(v96, splat(0u32 as u32));
								v98 = v97;
								v99 = bic_r(v91, v98);
								v101 = ld_u32(base_on(&v99, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v99, v79), 4);
								v104 = bsl_r(v91, orr_r(v97, cne_r(v101, splat(0u32 as u32))), v89);
								v107 = v104;
								break 'b13;
							} else {
								v107 = v89;
								break 'b13;
							}
						}
						'b16: {
							v108 = v107;
							v109 = and_r(v72, v108);
							v110 = any(&v109);
							if v110 {
								v112 = (l64(v82)[first(&v109)] as u64);
								i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v112, a3, 0u32);
								v116 = v109;
								break 'b16;
							} else {
								v116 = v35;
								break 'b16;
							}
						}
						'b21: {
							v117 = bic_r(v72, v116);
							v118 = bic_r(v117, v59);
							v119 = any(&v118);
							if v119 {
								'b22: {
									v124 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v66, splat(v48 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v127 = add64(splat64(a2 as u64), cat_w(mul_r(v66, splat(v50 as u32)), R([vdupq_n_u32(0); 1])));
									v128 = (l64(v124)[first(&v118)] as u64);
									v129 = (l64(v127)[first(&v118)] as u64);
									v130 = (l64(v82)[first(&v118)] as u64);
									v131 = (l64(v83)[first(&v118)] as u64);
									v132 = i4c5418197827f37c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v51, v128, v129, a3, v130, v131);
									v133 = v132;
									v134 = bic_r(v118, v133);
									{ let i = words1(v79); stj_u32(v118, bsl_r(v134, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((a4 as u64)).wrapping_add((v86 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v137 = and_r(v118, v133);
									v138 = any(&v137);
									if v138 {
										v146 = ((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64);
										v147 = add64(v82, splat64(v146 as u64));
										v148 = ld_u32((0u64.wrapping_add((a4 as u64)).wrapping_add((v146 as u64))) as *const u8, ix_on(v137, v79), 4);
										{ let i = words1(v79); stj_u32(v137, add_r(v148, splat(1u32 as u32)), |j| ((0u64.wrapping_add((a4 as u64)).wrapping_add((v146 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b22;
									} else {
										break 'b22;
									}
								}
								'b27: {
									if v138 {
										v154 = (l64(v124)[first(&v137)] as u64);
										v155 = (l64(v127)[first(&v137)] as u64);
										v156 = (l64(v82)[first(&v137)] as u64);
										v157 = (l64(v83)[first(&v137)] as u64);
										v158 = i77a379eb0d6585e6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v51, v154, v155, a3, v156, v157);
										v161 = v158;
										break 'b27;
									} else {
										v161 = splat(v43 as u32);
										break 'b27;
									}
								}
								v163 = (words1(bsl_r(v134, splat(0u32 as u32), v161))[first(&v118)] as u32);
								i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v130, a3, v163);
								break 'b21;
							} else {
								break 'b21;
							}
						}
						v141 = bic_r(v72, v59);
						v142 = any(&v141);
						if v142 {
							v167 = bsl_r(v141, add_r(v66, splat(1u32 as u32)), v66);
							(v65, v66) = (v141, v167);
							continue 'l3;
						} else {
							break 'b8;
						}
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			if v61 {
				i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			} else {
				return ;
			}
		}
	} else {
		return ;
	}
}

/// `wv_xbound`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9dd2241d2247c908(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v56: R<1>;
	let mut v58: u64;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v68: bool;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v113: u32;
	let mut v120: u32;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v141: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v210: u64;
	let mut v211: R<1>;
	let mut v213: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v220: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v239: R<2>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v178: R<2>;
	let mut v182: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v284: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v292: R<2>;
	let mut v294: R<2>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v302: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: bool;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: bool;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v321: R<2>;
	let mut v324: R<1>;
	let mut v326: R<1>;
	let mut v327: R<2>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v310: R<1>;
	'b5: {
		v1 = k;
		v12 = 0u32;
		v25 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v27 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v29 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v31 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v32 = add_r(a1, splat(4u32 as u32));
		v35 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v1, v32), 1);
		v36 = i62f59a8eab5620f6(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v1, v25, v35);
		v37 = add_r(a1, splat(12u32 as u32));
		v39 = add64(splat64(v27 as u64), cat_w(v37, R([vdupq_n_u32(0); 1])));
		v40 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v1, v37), 1);
		v42 = and_r(R(core::array::from_fn(|r| vshlq_u32(v40.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
		v44 = ceq_r(v36, splat(4294967295u32 as u32));
		v45 = and_r(v1, v44);
		v46 = bic_r(v1, v45);
		v47 = any(&v46);
		if v47 {
			'b8: {
				v50 = ceq_r(v42, splat(2u32 as u32));
				v51 = and_r(v46, v50);
				v52 = bic_r(v46, v50);
				v53 = any(&v51);
				if v53 {
					'b9: {
						v58 = a0.wrapping_add(208u64);
						v59 = ic75b357c9a7b31de(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v51, v25, v58, v36);
						v61 = cne_r(v59, splat(4294967295u32 as u32));
						v62 = and_r(v51, v61);
						v63 = any(&v62);
						if v63 {
							v70 = fla(cx.fp as u64 + 35840, 48);
							cpy(at((cx.fp as u64 + 35840), iota(0), 48), [(v58 as u64); 16], &v62, 48);
							v72 = fla(cx.fp as u64 + 35848, 48);
							v73 = ld_u64(((cx.fp as u64 + 35848)) as *const u8, iota(0), 48);
							v78 = lda_u32(add64(v73, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v59)), R([vdupq_n_u32(0); 1]))), v62);
							v79 = i4b9c873d0007d9cd(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v62, v58, v59);
							v81 = clt_r(v78, v79);
							v82 = bic_r(v62, v81);
							v85 = bsl_r(v62, bsl_r(v82, splat(0u32 as u32), sub_r(v79, v78)), splat(0u32 as u32));
							v86 = orr_r(v45, v62);
							(v89, v90) = (v86, v85);
							break 'b9;
						} else {
							(v89, v90) = (v45, splat(0u32 as u32));
							break 'b9;
						}
					}
					v91 = bic_r(v51, v89);
					v92 = any(&v91);
					if v92 {
						v94 = fla(cx.fp as u64 + 35840, 48);
						cpy(at((cx.fp as u64 + 35840), iota(0), 48), [(v58 as u64); 16], &v91, 48);
						v96 = fla(cx.fp as u64 + 35872, 48);
						v97 = ld_u32(((cx.fp as u64 + 35872)) as *const u8, iota(0), 48);
						v98 = cle_r(v97, splat(1u32 as u32));
						v99 = v98;
						v100 = bic_r(v91, v99);
						v101 = fla(cx.fp as u64 + 35876, 48);
						v102 = ld_u32(((cx.fp as u64 + 35876)) as *const u8, iota(0), 48);
						v106 = ceq_r(orr_r(v98, ceq_r(v102, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
						v107 = and_r(v91, v106);
						v108 = bsl_r(v107, splat(0u32 as u32), v90);
						v109 = orr_r(v89, v107);
						(v66, v67) = (v108, v109);
						break 'b8;
					} else {
						(v66, v67) = (v90, v89);
						break 'b8;
					}
				} else {
					(v66, v67) = (splat(0u32 as u32), v45);
					break 'b8;
				}
			}
			'b16: {
				v68 = any(&v52);
				if v68 {
					'b17: {
						v113 = (((v29.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v120 = (((v29.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v113.wrapping_mul(v31).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
						v122 = id6ee9e637a67abfd(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v52, a0, v36, v42, ((v120 as i32)));
						v124 = i99159d69acd85455(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v52, v25, a0.wrapping_add(208u64), v36);
						v126 = cne_r(v124, splat(4294967295u32 as u32));
						v127 = and_r(v52, v126);
						v128 = bic_r(v52, v126);
						v129 = any(&v127);
						if v129 {
							v137 = i08d89aac8465725a(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v127, a0, a1, v124);
							v140 = v137;
							break 'b17;
						} else {
							v140 = splat(v12 as u32);
							break 'b17;
						}
					}
					v141 = bsl_r(v128, splat(0u32 as u32), v140);
					v143 = ceq_r(v122, splat(4294967295u32 as u32));
					v144 = and_r(v52, v143);
					v145 = bsl_r(v144, v141, v66);
					v146 = orr_r(v67, v144);
					v147 = bic_r(v52, v146);
					v148 = any(&v147);
					if v148 {
						'b29: {
							v150 = ceq_r(v42, splat(4u32 as u32));
							v151 = v150;
							v152 = and_r(v147, v151);
							v153 = any(&v152);
							if v153 {
								v159 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v36), splat(2u32 as u32))));
								v162 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v152, v159), 1);
								v164 = bsl_r(v152, ceq_r(v162, splat(4294967295u32 as u32)), v150);
								v167 = v164;
								break 'b29;
							} else {
								v167 = v150;
								break 'b29;
							}
						}
						v168 = v167;
						v169 = and_r(v147, v168);
						v170 = bsl_r(v169, splat(0u32 as u32), v145);
						v171 = orr_r(v146, v169);
						v172 = bic_r(v147, v171);
						v173 = any(&v172);
						if v173 {
							v175 = fla(cx.fp as u64 + 10496, 368);
							v176 = fla(cx.fp as u64 + 22272, 368);
							ibd4e19bb254bc060(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v172, a0, a1, v36, v122);
							v178 = fla(cx.fp as u64 + 70656, 368);
							cpy(at((cx.fp as u64 + 22272), iota(0), 368), at((cx.fp as u64 + 70656), iota(0), 368), &v172, 368);
							cpy(at((cx.fp as u64 + 10496), iota(0), 368), at((cx.fp as u64 + 22272), iota(0), 368), &v172, 368);
							i72a523f69dd97823(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v172, splat64(a0 as u64), v175, v36, v124);
							v182 = iec64450d7147b357(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v172, v175);
							v184 = bsl_r(v172, add_r(v182, v141), v170);
							v185 = orr_r(v171, v172);
							(v132, v133) = (v185, v184);
							break 'b16;
						} else {
							(v132, v133) = (v171, v170);
							break 'b16;
						}
					} else {
						(v132, v133) = (v146, v145);
						break 'b16;
					}
				} else {
					(v132, v133) = (v67, v66);
					break 'b16;
				}
			}
			v134 = bic_r(v46, v132);
			v135 = any(&v134);
			if v135 {
				'b28: {
					v188 = mul_r(splat(8u32 as u32), v36);
					v191 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v188, splat(2u32 as u32))));
					v194 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v134, v191), 1);
					v197 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v188, splat(3u32 as u32))));
					v200 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v134, v197), 1);
					v201 = ie10a1baa9a5ced86(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v134, a0, v194);
					v202 = ld_u32((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v134, v37), 1);
					v206 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v202.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v207 = bic_r(v134, v206);
					v208 = bsl_r(v207, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
					v209 = i57caa57c11580bd9(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v134, a0);
					v210 = a0.wrapping_add(208u64);
					v211 = ic8f9758e33e93afa(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v134, v210, v208, splat(if v209 { u32::MAX } else { 0 }));
					v213 = ic8f9758e33e93afa(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v134, v210, sub_r(R([vdupq_n_u32(0); 1]), v208), splat(if v209 { u32::MAX } else { 0 }));
					v215 = ceq_r(v200, splat(4294967295u32 as u32));
					v216 = and_r(v134, v215);
					v217 = any(&v216);
					if v217 {
						v220 = ceq_r(v194, splat(4294967295u32 as u32));
						v223 = orr_r(v220, ceq_r(v213, R([vdupq_n_u32(0); 1])));
						v224 = and_r(v216, v223);
						v225 = bsl_r(v224, splat(0u32 as u32), v133);
						v226 = orr_r(v132, v224);
						v227 = bic_r(v216, v226);
						v228 = any(&v227);
						if v228 {
							v236 = fla(cx.fp as u64 + 11520, 368);
							v237 = fla(cx.fp as u64 + 23296, 368);
							i3c5fed7401b6b61e(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v227, a0, v194);
							v239 = fla(cx.fp as u64 + 53760, 368);
							cpy(at((cx.fp as u64 + 23296), iota(0), 368), at((cx.fp as u64 + 53760), iota(0), 368), &v227, 368);
							cpy(at((cx.fp as u64 + 11520), iota(0), 368), at((cx.fp as u64 + 23296), iota(0), 368), &v227, 368);
							v242 = iec64450d7147b357(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v227, v236);
							v243 = bsl_r(v227, v242, v225);
							v244 = orr_r(v226, v227);
							(v231, v232) = (v244, v243);
							break 'b28;
						} else {
							(v231, v232) = (v226, v225);
							break 'b28;
						}
					} else {
						(v231, v232) = (v132, v133);
						break 'b28;
					}
				}
				v233 = bic_r(v134, v231);
				v234 = any(&v233);
				if v234 {
					'b36: {
						v247 = v211;
						v248 = and_r(v233, v247);
						v249 = bic_r(v233, v247);
						v250 = any(&v248);
						if v250 {
							v253 = ie10a1baa9a5ced86(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v248, a0, v200);
							v254 = sub_r(v253, v201);
							v257 = v254;
							break 'b36;
						} else {
							v257 = splat(v12 as u32);
							break 'b36;
						}
					}
					v258 = bsl_r(v249, splat(0u32 as u32), v257);
					v259 = ceq_r(v194, splat(4294967295u32 as u32));
					v262 = orr_r(v259, ceq_r(v213, R([vdupq_n_u32(0); 1])));
					v263 = and_r(v233, v262);
					v264 = bsl_r(v263, v258, v232);
					v265 = orr_r(v231, v263);
					v266 = bic_r(v233, v265);
					v267 = any(&v266);
					if v267 {
						(v271, v272) = (v266, v200);
						'l39: loop {
							'b44: {
								v273 = any(&v271);
								if v273 {
									v284 = cne_r(v272, splat(4294967295u32 as u32));
									v287 = and_r(v284, cne_r(v272, v194));
									v288 = and_r(v271, v287);
									v289 = any(&v288);
									if v289 {
										v292 = fla(cx.fp as u64 + 12032, 80);
										ib9d12298cde722a6(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v288, a0, v272);
										v294 = fla(cx.fp as u64 + 44544, 80);
										cpy(at((cx.fp as u64 + 12032), iota(0), 80), at((cx.fp as u64 + 44544), iota(0), 80), &v288, 80);
										v297 = ld_u32(((cx.fp as u64 + 12032).wrapping_add(52u64)) as *const u8, iota(0), 80);
										v298 = bsl_r(v288, v297, v272);
										v299 = bic_r(v288, v265);
										(v271, v272) = (v299, v298);
										continue 'l39;
									} else {
										break 'b44;
									}
								} else {
									break 'b44;
								}
							}
							v276 = cne_r(v272, v194);
							v277 = and_r(v266, v276);
							v279 = bsl_r(v277, add_r(v258, v201), v264);
							v280 = orr_r(v265, v277);
							v281 = bic_r(v266, v280);
							v282 = any(&v281);
							if v282 {
								v302 = bsl_r(v281, v200, v272);
								(v305, v306, v307) = (v281, v302, v258);
								'l47: loop {
									'b52: {
										v308 = any(&v305);
										if v308 {
											v313 = cne_r(v306, v194);
											v314 = and_r(v305, v313);
											v315 = any(&v314);
											if v315 {
												v318 = fla(cx.fp as u64 + 12032, 80);
												v319 = fla(cx.fp as u64 + 14592, 80);
												ib9d12298cde722a6(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v314, a0, v306);
												v321 = fla(cx.fp as u64 + 44544, 80);
												cpy(at((cx.fp as u64 + 14592), iota(0), 80), at((cx.fp as u64 + 44544), iota(0), 80), &v314, 80);
												cpy(at((cx.fp as u64 + 12032), iota(0), 80), at((cx.fp as u64 + 14592), iota(0), 80), &v314, 80);
												v324 = if7c1dd5b07e0a47f(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v314, v318);
												v326 = bsl_r(v314, add_r(v307, v324), v307);
												v327 = fla(cx.fp as u64 + 12084, 80);
												v328 = ld_u32(((cx.fp as u64 + 12084)) as *const u8, iota(0), 80);
												v329 = bsl_r(v314, v328, v306);
												v330 = bic_r(v314, v280);
												(v305, v306, v307) = (v330, v329, v326);
												continue 'l47;
											} else {
												break 'b52;
											}
										} else {
											break 'b52;
										}
									}
									v310 = bsl_r(v281, v307, v279);
									v56 = v310;
									break 'b5;
								}
							} else {
								v56 = v279;
								break 'b5;
							}
						}
					} else {
						v56 = v264;
						break 'b5;
					}
				} else {
					v56 = v232;
					break 'b5;
				}
			} else {
				v56 = v133;
				break 'b5;
			}
		} else {
			v56 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v56;
}

/// `merge_digests`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9dd8c9a898e98ff4(cx: Cx) {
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
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v60: u32;
	let mut v64: u32;
	let mut v69: u32;
	let mut v74: u32;
	let mut v88: u32;
	let mut v89: R<1>;
	let mut v90: u32;
	let mut v91: u64;
	let mut v92: u64;
	let mut v94: u64;
	let mut v97: u32;
	let mut v78: u32;
	let mut v83: u32;
	let mut v101: u32;
	let mut v105: u64;
	let mut v108: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v122: u64;
	let mut v127: u32;
	let mut v128: bool;
	let mut v142: R<1>;
	let mut v139: u32;
	let mut v140: bool;
	let mut v133: u32;
	let mut v134: bool;
	let mut v143: bool;
	let mut v151: R<1>;
	let mut v147: u32;
	let mut v149: R<1>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v170: u64;
	let mut v171: u32;
	let mut v172: u64;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v175: R<2>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v159: u32;
	let mut v153: i32;
	let mut v155: R<1>;
	let mut v182: R<2>;
	let mut v186: R<2>;
	let mut v190: u32;
	let mut v191: u64;
	let mut v192: R<2>;
	let mut v194: u32;
	let mut v195: u64;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v200: R<1>;
	let mut v201: R<2>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: u64;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v213: R<2>;
	let mut v217: R<2>;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v225: R<2>;
	let mut v227: R<2>;
	let mut v229: R<2>;
	let mut v231: R<1>;
	let mut v233: u32;
	let mut v234: u64;
	let mut v237: R<1>;
	let mut v239: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v252: R<1>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<1>;
	let mut v261: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v267: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: u32;
	let mut v276: R<2>;
	let mut v277: u32;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v290: R<2>;
	let mut v292: R<2>;
	let mut v294: R<1>;
	let mut v296: R<2>;
	let mut v297: u32;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v305: R<1>;
	let mut v308: R<2>;
	let mut v311: R<1>;
	let mut v314: R<2>;
	let mut v323: u32;
	let mut v324: R<2>;
	let mut v325: u64;
	let mut v349: R<2>;
	let mut v350: u64;
	let mut v326: u32;
	let mut v331: u32;
	let mut v333: u64;
	let mut v337: u32;
	let mut v339: u64;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v344: R<2>;
	let mut v345: u64;
	let mut v346: u32;
	let mut v352: R<2>;
	let mut v356: R<2>;
	let mut v358: R<2>;
	let mut v360: R<2>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v370: R<1>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: u64;
	let mut v383: u64;
	let mut v384: u32;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: R<1>;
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
		v54 = (((v13.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v56 = (((v13.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v57 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v37 != 0)) {
			v60 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v64 = (((v37.wrapping_add((((v38 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v60 >= v64)) {
				return;
			} else {
				v69 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v74 = (((v37.wrapping_add((((v38.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v69 >= v74)) {
					return;
				} else {
					v78 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v83 = (((v37.wrapping_add((((v38.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v78 >= v83)) {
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
	v88 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v89 = iota(cx.lid0);
	v90 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v91 = (cx.fp as u64 + 16896);
	v92 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v9, v10, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36);
	v94 = (cx.fp as u64 + 71680);
	{ let f = [(v94 as u64); 16]; core::ptr::copy(f[first(&v9)] as *const u8, (v92 as u64) as *mut u8, 176); }
	{ let f = [(v92 as u64); 16]; core::ptr::copy(f[first(&v9)] as *const u8, (v91 as u64) as *mut u8, 176); }
	v97 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v9, v15, v13, v88);
	if ((v97 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v101 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v9, v15, v13, v97);
			v105 = v11.wrapping_add((((v97.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v108 = v12.wrapping_add(((v97.wrapping_mul(v56) as u64)));
			v114 = ((v97.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v115 = v14.wrapping_add(v114);
			v116 = v15.wrapping_add(v114);
			v117 = v88.wrapping_sub(v101);
			v119 = ceq_r(v89, splat(0u32 as u32));
			v120 = any(&v119);
			if v120 {
				'b17: {
					v122 = v42.wrapping_add(0u64);
					v127 = (((v115.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v128 = (v117 >= v127);
					if v128 {
						v142 = splat(if v128 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v139 = (((v116.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v140 = (v139 != 0u32);
							if v140 {
								v151 = splat(if v140 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v147 = (((v116.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v149 = bsl_r(v119, splat(if ((v147 != 0u32)) { u32::MAX } else { 0 }), splat(if v140 { u32::MAX } else { 0 }));
								v151 = v149;
								break 'b24;
							}
						}
						v153 = (words1(and_r(v151, splat(1)))[first(&v119)] as i32);
						v155 = bsl_r(v119, splat(if ((v153 != 0)) { u32::MAX } else { 0 }), splat(if v128 { u32::MAX } else { 0 }));
						v142 = v155;
						break 'b17;
					}
				}
				'b27: {
					v143 = (words1(v142)[first(&v119)] != 0);
					if v143 {
						v159 = 1u32;
						break 'b27;
					} else {
						v159 = 0u32;
						break 'b27;
					}
				}
				(((v122 as u64)) as *mut u32).write_unaligned(v159);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v133 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v134 = (v133 != 0u32);
		if v134 {
			return;
		} else {
			'b28: {
				v163 = fla(cx.fp as u64 + 29184, 216);
				v164 = fla(cx.fp as u64 + 36096, 216);
				if1e0436c498d59a7(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v9, v91, v105, v108, false);
				v166 = fla(cx.fp as u64 + 74752, 216);
				cpy(at((cx.fp as u64 + 36096), iota(0), 216), at((cx.fp as u64 + 74752), iota(0), 216), &v9, 216);
				cpy(at((cx.fp as u64 + 29184), iota(0), 216), at((cx.fp as u64 + 36096), iota(0), 216), &v9, 216);
				v169 = fla(cx.fp as u64 + 43008, 64);
				v170 = v105.wrapping_add(4u64);
				v171 = (((v170 as u64)) as *const u32).read_unaligned();
				v172 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v9, v91, v171);
				v173 = fla(cx.fp as u64 + 29396, 216);
				v174 = ld_u32(((cx.fp as u64 + 29396)) as *const u8, iota(0), 216);
				v175 = fla(cx.fp as u64 + 45056, 64);
				v177 = splat(if ((v172 == v172)) { u32::MAX } else { 0 });
				v178 = bic_r(v9, v177);
				v179 = any(&v178);
				if v179 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v9, splat64(v172 as u64), v174);
					v182 = fla(cx.fp as u64 + 57856, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 57856), iota(0), 64), &v9, 64);
					break 'b28;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v9, v172, v174);
					v186 = fla(cx.fp as u64 + 57856, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 57856), iota(0), 64), &v9, 64);
					break 'b28;
				}
			}
			'b31: {
				cpy(at((cx.fp as u64 + 43008), iota(0), 64), at((cx.fp as u64 + 45056), iota(0), 64), &v9, 64);
				v190 = (((v170 as u64)) as *const u32).read_unaligned();
				v191 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v9, v91, v190);
				v192 = fla(cx.fp as u64 + 47360, 104);
				v194 = (((v105.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v195 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v9, v91, v194);
				v196 = fla(cx.fp as u64 + 54784, 64);
				cpy(at((cx.fp as u64 + 54784), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v9, 64);
				v198 = ld_u64(((cx.fp as u64 + 54784)) as *const u8, iota(0), 64);
				v200 = lda_u32(add64(v198, splat64(4u64 as u64)), R([vdupq_n_u32(u32::MAX); 1]));
				v201 = fla(cx.fp as u64 + 50688, 104);
				v203 = splat(if ((v195 == v195)) { u32::MAX } else { 0 });
				v204 = bic_r(v9, v203);
				v205 = (l64(v163)[first(&v9)] as u64);
				v207 = eq64(v163, splat64(v205 as u64));
				v208 = bic_r(v9, v207);
				v209 = orr_r(v204, v208);
				v210 = any(&v209);
				if v210 {
					ie359246c3897969b(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v9, splat64(v195 as u64), v163, v200);
					v213 = fla(cx.fp as u64 + 80896, 104);
					cpy(at((cx.fp as u64 + 50688), iota(0), 104), at((cx.fp as u64 + 80896), iota(0), 104), &v9, 104);
					break 'b31;
				} else {
					id0e6d2572c3ac151(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v9, v195, v205, v200);
					v217 = fla(cx.fp as u64 + 80896, 104);
					cpy(at((cx.fp as u64 + 50688), iota(0), 104), at((cx.fp as u64 + 80896), iota(0), 104), &v9, 104);
					break 'b31;
				}
			}
			cpy(at((cx.fp as u64 + 47360), iota(0), 104), at((cx.fp as u64 + 50688), iota(0), 104), &v9, 104);
			v221 = fla(cx.fp as u64 + 54784, 216);
			cpy(at((cx.fp as u64 + 54784), iota(0), 216), at((cx.fp as u64 + 29184), iota(0), 216), &v9, 216);
			v223 = fla(cx.fp as u64 + 61696, 64);
			cpy(at((cx.fp as u64 + 61696), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v9, 64);
			v225 = fla(cx.fp as u64 + 63744, 104);
			cpy(at((cx.fp as u64 + 63744), iota(0), 104), at((cx.fp as u64 + 47360), iota(0), 104), &v9, 104);
			v227 = fla(cx.fp as u64 + 71168, 64);
			cpy(at((cx.fp as u64 + 71168), iota(0), 64), at((cx.fp as u64 + 61696), iota(0), 64), &v9, 64);
			v229 = ld_u64(((cx.fp as u64 + 71168)) as *const u8, iota(0), 64);
			v231 = lda_u32(add64(v229, splat64(0u64 as u64)), R([vdupq_n_u32(u32::MAX); 1]));
			(v233, v234) = (0u32, 0u64);
			'l32: loop {
				'b35: {
					v237 = add_r(splat(v117.wrapping_mul(64u32).wrapping_add(v233) as u32), v89);
					v239 = clt_r(add_r(splat(v233 as u32), v89), splat(64u32 as u32));
					v242 = and_r(v239, clt_r(v237, v231));
					v243 = any(&v242);
					if v243 {
						v245 = ld_u64(((cx.fp as u64 + 61696)) as *const u8, iota(0), 64);
						v246 = fla(cx.fp as u64 + 61732, 64);
						v247 = ld_u32(((cx.fp as u64 + 61732)) as *const u8, iota(0), 64);
						v248 = mul_r(splat(4u32 as u32), v237);
						v252 = lda_u32(add64(v245, cat_w(add_r(v247, v248), R([vdupq_n_u32(0); 1]))), v242);
						v253 = ie5c6dcb7f0f15495(Cx { fp: cx.fp.wrapping_add(71168), ..cx }, v242, v221, v252);
						v254 = bsl_w(v242, v253, splat64(0u64 as u64));
						v255 = ld_u64(((cx.fp as u64 + 61696)) as *const u8, iota(0), 64);
						v256 = fla(cx.fp as u64 + 61736, 64);
						v257 = ld_u32(((cx.fp as u64 + 61736)) as *const u8, iota(0), 64);
						v261 = lda_u32(add64(v255, cat_w(add_r(v257, v248), R([vdupq_n_u32(0); 1]))), v242);
						v263 = ceq_r(v261, splat(1u32 as u32));
						v264 = bic_r(v242, v263);
						v267 = bsl_w(v242, bsl_w(v264, sub64(splat64(0u64 as u64), v254), v254), splat64(0u64 as u64));
						v270 = v267;
						break 'b35;
					} else {
						v270 = splat64(0u64 as u64);
						break 'b35;
					}
				}
				v271 = fla(cx.fp as u64 + 69632, 16);
				v272 = and_r(v89, splat(15));
				v273 = R(core::array::from_fn(|r| vshlq_u32(v89.0[r], vdupq_n_s32(-4))));
				v274 = v90.checked_div(16u32).unwrap_or(0);
				(v276, v277) = (v270, 1u32);
				'l36: loop {
					v278 = lo::<1, 2>(v276);
					v279 = { let v = words1(v278); let l = words1(splat(v277 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
					v280 = iota(cx.lid0 % 32);
					v282 = cge_r(v280, splat(v277 as u32));
					v283 = bic_r(v9, v282);
					v284 = bsl_r(v283, v278, v279);
					v286 = lo::<1, 2>(shr64(v276, (32u64 as u32) % 64));
					v287 = { let v = words1(v286); let l = words1(splat(v277 as u32)); let b = bits(&v9); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
					v290 = shl64(cat_w(bsl_r(v283, v286, v287), R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
					v292 = orr_r(v290, cat_w(v284, R([vdupq_n_u32(0); 1])));
					v294 = cge_r(v272, splat(v277 as u32));
					v296 = bsl_w(v294, add64(v276, v292), v276);
					v297 = v277.wrapping_shl(1u32 as u32);
					if ((v297 < 16u32)) {
						(v276, v277) = (v296, v297);
						continue 'l36;
					} else {
						'b41: {
							v302 = ceq_r(v272, splat(15u32 as u32));
							v303 = any(&v302);
							if v303 {
								v305 = mul_r(splat(2u32 as u32), v273);
								v308 = add64(splat64(v43 as u64), mul64(cat_w(v305, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
								{ let i = words1(v305); stj_u32(v302, (lo::<1, 2>(v296)), |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v311 = add_r(v305, splat(1u32 as u32));
								v314 = add64(splat64(v43 as u64), mul64(cat_w(v311, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
								{ let i = words1(v311); stj_u32(v302, (lo::<1, 2>(shr64(v296, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v43 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								break 'b41;
							} else {
								break 'b41;
							}
						}
						'b45: {
							if ((0u32 < v274)) {
								(v323, v324, v325) = (0u32, splat64(0u64 as u64), 0u64);
								'l44: loop {
									v326 = 2u32.wrapping_mul(v323);
									v331 = (((v43.wrapping_add((((v326.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									v333 = ((v331 as u64)).wrapping_shl(32u64 as u32);
									v337 = (((v43.wrapping_add((((v326 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									v339 = (v333 | ((v337 as u64)));
									v341 = clt_r(splat(v323 as u32), v273);
									v342 = bic_r(v9, v341);
									v344 = add64(v324, bsl_w(v342, splat64(0u64 as u64), splat64(v339 as u64)));
									v345 = v325.wrapping_add(v339);
									v346 = v323.wrapping_add(1u32);
									if ((v346 < v274)) {
										(v323, v324, v325) = (v346, v344, v345);
										continue 'l44;
									} else {
										(v349, v350) = (v344, v345);
										break 'b45;
									}
								}
							} else {
								(v349, v350) = (splat64(0u64 as u64), 0u64);
								break 'b45;
							}
						}
						'b50: {
							v352 = fla(cx.fp as u64 + 73728, 16);
							{ let i = words1(iota(0)); stjf_u64(sub64(add64(v349, v296), v270), |j| (((cx.fp as u64 + 73728)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
							v356 = fla(cx.fp as u64 + 73736, 16);
							{ let i = words1(iota(0)); stjf_u64(splat64(v350 as u64), |j| (((cx.fp as u64 + 73736)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
							v358 = fla(cx.fp as u64 + 74240, 16);
							cpy(at((cx.fp as u64 + 74240), iota(0), 16), at((cx.fp as u64 + 73728), iota(0), 16), &v9, 16);
							v360 = fla(cx.fp as u64 + 70144, 16);
							cpy(at((cx.fp as u64 + 70144), iota(0), 16), at((cx.fp as u64 + 74240), iota(0), 16), &v9, 16);
							cpy(at((cx.fp as u64 + 69632), iota(0), 16), at((cx.fp as u64 + 70144), iota(0), 16), &v9, 16);
							if v243 {
								v368 = ld_u64(((cx.fp as u64 + 63744)) as *const u8, iota(0), 104);
								v369 = fla(cx.fp as u64 + 63752, 104);
								v370 = ld_u32(((cx.fp as u64 + 63752)) as *const u8, iota(0), 104);
								v374 = add64(v368, cat_w(add_r(v370, mul_r(splat(8u32 as u32), v237)), R([vdupq_n_u32(0); 1])));
								v375 = ld_u64(((cx.fp as u64 + 69632)) as *const u8, iota(0), 16);
								sta_u64(v374, v242, add64(splat64(v234 as u64), v375));
								break 'b50;
							} else {
								break 'b50;
							}
						}
						v380 = fla(cx.fp as u64 + 69640, 16);
						v381 = ld_u64(((cx.fp as u64 + 69640)) as *const u8, iota(0), 16);
						v382 = (((cx.fp as u64 + 69640).wrapping_add(first(&v9) as u64 * 16)) as *const u64).read_unaligned();
						v383 = v234.wrapping_add(v382);
						v384 = v233.wrapping_add(v90);
						if ((v384 < 64u32)) {
							(v233, v234) = (v384, v383);
							continue 'l32;
						} else {
							if v120 {
								v389 = ld_u64(((cx.fp as u64 + 63744)) as *const u8, iota(0), 104);
								v390 = fla(cx.fp as u64 + 63756, 104);
								v391 = ld_u32(((cx.fp as u64 + 63756)) as *const u8, iota(0), 104);
								sta_u64(add64(v389, cat_w(add_r(v391, splat(8u32.wrapping_mul(v117) as u32)), R([vdupq_n_u32(0); 1]))), v119, splat64(v383 as u64));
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

/// `wave_join_scan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9deb4c6c6d2812a6(cx: Cx) {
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
	i4bf5ff9fde8e884b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `chains_place_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9e1a572543e8f25d(cx: Cx) {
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
	i78a412d0bac7c8b1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `enc_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9e1f04b5b96ca9e5(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v21: R<1>;
	let mut v24: R<1>;
	v0 = k;
	v10 = (((a0.wrapping_add(248u64) as u64)) as *const u64).read_unaligned();
	v12 = (((a0.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
	v14 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
	v16 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
	v21 = add_r(splat(v12 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(add_r(splat(v14 as u32), a1), splat(v16 as u32)), a2)));
	v24 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, ix_on(v0, v21), 1);
	return bsl_r(v0, { let w0 = words1(v24); let w1 = words1(splat(v16 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
}

/// `rr_string`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9e279f173987b8a3(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v46: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v67: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	'b3: {
		v2 = k;
		v11 = fla(cx.fp as u64 + 768, 24);
		v12 = fla(cx.fp as u64 + 1536, 24);
		i840fc2dd7384d439(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1);
		v14 = fla(cx.fp as u64 + 5120, 24);
		cpy(at((cx.fp as u64 + 1536), iota(0), 24), at((cx.fp as u64 + 5120), iota(0), 24), &v2, 24);
		cpy(at((cx.fp as u64 + 768), iota(0), 24), at((cx.fp as u64 + 1536), iota(0), 24), &v2, 24);
		v17 = iaf6071256e791ced(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v2, a0, a1);
		v19 = cne_r(and_r(v17, splat(65535u32 as u32)), splat(46u32 as u32));
		v20 = v19;
		v21 = bic_r(v2, v20);
		v22 = fla(cx.fp as u64 + 780, 24);
		v23 = ld_u32(((cx.fp as u64 + 780)) as *const u8, iota(0), 24);
		v24 = fla(cx.fp as u64 + 776, 24);
		v25 = ld_u32(((cx.fp as u64 + 776)) as *const u8, iota(0), 24);
		v28 = orr_r(v19, clt_r(sub_r(v23, v25), splat(2u32 as u32)));
		v29 = v28;
		v30 = bic_r(v2, v29);
		v31 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 24);
		v32 = ld_u32(((cx.fp as u64 + 776)) as *const u8, iota(0), 24);
		v35 = lda_u8(add64(v31, cat_w(v32, R([vdupq_n_u32(0); 1]))), v30);
		v38 = orr_r(v28, cne_r(v35, splat((34i64 as i32) as u32)));
		v39 = v38;
		v40 = bic_r(v2, v39);
		v41 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 24);
		v42 = ld_u32(((cx.fp as u64 + 780)) as *const u8, iota(0), 24);
		v46 = lda_u8(add64(v41, cat_w(sub_r(v42, splat(1u32 as u32)), R([vdupq_n_u32(0); 1]))), v40);
		v50 = orr_r(v38, cne_r(v46, splat((34i64 as i32) as u32)));
		v51 = and_r(v2, v50);
		v52 = bic_r(v2, v51);
		v53 = any(&v52);
		if v53 {
			v55 = fla(cx.fp as u64 + 2304, 24);
			zro(at((cx.fp as u64 + 2304), iota(0), 24), &v52, 24);
			v57 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 24);
			{ let i = words1(iota(0)); stj_u64(v52, v57, |j| (((cx.fp as u64 + 2304)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v59 = fla(cx.fp as u64 + 2312, 24);
			v60 = ld_u32(((cx.fp as u64 + 776)) as *const u8, iota(0), 24);
			{ let i = words1(iota(0)); stj_u32(v52, add_r(v60, splat(1u32 as u32)), |j| (((cx.fp as u64 + 2312)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v63 = fla(cx.fp as u64 + 2316, 24);
			v64 = ld_u32(((cx.fp as u64 + 780)) as *const u8, iota(0), 24);
			{ let i = words1(iota(0)); stj_u32(v52, sub_r(v64, splat(1u32 as u32)), |j| (((cx.fp as u64 + 2316)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			v67 = fla(cx.fp as u64 + 2320, 24);
			{ let i = words1(iota(0)); stj_u8(v52, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 2320)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
			{ let f = at((cx.fp as u64 + 2304), iota(0), 24); core::ptr::copy(f[first(&v52)] as *const u8, (a2 as u64) as *mut u8, 24); }
			v70 = i63011b5f03bd4b77(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v52, v55);
			v71 = bsl_r(v52, v70, splat(if false { u32::MAX } else { 0 }));
			v74 = v71;
			break 'b3;
		} else {
			v74 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v74;
}

/// `consolidate_digests_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9ed58ecb680c026d(cx: Cx) {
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
	i3b8dc395d7833ef6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_count_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9edb8e6b4ae7f095(cx: Cx) {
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
	i2ce7857d8cae4efb(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `phase_bloom_clear`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9ee66f07156b3707(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) {
	let mut v1: R<1>;
	let mut v14: u64;
	let mut v16: u32;
	let mut v19: u32;
	let mut v22: u32;
	let mut v26: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v27: R<1>;
	'b4: {
		v1 = k;
		v14 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v16 = (((a2.wrapping_add(220u64) as u64)) as *const u32).read_unaligned();
		v19 = v16.wrapping_mul(10u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
		if ((1u32 < v19)) {
			v22 = 1u32;
			'l3: loop {
				v23 = v22.wrapping_mul(2u32);
				v24 = any(&v1);
				if v24 {
					if ((v23 < v19)) {
						v22 = v23;
						continue 'l3;
					} else {
						v26 = v23;
						break 'b4;
					}
				} else {
					v26 = v23;
					break 'b4;
				}
			}
		} else {
			v26 = 1u32;
			break 'b4;
		}
	}
	v27 = i470dc879d90e3ae9(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v1, a1, v14, v26, a3);
	{ let i = words1(v27); stj_u64(v1, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `delta_net_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f0e14d4eebe58e1(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v8: R<1>;
	let mut v16: i32;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v36: bool;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v38: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v66: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v95: bool;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v97: R<1>;
	let mut v133: R<1>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v122: R<1>;
	let mut v125: R<2>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	'b4: {
		v4 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v16 = 0i32;
		v17 = (l64(a0)[first(&v4)] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v4, v19);
		v21 = (l64(a1)[first(&v4)] as u64);
		v23 = eq64(a1, splat64(v21 as u64));
		v24 = bic_r(v4, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			(v33, v34, v35) = (v4, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
			'l3: loop {
				'b9: {
					v36 = any(&v33);
					if v36 {
						v52 = lda_u32(add64(a1, splat64(56u64 as u64)), v33);
						v54 = clt_r(v34, v52);
						v55 = and_r(v33, v54);
						v56 = any(&v55);
						if v56 {
							v59 = i7b6224f18cce7685(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v55, a1, a2, v34);
							v61 = i30d0b6efbffa2ea9(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v55, 0u64, 0u32, v35, v59);
							v62 = bsl_w(v55, v61, v35);
							if v56 {
								v66 = bsl_r(v55, add_r(v34, splat(1u32 as u32)), v34);
								(v33, v34, v35) = (v55, v66, v62);
								continue 'l3;
							} else {
								v38 = v62;
								break 'b9;
							}
						} else {
							v38 = v35;
							break 'b9;
						}
					} else {
						v38 = v35;
						break 'b9;
					}
				}
				v39 = i9396a7b51992598c(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v4, 0u64, 0u32, v38, 24301u64);
				v40 = lda_u64(a0, v4);
				v42 = lda_u64(add64(v40, splat64(616u64 as u64)), v4);
				v44 = add64(v40, v42);
				v45 = lda_u64(a0, v4);
				v47 = lda_u32(add64(v45, splat64(632u64 as u64)), v4);
				v49 = and_r((lo::<1, 2>(v39)), v47);
				(v69, v70, v71, v72) = (v4, v49, splat(v16 as u32), v8);
				'l12: loop {
					'b16: {
						v76 = { let a = l64(add64(v44, mul64(cat_w(v70, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)))); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v69); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
						v78 = ceq_r(v76, splat(0u32 as u32));
						v79 = and_r(v69, v78);
						v80 = bsl_r(v79, splat((0i64 as i32) as u32), v71);
						v81 = orr_r(v72, v79);
						v82 = bic_r(v69, v81);
						v83 = any(&v82);
						if v83 {
							(v92, v93, v94) = (v82, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
							'l15: loop {
								'b23: {
									v95 = any(&v92);
									if v95 {
										v103 = lda_u32(add64(a1, splat64(56u64 as u64)), v92);
										v106 = and_r(clt_r(v93, v103), v94);
										v107 = and_r(v92, v106);
										v108 = any(&v107);
										if v108 {
											v111 = lda_u64(a0, v107);
											v113 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v107, v111, sub_r(v76, splat(1u32 as u32)), v93);
											v114 = i7b6224f18cce7685(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v107, a1, a2, v93);
											v116 = bsl_r(v107, eq64(v113, v114), v94);
											v117 = bic_r(v107, v81);
											v118 = any(&v117);
											if v118 {
												v122 = bsl_r(v117, add_r(v93, splat(1u32 as u32)), v93);
												(v92, v93, v94) = (v117, v122, v116);
												continue 'l15;
											} else {
												v97 = v116;
												break 'b23;
											}
										} else {
											v97 = v94;
											break 'b23;
										}
									} else {
										v97 = v94;
										break 'b23;
									}
								}
								v98 = v97;
								v99 = and_r(v82, v98);
								v100 = any(&v99);
								if v100 {
									v125 = lda_u64(a0, v99);
									v126 = i7af9284bd8e46d9c(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v99, v125, v70);
									v127 = bsl_r(v99, v126, v80);
									v128 = orr_r(v81, v99);
									(v87, v88) = (v128, v127);
									break 'b16;
								} else {
									(v87, v88) = (v81, v80);
									break 'b16;
								}
							}
						} else {
							(v87, v88) = (v81, v80);
							break 'b16;
						}
					}
					v89 = bic_r(v69, v87);
					v90 = any(&v89);
					if v90 {
						v133 = bsl_r(v89, and_r(add_r(v70, splat(1u32 as u32)), v47), v70);
						if v90 {
							(v69, v70, v71, v72) = (v89, v133, v88, v87);
							continue 'l12;
						} else {
							v31 = v88;
							break 'b4;
						}
					} else {
						v31 = v88;
						break 'b4;
					}
				}
			}
		} else {
			v29 = icba66fbf821e1573(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v17, v21, a2);
			v31 = v29;
			break 'b4;
		}
	}
	return v31;
}

/// `sk_atomic_less`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f0f934d423591fd(cx: Cx, k: R<1>, a0: R<2>) {
	let mut v0: R<1>;
	let mut v2: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v11: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	v0 = k;
	v2 = R([vdupq_n_u32(0); 1]);
	v5 = (l64(a0)[first(&v0)] as u64);
	v7 = eq64(a0, splat64(v5 as u64));
	v8 = bic_r(v0, v7);
	v9 = any(&v8);
	if v9 {
		v11 = lda_u32(a0, v0);
		(v15, v16, v17) = (v0, v11, v2);
		'l3: loop {
			v18 = any(&v15);
			if v18 {
				v21 = cne_r(v16, splat(0u32 as u32));
				v22 = and_r(v15, v21);
				v23 = any(&v22);
				if v23 {
					v27 = { let a = l64(a0); let xs = words1(v16); let ys = words1(sub_r(v16, splat(1u32 as u32))); let b = bits(&v22); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
					v29 = ceq_r(v27, v16);
					v30 = and_r(v22, v29);
					v31 = orr_r(v17, v30);
					v32 = bic_r(v22, v31);
					v33 = bsl_r(v32, v27, v16);
					(v15, v16, v17) = (v32, v33, v31);
					continue 'l3;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	} else {
		ieedb1407d8df68ad(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v5);
		return ;
	}
}

/// `clif_col_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f20bb6eb9bc9fb3(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	v3 = k;
	v18 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, a1), 1);
	v19 = cat_w(a3, R([vdupq_n_u32(0); 1]));
	v21 = (((a2 & 63u32)) as u64);
	v23 = add64(shr64(v19, (v21 as u32) % 64), splat64(1u64 as u64));
	v24 = { let w0 = l64(v23); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
	v26 = sub_r(splat(63u32 as u32), (lo::<1, 2>(v24)));
	v32 = sub64(v19, shl64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v26, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64)), (v21 as u32) % 64));
	v33 = add_r(splat(a2 as u32), v26);
	v35 = add_r(v33, splat(((18446744073709551614u64 as u32)) as u32));
	v36 = and_r(v35, splat(63u32 as u32));
	v39 = lo::<1, 2>(shrv64(v32, and_r(lo::<1, 2>(cat_w(v36, R([vdupq_n_u32(0); 1]))), splat(63))));
	v41 = add_r(R(core::array::from_fn(|r| vshlq_u32(v26.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v39);
	v43 = clt_r(v36, splat(32u32 as u32));
	v44 = bic_r(v3, v43);
	v47 = bsl_r(v44, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v35, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
	v49 = add_r(v47, splat(((18446744073709551615u64 as u32)) as u32));
	v51 = and_r((lo::<1, 2>(v32)), v49);
	v54 = add_r(add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v41.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
	v57 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v54), 1);
	v58 = add_r(a1, v57);
	return add_r(v58, mul_r(v51, v18));
}


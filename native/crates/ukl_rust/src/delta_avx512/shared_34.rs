//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `merge_places_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i52847f5642ea8d88(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v38: u32;
	let mut v39: u64;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v51: R<2>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: u64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v62: R<1>;
	let mut v65: R<2>;
	let mut v69: R<2>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v80: R<2>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v87: R<2>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v102: R<2>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v114: R<2>;
	let mut v118: R<2>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<1>;
	let mut v133: R<2>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v141: R<1>;
	'b3: {
		v2 = k;
		v11 = fla(cx.fp as u64 + 7424, 216);
		v12 = fla(cx.fp as u64 + 14336, 216);
		if1e0436c498d59a7(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, a0, a1, a2, false);
		v14 = fla(cx.fp as u64 + 82432, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 82432), iota(0), 216), &v2, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v2, 216);
		v17 = fla(cx.fp as u64 + 21248, 64);
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, a0, v19);
		v21 = fla(cx.fp as u64 + 7636, 216);
		v22 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v23 = fla(cx.fp as u64 + 23296, 64);
		v25 = splat(if ((v20 == v20)) { u32::MAX } else { 0 });
		v26 = bic_r(v2, v25);
		v27 = any(&v26);
		if v27 {
			i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, splat64(v20 as u64), v22);
			v30 = fla(cx.fp as u64 + 65536, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 65536), iota(0), 64), &v2, 64);
			break 'b3;
		} else {
			i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, v20, v22);
			v34 = fla(cx.fp as u64 + 65536, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 65536), iota(0), 64), &v2, 64);
			break 'b3;
		}
	}
	'b8: {
		cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v2, 64);
		v38 = (((v18 as u64)) as *const u32).read_unaligned();
		v39 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, a0, v38);
		v40 = fla(cx.fp as u64 + 62464, 64);
		cpy(at((cx.fp as u64 + 62464), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v2, 64);
		v42 = ld_u64(((cx.fp as u64 + 62464)) as *const u8, iota(0), 64);
		v44 = lda_u32(add64(v42, splat64(8u64 as u64)), v2);
		v46 = cne_r(v44, splat(0u32 as u32));
		v47 = bic_r(v2, v46);
		v48 = any(&v47);
		if v48 {
			'b9: {
				cpy(at((cx.fp as u64 + 62464), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v47, 64);
				v51 = ld_u64(((cx.fp as u64 + 62464)) as *const u8, iota(0), 64);
				v53 = lda_u32(add64(v51, splat64(0u64 as u64)), v47);
				v54 = fla(cx.fp as u64 + 25600, 216);
				v55 = (l64(v11)[first(&v47)] as u64);
				v57 = eq64(v11, splat64(v55 as u64));
				v58 = bic_r(v47, v57);
				v59 = any(&v58);
				if v59 {
					ic7bdcc9b2de7ea79(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v47, v11);
					v65 = fla(cx.fp as u64 + 78336, 216);
					cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 78336), iota(0), 216), &v47, 216);
					break 'b9;
				} else {
					ice990deb45193a4d(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v47, v55);
					v69 = fla(cx.fp as u64 + 78336, 216);
					cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 78336), iota(0), 216), &v47, 216);
					break 'b9;
				}
			}
			'b12: {
				v72 = ld_u32(((cx.fp as u64 + 25600)) as *const u8, iota(0), 216);
				v73 = fla(cx.fp as u64 + 32512, 216);
				if v59 {
					ic7bdcc9b2de7ea79(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v47, v11);
					v76 = fla(cx.fp as u64 + 78336, 216);
					cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 78336), iota(0), 216), &v47, 216);
					break 'b12;
				} else {
					ice990deb45193a4d(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v47, v55);
					v80 = fla(cx.fp as u64 + 78336, 216);
					cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 78336), iota(0), 216), &v47, 216);
					break 'b12;
				}
			}
			'b15: {
				v84 = ld_u32(((cx.fp as u64 + 32512).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v85 = add_r(v72, v84);
				cpy(at((cx.fp as u64 + 62464), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v47, 64);
				v87 = ld_u64(((cx.fp as u64 + 62464)) as *const u8, iota(0), 64);
				v89 = lda_u32(add64(v87, splat64(4u64 as u64)), v47);
				v90 = mul_r(v85, v89);
				v92 = cgt_r(v53, v90);
				v93 = bic_r(v47, v92);
				v94 = bsl_r(v93, v90, v53);
				v95 = fla(cx.fp as u64 + 39424, 216);
				if v59 {
					ic7bdcc9b2de7ea79(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v47, v11);
					v98 = fla(cx.fp as u64 + 78336, 216);
					cpy(at((cx.fp as u64 + 39424), iota(0), 216), at((cx.fp as u64 + 78336), iota(0), 216), &v47, 216);
					break 'b15;
				} else {
					ice990deb45193a4d(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v47, v55);
					v102 = fla(cx.fp as u64 + 78336, 216);
					cpy(at((cx.fp as u64 + 39424), iota(0), 216), at((cx.fp as u64 + 78336), iota(0), 216), &v47, 216);
					break 'b15;
				}
			}
			'b18: {
				v105 = ld_u32(((cx.fp as u64 + 39424)) as *const u8, iota(0), 216);
				v106 = fla(cx.fp as u64 + 46336, 480);
				v108 = splat(if ((v39 == v39)) { u32::MAX } else { 0 });
				v109 = bic_r(v47, v108);
				v110 = orr_r(v58, v109);
				v111 = any(&v110);
				if v111 {
					i6f8362f95eab523c(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v47, v11, splat64(v39 as u64));
					v114 = fla(cx.fp as u64 + 99840, 480);
					cpy(at((cx.fp as u64 + 46336), iota(0), 480), at((cx.fp as u64 + 99840), iota(0), 480), &v47, 480);
					break 'b18;
				} else {
					i774ba38a857cd829(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v47, v55, v39);
					v118 = fla(cx.fp as u64 + 99840, 480);
					cpy(at((cx.fp as u64 + 46336), iota(0), 480), at((cx.fp as u64 + 99840), iota(0), 480), &v47, 480);
					break 'b18;
				}
			}
			v122 = ld_u32(((cx.fp as u64 + 46336).wrapping_add(228u64)) as *const u8, iota(0), 480);
			v124 = mul_r(v105, add_r(v122, splat(1u32 as u32)));
			v126 = cgt_r(v94, v124);
			v127 = bic_r(v47, v126);
			v128 = bsl_r(v127, v124, v94);
			v129 = fla(cx.fp as u64 + 7608, 216);
			v130 = ld_u64(((cx.fp as u64 + 7608)) as *const u8, iota(0), 216);
			v131 = i61258da3f46cf348(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v47, v130);
			cpy(at((cx.fp as u64 + 62464), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v47, 64);
			v133 = ld_u64(((cx.fp as u64 + 62464)) as *const u8, iota(0), 64);
			v135 = lda_u32(add64(v133, splat64(4u64 as u64)), v47);
			v136 = mul_r(v131, v135);
			v138 = cgt_r(v128, v136);
			v139 = bic_r(v47, v138);
			v141 = bsl_r(v47, bsl_r(v139, v136, v128), splat(0u32 as u32));
			v62 = v141;
			break 'b8;
		} else {
			v62 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v62;
}

/// `po_waits_on`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i528c5b88c2fa9178(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u64, a4: bool, a5: R<1>, a6: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v13: R<1>;
	let mut v16: bool;
	let mut v18: u32;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v28: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v132: R<1>;
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v111: u32;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v128: R<1>;
	v4 = k;
	v13 = R([vdupq_n_u32(0); 1]);
	v16 = false;
	v18 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
	(v20, v21, v22, v23) = (v4, splat(0u32 as u32), v13, splat(if v16 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v24 = any(&v20);
			if v24 {
				v32 = clt_r(v21, splat(v18 as u32));
				v33 = and_r(v20, v32);
				v34 = any(&v33);
				if v34 {
					'b9: {
						v37 = ceq_r(v21, a2);
						v38 = v37;
						v39 = bic_r(v33, v38);
						if a4 {
							v46 = bsl_r(v39, eq64(and_r(shrv64(splat64(a3 as u64), and_r(lo::<1, 2>(cat_w(v21, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)), splat(if a4 { u32::MAX } else { 0 }));
							v49 = v46;
							break 'b9;
						} else {
							v49 = splat(if a4 { u32::MAX } else { 0 });
							break 'b9;
						}
					}
					'b12: {
						v50 = orr_r(v37, v49);
						v51 = v50;
						v52 = bic_r(v33, v51);
						v53 = any(&v52);
						if v53 {
							v55 = i35fd4b14a465bd68(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v52, a0, a1, v21);
							v57 = bsl_r(v52, ceq_r(v55, R([vdupq_n_u32(0); 1])), v50);
							v60 = v57;
							break 'b12;
						} else {
							v60 = v50;
							break 'b12;
						}
					}
					'b17: {
						v61 = v60;
						v62 = and_r(v33, v61);
						v63 = bic_r(v33, v62);
						v64 = bic_r(v63, v22);
						v65 = any(&v64);
						if v65 {
							'b18: {
								v67 = a5;
								v68 = and_r(v64, v67);
								v69 = any(&v68);
								if v69 {
									v77 = ie38cfe7fd1d35617(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v68, a0, a1, v21);
									v79 = eq64(v77, a6);
									v80 = and_r(v68, v79);
									v81 = bsl_r(v80, splat(if true { u32::MAX } else { 0 }), v23);
									v82 = orr_r(v22, v80);
									v83 = bic_r(v68, v62);
									v84 = bic_r(v83, v82);
									v85 = orr_r(v62, v84);
									(v88, v89, v90) = (v85, v82, v81);
									break 'b18;
								} else {
									(v88, v89, v90) = (v62, v22, v23);
									break 'b18;
								}
							}
							v91 = bic_r(v64, v88);
							v92 = bic_r(v91, v89);
							v93 = any(&v92);
							if v93 {
								v95 = i47ffe7b05cb43e34(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v92, a0, a1, v21);
								(v98, v99, v100, v101) = (v92, splat(0u32 as u32), v90, v89);
								'l23: loop {
									v102 = any(&v98);
									if v102 {
										v105 = clt_r(v99, v95);
										v106 = and_r(v98, v105);
										v107 = any(&v106);
										if v107 {
											v110 = fla(cx.fp as u64 + 11008, 8);
											v111 = (words1(v99)[first(&v106)] as u32);
											v112 = if34094f45fe0076b(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v106, splat64(a0 as u64), splat64(a1 as u64), v21, v111, v110);
											v113 = ceq_r(v112, splat(1u32 as u32));
											v114 = v113;
											v115 = and_r(v106, v114);
											v116 = ld64n((cx.fp as u64 + 11008) as u64);
											v119 = and_r(v113, eq64(v116, a6));
											v120 = and_r(v106, v119);
											v121 = bsl_r(v120, splat(if true { u32::MAX } else { 0 }), v100);
											v122 = orr_r(v101, v120);
											v123 = bic_r(v106, v122);
											v124 = any(&v123);
											if v124 {
												v128 = bsl_r(v123, add_r(v99, splat(1u32 as u32)), v99);
												(v98, v99, v100, v101) = (v123, v128, v121, v122);
												continue 'l23;
											} else {
												(v72, v73) = (v122, v121);
												break 'b17;
											}
										} else {
											(v72, v73) = (v101, v100);
											break 'b17;
										}
									} else {
										(v72, v73) = (v101, v100);
										break 'b17;
									}
								}
							} else {
								(v72, v73) = (v89, v90);
								break 'b17;
							}
						} else {
							(v72, v73) = (v22, v23);
							break 'b17;
						}
					}
					v74 = bic_r(v33, v72);
					v75 = any(&v74);
					if v75 {
						v132 = bsl_r(v74, add_r(v21, splat(1u32 as u32)), v21);
						(v20, v21, v22, v23) = (v74, v132, v72, v73);
						continue 'l1;
					} else {
						(v26, v27) = (v72, v73);
						break 'b6;
					}
				} else {
					(v26, v27) = (v22, v23);
					break 'b6;
				}
			} else {
				(v26, v27) = (v22, v23);
				break 'b6;
			}
		}
		v28 = bic_r(v4, v26);
		return bsl_r(v28, splat(if false { u32::MAX } else { 0 }), v27);
	}
}

/// `k0_pass_count_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i528d8f16061daa42(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v84: R<1>;
	let mut v89: u32;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v120: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: R<2>;
	let mut v140: u64;
	let mut v142: R<2>;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v151: u32;
	let mut v154: R<1>;
	let mut v158: R<1>;
	let mut v160: R<2>;
	let mut v162: u64;
	let mut v164: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v174: u32;
	let mut v184: R<1>;
	let mut v188: R<1>;
	v10 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (cx.fp as u64 + 7936);
	v57 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v59 = (cx.fp as u64 + 52736);
	{ let f = [(v59 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v57 as u64) as *mut u8, 176); }
	{ let f = [(v57 as u64); 16]; core::ptr::copy(f[first(&v10)] as *const u8, (v56 as u64) as *mut u8, 176); }
	v62 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v10, a5, a3, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v66 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v10, a5, a3, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v84 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(16u32) as u32), a28);
			v89 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v90 = cge_r(v84, splat(v89 as u32));
			v91 = v90;
			v92 = bic_r(v10, v91);
			v93 = any(&v92);
			if v93 {
				'b8: {
					v96 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v97 = (v96 != 0u32);
					if v97 {
						v112 = splat(if v97 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v110 = bsl_r(v92, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
						v112 = v110;
						break 'b8;
					}
				}
				v113 = bsl_r(v92, v112, v90);
				v100 = v113;
				break 'b7;
			} else {
				v100 = v90;
				break 'b7;
			}
		}
		v101 = v100;
		v102 = and_r(v10, v101);
		v103 = bic_r(v10, v102);
		v104 = any(&v103);
		if v104 {
			'b14: {
				v115 = fla(cx.fp as u64 + 28160, 4);
				{ let i = words1(iota(0)); stj_u32(v103, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 28160)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v117 = fla(cx.fp as u64 + 19968, 248);
				v118 = fla(cx.fp as u64 + 27904, 4);
				v119 = i24f266406c075c3c(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v103, splat64(v56 as u64), v70, v73, v84, v117, v118);
				v120 = fla(cx.fp as u64 + 28672, 152);
				zro(at((cx.fp as u64 + 28672), iota(0), 152), &v103, 152);
				zro(at((cx.fp as u64 + 28672), iota(0), 152), &v103, 36);
				{ let i = words1(iota(0)); stj_u32(v103, splat(0u32 as u32), |j| (((cx.fp as u64 + 28672)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v124 = fla(cx.fp as u64 + 28708, 152);
				zro(at((cx.fp as u64 + 28708), iota(0), 152), &v103, 36);
				{ let i = words1(iota(0)); stj_u32(v103, splat(0u32 as u32), |j| (((cx.fp as u64 + 28708)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v127 = fla(cx.fp as u64 + 28744, 152);
				zro(at((cx.fp as u64 + 28744), iota(0), 152), &v103, 72);
				{ let i = words1(iota(0)); stj_u64(v103, splat64(0u64 as u64), |j| (((cx.fp as u64 + 28744)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v130 = fla(cx.fp as u64 + 28816, 152);
				{ let i = words1(iota(0)); stj_u8(v103, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 28816)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v132 = fla(cx.fp as u64 + 28820, 152);
				{ let i = words1(iota(0)); stj_u32(v103, splat((0i64 as i32) as u32), |j| (((cx.fp as u64 + 28820)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
				v134 = ie730a2ffedcaa2f9(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v103, v117, v120, v119, v115);
				v136 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v137 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v103, v56, v136);
				v138 = fla(cx.fp as u64 + 35840, 176);
				cpy(at((cx.fp as u64 + 35840), iota(0), 176), [(v56 as u64); 16], &v103, 176);
				v140 = (((v73 as u64)) as *const u64).read_unaligned();
				v142 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v103, v138, splat(((v140 as u32)) as u32));
				v144 = (((v70.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				v145 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v103, v56, v144);
				v147 = lda_u64(add64(v142, splat64(328u64 as u64)), v103);
				v148 = lo::<1, 2>(v147);
				if v104 {
					v151 = 0u32;
					'l13: loop {
						v154 = add_r(splat(420u32 as u32), mul_r(splat(4u32 as u32), add_r(v148, splat(1u32 as u32))));
						v158 = add_r(v154, mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v84), splat(v151 as u32))));
						v160 = add64(splat64(v137 as u64), cat_w(v158, R([vdupq_n_u32(0); 1])));
						v162 = ((v151 as u64)).wrapping_mul(4u64);
						v164 = ld_u32(((cx.fp as u64 + 28672).wrapping_add((v162 as u64))) as *const u8, iota(0), 152);
						{ let i = words1(v158); stj_u32(v103, v164, |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						if v104 {
							v174 = v151.wrapping_add(1u32);
							if v104 {
								if ((v174 < 9u32)) {
									v151 = v174;
									continue 'l13;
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
				} else {
					break 'b14;
				}
			}
			v168 = cne_r(v134, splat(4294967295u32 as u32));
			v169 = and_r(v103, v168);
			v170 = any(&v169);
			if v170 {
				v184 = add_r(splat(420u32 as u32), mul_r(splat(4u32 as u32), add_r(v148, splat(1u32 as u32))));
				v188 = add_r(v184, mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v84), splat(0u32 as u32))));
				{ let i = words1(v188); stj_u32(v169, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wv_rhead`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i52d1e92cd3421eb6(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v12: u32;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v12 = 0u32;
		v16 = (l64(a0)[first(&v0)] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = add64(a0, splat64(184u64 as u64));
				v23 = lda_u64(v22, v0);
				v24 = mul_r(splat(8u32 as u32), a1);
				v30 = lda_u32(add64(v23, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v24, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
				v32 = cne_r(v30, splat(4294967295u32 as u32));
				v33 = and_r(v0, v32);
				v34 = any(&v33);
				if v34 {
					v40 = lda_u64(v22, v33);
					v46 = lda_u32(add64(v40, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v24, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v33);
					(v49, v50) = (v33, v46);
					break 'b6;
				} else {
					(v49, v50) = (v5, splat(v12 as u32));
					break 'b6;
				}
			}
			v51 = bic_r(v0, v49);
			v52 = any(&v51);
			if v52 {
				'b11: {
					v54 = add64(a0, splat64(208u64 as u64));
					v55 = fla(cx.fp as u64 + 10240, 48);
					cpy(at((cx.fp as u64 + 10240), iota(0), 48), l64(v54), &v51, 48);
					v57 = fla(cx.fp as u64 + 10272, 48);
					v58 = ld_u32(((cx.fp as u64 + 10272)) as *const u8, iota(0), 48);
					v59 = cle_r(v58, splat(1u32 as u32));
					v60 = v59;
					v61 = bic_r(v51, v60);
					v62 = fla(cx.fp as u64 + 10276, 48);
					v63 = ld_u32(((cx.fp as u64 + 10276)) as *const u8, iota(0), 48);
					v67 = ceq_r(orr_r(v59, ceq_r(v63, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
					v68 = and_r(v51, v67);
					v69 = any(&v68);
					if v69 {
						v72 = lda_u64(v22, v68);
						v78 = lda_u32(add64(v72, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v24, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v68);
						v79 = bsl_r(v68, v78, v50);
						v80 = orr_r(v49, v68);
						(v83, v84) = (v80, v79);
						break 'b11;
					} else {
						(v83, v84) = (v49, v50);
						break 'b11;
					}
				}
				v85 = bic_r(v51, v83);
				v86 = any(&v85);
				if v86 {
					v88 = lda_u64(v22, v85);
					v89 = i8af909a1615c495b(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v85, v88, a1, a2, a3);
					v90 = bsl_r(v85, v89, v84);
					v38 = v90;
					break 'b5;
				} else {
					v38 = v84;
					break 'b5;
				}
			} else {
				v38 = v50;
				break 'b5;
			}
		} else {
			v36 = iec199bd6273e2601(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v16, a1, a2, a3);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

/// `clif_f16_start_stated`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i52d7b1e90ab7c7da(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v8: R<1>;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: u64;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v62: R<1>;
	let mut v64: R<2>;
	let mut v65: u64;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v91: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v111: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v119: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v121: R<1>;
	let mut v137: R<1>;
	'b5: {
		v8 = k;
		v23 = (l64(a0)[first(&v8)] as u64);
		v25 = eq64(a0, splat64(v23 as u64));
		v26 = bic_r(v8, v25);
		v27 = (l64(a1)[first(&v8)] as u64);
		v29 = eq64(a1, splat64(v27 as u64));
		v30 = bic_r(v8, v29);
		v31 = orr_r(v26, v30);
		v32 = (l64(a2)[first(&v8)] as u64);
		v34 = eq64(a2, splat64(v32 as u64));
		v35 = bic_r(v8, v34);
		v36 = orr_r(v31, v35);
		v37 = any(&v36);
		if v37 {
			v39 = R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32)))));
			v40 = i3f86837048e87129(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v8, a0, a1, a2, v39);
			v41 = mul_r(v39, splat(8u32 as u32));
			v42 = sub_r(a3, v41);
			v44 = ceq_r(v42, splat(0u32 as u32));
			v45 = and_r(v8, v44);
			v46 = lo::<1, 2>(v40);
			v47 = bic_r(v8, v45);
			v48 = any(&v47);
			if v48 {
				'b10: {
					v54 = if8c9776161fab6a4(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v47, a0, a1, a2, 1u32);
					v56 = ceq_r(v54, splat(1u32 as u32));
					v57 = and_r(v47, v56);
					v58 = any(&v57);
					if v58 {
						v62 = i145969500c2e57a5(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v57, a0, a1, a2, 2u32, R(core::array::from_fn(|r| vshlq_u32(v41.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
						v64 = icf66d2c1d1dfe4b2(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v57, a0, v62, and_r(v41, splat(1023u32 as u32)), 8u32);
						v65 = (!0u64);
						v69 = shrv64(splat64(v65 as u64), and_r(lo::<1, 2>(cat_w(mul_r(sub_r(splat(7u32 as u32), v42), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
						v71 = and_r(v69, splat64(((!255u64)) as u64));
						v72 = and_r(v64, v71);
						v73 = mvn_r(v72);
						v81 = eq64(and_r(and_r(mvn_r(orr_r(add64(and_r(v73, splat64(9187201950435737471u64 as u64)), splat64(9187201950435737471u64 as u64)), v73)), splat64(9259542123273814144u64 as u64)), v71), splat64(0u64 as u64));
						v82 = and_r(v57, v81);
						v83 = any(&v82);
						if v83 {
							v91 = and_r(v72, splat64(71777214294589695u64 as u64));
							v95 = bsl_w(v82, add64(v91, and_r(shr64(v72, (8u64 as u32) % 64), splat64(71777214294589695u64 as u64))), v72);
							v96 = and_r(v95, splat64(281470681808895u64 as u64));
							v100 = bsl_w(v82, add64(v96, and_r(shr64(v95, (16u64 as u32) % 64), splat64(281470681808895u64 as u64))), v72);
							v101 = and_r(v100, splat64(4294967295u64 as u64));
							v107 = bsl_r(v82, (lo::<1, 2>(add64(v40, bsl_w(v82, add64(v101, shr64(v100, (32u64 as u32) % 64)), v72)))), v46);
							v108 = orr_r(v45, v82);
							(v86, v87) = (v108, v107);
							break 'b10;
						} else {
							(v86, v87) = (v45, v46);
							break 'b10;
						}
					} else {
						(v86, v87) = (v45, v46);
						break 'b10;
					}
				}
				v88 = bic_r(v47, v86);
				v89 = any(&v88);
				if v89 {
					v111 = add_r(v41, splat(1u32 as u32));
					(v114, v115, v116) = (v88, v111, v40);
					'l13: loop {
						'b18: {
							v117 = any(&v114);
							if v117 {
								v124 = cle_r(v115, a3);
								v125 = and_r(v114, v124);
								v126 = any(&v125);
								if v126 {
									v129 = i92bee7c33b05e47d(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v125, a0, a1, a2, 1u32, v115);
									v131 = bsl_w(v125, add64(v116, v129), v116);
									v132 = bic_r(v125, v86);
									v133 = any(&v132);
									if v133 {
										v137 = bsl_r(v132, add_r(v115, splat(1u32 as u32)), v115);
										(v114, v115, v116) = (v132, v137, v131);
										continue 'l13;
									} else {
										v119 = v131;
										break 'b18;
									}
								} else {
									v119 = v116;
									break 'b18;
								}
							} else {
								v119 = v116;
								break 'b18;
							}
						}
						v121 = bsl_r(v88, (lo::<1, 2>(v119)), v87);
						v52 = v121;
						break 'b5;
					}
				} else {
					v52 = v87;
					break 'b5;
				}
			} else {
				v52 = v46;
				break 'b5;
			}
		} else {
			v50 = i4f27997240161387(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, v23, v27, v32, a3);
			v52 = v50;
			break 'b5;
		}
	}
	return v52;
}

/// `consolidate_stats`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i52d9be894320d49f(cx: Cx) {
	let mut v8: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u32;
	let mut v41: u64;
	let mut v42: u64;
	let mut v48: u32;
	let mut v55: i64;
	let mut v59: u32;
	let mut v61: u32;
	let mut v62: u32;
	let mut v65: u32;
	let mut v69: u32;
	let mut v74: u32;
	let mut v79: u32;
	let mut v93: u32;
	let mut v94: R<1>;
	let mut v95: u32;
	let mut v96: u64;
	let mut v97: u64;
	let mut v99: u64;
	let mut v102: u32;
	let mut v83: u32;
	let mut v88: u32;
	let mut v106: u32;
	let mut v110: u64;
	let mut v113: u64;
	let mut v119: u64;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u32;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v127: u64;
	let mut v132: u32;
	let mut v133: bool;
	let mut v147: R<1>;
	let mut v144: u32;
	let mut v145: bool;
	let mut v138: u32;
	let mut v139: bool;
	let mut v148: bool;
	let mut v156: R<1>;
	let mut v152: u32;
	let mut v154: R<1>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v174: R<2>;
	let mut v175: u64;
	let mut v176: u32;
	let mut v177: u64;
	let mut v178: R<2>;
	let mut v179: R<1>;
	let mut v180: R<2>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v164: u32;
	let mut v158: i32;
	let mut v160: R<1>;
	let mut v187: R<2>;
	let mut v191: R<2>;
	let mut v195: u32;
	let mut v196: u64;
	let mut v197: R<2>;
	let mut v199: u32;
	let mut v200: u64;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v205: R<1>;
	let mut v206: R<2>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: u64;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v218: R<2>;
	let mut v222: R<2>;
	let mut v226: R<2>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v234: R<2>;
	let mut v238: R<2>;
	let mut v241: R<2>;
	let mut v243: R<2>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v264: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<1>;
	let mut v270: R<2>;
	let mut v271: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v283: R<1>;
	let mut v285: R<1>;
	let mut v251: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v289: R<1>;
	let mut v292: R<1>;
	let mut v293: bool;
	let mut v296: R<1>;
	let mut v298: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v305: R<1>;
	let mut v307: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: i64;
	let mut v314: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: bool;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: bool;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: bool;
	let mut v324: R<2>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: u32;
	let mut v371: R<2>;
	let mut v372: u32;
	let mut v341: R<2>;
	let mut v344: R<2>;
	let mut v373: R<1>;
	let mut v374: u32;
	let mut v375: R<1>;
	let mut v378: R<1>;
	let mut v380: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: R<2>;
	let mut v389: u32;
	let mut v345: bool;
	let mut v393: bool;
	let mut v348: R<1>;
	let mut v350: R<2>;
	let mut v352: R<2>;
	let mut v355: R<2>;
	let mut v400: R<2>;
	let mut v397: R<1>;
	let mut v398: bool;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v360: R<2>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v365: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v463: R<2>;
	let mut v464: u32;
	let mut v404: R<1>;
	let mut v407: R<2>;
	let mut v410: R<1>;
	let mut v413: R<2>;
	let mut v368: R<1>;
	let mut v465: R<1>;
	let mut v466: u32;
	let mut v467: R<1>;
	let mut v470: R<1>;
	let mut v472: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: R<2>;
	let mut v481: u32;
	let mut v421: u32;
	let mut v423: u64;
	let mut v425: u32;
	let mut v427: u64;
	let mut v430: u64;
	let mut v431: u32;
	let mut v450: u64;
	let mut v491: R<2>;
	let mut v488: R<1>;
	let mut v489: bool;
	let mut v432: u32;
	let mut v437: u32;
	let mut v439: u64;
	let mut v443: u32;
	let mut v445: u64;
	let mut v446: i64;
	let mut v492: R<2>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: bool;
	let mut v498: R<1>;
	let mut v501: R<2>;
	let mut v504: R<1>;
	let mut v507: R<2>;
	let mut v455: u64;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: R<1>;
	let mut v560: u32;
	let mut v565: R<2>;
	let mut v566: R<1>;
	let mut v515: u32;
	let mut v517: u64;
	let mut v519: u32;
	let mut v521: u64;
	let mut v456: u32;
	let mut v524: u64;
	let mut v525: u32;
	let mut v544: u64;
	let mut v526: u32;
	let mut v531: u32;
	let mut v533: u64;
	let mut v537: u32;
	let mut v539: u64;
	let mut v540: i64;
	let mut v549: u64;
	let mut v550: u32;
	'b5: {
		v8 = R([vdupq_n_u32(u32::MAX); 1]);
		v9 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(3) as u64);
		v13 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v41 = (cx.tg as u64 + 0);
		v42 = (cx.tg as u64 + 272);
		v48 = 0u32;
		v55 = 0i64;
		v59 = (((v12.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v61 = (((v12.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v62 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((v36 != 0)) {
			v65 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v69 = (((v36.wrapping_add((((v37 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v65 >= v69)) {
				return;
			} else {
				v74 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v79 = (((v36.wrapping_add((((v37.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v74 >= v79)) {
					return;
				} else {
					v83 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v88 = (((v36.wrapping_add((((v37.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v83 >= v88)) {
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
	v93 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v94 = iota(cx.lid0);
	v95 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v96 = (cx.fp as u64 + 16896);
	v97 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v8, v9, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35);
	v99 = (cx.fp as u64 + 80896);
	{ let f = [(v99 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v97 as u64) as *mut u8, 176); }
	{ let f = [(v97 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v96 as u64) as *mut u8, 176); }
	v102 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v8, v14, v12, v93);
	if ((v102 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v106 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v8, v14, v12, v102);
			v110 = v10.wrapping_add((((v102.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v113 = v11.wrapping_add(((v102.wrapping_mul(v61) as u64)));
			v119 = ((v102.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v120 = v13.wrapping_add(v119);
			v121 = v14.wrapping_add(v119);
			v122 = v93.wrapping_sub(v106);
			v124 = ceq_r(v94, splat(0u32 as u32));
			v125 = any(&v124);
			if v125 {
				'b17: {
					v127 = v41.wrapping_add(0u64);
					v132 = (((v120.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v133 = (v122 >= v132);
					if v133 {
						v147 = splat(if v133 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v144 = (((v121.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v145 = (v144 != 0u32);
							if v145 {
								v156 = splat(if v145 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v152 = (((v121.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v154 = bsl_r(v124, splat(if ((v152 != 0u32)) { u32::MAX } else { 0 }), splat(if v145 { u32::MAX } else { 0 }));
								v156 = v154;
								break 'b24;
							}
						}
						v158 = (words1(and_r(v156, splat(1)))[first(&v124)] as i32);
						v160 = bsl_r(v124, splat(if ((v158 != 0)) { u32::MAX } else { 0 }), splat(if v133 { u32::MAX } else { 0 }));
						v147 = v160;
						break 'b17;
					}
				}
				'b27: {
					v148 = (words1(v147)[first(&v124)] != 0);
					if v148 {
						v164 = 1u32;
						break 'b27;
					} else {
						v164 = 0u32;
						break 'b27;
					}
				}
				(((v127 as u64)) as *mut u32).write_unaligned(v164);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v138 = (((v41.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v139 = (v138 != 0u32);
		if v139 {
			return;
		} else {
			'b28: {
				v168 = fla(cx.fp as u64 + 29184, 216);
				v169 = fla(cx.fp as u64 + 36096, 216);
				if1e0436c498d59a7(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v8, v96, v110, v113, true);
				v171 = fla(cx.fp as u64 + 83968, 216);
				cpy(at((cx.fp as u64 + 36096), iota(0), 216), at((cx.fp as u64 + 83968), iota(0), 216), &v8, 216);
				cpy(at((cx.fp as u64 + 29184), iota(0), 216), at((cx.fp as u64 + 36096), iota(0), 216), &v8, 216);
				v174 = fla(cx.fp as u64 + 43008, 64);
				v175 = v110.wrapping_add(4u64);
				v176 = (((v175 as u64)) as *const u32).read_unaligned();
				v177 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v8, v96, v176);
				v178 = fla(cx.fp as u64 + 29396, 216);
				v179 = ld_u32(((cx.fp as u64 + 29396)) as *const u8, iota(0), 216);
				v180 = fla(cx.fp as u64 + 45056, 64);
				v182 = splat(if ((v177 == v177)) { u32::MAX } else { 0 });
				v183 = bic_r(v8, v182);
				v184 = any(&v183);
				if v184 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v8, splat64(v177 as u64), v179);
					v187 = fla(cx.fp as u64 + 67072, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 67072), iota(0), 64), &v8, 64);
					break 'b28;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v8, v177, v179);
					v191 = fla(cx.fp as u64 + 67072, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 67072), iota(0), 64), &v8, 64);
					break 'b28;
				}
			}
			'b31: {
				cpy(at((cx.fp as u64 + 43008), iota(0), 64), at((cx.fp as u64 + 45056), iota(0), 64), &v8, 64);
				v195 = (((v175 as u64)) as *const u32).read_unaligned();
				v196 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v8, v96, v195);
				v197 = fla(cx.fp as u64 + 47360, 104);
				v199 = (((v110.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v200 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v8, v96, v199);
				v201 = fla(cx.fp as u64 + 64000, 64);
				cpy(at((cx.fp as u64 + 64000), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v8, 64);
				v203 = ld_u64(((cx.fp as u64 + 64000)) as *const u8, iota(0), 64);
				v205 = lda_u32(add64(v203, splat64(4u64 as u64)), R([vdupq_n_u32(u32::MAX); 1]));
				v206 = fla(cx.fp as u64 + 50688, 104);
				v208 = splat(if ((v200 == v200)) { u32::MAX } else { 0 });
				v209 = bic_r(v8, v208);
				v210 = (l64(v168)[first(&v8)] as u64);
				v212 = eq64(v168, splat64(v210 as u64));
				v213 = bic_r(v8, v212);
				v214 = orr_r(v209, v213);
				v215 = any(&v214);
				if v215 {
					ie359246c3897969b(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v8, splat64(v200 as u64), v168, v205);
					v218 = fla(cx.fp as u64 + 90112, 104);
					cpy(at((cx.fp as u64 + 50688), iota(0), 104), at((cx.fp as u64 + 90112), iota(0), 104), &v8, 104);
					break 'b31;
				} else {
					id0e6d2572c3ac151(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v8, v200, v210, v205);
					v222 = fla(cx.fp as u64 + 90112, 104);
					cpy(at((cx.fp as u64 + 50688), iota(0), 104), at((cx.fp as u64 + 90112), iota(0), 104), &v8, 104);
					break 'b31;
				}
			}
			'b34: {
				cpy(at((cx.fp as u64 + 47360), iota(0), 104), at((cx.fp as u64 + 50688), iota(0), 104), &v8, 104);
				v226 = fla(cx.fp as u64 + 54016, 288);
				v228 = splat(if ((v196 == v196)) { u32::MAX } else { 0 });
				v229 = bic_r(v8, v228);
				v230 = orr_r(v213, v229);
				v231 = any(&v230);
				if v231 {
					i1f6a6e7443c7653f(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v8, v168, splat64(v196 as u64));
					v234 = fla(cx.fp as u64 + 89088, 288);
					cpy(at((cx.fp as u64 + 54016), iota(0), 288), at((cx.fp as u64 + 89088), iota(0), 288), &v8, 288);
					break 'b34;
				} else {
					i0297964fea36b903(Cx { fp: cx.fp.wrapping_add(64000), ..cx }, v8, v210, v196);
					v238 = fla(cx.fp as u64 + 89088, 288);
					cpy(at((cx.fp as u64 + 54016), iota(0), 288), at((cx.fp as u64 + 89088), iota(0), 288), &v8, 288);
					break 'b34;
				}
			}
			v241 = fla(cx.fp as u64 + 64256, 104);
			cpy(at((cx.fp as u64 + 64256), iota(0), 104), at((cx.fp as u64 + 47360), iota(0), 104), &v8, 104);
			v243 = fla(cx.fp as u64 + 67584, 288);
			cpy(at((cx.fp as u64 + 67584), iota(0), 288), at((cx.fp as u64 + 54016), iota(0), 288), &v8, 288);
			(v246, v247, v248) = (v8, splat(v122 as u32), splat(0u32 as u32));
			'l35: loop {
				'b40: {
					v249 = any(&v246);
					if v249 {
						v264 = add64(v243, splat64(12u64 as u64));
						v266 = mul64(cat_w(v248, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
						v267 = add64(v264, v266);
						v268 = lda_u32(v267, v246);
						v270 = add64(add64(v243, splat64(24u64 as u64)), v266);
						v271 = lda_u32(v270, v246);
						v274 = cge_r(v247, mul_r(v268, v271));
						v275 = and_r(v246, v274);
						v276 = any(&v275);
						if v276 {
							v279 = lda_u32(v267, v275);
							v280 = lda_u32(v270, v275);
							v283 = bsl_r(v275, sub_r(v247, mul_r(v279, v280)), v247);
							v285 = bsl_r(v275, add_r(v248, splat(1u32 as u32)), v248);
							(v246, v247, v248) = (v275, v283, v285);
							continue 'l35;
						} else {
							break 'b40;
						}
					} else {
						break 'b40;
					}
				}
				'b43: {
					v251 = add64(v243, splat64(24u64 as u64));
					v253 = mul64(cat_w(v248, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
					v254 = add64(v251, v253);
					v255 = lda_u32(v254, R([vdupq_n_u32(u32::MAX); 1]));
					v256 = { let w0 = words1(v247); let w1 = words1(v255); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) };
					v257 = lda_u32(v254, R([vdupq_n_u32(u32::MAX); 1]));
					v258 = { let w0 = words1(v247); let w1 = words1(v257); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) };
					v260 = ceq_r(v248, splat(0u32 as u32));
					v261 = bic_r(v8, v260);
					v262 = any(&v260);
					if v262 {
						v289 = ie726af1051036fdd(Cx { fp: cx.fp.wrapping_add(80896), ..cx }, v260, add64(v243, splat64(40u64 as u64)));
						v292 = v289;
						break 'b43;
					} else {
						v292 = splat(v48 as u32);
						break 'b43;
					}
				}
				'b46: {
					v293 = any(&v261);
					if v293 {
						v296 = lda_u32(add64(v243, v253), v261);
						v298 = add_r(add_r(v296, splat(40u32 as u32)), splat(0u32 as u32));
						v301 = ld_u32((0u64.wrapping_add((v196 as u64))) as *const u8, ix_on(v261, v298), 1);
						v302 = bsl_r(v261, v301, v292);
						v305 = v302;
						break 'b46;
					} else {
						v305 = v292;
						break 'b46;
					}
				}
				v307 = mul_r(add_r(v258, splat(1u32 as u32)), splat(1024u32 as u32));
				v309 = clt_r(v307, v305);
				v310 = bic_r(v8, v309);
				v311 = bsl_r(v310, v305, v307);
				v312 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
				v314 = add_r(mul_r(v258, splat(1024u32 as u32)), v94);
				(v316, v317, v318, v319) = (v8, v314, splat64((9223372036854775807i64 as i64) as u64), splat64(v312 as u64));
				'l47: loop {
					'b52: {
						v320 = any(&v316);
						if v320 {
							v330 = clt_r(v317, v311);
							v331 = and_r(v316, v330);
							v332 = any(&v331);
							if v332 {
								'b56: {
									v335 = and_r(v331, v260);
									v336 = bic_r(v331, v260);
									v337 = any(&v335);
									if v337 {
										v341 = i26d405862e6e46e5(Cx { fp: cx.fp.wrapping_add(80896), ..cx }, v335, add64(v243, splat64(40u64 as u64)), v317, v256);
										v344 = v341;
										break 'b56;
									} else {
										v344 = splat64(v55 as u64);
										break 'b56;
									}
								}
								'b63: {
									v345 = any(&v336);
									if v345 {
										v348 = lda_u32(add64(v243, v253), v336);
										v350 = id9c5274c156f3fd8(Cx { fp: cx.fp.wrapping_add(82432), ..cx }, v336, splat64(v196 as u64), add_r(v348, splat(40u32 as u32)), v317, v256);
										v352 = bsl_w(v336, v350, v344);
										v355 = v352;
										break 'b63;
									} else {
										v355 = v344;
										break 'b63;
									}
								}
								v357 = lt64s(v355, v318);
								v358 = bic_r(v331, v357);
								v360 = bsl_w(v331, bsl_w(v358, v318, v355), v318);
								v362 = lt64s(v319, v355);
								v363 = bic_r(v331, v362);
								v365 = bsl_w(v331, bsl_w(v363, v319, v355), v319);
								if v332 {
									v368 = bsl_r(v331, add_r(v317, splat(v95 as u32)), v317);
									(v316, v317, v318, v319) = (v331, v368, v360, v365);
									continue 'l47;
								} else {
									(v322, v323) = (v360, v365);
									break 'b52;
								}
							} else {
								(v322, v323) = (v318, v319);
								break 'b52;
							}
						} else {
							(v322, v323) = (v318, v319);
							break 'b52;
						}
					}
					v324 = v322;
					v325 = and_r(v94, splat(15));
					v326 = R(core::array::from_fn(|r| vshlq_u32(v94.0[r], vdupq_n_s32(-4))));
					v327 = v95.checked_div(16u32).unwrap_or(0);
					(v371, v372) = (v324, 1u32);
					'l55: loop {
						v373 = lo::<1, 2>(v371);
						v374 = (v372 & 15u32);
						v375 = { let v = words1(v373); let l = words1(splat(v374 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
						v378 = { let v = words1((lo::<1, 2>(shr64(v371, (32u64 as u32) % 64)))); let l = words1(splat(v374 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
						v380 = shl64(cat_w(v378, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
						v382 = orr_r(v380, cat_w(v375, R([vdupq_n_u32(0); 1])));
						v383 = v371;
						v386 = lt64s(v383, v382);
						v387 = bic_r(v8, v386);
						v388 = bsl_w(v387, v382, v371);
						v389 = v372.wrapping_shl(1u32 as u32);
						if ((v389 < 16u32)) {
							(v371, v372) = (v388, v389);
							continue 'l55;
						} else {
							'b64: {
								v393 = (v327 <= 1u32);
								if v393 {
									v400 = v388;
									break 'b64;
								} else {
									'b70: {
										v397 = ceq_r(v325, splat(0u32 as u32));
										v398 = any(&v397);
										if v398 {
											v404 = mul_r(splat(2u32 as u32), v326);
											v407 = add64(splat64(v42 as u64), mul64(cat_w(v404, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											{ let i = words1(v404); stj_u32(v397, (lo::<1, 2>(v388)), |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v410 = add_r(v404, splat(1u32 as u32));
											v413 = add64(splat64(v42 as u64), mul64(cat_w(v410, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											{ let i = words1(v410); stj_u32(v397, (lo::<1, 2>(shr64(v388, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											break 'b70;
										} else {
											break 'b70;
										}
									}
									'b78: {
										v421 = (((v42.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
										v423 = ((v421 as u64)).wrapping_shl(32u64 as u32);
										v425 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
										v427 = (v423 | ((v425 as u64)));
										if ((1u32 < v327)) {
											(v430, v431) = (v427, 1u32);
											'l77: loop {
												'b87: {
													v432 = 2u32.wrapping_mul(v431);
													v437 = (((v42.wrapping_add((((v432.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v439 = ((v437 as u64)).wrapping_shl(32u64 as u32);
													v443 = (((v42.wrapping_add((((v432 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v445 = (v439 | ((v443 as u64)));
													v446 = (v430 as i64);
													if ((v446 < ((v445 as i64)))) {
														v455 = v430;
														break 'b87;
													} else {
														v455 = v445;
														break 'b87;
													}
												}
												v456 = v431.wrapping_add(1u32);
												if ((v456 < v327)) {
													(v430, v431) = (v455, v456);
													continue 'l77;
												} else {
													v450 = v455;
													break 'b78;
												}
											}
										} else {
											v450 = v427;
											break 'b78;
										}
									}
									v400 = splat64(v450 as u64);
									break 'b64;
								}
							}
							v401 = v400;
							v402 = v323;
							(v463, v464) = (v402, 1u32);
							'l69: loop {
								v465 = lo::<1, 2>(v463);
								v466 = (v464 & 15u32);
								v467 = { let v = words1(v465); let l = words1(splat(v466 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
								v470 = { let v = words1((lo::<1, 2>(shr64(v463, (32u64 as u32) % 64)))); let l = words1(splat(v466 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32 ^ l[j]) as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
								v472 = shl64(cat_w(v470, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
								v474 = orr_r(v472, cat_w(v467, R([vdupq_n_u32(0); 1])));
								v475 = v463;
								v478 = lt64s(v475, v474);
								v479 = bic_r(v8, v478);
								v480 = bsl_w(v479, v463, v474);
								v481 = v464.wrapping_shl(1u32 as u32);
								if ((v481 < 16u32)) {
									(v463, v464) = (v480, v481);
									continue 'l69;
								} else {
									'b79: {
										if v393 {
											v491 = v480;
											break 'b79;
										} else {
											'b86: {
												v488 = ceq_r(v325, splat(0u32 as u32));
												v489 = any(&v488);
												if v489 {
													v498 = mul_r(splat(2u32 as u32), v326);
													v501 = add64(splat64(v42 as u64), mul64(cat_w(v498, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													{ let i = words1(v498); stj_u32(v488, (lo::<1, 2>(v480)), |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													v504 = add_r(v498, splat(1u32 as u32));
													v507 = add64(splat64(v42 as u64), mul64(cat_w(v504, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													{ let i = words1(v504); stj_u32(v488, (lo::<1, 2>(shr64(v480, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v42 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b86;
												} else {
													break 'b86;
												}
											}
											'b93: {
												v515 = (((v42.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
												v517 = ((v515 as u64)).wrapping_shl(32u64 as u32);
												v519 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
												v521 = (v517 | ((v519 as u64)));
												if ((1u32 < v327)) {
													(v524, v525) = (v521, 1u32);
													'l92: loop {
														'b96: {
															v526 = 2u32.wrapping_mul(v525);
															v531 = (((v42.wrapping_add((((v526.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v533 = ((v531 as u64)).wrapping_shl(32u64 as u32);
															v537 = (((v42.wrapping_add((((v526 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v539 = (v533 | ((v537 as u64)));
															v540 = (v524 as i64);
															if ((v540 < ((v539 as i64)))) {
																v549 = v539;
																break 'b96;
															} else {
																v549 = v524;
																break 'b96;
															}
														}
														v550 = v525.wrapping_add(1u32);
														if ((v550 < v327)) {
															(v524, v525) = (v549, v550);
															continue 'l92;
														} else {
															v544 = v549;
															break 'b93;
														}
													}
												} else {
													v544 = v521;
													break 'b93;
												}
											}
											v491 = splat64(v544 as u64);
											break 'b79;
										}
									}
									v492 = v491;
									v494 = cne_r(v94, splat(0u32 as u32));
									v495 = bic_r(v8, v494);
									v496 = any(&v495);
									if v496 {
										v557 = ld_u64(((cx.fp as u64 + 64256)) as *const u8, iota(0), 104);
										v558 = fla(cx.fp as u64 + 64272, 104);
										v559 = ld_u32(((cx.fp as u64 + 64272)) as *const u8, iota(0), 104);
										v560 = 16u32.wrapping_mul(v122);
										sta_u64(add64(v557, cat_w(add_r(v559, splat(v560 as u32)), R([vdupq_n_u32(0); 1]))), v495, v401);
										v565 = ld_u64(((cx.fp as u64 + 64256)) as *const u8, iota(0), 104);
										v566 = ld_u32(((cx.fp as u64 + 64272)) as *const u8, iota(0), 104);
										sta_u64(add64(v565, cat_w(add_r(add_r(v566, splat(v560 as u32)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v495, v492);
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
	}
}

/// `k0_free_count`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5326dccb8bb49240(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<1>;
	let mut v10: u64;
	let mut v11: u32;
	let mut v12: bool;
	let mut v21: bool;
	let mut v24: bool;
	let mut v29: u32;
	let mut v30: bool;
	let mut v33: bool;
	let mut v14: u32;
	let mut v15: u32;
	let mut v19: u32;
	let mut v16: u32;
	let mut v17: bool;
	let mut v40: u32;
	let mut v43: bool;
	let mut v46: bool;
	let mut v49: bool;
	let mut v54: u32;
	let mut v55: bool;
	let mut v58: bool;
	'b3: {
		v1 = k;
		v10 = (((a0.wrapping_add(376u64) as u64)) as *const u64).read_unaligned();
		v11 = (v10 as u32);
		v12 = (v11 != 0u32);
		if v12 {
			v21 = (0u32 < a1);
			v24 = v21;
			break 'b3;
		} else {
			v24 = v12;
			break 'b3;
		}
	}
	'b6: {
		if v24 {
			v29 = (((a0.wrapping_add(((v11.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v30 = (v29 == 9u32);
			v33 = v30;
			break 'b6;
		} else {
			v33 = v24;
			break 'b6;
		}
	}
	'b10: {
		if v33 {
			(v14, v15) = (0u32, v11);
			'l9: loop {
				v16 = v14.wrapping_add(1u32);
				v17 = any(&v1);
				if v17 {
					v40 = (((a0.wrapping_add(((v15.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					if v17 {
						'b17: {
							v43 = (v40 != 0u32);
							if v43 {
								v46 = (v16 < a1);
								v49 = v46;
								break 'b17;
							} else {
								v49 = v43;
								break 'b17;
							}
						}
						'b20: {
							if v49 {
								v54 = (((a0.wrapping_add(((v40.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
								v55 = (v54 == 9u32);
								v58 = v55;
								break 'b20;
							} else {
								v58 = v49;
								break 'b20;
							}
						}
						if v58 {
							(v14, v15) = (v16, v40);
							continue 'l9;
						} else {
							v19 = v16;
							break 'b10;
						}
					} else {
						v19 = v16;
						break 'b10;
					}
				} else {
					v19 = v16;
					break 'b10;
				}
			}
		} else {
			v19 = 0u32;
			break 'b10;
		}
	}
	return v19;
}

/// `wave_filter_write_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5328806c08f4f8c9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v150: u32;
	let mut v153: u32;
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
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v111, v139, splat(v142 as u32));
								v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v111);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v42 as u32);
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v133, splat(0u32 as u32), v148))[first(&v57)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v88, a3, v150);
						if v58 {
							v153 = v81.wrapping_add(1u32);
							if v58 {
								if ((v153 < v45)) {
									v81 = v153;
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

/// `replace_rows_clear_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53633ed43315ffdd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v81: R<1>;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v109: R<1>;
	let mut v105: u32;
	let mut v107: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v110: R<1>;
	let mut v113: u32;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v131: u32;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v145: R<1>;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64 + 7936);
	v54 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64 + 37376);
	{ let f = [(v56 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v54 as u64) as *mut u8, 176); }
	{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v53 as u64) as *mut u8, 176); }
	v59 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(16u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v8, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v93 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v94 = (v93 != 0u32);
					if v94 {
						v109 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v105 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v107 = bsl_r(v89, splat(if ((v105 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
						v109 = v107;
						break 'b8;
					}
				}
				v110 = bsl_r(v89, v109, v87);
				v97 = v110;
				break 'b7;
			} else {
				v97 = v87;
				break 'b7;
			}
		}
		v98 = v97;
		v99 = and_r(v8, v98);
		v100 = bic_r(v8, v99);
		v101 = any(&v100);
		if v101 {
			'b13: {
				v113 = (((v70.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
				if ((((v113.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v120 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v121 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v120);
					v123 = (((v121.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v124 = 320u32.wrapping_add(v123);
					v126 = (((v121.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v128 = v124.wrapping_sub(v126).checked_div(4u32).unwrap_or(0);
					v131 = v128;
					break 'b13;
				} else {
					v131 = 0u32;
					break 'b13;
				}
			}
			v133 = clt_r(v81, splat(v131 as u32));
			v134 = and_r(v100, v133);
			v135 = any(&v134);
			if v135 {
				v137 = v67.wrapping_add(8u64);
				v138 = (((v137 as u64)) as *const u32).read_unaligned();
				v139 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v138);
				v140 = (((v137 as u64)) as *const u32).read_unaligned();
				v141 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v140);
				v143 = (((v141.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v145 = add_r(splat(v143 as u32), mul_r(splat(4u32 as u32), v81));
				{ let i = words1(v145); stj_u32(v134, splat(0u32 as u32), |j| ((0u64.wrapping_add((v139 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `sk_remove_rows`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i536a9d4f6af8e2ba(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32) {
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
			v16 = id9c5274c156f3fd8(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, splat64(a3 as u64), splat(a4.wrapping_add(40u32) as u32), splat(v14 as u32), splat(1u32 as u32));
			v19 = i4f52e039361ba16b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a1, a2, (lo::<1, 2>(v16)), a5);
			i17a641285f8102fd(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a0, v19, 1u64);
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

/// `consolidate_ranges_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i537f79b714500a8a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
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
	let mut v116: R<2>;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: R<2>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v130: R<2>;
	let mut v134: R<2>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: R<2>;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v149: R<2>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: u64;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v161: R<2>;
	let mut v165: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v181: R<2>;
	let mut v182: u64;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v197: R<2>;
	let mut v201: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v207: R<2>;
	let mut v211: R<2>;
	let mut v214: R<1>;
	let mut v215: R<2>;
	let mut v218: R<2>;
	let mut v222: R<2>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v229: R<2>;
	let mut v231: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v238: R<2>;
	let mut v239: u64;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v251: R<2>;
	let mut v255: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<1>;
	let mut v261: R<2>;
	let mut v262: R<1>;
	let mut v264: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	v7 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7936);
	v52 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 100864);
	{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v57 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v7, a5, a3, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v7, a5, a3, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v79 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(16u32) as u32), a28);
			v84 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v85 = cge_r(v79, splat(v84 as u32));
			v86 = v85;
			v87 = bic_r(v7, v86);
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
		v97 = and_r(v7, v96);
		v98 = bic_r(v7, v97);
		v99 = any(&v98);
		if v99 {
			'b13: {
				v110 = fla(cx.fp as u64 + 19968, 216);
				v111 = fla(cx.fp as u64 + 26880, 216);
				if1e0436c498d59a7(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v98, v51, v65, v68, true);
				v113 = fla(cx.fp as u64 + 103936, 216);
				cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 103936), iota(0), 216), &v98, 216);
				cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v98, 216);
				v116 = fla(cx.fp as u64 + 33792, 64);
				v117 = v65.wrapping_add(4u64);
				v118 = (((v117 as u64)) as *const u32).read_unaligned();
				v119 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v98, v51, v118);
				v120 = fla(cx.fp as u64 + 20180, 216);
				v121 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
				v122 = fla(cx.fp as u64 + 35840, 64);
				v124 = splat(if ((v119 == v119)) { u32::MAX } else { 0 });
				v125 = bic_r(v98, v124);
				v126 = any(&v125);
				if v126 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v98, splat64(v119 as u64), v121);
					v130 = fla(cx.fp as u64 + 87040, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 87040), iota(0), 64), &v98, 64);
					break 'b13;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v98, v119, v121);
					v134 = fla(cx.fp as u64 + 87040, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 87040), iota(0), 64), &v98, 64);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v98, 64);
				v138 = (((v117 as u64)) as *const u32).read_unaligned();
				v139 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v98, v51, v138);
				v140 = fla(cx.fp as u64 + 38144, 104);
				v142 = (((v65.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v143 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v98, v51, v142);
				v144 = fla(cx.fp as u64 + 83968, 64);
				cpy(at((cx.fp as u64 + 83968), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v98, 64);
				v146 = ld_u64(((cx.fp as u64 + 83968)) as *const u8, iota(0), 64);
				v148 = lda_u32(add64(v146, splat64(4u64 as u64)), v98);
				v149 = fla(cx.fp as u64 + 41472, 104);
				v151 = splat(if ((v143 == v143)) { u32::MAX } else { 0 });
				v152 = bic_r(v98, v151);
				v153 = (l64(v110)[first(&v98)] as u64);
				v155 = eq64(v110, splat64(v153 as u64));
				v156 = bic_r(v98, v155);
				v157 = orr_r(v152, v156);
				v158 = any(&v157);
				if v158 {
					ie359246c3897969b(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v98, splat64(v143 as u64), v110, v148);
					v161 = fla(cx.fp as u64 + 110080, 104);
					cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 110080), iota(0), 104), &v98, 104);
					break 'b16;
				} else {
					id0e6d2572c3ac151(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v98, v143, v153, v148);
					v165 = fla(cx.fp as u64 + 110080, 104);
					cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 110080), iota(0), 104), &v98, 104);
					break 'b16;
				}
			}
			'b21: {
				cpy(at((cx.fp as u64 + 38144), iota(0), 104), at((cx.fp as u64 + 41472), iota(0), 104), &v98, 104);
				v169 = fla(cx.fp as u64 + 83968, 216);
				cpy(at((cx.fp as u64 + 83968), iota(0), 216), at((cx.fp as u64 + 19968), iota(0), 216), &v98, 216);
				v171 = fla(cx.fp as u64 + 84152, 216);
				v172 = ld_u64(((cx.fp as u64 + 84152)) as *const u8, iota(0), 216);
				v174 = lda_u32(add64(v172, splat64(0u64 as u64)), v98);
				v177 = clt_r(v79, add_r(v174, splat(8u32 as u32)));
				v178 = and_r(v98, v177);
				v179 = any(&v178);
				if v179 {
					'b22: {
						v181 = fla(cx.fp as u64 + 44800, 288);
						v182 = (l64(v110)[first(&v178)] as u64);
						v184 = eq64(v110, splat64(v182 as u64));
						v185 = bic_r(v178, v184);
						v187 = splat(if ((v139 == v139)) { u32::MAX } else { 0 });
						v188 = bic_r(v178, v187);
						v189 = orr_r(v185, v188);
						v190 = any(&v189);
						if v190 {
							i1f6a6e7443c7653f(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v178, v110, splat64(v139 as u64));
							v197 = fla(cx.fp as u64 + 109056, 288);
							cpy(at((cx.fp as u64 + 44800), iota(0), 288), at((cx.fp as u64 + 109056), iota(0), 288), &v178, 288);
							break 'b22;
						} else {
							i0297964fea36b903(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v178, v182, v139);
							v201 = fla(cx.fp as u64 + 109056, 288);
							cpy(at((cx.fp as u64 + 44800), iota(0), 288), at((cx.fp as u64 + 109056), iota(0), 288), &v178, 288);
							break 'b22;
						}
					}
					i6d7a77289c4ba187(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v178, splat64(v139 as u64), v140, v181, v79);
					break 'b21;
				} else {
					break 'b21;
				}
			}
			'b25: {
				v193 = fla(cx.fp as u64 + 54016, 216);
				v194 = any(&v156);
				if v194 {
					ic7bdcc9b2de7ea79(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v98, v110);
					v207 = fla(cx.fp as u64 + 99840, 216);
					cpy(at((cx.fp as u64 + 54016), iota(0), 216), at((cx.fp as u64 + 99840), iota(0), 216), &v98, 216);
					break 'b25;
				} else {
					ice990deb45193a4d(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v98, v153);
					v211 = fla(cx.fp as u64 + 99840, 216);
					cpy(at((cx.fp as u64 + 54016), iota(0), 216), at((cx.fp as u64 + 99840), iota(0), 216), &v98, 216);
					break 'b25;
				}
			}
			'b28: {
				v214 = ld_u32(((cx.fp as u64 + 54016)) as *const u8, iota(0), 216);
				v215 = fla(cx.fp as u64 + 60928, 216);
				if v194 {
					ic7bdcc9b2de7ea79(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v98, v110);
					v218 = fla(cx.fp as u64 + 99840, 216);
					cpy(at((cx.fp as u64 + 60928), iota(0), 216), at((cx.fp as u64 + 99840), iota(0), 216), &v98, 216);
					break 'b28;
				} else {
					ice990deb45193a4d(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v98, v153);
					v222 = fla(cx.fp as u64 + 99840, 216);
					cpy(at((cx.fp as u64 + 60928), iota(0), 216), at((cx.fp as u64 + 99840), iota(0), 216), &v98, 216);
					break 'b28;
				}
			}
			v226 = ld_u32(((cx.fp as u64 + 60928).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v227 = add_r(v214, v226);
			cpy(at((cx.fp as u64 + 83968), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v98, 64);
			v229 = ld_u64(((cx.fp as u64 + 83968)) as *const u8, iota(0), 64);
			v231 = lda_u32(add64(v229, splat64(4u64 as u64)), v98);
			v234 = clt_r(v79, mul_r(v227, v231));
			v235 = and_r(v98, v234);
			v236 = any(&v235);
			if v236 {
				'b33: {
					v238 = fla(cx.fp as u64 + 67840, 480);
					v239 = (l64(v110)[first(&v235)] as u64);
					v241 = eq64(v110, splat64(v239 as u64));
					v242 = bic_r(v235, v241);
					v244 = splat(if ((v139 == v139)) { u32::MAX } else { 0 });
					v245 = bic_r(v235, v244);
					v246 = orr_r(v242, v245);
					v247 = any(&v246);
					if v247 {
						i6f8362f95eab523c(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v235, v110, splat64(v139 as u64));
						v251 = fla(cx.fp as u64 + 121344, 480);
						cpy(at((cx.fp as u64 + 67840), iota(0), 480), at((cx.fp as u64 + 121344), iota(0), 480), &v235, 480);
						break 'b33;
					} else {
						i774ba38a857cd829(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v235, v239, v139);
						v255 = fla(cx.fp as u64 + 121344, 480);
						cpy(at((cx.fp as u64 + 67840), iota(0), 480), at((cx.fp as u64 + 121344), iota(0), 480), &v235, 480);
						break 'b33;
					}
				}
				v258 = ld_u64(((cx.fp as u64 + 33792)) as *const u8, iota(0), 64);
				v259 = fla(cx.fp as u64 + 38168, 104);
				v260 = ld_u32(((cx.fp as u64 + 38168)) as *const u8, iota(0), 104);
				v261 = fla(cx.fp as u64 + 38172, 104);
				v262 = ld_u32(((cx.fp as u64 + 38172)) as *const u8, iota(0), 104);
				v264 = lda_u32(add64(v258, splat64(36u64 as u64)), v235);
				v266 = cne_r(v264, splat(0u32 as u32));
				v267 = bic_r(v235, v266);
				ic2b7e497f33d5675(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v235, splat64(v139 as u64), v140, v238, bsl_r(v267, v260, v262), v79);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `plan_lines_fold_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5407fc693735ba0b(cx: Cx) {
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
	id620c40a995838e6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ow_hash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5508556756f4c683(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v28: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v36: R<2>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v48: R<1>;
	'b4: {
		v0 = k;
		v9 = (l64(a0)[first(&v0)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = (l64(a2)[first(&v0)] as u64);
		v15 = eq64(a2, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			(v25, v26, v27) = (v0, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
			'l3: loop {
				v28 = any(&v25);
				if v28 {
					v31 = clt_r(v26, a3);
					v32 = and_r(v25, v31);
					v33 = any(&v32);
					if v33 {
						v36 = lda_u64(a0, v32);
						v40 = lda_u32(add64(a2, mul64(cat_w(v26, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v32);
						v41 = i26d405862e6e46e5(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v32, a0, a1, v40);
						v43 = i03329aa79067c3ab(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v32, v36, 0u32, v27, v41);
						v44 = bsl_w(v32, v43, v27);
						if v33 {
							v48 = bsl_r(v32, add_r(v26, splat(1u32 as u32)), v26);
							(v25, v26, v27) = (v32, v48, v44);
							continue 'l3;
						} else {
							v23 = v44;
							break 'b4;
						}
					} else {
						v23 = v27;
						break 'b4;
					}
				} else {
					v23 = v27;
					break 'b4;
				}
			}
		} else {
			v21 = i6c5d0cc13bc0dfcd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v9, a1, v13, a3);
			v23 = v21;
			break 'b4;
		}
	}
	return v23;
}

/// `member_serves`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i552befc97a658626(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v12: bool;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v22: R<1>;
	let mut v27: R<1>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v37: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v39: R<1>;
	'b5: {
		v3 = k;
		v12 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v13 = (((a0 as u64)) as *const u64).read_unaligned();
		v15 = ceq_r(a2, splat(0u32 as u32));
		v16 = and_r(v3, v15);
		v17 = bic_r(v3, v16);
		v18 = any(&v17);
		if v18 {
			'b6: {
				if v12 {
					v27 = add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), and_r((lo::<1, 2>(a1)), splat(15u32 as u32))));
					v30 = ld_u64((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v17, v27), 1);
					v32 = and_r(ne64(v30, splat64(0u64 as u64)), splat(1));
					v37 = v32;
					break 'b6;
				} else {
					v34 = ibf53ddb57a0775c5(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v17, a0, a1, a2);
					v35 = and_r(v34, splat(1));
					v37 = v35;
					break 'b6;
				}
			}
			v39 = bsl_r(v17, cne_r(v37, R([vdupq_n_u32(0); 1])), splat(if false { u32::MAX } else { 0 }));
			v22 = v39;
			break 'b5;
		} else {
			v22 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v22;
}

/// `wv_map_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i55318c8f8e76dce1(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<2>, a6: R<1>, a7: R<1>, a8: R<1>) {
	let mut v2: R<1>;
	let mut v12: R<1>;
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
	let mut v44: bool;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v88: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v126: R<1>;
	v2 = k;
	v12 = R([vdupq_n_u32(0); 1]);
	v20 = (l64(a0)[first(&v2)] as u64);
	v22 = eq64(a0, splat64(v20 as u64));
	v23 = bic_r(v2, v22);
	v24 = (l64(a1)[first(&v2)] as u64);
	v26 = eq64(a1, splat64(v24 as u64));
	v27 = bic_r(v2, v26);
	v28 = orr_r(v23, v27);
	v29 = (l64(a2)[first(&v2)] as u64);
	v31 = eq64(a2, splat64(v29 as u64));
	v32 = bic_r(v2, v31);
	v33 = orr_r(v28, v32);
	v34 = (l64(a3)[first(&v2)] as u64);
	v36 = eq64(a3, splat64(v34 as u64));
	v37 = bic_r(v2, v36);
	v38 = orr_r(v33, v37);
	v39 = (l64(a5)[first(&v2)] as u64);
	v41 = eq64(a5, splat64(v39 as u64));
	v42 = bic_r(v2, v41);
	v43 = orr_r(v38, v42);
	v44 = any(&v43);
	if v44 {
		v47 = lda_u64(add64(a2, splat64(8u64 as u64)), v2);
		v49 = lda_u32(add64(v47, splat64(360u64 as u64)), v2);
		v50 = sub_r(v49, splat(1u32 as u32));
		v51 = ibbcf5851bf117dad(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v2, a4, a5, a6);
		v52 = and_r(v51, v50);
		(v56, v57, v58, v59) = (v2, splat(0u32 as u32), v52, v12);
		'l3: loop {
			v60 = any(&v56);
			if v60 {
				v63 = cle_r(v57, v50);
				v64 = and_r(v56, v63);
				v65 = any(&v64);
				if v65 {
					'b12: {
						v68 = add64(a3, splat64(328u64 as u64));
						v71 = add64(v68, cat_w(mul_r(splat(4u32 as u32), v58), R([vdupq_n_u32(0); 1])));
						v72 = a7;
						v73 = and_r(v64, v72);
						v74 = bic_r(v64, v72);
						v75 = any(&v73);
						if v75 {
							'b13: {
								v78 = { let a = l64(v71); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v73); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
								v81 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v78.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(7u32 as u32)), a4);
								v82 = v81;
								v83 = and_r(v73, v82);
								v84 = any(&v83);
								if v84 {
									v90 = i1467f1b6bc7369a9(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v83, a0, a1, a2, a4, v78, a5, a6);
									v91 = bsl_r(v83, v90, v81);
									v94 = v91;
									break 'b13;
								} else {
									v94 = v81;
									break 'b13;
								}
							}
							v95 = v94;
							v96 = and_r(v73, v95);
							v97 = any(&v96);
							if v97 {
								{ let a = l64(v71); let xs = words1(a8); let ys = [0; 16]; let b = bits(&v96); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
								v100 = orr_r(v59, v96);
								v87 = v100;
								break 'b12;
							} else {
								v87 = v59;
								break 'b12;
							}
						} else {
							v87 = v59;
							break 'b12;
						}
					}
					'b18: {
						v88 = any(&v74);
						if v88 {
							v103 = { let a = l64(v71); let xs = words1(splat(0u32 as u32)); let ys = words1(a8); let b = bits(&v74); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
							v105 = ceq_r(v103, splat(4294967295u32 as u32));
							v106 = and_r(v74, v105);
							v107 = bic_r(v74, v106);
							v108 = bic_r(v107, v87);
							v110 = ceq_r(v103, splat(0u32 as u32));
							v111 = and_r(v108, v110);
							v112 = orr_r(v87, v111);
							(v115, v116) = (v106, v112);
							break 'b18;
						} else {
							(v115, v116) = (v12, v87);
							break 'b18;
						}
					}
					v117 = bic_r(v64, v115);
					v118 = bic_r(v117, v116);
					v121 = bsl_r(v118, and_r(add_r(v58, splat(1u32 as u32)), v50), v58);
					v122 = bic_r(v64, v116);
					v123 = any(&v122);
					if v123 {
						v126 = bsl_r(v122, add_r(v57, splat(1u32 as u32)), v57);
						(v56, v57, v58, v59) = (v122, v126, v121, v116);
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
		i200204d3dfb0423e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v20, v24, v29, v34, a4, v39, a6, a7, a8);
		return ;
	}
}

/// `clif_f16_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i553442c5e545e3e6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v18: u32;
	let mut v20: R<1>;
	let mut v21: R<1>;
	v0 = k;
	v8 = i5e37041e2e436006(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
	v9 = i29742d7ce5ae2f1d(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
	v11 = clt_r(v9, v8);
	v12 = bic_r(v0, v11);
	v13 = bsl_r(v12, v9, v8);
	v18 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v20 = clt_r(v13, splat(v18 as u32));
	v21 = bic_r(v0, v20);
	return bsl_r(v21, splat(v18 as u32), v13);
}

/// `consolidate_enckeys`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5545af9c7c2353ee(cx: Cx) {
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
	i6fac99126b2faa14(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `enc_slope`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i55659589d2c498d3(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32) -> R<2> {
	let mut v6: R<1>;
	let mut v46: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: u64;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v49: R<2>;
	let mut v53: u64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: u64;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: u64;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v78: R<2>;
	let mut v82: u64;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v108: u64;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	'b3: {
		v6 = k;
		if ((a2 < 2u32)) {
			v46 = splat64((0i64 as i64) as u64);
			break 'b3;
		} else {
			'b6: {
				v16 = fla(cx.fp as u64 + 768, 16);
				v17 = fla(cx.fp as u64 + 7424, 16);
				{ let i = words1(iota(0)); stj_u64(v6, a1, |j| (((cx.fp as u64 + 7424)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
				v20 = fla(cx.fp as u64 + 7432, 16);
				{ let i = words1(iota(0)); stj_u64(v6, sar64(a1, ((63i64 as i64) as u32) % 64), |j| (((cx.fp as u64 + 7432)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
				v23 = fla(cx.fp as u64 + 8192, 16);
				cpy(at((cx.fp as u64 + 8192), iota(0), 16), at((cx.fp as u64 + 7424), iota(0), 16), &v6, 16);
				v25 = fla(cx.fp as u64 + 1792, 16);
				cpy(at((cx.fp as u64 + 1792), iota(0), 16), at((cx.fp as u64 + 8192), iota(0), 16), &v6, 16);
				{ let i = words1(iota(0)); stj_u64(v6, a0, |j| (((cx.fp as u64 + 7424)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
				{ let i = words1(iota(0)); stj_u64(v6, sar64(a0, ((63i64 as i64) as u32) % 64), |j| (((cx.fp as u64 + 7432)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
				cpy(at((cx.fp as u64 + 8192), iota(0), 16), at((cx.fp as u64 + 7424), iota(0), 16), &v6, 16);
				v32 = fla(cx.fp as u64 + 2304, 16);
				cpy(at((cx.fp as u64 + 2304), iota(0), 16), at((cx.fp as u64 + 8192), iota(0), 16), &v6, 16);
				v34 = fla(cx.fp as u64 + 1280, 16);
				v35 = (l64(v25)[first(&v6)] as u64);
				v37 = eq64(v25, splat64(v35 as u64));
				v38 = bic_r(v6, v37);
				v39 = (l64(v32)[first(&v6)] as u64);
				v41 = eq64(v32, splat64(v39 as u64));
				v42 = bic_r(v6, v41);
				v43 = orr_r(v38, v42);
				v44 = any(&v43);
				if v44 {
					i42f61da1f112c601(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v6, v25, v32);
					v49 = fla(cx.fp as u64 + 8704, 16);
					cpy(at((cx.fp as u64 + 1280), iota(0), 16), at((cx.fp as u64 + 8704), iota(0), 16), &v6, 16);
					break 'b6;
				} else {
					if4aef8914117357b(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v6, v35, v39);
					v53 = (cx.fp as u64 + 8704);
					cpy(at((cx.fp as u64 + 1280), iota(0), 16), [(v53 as u64); 16], &v6, 16);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 768), iota(0), 16), at((cx.fp as u64 + 1280), iota(0), 16), &v6, 16);
				v57 = fla(cx.fp as u64 + 776, 16);
				v58 = ld_u64(((cx.fp as u64 + 776)) as *const u8, iota(0), 16);
				v59 = lt64s(v58, splat64((0i64 as i64) as u64));
				{ let i = words1(iota(0)); stj_u64(v6, splat64(0u64 as u64), |j| (((cx.fp as u64 + 7424)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
				{ let i = words1(iota(0)); stj_u64(v6, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 7432)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
				cpy(at((cx.fp as u64 + 8192), iota(0), 16), at((cx.fp as u64 + 7424), iota(0), 16), &v6, 16);
				v63 = fla(cx.fp as u64 + 4096, 16);
				cpy(at((cx.fp as u64 + 4096), iota(0), 16), at((cx.fp as u64 + 8192), iota(0), 16), &v6, 16);
				v65 = fla(cx.fp as u64 + 3584, 16);
				v66 = (l64(v63)[first(&v6)] as u64);
				v68 = eq64(v63, splat64(v66 as u64));
				v69 = bic_r(v6, v68);
				v70 = (l64(v16)[first(&v6)] as u64);
				v72 = eq64(v16, splat64(v70 as u64));
				v73 = bic_r(v6, v72);
				v74 = orr_r(v69, v73);
				v75 = any(&v74);
				if v75 {
					i42f61da1f112c601(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v6, v63, v16);
					v78 = fla(cx.fp as u64 + 8704, 16);
					cpy(at((cx.fp as u64 + 3584), iota(0), 16), at((cx.fp as u64 + 8704), iota(0), 16), &v6, 16);
					break 'b9;
				} else {
					if4aef8914117357b(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v6, v66, v70);
					v82 = (cx.fp as u64 + 8704);
					cpy(at((cx.fp as u64 + 3584), iota(0), 16), [(v82 as u64); 16], &v6, 16);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 7424), iota(0), 16), at((cx.fp as u64 + 3584), iota(0), 16), &v6, 16);
			v86 = fla(cx.fp as u64 + 7936, 16);
			cpy(at((cx.fp as u64 + 7936), iota(0), 16), at((cx.fp as u64 + 768), iota(0), 16), &v6, 16);
			v88 = fla(cx.fp as u64 + 8448, 16);
			v89 = v59;
			v90 = and_r(v6, v89);
			v91 = bic_r(v6, v89);
			v92 = ld_u64(((cx.fp as u64 + 7424)) as *const u8, iota(0), 16);
			v93 = ld_u64(((cx.fp as u64 + 7936)) as *const u8, iota(0), 16);
			{ let i = words1(iota(0)); stj_u64(v6, bsl_w(v91, v93, v92), |j| (((cx.fp as u64 + 8448)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
			v96 = fla(cx.fp as u64 + 8456, 16);
			v97 = ld_u64(((cx.fp as u64 + 7432)) as *const u8, iota(0), 16);
			v98 = fla(cx.fp as u64 + 7944, 16);
			v99 = ld_u64(((cx.fp as u64 + 7944)) as *const u8, iota(0), 16);
			{ let i = words1(iota(0)); stj_u64(v6, bsl_w(v91, v99, v97), |j| (((cx.fp as u64 + 8456)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
			v102 = fla(cx.fp as u64 + 9216, 16);
			cpy(at((cx.fp as u64 + 9216), iota(0), 16), at((cx.fp as u64 + 8448), iota(0), 16), &v6, 16);
			v104 = fla(cx.fp as u64 + 3072, 16);
			cpy(at((cx.fp as u64 + 3072), iota(0), 16), at((cx.fp as u64 + 9216), iota(0), 16), &v6, 16);
			cpy(at((cx.fp as u64 + 768), iota(0), 16), at((cx.fp as u64 + 3072), iota(0), 16), &v6, 16);
			v108 = (a2.wrapping_sub(1u32) as u64);
			v109 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 16);
			v110 = shl64(v109, (16u64 as u32) % 64);
			v111 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 16);
			v112 = shr64(v111, (48u64 as u32) % 64);
			v114 = shl64(bsl_w(v6, { let w0 = l64(v112); let w1 = l64(splat64(v108 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_rem(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
			v116 = orr_r(v114, shr64(v110, (32u64 as u32) % 64));
			v117 = bsl_w(v6, { let w0 = l64(v116); let w1 = l64(splat64(v108 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2]));
			v119 = shl64(bsl_w(v6, { let w0 = l64(v116); let w1 = l64(splat64(v108 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_rem(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
			v122 = orr_r(v119, and_r(v110, splat64(((4294967295u32 as u64)) as u64)));
			v123 = shl64(v117, (32u64 as u32) % 64);
			v125 = orr_r(v123, bsl_w(v6, { let w0 = l64(v122); let w1 = l64(splat64(v108 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
			v127 = sub64(splat64(0u64 as u64), v125);
			v129 = bsl_w(v91, v125, v127);
			v46 = v129;
			break 'b3;
		}
	}
	return v46;
}

/// `ic_data`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5595c9e3c3c5e1e3(cx: Cx, k: R<1>, a0: R<2>) -> R<2> {
	let mut v3: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v14: i64;
	let mut v16: R<1>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v24: u64;
	'b3: {
		v3 = k;
		v6 = (l64(a0)[first(&v3)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v3, v8);
		v10 = any(&v9);
		if v10 {
			v14 = (((48u32 & ((!7u32)))) as i64);
			v16 = lda_u32(add64(a0, splat64(48u64 as u64)), v3);
			v22 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v14 as u64), mul64(sx64(v16), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
			v26 = v22;
			break 'b3;
		} else {
			v24 = i67c9e58c44ecfbae(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v6);
			v26 = splat64(v24 as u64);
			break 'b3;
		}
	}
	return v26;
}


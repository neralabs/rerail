//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `consolidate_segments_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc68d879c507f90e(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v7: R<1>;
	let mut v46: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v58: R<2>;
	let mut v59: u64;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v70: u64;
	let mut v72: u64;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v99: u32;
	let mut v100: bool;
	let mut v110: u32;
	let mut v111: bool;
	let mut v114: R<1>;
	let mut v125: R<1>;
	let mut v121: u32;
	let mut v123: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v127: R<1>;
	let mut v132: u64;
	let mut v133: u32;
	let mut v138: R<1>;
	let mut v143: u64;
	let mut v146: u64;
	let mut v147: u64;
	let mut v149: u64;
	let mut v150: u64;
	let mut v154: u32;
	let mut v155: R<1>;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v161: R<1>;
	let mut v162: u32;
	let mut v165: u64;
	let mut v166: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v173: u32;
	let mut v174: R<1>;
	let mut v176: u32;
	let mut v179: u32;
	v7 = k;
	v46 = 0u32;
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v54 = (fp as u64).wrapping_add(7680);
	v55 = (fp as u64).wrapping_add(37376);
	i9698089b3dd3cd53(cx, fp.wrapping_add(20480), v7, v54.wrapping_sub(v55));
	v58 = fla((fp as u64).wrapping_add(7680), 176);
	v59 = (l64(v58)[first(&v7) & 15] as u64);
	core::ptr::copy((v59 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	v62 = cne_r(a27, splat(0u32 as u32));
	v63 = and_r(v7, v62);
	v64 = bic_r(v7, v63);
	v65 = any(&v64);
	if v65 {
		'b7: {
			if ((v47 == 0u32)) {
				v70 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v54 as u64) as *const u8, (v70 as u64) as *mut u8, 176);
				v72 = i87057725da760e23(cx, fp.wrapping_add(27136), v64, v70);
				if ((v72 != 0u64)) {
					(((v72.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v72.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v72.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v65 {
				if ((0u32 < v49)) {
					(v85, v86) = (0u32, splat(v46 as u32));
					'l13: loop {
						'b18: {
							v92 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v93 = a4.wrapping_add(v92);
							v94 = a5.wrapping_add(v92);
							v99 = (((v93.wrapping_add((((32u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v100 = (v99 != 0u32);
							if v100 {
								'b19: {
									v110 = (((v94.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v111 = (v110 != 0u32);
									if v111 {
										v125 = splat(if v111 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v121 = (((v94.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v123 = bsl_r(v64, splat(if ((v121 != 0u32)) { u32::MAX } else { 0 }), splat(if v111 { u32::MAX } else { 0 }));
										v125 = v123;
										break 'b19;
									}
								}
								v127 = bsl_r(v64, ceq_r(v125, R([vdupq_n_u32(0); 1])), splat(if v100 { u32::MAX } else { 0 }));
								v114 = v127;
								break 'b18;
							} else {
								v114 = splat(if v100 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v115 = v114;
							v116 = and_r(v64, v115);
							v117 = any(&v116);
							if v117 {
								v132 = v93.wrapping_add((((160u32.wrapping_add(v47) as u64)).wrapping_mul(4u64)));
								v133 = (((v132 as u64)) as *const u32).read_unaligned();
								(((v132 as u64)) as *mut u32).write_unaligned(v133.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v138 = bic_r(v64, v115);
							if v117 {
								v143 = a1.wrapping_add((((v85.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
								v146 = a2.wrapping_add(((v85.wrapping_mul(v53) as u64)));
								v147 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v54 as u64) as *const u8, (v147 as u64) as *mut u8, 176);
								v149 = (fp as u64).wrapping_add(34816);
								v150 = (fp as u64).wrapping_add(66560);
								i7133b8dc8b2b8d1f(cx, fp.wrapping_add(46592), v116, v147, v143, v146, true, v149.wrapping_sub(v150));
								v154 = (((v149.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
								v155 = bsl_r(v116, splat(v154 as u32), v86);
								v156 = v143.wrapping_add(4u64);
								v157 = (((v156 as u64)) as *const u32).read_unaligned();
								v158 = i69bb0c54529c180e(cx, fp.wrapping_add(46592), v116, v147, v157);
								v159 = v154;
								v160 = (fp as u64).wrapping_add(41728);
								v161 = iota(cx.lid0 % 32);
								v162 = (words1(v161)[first(&v116) & 15] as u32);
								v165 = v160.wrapping_add((((v162 as u64)).wrapping_mul(64u64)));
								v166 = (fp as u64).wrapping_add(49664);
								i3f3bdbd4039de31e(cx, fp.wrapping_add(46592), v116, v158, v159, v165.wrapping_sub(v166));
								v169 = (((v156 as u64)) as *const u32).read_unaligned();
								v170 = i69bb0c54529c180e(cx, fp.wrapping_add(46592), v116, v147, v169);
								(v173, v174) = (v159, v155);
								break 'b25;
							} else {
								(v173, v174) = (v46, v86);
								break 'b25;
							}
						}
						v176 = (words1(bsl_r(v138, splat(0u32 as u32), splat(v173 as u32)))[first(&v64) & 15] as u32);
						idab3b2b4eb1235d3(cx, fp.wrapping_add(20480), v64, v93, v176);
						if v65 {
							v179 = v85.wrapping_add(1u32);
							if v65 {
								if ((v179 < v49)) {
									(v85, v86) = (v179, v174);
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
		i1ee17035c7f7c3a8(cx, fp.wrapping_add(20480), v64);
		return ;
	} else {
		return ;
	}
}

/// `sk_label_add`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc8e0dae56f7e64f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: u64) -> R<1> {
	let mut v6: R<1>;
	let mut v19: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: bool;
	let mut v34: R<1>;
	let mut v36: u64;
	let mut v37: R<1>;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<1>;
	let mut v55: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v71: u64;
	let mut v76: bool;
	let mut v79: R<2>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v103: u64;
	let mut v104: u64;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: u64;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: u64;
	let mut v97: i64;
	let mut v98: R<2>;
	let mut v101: R<1>;
	'b5: {
		v6 = k;
		v19 = ge64s(a1, splat64((0i64 as i64) as u64));
		v24 = ceq_r(and_r(v19, lt64(a1, splat64(4294967296u64 as u64))), R([vdupq_n_u32(0); 1]));
		v25 = and_r(v6, v24);
		v26 = bic_r(v6, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = a0.wrapping_add(56u64);
				v30 = (((v29 as u64)) as *const u64).read_unaligned();
				v31 = (v30 >= 1024u64);
				if v31 {
					v36 = a0.wrapping_add(18768u64);
					v37 = i7adbd062faf7aad6(cx, fp.wrapping_add(2048), v26, a0, a1);
					v42 = ldg_u64_o((0u64.wrapping_add((v36 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v26, v37), 16);
					v43 = eq64(v42, splat64((-1i64 as i64) as u64));
					v46 = v43;
					break 'b6;
				} else {
					v46 = splat(if v31 { u32::MAX } else { 0 });
					break 'b6;
				}
			}
			v47 = v46;
			v48 = and_r(v26, v47);
			v49 = orr_r(v25, v48);
			v50 = bic_r(v26, v49);
			v51 = any(&v50);
			if v51 {
				'b11: {
					iae575e43feb2257a(cx, fp.wrapping_add(2048), v50, a0);
					v54 = i7adbd062faf7aad6(cx, fp.wrapping_add(2048), v50, a0, a1);
					v55 = a0.wrapping_add(18768u64);
					v58 = add64(splat64(v55 as u64), mul64(cat_w(v54, R([vdupq_n_u32(0); 1])), splat64(16u64 as u64)));
					v59 = add64(v58, splat64(0u64 as u64));
					v60 = ld_u64((0u64.wrapping_add((v55 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v50, v54), 16);
					v62 = eq64(v60, splat64((-1i64 as i64) as u64));
					v63 = and_r(v50, v62);
					v64 = bic_r(v50, v62);
					v65 = any(&v63);
					if v65 {
						{ let i = words1(v54); stj_u64(v63, a1, |j| ((0u64.wrapping_add((v55 as u64)).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						{ let i = words1(v54); stj_u64(v63, splat64((0i64 as i64) as u64), |j| ((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v71 = (((v29 as u64)) as *const u64).read_unaligned();
						(((v29 as u64)) as *mut u64).write_unaligned(v71.wrapping_add(1u64));
						break 'b11;
					} else {
						break 'b11;
					}
				}
				'b16: {
					v76 = any(&v64);
					if v76 {
						v79 = ld_u64((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v64, v54), 16);
						v81 = eq64(v79, splat64((0i64 as i64) as u64));
						v82 = and_r(v64, v81);
						v83 = any(&v82);
						if v83 {
							v103 = a0.wrapping_add(72u64);
							v104 = (((v103 as u64)) as *const u64).read_unaligned();
							(((v103 as u64)) as *mut u64).write_unaligned(v104.wrapping_sub(1u64));
							break 'b16;
						} else {
							break 'b16;
						}
					} else {
						break 'b16;
					}
				}
				v86 = add64(v58, splat64(8u64 as u64));
				v87 = ld_u64((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v50, v54), 16);
				v88 = v87;
				v89 = a0.wrapping_add(64u64);
				v91 = mul64(mul64(splat64(2u64 as u64), v88), splat64(a2 as u64));
				v93 = add64(v91, splat64(a2.wrapping_mul(a2) as u64));
				v94 = (((v89 as u64)) as *const u64).read_unaligned();
				(((v89 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v94 as u64), v93))[last(&v50)] as u64));
				v97 = (a2 as i64);
				v98 = ld_u64((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v50, v54), 16);
				{ let i = words1(v54); stj_u64(v50, add64(v98, splat64(v97 as u64)), |j| ((0u64.wrapping_add((v55 as u64)).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
				v101 = bsl_r(v50, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v34 = v101;
				break 'b5;
			} else {
				v34 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v34 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v34;
}

/// `chg_reaches`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibcc64b78523ac610(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: bool) -> bool {
	let mut v2: R<1>;
	let mut v8: R<1>;
	let mut v19: bool;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v27: u32;
	let mut v28: u32;
	let mut v72: bool;
	let mut v35: u32;
	let mut v37: u32;
	let mut v43: u32;
	let mut v52: u32;
	let mut v57: u32;
	let mut v63: u32;
	let mut v69: u32;
	let mut v81: u32;
	let mut v83: bool;
	let mut v92: u32;
	let mut v101: bool;
	let mut v104: u32;
	let mut v112: u32;
	let mut v130: u32;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v122: u32;
	let mut v133: u32;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u64;
	let mut v144: u64;
	let mut v146: u32;
	let mut v151: u32;
	let mut v152: R<1>;
	let mut v153: u32;
	let mut v154: bool;
	let mut v157: R<1>;
	let mut v158: u32;
	let mut v159: bool;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v171: R<1>;
	let mut v165: R<1>;
	let mut v166: u32;
	let mut v167: bool;
	let mut v177: u64;
	let mut v178: u32;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v183: u32;
	let mut v149: bool;
	let mut v191: u32;
	'b3: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v19 = false;
		v20 = (((a0 as u64)) as *const u64).read_unaligned();
		v22 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v27 = i40cac3bef79f5113(cx, fp.wrapping_add(4608), v2, a0, a1);
		v28 = i40cac3bef79f5113(cx, fp.wrapping_add(4608), v2, a0, a2);
		if ((v27 == 4294967295u32)) {
			v72 = false;
			break 'b3;
		} else {
			if ((v28 == 4294967295u32)) {
				v72 = false;
				break 'b3;
			} else {
				v35 = 2u32.wrapping_mul(v22);
				v37 = v35.wrapping_add(v24.wrapping_mul(2u32));
				v43 = (((v20.wrapping_add(((v26.wrapping_add(4u32.wrapping_mul(v37.wrapping_add(v27))) as u64))) as u64)) as *const u32).read_unaligned();
				if ((v43 == 0u32)) {
					v72 = false;
					break 'b3;
				} else {
					v52 = (((v20.wrapping_add(((v26.wrapping_add(4u32.wrapping_mul(v37.wrapping_add(v28))) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v52 == 0u32)) {
						v72 = false;
						break 'b3;
					} else {
						v57 = v35.wrapping_add(v24.wrapping_mul(5u32));
						v63 = (((v20.wrapping_add(((v26.wrapping_add(4u32.wrapping_mul(v57.wrapping_add(v27))) as u64))) as u64)) as *const u32).read_unaligned();
						v69 = (((v20.wrapping_add(((v26.wrapping_add(4u32.wrapping_mul(v57.wrapping_add(v28))) as u64))) as u64)) as *const u32).read_unaligned();
						if ((v27 == v28)) {
							v81 = (((v20.wrapping_add(((v26.wrapping_add(4u32.wrapping_mul(v35.wrapping_add(v24.wrapping_mul(6u32)).wrapping_add(v63))) as u64))) as u64)) as *const u32).read_unaligned();
							v83 = (((v81 & 4u32)) != 0u32);
							v72 = v83;
							break 'b3;
						} else {
							if ((v63 == v69)) {
								v72 = true;
								break 'b3;
							} else {
								if a3 {
									v72 = false;
									break 'b3;
								} else {
									'b19: {
										if ((0u32 < v24)) {
											v92 = 0u32;
											'l18: loop {
												(((v20.wrapping_add(((v26.wrapping_add(4u32.wrapping_mul(v35.wrapping_add(v24.wrapping_mul(4u32)).wrapping_add(v92))) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
												v101 = any(&v2);
												if v101 {
													v122 = v92.wrapping_add(1u32);
													if v101 {
														if ((v122 < v24)) {
															v92 = v122;
															continue 'l18;
														} else {
															break 'b19;
														}
													} else {
														break 'b19;
													}
												} else {
													break 'b19;
												}
											}
										} else {
											break 'b19;
										}
									}
									v104 = v35.wrapping_add(v24.wrapping_mul(7u32));
									(((v20.wrapping_add(((v26.wrapping_add(4u32.wrapping_mul(v104.wrapping_add(0u32))) as u64))) as u64)) as *mut u32).write_unaligned(v27);
									v112 = v35.wrapping_add(v24.wrapping_mul(4u32));
									(((v20.wrapping_add(((v26.wrapping_add(4u32.wrapping_mul(v112.wrapping_add(v27))) as u64))) as u64)) as *mut u32).write_unaligned(1u32);
									(v130, v131, v132) = (1u32, v8, v19);
									'l22: loop {
										'b30: {
											v133 = v130.wrapping_sub(1u32);
											v139 = (((v20.wrapping_add(((v26.wrapping_add(4u32.wrapping_mul(v104.wrapping_add(v133))) as u64))) as u64)) as *const u32).read_unaligned();
											v140 = (fp as u64).wrapping_add(3072);
											(((v140 as u64)) as *mut u32).write_unaligned(v139);
											v142 = (fp as u64).wrapping_add(3328);
											(((v142 as u64)) as *mut u32).write_unaligned(0u32);
											v144 = (fp as u64).wrapping_add(3584);
											(((v144 as u64)) as *mut u32).write_unaligned(4294967295u32);
											v146 = i26bd5fa6385dd4e9(cx, fp.wrapping_add(4608), v2, a0, v140, v142, v144);
											if ((v146 != 4294967295u32)) {
												(v151, v152, v153, v154) = (v146, v131, v133, v132);
												'l29: loop {
													'b35: {
														if ((v151 == v28)) {
															v171 = orr_r(v152, v2);
															(v165, v166, v167) = (v171, v153, true);
															break 'b35;
														} else {
															v177 = v20.wrapping_add(((v26.wrapping_add(4u32.wrapping_mul(v112.wrapping_add(v151))) as u64)));
															v178 = (((v177 as u64)) as *const u32).read_unaligned();
															if ((v178 != 0u32)) {
																(v165, v166, v167) = (v152, v153, v154);
																break 'b35;
															} else {
																(((v177 as u64)) as *mut u32).write_unaligned(1u32);
																v183 = v153.wrapping_add(1u32);
																(((v20.wrapping_add(((v26.wrapping_add(4u32.wrapping_mul(v104.wrapping_add(v153))) as u64))) as u64)) as *mut u32).write_unaligned(v151);
																(v165, v166, v167) = (v152, v183, v154);
																break 'b35;
															}
														}
													}
													v168 = bic_r(v2, v165);
													v169 = any(&v168);
													if v169 {
														v191 = i26bd5fa6385dd4e9(cx, fp.wrapping_add(4608), v168, a0, v140, v142, v144);
														if v169 {
															if ((v191 != 4294967295u32)) {
																(v151, v152, v153, v154) = (v191, v165, v166, v167);
																continue 'l29;
															} else {
																(v157, v158, v159) = (v165, v166, v167);
																break 'b30;
															}
														} else {
															(v157, v158, v159) = (v165, v166, v167);
															break 'b30;
														}
													} else {
														(v157, v158, v159) = (v165, v166, v167);
														break 'b30;
													}
												}
											} else {
												(v157, v158, v159) = (v131, v133, v132);
												break 'b30;
											}
										}
										'b40: {
											v160 = bic_r(v2, v157);
											v161 = any(&v160);
											if v161 {
												if ((v158 > 0u32)) {
													(v130, v131, v132) = (v158, v157, v159);
													continue 'l22;
												} else {
													break 'b40;
												}
											} else {
												break 'b40;
											}
										}
										v149 = if any(&v160) { false } else { v159 };
										v72 = v149;
										break 'b3;
									}
								}
							}
						}
					}
				}
			}
		}
	}
	return v72;
}

/// `wv_xv`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd07ee9ccc8d46b4(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v14: i64;
	let mut v16: u64;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: u32;
	let mut v38: R<2>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	'b3: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v14 = 0i64;
		v16 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v18 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(264u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(268u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a0.wrapping_add(272u64) as u64)) as *const u32).read_unaligned();
		v27 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a3)));
		v28 = add_r(a2, splat(v27 as u32));
		v31 = ldg_u32_o((0u64.wrapping_add((v16 as u64))) as *const u8, ix_on(v0, v28), 1);
		v33 = ceq_r(v31, splat(1u32 as u32));
		v34 = and_r(v0, v33);
		v35 = any(&v34);
		if v35 {
			v37 = ifce351e94ebb1c1a(cx, fp.wrapping_add(10752), v34, a0, a1, a3);
			v38 = i610de5dd84b5d77b(cx, fp.wrapping_add(10752), v34, a0, v18, v20, v22, v24, v37);
			(v41, v42) = (v34, v38);
			break 'b3;
		} else {
			(v41, v42) = (v5, splat64(v14 as u64));
			break 'b3;
		}
	}
	'b6: {
		v43 = bic_r(v0, v41);
		v44 = any(&v43);
		if v44 {
			v46 = i83b79279f532d618(cx, fp.wrapping_add(10752), v43, a0, a1, v28);
			v47 = bsl_w(v43, v46, v42);
			v50 = v47;
			break 'b6;
		} else {
			v50 = v42;
			break 'b6;
		}
	}
	return v50;
}

/// `house_probe_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd1353e2240fea47(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v115: R<1>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<1>;
	let mut v128: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(37376);
	i9698089b3dd3cd53(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 15] as u64);
	core::ptr::copy((v48 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v40 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i87057725da760e23(cx, fp.wrapping_add(27136), v53, v59);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v42)) {
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v53, v103);
							if v105 {
								v128 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v128 as u64) as *mut u8, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 15] as u32);
						idab3b2b4eb1235d3(cx, fp.wrapping_add(20480), v53, v81, v134);
						if v54 {
							v137 = v74.wrapping_add(1u32);
							if v54 {
								if ((v137 < v42)) {
									v74 = v137;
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
		i1ee17035c7f7c3a8(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `clif_f17_end_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd2226de7cf03205(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	let mut v24: R<1>;
	'b3: {
		v0 = k;
		v5 = (l64(a0)[first(&v0) & 15] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = (l64(a1)[first(&v0) & 15] as u64);
		v11 = eq64(a1, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = orr_r(v8, v12);
		v14 = (l64(a2)[first(&v0) & 15] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v21 = i60564112d2334d70(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v22 = iafadc5369a22caef(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3, v21);
			v26 = v22;
			break 'b3;
		} else {
			v24 = i5ed8293800c0576b(cx, fp.wrapping_add(0), v0, v5, v9, v14, a3);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `blooms_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd5740c6bc4ee988(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) -> u32 {
	let mut v1: R<1>;
	let mut v7: u64;
	let mut v8: u32;
	let mut v11: u32;
	let mut v12: u32;
	let mut v20: u32;
	let mut v17: u32;
	let mut v26: u32;
	let mut v27: u32;
	let mut v28: bool;
	let mut v30: u32;
	let mut v33: u32;
	'b4: {
		v1 = k;
		v7 = a0.wrapping_add(24u64);
		v8 = (((v7 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v8)) {
			(v11, v12) = (0u32, 0u32);
			'l3: loop {
				'b7: {
					v17 = (((a0.wrapping_add(((64u32.wrapping_add(v11.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v17 == 16u32)) {
						v26 = 1u32;
						break 'b7;
					} else {
						v26 = 0u32;
						break 'b7;
					}
				}
				v27 = v12.wrapping_add(v26);
				v28 = any(&v1);
				if v28 {
					v30 = v11.wrapping_add(1u32);
					if v28 {
						v33 = (((v7 as u64)) as *const u32).read_unaligned();
						if ((v30 < v33)) {
							(v11, v12) = (v30, v27);
							continue 'l3;
						} else {
							v20 = v27;
							break 'b4;
						}
					} else {
						v20 = v27;
						break 'b4;
					}
				} else {
					v20 = v27;
					break 'b4;
				}
			}
		} else {
			v20 = 0u32;
			break 'b4;
		}
	}
	return v20;
}

/// `wv_outputs`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd585f311a2dcd5f(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: R<2>, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<1>, a9: R<1>, a10: u32, a11: u64, a12: R<1>) -> R<1> {
	let mut v6: R<1>;
	let mut v20: R<1>;
	let mut v27: u32;
	let mut v39: u64;
	let mut v40: R<2>;
	let mut v41: u64;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: u64;
	let mut v48: u64;
	let mut v52: u64;
	let mut v53: u64;
	let mut v57: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v72: R<1>;
	let mut v73: u32;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v80: u64;
	let mut v81: u32;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v90: u32;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v118: u32;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: u64;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: u64;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v140: u64;
	let mut v141: u64;
	let mut v145: u64;
	let mut v146: u64;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v165: R<2>;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v181: R<1>;
	let mut v216: R<2>;
	let mut v217: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v227: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v182: R<1>;
	let mut v233: bool;
	let mut v199: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v235: R<1>;
	let mut v271: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v208: R<1>;
	let mut v210: R<1>;
	let mut v253: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v260: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v282: R<1>;
	'b3: {
		v6 = k;
		v20 = R([vdupq_n_u32(0); 1]);
		v27 = 0u32;
		v39 = (((a6.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v40 = fla((fp as u64).wrapping_add(50176), 280);
		v41 = (l64(a0)[first(&v6) & 15] as u64);
		v43 = eq64(a0, splat64(v41 as u64));
		v44 = bic_r(v6, v43);
		v45 = any(&v44);
		if v45 {
			v47 = (fp as u64).wrapping_add(50176);
			v48 = (fp as u64).wrapping_add(87552);
			i3cb4146fa937f6fa(cx, fp.wrapping_add(68608), v6, a0, splat64(a1 as u64), splat64(a4 as u64), splat64(a7 as u64), splat64(a6 as u64), splat(4294967295u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32), v47.wrapping_sub(v48));
			break 'b3;
		} else {
			v52 = (fp as u64).wrapping_add(50176);
			v53 = (fp as u64).wrapping_add(87552);
			i9ddd44dcc2d9f68c(cx, fp.wrapping_add(68608), v6, v41, a1, a4, a7, a6, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32, v52.wrapping_sub(v53));
			break 'b3;
		}
	}
	'b8: {
		v57 = fla((fp as u64).wrapping_add(10240), 280);
		cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(50176), &v6, 280);
		v61 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v6, a9), 1);
		v62 = ceq_r(v61, splat(6u32 as u32));
		v65 = orr_r(v62, ceq_r(v61, splat(8u32 as u32)));
		v66 = and_r(v6, v65);
		v67 = any(&v66);
		if v67 {
			if ((a11 != 0u64)) {
				i068a918874e85f03(cx, fp.wrapping_add(41984), v66, a7, a8, a11, a12, splat((1i64 as i32) as u32), 4294967295u32, splat(0u32 as u32));
				(v72, v73) = (v66, 1u32);
				break 'b8;
			} else {
				(v72, v73) = (v66, 1u32);
				break 'b8;
			}
		} else {
			(v72, v73) = (v20, v27);
			break 'b8;
		}
	}
	'b13: {
		v74 = bic_r(v6, v72);
		v75 = any(&v74);
		if v75 {
			'b14: {
				v80 = a7.wrapping_add(324u64);
				v81 = (((v80 as u64)) as *const u32).read_unaligned();
				v85 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v81 as u32), a8), splat(0u32 as u32))));
				v88 = ldg_u32_o((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v74, v85), 1);
				v90 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
				v92 = add_r(splat(v90 as u32), mul_r(splat(4u32 as u32), v88));
				v95 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v74, v92), 1);
				v96 = add_r(v95, splat(20u32 as u32));
				v99 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v74, v96), 1);
				v101 = cne_r(v99, splat(0u32 as u32));
				v102 = and_r(v74, v101);
				v103 = any(&v102);
				if v103 {
					v108 = i4031459fca27b539(cx, fp.wrapping_add(41984), v102, v57, a8, splat64(a5 as u64), a9, splat64(a11 as u64), a12);
					v109 = bsl_r(v102, v108, splat(v73 as u32));
					v110 = orr_r(v72, v102);
					(v113, v114) = (v110, v109);
					break 'b14;
				} else {
					(v113, v114) = (v72, splat(v73 as u32));
					break 'b14;
				}
			}
			v115 = bic_r(v74, v113);
			v116 = any(&v115);
			if v116 {
				'b19: {
					v118 = (((v80 as u64)) as *const u32).read_unaligned();
					v122 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v118 as u32), a8), splat(1u32 as u32))));
					v125 = ldg_u32_o((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v115, v122), 1);
					v126 = fla((fp as u64).wrapping_add(28416), 176);
					v127 = fla((fp as u64).wrapping_add(34048), 176);
					v128 = (l64(a0)[first(&v115) & 15] as u64);
					v130 = eq64(a0, splat64(v128 as u64));
					v131 = bic_r(v115, v130);
					v132 = (l64(a2)[first(&v115) & 15] as u64);
					v134 = eq64(a2, splat64(v132 as u64));
					v135 = bic_r(v115, v134);
					v136 = orr_r(v131, v135);
					v137 = any(&v136);
					if v137 {
						v140 = (fp as u64).wrapping_add(34048);
						v141 = (fp as u64).wrapping_add(59904);
						i23f4f3e6e7e99242(cx, fp.wrapping_add(41984), v115, a0, a2, v125, splat64(a3 as u64), splat64(v39 as u64), v140.wrapping_sub(v141));
						break 'b19;
					} else {
						v145 = (fp as u64).wrapping_add(34048);
						v146 = (fp as u64).wrapping_add(59904);
						i1e7893c7e345d346(cx, fp.wrapping_add(41984), v115, v128, v132, v125, a3, v39, v145.wrapping_sub(v146));
						break 'b19;
					}
				}
				'b22: {
					cpyb((fp as u64).wrapping_add(28416), (fp as u64).wrapping_add(34048), &v115, 176);
					v157 = lda_u64_o(add64(a2, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v125), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v115);
					v158 = v157;
					if ((a10 == 1u32)) {
						break 'b22;
					} else {
						if ((a10 == 2u32)) {
							break 'b22;
						} else {
							if v116 {
								'b36: {
									if ((a10 == 3u32)) {
										v216 = i1354180a3ebe8240(cx, fp.wrapping_add(41984), v115, splat64(a1 as u64), v126, v158, splat64(a7 as u64), a8, a9);
										v217 = lo::<1, 2>(v216);
										v219 = lo::<1, 2>(shr64(v216, (32u64 as u32) % 64));
										v220 = ibf1d208695c2c189(cx, fp.wrapping_add(41984), v115, v126, v219, v217);
										(v229, v230, v231, v232) = (v115, v220, splat(if false { u32::MAX } else { 0 }), v20);
										'l35: loop {
											'b48: {
												v233 = any(&v229);
												if v233 {
													v238 = cne_r(v230, splat(4294967295u32 as u32));
													v239 = and_r(v229, v238);
													v240 = any(&v239);
													if v240 {
														v243 = i908397a2f22d85a2(cx, fp.wrapping_add(41984), v239, splat64(a1 as u64), v126, v158, splat64(a7 as u64), a8, a9, v230);
														v244 = v243;
														v245 = and_r(v239, v244);
														v246 = bsl_r(v245, splat(if true { u32::MAX } else { 0 }), v231);
														v247 = orr_r(v232, v245);
														v248 = bic_r(v239, v247);
														v249 = bic_r(v248, v113);
														v250 = any(&v249);
														if v250 {
															v253 = id6d75f2695c8a35a(cx, fp.wrapping_add(41984), v249, v126, v219, v217, v230);
															(v229, v230, v231, v232) = (v249, v253, v246, v247);
															continue 'l35;
														} else {
															v235 = v246;
															break 'b48;
														}
													} else {
														v235 = v231;
														break 'b48;
													}
												} else {
													v235 = v231;
													break 'b48;
												}
											}
											if v116 {
												v256 = and_r(v235, splat(1));
												v257 = add_r(a9, splat(12u32 as u32));
												v260 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v115, v257), 1);
												v266 = cne_r(v256, and_r(cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v260.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(1u32 as u32)), splat(0u32 as u32)), splat(1)));
												v267 = bic_r(v115, v266);
												v268 = bsl_r(v267, splat(0u32 as u32), splat(1u32 as u32));
												v227 = v268;
												break 'b36;
											} else {
												v227 = splat(0u32 as u32);
												break 'b36;
											}
										}
									} else {
										v222 = idb73d7d508ed5b63(cx, fp.wrapping_add(41984), v115, splat64(a1 as u64), v126, v158, splat64(a7 as u64), a8, a9);
										v223 = v222;
										v224 = bic_r(v115, v223);
										v225 = bsl_r(v224, splat(0u32 as u32), splat(1u32 as u32));
										v227 = v225;
										break 'b36;
									}
								}
								if v116 {
									'b58: {
										v271 = ceq_r(v227, splat(1u32 as u32));
										v274 = and_r(v271, splat(if ((a11 != 0u64)) { u32::MAX } else { 0 }));
										v275 = and_r(v115, v274);
										v276 = any(&v275);
										if v276 {
											i068a918874e85f03(cx, fp.wrapping_add(41984), v275, a7, a8, a11, a12, splat((1i64 as i32) as u32), 4294967295u32, splat(0u32 as u32));
											break 'b58;
										} else {
											break 'b58;
										}
									}
									v282 = bsl_r(v115, v227, v114);
									v106 = v282;
									break 'b13;
								} else {
									v106 = v114;
									break 'b13;
								}
							} else {
								v106 = v114;
								break 'b13;
							}
						}
					}
				}
				v161 = add_r(a9, splat(24u32 as u32));
				v164 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v115, v161), 1);
				v165 = i1354180a3ebe8240(cx, fp.wrapping_add(41984), v115, splat64(a1 as u64), v126, v158, splat64(a7 as u64), a8, a9);
				v166 = lo::<1, 2>(v165);
				v168 = lo::<1, 2>(shr64(v165, (32u64 as u32) % 64));
				v169 = ibf1d208695c2c189(cx, fp.wrapping_add(41984), v115, v126, v168, v166);
				(v176, v177, v178) = (v115, v169, splat(0u32 as u32));
				'l25: loop {
					'b34: {
						v179 = any(&v176);
						if v179 {
							v185 = cne_r(v177, splat(4294967295u32 as u32));
							v186 = and_r(v176, v185);
							v187 = any(&v186);
							if v187 {
								'b45: {
									v190 = i908397a2f22d85a2(cx, fp.wrapping_add(41984), v186, splat64(a1 as u64), v126, v158, splat64(a7 as u64), a8, a9, v177);
									v191 = v190;
									v192 = and_r(v186, v191);
									v193 = any(&v192);
									if v193 {
										'b51: {
											if ((a11 != 0u64)) {
												ie673b77202252c12(cx, fp.wrapping_add(41984), v192, a7, a8, a11, add_r(a12, v178), splat((1i64 as i32) as u32), v164, v177);
												break 'b51;
											} else {
												break 'b51;
											}
										}
										v208 = bsl_r(v192, add_r(v178, splat(1u32 as u32)), v178);
										v199 = v208;
										break 'b45;
									} else {
										v199 = v178;
										break 'b45;
									}
								}
								v200 = bic_r(v186, v113);
								v201 = any(&v200);
								if v201 {
									v210 = id6d75f2695c8a35a(cx, fp.wrapping_add(41984), v200, v126, v168, v166, v177);
									(v176, v177, v178) = (v200, v210, v199);
									continue 'l25;
								} else {
									v181 = v199;
									break 'b34;
								}
							} else {
								v181 = v178;
								break 'b34;
							}
						} else {
							v181 = v178;
							break 'b34;
						}
					}
					v182 = bsl_r(v115, v181, v114);
					v106 = v182;
					break 'b13;
				}
			} else {
				v106 = v114;
				break 'b13;
			}
		} else {
			v106 = splat(v73 as u32);
			break 'b13;
		}
	}
	return v106;
}

/// `merge_seal_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd77db7de8b4e596(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v115: R<1>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<1>;
	let mut v128: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(37376);
	i9698089b3dd3cd53(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 15] as u64);
	core::ptr::copy((v48 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v40 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i87057725da760e23(cx, fp.wrapping_add(27136), v53, v59);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v42)) {
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v53, v103);
							if v105 {
								v128 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v128 as u64) as *mut u8, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 15] as u32);
						idab3b2b4eb1235d3(cx, fp.wrapping_add(20480), v53, v81, v134);
						if v54 {
							v137 = v74.wrapping_add(1u32);
							if v54 {
								if ((v137 < v42)) {
									v74 = v137;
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
		i1ee17035c7f7c3a8(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `sk_few_remove`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe07842d751779da(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: i64) -> R<2> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v19: R<1>;
	let mut v20: u32;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v23: u64;
	let mut v26: u64;
	let mut v28: i64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v38: R<1>;
	let mut v44: u64;
	let mut v45: i64;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v55: R<2>;
	let mut v56: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v59: i64;
	let mut v74: u32;
	let mut v64: i64;
	let mut v65: i64;
	let mut v68: i64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v70: i64;
	let mut v71: R<2>;
	let mut v72: R<1>;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v13 = 0i64;
		v15 = a0.wrapping_add(16u64);
		v16 = (((v15 as u64)) as *const u64).read_unaligned();
		if ((0u64 < v16)) {
			(v19, v20, v21, v22) = (v3, 0u32, v8, splat64(v13 as u64));
			'l3: loop {
				'b9: {
					v23 = a0.wrapping_add(1360u64);
					v26 = v23.wrapping_add((((v20 as u64)).wrapping_mul(16u64)));
					v28 = (((base_on(&v19, (v26.wrapping_add(0u64) as u64)) as u64)) as *const i64).read_unaligned();
					v30 = ne64(splat64(v28 as u64), a1);
					v31 = and_r(v19, v30);
					v32 = bic_r(v19, v31);
					v33 = bic_r(v32, v21);
					v34 = any(&v33);
					if v34 {
						v44 = v26.wrapping_add(8u64);
						v45 = (((v44 as u64)) as *const i64).read_unaligned();
						if ((v45 <= (0i64 as i64))) {
							v55 = bsl_w(v33, splat64((((-1i64 as i32) as i64)) as u64), v22);
							v56 = orr_r(v21, v33);
							(v49, v50) = (v56, v55);
							break 'b9;
						} else {
							if v34 {
								'b18: {
									v59 = (((v44 as u64)) as *const i64).read_unaligned();
									if ((v59.wrapping_sub(a2) > (0i64 as i64))) {
										v64 = (((v44 as u64)) as *const i64).read_unaligned();
										v65 = v64.wrapping_sub(a2);
										v68 = v65;
										break 'b18;
									} else {
										v68 = (0i64 as i64);
										break 'b18;
									}
								}
								(((v44 as u64)) as *mut i64).write_unaligned(v68);
								v70 = (((v44 as u64)) as *const i64).read_unaligned();
								v71 = bsl_w(v33, splat64(v70 as u64), v22);
								v72 = orr_r(v21, v33);
								(v49, v50) = (v72, v71);
								break 'b9;
							} else {
								(v49, v50) = (v21, v22);
								break 'b9;
							}
						}
					} else {
						(v49, v50) = (v21, v22);
						break 'b9;
					}
				}
				v51 = bic_r(v19, v49);
				v52 = any(&v51);
				if v52 {
					v74 = v20.wrapping_add(1u32);
					if v52 {
						v77 = (v74 as u64);
						v78 = (((v15 as u64)) as *const u64).read_unaligned();
						if ((v77 < v78)) {
							(v19, v20, v21, v22) = (v51, v74, v49, v50);
							continue 'l3;
						} else {
							(v36, v37) = (v49, v50);
							break 'b4;
						}
					} else {
						(v36, v37) = (v49, v50);
						break 'b4;
					}
				} else {
					(v36, v37) = (v49, v50);
					break 'b4;
				}
			}
		} else {
			(v36, v37) = (v8, splat64(v13 as u64));
			break 'b4;
		}
	}
	v38 = bic_r(v3, v36);
	return bsl_w(v38, splat64((((-1i64 as i32) as i64)) as u64), v37);
}

/// `house_probe_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe1d66796b2832ad(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v9: R<1>;
	let mut v57: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v61: u64;
	let mut v62: u64;
	let mut v65: R<2>;
	let mut v66: u64;
	let mut v68: u32;
	let mut v72: u32;
	let mut v76: u64;
	let mut v79: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u32;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v94: u64;
	let mut v99: u32;
	let mut v100: bool;
	let mut v114: R<1>;
	let mut v111: u32;
	let mut v112: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v118: u32;
	let mut v127: R<1>;
	let mut v123: u32;
	let mut v125: R<1>;
	let mut v131: u64;
	let mut v133: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: u64;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v150: u32;
	let mut v128: R<1>;
	let mut v155: u32;
	let mut v157: u32;
	let mut v159: u32;
	let mut v164: u32;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v171: R<1>;
	let mut v180: u64;
	let mut v181: u32;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v172: u32;
	let mut v190: R<1>;
	let mut v193: u64;
	let mut v194: u32;
	let mut v200: u32;
	let mut v203: u32;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v213: u64;
	let mut v214: u32;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: u64;
	let mut v224: u64;
	let mut v227: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v234: R<1>;
	let mut v235: R<2>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v241: u32;
	let mut v243: R<1>;
	let mut v244: u32;
	let mut v245: R<1>;
	let mut v248: R<2>;
	let mut v290: R<1>;
	let mut v292: R<2>;
	let mut v293: R<1>;
	let mut v255: u32;
	let mut v263: u32;
	let mut v298: R<2>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v264: u32;
	let mut v265: R<2>;
	let mut v269: u64;
	let mut v270: R<1>;
	let mut v303: u32;
	let mut v280: u32;
	v9 = k;
	v57 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v59 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3 as u64)) as *const u32).read_unaligned();
	v61 = (fp as u64).wrapping_add(8704);
	v62 = (fp as u64).wrapping_add(47104);
	i9698089b3dd3cd53(cx, fp.wrapping_add(30208), v9, v61.wrapping_sub(v62));
	v65 = fla((fp as u64).wrapping_add(8704), 176);
	v66 = (l64(v65)[first(&v9) & 15] as u64);
	core::ptr::copy((v66 as u64) as *const u8, (v61 as u64) as *mut u8, 176);
	v68 = iaa5f307f01ec3341(cx, fp.wrapping_add(30208), v9, a29);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v72 = id1ba8af78dbc54b1(cx, fp.wrapping_add(30208), v9, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v57) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v59) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v88 = a29.wrapping_sub(v72);
			v90 = ceq_r(a30, splat(0u32 as u32));
			v91 = and_r(v9, v90);
			v92 = any(&v91);
			if v92 {
				'b8: {
					v94 = a27.wrapping_add(0u64);
					v99 = (((v86.wrapping_add((((0u32.wrapping_add(v60) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v100 = (v88 >= v99);
					if v100 {
						v114 = splat(if v100 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v111 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v112 = (v111 != 0u32);
							if v112 {
								v127 = splat(if v112 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v123 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v125 = bsl_r(v91, splat(if ((v123 != 0u32)) { u32::MAX } else { 0 }), splat(if v112 { u32::MAX } else { 0 }));
								v127 = v125;
								break 'b13;
							}
						}
						v128 = bsl_r(v91, v127, splat(if v100 { u32::MAX } else { 0 }));
						v114 = v128;
						break 'b8;
					}
				}
				v115 = v114;
				v116 = bic_r(v91, v115);
				v118 = (words1(bsl_r(v116, splat(0u32 as u32), splat(1u32 as u32)))[first(&v91) & 15] as u32);
				(((v94 as u64)) as *mut u32).write_unaligned(v118);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v105 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v106 = (v105 != 0u32);
		if v106 {
			return ;
		} else {
			'b16: {
				v131 = (fp as u64).wrapping_add(20992);
				core::ptr::copy((v79 as u64) as *const u8, (v131 as u64) as *mut u8, 144);
				v133 = (fp as u64).wrapping_add(30464);
				core::ptr::copy((v61 as u64) as *const u8, (v133 as u64) as *mut u8, 176);
				v136 = (((v76.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v137 = i69bb0c54529c180e(cx, fp.wrapping_add(36864), v9, v133, v136);
				v138 = (((v79 as u64)) as *const u64).read_unaligned();
				v140 = v137.wrapping_add(((v138 as u64)));
				v142 = (((v76.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v143 = i69bb0c54529c180e(cx, fp.wrapping_add(30208), v9, v61, v142);
				v145 = (((v76.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v146 = i69bb0c54529c180e(cx, fp.wrapping_add(30208), v9, v61, v145);
				v148 = (((v140.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v150 = (((v140.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v148 < v150)) {
					v155 = v148;
					break 'b16;
				} else {
					v155 = v150;
					break 'b16;
				}
			}
			'b19: {
				v157 = (((v146.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v159 = (((v146.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v157 < v159)) {
					v164 = v157;
					break 'b19;
				} else {
					v164 = v159;
					break 'b19;
				}
			}
			(v166, v167, v168) = (v9, a30, splat(0u32 as u32));
			'l20: loop {
				'b25: {
					v169 = any(&v166);
					if v169 {
						v175 = clt_r(v167, splat(v155 as u32));
						v176 = and_r(v166, v175);
						v177 = any(&v176);
						if v177 {
							v180 = (fp as u64).wrapping_add(21000);
							v181 = (((v180 as u64)) as *const u32).read_unaligned();
							v182 = ib201aa3bd975324d(cx, fp.wrapping_add(30208), v176, v61, v143, v146, splat(v164 as u32), v181, v167);
							v183 = v182;
							v184 = bic_r(v176, v183);
							v187 = bsl_r(v176, add_r(v168, bsl_r(v184, splat(0u32 as u32), splat(1u32 as u32))), v168);
							if v177 {
								v190 = add_r(v167, splat(a31 as u32));
								(v166, v167, v168) = (v176, v190, v187);
								continue 'l20;
							} else {
								v171 = v187;
								break 'b25;
							}
						} else {
							v171 = v168;
							break 'b25;
						}
					} else {
						v171 = v168;
						break 'b25;
					}
				}
				'b30: {
					v172 = i5c351b337da47a6e(cx, fp.wrapping_add(30208), v9, v171, a30, a31, a27);
					if v92 {
						v193 = a28.wrapping_add(0u64);
						v194 = i373146bebd102060(cx, fp.wrapping_add(30208), v91, v146, v172);
						(((v193 as u64)) as *mut u32).write_unaligned(v194);
						break 'b30;
					} else {
						break 'b30;
					}
				}
				v200 = (((a28.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((0u32 < v155)) {
					(v203, v204) = (0u32, splat(0u32 as u32));
					'l33: loop {
						'b36: {
							v205 = add_r(splat(v203 as u32), a30);
							v206 = clt_r(v205, splat(v155 as u32));
							v207 = v206;
							v208 = and_r(v9, v207);
							v209 = any(&v208);
							if v209 {
								v213 = (fp as u64).wrapping_add(21000);
								v214 = (((v213 as u64)) as *const u32).read_unaligned();
								v215 = ie1f338f7f0ed72c0(cx, fp.wrapping_add(30208), v208, v61, v143, v146, v164, v214, v205);
								v216 = bsl_r(v208, v215, v206);
								v219 = v216;
								break 'b36;
							} else {
								v219 = v206;
								break 'b36;
							}
						}
						'b41: {
							v220 = v219;
							v221 = bic_r(v9, v220);
							v222 = bsl_r(v221, splat(0u32 as u32), splat(1u32 as u32));
							v223 = (fp as u64).wrapping_add(28416);
							v224 = (fp as u64).wrapping_add(33280);
							i2b706c2eb3b712eb(cx, fp.wrapping_add(30208), v9, v222, a30, a31, a27, v223.wrapping_sub(v224));
							v227 = cne_r(v222, splat(0u32 as u32));
							v230 = and_r(v227, splat(if ((v200 != 4294967295u32)) { u32::MAX } else { 0 }));
							v231 = and_r(v9, v230);
							v232 = any(&v231);
							if v232 {
								'b43: {
									v234 = add_r(splat(v200 as u32), v204);
									v235 = fla((fp as u64).wrapping_add(28416), 8);
									v236 = ld_u32(((fp as u64).wrapping_add(28416)) as *const u8, iota(0), 8);
									v237 = add_r(v234, v236);
									if v232 {
										v241 = 0u32;
										'l42: loop {
											v243 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v205));
											v244 = 8u32.wrapping_mul(v241);
											v245 = add_r(v243, splat(v244 as u32));
											v248 = ld_u64((0u64.wrapping_add((v143 as u64))) as *const u8, ix_on(v231, v245), 1);
											iae80923a60e92691(cx, fp.wrapping_add(30208), v231, v146, v237, splat(v241 as u32), v248);
											if v232 {
												v255 = v241.wrapping_add(1u32);
												if v232 {
													if ((v255 < 4u32)) {
														v241 = v255;
														continue 'l42;
													} else {
														break 'b43;
													}
												} else {
													break 'b43;
												}
											} else {
												break 'b43;
											}
										}
									} else {
										break 'b43;
									}
								}
								'b54: {
									if v232 {
										v263 = 0u32;
										'l53: loop {
											v264 = 4u32.wrapping_add(v263);
											v265 = ide2349571c0550cb(cx, fp.wrapping_add(30208), v231, v140, v205, v263);
											iae80923a60e92691(cx, fp.wrapping_add(30208), v231, v146, v237, splat(v264 as u32), v265);
											if v232 {
												v280 = v263.wrapping_add(1u32);
												if v232 {
													if ((v280 < 3u32)) {
														v263 = v280;
														continue 'l53;
													} else {
														break 'b54;
													}
												} else {
													break 'b54;
												}
											} else {
												break 'b54;
											}
										}
									} else {
										break 'b54;
									}
								}
								v269 = (((v146.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v270 = mul_r(splat(4u32 as u32), v237);
								{ let i = words1(v270); stj_u32(v231, splat((1i64 as i32) as u32), |j| ((0u64.wrapping_add((v269 as u64)).wrapping_add((v146 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								i3ade39fb2924df88(cx, fp.wrapping_add(31744), v231, v146, v237, splat((1i64 as i32) as u32));
								break 'b41;
							} else {
								break 'b41;
							}
						}
						'b50: {
							if v209 {
								v290 = add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v205)), splat(32u32 as u32));
								v292 = add64(splat64(v143 as u64), cat_w(v290, R([vdupq_n_u32(0); 1])));
								v293 = bic_r(v208, v230);
								{ let i = words1(v290); stj_u32(v208, bsl_r(v293, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v143 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b50;
							} else {
								break 'b50;
							}
						}
						v298 = fla((fp as u64).wrapping_add(28420), 8);
						v299 = ld_u32(((fp as u64).wrapping_add(28420)) as *const u8, iota(0), 8);
						v300 = add_r(v204, v299);
						v301 = any(&v9);
						if v301 {
							v303 = v203.wrapping_add(a31);
							if v301 {
								if ((v303 < v155)) {
									(v203, v204) = (v303, v300);
									continue 'l33;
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
		}
	}
}

/// `consolidate_passes_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe22f4f9c57cac38(cx: Cx) {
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
	ib8dfb8bbc7eda750(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_cell`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe2a4b8550816839(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v77: R<1>;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: u64;
	let mut v97: u64;
	let mut v98: u64;
	let mut v99: u64;
	let mut v100: R<1>;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v118: u64;
	let mut v119: u64;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: R<1>;
	let mut v124: R<2>;
	let mut v125: R<1>;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v143: u64;
	let mut v144: u64;
	let mut v145: u64;
	let mut v146: u64;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: i64;
	let mut v158: R<2>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v173: R<1>;
	let mut v179: R<1>;
	let mut v182: R<1>;
	let mut v184: R<2>;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v189: R<2>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v199: u64;
	let mut v200: u64;
	let mut v201: u64;
	let mut v202: u64;
	let mut v203: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: i64;
	let mut v212: bool;
	let mut v215: R<1>;
	let mut v216: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v224: R<2>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v225: R<2>;
	let mut v226: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v236: u64;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v243: R<2>;
	let mut v244: R<1>;
	let mut v247: R<1>;
	let mut v248: R<2>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v259: R<2>;
	let mut v291: u64;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v271: R<1>;
	let mut v272: R<2>;
	let mut v278: u64;
	let mut v280: R<1>;
	let mut v285: R<1>;
	let mut v287: R<2>;
	let mut v288: R<1>;
	let mut v273: R<1>;
	let mut v275: R<2>;
	'b5: {
		v2 = k;
		v31 = ceq_r(a5, splat(0u32 as u32));
		v32 = and_r(v2, v31);
		v33 = bic_r(v2, v32);
		v34 = any(&v33);
		if v34 {
			'b6: {
				v37 = ceq_r(a3, splat(6u32 as u32));
				v38 = and_r(v33, v37);
				v39 = any(&v38);
				if v39 {
					v45 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
					v47 = ceq_r(a5, splat(1u32 as u32));
					v48 = bic_r(v38, v47);
					v49 = bsl_r(v48, splat(324u32 as u32), splat(320u32 as u32));
					v52 = ldg_u32_o((0u64.wrapping_add((v45 as u64))) as *const u8, ix_on(v38, v49), 1);
					v54 = bsl_w(v38, cat_w(v52, R([vdupq_n_u32(0); 1])), a2);
					v55 = orr_r(v32, v38);
					(v58, v59) = (v55, v54);
					break 'b6;
				} else {
					(v58, v59) = (v32, a2);
					break 'b6;
				}
			}
			v60 = bic_r(v33, v58);
			v61 = any(&v60);
			if v61 {
				'b11: {
					v63 = cle_r(a3, splat(1u32 as u32));
					v64 = ceq_r(a5, splat(2u32 as u32));
					v66 = and_r(v63, v64);
					v67 = and_r(v60, v66);
					v68 = any(&v67);
					if v68 {
						v71 = i6960f3051328fa9a(cx, fp.wrapping_add(3584), v67, a1, a4);
						v74 = add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), and_r(v71, splat(65535u32 as u32))));
						v77 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v67, v74), 1);
						v79 = bsl_w(v67, cat_w(v77, R([vdupq_n_u32(0); 1])), v59);
						v80 = orr_r(v58, v67);
						(v83, v84) = (v80, v79);
						break 'b11;
					} else {
						(v83, v84) = (v58, v59);
						break 'b11;
					}
				}
				v85 = bic_r(v60, v83);
				v86 = any(&v85);
				if v86 {
					'b16: {
						v88 = ceq_r(a3, splat(0u32 as u32));
						v89 = ceq_r(a5, splat(3u32 as u32));
						v91 = and_r(v88, v89);
						v92 = and_r(v85, v91);
						v93 = any(&v92);
						if v93 {
							v96 = a1.wrapping_add(8u64);
							v97 = (((v96 as u64)) as *const u64).read_unaligned();
							v98 = a1.wrapping_add(40u64);
							v99 = (((v96 as u64)) as *const u64).read_unaligned();
							v100 = i2613744e6e44d387(cx, fp.wrapping_add(2560), v92, v97, v98, v99, a4);
							v102 = bsl_w(v92, cat_w(v100, R([vdupq_n_u32(0); 1])), v84);
							v103 = orr_r(v83, v92);
							(v106, v107) = (v103, v102);
							break 'b16;
						} else {
							(v106, v107) = (v83, v84);
							break 'b16;
						}
					}
					v108 = bic_r(v85, v106);
					v109 = any(&v108);
					if v109 {
						'b21: {
							v113 = and_r(v88, ceq_r(a5, splat(4u32 as u32)));
							v114 = and_r(v108, v113);
							v115 = any(&v114);
							if v115 {
								v118 = a1.wrapping_add(8u64);
								v119 = (((v118 as u64)) as *const u64).read_unaligned();
								v120 = a1.wrapping_add(40u64);
								v121 = (((v118 as u64)) as *const u64).read_unaligned();
								v122 = i10b69ca526ab63a9(cx, fp.wrapping_add(2560), v114, v119, v120, v121, a4);
								v124 = bsl_w(v114, cat_w(v122, R([vdupq_n_u32(0); 1])), v107);
								v125 = orr_r(v106, v114);
								(v128, v129) = (v125, v124);
								break 'b21;
							} else {
								(v128, v129) = (v106, v107);
								break 'b21;
							}
						}
						v130 = bic_r(v108, v128);
						v131 = any(&v130);
						if v131 {
							'b26: {
								v133 = ceq_r(a3, splat(2u32 as u32));
								v134 = ceq_r(a3, splat(3u32 as u32));
								v135 = orr_r(v133, v134);
								v138 = and_r(v135, ceq_r(a5, splat(1u32 as u32)));
								v139 = and_r(v130, v138);
								v140 = any(&v139);
								if v140 {
									v143 = a1.wrapping_add(8u64);
									v144 = (((v143 as u64)) as *const u64).read_unaligned();
									v145 = a1.wrapping_add(40u64);
									v146 = (((v143 as u64)) as *const u64).read_unaligned();
									v147 = iae6872fdb7824788(cx, fp.wrapping_add(4096), v139, v144, splat64(v145 as u64), v146, a4);
									v149 = ceq_r(v147, splat(4294967295u32 as u32));
									v150 = bic_r(v139, v149);
									v151 = bsl_r(v150, v147, splat(4294967295u32 as u32));
									v153 = ceq_r(v151, splat(4294967295u32 as u32));
									v154 = bic_r(v139, v153);
									v155 = ((-1i64 as i32) as i64);
									v158 = bsl_w(v139, bsl_w(v154, cat_w(v151, R([vdupq_n_u32(0); 1])), splat64(v155 as u64)), v129);
									v159 = orr_r(v128, v139);
									(v162, v163) = (v159, v158);
									break 'b26;
								} else {
									(v162, v163) = (v128, v129);
									break 'b26;
								}
							}
							v164 = bic_r(v130, v162);
							v165 = any(&v164);
							if v165 {
								'b31: {
									v168 = and_r(v133, v64);
									v169 = and_r(v164, v168);
									v170 = any(&v169);
									if v170 {
										v173 = i6960f3051328fa9a(cx, fp.wrapping_add(3584), v169, a1, a4);
										v179 = add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(111u32 as u32), R([{ let r = 0usize; vshlq_u32(and_r(v173, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]))));
										v182 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v169, v179), 1);
										v184 = bsl_w(v169, cat_w(v182, R([vdupq_n_u32(0); 1])), v163);
										v185 = orr_r(v162, v169);
										(v188, v189) = (v185, v184);
										break 'b31;
									} else {
										(v188, v189) = (v162, v163);
										break 'b31;
									}
								}
								v190 = bic_r(v164, v188);
								v191 = any(&v190);
								if v191 {
									'b38: {
										v194 = and_r(v134, v89);
										v195 = and_r(v190, v194);
										v196 = any(&v195);
										if v196 {
											'b39: {
												v199 = a1.wrapping_add(8u64);
												v200 = (((v199 as u64)) as *const u64).read_unaligned();
												v201 = a1.wrapping_add(40u64);
												v202 = (((v199 as u64)) as *const u64).read_unaligned();
												v203 = iae6872fdb7824788(cx, fp.wrapping_add(4096), v195, v200, splat64(v201 as u64), v202, a4);
												v205 = ceq_r(v203, splat(4294967295u32 as u32));
												v206 = bic_r(v195, v205);
												v207 = bsl_r(v206, v203, splat(4294967295u32 as u32));
												v209 = ceq_r(v207, splat(4294967295u32 as u32));
												v210 = bic_r(v195, v209);
												v211 = ((-1i64 as i32) as i64);
												v212 = any(&v210);
												if v212 {
													v220 = i589edbd0183339e5(cx, fp.wrapping_add(2560), v210, a1, v207, a4);
													v221 = bsl_w(v210, v220, splat64(v211 as u64));
													v224 = v221;
													break 'b39;
												} else {
													v224 = splat64(v211 as u64);
													break 'b39;
												}
											}
											v225 = bsl_w(v195, v224, v189);
											v226 = orr_r(v188, v195);
											(v215, v216) = (v226, v225);
											break 'b38;
										} else {
											(v215, v216) = (v188, v189);
											break 'b38;
										}
									}
									v217 = bic_r(v190, v215);
									v218 = any(&v217);
									if v218 {
										'b44: {
											v230 = and_r(ceq_r(a3, splat(4u32 as u32)), v64);
											v231 = and_r(v217, v230);
											v232 = any(&v231);
											if v232 {
												v236 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
												v238 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4));
												v241 = ldg_u32_o((0u64.wrapping_add((v236 as u64))) as *const u8, ix_on(v231, v238), 1);
												v243 = bsl_w(v231, cat_w(v241, R([vdupq_n_u32(0); 1])), v216);
												v244 = orr_r(v215, v231);
												(v247, v248) = (v244, v243);
												break 'b44;
											} else {
												(v247, v248) = (v215, v216);
												break 'b44;
											}
										}
										v249 = bic_r(v217, v247);
										v250 = any(&v249);
										if v250 {
											'b51: {
												v254 = and_r(ceq_r(a3, splat(5u32 as u32)), v64);
												v255 = and_r(v249, v254);
												v256 = any(&v255);
												if v256 {
													v259 = fla((fp as u64).wrapping_add(1536), 4);
													v291 = (fp as u64).wrapping_add(1536);
													{ let v: R<2> = splat64((0i64 as i64) as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v255, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v255, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
													v261 = i75fa1ea53860148e(cx, fp.wrapping_add(2560), v255, splat64(a1 as u64), a4, v291);
													v262 = v261;
													v263 = and_r(v255, v262);
													v264 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
													v265 = bsl_w(v263, v264, v248);
													v266 = orr_r(v247, v263);
													v267 = bic_r(v255, v266);
													v268 = any(&v267);
													if v268 {
														v278 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
														v280 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4));
														v285 = ldg_u32_o((0u64.wrapping_add(4u64).wrapping_add((v278 as u64))) as *const u8, ix_on(v267, v280), 1);
														v287 = bsl_w(v267, cat_w(v285, R([vdupq_n_u32(0); 1])), v265);
														v288 = orr_r(v266, v267);
														(v271, v272) = (v288, v287);
														break 'b51;
													} else {
														(v271, v272) = (v266, v265);
														break 'b51;
													}
												} else {
													(v271, v272) = (v247, v248);
													break 'b51;
												}
											}
											v273 = bic_r(v249, v271);
											v275 = bsl_w(v273, cat_w(a4, R([vdupq_n_u32(0); 1])), v272);
											v42 = v275;
											break 'b5;
										} else {
											v42 = v248;
											break 'b5;
										}
									} else {
										v42 = v216;
										break 'b5;
									}
								} else {
									v42 = v189;
									break 'b5;
								}
							} else {
								v42 = v163;
								break 'b5;
							}
						} else {
							v42 = v129;
							break 'b5;
						}
					} else {
						v42 = v107;
						break 'b5;
					}
				} else {
					v42 = v84;
					break 'b5;
				}
			} else {
				v42 = v59;
				break 'b5;
			}
		} else {
			v42 = a2;
			break 'b5;
		}
	}
	return v42;
}

/// `probe_open_below`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe52b9cfe261a1bc(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v9: R<1>;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: u64;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: bool;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v101: R<2>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: R<2>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v76: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v130: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v141: bool;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<2>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v242: u32;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v245: bool;
	let mut v169: bool;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v258: R<2>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v265: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v273: R<2>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v281: R<1>;
	let mut v284: R<1>;
	let mut v285: u32;
	let mut v286: R<1>;
	let mut v196: bool;
	let mut v287: bool;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: bool;
	let mut v289: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<2>;
	let mut v220: R<2>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v305: R<2>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v312: R<2>;
	let mut v314: u64;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v290: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v324: u32;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: bool;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: bool;
	let mut v344: bool;
	let mut v420: u32;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v349: R<2>;
	let mut v351: R<1>;
	let mut v352: R<2>;
	let mut v353: R<1>;
	let mut v356: R<2>;
	let mut v359: R<1>;
	let mut v367: R<2>;
	let mut v371: R<1>;
	let mut v376: R<1>;
	let mut v377: R<2>;
	let mut v378: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: bool;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: bool;
	let mut v396: R<1>;
	let mut v398: R<2>;
	let mut v400: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: R<2>;
	let mut v409: R<2>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	'b5: {
		v9 = k;
		v35 = (l64(a0)[first(&v9) & 15] as u64);
		v37 = eq64(a0, splat64(v35 as u64));
		v38 = bic_r(v9, v37);
		v39 = (l64(a1)[first(&v9) & 15] as u64);
		v41 = eq64(a1, splat64(v39 as u64));
		v42 = bic_r(v9, v41);
		v43 = orr_r(v38, v42);
		v44 = any(&v43);
		if v44 {
			v46 = add64(a0, splat64(352u64 as u64));
			v47 = lda_u32(v46, v9);
			v49 = ceq_r(v47, splat(4294967295u32 as u32));
			v50 = and_r(v9, v49);
			v51 = bic_r(v9, v50);
			v52 = any(&v51);
			if v52 {
				v59 = lda_u32(add64(a0, splat64(304u64 as u64)), v51);
				(v62, v63) = (v51, splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v64 = any(&v62);
						if v64 {
							'b12: {
								v88 = clt_r(v63, v59);
								v89 = v88;
								v90 = and_r(v62, v89);
								v92 = lda_u32(add64(a1, splat64(56u64 as u64)), v90);
								v94 = and_r(v88, clt_r(v63, v92));
								v95 = v94;
								v96 = and_r(v62, v95);
								v97 = any(&v96);
								if v97 {
									v101 = lda_u64(add64(a1, splat64(24u64 as u64)), v96);
									v104 = lda_u8(add64(v101, cat_w(v63, R([vdupq_n_u32(0); 1]))), v96);
									v105 = v104;
									v107 = lda_u64(add64(a0, splat64(280u64 as u64)), v96);
									v114 = bsl_r(v96, ceq_r(v105, and_r((lo::<1, 2>(shrv64(v107, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v63), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v94);
									v117 = v114;
									break 'b12;
								} else {
									v117 = v94;
									break 'b12;
								}
							}
							v118 = v117;
							v119 = and_r(v62, v118);
							v120 = any(&v119);
							if v120 {
								v123 = bsl_r(v119, add_r(v63, splat(1u32 as u32)), v63);
								v124 = bic_r(v119, v50);
								(v62, v63) = (v124, v123);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					'b18: {
						v66 = ceq_r(v63, v59);
						v67 = v66;
						v68 = and_r(v51, v67);
						v70 = lda_u32(add64(a1, splat64(56u64 as u64)), v68);
						v72 = and_r(v66, clt_r(v59, v70));
						v73 = v72;
						v74 = and_r(v51, v73);
						v76 = lda_u64(add64(a1, splat64(24u64 as u64)), v74);
						v79 = lda_u8_o(add64(v76, cat_w(v59, R([vdupq_n_u32(0); 1]))), v74);
						v80 = v79;
						v81 = lda_u32(v46, v74);
						v84 = and_r(v72, ceq_r(v80, v81));
						v85 = and_r(v51, v84);
						v86 = any(&v85);
						if v86 {
							v128 = lda_u32(add64(a1, splat64(44u64 as u64)), v85);
							v129 = add64(a1, splat64(48u64 as u64));
							v130 = lda_u32(v129, v85);
							(v138, v139, v140) = (v85, v128, v130);
							'l17: loop {
								'b25: {
									v141 = any(&v138);
									if v141 {
										v148 = clt_r(v139, v140);
										v149 = and_r(v138, v148);
										v150 = any(&v149);
										if v150 {
											v154 = R([{ let r = 0usize; vshlq_u32(add_r(v139, v140).0[r], vdupq_n_s32(-1)) }]);
											v155 = i6cf5806950822d06(cx, fp.wrapping_add(5632), v149, a0, a1, v154, v59);
											v157 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v155.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
											v158 = and_r(v149, v157);
											v159 = bic_r(v149, v157);
											v161 = bsl_r(v158, add_r(v154, splat(1u32 as u32)), v139);
											v162 = bsl_r(v159, v154, v140);
											v163 = bic_r(v149, v50);
											(v138, v139, v140) = (v163, v161, v162);
											continue 'l17;
										} else {
											break 'b25;
										}
									} else {
										break 'b25;
									}
								}
								v143 = bic_r(v85, v50);
								v144 = lda_u32(v129, v143);
								v145 = bsl_r(v143, v144, v140);
								(v166, v167, v168) = (v143, v139, v145);
								'l27: loop {
									'b37: {
										v169 = any(&v166);
										if v169 {
											v175 = clt_r(v167, v168);
											v176 = and_r(v166, v175);
											v177 = any(&v176);
											if v177 {
												v181 = R([{ let r = 0usize; vshlq_u32(add_r(v167, v168).0[r], vdupq_n_s32(-1)) }]);
												v182 = i6cf5806950822d06(cx, fp.wrapping_add(5632), v176, a0, a1, v181, v59);
												v184 = R([{ let r = 0usize; vcleq_s32(vreinterpretq_s32_u32(v182.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
												v185 = and_r(v176, v184);
												v186 = bic_r(v176, v184);
												v188 = bsl_r(v185, add_r(v181, splat(1u32 as u32)), v167);
												v189 = bsl_r(v186, v181, v168);
												v190 = bic_r(v176, v50);
												(v166, v167, v168) = (v190, v188, v189);
												continue 'l27;
											} else {
												break 'b37;
											}
										} else {
											break 'b37;
										}
									}
									v171 = bsl_r(v143, v139, v167);
									v172 = bsl_r(v143, v167, v168);
									(v193, v194, v195) = (v143, v171, v172);
									'l40: loop {
										'b48: {
											v196 = any(&v193);
											if v196 {
												v210 = clt_r(v194, v195);
												v211 = and_r(v193, v210);
												v212 = any(&v211);
												if v212 {
													v216 = R([{ let r = 0usize; vshlq_u32(add_r(v194, v195).0[r], vdupq_n_s32(-1)) }]);
													v217 = lda_u32(v46, v211);
													v218 = i6bfd011167bd04bb(cx, fp.wrapping_add(5632), v211, a1, v216, v217);
													v220 = lda_u64(add64(a0, splat64(360u64 as u64)), v211);
													v222 = lt64s(v218, v220);
													v223 = and_r(v211, v222);
													v224 = bic_r(v211, v222);
													v226 = bsl_r(v223, add_r(v216, splat(1u32 as u32)), v194);
													v227 = bsl_r(v224, v216, v195);
													v228 = bic_r(v211, v50);
													(v193, v194, v195) = (v228, v226, v227);
													continue 'l40;
												} else {
													break 'b48;
												}
											} else {
												break 'b48;
											}
										}
										sta_u32(add64(a0, splat64(320u64 as u64)), v143, splat(0u32 as u32));
										sta_u32(add64(a0, splat64(336u64 as u64)), v143, v59);
										sta_u32(add64(a0, splat64(328u64 as u64)), v143, v139);
										sta_u32(add64(a0, splat64(332u64 as u64)), v143, v194);
										v206 = bsl_r(v143, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
										v207 = orr_r(v50, v143);
										(v133, v134) = (v207, v206);
										break 'b18;
									}
								}
							}
						} else {
							(v133, v134) = (v50, splat(if false { u32::MAX } else { 0 }));
							break 'b18;
						}
					}
					v135 = bic_r(v51, v133);
					v136 = any(&v135);
					if v136 {
						v232 = cne_r(lda_u8(add64(a1, splat64(64u64 as u64)), v135), R([vdupq_n_u32(0); 1]));
						v233 = v232;
						v234 = bic_r(v135, v233);
						v235 = lda_u64(a1, v234);
						v237 = lda_u32_o(add64(v235, splat64(36u64 as u64)), v234);
						v238 = bsl_r(v234, v237, splat(0u32 as u32));
						(v241, v242, v243, v244) = (v135, 0u32, v133, v134);
						'l26: loop {
							'b34: {
								v245 = any(&v241);
								if v245 {
									v253 = clt_r(splat(v242 as u32), v238);
									v254 = and_r(v241, v253);
									v255 = any(&v254);
									if v255 {
										'b41: {
											v258 = ib52a70e6908baee3(cx, fp.wrapping_add(5632), v254, a1, v242);
											v260 = lda_u32(add64(v258, splat64(4u64 as u64)), v254);
											v261 = ceq_r(v260, splat(2u32 as u32));
											v262 = v261;
											v263 = and_r(v254, v262);
											v265 = lda_u32(add64(v258, splat64(0u64 as u64)), v263);
											v267 = and_r(v261, cgt_r(v265, v59));
											v268 = v267;
											v269 = and_r(v254, v268);
											v270 = any(&v269);
											if v270 {
												v273 = add64(v258, splat64(8u64 as u64));
												v277 = lda_u16(add64(v273, cat_w(mul_r(splat(2u32 as u32), v59), R([vdupq_n_u32(0); 1]))), v269);
												v278 = v277;
												v279 = lda_u32(v46, v269);
												v281 = bsl_r(v269, ceq_r(v278, v279), v267);
												(v284, v285, v286) = (v254, 0u32, v281);
												break 'b41;
											} else {
												(v284, v285, v286) = (v254, 0u32, v267);
												break 'b41;
											}
										}
										'l41: loop {
											'b51: {
												v287 = any(&v284);
												if v287 {
													v300 = and_r(clt_r(splat(v285 as u32), v59), v286);
													v301 = and_r(v284, v300);
													v302 = any(&v301);
													if v302 {
														v305 = add64(v258, splat64(8u64 as u64));
														v309 = lda_u16(add64(v305, splat64(((2u32.wrapping_mul(v285) as u64)) as u64)), v301);
														v310 = v309;
														v312 = lda_u64(add64(a0, splat64(280u64 as u64)), v301);
														v314 = (4u32.wrapping_mul(v285) as u64);
														v319 = bsl_r(v301, ceq_r(v310, and_r((lo::<1, 2>(shr64(v312, (v314 as u32) % 64))), splat(15u32 as u32))), v286);
														v320 = bic_r(v301, v243);
														v321 = any(&v320);
														if v321 {
															v324 = v285.wrapping_add(1u32);
															(v284, v285, v286) = (v320, v324, v319);
															continue 'l41;
														} else {
															v289 = v319;
															break 'b51;
														}
													} else {
														v289 = v286;
														break 'b51;
													}
												} else {
													v289 = v286;
													break 'b51;
												}
											}
											'b58: {
												v290 = bic_r(v254, v243);
												v292 = ceq_r(v289, R([vdupq_n_u32(0); 1]));
												v293 = and_r(v290, v292);
												v294 = bic_r(v290, v293);
												v295 = bic_r(v294, v243);
												v296 = any(&v295);
												if v296 {
													'b59: {
														sta_u32(add64(a0, splat64(320u64 as u64)), v295, splat(4u32 as u32));
														v330 = cne_r(v59, splat(0u32 as u32));
														v331 = and_r(v295, v330);
														v332 = bic_r(v295, v330);
														v333 = any(&v331);
														if v333 {
															iff442b9db71cfd3f(cx, fp.wrapping_add(5632), v331, a0, v258);
															break 'b59;
														} else {
															break 'b59;
														}
													}
													'b64: {
														v344 = any(&v332);
														if v344 {
															v346 = lda_u64(a1, v332);
															v347 = v258;
															v349 = sub64(v347, v346);
															v351 = lo::<1, 2>(({ let w0 = l64(v349); let w1 = l64(splat64((1i64 as i64) as u64)); r64({ let mut _o = [0u64; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as i64)) / ((w1[j] as i64))) as u64); j += 1; } _o }) }));
															v352 = add64(a0, splat64(340u64 as u64));
															v353 = add_r(v351, splat(40u32 as u32));
															v356 = cat_w(and_r(v353, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 1]));
															v359 = lda_u32(add64(v346, cat_w(v353, R([vdupq_n_u32(0); 1]))), v332);
															sta_u32(v352, v332, (lo::<1, 2>(add64(v356, mul64(sx64(v359), splat64((4i64 as i64) as u64))))));
															sta_u32(add64(a0, splat64(328u64 as u64)), v332, splat(0u32 as u32));
															v367 = add64(a0, splat64(332u64 as u64));
															v371 = lda_u32(add64(v346, cat_w(add_r(v353, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v332);
															sta_u32(v367, v332, v371);
															break 'b64;
														} else {
															break 'b64;
														}
													}
													v376 = lda_u32(add64(a0, splat64(328u64 as u64)), v295);
													v377 = add64(a0, splat64(332u64 as u64));
													v378 = lda_u32(v377, v295);
													(v380, v381, v382) = (v295, v376, v378);
													'l65: loop {
														'b70: {
															v383 = any(&v380);
															if v383 {
																v390 = clt_r(v381, v382);
																v391 = and_r(v380, v390);
																v392 = any(&v391);
																if v392 {
																	v396 = R([{ let r = 0usize; vshlq_u32(add_r(v381, v382).0[r], vdupq_n_s32(-1)) }]);
																	v398 = lda_u64(add64(a0, splat64(184u64 as u64)), v391);
																	v400 = lda_u32(add64(a0, splat64(340u64 as u64)), v391);
																	v405 = lda_u32(add64(v398, cat_w(add_r(v400, mul_r(splat(4u32 as u32), v396)), R([vdupq_n_u32(0); 1]))), v391);
																	v406 = lda_u32(v46, v391);
																	v407 = i6bfd011167bd04bb(cx, fp.wrapping_add(5632), v391, a1, v405, v406);
																	v409 = lda_u64(add64(a0, splat64(360u64 as u64)), v391);
																	v411 = lt64s(v407, v409);
																	v412 = and_r(v391, v411);
																	v413 = bic_r(v391, v411);
																	v415 = bsl_r(v412, add_r(v396, splat(1u32 as u32)), v381);
																	v416 = bsl_r(v413, v396, v382);
																	v417 = bic_r(v391, v243);
																	(v380, v381, v382) = (v417, v415, v416);
																	continue 'l65;
																} else {
																	break 'b70;
																}
															} else {
																break 'b70;
															}
														}
														sta_u32(v377, v295, v381);
														v386 = bsl_r(v295, splat(if true { u32::MAX } else { 0 }), v244);
														v387 = orr_r(v243, v295);
														(v336, v337) = (v387, v386);
														break 'b58;
													}
												} else {
													(v336, v337) = (v243, v244);
													break 'b58;
												}
											}
											v338 = bic_r(v254, v336);
											v339 = any(&v338);
											if v339 {
												v420 = v242.wrapping_add(1u32);
												(v241, v242, v243, v244) = (v338, v420, v336, v337);
												continue 'l26;
											} else {
												(v247, v248) = (v336, v337);
												break 'b34;
											}
										}
									} else {
										(v247, v248) = (v243, v244);
										break 'b34;
									}
								} else {
									(v247, v248) = (v243, v244);
									break 'b34;
								}
							}
							v249 = bic_r(v135, v247);
							v250 = bsl_r(v249, splat(if false { u32::MAX } else { 0 }), v248);
							v56 = v250;
							break 'b5;
						}
					} else {
						v56 = v134;
						break 'b5;
					}
				}
			} else {
				v56 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v54 = i0a9d64b0b292aa7f(cx, fp.wrapping_add(0), v9, v35, v39);
			v56 = splat(if v54 { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v56;
}

/// `clif_f17_cell`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe68cd73f23d0125(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32, a6: u32, a7: u32) -> u32 {
	let mut v0: R<1>;
	let mut v18: u32;
	let mut v22: u64;
	let mut v23: u32;
	let mut v29: u32;
	let mut v27: u32;
	'b3: {
		v0 = k;
		v18 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v22 = i75facd77699aae80(cx, fp.wrapping_add(5120), v0, a0, a3, 4u32.wrapping_add(a5.wrapping_mul(v18)).wrapping_add(a4), 1u32);
		v23 = (v22 as u32);
		if ((v23 != 255u32)) {
			v29 = v23;
			break 'b3;
		} else {
			v27 = i195a60458c6fa5a8(cx, fp.wrapping_add(3072), v0, a0, a1, a2, a6, a7);
			v29 = v27;
			break 'b3;
		}
	}
	return v29;
}


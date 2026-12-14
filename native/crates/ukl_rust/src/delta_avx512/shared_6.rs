//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_map_count_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i15fe95695933e582(cx: Cx) {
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
	if00df1e02244a2ac(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `intern_made_hash_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i16402297ca30e45b(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v53: R<2>;
	let mut v54: u64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v65: u64;
	let mut v67: u64;
	let mut v80: u32;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v93: u32;
	let mut v94: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v121: R<1>;
	let mut v126: u64;
	let mut v127: u32;
	let mut v132: R<1>;
	let mut v137: u64;
	let mut v138: u64;
	let mut v140: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u32;
	let mut v152: u32;
	let mut v154: u32;
	let mut v157: u32;
	v8 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7680);
	v50 = (fp as u64).wrapping_add(37376);
	i9698089b3dd3cd53(cx, fp.wrapping_add(20480), v8, v49.wrapping_sub(v50));
	v53 = fla((fp as u64).wrapping_add(7680), 176);
	v54 = (l64(v53)[first(&v8) & 15] as u64);
	core::ptr::copy((v54 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v57 = cne_r(a27, splat(0u32 as u32));
	v58 = and_r(v8, v57);
	v59 = bic_r(v8, v58);
	v60 = any(&v59);
	if v60 {
		'b7: {
			if ((v44 == 0u32)) {
				v65 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v49 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
				v67 = i87057725da760e23(cx, fp.wrapping_add(27136), v59, v65);
				if ((v67 != 0u64)) {
					(((v67.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v67.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v67.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v60 {
				if ((0u32 < v46)) {
					v80 = 0u32;
					'l13: loop {
						'b18: {
							v86 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v87 = a4.wrapping_add(v86);
							v88 = a5.wrapping_add(v86);
							v93 = (((v87.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v94 = (v93 != 0u32);
							if v94 {
								'b19: {
									v104 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v105 = (v104 != 0u32);
									if v105 {
										v119 = splat(if v105 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v59, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v121 = bsl_r(v59, ceq_r(v119, R([vdupq_n_u32(0); 1])), splat(if v94 { u32::MAX } else { 0 }));
								v108 = v121;
								break 'b18;
							} else {
								v108 = splat(if v94 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v109 = v108;
							v110 = and_r(v59, v109);
							v111 = any(&v110);
							if v111 {
								v126 = v87.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v127 = (((v126 as u64)) as *const u32).read_unaligned();
								(((v126 as u64)) as *mut u32).write_unaligned(v127.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v132 = bic_r(v59, v109);
							if v111 {
								v137 = a1.wrapping_add((((v80.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v138 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v49 as u64) as *const u8, (v138 as u64) as *mut u8, 176);
								v140 = v137.wrapping_add(0u64);
								v141 = (((v140 as u64)) as *const u32).read_unaligned();
								v142 = i69bb0c54529c180e(cx, fp.wrapping_add(28672), v110, v138, v141);
								v144 = (((v142.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = (((v140 as u64)) as *const u32).read_unaligned();
								v146 = i69bb0c54529c180e(cx, fp.wrapping_add(28672), v110, v138, v145);
								v148 = (((v146.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
								v149 = v144.wrapping_sub(v148);
								v152 = v149;
								break 'b25;
							} else {
								v152 = v43;
								break 'b25;
							}
						}
						v154 = (words1(bsl_r(v132, splat(0u32 as u32), splat(v152 as u32)))[first(&v59) & 15] as u32);
						idab3b2b4eb1235d3(cx, fp.wrapping_add(20480), v59, v87, v154);
						if v60 {
							v157 = v80.wrapping_add(1u32);
							if v60 {
								if ((v157 < v46)) {
									v80 = v157;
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
		i1ee17035c7f7c3a8(cx, fp.wrapping_add(20480), v59);
		return ;
	} else {
		return ;
	}
}

/// `house_probe_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1660936c3fd19e99(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v66: R<2>;
	let mut v67: u64;
	let mut v69: u32;
	let mut v73: u32;
	let mut v77: u64;
	let mut v80: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u32;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v95: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v115: R<1>;
	let mut v112: u32;
	let mut v113: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: u32;
	let mut v128: R<1>;
	let mut v124: u32;
	let mut v126: R<1>;
	let mut v132: u64;
	let mut v134: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: u64;
	let mut v141: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v149: u32;
	let mut v151: u32;
	let mut v129: R<1>;
	let mut v156: u32;
	let mut v158: u32;
	let mut v160: u32;
	let mut v165: u32;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v172: R<1>;
	let mut v181: u64;
	let mut v182: u32;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v173: u32;
	let mut v191: R<1>;
	let mut v194: u64;
	let mut v195: u32;
	let mut v201: u32;
	let mut v204: u32;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v214: u64;
	let mut v215: u32;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: u64;
	let mut v225: u64;
	let mut v228: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v235: R<1>;
	let mut v236: R<2>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v242: u32;
	let mut v244: R<1>;
	let mut v245: u32;
	let mut v246: R<1>;
	let mut v249: R<2>;
	let mut v291: R<1>;
	let mut v293: R<2>;
	let mut v294: R<1>;
	let mut v256: u32;
	let mut v264: u32;
	let mut v299: R<2>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: bool;
	let mut v265: u32;
	let mut v266: R<2>;
	let mut v270: u64;
	let mut v304: u32;
	let mut v281: u32;
	v9 = k;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (fp as u64).wrapping_add(8704);
	v63 = (fp as u64).wrapping_add(47104);
	i9698089b3dd3cd53(cx, fp.wrapping_add(30208), v9, v62.wrapping_sub(v63));
	v66 = fla((fp as u64).wrapping_add(8704), 176);
	v67 = (l64(v66)[first(&v9) & 15] as u64);
	core::ptr::copy((v67 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v69 = iaa5f307f01ec3341(cx, fp.wrapping_add(30208), v9, a29);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v73 = id1ba8af78dbc54b1(cx, fp.wrapping_add(30208), v9, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v60) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v89 = a29.wrapping_sub(v73);
			v91 = ceq_r(a30, splat(0u32 as u32));
			v92 = and_r(v9, v91);
			v93 = any(&v92);
			if v93 {
				'b8: {
					v95 = a27.wrapping_add(0u64);
					v100 = (((v87.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v101 = (v89 >= v100);
					if v101 {
						v115 = splat(if v101 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v112 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v113 = (v112 != 0u32);
							if v113 {
								v128 = splat(if v113 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v124 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v126 = bsl_r(v92, splat(if ((v124 != 0u32)) { u32::MAX } else { 0 }), splat(if v113 { u32::MAX } else { 0 }));
								v128 = v126;
								break 'b13;
							}
						}
						v129 = bsl_r(v92, v128, splat(if v101 { u32::MAX } else { 0 }));
						v115 = v129;
						break 'b8;
					}
				}
				v116 = v115;
				v117 = bic_r(v92, v116);
				v119 = (words1(bsl_r(v117, splat(0u32 as u32), splat(1u32 as u32)))[first(&v92) & 15] as u32);
				(((v95 as u64)) as *mut u32).write_unaligned(v119);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v106 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v107 = (v106 != 0u32);
		if v107 {
			return ;
		} else {
			'b16: {
				v132 = (fp as u64).wrapping_add(20992);
				core::ptr::copy((v80 as u64) as *const u8, (v132 as u64) as *mut u8, 144);
				v134 = (fp as u64).wrapping_add(30464);
				core::ptr::copy((v62 as u64) as *const u8, (v134 as u64) as *mut u8, 176);
				v137 = (((v77.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v138 = i69bb0c54529c180e(cx, fp.wrapping_add(36864), v9, v134, v137);
				v139 = (((v80 as u64)) as *const u64).read_unaligned();
				v141 = v138.wrapping_add(((v139 as u64)));
				v143 = (((v77.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v144 = i69bb0c54529c180e(cx, fp.wrapping_add(30208), v9, v62, v143);
				v146 = (((v77.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v147 = i69bb0c54529c180e(cx, fp.wrapping_add(30208), v9, v62, v146);
				v149 = (((v141.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v151 = (((v141.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v149 < v151)) {
					v156 = v149;
					break 'b16;
				} else {
					v156 = v151;
					break 'b16;
				}
			}
			'b19: {
				v158 = (((v147.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v160 = (((v147.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v158 < v160)) {
					v165 = v158;
					break 'b19;
				} else {
					v165 = v160;
					break 'b19;
				}
			}
			(v167, v168, v169) = (v9, a30, splat(0u32 as u32));
			'l20: loop {
				'b25: {
					v170 = any(&v167);
					if v170 {
						v176 = clt_r(v168, splat(v156 as u32));
						v177 = and_r(v167, v176);
						v178 = any(&v177);
						if v178 {
							v181 = (fp as u64).wrapping_add(21000);
							v182 = (((v181 as u64)) as *const u32).read_unaligned();
							v183 = i9c841f69ff94562d(cx, fp.wrapping_add(30208), v177, v62, v144, v147, splat(v165 as u32), v182, v168);
							v184 = v183;
							v185 = bic_r(v177, v184);
							v188 = bsl_r(v177, add_r(v169, bsl_r(v185, splat(0u32 as u32), splat(1u32 as u32))), v169);
							if v178 {
								v191 = add_r(v168, splat(a31 as u32));
								(v167, v168, v169) = (v177, v191, v188);
								continue 'l20;
							} else {
								v172 = v188;
								break 'b25;
							}
						} else {
							v172 = v169;
							break 'b25;
						}
					} else {
						v172 = v169;
						break 'b25;
					}
				}
				'b30: {
					v173 = i5c351b337da47a6e(cx, fp.wrapping_add(30208), v9, v172, a30, a31, a27);
					if v93 {
						v194 = a28.wrapping_add(0u64);
						v195 = i79f59714e2938714(cx, fp.wrapping_add(30208), v92, v147, v173);
						(((v194 as u64)) as *mut u32).write_unaligned(v195);
						break 'b30;
					} else {
						break 'b30;
					}
				}
				v201 = (((a28.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((0u32 < v156)) {
					(v204, v205) = (0u32, splat(0u32 as u32));
					'l33: loop {
						'b36: {
							v206 = add_r(splat(v204 as u32), a30);
							v207 = clt_r(v206, splat(v156 as u32));
							v208 = v207;
							v209 = and_r(v9, v208);
							v210 = any(&v209);
							if v210 {
								v214 = (fp as u64).wrapping_add(21000);
								v215 = (((v214 as u64)) as *const u32).read_unaligned();
								v216 = iad70366d9fdda3c0(cx, fp.wrapping_add(30208), v209, v62, v144, v147, v165, v215, v206);
								v217 = bsl_r(v209, v216, v207);
								v220 = v217;
								break 'b36;
							} else {
								v220 = v207;
								break 'b36;
							}
						}
						'b41: {
							v221 = v220;
							v222 = bic_r(v9, v221);
							v223 = bsl_r(v222, splat(0u32 as u32), splat(1u32 as u32));
							v224 = (fp as u64).wrapping_add(28416);
							v225 = (fp as u64).wrapping_add(33280);
							i2b706c2eb3b712eb(cx, fp.wrapping_add(30208), v9, v223, a30, a31, a27, v224.wrapping_sub(v225));
							v228 = cne_r(v223, splat(0u32 as u32));
							v231 = and_r(v228, splat(if ((v201 != 4294967295u32)) { u32::MAX } else { 0 }));
							v232 = and_r(v9, v231);
							v233 = any(&v232);
							if v233 {
								'b43: {
									v235 = add_r(splat(v201 as u32), v205);
									v236 = fla((fp as u64).wrapping_add(28416), 8);
									v237 = ld_u32(((fp as u64).wrapping_add(28416)) as *const u8, iota(0), 8);
									v238 = add_r(v235, v237);
									if v233 {
										v242 = 0u32;
										'l42: loop {
											v244 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v206));
											v245 = 8u32.wrapping_mul(v242);
											v246 = add_r(v244, splat(v245 as u32));
											v249 = ld_u64((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v232, v246), 1);
											i7db6c7ec90f618bf(cx, fp.wrapping_add(30208), v232, v147, v238, splat(v242 as u32), v249);
											if v233 {
												v256 = v242.wrapping_add(1u32);
												if v233 {
													if ((v256 < 4u32)) {
														v242 = v256;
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
									if v233 {
										v264 = 0u32;
										'l53: loop {
											v265 = 4u32.wrapping_add(v264);
											v266 = i8826a290274a605c(cx, fp.wrapping_add(30208), v232, v141, v206, v264);
											i7db6c7ec90f618bf(cx, fp.wrapping_add(30208), v232, v147, v238, splat(v265 as u32), v266);
											if v233 {
												v281 = v264.wrapping_add(1u32);
												if v233 {
													if ((v281 < 3u32)) {
														v264 = v281;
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
								v270 = (((v147.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								sta_u32(add64(splat64(v147 as u64), add64(splat64(v270 as u64), mul64(splat64(4u64 as u64), cat_w(v238, R([vdupq_n_u32(0); 1]))))), v232, splat((1i64 as i32) as u32));
								i75e9ca50dd6c4d39(cx, fp.wrapping_add(31744), v232, v147, v238, splat((1i64 as i32) as u32));
								break 'b41;
							} else {
								break 'b41;
							}
						}
						'b50: {
							if v210 {
								v291 = add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v206)), splat(32u32 as u32));
								v293 = add64(splat64(v144 as u64), cat_w(v291, R([vdupq_n_u32(0); 1])));
								v294 = bic_r(v209, v231);
								{ let i = words1(v291); stj_u32(v209, bsl_r(v294, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v144 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b50;
							} else {
								break 'b50;
							}
						}
						v299 = fla((fp as u64).wrapping_add(28420), 8);
						v300 = ld_u32(((fp as u64).wrapping_add(28420)) as *const u8, iota(0), 8);
						v301 = add_r(v205, v300);
						v302 = any(&v9);
						if v302 {
							v304 = v204.wrapping_add(a31);
							if v302 {
								if ((v304 < v156)) {
									(v204, v205) = (v304, v301);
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

/// `ch_pv_waits_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1669b04c496854be(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<1>, a5: R<1>, a6: R<2>, a7: R<1>, a8: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v22: u32;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v40: R<1>;
	let mut v41: u32;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v38: R<1>;
	let mut v44: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v57: R<1>;
	let mut v58: u32;
	let mut v59: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v79: R<1>;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v119: u32;
	let mut v83: R<1>;
	let mut v84: u64;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v111: u32;
	'b4: {
		v4 = k;
		v22 = (((a2.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v23 = i669ded550f4512cc(cx, fp.wrapping_add(12800), v4, a0, a1, a2, a3, a4, a5);
		v24 = i70b3753340a7c039(cx, fp.wrapping_add(12800), v4, a0, a1, a2, v23);
		v26 = ceq_r(v24, R([vdupq_n_u32(0); 1]));
		v27 = and_r(v4, v26);
		v28 = bic_r(v4, v27);
		v29 = any(&v28);
		if v29 {
			v31 = id4f629bdbddf0b8e(cx, fp.wrapping_add(12800), v28, a0, a1, a2, v23);
			v32 = add_r(v31, splat(12u32 as u32));
			v35 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v28, v32), 1);
			(v40, v41, v42, v43) = (v28, 0u32, v27, splat(if false { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v44 = any(&v40);
					if v44 {
						v52 = clt_r(splat(v41 as u32), v35);
						v53 = and_r(v40, v52);
						v54 = any(&v53);
						if v54 {
							'b14: {
								v57 = add_r(v31, splat(56u32 as u32));
								v58 = 8u32.wrapping_mul(v41);
								v59 = add_r(v57, splat(v58 as u32));
								v62 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v53, v59), 1);
								v63 = i80568872cb93b3b2(cx, fp.wrapping_add(12800), v53, a1, a7, a8, v62);
								v65 = cne_r(v63, splat(4294967295u32 as u32));
								v66 = and_r(v53, v65);
								v67 = bic_r(v53, v66);
								v68 = bic_r(v67, v42);
								v69 = any(&v68);
								if v69 {
									if v69 {
										if ((0u32 < v22)) {
											(v79, v80, v81, v82) = (v68, 0u32, v43, v42);
											'l19: loop {
												'b22: {
													v83 = cne_r(splat(v80 as u32), a5);
													v84 = (v80 as u64);
													v88 = and_r(v83, eq64(and_r(shr64(a6, (v84 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64)));
													v89 = v88;
													v90 = and_r(v79, v89);
													v91 = any(&v90);
													if v91 {
														v98 = i8cca22732c38d8a8(cx, fp.wrapping_add(12800), v90, a0, a1, a2, a3, a4, v80);
														v99 = i12c2704a07028acf(cx, fp.wrapping_add(12800), v90, a0, a1, a2, v98, v62);
														v100 = bsl_r(v90, v99, v88);
														v103 = v100;
														break 'b22;
													} else {
														v103 = v88;
														break 'b22;
													}
												}
												v104 = v103;
												v105 = and_r(v79, v104);
												v106 = bsl_r(v105, splat(if true { u32::MAX } else { 0 }), v81);
												v107 = orr_r(v82, v105);
												v108 = bic_r(v79, v107);
												v109 = any(&v108);
												if v109 {
													v111 = v80.wrapping_add(1u32);
													if v109 {
														if ((v111 < v22)) {
															(v79, v80, v81, v82) = (v108, v111, v106, v107);
															continue 'l19;
														} else {
															(v74, v75) = (v107, v106);
															break 'b14;
														}
													} else {
														(v74, v75) = (v107, v106);
														break 'b14;
													}
												} else {
													(v74, v75) = (v107, v106);
													break 'b14;
												}
											}
										} else {
											(v74, v75) = (v42, v43);
											break 'b14;
										}
									} else {
										(v74, v75) = (v42, v43);
										break 'b14;
									}
								} else {
									(v74, v75) = (v42, v43);
									break 'b14;
								}
							}
							v76 = bic_r(v53, v74);
							v77 = any(&v76);
							if v77 {
								v119 = v41.wrapping_add(1u32);
								(v40, v41, v42, v43) = (v76, v119, v74, v75);
								continue 'l3;
							} else {
								(v46, v47) = (v74, v75);
								break 'b9;
							}
						} else {
							(v46, v47) = (v42, v43);
							break 'b9;
						}
					} else {
						(v46, v47) = (v42, v43);
						break 'b9;
					}
				}
				v48 = bic_r(v28, v46);
				v49 = bsl_r(v48, splat(if false { u32::MAX } else { 0 }), v47);
				v38 = v49;
				break 'b4;
			}
		} else {
			v38 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v38;
}

/// `merge_passes_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i16a98432a2b86e33(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	i9698089b3dd3cd53(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 15] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i87057725da760e23(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = i24d63e2dc4cae04a(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 15] as u32);
						idab3b2b4eb1235d3(cx, fp.wrapping_add(20480), v61, v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		i1ee17035c7f7c3a8(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `layer_kills_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i16aae4b424d6e185(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: u32;
	let mut v20: R<1>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	'b5: {
		v1 = k;
		v6 = (l64(a0)[first(&v1) & 15] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v1, v8);
		v10 = any(&v9);
		if v10 {
			v13 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v1), R([vdupq_n_u32(0); 1]));
			v14 = v13;
			v15 = bic_r(v1, v14);
			v16 = any(&v15);
			if v16 {
				v22 = add64(a0, splat64(16u64 as u64));
				v23 = lda_u64(v22, v15);
				v24 = i398d144f8e5d48c3(cx, fp.wrapping_add(3072), v15, v23);
				v25 = lda_u64(v22, v15);
				v27 = lda_u32_o(add64(v25, splat64(8u64 as u64)), v15);
				v29 = bsl_r(v15, sub_r(v24, v27), splat(0u32 as u32));
				v20 = v29;
				break 'b5;
			} else {
				v20 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v18 = i5b7e25f3344996a1(cx, fp.wrapping_add(0), v1, v6);
			v20 = splat(v18 as u32);
			break 'b5;
		}
	}
	return v20;
}

/// `house_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i16c06f149f91a24c(cx: Cx) {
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
	ib3294d35fdffd872(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `enc_sample_wraps`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i16c801f74efc4a70(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> bool {
	let mut v2: R<1>;
	let mut v15: u64;
	let mut v16: u64;
	let mut v19: u32;
	let mut v20: bool;
	let mut v26: bool;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v38: u32;
	let mut v30: bool;
	let mut v31: u32;
	let mut v33: bool;
	let mut v34: bool;
	let mut v63: bool;
	let mut v44: u64;
	let mut v46: u64;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u32;
	let mut v59: u32;
	let mut v61: bool;
	let mut v79: u32;
	let mut v64: bool;
	let mut v66: u32;
	let mut v69: u32;
	let mut v74: u32;
	'b4: {
		v2 = k;
		v15 = a0.wrapping_add(248u64);
		v16 = (((v15 as u64)) as *const u64).read_unaligned();
		if ((0u32 < a2)) {
			(v19, v20) = (0u32, false);
			'l3: loop {
				'b7: {
					v21 = v19.checked_div(128u32).unwrap_or(0);
					v22 = v21.wrapping_mul(128u32);
					v23 = v19.wrapping_add(256u32);
					v24 = (v23 < a2);
					if v24 {
						v38 = v23;
						break 'b7;
					} else {
						v38 = a2;
						break 'b7;
					}
				}
				'b11: {
					if ((v22 < v38)) {
						(v30, v31) = (v20, v21);
						'l10: loop {
							'b16: {
								if v30 {
									v63 = v30;
									break 'b16;
								} else {
									v44 = (fp as u64).wrapping_add(13312);
									core::ptr::copy((v15 as u64) as *const u8, (v44 as u64) as *mut u8, 104);
									v46 = (fp as u64).wrapping_add(13348);
									v47 = (((v46 as u64)) as *const u32).read_unaligned();
									v48 = (fp as u64).wrapping_add(13400);
									v49 = (((v48 as u64)) as *const u32).read_unaligned();
									v59 = (((v16.wrapping_add(((v47.wrapping_add(a1.wrapping_mul(v49).wrapping_add(v31).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(64u32)).wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
									v61 = (v59.wrapping_shr(16u32 as u32) != 0u32);
									v63 = v61;
									break 'b16;
								}
							}
							v64 = any(&v2);
							if v64 {
								v66 = v31.wrapping_add(1u32);
								if v64 {
									'b27: {
										v69 = v66.wrapping_mul(128u32);
										if v24 {
											v74 = v23;
											break 'b27;
										} else {
											v74 = a2;
											break 'b27;
										}
									}
									if ((v69 < v74)) {
										(v30, v31) = (v63, v66);
										continue 'l10;
									} else {
										v33 = v63;
										break 'b11;
									}
								} else {
									v33 = v63;
									break 'b11;
								}
							} else {
								v33 = v63;
								break 'b11;
							}
						}
					} else {
						v33 = v20;
						break 'b11;
					}
				}
				v34 = any(&v2);
				if v34 {
					v79 = v19.wrapping_add(2048u32);
					if v34 {
						if ((v79 < a2)) {
							(v19, v20) = (v79, v33);
							continue 'l3;
						} else {
							v26 = v33;
							break 'b4;
						}
					} else {
						v26 = v33;
						break 'b4;
					}
				} else {
					v26 = v33;
					break 'b4;
				}
			}
		} else {
			v26 = false;
			break 'b4;
		}
	}
	return v26;
}

/// `consolidate_digests_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i16da7528348c012c(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	i9698089b3dd3cd53(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 15] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i87057725da760e23(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = i3fd5b0351157b254(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 15] as u32);
						idab3b2b4eb1235d3(cx, fp.wrapping_add(20480), v61, v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		i1ee17035c7f7c3a8(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `probe_open`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i16e661872352ebef(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v11: R<1>;
	let mut v40: u64;
	let mut v52: u64;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v58: R<2>;
	let mut v62: u64;
	let mut v63: u64;
	let mut v67: u64;
	let mut v68: u64;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v111: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v134: R<1>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v150: R<2>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v208: R<1>;
	let mut v210: R<1>;
	let mut v213: R<1>;
	let mut v171: R<1>;
	let mut v173: R<2>;
	let mut v182: R<2>;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v218: R<1>;
	let mut v220: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v235: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v284: R<1>;
	let mut v285: u32;
	let mut v286: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v264: R<2>;
	let mut v271: R<1>;
	let mut v274: R<1>;
	let mut v287: bool;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v293: bool;
	let mut v289: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v296: R<1>;
	let mut v298: R<1>;
	let mut v301: R<1>;
	let mut v290: R<1>;
	let mut v291: bool;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: bool;
	let mut v306: bool;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v309: R<1>;
	let mut v311: R<1>;
	let mut v314: R<1>;
	let mut v541: bool;
	let mut v316: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: bool;
	let mut v324: R<2>;
	let mut v328: R<2>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: bool;
	let mut v335: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v339: R<2>;
	let mut v340: u64;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: bool;
	let mut v336: R<1>;
	let mut v337: bool;
	let mut v347: u64;
	let mut v348: u64;
	let mut v352: u64;
	let mut v353: u64;
	let mut v374: R<2>;
	let mut v376: R<2>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: R<2>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v390: R<1>;
	let mut v391: u32;
	let mut v392: R<1>;
	let mut v386: R<1>;
	let mut v358: R<2>;
	let mut v360: R<2>;
	let mut v362: R<2>;
	let mut v366: R<2>;
	let mut v367: R<1>;
	let mut v369: R<2>;
	let mut v370: R<1>;
	let mut v372: R<1>;
	let mut v393: bool;
	let mut v387: R<1>;
	let mut v388: bool;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: bool;
	let mut v525: u32;
	let mut v401: R<2>;
	let mut v403: R<1>;
	let mut v405: R<1>;
	let mut v406: bool;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v415: R<1>;
	let mut v425: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v423: R<1>;
	let mut v426: R<1>;
	let mut v428: R<1>;
	let mut v429: u32;
	let mut v430: R<1>;
	let mut v431: bool;
	let mut v442: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: bool;
	let mut v433: R<1>;
	let mut v450: R<2>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v457: R<2>;
	let mut v459: u64;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: bool;
	let mut v434: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: bool;
	let mut v469: u32;
	let mut v474: R<1>;
	let mut v480: R<1>;
	let mut v475: R<1>;
	let mut v476: bool;
	let mut v485: R<1>;
	let mut v486: u32;
	let mut v487: R<2>;
	let mut v522: u32;
	let mut v488: bool;
	let mut v504: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: bool;
	let mut v490: R<2>;
	let mut v511: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v515: R<1>;
	let mut v516: bool;
	let mut v491: R<2>;
	let mut v498: R<1>;
	let mut v502: R<1>;
	let mut v519: u32;
	v11 = k;
	v40 = 0u64;
	v52 = (l64(a0)[first(&v11) & 15] as u64);
	v54 = eq64(a0, splat64(v52 as u64));
	v55 = bic_r(v11, v54);
	v56 = any(&v55);
	if v56 {
		'b5: {
			v58 = fla((fp as u64).wrapping_add(512), 80);
			if v56 {
				v62 = (fp as u64).wrapping_add(512);
				v63 = (fp as u64).wrapping_add(17920);
				i23d9d4a003f669ea(cx, fp.wrapping_add(9216), v11, a0, a1, v62.wrapping_sub(v63));
				break 'b5;
			} else {
				v67 = (fp as u64).wrapping_add(512);
				v68 = (fp as u64).wrapping_add(17920);
				i66d9b3ba0075fbd4(cx, fp.wrapping_add(9216), v11, v52, a1, v67.wrapping_sub(v68));
				break 'b5;
			}
		}
		v73 = ld_u64(((fp as u64).wrapping_add(512).wrapping_add(0u64)) as *const u8, iota(0), 80);
		v75 = ld_u64(((fp as u64).wrapping_add(512).wrapping_add(24u64)) as *const u8, iota(0), 80);
		v77 = ld_u64(((fp as u64).wrapping_add(512).wrapping_add(32u64)) as *const u8, iota(0), 80);
		v79 = ld_u32(((fp as u64).wrapping_add(512).wrapping_add(40u64)) as *const u8, iota(0), 80);
		v81 = ld_u32(((fp as u64).wrapping_add(512).wrapping_add(44u64)) as *const u8, iota(0), 80);
		v83 = ld_u32(((fp as u64).wrapping_add(512).wrapping_add(48u64)) as *const u8, iota(0), 80);
		v85 = ld_u32(((fp as u64).wrapping_add(512).wrapping_add(52u64)) as *const u8, iota(0), 80);
		v87 = ld_u32(((fp as u64).wrapping_add(512).wrapping_add(56u64)) as *const u8, iota(0), 80);
		v89 = cne_r(ld_u8(((fp as u64).wrapping_add(512).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
		cpy(l64(add64(a0, splat64(184u64 as u64))), at((fp as u64).wrapping_add(512), iota(0), 80), &v11, 80);
		sta_u32(add64(a0, splat64(312u64 as u64)), v11, a1);
		sta_u32(add64(a0, splat64(316u64 as u64)), v11, v85);
		v96 = add64(a0, splat64(328u64 as u64));
		sta_u32(v96, v11, v81);
		v98 = add64(a0, splat64(332u64 as u64));
		sta_u32(v98, v11, v83);
		v100 = add64(a0, splat64(320u64 as u64));
		sta_u32(v100, v11, splat(2u32 as u32));
		v102 = ceq_r(v83, v81);
		v103 = v102;
		v104 = bic_r(v11, v103);
		v105 = add64(a0, splat64(304u64 as u64));
		v106 = lda_u32(v105, v104);
		v107 = ceq_r(v106, splat(0u32 as u32));
		v108 = v107;
		v109 = and_r(v104, v108);
		v111 = lda_u32(add64(a0, splat64(360u64 as u64)), v109);
		v115 = orr_r(v102, and_r(v107, ceq_r(v111, splat(4294967295u32 as u32))));
		v116 = and_r(v11, v115);
		v117 = bic_r(v11, v116);
		v118 = any(&v117);
		if v118 {
			'b12: {
				v120 = v89;
				v121 = and_r(v117, v120);
				v122 = any(&v121);
				if v122 {
					v125 = lda_u32(v105, v121);
					v127 = ceq_r(v125, splat(0u32 as u32));
					v128 = and_r(v121, v127);
					v129 = orr_r(v116, v128);
					v130 = bic_r(v121, v129);
					v131 = any(&v130);
					if v131 {
						'b17: {
							v138 = add64(a0, splat64(280u64 as u64));
							v139 = lda_u64(v138, v130);
							v144 = clt_r(and_r((lo::<1, 2>(shr64(v139, (0u64 as u32) % 64))), splat(15u32 as u32)), splat(16u32 as u32));
							v145 = and_r(v130, v144);
							v146 = bic_r(v130, v144);
							v147 = any(&v145);
							if v147 {
								v150 = lda_u64(v138, v145);
								v158 = lda_u64_o(add64(v73, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), and_r((lo::<1, 2>(shr64(v150, (0u64 as u32) % 64))), splat(15u32 as u32)))), R([vdupq_n_u32(0); 1]))), v145);
								v161 = v158;
								break 'b17;
							} else {
								v161 = splat64(v40 as u64);
								break 'b17;
							}
						}
						v162 = bsl_w(v146, splat64(0u64 as u64), v161);
						v164 = eq64(v162, splat64(0u64 as u64));
						v165 = and_r(v130, v164);
						v166 = orr_r(v129, v165);
						v167 = bic_r(v130, v166);
						v168 = any(&v167);
						if v168 {
							v171 = lda_u32(add64(v73, splat64(632u64 as u64)), v167);
							sta_u32(v100, v167, splat(3u32 as u32));
							v173 = add64(a0, splat64(352u64 as u64));
							sta_u64(v173, v167, mul64(shr64(add64(add64(v162, mul64(splat64(4u64 as u64), add64(cat_w(v171, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)));
							v182 = i49bc3e6e37ab0873(cx, fp.wrapping_add(9216), v167, a0, 0u32);
							v193 = lda_u32_o(add64(v73, add64(v162, mul64(splat64(4u64 as u64), cat_w(and_r((lo::<1, 2>(shr64(mul64(v182, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v171), R([vdupq_n_u32(0); 1]))))), v167);
							sta_u32(v96, v167, v193);
							v196 = lda_u32(add64(v73, splat64(332u64 as u64)), v167);
							sta_u32(v98, v167, v196);
							v198 = orr_r(v166, v167);
							v134 = v198;
							break 'b12;
						} else {
							v134 = v166;
							break 'b12;
						}
					} else {
						v134 = v129;
						break 'b12;
					}
				} else {
					v134 = v116;
					break 'b12;
				}
			}
			v135 = bic_r(v117, v134);
			v136 = any(&v135);
			if v136 {
				'b22: {
					v201 = lda_u32(v105, v135);
					v202 = cne_r(v201, splat(0u32 as u32));
					v203 = v202;
					v204 = and_r(v135, v203);
					v205 = any(&v204);
					if v205 {
						v208 = ia3e8c5c1834a08c0(cx, fp.wrapping_add(9216), v204, a0, a1);
						v210 = bsl_r(v204, ceq_r(v208, R([vdupq_n_u32(0); 1])), v202);
						v213 = v210;
						break 'b22;
					} else {
						v213 = v202;
						break 'b22;
					}
				}
				'b25: {
					v214 = v213;
					v215 = and_r(v135, v214);
					v216 = any(&v215);
					if v216 {
						v218 = lda_u32(v96, v215);
						sta_u32(v98, v215, v218);
						v220 = orr_r(v134, v215);
						v223 = v220;
						break 'b25;
					} else {
						v223 = v134;
						break 'b25;
					}
				}
				v224 = bic_r(v135, v223);
				v225 = any(&v224);
				if v225 {
					v227 = i814d328c651b6159(cx, fp.wrapping_add(9216), v224, a0, v58);
					v228 = v227;
					v229 = and_r(v224, v228);
					v230 = orr_r(v223, v229);
					v231 = bic_r(v224, v230);
					v232 = any(&v231);
					if v232 {
						v235 = lda_u32(v105, v231);
						v237 = ceq_r(v235, splat(0u32 as u32));
						v238 = and_r(v231, v237);
						v239 = orr_r(v230, v238);
						v240 = bic_r(v231, v239);
						v241 = any(&v240);
						if v241 {
							(v246, v247) = (v240, splat(0u32 as u32));
							'l32: loop {
								'b37: {
									v248 = any(&v246);
									if v248 {
										'b38: {
											v250 = lda_u32(v105, v246);
											v251 = clt_r(v247, v250);
											v253 = and_r(v251, clt_r(v247, v87));
											v254 = v253;
											v255 = and_r(v246, v254);
											v256 = any(&v255);
											if v256 {
												v261 = lda_u8(add64(v75, cat_w(v247, R([vdupq_n_u32(0); 1]))), v255);
												v262 = v261;
												v264 = lda_u64(add64(a0, splat64(280u64 as u64)), v255);
												v271 = bsl_r(v255, ceq_r(v262, and_r((lo::<1, 2>(shrv64(v264, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v247), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v253);
												v274 = v271;
												break 'b38;
											} else {
												v274 = v253;
												break 'b38;
											}
										}
										v275 = v274;
										v276 = and_r(v246, v275);
										v277 = any(&v276);
										if v277 {
											v280 = bsl_r(v276, add_r(v247, splat(1u32 as u32)), v247);
											v281 = bic_r(v276, v239);
											(v246, v247) = (v281, v280);
											continue 'l32;
										} else {
											(v284, v285, v286) = (v240, 0u32, v239);
											break 'b37;
										}
									} else {
										(v284, v285, v286) = (v240, 0u32, v239);
										break 'b37;
									}
								}
								'l37: loop {
									'b45: {
										v287 = any(&v284);
										if v287 {
											'b46: {
												v293 = (v285 < 2u32);
												if v293 {
													v296 = lda_u32(v105, v284);
													v298 = bsl_r(v284, clt_r(v247, v296), splat(if v293 { u32::MAX } else { 0 }));
													v301 = v298;
													break 'b46;
												} else {
													v301 = splat(if v293 { u32::MAX } else { 0 });
													break 'b46;
												}
											}
											v302 = v301;
											v303 = and_r(v284, v302);
											v304 = any(&v303);
											if v304 {
												'b56: {
													v306 = (v285 == 1u32);
													if v306 {
														v309 = lda_u32(v105, v303);
														v311 = bsl_r(v303, ceq_r(v309, splat(1u32 as u32)), splat(if v306 { u32::MAX } else { 0 }));
														v314 = v311;
														break 'b56;
													} else {
														v314 = splat(if v306 { u32::MAX } else { 0 });
														break 'b56;
													}
												}
												'b66: {
													v316 = and_r(v314, ne64(v77, splat64(0u64 as u64)));
													v319 = and_r(v316, cne_r(v79, splat(2u32 as u32)));
													v320 = and_r(v303, v319);
													v321 = any(&v320);
													if v321 {
														v324 = lda_u64(add64(a0, splat64(280u64 as u64)), v320);
														v328 = iac434ff3c88a1dfd(cx, fp.wrapping_add(9216), v320, v77, and_r((lo::<1, 2>(shr64(v324, (0u64 as u32) % 64))), splat(15u32 as u32)));
														v330 = ne64(v328, splat64(0u64 as u64));
														v331 = and_r(v320, v330);
														v332 = any(&v331);
														if v332 {
															'b71: {
																v339 = i49bc3e6e37ab0873(cx, fp.wrapping_add(9216), v331, a0, 0u32);
																v340 = (l64(v328)[first(&v331) & 15] as u64);
																v342 = eq64(v328, splat64(v340 as u64));
																v343 = bic_r(v331, v342);
																v344 = any(&v343);
																if v344 {
																	v347 = (fp as u64).wrapping_add(6400);
																	v348 = (fp as u64).wrapping_add(10752);
																	ie68bb34e1c300712(cx, fp.wrapping_add(9216), v331, v328, v339, v347.wrapping_sub(v348));
																	break 'b71;
																} else {
																	v352 = (fp as u64).wrapping_add(6400);
																	v353 = (fp as u64).wrapping_add(10752);
																	ie7b2b9f73cd9c5fd(cx, fp.wrapping_add(9216), v331, v340, v339, v352.wrapping_sub(v353));
																	break 'b71;
																}
															}
															sta_u32(v100, v331, splat(5u32 as u32));
															v358 = add64(a0, splat64(340u64 as u64));
															v360 = add64(v328, splat64(136u64 as u64));
															v362 = sub64(v360, v77);
															sta_u32(v358, v331, (lo::<1, 2>(({ let w0 = l64(v362); let w1 = l64(splat64((1i64 as i64) as u64)); r64({ let mut _o = [0u64; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as i64)) / ((w1[j] as i64))) as u64); j += 1; } _o }) }))));
															v366 = fla((fp as u64).wrapping_add(6400), 8);
															v367 = ld_u32(((fp as u64).wrapping_add(6400)) as *const u8, iota(0), 8);
															sta_u32(v96, v331, v367);
															v369 = fla((fp as u64).wrapping_add(6404), 8);
															v370 = ld_u32(((fp as u64).wrapping_add(6404)) as *const u8, iota(0), 8);
															sta_u32(v98, v331, v370);
															v372 = orr_r(v286, v331);
															v335 = v372;
															break 'b66;
														} else {
															v335 = v286;
															break 'b66;
														}
													} else {
														v335 = v286;
														break 'b66;
													}
												}
												'b73: {
													v336 = bic_r(v303, v335);
													v337 = any(&v336);
													if v337 {
														v374 = fla((fp as u64).wrapping_add(9216), 80);
														cpyb((fp as u64).wrapping_add(9216), (fp as u64).wrapping_add(512), &v336, 80);
														v376 = fla((fp as u64).wrapping_add(9280), 80);
														v377 = cne_r(ld_u8(((fp as u64).wrapping_add(9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
														v378 = v377;
														v379 = bic_r(v336, v378);
														v380 = ld_u64(((fp as u64).wrapping_add(9216)) as *const u8, iota(0), 80);
														v382 = lda_u32(add64(v380, splat64(36u64 as u64)), v379);
														v383 = bsl_r(v379, v382, splat(0u32 as u32));
														(v390, v391, v392) = (v336, 0u32, v335);
														'l72: loop {
															v393 = any(&v390);
															if v393 {
																v396 = clt_r(splat(v391 as u32), v383);
																v397 = and_r(v390, v396);
																v398 = any(&v397);
																if v398 {
																	'b82: {
																		v401 = ib52a70e6908baee3(cx, fp.wrapping_add(9216), v397, v58, v391);
																		v403 = lda_u32(add64(v401, splat64(0u64 as u64)), v397);
																		v405 = lda_u32(add64(v401, splat64(4u64 as u64)), v397);
																		v406 = (v285 == 0u32);
																		if v406 {
																			v409 = ceq_r(v405, splat(2u32 as u32));
																			v410 = v409;
																			v411 = and_r(v397, v410);
																			v412 = lda_u32(v105, v411);
																			v415 = and_r(and_r(v409, cge_r(v403, v412)), splat(1));
																			v425 = v415;
																			break 'b82;
																		} else {
																			v417 = ceq_r(v405, splat(0u32 as u32));
																			v418 = v417;
																			v419 = and_r(v397, v418);
																			v420 = lda_u32(v105, v419);
																			v423 = and_r(and_r(v417, ceq_r(v403, v420)), splat(1));
																			v425 = v423;
																			break 'b82;
																		}
																	}
																	v426 = cne_r(v425, R([vdupq_n_u32(0); 1]));
																	(v428, v429, v430) = (v397, 0u32, v426);
																	'l83: loop {
																		'b88: {
																			v431 = any(&v428);
																			if v431 {
																				v442 = lda_u32(v105, v428);
																				v445 = and_r(clt_r(splat(v429 as u32), v442), v430);
																				v446 = and_r(v428, v445);
																				v447 = any(&v446);
																				if v447 {
																					v450 = add64(v401, splat64(8u64 as u64));
																					v454 = lda_u16(add64(v450, splat64(((2u32.wrapping_mul(v429) as u64)) as u64)), v446);
																					v455 = v454;
																					v457 = lda_u64(add64(a0, splat64(280u64 as u64)), v446);
																					v459 = (4u32.wrapping_mul(v429) as u64);
																					v464 = bsl_r(v446, ceq_r(v455, and_r((lo::<1, 2>(shr64(v457, (v459 as u32) % 64))), splat(15u32 as u32))), v430);
																					v465 = bic_r(v446, v392);
																					v466 = any(&v465);
																					if v466 {
																						v469 = v429.wrapping_add(1u32);
																						(v428, v429, v430) = (v465, v469, v464);
																						continue 'l83;
																					} else {
																						v433 = v464;
																						break 'b88;
																					}
																				} else {
																					v433 = v430;
																					break 'b88;
																				}
																			} else {
																				v433 = v430;
																				break 'b88;
																			}
																		}
																		'b95: {
																			v434 = bic_r(v397, v392);
																			v436 = ceq_r(v433, R([vdupq_n_u32(0); 1]));
																			v437 = and_r(v434, v436);
																			v438 = bic_r(v434, v437);
																			v439 = bic_r(v438, v392);
																			v440 = any(&v439);
																			if v440 {
																				if v406 {
																					sta_u32(v100, v439, splat(4u32 as u32));
																					ia718af72ff78e6e5(cx, fp.wrapping_add(9216), v439, a0, v401);
																					v480 = orr_r(v392, v439);
																					v474 = v480;
																					break 'b95;
																				} else {
																					if v440 {
																						(v485, v486, v487) = (v439, 0u32, splat64(2611923443488327891u64 as u64));
																						'l100: loop {
																							'b105: {
																								v488 = any(&v485);
																								if v488 {
																									v504 = lda_u32(v105, v485);
																									v506 = clt_r(splat(v486 as u32), v504);
																									v507 = and_r(v485, v506);
																									v508 = any(&v507);
																									if v508 {
																										v511 = i49bc3e6e37ab0873(cx, fp.wrapping_add(9216), v507, a0, v486);
																										v513 = ia56349ad4f0a53bd(cx, fp.wrapping_add(9216), v507, v73, 0u32, v487, v511);
																										v514 = bsl_w(v507, v513, v487);
																										v515 = bic_r(v507, v392);
																										v516 = any(&v515);
																										if v516 {
																											v519 = v486.wrapping_add(1u32);
																											(v485, v486, v487) = (v515, v519, v514);
																											continue 'l100;
																										} else {
																											v490 = v514;
																											break 'b105;
																										}
																									} else {
																										v490 = v487;
																										break 'b105;
																									}
																								} else {
																									v490 = v487;
																									break 'b105;
																								}
																							}
																							v491 = iaacae63481324932(cx, fp.wrapping_add(9216), v439, v73, 0u32, v391, v490);
																							sta_u32(v100, v439, splat(1u32 as u32));
																							sta_u32(add64(a0, splat64(324u64 as u64)), v439, splat(v391 as u32));
																							sta_u32(v96, v439, (lo::<1, 2>(shr64(v491, (32u64 as u32) % 64))));
																							v498 = lda_u32(v96, v439);
																							sta_u32(v98, v439, add_r(v498, (lo::<1, 2>(v491))));
																							v502 = orr_r(v392, v439);
																							v474 = v502;
																							break 'b95;
																						}
																					} else {
																						v474 = v392;
																						break 'b95;
																					}
																				}
																			} else {
																				v474 = v392;
																				break 'b95;
																			}
																		}
																		v475 = bic_r(v397, v474);
																		v476 = any(&v475);
																		if v476 {
																			v522 = v391.wrapping_add(1u32);
																			(v390, v391, v392) = (v475, v522, v474);
																			continue 'l72;
																		} else {
																			v386 = v474;
																			break 'b73;
																		}
																	}
																} else {
																	v386 = v392;
																	break 'b73;
																}
															} else {
																v386 = v392;
																break 'b73;
															}
														}
													} else {
														v386 = v335;
														break 'b73;
													}
												}
												v387 = bic_r(v303, v386);
												v388 = any(&v387);
												if v388 {
													v525 = v285.wrapping_add(1u32);
													(v284, v285, v286) = (v387, v525, v386);
													continue 'l37;
												} else {
													v289 = v386;
													break 'b45;
												}
											} else {
												v289 = v286;
												break 'b45;
											}
										} else {
											v289 = v286;
											break 'b45;
										}
									}
									v290 = bic_r(v240, v289);
									v291 = any(&v290);
									if v291 {
										v529 = ceq_r(v247, splat(0u32 as u32));
										v530 = and_r(v290, v529);
										v531 = orr_r(v289, v530);
										v532 = bic_r(v290, v531);
										v533 = any(&v532);
										if v533 {
											(v538, v539, v540) = (v532, v81, v83);
											'l55: loop {
												'b63: {
													v541 = any(&v538);
													if v541 {
														v549 = clt_r(v539, v540);
														v550 = and_r(v538, v549);
														v551 = any(&v550);
														if v551 {
															v556 = add_r(v539, R([{ let r = 0usize; vshlq_u32(sub_r(v540, v539).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]));
															v557 = id1504c1435e8ce25(cx, fp.wrapping_add(9216), v550, a0, v58, v556, v247);
															v559 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v557.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
															v560 = and_r(v550, v559);
															v561 = bic_r(v550, v559);
															v563 = bsl_r(v560, add_r(v556, splat(1u32 as u32)), v539);
															v564 = bsl_r(v561, v556, v540);
															v565 = bic_r(v550, v531);
															(v538, v539, v540) = (v565, v563, v564);
															continue 'l55;
														} else {
															break 'b63;
														}
													} else {
														break 'b63;
													}
												}
												sta_u32(v100, v532, splat(0u32 as u32));
												sta_u32(add64(a0, splat64(336u64 as u64)), v532, v247);
												sta_u32(v96, v532, v539);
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
				return ;
			}
		} else {
			return ;
		}
	} else {
		iada6b00efe71f8ad(cx, fp.wrapping_add(0), v11, v52, a1);
		return ;
	}
}

/// `wave_semi_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i170151cb95ea0dad(cx: Cx) {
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
	i4138f27c3e836e86(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `digest_before`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i171075d7e25d8885(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v30: R<2>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v40: R<1>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	'b3: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v10 = 0u64;
		v12 = lda_u64_o(a0, v1);
		v14 = lda_u32_o(add64(v12, splat64(0u64 as u64)), v1);
		v16 = ceq_r(a2, v14);
		v17 = and_r(v1, v16);
		v18 = any(&v17);
		if v18 {
			v20 = lda_u64(a1, v17);
			v22 = lda_u32(add64(a1, splat64(12u64 as u64)), v17);
			v30 = lda_u64_o(add64(v20, cat_w(add_r(v22, mul_r(splat(8u32 as u32), R([{ let r = 0usize; vshlq_u32(sub_r(add_r(v14, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)) }]))), R([vdupq_n_u32(0); 1]))), v17);
			(v33, v34) = (v17, v30);
			break 'b3;
		} else {
			(v33, v34) = (v5, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b6: {
		v35 = bic_r(v1, v33);
		v36 = any(&v35);
		if v36 {
			v38 = lda_u64(a1, v35);
			v40 = lda_u32(add64(a1, splat64(12u64 as u64)), v35);
			v46 = lda_u64_o(add64(v38, cat_w(add_r(v40, mul_r(splat(8u32 as u32), R([{ let r = 0usize; vshlq_u32(a2.0[r], vdupq_n_s32(-6)) }]))), R([vdupq_n_u32(0); 1]))), v35);
			v47 = lda_u64(a1, v35);
			v49 = lda_u32(add64(a1, splat64(8u64 as u64)), v35);
			v54 = lda_u64_o(add64(v47, cat_w(add_r(v49, mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v35);
			v56 = bsl_w(v35, add64(v46, v54), v34);
			v59 = v56;
			break 'b6;
		} else {
			v59 = v34;
			break 'b6;
		}
	}
	return v59;
}

/// `refs_header_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i172d3a4033aedf54(cx: Cx) {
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
	i1165b112b00039b0(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `names_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1731a4f5c7d9ddbc(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: u64) {
	let mut v0: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: u64;
	let mut v20: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v47: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v49: R<2>;
	let mut v51: R<1>;
	let mut v53: R<2>;
	let mut v62: R<1>;
	'b3: {
		v0 = k;
		v9 = i85e9a0bd5e987a67(cx, fp.wrapping_add(6656), v0, a0, a1);
		v10 = and_r(v9, splat(65535u32 as u32));
		v11 = fla((fp as u64).wrapping_add(768), 56);
		v12 = fla((fp as u64).wrapping_add(2560), 24);
		v13 = (l64(a0)[first(&v0) & 15] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = any(&v16);
		if v17 {
			v19 = (fp as u64).wrapping_add(2560);
			v20 = (fp as u64).wrapping_add(7168);
			i5cd869b01c20738c(cx, fp.wrapping_add(5632), v0, a0, a1, v19.wrapping_sub(v20));
			break 'b3;
		} else {
			v24 = (fp as u64).wrapping_add(2560);
			v25 = (fp as u64).wrapping_add(7168);
			i63f19e0f420fcf02(cx, fp.wrapping_add(5632), v0, v13, a1, v24.wrapping_sub(v25));
			break 'b3;
		}
	}
	'b8: {
		cpy(at((fp as u64).wrapping_add(768), iota(0), 56), at((fp as u64).wrapping_add(2560), iota(0), 24), &v0, 24);
		v30 = fla((fp as u64).wrapping_add(817), 56);
		v31 = ceq_r(v10, splat(41u32 as u32));
		stj_u8(v0, and_r(orr_r(v31, ceq_r(v10, splat(42u32 as u32))), splat(1)), |j| (((fp as u64).wrapping_add(817)).wrapping_add(j as u64 * 56)) as *mut u8);
		v35 = fla((fp as u64).wrapping_add(816), 56);
		v36 = cne_r(ld_u8(((fp as u64).wrapping_add(817)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
		v37 = v36;
		v38 = bic_r(v0, v37);
		v39 = any(&v38);
		if v39 {
			'b9: {
				v41 = cge_r(v10, splat(51u32 as u32));
				v42 = v41;
				v43 = and_r(v38, v42);
				v44 = any(&v43);
				if v44 {
					v57 = id638f8b316c769c2(cx, fp.wrapping_add(5632), v43, a0, a1);
					v58 = bsl_r(v43, v57, v41);
					v61 = v58;
					break 'b9;
				} else {
					v61 = v41;
					break 'b9;
				}
			}
			v62 = bsl_r(v38, v61, v36);
			v47 = v62;
			break 'b8;
		} else {
			v47 = v36;
			break 'b8;
		}
	}
	stj_u8(v0, and_r(v47, splat(1)), |j| (((fp as u64).wrapping_add(816)).wrapping_add(j as u64 * 56)) as *mut u8);
	v49 = fla((fp as u64).wrapping_add(818), 56);
	v51 = i739e4782e80b7ef7(cx, fp.wrapping_add(5632), v0, a0, a1, add64(v11, splat64(24u64 as u64)));
	stj_u8(v0, and_r(v51, splat(1)), |j| (((fp as u64).wrapping_add(818)).wrapping_add(j as u64 * 56)) as *mut u8);
	v53 = fla((fp as u64).wrapping_add(3584), 56);
	cpyb((fp as u64).wrapping_add(3584).wrapping_add((a2 as u64)), (fp as u64).wrapping_add(768), &v0, 56);
	return ;
}

/// `k0_pass_clear_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i173cf6a9fd3ec3db(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	i9698089b3dd3cd53(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 15] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i87057725da760e23(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = if7475736be9a0a38(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 15] as u32);
						idab3b2b4eb1235d3(cx, fp.wrapping_add(20480), v61, v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		i1ee17035c7f7c3a8(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `clif_f17_cell`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i174b04faa933def9(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: R<1>, a5: u32, a6: u32, a7: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v15: u32;
	let mut v20: u32;
	let mut v25: u32;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v38: R<1>;
	let mut v43: bool;
	let mut v45: R<1>;
	let mut v46: u32;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	'b3: {
		v0 = k;
		v15 = 0u32;
		v20 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v20 > 15u32)) {
			v25 = 15u32;
			break 'b3;
		} else {
			v25 = v20;
			break 'b3;
		}
	}
	'b7: {
		v29 = idaf61db6e1ebc9f5(cx, fp.wrapping_add(5120), v0, a0, a3, add_r(splat(4u32.wrapping_add(a5.wrapping_mul(v25)) as u32), a4), 1u32);
		v30 = lo::<1, 2>(v29);
		v32 = cne_r(v30, splat(255u32 as u32));
		v33 = bic_r(v0, v32);
		v34 = any(&v33);
		if v34 {
			(v40, v41, v42) = (v33, v33, splat(v15 as u32));
			'l6: loop {
				v43 = any(&v40);
				if v43 {
					v45 = iota(cx.lid0 % 32);
					v46 = (words1(v45)[first(&v40) & 15] as u32);
					v48 = ceq_r(v45, splat(v46 as u32));
					v49 = and_r(v40, v48);
					v50 = (words1(a7)[first(&v49) & 15] as u32);
					v51 = ic2c7954034a1444b(cx, fp.wrapping_add(3072), v49, a0, a1, a2, a6, v50);
					v52 = bsl_r(v49, splat(v51 as u32), v42);
					v53 = bic_r(v40, v49);
					(v40, v41, v42) = (v53, v49, v52);
					continue 'l6;
				} else {
					v55 = bsl_r(v33, v42, v30);
					v38 = v55;
					break 'b7;
				}
			}
		} else {
			v38 = v30;
			break 'b7;
		}
	}
	return v38;
}

/// `wv_outputs`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i175e964662dca20d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<1>, a9: R<1>, a10: u32, a11: u64, a12: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v18: R<1>;
	let mut v25: u32;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v41: R<2>;
	let mut v42: u64;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v57: R<1>;
	let mut v58: u32;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v85: u32;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: u64;
	let mut v96: u64;
	let mut v103: R<1>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v111: R<1>;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v131: R<1>;
	let mut v166: R<2>;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v132: R<1>;
	let mut v188: bool;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v149: R<1>;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v190: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v195: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v225: R<1>;
	let mut v158: R<1>;
	let mut v160: R<1>;
	let mut v219: R<1>;
	'b5: {
		v4 = k;
		v18 = R([vdupq_n_u32(0); 1]);
		v25 = 0u32;
		v36 = (((a6.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v37 = (fp as u64).wrapping_add(10240);
		v38 = (fp as u64).wrapping_add(71168);
		ie01c505effd3bd5d(cx, fp.wrapping_add(43520), v4, a0, a1, a2, a3, a4, a6, a7, v37.wrapping_sub(v38));
		v41 = fla((fp as u64).wrapping_add(10240), 296);
		v42 = (l64(v41)[first(&v4) & 15] as u64);
		core::ptr::copy((v42 as u64) as *const u8, (v37 as u64) as *mut u8, 296);
		v46 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v4, a9), 1);
		v47 = ceq_r(v46, splat(6u32 as u32));
		v50 = orr_r(v47, ceq_r(v46, splat(8u32 as u32)));
		v51 = and_r(v4, v50);
		v52 = any(&v51);
		if v52 {
			if ((a11 != 0u64)) {
				i068a918874e85f03(cx, fp.wrapping_add(43520), v51, a7, a8, a11, a12, splat((1i64 as i32) as u32), 4294967295u32, splat(0u32 as u32));
				(v57, v58) = (v51, 1u32);
				break 'b5;
			} else {
				(v57, v58) = (v51, 1u32);
				break 'b5;
			}
		} else {
			(v57, v58) = (v18, v25);
			break 'b5;
		}
	}
	'b10: {
		v59 = bic_r(v4, v57);
		v60 = any(&v59);
		if v60 {
			'b11: {
				v65 = ic0ed560d8368291f(cx, fp.wrapping_add(43520), v59, a1, a7, a8, a9);
				v67 = ceq_r(v65, R([vdupq_n_u32(0); 1]));
				v68 = and_r(v59, v67);
				v69 = any(&v68);
				if v69 {
					v74 = ib9ee15e4c5e3e101(cx, fp.wrapping_add(43520), v68, v37, a8, a5, a9, a10, a11, a12);
					v75 = bsl_r(v68, v74, splat(v58 as u32));
					v76 = orr_r(v57, v68);
					(v79, v80) = (v76, v75);
					break 'b11;
				} else {
					(v79, v80) = (v57, splat(v58 as u32));
					break 'b11;
				}
			}
			v81 = bic_r(v59, v79);
			v82 = any(&v81);
			if v82 {
				'b16: {
					v85 = (((a7.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v89 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v85 as u32), a8), splat(1u32 as u32))));
					v92 = ldg_u32_o((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v81, v89), 1);
					v93 = fla((fp as u64).wrapping_add(29440), 184);
					v94 = fla((fp as u64).wrapping_add(35328), 184);
					v95 = (fp as u64).wrapping_add(35328);
					v96 = (fp as u64).wrapping_add(61952);
					i9efaad3d90552d87(cx, fp.wrapping_add(43520), v81, a0, a2, v92, a3, v36, v95.wrapping_sub(v96));
					cpyb((fp as u64).wrapping_add(29440), (fp as u64).wrapping_add(35328), &v81, 184);
					v103 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v92), splat(0u32 as u32))));
					v106 = ldg_u64_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v81, v103), 1);
					v107 = v106;
					if ((a10 == 1u32)) {
						break 'b16;
					} else {
						if ((a10 == 2u32)) {
							break 'b16;
						} else {
							if v82 {
								'b30: {
									if ((a10 == 3u32)) {
										v166 = ifee13e0a0b6540f6(cx, fp.wrapping_add(43520), v81, splat64(v37 as u64), a8, v93, v107, a9);
										v167 = lo::<1, 2>(v166);
										v169 = lo::<1, 2>(shr64(v166, (32u64 as u32) % 64));
										v170 = i8e9d0746098fbaed(cx, fp.wrapping_add(43520), v81, v93, v169, v167);
										(v185, v186, v187) = (v81, v170, splat(if false { u32::MAX } else { 0 }));
										'l29: loop {
											'b42: {
												v188 = any(&v185);
												if v188 {
													v205 = cne_r(v186, splat(4294967295u32 as u32));
													v208 = and_r(v205, ceq_r(v187, R([vdupq_n_u32(0); 1])));
													v209 = and_r(v185, v208);
													v210 = any(&v209);
													if v210 {
														v213 = ie0e855968860dd88(cx, fp.wrapping_add(43520), v209, splat64(v37 as u64), a8, v93, v107, a9, v186);
														v214 = bsl_r(v209, v213, v187);
														v215 = bic_r(v209, v79);
														v216 = any(&v215);
														if v216 {
															v219 = iac6d8e3d722b7e61(cx, fp.wrapping_add(43520), v215, v93, v169, v167, v186);
															(v185, v186, v187) = (v215, v219, v214);
															continue 'l29;
														} else {
															v190 = v214;
															break 'b42;
														}
													} else {
														v190 = v187;
														break 'b42;
													}
												} else {
													v190 = v187;
													break 'b42;
												}
											}
											v191 = and_r(v190, splat(1));
											v192 = add_r(a9, splat(12u32 as u32));
											v195 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v81, v192), 1);
											v201 = cne_r(v191, and_r(cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v195.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(1u32 as u32)), splat(0u32 as u32)), splat(1)));
											v202 = bic_r(v81, v201);
											v203 = bsl_r(v202, splat(0u32 as u32), splat(1u32 as u32));
											v177 = v203;
											break 'b30;
										}
									} else {
										v172 = ie3c18c28c1ef26f1(cx, fp.wrapping_add(43520), v81, splat64(v37 as u64), a8, v93, v107, a9);
										v173 = v172;
										v174 = bic_r(v81, v173);
										v175 = bsl_r(v174, splat(0u32 as u32), splat(1u32 as u32));
										v177 = v175;
										break 'b30;
									}
								}
								'b43: {
									v178 = ceq_r(v177, splat(1u32 as u32));
									v181 = and_r(v178, splat(if ((a11 != 0u64)) { u32::MAX } else { 0 }));
									v182 = and_r(v81, v181);
									v183 = any(&v182);
									if v183 {
										i068a918874e85f03(cx, fp.wrapping_add(43520), v182, a7, a8, a11, a12, splat((1i64 as i32) as u32), 4294967295u32, splat(0u32 as u32));
										break 'b43;
									} else {
										break 'b43;
									}
								}
								v225 = bsl_r(v81, v177, v80);
								v72 = v225;
								break 'b10;
							} else {
								v72 = v80;
								break 'b10;
							}
						}
					}
				}
				v111 = add_r(a9, splat(24u32 as u32));
				v114 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v81, v111), 1);
				v115 = ifee13e0a0b6540f6(cx, fp.wrapping_add(43520), v81, splat64(v37 as u64), a8, v93, v107, a9);
				v116 = lo::<1, 2>(v115);
				v118 = lo::<1, 2>(shr64(v115, (32u64 as u32) % 64));
				v119 = i8e9d0746098fbaed(cx, fp.wrapping_add(43520), v81, v93, v118, v116);
				(v126, v127, v128) = (v81, v119, splat(0u32 as u32));
				'l19: loop {
					'b28: {
						v129 = any(&v126);
						if v129 {
							v135 = cne_r(v127, splat(4294967295u32 as u32));
							v136 = and_r(v126, v135);
							v137 = any(&v136);
							if v137 {
								'b39: {
									v140 = ie0e855968860dd88(cx, fp.wrapping_add(43520), v136, splat64(v37 as u64), a8, v93, v107, a9, v127);
									v141 = v140;
									v142 = and_r(v136, v141);
									v143 = any(&v142);
									if v143 {
										'b44: {
											if ((a11 != 0u64)) {
												ie673b77202252c12(cx, fp.wrapping_add(43520), v142, a7, a8, a11, add_r(a12, v128), splat((1i64 as i32) as u32), v114, v127);
												break 'b44;
											} else {
												break 'b44;
											}
										}
										v158 = bsl_r(v142, add_r(v128, splat(1u32 as u32)), v128);
										v149 = v158;
										break 'b39;
									} else {
										v149 = v128;
										break 'b39;
									}
								}
								v150 = bic_r(v136, v79);
								v151 = any(&v150);
								if v151 {
									v160 = iac6d8e3d722b7e61(cx, fp.wrapping_add(43520), v150, v93, v118, v116, v127);
									(v126, v127, v128) = (v150, v160, v149);
									continue 'l19;
								} else {
									v131 = v149;
									break 'b28;
								}
							} else {
								v131 = v128;
								break 'b28;
							}
						} else {
							v131 = v128;
							break 'b28;
						}
					}
					v132 = bsl_r(v81, v131, v80);
					v72 = v132;
					break 'b10;
				}
			} else {
				v72 = v80;
				break 'b10;
			}
		} else {
			v72 = splat(v58 as u32);
			break 'b10;
		}
	}
	return v72;
}

/// `ch_next_step`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i176712f726286e84(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<2>, a5: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v15: u32;
	let mut v28: R<1>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v22: u64;
	let mut v26: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v91: R<1>;
	'b3: {
		v1 = k;
		v15 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v15 == 4294967295u32)) {
			v28 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v19 = fla((fp as u64).wrapping_add(8960), 384);
			v20 = fla((fp as u64).wrapping_add(21248), 384);
			v21 = (fp as u64).wrapping_add(21248);
			v22 = (fp as u64).wrapping_add(66560);
			i494d6f761e93c99b(cx, fp.wrapping_add(34816), v1, a0, v15, 0u32, a1, 1u32, a2, v21.wrapping_sub(v22));
			cpyb((fp as u64).wrapping_add(8960), (fp as u64).wrapping_add(21248), &v1, 384);
			v26 = id8de6f534f9a2dfd(cx, fp.wrapping_add(34816), v1, v19);
			(v30, v31, v32, v33, v34) = (v1, v26, splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			'l4: loop {
				v35 = any(&v30);
				if v35 {
					v38 = cne_r(v31, splat(4294967295u32 as u32));
					v39 = and_r(v30, v38);
					v40 = any(&v39);
					if v40 {
						'b11: {
							v43 = i5784cd38968006d9(cx, fp.wrapping_add(34816), v39, a0, splat(v15 as u32), v31, splat(2u32 as u32));
							v44 = i5784cd38968006d9(cx, fp.wrapping_add(34816), v39, a0, splat(v15 as u32), v31, splat(3u32 as u32));
							v45 = ceq_r(a3, R([vdupq_n_u32(0); 1]));
							v46 = v45;
							v47 = and_r(v39, v46);
							v48 = any(&v47);
							if v48 {
								v51 = lt64s(a4, v43);
								v52 = eq64(a4, v43);
								v57 = bsl_r(v47, ceq_r(orr_r(v51, and_r(v52, lt64s(a5, v44))), R([vdupq_n_u32(0); 1])), v45);
								v60 = v57;
								break 'b11;
							} else {
								v60 = v45;
								break 'b11;
							}
						}
						'b16: {
							v61 = v60;
							v62 = and_r(v39, v61);
							v63 = bic_r(v39, v62);
							v64 = any(&v63);
							if v64 {
								'b17: {
									v66 = ceq_r(v32, splat(4294967295u32 as u32));
									v67 = v66;
									v68 = bic_r(v63, v67);
									v69 = any(&v68);
									if v69 {
										v76 = lt64s(v43, v33);
										v77 = eq64(v43, v33);
										v81 = bsl_r(v68, orr_r(v76, and_r(v77, lt64s(v44, v34))), v66);
										v84 = v81;
										break 'b17;
									} else {
										v84 = v66;
										break 'b17;
									}
								}
								v85 = v84;
								v86 = and_r(v63, v85);
								v87 = bsl_r(v86, v31, v32);
								v88 = bsl_w(v86, v43, v33);
								v89 = bsl_w(v86, v44, v34);
								(v72, v73, v74) = (v87, v88, v89);
								break 'b16;
							} else {
								(v72, v73, v74) = (v32, v33, v34);
								break 'b16;
							}
						}
						if v40 {
							v91 = id8de6f534f9a2dfd(cx, fp.wrapping_add(34816), v39, v19);
							(v30, v31, v32, v33, v34) = (v39, v91, v72, v73, v74);
							continue 'l4;
						} else {
							v28 = v72;
							break 'b3;
						}
					} else {
						v28 = v32;
						break 'b3;
					}
				} else {
					v28 = v32;
					break 'b3;
				}
			}
		}
	}
	return v28;
}

/// `rr_counted`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1787e2cc03b79865(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	'b3: {
		v0 = k;
		v7 = i85e9a0bd5e987a67(cx, fp.wrapping_add(2048), v0, a0, a1);
		v10 = ceq_r(cne_r(and_r(v7, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
		v11 = v10;
		v12 = and_r(v0, v11);
		v13 = any(&v12);
		if v13 {
			v15 = i85e9a0bd5e987a67(cx, fp.wrapping_add(2048), v12, a0, a1);
			v18 = bsl_r(v12, clt_r(and_r(v15, splat(65535u32 as u32)), splat(51u32 as u32)), v10);
			v21 = v18;
			break 'b3;
		} else {
			v21 = v10;
			break 'b3;
		}
	}
	return v21;
}

/// `probe_of2`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1792e7b3f493f258(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: i64, a4: u32, a5: i64, a6: u64) {
	let mut v1: R<1>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: R<2>;
	v1 = k;
	v10 = (fp as u64).wrapping_add(6912);
	v11 = (fp as u64).wrapping_add(62464);
	i1350765690b361da(cx, fp.wrapping_add(44032), v1, a0, a1, v10.wrapping_sub(v11));
	v14 = fla((fp as u64).wrapping_add(6912), 384);
	v15 = (l64(v14)[first(&v1) & 15] as u64);
	core::ptr::copy((v15 as u64) as *const u8, (v10 as u64) as *mut u8, 384);
	v17 = (fp as u64).wrapping_add(7216);
	(((v17 as u64)) as *mut u32).write_unaligned(2u32);
	v19 = (fp as u64).wrapping_add(7192);
	v20 = (a2 as u64);
	(((v19 as u64)) as *mut u64).write_unaligned(((v20 | (((a4 as u64)).wrapping_shl(4u64 as u32)))));
	v25 = (fp as u64).wrapping_add(7176);
	(((v25 as u64)) as *mut i64).write_unaligned(a3);
	v27 = (fp as u64).wrapping_add(7184);
	(((v27 as u64)) as *mut i64).write_unaligned(a5);
	v29 = fla((fp as u64).wrapping_add(31744), 384);
	cpy(at((fp as u64).wrapping_add(31744).wrapping_add((a6 as u64)), iota(0), 384), [(v10 as u64); 16], &v1, 384);
	return ;
}

/// `state_get`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i17b8100a18eb868e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> i64 {
	let mut v0: R<1>;
	let mut v5: u32;
	let mut v6: u64;
	let mut v7: u64;
	let mut v10: i64;
	v0 = k;
	v5 = ie12928ce0b3cb6fe(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
	v6 = (fp as u64).wrapping_add(6400);
	v7 = (fp as u64).wrapping_add(18432);
	icdb6baaa31da4b6c(cx, fp.wrapping_add(9728), v0, a0, v5, v6.wrapping_sub(v7));
	v10 = i38f263d6c783b924(cx, fp.wrapping_add(9728), v0, v6, a2, a3);
	return v10;
}


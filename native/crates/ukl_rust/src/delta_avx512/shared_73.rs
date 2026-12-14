//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `delta_runs_cap`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic8f2c59594f49a95(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64) -> u32 {
	let mut v5: R<1>;
	let mut v9: u32;
	let mut v12: u64;
	let mut v13: u64;
	let mut v23: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v29: u64;
	let mut v33: bool;
	'b4: {
		v5 = k;
		v9 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u64 < a1)) {
			(v12, v13) = (0u64, a1);
			'l3: loop {
				'b7: {
					v17 = v12.wrapping_add(v13.wrapping_sub(v12).wrapping_add(1u64).checked_div(2u64).unwrap_or(0));
					v18 = ib5b3323c62ea77f3(cx, fp.wrapping_add(2048), v5, a0, v9, v17);
					if ((320u64.wrapping_add(v18.wrapping_sub(320u64)) <= a1)) {
						(v31, v32) = (v17, v13);
						break 'b7;
					} else {
						v29 = v17.wrapping_sub(1u64);
						(v31, v32) = (v12, v29);
						break 'b7;
					}
				}
				v33 = any(&v5);
				if v33 {
					if ((v31 < v32)) {
						(v12, v13) = (v31, v32);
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
			v23 = 0u64;
			break 'b4;
		}
	}
	return ((v23 as u32));
}

/// `consolidate_open_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic8fed8f811ed7da2(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v60: R<2>;
	let mut v61: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u32;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v109: R<1>;
	let mut v106: u32;
	let mut v107: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: u32;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v126: R<2>;
	let mut v127: u64;
	let mut v128: u64;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v135: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: u64;
	let mut v139: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: R<2>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v123: R<1>;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v154: u64;
	let mut v156: u32;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u64;
	let mut v173: u64;
	let mut v174: bool;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v182: R<1>;
	let mut v186: u32;
	let mut v187: u64;
	let mut v188: R<2>;
	let mut v190: R<2>;
	let mut v192: R<1>;
	let mut v193: u64;
	let mut v194: u64;
	let mut v197: R<2>;
	let mut v199: u64;
	let mut v200: u32;
	let mut v201: bool;
	let mut v209: bool;
	let mut v206: u32;
	let mut v207: bool;
	let mut v212: R<2>;
	let mut v213: u64;
	let mut v214: u64;
	let mut v220: u32;
	let mut v221: bool;
	let mut v228: bool;
	let mut v225: u32;
	let mut v226: bool;
	let mut v231: R<2>;
	let mut v232: u64;
	let mut v233: u64;
	v7 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(8704);
	v57 = (fp as u64).wrapping_add(81920);
	i9698089b3dd3cd53(cx, fp.wrapping_add(65024), v7, v56.wrapping_sub(v57));
	v60 = fla((fp as u64).wrapping_add(8704), 176);
	v61 = (l64(v60)[first(&v7) & 15] as u64);
	core::ptr::copy((v61 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v63 = iaa5f307f01ec3341(cx, fp.wrapping_add(65024), v7, a29);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = id1ba8af78dbc54b1(cx, fp.wrapping_add(65024), v7, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v54) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v83 = a29.wrapping_sub(v67);
			v85 = ceq_r(a30, splat(0u32 as u32));
			v86 = and_r(v7, v85);
			v87 = any(&v86);
			if v87 {
				'b8: {
					v89 = a27.wrapping_add(0u64);
					v94 = (((v81.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v95 = (v83 >= v94);
					if v95 {
						v109 = splat(if v95 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v106 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v107 = (v106 != 0u32);
							if v107 {
								v122 = splat(if v107 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v118 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v120 = bsl_r(v86, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
								v122 = v120;
								break 'b13;
							}
						}
						v123 = bsl_r(v86, v122, splat(if v95 { u32::MAX } else { 0 }));
						v109 = v123;
						break 'b8;
					}
				}
				v110 = v109;
				v111 = bic_r(v86, v110);
				v113 = (words1(bsl_r(v111, splat(0u32 as u32), splat(1u32 as u32)))[first(&v86) & 15] as u32);
				(((v89 as u64)) as *mut u32).write_unaligned(v113);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v100 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v101 = (v100 != 0u32);
		if v101 {
			return ;
		} else {
			'b16: {
				v126 = fla((fp as u64).wrapping_add(20992), 216);
				v127 = (fp as u64).wrapping_add(20992);
				v128 = (fp as u64).wrapping_add(84992);
				i8c83ba5cc216652d(cx, fp.wrapping_add(65024), v7, v56, v71, v74, true, v127.wrapping_sub(v128));
				v132 = ld_u64(((fp as u64).wrapping_add(20992).wrapping_add(192u64)) as *const u8, iota(0), 216);
				v134 = ld_u32(((fp as u64).wrapping_add(20992).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v135 = v71.wrapping_add(4u64);
				v136 = (((v135 as u64)) as *const u32).read_unaligned();
				v137 = i69bb0c54529c180e(cx, fp.wrapping_add(65024), v7, v56, v136);
				v138 = (fp as u64).wrapping_add(34816);
				v139 = (fp as u64).wrapping_add(68096);
				i9544cc2ab58bbe17(cx, fp.wrapping_add(65024), v7, v137, v134, v138.wrapping_sub(v139));
				v142 = (((v135 as u64)) as *const u32).read_unaligned();
				v143 = i69bb0c54529c180e(cx, fp.wrapping_add(65024), v7, v56, v142);
				v144 = fla((fp as u64).wrapping_add(34816), 64);
				ic2a536f0b9d288e5(cx, fp.wrapping_add(65024), v7, v144, a30, a31, a27);
				v146 = cne_r(a30, splat(0u32 as u32));
				v147 = v146;
				v148 = bic_r(v7, v147);
				v149 = any(&v148);
				if v149 {
					v151 = fla((fp as u64).wrapping_add(65024), 64);
					cpyb((fp as u64).wrapping_add(65024), (fp as u64).wrapping_add(34816), &v148, 64);
					v153 = ld_u64(((fp as u64).wrapping_add(65024)) as *const u8, iota(0), 64);
					v154 = (((fp as u64).wrapping_add(65024).wrapping_add(first(&v148) as u64 * 64)) as *const u64).read_unaligned();
					v156 = (((v154.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v158 = bsl_r(v148, splat(if ((v156 != 0u32)) { u32::MAX } else { 0 }), v146);
					v161 = v158;
					break 'b16;
				} else {
					v161 = v146;
					break 'b16;
				}
			}
			v162 = v161;
			v163 = and_r(v7, v162);
			v164 = bic_r(v7, v163);
			v165 = any(&v164);
			if v165 {
				v168 = (((v71.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v169 = i69bb0c54529c180e(cx, fp.wrapping_add(65024), v164, v56, v168);
				v171 = (((v74.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v172 = v143.wrapping_add(432u64);
				v173 = (((fp as u64).wrapping_add(20992).wrapping_add(192u64).wrapping_add(first(&v164) as u64 * 216)) as *const u64).read_unaligned();
				v174 = i57a4437001ce19d5(cx, fp.wrapping_add(65024), v164, v173, v169, v171, v172);
				if ((!v174)) {
					v178 = fla((fp as u64).wrapping_add(65024), 64);
					cpyb((fp as u64).wrapping_add(65024), (fp as u64).wrapping_add(34816), &v164, 64);
					v180 = ld_u64(((fp as u64).wrapping_add(65024)) as *const u8, iota(0), 64);
					{ let mut b = bits(&v164); if b != 0 { let a = l64(add64(v180, splat64(8u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(6u32 as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o }; } } }
					return ;
				} else {
					if v165 {
						'b25: {
							v186 = (((v71.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v187 = i69bb0c54529c180e(cx, fp.wrapping_add(65024), v164, v56, v186);
							v188 = fla((fp as u64).wrapping_add(65024), 64);
							cpyb((fp as u64).wrapping_add(65024), (fp as u64).wrapping_add(34816), &v164, 64);
							v190 = ld_u64(((fp as u64).wrapping_add(65024)) as *const u8, iota(0), 64);
							v192 = lda_u32_o(add64(v190, splat64(4u64 as u64)), v164);
							v193 = (fp as u64).wrapping_add(39168);
							v194 = (fp as u64).wrapping_add(78848);
							i1ddf26122bc9f811(cx, fp.wrapping_add(65024), v164, splat64(v187 as u64), v126, v192, v193.wrapping_sub(v194));
							v197 = fla((fp as u64).wrapping_add(39168), 104);
							i50aa595e65c422f3(cx, fp.wrapping_add(65024), v164, v126, v144, v143, v197, 3u32, v82);
							v199 = v82.wrapping_add(360u64);
							v200 = (((v199 as u64)) as *const u32).read_unaligned();
							v201 = (v200 != 0u32);
							if v201 {
								v209 = v201;
								break 'b25;
							} else {
								v206 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v207 = (v206 != 0u32);
								v209 = v207;
								break 'b25;
							}
						}
						'b28: {
							if ((!v209)) {
								v212 = fla((fp as u64).wrapping_add(45824), 288);
								v213 = (fp as u64).wrapping_add(45824);
								v214 = (fp as u64).wrapping_add(90112);
								i04d4f0e12fefb54e(cx, fp.wrapping_add(65024), v164, v126, splat64(v143 as u64), v213.wrapping_sub(v214));
								i98096d56b33e6777(cx, fp.wrapping_add(65024), v164, v126, v143, v212, v82);
								break 'b28;
							} else {
								break 'b28;
							}
						}
						'b31: {
							v220 = (((v199 as u64)) as *const u32).read_unaligned();
							v221 = (v220 != 0u32);
							if v221 {
								v228 = v221;
								break 'b31;
							} else {
								v225 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v226 = (v225 != 0u32);
								v228 = v226;
								break 'b31;
							}
						}
						if ((!v228)) {
							v231 = fla((fp as u64).wrapping_add(55040), 288);
							v232 = (fp as u64).wrapping_add(55040);
							v233 = (fp as u64).wrapping_add(90112);
							i04d4f0e12fefb54e(cx, fp.wrapping_add(65024), v164, v126, splat64(v143 as u64), v232.wrapping_sub(v233));
							i072206edfb4cbf04(cx, fp.wrapping_add(65024), v164, v126, v143, v231, v82);
							return ;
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

/// `fx_own`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic90a20b75212083c(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u32;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	'b5: {
		v0 = k;
		v9 = 0u32;
		v10 = (l64(a0)[first(&v0) & 15] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = (l64(a1)[first(&v0) & 15] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v27 = lda_u32_o(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
				v28 = cne_r(v27, splat(4294967295u32 as u32));
				v29 = v28;
				v30 = and_r(v0, v29);
				v31 = R([{ let r = 0usize; vshlq_u32(v27.0[r], vdupq_n_s32(-3)) }]);
				v33 = lda_u32_o(add64(a1, splat64(36u64 as u64)), v30);
				v36 = and_r(v28, ceq_r(v31, v33));
				v37 = and_r(v0, v36);
				v38 = bic_r(v0, v36);
				v39 = any(&v37);
				if v39 {
					v45 = and_r(v27, splat(7));
					v48 = v45;
					break 'b6;
				} else {
					v48 = splat(v9 as u32);
					break 'b6;
				}
			}
			v49 = bsl_r(v38, splat(4294967295u32 as u32), v48);
			v43 = v49;
			break 'b5;
		} else {
			v41 = ie625f28ae00be32c(cx, fp.wrapping_add(0), v0, v10, v14, a2);
			v43 = v41;
			break 'b5;
		}
	}
	return v43;
}

/// `consolidate_count_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic92c97e44adac33e(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v52: i32;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v62: R<2>;
	let mut v63: u64;
	let mut v65: u32;
	let mut v69: u32;
	let mut v73: u64;
	let mut v76: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v91: u64;
	let mut v96: u32;
	let mut v97: bool;
	let mut v111: R<1>;
	let mut v108: u32;
	let mut v109: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v115: u32;
	let mut v124: R<1>;
	let mut v120: u32;
	let mut v122: R<1>;
	let mut v128: R<2>;
	let mut v129: u64;
	let mut v130: u64;
	let mut v134: R<1>;
	let mut v135: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: R<2>;
	let mut v139: u64;
	let mut v140: u64;
	let mut v144: R<2>;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v152: u64;
	let mut v154: u32;
	let mut v155: u32;
	let mut v156: u32;
	let mut v125: R<1>;
	let mut v159: R<1>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v183: u32;
	let mut v184: u32;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v189: u32;
	let mut v190: u32;
	let mut v191: bool;
	let mut v193: u32;
	let mut v201: u64;
	let mut v202: u32;
	let mut v203: u32;
	let mut v208: u32;
	v5 = k;
	v52 = 0i32;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (fp as u64).wrapping_add(8704);
	v59 = (fp as u64).wrapping_add(57856);
	i9698089b3dd3cd53(cx, fp.wrapping_add(40960), v5, v58.wrapping_sub(v59));
	v62 = fla((fp as u64).wrapping_add(8704), 176);
	v63 = (l64(v62)[first(&v5) & 15] as u64);
	core::ptr::copy((v63 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v65 = iaa5f307f01ec3341(cx, fp.wrapping_add(40960), v5, a29);
	if ((v65 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v69 = id1ba8af78dbc54b1(cx, fp.wrapping_add(40960), v5, v65);
			v73 = a1.wrapping_add((((v65.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v76 = a2.wrapping_add(((v65.wrapping_mul(v56) as u64)));
			v82 = ((v65.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v83 = a4.wrapping_add(v82);
			v84 = a5.wrapping_add(v82);
			v85 = a29.wrapping_sub(v69);
			v87 = ceq_r(a30, splat(0u32 as u32));
			v88 = and_r(v5, v87);
			v89 = any(&v88);
			if v89 {
				'b8: {
					v91 = a27.wrapping_add(0u64);
					v96 = (((v83.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v97 = (v85 >= v96);
					if v97 {
						v111 = splat(if v97 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v108 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v109 = (v108 != 0u32);
							if v109 {
								v124 = splat(if v109 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v120 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v122 = bsl_r(v88, splat(if ((v120 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
								v124 = v122;
								break 'b13;
							}
						}
						v125 = bsl_r(v88, v124, splat(if v97 { u32::MAX } else { 0 }));
						v111 = v125;
						break 'b8;
					}
				}
				v112 = v111;
				v113 = bic_r(v88, v112);
				v115 = (words1(bsl_r(v113, splat(0u32 as u32), splat(1u32 as u32)))[first(&v88) & 15] as u32);
				(((v91 as u64)) as *mut u32).write_unaligned(v115);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v102 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v103 = (v102 != 0u32);
		if v103 {
			return ;
		} else {
			v128 = fla((fp as u64).wrapping_add(27904), 216);
			v129 = (fp as u64).wrapping_add(27904);
			v130 = (fp as u64).wrapping_add(60928);
			i8c83ba5cc216652d(cx, fp.wrapping_add(40960), v5, v58, v73, v76, true, v129.wrapping_sub(v130));
			v134 = ld_u32(((fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v135 = v73.wrapping_add(4u64);
			v136 = (((v135 as u64)) as *const u32).read_unaligned();
			v137 = i69bb0c54529c180e(cx, fp.wrapping_add(40960), v5, v58, v136);
			v138 = fla((fp as u64).wrapping_add(36864), 64);
			v139 = (fp as u64).wrapping_add(36864);
			v140 = (fp as u64).wrapping_add(44032);
			i9544cc2ab58bbe17(cx, fp.wrapping_add(40960), v5, v137, v134, v139.wrapping_sub(v140));
			v144 = ld_u64(((fp as u64).wrapping_add(36864).wrapping_add(0u64)) as *const u8, iota(0), 64);
			v146 = ld_u32(((fp as u64).wrapping_add(36864).wrapping_add(24u64)) as *const u8, iota(0), 64);
			v148 = ld_u32(((fp as u64).wrapping_add(36864).wrapping_add(28u64)) as *const u8, iota(0), 64);
			v150 = ld_u32(((fp as u64).wrapping_add(36864).wrapping_add(32u64)) as *const u8, iota(0), 64);
			v151 = (((v135 as u64)) as *const u32).read_unaligned();
			v152 = i69bb0c54529c180e(cx, fp.wrapping_add(40960), v5, v58, v151);
			(v154, v155, v156) = (0u32, 0u32, 0u32);
			'l14: loop {
				'b17: {
					v159 = add_r(splat(v85.wrapping_mul(64u32).wrapping_add(v154) as u32), a30);
					v161 = clt_r(add_r(splat(v154 as u32), a30), splat(64u32 as u32));
					v164 = and_r(v161, clt_r(v159, v134));
					v165 = and_r(v5, v164);
					v166 = bic_r(v5, v164);
					v167 = any(&v165);
					if v167 {
						v174 = lda_u32(add64(v144, cat_w(add_r(v146, mul_r(splat(4u32 as u32), v159)), R([vdupq_n_u32(0); 1]))), v165);
						v177 = v174;
						break 'b17;
					} else {
						v177 = splat(v52 as u32);
						break 'b17;
					}
				}
				'b22: {
					v178 = bsl_r(v166, splat((0i64 as i32) as u32), v177);
					v180 = cne_r(v178, splat((0i64 as i32) as u32));
					v181 = bic_r(v5, v180);
					v183 = i5c351b337da47a6e(cx, fp.wrapping_add(40960), v5, bsl_r(v181, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
					v184 = v155.wrapping_add(v183);
					v186 = R([{ let r = 0usize; vcgtq_s32(vreinterpretq_s32_u32(v178.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
					v187 = bic_r(v5, v186);
					v189 = i5c351b337da47a6e(cx, fp.wrapping_add(40960), v5, bsl_r(v187, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
					v190 = v156.wrapping_add(v189);
					v191 = any(&v5);
					if v191 {
						v193 = v154.wrapping_add(a31);
						if v191 {
							if ((v193 < 64u32)) {
								(v154, v155, v156) = (v193, v184, v190);
								continue 'l14;
							} else {
								break 'b22;
							}
						} else {
							break 'b22;
						}
					} else {
						break 'b22;
					}
				}
				if v89 {
					v201 = (((fp as u64).wrapping_add(36864).wrapping_add(0u64).wrapping_add(first(&v88) as u64 * 64)) as *const u64).read_unaligned();
					v202 = (((fp as u64).wrapping_add(36864).wrapping_add(28u64).wrapping_add(first(&v88) as u64 * 64)) as *const u32).read_unaligned();
					v203 = 4u32.wrapping_mul(v85);
					(((v201.wrapping_add(((v202.wrapping_add(v203) as u64))) as u64)) as *mut u32).write_unaligned(v184);
					v208 = (((fp as u64).wrapping_add(36864).wrapping_add(32u64).wrapping_add(first(&v88) as u64 * 64)) as *const u32).read_unaligned();
					(((v201.wrapping_add(((v208.wrapping_add(v203) as u64))) as u64)) as *mut u32).write_unaligned(v190);
					return ;
				} else {
					return ;
				}
			}
		}
	}
}

/// `probe_outside`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic958d8e502e2fb70(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v9: R<2>;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<1>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<2>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	'b3: {
		v1 = k;
		v9 = add64(a0, splat64(360u64 as u64));
		v10 = lda_u32(v9, v1);
		v12 = ceq_r(v10, splat(4294967295u32 as u32));
		v13 = and_r(v1, v12);
		v14 = bic_r(v1, v13);
		v15 = any(&v14);
		if v15 {
			v17 = lda_u32(v9, v14);
			v18 = i005962bb8fe9c4a7(cx, fp.wrapping_add(4096), v14, a1, a2, v17);
			v20 = lda_u64(add64(a0, splat64(368u64 as u64)), v14);
			v21 = lt64s(v18, v20);
			v22 = v21;
			v23 = bic_r(v14, v22);
			v25 = lda_u64(add64(a0, splat64(376u64 as u64)), v23);
			v28 = bsl_r(v14, orr_r(v21, lt64s(v25, v18)), splat(if false { u32::MAX } else { 0 }));
			v31 = v28;
			break 'b3;
		} else {
			v31 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v31;
}

/// `wv_xfits_but`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9c863c4601e0f39(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>, a6: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v20: bool;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v36: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v78: R<1>;
	let mut v81: R<2>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v127: u32;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v118: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	'b4: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v20 = false;
		v21 = (l64(a0)[first(&v2) & 15] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v2, v23);
		v25 = any(&v24);
		if v25 {
			(v32, v33, v34, v35) = (v2, 0u32, splat(if v20 { u32::MAX } else { 0 }), v10);
			'l3: loop {
				'b9: {
					v36 = any(&v32);
					if v36 {
						v43 = add64(a0, splat64(176u64 as u64));
						v44 = lda_u64(v43, v32);
						v48 = lda_u32(add64(v44, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v32);
						v50 = clt_r(splat(v33 as u32), v48);
						v51 = and_r(v32, v50);
						v52 = any(&v51);
						if v52 {
							'b12: {
								v58 = add_r(a2, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v33))) as u32));
								v59 = lda_u64(v43, v51);
								v62 = lda_u32(add64(v59, cat_w(v58, R([vdupq_n_u32(0); 1]))), v51);
								v64 = ceq_r(v62, splat(3u32 as u32));
								v65 = and_r(v51, v64);
								v66 = bic_r(v51, v64);
								v67 = any(&v65);
								if v67 {
									v70 = add64(a0, splat64(184u64 as u64));
									v71 = lda_u64(v70, v65);
									v72 = ic698424aa157fd1d(cx, fp.wrapping_add(12288), v65, a0, v71, a3, a4, a5, splat(v33 as u32));
									v73 = lda_u64(v70, v65);
									v74 = lda_u64(v43, v65);
									v78 = lda_u32(add64(v74, cat_w(add_r(v58, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v65);
									v81 = ic698424aa157fd1d(cx, fp.wrapping_add(12288), v65, a0, v73, a3, a4, a5, and_r(R([{ let r = 0usize; vshlq_u32(v78.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)));
									v83 = ne64(v72, v81);
									v84 = and_r(v65, v83);
									v85 = bsl_r(v84, splat(if false { u32::MAX } else { 0 }), v34);
									v86 = orr_r(v35, v84);
									(v89, v90) = (v85, v86);
									break 'b12;
								} else {
									(v89, v90) = (v34, v35);
									break 'b12;
								}
							}
							'b17: {
								v91 = any(&v66);
								if v91 {
									'b18: {
										v93 = cne_r(splat(v33 as u32), a6);
										v94 = v93;
										v95 = and_r(v66, v94);
										v96 = any(&v95);
										if v96 {
											v104 = i664fef8daf8de6d5(cx, fp.wrapping_add(12288), v95, a0, a1, a2, splat(v33 as u32));
											v105 = bsl_r(v95, v104, v93);
											v108 = v105;
											break 'b18;
										} else {
											v108 = v93;
											break 'b18;
										}
									}
									'b23: {
										v109 = v108;
										v110 = and_r(v66, v109);
										v111 = any(&v110);
										if v111 {
											v114 = lda_u64(add64(a0, splat64(184u64 as u64)), v110);
											v115 = ic698424aa157fd1d(cx, fp.wrapping_add(12288), v110, a0, v114, a3, a4, a5, splat(v33 as u32));
											v116 = ifd872ef8d990a5a2(cx, fp.wrapping_add(12288), v110, a0, a1, a2, splat(v33 as u32));
											v118 = bsl_r(v110, ne64(v115, v116), v108);
											v121 = v118;
											break 'b23;
										} else {
											v121 = v108;
											break 'b23;
										}
									}
									v122 = v121;
									v123 = and_r(v66, v122);
									v124 = bsl_r(v123, splat(if false { u32::MAX } else { 0 }), v89);
									v125 = orr_r(v90, v123);
									(v99, v100) = (v125, v124);
									break 'b17;
								} else {
									(v99, v100) = (v90, v89);
									break 'b17;
								}
							}
							v101 = bic_r(v51, v99);
							v102 = any(&v101);
							if v102 {
								v127 = v33.wrapping_add(1u32);
								(v32, v33, v34, v35) = (v101, v127, v100, v99);
								continue 'l3;
							} else {
								(v38, v39) = (v99, v100);
								break 'b9;
							}
						} else {
							(v38, v39) = (v35, v34);
							break 'b9;
						}
					} else {
						(v38, v39) = (v35, v34);
						break 'b9;
					}
				}
				v40 = bic_r(v2, v38);
				v41 = bsl_r(v40, splat(if true { u32::MAX } else { 0 }), v39);
				v30 = v41;
				break 'b4;
			}
		} else {
			v28 = i20bb5158e64a766a(cx, fp.wrapping_add(0), v2, v21, a1, a2, a3, a4, a5, a6);
			v30 = v28;
			break 'b4;
		}
	}
	return v30;
}

/// `ch_next_step`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica23a496a03d5890(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: bool, a4: R<2>, a5: R<2>) -> R<1> {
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
	let mut v45: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v88: R<1>;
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
							v45 = (!a3);
							if v45 {
								v48 = lt64s(a4, v43);
								v49 = eq64(a4, v43);
								v54 = bsl_r(v39, ceq_r(orr_r(v48, and_r(v49, lt64s(a5, v44))), R([vdupq_n_u32(0); 1])), splat(if v45 { u32::MAX } else { 0 }));
								v57 = v54;
								break 'b11;
							} else {
								v57 = splat(if v45 { u32::MAX } else { 0 });
								break 'b11;
							}
						}
						'b16: {
							v58 = v57;
							v59 = and_r(v39, v58);
							v60 = bic_r(v39, v59);
							v61 = any(&v60);
							if v61 {
								'b17: {
									v63 = ceq_r(v32, splat(4294967295u32 as u32));
									v64 = v63;
									v65 = bic_r(v60, v64);
									v66 = any(&v65);
									if v66 {
										v73 = lt64s(v43, v33);
										v74 = eq64(v43, v33);
										v78 = bsl_r(v65, orr_r(v73, and_r(v74, lt64s(v44, v34))), v63);
										v81 = v78;
										break 'b17;
									} else {
										v81 = v63;
										break 'b17;
									}
								}
								v82 = v81;
								v83 = and_r(v60, v82);
								v84 = bsl_r(v83, v31, v32);
								v85 = bsl_w(v83, v43, v33);
								v86 = bsl_w(v83, v44, v34);
								(v69, v70, v71) = (v84, v85, v86);
								break 'b16;
							} else {
								(v69, v70, v71) = (v32, v33, v34);
								break 'b16;
							}
						}
						if v40 {
							v88 = id8de6f534f9a2dfd(cx, fp.wrapping_add(34816), v39, v19);
							(v30, v31, v32, v33, v34) = (v39, v88, v69, v70, v71);
							continue 'l4;
						} else {
							v28 = v69;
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

/// `own_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica44846f06a6f6fe(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v10: i64;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<1>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	'b3: {
		v0 = k;
		v10 = 0i64;
		v14 = lda_u32(add64(a0, splat64(24u64 as u64)), v0);
		v16 = cne_r(v14, splat(0u32 as u32));
		v17 = and_r(v0, v16);
		v18 = bic_r(v0, v16);
		v19 = any(&v17);
		if v19 {
			v21 = add64(a0, splat64(32u64 as u64));
			v23 = lda_u64(add64(a0, splat64(8u64 as u64)), v17);
			v25 = lda_u32(add64(a0, splat64(20u64 as u64)), v17);
			v30 = lda_u32_o(add64(v23, cat_w(add_r(v25, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v17);
			v31 = i6514df60bbd44411(cx, fp.wrapping_add(9216), v17, v21, v30, a2);
			v34 = v31;
			break 'b3;
		} else {
			v34 = splat64(v10 as u64);
			break 'b3;
		}
	}
	'b6: {
		v35 = any(&v18);
		if v35 {
			v37 = lda_u64(a0, v18);
			v39 = lda_u32(add64(a0, splat64(16u64 as u64)), v18);
			v41 = icde871dcc20bc5de(cx, fp.wrapping_add(10752), v18, v37, add_r(v39, splat(40u32 as u32)), a1, a2);
			v43 = bsl_w(v18, v41, v34);
			v46 = v43;
			break 'b6;
		} else {
			v46 = v34;
			break 'b6;
		}
	}
	return v46;
}

/// `po_choose_forms`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica503bb057aa1130(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64) {
	let mut v5: R<1>;
	let mut v33: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v43: u32;
	let mut v47: u32;
	let mut v51: u32;
	let mut v62: u32;
	let mut v56: bool;
	let mut v191: u32;
	let mut v73: u32;
	let mut v75: u32;
	let mut v77: u32;
	let mut v83: u32;
	let mut v86: u32;
	let mut v90: u32;
	let mut v98: u32;
	let mut v100: u32;
	let mut v102: u32;
	let mut v106: u32;
	let mut v107: bool;
	let mut v112: bool;
	let mut v110: bool;
	let mut v117: bool;
	let mut v115: bool;
	let mut v122: u32;
	let mut v126: u32;
	let mut v127: bool;
	let mut v132: bool;
	let mut v130: bool;
	let mut v137: bool;
	let mut v135: bool;
	let mut v144: u64;
	let mut v148: u32;
	let mut v149: u64;
	let mut v153: u64;
	let mut v158: u64;
	let mut v159: u64;
	let mut v162: u64;
	let mut v166: u64;
	let mut v167: u64;
	let mut v168: u64;
	let mut v173: u64;
	let mut v174: u64;
	let mut v175: u64;
	let mut v180: u64;
	let mut v183: u64;
	let mut v188: u32;
	v5 = k;
	v33 = (((a0.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
	if ((0u32 < v33)) {
		v36 = 0u32;
		'l3: loop {
			'b6: {
				v38 = (((a0.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
				v43 = (((a0.wrapping_add(((v38.wrapping_add(4u32.wrapping_mul(v36)) as u64))) as u64)) as *const u32).read_unaligned();
				v47 = (((a0.wrapping_add(((v43.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
				v51 = (((a0.wrapping_add(((v43.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
				if ((v51 != 4u32)) {
					break 'b6;
				} else {
					v62 = (((a0.wrapping_add(((v43.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v62 != 4294967295u32)) {
						break 'b6;
					} else {
						if ((((v47 & 2147483648u32)) == 0u32)) {
							break 'b6;
						} else {
							v73 = (((a0.wrapping_add(((v43.wrapping_add(36u32) as u64))) as u64)) as *const u32).read_unaligned();
							v75 = ((v47 & 255u32)).checked_div(4u32).unwrap_or(0);
							v77 = (((a0.wrapping_add(584u64) as u64)) as *const u32).read_unaligned();
							v83 = (((a0.wrapping_add(((2560u32.wrapping_add(24u32.wrapping_mul(v73)).wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
							v86 = v77.wrapping_add(184u32.wrapping_mul(v83.wrapping_add(v75)));
							v90 = (((a0.wrapping_add(((v86.wrapping_add(44u32) as u64))) as u64)) as *const u32).read_unaligned();
							if ((((v90 & 7u32)) == 0u32)) {
								break 'b6;
							} else {
								'b21: {
									v98 = (((a0.wrapping_add(((v86.wrapping_add(36u32) as u64))) as u64)) as *const u32).read_unaligned();
									v100 = v36.wrapping_add(v98).wrapping_sub(2u32);
									v102 = 336u32.wrapping_add(4488u32.wrapping_mul(v36));
									v106 = (((a1.wrapping_add(((v102.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
									v107 = (v106 == 1u32);
									if v107 {
										v112 = v107;
										break 'b21;
									} else {
										v110 = (v106 == 2u32);
										v112 = v110;
										break 'b21;
									}
								}
								'b24: {
									if v112 {
										v117 = v112;
										break 'b24;
									} else {
										v115 = (v106 == 5u32);
										v117 = v115;
										break 'b24;
									}
								}
								if ((!v117)) {
									break 'b6;
								} else {
									'b29: {
										v122 = 336u32.wrapping_add(4488u32.wrapping_mul(v100));
										v126 = (((a1.wrapping_add(((v122.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
										v127 = (v126 == 1u32);
										if v127 {
											v132 = v127;
											break 'b29;
										} else {
											v130 = (v126 == 2u32);
											v132 = v130;
											break 'b29;
										}
									}
									'b32: {
										if v132 {
											v137 = v132;
											break 'b32;
										} else {
											v135 = (v126 == 5u32);
											v137 = v135;
											break 'b32;
										}
									}
									if ((!v137)) {
										break 'b6;
									} else {
										'b37: {
											v144 = (((a1.wrapping_add(((v102.wrapping_add(0u32) as u64))) as u64)) as *const u64).read_unaligned();
											v148 = (((a1.wrapping_add(((v102.wrapping_add(152u32) as u64))) as u64)) as *const u32).read_unaligned();
											v149 = (v148 as u64);
											v153 = (((a1.wrapping_add(((v122.wrapping_add(1704u32) as u64))) as u64)) as *const u64).read_unaligned();
											if ((v153 == 0u64)) {
												v158 = 1u64;
												break 'b37;
											} else {
												v158 = v153;
												break 'b37;
											}
										}
										'b40: {
											v159 = (v158.leading_zeros() as u64);
											v162 = (64u32.wrapping_sub(((v159 as u32))) as u64);
											v166 = (((a1.wrapping_add(((v122.wrapping_add(0u32) as u64))) as u64)) as *const u64).read_unaligned();
											v167 = iccbe3804073300ad(cx, fp.wrapping_add(5120), v5, v158, v162);
											v168 = v166.wrapping_add(v167);
											if ((v168 < v166)) {
												v173 = 18446744073709551615u64;
												break 'b40;
											} else {
												v173 = v168;
												break 'b40;
											}
										}
										'b43: {
											v174 = iccbe3804073300ad(cx, fp.wrapping_add(5120), v5, v149, v162);
											v175 = v173.wrapping_add(v174);
											if ((v175 < v173)) {
												v180 = 18446744073709551615u64;
												break 'b43;
											} else {
												v180 = v175;
												break 'b43;
											}
										}
										'b46: {
											v183 = a0.wrapping_add(((v86.wrapping_add(48u32) as u64)));
											if ((v180 < v144)) {
												v188 = 1u32;
												break 'b46;
											} else {
												v188 = 0u32;
												break 'b46;
											}
										}
										(((v183 as u64)) as *mut u32).write_unaligned(v188);
										break 'b6;
									}
								}
							}
						}
					}
				}
			}
			v56 = any(&v5);
			if v56 {
				v191 = v36.wrapping_add(1u32);
				if v56 {
					if ((v191 < v33)) {
						v36 = v191;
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

/// `phase_parts`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica53b94027d98935(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>) {
	let mut v1: R<1>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v57: u32;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v62: u64;
	let mut v79: u64;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v70: u32;
	v1 = k;
	v17 = fla((fp as u64).wrapping_add(13568), 24);
	v18 = (fp as u64).wrapping_add(13568);
	v19 = (fp as u64).wrapping_add(19968);
	i1284a463acb8d08b(cx, fp.wrapping_add(16896), v1, a1, a4, v18.wrapping_sub(v19));
	v23 = ld_u32(((fp as u64).wrapping_add(13568).wrapping_add(0u64)) as *const u8, iota(0), 24);
	v25 = ld_u32(((fp as u64).wrapping_add(13568).wrapping_add(4u64)) as *const u8, iota(0), 24);
	v27 = ld_u32(((fp as u64).wrapping_add(13568).wrapping_add(8u64)) as *const u8, iota(0), 24);
	v29 = ld_u32(((fp as u64).wrapping_add(13568).wrapping_add(12u64)) as *const u8, iota(0), 24);
	v31 = ld_u32(((fp as u64).wrapping_add(13568).wrapping_add(16u64)) as *const u8, iota(0), 24);
	v33 = ld_u32(((fp as u64).wrapping_add(13568).wrapping_add(20u64)) as *const u8, iota(0), 24);
	v34 = fla((fp as u64).wrapping_add(14336), 4);
	zrow((fp as u64).wrapping_add(14336), &v1, 48);
	v36 = i5b685e4f71e4a228(cx, fp.wrapping_add(16896), v1, a0, a1, v23);
	{ let v: R<2> = v36; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v1, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v1, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
	v38 = fla((fp as u64).wrapping_add(14592), 4);
	v39 = i171075d7e25d8885(cx, fp.wrapping_add(16896), v1, a1, a2, v25);
	v40 = i171075d7e25d8885(cx, fp.wrapping_add(16896), v1, a1, a2, v23);
	{ let v: R<2> = sub64(v39, v40); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v1, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v1, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14592)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
	v44 = fla((fp as u64).wrapping_add(14848), 4);
	{ let v: R<2> = cat_w(v29, R([vdupq_n_u32(0); 1])); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v1, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v1, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14848)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
	v47 = fla((fp as u64).wrapping_add(15104), 4);
	{ let v: R<2> = cat_w(v31, R([vdupq_n_u32(0); 1])); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v1, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v1, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15104)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
	v50 = fla((fp as u64).wrapping_add(15360), 4);
	{ let v: R<2> = cat_w(v27, R([vdupq_n_u32(0); 1])); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v1, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v1, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
	v53 = fla((fp as u64).wrapping_add(15616), 4);
	{ let v: R<2> = cat_w(v33, R([vdupq_n_u32(0); 1])); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v1, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v1, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
	v57 = 0u32;
	'l1: loop {
		v59 = lda_u64(add64(a3, splat64(344u64 as u64)), v1);
		v60 = lo::<1, 2>(v59);
		v62 = ((v57 as u64)).wrapping_mul(8u64);
		v79 = v62.wrapping_shl(5u64 as u32);
		v64 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336).wrapping_add((v79 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14336).wrapping_add((v79 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
		v65 = add_r(v60, splat(40u32 as u32));
		v67 = i9321bbb19091fefe(cx, fp.wrapping_add(18944), v1, a3, v65, a4, v57, v64);
		v68 = any(&v1);
		if v68 {
			v70 = v57.wrapping_add(1u32);
			if v68 {
				if ((v70 < 6u32)) {
					v57 = v70;
					continue 'l1;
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

/// `cache_open_open_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica6bf9ecf9c1bd0c(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v15: R<1>;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v62: R<2>;
	let mut v63: u64;
	let mut v65: u32;
	let mut v69: u32;
	let mut v73: u64;
	let mut v76: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v94: bool;
	let mut v91: u32;
	let mut v92: bool;
	let mut v99: R<1>;
	let mut v104: u32;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u64;
	let mut v125: bool;
	let mut v129: u64;
	let mut v130: bool;
	let mut v133: bool;
	let mut v136: u64;
	let mut v140: u32;
	v15 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (fp as u64).wrapping_add(7936);
	v59 = (fp as u64).wrapping_add(38400);
	i9698089b3dd3cd53(cx, fp.wrapping_add(21504), v15, v58.wrapping_sub(v59));
	v62 = fla((fp as u64).wrapping_add(7936), 176);
	v63 = (l64(v62)[first(&v15) & 15] as u64);
	core::ptr::copy((v63 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v65 = iaa5f307f01ec3341(cx, fp.wrapping_add(21504), v15, a27);
	if ((v65 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v69 = id1ba8af78dbc54b1(cx, fp.wrapping_add(21504), v15, v65);
			v73 = a1.wrapping_add((((v65.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v76 = a2.wrapping_add(((v65.wrapping_mul(v56) as u64)));
			v82 = ((v65.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v83 = a4.wrapping_add(v82);
			v84 = a5.wrapping_add(v82);
			v86 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v87 = (v86 != 0u32);
			if v87 {
				v94 = v87;
				break 'b5;
			} else {
				v91 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v92 = (v91 != 0u32);
				v94 = v92;
				break 'b5;
			}
		}
		if v94 {
			return ;
		} else {
			v99 = add_r(splat(a27.wrapping_sub(v69).wrapping_mul(16u32) as u32), a28);
			v104 = (((v83.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v106 = cge_r(v99, splat(v104 as u32));
			v107 = and_r(v15, v106);
			v108 = bic_r(v15, v107);
			v109 = any(&v108);
			if v109 {
				v112 = cne_r(v99, splat(0u32 as u32));
				v113 = and_r(v108, v112);
				v114 = orr_r(v107, v113);
				v115 = bic_r(v108, v114);
				v116 = any(&v115);
				if v116 {
					'b14: {
						v120 = (((v73.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v121 = i69bb0c54529c180e(cx, fp.wrapping_add(21504), v115, v58, v120);
						v122 = (((v76 as u64)) as *const u64).read_unaligned();
						v123 = v121.wrapping_add(336u64);
						v124 = (((v123 as u64)) as *const u64).read_unaligned();
						v125 = (v124 == 0u64);
						if v125 {
							v129 = (((v121.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
							v130 = (v129 == v122);
							v133 = v130;
							break 'b14;
						} else {
							v133 = v125;
							break 'b14;
						}
					}
					'b17: {
						(((v121.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(64u64);
						v136 = v121.wrapping_add(344u64);
						if v133 {
							v140 = 1u32;
							break 'b17;
						} else {
							v140 = 0u32;
							break 'b17;
						}
					}
					'b20: {
						(((v136 as u64)) as *mut u64).write_unaligned(((v140 as u64)));
						if ((!v133)) {
							(((v121.wrapping_add(352u64) as u64)) as *mut u64).write_unaligned(0u64);
							(((v121.wrapping_add(360u64) as u64)) as *mut u64).write_unaligned(0u64);
							(((v121.wrapping_add(368u64) as u64)) as *mut u64).write_unaligned(0u64);
							(((v121.wrapping_add(376u64) as u64)) as *mut u64).write_unaligned(0u64);
							(((v121.wrapping_add(328u64) as u64)) as *mut u64).write_unaligned(0u64);
							break 'b20;
						} else {
							break 'b20;
						}
					}
					(((v123 as u64)) as *mut u64).write_unaligned(1u64);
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

/// `probe_none`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica855d72ba1e090d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u64) {
	let mut v2: R<1>;
	let mut v33: u64;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	v2 = k;
	v33 = (fp as u64).wrapping_add(5888);
	core::ptr::copy((a0 as u64) as *const u8, (v33 as u64) as *mut u8, 176);
	v35 = fla((fp as u64).wrapping_add(18432), 384);
	v36 = add64(splat64(a2 as u64), v35);
	v37 = add64(v36, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(0u64), iota(0), 384), [(v33.wrapping_add(0u64) as u64); 16], &v2, 176);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(176u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(264u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(272u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(280u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(288u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(296u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(300u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(304u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, a1, |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(308u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(312u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, a1, |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(316u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(320u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(324u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(328u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(332u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(336u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(340u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(65u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(344u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(352u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(360u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(368u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(18432).wrapping_add((a2 as u64)).wrapping_add(376u64)).wrapping_add(j as u64 * 384)) as *mut u8);
	return ;
}

/// `drop_parts_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icafb6bbc45e1165b(cx: Cx) {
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
	i25cda62bee9ac442(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_run_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icb3ad56b19bda653(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) -> i64 {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: u32;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: i64;
	v0 = k;
	v9 = (((a1 as u64)) as *const u64).read_unaligned();
	v11 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
	v16 = (((v9.wrapping_add((((v11.wrapping_add(a2) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v17 = i69bb0c54529c180e(cx, fp.wrapping_add(16896), v0, a0, v16);
	v19 = i268fd943359c15b0(cx, fp.wrapping_add(8704), v0, v17, ((a3 & 268435455u32)), a4);
	return v19;
}

/// `wv_xval`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icb4d77e0affa92c5(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v11: u64;
	let mut v14: u32;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v37: R<2>;
	let mut v26: u32;
	let mut v27: u64;
	let mut v31: u32;
	let mut v35: i64;
	'b3: {
		v1 = k;
		v11 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v14 = (((v11.wrapping_add(((a2 as u64))) as u64)) as *const u32).read_unaligned();
		if ((v14 == 2u32)) {
			v20 = (((v11.wrapping_add(((a2.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v21 = i1fecc0f8eb4438bb(cx, fp.wrapping_add(10752), v1, a0, a1, v20);
			v37 = v21;
			break 'b3;
		} else {
			v26 = (((v11.wrapping_add(((a2.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v27 = (v26 as u64);
			v31 = (((v11.wrapping_add(((a2.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
			v35 = (((v27 | (((v31 as u64)).wrapping_shl(32u64 as u32)))) as i64);
			v37 = splat64(v35 as u64);
			break 'b3;
		}
	}
	return v37;
}

/// `hp_up_near`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icb90d80a4a4b90aa(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v79: R<1>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 1]);
	(v12, v13, v14) = (v0, a2, v4);
	'l1: loop {
		v15 = any(&v12);
		if v15 {
			v19 = cgt_r(R([{ let r = 0usize; vshlq_u32(v13.0[r], vdupq_n_s32(-1)) }]), splat(0u32 as u32));
			v20 = and_r(v12, v19);
			v21 = any(&v20);
			if v21 {
				v27 = mul_r(splat(2u32 as u32), R([{ let r = 0usize; vshlq_u32(sub_r(R([{ let r = 0usize; vshlq_u32(v13.0[r], vdupq_n_s32(-1)) }]), splat(1u32 as u32)).0[r], vdupq_n_s32(-1)) }]));
				v29 = lda_u32(add64(a1, splat64(4u64 as u64)), v20);
				v30 = lda_u32(a1, v20);
				v31 = mul_r(splat(8u32 as u32), v13);
				v35 = lda_u64(add64(a0, cat_w(add_r(v30, v31), R([vdupq_n_u32(0); 1]))), v20);
				v36 = lda_u32(a1, v20);
				v37 = mul_r(splat(8u32 as u32), v27);
				v41 = lda_u64(add64(a0, cat_w(add_r(v36, v37), R([vdupq_n_u32(0); 1]))), v20);
				v43 = ceq_r(v29, splat(3u32 as u32));
				v44 = bic_r(v20, v43);
				v46 = and_r(lt64s(v35, v41), splat(1));
				v52 = ceq_r(cne_r(bsl_r(v44, and_r(lt64s(v41, v35), splat(1)), v46), R([vdupq_n_u32(0); 1])), R([vdupq_n_u32(0); 1]));
				v53 = and_r(v20, v52);
				v54 = orr_r(v14, v53);
				v55 = bic_r(v20, v54);
				v56 = any(&v55);
				if v56 {
					v59 = lda_u32(a1, v55);
					v63 = lda_u64(add64(a0, cat_w(add_r(v59, v31), R([vdupq_n_u32(0); 1]))), v55);
					v64 = lda_u32(a1, v55);
					v67 = add64(a0, cat_w(add_r(v64, v31), R([vdupq_n_u32(0); 1])));
					v68 = lda_u32(a1, v55);
					v72 = lda_u64(add64(a0, cat_w(add_r(v68, v37), R([vdupq_n_u32(0); 1]))), v55);
					sta_u64(v67, v55, v72);
					v74 = lda_u32(a1, v55);
					sta_u64(add64(a0, cat_w(add_r(v74, v37), R([vdupq_n_u32(0); 1]))), v55, v63);
					v79 = bsl_r(v55, v27, v13);
					(v12, v13, v14) = (v55, v79, v54);
					continue 'l1;
				} else {
					(v12, v13, v14) = (v55, v13, v54);
					continue 'l1;
				}
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `k0_relation`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icb9566cb7941382c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64, a3: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v9: u32;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v19: R<1>;
	let mut v20: u32;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	'b3: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v9 = 0u32;
		v10 = i99caa22c78f640d6(cx, fp.wrapping_add(2048), v0, a0, a1, 7u32);
		v12 = ceq_r(v10, splat(4294967295u32 as u32));
		v13 = and_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			(((a3 as u64)) as *mut u32).write_unaligned(a1);
			(v19, v20) = (v13, 3u32);
			break 'b3;
		} else {
			(v19, v20) = (v7, v9);
			break 'b3;
		}
	}
	'b6: {
		v21 = bic_r(v0, v19);
		v22 = any(&v21);
		if v22 {
			v24 = i98b1fc010bdbb855(cx, fp.wrapping_add(2048), v21, a0, v10);
			(((a2 as u64)) as *mut i64).write_unaligned((l64(v24)[last(&v21)] as i64));
			v26 = bsl_r(v21, splat(4294967295u32 as u32), splat(v20 as u32));
			v29 = v26;
			break 'b6;
		} else {
			v29 = splat(v20 as u32);
			break 'b6;
		}
	}
	return v29;
}

/// `ukl_ld_window`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icbbe5ec146f32e2b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32) -> u64 {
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

/// `merge_enckeys`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icbd2ef8e49fc1b56(cx: Cx) {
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
	i93c4235c5ddeba24(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `probe_outside`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icc69576ebfb769e6(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v10: u32;
	let mut v26: R<1>;
	let mut v14: u32;
	let mut v15: R<2>;
	let mut v17: i64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v22: i64;
	let mut v24: R<1>;
	'b3: {
		v1 = k;
		v9 = a0.wrapping_add(360u64);
		v10 = (((v9 as u64)) as *const u32).read_unaligned();
		if ((v10 == 4294967295u32)) {
			v26 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v14 = (((v9 as u64)) as *const u32).read_unaligned();
			v15 = i378be8cc976de694(cx, fp.wrapping_add(4096), v1, a1, a2, v14);
			v17 = (((a0.wrapping_add(368u64) as u64)) as *const i64).read_unaligned();
			v18 = lt64s(v15, splat64(v17 as u64));
			v19 = v18;
			v20 = bic_r(v1, v19);
			v22 = (((base_on(&v20, (a0.wrapping_add(376u64) as u64)) as u64)) as *const i64).read_unaligned();
			v24 = orr_r(v18, lt64s(splat64(v22 as u64), v15));
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `seq_line`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icc7e6635b40f0a1d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: u64) {
	let mut v2: R<1>;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v40: u32;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v88: R<1>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	'b3: {
		v2 = k;
		v30 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
		v36 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
		v38 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v40 = (((a0.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v42 = clt_r(a1, splat(v30 as u32));
		v43 = bic_r(v2, v42);
		v44 = any(&v43);
		if v44 {
			v48 = clt_r(a1, splat(v30.wrapping_add(v32) as u32));
			v49 = bic_r(v43, v48);
			v51 = bsl_r(v43, bsl_r(v49, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
			v54 = v51;
			break 'b3;
		} else {
			v54 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		if v44 {
			v58 = clt_r(a1, splat(v30.wrapping_add(v32) as u32));
			v59 = bic_r(v43, v58);
			v60 = sub_r(a1, splat(v30 as u32));
			v63 = bsl_r(v43, bsl_r(v59, sub_r(v60, splat(v32 as u32)), v60), splat(0u32 as u32));
			v66 = v63;
			break 'b6;
		} else {
			v66 = splat(0u32 as u32);
			break 'b6;
		}
	}
	'b9: {
		v67 = (v34 == 2u32);
		if v67 {
			v69 = R([{ let r = 0usize; vshlq_u32(a3.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32))) }]);
			v72 = v69;
			break 'b9;
		} else {
			v72 = splat(0u32 as u32);
			break 'b9;
		}
	}
	'b12: {
		if v67 {
			v74 = sub_r(splat(v36 as u32), v72);
			v76 = clt_r(splat(4096u32 as u32), v74);
			v77 = bic_r(v2, v76);
			v78 = bsl_r(v77, v74, splat(4096u32 as u32));
			v81 = v78;
			break 'b12;
		} else {
			v81 = splat(v36 as u32);
			break 'b12;
		}
	}
	v82 = R([{ let r = 0usize; vshlq_u32(v72.0[r], vdupq_n_s32(-7)) }]);
	v88 = add_r(splat(v38 as u32), mul_r(add_r(mul_r(add_r(mul_r(a1, splat(v40 as u32)), v82), splat(6u32 as u32)), a2), splat(64u32 as u32)));
	v89 = fla((fp as u64).wrapping_add(5120), 32);
	v90 = add64(splat64(a4 as u64), v89);
	stj_u32(v2, v54, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, a1, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(4u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, a2, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, v66, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(12u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, v72, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, v81, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(20u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, v88, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, splat(384u32 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	return ;
}

/// `consolidate_count_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icc80939c9019e30e(cx: Cx) {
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
	i39b3130b6bc5d9aa(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `sk_sat_mul`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iccbe3804073300ad(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64) -> u64 {
	let mut v2: R<1>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v23: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v26: u64;
	let mut v28: u64;
	'b6: {
		'b5: {
			v2 = k;
			v7 = a0.wrapping_shr(32u64 as u32);
			v8 = (a0 & 4294967295u64);
			v9 = a1.wrapping_shr(32u64 as u32);
			v10 = (a1 & 4294967295u64);
			if ((v7 != 0u64)) {
				if ((v9 != 0u64)) {
					v23 = 18446744073709551615u64;
					break 'b6;
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		}
		v18 = v7.wrapping_mul(v10);
		v20 = v18.wrapping_add(v8.wrapping_mul(v9));
		if ((v20 > 4294967295u64)) {
			v23 = 18446744073709551615u64;
			break 'b6;
		} else {
			v26 = v8.wrapping_mul(v10);
			v28 = v26.wrapping_add(v20.wrapping_shl(32u64 as u32));
			if ((v28 < v26)) {
				v23 = 18446744073709551615u64;
				break 'b6;
			} else {
				v23 = v28;
				break 'b6;
			}
		}
	}
	return v23;
}

/// `delta_guard`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iccbe4ee296c5d8c8(cx: Cx) {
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
	let mut v27: u32;
	let mut v33: u32;
	let mut v37: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v61: R<1>;
	let mut v51: u32;
	let mut v56: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
		v2 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(1) as u64);
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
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
		v27 = (*cx.argv.add(25) as *const u32).read_unaligned();
		if ((v26 != 0)) {
			v33 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v37 = (((v26.wrapping_add((((v27 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v33 >= v37)) {
				return;
			} else {
				v42 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v47 = (((v26.wrapping_add((((v27.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v42 >= v47)) {
					return;
				} else {
					v51 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v56 = (((v26.wrapping_add((((v27.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v51 >= v56)) {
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
	v61 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i8ac2c44f0d7dabff(cx, fp.wrapping_add(8192), v1, v61);
	return;
}

/// `due_to_merge`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icd0493779975559f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v2: R<1>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v14: u32;
	let mut v24: u32;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u32;
	let mut v20: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: u64;
	let mut v36: u32;
	let mut v37: bool;
	'b4: {
		v2 = k;
		if ((a1 != 4294967295u32)) {
			(v12, v13, v14) = (a1, a2, 1u32);
			'l3: loop {
				v15 = i69bb0c54529c180e(cx, fp.wrapping_add(10752), v2, a0, v12);
				v17 = (((v15.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
				v19 = (((v15.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v20 = v17.wrapping_add(v19);
				if ((v13 <= v20.checked_div(2u32).unwrap_or(0))) {
					v24 = v14;
					break 'b4;
				} else {
					v29 = v13.wrapping_add(v20);
					v30 = v14.wrapping_add(1u32);
					v31 = (fp as u64).wrapping_add(7424);
					v32 = (fp as u64).wrapping_add(19456);
					icdb6baaa31da4b6c(cx, fp.wrapping_add(10752), v2, a0, v12, v31.wrapping_sub(v32));
					v36 = (((v31.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v37 = any(&v2);
					if v37 {
						if ((v36 != 4294967295u32)) {
							(v12, v13, v14) = (v36, v29, v30);
							continue 'l3;
						} else {
							v24 = v30;
							break 'b4;
						}
					} else {
						v24 = v30;
						break 'b4;
					}
				}
			}
		} else {
			v24 = 1u32;
			break 'b4;
		}
	}
	return v24;
}

/// `wave_retract_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icd0710c22ec5d2ea(cx: Cx) {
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
	ib280a75b6e295f0d(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `order_open_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icd78b3cb95f66fbf(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v41: bool;
	let mut v45: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v69: u64;
	let mut v71: u64;
	let mut v84: u32;
	let mut v85: R<1>;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v98: u32;
	let mut v99: bool;
	let mut v109: u32;
	let mut v110: bool;
	let mut v113: R<1>;
	let mut v124: R<1>;
	let mut v120: u32;
	let mut v122: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v126: R<1>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v137: R<1>;
	let mut v142: u64;
	let mut v145: u64;
	let mut v146: u64;
	let mut v148: u64;
	let mut v149: u64;
	let mut v153: bool;
	let mut v154: R<1>;
	let mut v156: u32;
	let mut v157: u64;
	let mut v158: bool;
	let mut v161: u32;
	let mut v162: R<1>;
	let mut v164: u32;
	let mut v169: u32;
	v6 = k;
	v41 = false;
	v45 = 0u32;
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7680);
	v54 = (fp as u64).wrapping_add(37376);
	i9698089b3dd3cd53(cx, fp.wrapping_add(20480), v6, v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(7680), 176);
	v58 = (l64(v57)[first(&v6) & 15] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v61 = cne_r(a27, splat(0u32 as u32));
	v62 = and_r(v6, v61);
	v63 = bic_r(v6, v62);
	v64 = any(&v63);
	if v64 {
		'b7: {
			if ((v46 == 0u32)) {
				v69 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v53 as u64) as *const u8, (v69 as u64) as *mut u8, 176);
				v71 = i87057725da760e23(cx, fp.wrapping_add(27136), v63, v69);
				if ((v71 != 0u64)) {
					(((v71.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v71.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v71.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v64 {
				if ((0u32 < v48)) {
					(v84, v85) = (0u32, splat(if v41 { u32::MAX } else { 0 }));
					'l13: loop {
						'b18: {
							v91 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v92 = a4.wrapping_add(v91);
							v93 = a5.wrapping_add(v91);
							v98 = (((v92.wrapping_add((((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v99 = (v98 != 0u32);
							if v99 {
								'b19: {
									v109 = (((v93.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v110 = (v109 != 0u32);
									if v110 {
										v124 = splat(if v110 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v120 = (((v93.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v122 = bsl_r(v63, splat(if ((v120 != 0u32)) { u32::MAX } else { 0 }), splat(if v110 { u32::MAX } else { 0 }));
										v124 = v122;
										break 'b19;
									}
								}
								v126 = bsl_r(v63, ceq_r(v124, R([vdupq_n_u32(0); 1])), splat(if v99 { u32::MAX } else { 0 }));
								v113 = v126;
								break 'b18;
							} else {
								v113 = splat(if v99 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v114 = v113;
							v115 = and_r(v63, v114);
							v116 = any(&v115);
							if v116 {
								v131 = v92.wrapping_add((((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64)));
								v132 = (((v131 as u64)) as *const u32).read_unaligned();
								(((v131 as u64)) as *mut u32).write_unaligned(v132.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b27: {
							v137 = bic_r(v63, v114);
							if v116 {
								v142 = a1.wrapping_add((((v84.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
								v145 = a2.wrapping_add(((v84.wrapping_mul(v52) as u64)));
								v146 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v53 as u64) as *const u8, (v146 as u64) as *mut u8, 176);
								v148 = (fp as u64).wrapping_add(32512);
								v149 = (fp as u64).wrapping_add(52224);
								if7f5bd54a1e9b500(cx, fp.wrapping_add(37888), v115, v146, v142, v145, v148.wrapping_sub(v149));
								v153 = ((((v148.wrapping_add(136u64) as u64)) as *const u8).read_unaligned() != 0);
								v154 = bsl_r(v115, splat(if v153 { u32::MAX } else { 0 }), v85);
								v156 = (((v142.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v157 = i69bb0c54529c180e(cx, fp.wrapping_add(37888), v115, v146, v156);
								v158 = v153;
								if v158 {
									(v161, v162) = (0u32, v154);
									break 'b27;
								} else {
									(v161, v162) = (1u32, v154);
									break 'b27;
								}
							} else {
								(v161, v162) = (v45, v85);
								break 'b27;
							}
						}
						v164 = (words1(bsl_r(v137, splat(0u32 as u32), splat(v161 as u32)))[first(&v63) & 15] as u32);
						idab3b2b4eb1235d3(cx, fp.wrapping_add(20480), v63, v92, v164);
						if v64 {
							v169 = v84.wrapping_add(1u32);
							if v64 {
								if ((v169 < v48)) {
									(v84, v85) = (v169, v162);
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
		i1ee17035c7f7c3a8(cx, fp.wrapping_add(20480), v63);
		return ;
	} else {
		return ;
	}
}

/// `replace_rows_clear_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icd9222904da8cbe8(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v4: R<1>;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v4 = k;
		v13 = (((a2.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = i69bb0c54529c180e(cx, fp.wrapping_add(8704), v4, a0, v19);
			v22 = (((v20.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v23 = 320u32.wrapping_add(v22);
			v25 = (((v20.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v27 = v23.wrapping_sub(v25).checked_div(4u32).unwrap_or(0);
			v30 = v27;
			break 'b3;
		} else {
			v30 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v30 > 0u32)) {
			v35 = v30;
			break 'b6;
		} else {
			v35 = 0u32;
			break 'b6;
		}
	}
	return v35;
}

/// `merge_passes_again_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx512vpopcntdq,fma,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icda9d3096ff5a6f4(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v36: R<1>;
	let mut v47: u32;
	let mut v48: u64;
	let mut v50: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v60: R<2>;
	let mut v61: u64;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v71: u32;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v85: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v100: R<1>;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v111: R<1>;
	let mut v107: u32;
	let mut v109: R<1>;
	let mut v117: R<1>;
	let mut v112: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v125: u64;
	let mut v128: u64;
	let mut v129: u64;
	let mut v131: u64;
	let mut v132: u64;
	let mut v136: u32;
	let mut v137: R<1>;
	let mut v138: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v143: u64;
	let mut v147: u64;
	let mut v148: R<2>;
	let mut v149: u32;
	let mut v150: u64;
	let mut v151: u64;
	let mut v152: bool;
	let mut v155: R<1>;
	let mut v156: R<2>;
	let mut v160: u32;
	let mut v179: u32;
	let mut v166: u64;
	let mut v167: u32;
	let mut v173: u32;
	let mut v176: u32;
	v6 = k;
	v36 = R([vdupq_n_u32(0); 1]);
	v47 = 0u32;
	v48 = 0u64;
	v50 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(7680);
	v57 = (fp as u64).wrapping_add(37376);
	i9698089b3dd3cd53(cx, fp.wrapping_add(20480), v6, v56.wrapping_sub(v57));
	v60 = fla((fp as u64).wrapping_add(7680), 176);
	v61 = (l64(v60)[first(&v6) & 15] as u64);
	core::ptr::copy((v61 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v64 = cne_r(a27, splat(0u32 as u32));
	v65 = and_r(v6, v64);
	v66 = bic_r(v6, v65);
	v67 = any(&v66);
	if v67 {
		'b7: {
			if v67 {
				if ((0u32 < v50)) {
					(v71, v72, v73) = (0u32, splat(v47 as u32), splat64(v48 as u64));
					'l8: loop {
						'b13: {
							v79 = ((v71.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v85 = v80.wrapping_add((((32u32.wrapping_add(v51) as u64)).wrapping_mul(4u64)));
							v86 = (((v85 as u64)) as *const u32).read_unaligned();
							v87 = (v86 == 0u32);
							if v87 {
								v100 = splat(if v87 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								'b18: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v111 = splat(if v98 { u32::MAX } else { 0 });
										break 'b18;
									} else {
										v107 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v109 = bsl_r(v66, splat(if ((v107 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v111 = v109;
										break 'b18;
									}
								}
								v112 = bsl_r(v66, v111, splat(if v87 { u32::MAX } else { 0 }));
								v100 = v112;
								break 'b13;
							}
						}
						'b19: {
							v101 = v100;
							v102 = and_r(v66, v101);
							v103 = any(&v102);
							if v103 {
								idab3b2b4eb1235d3(cx, fp.wrapping_add(20480), v102, v80, 0u32);
								v117 = v102;
								break 'b19;
							} else {
								v117 = v36;
								break 'b19;
							}
						}
						'b24: {
							v118 = bic_r(v66, v117);
							v119 = bic_r(v118, v65);
							v120 = any(&v119);
							if v120 {
								'b25: {
									v125 = a1.wrapping_add((((v71.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
									v128 = a2.wrapping_add(((v71.wrapping_mul(v55) as u64)));
									v129 = (fp as u64).wrapping_add(20480);
									core::ptr::copy((v56 as u64) as *const u8, (v129 as u64) as *mut u8, 176);
									v131 = (fp as u64).wrapping_add(34816);
									v132 = (fp as u64).wrapping_add(66560);
									i1c9e7a3b96f93dcf(cx, fp.wrapping_add(46592), v119, v129, v125, v128, false, v131.wrapping_sub(v132));
									v136 = (((v131.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
									v137 = bsl_r(v119, splat(v136 as u32), v72);
									v138 = v125.wrapping_add(4u64);
									v139 = (((v138 as u64)) as *const u32).read_unaligned();
									v140 = i69bb0c54529c180e(cx, fp.wrapping_add(46592), v119, v129, v139);
									v141 = v136;
									v142 = (fp as u64).wrapping_add(43776);
									v143 = (fp as u64).wrapping_add(49664);
									i3f3bdbd4039de31e(cx, fp.wrapping_add(46592), v119, v140, v141, v142.wrapping_sub(v143));
									v147 = (((v142.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
									v148 = bsl_w(v119, splat64(v147 as u64), v73);
									v149 = (((v138 as u64)) as *const u32).read_unaligned();
									v150 = i69bb0c54529c180e(cx, fp.wrapping_add(46592), v119, v129, v149);
									v151 = v147;
									v152 = id6b1ccbb350d34ed(cx, fp.wrapping_add(46592), v119, v151, 12u32, v141);
									if v152 {
										v160 = 1u32;
										break 'b25;
									} else {
										v160 = 0u32;
										break 'b25;
									}
								}
								'b32: {
									(((v85 as u64)) as *mut u32).write_unaligned(v160);
									if v152 {
										v166 = v80.wrapping_add((((160u32.wrapping_add(v51) as u64)).wrapping_mul(4u64)));
										v167 = (((v166 as u64)) as *const u32).read_unaligned();
										(((v166 as u64)) as *mut u32).write_unaligned(v167.wrapping_add(1u32));
										break 'b32;
									} else {
										break 'b32;
									}
								}
								'b37: {
									if v152 {
										v173 = i24d63e2dc4cae04a(cx, fp.wrapping_add(20480), v119, v56, v125, v128, v80, v81);
										v176 = v173;
										break 'b37;
									} else {
										v176 = 0u32;
										break 'b37;
									}
								}
								idab3b2b4eb1235d3(cx, fp.wrapping_add(20480), v119, v80, v176);
								(v155, v156) = (v137, v148);
								break 'b24;
							} else {
								(v155, v156) = (v72, v73);
								break 'b24;
							}
						}
						if v67 {
							v179 = v71.wrapping_add(1u32);
							if v67 {
								if ((v179 < v50)) {
									(v71, v72, v73) = (v179, v155, v156);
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
		if v67 {
			i1ee17035c7f7c3a8(cx, fp.wrapping_add(20480), v66);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}


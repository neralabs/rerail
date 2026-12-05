//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `cache_commit_commit`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i776855bcfe8663a8(cx: Cx) {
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
	id2b382630de85428(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ukl_tg_min`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i776cc07a2c411126(cx: Cx, k: R<1>, a0: R<1>, a1: R<1>, a2: u32, a3: u64) -> u32 {
	let mut v0: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u32;
	let mut v15: u32;
	let mut v23: u32;
	let mut v17: u32;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v38: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v39: u32;
	let mut v62: R<1>;
	'b3: {
		v0 = k;
		v10 = and_r(a1, splat(7));
		v11 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-3))));
		v12 = a2.checked_div(8u32).unwrap_or(0);
		if ((v12 <= 1u32)) {
			v15 = { let v = words1(a0); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
			v23 = v15;
			break 'b3;
		} else {
			'b6: {
				v17 = { let v = words1(a0); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
				v19 = ceq_r(v10, splat(0u32 as u32));
				v20 = and_r(v0, v19);
				v21 = any(&v20);
				if v21 {
					{ let i = words1(v11); stj_u32(v20, splat(v17 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					break 'b6;
				} else {
					break 'b6;
				}
			}
			(v33, v34, v35) = (v0, v10, splat(4294967295u32 as u32));
			'l7: loop {
				'b12: {
					v36 = any(&v33);
					if v36 {
						v43 = clt_r(v34, splat(v12 as u32));
						v44 = and_r(v33, v43);
						v45 = any(&v44);
						if v45 {
							v50 = add64(splat64(a3 as u64), mul64(cat_w(v34, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v51 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v44, v34), 4);
							v53 = clt_r(v51, v35);
							v54 = and_r(v44, v53);
							v55 = bic_r(v44, v53);
							v56 = ld_u32(base_on(&v54, 0u64.wrapping_add((a3 as u64))), ix_on(v54, v34), 4);
							v58 = bsl_r(v44, bsl_r(v55, v35, v56), v35);
							if v45 {
								v62 = bsl_r(v44, add_r(v34, splat(8u32 as u32)), v34);
								(v33, v34, v35) = (v44, v62, v58);
								continue 'l7;
							} else {
								v38 = v58;
								break 'b12;
							}
						} else {
							v38 = v35;
							break 'b12;
						}
					} else {
						v38 = v35;
						break 'b12;
					}
				}
				v39 = { let v = words1(v38); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
				v23 = v39;
				break 'b3;
			}
		}
	}
	return v23;
}

/// `house_clear_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i777300d5b22eebc3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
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
				v113 = (((v70.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
				if ((((v113.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v120 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v121 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v120);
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
				v139 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v138);
				v140 = (((v137 as u64)) as *const u32).read_unaligned();
				v141 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v140);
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

/// `one_level`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7793f0094aa8ee71(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v7: R<1>;
	let mut v14: bool;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v52: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v83: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v85: R<2>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v78: R<1>;
	let mut v94: R<2>;
	let mut v95: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v118: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v111: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v136: R<1>;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v153: R<1>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<1>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: u64;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: u64;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v175: R<2>;
	let mut v179: R<2>;
	let mut v183: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<2>;
	let mut v205: u64;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v213: R<2>;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v237: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v227: R<1>;
	let mut v245: R<2>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v228: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v259: R<2>;
	let mut v260: R<1>;
	let mut v264: R<1>;
	let mut v265: R<2>;
	let mut v267: R<1>;
	let mut v270: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v276: R<1>;
	'b4: {
		v3 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v14 = false;
		v18 = (l64(a0)[first(&v3) & 7] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v3, v20);
		v22 = (l64(a1)[first(&v3) & 7] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v3, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v29 = add64(a0, splat64(184u64 as u64));
			v30 = lda_u64(v29, v3);
			v32 = lda_u32(add64(v30, splat64(0u64 as u64)), v3);
			v33 = sub_r(v32, splat(1u32 as u32));
			v34 = lda_u64(a1, v3);
			v35 = add64(a1, splat64(36u64 as u64));
			v36 = lda_u32(v35, v3);
			v41 = lda_u32(add64(v34, cat_w(add_r(v36, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v3);
			v42 = add_r(a2, splat(1u32 as u32));
			v43 = lda_u64(v29, v3);
			v44 = i786a89dc3c788750(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v3, v43, v33);
			(v50, v51) = (v3, a2);
			'l3: loop {
				'b9: {
					v52 = any(&v50);
					if v52 {
						'b10: {
							v54 = cgt_r(v51, splat(0u32 as u32));
							v55 = v54;
							v56 = and_r(v50, v55);
							v57 = any(&v56);
							if v57 {
								v60 = lda_u64(a1, v56);
								v61 = lda_u32(v35, v56);
								v67 = lda_u32(add64(v60, cat_w(add_r(v61, mul_r(splat(4u32 as u32), sub_r(v51, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v56);
								v68 = ibcd5016a6f11d75e(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v56, a0, v44, v33, v67, v41);
								v69 = bsl_r(v56, v68, v54);
								v72 = v69;
								break 'b10;
							} else {
								v72 = v54;
								break 'b10;
							}
						}
						v73 = v72;
						v74 = and_r(v50, v73);
						v75 = any(&v74);
						if v75 {
							v78 = bsl_r(v74, sub_r(v51, splat(1u32 as u32)), v51);
							(v50, v51) = (v74, v78);
							continue 'l3;
						} else {
							(v81, v82) = (v3, v42);
							break 'b9;
						}
					} else {
						(v81, v82) = (v3, v42);
						break 'b9;
					}
				}
				'l9: loop {
					'b17: {
						v83 = any(&v81);
						if v83 {
							'b18: {
								v85 = lda_u64(a1, v81);
								v87 = lda_u32(add64(v85, splat64(0u64 as u64)), v81);
								v88 = clt_r(v82, v87);
								v89 = v88;
								v90 = and_r(v81, v89);
								v91 = any(&v90);
								if v91 {
									v94 = lda_u64(a1, v90);
									v95 = lda_u32(v35, v90);
									v100 = lda_u32(add64(v94, cat_w(add_r(v95, mul_r(splat(4u32 as u32), v82)), R([vdupq_n_u32(0); 1]))), v90);
									v101 = ibcd5016a6f11d75e(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v90, a0, v44, v33, v100, v41);
									v102 = bsl_r(v90, v101, v88);
									v105 = v102;
									break 'b18;
								} else {
									v105 = v88;
									break 'b18;
								}
							}
							v106 = v105;
							v107 = and_r(v81, v106);
							v108 = any(&v107);
							if v108 {
								v111 = bsl_r(v107, add_r(v82, splat(1u32 as u32)), v82);
								(v81, v82) = (v107, v111);
								continue 'l9;
							} else {
								(v114, v115, v116, v117) = (v3, v51, splat(if v14 { u32::MAX } else { 0 }), v7);
								break 'b17;
							}
						} else {
							(v114, v115, v116, v117) = (v3, v51, splat(if v14 { u32::MAX } else { 0 }), v7);
							break 'b17;
						}
					}
					'l17: loop {
						'b25: {
							v118 = any(&v114);
							if v118 {
								v126 = clt_r(v115, v82);
								v127 = and_r(v114, v126);
								v128 = any(&v127);
								if v128 {
									v131 = cne_r(v115, a2);
									v132 = v131;
									v133 = and_r(v127, v132);
									v134 = lda_u64(a1, v133);
									v136 = lda_u32(add64(a1, splat64(40u64 as u64)), v133);
									v141 = lda_u32(add64(v134, cat_w(add_r(v136, mul_r(splat(4u32 as u32), v115)), R([vdupq_n_u32(0); 1]))), v133);
									v144 = and_r(v131, ceq_r(v141, splat(1u32 as u32)));
									v145 = and_r(v127, v144);
									v146 = bsl_r(v145, splat(if false { u32::MAX } else { 0 }), v116);
									v147 = orr_r(v117, v145);
									v148 = bic_r(v127, v147);
									v149 = any(&v148);
									if v149 {
										v153 = bsl_r(v148, add_r(v115, splat(1u32 as u32)), v115);
										(v114, v115, v116, v117) = (v148, v153, v146, v147);
										continue 'l17;
									} else {
										(v120, v121) = (v147, v146);
										break 'b25;
									}
								} else {
									(v120, v121) = (v117, v116);
									break 'b25;
								}
							} else {
								(v120, v121) = (v117, v116);
								break 'b25;
							}
						}
						v122 = bic_r(v3, v120);
						v123 = any(&v122);
						if v123 {
							'b32: {
								v156 = fla((cx.fp as u64).wrapping_add(10496), 368);
								v157 = add64(a0, splat64(208u64 as u64));
								v158 = lda_u32(v157, v122);
								v160 = lda_u64(add64(a0, splat64(176u64 as u64)), v122);
								v161 = fla((cx.fp as u64).wrapping_add(22272), 368);
								v162 = (l64(a0)[first(&v122) & 7] as u64);
								v164 = eq64(a0, splat64(v162 as u64));
								v165 = bic_r(v122, v164);
								v166 = (l64(v160)[first(&v122) & 7] as u64);
								v168 = eq64(v160, splat64(v166 as u64));
								v169 = bic_r(v122, v168);
								v170 = orr_r(v165, v169);
								v171 = any(&v170);
								if v171 {
									i698ec8c2f477fcd4(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v122, a0, v158, v160, v41, v44, v33);
									v175 = fla((cx.fp as u64).wrapping_add(66560), 368);
									cpyb((cx.fp as u64).wrapping_add(22272), (cx.fp as u64).wrapping_add(66560), &v122, 368);
									break 'b32;
								} else {
									id9b2da6886a069df(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v122, v162, v158, v166, v41, v44, v33);
									v179 = fla((cx.fp as u64).wrapping_add(66560), 368);
									cpyb((cx.fp as u64).wrapping_add(22272), (cx.fp as u64).wrapping_add(66560), &v122, 368);
									break 'b32;
								}
							}
							cpyb((cx.fp as u64).wrapping_add(10496), (cx.fp as u64).wrapping_add(22272), &v122, 368);
							v183 = ic1ced8b7caa224dc(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v122, v156);
							(v185, v186, v187, v188) = (v122, v183, v120, v121);
							'l33: loop {
								'b38: {
									v189 = any(&v185);
									if v189 {
										v197 = cne_r(v186, splat(4294967295u32 as u32));
										v198 = and_r(v185, v197);
										v199 = any(&v198);
										if v199 {
											'b41: {
												v202 = lda_u32(v157, v198);
												v203 = i81ce5ac16251d0cb(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v198, a0, v202, v186);
												v204 = fla((cx.fp as u64).wrapping_add(42240), 80);
												v205 = (l64(a0)[first(&v198) & 7] as u64);
												v207 = eq64(a0, splat64(v205 as u64));
												v208 = bic_r(v198, v207);
												v209 = any(&v208);
												if v209 {
													if842e3c820846fda(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v198, a0, v203);
													v213 = fla((cx.fp as u64).wrapping_add(54272), 80);
													cpyb((cx.fp as u64).wrapping_add(42240), (cx.fp as u64).wrapping_add(54272), &v198, 80);
													break 'b41;
												} else {
													ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v198, v205, v203);
													v217 = fla((cx.fp as u64).wrapping_add(54272), 80);
													cpyb((cx.fp as u64).wrapping_add(42240), (cx.fp as u64).wrapping_add(54272), &v198, 80);
													break 'b41;
												}
											}
											v220 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v198, v204, v186, v33);
											(v222, v223, v224) = (v198, v51, splat(if false { u32::MAX } else { 0 }));
											'l42: loop {
												'b47: {
													v225 = any(&v222);
													if v225 {
														v237 = clt_r(v223, v82);
														v240 = and_r(v237, ceq_r(v224, R([vdupq_n_u32(0); 1])));
														v241 = and_r(v222, v240);
														v242 = any(&v241);
														if v242 {
															'b52: {
																v245 = lda_u64(a1, v241);
																v247 = lda_u32(add64(a1, splat64(40u64 as u64)), v241);
																v248 = mul_r(splat(4u32 as u32), v223);
																v252 = lda_u32(add64(v245, cat_w(add_r(v247, v248), R([vdupq_n_u32(0); 1]))), v241);
																v253 = cne_r(v252, splat(1u32 as u32));
																v254 = v253;
																v255 = and_r(v241, v254);
																v256 = any(&v255);
																if v256 {
																	v259 = lda_u64(a1, v255);
																	v260 = lda_u32(v35, v255);
																	v264 = lda_u32(add64(v259, cat_w(add_r(v260, v248), R([vdupq_n_u32(0); 1]))), v255);
																	v265 = i5020cd2c0d51f938(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v255, a0, v264, v33);
																	v267 = bsl_r(v255, eq64(v265, v220), v253);
																	v270 = v267;
																	break 'b52;
																} else {
																	v270 = v253;
																	break 'b52;
																}
															}
															v271 = bsl_r(v241, v270, v224);
															v272 = bic_r(v241, v187);
															v273 = any(&v272);
															if v273 {
																v276 = bsl_r(v272, add_r(v223, splat(1u32 as u32)), v223);
																(v222, v223, v224) = (v272, v276, v271);
																continue 'l42;
															} else {
																v227 = v271;
																break 'b47;
															}
														} else {
															v227 = v224;
															break 'b47;
														}
													} else {
														v227 = v224;
														break 'b47;
													}
												}
												v228 = bic_r(v198, v187);
												v230 = ceq_r(v227, R([vdupq_n_u32(0); 1]));
												v231 = and_r(v228, v230);
												v232 = bsl_r(v231, splat(if false { u32::MAX } else { 0 }), v188);
												v233 = orr_r(v187, v231);
												v234 = bic_r(v198, v233);
												v235 = any(&v234);
												if v235 {
													v279 = ic1ced8b7caa224dc(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v234, v156);
													v280 = bsl_r(v234, v279, v186);
													(v185, v186, v187, v188) = (v234, v280, v233, v232);
													continue 'l33;
												} else {
													(v191, v192) = (v233, v232);
													break 'b38;
												}
											}
										} else {
											(v191, v192) = (v187, v188);
											break 'b38;
										}
									} else {
										(v191, v192) = (v187, v188);
										break 'b38;
									}
								}
								v193 = bic_r(v122, v191);
								v194 = bsl_r(v193, splat(if true { u32::MAX } else { 0 }), v192);
								v48 = v194;
								break 'b4;
							}
						} else {
							v48 = v121;
							break 'b4;
						}
					}
				}
			}
		} else {
			v46 = ic788c18f47903a19(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v18, v22, a2);
			v48 = v46;
			break 'b4;
		}
	}
	return v48;
}

/// `change_rows_change_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i77b90edef2f2ca05(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v115: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = i56f75e17f462e4e4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words1(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `house_header_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i78135386f94e06e2(cx: Cx) {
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
	ic91abeb930459428(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `clif_f16_parent`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i781a8e3764a106ad(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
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
	v8 = i7d06dc9ac8f10fc1(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, a3);
	(v10, v11) = (v3, v8);
	'l1: loop {
		'b6: {
			v12 = any(&v10);
			if v12 {
				v19 = ne64(and_r(v11, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
				v20 = and_r(v10, v19);
				v21 = any(&v20);
				if v21 {
					v25 = i7d06dc9ac8f10fc1(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v20, a0, a1, a2, (lo::<1, 2>(v11)));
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

/// `sk_rank_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i78557ee43504d1cd(cx: Cx, k: R<1>, a0: u64, a1: i64, a2: u64) {
	let mut v6: R<1>;
	let mut v17: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u64;
	let mut v28: u64;
	let mut v29: u32;
	let mut v34: u32;
	let mut v30: u64;
	let mut v31: u32;
	let mut v32: bool;
	let mut v35: u32;
	let mut v36: u32;
	let mut v49: u32;
	let mut v54: u64;
	let mut v55: u32;
	let mut v56: u32;
	'b4: {
		v6 = k;
		v17 = i31ac96214b45afa3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v6, 0u64, 0u32, ((a1 as u64)));
		v18 = a0.wrapping_add(51536u64);
		v20 = (((v17 as i64)) as u64);
		v22 = (v20.wrapping_shr(56u64 as u32) as u32);
		v24 = (v20.wrapping_shl(8u64 as u32) | 128u64);
		if ((((v24 & 9223372036854775808u64)) == 0u64)) {
			(v28, v29) = (v24, 0u32);
			'l3: loop {
				v30 = v28.wrapping_shl(1u64 as u32);
				v31 = v29.wrapping_add(1u32);
				v32 = any(&v6);
				if v32 {
					if ((((v30 & 9223372036854775808u64)) == 0u64)) {
						(v28, v29) = (v30, v31);
						continue 'l3;
					} else {
						v34 = v31;
						break 'b4;
					}
				} else {
					v34 = v31;
					break 'b4;
				}
			}
		} else {
			v34 = 0u32;
			break 'b4;
		}
	}
	'b11: {
		v35 = v34.wrapping_add(1u32);
		v36 = v22.wrapping_mul(32u32);
		if ((v35 < 32u32)) {
			v49 = v35;
			break 'b11;
		} else {
			v49 = 32u32;
			break 'b11;
		}
	}
	v54 = v18.wrapping_add((((v36.wrapping_add(v49).wrapping_sub(1u32) as u64)).wrapping_mul(4u64)));
	v55 = (a2 as u32);
	v56 = (((v54 as u64)) as *const u32).read_unaligned();
	(((v54 as u64)) as *mut u32).write_unaligned(v56.wrapping_add(v55));
	return ;
}

/// `merge_passes`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i785879b55aa5b0d7(cx: Cx) {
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
	i49adef18597257ee(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `key_cols`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i786a89dc3c788750(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v22: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v39: R<2>;
	let mut v43: R<1>;
	'b4: {
		v1 = k;
		v8 = (l64(a0)[first(&v1) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = any(&v11);
		if v12 {
			(v19, v20, v21) = (v1, splat(0u32 as u32), splat64(0u64 as u64));
			'l3: loop {
				v22 = any(&v19);
				if v22 {
					v25 = clt_r(v20, a1);
					v26 = and_r(v19, v25);
					v27 = any(&v26);
					if v27 {
						v33 = lda_u8(add64(a0, cat_w(add_r(splat(48u32 as u32), v20), R([vdupq_n_u32(0); 1]))), v26);
						v34 = cat_w(v33, R([vdupq_n_u32(0); 1]));
						v39 = bsl_w(v26, orr_r(v21, shlv64(v34, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v20), R([vdupq_n_u32(0); 1]))), splat(63)))), v21);
						if v27 {
							v43 = bsl_r(v26, add_r(v20, splat(1u32 as u32)), v20);
							(v19, v20, v21) = (v26, v43, v39);
							continue 'l3;
						} else {
							v17 = v39;
							break 'b4;
						}
					} else {
						v17 = v21;
						break 'b4;
					}
				} else {
					v17 = v21;
					break 'b4;
				}
			}
		} else {
			v15 = ie1dc3c2f69d2760f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v8, a1);
			v17 = v15;
			break 'b4;
		}
	}
	return v17;
}

/// `po_colset`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i788e80214e2cf040(cx: Cx, k: R<1>, a0: R<1>, a1: R<1>, a2: R<2>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v54: R<2>;
	let mut v57: R<1>;
	'b4: {
		v1 = k;
		v9 = (l64(a2)[first(&v1) & 7] as u64);
		v11 = eq64(a2, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = any(&v12);
		if v13 {
			sta_u32(a2, v1, splat(0u32 as u32));
			(v21, v22, v23) = (v1, splat(0u32 as u32), splat64(0u64 as u64));
			'l3: loop {
				v24 = any(&v21);
				if v24 {
					v26 = clt_r(v22, a0);
					v29 = and_r(v26, clt_r(v22, splat(16u32 as u32)));
					v30 = and_r(v21, v29);
					v31 = any(&v30);
					if v31 {
						'b11: {
							v37 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v22.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
							v38 = and_r(v30, v37);
							v39 = any(&v38);
							if v39 {
								v42 = cat_w(v22, R([vdupq_n_u32(0); 1]));
								v43 = lda_u32(a2, v38);
								v48 = bsl_w(v38, orr_r(v23, shlv64(v42, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v43), R([vdupq_n_u32(0); 1]))), splat(63)))), v23);
								v49 = lda_u32(a2, v38);
								sta_u32(a2, v38, add_r(v49, splat(1u32 as u32)));
								v54 = v48;
								break 'b11;
							} else {
								v54 = v23;
								break 'b11;
							}
						}
						if v31 {
							v57 = bsl_r(v30, add_r(v22, splat(1u32 as u32)), v22);
							(v21, v22, v23) = (v30, v57, v54);
							continue 'l3;
						} else {
							v19 = v54;
							break 'b4;
						}
					} else {
						v19 = v23;
						break 'b4;
					}
				} else {
					v19 = v23;
					break 'b4;
				}
			}
		} else {
			v17 = i7a8aa36869b2655d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, a0, a1, v9);
			v19 = v17;
			break 'b4;
		}
	}
	return v19;
}

/// `merge_header_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i78b69909e00ac660(cx: Cx) {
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
	ib17eb58de5450338(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `probe_cmp_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i78bb29d503aaa119(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v10: u32;
	let mut v12: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	v0 = k;
	v7 = a0.wrapping_add(184u64);
	v8 = (((v7 as u64)) as *const u64).read_unaligned();
	v10 = (((a0.wrapping_add(340u64) as u64)) as *const u32).read_unaligned();
	v12 = add_r(splat(v10 as u32), mul_r(splat(4u32 as u32), a1));
	v15 = ld_u32((0u64.wrapping_add((v8 as u64))) as *const u8, ix_on(v0, v12), 1);
	v16 = i6a7c6aad9ec19e0c(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, v7, v15, a2);
	return v16;
}

/// `house_hash_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i78ce6312d493026e(cx: Cx) {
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
	i5fe793187908319c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ch_arity`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i79329d8b6ee26fab(cx: Cx, k: R<1>, a0: u64, a1: i64, a2: i64, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v25: R<1>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: u64;
	let mut v23: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v53: R<2>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v13 == 4294967295u32)) {
			v25 = splat(0u32 as u32);
			break 'b3;
		} else {
			v17 = fla((cx.fp as u64).wrapping_add(8192), 368);
			v18 = (cx.fp as u64).wrapping_add(19968);
			i522264eed8f62185(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v0, a0, v13, 0u32, a1, 1u32, a2);
			v20 = (cx.fp as u64).wrapping_add(63488);
			core::ptr::copy((v20 as u64) as *const u8, (v18 as u64) as *mut u8, 368);
			cpy(at((cx.fp as u64).wrapping_add(8192), iota(0), 368), [(v18 as u64); 8], &v0, 368);
			v23 = ic1ced8b7caa224dc(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v0, v17);
			(v27, v28, v29) = (v0, v23, splat(0u32 as u32));
			'l4: loop {
				v30 = any(&v27);
				if v30 {
					v33 = cne_r(v28, splat(4294967295u32 as u32));
					v34 = and_r(v27, v33);
					v35 = any(&v34);
					if v35 {
						'b11: {
							v38 = ie8f7173394383671(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v34, a0, v13, v28);
							v39 = fla((cx.fp as u64).wrapping_add(39168), 80);
							ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v34, a0, v38);
							v41 = fla((cx.fp as u64).wrapping_add(51200), 80);
							cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v34, 80);
							v43 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v34, v39, v28, splat(2u32 as u32));
							v44 = eq64(v43, a3);
							v45 = v44;
							v46 = and_r(v34, v45);
							v47 = any(&v46);
							if v47 {
								v50 = ie8f7173394383671(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v46, a0, v13, v28);
								ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v46, a0, v50);
								cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v46, 80);
								v53 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v46, v39, v28, splat(3u32 as u32));
								v55 = bsl_r(v46, eq64(v53, a4), v44);
								v58 = v55;
								break 'b11;
							} else {
								v58 = v44;
								break 'b11;
							}
						}
						v59 = v58;
						v60 = and_r(v34, v59);
						v62 = bsl_r(v60, add_r(v29, splat(1u32 as u32)), v29);
						if v35 {
							v64 = ic1ced8b7caa224dc(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v34, v17);
							v65 = bsl_r(v34, v64, v28);
							(v27, v28, v29) = (v34, v65, v62);
							continue 'l4;
						} else {
							v25 = v62;
							break 'b3;
						}
					} else {
						v25 = v29;
						break 'b3;
					}
				} else {
					v25 = v29;
					break 'b3;
				}
			}
		}
	}
	return v25;
}

/// `k0_pass_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i793e738d2b498b88(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v14: R<1>;
	let mut v48: R<1>;
	let mut v57: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v83: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u32;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v98: u64;
	let mut v103: u32;
	let mut v104: bool;
	let mut v118: R<1>;
	let mut v115: u32;
	let mut v116: bool;
	let mut v109: u32;
	let mut v110: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v122: u32;
	let mut v131: R<1>;
	let mut v127: u32;
	let mut v129: R<1>;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: u64;
	let mut v140: u64;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u64;
	let mut v148: u32;
	let mut v153: u32;
	let mut v155: R<1>;
	let mut v156: u32;
	let mut v157: u32;
	let mut v132: R<1>;
	let mut v158: bool;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v171: bool;
	let mut v160: u32;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v183: u32;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v192: R<1>;
	let mut v195: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v217: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v199: u32;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v204: u32;
	let mut v221: R<2>;
	let mut v223: u64;
	let mut v224: u64;
	let mut v225: u32;
	let mut v226: u64;
	let mut v230: u64;
	let mut v233: u64;
	let mut v236: u64;
	let mut v238: u64;
	let mut v240: u64;
	let mut v241: u64;
	let mut v242: R<1>;
	let mut v243: u32;
	let mut v245: u64;
	let mut v246: R<1>;
	let mut v247: u32;
	let mut v250: u64;
	let mut v251: u32;
	let mut v253: u64;
	let mut v254: u64;
	let mut v255: i64;
	let mut v259: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v207: u32;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v274: R<2>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v289: bool;
	let mut v284: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v299: bool;
	let mut v302: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v307: bool;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: bool;
	let mut v392: bool;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: bool;
	let mut v394: R<1>;
	let mut v456: bool;
	let mut v327: u32;
	let mut v331: R<1>;
	let mut v334: R<1>;
	let mut v337: R<1>;
	let mut v382: R<1>;
	let mut v406: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: bool;
	let mut v395: R<1>;
	let mut v396: u64;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: bool;
	let mut v338: R<1>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v342: R<2>;
	let mut v417: R<1>;
	let mut v421: R<1>;
	let mut v422: R<2>;
	let mut v423: R<1>;
	let mut v424: u32;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v429: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v348: u32;
	let mut v352: R<1>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v433: R<1>;
	let mut v435: R<2>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v443: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: bool;
	let mut v468: bool;
	let mut v365: R<2>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v374: R<1>;
	let mut v375: bool;
	let mut v451: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: bool;
	let mut v378: R<1>;
	let mut v481: u32;
	let mut v485: R<1>;
	let mut v487: R<2>;
	let mut v490: R<2>;
	let mut v491: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: bool;
	let mut v470: R<1>;
	let mut v471: bool;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v501: R<1>;
	let mut v504: R<1>;
	let mut v514: R<1>;
	let mut v506: R<1>;
	let mut v507: bool;
	let mut v510: R<1>;
	v14 = k;
	v48 = R([vdupq_n_u32(0); 1]);
	v57 = 0u32;
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (cx.fp as u64).wrapping_add(8704);
	v67 = (cx.fp as u64).wrapping_add(14336);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v69 = (cx.fp as u64).wrapping_add(53760);
	core::ptr::copy((v69 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	core::ptr::copy((v67 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v72 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v14, a5, a3, a29);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v76 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v14, a5, a3, v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v83 = a2.wrapping_add(((v72.wrapping_mul(v64) as u64)));
			v89 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v92 = a29.wrapping_sub(v76);
			v94 = ceq_r(a30, splat(0u32 as u32));
			v95 = and_r(v14, v94);
			v96 = any(&v95);
			if v96 {
				'b8: {
					v98 = a27.wrapping_add(0u64);
					v103 = (((v90.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v104 = (v92 >= v103);
					if v104 {
						v118 = splat(if v104 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v115 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v116 = (v115 != 0u32);
							if v116 {
								v131 = splat(if v116 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v127 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v129 = bsl_r(v95, splat(if ((v127 != 0u32)) { u32::MAX } else { 0 }), splat(if v116 { u32::MAX } else { 0 }));
								v131 = v129;
								break 'b13;
							}
						}
						v132 = bsl_r(v95, v131, splat(if v104 { u32::MAX } else { 0 }));
						v118 = v132;
						break 'b8;
					}
				}
				v119 = v118;
				v120 = bic_r(v95, v119);
				v122 = (words1(bsl_r(v120, splat(0u32 as u32), splat(1u32 as u32)))[first(&v95) & 7] as u32);
				(((v98 as u64)) as *mut u32).write_unaligned(v122);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v109 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v110 = (v109 != 0u32);
		if v110 {
			return ;
		} else {
			v136 = (((v80.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v137 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v14, v66, v136);
			v138 = (cx.fp as u64).wrapping_add(36864);
			core::ptr::copy((v66 as u64) as *const u8, (v138 as u64) as *mut u8, 176);
			v140 = (((v83 as u64)) as *const u64).read_unaligned();
			v142 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v14, v138, ((v140 as u32)));
			v144 = (((v80.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
			v145 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v14, v66, v144);
			v147 = (((v142.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v148 = (v147 as u32);
			v153 = (((v137.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(v148)) as u64))) as u64)) as *const u32).read_unaligned();
			(v155, v156, v157) = (v14, 0u32, 4294967295u32);
			'l14: loop {
				'b19: {
					v158 = any(&v155);
					if v158 {
						v167 = splat(if ((v156 < v153)) { u32::MAX } else { 0 });
						v168 = and_r(v155, v167);
						v169 = any(&v168);
						v171 = any(&v168);
						if v171 {
							'b24: {
								v174 = add_r(splat(v156 as u32), a30);
								v175 = clt_r(v174, splat(v153 as u32));
								v176 = v175;
								v177 = and_r(v168, v176);
								v178 = any(&v177);
								if v178 {
									v183 = 420u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
									v187 = add_r(splat(v183 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v174), splat(0u32 as u32))));
									v190 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v177, v187), 1);
									v192 = bsl_r(v177, ceq_r(v190, splat(4294967295u32 as u32)), v175);
									v195 = v192;
									break 'b24;
								} else {
									v195 = v175;
									break 'b24;
								}
							}
							v196 = v195;
							v197 = bic_r(v168, v196);
							v199 = i776cc07a2c411126(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v168, bsl_r(v197, splat(4294967295u32 as u32), v174), a30, a31, a27);
							v201 = splat(if ((v199 < v157)) { u32::MAX } else { 0 });
							v202 = bic_r(v168, v201);
							v204 = if any(&v168) { (if any(&v202) { v157 } else { v199 }) } else { v157 };
							if v171 {
								v207 = if any(&v168) { v156.wrapping_add(a31) } else { v156 };
								(v155, v156, v157) = (v168, v207, v204);
								continue 'l14;
							} else {
								v160 = v204;
								break 'b19;
							}
						} else {
							v160 = v157;
							break 'b19;
						}
					} else {
						v160 = v157;
						break 'b19;
					}
				}
				'b27: {
					v162 = splat(if ((v160 != 4294967295u32)) { u32::MAX } else { 0 });
					v163 = and_r(v14, v162);
					v164 = any(&v163);
					if v164 {
						v211 = cne_r(a30, splat(0u32 as u32));
						v212 = and_r(v163, v211);
						v213 = bic_r(v163, v212);
						v214 = any(&v213);
						if v214 {
							v221 = fla((cx.fp as u64).wrapping_add(30720), 4);
							{ let i = words1(iota(0)); stj_u32(v213, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(30720)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v223 = (cx.fp as u64).wrapping_add(22528);
							v224 = (cx.fp as u64).wrapping_add(30464);
							v225 = i4aed59ad08c71f95(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v213, v66, v80, v83, v160, v223, v224);
							v226 = (cx.fp as u64).wrapping_add(31232);
							core::ptr::write_bytes((v226 as u64) as *mut u8, 0, 152);
							core::ptr::write_bytes((v226 as u64) as *mut u8, 0, 36);
							(((v226 as u64)) as *mut u32).write_unaligned(0u32);
							v230 = (cx.fp as u64).wrapping_add(31268);
							core::ptr::write_bytes((v230 as u64) as *mut u8, 0, 36);
							(((v230 as u64)) as *mut u32).write_unaligned(0u32);
							v233 = (cx.fp as u64).wrapping_add(31304);
							core::ptr::write_bytes((v233 as u64) as *mut u8, 0, 72);
							(((v233 as u64)) as *mut u64).write_unaligned(0u64);
							v236 = (cx.fp as u64).wrapping_add(31376);
							(((v236 as u64)) as *mut u8).write_unaligned((false as u8));
							v238 = (cx.fp as u64).wrapping_add(31380);
							(((v238 as u64)) as *mut i32).write_unaligned((0i64 as i32));
							v240 = v137.wrapping_add(328u64);
							v241 = (l64(v221)[first(&v213) & 7] as u64);
							v242 = i60cc1d363c9001f9(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v213, v223, v226, v225, v241);
							v243 = (words1(v242)[first(&v213) & 7] as u32);
							(((v240 as u64)) as *mut u32).write_unaligned(v243);
							v245 = v137.wrapping_add(320u64);
							v246 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(30720)) as *const u32).add(8 * r))));
							v247 = (((cx.fp as u64).wrapping_add(30720).wrapping_add(first(&v213) as u64 * 4)) as *const u32).read_unaligned();
							(((v245 as u64)) as *mut u64).write_unaligned(((v247 as u64)));
							v250 = v137.wrapping_add(332u64);
							v251 = (((v224 as u64)) as *const u32).read_unaligned();
							(((v250 as u64)) as *mut u32).write_unaligned(v251);
							v253 = v137.wrapping_add(344u64);
							v254 = (cx.fp as u64).wrapping_add(22696);
							v255 = (((v254 as u64)) as *const i64).read_unaligned();
							(((v253 as u64)) as *mut i64).write_unaligned(v255);
							(((v91.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(2147483648u32);
							v259 = orr_r(v212, v213);
							v217 = v259;
							break 'b27;
						} else {
							v217 = v212;
							break 'b27;
						}
					} else {
						v217 = v48;
						break 'b27;
					}
				}
				v218 = bic_r(v14, v217);
				v219 = any(&v218);
				if v219 {
					(v264, v265) = (v218, splat(0u32 as u32));
					'l32: loop {
						'b37: {
							v266 = any(&v264);
							if v266 {
								v269 = clt_r(v265, splat(9u32 as u32));
								v270 = and_r(v264, v269);
								v271 = any(&v270);
								if v271 {
									v274 = fla((cx.fp as u64).wrapping_add(22528), 36);
									sta_u32(add64(v274, mul64(cat_w(v265, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v270, splat(0u32 as u32));
									v279 = bic_r(v270, v217);
									v280 = any(&v279);
									if v280 {
										v284 = bsl_r(v279, add_r(v265, splat(1u32 as u32)), v265);
										(v264, v265) = (v279, v284);
										continue 'l32;
									} else {
										(v287, v288) = (v218, splat(0u32 as u32));
										break 'b37;
									}
								} else {
									(v287, v288) = (v218, splat(0u32 as u32));
									break 'b37;
								}
							} else {
								(v287, v288) = (v218, splat(0u32 as u32));
								break 'b37;
							}
						}
						'l37: loop {
							'b44: {
								v289 = any(&v287);
								if v289 {
									v295 = clt_r(v288, splat(v153 as u32));
									v296 = and_r(v287, v295);
									v297 = any(&v296);
									v299 = any(&v296);
									if v299 {
										v302 = add_r(v288, a30);
										(v305, v306) = (v296, splat(0u32 as u32));
										'l45: loop {
											'b54: {
												v307 = any(&v305);
												if v307 {
													v313 = clt_r(v306, splat(9u32 as u32));
													v314 = and_r(v305, v313);
													v315 = any(&v314);
													if v315 {
														'b67: {
															v319 = clt_r(v302, splat(v153 as u32));
															v320 = and_r(v314, v319);
															v321 = bic_r(v314, v319);
															v322 = any(&v320);
															if v322 {
																v327 = 420u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
																v331 = add_r(splat(v327 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v302), v306)));
																v334 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v320, v331), 1);
																v337 = v334;
																break 'b67;
															} else {
																v337 = splat(v57 as u32);
																break 'b67;
															}
														}
														'b76: {
															v338 = bsl_r(v321, splat(0u32 as u32), v337);
															v339 = fla((cx.fp as u64).wrapping_add(24832), 8);
															v340 = fla((cx.fp as u64).wrapping_add(25088), 8);
															icb4824dbb1bfd719(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v314, v338, a30, a31, a27);
															v342 = fla((cx.fp as u64).wrapping_add(39936), 8);
															cpyb((cx.fp as u64).wrapping_add(25088), (cx.fp as u64).wrapping_add(39936), &v314, 8);
															cpyb((cx.fp as u64).wrapping_add(24832), (cx.fp as u64).wrapping_add(25088), &v314, 8);
															if v322 {
																v348 = 420u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
																v352 = add_r(splat(v348 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v302), v306)));
																v354 = add64(splat64(v137 as u64), cat_w(v352, R([vdupq_n_u32(0); 1])));
																v355 = fla((cx.fp as u64).wrapping_add(22528), 36);
																v359 = lda_u32(add64(v355, mul64(cat_w(v306, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v320);
																v360 = ld_u32(((cx.fp as u64).wrapping_add(24832)) as *const u8, iota(0), 8);
																{ let i = words1(v352); stj_u32(v320, add_r(v359, v360), |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																break 'b76;
															} else {
																break 'b76;
															}
														}
														v365 = fla((cx.fp as u64).wrapping_add(22528), 36);
														v368 = add64(v365, mul64(cat_w(v306, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v369 = fla((cx.fp as u64).wrapping_add(24836), 8);
														v370 = ld_u32(((cx.fp as u64).wrapping_add(24836)) as *const u8, iota(0), 8);
														v371 = lda_u32(v368, v314);
														sta_u32(v368, v314, add_r(v371, v370));
														v374 = bic_r(v314, v217);
														v375 = any(&v374);
														if v375 {
															v378 = bsl_r(v374, add_r(v306, splat(1u32 as u32)), v306);
															(v305, v306) = (v374, v378);
															continue 'l45;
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
											v309 = bic_r(v296, v217);
											v310 = any(&v309);
											if v310 {
												v382 = bsl_r(v309, add_r(v288, splat(a31 as u32)), v288);
												(v287, v288) = (v309, v382);
												continue 'l37;
											} else {
												break 'b44;
											}
										}
									} else {
										break 'b44;
									}
								} else {
									break 'b44;
								}
							}
							'b51: {
								v291 = and_r(v218, v94);
								v292 = any(&v291);
								if v292 {
									(v389, v390, v391) = (v291, splat(0u32 as u32), splat(0u32 as u32));
									'l50: loop {
										'b64: {
											v392 = any(&v389);
											if v392 {
												v401 = clt_r(v390, splat(9u32 as u32));
												v402 = and_r(v389, v401);
												v403 = any(&v402);
												if v403 {
													'b74: {
														v406 = fla((cx.fp as u64).wrapping_add(22528), 36);
														v408 = mul64(cat_w(v390, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
														v409 = add64(v406, v408);
														v410 = lda_u32(v409, v402);
														v412 = ceq_r(v410, splat(0u32 as u32));
														v413 = bic_r(v402, v412);
														v414 = any(&v413);
														if v414 {
															v417 = add_r(splat(4u32 as u32), v390);
															v421 = ld_u32((0u64.wrapping_add((v80 as u64))) as *const u8, ix_on(v413, v417), 4);
															v422 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v413, v66, v421);
															v423 = lda_u32(v409, v413);
															v424 = (words1(v423)[first(&v413) & 7] as u32);
															v425 = iaa45fc83b3971b0d(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v413, v422, v424);
															v426 = bsl_r(v413, v425, splat(0u32 as u32));
															v429 = v426;
															break 'b74;
														} else {
															v429 = splat(0u32 as u32);
															break 'b74;
														}
													}
													{ let i = words1(v390); stj_u32(v402, v429, |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													v433 = add_r(splat(352u32 as u32), mul_r(splat(4u32 as u32), v390));
													v435 = add64(splat64(v137 as u64), cat_w(v433, R([vdupq_n_u32(0); 1])));
													v437 = ceq_r(v429, splat(4294967295u32 as u32));
													v438 = bic_r(v402, v437);
													v439 = lda_u32(v409, v438);
													{ let i = words1(v433); stj_u32(v402, bsl_r(v438, add_r(v429, v439), splat(4294967295u32 as u32)), |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v443 = lda_u32(v409, v438);
													v446 = bsl_r(v402, add_r(v391, bsl_r(v438, v443, splat(0u32 as u32))), v391);
													v447 = bic_r(v402, v217);
													v448 = any(&v447);
													if v448 {
														v451 = bsl_r(v447, add_r(v390, splat(1u32 as u32)), v390);
														(v389, v390, v391) = (v447, v451, v446);
														continue 'l50;
													} else {
														v394 = v446;
														break 'b64;
													}
												} else {
													v394 = v391;
													break 'b64;
												}
											} else {
												v394 = v391;
												break 'b64;
											}
										}
										v395 = bic_r(v291, v217);
										v396 = v137.wrapping_add(336u64);
										if any(&v395) { (((v396 as u64)) as *mut u64).write_unaligned((l64(cat_w(v394, R([vdupq_n_u32(0); 1])))[last(&v395)] as u64)); }
										break 'b51;
									}
								} else {
									break 'b51;
								}
							}
							(v454, v455) = (v218, a30);
							'l57: loop {
								v456 = any(&v454);
								if v456 {
									v459 = clt_r(v455, splat(v153 as u32));
									v460 = and_r(v454, v459);
									v461 = any(&v460);
									if v461 {
										(v466, v467) = (v460, splat(0u32 as u32));
										'l75: loop {
											'b85: {
												v468 = any(&v466);
												if v468 {
													v474 = clt_r(v467, splat(9u32 as u32));
													v475 = and_r(v466, v474);
													v476 = any(&v475);
													if v476 {
														'b90: {
															v481 = 420u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
															v485 = add_r(splat(v481 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v455), v467)));
															v487 = add64(splat64(v137 as u64), cat_w(v485, R([vdupq_n_u32(0); 1])));
															v490 = add64(splat64(a28 as u64), mul64(cat_w(v467, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v491 = ld_u32((0u64.wrapping_add((a28 as u64))) as *const u8, ix_on(v475, v467), 4);
															v493 = ceq_r(v491, splat(4294967295u32 as u32));
															v494 = bic_r(v475, v493);
															v495 = any(&v494);
															if v495 {
																v498 = ld_u32((0u64.wrapping_add((a28 as u64))) as *const u8, ix_on(v494, v467), 4);
																v499 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v494, v485), 1);
																v501 = bsl_r(v494, add_r(v498, v499), splat(4294967295u32 as u32));
																v504 = v501;
																break 'b90;
															} else {
																v504 = splat(4294967295u32 as u32);
																break 'b90;
															}
														}
														{ let i = words1(v485); stj_u32(v475, v504, |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v506 = bic_r(v475, v217);
														v507 = any(&v506);
														if v507 {
															v510 = bsl_r(v506, add_r(v467, splat(1u32 as u32)), v467);
															(v466, v467) = (v506, v510);
															continue 'l75;
														} else {
															break 'b85;
														}
													} else {
														break 'b85;
													}
												} else {
													break 'b85;
												}
											}
											v470 = bic_r(v460, v217);
											v471 = any(&v470);
											if v471 {
												v514 = bsl_r(v470, add_r(v455, splat(a31 as u32)), v455);
												(v454, v455) = (v470, v514);
												continue 'l57;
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
					}
				} else {
					return ;
				}
			}
		}
	}
}

/// `sk_count_in`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i795f7c03d6d93a20(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<2>, a4: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v36: R<1>;
	let mut v38: u32;
	let mut v39: R<1>;
	let mut v44: u32;
	let mut v52: u32;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v66: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v86: R<1>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v83: R<2>;
	let mut v89: bool;
	let mut v84: bool;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v140: R<2>;
	let mut v146: R<1>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v143: R<2>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v118: R<2>;
	let mut v150: bool;
	let mut v144: bool;
	let mut v229: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v239: R<1>;
	let mut v162: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<2>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v197: R<1>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v194: R<2>;
	let mut v182: R<2>;
	let mut v200: bool;
	let mut v195: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<2>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v226: R<2>;
	'b5: {
		v4 = k;
		v15 = fla((cx.fp as u64).wrapping_add(1280), 24);
		{ let i = words1(iota(0)); stj_u64(v4, splat64(a0 as u64), |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v17 = fla((cx.fp as u64).wrapping_add(1288), 24);
		{ let i = words1(iota(0)); stj_u32(v4, a1, |j| (((cx.fp as u64).wrapping_add(1288)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v19 = fla((cx.fp as u64).wrapping_add(1292), 24);
		{ let i = words1(iota(0)); stj_u32(v4, a2, |j| (((cx.fp as u64).wrapping_add(1292)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v21 = fla((cx.fp as u64).wrapping_add(1296), 24);
		{ let i = words1(iota(0)); stj_u8(v4, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(1296)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
		v23 = ic4af7c91919f6b69(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v4, v15);
		v26 = cne_r(v23, splat(1u32 as u32));
		v27 = and_r(v4, v26);
		v28 = bic_r(v4, v27);
		v29 = any(&v28);
		if v29 {
			'b7: {
				v31 = ic4af7c91919f6b69(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v28, v15);
				v32 = v31;
				v33 = ie8d99ed721405168(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v28, v15);
				if v29 {
					v38 = 0u32;
					'l6: loop {
						v39 = ic4af7c91919f6b69(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v28, v15);
						if v29 {
							v44 = v38.wrapping_add(1u32);
							if v29 {
								if ((v44 < 256u32)) {
									v38 = v44;
									continue 'l6;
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
			}
			'b15: {
				if v29 {
					v52 = 0u32;
					'l14: loop {
						v53 = ie8d99ed721405168(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v28, v15);
						if v29 {
							v66 = v52.wrapping_add(1u32);
							if v29 {
								if ((v66 < 256u32)) {
									v52 = v66;
									continue 'l14;
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						} else {
							break 'b15;
						}
					}
				} else {
					break 'b15;
				}
			}
			v55 = ie8d99ed721405168(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v28, v15);
			v56 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
			v58 = ceq_r(v56, R([vdupq_n_u32(0); 1]));
			v59 = and_r(v28, v58);
			v60 = orr_r(v27, v59);
			v61 = bic_r(v28, v60);
			v62 = any(&v61);
			if v62 {
				'b29: {
					v75 = ceq_r(v32, splat(0u32 as u32));
					v76 = and_r(v61, v75);
					v77 = bic_r(v61, v75);
					v78 = any(&v76);
					if v78 {
						(v86, v87, v88) = (v76, splat64(0u64 as u64), splat64(0u64 as u64));
						'l28: loop {
							v89 = any(&v86);
							if v89 {
								v91 = lt64(v87, v55);
								v92 = v91;
								v93 = and_r(v86, v92);
								v94 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
								v96 = and_r(v91, v94);
								v97 = and_r(v86, v96);
								v98 = any(&v97);
								if v98 {
									v101 = ie8d99ed721405168(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v97, v15);
									v103 = shr64(v101, (1u64 as u32) % 64);
									v107 = eor_r(v103, sub64(R([vdupq_n_u32(0); 2]), and_r(v101, splat64(1u64 as u64))));
									v108 = ie8d99ed721405168(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v97, v15);
									v110 = eq64(v107, a3);
									v111 = and_r(v97, v110);
									v112 = bsl_w(v111, v108, v88);
									v113 = bic_r(v97, v60);
									v114 = any(&v113);
									if v114 {
										v118 = bsl_w(v113, add64(v87, splat64(1u64 as u64)), v87);
										(v86, v87, v88) = (v113, v118, v112);
										continue 'l28;
									} else {
										v83 = v112;
										break 'b29;
									}
								} else {
									v83 = v88;
									break 'b29;
								}
							} else {
								v83 = v88;
								break 'b29;
							}
						}
					} else {
						v83 = splat64(0u64 as u64);
						break 'b29;
					}
				}
				'b38: {
					v84 = any(&v77);
					if v84 {
						'b42: {
							v122 = ceq_r(v32, splat(1u32 as u32));
							v123 = and_r(v77, v122);
							v124 = bic_r(v77, v122);
							v125 = any(&v123);
							if v125 {
								v133 = ie8d99ed721405168(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v123, v15);
								v135 = shr64(v133, (1u64 as u32) % 64);
								v140 = eor_r(v135, sub64(R([vdupq_n_u32(0); 2]), and_r(v133, splat64(1u64 as u64))));
								(v146, v147, v148, v149) = (v123, splat64(0u64 as u64), splat64((0i64 as i64) as u64), v83);
								'l41: loop {
									v150 = any(&v146);
									if v150 {
										v152 = lt64(v147, v55);
										v153 = v152;
										v154 = and_r(v146, v153);
										v155 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
										v157 = and_r(v152, v155);
										v158 = and_r(v146, v157);
										v159 = any(&v158);
										if v159 {
											v162 = ie8d99ed721405168(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v158, v15);
											v166 = bsl_w(v158, add64(v148, v162), v148);
											v167 = ie8d99ed721405168(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v158, v15);
											v169 = v140;
											v174 = eq64(add64(v169, v166), a3);
											v175 = and_r(v158, v174);
											v176 = bsl_w(v175, v167, v149);
											v177 = bic_r(v158, v60);
											v178 = any(&v177);
											if v178 {
												v182 = bsl_w(v177, add64(v147, splat64(1u64 as u64)), v147);
												(v146, v147, v148, v149) = (v177, v182, v166, v176);
												continue 'l41;
											} else {
												v143 = v176;
												break 'b42;
											}
										} else {
											v143 = v149;
											break 'b42;
										}
									} else {
										v143 = v149;
										break 'b42;
									}
								}
							} else {
								v143 = v83;
								break 'b42;
							}
						}
						v144 = any(&v124);
						if v144 {
							'b58: {
								v186 = ceq_r(v32, splat(2u32 as u32));
								v187 = and_r(v124, v186);
								v188 = bic_r(v124, v186);
								v189 = any(&v187);
								if v189 {
									(v197, v198, v199) = (v187, splat64(0u64 as u64), v143);
									'l57: loop {
										v200 = any(&v197);
										if v200 {
											v202 = lt64(v198, v55);
											v203 = v202;
											v204 = and_r(v197, v203);
											v205 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
											v207 = and_r(v202, v205);
											v208 = and_r(v197, v207);
											v209 = any(&v208);
											if v209 {
												v212 = ie8d99ed721405168(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v208, v15);
												v213 = v212;
												v214 = ie8d99ed721405168(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v208, v15);
												v218 = eq64(v213, a3);
												v219 = and_r(v208, v218);
												v220 = bsl_w(v219, v214, v199);
												v221 = bic_r(v208, v60);
												v222 = any(&v221);
												if v222 {
													v226 = bsl_w(v221, add64(v198, splat64(1u64 as u64)), v198);
													(v197, v198, v199) = (v221, v226, v220);
													continue 'l57;
												} else {
													v194 = v220;
													break 'b58;
												}
											} else {
												v194 = v199;
												break 'b58;
											}
										} else {
											v194 = v199;
											break 'b58;
										}
									}
								} else {
									v194 = v143;
									break 'b58;
								}
							}
							v195 = orr_r(v60, v188);
							(v128, v129) = (v195, v194);
							break 'b38;
						} else {
							(v128, v129) = (v60, v143);
							break 'b38;
						}
					} else {
						(v128, v129) = (v60, v83);
						break 'b38;
					}
				}
				v130 = bic_r(v61, v128);
				v131 = any(&v130);
				if v131 {
					v229 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
					v231 = ceq_r(v229, R([vdupq_n_u32(0); 1]));
					v232 = and_r(v130, v231);
					v233 = orr_r(v128, v232);
					v234 = bic_r(v130, v233);
					v235 = any(&v234);
					if v235 {
						(((a4 as u64)) as *mut u64).write_unaligned((l64(v129)[last(&v234)] as u64));
						v239 = bsl_r(v234, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
						v36 = v239;
						break 'b5;
					} else {
						v36 = splat(if false { u32::MAX } else { 0 });
						break 'b5;
					}
				} else {
					v36 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v36 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v36 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v36;
}

/// `delta_runs_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i795fafd046252051(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64) -> u64 {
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
					v86 = i086cfc476fcd1d5b(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v6, a0, v84);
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

/// `bloom_x`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i79774150510bfffb(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v8: u32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v27: bool;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v63: R<1>;
	'b4: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v11 = (l64(a0)[first(&v1) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = any(&v14);
		if v15 {
			(v22, v23, v24, v25, v26) = (v1, splat(0u32 as u32), a1, splat(v8 as u32), v4);
			'l3: loop {
				'b9: {
					v27 = any(&v22);
					if v27 {
						v35 = lda_u32(add64(a0, splat64(24u64 as u64)), v22);
						v37 = clt_r(v23, v35);
						v38 = and_r(v22, v37);
						v39 = any(&v38);
						if v39 {
							v46 = lda_u32(add64(a0, cat_w(add_r(splat(64u32 as u32), mul_r(v23, splat(16u32 as u32))), R([vdupq_n_u32(0); 1]))), v38);
							v47 = ceq_r(v46, splat(16u32 as u32));
							v48 = v47;
							v49 = and_r(v38, v48);
							v51 = bsl_r(v49, sub_r(v24, splat(1u32 as u32)), v24);
							v54 = bsl_r(v49, ceq_r(v24, splat(0u32 as u32)), v47);
							v55 = and_r(v38, v54);
							v56 = bsl_r(v55, v23, v25);
							v57 = orr_r(v26, v55);
							v58 = bic_r(v38, v57);
							v59 = any(&v58);
							if v59 {
								v63 = bsl_r(v58, add_r(v23, splat(1u32 as u32)), v23);
								(v22, v23, v24, v25, v26) = (v58, v63, v51, v56, v57);
								continue 'l3;
							} else {
								(v29, v30) = (v57, v56);
								break 'b9;
							}
						} else {
							(v29, v30) = (v26, v25);
							break 'b9;
						}
					} else {
						(v29, v30) = (v26, v25);
						break 'b9;
					}
				}
				v31 = bic_r(v1, v29);
				v32 = bsl_r(v31, splat(4294967295u32 as u32), v30);
				v20 = v32;
				break 'b4;
			}
		} else {
			v18 = i513207331a6d07f1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v11, a1);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `uglycl_op`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i79e0aa8681ae9cbf(cx: Cx, k: R<1>, a0: u32, a1: u32, a2: u32) -> u32 {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v5: u32;
	let mut v71: u32;
	let mut v11: R<1>;
	let mut v12: u32;
	let mut v15: R<1>;
	let mut v16: u32;
	let mut v19: R<1>;
	let mut v20: u32;
	let mut v23: R<1>;
	let mut v24: u32;
	let mut v27: R<1>;
	let mut v28: u32;
	let mut v31: R<1>;
	let mut v32: u32;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v39: R<1>;
	let mut v40: u32;
	let mut v43: R<1>;
	let mut v44: u32;
	let mut v47: R<1>;
	let mut v48: u32;
	let mut v51: R<1>;
	let mut v52: u32;
	let mut v55: R<1>;
	let mut v56: u32;
	let mut v59: R<1>;
	let mut v60: u32;
	let mut v63: R<1>;
	let mut v64: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v13: bool;
	let mut v17: bool;
	let mut v21: bool;
	let mut v25: bool;
	let mut v29: bool;
	let mut v33: bool;
	let mut v37: bool;
	let mut v41: bool;
	let mut v45: bool;
	let mut v49: bool;
	let mut v53: bool;
	let mut v57: bool;
	let mut v61: bool;
	let mut v65: bool;
	let mut v69: bool;
	let mut v89: u32;
	let mut v9: u32;
	let mut v93: u32;
	let mut v185: bool;
	let mut v199: bool;
	let mut v213: u32;
	let mut v102: u32;
	let mut v100: u32;
	let mut v113: u32;
	let mut v109: u32;
	let mut v126: u32;
	let mut v134: u32;
	let mut v142: u32;
	let mut v150: u32;
	let mut v158: u32;
	let mut v166: u32;
	let mut v174: u32;
	let mut v182: u32;
	let mut v189: bool;
	let mut v192: bool;
	let mut v206: bool;
	let mut v204: bool;
	let mut v103: u32;
	let mut v114: u32;
	let mut v118: u32;
	let mut v127: u32;
	let mut v135: u32;
	let mut v143: u32;
	let mut v151: u32;
	let mut v159: u32;
	let mut v167: u32;
	let mut v175: u32;
	let mut v183: u32;
	let mut v119: u32;
	let mut v196: u32;
	let mut v210: u32;
	let mut v197: u32;
	let mut v211: u32;
	'b62: {
		'b31: {
			'b30: {
				'b29: {
					'b28: {
						'b27: {
							'b26: {
								'b25: {
									'b24: {
										'b23: {
											'b22: {
												'b21: {
													'b20: {
														'b19: {
															'b18: {
																'b17: {
																	v0 = k;
																	v4 = R([vdupq_n_u32(0); 1]);
																	v5 = 0u32;
																	match a0 {
																		4u32 => {
																			v71 = a1.wrapping_add(a2);
																			(v11, v12) = (v4, v71);
																			break 'b17;
																		}
																		5u32 => {
																			(v11, v12) = (v0, v5);
																			break 'b17;
																		}
																		6u32 => {
																			(v15, v16) = (v0, v5);
																			break 'b18;
																		}
																		7u32 => {
																			(v19, v20) = (v0, v5);
																			break 'b19;
																		}
																		8u32 => {
																			(v23, v24) = (v0, v5);
																			break 'b20;
																		}
																		9u32 => {
																			(v27, v28) = (v0, v5);
																			break 'b21;
																		}
																		10u32 => {
																			(v31, v32) = (v0, v5);
																			break 'b22;
																		}
																		11u32 => {
																			(v35, v36) = (v0, v5);
																			break 'b23;
																		}
																		12u32 => {
																			(v39, v40) = (v0, v5);
																			break 'b24;
																		}
																		13u32 => {
																			(v43, v44) = (v0, v5);
																			break 'b25;
																		}
																		14u32 => {
																			(v47, v48) = (v0, v5);
																			break 'b26;
																		}
																		15u32 => {
																			(v51, v52) = (v0, v5);
																			break 'b27;
																		}
																		16u32 => {
																			(v55, v56) = (v0, v5);
																			break 'b28;
																		}
																		17u32 => {
																			(v59, v60) = (v0, v5);
																			break 'b29;
																		}
																		18u32 => {
																			(v63, v64) = (v0, v5);
																			break 'b30;
																		}
																		_ => {
																			(v67, v68) = (v0, v5);
																			break 'b31;
																		}
																	}
																}
																v13 = any(&v11);
																if v13 {
																	v89 = if any(&v11) { a1.wrapping_sub(a2) } else { v12 };
																	(v15, v16) = (v4, v89);
																	break 'b18;
																} else {
																	v9 = v12;
																	break 'b62;
																}
															}
															v17 = any(&v15);
															if v17 {
																v93 = if any(&v15) { a1.wrapping_mul(a2) } else { v16 };
																(v19, v20) = (v4, v93);
																break 'b19;
															} else {
																v9 = v16;
																break 'b62;
															}
														}
														v21 = any(&v19);
														if v21 {
															'b87: {
																if ((a2 == 0u32)) {
																	v102 = 0u32;
																	break 'b87;
																} else {
																	v100 = a1.checked_div(a2).unwrap_or(0);
																	v102 = v100;
																	break 'b87;
																}
															}
															v103 = if any(&v19) { v102 } else { v20 };
															(v23, v24) = (v4, v103);
															break 'b20;
														} else {
															v9 = v20;
															break 'b62;
														}
													}
													v25 = any(&v23);
													if v25 {
														'b88: {
															if ((a2 == 0u32)) {
																v113 = 0u32;
																break 'b88;
															} else {
																'b101: {
																	v109 = a1.checked_div(a2).unwrap_or(0);
																	if ((a1.checked_rem(a2).unwrap_or(0) != 0u32)) {
																		v118 = 1u32;
																		break 'b101;
																	} else {
																		v118 = 0u32;
																		break 'b101;
																	}
																}
																v119 = v109.wrapping_add(v118);
																v113 = v119;
																break 'b88;
															}
														}
														v114 = if any(&v23) { v113 } else { v24 };
														(v27, v28) = (v4, v114);
														break 'b21;
													} else {
														v9 = v24;
														break 'b62;
													}
												}
												v29 = any(&v27);
												if v29 {
													'b91: {
														if ((a1 < a2)) {
															v126 = a1;
															break 'b91;
														} else {
															v126 = a2;
															break 'b91;
														}
													}
													v127 = if any(&v27) { v126 } else { v28 };
													(v31, v32) = (v4, v127);
													break 'b22;
												} else {
													v9 = v28;
													break 'b62;
												}
											}
											v33 = any(&v31);
											if v33 {
												'b92: {
													if ((a1 > a2)) {
														v134 = a1;
														break 'b92;
													} else {
														v134 = a2;
														break 'b92;
													}
												}
												v135 = if any(&v31) { v134 } else { v32 };
												(v35, v36) = (v4, v135);
												break 'b23;
											} else {
												v9 = v32;
												break 'b62;
											}
										}
										v37 = any(&v35);
										if v37 {
											'b93: {
												if ((a1 < a2)) {
													v142 = 1u32;
													break 'b93;
												} else {
													v142 = 0u32;
													break 'b93;
												}
											}
											v143 = if any(&v35) { v142 } else { v36 };
											(v39, v40) = (v4, v143);
											break 'b24;
										} else {
											v9 = v36;
											break 'b62;
										}
									}
									v41 = any(&v39);
									if v41 {
										'b94: {
											if ((a1 <= a2)) {
												v150 = 1u32;
												break 'b94;
											} else {
												v150 = 0u32;
												break 'b94;
											}
										}
										v151 = if any(&v39) { v150 } else { v40 };
										(v43, v44) = (v4, v151);
										break 'b25;
									} else {
										v9 = v40;
										break 'b62;
									}
								}
								v45 = any(&v43);
								if v45 {
									'b95: {
										if ((a1 == a2)) {
											v158 = 1u32;
											break 'b95;
										} else {
											v158 = 0u32;
											break 'b95;
										}
									}
									v159 = if any(&v43) { v158 } else { v44 };
									(v47, v48) = (v4, v159);
									break 'b26;
								} else {
									v9 = v44;
									break 'b62;
								}
							}
							v49 = any(&v47);
							if v49 {
								'b96: {
									if ((a1 != a2)) {
										v166 = 1u32;
										break 'b96;
									} else {
										v166 = 0u32;
										break 'b96;
									}
								}
								v167 = if any(&v47) { v166 } else { v48 };
								(v51, v52) = (v4, v167);
								break 'b27;
							} else {
								v9 = v48;
								break 'b62;
							}
						}
						v53 = any(&v51);
						if v53 {
							'b97: {
								if ((a1 > a2)) {
									v174 = 1u32;
									break 'b97;
								} else {
									v174 = 0u32;
									break 'b97;
								}
							}
							v175 = if any(&v51) { v174 } else { v52 };
							(v55, v56) = (v4, v175);
							break 'b28;
						} else {
							v9 = v52;
							break 'b62;
						}
					}
					v57 = any(&v55);
					if v57 {
						'b98: {
							if ((a1 >= a2)) {
								v182 = 1u32;
								break 'b98;
							} else {
								v182 = 0u32;
								break 'b98;
							}
						}
						v183 = if any(&v55) { v182 } else { v56 };
						(v59, v60) = (v4, v183);
						break 'b29;
					} else {
						v9 = v56;
						break 'b62;
					}
				}
				v61 = any(&v59);
				if v61 {
					'b99: {
						v185 = (a1 != 0u32);
						if v185 {
							v189 = if any(&v59) { ((a2 != 0u32)) } else { v185 };
							v192 = v189;
							break 'b99;
						} else {
							v192 = v185;
							break 'b99;
						}
					}
					'b106: {
						if v192 {
							v196 = 1u32;
							break 'b106;
						} else {
							v196 = 0u32;
							break 'b106;
						}
					}
					v197 = if any(&v59) { v196 } else { v60 };
					(v63, v64) = (v4, v197);
					break 'b30;
				} else {
					v9 = v60;
					break 'b62;
				}
			}
			v65 = any(&v63);
			if v65 {
				'b100: {
					v199 = (a1 != 0u32);
					if v199 {
						v206 = v199;
						break 'b100;
					} else {
						v204 = if any(&v63) { ((a2 != 0u32)) } else { v199 };
						v206 = v204;
						break 'b100;
					}
				}
				'b107: {
					if v206 {
						v210 = 1u32;
						break 'b107;
					} else {
						v210 = 0u32;
						break 'b107;
					}
				}
				v211 = if any(&v63) { v210 } else { v64 };
				(v67, v68) = (v4, v211);
				break 'b31;
			} else {
				v9 = v64;
				break 'b62;
			}
		}
		v69 = any(&v67);
		if v69 {
			v213 = if any(&v67) { 0u32 } else { v68 };
			v9 = v213;
			break 'b62;
		} else {
			v9 = v68;
			break 'b62;
		}
	}
	return v9;
}

/// `member_kills`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i79f99458afee82fd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: bool;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v17: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	'b3: {
		v0 = k;
		v8 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		if v8 {
			v10 = i46d6b2555b98e94c(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v0, a0, a1, a3);
			v12 = and_r(R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v10.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(1));
			v17 = v12;
			break 'b3;
		} else {
			v14 = i4693759cbc7bd17e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v0, a0, a2, a3);
			v15 = and_r(v14, splat(1));
			v17 = v15;
			break 'b3;
		}
	}
	return cne_r(v17, R([vdupq_n_u32(0); 1]));
}

/// `order_rank_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7a045694ae0a7e52(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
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
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v144: u64;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v154: u32;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<2>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v165: R<1>;
	let mut v167: u32;
	let mut v170: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v51 as u64); 8], &v60, 176);
				v68 = i56f75e17f462e4e4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				v70 = ne64(v68, splat64(0u64 as u64));
				v71 = and_r(v60, v70);
				v72 = any(&v71);
				if v72 {
					sta_u32(add64(v68, splat64(0u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(4u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(8u64 as u64)), v71, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v84 = 0u32;
					'l13: loop {
						'b18: {
							v90 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v60, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v60, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v60, v113);
							if v115 {
								v141 = a1.wrapping_add((((v84.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v144 = a2.wrapping_add(((v84.wrapping_mul(v50) as u64)));
								v145 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v51 as u64); 8], &v114, 176);
								v147 = fla((cx.fp as u64).wrapping_add(27904), 144);
								v148 = fla((cx.fp as u64).wrapping_add(32512), 144);
								i273ff4533c2bb584(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v114, v145, v141, v144);
								v150 = fla((cx.fp as u64).wrapping_add(52224), 144);
								cpyb((cx.fp as u64).wrapping_add(32512), (cx.fp as u64).wrapping_add(52224), &v114, 144);
								cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(32512), &v114, 144);
								v154 = (((v141.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v155 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v114, v145, splat(v154 as u32));
								v156 = fla((cx.fp as u64).wrapping_add(28040), 144);
								v157 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(28040)) as *const u8, iota(0), 144), R([vdupq_n_u32(0); 1]));
								v158 = v157;
								v159 = bic_r(v114, v158);
								v160 = fla((cx.fp as u64).wrapping_add(28012), 144);
								v161 = ld_u32(((cx.fp as u64).wrapping_add(28012)) as *const u8, iota(0), 144);
								v162 = bsl_r(v159, v161, splat(0u32 as u32));
								v165 = v162;
								break 'b25;
							} else {
								v165 = splat(v43 as u32);
								break 'b25;
							}
						}
						v167 = (words1(bsl_r(v136, splat(0u32 as u32), v165))[first(&v60) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v167);
						if v61 {
							v170 = v84.wrapping_add(1u32);
							if v61 {
								if ((v170 < v46)) {
									v84 = v170;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}


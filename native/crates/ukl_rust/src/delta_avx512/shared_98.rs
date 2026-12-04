//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `ch_arg`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied14a87f0b1847dd(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u32;
	let mut v10: R<1>;
	let mut v18: u32;
	let mut v30: R<1>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v56: R<2>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<2>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	'b3: {
		v0 = k;
		v9 = 0u32;
		v10 = R([vdupq_n_u32(0); 1]);
		v18 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v18 == 4294967295u32)) {
			v30 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v22 = fla(cx.fp as u64 + 7936, 352);
			v23 = fla(cx.fp as u64 + 19200, 352);
			icdc67787e3ed456a(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v0, a0, v18, 0u32, a1, 1u32, a2);
			v25 = fla(cx.fp as u64 + 60928, 352);
			cpy(at((cx.fp as u64 + 19200), iota(0), 352), at((cx.fp as u64 + 60928), iota(0), 352), &v0, 352);
			cpy(at((cx.fp as u64 + 7936), iota(0), 352), at((cx.fp as u64 + 19200), iota(0), 352), &v0, 352);
			v28 = i338a55e5292903b3(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v0, v22);
			(v32, v33, v34, v35) = (v0, v28, splat(v9 as u32), v10);
			'l4: loop {
				'b9: {
					v36 = any(&v32);
					if v36 {
						v44 = cne_r(v33, splat(4294967295u32 as u32));
						v45 = and_r(v32, v44);
						v46 = any(&v45);
						if v46 {
							'b12: {
								v49 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v45, a0, v18, v33, 2u32);
								v50 = eq64(v49, a3);
								v51 = v50;
								v52 = and_r(v45, v51);
								v53 = any(&v52);
								if v53 {
									v56 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v52, a0, v18, v33, 3u32);
									v58 = bsl_r(v52, eq64(v56, a4), v50);
									v61 = v58;
									break 'b12;
								} else {
									v61 = v50;
									break 'b12;
								}
							}
							'b15: {
								v62 = v61;
								v63 = and_r(v45, v62);
								v64 = any(&v63);
								if v64 {
									v66 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v63, a0, v18, v33, 4u32);
									v69 = bsl_r(v63, eq64(v66, cat_w(a5, R([vdupq_n_u32(0); 1]))), v61);
									v72 = v69;
									break 'b15;
								} else {
									v72 = v61;
									break 'b15;
								}
							}
							'b18: {
								v73 = v72;
								v74 = and_r(v45, v73);
								v75 = any(&v74);
								if v75 {
									v77 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v74, a0, v18, v33, 5u32);
									v79 = bsl_r(v74, (lo::<1, 2>(v77)), v34);
									v80 = orr_r(v35, v74);
									(v83, v84) = (v80, v79);
									break 'b18;
								} else {
									(v83, v84) = (v35, v34);
									break 'b18;
								}
							}
							v85 = bic_r(v45, v83);
							v86 = any(&v85);
							if v86 {
								v88 = i338a55e5292903b3(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v85, v22);
								v89 = bsl_r(v85, v88, v33);
								(v32, v33, v34, v35) = (v85, v89, v84, v83);
								continue 'l4;
							} else {
								(v38, v39) = (v83, v84);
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
				v40 = bic_r(v0, v38);
				v41 = bsl_r(v40, splat(4294967295u32 as u32), v39);
				v30 = v41;
				break 'b3;
			}
		}
	}
	return v30;
}

/// `atom_is`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied184c97da272a4b(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<1>;
	let mut v10: u32;
	let mut v15: bool;
	let mut v17: u32;
	let mut v18: u64;
	let mut v20: u32;
	let mut v21: u32;
	let mut v24: i32;
	let mut v27: i32;
	let mut v29: i32;
	let mut v30: u32;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v53: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v78: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v82: R<1>;
	let mut v113: R<1>;
	let mut v115: R<1>;
	'b3: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v15 = false;
		v17 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v21 = v17.wrapping_add(88u32);
		v24 = (((v21 & ((!0u32)))) as i32);
		v27 = (((v18.wrapping_add(((v21 as u64))) as u64)) as *const i32).read_unaligned();
		v29 = v24.wrapping_add(v27.wrapping_mul((1i64 as i32)));
		v30 = (v29 as u32);
		v32 = ceq_r(a1, splat(0u32 as u32));
		v33 = bic_r(v2, v32);
		v34 = any(&v33);
		if v34 {
			v37 = i396bab42171d8544(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v33, a0, sub_r(a1, splat(1u32 as u32)));
			v38 = bsl_r(v33, v37, splat(0u32 as u32));
			v41 = v38;
			break 'b3;
		} else {
			v41 = splat(0u32 as u32);
			break 'b3;
		}
	}
	v42 = i396bab42171d8544(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, a0, a1);
	v43 = fla(cx.fp as u64 + 2304, 4);
	{ let i = words1(iota(0)); stj_u32(v2, splat(v20 as u32), |j| (((cx.fp as u64 + 2304)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
	(v46, v47, v48, v49, v50) = (v2, splat(v10 as u32), v41, splat(if v15 { u32::MAX } else { 0 }), v8);
	'l4: loop {
		'b9: {
			v51 = any(&v46);
			if v51 {
				v60 = fla(cx.fp as u64 + 2560, 4);
				v61 = i87a7dadd9fd9ab85(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v46, splat64(a2 as u64), v43, v60);
				v62 = bsl_r(v46, v61, v47);
				v63 = cne_r(v61, splat(0u32 as u32));
				v66 = and_r(v63, cne_r(v62, splat(4294967295u32 as u32)));
				v67 = and_r(v46, v66);
				v68 = any(&v67);
				if v68 {
					(v73, v74, v75, v76, v77) = (v67, splat(0u32 as u32), v48, v49, v50);
					'l10: loop {
						'b15: {
							v78 = any(&v73);
							if v78 {
								v85 = clt_r(v74, v62);
								v86 = and_r(v73, v85);
								v87 = any(&v86);
								if v87 {
									v90 = cge_r(v75, v42);
									v91 = v90;
									v92 = bic_r(v86, v91);
									v93 = add_r(splat(v30 as u32), v75);
									v96 = ld_u8(base_on(&v92, 0u64.wrapping_add((v18 as u64))), ix_on(v92, v93), 1);
									v97 = v96;
									v98 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 2560)) as *const u32).add(16 * r))));
									v104 = orr_r(v90, cne_r(v97, and_r(R(core::array::from_fn(|r| vshlq_u32(v98.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(mul_r(splat(8u32 as u32), v74).0[r], vdupq_n_u32(31))))))), splat(255u32 as u32))));
									v105 = and_r(v86, v104);
									v106 = bsl_r(v105, splat(if false { u32::MAX } else { 0 }), v76);
									v107 = orr_r(v77, v105);
									v108 = bic_r(v86, v107);
									v109 = any(&v108);
									if v109 {
										v113 = bsl_r(v108, add_r(v74, splat(1u32 as u32)), v74);
										v115 = bsl_r(v108, add_r(v75, splat(1u32 as u32)), v75);
										(v73, v74, v75, v76, v77) = (v108, v113, v115, v106, v107);
										continue 'l10;
									} else {
										(v80, v81) = (v107, v106);
										break 'b15;
									}
								} else {
									(v80, v81) = (v77, v76);
									break 'b15;
								}
							} else {
								(v80, v81) = (v77, v76);
								break 'b15;
							}
						}
						v82 = bic_r(v67, v80);
						(v46, v47, v48, v49, v50) = (v82, v62, v75, v81, v80);
						continue 'l4;
					}
				} else {
					v53 = v62;
					break 'b9;
				}
			} else {
				v53 = v47;
				break 'b9;
			}
		}
		v54 = bic_r(v2, v50);
		v55 = ceq_r(v53, splat(0u32 as u32));
		return bsl_r(v54, and_r(v55, ceq_r(v48, v42)), v49);
	}
}

/// `wv_outputs`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied28a6092d9144cd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<1>, a9: R<1>, a10: u32, a11: u64, a12: R<1>) -> R<1> {
	let mut v5: R<1>;
	let mut v19: R<1>;
	let mut v20: u32;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v49: R<1>;
	let mut v50: u32;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v57: u64;
	let mut v58: u32;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v73: R<1>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v101: u32;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v118: R<1>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v130: R<2>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v146: R<1>;
	let mut v182: R<2>;
	let mut v183: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v147: R<1>;
	let mut v199: bool;
	let mut v164: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v201: R<1>;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v227: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v249: R<1>;
	'b5: {
		v5 = k;
		v19 = R([vdupq_n_u32(0); 1]);
		v20 = 0u32;
		v38 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v5, a9), 1);
		v39 = ceq_r(v38, splat(6u32 as u32));
		v42 = orr_r(v39, ceq_r(v38, splat(8u32 as u32)));
		v43 = and_r(v5, v42);
		v44 = any(&v43);
		if v44 {
			if ((a11 != 0u64)) {
				if5a00f295791f145(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v43, a7, a8, a11, a12, (1i64 as i32), 4294967295u32, 0u32);
				(v49, v50) = (v43, 1u32);
				break 'b5;
			} else {
				(v49, v50) = (v43, 1u32);
				break 'b5;
			}
		} else {
			(v49, v50) = (v19, v20);
			break 'b5;
		}
	}
	'b10: {
		v51 = bic_r(v5, v49);
		v52 = any(&v51);
		if v52 {
			'b11: {
				v57 = a7.wrapping_add(324u64);
				v58 = (((v57 as u64)) as *const u32).read_unaligned();
				v62 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v58 as u32), a8), splat(0u32 as u32))));
				v65 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v51, v62), 1);
				v66 = id7833793323fe525(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v51, a1, v65);
				v68 = cne_r(v66, splat(0u32 as u32));
				v69 = and_r(v51, v68);
				v70 = any(&v69);
				if v70 {
					v75 = fla(cx.fp as u64 + 39936, 256);
					cpy(at((cx.fp as u64 + 39936), iota(0), 256), [(a0 as u64); 16], &v69, 176);
					v77 = fla(cx.fp as u64 + 40112, 256);
					{ let i = words1(iota(0)); stj_u64(v69, splat64(a1 as u64), |j| (((cx.fp as u64 + 40112)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					v79 = fla(cx.fp as u64 + 40120, 256);
					{ let i = words1(iota(0)); stj_u64(v69, splat64(a4 as u64), |j| (((cx.fp as u64 + 40120)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					v81 = fla(cx.fp as u64 + 40128, 256);
					{ let i = words1(iota(0)); stj_u64(v69, splat64(a7 as u64), |j| (((cx.fp as u64 + 40128)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					v83 = fla(cx.fp as u64 + 40136, 256);
					{ let i = words1(iota(0)); stj_u32(v69, a8, |j| (((cx.fp as u64 + 40136)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					cpy(at((cx.fp as u64 + 39936).wrapping_add(208u64), iota(0), 256), [(a6 as u64); 16], &v69, 48);
					v87 = fla(cx.fp as u64 + 48128, 256);
					cpy(at((cx.fp as u64 + 48128), iota(0), 256), at((cx.fp as u64 + 39936), iota(0), 256), &v69, 256);
					v89 = fla(cx.fp as u64 + 9984, 256);
					cpy(at((cx.fp as u64 + 9984), iota(0), 256), at((cx.fp as u64 + 48128), iota(0), 256), &v69, 256);
					v91 = id2eb1c39985e217c(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v69, v89, splat64(a5 as u64), a9, splat64(a11 as u64), a12);
					v92 = bsl_r(v69, v91, splat(v50 as u32));
					v93 = orr_r(v49, v69);
					(v96, v97) = (v93, v92);
					break 'b11;
				} else {
					(v96, v97) = (v49, splat(v50 as u32));
					break 'b11;
				}
			}
			v98 = bic_r(v51, v96);
			v99 = any(&v98);
			if v99 {
				'b16: {
					v101 = (((v57 as u64)) as *const u32).read_unaligned();
					v105 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v101 as u32), a8), splat(1u32 as u32))));
					v108 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v98, v105), 1);
					v109 = fla(cx.fp as u64 + 18432, 168);
					v110 = fla(cx.fp as u64 + 23808, 168);
					ibd8570d63b2b4a36(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v98, a0, a2, v108, a3);
					v112 = fla(cx.fp as u64 + 43520, 168);
					cpy(at((cx.fp as u64 + 23808), iota(0), 168), at((cx.fp as u64 + 43520), iota(0), 168), &v98, 168);
					cpy(at((cx.fp as u64 + 18432), iota(0), 168), at((cx.fp as u64 + 23808), iota(0), 168), &v98, 168);
					v118 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v108), splat(0u32 as u32))));
					v121 = ld_u64((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v98, v118), 1);
					v122 = v121;
					if ((a10 == 1u32)) {
						break 'b16;
					} else {
						if ((a10 == 2u32)) {
							break 'b16;
						} else {
							if v99 {
								'b30: {
									if ((a10 == 3u32)) {
										v182 = i6ec53f54433ca6de(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v98, splat64(a1 as u64), v109, v122, splat64(a7 as u64), a8, a9);
										v183 = lo::<1, 2>(v182);
										v185 = lo::<1, 2>(shr64(v182, (32u64 as u32) % 64));
										v186 = i402ff36c175bce4b(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v98, v109, v185, v183);
										(v195, v196, v197, v198) = (v98, v186, splat(if false { u32::MAX } else { 0 }), v19);
										'l29: loop {
											'b42: {
												v199 = any(&v195);
												if v199 {
													v204 = cne_r(v196, splat(4294967295u32 as u32));
													v205 = and_r(v195, v204);
													v206 = any(&v205);
													if v206 {
														v209 = i970634670314e68d(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v205, splat64(a1 as u64), v109, v122, splat64(a7 as u64), a8, a9, v196);
														v210 = v209;
														v211 = and_r(v205, v210);
														v212 = bsl_r(v211, splat(if true { u32::MAX } else { 0 }), v197);
														v213 = orr_r(v198, v211);
														v214 = bic_r(v205, v213);
														v215 = bic_r(v214, v96);
														v216 = any(&v215);
														if v216 {
															v219 = i0a298b4769151b94(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v215, v109, v185, v183, v196);
															v220 = bsl_r(v215, v219, v196);
															(v195, v196, v197, v198) = (v215, v220, v212, v213);
															continue 'l29;
														} else {
															v201 = v212;
															break 'b42;
														}
													} else {
														v201 = v197;
														break 'b42;
													}
												} else {
													v201 = v197;
													break 'b42;
												}
											}
											if v99 {
												v223 = and_r(v201, splat(1));
												v224 = add_r(a9, splat(12u32 as u32));
												v227 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v98, v224), 1);
												v233 = cne_r(v223, and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v227.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1)));
												v234 = bic_r(v98, v233);
												v235 = bsl_r(v234, splat(0u32 as u32), splat(1u32 as u32));
												v193 = v235;
												break 'b30;
											} else {
												v193 = splat(0u32 as u32);
												break 'b30;
											}
										}
									} else {
										v188 = i68d364d9b6179b1a(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v98, splat64(a1 as u64), v109, v122, splat64(a7 as u64), a8, a9);
										v189 = v188;
										v190 = bic_r(v98, v189);
										v191 = bsl_r(v190, splat(0u32 as u32), splat(1u32 as u32));
										v193 = v191;
										break 'b30;
									}
								}
								if v99 {
									'b52: {
										v238 = ceq_r(v193, splat(1u32 as u32));
										v241 = and_r(v238, splat(if ((a11 != 0u64)) { u32::MAX } else { 0 }));
										v242 = and_r(v98, v241);
										v243 = any(&v242);
										if v243 {
											if5a00f295791f145(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v242, a7, a8, a11, a12, (1i64 as i32), 4294967295u32, 0u32);
											break 'b52;
										} else {
											break 'b52;
										}
									}
									v249 = bsl_r(v98, v193, v97);
									v73 = v249;
									break 'b10;
								} else {
									v73 = v97;
									break 'b10;
								}
							} else {
								v73 = v97;
								break 'b10;
							}
						}
					}
				}
				v126 = add_r(a9, splat(24u32 as u32));
				v129 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v98, v126), 1);
				v130 = i6ec53f54433ca6de(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v98, splat64(a1 as u64), v109, v122, splat64(a7 as u64), a8, a9);
				v131 = lo::<1, 2>(v130);
				v133 = lo::<1, 2>(shr64(v130, (32u64 as u32) % 64));
				v134 = i402ff36c175bce4b(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v98, v109, v133, v131);
				(v141, v142, v143) = (v98, v134, splat(0u32 as u32));
				'l19: loop {
					'b28: {
						v144 = any(&v141);
						if v144 {
							v150 = cne_r(v142, splat(4294967295u32 as u32));
							v151 = and_r(v141, v150);
							v152 = any(&v151);
							if v152 {
								'b39: {
									v155 = i970634670314e68d(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v151, splat64(a1 as u64), v109, v122, splat64(a7 as u64), a8, a9, v142);
									v156 = v155;
									v157 = and_r(v151, v156);
									v158 = any(&v157);
									if v158 {
										'b45: {
											if ((a11 != 0u64)) {
												ieaf3097a8430c6e1(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v157, splat64(a7 as u64), a8, splat64(a11 as u64), add_r(a12, v143), splat((1i64 as i32) as u32), v129, v142);
												break 'b45;
											} else {
												break 'b45;
											}
										}
										v173 = bsl_r(v157, add_r(v143, splat(1u32 as u32)), v143);
										v164 = v173;
										break 'b39;
									} else {
										v164 = v143;
										break 'b39;
									}
								}
								v165 = bic_r(v151, v96);
								v166 = any(&v165);
								if v166 {
									v175 = i0a298b4769151b94(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v165, v109, v133, v131, v142);
									v176 = bsl_r(v165, v175, v142);
									(v141, v142, v143) = (v165, v176, v164);
									continue 'l19;
								} else {
									v146 = v164;
									break 'b28;
								}
							} else {
								v146 = v143;
								break 'b28;
							}
						} else {
							v146 = v143;
							break 'b28;
						}
					}
					v147 = bsl_r(v98, v146, v97);
					v73 = v147;
					break 'b10;
				}
			} else {
				v73 = v97;
				break 'b10;
			}
		} else {
			v73 = splat(v50 as u32);
			break 'b10;
		}
	}
	return v73;
}

/// `state_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee015daca26f746d(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	v0 = k;
	v5 = ia325b0d3302c3ae0(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
	v6 = fla(cx.fp as u64 + 6400, 80);
	i49ce6bbdf664cac9(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v5);
	v8 = fla(cx.fp as u64 + 18432, 80);
	cpy(at((cx.fp as u64 + 6400), iota(0), 80), at((cx.fp as u64 + 18432), iota(0), 80), &v0, 80);
	v10 = i06be970aa5c4b566(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, v6, a2, splat(a3 as u32));
	return v10;
}

/// `consolidate_digests_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee2150e7a968ad48(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v103: R<1>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<2>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<1>;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v6, v58);
		v60 = bic_r(v6, v59);
		v61 = any(&v60);
		if v61 {
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v68, 176);
					v74 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(v74, v77, splat(0u32 as u32));
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v88 = any(&v84);
					if v88 {
						v93 = lda_u32(add64(a3, splat64(8u64 as u64)), v84);
						v95 = clt_r(v85, v93);
						v96 = and_r(v84, v95);
						v97 = any(&v96);
						if v97 {
							'b17: {
								v103 = mul_r(v85, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v96);
								v114 = cne_r(v113, splat(0u32 as u32));
								v115 = v114;
								v116 = and_r(v96, v115);
								v117 = any(&v116);
								if v117 {
									v121 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v116, v103), 4);
									v122 = cne_r(v121, splat(0u32 as u32));
									v123 = v122;
									v124 = bic_r(v116, v123);
									v126 = ld_u32(base_on(&v124, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v124, v103), 4);
									v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v86);
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 1])), v114);
									(v134, v135) = (v131, v129);
									break 'b17;
								} else {
									(v134, v135) = (v114, v86);
									break 'b17;
								}
							}
							'b20: {
								v136 = v134;
								v137 = and_r(v96, v136);
								v138 = any(&v137);
								if v138 {
									v140 = lda_u32(a3, v137);
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v145 = lda_u32(v144, v137);
									sta_u32(v144, v137, add_r(v145, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v150 = bic_r(v96, v136);
								if v138 {
									v153 = lda_u32(add64(a3, splat64(12u64 as u64)), v137);
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 1])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = ia7f276945808d002(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
									v168 = bsl_r(v137, v167, v87);
									v171 = v168;
									break 'b23;
								} else {
									v171 = v87;
									break 'b23;
								}
							}
							v172 = bsl_r(v150, splat(0u32 as u32), v171);
							v173 = (l64(v106)[first(&v96)] as u64);
							v174 = (words1(v172)[first(&v96)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
							v176 = bic_r(v96, v59);
							v177 = any(&v176);
							if v177 {
								v180 = bsl_r(v176, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v176, v180, v135, v172);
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
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		if3e17e84d956a371(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `ukl_ld_window`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee3670c58a7d5a01(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v46: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<2>;
	let mut v67: R<2>;
	'b3: {
		v1 = k;
		if ((a2 == 8u32)) {
			v16 = lda_u64(add64(splat64(a0 as u64), a1), v1);
			v20 = v16;
			break 'b3;
		} else {
			if ((a2 == 4u32)) {
				v24 = lda_u32(add64(splat64(a0 as u64), a1), v1);
				v25 = cat_w(v24, R([vdupq_n_u32(0); 1]));
				v20 = v25;
				break 'b3;
			} else {
				if ((a2 == 2u32)) {
					v31 = lda_u16(add64(splat64(a0 as u64), a1), v1);
					v32 = cat_w(v31, R([vdupq_n_u32(0); 1]));
					v20 = v32;
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v38 = lda_u8(add64(splat64(a0 as u64), a1), v1);
						v39 = cat_w(v38, R([vdupq_n_u32(0); 1]));
						v20 = v39;
						break 'b3;
					} else {
						v42 = add64(splat64(a0 as u64), a1);
						v46 = lo::<1, 2>(and_r(add64(splat64(((a0 as u64)) as u64), a1), splat64(7u64 as u64)));
						v48 = sub64(v42, cat_w(v46, R([vdupq_n_u32(0); 1])));
						v49 = mul_r(v46, splat(8u32 as u32));
						v50 = lda_u64(v48, v1);
						v52 = shrv64(v50, and_r(lo::<1, 2>(cat_w(v49, R([vdupq_n_u32(0); 1]))), splat(63)));
						v53 = cne_r(v49, splat(0u32 as u32));
						v58 = and_r(v53, cgt_r(add_r(v49, splat(a2.wrapping_mul(8u32) as u32)), splat(64u32 as u32)));
						v59 = and_r(v1, v58);
						v60 = bic_r(v1, v58);
						v62 = lda_u64(add64(v48, splat64(8u64 as u64)), v59);
						v67 = bsl_w(v60, v52, orr_r(v52, shlv64(v62, and_r(lo::<1, 2>(cat_w(sub_r(splat(64u32 as u32), v49), R([vdupq_n_u32(0); 1]))), splat(63)))));
						v20 = v67;
						break 'b3;
					}
				}
			}
		}
	}
	return v20;
}

/// `merge_segments`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee5b1b9fb1b5423b(cx: Cx) {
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
	i68cb85befccbce1f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `digest_before`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieea959762b81303a(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v45: R<2>;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: R<2>;
	let mut v55: R<1>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<1>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	'b5: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v10 = 0u64;
		v12 = (l64(a0)[first(&v1)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = (l64(a1)[first(&v1)] as u64);
		v18 = eq64(a1, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			'b6: {
				v23 = lda_u64(a0, v1);
				v25 = lda_u32(add64(v23, splat64(0u64 as u64)), v1);
				v27 = ceq_r(a2, v25);
				v28 = and_r(v1, v27);
				v29 = any(&v28);
				if v29 {
					v35 = lda_u64(a1, v28);
					v37 = lda_u32(add64(a1, splat64(12u64 as u64)), v28);
					v45 = lda_u64(add64(v35, cat_w(add_r(v37, mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v25, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))))), R([vdupq_n_u32(0); 1]))), v28);
					(v48, v49) = (v28, v45);
					break 'b6;
				} else {
					(v48, v49) = (v5, splat64(v10 as u64));
					break 'b6;
				}
			}
			v50 = bic_r(v1, v48);
			v51 = any(&v50);
			if v51 {
				v53 = lda_u64(a1, v50);
				v55 = lda_u32(add64(a1, splat64(12u64 as u64)), v50);
				v61 = lda_u64(add64(v53, cat_w(add_r(v55, mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a2.0[r], vdupq_n_s32(-6)))))), R([vdupq_n_u32(0); 1]))), v50);
				v62 = lda_u64(a1, v50);
				v64 = lda_u32(add64(a1, splat64(8u64 as u64)), v50);
				v69 = lda_u64(add64(v62, cat_w(add_r(v64, mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v50);
				v71 = bsl_w(v50, add64(v61, v69), v49);
				v33 = v71;
				break 'b5;
			} else {
				v33 = v49;
				break 'b5;
			}
		} else {
			v31 = i7646dbfb8287f918(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, v16, a2);
			v33 = v31;
			break 'b5;
		}
	}
	return v33;
}

/// `consolidate_count_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieec0195529c2a9e6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v9: R<2>;
	let mut v12: R<2>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v15: u64;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v18: R<2>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v33: u32;
	let mut v34: u64;
	let mut v35: R<2>;
	let mut v36: R<1>;
	'b3: {
		v1 = k;
		v6 = fla(cx.fp as u64 + 7424, 208);
		v7 = fla(cx.fp as u64 + 14080, 208);
		i5021e769131be813(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, a1, a2, true);
		v9 = fla(cx.fp as u64 + 45056, 208);
		cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 45056), iota(0), 208), &v1, 208);
		cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v1, 208);
		v12 = fla(cx.fp as u64 + 20736, 64);
		v13 = a1.wrapping_add(4u64);
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		v15 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, v14);
		v16 = fla(cx.fp as u64 + 7628, 208);
		v17 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v18 = fla(cx.fp as u64 + 22784, 64);
		v20 = splat(if ((v15 == v15)) { u32::MAX } else { 0 });
		v21 = bic_r(v1, v20);
		v22 = any(&v21);
		if v22 {
			i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, splat64(v15 as u64), v17);
			v25 = fla(cx.fp as u64 + 28672, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v1, 64);
			break 'b3;
		} else {
			i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v15, v17);
			v29 = fla(cx.fp as u64 + 28672, 64);
			cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 28672), iota(0), 64), &v1, 64);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v1, 64);
	v33 = (((v13 as u64)) as *const u32).read_unaligned();
	v34 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, v33);
	v35 = fla(cx.fp as u64 + 20748, 64);
	v36 = ld_u32(((cx.fp as u64 + 20748)) as *const u8, iota(0), 64);
	return v36;
}

/// `k0_pass_scan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieec7b48849046957(cx: Cx) {
	let mut v14: R<1>;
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
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: u32;
	let mut v48: R<1>;
	let mut v49: u64;
	let mut v50: u64;
	let mut v51: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v66: u32;
	let mut v69: u32;
	let mut v73: u32;
	let mut v78: u32;
	let mut v83: u32;
	let mut v97: u32;
	let mut v98: R<1>;
	let mut v99: u32;
	let mut v100: u64;
	let mut v101: u64;
	let mut v103: u64;
	let mut v106: u32;
	let mut v87: u32;
	let mut v92: u32;
	let mut v110: u32;
	let mut v114: u64;
	let mut v117: u64;
	let mut v123: u64;
	let mut v124: u64;
	let mut v125: u64;
	let mut v126: u32;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v131: u64;
	let mut v136: u32;
	let mut v137: bool;
	let mut v151: R<1>;
	let mut v148: u32;
	let mut v149: bool;
	let mut v142: u32;
	let mut v143: bool;
	let mut v152: bool;
	let mut v160: R<1>;
	let mut v156: u32;
	let mut v158: R<1>;
	let mut v173: u32;
	let mut v174: u64;
	let mut v175: u64;
	let mut v177: u64;
	let mut v179: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v184: u64;
	let mut v185: u32;
	let mut v190: u32;
	let mut v192: u32;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: u32;
	let mut v168: u32;
	let mut v162: i32;
	let mut v164: R<1>;
	let mut v198: bool;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v210: R<1>;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v219: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: bool;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: u32;
	let mut v305: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<1>;
	let mut v310: R<2>;
	let mut v314: R<2>;
	let mut v317: R<2>;
	let mut v320: R<2>;
	let mut v322: R<2>;
	let mut v324: u64;
	let mut v325: u32;
	let mut v326: R<1>;
	let mut v328: u64;
	let mut v329: R<1>;
	let mut v330: u32;
	let mut v333: u64;
	let mut v334: R<1>;
	let mut v335: u32;
	let mut v337: u64;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: i64;
	let mut v344: R<1>;
	let mut v303: bool;
	let mut v233: u32;
	let mut v240: u32;
	let mut v241: R<1>;
	let mut v235: u32;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v292: u32;
	let mut v251: R<2>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v351: R<2>;
	let mut v356: R<1>;
	let mut v357: bool;
	let mut v359: R<1>;
	let mut v373: u32;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v293: u32;
	let mut v257: bool;
	let mut v364: R<1>;
	let mut v391: bool;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v259: R<1>;
	let mut v367: u32;
	let mut v397: bool;
	let mut v272: R<2>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v260: R<1>;
	let mut v261: u32;
	let mut v400: R<1>;
	let mut v393: R<1>;
	let mut v394: bool;
	let mut v287: R<1>;
	let mut v403: R<1>;
	let mut v404: u32;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: bool;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v772: R<1>;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v450: R<1>;
	let mut v454: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v751: u32;
	let mut v764: R<2>;
	let mut v767: R<2>;
	let mut v768: R<1>;
	let mut v770: bool;
	let mut v773: R<1>;
	let mut v774: u64;
	let mut v836: bool;
	let mut v463: R<1>;
	let mut v464: R<2>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: u32;
	let mut v780: R<1>;
	let mut v794: R<1>;
	let mut v782: u32;
	let mut v787: u32;
	let mut v788: u64;
	let mut v789: R<1>;
	let mut v790: u32;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v839: R<1>;
	let mut v840: R<1>;
	let mut v841: bool;
	let mut v470: R<2>;
	let mut v795: u32;
	let mut v803: u64;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v811: R<1>;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v815: R<1>;
	let mut v817: R<1>;
	let mut v818: R<1>;
	let mut v819: bool;
	let mut v474: R<1>;
	let mut v475: u32;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v540: R<2>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v822: R<1>;
	let mut v846: R<1>;
	let mut v847: R<1>;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v850: R<1>;
	let mut v868: R<1>;
	let mut v869: R<1>;
	let mut v870: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v491: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v500: R<1>;
	let mut v501: R<2>;
	let mut v504: R<2>;
	let mut v505: R<1>;
	let mut v506: u32;
	let mut v508: R<2>;
	let mut v543: R<1>;
	let mut v544: u32;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v825: u32;
	let mut v853: u32;
	let mut v854: R<1>;
	let mut v857: R<1>;
	let mut v858: R<1>;
	let mut v860: R<2>;
	let mut v861: u32;
	let mut v864: u64;
	let mut v865: u32;
	let mut v871: R<1>;
	let mut v872: bool;
	let mut v513: u32;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v560: R<1>;
	let mut v565: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v570: bool;
	let mut v714: R<1>;
	let mut v718: R<1>;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v723: u64;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v731: R<1>;
	let mut v876: R<1>;
	let mut v887: R<1>;
	let mut v888: R<1>;
	let mut v878: u32;
	let mut v879: R<1>;
	let mut v880: R<1>;
	let mut v883: R<1>;
	let mut v885: R<1>;
	let mut v904: R<1>;
	let mut v574: u32;
	let mut v584: R<2>;
	let mut v585: R<1>;
	let mut v732: R<2>;
	let mut v734: u64;
	let mut v735: R<2>;
	let mut v736: R<2>;
	let mut v737: R<1>;
	let mut v738: u32;
	let mut v739: R<1>;
	let mut v890: R<1>;
	let mut v891: bool;
	let mut v743: u32;
	let mut v894: R<1>;
	let mut v593: R<1>;
	let mut v594: R<1>;
	let mut v595: R<1>;
	let mut v599: R<1>;
	let mut v601: R<1>;
	let mut v603: R<1>;
	let mut v604: bool;
	let mut v897: u32;
	let mut v617: R<1>;
	let mut v618: u32;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v634: R<1>;
	let mut v639: R<1>;
	let mut v640: R<2>;
	let mut v641: R<1>;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v649: R<2>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v692: u32;
	let mut v667: R<2>;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v676: R<2>;
	let mut v680: u32;
	let mut v656: u32;
	let mut v613: R<2>;
	let mut v614: R<2>;
	let mut v683: u32;
	let mut v684: u32;
	let mut v687: u64;
	let mut v688: u32;
	let mut v690: u32;
	let mut v703: u32;
	'b5: {
		v14 = R([vdupq_n_u32(u32::MAX); 1]);
		v15 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(3) as u64);
		v19 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v40 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v41 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v42 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v43 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v48 = R([vdupq_n_u32(0); 1]);
		v49 = (cx.tg as u64 + 0);
		v50 = (cx.tg as u64 + 272);
		v51 = 0u32;
		v63 = (((v18.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v65 = (((v18.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v66 = (((v18 as u64)) as *const u32).read_unaligned();
		if ((v42 != 0)) {
			v69 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v73 = (((v42.wrapping_add((((v43 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v69 >= v73)) {
				return;
			} else {
				v78 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v83 = (((v42.wrapping_add((((v43.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v78 >= v83)) {
					return;
				} else {
					v87 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v92 = (((v42.wrapping_add((((v43.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v87 >= v92)) {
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
	v97 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v98 = iota(cx.lid0);
	v99 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v100 = (cx.fp as u64 + 16896);
	v101 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v14, v15, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39, v40, v41);
	v103 = (cx.fp as u64 + 59904);
	{ let f = [(v103 as u64); 16]; core::ptr::copy(f[first(&v14)] as *const u8, (v101 as u64) as *mut u8, 176); }
	{ let f = [(v101 as u64); 16]; core::ptr::copy(f[first(&v14)] as *const u8, (v100 as u64) as *mut u8, 176); }
	v106 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v14, v20, v18, v97);
	if ((v106 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v110 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v14, v20, v18, v106);
			v114 = v16.wrapping_add((((v106.wrapping_mul(v63) as u64)).wrapping_mul(4u64)));
			v117 = v17.wrapping_add(((v106.wrapping_mul(v65) as u64)));
			v123 = ((v106.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v124 = v19.wrapping_add(v123);
			v125 = v20.wrapping_add(v123);
			v126 = v97.wrapping_sub(v110);
			v128 = ceq_r(v98, splat(0u32 as u32));
			v129 = any(&v128);
			if v129 {
				'b17: {
					v131 = v49.wrapping_add(0u64);
					v136 = (((v124.wrapping_add((((0u32.wrapping_add(v66) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v137 = (v126 >= v136);
					if v137 {
						v151 = splat(if v137 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v148 = (((v125.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v149 = (v148 != 0u32);
							if v149 {
								v160 = splat(if v149 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v156 = (((v125.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v158 = bsl_r(v128, splat(if ((v156 != 0u32)) { u32::MAX } else { 0 }), splat(if v149 { u32::MAX } else { 0 }));
								v160 = v158;
								break 'b24;
							}
						}
						v162 = (words1(and_r(v160, splat(1)))[first(&v128)] as i32);
						v164 = bsl_r(v128, splat(if ((v162 != 0)) { u32::MAX } else { 0 }), splat(if v137 { u32::MAX } else { 0 }));
						v151 = v164;
						break 'b17;
					}
				}
				'b26: {
					v152 = (words1(v151)[first(&v128)] != 0);
					if v152 {
						v168 = 1u32;
						break 'b26;
					} else {
						v168 = 0u32;
						break 'b26;
					}
				}
				(((v131 as u64)) as *mut u32).write_unaligned(v168);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v142 = (((v49.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v143 = (v142 != 0u32);
		if v143 {
			return;
		} else {
			v173 = (((v114.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v174 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v14, v100, v173);
			v175 = (cx.fp as u64 + 43008);
			{ let f = [(v100 as u64); 16]; core::ptr::copy(f[first(&v14)] as *const u8, (v175 as u64) as *mut u8, 176); }
			v177 = (((v117 as u64)) as *const u64).read_unaligned();
			v179 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(49664), ..cx }, v14, v175, ((v177 as u32)));
			v181 = (((v114.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v182 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v14, v100, v181);
			v184 = (((v179.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v185 = (v184 as u32);
			v190 = (((v174.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v185)) as u64))) as u64)) as *const u32).read_unaligned();
			(v192, v193, v194, v195, v196) = (0u32, splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), 4294967295u32);
			'l25: loop {
				v198 = ((v192 < v190));
				if v198 {
					'b33: {
						v200 = add_r(splat(v192 as u32), v98);
						v201 = clt_r(v200, splat(v190 as u32));
						v202 = v201;
						v203 = any(&v202);
						if v203 {
							v210 = bsl_r(v202, splat(400u32.wrapping_add(4u32.wrapping_mul(v185.wrapping_add(1u32))) as u32), v193);
							v214 = add_r(v210, mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v200), splat(0u32 as u32))));
							v217 = ld_u32((0u64.wrapping_add((v174 as u64))) as *const u8, ix_on(v202, v214), 1);
							v219 = bsl_r(v202, ceq_r(v217, splat(4294967295u32 as u32)), v201);
							(v222, v223) = (v219, v210);
							break 'b33;
						} else {
							(v222, v223) = (v201, v193);
							break 'b33;
						}
					}
					'b41: {
						v224 = v222;
						v225 = bic_r(v14, v224);
						v227 = bsl_r(v225, splat(4294967295u32 as u32), bsl_r(v224, v200, v194));
						v228 = and_r(v98, splat(15));
						v229 = R(core::array::from_fn(|r| vshlq_u32(v98.0[r], vdupq_n_s32(-4))));
						v230 = v99.checked_div(16u32).unwrap_or(0);
						if ((v230 <= 1u32)) {
							v233 = { let v = words1(v227); let b = bits(&v14); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
							(v240, v241) = (v233, v195);
							break 'b41;
						} else {
							'b48: {
								v235 = { let v = words1(v227); let b = bits(&v14); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
								v237 = ceq_r(v228, splat(0u32 as u32));
								v238 = any(&v237);
								if v238 {
									{ let i = words1(v229); stj_u32(v237, splat(v235 as u32), |j| ((0u64.wrapping_add((v49 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									break 'b48;
								} else {
									break 'b48;
								}
							}
							v251 = fla(cx.fp as u64 + 45056, 4);
							{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 45056)) as *mut u32).add(16 * r), v.0[r]); } }
							(v254, v255, v256) = (v14, v228, v195);
							'l52: loop {
								'b64: {
									v257 = any(&v254);
									if v257 {
										v265 = clt_r(v255, splat(v230 as u32));
										v266 = and_r(v254, v265);
										v267 = any(&v266);
										if v267 {
											v272 = add64(splat64(v49 as u64), mul64(cat_w(v255, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											v273 = ld_u32((0u64.wrapping_add((v49 as u64))) as *const u8, ix_on(v266, v255), 4);
											v274 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45056)) as *const u32).add(16 * r))));
											v276 = clt_r(v273, v274);
											v277 = and_r(v266, v276);
											v278 = bic_r(v266, v276);
											v279 = ld_u32(base_on(&v277, 0u64.wrapping_add((v49 as u64))), ix_on(v277, v255), 4);
											v280 = bsl_r(v277, v279, v256);
											v281 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45056)) as *const u32).add(16 * r))));
											v282 = bsl_r(v278, v281, v280);
											{ let i = words1(iota(0)); stj_u32(v266, v282, |j| (((cx.fp as u64 + 45056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v267 {
												v287 = bsl_r(v266, add_r(v255, splat(16u32 as u32)), v255);
												(v254, v255, v256) = (v266, v287, v282);
												continue 'l52;
											} else {
												v259 = v282;
												break 'b64;
											}
										} else {
											v259 = v256;
											break 'b64;
										}
									} else {
										v259 = v256;
										break 'b64;
									}
								}
								v260 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45056)) as *const u32).add(16 * r))));
								v261 = { let v = words1(v260); let b = bits(&v14); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
								(v240, v241) = (v261, v259);
								break 'b41;
							}
						}
					}
					'b51: {
						if ((v240 < v196)) {
							v292 = v240;
							break 'b51;
						} else {
							v292 = v196;
							break 'b51;
						}
					}
					v293 = v192.wrapping_add(v99);
					(v192, v193, v194, v195, v196) = (v293, v223, v227, v241, v292);
					continue 'l25;
				} else {
					'b36: {
						if ((v196 != 4294967295u32)) {
							v296 = cne_r(v98, splat(0u32 as u32));
							v297 = bic_r(v14, v296);
							v298 = any(&v297);
							if v298 {
								v305 = fla(cx.fp as u64 + 37376, 4);
								{ let i = words1(iota(0)); stj_u32(v297, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 37376)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v307 = fla(cx.fp as u64 + 30720, 200);
								v308 = fla(cx.fp as u64 + 37120, 4);
								v309 = if216cbdc8c591801(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v297, splat64(v100 as u64), v114, v117, splat(v196 as u32), v307, v308);
								v310 = fla(cx.fp as u64 + 37888, 136);
								zro(at((cx.fp as u64 + 37888), iota(0), 136), &v297, 136);
								zro(at((cx.fp as u64 + 37888), iota(0), 136), &v297, 32);
								{ let i = words1(iota(0)); stj_u32(v297, splat(0u32 as u32), |j| (((cx.fp as u64 + 37888)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
								v314 = fla(cx.fp as u64 + 37920, 136);
								zro(at((cx.fp as u64 + 37920), iota(0), 136), &v297, 32);
								{ let i = words1(iota(0)); stj_u32(v297, splat(0u32 as u32), |j| (((cx.fp as u64 + 37920)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
								v317 = fla(cx.fp as u64 + 37952, 136);
								zro(at((cx.fp as u64 + 37952), iota(0), 136), &v297, 64);
								{ let i = words1(iota(0)); stj_u64(v297, splat64(0u64 as u64), |j| (((cx.fp as u64 + 37952)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
								v320 = fla(cx.fp as u64 + 38016, 136);
								{ let i = words1(iota(0)); stj_u8(v297, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 38016)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
								v322 = fla(cx.fp as u64 + 38020, 136);
								{ let i = words1(iota(0)); stj_u32(v297, splat((0i64 as i32) as u32), |j| (((cx.fp as u64 + 38020)).wrapping_add(i[j] as u64 * 136)) as *mut u8); }
								v324 = v174.wrapping_add(328u64);
								v325 = (words1(v309)[first(&v297)] as u32);
								v326 = ic70fc050466de460(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v297, v307, v310, splat(v325 as u32), v305);
								(((v324 as u64)) as *mut u32).write_unaligned((words1(v326)[last(&v297)] as u32));
								v328 = v174.wrapping_add(320u64);
								v329 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37376)) as *const u32).add(16 * r))));
								v330 = (((cx.fp as u64 + 37376).wrapping_add(first(&v297) as u64 * 4)) as *const u32).read_unaligned();
								(((v328 as u64)) as *mut u64).write_unaligned(((v330 as u64)));
								v333 = v174.wrapping_add(332u64);
								v334 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 37120)) as *const u32).add(16 * r))));
								v335 = (((cx.fp as u64 + 37120).wrapping_add(first(&v297) as u64 * 4)) as *const u32).read_unaligned();
								(((v333 as u64)) as *mut u32).write_unaligned(v335);
								v337 = v174.wrapping_add(344u64);
								v338 = fla(cx.fp as u64 + 30888, 200);
								v339 = ld_u64(((cx.fp as u64 + 30888)) as *const u8, iota(0), 200);
								v340 = (((cx.fp as u64 + 30888).wrapping_add(first(&v297) as u64 * 200)) as *const i64).read_unaligned();
								(((v337 as u64)) as *mut i64).write_unaligned(v340);
								(((v125.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(2147483648u32);
								v344 = orr_r(v296, v297);
								(v301, v302) = (v48, v344);
								break 'b36;
							} else {
								(v301, v302) = (v297, v296);
								break 'b36;
							}
						} else {
							(v301, v302) = (v14, v48);
							break 'b36;
						}
					}
					v303 = any(&v301);
					if v303 {
						'b50: {
							if v303 {
								(v349, v350) = (v301, splat(0u32 as u32));
								'l49: loop {
									v351 = fla(cx.fp as u64 + 30720, 32);
									sta_u32(add64(v351, mul64(cat_w(v350, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v349, splat(0u32 as u32));
									v356 = bic_r(v349, v302);
									v357 = any(&v356);
									if v357 {
										v364 = bsl_r(v356, add_r(v350, splat(1u32 as u32)), v350);
										if v357 {
											v367 = (words1(v364)[first(&v356)] as u32);
											if ((v367 < 8u32)) {
												(v349, v350) = (v356, v364);
												continue 'l49;
											} else {
												break 'b50;
											}
										} else {
											break 'b50;
										}
									} else {
										break 'b50;
									}
								}
							} else {
								break 'b50;
							}
						}
						v359 = bic_r(v301, v302);
						(v373, v374, v375, v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390) = (0u32, splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32));
						'l55: loop {
							'b69: {
								v391 = any(&v359);
								if v391 {
									v397 = ((v373 < v190));
									if v397 {
										'b77: {
											v400 = add_r(splat(v373 as u32), v98);
											if v391 {
												(v403, v404, v405, v406, v407, v408, v409, v410, v411, v412, v413, v414, v415, v416, v417, v418, v419, v420) = (v374, 0u32, v375, v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390);
												'l76: loop {
													'b88: {
														v422 = clt_r(v400, splat(v190 as u32));
														v423 = and_r(v359, v422);
														v424 = bic_r(v359, v422);
														v425 = any(&v423);
														if v425 {
															v450 = bsl_r(v423, splat(400u32.wrapping_add(4u32.wrapping_mul(v185.wrapping_add(1u32))) as u32), v403);
															v454 = add_r(v450, mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v400), splat(v404 as u32))));
															v457 = ld_u32((0u64.wrapping_add((v174 as u64))) as *const u8, ix_on(v423, v454), 1);
															v458 = bsl_r(v423, v457, v405);
															(v461, v462) = (v458, v450);
															break 'b88;
														} else {
															(v461, v462) = (v405, v403);
															break 'b88;
														}
													}
													'b110: {
														v463 = bsl_r(v424, splat(0u32 as u32), v461);
														v464 = fla(cx.fp as u64 + 32768, 8);
														v465 = and_r(v98, splat(15));
														v466 = R(core::array::from_fn(|r| vshlq_u32(v98.0[r], vdupq_n_s32(-4))));
														v467 = v99.checked_div(16u32).unwrap_or(0);
														if ((v467 <= 1u32)) {
															'b107: {
																v470 = fla(cx.fp as u64 + 45056, 4);
																{ let i = words1(iota(0)); stj_u32(v359, splat(0u32 as u32), |j| (((cx.fp as u64 + 45056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																if v391 {
																	(v474, v475, v476, v477) = (v463, 1u32, v406, v407);
																	'l106: loop {
																		v478 = { let v = words1(v474); let l = words1(splat(v475 as u32)); let b = bits(&v359); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																		v479 = iota(cx.lid0 % 32);
																		v481 = cge_r(v479, splat(v475 as u32));
																		v482 = and_r(v359, v481);
																		v483 = bic_r(v359, v481);
																		v485 = bsl_r(v483, v474, bsl_r(v482, v478, v476));
																		v486 = bsl_r(v359, v485, v477);
																		v488 = cge_r(v465, splat(v475 as u32));
																		v489 = and_r(v359, v488);
																		v491 = bsl_r(v489, add_r(v474, v486), v474);
																		if v391 {
																			v513 = v475.wrapping_shl(1u32 as u32);
																			if v391 {
																				if ((v513 < 16u32)) {
																					(v474, v475, v476, v477) = (v491, v513, v485, v486);
																					continue 'l106;
																				} else {
																					(v493, v494, v495) = (v491, v485, v486);
																					break 'b107;
																				}
																			} else {
																				(v493, v494, v495) = (v491, v485, v486);
																				break 'b107;
																			}
																		} else {
																			(v493, v494, v495) = (v491, v485, v486);
																			break 'b107;
																		}
																	}
																} else {
																	(v493, v494, v495) = (v463, v406, v407);
																	break 'b107;
																}
															}
															v496 = bsl_r(v359, v493, v408);
															v497 = { let v = words1(v496); let l = words1(splat(15u32 as u32)); let b = bits(&v359); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
															v498 = bsl_r(v359, v497, v409);
															{ let i = words1(iota(0)); stj_u32(v359, v498, |j| (((cx.fp as u64 + 45056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															v500 = bsl_r(v359, v493, v410);
															v501 = fla(cx.fp as u64 + 44800, 8);
															{ let i = words1(iota(0)); stj_u32(v359, sub_r(v500, v463), |j| (((cx.fp as u64 + 44800)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v504 = fla(cx.fp as u64 + 44804, 8);
															v505 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45056)) as *const u32).add(16 * r))));
															v506 = (((cx.fp as u64 + 45056).wrapping_add(first(&v359) as u64 * 4)) as *const u32).read_unaligned();
															{ let i = words1(iota(0)); stj_u32(v359, splat(v506 as u32), |j| (((cx.fp as u64 + 44804)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v508 = fla(cx.fp as u64 + 46080, 8);
															cpy(at((cx.fp as u64 + 46080), iota(0), 8), at((cx.fp as u64 + 44800), iota(0), 8), &v359, 8);
															(v521, v522, v523, v524, v525, v526, v527, v528, v529, v530, v531, v532, v533, v534) = (v494, v495, v496, v498, v500, v411, v412, v413, v414, v415, v416, v417, v418, v419);
															break 'b110;
														} else {
															if v391 {
																'b118: {
																	v540 = fla(cx.fp as u64 + 45056, 4);
																	if v391 {
																		(v543, v544, v545, v546) = (v463, 1u32, v411, v412);
																		'l117: loop {
																			v547 = { let v = words1(v543); let l = words1(splat(v544 as u32)); let b = bits(&v359); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																			v548 = iota(cx.lid0 % 32);
																			v550 = cge_r(v548, splat(v544 as u32));
																			v551 = and_r(v359, v550);
																			v552 = bic_r(v359, v550);
																			v554 = bsl_r(v552, v543, bsl_r(v551, v547, v545));
																			v555 = bsl_r(v359, v554, v546);
																			v557 = cge_r(v465, splat(v544 as u32));
																			v558 = and_r(v359, v557);
																			v560 = bsl_r(v558, add_r(v543, v555), v543);
																			if v391 {
																				v574 = v544.wrapping_shl(1u32 as u32);
																				if v391 {
																					if ((v574 < 16u32)) {
																						(v543, v544, v545, v546) = (v560, v574, v554, v555);
																						continue 'l117;
																					} else {
																						(v562, v563, v564) = (v560, v554, v555);
																						break 'b118;
																					}
																				} else {
																					(v562, v563, v564) = (v560, v554, v555);
																					break 'b118;
																				}
																			} else {
																				(v562, v563, v564) = (v560, v554, v555);
																				break 'b118;
																			}
																		}
																	} else {
																		(v562, v563, v564) = (v463, v411, v412);
																		break 'b118;
																	}
																}
																'b139: {
																	v565 = bsl_r(v359, v562, v413);
																	{ let i = words1(iota(0)); stj_u32(v359, v565, |j| (((cx.fp as u64 + 45056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	v568 = ceq_r(v465, splat(15u32 as u32));
																	v569 = and_r(v359, v568);
																	v570 = any(&v569);
																	if v570 {
																		v584 = add64(splat64(v49 as u64), mul64(cat_w(v466, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																		v585 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45056)) as *const u32).add(16 * r))));
																		{ let i = words1(v466); stj_u32(v569, v585, |j| ((0u64.wrapping_add((v49 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																		break 'b139;
																	} else {
																		break 'b139;
																	}
																}
																'b167: {
																	if ((v467 <= 16u32)) {
																		'b161: {
																			v593 = clt_r(v465, splat(v467 as u32));
																			v594 = and_r(v359, v593);
																			v595 = bic_r(v359, v593);
																			v599 = ld_u32(base_on(&v594, 0u64.wrapping_add((v49 as u64))), ix_on(v594, v465), 4);
																			v601 = bsl_r(v595, splat(0u32 as u32), bsl_r(v594, v599, v414));
																			if v391 {
																				(v617, v618, v619, v620) = (v601, 1u32, v415, v416);
																				'l160: loop {
																					v621 = { let v = words1(v617); let l = words1(splat(v618 as u32)); let b = bits(&v359); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																					v622 = iota(cx.lid0 % 32);
																					v624 = cge_r(v622, splat(v618 as u32));
																					v625 = and_r(v359, v624);
																					v626 = bic_r(v359, v624);
																					v628 = bsl_r(v626, v617, bsl_r(v625, v621, v619));
																					v629 = bsl_r(v359, v628, v620);
																					v631 = cge_r(v465, splat(v618 as u32));
																					v632 = and_r(v359, v631);
																					v634 = bsl_r(v632, add_r(v617, v629), v617);
																					if v391 {
																						v656 = v618.wrapping_shl(1u32 as u32);
																						if v391 {
																							if ((v656 < 16u32)) {
																								(v617, v618, v619, v620) = (v634, v656, v628, v629);
																								continue 'l160;
																							} else {
																								(v636, v637, v638) = (v634, v628, v629);
																								break 'b161;
																							}
																						} else {
																							(v636, v637, v638) = (v634, v628, v629);
																							break 'b161;
																						}
																					} else {
																						(v636, v637, v638) = (v634, v628, v629);
																						break 'b161;
																					}
																				}
																			} else {
																				(v636, v637, v638) = (v601, v415, v416);
																				break 'b161;
																			}
																		}
																		v639 = bsl_r(v359, v636, v417);
																		v640 = fla(cx.fp as u64 + 44800, 8);
																		v641 = sub_r(v639, v601);
																		v643 = { let v = words1(v641); let l = words1(and_r(v466, splat(15u32 as u32))); let b = bits(&v359); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																		v644 = bsl_r(v359, v643, v418);
																		v645 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45056)) as *const u32).add(16 * r))));
																		{ let i = words1(iota(0)); stj_u32(v359, sub_r(add_r(v644, v645), v463), |j| (((cx.fp as u64 + 44800)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																		v649 = fla(cx.fp as u64 + 44804, 8);
																		v650 = { let v = words1(v639); let l = words1(splat(15u32 as u32)); let b = bits(&v359); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																		v651 = bsl_r(v359, v650, v419);
																		{ let i = words1(iota(0)); stj_u32(v359, v651, |j| (((cx.fp as u64 + 44804)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																		(v606, v607, v608, v609, v610, v611) = (v601, v637, v638, v639, v644, v651);
																		break 'b167;
																	} else {
																		'b164: {
																			v603 = and_r(v359, v128);
																			v604 = any(&v603);
																			if v604 {
																				'b170: {
																					if v604 {
																						if ((0u32 < v467)) {
																							(v683, v684) = (0u32, 0u32);
																							'l173: loop {
																								v687 = v49.wrapping_add((((v683 as u64)).wrapping_mul(4u64)));
																								v688 = (((v687 as u64)) as *const u32).read_unaligned();
																								(((v687 as u64)) as *mut u32).write_unaligned(v684);
																								v690 = v684.wrapping_add(v688);
																								if v604 {
																									v703 = v683.wrapping_add(1u32);
																									if v604 {
																										if ((v703 < v467)) {
																											(v683, v684) = (v703, v690);
																											continue 'l173;
																										} else {
																											v692 = v690;
																											break 'b170;
																										}
																									} else {
																										v692 = v690;
																										break 'b170;
																									}
																								} else {
																									v692 = v690;
																									break 'b170;
																								}
																							}
																						} else {
																							v692 = 0u32;
																							break 'b170;
																						}
																					} else {
																						v692 = 0u32;
																						break 'b170;
																					}
																				}
																				(((v49.wrapping_add((((v467 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v692);
																				break 'b164;
																			} else {
																				break 'b164;
																			}
																		}
																		v667 = fla(cx.fp as u64 + 44800, 8);
																		v671 = ld_u32((0u64.wrapping_add((v49 as u64))) as *const u8, ix_on(v359, v466), 4);
																		v672 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 45056)) as *const u32).add(16 * r))));
																		{ let i = words1(iota(0)); stj_u32(v359, sub_r(add_r(v671, v672), v463), |j| (((cx.fp as u64 + 44800)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																		v676 = fla(cx.fp as u64 + 44804, 8);
																		v680 = (((v49.wrapping_add((((v467 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																		{ let i = words1(iota(0)); stj_u32(v359, splat(v680 as u32), |j| (((cx.fp as u64 + 44804)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																		(v606, v607, v608, v609, v610, v611) = (v414, v415, v416, v417, v418, v419);
																		break 'b167;
																	}
																}
																v613 = fla(cx.fp as u64 + 44800, 8);
																v614 = fla(cx.fp as u64 + 46080, 8);
																cpy(at((cx.fp as u64 + 46080), iota(0), 8), at((cx.fp as u64 + 44800), iota(0), 8), &v359, 8);
																(v521, v522, v523, v524, v525, v526, v527, v528, v529, v530, v531, v532, v533, v534) = (v406, v407, v408, v409, v410, v563, v564, v565, v606, v607, v608, v609, v610, v611);
																break 'b110;
															} else {
																(v521, v522, v523, v524, v525, v526, v527, v528, v529, v530, v531, v532, v533, v534) = (v406, v407, v408, v409, v410, v411, v412, v413, v414, v415, v416, v417, v418, v419);
																break 'b110;
															}
														}
													}
													'b133: {
														v535 = fla(cx.fp as u64 + 46080, 8);
														v536 = fla(cx.fp as u64 + 33024, 8);
														cpy(at((cx.fp as u64 + 33024), iota(0), 8), at((cx.fp as u64 + 46080), iota(0), 8), &v359, 8);
														cpy(at((cx.fp as u64 + 32768), iota(0), 8), at((cx.fp as u64 + 33024), iota(0), 8), &v359, 8);
														if v425 {
															v714 = bsl_r(v423, splat(400u32.wrapping_add(4u32.wrapping_mul(v185.wrapping_add(1u32))) as u32), v420);
															v718 = add_r(v714, mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v400), splat(v404 as u32))));
															v720 = add64(splat64(v174 as u64), cat_w(v718, R([vdupq_n_u32(0); 1])));
															v721 = fla(cx.fp as u64 + 30720, 32);
															v723 = ((v404 as u64)).wrapping_mul(4u64);
															v725 = ld_u32(((cx.fp as u64 + 30720).wrapping_add((v723 as u64))) as *const u8, iota(0), 32);
															v726 = ld_u32(((cx.fp as u64 + 32768)) as *const u8, iota(0), 8);
															{ let i = words1(v718); stj_u32(v423, add_r(v725, v726), |j| ((0u64.wrapping_add((v174 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v731 = v714;
															break 'b133;
														} else {
															v731 = v420;
															break 'b133;
														}
													}
													v732 = fla(cx.fp as u64 + 30720, 32);
													v734 = ((v404 as u64)).wrapping_mul(4u64);
													v735 = add64(v732, splat64(v734 as u64));
													v736 = fla(cx.fp as u64 + 32772, 8);
													v737 = ld_u32(((cx.fp as u64 + 32772)) as *const u8, iota(0), 8);
													v738 = (((cx.fp as u64 + 32772).wrapping_add(first(&v359) as u64 * 8)) as *const u32).read_unaligned();
													v739 = ld_u32(((cx.fp as u64 + 30720).wrapping_add((v734 as u64))) as *const u8, iota(0), 32);
													{ let i = words1(iota(0)); stj_u32(v359, add_r(v739, splat(v738 as u32)), |j| (((cx.fp as u64 + 30720).wrapping_add((v734 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
													if v391 {
														v743 = v404.wrapping_add(1u32);
														if v391 {
															if ((v743 < 8u32)) {
																(v403, v404, v405, v406, v407, v408, v409, v410, v411, v412, v413, v414, v415, v416, v417, v418, v419, v420) = (v462, v743, v463, v521, v522, v523, v524, v525, v526, v527, v528, v529, v530, v531, v532, v533, v534, v731);
																continue 'l76;
															} else {
																(v427, v428, v429, v430, v431, v432, v433, v434, v435, v436, v437, v438, v439, v440, v441, v442, v443) = (v462, v463, v521, v522, v523, v524, v525, v526, v527, v528, v529, v530, v531, v532, v533, v534, v731);
																break 'b77;
															}
														} else {
															(v427, v428, v429, v430, v431, v432, v433, v434, v435, v436, v437, v438, v439, v440, v441, v442, v443) = (v462, v463, v521, v522, v523, v524, v525, v526, v527, v528, v529, v530, v531, v532, v533, v534, v731);
															break 'b77;
														}
													} else {
														(v427, v428, v429, v430, v431, v432, v433, v434, v435, v436, v437, v438, v439, v440, v441, v442, v443) = (v462, v463, v521, v522, v523, v524, v525, v526, v527, v528, v529, v530, v531, v532, v533, v534, v731);
														break 'b77;
													}
												}
											} else {
												(v427, v428, v429, v430, v431, v432, v433, v434, v435, v436, v437, v438, v439, v440, v441, v442, v443) = (v374, v375, v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390);
												break 'b77;
											}
										}
										if v391 {
											v751 = v373.wrapping_add(v99);
											(v373, v374, v375, v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390) = (v751, v427, v428, v429, v430, v431, v432, v433, v434, v435, v436, v437, v438, v439, v440, v441, v442, v443);
											continue 'l55;
										} else {
											break 'b69;
										}
									} else {
										break 'b69;
									}
								} else {
									break 'b69;
								}
							}
							'b80: {
								v393 = and_r(v359, v128);
								v394 = any(&v393);
								if v394 {
									'b86: {
										if v394 {
											(v758, v759, v760, v761, v762, v763) = (v393, splat(0u32 as u32), splat(v51 as u32), splat(v51 as u32), splat(v51 as u32), splat(0u32 as u32));
											'l85: loop {
												'b95: {
													v764 = fla(cx.fp as u64 + 30720, 32);
													v767 = add64(v764, mul64(cat_w(v759, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v768 = lda_u32(v767, v758);
													v770 = (words1(ceq_r(v768, splat(0u32 as u32)))[first(&v758)] != 0);
													if v770 {
														v780 = bsl_r(v758, splat(0u32 as u32), v760);
														v794 = v780;
														break 'b95;
													} else {
														v782 = (words1(v759)[first(&v758)] as u32);
														v787 = (((base_on(&v758, (v114.wrapping_add((((4u32.wrapping_add(v782) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
														v788 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v758, v100, v787);
														v789 = lda_u32(v767, v758);
														v790 = (words1(v789)[first(&v758)] as u32);
														v791 = i1efeef4987e0a7c6(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v758, splat64(v788 as u64), v790);
														v792 = bsl_r(v758, v791, v760);
														v794 = v792;
														break 'b95;
													}
												}
												v795 = (words1(v759)[first(&v758)] as u32);
												if any(&v758) { (((v50.wrapping_add((((v795 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned((words1(v794)[last(&v758)] as u32)); }
												v803 = v174.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v795)) as u64)));
												v805 = ceq_r(v794, splat(4294967295u32 as u32));
												v806 = and_r(v758, v805);
												v807 = bic_r(v758, v805);
												v808 = bsl_r(v806, splat(4294967295u32 as u32), v761);
												v809 = lda_u32(v767, v807);
												v811 = bsl_r(v807, add_r(v794, v809), v808);
												if any(&v758) { (((v803 as u64)) as *mut u32).write_unaligned((words1(v811)[last(&v758)] as u32)); }
												v813 = bsl_r(v806, splat(0u32 as u32), v762);
												v814 = lda_u32(v767, v807);
												v815 = bsl_r(v807, v814, v813);
												v817 = bsl_r(v758, add_r(v763, v815), v763);
												v818 = bic_r(v758, v302);
												v819 = any(&v818);
												if v819 {
													v822 = bsl_r(v818, add_r(v759, splat(1u32 as u32)), v759);
													if v819 {
														v825 = (words1(v822)[first(&v818)] as u32);
														if ((v825 < 8u32)) {
															(v758, v759, v760, v761, v762, v763) = (v818, v822, v794, v811, v815, v817);
															continue 'l85;
														} else {
															v772 = v817;
															break 'b86;
														}
													} else {
														v772 = v817;
														break 'b86;
													}
												} else {
													v772 = v817;
													break 'b86;
												}
											}
										} else {
											v772 = splat(0u32 as u32);
											break 'b86;
										}
									}
									v773 = bic_r(v393, v302);
									v774 = v174.wrapping_add(336u64);
									if any(&v773) { (((v774 as u64)) as *mut u64).write_unaligned((l64(cat_w(v772, R([vdupq_n_u32(0); 1])))[last(&v773)] as u64)); }
									break 'b80;
								} else {
									break 'b80;
								}
							}
							(v831, v832, v833, v834, v835) = (v359, v98, splat(v51 as u32), splat(v51 as u32), splat(v51 as u32));
							'l87: loop {
								v836 = any(&v831);
								if v836 {
									v839 = clt_r(v832, splat(v190 as u32));
									v840 = and_r(v831, v839);
									v841 = any(&v840);
									if v841 {
										'b114: {
											if v841 {
												(v846, v847, v848, v849, v850) = (v840, v833, splat(0u32 as u32), v834, v835);
												'l113: loop {
													'b134: {
														v853 = 400u32.wrapping_add(4u32.wrapping_mul(v185.wrapping_add(1u32)));
														v854 = bsl_r(v846, splat(v853 as u32), v847);
														v857 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v832), v848));
														v858 = add_r(v854, v857);
														v860 = add64(splat64(v174 as u64), cat_w(v858, R([vdupq_n_u32(0); 1])));
														v861 = (words1(v848)[first(&v846)] as u32);
														v864 = v50.wrapping_add((((v861 as u64)).wrapping_mul(4u64)));
														v865 = (((base_on(&v846, (v864 as u64)) as u64)) as *const u32).read_unaligned();
														if ((v865 == 4294967295u32)) {
															v876 = bsl_r(v846, splat(4294967295u32 as u32), v849);
															(v887, v888) = (v876, v850);
															break 'b134;
														} else {
															v878 = (((base_on(&v846, (v864 as u64)) as u64)) as *const u32).read_unaligned();
															v879 = bsl_r(v846, splat(v853 as u32), v850);
															v880 = add_r(v879, v857);
															v883 = ld_u32(base_on(&v846, 0u64.wrapping_add((v174 as u64))), ix_on(v846, v880), 1);
															v885 = bsl_r(v846, add_r(splat(v878 as u32), v883), v849);
															(v887, v888) = (v885, v879);
															break 'b134;
														}
													}
													{ let i = words1(v858); stj_u32(v846, v887, |j| ((0u64.wrapping_add((v174 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v890 = bic_r(v846, v302);
													v891 = any(&v890);
													if v891 {
														v894 = bsl_r(v890, add_r(v848, splat(1u32 as u32)), v848);
														if v891 {
															v897 = (words1(v894)[first(&v890)] as u32);
															if ((v897 < 8u32)) {
																(v846, v847, v848, v849, v850) = (v890, v854, v894, v887, v888);
																continue 'l113;
															} else {
																(v868, v869, v870) = (v854, v887, v888);
																break 'b114;
															}
														} else {
															(v868, v869, v870) = (v854, v887, v888);
															break 'b114;
														}
													} else {
														(v868, v869, v870) = (v854, v887, v888);
														break 'b114;
													}
												}
											} else {
												(v868, v869, v870) = (v833, v834, v835);
												break 'b114;
											}
										}
										v871 = bic_r(v840, v302);
										v872 = any(&v871);
										if v872 {
											v904 = bsl_r(v871, add_r(v832, splat(v99 as u32)), v832);
											(v831, v832, v833, v834, v835) = (v871, v904, v868, v869, v870);
											continue 'l87;
										} else {
											return;
										}
									} else {
										return;
									}
								} else {
									return;
								}
							}
						}
					} else {
						return;
					}
				}
			}
		}
	}
}

/// `state_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieefa27d5ebd14d36(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v20: R<1>;
	'b3: {
		v0 = k;
		v7 = ceq_r(a1, splat(4294967295u32 as u32));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = fla(cx.fp as u64 + 5888, 80);
			i49ce6bbdf664cac9(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v8, a0, a1);
			v13 = fla(cx.fp as u64 + 17920, 80);
			cpy(at((cx.fp as u64 + 5888), iota(0), 80), at((cx.fp as u64 + 17920), iota(0), 80), &v8, 80);
			v16 = ld_u32(((cx.fp as u64 + 5888).wrapping_add(48u64)) as *const u8, iota(0), 80);
			v17 = bsl_r(v8, v16, splat(0u32 as u32));
			v20 = v17;
			break 'b3;
		} else {
			v20 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v20;
}

/// `clif_f17_group`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ief709f31211f362a(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<2> {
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
		v13 = (l64(a0)[first(&v2)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = (l64(a1)[first(&v2)] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v2)] as u64);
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

/// `span_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ief814ff520c789c3(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: u32) {
	let mut v0: R<1>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v23: i64;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	'b3: {
		v0 = k;
		v13 = cat_w(and_r(a1, splat(((!a4.wrapping_sub(1u32))) as u32)), R([vdupq_n_u32(0); 1]));
		v15 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 1])));
		v17 = ceq_r(a3, splat(0u32 as u32));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v22 = sub64(cat_w(a2, R([vdupq_n_u32(0); 1])), v13);
			v23 = (a4 as i64);
			v26 = bsl_r(v18, (lo::<1, 2>(bsl_w(v18, { let w0 = l64(v22); let w1 = l64(splat64(v23 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), splat((0i64 as i32) as u32));
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat((0i64 as i32) as u32);
			break 'b3;
		}
	}
	{ let i = words1(a1); stj_u32(v0, v29, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v31 = add_r(a1, splat(4u32 as u32));
	{ let i = words1(v31); stj_u32(v0, a3, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `order_open_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iefa0f6caf2ac789a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v49: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v84: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: u64;
	let mut v132: u64;
	let mut v134: R<2>;
	let mut v138: R<1>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<1>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v145: R<1>;
	let mut v146: u64;
	let mut v147: u32;
	let mut v149: R<2>;
	let mut v150: u64;
	let mut v151: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v160: u64;
	let mut v162: R<2>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v168: R<2>;
	let mut v169: R<1>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<1>;
	let mut v184: u32;
	let mut v185: R<1>;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v194: u64;
	let mut v196: R<1>;
	let mut v200: R<1>;
	let mut v203: R<2>;
	let mut v204: R<1>;
	let mut v206: R<1>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<1>;
	let mut v213: R<2>;
	let mut v214: R<1>;
	let mut v225: u32;
	v5 = k;
	v49 = (l64(a3)[first(&v5)] as u64);
	v51 = eq64(a3, splat64(v49 as u64));
	v52 = bic_r(v5, v51);
	v53 = any(&v52);
	if v53 {
		v55 = (cx.fp as u64 + 7936);
		v56 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v58 = (cx.fp as u64 + 51712);
		{ let f = [(v58 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v56 as u64) as *mut u8, 176); }
		{ let f = [(v56 as u64); 16]; core::ptr::copy(f[first(&v5)] as *const u8, (v55 as u64) as *mut u8, 176); }
		v61 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v5, a5, a3, a27);
		v63 = ceq_r(v61, splat(4294967295u32 as u32));
		v64 = and_r(v5, v63);
		v65 = bic_r(v5, v64);
		v66 = any(&v65);
		if v66 {
			'b7: {
				v70 = (words1(v61)[first(&v65)] as u32);
				v71 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v65, a5, a3, v70);
				v73 = lda_u32(add64(a3, splat64(12u64 as u64)), v65);
				v78 = bsl_w(v65, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v61, v73), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v80 = lda_u32(add64(a3, splat64(16u64 as u64)), v65);
				v84 = bsl_w(v65, add64(splat64(a2 as u64), cat_w(mul_r(v61, v80), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v90 = mul64(cat_w(mul_r(v61, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v92 = bsl_w(v65, add64(splat64(a4 as u64), v90), splat64(a4 as u64));
				v94 = bsl_w(v65, add64(splat64(a5 as u64), v90), splat64(a5 as u64));
				v97 = add_r(mul_r(sub_r(splat(a27 as u32), v71), splat(16u32 as u32)), a28);
				v98 = lda_u32(a3, v65);
				v103 = lda_u32(add64(v92, mul64(cat_w(add_r(splat(0u32 as u32), v98), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v65);
				v104 = cge_r(v97, v103);
				v105 = v104;
				v106 = bic_r(v65, v105);
				v107 = any(&v106);
				if v107 {
					v111 = lda_u32(add64(v94, splat64(360u64 as u64)), v106);
					v112 = cne_r(v111, splat(0u32 as u32));
					v113 = v112;
					v114 = bic_r(v106, v113);
					v116 = lda_u32(add64(v94, splat64(364u64 as u64)), v114);
					v119 = bsl_r(v106, orr_r(v112, cne_r(v116, splat(0u32 as u32))), v104);
					v122 = v119;
					break 'b7;
				} else {
					v122 = v104;
					break 'b7;
				}
			}
			v123 = v122;
			v124 = and_r(v65, v123);
			v125 = orr_r(v64, v124);
			v126 = bic_r(v65, v125);
			v127 = any(&v126);
			if v127 {
				v129 = fla(cx.fp as u64 + 19968, 144);
				v130 = fla(cx.fp as u64 + 24576, 144);
				v131 = (l64(v78)[first(&v126)] as u64);
				v132 = (l64(v84)[first(&v126)] as u64);
				i7fcdb18a2f8fe4bb(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v126, v55, v131, v132);
				v134 = fla(cx.fp as u64 + 49152, 144);
				cpy(at((cx.fp as u64 + 24576), iota(0), 144), at((cx.fp as u64 + 49152), iota(0), 144), &v126, 144);
				cpy(at((cx.fp as u64 + 19968), iota(0), 144), at((cx.fp as u64 + 24576), iota(0), 144), &v126, 144);
				v138 = lda_u32(add64(v78, splat64(4u64 as u64)), v126);
				v139 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v126, v55, v138);
				v140 = fla(cx.fp as u64 + 20100, 144);
				v141 = ld_u32(((cx.fp as u64 + 20100)) as *const u8, iota(0), 144);
				v142 = fla(cx.fp as u64 + 20076, 144);
				v143 = ld_u32(((cx.fp as u64 + 20076)) as *const u8, iota(0), 144);
				v145 = add_r(v141, mul_r(splat(4u32 as u32), v143));
				v146 = (l64(v139)[first(&v126)] as u64);
				v147 = i1ad8c7c19faa572f(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v126, v146);
				v149 = cat_w(add_r(v145, splat(v147 as u32)), R([vdupq_n_u32(0); 1]));
				v150 = (l64(v94)[first(&v126)] as u64);
				v151 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v126, v150, 1u32, v149);
				v153 = ceq_r(v151, R([vdupq_n_u32(0); 1]));
				v154 = and_r(v126, v153);
				v155 = orr_r(v125, v154);
				v156 = bic_r(v126, v155);
				v157 = any(&v156);
				if v157 {
					'b15: {
						v160 = (l64(v139)[first(&v156)] as u64);
						iafb448053266864c(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v156, v160);
						v162 = fla(cx.fp as u64 + 29440, 144);
						v163 = (l64(v78)[first(&v156)] as u64);
						v164 = (l64(v84)[first(&v156)] as u64);
						i7fcdb18a2f8fe4bb(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v156, v55, v163, v164);
						cpy(at((cx.fp as u64 + 29440), iota(0), 144), at((cx.fp as u64 + 49152), iota(0), 144), &v156, 144);
						cpy(at((cx.fp as u64 + 19968), iota(0), 144), at((cx.fp as u64 + 29440), iota(0), 144), &v156, 144);
						v168 = fla(cx.fp as u64 + 20084, 144);
						v169 = ld_u32(((cx.fp as u64 + 20084)) as *const u8, iota(0), 144);
						v171 = add64(v139, cat_w(v169, R([vdupq_n_u32(0); 1])));
						v172 = fla(cx.fp as u64 + 20072, 144);
						v173 = ld_u32(((cx.fp as u64 + 20072)) as *const u8, iota(0), 144);
						sta_u32(v171, v156, v173);
						v175 = ld_u32(((cx.fp as u64 + 20084)) as *const u8, iota(0), 144);
						v178 = add64(v139, cat_w(add_r(v175, splat(4u32 as u32)), R([vdupq_n_u32(0); 1])));
						v179 = fla(cx.fp as u64 + 20064, 144);
						v180 = ld_u32(((cx.fp as u64 + 20064)) as *const u8, iota(0), 144);
						sta_u32(v178, v156, v180);
						if v157 {
							v184 = 0u32;
							'l14: loop {
								v185 = ld_u32(((cx.fp as u64 + 20084)) as *const u8, iota(0), 144);
								v188 = add64(add64(v139, cat_w(v185, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
								v191 = add64(v188, splat64(((2u32.wrapping_mul(v184) as u64)) as u64));
								v192 = add64(v129, splat64(80u64 as u64));
								v194 = ((v184 as u64)).wrapping_mul(4u64);
								v196 = ld_u32(((cx.fp as u64 + 19968).wrapping_add(80u64).wrapping_add((v194 as u64))) as *const u8, iota(0), 144);
								sta_u16(v191, v156, and_r(v196, splat(0xffff)));
								if v157 {
									v225 = v184.wrapping_add(1u32);
									if v157 {
										if ((v225 < 4u32)) {
											v184 = v225;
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
					v200 = ld_u32(((cx.fp as u64 + 20084)) as *const u8, iota(0), 144);
					v203 = add64(v139, cat_w(add_r(v200, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
					v204 = ld_u32(((cx.fp as u64 + 20076)) as *const u8, iota(0), 144);
					sta_u32(v203, v156, v204);
					v206 = ld_u32(((cx.fp as u64 + 20084)) as *const u8, iota(0), 144);
					v209 = add64(v139, cat_w(add_r(v206, splat(28u32 as u32)), R([vdupq_n_u32(0); 1])));
					v210 = fla(cx.fp as u64 + 20080, 144);
					v211 = ld_u32(((cx.fp as u64 + 20080)) as *const u8, iota(0), 144);
					sta_u32(v209, v156, v211);
					v213 = fla(cx.fp as u64 + 20096, 144);
					v214 = ld_u32(((cx.fp as u64 + 20096)) as *const u8, iota(0), 144);
					sta_u32(add64(v139, cat_w(v214, R([vdupq_n_u32(0); 1]))), v156, splat(64u32 as u32));
					sta_u32(add64(v139, cat_w(add_r(v214, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v156, splat(0u32 as u32));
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
		ic5fb3eab8626de94(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, a0, a1, a2, v49, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `probe_val`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieff710029ae68919(cx: Cx, k: R<1>, a0: u64, a1: u32) -> i64 {
	let mut v2: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v28: i64;
	let mut v30: i64;
	let mut v33: i64;
	let mut v36: i64;
	'b5: {
		v2 = k;
		v12 = a0.wrapping_add(176u64);
		v13 = (((v12 as u64)) as *const u64).read_unaligned();
		if ((v13 == 0u64)) {
			if ((a1 == 0u32)) {
				v33 = (((a0.wrapping_add(264u64) as u64)) as *const i64).read_unaligned();
				v30 = v33;
				break 'b5;
			} else {
				v36 = (((a0.wrapping_add(272u64) as u64)) as *const i64).read_unaligned();
				v30 = v36;
				break 'b5;
			}
		} else {
			v18 = (((v12 as u64)) as *const u64).read_unaligned();
			v20 = (((a0.wrapping_add(296u64) as u64)) as *const u32).read_unaligned();
			v22 = (((a0.wrapping_add(288u64) as u64)) as *const u64).read_unaligned();
			v28 = i94bf8b222039f229(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v2, v18, v20, ((((v22.wrapping_shr(((4u32.wrapping_mul(a1) as u64)) as u32) as u32)) & 15u32)));
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `state_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if023bc39bddafa91(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	v0 = k;
	v5 = i3588ee9807965aab(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
	v6 = fla(cx.fp as u64 + 6400, 80);
	i49ce6bbdf664cac9(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v5);
	v8 = fla(cx.fp as u64 + 18432, 80);
	cpy(at((cx.fp as u64 + 6400), iota(0), 80), at((cx.fp as u64 + 18432), iota(0), 80), &v0, 80);
	v10 = i06be970aa5c4b566(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, v6, splat(a2 as u32), a3);
	return v10;
}

/// `anti_rows_clear_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if04958a2ba4ba7b3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v103: R<1>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<2>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<1>;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v6, v58);
		v60 = bic_r(v6, v59);
		v61 = any(&v60);
		if v61 {
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v68, 176);
					v74 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(v74, v77, splat(0u32 as u32));
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v88 = any(&v84);
					if v88 {
						v93 = lda_u32(add64(a3, splat64(8u64 as u64)), v84);
						v95 = clt_r(v85, v93);
						v96 = and_r(v84, v95);
						v97 = any(&v96);
						if v97 {
							'b17: {
								v103 = mul_r(v85, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v96);
								v114 = cne_r(v113, splat(0u32 as u32));
								v115 = v114;
								v116 = and_r(v96, v115);
								v117 = any(&v116);
								if v117 {
									v121 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v116, v103), 4);
									v122 = cne_r(v121, splat(0u32 as u32));
									v123 = v122;
									v124 = bic_r(v116, v123);
									v126 = ld_u32(base_on(&v124, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v124, v103), 4);
									v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v86);
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 1])), v114);
									(v134, v135) = (v131, v129);
									break 'b17;
								} else {
									(v134, v135) = (v114, v86);
									break 'b17;
								}
							}
							'b20: {
								v136 = v134;
								v137 = and_r(v96, v136);
								v138 = any(&v137);
								if v138 {
									v140 = lda_u32(a3, v137);
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v145 = lda_u32(v144, v137);
									sta_u32(v144, v137, add_r(v145, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v150 = bic_r(v96, v136);
								if v138 {
									v153 = lda_u32(add64(a3, splat64(12u64 as u64)), v137);
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 1])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = id84c601eb9a688f4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
									v168 = bsl_r(v137, v167, v87);
									v171 = v168;
									break 'b23;
								} else {
									v171 = v87;
									break 'b23;
								}
							}
							v172 = bsl_r(v150, splat(0u32 as u32), v171);
							v173 = (l64(v106)[first(&v96)] as u64);
							v174 = (words1(v172)[first(&v96)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
							v176 = bic_r(v96, v59);
							v177 = any(&v176);
							if v177 {
								v180 = bsl_r(v176, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v176, v180, v135, v172);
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
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i1357927324a321c4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `layer_part`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if04cad934be4a327(cx: Cx, k: R<1>, a0: u64, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: i64;
	let mut v11: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v47: R<2>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	v1 = k;
	v8 = 0i64;
	v11 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
	v13 = (((v11.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v14 = ia474086ddcad27ba(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v11);
	(v16, v17, v18, v19) = (v1, splat(v13 as u32), splat(v14 as u32), splat64(v8 as u64));
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v28 = clt_r(v17, v18);
				v29 = and_r(v16, v28);
				v30 = any(&v29);
				if v30 {
					v34 = R(core::array::from_fn(|r| vshlq_u32(add_r(v17, v18).0[r], vdupq_n_s32(-1))));
					v35 = ib4d5cdf535c2f234(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v29, v11, 0u32, v34, 0u32, 0u64);
					v37 = bsl_w(v29, v35, v19);
					v39 = lt64s(v37, a1);
					v40 = and_r(v29, v39);
					v41 = bic_r(v29, v39);
					v43 = bsl_r(v40, add_r(v34, splat(1u32 as u32)), v17);
					v44 = bsl_r(v41, v34, v18);
					(v16, v17, v18, v19) = (v29, v43, v44, v37);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v22 = clt_r(v17, splat(v14 as u32));
			v23 = v22;
			v24 = and_r(v1, v23);
			v25 = any(&v24);
			if v25 {
				v47 = ib4d5cdf535c2f234(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v24, v11, 0u32, v17, 0u32, 0u64);
				v50 = bsl_r(v24, eq64(v47, a1), v22);
				v53 = v50;
				break 'b9;
			} else {
				v53 = v22;
				break 'b9;
			}
		}
		v54 = v53;
		v55 = bic_r(v1, v54);
		return bsl_r(v55, splat(4294967295u32 as u32), v17);
	}
}

/// `runs_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if04dad1af271f43a(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v13: u64;
	let mut v17: u8;
	let mut v21: R<1>;
	let mut v26: R<2>;
	let mut v36: R<2>;
	let mut v28: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
		if ((((v17 as u32)) != 0u32)) {
			v21 = mul_r(splat(8u32 as u32), a1);
			v26 = ld_u64((0u64.wrapping_add((v13 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v21), 1);
			v36 = v26;
			break 'b3;
		} else {
			v28 = mul_r(splat(4u32 as u32), a1);
			v33 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v28), 1);
			v34 = sx64(v33);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}


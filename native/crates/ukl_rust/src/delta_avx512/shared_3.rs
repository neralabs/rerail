//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `enc_raw`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i07abb756532734e6(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<2> {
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
			v33 = i030cb1e367a80c47(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v25, a0, v30, v32);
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
					v74 = i030cb1e367a80c47(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v44, a0, v69, v73);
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

/// `clif_f16_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i082d4a522d4c6917(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v9: u32;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: u32;
	let mut v20: u32;
	let mut v21: u64;
	let mut v23: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v34: u32;
	'b3: {
		v0 = k;
		v9 = i15f836eccb39a3f1(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v0, a0, a1, a2, a3);
		v13 = a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)));
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v9 < v14)) {
			v19 = v9;
			break 'b3;
		} else {
			v19 = v14;
			break 'b3;
		}
	}
	'b6: {
		v20 = i15f836eccb39a3f1(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v0, a0, a1, a2, a3);
		v21 = ia2f9f380143717ad(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v0, a0, a1, a2, 2u32, a3);
		v23 = v20.wrapping_add(((v21 as u32)));
		if ((v23 < v19)) {
			v28 = v19;
			break 'b6;
		} else {
			v28 = v23;
			break 'b6;
		}
	}
	'b9: {
		v29 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v28 < v29)) {
			v34 = v28;
			break 'b9;
		} else {
			v34 = v29;
			break 'b9;
		}
	}
	return v34;
}

/// `drop_part`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0841d970113d0105(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<2>, a3: u64, a4: R<1>, a5: i32) -> R<1> {
	let mut v3: R<1>;
	let mut v11: R<1>;
	let mut v19: u32;
	let mut v20: bool;
	let mut v22: u32;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: u64;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: u64;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v42: bool;
	let mut v58: bool;
	let mut v46: u32;
	let mut v76: R<1>;
	let mut v60: R<1>;
	let mut v61: u32;
	let mut v62: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v63: R<2>;
	let mut v64: u64;
	let mut v65: u64;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v131: R<1>;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v143: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v104: u64;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v164: R<1>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v117: R<1>;
	let mut v119: u32;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v190: R<1>;
	let mut v191: u32;
	let mut v192: bool;
	let mut v188: R<1>;
	let mut v206: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v213: R<1>;
	let mut v214: R<2>;
	let mut v216: R<1>;
	let mut v217: bool;
	let mut v194: R<1>;
	let mut v196: u64;
	let mut v197: R<1>;
	let mut v220: u32;
	'b4: {
		v3 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v19 = 0u32;
		v20 = (0u32 < a1);
		if v20 {
			v22 = 0u32;
			'l3: loop {
				v23 = fla((cx.fp as u64).wrapping_add(18944), 8);
				v24 = (v22 as u64);
				v26 = a0.wrapping_add(v24.wrapping_mul(80u64));
				v27 = fla((cx.fp as u64).wrapping_add(19200), 8);
				ic440015ce328ec7c(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v3, v26, a2);
				v29 = fla((cx.fp as u64).wrapping_add(23552), 8);
				cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(23552), &v3, 8);
				cpyb((cx.fp as u64).wrapping_add(18944), (cx.fp as u64).wrapping_add(19200), &v3, 8);
				v32 = fla((cx.fp as u64).wrapping_add(1536), 260);
				v33 = v24.wrapping_mul(4u64);
				v34 = add64(v32, splat64(v33 as u64));
				v35 = ld_u32(((cx.fp as u64).wrapping_add(18944)) as *const u8, iota(0), 8);
				{ let i = words1(iota(0)); stj_u32(v3, v35, |j| (((cx.fp as u64).wrapping_add(1536).wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 260)) as *mut u8); }
				v37 = fla((cx.fp as u64).wrapping_add(9984), 260);
				v38 = add64(v37, splat64(v33 as u64));
				v39 = fla((cx.fp as u64).wrapping_add(18948), 8);
				v40 = ld_u32(((cx.fp as u64).wrapping_add(18948)) as *const u8, iota(0), 8);
				{ let i = words1(iota(0)); stj_u32(v3, v40, |j| (((cx.fp as u64).wrapping_add(9984).wrapping_add((v33 as u64))).wrapping_add(i[j] as u64 * 260)) as *mut u8); }
				v42 = any(&v3);
				if v42 {
					v46 = v22.wrapping_add(1u32);
					if v42 {
						if ((v46 < a1)) {
							v22 = v46;
							continue 'l3;
						} else {
							(v54, v55, v56, v57) = (v3, v11, splat(0u32 as u32), splat(v19 as u32));
							break 'b4;
						}
					} else {
						(v54, v55, v56, v57) = (v3, v11, splat(0u32 as u32), splat(v19 as u32));
						break 'b4;
					}
				} else {
					(v54, v55, v56, v57) = (v3, v11, splat(0u32 as u32), splat(v19 as u32));
					break 'b4;
				}
			}
		} else {
			(v54, v55, v56, v57) = (v3, v11, splat(0u32 as u32), splat(v19 as u32));
			break 'b4;
		}
	}
	'l4: loop {
		'b13: {
			v58 = any(&v54);
			if v58 {
				if v20 {
					(v60, v61, v62) = (v54, 0u32, splat(4294967295u32 as u32));
					'l16: loop {
						'b26: {
							v63 = fla((cx.fp as u64).wrapping_add(1536), 260);
							v64 = (v61 as u64);
							v65 = v64.wrapping_mul(4u64);
							v66 = add64(v63, splat64(v65 as u64));
							v67 = ld_u32(((cx.fp as u64).wrapping_add(1536).wrapping_add((v65 as u64))) as *const u8, iota(0), 260);
							v68 = fla((cx.fp as u64).wrapping_add(9984), 260);
							v70 = ld_u32(((cx.fp as u64).wrapping_add(9984).wrapping_add((v65 as u64))) as *const u8, iota(0), 260);
							v71 = clt_r(v67, v70);
							v72 = v71;
							v73 = and_r(v60, v72);
							v74 = any(&v73);
							if v74 {
								'b32: {
									v90 = ceq_r(v62, splat(4294967295u32 as u32));
									v91 = v90;
									v92 = bic_r(v73, v91);
									v93 = any(&v92);
									if v93 {
										v104 = a0.wrapping_add(v64.wrapping_mul(80u64));
										v105 = ld_u32(((cx.fp as u64).wrapping_add(1536).wrapping_add((v65 as u64))) as *const u8, iota(0), 260);
										v106 = cat_w(v62, R([vdupq_n_u32(0); 1]));
										v108 = add64(splat64(a0 as u64), mul64(v106, splat64(80u64 as u64)));
										v111 = lda_u32(add64(v63, mul64(v106, splat64(4u64 as u64))), v92);
										v112 = ic28b9eec59a701fd(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v92, splat64(v104 as u64), v105, v108, v111);
										v113 = bsl_r(v92, v112, v90);
										v116 = v113;
										break 'b32;
									} else {
										v116 = v90;
										break 'b32;
									}
								}
								v117 = bsl_r(v73, v116, v71);
								v96 = v117;
								break 'b26;
							} else {
								v96 = v71;
								break 'b26;
							}
						}
						v97 = v96;
						v98 = and_r(v60, v97);
						v99 = bsl_r(v98, splat(v61 as u32), v62);
						v100 = bic_r(v60, v55);
						v101 = any(&v100);
						if v101 {
							v119 = v61.wrapping_add(1u32);
							if v101 {
								if ((v119 < a1)) {
									(v60, v61, v62) = (v100, v119, v99);
									continue 'l16;
								} else {
									v76 = v99;
									break 'b13;
								}
							} else {
								v76 = v99;
								break 'b13;
							}
						} else {
							v76 = v99;
							break 'b13;
						}
					}
				} else {
					v76 = splat(4294967295u32 as u32);
					break 'b13;
				}
			} else {
				v76 = splat(4294967295u32 as u32);
				break 'b13;
			}
		}
		'b23: {
			v77 = bic_r(v54, v55);
			v79 = ceq_r(v76, splat(4294967295u32 as u32));
			v80 = and_r(v77, v79);
			v81 = bsl_r(v80, v56, v57);
			v82 = orr_r(v55, v80);
			v83 = bic_r(v77, v82);
			v84 = any(&v83);
			if v84 {
				'b29: {
					v127 = fla((cx.fp as u64).wrapping_add(1536), 260);
					v128 = cat_w(v76, R([vdupq_n_u32(0); 1]));
					v130 = add64(v127, mul64(v128, splat64(4u64 as u64)));
					v131 = lda_u32(v130, v83);
					sta_u32(v130, v83, add_r(v131, splat(1u32 as u32)));
					v135 = add64(splat64(a0 as u64), mul64(v128, splat64(80u64 as u64)));
					v137 = cne_r(ld_u8((0u64.wrapping_add((a0 as u64)).wrapping_add(64u64)) as *const u8, ix_on(v83, v76), 80), R([vdupq_n_u32(0); 1]));
					v138 = v137;
					v139 = and_r(v83, v138);
					v140 = any(&v139);
					if v140 {
						'b35: {
							v147 = fla((cx.fp as u64).wrapping_add(19968), 80);
							cpy(at((cx.fp as u64).wrapping_add(19968), iota(0), 80), at(0u64.wrapping_add((a0 as u64)), v76, 80), &v139, 80);
							v149 = fla((cx.fp as u64).wrapping_add(20028), 80);
							v150 = ld_u32(((cx.fp as u64).wrapping_add(20028)) as *const u8, iota(0), 80);
							v152 = ceq_r(v150, splat(4294967295u32 as u32));
							v153 = bic_r(v139, v152);
							v154 = any(&v153);
							if v154 {
								v164 = ld_u32(((cx.fp as u64).wrapping_add(20028)) as *const u8, iota(0), 80);
								v165 = i7631a73f57b38a11(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v153, v147, v131, v164);
								v166 = bsl_w(v153, v165, splat64((0i64 as i64) as u64));
								v169 = v166;
								break 'b35;
							} else {
								v169 = splat64((0i64 as i64) as u64);
								break 'b35;
							}
						}
						v171 = bsl_r(v139, ne64(v169, a2), v137);
						v157 = v171;
						break 'b29;
					} else {
						v157 = v137;
						break 'b29;
					}
				}
				v158 = v157;
				v159 = and_r(v83, v158);
				v160 = bic_r(v83, v159);
				v161 = bic_r(v160, v82);
				v162 = any(&v161);
				if v162 {
					v173 = i3e95312bd7c5ff5a(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v161, a0, v76, a2, v131);
					v174 = v173;
					v175 = and_r(v161, v174);
					v176 = orr_r(v159, v175);
					v177 = bic_r(v161, v176);
					v178 = bic_r(v177, v82);
					v179 = any(&v178);
					if v179 {
						'b47: {
							if ((a3 != 0u64)) {
								(v190, v191) = (v178, 0u32);
								'l46: loop {
									'b52: {
										v192 = any(&v190);
										if v192 {
											v206 = ld_u32((0u64.wrapping_add((a0 as u64)).wrapping_add(56u64)) as *const u8, ix_on(v190, v76), 80);
											v208 = clt_r(splat(v191 as u32), v206);
											v209 = and_r(v190, v208);
											v210 = any(&v209);
											if v210 {
												v213 = add_r(a4, v56);
												v214 = i7631a73f57b38a11(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v209, v135, v131, splat(v191 as u32));
												ic5aab574a8154650(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v209, a3, v213, v191, v214);
												v216 = bic_r(v209, v82);
												v217 = any(&v216);
												if v217 {
													v220 = v191.wrapping_add(1u32);
													(v190, v191) = (v216, v220);
													continue 'l46;
												} else {
													break 'b52;
												}
											} else {
												break 'b52;
											}
										} else {
											break 'b52;
										}
									}
									v194 = add_r(a4, v56);
									v196 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v197 = mul_r(splat(4u32 as u32), v194);
									{ let i = words1(v197); stj_u32(v178, splat(a5 as u32), |j| ((0u64.wrapping_add((v196 as u64)).wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									ida6b8ad0213688f2(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v178, a3, v194, a5);
									break 'b47;
								}
							} else {
								break 'b47;
							}
						}
						v188 = bsl_r(v178, add_r(v56, splat(1u32 as u32)), v56);
						v143 = v188;
						break 'b23;
					} else {
						v143 = v56;
						break 'b23;
					}
				} else {
					v143 = v56;
					break 'b23;
				}
			} else {
				v143 = v56;
				break 'b23;
			}
		}
		v144 = bic_r(v54, v82);
		v145 = any(&v144);
		if v145 {
			(v54, v55, v56, v57) = (v144, v82, v143, v81);
			continue 'l4;
		} else {
			return v81;
		}
	}
}

/// `src_place_pass`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i088b7ae513d5f93d(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32, a3: R<2>, a4: u32, a5: R<1>, a6: R<1>, a7: R<1>) {
	let mut v0: R<1>;
	let mut v13: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v31: R<2>;
	let mut v36: R<1>;
	v0 = k;
	v13 = add64(a1, splat64(((a2.wrapping_add(4u32) as u64)) as u64));
	v14 = lda_u32(v13, v0);
	v16 = cne_r(v14, splat(0u32 as u32));
	v17 = bic_r(v0, v16);
	v18 = bsl_r(v17, splat(a4 as u32), a5);
	v19 = lda_u32(v13, v0);
	v21 = cne_r(v19, splat(0u32 as u32));
	v22 = bic_r(v0, v21);
	v23 = bsl_r(v22, a5, splat(a4 as u32));
	v26 = lda_u32(add64(a1, splat64(((a2 as u64)) as u64)), v0);
	v27 = i651615d1aab15712(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a3, v18, a6, v26, a7);
	v31 = add64(a3, cat_w(add_r(v23, mul_r(splat(4u32 as u32), v27)), R([vdupq_n_u32(0); 1])));
	v36 = lda_u32(add64(a3, cat_w(add_r(v18, mul_r(splat(4u32 as u32), a7)), R([vdupq_n_u32(0); 1]))), v0);
	sta_u32(v31, v0, v36);
	return ;
}

/// `house_hash_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08a36c5994e05051(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v63: u32;
	let mut v65: u32;
	let mut v66: u32;
	let mut v67: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v73: u32;
	let mut v77: u32;
	let mut v81: u64;
	let mut v84: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v95: R<1>;
	let mut v100: u32;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: u32;
	let mut v108: bool;
	let mut v111: R<1>;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v124: R<1>;
	let mut v126: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: u64;
	let mut v133: u64;
	let mut v135: u32;
	let mut v137: u32;
	let mut v143: u32;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<1>;
	let mut v156: R<2>;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v177: R<1>;
	let mut v180: R<1>;
	let mut v181: u32;
	let mut v182: bool;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v185: u32;
	let mut v186: u64;
	let mut v199: u32;
	let mut v202: u32;
	let mut v207: u32;
	let mut v209: R<1>;
	let mut v210: u32;
	let mut v212: R<1>;
	let mut v214: R<2>;
	let mut v216: u64;
	let mut v218: R<1>;
	let mut v220: u32;
	let mut v227: u32;
	let mut v235: u32;
	v7 = k;
	v63 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a3 as u64)) as *const u32).read_unaligned();
	v67 = (cx.fp as u64).wrapping_add(7936);
	v68 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v70 = (cx.fp as u64).wrapping_add(40448);
	core::ptr::copy((v70 as u64) as *const u8, (v68 as u64) as *mut u8, 176);
	core::ptr::copy((v68 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	v73 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v7, a5, a3, a27);
	if ((v73 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v77 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v7, a5, a3, v73);
			v81 = a1.wrapping_add((((v73.wrapping_mul(v63) as u64)).wrapping_mul(4u64)));
			v84 = a2.wrapping_add(((v73.wrapping_mul(v65) as u64)));
			v90 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v91 = a4.wrapping_add(v90);
			v92 = a5.wrapping_add(v90);
			v95 = add_r(splat(a27.wrapping_sub(v77).wrapping_mul(16u32) as u32), a28);
			v100 = (((v91.wrapping_add((((0u32.wrapping_add(v66) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v95, splat(v100 as u32));
			v102 = v101;
			v103 = bic_r(v7, v102);
			v104 = any(&v103);
			if v104 {
				'b8: {
					v107 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v108 = (v107 != 0u32);
					if v108 {
						v123 = splat(if v108 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v121 = bsl_r(v103, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v108 { u32::MAX } else { 0 }));
						v123 = v121;
						break 'b8;
					}
				}
				v124 = bsl_r(v103, v123, v101);
				v111 = v124;
				break 'b7;
			} else {
				v111 = v101;
				break 'b7;
			}
		}
		v112 = v111;
		v113 = and_r(v7, v112);
		v114 = bic_r(v7, v113);
		v115 = any(&v114);
		if v115 {
			'b13: {
				v126 = (cx.fp as u64).wrapping_add(23808);
				core::ptr::copy((v67 as u64) as *const u8, (v126 as u64) as *mut u8, 176);
				v129 = (((v81.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v130 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v114, v126, v129);
				v131 = (((v84 as u64)) as *const u64).read_unaligned();
				v133 = v130.wrapping_add(((v131 as u64)));
				v135 = (((v133.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v137 = (((v133.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v135 < v137)) {
					v143 = v135;
					break 'b13;
				} else {
					v143 = v137;
					break 'b13;
				}
			}
			v145 = cge_r(v95, splat(v143 as u32));
			v146 = and_r(v114, v145);
			v147 = orr_r(v113, v146);
			v148 = bic_r(v114, v147);
			v149 = any(&v148);
			if v149 {
				v151 = if04dad1af271f43a(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v148, v133, v95, 0u32);
				v153 = i0d3b0546cbf0df77(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v148, v67, (lo::<1, 2>(v151)));
				v154 = if04dad1af271f43a(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v148, v133, v95, 1u32);
				v155 = lo::<1, 2>(v154);
				v156 = if04dad1af271f43a(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v148, v133, v95, 2u32);
				v157 = lo::<1, 2>(v156);
				v158 = fla((cx.fp as u64).wrapping_add(20992), 32);
				zrob((cx.fp as u64).wrapping_add(20992), &v148, 32);
				{ let i = words1(iota(0)); stj_u32(v148, splat(1779033703u32 as u32), |j| (((cx.fp as u64).wrapping_add(20992)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v161 = fla((cx.fp as u64).wrapping_add(20996), 32);
				{ let i = words1(iota(0)); stj_u32(v148, splat(3144134277u32 as u32), |j| (((cx.fp as u64).wrapping_add(20996)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v163 = fla((cx.fp as u64).wrapping_add(21000), 32);
				{ let i = words1(iota(0)); stj_u32(v148, splat(1013904242u32 as u32), |j| (((cx.fp as u64).wrapping_add(21000)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v165 = fla((cx.fp as u64).wrapping_add(21004), 32);
				{ let i = words1(iota(0)); stj_u32(v148, splat(2773480762u32 as u32), |j| (((cx.fp as u64).wrapping_add(21004)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v167 = fla((cx.fp as u64).wrapping_add(21008), 32);
				{ let i = words1(iota(0)); stj_u32(v148, splat(1359893119u32 as u32), |j| (((cx.fp as u64).wrapping_add(21008)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v169 = fla((cx.fp as u64).wrapping_add(21012), 32);
				{ let i = words1(iota(0)); stj_u32(v148, splat(2600822924u32 as u32), |j| (((cx.fp as u64).wrapping_add(21012)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v171 = fla((cx.fp as u64).wrapping_add(21016), 32);
				{ let i = words1(iota(0)); stj_u32(v148, splat(528734635u32 as u32), |j| (((cx.fp as u64).wrapping_add(21016)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v173 = fla((cx.fp as u64).wrapping_add(21020), 32);
				{ let i = words1(iota(0)); stj_u32(v148, splat(1541459225u32 as u32), |j| (((cx.fp as u64).wrapping_add(21020)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v177 = R(core::array::from_fn(|r| vshlq_u32(add_r(add_r(v157, splat(9u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
				(v180, v181) = (v148, 0u32);
				'l16: loop {
					'b21: {
						v182 = any(&v180);
						if v182 {
							v189 = clt_r(splat(v181 as u32), v177);
							v190 = and_r(v180, v189);
							v191 = any(&v190);
							if v191 {
								i9085b7e3ff614334(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v190, v158, v153, v155, v157, v181);
								v195 = bic_r(v190, v147);
								v196 = any(&v195);
								if v196 {
									v199 = v181.wrapping_add(1u32);
									(v180, v181) = (v195, v199);
									continue 'l16;
								} else {
									break 'b21;
								}
							} else {
								break 'b21;
							}
						} else {
							break 'b21;
						}
					}
					v185 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v186 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v148, v67, v185);
					if v149 {
						v202 = 0u32;
						'l26: loop {
							'b30: {
								if v149 {
									v207 = 0u32;
									'l29: loop {
										v209 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v95));
										v210 = 4u32.wrapping_mul(v202);
										v212 = add_r(add_r(v209, splat(v210 as u32)), splat(v207 as u32));
										v214 = add64(splat64(v186 as u64), cat_w(v212, R([vdupq_n_u32(0); 1])));
										v216 = ((v202 as u64)).wrapping_mul(4u64);
										v218 = ld_u32(((cx.fp as u64).wrapping_add(20992).wrapping_add((v216 as u64))) as *const u8, iota(0), 32);
										v220 = 24u32.wrapping_sub(8u32.wrapping_mul(v207));
										{ let i = words1(v212); stj_u8(v148, and_r(R(core::array::from_fn(|r| vshlq_u32(v218.0[r], vdupq_n_s32(-(((v220 as u32) % 32) as i32))))), splat(0xff)), |j| ((0u64.wrapping_add((v186 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v149 {
											v227 = v207.wrapping_add(1u32);
											if v149 {
												if ((v227 < 4u32)) {
													v207 = v227;
													continue 'l29;
												} else {
													break 'b30;
												}
											} else {
												break 'b30;
											}
										} else {
											break 'b30;
										}
									}
								} else {
									break 'b30;
								}
							}
							if v149 {
								v235 = v202.wrapping_add(1u32);
								if v149 {
									if ((v235 < 8u32)) {
										v202 = v235;
										continue 'l26;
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
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `delta_runs_cap`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08a573a8fbb2a572(cx: Cx, k: R<1>, a0: u64, a1: u64) -> u32 {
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
					v18 = i83f82a30fe216fa2(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v5, a0, v9, v17);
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

/// `wv_lost`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08b67f70a9ab31b0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> bool {
	let mut v1: R<1>;
	let mut v13: u32;
	let mut v20: u32;
	let mut v22: bool;
	let mut v24: u32;
	let mut v25: bool;
	let mut v28: bool;
	'b3: {
		v1 = k;
		v13 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v13.wrapping_mul(a3).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v22 = (((v20 as i32)) < (0i64 as i32));
		if v22 {
			v24 = ica6518930628cafe(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3, a4);
			v25 = (v24 == 4294967295u32);
			v28 = v25;
			break 'b3;
		} else {
			v28 = v22;
			break 'b3;
		}
	}
	return v28;
}

/// `layer_kills_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08c537deb3d1bd5d(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v1: R<1>;
	let mut v7: bool;
	let mut v9: u64;
	let mut v17: u32;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: u32;
	'b3: {
		v1 = k;
		v7 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v9 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		if v7 {
			v17 = 0u32;
			break 'b3;
		} else {
			v12 = ia474086ddcad27ba(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v9);
			v14 = (((v9.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v15 = v12.wrapping_sub(v14);
			v17 = v15;
			break 'b3;
		}
	}
	return v17;
}

/// `probe_built`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08d1e8b4b3dbcba5(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>, a4: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v9: R<1>;
	let mut v10: u64;
	let mut v15: u32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v32: R<2>;
	let mut v40: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: u64;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v42: R<2>;
	let mut v60: R<2>;
	let mut v64: R<2>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v92: R<1>;
	'b3: {
		v2 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v10 = 0u64;
		v15 = 0u32;
		sta_u64(a4, v2, splat64(0u64 as u64));
		v18 = ceq_r(a3, splat(0u32 as u32));
		v19 = and_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			v22 = i462d4bebce785b56(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v19, a0, a1, a2, a3);
			(v25, v26) = (v19, v22);
			break 'b3;
		} else {
			(v25, v26) = (v9, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b7: {
		v27 = bic_r(v2, v25);
		v28 = any(&v27);
		if v28 {
			(v34, v35, v36, v37, v38, v39) = (v27, a1, splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat64(0u64 as u64));
			'l6: loop {
				'b12: {
					v40 = any(&v34);
					if v40 {
						v45 = cne_r(v35, splat(4294967295u32 as u32));
						v46 = and_r(v34, v45);
						v47 = any(&v46);
						if v47 {
							'b15: {
								v50 = fla((cx.fp as u64).wrapping_add(7168), 80);
								v51 = fla((cx.fp as u64).wrapping_add(9728), 80);
								v52 = (l64(a0)[first(&v46) & 15] as u64);
								v54 = eq64(a0, splat64(v52 as u64));
								v55 = bic_r(v46, v54);
								v56 = any(&v55);
								if v56 {
									i2916a8746e4c6ca6(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v46, a0, v35);
									v60 = fla((cx.fp as u64).wrapping_add(21504), 80);
									cpyb((cx.fp as u64).wrapping_add(9728), (cx.fp as u64).wrapping_add(21504), &v46, 80);
									break 'b15;
								} else {
									i39d7be5fef05c30c(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v46, v52, v35);
									v64 = fla((cx.fp as u64).wrapping_add(21504), 80);
									cpyb((cx.fp as u64).wrapping_add(9728), (cx.fp as u64).wrapping_add(21504), &v46, 80);
									break 'b15;
								}
							}
							'b18: {
								cpyb((cx.fp as u64).wrapping_add(7168), (cx.fp as u64).wrapping_add(9728), &v46, 80);
								v69 = ld_u32(((cx.fp as u64).wrapping_add(9728).wrapping_add(44u64)) as *const u8, iota(0), 80);
								v71 = ld_u32(((cx.fp as u64).wrapping_add(9728).wrapping_add(48u64)) as *const u8, iota(0), 80);
								v73 = ld_u32(((cx.fp as u64).wrapping_add(9728).wrapping_add(52u64)) as *const u8, iota(0), 80);
								v74 = bsl_r(v46, v69, v36);
								v75 = bsl_r(v46, v71, v37);
								v76 = bsl_r(v46, v73, v38);
								v78 = bsl_w(v46, add64(v39, splat64(1u64 as u64)), v39);
								v79 = i9b6210a1ea53eda8(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v46, v50, a2, a3);
								v81 = ceq_r(v79, R([vdupq_n_u32(0); 1]));
								v82 = and_r(v46, v81);
								v83 = any(&v82);
								if v83 {
									v86 = cat_w(sub_r(v75, v74), R([vdupq_n_u32(0); 1]));
									v87 = lda_u64(a4, v82);
									sta_u64(a4, v82, add64(v87, v86));
									break 'b18;
								} else {
									break 'b18;
								}
							}
							v92 = bic_r(v46, v25);
							(v34, v35, v36, v37, v38, v39) = (v92, v76, v74, v75, v76, v78);
							continue 'l6;
						} else {
							break 'b12;
						}
					} else {
						break 'b12;
					}
				}
				v42 = bsl_w(v27, v39, v26);
				v32 = v42;
				break 'b7;
			}
		} else {
			v32 = v26;
			break 'b7;
		}
	}
	return v32;
}

/// `ungiven_one`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08d95bce8a823406(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u64, a4: u32, a5: u64, a6: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v25: u32;
	let mut v27: u32;
	let mut v31: R<1>;
	let mut v35: u32;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v37: R<1>;
	let mut v38: u32;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v42: u64;
	let mut v48: i32;
	let mut v49: bool;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v86: R<1>;
	let mut v73: u32;
	let mut v88: u32;
	let mut v92: u32;
	let mut v94: u64;
	let mut v95: R<1>;
	let mut v99: R<2>;
	let mut v100: i32;
	let mut v89: R<2>;
	let mut v109: u32;
	'b5: {
		v4 = k;
		v17 = i40e98a567404a99b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v4, a0, a1, a2);
		v19 = ceq_r(v17, R([vdupq_n_u32(0); 1]));
		v20 = and_r(v4, v19);
		v21 = bic_r(v4, v20);
		v22 = any(&v21);
		if v22 {
			'b6: {
				v25 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v27 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v25 < v27)) {
					v35 = v25;
					break 'b6;
				} else {
					v35 = v27;
					break 'b6;
				}
			}
			'b11: {
				if v22 {
					if ((0u32 < v35)) {
						(v37, v38, v39, v40) = (v21, 0u32, splat(0u32 as u32), v20);
						'l12: loop {
							'b19: {
								v42 = (((base_on(&v37, (a3.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
								v48 = (((base_on(&v37, (a3.wrapping_add(((v42.wrapping_add(((4u32.wrapping_mul(v38) as u64))) as u64))) as u64)) as u64)) as *const i32).read_unaligned();
								v49 = (v48 > (0i64 as i32));
								if v49 {
									v61 = ie9b9b4d6d068342d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v37, a0, a1, a2, a3, v38, a4);
									v62 = bsl_r(v37, v61, splat(if v49 { u32::MAX } else { 0 }));
									v65 = v62;
									break 'b19;
								} else {
									v65 = splat(if v49 { u32::MAX } else { 0 });
									break 'b19;
								}
							}
							v66 = v65;
							v67 = and_r(v37, v66);
							v68 = bsl_r(v67, splat(0u32 as u32), v39);
							v69 = orr_r(v40, v67);
							v70 = bic_r(v37, v69);
							v71 = any(&v70);
							if v71 {
								v73 = v38.wrapping_add(1u32);
								if v71 {
									if ((v73 < v35)) {
										(v37, v38, v39, v40) = (v70, v73, v68, v69);
										continue 'l12;
									} else {
										(v51, v52) = (v69, v68);
										break 'b11;
									}
								} else {
									(v51, v52) = (v69, v68);
									break 'b11;
								}
							} else {
								(v51, v52) = (v69, v68);
								break 'b11;
							}
						}
					} else {
						(v51, v52) = (v20, splat(0u32 as u32));
						break 'b11;
					}
				} else {
					(v51, v52) = (v20, splat(0u32 as u32));
					break 'b11;
				}
			}
			v53 = bic_r(v21, v51);
			v54 = any(&v53);
			if v54 {
				'b22: {
					if ((a5 != 0u64)) {
						'b27: {
							if v54 {
								if ((0u32 < a4)) {
									v88 = 0u32;
									'l30: loop {
										v89 = i9a4ce25acd7f9b45(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v53, a0, a1, a2, v88);
										ic5aab574a8154650(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v53, a5, a6, v88, v89);
										if v54 {
											v109 = v88.wrapping_add(1u32);
											if v54 {
												if ((v109 < a4)) {
													v88 = v109;
													continue 'l30;
												} else {
													break 'b27;
												}
											} else {
												break 'b27;
											}
										} else {
											break 'b27;
										}
									}
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						}
						v92 = ((-1i64 as i32) as u32);
						v94 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
						v95 = mul_r(splat(4u32 as u32), a6);
						v99 = add64(splat64(a5 as u64), add64(splat64(v94 as u64), cat_w(v95, R([vdupq_n_u32(0); 1]))));
						v100 = (v92 as i32);
						{ let i = words1(v95); stj_u32(v53, splat(v100 as u32), |j| ((0u64.wrapping_add((v94 as u64)).wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						ida6b8ad0213688f2(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v53, a5, a6, v100);
						break 'b22;
					} else {
						break 'b22;
					}
				}
				v86 = bsl_r(v53, splat(1u32 as u32), v52);
				v31 = v86;
				break 'b5;
			} else {
				v31 = v52;
				break 'b5;
			}
		} else {
			v31 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v31;
}

/// `phase_ixopen`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i090424294fee5f6e(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v2: R<1>;
	let mut v7: R<1>;
	let mut v17: u32;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v30: u32;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v53: R<1>;
	let mut v54: u32;
	let mut v55: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v73: R<2>;
	let mut v75: u64;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: u64;
	let mut v79: R<2>;
	let mut v81: u64;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v90: u32;
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v110: R<2>;
	let mut v111: R<1>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v118: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<2>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v135: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<2>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v165: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<2>;
	let mut v177: u64;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v188: R<1>;
	let mut v144: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v192: R<1>;
	let mut v196: R<1>;
	let mut v199: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v252: u32;
	let mut v204: R<2>;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v210: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v230: R<1>;
	let mut v232: R<2>;
	let mut v233: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	v2 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v17 = 0u32;
	v26 = fla((cx.fp as u64).wrapping_add(256), 480);
	cpy(at((cx.fp as u64).wrapping_add(256), iota(0), 480), l64(a1), &v2, 480);
	(v29, v30, v31) = (v2, 0u32, v7);
	'l1: loop {
		v32 = any(&v29);
		if v32 {
			v34 = ld_u32(((cx.fp as u64).wrapping_add(256)) as *const u8, iota(0), 480);
			v36 = clt_r(splat(v30 as u32), v34);
			v37 = and_r(v29, v36);
			v38 = any(&v37);
			if v38 {
				v41 = i3ece6bbbfb622513(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v37, splat64(a0 as u64), v26, splat(v30 as u32));
				v42 = add64(v26, splat64(16u64 as u64));
				v43 = (v30 as u64);
				v44 = v43.wrapping_mul(4u64);
				v46 = ld_u32(((cx.fp as u64).wrapping_add(256).wrapping_add(16u64).wrapping_add((v44 as u64))) as *const u8, iota(0), 480);
				v47 = add_r(v41, splat(0u32 as u32));
				{ let i = words1(v47); stj_u32(v37, v46, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				(v53, v54) = (v37, 0u32);
				'l6: loop {
					'b11: {
						v55 = any(&v53);
						if v55 {
							v66 = clt_r(splat(v54 as u32), v46);
							v67 = and_r(v53, v66);
							v68 = any(&v67);
							if v68 {
								v73 = add64(add64(splat64(a0 as u64), cat_w(v41, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
								v75 = (2u32.wrapping_mul(v54) as u64);
								v76 = add64(v73, splat64(v75 as u64));
								v77 = add64(v26, splat64(56u64 as u64));
								v78 = v43.wrapping_mul(32u64);
								v79 = add64(v77, splat64(v78 as u64));
								v81 = ((v54 as u64)).wrapping_mul(4u64);
								v83 = ld_u32(((cx.fp as u64).wrapping_add(256).wrapping_add(56u64).wrapping_add((v78 as u64)).wrapping_add((v81 as u64))) as *const u8, iota(0), 480);
								{ let i = words1(v41); stj_u16(v67, and_r(v83, splat(0xffff)), |j| ((0u64.wrapping_add((a0 as u64)).wrapping_add(8u64).wrapping_add((v75 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v86 = bic_r(v67, v31);
								v87 = any(&v86);
								if v87 {
									v90 = v54.wrapping_add(1u32);
									(v53, v54) = (v86, v90);
									continue 'l6;
								} else {
									break 'b11;
								}
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					'b18: {
						v57 = bic_r(v37, v31);
						v58 = fla((cx.fp as u64).wrapping_add(260), 480);
						v59 = ld_u32(((cx.fp as u64).wrapping_add(260)) as *const u8, iota(0), 480);
						v61 = cge_r(splat(v30 as u32), v59);
						v62 = and_r(v57, v61);
						v63 = any(&v62);
						if v63 {
							'b19: {
								v95 = ld_u32(((cx.fp as u64).wrapping_add(256).wrapping_add(36u64).wrapping_add((v44 as u64))) as *const u8, iota(0), 480);
								v98 = cne_r(and_r(v95, splat(2u32 as u32)), splat(0u32 as u32));
								v99 = and_r(v62, v98);
								v100 = bic_r(v62, v98);
								v101 = any(&v99);
								if v101 {
									v110 = fla((cx.fp as u64).wrapping_add(476), 480);
									v111 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
									v114 = R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v111, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6))));
									v117 = v114;
									break 'b19;
								} else {
									v117 = splat(v17 as u32);
									break 'b19;
								}
							}
							v118 = bsl_r(v100, splat(0u32 as u32), v117);
							v121 = cne_r(and_r(v95, splat(4u32 as u32)), splat(0u32 as u32));
							v122 = and_r(v62, v121);
							v123 = bic_r(v62, v121);
							v124 = fla((cx.fp as u64).wrapping_add(476), 480);
							v125 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
							v126 = bsl_r(v123, splat(0u32 as u32), v125);
							v127 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
							v129 = i26cc46f02dbcf344(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v62, a2, 1u32, mul_r(splat(4u32 as u32), v127), 8u32);
							v131 = i26cc46f02dbcf344(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v62, a2, 1u32, mul_r(splat(8u32 as u32), v118), 8u32);
							v132 = i26cc46f02dbcf344(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v62, a2, 1u32, v126, 8u32);
							v133 = ceq_r(v129, splat(4294967295u32 as u32));
							v135 = orr_r(v133, ceq_r(v131, splat(4294967295u32 as u32)));
							v138 = orr_r(v135, ceq_r(v132, splat(4294967295u32 as u32)));
							v139 = and_r(v62, v138);
							v140 = orr_r(v31, v139);
							v141 = bic_r(v62, v140);
							v142 = any(&v141);
							if v142 {
								v144 = add_r(v41, splat(4u32 as u32));
								{ let i = words1(v144); stj_u32(v141, splat(2u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v148 = add_r(v41, splat(40u32 as u32));
								v149 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
								ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v141, a0, v148, v129, v149, 4u32);
								ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v141, a0, add_r(v41, splat(56u32 as u32)), v131, v118, 8u32);
								ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v141, a0, add_r(v41, splat(72u32 as u32)), v132, v126, 1u32);
								(v104, v105) = (v141, v140);
								break 'b18;
							} else {
								(v104, v105) = (v7, v140);
								break 'b18;
							}
						} else {
							(v104, v105) = (v7, v31);
							break 'b18;
						}
					}
					'b26: {
						v106 = bic_r(v57, v104);
						v107 = bic_r(v106, v105);
						v108 = any(&v107);
						if v108 {
							'b27: {
								v157 = ceq_r(v46, splat(1u32 as u32));
								v158 = v157;
								v159 = and_r(v107, v158);
								v160 = fla((cx.fp as u64).wrapping_add(472), 480);
								v161 = ld_u32(((cx.fp as u64).wrapping_add(472)) as *const u8, iota(0), 480);
								v162 = add_r(v161, splat(32u32 as u32));
								v165 = ld_u32(base_on(&v159, 0u64.wrapping_add((a0 as u64))), ix_on(v159, v162), 1);
								v167 = and_r(v157, ceq_r(v165, splat(1u32 as u32)));
								v168 = v167;
								v169 = and_r(v107, v168);
								v170 = ld_u32(((cx.fp as u64).wrapping_add(472)) as *const u8, iota(0), 480);
								v174 = ld_u16(base_on(&v169, 0u64.wrapping_add((a0 as u64)).wrapping_add(16u64)), ix_on(v169, v170), 1);
								v175 = v174;
								v176 = add64(v26, splat64(56u64 as u64));
								v177 = v43.wrapping_mul(32u64);
								v180 = ld_u32(((cx.fp as u64).wrapping_add(256).wrapping_add(56u64).wrapping_add((v177 as u64)).wrapping_add(0u64)) as *const u8, iota(0), 480);
								v183 = and_r(v167, ceq_r(v175, v180));
								v184 = and_r(v107, v183);
								v185 = any(&v184);
								if v185 {
									v192 = add_r(v41, splat(4u32 as u32));
									{ let i = words1(v192); stj_u32(v184, splat(1u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v196 = orr_r(v104, v184);
									v199 = v196;
									break 'b27;
								} else {
									v199 = v104;
									break 'b27;
								}
							}
							v200 = bic_r(v107, v199);
							v201 = bic_r(v200, v105);
							v202 = any(&v201);
							if v202 {
								v204 = fla((cx.fp as u64).wrapping_add(484), 480);
								v205 = ld_u32(((cx.fp as u64).wrapping_add(484)) as *const u8, iota(0), 480);
								v208 = i26cc46f02dbcf344(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v201, a2, 1u32, mul_r(splat(4u32 as u32), add_r(v205, splat(1u32 as u32))), 8u32);
								v209 = fla((cx.fp as u64).wrapping_add(476), 480);
								v210 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
								v212 = cgt_r(v210, splat(1u32 as u32));
								v213 = and_r(v201, v212);
								v214 = bic_r(v201, v212);
								v215 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
								v218 = i26cc46f02dbcf344(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v201, a2, 1u32, mul_r(splat(8u32 as u32), bsl_r(v214, splat(1u32 as u32), v215)), 8u32);
								v219 = ceq_r(v208, splat(4294967295u32 as u32));
								v222 = orr_r(v219, ceq_r(v218, splat(4294967295u32 as u32)));
								v223 = and_r(v201, v222);
								v224 = orr_r(v105, v223);
								v225 = bic_r(v201, v199);
								v226 = bic_r(v225, v224);
								v227 = any(&v226);
								if v227 {
									v230 = add_r(v41, splat(24u32 as u32));
									v232 = add64(splat64(a0 as u64), cat_w(v230, R([vdupq_n_u32(0); 1])));
									v233 = ld_u32(((cx.fp as u64).wrapping_add(484)) as *const u8, iota(0), 480);
									{ let i = words1(v230); stj_u64(v226, cat_w(sub_r(v233, splat(1u32 as u32)), R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v237 = add_r(v41, splat(32u32 as u32));
									v238 = ld_u32(((cx.fp as u64).wrapping_add(484)) as *const u8, iota(0), 480);
									ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v226, a0, v237, v208, add_r(v238, splat(1u32 as u32)), 4u32);
									v241 = add_r(v41, splat(40u32 as u32));
									v242 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
									ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v226, a0, v241, v218, v242, 4u32);
									v244 = add_r(v41, splat(48u32 as u32));
									v245 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
									v247 = add_r(v218, mul_r(splat(4u32 as u32), v245));
									v248 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
									ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v226, a0, v244, v247, v248, 4u32);
									v188 = v224;
									break 'b26;
								} else {
									v188 = v224;
									break 'b26;
								}
							} else {
								v188 = v105;
								break 'b26;
							}
						} else {
							v188 = v105;
							break 'b26;
						}
					}
					v189 = bic_r(v37, v188);
					v190 = any(&v189);
					if v190 {
						v252 = v30.wrapping_add(1u32);
						(v29, v30, v31) = (v189, v252, v188);
						continue 'l1;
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

/// `po_price_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i092fa3f505052d08(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<2>) {
	let mut v2: R<1>;
	let mut v14: R<1>;
	let mut v24: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v47: u32;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: u32;
	let mut v56: R<1>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v110: R<2>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<2>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v126: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v139: R<1>;
	let mut v141: R<2>;
	let mut v143: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v169: R<1>;
	let mut v172: R<2>;
	let mut v175: R<1>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v194: R<2>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v201: R<2>;
	let mut v203: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v212: R<1>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	'b3: {
		v2 = k;
		v14 = R([vdupq_n_u32(0); 1]);
		v24 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v26 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a1 as u64)) as *const u64).read_unaligned();
		v29 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v30 = fla((cx.fp as u64).wrapping_add(9472), 48);
		{ let i = words1(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(9472)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v32 = fla((cx.fp as u64).wrapping_add(9480), 48);
		{ let i = words1(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v34 = fla((cx.fp as u64).wrapping_add(9488), 48);
		{ let i = words1(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v36 = fla((cx.fp as u64).wrapping_add(9496), 48);
		{ let i = words1(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(9496)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v38 = fla((cx.fp as u64).wrapping_add(9504), 48);
		{ let i = words1(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(9504)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v40 = fla((cx.fp as u64).wrapping_add(9512), 48);
		{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v42 = fla((cx.fp as u64).wrapping_add(9516), 48);
		{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(9516)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v44 = i606f034b018e021b(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v2, a0, a1, a2);
		v45 = fla((cx.fp as u64).wrapping_add(11264), 4);
		v46 = ie0f53d025471ef49(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v2, splat64(a0 as u64), splat64(a1 as u64), a2, a3, v45);
		v47 = v26.wrapping_add(1448u32);
		v49 = add_r(splat(v47 as u32), mul_r(splat(4u32 as u32), a2));
		v52 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v2, v49), 1);
		v53 = ceq_r(v52, v46);
		v54 = v26.wrapping_add(936u32);
		v56 = add_r(splat(v54 as u32), mul_r(splat(8u32 as u32), a2));
		v59 = ld_u64((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v2, v56), 1);
		v60 = ic8d36622270903c0(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v2, a0, a1, a2);
		v61 = ceq_r(v60, R([vdupq_n_u32(0); 1]));
		v62 = v61;
		v63 = and_r(v2, v62);
		v64 = any(&v63);
		if v64 {
			v66 = i3f68a1ab6d61cd8d(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v63, a0, a1, a2);
			v67 = i9a4ce25acd7f9b45(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v63, a0, v29, v66, 4u32);
			v68 = ic90daa2e2dec46b2(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v63, splat64(v27 as u64), v67);
			v69 = bsl_r(v63, v68, v61);
			v72 = v69;
			break 'b3;
		} else {
			v72 = v61;
			break 'b3;
		}
	}
	'b6: {
		v73 = v72;
		v74 = and_r(v2, v73);
		v75 = any(&v74);
		if v75 {
			{ let i = words1(iota(0)); stj_u32(v74, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(9516)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			v78 = v53;
			v79 = and_r(v74, v78);
			v80 = bic_r(v74, v78);
			v82 = lt64(v59, splat64(65536u64 as u64));
			v83 = bic_r(v79, v82);
			{ let i = words1(iota(0)); stj_u64(v74, bsl_w(v80, splat64(65536u64 as u64), bsl_w(v83, splat64(65536u64 as u64), v59)), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v74, orr_r(bsl_r(v80, splat(5u32 as u32), splat(7u32 as u32)), splat(128u32 as u32)), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			v90 = ld_u64(((cx.fp as u64).wrapping_add(9480)) as *const u8, iota(0), 48);
			{ let i = words1(iota(0)); stj_u64(v74, v90, |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			v92 = fla((cx.fp as u64).wrapping_add(14336), 48);
			cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(9472), &v74, 48);
			v96 = v74;
			break 'b6;
		} else {
			v96 = v14;
			break 'b6;
		}
	}
	v97 = bic_r(v2, v96);
	v98 = any(&v97);
	if v98 {
		'b11: {
			v100 = fla((cx.fp as u64).wrapping_add(12544), 4);
			v101 = fla((cx.fp as u64).wrapping_add(12800), 4);
			v102 = i7f5a60de3462b638(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v97, splat64(a0 as u64), splat64(a1 as u64), a2, v100, v101);
			v103 = ceq_r(v102, splat(4294967295u32 as u32));
			v104 = v103;
			v105 = and_r(v97, v104);
			v106 = any(&v105);
			if v106 {
				v109 = i3f68a1ab6d61cd8d(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v105, a0, a1, a2);
				v110 = i9a4ce25acd7f9b45(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v105, a0, v29, v109, 5u32);
				v111 = i606f034b018e021b(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v105, a0, a1, a2);
				v112 = i3b5ca8318c6832a5(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v105, v27, v110, v111);
				v114 = bsl_r(v105, cne_r(v112, splat(4294967295u32 as u32)), v103);
				v117 = v114;
				break 'b11;
			} else {
				v117 = v103;
				break 'b11;
			}
		}
		v118 = v117;
		v119 = and_r(v97, v118);
		v120 = fla((cx.fp as u64).wrapping_add(14336), 48);
		cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(9472), &v119, 48);
		v122 = orr_r(v96, v119);
		v123 = bic_r(v97, v122);
		v124 = any(&v123);
		if v124 {
			'b18: {
				v126 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12800)) as *const u32).add(16 * r))));
				v128 = cne_r(v126, splat(4294967295u32 as u32));
				v129 = and_r(v123, v128);
				v130 = bic_r(v123, v128);
				v131 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12800)) as *const u32).add(16 * r))));
				v132 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(16 * r))));
				v133 = bsl_r(v130, v132, v131);
				v134 = fla((cx.fp as u64).wrapping_add(11520), 4);
				v135 = ia7f5fb8c9b4ceefb(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v123, v44, v46, v134);
				{ let i = words1(iota(0)); stj_u32(v123, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(9516)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
				v137 = i7797c792459e99c9(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v123, a0, v133, 0u64, 0u32);
				{ let i = words1(iota(0)); stj_u64(v123, v137, |j| (((cx.fp as u64).wrapping_add(9496)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
				v139 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11520)) as *const u32).add(16 * r))));
				v141 = i08d1e8b4b3dbcba5(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v123, splat64(a0 as u64), v133, v135, v139, add64(v30, splat64(32u64 as u64)));
				{ let i = words1(iota(0)); stj_u64(v123, v141, |j| (((cx.fp as u64).wrapping_add(9472)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
				v143 = ic8d36622270903c0(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v123, a0, a1, a2);
				v145 = ceq_r(v143, R([vdupq_n_u32(0); 1]));
				v146 = and_r(v123, v145);
				v147 = any(&v146);
				if v147 {
					'b19: {
						{ let i = words1(iota(0)); stj_u64(v146, splat64(65536u64 as u64), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						{ let i = words1(iota(0)); stj_u32(v146, splat(5u32 as u32), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v152 = v53;
						v153 = and_r(v146, v152);
						v154 = any(&v153);
						if v154 {
							v162 = lt64(v59, splat64(65536u64 as u64));
							v163 = bic_r(v153, v162);
							{ let i = words1(iota(0)); stj_u64(v153, bsl_w(v163, splat64(65536u64 as u64), v59), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
							{ let i = words1(iota(0)); stj_u32(v153, splat(7u32 as u32), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
							break 'b19;
						} else {
							break 'b19;
						}
					}
					v169 = ld_u32(((cx.fp as u64).wrapping_add(9512)) as *const u8, iota(0), 48);
					{ let i = words1(iota(0)); stj_u32(v146, orr_r(v169, splat(128u32 as u32)), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v172 = ld_u64(((cx.fp as u64).wrapping_add(9480)) as *const u8, iota(0), 48);
					{ let i = words1(iota(0)); stj_u64(v146, v172, |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(9472), &v146, 48);
					v175 = orr_r(v122, v146);
					v157 = v175;
					break 'b18;
				} else {
					v157 = v122;
					break 'b18;
				}
			}
			v158 = bic_r(v123, v157);
			v159 = any(&v158);
			if v159 {
				'b26: {
					v177 = ld_u64(((cx.fp as u64).wrapping_add(9496)) as *const u8, iota(0), 48);
					v178 = fla((cx.fp as u64).wrapping_add(13568), 4);
					v179 = ifb5bebc7e0029f73(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v158, splat64(a0 as u64), splat64(a1 as u64), a2, v133, v46, v177, v178);
					v180 = v53;
					v181 = bic_r(v158, v180);
					{ let i = words1(iota(0)); stj_u64(v158, bsl_w(v181, v179, v59), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v184 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(13568)) as *const u32).add(16 * r))));
					{ let i = words1(iota(0)); stj_u32(v158, bsl_r(v181, v184, splat(7u32 as u32)), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v187 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11264)) as *const u32).add(16 * r))));
					v189 = cne_r(v187, splat(0u32 as u32));
					v190 = and_r(v158, v189);
					v191 = any(&v190);
					if v191 {
						'b27: {
							v194 = ld_u64(((cx.fp as u64).wrapping_add(9480)) as *const u8, iota(0), 48);
							v196 = lt64(splat64(65536u64 as u64), v194);
							v197 = and_r(v190, v196);
							v198 = any(&v197);
							if v198 {
								{ let i = words1(iota(0)); stj_u64(v197, splat64(65536u64 as u64), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
								break 'b27;
							} else {
								break 'b27;
							}
						}
						v212 = ld_u32(((cx.fp as u64).wrapping_add(9512)) as *const u8, iota(0), 48);
						{ let i = words1(iota(0)); stj_u32(v190, orr_r(v212, splat(128u32 as u32)), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						break 'b26;
					} else {
						break 'b26;
					}
				}
				'b30: {
					v201 = ld_u64(((cx.fp as u64).wrapping_add(9480)) as *const u8, iota(0), 48);
					{ let i = words1(iota(0)); stj_u64(v158, v201, |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v203 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11264)) as *const u32).add(16 * r))));
					v205 = cne_r(v203, splat(0u32 as u32));
					v206 = bic_r(v158, v205);
					v207 = any(&v206);
					if v207 {
						v216 = i78e8debb3383faab(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v206, a0, a1, a2, a3, v179);
						v217 = bsl_w(v206, v216, splat64(18446744073709551615u64 as u64));
						v220 = v217;
						break 'b30;
					} else {
						v220 = splat64(18446744073709551615u64 as u64);
						break 'b30;
					}
				}
				'b33: {
					v222 = ne64(v220, splat64(18446744073709551615u64 as u64));
					v223 = and_r(v158, v222);
					v224 = any(&v223);
					if v224 {
						{ let i = words1(iota(0)); stj_u64(v223, v220, |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						break 'b33;
					} else {
						break 'b33;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(9472), &v158, 48);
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
}

/// `wv_same`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i094a215e8671d04f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<1>, a8: R<1>, a9: R<1>, a10: R<1>, a11: u32, a12: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v21: u32;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: u32;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v53: R<1>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<1>;
	let mut v72: u32;
	'b3: {
		v1 = k;
		v21 = (((a6.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v25 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v21 as u32), a10), splat(0u32 as u32))));
		v28 = ld_u32((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v1, v25), 1);
		v29 = i390a73179e845c56(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a1, v28, a11);
		v30 = iab79d63128ad4b9e(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a1, a4, a6, a10, a11, a12);
		v31 = ceq_r(v30, a9);
		v32 = v31;
		v33 = and_r(v1, v32);
		v34 = any(&v33);
		if v34 {
			v36 = add_r(v29, splat(8u32 as u32));
			v39 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v33, v36), 1);
			v40 = add_r(a8, splat(8u32 as u32));
			v43 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v33, v40), 1);
			v45 = bsl_r(v33, ceq_r(v39, v43), v31);
			(v48, v49, v50) = (v1, 0u32, v45);
			break 'b3;
		} else {
			(v48, v49, v50) = (v1, 0u32, v31);
			break 'b3;
		}
	}
	'l3: loop {
		'b8: {
			v51 = any(&v48);
			if v51 {
				v55 = add_r(a8, splat(8u32 as u32));
				v58 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v48, v55), 1);
				v61 = and_r(clt_r(splat(v49 as u32), v58), v50);
				v62 = and_r(v48, v61);
				v63 = any(&v62);
				if v63 {
					v66 = ic8cae113eed056f4(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v62, a0, a1, a2, a3, a4, a5, a6, a7, a8, v49);
					v67 = ic8cae113eed056f4(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v62, a0, a1, a2, a3, a4, a5, a6, a10, v29, v49);
					v69 = bsl_r(v62, eq64(v66, v67), v50);
					if v63 {
						v72 = v49.wrapping_add(1u32);
						(v48, v49, v50) = (v62, v72, v69);
						continue 'l3;
					} else {
						v53 = v69;
						break 'b8;
					}
				} else {
					v53 = v50;
					break 'b8;
				}
			} else {
				v53 = v50;
				break 'b8;
			}
		}
		return v53;
	}
}

/// `probe_next`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i096b3a91dd643407(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v4: R<1>;
	let mut v23: u32;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v111: R<1>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v179: bool;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v184: R<2>;
	let mut v185: R<1>;
	let mut v186: R<2>;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v137: R<2>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v134: R<1>;
	let mut v194: R<2>;
	let mut v195: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v151: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v204: R<2>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v211: R<1>;
	let mut v418: R<2>;
	let mut v419: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: bool;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v158: R<2>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v212: bool;
	let mut v429: R<1>;
	let mut v166: R<1>;
	let mut v214: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v222: R<1>;
	let mut v242: R<1>;
	let mut v244: R<2>;
	let mut v246: R<1>;
	let mut v251: R<1>;
	let mut v254: R<1>;
	let mut v223: R<1>;
	let mut v226: R<2>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v233: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v255: bool;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v257: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v265: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v303: R<1>;
	let mut v306: R<1>;
	let mut v297: R<1>;
	let mut v268: R<2>;
	let mut v270: R<1>;
	let mut v272: R<2>;
	let mut v274: R<1>;
	let mut v276: R<2>;
	let mut v277: R<1>;
	let mut v278: R<2>;
	let mut v280: R<1>;
	let mut v283: R<1>;
	let mut v266: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v284: R<1>;
	let mut v286: R<1>;
	let mut v311: R<1>;
	let mut v313: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: bool;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v330: R<2>;
	let mut v332: R<2>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: bool;
	let mut v340: R<1>;
	let mut v345: R<1>;
	let mut v346: R<2>;
	let mut v348: R<2>;
	let mut v350: R<1>;
	let mut v353: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: bool;
	let mut v354: R<1>;
	let mut v357: R<2>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: bool;
	let mut v364: R<1>;
	let mut v370: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: bool;
	let mut v373: R<1>;
	let mut v376: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: bool;
	let mut v386: R<2>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: bool;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v400: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: bool;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v407: R<2>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: bool;
	let mut v415: R<1>;
	'b4: {
		v2 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v23 = 0u32;
		v32 = (l64(a0)[first(&v2) & 15] as u64);
		v34 = eq64(a0, splat64(v32 as u64));
		v35 = bic_r(v2, v34);
		v36 = any(&v35);
		if v36 {
			(v43, v44, v45) = (v2, v4, splat(v23 as u32));
			'l3: loop {
				(v47, v48, v49) = (v43, v44, v45);
				'l5: loop {
					'b10: {
						v50 = any(&v47);
						if v50 {
							v56 = lda_u32(add64(a0, splat64(320u64 as u64)), v47);
							v57 = ceq_r(v56, splat(3u32 as u32));
							v58 = v57;
							v59 = and_r(v47, v58);
							v60 = add64(a0, splat64(328u64 as u64));
							v61 = lda_u32(v60, v59);
							v64 = and_r(v57, cne_r(v61, splat(0u32 as u32)));
							v65 = and_r(v47, v64);
							v66 = any(&v65);
							if v66 {
								'b17: {
									v69 = lda_u32(v60, v65);
									v70 = sub_r(v69, splat(1u32 as u32));
									v71 = add64(a0, splat64(184u64 as u64));
									v73 = lda_u32(add64(v71, splat64(44u64 as u64)), v65);
									v74 = add_r(v73, v70);
									v75 = lda_u64(v71, v65);
									v77 = lda_u64(add64(a0, splat64(344u64 as u64)), v65);
									v83 = lda_u32(add64(v75, add64(v77, cat_w(mul_r(splat(4u32 as u32), v70), R([vdupq_n_u32(0); 1])))), v65);
									sta_u32(v60, v65, v83);
									v86 = lda_u32(add64(a0, splat64(304u64 as u64)), v65);
									v87 = i1b6bbff8ee019c02(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v65, a0, v71, v74, v86);
									v88 = cne_r(v87, splat((0i64 as i32) as u32));
									v89 = v88;
									v90 = bic_r(v65, v89);
									v91 = any(&v90);
									if v91 {
										'b20: {
											v94 = fla((cx.fp as u64).wrapping_add(1792), 80);
											cpy(at((cx.fp as u64).wrapping_add(1792), iota(0), 80), l64(v71), &v90, 80);
											v96 = add64(a0, splat64(352u64 as u64));
											v97 = lda_u32(v96, v90);
											v98 = cne_r(v97, splat(4294967295u32 as u32));
											v99 = v98;
											v100 = and_r(v90, v99);
											v101 = any(&v100);
											if v101 {
												v111 = lda_u32(v96, v100);
												v112 = i7631a73f57b38a11(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v100, v94, v74, v111);
												v114 = lda_u64(add64(a0, splat64(360u64 as u64)), v100);
												v116 = bsl_r(v100, ge64s(v112, v114), v98);
												v119 = v116;
												break 'b20;
											} else {
												v119 = v98;
												break 'b20;
											}
										}
										v120 = bsl_r(v90, v119, v88);
										v104 = v120;
										break 'b17;
									} else {
										v104 = v88;
										break 'b17;
									}
								}
								'b29: {
									v105 = v104;
									v106 = and_r(v65, v105);
									v107 = bic_r(v65, v106);
									v108 = bic_r(v107, v48);
									v109 = any(&v108);
									if v109 {
										'b35: {
											v123 = lda_u32(add64(a0, splat64(308u64 as u64)), v108);
											v125 = lda_u32(add64(a0, splat64(312u64 as u64)), v108);
											v126 = i55d8bdc1c4f1d9fc(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v108, a0, v123, v125, v71, v74);
											v127 = v126;
											v128 = and_r(v108, v127);
											v129 = any(&v128);
											if v129 {
												'b40: {
													v137 = lda_u64(add64(v71, splat64(72u64 as u64)), v128);
													v139 = ne64(v137, splat64(0u64 as u64));
													v140 = and_r(v128, v139);
													v141 = any(&v140);
													if v141 {
														{ let a = l64(add64(v137, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 16]; let b = bits(&v140); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
														break 'b40;
													} else {
														break 'b40;
													}
												}
												v154 = bsl_r(v128, v74, v49);
												v155 = orr_r(v48, v128);
												(v144, v145) = (v155, v154);
												break 'b35;
											} else {
												(v144, v145) = (v48, v49);
												break 'b35;
											}
										}
										v146 = bic_r(v108, v106);
										v147 = bic_r(v146, v144);
										v148 = any(&v147);
										if v148 {
											v158 = lda_u64(add64(v71, splat64(72u64 as u64)), v147);
											v160 = ne64(v158, splat64(0u64 as u64));
											v161 = and_r(v147, v160);
											v162 = any(&v161);
											if v162 {
												{ let a = l64(add64(v158, splat64(8u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 16]; let b = bits(&v161); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
												(v132, v133) = (v144, v145);
												break 'b29;
											} else {
												(v132, v133) = (v144, v145);
												break 'b29;
											}
										} else {
											(v132, v133) = (v144, v145);
											break 'b29;
										}
									} else {
										(v132, v133) = (v48, v49);
										break 'b29;
									}
								}
								v134 = bic_r(v65, v132);
								(v47, v48, v49) = (v134, v132, v133);
								continue 'l5;
							} else {
								break 'b10;
							}
						} else {
							break 'b10;
						}
					}
					'b19: {
						v52 = bic_r(v43, v48);
						v53 = any(&v52);
						if v53 {
							(v176, v177, v178) = (v52, v48, v49);
							'l18: loop {
								'b32: {
									v179 = any(&v176);
									if v179 {
										v184 = add64(a0, splat64(328u64 as u64));
										v185 = lda_u32(v184, v176);
										v186 = add64(a0, splat64(332u64 as u64));
										v187 = lda_u32(v186, v176);
										v189 = clt_r(v185, v187);
										v190 = and_r(v176, v189);
										v191 = any(&v190);
										if v191 {
											'b43: {
												v194 = add64(a0, splat64(320u64 as u64));
												v195 = lda_u32(v194, v190);
												v197 = ceq_r(v195, splat(1u32 as u32));
												v198 = and_r(v190, v197);
												v199 = bic_r(v190, v197);
												v200 = any(&v198);
												if v200 {
													v204 = lda_u64(add64(a0, splat64(184u64 as u64)), v198);
													v206 = lda_u32(add64(a0, splat64(324u64 as u64)), v198);
													v207 = lda_u32(v184, v198);
													v208 = ie83b575fa755051b(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v198, v204, 0u32, v206, v207);
													v211 = v208;
													break 'b43;
												} else {
													v211 = splat(v23 as u32);
													break 'b43;
												}
											}
											'b52: {
												v212 = any(&v199);
												if v212 {
													'b53: {
														v214 = lda_u32(v194, v199);
														v216 = ceq_r(v214, splat(4u32 as u32));
														v217 = and_r(v199, v216);
														v218 = bic_r(v199, v216);
														v219 = any(&v217);
														if v219 {
															v242 = lda_u32(v184, v217);
															v244 = lda_u64(add64(a0, splat64(184u64 as u64)), v217);
															v246 = lda_u32(add64(a0, splat64(340u64 as u64)), v217);
															v251 = lda_u32(add64(v244, cat_w(add_r(v246, mul_r(splat(4u32 as u32), v242)), R([vdupq_n_u32(0); 1]))), v217);
															v254 = v251;
															break 'b53;
														} else {
															v254 = splat(v23 as u32);
															break 'b53;
														}
													}
													'b63: {
														v255 = any(&v218);
														if v255 {
															'b65: {
																v257 = lda_u32(v194, v218);
																v259 = ceq_r(v257, splat(5u32 as u32));
																v260 = and_r(v218, v259);
																v261 = bic_r(v218, v259);
																v262 = any(&v260);
																if v262 {
																	v268 = add64(a0, splat64(184u64 as u64));
																	v270 = lda_u32(add64(v268, splat64(44u64 as u64)), v260);
																	v272 = lda_u64(add64(v268, splat64(32u64 as u64)), v260);
																	v274 = lda_u32(add64(a0, splat64(340u64 as u64)), v260);
																	v276 = add64(v272, cat_w(v274, R([vdupq_n_u32(0); 1])));
																	v277 = lda_u32(v184, v260);
																	v278 = i0ea02c08da40df1b(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v260, v276, v277);
																	v280 = add_r(v270, (lo::<1, 2>(v278)));
																	v283 = v280;
																	break 'b65;
																} else {
																	v283 = splat(v23 as u32);
																	break 'b65;
																}
															}
															v284 = lda_u32(v184, v261);
															v286 = bsl_r(v218, bsl_r(v261, v284, v283), v254);
															v265 = v286;
															break 'b63;
														} else {
															v265 = v254;
															break 'b63;
														}
													}
													v266 = bsl_r(v199, v265, v211);
													v222 = v266;
													break 'b52;
												} else {
													v222 = v211;
													break 'b52;
												}
											}
											'b60: {
												v223 = lda_u32(v184, v190);
												sta_u32(v184, v190, add_r(v223, splat(1u32 as u32)));
												v226 = add64(a0, splat64(184u64 as u64));
												v228 = lda_u32(add64(v226, splat64(44u64 as u64)), v190);
												v229 = clt_r(v222, v228);
												v230 = v229;
												v231 = bic_r(v190, v230);
												v233 = lda_u32(add64(v226, splat64(48u64 as u64)), v231);
												v236 = orr_r(v229, cge_r(v222, v233));
												v237 = and_r(v190, v236);
												v238 = bic_r(v190, v237);
												v239 = bic_r(v238, v177);
												v240 = any(&v239);
												if v240 {
													'b64: {
														v288 = lda_u32(v194, v239);
														v289 = ceq_r(v288, splat(0u32 as u32));
														v290 = v289;
														v291 = and_r(v239, v290);
														v292 = any(&v291);
														if v292 {
															v300 = lda_u32(add64(a0, splat64(336u64 as u64)), v291);
															v301 = i1b6bbff8ee019c02(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v291, a0, v226, v222, v300);
															v303 = bsl_r(v291, cne_r(v301, splat((0i64 as i32) as u32)), v289);
															v306 = v303;
															break 'b64;
														} else {
															v306 = v289;
															break 'b64;
														}
													}
													'b68: {
														v307 = v306;
														v308 = and_r(v239, v307);
														v309 = any(&v308);
														if v309 {
															v311 = lda_u32(v186, v308);
															sta_u32(v184, v308, v311);
															v313 = orr_r(v237, v308);
															v316 = v313;
															break 'b68;
														} else {
															v316 = v237;
															break 'b68;
														}
													}
													v317 = bic_r(v239, v316);
													v318 = bic_r(v317, v177);
													v319 = any(&v318);
													if v319 {
														'b75: {
															v322 = lda_u32(add64(a0, splat64(304u64 as u64)), v318);
															v323 = i1b6bbff8ee019c02(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v318, a0, v226, v222, v322);
															v324 = cne_r(v323, splat((0i64 as i32) as u32));
															v325 = v324;
															v326 = bic_r(v318, v325);
															v327 = any(&v326);
															if v327 {
																'b76: {
																	v330 = fla((cx.fp as u64).wrapping_add(1792), 80);
																	cpy(at((cx.fp as u64).wrapping_add(1792), iota(0), 80), l64(v226), &v326, 80);
																	v332 = add64(a0, splat64(352u64 as u64));
																	v333 = lda_u32(v332, v326);
																	v334 = cne_r(v333, splat(4294967295u32 as u32));
																	v335 = v334;
																	v336 = and_r(v326, v335);
																	v337 = any(&v336);
																	if v337 {
																		v345 = lda_u32(v332, v336);
																		v346 = i7631a73f57b38a11(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v336, v330, v222, v345);
																		v348 = lda_u64(add64(a0, splat64(360u64 as u64)), v336);
																		v350 = bsl_r(v336, ge64s(v346, v348), v334);
																		v353 = v350;
																		break 'b76;
																	} else {
																		v353 = v334;
																		break 'b76;
																	}
																}
																v354 = bsl_r(v326, v353, v324);
																v340 = v354;
																break 'b75;
															} else {
																v340 = v324;
																break 'b75;
															}
														}
														'b81: {
															v341 = v340;
															v342 = and_r(v318, v341);
															v343 = any(&v342);
															if v343 {
																'b82: {
																	v357 = lda_u64(add64(v226, splat64(72u64 as u64)), v342);
																	v359 = ne64(v357, splat64(0u64 as u64));
																	v360 = and_r(v342, v359);
																	v361 = any(&v360);
																	if v361 {
																		{ let a = l64(add64(v357, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 16]; let b = bits(&v360); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
																		break 'b82;
																	} else {
																		break 'b82;
																	}
																}
																v373 = orr_r(v316, v342);
																v364 = v373;
																break 'b81;
															} else {
																v364 = v316;
																break 'b81;
															}
														}
														v365 = bic_r(v318, v364);
														v366 = bic_r(v365, v177);
														v367 = any(&v366);
														if v367 {
															'b89: {
																v376 = lda_u32(add64(a0, splat64(308u64 as u64)), v366);
																v378 = lda_u32(add64(a0, splat64(312u64 as u64)), v366);
																v379 = i55d8bdc1c4f1d9fc(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v366, a0, v376, v378, v226, v222);
																v380 = v379;
																v381 = and_r(v366, v380);
																v382 = any(&v381);
																if v382 {
																	'b90: {
																		v386 = lda_u64(add64(v226, splat64(72u64 as u64)), v381);
																		v388 = ne64(v386, splat64(0u64 as u64));
																		v389 = and_r(v381, v388);
																		v390 = any(&v389);
																		if v390 {
																			{ let a = l64(add64(v386, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 16]; let b = bits(&v389); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
																			break 'b90;
																		} else {
																			break 'b90;
																		}
																	}
																	v403 = bsl_r(v381, v222, v178);
																	v404 = orr_r(v177, v381);
																	(v393, v394) = (v404, v403);
																	break 'b89;
																} else {
																	(v393, v394) = (v177, v178);
																	break 'b89;
																}
															}
															v395 = bic_r(v366, v364);
															v396 = bic_r(v395, v393);
															v397 = any(&v396);
															if v397 {
																v407 = lda_u64(add64(v226, splat64(72u64 as u64)), v396);
																v409 = ne64(v407, splat64(0u64 as u64));
																v410 = and_r(v396, v409);
																v411 = any(&v410);
																if v411 {
																	{ let a = l64(add64(v407, splat64(8u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 16]; let b = bits(&v410); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
																	(v295, v296) = (v393, v394);
																	break 'b60;
																} else {
																	(v295, v296) = (v393, v394);
																	break 'b60;
																}
															} else {
																(v295, v296) = (v393, v394);
																break 'b60;
															}
														} else {
															(v295, v296) = (v177, v178);
															break 'b60;
														}
													} else {
														(v295, v296) = (v177, v178);
														break 'b60;
													}
												} else {
													(v295, v296) = (v177, v178);
													break 'b60;
												}
											}
											v297 = bic_r(v190, v295);
											(v176, v177, v178) = (v297, v295, v296);
											continue 'l18;
										} else {
											break 'b32;
										}
									} else {
										break 'b32;
									}
								}
								v181 = bic_r(v52, v177);
								v182 = any(&v181);
								if v182 {
									v418 = add64(a0, splat64(316u64 as u64));
									v419 = lda_u32(v418, v181);
									v421 = ceq_r(v419, splat(4294967295u32 as u32));
									v422 = and_r(v181, v421);
									v423 = bsl_r(v422, splat(4294967295u32 as u32), v178);
									v424 = orr_r(v177, v422);
									v425 = bic_r(v181, v424);
									v426 = any(&v425);
									if v426 {
										v429 = lda_u32(v418, v425);
										i4a5ec610bc7d6696(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v425, a0, v429);
										(v171, v172) = (v424, v423);
										break 'b19;
									} else {
										(v171, v172) = (v424, v423);
										break 'b19;
									}
								} else {
									(v171, v172) = (v177, v178);
									break 'b19;
								}
							}
						} else {
							(v171, v172) = (v48, v49);
							break 'b19;
						}
					}
					v173 = bic_r(v43, v171);
					v174 = any(&v173);
					if v174 {
						(v43, v44, v45) = (v173, v171, v172);
						continue 'l3;
					} else {
						v41 = v172;
						break 'b4;
					}
				}
			}
		} else {
			v39 = i3eba030564ed1135(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v32);
			v41 = v39;
			break 'b4;
		}
	}
	return v41;
}

/// `sk_register`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i09a001baea42c96c(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u8 {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v10: u8;
	let mut v12: u32;
	let mut v13: R<1>;
	let mut v14: u8;
	let mut v15: u64;
	let mut v22: u32;
	let mut v27: u8;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: u8;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: u32;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v10 = 0u8;
	(v12, v13, v14) = (32u32, v5, v10);
	'l1: loop {
		'b4: {
			v15 = a0.wrapping_add(51536u64);
			v22 = (((v15.wrapping_add((((a1.wrapping_mul(32u32).wrapping_add(v12).wrapping_sub(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v22 > 0u32)) {
				v27 = (v12 as u8);
				v28 = orr_r(v13, v1);
				(v31, v32) = (v28, v27);
				break 'b4;
			} else {
				(v31, v32) = (v13, v14);
				break 'b4;
			}
		}
		'b9: {
			v33 = bic_r(v1, v31);
			v34 = any(&v33);
			if v34 {
				v36 = v12.wrapping_sub(1u32);
				if v34 {
					if ((v36 > 0u32)) {
						(v12, v13, v14) = (v36, v31, v32);
						continue 'l1;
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
		return (if any(&v33) { 0u8 } else { v32 });
	}
}

/// `wv_settled`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i09ec9fffa5d2d06a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) -> u32 {
	let mut v0: R<1>;
	let mut v17: u32;
	let mut v23: u32;
	let mut v30: u32;
	let mut v36: u32;
	let mut v46: u32;
	let mut v48: bool;
	let mut v50: bool;
	let mut v58: bool;
	let mut v56: bool;
	let mut v66: bool;
	let mut v69: bool;
	let mut v63: bool;
	let mut v61: bool;
	let mut v76: u32;
	let mut v77: bool;
	let mut v80: bool;
	let mut v64: i32;
	let mut v52: i32;
	let mut v81: i32;
	let mut v83: u32;
	'b3: {
		v0 = k;
		v17 = 8u32.wrapping_mul(a2);
		v23 = (((a1.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v17.wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v30 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v23).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v36 = (((a1.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v17.wrapping_add(5u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v30 == 4294967295u32)) {
			v46 = 4294967295u32;
			break 'b3;
		} else {
			if ((v30.checked_div(8u32).unwrap_or(0) != a3)) {
				v46 = 4294967295u32;
				break 'b3;
			} else {
				'b20: {
					if ((a4 == 4u32)) {
						'b12: {
							v48 = (v36 == 5u32);
							if v48 {
								v58 = v48;
								break 'b12;
							} else {
								v56 = (v36 == 6u32);
								v58 = v56;
								break 'b12;
							}
						}
						'b18: {
							if v58 {
								v63 = v58;
								break 'b18;
							} else {
								v61 = (v36 == 7u32);
								v63 = v61;
								break 'b18;
							}
						}
						v64 = (v63 as i32);
						v52 = v64;
						break 'b20;
					} else {
						'b13: {
							v50 = (a4 == 3u32);
							if v50 {
								v66 = (v36 == 0u32);
								v69 = v66;
								break 'b13;
							} else {
								v69 = v50;
								break 'b13;
							}
						}
						'b19: {
							if v69 {
								v76 = (((a1.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v17.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
								v77 = (v76 == 0u32);
								v80 = v77;
								break 'b19;
							} else {
								v80 = v69;
								break 'b19;
							}
						}
						v81 = (v80 as i32);
						v52 = v81;
						break 'b20;
					}
				}
				if ((v52 != 0)) {
					v83 = v30.checked_rem(8u32).unwrap_or(0);
					v46 = v83;
					break 'b3;
				} else {
					v46 = 4294967295u32;
					break 'b3;
				}
			}
		}
	}
	return v46;
}

/// `clif_tape_first_child`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a0244a36a5694e4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v15: u32;
	let mut v18: R<1>;
	let mut v27: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	'b3: {
		v0 = k;
		v15 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v15 == 17u32)) {
			v18 = ia7300ad2ad410409(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v27 = v18;
			break 'b3;
		} else {
			v20 = i726bf1cdc5bc8708(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, a0, a1, a2, a3);
			v22 = cgt_r(v20, splat(1u32 as u32));
			v23 = bic_r(v0, v22);
			v25 = bsl_r(v23, splat(4294967295u32 as u32), add_r(a3, splat(1u32 as u32)));
			v27 = v25;
			break 'b3;
		}
	}
	return v27;
}

/// `wv_xfits`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a23a57186bb8ca3(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v9: R<1>;
	let mut v18: bool;
	let mut v20: u64;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v47: u32;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v32: R<1>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v101: u32;
	v2 = k;
	v9 = R([vdupq_n_u32(0); 1]);
	v18 = false;
	v20 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v22 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	(v24, v25, v26, v27) = (v2, 0u32, splat(if v18 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v28 = any(&v24);
			if v28 {
				v35 = add_r(a1, splat(8u32 as u32));
				v38 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v24, v35), 1);
				v40 = clt_r(splat(v25 as u32), v38);
				v41 = and_r(v24, v40);
				v42 = any(&v41);
				if v42 {
					'b9: {
						v47 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v25)));
						v48 = add_r(a1, splat(v47 as u32));
						v51 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v41, v48), 1);
						v53 = ceq_r(v51, splat(3u32 as u32));
						v54 = and_r(v41, v53);
						v55 = bic_r(v41, v53);
						v56 = any(&v54);
						if v56 {
							v59 = i441690e975403f88(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v54, a0, v22, a2, a3, a4, v25);
							v60 = add_r(v48, splat(4u32 as u32));
							v63 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v54, v60), 1);
							v66 = i8b0a82dc767b553f(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v54, a0, v22, a2, a3, a4, and_r(R(core::array::from_fn(|r| vshlq_u32(v63.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
							v68 = ne64(v59, v66);
							v69 = and_r(v54, v68);
							v70 = bsl_r(v69, splat(if false { u32::MAX } else { 0 }), v26);
							v71 = orr_r(v27, v69);
							(v74, v75) = (v70, v71);
							break 'b9;
						} else {
							(v74, v75) = (v26, v27);
							break 'b9;
						}
					}
					'b14: {
						v76 = any(&v55);
						if v76 {
							'b15: {
								v78 = i25a595272d425bad(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v55, a0, a1, v25);
								v79 = v78;
								v80 = and_r(v55, v79);
								v81 = any(&v80);
								if v81 {
									v89 = i441690e975403f88(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v80, a0, v22, a2, a3, a4, v25);
									v90 = i02e5b599ffde7596(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v80, a0, a1, v25);
									v92 = bsl_r(v80, ne64(v89, v90), v78);
									v95 = v92;
									break 'b15;
								} else {
									v95 = v78;
									break 'b15;
								}
							}
							v96 = v95;
							v97 = and_r(v55, v96);
							v98 = bsl_r(v97, splat(if false { u32::MAX } else { 0 }), v74);
							v99 = orr_r(v75, v97);
							(v84, v85) = (v99, v98);
							break 'b14;
						} else {
							(v84, v85) = (v75, v74);
							break 'b14;
						}
					}
					v86 = bic_r(v41, v84);
					v87 = any(&v86);
					if v87 {
						v101 = v25.wrapping_add(1u32);
						(v24, v25, v26, v27) = (v86, v101, v85, v84);
						continue 'l1;
					} else {
						(v30, v31) = (v84, v85);
						break 'b6;
					}
				} else {
					(v30, v31) = (v27, v26);
					break 'b6;
				}
			} else {
				(v30, v31) = (v27, v26);
				break 'b6;
			}
		}
		v32 = bic_r(v2, v30);
		return bsl_r(v32, splat(if true { u32::MAX } else { 0 }), v31);
	}
}

/// `enc_form`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a434c283a47f86e(cx: Cx, k: R<1>, a0: u32, a1: i64, a2: i64) -> i64 {
	let mut v2: R<1>;
	let mut v16: i64;
	let mut v18: i64;
	let mut v22: i64;
	let mut v26: u64;
	let mut v29: i64;
	let mut v34: u64;
	let mut v38: i64;
	let mut v40: i64;
	let mut v42: i64;
	'b3: {
		v2 = k;
		if ((a0 == 0u32)) {
			v16 = a1;
			break 'b3;
		} else {
			if ((a0 == 1u32)) {
				v18 = a1.wrapping_shr((18i64 as i64) as u32);
				v16 = v18;
				break 'b3;
			} else {
				if ((a0 == 2u32)) {
					v22 = (a1 & (262143i64 as i64));
					v16 = v22;
					break 'b3;
				} else {
					if ((a0 == 3u32)) {
						v26 = (a1 as u64);
						v29 = (v26.wrapping_sub(((a2 as u64))) as i64);
						v16 = v29;
						break 'b3;
					} else {
						if ((a0 == 4u32)) {
							v34 = (a1.wrapping_shr((18i64 as i64) as u32) as u64);
							v38 = (v34.wrapping_sub(((a2.wrapping_shr((18i64 as i64) as u32) as u64))) as i64);
							v16 = v38;
							break 'b3;
						} else {
							v40 = (a1 & (262143i64 as i64));
							v42 = v40.wrapping_sub(((a2 & (262143i64 as i64))));
							v16 = v42;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v16;
}

/// `probe_val`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a775f564e9080ec(cx: Cx, k: R<1>, a0: R<2>, a1: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v28: i64;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v38: R<2>;
	let mut v36: R<2>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v70: R<2>;
	let mut v72: u64;
	let mut v76: R<2>;
	let mut v77: R<2>;
	'b5: {
		v2 = k;
		v15 = (l64(a0)[first(&v2) & 15] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v2, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v21 = add64(a0, splat64(176u64 as u64));
				v22 = lda_u64(v21, v2);
				v24 = eq64(v22, splat64(0u64 as u64));
				v25 = and_r(v2, v24);
				if ((a1 == 0u32)) {
					v33 = lda_u64(add64(a0, splat64(264u64 as u64)), v25);
					v38 = v33;
					break 'b6;
				} else {
					v36 = lda_u64(add64(a0, splat64(272u64 as u64)), v25);
					v38 = v36;
					break 'b6;
				}
			}
			v39 = bic_r(v2, v25);
			v40 = any(&v39);
			if v40 {
				'b11: {
					v42 = add64(a0, splat64(300u64 as u64));
					v43 = lda_u32(v42, v39);
					v45 = cne_r(v43, splat(4294967295u32 as u32));
					v46 = and_r(v39, v45);
					v47 = any(&v46);
					if v47 {
						v50 = lda_u64(v21, v46);
						v51 = lda_u32(v42, v46);
						v56 = lda_u64(add64(v50, cat_w(add_r(v51, splat(8u32.wrapping_mul(a1) as u32)), R([vdupq_n_u32(0); 1]))), v46);
						v57 = bsl_w(v46, v56, v38);
						v58 = orr_r(v25, v46);
						(v61, v62) = (v58, v57);
						break 'b11;
					} else {
						(v61, v62) = (v25, v38);
						break 'b11;
					}
				}
				v63 = bic_r(v39, v61);
				v64 = any(&v63);
				if v64 {
					v66 = lda_u64(v21, v63);
					v68 = lda_u32(add64(a0, splat64(296u64 as u64)), v63);
					v70 = lda_u64(add64(a0, splat64(288u64 as u64)), v63);
					v72 = (4u32.wrapping_mul(a1) as u64);
					v76 = i83065181902e7d68(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v63, v66, v68, and_r((lo::<1, 2>(shr64(v70, (v72 as u32) % 64))), splat(15u32 as u32)));
					v77 = bsl_w(v63, v76, v62);
					v30 = v77;
					break 'b5;
				} else {
					v30 = v62;
					break 'b5;
				}
			} else {
				v30 = v38;
				break 'b5;
			}
		} else {
			v28 = i353b3e71095f28a5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v15, a1);
			v30 = splat64(v28 as u64);
			break 'b5;
		}
	}
	return v30;
}

/// `wv_val`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a7e5a3370cf2f69(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v10: i64;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v40: R<1>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	'b3: {
		v1 = k;
		v10 = 0i64;
		v15 = lda_u32(add64(a0, cat_w(a5, R([vdupq_n_u32(0); 1]))), v1);
		v17 = ceq_r(v15, splat(2u32 as u32));
		v18 = and_r(v1, v17);
		v19 = bic_r(v1, v17);
		v20 = any(&v18);
		if v20 {
			v25 = lda_u32(add64(a0, cat_w(add_r(a5, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v18);
			v26 = i545f1d6b434064a0(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v18, a0, a1, a2, a3, a4, v25);
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat64(v10 as u64);
			break 'b3;
		}
	}
	'b6: {
		v30 = any(&v19);
		if v30 {
			v35 = lda_u32(add64(a0, cat_w(add_r(a5, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v19);
			v36 = cat_w(v35, R([vdupq_n_u32(0); 1]));
			v40 = lda_u32(add64(a0, cat_w(add_r(a5, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v19);
			v45 = bsl_w(v19, orr_r(v36, shl64(cat_w(v40, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v29);
			v48 = v45;
			break 'b6;
		} else {
			v48 = v29;
			break 'b6;
		}
	}
	return v48;
}

/// `merge_sketch_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a93ab6c82bac6dc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v7: R<1>;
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
	let mut v79: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v105: R<1>;
	let mut v102: u32;
	let mut v103: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v109: u32;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v129: R<1>;
	let mut v130: R<2>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v119: R<1>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(8704);
	v54 = (cx.fp as u64).wrapping_add(14336);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(56832);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, a5, a3, a29);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v79 = a29.wrapping_sub(v63);
			v81 = ceq_r(a30, splat(0u32 as u32));
			v82 = and_r(v7, v81);
			v83 = any(&v82);
			if v83 {
				'b8: {
					v85 = a27.wrapping_add(0u64);
					v90 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v91 = (v79 >= v90);
					if v91 {
						v105 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v102 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v103 = (v102 != 0u32);
							if v103 {
								v118 = splat(if v103 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v114 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v116 = bsl_r(v82, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
								v118 = v116;
								break 'b13;
							}
						}
						v119 = bsl_r(v82, v118, splat(if v91 { u32::MAX } else { 0 }));
						v105 = v119;
						break 'b8;
					}
				}
				v106 = v105;
				v107 = bic_r(v82, v106);
				v109 = (words1(bsl_r(v107, splat(0u32 as u32), splat(1u32 as u32)))[first(&v82) & 15] as u32);
				(((v85 as u64)) as *mut u32).write_unaligned(v109);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v96 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v97 = (v96 != 0u32);
		if v97 {
			return ;
		} else {
			v122 = fla((cx.fp as u64).wrapping_add(20992), 216);
			v123 = fla((cx.fp as u64).wrapping_add(27904), 216);
			i730500f4f1d11f52(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, v53, v67, v70, false);
			v125 = fla((cx.fp as u64).wrapping_add(59904), 216);
			cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(59904), &v7, 216);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27904), &v7, 216);
			v129 = ld_u32(((cx.fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v130 = fla((cx.fp as u64).wrapping_add(34816), 64);
			v131 = v67.wrapping_add(4u64);
			v132 = (((v131 as u64)) as *const u32).read_unaligned();
			v133 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, v53, v132);
			v134 = fla((cx.fp as u64).wrapping_add(36864), 64);
			i6ffc1a6bd12ee7a2(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, v133, v129);
			v136 = fla((cx.fp as u64).wrapping_add(43008), 64);
			cpyb((cx.fp as u64).wrapping_add(36864), (cx.fp as u64).wrapping_add(43008), &v7, 64);
			cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(36864), &v7, 64);
			v139 = (((v131 as u64)) as *const u32).read_unaligned();
			v140 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, v53, v139);
			v142 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v143 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, v53, v142);
			if08bbef71cdda1e7(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, v122, v140, v143, v79, a30, a31, a27, a28, v78);
			return ;
		}
	}
}


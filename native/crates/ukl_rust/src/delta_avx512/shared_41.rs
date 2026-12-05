//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `merge_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa1c808889e8b775(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = if76af3583975c8dd(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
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
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words1(v136)[first(&v53) & 15] as u32);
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

/// `text_utf8`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa45e6f66488ab1c(cx: Cx, k: R<1>, a0: u32, a1: u64) -> u32 {
	let mut v6: R<1>;
	let mut v26: u32;
	let mut v29: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v52: u32;
	let mut v57: u32;
	let mut v62: u32;
	'b3: {
		v6 = k;
		if ((a0 < 128u32)) {
			(((a1 as u64)) as *mut u32).write_unaligned(a0);
			v26 = 1u32;
			break 'b3;
		} else {
			if ((a0 < 2048u32)) {
				v29 = (192u32 | a0.wrapping_shr(6u32 as u32));
				(((a1 as u64)) as *mut u32).write_unaligned(((v29 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(8u32 as u32)))));
				v26 = 2u32;
				break 'b3;
			} else {
				if ((a0 < 65536u32)) {
					v39 = (224u32 | a0.wrapping_shr(12u32 as u32));
					v44 = (v39 | (((128u32 | ((a0.wrapping_shr(6u32 as u32) & 63u32)))).wrapping_shl(8u32 as u32)));
					(((a1 as u64)) as *mut u32).write_unaligned(((v44 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(16u32 as u32)))));
					v26 = 3u32;
					break 'b3;
				} else {
					v52 = (240u32 | a0.wrapping_shr(18u32 as u32));
					v57 = (v52 | (((128u32 | ((a0.wrapping_shr(12u32 as u32) & 63u32)))).wrapping_shl(8u32 as u32)));
					v62 = (v57 | (((128u32 | ((a0.wrapping_shr(6u32 as u32) & 63u32)))).wrapping_shl(16u32 as u32)));
					(((a1 as u64)) as *mut u32).write_unaligned(((v62 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(24u32 as u32)))));
					v26 = 4u32;
					break 'b3;
				}
			}
		}
	}
	return v26;
}

/// `rr_number`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa6384c156f9fca3(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64) -> R<1> {
	let mut v5: R<1>;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v58: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v90: R<1>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v103: R<2>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v134: R<2>;
	let mut v138: R<1>;
	'b5: {
		v5 = k;
		v17 = ie6363aa8e783b80b(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v5, a0, a1);
		v20 = cne_r(and_r(v17, splat(65535u32 as u32)), splat(44u32 as u32));
		v21 = and_r(v5, v20);
		v22 = bic_r(v5, v21);
		v23 = any(&v22);
		if v23 {
			v25 = fla((cx.fp as u64).wrapping_add(768), 24);
			v26 = fla((cx.fp as u64).wrapping_add(1536), 24);
			i4e3fdd26b28b8fc7(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v22, a0, a1);
			v28 = fla((cx.fp as u64).wrapping_add(5632), 24);
			cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(5632), &v22, 24);
			cpyb((cx.fp as u64).wrapping_add(768), (cx.fp as u64).wrapping_add(1536), &v22, 24);
			v31 = fla((cx.fp as u64).wrapping_add(776), 24);
			v32 = ld_u32(((cx.fp as u64).wrapping_add(776)) as *const u8, iota(0), 24);
			v33 = fla((cx.fp as u64).wrapping_add(780), 24);
			v34 = ld_u32(((cx.fp as u64).wrapping_add(780)) as *const u8, iota(0), 24);
			v35 = clt_r(v32, v34);
			v36 = v35;
			v37 = and_r(v22, v36);
			v38 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 24);
			v39 = cat_w(v32, R([vdupq_n_u32(0); 1]));
			v41 = lda_u8(add64(v38, v39), v37);
			v44 = and_r(v35, ceq_r(v41, splat((45i64 as i32) as u32)));
			v45 = ld_u32(((cx.fp as u64).wrapping_add(780)) as *const u8, iota(0), 24);
			v46 = clt_r(v32, v45);
			v47 = v46;
			v48 = and_r(v22, v47);
			v49 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 24);
			v51 = lda_u8(add64(v49, v39), v48);
			v53 = ceq_r(v51, splat((45i64 as i32) as u32));
			v54 = v53;
			v55 = bic_r(v48, v54);
			v56 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 24);
			v58 = lda_u8(add64(v56, v39), v55);
			v63 = and_r(v46, orr_r(v53, ceq_r(v58, splat((43i64 as i32) as u32))));
			v64 = and_r(v22, v63);
			v66 = bsl_r(v64, add_r(v32, splat(1u32 as u32)), v32);
			v67 = ld_u32(((cx.fp as u64).wrapping_add(780)) as *const u8, iota(0), 24);
			v69 = ceq_r(v66, v67);
			v70 = and_r(v22, v69);
			v71 = orr_r(v21, v70);
			v72 = bic_r(v22, v71);
			v73 = any(&v72);
			if v73 {
				v78 = v44;
				v79 = bic_r(v72, v78);
				v80 = bsl_w(v79, splat64(9223372036854775807u64 as u64), splat64(9223372036854775808u64 as u64));
				(v83, v84, v85, v86, v87) = (v72, v66, splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v71);
				'l6: loop {
					'b11: {
						v88 = any(&v83);
						if v88 {
							v96 = ld_u32(((cx.fp as u64).wrapping_add(780)) as *const u8, iota(0), 24);
							v98 = clt_r(v84, v96);
							v99 = and_r(v83, v98);
							v100 = any(&v99);
							if v100 {
								v103 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 24);
								v106 = lda_u8(add64(v103, cat_w(v84, R([vdupq_n_u32(0); 1]))), v99);
								v108 = sub_r(v106, splat(48u32 as u32));
								v109 = cgt_r(v108, splat(9u32 as u32));
								v110 = v109;
								v111 = bic_r(v99, v110);
								v112 = cat_w(v108, R([vdupq_n_u32(0); 1]));
								v113 = sub64(v80, v112);
								v117 = orr_r(v109, lt64(({ let w0 = l64(v113); let w1 = l64(splat64(10u64 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as u64)) / ((w1[j] as u64))) as u64))) }), v85));
								v118 = and_r(v99, v117);
								v119 = bsl_r(v118, splat(if false { u32::MAX } else { 0 }), v86);
								v120 = orr_r(v87, v118);
								v121 = bic_r(v99, v120);
								v124 = bsl_w(v121, add64(mul64(v85, splat64(10u64 as u64)), v112), v85);
								v125 = any(&v121);
								if v125 {
									v129 = bsl_r(v121, add_r(v84, splat(1u32 as u32)), v84);
									(v83, v84, v85, v86, v87) = (v121, v129, v124, v119, v120);
									continue 'l6;
								} else {
									(v90, v91, v92) = (v120, v124, v119);
									break 'b11;
								}
							} else {
								(v90, v91, v92) = (v87, v85, v86);
								break 'b11;
							}
						} else {
							(v90, v91, v92) = (v87, v85, v86);
							break 'b11;
						}
					}
					v93 = bic_r(v72, v90);
					v94 = any(&v93);
					if v94 {
						v132 = bic_r(v93, v78);
						v134 = sub64(splat64(0u64 as u64), v91);
						(((a2 as u64)) as *mut i64).write_unaligned((l64(bsl_w(v132, v91, v134))[last(&v93)] as i64));
						v138 = bsl_r(v93, splat(if true { u32::MAX } else { 0 }), v92);
						v76 = v138;
						break 'b5;
					} else {
						v76 = v92;
						break 'b5;
					}
				}
			} else {
				v76 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v76 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v76;
}

/// `named_blocks_named_blocks`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa655c1b7a4bbd58(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(272);
		if ((v29 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v56 >= v61)) {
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
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v67 = iota(cx.lid0);
	v68 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	if227b9e55d01498f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `sk_varint`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa6ebe76bb7d75bf(cx: Cx, k: R<1>, a0: u64) -> u64 {
	let mut v3: R<1>;
	let mut v6: u64;
	let mut v7: R<1>;
	let mut v16: u8;
	let mut v18: R<1>;
	let mut v19: u8;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v25: u32;
	let mut v27: u32;
	let mut v35: u8;
	let mut v39: u8;
	let mut v37: bool;
	let mut v40: u32;
	let mut v42: u64;
	let mut v45: u64;
	let mut v46: u64;
	let mut v50: u64;
	let mut v51: u32;
	let mut v56: u8;
	let mut v57: u8;
	let mut v60: u64;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: u64;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: u32;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v80: u64;
	let mut v83: u64;
	v3 = k;
	v6 = 0u64;
	v7 = R([vdupq_n_u32(0); 1]);
	v16 = 0u8;
	(v18, v19, v20, v21, v22, v23) = (v3, v16, 0u32, 0u64, v6, v7);
	'l1: loop {
		'b4: {
			v24 = a0.wrapping_add(8u64);
			v25 = (((base_on(&v18, (v24 as u64)) as u64)) as *const u32).read_unaligned();
			v27 = (((base_on(&v18, (a0.wrapping_add(12u64) as u64)) as u64)) as *const u32).read_unaligned();
			if ((v25 >= v27)) {
				if any(&v18) { (((a0.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8)); }
				v35 = if any(&v18) { 0u8 } else { v19 };
				v39 = v35;
				break 'b4;
			} else {
				v37 = any(&v18);
				if v37 {
					v50 = (((a0 as u64)) as *const u64).read_unaligned();
					v51 = (((v24 as u64)) as *const u32).read_unaligned();
					(((v24 as u64)) as *mut u32).write_unaligned(v51.wrapping_add(1u32));
					v56 = (((v50.wrapping_add(((v51 as u64))) as u64)) as *const u8).read_unaligned();
					v57 = if any(&v18) { v56 } else { v19 };
					v39 = v57;
					break 'b4;
				} else {
					v39 = v19;
					break 'b4;
				}
			}
		}
		'b9: {
			v40 = (v39 as u32);
			v42 = (((v40 & 127u32)) as u64);
			v45 = (v21 | v42.wrapping_shl(((v20 as u64)) as u32));
			v46 = if any(&v18) { v45 } else { v21 };
			if ((((v40 & 128u32)) == 0u32)) {
				v60 = if any(&v18) { v45 } else { v22 };
				v61 = orr_r(v23, v18);
				(v64, v65) = (v61, v60);
				break 'b9;
			} else {
				(v64, v65) = (v23, v22);
				break 'b9;
			}
		}
		'b14: {
			v66 = bic_r(v18, v64);
			v67 = any(&v66);
			if v67 {
				v70 = if any(&v66) { v20.wrapping_add(7u32) } else { v20 };
				if v67 {
					if ((v70 < 64u32)) {
						(v18, v19, v20, v21, v22, v23) = (v66, v39, v70, v46, v65, v64);
						continue 'l1;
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
		'b19: {
			v30 = bic_r(v3, v64);
			v31 = any(&v30);
			if v31 {
				(((a0.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
				v80 = if any(&v30) { 0u64 } else { v65 };
				v83 = v80;
				break 'b19;
			} else {
				v83 = v65;
				break 'b19;
			}
		}
		return v83;
	}
}

/// `clif_col_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaadeb0b4a9a29a4c(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v3: R<1>;
	let mut v18: u32;
	let mut v19: u64;
	let mut v21: u64;
	let mut v24: u64;
	let mut v26: u32;
	let mut v32: u64;
	let mut v33: u32;
	let mut v35: u32;
	let mut v36: u32;
	let mut v39: u32;
	let mut v41: u32;
	let mut v45: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v58: u32;
	let mut v59: u32;
	'b3: {
		v3 = k;
		v18 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
		v19 = (a3 as u64);
		v21 = (((a2 & 63u32)) as u64);
		v24 = (v19.wrapping_shr(v21 as u32).wrapping_add(1u64).leading_zeros() as u64);
		v26 = 63u32.wrapping_sub(((v24 as u32)));
		v32 = v19.wrapping_sub(1u64.wrapping_shl(((((v26 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64).wrapping_shl(v21 as u32));
		v33 = a2.wrapping_add(v26);
		v35 = v33.wrapping_add(((18446744073709551614u64 as u32)));
		v36 = (v35 & 63u32);
		v39 = (v32.wrapping_shr(((v36 as u64)) as u32) as u32);
		v41 = v26.wrapping_shl(2u32 as u32).wrapping_add(v39);
		if ((v36 < 32u32)) {
			v45 = 1u32.wrapping_shl(((v35 & 31u32)) as u32);
			v48 = v45;
			break 'b3;
		} else {
			v48 = 0u32;
			break 'b3;
		}
	}
	v50 = v48.wrapping_add(((18446744073709551615u64 as u32)));
	v52 = (((v32 as u32)) & v50);
	v58 = (((a0.wrapping_add(((a1.wrapping_add(v41.wrapping_shl(3u32 as u32)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v59 = a1.wrapping_add(v58);
	return v59.wrapping_add(v52.wrapping_mul(v18));
}

/// `consolidate_open_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaadfea0a3ab794d7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = if76af3583975c8dd(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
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
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words1(v136)[first(&v53) & 15] as u32);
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

/// `bloom_word_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab5130c6c7bdf47a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v19: R<2>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	v2 = k;
	v10 = i22c1c3052a9a329b(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a1, bsl_r(v2, { let w0 = words1(a3); let w1 = words1(a2); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])));
	v12 = add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v10));
	v15 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v12), 1);
	v16 = lo::<1, 2>(v15);
	v19 = cat_w(and_r(v16, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
	v22 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v16), 1);
	v26 = lo::<1, 2>(add64(v19, mul64(sx64(v22), splat64((8i64 as i64) as u64))));
	return add_r(v26, mul_r(splat(8u32 as u32), bsl_r(v2, { let w0 = words1(a3); let w1 = words1(a2); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]))));
}

/// `rl_col`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab615aa08b383605(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	v0 = k;
	v14 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(5u32 as u32))));
	v17 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v14), 1);
	v19 = cne_r(v17, splat(1u32 as u32));
	v20 = and_r(v0, v19);
	v21 = bic_r(v0, v20);
	v23 = ceq_r(a2, splat(0u32 as u32));
	v24 = bic_r(v21, v23);
	v26 = ceq_r(a2, splat(1u32 as u32));
	v27 = bic_r(v24, v26);
	return bsl_r(v21, bsl_r(v24, bsl_r(v27, splat(4294967295u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), a2);
}

/// `order_seal`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iabcb6b8b7919fd26(cx: Cx) {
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
	i8897fa0254d3e3a2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `house_hash_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac0600fb804397df(cx: Cx) {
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
	if264935dbf83f281(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_pass_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac18d9dd4a410f53(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v40: R<1>;
	let mut v91: u32;
	let mut v93: u32;
	let mut v94: u32;
	let mut v95: u64;
	let mut v96: u64;
	let mut v98: u64;
	let mut v101: u32;
	let mut v105: u32;
	let mut v109: u64;
	let mut v112: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v120: u64;
	let mut v123: R<1>;
	let mut v128: u32;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v135: u32;
	let mut v136: bool;
	let mut v139: R<1>;
	let mut v151: R<1>;
	let mut v147: u32;
	let mut v149: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v152: R<1>;
	let mut v154: u64;
	let mut v155: u32;
	let mut v161: u64;
	let mut v162: u32;
	let mut v163: u64;
	let mut v166: u32;
	let mut v167: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v174: u32;
	let mut v175: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v190: u32;
	let mut v191: u64;
	let mut v194: u32;
	let mut v195: u64;
	let mut v198: u32;
	let mut v199: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v222: u32;
	let mut v223: u64;
	let mut v226: u32;
	let mut v227: u64;
	let mut v230: u32;
	let mut v231: u64;
	let mut v234: u32;
	let mut v235: u64;
	let mut v238: u32;
	let mut v239: u64;
	let mut v242: u32;
	let mut v243: u64;
	let mut v246: u32;
	let mut v247: u64;
	let mut v250: u32;
	let mut v251: u64;
	let mut v254: u32;
	let mut v255: u64;
	let mut v258: u32;
	let mut v259: u64;
	let mut v262: u32;
	let mut v263: u64;
	let mut v266: u32;
	let mut v267: u64;
	let mut v270: u32;
	let mut v271: u64;
	let mut v274: u32;
	let mut v275: u64;
	let mut v278: u32;
	let mut v279: u64;
	let mut v282: u32;
	let mut v283: u64;
	let mut v286: u32;
	let mut v287: u64;
	let mut v290: u32;
	let mut v291: u64;
	let mut v292: u64;
	let mut v293: u32;
	let mut v294: u64;
	let mut v296: u64;
	let mut v300: u32;
	let mut v305: u64;
	let mut v306: u32;
	let mut v307: u64;
	let mut v310: u32;
	let mut v311: u64;
	let mut v314: u32;
	let mut v315: u64;
	let mut v318: u32;
	let mut v319: u64;
	let mut v322: u32;
	let mut v323: u64;
	let mut v326: u32;
	let mut v327: u64;
	let mut v330: u32;
	let mut v331: u64;
	let mut v334: u32;
	let mut v335: u64;
	let mut v338: u32;
	let mut v339: u64;
	let mut v342: u32;
	let mut v343: u64;
	let mut v346: u32;
	let mut v347: u64;
	let mut v350: u32;
	let mut v351: u64;
	let mut v354: u32;
	let mut v355: u64;
	let mut v358: u32;
	let mut v359: u64;
	let mut v362: u32;
	let mut v363: u64;
	let mut v366: u32;
	let mut v367: u64;
	let mut v370: u32;
	let mut v371: u64;
	let mut v374: u32;
	let mut v375: u64;
	let mut v378: u32;
	let mut v379: u64;
	let mut v382: u32;
	let mut v383: u64;
	let mut v386: u32;
	let mut v387: u64;
	let mut v390: u32;
	let mut v391: u64;
	let mut v394: u32;
	let mut v395: u64;
	let mut v398: u32;
	let mut v399: u64;
	let mut v402: u32;
	let mut v403: u64;
	let mut v406: u32;
	let mut v407: u64;
	let mut v410: u32;
	let mut v411: u64;
	let mut v414: u32;
	let mut v415: u64;
	let mut v418: u32;
	let mut v419: u64;
	let mut v422: u32;
	let mut v423: u64;
	let mut v426: u32;
	let mut v427: u64;
	let mut v430: u32;
	let mut v431: u64;
	let mut v434: u32;
	let mut v435: u64;
	let mut v436: u64;
	let mut v437: u32;
	let mut v438: u64;
	let mut v440: u64;
	let mut v444: u32;
	let mut v449: u64;
	let mut v450: u32;
	let mut v451: u64;
	let mut v454: u32;
	let mut v455: u64;
	let mut v458: u32;
	let mut v459: u64;
	let mut v462: u32;
	let mut v463: u64;
	let mut v466: u32;
	let mut v467: u64;
	let mut v470: u32;
	let mut v471: u64;
	let mut v474: u32;
	let mut v475: u64;
	let mut v478: u32;
	let mut v479: u64;
	let mut v482: u32;
	let mut v483: u64;
	let mut v486: u32;
	let mut v487: u64;
	let mut v490: u32;
	let mut v491: u64;
	let mut v494: u32;
	let mut v495: u64;
	let mut v498: u32;
	let mut v499: u64;
	let mut v502: u32;
	let mut v503: u64;
	let mut v506: u32;
	let mut v507: u64;
	let mut v510: u32;
	let mut v511: u64;
	let mut v514: u32;
	let mut v515: u64;
	let mut v518: u32;
	let mut v519: u64;
	let mut v522: u32;
	let mut v523: u64;
	let mut v526: u32;
	let mut v527: u64;
	let mut v530: u32;
	let mut v531: u64;
	let mut v534: u32;
	let mut v535: u64;
	let mut v538: u32;
	let mut v539: u64;
	let mut v542: u32;
	let mut v543: u64;
	let mut v546: u32;
	let mut v547: u64;
	let mut v550: u32;
	let mut v551: u64;
	let mut v554: u32;
	let mut v555: u64;
	let mut v558: u32;
	let mut v559: u64;
	let mut v562: u32;
	let mut v563: u64;
	let mut v566: u32;
	let mut v567: u64;
	let mut v570: u32;
	let mut v571: u64;
	let mut v574: u32;
	let mut v575: u64;
	let mut v578: u32;
	let mut v579: u64;
	let mut v580: u64;
	let mut v581: u32;
	let mut v582: u64;
	let mut v584: u64;
	let mut v588: u32;
	let mut v593: u64;
	let mut v594: u32;
	let mut v595: u64;
	let mut v598: u32;
	let mut v599: u64;
	let mut v602: u32;
	let mut v603: u64;
	let mut v606: u32;
	let mut v607: u64;
	let mut v610: u32;
	let mut v611: u64;
	let mut v614: u32;
	let mut v615: u64;
	let mut v618: u32;
	let mut v619: u64;
	let mut v622: u32;
	let mut v623: u64;
	let mut v626: u32;
	let mut v627: u64;
	let mut v630: u32;
	let mut v631: u64;
	let mut v634: u32;
	let mut v635: u64;
	let mut v638: u32;
	let mut v639: u64;
	let mut v642: u32;
	let mut v643: u64;
	let mut v646: u32;
	let mut v647: u64;
	let mut v650: u32;
	let mut v651: u64;
	let mut v654: u32;
	let mut v655: u64;
	let mut v658: u32;
	let mut v659: u64;
	let mut v662: u32;
	let mut v663: u64;
	let mut v666: u32;
	let mut v667: u64;
	let mut v670: u32;
	let mut v671: u64;
	let mut v674: u32;
	let mut v675: u64;
	let mut v678: u32;
	let mut v679: u64;
	let mut v682: u32;
	let mut v683: u64;
	let mut v686: u32;
	let mut v687: u64;
	let mut v690: u32;
	let mut v691: u64;
	let mut v694: u32;
	let mut v695: u64;
	let mut v698: u32;
	let mut v699: u64;
	let mut v702: u32;
	let mut v703: u64;
	let mut v706: u32;
	let mut v707: u64;
	let mut v710: u32;
	let mut v711: u64;
	let mut v714: u32;
	let mut v715: u64;
	let mut v718: u32;
	let mut v719: u64;
	let mut v722: u32;
	let mut v723: u64;
	let mut v724: u64;
	let mut v725: u32;
	let mut v726: u64;
	let mut v728: u64;
	let mut v732: u32;
	let mut v737: u64;
	let mut v738: u32;
	let mut v739: u64;
	let mut v742: u32;
	let mut v743: u64;
	let mut v746: u32;
	let mut v747: u64;
	let mut v750: u32;
	let mut v751: u64;
	let mut v754: u32;
	let mut v755: u64;
	let mut v758: u32;
	let mut v759: u64;
	let mut v762: u32;
	let mut v763: u64;
	let mut v766: u32;
	let mut v767: u64;
	let mut v770: u32;
	let mut v771: u64;
	let mut v774: u32;
	let mut v775: u64;
	let mut v778: u32;
	let mut v779: u64;
	let mut v782: u32;
	let mut v783: u64;
	let mut v786: u32;
	let mut v787: u64;
	let mut v790: u32;
	let mut v791: u64;
	let mut v794: u32;
	let mut v795: u64;
	let mut v798: u32;
	let mut v799: u64;
	let mut v802: u32;
	let mut v803: u64;
	let mut v806: u32;
	let mut v807: u64;
	let mut v810: u32;
	let mut v811: u64;
	let mut v814: u32;
	let mut v815: u64;
	let mut v818: u32;
	let mut v819: u64;
	let mut v822: u32;
	let mut v823: u64;
	let mut v826: u32;
	let mut v827: u64;
	let mut v830: u32;
	let mut v831: u64;
	let mut v834: u32;
	let mut v835: u64;
	let mut v838: u32;
	let mut v839: u64;
	let mut v842: u32;
	let mut v843: u64;
	let mut v846: u32;
	let mut v847: u64;
	let mut v850: u32;
	let mut v851: u64;
	let mut v854: u32;
	let mut v855: u64;
	let mut v858: u32;
	let mut v859: u64;
	let mut v862: u32;
	let mut v863: u64;
	let mut v866: u32;
	let mut v867: u64;
	let mut v868: u64;
	let mut v869: u32;
	let mut v870: u64;
	let mut v872: u64;
	let mut v876: u32;
	let mut v881: u64;
	let mut v882: u32;
	let mut v883: u64;
	let mut v886: u32;
	let mut v887: u64;
	let mut v890: u32;
	let mut v891: u64;
	let mut v894: u32;
	let mut v895: u64;
	let mut v898: u32;
	let mut v899: u64;
	let mut v902: u32;
	let mut v903: u64;
	let mut v906: u32;
	let mut v907: u64;
	let mut v910: u32;
	let mut v911: u64;
	let mut v914: u32;
	let mut v915: u64;
	let mut v918: u32;
	let mut v919: u64;
	let mut v922: u32;
	let mut v923: u64;
	let mut v926: u32;
	let mut v927: u64;
	let mut v930: u32;
	let mut v931: u64;
	let mut v934: u32;
	let mut v935: u64;
	let mut v938: u32;
	let mut v939: u64;
	let mut v942: u32;
	let mut v943: u64;
	let mut v946: u32;
	let mut v947: u64;
	let mut v950: u32;
	let mut v951: u64;
	let mut v954: u32;
	let mut v955: u64;
	let mut v958: u32;
	let mut v959: u64;
	let mut v962: u32;
	let mut v963: u64;
	let mut v966: u32;
	let mut v967: u64;
	let mut v970: u32;
	let mut v971: u64;
	let mut v974: u32;
	let mut v975: u64;
	let mut v978: u32;
	let mut v979: u64;
	let mut v982: u32;
	let mut v983: u64;
	let mut v986: u32;
	let mut v987: u64;
	let mut v990: u32;
	let mut v991: u64;
	let mut v994: u32;
	let mut v995: u64;
	let mut v998: u32;
	let mut v999: u64;
	let mut v1002: u32;
	let mut v1003: u64;
	let mut v1006: u32;
	let mut v1007: u64;
	let mut v1010: u32;
	let mut v1011: u64;
	let mut v1012: u64;
	let mut v1013: u32;
	let mut v1014: u64;
	let mut v1016: u64;
	let mut v1020: u32;
	let mut v1025: u64;
	let mut v1026: u32;
	let mut v1027: u64;
	let mut v1030: u32;
	let mut v1031: u64;
	let mut v1034: u32;
	let mut v1035: u64;
	let mut v1038: u32;
	let mut v1039: u64;
	let mut v1042: u32;
	let mut v1043: u64;
	let mut v1046: u32;
	let mut v1047: u64;
	let mut v1050: u32;
	let mut v1051: u64;
	let mut v1054: u32;
	let mut v1055: u64;
	let mut v1058: u32;
	let mut v1059: u64;
	let mut v1062: u32;
	let mut v1063: u64;
	let mut v1066: u32;
	let mut v1067: u64;
	let mut v1070: u32;
	let mut v1071: u64;
	let mut v1074: u32;
	let mut v1075: u64;
	let mut v1078: u32;
	let mut v1079: u64;
	let mut v1082: u32;
	let mut v1083: u64;
	let mut v1086: u32;
	let mut v1087: u64;
	let mut v1090: u32;
	let mut v1091: u64;
	let mut v1094: u32;
	let mut v1095: u64;
	let mut v1098: u32;
	let mut v1099: u64;
	let mut v1102: u32;
	let mut v1103: u64;
	let mut v1106: u32;
	let mut v1107: u64;
	let mut v1110: u32;
	let mut v1111: u64;
	let mut v1114: u32;
	let mut v1115: u64;
	let mut v1118: u32;
	let mut v1119: u64;
	let mut v1122: u32;
	let mut v1123: u64;
	let mut v1126: u32;
	let mut v1127: u64;
	let mut v1130: u32;
	let mut v1131: u64;
	let mut v1134: u32;
	let mut v1135: u64;
	let mut v1138: u32;
	let mut v1139: u64;
	let mut v1142: u32;
	let mut v1143: u64;
	let mut v1146: u32;
	let mut v1147: u64;
	let mut v1150: u32;
	let mut v1151: u64;
	let mut v1154: u32;
	let mut v1155: u64;
	let mut v1156: u64;
	let mut v1157: u32;
	let mut v1158: u64;
	let mut v1160: u64;
	let mut v1164: u32;
	let mut v1169: u64;
	let mut v1170: u32;
	let mut v1171: u64;
	let mut v1174: u32;
	let mut v1175: u64;
	let mut v1178: u32;
	let mut v1179: u64;
	let mut v1182: u32;
	let mut v1183: u64;
	let mut v1186: u32;
	let mut v1187: u64;
	let mut v1190: u32;
	let mut v1191: u64;
	let mut v1194: u32;
	let mut v1195: u64;
	let mut v1198: u32;
	let mut v1199: u64;
	let mut v1202: u32;
	let mut v1203: u64;
	let mut v1206: u32;
	let mut v1207: u64;
	let mut v1210: u32;
	let mut v1211: u64;
	let mut v1214: u32;
	let mut v1215: u64;
	let mut v1218: u32;
	let mut v1219: u64;
	let mut v1222: u32;
	let mut v1223: u64;
	let mut v1226: u32;
	let mut v1227: u64;
	let mut v1230: u32;
	let mut v1231: u64;
	let mut v1234: u32;
	let mut v1235: u64;
	let mut v1238: u32;
	let mut v1239: u64;
	let mut v1242: u32;
	let mut v1243: u64;
	let mut v1246: u32;
	let mut v1247: u64;
	let mut v1250: u32;
	let mut v1251: u64;
	let mut v1254: u32;
	let mut v1255: u64;
	let mut v1258: u32;
	let mut v1259: u64;
	let mut v1262: u32;
	let mut v1263: u64;
	let mut v1266: u32;
	let mut v1267: u64;
	let mut v1270: u32;
	let mut v1271: u64;
	let mut v1274: u32;
	let mut v1275: u64;
	let mut v1278: u32;
	let mut v1279: u64;
	let mut v1282: u32;
	let mut v1283: u64;
	let mut v1286: u32;
	let mut v1287: u64;
	let mut v1290: u32;
	let mut v1291: u64;
	let mut v1294: u32;
	let mut v1295: u64;
	let mut v1298: u32;
	let mut v1299: u64;
	let mut v1300: u64;
	let mut v1301: u32;
	let mut v1302: u64;
	let mut v1304: u64;
	v40 = k;
	v91 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v93 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v94 = (((a3 as u64)) as *const u32).read_unaligned();
	v95 = (cx.fp as u64).wrapping_add(7936);
	v96 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v40, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v98 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v98 as u64) as *const u8, (v96 as u64) as *mut u8, 176);
	core::ptr::copy((v96 as u64) as *const u8, (v95 as u64) as *mut u8, 176);
	v101 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v40, a5, a3, a27);
	if ((v101 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v105 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v40, a5, a3, v101);
			v109 = a1.wrapping_add((((v101.wrapping_mul(v91) as u64)).wrapping_mul(4u64)));
			v112 = a2.wrapping_add(((v101.wrapping_mul(v93) as u64)));
			v118 = ((v101.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v119 = a4.wrapping_add(v118);
			v120 = a5.wrapping_add(v118);
			v123 = add_r(splat(a27.wrapping_sub(v105).wrapping_mul(16u32) as u32), a28);
			v128 = (((v119.wrapping_add((((0u32.wrapping_add(v94) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v129 = cge_r(v123, splat(v128 as u32));
			v130 = v129;
			v131 = bic_r(v40, v130);
			v132 = any(&v131);
			if v132 {
				'b8: {
					v135 = (((v120.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v136 = (v135 != 0u32);
					if v136 {
						v151 = splat(if v136 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v147 = (((v120.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v149 = bsl_r(v131, splat(if ((v147 != 0u32)) { u32::MAX } else { 0 }), splat(if v136 { u32::MAX } else { 0 }));
						v151 = v149;
						break 'b8;
					}
				}
				v152 = bsl_r(v131, v151, v129);
				v139 = v152;
				break 'b7;
			} else {
				v139 = v129;
				break 'b7;
			}
		}
		v140 = v139;
		v141 = and_r(v40, v140);
		v142 = bic_r(v40, v141);
		v143 = any(&v142);
		if v143 {
			'b13: {
				v154 = v112.wrapping_add(16u64);
				v155 = (((v154 as u64)) as *const u32).read_unaligned();
				if ((((v155.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v161 = v109.wrapping_add(16u64);
					v162 = (((v161 as u64)) as *const u32).read_unaligned();
					v163 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v162);
					(((v163.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
					v166 = (((v161 as u64)) as *const u32).read_unaligned();
					v167 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v166);
					(((v167.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v170 = (((v161 as u64)) as *const u32).read_unaligned();
					v171 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v170);
					(((v171.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v174 = (((v161 as u64)) as *const u32).read_unaligned();
					v175 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v174);
					(((v175.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v178 = (((v161 as u64)) as *const u32).read_unaligned();
					v179 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v178);
					(((v179.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v182 = (((v161 as u64)) as *const u32).read_unaligned();
					v183 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v182);
					(((v183.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v186 = (((v161 as u64)) as *const u32).read_unaligned();
					v187 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v186);
					(((v187.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v190 = (((v161 as u64)) as *const u32).read_unaligned();
					v191 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v190);
					(((v191.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v194 = (((v161 as u64)) as *const u32).read_unaligned();
					v195 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v194);
					(((v195.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v198 = (((v161 as u64)) as *const u32).read_unaligned();
					v199 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v198);
					(((v199.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v202 = (((v161 as u64)) as *const u32).read_unaligned();
					v203 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v202);
					(((v203.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v206 = (((v161 as u64)) as *const u32).read_unaligned();
					v207 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v206);
					(((v207.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v210 = (((v161 as u64)) as *const u32).read_unaligned();
					v211 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v210);
					(((v211.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
					v214 = (((v161 as u64)) as *const u32).read_unaligned();
					v215 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v214);
					(((v215.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v218 = (((v161 as u64)) as *const u32).read_unaligned();
					v219 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v218);
					(((v219.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v222 = (((v161 as u64)) as *const u32).read_unaligned();
					v223 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v222);
					(((v223.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v226 = (((v161 as u64)) as *const u32).read_unaligned();
					v227 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v226);
					(((v227.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v230 = (((v161 as u64)) as *const u32).read_unaligned();
					v231 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v230);
					(((v231.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v234 = (((v161 as u64)) as *const u32).read_unaligned();
					v235 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v234);
					(((v235.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v238 = (((v161 as u64)) as *const u32).read_unaligned();
					v239 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v238);
					(((v239.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v242 = (((v161 as u64)) as *const u32).read_unaligned();
					v243 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v242);
					(((v243.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v246 = (((v161 as u64)) as *const u32).read_unaligned();
					v247 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v246);
					(((v247.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v250 = (((v161 as u64)) as *const u32).read_unaligned();
					v251 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v250);
					(((v251.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v254 = (((v161 as u64)) as *const u32).read_unaligned();
					v255 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v254);
					(((v255.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v258 = (((v161 as u64)) as *const u32).read_unaligned();
					v259 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v258);
					(((v259.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v262 = (((v161 as u64)) as *const u32).read_unaligned();
					v263 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v262);
					(((v263.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v266 = (((v161 as u64)) as *const u32).read_unaligned();
					v267 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v266);
					(((v267.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v270 = (((v161 as u64)) as *const u32).read_unaligned();
					v271 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v270);
					(((v271.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v274 = (((v161 as u64)) as *const u32).read_unaligned();
					v275 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v274);
					(((v275.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v278 = (((v161 as u64)) as *const u32).read_unaligned();
					v279 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v278);
					(((v279.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v282 = (((v161 as u64)) as *const u32).read_unaligned();
					v283 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v282);
					(((v283.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v286 = (((v161 as u64)) as *const u32).read_unaligned();
					v287 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v286);
					(((v287.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v290 = (((v161 as u64)) as *const u32).read_unaligned();
					v291 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v290);
					v292 = (((v95 as u64)) as *const u64).read_unaligned();
					v293 = (((v161 as u64)) as *const u32).read_unaligned();
					v294 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v292, v293);
					v296 = (((v294.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v291, v296);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				v300 = (((v154 as u64)) as *const u32).read_unaligned();
				if ((((v300.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
					v305 = v109.wrapping_add(20u64);
					v306 = (((v305 as u64)) as *const u32).read_unaligned();
					v307 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v306);
					(((v307.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
					v310 = (((v305 as u64)) as *const u32).read_unaligned();
					v311 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v310);
					(((v311.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v314 = (((v305 as u64)) as *const u32).read_unaligned();
					v315 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v314);
					(((v315.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v318 = (((v305 as u64)) as *const u32).read_unaligned();
					v319 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v318);
					(((v319.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v322 = (((v305 as u64)) as *const u32).read_unaligned();
					v323 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v322);
					(((v323.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v326 = (((v305 as u64)) as *const u32).read_unaligned();
					v327 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v326);
					(((v327.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v330 = (((v305 as u64)) as *const u32).read_unaligned();
					v331 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v330);
					(((v331.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v334 = (((v305 as u64)) as *const u32).read_unaligned();
					v335 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v334);
					(((v335.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v338 = (((v305 as u64)) as *const u32).read_unaligned();
					v339 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v338);
					(((v339.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v342 = (((v305 as u64)) as *const u32).read_unaligned();
					v343 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v342);
					(((v343.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v346 = (((v305 as u64)) as *const u32).read_unaligned();
					v347 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v346);
					(((v347.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v350 = (((v305 as u64)) as *const u32).read_unaligned();
					v351 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v350);
					(((v351.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v354 = (((v305 as u64)) as *const u32).read_unaligned();
					v355 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v354);
					(((v355.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
					v358 = (((v305 as u64)) as *const u32).read_unaligned();
					v359 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v358);
					(((v359.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
					v362 = (((v305 as u64)) as *const u32).read_unaligned();
					v363 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v362);
					(((v363.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v366 = (((v305 as u64)) as *const u32).read_unaligned();
					v367 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v366);
					(((v367.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v370 = (((v305 as u64)) as *const u32).read_unaligned();
					v371 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v370);
					(((v371.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v374 = (((v305 as u64)) as *const u32).read_unaligned();
					v375 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v374);
					(((v375.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v378 = (((v305 as u64)) as *const u32).read_unaligned();
					v379 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v378);
					(((v379.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v382 = (((v305 as u64)) as *const u32).read_unaligned();
					v383 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v382);
					(((v383.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v386 = (((v305 as u64)) as *const u32).read_unaligned();
					v387 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v386);
					(((v387.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v390 = (((v305 as u64)) as *const u32).read_unaligned();
					v391 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v390);
					(((v391.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v394 = (((v305 as u64)) as *const u32).read_unaligned();
					v395 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v394);
					(((v395.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v398 = (((v305 as u64)) as *const u32).read_unaligned();
					v399 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v398);
					(((v399.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v402 = (((v305 as u64)) as *const u32).read_unaligned();
					v403 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v402);
					(((v403.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v406 = (((v305 as u64)) as *const u32).read_unaligned();
					v407 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v406);
					(((v407.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v410 = (((v305 as u64)) as *const u32).read_unaligned();
					v411 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v410);
					(((v411.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v414 = (((v305 as u64)) as *const u32).read_unaligned();
					v415 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v414);
					(((v415.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v418 = (((v305 as u64)) as *const u32).read_unaligned();
					v419 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v418);
					(((v419.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v422 = (((v305 as u64)) as *const u32).read_unaligned();
					v423 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v422);
					(((v423.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v426 = (((v305 as u64)) as *const u32).read_unaligned();
					v427 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v426);
					(((v427.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v430 = (((v305 as u64)) as *const u32).read_unaligned();
					v431 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v430);
					(((v431.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v434 = (((v305 as u64)) as *const u32).read_unaligned();
					v435 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v434);
					v436 = (((v95 as u64)) as *const u64).read_unaligned();
					v437 = (((v305 as u64)) as *const u32).read_unaligned();
					v438 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v436, v437);
					v440 = (((v438.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v435, v440);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v444 = (((v154 as u64)) as *const u32).read_unaligned();
				if ((((v444.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
					v449 = v109.wrapping_add(24u64);
					v450 = (((v449 as u64)) as *const u32).read_unaligned();
					v451 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v450);
					(((v451.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(6u32);
					v454 = (((v449 as u64)) as *const u32).read_unaligned();
					v455 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v454);
					(((v455.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v458 = (((v449 as u64)) as *const u32).read_unaligned();
					v459 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v458);
					(((v459.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v462 = (((v449 as u64)) as *const u32).read_unaligned();
					v463 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v462);
					(((v463.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v466 = (((v449 as u64)) as *const u32).read_unaligned();
					v467 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v466);
					(((v467.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v470 = (((v449 as u64)) as *const u32).read_unaligned();
					v471 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v470);
					(((v471.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v474 = (((v449 as u64)) as *const u32).read_unaligned();
					v475 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v474);
					(((v475.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v478 = (((v449 as u64)) as *const u32).read_unaligned();
					v479 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v478);
					(((v479.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v482 = (((v449 as u64)) as *const u32).read_unaligned();
					v483 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v482);
					(((v483.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v486 = (((v449 as u64)) as *const u32).read_unaligned();
					v487 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v486);
					(((v487.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v490 = (((v449 as u64)) as *const u32).read_unaligned();
					v491 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v490);
					(((v491.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v494 = (((v449 as u64)) as *const u32).read_unaligned();
					v495 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v494);
					(((v495.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v498 = (((v449 as u64)) as *const u32).read_unaligned();
					v499 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v498);
					(((v499.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
					v502 = (((v449 as u64)) as *const u32).read_unaligned();
					v503 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v502);
					(((v503.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(1284u32);
					v506 = (((v449 as u64)) as *const u32).read_unaligned();
					v507 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v506);
					(((v507.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v510 = (((v449 as u64)) as *const u32).read_unaligned();
					v511 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v510);
					(((v511.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v514 = (((v449 as u64)) as *const u32).read_unaligned();
					v515 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v514);
					(((v515.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v518 = (((v449 as u64)) as *const u32).read_unaligned();
					v519 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v518);
					(((v519.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v522 = (((v449 as u64)) as *const u32).read_unaligned();
					v523 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v522);
					(((v523.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v526 = (((v449 as u64)) as *const u32).read_unaligned();
					v527 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v526);
					(((v527.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v530 = (((v449 as u64)) as *const u32).read_unaligned();
					v531 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v530);
					(((v531.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v534 = (((v449 as u64)) as *const u32).read_unaligned();
					v535 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v534);
					(((v535.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v538 = (((v449 as u64)) as *const u32).read_unaligned();
					v539 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v538);
					(((v539.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v542 = (((v449 as u64)) as *const u32).read_unaligned();
					v543 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v542);
					(((v543.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v546 = (((v449 as u64)) as *const u32).read_unaligned();
					v547 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v546);
					(((v547.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v550 = (((v449 as u64)) as *const u32).read_unaligned();
					v551 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v550);
					(((v551.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v554 = (((v449 as u64)) as *const u32).read_unaligned();
					v555 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v554);
					(((v555.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v558 = (((v449 as u64)) as *const u32).read_unaligned();
					v559 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v558);
					(((v559.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v562 = (((v449 as u64)) as *const u32).read_unaligned();
					v563 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v562);
					(((v563.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v566 = (((v449 as u64)) as *const u32).read_unaligned();
					v567 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v566);
					(((v567.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v570 = (((v449 as u64)) as *const u32).read_unaligned();
					v571 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v570);
					(((v571.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v574 = (((v449 as u64)) as *const u32).read_unaligned();
					v575 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v574);
					(((v575.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v578 = (((v449 as u64)) as *const u32).read_unaligned();
					v579 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v578);
					v580 = (((v95 as u64)) as *const u64).read_unaligned();
					v581 = (((v449 as u64)) as *const u32).read_unaligned();
					v582 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v580, v581);
					v584 = (((v582.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v579, v584);
					break 'b19;
				} else {
					break 'b19;
				}
			}
			'b22: {
				v588 = (((v154 as u64)) as *const u32).read_unaligned();
				if ((((v588.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
					v593 = v109.wrapping_add(28u64);
					v594 = (((v593 as u64)) as *const u32).read_unaligned();
					v595 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v594);
					(((v595.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
					v598 = (((v593 as u64)) as *const u32).read_unaligned();
					v599 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v598);
					(((v599.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v602 = (((v593 as u64)) as *const u32).read_unaligned();
					v603 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v602);
					(((v603.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v606 = (((v593 as u64)) as *const u32).read_unaligned();
					v607 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v606);
					(((v607.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v610 = (((v593 as u64)) as *const u32).read_unaligned();
					v611 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v610);
					(((v611.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v614 = (((v593 as u64)) as *const u32).read_unaligned();
					v615 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v614);
					(((v615.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v618 = (((v593 as u64)) as *const u32).read_unaligned();
					v619 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v618);
					(((v619.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v622 = (((v593 as u64)) as *const u32).read_unaligned();
					v623 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v622);
					(((v623.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v626 = (((v593 as u64)) as *const u32).read_unaligned();
					v627 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v626);
					(((v627.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v630 = (((v593 as u64)) as *const u32).read_unaligned();
					v631 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v630);
					(((v631.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v634 = (((v593 as u64)) as *const u32).read_unaligned();
					v635 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v634);
					(((v635.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v638 = (((v593 as u64)) as *const u32).read_unaligned();
					v639 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v638);
					(((v639.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v642 = (((v593 as u64)) as *const u32).read_unaligned();
					v643 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v642);
					(((v643.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
					v646 = (((v593 as u64)) as *const u32).read_unaligned();
					v647 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v646);
					(((v647.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v650 = (((v593 as u64)) as *const u32).read_unaligned();
					v651 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v650);
					(((v651.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v654 = (((v593 as u64)) as *const u32).read_unaligned();
					v655 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v654);
					(((v655.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v658 = (((v593 as u64)) as *const u32).read_unaligned();
					v659 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v658);
					(((v659.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v662 = (((v593 as u64)) as *const u32).read_unaligned();
					v663 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v662);
					(((v663.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v666 = (((v593 as u64)) as *const u32).read_unaligned();
					v667 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v666);
					(((v667.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v670 = (((v593 as u64)) as *const u32).read_unaligned();
					v671 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v670);
					(((v671.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v674 = (((v593 as u64)) as *const u32).read_unaligned();
					v675 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v674);
					(((v675.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v678 = (((v593 as u64)) as *const u32).read_unaligned();
					v679 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v678);
					(((v679.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v682 = (((v593 as u64)) as *const u32).read_unaligned();
					v683 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v682);
					(((v683.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v686 = (((v593 as u64)) as *const u32).read_unaligned();
					v687 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v686);
					(((v687.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v690 = (((v593 as u64)) as *const u32).read_unaligned();
					v691 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v690);
					(((v691.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v694 = (((v593 as u64)) as *const u32).read_unaligned();
					v695 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v694);
					(((v695.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v698 = (((v593 as u64)) as *const u32).read_unaligned();
					v699 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v698);
					(((v699.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v702 = (((v593 as u64)) as *const u32).read_unaligned();
					v703 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v702);
					(((v703.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v706 = (((v593 as u64)) as *const u32).read_unaligned();
					v707 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v706);
					(((v707.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v710 = (((v593 as u64)) as *const u32).read_unaligned();
					v711 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v710);
					(((v711.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v714 = (((v593 as u64)) as *const u32).read_unaligned();
					v715 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v714);
					(((v715.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v718 = (((v593 as u64)) as *const u32).read_unaligned();
					v719 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v718);
					(((v719.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v722 = (((v593 as u64)) as *const u32).read_unaligned();
					v723 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v722);
					v724 = (((v95 as u64)) as *const u64).read_unaligned();
					v725 = (((v593 as u64)) as *const u32).read_unaligned();
					v726 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v724, v725);
					v728 = (((v726.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v723, v728);
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v732 = (((v154 as u64)) as *const u32).read_unaligned();
				if ((((v732.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
					v737 = v109.wrapping_add(32u64);
					v738 = (((v737 as u64)) as *const u32).read_unaligned();
					v739 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v738);
					(((v739.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
					v742 = (((v737 as u64)) as *const u32).read_unaligned();
					v743 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v742);
					(((v743.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v746 = (((v737 as u64)) as *const u32).read_unaligned();
					v747 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v746);
					(((v747.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v750 = (((v737 as u64)) as *const u32).read_unaligned();
					v751 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v750);
					(((v751.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v754 = (((v737 as u64)) as *const u32).read_unaligned();
					v755 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v754);
					(((v755.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v758 = (((v737 as u64)) as *const u32).read_unaligned();
					v759 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v758);
					(((v759.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v762 = (((v737 as u64)) as *const u32).read_unaligned();
					v763 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v762);
					(((v763.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v766 = (((v737 as u64)) as *const u32).read_unaligned();
					v767 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v766);
					(((v767.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v770 = (((v737 as u64)) as *const u32).read_unaligned();
					v771 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v770);
					(((v771.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v774 = (((v737 as u64)) as *const u32).read_unaligned();
					v775 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v774);
					(((v775.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v778 = (((v737 as u64)) as *const u32).read_unaligned();
					v779 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v778);
					(((v779.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v782 = (((v737 as u64)) as *const u32).read_unaligned();
					v783 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v782);
					(((v783.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v786 = (((v737 as u64)) as *const u32).read_unaligned();
					v787 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v786);
					(((v787.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
					v790 = (((v737 as u64)) as *const u32).read_unaligned();
					v791 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v790);
					(((v791.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v794 = (((v737 as u64)) as *const u32).read_unaligned();
					v795 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v794);
					(((v795.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v798 = (((v737 as u64)) as *const u32).read_unaligned();
					v799 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v798);
					(((v799.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v802 = (((v737 as u64)) as *const u32).read_unaligned();
					v803 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v802);
					(((v803.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v806 = (((v737 as u64)) as *const u32).read_unaligned();
					v807 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v806);
					(((v807.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v810 = (((v737 as u64)) as *const u32).read_unaligned();
					v811 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v810);
					(((v811.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v814 = (((v737 as u64)) as *const u32).read_unaligned();
					v815 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v814);
					(((v815.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v818 = (((v737 as u64)) as *const u32).read_unaligned();
					v819 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v818);
					(((v819.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v822 = (((v737 as u64)) as *const u32).read_unaligned();
					v823 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v822);
					(((v823.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v826 = (((v737 as u64)) as *const u32).read_unaligned();
					v827 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v826);
					(((v827.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v830 = (((v737 as u64)) as *const u32).read_unaligned();
					v831 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v830);
					(((v831.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v834 = (((v737 as u64)) as *const u32).read_unaligned();
					v835 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v834);
					(((v835.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v838 = (((v737 as u64)) as *const u32).read_unaligned();
					v839 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v838);
					(((v839.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v842 = (((v737 as u64)) as *const u32).read_unaligned();
					v843 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v842);
					(((v843.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v846 = (((v737 as u64)) as *const u32).read_unaligned();
					v847 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v846);
					(((v847.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v850 = (((v737 as u64)) as *const u32).read_unaligned();
					v851 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v850);
					(((v851.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v854 = (((v737 as u64)) as *const u32).read_unaligned();
					v855 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v854);
					(((v855.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v858 = (((v737 as u64)) as *const u32).read_unaligned();
					v859 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v858);
					(((v859.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v862 = (((v737 as u64)) as *const u32).read_unaligned();
					v863 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v862);
					(((v863.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v866 = (((v737 as u64)) as *const u32).read_unaligned();
					v867 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v866);
					v868 = (((v95 as u64)) as *const u64).read_unaligned();
					v869 = (((v737 as u64)) as *const u32).read_unaligned();
					v870 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v868, v869);
					v872 = (((v870.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v867, v872);
					break 'b25;
				} else {
					break 'b25;
				}
			}
			'b28: {
				v876 = (((v154 as u64)) as *const u32).read_unaligned();
				if ((((v876.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
					v881 = v109.wrapping_add(36u64);
					v882 = (((v881 as u64)) as *const u32).read_unaligned();
					v883 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v882);
					(((v883.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(3u32);
					v886 = (((v881 as u64)) as *const u32).read_unaligned();
					v887 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v886);
					(((v887.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v890 = (((v881 as u64)) as *const u32).read_unaligned();
					v891 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v890);
					(((v891.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v894 = (((v881 as u64)) as *const u32).read_unaligned();
					v895 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v894);
					(((v895.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v898 = (((v881 as u64)) as *const u32).read_unaligned();
					v899 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v898);
					(((v899.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v902 = (((v881 as u64)) as *const u32).read_unaligned();
					v903 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v902);
					(((v903.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v906 = (((v881 as u64)) as *const u32).read_unaligned();
					v907 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v906);
					(((v907.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v910 = (((v881 as u64)) as *const u32).read_unaligned();
					v911 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v910);
					(((v911.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v914 = (((v881 as u64)) as *const u32).read_unaligned();
					v915 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v914);
					(((v915.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(65536u32);
					v918 = (((v881 as u64)) as *const u32).read_unaligned();
					v919 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v918);
					(((v919.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v922 = (((v881 as u64)) as *const u32).read_unaligned();
					v923 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v922);
					(((v923.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v926 = (((v881 as u64)) as *const u32).read_unaligned();
					v927 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v926);
					(((v927.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v930 = (((v881 as u64)) as *const u32).read_unaligned();
					v931 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v930);
					(((v931.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(131328u32);
					v934 = (((v881 as u64)) as *const u32).read_unaligned();
					v935 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v934);
					(((v935.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v938 = (((v881 as u64)) as *const u32).read_unaligned();
					v939 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v938);
					(((v939.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v942 = (((v881 as u64)) as *const u32).read_unaligned();
					v943 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v942);
					(((v943.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v946 = (((v881 as u64)) as *const u32).read_unaligned();
					v947 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v946);
					(((v947.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v950 = (((v881 as u64)) as *const u32).read_unaligned();
					v951 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v950);
					(((v951.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v954 = (((v881 as u64)) as *const u32).read_unaligned();
					v955 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v954);
					(((v955.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v958 = (((v881 as u64)) as *const u32).read_unaligned();
					v959 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v958);
					(((v959.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v962 = (((v881 as u64)) as *const u32).read_unaligned();
					v963 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v962);
					(((v963.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v966 = (((v881 as u64)) as *const u32).read_unaligned();
					v967 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v966);
					(((v967.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v970 = (((v881 as u64)) as *const u32).read_unaligned();
					v971 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v970);
					(((v971.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v974 = (((v881 as u64)) as *const u32).read_unaligned();
					v975 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v974);
					(((v975.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v978 = (((v881 as u64)) as *const u32).read_unaligned();
					v979 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v978);
					(((v979.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v982 = (((v881 as u64)) as *const u32).read_unaligned();
					v983 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v982);
					(((v983.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v986 = (((v881 as u64)) as *const u32).read_unaligned();
					v987 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v986);
					(((v987.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v990 = (((v881 as u64)) as *const u32).read_unaligned();
					v991 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v990);
					(((v991.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v994 = (((v881 as u64)) as *const u32).read_unaligned();
					v995 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v994);
					(((v995.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v998 = (((v881 as u64)) as *const u32).read_unaligned();
					v999 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v998);
					(((v999.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1002 = (((v881 as u64)) as *const u32).read_unaligned();
					v1003 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1002);
					(((v1003.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1006 = (((v881 as u64)) as *const u32).read_unaligned();
					v1007 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1006);
					(((v1007.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1010 = (((v881 as u64)) as *const u32).read_unaligned();
					v1011 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1010);
					v1012 = (((v95 as u64)) as *const u64).read_unaligned();
					v1013 = (((v881 as u64)) as *const u32).read_unaligned();
					v1014 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v1012, v1013);
					v1016 = (((v1014.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v1011, v1016);
					break 'b28;
				} else {
					break 'b28;
				}
			}
			'b31: {
				v1020 = (((v154 as u64)) as *const u32).read_unaligned();
				if ((((v1020.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
					v1025 = v109.wrapping_add(40u64);
					v1026 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1027 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1026);
					(((v1027.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(2u32);
					v1030 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1031 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1030);
					(((v1031.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1034 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1035 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1034);
					(((v1035.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1038 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1039 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1038);
					(((v1039.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1042 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1043 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1042);
					(((v1043.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1046 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1047 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1046);
					(((v1047.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1050 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1051 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1050);
					(((v1051.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1054 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1055 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1054);
					(((v1055.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1058 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1059 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1058);
					(((v1059.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1062 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1063 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1062);
					(((v1063.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1066 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1067 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1066);
					(((v1067.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1070 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1071 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1070);
					(((v1071.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1074 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1075 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1074);
					(((v1075.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(256u32);
					v1078 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1079 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1078);
					(((v1079.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1082 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1083 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1082);
					(((v1083.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1086 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1087 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1086);
					(((v1087.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1090 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1091 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1090);
					(((v1091.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1094 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1095 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1094);
					(((v1095.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1098 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1099 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1098);
					(((v1099.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1102 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1103 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1102);
					(((v1103.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1106 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1107 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1106);
					(((v1107.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1110 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1111 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1110);
					(((v1111.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1114 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1115 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1114);
					(((v1115.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1118 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1119 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1118);
					(((v1119.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1122 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1123 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1122);
					(((v1123.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1126 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1127 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1126);
					(((v1127.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1130 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1131 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1130);
					(((v1131.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1134 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1135 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1134);
					(((v1135.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1138 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1139 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1138);
					(((v1139.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1142 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1143 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1142);
					(((v1143.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1146 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1147 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1146);
					(((v1147.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1150 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1151 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1150);
					(((v1151.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v1154 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1155 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1154);
					v1156 = (((v95 as u64)) as *const u64).read_unaligned();
					v1157 = (((v1025 as u64)) as *const u32).read_unaligned();
					v1158 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v1156, v1157);
					v1160 = (((v1158.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v1155, v1160);
					break 'b31;
				} else {
					break 'b31;
				}
			}
			v1164 = (((v154 as u64)) as *const u32).read_unaligned();
			if ((((v1164.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
				v1169 = v109.wrapping_add(44u64);
				v1170 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1171 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1170);
				(((v1171.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(2u32);
				v1174 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1175 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1174);
				(((v1175.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1178 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1179 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1178);
				(((v1179.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1182 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1183 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1182);
				(((v1183.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1186 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1187 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1186);
				(((v1187.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1190 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1191 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1190);
				(((v1191.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1194 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1195 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1194);
				(((v1195.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1198 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1199 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1198);
				(((v1199.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1202 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1203 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1202);
				(((v1203.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1206 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1207 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1206);
				(((v1207.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1210 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1211 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1210);
				(((v1211.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1214 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1215 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1214);
				(((v1215.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1218 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1219 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1218);
				(((v1219.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(256u32);
				v1222 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1223 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1222);
				(((v1223.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1226 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1227 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1226);
				(((v1227.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1230 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1231 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1230);
				(((v1231.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1234 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1235 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1234);
				(((v1235.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1238 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1239 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1238);
				(((v1239.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1242 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1243 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1242);
				(((v1243.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1246 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1247 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1246);
				(((v1247.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1250 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1251 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1250);
				(((v1251.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1254 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1255 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1254);
				(((v1255.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1258 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1259 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1258);
				(((v1259.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1262 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1263 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1262);
				(((v1263.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1266 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1267 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1266);
				(((v1267.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1270 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1271 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1270);
				(((v1271.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1274 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1275 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1274);
				(((v1275.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1278 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1279 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1278);
				(((v1279.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1282 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1283 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1282);
				(((v1283.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1286 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1287 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1286);
				(((v1287.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1290 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1291 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1290);
				(((v1291.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1294 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1295 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1294);
				(((v1295.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
				v1298 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1299 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v95, v1298);
				v1300 = (((v95 as u64)) as *const u64).read_unaligned();
				v1301 = (((v1169 as u64)) as *const u32).read_unaligned();
				v1302 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v1300, v1301);
				v1304 = (((v1302.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				i2da4025a654d90bf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, v1299, v1304);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}


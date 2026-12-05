//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `consolidate_seal_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iafb145b59a91f140(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v133: u32;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: u32;
	let mut v143: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 7] as u64);
				v62 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
				if ((v62 != 0u64)) {
					(((v62 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v70, v71, v72, v73) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v79 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v113 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v114 = bsl_r(v53, v113, v71);
								v115 = (words1(v114)[first(&v53) & 7] != 0);
								v117 = bsl_r(v53, splat(if ((!v115)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
								(v101, v102) = (v117, v114);
								break 'b18;
							} else {
								(v101, v102) = (splat(if v87 { u32::MAX } else { 0 }), v71);
								break 'b18;
							}
						}
						'b22: {
							v103 = v101;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v122 = v80.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v103);
							if v105 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v104, 176);
								v132 = bsl_r(v104, splat(1u32 as u32), v72);
								v133 = 1u32;
								v134 = bsl_r(v104, splat(v133 as u32), v73);
								(v137, v138) = (v134, v132);
								break 'b25;
							} else {
								(v137, v138) = (v73, v72);
								break 'b25;
							}
						}
						v139 = bsl_r(v128, splat(0u32 as u32), v137);
						v140 = (words1(v139)[first(&v53) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
						if v54 {
							v143 = v70.wrapping_add(1u32);
							if v54 {
								if ((v143 < v43)) {
									(v70, v71, v72, v73) = (v143, v102, v138, v139);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `semi_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iafb854c8aaefa733(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: bool, a3: R<1>, a4: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v15: i32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v34: u64;
	let mut v37: u64;
	let mut v41: u64;
	let mut v45: u64;
	let mut v49: u32;
	let mut v51: i32;
	let mut v52: u32;
	let mut v53: R<1>;
	let mut v54: u64;
	let mut v55: u32;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v63: u32;
	let mut v65: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v91: R<1>;
	let mut v74: u32;
	let mut v76: u32;
	let mut v77: u32;
	let mut v79: u32;
	let mut v80: R<1>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: R<1>;
	let mut v105: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v134: R<1>;
	let mut v116: u64;
	let mut v117: u32;
	let mut v119: u32;
	let mut v120: u32;
	let mut v122: u32;
	let mut v123: R<1>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v151: u32;
	let mut v153: u32;
	let mut v155: u32;
	let mut v156: R<1>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v162: u32;
	let mut v163: u64;
	let mut v164: u32;
	let mut v165: R<1>;
	let mut v166: u64;
	let mut v167: u32;
	let mut v168: u32;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v182: R<1>;
	'b5: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v15 = 0i32;
		v18 = (cx.fp as u64).wrapping_add(6656);
		v19 = (cx.fp as u64).wrapping_add(9984);
		core::ptr::write_bytes((v19 as u64) as *mut u8, 0, 8);
		v21 = (((a1 as u64)) as *const u64).read_unaligned();
		(((v19 as u64)) as *mut u32).write_unaligned(((v21 as u32)));
		v24 = (cx.fp as u64).wrapping_add(9988);
		v26 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		(((v24 as u64)) as *mut u32).write_unaligned(((v26 as u32)));
		v29 = (cx.fp as u64).wrapping_add(10240);
		core::ptr::copy((v19 as u64) as *const u8, (v29 as u64) as *mut u8, 8);
		v31 = (cx.fp as u64).wrapping_add(6912);
		core::ptr::copy((v29 as u64) as *const u8, (v31 as u64) as *mut u8, 8);
		core::ptr::copy((v31 as u64) as *const u8, (v18 as u64) as *mut u8, 8);
		v34 = (cx.fp as u64).wrapping_add(7168);
		core::ptr::write_bytes((v19 as u64) as *mut u8, 0, 8);
		v37 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		(((v19 as u64)) as *mut u32).write_unaligned(((v37 as u32)));
		v41 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		(((v24 as u64)) as *mut u32).write_unaligned(((v41 as u32)));
		core::ptr::copy((v19 as u64) as *const u8, (v29 as u64) as *mut u8, 8);
		v45 = (cx.fp as u64).wrapping_add(7424);
		core::ptr::copy((v29 as u64) as *const u8, (v45 as u64) as *mut u8, 8);
		core::ptr::copy((v45 as u64) as *const u8, (v34 as u64) as *mut u8, 8);
		v49 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v51 = (((v49 != 0u32)) as i32);
		v52 = (((v18 as u64)) as *const u32).read_unaligned();
		v53 = if834ee8ee9f5b5bc(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, splat(v52 as u32), a3);
		v54 = (cx.fp as u64).wrapping_add(6660);
		v55 = (((v54 as u64)) as *const u32).read_unaligned();
		v56 = if834ee8ee9f5b5bc(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, splat(v55 as u32), a3);
		v59 = and_r(v53, ceq_r(v56, R([vdupq_n_u32(0); 1])));
		v60 = and_r(v0, v59);
		v61 = any(&v60);
		if v61 {
			'b6: {
				v63 = (((v18 as u64)) as *const u32).read_unaligned();
				sta_u32(a4, v60, splat(v63 as u32));
				v65 = (!a2);
				if v65 {
					v91 = splat(if v65 { u32::MAX } else { 0 });
					break 'b6;
				} else {
					v74 = (((v34 as u64)) as *const u32).read_unaligned();
					v76 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v77 = (((v18 as u64)) as *const u32).read_unaligned();
					v79 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v80 = iabe9aee5fa842d7a(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v60, a0, splat(v77 as u32), a3);
					v81 = fla((cx.fp as u64).wrapping_add(16128), 80);
					i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v60, a0, v80);
					v83 = fla((cx.fp as u64).wrapping_add(28160), 80);
					cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v60, 80);
					v85 = if2a65dbe57fc2e7a(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v60, v81, a3, splat(v79 as u32));
					v86 = i7b7f71453fd434f2(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v60, a0, v74, v76, v85);
					v89 = bsl_r(v60, cne_r(and_r(v86, splat(1)), splat(v51 as u32)), splat(if v65 { u32::MAX } else { 0 }));
					v91 = v89;
					break 'b6;
				}
			}
			v92 = v91;
			v93 = bic_r(v60, v92);
			v94 = bsl_r(v93, splat((0i64 as i32) as u32), splat((-1i64 as i32) as u32));
			(v68, v69) = (v60, v94);
			break 'b5;
		} else {
			(v68, v69) = (v6, splat(v15 as u32));
			break 'b5;
		}
	}
	'b11: {
		v70 = bic_r(v0, v68);
		v71 = any(&v70);
		if v71 {
			'b14: {
				v96 = ceq_r(v53, R([vdupq_n_u32(0); 1]));
				v98 = and_r(v56, v96);
				v99 = and_r(v70, v98);
				v100 = any(&v99);
				if v100 {
					'b15: {
						v105 = (((v54 as u64)) as *const u32).read_unaligned();
						sta_u32(a4, v99, splat(v105 as u32));
						v107 = (!a2);
						if v107 {
							v134 = splat(if v107 { u32::MAX } else { 0 });
							break 'b15;
						} else {
							v116 = (cx.fp as u64).wrapping_add(7172);
							v117 = (((v116 as u64)) as *const u32).read_unaligned();
							v119 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v120 = (((v54 as u64)) as *const u32).read_unaligned();
							v122 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
							v123 = iabe9aee5fa842d7a(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v99, a0, splat(v120 as u32), a3);
							v124 = fla((cx.fp as u64).wrapping_add(16128), 80);
							i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v99, a0, v123);
							v126 = fla((cx.fp as u64).wrapping_add(28160), 80);
							cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v99, 80);
							v128 = if2a65dbe57fc2e7a(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v99, v124, a3, splat(v122 as u32));
							v129 = i7b7f71453fd434f2(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v99, a0, v117, v119, v128);
							v132 = bsl_r(v99, cne_r(and_r(v129, splat(1)), splat(v51 as u32)), splat(if v107 { u32::MAX } else { 0 }));
							v134 = v132;
							break 'b15;
						}
					}
					v135 = v134;
					v136 = bic_r(v99, v135);
					v138 = bsl_r(v99, bsl_r(v136, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)), v69);
					v139 = orr_r(v68, v99);
					(v110, v111) = (v139, v138);
					break 'b14;
				} else {
					(v110, v111) = (v68, v69);
					break 'b14;
				}
			}
			v112 = bic_r(v70, v110);
			v113 = any(&v112);
			if v113 {
				v143 = orr_r(v96, splat(if ((!a2)) { u32::MAX } else { 0 }));
				v144 = and_r(v112, v143);
				v145 = bsl_r(v144, splat((0i64 as i32) as u32), v111);
				v146 = orr_r(v110, v144);
				v147 = bic_r(v112, v146);
				v148 = any(&v147);
				if v148 {
					v151 = (((v54 as u64)) as *const u32).read_unaligned();
					sta_u32(a4, v147, splat(v151 as u32));
					v153 = (((v54 as u64)) as *const u32).read_unaligned();
					v155 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v156 = iabe9aee5fa842d7a(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v147, a0, splat(v153 as u32), a3);
					v157 = fla((cx.fp as u64).wrapping_add(16128), 80);
					i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v147, a0, v156);
					v159 = fla((cx.fp as u64).wrapping_add(28160), 80);
					cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v147, 80);
					v161 = if2a65dbe57fc2e7a(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v147, v157, a3, splat(v155 as u32));
					v162 = (((v34 as u64)) as *const u32).read_unaligned();
					v163 = a1.wrapping_add(44u64);
					v164 = (((v163 as u64)) as *const u32).read_unaligned();
					v165 = i7b7f71453fd434f2(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v147, a0, v162, v164, v161);
					v166 = (cx.fp as u64).wrapping_add(7172);
					v167 = (((v166 as u64)) as *const u32).read_unaligned();
					v168 = (((v163 as u64)) as *const u32).read_unaligned();
					v169 = i7b7f71453fd434f2(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v147, a0, v167, v168, v161);
					v170 = and_r(v169, splat(1));
					v173 = ceq_r(v170, and_r(v165, splat(1)));
					v174 = and_r(v147, v173);
					v175 = bsl_r(v174, splat((0i64 as i32) as u32), v145);
					v176 = orr_r(v146, v174);
					v177 = bic_r(v147, v176);
					v179 = cne_r(v170, splat(v51 as u32));
					v180 = bic_r(v177, v179);
					v182 = bsl_r(v177, bsl_r(v180, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32)), v175);
					v103 = v182;
					break 'b11;
				} else {
					v103 = v145;
					break 'b11;
				}
			} else {
				v103 = v111;
				break 'b11;
			}
		} else {
			v103 = v69;
			break 'b11;
		}
	}
	return v103;
}

/// `consolidate_sort_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib08f72320e3e4967(cx: Cx) {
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
	i5793363637055136(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_settled`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib0a4bfcd67aad13f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u32, a4: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v11: u32;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v60: R<1>;
	let mut v58: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v88: R<1>;
	'b5: {
		v0 = k;
		v11 = 0u32;
		v17 = mul_r(splat(8u32 as u32), a2);
		v20 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v17, splat(0u32 as u32))));
		v23 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v20), 1);
		v27 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v23), splat(4u32 as u32))));
		v30 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v27), 1);
		v33 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v17, splat(5u32 as u32))));
		v36 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v33), 1);
		v37 = ceq_r(v30, splat(4294967295u32 as u32));
		v38 = v37;
		v39 = bic_r(v0, v38);
		v43 = orr_r(v37, cne_r(R(core::array::from_fn(|r| vshlq_u32(v30.0[r], vdupq_n_s32(-3)))), splat(a3 as u32)));
		v44 = and_r(v0, v43);
		v45 = bic_r(v0, v44);
		v46 = any(&v45);
		if v46 {
			'b6: {
				if ((a4 == 4u32)) {
					v53 = ceq_r(v36, splat(5u32 as u32));
					v56 = and_r(orr_r(v53, ceq_r(v36, splat(6u32 as u32))), splat(1));
					v60 = v56;
					break 'b6;
				} else {
					'b11: {
						v58 = (a4 == 3u32);
						if v58 {
							v67 = ceq_r(v36, splat(0u32 as u32));
							v70 = v67;
							break 'b11;
						} else {
							v70 = splat(if v58 { u32::MAX } else { 0 });
							break 'b11;
						}
					}
					v71 = v70;
					v72 = and_r(v45, v71);
					v75 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v17, splat(2u32 as u32))));
					v78 = ld_u32(base_on(&v72, 0u64.wrapping_add((a1 as u64))), ix_on(v72, v75), 1);
					v81 = and_r(and_r(v70, ceq_r(v78, splat(0u32 as u32))), splat(1));
					v60 = v81;
					break 'b6;
				}
			}
			'b12: {
				v62 = cne_r(v60, R([vdupq_n_u32(0); 1]));
				v63 = and_r(v45, v62);
				v64 = bic_r(v45, v62);
				v65 = any(&v63);
				if v65 {
					v83 = and_r(v30, splat(7));
					v86 = v83;
					break 'b12;
				} else {
					v86 = splat(v11 as u32);
					break 'b12;
				}
			}
			v88 = bsl_r(v45, bsl_r(v64, splat(4294967295u32 as u32), v86), splat(4294967295u32 as u32));
			v51 = v88;
			break 'b5;
		} else {
			v51 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v51;
}

/// `merge_digests`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib0c8bda0ed081a4a(cx: Cx) {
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
		v35 = (cx.tg as u64).wrapping_add(528);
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
	i0c2ed11bdffc2cdd(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `ch_lower`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib134dafe5de88e47(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u32, a4: R<1>) -> R<1> {
	let mut v23: R<1>;
	let mut v31: u32;
	let mut v33: i64;
	let mut v51: u32;
	let mut v53: u32;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v77: u32;
	let mut v78: i64;
	let mut v80: u32;
	let mut v81: i64;
	let mut v82: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v92: R<2>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v85: R<1>;
	let mut v97: bool;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v107: i64;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v111: R<2>;
	let mut v114: R<1>;
	let mut v116: R<2>;
	let mut v119: R<1>;
	let mut v121: R<2>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v126: R<2>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v133: R<1>;
	let mut v135: R<2>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v143: R<1>;
	let mut v145: R<2>;
	let mut v146: R<1>;
	let mut v150: R<1>;
	let mut v152: R<2>;
	let mut v154: R<1>;
	let mut v158: R<1>;
	let mut v162: R<1>;
	let mut v166: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v198: R<1>;
	let mut v201: R<1>;
	let mut v215: R<1>;
	let mut v219: R<1>;
	let mut v223: R<1>;
	let mut v227: R<1>;
	let mut v231: R<1>;
	let mut v235: R<1>;
	let mut v239: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v259: bool;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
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
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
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
	let mut v273: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v437: bool;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<1>;
	let mut v287: R<1>;
	let mut v289: R<1>;
	let mut v291: R<2>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v383: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: bool;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v306: R<2>;
	let mut v307: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v315: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: bool;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v452: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: bool;
	let mut v443: R<1>;
	let mut v444: bool;
	let mut v341: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: bool;
	let mut v380: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: bool;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v1206: R<1>;
	let mut v1207: bool;
	let mut v344: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v351: R<1>;
	let mut v355: R<1>;
	let mut v361: R<1>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v369: R<1>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v532: R<1>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v535: R<1>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v478: R<1>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<1>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v502: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v1211: R<1>;
	let mut v1217: R<1>;
	let mut v1223: R<1>;
	let mut v1229: R<1>;
	let mut v1235: R<1>;
	let mut v1241: R<1>;
	let mut v1247: R<1>;
	let mut v1253: R<1>;
	let mut v1258: R<1>;
	let mut v1259: R<1>;
	let mut v1262: R<1>;
	let mut v1263: R<1>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v540: R<1>;
	let mut v549: bool;
	let mut v1264: R<1>;
	let mut v1265: bool;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v562: bool;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v1268: R<1>;
	let mut v1274: R<1>;
	let mut v1280: R<1>;
	let mut v1286: R<1>;
	let mut v1292: R<1>;
	let mut v1298: R<1>;
	let mut v1304: R<1>;
	let mut v1310: R<1>;
	let mut v1311: R<1>;
	let mut v1312: R<1>;
	let mut v1313: R<1>;
	let mut v1314: R<1>;
	let mut v565: R<2>;
	let mut v566: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v570: R<1>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v573: bool;
	let mut v556: R<1>;
	let mut v557: bool;
	let mut v1315: bool;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v578: R<1>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v585: bool;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v624: bool;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v1324: R<1>;
	let mut v1325: R<1>;
	let mut v1326: bool;
	let mut v1317: R<1>;
	let mut v1318: R<1>;
	let mut v1319: R<1>;
	let mut v595: R<1>;
	let mut v596: R<1>;
	let mut v597: R<1>;
	let mut v598: bool;
	let mut v592: R<1>;
	let mut v593: bool;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v661: R<1>;
	let mut v654: R<1>;
	let mut v655: bool;
	let mut v1329: R<1>;
	let mut v1331: R<1>;
	let mut v1332: R<1>;
	let mut v1333: R<1>;
	let mut v1334: R<1>;
	let mut v1335: R<1>;
	let mut v1336: bool;
	let mut v1320: R<1>;
	let mut v1321: bool;
	let mut v601: R<2>;
	let mut v602: R<1>;
	let mut v604: R<1>;
	let mut v607: R<1>;
	let mut v617: R<1>;
	let mut v662: bool;
	let mut v1203: R<1>;
	let mut v1339: R<2>;
	let mut v1340: R<2>;
	let mut v1341: R<1>;
	let mut v1342: R<1>;
	let mut v1344: R<1>;
	let mut v1346: R<1>;
	let mut v1347: R<1>;
	let mut v1348: R<1>;
	let mut v1349: bool;
	let mut v1352: R<1>;
	let mut v1353: R<1>;
	let mut v1354: R<1>;
	let mut v1434: R<1>;
	let mut v1439: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v614: R<1>;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v1358: R<2>;
	let mut v1359: R<1>;
	let mut v1361: R<1>;
	let mut v1362: R<1>;
	let mut v1363: R<1>;
	let mut v1364: R<1>;
	let mut v1365: R<1>;
	let mut v1366: R<1>;
	let mut v1369: R<1>;
	let mut v1372: R<1>;
	let mut v1373: R<1>;
	let mut v1376: R<1>;
	let mut v1377: R<1>;
	let mut v1378: R<1>;
	let mut v1379: R<1>;
	let mut v1355: R<1>;
	let mut v1356: bool;
	let mut v678: bool;
	let mut v1381: R<1>;
	let mut v1382: R<1>;
	let mut v1383: R<1>;
	let mut v1384: R<1>;
	let mut v1385: R<1>;
	let mut v1387: R<1>;
	let mut v1388: R<1>;
	let mut v1389: R<1>;
	let mut v1390: R<1>;
	let mut v1391: R<1>;
	let mut v1392: bool;
	let mut v1429: R<1>;
	let mut v699: R<1>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v704: bool;
	let mut v680: R<1>;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v746: R<1>;
	let mut v747: R<1>;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v751: R<1>;
	let mut v752: R<1>;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v764: bool;
	let mut v767: R<1>;
	let mut v768: R<1>;
	let mut v769: R<1>;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v774: R<1>;
	let mut v775: R<1>;
	let mut v776: R<1>;
	let mut v1396: R<1>;
	let mut v1398: R<1>;
	let mut v1404: R<1>;
	let mut v1410: R<1>;
	let mut v1412: R<2>;
	let mut v1413: R<2>;
	let mut v1418: R<1>;
	let mut v1420: R<2>;
	let mut v1421: R<2>;
	let mut v709: R<1>;
	let mut v711: R<2>;
	let mut v712: R<1>;
	let mut v714: R<2>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: R<1>;
	let mut v718: bool;
	let mut v683: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v780: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v786: bool;
	let mut v777: R<1>;
	let mut v778: bool;
	let mut v721: R<1>;
	let mut v723: R<2>;
	let mut v725: R<1>;
	let mut v728: R<1>;
	let mut v729: R<2>;
	let mut v789: R<1>;
	let mut v790: R<1>;
	let mut v791: bool;
	let mut v794: R<1>;
	let mut v830: R<1>;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v835: bool;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v734: bool;
	let mut v814: R<1>;
	let mut v815: R<1>;
	let mut v816: R<1>;
	let mut v817: bool;
	let mut v820: R<1>;
	let mut v797: R<1>;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v801: R<1>;
	let mut v802: R<1>;
	let mut v803: R<1>;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v839: R<1>;
	let mut v840: R<1>;
	let mut v841: R<1>;
	let mut v842: R<1>;
	let mut v843: bool;
	let mut v846: R<1>;
	let mut v847: R<1>;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v850: R<1>;
	let mut v851: R<1>;
	let mut v852: R<1>;
	let mut v853: R<1>;
	let mut v854: R<1>;
	let mut v855: R<1>;
	let mut v856: R<1>;
	let mut v857: R<1>;
	let mut v858: R<1>;
	let mut v859: R<1>;
	let mut v737: R<1>;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v827: R<1>;
	let mut v821: R<1>;
	let mut v911: R<1>;
	let mut v912: R<1>;
	let mut v913: R<1>;
	let mut v914: R<1>;
	let mut v916: R<1>;
	let mut v917: R<1>;
	let mut v918: R<1>;
	let mut v919: R<1>;
	let mut v921: R<1>;
	let mut v922: R<1>;
	let mut v923: R<1>;
	let mut v925: R<1>;
	let mut v926: R<1>;
	let mut v927: R<1>;
	let mut v928: R<1>;
	let mut v931: R<1>;
	let mut v932: R<1>;
	let mut v933: R<1>;
	let mut v934: R<1>;
	let mut v861: R<1>;
	let mut v867: R<1>;
	let mut v869: R<2>;
	let mut v874: R<1>;
	let mut v880: R<1>;
	let mut v882: R<2>;
	let mut v884: R<1>;
	let mut v890: R<1>;
	let mut v892: R<2>;
	let mut v897: R<1>;
	let mut v899: R<2>;
	let mut v900: R<2>;
	let mut v905: R<1>;
	let mut v1052: R<1>;
	let mut v1053: R<1>;
	let mut v1054: R<1>;
	let mut v1055: R<1>;
	let mut v828: R<1>;
	let mut v936: R<1>;
	let mut v937: R<1>;
	let mut v938: bool;
	let mut v1056: bool;
	let mut v940: R<2>;
	let mut v941: R<1>;
	let mut v942: R<1>;
	let mut v943: R<1>;
	let mut v944: R<1>;
	let mut v945: bool;
	let mut v948: R<1>;
	let mut v949: R<1>;
	let mut v950: R<1>;
	let mut v951: R<1>;
	let mut v952: R<1>;
	let mut v953: R<1>;
	let mut v954: R<1>;
	let mut v955: R<1>;
	let mut v1076: R<1>;
	let mut v1077: R<1>;
	let mut v1078: bool;
	let mut v1058: R<1>;
	let mut v1059: R<1>;
	let mut v962: R<2>;
	let mut v963: R<2>;
	let mut v964: R<1>;
	let mut v966: R<1>;
	let mut v969: R<1>;
	let mut v957: R<1>;
	let mut v958: R<1>;
	let mut v959: R<1>;
	let mut v960: bool;
	let mut v1081: R<2>;
	let mut v1082: R<1>;
	let mut v1083: R<2>;
	let mut v1084: R<2>;
	let mut v1085: R<1>;
	let mut v1086: R<1>;
	let mut v1088: R<1>;
	let mut v1090: R<1>;
	let mut v1092: R<2>;
	let mut v1095: R<1>;
	let mut v1096: R<1>;
	let mut v1097: bool;
	let mut v1062: R<1>;
	let mut v1069: R<1>;
	let mut v1071: R<1>;
	let mut v1072: R<1>;
	let mut v1073: R<1>;
	let mut v970: R<1>;
	let mut v971: R<1>;
	let mut v972: bool;
	let mut v1037: R<1>;
	let mut v1040: R<1>;
	let mut v1100: R<2>;
	let mut v1101: R<1>;
	let mut v1102: R<1>;
	let mut v1105: R<1>;
	let mut v1106: R<1>;
	let mut v1107: R<1>;
	let mut v1108: R<1>;
	let mut v1111: R<1>;
	let mut v1113: R<2>;
	let mut v1114: R<1>;
	let mut v1115: R<1>;
	let mut v1116: bool;
	let mut v1119: R<1>;
	let mut v1120: R<1>;
	let mut v1121: R<1>;
	let mut v974: R<2>;
	let mut v975: R<2>;
	let mut v976: R<1>;
	let mut v978: R<1>;
	let mut v979: R<1>;
	let mut v980: bool;
	let mut v1045: R<1>;
	let mut v1046: R<1>;
	let mut v1047: R<1>;
	let mut v1048: R<1>;
	let mut v1050: R<1>;
	let mut v1160: R<1>;
	let mut v1161: R<1>;
	let mut v1162: R<1>;
	let mut v1163: R<1>;
	let mut v1164: R<1>;
	let mut v1165: R<1>;
	let mut v1166: bool;
	let mut v1122: R<1>;
	let mut v1124: R<1>;
	let mut v1127: R<1>;
	let mut v1128: R<1>;
	let mut v1131: R<1>;
	let mut v1135: R<1>;
	let mut v1141: R<1>;
	let mut v1143: R<2>;
	let mut v1144: R<2>;
	let mut v1149: R<1>;
	let mut v1151: R<2>;
	let mut v1152: R<2>;
	let mut v1157: R<1>;
	let mut v1158: bool;
	let mut v985: R<1>;
	let mut v988: R<1>;
	let mut v990: R<1>;
	let mut v991: R<1>;
	let mut v992: R<1>;
	let mut v993: R<1>;
	let mut v994: R<1>;
	let mut v995: bool;
	let mut v1170: R<1>;
	let mut v1173: R<1>;
	let mut v1174: R<1>;
	let mut v1175: R<1>;
	let mut v1176: bool;
	let mut v1199: R<1>;
	let mut v1000: R<1>;
	let mut v1001: R<1>;
	let mut v1003: R<1>;
	let mut v1004: R<1>;
	let mut v1005: R<1>;
	let mut v1006: R<1>;
	let mut v1008: R<1>;
	let mut v1009: R<1>;
	let mut v1010: R<1>;
	let mut v1011: R<1>;
	let mut v1013: R<1>;
	let mut v1014: R<1>;
	let mut v1015: R<1>;
	let mut v1017: R<1>;
	let mut v1018: R<1>;
	let mut v1019: R<1>;
	let mut v1020: R<1>;
	let mut v1022: R<1>;
	let mut v1025: R<1>;
	let mut v1026: R<1>;
	let mut v1027: R<1>;
	let mut v1028: R<1>;
	let mut v1029: R<1>;
	let mut v1030: R<1>;
	let mut v1031: R<1>;
	let mut v1179: R<1>;
	let mut v1182: R<1>;
	let mut v1032: R<1>;
	let mut v1033: R<1>;
	let mut v1034: R<1>;
	let mut v1183: bool;
	let mut v1186: R<1>;
	let mut v1187: R<1>;
	let mut v1188: R<1>;
	let mut v1190: R<1>;
	let mut v1192: R<1>;
	let mut v1195: R<1>;
	'b4: {
		v23 = k;
		v31 = 0u32;
		v33 = 0i64;
		v51 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v53 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v54 = icbbabf6f76bd135d(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v23, a0, a2);
		v56 = ceq_r(v54, splat(4294967295u32 as u32));
		v57 = and_r(v23, v56);
		v58 = bic_r(v23, v57);
		v59 = any(&v58);
		if v59 {
			v61 = idc3e5007d0a12a60(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v58, a0, v51, a2);
			v62 = fla((cx.fp as u64).wrapping_add(25856), 80);
			i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v58, a0, v61);
			v64 = fla((cx.fp as u64).wrapping_add(37888), 80);
			cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(37888), &v58, 80);
			v66 = if2a65dbe57fc2e7a(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v58, v62, a2, splat(0u32 as u32));
			v67 = idc3e5007d0a12a60(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v58, a0, v51, a2);
			i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v58, a0, v67);
			cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(37888), &v58, 80);
			v70 = if2a65dbe57fc2e7a(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v58, v62, a2, splat(1u32 as u32));
			v71 = idc3e5007d0a12a60(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v58, a0, v51, a2);
			i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v58, a0, v71);
			cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(37888), &v58, 80);
			v74 = if2a65dbe57fc2e7a(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v58, v62, a2, splat(2u32 as u32));
			v75 = id38a23d3373284a2(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v58, a0, a1, v66, v70);
			v77 = (((a1.wrapping_add(412u64) as u64)) as *const u32).read_unaligned();
			v78 = (v77 as i64);
			v80 = (((a1.wrapping_add(408u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 as i64);
			v82 = ie9876d6199f19c0f(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v58, a0, v66, v70, true, (0i64 as i64), (0i64 as i64));
			(v87, v88, v89, v90, v91, v92, v93, v94, v95, v96) = (v58, v82, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat64(v33 as u64), splat(0u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v97 = any(&v87);
					if v97 {
						v174 = cne_r(v88, splat(4294967295u32 as u32));
						v175 = and_r(v87, v174);
						v176 = any(&v175);
						if v176 {
							'b14: {
								v179 = ica6c5fa161c7bf52(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v175, a0, v88);
								v180 = bsl_w(v175, v179, v89);
								v181 = i2d2bf98aff385bcc(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v175, a0, v88);
								v182 = bsl_w(v175, v181, v90);
								v183 = bsl_r(v175, splat(if false { u32::MAX } else { 0 }), v91);
								v184 = idc3e5007d0a12a60(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v175, a0, v53, v88);
								i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v175, a0, v184);
								cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(37888), &v175, 80);
								v187 = if2a65dbe57fc2e7a(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v175, v62, v88, splat(4u32 as u32));
								v188 = bsl_w(v175, v187, v92);
								v190 = ne64(v188, splat64(v78 as u64));
								v191 = and_r(v175, v190);
								v193 = bsl_r(v191, add_r(v93, splat(1u32 as u32)), v93);
								v194 = (a3 > 0u32);
								if v194 {
									v198 = bsl_r(v191, ceq_r(v193, splat(a3 as u32)), splat(if v194 { u32::MAX } else { 0 }));
									v201 = v198;
									break 'b14;
								} else {
									v201 = splat(if v194 { u32::MAX } else { 0 });
									break 'b14;
								}
							}
							v202 = v201;
							v203 = and_r(v191, v202);
							v204 = bsl_r(v203, v88, v94);
							v205 = bsl_r(v203, v95, v96);
							v207 = bsl_r(v175, add_r(v95, splat(1u32 as u32)), v95);
							v208 = bic_r(v175, v57);
							v209 = any(&v208);
							if v209 {
								v211 = ie1e27e936c4e3713(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v208, a0, v66, v70, v183, v180, v182);
								v212 = bsl_r(v208, v211, v88);
								(v87, v88, v89, v90, v91, v92, v93, v94, v95, v96) = (v208, v212, v180, v182, v183, v188, v193, v204, v207, v205);
								continue 'l3;
							} else {
								(v99, v100, v101, v102) = (v193, v205, v207, v204);
								break 'b9;
							}
						} else {
							(v99, v100, v101, v102) = (v93, v96, v95, v94);
							break 'b9;
						}
					} else {
						(v99, v100, v101, v102) = (v93, v96, v95, v94);
						break 'b9;
					}
				}
				'b16: {
					v103 = ceq_r(v75, R([vdupq_n_u32(0); 1]));
					v106 = and_r(v103, ceq_r(splat(a3 as u32), add_r(v99, splat(1u32 as u32))));
					v107 = ((-1i64 as i32) as i64);
					v108 = ib63e0d22213a2823(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v58, a0, v66, v70, v107, v107);
					v109 = add_r(a4, splat(0u32 as u32));
					v111 = add64(splat64(a1 as u64), cat_w(v109, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v109); stj_u32(v58, (lo::<1, 2>(v66)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v114 = add_r(a4, splat(4u32 as u32));
					v116 = add64(splat64(a1 as u64), cat_w(v114, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v114); stj_u32(v58, (lo::<1, 2>(v70)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v119 = add_r(a4, splat(8u32 as u32));
					v121 = add64(splat64(a1 as u64), cat_w(v119, R([vdupq_n_u32(0); 1])));
					v122 = lo::<1, 2>(v74);
					{ let i = words1(v119); stj_u32(v58, v122, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v124 = add_r(a4, splat(12u32 as u32));
					v126 = add64(splat64(a1 as u64), cat_w(v124, R([vdupq_n_u32(0); 1])));
					v127 = idfc2794ded5df417(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v58, a0, v66);
					{ let i = words1(v124); stj_u32(v58, v127, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v129 = add_r(a4, splat(16u32 as u32));
					{ let i = words1(v129); stj_u32(v58, v100, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v133 = add_r(a4, splat(20u32 as u32));
					v135 = add64(splat64(a1 as u64), cat_w(v133, R([vdupq_n_u32(0); 1])));
					v136 = v75;
					v137 = bic_r(v58, v136);
					v138 = v106;
					v139 = bic_r(v137, v138);
					{ let i = words1(v133); stj_u32(v58, bsl_r(v137, bsl_r(v139, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v143 = add_r(a4, splat(24u32 as u32));
					v145 = add64(splat64(a1 as u64), cat_w(v143, R([vdupq_n_u32(0); 1])));
					v146 = bic_r(v58, v138);
					{ let i = words1(v143); stj_u32(v58, add_r(v101, bsl_r(v146, splat(0u32 as u32), splat(1u32 as u32))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v150 = add_r(a4, splat(28u32 as u32));
					v152 = add64(splat64(a1 as u64), cat_w(v150, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v150); stj_u32(v58, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v154 = add_r(a4, splat(32u32 as u32));
					{ let i = words1(v154); stj_u32(v58, v108, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v158 = add_r(a4, splat(36u32 as u32));
					{ let i = words1(v158); stj_u32(v58, a2, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v162 = add_r(a4, splat(40u32 as u32));
					{ let i = words1(v162); stj_u32(v58, splat(a3 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v166 = add_r(a4, splat(44u32 as u32));
					{ let i = words1(v166); stj_u32(v58, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v170 = and_r(v58, v138);
					v171 = any(&v170);
					if v171 {
						v215 = add_r(a4, splat(48u32 as u32));
						{ let i = words1(v215); stj_u32(v170, splat(7u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v219 = add_r(a4, splat(52u32 as u32));
						{ let i = words1(v219); stj_u32(v170, v122, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v223 = add_r(a4, splat(56u32 as u32));
						{ let i = words1(v223); stj_u32(v170, v108, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v227 = add_r(a4, splat(60u32 as u32));
						{ let i = words1(v227); stj_u32(v170, splat(511u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v231 = add_r(a4, splat(64u32 as u32));
						{ let i = words1(v231); stj_u32(v170, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v235 = add_r(a4, splat(68u32 as u32));
						{ let i = words1(v235); stj_u32(v170, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v239 = add_r(a4, splat(72u32 as u32));
						{ let i = words1(v239); stj_u32(v170, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						(v254, v255, v256, v257, v258) = (v170, splat(0u32 as u32), splat(0u32 as u32), v57, splat(0u32 as u32));
						'l15: loop {
							'b25: {
								v259 = any(&v254);
								if v259 {
									v268 = clt_r(v255, v108);
									v269 = and_r(v254, v268);
									v270 = any(&v269);
									if v270 {
										'b35: {
											v273 = i1c5ffcd2a8889129(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v269, a0, v66, v70, v107, v107, v255);
											v275 = ceq_r(v273, splat(4294967295u32 as u32));
											v276 = and_r(v269, v275);
											v277 = bsl_r(v276, splat(8u32 as u32), v256);
											v278 = orr_r(v257, v276);
											v279 = bic_r(v269, v278);
											v280 = any(&v279);
											if v280 {
												'b41: {
													v283 = cat_w(v273, R([vdupq_n_u32(0); 1]));
													v284 = fla((cx.fp as u64).wrapping_add(13056), 8);
													v285 = ifbce97497aedc454(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v279, a0, v66, v283, v284);
													v287 = add_r(splat(20u32 as u32), mul_r(splat(4u32 as u32), v255));
													v289 = add_r(a4, mul_r(splat(4u32 as u32), v287));
													v291 = add64(splat64(a1 as u64), cat_w(v289, R([vdupq_n_u32(0); 1])));
													{ let i = words1(v289); stj_u32(v279, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v294 = ceq_r(v285, splat(1u32 as u32));
													v295 = and_r(v279, v294);
													v296 = bic_r(v279, v294);
													v297 = any(&v295);
													if v297 {
														v306 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
														v307 = ieb8e2c9212abc90c(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v295, a1, a4, v287, v306);
														v309 = cne_r(v307, splat(4294967295u32 as u32));
														v310 = and_r(v295, v309);
														v311 = bic_r(v295, v309);
														v312 = bsl_r(v310, splat(3u32 as u32), v285);
														v315 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v307, splat(1u32 as u32))));
														v318 = ld_u32(base_on(&v310, 0u64.wrapping_add((a1 as u64))), ix_on(v310, v315), 1);
														v319 = bsl_r(v310, v318, splat(0u32 as u32));
														v320 = any(&v311);
														if v320 {
															v341 = bsl_r(v311, orr_r(splat(65024u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v255.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), v319);
															(v323, v324) = (v312, v341);
															break 'b41;
														} else {
															(v323, v324) = (v312, v319);
															break 'b41;
														}
													} else {
														(v323, v324) = (v285, splat(0u32 as u32));
														break 'b41;
													}
												}
												v326 = ceq_r(v323, splat(6u32 as u32));
												v327 = and_r(v296, v326);
												v328 = bic_r(v296, v326);
												v329 = bsl_r(v327, splat(6u32 as u32), v277);
												v330 = orr_r(v278, v327);
												v332 = ceq_r(v323, splat(0u32 as u32));
												v333 = and_r(v328, v332);
												v334 = bsl_r(v333, splat(8u32 as u32), v329);
												v335 = orr_r(v330, v333);
												v336 = bic_r(v279, v335);
												v337 = any(&v336);
												if v337 {
													v344 = ceq_r(v323, splat(4u32 as u32));
													v347 = orr_r(v344, ceq_r(v323, splat(5u32 as u32)));
													v348 = and_r(v336, v347);
													v351 = bsl_r(v348, orr_r(v258, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v255.0[r], vdupq_n_u32(31))))))), v258);
													{ let i = words1(v289); stj_u32(v336, v323, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v355 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v287, splat(1u32 as u32))));
													{ let i = words1(v355); stj_u32(v336, v324, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v361 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v287, splat(2u32 as u32))));
													v363 = add64(splat64(a1 as u64), cat_w(v361, R([vdupq_n_u32(0); 1])));
													v364 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
													{ let i = words1(v361); stj_u32(v336, (lo::<1, 2>(v364)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v369 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v287, splat(3u32 as u32))));
													v371 = add64(splat64(a1 as u64), cat_w(v369, R([vdupq_n_u32(0); 1])));
													v372 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
													{ let i = words1(v369); stj_u32(v336, (lo::<1, 2>(shr64(v372, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													(v300, v301, v302) = (v335, v334, v351);
													break 'b35;
												} else {
													(v300, v301, v302) = (v335, v334, v258);
													break 'b35;
												}
											} else {
												(v300, v301, v302) = (v278, v277, v258);
												break 'b35;
											}
										}
										v303 = bic_r(v269, v300);
										v304 = any(&v303);
										if v304 {
											v380 = bsl_r(v303, add_r(v255, splat(1u32 as u32)), v255);
											(v254, v255, v256, v257, v258) = (v303, v380, v301, v300, v302);
											continue 'l15;
										} else {
											(v261, v262, v263) = (v300, v302, v301);
											break 'b25;
										}
									} else {
										(v261, v262, v263) = (v257, v258, v256);
										break 'b25;
									}
								} else {
									(v261, v262, v263) = (v257, v258, v256);
									break 'b25;
								}
							}
							v264 = bic_r(v170, v261);
							v265 = any(&v264);
							if v265 {
								v383 = add_r(a4, splat(76u32 as u32));
								{ let i = words1(v383); stj_u32(v264, v262, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v390 = bsl_r(v264, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v108))), splat(12u32 as u32));
								v391 = bsl_r(v264, splat(1u32 as u32), splat(0u32 as u32));
								v392 = bsl_r(v264, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
								(v245, v246, v247, v248, v249, v250) = (v261, v255, v390, v263, v392, v391);
								break 'b16;
							} else {
								(v245, v246, v247, v248, v249, v250) = (v261, v255, splat(12u32 as u32), v263, splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32));
								break 'b16;
							}
						}
					} else {
						(v245, v246, v247, v248, v249, v250) = (v57, splat(v31 as u32), splat(12u32 as u32), splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32));
						break 'b16;
					}
				}
				v251 = bic_r(v58, v245);
				v252 = any(&v251);
				if v252 {
					(v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410, v411, v412, v413, v414, v415, v416, v417, v418, v419, v420, v421, v422, v423, v424, v425, v426, v427, v428, v429, v430, v431, v432, v433, v434, v435, v436) = (v251, splat(0u32 as u32), v246, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64(v33 as u64), splat64(v33 as u64), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), v247, splat(v31 as u32), v248, v245, splat(v31 as u32), splat64(v33 as u64), splat64(v33 as u64), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), v249, splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), v250, splat(v31 as u32));
					'l26: loop {
						'b38: {
							v437 = any(&v397);
							if v437 {
								v447 = clt_r(v398, v101);
								v448 = and_r(v397, v447);
								v449 = any(&v448);
								if v449 {
									'b52: {
										v452 = ceq_r(v398, splat(0u32 as u32));
										v454 = and_r(v452, cne_r(v102, splat(4294967295u32 as u32)));
										v455 = v454;
										v456 = and_r(v448, v455);
										v457 = bic_r(v448, v455);
										v458 = bsl_r(v456, v102, v399);
										v459 = any(&v457);
										if v459 {
											'b55: {
												v462 = ie1e27e936c4e3713(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v457, a0, v66, v70, v400, v401, v402);
												v463 = bsl_r(v457, v462, v458);
												v465 = ceq_r(v463, v102);
												v466 = and_r(v457, v465);
												v467 = any(&v466);
												if v467 {
													v523 = ica6c5fa161c7bf52(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v466, a0, v463);
													v524 = bsl_w(v466, v523, v401);
													v525 = i2d2bf98aff385bcc(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v466, a0, v463);
													v526 = bsl_w(v466, v525, v402);
													v527 = bsl_r(v466, splat(if false { u32::MAX } else { 0 }), v400);
													v528 = ie1e27e936c4e3713(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v466, a0, v66, v70, v527, v524, v526);
													v529 = bsl_r(v466, v528, v463);
													(v532, v533, v534, v535) = (v529, v524, v526, v527);
													break 'b55;
												} else {
													(v532, v533, v534, v535) = (v463, v401, v402, v400);
													break 'b55;
												}
											}
											v536 = ica6c5fa161c7bf52(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v457, a0, v532);
											v537 = bsl_w(v457, v536, v533);
											v538 = i2d2bf98aff385bcc(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v457, a0, v532);
											v539 = bsl_w(v457, v538, v534);
											v540 = bsl_r(v457, splat(if false { u32::MAX } else { 0 }), v535);
											(v470, v471, v472, v473) = (v532, v540, v537, v539);
											break 'b52;
										} else {
											(v470, v471, v472, v473) = (v458, v400, v401, v402);
											break 'b52;
										}
									}
									v474 = ica6c5fa161c7bf52(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v448, a0, v470);
									v475 = fla((cx.fp as u64).wrapping_add(13056), 8);
									v476 = i2d2bf98aff385bcc(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v448, a0, v470);
									{ let i = words1(iota(0)); stj_u64(v448, v476, |j| (((cx.fp as u64).wrapping_add(13056)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
									v478 = idc3e5007d0a12a60(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v448, a0, v53, v470);
									i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v448, a0, v478);
									cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(37888), &v448, 80);
									v481 = if2a65dbe57fc2e7a(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v448, v62, v470, splat(4u32 as u32));
									v482 = bsl_w(v448, v481, v403);
									v483 = idc3e5007d0a12a60(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v448, a0, v53, v470);
									i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v448, a0, v483);
									cpyb((cx.fp as u64).wrapping_add(25856), (cx.fp as u64).wrapping_add(37888), &v448, 80);
									v486 = if2a65dbe57fc2e7a(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v448, v62, v470, splat(5u32 as u32));
									v487 = bsl_w(v448, v486, v404);
									v488 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
									v489 = iacfc045aa9345c87(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v448, a0, v66, v70, v474, v488);
									v490 = ceq_r(v102, splat(4294967295u32 as u32));
									v492 = orr_r(v490, v452);
									v493 = and_r(v448, v492);
									v494 = bic_r(v448, v492);
									v495 = bsl_r(v493, v398, v405);
									v496 = sub_r(v398, splat(1u32 as u32));
									v498 = cgt_r(v398, v100);
									v499 = and_r(v494, v498);
									v500 = bic_r(v494, v498);
									v502 = bsl_r(v500, splat(0u32 as u32), bsl_r(v499, splat(1u32 as u32), v406));
									v504 = bsl_r(v494, add_r(v496, v502), v495);
									v505 = eq64(v482, splat64(v78 as u64));
									v507 = orr_r(v490, v505);
									v508 = and_r(v448, v507);
									v509 = bic_r(v448, v507);
									v510 = bsl_r(v508, splat(0u32 as u32), v407);
									v511 = and_r(v509, v455);
									v512 = bic_r(v509, v455);
									v513 = bsl_r(v511, splat(2u32 as u32), v408);
									v515 = clt_r(v504, v100);
									v516 = and_r(v512, v515);
									v517 = bic_r(v512, v515);
									v519 = bsl_r(v517, splat(3u32 as u32), bsl_r(v516, splat(4u32 as u32), v409));
									v520 = bsl_r(v512, v519, v513);
									v521 = bsl_r(v509, v520, v510);
									(v542, v543, v544, v545, v546, v547, v548) = (v448, splat(0u32 as u32), v411, v412, v413, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
									'l56: loop {
										'b64: {
											v549 = any(&v542);
											if v549 {
												v560 = clt_r(v543, v489);
												v561 = and_r(v542, v560);
												v562 = any(&v561);
												if v562 {
													'b74: {
														v565 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
														v566 = i3a8e96be0f849acd(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v561, a0, v66, v70, v474, v565, v543);
														v568 = ceq_r(v566, splat(4294967295u32 as u32));
														v569 = and_r(v561, v568);
														v570 = bsl_r(v569, splat(8u32 as u32), v545);
														v571 = orr_r(v546, v569);
														v572 = bic_r(v561, v571);
														v573 = any(&v572);
														if v573 {
															v576 = cat_w(v566, R([vdupq_n_u32(0); 1]));
															v577 = fla((cx.fp as u64).wrapping_add(15872), 8);
															v578 = ifbce97497aedc454(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v572, a0, v66, v576, v577);
															v580 = ceq_r(v578, splat(0u32 as u32));
															v581 = and_r(v572, v580);
															v582 = bsl_r(v581, splat(8u32 as u32), v570);
															v583 = orr_r(v571, v581);
															v584 = bic_r(v572, v583);
															v585 = any(&v584);
															if v585 {
																'b92: {
																	v595 = ceq_r(v578, splat(1u32 as u32));
																	v596 = v595;
																	v597 = and_r(v584, v596);
																	v598 = any(&v597);
																	if v598 {
																		v601 = ld64n((cx.fp as u64).wrapping_add(15872) as u64);
																		v602 = ieb8e2c9212abc90c(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v597, a1, a4, v410, v601);
																		v604 = bsl_r(v597, ceq_r(v602, splat(4294967295u32 as u32)), v595);
																		v607 = v604;
																		break 'b92;
																	} else {
																		v607 = v595;
																		break 'b92;
																	}
																}
																v608 = v607;
																v609 = and_r(v584, v608);
																v610 = bsl_r(v609, splat(if true { u32::MAX } else { 0 }), v547);
																v612 = ceq_r(v578, splat(6u32 as u32));
																v613 = and_r(v584, v612);
																v614 = bsl_r(v613, splat(if true { u32::MAX } else { 0 }), v548);
																(v588, v589, v590, v591) = (v583, v582, v610, v614);
																break 'b74;
															} else {
																(v588, v589, v590, v591) = (v583, v582, v547, v548);
																break 'b74;
															}
														} else {
															(v588, v589, v590, v591) = (v571, v570, v547, v548);
															break 'b74;
														}
													}
													v592 = bic_r(v561, v588);
													v593 = any(&v592);
													if v593 {
														v617 = bsl_r(v592, add_r(v543, splat(1u32 as u32)), v543);
														(v542, v543, v544, v545, v546, v547, v548) = (v592, v617, v566, v589, v588, v590, v591);
														continue 'l56;
													} else {
														(v551, v552, v553, v554, v555) = (v588, v589, v590, v591, v566);
														break 'b64;
													}
												} else {
													(v551, v552, v553, v554, v555) = (v546, v545, v547, v548, v544);
													break 'b64;
												}
											} else {
												(v551, v552, v553, v554, v555) = (v546, v545, v547, v548, v544);
												break 'b64;
											}
										}
										'b77: {
											v556 = bic_r(v448, v551);
											v557 = any(&v556);
											if v557 {
												'b85: {
													v620 = v505;
													v621 = and_r(v556, v620);
													v622 = bic_r(v556, v620);
													v623 = bsl_r(v621, splat(4294967295u32 as u32), v414);
													v624 = any(&v622);
													if v624 {
														v657 = ifa12e76e79637e64(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v622, a1, v487, v489);
														v658 = bsl_r(v622, v657, v623);
														v661 = v658;
														break 'b85;
													} else {
														v661 = v623;
														break 'b85;
													}
												}
												'b99: {
													v662 = any(&v621);
													if v662 {
														(v673, v674, v675, v676, v677) = (v621, splat(0u32 as u32), splat(4294967295u32 as u32), v415, v416);
														'l98: loop {
															'b111: {
																v678 = any(&v673);
																if v678 {
																	v699 = clt_r(v674, splat(6u32 as u32));
																	v702 = and_r(v699, ceq_r(v675, splat(4294967295u32 as u32)));
																	v703 = and_r(v673, v702);
																	v704 = any(&v703);
																	if v704 {
																		'b121: {
																			v709 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(7u32 as u32), v674)));
																			v711 = add64(splat64(a1 as u64), cat_w(v709, R([vdupq_n_u32(0); 1])));
																			v712 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v703, v709), 1);
																			v714 = bsl_w(v703, cat_w(v712, R([vdupq_n_u32(0); 1])), v676);
																			v715 = ne64(v714, splat64((0i64 as i64) as u64));
																			v716 = v715;
																			v717 = and_r(v703, v716);
																			v718 = any(&v717);
																			if v718 {
																				v721 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v717, v709), 1);
																				v723 = bsl_w(v717, cat_w(v721, R([vdupq_n_u32(0); 1])), v677);
																				v725 = bsl_r(v717, eq64(v723, v487), v715);
																				(v728, v729) = (v725, v723);
																				break 'b121;
																			} else {
																				(v728, v729) = (v715, v677);
																				break 'b121;
																			}
																		}
																		v730 = v728;
																		v731 = and_r(v703, v730);
																		v732 = bsl_r(v731, v674, v675);
																		v733 = bic_r(v703, v551);
																		v734 = any(&v733);
																		if v734 {
																			v737 = bsl_r(v733, add_r(v674, splat(1u32 as u32)), v674);
																			(v673, v674, v675, v676, v677) = (v733, v737, v732, v714, v729);
																			continue 'l98;
																		} else {
																			(v680, v681, v682) = (v732, v714, v729);
																			break 'b111;
																		}
																	} else {
																		(v680, v681, v682) = (v675, v676, v677);
																		break 'b111;
																	}
																} else {
																	(v680, v681, v682) = (v675, v676, v677);
																	break 'b111;
																}
															}
															v683 = bic_r(v621, v551);
															v685 = ceq_r(v680, splat(4294967295u32 as u32));
															v686 = and_r(v683, v685);
															v687 = bsl_r(v686, splat(7u32 as u32), v552);
															v688 = orr_r(v551, v686);
															v689 = bic_r(v683, v688);
															v691 = orr_r(v553, v554);
															v692 = and_r(v689, v691);
															v693 = bsl_r(v692, splat(5u32 as u32), v687);
															v694 = orr_r(v688, v692);
															v695 = bic_r(v689, v694);
															v696 = bsl_r(v695, splat(5u32 as u32), v555);
															v697 = bsl_r(v695, v680, v417);
															(v666, v667, v668, v669, v670, v671) = (v693, v694, v696, v697, v681, v682);
															break 'b99;
														}
													} else {
														(v666, v667, v668, v669, v670, v671) = (v552, v551, v555, v417, v415, v416);
														break 'b99;
													}
												}
												'b114: {
													if v624 {
														v741 = eq64(v482, splat64(v81 as u64));
														v742 = and_r(v622, v741);
														v743 = bic_r(v622, v741);
														v746 = and_r(ceq_r(v454, R([vdupq_n_u32(0); 1])), v553);
														v747 = and_r(v742, v746);
														v748 = bsl_r(v747, splat(4u32 as u32), v666);
														v749 = orr_r(v667, v747);
														v750 = bic_r(v742, v749);
														v751 = and_r(v750, v455);
														v752 = bic_r(v750, v455);
														v754 = bsl_r(v752, splat(4u32 as u32), bsl_r(v751, splat(1u32 as u32), v418));
														v755 = bsl_r(v750, v754, v668);
														v757 = ceq_r(v661, splat(4294967295u32 as u32));
														v758 = and_r(v750, v757);
														v759 = bic_r(v750, v757);
														v761 = bsl_r(v759, v661, bsl_r(v758, splat(255u32 as u32), v419));
														v762 = bsl_r(v750, v761, v669);
														v763 = bsl_r(v750, splat(1u32 as u32), splat(0u32 as u32));
														v764 = any(&v743);
														if v764 {
															'b124: {
																v780 = and_r(v554, v103);
																v783 = orr_r(v553, and_r(v780, ceq_r(v106, R([vdupq_n_u32(0); 1]))));
																v784 = v783;
																v785 = bic_r(v743, v784);
																v786 = any(&v785);
																if v786 {
																	'b131: {
																		v789 = v103;
																		v790 = and_r(v785, v789);
																		v791 = any(&v790);
																		if v791 {
																			'b135: {
																				v814 = eq64(v487, v74);
																				v815 = v814;
																				v816 = bic_r(v790, v815);
																				v817 = any(&v816);
																				if v817 {
																					v823 = i18681db7293b9afd(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v816, a0, v487);
																					v824 = bsl_r(v816, v823, v814);
																					v827 = v824;
																					break 'b135;
																				} else {
																					v827 = v814;
																					break 'b135;
																				}
																			}
																			v828 = bsl_r(v790, v827, v103);
																			v820 = v828;
																			break 'b131;
																		} else {
																			v820 = v103;
																			break 'b131;
																		}
																	}
																	v821 = bsl_r(v785, v820, v783);
																	v794 = v821;
																	break 'b124;
																} else {
																	v794 = v783;
																	break 'b124;
																}
															}
															v797 = orr_r(v454, and_r(v794, v420));
															v798 = and_r(v743, v797);
															v799 = bic_r(v743, v797);
															v800 = bsl_r(v798, splat(1u32 as u32), v421);
															v801 = v794;
															v802 = and_r(v799, v801);
															v803 = bic_r(v799, v801);
															v805 = bsl_r(v803, splat(3u32 as u32), bsl_r(v802, splat(2u32 as u32), v422));
															v806 = bsl_r(v799, v805, v800);
															v807 = bsl_r(v743, v806, v755);
															v808 = and_r(v743, v757);
															v809 = bic_r(v743, v757);
															v811 = bsl_r(v809, v661, bsl_r(v808, splat(255u32 as u32), v423));
															v812 = bsl_r(v743, v811, v762);
															(v767, v768, v769, v770, v771, v772, v773, v774, v775, v776) = (v749, v807, v812, v763, v748, v754, v761, v806, v805, v811);
															break 'b114;
														} else {
															(v767, v768, v769, v770, v771, v772, v773, v774, v775, v776) = (v749, v755, v762, v763, v748, v754, v761, v421, v422, v423);
															break 'b114;
														}
													} else {
														(v767, v768, v769, v770, v771, v772, v773, v774, v775, v776) = (v667, v668, v669, splat(0u32 as u32), v666, v418, v419, v421, v422, v423);
														break 'b114;
													}
												}
												v777 = bic_r(v556, v767);
												v778 = any(&v777);
												if v778 {
													'b134: {
														v830 = ceq_r(v768, splat(1u32 as u32));
														v833 = orr_r(v830, ceq_r(v768, splat(2u32 as u32)));
														v834 = and_r(v777, v833);
														v835 = any(&v834);
														if v835 {
															'b136: {
																v839 = ceq_r(v661, splat(4294967295u32 as u32));
																v840 = and_r(v834, v839);
																v841 = bic_r(v834, v839);
																v842 = bsl_r(v840, splat(4294967295u32 as u32), v424);
																v843 = any(&v841);
																if v843 {
																	v911 = ceq_r(v661, splat(2u32 as u32));
																	v912 = and_r(v841, v911);
																	v913 = bic_r(v841, v911);
																	v914 = bsl_r(v912, splat(3u32 as u32), v425);
																	v916 = ceq_r(v661, splat(3u32 as u32));
																	v917 = and_r(v913, v916);
																	v918 = bic_r(v913, v916);
																	v919 = bsl_r(v917, splat(2u32 as u32), v426);
																	v921 = ceq_r(v661, splat(6u32 as u32));
																	v922 = and_r(v918, v921);
																	v923 = bic_r(v918, v921);
																	v925 = bsl_r(v923, splat(1u32 as u32), bsl_r(v922, splat(4294967295u32 as u32), v427));
																	v926 = bsl_r(v918, v925, v919);
																	v927 = bsl_r(v913, v926, v914);
																	v928 = bsl_r(v841, v927, v842);
																	(v931, v932, v933, v934) = (v928, v927, v926, v925);
																	break 'b136;
																} else {
																	(v931, v932, v933, v934) = (v842, v425, v426, v427);
																	break 'b136;
																}
															}
															'b144: {
																v936 = cne_r(v931, splat(4294967295u32 as u32));
																v937 = and_r(v834, v936);
																v938 = any(&v937);
																if v938 {
																	'b148: {
																		v940 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
																		v941 = i3a8e96be0f849acd(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v937, a0, v66, v70, v474, v940, v931);
																		v942 = cne_r(v941, splat(4294967295u32 as u32));
																		v943 = v942;
																		v944 = and_r(v937, v943);
																		v945 = any(&v944);
																		if v945 {
																			v962 = cat_w(v941, R([vdupq_n_u32(0); 1]));
																			v963 = fla((cx.fp as u64).wrapping_add(17664), 8);
																			v964 = ifbce97497aedc454(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v944, a0, v66, v962, v963);
																			v966 = bsl_r(v944, ceq_r(v964, splat(1u32 as u32)), v942);
																			v969 = v966;
																			break 'b148;
																		} else {
																			v969 = v942;
																			break 'b148;
																		}
																	}
																	v970 = v969;
																	v971 = and_r(v937, v970);
																	v972 = any(&v971);
																	if v972 {
																		v974 = fla((cx.fp as u64).wrapping_add(17664), 8);
																		v975 = ld64n((cx.fp as u64).wrapping_add(17664) as u64);
																		v976 = ieb8e2c9212abc90c(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v971, a1, a4, v410, v975);
																		v978 = cne_r(v976, splat(4294967295u32 as u32));
																		v979 = and_r(v971, v978);
																		v980 = any(&v979);
																		if v980 {
																			'b169: {
																				v985 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v976, splat(1u32 as u32))));
																				v988 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v979, v985), 1);
																				v990 = and_r(R(core::array::from_fn(|r| vshlq_u32(v988.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																				v991 = bsl_r(v979, v990, v428);
																				v992 = clt_r(v991, splat(6u32 as u32));
																				v993 = v992;
																				v994 = and_r(v979, v993);
																				v995 = any(&v994);
																				if v995 {
																					v1000 = bsl_r(v994, and_r(R(core::array::from_fn(|r| vshlq_u32(v988.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v429);
																					v1001 = bsl_r(v994, v990, v430);
																					v1003 = ceq_r(v1001, splat(2u32 as u32));
																					v1004 = and_r(v994, v1003);
																					v1005 = bic_r(v994, v1003);
																					v1006 = bsl_r(v1004, splat(3u32 as u32), v431);
																					v1008 = ceq_r(v1001, splat(3u32 as u32));
																					v1009 = and_r(v1005, v1008);
																					v1010 = bic_r(v1005, v1008);
																					v1011 = bsl_r(v1009, splat(2u32 as u32), v432);
																					v1013 = ceq_r(v1001, splat(6u32 as u32));
																					v1014 = and_r(v1010, v1013);
																					v1015 = bic_r(v1010, v1013);
																					v1017 = bsl_r(v1015, splat(1u32 as u32), bsl_r(v1014, splat(4294967295u32 as u32), v433));
																					v1018 = bsl_r(v1010, v1017, v1011);
																					v1019 = bsl_r(v1005, v1018, v1006);
																					v1020 = bsl_r(v994, v1019, v434);
																					v1022 = bsl_r(v994, ceq_r(v1000, v1020), v992);
																					(v1025, v1026, v1027, v1028, v1029, v1030, v1031) = (v1022, v1000, v1001, v1019, v1018, v1017, v1020);
																					break 'b169;
																				} else {
																					(v1025, v1026, v1027, v1028, v1029, v1030, v1031) = (v992, v429, v430, v431, v432, v433, v434);
																					break 'b169;
																				}
																			}
																			v1032 = v1025;
																			v1033 = and_r(v979, v1032);
																			v1034 = bsl_r(v1033, v988, splat(4294967295u32 as u32));
																			(v948, v949, v950, v951, v952, v953, v954, v955) = (v1034, v991, v1026, v1027, v1028, v1029, v1030, v1031);
																			break 'b144;
																		} else {
																			(v948, v949, v950, v951, v952, v953, v954, v955) = (splat(4294967295u32 as u32), v428, v429, v430, v431, v432, v433, v434);
																			break 'b144;
																		}
																	} else {
																		(v948, v949, v950, v951, v952, v953, v954, v955) = (splat(4294967295u32 as u32), v428, v429, v430, v431, v432, v433, v434);
																		break 'b144;
																	}
																} else {
																	(v948, v949, v950, v951, v952, v953, v954, v955) = (splat(4294967295u32 as u32), v428, v429, v430, v431, v432, v433, v434);
																	break 'b144;
																}
															}
															'b155: {
																v957 = cne_r(v948, splat(4294967295u32 as u32));
																v958 = and_r(v834, v957);
																v959 = bic_r(v834, v957);
																v960 = any(&v958);
																if v960 {
																	v1037 = bsl_r(v958, and_r(v948, splat(255u32 as u32)), splat(255u32 as u32));
																	v1040 = v1037;
																	break 'b155;
																} else {
																	v1040 = splat(255u32 as u32);
																	break 'b155;
																}
															}
															v1045 = orr_r(ceq_r(and_r(v75, ceq_r(v661, splat(6u32 as u32))), R([vdupq_n_u32(0); 1])), v454);
															v1046 = and_r(v959, v1045);
															v1047 = bsl_r(v1046, v435, splat(4294967295u32 as u32));
															v1048 = bsl_r(v1046, v435, v1040);
															v1050 = bsl_r(v1046, add_r(v435, splat(1u32 as u32)), v435);
															(v846, v847, v848, v849, v850, v851, v852, v853, v854, v855, v856, v857, v858, v859) = (v1047, v1048, v931, v932, v933, v934, v949, v950, v951, v952, v953, v954, v955, v1050);
															break 'b134;
														} else {
															(v846, v847, v848, v849, v850, v851, v852, v853, v854, v855, v856, v857, v858, v859) = (splat(4294967295u32 as u32), splat(255u32 as u32), v424, v425, v426, v427, v428, v429, v430, v431, v432, v433, v434, v435);
															break 'b134;
														}
													}
													v861 = add_r(a4, mul_r(splat(4u32 as u32), v410));
													{ let i = words1(v861); stj_u32(v777, v768, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v867 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v410, splat(1u32 as u32))));
													v869 = add64(splat64(a1 as u64), cat_w(v867, R([vdupq_n_u32(0); 1])));
													{ let i = words1(v867); stj_u32(v777, (lo::<1, 2>(v487)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v874 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v410, splat(2u32 as u32))));
													{ let i = words1(v874); stj_u32(v777, v489, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v880 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v410, splat(3u32 as u32))));
													v882 = add64(splat64(a1 as u64), cat_w(v880, R([vdupq_n_u32(0); 1])));
													v884 = orr_r(v769, R(core::array::from_fn(|r| vshlq_u32(v521.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
													{ let i = words1(v880); stj_u32(v777, orr_r(v884, R(core::array::from_fn(|r| vshlq_u32(v770.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v890 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v410, splat(4u32 as u32))));
													v892 = add64(splat64(a1 as u64), cat_w(v890, R([vdupq_n_u32(0); 1])));
													{ let i = words1(v890); stj_u32(v777, (lo::<1, 2>(v474)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v897 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v410, splat(5u32 as u32))));
													v899 = add64(splat64(a1 as u64), cat_w(v897, R([vdupq_n_u32(0); 1])));
													v900 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
													{ let i = words1(v897); stj_u32(v777, (lo::<1, 2>(v900)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v905 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v410, splat(6u32 as u32))));
													{ let i = words1(v905); stj_u32(v777, v846, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													(v1052, v1053, v1054, v1055) = (v777, splat(0u32 as u32), v436, splat(0u32 as u32));
													'l137: loop {
														'b147: {
															v1056 = any(&v1052);
															if v1056 {
																v1076 = clt_r(v1053, v489);
																v1077 = and_r(v1052, v1076);
																v1078 = any(&v1077);
																if v1078 {
																	'b158: {
																		v1081 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
																		v1082 = i3a8e96be0f849acd(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1077, a0, v66, v70, v474, v1081, v1053);
																		v1083 = cat_w(v1082, R([vdupq_n_u32(0); 1]));
																		v1084 = fla((cx.fp as u64).wrapping_add(17664), 8);
																		v1085 = ifbce97497aedc454(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1077, a0, v66, v1083, v1084);
																		v1086 = add_r(v410, splat(8u32 as u32));
																		v1088 = add_r(v1086, mul_r(splat(4u32 as u32), v1053));
																		v1090 = add_r(a4, mul_r(splat(4u32 as u32), v1088));
																		v1092 = add64(splat64(a1 as u64), cat_w(v1090, R([vdupq_n_u32(0); 1])));
																		{ let i = words1(v1090); stj_u32(v1077, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1095 = ceq_r(v1085, splat(1u32 as u32));
																		v1096 = and_r(v1077, v1095);
																		v1097 = any(&v1096);
																		if v1097 {
																			v1100 = ld64n((cx.fp as u64).wrapping_add(17664) as u64);
																			v1101 = ieb8e2c9212abc90c(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1096, a1, a4, v1088, v1100);
																			v1102 = cne_r(v1101, splat(4294967295u32 as u32));
																			v1105 = and_r(v1102, cge_r(v1101, v410));
																			v1106 = and_r(v1096, v1105);
																			v1107 = bic_r(v1096, v1105);
																			v1108 = bsl_r(v1106, splat(3u32 as u32), v1085);
																			v1111 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1101, splat(1u32 as u32))));
																			v1113 = add64(splat64(a1 as u64), cat_w(v1111, R([vdupq_n_u32(0); 1])));
																			v1114 = ld_u32(base_on(&v1106, 0u64.wrapping_add((a1 as u64))), ix_on(v1106, v1111), 1);
																			v1115 = bsl_r(v1106, v1114, splat(0u32 as u32));
																			v1116 = any(&v1107);
																			if v1116 {
																				v1160 = v1102;
																				v1161 = and_r(v1107, v1160);
																				v1162 = bic_r(v1107, v1160);
																				v1163 = bsl_r(v1161, splat(2u32 as u32), v1108);
																				v1164 = ld_u32(base_on(&v1161, 0u64.wrapping_add((a1 as u64))), ix_on(v1161, v1111), 1);
																				v1165 = bsl_r(v1161, v1164, v1115);
																				v1166 = any(&v1162);
																				if v1166 {
																					'b170: {
																						v1170 = and_r(v75, cne_r(v661, splat(4294967295u32 as u32)));
																						v1173 = and_r(v1170, ceq_r(v1053, splat(0u32 as u32)));
																						v1174 = and_r(v1162, v1173);
																						v1175 = bic_r(v1162, v1173);
																						v1176 = any(&v1174);
																						if v1176 {
																							v1179 = bsl_r(v1174, splat(65535u32 as u32), v1165);
																							v1182 = v1179;
																							break 'b170;
																						} else {
																							v1182 = v1165;
																							break 'b170;
																						}
																					}
																					v1183 = any(&v1175);
																					if v1183 {
																						v1186 = ceq_r(v661, splat(4294967295u32 as u32));
																						v1187 = and_r(v1175, v1186);
																						v1188 = bic_r(v1175, v1186);
																						v1190 = bsl_r(v1188, v661, bsl_r(v1187, splat(254u32 as u32), v1054));
																						v1192 = orr_r(v847, R(core::array::from_fn(|r| vshlq_u32(v1190.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
																						v1195 = bsl_r(v1175, orr_r(v1192, R(core::array::from_fn(|r| vshlq_u32(v1053.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), v1182);
																						(v1119, v1120, v1121) = (v1163, v1195, v1190);
																						break 'b158;
																					} else {
																						(v1119, v1120, v1121) = (v1163, v1182, v1054);
																						break 'b158;
																					}
																				} else {
																					(v1119, v1120, v1121) = (v1163, v1165, v1054);
																					break 'b158;
																				}
																			} else {
																				(v1119, v1120, v1121) = (v1108, v1115, v1054);
																				break 'b158;
																			}
																		} else {
																			(v1119, v1120, v1121) = (v1085, splat(0u32 as u32), v1054);
																			break 'b158;
																		}
																	}
																	v1122 = ceq_r(v1119, splat(2u32 as u32));
																	v1124 = orr_r(v1122, ceq_r(v1119, splat(4u32 as u32)));
																	v1127 = orr_r(v1124, ceq_r(v1119, splat(5u32 as u32)));
																	v1128 = and_r(v1077, v1127);
																	v1131 = bsl_r(v1128, orr_r(v1055, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v1053.0[r], vdupq_n_u32(31))))))), v1055);
																	{ let i = words1(v1090); stj_u32(v1077, v1119, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v1135 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1088, splat(1u32 as u32))));
																	{ let i = words1(v1135); stj_u32(v1077, v1120, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v1141 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1088, splat(2u32 as u32))));
																	v1143 = add64(splat64(a1 as u64), cat_w(v1141, R([vdupq_n_u32(0); 1])));
																	v1144 = ld64n((cx.fp as u64).wrapping_add(17664) as u64);
																	{ let i = words1(v1141); stj_u32(v1077, (lo::<1, 2>(v1144)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v1149 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1088, splat(3u32 as u32))));
																	v1151 = add64(splat64(a1 as u64), cat_w(v1149, R([vdupq_n_u32(0); 1])));
																	v1152 = ld64n((cx.fp as u64).wrapping_add(17664) as u64);
																	{ let i = words1(v1149); stj_u32(v1077, (lo::<1, 2>(shr64(v1152, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v1157 = bic_r(v1077, v767);
																	v1158 = any(&v1157);
																	if v1158 {
																		v1199 = bsl_r(v1157, add_r(v1053, splat(1u32 as u32)), v1053);
																		(v1052, v1053, v1054, v1055) = (v1157, v1199, v1121, v1131);
																		continue 'l137;
																	} else {
																		(v1058, v1059) = (v1131, v1121);
																		break 'b147;
																	}
																} else {
																	(v1058, v1059) = (v1055, v1054);
																	break 'b147;
																}
															} else {
																(v1058, v1059) = (v1055, v1054);
																break 'b147;
															}
														}
														v1062 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v410, splat(7u32 as u32))));
														{ let i = words1(v1062); stj_u32(v777, v1058, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1069 = bsl_r(v777, add_r(v410, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v489))), v410);
														v1071 = ne64(v482, splat64(v78 as u64));
														v1072 = and_r(v777, v1071);
														v1073 = bsl_r(v1072, splat(if false { u32::MAX } else { 0 }), v420);
														(v627, v628, v629, v630, v631, v632, v633, v634, v635, v636, v637, v638, v639, v640, v641, v642, v643, v644, v645, v646, v647, v648, v649, v650, v651, v652, v653) = (v767, v1069, v768, v771, v661, v670, v671, v769, v772, v773, v1073, v774, v775, v776, v848, v849, v850, v851, v852, v853, v854, v855, v856, v857, v858, v859, v1059);
														break 'b77;
													}
												} else {
													(v627, v628, v629, v630, v631, v632, v633, v634, v635, v636, v637, v638, v639, v640, v641, v642, v643, v644, v645, v646, v647, v648, v649, v650, v651, v652, v653) = (v767, v410, v768, v771, v661, v670, v671, v769, v772, v773, v420, v774, v775, v776, v424, v425, v426, v427, v428, v429, v430, v431, v432, v433, v434, v435, v436);
													break 'b77;
												}
											} else {
												(v627, v628, v629, v630, v631, v632, v633, v634, v635, v636, v637, v638, v639, v640, v641, v642, v643, v644, v645, v646, v647, v648, v649, v650, v651, v652, v653) = (v551, v410, v555, v552, v414, v415, v416, v417, v418, v419, v420, v421, v422, v423, v424, v425, v426, v427, v428, v429, v430, v431, v432, v433, v434, v435, v436);
												break 'b77;
											}
										}
										v654 = bic_r(v448, v627);
										v655 = any(&v654);
										if v655 {
											v1203 = bsl_r(v654, add_r(v398, splat(1u32 as u32)), v398);
											(v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410, v411, v412, v413, v414, v415, v416, v417, v418, v419, v420, v421, v422, v423, v424, v425, v426, v427, v428, v429, v430, v431, v432, v433, v434, v435, v436) = (v654, v1203, v470, v471, v472, v473, v482, v487, v504, v502, v521, v520, v519, v628, v629, v630, v627, v631, v632, v633, v634, v635, v636, v637, v638, v639, v640, v641, v642, v643, v644, v645, v646, v647, v648, v649, v650, v651, v652, v653);
											continue 'l26;
										} else {
											(v439, v440, v441, v442) = (v627, v628, v652, v630);
											break 'b38;
										}
									}
								} else {
									(v439, v440, v441, v442) = (v413, v410, v435, v412);
									break 'b38;
								}
							} else {
								(v439, v440, v441, v442) = (v413, v410, v435, v412);
								break 'b38;
							}
						}
						v443 = bic_r(v251, v439);
						v444 = any(&v443);
						if v444 {
							'b57: {
								v1206 = and_r(v443, v138);
								v1207 = any(&v1206);
								if v1207 {
									v1211 = add_r(a4, mul_r(splat(4u32 as u32), v440));
									{ let i = words1(v1211); stj_u32(v1206, splat(8u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1217 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(1u32 as u32))));
									{ let i = words1(v1217); stj_u32(v1206, v122, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1223 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(2u32 as u32))));
									{ let i = words1(v1223); stj_u32(v1206, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1229 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(3u32 as u32))));
									{ let i = words1(v1229); stj_u32(v1206, splat(255u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1235 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(4u32 as u32))));
									{ let i = words1(v1235); stj_u32(v1206, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1241 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(5u32 as u32))));
									{ let i = words1(v1241); stj_u32(v1206, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1247 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(6u32 as u32))));
									{ let i = words1(v1247); stj_u32(v1206, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1253 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(7u32 as u32))));
									{ let i = words1(v1253); stj_u32(v1206, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									{ let i = words1(v150); stj_u32(v1206, v441, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1258 = bsl_r(v1206, splat(0u32 as u32), v442);
									v1259 = orr_r(v439, v1206);
									(v1262, v1263) = (v1259, v1258);
									break 'b57;
								} else {
									(v1262, v1263) = (v439, v442);
									break 'b57;
								}
							}
							v1264 = bic_r(v443, v1262);
							v1265 = any(&v1264);
							if v1265 {
								v1268 = add_r(a4, mul_r(splat(4u32 as u32), v440));
								{ let i = words1(v1268); stj_u32(v1264, splat(6u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1274 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(1u32 as u32))));
								{ let i = words1(v1274); stj_u32(v1264, v122, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1280 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(2u32 as u32))));
								{ let i = words1(v1280); stj_u32(v1264, v108, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1286 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(3u32 as u32))));
								{ let i = words1(v1286); stj_u32(v1264, splat(255u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1292 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(4u32 as u32))));
								{ let i = words1(v1292); stj_u32(v1264, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1298 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(5u32 as u32))));
								{ let i = words1(v1298); stj_u32(v1264, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1304 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(6u32 as u32))));
								{ let i = words1(v1304); stj_u32(v1264, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								(v1310, v1311, v1312, v1313, v1314) = (v1264, splat(0u32 as u32), v1263, v1262, splat(0u32 as u32));
								'l65: loop {
									'b80: {
										v1315 = any(&v1310);
										if v1315 {
											v1324 = clt_r(v1311, v108);
											v1325 = and_r(v1310, v1324);
											v1326 = any(&v1325);
											if v1326 {
												'b97: {
													v1329 = i1c5ffcd2a8889129(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1325, a0, v66, v70, v107, v107, v1311);
													v1331 = ceq_r(v1329, splat(4294967295u32 as u32));
													v1332 = and_r(v1325, v1331);
													v1333 = bsl_r(v1332, splat(8u32 as u32), v1312);
													v1334 = orr_r(v1313, v1332);
													v1335 = bic_r(v1325, v1334);
													v1336 = any(&v1335);
													if v1336 {
														'b100: {
															v1339 = cat_w(v1329, R([vdupq_n_u32(0); 1]));
															v1340 = fla((cx.fp as u64).wrapping_add(13056), 8);
															v1341 = ifbce97497aedc454(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1335, a0, v66, v1339, v1340);
															v1342 = add_r(v440, splat(8u32 as u32));
															v1344 = add_r(v1342, mul_r(splat(4u32 as u32), v1311));
															v1346 = ceq_r(v1341, splat(1u32 as u32));
															v1347 = and_r(v1335, v1346);
															v1348 = bic_r(v1335, v1346);
															v1349 = any(&v1347);
															if v1349 {
																v1358 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
																v1359 = ieb8e2c9212abc90c(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1347, a1, a4, v440, v1358);
																v1361 = ceq_r(v1359, splat(4294967295u32 as u32));
																v1362 = and_r(v1347, v1361);
																v1363 = bsl_r(v1362, splat(6u32 as u32), v1333);
																v1364 = orr_r(v1334, v1362);
																v1365 = bic_r(v1347, v1364);
																v1366 = bsl_r(v1365, splat(2u32 as u32), v1341);
																v1369 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1359, splat(1u32 as u32))));
																v1372 = ld_u32(base_on(&v1365, 0u64.wrapping_add((a1 as u64))), ix_on(v1365, v1369), 1);
																v1373 = bsl_r(v1365, v1372, splat(0u32 as u32));
																(v1376, v1377, v1378, v1379) = (v1366, v1363, v1364, v1373);
																break 'b100;
															} else {
																(v1376, v1377, v1378, v1379) = (v1341, v1333, v1334, splat(0u32 as u32));
																break 'b100;
															}
														}
														v1381 = ceq_r(v1376, splat(6u32 as u32));
														v1382 = and_r(v1348, v1381);
														v1383 = bic_r(v1348, v1381);
														v1384 = bsl_r(v1382, splat(6u32 as u32), v1377);
														v1385 = orr_r(v1378, v1382);
														v1387 = ceq_r(v1376, splat(0u32 as u32));
														v1388 = and_r(v1383, v1387);
														v1389 = bsl_r(v1388, splat(8u32 as u32), v1384);
														v1390 = orr_r(v1385, v1388);
														v1391 = bic_r(v1335, v1390);
														v1392 = any(&v1391);
														if v1392 {
															v1396 = bsl_r(v1391, orr_r(v1314, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v1311.0[r], vdupq_n_u32(31))))))), v1314);
															v1398 = add_r(a4, mul_r(splat(4u32 as u32), v1344));
															{ let i = words1(v1398); stj_u32(v1391, v1376, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1404 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1344, splat(1u32 as u32))));
															{ let i = words1(v1404); stj_u32(v1391, v1379, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1410 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1344, splat(2u32 as u32))));
															v1412 = add64(splat64(a1 as u64), cat_w(v1410, R([vdupq_n_u32(0); 1])));
															v1413 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
															{ let i = words1(v1410); stj_u32(v1391, (lo::<1, 2>(v1413)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1418 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1344, splat(3u32 as u32))));
															v1420 = add64(splat64(a1 as u64), cat_w(v1418, R([vdupq_n_u32(0); 1])));
															v1421 = ld64n((cx.fp as u64).wrapping_add(13056) as u64);
															{ let i = words1(v1418); stj_u32(v1391, (lo::<1, 2>(shr64(v1421, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															(v1352, v1353, v1354) = (v1390, v1389, v1396);
															break 'b97;
														} else {
															(v1352, v1353, v1354) = (v1390, v1389, v1314);
															break 'b97;
														}
													} else {
														(v1352, v1353, v1354) = (v1334, v1333, v1314);
														break 'b97;
													}
												}
												v1355 = bic_r(v1325, v1352);
												v1356 = any(&v1355);
												if v1356 {
													v1429 = bsl_r(v1355, add_r(v1311, splat(1u32 as u32)), v1311);
													(v1310, v1311, v1312, v1313, v1314) = (v1355, v1429, v1353, v1352, v1354);
													continue 'l65;
												} else {
													(v1317, v1318, v1319) = (v1352, v1354, v1353);
													break 'b80;
												}
											} else {
												(v1317, v1318, v1319) = (v1313, v1314, v1312);
												break 'b80;
											}
										} else {
											(v1317, v1318, v1319) = (v1313, v1314, v1312);
											break 'b80;
										}
									}
									v1320 = bic_r(v1264, v1317);
									v1321 = any(&v1320);
									if v1321 {
										v1434 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v440, splat(7u32 as u32))));
										{ let i = words1(v1434); stj_u32(v1320, v1318, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										{ let i = words1(v150); stj_u32(v1320, v441, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v1439 = bsl_r(v1320, splat(0u32 as u32), v1319);
										v85 = v1439;
										break 'b4;
									} else {
										v85 = v1319;
										break 'b4;
									}
								}
							} else {
								v85 = v1263;
								break 'b4;
							}
						} else {
							v85 = v442;
							break 'b4;
						}
					}
				} else {
					v85 = v248;
					break 'b4;
				}
			}
		} else {
			v85 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v85;
}

/// `enc_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib1715fab4f379488(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v16: R<2>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v23: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v36: R<1>;
	let mut v34: R<1>;
	'b3: {
		v0 = k;
		v9 = (l64(a0)[first(&v0) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = any(&v12);
		if v13 {
			v16 = lda_u64(add64(a0, splat64(240u64 as u64)), v0);
			v18 = lda_u32(add64(a0, splat64(344u64 as u64)), v0);
			v20 = lda_u32(add64(a0, splat64(324u64 as u64)), v0);
			v21 = add_r(v20, a1);
			v22 = add64(a0, splat64(304u64 as u64));
			v23 = lda_u32(v22, v0);
			v30 = lda_u32(add64(v16, cat_w(add_r(v18, mul_r(splat(4u32 as u32), add_r(mul_r(v21, v23), a2))), R([vdupq_n_u32(0); 1]))), v0);
			v31 = lda_u32(v22, v0);
			v32 = bsl_r(v0, { let w0 = words1(v30); let w1 = words1(v31); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
			v36 = v32;
			break 'b3;
		} else {
			v34 = i52f57e646a554332(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v9, a1, a2);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `anti_rows_anti_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib1d52a72196f4c54(cx: Cx) {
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
	ia643ae627fca846a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `anti_rows_clear_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib1e566eedeb78914(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v67: u64;
	let mut v69: u64;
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
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words1(v120)[first(&v61) & 7] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = i43ad1967d3bca6fd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}


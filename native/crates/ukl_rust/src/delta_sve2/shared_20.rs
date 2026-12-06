//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `merge_passes_again_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4b8038ecd54d898f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v5: R<2>;
	let mut v35: R<2>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v64: u32;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v76: u64;
	let mut v77: u32;
	let mut v78: bool;
	let mut v92: R<2>;
	let mut v89: u32;
	let mut v90: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v103: R<2>;
	let mut v99: u32;
	let mut v101: R<2>;
	let mut v109: R<2>;
	let mut v104: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v117: u64;
	let mut v120: u64;
	let mut v121: bool;
	let mut v126: u32;
	let mut v145: u32;
	let mut v132: u64;
	let mut v133: u32;
	let mut v139: u32;
	let mut v142: u32;
	v5 = k;
	v35 = R([vdupq_n_u32(0); 2]);
	v44 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64).wrapping_add(7680);
	v51 = (cx.fp as u64).wrapping_add(13312);
	iea5046d70a4e8990(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v57 = cne_r(a27, splat(0u32 as u32));
	v58 = and_r(v5, v57);
	v59 = bic_r(v5, v58);
	v60 = any(&v59);
	if v60 {
		'b7: {
			if v60 {
				if ((0u32 < v44)) {
					v64 = 0u32;
					'l8: loop {
						'b13: {
							v70 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v71 = a4.wrapping_add(v70);
							v72 = a5.wrapping_add(v70);
							v76 = v71.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
							v77 = (((v76 as u64)) as *const u32).read_unaligned();
							v78 = (v77 == 0u32);
							if v78 {
								v92 = splat(if v78 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								'b18: {
									v89 = (((v72.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v90 = (v89 != 0u32);
									if v90 {
										v103 = splat(if v90 { u32::MAX } else { 0 });
										break 'b18;
									} else {
										v99 = (((v72.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v101 = bsl_r(v59, splat(if ((v99 != 0u32)) { u32::MAX } else { 0 }), splat(if v90 { u32::MAX } else { 0 }));
										v103 = v101;
										break 'b18;
									}
								}
								v104 = bsl_r(v59, v103, splat(if v78 { u32::MAX } else { 0 }));
								v92 = v104;
								break 'b13;
							}
						}
						'b19: {
							v93 = v92;
							v94 = and_r(v59, v93);
							v95 = any(&v94);
							if v95 {
								i20a37d332bbbba89(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v71, a3, 0u32);
								v109 = v94;
								break 'b19;
							} else {
								v109 = v35;
								break 'b19;
							}
						}
						'b24: {
							v110 = bic_r(v59, v109);
							v111 = bic_r(v110, v58);
							v112 = any(&v111);
							if v112 {
								'b25: {
									v117 = a1.wrapping_add((((v64.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
									v120 = a2.wrapping_add(((v64.wrapping_mul(v49) as u64)));
									v121 = i47444d4542125ecf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v50, v117, v120, a3, v71, v72);
									if v121 {
										v126 = 1u32;
										break 'b25;
									} else {
										v126 = 0u32;
										break 'b25;
									}
								}
								'b32: {
									(((v76 as u64)) as *mut u32).write_unaligned(v126);
									if v121 {
										v132 = v71.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
										v133 = (((v132 as u64)) as *const u32).read_unaligned();
										(((v132 as u64)) as *mut u32).write_unaligned(v133.wrapping_add(1u32));
										break 'b32;
									} else {
										break 'b32;
									}
								}
								'b37: {
									if v121 {
										v139 = i79ea9497599f60f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v50, v117, v120, a3, v71, v72);
										v142 = v139;
										break 'b37;
									} else {
										v142 = 0u32;
										break 'b37;
									}
								}
								i20a37d332bbbba89(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v71, a3, v142);
								break 'b24;
							} else {
								break 'b24;
							}
						}
						if v60 {
							v145 = v64.wrapping_add(1u32);
							if v60 {
								if ((v145 < v44)) {
									v64 = v145;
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
		if v60 {
			i426fca0a437b39bc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v59, a5, a3);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `wv_same`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4bb40fd86c312c24(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u32, a8: u32, a9: u32, a10: u32, a11: u32, a12: u32) -> bool {
	let mut v1: R<2>;
	let mut v21: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v31: bool;
	let mut v36: u32;
	let mut v40: u32;
	let mut v41: bool;
	let mut v44: bool;
	let mut v47: u64;
	let mut v48: u32;
	let mut v49: bool;
	let mut v61: bool;
	let mut v51: u32;
	let mut v57: bool;
	let mut v52: i64;
	let mut v53: i64;
	let mut v54: bool;
	let mut v55: bool;
	let mut v65: u32;
	let mut v68: u32;
	let mut v69: bool;
	let mut v74: bool;
	'b3: {
		v1 = k;
		v21 = (((a6.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v28 = (((a6.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v21.wrapping_mul(a10).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v29 = i5cba2fcc9f8e1e8d(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a1, v28, a11);
		v30 = i09ad353b7adaf2eb(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a1, a4, a6, a10, a11, a12);
		v31 = (v30 == a9);
		if v31 {
			v36 = (((a1.wrapping_add(((v29.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v40 = (((a1.wrapping_add(((a8.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v41 = (v36 == v40);
			v44 = v41;
			break 'b3;
		} else {
			v44 = v31;
			break 'b3;
		}
	}
	'b6: {
		v47 = a1.wrapping_add(((a8.wrapping_add(8u32) as u64)));
		v48 = (((v47 as u64)) as *const u32).read_unaligned();
		v49 = (0u32 < v48);
		if v49 {
			v61 = v44;
			break 'b6;
		} else {
			v61 = v49;
			break 'b6;
		}
	}
	'b10: {
		if v61 {
			v51 = 0u32;
			'l9: loop {
				v52 = i0d9162dd679bc3e8(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a0, a1, a2, a3, a4, a5, a6, a7, a8, v51);
				v53 = i0d9162dd679bc3e8(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a0, a1, a2, a3, a4, a5, a6, a10, v29, v51);
				v54 = (v52 == v53);
				v55 = any(&v1);
				if v55 {
					v65 = v51.wrapping_add(1u32);
					if v55 {
						'b17: {
							v68 = (((v47 as u64)) as *const u32).read_unaligned();
							v69 = (v65 < v68);
							if v69 {
								v74 = v54;
								break 'b17;
							} else {
								v74 = v69;
								break 'b17;
							}
						}
						if v74 {
							v51 = v65;
							continue 'l9;
						} else {
							v57 = v54;
							break 'b10;
						}
					} else {
						v57 = v54;
						break 'b10;
					}
				} else {
					v57 = v54;
					break 'b10;
				}
			}
		} else {
			v57 = v44;
			break 'b10;
		}
	}
	return v57;
}

/// `k0_term`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4bcf057c08060eda(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v7: R<2>;
	let mut v20: u32;
	let mut v31: R<4>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v53: R<4>;
	let mut v58: R<2>;
	let mut v63: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v77: R<4>;
	let mut v78: R<4>;
	let mut v83: R<4>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v92: u32;
	let mut v93: R<2>;
	let mut v74: R<2>;
	let mut v99: R<2>;
	let mut v100: u32;
	let mut v94: bool;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v109: R<2>;
	let mut v121: R<4>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v131: bool;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v144: R<4>;
	let mut v145: R<4>;
	let mut v146: R<4>;
	let mut v158: R<4>;
	let mut v163: bool;
	let mut v166: R<2>;
	let mut v167: R<2>;
	'b3: {
		v2 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v20 = 0u32;
		v31 = lda_u64(add64(a0, splat64(24u64 as u64)), v2);
		v32 = add64(a0, splat64(8u64 as u64));
		v33 = lda_u64(v32, v2);
		v34 = add64(a0, splat64(40u64 as u64));
		v35 = lda_u64(v32, v2);
		v36 = i48a764a0dd16b95a(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, v33, v34, v35, a2);
		v41 = lda_u32(add64(v31, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v36)), R([vdupq_n_u32(0); 2]))), v2);
		v42 = and_r(v41, splat(65535u32 as u32));
		v44 = ceq_r(v42, splat(42u32 as u32));
		v45 = and_r(v2, v44);
		v46 = bic_r(v2, v44);
		v47 = any(&v45);
		if v47 {
			v50 = lda_u64(add64(a0, splat64(176u64 as u64)), v45);
			v51 = cat_w(a2, R([vdupq_n_u32(0); 2]));
			v53 = lda_u64(add64(a0, splat64(16u64 as u64)), v45);
			v58 = lda_u32(add64(v53, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v45);
			i4282de5bf59425e4(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v45, a1, 3u32, v50, v51, cat_w(v58, R([vdupq_n_u32(0); 2])), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b8: {
		v63 = any(&v46);
		if v63 {
			'b11: {
				v66 = ceq_r(v42, splat(46u32 as u32));
				v67 = and_r(v46, v66);
				v68 = bic_r(v46, v66);
				v69 = any(&v67);
				if v69 {
					'b12: {
						v77 = add64(a0, splat64(16u64 as u64));
						v78 = lda_u64(v77, v67);
						v83 = add64(cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
						v85 = lda_u32(add64(v78, v83), v67);
						v87 = ceq_r(v85, splat(0u32 as u32));
						v88 = and_r(v67, v87);
						v89 = any(&v88);
						if v89 {
							sta_u32(a3, v88, a2);
							(v99, v100) = (v88, 0u32);
							break 'b12;
						} else {
							(v99, v100) = (v7, v20);
							break 'b12;
						}
					}
					v101 = bic_r(v67, v99);
					v102 = any(&v101);
					if v102 {
						v105 = lda_u64(add64(a0, splat64(176u64 as u64)), v101);
						v106 = cat_w(a2, R([vdupq_n_u32(0); 2]));
						v107 = lda_u64(v77, v101);
						v109 = lda_u32(add64(v107, v83), v101);
						i4282de5bf59425e4(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v101, a1, 4u32, v105, v106, cat_w(v109, R([vdupq_n_u32(0); 2])), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
						(v92, v93) = (v100, v99);
						break 'b11;
					} else {
						(v92, v93) = (v100, v99);
						break 'b11;
					}
				} else {
					(v92, v93) = (v20, v7);
					break 'b11;
				}
			}
			v94 = any(&v68);
			if v94 {
				'b21: {
					v115 = ceq_r(v42, splat(44u32 as u32));
					v116 = and_r(v68, v115);
					v117 = bic_r(v68, v115);
					v118 = any(&v116);
					if v118 {
						'b22: {
							v121 = fla((cx.fp as u64).wrapping_add(1280), 8);
							v122 = i36cecf26bb719461(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v116, a0, a2, v121);
							v124 = ceq_r(v122, R([vdupq_n_u32(0); 2]));
							v125 = and_r(v116, v124);
							v126 = any(&v125);
							if v126 {
								sta_u32(a3, v125, a2);
								v134 = bsl_r(v125, splat(1u32 as u32), splat(v92 as u32));
								v135 = orr_r(v93, v125);
								(v138, v139) = (v135, v134);
								break 'b22;
							} else {
								(v138, v139) = (v93, splat(v92 as u32));
								break 'b22;
							}
						}
						v140 = bic_r(v116, v138);
						v141 = any(&v140);
						if v141 {
							v144 = lda_u64(add64(a0, splat64(176u64 as u64)), v140);
							v145 = cat_w(a2, R([vdupq_n_u32(0); 2]));
							v146 = ld64n((cx.fp as u64).wrapping_add(1280) as u64);
							i4282de5bf59425e4(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v140, a1, 5u32, v144, v145, v146, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
							(v129, v130) = (v139, v138);
							break 'b21;
						} else {
							(v129, v130) = (v139, v138);
							break 'b21;
						}
					} else {
						(v129, v130) = (splat(v92 as u32), v93);
						break 'b21;
					}
				}
				v131 = any(&v117);
				if v131 {
					'b29: {
						v151 = ceq_r(v42, splat(43u32 as u32));
						v152 = and_r(v117, v151);
						v153 = bic_r(v117, v151);
						v154 = any(&v152);
						if v154 {
							v158 = lda_u64(add64(a0, splat64(176u64 as u64)), v152);
							i4282de5bf59425e4(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v152, a1, 6u32, v158, cat_w(a2, R([vdupq_n_u32(0); 2])), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
							break 'b29;
						} else {
							break 'b29;
						}
					}
					v163 = any(&v153);
					if v163 {
						sta_u32(a3, v153, a2);
						v166 = bsl_r(v153, splat(2u32 as u32), v129);
						v167 = orr_r(v130, v153);
						(v72, v73) = (v167, v166);
						break 'b8;
					} else {
						(v72, v73) = (v130, v129);
						break 'b8;
					}
				} else {
					(v72, v73) = (v130, v129);
					break 'b8;
				}
			} else {
				(v72, v73) = (v93, splat(v92 as u32));
				break 'b8;
			}
		} else {
			(v72, v73) = (v7, splat(v20 as u32));
			break 'b8;
		}
	}
	v74 = bic_r(v2, v72);
	return bsl_r(v74, splat(4294967295u32 as u32), v73);
}

/// `change_rows_clear_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4bfac46b47c0a16e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v80: R<2>;
	let mut v85: u32;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v96: R<2>;
	let mut v108: R<2>;
	let mut v104: u32;
	let mut v106: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v109: R<2>;
	let mut v112: u32;
	let mut v119: u32;
	let mut v120: u64;
	let mut v122: u32;
	let mut v123: u32;
	let mut v125: u32;
	let mut v127: u32;
	let mut v130: u32;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v136: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v144: R<2>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7936);
	v53 = (cx.fp as u64).wrapping_add(13568);
	iea5046d70a4e8990(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = i84fa93e355e4e6a5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a5, a3, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i6d82be474b5b26e9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v80 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(8u32) as u32), a28);
			v85 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v86 = cge_r(v80, splat(v85 as u32));
			v87 = v86;
			v88 = bic_r(v7, v87);
			v89 = any(&v88);
			if v89 {
				'b8: {
					v92 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v93 = (v92 != 0u32);
					if v93 {
						v108 = splat(if v93 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v106 = bsl_r(v88, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
						v108 = v106;
						break 'b8;
					}
				}
				v109 = bsl_r(v88, v108, v86);
				v96 = v109;
				break 'b7;
			} else {
				v96 = v86;
				break 'b7;
			}
		}
		v97 = v96;
		v98 = and_r(v7, v97);
		v99 = bic_r(v7, v98);
		v100 = any(&v99);
		if v100 {
			'b13: {
				v112 = (((v69.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
				if ((((v112.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v119 = (((v66.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v120 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v52, v119);
					v122 = (((v120.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v123 = 320u32.wrapping_add(v122);
					v125 = (((v120.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v127 = v123.wrapping_sub(v125).checked_div(4u32).unwrap_or(0);
					v130 = v127;
					break 'b13;
				} else {
					v130 = 0u32;
					break 'b13;
				}
			}
			v132 = clt_r(v80, splat(v130 as u32));
			v133 = and_r(v99, v132);
			v134 = any(&v133);
			if v134 {
				v136 = v66.wrapping_add(4u64);
				v137 = (((v136 as u64)) as *const u32).read_unaligned();
				v138 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v52, v137);
				v139 = (((v136 as u64)) as *const u32).read_unaligned();
				v140 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v133, v52, v139);
				v142 = (((v140.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v144 = add_r(splat(v142 as u32), mul_r(splat(4u32 as u32), v80));
				{ let i = words2(v144); stj_u32(v133, splat(0u32 as u32), |j| ((0u64.wrapping_add((v138 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `sk_byte`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4c3d202ea559144d(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v4: R<2>;
	let mut v8: u8;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: u8;
	let mut v27: R<2>;
	let mut v33: R<2>;
	let mut v34: u8;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	'b5: {
		v2 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v8 = 0u8;
		v10 = (l64(a0)[first(&v2) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			'b6: {
				v16 = add64(a0, splat64(8u64 as u64));
				v17 = lda_u32(v16, v2);
				v19 = lda_u32(add64(a0, splat64(12u64 as u64)), v2);
				v21 = cge_r(v17, v19);
				v22 = and_r(v2, v21);
				v23 = any(&v22);
				if v23 {
					sta_u8(add64(a0, splat64(16u64 as u64)), v22, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)));
					(v33, v34) = (v22, 0u8);
					break 'b6;
				} else {
					(v33, v34) = (v4, v8);
					break 'b6;
				}
			}
			v35 = bic_r(v2, v33);
			v36 = any(&v35);
			if v36 {
				v38 = lda_u64(a0, v35);
				v39 = lda_u32(v16, v35);
				sta_u32(v16, v35, add_r(v39, splat(1u32 as u32)));
				v44 = lda_u8(add64(v38, cat_w(v39, R([vdupq_n_u32(0); 2]))), v35);
				v45 = bsl_r(v35, v44, splat(v34 as u32));
				v27 = v45;
				break 'b5;
			} else {
				v27 = splat(v34 as u32);
				break 'b5;
			}
		} else {
			v25 = ibb3e8f2f636509aa(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v10);
			v27 = splat(v25 as u32);
			break 'b5;
		}
	}
	return v27;
}

/// `wave_semi_write_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4c426050b42fec3d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v11: R<2>;
	let mut v54: u64;
	let mut v57: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v61: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v67: u32;
	let mut v71: u32;
	let mut v75: u64;
	let mut v78: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v89: R<2>;
	let mut v94: u32;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v105: R<2>;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v118: R<2>;
	let mut v121: u32;
	let mut v122: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v135: u32;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v145: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v157: u64;
	let mut v158: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v162: u32;
	let mut v163: u64;
	let mut v165: u32;
	let mut v167: u32;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: u64;
	let mut v173: u64;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v184: u32;
	let mut v185: u64;
	let mut v188: u64;
	let mut v189: bool;
	let mut v192: u32;
	let mut v193: u64;
	let mut v194: R<4>;
	let mut v197: R<4>;
	let mut v198: R<2>;
	let mut v199: u64;
	let mut v200: u32;
	let mut v201: u64;
	let mut v202: u64;
	let mut v203: u32;
	let mut v204: u64;
	let mut v205: u32;
	let mut v206: u64;
	let mut v207: u32;
	let mut v208: u64;
	let mut v209: R<2>;
	let mut v210: u32;
	let mut v211: u64;
	let mut v212: u32;
	let mut v213: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: bool;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v237: R<2>;
	v11 = k;
	v54 = 0u64;
	v57 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v59 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3 as u64)) as *const u32).read_unaligned();
	v61 = (cx.fp as u64).wrapping_add(7936);
	v62 = (cx.fp as u64).wrapping_add(13568);
	iea5046d70a4e8990(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v64 = (cx.fp as u64).wrapping_add(44032);
	core::ptr::copy((v64 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	core::ptr::copy((v62 as u64) as *const u8, (v61 as u64) as *mut u8, 176);
	v67 = i84fa93e355e4e6a5(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v11, a5, a3, a27);
	if ((v67 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v71 = i6d82be474b5b26e9(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v11, a5, a3, v67);
			v75 = a1.wrapping_add((((v67.wrapping_mul(v57) as u64)).wrapping_mul(4u64)));
			v78 = a2.wrapping_add(((v67.wrapping_mul(v59) as u64)));
			v84 = ((v67.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v85 = a4.wrapping_add(v84);
			v86 = a5.wrapping_add(v84);
			v89 = add_r(splat(a27.wrapping_sub(v71).wrapping_mul(8u32) as u32), a28);
			v94 = (((v85.wrapping_add((((0u32.wrapping_add(v60) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v95 = cge_r(v89, splat(v94 as u32));
			v96 = v95;
			v97 = bic_r(v11, v96);
			v98 = any(&v97);
			if v98 {
				'b8: {
					v101 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v102 = (v101 != 0u32);
					if v102 {
						v117 = splat(if v102 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v113 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v115 = bsl_r(v97, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
						v117 = v115;
						break 'b8;
					}
				}
				v118 = bsl_r(v97, v117, v95);
				v105 = v118;
				break 'b7;
			} else {
				v105 = v95;
				break 'b7;
			}
		}
		v106 = v105;
		v107 = and_r(v11, v106);
		v108 = bic_r(v11, v107);
		v109 = any(&v108);
		if v109 {
			v121 = (((v75.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v122 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v108, v61, v121);
			v124 = (((v75.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v125 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v108, v61, v124);
			v127 = (((v125.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v131 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v127 as u32), v89), splat(3u32 as u32))));
			v134 = ld_u32((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v108, v131), 1);
			v135 = (((v78 as u64)) as *const u32).read_unaligned();
			v138 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v134.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(3u32 as u32));
			v139 = and_r(v108, v138);
			v140 = orr_r(v107, v139);
			v141 = bic_r(v108, v140);
			v142 = any(&v141);
			if v142 {
				v145 = v75.wrapping_add(20u64);
				v146 = (((v145 as u64)) as *const u32).read_unaligned();
				v147 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v141, v61, v146);
				v148 = i2298bc2a6b8fbcac(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v141, v122, v147, v125, v89, v135, 3u32);
				v150 = ceq_r(v148, splat(4294967295u32 as u32));
				v151 = and_r(v141, v150);
				v152 = orr_r(v140, v151);
				v153 = bic_r(v141, v152);
				v154 = any(&v153);
				if v154 {
					'b17: {
						v157 = (cx.fp as u64).wrapping_add(21248);
						v158 = v75.wrapping_add(24u64);
						v159 = (((v158 as u64)) as *const u32).read_unaligned();
						v160 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v153, v61, v159);
						v162 = (((v75.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v163 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v153, v61, v162);
						v165 = (((v78.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v167 = (((v78.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v169 = (((v75.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
						v170 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v153, v61, v169);
						v171 = (cx.fp as u64).wrapping_add(23040);
						ifa8d67ca11f4601d(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v153, v75, v160, v163, 8u32, v165, v167, v170);
						v173 = (cx.fp as u64).wrapping_add(30720);
						core::ptr::copy((v173 as u64) as *const u8, (v171 as u64) as *mut u8, 56);
						core::ptr::copy((v171 as u64) as *const u8, (v157 as u64) as *mut u8, 56);
						v176 = i47e2172bd7c62452(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v153, v122, v125, v89, v135);
						v177 = v176;
						v178 = and_r(v153, v177);
						v179 = bic_r(v153, v177);
						v180 = any(&v178);
						if v180 {
							v184 = (((v75.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v185 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v178, v61, v184);
							v188 = v185;
							break 'b17;
						} else {
							v188 = v54;
							break 'b17;
						}
					}
					'b20: {
						v189 = any(&v179);
						if v189 {
							v192 = (((v75.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v193 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v179, v61, v192);
							v194 = bsl_w(v179, splat64(v193 as u64), splat64(v188 as u64));
							v197 = v194;
							break 'b20;
						} else {
							v197 = splat64(v188 as u64);
							break 'b20;
						}
					}
					v198 = and_r(v134, splat(268435455u32 as u32));
					v199 = v75.wrapping_add(8u64);
					v200 = (((v199 as u64)) as *const u32).read_unaligned();
					v201 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v153, v61, v200);
					v202 = v75.wrapping_add(12u64);
					v203 = (((v202 as u64)) as *const u32).read_unaligned();
					v204 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v153, v61, v203);
					v205 = (((v145 as u64)) as *const u32).read_unaligned();
					v206 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v153, v61, v205);
					v207 = (((v158 as u64)) as *const u32).read_unaligned();
					v208 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v153, v61, v207);
					v209 = i02a16937e3696bf8(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v153, v61, v122, v201, v204, v206, v208, v157, v125, v89, v148, 3u32);
					v210 = (((v199 as u64)) as *const u32).read_unaligned();
					v211 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v153, v61, v210);
					v212 = (((v202 as u64)) as *const u32).read_unaligned();
					v213 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v153, v61, v212);
					v214 = (((v145 as u64)) as *const u32).read_unaligned();
					v215 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v153, v61, v214);
					v216 = (((v158 as u64)) as *const u32).read_unaligned();
					v217 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v153, v61, v216);
					v218 = i9d52902b305beb33(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v153, splat64(v61 as u64), splat64(v122 as u64), splat64(v211 as u64), splat64(v213 as u64), splat64(v215 as u64), splat64(v217 as u64), splat64(v157 as u64), splat64(v125 as u64), v89, v148, 3u32, v197, v198);
					v219 = add_r(v198, v218);
					(v221, v222) = (v153, v219);
					'l21: loop {
						v223 = any(&v221);
						if v223 {
							v227 = clt_r(v222, add_r(v198, v209));
							v228 = and_r(v221, v227);
							v229 = any(&v228);
							if v229 {
								i6db72ce3db4175ae(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v228, v197, v222);
								v233 = bic_r(v228, v152);
								v234 = any(&v233);
								if v234 {
									v237 = add_r(v222, splat(1u32 as u32));
									(v221, v222) = (v233, v237);
									continue 'l21;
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
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wave_source_count`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4c54709a1e29a26f(cx: Cx) {
	let mut v1: R<2>;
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
	let mut v65: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
	iec8ae0de2c7feabe(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_held_in`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4c5b6fa6f784f3a6(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v44: u64;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v57: R<4>;
	let mut v61: R<4>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	'b5: {
		v3 = k;
		v12 = (l64(a0)[first(&v3) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v3, v14);
		v16 = (l64(a1)[first(&v3) & 7] as u64);
		v18 = eq64(a1, splat64(v16 as u64));
		v19 = bic_r(v3, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			v24 = ceq_r(a4, splat(4294967295u32 as u32));
			v25 = and_r(v3, v24);
			v26 = bic_r(v3, v25);
			v27 = any(&v26);
			if v27 {
				'b8: {
					v33 = fla((cx.fp as u64).wrapping_add(6656), 368);
					v35 = lda_u32(add64(a1, splat64(320u64 as u64)), v26);
					v37 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v35));
					v39 = lda_u32(add64(a1, splat64(324u64 as u64)), v26);
					v42 = add_r(v37, mul_r(mul_r(splat(8u32 as u32), v39), a2));
					v43 = fla((cx.fp as u64).wrapping_add(18432), 368);
					v44 = (l64(a0)[first(&v26) & 7] as u64);
					v46 = eq64(a0, splat64(v44 as u64));
					v47 = bic_r(v26, v46);
					v48 = (l64(a1)[first(&v26) & 7] as u64);
					v50 = eq64(a1, splat64(v48 as u64));
					v51 = bic_r(v26, v50);
					v52 = orr_r(v47, v51);
					v53 = any(&v52);
					if v53 {
						i3aa5127041b3dcd9(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v26, a0, a4, a1, v42, a3);
						v57 = fla((cx.fp as u64).wrapping_add(61440), 368);
						cpyb((cx.fp as u64).wrapping_add(18432), (cx.fp as u64).wrapping_add(61440), &v26, 368);
						break 'b8;
					} else {
						ib94e04fe9b8ff778(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v26, v44, a4, v48, v42, a3);
						v61 = fla((cx.fp as u64).wrapping_add(61440), 368);
						cpyb((cx.fp as u64).wrapping_add(18432), (cx.fp as u64).wrapping_add(61440), &v26, 368);
						break 'b8;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(18432), &v26, 368);
				v65 = ic26ca851fb1a8d55(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v26, v33);
				v66 = bsl_r(v26, v65, splat(4294967295u32 as u32));
				v31 = v66;
				break 'b5;
			} else {
				v31 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v29 = i4538c099a6ee7248(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v12, v16, a2, a3, a4);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

/// `delta_instance`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4ca2e2d2a5d1a20e(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u32) -> R<2> {
	let mut v4: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v28: R<4>;
	let mut v29: R<2>;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v46: u32;
	let mut v48: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v56: R<2>;
	'b5: {
		v4 = k;
		v14 = (l64(a1)[first(&v4) & 7] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = any(&v17);
		if v18 {
			v20 = add64(a1, splat64(8u64 as u64));
			v21 = lda_u32(v20, v4);
			v28 = add64(splat64(a0 as u64), mul64(cat_w(mul_r(v21, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
			v29 = lda_u32(a1, v4);
			v34 = add64(add64(v28, mul64(cat_w(mul_r(v29, splat(36u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(12u64 as u64));
			v35 = lda_u32(v20, v4);
			v39 = lda_u32(add64(v34, mul64(cat_w(v35, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v4);
			v41 = cge_r(splat(a2 as u32), v39);
			v42 = and_r(v4, v41);
			v43 = bic_r(v4, v42);
			v44 = any(&v43);
			if v44 {
				(v52, v53) = (v43, splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v54 = any(&v52);
						if v54 {
							v58 = add_r(v53, splat(1u32 as u32));
							v62 = lda_u32(add64(v34, mul64(cat_w(v58, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v52);
							v64 = cle_r(v62, splat(a2 as u32));
							v65 = and_r(v52, v64);
							v66 = any(&v65);
							if v66 {
								v69 = bsl_r(v65, v58, v53);
								v70 = bic_r(v65, v42);
								(v52, v53) = (v70, v69);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					v56 = bsl_r(v43, v53, splat(4294967295u32 as u32));
					v48 = v56;
					break 'b5;
				}
			} else {
				v48 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v46 = i84fa93e355e4e6a5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, a0, v14, a2);
			v48 = splat(v46 as u32);
			break 'b5;
		}
	}
	return v48;
}

/// `wave_join_count_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4ceb76e37508c16d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v11: R<2>;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v75: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v86: R<2>;
	let mut v91: u32;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v114: R<2>;
	let mut v110: u32;
	let mut v112: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v115: R<2>;
	let mut v118: u32;
	let mut v119: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: u32;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v136: u64;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v149: u64;
	let mut v150: u64;
	let mut v152: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v165: R<2>;
	let mut v167: u32;
	let mut v171: R<2>;
	let mut v173: R<4>;
	v11 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (cx.fp as u64).wrapping_add(7936);
	v59 = (cx.fp as u64).wrapping_add(13568);
	iea5046d70a4e8990(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v61 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v61 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	core::ptr::copy((v59 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v64 = i84fa93e355e4e6a5(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a5, a3, a27);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v68 = i6d82be474b5b26e9(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a5, a3, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v56) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v86 = add_r(splat(a27.wrapping_sub(v68).wrapping_mul(8u32) as u32), a28);
			v91 = (((v82.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v92 = cge_r(v86, splat(v91 as u32));
			v93 = v92;
			v94 = bic_r(v11, v93);
			v95 = any(&v94);
			if v95 {
				'b8: {
					v98 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v99 = (v98 != 0u32);
					if v99 {
						v114 = splat(if v99 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v110 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v112 = bsl_r(v94, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
						v114 = v112;
						break 'b8;
					}
				}
				v115 = bsl_r(v94, v114, v92);
				v102 = v115;
				break 'b7;
			} else {
				v102 = v92;
				break 'b7;
			}
		}
		v103 = v102;
		v104 = and_r(v11, v103);
		v105 = bic_r(v11, v104);
		v106 = any(&v105);
		if v106 {
			v118 = (((v72.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v119 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v105, v58, v118);
			v121 = (((v72.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v122 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v105, v58, v121);
			v123 = v72.wrapping_add(20u64);
			v124 = (((v123 as u64)) as *const u32).read_unaligned();
			v125 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v105, v58, v124);
			v126 = (((v75 as u64)) as *const u32).read_unaligned();
			v127 = i2298bc2a6b8fbcac(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v105, v119, v125, v122, v86, v126, 2u32);
			v129 = ceq_r(v127, splat(4294967295u32 as u32));
			v130 = and_r(v105, v129);
			v131 = orr_r(v104, v130);
			v132 = bic_r(v105, v131);
			v133 = any(&v132);
			if v133 {
				v136 = (cx.fp as u64).wrapping_add(20736);
				v137 = v72.wrapping_add(24u64);
				v138 = (((v137 as u64)) as *const u32).read_unaligned();
				v139 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v138);
				v141 = (((v72.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
				v142 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v141);
				v144 = (((v75.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v146 = (((v75.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v148 = (((v72.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
				v149 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v148);
				v150 = (cx.fp as u64).wrapping_add(22528);
				ifa8d67ca11f4601d(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v72, v139, v142, 8u32, v144, v146, v149);
				v152 = (cx.fp as u64).wrapping_add(28672);
				core::ptr::copy((v152 as u64) as *const u8, (v150 as u64) as *mut u8, 56);
				core::ptr::copy((v150 as u64) as *const u8, (v136 as u64) as *mut u8, 56);
				v156 = (((v72.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v157 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v156);
				v159 = (((v72.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v160 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v159);
				v161 = (((v123 as u64)) as *const u32).read_unaligned();
				v162 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v161);
				v163 = (((v137 as u64)) as *const u32).read_unaligned();
				v164 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v163);
				v165 = i02a16937e3696bf8(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v119, v157, v160, v162, v164, v136, v122, v86, v127, 2u32);
				v167 = (((v122.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v171 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v167 as u32), v86), splat(3u32 as u32))));
				v173 = add64(splat64(v122 as u64), cat_w(v171, R([vdupq_n_u32(0); 2])));
				{ let i = words2(v171); stj_u32(v132, orr_r(splat(536870912u32 as u32), v165), |j| ((0u64.wrapping_add((v122 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `house_header`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4d3bdd8a09c17c2e(cx: Cx) {
	let mut v1: R<2>;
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
	let mut v65: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
	ib107c2c3a04a12aa(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_pscan_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4d3e84308fa3960f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v7: R<2>;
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
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v105: R<2>;
	let mut v102: u32;
	let mut v103: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: u32;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v122: R<4>;
	let mut v123: R<4>;
	let mut v125: R<4>;
	let mut v129: R<2>;
	let mut v130: R<4>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: R<4>;
	let mut v136: R<4>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: R<4>;
	let mut v143: u32;
	let mut v144: u64;
	let mut v145: R<4>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v150: R<4>;
	let mut v152: R<4>;
	let mut v119: R<2>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(8704);
	v54 = (cx.fp as u64).wrapping_add(14336);
	iea5046d70a4e8990(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(63488);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i84fa93e355e4e6a5(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, a5, a3, a29);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i6d82be474b5b26e9(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, a5, a3, v59);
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
				v109 = (words2(bsl_r(v107, splat(0u32 as u32), splat(1u32 as u32)))[first(&v82) & 7] as u32);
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
			i106c1ce1caa2ef29(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v53, v67, v70, false);
			v125 = fla((cx.fp as u64).wrapping_add(66560), 216);
			cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(66560), &v7, 216);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27904), &v7, 216);
			v129 = ld_u32(((cx.fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v130 = fla((cx.fp as u64).wrapping_add(34816), 64);
			v131 = v67.wrapping_add(4u64);
			v132 = (((v131 as u64)) as *const u32).read_unaligned();
			v133 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v53, v132);
			v134 = fla((cx.fp as u64).wrapping_add(36864), 64);
			i62afef9efb2db290(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v133, v129);
			v136 = fla((cx.fp as u64).wrapping_add(49664), 64);
			cpyb((cx.fp as u64).wrapping_add(36864), (cx.fp as u64).wrapping_add(49664), &v7, 64);
			cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(36864), &v7, 64);
			v139 = (((v131 as u64)) as *const u32).read_unaligned();
			v140 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v53, v139);
			v141 = fla((cx.fp as u64).wrapping_add(39168), 104);
			v143 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v144 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v53, v143);
			v145 = fla((cx.fp as u64).wrapping_add(46592), 64);
			cpyb((cx.fp as u64).wrapping_add(46592), (cx.fp as u64).wrapping_add(34816), &v7, 64);
			v147 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 64);
			v149 = lda_u32(add64(v147, splat64(4u64 as u64)), v7);
			v150 = fla((cx.fp as u64).wrapping_add(42496), 104);
			i788ef6c257ab5062(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, splat64(v144 as u64), v122, v149);
			v152 = fla((cx.fp as u64).wrapping_add(72704), 104);
			cpyb((cx.fp as u64).wrapping_add(42496), (cx.fp as u64).wrapping_add(72704), &v7, 104);
			cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(42496), &v7, 104);
			ibc478e67b34caad4(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v130, v140, a30, a31, a27, v78);
			i89c8d3edd1beceb5(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v130, v141, a30, a31, a28);
			return ;
		}
	}
}

/// `consolidate_segments_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4dbfd4c2df8f463a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v76: R<2>;
	let mut v81: u32;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v104: R<2>;
	let mut v100: u32;
	let mut v102: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v110: R<4>;
	let mut v114: R<2>;
	let mut v115: R<4>;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: R<4>;
	let mut v121: R<4>;
	let mut v124: u32;
	let mut v125: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	iea5046d70a4e8990(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(55808);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i84fa93e355e4e6a5(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i6d82be474b5b26e9(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v5, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v89 = (v88 != 0u32);
					if v89 {
						v104 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v84, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v89 { u32::MAX } else { 0 }));
						v104 = v102;
						break 'b8;
					}
				}
				v105 = bsl_r(v84, v104, v82);
				v92 = v105;
				break 'b7;
			} else {
				v92 = v82;
				break 'b7;
			}
		}
		v93 = v92;
		v94 = and_r(v5, v93);
		v95 = bic_r(v5, v94);
		v96 = any(&v95);
		if v96 {
			v107 = fla((cx.fp as u64).wrapping_add(19968), 216);
			v108 = fla((cx.fp as u64).wrapping_add(26880), 216);
			i106c1ce1caa2ef29(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v48, v62, v65, true);
			v110 = fla((cx.fp as u64).wrapping_add(58880), 216);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(58880), &v95, 216);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v95, 216);
			v114 = ld_u32(((cx.fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v115 = fla((cx.fp as u64).wrapping_add(33792), 64);
			v116 = v62.wrapping_add(4u64);
			v117 = (((v116 as u64)) as *const u32).read_unaligned();
			v118 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v48, v117);
			v119 = fla((cx.fp as u64).wrapping_add(35840), 64);
			i62afef9efb2db290(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v118, v114);
			v121 = fla((cx.fp as u64).wrapping_add(41984), 64);
			cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(41984), &v95, 64);
			cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v95, 64);
			v124 = (((v116 as u64)) as *const u32).read_unaligned();
			v125 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v48, v124);
			i1eb4eb3bc60db643(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v107, v115, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `merge_xpasses_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4dff92343010cf01(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v51: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v61: u32;
	let mut v65: u32;
	let mut v69: u64;
	let mut v72: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v83: R<2>;
	let mut v88: u32;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v99: R<2>;
	let mut v111: R<2>;
	let mut v107: u32;
	let mut v109: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v112: R<2>;
	let mut v114: R<4>;
	let mut v115: R<4>;
	let mut v117: R<4>;
	let mut v121: R<2>;
	let mut v122: R<4>;
	let mut v123: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: R<4>;
	let mut v128: R<4>;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: R<4>;
	let mut v141: u32;
	let mut v142: u64;
	let mut v143: R<4>;
	let mut v145: R<4>;
	let mut v147: R<2>;
	let mut v148: R<4>;
	let mut v150: R<4>;
	let mut v154: R<4>;
	let mut v156: R<2>;
	let mut v158: R<2>;
	let mut v160: R<4>;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v177: R<4>;
	let mut v178: R<4>;
	let mut v179: R<2>;
	let mut v180: R<4>;
	let mut v181: R<2>;
	let mut v182: R<4>;
	let mut v189: R<4>;
	let mut v192: R<4>;
	let mut v194: R<2>;
	let mut v195: u32;
	let mut v199: bool;
	let mut v201: R<4>;
	let mut v203: R<4>;
	let mut v205: R<4>;
	let mut v207: R<4>;
	let mut v209: R<4>;
	let mut v211: R<4>;
	let mut v213: R<2>;
	let mut v214: R<4>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v221: R<4>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	v5 = k;
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3 as u64)) as *const u32).read_unaligned();
	v55 = (cx.fp as u64).wrapping_add(7936);
	v56 = (cx.fp as u64).wrapping_add(13568);
	iea5046d70a4e8990(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v58 = (cx.fp as u64).wrapping_add(101376);
	core::ptr::copy((v58 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	core::ptr::copy((v56 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	v61 = i84fa93e355e4e6a5(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v5, a5, a3, a27);
	if ((v61 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v65 = i6d82be474b5b26e9(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v5, a5, a3, v61);
			v69 = a1.wrapping_add((((v61.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v72 = a2.wrapping_add(((v61.wrapping_mul(v53) as u64)));
			v78 = ((v61.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v79 = a4.wrapping_add(v78);
			v80 = a5.wrapping_add(v78);
			v83 = add_r(splat(a27.wrapping_sub(v65).wrapping_mul(8u32) as u32), a28);
			v88 = (((v79.wrapping_add((((0u32.wrapping_add(v54) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v89 = cge_r(v83, splat(v88 as u32));
			v90 = v89;
			v91 = bic_r(v5, v90);
			v92 = any(&v91);
			if v92 {
				'b8: {
					v95 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v96 = (v95 != 0u32);
					if v96 {
						v111 = splat(if v96 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v107 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v109 = bsl_r(v91, splat(if ((v107 != 0u32)) { u32::MAX } else { 0 }), splat(if v96 { u32::MAX } else { 0 }));
						v111 = v109;
						break 'b8;
					}
				}
				v112 = bsl_r(v91, v111, v89);
				v99 = v112;
				break 'b7;
			} else {
				v99 = v89;
				break 'b7;
			}
		}
		v100 = v99;
		v101 = and_r(v5, v100);
		v102 = bic_r(v5, v101);
		v103 = any(&v102);
		if v103 {
			'b13: {
				v114 = fla((cx.fp as u64).wrapping_add(19968), 216);
				v115 = fla((cx.fp as u64).wrapping_add(26880), 216);
				i106c1ce1caa2ef29(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v102, v55, v69, v72, false);
				v117 = fla((cx.fp as u64).wrapping_add(104448), 216);
				cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(104448), &v102, 216);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v102, 216);
				v121 = ld_u32(((cx.fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v122 = fla((cx.fp as u64).wrapping_add(33792), 64);
				v123 = v69.wrapping_add(4u64);
				v124 = (((v123 as u64)) as *const u32).read_unaligned();
				v125 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v102, v55, v124);
				v126 = fla((cx.fp as u64).wrapping_add(35840), 64);
				i62afef9efb2db290(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v102, v125, v121);
				v128 = fla((cx.fp as u64).wrapping_add(87552), 64);
				cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(87552), &v102, 64);
				cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v102, 64);
				v132 = ld_u64(((cx.fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
				v134 = ld_u32(((cx.fp as u64).wrapping_add(35840).wrapping_add(16u64)) as *const u8, iota(0), 64);
				v136 = ld_u32(((cx.fp as u64).wrapping_add(35840).wrapping_add(20u64)) as *const u8, iota(0), 64);
				v137 = (((v123 as u64)) as *const u32).read_unaligned();
				v138 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v102, v55, v137);
				v139 = fla((cx.fp as u64).wrapping_add(38144), 104);
				v141 = (((v69.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v142 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v102, v55, v141);
				v143 = fla((cx.fp as u64).wrapping_add(84480), 64);
				cpyb((cx.fp as u64).wrapping_add(84480), (cx.fp as u64).wrapping_add(33792), &v102, 64);
				v145 = ld_u64(((cx.fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
				v147 = lda_u32(add64(v145, splat64(4u64 as u64)), v102);
				v148 = fla((cx.fp as u64).wrapping_add(41472), 104);
				i788ef6c257ab5062(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v102, splat64(v142 as u64), v114, v147);
				v150 = fla((cx.fp as u64).wrapping_add(110592), 104);
				cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(110592), &v102, 104);
				cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(41472), &v102, 104);
				v154 = ld_u64(((cx.fp as u64).wrapping_add(41472).wrapping_add(0u64)) as *const u8, iota(0), 104);
				v156 = ld_u32(((cx.fp as u64).wrapping_add(41472).wrapping_add(24u64)) as *const u8, iota(0), 104);
				v158 = ld_u32(((cx.fp as u64).wrapping_add(41472).wrapping_add(28u64)) as *const u8, iota(0), 104);
				cpyb((cx.fp as u64).wrapping_add(84480), (cx.fp as u64).wrapping_add(33792), &v102, 64);
				v160 = ld_u64(((cx.fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
				v162 = lda_u32(add64(v160, splat64(0u64 as u64)), v102);
				v164 = lda_u32(add64(v132, splat64(24u64 as u64)), v102);
				v166 = clt_r(v164, v162);
				v167 = bic_r(v102, v166);
				v168 = bsl_r(v167, splat(0u32 as u32), v162);
				v170 = clt_r(v83, v168);
				v171 = and_r(v102, v170);
				v172 = bic_r(v102, v170);
				v173 = any(&v171);
				if v173 {
					cpyb((cx.fp as u64).wrapping_add(84480), (cx.fp as u64).wrapping_add(33792), &v171, 64);
					v177 = ld_u64(((cx.fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
					v178 = fla((cx.fp as u64).wrapping_add(84504), 64);
					v179 = ld_u32(((cx.fp as u64).wrapping_add(84504)) as *const u8, iota(0), 64);
					v180 = fla((cx.fp as u64).wrapping_add(84524), 64);
					v181 = ld_u32(((cx.fp as u64).wrapping_add(84524)) as *const u8, iota(0), 64);
					v182 = fla((cx.fp as u64).wrapping_add(87040), 16);
					{ let i = words2(iota(0)); stj_u64(v171, v177, |j| (((cx.fp as u64).wrapping_add(87040).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					{ let i = words2(iota(0)); stj_u32(v171, v179, |j| (((cx.fp as u64).wrapping_add(87040).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					{ let i = words2(iota(0)); stj_u32(v171, v181, |j| (((cx.fp as u64).wrapping_add(87040).wrapping_add(12u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v189 = fla((cx.fp as u64).wrapping_add(45056), 16);
					cpyb((cx.fp as u64).wrapping_add(45056), (cx.fp as u64).wrapping_add(87040), &v171, 16);
					cpyb((cx.fp as u64).wrapping_add(84480), (cx.fp as u64).wrapping_add(33792), &v171, 64);
					v192 = ld_u64(((cx.fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
					v194 = lda_u32(add64(v192, splat64(0u64 as u64)), v171);
					v195 = (((cx.fp as u64).wrapping_add(35840).wrapping_add(16u64).wrapping_add(first(&v171) as u64 * 64)) as *const u32).read_unaligned();
					if5315921e78d95e7(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v171, v189, v132, 24u32, v132, v195, v136, v194, v83);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			v199 = any(&v172);
			if v199 {
				v201 = fla((cx.fp as u64).wrapping_add(54784), 480);
				i58ea2707874c98eb(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v172, v114, splat64(v138 as u64));
				v203 = fla((cx.fp as u64).wrapping_add(121856), 480);
				cpyb((cx.fp as u64).wrapping_add(54784), (cx.fp as u64).wrapping_add(121856), &v172, 480);
				v205 = fla((cx.fp as u64).wrapping_add(45568), 288);
				i2ca66bd6d2d72711(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v172, v139, v201, splat64(v138 as u64));
				v207 = fla((cx.fp as u64).wrapping_add(112640), 288);
				cpyb((cx.fp as u64).wrapping_add(45568), (cx.fp as u64).wrapping_add(112640), &v172, 288);
				v209 = fla((cx.fp as u64).wrapping_add(70144), 216);
				i949b3acaaca5da10(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v172, v114);
				v211 = fla((cx.fp as u64).wrapping_add(100352), 216);
				cpyb((cx.fp as u64).wrapping_add(70144), (cx.fp as u64).wrapping_add(100352), &v172, 216);
				v213 = ld_u32(((cx.fp as u64).wrapping_add(70144)) as *const u8, iota(0), 216);
				v214 = fla((cx.fp as u64).wrapping_add(77056), 216);
				i949b3acaaca5da10(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v172, v114);
				cpyb((cx.fp as u64).wrapping_add(77056), (cx.fp as u64).wrapping_add(100352), &v172, 216);
				v218 = ld_u32(((cx.fp as u64).wrapping_add(77056).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v219 = add_r(v213, v218);
				cpyb((cx.fp as u64).wrapping_add(84480), (cx.fp as u64).wrapping_add(33792), &v172, 64);
				v221 = ld_u64(((cx.fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
				v223 = lda_u32(add64(v221, splat64(4u64 as u64)), v172);
				v224 = mul_r(v219, v223);
				i82ab0845df032001(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v172, v205, v132, 32u32, v154, v156, v158, v224, sub_r(v83, v168));
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `consolidate_enc_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4e6b2338b99a9255(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	iea5046d70a4e8990(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i8705ef85dd07be1f(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = iad7399f9394eb7a2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i20a37d332bbbba89(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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
		i426fca0a437b39bc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `rr_child`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4e7008642499de96(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v11: u32;
	let mut v14: R<4>;
	let mut v15: R<4>;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v46: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v28: R<2>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v11 = 0u32;
	v14 = add64(a0, splat64(8u64 as u64));
	v15 = lda_u64(v14, v0);
	v16 = add64(a0, splat64(40u64 as u64));
	v17 = lda_u64(v14, v0);
	v18 = i02a58ce991e39657(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v0, v15, v16, v17, a1);
	(v20, v21, v22, v23) = (v0, v18, splat(v11 as u32), v4);
	'l1: loop {
		'b6: {
			v24 = any(&v20);
			if v24 {
				v32 = cne_r(v21, splat(4294967295u32 as u32));
				v33 = and_r(v20, v32);
				v34 = any(&v33);
				if v34 {
					v38 = lda_u64(add64(a0, splat64(24u64 as u64)), v33);
					v39 = lda_u64(v14, v33);
					v40 = lda_u64(v14, v33);
					v41 = i48a764a0dd16b95a(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v33, v39, v16, v40, v21);
					v46 = lda_u32(add64(v38, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v41)), R([vdupq_n_u32(0); 2]))), v33);
					v51 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v46, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(a2 as u32));
					v52 = and_r(v33, v51);
					v53 = bsl_r(v52, v21, v22);
					v54 = orr_r(v23, v52);
					v55 = bic_r(v33, v54);
					v56 = any(&v55);
					if v56 {
						v59 = lda_u64(v14, v55);
						v60 = lda_u64(v14, v55);
						v61 = ibf112c2637b150e0(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v55, v59, v16, v60, v21);
						v62 = lda_u64(v14, v55);
						v63 = lda_u64(v14, v55);
						v64 = ibf112c2637b150e0(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v55, v62, v16, v63, a1);
						v66 = clt_r(v61, v64);
						v67 = bic_r(v55, v66);
						v68 = bsl_r(v67, splat(4294967295u32 as u32), v61);
						(v20, v21, v22, v23) = (v55, v68, v53, v54);
						continue 'l1;
					} else {
						(v26, v27) = (v54, v53);
						break 'b6;
					}
				} else {
					(v26, v27) = (v23, v22);
					break 'b6;
				}
			} else {
				(v26, v27) = (v23, v22);
				break 'b6;
			}
		}
		v28 = bic_r(v0, v26);
		return bsl_r(v28, splat(4294967295u32 as u32), v27);
	}
}

/// `wv_map_set`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4e9b7bd87831e17d(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<4>, a6: R<2>, a7: R<2>, a8: R<2>) {
	let mut v2: R<2>;
	let mut v15: R<2>;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<4>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v60: bool;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v97: u32;
	v2 = k;
	v15 = R([vdupq_n_u32(0); 2]);
	v21 = lda_u64(add64(a2, splat64(8u64 as u64)), v2);
	v23 = lda_u32(add64(v21, splat64(360u64 as u64)), v2);
	v24 = sub_r(v23, splat(1u32 as u32));
	v25 = if40525b5edc5f9a7(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v2, a4, a5, a6);
	v26 = and_r(v25, v24);
	(v28, v29, v30, v31) = (v2, 0u32, v26, v15);
	'l1: loop {
		v32 = any(&v28);
		if v32 {
			v35 = cle_r(splat(v29 as u32), v24);
			v36 = and_r(v28, v35);
			v37 = any(&v36);
			if v37 {
				'b10: {
					v40 = add64(a3, splat64(328u64 as u64));
					v43 = add64(v40, cat_w(mul_r(splat(4u32 as u32), v30), R([vdupq_n_u32(0); 2])));
					v44 = a7;
					v45 = and_r(v36, v44);
					v46 = bic_r(v36, v44);
					v47 = any(&v45);
					if v47 {
						'b11: {
							v50 = { let a = l64(v43); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v45); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
							v53 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v50.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(7u32 as u32)), a4);
							v54 = v53;
							v55 = and_r(v45, v54);
							v56 = any(&v55);
							if v56 {
								v62 = ic9244daba455c17e(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v55, a0, a1, a2, a4, v50, a5, a6);
								v63 = bsl_r(v55, v62, v53);
								v66 = v63;
								break 'b11;
							} else {
								v66 = v53;
								break 'b11;
							}
						}
						v67 = v66;
						v68 = and_r(v45, v67);
						v69 = any(&v68);
						if v69 {
							{ let a = l64(v43); let xs = words2(a8); let ys = [0; 8]; let b = bits(&v68); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs2(o) };
							v72 = orr_r(v31, v68);
							v59 = v72;
							break 'b10;
						} else {
							v59 = v31;
							break 'b10;
						}
					} else {
						v59 = v31;
						break 'b10;
					}
				}
				'b16: {
					v60 = any(&v46);
					if v60 {
						v75 = { let a = l64(v43); let xs = words2(splat(0u32 as u32)); let ys = words2(a8); let b = bits(&v46); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
						v77 = ceq_r(v75, splat(4294967295u32 as u32));
						v78 = and_r(v46, v77);
						v79 = bic_r(v46, v78);
						v80 = bic_r(v79, v59);
						v82 = ceq_r(v75, splat(0u32 as u32));
						v83 = and_r(v80, v82);
						v84 = orr_r(v59, v83);
						(v87, v88) = (v78, v84);
						break 'b16;
					} else {
						(v87, v88) = (v15, v59);
						break 'b16;
					}
				}
				v89 = bic_r(v36, v87);
				v90 = bic_r(v89, v88);
				v93 = bsl_r(v90, and_r(add_r(v30, splat(1u32 as u32)), v24), v30);
				v94 = bic_r(v36, v88);
				v95 = any(&v94);
				if v95 {
					v97 = v29.wrapping_add(1u32);
					(v28, v29, v30, v31) = (v94, v97, v93, v88);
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

/// `wave_source_write`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4fbc3a7e4f20b408(cx: Cx) {
	let mut v1: R<2>;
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
	let mut v65: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
	ib3e5af2639242669(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_passes_more`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4fbd569d8cb43618(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> bool {
	let mut v4: R<2>;
	let mut v13: u64;
	let mut v15: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v24: u64;
	let mut v27: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v43: bool;
	let mut v35: u32;
	let mut v37: u64;
	let mut v38: u32;
	let mut v41: bool;
	'b3: {
		v4 = k;
		v13 = (cx.fp as u64).wrapping_add(14336);
		i6eb42981a14047f8(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v4, a0, a1, a2, true);
		v15 = (cx.fp as u64).wrapping_add(46080);
		core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		v18 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v19 = a1.wrapping_add(4u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		v21 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v4, a0, v20);
		v22 = (cx.fp as u64).wrapping_add(23296);
		i59fafcefee8646fd(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v4, v21, v18);
		v24 = (cx.fp as u64).wrapping_add(29184);
		core::ptr::copy((v24 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
		v27 = (((v22.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v28 = (((v19 as u64)) as *const u32).read_unaligned();
		v29 = ib8b5fe6bb3458e60(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v4, a0, v28);
		v30 = v27.wrapping_add(12u64);
		v31 = (((v30 as u64)) as *const u32).read_unaligned();
		if ((v31 >= v18)) {
			v43 = false;
			break 'b3;
		} else {
			v35 = 16u32.wrapping_mul(v31);
			(((v30 as u64)) as *mut u32).write_unaligned(v35);
			v37 = v27.wrapping_add(16u64);
			v38 = (((v37 as u64)) as *const u32).read_unaligned();
			(((v37 as u64)) as *mut u32).write_unaligned(((v38 ^ 1u32)));
			v41 = (v35 < v18);
			v43 = v41;
			break 'b3;
		}
	}
	return v43;
}

/// `merge_xpasses_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4fe0f63243e7caa9(cx: Cx) {
	let mut v1: R<2>;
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
	let mut v64: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
	if33935b8906f02a1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `state_owner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i50075f8ff631ddd1(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v9: u32;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v20: R<2>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v9 = 0u32;
	(v11, v12, v13, v14, v15, v16, v17) = (v0, splat(a1 as u32), splat(v9 as u32), splat(v9 as u32), splat(v9 as u32), splat(v9 as u32), v4);
	'l1: loop {
		'b6: {
			v18 = any(&v11);
			if v18 {
				v24 = cne_r(v12, splat(4294967295u32 as u32));
				v25 = and_r(v11, v24);
				v26 = any(&v25);
				if v26 {
					v29 = fla((cx.fp as u64).wrapping_add(8960), 80);
					ieacd5a3a946e6f12(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v25, a0, v12);
					v31 = fla((cx.fp as u64).wrapping_add(20992), 80);
					cpyb((cx.fp as u64).wrapping_add(8960), (cx.fp as u64).wrapping_add(20992), &v25, 80);
					v34 = ld_u32(((cx.fp as u64).wrapping_add(8960).wrapping_add(44u64)) as *const u8, iota(0), 80);
					v36 = ld_u32(((cx.fp as u64).wrapping_add(8960).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v38 = ld_u32(((cx.fp as u64).wrapping_add(8960).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v39 = bsl_r(v25, v34, v13);
					v40 = bsl_r(v25, v36, v14);
					v41 = bsl_r(v25, v38, v15);
					v43 = cge_r(a2, v39);
					v44 = and_r(v25, v43);
					v46 = clt_r(a2, v40);
					v47 = bic_r(v44, v46);
					v49 = bsl_r(v44, bsl_r(v47, splat(4294967295u32 as u32), v12), v16);
					v50 = orr_r(v17, v44);
					v51 = bic_r(v25, v50);
					v52 = bsl_r(v51, v41, v12);
					(v11, v12, v13, v14, v15, v16, v17) = (v51, v52, v39, v40, v41, v49, v50);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v20 = bic_r(v0, v17);
		return bsl_r(v20, splat(4294967295u32 as u32), v16);
	}
}

/// `sk_varint`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i507e75a6fbda591e(cx: Cx, k: R<2>, a0: u64) -> u64 {
	let mut v2: R<2>;
	let mut v5: R<2>;
	let mut v11: u64;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v17: u8;
	let mut v18: u32;
	let mut v20: u64;
	let mut v23: u64;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: u64;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: u32;
	let mut v46: u64;
	let mut v49: u64;
	v2 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v11 = 0u64;
	(v13, v14, v15, v16) = (0u32, 0u64, v5, v11);
	'l1: loop {
		'b4: {
			v17 = ibb3e8f2f636509aa(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v2, a0);
			v18 = (v17 as u32);
			v20 = (((v18 & 127u32)) as u64);
			v23 = (v14 | v20.wrapping_shl(((v13 as u64)) as u32));
			if ((((v18 & 128u32)) == 0u32)) {
				v28 = orr_r(v15, v2);
				(v31, v32) = (v28, v23);
				break 'b4;
			} else {
				(v31, v32) = (v15, v16);
				break 'b4;
			}
		}
		'b9: {
			v33 = bic_r(v2, v31);
			v34 = any(&v33);
			if v34 {
				v36 = v13.wrapping_add(7u32);
				if v34 {
					if ((v36 < 64u32)) {
						(v13, v14, v15, v16) = (v36, v23, v31, v32);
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
		'b14: {
			if v34 {
				(((a0.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
				v46 = if any(&v33) { 0u64 } else { v32 };
				v49 = v46;
				break 'b14;
			} else {
				v49 = v32;
				break 'b14;
			}
		}
		return v49;
	}
}

/// `enc_dict_limit`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i50af7e799afb6487(cx: Cx, k: R<2>, a0: u64) -> u64 {
	let mut v4: R<2>;
	let mut v13: bool;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u64;
	let mut v24: u64;
	let mut v22: bool;
	let mut v38: u32;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v33: u64;
	let mut v43: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v44: bool;
	let mut v57: u64;
	let mut v62: u32;
	let mut v69: u32;
	'b3: {
		v4 = k;
		v13 = ((((a0.wrapping_add(88u64) as u64)) as *const u8).read_unaligned() != 0);
		v15 = (((a0.wrapping_add(160u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		if v13 {
			v24 = 0u64;
			break 'b3;
		} else {
			'b6: {
				v22 = (v15 < 32u32);
				if v22 {
					v38 = v15;
					break 'b6;
				} else {
					v38 = 32u32;
					break 'b6;
				}
			}
			if ((1u32 < v38)) {
				(v26, v27) = (1u32, 0u64);
				'l9: loop {
					'b12: {
						v28 = (v17 as u64);
						v29 = (v26 as u64);
						v33 = v28.wrapping_mul(v29).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
						if ((v33 >= v19)) {
							v43 = v27;
							break 'b12;
						} else {
							'b17: {
								v49 = v19.wrapping_sub(v33).wrapping_sub(1u64).wrapping_mul(64u64);
								v51 = v49.checked_div(((v15 as u64))).unwrap_or(0);
								v52 = 1u64.wrapping_shl(v29 as u32);
								if ((v52 < v51)) {
									v57 = v52;
									break 'b17;
								} else {
									v57 = v51;
									break 'b17;
								}
							}
							if ((v57 > v27)) {
								v43 = v57;
								break 'b12;
							} else {
								v43 = v27;
								break 'b12;
							}
						}
					}
					v44 = any(&v4);
					if v44 {
						v62 = v26.wrapping_add(1u32);
						if v44 {
							'b24: {
								if v22 {
									v69 = v15;
									break 'b24;
								} else {
									v69 = 32u32;
									break 'b24;
								}
							}
							if ((v62 < v69)) {
								(v26, v27) = (v62, v43);
								continue 'l9;
							} else {
								v24 = v43;
								break 'b3;
							}
						} else {
							v24 = v43;
							break 'b3;
						}
					} else {
						v24 = v43;
						break 'b3;
					}
				}
			} else {
				v24 = 0u64;
				break 'b3;
			}
		}
	}
	return v24;
}

/// `po_group_walk`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i50d7d4f12bb3dcd0(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>, a4: R<4>) -> R<4> {
	let mut v4: R<2>;
	let mut v12: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v25: R<4>;
	let mut v30: R<2>;
	let mut v31: u32;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v28: R<4>;
	let mut v35: bool;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v49: R<4>;
	let mut v51: R<4>;
	let mut v53: R<4>;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v234: R<4>;
	let mut v235: R<4>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<4>;
	let mut v242: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v244: R<4>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v110: R<2>;
	let mut v116: R<2>;
	let mut v117: u32;
	let mut v118: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v119: bool;
	let mut v224: u32;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v121: R<2>;
	let mut v136: R<4>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v145: R<4>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v151: R<2>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v189: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v156: R<4>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v199: R<4>;
	let mut v201: R<4>;
	let mut v203: R<4>;
	let mut v205: R<2>;
	let mut v206: R<4>;
	let mut v207: R<2>;
	let mut v208: R<4>;
	let mut v209: R<4>;
	let mut v210: R<4>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<4>;
	let mut v215: R<4>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v220: R<4>;
	let mut v221: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: bool;
	let mut v169: u32;
	'b4: {
		v4 = k;
		v12 = 0u64;
		v16 = ib6f48cbedc0ef3b7(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v4, a0, a1, a2);
		v17 = if6ac4f94bae5813b(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v4, a0, a1, a2);
		v18 = v17;
		v19 = and_r(v4, v18);
		v20 = bic_r(v4, v19);
		v21 = any(&v20);
		if v21 {
			v25 = orr_r(a3, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(a2, R([vdupq_n_u32(0); 2]))), splat(63))));
			(v30, v31, v32, v33, v34) = (v20, 0u32, a4, splat64(0u64 as u64), splat(0u32 as u32));
			'l3: loop {
				'b9: {
					v35 = any(&v30);
					if v35 {
						v42 = lda_u32(add64(a1, splat64(52u64 as u64)), v30);
						v44 = clt_r(splat(v31 as u32), v42);
						v45 = and_r(v30, v44);
						v46 = any(&v45);
						if v46 {
							'b14: {
								v49 = fla((cx.fp as u64).wrapping_add(11264), 4);
								{ let v: R<2> = splat(4294967295u32 as u32); for r in 0..2 { store_masked_u32((((cx.fp as u64).wrapping_add(11264)) as *mut u32).add(4 * r), v.0[r], v45.0[r]); } }
								v51 = fla((cx.fp as u64).wrapping_add(11520), 4);
								{ let v: R<2> = splat(4294967295u32 as u32); for r in 0..2 { store_masked_u32((((cx.fp as u64).wrapping_add(11520)) as *mut u32).add(4 * r), v.0[r], v45.0[r]); } }
								v53 = fla((cx.fp as u64).wrapping_add(11776), 4);
								{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { store_masked_u32((((cx.fp as u64).wrapping_add(11776)) as *mut u32).add(4 * r), v.0[r], v45.0[r]); } }
								v55 = ceq_r(splat(v31 as u32), a2);
								v56 = (v31 as u64);
								v60 = orr_r(v55, ne64(and_r(shr64(a3, (v56 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64)));
								v61 = v60;
								v62 = bic_r(v45, v61);
								v63 = any(&v62);
								if v63 {
									v66 = i2c8e3c3de64955ca(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v62, a0, a1, splat(v31 as u32));
									v68 = bsl_r(v62, ceq_r(v66, R([vdupq_n_u32(0); 2])), v60);
									v71 = v68;
									break 'b14;
								} else {
									v71 = v60;
									break 'b14;
								}
							}
							'b20: {
								v72 = v71;
								v73 = bic_r(v45, v72);
								v74 = any(&v73);
								if v74 {
									v76 = if6ac4f94bae5813b(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v73, a0, a1, splat(v31 as u32));
									v77 = bsl_r(v73, v76, v71);
									v80 = v77;
									break 'b20;
								} else {
									v80 = v71;
									break 'b20;
								}
							}
							'b23: {
								v81 = v80;
								v82 = bic_r(v45, v81);
								v83 = any(&v82);
								if v83 {
									v85 = i1d5e5703004e8f9e(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v82, a0, a1, splat(v31 as u32), v49, v51);
									v87 = bsl_r(v82, ceq_r(v85, splat(4294967295u32 as u32)), v80);
									v90 = v87;
									break 'b23;
								} else {
									v90 = v80;
									break 'b23;
								}
							}
							'b28: {
								v91 = v90;
								v92 = and_r(v45, v91);
								v93 = bic_r(v45, v92);
								v94 = bic_r(v93, v19);
								v95 = any(&v94);
								if v95 {
									v97 = i1b8a90c154705e12(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v94, a0, a1, splat(v31 as u32), v25, v53);
									v98 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11776)) as *const u32).add(4 * r))));
									v100 = ceq_r(v98, splat(0u32 as u32));
									v101 = and_r(v94, v100);
									v102 = orr_r(v92, v101);
									v103 = bic_r(v94, v102);
									v104 = bic_r(v103, v19);
									v105 = any(&v104);
									if v105 {
										(v116, v117, v118) = (v104, 0u32, splat(0u32 as u32));
										'l29: loop {
											'b36: {
												v119 = any(&v116);
												if v119 {
													v131 = clt_r(splat(v117 as u32), v16);
													v132 = and_r(v116, v131);
													v133 = any(&v132);
													if v133 {
														'b41: {
															v136 = fla((cx.fp as u64).wrapping_add(12544), 8);
															{ let i = words2(iota(0)); stj_u64(v132, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v138 = ifc56ec2ea78660ad(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v132, a0, a1, a2, v117, v136);
															v139 = ceq_r(v138, splat(1u32 as u32));
															v140 = v139;
															v141 = and_r(v132, v140);
															v142 = any(&v141);
															if v142 {
																v145 = ld64n((cx.fp as u64).wrapping_add(12544) as u64);
																v146 = i4120487a201f695c(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v141, a0, a1, v145, a3);
																v148 = bsl_r(v141, ceq_r(v146, R([vdupq_n_u32(0); 2])), v139);
																v151 = v148;
																break 'b41;
															} else {
																v151 = v139;
																break 'b41;
															}
														}
														'b48: {
															v152 = v151;
															v153 = and_r(v132, v152);
															v154 = any(&v153);
															if v154 {
																v156 = ld64n((cx.fp as u64).wrapping_add(12544) as u64);
																v157 = i8d4b3aa898378a49(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v153, a0, a1, v31, v156);
																v159 = bsl_r(v153, ceq_r(v157, R([vdupq_n_u32(0); 2])), v151);
																v162 = v159;
																break 'b48;
															} else {
																v162 = v151;
																break 'b48;
															}
														}
														v163 = v162;
														v164 = and_r(v132, v163);
														v165 = bsl_r(v164, splat(1u32 as u32), v118);
														v166 = bic_r(v132, v19);
														v167 = any(&v166);
														if v167 {
															v169 = v117.wrapping_add(1u32);
															(v116, v117, v118) = (v166, v169, v165);
															continue 'l29;
														} else {
															v121 = v165;
															break 'b36;
														}
													} else {
														v121 = v118;
														break 'b36;
													}
												} else {
													v121 = v118;
													break 'b36;
												}
											}
											v123 = cne_r(v121, splat(0u32 as u32));
											v124 = and_r(v104, v123);
											v125 = orr_r(v102, v124);
											v126 = bic_r(v104, v125);
											v127 = bic_r(v126, v19);
											v128 = any(&v127);
											if v128 {
												v172 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11520)) as *const u32).add(4 * r))));
												v174 = cne_r(v172, splat(4294967295u32 as u32));
												v175 = and_r(v127, v174);
												v176 = bic_r(v127, v174);
												v177 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11520)) as *const u32).add(4 * r))));
												v178 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11264)) as *const u32).add(4 * r))));
												v179 = bsl_r(v176, v178, v177);
												v181 = ceq_r(v179, splat(4294967295u32 as u32));
												v182 = and_r(v127, v181);
												v183 = orr_r(v125, v182);
												v184 = bic_r(v127, v183);
												v185 = bic_r(v184, v19);
												v186 = any(&v185);
												if v186 {
													v189 = i1b8a90c154705e12(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v185, a0, a1, splat(v31 as u32), a3, v53);
													v191 = ceq_r(v189, splat(0u32 as u32));
													v192 = and_r(v185, v191);
													v193 = orr_r(v183, v192);
													v194 = bic_r(v185, v193);
													v195 = bic_r(v194, v19);
													v196 = any(&v195);
													if v196 {
														v199 = fla((cx.fp as u64).wrapping_add(12800), 4);
														{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { store_masked_u32((((cx.fp as u64).wrapping_add(12800)) as *mut u32).add(4 * r), v.0[r], v195.0[r]); } }
														v201 = fla((cx.fp as u64).wrapping_add(13056), 4);
														{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { store_masked_u32((((cx.fp as u64).wrapping_add(13056)) as *mut u32).add(4 * r), v.0[r], v195.0[r]); } }
														v203 = fla((cx.fp as u64).wrapping_add(13312), 8);
														{ let i = words2(iota(0)); stj_u64(v195, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(13312)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v205 = ib6f48cbedc0ef3b7(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v195, a0, a1, splat(v31 as u32));
														v206 = ic5a8be4c9533760c(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v195, v205, v189, v199);
														v207 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12800)) as *const u32).add(4 * r))));
														v208 = id1adc6934301b2e7(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v195, a0, v179, v206, v207, v203);
														v209 = ieedb0a151b2f76c0(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v195, a0, v179, 0u64, 0u32);
														v210 = ia4d89eb43a5137e2(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v195, a0, a1, splat(v31 as u32), v179, v189, v209, v201);
														v212 = lt64(v210, v32);
														v213 = and_r(v195, v212);
														v214 = bsl_w(v213, v210, v32);
														v215 = add64(v33, v208);
														v217 = lt64(v215, v33);
														v218 = bic_r(v195, v217);
														v220 = bsl_w(v195, bsl_w(v218, v215, splat64(18446744073709551615u64 as u64)), v33);
														v221 = bsl_r(v195, splat(1u32 as u32), v34);
														(v108, v109, v110) = (v214, v220, v221);
														break 'b28;
													} else {
														(v108, v109, v110) = (v32, v33, v34);
														break 'b28;
													}
												} else {
													(v108, v109, v110) = (v32, v33, v34);
													break 'b28;
												}
											} else {
												(v108, v109, v110) = (v32, v33, v34);
												break 'b28;
											}
										}
									} else {
										(v108, v109, v110) = (v32, v33, v34);
										break 'b28;
									}
								} else {
									(v108, v109, v110) = (v32, v33, v34);
									break 'b28;
								}
							}
							v111 = bic_r(v45, v19);
							v112 = any(&v111);
							if v112 {
								v224 = v31.wrapping_add(1u32);
								(v30, v31, v32, v33, v34) = (v111, v224, v108, v109, v110);
								continue 'l3;
							} else {
								(v37, v38, v39) = (v110, v108, v109);
								break 'b9;
							}
						} else {
							(v37, v38, v39) = (v34, v32, v33);
							break 'b9;
						}
					} else {
						(v37, v38, v39) = (v34, v32, v33);
						break 'b9;
					}
				}
				if v21 {
					'b19: {
						v228 = cne_r(v37, splat(0u32 as u32));
						v229 = and_r(v20, v228);
						v230 = bic_r(v20, v228);
						v231 = any(&v229);
						if v231 {
							v234 = i9316de3216623673(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v229, v39, 65536u64);
							v235 = add64(v38, v234);
							v237 = lt64(v235, v38);
							v238 = bic_r(v229, v237);
							v239 = bsl_w(v238, v235, splat64(18446744073709551615u64 as u64));
							v242 = v239;
							break 'b19;
						} else {
							v242 = splat64(v12 as u64);
							break 'b19;
						}
					}
					v244 = bsl_w(v20, bsl_w(v230, splat64(18446744073709551615u64 as u64), v242), splat64(18446744073709551615u64 as u64));
					v28 = v244;
					break 'b4;
				} else {
					v28 = splat64(18446744073709551615u64 as u64);
					break 'b4;
				}
			}
		} else {
			v28 = splat64(18446744073709551615u64 as u64);
			break 'b4;
		}
	}
	return v28;
}


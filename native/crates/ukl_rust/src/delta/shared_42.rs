//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `blob_find`, called.
pub(super) unsafe fn i88f740543fb58041(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v17: bool;
	let mut v18: i64;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: u64;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v39: bool;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v46: R<4>;
	let mut v50: R<4>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v83: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v85: R<2>;
	let mut v86: R<4>;
	let mut v102: R<2>;
	let mut v103: R<4>;
	let mut v104: u64;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v112: R<4>;
	let mut v116: R<4>;
	let mut v134: R<2>;
	let mut v135: R<4>;
	let mut v136: u64;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v143: R<2>;
	let mut v144: R<4>;
	let mut v145: R<4>;
	let mut v146: R<4>;
	let mut v147: R<2>;
	let mut v119: R<4>;
	let mut v120: R<4>;
	let mut v124: R<4>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v152: R<4>;
	let mut v156: R<4>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v131: R<2>;
	let mut v159: R<4>;
	let mut v160: R<4>;
	let mut v163: R<4>;
	let mut v164: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v167: R<4>;
	let mut v171: R<4>;
	let mut v174: R<4>;
	let mut v175: R<4>;
	let mut v178: R<4>;
	let mut v179: R<2>;
	let mut v182: R<4>;
	let mut v186: R<4>;
	let mut v189: R<4>;
	let mut v190: R<4>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	'b5: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v17 = false;
		v18 = 0i64;
		v19 = (l64(a0)[first(&v3)] as u64);
		v21 = eq64(a0, splat64(v19 as u64));
		v22 = bic_r(v3, v21);
		v23 = (l64(a2)[first(&v3)] as u64);
		v25 = eq64(a2, splat64(v23 as u64));
		v26 = bic_r(v3, v25);
		v27 = orr_r(v22, v26);
		v28 = (l64(a3)[first(&v3)] as u64);
		v30 = eq64(a3, splat64(v28 as u64));
		v31 = bic_r(v3, v30);
		v32 = orr_r(v27, v31);
		v33 = any(&v32);
		if v33 {
			'b6: {
				v35 = fla(cx.fp as u64 + 6400, 352);
				v37 = lda_u64(add64(a2, splat64(0u64 as u64)), v3);
				v38 = fla(cx.fp as u64 + 17664, 352);
				v39 = any(&v22);
				if v39 {
					id836e1564423a6d6(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v3, a0, a1, 0u32, v37);
					v46 = fla(cx.fp as u64 + 59392, 352);
					cpyb((cx.fp as u64 + 17664), (cx.fp as u64 + 59392), &v3, 352);
					break 'b6;
				} else {
					i540e365faef2917e(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v3, v19, a1, 0u32, v37);
					v50 = fla(cx.fp as u64 + 59392, 352);
					cpyb((cx.fp as u64 + 17664), (cx.fp as u64 + 59392), &v3, 352);
					break 'b6;
				}
			}
			cpyb((cx.fp as u64 + 6400), (cx.fp as u64 + 17664), &v3, 352);
			v54 = i7ca55b47c938be8d(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v3, v35);
			(v56, v57, v58, v59, v60, v61, v62, v63) = (v3, v54, splat64(v18 as u64), v8, splat64(v18 as u64), splat64(v18 as u64), splat64(v18 as u64), splat(if v17 { u32::MAX } else { 0 }));
			'l7: loop {
				'b12: {
					v64 = any(&v56);
					if v64 {
						v72 = cne_r(v57, splat(4294967295u32 as u32));
						v73 = and_r(v56, v72);
						v74 = any(&v73);
						if v74 {
							(v79, v80, v81, v82) = (v73, splat(1u32 as u32), splat(if true { u32::MAX } else { 0 }), v58);
							'l13: loop {
								'b18: {
									v83 = any(&v79);
									if v83 {
										v97 = and_r(clt_r(v80, splat(4u32 as u32)), v81);
										v98 = and_r(v79, v97);
										v99 = any(&v98);
										if v99 {
											'b23: {
												v102 = i7446bd4664504d3d(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v98, a0, a1, v57);
												v103 = fla(cx.fp as u64 + 36608, 80);
												v104 = (l64(a0)[first(&v98)] as u64);
												v106 = eq64(a0, splat64(v104 as u64));
												v107 = bic_r(v98, v106);
												v108 = any(&v107);
												if v108 {
													i72e30d77a38bb98b(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v98, a0, v102);
													v112 = fla(cx.fp as u64 + 48640, 80);
													cpyb((cx.fp as u64 + 36608), (cx.fp as u64 + 48640), &v98, 80);
													break 'b23;
												} else {
													i9789d9f202dcc230(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v98, v104, v102);
													v116 = fla(cx.fp as u64 + 48640, 80);
													cpyb((cx.fp as u64 + 36608), (cx.fp as u64 + 48640), &v98, 80);
													break 'b23;
												}
											}
											v119 = i1b946283b0bb7b3e(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v98, v103, v57, v80);
											v120 = bsl_w(v98, v119, v82);
											v124 = lda_u64(add64(a2, mul64(cat_w(v80, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64))), v98);
											v126 = bsl_r(v98, eq64(v120, v124), v81);
											v127 = bic_r(v98, v59);
											v128 = any(&v127);
											if v128 {
												v131 = bsl_r(v127, add_r(v80, splat(1u32 as u32)), v80);
												(v79, v80, v81, v82) = (v127, v131, v126, v120);
												continue 'l13;
											} else {
												(v85, v86) = (v126, v120);
												break 'b18;
											}
										} else {
											(v85, v86) = (v81, v82);
											break 'b18;
										}
									} else {
										(v85, v86) = (v81, v82);
										break 'b18;
									}
								}
								'b26: {
									v87 = bic_r(v73, v59);
									v89 = ceq_r(v85, R([vdupq_n_u32(0); 2]));
									v90 = and_r(v87, v89);
									v91 = bic_r(v87, v90);
									v92 = bic_r(v91, v59);
									v93 = any(&v92);
									if v93 {
										'b29: {
											v134 = i7446bd4664504d3d(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v92, a0, a1, v57);
											v135 = fla(cx.fp as u64 + 36608, 80);
											v136 = (l64(a0)[first(&v92)] as u64);
											v138 = eq64(a0, splat64(v136 as u64));
											v139 = bic_r(v92, v138);
											v140 = any(&v139);
											if v140 {
												i72e30d77a38bb98b(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v92, a0, v134);
												v152 = fla(cx.fp as u64 + 48640, 80);
												cpyb((cx.fp as u64 + 36608), (cx.fp as u64 + 48640), &v92, 80);
												break 'b29;
											} else {
												i9789d9f202dcc230(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v92, v136, v134);
												v156 = fla(cx.fp as u64 + 48640, 80);
												cpyb((cx.fp as u64 + 36608), (cx.fp as u64 + 48640), &v92, 80);
												break 'b29;
											}
										}
										'b34: {
											v159 = i1b946283b0bb7b3e(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v92, v135, v57, splat(4u32 as u32));
											v160 = bsl_w(v92, v159, v60);
											sta_u32(a3, v92, (lo::<2, 4>(v160)));
											v163 = add64(a3, splat64(4u64 as u64));
											v164 = i7446bd4664504d3d(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v92, a0, a1, v57);
											if v140 {
												i72e30d77a38bb98b(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v92, a0, v164);
												v167 = fla(cx.fp as u64 + 48640, 80);
												cpyb((cx.fp as u64 + 36608), (cx.fp as u64 + 48640), &v92, 80);
												break 'b34;
											} else {
												i9789d9f202dcc230(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v92, v136, v164);
												v171 = fla(cx.fp as u64 + 48640, 80);
												cpyb((cx.fp as u64 + 36608), (cx.fp as u64 + 48640), &v92, 80);
												break 'b34;
											}
										}
										'b37: {
											v174 = i1b946283b0bb7b3e(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v92, v135, v57, splat(5u32 as u32));
											v175 = bsl_w(v92, v174, v61);
											sta_u32(v163, v92, (lo::<2, 4>(v175)));
											v178 = add64(a3, splat64(8u64 as u64));
											v179 = i7446bd4664504d3d(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v92, a0, a1, v57);
											if v140 {
												i72e30d77a38bb98b(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v92, a0, v179);
												v182 = fla(cx.fp as u64 + 48640, 80);
												cpyb((cx.fp as u64 + 36608), (cx.fp as u64 + 48640), &v92, 80);
												break 'b37;
											} else {
												i9789d9f202dcc230(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v92, v136, v179);
												v186 = fla(cx.fp as u64 + 48640, 80);
												cpyb((cx.fp as u64 + 36608), (cx.fp as u64 + 48640), &v92, 80);
												break 'b37;
											}
										}
										v189 = i1b946283b0bb7b3e(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v92, v135, v57, splat(6u32 as u32));
										v190 = bsl_w(v92, v189, v62);
										sta_u32(v178, v92, (lo::<2, 4>(v190)));
										v193 = bsl_r(v92, splat(if true { u32::MAX } else { 0 }), v63);
										v194 = orr_r(v59, v92);
										(v143, v144, v145, v146, v147) = (v194, v160, v175, v190, v193);
										break 'b26;
									} else {
										(v143, v144, v145, v146, v147) = (v59, v60, v61, v62, v63);
										break 'b26;
									}
								}
								v148 = bic_r(v73, v143);
								v149 = any(&v148);
								if v149 {
									v196 = i7ca55b47c938be8d(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v148, v35);
									v197 = bsl_r(v148, v196, v57);
									(v56, v57, v58, v59, v60, v61, v62, v63) = (v148, v197, v86, v143, v144, v145, v146, v147);
									continue 'l7;
								} else {
									(v66, v67) = (v143, v147);
									break 'b12;
								}
							}
						} else {
							(v66, v67) = (v59, v63);
							break 'b12;
						}
					} else {
						(v66, v67) = (v59, v63);
						break 'b12;
					}
				}
				v68 = bic_r(v3, v66);
				v69 = bsl_r(v68, splat(if false { u32::MAX } else { 0 }), v67);
				v43 = v69;
				break 'b5;
			}
		} else {
			v41 = i6beef5104758e518(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v19, a1, v23, v28);
			v43 = v41;
			break 'b5;
		}
	}
	return v43;
}

/// `merge_enckeys_items_inner`, called.
pub(super) unsafe fn i8947813c4f720c12(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<2>;
	let mut v141: u64;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(v69, v72, splat(0u32 as u32));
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
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = ic537d872ddbd1a61(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words2(v150)[first(&v61)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_header`'s chunk of every lane.
pub(super) unsafe fn i894bb5cd708ff0bc(cx: Cx) {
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
	i479ea19bdfab49a7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_stats_items`'s chunk of every lane.
pub(super) unsafe fn i894c358e1e2971d7(cx: Cx) {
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
	i5a2f374df30ac4f2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_ranges`'s chunk of every lane.
pub(super) unsafe fn i898702b661822542(cx: Cx) {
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
	ia1cc6edcd5646ce8(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_enckeys_inner`, called.
pub(super) unsafe fn i89f0334b1d9473f7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v6: R<2>;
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
	let mut v113: R<4>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<4>;
	let mut v118: R<2>;
	let mut v119: R<4>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v127: R<4>;
	let mut v131: R<4>;
	let mut v135: u32;
	let mut v136: u64;
	let mut v137: R<4>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: R<4>;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v146: R<4>;
	let mut v148: R<4>;
	let mut v151: R<4>;
	let mut v153: R<4>;
	v6 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7936);
	v49 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 73216);
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v54 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v6, v83);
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
		v94 = and_r(v6, v93);
		v95 = bic_r(v6, v94);
		v96 = any(&v95);
		if v96 {
			'b13: {
				v107 = fla(cx.fp as u64 + 19968, 208);
				v108 = fla(cx.fp as u64 + 26624, 208);
				i250a55ad7b21dd60(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v62, v65, false);
				v110 = fla(cx.fp as u64 + 75776, 208);
				cpyb((cx.fp as u64 + 26624), (cx.fp as u64 + 75776), &v95, 208);
				cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v95, 208);
				v113 = fla(cx.fp as u64 + 33280, 64);
				v114 = v62.wrapping_add(4u64);
				v115 = (((v114 as u64)) as *const u32).read_unaligned();
				v116 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v115);
				v117 = fla(cx.fp as u64 + 20172, 208);
				v118 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v119 = fla(cx.fp as u64 + 35328, 64);
				v121 = splat(if ((v116 == v116)) { u32::MAX } else { 0 });
				v122 = bic_r(v95, v121);
				v123 = any(&v122);
				if v123 {
					ie87e1bc2c60190ed(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, splat64(v116 as u64), v118);
					v127 = fla(cx.fp as u64 + 59392, 64);
					cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 59392), &v95, 64);
					break 'b13;
				} else {
					ib91c16ffbcf6e439(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v116, v118);
					v131 = fla(cx.fp as u64 + 59392, 64);
					cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 59392), &v95, 64);
					break 'b13;
				}
			}
			cpyb((cx.fp as u64 + 33280), (cx.fp as u64 + 35328), &v95, 64);
			v135 = (((v114 as u64)) as *const u32).read_unaligned();
			v136 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v135);
			v137 = fla(cx.fp as u64 + 37632, 104);
			v139 = (((v62.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v140 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v139);
			v141 = fla(cx.fp as u64 + 56320, 64);
			cpyb((cx.fp as u64 + 56320), (cx.fp as u64 + 33280), &v95, 64);
			v143 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 64);
			v145 = lda_u32(add64(v143, splat64(4u64 as u64)), v95);
			v146 = fla(cx.fp as u64 + 40960, 104);
			i6f1a1859c848851d(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, splat64(v140 as u64), v107, v145);
			v148 = fla(cx.fp as u64 + 81920, 104);
			cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 81920), &v95, 104);
			cpyb((cx.fp as u64 + 37632), (cx.fp as u64 + 40960), &v95, 104);
			v151 = fla(cx.fp as u64 + 44288, 352);
			i71eac554bf0876c4(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v107, v113, splat64(v136 as u64), v137);
			v153 = fla(cx.fp as u64 + 87552, 352);
			cpyb((cx.fp as u64 + 44288), (cx.fp as u64 + 87552), &v95, 352);
			i84ab11351ce95cc3(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v151, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `clif_col_sealed`, called.
#[inline(never)]
pub(super) unsafe fn i89f6d1db711224bf(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v8: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v21: R<2>;
	let mut v35: R<4>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v47: R<4>;
	let mut v51: R<4>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<4>;
	let mut v65: bool;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v73: u32;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: R<4>;
	let mut v89: R<4>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v98: R<4>;
	let mut v99: R<2>;
	let mut v102: R<4>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v114: R<4>;
	let mut v117: R<4>;
	let mut v118: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v129: R<4>;
	let mut v132: R<2>;
	let mut v135: R<4>;
	let mut v136: R<2>;
	let mut v139: R<4>;
	let mut v140: R<4>;
	let mut v143: R<4>;
	let mut v144: R<4>;
	let mut v145: R<4>;
	let mut v149: R<4>;
	let mut v151: R<2>;
	let mut v153: R<4>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v160: R<4>;
	let mut v130: R<4>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v171: R<4>;
	let mut v172: R<2>;
	let mut v175: R<4>;
	let mut v178: R<4>;
	let mut v179: R<4>;
	let mut v186: R<4>;
	let mut v189: R<4>;
	let mut v161: bool;
	let mut v193: R<4>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v204: R<4>;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v212: R<4>;
	let mut v217: R<4>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v224: R<4>;
	let mut v225: R<2>;
	let mut v228: R<2>;
	let mut v229: R<4>;
	let mut v230: R<2>;
	let mut v233: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v239: R<2>;
	let mut v240: R<4>;
	let mut v243: R<4>;
	let mut v205: R<4>;
	let mut v246: R<2>;
	let mut v247: R<4>;
	let mut v248: R<4>;
	let mut v249: R<4>;
	let mut v250: R<2>;
	let mut v251: R<4>;
	let mut v252: R<4>;
	let mut v253: R<4>;
	let mut v254: R<2>;
	let mut v265: R<4>;
	let mut v244: bool;
	let mut v256: R<4>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: bool;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: bool;
	let mut v359: R<4>;
	let mut v270: R<4>;
	let mut v271: R<4>;
	let mut v273: R<2>;
	let mut v275: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v281: R<4>;
	let mut v282: R<2>;
	let mut v285: R<4>;
	let mut v288: R<4>;
	let mut v289: R<4>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v303: R<4>;
	let mut v305: R<4>;
	let mut v306: R<4>;
	let mut v307: R<4>;
	let mut v310: R<4>;
	let mut v311: R<4>;
	let mut v312: R<2>;
	let mut v313: R<4>;
	let mut v314: R<4>;
	let mut v322: R<4>;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v328: R<2>;
	let mut v331: R<4>;
	let mut v332: R<2>;
	let mut v335: R<4>;
	let mut v338: R<4>;
	let mut v339: R<4>;
	let mut v347: R<4>;
	let mut v362: R<2>;
	let mut v365: R<2>;
	let mut v366: R<4>;
	let mut v370: R<4>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: R<4>;
	let mut v377: R<4>;
	let mut v379: R<2>;
	let mut v381: R<2>;
	let mut v383: R<2>;
	let mut v386: R<4>;
	let mut v387: R<2>;
	let mut v390: R<4>;
	let mut v393: R<4>;
	let mut v394: R<4>;
	let mut v400: R<4>;
	let mut v401: R<2>;
	let mut v404: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v409: R<2>;
	let mut v410: R<4>;
	let mut v412: R<2>;
	let mut v414: R<2>;
	let mut v416: R<2>;
	let mut v419: R<4>;
	let mut v420: R<2>;
	let mut v423: R<4>;
	let mut v426: R<4>;
	let mut v427: R<4>;
	let mut v435: R<4>;
	let mut v438: R<4>;
	let mut v360: R<4>;
	let mut v315: R<4>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: bool;
	let mut v439: bool;
	let mut v441: R<2>;
	let mut v444: R<2>;
	let mut v445: R<4>;
	let mut v449: R<4>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: R<4>;
	let mut v456: R<2>;
	let mut v459: R<2>;
	let mut v460: R<4>;
	let mut v461: R<2>;
	let mut v464: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v469: R<2>;
	let mut v474: R<4>;
	let mut v475: R<4>;
	let mut v476: R<4>;
	let mut v478: R<2>;
	let mut v480: R<2>;
	let mut v482: R<2>;
	let mut v485: R<4>;
	let mut v486: R<2>;
	let mut v489: R<4>;
	let mut v492: R<4>;
	let mut v493: R<4>;
	let mut v499: R<4>;
	let mut v501: R<4>;
	let mut v503: R<2>;
	let mut v505: R<2>;
	let mut v507: R<2>;
	let mut v510: R<4>;
	let mut v511: R<2>;
	let mut v514: R<4>;
	let mut v517: R<4>;
	let mut v518: R<4>;
	let mut v524: R<4>;
	let mut v525: R<4>;
	let mut v526: R<4>;
	let mut v529: R<4>;
	let mut v534: R<4>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v540: R<4>;
	let mut v542: R<2>;
	let mut v544: R<2>;
	let mut v546: R<2>;
	let mut v549: R<4>;
	let mut v550: R<2>;
	let mut v553: R<4>;
	let mut v556: R<4>;
	let mut v557: R<4>;
	let mut v563: R<4>;
	let mut v566: R<4>;
	let mut v569: R<4>;
	let mut v570: R<4>;
	'b5: {
		v8 = k;
		v13 = 0u32;
		v14 = 0u64;
		v21 = R([vdupq_n_u32(0); 2]);
		v35 = cat_w(a2, R([vdupq_n_u32(0); 2]));
		v38 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v8, a1), 1);
		v39 = add_r(a1, splat(4u32 as u32));
		v42 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v8, v39), 1);
		v43 = cat_w(v42, R([vdupq_n_u32(0); 2]));
		v44 = add_r(a1, splat(24u32 as u32));
		v47 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v8, v44), 1);
		v51 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v42, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
		v55 = cne_r(and_r(ge64(v43, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
		v56 = bic_r(v8, v55);
		v57 = bsl_w(v56, v51, splat64(18446744073709551615u64 as u64));
		v61 = cne_r(and_r(ceq_r(v38, splat(0u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
		v62 = and_r(v8, v61);
		v63 = bic_r(v8, v61);
		v64 = bsl_w(v62, v47, splat64(0u64 as u64));
		v65 = any(&v63);
		if v65 {
			'b6: {
				v67 = add_r(a1, splat(48u32 as u32));
				v70 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v63, v67), 1);
				v72 = v70;
				v73 = (18446744073709551608u64 as u32);
				v74 = and_r(v67, splat(v73 as u32));
				v77 = bsl_r(v63, add_r(v74, mul_r(v72, splat(8u32 as u32))), splat(0u32 as u32));
				v81 = cne_r(and_r(ceq_r(v38, splat(1u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
				v82 = and_r(v63, v81);
				v83 = bic_r(v63, v81);
				v84 = any(&v82);
				if v84 {
					v89 = mul64(v35, v43);
					v91 = lo::<2, 4>(shr64(v89, (6u64 as u32) % 64));
					v93 = and_r((lo::<2, 4>(v89)), splat(63u32 as u32));
					v95 = add_r(v77, R(core::array::from_fn(|r| vshlq_u32(v91.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
					v98 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v82, v95), 1);
					v99 = add_r(v95, splat(8u32 as u32));
					v102 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v82, v99), 1);
					v105 = shrv64(v98, and_r(lo::<2, 4>(cat_w(and_r(v93, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
					v106 = shl64(v102, (1u64 as u32) % 64);
					v114 = bsl_w(v82, add64(v47, and_r(orr_r(v105, shlv64(v106, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v93), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v57)), splat64(0u64 as u64));
					v117 = v114;
					break 'b6;
				} else {
					v117 = splat64(0u64 as u64);
					break 'b6;
				}
			}
			'b11: {
				v118 = any(&v83);
				if v118 {
					'b14: {
						v123 = cne_r(and_r(ceq_r(v38, splat(3u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
						v124 = and_r(v83, v123);
						v125 = bic_r(v83, v123);
						v126 = any(&v124);
						if v126 {
							'b15: {
								v132 = add_r(a1, splat(32u32 as u32));
								v135 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v124, v132), 1);
								v136 = add_r(a1, splat(40u32 as u32));
								v139 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v124, v136), 1);
								v140 = bsl_w(v124, v139, splat64(0u64 as u64));
								v143 = sar64(v135, ((16i64 as i64) as u32) % 64);
								v144 = and_r(v135, splat64(65535u64 as u64));
								v145 = mul64(v35, v143);
								v149 = bsl_w(v124, add64(v145, shr64(mul64(v35, v144), (16u64 as u32) % 64)), splat64(0u64 as u64));
								v151 = and_r(eq64(v43, splat64(0u64 as u64)), splat(1));
								v153 = bsl_w(v124, mul64(v35, v43), splat64(0u64 as u64));
								v155 = cne_r(v151, splat((0i64 as i32) as u32));
								v156 = bic_r(v124, v155);
								v157 = any(&v156);
								if v157 {
									v164 = lo::<2, 4>(shr64(v153, (6u64 as u32) % 64));
									v166 = and_r((lo::<2, 4>(v153)), splat(63u32 as u32));
									v168 = add_r(v77, R(core::array::from_fn(|r| vshlq_u32(v164.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
									v171 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v156, v168), 1);
									v172 = add_r(v168, splat(8u32 as u32));
									v175 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v156, v172), 1);
									v178 = shrv64(v171, and_r(lo::<2, 4>(cat_w(and_r(v166, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
									v179 = shl64(v175, (1u64 as u32) % 64);
									v186 = bsl_w(v156, and_r(orr_r(v178, shlv64(v179, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v166), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v57), splat64(0u64 as u64));
									v189 = v186;
									break 'b15;
								} else {
									v189 = splat64(0u64 as u64);
									break 'b15;
								}
							}
							v193 = bsl_w(v124, add64(add64(add64(v47, v149), v140), v189), splat64(0u64 as u64));
							v160 = v193;
							break 'b14;
						} else {
							v160 = splat64(0u64 as u64);
							break 'b14;
						}
					}
					'b20: {
						v161 = any(&v125);
						if v161 {
							'b23: {
								v198 = cne_r(and_r(ceq_r(v38, splat(2u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
								v199 = and_r(v125, v198);
								v200 = bic_r(v125, v198);
								v201 = any(&v199);
								if v201 {
									'b25: {
										v207 = add_r(a1, splat(12u32 as u32));
										v210 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v199, v207), 1);
										v212 = bsl_w(v199, cat_w(v210, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64));
										v217 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r((lo::<2, 4>(v212)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
										v221 = cne_r(and_r(ge64(v212, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
										v222 = bic_r(v199, v221);
										v224 = bsl_w(v199, bsl_w(v222, v217, splat64(18446744073709551615u64 as u64)), splat64(0u64 as u64));
										v225 = add_r(a1, splat(16u32 as u32));
										v228 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v199, v225), 1);
										v229 = cat_w(v228, R([vdupq_n_u32(0); 2]));
										v230 = add_r(a1, splat(56u32 as u32));
										v233 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v199, v230), 1);
										v235 = v233;
										v236 = and_r(v230, splat(v73 as u32));
										v239 = bsl_r(v199, add_r(v236, mul_r(v235, splat(8u32 as u32))), splat(0u32 as u32));
										v240 = bsl_w(v199, v229, splat64(0u64 as u64));
										if v201 {
											(v246, v247, v248, v249, v250, v251, v252, v253, v254) = (v199, v240, splat64(0u64 as u64), splat64(0u64 as u64), splat(v13 as u32), splat64(v14 as u64), splat64(v14 as u64), splat64(0u64 as u64), v21);
											'l24: loop {
												'b35: {
													v256 = bsl_w(v246, sub64(v247, v248), v249);
													v260 = cne_r(and_r(lt64(splat64(1u64 as u64), v256), splat(1)), splat((0i64 as i32) as u32));
													v261 = and_r(v246, v260);
													v262 = bic_r(v246, v260);
													v263 = any(&v261);
													if v263 {
														v270 = add64(v248, shr64(v256, (1u64 as u32) % 64));
														v271 = mul64(v270, v212);
														v273 = lo::<2, 4>(shr64(v271, (6u64 as u32) % 64));
														v275 = and_r((lo::<2, 4>(v271)), splat(63u32 as u32));
														v277 = bsl_r(v261, R(core::array::from_fn(|r| vshlq_u32(v273.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))), v250);
														v278 = add_r(v239, v277);
														v281 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v261, v278), 1);
														v282 = add_r(v278, splat(8u32 as u32));
														v285 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v261, v282), 1);
														v288 = shrv64(v281, and_r(lo::<2, 4>(cat_w(and_r(v275, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
														v289 = shl64(v285, (1u64 as u32) % 64);
														v299 = cne_r(and_r(ge64(v35, and_r(orr_r(v288, shlv64(v289, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v275), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v224)), splat(1)), splat((0i64 as i32) as u32));
														v300 = and_r(v261, v299);
														v301 = bic_r(v261, v299);
														v303 = bsl_w(v301, v248, bsl_w(v300, v270, v251));
														v305 = bsl_w(v301, v270, bsl_w(v300, v247, v252));
														v306 = bsl_w(v261, v303, v248);
														v307 = bsl_w(v261, v305, v247);
														(v310, v311, v312, v313, v314) = (v306, v307, v277, v303, v305);
														break 'b35;
													} else {
														(v310, v311, v312, v313, v314) = (v248, v247, v250, v251, v252);
														break 'b35;
													}
												}
												v315 = bsl_w(v262, v310, v253);
												v316 = orr_r(v254, v262);
												v317 = bic_r(v246, v316);
												v318 = any(&v317);
												if v318 {
													(v246, v247, v248, v249, v250, v251, v252, v253, v254) = (v317, v311, v310, v256, v312, v313, v314, v315, v316);
													continue 'l24;
												} else {
													v265 = v315;
													break 'b25;
												}
											}
										} else {
											v265 = splat64(0u64 as u64);
											break 'b25;
										}
									}
									if v201 {
										v322 = mul64(v265, v43);
										v324 = lo::<2, 4>(shr64(v322, (6u64 as u32) % 64));
										v326 = and_r((lo::<2, 4>(v322)), splat(63u32 as u32));
										v328 = add_r(v77, R(core::array::from_fn(|r| vshlq_u32(v324.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
										v331 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v199, v328), 1);
										v332 = add_r(v328, splat(8u32 as u32));
										v335 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v199, v332), 1);
										v338 = shrv64(v331, and_r(lo::<2, 4>(cat_w(and_r(v326, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
										v339 = shl64(v335, (1u64 as u32) % 64);
										v347 = bsl_w(v199, add64(v47, and_r(orr_r(v338, shlv64(v339, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v326), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v57)), splat64(0u64 as u64));
										v243 = v347;
										break 'b23;
									} else {
										v243 = splat64(0u64 as u64);
										break 'b23;
									}
								} else {
									v243 = splat64(0u64 as u64);
									break 'b23;
								}
							}
							'b34: {
								v244 = any(&v200);
								if v244 {
									'b36: {
										v353 = cne_r(and_r(ceq_r(v38, splat(5u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
										v354 = and_r(v200, v353);
										v355 = bic_r(v200, v353);
										v356 = any(&v354);
										if v356 {
											v362 = add_r(a1, splat(12u32 as u32));
											v365 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v354, v362), 1);
											v366 = cat_w(v365, R([vdupq_n_u32(0); 2]));
											v370 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v365, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
											v374 = cne_r(and_r(ge64(v366, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
											v375 = bic_r(v354, v374);
											v376 = bsl_w(v375, v370, splat64(18446744073709551615u64 as u64));
											v377 = mul64(v35, v366);
											v379 = lo::<2, 4>(shr64(v377, (6u64 as u32) % 64));
											v381 = and_r((lo::<2, 4>(v377)), splat(63u32 as u32));
											v383 = add_r(v77, R(core::array::from_fn(|r| vshlq_u32(v379.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
											v386 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v354, v383), 1);
											v387 = add_r(v383, splat(8u32 as u32));
											v390 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v354, v387), 1);
											v393 = shrv64(v386, and_r(lo::<2, 4>(cat_w(and_r(v381, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
											v394 = shl64(v390, (1u64 as u32) % 64);
											v400 = and_r(orr_r(v393, shlv64(v394, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v381), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v376);
											v401 = add_r(a1, splat(56u32 as u32));
											v404 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v354, v401), 1);
											v406 = v404;
											v407 = and_r(v401, splat(v73 as u32));
											v409 = add_r(v407, mul_r(v406, splat(8u32 as u32)));
											v410 = mul64(v400, v43);
											v412 = lo::<2, 4>(shr64(v410, (6u64 as u32) % 64));
											v414 = and_r((lo::<2, 4>(v410)), splat(63u32 as u32));
											v416 = add_r(v409, R(core::array::from_fn(|r| vshlq_u32(v412.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
											v419 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v354, v416), 1);
											v420 = add_r(v416, splat(8u32 as u32));
											v423 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v354, v420), 1);
											v426 = shrv64(v419, and_r(lo::<2, 4>(cat_w(and_r(v414, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
											v427 = shl64(v423, (1u64 as u32) % 64);
											v435 = bsl_w(v354, add64(v47, and_r(orr_r(v426, shlv64(v427, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v414), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v57)), splat64(0u64 as u64));
											v438 = v435;
											break 'b36;
										} else {
											v438 = splat64(0u64 as u64);
											break 'b36;
										}
									}
									'b41: {
										v439 = any(&v355);
										if v439 {
											v441 = add_r(a1, splat(12u32 as u32));
											v444 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v355, v441), 1);
											v445 = cat_w(v444, R([vdupq_n_u32(0); 2]));
											v449 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v444, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
											v453 = cne_r(and_r(ge64(v445, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
											v454 = bic_r(v355, v453);
											v455 = bsl_w(v454, v449, splat64(18446744073709551615u64 as u64));
											v456 = add_r(a1, splat(16u32 as u32));
											v459 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v355, v456), 1);
											v460 = cat_w(v459, R([vdupq_n_u32(0); 2]));
											v461 = add_r(a1, splat(56u32 as u32));
											v464 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v355, v461), 1);
											v466 = v464;
											v467 = and_r(v461, splat(v73 as u32));
											v469 = add_r(v467, mul_r(v466, splat(8u32 as u32)));
											v474 = shl64(add64(shr64(add64(mul64(v460, v43), splat64(63u64 as u64)), (6u64 as u32) % 64), splat64(1u64 as u64)), (6u64 as u32) % 64);
											v475 = shr64(v35, (7u64 as u32) % 64);
											v476 = mul64(v475, v43);
											v478 = lo::<2, 4>(shr64(v476, (6u64 as u32) % 64));
											v480 = and_r((lo::<2, 4>(v476)), splat(63u32 as u32));
											v482 = add_r(v469, R(core::array::from_fn(|r| vshlq_u32(v478.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
											v485 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v355, v482), 1);
											v486 = add_r(v482, splat(8u32 as u32));
											v489 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v355, v486), 1);
											v492 = shrv64(v485, and_r(lo::<2, 4>(cat_w(and_r(v480, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
											v493 = shl64(v489, (1u64 as u32) % 64);
											v499 = and_r(orr_r(v492, shlv64(v493, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v480), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v57);
											v501 = add64(v474, mul64(v475, v445));
											v503 = lo::<2, 4>(shr64(v501, (6u64 as u32) % 64));
											v505 = and_r((lo::<2, 4>(v501)), splat(63u32 as u32));
											v507 = add_r(v469, R(core::array::from_fn(|r| vshlq_u32(v503.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
											v510 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v355, v507), 1);
											v511 = add_r(v507, splat(8u32 as u32));
											v514 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v355, v511), 1);
											v517 = shrv64(v510, and_r(lo::<2, 4>(cat_w(and_r(v505, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
											v518 = shl64(v514, (1u64 as u32) % 64);
											v524 = and_r(orr_r(v517, shlv64(v518, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v505), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v455);
											v525 = and_r(v524, splat64(127u64 as u64));
											v526 = shr64(v524, (7u64 as u32) % 64);
											v529 = add64(v526, mul64(and_r(v35, splat64(127u64 as u64)), v525));
											v534 = add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r((lo::<2, 4>(v525)), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64));
											v538 = cne_r(and_r(ge64(v525, splat64(64u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
											v539 = bic_r(v355, v538);
											v540 = bsl_w(v539, v534, splat64(18446744073709551615u64 as u64));
											v542 = lo::<2, 4>(shr64(v529, (6u64 as u32) % 64));
											v544 = and_r((lo::<2, 4>(v529)), splat(63u32 as u32));
											v546 = add_r(v77, R(core::array::from_fn(|r| vshlq_u32(v542.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
											v549 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v355, v546), 1);
											v550 = add_r(v546, splat(8u32 as u32));
											v553 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v355, v550), 1);
											v556 = shrv64(v549, and_r(lo::<2, 4>(cat_w(and_r(v544, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
											v557 = shl64(v553, (1u64 as u32) % 64);
											v563 = and_r(orr_r(v556, shlv64(v557, and_r(lo::<2, 4>(cat_w(and_r(sub_r(splat(63u32 as u32), v544), splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))), v540);
											v566 = bsl_w(v355, add64(add64(v47, v499), v563), v438);
											v569 = v566;
											break 'b41;
										} else {
											v569 = v438;
											break 'b41;
										}
									}
									v570 = bsl_w(v200, v569, v243);
									v359 = v570;
									break 'b34;
								} else {
									v359 = v243;
									break 'b34;
								}
							}
							v360 = bsl_w(v125, v359, v160);
							v204 = v360;
							break 'b20;
						} else {
							v204 = v160;
							break 'b20;
						}
					}
					v205 = bsl_w(v83, v204, v117);
					v129 = v205;
					break 'b11;
				} else {
					v129 = v117;
					break 'b11;
				}
			}
			v130 = bsl_w(v63, v129, v64);
			v87 = v130;
			break 'b5;
		} else {
			v87 = v64;
			break 'b5;
		}
	}
	return v87;
}

/// `src_rank`, called.
pub(super) unsafe fn i8a3d8831ad48ea77(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: u32;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v24: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	v1 = k;
	v7 = 0u32;
	v11 = and_r(a2, splat(((!63u32)) as u32));
	v12 = add_r(v11, splat(64u32 as u32));
	v14 = clt_r(v12, a1);
	v15 = bic_r(v1, v14);
	v16 = bsl_r(v15, a1, v12);
	(v18, v19, v20, v21) = (v1, v11, splat(v7 as u32), v11);
	'l1: loop {
		'b6: {
			v22 = any(&v18);
			if v22 {
				v27 = clt_r(v19, v16);
				v28 = and_r(v18, v27);
				v29 = any(&v28);
				if v29 {
					'b9: {
						v32 = cne_r(v19, a2);
						v33 = v32;
						v34 = and_r(v28, v33);
						v35 = any(&v34);
						if v35 {
							v38 = i0ae7fb8012f98fa3(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v34, a0, v19, a2);
							v39 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v38.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
							v40 = ceq_r(v38, splat((0i64 as i32) as u32));
							v44 = bsl_r(v34, orr_r(v39, and_r(v40, clt_r(v19, a2))), v32);
							v47 = v44;
							break 'b9;
						} else {
							v47 = v32;
							break 'b9;
						}
					}
					v48 = v47;
					v49 = and_r(v28, v48);
					v50 = bic_r(v28, v48);
					v52 = bsl_r(v50, splat(0u32 as u32), bsl_r(v49, splat(1u32 as u32), v20));
					v54 = bsl_r(v28, add_r(v21, v52), v21);
					if v29 {
						v57 = bsl_r(v28, add_r(v19, splat(1u32 as u32)), v19);
						(v18, v19, v20, v21) = (v28, v57, v52, v54);
						continue 'l1;
					} else {
						v24 = v54;
						break 'b6;
					}
				} else {
					v24 = v21;
					break 'b6;
				}
			} else {
				v24 = v21;
				break 'b6;
			}
		}
		return v24;
	}
}

/// `consolidate_enckeys_items`'s chunk of every lane.
pub(super) unsafe fn i8a4bdbf6b9d7e362(cx: Cx) {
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
	ie45b493edbea78ba(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `text_unicode`, called.
pub(super) unsafe fn i8a7ee71bfb84b8a9(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v5: u32;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: u32;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v63: bool;
	let mut v59: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v79: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: u32;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v91: R<2>;
	let mut v113: R<4>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<4>;
	let mut v148: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v157: R<4>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v172: R<4>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v177: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	'b5: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v5 = 0u32;
		v20 = (l64(a0)[first(&v1)] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = (l64(a1)[first(&v1)] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			'b7: {
				v31 = lda_u32(a1, v1);
				v32 = add64(a0, splat64(12u64 as u64));
				v33 = lda_u32(v32, v1);
				v34 = clt_r(v31, v33);
				v35 = v34;
				v36 = and_r(v1, v35);
				v37 = lda_u64(a0, v36);
				v40 = lda_u8(add64(v37, cat_w(v31, R([vdupq_n_u32(0); 2]))), v36);
				v44 = and_r(v34, ceq_r(v40, splat((123i64 as i32) as u32)));
				v45 = and_r(v1, v44);
				v46 = bic_r(v1, v44);
				v47 = any(&v45);
				if v47 {
					v53 = add_r(v31, splat(1u32 as u32));
					(v61, v62) = (v45, v53);
					'l6: loop {
						'b14: {
							v63 = any(&v61);
							if v63 {
								v72 = lda_u32(v32, v61);
								v73 = clt_r(v62, v72);
								v74 = v73;
								v75 = and_r(v61, v74);
								v76 = lda_u64(a0, v75);
								v79 = lda_u8(add64(v76, cat_w(v62, R([vdupq_n_u32(0); 2]))), v75);
								v83 = and_r(v73, cne_r(v79, splat((125i64 as i32) as u32)));
								v84 = and_r(v61, v83);
								v85 = any(&v84);
								if v85 {
									if v85 {
										v91 = bsl_r(v84, add_r(v62, splat(1u32 as u32)), v62);
										(v61, v62) = (v84, v91);
										continue 'l6;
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
						v65 = lda_u32(v32, v45);
						v67 = clt_r(v62, v65);
						v68 = bic_r(v45, v67);
						v70 = bsl_r(v68, v62, add_r(v62, splat(1u32 as u32)));
						(v56, v57, v58) = (v53, v70, v62);
						break 'b7;
					}
				} else {
					(v56, v57, v58) = (splat(v5 as u32), splat(v5 as u32), splat(v5 as u32));
					break 'b7;
				}
			}
			'b15: {
				v59 = any(&v46);
				if v59 {
					v94 = bsl_r(v46, v31, v56);
					v95 = lda_u64(a0, v46);
					v96 = lda_u32(v32, v46);
					v97 = if5d5023b332e41d5(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v46, v95, v31, v96, 4u32);
					v98 = bsl_r(v46, v97, v57);
					v99 = bsl_r(v46, v97, v58);
					v101 = ceq_r(v99, splat(4294967295u32 as u32));
					v102 = and_r(v46, v101);
					(v105, v106, v107, v108, v109) = (v102, v94, v99, v98, 4294967295u32);
					break 'b15;
				} else {
					(v105, v106, v107, v108, v109) = (v4, v56, v58, v57, v5);
					break 'b15;
				}
			}
			v110 = bic_r(v1, v105);
			v111 = any(&v110);
			if v111 {
				v113 = lda_u64(a0, v110);
				v114 = i56949a1cfa04f097(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v110, v113, v106, v107);
				sta_u32(a1, v110, v108);
				v117 = ceq_r(v114, splat(4294967295u32 as u32));
				v118 = and_r(v110, v117);
				v119 = bsl_r(v118, splat(4294967295u32 as u32), splat(v109 as u32));
				v120 = orr_r(v105, v118);
				v121 = bic_r(v110, v120);
				v122 = any(&v121);
				if v122 {
					'b26: {
						v125 = cge_r(v114, splat(55296u32 as u32));
						v127 = and_r(v125, clt_r(v114, splat(56320u32 as u32)));
						v128 = v127;
						v129 = and_r(v121, v128);
						v130 = add_r(v108, splat(1u32 as u32));
						v131 = lda_u32(v32, v129);
						v133 = and_r(v127, clt_r(v130, v131));
						v134 = v133;
						v135 = and_r(v121, v134);
						v136 = lda_u64(a0, v135);
						v139 = lda_u8(add64(v136, cat_w(v108, R([vdupq_n_u32(0); 2]))), v135);
						v142 = and_r(v133, ceq_r(v139, splat((92i64 as i32) as u32)));
						v143 = v142;
						v144 = and_r(v121, v143);
						v145 = lda_u64(a0, v144);
						v148 = lda_u8(add64(v145, cat_w(v130, R([vdupq_n_u32(0); 2]))), v144);
						v152 = and_r(v142, ceq_r(v148, splat((117i64 as i32) as u32)));
						v153 = and_r(v121, v152);
						v154 = any(&v153);
						if v154 {
							'b27: {
								v157 = lda_u64(a0, v153);
								v158 = add_r(v108, splat(2u32 as u32));
								v159 = lda_u32(v32, v153);
								v160 = if5d5023b332e41d5(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v153, v157, v158, v159, 4u32);
								v162 = ceq_r(v160, splat(4294967295u32 as u32));
								v163 = bic_r(v153, v162);
								v164 = any(&v163);
								if v164 {
									v172 = lda_u64(a0, v163);
									v173 = i56949a1cfa04f097(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v163, v172, v158, v160);
									v174 = bsl_r(v163, v173, splat(4294967295u32 as u32));
									v177 = v174;
									break 'b27;
								} else {
									v177 = splat(4294967295u32 as u32);
									break 'b27;
								}
							}
							v178 = cge_r(v177, splat(56320u32 as u32));
							v181 = and_r(v178, clt_r(v177, splat(57344u32 as u32)));
							v182 = and_r(v153, v181);
							v183 = any(&v182);
							if v183 {
								sta_u32(a1, v182, v160);
								v188 = add_r(splat(65536u32 as u32), R(core::array::from_fn(|r| vshlq_u32(sub_r(v114, splat(55296u32 as u32)).0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))))));
								v191 = bsl_r(v182, add_r(v188, sub_r(v177, splat(56320u32 as u32))), v119);
								v192 = orr_r(v120, v182);
								(v167, v168) = (v192, v191);
								break 'b26;
							} else {
								(v167, v168) = (v120, v119);
								break 'b26;
							}
						} else {
							(v167, v168) = (v120, v119);
							break 'b26;
						}
					}
					v169 = bic_r(v121, v167);
					v170 = any(&v169);
					if v170 {
						v195 = clt_r(v114, splat(55296u32 as u32));
						v196 = cge_r(v114, splat(57344u32 as u32));
						v200 = orr_r(v195, and_r(v196, cle_r(v114, splat(1114111u32 as u32))));
						v201 = bic_r(v169, v200);
						v203 = bsl_r(v169, bsl_r(v201, splat(4294967295u32 as u32), v114), v168);
						v51 = v203;
						break 'b5;
					} else {
						v51 = v168;
						break 'b5;
					}
				} else {
					v51 = v119;
					break 'b5;
				}
			} else {
				v51 = splat(v109 as u32);
				break 'b5;
			}
		} else {
			v49 = iae23d0ef2ee058ac(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v20, v24);
			v51 = splat(v49 as u32);
			break 'b5;
		}
	}
	return v51;
}

/// `wave_retract_write_inner`, called.
pub(super) unsafe fn i8adbf9a85284a033(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v8: R<2>;
	let mut v58: i64;
	let mut v61: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v65: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: u32;
	let mut v75: u32;
	let mut v79: u64;
	let mut v82: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v93: R<2>;
	let mut v98: u32;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v122: R<2>;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v154: R<2>;
	let mut v156: R<4>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v182: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v191: R<2>;
	let mut v192: R<4>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<4>;
	let mut v198: bool;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v219: R<4>;
	let mut v221: R<2>;
	let mut v222: R<4>;
	let mut v224: R<4>;
	let mut v226: R<4>;
	let mut v227: R<4>;
	let mut v228: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v200: R<2>;
	let mut v202: R<4>;
	let mut v207: R<4>;
	let mut v208: R<2>;
	let mut v235: R<4>;
	let mut v242: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v249: R<2>;
	let mut v252: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v265: R<4>;
	let mut v266: u64;
	let mut v267: u32;
	let mut v268: u64;
	let mut v269: R<4>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v260: R<2>;
	let mut v281: R<4>;
	let mut v285: u64;
	let mut v289: u32;
	let mut v290: u64;
	let mut v291: R<4>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: bool;
	let mut v307: u32;
	let mut v308: u64;
	let mut v310: u32;
	v8 = k;
	v58 = 0i64;
	v61 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3 as u64)) as *const u32).read_unaligned();
	v65 = (cx.fp as u64 + 7936);
	v66 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v68 = (cx.fp as u64 + 48128);
	{ let f = [(v68 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v66 as u64) as *mut u8, 176); }
	{ let f = [(v66 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v65 as u64) as *mut u8, 176); }
	v71 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v8, a5, a3, a27);
	if ((v71 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v75 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v8, a5, a3, v71);
			v79 = a1.wrapping_add((((v71.wrapping_mul(v61) as u64)).wrapping_mul(4u64)));
			v82 = a2.wrapping_add(((v71.wrapping_mul(v63) as u64)));
			v88 = ((v71.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v89 = a4.wrapping_add(v88);
			v90 = a5.wrapping_add(v88);
			v93 = add_r(splat(a27.wrapping_sub(v75).wrapping_mul(8u32) as u32), a28);
			v98 = (((v89.wrapping_add((((0u32.wrapping_add(v64) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v99 = cge_r(v93, splat(v98 as u32));
			v100 = v99;
			v101 = bic_r(v8, v100);
			v102 = any(&v101);
			if v102 {
				'b8: {
					v105 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v106 = (v105 != 0u32);
					if v106 {
						v121 = splat(if v106 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v119 = bsl_r(v101, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
						v121 = v119;
						break 'b8;
					}
				}
				v122 = bsl_r(v101, v121, v99);
				v109 = v122;
				break 'b7;
			} else {
				v109 = v99;
				break 'b7;
			}
		}
		v110 = v109;
		v111 = and_r(v8, v110);
		v112 = bic_r(v8, v111);
		v113 = any(&v112);
		if v113 {
			v125 = (((v79.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v126 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v112, v65, v125);
			v128 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v129 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v112, v65, v128);
			v131 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v133 = (((v82.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v134 = i98cf9f7e9b24dcd5(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v112, splat64(v126 as u64), splat64(v129 as u64), v93, v131, v133);
			v135 = mul_r(splat(8u32 as u32), v93);
			v138 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v135, splat(3u32 as u32))));
			v141 = ld_u32((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v112, v138), 1);
			v142 = ceq_r(v134, splat(4294967295u32 as u32));
			v145 = orr_r(v142, ceq_r(v141, splat(268435455u32 as u32)));
			v146 = and_r(v112, v145);
			v147 = orr_r(v111, v146);
			v148 = bic_r(v112, v147);
			v149 = any(&v148);
			if v149 {
				v154 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v135, splat(5u32 as u32))));
				v156 = add64(splat64(v129 as u64), cat_w(v154, R([vdupq_n_u32(0); 2])));
				v157 = ld_u32((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v148, v154), 1);
				v160 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v135, splat(0u32 as u32))));
				v163 = ld_u32((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v148, v160), 1);
				v164 = mul_r(splat(8u32 as u32), v163);
				v167 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v164, splat(2u32 as u32))));
				v170 = ld_u32((0u64.wrapping_add((v126 as u64))) as *const u8, ix_on(v148, v167), 1);
				v173 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v135, splat(1u32 as u32))));
				v176 = ld_u32((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v148, v173), 1);
				v179 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v164, splat(1u32 as u32))));
				v182 = ld_u32((0u64.wrapping_add((v126 as u64))) as *const u8, ix_on(v148, v179), 1);
				v184 = ceq_r(v157, splat(6u32 as u32));
				v185 = bic_r(v148, v184);
				v186 = bsl_r(v185, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
				v187 = add_r(splat(2u32 as u32), v134);
				v191 = ld_u32((0u64.wrapping_add((v79 as u64))) as *const u8, ix_on(v148, v187), 4);
				v192 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v148, v65, v191);
				(v195, v196, v197) = (v148, splat(0u32 as u32), splat64(v58 as u64));
				'l13: loop {
					'b18: {
						v198 = any(&v195);
						if v198 {
							v214 = clt_r(v196, v182);
							v215 = and_r(v195, v214);
							v216 = any(&v215);
							if v216 {
								'b23: {
									v219 = fla(cx.fp as u64 + 31232, 176);
									cpy(at((cx.fp as u64 + 31232), iota(0), 176), [(v65 as u64); 8], &v215, 176);
									v221 = i7446bd4664504d3d(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v215, v219, v170, v176);
									v222 = fla(cx.fp as u64 + 37632, 80);
									i72e30d77a38bb98b(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v215, v219, v221);
									v224 = fla(cx.fp as u64 + 49664, 80);
									cpyb((cx.fp as u64 + 37632), (cx.fp as u64 + 49664), &v215, 80);
									v226 = i1b946283b0bb7b3e(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v215, v222, v176, v196);
									v227 = bsl_w(v215, v226, v197);
									v228 = add_r(v196, splat(1u32 as u32));
									v230 = clt_r(v228, v182);
									v231 = and_r(v215, v230);
									v232 = any(&v231);
									if v232 {
										v235 = fla(cx.fp as u64 + 23296, 128);
										sta_u64(add64(v235, mul64(cat_w(v196, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64))), v231, v227);
										break 'b23;
									} else {
										break 'b23;
									}
								}
								v242 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v186.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v245 = and_r(v242, ceq_r(v228, v182));
								v246 = and_r(v215, v245);
								v249 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v135, splat(2u32 as u32))));
								v252 = ld_u32(base_on(&v246, 0u64.wrapping_add((v129 as u64))), ix_on(v246, v249), 1);
								i0fe545df1ea0fa13(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v215, v192, v141, v196, bsl_w(v246, cat_w(sub_r(splat(4294967295u32 as u32), v252), R([vdupq_n_u32(0); 2])), v227));
								v257 = bic_r(v215, v147);
								v258 = any(&v257);
								if v258 {
									v260 = bsl_r(v257, v228, v196);
									(v195, v196, v197) = (v257, v260, v227);
									continue 'l13;
								} else {
									break 'b18;
								}
							} else {
								break 'b18;
							}
						} else {
							break 'b18;
						}
					}
					v200 = v186;
					v202 = lda_u64(add64(v192, splat64(600u64 as u64)), v148);
					v207 = add64(v192, add64(v202, cat_w(mul_r(splat(4u32 as u32), v141), R([vdupq_n_u32(0); 2]))));
					v208 = v200;
					sta_u32(v207, v148, v208);
					ie7379cca1d2a2150(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v148, v192, v141, v208);
					if ((v133 != 4u32)) {
						return ;
					} else {
						if v149 {
							'b30: {
								v265 = fla(cx.fp as u64 + 27392, 48);
								v266 = v79.wrapping_add(40u64);
								v267 = (((v266 as u64)) as *const u32).read_unaligned();
								v268 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v148, v65, v267);
								v269 = fla(cx.fp as u64 + 28928, 48);
								v271 = splat(if ((v129 == v129)) { u32::MAX } else { 0 });
								v272 = bic_r(v148, v271);
								v274 = splat(if ((v268 == v268)) { u32::MAX } else { 0 });
								v275 = bic_r(v148, v274);
								v276 = orr_r(v272, v275);
								v277 = any(&v276);
								if v277 {
									if2c4ecf2a2e3b56c(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v148, v79, splat64(v129 as u64), splat64(v268 as u64), 2u32, v131, v133);
									v281 = fla(cx.fp as u64 + 34304, 48);
									cpyb((cx.fp as u64 + 28928), (cx.fp as u64 + 34304), &v148, 48);
									break 'b30;
								} else {
									i90a7cb392dd1bb7f(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v148, v79, v129, v268, 2u32, v131, v133);
									v285 = (cx.fp as u64 + 34304);
									cpy(at((cx.fp as u64 + 28928), iota(0), 48), [(v285 as u64); 8], &v148, 48);
									break 'b30;
								}
							}
							cpyb((cx.fp as u64 + 27392), (cx.fp as u64 + 28928), &v148, 48);
							v289 = (((v266 as u64)) as *const u32).read_unaligned();
							v290 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v148, v65, v289);
							v291 = fla(cx.fp as u64 + 23296, 128);
							v292 = sub_r(v182, splat(1u32 as u32));
							v293 = R(core::array::from_fn(|r| vshlq_u32(v134.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
							idb3e542f05618e4e(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v148, splat64(v65 as u64), splat64(v126 as u64), v265, splat64(v290 as u64), v134, v291, v292, splat(if true { u32::MAX } else { 0 }), orr_r(v293, add_r(v141, splat(1u32 as u32))));
							v298 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v186.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
							v299 = bic_r(v148, v298);
							{ let i = words2(v154); stj_u32(v148, bsl_r(v299, splat(4u32 as u32), splat(3u32 as u32)), |j| ((0u64.wrapping_add((v129 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v303 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v186.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
							v304 = and_r(v148, v303);
							v305 = any(&v304);
							if v305 {
								v307 = (((v266 as u64)) as *const u32).read_unaligned();
								v308 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v304, v65, v307);
								v310 = (((v129.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
								ic1110106bbbefd4f(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v304, splat64(v308 as u64), splat(v310 as u32), v134, v192, v141);
								return ;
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
	}
}

/// `wv_end_rel`, called.
pub(super) unsafe fn i8adcce25ad4c0949(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v28: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	'b5: {
		v1 = k;
		v11 = (l64(a0)[first(&v1)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = (l64(a1)[first(&v1)] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v1)] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			v28 = lda_u32(add64(a2, splat64(324u64 as u64)), v1);
			v35 = lda_u32(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v28, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
			v36 = i99fc047ee9f0c104(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, v35);
			v38 = ceq_r(v36, splat(0u32 as u32));
			v39 = bic_r(v1, v38);
			v40 = any(&v39);
			if v40 {
				v46 = ie85d0b910bd45236(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v39, a0, v35, splat(a4 as u32));
				v50 = lda_u32(add64(a0, cat_w(add_r(v46, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v39);
				v51 = i64404c7640935b95(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v39, a1, v50);
				v52 = bsl_r(v39, v51, splat(4294967295u32 as u32));
				v44 = v52;
				break 'b5;
			} else {
				v44 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v42 = i040e627893afe532(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v11, v15, v20, a3, a4);
			v44 = v42;
			break 'b5;
		}
	}
	return v44;
}

/// `semi_key`, called.
pub(super) unsafe fn i8b22bd9571ada2bc(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: R<2>, a4: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	'b3: {
		v2 = k;
		v11 = i336eaa43cd32a0dc(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v2, a0, a1, a2, true, a3, a4);
		v12 = v11;
		v13 = and_r(v2, v12);
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v17 = i336eaa43cd32a0dc(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v14, a0, a1, a2, false, a3, a4);
			v18 = v17;
			v19 = bic_r(v14, v18);
			v21 = bsl_r(v14, bsl_r(v19, splat((0i64 as i32) as u32), splat((-1i64 as i32) as u32)), splat((1i64 as i32) as u32));
			v24 = v21;
			break 'b3;
		} else {
			v24 = splat((1i64 as i32) as u32);
			break 'b3;
		}
	}
	return v24;
}

/// `square_map_items_inner`, called.
pub(super) unsafe fn i8b23f5b62d76c83a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v36: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v64: R<4>;
	let mut v66: R<4>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v139: R<4>;
	let mut v142: u32;
	let mut v143: R<4>;
	let mut v145: R<4>;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: u32;
	let mut v155: u32;
	v7 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64 + 7680);
	v50 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64 + 37376);
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v50 as u64) as *mut u8, 176); }
	{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v49 as u64) as *mut u8, 176); }
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v58, 176);
				v66 = ic3b32de089684936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v64);
				v68 = ne64(v66, splat64(0u64 as u64));
				v69 = and_r(v58, v68);
				v70 = any(&v69);
				if v70 {
					sta_u32(v66, v69, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v46)) {
					(v77, v78, v79) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v58, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, v119, v78);
								v122 = bsl_r(v58, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v58, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v58, v109);
							if v111 {
								v138 = a1.wrapping_add((((v77.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v139 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 8], &v110, 176);
								v142 = (((v138.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
								v143 = i74ca4eb9ea632bb2(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v110, v139, splat(v142 as u32));
								v145 = lda_u64(add64(v143, splat64(328u64 as u64)), v110);
								v147 = bsl_r(v110, (lo::<2, 4>(v145)), v79);
								v150 = v147;
								break 'b25;
							} else {
								v150 = v79;
								break 'b25;
							}
						}
						v151 = bsl_r(v133, splat(0u32 as u32), v150);
						v152 = (words2(v151)[first(&v58)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v86, a3, v152);
						if v59 {
							v155 = v77.wrapping_add(1u32);
							if v59 {
								if ((v155 < v46)) {
									(v77, v78, v79) = (v155, v108, v151);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_sort_items`'s chunk of every lane.
pub(super) unsafe fn i8b3223b128e668f9(cx: Cx) {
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
	iea0d157d1ad264b2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_gate_pick_inner`, called.
pub(super) unsafe fn i8b665c0a000499d8(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v82: R<2>;
	let mut v87: u32;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v98: R<2>;
	let mut v110: R<2>;
	let mut v106: u32;
	let mut v108: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v111: R<2>;
	let mut v113: R<4>;
	let mut v115: u32;
	let mut v116: u64;
	let mut v118: u32;
	let mut v120: u32;
	let mut v121: R<4>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v129: R<4>;
	let mut v133: u64;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v146: u32;
	let mut v147: u64;
	let mut v149: R<2>;
	let mut v151: R<2>;
	v7 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (cx.fp as u64 + 7936);
	v55 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v57 = (cx.fp as u64 + 40960);
	{ let f = [(v57 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v55 as u64) as *mut u8, 176); }
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v54 as u64) as *mut u8, 176); }
	v60 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v7, a5, a3, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v64 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v7, a5, a3, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v52) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v82 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(8u32) as u32), a28);
			v87 = (((v78.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v88 = cge_r(v82, splat(v87 as u32));
			v89 = v88;
			v90 = bic_r(v7, v89);
			v91 = any(&v90);
			if v91 {
				'b8: {
					v94 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v95 = (v94 != 0u32);
					if v95 {
						v110 = splat(if v95 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v106 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v108 = bsl_r(v90, splat(if ((v106 != 0u32)) { u32::MAX } else { 0 }), splat(if v95 { u32::MAX } else { 0 }));
						v110 = v108;
						break 'b8;
					}
				}
				v111 = bsl_r(v90, v110, v88);
				v98 = v111;
				break 'b7;
			} else {
				v98 = v88;
				break 'b7;
			}
		}
		v99 = v98;
		v100 = and_r(v7, v99);
		v101 = bic_r(v7, v100);
		v102 = any(&v101);
		if v102 {
			'b13: {
				v113 = fla(cx.fp as u64 + 19968, 48);
				v115 = (((v68.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v116 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v101, v54, v115);
				v118 = (((v71.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v120 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v121 = fla(cx.fp as u64 + 21504, 48);
				v123 = splat(if ((v116 == v116)) { u32::MAX } else { 0 });
				v124 = bic_r(v101, v123);
				v125 = any(&v124);
				if v125 {
					if2c4ecf2a2e3b56c(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v101, v68, splat64(v116 as u64), splat64(0u64 as u64), 2u32, v118, v120);
					v129 = fla(cx.fp as u64 + 27136, 48);
					cpyb((cx.fp as u64 + 21504), (cx.fp as u64 + 27136), &v101, 48);
					break 'b13;
				} else {
					i90a7cb392dd1bb7f(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v101, v68, v116, 0u64, 2u32, v118, v120);
					v133 = (cx.fp as u64 + 27136);
					cpy(at((cx.fp as u64 + 21504), iota(0), 48), [(v133 as u64); 8], &v101, 48);
					break 'b13;
				}
			}
			cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 21504), &v101, 48);
			v137 = if5100fc521565f3a(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v101, v113, v82);
			v139 = ceq_r(v137, R([vdupq_n_u32(0); 2]));
			v140 = and_r(v101, v139);
			v141 = orr_r(v100, v140);
			v142 = bic_r(v101, v141);
			v143 = any(&v142);
			if v143 {
				v146 = (((v68.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v147 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v142, v54, v146);
				v149 = { let b = bits(&v142); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v147.wrapping_add(320u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
				v151 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), v149));
				{ let i = words2(v151); stj_u32(v142, v82, |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `ix_less`, called.
pub(super) unsafe fn i8ba974f6ae92feb3(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u64;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u32;
	let mut v34: u32;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: u64;
	let mut v56: R<4>;
	let mut v58: R<4>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v100: bool;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v143: R<2>;
	let mut v146: R<4>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v153: R<4>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v117: R<4>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: u64;
	let mut v125: R<4>;
	let mut v127: R<4>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v139: R<2>;
	'b5: {
		v0 = k;
		v19 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(256u64) as u64)) as *const u64).read_unaligned();
		v25 = (((a0.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v29 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a0 as u64)) as *const u64).read_unaligned();
		v32 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v35 = bsl_r(v0, { let w0 = words2(a1); let w1 = words2(splat(v19 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v36 = bsl_r(v0, { let w0 = words2(a2); let w1 = words2(splat(v19 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v38 = cne_r(v35, v36);
		v39 = and_r(v0, v38);
		v40 = clt_r(v35, v36);
		v41 = bic_r(v0, v39);
		v42 = any(&v41);
		if v42 {
			'b6: {
				v45 = cge_r(v35, splat(v21 as u32));
				v46 = and_r(v41, v45);
				v47 = any(&v46);
				if v47 {
					v53 = ia6b6c37dc709e7cd(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v46, v23, sub_r(v35, splat(v21 as u32)));
					v54 = a0.wrapping_add(40u64);
					v56 = i336e6c0361c59b0f(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v46, v54, bsl_r(v46, { let w0 = words2(a1); let w1 = words2(splat(v19 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), v53);
					v58 = i336e6c0361c59b0f(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v46, v54, bsl_r(v46, { let w0 = words2(a2); let w1 = words2(splat(v19 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), v53);
					v60 = ne64(v56, v58);
					v61 = bic_r(v46, v60);
					v63 = and_r(lt64s(v56, v58), splat(1));
					v68 = bsl_r(v46, cne_r(bsl_r(v61, and_r(clt_r(a1, a2), splat(1)), v63), R([vdupq_n_u32(0); 2])), v40);
					v69 = orr_r(v39, v46);
					(v72, v73) = (v69, v68);
					break 'b6;
				} else {
					(v72, v73) = (v39, v40);
					break 'b6;
				}
			}
			v74 = bic_r(v41, v72);
			v75 = any(&v74);
			if v75 {
				'b12: {
					v78 = cge_r(v35, splat(v25 as u32));
					v79 = and_r(v74, v78);
					v80 = any(&v79);
					if v80 {
						v84 = add_r(splat(v27 as u32), mul_r(v35, splat(120u32 as u32)));
						v85 = add_r(v84, splat(0u32 as u32));
						v88 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v79, v85), 1);
						(v96, v97, v98, v99) = (v79, splat(0u32 as u32), v73, v72);
						'l11: loop {
							'b19: {
								v100 = any(&v96);
								if v100 {
									v110 = clt_r(v97, v88);
									v111 = and_r(v96, v110);
									v112 = any(&v111);
									if v112 {
										v117 = add64(add64(splat64(v29 as u64), cat_w(v84, R([vdupq_n_u32(0); 2]))), splat64(8u64 as u64));
										v121 = lda_u16(add64(v117, cat_w(mul_r(splat(2u32 as u32), v97), R([vdupq_n_u32(0); 2]))), v111);
										v122 = v121;
										v123 = a0.wrapping_add(40u64);
										v125 = i336e6c0361c59b0f(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v111, v123, bsl_r(v111, { let w0 = words2(a1); let w1 = words2(splat(v19 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), v122);
										v127 = i336e6c0361c59b0f(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v111, v123, bsl_r(v111, { let w0 = words2(a2); let w1 = words2(splat(v19 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), v122);
										v129 = ne64(v125, v127);
										v130 = and_r(v111, v129);
										v132 = bsl_r(v130, lt64s(v125, v127), v98);
										v133 = orr_r(v99, v130);
										v134 = bic_r(v111, v133);
										v135 = any(&v134);
										if v135 {
											v139 = bsl_r(v134, add_r(v97, splat(1u32 as u32)), v97);
											(v96, v97, v98, v99) = (v134, v139, v132, v133);
											continue 'l11;
										} else {
											(v102, v103) = (v133, v132);
											break 'b19;
										}
									} else {
										(v102, v103) = (v99, v98);
										break 'b19;
									}
								} else {
									(v102, v103) = (v99, v98);
									break 'b19;
								}
							}
							v104 = bic_r(v79, v102);
							v106 = bsl_r(v104, clt_r(a1, a2), v103);
							v107 = orr_r(v102, v104);
							(v91, v92) = (v107, v106);
							break 'b12;
						}
					} else {
						(v91, v92) = (v72, v73);
						break 'b12;
					}
				}
				v93 = bic_r(v74, v91);
				v94 = any(&v93);
				if v94 {
					v143 = add_r(splat(v32 as u32), mul_r(splat(8u32 as u32), a1));
					v146 = ld_u64((0u64.wrapping_add((v30 as u64))) as *const u8, ix_on(v93, v143), 1);
					v148 = and_r((lo::<2, 4>(v146)), splat(v34 as u32));
					v150 = add_r(splat(v32 as u32), mul_r(splat(8u32 as u32), a2));
					v153 = ld_u64((0u64.wrapping_add((v30 as u64))) as *const u8, ix_on(v93, v150), 1);
					v155 = and_r((lo::<2, 4>(v153)), splat(v34 as u32));
					v157 = cne_r(v148, v155);
					v158 = and_r(v93, v157);
					v160 = bsl_r(v158, clt_r(v148, v155), v92);
					v161 = orr_r(v91, v158);
					v162 = bic_r(v93, v161);
					v164 = bsl_r(v162, clt_r(a1, a2), v160);
					v50 = v164;
					break 'b5;
				} else {
					v50 = v92;
					break 'b5;
				}
			} else {
				v50 = v73;
				break 'b5;
			}
		} else {
			v50 = v40;
			break 'b5;
		}
	}
	return v50;
}

/// `merge_passes_again_inner`, called.
pub(super) unsafe fn i8bb44ceefda06866(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v5: R<2>;
	let mut v35: R<2>;
	let mut v36: u32;
	let mut v45: u32;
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
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v81: R<2>;
	let mut v83: R<4>;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v88: u64;
	let mut v89: R<4>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v114: u64;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v126: R<4>;
	let mut v129: R<4>;
	let mut v130: u64;
	let mut v131: u64;
	let mut v132: u64;
	let mut v133: u64;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v141: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v151: u64;
	let mut v152: R<4>;
	let mut v153: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v173: R<2>;
	let mut v159: u64;
	let mut v160: u64;
	let mut v161: u64;
	let mut v162: u64;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: u32;
	v5 = k;
	v35 = R([vdupq_n_u32(0); 2]);
	v36 = 0u32;
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7680);
	v52 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v5)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v5, v58);
	v60 = bic_r(v5, v59);
	v61 = any(&v60);
	if v61 {
		(v65, v66, v67, v68) = (v60, splat(0u32 as u32), splat(v36 as u32), splat(v36 as u32));
		'l3: loop {
			'b8: {
				v69 = any(&v65);
				if v69 {
					v73 = clt_r(v66, splat(v45 as u32));
					v74 = and_r(v65, v73);
					v75 = any(&v74);
					if v75 {
						'b13: {
							v81 = mul_r(v66, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
							v83 = mul64(cat_w(v81, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
							v84 = add64(splat64(a4 as u64), v83);
							v85 = add64(splat64(a5 as u64), v83);
							v88 = ((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64);
							v89 = add64(v84, splat64(v88 as u64));
							v90 = ld_u32((0u64.wrapping_add((a4 as u64)).wrapping_add((v88 as u64))) as *const u8, ix_on(v74, v81), 4);
							v91 = ceq_r(v90, splat(0u32 as u32));
							v92 = v91;
							v93 = bic_r(v74, v92);
							v94 = any(&v93);
							if v94 {
								v98 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v93, v81), 4);
								v99 = cne_r(v98, splat(0u32 as u32));
								v100 = v99;
								v101 = bic_r(v93, v100);
								v103 = ld_u32(base_on(&v101, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v101, v81), 4);
								v106 = bsl_r(v93, orr_r(v99, cne_r(v103, splat(0u32 as u32))), v91);
								v109 = v106;
								break 'b13;
							} else {
								v109 = v91;
								break 'b13;
							}
						}
						'b16: {
							v110 = v109;
							v111 = and_r(v74, v110);
							v112 = any(&v111);
							if v112 {
								v114 = (l64(v84)[first(&v111)] as u64);
								i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v114, a3, 0u32);
								v118 = v111;
								break 'b16;
							} else {
								v118 = v35;
								break 'b16;
							}
						}
						'b21: {
							v119 = bic_r(v74, v118);
							v120 = bic_r(v119, v59);
							v121 = any(&v120);
							if v121 {
								'b22: {
									v126 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v66, splat(v48 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
									v129 = add64(splat64(a2 as u64), cat_w(mul_r(v66, splat(v50 as u32)), R([vdupq_n_u32(0); 2])));
									v130 = (l64(v126)[first(&v120)] as u64);
									v131 = (l64(v129)[first(&v120)] as u64);
									v132 = (l64(v84)[first(&v120)] as u64);
									v133 = (l64(v85)[first(&v120)] as u64);
									v134 = i333d13155bb876db(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v120, v51, v130, v131, a3, v132, v133);
									v135 = v134;
									v136 = and_r(v120, v135);
									v137 = bic_r(v120, v135);
									v139 = bsl_r(v137, splat(0u32 as u32), bsl_r(v136, splat(1u32 as u32), v67));
									{ let i = words2(v81); stj_u32(v120, v139, |j| ((0u64.wrapping_add((a4 as u64)).wrapping_add((v88 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v141 = any(&v136);
									if v141 {
										v151 = ((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64);
										v152 = add64(v84, splat64(v151 as u64));
										v153 = ld_u32((0u64.wrapping_add((a4 as u64)).wrapping_add((v151 as u64))) as *const u8, ix_on(v136, v81), 4);
										{ let i = words2(v81); stj_u32(v136, add_r(v153, splat(1u32 as u32)), |j| ((0u64.wrapping_add((a4 as u64)).wrapping_add((v151 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b22;
									} else {
										break 'b22;
									}
								}
								'b27: {
									if v141 {
										v159 = (l64(v126)[first(&v136)] as u64);
										v160 = (l64(v129)[first(&v136)] as u64);
										v161 = (l64(v84)[first(&v136)] as u64);
										v162 = (l64(v85)[first(&v136)] as u64);
										v163 = i26bb319732f151ee(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v136, v51, v159, v160, a3, v161, v162);
										v164 = bsl_r(v136, v163, v68);
										v167 = v164;
										break 'b27;
									} else {
										v167 = v68;
										break 'b27;
									}
								}
								v168 = bsl_r(v137, splat(0u32 as u32), v167);
								v169 = (words2(v168)[first(&v120)] as u32);
								i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v120, v132, a3, v169);
								(v144, v145) = (v139, v168);
								break 'b21;
							} else {
								(v144, v145) = (v67, v68);
								break 'b21;
							}
						}
						v146 = bic_r(v74, v59);
						v147 = any(&v146);
						if v147 {
							v173 = bsl_r(v146, add_r(v66, splat(1u32 as u32)), v66);
							(v65, v66, v67, v68) = (v146, v173, v144, v145);
							continue 'l3;
						} else {
							break 'b8;
						}
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			if v61 {
				i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			} else {
				return ;
			}
		}
	} else {
		return ;
	}
}


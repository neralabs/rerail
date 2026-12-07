//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `state_layers`, called.
pub(super) unsafe extern "C" fn idc86c9d767f45dfa(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v1: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v16: R<2>;
	let mut v27: R<2>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: u64;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: u64;
	let mut v40: u64;
	let mut v44: u64;
	let mut v45: u64;
	let mut v56: R<2>;
	v1 = k;
	(v11, v12, v13) = (v1, splat(a1 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v14 = any(&v11);
			if v14 {
				v18 = cne_r(v12, splat(4294967295u32 as u32));
				v21 = and_r(v18, clt_r(v13, splat(65u32 as u32)));
				v22 = and_r(v11, v21);
				v23 = any(&v22);
				if v23 {
					'b9: {
						v27 = bsl_r(v22, add_r(v13, splat(1u32 as u32)), v13);
						v30 = add64(a2, mul64(cat_w(v13, R([vdupq_n_u32(0); 2])), splat64(80u64 as u64)));
						v31 = fla((fp as u64).wrapping_add(6656), 80);
						v32 = (l64(a0)[first(&v22) & 7] as u64);
						v34 = eq64(a0, splat64(v32 as u64));
						v35 = bic_r(v22, v34);
						v36 = any(&v35);
						if v36 {
							v39 = (fp as u64).wrapping_add(6656);
							v40 = (fp as u64).wrapping_add(18432);
							i6098d306b71ec322(cx, fp.wrapping_add(9728), v22[0], v22[1], a0[0], a0[1], a0[2], a0[3], v12[0], v12[1], v39.wrapping_sub(v40));
							break 'b9;
						} else {
							v44 = (fp as u64).wrapping_add(6656);
							v45 = (fp as u64).wrapping_add(18432);
							i0cbfdec812daf0ed(cx, fp.wrapping_add(9728), v22[0], v22[1], v32, v12[0], v12[1], v44.wrapping_sub(v45));
							break 'b9;
						}
					}
					cpy(l64(v30), at((fp as u64).wrapping_add(6656), iota(0), 80), &v22, 80);
					if v23 {
						v56 = lda_u32(add64(add64(a2, mul64(cat_w(sub_r(v27, splat(1u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(80u64 as u64))), splat64(52u64 as u64)), v22);
						(v11, v12, v13) = (v22, v56, v27);
						continue 'l1;
					} else {
						v16 = v27;
						break 'b6;
					}
				} else {
					v16 = v13;
					break 'b6;
				}
			} else {
				v16 = v13;
				break 'b6;
			}
		}
		return v16;
	}
}

/// `enc_pick`, called.
pub(super) unsafe extern "C" fn idc971186a84c3b67(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64) {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v13: bool;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: i64;
	let mut v23: u64;
	let mut v24: u64;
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
	let mut v43: u64;
	let mut v44: u64;
	let mut v45: u64;
	let mut v48: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v53: u64;
	let mut v56: u64;
	let mut v61: u64;
	let mut v62: u64;
	let mut v63: u32;
	let mut v65: u64;
	let mut v66: u64;
	let mut v67: u32;
	let mut v69: u64;
	let mut v70: u32;
	let mut v75: u64;
	let mut v76: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v86: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u32;
	let mut v94: u64;
	let mut v95: u64;
	let mut v96: u32;
	let mut v98: u64;
	let mut v99: u64;
	let mut v100: u32;
	let mut v102: u64;
	let mut v103: u64;
	let mut v105: u64;
	let mut v106: u64;
	let mut v108: u64;
	let mut v109: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v116: u64;
	let mut v117: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u32;
	let mut v126: u64;
	let mut v127: u64;
	let mut v128: i64;
	let mut v130: u64;
	let mut v131: u64;
	let mut v132: i64;
	let mut v134: u64;
	let mut v135: u64;
	let mut v136: i64;
	let mut v138: u64;
	let mut v139: u64;
	let mut v141: u64;
	let mut v142: u64;
	let mut v147: u64;
	let mut v148: u64;
	let mut v149: u32;
	let mut v151: u64;
	let mut v152: u64;
	let mut v154: u64;
	let mut v155: u64;
	v1 = k;
	v10 = (fp as u64).wrapping_add(0);
	core::ptr::copy((a0 as u64) as *const u8, (v10 as u64) as *mut u8, 248);
	v12 = (fp as u64).wrapping_add(88);
	v13 = ((((v12 as u64)) as *const u8).read_unaligned() != 0);
	if v13 {
		v15 = v10.wrapping_add(96u64);
		v16 = (fp as u64).wrapping_add(12800);
		v17 = a1.wrapping_add(v16);
		core::ptr::copy((v15 as u64) as *const u8, (v17 as u64) as *mut u8, 64);
		return ;
	} else {
		'b5: {
			v20 = (fp as u64).wrapping_add(84);
			v21 = (((v20 as u64)) as *const u32).read_unaligned();
			v22 = (((v10 as u64)) as *const i64).read_unaligned();
			v23 = (fp as u64).wrapping_add(7936);
			v24 = (fp as u64).wrapping_add(17408);
			ie8ae46afbc9a9e18(cx, fp.wrapping_add(14848), v1[0], v1[1], v21, v22, v23.wrapping_sub(v24));
			v27 = (fp as u64).wrapping_add(200);
			v28 = (((v27 as u64)) as *const u64).read_unaligned();
			v29 = (fp as u64).wrapping_add(208);
			v30 = (((v29 as u64)) as *const u64).read_unaligned();
			v31 = v28.wrapping_add(v30);
			v32 = (fp as u64).wrapping_add(216);
			v33 = (((v32 as u64)) as *const u64).read_unaligned();
			v34 = (fp as u64).wrapping_add(224);
			v35 = (((v34 as u64)) as *const u64).read_unaligned();
			v36 = v33.wrapping_add(v35);
			v37 = (fp as u64).wrapping_add(192);
			v38 = (((v37 as u64)) as *const u64).read_unaligned();
			if ((v31 < v38)) {
				v43 = v31;
				break 'b5;
			} else {
				v43 = v38;
				break 'b5;
			}
		}
		'b8: {
			v44 = (fp as u64).wrapping_add(232);
			v45 = (((v44 as u64)) as *const u64).read_unaligned();
			if ((v45 < v43)) {
				v48 = (((v44 as u64)) as *const u64).read_unaligned();
				v51 = v48;
				break 'b8;
			} else {
				v51 = v43;
				break 'b8;
			}
		}
		'b13: {
			v52 = (fp as u64).wrapping_add(240);
			v53 = (((v52 as u64)) as *const u64).read_unaligned();
			if ((v53 == v36)) {
				v56 = (((v52 as u64)) as *const u64).read_unaligned();
				if ((v56 < v51)) {
					(((v23 as u64)) as *mut u32).write_unaligned(4u32);
					v61 = (fp as u64).wrapping_add(7940);
					v62 = (fp as u64).wrapping_add(168);
					v63 = (((v62 as u64)) as *const u32).read_unaligned();
					(((v61 as u64)) as *mut u32).write_unaligned(v63);
					v65 = (fp as u64).wrapping_add(7944);
					v66 = (fp as u64).wrapping_add(172);
					v67 = (((v66 as u64)) as *const u32).read_unaligned();
					(((v65 as u64)) as *mut u32).write_unaligned(v67);
					v69 = (fp as u64).wrapping_add(7948);
					v70 = (((v20 as u64)) as *const u32).read_unaligned();
					(((v69 as u64)) as *mut u32).write_unaligned(v70.wrapping_add(128u32).wrapping_sub(1u32).wrapping_shr(7u32 as u32));
					v75 = (fp as u64).wrapping_add(7984);
					v76 = (((v32 as u64)) as *const u64).read_unaligned();
					(((v75 as u64)) as *mut u64).write_unaligned(v76);
					v78 = (fp as u64).wrapping_add(7992);
					v79 = (((v34 as u64)) as *const u64).read_unaligned();
					(((v78 as u64)) as *mut u64).write_unaligned(v79);
					v81 = (fp as u64).wrapping_add(12800);
					v82 = a1.wrapping_add(v81);
					core::ptr::copy((v23 as u64) as *const u8, (v82 as u64) as *mut u8, 64);
					return ;
				} else {
					break 'b13;
				}
			} else {
				break 'b13;
			}
		}
		v86 = (((v52 as u64)) as *const u64).read_unaligned();
		if ((v86 == v31)) {
			(((v23 as u64)) as *mut u32).write_unaligned(2u32);
			v90 = (fp as u64).wrapping_add(7940);
			v91 = (fp as u64).wrapping_add(160);
			v92 = (((v91 as u64)) as *const u32).read_unaligned();
			(((v90 as u64)) as *mut u32).write_unaligned(v92);
			v94 = (fp as u64).wrapping_add(7944);
			v95 = (fp as u64).wrapping_add(164);
			v96 = (((v95 as u64)) as *const u32).read_unaligned();
			(((v94 as u64)) as *mut u32).write_unaligned(v96);
			v98 = (fp as u64).wrapping_add(7948);
			v99 = (fp as u64).wrapping_add(80);
			v100 = (((v99 as u64)) as *const u32).read_unaligned();
			(((v98 as u64)) as *mut u32).write_unaligned(v100);
			v102 = (fp as u64).wrapping_add(7984);
			v103 = (((v27 as u64)) as *const u64).read_unaligned();
			(((v102 as u64)) as *mut u64).write_unaligned(v103);
			v105 = (fp as u64).wrapping_add(7992);
			v106 = (((v29 as u64)) as *const u64).read_unaligned();
			(((v105 as u64)) as *mut u64).write_unaligned(v106);
			v108 = (fp as u64).wrapping_add(12800);
			v109 = a1.wrapping_add(v108);
			core::ptr::copy((v23 as u64) as *const u8, (v109 as u64) as *mut u8, 64);
			return ;
		} else {
			'b20: {
				v112 = (((v52 as u64)) as *const u64).read_unaligned();
				v113 = (((v44 as u64)) as *const u64).read_unaligned();
				if ((v112 == v113)) {
					v116 = (((v44 as u64)) as *const u64).read_unaligned();
					v117 = (((v37 as u64)) as *const u64).read_unaligned();
					if ((v116 < v117)) {
						(((v23 as u64)) as *mut u32).write_unaligned(3u32);
						v122 = (fp as u64).wrapping_add(7940);
						v123 = (fp as u64).wrapping_add(176);
						v124 = (((v123 as u64)) as *const u32).read_unaligned();
						(((v122 as u64)) as *mut u32).write_unaligned(v124);
						v126 = (fp as u64).wrapping_add(7960);
						v127 = (fp as u64).wrapping_add(24);
						v128 = (((v127 as u64)) as *const i64).read_unaligned();
						(((v126 as u64)) as *mut i64).write_unaligned(v128);
						v130 = (fp as u64).wrapping_add(7968);
						v131 = (fp as u64).wrapping_add(32);
						v132 = (((v131 as u64)) as *const i64).read_unaligned();
						(((v130 as u64)) as *mut i64).write_unaligned(v132);
						v134 = (fp as u64).wrapping_add(7976);
						v135 = (fp as u64).wrapping_add(184);
						v136 = (((v135 as u64)) as *const i64).read_unaligned();
						(((v134 as u64)) as *mut i64).write_unaligned(v136);
						v138 = (fp as u64).wrapping_add(7984);
						v139 = (((v44 as u64)) as *const u64).read_unaligned();
						(((v138 as u64)) as *mut u64).write_unaligned(v139);
						v141 = (fp as u64).wrapping_add(12800);
						v142 = a1.wrapping_add(v141);
						core::ptr::copy((v23 as u64) as *const u8, (v142 as u64) as *mut u8, 64);
						return ;
					} else {
						break 'b20;
					}
				} else {
					break 'b20;
				}
			}
			(((v23 as u64)) as *mut u32).write_unaligned(1u32);
			v147 = (fp as u64).wrapping_add(7940);
			v148 = (fp as u64).wrapping_add(160);
			v149 = (((v148 as u64)) as *const u32).read_unaligned();
			(((v147 as u64)) as *mut u32).write_unaligned(v149);
			v151 = (fp as u64).wrapping_add(7984);
			v152 = (((v37 as u64)) as *const u64).read_unaligned();
			(((v151 as u64)) as *mut u64).write_unaligned(v152);
			v154 = (fp as u64).wrapping_add(12800);
			v155 = a1.wrapping_add(v154);
			core::ptr::copy((v23 as u64) as *const u8, (v155 as u64) as *mut u8, 64);
			return ;
		}
	}
}

/// `sk_label_grow`, called.
pub(super) unsafe extern "C" fn idc9c8c7917124dfa(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64) {
	let k = R([k_0, k_1]);
	let mut v4: R<2>;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v35: bool;
	let mut v37: u32;
	let mut v47: u32;
	let mut v39: u32;
	let mut v48: u64;
	let mut v51: u64;
	let mut v55: i64;
	let mut v56: u64;
	let mut v57: u64;
	let mut v58: u32;
	let mut v60: u32;
	let mut v63: u64;
	let mut v69: u64;
	let mut v73: bool;
	let mut v91: u32;
	let mut v75: u32;
	let mut v92: u64;
	let mut v95: u64;
	let mut v100: bool;
	let mut v106: u32;
	let mut v114: u32;
	let mut v83: u32;
	let mut v115: u64;
	let mut v116: u32;
	let mut v120: u32;
	let mut v121: u64;
	let mut v126: u32;
	let mut v130: i64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v141: u32;
	let mut v146: u64;
	let mut v154: u32;
	let mut v155: u64;
	let mut v158: u64;
	let mut v161: u64;
	let mut v164: u64;
	let mut v151: bool;
	let mut v168: u32;
	v4 = k;
	v21 = a0.wrapping_add(48u64);
	v22 = (((v21 as u64)) as *const u64).read_unaligned();
	v23 = (v22 as u32);
	v24 = a0.wrapping_add(56u64);
	v25 = (((v24 as u64)) as *const u64).read_unaligned();
	if ((2u32.wrapping_mul((((v25 as u32)).wrapping_add(1u32))) <= v23)) {
		return ;
	} else {
		if ((v23 >= 2048u32)) {
			return ;
		} else {
			'b8: {
				v35 = (0u32 < v23);
				if v35 {
					v37 = 0u32;
					'l7: loop {
						v47 = 0u32;
						'l9: loop {
							'b18: {
								v48 = a0.wrapping_add(18768u64);
								v51 = v48.wrapping_add((((v37 as u64)).wrapping_mul(16u64)));
								v55 = (((v51.wrapping_add((((v47 as u64)).wrapping_mul(8u64))) as u64)) as *const i64).read_unaligned();
								v56 = (v55 as u64);
								v57 = a0.wrapping_add(51536u64);
								v58 = 4u32.wrapping_mul(v37);
								v60 = v58.wrapping_add(2u32.wrapping_mul(v47));
								v63 = v57.wrapping_add((((v60 as u64)).wrapping_mul(4u64)));
								(((v63 as u64)) as *mut u32).write_unaligned(((v56 as u32)));
								v69 = v57.wrapping_add((((v60.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
								(((v69 as u64)) as *mut u32).write_unaligned(((v56.wrapping_shr(32u64 as u32) as u32)));
								v73 = any(&v4);
								if v73 {
									v75 = v47.wrapping_add(1u32);
									if v73 {
										if ((v75 < 2u32)) {
											v47 = v75;
											continue 'l9;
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
							if v73 {
								v83 = v37.wrapping_add(1u32);
								if v73 {
									if ((v83 < v23)) {
										v37 = v83;
										continue 'l7;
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
					}
				} else {
					break 'b8;
				}
			}
			'b15: {
				v39 = 2u32.wrapping_mul(v23);
				(((v21 as u64)) as *mut u64).write_unaligned(((v39 as u64)));
				if ((0u32 < v39)) {
					v91 = 0u32;
					'l14: loop {
						v92 = a0.wrapping_add(18768u64);
						v95 = v92.wrapping_add((((v91 as u64)).wrapping_mul(16u64)));
						(((v95.wrapping_add(0u64) as u64)) as *mut i64).write_unaligned((-1i64 as i64));
						(((v95.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
						v100 = any(&v4);
						if v100 {
							v106 = v91.wrapping_add(1u32);
							if v100 {
								if ((v106 < v39)) {
									v91 = v106;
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
			(((v24 as u64)) as *mut u64).write_unaligned(0u64);
			if v35 {
				v114 = 0u32;
				'l29: loop {
					'b38: {
						v115 = a0.wrapping_add(51536u64);
						v116 = 4u32.wrapping_mul(v114);
						v120 = (((v115.wrapping_add((((v116 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v121 = (v120 as u64);
						v126 = (((v115.wrapping_add((((v116.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v130 = (((v121 | (((v126 as u64)).wrapping_shl(32u64 as u32)))) as i64);
						v135 = (((v115.wrapping_add((((v116.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v136 = (v135 as u64);
						v141 = (((v115.wrapping_add((((v116.wrapping_add(3u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v146 = (((((v136 | (((v141 as u64)).wrapping_shl(32u64 as u32)))) as i64)) as u64);
						if ((v130 == (-1i64 as i64))) {
							break 'b38;
						} else {
							v154 = i981e926d5dbd5f7d(cx, fp.wrapping_add(2048), v4[0], v4[1], a0, v130);
							v155 = a0.wrapping_add(18768u64);
							v158 = v155.wrapping_add((((v154 as u64)).wrapping_mul(16u64)));
							(((v158.wrapping_add(0u64) as u64)) as *mut i64).write_unaligned(v130);
							v161 = v158.wrapping_add(8u64);
							(((v161 as u64)) as *mut i64).write_unaligned(((v146 as i64)));
							v164 = (((v24 as u64)) as *const u64).read_unaligned();
							(((v24 as u64)) as *mut u64).write_unaligned(v164.wrapping_add(1u64));
							break 'b38;
						}
					}
					v151 = any(&v4);
					if v151 {
						v168 = v114.wrapping_add(1u32);
						if v151 {
							if ((v168 < v23)) {
								v114 = v168;
								continue 'l29;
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

/// `wave_map_scan_items`'s chunk of every lane.
pub(super) unsafe fn idccdb54cb5d99d98(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	ic8a05329ae7fd798(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `wave_retract_scan_items`'s chunk of every lane.
pub(super) unsafe fn idce0d729b588d98f(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i4cce368fbfc263bb(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `wv_cell`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn idcee165a434d275b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: i64, a3: u32, a4: u32, a5: u32) -> i64 {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v35: i64;
	let mut v38: u64;
	let mut v45: u32;
	let mut v48: u32;
	let mut v49: i64;
	let mut v54: u32;
	let mut v60: u32;
	let mut v61: i64;
	let mut v64: bool;
	let mut v69: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u32;
	let mut v74: i64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u32;
	let mut v86: i64;
	let mut v89: bool;
	let mut v98: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v102: u32;
	let mut v109: u32;
	let mut v119: u32;
	let mut v128: u32;
	let mut v129: i64;
	let mut v112: i64;
	let mut v114: i64;
	let mut v137: u64;
	let mut v138: u64;
	let mut v139: u64;
	let mut v140: u64;
	let mut v141: u32;
	let mut v149: u32;
	let mut v160: u64;
	let mut v165: u32;
	let mut v166: i64;
	let mut v152: i64;
	let mut v154: i64;
	let mut v174: u64;
	let mut v176: bool;
	let mut v179: i64;
	let mut v181: i64;
	let mut v184: u64;
	let mut v191: u32;
	let mut v192: i64;
	'b3: {
		v2 = k;
		if ((a5 == 0u32)) {
			v35 = a2;
			break 'b3;
		} else {
			if ((a3 == 6u32)) {
				'b10: {
					v38 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
					if ((a5 == 1u32)) {
						v45 = 320u32;
						break 'b10;
					} else {
						v45 = 324u32;
						break 'b10;
					}
				}
				v48 = (((v38.wrapping_add(((v45 as u64))) as u64)) as *const u32).read_unaligned();
				v49 = (v48 as i64);
				v35 = v49;
				break 'b3;
			} else {
				'b13: {
					if ((a3 <= 1u32)) {
						if ((a5 == 2u32)) {
							v54 = i615f7ac37c6a6c2e(cx, fp.wrapping_add(3584), v2[0], v2[1], a1, a4);
							v60 = (((a0.wrapping_add(((576u32.wrapping_add(4u32.wrapping_mul(((v54 & 65535u32)))) as u64))) as u64)) as *const u32).read_unaligned();
							v61 = (v60 as i64);
							v35 = v61;
							break 'b3;
						} else {
							break 'b13;
						}
					} else {
						break 'b13;
					}
				}
				'b18: {
					v64 = (a3 == 0u32);
					if v64 {
						if ((a5 == 3u32)) {
							v69 = a1.wrapping_add(8u64);
							v70 = (((v69 as u64)) as *const u64).read_unaligned();
							v71 = a1.wrapping_add(40u64);
							v72 = (((v69 as u64)) as *const u64).read_unaligned();
							v73 = ia0de7d2cbb56467d(cx, fp.wrapping_add(2560), v2[0], v2[1], v70, v71, v72, a4);
							v74 = (v73 as i64);
							v35 = v74;
							break 'b3;
						} else {
							break 'b18;
						}
					} else {
						break 'b18;
					}
				}
				'b23: {
					if v64 {
						if ((a5 == 4u32)) {
							v81 = a1.wrapping_add(8u64);
							v82 = (((v81 as u64)) as *const u64).read_unaligned();
							v83 = a1.wrapping_add(40u64);
							v84 = (((v81 as u64)) as *const u64).read_unaligned();
							v85 = i146193d2606d761b(cx, fp.wrapping_add(2560), v2[0], v2[1], v82, v83, v84, a4);
							v86 = (v85 as i64);
							v35 = v86;
							break 'b3;
						} else {
							break 'b23;
						}
					} else {
						break 'b23;
					}
				}
				'b31: {
					'b26: {
						v89 = (a3 == 2u32);
						if v89 {
							break 'b26;
						} else {
							if ((a3 == 3u32)) {
								break 'b26;
							} else {
								break 'b31;
							}
						}
					}
					if ((a5 == 1u32)) {
						'b36: {
							v98 = a1.wrapping_add(8u64);
							v99 = (((v98 as u64)) as *const u64).read_unaligned();
							v100 = a1.wrapping_add(40u64);
							v101 = (((v98 as u64)) as *const u64).read_unaligned();
							v102 = i78778ea15d7f7b80(cx, fp.wrapping_add(4096), v2[0], v2[1], v99, v100, v101, a4);
							if ((v102 == 4294967295u32)) {
								v109 = 4294967295u32;
								break 'b36;
							} else {
								v109 = v102;
								break 'b36;
							}
						}
						if ((v109 == 4294967295u32)) {
							v112 = ((-1i64 as i32) as i64);
							v35 = v112;
							break 'b3;
						} else {
							v114 = (v109 as i64);
							v35 = v114;
							break 'b3;
						}
					} else {
						break 'b31;
					}
				}
				'b39: {
					if v89 {
						if ((a5 == 2u32)) {
							v119 = i615f7ac37c6a6c2e(cx, fp.wrapping_add(3584), v2[0], v2[1], a1, a4);
							v128 = (((a0.wrapping_add(((576u32.wrapping_add(4u32.wrapping_mul(111u32.wrapping_add((((v119 & ((!2147483648u32)))).wrapping_shr(16u32 as u32))))) as u64))) as u64)) as *const u32).read_unaligned();
							v129 = (v128 as i64);
							v35 = v129;
							break 'b3;
						} else {
							break 'b39;
						}
					} else {
						break 'b39;
					}
				}
				'b46: {
					if ((a3 == 3u32)) {
						if ((a5 == 3u32)) {
							'b51: {
								v137 = a1.wrapping_add(8u64);
								v138 = (((v137 as u64)) as *const u64).read_unaligned();
								v139 = a1.wrapping_add(40u64);
								v140 = (((v137 as u64)) as *const u64).read_unaligned();
								v141 = i78778ea15d7f7b80(cx, fp.wrapping_add(4096), v2[0], v2[1], v138, v139, v140, a4);
								if ((v141 == 4294967295u32)) {
									v149 = 4294967295u32;
									break 'b51;
								} else {
									v149 = v141;
									break 'b51;
								}
							}
							if ((v149 == 4294967295u32)) {
								v152 = ((-1i64 as i32) as i64);
								v35 = v152;
								break 'b3;
							} else {
								v154 = ie5d039dce6a8473b(cx, fp.wrapping_add(2560), v2[0], v2[1], a1, v149, a4);
								v35 = v154;
								break 'b3;
							}
						} else {
							break 'b46;
						}
					} else {
						break 'b46;
					}
				}
				'b54: {
					if ((a3 == 4u32)) {
						if ((a5 == 2u32)) {
							v160 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
							v165 = (((v160.wrapping_add(((328u32.wrapping_add(8u32.wrapping_mul(a4)) as u64))) as u64)) as *const u32).read_unaligned();
							v166 = (v165 as i64);
							v35 = v166;
							break 'b3;
						} else {
							break 'b54;
						}
					} else {
						break 'b54;
					}
				}
				'b61: {
					if ((a3 == 5u32)) {
						if ((a5 == 2u32)) {
							v174 = (fp as u64).wrapping_add(1536);
							(((v174 as u64)) as *mut i64).write_unaligned((0i64 as i64));
							v176 = i55256756e300c0fd(cx, fp.wrapping_add(2560), v2[0], v2[1], a1, a4, v174);
							if v176 {
								v181 = (((v174 as u64)) as *const i64).read_unaligned();
								v35 = v181;
								break 'b3;
							} else {
								v184 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
								v191 = (((v184.wrapping_add((((((328u32.wrapping_add(8u32.wrapping_mul(a4)) as u64)).wrapping_add(4u64)) as u64))) as u64)) as *const u32).read_unaligned();
								v192 = (v191 as i64);
								v35 = v192;
								break 'b3;
							}
						} else {
							break 'b61;
						}
					} else {
						break 'b61;
					}
				}
				v179 = (a4 as i64);
				v35 = v179;
				break 'b3;
			}
		}
	}
	return v35;
}

/// `reach`, called.
pub(super) unsafe extern "C" fn idd8b07a493d32587(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v3: R<2>;
	let mut v15: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	'b3: {
		v3 = k;
		v15 = (((a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v18 = ge64(splat64(((v15 as u64)) as u64), a2);
		v19 = and_r(v3, v18);
		v20 = bic_r(v3, v19);
		v21 = any(&v20);
		if v21 {
			v26 = a0.wrapping_add((((30u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
			v28 = lt64(splat64(4294967295u64 as u64), a2);
			v29 = bic_r(v20, v28);
			{ let b = bits(&v20); let xs = words2(bsl_r(v29, (lo::<2, 4>(a2)), splat(4294967295u32 as u32))); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v26 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
			(((a0.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
			v35 = bsl_r(v20, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
			v38 = v35;
			break 'b3;
		} else {
			v38 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v38;
}

/// `order_seal`'s chunk of every lane.
pub(super) unsafe fn iddb9930c78b3932a(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i8724518ca607a245(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `po_kf`, called.
pub(super) unsafe extern "C" fn ide0e79e1b323c3d0(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64) {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v24: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v48: u32;
	let mut v46: u32;
	let mut v54: u32;
	let mut v52: u32;
	let mut v60: u32;
	let mut v58: u32;
	let mut v66: u32;
	let mut v64: u32;
	let mut v72: u32;
	let mut v70: u32;
	let mut v78: u32;
	let mut v76: u32;
	let mut v84: u32;
	let mut v82: u32;
	let mut v90: u32;
	let mut v88: u32;
	let mut v96: u32;
	let mut v94: u32;
	let mut v97: R<4>;
	let mut v98: R<4>;
	let mut v99: R<4>;
	'b3: {
		v0 = k;
		v24 = (((a1 as u64)) as *const u64).read_unaligned();
		v26 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v32 = (((a1.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v34 = (((a1.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v36 = (((a1.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v38 = (((a1.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v40 = (((a1.wrapping_add(64u64) as u64)) as *const u64).read_unaligned();
		v41 = (fp as u64).wrapping_add(8448);
		core::ptr::copy((a0 as u64) as *const u8, (v41 as u64) as *mut u8, 176);
		if ((v24 == 18446744073709551615u64)) {
			v48 = 4294967295u32;
			break 'b3;
		} else {
			v46 = (v24 as u32);
			v48 = v46;
			break 'b3;
		}
	}
	'b6: {
		if ((v26 == 18446744073709551615u64)) {
			v54 = 4294967295u32;
			break 'b6;
		} else {
			v52 = (v26 as u32);
			v54 = v52;
			break 'b6;
		}
	}
	'b9: {
		if ((v28 == 18446744073709551615u64)) {
			v60 = 4294967295u32;
			break 'b9;
		} else {
			v58 = (v28 as u32);
			v60 = v58;
			break 'b9;
		}
	}
	'b12: {
		if ((v30 == 18446744073709551615u64)) {
			v66 = 4294967295u32;
			break 'b12;
		} else {
			v64 = (v30 as u32);
			v66 = v64;
			break 'b12;
		}
	}
	'b15: {
		if ((v32 == 18446744073709551615u64)) {
			v72 = 4294967295u32;
			break 'b15;
		} else {
			v70 = (v32 as u32);
			v72 = v70;
			break 'b15;
		}
	}
	'b18: {
		if ((v34 == 18446744073709551615u64)) {
			v78 = 4294967295u32;
			break 'b18;
		} else {
			v76 = (v34 as u32);
			v78 = v76;
			break 'b18;
		}
	}
	'b21: {
		if ((v36 == 18446744073709551615u64)) {
			v84 = 4294967295u32;
			break 'b21;
		} else {
			v82 = (v36 as u32);
			v84 = v82;
			break 'b21;
		}
	}
	'b24: {
		if ((v38 == 18446744073709551615u64)) {
			v90 = 4294967295u32;
			break 'b24;
		} else {
			v88 = (v38 as u32);
			v90 = v88;
			break 'b24;
		}
	}
	'b27: {
		if ((v40 == 18446744073709551615u64)) {
			v96 = 4294967295u32;
			break 'b27;
		} else {
			v94 = (v40 as u32);
			v96 = v94;
			break 'b27;
		}
	}
	v97 = fla((fp as u64).wrapping_add(15360), 216);
	v98 = add64(splat64(a2 as u64), v97);
	v99 = add64(v98, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(0u64), iota(0), 216), [(v41.wrapping_add(0u64) as u64); 8], &v0, 176);
	stj_u32(v0, splat(v48 as u32), |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(176u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v54 as u32), |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(180u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v60 as u32), |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(184u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v66 as u32), |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(188u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v72 as u32), |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(192u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v78 as u32), |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(196u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v84 as u32), |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(200u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v90 as u32), |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(204u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	stj_u32(v0, splat(v96 as u32), |j| (((fp as u64).wrapping_add(15360).wrapping_add((a2 as u64)).wrapping_add(208u64)).wrapping_add(j as u64 * 216)) as *mut u8);
	return ;
}

/// `po_key_order`, called.
pub(super) unsafe extern "C" fn ide25f6e30bb81073(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v14: R<2>;
	let mut v16: R<4>;
	let mut v20: R<2>;
	let mut v24: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v30: bool;
	let mut v32: u32;
	v1 = k;
	v12 = 0u32;
	'l1: loop {
		v14 = add_r(add_r(a1, splat(24u32 as u32)), splat(v12 as u32));
		v16 = add64(splat64(a0 as u64), cat_w(v14, R([vdupq_n_u32(0); 2])));
		{ let i = words2(v14); stj_u8(v1, splat(((v12 as u8)) as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v20 = add_r(add_r(a1, splat(88u32 as u32)), splat(v12 as u32));
		{ let i = words2(v20); stj_u8(v1, splat(0u8 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v24 = add_r(a1, splat(152u32 as u32));
		v25 = 4u32.wrapping_mul(v12);
		v26 = add_r(v24, splat(v25 as u32));
		{ let i = words2(v26); stj_u32(v1, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v30 = any(&v1);
		if v30 {
			v32 = v12.wrapping_add(1u32);
			if v30 {
				if ((v32 < 64u32)) {
					v12 = v32;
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

/// `merge_encruns_inner`, called.
pub(super) unsafe extern "C" fn ide28b15a35273f0e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v6: R<2>;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v53: R<4>;
	let mut v54: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v77: u32;
	let mut v78: bool;
	let mut v85: bool;
	let mut v82: u32;
	let mut v83: bool;
	let mut v90: R<2>;
	let mut v95: u32;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v102: R<4>;
	let mut v103: u64;
	let mut v104: u64;
	let mut v108: R<2>;
	let mut v109: u64;
	let mut v110: u32;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v116: u32;
	let mut v117: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v124: R<4>;
	let mut v126: R<2>;
	let mut v127: u64;
	let mut v128: u64;
	let mut v131: R<4>;
	let mut v132: R<4>;
	let mut v133: u64;
	let mut v134: u64;
	v6 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7936);
	v50 = (fp as u64).wrapping_add(73728);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(56832), v6[0], v6[1], v49.wrapping_sub(v50));
	v53 = fla((fp as u64).wrapping_add(7936), 176);
	v54 = (l64(v53)[first(&v6) & 7] as u64);
	core::ptr::copy((v54 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = i21caf6f2fed31640(cx, fp.wrapping_add(56832), v6[0], v6[1], a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v60 = i7ae4700ab417ae6a(cx, fp.wrapping_add(56832), v6[0], v6[1], v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v47) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v77 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v78 = (v77 != 0u32);
			if v78 {
				v85 = v78;
				break 'b5;
			} else {
				v82 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v83 = (v82 != 0u32);
				v85 = v83;
				break 'b5;
			}
		}
		if v85 {
			return ;
		} else {
			v90 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(8u32) as u32), a28);
			v95 = (((v74.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v90, splat(v95 as u32));
			v98 = and_r(v6, v97);
			v99 = bic_r(v6, v98);
			v100 = any(&v99);
			if v100 {
				v102 = fla((fp as u64).wrapping_add(19968), 216);
				v103 = (fp as u64).wrapping_add(19968);
				v104 = (fp as u64).wrapping_add(76800);
				i5eb1e57870d622e9(cx, fp.wrapping_add(56832), v99[0], v99[1], v49, v64, v67, false, v103.wrapping_sub(v104));
				v108 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v109 = v64.wrapping_add(4u64);
				v110 = (((v109 as u64)) as *const u32).read_unaligned();
				v111 = ifb64803d849ff25c(cx, fp.wrapping_add(56832), v99[0], v99[1], v49, v110);
				v112 = (fp as u64).wrapping_add(33792);
				v113 = (fp as u64).wrapping_add(59904);
				i7489e3539928ab5c(cx, fp.wrapping_add(56832), v99[0], v99[1], v111, v108[0], v108[1], v112.wrapping_sub(v113));
				v116 = (((v109 as u64)) as *const u32).read_unaligned();
				v117 = ifb64803d849ff25c(cx, fp.wrapping_add(56832), v99[0], v99[1], v49, v116);
				v119 = (((v64.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v120 = ifb64803d849ff25c(cx, fp.wrapping_add(56832), v99[0], v99[1], v49, v119);
				v121 = fla((fp as u64).wrapping_add(33792), 64);
				v122 = fla((fp as u64).wrapping_add(56832), 64);
				cpyb((fp as u64).wrapping_add(56832), (fp as u64).wrapping_add(33792), &v99, 64);
				v124 = ld_u64(((fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
				v126 = lda_u32_o(add64(v124, splat64(4u64 as u64)), v99);
				v127 = (fp as u64).wrapping_add(38144);
				v128 = (fp as u64).wrapping_add(70656);
				{ let c0: R<4> = splat64(v120 as u64); if90de104be2fec94(cx, fp.wrapping_add(56832), v99[0], v99[1], c0[0], c0[1], c0[2], c0[3], v102[0], v102[1], v102[2], v102[3], v126[0], v126[1], v127.wrapping_sub(v128)) };
				v131 = fla((fp as u64).wrapping_add(38144), 104);
				v132 = fla((fp as u64).wrapping_add(44800), 360);
				v133 = (fp as u64).wrapping_add(44800);
				v134 = (fp as u64).wrapping_add(89088);
				{ let c0: R<4> = splat64(v117 as u64); id3055f5aec733f41(cx, fp.wrapping_add(56832), v99[0], v99[1], v102[0], v102[1], v102[2], v102[3], v121[0], v121[1], v121[2], v121[3], c0[0], c0[1], c0[2], c0[3], v131[0], v131[1], v131[2], v131[3], v133.wrapping_sub(v134)) };
				i418eca249a922ca1(cx, fp.wrapping_add(56832), v99[0], v99[1], v132[0], v132[1], v132[2], v132[3], v90[0], v90[1]);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `probe_price`, called.
pub(super) unsafe extern "C" fn ide4cfc90ecf76476(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v3: R<2>;
	let mut v17: i32;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v30: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<4>;
	let mut v39: u64;
	let mut v40: u64;
	let mut v44: R<4>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v73: R<4>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v95: R<4>;
	v3 = k;
	v17 = 0i32;
	v18 = 0u64;
	v19 = 0u32;
	v20 = false;
	(v22, v23, v24, v25, v26, v27, v28, v29) = (v3, a1, splat64(v18 as u64), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(if v20 { u32::MAX } else { 0 }), splat64(0u64 as u64));
	'l1: loop {
		v30 = any(&v22);
		if v30 {
			v33 = cne_r(v23, splat(4294967295u32 as u32));
			v34 = and_r(v22, v33);
			v35 = any(&v34);
			if v35 {
				'b8: {
					v38 = fla((fp as u64).wrapping_add(6912), 80);
					v39 = (fp as u64).wrapping_add(6912);
					v40 = (fp as u64).wrapping_add(22016);
					i0cbfdec812daf0ed(cx, fp.wrapping_add(13312), v34[0], v34[1], a0, v23[0], v23[1], v39.wrapping_sub(v40));
					v44 = ld_u64(((fp as u64).wrapping_add(6912).wrapping_add(0u64)) as *const u8, iota(0), 80);
					v46 = ld_u32(((fp as u64).wrapping_add(6912).wrapping_add(44u64)) as *const u8, iota(0), 80);
					v48 = ld_u32(((fp as u64).wrapping_add(6912).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v50 = ld_u32(((fp as u64).wrapping_add(6912).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v52 = cne_r(ld_u8(((fp as u64).wrapping_add(6912).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
					v53 = bsl_w(v34, v44, v24);
					v54 = bsl_r(v34, v46, v25);
					v55 = bsl_r(v34, v48, v26);
					v56 = bsl_r(v34, v50, v27);
					v57 = bsl_r(v34, v52, v28);
					v59 = and_r((lo::<2, 4>(a2)), splat(15u32 as u32));
					v60 = v57;
					v61 = and_r(v34, v60);
					v62 = bic_r(v34, v60);
					v63 = any(&v61);
					if v63 {
						v66 = cgt_r(a3, splat(0u32 as u32));
						v67 = v66;
						v68 = and_r(v61, v67);
						v73 = lda_u64(add64(v53, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), v59)), R([vdupq_n_u32(0); 2]))), v68);
						v76 = and_r(and_r(v66, ne64(v73, splat64(0u64 as u64))), splat(1));
						v79 = v76;
						break 'b8;
					} else {
						v79 = splat(v17 as u32);
						break 'b8;
					}
				}
				'b11: {
					v80 = any(&v62);
					if v80 {
						v82 = i3e1ca849acc2cbab(cx, fp.wrapping_add(13312), v62[0], v62[1], v38[0], v38[1], v38[2], v38[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1]);
						v84 = bsl_r(v62, and_r(v82, splat(1)), v79);
						v87 = v84;
						break 'b11;
					} else {
						v87 = v79;
						break 'b11;
					}
				}
				v89 = cne_r(v87, R([vdupq_n_u32(0); 2]));
				v90 = bic_r(v34, v89);
				v95 = bsl_w(v34, add64(v29, bsl_w(v90, cat_w(sub_r(v55, v54), R([vdupq_n_u32(0); 2])), splat64(1u64 as u64))), v29);
				(v22, v23, v24, v25, v26, v27, v28, v29) = (v34, v56, v53, v54, v55, v56, v57, v95);
				continue 'l1;
			} else {
				return v29;
			}
		} else {
			return v29;
		}
	}
}

/// `rr_child`, called.
pub(super) unsafe extern "C" fn ide585a7fc58fd899(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u32;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v27: R<2>;
	let mut v28: u32;
	let mut v21: u32;
	let mut v29: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: u32;
	'b4: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v11 = a0.wrapping_add(8u64);
		v12 = (((v11 as u64)) as *const u64).read_unaligned();
		v13 = a0.wrapping_add(40u64);
		v14 = (((v11 as u64)) as *const u64).read_unaligned();
		v15 = ieffd8820d6e0c1cb(cx, fp.wrapping_add(2560), v0[0], v0[1], v12, v13, v14, a1);
		if ((v15 != 4294967295u32)) {
			(v18, v19, v20) = (v15, v4, v10);
			'l3: loop {
				'b7: {
					v21 = i615f7ac37c6a6c2e(cx, fp.wrapping_add(2560), v0[0], v0[1], a0, v18);
					if (((((v21 & ((!2147483648u32)))).wrapping_shr(16u32 as u32)) == a2)) {
						v34 = orr_r(v19, v0);
						(v37, v38) = (v34, v18);
						break 'b7;
					} else {
						(v37, v38) = (v19, v20);
						break 'b7;
					}
				}
				v39 = bic_r(v0, v37);
				v40 = any(&v39);
				if v40 {
					v42 = i542c22d9a60b4784(cx, fp.wrapping_add(1536), v39[0], v39[1], a0, a1, v18);
					if v40 {
						if ((v42 != 4294967295u32)) {
							(v18, v19, v20) = (v42, v37, v38);
							continue 'l3;
						} else {
							(v27, v28) = (v37, v38);
							break 'b4;
						}
					} else {
						(v27, v28) = (v37, v38);
						break 'b4;
					}
				} else {
					(v27, v28) = (v37, v38);
					break 'b4;
				}
			}
		} else {
			(v27, v28) = (v4, v10);
			break 'b4;
		}
	}
	v29 = bic_r(v0, v27);
	return (if any(&v29) { 4294967295u32 } else { v28 });
}

/// `atoms_place`, called.
pub(super) unsafe extern "C" fn ide66375f73fed603(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u64) {
	let k = R([k_0, k_1]);
	let mut v3: R<2>;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v20: i32;
	let mut v23: i32;
	let mut v26: u32;
	let mut v30: u32;
	let mut v32: u32;
	let mut v37: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v42: u32;
	let mut v43: bool;
	let mut v47: u32;
	let mut v50: u64;
	let mut v55: u64;
	let mut v65: u32;
	'b4: {
		v3 = k;
		v15 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a0 as u64)) as *const u64).read_unaligned();
		v17 = v15.wrapping_add(80u32);
		v20 = (((v17 & ((!7u32)))) as i32);
		v23 = (((v16.wrapping_add(((v17 as u64))) as u64)) as *const i32).read_unaligned();
		v26 = (v20.wrapping_add(v23.wrapping_mul((8i64 as i32))) as u32);
		v30 = (((v16.wrapping_add(((v15.wrapping_add(48u32) as u64))) as u64)) as *const u32).read_unaligned();
		v32 = (((a2 as u32)) & v30);
		v37 = (((v16.wrapping_add(((v26.wrapping_add(8u32.wrapping_mul(v32)) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v37 != 0u32)) {
			v40 = v32;
			'l3: loop {
				v42 = (v40.wrapping_add(1u32) & v30);
				v43 = any(&v3);
				if v43 {
					v65 = (((v16.wrapping_add(((v26.wrapping_add(8u32.wrapping_mul(v42)) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v65 != 0u32)) {
						v40 = v42;
						continue 'l3;
					} else {
						v45 = v42;
						break 'b4;
					}
				} else {
					v45 = v42;
					break 'b4;
				}
			}
		} else {
			v45 = v32;
			break 'b4;
		}
	}
	v47 = v26.wrapping_add(8u32.wrapping_mul(v45));
	v50 = v16.wrapping_add(((v47.wrapping_add(4u32) as u64)));
	(((v50 as u64)) as *mut u32).write_unaligned(((a2.wrapping_shr(32u64 as u32) as u32)));
	v55 = v16.wrapping_add(((v47 as u64)));
	(((v55 as u64)) as *mut u32).write_unaligned(a1.wrapping_add(1u32));
	return ;
}

/// `rx_backreference`, called.
pub(super) unsafe extern "C" fn ide925ea46130e4a5(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let mut v0: R<2>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v15: R<4>;
	let mut v16: R<2>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v32: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v46: R<2>;
	let mut v52: R<4>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v61: R<2>;
	let mut v74: R<2>;
	v0 = k;
	v12 = fla((fp as u64).wrapping_add(768), 64);
	v13 = fla((fp as u64).wrapping_add(8448), 40);
	cpy(at((fp as u64).wrapping_add(8448), iota(0), 40), l64(a0), &v0, 24);
	v15 = add64(a0, splat64(8u64 as u64));
	v16 = lda_u32(v15, v0);
	v17 = fla((fp as u64).wrapping_add(9728), 40);
	v18 = add64(v17, splat64(0u64 as u64));
	v19 = add64(v13, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(9728).wrapping_add(0u64), iota(0), 40), at((fp as u64).wrapping_add(8448).wrapping_add(0u64), iota(0), 40), &v0, 24);
	v21 = add64(v17, splat64(24u64 as u64));
	stj_u32(v0, v16, |j| (((fp as u64).wrapping_add(9728).wrapping_add(24u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	v23 = add64(v17, splat64(28u64 as u64));
	stj_u32(v0, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9728).wrapping_add(28u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	v25 = add64(v17, splat64(32u64 as u64));
	stj_u32(v0, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9728).wrapping_add(32u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	v27 = add64(v17, splat64(36u64 as u64));
	stj_u32(v0, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9728).wrapping_add(36u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	v29 = fla((fp as u64).wrapping_add(2816), 4);
	cpy(at((fp as u64).wrapping_add(768), iota(0), 64), at((fp as u64).wrapping_add(9728), iota(0), 40), &v0, 40);
	v32 = fla((fp as u64).wrapping_add(808), 64);
	stj_u32(v0, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(808)).wrapping_add(j as u64 * 64)) as *mut u8);
	v34 = fla((fp as u64).wrapping_add(812), 64);
	stj_u32(v0, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(812)).wrapping_add(j as u64 * 64)) as *mut u8);
	v36 = fla((fp as u64).wrapping_add(816), 64);
	stj_u32(v0, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(816)).wrapping_add(j as u64 * 64)) as *mut u8);
	v38 = fla((fp as u64).wrapping_add(820), 64);
	stj_u32(v0, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(820)).wrapping_add(j as u64 * 64)) as *mut u8);
	v40 = fla((fp as u64).wrapping_add(828), 64);
	stj_u32(v0, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(828)).wrapping_add(j as u64 * 64)) as *mut u8);
	v42 = fla((fp as u64).wrapping_add(824), 64);
	stj_u32(v0, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(824)).wrapping_add(j as u64 * 64)) as *mut u8);
	v44 = fla((fp as u64).wrapping_add(4096), 40);
	cpy(at((fp as u64).wrapping_add(8448), iota(0), 40), l64(a0), &v0, 24);
	v46 = lda_u32(v15, v0);
	cpy(at((fp as u64).wrapping_add(9728).wrapping_add(0u64), iota(0), 40), at((fp as u64).wrapping_add(8448).wrapping_add(0u64), iota(0), 40), &v0, 24);
	stj_u32(v0, v46, |j| (((fp as u64).wrapping_add(9728).wrapping_add(24u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	stj_u32(v0, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9728).wrapping_add(28u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	stj_u32(v0, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9728).wrapping_add(32u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	stj_u32(v0, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9728).wrapping_add(36u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	v52 = fla((fp as u64).wrapping_add(5376), 4);
	cpyb((fp as u64).wrapping_add(4096), (fp as u64).wrapping_add(9728), &v0, 40);
	v55 = i31262fc0abbd0d09(cx, fp.wrapping_add(7680), v0[0], v0[1], v44[0], v44[1], v44[2], v44[3]);
	(v57, v58) = (v0, v55);
	'l1: loop {
		'b6: {
			v59 = any(&v57);
			if v59 {
				v65 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgeq_s32(vreinterpretq_s32_u32(v58.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
				v66 = and_r(v57, v65);
				v67 = any(&v66);
				if v67 {
					i32c8987b725f09d1(cx, fp.wrapping_add(7680), v66[0], v66[1], v12[0], v12[1], v12[2], v12[3], v58[0], v58[1], a0[0], a0[1], a0[2], a0[3]);
					if v67 {
						v74 = i31262fc0abbd0d09(cx, fp.wrapping_add(7680), v66[0], v66[1], v44[0], v44[1], v44[2], v44[3]);
						(v57, v58) = (v66, v74);
						continue 'l1;
					} else {
						break 'b6;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v61 = ld_u32(((fp as u64).wrapping_add(824)) as *const u8, iota(0), 64);
		return cne_r(v61, splat(0u32 as u32));
	}
}

/// `layer_of`, called.
pub(super) unsafe extern "C" fn idf112c784c19d048(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u64) {
	let k = R([k_0, k_1]);
	let mut v16: R<2>;
	let mut v38: u64;
	let mut v39: u64;
	let mut v41: u32;
	let mut v45: u32;
	let mut v46: bool;
	let mut v49: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v61: u32;
	let mut v63: u32;
	let mut v64: bool;
	let mut v67: u32;
	let mut v68: bool;
	let mut v71: bool;
	let mut v124: u64;
	let mut v125: bool;
	let mut v128: bool;
	let mut v74: u32;
	let mut v77: u32;
	let mut v131: u64;
	let mut v133: u64;
	let mut v136: u64;
	let mut v78: u32;
	let mut v80: u32;
	let mut v82: u32;
	let mut v137: u32;
	let mut v139: u32;
	let mut v87: u32;
	let mut v144: u32;
	let mut v147: u32;
	let mut v88: u32;
	let mut v89: u64;
	let mut v90: u32;
	let mut v92: u32;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v148: u64;
	let mut v149: u32;
	let mut v151: u32;
	let mut v152: u64;
	let mut v153: u64;
	let mut v154: u64;
	v16 = k;
	v38 = ifb64803d849ff25c(cx, fp.wrapping_add(11264), v16[0], v16[1], a0, a1);
	v39 = i8de33ad058794304(cx, fp.wrapping_add(11264), v16[0], v16[1], a0);
	v41 = (((v38.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
	if ((v41 == 810440018u32)) {
		'b7: {
			v45 = (((v38.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v46 = (v45 == 809911634u32);
			if v46 {
				v67 = (((v38.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
				v68 = (v67 > 0u32);
				v71 = v68;
				break 'b7;
			} else {
				v71 = v46;
				break 'b7;
			}
		}
		'b13: {
			if v71 {
				v74 = (((v38.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
				v77 = v74;
				break 'b13;
			} else {
				v77 = 4294967295u32;
				break 'b13;
			}
		}
		'b19: {
			v78 = i326870e36746ae94(cx, fp.wrapping_add(11264), v16[0], v16[1], a0, v77);
			v80 = (((v38.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v82 = (((v38.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v80 < v82)) {
				v87 = v80;
				break 'b19;
			} else {
				v87 = v82;
				break 'b19;
			}
		}
		v88 = v78.wrapping_add(v87);
		v89 = v38.wrapping_add(344u64);
		v90 = (((v89 as u64)) as *const u32).read_unaligned();
		v92 = (((v38.wrapping_add(348u64) as u64)) as *const u32).read_unaligned();
		v93 = v89.wrapping_add(48u64);
		v94 = (fp as u64).wrapping_add(8704);
		v95 = a2.wrapping_add(v94);
		(((v95.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v38);
		(((v95.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(v38);
		(((v95.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(v38);
		(((v95.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(v93);
		(((v95.wrapping_add(32u64) as u64)) as *mut u64).write_unaligned(0u64);
		(((v95.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(0u32);
		(((v95.wrapping_add(44u64) as u64)) as *mut u32).write_unaligned(v78);
		(((v95.wrapping_add(48u64) as u64)) as *mut u32).write_unaligned(v88);
		(((v95.wrapping_add(52u64) as u64)) as *mut u32).write_unaligned(v77);
		(((v95.wrapping_add(56u64) as u64)) as *mut u32).write_unaligned(v90);
		(((v95.wrapping_add(60u64) as u64)) as *mut u32).write_unaligned(v92);
		(((v95.wrapping_add(64u64) as u64)) as *mut u8).write_unaligned((true as u8));
		(((v95.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(v39);
		return ;
	} else {
		'b8: {
			v49 = (((v38.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
			v51 = v38.wrapping_add(((v49 as u64)));
			v53 = (((v38.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
			v55 = v38.wrapping_add(((v53 as u64)));
			v57 = (((v38.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
			v59 = v38.wrapping_add(((v57 as u64)));
			v61 = (((v51.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v63 = (((v38.wrapping_add(444u64) as u64)) as *const u32).read_unaligned();
			v64 = (v63 != 0u32);
			if v64 {
				v124 = (((v38.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
				v125 = (v124 != 0u64);
				v128 = v125;
				break 'b8;
			} else {
				v128 = v64;
				break 'b8;
			}
		}
		'b14: {
			if v128 {
				v131 = (((v38.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
				v133 = v38.wrapping_add(((v131 as u64)));
				v136 = v133;
				break 'b14;
			} else {
				v136 = 0u64;
				break 'b14;
			}
		}
		'b20: {
			v137 = i00cb61208b9ae335(cx, fp.wrapping_add(11264), v16[0], v16[1], v38);
			v139 = (((v51.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			if ((((v139 & 64u32)) != 0u32)) {
				v144 = (((v51.wrapping_add(208u64) as u64)) as *const u32).read_unaligned();
				v147 = v144;
				break 'b20;
			} else {
				v147 = 4294967295u32;
				break 'b20;
			}
		}
		v148 = v38.wrapping_add(432u64);
		v149 = (((v148 as u64)) as *const u32).read_unaligned();
		v151 = (((v38.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
		v152 = v148.wrapping_add(48u64);
		v153 = (fp as u64).wrapping_add(8704);
		v154 = a2.wrapping_add(v153);
		(((v154.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v51);
		(((v154.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(v55);
		(((v154.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(v59);
		(((v154.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(v152);
		(((v154.wrapping_add(32u64) as u64)) as *mut u64).write_unaligned(v136);
		(((v154.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(v63);
		(((v154.wrapping_add(44u64) as u64)) as *mut u32).write_unaligned(v61);
		(((v154.wrapping_add(48u64) as u64)) as *mut u32).write_unaligned(v137);
		(((v154.wrapping_add(52u64) as u64)) as *mut u32).write_unaligned(v147);
		(((v154.wrapping_add(56u64) as u64)) as *mut u32).write_unaligned(v149);
		(((v154.wrapping_add(60u64) as u64)) as *mut u32).write_unaligned(v151);
		(((v154.wrapping_add(64u64) as u64)) as *mut u8).write_unaligned((false as u8));
		(((v154.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(v39);
		return ;
	}
}

/// `house_hash_items_n`, called.
pub(super) unsafe extern "C" fn idf14b81db9d47c26(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<2>;
	let mut v8: u32;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u32;
	let mut v16: u32;
	let mut v21: u32;
	'b3: {
		v3 = k;
		v8 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v9 = ifb64803d849ff25c(cx, fp.wrapping_add(14848), v3[0], v3[1], a0, v8);
		v10 = (((a2 as u64)) as *const u64).read_unaligned();
		v12 = v9.wrapping_add(((v10 as u64)));
		v14 = (((v12.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
		v16 = (((v12.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		if ((v14 < v16)) {
			v21 = v14;
			break 'b3;
		} else {
			v21 = v16;
			break 'b3;
		}
	}
	return v21;
}

/// `phase_gone`, called.
pub(super) unsafe extern "C" fn idf394c6c47d67e9d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v2: R<2>;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: u64;
	let mut v43: u64;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<4>;
	let mut v68: R<2>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	v2 = k;
	v16 = lda_u64(a1, v2);
	v17 = lda_u64(a1, v2);
	v19 = lda_u32(add64(a1, splat64(16u64 as u64)), v2);
	v21 = lda_u32(add64(a1, splat64(20u64 as u64)), v2);
	v23 = lda_u32_o(add64(v17, splat64(28u64 as u64)), v2);
	v25 = cne_r(v23, splat(0u32 as u32));
	v26 = bic_r(v2, v25);
	v27 = bsl_r(v26, v19, v21);
	v32 = lda_u32_o(add64(v16, cat_w(add_r(v27, mul_r(splat(4u32 as u32), a3)), R([vdupq_n_u32(0); 2]))), v2);
	v33 = lda_u64(a1, v2);
	v35 = lda_u32(add64(a1, splat64(24u64 as u64)), v2);
	v36 = mul_r(splat(4u32 as u32), v32);
	v40 = lda_u32_o(add64(v33, cat_w(add_r(v35, v36), R([vdupq_n_u32(0); 2]))), v2);
	v41 = fla((fp as u64).wrapping_add(10496), 24);
	v42 = (fp as u64).wrapping_add(10496);
	v43 = (fp as u64).wrapping_add(15360);
	i7b7dfa0700a99024(cx, fp.wrapping_add(12288), v2[0], v2[1], a1[0], a1[1], a1[2], a1[3], v40[0], v40[1], v42.wrapping_sub(v43));
	v47 = ld_u32(((fp as u64).wrapping_add(10496).wrapping_add(0u64)) as *const u8, iota(0), 24);
	v49 = ld_u32(((fp as u64).wrapping_add(10496).wrapping_add(16u64)) as *const u8, iota(0), 24);
	v51 = ld_u32(((fp as u64).wrapping_add(10496).wrapping_add(20u64)) as *const u8, iota(0), 24);
	v52 = sub_r(a3, v47);
	v54 = cge_r(v52, v49);
	v55 = and_r(v2, v54);
	v56 = bic_r(v2, v55);
	v57 = any(&v56);
	if v57 {
		v59 = add64(a2, splat64(352u64 as u64));
		v60 = lda_u64(v59, v56);
		v61 = lo::<2, 4>(v60);
		v62 = add_r(v51, v52);
		v63 = i6a319b35ec85ac1a(cx, fp.wrapping_add(12288), v56[0], v56[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v47[0], v47[1]);
		v64 = add_r(v61, splat(40u32 as u32));
		v66 = idc420d2073e9f552(cx, fp.wrapping_add(14336), v56[0], v56[1], a2[0], a2[1], a2[2], a2[3], v64[0], v64[1], v62[0], v62[1], 0u32, v63[0], v63[1], v63[2], v63[3]);
		v67 = lda_u64(v59, v56);
		v68 = lo::<2, 4>(v67);
		v69 = lda_u64(a1, v56);
		v71 = lda_u32(add64(a1, splat64(44u64 as u64)), v56);
		v75 = lda_u32_o(add64(v69, cat_w(add_r(v71, v36), R([vdupq_n_u32(0); 2]))), v56);
		v76 = add_r(v68, splat(40u32 as u32));
		v78 = { let c0: R<4> = cat_w(v75, R([vdupq_n_u32(0); 2])); idc420d2073e9f552(cx, fp.wrapping_add(14336), v56[0], v56[1], a2[0], a2[1], a2[2], a2[3], v76[0], v76[1], v62[0], v62[1], 1u32, c0[0], c0[1], c0[2], c0[3]) };
		return ;
	} else {
		return ;
	}
}

/// `room_of_room_of_inner`, called.
pub(super) unsafe extern "C" fn idfb29a7a8a76d703(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u64, a28: u64, a29: u32, a30_0: uint32x4_t, a30_1: uint32x4_t, a31: u32) {
	let k = R([k_0, k_1]);
	let a30 = R([a30_0, a30_1]);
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
	let mut v8: R<2>;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v56: R<4>;
	let mut v57: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v102: R<2>;
	let mut v99: u32;
	let mut v100: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v106: u32;
	let mut v115: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v116: R<2>;
	let mut v133: R<4>;
	let mut v206: u64;
	let mut v135: u64;
	let mut v205: u64;
	let mut v138: bool;
	let mut v144: u32;
	let mut v141: u64;
	let mut v142: u32;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v167: R<2>;
	let mut v170: R<4>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v178: u32;
	let mut v175: R<2>;
	let mut v180: u64;
	let mut v208: u64;
	let mut v182: R<2>;
	let mut v183: u32;
	let mut v189: u64;
	let mut v190: u64;
	let mut v196: u32;
	v8 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(8704);
	v53 = (fp as u64).wrapping_add(41984);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(25088), v8[0], v8[1], v52.wrapping_sub(v53));
	v56 = fla((fp as u64).wrapping_add(8704), 176);
	v57 = (l64(v56)[first(&v8) & 7] as u64);
	core::ptr::copy((v57 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = i21caf6f2fed31640(cx, fp.wrapping_add(25088), v8[0], v8[1], a29);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i7ae4700ab417ae6a(cx, fp.wrapping_add(25088), v8[0], v8[1], v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v73 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v76 = a29.wrapping_sub(v63);
			v78 = ceq_r(a30, splat(0u32 as u32));
			v79 = and_r(v8, v78);
			v80 = any(&v79);
			if v80 {
				'b8: {
					v82 = a27.wrapping_add(0u64);
					v87 = (((v74.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v88 = (v76 >= v87);
					if v88 {
						v102 = splat(if v88 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v99 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v100 = (v99 != 0u32);
							if v100 {
								v115 = splat(if v100 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v111 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v113 = bsl_r(v79, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v100 { u32::MAX } else { 0 }));
								v115 = v113;
								break 'b13;
							}
						}
						v116 = bsl_r(v79, v115, splat(if v88 { u32::MAX } else { 0 }));
						v102 = v116;
						break 'b8;
					}
				}
				v103 = v102;
				v104 = bic_r(v79, v103);
				v106 = (words2(bsl_r(v104, splat(0u32 as u32), splat(1u32 as u32)))[first(&v79) & 7] as u32);
				(((v82 as u64)) as *mut u32).write_unaligned(v106);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v93 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v94 = (v93 != 0u32);
		if v94 {
			return ;
		} else {
			v120 = (((v67.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v121 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v8[0], v8[1], v52, v120);
			v123 = (((v67.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v124 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v8[0], v8[1], v52, v123);
			v126 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v127 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v8[0], v8[1], v52, v126);
			v129 = (((v67.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v130 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v8[0], v8[1], v52, v129);
			v132 = 0u32;
			'l14: loop {
				'b19: {
					v133 = fla((fp as u64).wrapping_add(22016), 4);
					v206 = (fp as u64).wrapping_add(22016);
					v135 = ((v132 as u64)).wrapping_mul(4u64);
					v205 = v135.wrapping_shl(5u64 as u32);
					{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(22016).wrapping_add((v205 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v8, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(22016).wrapping_add((v205 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v138 = any(&v8);
					if v138 {
						v144 = v132.wrapping_add(1u32);
						if v138 {
							if ((v144 < 9u32)) {
								v132 = v144;
								continue 'l14;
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
				v141 = (((v124.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v142 = (v141 as u32);
				(v152, v153) = (v8, a30);
				'l22: loop {
					'b27: {
						v154 = any(&v152);
						if v154 {
							v161 = clt_r(v153, splat(v142 as u32));
							v162 = and_r(v152, v161);
							v163 = any(&v162);
							if v163 {
								v167 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v153));
								v170 = ld_u64((0u64.wrapping_add((v124 as u64))) as *const u8, ix_on(v162, v167), 1);
								{ let c0: R<2> = (lo::<2, 4>(v170)); i49c4786d1d614d35(cx, fp.wrapping_add(25088), v162[0], v162[1], v121, c0[0], c0[1], v206) };
								if v163 {
									v175 = add_r(v153, splat(a31 as u32));
									(v152, v153) = (v162, v175);
									continue 'l22;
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
					v157 = (((v127.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
					v158 = (v157 as u32);
					v178 = 0u32;
					'l30: loop {
						'b33: {
							v180 = ((v178 as u64)).wrapping_mul(4u64);
							v208 = v180.wrapping_shl(5u64 as u32);
							v182 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(22016).wrapping_add((v208 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v183 = ie37235c5b47f07a6(cx, fp.wrapping_add(25088), v8[0], v8[1], v182[0], v182[1], a30[0], a30[1], a31, a27);
							if v80 {
								v189 = v130.wrapping_add(((320u32.wrapping_add(8u32.wrapping_mul(v178)) as u64)));
								v190 = (v183 as u64);
								(((v189 as u64)) as *mut u64).write_unaligned(v190.wrapping_add(((v158 as u64))));
								break 'b33;
							} else {
								break 'b33;
							}
						}
						if v138 {
							v196 = v178.wrapping_add(1u32);
							if v138 {
								if ((v196 < 9u32)) {
									v178 = v196;
									continue 'l30;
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
			}
		}
	}
}

/// `consolidate_segments_items_inner`, called.
pub(super) unsafe extern "C" fn idfbd7777003bbe04(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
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
	let mut v7: R<2>;
	let mut v46: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v58: R<4>;
	let mut v59: u64;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v70: u64;
	let mut v72: u64;
	let mut v85: u32;
	let mut v86: R<2>;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v99: u32;
	let mut v100: bool;
	let mut v110: u32;
	let mut v111: bool;
	let mut v114: R<2>;
	let mut v125: R<2>;
	let mut v121: u32;
	let mut v123: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v127: R<2>;
	let mut v132: u64;
	let mut v133: u32;
	let mut v138: R<2>;
	let mut v143: u64;
	let mut v146: u64;
	let mut v147: u64;
	let mut v149: u64;
	let mut v150: u64;
	let mut v154: u32;
	let mut v155: R<2>;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v161: R<2>;
	let mut v162: u32;
	let mut v165: u64;
	let mut v166: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v173: u32;
	let mut v174: R<2>;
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
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v7[0], v7[1], v54.wrapping_sub(v55));
	v58 = fla((fp as u64).wrapping_add(7680), 176);
	v59 = (l64(v58)[first(&v7) & 7] as u64);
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
				v72 = i8de33ad058794304(cx, fp.wrapping_add(27136), v64[0], v64[1], v70);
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
								v127 = bsl_r(v64, ceq_r(v125, R([vdupq_n_u32(0); 2])), splat(if v100 { u32::MAX } else { 0 }));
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
								i0cabbe0a0052c585(cx, fp.wrapping_add(46592), v116[0], v116[1], v147, v143, v146, true, v149.wrapping_sub(v150));
								v154 = (((v149.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
								v155 = bsl_r(v116, splat(v154 as u32), v86);
								v156 = v143.wrapping_add(4u64);
								v157 = (((v156 as u64)) as *const u32).read_unaligned();
								v158 = ifb64803d849ff25c(cx, fp.wrapping_add(46592), v116[0], v116[1], v147, v157);
								v159 = v154;
								v160 = (fp as u64).wrapping_add(41728);
								v161 = iota(cx.lid0 % 32);
								v162 = (words2(v161)[first(&v116) & 7] as u32);
								v165 = v160.wrapping_add((((v162 as u64)).wrapping_mul(64u64)));
								v166 = (fp as u64).wrapping_add(49664);
								i155a4e818b410361(cx, fp.wrapping_add(46592), v116[0], v116[1], v158, v159, v165.wrapping_sub(v166));
								v169 = (((v156 as u64)) as *const u32).read_unaligned();
								v170 = ifb64803d849ff25c(cx, fp.wrapping_add(46592), v116[0], v116[1], v147, v169);
								(v173, v174) = (v159, v155);
								break 'b25;
							} else {
								(v173, v174) = (v46, v86);
								break 'b25;
							}
						}
						v176 = (words2(bsl_r(v138, splat(0u32 as u32), splat(v173 as u32)))[first(&v64) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v64[0], v64[1], v93, v176);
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v64[0], v64[1]);
		return ;
	} else {
		return ;
	}
}

/// `probe_cmp`, called.
pub(super) unsafe extern "C" fn idfc5123862d0ba6a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u32, a3: u32) -> i32 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v14: i32;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: i32;
	let mut v31: R<2>;
	let mut v32: i32;
	let mut v21: u64;
	let mut v27: i64;
	let mut v28: i64;
	let mut v33: R<2>;
	let mut v41: R<2>;
	let mut v42: i32;
	let mut v48: i32;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v49: R<2>;
	let mut v51: u32;
	'b4: {
		v1 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v14 = 0i32;
		if ((0u32 < a3)) {
			(v17, v18, v19) = (0u32, v7, v14);
			'l3: loop {
				'b9: {
					v21 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
					v27 = i48cd55810237287e(cx, fp.wrapping_add(4608), v1[0], v1[1], a1, a2, ((((v21.wrapping_shr(((4u32.wrapping_mul(v17) as u64)) as u32) as u32)) & 15u32)));
					v28 = i68eff0fcd8f8512d(cx, fp.wrapping_add(4608), v1[0], v1[1], a0, v17);
					if ((v27 != v28)) {
						'b10: {
							if ((v27 < v28)) {
								v48 = (-1i64 as i32);
								break 'b10;
							} else {
								v48 = (1i64 as i32);
								break 'b10;
							}
						}
						v49 = orr_r(v18, v1);
						(v41, v42) = (v49, v48);
						break 'b9;
					} else {
						(v41, v42) = (v18, v19);
						break 'b9;
					}
				}
				v43 = bic_r(v1, v41);
				v44 = any(&v43);
				if v44 {
					v51 = v17.wrapping_add(1u32);
					if v44 {
						if ((v51 < a3)) {
							(v17, v18, v19) = (v51, v41, v42);
							continue 'l3;
						} else {
							(v31, v32) = (v41, v42);
							break 'b4;
						}
					} else {
						(v31, v32) = (v41, v42);
						break 'b4;
					}
				} else {
					(v31, v32) = (v41, v42);
					break 'b4;
				}
			}
		} else {
			(v31, v32) = (v7, v14);
			break 'b4;
		}
	}
	v33 = bic_r(v1, v31);
	return (if any(&v33) { (0i64 as i32) } else { v32 });
}

/// `clif_rel_get`, called.
pub(super) unsafe extern "C" fn idfe3e20cc9cdb634(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u32, a4: u64) -> R<4> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v3: R<2>;
	let mut v12: R<2>;
	let mut v17: u32;
	let mut v21: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v30: u32;
	let mut v31: R<2>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v53: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v108: R<2>;
	let mut v110: R<4>;
	'b4: {
		v3 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v17 = (a4 as u32);
		v21 = (((a0.wrapping_add(((a1.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((v21 != 0u64)) as i32)) != (0i64 as i32))) {
			(v37, v38, v39, v40, v41, v42) = (v3, splat(a1 as u32), splat64(0u64 as u64), splat(0u32 as u32), splat(0u32 as u32), v12);
			'l3: loop {
				'b7: {
					v43 = add_r(v38, splat(8u32 as u32));
					v46 = ld_u32(base_on(&v37, 0u64.wrapping_add((a0 as u64))), ix_on(v37, v43), 1);
					v47 = add_r(v38, splat(144u32 as u32));
					v50 = ld_u64(base_on(&v37, 0u64.wrapping_add((a0 as u64))), ix_on(v37, v47), 1);
					v51 = bsl_w(v37, v50, v39);
					v53 = and_r(clt_r(a2, v46), splat(1));
					v60 = cne_r(and_r(and_r(v53, and_r(ne64(v51, splat64(0u64 as u64)), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
					v61 = and_r(v37, v60);
					v62 = bic_r(v37, v60);
					v63 = any(&v61);
					if v63 {
						v65 = add_r(v38, splat(4u32 as u32));
						v68 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v65), 1);
						v71 = cne_r(and_r(v68, splat(64u32 as u32)), splat(0u32 as u32));
						v72 = bic_r(v61, v71);
						v73 = bsl_r(v72, v38, splat(v17 as u32));
						v75 = add_r(v73, (lo::<2, 4>(v51)));
						v76 = add_r(v38, splat(152u32 as u32));
						v79 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v76), 1);
						v80 = add_r(v38, splat(160u32 as u32));
						v83 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v80), 1);
						v85 = and_r(ne64(v79, splat64(0u64 as u64)), splat(1));
						v89 = and_r(and_r(v85, and_r(clt_r(a2, v83), splat(1))), splat(0xff));
						v91 = add_r(v38, (lo::<2, 4>(v79)));
						v94 = cne_r(v89, splat((0i64 as i32) as u32));
						v95 = bic_r(v61, v94);
						v97 = bsl_r(v61, bsl_r(v95, v75, v91), v38);
						v100 = v97;
						break 'b7;
					} else {
						v100 = v38;
						break 'b7;
					}
				}
				v101 = bsl_r(v62, v100, v40);
				v102 = bsl_r(v62, v46, v41);
				v103 = orr_r(v42, v62);
				v104 = bic_r(v37, v103);
				v105 = any(&v104);
				if v105 {
					(v37, v38, v39, v40, v41, v42) = (v104, v100, v51, v101, v102, v103);
					continue 'l3;
				} else {
					v108 = sub_r(a2, v102);
					v110 = { let c0: R<2> = add_r(v101, splat(40u32 as u32)); ifba6021e176b9b2e(cx, fp.wrapping_add(8704), v3[0], v3[1], a0, c0[0], c0[1], v108[0], v108[1], a3) };
					v35 = v110;
					break 'b4;
				}
			}
		} else {
			v30 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v31 = sub_r(a2, splat(v30 as u32));
			v33 = i4d5732c772e7d889(cx, fp.wrapping_add(8704), v3[0], v3[1], a0, a1.wrapping_add(40u32), v31[0], v31[1], a3);
			v35 = v33;
			break 'b4;
		}
	}
	return v35;
}

/// `wave_gate_gate_items`'s chunk of every lane.
pub(super) unsafe fn ie02e578a352d8660(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	ibd06d49a9a37d4d3(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `by_cols`, called.
pub(super) unsafe extern "C" fn ie05f751f18f66501(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v9: bool;
	let mut v10: u64;
	let mut v12: u64;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v20: u64;
	let mut v23: u64;
	let mut v24: u32;
	let mut v25: R<4>;
	let mut v26: u32;
	let mut v27: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v39: R<2>;
	let mut v45: u32;
	let mut v48: u32;
	'b4: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v9 = false;
		v10 = (fp as u64).wrapping_add(0);
		core::ptr::copy((a0 as u64) as *const u8, (v10 as u64) as *mut u8, 104);
		v12 = (fp as u64).wrapping_add(96);
		v13 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v13)) {
			(v16, v17, v18, v19) = (v0, 0u32, splat(if v9 { u32::MAX } else { 0 }), v5);
			'l3: loop {
				v20 = v10.wrapping_add(80u64);
				v23 = v20.wrapping_add((((v17 as u64)).wrapping_mul(4u64)));
				v24 = (((base_on(&v16, (v23 as u64)) as u64)) as *const u32).read_unaligned();
				v25 = iea4c20f9dae0ace5(cx, fp.wrapping_add(5120), v16[0], v16[1], v10, a1[0], a1[1], v24);
				v26 = (((base_on(&v16, (v23 as u64)) as u64)) as *const u32).read_unaligned();
				v27 = iea4c20f9dae0ace5(cx, fp.wrapping_add(5120), v16[0], v16[1], v10, a2[0], a2[1], v26);
				v29 = ne64(v25, v27);
				v30 = and_r(v16, v29);
				v32 = bsl_r(v30, lt64s(v25, v27), v18);
				v33 = orr_r(v19, v30);
				v34 = bic_r(v16, v33);
				v35 = any(&v34);
				if v35 {
					v45 = v17.wrapping_add(1u32);
					if v35 {
						v48 = (((v12 as u64)) as *const u32).read_unaligned();
						if ((v45 < v48)) {
							(v16, v17, v18, v19) = (v34, v45, v32, v33);
							continue 'l3;
						} else {
							(v37, v38) = (v33, v32);
							break 'b4;
						}
					} else {
						(v37, v38) = (v33, v32);
						break 'b4;
					}
				} else {
					(v37, v38) = (v33, v32);
					break 'b4;
				}
			}
		} else {
			(v37, v38) = (v5, splat(if v9 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v39 = bic_r(v0, v37);
	return bsl_r(v39, clt_r(a1, a2), v38);
}

/// `wave_map_write_items_inner`, called.
pub(super) unsafe extern "C" fn ie062edb8b7c90d9b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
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
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<4>;
	let mut v53: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v64: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v120: R<2>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<2>;
	let mut v136: u64;
	let mut v137: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v7[0], v7[1], v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7680), 176);
	v53 = (l64(v52)[first(&v7) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v43 == 0u32)) {
				v64 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = i8de33ad058794304(cx, fp.wrapping_add(27136), v58[0], v58[1], v64);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v45)) {
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v58, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, ceq_r(v118, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v58, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v58, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v137 as u64) as *mut u8, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = ifb64803d849ff25c(cx, fp.wrapping_add(28672), v109[0], v109[1], v137, v140);
								v143 = (((v141.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v146 = v143;
								break 'b25;
							} else {
								v146 = v42;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v131, splat(0u32 as u32), splat(v146 as u32)))[first(&v58) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v58[0], v58[1], v86, v148);
						if v59 {
							v151 = v79.wrapping_add(1u32);
							if v59 {
								if ((v151 < v45)) {
									v79 = v151;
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v58[0], v58[1]);
		return ;
	} else {
		return ;
	}
}

/// `layer_part`, called.
pub(super) unsafe extern "C" fn ie06d492df0cd7a92(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v15: R<4>;
	let mut v16: R<4>;
	let mut v18: R<2>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v29: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	'b4: {
		v1 = k;
		v9 = (l64(a0)[first(&v1) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = any(&v12);
		if v13 {
			v15 = add64(a0, splat64(8u64 as u64));
			v16 = lda_u64(v15, v1);
			v18 = lda_u32_o(add64(v16, splat64(8u64 as u64)), v1);
			v19 = lda_u64(v15, v1);
			v20 = i7979ce97031ebdec(cx, fp.wrapping_add(4608), v1[0], v1[1], v19[0], v19[1], v19[2], v19[3]);
			(v26, v27, v28) = (v1, v18, v20);
			'l3: loop {
				'b9: {
					v29 = any(&v26);
					if v29 {
						v37 = clt_r(v27, v28);
						v38 = and_r(v26, v37);
						v39 = any(&v38);
						if v39 {
							v43 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v27, v28).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
							v44 = lda_u64(v15, v38);
							v45 = { let c0: R<2> = splat(0u32 as u32); i7a5619d6731fdf73(cx, fp.wrapping_add(6144), v38[0], v38[1], v44[0], v44[1], v44[2], v44[3], 0u32, v43[0], v43[1], c0[0], c0[1], 0u64) };
							v48 = lt64s(v45, a1);
							v49 = and_r(v38, v48);
							v50 = bic_r(v38, v48);
							v52 = bsl_r(v49, add_r(v43, splat(1u32 as u32)), v27);
							v53 = bsl_r(v50, v43, v28);
							(v26, v27, v28) = (v38, v52, v53);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				'b12: {
					v31 = clt_r(v27, v20);
					v32 = v31;
					v33 = and_r(v1, v32);
					v34 = any(&v33);
					if v34 {
						v56 = lda_u64(v15, v33);
						v57 = { let c0: R<2> = splat(0u32 as u32); i7a5619d6731fdf73(cx, fp.wrapping_add(6144), v33[0], v33[1], v56[0], v56[1], v56[2], v56[3], 0u32, v27[0], v27[1], c0[0], c0[1], 0u64) };
						v60 = bsl_r(v33, eq64(v57, a1), v31);
						v63 = v60;
						break 'b12;
					} else {
						v63 = v31;
						break 'b12;
					}
				}
				v64 = v63;
				v65 = bic_r(v1, v64);
				v66 = bsl_r(v65, splat(4294967295u32 as u32), v27);
				v24 = v66;
				break 'b4;
			}
		} else {
			v22 = id090ea0945b06e55(cx, fp.wrapping_add(0), v1[0], v1[1], v9, a1[0], a1[1], a1[2], a1[3]);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `house_probe`'s chunk of every lane.
pub(super) unsafe fn ie07df0b6a48153cd(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
	i04767821e378206b(cx, fp.wrapping_add(8192), v1[0], v1[1], v34, v35, v66, v67[0], v67[1], v68);
	return;
}


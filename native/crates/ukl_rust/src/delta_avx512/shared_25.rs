//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `replace_group`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4763c7d481144446(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<1>, a5: u32, a6: u64, a7: u64) {
	let mut v3: R<1>;
	let mut v19: u32;
	let mut v21: u64;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v31: bool;
	let mut v40: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v41: bool;
	let mut v47: bool;
	let mut v49: bool;
	let mut v52: bool;
	let mut v57: R<1>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v81: R<1>;
	let mut v85: R<1>;
	let mut v83: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v97: R<1>;
	let mut v87: R<1>;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v98: u32;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v89: R<1>;
	let mut v115: R<1>;
	let mut v118: u64;
	let mut v119: u32;
	let mut v125: u32;
	let mut v127: R<1>;
	let mut v128: u32;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v132: R<1>;
	let mut v141: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v151: R<1>;
	let mut v189: u32;
	let mut v190: R<1>;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v152: R<1>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v200: R<1>;
	let mut v203: R<1>;
	let mut v182: R<1>;
	let mut v184: R<1>;
	let mut v176: R<2>;
	let mut v177: R<1>;
	let mut v179: R<1>;
	let mut v204: R<1>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v208: R<2>;
	let mut v211: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v186: u32;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v221: R<1>;
	let mut v224: R<2>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v229: u32;
	'b3: {
		v3 = k;
		v19 = 0u32;
		v21 = (((a1 as u64)) as *const u64).read_unaligned();
		v23 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v29 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v30 = (v21 as u32);
		v31 = (v23 != 0u32);
		if v31 {
			v40 = 0u32;
			break 'b3;
		} else {
			v35 = (((a2.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v37 = (((a2.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v35 < v37)) {
				v40 = v35;
				break 'b3;
			} else {
				v40 = v37;
				break 'b3;
			}
		}
	}
	'b8: {
		v41 = (v25 != 0u32);
		if v41 {
			v47 = v41;
			break 'b8;
		} else {
			v47 = v31;
			break 'b8;
		}
	}
	'b11: {
		if v47 {
			v49 = (v30 != 4294967295u32);
			v52 = v49;
			break 'b11;
		} else {
			v52 = v47;
			break 'b11;
		}
	}
	'b16: {
		if v52 {
			if ((v30 == 4294967295u32)) {
				v57 = splat(0u32 as u32);
				break 'b16;
			} else {
				v60 = fla((cx.fp as u64).wrapping_add(17664), 80);
				i9c08ed49c4fccbb6(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v3, a0, v30);
				v62 = fla((cx.fp as u64).wrapping_add(29696), 80);
				cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(29696), &v3, 80);
				v65 = ld_u32(((cx.fp as u64).wrapping_add(17664).wrapping_add(48u64)) as *const u8, iota(0), 80);
				v57 = v65;
				break 'b16;
			}
		} else {
			v57 = splat(0u32 as u32);
			break 'b16;
		}
	}
	(v67, v68, v69) = (v3, a4, splat(0u32 as u32));
	'l17: loop {
		'b22: {
			v70 = any(&v67);
			if v70 {
				v73 = clt_r(v68, v57);
				v74 = and_r(v67, v73);
				v75 = any(&v74);
				if v75 {
					'b27: {
						if v31 {
							v81 = i116d658cb6480457(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v74, a0, v30, v68, a2, v27, v23.wrapping_sub(1u32), 0u64, 0u32);
							v85 = v81;
							break 'b27;
						} else {
							v83 = i8b068fe3d0de95af(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v74, a0, v30, v68, a2, v27, 0u64, 0u32);
							v85 = v83;
							break 'b27;
						}
					}
					v87 = bsl_r(v74, add_r(v69, v85), v69);
					if v75 {
						v89 = add_r(v68, splat(a5 as u32));
						(v67, v68, v69) = (v74, v89, v87);
						continue 'l17;
					} else {
						(v92, v93, v94) = (v3, a4, v87);
						break 'b22;
					}
				} else {
					(v92, v93, v94) = (v3, a4, v69);
					break 'b22;
				}
			} else {
				(v92, v93, v94) = (v3, a4, v69);
				break 'b22;
			}
		}
		'l22: loop {
			'b30: {
				v95 = any(&v92);
				if v95 {
					v105 = clt_r(v93, splat(v40 as u32));
					v106 = and_r(v92, v105);
					v107 = any(&v106);
					if v107 {
						v110 = i6a4f63d42753b07a(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v106, a0, v30, a2, v93, v27, v29, 0u64, 0u32);
						v112 = bsl_r(v106, add_r(v94, v110), v94);
						if v107 {
							v115 = add_r(v93, splat(a5 as u32));
							(v92, v93, v94) = (v106, v115, v112);
							continue 'l22;
						} else {
							v97 = v112;
							break 'b30;
						}
					} else {
						v97 = v94;
						break 'b30;
					}
				} else {
					v97 = v94;
					break 'b30;
				}
			}
			'b37: {
				v98 = i9e4f6d1bdc0cedb9(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v3, v97, a4, a5, a6);
				v100 = ceq_r(a4, splat(0u32 as u32));
				v101 = and_r(v3, v100);
				v102 = any(&v101);
				if v102 {
					v118 = a7.wrapping_add(0u64);
					v119 = i0409a5a0feefe2a0(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v101, a3, v98);
					(((v118 as u64)) as *mut u32).write_unaligned(v119);
					break 'b37;
				} else {
					break 'b37;
				}
			}
			v125 = (((a7.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			(v127, v128, v129) = (v3, 0u32, splat(0u32 as u32));
			'l38: loop {
				'b43: {
					v130 = any(&v127);
					if v130 {
						v136 = clt_r(splat(v128 as u32), v57);
						v137 = and_r(v127, v136);
						v138 = any(&v137);
						if v138 {
							'b50: {
								v141 = add_r(splat(v128 as u32), a4);
								v143 = clt_r(v141, v57);
								v144 = and_r(v137, v143);
								v145 = bic_r(v137, v143);
								v146 = any(&v144);
								if v146 {
									if v31 {
										v167 = i116d658cb6480457(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v144, a0, v30, v141, a2, v27, v23.wrapping_sub(1u32), 0u64, 0u32);
										v151 = v167;
										break 'b50;
									} else {
										v169 = i8b068fe3d0de95af(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v144, a0, v30, v141, a2, v27, 0u64, 0u32);
										v151 = v169;
										break 'b50;
									}
								} else {
									v151 = splat(v19 as u32);
									break 'b50;
								}
							}
							'b58: {
								v152 = bsl_r(v145, splat(0u32 as u32), v151);
								v153 = fla((cx.fp as u64).wrapping_add(10496), 8);
								v154 = fla((cx.fp as u64).wrapping_add(10752), 8);
								i6c64b8fab33e10a2(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v137, v152, a4, a5, a6);
								v156 = fla((cx.fp as u64).wrapping_add(14848), 8);
								cpyb((cx.fp as u64).wrapping_add(10752), (cx.fp as u64).wrapping_add(14848), &v137, 8);
								cpyb((cx.fp as u64).wrapping_add(10496), (cx.fp as u64).wrapping_add(10752), &v137, 8);
								v159 = cne_r(v152, splat(0u32 as u32));
								v162 = and_r(v159, splat(if ((v125 != 4294967295u32)) { u32::MAX } else { 0 }));
								v163 = and_r(v137, v162);
								v164 = any(&v163);
								if v164 {
									v171 = add_r(splat(v125 as u32), v129);
									v172 = ld_u32(((cx.fp as u64).wrapping_add(10496)) as *const u8, iota(0), 8);
									v173 = add_r(v171, v172);
									if v31 {
										v182 = i65085ba0ccf6bb75(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v163, a0, v30, v141, a2, v27, v23.wrapping_sub(1u32), a3, v173);
										break 'b58;
									} else {
										v184 = iadc5488d8ba20ed2(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v163, a0, v30, v141, a2, v27, a3, v173);
										break 'b58;
									}
								} else {
									break 'b58;
								}
							}
							v176 = fla((cx.fp as u64).wrapping_add(10500), 8);
							v177 = ld_u32(((cx.fp as u64).wrapping_add(10500)) as *const u8, iota(0), 8);
							v179 = bsl_r(v137, add_r(v129, v177), v129);
							if v138 {
								v186 = v128.wrapping_add(a5);
								(v127, v128, v129) = (v137, v186, v179);
								continue 'l38;
							} else {
								v132 = v179;
								break 'b43;
							}
						} else {
							v132 = v129;
							break 'b43;
						}
					} else {
						v132 = v129;
						break 'b43;
					}
				}
				if ((0u32 < v40)) {
					(v189, v190) = (0u32, v132);
					'l51: loop {
						'b59: {
							v191 = add_r(splat(v189 as u32), a4);
							v193 = clt_r(v191, splat(v40 as u32));
							v194 = and_r(v3, v193);
							v195 = bic_r(v3, v193);
							v196 = any(&v194);
							if v196 {
								v200 = i6a4f63d42753b07a(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v194, a0, v30, a2, v191, v27, v29, 0u64, 0u32);
								v203 = v200;
								break 'b59;
							} else {
								v203 = splat(v19 as u32);
								break 'b59;
							}
						}
						'b64: {
							v204 = bsl_r(v195, splat(0u32 as u32), v203);
							v205 = fla((cx.fp as u64).wrapping_add(10496), 8);
							v206 = fla((cx.fp as u64).wrapping_add(10752), 8);
							i6c64b8fab33e10a2(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v3, v204, a4, a5, a6);
							v208 = fla((cx.fp as u64).wrapping_add(14848), 8);
							cpyb((cx.fp as u64).wrapping_add(10752), (cx.fp as u64).wrapping_add(14848), &v3, 8);
							cpyb((cx.fp as u64).wrapping_add(10496), (cx.fp as u64).wrapping_add(10752), &v3, 8);
							v211 = cne_r(v204, splat(0u32 as u32));
							v214 = and_r(v211, splat(if ((v125 != 4294967295u32)) { u32::MAX } else { 0 }));
							v215 = and_r(v3, v214);
							v216 = any(&v215);
							if v216 {
								v218 = add_r(splat(v125 as u32), v190);
								v219 = ld_u32(((cx.fp as u64).wrapping_add(10496)) as *const u8, iota(0), 8);
								v221 = i4578e9a4fae1545a(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v215, a0, v30, a2, v191, v27, v29, a3, add_r(v218, v219));
								break 'b64;
							} else {
								break 'b64;
							}
						}
						v224 = fla((cx.fp as u64).wrapping_add(10500), 8);
						v225 = ld_u32(((cx.fp as u64).wrapping_add(10500)) as *const u8, iota(0), 8);
						v226 = add_r(v190, v225);
						v227 = any(&v3);
						if v227 {
							v229 = v189.wrapping_add(a5);
							if v227 {
								if ((v229 < v40)) {
									(v189, v190) = (v229, v226);
									continue 'l51;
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

/// `wave_map_scan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i48bdbb89a40e549a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v60: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v115: R<1>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<1>;
	let mut v128: R<2>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v52, 176);
				v60 = (l64(v58)[first(&v52) & 15] as u64);
				v61 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v52, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v52, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v52, v103);
							if v105 {
								v128 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
						if v53 {
							v137 = v74.wrapping_add(1u32);
							if v53 {
								if ((v137 < v42)) {
									v74 = v137;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `i128_max`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i48c8586407468ada(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v0: R<1>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	v0 = k;
	v5 = add64(a0, splat64(8u64 as u64));
	v6 = lda_u64(v5, v0);
	v7 = add64(a1, splat64(8u64 as u64));
	v8 = lda_u64(v7, v0);
	v9 = lt64s(v6, v8);
	v10 = v9;
	v11 = bic_r(v0, v10);
	v12 = lda_u64(v5, v11);
	v13 = lda_u64(v7, v11);
	v14 = eq64(v12, v13);
	v15 = v14;
	v16 = and_r(v11, v15);
	v17 = lda_u64(a0, v16);
	v18 = lda_u64(a1, v16);
	v22 = orr_r(v9, and_r(v14, lt64(v17, v18)));
	v23 = and_r(v0, v22);
	v24 = bic_r(v0, v22);
	v25 = lda_u64(a1, v23);
	v26 = lda_u64(a0, v24);
	v27 = bsl_w(v24, v26, v25);
	v28 = lda_u64(v7, v23);
	v29 = lda_u64(v5, v24);
	v30 = bsl_w(v24, v29, v28);
	v31 = fla((cx.fp as u64).wrapping_add(4096), 16);
	{ let i = words1(iota(0)); stj_u64(v0, v27, |j| (((cx.fp as u64).wrapping_add(4096).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u64(v0, v30, |j| (((cx.fp as u64).wrapping_add(4096).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v36 = fla((cx.fp as u64).wrapping_add(1024), 16);
	cpyb((cx.fp as u64).wrapping_add(1024), (cx.fp as u64).wrapping_add(4096), &v0, 16);
	v38 = fla((cx.fp as u64).wrapping_add(1536), 16);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(1024), &v0, 16);
	return ;
}

/// `src_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i48eb0725da78c7bb(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v10: u32;
	let mut v13: i64;
	let mut v25: i64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v23: bool;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: i64;
	let mut v35: u32;
	let mut v36: i64;
	'b3: {
		v1 = k;
		v8 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v10 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		if ((v8 != 0u64)) {
			v13 = i94bf8b222039f229(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v1, v8, a1, a2);
			v25 = v13;
			break 'b3;
		} else {
			v15 = (cx.fp as u64).wrapping_add(7936);
			v16 = (cx.fp as u64).wrapping_add(7424);
			v17 = (cx.fp as u64).wrapping_add(7680);
			v18 = (cx.fp as u64).wrapping_add(10496);
			i6f80e050ccf21493(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v1, a0, a1, v16, v17);
			v20 = (cx.fp as u64).wrapping_add(30208);
			core::ptr::copy((v20 as u64) as *const u8, (v18 as u64) as *mut u8, 80);
			core::ptr::copy((v18 as u64) as *const u8, (v15 as u64) as *mut u8, 80);
			v23 = ((((v17 as u64)) as *const u8).read_unaligned() != 0);
			if v23 {
				v27 = (((v16 as u64)) as *const u32).read_unaligned();
				v28 = i6ab499dc6337242e(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v1, a0, v10, v27);
				v29 = (cx.fp as u64).wrapping_add(20224);
				i73d3ca0a68241ced(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v1, a0, v28);
				v31 = (cx.fp as u64).wrapping_add(32256);
				core::ptr::copy((v31 as u64) as *const u8, (v29 as u64) as *mut u8, 80);
				v33 = i1921cb0d1fbc963d(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v1, v29, v27, a2);
				v25 = v33;
				break 'b3;
			} else {
				v35 = (((v16 as u64)) as *const u32).read_unaligned();
				v36 = i1921cb0d1fbc963d(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v1, v15, v35, a2);
				v25 = v36;
				break 'b3;
			}
		}
	}
	return v25;
}

/// `ch_arity`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i49516e9e395aec8e(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v14: u32;
	let mut v40: R<1>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v38: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v65: R<1>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	'b3: {
		v1 = k;
		v14 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v14 == 4294967295u32)) {
			v40 = splat(0u32 as u32);
			break 'b3;
		} else {
			v18 = fla((cx.fp as u64).wrapping_add(8192), 368);
			v19 = fla((cx.fp as u64).wrapping_add(39680), 368);
			v20 = fla((cx.fp as u64).wrapping_add(51456), 368);
			ia56d07f47201e4d2(Cx { fp: cx.fp.wrapping_add(75264), ..cx }, v1, a0, splat(v14 as u32));
			v22 = fla((cx.fp as u64).wrapping_add(93184), 368);
			cpyb((cx.fp as u64).wrapping_add(51456), (cx.fp as u64).wrapping_add(93184), &v1, 368);
			cpyb((cx.fp as u64).wrapping_add(39680), (cx.fp as u64).wrapping_add(51456), &v1, 368);
			v25 = fla((cx.fp as u64).wrapping_add(39984), 368);
			{ let i = words1(iota(0)); stj_u32(v1, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(39984)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v27 = fla((cx.fp as u64).wrapping_add(39960), 368);
			{ let i = words1(iota(0)); stj_u64(v1, splat64(16u64 as u64), |j| (((cx.fp as u64).wrapping_add(39960)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v29 = fla((cx.fp as u64).wrapping_add(39944), 368);
			{ let i = words1(iota(0)); stj_u64(v1, a1, |j| (((cx.fp as u64).wrapping_add(39944)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v31 = fla((cx.fp as u64).wrapping_add(39952), 368);
			{ let i = words1(iota(0)); stj_u64(v1, a2, |j| (((cx.fp as u64).wrapping_add(39952)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v33 = fla((cx.fp as u64).wrapping_add(63488), 368);
			cpyb((cx.fp as u64).wrapping_add(63488), (cx.fp as u64).wrapping_add(39680), &v1, 368);
			v35 = fla((cx.fp as u64).wrapping_add(19968), 368);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(63488), &v1, 368);
			cpyb((cx.fp as u64).wrapping_add(8192), (cx.fp as u64).wrapping_add(19968), &v1, 368);
			v38 = ic1a6bd428979fdbc(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v1, v18);
			(v42, v43, v44) = (v1, v38, splat(0u32 as u32));
			'l4: loop {
				v45 = any(&v42);
				if v45 {
					v48 = cne_r(v43, splat(4294967295u32 as u32));
					v49 = and_r(v42, v48);
					v50 = any(&v49);
					if v50 {
						'b11: {
							v53 = i966b5fad17084b58(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v49, a0, v14, v43);
							v54 = fla((cx.fp as u64).wrapping_add(39168), 80);
							i3df9b4e76860e29d(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v49, a0, v53);
							v56 = fla((cx.fp as u64).wrapping_add(51200), 80);
							cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v49, 80);
							v58 = i26e9ce21d8745fce(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v49, v54, v43, splat(2u32 as u32));
							v59 = eq64(v58, a3);
							v60 = v59;
							v61 = and_r(v49, v60);
							v62 = any(&v61);
							if v62 {
								v65 = i966b5fad17084b58(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v61, a0, v14, v43);
								i3df9b4e76860e29d(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v61, a0, v65);
								cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v61, 80);
								v68 = i26e9ce21d8745fce(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v61, v54, v43, splat(3u32 as u32));
								v70 = bsl_r(v61, eq64(v68, a4), v59);
								v73 = v70;
								break 'b11;
							} else {
								v73 = v59;
								break 'b11;
							}
						}
						v74 = v73;
						v75 = and_r(v49, v74);
						v77 = bsl_r(v75, add_r(v44, splat(1u32 as u32)), v44);
						if v50 {
							v79 = ic1a6bd428979fdbc(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v49, v18);
							(v42, v43, v44) = (v49, v79, v77);
							continue 'l4;
						} else {
							v40 = v77;
							break 'b3;
						}
					} else {
						v40 = v44;
						break 'b3;
					}
				} else {
					v40 = v44;
					break 'b3;
				}
			}
		}
	}
	return v40;
}

/// `probe_open`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4960ca27d09a03b0(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v12: R<1>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: u64;
	let mut v81: u64;
	let mut v83: u64;
	let mut v85: u64;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v95: u32;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v112: u32;
	let mut v116: R<1>;
	let mut v120: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v123: u64;
	let mut v124: u64;
	let mut v183: u32;
	let mut v184: bool;
	let mut v131: u64;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v151: R<1>;
	let mut v153: u64;
	let mut v155: R<2>;
	let mut v164: i64;
	let mut v177: R<1>;
	let mut v180: R<1>;
	let mut v196: u32;
	let mut v198: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v213: u32;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v225: u32;
	let mut v226: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v259: R<1>;
	let mut v260: u32;
	let mut v261: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v239: u64;
	let mut v246: R<1>;
	let mut v249: R<1>;
	let mut v262: bool;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v268: bool;
	let mut v264: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v271: u32;
	let mut v273: R<1>;
	let mut v276: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: bool;
	let mut v281: bool;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v284: u32;
	let mut v286: R<1>;
	let mut v289: R<1>;
	let mut v518: bool;
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: bool;
	let mut v299: u64;
	let mut v303: R<2>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: bool;
	let mut v310: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v314: R<2>;
	let mut v315: i64;
	let mut v316: R<2>;
	let mut v317: u64;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v325: R<2>;
	let mut v329: R<2>;
	let mut v349: R<2>;
	let mut v351: R<2>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<2>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v365: R<1>;
	let mut v366: u32;
	let mut v367: R<1>;
	let mut v361: R<1>;
	let mut v334: u64;
	let mut v336: R<2>;
	let mut v338: R<2>;
	let mut v342: R<1>;
	let mut v344: R<2>;
	let mut v345: R<1>;
	let mut v347: R<1>;
	let mut v368: bool;
	let mut v362: R<1>;
	let mut v363: bool;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: bool;
	let mut v502: u32;
	let mut v376: R<2>;
	let mut v378: R<1>;
	let mut v380: R<1>;
	let mut v381: bool;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: u32;
	let mut v390: R<1>;
	let mut v400: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: u32;
	let mut v398: R<1>;
	let mut v401: R<1>;
	let mut v403: R<1>;
	let mut v404: u32;
	let mut v405: R<1>;
	let mut v406: bool;
	let mut v417: u32;
	let mut v418: bool;
	let mut v408: R<1>;
	let mut v421: R<1>;
	let mut v424: R<1>;
	let mut v409: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: bool;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: bool;
	let mut v453: R<1>;
	let mut v429: R<2>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v436: u64;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: bool;
	let mut v459: R<1>;
	let mut v454: R<1>;
	let mut v455: bool;
	let mut v448: u32;
	let mut v499: u32;
	let mut v484: u32;
	let mut v470: R<2>;
	let mut v464: R<2>;
	let mut v465: u32;
	let mut v471: R<2>;
	let mut v478: u32;
	let mut v482: R<1>;
	let mut v466: i64;
	let mut v468: R<2>;
	let mut v490: u32;
	let mut v493: u32;
	'b3: {
		v12 = k;
		v51 = fla((cx.fp as u64).wrapping_add(512), 80);
		v52 = fla((cx.fp as u64).wrapping_add(3072), 80);
		i9c08ed49c4fccbb6(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v12, a0, a1);
		v54 = fla((cx.fp as u64).wrapping_add(17408), 80);
		cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(17408), &v12, 80);
		cpyb((cx.fp as u64).wrapping_add(512), (cx.fp as u64).wrapping_add(3072), &v12, 80);
		v58 = ld_u64(((cx.fp as u64).wrapping_add(3072).wrapping_add(0u64)) as *const u8, iota(0), 80);
		v60 = ld_u64(((cx.fp as u64).wrapping_add(3072).wrapping_add(24u64)) as *const u8, iota(0), 80);
		v62 = ld_u64(((cx.fp as u64).wrapping_add(3072).wrapping_add(32u64)) as *const u8, iota(0), 80);
		v64 = ld_u32(((cx.fp as u64).wrapping_add(3072).wrapping_add(40u64)) as *const u8, iota(0), 80);
		v66 = ld_u32(((cx.fp as u64).wrapping_add(3072).wrapping_add(44u64)) as *const u8, iota(0), 80);
		v68 = ld_u32(((cx.fp as u64).wrapping_add(3072).wrapping_add(48u64)) as *const u8, iota(0), 80);
		v70 = ld_u32(((cx.fp as u64).wrapping_add(3072).wrapping_add(52u64)) as *const u8, iota(0), 80);
		v72 = ld_u32(((cx.fp as u64).wrapping_add(3072).wrapping_add(56u64)) as *const u8, iota(0), 80);
		v74 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(3072).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
		v75 = a0.wrapping_add(184u64);
		{ let f = at((cx.fp as u64).wrapping_add(512), iota(0), 80); core::ptr::copy(f[first(&v12) & 15] as *const u8, (v75 as u64) as *mut u8, 80); }
		(((a0.wrapping_add(312u64) as u64)) as *mut u32).write_unaligned(a1);
		(((a0.wrapping_add(316u64) as u64)) as *mut u32).write_unaligned((words1(v70)[last(&v12)] as u32));
		v81 = a0.wrapping_add(328u64);
		(((v81 as u64)) as *mut u32).write_unaligned((words1(v66)[last(&v12)] as u32));
		v83 = a0.wrapping_add(332u64);
		(((v83 as u64)) as *mut u32).write_unaligned((words1(v68)[last(&v12)] as u32));
		v85 = a0.wrapping_add(320u64);
		(((v85 as u64)) as *mut u32).write_unaligned(2u32);
		v87 = ceq_r(v68, v66);
		v88 = v87;
		v89 = bic_r(v12, v88);
		v90 = a0.wrapping_add(304u64);
		v91 = (((base_on(&v89, (v90 as u64)) as u64)) as *const u32).read_unaligned();
		v92 = (v91 == 0u32);
		if v92 {
			v95 = (((base_on(&v89, (a0.wrapping_add(352u64) as u64)) as u64)) as *const u32).read_unaligned();
			v97 = bsl_r(v89, splat(if ((v95 == 4294967295u32)) { u32::MAX } else { 0 }), splat(if v92 { u32::MAX } else { 0 }));
			v100 = v97;
			break 'b3;
		} else {
			v100 = splat(if v92 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	v102 = orr_r(v87, v100);
	v103 = and_r(v12, v102);
	v104 = bic_r(v12, v103);
	v105 = any(&v104);
	if v105 {
		'b10: {
			v107 = v74;
			v108 = and_r(v104, v107);
			v109 = any(&v108);
			if v109 {
				v112 = (((v90 as u64)) as *const u32).read_unaligned();
				if ((v112 == 0u32)) {
					v120 = orr_r(v103, v108);
					v116 = v120;
					break 'b10;
				} else {
					if v109 {
						'b19: {
							v123 = a0.wrapping_add(280u64);
							v124 = (((v123 as u64)) as *const u64).read_unaligned();
							if ((((((v124.wrapping_shr(0u64 as u32) as u32)) & 15u32)) < 16u32)) {
								v131 = (((v123 as u64)) as *const u64).read_unaligned();
								v139 = lda_u64(add64(v58, splat64(((648u32.wrapping_add(8u32.wrapping_mul(((((v131.wrapping_shr(0u64 as u32) as u32)) & 15u32)))) as u64)) as u64)), v108);
								v142 = v139;
								break 'b19;
							} else {
								v142 = splat64(0u64 as u64);
								break 'b19;
							}
						}
						v144 = eq64(v142, splat64(0u64 as u64));
						v145 = and_r(v108, v144);
						v146 = orr_r(v103, v145);
						v147 = bic_r(v108, v146);
						v148 = any(&v147);
						if v148 {
							v151 = lda_u32(add64(v58, splat64(632u64 as u64)), v147);
							(((v85 as u64)) as *mut u32).write_unaligned(3u32);
							v153 = a0.wrapping_add(344u64);
							v155 = v142;
							(((v153 as u64)) as *mut u64).write_unaligned((l64(mul64(shr64(add64(add64(v155, mul64(splat64(4u64 as u64), add64(cat_w(v151, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)))[last(&v147)] as u64));
							v164 = i353b3e71095f28a5(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v147, a0, 0u32);
							v177 = lda_u32(add64(v58, add64(v142, cat_w(mul_r(splat(4u32 as u32), and_r(splat(((((((((((v164 as u64)) as i64)) as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) as u32), v151)), R([vdupq_n_u32(0); 1])))), v147);
							(((v81 as u64)) as *mut u32).write_unaligned((words1(v177)[last(&v147)] as u32));
							(((v83 as u64)) as *mut u32).write_unaligned(0u32);
							v180 = orr_r(v146, v147);
							v116 = v180;
							break 'b10;
						} else {
							v116 = v146;
							break 'b10;
						}
					} else {
						v116 = v103;
						break 'b10;
					}
				}
			} else {
				v116 = v103;
				break 'b10;
			}
		}
		v117 = bic_r(v104, v116);
		v118 = any(&v117);
		if v118 {
			'b20: {
				v183 = (((v90 as u64)) as *const u32).read_unaligned();
				v184 = (v183 != 0u32);
				if v184 {
					v187 = i6853fc3ce62ac7e9(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v117, a0, a1);
					v188 = ceq_r(v187, R([vdupq_n_u32(0); 1]));
					v191 = v188;
					break 'b20;
				} else {
					v191 = splat(if v184 { u32::MAX } else { 0 });
					break 'b20;
				}
			}
			'b25: {
				v192 = v191;
				v193 = and_r(v117, v192);
				v194 = any(&v193);
				if v194 {
					v196 = (((v81 as u64)) as *const u32).read_unaligned();
					(((v83 as u64)) as *mut u32).write_unaligned(v196);
					v198 = orr_r(v116, v193);
					v201 = v198;
					break 'b25;
				} else {
					v201 = v116;
					break 'b25;
				}
			}
			v202 = bic_r(v117, v201);
			v203 = any(&v202);
			if v203 {
				v205 = id4e6561ea306c1cb(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v202, splat64(a0 as u64), v51);
				v206 = v205;
				v207 = and_r(v202, v206);
				v208 = orr_r(v201, v207);
				v209 = bic_r(v202, v208);
				v210 = any(&v209);
				if v210 {
					v213 = (((v90 as u64)) as *const u32).read_unaligned();
					if ((v213 == 0u32)) {
						return ;
					} else {
						if v210 {
							(v221, v222) = (v209, splat(0u32 as u32));
							'l34: loop {
								'b39: {
									v223 = any(&v221);
									if v223 {
										'b40: {
											v225 = (((v90 as u64)) as *const u32).read_unaligned();
											v226 = clt_r(v222, splat(v225 as u32));
											v228 = and_r(v226, clt_r(v222, v72));
											v229 = v228;
											v230 = and_r(v221, v229);
											v231 = any(&v230);
											if v231 {
												v236 = lda_u8(add64(v60, cat_w(v222, R([vdupq_n_u32(0); 1]))), v230);
												v237 = v236;
												v239 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
												v246 = bsl_r(v230, ceq_r(v237, and_r((lo::<1, 2>(shrv64(splat64(v239 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v222), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v228);
												v249 = v246;
												break 'b40;
											} else {
												v249 = v228;
												break 'b40;
											}
										}
										v250 = v249;
										v251 = and_r(v221, v250);
										v252 = any(&v251);
										if v252 {
											v255 = bsl_r(v251, add_r(v222, splat(1u32 as u32)), v222);
											v256 = bic_r(v251, v208);
											(v221, v222) = (v256, v255);
											continue 'l34;
										} else {
											(v259, v260, v261) = (v209, 0u32, v208);
											break 'b39;
										}
									} else {
										(v259, v260, v261) = (v209, 0u32, v208);
										break 'b39;
									}
								}
								'l39: loop {
									'b47: {
										v262 = any(&v259);
										if v262 {
											'b48: {
												v268 = (v260 < 2u32);
												if v268 {
													v271 = (((v90 as u64)) as *const u32).read_unaligned();
													v273 = bsl_r(v259, clt_r(v222, splat(v271 as u32)), splat(if v268 { u32::MAX } else { 0 }));
													v276 = v273;
													break 'b48;
												} else {
													v276 = splat(if v268 { u32::MAX } else { 0 });
													break 'b48;
												}
											}
											v277 = v276;
											v278 = and_r(v259, v277);
											v279 = any(&v278);
											if v279 {
												'b58: {
													v281 = (v260 == 1u32);
													if v281 {
														v284 = (((v90 as u64)) as *const u32).read_unaligned();
														v286 = bsl_r(v278, splat(if ((v284 == 1u32)) { u32::MAX } else { 0 }), splat(if v281 { u32::MAX } else { 0 }));
														v289 = v286;
														break 'b58;
													} else {
														v289 = splat(if v281 { u32::MAX } else { 0 });
														break 'b58;
													}
												}
												'b68: {
													v291 = and_r(v289, ne64(v62, splat64(0u64 as u64)));
													v294 = and_r(v291, cne_r(v64, splat(2u32 as u32)));
													v295 = and_r(v278, v294);
													v296 = any(&v295);
													if v296 {
														v299 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
														v303 = ia0a74b207867a644(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v295, v62, splat(((((v299.wrapping_shr(0u64 as u32) as u32)) & 15u32)) as u32));
														v305 = ne64(v303, splat64(0u64 as u64));
														v306 = and_r(v295, v305);
														v307 = any(&v306);
														if v307 {
															'b73: {
																v314 = fla((cx.fp as u64).wrapping_add(6400), 8);
																v315 = i353b3e71095f28a5(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v306, a0, 0u32);
																v316 = fla((cx.fp as u64).wrapping_add(6656), 8);
																v317 = (l64(v303)[first(&v306) & 15] as u64);
																v319 = eq64(v303, splat64(v317 as u64));
																v320 = bic_r(v306, v319);
																v321 = any(&v320);
																if v321 {
																	ie564ac4fb69f97a8(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v306, v303, splat64(v315 as u64));
																	v325 = fla((cx.fp as u64).wrapping_add(10240), 8);
																	cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(10240), &v306, 8);
																	break 'b73;
																} else {
																	ib82ce47e77774709(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v306, v317, v315);
																	v329 = fla((cx.fp as u64).wrapping_add(10240), 8);
																	cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(10240), &v306, 8);
																	break 'b73;
																}
															}
															cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(6656), &v306, 8);
															(((v85 as u64)) as *mut u32).write_unaligned(5u32);
															v334 = a0.wrapping_add(340u64);
															v336 = add64(v303, splat64(136u64 as u64));
															v338 = sub64(v336, v62);
															(((v334 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(({ let w0 = l64(v338); let w1 = l64(splat64((1i64 as i64) as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)) / ((w1[j] as i64))) as u64))) }))))[last(&v306)] as u32));
															v342 = ld_u32(((cx.fp as u64).wrapping_add(6400)) as *const u8, iota(0), 8);
															(((v81 as u64)) as *mut u32).write_unaligned((words1(v342)[last(&v306)] as u32));
															v344 = fla((cx.fp as u64).wrapping_add(6404), 8);
															v345 = ld_u32(((cx.fp as u64).wrapping_add(6404)) as *const u8, iota(0), 8);
															(((v83 as u64)) as *mut u32).write_unaligned((words1(v345)[last(&v306)] as u32));
															v347 = orr_r(v261, v306);
															v310 = v347;
															break 'b68;
														} else {
															v310 = v261;
															break 'b68;
														}
													} else {
														v310 = v261;
														break 'b68;
													}
												}
												'b75: {
													v311 = bic_r(v278, v310);
													v312 = any(&v311);
													if v312 {
														v349 = fla((cx.fp as u64).wrapping_add(8704), 80);
														cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(512), &v311, 80);
														v351 = fla((cx.fp as u64).wrapping_add(8768), 80);
														v352 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(8768)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
														v353 = v352;
														v354 = bic_r(v311, v353);
														v355 = ld_u64(((cx.fp as u64).wrapping_add(8704)) as *const u8, iota(0), 80);
														v357 = lda_u32(add64(v355, splat64(36u64 as u64)), v354);
														v358 = bsl_r(v354, v357, splat(0u32 as u32));
														(v365, v366, v367) = (v311, 0u32, v310);
														'l74: loop {
															v368 = any(&v365);
															if v368 {
																v371 = clt_r(splat(v366 as u32), v358);
																v372 = and_r(v365, v371);
																v373 = any(&v372);
																if v373 {
																	'b84: {
																		v376 = i6b94e8ae66fa8f3c(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v372, v51, v366);
																		v378 = lda_u32(add64(v376, splat64(0u64 as u64)), v372);
																		v380 = lda_u32(add64(v376, splat64(4u64 as u64)), v372);
																		v381 = (v260 == 0u32);
																		if v381 {
																			v384 = ceq_r(v380, splat(2u32 as u32));
																			v385 = v384;
																			v386 = and_r(v372, v385);
																			v387 = (((base_on(&v386, (v90 as u64)) as u64)) as *const u32).read_unaligned();
																			v390 = and_r(and_r(v384, cge_r(v378, splat(v387 as u32))), splat(1));
																			v400 = v390;
																			break 'b84;
																		} else {
																			v392 = ceq_r(v380, splat(0u32 as u32));
																			v393 = v392;
																			v394 = and_r(v372, v393);
																			v395 = (((base_on(&v394, (v90 as u64)) as u64)) as *const u32).read_unaligned();
																			v398 = and_r(and_r(v392, ceq_r(v378, splat(v395 as u32))), splat(1));
																			v400 = v398;
																			break 'b84;
																		}
																	}
																	v401 = cne_r(v400, R([vdupq_n_u32(0); 1]));
																	(v403, v404, v405) = (v372, 0u32, v401);
																	'l85: loop {
																		'b90: {
																			v406 = any(&v403);
																			if v406 {
																				'b91: {
																					v417 = (((v90 as u64)) as *const u32).read_unaligned();
																					v418 = (v404 < v417);
																					if v418 {
																						v421 = bsl_r(v403, v405, splat(if v418 { u32::MAX } else { 0 }));
																						v424 = v421;
																						break 'b91;
																					} else {
																						v424 = splat(if v418 { u32::MAX } else { 0 });
																						break 'b91;
																					}
																				}
																				v425 = v424;
																				v426 = and_r(v403, v425);
																				v427 = any(&v426);
																				if v427 {
																					v429 = add64(v376, splat64(8u64 as u64));
																					v433 = lda_u16(add64(v429, splat64(((2u32.wrapping_mul(v404) as u64)) as u64)), v426);
																					v434 = v433;
																					v436 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																					v443 = bsl_r(v426, ceq_r(v434, splat(((((v436.wrapping_shr(((4u32.wrapping_mul(v404) as u64)) as u32) as u32)) & 15u32)) as u32)), v405);
																					v444 = bic_r(v426, v367);
																					v445 = any(&v444);
																					if v445 {
																						v448 = v404.wrapping_add(1u32);
																						(v403, v404, v405) = (v444, v448, v443);
																						continue 'l85;
																					} else {
																						v408 = v443;
																						break 'b90;
																					}
																				} else {
																					v408 = v405;
																					break 'b90;
																				}
																			} else {
																				v408 = v405;
																				break 'b90;
																			}
																		}
																		'b98: {
																			v409 = bic_r(v372, v367);
																			v411 = ceq_r(v408, R([vdupq_n_u32(0); 1]));
																			v412 = and_r(v409, v411);
																			v413 = bic_r(v409, v412);
																			v414 = bic_r(v413, v367);
																			v415 = any(&v414);
																			if v415 {
																				if v381 {
																					(((v85 as u64)) as *mut u32).write_unaligned(4u32);
																					i06d7a8ff9b15b1b2(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v414, splat64(a0 as u64), v376);
																					v459 = orr_r(v367, v414);
																					v453 = v459;
																					break 'b98;
																				} else {
																					if v415 {
																						'b109: {
																							if v415 {
																								v484 = (((v90 as u64)) as *const u32).read_unaligned();
																								if ((0u32 < v484)) {
																									(v464, v465) = (splat64(2611923443488327891u64 as u64), 0u32);
																									'l110: loop {
																										v466 = i353b3e71095f28a5(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v414, a0, v465);
																										v468 = i2748db4f2d84bf73(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v414, v58, 0u32, v464, splat64(((v466 as u64)) as u64));
																										if v415 {
																											v490 = v465.wrapping_add(1u32);
																											if v415 {
																												v493 = (((v90 as u64)) as *const u32).read_unaligned();
																												if ((v490 < v493)) {
																													(v464, v465) = (v468, v490);
																													continue 'l110;
																												} else {
																													v470 = v468;
																													break 'b109;
																												}
																											} else {
																												v470 = v468;
																												break 'b109;
																											}
																										} else {
																											v470 = v468;
																											break 'b109;
																										}
																									}
																								} else {
																									v470 = splat64(2611923443488327891u64 as u64);
																									break 'b109;
																								}
																							} else {
																								v470 = splat64(2611923443488327891u64 as u64);
																								break 'b109;
																							}
																						}
																						v471 = i7d51b1de771b419d(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v414, v58, 0u32, v366, v470);
																						(((v85 as u64)) as *mut u32).write_unaligned(1u32);
																						(((a0.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v366);
																						(((v81 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(shr64(v471, (32u64 as u32) % 64))))[last(&v414)] as u32));
																						v478 = (((v81 as u64)) as *const u32).read_unaligned();
																						(((v83 as u64)) as *mut u32).write_unaligned((words1(add_r(splat(v478 as u32), (lo::<1, 2>(v471))))[last(&v414)] as u32));
																						v482 = orr_r(v367, v414);
																						v453 = v482;
																						break 'b98;
																					} else {
																						v453 = v367;
																						break 'b98;
																					}
																				}
																			} else {
																				v453 = v367;
																				break 'b98;
																			}
																		}
																		v454 = bic_r(v372, v453);
																		v455 = any(&v454);
																		if v455 {
																			v499 = v366.wrapping_add(1u32);
																			(v365, v366, v367) = (v454, v499, v453);
																			continue 'l74;
																		} else {
																			v361 = v453;
																			break 'b75;
																		}
																	}
																} else {
																	v361 = v367;
																	break 'b75;
																}
															} else {
																v361 = v367;
																break 'b75;
															}
														}
													} else {
														v361 = v310;
														break 'b75;
													}
												}
												v362 = bic_r(v278, v361);
												v363 = any(&v362);
												if v363 {
													v502 = v260.wrapping_add(1u32);
													(v259, v260, v261) = (v362, v502, v361);
													continue 'l39;
												} else {
													v264 = v361;
													break 'b47;
												}
											} else {
												v264 = v261;
												break 'b47;
											}
										} else {
											v264 = v261;
											break 'b47;
										}
									}
									v265 = bic_r(v209, v264);
									v266 = any(&v265);
									if v266 {
										v506 = ceq_r(v222, splat(0u32 as u32));
										v507 = and_r(v265, v506);
										v508 = orr_r(v264, v507);
										v509 = bic_r(v265, v508);
										v510 = any(&v509);
										if v510 {
											(v515, v516, v517) = (v509, v66, v68);
											'l57: loop {
												'b65: {
													v518 = any(&v515);
													if v518 {
														v526 = clt_r(v516, v517);
														v527 = and_r(v515, v526);
														v528 = any(&v527);
														if v528 {
															v532 = R(core::array::from_fn(|r| vshlq_u32(add_r(v516, v517).0[r], vdupq_n_s32(-1))));
															v533 = i9fdbec1cc15c7387(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v527, splat64(a0 as u64), v51, v532, v222);
															v535 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v533.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
															v536 = and_r(v527, v535);
															v537 = bic_r(v527, v535);
															v539 = bsl_r(v536, add_r(v532, splat(1u32 as u32)), v516);
															v540 = bsl_r(v537, v532, v517);
															v541 = bic_r(v527, v508);
															(v515, v516, v517) = (v541, v539, v540);
															continue 'l57;
														} else {
															break 'b65;
														}
													} else {
														break 'b65;
													}
												}
												(((v85 as u64)) as *mut u32).write_unaligned(0u32);
												(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned((words1(v222)[last(&v509)] as u32));
												(((v81 as u64)) as *mut u32).write_unaligned((words1(v516)[last(&v509)] as u32));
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
}

/// `po_term`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4984335b1d5e0c67(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: u32, a4: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	'b3: {
		v1 = k;
		v11 = lda_u64(a1, v1);
		v12 = add64(a1, splat64(24u64 as u64));
		v13 = lda_u64(v12, v1);
		v14 = add64(a1, splat64(32u64 as u64));
		v15 = lda_u64(v14, v1);
		v16 = lda_u64(v12, v1);
		v17 = lda_u64(v14, v1);
		v18 = ifc416965e1e640f3(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a0, v16, v17, a2);
		v19 = i3c6346163956d741(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a0, v11, v13, v15, v18, splat(a3 as u32));
		sta_u64(a4, v1, splat64((0i64 as i64) as u64));
		v22 = ceq_r(v19, splat(4294967295u32 as u32));
		v23 = and_r(v1, v22);
		v24 = bic_r(v1, v23);
		v25 = any(&v24);
		if v25 {
			v27 = lda_u64(v12, v24);
			v29 = i8ebad91bd8cedca5(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v24, a0, v27, cat_w(v19, R([vdupq_n_u32(0); 1])), a4);
			v30 = bsl_r(v24, v29, splat(0u32 as u32));
			v33 = v30;
			break 'b3;
		} else {
			v33 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v33;
}

/// `member_kills_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a00b41e6cf76f88(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v1: R<1>;
	let mut v8: bool;
	let mut v10: u32;
	let mut v12: u32;
	let mut v14: u64;
	let mut v16: u32;
	let mut v23: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: u32;
	'b3: {
		v1 = k;
		v8 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v10 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v12 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		if v8 {
			v16 = v10.wrapping_sub(v12);
			v23 = v16;
			break 'b3;
		} else {
			v18 = ia474086ddcad27ba(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v14);
			v20 = (((v14.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v21 = v18.wrapping_sub(v20);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `consolidate_encsum_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a2160c6ecd44551(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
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
	let mut v76: R<1>;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v104: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: R<2>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(73728);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(16u32) as u32), a28);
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
			ia4a9fecaf9073612(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v62, v65, true);
			v110 = fla((cx.fp as u64).wrapping_add(76800), 216);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(76800), &v95, 216);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v95, 216);
			v114 = ld_u32(((cx.fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v115 = fla((cx.fp as u64).wrapping_add(33792), 64);
			v116 = v62.wrapping_add(4u64);
			v117 = (((v116 as u64)) as *const u32).read_unaligned();
			v118 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v117);
			v119 = fla((cx.fp as u64).wrapping_add(35840), 64);
			i6ffc1a6bd12ee7a2(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v118, v114);
			v121 = fla((cx.fp as u64).wrapping_add(59904), 64);
			cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(59904), &v95, 64);
			cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v95, 64);
			v124 = (((v116 as u64)) as *const u32).read_unaligned();
			v125 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v124);
			v126 = fla((cx.fp as u64).wrapping_add(38144), 104);
			v128 = (((v62.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v129 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v128);
			v130 = fla((cx.fp as u64).wrapping_add(56832), 64);
			cpyb((cx.fp as u64).wrapping_add(56832), (cx.fp as u64).wrapping_add(33792), &v95, 64);
			v132 = ld_u64(((cx.fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
			v134 = lda_u32(add64(v132, splat64(4u64 as u64)), v95);
			v135 = fla((cx.fp as u64).wrapping_add(41472), 104);
			ifce23d0a78fa5d15(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, splat64(v129 as u64), v107, v134);
			v137 = fla((cx.fp as u64).wrapping_add(82944), 104);
			cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(82944), &v95, 104);
			cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(41472), &v95, 104);
			v140 = fla((cx.fp as u64).wrapping_add(44800), 360);
			i4170ecba9aa0f519(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v107, v115, splat64(v125 as u64), v126);
			v142 = fla((cx.fp as u64).wrapping_add(89088), 360);
			cpyb((cx.fp as u64).wrapping_add(44800), (cx.fp as u64).wrapping_add(89088), &v95, 360);
			i5d276b70f95b9524(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v140, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `probe_may`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ab05b1564d504e0(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v8: R<1>;
	let mut v12: R<1>;
	let mut v22: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: u32;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v46: u32;
	let mut v50: R<1>;
	let mut v55: R<2>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: u64;
	let mut v64: u32;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v36: R<1>;
	let mut v74: bool;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v76: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v99: u64;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v111: u32;
	let mut v114: i64;
	let mut v115: u32;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v126: R<2>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v147: u32;
	let mut v143: R<2>;
	let mut v127: R<1>;
	let mut v129: R<2>;
	let mut v130: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v162: u32;
	let mut v137: R<2>;
	let mut v138: u32;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v139: i64;
	let mut v141: R<2>;
	let mut v153: u32;
	let mut v156: u32;
	v8 = k;
	v12 = R([vdupq_n_u32(0); 1]);
	v22 = false;
	v23 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v8, a0, a1);
	v24 = add64(v23, splat64(432u64 as u64));
	v26 = lda_u32(add64(v24, splat64(24u64 as u64)), v8);
	(v28, v29, v30, v31) = (v8, 0u32, v12, splat(if v22 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v32 = any(&v28);
			if v32 {
				v40 = clt_r(splat(v29 as u32), v26);
				v41 = and_r(v28, v40);
				v42 = any(&v41);
				if v42 {
					v46 = 64u32.wrapping_add(v29.wrapping_mul(16u32));
					v50 = lda_u32(add64(v24, splat64(((v46.wrapping_add(4u32) as u64)) as u64)), v41);
					v55 = lda_u64(add64(v23, splat64(((400u32.wrapping_add(8u32.wrapping_mul(v29)) as u64)) as u64)), v41);
					v58 = lda_u32(add64(v24, splat64(((v46 as u64)) as u64)), v41);
					v60 = cne_r(and_r(v58, splat(16u32 as u32)), splat(0u32 as u32));
					v61 = v60;
					v62 = and_r(v41, v61);
					v63 = a0.wrapping_add(304u64);
					v64 = (((base_on(&v62, (v63 as u64)) as u64)) as *const u32).read_unaligned();
					v66 = and_r(v60, ceq_r(v50, splat(v64 as u32)));
					v68 = and_r(v66, ne64(v55, splat64(0u64 as u64)));
					(v71, v72, v73) = (v41, 0u32, v68);
					'l7: loop {
						'b12: {
							v74 = any(&v71);
							if v74 {
								v87 = and_r(clt_r(splat(v72 as u32), v50), v73);
								v88 = and_r(v71, v87);
								v89 = any(&v88);
								if v89 {
									v96 = lda_u8(add64(v24, splat64(((v46.wrapping_add(8u32).wrapping_add(v72) as u64)) as u64)), v88);
									v97 = v96;
									v99 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
									v106 = bsl_r(v88, ceq_r(v97, splat(((((v99.wrapping_shr(((4u32.wrapping_mul(v72) as u64)) as u32) as u32)) & 15u32)) as u32)), v73);
									v107 = bic_r(v88, v30);
									v108 = any(&v107);
									if v108 {
										v111 = v72.wrapping_add(1u32);
										(v71, v72, v73) = (v107, v111, v106);
										continue 'l7;
									} else {
										v76 = v106;
										break 'b12;
									}
								} else {
									v76 = v73;
									break 'b12;
								}
							} else {
								v76 = v73;
								break 'b12;
							}
						}
						'b19: {
							v77 = bic_r(v41, v30);
							v79 = ceq_r(v76, R([vdupq_n_u32(0); 1]));
							v80 = and_r(v77, v79);
							v81 = bic_r(v77, v80);
							v82 = bic_r(v81, v30);
							v83 = any(&v82);
							if v83 {
								'b22: {
									v114 = i353b3e71095f28a5(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v82, a0, 0u32);
									v115 = (((v63 as u64)) as *const u32).read_unaligned();
									if ((v115 > 1u32)) {
										'b27: {
											if v83 {
												v147 = (((v63 as u64)) as *const u32).read_unaligned();
												if ((0u32 < v147)) {
													(v137, v138) = (splat64(2611923443488327891u64 as u64), 0u32);
													'l28: loop {
														v139 = i353b3e71095f28a5(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v82, a0, v138);
														v141 = i9396a7b51992598c(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v82, 0u64, 0u32, v137, ((v139 as u64)));
														if v83 {
															v153 = v138.wrapping_add(1u32);
															if v83 {
																v156 = (((v63 as u64)) as *const u32).read_unaligned();
																if ((v153 < v156)) {
																	(v137, v138) = (v141, v153);
																	continue 'l28;
																} else {
																	v143 = v141;
																	break 'b27;
																}
															} else {
																v143 = v141;
																break 'b27;
															}
														} else {
															v143 = v141;
															break 'b27;
														}
													}
												} else {
													v143 = splat64(2611923443488327891u64 as u64);
													break 'b27;
												}
											} else {
												v143 = splat64(2611923443488327891u64 as u64);
												break 'b27;
											}
										}
										v144 = i9396a7b51992598c(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v82, 0u64, 0u32, v143, 24301u64);
										v145 = v144;
										v126 = v145;
										break 'b22;
									} else {
										v126 = splat64(v114 as u64);
										break 'b22;
									}
								}
								v127 = lo::<1, 2>(v55);
								v129 = i5a040fc981a5d854(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v82, 0u64, 0u32, v126);
								v130 = i95b4ee27c2e2c592(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v82, v23, v127, v129);
								v132 = ceq_r(v130, splat(0u32 as u32));
								v133 = and_r(v82, v132);
								v134 = bsl_r(v133, splat(if false { u32::MAX } else { 0 }), v31);
								v135 = orr_r(v30, v133);
								(v119, v120) = (v135, v134);
								break 'b19;
							} else {
								(v119, v120) = (v30, v31);
								break 'b19;
							}
						}
						v121 = bic_r(v41, v119);
						v122 = any(&v121);
						if v122 {
							v162 = v29.wrapping_add(1u32);
							(v28, v29, v30, v31) = (v121, v162, v119, v120);
							continue 'l1;
						} else {
							(v34, v35) = (v119, v120);
							break 'b6;
						}
					}
				} else {
					(v34, v35) = (v30, v31);
					break 'b6;
				}
			} else {
				(v34, v35) = (v30, v31);
				break 'b6;
			}
		}
		v36 = bic_r(v8, v34);
		return bsl_r(v36, splat(if true { u32::MAX } else { 0 }), v35);
	}
}

/// `wave_seed_open_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ae0210cb368767b(cx: Cx) {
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
	i7f0549948c060b72(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `atoms_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b373dcc1e498b9e(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v106: R<1>;
	v3 = k;
	v8 = R([vdupq_n_u32(0); 1]);
	v17 = 0u32;
	v18 = lda_u64(a0, v3);
	v19 = add64(a0, splat64(8u64 as u64));
	v20 = lda_u32(v19, v3);
	v24 = lda_u32(add64(v18, cat_w(add_r(v20, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
	v25 = lda_u64(a0, v3);
	v26 = lda_u32(v19, v3);
	v30 = lda_u32(add64(v25, cat_w(add_r(v26, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
	v31 = add_r(v24, v30);
	v32 = lda_u64(a0, v3);
	v33 = lda_u32(v19, v3);
	v37 = lda_u32(add64(v32, cat_w(add_r(v33, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
	v38 = lda_u32(v19, v3);
	v39 = add_r(v38, splat(80u32 as u32));
	v42 = and_r(v39, splat(((!7u32)) as u32));
	v43 = lda_u64(a0, v3);
	v46 = lda_u32(add64(v43, cat_w(v39, R([vdupq_n_u32(0); 1]))), v3);
	v49 = add_r(v42, mul_r(v46, splat((8i64 as i32) as u32)));
	v51 = lo::<1, 2>(shr64(a2, (32u64 as u32) % 64));
	v53 = and_r((lo::<1, 2>(a2)), v37);
	(v55, v56, v57, v58) = (v3, v53, splat(v17 as u32), v8);
	'l1: loop {
		'b6: {
			v59 = lda_u64(a0, v55);
			v61 = add_r(v49, mul_r(splat(8u32 as u32), v56));
			v64 = lda_u32(add64(v59, cat_w(v61, R([vdupq_n_u32(0); 1]))), v55);
			v66 = ceq_r(v64, splat(0u32 as u32));
			v67 = and_r(v55, v66);
			v68 = bsl_r(v67, splat(4294967295u32 as u32), v57);
			v69 = orr_r(v58, v67);
			v70 = bic_r(v55, v69);
			v71 = any(&v70);
			if v71 {
				'b7: {
					v73 = sub_r(v64, splat(1u32 as u32));
					v74 = lda_u64(a0, v70);
					v78 = lda_u32(add64(v74, cat_w(add_r(v61, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v70);
					v79 = ceq_r(v78, v51);
					v81 = and_r(v79, cge_r(v73, v24));
					v83 = and_r(v81, clt_r(v73, v31));
					v84 = v83;
					v85 = and_r(v70, v84);
					v86 = any(&v85);
					if v86 {
						v95 = i8e4d0e0f270f0c5e(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v85, a0, sub_r(v73, v24), a1);
						v96 = bsl_r(v85, v95, v83);
						v99 = v96;
						break 'b7;
					} else {
						v99 = v83;
						break 'b7;
					}
				}
				v100 = v99;
				v101 = and_r(v70, v100);
				v102 = bsl_r(v101, v73, v68);
				v103 = orr_r(v69, v101);
				(v89, v90) = (v103, v102);
				break 'b6;
			} else {
				(v89, v90) = (v69, v68);
				break 'b6;
			}
		}
		v91 = bic_r(v55, v89);
		v92 = any(&v91);
		if v92 {
			v106 = and_r(add_r(v56, splat(1u32 as u32)), v37);
			if v92 {
				(v55, v56, v57, v58) = (v91, v106, v90, v89);
				continue 'l1;
			} else {
				return v90;
			}
		} else {
			return v90;
		}
	}
}

/// `ch_step_arg`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b4de4c0540cebda(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v15: u32;
	let mut v16: R<1>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: u32;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: i64;
	let mut v52: R<1>;
	'b3: {
		v1 = k;
		v15 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v16 = i966b5fad17084b58(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v1, a0, v15, a4);
		v17 = fla((cx.fp as u64).wrapping_add(23808), 80);
		i3df9b4e76860e29d(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v1, a0, v16);
		v19 = fla((cx.fp as u64).wrapping_add(35840), 80);
		cpyb((cx.fp as u64).wrapping_add(23808), (cx.fp as u64).wrapping_add(35840), &v1, 80);
		v21 = i26e9ce21d8745fce(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v1, v17, a4, splat(2u32 as u32));
		v22 = i966b5fad17084b58(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v1, a0, v15, a4);
		i3df9b4e76860e29d(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v1, a0, v22);
		cpyb((cx.fp as u64).wrapping_add(23808), (cx.fp as u64).wrapping_add(35840), &v1, 80);
		v25 = i26e9ce21d8745fce(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v1, v17, a4, splat(3u32 as u32));
		v26 = add_r(a5, splat(1u32 as u32));
		v27 = i49516e9e395aec8e(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a0, a2, a3, v21, v25);
		v28 = ceq_r(v26, v27);
		v29 = v28;
		v30 = and_r(v1, v29);
		v31 = any(&v30);
		if v31 {
			v33 = i966b5fad17084b58(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v30, a0, v15, a4);
			v34 = fla((cx.fp as u64).wrapping_add(16128), 80);
			i3df9b4e76860e29d(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v30, a0, v33);
			v36 = fla((cx.fp as u64).wrapping_add(28160), 80);
			cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v30, 80);
			v38 = i26e9ce21d8745fce(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v30, v34, a4, splat(4u32 as u32));
			v40 = (((a1.wrapping_add(440u64) as u64)) as *const u32).read_unaligned();
			v43 = bsl_r(v30, eq64(v38, splat64(((v40 as i64)) as u64)), v28);
			v46 = v43;
			break 'b3;
		} else {
			v46 = v28;
			break 'b3;
		}
	}
	v47 = v46;
	v48 = bic_r(v1, v47);
	v49 = ((-1i64 as i32) as i64);
	v52 = i7c51b1ea873b4b8e(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a0, a2, a3, v21, v25, bsl_w(v48, cat_w(a5, R([vdupq_n_u32(0); 1])), splat64(v49 as u64)));
	return v52;
}

/// `one_chunk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b5a4faf4d8cc5f2(cx: Cx, k: R<1>, a0: u32) -> u32 {
	let mut v0: R<1>;
	let mut v6: bool;
	let mut v18: u32;
	let mut v8: u32;
	let mut v12: u32;
	let mut v9: u32;
	let mut v10: bool;
	let mut v13: u32;
	let mut v23: u32;
	let mut v35: u32;
	let mut v28: u32;
	'b3: {
		v0 = k;
		v6 = (a0 > 1u32);
		if v6 {
			v18 = a0;
			break 'b3;
		} else {
			v18 = 1u32;
			break 'b3;
		}
	}
	'b7: {
		if ((1u32 < v18)) {
			v8 = 0u32;
			'l6: loop {
				v9 = v8.wrapping_add(1u32);
				v10 = any(&v0);
				if v10 {
					'b15: {
						v23 = 1u32.wrapping_shl(v9 as u32);
						if v6 {
							v28 = a0;
							break 'b15;
						} else {
							v28 = 1u32;
							break 'b15;
						}
					}
					if ((v23 < v28)) {
						v8 = v9;
						continue 'l6;
					} else {
						v12 = v9;
						break 'b7;
					}
				} else {
					v12 = v9;
					break 'b7;
				}
			}
		} else {
			v12 = 0u32;
			break 'b7;
		}
	}
	'b14: {
		v13 = v12.wrapping_add(2u32);
		if ((v13 > 4u32)) {
			v35 = v13;
			break 'b14;
		} else {
			v35 = 4u32;
			break 'b14;
		}
	}
	return v35;
}

/// `wave_join_write_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b5af8b101c6759c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v14: R<1>;
	let mut v56: u32;
	let mut v60: u64;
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
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v141: u32;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v151: u64;
	let mut v152: u32;
	let mut v153: u64;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v173: u32;
	let mut v175: u32;
	let mut v176: u64;
	let mut v177: u64;
	let mut v179: u64;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v190: u32;
	let mut v191: u64;
	let mut v194: u64;
	let mut v195: bool;
	let mut v198: u32;
	let mut v199: u64;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v204: R<1>;
	let mut v205: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v208: u64;
	let mut v209: u32;
	let mut v210: u64;
	let mut v211: u32;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v215: R<1>;
	let mut v216: u32;
	let mut v217: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v220: u32;
	let mut v221: u64;
	let mut v222: u32;
	let mut v223: u64;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v231: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v250: R<1>;
	let mut v253: u32;
	let mut v254: u64;
	let mut v255: u64;
	let mut v256: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: bool;
	let mut v266: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v278: u32;
	let mut v279: u64;
	let mut v280: u64;
	let mut v281: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v295: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v298: u32;
	let mut v299: u64;
	let mut v300: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: bool;
	let mut v310: u32;
	let mut v311: u64;
	let mut v312: u64;
	let mut v313: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v322: R<1>;
	v14 = k;
	v56 = 0u32;
	v60 = 0u64;
	v63 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a3 as u64)) as *const u32).read_unaligned();
	v67 = (cx.fp as u64).wrapping_add(7936);
	v68 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v70 = (cx.fp as u64).wrapping_add(44032);
	core::ptr::copy((v70 as u64) as *const u8, (v68 as u64) as *mut u8, 176);
	core::ptr::copy((v68 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	v73 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v14, a5, a3, a27);
	if ((v73 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v77 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v14, a5, a3, v73);
			v81 = a1.wrapping_add((((v73.wrapping_mul(v63) as u64)).wrapping_mul(4u64)));
			v84 = a2.wrapping_add(((v73.wrapping_mul(v65) as u64)));
			v90 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v91 = a4.wrapping_add(v90);
			v92 = a5.wrapping_add(v90);
			v95 = add_r(splat(a27.wrapping_sub(v77).wrapping_mul(16u32) as u32), a28);
			v100 = (((v91.wrapping_add((((0u32.wrapping_add(v66) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v95, splat(v100 as u32));
			v102 = v101;
			v103 = bic_r(v14, v102);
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
		v113 = and_r(v14, v112);
		v114 = bic_r(v14, v113);
		v115 = any(&v114);
		if v115 {
			v127 = (((v81.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v128 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v114, v67, v127);
			v130 = (((v81.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v131 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v114, v67, v130);
			v133 = (((v131.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v137 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v133 as u32), v95), splat(3u32 as u32))));
			v140 = ld_u32((0u64.wrapping_add((v131 as u64))) as *const u8, ix_on(v114, v137), 1);
			v141 = (((v84 as u64)) as *const u32).read_unaligned();
			v144 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v140.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(2u32 as u32));
			v145 = and_r(v114, v144);
			v146 = orr_r(v113, v145);
			v147 = bic_r(v114, v146);
			v148 = any(&v147);
			if v148 {
				v151 = v81.wrapping_add(20u64);
				v152 = (((v151 as u64)) as *const u32).read_unaligned();
				v153 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v147, v67, v152);
				v154 = i851cf85990411c7e(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v147, v128, v153, v131, v95, v141, 2u32);
				v156 = ceq_r(v154, splat(4294967295u32 as u32));
				v157 = and_r(v147, v156);
				v158 = orr_r(v146, v157);
				v159 = bic_r(v147, v158);
				v160 = any(&v159);
				if v160 {
					'b17: {
						v163 = (cx.fp as u64).wrapping_add(21248);
						v164 = v81.wrapping_add(24u64);
						v165 = (((v164 as u64)) as *const u32).read_unaligned();
						v166 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v159, v67, v165);
						v168 = (((v81.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v169 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v159, v67, v168);
						v171 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v173 = (((v84.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v175 = (((v81.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
						v176 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v159, v67, v175);
						v177 = (cx.fp as u64).wrapping_add(23040);
						idaa67baeb7248e54(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v159, v81, v166, v169, 8u32, v171, v173, v176);
						v179 = (cx.fp as u64).wrapping_add(30720);
						core::ptr::copy((v179 as u64) as *const u8, (v177 as u64) as *mut u8, 56);
						core::ptr::copy((v177 as u64) as *const u8, (v163 as u64) as *mut u8, 56);
						v182 = ie5978937455a7d8a(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v159, v128, v131, v95, v141);
						v183 = v182;
						v184 = and_r(v159, v183);
						v185 = bic_r(v159, v183);
						v186 = any(&v184);
						if v186 {
							v190 = (((v81.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v191 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v184, v67, v190);
							v194 = v191;
							break 'b17;
						} else {
							v194 = v60;
							break 'b17;
						}
					}
					'b20: {
						v195 = any(&v185);
						if v195 {
							v198 = (((v81.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v199 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v185, v67, v198);
							v200 = bsl_w(v185, splat64(v199 as u64), splat64(v194 as u64));
							v203 = v200;
							break 'b20;
						} else {
							v203 = splat64(v194 as u64);
							break 'b20;
						}
					}
					v204 = and_r(v140, splat(268435455u32 as u32));
					v205 = v81.wrapping_add(8u64);
					v206 = (((v205 as u64)) as *const u32).read_unaligned();
					v207 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v159, v67, v206);
					v208 = v81.wrapping_add(12u64);
					v209 = (((v208 as u64)) as *const u32).read_unaligned();
					v210 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v159, v67, v209);
					v211 = (((v151 as u64)) as *const u32).read_unaligned();
					v212 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v159, v67, v211);
					v213 = (((v164 as u64)) as *const u32).read_unaligned();
					v214 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v159, v67, v213);
					v215 = i17cac87b851d1a36(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v159, v67, v128, v207, v210, v212, v214, v163, v131, v95, v154, 2u32);
					v216 = (((v205 as u64)) as *const u32).read_unaligned();
					v217 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v159, v67, v216);
					v218 = (((v208 as u64)) as *const u32).read_unaligned();
					v219 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v159, v67, v218);
					v220 = (((v151 as u64)) as *const u32).read_unaligned();
					v221 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v159, v67, v220);
					v222 = (((v164 as u64)) as *const u32).read_unaligned();
					v223 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v159, v67, v222);
					v224 = i0719a6fc3a587735(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v159, splat64(v67 as u64), splat64(v128 as u64), splat64(v217 as u64), splat64(v219 as u64), splat64(v221 as u64), splat64(v223 as u64), splat64(v163 as u64), splat64(v131 as u64), v95, v154, 2u32, v203, v204);
					v225 = add_r(v204, v224);
					(v227, v228) = (v159, v225);
					'l21: loop {
						'b26: {
							v229 = any(&v227);
							if v229 {
								v240 = clt_r(v228, add_r(v204, v215));
								v241 = and_r(v227, v240);
								v242 = any(&v241);
								if v242 {
									ie5dbecbf21aba421(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v241, v203, v228);
									v246 = bic_r(v241, v158);
									v247 = any(&v246);
									if v247 {
										v250 = add_r(v228, splat(1u32 as u32));
										(v227, v228) = (v246, v250);
										continue 'l21;
									} else {
										break 'b26;
									}
								} else {
									break 'b26;
								}
							} else {
								break 'b26;
							}
						}
						'b33: {
							v231 = ceq_r(v182, R([vdupq_n_u32(0); 1]));
							v233 = and_r(v231, cne_r(v224, splat(0u32 as u32)));
							v234 = v233;
							v235 = and_r(v159, v234);
							v236 = any(&v235);
							if v236 {
								v253 = (((v164 as u64)) as *const u32).read_unaligned();
								v254 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v235, v67, v253);
								v255 = v254.wrapping_add(328u64);
								v256 = { let a = [(v255 as u64); 16]; let xs = words1(v224); let ys = [0; 16]; let b = bits(&v235); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
								v259 = clt_r(add_r(v256, v224), v256);
								v260 = and_r(v235, v259);
								v261 = any(&v260);
								if v261 {
									{ let b = bits(&v260); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v255.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
									break 'b33;
								} else {
									break 'b33;
								}
							} else {
								break 'b33;
							}
						}
						'b36: {
							if v236 {
								v269 = id07be0ff93ff6936(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v235, v128, v154);
								v270 = bsl_r(v235, v269, v233);
								v273 = v270;
								break 'b36;
							} else {
								v273 = v233;
								break 'b36;
							}
						}
						'b41: {
							v274 = v273;
							v275 = and_r(v159, v274);
							v276 = any(&v275);
							if v276 {
								v278 = (((v164 as u64)) as *const u32).read_unaligned();
								v279 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v275, v67, v278);
								v280 = v279.wrapping_add(376u64);
								v281 = { let a = [(v280 as u64); 16]; let xs = words1(v224); let ys = [0; 16]; let b = bits(&v275); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
								v284 = clt_r(add_r(v281, v224), v281);
								v285 = and_r(v275, v284);
								v286 = any(&v285);
								if v286 {
									{ let b = bits(&v285); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v280.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
									break 'b41;
								} else {
									break 'b41;
								}
							} else {
								break 'b41;
							}
						}
						'b44: {
							v289 = v231;
							v290 = and_r(v159, v289);
							v291 = bic_r(v159, v289);
							v292 = any(&v290);
							if v292 {
								v298 = (((v151 as u64)) as *const u32).read_unaligned();
								v299 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v290, v67, v298);
								v300 = ie46ea2690d26a92e(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v290, v67, v128, v299, v163, v131, v95, v154);
								v303 = v300;
								break 'b44;
							} else {
								v303 = splat(v56 as u32);
								break 'b44;
							}
						}
						v304 = bsl_r(v291, splat(0u32 as u32), v303);
						v306 = cne_r(v304, splat(0u32 as u32));
						v307 = and_r(v159, v306);
						v308 = any(&v307);
						if v308 {
							v310 = (((v164 as u64)) as *const u32).read_unaligned();
							v311 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v307, v67, v310);
							v312 = v311.wrapping_add(336u64);
							v313 = { let a = [(v312 as u64); 16]; let xs = words1(v304); let ys = [0; 16]; let b = bits(&v307); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
							v316 = clt_r(add_r(v313, v304), v313);
							v317 = and_r(v307, v316);
							v318 = any(&v317);
							if v318 {
								{ let b = bits(&v317); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v312.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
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
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `sk_group_remove`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4be1b21a38fa8356(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u32, a3: u64, a4: u32, a5: u32, a6: R<1>, a7: u32, a8: u64) {
	let mut v8: R<1>;
	let mut v31: u64;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: u32;
	let mut v41: u32;
	let mut v48: u64;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v56: u64;
	let mut v65: u32;
	let mut v68: u32;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<2>;
	let mut v91: u64;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v99: R<2>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v110: R<2>;
	let mut v111: u64;
	let mut v113: R<2>;
	let mut v116: R<1>;
	let mut v119: R<2>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v127: R<1>;
	let mut v128: u64;
	let mut v130: R<1>;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v135: R<2>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v181: bool;
	let mut v160: R<2>;
	let mut v162: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v165: R<1>;
	let mut v189: u64;
	let mut v191: R<2>;
	let mut v192: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v200: R<1>;
	let mut v205: R<1>;
	v8 = k;
	v31 = (l64(a1)[first(&v8) & 15] as u64);
	v33 = eq64(a1, splat64(v31 as u64));
	v34 = bic_r(v8, v33);
	v35 = any(&v34);
	if v35 {
		v37 = a4.wrapping_add(40u32);
		v41 = (((a3.wrapping_add(((v37.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v41 == 0u32)) {
			return ;
		} else {
			v48 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
			if ((v48 != 3u64)) {
				'b11: {
					v52 = ceq_r(a6, splat(0u32 as u32));
					v53 = and_r(v8, v52);
					v54 = any(&v53);
					if v54 {
						i4571d6617978498b(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v53, a0, a1, a2, a3, a4, a5, 0u32, v41);
						break 'b11;
					} else {
						break 'b11;
					}
				}
				return ;
			} else {
				'b12: {
					v56 = (((a0 as u64)) as *const u64).read_unaligned();
					if ((v56 < ((v41 as u64)))) {
						v65 = (v56 as u32);
						v68 = v65;
						break 'b12;
					} else {
						v68 = v41;
						break 'b12;
					}
				}
				(v70, v71) = (v8, a6);
				'l13: loop {
					'b18: {
						v72 = any(&v70);
						if v72 {
							v81 = clt_r(v71, splat(v68 as u32));
							v82 = and_r(v70, v81);
							v83 = any(&v82);
							if v83 {
								'b23: {
									v86 = i81512ac59792c70b(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v82, a3, v37, v71, 1u32);
									v88 = lo::<1, 2>(v86);
									v89 = i93e3afbe4ca11029(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v82, a1, splat(a2 as u32), v88);
									v90 = fla((cx.fp as u64).wrapping_add(16128), 80);
									v91 = (l64(a1)[first(&v82) & 15] as u64);
									v93 = eq64(a1, splat64(v91 as u64));
									v94 = bic_r(v82, v93);
									v95 = any(&v94);
									if v95 {
										if02084b0c9ea7b5f(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v82, a1, v89);
										v99 = fla((cx.fp as u64).wrapping_add(28160), 80);
										cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v82, 80);
										break 'b23;
									} else {
										i3df9b4e76860e29d(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v82, v91, v89);
										v103 = fla((cx.fp as u64).wrapping_add(28160), 80);
										cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v82, 80);
										break 'b23;
									}
								}
								v106 = i26e9ce21d8745fce(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v82, v90, v88, splat(a5 as u32));
								v110 = i5a040fc981a5d854(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v82, 0u64, 0u32, v106);
								v111 = a0.wrapping_add(336u64);
								v113 = v110;
								v116 = lo::<1, 2>(and_r(shr64(v113, (8u64 as u32) % 64), splat64(255u64 as u64)));
								v119 = add64(splat64(v111 as u64), mul64(cat_w(v116, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
								v122 = eq64(and_r(v113, splat64(1u64 as u64)), splat64(0u64 as u64));
								v123 = bic_r(v82, v122);
								{ let a = at(0u64.wrapping_add((v111 as u64)), v116, 4); let xs = words1(sub_r(R([vdupq_n_u32(0); 1]), bsl_r(v123, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32)))); let ys = [0; 16]; let b = bits(&v82); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
								v128 = a0.wrapping_add(51536u64);
								v130 = lo::<1, 2>(shr64(v113, (56u64 as u32) % 64));
								v132 = orr_r(shl64(v113, (8u64 as u32) % 64), splat64(128u64 as u64));
								(v134, v135, v136) = (v82, v132, splat(0u32 as u32));
								'l25: loop {
									'b34: {
										v137 = any(&v134);
										if v137 {
											v154 = eq64(and_r(v135, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
											v155 = and_r(v134, v154);
											v156 = any(&v155);
											if v156 {
												v160 = bsl_w(v155, shl64(v135, (1u64 as u32) % 64), v135);
												v162 = bsl_r(v155, add_r(v136, splat(1u32 as u32)), v136);
												(v134, v135, v136) = (v155, v160, v162);
												continue 'l25;
											} else {
												break 'b34;
											}
										} else {
											break 'b34;
										}
									}
									v139 = add_r(v136, splat(1u32 as u32));
									v140 = mul_r(v130, splat(32u32 as u32));
									v142 = clt_r(v139, splat(32u32 as u32));
									v143 = bic_r(v82, v142);
									ic744efc049a18da6(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v82, add64(splat64(v128 as u64), mul64(cat_w(sub_r(add_r(v140, bsl_r(v143, splat(32u32 as u32), v139)), splat(1u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))));
									if v83 {
										v165 = add_r(v71, splat(a7 as u32));
										(v70, v71) = (v82, v165);
										continue 'l13;
									} else {
										break 'b18;
									}
								}
							} else {
								break 'b18;
							}
						} else {
							break 'b18;
						}
					}
					'b24: {
						v76 = ceq_r(a6, splat(0u32 as u32));
						v77 = and_r(v8, v76);
						v78 = any(&v77);
						if v78 {
							(((a0 as u64)) as *mut u64).write_unaligned(v56.wrapping_sub(((v68 as u64))));
							break 'b24;
						} else {
							break 'b24;
						}
					}
					'b31: {
						if ((v68 != 0u32)) {
							(v179, v180) = (v8, a6);
							'l30: loop {
								v181 = any(&v179);
								if v181 {
									v184 = clt_r(v180, splat(256u32 as u32));
									v185 = and_r(v179, v184);
									v186 = any(&v185);
									if v186 {
										'b43: {
											v189 = a0.wrapping_add(80u64);
											v191 = add64(splat64(v189 as u64), cat_w(v180, R([vdupq_n_u32(0); 1])));
											v192 = ld_u8((0u64.wrapping_add((v189 as u64))) as *const u8, ix_on(v185, v180), 1);
											v195 = cle_r(v192, splat(32u32 as u32));
											v196 = and_r(v185, v195);
											v197 = any(&v196);
											if v197 {
												v200 = i1f70f5be9a0f5927(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v196, a0, v180);
												{ let i = words1(v180); stj_u8(v196, v200, |j| ((0u64.wrapping_add((v189 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												break 'b43;
											} else {
												break 'b43;
											}
										}
										if v186 {
											v205 = add_r(v180, splat(a7 as u32));
											(v179, v180) = (v185, v205);
											continue 'l30;
										} else {
											break 'b31;
										}
									} else {
										break 'b31;
									}
								} else {
									break 'b31;
								}
							}
						} else {
							break 'b31;
						}
					}
					return ;
				}
			}
		}
	} else {
		i6ab48fae8474d589(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, a0, v31, a2, a3, a4, a5, a6, a7, a8);
		return ;
	}
}

/// `k0_pass_count_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c01f3c6b5a234e9(cx: Cx) {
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
	i185ac672b9c6657b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_head_write_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c1d8ebbec25c32f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v63: R<2>;
	let mut v65: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v120: R<1>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<1>;
	let mut v136: u64;
	let mut v137: R<2>;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: u64;
	let mut v144: u32;
	let mut v147: u32;
	let mut v149: u32;
	let mut v152: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 16], &v57, 176);
				v65 = (l64(v63)[first(&v57) & 15] as u64);
				v66 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v65);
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
			if v58 {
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
										v116 = bsl_r(v57, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v57, ceq_r(v118, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v57, v108);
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
							v131 = bic_r(v57, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 16], &v109, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = (l64(v137)[first(&v109) & 15] as u64);
								v142 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v109, v141, v140);
								v144 = (((v142.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v147 = v144;
								break 'b25;
							} else {
								v147 = v42;
								break 'b25;
							}
						}
						v149 = (words1(bsl_r(v131, splat(0u32 as u32), splat(v147 as u32)))[first(&v57) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v86, a3, v149);
						if v58 {
							v152 = v79.wrapping_add(1u32);
							if v58 {
								if ((v152 < v45)) {
									v79 = v152;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_xval`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c2e2194ed9bf6cf(cx: Cx, k: R<1>, a0: u64, a1: u32) -> i64 {
	let mut v1: R<1>;
	let mut v10: u64;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: i64;
	let mut v36: i64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v30: u32;
	let mut v34: i64;
	'b3: {
		v1 = k;
		v10 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v13 = (((v10.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 2u32)) {
			v19 = (((v10.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v20 = ib5a13548a0bde686(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v1, a0, v19);
			v36 = v20;
			break 'b3;
		} else {
			v25 = (((v10.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v26 = (v25 as u64);
			v30 = (((v10.wrapping_add(((a1.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
			v34 = (((v26 | (((v30 as u64)).wrapping_shl(32u64 as u32)))) as i64);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}


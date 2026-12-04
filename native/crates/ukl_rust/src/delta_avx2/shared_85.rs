//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `k0_pass_keep_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb846c2c286db7fd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v35: u32;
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
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: u32;
	let mut v145: u32;
	v6 = k;
	v35 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(add64(v61, splat64(0u64 as u64)), v64, splat(0u32 as u32));
					sta_u32(add64(v61, splat64(4u64 as u64)), v64, splat(0u32 as u32));
					sta_u32(add64(v61, splat64(8u64 as u64)), v64, splat(0u32 as u32));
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
					(v77, v78, v79) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v35 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v53, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v53, v119, v78);
								v122 = bsl_r(v53, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v53, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v53, v109);
							if v111 {
								v135 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v110, 176);
								v137 = bsl_r(v110, splat(1u32 as u32), v79);
								v140 = v137;
								break 'b25;
							} else {
								v140 = v79;
								break 'b25;
							}
						}
						v141 = bsl_r(v133, splat(0u32 as u32), v140);
						v142 = (words1(v141)[first(&v53)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v86, a3, v142);
						if v54 {
							v145 = v77.wrapping_add(1u32);
							if v54 {
								if ((v145 < v43)) {
									(v77, v78, v79) = (v145, v108, v141);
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

/// `wv_bound`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb8e0c0ac176456d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<1>, a9: R<1>, a10: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v14: R<1>;
	let mut v15: u32;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v43: u64;
	let mut v44: u32;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v95: u32;
	let mut v99: R<1>;
	let mut v102: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v112: R<1>;
	let mut v115: R<2>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v167: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v178: R<1>;
	let mut v179: R<1>;
	'b3: {
		v2 = k;
		v14 = R([vdupq_n_u32(0); 1]);
		v15 = 0u32;
		v27 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2, a9), 1);
		v28 = ceq_r(v27, splat(6u32 as u32));
		v31 = orr_r(v28, ceq_r(v27, splat(8u32 as u32)));
		v32 = and_r(v2, v31);
		v33 = any(&v32);
		if v33 {
			v35 = i04b301d65c2ac4c8(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v32, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, 0u64, 0u32);
			(v38, v39) = (v32, v35);
			break 'b3;
		} else {
			(v38, v39) = (v14, splat(v15 as u32));
			break 'b3;
		}
	}
	'b8: {
		v40 = bic_r(v2, v38);
		v41 = any(&v40);
		if v41 {
			'b11: {
				v43 = a7.wrapping_add(324u64);
				v44 = (((v43 as u64)) as *const u32).read_unaligned();
				v48 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v44 as u32), a8), splat(0u32 as u32))));
				v51 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v40, v48), 1);
				v52 = i4ce748229fe43cc9(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v40, a1, v51);
				v54 = ceq_r(v52, splat(0u32 as u32));
				v55 = and_r(v40, v54);
				v56 = any(&v55);
				if v56 {
					v61 = ceq_r(v27, splat(3u32 as u32));
					v64 = orr_r(v61, ceq_r(v27, splat(4u32 as u32)));
					v65 = and_r(v55, v64);
					v66 = bsl_r(v65, splat(1u32 as u32), v39);
					v67 = orr_r(v38, v65);
					v68 = bic_r(v55, v67);
					v69 = any(&v68);
					if v69 {
						'b16: {
							v77 = cne_r(v27, splat(1u32 as u32));
							v80 = and_r(v77, cne_r(v27, splat(2u32 as u32)));
							v81 = and_r(v68, v80);
							v82 = any(&v81);
							if v82 {
								v85 = i04b301d65c2ac4c8(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v81, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, 0u64, 0u32);
								v86 = bsl_r(v81, v85, v66);
								v87 = orr_r(v67, v81);
								(v90, v91) = (v87, v86);
								break 'b16;
							} else {
								(v90, v91) = (v67, v66);
								break 'b16;
							}
						}
						v92 = bic_r(v68, v90);
						v93 = any(&v92);
						if v93 {
							v95 = (((v43 as u64)) as *const u32).read_unaligned();
							v99 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v95 as u32), a8), splat(1u32 as u32))));
							v102 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v92, v99), 1);
							v103 = fla(cx.fp as u64 + 9984, 168);
							v104 = fla(cx.fp as u64 + 15360, 168);
							i688060cd7323871a(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v92, a0, a2, v102, a3);
							v106 = fla(cx.fp as u64 + 40448, 168);
							cpy(at((cx.fp as u64 + 15360), iota(0), 168), at((cx.fp as u64 + 40448), iota(0), 168), &v92, 168);
							cpy(at((cx.fp as u64 + 9984), iota(0), 168), at((cx.fp as u64 + 15360), iota(0), 168), &v92, 168);
							v112 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v102), splat(0u32 as u32))));
							v115 = ld_u64((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v92, v112), 1);
							v117 = ia30241e973135ae0(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v92, splat64(a1 as u64), v103, v115, splat64(a7 as u64), a8, a9);
							v118 = bsl_r(v92, v117, v91);
							v119 = orr_r(v90, v92);
							(v72, v73) = (v119, v118);
							break 'b11;
						} else {
							(v72, v73) = (v90, v91);
							break 'b11;
						}
					} else {
						(v72, v73) = (v67, v66);
						break 'b11;
					}
				} else {
					(v72, v73) = (v38, v39);
					break 'b11;
				}
			}
			v74 = bic_r(v40, v72);
			v75 = any(&v74);
			if v75 {
				'b21: {
					v123 = ceq_r(v27, splat(1u32 as u32));
					v124 = and_r(v74, v123);
					v125 = any(&v124);
					if v125 {
						v128 = fla(cx.fp as u64 + 9728, 280);
						i0114e1d132db2539(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v124, a0, a1, a4, a7, a8, a6);
						v130 = fla(cx.fp as u64 + 46080, 280);
						cpy(at((cx.fp as u64 + 9728), iota(0), 280), at((cx.fp as u64 + 46080), iota(0), 280), &v124, 280);
						v132 = i1a1a5d0a3fae03e1(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v124, v128, a9);
						v133 = bsl_r(v124, v132, v73);
						v134 = orr_r(v72, v124);
						(v137, v138) = (v134, v133);
						break 'b21;
					} else {
						(v137, v138) = (v72, v73);
						break 'b21;
					}
				}
				v139 = bic_r(v74, v137);
				v140 = any(&v139);
				if v140 {
					'b26: {
						v143 = ceq_r(v27, splat(2u32 as u32));
						v144 = and_r(v139, v143);
						v145 = any(&v144);
						if v145 {
							v148 = fla(cx.fp as u64 + 18688, 4);
							{ let i = words1(iota(0)); stj_u32(v144, splat(0u32 as u32), |j| (((cx.fp as u64 + 18688)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v150 = fla(cx.fp as u64 + 18944, 4);
							{ let i = words1(iota(0)); stj_u32(v144, splat(0u32 as u32), |j| (((cx.fp as u64 + 18944)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v152 = fla(cx.fp as u64 + 19200, 280);
							i0114e1d132db2539(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v144, a0, a1, a4, a7, a8, a6);
							v154 = fla(cx.fp as u64 + 46080, 280);
							cpy(at((cx.fp as u64 + 19200), iota(0), 280), at((cx.fp as u64 + 46080), iota(0), 280), &v144, 280);
							v156 = idb4fd790d2126a31(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v144, v152, a9, v148, v150);
							v157 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 18688)) as *const u32).add(8 * r))));
							v158 = bsl_r(v144, v157, v138);
							v159 = orr_r(v137, v144);
							(v162, v163) = (v159, v158);
							break 'b26;
						} else {
							(v162, v163) = (v137, v138);
							break 'b26;
						}
					}
					v164 = bic_r(v139, v162);
					v165 = any(&v164);
					if v165 {
						v167 = ceq_r(v27, splat(3u32 as u32));
						v170 = orr_r(v167, ceq_r(v27, splat(4u32 as u32)));
						v171 = and_r(v164, v170);
						v172 = bsl_r(v171, splat(1u32 as u32), v163);
						v173 = orr_r(v162, v171);
						v174 = bic_r(v164, v173);
						v175 = any(&v174);
						if v175 {
							v178 = i04b301d65c2ac4c8(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v174, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, 0u64, 0u32);
							v179 = bsl_r(v174, v178, v172);
							v59 = v179;
							break 'b8;
						} else {
							v59 = v172;
							break 'b8;
						}
					} else {
						v59 = v163;
						break 'b8;
					}
				} else {
					v59 = v138;
					break 'b8;
				}
			} else {
				v59 = v73;
				break 'b8;
			}
		} else {
			v59 = v39;
			break 'b8;
		}
	}
	return v59;
}

/// `chains_finish_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb9c0345b371c75e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v35: u32;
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
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: u32;
	let mut v145: u32;
	v6 = k;
	v35 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(add64(v61, splat64(0u64 as u64)), v64, splat(0u32 as u32));
					sta_u32(add64(v61, splat64(4u64 as u64)), v64, splat(0u32 as u32));
					sta_u32(add64(v61, splat64(8u64 as u64)), v64, splat(0u32 as u32));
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
					(v77, v78, v79) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v35 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v53, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v53, v119, v78);
								v122 = bsl_r(v53, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v53, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v53, v109);
							if v111 {
								v135 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 8], &v110, 176);
								v137 = bsl_r(v110, splat(1u32 as u32), v79);
								v140 = v137;
								break 'b25;
							} else {
								v140 = v79;
								break 'b25;
							}
						}
						v141 = bsl_r(v133, splat(0u32 as u32), v140);
						v142 = (words1(v141)[first(&v53)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v86, a3, v142);
						if v54 {
							v145 = v77.wrapping_add(1u32);
							if v54 {
								if ((v145 < v43)) {
									(v77, v78, v79) = (v145, v108, v141);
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

/// `clif_tape_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc46269106bd4942(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v0)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0)] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0)] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v31 = lda_u32(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
				v33 = ceq_r(v31, splat(17u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = i97054d7aca7b7eed(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v34, a0, a1, a2, a3);
					(v44, v45) = (v34, v41);
					break 'b6;
				} else {
					(v44, v45) = (v5, splat(v10 as u32));
					break 'b6;
				}
			}
			v46 = bic_r(v0, v44);
			v47 = any(&v46);
			if v47 {
				v49 = i0dd05c411d4843c3(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = ib0a2f7288b67bcf2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `consolidate_ranges_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc5d988e12fa2083(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v42: u64;
	let mut v43: u32;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v59: R<2>;
	let mut v63: u32;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v83: u64;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v91: R<2>;
	let mut v95: R<2>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v102: R<2>;
	let mut v106: R<2>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<2>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	'b5: {
		v2 = k;
		v13 = (l64(a0)[first(&v2)] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = (l64(a3)[first(&v2)] as u64);
		v19 = eq64(a3, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			'b6: {
				v24 = fla(cx.fp as u64 + 7424, 216);
				v25 = fla(cx.fp as u64 + 14336, 216);
				v26 = any(&v16);
				if v26 {
					ia791e621683bb86e(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, a1, a2, true);
					v33 = fla(cx.fp as u64 + 59904, 216);
					cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 59904), iota(0), 216), &v2, 216);
					break 'b6;
				} else {
					i2b3da9383f27acc7(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, v13, a1, a2, true);
					v37 = fla(cx.fp as u64 + 59904, 216);
					cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 59904), iota(0), 216), &v2, 216);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v2, 216);
				v41 = fla(cx.fp as u64 + 21248, 64);
				v42 = a1.wrapping_add(4u64);
				v43 = (((v42 as u64)) as *const u32).read_unaligned();
				v44 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, splat(v43 as u32));
				v45 = fla(cx.fp as u64 + 7636, 216);
				v46 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
				v47 = fla(cx.fp as u64 + 23296, 64);
				v48 = (l64(v44)[first(&v2)] as u64);
				v50 = eq64(v44, splat64(v48 as u64));
				v51 = bic_r(v2, v50);
				v52 = any(&v51);
				if v52 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, v44, v46);
					v55 = fla(cx.fp as u64 + 43008, 64);
					cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v2, 64);
					break 'b9;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, v48, v46);
					v59 = fla(cx.fp as u64 + 43008, 64);
					cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v2, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v2, 64);
			v63 = (((v42 as u64)) as *const u32).read_unaligned();
			v64 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, splat(v63 as u32));
			v65 = fla(cx.fp as u64 + 39936, 64);
			cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v2, 64);
			v67 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
			v69 = lda_u32(add64(v67, splat64(8u64 as u64)), v2);
			v71 = cne_r(v69, splat(0u32 as u32));
			v72 = bic_r(v2, v71);
			v73 = any(&v72);
			if v73 {
				'b14: {
					v75 = fla(cx.fp as u64 + 39936, 216);
					cpy(at((cx.fp as u64 + 39936), iota(0), 216), at((cx.fp as u64 + 7424), iota(0), 216), &v72, 216);
					v77 = fla(cx.fp as u64 + 40120, 216);
					v78 = ld_u64(((cx.fp as u64 + 40120)) as *const u8, iota(0), 216);
					v80 = lda_u32(add64(v78, splat64(0u64 as u64)), v72);
					v81 = add_r(v80, splat(8u32 as u32));
					v82 = fla(cx.fp as u64 + 25600, 216);
					v83 = (l64(v24)[first(&v72)] as u64);
					v85 = eq64(v24, splat64(v83 as u64));
					v86 = bic_r(v72, v85);
					v87 = any(&v86);
					if v87 {
						icf1def09089416a1(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v72, v24);
						v91 = fla(cx.fp as u64 + 55808, 216);
						cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v72, 216);
						break 'b14;
					} else {
						icf88c45686046b83(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v72, v83);
						v95 = fla(cx.fp as u64 + 55808, 216);
						cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v72, 216);
						break 'b14;
					}
				}
				'b17: {
					v98 = ld_u32(((cx.fp as u64 + 25600)) as *const u8, iota(0), 216);
					v99 = fla(cx.fp as u64 + 32512, 216);
					if v87 {
						icf1def09089416a1(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v72, v24);
						v102 = fla(cx.fp as u64 + 55808, 216);
						cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v72, 216);
						break 'b17;
					} else {
						icf88c45686046b83(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v72, v83);
						v106 = fla(cx.fp as u64 + 55808, 216);
						cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 55808), iota(0), 216), &v72, 216);
						break 'b17;
					}
				}
				v110 = ld_u32(((cx.fp as u64 + 32512).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v111 = add_r(v98, v110);
				cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v72, 64);
				v113 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
				v115 = lda_u32(add64(v113, splat64(4u64 as u64)), v72);
				v116 = mul_r(v111, v115);
				v118 = cgt_r(v81, v116);
				v119 = bic_r(v72, v118);
				v121 = bsl_r(v72, bsl_r(v119, v116, v81), splat(0u32 as u32));
				v30 = v121;
				break 'b5;
			} else {
				v30 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v28 = i673ff7a41e606898(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v13, a1, a2, v17, a4, a5);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `clif_rel_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc76f91b322d8604(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32, a4: u64) -> R<2> {
	let mut v3: R<1>;
	let mut v10: u32;
	let mut v13: R<1>;
	let mut v18: u32;
	let mut v22: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v31: u32;
	let mut v32: R<1>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: R<1>;
	let mut v119: R<2>;
	'b4: {
		v3 = k;
		v10 = 0u32;
		v13 = R([vdupq_n_u32(0); 1]);
		v18 = (a4 as u32);
		v22 = (((a0.wrapping_add(((a1.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((v22 != 0u64)) as i32)) != (0i64 as i32))) {
			(v38, v39, v40, v41, v42, v43, v44, v45) = (v3, splat(a1 as u32), splat64(0u64 as u64), splat(v10 as u32), splat(v10 as u32), splat(0u32 as u32), splat(0u32 as u32), v13);
			'l3: loop {
				'b7: {
					v46 = add_r(v39, splat(8u32 as u32));
					v49 = ld_u32(base_on(&v38, 0u64.wrapping_add((a0 as u64))), ix_on(v38, v46), 1);
					v50 = add_r(v39, splat(144u32 as u32));
					v53 = ld_u64(base_on(&v38, 0u64.wrapping_add((a0 as u64))), ix_on(v38, v50), 1);
					v54 = bsl_w(v38, v53, v40);
					v56 = and_r(clt_r(a2, v49), splat(1));
					v63 = cne_r(and_r(and_r(v56, and_r(ne64(v54, splat64(0u64 as u64)), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
					v64 = and_r(v38, v63);
					v65 = bic_r(v38, v63);
					v66 = any(&v64);
					if v66 {
						v68 = add_r(v39, splat(4u32 as u32));
						v71 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v64, v68), 1);
						v74 = cne_r(and_r(v71, splat(64u32 as u32)), splat(0u32 as u32));
						v75 = and_r(v64, v74);
						v76 = bic_r(v64, v74);
						v78 = bsl_r(v76, v39, bsl_r(v75, splat(v18 as u32), v41));
						v80 = add_r(v78, (lo::<1, 2>(v54)));
						v81 = add_r(v39, splat(152u32 as u32));
						v84 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v64, v81), 1);
						v85 = add_r(v39, splat(160u32 as u32));
						v88 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v64, v85), 1);
						v90 = and_r(ne64(v84, splat64(0u64 as u64)), splat(1));
						v94 = and_r(and_r(v90, and_r(clt_r(a2, v88), splat(1))), splat(0xff));
						v96 = add_r(v39, (lo::<1, 2>(v84)));
						v99 = cne_r(v94, splat((0i64 as i32) as u32));
						v100 = and_r(v64, v99);
						v101 = bic_r(v64, v99);
						v103 = bsl_r(v101, v80, bsl_r(v100, v96, v42));
						v104 = bsl_r(v64, v103, v39);
						(v107, v108, v109) = (v104, v78, v103);
						break 'b7;
					} else {
						(v107, v108, v109) = (v39, v41, v42);
						break 'b7;
					}
				}
				v110 = bsl_r(v65, v107, v43);
				v111 = bsl_r(v65, v49, v44);
				v112 = orr_r(v45, v65);
				v113 = bic_r(v38, v112);
				v114 = any(&v113);
				if v114 {
					(v38, v39, v40, v41, v42, v43, v44, v45) = (v113, v107, v54, v108, v109, v110, v111, v112);
					continue 'l3;
				} else {
					v117 = sub_r(a2, v111);
					v119 = i4ef9c1740cb09c15(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, add_r(v110, splat(40u32 as u32)), v117, a3);
					v36 = v119;
					break 'b4;
				}
			}
		} else {
			v31 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v32 = sub_r(a2, splat(v31 as u32));
			v34 = ifd23a88e1de045be(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, a1.wrapping_add(40u32), v32, a3);
			v36 = v34;
			break 'b4;
		}
	}
	return v36;
}

/// `replaced_one`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc7b1f50e81f26c1(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<2>, a3: R<1>, a4: u32, a5: u32, a6: R<2>, a7: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: u64;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v52: R<2>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v71: R<1>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: u64;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: u64;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v93: R<2>;
	let mut v97: R<2>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: u64;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: u64;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v192: bool;
	let mut v188: R<1>;
	let mut v236: R<2>;
	let mut v240: R<2>;
	let mut v106: bool;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v244: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v108: R<1>;
	let mut v211: R<2>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v194: R<1>;
	let mut v196: R<2>;
	let mut v250: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v218: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v131: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: bool;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v142: bool;
	let mut v138: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v279: R<2>;
	let mut v280: u64;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: u64;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v291: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v300: R<2>;
	let mut v304: R<2>;
	let mut v382: bool;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v147: R<2>;
	let mut v308: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: bool;
	let mut v293: R<1>;
	let mut v170: R<1>;
	let mut v313: bool;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: bool;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: bool;
	let mut v402: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v403: R<1>;
	let mut v404: bool;
	let mut v455: bool;
	let mut v451: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v333: R<1>;
	let mut v413: bool;
	let mut v409: R<1>;
	let mut v445: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: bool;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v334: R<1>;
	let mut v335: bool;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: bool;
	let mut v475: R<1>;
	let mut v476: R<2>;
	let mut v478: R<1>;
	let mut v479: bool;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v460: R<2>;
	let mut v344: bool;
	let mut v340: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v433: R<1>;
	let mut v434: R<2>;
	let mut v436: R<1>;
	let mut v437: bool;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v418: R<2>;
	let mut v483: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: bool;
	let mut v441: R<1>;
	let mut v364: R<1>;
	let mut v365: R<2>;
	let mut v367: R<1>;
	let mut v368: bool;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v349: R<2>;
	let mut v372: R<1>;
	'b5: {
		v2 = k;
		v18 = (l64(a0)[first(&v2)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v2, v20);
		v22 = (l64(a2)[first(&v2)] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v2, v24);
		v26 = orr_r(v21, v25);
		v27 = (l64(a6)[first(&v2)] as u64);
		v29 = eq64(a6, splat64(v27 as u64));
		v30 = bic_r(v2, v29);
		v31 = orr_r(v26, v30);
		v32 = any(&v31);
		if v32 {
			v34 = add64(a2, splat64(600u64 as u64));
			v35 = lda_u64(v34, v2);
			v37 = cat_w(mul_r(splat(4u32 as u32), a3), R([vdupq_n_u32(0); 1]));
			v41 = lda_u32(add64(a2, add64(v35, v37)), v2);
			v43 = ceq_r(v41, splat((0i64 as i32) as u32));
			v44 = and_r(v2, v43);
			v45 = bic_r(v2, v44);
			v46 = any(&v45);
			if v46 {
				'b10: {
					v52 = lda_u64(v34, v45);
					v56 = lda_u32(add64(a2, add64(v52, v37)), v45);
					v58 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v56.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v59 = and_r(v45, v58);
					v60 = any(&v59);
					if v60 {
						'b11: {
							if ((a1 == 4294967295u32)) {
								break 'b11;
							} else {
								if ((a5 == 0u32)) {
									break 'b11;
								} else {
									if v60 {
										'b26: {
											v78 = fla(cx.fp as u64 + 7680, 368);
											v79 = fla(cx.fp as u64 + 19456, 368);
											v80 = (l64(a0)[first(&v59)] as u64);
											v82 = eq64(a0, splat64(v80 as u64));
											v83 = bic_r(v59, v82);
											v84 = (l64(a2)[first(&v59)] as u64);
											v86 = eq64(a2, splat64(v84 as u64));
											v87 = bic_r(v59, v86);
											v88 = orr_r(v83, v87);
											v89 = any(&v88);
											if v89 {
												i6e39a740dfaa670c(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v59, a0, splat(a1 as u32), a2, a3, splat(a5 as u32));
												v93 = fla(cx.fp as u64 + 62976, 368);
												cpy(at((cx.fp as u64 + 19456), iota(0), 368), at((cx.fp as u64 + 62976), iota(0), 368), &v59, 368);
												break 'b26;
											} else {
												iac10e25997a404e6(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v59, v80, a1, v84, a3, a5);
												v97 = fla(cx.fp as u64 + 62976, 368);
												cpy(at((cx.fp as u64 + 19456), iota(0), 368), at((cx.fp as u64 + 62976), iota(0), 368), &v59, 368);
												break 'b26;
											}
										}
										cpy(at((cx.fp as u64 + 7680), iota(0), 368), at((cx.fp as u64 + 19456), iota(0), 368), &v59, 368);
										v101 = i25140296dd4d1bb7(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v59, v78);
										(v103, v104, v105) = (v59, v101, splat(0u32 as u32));
										'l31: loop {
											'b43: {
												v106 = any(&v103);
												if v106 {
													v114 = cne_r(v104, splat(4294967295u32 as u32));
													v115 = and_r(v103, v114);
													v116 = any(&v115);
													if v116 {
														'b55: {
															v119 = ide6e963de5a95280(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v115, a0, a1, v104, a2, a3, a5);
															v120 = v119;
															v121 = and_r(v115, v120);
															v122 = any(&v121);
															if v122 {
																'b61: {
																	v126 = ne64(a6, splat64(0u64 as u64));
																	v127 = and_r(v121, v126);
																	v128 = any(&v127);
																	if v128 {
																		(v140, v141) = (v127, splat(0u32 as u32));
																		'l60: loop {
																			'b73: {
																				v142 = any(&v140);
																				if v142 {
																					v157 = clt_r(v141, splat(a4 as u32));
																					v158 = and_r(v140, v157);
																					v159 = any(&v158);
																					if v159 {
																						v162 = add_r(a7, v105);
																						v163 = i52680b19c3cd6b6b(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v158, a0, splat(a1 as u32), v104, v141);
																						ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v158, a6, v162, v141, v163);
																						v165 = bic_r(v158, v44);
																						v166 = any(&v165);
																						if v166 {
																							v170 = bsl_r(v165, add_r(v141, splat(1u32 as u32)), v141);
																							(v140, v141) = (v165, v170);
																							continue 'l60;
																						} else {
																							break 'b73;
																						}
																					} else {
																						break 'b73;
																					}
																				} else {
																					break 'b73;
																				}
																			}
																			v144 = bic_r(v127, v44);
																			v145 = add_r(a7, v105);
																			v147 = lda_u64(add64(a6, splat64(600u64 as u64)), v144);
																			sta_u32(add64(a6, add64(v147, cat_w(mul_r(splat(4u32 as u32), v145), R([vdupq_n_u32(0); 1])))), v144, splat((-1i64 as i32) as u32));
																			i7db29b13d53db118(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v144, a6, v145, splat((-1i64 as i32) as u32));
																			break 'b61;
																		}
																	} else {
																		break 'b61;
																	}
																}
																v138 = bsl_r(v121, add_r(v105, splat(1u32 as u32)), v105);
																v131 = v138;
																break 'b55;
															} else {
																v131 = v105;
																break 'b55;
															}
														}
														v132 = bic_r(v115, v44);
														v133 = any(&v132);
														if v133 {
															v173 = i25140296dd4d1bb7(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v132, v78);
															v174 = bsl_r(v132, v173, v104);
															(v103, v104, v105) = (v132, v174, v131);
															continue 'l31;
														} else {
															v108 = v131;
															break 'b43;
														}
													} else {
														v108 = v105;
														break 'b43;
													}
												} else {
													v108 = v105;
													break 'b43;
												}
											}
											v109 = bic_r(v59, v44);
											v110 = bsl_r(v109, v108, splat(0u32 as u32));
											v111 = orr_r(v44, v109);
											(v66, v67) = (v111, v110);
											break 'b10;
										}
									} else {
										(v66, v67) = (v44, splat(0u32 as u32));
										break 'b10;
									}
								}
							}
						}
						v71 = orr_r(v44, v59);
						(v66, v67) = (v71, splat(0u32 as u32));
						break 'b10;
					} else {
						(v66, v67) = (v44, splat(0u32 as u32));
						break 'b10;
					}
				}
				v68 = bic_r(v45, v66);
				v69 = any(&v68);
				if v69 {
					if ((a1 == 4294967295u32)) {
						'b28: {
							v181 = ne64(a6, splat64(0u64 as u64));
							v182 = and_r(v68, v181);
							v183 = any(&v182);
							if v183 {
								(v190, v191) = (v182, splat(0u32 as u32));
								'l27: loop {
									'b39: {
										v192 = any(&v190);
										if v192 {
											v206 = clt_r(v191, splat(a4 as u32));
											v207 = and_r(v190, v206);
											v208 = any(&v207);
											if v208 {
												v211 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v207, a2, a3, v191);
												ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v207, a6, a7, v191, v211);
												v213 = bic_r(v207, v66);
												v214 = any(&v213);
												if v214 {
													v218 = bsl_r(v213, add_r(v191, splat(1u32 as u32)), v191);
													(v190, v191) = (v213, v218);
													continue 'l27;
												} else {
													break 'b39;
												}
											} else {
												break 'b39;
											}
										} else {
											break 'b39;
										}
									}
									v194 = bic_r(v182, v66);
									v196 = lda_u64(add64(a6, splat64(600u64 as u64)), v194);
									sta_u32(add64(a6, add64(v196, cat_w(mul_r(splat(4u32 as u32), a7), R([vdupq_n_u32(0); 1])))), v194, splat((1i64 as i32) as u32));
									i7db29b13d53db118(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v194, a6, a7, splat((1i64 as i32) as u32));
									break 'b28;
								}
							} else {
								break 'b28;
							}
						}
						v188 = bsl_r(v68, splat(1u32 as u32), v67);
						v50 = v188;
						break 'b5;
					} else {
						if v69 {
							'b34: {
								v221 = fla(cx.fp as u64 + 7424, 368);
								v222 = fla(cx.fp as u64 + 19200, 368);
								v223 = (l64(a0)[first(&v68)] as u64);
								v225 = eq64(a0, splat64(v223 as u64));
								v226 = bic_r(v68, v225);
								v227 = (l64(a2)[first(&v68)] as u64);
								v229 = eq64(a2, splat64(v227 as u64));
								v230 = bic_r(v68, v229);
								v231 = orr_r(v226, v230);
								v232 = any(&v231);
								if v232 {
									i6e39a740dfaa670c(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v68, a0, splat(a1 as u32), a2, a3, splat(a5 as u32));
									v236 = fla(cx.fp as u64 + 62976, 368);
									cpy(at((cx.fp as u64 + 19200), iota(0), 368), at((cx.fp as u64 + 62976), iota(0), 368), &v68, 368);
									break 'b34;
								} else {
									iac10e25997a404e6(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v68, v223, a1, v227, a3, a5);
									v240 = fla(cx.fp as u64 + 62976, 368);
									cpy(at((cx.fp as u64 + 19200), iota(0), 368), at((cx.fp as u64 + 62976), iota(0), 368), &v68, 368);
									break 'b34;
								}
							}
							cpy(at((cx.fp as u64 + 7424), iota(0), 368), at((cx.fp as u64 + 19200), iota(0), 368), &v68, 368);
							v244 = i25140296dd4d1bb7(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v68, v221);
							(v246, v247, v248, v249) = (v68, v244, v67, v66);
							'l40: loop {
								'b52: {
									v250 = any(&v246);
									if v250 {
										v258 = cne_r(v247, splat(4294967295u32 as u32));
										v259 = and_r(v246, v258);
										v260 = any(&v259);
										if v260 {
											v263 = ide6e963de5a95280(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v259, a0, a1, v247, a2, a3, a4);
											v264 = v263;
											v265 = and_r(v259, v264);
											v266 = bsl_r(v265, splat(0u32 as u32), v248);
											v267 = orr_r(v249, v265);
											v268 = bic_r(v259, v267);
											v269 = any(&v268);
											if v269 {
												v272 = i25140296dd4d1bb7(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v268, v221);
												v273 = bsl_r(v268, v272, v247);
												(v246, v247, v248, v249) = (v268, v273, v266, v267);
												continue 'l40;
											} else {
												(v252, v253) = (v267, v266);
												break 'b52;
											}
										} else {
											(v252, v253) = (v249, v248);
											break 'b52;
										}
									} else {
										(v252, v253) = (v249, v248);
										break 'b52;
									}
								}
								v254 = bic_r(v68, v252);
								v255 = any(&v254);
								if v255 {
									'b82: {
										if ((a5 > 0u32)) {
											'b74: {
												v279 = fla(cx.fp as u64 + 31232, 368);
												v280 = (l64(a0)[first(&v254)] as u64);
												v282 = eq64(a0, splat64(v280 as u64));
												v283 = bic_r(v254, v282);
												v284 = (l64(a2)[first(&v254)] as u64);
												v286 = eq64(a2, splat64(v284 as u64));
												v287 = bic_r(v254, v286);
												v288 = orr_r(v283, v287);
												v289 = any(&v288);
												if v289 {
													i6e39a740dfaa670c(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v254, a0, splat(a1 as u32), a2, a3, splat(a5 as u32));
													v300 = fla(cx.fp as u64 + 62976, 368);
													cpy(at((cx.fp as u64 + 31232), iota(0), 368), at((cx.fp as u64 + 62976), iota(0), 368), &v254, 368);
													break 'b74;
												} else {
													iac10e25997a404e6(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v254, v280, a1, v284, a3, a5);
													v304 = fla(cx.fp as u64 + 62976, 368);
													cpy(at((cx.fp as u64 + 31232), iota(0), 368), at((cx.fp as u64 + 62976), iota(0), 368), &v254, 368);
													break 'b74;
												}
											}
											cpy(at((cx.fp as u64 + 7424), iota(0), 368), at((cx.fp as u64 + 31232), iota(0), 368), &v254, 368);
											v308 = i25140296dd4d1bb7(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v254, v221);
											(v310, v311, v312) = (v254, v308, splat(0u32 as u32));
											'l79: loop {
												v313 = any(&v310);
												if v313 {
													v316 = cne_r(v311, splat(4294967295u32 as u32));
													v317 = and_r(v310, v316);
													v318 = any(&v317);
													if v318 {
														'b106: {
															v321 = ide6e963de5a95280(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v317, a0, a1, v311, a2, a3, a5);
															v322 = v321;
															v323 = and_r(v317, v322);
															v324 = any(&v323);
															if v324 {
																'b113: {
																	v328 = ne64(a6, splat64(0u64 as u64));
																	v329 = and_r(v323, v328);
																	v330 = any(&v329);
																	if v330 {
																		(v342, v343) = (v329, splat(0u32 as u32));
																		'l112: loop {
																			'b127: {
																				v344 = any(&v342);
																				if v344 {
																					v359 = clt_r(v343, splat(a4 as u32));
																					v360 = and_r(v342, v359);
																					v361 = any(&v360);
																					if v361 {
																						v364 = add_r(a7, v312);
																						v365 = i52680b19c3cd6b6b(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v360, a0, splat(a1 as u32), v311, v343);
																						ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v360, a6, v364, v343, v365);
																						v367 = bic_r(v360, v252);
																						v368 = any(&v367);
																						if v368 {
																							v372 = bsl_r(v367, add_r(v343, splat(1u32 as u32)), v343);
																							(v342, v343) = (v367, v372);
																							continue 'l112;
																						} else {
																							break 'b127;
																						}
																					} else {
																						break 'b127;
																					}
																				} else {
																					break 'b127;
																				}
																			}
																			v346 = bic_r(v329, v252);
																			v347 = add_r(a7, v312);
																			v349 = lda_u64(add64(a6, splat64(600u64 as u64)), v346);
																			sta_u32(add64(a6, add64(v349, cat_w(mul_r(splat(4u32 as u32), v347), R([vdupq_n_u32(0); 1])))), v346, splat((-1i64 as i32) as u32));
																			i7db29b13d53db118(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v346, a6, v347, splat((-1i64 as i32) as u32));
																			break 'b113;
																		}
																	} else {
																		break 'b113;
																	}
																}
																v340 = bsl_r(v323, add_r(v312, splat(1u32 as u32)), v312);
																v333 = v340;
																break 'b106;
															} else {
																v333 = v312;
																break 'b106;
															}
														}
														v334 = bic_r(v317, v252);
														v335 = any(&v334);
														if v335 {
															v375 = i25140296dd4d1bb7(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v334, v221);
															v376 = bsl_r(v334, v375, v311);
															(v310, v311, v312) = (v334, v376, v333);
															continue 'l79;
														} else {
															v293 = v333;
															break 'b82;
														}
													} else {
														v293 = v312;
														break 'b82;
													}
												} else {
													v293 = v312;
													break 'b82;
												}
											}
										} else {
											v291 = i7210e2bd56db7272(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v254, a0, splat(a1 as u32));
											(v379, v380, v381) = (v254, splat(0u32 as u32), splat(0u32 as u32));
											'l70: loop {
												v382 = any(&v379);
												if v382 {
													v385 = clt_r(v380, v291);
													v386 = and_r(v379, v385);
													v387 = any(&v386);
													if v387 {
														'b93: {
															v390 = if95ffba7cba35ed2(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v386, a0, splat(a1 as u32), v380);
															v391 = v390;
															v392 = and_r(v386, v391);
															v393 = any(&v392);
															if v393 {
																'b99: {
																	v397 = ne64(a6, splat64(0u64 as u64));
																	v398 = and_r(v392, v397);
																	v399 = any(&v398);
																	if v399 {
																		(v411, v412) = (v398, splat(0u32 as u32));
																		'l98: loop {
																			'b118: {
																				v413 = any(&v411);
																				if v413 {
																					v428 = clt_r(v412, splat(a4 as u32));
																					v429 = and_r(v411, v428);
																					v430 = any(&v429);
																					if v430 {
																						v433 = add_r(a7, v381);
																						v434 = i52680b19c3cd6b6b(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v429, a0, splat(a1 as u32), v380, v412);
																						ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v429, a6, v433, v412, v434);
																						v436 = bic_r(v429, v252);
																						v437 = any(&v436);
																						if v437 {
																							v441 = bsl_r(v436, add_r(v412, splat(1u32 as u32)), v412);
																							(v411, v412) = (v436, v441);
																							continue 'l98;
																						} else {
																							break 'b118;
																						}
																					} else {
																						break 'b118;
																					}
																				} else {
																					break 'b118;
																				}
																			}
																			v415 = bic_r(v398, v252);
																			v416 = add_r(a7, v381);
																			v418 = lda_u64(add64(a6, splat64(600u64 as u64)), v415);
																			sta_u32(add64(a6, add64(v418, cat_w(mul_r(splat(4u32 as u32), v416), R([vdupq_n_u32(0); 1])))), v415, splat((-1i64 as i32) as u32));
																			i7db29b13d53db118(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v415, a6, v416, splat((-1i64 as i32) as u32));
																			break 'b99;
																		}
																	} else {
																		break 'b99;
																	}
																}
																v409 = bsl_r(v392, add_r(v381, splat(1u32 as u32)), v381);
																v402 = v409;
																break 'b93;
															} else {
																v402 = v381;
																break 'b93;
															}
														}
														v403 = bic_r(v386, v252);
														v404 = any(&v403);
														if v404 {
															v445 = bsl_r(v403, add_r(v380, splat(1u32 as u32)), v380);
															(v379, v380, v381) = (v403, v445, v402);
															continue 'l70;
														} else {
															v293 = v402;
															break 'b82;
														}
													} else {
														v293 = v381;
														break 'b82;
													}
												} else {
													v293 = v381;
													break 'b82;
												}
											}
										}
									}
									'b95: {
										v295 = ne64(a6, splat64(0u64 as u64));
										v296 = and_r(v254, v295);
										v297 = any(&v296);
										if v297 {
											(v453, v454) = (v296, splat(0u32 as u32));
											'l94: loop {
												'b111: {
													v455 = any(&v453);
													if v455 {
														v470 = clt_r(v454, splat(a4 as u32));
														v471 = and_r(v453, v470);
														v472 = any(&v471);
														if v472 {
															v475 = add_r(a7, v293);
															v476 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v471, a2, a3, v454);
															ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v471, a6, v475, v454, v476);
															v478 = bic_r(v471, v252);
															v479 = any(&v478);
															if v479 {
																v483 = bsl_r(v478, add_r(v454, splat(1u32 as u32)), v454);
																(v453, v454) = (v478, v483);
																continue 'l94;
															} else {
																break 'b111;
															}
														} else {
															break 'b111;
														}
													} else {
														break 'b111;
													}
												}
												v457 = bic_r(v296, v252);
												v458 = add_r(a7, v293);
												v460 = lda_u64(add64(a6, splat64(600u64 as u64)), v457);
												sta_u32(add64(a6, add64(v460, cat_w(mul_r(splat(4u32 as u32), v458), R([vdupq_n_u32(0); 1])))), v457, splat((1i64 as i32) as u32));
												i7db29b13d53db118(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v457, a6, v458, splat((1i64 as i32) as u32));
												break 'b95;
											}
										} else {
											break 'b95;
										}
									}
									v451 = bsl_r(v254, add_r(v293, splat(1u32 as u32)), v253);
									v50 = v451;
									break 'b5;
								} else {
									v50 = v253;
									break 'b5;
								}
							}
						} else {
							v50 = v67;
							break 'b5;
						}
					}
				} else {
					v50 = v67;
					break 'b5;
				}
			} else {
				v50 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v48 = ie983c42620301090(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v18, a1, v22, a3, a4, a5, v27, a7);
			v50 = v48;
			break 'b5;
		}
	}
	return v50;
}

/// `phase_enc`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc7c714bce8e5de1(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v6: R<1>;
	let mut v10: u32;
	let mut v19: i64;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v55: R<2>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v65: u64;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v73: R<2>;
	let mut v77: R<2>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<1>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: i64;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v186: bool;
	let mut v176: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v188: R<1>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v208: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v216: bool;
	let mut v370: bool;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: bool;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v256: R<2>;
	let mut v258: R<2>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v285: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v308: R<2>;
	let mut v309: u64;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: u64;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v378: R<2>;
	let mut v380: R<2>;
	let mut v381: R<1>;
	let mut v382: R<2>;
	let mut v383: R<1>;
	let mut v390: R<1>;
	let mut v391: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v398: R<2>;
	let mut v400: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v406: R<2>;
	let mut v408: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v414: R<2>;
	let mut v416: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v422: R<2>;
	let mut v424: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v430: R<2>;
	let mut v432: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v438: R<2>;
	let mut v440: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v447: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v454: R<1>;
	let mut v457: R<1>;
	let mut v458: bool;
	let mut v322: R<2>;
	let mut v326: u64;
	let mut v363: R<1>;
	let mut v462: R<1>;
	let mut v330: R<2>;
	let mut v331: u64;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v339: R<2>;
	let mut v343: u64;
	let mut v347: R<2>;
	let mut v349: R<2>;
	let mut v351: R<2>;
	let mut v353: R<2>;
	let mut v355: R<1>;
	let mut v356: bool;
	let mut v359: R<1>;
	v6 = k;
	v10 = 0u32;
	v19 = 0i64;
	v32 = (l64(a0)[first(&v6)] as u64);
	v34 = eq64(a0, splat64(v32 as u64));
	v35 = bic_r(v6, v34);
	v36 = any(&v35);
	if v36 {
		v38 = add64(a0, splat64(336u64 as u64));
		v39 = lda_u32(v38, v6);
		v40 = bsl_r(v6, { let w0 = words1(a1); let w1 = words1(v39); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v41 = lda_u32(v38, v6);
		v42 = bsl_r(v6, { let w0 = words1(a1); let w1 = words1(v41); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v43 = add64(a0, splat64(248u64 as u64));
		v45 = lda_u64(add64(a0, splat64(216u64 as u64)), v6);
		v46 = i0bd2835c8fa92152(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v6, v43, v45, v40);
		v48 = ceq_r(v46, splat(0u32 as u32));
		v49 = and_r(v6, v48);
		v50 = bic_r(v6, v49);
		v51 = any(&v50);
		if v51 {
			'b7: {
				v55 = fla(cx.fp as u64 + 12544, 32);
				v57 = lda_u32(add64(a0, splat64(320u64 as u64)), v50);
				v59 = ceq_r(v57, splat(2u32 as u32));
				v60 = bic_r(v50, v59);
				v61 = mul_r(v42, splat(128u32 as u32));
				v63 = bsl_r(v60, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v61.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))));
				v64 = fla(cx.fp as u64 + 13568, 32);
				v65 = (l64(v43)[first(&v50)] as u64);
				v67 = eq64(v43, splat64(v65 as u64));
				v68 = bic_r(v50, v67);
				v69 = any(&v68);
				if v69 {
					i2eae2d2092b07f8d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v50, v43, v40, splat(0u32 as u32), v63);
					v73 = fla(cx.fp as u64 + 42496, 32);
					cpy(at((cx.fp as u64 + 13568), iota(0), 32), at((cx.fp as u64 + 42496), iota(0), 32), &v50, 32);
					break 'b7;
				} else {
					i699a9ef568c62170(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v50, v65, v40, 0u32, v63);
					v77 = fla(cx.fp as u64 + 42496, 32);
					cpy(at((cx.fp as u64 + 13568), iota(0), 32), at((cx.fp as u64 + 42496), iota(0), 32), &v50, 32);
					break 'b7;
				}
			}
			'b10: {
				cpy(at((cx.fp as u64 + 12544), iota(0), 32), at((cx.fp as u64 + 13568), iota(0), 32), &v50, 32);
				v81 = fla(cx.fp as u64 + 12560, 32);
				v82 = ld_u32(((cx.fp as u64 + 12560)) as *const u8, iota(0), 32);
				v83 = sub_r(v61, v82);
				v84 = fla(cx.fp as u64 + 12564, 32);
				v85 = ld_u32(((cx.fp as u64 + 12564)) as *const u8, iota(0), 32);
				v86 = add_r(v83, splat(128u32 as u32));
				v88 = clt_r(v85, v86);
				v89 = bic_r(v50, v88);
				v90 = bsl_r(v89, v86, v85);
				v91 = ceq_r(v46, splat(6u32 as u32));
				v92 = i48a31e0a2437571e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v50, a0, v55, splat(0u32 as u32));
				v93 = ia5ee91aa1de8333c(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v50, a0, v55, splat(0u32 as u32), v91);
				v94 = ld_u32(((cx.fp as u64 + 12564)) as *const u8, iota(0), 32);
				v96 = i48a31e0a2437571e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v50, a0, v55, sub_r(v94, splat(1u32 as u32)));
				v97 = ld_u32(((cx.fp as u64 + 12564)) as *const u8, iota(0), 32);
				v99 = ia5ee91aa1de8333c(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v50, a0, v55, sub_r(v97, splat(1u32 as u32)), v91);
				v100 = cgt_r(v83, splat(0u32 as u32));
				v101 = v100;
				v102 = and_r(v50, v101);
				v103 = bic_r(v50, v101);
				v104 = any(&v102);
				if v104 {
					v107 = i48a31e0a2437571e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v102, a0, v55, sub_r(v83, splat(1u32 as u32)));
					v110 = v107;
					break 'b10;
				} else {
					v110 = splat64(v19 as u64);
					break 'b10;
				}
			}
			'b13: {
				v111 = bsl_w(v103, splat64((0i64 as i64) as u64), v110);
				if v104 {
					v114 = ia5ee91aa1de8333c(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v102, a0, v55, sub_r(v83, splat(1u32 as u32)), v91);
					v117 = v114;
					break 'b13;
				} else {
					v117 = splat64(v19 as u64);
					break 'b13;
				}
			}
			v118 = bsl_w(v103, splat64((0i64 as i64) as u64), v117);
			(v120, v121) = (v50, splat(0u32 as u32));
			'l14: loop {
				'b19: {
					v122 = any(&v120);
					if v122 {
						v125 = clt_r(v121, v46);
						v126 = and_r(v120, v125);
						v127 = any(&v126);
						if v127 {
							v130 = fla(cx.fp as u64 + 15360, 48);
							v131 = cat_w(v121, R([vdupq_n_u32(0); 1]));
							v132 = mul64(v131, splat64(8u64 as u64));
							v133 = add64(v130, v132);
							v134 = ibf1386fd0f2e818b(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v126, v121, v92, v93);
							sta_u64(v133, v126, v134);
							v136 = fla(cx.fp as u64 + 16896, 48);
							v137 = add64(v136, v132);
							v138 = lda_u64(v133, v126);
							v139 = ibf1386fd0f2e818b(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v126, v121, v96, v99);
							v140 = ld_u32(((cx.fp as u64 + 12564)) as *const u8, iota(0), 32);
							v141 = ic081386701267437(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v126, v138, v139, v140);
							sta_u64(v137, v126, v141);
							v143 = fla(cx.fp as u64 + 18432, 48);
							sta_u64(add64(v143, v132), v126, splat64((9223372036854775807i64 as i64) as u64));
							v146 = fla(cx.fp as u64 + 19968, 48);
							v147 = add64(v146, v132);
							v148 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
							sta_u64(v147, v126, splat64(v148 as u64));
							v150 = fla(cx.fp as u64 + 21504, 48);
							v151 = add64(v150, v132);
							v152 = ibf1386fd0f2e818b(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v126, v121, v111, v118);
							sta_u64(v151, v126, v152);
							v154 = fla(cx.fp as u64 + 23040, 48);
							v155 = add64(v154, v132);
							sta_u64(v155, v126, splat64(((!0u64)) as u64));
							v158 = fla(cx.fp as u64 + 26112, 48);
							sta_u64(add64(v158, v132), v126, splat64((9223372036854775807i64 as i64) as u64));
							v161 = fla(cx.fp as u64 + 24576, 48);
							sta_u64(add64(v161, v132), v126, splat64(0u64 as u64));
							v164 = fla(cx.fp as u64 + 27648, 48);
							sta_u64(add64(v164, v132), v126, splat64(v148 as u64));
							v167 = fla(cx.fp as u64 + 29184, 24);
							sta_u32(add64(v167, mul64(v131, splat64(4u64 as u64))), v126, splat(0u32 as u32));
							v171 = bic_r(v126, v49);
							v172 = any(&v171);
							if v172 {
								v176 = bsl_r(v171, add_r(v121, splat(1u32 as u32)), v121);
								(v120, v121) = (v171, v176);
								continue 'l14;
							} else {
								(v179, v180, v181, v182, v183, v184, v185) = (v50, v83, splat(if false { u32::MAX } else { 0 }), splat64(v19 as u64), splat64(v19 as u64), v100, splat(v10 as u32));
								break 'b19;
							}
						} else {
							(v179, v180, v181, v182, v183, v184, v185) = (v50, v83, splat(if false { u32::MAX } else { 0 }), splat64(v19 as u64), splat64(v19 as u64), v100, splat(v10 as u32));
							break 'b19;
						}
					} else {
						(v179, v180, v181, v182, v183, v184, v185) = (v50, v83, splat(if false { u32::MAX } else { 0 }), splat64(v19 as u64), splat64(v19 as u64), v100, splat(v10 as u32));
						break 'b19;
					}
				}
				'l19: loop {
					'b26: {
						v186 = any(&v179);
						if v186 {
							v191 = clt_r(v180, v90);
							v192 = and_r(v179, v191);
							v193 = any(&v192);
							if v193 {
								v196 = i48a31e0a2437571e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v192, a0, v55, v180);
								v197 = ia5ee91aa1de8333c(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v192, a0, v55, v180, v91);
								v198 = v196;
								v201 = sub64(v198, v197);
								v202 = eor_r(v196, v197);
								v208 = bsl_r(v192, orr_r(v181, and_r(v91, lt64s(and_r(v202, eor_r(v196, v201)), splat64((0i64 as i64) as u64)))), v181);
								(v211, v212, v213, v214, v215) = (v192, splat(0u32 as u32), v182, v183, v185);
								'l27: loop {
									'b35: {
										v216 = any(&v211);
										if v216 {
											v226 = clt_r(v212, v46);
											v227 = and_r(v211, v226);
											v228 = any(&v227);
											if v228 {
												'b44: {
													v231 = ibf1386fd0f2e818b(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v227, v212, v196, v197);
													v232 = fla(cx.fp as u64 + 18432, 48);
													v233 = cat_w(v212, R([vdupq_n_u32(0); 1]));
													v234 = mul64(v233, splat64(8u64 as u64));
													v235 = add64(v232, v234);
													v236 = lda_u64(v235, v227);
													v238 = lt64s(v231, v236);
													v239 = and_r(v227, v238);
													v240 = bic_r(v227, v238);
													v241 = bsl_w(v239, v231, v213);
													v242 = lda_u64(v235, v240);
													v243 = bsl_w(v240, v242, v241);
													sta_u64(v235, v227, v243);
													v245 = fla(cx.fp as u64 + 19968, 48);
													v246 = add64(v245, v234);
													v247 = lda_u64(v246, v227);
													v249 = lt64s(v247, v231);
													v250 = and_r(v227, v249);
													v251 = bic_r(v227, v249);
													v252 = bsl_w(v250, v231, v214);
													v253 = lda_u64(v246, v251);
													v254 = bsl_w(v251, v253, v252);
													sta_u64(v246, v227, v254);
													v256 = fla(cx.fp as u64 + 29184, 24);
													v258 = add64(v256, mul64(v233, splat64(4u64 as u64)));
													v259 = ceq_r(v184, R([vdupq_n_u32(0); 1]));
													v260 = v259;
													v261 = bic_r(v227, v260);
													v262 = fla(cx.fp as u64 + 21504, 48);
													v263 = add64(v262, v234);
													v264 = lda_u64(v263, v261);
													v267 = orr_r(v259, ne64(v231, v264));
													v268 = and_r(v227, v267);
													v269 = bic_r(v227, v267);
													v271 = bsl_r(v269, splat(0u32 as u32), bsl_r(v268, splat(1u32 as u32), v215));
													v272 = lda_u32(v258, v227);
													sta_u32(v258, v227, add_r(v272, v271));
													sta_u64(v263, v227, v231);
													v276 = fla(cx.fp as u64 + 33536, 16);
													v277 = fla(cx.fp as u64 + 15360, 48);
													v279 = lda_u64(add64(v277, v234), v227);
													v280 = fla(cx.fp as u64 + 16896, 48);
													v282 = lda_u64(add64(v280, v234), v227);
													v283 = fla(cx.fp as u64 + 34048, 16);
													if9ddc1b400822626(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v227, v231, v279, v180, v282);
													v285 = fla(cx.fp as u64 + 41984, 16);
													cpy(at((cx.fp as u64 + 34048), iota(0), 16), at((cx.fp as u64 + 41984), iota(0), 16), &v227, 16);
													cpy(at((cx.fp as u64 + 33536), iota(0), 16), at((cx.fp as u64 + 34048), iota(0), 16), &v227, 16);
													v288 = fla(cx.fp as u64 + 34560, 16);
													v289 = fla(cx.fp as u64 + 23040, 48);
													v290 = add64(v289, v234);
													v291 = lda_u64(v290, v227);
													{ let i = words1(iota(0)); stj_u64(v227, v291, |j| (((cx.fp as u64 + 34560)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
													v293 = fla(cx.fp as u64 + 34568, 16);
													v294 = fla(cx.fp as u64 + 26112, 48);
													v295 = add64(v294, v234);
													v296 = lda_u64(v295, v227);
													{ let i = words1(iota(0)); stj_u64(v227, v296, |j| (((cx.fp as u64 + 34568)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
													v298 = fla(cx.fp as u64 + 35072, 16);
													v299 = fla(cx.fp as u64 + 24576, 48);
													v300 = add64(v299, v234);
													v301 = lda_u64(v300, v227);
													{ let i = words1(iota(0)); stj_u64(v227, v301, |j| (((cx.fp as u64 + 35072)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
													v303 = fla(cx.fp as u64 + 35080, 16);
													v304 = fla(cx.fp as u64 + 27648, 48);
													v305 = add64(v304, v234);
													v306 = lda_u64(v305, v227);
													{ let i = words1(iota(0)); stj_u64(v227, v306, |j| (((cx.fp as u64 + 35080)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
													v308 = fla(cx.fp as u64 + 35584, 16);
													v309 = (l64(v288)[first(&v227)] as u64);
													v311 = eq64(v288, splat64(v309 as u64));
													v312 = bic_r(v227, v311);
													v313 = (l64(v276)[first(&v227)] as u64);
													v315 = eq64(v276, splat64(v313 as u64));
													v316 = bic_r(v227, v315);
													v317 = orr_r(v312, v316);
													v318 = any(&v317);
													if v318 {
														ibf2c3c1a4b20636b(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v227, v288, v276);
														v322 = fla(cx.fp as u64 + 38912, 16);
														cpy(at((cx.fp as u64 + 35584), iota(0), 16), at((cx.fp as u64 + 38912), iota(0), 16), &v227, 16);
														break 'b44;
													} else {
														i5a4d1206dad91b8f(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v227, v309, v313);
														v326 = (cx.fp as u64 + 38912);
														cpy(at((cx.fp as u64 + 35584), iota(0), 16), [(v326 as u64); 8], &v227, 16);
														break 'b44;
													}
												}
												'b47: {
													cpy(at((cx.fp as u64 + 34560), iota(0), 16), at((cx.fp as u64 + 35584), iota(0), 16), &v227, 16);
													v330 = fla(cx.fp as u64 + 36096, 16);
													v331 = (l64(v298)[first(&v227)] as u64);
													v333 = eq64(v298, splat64(v331 as u64));
													v334 = bic_r(v227, v333);
													v335 = orr_r(v334, v316);
													v336 = any(&v335);
													if v336 {
														i9e73e10269ec79ab(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v227, v298, v276);
														v339 = fla(cx.fp as u64 + 38912, 16);
														cpy(at((cx.fp as u64 + 36096), iota(0), 16), at((cx.fp as u64 + 38912), iota(0), 16), &v227, 16);
														break 'b47;
													} else {
														i9acdb452637fa50b(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v227, v331, v313);
														v343 = (cx.fp as u64 + 38912);
														cpy(at((cx.fp as u64 + 36096), iota(0), 16), [(v343 as u64); 8], &v227, 16);
														break 'b47;
													}
												}
												cpy(at((cx.fp as u64 + 35072), iota(0), 16), at((cx.fp as u64 + 36096), iota(0), 16), &v227, 16);
												v347 = ld_u64(((cx.fp as u64 + 34560)) as *const u8, iota(0), 16);
												sta_u64(v290, v227, v347);
												v349 = ld_u64(((cx.fp as u64 + 34568)) as *const u8, iota(0), 16);
												sta_u64(v295, v227, v349);
												v351 = ld_u64(((cx.fp as u64 + 35072)) as *const u8, iota(0), 16);
												sta_u64(v300, v227, v351);
												v353 = ld_u64(((cx.fp as u64 + 35080)) as *const u8, iota(0), 16);
												sta_u64(v305, v227, v353);
												v355 = bic_r(v227, v49);
												v356 = any(&v355);
												if v356 {
													v359 = bsl_r(v355, add_r(v212, splat(1u32 as u32)), v212);
													(v211, v212, v213, v214, v215) = (v355, v359, v243, v254, v271);
													continue 'l27;
												} else {
													(v218, v219, v220) = (v243, v254, v271);
													break 'b35;
												}
											} else {
												(v218, v219, v220) = (v213, v214, v215);
												break 'b35;
											}
										} else {
											(v218, v219, v220) = (v213, v214, v215);
											break 'b35;
										}
									}
									v221 = bic_r(v192, v49);
									v222 = bsl_r(v221, splat(if true { u32::MAX } else { 0 }), v184);
									v223 = any(&v221);
									if v223 {
										v363 = bsl_r(v221, add_r(v180, splat(1u32 as u32)), v180);
										(v179, v180, v181, v182, v183, v184, v185) = (v221, v363, v208, v218, v219, v222, v220);
										continue 'l19;
									} else {
										v188 = v208;
										break 'b26;
									}
								}
							} else {
								v188 = v181;
								break 'b26;
							}
						} else {
							v188 = v181;
							break 'b26;
						}
					}
					(v366, v367, v368, v369) = (v50, splat(0u32 as u32), splat(v10 as u32), splat(v10 as u32));
					'l28: loop {
						v370 = any(&v366);
						if v370 {
							v373 = clt_r(v367, v46);
							v374 = and_r(v366, v373);
							v375 = any(&v374);
							if v375 {
								v378 = fla(cx.fp as u64 + 37376, 104);
								cpy(at((cx.fp as u64 + 37376), iota(0), 104), l64(v43), &v374, 104);
								v380 = fla(cx.fp as u64 + 37412, 104);
								v381 = ld_u32(((cx.fp as u64 + 37412)) as *const u8, iota(0), 104);
								v382 = fla(cx.fp as u64 + 37464, 104);
								v383 = ld_u32(((cx.fp as u64 + 37464)) as *const u8, iota(0), 104);
								v390 = bsl_r(v374, add_r(v381, mul_r(add_r(mul_r(add_r(mul_r(v40, v383), v42), splat(6u32 as u32)), v367), splat(64u32 as u32))), v368);
								v391 = lda_u64(v43, v374);
								v393 = add64(v391, cat_w(v390, R([vdupq_n_u32(0); 1])));
								v394 = fla(cx.fp as u64 + 18432, 48);
								v395 = cat_w(v367, R([vdupq_n_u32(0); 1]));
								v396 = mul64(v395, splat64(8u64 as u64));
								v398 = lda_u64(add64(v394, v396), v374);
								sta_u64(v393, v374, v398);
								v400 = lda_u64(v43, v374);
								v403 = add64(v400, cat_w(add_r(v390, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
								v404 = fla(cx.fp as u64 + 19968, 48);
								v406 = lda_u64(add64(v404, v396), v374);
								sta_u64(v403, v374, v406);
								v408 = lda_u64(v43, v374);
								v411 = add64(v408, cat_w(add_r(v390, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
								v412 = fla(cx.fp as u64 + 23040, 48);
								v414 = lda_u64(add64(v412, v396), v374);
								sta_u64(v411, v374, v414);
								v416 = lda_u64(v43, v374);
								v419 = add64(v416, cat_w(add_r(v390, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
								v420 = fla(cx.fp as u64 + 26112, 48);
								v422 = lda_u64(add64(v420, v396), v374);
								sta_u64(v419, v374, v422);
								v424 = lda_u64(v43, v374);
								v427 = add64(v424, cat_w(add_r(v390, splat(32u32 as u32)), R([vdupq_n_u32(0); 1])));
								v428 = fla(cx.fp as u64 + 24576, 48);
								v430 = lda_u64(add64(v428, v396), v374);
								sta_u64(v427, v374, v430);
								v432 = lda_u64(v43, v374);
								v435 = add64(v432, cat_w(add_r(v390, splat(40u32 as u32)), R([vdupq_n_u32(0); 1])));
								v436 = fla(cx.fp as u64 + 27648, 48);
								v438 = lda_u64(add64(v436, v396), v374);
								sta_u64(v435, v374, v438);
								v440 = lda_u64(v43, v374);
								v443 = add64(v440, cat_w(add_r(v390, splat(56u32 as u32)), R([vdupq_n_u32(0); 1])));
								v444 = fla(cx.fp as u64 + 29184, 24);
								v447 = lda_u32(add64(v444, mul64(v395, splat64(4u64 as u64))), v374);
								v450 = and_r(ceq_r(v367, splat(0u32 as u32)), v188);
								v451 = and_r(v374, v450);
								v452 = bic_r(v374, v450);
								v454 = bsl_r(v452, splat(0u32 as u32), bsl_r(v451, splat(65536u32 as u32), v369));
								sta_u32(v443, v374, orr_r(v447, v454));
								v457 = bic_r(v374, v49);
								v458 = any(&v457);
								if v458 {
									v462 = bsl_r(v457, add_r(v367, splat(1u32 as u32)), v367);
									(v366, v367, v368, v369) = (v457, v462, v390, v454);
									continue 'l28;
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
		} else {
			return ;
		}
	} else {
		ia7d5d2f03f05b0ec(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v32, a1);
		return ;
	}
}

/// `delta_refer`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc866401c427deab(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) {
	let mut v4: R<1>;
	let mut v20: u32;
	let mut v21: u32;
	let mut v29: u32;
	let mut v22: u32;
	let mut v25: u64;
	let mut v26: u32;
	let mut v30: bool;
	let mut v34: u32;
	let mut v35: bool;
	let mut v41: bool;
	let mut v63: u32;
	let mut v43: u32;
	let mut v46: u64;
	let mut v47: u32;
	let mut v51: u64;
	let mut v56: u32;
	let mut v59: u32;
	'b4: {
		v4 = k;
		(((a0.wrapping_add(64u64) as u64)) as *mut u32).write_unaligned(809911634u32);
		if ((0u32 < a2)) {
			(v20, v21) = (0u32, 0u32);
			'l3: loop {
				'b9: {
					v22 = 2u32.wrapping_mul(v20);
					v25 = a1.wrapping_add((((v22 as u64)).wrapping_mul(4u64)));
					v26 = (((v25 as u64)) as *const u32).read_unaligned();
					if ((v26 == 4294967295u32)) {
						v34 = v21;
						break 'b9;
					} else {
						if ((v21 >= 30u32)) {
							v34 = v21;
							break 'b9;
						} else {
							v41 = any(&v4);
							if v41 {
								v43 = 8u32.wrapping_mul(v21);
								v46 = a0.wrapping_add(((72u32.wrapping_add(v43) as u64)));
								v47 = (((v25 as u64)) as *const u32).read_unaligned();
								(((v46 as u64)) as *mut u32).write_unaligned(v47);
								v51 = a0.wrapping_add(((76u32.wrapping_add(v43) as u64)));
								v56 = (((a1.wrapping_add((((v22.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								(((v51 as u64)) as *mut u32).write_unaligned(v56);
								v59 = if any(&v4) { v21.wrapping_add(1u32) } else { v21 };
								v34 = v59;
								break 'b9;
							} else {
								v34 = v21;
								break 'b9;
							}
						}
					}
				}
				v35 = any(&v4);
				if v35 {
					v63 = if any(&v4) { v20.wrapping_add(1u32) } else { v20 };
					if v35 {
						if ((v63 < a2)) {
							(v20, v21) = (v63, v34);
							continue 'l3;
						} else {
							v29 = v34;
							break 'b4;
						}
					} else {
						v29 = v34;
						break 'b4;
					}
				} else {
					v29 = v34;
					break 'b4;
				}
			}
		} else {
			v29 = 0u32;
			break 'b4;
		}
	}
	v30 = any(&v4);
	if v30 {
		(((a0.wrapping_add(68u64) as u64)) as *mut u32).write_unaligned(v29);
		return ;
	} else {
		return ;
	}
}

/// `wave_head_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc952703293a7e92(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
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
	let mut v94: R<1>;
	let mut v99: u32;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v123: R<1>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v132: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v138: u32;
	let mut v142: u32;
	let mut v150: u32;
	let mut v145: u32;
	let mut v152: u32;
	let mut v153: u64;
	let mut v154: u32;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v163: u32;
	let mut v166: u64;
	let mut v167: u32;
	let mut v168: u64;
	let mut v169: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v173: u64;
	let mut v186: u64;
	let mut v187: u32;
	let mut v188: u64;
	let mut v190: u32;
	let mut v192: u32;
	let mut v196: u32;
	let mut v178: u32;
	let mut v204: u32;
	let mut v199: u32;
	let mut v206: u32;
	let mut v207: u64;
	let mut v208: u32;
	let mut v211: u64;
	let mut v212: u32;
	let mut v213: u64;
	let mut v217: u32;
	let mut v220: u64;
	let mut v221: u32;
	let mut v222: u64;
	let mut v223: u64;
	let mut v224: u32;
	let mut v225: u64;
	let mut v227: u64;
	let mut v240: u64;
	let mut v241: u32;
	let mut v242: u64;
	let mut v244: u32;
	let mut v246: u32;
	let mut v250: u32;
	let mut v232: u32;
	let mut v258: u32;
	let mut v253: u32;
	let mut v260: u32;
	let mut v261: u64;
	let mut v262: u32;
	let mut v265: u64;
	let mut v266: u32;
	let mut v267: u64;
	let mut v271: u32;
	let mut v274: u64;
	let mut v275: u32;
	let mut v276: u64;
	let mut v277: u64;
	let mut v278: u32;
	let mut v279: u64;
	let mut v281: u64;
	let mut v294: u64;
	let mut v295: u32;
	let mut v296: u64;
	let mut v298: u32;
	let mut v300: u32;
	let mut v304: u32;
	let mut v286: u32;
	let mut v312: u32;
	let mut v307: u32;
	let mut v314: u32;
	let mut v315: u64;
	let mut v316: u32;
	let mut v319: u64;
	let mut v320: u32;
	let mut v321: u64;
	let mut v325: u32;
	let mut v328: u64;
	let mut v329: u32;
	let mut v330: u64;
	let mut v331: u64;
	let mut v332: u32;
	let mut v333: u64;
	let mut v335: u64;
	let mut v348: u64;
	let mut v349: u32;
	let mut v350: u64;
	let mut v352: u32;
	let mut v354: u32;
	let mut v358: u32;
	let mut v340: u32;
	let mut v366: u32;
	let mut v361: u32;
	let mut v368: u32;
	let mut v369: u64;
	let mut v370: u32;
	let mut v373: u64;
	let mut v374: u32;
	let mut v375: u64;
	let mut v379: u32;
	let mut v382: u64;
	let mut v383: u32;
	let mut v384: u64;
	let mut v385: u64;
	let mut v386: u32;
	let mut v387: u64;
	let mut v389: u64;
	let mut v402: u64;
	let mut v403: u32;
	let mut v404: u64;
	let mut v406: u32;
	let mut v408: u32;
	let mut v412: u32;
	let mut v394: u32;
	let mut v420: u32;
	let mut v415: u32;
	let mut v422: u32;
	let mut v423: u64;
	let mut v424: u32;
	let mut v427: u64;
	let mut v428: u32;
	let mut v429: u64;
	let mut v433: u32;
	let mut v436: u64;
	let mut v437: u32;
	let mut v438: u64;
	let mut v439: u64;
	let mut v440: u32;
	let mut v441: u64;
	let mut v443: u64;
	let mut v456: u64;
	let mut v457: u32;
	let mut v458: u64;
	let mut v460: u32;
	let mut v462: u32;
	let mut v466: u32;
	let mut v448: u32;
	let mut v474: u32;
	let mut v469: u32;
	let mut v476: u32;
	let mut v477: u64;
	let mut v478: u32;
	let mut v481: u64;
	let mut v482: u32;
	let mut v483: u64;
	let mut v487: u32;
	let mut v490: u64;
	let mut v491: u32;
	let mut v492: u64;
	let mut v493: u64;
	let mut v494: u32;
	let mut v495: u64;
	let mut v497: u64;
	let mut v510: u64;
	let mut v511: u32;
	let mut v512: u64;
	let mut v514: u32;
	let mut v516: u32;
	let mut v520: u32;
	let mut v502: u32;
	let mut v523: u32;
	let mut v525: u32;
	let mut v526: u64;
	let mut v527: u32;
	let mut v530: u64;
	let mut v531: u32;
	let mut v532: u64;
	let mut v536: u32;
	let mut v539: u64;
	let mut v540: u32;
	let mut v541: u64;
	let mut v542: u64;
	let mut v543: u32;
	let mut v544: u64;
	let mut v546: u64;
	let mut v551: u32;
	v13 = k;
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (cx.fp as u64 + 7936);
	v67 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v69 = (cx.fp as u64 + 37888);
	{ let f = [(v69 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v67 as u64) as *mut u8, 176); }
	{ let f = [(v67 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v66 as u64) as *mut u8, 176); }
	v72 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v13, a5, a3, a27);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v76 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v13, a5, a3, v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v83 = a2.wrapping_add(((v72.wrapping_mul(v64) as u64)));
			v89 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v94 = add_r(splat(a27.wrapping_sub(v76).wrapping_mul(8u32) as u32), a28);
			v99 = (((v90.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v94, splat(v99 as u32));
			v101 = v100;
			v102 = bic_r(v13, v101);
			v103 = any(&v102);
			if v103 {
				'b8: {
					v106 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v107 = (v106 != 0u32);
					if v107 {
						v122 = splat(if v107 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v118 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v120 = bsl_r(v102, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
						v122 = v120;
						break 'b8;
					}
				}
				v123 = bsl_r(v102, v122, v100);
				v110 = v123;
				break 'b7;
			} else {
				v110 = v100;
				break 'b7;
			}
		}
		v111 = v110;
		v112 = and_r(v13, v111);
		v113 = bic_r(v13, v112);
		v114 = any(&v113);
		if v114 {
			'b15: {
				v125 = v83.wrapping_add(16u64);
				v126 = (((v125 as u64)) as *const u32).read_unaligned();
				if ((((v126.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					'b17: {
						v132 = v80.wrapping_add(52u64);
						v133 = (((v132 as u64)) as *const u32).read_unaligned();
						v134 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v133);
						v136 = (((v134.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v138 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v142 = v136.wrapping_add(128u32.wrapping_mul(v138.wrapping_mul(8u32).wrapping_add(0u32)));
						if v114 {
							v150 = 0u32;
							'l16: loop {
								v152 = (((v80.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
								v153 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v152);
								v154 = 4u32.wrapping_mul(v150);
								v157 = v153.wrapping_add(((344u32.wrapping_add(v154) as u64)));
								v158 = (((v132 as u64)) as *const u32).read_unaligned();
								v159 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v158);
								v163 = (((v159.wrapping_add(((v142.wrapping_add(v154) as u64))) as u64)) as *const u32).read_unaligned();
								(((v157 as u64)) as *mut u32).write_unaligned(v163);
								if v114 {
									v178 = v150.wrapping_add(1u32);
									if v114 {
										if ((v178 < 32u32)) {
											v150 = v178;
											continue 'l16;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								} else {
									break 'b17;
								}
							}
						} else {
							break 'b17;
						}
					}
					v166 = v80.wrapping_add(20u64);
					v167 = (((v166 as u64)) as *const u32).read_unaligned();
					v168 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v167);
					v169 = (((v66 as u64)) as *const u64).read_unaligned();
					v170 = (((v166 as u64)) as *const u32).read_unaligned();
					v171 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v169, v170);
					v173 = (((v171.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v168, v173);
					break 'b15;
				} else {
					break 'b15;
				}
			}
			'b24: {
				v145 = (((v125 as u64)) as *const u32).read_unaligned();
				if ((((v145.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
					'b28: {
						v186 = v80.wrapping_add(52u64);
						v187 = (((v186 as u64)) as *const u32).read_unaligned();
						v188 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v187);
						v190 = (((v188.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v192 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v196 = v190.wrapping_add(128u32.wrapping_mul(v192.wrapping_mul(8u32).wrapping_add(1u32)));
						if v114 {
							v204 = 0u32;
							'l27: loop {
								v206 = (((v80.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
								v207 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v206);
								v208 = 4u32.wrapping_mul(v204);
								v211 = v207.wrapping_add(((344u32.wrapping_add(v208) as u64)));
								v212 = (((v186 as u64)) as *const u32).read_unaligned();
								v213 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v212);
								v217 = (((v213.wrapping_add(((v196.wrapping_add(v208) as u64))) as u64)) as *const u32).read_unaligned();
								(((v211 as u64)) as *mut u32).write_unaligned(v217);
								if v114 {
									v232 = v204.wrapping_add(1u32);
									if v114 {
										if ((v232 < 32u32)) {
											v204 = v232;
											continue 'l27;
										} else {
											break 'b28;
										}
									} else {
										break 'b28;
									}
								} else {
									break 'b28;
								}
							}
						} else {
							break 'b28;
						}
					}
					v220 = v80.wrapping_add(24u64);
					v221 = (((v220 as u64)) as *const u32).read_unaligned();
					v222 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v221);
					v223 = (((v66 as u64)) as *const u64).read_unaligned();
					v224 = (((v220 as u64)) as *const u32).read_unaligned();
					v225 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v223, v224);
					v227 = (((v225.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v222, v227);
					break 'b24;
				} else {
					break 'b24;
				}
			}
			'b37: {
				v199 = (((v125 as u64)) as *const u32).read_unaligned();
				if ((((v199.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
					'b41: {
						v240 = v80.wrapping_add(52u64);
						v241 = (((v240 as u64)) as *const u32).read_unaligned();
						v242 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v241);
						v244 = (((v242.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v246 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v250 = v244.wrapping_add(128u32.wrapping_mul(v246.wrapping_mul(8u32).wrapping_add(2u32)));
						if v114 {
							v258 = 0u32;
							'l40: loop {
								v260 = (((v80.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v261 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v260);
								v262 = 4u32.wrapping_mul(v258);
								v265 = v261.wrapping_add(((344u32.wrapping_add(v262) as u64)));
								v266 = (((v240 as u64)) as *const u32).read_unaligned();
								v267 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v266);
								v271 = (((v267.wrapping_add(((v250.wrapping_add(v262) as u64))) as u64)) as *const u32).read_unaligned();
								(((v265 as u64)) as *mut u32).write_unaligned(v271);
								if v114 {
									v286 = v258.wrapping_add(1u32);
									if v114 {
										if ((v286 < 32u32)) {
											v258 = v286;
											continue 'l40;
										} else {
											break 'b41;
										}
									} else {
										break 'b41;
									}
								} else {
									break 'b41;
								}
							}
						} else {
							break 'b41;
						}
					}
					v274 = v80.wrapping_add(28u64);
					v275 = (((v274 as u64)) as *const u32).read_unaligned();
					v276 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v275);
					v277 = (((v66 as u64)) as *const u64).read_unaligned();
					v278 = (((v274 as u64)) as *const u32).read_unaligned();
					v279 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v277, v278);
					v281 = (((v279.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v276, v281);
					break 'b37;
				} else {
					break 'b37;
				}
			}
			'b50: {
				v253 = (((v125 as u64)) as *const u32).read_unaligned();
				if ((((v253.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
					'b54: {
						v294 = v80.wrapping_add(52u64);
						v295 = (((v294 as u64)) as *const u32).read_unaligned();
						v296 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v295);
						v298 = (((v296.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v300 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v304 = v298.wrapping_add(128u32.wrapping_mul(v300.wrapping_mul(8u32).wrapping_add(3u32)));
						if v114 {
							v312 = 0u32;
							'l53: loop {
								v314 = (((v80.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v315 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v314);
								v316 = 4u32.wrapping_mul(v312);
								v319 = v315.wrapping_add(((344u32.wrapping_add(v316) as u64)));
								v320 = (((v294 as u64)) as *const u32).read_unaligned();
								v321 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v320);
								v325 = (((v321.wrapping_add(((v304.wrapping_add(v316) as u64))) as u64)) as *const u32).read_unaligned();
								(((v319 as u64)) as *mut u32).write_unaligned(v325);
								if v114 {
									v340 = v312.wrapping_add(1u32);
									if v114 {
										if ((v340 < 32u32)) {
											v312 = v340;
											continue 'l53;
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
						} else {
							break 'b54;
						}
					}
					v328 = v80.wrapping_add(32u64);
					v329 = (((v328 as u64)) as *const u32).read_unaligned();
					v330 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v329);
					v331 = (((v66 as u64)) as *const u64).read_unaligned();
					v332 = (((v328 as u64)) as *const u32).read_unaligned();
					v333 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v331, v332);
					v335 = (((v333.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v330, v335);
					break 'b50;
				} else {
					break 'b50;
				}
			}
			'b63: {
				v307 = (((v125 as u64)) as *const u32).read_unaligned();
				if ((((v307.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
					'b67: {
						v348 = v80.wrapping_add(52u64);
						v349 = (((v348 as u64)) as *const u32).read_unaligned();
						v350 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v349);
						v352 = (((v350.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v354 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v358 = v352.wrapping_add(128u32.wrapping_mul(v354.wrapping_mul(8u32).wrapping_add(4u32)));
						if v114 {
							v366 = 0u32;
							'l66: loop {
								v368 = (((v80.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
								v369 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v368);
								v370 = 4u32.wrapping_mul(v366);
								v373 = v369.wrapping_add(((344u32.wrapping_add(v370) as u64)));
								v374 = (((v348 as u64)) as *const u32).read_unaligned();
								v375 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v374);
								v379 = (((v375.wrapping_add(((v358.wrapping_add(v370) as u64))) as u64)) as *const u32).read_unaligned();
								(((v373 as u64)) as *mut u32).write_unaligned(v379);
								if v114 {
									v394 = v366.wrapping_add(1u32);
									if v114 {
										if ((v394 < 32u32)) {
											v366 = v394;
											continue 'l66;
										} else {
											break 'b67;
										}
									} else {
										break 'b67;
									}
								} else {
									break 'b67;
								}
							}
						} else {
							break 'b67;
						}
					}
					v382 = v80.wrapping_add(36u64);
					v383 = (((v382 as u64)) as *const u32).read_unaligned();
					v384 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v383);
					v385 = (((v66 as u64)) as *const u64).read_unaligned();
					v386 = (((v382 as u64)) as *const u32).read_unaligned();
					v387 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v385, v386);
					v389 = (((v387.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v384, v389);
					break 'b63;
				} else {
					break 'b63;
				}
			}
			'b76: {
				v361 = (((v125 as u64)) as *const u32).read_unaligned();
				if ((((v361.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
					'b80: {
						v402 = v80.wrapping_add(52u64);
						v403 = (((v402 as u64)) as *const u32).read_unaligned();
						v404 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v403);
						v406 = (((v404.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v408 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v412 = v406.wrapping_add(128u32.wrapping_mul(v408.wrapping_mul(8u32).wrapping_add(5u32)));
						if v114 {
							v420 = 0u32;
							'l79: loop {
								v422 = (((v80.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v423 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v422);
								v424 = 4u32.wrapping_mul(v420);
								v427 = v423.wrapping_add(((344u32.wrapping_add(v424) as u64)));
								v428 = (((v402 as u64)) as *const u32).read_unaligned();
								v429 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v428);
								v433 = (((v429.wrapping_add(((v412.wrapping_add(v424) as u64))) as u64)) as *const u32).read_unaligned();
								(((v427 as u64)) as *mut u32).write_unaligned(v433);
								if v114 {
									v448 = v420.wrapping_add(1u32);
									if v114 {
										if ((v448 < 32u32)) {
											v420 = v448;
											continue 'l79;
										} else {
											break 'b80;
										}
									} else {
										break 'b80;
									}
								} else {
									break 'b80;
								}
							}
						} else {
							break 'b80;
						}
					}
					v436 = v80.wrapping_add(40u64);
					v437 = (((v436 as u64)) as *const u32).read_unaligned();
					v438 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v437);
					v439 = (((v66 as u64)) as *const u64).read_unaligned();
					v440 = (((v436 as u64)) as *const u32).read_unaligned();
					v441 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v439, v440);
					v443 = (((v441.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v438, v443);
					break 'b76;
				} else {
					break 'b76;
				}
			}
			'b89: {
				v415 = (((v125 as u64)) as *const u32).read_unaligned();
				if ((((v415.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
					'b93: {
						v456 = v80.wrapping_add(52u64);
						v457 = (((v456 as u64)) as *const u32).read_unaligned();
						v458 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v457);
						v460 = (((v458.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v462 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v466 = v460.wrapping_add(128u32.wrapping_mul(v462.wrapping_mul(8u32).wrapping_add(6u32)));
						if v114 {
							v474 = 0u32;
							'l92: loop {
								v476 = (((v80.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
								v477 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v476);
								v478 = 4u32.wrapping_mul(v474);
								v481 = v477.wrapping_add(((344u32.wrapping_add(v478) as u64)));
								v482 = (((v456 as u64)) as *const u32).read_unaligned();
								v483 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v482);
								v487 = (((v483.wrapping_add(((v466.wrapping_add(v478) as u64))) as u64)) as *const u32).read_unaligned();
								(((v481 as u64)) as *mut u32).write_unaligned(v487);
								if v114 {
									v502 = v474.wrapping_add(1u32);
									if v114 {
										if ((v502 < 32u32)) {
											v474 = v502;
											continue 'l92;
										} else {
											break 'b93;
										}
									} else {
										break 'b93;
									}
								} else {
									break 'b93;
								}
							}
						} else {
							break 'b93;
						}
					}
					v490 = v80.wrapping_add(44u64);
					v491 = (((v490 as u64)) as *const u32).read_unaligned();
					v492 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v491);
					v493 = (((v66 as u64)) as *const u64).read_unaligned();
					v494 = (((v490 as u64)) as *const u32).read_unaligned();
					v495 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v493, v494);
					v497 = (((v495.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v492, v497);
					break 'b89;
				} else {
					break 'b89;
				}
			}
			v469 = (((v125 as u64)) as *const u32).read_unaligned();
			if ((((v469.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
				'b105: {
					v510 = v80.wrapping_add(52u64);
					v511 = (((v510 as u64)) as *const u32).read_unaligned();
					v512 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v511);
					v514 = (((v512.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v516 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v520 = v514.wrapping_add(128u32.wrapping_mul(v516.wrapping_mul(8u32).wrapping_add(7u32)));
					if v114 {
						v523 = 0u32;
						'l104: loop {
							v525 = (((v80.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
							v526 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v525);
							v527 = 4u32.wrapping_mul(v523);
							v530 = v526.wrapping_add(((344u32.wrapping_add(v527) as u64)));
							v531 = (((v510 as u64)) as *const u32).read_unaligned();
							v532 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v531);
							v536 = (((v532.wrapping_add(((v520.wrapping_add(v527) as u64))) as u64)) as *const u32).read_unaligned();
							(((v530 as u64)) as *mut u32).write_unaligned(v536);
							if v114 {
								v551 = v523.wrapping_add(1u32);
								if v114 {
									if ((v551 < 32u32)) {
										v523 = v551;
										continue 'l104;
									} else {
										break 'b105;
									}
								} else {
									break 'b105;
								}
							} else {
								break 'b105;
							}
						}
					} else {
						break 'b105;
					}
				}
				v539 = v80.wrapping_add(48u64);
				v540 = (((v539 as u64)) as *const u32).read_unaligned();
				v541 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v66, v540);
				v542 = (((v66 as u64)) as *const u64).read_unaligned();
				v543 = (((v539 as u64)) as *const u32).read_unaligned();
				v544 = i8315dd7b4d9df540(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v542, v543);
				v546 = (((v544.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v113, v541, v546);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `k0_pass_docs_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibcb073ce1a2dcddd(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v28: R<1>;
	let mut v26: u32;
	'b3: {
		v1 = k;
		v8 = (l64(a0)[first(&v1)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = (l64(a3)[first(&v1)] as u64);
		v14 = eq64(a3, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = orr_r(v11, v15);
		v17 = any(&v16);
		if v17 {
			v19 = (((a2 as u64)) as *const u64).read_unaligned();
			v21 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v1, a0, splat(((v19 as u32)) as u32));
			v23 = lda_u64(add64(v21, splat64(328u64 as u64)), v1);
			v24 = lo::<1, 2>(v23);
			v28 = v24;
			break 'b3;
		} else {
			v26 = i8fc22134e6f4a94a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v8, a1, a2, v12, a4, a5);
			v28 = splat(v26 as u32);
			break 'b3;
		}
	}
	return v28;
}

/// `sk_sat_mul`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibcd0b037eb796f30(cx: Cx, k: R<1>, a0: u64, a1: u64) -> u64 {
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


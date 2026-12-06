//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `house_hash_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3e93dc7cf1b1e7c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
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
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: u64;
	let mut v132: u64;
	let mut v134: u32;
	let mut v136: u32;
	let mut v142: u32;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<1>;
	let mut v155: R<2>;
	let mut v156: R<1>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v180: u32;
	let mut v181: bool;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v184: u32;
	let mut v185: u64;
	let mut v198: u32;
	let mut v201: u32;
	let mut v206: u32;
	let mut v208: R<1>;
	let mut v209: u32;
	let mut v211: R<1>;
	let mut v213: R<2>;
	let mut v215: u64;
	let mut v217: R<1>;
	let mut v219: u32;
	let mut v226: u32;
	let mut v234: u32;
	v7 = k;
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (cx.fp as u64).wrapping_add(7936);
	v67 = (cx.fp as u64).wrapping_add(13568);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v69 = (cx.fp as u64).wrapping_add(40448);
	core::ptr::copy((v69 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	core::ptr::copy((v67 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v72 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v7, a5, a3, a27);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v76 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v7, a5, a3, v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v83 = a2.wrapping_add(((v72.wrapping_mul(v64) as u64)));
			v89 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v94 = add_r(splat(a27.wrapping_sub(v76).wrapping_mul(8u32) as u32), a28);
			v99 = (((v90.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v94, splat(v99 as u32));
			v101 = v100;
			v102 = bic_r(v7, v101);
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
		v112 = and_r(v7, v111);
		v113 = bic_r(v7, v112);
		v114 = any(&v113);
		if v114 {
			'b13: {
				v125 = (cx.fp as u64).wrapping_add(23808);
				core::ptr::copy((v66 as u64) as *const u8, (v125 as u64) as *mut u8, 176);
				v128 = (((v80.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v129 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v113, v125, v128);
				v130 = (((v83 as u64)) as *const u64).read_unaligned();
				v132 = v129.wrapping_add(((v130 as u64)));
				v134 = (((v132.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v136 = (((v132.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v134 < v136)) {
					v142 = v134;
					break 'b13;
				} else {
					v142 = v136;
					break 'b13;
				}
			}
			v144 = cge_r(v94, splat(v142 as u32));
			v145 = and_r(v113, v144);
			v146 = orr_r(v112, v145);
			v147 = bic_r(v113, v146);
			v148 = any(&v147);
			if v148 {
				v150 = idf0392501011c1ba(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v147, v132, v94, 0u32);
				v152 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v147, v66, (lo::<1, 2>(v150)));
				v153 = idf0392501011c1ba(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v147, v132, v94, 1u32);
				v154 = lo::<1, 2>(v153);
				v155 = idf0392501011c1ba(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v147, v132, v94, 2u32);
				v156 = lo::<1, 2>(v155);
				v157 = fla((cx.fp as u64).wrapping_add(20992), 32);
				zrob((cx.fp as u64).wrapping_add(20992), &v147, 32);
				{ let i = words1(iota(0)); stj_u32(v147, splat(1779033703u32 as u32), |j| (((cx.fp as u64).wrapping_add(20992)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v160 = fla((cx.fp as u64).wrapping_add(20996), 32);
				{ let i = words1(iota(0)); stj_u32(v147, splat(3144134277u32 as u32), |j| (((cx.fp as u64).wrapping_add(20996)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v162 = fla((cx.fp as u64).wrapping_add(21000), 32);
				{ let i = words1(iota(0)); stj_u32(v147, splat(1013904242u32 as u32), |j| (((cx.fp as u64).wrapping_add(21000)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v164 = fla((cx.fp as u64).wrapping_add(21004), 32);
				{ let i = words1(iota(0)); stj_u32(v147, splat(2773480762u32 as u32), |j| (((cx.fp as u64).wrapping_add(21004)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v166 = fla((cx.fp as u64).wrapping_add(21008), 32);
				{ let i = words1(iota(0)); stj_u32(v147, splat(1359893119u32 as u32), |j| (((cx.fp as u64).wrapping_add(21008)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v168 = fla((cx.fp as u64).wrapping_add(21012), 32);
				{ let i = words1(iota(0)); stj_u32(v147, splat(2600822924u32 as u32), |j| (((cx.fp as u64).wrapping_add(21012)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v170 = fla((cx.fp as u64).wrapping_add(21016), 32);
				{ let i = words1(iota(0)); stj_u32(v147, splat(528734635u32 as u32), |j| (((cx.fp as u64).wrapping_add(21016)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v172 = fla((cx.fp as u64).wrapping_add(21020), 32);
				{ let i = words1(iota(0)); stj_u32(v147, splat(1541459225u32 as u32), |j| (((cx.fp as u64).wrapping_add(21020)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v176 = R(core::array::from_fn(|r| vshlq_u32(add_r(add_r(v156, splat(9u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
				(v179, v180) = (v147, 0u32);
				'l16: loop {
					'b21: {
						v181 = any(&v179);
						if v181 {
							v188 = clt_r(splat(v180 as u32), v176);
							v189 = and_r(v179, v188);
							v190 = any(&v189);
							if v190 {
								i89031add8351b9a2(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v189, v157, v152, v154, v156, v180);
								v194 = bic_r(v189, v146);
								v195 = any(&v194);
								if v195 {
									v198 = v180.wrapping_add(1u32);
									(v179, v180) = (v194, v198);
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
					v184 = (((v80.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v185 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v147, v66, v184);
					if v148 {
						v201 = 0u32;
						'l26: loop {
							'b30: {
								if v148 {
									v206 = 0u32;
									'l29: loop {
										v208 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v94));
										v209 = 4u32.wrapping_mul(v201);
										v211 = add_r(add_r(v208, splat(v209 as u32)), splat(v206 as u32));
										v213 = add64(splat64(v185 as u64), cat_w(v211, R([vdupq_n_u32(0); 1])));
										v215 = ((v201 as u64)).wrapping_mul(4u64);
										v217 = ld_u32(((cx.fp as u64).wrapping_add(20992).wrapping_add((v215 as u64))) as *const u8, iota(0), 32);
										v219 = 24u32.wrapping_sub(8u32.wrapping_mul(v206));
										{ let i = words1(v211); stj_u8(v147, and_r(R(core::array::from_fn(|r| vshlq_u32(v217.0[r], vdupq_n_s32(-(((v219 as u32) % 32) as i32))))), splat(0xff)), |j| ((0u64.wrapping_add((v185 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v148 {
											v226 = v206.wrapping_add(1u32);
											if v148 {
												if ((v226 < 4u32)) {
													v206 = v226;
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
							if v148 {
								v234 = v201.wrapping_add(1u32);
								if v148 {
									if ((v234 < 8u32)) {
										v201 = v234;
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

/// `layer_kills`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3ee4e7dc23d6e88(cx: Cx, k: R<1>, a0: u64, a1: i64, a2: u32) -> bool {
	let mut v3: R<1>;
	let mut v17: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v38: bool;
	let mut v27: u32;
	let mut v28: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v35: u32;
	let mut v40: u32;
	let mut v41: u32;
	let mut v46: u32;
	let mut v43: u32;
	let mut v47: bool;
	let mut v51: R<1>;
	let mut v71: u64;
	let mut v74: bool;
	let mut v54: u64;
	let mut v59: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: bool;
	'b3: {
		v3 = k;
		v17 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v21 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v22 = i6ce0568925f38081(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v3, a0, a1);
		if ((v22 == 4294967295u32)) {
			v38 = false;
			break 'b3;
		} else {
			'b7: {
				v27 = (((v17.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v28 = i1b48113e46735fc1(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v3, v19, 0u32, v22, 5u32, 0u64);
				v31 = v27.wrapping_add(((((v28 as i64)) as u32)));
				v32 = i1b48113e46735fc1(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v3, v19, 0u32, v22, 3u32, 0u64);
				v35 = v31.wrapping_add(((((v32 as i64)) as u32)));
				if ((v31 < v35)) {
					(v40, v41) = (v31, v35);
					'l6: loop {
						'b12: {
							v43 = v40.wrapping_add(v41).checked_div(2u32).unwrap_or(0);
							if ((v21 != 0u64)) {
								{ let b = bits(&v3); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v21 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
								break 'b12;
							} else {
								break 'b12;
							}
						}
						'b15: {
							v54 = i1b48113e46735fc1(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v3, v17, 0u32, v43, 1u32, 0u64);
							if ((((((v54 as i64)) as u32)) < a2)) {
								v59 = v43.wrapping_add(1u32);
								(v62, v63) = (v59, v41);
								break 'b15;
							} else {
								(v62, v63) = (v40, v43);
								break 'b15;
							}
						}
						v64 = any(&v3);
						if v64 {
							if ((v62 < v63)) {
								(v40, v41) = (v62, v63);
								continue 'l6;
							} else {
								v46 = v62;
								break 'b7;
							}
						} else {
							v46 = v62;
							break 'b7;
						}
					}
				} else {
					v46 = v31;
					break 'b7;
				}
			}
			v47 = (v46 < v35);
			if v47 {
				v71 = i1b48113e46735fc1(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v3, v17, 0u32, v46, 1u32, 0u64);
				v74 = (((((v71 as i64)) as u32)) == a2);
				v38 = v74;
				break 'b3;
			} else {
				v38 = v47;
				break 'b3;
			}
		}
	}
	return v38;
}

/// `wv_cell`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic41735a7bfb8a64e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: i64, a3: u32, a4: u32, a5: u32) -> i64 {
	let mut v2: R<1>;
	let mut v37: i64;
	let mut v40: u64;
	let mut v47: u32;
	let mut v50: u32;
	let mut v51: i64;
	let mut v57: u64;
	let mut v58: u64;
	let mut v59: u64;
	let mut v60: u64;
	let mut v61: u64;
	let mut v62: u32;
	let mut v67: u32;
	let mut v73: u32;
	let mut v74: i64;
	let mut v77: bool;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u32;
	let mut v87: i64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v96: u64;
	let mut v97: u64;
	let mut v98: u32;
	let mut v99: i64;
	let mut v102: bool;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u32;
	let mut v122: u32;
	let mut v133: u64;
	let mut v134: u64;
	let mut v135: u64;
	let mut v136: u64;
	let mut v137: u64;
	let mut v138: u32;
	let mut v143: u32;
	let mut v152: u32;
	let mut v153: i64;
	let mut v125: i64;
	let mut v127: i64;
	let mut v161: u64;
	let mut v162: u64;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u32;
	let mut v173: u32;
	let mut v184: u64;
	let mut v189: u32;
	let mut v190: i64;
	let mut v176: i64;
	let mut v178: i64;
	let mut v198: u64;
	let mut v200: bool;
	let mut v203: i64;
	let mut v205: i64;
	let mut v208: u64;
	let mut v215: u32;
	let mut v216: i64;
	'b3: {
		v2 = k;
		if ((a5 == 0u32)) {
			v37 = a2;
			break 'b3;
		} else {
			if ((a3 == 6u32)) {
				'b10: {
					v40 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
					if ((a5 == 1u32)) {
						v47 = 320u32;
						break 'b10;
					} else {
						v47 = 324u32;
						break 'b10;
					}
				}
				v50 = (((v40.wrapping_add(((v47 as u64))) as u64)) as *const u32).read_unaligned();
				v51 = (v50 as i64);
				v37 = v51;
				break 'b3;
			} else {
				'b13: {
					if ((a3 <= 1u32)) {
						if ((a5 == 2u32)) {
							v57 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
							v58 = a1.wrapping_add(8u64);
							v59 = (((v58 as u64)) as *const u64).read_unaligned();
							v60 = a1.wrapping_add(40u64);
							v61 = (((v58 as u64)) as *const u64).read_unaligned();
							v62 = i87072c3013ae9e4c(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v2, v59, v60, v61, a4);
							v67 = (((v57.wrapping_add(((336u32.wrapping_add(4u32.wrapping_mul(v62)) as u64))) as u64)) as *const u32).read_unaligned();
							v73 = (((a0.wrapping_add(((576u32.wrapping_add(4u32.wrapping_mul(((v67 & 65535u32)))) as u64))) as u64)) as *const u32).read_unaligned();
							v74 = (v73 as i64);
							v37 = v74;
							break 'b3;
						} else {
							break 'b13;
						}
					} else {
						break 'b13;
					}
				}
				'b18: {
					v77 = (a3 == 0u32);
					if v77 {
						if ((a5 == 3u32)) {
							v82 = a1.wrapping_add(8u64);
							v83 = (((v82 as u64)) as *const u64).read_unaligned();
							v84 = a1.wrapping_add(40u64);
							v85 = (((v82 as u64)) as *const u64).read_unaligned();
							v86 = i7b5a54bc7e4eb9cb(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, v83, v84, v85, a4);
							v87 = (v86 as i64);
							v37 = v87;
							break 'b3;
						} else {
							break 'b18;
						}
					} else {
						break 'b18;
					}
				}
				'b23: {
					if v77 {
						if ((a5 == 4u32)) {
							v94 = a1.wrapping_add(8u64);
							v95 = (((v94 as u64)) as *const u64).read_unaligned();
							v96 = a1.wrapping_add(40u64);
							v97 = (((v94 as u64)) as *const u64).read_unaligned();
							v98 = i804147ea67094f23(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, v95, v96, v97, a4);
							v99 = (v98 as i64);
							v37 = v99;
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
						v102 = (a3 == 2u32);
						if v102 {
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
							v111 = a1.wrapping_add(8u64);
							v112 = (((v111 as u64)) as *const u64).read_unaligned();
							v113 = a1.wrapping_add(40u64);
							v114 = (((v111 as u64)) as *const u64).read_unaligned();
							v115 = if97ea10d525818c8(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, v112, v113, v114, a4);
							if ((v115 == 4294967295u32)) {
								v122 = 4294967295u32;
								break 'b36;
							} else {
								v122 = v115;
								break 'b36;
							}
						}
						if ((v122 == 4294967295u32)) {
							v125 = ((-1i64 as i32) as i64);
							v37 = v125;
							break 'b3;
						} else {
							v127 = (v122 as i64);
							v37 = v127;
							break 'b3;
						}
					} else {
						break 'b31;
					}
				}
				'b39: {
					if v102 {
						if ((a5 == 2u32)) {
							v133 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
							v134 = a1.wrapping_add(8u64);
							v135 = (((v134 as u64)) as *const u64).read_unaligned();
							v136 = a1.wrapping_add(40u64);
							v137 = (((v134 as u64)) as *const u64).read_unaligned();
							v138 = i87072c3013ae9e4c(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v2, v135, v136, v137, a4);
							v143 = (((v133.wrapping_add(((336u32.wrapping_add(4u32.wrapping_mul(v138)) as u64))) as u64)) as *const u32).read_unaligned();
							v152 = (((a0.wrapping_add(((576u32.wrapping_add(4u32.wrapping_mul(111u32.wrapping_add((((v143 & ((!2147483648u32)))).wrapping_shr(16u32 as u32))))) as u64))) as u64)) as *const u32).read_unaligned();
							v153 = (v152 as i64);
							v37 = v153;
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
								v161 = a1.wrapping_add(8u64);
								v162 = (((v161 as u64)) as *const u64).read_unaligned();
								v163 = a1.wrapping_add(40u64);
								v164 = (((v161 as u64)) as *const u64).read_unaligned();
								v165 = if97ea10d525818c8(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, v162, v163, v164, a4);
								if ((v165 == 4294967295u32)) {
									v173 = 4294967295u32;
									break 'b51;
								} else {
									v173 = v165;
									break 'b51;
								}
							}
							if ((v173 == 4294967295u32)) {
								v176 = ((-1i64 as i32) as i64);
								v37 = v176;
								break 'b3;
							} else {
								v178 = i75bec0bfc10e0028(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a1, v173, a4);
								v37 = v178;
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
							v184 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
							v189 = (((v184.wrapping_add(((328u32.wrapping_add(8u32.wrapping_mul(a4)) as u64))) as u64)) as *const u32).read_unaligned();
							v190 = (v189 as i64);
							v37 = v190;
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
							v198 = (cx.fp as u64).wrapping_add(1536);
							(((v198 as u64)) as *mut i64).write_unaligned((0i64 as i64));
							v200 = ia8b665b84caa8778(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a1, a4, v198);
							if v200 {
								v205 = (((v198 as u64)) as *const i64).read_unaligned();
								v37 = v205;
								break 'b3;
							} else {
								v208 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
								v215 = (((v208.wrapping_add((((((328u32.wrapping_add(8u32.wrapping_mul(a4)) as u64)).wrapping_add(4u64)) as u64))) as u64)) as *const u32).read_unaligned();
								v216 = (v215 as i64);
								v37 = v216;
								break 'b3;
							}
						} else {
							break 'b61;
						}
					} else {
						break 'b61;
					}
				}
				v203 = (a4 as i64);
				v37 = v203;
				break 'b3;
			}
		}
	}
	return v37;
}

/// `wv_px_chain`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4247d331e9abaa8(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v3: R<1>;
	let mut v8: u32;
	let mut v12: u32;
	let mut v17: u32;
	let mut v28: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v26: u32;
	'b3: {
		v3 = k;
		v8 = (((a0.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
		if ((a1 < v8)) {
			v12 = (((a0.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
			v17 = (((a0.wrapping_add(((v12.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
			v28 = v17;
			break 'b3;
		} else {
			v19 = a1.wrapping_sub(v8);
			v21 = (((a0.wrapping_add(532u64) as u64)) as *const u32).read_unaligned();
			v26 = (((a0.wrapping_add(((v21.wrapping_add(4u32.wrapping_mul(v19)) as u64))) as u64)) as *const u32).read_unaligned();
			v28 = v26;
			break 'b3;
		}
	}
	return v28;
}

/// `consolidate_count_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic42bd74a02c17337(cx: Cx) {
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
	i69c2df7c1ee1879a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_atom`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic44aa3c0e94e6bd8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<2>, a5: R<1>, a6: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v23: i64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: i64;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: i64;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	'b5: {
		v0 = k;
		v14 = fla((cx.fp as u64).wrapping_add(1792), 8);
		v15 = i07ba46e4277a547d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, splat64(a0 as u64), a5, v14, splat64(a6 as u64));
		v17 = cne_r(v15, splat(4294967295u32 as u32));
		v18 = and_r(v0, v17);
		v19 = bic_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			v23 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
			v24 = cat_w(a2, R([vdupq_n_u32(0); 1]));
			v25 = sx64(a3);
			v26 = ((-1i64 as i32) as i64);
			v27 = ld64n((cx.fp as u64).wrapping_add(1792) as u64);
			i743ef164c8dd9257(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v19, a1, 1u32, splat64(v23 as u64), v24, v25, splat64(v26 as u64), a4, v27);
			v29 = ld64n((cx.fp as u64).wrapping_add(1792) as u64);
			v31 = (((a0.wrapping_add(184u64) as u64)) as *const i64).read_unaligned();
			v33 = i3ecdf168d38306f2(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v19, a0, a1, a2, a3, a5, v29, eq64(a4, splat64(v31 as u64)), a6);
			v35 = cne_r(v33, splat(4294967295u32 as u32));
			v36 = and_r(v19, v35);
			v37 = bsl_r(v36, v33, v15);
			v38 = orr_r(v18, v36);
			v39 = bic_r(v19, v38);
			v40 = any(&v39);
			if v40 {
				'b8: {
					v45 = ib49dbec251f4946b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v39, a0, a5, 30u32);
					v47 = ceq_r(v45, splat(4294967295u32 as u32));
					v48 = bic_r(v39, v47);
					v49 = any(&v48);
					if v49 {
						v52 = i6621bd013907057e(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v48, a0, a1, a2, a3, v45, a6);
						v53 = bsl_r(v48, v52, splat(4294967295u32 as u32));
						v56 = v53;
						break 'b8;
					} else {
						v56 = splat(4294967295u32 as u32);
						break 'b8;
					}
				}
				v57 = bsl_r(v39, v56, v37);
				v43 = v57;
				break 'b5;
			} else {
				v43 = v37;
				break 'b5;
			}
		} else {
			v43 = v15;
			break 'b5;
		}
	}
	return v43;
}

/// `merge_places_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4832cb4f8e3abf6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v84: R<1>;
	let mut v89: u32;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v122: R<2>;
	let mut v124: R<1>;
	let mut v125: R<2>;
	let mut v126: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v135: R<2>;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: R<2>;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v146: R<1>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v164: R<2>;
	let mut v166: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v182: R<2>;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v193: R<2>;
	let mut v195: R<2>;
	let mut v197: R<1>;
	let mut v198: R<2>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v205: R<2>;
	let mut v207: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v214: R<2>;
	let mut v216: R<2>;
	let mut v221: R<2>;
	let mut v224: R<1>;
	let mut v225: R<2>;
	let mut v227: R<2>;
	let mut v230: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v238: R<2>;
	v6 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (cx.fp as u64).wrapping_add(7936);
	v57 = (cx.fp as u64).wrapping_add(13568);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v59 = (cx.fp as u64).wrapping_add(144896);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v6, a5, a3, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v66 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v6, a5, a3, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v84 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v89 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v90 = cge_r(v84, splat(v89 as u32));
			v91 = v90;
			v92 = bic_r(v6, v91);
			v93 = any(&v92);
			if v93 {
				'b8: {
					v96 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v97 = (v96 != 0u32);
					if v97 {
						v112 = splat(if v97 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v110 = bsl_r(v92, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
						v112 = v110;
						break 'b8;
					}
				}
				v113 = bsl_r(v92, v112, v90);
				v100 = v113;
				break 'b7;
			} else {
				v100 = v90;
				break 'b7;
			}
		}
		v101 = v100;
		v102 = and_r(v6, v101);
		v103 = bic_r(v6, v102);
		v104 = any(&v103);
		if v104 {
			'b13: {
				v115 = fla((cx.fp as u64).wrapping_add(19968), 216);
				v116 = fla((cx.fp as u64).wrapping_add(26880), 216);
				i4a385651ab7ef82e(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, v56, v70, v73, false);
				v118 = fla((cx.fp as u64).wrapping_add(147968), 216);
				cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(147968), &v103, 216);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v103, 216);
				v122 = ld_u64(((cx.fp as u64).wrapping_add(26880).wrapping_add(184u64)) as *const u8, iota(0), 216);
				v124 = ld_u32(((cx.fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v125 = fla((cx.fp as u64).wrapping_add(33792), 64);
				v126 = v70.wrapping_add(4u64);
				v127 = (((v126 as u64)) as *const u32).read_unaligned();
				v128 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, v56, v127);
				v129 = fla((cx.fp as u64).wrapping_add(35840), 64);
				icf65332207aff7f6(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, v128, v124);
				v131 = fla((cx.fp as u64).wrapping_add(131072), 64);
				cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(131072), &v103, 64);
				cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v103, 64);
				v135 = ld_u64(((cx.fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
				v136 = (((v126 as u64)) as *const u32).read_unaligned();
				v137 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, v56, v136);
				v138 = fla((cx.fp as u64).wrapping_add(38144), 104);
				v140 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v141 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, v56, v140);
				v142 = fla((cx.fp as u64).wrapping_add(128000), 64);
				cpyb((cx.fp as u64).wrapping_add(128000), (cx.fp as u64).wrapping_add(33792), &v103, 64);
				v144 = ld_u64(((cx.fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
				v146 = lda_u32(add64(v144, splat64(4u64 as u64)), v103);
				v147 = fla((cx.fp as u64).wrapping_add(41472), 104);
				ic37377137f88882b(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, splat64(v141 as u64), v115, v146);
				v149 = fla((cx.fp as u64).wrapping_add(154112), 104);
				cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(154112), &v103, 104);
				cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(41472), &v103, 104);
				v153 = ld_u32(((cx.fp as u64).wrapping_add(41472).wrapping_add(24u64)) as *const u8, iota(0), 104);
				v155 = ld_u32(((cx.fp as u64).wrapping_add(41472).wrapping_add(28u64)) as *const u8, iota(0), 104);
				v157 = lda_u32(add64(v135, splat64(36u64 as u64)), v103);
				v159 = cne_r(v157, splat(0u32 as u32));
				v160 = bic_r(v103, v159);
				v161 = bsl_r(v160, v153, v155);
				v162 = i57567ce5a16cc34f(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, v122);
				cpyb((cx.fp as u64).wrapping_add(128000), (cx.fp as u64).wrapping_add(33792), &v103, 64);
				v164 = ld_u64(((cx.fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
				v166 = lda_u32(add64(v164, splat64(4u64 as u64)), v103);
				v169 = clt_r(v84, mul_r(v162, v166));
				v170 = and_r(v103, v169);
				v171 = any(&v170);
				if v171 {
					v174 = fla((cx.fp as u64).wrapping_add(45056), 480);
					i42baf06f12b75d9e(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v170, v115, splat64(v137 as u64));
					v176 = fla((cx.fp as u64).wrapping_add(165376), 480);
					cpyb((cx.fp as u64).wrapping_add(45056), (cx.fp as u64).wrapping_add(165376), &v170, 480);
					i48164a7e519722af(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v170, v115, splat64(v137 as u64), v174, v84);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				cpyb((cx.fp as u64).wrapping_add(128000), (cx.fp as u64).wrapping_add(33792), &v103, 64);
				v182 = ld_u64(((cx.fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
				v184 = lda_u32(add64(v182, splat64(0u64 as u64)), v103);
				v186 = clt_r(v84, v184);
				v187 = and_r(v103, v186);
				v188 = any(&v187);
				if v188 {
					i0402756af513bac9(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v187, v115, v125, splat64(v137 as u64), v84);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v193 = fla((cx.fp as u64).wrapping_add(60416), 216);
				i7796438beaf46f68(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, v115);
				v195 = fla((cx.fp as u64).wrapping_add(143872), 216);
				cpyb((cx.fp as u64).wrapping_add(60416), (cx.fp as u64).wrapping_add(143872), &v103, 216);
				v197 = ld_u32(((cx.fp as u64).wrapping_add(60416)) as *const u8, iota(0), 216);
				v198 = fla((cx.fp as u64).wrapping_add(67328), 216);
				i7796438beaf46f68(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, v115);
				cpyb((cx.fp as u64).wrapping_add(67328), (cx.fp as u64).wrapping_add(143872), &v103, 216);
				v202 = ld_u32(((cx.fp as u64).wrapping_add(67328).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v203 = add_r(v197, v202);
				cpyb((cx.fp as u64).wrapping_add(128000), (cx.fp as u64).wrapping_add(33792), &v103, 64);
				v205 = ld_u64(((cx.fp as u64).wrapping_add(128000)) as *const u8, iota(0), 64);
				v207 = lda_u32(add64(v205, splat64(4u64 as u64)), v103);
				v210 = clt_r(v84, mul_r(v203, v207));
				v211 = and_r(v103, v210);
				v212 = any(&v211);
				if v212 {
					v214 = fla((cx.fp as u64).wrapping_add(74240), 480);
					i42baf06f12b75d9e(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v211, v115, splat64(v137 as u64));
					v216 = fla((cx.fp as u64).wrapping_add(165376), 480);
					cpyb((cx.fp as u64).wrapping_add(74240), (cx.fp as u64).wrapping_add(165376), &v211, 480);
					i8ac83adc00941c69(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v211, splat64(v137 as u64), v138, v214, v161, v84);
					break 'b19;
				} else {
					break 'b19;
				}
			}
			v221 = fla((cx.fp as u64).wrapping_add(89600), 216);
			i7796438beaf46f68(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, v115);
			cpyb((cx.fp as u64).wrapping_add(89600), (cx.fp as u64).wrapping_add(143872), &v103, 216);
			v224 = ld_u32(((cx.fp as u64).wrapping_add(89600)) as *const u8, iota(0), 216);
			v225 = fla((cx.fp as u64).wrapping_add(96512), 480);
			i42baf06f12b75d9e(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v103, v115, splat64(v137 as u64));
			v227 = fla((cx.fp as u64).wrapping_add(165376), 480);
			cpyb((cx.fp as u64).wrapping_add(96512), (cx.fp as u64).wrapping_add(165376), &v103, 480);
			v230 = ld_u32(((cx.fp as u64).wrapping_add(96512).wrapping_add(228u64)) as *const u8, iota(0), 480);
			v234 = clt_r(v84, mul_r(v224, add_r(v230, splat(1u32 as u32))));
			v235 = and_r(v103, v234);
			v236 = any(&v235);
			if v236 {
				v238 = fla((cx.fp as u64).wrapping_add(111872), 480);
				i42baf06f12b75d9e(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v235, v115, splat64(v137 as u64));
				cpyb((cx.fp as u64).wrapping_add(111872), (cx.fp as u64).wrapping_add(165376), &v235, 480);
				i5786811483674298(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v235, splat64(v137 as u64), v138, v238, v161, v84);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `sk_varint`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic48b160e5f758ada(cx: Cx, k: R<1>, a0: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v4: R<1>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v23: R<1>;
	let mut v24: u32;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v31: R<2>;
	let mut v32: u64;
	let mut v35: R<2>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v48: u32;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v58: R<2>;
	'b4: {
		v2 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v10 = 0u64;
		v12 = (l64(a0)[first(&v2) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v2, v14);
		v16 = any(&v15);
		if v16 {
			(v23, v24, v25, v26, v27) = (v2, 0u32, splat64(0u64 as u64), splat64(v10 as u64), v4);
			'l3: loop {
				'b9: {
					v28 = ic7467ea88ee99355(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v23, a0);
					v29 = v28;
					v31 = cat_w(and_r(v29, splat(127u32 as u32)), R([vdupq_n_u32(0); 1]));
					v32 = (v24 as u64);
					v35 = bsl_w(v23, orr_r(v25, shl64(v31, (v32 as u32) % 64)), v25);
					v38 = ceq_r(and_r(v29, splat(128u32 as u32)), splat(0u32 as u32));
					v39 = and_r(v23, v38);
					v40 = bsl_w(v39, v35, v26);
					v41 = orr_r(v27, v39);
					v42 = bic_r(v23, v41);
					v43 = any(&v42);
					if v43 {
						v48 = v24.wrapping_add(7u32);
						if v43 {
							if ((v48 < 64u32)) {
								(v23, v24, v25, v26, v27) = (v42, v48, v35, v40, v41);
								continue 'l3;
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
				v45 = bic_r(v2, v41);
				v46 = any(&v45);
				if v46 {
					sta_u8(add64(a0, splat64(16u64 as u64)), v45, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)));
					v58 = bsl_w(v45, splat64(0u64 as u64), v40);
					v21 = v58;
					break 'b4;
				} else {
					v21 = v40;
					break 'b4;
				}
			}
		} else {
			v19 = ia6442b2bed50e038(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v12);
			v21 = splat64(v19 as u64);
			break 'b4;
		}
	}
	return v21;
}

/// `po_waits_on`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4afa85026d7a637(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>, a4: bool, a5: R<1>, a6: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v13: R<1>;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v23: u32;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v30: R<1>;
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v82: R<1>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<2>;
	let mut v90: u64;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v105: R<2>;
	let mut v109: R<2>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v156: u32;
	let mut v112: R<2>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v126: u32;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v137: R<2>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<2>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v153: u32;
	v4 = k;
	v13 = R([vdupq_n_u32(0); 1]);
	v20 = false;
	(v22, v23, v24, v25) = (v4, 0u32, v13, splat(if v20 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v26 = any(&v22);
			if v26 {
				v34 = lda_u32(add64(a1, splat64(52u64 as u64)), v22);
				v36 = clt_r(splat(v23 as u32), v34);
				v37 = and_r(v22, v36);
				v38 = any(&v37);
				if v38 {
					'b9: {
						v41 = ceq_r(splat(v23 as u32), a2);
						v42 = v41;
						v43 = bic_r(v37, v42);
						if a4 {
							v46 = (v23 as u64);
							v50 = bsl_r(v43, eq64(and_r(shr64(a3, (v46 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64)), splat(if a4 { u32::MAX } else { 0 }));
							v53 = v50;
							break 'b9;
						} else {
							v53 = splat(if a4 { u32::MAX } else { 0 });
							break 'b9;
						}
					}
					'b12: {
						v54 = orr_r(v41, v53);
						v55 = v54;
						v56 = bic_r(v37, v55);
						v57 = any(&v56);
						if v57 {
							v59 = ib22ea6e1c0ab8cde(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v56, a0, a1, splat(v23 as u32));
							v61 = bsl_r(v56, ceq_r(v59, R([vdupq_n_u32(0); 1])), v54);
							v64 = v61;
							break 'b12;
						} else {
							v64 = v54;
							break 'b12;
						}
					}
					'b17: {
						v65 = v64;
						v66 = and_r(v37, v65);
						v67 = bic_r(v37, v66);
						v68 = bic_r(v67, v24);
						v69 = any(&v68);
						if v69 {
							'b20: {
								v71 = a5;
								v72 = and_r(v68, v71);
								v73 = any(&v72);
								if v73 {
									'b23: {
										v82 = lda_u32(add64(a0, splat64(180u64 as u64)), v72);
										v84 = lda_u64(add64(a1, splat64(24u64 as u64)), v72);
										v86 = lda_u64(add64(a1, splat64(32u64 as u64)), v72);
										v87 = i79f51798b8537245(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v72, a0, v84, v86, splat(v23 as u32));
										v88 = i42b42911c2d0afc1(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v72, a0, v82, v87);
										v89 = fla((cx.fp as u64).wrapping_add(27904), 80);
										v90 = (l64(a0)[first(&v72) & 7] as u64);
										v92 = eq64(a0, splat64(v90 as u64));
										v93 = bic_r(v72, v92);
										v94 = any(&v93);
										if v94 {
											i29fa7922f7265c76(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v72, a0, v88);
											v105 = fla((cx.fp as u64).wrapping_add(39936), 80);
											cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(39936), &v72, 80);
											break 'b23;
										} else {
											ie3c8093c11e2b438(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v72, v90, v88);
											v109 = fla((cx.fp as u64).wrapping_add(39936), 80);
											cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(39936), &v72, 80);
											break 'b23;
										}
									}
									v112 = i2e31e746c20f5a37(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v72, v89, v87, splat(5u32 as u32));
									v114 = eq64(v112, a6);
									v115 = and_r(v72, v114);
									v116 = bsl_r(v115, splat(if true { u32::MAX } else { 0 }), v25);
									v117 = orr_r(v24, v115);
									v118 = bic_r(v72, v66);
									v119 = bic_r(v118, v117);
									v120 = orr_r(v66, v119);
									(v97, v98, v99) = (v120, v117, v116);
									break 'b20;
								} else {
									(v97, v98, v99) = (v66, v24, v25);
									break 'b20;
								}
							}
							v100 = bic_r(v68, v97);
							v101 = bic_r(v100, v98);
							v102 = any(&v101);
							if v102 {
								v122 = i1d2cd219301be19d(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v101, a0, a1, splat(v23 as u32));
								(v125, v126, v127, v128) = (v101, 0u32, v99, v98);
								'l26: loop {
									v129 = any(&v125);
									if v129 {
										v132 = clt_r(splat(v126 as u32), v122);
										v133 = and_r(v125, v132);
										v134 = any(&v133);
										if v134 {
											v137 = fla((cx.fp as u64).wrapping_add(11008), 8);
											v138 = iabe030e837e15ac3(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v133, a0, a1, splat(v23 as u32), v126, v137);
											v139 = ceq_r(v138, splat(1u32 as u32));
											v140 = v139;
											v141 = and_r(v133, v140);
											v142 = ld64n((cx.fp as u64).wrapping_add(11008) as u64);
											v145 = and_r(v139, eq64(v142, a6));
											v146 = and_r(v133, v145);
											v147 = bsl_r(v146, splat(if true { u32::MAX } else { 0 }), v127);
											v148 = orr_r(v128, v146);
											v149 = bic_r(v133, v148);
											v150 = any(&v149);
											if v150 {
												v153 = v126.wrapping_add(1u32);
												(v125, v126, v127, v128) = (v149, v153, v147, v148);
												continue 'l26;
											} else {
												(v76, v77) = (v148, v147);
												break 'b17;
											}
										} else {
											(v76, v77) = (v128, v127);
											break 'b17;
										}
									} else {
										(v76, v77) = (v128, v127);
										break 'b17;
									}
								}
							} else {
								(v76, v77) = (v98, v99);
								break 'b17;
							}
						} else {
							(v76, v77) = (v24, v25);
							break 'b17;
						}
					}
					v78 = bic_r(v37, v76);
					v79 = any(&v78);
					if v79 {
						v156 = v23.wrapping_add(1u32);
						(v22, v23, v24, v25) = (v78, v156, v76, v77);
						continue 'l1;
					} else {
						(v28, v29) = (v76, v77);
						break 'b6;
					}
				} else {
					(v28, v29) = (v24, v25);
					break 'b6;
				}
			} else {
				(v28, v29) = (v24, v25);
				break 'b6;
			}
		}
		v30 = bic_r(v4, v28);
		return bsl_r(v30, splat(if false { u32::MAX } else { 0 }), v29);
	}
}

/// `probe_may`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4fa1edc4b74c838(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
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
	v23 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v8, a0, a1);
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
									v114 = ib4b4a9fedea8d699(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v82, a0, 0u32);
									v115 = (((v63 as u64)) as *const u32).read_unaligned();
									if ((v115 > 1u32)) {
										'b27: {
											if v83 {
												v147 = (((v63 as u64)) as *const u32).read_unaligned();
												if ((0u32 < v147)) {
													(v137, v138) = (splat64(2611923443488327891u64 as u64), 0u32);
													'l28: loop {
														v139 = ib4b4a9fedea8d699(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v82, a0, v138);
														v141 = ibfbca435a49c6f0c(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v82, 0u64, 0u32, v137, ((v139 as u64)));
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
										v144 = ibfbca435a49c6f0c(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v82, 0u64, 0u32, v143, 24301u64);
										v145 = v144;
										v126 = v145;
										break 'b22;
									} else {
										v126 = splat64(v114 as u64);
										break 'b22;
									}
								}
								v127 = lo::<1, 2>(v55);
								v129 = i9c29ab97f6da6034(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v82, 0u64, 0u32, v126);
								v130 = ic05174aa85cc987e(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v82, v23, v127, v129);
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

/// `chains_finish_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5432fbec48b039c(cx: Cx) {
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
	i999e56db7f522550(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_pass_stmts_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic54d06deedb786cf(cx: Cx) {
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
	id4570f24eb7c70ba(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_encplan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic57512b406f47cf5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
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
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = iefc936d39728d0dd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_f16_start_stated`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic59cd29dfb0c3907(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v8: R<1>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v42: u32;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v53: R<2>;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v80: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v78: bool;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v112: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v113: R<1>;
	let mut v115: R<1>;
	let mut v130: R<1>;
	'b5: {
		v8 = k;
		v27 = R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32)))));
		v28 = i4ada18c0469cf26e(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v8, a0, a1, a2, v27);
		v29 = mul_r(v27, splat(8u32 as u32));
		v30 = sub_r(a3, v29);
		v32 = ceq_r(v30, splat(0u32 as u32));
		v33 = and_r(v8, v32);
		v34 = lo::<1, 2>(v28);
		v35 = bic_r(v8, v33);
		v36 = any(&v35);
		if v36 {
			'b8: {
				v42 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((((v42.wrapping_shr(4u32 as u32) & 15u32)) == 1u32)) {
					'b9: {
						v51 = i14bcbca13287e772(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v35, a0, a1, a2, 2u32, R(core::array::from_fn(|r| vshlq_u32(v29.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
						v53 = i9e9dcfc9885bd09f(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v35, a0, v51, and_r(v29, splat(1023u32 as u32)), 8u32);
						v54 = (!0u64);
						v58 = shrv64(splat64(v54 as u64), and_r(lo::<1, 2>(cat_w(mul_r(sub_r(splat(7u32 as u32), v30), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)));
						v60 = and_r(v58, splat64(((!255u64)) as u64));
						v61 = and_r(v53, v60);
						v62 = mvn_r(v61);
						v70 = eq64(and_r(and_r(mvn_r(orr_r(add64(and_r(v62, splat64(9187201950435737471u64 as u64)), splat64(9187201950435737471u64 as u64)), v62)), splat64(9259542123273814144u64 as u64)), v60), splat64(0u64 as u64));
						v71 = and_r(v35, v70);
						v72 = any(&v71);
						if v72 {
							v80 = and_r(v61, splat64(71777214294589695u64 as u64));
							v84 = bsl_w(v71, add64(v80, and_r(shr64(v61, (8u64 as u32) % 64), splat64(71777214294589695u64 as u64))), v61);
							v85 = and_r(v84, splat64(281470681808895u64 as u64));
							v89 = bsl_w(v71, add64(v85, and_r(shr64(v84, (16u64 as u32) % 64), splat64(281470681808895u64 as u64))), v61);
							v90 = and_r(v89, splat64(4294967295u64 as u64));
							v96 = bsl_r(v71, (lo::<1, 2>(add64(v28, bsl_w(v71, add64(v90, shr64(v89, (32u64 as u32) % 64)), v61)))), v34);
							v97 = orr_r(v33, v71);
							(v100, v101) = (v97, v96);
							break 'b9;
						} else {
							(v100, v101) = (v33, v34);
							break 'b9;
						}
					}
					v102 = bic_r(v35, v100);
					(v75, v76, v77) = (v102, v100, v101);
					break 'b8;
				} else {
					(v75, v76, v77) = (v35, v33, v34);
					break 'b8;
				}
			}
			v78 = any(&v75);
			if v78 {
				v104 = add_r(v29, splat(1u32 as u32));
				(v107, v108, v109) = (v75, v104, v28);
				'l12: loop {
					'b17: {
						v110 = any(&v107);
						if v110 {
							v118 = cle_r(v108, a3);
							v119 = and_r(v107, v118);
							v120 = any(&v119);
							if v120 {
								v123 = i98d51e15013b13fb(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v119, a0, a1, a2, 1u32, v108);
								v125 = bsl_w(v119, add64(v109, v123), v109);
								v126 = bic_r(v119, v76);
								v127 = any(&v126);
								if v127 {
									v130 = add_r(v108, splat(1u32 as u32));
									(v107, v108, v109) = (v126, v130, v125);
									continue 'l12;
								} else {
									v112 = v125;
									break 'b17;
								}
							} else {
								v112 = v109;
								break 'b17;
							}
						} else {
							v112 = v109;
							break 'b17;
						}
					}
					v113 = bic_r(v75, v76);
					v115 = bsl_r(v113, (lo::<1, 2>(v112)), v77);
					v48 = v115;
					break 'b5;
				}
			} else {
				v48 = v77;
				break 'b5;
			}
		} else {
			v48 = v34;
			break 'b5;
		}
	}
	return v48;
}

/// `packed_perm`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5f9183dacf738e1(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u64 {
	let mut v5: R<1>;
	let mut v9: R<1>;
	let mut v13: u64;
	let mut v16: i64;
	let mut v18: i32;
	let mut v24: u64;
	let mut v26: u32;
	let mut v29: u32;
	let mut v30: R<1>;
	let mut v31: u64;
	let mut v39: R<1>;
	let mut v40: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v41: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: u64;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: u32;
	'b4: {
		v5 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v13 = 0u64;
		v16 = (((40u32 & ((!7u32)))) as i64);
		v18 = (((a0.wrapping_add(40u64) as u64)) as *const i32).read_unaligned();
		v24 = a0.wrapping_add(((((v16.wrapping_add((((v18 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
		v26 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v26)) {
			(v29, v30, v31) = (0u32, v9, v13);
			'l3: loop {
				'b7: {
					v34 = v24.wrapping_add(((v29.wrapping_mul(200u32) as u64)));
					v36 = (((v34.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					if ((v36 == a1)) {
						v46 = orr_r(v30, v5);
						(v49, v50) = (v46, v34);
						break 'b7;
					} else {
						(v49, v50) = (v30, v31);
						break 'b7;
					}
				}
				v51 = bic_r(v5, v49);
				v52 = any(&v51);
				if v52 {
					v54 = v29.wrapping_add(1u32);
					if v52 {
						if ((v54 < v26)) {
							(v29, v30, v31) = (v54, v49, v50);
							continue 'l3;
						} else {
							(v39, v40) = (v49, v50);
							break 'b4;
						}
					} else {
						(v39, v40) = (v49, v50);
						break 'b4;
					}
				} else {
					(v39, v40) = (v49, v50);
					break 'b4;
				}
			}
		} else {
			(v39, v40) = (v9, v13);
			break 'b4;
		}
	}
	v41 = bic_r(v5, v39);
	return (if any(&v41) { 0u64 } else { v40 });
}

/// `consolidate_enc_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6546ccd41e37dc3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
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
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = i8f459d8a82fcc109(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_join_count_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6e512947a395cef(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v57, 176);
				v65 = (l64(v63)[first(&v57) & 7] as u64);
				v66 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v65);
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
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v109, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = (l64(v137)[first(&v109) & 7] as u64);
								v142 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v109, v141, v140);
								v144 = (((v142.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v147 = v144;
								break 'b25;
							} else {
								v147 = v42;
								break 'b25;
							}
						}
						v149 = (words1(bsl_r(v131, splat(0u32 as u32), splat(v147 as u32)))[first(&v57) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v86, a3, v149);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `rel_claim_rows`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6f759dec7175b97(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) -> R<1> {
	let mut v4: R<1>;
	let mut v14: R<1>;
	let mut v25: bool;
	let mut v26: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v35: u32;
	let mut v38: i64;
	let mut v41: i32;
	let mut v45: u32;
	let mut v48: u64;
	let mut v49: u32;
	let mut v50: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v63: u64;
	let mut v64: u64;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v76: u32;
	let mut v77: bool;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v187: u64;
	let mut v188: u32;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v87: R<1>;
	let mut v88: u32;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v92: u32;
	let mut v96: u32;
	let mut v97: u32;
	let mut v142: u32;
	let mut v146: u64;
	let mut v147: u32;
	let mut v151: u64;
	let mut v153: u64;
	let mut v113: u32;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v164: u32;
	let mut v123: u32;
	let mut v127: u64;
	let mut v128: R<2>;
	let mut v167: u32;
	let mut v171: u64;
	let mut v173: u64;
	let mut v134: u32;
	'b4: {
		v4 = k;
		v14 = R([vdupq_n_u32(0); 1]);
		v25 = false;
		v26 = a3.wrapping_add(40u32);
		v30 = (((a0.wrapping_add(((v26.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(((v26.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
		v35 = v26.wrapping_add(24u32);
		v38 = (((v35 & ((!7u32)))) as i64);
		v41 = (((a0.wrapping_add(((v35 as u64))) as u64)) as *const i32).read_unaligned();
		v45 = (v38.wrapping_add((((v41 as i64)).wrapping_mul((8i64 as i64)))) as u32);
		v48 = a0.wrapping_add(((v26.wrapping_add(12u32) as u64)));
		v49 = (((v48 as u64)) as *const u32).read_unaligned();
		v50 = v49.checked_div(4u32).unwrap_or(0);
		v53 = 1u64.wrapping_shl(((v50 as u64)) as u32).wrapping_sub(1u64);
		v54 = (v30 as u64);
		v55 = v53.wrapping_shl(v54 as u32);
		v57 = (v49.checked_rem(4u32).unwrap_or(0) as u64);
		v63 = v55.wrapping_add(v57.wrapping_mul(1u64.wrapping_shl(((v30.wrapping_add(v50).wrapping_sub(2u32) as u64)) as u32)));
		v64 = (a4 as u64);
		if ((v63 < v64)) {
			(v67, v68, v69, v70) = (v4, v49, splat(if v25 { u32::MAX } else { 0 }), v14);
			'l3: loop {
				'b11: {
					v76 = (1u64.wrapping_shl(((v30.wrapping_add(v68.checked_div(4u32).unwrap_or(0)).wrapping_sub(2u32) as u64)) as u32) as u32);
					v77 = any(&v67);
					if v77 {
						if ((0u32 < v34)) {
							(v87, v88, v89, v90) = (v67, 0u32, v69, v70);
							'l13: loop {
								'b19: {
									v92 = v45.wrapping_add(v88.wrapping_mul(776u32));
									v96 = (((base_on(&v87, (a0.wrapping_add(((v92.wrapping_add(0u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v97 = v76.wrapping_mul(v96);
									if ((v97 >= 16384u32)) {
										v113 = 16384u32;
										break 'b19;
									} else {
										v113 = 64u32;
										break 'b19;
									}
								}
								'b26: {
									v114 = i6c1ccd8afc557e80(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v87, a1, a2, v97, v113);
									v116 = ceq_r(v114, splat(4294967295u32 as u32));
									v117 = and_r(v87, v116);
									v118 = bsl_r(v117, splat(if false { u32::MAX } else { 0 }), v89);
									v119 = orr_r(v90, v117);
									v120 = bic_r(v87, v119);
									v121 = any(&v120);
									if v121 {
										v123 = v92.wrapping_add(8u32);
										v127 = a0.wrapping_add(((v123.wrapping_add(8u32.wrapping_mul(v68)) as u64)));
										v128 = cat_w(v114, R([vdupq_n_u32(0); 1]));
										(((v127 as u64)) as *mut i64).write_unaligned((l64(sub64(v128, splat64(((v92 as i64)) as u64)))[last(&v120)] as i64));
										break 'b26;
									} else {
										break 'b26;
									}
								}
								if v121 {
									v134 = v88.wrapping_add(1u32);
									if v121 {
										if ((v134 < v34)) {
											(v87, v88, v89, v90) = (v120, v134, v118, v119);
											continue 'l13;
										} else {
											(v100, v101) = (v119, v118);
											break 'b11;
										}
									} else {
										(v100, v101) = (v119, v118);
										break 'b11;
									}
								} else {
									(v100, v101) = (v119, v118);
									break 'b11;
								}
							}
						} else {
							(v100, v101) = (v70, v69);
							break 'b11;
						}
					} else {
						(v100, v101) = (v70, v69);
						break 'b11;
					}
				}
				'b18: {
					v102 = bic_r(v67, v100);
					v103 = any(&v102);
					if v103 {
						v142 = v68.wrapping_add(1u32);
						(((v48 as u64)) as *mut u32).write_unaligned(v142);
						v146 = a0.wrapping_add(((v26.wrapping_add(4u32) as u64)));
						v147 = v142.checked_div(4u32).unwrap_or(0);
						v151 = 1u64.wrapping_shl(((v147 as u64)) as u32).wrapping_sub(1u64).wrapping_shl(v54 as u32);
						v153 = (v142.checked_rem(4u32).unwrap_or(0) as u64);
						(((v146 as u64)) as *mut u32).write_unaligned(((v151.wrapping_add(v153.wrapping_mul(1u64.wrapping_shl(((v30.wrapping_add(v147).wrapping_sub(2u32) as u64)) as u32))) as u32)));
						break 'b18;
					} else {
						break 'b18;
					}
				}
				if v103 {
					v164 = v68.wrapping_add(1u32);
					if v103 {
						v167 = v164.checked_div(4u32).unwrap_or(0);
						v171 = 1u64.wrapping_shl(((v167 as u64)) as u32).wrapping_sub(1u64).wrapping_shl(v54 as u32);
						v173 = (v164.checked_rem(4u32).unwrap_or(0) as u64);
						if ((v171.wrapping_add(v173.wrapping_mul(1u64.wrapping_shl(((v30.wrapping_add(v167).wrapping_sub(2u32) as u64)) as u32))) < v64)) {
							(v67, v68, v69, v70) = (v102, v164, v101, v100);
							continue 'l3;
						} else {
							(v79, v80) = (v100, v101);
							break 'b4;
						}
					} else {
						(v79, v80) = (v100, v101);
						break 'b4;
					}
				} else {
					(v79, v80) = (v100, v101);
					break 'b4;
				}
			}
		} else {
			(v79, v80) = (v14, splat(if v25 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	'b12: {
		v81 = bic_r(v4, v79);
		v82 = any(&v81);
		if v82 {
			v187 = a0.wrapping_add(((v26.wrapping_add(0u32) as u64)));
			v188 = (((v187 as u64)) as *const u32).read_unaligned();
			(((v187 as u64)) as *mut u32).write_unaligned(v188.wrapping_add(a4));
			v191 = bsl_r(v81, splat(if true { u32::MAX } else { 0 }), v80);
			v194 = v191;
			break 'b12;
		} else {
			v194 = v80;
			break 'b12;
		}
	}
	return v194;
}

/// `wave_gate_pick_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic71547d7a67bcb2a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<1>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: bool;
	let mut v21: u32;
	let mut v22: bool;
	let mut v25: bool;
	let mut v26: bool;
	let mut v31: bool;
	let mut v29: bool;
	let mut v34: u32;
	let mut v35: bool;
	let mut v40: bool;
	let mut v43: u32;
	let mut v46: u32;
	'b3: {
		v4 = k;
		v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v14 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, v13);
		v15 = (((a2 as u64)) as *const u32).read_unaligned();
		v17 = (((v14.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
		v18 = (v17 != 0u32);
		if v18 {
			v21 = (((v14.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
			v22 = (v21 == 0u32);
			v25 = v22;
			break 'b3;
		} else {
			v25 = v18;
			break 'b3;
		}
	}
	'b6: {
		v26 = (v15 == 3u32);
		if v26 {
			v31 = v26;
			break 'b6;
		} else {
			v29 = (v15 == 4u32);
			if v29 {
				v34 = (((v14.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v35 = (v34 != 0u32);
				v31 = v35;
				break 'b6;
			} else {
				v31 = v29;
				break 'b6;
			}
		}
	}
	'b11: {
		if v25 {
			v40 = v31;
			break 'b11;
		} else {
			v40 = v25;
			break 'b11;
		}
	}
	'b14: {
		if v40 {
			v43 = (((v14.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v46 = v43;
			break 'b14;
		} else {
			v46 = 0u32;
			break 'b14;
		}
	}
	return v46;
}

/// `sk_byte`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7467ea88ee99355(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v6: R<1>;
	let mut v8: u8;
	let mut v10: R<2>;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v23: R<1>;
	let mut v24: u8;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	'b3: {
		v2 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v8 = 0u8;
		v10 = add64(a0, splat64(8u64 as u64));
		v11 = lda_u32(v10, v2);
		v13 = lda_u32(add64(a0, splat64(12u64 as u64)), v2);
		v15 = cge_r(v11, v13);
		v16 = and_r(v2, v15);
		v17 = any(&v16);
		if v17 {
			sta_u8(add64(a0, splat64(16u64 as u64)), v16, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)));
			(v23, v24) = (v16, 0u8);
			break 'b3;
		} else {
			(v23, v24) = (v6, v8);
			break 'b3;
		}
	}
	'b6: {
		v25 = bic_r(v2, v23);
		v26 = any(&v25);
		if v26 {
			v28 = lda_u64(a0, v25);
			v29 = lda_u32(v10, v25);
			sta_u32(v10, v25, add_r(v29, splat(1u32 as u32)));
			v34 = lda_u8(add64(v28, cat_w(v29, R([vdupq_n_u32(0); 1]))), v25);
			v35 = bsl_r(v25, v34, splat(v24 as u32));
			v38 = v35;
			break 'b6;
		} else {
			v38 = splat(v24 as u32);
			break 'b6;
		}
	}
	return v38;
}

/// `replace_rows_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic74ec9b9372e7d03(cx: Cx) {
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
	if7b684829fd363ee(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `plan_order_patterns_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic77bffc60c82b71e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v60 = (l64(v58)[first(&v52) & 7] as u64);
				v61 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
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
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_index`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic79b396e16ae8229(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v22: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: u64;
	let mut v48: u64;
	let mut v49: R<1>;
	let mut v50: u64;
	let mut v51: u64;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v10 = a0.wrapping_add(8u64);
	v11 = (((v10 as u64)) as *const u64).read_unaligned();
	v12 = a0.wrapping_add(40u64);
	v13 = (((v10 as u64)) as *const u64).read_unaligned();
	v14 = i169d9d8373896066(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v11, v12, v13, a1);
	(v16, v17, v18, v19) = (v1, v14, v5, splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v25 = cne_r(v17, splat(4294967295u32 as u32));
				v26 = and_r(v16, v25);
				v27 = any(&v26);
				if v27 {
					'b9: {
						v31 = ceq_r(v17, a2);
						v32 = and_r(v26, v31);
						v33 = orr_r(v18, v32);
						v34 = bic_r(v26, v33);
						v35 = any(&v34);
						if v35 {
							v38 = i0c233e87d8aa9942(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v34, a0, v17);
							v39 = v38;
							v40 = and_r(v34, v39);
							v42 = bsl_w(v40, add64(v19, splat64((1i64 as i64) as u64)), v19);
							v45 = v42;
							break 'b9;
						} else {
							v45 = v19;
							break 'b9;
						}
					}
					if v35 {
						v47 = (((v10 as u64)) as *const u64).read_unaligned();
						v48 = (((v10 as u64)) as *const u64).read_unaligned();
						v49 = ibd937002b7f15df2(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v34, v47, v12, v48, v17);
						v50 = (((v10 as u64)) as *const u64).read_unaligned();
						v51 = (((v10 as u64)) as *const u64).read_unaligned();
						v52 = ibd937002b7f15df2(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v34, v50, v12, v51, a1);
						v54 = clt_r(v49, v52);
						v55 = bic_r(v34, v54);
						v56 = bsl_r(v55, splat(4294967295u32 as u32), v49);
						(v16, v17, v18, v19) = (v34, v56, v33, v45);
						continue 'l1;
					} else {
						v22 = v45;
						break 'b6;
					}
				} else {
					v22 = v19;
					break 'b6;
				}
			} else {
				v22 = v19;
				break 'b6;
			}
		}
		return v22;
	}
}

/// `clif_f16_parent_step`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7d453ad919ffe0e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u64 {
	let mut v4: R<1>;
	let mut v14: u64;
	let mut v21: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v23: u64;
	let mut v26: u32;
	let mut v30: u64;
	let mut v32: u32;
	let mut v36: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	'b3: {
		v4 = k;
		if ((a3 == 0u32)) {
			v14 = (4294967295u32 as u64);
			v21 = v14;
			break 'b3;
		} else {
			v16 = a3.wrapping_sub(1u32);
			v17 = ia8e896c71dad6dc3(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v4, a0, a1, a2, 0u32, v16);
			if ((((v17 & 1u64)) == 0u64)) {
				v23 = (v16 as u64);
				v21 = v23;
				break 'b3;
			} else {
				v26 = (v17.wrapping_shr(2u64 as u32) as u32);
				if ((v26.wrapping_sub(1u32) >= a3)) {
					v30 = (4294967295u32 as u64);
					v21 = v30;
					break 'b3;
				} else {
					v32 = a3.wrapping_sub(v26);
					if ((((v17 & 2u64)) != 0u64)) {
						v36 = (v32 as u64);
						v21 = v36;
						break 'b3;
					} else {
						if ((v32 == 0u32)) {
							v40 = (4294967295u32 as u64);
							v21 = v40;
							break 'b3;
						} else {
							v42 = 1u64.wrapping_shl(32u64 as u32);
							v44 = (v42 | ((v32 as u64)));
							v21 = v44;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v21;
}

/// `rel_claim_rows`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic81b46b95e859019(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: u32) -> R<1> {
	let mut v4: R<1>;
	let mut v14: R<1>;
	let mut v25: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v38: R<2>;
	let mut v41: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v62: R<1>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v75: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v92: u32;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v95: bool;
	let mut v170: R<1>;
	let mut v172: R<2>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v108: u32;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v148: R<2>;
	let mut v149: R<1>;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v141: u32;
	let mut v167: R<1>;
	v4 = k;
	v14 = R([vdupq_n_u32(0); 1]);
	v25 = false;
	v26 = add_r(a3, splat(40u32 as u32));
	v27 = add_r(v26, splat(8u32 as u32));
	v30 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v27), 1);
	v31 = add_r(v26, splat(20u32 as u32));
	v34 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v31), 1);
	v35 = add_r(v26, splat(24u32 as u32));
	v38 = cat_w(and_r(v35, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
	v41 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v35), 1);
	v45 = lo::<1, 2>(add64(v38, mul64(sx64(v41), splat64((8i64 as i64) as u64))));
	v46 = add_r(v26, splat(12u32 as u32));
	v48 = add64(splat64(a0 as u64), cat_w(v46, R([vdupq_n_u32(0); 1])));
	v49 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v46), 1);
	(v51, v52, v53, v54) = (v4, v49, splat(if v25 { u32::MAX } else { 0 }), v14);
	'l1: loop {
		'b6: {
			v55 = any(&v51);
			if v55 {
				v62 = R(core::array::from_fn(|r| vshlq_u32(v52.0[r], vdupq_n_s32(-2))));
				v65 = sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v62, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64));
				v66 = cat_w(v30, R([vdupq_n_u32(0); 1]));
				v67 = shlv64(v65, and_r(lo::<1, 2>(v66), splat(63)));
				v69 = cat_w(and_r(v52, splat(3)), R([vdupq_n_u32(0); 1]));
				v75 = add64(v67, mul64(v69, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(sub_r(add_r(v30, v62), splat(2u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63)))));
				v78 = lt64(v75, splat64(((a4 as u64)) as u64));
				v79 = and_r(v51, v78);
				v80 = any(&v79);
				if v80 {
					v88 = lo::<1, 2>(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(sub_r(add_r(v30, R(core::array::from_fn(|r| vshlq_u32(v52.0[r], vdupq_n_s32(-2))))), splat(2u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
					(v91, v92, v93, v94) = (v79, 0u32, v53, v54);
					'l7: loop {
						'b15: {
							v95 = any(&v91);
							if v95 {
								v103 = clt_r(splat(v92 as u32), v34);
								v104 = and_r(v91, v103);
								v105 = any(&v104);
								if v105 {
									'b20: {
										v108 = v92.wrapping_mul(776u32);
										v109 = add_r(v45, splat(v108 as u32));
										v110 = add_r(v109, splat(0u32 as u32));
										v113 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v104, v110), 1);
										v114 = mul_r(v88, v113);
										v116 = cge_r(v114, splat(16384u32 as u32));
										v117 = bic_r(v104, v116);
										v119 = i5aac3bafc79ba964(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v104, a1, a2, v114, bsl_r(v117, splat(64u32 as u32), splat(16384u32 as u32)));
										v121 = ceq_r(v119, splat(4294967295u32 as u32));
										v122 = and_r(v104, v121);
										v123 = bsl_r(v122, splat(if false { u32::MAX } else { 0 }), v93);
										v124 = orr_r(v94, v122);
										v125 = bic_r(v104, v124);
										v126 = any(&v125);
										if v126 {
											v129 = add_r(v109, splat(8u32 as u32));
											v131 = add_r(v129, mul_r(splat(8u32 as u32), v52));
											v133 = add64(splat64(a0 as u64), cat_w(v131, R([vdupq_n_u32(0); 1])));
											v134 = cat_w(v119, R([vdupq_n_u32(0); 1]));
											{ let i = words1(v131); stj_u64(v125, sub64(v134, cat_w(v109, R([vdupq_n_u32(0); 1]))), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b20;
										} else {
											break 'b20;
										}
									}
									if v126 {
										v141 = v92.wrapping_add(1u32);
										(v91, v92, v93, v94) = (v125, v141, v123, v124);
										continue 'l7;
									} else {
										(v97, v98) = (v124, v123);
										break 'b15;
									}
								} else {
									(v97, v98) = (v94, v93);
									break 'b15;
								}
							} else {
								(v97, v98) = (v94, v93);
								break 'b15;
							}
						}
						'b21: {
							v99 = bic_r(v79, v97);
							v100 = any(&v99);
							if v100 {
								v144 = add_r(v52, splat(1u32 as u32));
								{ let i = words1(v46); stj_u32(v99, v144, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v146 = add_r(v26, splat(4u32 as u32));
								v148 = add64(splat64(a0 as u64), cat_w(v146, R([vdupq_n_u32(0); 1])));
								v149 = R(core::array::from_fn(|r| vshlq_u32(v144.0[r], vdupq_n_s32(-2))));
								v153 = shlv64(sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v149, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), and_r(lo::<1, 2>(v66), splat(63)));
								v155 = cat_w(and_r(v144, splat(3)), R([vdupq_n_u32(0); 1]));
								{ let i = words1(v146); stj_u32(v99, (lo::<1, 2>(add64(v153, mul64(v155, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(sub_r(add_r(v30, v149), splat(2u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))))))), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b21;
							} else {
								break 'b21;
							}
						}
						if v100 {
							v167 = add_r(v52, splat(1u32 as u32));
							(v51, v52, v53, v54) = (v99, v167, v98, v97);
							continue 'l1;
						} else {
							(v57, v58) = (v97, v98);
							break 'b6;
						}
					}
				} else {
					(v57, v58) = (v54, v53);
					break 'b6;
				}
			} else {
				(v57, v58) = (v54, v53);
				break 'b6;
			}
		}
		'b12: {
			v59 = bic_r(v4, v57);
			v60 = any(&v59);
			if v60 {
				v170 = add_r(v26, splat(0u32 as u32));
				v172 = add64(splat64(a0 as u64), cat_w(v170, R([vdupq_n_u32(0); 1])));
				v173 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v59, v170), 1);
				{ let i = words1(v170); stj_u32(v59, add_r(v173, splat(a4 as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v176 = bsl_r(v59, splat(if true { u32::MAX } else { 0 }), v58);
				v179 = v176;
				break 'b12;
			} else {
				v179 = v58;
				break 'b12;
			}
		}
		return v179;
	}
}


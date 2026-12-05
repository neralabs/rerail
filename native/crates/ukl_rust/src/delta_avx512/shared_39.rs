//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `consolidate_encwords_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i89e06c70e91f607c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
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
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 16], &v61, 176);
				v69 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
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
								v145 = i5cfeebe029688f6a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v61)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `room_of_room_of`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a545f5b233fa203(cx: Cx) {
	let mut v8: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u32;
	let mut v40: u64;
	let mut v47: i64;
	let mut v51: u32;
	let mut v52: u32;
	let mut v55: u32;
	let mut v59: u32;
	let mut v64: u32;
	let mut v69: u32;
	let mut v83: u32;
	let mut v84: R<1>;
	let mut v85: u32;
	let mut v86: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v92: u32;
	let mut v73: u32;
	let mut v78: u32;
	let mut v96: u32;
	let mut v100: u64;
	let mut v106: u64;
	let mut v107: u64;
	let mut v108: u64;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v114: u64;
	let mut v119: u32;
	let mut v120: bool;
	let mut v134: R<1>;
	let mut v131: u32;
	let mut v132: bool;
	let mut v125: u32;
	let mut v126: bool;
	let mut v135: bool;
	let mut v143: R<1>;
	let mut v139: u32;
	let mut v141: R<1>;
	let mut v156: u32;
	let mut v157: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v162: u32;
	let mut v163: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v168: u32;
	let mut v151: u32;
	let mut v145: i32;
	let mut v147: R<1>;
	let mut v169: R<2>;
	let mut v171: u64;
	let mut v174: u32;
	let mut v179: u64;
	let mut v180: u32;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v198: R<1>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v188: u64;
	let mut v189: u32;
	let mut v211: u32;
	let mut v208: R<1>;
	let mut v213: u64;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: u32;
	let mut v221: u32;
	let mut v228: u32;
	let mut v223: u32;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v268: u64;
	let mut v269: u64;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v275: u32;
	let mut v241: bool;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v243: R<1>;
	let mut v256: R<1>;
	let mut v258: R<1>;
	let mut v244: u32;
	let mut v262: R<1>;
	'b5: {
		v8 = R([vdupq_n_u32(u32::MAX); 1]);
		v9 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(3) as u64);
		v12 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v40 = (cx.tg as u64 + 0);
		v47 = 0i64;
		v51 = (((v11.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v52 = (((v11 as u64)) as *const u32).read_unaligned();
		if ((v35 != 0)) {
			v55 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v59 = (((v35.wrapping_add((((v36 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v55 >= v59)) {
				return;
			} else {
				v64 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v69 = (((v35.wrapping_add((((v36.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v64 >= v69)) {
					return;
				} else {
					v73 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v78 = (((v35.wrapping_add((((v36.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v73 >= v78)) {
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
	v83 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v84 = iota(cx.lid0);
	v85 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v86 = (cx.fp as u64 + 16896);
	v87 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v8, v9, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34);
	v89 = (cx.fp as u64 + 49664);
	{ let f = [(v89 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v87 as u64) as *mut u8, 176); }
	{ let f = [(v87 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v86 as u64) as *mut u8, 176); }
	v92 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v8, v13, v11, v83);
	if ((v92 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v96 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v8, v13, v11, v92);
			v100 = v10.wrapping_add((((v92.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v106 = ((v92.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v107 = v12.wrapping_add(v106);
			v108 = v13.wrapping_add(v106);
			v109 = v83.wrapping_sub(v96);
			v111 = ceq_r(v84, splat(0u32 as u32));
			v112 = any(&v111);
			if v112 {
				'b17: {
					v114 = v40.wrapping_add(0u64);
					v119 = (((v107.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v120 = (v109 >= v119);
					if v120 {
						v134 = splat(if v120 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v131 = (((v108.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v132 = (v131 != 0u32);
							if v132 {
								v143 = splat(if v132 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v139 = (((v108.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v141 = bsl_r(v111, splat(if ((v139 != 0u32)) { u32::MAX } else { 0 }), splat(if v132 { u32::MAX } else { 0 }));
								v143 = v141;
								break 'b24;
							}
						}
						v145 = (words1(and_r(v143, splat(1)))[first(&v111)] as i32);
						v147 = bsl_r(v111, splat(if ((v145 != 0)) { u32::MAX } else { 0 }), splat(if v120 { u32::MAX } else { 0 }));
						v134 = v147;
						break 'b17;
					}
				}
				'b26: {
					v135 = (words1(v134)[first(&v111)] != 0);
					if v135 {
						v151 = 1u32;
						break 'b26;
					} else {
						v151 = 0u32;
						break 'b26;
					}
				}
				(((v114 as u64)) as *mut u32).write_unaligned(v151);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v125 = (((v40.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v126 = (v125 != 0u32);
		if v126 {
			return;
		} else {
			v156 = (((v100.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v157 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v8, v86, v156);
			v159 = (((v100.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v160 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v8, v86, v159);
			v162 = (((v100.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v163 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v8, v86, v162);
			v165 = (((v100.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v166 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v8, v86, v165);
			v168 = 0u32;
			'l25: loop {
				v169 = fla(cx.fp as u64 + 30208, 32);
				v171 = ((v168 as u64)).wrapping_mul(4u64);
				{ let i = words1(iota(0)); stjf_u32(splat(0u32 as u32), |j| (((cx.fp as u64 + 30208).wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v174 = v168.wrapping_add(1u32);
				if ((v174 < 8u32)) {
					v168 = v174;
					continue 'l25;
				} else {
					v179 = (((v160.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
					v180 = (v179 as u32);
					(v182, v183, v184) = (v8, v84, splat64(v47 as u64));
					'l29: loop {
						'b34: {
							v185 = any(&v182);
							if v185 {
								v192 = clt_r(v183, splat(v180 as u32));
								v193 = and_r(v182, v192);
								v194 = any(&v193);
								if v194 {
									v198 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v183));
									v201 = ld_u64((0u64.wrapping_add((v160 as u64))) as *const u8, ix_on(v193, v198), 1);
									v202 = bsl_w(v193, v201, v184);
									i1e78ad98a4c10570(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v193, v157, (lo::<1, 2>(v202)), v169);
									if v194 {
										v208 = bsl_r(v193, add_r(v183, splat(v85 as u32)), v183);
										(v182, v183, v184) = (v193, v208, v202);
										continue 'l29;
									} else {
										break 'b34;
									}
								} else {
									break 'b34;
								}
							} else {
								break 'b34;
							}
						}
						v188 = (((v163.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
						v189 = (v188 as u32);
						v211 = 0u32;
						'l37: loop {
							'b40: {
								v213 = ((v211 as u64)).wrapping_mul(4u64);
								v215 = ld_u32(((cx.fp as u64 + 30208).wrapping_add((v213 as u64))) as *const u8, iota(0), 32);
								v216 = and_r(v84, splat(15));
								v217 = R(core::array::from_fn(|r| vshlq_u32(v84.0[r], vdupq_n_s32(-4))));
								v218 = v85.checked_div(16u32).unwrap_or(0);
								if ((v218 <= 1u32)) {
									v221 = { let v = words1(v215); let b = bits(&v8); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
									v228 = v221;
									break 'b40;
								} else {
									'b45: {
										v223 = { let v = words1(v215); let b = bits(&v8); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
										v225 = ceq_r(v216, splat(0u32 as u32));
										v226 = any(&v225);
										if v226 {
											{ let i = words1(v217); stj_u32(v225, splat(v223 as u32), |j| ((0u64.wrapping_add((v40 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											break 'b45;
										} else {
											break 'b45;
										}
									}
									(v238, v239, v240) = (v8, v216, splat(0u32 as u32));
									'l47: loop {
										'b54: {
											v241 = any(&v238);
											if v241 {
												v248 = clt_r(v239, splat(v218 as u32));
												v249 = and_r(v238, v248);
												v250 = any(&v249);
												if v250 {
													v256 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v249, v239), 4);
													v258 = bsl_r(v249, add_r(v240, v256), v240);
													if v250 {
														v262 = bsl_r(v249, add_r(v239, splat(16u32 as u32)), v239);
														(v238, v239, v240) = (v249, v262, v258);
														continue 'l47;
													} else {
														v243 = v258;
														break 'b54;
													}
												} else {
													v243 = v240;
													break 'b54;
												}
											} else {
												v243 = v240;
												break 'b54;
											}
										}
										v244 = { let v = words1(v243); let b = bits(&v8); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
										v228 = v244;
										break 'b40;
									}
								}
							}
							'b46: {
								if v112 {
									v268 = v166.wrapping_add(((320u32.wrapping_add(8u32.wrapping_mul(v211)) as u64)));
									v269 = (v228 as u64);
									(((v268 as u64)) as *mut u64).write_unaligned(v269.wrapping_add(((v189 as u64))));
									break 'b46;
								} else {
									break 'b46;
								}
							}
							v275 = v211.wrapping_add(1u32);
							if ((v275 < 8u32)) {
								v211 = v275;
								continue 'l37;
							} else {
								return;
							}
						}
					}
				}
			}
		}
	}
}

/// `same_cols`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a5921a504fe40ea(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u64, a4: R<1>, a5: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v12: i64;
	let mut v13: bool;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v24: R<1>;
	let mut v51: R<1>;
	v2 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v12 = 0i64;
	v13 = false;
	(v15, v16, v17, v18, v19) = (v2, splat(0u32 as u32), splat64(v12 as u64), splat(if v13 { u32::MAX } else { 0 }), v10);
	'l1: loop {
		'b6: {
			v20 = any(&v15);
			if v20 {
				v28 = clt_r(v16, splat(a5 as u32));
				v29 = and_r(v15, v28);
				v30 = any(&v29);
				if v30 {
					v33 = ib3a3ad45f879f80f(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v29, a0, a1, a2);
					v34 = fla(cx.fp as u64 + 14080, 80);
					i80e8115fc8e900cd(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v29, a0, v33);
					v36 = fla(cx.fp as u64 + 26112, 80);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 26112), &v29, 80);
					v38 = i06be970aa5c4b566(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v29, v34, a2, v16);
					v39 = bsl_w(v29, v38, v17);
					v40 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v29, splat64(a3 as u64), a4, v16);
					v42 = ne64(v39, v40);
					v43 = and_r(v29, v42);
					v44 = bsl_r(v43, splat(if false { u32::MAX } else { 0 }), v18);
					v45 = orr_r(v19, v43);
					v46 = bic_r(v29, v45);
					v47 = any(&v46);
					if v47 {
						v51 = bsl_r(v46, add_r(v16, splat(1u32 as u32)), v16);
						(v15, v16, v17, v18, v19) = (v46, v51, v39, v44, v45);
						continue 'l1;
					} else {
						(v22, v23) = (v45, v44);
						break 'b6;
					}
				} else {
					(v22, v23) = (v19, v18);
					break 'b6;
				}
			} else {
				(v22, v23) = (v19, v18);
				break 'b6;
			}
		}
		v24 = bic_r(v2, v22);
		return bsl_r(v24, splat(if true { u32::MAX } else { 0 }), v23);
	}
}

/// `ix_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a910612d2c2fb8b(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v1: R<1>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v17: R<2>;
	let mut v21: u64;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v44: u64;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v56: R<1>;
	let mut v58: R<2>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: R<1>;
	let mut v64: R<2>;
	'b3: {
		v1 = k;
		v8 = fla(cx.fp as u64 + 6912, 472);
		v9 = fla(cx.fp as u64 + 22016, 216);
		v10 = (l64(a0)[first(&v1)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			i5bccc2c5e689c368(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v1, a0);
			v17 = fla(cx.fp as u64 + 67584, 216);
			cpyb((cx.fp as u64 + 22016), (cx.fp as u64 + 67584), &v1, 216);
			break 'b3;
		} else {
			ie5f991b3c2380b5b(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v1, v10);
			v21 = (cx.fp as u64 + 67584);
			cpy(at((cx.fp as u64 + 22016), iota(0), 216), [(v21 as u64); 16], &v1, 216);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((cx.fp as u64 + 6912), iota(0), 472), at((cx.fp as u64 + 22016), iota(0), 216), &v1, 216);
		v25 = fla(cx.fp as u64 + 7128, 472);
		v27 = lda_u64(add64(a1, splat64(336u64 as u64)), v1);
		{ let i = words1(iota(0)); stj_u32(v1, (lo::<1, 2>(v27)), |j| (((cx.fp as u64 + 7128)).wrapping_add(i[j] as u64 * 472)) as *mut u8); }
		v30 = add64(v8, splat64(232u64 as u64));
		v31 = fla(cx.fp as u64 + 28928, 240);
		v32 = (l64(a1)[first(&v1)] as u64);
		v34 = eq64(a1, splat64(v32 as u64));
		v35 = bic_r(v1, v34);
		v36 = orr_r(v13, v35);
		v37 = any(&v36);
		if v37 {
			i4175f619492fa5c6(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v1, a0, a1);
			v40 = fla(cx.fp as u64 + 69120, 240);
			cpyb((cx.fp as u64 + 28928), (cx.fp as u64 + 69120), &v1, 240);
			break 'b6;
		} else {
			idcf40b6cf3cf8ee9(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v1, v10, v32);
			v44 = (cx.fp as u64 + 69120);
			cpy(at((cx.fp as u64 + 28928), iota(0), 240), [(v44 as u64); 16], &v1, 240);
			break 'b6;
		}
	}
	cpy(at((cx.fp as u64 + 6912).wrapping_add(232u64), iota(0), 472), at((cx.fp as u64 + 28928), iota(0), 240), &v1, 240);
	v48 = fla(cx.fp as u64 + 7132, 472);
	v49 = i2b9bde1ca668e064(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v1, v30);
	{ let i = words1(iota(0)); stj_u32(v1, v49, |j| (((cx.fp as u64 + 7132)).wrapping_add(i[j] as u64 * 472)) as *mut u8); }
	v51 = fla(cx.fp as u64 + 7136, 472);
	v52 = ld_u32(((cx.fp as u64 + 7128)) as *const u8, iota(0), 472);
	v56 = lda_u32(add64(a1, cat_w(add_r(v52, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
	{ let i = words1(iota(0)); stj_u32(v1, v56, |j| (((cx.fp as u64 + 7136)).wrapping_add(i[j] as u64 * 472)) as *mut u8); }
	v58 = fla(cx.fp as u64 + 7140, 472);
	{ let i = words1(iota(0)); stj_u32(v1, splat(1u32 as u32), |j| (((cx.fp as u64 + 7140)).wrapping_add(i[j] as u64 * 472)) as *mut u8); }
	v61 = v1;
	'l7: loop {
		'b12: {
			v62 = any(&v61);
			if v62 {
				v67 = ld_u32(((cx.fp as u64 + 7140)) as *const u8, iota(0), 472);
				v68 = ld_u32(((cx.fp as u64 + 7132)) as *const u8, iota(0), 472);
				v70 = clt_r(v67, v68);
				v71 = and_r(v61, v70);
				v72 = any(&v71);
				if v72 {
					v75 = ld_u32(((cx.fp as u64 + 7140)) as *const u8, iota(0), 472);
					{ let i = words1(iota(0)); stj_u32(v71, mul_r(v75, splat(2u32 as u32)), |j| (((cx.fp as u64 + 7140)).wrapping_add(i[j] as u64 * 472)) as *mut u8); }
					v61 = v71;
					continue 'l7;
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		v64 = fla(cx.fp as u64 + 36864, 472);
		cpyb((cx.fp as u64 + 36864), (cx.fp as u64 + 6912), &v1, 472);
		return ;
	}
}

/// `ch_lower`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a911f7e5bb1df86(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: u32, a4: R<1>) -> R<1> {
	let mut v23: R<1>;
	let mut v31: u32;
	let mut v33: i64;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: u64;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v68: R<1>;
	let mut v71: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v95: R<2>;
	let mut v99: R<2>;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: u64;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v128: R<1>;
	let mut v131: R<1>;
	let mut v132: i64;
	let mut v133: R<1>;
	let mut v136: R<2>;
	let mut v141: R<2>;
	let mut v146: R<2>;
	let mut v147: R<1>;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v160: R<2>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v170: R<2>;
	let mut v171: R<1>;
	let mut v177: R<2>;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v220: R<2>;
	let mut v224: R<2>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v298: bool;
	let mut v290: R<1>;
	let mut v291: bool;
	let mut v237: R<1>;
	let mut v240: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v312: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: bool;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v476: bool;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<1>;
	let mut v326: R<1>;
	let mut v330: R<2>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: bool;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v345: R<2>;
	let mut v346: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: bool;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v342: R<1>;
	let mut v343: bool;
	let mut v491: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: bool;
	let mut v482: R<1>;
	let mut v483: bool;
	let mut v380: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: bool;
	let mut v419: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: bool;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v1267: R<1>;
	let mut v1268: bool;
	let mut v383: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v390: R<1>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v535: R<1>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v538: R<1>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v517: R<2>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: u64;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: bool;
	let mut v1319: R<1>;
	let mut v1320: R<1>;
	let mut v1323: R<1>;
	let mut v1324: R<1>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v543: R<1>;
	let mut v546: R<2>;
	let mut v550: R<2>;
	let mut v1325: R<1>;
	let mut v1326: bool;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v1371: R<1>;
	let mut v1372: R<1>;
	let mut v1373: R<1>;
	let mut v1374: R<1>;
	let mut v1375: R<1>;
	let mut v559: R<2>;
	let mut v563: R<2>;
	let mut v1376: bool;
	let mut v566: R<2>;
	let mut v567: R<2>;
	let mut v568: R<2>;
	let mut v569: R<1>;
	let mut v570: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v582: R<1>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v593: R<1>;
	let mut v595: R<1>;
	let mut v596: R<1>;
	let mut v597: R<1>;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: R<1>;
	let mut v603: R<1>;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v1385: R<1>;
	let mut v1386: R<1>;
	let mut v1387: bool;
	let mut v1378: R<1>;
	let mut v1379: R<1>;
	let mut v1380: R<1>;
	let mut v610: bool;
	let mut v1390: R<1>;
	let mut v1392: R<1>;
	let mut v1393: R<1>;
	let mut v1394: R<1>;
	let mut v1395: R<1>;
	let mut v1396: R<1>;
	let mut v1397: bool;
	let mut v1381: R<1>;
	let mut v1382: bool;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: bool;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v1400: R<2>;
	let mut v1401: R<2>;
	let mut v1402: R<1>;
	let mut v1403: R<1>;
	let mut v1405: R<1>;
	let mut v1407: R<1>;
	let mut v1408: R<1>;
	let mut v1409: R<1>;
	let mut v1410: bool;
	let mut v1413: R<1>;
	let mut v1414: R<1>;
	let mut v1415: R<1>;
	let mut v1500: R<1>;
	let mut v626: R<2>;
	let mut v627: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v633: R<1>;
	let mut v634: bool;
	let mut v617: R<1>;
	let mut v618: bool;
	let mut v1419: R<2>;
	let mut v1420: R<1>;
	let mut v1422: R<1>;
	let mut v1423: R<1>;
	let mut v1424: R<1>;
	let mut v1425: R<1>;
	let mut v1426: R<1>;
	let mut v1427: R<1>;
	let mut v1433: R<1>;
	let mut v1434: R<1>;
	let mut v1437: R<1>;
	let mut v1438: R<1>;
	let mut v1439: R<1>;
	let mut v1440: R<1>;
	let mut v1416: R<1>;
	let mut v1417: bool;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v639: R<1>;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v646: bool;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: bool;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v1442: R<1>;
	let mut v1443: R<1>;
	let mut v1444: R<1>;
	let mut v1445: R<1>;
	let mut v1446: R<1>;
	let mut v1448: R<1>;
	let mut v1449: R<1>;
	let mut v1450: R<1>;
	let mut v1451: R<1>;
	let mut v1452: R<1>;
	let mut v1453: bool;
	let mut v1490: R<1>;
	let mut v656: R<1>;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v659: bool;
	let mut v653: R<1>;
	let mut v654: bool;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v722: R<1>;
	let mut v715: R<1>;
	let mut v716: bool;
	let mut v1457: R<1>;
	let mut v1473: R<2>;
	let mut v1474: R<2>;
	let mut v1481: R<2>;
	let mut v1482: R<2>;
	let mut v662: R<2>;
	let mut v663: R<1>;
	let mut v665: R<1>;
	let mut v668: R<1>;
	let mut v678: R<1>;
	let mut v723: bool;
	let mut v1264: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v737: R<2>;
	let mut v738: R<2>;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v731: R<2>;
	let mut v732: R<2>;
	let mut v739: bool;
	let mut v760: R<1>;
	let mut v763: R<1>;
	let mut v764: R<1>;
	let mut v765: bool;
	let mut v741: R<1>;
	let mut v742: R<2>;
	let mut v743: R<2>;
	let mut v802: R<1>;
	let mut v803: R<1>;
	let mut v804: R<1>;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v815: R<1>;
	let mut v816: R<1>;
	let mut v818: R<1>;
	let mut v819: R<1>;
	let mut v820: R<1>;
	let mut v822: R<1>;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v825: bool;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v830: R<1>;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v836: R<1>;
	let mut v837: R<1>;
	let mut v772: R<2>;
	let mut v773: R<1>;
	let mut v775: R<2>;
	let mut v776: R<1>;
	let mut v777: R<1>;
	let mut v778: R<1>;
	let mut v779: bool;
	let mut v744: R<1>;
	let mut v746: R<1>;
	let mut v747: R<1>;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v841: R<1>;
	let mut v844: R<1>;
	let mut v845: R<1>;
	let mut v846: R<1>;
	let mut v847: bool;
	let mut v838: R<1>;
	let mut v839: bool;
	let mut v782: R<1>;
	let mut v784: R<2>;
	let mut v786: R<1>;
	let mut v789: R<1>;
	let mut v790: R<2>;
	let mut v850: R<1>;
	let mut v851: R<1>;
	let mut v852: bool;
	let mut v855: R<1>;
	let mut v891: R<1>;
	let mut v894: R<1>;
	let mut v895: R<1>;
	let mut v896: bool;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v795: bool;
	let mut v875: R<1>;
	let mut v876: R<1>;
	let mut v877: R<1>;
	let mut v878: bool;
	let mut v881: R<1>;
	let mut v858: R<1>;
	let mut v859: R<1>;
	let mut v860: R<1>;
	let mut v861: R<1>;
	let mut v862: R<1>;
	let mut v863: R<1>;
	let mut v864: R<1>;
	let mut v866: R<1>;
	let mut v867: R<1>;
	let mut v868: R<1>;
	let mut v869: R<1>;
	let mut v870: R<1>;
	let mut v872: R<1>;
	let mut v873: R<1>;
	let mut v900: R<1>;
	let mut v901: R<1>;
	let mut v902: R<1>;
	let mut v903: R<1>;
	let mut v904: bool;
	let mut v907: R<1>;
	let mut v908: R<1>;
	let mut v909: R<1>;
	let mut v910: R<1>;
	let mut v911: R<1>;
	let mut v912: R<1>;
	let mut v913: R<1>;
	let mut v914: R<1>;
	let mut v915: R<1>;
	let mut v916: R<1>;
	let mut v917: R<1>;
	let mut v918: R<1>;
	let mut v919: R<1>;
	let mut v920: R<1>;
	let mut v798: R<1>;
	let mut v884: R<1>;
	let mut v885: R<1>;
	let mut v888: R<1>;
	let mut v882: R<1>;
	let mut v972: R<1>;
	let mut v973: R<1>;
	let mut v974: R<1>;
	let mut v975: R<1>;
	let mut v977: R<1>;
	let mut v978: R<1>;
	let mut v979: R<1>;
	let mut v980: R<1>;
	let mut v982: R<1>;
	let mut v983: R<1>;
	let mut v984: R<1>;
	let mut v986: R<1>;
	let mut v987: R<1>;
	let mut v988: R<1>;
	let mut v989: R<1>;
	let mut v992: R<1>;
	let mut v993: R<1>;
	let mut v994: R<1>;
	let mut v995: R<1>;
	let mut v930: R<2>;
	let mut v943: R<2>;
	let mut v945: R<1>;
	let mut v953: R<2>;
	let mut v960: R<2>;
	let mut v961: R<2>;
	let mut v1113: R<1>;
	let mut v1114: R<1>;
	let mut v1115: R<1>;
	let mut v1116: R<1>;
	let mut v889: R<1>;
	let mut v997: R<1>;
	let mut v998: R<1>;
	let mut v999: bool;
	let mut v1117: bool;
	let mut v1001: R<2>;
	let mut v1002: R<1>;
	let mut v1003: R<1>;
	let mut v1004: R<1>;
	let mut v1005: R<1>;
	let mut v1006: bool;
	let mut v1009: R<1>;
	let mut v1010: R<1>;
	let mut v1011: R<1>;
	let mut v1012: R<1>;
	let mut v1013: R<1>;
	let mut v1014: R<1>;
	let mut v1015: R<1>;
	let mut v1016: R<1>;
	let mut v1137: R<1>;
	let mut v1138: R<1>;
	let mut v1139: bool;
	let mut v1119: R<1>;
	let mut v1120: R<1>;
	let mut v1023: R<2>;
	let mut v1024: R<2>;
	let mut v1025: R<1>;
	let mut v1027: R<1>;
	let mut v1030: R<1>;
	let mut v1018: R<1>;
	let mut v1019: R<1>;
	let mut v1020: R<1>;
	let mut v1021: bool;
	let mut v1142: R<2>;
	let mut v1143: R<1>;
	let mut v1144: R<2>;
	let mut v1145: R<2>;
	let mut v1146: R<1>;
	let mut v1147: R<1>;
	let mut v1149: R<1>;
	let mut v1153: R<2>;
	let mut v1156: R<1>;
	let mut v1157: R<1>;
	let mut v1158: bool;
	let mut v1130: R<1>;
	let mut v1132: R<1>;
	let mut v1133: R<1>;
	let mut v1134: R<1>;
	let mut v1031: R<1>;
	let mut v1032: R<1>;
	let mut v1033: bool;
	let mut v1098: R<1>;
	let mut v1101: R<1>;
	let mut v1161: R<2>;
	let mut v1162: R<1>;
	let mut v1163: R<1>;
	let mut v1166: R<1>;
	let mut v1167: R<1>;
	let mut v1168: R<1>;
	let mut v1169: R<1>;
	let mut v1174: R<2>;
	let mut v1175: R<1>;
	let mut v1176: R<1>;
	let mut v1177: bool;
	let mut v1180: R<1>;
	let mut v1181: R<1>;
	let mut v1182: R<1>;
	let mut v1035: R<2>;
	let mut v1036: R<2>;
	let mut v1037: R<1>;
	let mut v1039: R<1>;
	let mut v1040: R<1>;
	let mut v1041: bool;
	let mut v1106: R<1>;
	let mut v1107: R<1>;
	let mut v1108: R<1>;
	let mut v1109: R<1>;
	let mut v1111: R<1>;
	let mut v1221: R<1>;
	let mut v1222: R<1>;
	let mut v1223: R<1>;
	let mut v1224: R<1>;
	let mut v1225: R<1>;
	let mut v1226: R<1>;
	let mut v1227: bool;
	let mut v1183: R<1>;
	let mut v1185: R<1>;
	let mut v1188: R<1>;
	let mut v1189: R<1>;
	let mut v1192: R<1>;
	let mut v1204: R<2>;
	let mut v1205: R<2>;
	let mut v1212: R<2>;
	let mut v1213: R<2>;
	let mut v1218: R<1>;
	let mut v1219: bool;
	let mut v1049: R<1>;
	let mut v1051: R<1>;
	let mut v1052: R<1>;
	let mut v1053: R<1>;
	let mut v1054: R<1>;
	let mut v1055: R<1>;
	let mut v1056: bool;
	let mut v1231: R<1>;
	let mut v1234: R<1>;
	let mut v1235: R<1>;
	let mut v1236: R<1>;
	let mut v1237: bool;
	let mut v1260: R<1>;
	let mut v1061: R<1>;
	let mut v1062: R<1>;
	let mut v1064: R<1>;
	let mut v1065: R<1>;
	let mut v1066: R<1>;
	let mut v1067: R<1>;
	let mut v1069: R<1>;
	let mut v1070: R<1>;
	let mut v1071: R<1>;
	let mut v1072: R<1>;
	let mut v1074: R<1>;
	let mut v1075: R<1>;
	let mut v1076: R<1>;
	let mut v1078: R<1>;
	let mut v1079: R<1>;
	let mut v1080: R<1>;
	let mut v1081: R<1>;
	let mut v1083: R<1>;
	let mut v1086: R<1>;
	let mut v1087: R<1>;
	let mut v1088: R<1>;
	let mut v1089: R<1>;
	let mut v1090: R<1>;
	let mut v1091: R<1>;
	let mut v1092: R<1>;
	let mut v1240: R<1>;
	let mut v1243: R<1>;
	let mut v1093: R<1>;
	let mut v1094: R<1>;
	let mut v1095: R<1>;
	let mut v1244: bool;
	let mut v1247: R<1>;
	let mut v1248: R<1>;
	let mut v1249: R<1>;
	let mut v1251: R<1>;
	let mut v1253: R<1>;
	let mut v1256: R<1>;
	'b5: {
		v23 = k;
		v31 = 0u32;
		v33 = 0i64;
		v50 = ibee892ac101a7e2f(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v23, a0, a2);
		v52 = ceq_r(v50, splat(4294967295u32 as u32));
		v53 = and_r(v23, v52);
		v54 = bic_r(v23, v53);
		v55 = any(&v54);
		if v55 {
			'b6: {
				v57 = add64(a0, splat64(176u64 as u64));
				v58 = lda_u32(v57, v54);
				v59 = idac04f6a5cce5652(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v54, a0, v58, a2);
				v60 = fla(cx.fp as u64 + 25856, 80);
				v61 = (l64(a0)[first(&v54)] as u64);
				v63 = eq64(a0, splat64(v61 as u64));
				v64 = bic_r(v54, v63);
				v65 = any(&v64);
				if v65 {
					ieb6c497fb8be5d0a(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v54, a0, v59);
					v71 = fla(cx.fp as u64 + 37888, 80);
					cpyb((cx.fp as u64 + 25856), (cx.fp as u64 + 37888), &v54, 80);
					break 'b6;
				} else {
					i80e8115fc8e900cd(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v54, v61, v59);
					v75 = fla(cx.fp as u64 + 37888, 80);
					cpyb((cx.fp as u64 + 25856), (cx.fp as u64 + 37888), &v54, 80);
					break 'b6;
				}
			}
			'b9: {
				v78 = i06be970aa5c4b566(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v54, v60, a2, splat(0u32 as u32));
				v79 = lda_u32(v57, v54);
				v80 = idac04f6a5cce5652(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v54, a0, v79, a2);
				if v65 {
					ieb6c497fb8be5d0a(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v54, a0, v80);
					v83 = fla(cx.fp as u64 + 37888, 80);
					cpyb((cx.fp as u64 + 25856), (cx.fp as u64 + 37888), &v54, 80);
					break 'b9;
				} else {
					i80e8115fc8e900cd(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v54, v61, v80);
					v87 = fla(cx.fp as u64 + 37888, 80);
					cpyb((cx.fp as u64 + 25856), (cx.fp as u64 + 37888), &v54, 80);
					break 'b9;
				}
			}
			'b12: {
				v90 = i06be970aa5c4b566(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v54, v60, a2, splat(1u32 as u32));
				v91 = lda_u32(v57, v54);
				v92 = idac04f6a5cce5652(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v54, a0, v91, a2);
				if v65 {
					ieb6c497fb8be5d0a(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v54, a0, v92);
					v95 = fla(cx.fp as u64 + 37888, 80);
					cpyb((cx.fp as u64 + 25856), (cx.fp as u64 + 37888), &v54, 80);
					break 'b12;
				} else {
					i80e8115fc8e900cd(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v54, v61, v92);
					v99 = fla(cx.fp as u64 + 37888, 80);
					cpyb((cx.fp as u64 + 25856), (cx.fp as u64 + 37888), &v54, 80);
					break 'b12;
				}
			}
			v102 = i06be970aa5c4b566(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v54, v60, a2, splat(2u32 as u32));
			v103 = ifeab2b2cc49a72f0(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v54, a0, a1, v78, v90);
			v105 = lda_u32(add64(a1, splat64(412u64 as u64)), v54);
			v106 = cat_w(v105, R([vdupq_n_u32(0); 1]));
			v108 = lda_u32(add64(a1, splat64(408u64 as u64)), v54);
			v109 = cat_w(v108, R([vdupq_n_u32(0); 1]));
			v110 = i7a3e07f6b03740d1(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v54, a0, v78, v90, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			(v112, v113, v114, v115, v116, v117, v118, v119, v120, v121) = (v54, v110, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat64(v33 as u64), splat(0u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
			'l13: loop {
				'b18: {
					v122 = any(&v112);
					if v122 {
						v199 = cne_r(v113, splat(4294967295u32 as u32));
						v200 = and_r(v112, v199);
						v201 = any(&v200);
						if v201 {
							'b23: {
								v204 = i7c212243d8d56565(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v200, a0, v113);
								v205 = bsl_w(v200, v204, v114);
								v206 = i007a21cff63c34f9(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v200, a0, v113);
								v207 = bsl_w(v200, v206, v115);
								v208 = bsl_r(v200, splat(if false { u32::MAX } else { 0 }), v116);
								v210 = lda_u32(add64(a0, splat64(180u64 as u64)), v200);
								v211 = idac04f6a5cce5652(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v200, a0, v210, v113);
								v212 = (l64(a0)[first(&v200)] as u64);
								v214 = eq64(a0, splat64(v212 as u64));
								v215 = bic_r(v200, v214);
								v216 = any(&v215);
								if v216 {
									ieb6c497fb8be5d0a(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v200, a0, v211);
									v220 = fla(cx.fp as u64 + 37888, 80);
									cpyb((cx.fp as u64 + 25856), (cx.fp as u64 + 37888), &v200, 80);
									break 'b23;
								} else {
									i80e8115fc8e900cd(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v200, v212, v211);
									v224 = fla(cx.fp as u64 + 37888, 80);
									cpyb((cx.fp as u64 + 25856), (cx.fp as u64 + 37888), &v200, 80);
									break 'b23;
								}
							}
							'b32: {
								v227 = i06be970aa5c4b566(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v200, v60, v113, splat(4u32 as u32));
								v228 = bsl_w(v200, v227, v117);
								v230 = ne64(v228, v106);
								v231 = and_r(v200, v230);
								v233 = bsl_r(v231, add_r(v118, splat(1u32 as u32)), v118);
								v234 = (a3 > 0u32);
								if v234 {
									v237 = bsl_r(v231, ceq_r(v233, splat(a3 as u32)), splat(if v234 { u32::MAX } else { 0 }));
									v240 = v237;
									break 'b32;
								} else {
									v240 = splat(if v234 { u32::MAX } else { 0 });
									break 'b32;
								}
							}
							v241 = v240;
							v242 = and_r(v231, v241);
							v243 = bsl_r(v242, v113, v119);
							v244 = bsl_r(v242, v120, v121);
							v246 = bsl_r(v200, add_r(v120, splat(1u32 as u32)), v120);
							v247 = bic_r(v200, v53);
							v248 = any(&v247);
							if v248 {
								v250 = i7a3e07f6b03740d1(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v247, a0, v78, v90, v208, v205, v207);
								v251 = bsl_r(v247, v250, v113);
								(v112, v113, v114, v115, v116, v117, v118, v119, v120, v121) = (v247, v251, v205, v207, v208, v228, v233, v243, v246, v244);
								continue 'l13;
							} else {
								(v124, v125, v126, v127) = (v233, v244, v246, v243);
								break 'b18;
							}
						} else {
							(v124, v125, v126, v127) = (v118, v121, v120, v119);
							break 'b18;
						}
					} else {
						(v124, v125, v126, v127) = (v118, v121, v120, v119);
						break 'b18;
					}
				}
				'b25: {
					v128 = ceq_r(v103, R([vdupq_n_u32(0); 1]));
					v131 = and_r(v128, ceq_r(splat(a3 as u32), add_r(v124, splat(1u32 as u32))));
					v132 = ((-1i64 as i32) as i64);
					v133 = i69f6faa29e691b4f(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v54, a0, v78, v90, splat64(v132 as u64), splat64(v132 as u64));
					v136 = add64(a1, cat_w(add_r(a4, splat(0u32 as u32)), R([vdupq_n_u32(0); 1])));
					sta_u32(v136, v54, (lo::<1, 2>(v78)));
					v141 = add64(a1, cat_w(add_r(a4, splat(4u32 as u32)), R([vdupq_n_u32(0); 1])));
					sta_u32(v141, v54, (lo::<1, 2>(v90)));
					v146 = add64(a1, cat_w(add_r(a4, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
					v147 = lo::<1, 2>(v102);
					sta_u32(v146, v54, v147);
					v151 = add64(a1, cat_w(add_r(a4, splat(12u32 as u32)), R([vdupq_n_u32(0); 1])));
					v152 = i4fbce10923070860(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v54, a0, v78);
					sta_u32(v151, v54, v152);
					sta_u32(add64(a1, cat_w(add_r(a4, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v54, v125);
					v160 = add64(a1, cat_w(add_r(a4, splat(20u32 as u32)), R([vdupq_n_u32(0); 1])));
					v161 = v103;
					v162 = bic_r(v54, v161);
					v163 = v131;
					v164 = bic_r(v162, v163);
					sta_u32(v160, v54, bsl_r(v162, bsl_r(v164, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)));
					v170 = add64(a1, cat_w(add_r(a4, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
					v171 = bic_r(v54, v163);
					sta_u32(v170, v54, add_r(v126, bsl_r(v171, splat(0u32 as u32), splat(1u32 as u32))));
					v177 = add64(a1, cat_w(add_r(a4, splat(28u32 as u32)), R([vdupq_n_u32(0); 1])));
					sta_u32(v177, v54, splat(0u32 as u32));
					sta_u32(add64(a1, cat_w(add_r(a4, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v54, v133);
					sta_u32(add64(a1, cat_w(add_r(a4, splat(36u32 as u32)), R([vdupq_n_u32(0); 1]))), v54, a2);
					sta_u32(add64(a1, cat_w(add_r(a4, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v54, splat(a3 as u32));
					sta_u32(add64(a1, cat_w(add_r(a4, splat(44u32 as u32)), R([vdupq_n_u32(0); 1]))), v54, splat(0u32 as u32));
					v195 = and_r(v54, v163);
					v196 = any(&v195);
					if v196 {
						sta_u32(add64(a1, cat_w(add_r(a4, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v195, splat(7u32 as u32));
						sta_u32(add64(a1, cat_w(add_r(a4, splat(52u32 as u32)), R([vdupq_n_u32(0); 1]))), v195, v147);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v195, v133);
						sta_u32(add64(a1, cat_w(add_r(a4, splat(60u32 as u32)), R([vdupq_n_u32(0); 1]))), v195, splat(511u32 as u32));
						sta_u32(add64(a1, cat_w(add_r(a4, splat(64u32 as u32)), R([vdupq_n_u32(0); 1]))), v195, splat(4294967295u32 as u32));
						sta_u32(add64(a1, cat_w(add_r(a4, splat(68u32 as u32)), R([vdupq_n_u32(0); 1]))), v195, splat(4294967295u32 as u32));
						sta_u32(add64(a1, cat_w(add_r(a4, splat(72u32 as u32)), R([vdupq_n_u32(0); 1]))), v195, splat(0u32 as u32));
						(v293, v294, v295, v296, v297) = (v195, splat(0u32 as u32), splat(0u32 as u32), v53, splat(0u32 as u32));
						'l24: loop {
							'b35: {
								v298 = any(&v293);
								if v298 {
									v307 = clt_r(v294, v133);
									v308 = and_r(v293, v307);
									v309 = any(&v308);
									if v309 {
										'b47: {
											v312 = ic2d6728df8e35630(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v308, a0, v78, v90, splat64(v132 as u64), splat64(v132 as u64), v294);
											v314 = ceq_r(v312, splat(4294967295u32 as u32));
											v315 = and_r(v308, v314);
											v316 = bsl_r(v315, splat(8u32 as u32), v295);
											v317 = orr_r(v296, v315);
											v318 = bic_r(v308, v317);
											v319 = any(&v318);
											if v319 {
												'b53: {
													v322 = cat_w(v312, R([vdupq_n_u32(0); 1]));
													v323 = fla(cx.fp as u64 + 13056, 8);
													v324 = ib3e4aa8657a4a04e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v318, a0, v78, v322, v323);
													v326 = add_r(splat(20u32 as u32), mul_r(splat(4u32 as u32), v294));
													v330 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v326)), R([vdupq_n_u32(0); 1])));
													sta_u32(v330, v318, splat(0u32 as u32));
													v333 = ceq_r(v324, splat(1u32 as u32));
													v334 = and_r(v318, v333);
													v335 = bic_r(v318, v333);
													v336 = any(&v334);
													if v336 {
														v345 = ld64n((cx.fp as u64 + 13056) as u64);
														v346 = i23a6f9abc625dcb9(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v334, a1, a4, v326, v345);
														v348 = cne_r(v346, splat(4294967295u32 as u32));
														v349 = and_r(v334, v348);
														v350 = bic_r(v334, v348);
														v351 = bsl_r(v349, splat(3u32 as u32), v324);
														v357 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v346, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v349);
														v358 = bsl_r(v349, v357, splat(0u32 as u32));
														v359 = any(&v350);
														if v359 {
															v380 = bsl_r(v350, orr_r(splat(65024u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v294.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), v358);
															(v362, v363) = (v351, v380);
															break 'b53;
														} else {
															(v362, v363) = (v351, v358);
															break 'b53;
														}
													} else {
														(v362, v363) = (v324, splat(0u32 as u32));
														break 'b53;
													}
												}
												v365 = ceq_r(v362, splat(6u32 as u32));
												v366 = and_r(v335, v365);
												v367 = bic_r(v335, v365);
												v368 = bsl_r(v366, splat(6u32 as u32), v316);
												v369 = orr_r(v317, v366);
												v371 = ceq_r(v362, splat(0u32 as u32));
												v372 = and_r(v367, v371);
												v373 = bsl_r(v372, splat(8u32 as u32), v368);
												v374 = orr_r(v369, v372);
												v375 = bic_r(v318, v374);
												v376 = any(&v375);
												if v376 {
													v383 = ceq_r(v362, splat(4u32 as u32));
													v386 = orr_r(v383, ceq_r(v362, splat(5u32 as u32)));
													v387 = and_r(v375, v386);
													v390 = bsl_r(v387, orr_r(v297, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v294.0[r], vdupq_n_u32(31))))))), v297);
													sta_u32(v330, v375, v362);
													sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v326, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v375, v363);
													v402 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v326, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1])));
													v403 = ld64n((cx.fp as u64 + 13056) as u64);
													sta_u32(v402, v375, (lo::<1, 2>(v403)));
													v410 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v326, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
													v411 = ld64n((cx.fp as u64 + 13056) as u64);
													sta_u32(v410, v375, (lo::<1, 2>(shr64(v411, (32u64 as u32) % 64))));
													(v339, v340, v341) = (v374, v373, v390);
													break 'b47;
												} else {
													(v339, v340, v341) = (v374, v373, v297);
													break 'b47;
												}
											} else {
												(v339, v340, v341) = (v317, v316, v297);
												break 'b47;
											}
										}
										v342 = bic_r(v308, v339);
										v343 = any(&v342);
										if v343 {
											v419 = bsl_r(v342, add_r(v294, splat(1u32 as u32)), v294);
											(v293, v294, v295, v296, v297) = (v342, v419, v340, v339, v341);
											continue 'l24;
										} else {
											(v300, v301, v302) = (v339, v341, v340);
											break 'b35;
										}
									} else {
										(v300, v301, v302) = (v296, v297, v295);
										break 'b35;
									}
								} else {
									(v300, v301, v302) = (v296, v297, v295);
									break 'b35;
								}
							}
							v303 = bic_r(v195, v300);
							v304 = any(&v303);
							if v304 {
								sta_u32(add64(a1, cat_w(add_r(a4, splat(76u32 as u32)), R([vdupq_n_u32(0); 1]))), v303, v301);
								v429 = bsl_r(v303, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v133))), splat(12u32 as u32));
								v430 = bsl_r(v303, splat(1u32 as u32), splat(0u32 as u32));
								v431 = bsl_r(v303, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
								(v284, v285, v286, v287, v288, v289) = (v300, v294, v302, v429, v431, v430);
								break 'b25;
							} else {
								(v284, v285, v286, v287, v288, v289) = (v300, v294, v302, splat(12u32 as u32), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32));
								break 'b25;
							}
						}
					} else {
						(v284, v285, v286, v287, v288, v289) = (v53, splat(v31 as u32), splat(0u32 as u32), splat(12u32 as u32), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32));
						break 'b25;
					}
				}
				v290 = bic_r(v54, v284);
				v291 = any(&v290);
				if v291 {
					(v436, v437, v438, v439, v440, v441, v442, v443, v444, v445, v446, v447, v448, v449, v450, v451, v452, v453, v454, v455, v456, v457, v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473, v474, v475) = (v290, splat(0u32 as u32), v285, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64(v33 as u64), splat64(v33 as u64), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), v286, v284, v287, splat(v31 as u32), splat64(v33 as u64), splat64(v33 as u64), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), v288, splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), splat(v31 as u32), v289, splat(v31 as u32));
					'l36: loop {
						'b50: {
							v476 = any(&v436);
							if v476 {
								v486 = clt_r(v437, v126);
								v487 = and_r(v436, v486);
								v488 = any(&v487);
								if v488 {
									'b64: {
										v491 = ceq_r(v437, splat(0u32 as u32));
										v493 = and_r(v491, cne_r(v127, splat(4294967295u32 as u32)));
										v494 = v493;
										v495 = and_r(v487, v494);
										v496 = bic_r(v487, v494);
										v497 = bsl_r(v495, v127, v438);
										v498 = any(&v496);
										if v498 {
											'b67: {
												v501 = i7a3e07f6b03740d1(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v496, a0, v78, v90, v439, v440, v441);
												v502 = bsl_r(v496, v501, v497);
												v504 = ceq_r(v502, v127);
												v505 = and_r(v496, v504);
												v506 = any(&v505);
												if v506 {
													v526 = i7c212243d8d56565(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v505, a0, v502);
													v527 = bsl_w(v505, v526, v440);
													v528 = i007a21cff63c34f9(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v505, a0, v502);
													v529 = bsl_w(v505, v528, v441);
													v530 = bsl_r(v505, splat(if false { u32::MAX } else { 0 }), v439);
													v531 = i7a3e07f6b03740d1(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v505, a0, v78, v90, v530, v527, v529);
													v532 = bsl_r(v505, v531, v502);
													(v535, v536, v537, v538) = (v532, v527, v529, v530);
													break 'b67;
												} else {
													(v535, v536, v537, v538) = (v502, v440, v441, v439);
													break 'b67;
												}
											}
											v539 = i7c212243d8d56565(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v496, a0, v535);
											v540 = bsl_w(v496, v539, v536);
											v541 = i007a21cff63c34f9(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v496, a0, v535);
											v542 = bsl_w(v496, v541, v537);
											v543 = bsl_r(v496, splat(if false { u32::MAX } else { 0 }), v538);
											(v509, v510, v511, v512) = (v535, v543, v540, v542);
											break 'b64;
										} else {
											(v509, v510, v511, v512) = (v497, v439, v440, v441);
											break 'b64;
										}
									}
									'b71: {
										v513 = i7c212243d8d56565(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v487, a0, v509);
										v514 = fla(cx.fp as u64 + 13056, 8);
										v515 = i007a21cff63c34f9(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v487, a0, v509);
										{ let i = words1(iota(0)); stj_u64(v487, v515, |j| (((cx.fp as u64 + 13056)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v517 = add64(a0, splat64(180u64 as u64));
										v518 = lda_u32(v517, v487);
										v519 = idac04f6a5cce5652(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v487, a0, v518, v509);
										v520 = (l64(a0)[first(&v487)] as u64);
										v522 = eq64(a0, splat64(v520 as u64));
										v523 = bic_r(v487, v522);
										v524 = any(&v523);
										if v524 {
											ieb6c497fb8be5d0a(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v487, a0, v519);
											v546 = fla(cx.fp as u64 + 37888, 80);
											cpyb((cx.fp as u64 + 25856), (cx.fp as u64 + 37888), &v487, 80);
											break 'b71;
										} else {
											i80e8115fc8e900cd(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v487, v520, v519);
											v550 = fla(cx.fp as u64 + 37888, 80);
											cpyb((cx.fp as u64 + 25856), (cx.fp as u64 + 37888), &v487, 80);
											break 'b71;
										}
									}
									'b77: {
										v553 = i06be970aa5c4b566(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v487, v60, v509, splat(4u32 as u32));
										v554 = bsl_w(v487, v553, v442);
										v555 = lda_u32(v517, v487);
										v556 = idac04f6a5cce5652(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v487, a0, v555, v509);
										if v524 {
											ieb6c497fb8be5d0a(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v487, a0, v556);
											v559 = fla(cx.fp as u64 + 37888, 80);
											cpyb((cx.fp as u64 + 25856), (cx.fp as u64 + 37888), &v487, 80);
											break 'b77;
										} else {
											i80e8115fc8e900cd(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v487, v520, v556);
											v563 = fla(cx.fp as u64 + 37888, 80);
											cpyb((cx.fp as u64 + 25856), (cx.fp as u64 + 37888), &v487, 80);
											break 'b77;
										}
									}
									v566 = i06be970aa5c4b566(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v487, v60, v509, splat(5u32 as u32));
									v567 = bsl_w(v487, v566, v443);
									v568 = ld64n((cx.fp as u64 + 13056) as u64);
									v569 = i69f6faa29e691b4f(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v487, a0, v78, v90, v513, v568);
									v570 = ceq_r(v127, splat(4294967295u32 as u32));
									v572 = orr_r(v570, v491);
									v573 = and_r(v487, v572);
									v574 = bic_r(v487, v572);
									v575 = bsl_r(v573, v437, v444);
									v576 = sub_r(v437, splat(1u32 as u32));
									v578 = cgt_r(v437, v125);
									v579 = and_r(v574, v578);
									v580 = bic_r(v574, v578);
									v582 = bsl_r(v580, splat(0u32 as u32), bsl_r(v579, splat(1u32 as u32), v445));
									v584 = bsl_r(v574, add_r(v576, v582), v575);
									v585 = eq64(v554, v106);
									v587 = orr_r(v570, v585);
									v588 = and_r(v487, v587);
									v589 = bic_r(v487, v587);
									v590 = bsl_r(v588, splat(0u32 as u32), v446);
									v591 = and_r(v589, v494);
									v592 = bic_r(v589, v494);
									v593 = bsl_r(v591, splat(2u32 as u32), v447);
									v595 = clt_r(v584, v125);
									v596 = and_r(v592, v595);
									v597 = bic_r(v592, v595);
									v599 = bsl_r(v597, splat(3u32 as u32), bsl_r(v596, splat(4u32 as u32), v448));
									v600 = bsl_r(v592, v599, v593);
									v601 = bsl_r(v589, v600, v590);
									(v603, v604, v605, v606, v607, v608, v609) = (v487, splat(0u32 as u32), v449, v450, v451, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
									'l80: loop {
										'b92: {
											v610 = any(&v603);
											if v610 {
												v621 = clt_r(v604, v569);
												v622 = and_r(v603, v621);
												v623 = any(&v622);
												if v623 {
													'b105: {
														v626 = ld64n((cx.fp as u64 + 13056) as u64);
														v627 = ic2d6728df8e35630(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v622, a0, v78, v90, v513, v626, v604);
														v629 = ceq_r(v627, splat(4294967295u32 as u32));
														v630 = and_r(v622, v629);
														v631 = bsl_r(v630, splat(8u32 as u32), v606);
														v632 = orr_r(v607, v630);
														v633 = bic_r(v622, v632);
														v634 = any(&v633);
														if v634 {
															v637 = cat_w(v627, R([vdupq_n_u32(0); 1]));
															v638 = fla(cx.fp as u64 + 15872, 8);
															v639 = ib3e4aa8657a4a04e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v633, a0, v78, v637, v638);
															v641 = ceq_r(v639, splat(0u32 as u32));
															v642 = and_r(v633, v641);
															v643 = bsl_r(v642, splat(8u32 as u32), v631);
															v644 = orr_r(v632, v642);
															v645 = bic_r(v633, v644);
															v646 = any(&v645);
															if v646 {
																'b118: {
																	v656 = ceq_r(v639, splat(1u32 as u32));
																	v657 = v656;
																	v658 = and_r(v645, v657);
																	v659 = any(&v658);
																	if v659 {
																		v662 = ld64n((cx.fp as u64 + 15872) as u64);
																		v663 = i23a6f9abc625dcb9(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v658, a1, a4, v452, v662);
																		v665 = bsl_r(v658, ceq_r(v663, splat(4294967295u32 as u32)), v656);
																		v668 = v665;
																		break 'b118;
																	} else {
																		v668 = v656;
																		break 'b118;
																	}
																}
																v669 = v668;
																v670 = and_r(v645, v669);
																v671 = bsl_r(v670, splat(if true { u32::MAX } else { 0 }), v608);
																v673 = ceq_r(v639, splat(6u32 as u32));
																v674 = and_r(v645, v673);
																v675 = bsl_r(v674, splat(if true { u32::MAX } else { 0 }), v609);
																(v649, v650, v651, v652) = (v644, v643, v671, v675);
																break 'b105;
															} else {
																(v649, v650, v651, v652) = (v644, v643, v608, v609);
																break 'b105;
															}
														} else {
															(v649, v650, v651, v652) = (v632, v631, v608, v609);
															break 'b105;
														}
													}
													v653 = bic_r(v622, v649);
													v654 = any(&v653);
													if v654 {
														v678 = bsl_r(v653, add_r(v604, splat(1u32 as u32)), v604);
														(v603, v604, v605, v606, v607, v608, v609) = (v653, v678, v627, v650, v649, v651, v652);
														continue 'l80;
													} else {
														(v612, v613, v614, v615, v616) = (v649, v650, v651, v652, v627);
														break 'b92;
													}
												} else {
													(v612, v613, v614, v615, v616) = (v607, v606, v608, v609, v605);
													break 'b92;
												}
											} else {
												(v612, v613, v614, v615, v616) = (v607, v606, v608, v609, v605);
												break 'b92;
											}
										}
										'b108: {
											v617 = bic_r(v487, v612);
											v618 = any(&v617);
											if v618 {
												'b115: {
													v681 = v585;
													v682 = and_r(v617, v681);
													v683 = bic_r(v617, v681);
													v684 = bsl_r(v682, splat(4294967295u32 as u32), v453);
													v685 = any(&v683);
													if v685 {
														v718 = i84b340e7d997daa9(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v683, a1, v567, v569);
														v719 = bsl_r(v683, v718, v684);
														v722 = v719;
														break 'b115;
													} else {
														v722 = v684;
														break 'b115;
													}
												}
												'b122: {
													v723 = any(&v682);
													if v723 {
														(v734, v735, v736, v737, v738) = (v682, splat(0u32 as u32), splat(4294967295u32 as u32), v454, v455);
														'l121: loop {
															'b129: {
																v739 = any(&v734);
																if v739 {
																	v760 = clt_r(v735, splat(6u32 as u32));
																	v763 = and_r(v760, ceq_r(v736, splat(4294967295u32 as u32)));
																	v764 = and_r(v734, v763);
																	v765 = any(&v764);
																	if v765 {
																		'b139: {
																			v772 = add64(a1, cat_w(add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(7u32 as u32), v735))), R([vdupq_n_u32(0); 1])));
																			v773 = lda_u32(v772, v764);
																			v775 = bsl_w(v764, cat_w(v773, R([vdupq_n_u32(0); 1])), v737);
																			v776 = ne64(v775, splat64((0i64 as i64) as u64));
																			v777 = v776;
																			v778 = and_r(v764, v777);
																			v779 = any(&v778);
																			if v779 {
																				v782 = lda_u32(v772, v778);
																				v784 = bsl_w(v778, cat_w(v782, R([vdupq_n_u32(0); 1])), v738);
																				v786 = bsl_r(v778, eq64(v784, v567), v776);
																				(v789, v790) = (v786, v784);
																				break 'b139;
																			} else {
																				(v789, v790) = (v776, v738);
																				break 'b139;
																			}
																		}
																		v791 = v789;
																		v792 = and_r(v764, v791);
																		v793 = bsl_r(v792, v735, v736);
																		v794 = bic_r(v764, v612);
																		v795 = any(&v794);
																		if v795 {
																			v798 = bsl_r(v794, add_r(v735, splat(1u32 as u32)), v735);
																			(v734, v735, v736, v737, v738) = (v794, v798, v793, v775, v790);
																			continue 'l121;
																		} else {
																			(v741, v742, v743) = (v793, v775, v790);
																			break 'b129;
																		}
																	} else {
																		(v741, v742, v743) = (v736, v737, v738);
																		break 'b129;
																	}
																} else {
																	(v741, v742, v743) = (v736, v737, v738);
																	break 'b129;
																}
															}
															v744 = bic_r(v682, v612);
															v746 = ceq_r(v741, splat(4294967295u32 as u32));
															v747 = and_r(v744, v746);
															v748 = bsl_r(v747, splat(7u32 as u32), v613);
															v749 = orr_r(v612, v747);
															v750 = bic_r(v744, v749);
															v752 = orr_r(v614, v615);
															v753 = and_r(v750, v752);
															v754 = bsl_r(v753, splat(5u32 as u32), v748);
															v755 = orr_r(v749, v753);
															v756 = bic_r(v750, v755);
															v757 = bsl_r(v756, splat(5u32 as u32), v616);
															v758 = bsl_r(v756, v741, v456);
															(v727, v728, v729, v730, v731, v732) = (v754, v755, v757, v758, v742, v743);
															break 'b122;
														}
													} else {
														(v727, v728, v729, v730, v731, v732) = (v613, v612, v616, v456, v454, v455);
														break 'b122;
													}
												}
												'b132: {
													if v685 {
														v802 = eq64(v554, v109);
														v803 = and_r(v683, v802);
														v804 = bic_r(v683, v802);
														v807 = and_r(ceq_r(v493, R([vdupq_n_u32(0); 1])), v614);
														v808 = and_r(v803, v807);
														v809 = bsl_r(v808, splat(4u32 as u32), v727);
														v810 = orr_r(v728, v808);
														v811 = bic_r(v803, v810);
														v812 = and_r(v811, v494);
														v813 = bic_r(v811, v494);
														v815 = bsl_r(v813, splat(4u32 as u32), bsl_r(v812, splat(1u32 as u32), v457));
														v816 = bsl_r(v811, v815, v729);
														v818 = ceq_r(v722, splat(4294967295u32 as u32));
														v819 = and_r(v811, v818);
														v820 = bic_r(v811, v818);
														v822 = bsl_r(v820, v722, bsl_r(v819, splat(255u32 as u32), v458));
														v823 = bsl_r(v811, v822, v730);
														v824 = bsl_r(v811, splat(1u32 as u32), splat(0u32 as u32));
														v825 = any(&v804);
														if v825 {
															'b142: {
																v841 = and_r(v615, v128);
																v844 = orr_r(v614, and_r(v841, ceq_r(v131, R([vdupq_n_u32(0); 1]))));
																v845 = v844;
																v846 = bic_r(v804, v845);
																v847 = any(&v846);
																if v847 {
																	'b149: {
																		v850 = v128;
																		v851 = and_r(v846, v850);
																		v852 = any(&v851);
																		if v852 {
																			'b153: {
																				v875 = eq64(v567, v102);
																				v876 = v875;
																				v877 = bic_r(v851, v876);
																				v878 = any(&v877);
																				if v878 {
																					v884 = i44c2ae085864ad94(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v877, a0, v567);
																					v885 = bsl_r(v877, v884, v875);
																					v888 = v885;
																					break 'b153;
																				} else {
																					v888 = v875;
																					break 'b153;
																				}
																			}
																			v889 = bsl_r(v851, v888, v128);
																			v881 = v889;
																			break 'b149;
																		} else {
																			v881 = v128;
																			break 'b149;
																		}
																	}
																	v882 = bsl_r(v846, v881, v844);
																	v855 = v882;
																	break 'b142;
																} else {
																	v855 = v844;
																	break 'b142;
																}
															}
															v858 = orr_r(v493, and_r(v855, v459));
															v859 = and_r(v804, v858);
															v860 = bic_r(v804, v858);
															v861 = bsl_r(v859, splat(1u32 as u32), v460);
															v862 = v855;
															v863 = and_r(v860, v862);
															v864 = bic_r(v860, v862);
															v866 = bsl_r(v864, splat(3u32 as u32), bsl_r(v863, splat(2u32 as u32), v461));
															v867 = bsl_r(v860, v866, v861);
															v868 = bsl_r(v804, v867, v816);
															v869 = and_r(v804, v818);
															v870 = bic_r(v804, v818);
															v872 = bsl_r(v870, v722, bsl_r(v869, splat(255u32 as u32), v462));
															v873 = bsl_r(v804, v872, v823);
															(v828, v829, v830, v831, v832, v833, v834, v835, v836, v837) = (v810, v868, v873, v824, v809, v815, v822, v867, v866, v872);
															break 'b132;
														} else {
															(v828, v829, v830, v831, v832, v833, v834, v835, v836, v837) = (v810, v816, v823, v824, v809, v815, v822, v460, v461, v462);
															break 'b132;
														}
													} else {
														(v828, v829, v830, v831, v832, v833, v834, v835, v836, v837) = (v728, v729, v730, splat(0u32 as u32), v727, v457, v458, v460, v461, v462);
														break 'b132;
													}
												}
												v838 = bic_r(v617, v828);
												v839 = any(&v838);
												if v839 {
													'b152: {
														v891 = ceq_r(v829, splat(1u32 as u32));
														v894 = orr_r(v891, ceq_r(v829, splat(2u32 as u32)));
														v895 = and_r(v838, v894);
														v896 = any(&v895);
														if v896 {
															'b154: {
																v900 = ceq_r(v722, splat(4294967295u32 as u32));
																v901 = and_r(v895, v900);
																v902 = bic_r(v895, v900);
																v903 = bsl_r(v901, splat(4294967295u32 as u32), v463);
																v904 = any(&v902);
																if v904 {
																	v972 = ceq_r(v722, splat(2u32 as u32));
																	v973 = and_r(v902, v972);
																	v974 = bic_r(v902, v972);
																	v975 = bsl_r(v973, splat(3u32 as u32), v464);
																	v977 = ceq_r(v722, splat(3u32 as u32));
																	v978 = and_r(v974, v977);
																	v979 = bic_r(v974, v977);
																	v980 = bsl_r(v978, splat(2u32 as u32), v465);
																	v982 = ceq_r(v722, splat(6u32 as u32));
																	v983 = and_r(v979, v982);
																	v984 = bic_r(v979, v982);
																	v986 = bsl_r(v984, splat(1u32 as u32), bsl_r(v983, splat(4294967295u32 as u32), v466));
																	v987 = bsl_r(v979, v986, v980);
																	v988 = bsl_r(v974, v987, v975);
																	v989 = bsl_r(v902, v988, v903);
																	(v992, v993, v994, v995) = (v989, v988, v987, v986);
																	break 'b154;
																} else {
																	(v992, v993, v994, v995) = (v903, v464, v465, v466);
																	break 'b154;
																}
															}
															'b162: {
																v997 = cne_r(v992, splat(4294967295u32 as u32));
																v998 = and_r(v895, v997);
																v999 = any(&v998);
																if v999 {
																	'b166: {
																		v1001 = ld64n((cx.fp as u64 + 13056) as u64);
																		v1002 = ic2d6728df8e35630(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v998, a0, v78, v90, v513, v1001, v992);
																		v1003 = cne_r(v1002, splat(4294967295u32 as u32));
																		v1004 = v1003;
																		v1005 = and_r(v998, v1004);
																		v1006 = any(&v1005);
																		if v1006 {
																			v1023 = cat_w(v1002, R([vdupq_n_u32(0); 1]));
																			v1024 = fla(cx.fp as u64 + 17664, 8);
																			v1025 = ib3e4aa8657a4a04e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1005, a0, v78, v1023, v1024);
																			v1027 = bsl_r(v1005, ceq_r(v1025, splat(1u32 as u32)), v1003);
																			v1030 = v1027;
																			break 'b166;
																		} else {
																			v1030 = v1003;
																			break 'b166;
																		}
																	}
																	v1031 = v1030;
																	v1032 = and_r(v998, v1031);
																	v1033 = any(&v1032);
																	if v1033 {
																		v1035 = fla(cx.fp as u64 + 17664, 8);
																		v1036 = ld64n((cx.fp as u64 + 17664) as u64);
																		v1037 = i23a6f9abc625dcb9(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1032, a1, a4, v452, v1036);
																		v1039 = cne_r(v1037, splat(4294967295u32 as u32));
																		v1040 = and_r(v1032, v1039);
																		v1041 = any(&v1040);
																		if v1041 {
																			'b187: {
																				v1049 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1037, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1040);
																				v1051 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1049.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																				v1052 = bsl_r(v1040, v1051, v467);
																				v1053 = clt_r(v1052, splat(6u32 as u32));
																				v1054 = v1053;
																				v1055 = and_r(v1040, v1054);
																				v1056 = any(&v1055);
																				if v1056 {
																					v1061 = bsl_r(v1055, and_r(R(core::array::from_fn(|r| vshlq_u32(v1049.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v468);
																					v1062 = bsl_r(v1055, v1051, v469);
																					v1064 = ceq_r(v1062, splat(2u32 as u32));
																					v1065 = and_r(v1055, v1064);
																					v1066 = bic_r(v1055, v1064);
																					v1067 = bsl_r(v1065, splat(3u32 as u32), v470);
																					v1069 = ceq_r(v1062, splat(3u32 as u32));
																					v1070 = and_r(v1066, v1069);
																					v1071 = bic_r(v1066, v1069);
																					v1072 = bsl_r(v1070, splat(2u32 as u32), v471);
																					v1074 = ceq_r(v1062, splat(6u32 as u32));
																					v1075 = and_r(v1071, v1074);
																					v1076 = bic_r(v1071, v1074);
																					v1078 = bsl_r(v1076, splat(1u32 as u32), bsl_r(v1075, splat(4294967295u32 as u32), v472));
																					v1079 = bsl_r(v1071, v1078, v1072);
																					v1080 = bsl_r(v1066, v1079, v1067);
																					v1081 = bsl_r(v1055, v1080, v473);
																					v1083 = bsl_r(v1055, ceq_r(v1061, v1081), v1053);
																					(v1086, v1087, v1088, v1089, v1090, v1091, v1092) = (v1083, v1061, v1062, v1080, v1079, v1078, v1081);
																					break 'b187;
																				} else {
																					(v1086, v1087, v1088, v1089, v1090, v1091, v1092) = (v1053, v468, v469, v470, v471, v472, v473);
																					break 'b187;
																				}
																			}
																			v1093 = v1086;
																			v1094 = and_r(v1040, v1093);
																			v1095 = bsl_r(v1094, v1049, splat(4294967295u32 as u32));
																			(v1009, v1010, v1011, v1012, v1013, v1014, v1015, v1016) = (v1095, v1052, v1087, v1088, v1089, v1090, v1091, v1092);
																			break 'b162;
																		} else {
																			(v1009, v1010, v1011, v1012, v1013, v1014, v1015, v1016) = (splat(4294967295u32 as u32), v467, v468, v469, v470, v471, v472, v473);
																			break 'b162;
																		}
																	} else {
																		(v1009, v1010, v1011, v1012, v1013, v1014, v1015, v1016) = (splat(4294967295u32 as u32), v467, v468, v469, v470, v471, v472, v473);
																		break 'b162;
																	}
																} else {
																	(v1009, v1010, v1011, v1012, v1013, v1014, v1015, v1016) = (splat(4294967295u32 as u32), v467, v468, v469, v470, v471, v472, v473);
																	break 'b162;
																}
															}
															'b173: {
																v1018 = cne_r(v1009, splat(4294967295u32 as u32));
																v1019 = and_r(v895, v1018);
																v1020 = bic_r(v895, v1018);
																v1021 = any(&v1019);
																if v1021 {
																	v1098 = bsl_r(v1019, and_r(v1009, splat(255u32 as u32)), splat(255u32 as u32));
																	v1101 = v1098;
																	break 'b173;
																} else {
																	v1101 = splat(255u32 as u32);
																	break 'b173;
																}
															}
															v1106 = orr_r(ceq_r(and_r(v103, ceq_r(v722, splat(6u32 as u32))), R([vdupq_n_u32(0); 1])), v493);
															v1107 = and_r(v1020, v1106);
															v1108 = bsl_r(v1107, v474, splat(4294967295u32 as u32));
															v1109 = bsl_r(v1107, v474, v1101);
															v1111 = bsl_r(v1107, add_r(v474, splat(1u32 as u32)), v474);
															(v907, v908, v909, v910, v911, v912, v913, v914, v915, v916, v917, v918, v919, v920) = (v1108, v1109, v992, v993, v994, v995, v1010, v1011, v1012, v1013, v1014, v1015, v1016, v1111);
															break 'b152;
														} else {
															(v907, v908, v909, v910, v911, v912, v913, v914, v915, v916, v917, v918, v919, v920) = (splat(4294967295u32 as u32), splat(255u32 as u32), v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473, v474);
															break 'b152;
														}
													}
													sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v452)), R([vdupq_n_u32(0); 1]))), v838, v829);
													v930 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v452, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1])));
													sta_u32(v930, v838, (lo::<1, 2>(v567)));
													sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v452, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v838, v569);
													v943 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v452, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
													v945 = orr_r(v830, R(core::array::from_fn(|r| vshlq_u32(v601.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
													sta_u32(v943, v838, orr_r(v945, R(core::array::from_fn(|r| vshlq_u32(v831.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))));
													v953 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v452, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1])));
													sta_u32(v953, v838, (lo::<1, 2>(v513)));
													v960 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v452, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1])));
													v961 = ld64n((cx.fp as u64 + 13056) as u64);
													sta_u32(v960, v838, (lo::<1, 2>(v961)));
													sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v452, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v838, v907);
													(v1113, v1114, v1115, v1116) = (v838, splat(0u32 as u32), v475, splat(0u32 as u32));
													'l155: loop {
														'b165: {
															v1117 = any(&v1113);
															if v1117 {
																v1137 = clt_r(v1114, v569);
																v1138 = and_r(v1113, v1137);
																v1139 = any(&v1138);
																if v1139 {
																	'b176: {
																		v1142 = ld64n((cx.fp as u64 + 13056) as u64);
																		v1143 = ic2d6728df8e35630(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1138, a0, v78, v90, v513, v1142, v1114);
																		v1144 = cat_w(v1143, R([vdupq_n_u32(0); 1]));
																		v1145 = fla(cx.fp as u64 + 17664, 8);
																		v1146 = ib3e4aa8657a4a04e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1138, a0, v78, v1144, v1145);
																		v1147 = add_r(v452, splat(8u32 as u32));
																		v1149 = add_r(v1147, mul_r(splat(4u32 as u32), v1114));
																		v1153 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1149)), R([vdupq_n_u32(0); 1])));
																		sta_u32(v1153, v1138, splat(0u32 as u32));
																		v1156 = ceq_r(v1146, splat(1u32 as u32));
																		v1157 = and_r(v1138, v1156);
																		v1158 = any(&v1157);
																		if v1158 {
																			v1161 = ld64n((cx.fp as u64 + 17664) as u64);
																			v1162 = i23a6f9abc625dcb9(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1157, a1, a4, v1149, v1161);
																			v1163 = cne_r(v1162, splat(4294967295u32 as u32));
																			v1166 = and_r(v1163, cge_r(v1162, v452));
																			v1167 = and_r(v1157, v1166);
																			v1168 = bic_r(v1157, v1166);
																			v1169 = bsl_r(v1167, splat(3u32 as u32), v1146);
																			v1174 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1162, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1])));
																			v1175 = lda_u32(v1174, v1167);
																			v1176 = bsl_r(v1167, v1175, splat(0u32 as u32));
																			v1177 = any(&v1168);
																			if v1177 {
																				v1221 = v1163;
																				v1222 = and_r(v1168, v1221);
																				v1223 = bic_r(v1168, v1221);
																				v1224 = bsl_r(v1222, splat(2u32 as u32), v1169);
																				v1225 = lda_u32(v1174, v1222);
																				v1226 = bsl_r(v1222, v1225, v1176);
																				v1227 = any(&v1223);
																				if v1227 {
																					'b188: {
																						v1231 = and_r(v103, cne_r(v722, splat(4294967295u32 as u32)));
																						v1234 = and_r(v1231, ceq_r(v1114, splat(0u32 as u32)));
																						v1235 = and_r(v1223, v1234);
																						v1236 = bic_r(v1223, v1234);
																						v1237 = any(&v1235);
																						if v1237 {
																							v1240 = bsl_r(v1235, splat(65535u32 as u32), v1226);
																							v1243 = v1240;
																							break 'b188;
																						} else {
																							v1243 = v1226;
																							break 'b188;
																						}
																					}
																					v1244 = any(&v1236);
																					if v1244 {
																						v1247 = ceq_r(v722, splat(4294967295u32 as u32));
																						v1248 = and_r(v1236, v1247);
																						v1249 = bic_r(v1236, v1247);
																						v1251 = bsl_r(v1249, v722, bsl_r(v1248, splat(254u32 as u32), v1115));
																						v1253 = orr_r(v908, R(core::array::from_fn(|r| vshlq_u32(v1251.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
																						v1256 = bsl_r(v1236, orr_r(v1253, R(core::array::from_fn(|r| vshlq_u32(v1114.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), v1243);
																						(v1180, v1181, v1182) = (v1224, v1256, v1251);
																						break 'b176;
																					} else {
																						(v1180, v1181, v1182) = (v1224, v1243, v1115);
																						break 'b176;
																					}
																				} else {
																					(v1180, v1181, v1182) = (v1224, v1226, v1115);
																					break 'b176;
																				}
																			} else {
																				(v1180, v1181, v1182) = (v1169, v1176, v1115);
																				break 'b176;
																			}
																		} else {
																			(v1180, v1181, v1182) = (v1146, splat(0u32 as u32), v1115);
																			break 'b176;
																		}
																	}
																	v1183 = ceq_r(v1180, splat(2u32 as u32));
																	v1185 = orr_r(v1183, ceq_r(v1180, splat(4u32 as u32)));
																	v1188 = orr_r(v1185, ceq_r(v1180, splat(5u32 as u32)));
																	v1189 = and_r(v1138, v1188);
																	v1192 = bsl_r(v1189, orr_r(v1116, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v1114.0[r], vdupq_n_u32(31))))))), v1116);
																	sta_u32(v1153, v1138, v1180);
																	sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1149, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1138, v1181);
																	v1204 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1149, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1])));
																	v1205 = ld64n((cx.fp as u64 + 17664) as u64);
																	sta_u32(v1204, v1138, (lo::<1, 2>(v1205)));
																	v1212 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1149, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
																	v1213 = ld64n((cx.fp as u64 + 17664) as u64);
																	sta_u32(v1212, v1138, (lo::<1, 2>(shr64(v1213, (32u64 as u32) % 64))));
																	v1218 = bic_r(v1138, v828);
																	v1219 = any(&v1218);
																	if v1219 {
																		v1260 = bsl_r(v1218, add_r(v1114, splat(1u32 as u32)), v1114);
																		(v1113, v1114, v1115, v1116) = (v1218, v1260, v1182, v1192);
																		continue 'l155;
																	} else {
																		(v1119, v1120) = (v1192, v1182);
																		break 'b165;
																	}
																} else {
																	(v1119, v1120) = (v1116, v1115);
																	break 'b165;
																}
															} else {
																(v1119, v1120) = (v1116, v1115);
																break 'b165;
															}
														}
														sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v452, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v838, v1119);
														v1130 = bsl_r(v838, add_r(v452, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v569))), v452);
														v1132 = ne64(v554, v106);
														v1133 = and_r(v838, v1132);
														v1134 = bsl_r(v1133, splat(if false { u32::MAX } else { 0 }), v459);
														(v688, v689, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699, v700, v701, v702, v703, v704, v705, v706, v707, v708, v709, v710, v711, v712, v713, v714) = (v828, v829, v832, v1130, v722, v731, v732, v830, v833, v834, v1134, v835, v836, v837, v909, v910, v911, v912, v913, v914, v915, v916, v917, v918, v919, v920, v1120);
														break 'b108;
													}
												} else {
													(v688, v689, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699, v700, v701, v702, v703, v704, v705, v706, v707, v708, v709, v710, v711, v712, v713, v714) = (v828, v829, v832, v452, v722, v731, v732, v830, v833, v834, v459, v835, v836, v837, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473, v474, v475);
													break 'b108;
												}
											} else {
												(v688, v689, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699, v700, v701, v702, v703, v704, v705, v706, v707, v708, v709, v710, v711, v712, v713, v714) = (v612, v616, v613, v452, v453, v454, v455, v456, v457, v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473, v474, v475);
												break 'b108;
											}
										}
										v715 = bic_r(v487, v688);
										v716 = any(&v715);
										if v716 {
											v1264 = bsl_r(v715, add_r(v437, splat(1u32 as u32)), v437);
											(v436, v437, v438, v439, v440, v441, v442, v443, v444, v445, v446, v447, v448, v449, v450, v451, v452, v453, v454, v455, v456, v457, v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473, v474, v475) = (v715, v1264, v509, v510, v511, v512, v554, v567, v584, v582, v601, v600, v599, v689, v690, v688, v691, v692, v693, v694, v695, v696, v697, v698, v699, v700, v701, v702, v703, v704, v705, v706, v707, v708, v709, v710, v711, v712, v713, v714);
											continue 'l36;
										} else {
											(v478, v479, v480, v481) = (v688, v691, v713, v690);
											break 'b50;
										}
									}
								} else {
									(v478, v479, v480, v481) = (v451, v452, v474, v450);
									break 'b50;
								}
							} else {
								(v478, v479, v480, v481) = (v451, v452, v474, v450);
								break 'b50;
							}
						}
						v482 = bic_r(v290, v478);
						v483 = any(&v482);
						if v483 {
							'b70: {
								v1267 = and_r(v482, v163);
								v1268 = any(&v1267);
								if v1268 {
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v479)), R([vdupq_n_u32(0); 1]))), v1267, splat(8u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v479, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1267, v147);
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v479, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1267, splat(0u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v479, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1267, splat(255u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v479, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1267, splat(4294967295u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v479, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1267, splat(4294967295u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v479, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1267, splat(4294967295u32 as u32));
									sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v479, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1267, splat(0u32 as u32));
									sta_u32(v177, v1267, v480);
									v1319 = bsl_r(v1267, splat(0u32 as u32), v481);
									v1320 = orr_r(v478, v1267);
									(v1323, v1324) = (v1320, v1319);
									break 'b70;
								} else {
									(v1323, v1324) = (v478, v481);
									break 'b70;
								}
							}
							v1325 = bic_r(v482, v1323);
							v1326 = any(&v1325);
							if v1326 {
								sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v479)), R([vdupq_n_u32(0); 1]))), v1325, splat(6u32 as u32));
								sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v479, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1325, v147);
								sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v479, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1325, v133);
								sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v479, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1325, splat(255u32 as u32));
								sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v479, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1325, splat(4294967295u32 as u32));
								sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v479, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1325, splat(4294967295u32 as u32));
								sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v479, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1325, splat(4294967295u32 as u32));
								(v1371, v1372, v1373, v1374, v1375) = (v1325, splat(0u32 as u32), v1324, v1323, splat(0u32 as u32));
								'l76: loop {
									'b83: {
										v1376 = any(&v1371);
										if v1376 {
											v1385 = clt_r(v1372, v133);
											v1386 = and_r(v1371, v1385);
											v1387 = any(&v1386);
											if v1387 {
												'b95: {
													v1390 = ic2d6728df8e35630(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1386, a0, v78, v90, splat64(v132 as u64), splat64(v132 as u64), v1372);
													v1392 = ceq_r(v1390, splat(4294967295u32 as u32));
													v1393 = and_r(v1386, v1392);
													v1394 = bsl_r(v1393, splat(8u32 as u32), v1373);
													v1395 = orr_r(v1374, v1393);
													v1396 = bic_r(v1386, v1395);
													v1397 = any(&v1396);
													if v1397 {
														'b100: {
															v1400 = cat_w(v1390, R([vdupq_n_u32(0); 1]));
															v1401 = fla(cx.fp as u64 + 13056, 8);
															v1402 = ib3e4aa8657a4a04e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1396, a0, v78, v1400, v1401);
															v1403 = add_r(v479, splat(8u32 as u32));
															v1405 = add_r(v1403, mul_r(splat(4u32 as u32), v1372));
															v1407 = ceq_r(v1402, splat(1u32 as u32));
															v1408 = and_r(v1396, v1407);
															v1409 = bic_r(v1396, v1407);
															v1410 = any(&v1408);
															if v1410 {
																v1419 = ld64n((cx.fp as u64 + 13056) as u64);
																v1420 = i23a6f9abc625dcb9(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v1408, a1, a4, v479, v1419);
																v1422 = ceq_r(v1420, splat(4294967295u32 as u32));
																v1423 = and_r(v1408, v1422);
																v1424 = bsl_r(v1423, splat(6u32 as u32), v1394);
																v1425 = orr_r(v1395, v1423);
																v1426 = bic_r(v1408, v1425);
																v1427 = bsl_r(v1426, splat(2u32 as u32), v1402);
																v1433 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1420, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1426);
																v1434 = bsl_r(v1426, v1433, splat(0u32 as u32));
																(v1437, v1438, v1439, v1440) = (v1427, v1424, v1425, v1434);
																break 'b100;
															} else {
																(v1437, v1438, v1439, v1440) = (v1402, v1394, v1395, splat(0u32 as u32));
																break 'b100;
															}
														}
														v1442 = ceq_r(v1437, splat(6u32 as u32));
														v1443 = and_r(v1409, v1442);
														v1444 = bic_r(v1409, v1442);
														v1445 = bsl_r(v1443, splat(6u32 as u32), v1438);
														v1446 = orr_r(v1439, v1443);
														v1448 = ceq_r(v1437, splat(0u32 as u32));
														v1449 = and_r(v1444, v1448);
														v1450 = bsl_r(v1449, splat(8u32 as u32), v1445);
														v1451 = orr_r(v1446, v1449);
														v1452 = bic_r(v1396, v1451);
														v1453 = any(&v1452);
														if v1453 {
															v1457 = bsl_r(v1452, orr_r(v1375, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v1372.0[r], vdupq_n_u32(31))))))), v1375);
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1405)), R([vdupq_n_u32(0); 1]))), v1452, v1437);
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1405, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1452, v1440);
															v1473 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1405, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1])));
															v1474 = ld64n((cx.fp as u64 + 13056) as u64);
															sta_u32(v1473, v1452, (lo::<1, 2>(v1474)));
															v1481 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1405, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1])));
															v1482 = ld64n((cx.fp as u64 + 13056) as u64);
															sta_u32(v1481, v1452, (lo::<1, 2>(shr64(v1482, (32u64 as u32) % 64))));
															(v1413, v1414, v1415) = (v1451, v1450, v1457);
															break 'b95;
														} else {
															(v1413, v1414, v1415) = (v1451, v1450, v1375);
															break 'b95;
														}
													} else {
														(v1413, v1414, v1415) = (v1395, v1394, v1375);
														break 'b95;
													}
												}
												v1416 = bic_r(v1386, v1413);
												v1417 = any(&v1416);
												if v1417 {
													v1490 = bsl_r(v1416, add_r(v1372, splat(1u32 as u32)), v1372);
													(v1371, v1372, v1373, v1374, v1375) = (v1416, v1490, v1414, v1413, v1415);
													continue 'l76;
												} else {
													(v1378, v1379, v1380) = (v1413, v1415, v1414);
													break 'b83;
												}
											} else {
												(v1378, v1379, v1380) = (v1374, v1375, v1373);
												break 'b83;
											}
										} else {
											(v1378, v1379, v1380) = (v1374, v1375, v1373);
											break 'b83;
										}
									}
									v1381 = bic_r(v1325, v1378);
									v1382 = any(&v1381);
									if v1382 {
										sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v479, splat(7u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1381, v1379);
										sta_u32(v177, v1381, v480);
										v1500 = bsl_r(v1381, splat(0u32 as u32), v1380);
										v68 = v1500;
										break 'b5;
									} else {
										v68 = v1380;
										break 'b5;
									}
								}
							} else {
								v68 = v1324;
								break 'b5;
							}
						} else {
							v68 = v481;
							break 'b5;
						}
					}
				} else {
					v68 = v286;
					break 'b5;
				}
			}
		} else {
			v68 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v68;
}

/// `clif_f17_start_stated`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a95f25f995cb6f7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: R<2>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v22: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v38: R<1>;
	v1 = k;
	v10 = icb311cbd66d6183c(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2, a3);
	v12 = lo::<1, 2>(shr64(v10, (32u64 as u32) % 64));
	v13 = lo::<1, 2>(v10);
	v14 = i717ee2c233ea3de4(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v12, 0u32, 4u32);
	v15 = lo::<1, 2>(v14);
	(v17, v18, v19) = (v1, splat(1u32 as u32), v15);
	'l1: loop {
		'b6: {
			v20 = any(&v17);
			if v20 {
				v25 = cle_r(v18, v13);
				v26 = and_r(v17, v25);
				v27 = any(&v26);
				if v27 {
					v32 = i31c9d8bfc288dfb9(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v26, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), v12, v18, 1u32, 2u32, add_r(sub_r(a3, v13), v18));
					v34 = bsl_r(v26, add_r(v19, v32), v19);
					if v27 {
						v38 = bsl_r(v26, add_r(v18, splat(1u32 as u32)), v18);
						(v17, v18, v19) = (v26, v38, v34);
						continue 'l1;
					} else {
						v22 = v34;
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

/// `shape_ix_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8ab231f0b76c7a23(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v23: u32;
	let mut v27: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v29: u32;
	let mut v31: R<1>;
	let mut v35: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v45: R<2>;
	let mut v50: R<1>;
	let mut v56: R<1>;
	'b4: {
		v0 = k;
		v11 = (l64(a0)[first(&v0)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a2)[first(&v0)] as u64);
		v17 = eq64(a2, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			v23 = 64u32.wrapping_add(a1.wrapping_mul(16u32));
			v27 = lda_u32(add64(a0, splat64(((v23.wrapping_add(4u32) as u64)) as u64)), v0);
			(v33, v34) = (v0, splat(0u32 as u32));
			'l3: loop {
				v35 = any(&v33);
				if v35 {
					v38 = clt_r(v34, v27);
					v39 = and_r(v33, v38);
					v40 = any(&v39);
					if v40 {
						v45 = add64(a2, mul64(cat_w(v34, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
						v50 = lda_u8(add64(a0, cat_w(add_r(splat(v23.wrapping_add(8u32) as u32), v34), R([vdupq_n_u32(0); 1]))), v39);
						sta_u32(v45, v39, v50);
						if v40 {
							v56 = bsl_r(v39, add_r(v34, splat(1u32 as u32)), v34);
							(v33, v34) = (v39, v56);
							continue 'l3;
						} else {
							v31 = v27;
							break 'b4;
						}
					} else {
						v31 = v27;
						break 'b4;
					}
				} else {
					v31 = v27;
					break 'b4;
				}
			}
		} else {
			v29 = i6175dc28ff3981b6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, a1, v15);
			v31 = splat(v29 as u32);
			break 'b4;
		}
	}
	return v31;
}

/// `names_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8aeedf03b35717fe(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v39: R<2>;
	let mut v47: R<1>;
	'b5: {
		v0 = k;
		v8 = i4d41b77645fc83a3(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v0, a0, a1);
		v9 = and_r(v8, splat(65535u32 as u32));
		v10 = fla(cx.fp as u64 + 768, 56);
		v11 = fla(cx.fp as u64 + 2560, 24);
		if851e96b9efccea7(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, a0, a1);
		v13 = fla(cx.fp as u64 + 7168, 24);
		cpyb((cx.fp as u64 + 2560), (cx.fp as u64 + 7168), &v0, 24);
		cpy(at((cx.fp as u64 + 768), iota(0), 56), at((cx.fp as u64 + 2560), iota(0), 24), &v0, 24);
		v16 = fla(cx.fp as u64 + 817, 56);
		v17 = ceq_r(v9, splat(41u32 as u32));
		{ let i = words1(iota(0)); stj_u8(v0, and_r(orr_r(v17, ceq_r(v9, splat(42u32 as u32))), splat(1)), |j| (((cx.fp as u64 + 817)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
		v21 = fla(cx.fp as u64 + 816, 56);
		v22 = cne_r(ld_u8(((cx.fp as u64 + 817)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
		v23 = v22;
		v24 = bic_r(v0, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v27 = cge_r(v9, splat(51u32 as u32));
				v28 = v27;
				v29 = and_r(v24, v28);
				v30 = any(&v29);
				if v30 {
					v42 = i0adc6766d9ac3308(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v29, a0, a1);
					v43 = bsl_r(v29, v42, v27);
					v46 = v43;
					break 'b6;
				} else {
					v46 = v27;
					break 'b6;
				}
			}
			v47 = bsl_r(v24, v46, v22);
			v33 = v47;
			break 'b5;
		} else {
			v33 = v22;
			break 'b5;
		}
	}
	{ let i = words1(iota(0)); stj_u8(v0, and_r(v33, splat(1)), |j| (((cx.fp as u64 + 816)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
	v35 = fla(cx.fp as u64 + 818, 56);
	v37 = ic56bf64ea2604b70(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, splat64(a0 as u64), a1, add64(v10, splat64(24u64 as u64)));
	{ let i = words1(iota(0)); stj_u8(v0, and_r(v37, splat(1)), |j| (((cx.fp as u64 + 818)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
	v39 = fla(cx.fp as u64 + 3584, 56);
	cpyb((cx.fp as u64 + 3584), (cx.fp as u64 + 768), &v0, 56);
	return ;
}

/// `rl_head`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8af909a1615c495b(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v11: u32;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v15 = (l64(a0)[first(&v0)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v21 = ceq_r(a2, splat(0u32 as u32));
				v24 = orr_r(v21, ceq_r(a2, splat(4u32 as u32)));
				v25 = and_r(v0, v24);
				v26 = any(&v25);
				if v26 {
					v38 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v25);
					(v41, v42) = (v25, v38);
					break 'b6;
				} else {
					(v41, v42) = (v5, splat(v11 as u32));
					break 'b6;
				}
			}
			v43 = bic_r(v0, v41);
			v44 = any(&v43);
			if v44 {
				'b11: {
					v47 = ceq_r(a2, splat(1u32 as u32));
					v48 = and_r(v43, v47);
					v49 = any(&v48);
					if v49 {
						v58 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v48);
						v59 = bsl_r(v48, v58, v42);
						v60 = orr_r(v41, v48);
						(v63, v64) = (v60, v59);
						break 'b11;
					} else {
						(v63, v64) = (v41, v42);
						break 'b11;
					}
				}
				v65 = bic_r(v43, v63);
				v66 = any(&v65);
				if v66 {
					'b16: {
						v69 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a3.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
						v70 = and_r(v65, v69);
						v71 = bic_r(v65, v69);
						v72 = any(&v70);
						if v72 {
							v81 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v70);
							v84 = v81;
							break 'b16;
						} else {
							v84 = splat(v11 as u32);
							break 'b16;
						}
					}
					'b19: {
						v85 = any(&v71);
						if v85 {
							v93 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v71);
							v94 = bsl_r(v71, v93, v84);
							v97 = v94;
							break 'b19;
						} else {
							v97 = v84;
							break 'b19;
						}
					}
					v98 = bsl_r(v65, v97, v64);
					v30 = v98;
					break 'b5;
				} else {
					v30 = v64;
					break 'b5;
				}
			} else {
				v30 = v42;
				break 'b5;
			}
		} else {
			v28 = if76ff275e43a7095(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v15, a1, a2, a3);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `house_probe_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b1cc80831ae645c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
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
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words1(v136)[first(&v53)] as u32);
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

/// `rr_entry`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8b3f3e5d3900307e(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v25: R<1>;
	let mut v29: R<1>;
	let mut v27: R<1>;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = any(&v11);
		if v12 {
			v15 = lda_u64(add64(a0, splat64(24u64 as u64)), v0);
			v16 = add64(a0, splat64(8u64 as u64));
			v17 = lda_u64(v16, v0);
			v18 = add64(a0, splat64(32u64 as u64));
			v19 = lda_u64(v16, v0);
			v20 = ic117326dc76e2bde(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v0, v17, v18, v19, a1);
			v25 = lda_u32(add64(v15, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v20)), R([vdupq_n_u32(0); 1]))), v0);
			v29 = v25;
			break 'b3;
		} else {
			v27 = i4d41b77645fc83a3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, a1);
			v29 = v27;
			break 'b3;
		}
	}
	return v29;
}


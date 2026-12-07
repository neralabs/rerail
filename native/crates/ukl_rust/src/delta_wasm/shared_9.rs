//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `square_map_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1ce6c7c609aa0e9f(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v10: R<2>;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v73: u32;
	let mut v74: bool;
	let mut v81: bool;
	let mut v78: u32;
	let mut v79: bool;
	let mut v85: u32;
	let mut v86: R<2>;
	let mut v91: u32;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v99: u32;
	let mut v100: u64;
	let mut v102: u32;
	let mut v103: u64;
	let mut v105: u64;
	let mut v106: u64;
	let mut v112: u64;
	let mut v114: R<4>;
	let mut v116: R<4>;
	let mut v117: u64;
	let mut v118: R<4>;
	v10 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7936);
	v50 = (fp as u64).wrapping_add(13568);
	i37f034e2b89f9f23(cx, fp.wrapping_add(21504), v10);
	v52 = (fp as u64).wrapping_add(38400);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = ic2c17aa8155b9af3(cx, fp.wrapping_add(21504), v10, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = ib9bd12cf59c960a7(cx, fp.wrapping_add(21504), v10, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v69 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v70 = a4.wrapping_add(v69);
			v71 = a5.wrapping_add(v69);
			v73 = (((v71.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v74 = (v73 != 0u32);
			if v74 {
				v81 = v74;
				break 'b5;
			} else {
				v78 = (((v71.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v79 = (v78 != 0u32);
				v81 = v79;
				break 'b5;
			}
		}
		if v81 {
			return ;
		} else {
			v85 = a27.wrapping_sub(v59).wrapping_mul(8u32);
			v86 = add_r(splat(v85 as u32), a28);
			v91 = (((v70.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v93 = cge_r(v86, splat(v91 as u32));
			v94 = and_r(v10, v93);
			v95 = bic_r(v10, v94);
			v96 = any(&v95);
			if v96 {
				v99 = (((v63.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v100 = if4efe24dd03617c6(cx, fp.wrapping_add(21504), v95, v49, v99);
				v102 = (((v63.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v103 = if4efe24dd03617c6(cx, fp.wrapping_add(21504), v95, v49, v102);
				v105 = (((v100.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v106 = v103.wrapping_add(320u64);
				(((v106 as u64)) as *mut u64).write_unaligned(16u64.wrapping_add(8u64.wrapping_mul(v105)));
				(((v103.wrapping_add(328u64) as u64)) as *mut u64).write_unaligned(v105);
				v112 = v100.wrapping_add(336u64);
				v114 = mul64(cat_w(v86, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
				v116 = ld_u64((0u64.wrapping_add((v112 as u64))) as *const u8, ix_on(v95, v86), 8);
				v117 = v103.wrapping_add(336u64);
				v118 = add64(splat64(v117 as u64), v114);
				{ let i = words2(v86); stj_u64(v95, mul64(v116, v116), |j| ((0u64.wrapping_add((v117 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `ch_mark_ranges`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1d00a38243b6e576(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) {
	let mut v4: R<2>;
	let mut v25: u32;
	let mut v26: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v38: u32;
	let mut v41: u64;
	let mut v42: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: bool;
	let mut v60: bool;
	let mut v56: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: bool;
	let mut v113: u32;
	let mut v117: u32;
	let mut v67: u32;
	let mut v124: bool;
	let mut v119: bool;
	let mut v75: u32;
	let mut v76: u32;
	let mut v77: bool;
	let mut v91: bool;
	let mut v121: u32;
	let mut v129: u32;
	let mut v131: u32;
	let mut v133: u32;
	let mut v80: bool;
	let mut v83: bool;
	let mut v95: u32;
	let mut v99: u32;
	let mut v100: bool;
	let mut v102: u32;
	let mut v85: u32;
	v4 = k;
	v25 = (((a0.wrapping_add(((a4.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
	v26 = a4.wrapping_add(48u32);
	if ((0u32 < v25)) {
		(v29, v30) = (v26, 0u32);
		'l3: loop {
			'b8: {
				v34 = (((a0.wrapping_add(((v29.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
				v38 = v29.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v34))));
				v41 = a0.wrapping_add(((v29.wrapping_add(12u32) as u64)));
				v42 = (((v41 as u64)) as *const u32).read_unaligned();
				v46 = (((a0.wrapping_add(((v29.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
				v48 = (v42 & ((!503316480u32)));
				v49 = i83fcd7e5b9f222ab(cx, fp.wrapping_add(4608), v4, a0, v29);
				if v49 {
					if ((v46 != 4294967295u32)) {
						v56 = v30.wrapping_add(1u32);
						if ((v56 < v25)) {
							(v62, v63, v64) = (v38, v56, false);
							'l13: loop {
								'b26: {
									v67 = (((a0.wrapping_add(((v62 as u64))) as u64)) as *const u32).read_unaligned();
									if ((v67 == 5u32)) {
										'b29: {
											v75 = (((a0.wrapping_add(((v62.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
											v76 = (v75 & 255u32);
											v77 = (v76 >= 2u32);
											if v77 {
												v80 = (v76 <= 5u32);
												v83 = v80;
												break 'b29;
											} else {
												v83 = v77;
												break 'b29;
											}
										}
										if v83 {
											v85 = i332924cd6a50a470(cx, fp.wrapping_add(4608), v4, a0, v62, v46, 0u32);
											if ((v85 != 0u32)) {
												v91 = true;
												break 'b26;
											} else {
												v91 = v64;
												break 'b26;
											}
										} else {
											v91 = v64;
											break 'b26;
										}
									} else {
										v91 = v64;
										break 'b26;
									}
								}
								v95 = (((a0.wrapping_add(((v62.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
								v99 = v62.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v95))));
								v100 = any(&v4);
								if v100 {
									v102 = v63.wrapping_add(1u32);
									if v100 {
										if ((v102 < v25)) {
											(v62, v63, v64) = (v99, v102, v91);
											continue 'l13;
										} else {
											v60 = v91;
											break 'b8;
										}
									} else {
										v60 = v91;
										break 'b8;
									}
								} else {
									v60 = v91;
									break 'b8;
								}
							}
						} else {
							v60 = false;
							break 'b8;
						}
					} else {
						v60 = false;
						break 'b8;
					}
				} else {
					v60 = false;
					break 'b8;
				}
			}
			'b16: {
				if v60 {
					'b19: {
						v113 = (((a0.wrapping_add(((v29.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						if ((v113 == a3)) {
							break 'b19;
						} else {
							v124 = i0aedd1bc37e30457(cx, fp.wrapping_add(4608), v4, a0, a1, a2, v113, a3);
							if v124 {
								break 'b19;
							} else {
								v129 = i82ad2f615da955c6(cx, fp.wrapping_add(4608), v4, a0, v29, v25.wrapping_sub(1u32).wrapping_sub(v30));
								v131 = (v48 | v129.wrapping_shl(25u32 as u32));
								v117 = v131;
								break 'b16;
							}
						}
					}
					v121 = (v48 | 268435456u32);
					v117 = v121;
					break 'b16;
				} else {
					v117 = v48;
					break 'b16;
				}
			}
			(((v41 as u64)) as *mut u32).write_unaligned(v117);
			v119 = any(&v4);
			if v119 {
				v133 = v30.wrapping_add(1u32);
				if v119 {
					if ((v133 < v25)) {
						(v29, v30) = (v38, v133);
						continue 'l3;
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

/// `wv_cell`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1d3f2437aefd2800(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: i64, a3: u32, a4: u32, a5: u32) -> i64 {
	let mut v3: R<2>;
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
	let mut v166: u32;
	let mut v167: i64;
	let mut v152: i64;
	let mut v154: i64;
	let mut v175: u64;
	let mut v177: bool;
	let mut v180: i64;
	let mut v182: i64;
	let mut v185: u64;
	let mut v192: u32;
	let mut v193: i64;
	'b3: {
		v3 = k;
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
							v54 = i347e20f40c4fa1bb(cx, fp.wrapping_add(3584), v3, a1, a4);
							v60 = (((a0.wrapping_add(((608u32.wrapping_add(4u32.wrapping_mul(((v54 & 65535u32)))) as u64))) as u64)) as *const u32).read_unaligned();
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
							v73 = ie02e88befea35f69(cx, fp.wrapping_add(2560), v3, v70, v71, v72, a4);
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
							v85 = i9889bb0bc4b1b066(cx, fp.wrapping_add(2560), v3, v82, v83, v84, a4);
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
							v102 = i5ca9e0f741583883(cx, fp.wrapping_add(4096), v3, v99, v100, v101, a4);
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
							v119 = i347e20f40c4fa1bb(cx, fp.wrapping_add(3584), v3, a1, a4);
							v128 = (((a0.wrapping_add(((608u32.wrapping_add(4u32.wrapping_mul(111u32.wrapping_add((((v119 & ((!2147483648u32)))).wrapping_shr(16u32 as u32))))) as u64))) as u64)) as *const u32).read_unaligned();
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
								v141 = i5ca9e0f741583883(cx, fp.wrapping_add(4096), v3, v138, v139, v140, a4);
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
								v154 = i4fdc13a49792f72e(cx, fp.wrapping_add(2560), v3, a1, v149, a4);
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
							v166 = (((v160.wrapping_add(((328u64.wrapping_add(8u64.wrapping_mul(((a4 as u64)))) as u64))) as u64)) as *const u32).read_unaligned();
							v167 = (v166 as i64);
							v35 = v167;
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
							v175 = (fp as u64).wrapping_add(1536);
							(((v175 as u64)) as *mut i64).write_unaligned((0i64 as i64));
							v177 = i8ef3022e9d10d681(cx, fp.wrapping_add(2560), v3, a1, a4, v175);
							if v177 {
								v182 = (((v175 as u64)) as *const i64).read_unaligned();
								v35 = v182;
								break 'b3;
							} else {
								v185 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
								v192 = (((v185.wrapping_add(((328u64.wrapping_add(8u64.wrapping_mul(((a4 as u64)))).wrapping_add(4u64) as u64))) as u64)) as *const u32).read_unaligned();
								v193 = (v192 as i64);
								v35 = v193;
								break 'b3;
							}
						} else {
							break 'b61;
						}
					} else {
						break 'b61;
					}
				}
				v180 = (a4 as i64);
				v35 = v180;
				break 'b3;
			}
		}
	}
	return v35;
}

/// `clif_col_at`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1d5da47a3074f092(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v68: R<2>;
	'b3: {
		v3 = k;
		v16 = (l64(a0)[first(&v3) & 7] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v3, v18);
		v20 = any(&v19);
		if v20 {
			v24 = lda_u32_o(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 2]))), v3);
			v25 = cat_w(a3, R([vdupq_n_u32(0); 2]));
			v27 = cat_w(and_r(a2, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]));
			v29 = add64(shrv64(v25, and_r(lo::<2, 4>(v27), splat(63))), splat64(1u64 as u64));
			v30 = { let w0 = l64(v29); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).leading_zeros() as u64) as u64); j += 1; } _o }) };
			v32 = sub_r(splat(63u32 as u32), (lo::<2, 4>(v30)));
			v38 = sub64(v25, shlv64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v32, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64)), and_r(lo::<2, 4>(v27), splat(63))));
			v39 = add_r(a2, v32);
			v41 = add_r(v39, splat(((18446744073709551614u64 as u32)) as u32));
			v42 = and_r(v41, splat(63u32 as u32));
			v45 = lo::<2, 4>(shrv64(v38, and_r(lo::<2, 4>(cat_w(v42, R([vdupq_n_u32(0); 2]))), splat(63))));
			v47 = add_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v32.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))); r += 1; } R(_o) }), v45);
			v49 = clt_r(v42, splat(32u32 as u32));
			v50 = bic_r(v3, v49);
			v53 = bsl_r(v50, splat(0u32 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v41, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }));
			v55 = add_r(v53, splat(((18446744073709551615u64 as u32)) as u32));
			v57 = and_r((lo::<2, 4>(v38)), v55);
			v63 = lda_u32_o(add64(a0, cat_w(add_r(add_r(a1, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v47.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) })), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
			v64 = add_r(a1, v63);
			v66 = add_r(v64, mul_r(v57, v24));
			v70 = v66;
			break 'b3;
		} else {
			v68 = i23cdaa5ff1f8661f(cx, fp.wrapping_add(0), v3, v16, a1, a2, a3);
			v70 = v68;
			break 'b3;
		}
	}
	return v70;
}

/// `consolidate_pscan_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1d7f4776efc295df(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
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
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	i37f034e2b89f9f23(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v60, v66);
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
								v142 = ia79c3dbbfdbe224f(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `packed_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1dcc2f9fa1ed531c(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v4: R<2>;
	let mut v8: R<2>;
	let mut v10: i64;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<4>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v51: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v64: R<4>;
	let mut v69: R<4>;
	let mut v73: R<4>;
	'b5: {
		v4 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v10 = 0i64;
		v13 = (l64(a0)[first(&v4) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v4, v15);
		v17 = any(&v16);
		if v17 {
			'b6: {
				v19 = i0568499b76b750e6(cx, fp.wrapping_add(2560), v4, a0, a2);
				v21 = lda_u32(add64(v19, splat64(4u64 as u64)), v4);
				v23 = ceq_r(v21, splat(0u32 as u32));
				v24 = and_r(v4, v23);
				v25 = any(&v24);
				if v25 {
					v31 = i6692f7205d1e28ec(cx, fp.wrapping_add(2560), v24, v19, a1);
					(v34, v35) = (v24, v31);
					break 'b6;
				} else {
					(v34, v35) = (v8, splat64(v10 as u64));
					break 'b6;
				}
			}
			v36 = bic_r(v4, v34);
			v37 = any(&v36);
			if v37 {
				v39 = i0568499b76b750e6(cx, fp.wrapping_add(2560), v36, a0, splat(0u32 as u32));
				v40 = i6692f7205d1e28ec(cx, fp.wrapping_add(2560), v36, v39, a1);
				v42 = i5bb09f19d4fa3ece(cx, fp.wrapping_add(2560), v36, add64(v19, splat64(8u64 as u64)), a1);
				v44 = lda_u32(add64(v19, splat64(0u64 as u64)), v36);
				v45 = ceq_r(v44, splat(0u32 as u32));
				v48 = orr_r(v45, cge_r(v44, splat(63u32 as u32)));
				v49 = and_r(v36, v48);
				v51 = bsl_w(v49, add64(v42, v40), v35);
				v52 = orr_r(v34, v49);
				v53 = bic_r(v36, v52);
				v54 = any(&v53);
				if v54 {
					v58 = i5bb09f19d4fa3ece(cx, fp.wrapping_add(2560), v53, add64(v19, splat64(72u64 as u64)), a1);
					v59 = cat_w(v44, R([vdupq_n_u32(0); 2]));
					v64 = add64(v58, and_r(v40, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v59), splat(63))), splat64(1u64 as u64))));
					v69 = shlv64(add64(v42, sarv64(v40, and_r(lo::<2, 4>(cat_w(v44, R([vdupq_n_u32(0); 2]))), splat(63)))), and_r(lo::<2, 4>(v59), splat(63)));
					v73 = bsl_w(v53, orr_r(v69, v64), v51);
					v29 = v73;
					break 'b5;
				} else {
					v29 = v51;
					break 'b5;
				}
			} else {
				v29 = v35;
				break 'b5;
			}
		} else {
			v27 = i359ae325b77c2fa9(cx, fp.wrapping_add(0), v4, v13, a1, a2);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `merge_place_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1dccc6971a2a794e(cx: &Cx, fp: *mut u8, k: R<2>, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v6: R<2>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u32;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v83: u64;
	let mut v88: u32;
	let mut v89: bool;
	let mut v103: R<2>;
	let mut v100: u32;
	let mut v101: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: u32;
	let mut v116: R<2>;
	let mut v112: u32;
	let mut v114: R<2>;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v123: R<4>;
	let mut v127: R<2>;
	let mut v128: R<4>;
	let mut v129: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: R<4>;
	let mut v134: R<4>;
	let mut v137: u32;
	let mut v138: u64;
	let mut v117: R<2>;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(8704);
	v52 = (fp as u64).wrapping_add(14336);
	i37f034e2b89f9f23(cx, fp.wrapping_add(39936), v6);
	v54 = (fp as u64).wrapping_add(56832);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = ic2c17aa8155b9af3(cx, fp.wrapping_add(39936), v6, a29);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = ib9bd12cf59c960a7(cx, fp.wrapping_add(39936), v6, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v77 = a29.wrapping_sub(v61);
			v79 = ceq_r(a30, splat(0u32 as u32));
			v80 = and_r(v6, v79);
			v81 = any(&v80);
			if v81 {
				'b8: {
					v83 = a27.wrapping_add(0u64);
					v88 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v89 = (v77 >= v88);
					if v89 {
						v103 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v100 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								v116 = splat(if v101 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v112 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v114 = bsl_r(v80, splat(if ((v112 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
								v116 = v114;
								break 'b13;
							}
						}
						v117 = bsl_r(v80, v116, splat(if v89 { u32::MAX } else { 0 }));
						v103 = v117;
						break 'b8;
					}
				}
				v104 = v103;
				v105 = bic_r(v80, v104);
				v107 = (words2(bsl_r(v105, splat(0u32 as u32), splat(1u32 as u32)))[first(&v80) & 7] as u32);
				(((v83 as u64)) as *mut u32).write_unaligned(v107);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v94 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v95 = (v94 != 0u32);
		if v95 {
			return ;
		} else {
			v120 = fla((fp as u64).wrapping_add(20992), 216);
			v121 = fla((fp as u64).wrapping_add(27904), 216);
			iafb74137ba2c8dac(cx, fp.wrapping_add(39936), v6, v51, v65, v68, false);
			v123 = fla((fp as u64).wrapping_add(59904), 216);
			cpyb((fp as u64).wrapping_add(27904), (fp as u64).wrapping_add(59904), &v6, 216);
			cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(27904), &v6, 216);
			v127 = ld_u32(((fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v128 = fla((fp as u64).wrapping_add(34816), 64);
			v129 = v65.wrapping_add(4u64);
			v130 = (((v129 as u64)) as *const u32).read_unaligned();
			v131 = if4efe24dd03617c6(cx, fp.wrapping_add(39936), v6, v51, v130);
			v132 = fla((fp as u64).wrapping_add(36864), 64);
			i6607c243d359cf84(cx, fp.wrapping_add(39936), v6, v131, v127);
			v134 = fla((fp as u64).wrapping_add(43008), 64);
			cpyb((fp as u64).wrapping_add(36864), (fp as u64).wrapping_add(43008), &v6, 64);
			cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(36864), &v6, 64);
			v137 = (((v129 as u64)) as *const u32).read_unaligned();
			v138 = if4efe24dd03617c6(cx, fp.wrapping_add(39936), v6, v51, v137);
			ide38ac4e038c8a1c(cx, fp.wrapping_add(39936), v6, v120, v128, splat64(v138 as u64), v77, a30, a31, a27);
			return ;
		}
	}
}

/// `seq_b`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1dcf4a01a8e2cea3(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) {
	let mut v0: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	v0 = k;
	v26 = ceq_r(a2, splat(0u32 as u32));
	v27 = bic_r(v0, v26);
	v28 = bsl_r(v27, splat(4u32 as u32), splat(3u32 as u32));
	v29 = lda_u64(a0, v0);
	v31 = lda_u32(add64(a0, splat64(68u64 as u64)), v0);
	v32 = add_r(v31, a1);
	v34 = lda_u32(add64(a0, splat64(40u64 as u64)), v0);
	v36 = lda_u32(add64(a0, splat64(96u64 as u64)), v0);
	v46 = lda_u32_o(add64(v29, cat_w(add_r(add_r(v34, mul_r(add_r(mul_r(add_r(mul_r(v32, v36), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v0);
	v47 = add_r(v46, a2);
	v49 = lda_u32(add64(a0, splat64(44u64 as u64)), v0);
	v51 = add_r(mul_r(splat(2u32 as u32), a1), a2);
	v53 = lda_u32(add64(a0, splat64(92u64 as u64)), v0);
	v57 = add_r(v49, mul_r(add_r(mul_r(v51, v53), splat(0u32 as u32)), splat(64u32 as u32)));
	v58 = fla((fp as u64).wrapping_add(5120), 4);
	{ let v = v28; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = a1; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = a2; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = a1; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(384u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(512u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v47; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(640u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v57; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(768u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = splat(64u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(896u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	return ;
}

/// `wv_row_hash`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1e1c674c4818704a(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<4>, a6: R<4>, a7: R<2>, a8: R<2>, a9: R<2>) -> R<2> {
	let mut v1: R<2>;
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
	let mut v33: u64;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: u64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v61: R<2>;
	let mut v62: u32;
	let mut v63: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v64: bool;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v66: R<2>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v90: R<2>;
	let mut v95: R<2>;
	let mut v68: R<2>;
	let mut v98: u32;
	'b4: {
		v1 = k;
		v19 = (l64(a0)[first(&v1) & 7] as u64);
		v21 = eq64(a0, splat64(v19 as u64));
		v22 = bic_r(v1, v21);
		v23 = (l64(a1)[first(&v1) & 7] as u64);
		v25 = eq64(a1, splat64(v23 as u64));
		v26 = bic_r(v1, v25);
		v27 = orr_r(v22, v26);
		v28 = (l64(a2)[first(&v1) & 7] as u64);
		v30 = eq64(a2, splat64(v28 as u64));
		v31 = bic_r(v1, v30);
		v32 = orr_r(v27, v31);
		v33 = (l64(a3)[first(&v1) & 7] as u64);
		v35 = eq64(a3, splat64(v33 as u64));
		v36 = bic_r(v1, v35);
		v37 = orr_r(v32, v36);
		v38 = (l64(a4)[first(&v1) & 7] as u64);
		v40 = eq64(a4, splat64(v38 as u64));
		v41 = bic_r(v1, v40);
		v42 = orr_r(v37, v41);
		v43 = (l64(a5)[first(&v1) & 7] as u64);
		v45 = eq64(a5, splat64(v43 as u64));
		v46 = bic_r(v1, v45);
		v47 = orr_r(v42, v46);
		v48 = (l64(a6)[first(&v1) & 7] as u64);
		v50 = eq64(a6, splat64(v48 as u64));
		v51 = bic_r(v1, v50);
		v52 = orr_r(v47, v51);
		v53 = any(&v52);
		if v53 {
			v55 = eor_r(splat(2654435769u32 as u32), a9);
			(v61, v62, v63) = (v1, 0u32, v55);
			'l3: loop {
				'b9: {
					v64 = any(&v61);
					if v64 {
						v73 = lda_u32(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v61);
						v74 = i602e4a73ce1a4344(cx, fp.wrapping_add(11776), v61, a1, a8);
						v75 = v74;
						v76 = bic_r(v61, v75);
						v80 = clt_r(splat(v62 as u32), sub_r(v73, bsl_r(v76, splat(0u32 as u32), splat(1u32 as u32))));
						v81 = and_r(v61, v80);
						v82 = any(&v81);
						if v82 {
							v85 = i9c2c28023aa0fb45(cx, fp.wrapping_add(10752), v81, a0, a1, a2, a3, a4, a5, a6, a7, a8, splat(v62 as u32));
							v86 = v85;
							v90 = bsl_r(v81, mul_r(eor_r(v63, (lo::<2, 4>(v86))), splat(2246822519u32 as u32)), v63);
							v95 = bsl_r(v81, mul_r(eor_r(v90, (lo::<2, 4>(shr64(v86, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v63);
							if v82 {
								v98 = v62.wrapping_add(1u32);
								(v61, v62, v63) = (v81, v98, v95);
								continue 'l3;
							} else {
								v66 = v95;
								break 'b9;
							}
						} else {
							v66 = v63;
							break 'b9;
						}
					} else {
						v66 = v63;
						break 'b9;
					}
				}
				v68 = eor_r(v66, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v66.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v59 = v68;
				break 'b4;
			}
		} else {
			v57 = i156281d401d56dae(cx, fp.wrapping_add(0), v1, v19, v23, v28, v33, v38, v43, v48, a7, a8, a9);
			v59 = v57;
			break 'b4;
		}
	}
	return v59;
}

/// `plan_lines_fold_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1e22ed34da55a49b(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	ica2fe028ceee30e1(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `k0_doc`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1e4d626e1cf42bbc(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) {
	let mut v1: R<2>;
	let mut v15: R<2>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v29: R<4>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v43: R<4>;
	let mut v49: R<4>;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v62: R<4>;
	let mut v66: R<4>;
	let mut v68: R<4>;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v75: R<4>;
	let mut v77: R<4>;
	let mut v79: R<4>;
	v1 = k;
	v15 = mul_r(splat(8u32 as u32), a3);
	v21 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
	v23 = i3156f28262064e8b(cx, fp.wrapping_add(18432), v1, a0, (lo::<2, 4>(v21)));
	v29 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
	v35 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
	v37 = i3156f28262064e8b(cx, fp.wrapping_add(18432), v1, a0, (lo::<2, 4>(v35)));
	v43 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
	v49 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
	v55 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
	v57 = i3156f28262064e8b(cx, fp.wrapping_add(18432), v1, a0, (lo::<2, 4>(v55)));
	v58 = fla((fp as u64).wrapping_add(20224), 184);
	stj_u64(v1, add64(v23, v29), |j| (((fp as u64).wrapping_add(20224)).wrapping_add(j as u64 * 184)) as *mut u8);
	v62 = fla((fp as u64).wrapping_add(20232), 184);
	stj_u64(v1, add64(v37, v43), |j| (((fp as u64).wrapping_add(20232)).wrapping_add(j as u64 * 184)) as *mut u8);
	v66 = fla((fp as u64).wrapping_add(20240), 184);
	stj_u64(v1, v57, |j| (((fp as u64).wrapping_add(20240)).wrapping_add(j as u64 * 184)) as *mut u8);
	v68 = fla((fp as u64).wrapping_add(20248), 184);
	stj_u64(v1, a2, |j| (((fp as u64).wrapping_add(20248)).wrapping_add(j as u64 * 184)) as *mut u8);
	v70 = fla((fp as u64).wrapping_add(20256), 184);
	stj_u64(v1, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(20256)).wrapping_add(j as u64 * 184)) as *mut u8);
	v72 = ld_u64(((fp as u64).wrapping_add(20232)) as *const u8, iota(0), 184);
	i9c7e8ae8be75f475(cx, fp.wrapping_add(32256), v1, v72, v49, add64(v58, splat64(40u64 as u64)));
	v75 = fla((fp as u64).wrapping_add(26112), 184);
	cpyb((fp as u64).wrapping_add(26112), (fp as u64).wrapping_add(20224), &v1, 184);
	v77 = fla((fp as u64).wrapping_add(6400), 184);
	cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(26112), &v1, 184);
	v79 = fla((fp as u64).wrapping_add(12288), 184);
	cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(6400), &v1, 184);
	return ;
}

/// `layer_entry`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1e69263c0adb85d7(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> u64 {
	let mut v3: R<2>;
	let mut v8: u64;
	let mut v11: i64;
	let mut v13: i32;
	let mut v19: u64;
	v3 = k;
	v8 = (((a0 as u64)) as *const u64).read_unaligned();
	v11 = (((112u32 & ((!7u32)))) as i64);
	v13 = (((v8.wrapping_add(112u64) as u64)) as *const i32).read_unaligned();
	v19 = v8.wrapping_add(((((v11.wrapping_add((((v13 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
	return v19.wrapping_add(((a1.wrapping_mul(120u32) as u64)));
}

/// `rr_next`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1e9e1de2f2e2772c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u32;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: u32;
	'b3: {
		v0 = k;
		v7 = a0.wrapping_add(8u64);
		v8 = (((v7 as u64)) as *const u64).read_unaligned();
		v9 = a0.wrapping_add(40u64);
		v10 = (((v7 as u64)) as *const u64).read_unaligned();
		v11 = ia239a902ad63cad9(cx, fp.wrapping_add(1536), v0, v8, v9, v10, a2);
		v12 = (((v7 as u64)) as *const u64).read_unaligned();
		v13 = (((v7 as u64)) as *const u64).read_unaligned();
		v14 = ia239a902ad63cad9(cx, fp.wrapping_add(1536), v0, v12, v9, v13, a1);
		if ((v11 < v14)) {
			v19 = v11;
			break 'b3;
		} else {
			v19 = 4294967295u32;
			break 'b3;
		}
	}
	return v19;
}

/// `consolidate_encruns_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1ed8a7a3bb8bcd26(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i2a5aa25eb0478a73(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `chains_finish_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1eddb721111f6671(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v31: R<2>;
	let mut v89: u32;
	let mut v91: u32;
	let mut v92: u32;
	let mut v93: u64;
	let mut v94: u64;
	let mut v96: u64;
	let mut v99: u32;
	let mut v103: u32;
	let mut v107: u64;
	let mut v110: u64;
	let mut v116: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: bool;
	let mut v128: bool;
	let mut v125: u32;
	let mut v126: bool;
	let mut v133: R<2>;
	let mut v138: u32;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v145: u64;
	let mut v147: u64;
	let mut v150: u32;
	let mut v152: u32;
	let mut v153: u64;
	let mut v154: u32;
	let mut v156: u32;
	let mut v157: u64;
	let mut v158: u32;
	let mut v161: u32;
	let mut v163: u32;
	let mut v166: u32;
	let mut v170: u32;
	let mut v174: u32;
	let mut v198: R<2>;
	let mut v219: u32;
	let mut v190: u32;
	let mut v194: u32;
	let mut v195: bool;
	let mut v201: u64;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v221: u32;
	let mut v224: u64;
	let mut v225: u32;
	let mut v207: bool;
	let mut v208: R<2>;
	let mut v211: u32;
	let mut v238: u32;
	let mut v243: u32;
	let mut v247: u32;
	let mut v248: bool;
	let mut v264: u32;
	let mut v251: u32;
	let mut v266: u32;
	let mut v269: u64;
	let mut v270: u32;
	let mut v271: bool;
	let mut v256: u32;
	let mut v283: u32;
	let mut v285: R<2>;
	let mut v288: R<2>;
	let mut v351: u32;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: bool;
	let mut v353: u32;
	let mut v356: u64;
	let mut v357: u32;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v293: bool;
	let mut v294: R<2>;
	let mut v297: R<2>;
	let mut v373: u32;
	let mut v391: R<2>;
	let mut v392: u32;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v426: R<2>;
	let mut v427: bool;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v403: u32;
	let mut v406: u32;
	let mut v410: u32;
	let mut v414: u32;
	let mut v586: R<2>;
	let mut v588: R<2>;
	let mut v590: R<2>;
	let mut v592: R<2>;
	let mut v594: R<2>;
	let mut v596: R<2>;
	let mut v598: R<2>;
	let mut v304: u64;
	let mut v305: u32;
	let mut v383: u32;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v447: bool;
	let mut v634: R<2>;
	let mut v635: R<2>;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v310: u32;
	let mut v311: bool;
	let mut v443: R<2>;
	let mut v444: bool;
	let mut v449: bool;
	let mut v601: R<2>;
	let mut v602: u32;
	let mut v603: R<2>;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v641: R<2>;
	let mut v642: bool;
	let mut v316: u32;
	let mut v318: R<2>;
	let mut v321: R<2>;
	let mut v577: u32;
	let mut v620: u32;
	let mut v623: u32;
	let mut v627: u32;
	let mut v631: u32;
	let mut v1001: u64;
	let mut v1002: R<2>;
	let mut v1029: u64;
	let mut v1034: u64;
	let mut v1040: R<2>;
	let mut v1041: R<2>;
	let mut v1042: bool;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: bool;
	let mut v452: R<2>;
	let mut v453: u32;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v669: R<2>;
	let mut v670: R<4>;
	let mut v671: R<2>;
	let mut v672: R<4>;
	let mut v673: R<2>;
	let mut v674: R<2>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v652: R<2>;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v662: R<2>;
	let mut v663: R<2>;
	let mut v664: R<2>;
	let mut v687: bool;
	let mut v326: bool;
	let mut v327: R<2>;
	let mut v330: R<2>;
	let mut v468: u32;
	let mut v469: u32;
	let mut v665: R<2>;
	let mut v666: bool;
	let mut v689: bool;
	let mut v1053: u64;
	let mut v1055: u32;
	let mut v1059: R<2>;
	let mut v1060: R<2>;
	let mut v1061: bool;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: bool;
	let mut v993: u32;
	let mut v337: u64;
	let mut v338: u32;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v493: bool;
	let mut v692: R<2>;
	let mut v693: u32;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v704: R<2>;
	let mut v705: R<2>;
	let mut v485: R<2>;
	let mut v486: bool;
	let mut v706: u32;
	let mut v711: u32;
	let mut v715: u32;
	let mut v716: u32;
	let mut v717: u32;
	let mut v343: u32;
	let mut v569: u32;
	let mut v499: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: bool;
	let mut v514: R<2>;
	let mut v724: R<2>;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v730: R<2>;
	let mut v731: R<2>;
	let mut v732: R<2>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v735: R<2>;
	let mut v744: bool;
	let mut v548: u32;
	let mut v552: u32;
	let mut v553: bool;
	let mut v556: R<2>;
	let mut v519: R<2>;
	let mut v736: R<2>;
	let mut v737: bool;
	let mut v748: u64;
	let mut v749: u32;
	let mut v752: R<2>;
	let mut v753: u32;
	let mut v754: R<2>;
	let mut v566: R<2>;
	let mut v563: bool;
	let mut v564: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v560: R<2>;
	let mut v524: R<2>;
	let mut v985: u32;
	let mut v755: bool;
	let mut v567: R<2>;
	let mut v529: R<2>;
	let mut v783: bool;
	let mut v757: R<2>;
	let mut v534: R<2>;
	let mut v787: R<2>;
	let mut v790: R<2>;
	let mut v758: R<2>;
	let mut v763: R<2>;
	let mut v764: bool;
	let mut v766: R<2>;
	let mut v767: R<2>;
	let mut v769: R<2>;
	let mut v772: u64;
	let mut v773: u32;
	let mut v775: R<2>;
	let mut v776: R<2>;
	let mut v777: u32;
	let mut v778: R<2>;
	let mut v779: u32;
	let mut v781: R<2>;
	let mut v539: R<2>;
	let mut v542: R<2>;
	let mut v791: R<2>;
	let mut v792: R<2>;
	let mut v793: bool;
	let mut v818: R<2>;
	let mut v820: R<2>;
	let mut v827: R<2>;
	let mut v828: R<2>;
	let mut v829: R<2>;
	let mut v830: R<2>;
	let mut v831: R<2>;
	let mut v832: R<2>;
	let mut v833: R<2>;
	let mut v834: R<2>;
	let mut v835: R<2>;
	let mut v836: bool;
	let mut v839: R<2>;
	let mut v841: R<2>;
	let mut v846: bool;
	let mut v803: u32;
	let mut v810: R<2>;
	let mut v951: R<2>;
	let mut v851: u32;
	let mut v852: u32;
	let mut v853: bool;
	let mut v856: R<2>;
	let mut v807: R<2>;
	let mut v811: R<2>;
	let mut v812: bool;
	let mut v939: R<2>;
	let mut v940: u32;
	let mut v866: R<2>;
	let mut v863: bool;
	let mut v864: R<2>;
	let mut v857: R<2>;
	let mut v858: R<2>;
	let mut v859: R<2>;
	let mut v860: bool;
	let mut v814: u32;
	let mut v941: R<2>;
	let mut v944: R<2>;
	let mut v949: R<2>;
	let mut v867: R<2>;
	let mut v870: R<2>;
	let mut v872: R<2>;
	let mut v878: R<2>;
	let mut v959: u32;
	let mut v879: bool;
	let mut v967: R<2>;
	let mut v969: R<4>;
	let mut v970: R<2>;
	let mut v980: bool;
	let mut v884: R<2>;
	let mut v886: R<2>;
	let mut v894: R<2>;
	let mut v896: R<2>;
	let mut v904: R<2>;
	let mut v906: R<2>;
	let mut v914: R<2>;
	let mut v916: R<2>;
	let mut v924: R<2>;
	let mut v926: R<2>;
	let mut v932: R<2>;
	let mut v934: R<2>;
	v31 = k;
	v89 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v91 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v92 = (((a3 as u64)) as *const u32).read_unaligned();
	v93 = (fp as u64).wrapping_add(7936);
	v94 = (fp as u64).wrapping_add(13568);
	i37f034e2b89f9f23(cx, fp.wrapping_add(47616), v31);
	v96 = (fp as u64).wrapping_add(64512);
	core::ptr::copy((v96 as u64) as *const u8, (v94 as u64) as *mut u8, 176);
	core::ptr::copy((v94 as u64) as *const u8, (v93 as u64) as *mut u8, 176);
	v99 = ic2c17aa8155b9af3(cx, fp.wrapping_add(47616), v31, a27);
	if ((v99 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v103 = ib9bd12cf59c960a7(cx, fp.wrapping_add(47616), v31, v99);
			v107 = a1.wrapping_add((((v99.wrapping_mul(v89) as u64)).wrapping_mul(4u64)));
			v110 = a2.wrapping_add(((v99.wrapping_mul(v91) as u64)));
			v116 = ((v99.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v117 = a4.wrapping_add(v116);
			v118 = a5.wrapping_add(v116);
			v119 = v118.wrapping_add(360u64);
			v120 = (((v119 as u64)) as *const u32).read_unaligned();
			v121 = (v120 != 0u32);
			if v121 {
				v128 = v121;
				break 'b5;
			} else {
				v125 = (((v118.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v126 = (v125 != 0u32);
				v128 = v126;
				break 'b5;
			}
		}
		if v128 {
			return ;
		} else {
			v133 = add_r(splat(a27.wrapping_sub(v103).wrapping_mul(8u32) as u32), a28);
			v138 = (((v117.wrapping_add((((0u32.wrapping_add(v92) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v140 = cge_r(v133, splat(v138 as u32));
			v141 = and_r(v31, v140);
			v142 = bic_r(v31, v141);
			v143 = any(&v142);
			if v143 {
				'b14: {
					v145 = (fp as u64).wrapping_add(26880);
					i102fc6711a2d6a7c(cx, fp.wrapping_add(47616), v142, v93, v110);
					v147 = (fp as u64).wrapping_add(62464);
					core::ptr::copy((v147 as u64) as *const u8, (v145 as u64) as *mut u8, 216);
					v150 = (((v145.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
					v152 = (((v107.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v153 = if4efe24dd03617c6(cx, fp.wrapping_add(47616), v142, v93, v152);
					v154 = i8e64a13af911ed19(cx, fp.wrapping_add(47616), v142, v93, v110);
					v156 = (((v153.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
					v157 = v153.wrapping_add(536u64);
					v158 = (((v157 as u64)) as *const u32).read_unaligned();
					if v143 {
						if ((0u32 < v154)) {
							v161 = 0u32;
							'l15: loop {
								'b25: {
									v163 = 2560u32.wrapping_add(24u32.wrapping_mul(v161));
									v166 = (((v153.wrapping_add(((v163 as u64))) as u64)) as *const u32).read_unaligned();
									v170 = (((v153.wrapping_add(((v163.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
									v174 = (((v153.wrapping_add(((v163.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
									if ((v174 == 0u32)) {
										if ((v170 > 0u32)) {
											v190 = (((v153.wrapping_add(((v156.wrapping_add(4u32.wrapping_mul(v166)) as u64))) as u64)) as *const u32).read_unaligned();
											v194 = (((v153.wrapping_add(((v190.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
											v195 = (v194 != 0u32);
											if v195 {
												v207 = i1b29bb8c80bf4452(cx, fp.wrapping_add(47616), v142, v153, v190);
												v208 = bsl_r(v142, splat(if v207 { u32::MAX } else { 0 }), splat(if v195 { u32::MAX } else { 0 }));
												v198 = v208;
												break 'b25;
											} else {
												v198 = splat(if v195 { u32::MAX } else { 0 });
												break 'b25;
											}
										} else {
											v198 = splat(if false { u32::MAX } else { 0 });
											break 'b25;
										}
									} else {
										v198 = splat(if false { u32::MAX } else { 0 });
										break 'b25;
									}
								}
								v201 = v153.wrapping_add(((v163.wrapping_add(8u32) as u64)));
								v202 = v198;
								v203 = bic_r(v142, v202);
								(((v201 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v203, splat(0u32 as u32), splat(1u32 as u32)))[last(&v142)] as u32));
								if v143 {
									v211 = v161.wrapping_add(1u32);
									if v143 {
										if ((v211 < v154)) {
											v161 = v211;
											continue 'l15;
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
						} else {
							break 'b14;
						}
					} else {
						break 'b14;
					}
				}
				'b22: {
					if v143 {
						if ((0u32 < v154)) {
							v219 = 0u32;
							'l26: loop {
								'b42: {
									v221 = 2560u32.wrapping_add(24u32.wrapping_mul(v219));
									v224 = v153.wrapping_add(((v221.wrapping_add(8u32) as u64)));
									v225 = (((v224 as u64)) as *const u32).read_unaligned();
									if ((((v225 & 1u32)) != 0u32)) {
										v238 = (((v153.wrapping_add(((v221 as u64))) as u64)) as *const u32).read_unaligned();
										v243 = (((v153.wrapping_add(((v156.wrapping_add(4u32.wrapping_mul(v238)) as u64))) as u64)) as *const u32).read_unaligned();
										v247 = (((v153.wrapping_add(((v243.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										v248 = i0aedd1bc37e30457(cx, fp.wrapping_add(49664), v142, v153, v154, v156, v247, v247);
										if v248 {
											v251 = (((v224 as u64)) as *const u32).read_unaligned();
											(((v224 as u64)) as *mut u32).write_unaligned(((v251 | 2u32)));
											break 'b42;
										} else {
											break 'b42;
										}
									} else {
										break 'b42;
									}
								}
								if v143 {
									v256 = v219.wrapping_add(1u32);
									if v143 {
										if ((v256 < v154)) {
											v219 = v256;
											continue 'l26;
										} else {
											break 'b22;
										}
									} else {
										break 'b22;
									}
								} else {
									break 'b22;
								}
							}
						} else {
							break 'b22;
						}
					} else {
						break 'b22;
					}
				}
				'b37: {
					if v143 {
						if ((0u32 < v154)) {
							v264 = 0u32;
							'l43: loop {
								'b57: {
									v266 = 2560u32.wrapping_add(24u32.wrapping_mul(v264));
									v269 = v153.wrapping_add(((v266.wrapping_add(12u32) as u64)));
									v270 = (((v269 as u64)) as *const u32).read_unaligned();
									v271 = (v270 == 0u32);
									if v271 {
										v283 = (((v153.wrapping_add(((v266.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
										v285 = bsl_r(v142, splat(if ((v283 > 0u32)) { u32::MAX } else { 0 }), splat(if v271 { u32::MAX } else { 0 }));
										v288 = v285;
										break 'b57;
									} else {
										v288 = splat(if v271 { u32::MAX } else { 0 });
										break 'b57;
									}
								}
								'b70: {
									v289 = v288;
									v290 = and_r(v142, v289);
									v291 = any(&v290);
									if v291 {
										v293 = i56c06231f8774461(cx, fp.wrapping_add(47616), v290, v153, v154, v156, v264);
										v294 = bsl_r(v290, splat(if v293 { u32::MAX } else { 0 }), v288);
										v297 = v294;
										break 'b70;
									} else {
										v297 = v288;
										break 'b70;
									}
								}
								'b85: {
									v298 = v297;
									v299 = and_r(v142, v298);
									v300 = any(&v299);
									if v300 {
										v304 = v153.wrapping_add(((v266.wrapping_add(8u32) as u64)));
										v305 = (((v304 as u64)) as *const u32).read_unaligned();
										(((v304 as u64)) as *mut u32).write_unaligned(((v305 | 8u32)));
										break 'b85;
									} else {
										break 'b85;
									}
								}
								'b105: {
									v310 = (((v269 as u64)) as *const u32).read_unaligned();
									v311 = (v310 == 0u32);
									if v311 {
										v316 = (((v153.wrapping_add(((v266.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
										v318 = bsl_r(v142, splat(if ((v316 > 0u32)) { u32::MAX } else { 0 }), splat(if v311 { u32::MAX } else { 0 }));
										v321 = v318;
										break 'b105;
									} else {
										v321 = splat(if v311 { u32::MAX } else { 0 });
										break 'b105;
									}
								}
								'b123: {
									v322 = v321;
									v323 = and_r(v142, v322);
									v324 = any(&v323);
									if v324 {
										v326 = ia22e48046fde28c1(cx, fp.wrapping_add(47616), v323, v153, v154, v156, v264);
										v327 = bsl_r(v323, splat(if v326 { u32::MAX } else { 0 }), v321);
										v330 = v327;
										break 'b123;
									} else {
										v330 = v321;
										break 'b123;
									}
								}
								'b141: {
									v331 = v330;
									v332 = and_r(v142, v331);
									v333 = any(&v332);
									if v333 {
										v337 = v153.wrapping_add(((v266.wrapping_add(8u32) as u64)));
										v338 = (((v337 as u64)) as *const u32).read_unaligned();
										(((v337 as u64)) as *mut u32).write_unaligned(((v338 | 16u32)));
										break 'b141;
									} else {
										break 'b141;
									}
								}
								if v143 {
									v343 = v264.wrapping_add(1u32);
									if v143 {
										if ((v343 < v154)) {
											v264 = v343;
											continue 'l43;
										} else {
											break 'b37;
										}
									} else {
										break 'b37;
									}
								} else {
									break 'b37;
								}
							}
						} else {
							break 'b37;
						}
					} else {
						break 'b37;
					}
				}
				'b54: {
					if v143 {
						if ((0u32 < v154)) {
							v351 = 0u32;
							'l58: loop {
								'b71: {
									v353 = 2560u32.wrapping_add(24u32.wrapping_mul(v351));
									v356 = v153.wrapping_add(((v353.wrapping_add(8u32) as u64)));
									v357 = (((v356 as u64)) as *const u32).read_unaligned();
									if ((((v357 & 8u32)) != 0u32)) {
										(((v153.wrapping_add(((v353.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(9u32);
										break 'b71;
									} else {
										v373 = (((v356 as u64)) as *const u32).read_unaligned();
										if ((((v373 & 16u32)) != 0u32)) {
											(((v153.wrapping_add(((v353.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(12u32);
											break 'b71;
										} else {
											break 'b71;
										}
									}
								}
								if v143 {
									v383 = v351.wrapping_add(1u32);
									if v143 {
										if ((v383 < v154)) {
											v351 = v383;
											continue 'l58;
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
					} else {
						break 'b54;
					}
				}
				'b69: {
					if v143 {
						if ((0u32 < v154)) {
							(v391, v392, v393, v394, v395, v396, v397, v398, v399, v400, v401) = (v142, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
							'l74: loop {
								'b88: {
									v403 = 2560u32.wrapping_add(24u32.wrapping_mul(v392));
									v406 = (((base_on(&v391, (v153.wrapping_add(((v403 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v410 = (((base_on(&v391, (v153.wrapping_add(((v403.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v414 = (((base_on(&v391, (v153.wrapping_add(((v403.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v414 != 0u32)) {
										(v434, v435, v436, v437, v438, v439, v440, v441, v442) = (v393, v394, v395, v396, v397, v398, v399, v400, v401);
										break 'b88;
									} else {
										v447 = any(&v391);
										if v447 {
											v449 = id2547a0caa978baa(cx, fp.wrapping_add(47616), v391, v153, v154, v156, v392);
											if v447 {
												if ((0u32 < v410)) {
													(v452, v453, v454, v455, v456, v457, v458, v459, v460, v461, v462) = (v391, 0u32, v393, v394, v395, v396, v397, v398, v399, v400, v401);
													'l118: loop {
														'b142: {
															'b136: {
																v468 = (((base_on(&v452, (v153.wrapping_add(((v156.wrapping_add(4u32.wrapping_mul(v406.wrapping_add(v453))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																v469 = i29570e5f5e70ae7a(cx, fp.wrapping_add(47616), v452, v153, v468);
																if v449 {
																	if ((v469 == 3u32)) {
																		(v476, v477, v478, v479, v480, v481, v482, v483, v484) = (v454, v455, v456, v457, v458, v459, v460, v461, v462);
																		break 'b142;
																	} else {
																		break 'b136;
																	}
																} else {
																	break 'b136;
																}
															}
															v493 = any(&v452);
															if v493 {
																'b160: {
																	if ((v469 == 0u32)) {
																		v499 = bsl_r(v452, add_r(v454, splat(1u32 as u32)), v454);
																		(v503, v504, v505, v506, v507, v508, v509, v510) = (v499, v455, v456, v457, v458, v459, v460, v461);
																		break 'b160;
																	} else {
																		if ((v469 == 1u32)) {
																			v514 = bsl_r(v452, add_r(v455, splat(1u32 as u32)), v455);
																			(v503, v504, v505, v506, v507, v508, v509, v510) = (v454, v514, v456, v457, v458, v459, v460, v461);
																			break 'b160;
																		} else {
																			if ((v469 == 2u32)) {
																				v519 = bsl_r(v452, add_r(v456, splat(1u32 as u32)), v456);
																				(v503, v504, v505, v506, v507, v508, v509, v510) = (v454, v455, v519, v457, v458, v459, v460, v461);
																				break 'b160;
																			} else {
																				if ((v469 == 3u32)) {
																					v524 = bsl_r(v452, add_r(v457, splat(1u32 as u32)), v457);
																					(v503, v504, v505, v506, v507, v508, v509, v510) = (v454, v455, v456, v524, v458, v459, v460, v461);
																					break 'b160;
																				} else {
																					if ((v469 == 4u32)) {
																						v529 = bsl_r(v452, add_r(v458, splat(1u32 as u32)), v458);
																						(v503, v504, v505, v506, v507, v508, v509, v510) = (v454, v455, v456, v457, v529, v459, v460, v461);
																						break 'b160;
																					} else {
																						if ((v469 == 5u32)) {
																							v534 = bsl_r(v452, add_r(v459, splat(1u32 as u32)), v459);
																							(v503, v504, v505, v506, v507, v508, v509, v510) = (v454, v455, v456, v457, v458, v534, v460, v461);
																							break 'b160;
																						} else {
																							if ((v469 == 6u32)) {
																								v539 = bsl_r(v452, add_r(v460, splat(1u32 as u32)), v460);
																								(v503, v504, v505, v506, v507, v508, v509, v510) = (v454, v455, v456, v457, v458, v459, v539, v461);
																								break 'b160;
																							} else {
																								v542 = bsl_r(v452, add_r(v461, splat(1u32 as u32)), v461);
																								(v503, v504, v505, v506, v507, v508, v509, v510) = (v454, v455, v456, v457, v458, v459, v460, v542);
																								break 'b160;
																							}
																						}
																					}
																				}
																			}
																		}
																	}
																}
																'b179: {
																	v511 = (v469 == 2u32);
																	if v511 {
																		'b185: {
																			v548 = (((v153.wrapping_add(((v468.wrapping_add(48u32).wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v552 = (((v153.wrapping_add(((v468.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v553 = (v548 == v552);
																			if v553 {
																				v566 = splat(if v553 { u32::MAX } else { 0 });
																				break 'b185;
																			} else {
																				v563 = i0aedd1bc37e30457(cx, fp.wrapping_add(49664), v452, v153, v154, v156, v548, v552);
																				v564 = bsl_r(v452, splat(if v563 { u32::MAX } else { 0 }), splat(if v553 { u32::MAX } else { 0 }));
																				v566 = v564;
																				break 'b185;
																			}
																		}
																		v567 = bsl_r(v452, v566, splat(if v511 { u32::MAX } else { 0 }));
																		v556 = v567;
																		break 'b179;
																	} else {
																		v556 = splat(if v511 { u32::MAX } else { 0 });
																		break 'b179;
																	}
																}
																v557 = v556;
																v558 = and_r(v452, v557);
																v560 = bsl_r(v558, add_r(v462, splat(1u32 as u32)), v462);
																(v476, v477, v478, v479, v480, v481, v482, v483, v484) = (v503, v504, v505, v506, v507, v508, v509, v510, v560);
																break 'b142;
															} else {
																(v476, v477, v478, v479, v480, v481, v482, v483, v484) = (v454, v455, v456, v457, v458, v459, v460, v461, v462);
																break 'b142;
															}
														}
														v485 = bic_r(v452, v141);
														v486 = any(&v485);
														if v486 {
															v569 = v453.wrapping_add(1u32);
															if v486 {
																if ((v569 < v410)) {
																	(v452, v453, v454, v455, v456, v457, v458, v459, v460, v461, v462) = (v485, v569, v476, v477, v478, v479, v480, v481, v482, v483, v484);
																	continue 'l118;
																} else {
																	(v434, v435, v436, v437, v438, v439, v440, v441, v442) = (v476, v477, v478, v479, v480, v481, v482, v483, v484);
																	break 'b88;
																}
															} else {
																(v434, v435, v436, v437, v438, v439, v440, v441, v442) = (v476, v477, v478, v479, v480, v481, v482, v483, v484);
																break 'b88;
															}
														} else {
															(v434, v435, v436, v437, v438, v439, v440, v441, v442) = (v476, v477, v478, v479, v480, v481, v482, v483, v484);
															break 'b88;
														}
													}
												} else {
													(v434, v435, v436, v437, v438, v439, v440, v441, v442) = (v393, v394, v395, v396, v397, v398, v399, v400, v401);
													break 'b88;
												}
											} else {
												(v434, v435, v436, v437, v438, v439, v440, v441, v442) = (v393, v394, v395, v396, v397, v398, v399, v400, v401);
												break 'b88;
											}
										} else {
											(v434, v435, v436, v437, v438, v439, v440, v441, v442) = (v393, v394, v395, v396, v397, v398, v399, v400, v401);
											break 'b88;
										}
									}
								}
								v443 = bic_r(v391, v141);
								v444 = any(&v443);
								if v444 {
									v577 = v392.wrapping_add(1u32);
									if v444 {
										if ((v577 < v154)) {
											(v391, v392, v393, v394, v395, v396, v397, v398, v399, v400, v401) = (v443, v577, v434, v435, v436, v437, v438, v439, v440, v441, v442);
											continue 'l74;
										} else {
											(v417, v418, v419, v420, v421, v422, v423, v424, v425) = (v434, v435, v436, v437, v438, v439, v440, v442, v441);
											break 'b69;
										}
									} else {
										(v417, v418, v419, v420, v421, v422, v423, v424, v425) = (v434, v435, v436, v437, v438, v439, v440, v442, v441);
										break 'b69;
									}
								} else {
									(v417, v418, v419, v420, v421, v422, v423, v424, v425) = (v434, v435, v436, v437, v438, v439, v440, v442, v441);
									break 'b69;
								}
							}
						} else {
							(v417, v418, v419, v420, v421, v422, v423, v424, v425) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
							break 'b69;
						}
					} else {
						(v417, v418, v419, v420, v421, v422, v423, v424, v425) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
						break 'b69;
					}
				}
				v426 = bic_r(v142, v141);
				v427 = any(&v426);
				if v427 {
					'b93: {
						v586 = add_r(splat(v158 as u32), mul_r(splat(4u32 as u32), v417));
						v588 = add_r(v586, mul_r(splat(4u32 as u32), v418));
						v590 = add_r(v588, mul_r(splat(4u32 as u32), v419));
						v592 = add_r(v590, mul_r(splat(4u32 as u32), v420));
						v594 = add_r(v592, mul_r(splat(4u32 as u32), v421));
						v596 = add_r(v594, mul_r(splat(4u32 as u32), v422));
						v598 = add_r(v596, mul_r(splat(4u32 as u32), v423));
						if v427 {
							if ((0u32 < v154)) {
								(v601, v602, v603, v604, v605, v606, v607, v608, v609, v610, v611, v612, v613, v614, v615, v616, v617, v618) = (v426, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v424, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
								'l102: loop {
									'b119: {
										v620 = 2560u32.wrapping_add(24u32.wrapping_mul(v602));
										v623 = (((base_on(&v601, (v153.wrapping_add(((v620 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v627 = (((base_on(&v601, (v153.wrapping_add(((v620.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v631 = (((base_on(&v601, (v153.wrapping_add(((v620.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										if ((v631 != 0u32)) {
											v669 = bsl_r(v601, add_r(v603, splat(1u32 as u32)), v603);
											v670 = i4a67949383d3ba73(cx, fp.wrapping_add(47616), v601, v93, v150, v602, 0u32);
											v671 = lo::<2, 4>(v670);
											v672 = i4a67949383d3ba73(cx, fp.wrapping_add(47616), v601, v93, v150, v602, 1u32);
											v673 = lo::<2, 4>(v672);
											v674 = ceq_r(v604, splat(0u32 as u32));
											v676 = orr_r(v674, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v671.0[r]), vreinterpretq_s32_u32(v605.0[r])); r += 1; } R(_o) }));
											v677 = ceq_r(v671, v605);
											v681 = orr_r(v676, and_r(v677, clt_r(v673, v606)));
											v682 = and_r(v601, v681);
											v683 = bsl_r(v682, v671, v605);
											v684 = bsl_r(v682, v673, v606);
											v685 = bsl_r(v682, splat(v631 as u32), v604);
											(v649, v650, v651, v652, v653, v654, v655, v656, v657, v658, v659, v660, v661, v662, v663, v664) = (v669, v685, v683, v684, v607, v608, v609, v610, v611, v612, v613, v614, v615, v616, v617, v618);
											break 'b119;
										} else {
											v687 = any(&v601);
											if v687 {
												v689 = id2547a0caa978baa(cx, fp.wrapping_add(47616), v601, v153, v154, v156, v602);
												if v687 {
													if ((0u32 < v627)) {
														(v692, v693, v694, v695, v696, v697, v698, v699, v700, v701, v702, v703, v704, v705) = (v601, 0u32, v607, v608, v609, v610, v611, v612, v613, v614, v615, v616, v617, v618);
														'l147: loop {
															'b174: {
																'b165: {
																	v706 = v623.wrapping_add(v693);
																	v711 = (((base_on(&v692, (v153.wrapping_add(((v156.wrapping_add(4u32.wrapping_mul(v706)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v715 = (((base_on(&v692, (v153.wrapping_add(((v711.wrapping_add(24u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v716 = v711.wrapping_add(48u32);
																	v717 = i29570e5f5e70ae7a(cx, fp.wrapping_add(47616), v692, v153, v711);
																	if v689 {
																		if ((v717 == 3u32)) {
																			(v724, v725, v726, v727, v728, v729, v730, v731, v732, v733, v734, v735) = (v694, v695, v696, v697, v698, v699, v700, v701, v702, v703, v704, v705);
																			break 'b174;
																		} else {
																			break 'b165;
																		}
																	} else {
																		break 'b165;
																	}
																}
																v744 = any(&v692);
																if v744 {
																	v748 = v153.wrapping_add(((v711.wrapping_add(8u32) as u64)));
																	v749 = (((v748 as u64)) as *const u32).read_unaligned();
																	(v752, v753, v754) = (v692, 0u32, splat(4294967295u32 as u32));
																	'l184: loop {
																		'b198: {
																			v755 = any(&v752);
																			if v755 {
																				'b201: {
																					v783 = (v753 < 8u32);
																					if v783 {
																						v787 = bsl_r(v752, ceq_r(v754, splat(4294967295u32 as u32)), splat(if v783 { u32::MAX } else { 0 }));
																						v790 = v787;
																						break 'b201;
																					} else {
																						v790 = splat(if v783 { u32::MAX } else { 0 });
																						break 'b201;
																					}
																				}
																				v791 = v790;
																				v792 = and_r(v752, v791);
																				v793 = any(&v792);
																				if v793 {
																					'b217: {
																						if ((v749 != 0u32)) {
																							v803 = (((v153.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(v753))) as u64))) as u64)) as *const u32).read_unaligned();
																							if ((v803 == v749)) {
																								v807 = bsl_r(v792, splat(v753 as u32), v754);
																								v810 = v807;
																								break 'b217;
																							} else {
																								v810 = v754;
																								break 'b217;
																							}
																						} else {
																							v810 = v754;
																							break 'b217;
																						}
																					}
																					v811 = bic_r(v792, v141);
																					v812 = any(&v811);
																					if v812 {
																						v814 = v753.wrapping_add(1u32);
																						(v752, v753, v754) = (v811, v814, v810);
																						continue 'l184;
																					} else {
																						v757 = v810;
																						break 'b198;
																					}
																				} else {
																					v757 = v754;
																					break 'b198;
																				}
																			} else {
																				v757 = v754;
																				break 'b198;
																			}
																		}
																		'b206: {
																			v758 = bic_r(v692, v141);
																			if any(&v758) { (((v153.wrapping_add(((v711.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v757)[last(&v758)] as u32)); }
																			v763 = ceq_r(v757, splat(4294967295u32 as u32));
																			v764 = (v717 == 0u32);
																			v766 = and_r(v763, splat(if v764 { u32::MAX } else { 0 }));
																			v767 = and_r(v758, v766);
																			v769 = bsl_r(v767, add_r(v694, splat(1u32 as u32)), v694);
																			v772 = v153.wrapping_add(((v711.wrapping_add(28u32) as u64)));
																			v773 = (((base_on(&v758, (v772 as u64)) as u64)) as *const u32).read_unaligned();
																			v775 = cgt_r(splat(v773 as u32), v695);
																			v776 = and_r(v758, v775);
																			v777 = (((base_on(&v776, (v772 as u64)) as u64)) as *const u32).read_unaligned();
																			v778 = bsl_r(v776, splat(v777 as u32), v695);
																			v779 = i59ea1f512f47d581(cx, fp.wrapping_add(47616), v758, v153, v711);
																			v781 = bsl_r(v758, add_r(v696, splat(v779 as u32)), v696);
																			if v764 {
																				v818 = bsl_r(v758, add_r(v697, splat(1u32 as u32)), v697);
																				v820 = add_r(splat(v158 as u32), mul_r(splat(4u32 as u32), v697));
																				{ let i = words2(v820); stj_u32(v758, splat(v706 as u32), |j| ((0u64.wrapping_add((v153 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																				(v827, v828, v829, v830, v831, v832, v833, v834, v835) = (v818, v698, v699, v700, v701, v702, v703, v704, v705);
																				break 'b206;
																			} else {
																				if ((v717 == 1u32)) {
																					v839 = bsl_r(v758, add_r(v698, splat(1u32 as u32)), v698);
																					v841 = add_r(v586, mul_r(splat(4u32 as u32), v698));
																					{ let i = words2(v841); stj_u32(v758, splat(v706 as u32), |j| ((0u64.wrapping_add((v153 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																					(v827, v828, v829, v830, v831, v832, v833, v834, v835) = (v697, v839, v699, v700, v701, v702, v703, v704, v705);
																					break 'b206;
																				} else {
																					'b223: {
																						v846 = (v717 == 2u32);
																						if v846 {
																							'b229: {
																								v851 = (((base_on(&v758, (v153.wrapping_add(((v716.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																								v852 = (((base_on(&v758, (v748 as u64)) as u64)) as *const u32).read_unaligned();
																								v853 = (v851 == v852);
																								if v853 {
																									v866 = splat(if v853 { u32::MAX } else { 0 });
																									break 'b229;
																								} else {
																									v863 = i0aedd1bc37e30457(cx, fp.wrapping_add(49664), v758, v153, v154, v156, v851, v852);
																									v864 = bsl_r(v758, splat(if v863 { u32::MAX } else { 0 }), splat(if v853 { u32::MAX } else { 0 }));
																									v866 = v864;
																									break 'b229;
																								}
																							}
																							v867 = bsl_r(v758, v866, splat(if v846 { u32::MAX } else { 0 }));
																							v856 = v867;
																							break 'b223;
																						} else {
																							v856 = splat(if v846 { u32::MAX } else { 0 });
																							break 'b223;
																						}
																					}
																					'b237: {
																						v857 = v856;
																						v858 = and_r(v758, v857);
																						v859 = bic_r(v758, v857);
																						v860 = any(&v858);
																						if v860 {
																							v870 = bsl_r(v858, add_r(v699, splat(1u32 as u32)), v699);
																							v872 = add_r(v588, mul_r(splat(4u32 as u32), v699));
																							{ let i = words2(v872); stj_u32(v858, splat(v706 as u32), |j| ((0u64.wrapping_add((v153 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v878 = v870;
																							break 'b237;
																						} else {
																							v878 = v699;
																							break 'b237;
																						}
																					}
																					v879 = any(&v859);
																					if v879 {
																						if v846 {
																							v884 = bsl_r(v859, add_r(v700, splat(1u32 as u32)), v700);
																							v886 = add_r(v588, mul_r(splat(4u32 as u32), v700));
																							{ let i = words2(v886); stj_u32(v859, splat(v706 as u32), |j| ((0u64.wrapping_add((v153 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							(v827, v828, v829, v830, v831, v832, v833, v834, v835) = (v697, v698, v878, v884, v701, v702, v703, v704, v705);
																							break 'b206;
																						} else {
																							if ((v717 == 3u32)) {
																								v894 = bsl_r(v859, add_r(v701, splat(1u32 as u32)), v701);
																								v896 = add_r(v590, mul_r(splat(4u32 as u32), v701));
																								{ let i = words2(v896); stj_u32(v859, splat(v706 as u32), |j| ((0u64.wrapping_add((v153 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v827, v828, v829, v830, v831, v832, v833, v834, v835) = (v697, v698, v878, v700, v894, v702, v703, v704, v705);
																								break 'b206;
																							} else {
																								if ((v717 == 4u32)) {
																									v904 = bsl_r(v859, add_r(v702, splat(1u32 as u32)), v702);
																									v906 = add_r(v592, mul_r(splat(4u32 as u32), v702));
																									{ let i = words2(v906); stj_u32(v859, splat(v706 as u32), |j| ((0u64.wrapping_add((v153 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v827, v828, v829, v830, v831, v832, v833, v834, v835) = (v697, v698, v878, v700, v701, v904, v703, v704, v705);
																									break 'b206;
																								} else {
																									if ((v717 == 5u32)) {
																										v914 = bsl_r(v859, add_r(v703, splat(1u32 as u32)), v703);
																										v916 = add_r(v594, mul_r(splat(4u32 as u32), v703));
																										{ let i = words2(v916); stj_u32(v859, splat(v706 as u32), |j| ((0u64.wrapping_add((v153 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										(v827, v828, v829, v830, v831, v832, v833, v834, v835) = (v697, v698, v878, v700, v701, v702, v914, v704, v705);
																										break 'b206;
																									} else {
																										if ((v717 == 6u32)) {
																											v924 = bsl_r(v859, add_r(v704, splat(1u32 as u32)), v704);
																											v926 = add_r(v596, mul_r(splat(4u32 as u32), v704));
																											{ let i = words2(v926); stj_u32(v859, splat(v706 as u32), |j| ((0u64.wrapping_add((v153 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v827, v828, v829, v830, v831, v832, v833, v834, v835) = (v697, v698, v878, v700, v701, v702, v703, v924, v705);
																											break 'b206;
																										} else {
																											v932 = bsl_r(v859, add_r(v705, splat(1u32 as u32)), v705);
																											v934 = add_r(v598, mul_r(splat(4u32 as u32), v705));
																											{ let i = words2(v934); stj_u32(v859, splat(v706 as u32), |j| ((0u64.wrapping_add((v153 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v827, v828, v829, v830, v831, v832, v833, v834, v835) = (v697, v698, v878, v700, v701, v702, v703, v704, v932);
																											break 'b206;
																										}
																									}
																								}
																							}
																						}
																					} else {
																						(v827, v828, v829, v830, v831, v832, v833, v834, v835) = (v697, v698, v878, v700, v701, v702, v703, v704, v705);
																						break 'b206;
																					}
																				}
																			}
																		}
																		'b220: {
																			v836 = any(&v758);
																			if v836 {
																				if ((0u32 < v715)) {
																					(v939, v940) = (splat(v716 as u32), 0u32);
																					'l226: loop {
																						v941 = add_r(v939, splat(8u32 as u32));
																						v944 = ld_u32((0u64.wrapping_add((v153 as u64))) as *const u8, ix_on(v758, v941), 1);
																						v949 = bsl_r(v758, add_r(v939, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v944)))), v939);
																						if v836 {
																							v959 = v940.wrapping_add(1u32);
																							if v836 {
																								if ((v959 < v715)) {
																									(v939, v940) = (v949, v959);
																									continue 'l226;
																								} else {
																									v951 = v949;
																									break 'b220;
																								}
																							} else {
																								v951 = v949;
																								break 'b220;
																							}
																						} else {
																							v951 = v949;
																							break 'b220;
																						}
																					}
																				} else {
																					v951 = splat(v716 as u32);
																					break 'b220;
																				}
																			} else {
																				v951 = splat(v716 as u32);
																				break 'b220;
																			}
																		}
																		'b240: {
																			'b236: {
																				if ((v717 < 4u32)) {
																					if v689 {
																						break 'b240;
																					} else {
																						break 'b236;
																					}
																				} else {
																					break 'b236;
																				}
																			}
																			if ((v717 >= 4u32)) {
																				v980 = ide903a289dca9d9c(cx, fp.wrapping_add(47616), v758, v153, v711);
																				if v980 {
																					break 'b240;
																				} else {
																					(v724, v725, v726, v727, v728, v729, v730, v731, v732, v733, v734, v735) = (v769, v778, v781, v827, v828, v829, v830, v831, v832, v833, v834, v835);
																					break 'b174;
																				}
																			} else {
																				(v724, v725, v726, v727, v728, v729, v730, v731, v732, v733, v734, v735) = (v769, v778, v781, v827, v828, v829, v830, v831, v832, v833, v834, v835);
																				break 'b174;
																			}
																		}
																		v967 = add_r(v951, splat(12u32 as u32));
																		v969 = add64(splat64(v153 as u64), cat_w(v967, R([vdupq_n_u32(0); 2])));
																		v970 = ld_u32(base_on(&v758, 0u64.wrapping_add((v153 as u64))), ix_on(v758, v967), 1);
																		{ let i = words2(v967); stj_u32(v758, orr_r(v970, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v153 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		(v724, v725, v726, v727, v728, v729, v730, v731, v732, v733, v734, v735) = (v769, v778, v781, v827, v828, v829, v830, v831, v832, v833, v834, v835);
																		break 'b174;
																	}
																} else {
																	(v724, v725, v726, v727, v728, v729, v730, v731, v732, v733, v734, v735) = (v694, v695, v696, v697, v698, v699, v700, v701, v702, v703, v704, v705);
																	break 'b174;
																}
															}
															v736 = bic_r(v692, v141);
															v737 = any(&v736);
															if v737 {
																v985 = v693.wrapping_add(1u32);
																if v737 {
																	if ((v985 < v627)) {
																		(v692, v693, v694, v695, v696, v697, v698, v699, v700, v701, v702, v703, v704, v705) = (v736, v985, v724, v725, v726, v727, v728, v729, v730, v731, v732, v733, v734, v735);
																		continue 'l147;
																	} else {
																		(v649, v650, v651, v652, v653, v654, v655, v656, v657, v658, v659, v660, v661, v662, v663, v664) = (v603, v604, v605, v606, v724, v725, v726, v727, v728, v729, v730, v731, v732, v733, v734, v735);
																		break 'b119;
																	}
																} else {
																	(v649, v650, v651, v652, v653, v654, v655, v656, v657, v658, v659, v660, v661, v662, v663, v664) = (v603, v604, v605, v606, v724, v725, v726, v727, v728, v729, v730, v731, v732, v733, v734, v735);
																	break 'b119;
																}
															} else {
																(v649, v650, v651, v652, v653, v654, v655, v656, v657, v658, v659, v660, v661, v662, v663, v664) = (v603, v604, v605, v606, v724, v725, v726, v727, v728, v729, v730, v731, v732, v733, v734, v735);
																break 'b119;
															}
														}
													} else {
														(v649, v650, v651, v652, v653, v654, v655, v656, v657, v658, v659, v660, v661, v662, v663, v664) = (v603, v604, v605, v606, v607, v608, v609, v610, v611, v612, v613, v614, v615, v616, v617, v618);
														break 'b119;
													}
												} else {
													(v649, v650, v651, v652, v653, v654, v655, v656, v657, v658, v659, v660, v661, v662, v663, v664) = (v603, v604, v605, v606, v607, v608, v609, v610, v611, v612, v613, v614, v615, v616, v617, v618);
													break 'b119;
												}
											} else {
												(v649, v650, v651, v652, v653, v654, v655, v656, v657, v658, v659, v660, v661, v662, v663, v664) = (v603, v604, v605, v606, v607, v608, v609, v610, v611, v612, v613, v614, v615, v616, v617, v618);
												break 'b119;
											}
										}
									}
									v665 = bic_r(v601, v141);
									v666 = any(&v665);
									if v666 {
										v993 = v602.wrapping_add(1u32);
										if v666 {
											if ((v993 < v154)) {
												(v601, v602, v603, v604, v605, v606, v607, v608, v609, v610, v611, v612, v613, v614, v615, v616, v617, v618) = (v665, v993, v649, v650, v651, v652, v653, v654, v655, v656, v657, v658, v659, v660, v661, v662, v663, v664);
												continue 'l102;
											} else {
												(v634, v635, v636, v637, v638, v639, v640) = (v649, v654, v653, v655, v650, v651, v652);
												break 'b93;
											}
										} else {
											(v634, v635, v636, v637, v638, v639, v640) = (v649, v654, v653, v655, v650, v651, v652);
											break 'b93;
										}
									} else {
										(v634, v635, v636, v637, v638, v639, v640) = (v649, v654, v653, v655, v650, v651, v652);
										break 'b93;
									}
								}
							} else {
								(v634, v635, v636, v637, v638, v639, v640) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32));
								break 'b93;
							}
						} else {
							(v634, v635, v636, v637, v638, v639, v640) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32));
							break 'b93;
						}
					}
					v641 = bic_r(v426, v141);
					v642 = any(&v641);
					if v642 {
						'b122: {
							v1001 = v153.wrapping_add(508u64);
							v1002 = ib8796545db81c16c(cx, fp.wrapping_add(47616), v641, v153, v154);
							(((v1001 as u64)) as *mut u32).write_unaligned((words2(v1002)[last(&v641)] as u32));
							(((v153.wrapping_add(492u64) as u64)) as *mut u32).write_unaligned((words2(v634)[last(&v641)] as u32));
							(((v153.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words2(v635)[last(&v641)] as u32));
							(((v153.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words2(v417)[last(&v641)] as u32));
							(((v157 as u64)) as *mut u32).write_unaligned(v158);
							(((v153.wrapping_add(544u64) as u64)) as *mut u32).write_unaligned((words2(v418)[last(&v641)] as u32));
							(((v153.wrapping_add(548u64) as u64)) as *mut u32).write_unaligned((words2(v586)[last(&v641)] as u32));
							(((v153.wrapping_add(552u64) as u64)) as *mut u32).write_unaligned((words2(v419)[last(&v641)] as u32));
							(((v153.wrapping_add(556u64) as u64)) as *mut u32).write_unaligned((words2(v588)[last(&v641)] as u32));
							(((v153.wrapping_add(560u64) as u64)) as *mut u32).write_unaligned((words2(v420)[last(&v641)] as u32));
							(((v153.wrapping_add(564u64) as u64)) as *mut u32).write_unaligned((words2(v590)[last(&v641)] as u32));
							(((v153.wrapping_add(540u64) as u64)) as *mut u32).write_unaligned((words2(v636)[last(&v641)] as u32));
							(((v153.wrapping_add(568u64) as u64)) as *mut u32).write_unaligned((words2(v424)[last(&v641)] as u32));
							(((v153.wrapping_add(572u64) as u64)) as *mut u32).write_unaligned((words2(v637)[last(&v641)] as u32));
							v1029 = v153.wrapping_add(576u64);
							(((v1029 as u64)) as *mut u32).write_unaligned((words2(add_r(v421, v422))[last(&v641)] as u32));
							(((v153.wrapping_add(580u64) as u64)) as *mut u32).write_unaligned((words2(v592)[last(&v641)] as u32));
							v1034 = v153.wrapping_add(592u64);
							(((v1034 as u64)) as *mut u32).write_unaligned((words2(add_r(v423, v425))[last(&v641)] as u32));
							(((v153.wrapping_add(596u64) as u64)) as *mut u32).write_unaligned((words2(v596)[last(&v641)] as u32));
							v1040 = cne_r(v638, splat(0u32 as u32));
							v1041 = and_r(v641, v1040);
							v1042 = any(&v1041);
							if v1042 {
								(((v153.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words2(v638)[last(&v1041)] as u32));
								(((v153.wrapping_add(500u64) as u64)) as *mut i32).write_unaligned((words2(v639)[last(&v1041)] as i32));
								(((v153.wrapping_add(504u64) as u64)) as *mut u32).write_unaligned((words2(v640)[last(&v1041)] as u32));
								break 'b122;
							} else {
								break 'b122;
							}
						}
						v1053 = v118.wrapping_add(412u64);
						v1055 = (((v153.wrapping_add(524u64) as u64)) as *const u32).read_unaligned();
						(((v1053 as u64)) as *mut u32).write_unaligned(v1055.wrapping_sub(320u32));
						v1059 = cne_r(v634, splat(0u32 as u32));
						v1060 = and_r(v641, v1059);
						v1061 = any(&v1060);
						if v1061 {
							(((v119 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v638))[last(&v1060)] as u32));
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
			} else {
				return ;
			}
		}
	}
}

/// `enc_rel`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1f3fd81bdb942e1d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v21: R<2>;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v19: R<2>;
	let mut v24: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v26: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v50: u8;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: u8;
	let mut v59: u32;
	let mut v64: u32;
	let mut v66: R<2>;
	'b4: {
		v2 = k;
		v12 = ceq_r(a2, splat(0u32 as u32));
		v13 = and_r(v2, v12);
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			(v21, v22, v23) = (v14, 0u32, splat(if false { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v24 = any(&v21);
					if v24 {
						v36 = clt_r(a1, splat(8u32 as u32));
						v37 = bic_r(v21, v36);
						v40 = clt_r(splat(v22 as u32), bsl_r(v37, splat(8u32 as u32), a1));
						v41 = and_r(v21, v40);
						v42 = any(&v41);
						if v42 {
							v45 = v23;
							v46 = bic_r(v41, v45);
							v50 = (((base_on(&v46, (a0.wrapping_add(((48u32.wrapping_add(v22) as u64))) as u64)) as u64)) as *const u8).read_unaligned();
							v54 = bsl_r(v41, orr_r(v23, ceq_r(splat(((v50 as u32)) as u32), a2)), v23);
							v55 = bic_r(v41, v13);
							v56 = any(&v55);
							if v56 {
								v59 = v22.wrapping_add(1u32);
								(v21, v22, v23) = (v55, v59, v54);
								continue 'l3;
							} else {
								v26 = v54;
								break 'b9;
							}
						} else {
							v26 = v23;
							break 'b9;
						}
					} else {
						v26 = v23;
						break 'b9;
					}
				}
				'b14: {
					v28 = ceq_r(v26, R([vdupq_n_u32(0); 2]));
					v29 = bic_r(v14, v28);
					v31 = (((base_on(&v29, (a0.wrapping_add(48u64) as u64)) as u64)) as *const u8).read_unaligned();
					if ((((v31 as u32)) == 0u32)) {
						v64 = 1u32;
						break 'b14;
					} else {
						v64 = 0u32;
						break 'b14;
					}
				}
				v66 = bsl_r(v14, bsl_r(v29, splat(v64 as u32), splat(2u32 as u32)), splat(0u32 as u32));
				v19 = v66;
				break 'b4;
			}
		} else {
			v19 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v19;
}


//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `keys_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9b0baa75bd29e828(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) {
	let mut v4: R<1>;
	let mut v8: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v27: u32;
	let mut v28: bool;
	let mut v30: u32;
	let mut v31: bool;
	let mut v39: bool;
	let mut v36: u32;
	let mut v40: bool;
	let mut v44: bool;
	let mut v48: u64;
	let mut v49: u32;
	let mut v53: u32;
	let mut v54: bool;
	let mut v55: bool;
	let mut v45: bool;
	let mut v73: bool;
	let mut v108: u32;
	let mut v124: u64;
	let mut v125: u32;
	let mut v57: u32;
	let mut v69: bool;
	let mut v58: u32;
	let mut v61: u64;
	let mut v65: u32;
	let mut v66: bool;
	let mut v67: bool;
	let mut v128: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v145: u64;
	let mut v146: u32;
	let mut v167: u32;
	let mut v168: u32;
	let mut v77: u32;
	let mut v92: bool;
	let mut v129: u64;
	let mut v130: u32;
	let mut v133: u64;
	let mut v173: u32;
	let mut v174: u32;
	let mut v217: u64;
	let mut v80: bool;
	let mut v93: u64;
	let mut v94: u32;
	let mut v99: u64;
	let mut v100: u32;
	let mut v159: u32;
	let mut v83: bool;
	let mut v86: bool;
	let mut v186: u64;
	let mut v187: u32;
	let mut v192: u64;
	let mut v193: u32;
	let mut v196: u64;
	let mut v197: u64;
	let mut v198: u32;
	let mut v202: u32;
	let mut v204: u32;
	let mut v221: u32;
	let mut v222: u32;
	let mut v223: u32;
	let mut v228: u64;
	let mut v229: u32;
	let mut v231: u32;
	let mut v209: u32;
	let mut v225: u32;
	let mut v226: bool;
	let mut v270: u32;
	let mut v242: u32;
	let mut v243: u32;
	let mut v245: bool;
	let mut v248: bool;
	let mut v249: u32;
	let mut v273: u64;
	let mut v251: u32;
	let mut v255: u32;
	let mut v253: u32;
	let mut v256: u32;
	let mut v260: u32;
	'b4: {
		v4 = k;
		v8 = 0u32;
		v21 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v22 = (fp as u64).wrapping_add(6656);
		(((v22 as u64)) as *mut u32).write_unaligned(0u32);
		v25 = (((v21.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v27 = (((v21.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v28 = (0u32 < v27);
		if v28 {
			(v30, v31) = (0u32, false);
			'l3: loop {
				'b9: {
					v36 = (((v21.wrapping_add(((64u32.wrapping_add(v30.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v36 != 8u32)) {
						v44 = v31;
						break 'b9;
					} else {
						'b16: {
							v48 = v22.wrapping_add(56u64);
							v49 = (((v22 as u64)) as *const u32).read_unaligned();
							v53 = i196683cd53f3f2cd(cx, fp.wrapping_add(22528), v4, v21, v30, v48.wrapping_add((((v49 as u64)).wrapping_mul(32u64))));
							v54 = (v53 == v25);
							v55 = (0u32 < v53);
							if v55 {
								v73 = v54;
								break 'b16;
							} else {
								v73 = v55;
								break 'b16;
							}
						}
						'b31: {
							if v73 {
								v57 = 0u32;
								'l30: loop {
									v58 = (((v22 as u64)) as *const u32).read_unaligned();
									v61 = v48.wrapping_add((((v58 as u64)).wrapping_mul(32u64)));
									v65 = (((v61.wrapping_add((((v57 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									v66 = (v65 == v57);
									v67 = any(&v4);
									if v67 {
										v77 = v57.wrapping_add(1u32);
										if v67 {
											'b65: {
												v80 = (v77 < v53);
												if v80 {
													v83 = if any(&v4) { v66 } else { v80 };
													v86 = v83;
													break 'b65;
												} else {
													v86 = v80;
													break 'b65;
												}
											}
											if v86 {
												v57 = v77;
												continue 'l30;
											} else {
												v69 = v66;
												break 'b31;
											}
										} else {
											v69 = v66;
											break 'b31;
										}
									} else {
										v69 = v66;
										break 'b31;
									}
								}
							} else {
								v69 = v54;
								break 'b31;
							}
						}
						'b48: {
							if v31 {
								v92 = v31;
								break 'b48;
							} else {
								v92 = v69;
								break 'b48;
							}
						}
						v93 = v22.wrapping_add(36u64);
						v94 = (((v22 as u64)) as *const u32).read_unaligned();
						(((v93.wrapping_add((((v94 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(8u32);
						v99 = v22.wrapping_add(16u64);
						v100 = (((v22 as u64)) as *const u32).read_unaligned();
						(((v22 as u64)) as *mut u32).write_unaligned(v100.wrapping_add(1u32));
						(((v99.wrapping_add((((v100 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v53);
						v44 = v92;
						break 'b9;
					}
				}
				v45 = any(&v4);
				if v45 {
					v108 = v30.wrapping_add(1u32);
					if v45 {
						if ((v108 < v27)) {
							(v30, v31) = (v108, v44);
							continue 'l3;
						} else {
							v39 = v44;
							break 'b4;
						}
					} else {
						v39 = v44;
						break 'b4;
					}
				} else {
					v39 = v44;
					break 'b4;
				}
			}
		} else {
			v39 = false;
			break 'b4;
		}
	}
	v40 = any(&v4);
	if v40 {
		'b19: {
			if ((v25 <= 8u32)) {
				if ((!v39)) {
					'b34: {
						if v40 {
							if ((0u32 < v25)) {
								v128 = 0u32;
								'l42: loop {
									v129 = v22.wrapping_add(56u64);
									v130 = (((v22 as u64)) as *const u32).read_unaligned();
									v133 = v129.wrapping_add((((v130 as u64)).wrapping_mul(32u64)));
									(((v133.wrapping_add((((v128 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v128);
									if v40 {
										v159 = v128.wrapping_add(1u32);
										if v40 {
											if ((v159 < v25)) {
												v128 = v159;
												continue 'l42;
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
							} else {
								break 'b34;
							}
						} else {
							break 'b34;
						}
					}
					v139 = v22.wrapping_add(36u64);
					v140 = (((v22 as u64)) as *const u32).read_unaligned();
					(((v139.wrapping_add((((v140 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(8u32);
					v145 = v22.wrapping_add(16u64);
					v146 = (((v22 as u64)) as *const u32).read_unaligned();
					(((v22 as u64)) as *mut u32).write_unaligned(v146.wrapping_add(1u32));
					(((v145.wrapping_add((((v146 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v25);
					break 'b19;
				} else {
					break 'b19;
				}
			} else {
				break 'b19;
			}
		}
		'b37: {
			v124 = (fp as u64).wrapping_add(6660);
			v125 = (((v22 as u64)) as *const u32).read_unaligned();
			(((v124 as u64)) as *mut u32).write_unaligned(v125);
			if v40 {
				if v28 {
					(v167, v168) = (0u32, v8);
					'l43: loop {
						'b59: {
							v173 = (((v21.wrapping_add(((64u32.wrapping_add(v167.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
							v174 = if any(&v4) { v173 } else { v168 };
							if ((((v174 & 1u32)) == 0u32)) {
								break 'b59;
							} else {
								if v40 {
									v186 = v22.wrapping_add(36u64);
									v187 = (((v22 as u64)) as *const u32).read_unaligned();
									(((v186.wrapping_add((((v187 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v174);
									v192 = v22.wrapping_add(16u64);
									v193 = (((v22 as u64)) as *const u32).read_unaligned();
									v196 = v192.wrapping_add((((v193 as u64)).wrapping_mul(4u64)));
									v197 = v22.wrapping_add(56u64);
									v198 = (((v22 as u64)) as *const u32).read_unaligned();
									v202 = i196683cd53f3f2cd(cx, fp.wrapping_add(22528), v4, v21, v167, v197.wrapping_add((((v198 as u64)).wrapping_mul(32u64))));
									(((v196 as u64)) as *mut u32).write_unaligned(v202);
									v204 = (((v22 as u64)) as *const u32).read_unaligned();
									(((v22 as u64)) as *mut u32).write_unaligned(v204.wrapping_add(1u32));
									break 'b59;
								} else {
									break 'b59;
								}
							}
						}
						if v40 {
							v209 = v167.wrapping_add(1u32);
							if v40 {
								if ((v209 < v27)) {
									(v167, v168) = (v209, v174);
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
		if v40 {
			'b64: {
				v217 = (fp as u64).wrapping_add(6668);
				(((v217 as u64)) as *mut u32).write_unaligned(0u32);
				if v40 {
					if v28 {
						(v221, v222, v223) = (0u32, v8, v8);
						'l70: loop {
							'b82: {
								v225 = (((v21.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v226 = (v225 != 0u32);
								if v226 {
									v242 = (((v21.wrapping_add(((64u32.wrapping_add(v221.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
									v243 = if any(&v4) { v242 } else { v222 };
									v245 = if any(&v4) { ((v243 == 32u32)) } else { v226 };
									(v248, v249) = (v245, v243);
									break 'b82;
								} else {
									(v248, v249) = (v226, v222);
									break 'b82;
								}
							}
							'b85: {
								if v248 {
									v251 = if any(&v4) { 1u32 } else { v223 };
									v255 = v251;
									break 'b85;
								} else {
									v253 = if any(&v4) { 0u32 } else { v223 };
									v255 = v253;
									break 'b85;
								}
							}
							v256 = (((v217 as u64)) as *const u32).read_unaligned();
							(((v217 as u64)) as *mut u32).write_unaligned(v256.wrapping_add(v255));
							if v40 {
								v260 = v221.wrapping_add(1u32);
								if v40 {
									if ((v260 < v27)) {
										(v221, v222, v223) = (v260, v249, v255);
										continue 'l70;
									} else {
										break 'b64;
									}
								} else {
									break 'b64;
								}
							} else {
								break 'b64;
							}
						}
					} else {
						break 'b64;
					}
				} else {
					break 'b64;
				}
			}
			'b79: {
				v228 = (fp as u64).wrapping_add(6664);
				v229 = (((v217 as u64)) as *const u32).read_unaligned();
				v231 = (((v21.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				if ((v231 == 3u32)) {
					v270 = v25;
					break 'b79;
				} else {
					v270 = 0u32;
					break 'b79;
				}
			}
			(((v228 as u64)) as *mut u32).write_unaligned(v229.wrapping_add(v270));
			v273 = (fp as u64).wrapping_add(15360);
			core::ptr::copy((v22 as u64) as *const u8, (v273 as u64) as *mut u8, 216);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `wv_xemit`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9b282f1929714b39(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>, a5: u64, a6: u32, a7: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v15: u64;
	let mut v17: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	'b3: {
		v1 = k;
		v15 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		if ((a5 != 0u64)) {
			v20 = add_r(splat(a6 as u32), a7);
			v21 = add_r(a2, splat(24u32 as u32));
			v24 = ldg_u32_o((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v1, v21), 1);
			if4936e2f2b7024c4(cx, fp.wrapping_add(10240), v1, v15, a1, a5, v20, a4, v24, a3);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	return add_r(a7, splat(1u32 as u32));
}

/// `sk_rank_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9b4df6998cc915d6(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: i64, a2: u64) {
	let mut v6: R<1>;
	let mut v17: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u64;
	let mut v28: u64;
	let mut v29: u32;
	let mut v34: u32;
	let mut v30: u64;
	let mut v31: u32;
	let mut v32: bool;
	let mut v35: u32;
	let mut v36: u32;
	let mut v49: u32;
	let mut v54: u64;
	let mut v55: u32;
	let mut v56: u32;
	'b4: {
		v6 = k;
		v17 = i30816d1a9bd44cf2(cx, fp.wrapping_add(2560), v6, 0u64, 0u32, ((a1 as u64)));
		v18 = a0.wrapping_add(51536u64);
		v20 = (((v17 as i64)) as u64);
		v22 = (v20.wrapping_shr(56u64 as u32) as u32);
		v24 = (v20.wrapping_shl(8u64 as u32) | 128u64);
		if ((((v24 & 9223372036854775808u64)) == 0u64)) {
			(v28, v29) = (v24, 0u32);
			'l3: loop {
				v30 = v28.wrapping_shl(1u64 as u32);
				v31 = v29.wrapping_add(1u32);
				v32 = any(&v6);
				if v32 {
					if ((((v30 & 9223372036854775808u64)) == 0u64)) {
						(v28, v29) = (v30, v31);
						continue 'l3;
					} else {
						v34 = v31;
						break 'b4;
					}
				} else {
					v34 = v31;
					break 'b4;
				}
			}
		} else {
			v34 = 0u32;
			break 'b4;
		}
	}
	'b11: {
		v35 = v34.wrapping_add(1u32);
		v36 = v22.wrapping_mul(32u32);
		if ((v35 < 32u32)) {
			v49 = v35;
			break 'b11;
		} else {
			v49 = 32u32;
			break 'b11;
		}
	}
	v54 = v18.wrapping_add((((v36.wrapping_add(v49).wrapping_sub(1u32) as u64)).wrapping_mul(4u64)));
	v55 = (a2 as u32);
	v56 = (((v54 as u64)) as *const u32).read_unaligned();
	(((v54 as u64)) as *mut u32).write_unaligned(v56.wrapping_add(v55));
	return ;
}

/// `rr_next`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9b68099f6d0d4a3a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	v0 = k;
	v7 = a0.wrapping_add(8u64);
	v8 = (((v7 as u64)) as *const u64).read_unaligned();
	v9 = a0.wrapping_add(32u64);
	v10 = (((v7 as u64)) as *const u64).read_unaligned();
	v11 = ie8f653b22cf96407(cx, fp.wrapping_add(1536), v0, v8, v9, v10, a2);
	v12 = (((v7 as u64)) as *const u64).read_unaligned();
	v13 = (((v7 as u64)) as *const u64).read_unaligned();
	v14 = i3287bb6a77f965d9(cx, fp.wrapping_add(1536), v0, v12, v9, v13, a1);
	v16 = clt_r(v11, v14);
	v17 = bic_r(v0, v16);
	return bsl_r(v17, splat(4294967295u32 as u32), v11);
}

/// `chains_finish_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9bdf9a99f87addc7(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v28: R<1>;
	let mut v58: u32;
	let mut v69: bool;
	let mut v87: i64;
	let mut v90: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v94: u64;
	let mut v95: u64;
	let mut v97: u64;
	let mut v100: u32;
	let mut v104: u32;
	let mut v108: u64;
	let mut v111: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v120: u64;
	let mut v121: u32;
	let mut v122: bool;
	let mut v129: bool;
	let mut v126: u32;
	let mut v127: bool;
	let mut v134: R<1>;
	let mut v139: u32;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v154: u64;
	let mut v156: u64;
	let mut v159: u32;
	let mut v161: u32;
	let mut v162: u64;
	let mut v163: u32;
	let mut v165: u32;
	let mut v167: u32;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: u32;
	let mut v174: u32;
	let mut v175: R<1>;
	let mut v177: u32;
	let mut v180: u32;
	let mut v184: u32;
	let mut v188: u32;
	let mut v212: R<1>;
	let mut v236: u32;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v204: u32;
	let mut v208: u32;
	let mut v209: bool;
	let mut v215: u64;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v220: R<1>;
	let mut v221: u32;
	let mut v240: u32;
	let mut v243: u64;
	let mut v244: u32;
	let mut v224: bool;
	let mut v225: R<1>;
	let mut v228: u32;
	let mut v256: u32;
	let mut v261: u32;
	let mut v265: u32;
	let mut v266: R<1>;
	let mut v267: u32;
	let mut v268: bool;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v289: u32;
	let mut v290: R<1>;
	let mut v273: u32;
	let mut v292: u32;
	let mut v296: u32;
	let mut v297: bool;
	let mut v281: u32;
	let mut v309: u32;
	let mut v311: R<1>;
	let mut v314: R<1>;
	let mut v337: u32;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v339: u32;
	let mut v343: u32;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v318: bool;
	let mut v368: R<1>;
	let mut v369: u32;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v398: R<1>;
	let mut v399: bool;
	let mut v323: u64;
	let mut v324: u32;
	let mut v379: u32;
	let mut v382: u32;
	let mut v386: u32;
	let mut v390: u32;
	let mut v561: R<1>;
	let mut v563: R<1>;
	let mut v565: R<1>;
	let mut v329: u32;
	let mut v360: u32;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v418: bool;
	let mut v602: R<1>;
	let mut v603: R<1>;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v414: R<1>;
	let mut v415: bool;
	let mut v420: bool;
	let mut v568: R<1>;
	let mut v569: u32;
	let mut v570: R<1>;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v609: R<1>;
	let mut v610: bool;
	let mut v552: u32;
	let mut v588: u32;
	let mut v591: u32;
	let mut v595: u32;
	let mut v599: u32;
	let mut v1057: R<1>;
	let mut v1058: R<1>;
	let mut v1059: bool;
	let mut v423: R<1>;
	let mut v424: u32;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v638: R<1>;
	let mut v639: u64;
	let mut v641: u32;
	let mut v642: u64;
	let mut v644: u64;
	let mut v646: i64;
	let mut v647: R<2>;
	let mut v649: i32;
	let mut v651: u32;
	let mut v654: i64;
	let mut v655: R<2>;
	let mut v657: u32;
	let mut v658: R<1>;
	let mut v660: R<1>;
	let mut v661: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v617: R<1>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v633: R<1>;
	let mut v671: bool;
	let mut v438: u32;
	let mut v442: u32;
	let mut v634: R<1>;
	let mut v635: bool;
	let mut v673: bool;
	let mut v1070: u64;
	let mut v1072: u32;
	let mut v1076: R<1>;
	let mut v1077: R<1>;
	let mut v1078: bool;
	let mut v450: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v1023: u32;
	let mut v457: R<1>;
	let mut v462: u32;
	let mut v676: R<1>;
	let mut v677: u32;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v473: R<1>;
	let mut v476: R<1>;
	let mut v465: R<1>;
	let mut v469: R<1>;
	let mut v467: R<1>;
	let mut v689: u32;
	let mut v694: u32;
	let mut v698: u32;
	let mut v699: u32;
	let mut v703: u32;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: bool;
	let mut v470: R<1>;
	let mut v711: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v488: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v500: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: bool;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v718: R<1>;
	let mut v723: u32;
	let mut v520: u32;
	let mut v524: u32;
	let mut v525: bool;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v513: R<1>;
	let mut v514: bool;
	let mut v734: R<1>;
	let mut v737: R<1>;
	let mut v726: R<1>;
	let mut v730: R<1>;
	let mut v728: R<1>;
	let mut v539: R<1>;
	let mut v536: bool;
	let mut v537: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v533: R<1>;
	let mut v544: u32;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v742: bool;
	let mut v731: R<1>;
	let mut v540: R<1>;
	let mut v541: bool;
	let mut v542: R<1>;
	let mut v746: u64;
	let mut v747: u32;
	let mut v762: R<1>;
	let mut v763: u32;
	let mut v764: R<1>;
	let mut v750: R<1>;
	let mut v751: R<1>;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v765: bool;
	let mut v759: R<1>;
	let mut v760: bool;
	let mut v794: bool;
	let mut v767: R<1>;
	let mut v1015: u32;
	let mut v798: R<1>;
	let mut v801: R<1>;
	let mut v768: R<1>;
	let mut v773: R<1>;
	let mut v774: R<1>;
	let mut v776: R<1>;
	let mut v777: R<1>;
	let mut v779: R<1>;
	let mut v782: u64;
	let mut v783: u32;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v787: u32;
	let mut v788: R<1>;
	let mut v789: R<1>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v792: bool;
	let mut v802: R<1>;
	let mut v803: R<1>;
	let mut v804: bool;
	let mut v829: R<1>;
	let mut v831: R<1>;
	let mut v837: R<1>;
	let mut v838: bool;
	let mut v814: u32;
	let mut v821: R<1>;
	let mut v841: R<1>;
	let mut v842: R<1>;
	let mut v843: R<1>;
	let mut v844: bool;
	let mut v847: R<1>;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v850: R<1>;
	let mut v851: R<1>;
	let mut v818: R<1>;
	let mut v822: R<1>;
	let mut v823: bool;
	let mut v855: R<1>;
	let mut v857: R<1>;
	let mut v863: R<1>;
	let mut v852: bool;
	let mut v825: u32;
	let mut v864: bool;
	let mut v969: R<1>;
	let mut v970: R<1>;
	let mut v866: R<1>;
	let mut v867: R<1>;
	let mut v868: R<1>;
	let mut v869: bool;
	let mut v934: R<1>;
	let mut v935: R<1>;
	let mut v936: R<1>;
	let mut v937: u32;
	let mut v971: R<1>;
	let mut v875: u32;
	let mut v876: u32;
	let mut v877: bool;
	let mut v880: R<1>;
	let mut v881: R<1>;
	let mut v940: R<1>;
	let mut v941: R<1>;
	let mut v944: R<1>;
	let mut v945: R<1>;
	let mut v948: R<1>;
	let mut v949: R<1>;
	let mut v952: R<1>;
	let mut v953: R<1>;
	let mut v956: R<1>;
	let mut v957: R<1>;
	let mut v959: R<1>;
	let mut v962: R<1>;
	let mut v964: R<1>;
	let mut v965: R<1>;
	let mut v966: R<1>;
	let mut v967: bool;
	let mut v1007: R<1>;
	let mut v1009: R<2>;
	let mut v1010: R<1>;
	let mut v891: R<1>;
	let mut v888: bool;
	let mut v889: R<1>;
	let mut v882: R<1>;
	let mut v883: R<1>;
	let mut v884: R<1>;
	let mut v885: bool;
	let mut v979: R<1>;
	let mut v980: u32;
	let mut v981: u32;
	let mut v982: bool;
	let mut v983: R<1>;
	let mut v986: R<1>;
	let mut v892: R<1>;
	let mut v893: bool;
	let mut v894: R<1>;
	let mut v897: R<1>;
	let mut v899: R<1>;
	let mut v905: R<1>;
	let mut v987: R<1>;
	let mut v988: R<1>;
	let mut v990: R<1>;
	let mut v995: R<1>;
	let mut v996: R<1>;
	let mut v997: bool;
	let mut v906: bool;
	let mut v999: u32;
	let mut v908: R<1>;
	let mut v909: R<1>;
	let mut v910: bool;
	let mut v914: R<1>;
	let mut v916: R<1>;
	let mut v922: R<1>;
	let mut v923: bool;
	let mut v926: R<1>;
	let mut v928: R<1>;
	v28 = k;
	v58 = 0u32;
	v69 = false;
	v87 = 0i64;
	v90 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v92 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v93 = (((a3 as u64)) as *const u32).read_unaligned();
	v94 = (fp as u64).wrapping_add(7936);
	v95 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(45568), v28);
	v97 = (fp as u64).wrapping_add(62464);
	core::ptr::copy((v97 as u64) as *const u8, (v95 as u64) as *mut u8, 176);
	core::ptr::copy((v95 as u64) as *const u8, (v94 as u64) as *mut u8, 176);
	v100 = i1589d6829c219f01(cx, fp.wrapping_add(45568), v28, a27);
	if ((v100 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v104 = i31c96e1c255d59d3(cx, fp.wrapping_add(45568), v28, v100);
			v108 = a1.wrapping_add((((v100.wrapping_mul(v90) as u64)).wrapping_mul(4u64)));
			v111 = a2.wrapping_add(((v100.wrapping_mul(v92) as u64)));
			v117 = ((v100.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v118 = a4.wrapping_add(v117);
			v119 = a5.wrapping_add(v117);
			v120 = v119.wrapping_add(360u64);
			v121 = (((v120 as u64)) as *const u32).read_unaligned();
			v122 = (v121 != 0u32);
			if v122 {
				v129 = v122;
				break 'b5;
			} else {
				v126 = (((v119.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v127 = (v126 != 0u32);
				v129 = v127;
				break 'b5;
			}
		}
		if v129 {
			return ;
		} else {
			v134 = add_r(splat(a27.wrapping_sub(v104).wrapping_mul(8u32) as u32), a28);
			v139 = (((v118.wrapping_add((((0u32.wrapping_add(v93) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v141 = cge_r(v134, splat(v139 as u32));
			v142 = and_r(v28, v141);
			v143 = bic_r(v28, v142);
			v144 = any(&v143);
			if v144 {
				v147 = cne_r(v134, splat(0u32 as u32));
				v148 = and_r(v143, v147);
				v149 = orr_r(v142, v148);
				v150 = bic_r(v143, v149);
				v151 = any(&v150);
				if v151 {
					'b16: {
						v154 = (fp as u64).wrapping_add(26624);
						i3558042997d5e4a2(cx, fp.wrapping_add(45568), v150, v94, v111);
						v156 = (fp as u64).wrapping_add(59904);
						core::ptr::copy((v156 as u64) as *const u8, (v154 as u64) as *mut u8, 208);
						v159 = (((v154.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
						v161 = (((v108.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v162 = i66e97e4abdc83e73(cx, fp.wrapping_add(45568), v150, v94, v161);
						v163 = ic557a4edd1777be7(cx, fp.wrapping_add(45568), v150, v94, v111);
						v165 = (((v162.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
						v167 = (((v162.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
						v169 = (((v162.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
						v170 = v162.wrapping_add(504u64);
						v171 = (((v170 as u64)) as *const u32).read_unaligned();
						if v151 {
							if ((0u32 < v163)) {
								(v174, v175) = (0u32, splat(v58 as u32));
								'l17: loop {
									'b27: {
										v177 = 1200u32.wrapping_add(16u32.wrapping_mul(v174));
										v180 = (((v162.wrapping_add(((v177 as u64))) as u64)) as *const u32).read_unaligned();
										v184 = (((v162.wrapping_add(((v177.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
										v188 = (((v162.wrapping_add(((v177.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
										if ((v188 == 0u32)) {
											if ((v184 > 0u32)) {
												v204 = (((v162.wrapping_add(((v169.wrapping_add(4u32.wrapping_mul(v180)) as u64))) as u64)) as *const u32).read_unaligned();
												v208 = (((v162.wrapping_add(((v204.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
												v209 = (v208 != 0u32);
												if v209 {
													v224 = i10243b5ab601bd3c(cx, fp.wrapping_add(45568), v150, v162, v204);
													v225 = bsl_r(v150, splat(if v224 { u32::MAX } else { 0 }), splat(if v209 { u32::MAX } else { 0 }));
													v212 = v225;
													break 'b27;
												} else {
													v212 = splat(if v209 { u32::MAX } else { 0 });
													break 'b27;
												}
											} else {
												v212 = splat(if false { u32::MAX } else { 0 });
												break 'b27;
											}
										} else {
											v212 = splat(if false { u32::MAX } else { 0 });
											break 'b27;
										}
									}
									v215 = v162.wrapping_add(((v177.wrapping_add(8u32) as u64)));
									v216 = v212;
									v217 = and_r(v150, v216);
									v218 = bic_r(v150, v216);
									v220 = bsl_r(v218, splat(0u32 as u32), bsl_r(v217, splat(1u32 as u32), v175));
									v221 = (words1(v220)[first(&v150) & 7] as u32);
									(((v215 as u64)) as *mut u32).write_unaligned(v221);
									if v151 {
										v228 = v174.wrapping_add(1u32);
										if v151 {
											if ((v228 < v163)) {
												(v174, v175) = (v228, v220);
												continue 'l17;
											} else {
												break 'b16;
											}
										} else {
											break 'b16;
										}
									} else {
										break 'b16;
									}
								}
							} else {
								break 'b16;
							}
						} else {
							break 'b16;
						}
					}
					'b24: {
						if v151 {
							if ((0u32 < v163)) {
								(v236, v237, v238) = (0u32, splat(v58 as u32), splat(if v69 { u32::MAX } else { 0 }));
								'l28: loop {
									'b44: {
										v240 = 1200u32.wrapping_add(16u32.wrapping_mul(v236));
										v243 = v162.wrapping_add(((v240.wrapping_add(8u32) as u64)));
										v244 = (((v243 as u64)) as *const u32).read_unaligned();
										if ((((v244 & 1u32)) != 0u32)) {
											v256 = (((v162.wrapping_add(((v240 as u64))) as u64)) as *const u32).read_unaligned();
											v261 = (((v162.wrapping_add(((v169.wrapping_add(4u32.wrapping_mul(v256)) as u64))) as u64)) as *const u32).read_unaligned();
											v265 = (((v162.wrapping_add(((v261.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
											v266 = bsl_r(v150, splat(v265 as u32), v237);
											v267 = v265;
											v268 = i8a52d519bcdda83d(cx, fp.wrapping_add(47616), v150, v162, v163, v169, v267, v267);
											v269 = bsl_r(v150, splat(if v268 { u32::MAX } else { 0 }), v238);
											v270 = v268;
											if v270 {
												v273 = (((v243 as u64)) as *const u32).read_unaligned();
												(((v243 as u64)) as *mut u32).write_unaligned(((v273 | 2u32)));
												(v278, v279) = (v266, v269);
												break 'b44;
											} else {
												(v278, v279) = (v266, v269);
												break 'b44;
											}
										} else {
											(v278, v279) = (v237, v238);
											break 'b44;
										}
									}
									if v151 {
										v281 = v236.wrapping_add(1u32);
										if v151 {
											if ((v281 < v163)) {
												(v236, v237, v238) = (v281, v278, v279);
												continue 'l28;
											} else {
												break 'b24;
											}
										} else {
											break 'b24;
										}
									} else {
										break 'b24;
									}
								}
							} else {
								break 'b24;
							}
						} else {
							break 'b24;
						}
					}
					'b39: {
						if v151 {
							if ((0u32 < v163)) {
								(v289, v290) = (0u32, splat(if v69 { u32::MAX } else { 0 }));
								'l45: loop {
									'b59: {
										v292 = 1200u32.wrapping_add(16u32.wrapping_mul(v289));
										v296 = (((v162.wrapping_add(((v292.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
										v297 = (v296 == 0u32);
										if v297 {
											v309 = (((v162.wrapping_add(((v292.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
											v311 = bsl_r(v150, splat(if ((v309 > 0u32)) { u32::MAX } else { 0 }), splat(if v297 { u32::MAX } else { 0 }));
											v314 = v311;
											break 'b59;
										} else {
											v314 = splat(if v297 { u32::MAX } else { 0 });
											break 'b59;
										}
									}
									'b74: {
										v315 = bsl_r(v150, v314, v290);
										v316 = (words1(v315)[first(&v150) & 7] != 0);
										if v316 {
											v318 = iaca873790a7d988a(cx, fp.wrapping_add(45568), v150, v162, v163, v169, v289);
											if v318 {
												v323 = v162.wrapping_add(((v292.wrapping_add(8u32) as u64)));
												v324 = (((v323 as u64)) as *const u32).read_unaligned();
												(((v323 as u64)) as *mut u32).write_unaligned(((v324 | 8u32)));
												break 'b74;
											} else {
												break 'b74;
											}
										} else {
											break 'b74;
										}
									}
									if v151 {
										v329 = v289.wrapping_add(1u32);
										if v151 {
											if ((v329 < v163)) {
												(v289, v290) = (v329, v315);
												continue 'l45;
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
							} else {
								break 'b39;
							}
						} else {
							break 'b39;
						}
					}
					'b56: {
						if v151 {
							if ((0u32 < v163)) {
								v337 = 0u32;
								'l60: loop {
									'b75: {
										v339 = 1200u32.wrapping_add(16u32.wrapping_mul(v337));
										v343 = (((v162.wrapping_add(((v339.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										if ((((v343 & 8u32)) != 0u32)) {
											(((v162.wrapping_add(((v339.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(9u32);
											break 'b75;
										} else {
											break 'b75;
										}
									}
									if v151 {
										v360 = v337.wrapping_add(1u32);
										if v151 {
											if ((v360 < v163)) {
												v337 = v360;
												continue 'l60;
											} else {
												break 'b56;
											}
										} else {
											break 'b56;
										}
									} else {
										break 'b56;
									}
								}
							} else {
								break 'b56;
							}
						} else {
							break 'b56;
						}
					}
					'b71: {
						if v151 {
							if ((0u32 < v163)) {
								(v368, v369, v370, v371, v372, v373, v374, v375, v376, v377) = (v150, 0u32, splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(if v69 { u32::MAX } else { 0 }), splat(0u32 as u32));
								'l76: loop {
									'b91: {
										v379 = 1200u32.wrapping_add(16u32.wrapping_mul(v369));
										v382 = (((base_on(&v368, (v162.wrapping_add(((v379 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v386 = (((base_on(&v368, (v162.wrapping_add(((v379.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v390 = (((base_on(&v368, (v162.wrapping_add(((v379.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										if ((v390 != 0u32)) {
											(v406, v407, v408, v409, v410, v411, v412, v413) = (v370, v371, v372, v373, v374, v375, v376, v377);
											break 'b91;
										} else {
											v418 = any(&v368);
											if v418 {
												v420 = i5b8f37344912b344(cx, fp.wrapping_add(45568), v368, v162, v163, v169, v369);
												if v418 {
													if ((0u32 < v386)) {
														(v423, v424, v425, v426, v427, v428, v429, v430, v431, v432) = (v368, 0u32, v370, v371, v372, v373, v374, v375, v376, v377);
														'l118: loop {
															'b131: {
																v438 = (((base_on(&v423, (v162.wrapping_add(((v169.wrapping_add(4u32.wrapping_mul(v382.wrapping_add(v424))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																v442 = (((base_on(&v423, (v162.wrapping_add(((v438.wrapping_add(20u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																if ((v442 == 0u32)) {
																	v450 = bsl_r(v423, splat(0u32 as u32), v425);
																	(v454, v455) = (v450, v426);
																	break 'b131;
																} else {
																	if ((v442 == 2u32)) {
																		v457 = bsl_r(v423, splat(3u32 as u32), v425);
																		(v454, v455) = (v457, v426);
																		break 'b131;
																	} else {
																		'b146: {
																			v462 = (((base_on(&v423, (v162.wrapping_add(((v438.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																			if ((v462 == 4294967295u32)) {
																				v465 = bsl_r(v423, splat(1u32 as u32), v426);
																				v469 = v465;
																				break 'b146;
																			} else {
																				v467 = bsl_r(v423, splat(2u32 as u32), v426);
																				v469 = v467;
																				break 'b146;
																			}
																		}
																		v470 = bsl_r(v423, v469, v425);
																		(v454, v455) = (v470, v469);
																		break 'b131;
																	}
																}
															}
															'b145: {
																if v420 {
																	v473 = bsl_r(v423, ceq_r(v454, splat(3u32 as u32)), splat(if v420 { u32::MAX } else { 0 }));
																	v476 = v473;
																	break 'b145;
																} else {
																	v476 = splat(if v420 { u32::MAX } else { 0 });
																	break 'b145;
																}
															}
															'b156: {
																v477 = v476;
																v478 = and_r(v423, v477);
																v479 = bic_r(v423, v478);
																v480 = bic_r(v479, v149);
																v481 = any(&v480);
																if v481 {
																	'b163: {
																		v484 = ceq_r(v454, splat(0u32 as u32));
																		v485 = and_r(v480, v484);
																		v486 = bic_r(v480, v484);
																		v488 = bsl_r(v485, add_r(v427, splat(1u32 as u32)), v427);
																		v490 = ceq_r(v454, splat(1u32 as u32));
																		v491 = and_r(v486, v490);
																		v492 = bic_r(v486, v490);
																		v494 = bsl_r(v491, add_r(v428, splat(1u32 as u32)), v428);
																		v495 = ceq_r(v454, splat(2u32 as u32));
																		v496 = v495;
																		v497 = and_r(v492, v496);
																		v498 = bic_r(v492, v496);
																		v500 = bsl_r(v497, add_r(v429, splat(1u32 as u32)), v429);
																		v502 = bsl_r(v498, add_r(v430, splat(1u32 as u32)), v430);
																		v503 = and_r(v480, v496);
																		v504 = any(&v503);
																		if v504 {
																			'b168: {
																				v520 = (((v162.wrapping_add(((v438.wrapping_add(48u32).wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																				v524 = (((v162.wrapping_add(((v438.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																				v525 = (v520 == v524);
																				if v525 {
																					v539 = splat(if v525 { u32::MAX } else { 0 });
																					break 'b168;
																				} else {
																					v536 = i8a52d519bcdda83d(cx, fp.wrapping_add(47616), v503, v162, v163, v169, v520, v524);
																					v537 = bsl_r(v503, splat(if v536 { u32::MAX } else { 0 }), splat(if v525 { u32::MAX } else { 0 }));
																					v539 = v537;
																					break 'b168;
																				}
																			}
																			v540 = bsl_r(v503, v539, v431);
																			v541 = (words1(v540)[first(&v503) & 7] != 0);
																			v542 = bsl_r(v503, splat(if v541 { u32::MAX } else { 0 }), v495);
																			(v528, v529) = (v542, v540);
																			break 'b163;
																		} else {
																			(v528, v529) = (v495, v431);
																			break 'b163;
																		}
																	}
																	v530 = v528;
																	v531 = and_r(v480, v530);
																	v533 = bsl_r(v531, add_r(v432, splat(1u32 as u32)), v432);
																	(v507, v508, v509, v510, v511, v512) = (v488, v494, v500, v502, v529, v533);
																	break 'b156;
																} else {
																	(v507, v508, v509, v510, v511, v512) = (v427, v428, v429, v430, v431, v432);
																	break 'b156;
																}
															}
															v513 = bic_r(v423, v149);
															v514 = any(&v513);
															if v514 {
																v544 = v424.wrapping_add(1u32);
																if v514 {
																	if ((v544 < v386)) {
																		(v423, v424, v425, v426, v427, v428, v429, v430, v431, v432) = (v513, v544, v454, v455, v507, v508, v509, v510, v511, v512);
																		continue 'l118;
																	} else {
																		(v406, v407, v408, v409, v410, v411, v412, v413) = (v454, v455, v507, v508, v509, v510, v511, v512);
																		break 'b91;
																	}
																} else {
																	(v406, v407, v408, v409, v410, v411, v412, v413) = (v454, v455, v507, v508, v509, v510, v511, v512);
																	break 'b91;
																}
															} else {
																(v406, v407, v408, v409, v410, v411, v412, v413) = (v454, v455, v507, v508, v509, v510, v511, v512);
																break 'b91;
															}
														}
													} else {
														(v406, v407, v408, v409, v410, v411, v412, v413) = (v370, v371, v372, v373, v374, v375, v376, v377);
														break 'b91;
													}
												} else {
													(v406, v407, v408, v409, v410, v411, v412, v413) = (v370, v371, v372, v373, v374, v375, v376, v377);
													break 'b91;
												}
											} else {
												(v406, v407, v408, v409, v410, v411, v412, v413) = (v370, v371, v372, v373, v374, v375, v376, v377);
												break 'b91;
											}
										}
									}
									v414 = bic_r(v368, v149);
									v415 = any(&v414);
									if v415 {
										v552 = v369.wrapping_add(1u32);
										if v415 {
											if ((v552 < v163)) {
												(v368, v369, v370, v371, v372, v373, v374, v375, v376, v377) = (v414, v552, v406, v407, v408, v409, v410, v411, v412, v413);
												continue 'l76;
											} else {
												(v393, v394, v395, v396, v397) = (v408, v409, v410, v413, v411);
												break 'b71;
											}
										} else {
											(v393, v394, v395, v396, v397) = (v408, v409, v410, v413, v411);
											break 'b71;
										}
									} else {
										(v393, v394, v395, v396, v397) = (v408, v409, v410, v413, v411);
										break 'b71;
									}
								}
							} else {
								(v393, v394, v395, v396, v397) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
								break 'b71;
							}
						} else {
							(v393, v394, v395, v396, v397) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
							break 'b71;
						}
					}
					v398 = bic_r(v150, v149);
					v399 = any(&v398);
					if v399 {
						'b96: {
							v561 = add_r(splat(v171 as u32), mul_r(splat(4u32 as u32), v393));
							v563 = add_r(v561, mul_r(splat(4u32 as u32), v394));
							v565 = add_r(v563, mul_r(splat(4u32 as u32), v395));
							if v399 {
								if ((0u32 < v163)) {
									(v568, v569, v570, v571, v572, v573, v574, v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586) = (v398, 0u32, splat(0u32 as u32), splat64(v87 as u64), splat64(v87 as u64), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(if v69 { u32::MAX } else { 0 }), splat(0u32 as u32), v396, splat(0u32 as u32), splat(0u32 as u32));
									'l105: loop {
										'b119: {
											v588 = 1200u32.wrapping_add(16u32.wrapping_mul(v569));
											v591 = (((base_on(&v568, (v162.wrapping_add(((v588 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
											v595 = (((base_on(&v568, (v162.wrapping_add(((v588.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
											v599 = (((base_on(&v568, (v162.wrapping_add(((v588.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
											if ((v599 != 0u32)) {
												v638 = bsl_r(v568, add_r(v570, splat(1u32 as u32)), v570);
												v639 = (fp as u64).wrapping_add(45568);
												if any(&v568) { core::ptr::copy((v94 as u64) as *const u8, (v639 as u64) as *mut u8, 176); }
												v641 = i83f5696f5512985e(cx, fp.wrapping_add(55296), v568, v639, v159, v569);
												v642 = (fp as u64).wrapping_add(51968);
												i54b53900a77b4d42(cx, fp.wrapping_add(55296), v568, v639, v641);
												v644 = (fp as u64).wrapping_add(64000);
												if any(&v568) { core::ptr::copy((v644 as u64) as *const u8, (v642 as u64) as *mut u8, 80); }
												v646 = ie816c66ead7c6b3f(cx, fp.wrapping_add(55296), v568, v642, v569, 0u32);
												v647 = bsl_w(v568, splat64(v646 as u64), v571);
												v649 = (words1((lo::<1, 2>(v647)))[first(&v568) & 7] as i32);
												if any(&v568) { core::ptr::copy((v94 as u64) as *const u8, (v639 as u64) as *mut u8, 176); }
												v651 = i83f5696f5512985e(cx, fp.wrapping_add(55296), v568, v639, v159, v569);
												i54b53900a77b4d42(cx, fp.wrapping_add(55296), v568, v639, v651);
												if any(&v568) { core::ptr::copy((v644 as u64) as *const u8, (v642 as u64) as *mut u8, 80); }
												v654 = ie816c66ead7c6b3f(cx, fp.wrapping_add(55296), v568, v642, v569, 1u32);
												v655 = bsl_w(v568, splat64(v654 as u64), v572);
												v657 = (words1((lo::<1, 2>(v655)))[first(&v568) & 7] as u32);
												v658 = ceq_r(v573, splat(0u32 as u32));
												v660 = orr_r(v658, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(splat(v649 as u32).0[r]), vreinterpretq_s32_u32(v574.0[r])))));
												v661 = ceq_r(splat(v649 as u32), v574);
												v665 = orr_r(v660, and_r(v661, clt_r(splat(v657 as u32), v575)));
												v666 = and_r(v568, v665);
												v667 = bsl_r(v666, splat(v649 as u32), v574);
												v668 = bsl_r(v666, splat(v657 as u32), v575);
												v669 = bsl_r(v666, splat(v599 as u32), v573);
												(v617, v618, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632, v633) = (v638, v647, v655, v669, v667, v668, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586);
												break 'b119;
											} else {
												v671 = any(&v568);
												if v671 {
													v673 = i5b8f37344912b344(cx, fp.wrapping_add(45568), v568, v162, v163, v169, v569);
													if v671 {
														if ((0u32 < v595)) {
															(v676, v677, v678, v679, v680, v681, v682, v683, v684, v685, v686, v687, v688) = (v568, 0u32, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586);
															'l144: loop {
																'b151: {
																	v689 = v591.wrapping_add(v677);
																	v694 = (((base_on(&v676, (v162.wrapping_add(((v169.wrapping_add(4u32.wrapping_mul(v689)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v698 = (((base_on(&v676, (v162.wrapping_add(((v694.wrapping_add(24u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v699 = v694.wrapping_add(48u32);
																	v703 = (((base_on(&v676, (v162.wrapping_add(((v694.wrapping_add(20u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	if ((v703 == 0u32)) {
																		v711 = bsl_r(v676, splat(0u32 as u32), v678);
																		(v715, v716) = (v711, v679);
																		break 'b151;
																	} else {
																		if ((v703 == 2u32)) {
																			v718 = bsl_r(v676, splat(3u32 as u32), v678);
																			(v715, v716) = (v718, v679);
																			break 'b151;
																		} else {
																			'b167: {
																				v723 = (((base_on(&v676, (v162.wrapping_add(((v694.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																				if ((v723 == 4294967295u32)) {
																					v726 = bsl_r(v676, splat(1u32 as u32), v679);
																					v730 = v726;
																					break 'b167;
																				} else {
																					v728 = bsl_r(v676, splat(2u32 as u32), v679);
																					v730 = v728;
																					break 'b167;
																				}
																			}
																			v731 = bsl_r(v676, v730, v678);
																			(v715, v716) = (v731, v730);
																			break 'b151;
																		}
																	}
																}
																'b166: {
																	if v673 {
																		v734 = bsl_r(v676, ceq_r(v715, splat(3u32 as u32)), splat(if v673 { u32::MAX } else { 0 }));
																		v737 = v734;
																		break 'b166;
																	} else {
																		v737 = splat(if v673 { u32::MAX } else { 0 });
																		break 'b166;
																	}
																}
																'b176: {
																	v738 = v737;
																	v739 = and_r(v676, v738);
																	v740 = bic_r(v676, v739);
																	v741 = bic_r(v740, v149);
																	v742 = any(&v741);
																	if v742 {
																		v746 = v162.wrapping_add(((v694.wrapping_add(8u32) as u64)));
																		v747 = (((v746 as u64)) as *const u32).read_unaligned();
																		(v762, v763, v764) = (v741, 0u32, splat(4294967295u32 as u32));
																		'l175: loop {
																			'b183: {
																				v765 = any(&v762);
																				if v765 {
																					'b186: {
																						v794 = (v763 < 8u32);
																						if v794 {
																							v798 = bsl_r(v762, ceq_r(v764, splat(4294967295u32 as u32)), splat(if v794 { u32::MAX } else { 0 }));
																							v801 = v798;
																							break 'b186;
																						} else {
																							v801 = splat(if v794 { u32::MAX } else { 0 });
																							break 'b186;
																						}
																					}
																					v802 = v801;
																					v803 = and_r(v762, v802);
																					v804 = any(&v803);
																					if v804 {
																						'b200: {
																							if ((v747 != 0u32)) {
																								v814 = (((v162.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(v763))) as u64))) as u64)) as *const u32).read_unaligned();
																								if ((v814 == v747)) {
																									v818 = bsl_r(v803, splat(v763 as u32), v764);
																									v821 = v818;
																									break 'b200;
																								} else {
																									v821 = v764;
																									break 'b200;
																								}
																							} else {
																								v821 = v764;
																								break 'b200;
																							}
																						}
																						v822 = bic_r(v803, v149);
																						v823 = any(&v822);
																						if v823 {
																							v825 = v763.wrapping_add(1u32);
																							(v762, v763, v764) = (v822, v825, v821);
																							continue 'l175;
																						} else {
																							v767 = v821;
																							break 'b183;
																						}
																					} else {
																						v767 = v764;
																						break 'b183;
																					}
																				} else {
																					v767 = v764;
																					break 'b183;
																				}
																			}
																			'b193: {
																				v768 = bic_r(v741, v149);
																				if any(&v768) { (((v162.wrapping_add(((v694.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v767)[last(&v768)] as u32)); }
																				v773 = ceq_r(v767, splat(4294967295u32 as u32));
																				v774 = ceq_r(v715, splat(0u32 as u32));
																				v776 = and_r(v773, v774);
																				v777 = and_r(v768, v776);
																				v779 = bsl_r(v777, add_r(v680, splat(1u32 as u32)), v680);
																				v782 = v162.wrapping_add(((v694.wrapping_add(28u32) as u64)));
																				v783 = (((base_on(&v768, (v782 as u64)) as u64)) as *const u32).read_unaligned();
																				v785 = cgt_r(splat(v783 as u32), v681);
																				v786 = and_r(v768, v785);
																				v787 = (((base_on(&v786, (v782 as u64)) as u64)) as *const u32).read_unaligned();
																				v788 = bsl_r(v786, splat(v787 as u32), v681);
																				v789 = v774;
																				v790 = and_r(v768, v789);
																				v791 = bic_r(v768, v789);
																				v792 = any(&v790);
																				if v792 {
																					v829 = bsl_r(v790, add_r(v682, splat(1u32 as u32)), v682);
																					v831 = add_r(splat(v171 as u32), mul_r(splat(4u32 as u32), v682));
																					{ let i = words1(v831); stj_u32(v790, splat(v689 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																					v837 = v829;
																					break 'b193;
																				} else {
																					v837 = v682;
																					break 'b193;
																				}
																			}
																			'b203: {
																				v838 = any(&v791);
																				if v838 {
																					'b206: {
																						v841 = ceq_r(v715, splat(1u32 as u32));
																						v842 = and_r(v791, v841);
																						v843 = bic_r(v791, v841);
																						v844 = any(&v842);
																						if v844 {
																							v855 = bsl_r(v842, add_r(v683, splat(1u32 as u32)), v683);
																							v857 = add_r(v561, mul_r(splat(4u32 as u32), v683));
																							{ let i = words1(v857); stj_u32(v842, splat(v689 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v863 = v855;
																							break 'b206;
																						} else {
																							v863 = v683;
																							break 'b206;
																						}
																					}
																					v864 = any(&v843);
																					if v864 {
																						'b221: {
																							v866 = ceq_r(v715, splat(2u32 as u32));
																							v867 = v866;
																							v868 = and_r(v843, v867);
																							v869 = any(&v868);
																							if v869 {
																								'b224: {
																									v875 = (((v162.wrapping_add(((v699.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																									v876 = (((v746 as u64)) as *const u32).read_unaligned();
																									v877 = (v875 == v876);
																									if v877 {
																										v891 = splat(if v877 { u32::MAX } else { 0 });
																										break 'b224;
																									} else {
																										v888 = i8a52d519bcdda83d(cx, fp.wrapping_add(47616), v868, v162, v163, v169, v875, v876);
																										v889 = bsl_r(v868, splat(if v888 { u32::MAX } else { 0 }), splat(if v877 { u32::MAX } else { 0 }));
																										v891 = v889;
																										break 'b224;
																									}
																								}
																								v892 = bsl_r(v868, v891, v684);
																								v893 = (words1(v892)[first(&v868) & 7] != 0);
																								v894 = bsl_r(v868, splat(if v893 { u32::MAX } else { 0 }), v866);
																								(v880, v881) = (v894, v892);
																								break 'b221;
																							} else {
																								(v880, v881) = (v866, v684);
																								break 'b221;
																							}
																						}
																						'b228: {
																							v882 = v880;
																							v883 = and_r(v843, v882);
																							v884 = bic_r(v843, v882);
																							v885 = any(&v883);
																							if v885 {
																								v897 = bsl_r(v883, add_r(v685, splat(1u32 as u32)), v685);
																								v899 = add_r(v563, mul_r(splat(4u32 as u32), v685));
																								{ let i = words1(v899); stj_u32(v883, splat(v689 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								v905 = v897;
																								break 'b228;
																							} else {
																								v905 = v685;
																								break 'b228;
																							}
																						}
																						v906 = any(&v884);
																						if v906 {
																							'b239: {
																								v908 = and_r(v884, v867);
																								v909 = bic_r(v884, v867);
																								v910 = any(&v908);
																								if v910 {
																									v914 = bsl_r(v908, add_r(v686, splat(1u32 as u32)), v686);
																									v916 = add_r(v563, mul_r(splat(4u32 as u32), v686));
																									{ let i = words1(v916); stj_u32(v908, splat(v689 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									v922 = v914;
																									break 'b239;
																								} else {
																									v922 = v686;
																									break 'b239;
																								}
																							}
																							v923 = any(&v909);
																							if v923 {
																								v926 = bsl_r(v909, add_r(v687, splat(1u32 as u32)), v687);
																								v928 = add_r(v565, mul_r(splat(4u32 as u32), v687));
																								{ let i = words1(v928); stj_u32(v909, splat(v689 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v847, v848, v849, v850, v851) = (v863, v881, v905, v922, v926);
																								break 'b203;
																							} else {
																								(v847, v848, v849, v850, v851) = (v863, v881, v905, v922, v687);
																								break 'b203;
																							}
																						} else {
																							(v847, v848, v849, v850, v851) = (v863, v881, v905, v686, v687);
																							break 'b203;
																						}
																					} else {
																						(v847, v848, v849, v850, v851) = (v863, v684, v685, v686, v687);
																						break 'b203;
																					}
																				} else {
																					(v847, v848, v849, v850, v851) = (v683, v684, v685, v686, v687);
																					break 'b203;
																				}
																			}
																			'b213: {
																				v852 = any(&v768);
																				if v852 {
																					if ((0u32 < v698)) {
																						(v934, v935, v936, v937) = (v768, splat(v699 as u32), v688, 0u32);
																						'l216: loop {
																							'b227: {
																								v940 = ld_u32(base_on(&v934, 0u64.wrapping_add((v162 as u64))), ix_on(v934, v935), 1);
																								v941 = add_r(v935, splat(4u32 as u32));
																								v944 = ld_u32(base_on(&v934, 0u64.wrapping_add((v162 as u64))), ix_on(v934, v941), 1);
																								v945 = add_r(v935, splat(8u32 as u32));
																								v948 = ld_u32(base_on(&v934, 0u64.wrapping_add((v162 as u64))), ix_on(v934, v945), 1);
																								v949 = add_r(v935, splat(12u32 as u32));
																								v952 = ld_u32(base_on(&v934, 0u64.wrapping_add((v162 as u64))), ix_on(v934, v949), 1);
																								v953 = add_r(v935, splat(28u32 as u32));
																								v956 = ld_u32(base_on(&v934, 0u64.wrapping_add((v162 as u64))), ix_on(v934, v953), 1);
																								v957 = cne_r(v940, splat(5u32 as u32));
																								v959 = and_r(v957, cne_r(v940, splat(7u32 as u32)));
																								v962 = and_r(v959, ceq_r(and_r(v952, splat(255u32 as u32)), splat(255u32 as u32)));
																								v964 = and_r(v962, cne_r(v956, splat(0u32 as u32)));
																								v965 = v964;
																								v966 = and_r(v934, v965);
																								v967 = any(&v966);
																								if v967 {
																									v979 = orr_r(v948, R(core::array::from_fn(|r| vshlq_u32(v956.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
																									v980 = (words1(v944)[first(&v966) & 7] as u32);
																									v981 = (words1(v979)[first(&v966) & 7] as u32);
																									v982 = i09c83c17cbab2c44(cx, fp.wrapping_add(45568), v966, v162, v165, v167, v980, v981);
																									v983 = bsl_r(v966, splat(if v982 { u32::MAX } else { 0 }), v964);
																									v986 = v983;
																									break 'b227;
																								} else {
																									v986 = v964;
																									break 'b227;
																								}
																							}
																							v987 = v986;
																							v988 = and_r(v934, v987);
																							v990 = bsl_r(v988, add_r(v936, splat(1u32 as u32)), v936);
																							v995 = bsl_r(v934, add_r(v935, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v948)))), v935);
																							v996 = bic_r(v934, v149);
																							v997 = any(&v996);
																							if v997 {
																								v999 = v937.wrapping_add(1u32);
																								if v997 {
																									if ((v999 < v698)) {
																										(v934, v935, v936, v937) = (v996, v995, v990, v999);
																										continue 'l216;
																									} else {
																										(v969, v970) = (v995, v990);
																										break 'b213;
																									}
																								} else {
																									(v969, v970) = (v995, v990);
																									break 'b213;
																								}
																							} else {
																								(v969, v970) = (v995, v990);
																								break 'b213;
																							}
																						}
																					} else {
																						(v969, v970) = (splat(v699 as u32), v688);
																						break 'b213;
																					}
																				} else {
																					(v969, v970) = (splat(v699 as u32), v688);
																					break 'b213;
																				}
																			}
																			v971 = bic_r(v768, v149);
																			if v673 {
																				v1007 = add_r(v969, splat(12u32 as u32));
																				v1009 = add64(splat64(v162 as u64), cat_w(v1007, R([vdupq_n_u32(0); 1])));
																				v1010 = ld_u32(base_on(&v971, 0u64.wrapping_add((v162 as u64))), ix_on(v971, v1007), 1);
																				{ let i = words1(v1007); stj_u32(v971, orr_r(v1010, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																				(v750, v751, v752, v753, v754, v755, v756, v757, v758) = (v779, v788, v837, v847, v848, v849, v850, v851, v970);
																				break 'b176;
																			} else {
																				(v750, v751, v752, v753, v754, v755, v756, v757, v758) = (v779, v788, v837, v847, v848, v849, v850, v851, v970);
																				break 'b176;
																			}
																		}
																	} else {
																		(v750, v751, v752, v753, v754, v755, v756, v757, v758) = (v680, v681, v682, v683, v684, v685, v686, v687, v688);
																		break 'b176;
																	}
																}
																v759 = bic_r(v676, v149);
																v760 = any(&v759);
																if v760 {
																	v1015 = v677.wrapping_add(1u32);
																	if v760 {
																		if ((v1015 < v595)) {
																			(v676, v677, v678, v679, v680, v681, v682, v683, v684, v685, v686, v687, v688) = (v759, v1015, v715, v716, v750, v751, v752, v753, v754, v755, v756, v757, v758);
																			continue 'l144;
																		} else {
																			(v617, v618, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632, v633) = (v570, v571, v572, v573, v574, v575, v715, v716, v750, v751, v752, v753, v754, v755, v756, v757, v758);
																			break 'b119;
																		}
																	} else {
																		(v617, v618, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632, v633) = (v570, v571, v572, v573, v574, v575, v715, v716, v750, v751, v752, v753, v754, v755, v756, v757, v758);
																		break 'b119;
																	}
																} else {
																	(v617, v618, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632, v633) = (v570, v571, v572, v573, v574, v575, v715, v716, v750, v751, v752, v753, v754, v755, v756, v757, v758);
																	break 'b119;
																}
															}
														} else {
															(v617, v618, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632, v633) = (v570, v571, v572, v573, v574, v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586);
															break 'b119;
														}
													} else {
														(v617, v618, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632, v633) = (v570, v571, v572, v573, v574, v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586);
														break 'b119;
													}
												} else {
													(v617, v618, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632, v633) = (v570, v571, v572, v573, v574, v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586);
													break 'b119;
												}
											}
										}
										v634 = bic_r(v568, v149);
										v635 = any(&v634);
										if v635 {
											v1023 = v569.wrapping_add(1u32);
											if v635 {
												if ((v1023 < v163)) {
													(v568, v569, v570, v571, v572, v573, v574, v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586) = (v634, v1023, v617, v618, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632, v633);
													continue 'l105;
												} else {
													(v602, v603, v604, v605, v606, v607, v608) = (v633, v617, v626, v625, v620, v621, v622);
													break 'b96;
												}
											} else {
												(v602, v603, v604, v605, v606, v607, v608) = (v633, v617, v626, v625, v620, v621, v622);
												break 'b96;
											}
										} else {
											(v602, v603, v604, v605, v606, v607, v608) = (v633, v617, v626, v625, v620, v621, v622);
											break 'b96;
										}
									}
								} else {
									(v602, v603, v604, v605, v606, v607, v608) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32));
									break 'b96;
								}
							} else {
								(v602, v603, v604, v605, v606, v607, v608) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32));
								break 'b96;
							}
						}
						v609 = bic_r(v398, v149);
						v610 = any(&v609);
						if v610 {
							'b122: {
								(((v162.wrapping_add(476u64) as u64)) as *mut u32).write_unaligned((words1(v602)[last(&v609)] as u32));
								(((v162.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words1(v603)[last(&v609)] as u32));
								(((v162.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words1(v604)[last(&v609)] as u32));
								(((v162.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words1(v393)[last(&v609)] as u32));
								(((v170 as u64)) as *mut u32).write_unaligned(v171);
								(((v162.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words1(v394)[last(&v609)] as u32));
								(((v162.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words1(v561)[last(&v609)] as u32));
								(((v162.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words1(v395)[last(&v609)] as u32));
								(((v162.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words1(v563)[last(&v609)] as u32));
								(((v162.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words1(v397)[last(&v609)] as u32));
								(((v162.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words1(v565)[last(&v609)] as u32));
								(((v162.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words1(v605)[last(&v609)] as u32));
								(((v162.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words1(v396)[last(&v609)] as u32));
								v1057 = cne_r(v606, splat(0u32 as u32));
								v1058 = and_r(v609, v1057);
								v1059 = any(&v1058);
								if v1059 {
									(((v162.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words1(v606)[last(&v1058)] as u32));
									(((v162.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words1(v607)[last(&v1058)] as i32));
									(((v162.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words1(v608)[last(&v1058)] as u32));
									break 'b122;
								} else {
									break 'b122;
								}
							}
							v1070 = v119.wrapping_add(408u64);
							v1072 = (((v162.wrapping_add(492u64) as u64)) as *const u32).read_unaligned();
							(((v1070 as u64)) as *mut u32).write_unaligned(v1072.wrapping_sub(320u32));
							v1076 = cne_r(v603, splat(0u32 as u32));
							v1077 = and_r(v609, v1076);
							v1078 = any(&v1077);
							if v1078 {
								(((v120 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v606))[last(&v1077)] as u32));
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
			} else {
				return ;
			}
		}
	}
}

/// `ix_less`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9c1861f9865d0db9(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<1>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v51: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v87: R<1>;
	let mut v95: R<1>;
	let mut v96: u32;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v99: bool;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v150: R<2>;
	let mut v151: R<1>;
	let mut v152: R<2>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<2>;
	let mut v156: R<1>;
	let mut v161: R<2>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v126: R<2>;
	let mut v127: R<1>;
	let mut v129: R<2>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v140: u32;
	'b5: {
		v0 = k;
		v18 = add64(a0, splat64(20u64 as u64));
		v19 = lda_u32(v18, v0);
		v20 = bsl_r(v0, { let w0 = words1(a1); let w1 = words1(v19); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v21 = lda_u32(v18, v0);
		v22 = bsl_r(v0, { let w0 = words1(a2); let w1 = words1(v21); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v24 = cne_r(v20, v22);
		v25 = and_r(v0, v24);
		v26 = clt_r(v20, v22);
		v27 = bic_r(v0, v25);
		v28 = any(&v27);
		if v28 {
			'b6: {
				v30 = add64(a0, splat64(32u64 as u64));
				v31 = lda_u32(v30, v27);
				v33 = cge_r(v20, v31);
				v34 = and_r(v27, v33);
				v35 = any(&v34);
				if v35 {
					v41 = lda_u64(add64(a0, splat64(256u64 as u64)), v34);
					v42 = lda_u32(v30, v34);
					v44 = i1eb941a460186fdd(cx, fp.wrapping_add(12288), v34, v41, sub_r(v20, v42));
					v45 = add64(a0, splat64(40u64 as u64));
					v46 = lda_u32(v18, v34);
					v48 = i2d2d24735f4196b2(cx, fp.wrapping_add(12288), v34, v45, bsl_r(v34, { let w0 = words1(a1); let w1 = words1(v46); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v44);
					v49 = lda_u32(v18, v34);
					v51 = i2d2d24735f4196b2(cx, fp.wrapping_add(12288), v34, v45, bsl_r(v34, { let w0 = words1(a2); let w1 = words1(v49); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v44);
					v53 = ne64(v48, v51);
					v54 = bic_r(v34, v53);
					v56 = and_r(lt64s(v48, v51), splat(1));
					v61 = bsl_r(v34, cne_r(bsl_r(v54, and_r(clt_r(a1, a2), splat(1)), v56), R([vdupq_n_u32(0); 1])), v26);
					v62 = orr_r(v25, v34);
					(v65, v66) = (v62, v61);
					break 'b6;
				} else {
					(v65, v66) = (v25, v26);
					break 'b6;
				}
			}
			v67 = bic_r(v27, v65);
			v68 = any(&v67);
			if v68 {
				'b12: {
					v71 = lda_u32(add64(a0, splat64(28u64 as u64)), v67);
					v73 = cge_r(v20, v71);
					v74 = and_r(v67, v73);
					v75 = any(&v74);
					if v75 {
						v79 = lda_u32(add64(a0, splat64(36u64 as u64)), v74);
						v81 = add_r(v79, mul_r(v20, splat(120u32 as u32)));
						v82 = add64(a0, splat64(8u64 as u64));
						v83 = lda_u64(v82, v74);
						v87 = lda_u32_o(add64(v83, cat_w(add_r(v81, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v74);
						(v95, v96, v97, v98) = (v74, 0u32, v66, v65);
						'l11: loop {
							'b19: {
								v99 = any(&v95);
								if v99 {
									v109 = clt_r(splat(v96 as u32), v87);
									v110 = and_r(v95, v109);
									v111 = any(&v110);
									if v111 {
										v114 = lda_u64(v82, v110);
										v117 = add64(add64(v114, cat_w(v81, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
										v121 = lda_u16(add64(v117, splat64(((2u32.wrapping_mul(v96) as u64)) as u64)), v110);
										v122 = v121;
										v123 = add64(a0, splat64(40u64 as u64));
										v124 = lda_u32(v18, v110);
										v126 = i2d2d24735f4196b2(cx, fp.wrapping_add(12288), v110, v123, bsl_r(v110, { let w0 = words1(a1); let w1 = words1(v124); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v122);
										v127 = lda_u32(v18, v110);
										v129 = i2d2d24735f4196b2(cx, fp.wrapping_add(12288), v110, v123, bsl_r(v110, { let w0 = words1(a2); let w1 = words1(v127); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v122);
										v131 = ne64(v126, v129);
										v132 = and_r(v110, v131);
										v134 = bsl_r(v132, lt64s(v126, v129), v97);
										v135 = orr_r(v98, v132);
										v136 = bic_r(v110, v135);
										v137 = any(&v136);
										if v137 {
											v140 = v96.wrapping_add(1u32);
											(v95, v96, v97, v98) = (v136, v140, v134, v135);
											continue 'l11;
										} else {
											(v101, v102) = (v135, v134);
											break 'b19;
										}
									} else {
										(v101, v102) = (v98, v97);
										break 'b19;
									}
								} else {
									(v101, v102) = (v98, v97);
									break 'b19;
								}
							}
							v103 = bic_r(v74, v101);
							v105 = bsl_r(v103, clt_r(a1, a2), v102);
							v106 = orr_r(v101, v103);
							(v90, v91) = (v106, v105);
							break 'b12;
						}
					} else {
						(v90, v91) = (v65, v66);
						break 'b12;
					}
				}
				v92 = bic_r(v67, v90);
				v93 = any(&v92);
				if v93 {
					v143 = lda_u64(a0, v92);
					v144 = add64(a0, splat64(16u64 as u64));
					v145 = lda_u32(v144, v92);
					v150 = lda_u64_o(add64(v143, cat_w(add_r(v145, mul_r(splat(8u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v92);
					v151 = lo::<1, 2>(v150);
					v152 = add64(a0, splat64(24u64 as u64));
					v153 = lda_u32(v152, v92);
					v154 = and_r(v151, v153);
					v155 = lda_u64(a0, v92);
					v156 = lda_u32(v144, v92);
					v161 = lda_u64_o(add64(v155, cat_w(add_r(v156, mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v92);
					v162 = lo::<1, 2>(v161);
					v163 = lda_u32(v152, v92);
					v164 = and_r(v162, v163);
					v166 = cne_r(v154, v164);
					v167 = and_r(v92, v166);
					v169 = bsl_r(v167, clt_r(v154, v164), v91);
					v170 = orr_r(v90, v167);
					v171 = bic_r(v92, v170);
					v173 = bsl_r(v171, clt_r(a1, a2), v169);
					v38 = v173;
					break 'b5;
				} else {
					v38 = v91;
					break 'b5;
				}
			} else {
				v38 = v66;
				break 'b5;
			}
		} else {
			v38 = v26;
			break 'b5;
		}
	}
	return v38;
}

/// `merge_enckeys_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9c8c745f194ffadc(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v6: R<1>;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: u32;
	let mut v77: bool;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: R<1>;
	let mut v94: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v101: u64;
	let mut v102: u64;
	let mut v104: u64;
	let mut v108: u32;
	let mut v109: u64;
	let mut v110: u64;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: u64;
	let mut v115: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v124: u64;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u64;
	let mut v134: u64;
	let mut v136: u64;
	v6 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7936);
	v50 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(56320), v6);
	v52 = (fp as u64).wrapping_add(73216);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = i1589d6829c219f01(cx, fp.wrapping_add(56320), v6, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = i31c96e1c255d59d3(cx, fp.wrapping_add(56320), v6, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v47) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v76 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v77 = (v76 != 0u32);
			if v77 {
				v84 = v77;
				break 'b5;
			} else {
				v81 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v82 = (v81 != 0u32);
				v84 = v82;
				break 'b5;
			}
		}
		if v84 {
			return ;
		} else {
			v89 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(8u32) as u32), a28);
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v6, v96);
			v98 = bic_r(v6, v97);
			v99 = any(&v98);
			if v99 {
				v101 = (fp as u64).wrapping_add(19968);
				v102 = (fp as u64).wrapping_add(26624);
				ic274448fc5f9cce2(cx, fp.wrapping_add(56320), v98, v49, v63, v66, false);
				v104 = (fp as u64).wrapping_add(75776);
				core::ptr::copy((v104 as u64) as *const u8, (v102 as u64) as *mut u8, 208);
				core::ptr::copy((v102 as u64) as *const u8, (v101 as u64) as *mut u8, 208);
				v108 = (((v102.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
				v109 = (fp as u64).wrapping_add(33280);
				v110 = v63.wrapping_add(4u64);
				v111 = (((v110 as u64)) as *const u32).read_unaligned();
				v112 = i66e97e4abdc83e73(cx, fp.wrapping_add(56320), v98, v49, v111);
				v113 = (fp as u64).wrapping_add(35328);
				i2aad52c6f8475174(cx, fp.wrapping_add(56320), v98, v112, v108);
				v115 = (fp as u64).wrapping_add(59392);
				core::ptr::copy((v115 as u64) as *const u8, (v113 as u64) as *mut u8, 64);
				core::ptr::copy((v113 as u64) as *const u8, (v109 as u64) as *mut u8, 64);
				v118 = (((v110 as u64)) as *const u32).read_unaligned();
				v119 = i66e97e4abdc83e73(cx, fp.wrapping_add(56320), v98, v49, v118);
				v120 = (fp as u64).wrapping_add(37632);
				v122 = (((v63.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v123 = i66e97e4abdc83e73(cx, fp.wrapping_add(56320), v98, v49, v122);
				v124 = (fp as u64).wrapping_add(56320);
				core::ptr::copy((v109 as u64) as *const u8, (v124 as u64) as *mut u8, 64);
				v126 = (((v124 as u64)) as *const u64).read_unaligned();
				v128 = (((v126.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v129 = (fp as u64).wrapping_add(40960);
				i1118af07ee5db4a2(cx, fp.wrapping_add(56320), v98, v123, v101, v128);
				v131 = (fp as u64).wrapping_add(81920);
				core::ptr::copy((v131 as u64) as *const u8, (v129 as u64) as *mut u8, 104);
				core::ptr::copy((v129 as u64) as *const u8, (v120 as u64) as *mut u8, 104);
				v134 = (fp as u64).wrapping_add(44288);
				i741472129223c201(cx, fp.wrapping_add(56320), v98, v101, v109, v119, v120);
				v136 = (fp as u64).wrapping_add(87552);
				core::ptr::copy((v136 as u64) as *const u8, (v134 as u64) as *mut u8, 352);
				i74c1334fc3cbbd32(cx, fp.wrapping_add(56320), v98, v134, v89);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `text_same`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9ca576aac55f4871(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v14: bool;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v38: R<1>;
	let mut v44: R<2>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	v1 = k;
	v4 = R([vdupq_n_u32(0); 1]);
	v14 = false;
	v15 = fla((fp as u64).wrapping_add(1536), 40);
	v16 = fla((fp as u64).wrapping_add(8448), 40);
	cpy(at((fp as u64).wrapping_add(8448), iota(0), 40), l64(a0), &v1, 24);
	v19 = lda_u32_o(add64(a0, splat64(8u64 as u64)), v1);
	v20 = fla((fp as u64).wrapping_add(9728), 40);
	v21 = add64(v20, splat64(0u64 as u64));
	v22 = add64(v16, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(9728).wrapping_add(0u64), iota(0), 40), at((fp as u64).wrapping_add(8448).wrapping_add(0u64), iota(0), 40), &v1, 24);
	v24 = add64(v20, splat64(24u64 as u64));
	stj_u32(v1, v19, |j| (((fp as u64).wrapping_add(9728).wrapping_add(24u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	v26 = add64(v20, splat64(28u64 as u64));
	stj_u32(v1, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9728).wrapping_add(28u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	v28 = add64(v20, splat64(32u64 as u64));
	stj_u32(v1, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9728).wrapping_add(32u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	v30 = add64(v20, splat64(36u64 as u64));
	stj_u32(v1, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9728).wrapping_add(36u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	v32 = fla((fp as u64).wrapping_add(2816), 40);
	cpyb((fp as u64).wrapping_add(2816), (fp as u64).wrapping_add(9728), &v1, 40);
	cpyb((fp as u64).wrapping_add(1536), (fp as u64).wrapping_add(2816), &v1, 40);
	v35 = fla((fp as u64).wrapping_add(4096), 40);
	cpy(at((fp as u64).wrapping_add(8448), iota(0), 40), l64(a1), &v1, 24);
	v38 = lda_u32_o(add64(a1, splat64(8u64 as u64)), v1);
	cpy(at((fp as u64).wrapping_add(9728).wrapping_add(0u64), iota(0), 40), at((fp as u64).wrapping_add(8448).wrapping_add(0u64), iota(0), 40), &v1, 24);
	stj_u32(v1, v38, |j| (((fp as u64).wrapping_add(9728).wrapping_add(24u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	stj_u32(v1, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9728).wrapping_add(28u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	stj_u32(v1, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9728).wrapping_add(32u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	stj_u32(v1, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(9728).wrapping_add(36u64)).wrapping_add(j as u64 * 40)) as *mut u8);
	v44 = fla((fp as u64).wrapping_add(5376), 40);
	cpyb((fp as u64).wrapping_add(5376), (fp as u64).wrapping_add(9728), &v1, 40);
	cpyb((fp as u64).wrapping_add(4096), (fp as u64).wrapping_add(5376), &v1, 40);
	(v48, v49, v50) = (v1, splat(if v14 { u32::MAX } else { 0 }), v4);
	'l1: loop {
		v51 = id70d36ab835c16a4(cx, fp.wrapping_add(7680), v48, v15);
		v52 = id70d36ab835c16a4(cx, fp.wrapping_add(7680), v48, v35);
		v54 = cne_r(v51, v52);
		v55 = and_r(v48, v54);
		v56 = bsl_r(v55, splat(if false { u32::MAX } else { 0 }), v49);
		v57 = orr_r(v50, v55);
		v58 = bic_r(v48, v57);
		v60 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v51.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
		v61 = and_r(v58, v60);
		v63 = bsl_r(v61, ceq_r(v51, splat((-1i64 as i32) as u32)), v56);
		v64 = orr_r(v57, v61);
		v65 = bic_r(v48, v64);
		v66 = any(&v65);
		if v66 {
			(v48, v49, v50) = (v65, v63, v64);
			continue 'l1;
		} else {
			return v63;
		}
	}
}

/// `row_is`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9ce7a0ccc3c6228b(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v9: R<1>;
	let mut v12: bool;
	let mut v14: R<2>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v26: R<1>;
	let mut v46: u32;
	v3 = k;
	v9 = R([vdupq_n_u32(0); 1]);
	v12 = false;
	v14 = lda_u64_o(add64(a0, splat64(184u64 as u64)), v3);
	v16 = lda_u32_o(add64(v14, splat64(0u64 as u64)), v3);
	(v18, v19, v20, v21) = (v3, 0u32, splat(if v12 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v22 = any(&v18);
			if v22 {
				v30 = clt_r(splat(v19 as u32), v16);
				v31 = and_r(v18, v30);
				v32 = any(&v31);
				if v32 {
					v35 = i151aedc7069fe6e7(cx, fp.wrapping_add(10752), v31, a1, a2, splat(v19 as u32));
					v36 = idb21eda104ec3beb(cx, fp.wrapping_add(10752), v31, a0, a3, v19);
					v38 = ne64(v35, v36);
					v39 = and_r(v31, v38);
					v40 = bsl_r(v39, splat(if false { u32::MAX } else { 0 }), v20);
					v41 = orr_r(v21, v39);
					v42 = bic_r(v31, v41);
					v43 = any(&v42);
					if v43 {
						v46 = v19.wrapping_add(1u32);
						(v18, v19, v20, v21) = (v42, v46, v40, v41);
						continue 'l1;
					} else {
						(v24, v25) = (v41, v40);
						break 'b6;
					}
				} else {
					(v24, v25) = (v21, v20);
					break 'b6;
				}
			} else {
				(v24, v25) = (v21, v20);
				break 'b6;
			}
		}
		v26 = bic_r(v3, v24);
		return bsl_r(v26, splat(if true { u32::MAX } else { 0 }), v25);
	}
}

/// `clif_f17_first_child`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9ce7e7bec1960934(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	v0 = k;
	v7 = i9449a0f10f135d2e(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
	v9 = cgt_r(v7, splat(1u32 as u32));
	v10 = bic_r(v0, v9);
	return bsl_r(v10, splat(4294967295u32 as u32), add_r(a3, splat(1u32 as u32)));
}

/// `atom_is`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9d039b3b65f4f70f(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<1>;
	let mut v10: u32;
	let mut v15: bool;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v53: R<1>;
	let mut v73: R<1>;
	let mut v74: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v78: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: u32;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v82: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	'b3: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v15 = false;
		v17 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
		v18 = add_r(v17, splat(88u32 as u32));
		v21 = and_r(v18, splat(((!0u32)) as u32));
		v22 = lda_u64(a0, v2);
		v25 = lda_u32_o(add64(v22, cat_w(v18, R([vdupq_n_u32(0); 1]))), v2);
		v28 = add_r(v21, mul_r(v25, splat((1i64 as i32) as u32)));
		v30 = ceq_r(a1, splat(0u32 as u32));
		v31 = bic_r(v2, v30);
		v32 = any(&v31);
		if v32 {
			v35 = i3b64381752ec3ccf(cx, fp.wrapping_add(4096), v31, a0, sub_r(a1, splat(1u32 as u32)));
			v36 = bsl_r(v31, v35, splat(0u32 as u32));
			v39 = v36;
			break 'b3;
		} else {
			v39 = splat(0u32 as u32);
			break 'b3;
		}
	}
	v40 = i3b64381752ec3ccf(cx, fp.wrapping_add(4096), v2, a0, a1);
	v41 = fla((fp as u64).wrapping_add(2304), 4);
	v43 = lda_u32_o(add64(a2, splat64(8u64 as u64)), v2);
	stj_u32(v2, v43, |j| (((fp as u64).wrapping_add(2304)).wrapping_add(j as u64 * 4)) as *mut u8);
	(v46, v47, v48, v49, v50) = (v2, splat(v10 as u32), v39, splat(if v15 { u32::MAX } else { 0 }), v8);
	'l4: loop {
		'b9: {
			v51 = any(&v46);
			if v51 {
				v60 = fla((fp as u64).wrapping_add(2560), 4);
				v61 = if836143abf3ccdd9(cx, fp.wrapping_add(4096), v46, a2, v41, v60);
				v62 = bsl_r(v46, v61, v47);
				v63 = cne_r(v61, splat(0u32 as u32));
				v66 = and_r(v63, cne_r(v62, splat(4294967295u32 as u32)));
				v67 = and_r(v46, v66);
				v68 = any(&v67);
				if v68 {
					(v73, v74, v75, v76, v77) = (v67, 0u32, v48, v49, v50);
					'l10: loop {
						'b15: {
							v78 = any(&v73);
							if v78 {
								v85 = clt_r(splat(v74 as u32), v62);
								v86 = and_r(v73, v85);
								v87 = any(&v86);
								if v87 {
									v90 = cge_r(v75, v40);
									v91 = v90;
									v92 = bic_r(v86, v91);
									v93 = lda_u64(a0, v92);
									v97 = lda_u8(add64(v93, cat_w(add_r(v28, v75), R([vdupq_n_u32(0); 1]))), v92);
									v98 = v97;
									v99 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(2560)) as *const u32).add(8 * r))));
									v100 = 8u32.wrapping_mul(v74);
									v105 = orr_r(v90, cne_r(v98, and_r(R(core::array::from_fn(|r| vshlq_u32(v99.0[r], vdupq_n_s32(-(((v100 as u32) % 32) as i32))))), splat(255u32 as u32))));
									v106 = and_r(v86, v105);
									v107 = bsl_r(v106, splat(if false { u32::MAX } else { 0 }), v76);
									v108 = orr_r(v77, v106);
									v109 = bic_r(v86, v108);
									v110 = any(&v109);
									if v110 {
										v113 = v74.wrapping_add(1u32);
										v115 = bsl_r(v109, add_r(v75, splat(1u32 as u32)), v75);
										(v73, v74, v75, v76, v77) = (v109, v113, v115, v107, v108);
										continue 'l10;
									} else {
										(v80, v81) = (v108, v107);
										break 'b15;
									}
								} else {
									(v80, v81) = (v77, v76);
									break 'b15;
								}
							} else {
								(v80, v81) = (v77, v76);
								break 'b15;
							}
						}
						v82 = bic_r(v67, v80);
						(v46, v47, v48, v49, v50) = (v82, v62, v75, v81, v80);
						continue 'l4;
					}
				} else {
					v53 = v62;
					break 'b9;
				}
			} else {
				v53 = v47;
				break 'b9;
			}
		}
		v54 = bic_r(v2, v50);
		v55 = ceq_r(v53, splat(0u32 as u32));
		return bsl_r(v54, and_r(v55, ceq_r(v48, v40)), v49);
	}
}

/// `wave_join_count_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9d19c06c7a2f36b0(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v10: R<1>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: u32;
	let mut v85: bool;
	let mut v92: bool;
	let mut v89: u32;
	let mut v90: bool;
	let mut v95: u64;
	let mut v96: u64;
	let mut v97: u32;
	let mut v98: u64;
	let mut v100: u32;
	let mut v101: u64;
	let mut v103: u32;
	let mut v105: u32;
	let mut v106: u64;
	let mut v108: u64;
	let mut v113: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: u32;
	let mut v135: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u64;
	let mut v150: u32;
	let mut v151: u64;
	let mut v152: u32;
	let mut v153: u64;
	let mut v154: R<1>;
	let mut v156: u32;
	let mut v160: R<1>;
	let mut v162: R<2>;
	v10 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (fp as u64).wrapping_add(7936);
	v58 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(24576), v10);
	v60 = (fp as u64).wrapping_add(41472);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = i1589d6829c219f01(cx, fp.wrapping_add(24576), v10, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v67 = i31c96e1c255d59d3(cx, fp.wrapping_add(24576), v10, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v84 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v85 = (v84 != 0u32);
			if v85 {
				v92 = v85;
				break 'b5;
			} else {
				v89 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v90 = (v89 != 0u32);
				v92 = v90;
				break 'b5;
			}
		}
		if v92 {
			return ;
		} else {
			v95 = (fp as u64).wrapping_add(19712);
			v96 = v71.wrapping_add(24u64);
			v97 = (((v96 as u64)) as *const u32).read_unaligned();
			v98 = i66e97e4abdc83e73(cx, fp.wrapping_add(24576), v10, v57, v97);
			v100 = (((v71.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v101 = i66e97e4abdc83e73(cx, fp.wrapping_add(24576), v10, v57, v100);
			v103 = (((v74.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v105 = (((v74.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v106 = (fp as u64).wrapping_add(21248);
			i084f30362d0bc79a(cx, fp.wrapping_add(24576), v10, v71, v98, v101, 8u32, v103, v105);
			v108 = (fp as u64).wrapping_add(27648);
			core::ptr::copy((v108 as u64) as *const u8, (v106 as u64) as *mut u8, 48);
			core::ptr::copy((v106 as u64) as *const u8, (v95 as u64) as *mut u8, 48);
			v113 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v118 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v120 = cge_r(v113, splat(v118 as u32));
			v121 = and_r(v10, v120);
			v122 = bic_r(v10, v121);
			v123 = any(&v122);
			if v123 {
				v126 = (((v71.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v127 = i66e97e4abdc83e73(cx, fp.wrapping_add(24576), v122, v57, v126);
				v129 = (((v71.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v130 = i66e97e4abdc83e73(cx, fp.wrapping_add(24576), v122, v57, v129);
				v131 = v71.wrapping_add(20u64);
				v132 = (((v131 as u64)) as *const u32).read_unaligned();
				v133 = i66e97e4abdc83e73(cx, fp.wrapping_add(24576), v122, v57, v132);
				v134 = (((v74 as u64)) as *const u32).read_unaligned();
				v135 = if215711fc740445a(cx, fp.wrapping_add(24576), v122, v127, v133, v130, v113, v134, 2u32);
				v137 = ceq_r(v135, splat(4294967295u32 as u32));
				v138 = and_r(v122, v137);
				v139 = orr_r(v121, v138);
				v140 = bic_r(v122, v139);
				v141 = any(&v140);
				if v141 {
					v145 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v146 = i66e97e4abdc83e73(cx, fp.wrapping_add(24576), v140, v57, v145);
					v148 = (((v71.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v149 = i66e97e4abdc83e73(cx, fp.wrapping_add(24576), v140, v57, v148);
					v150 = (((v131 as u64)) as *const u32).read_unaligned();
					v151 = i66e97e4abdc83e73(cx, fp.wrapping_add(24576), v140, v57, v150);
					v152 = (((v96 as u64)) as *const u32).read_unaligned();
					v153 = i66e97e4abdc83e73(cx, fp.wrapping_add(24576), v140, v57, v152);
					v154 = id9aed15014893333(cx, fp.wrapping_add(24576), v140, v57, v127, v146, v149, v151, v153, v95, v130, v113, v135, 2u32, 0u64, 0u32);
					v156 = (((v130.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v160 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v156 as u32), v113), splat(3u32 as u32))));
					v162 = add64(splat64(v130 as u64), cat_w(v160, R([vdupq_n_u32(0); 1])));
					stg_u32_o((0u64.wrapping_add((v130 as u64))) as *mut u8, v160, 1, v140, orr_r(splat(536870912u32 as u32), v154));
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `own_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9d574defcd0006a5(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v12: bool;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v33: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	'b3: {
		v0 = k;
		v12 = ((((a0.wrapping_add(24u64) as u64)) as *const u8).read_unaligned() != 0);
		v14 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v16 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v12 {
			v21 = a0.wrapping_add(32u64);
			v23 = add_r(splat(v16 as u32), mul_r(splat(4u32 as u32), a1));
			v26 = ldg_u32_o((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v0, v23), 1);
			v27 = i058e207226ad5922(cx, fp.wrapping_add(8704), v0, v21, v26, a2);
			v33 = v27;
			break 'b3;
		} else {
			v30 = i6a06be53b11bd04a(cx, fp.wrapping_add(10240), v0, v17, v19.wrapping_add(40u32), a1, a2);
			v31 = v30;
			v33 = v31;
			break 'b3;
		}
	}
	return v33;
}

/// `chains_names_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9d71c162355c641a(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i00595f0730e1fbba(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `drop_parts_drop`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9de7adb36b0caf93(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	ic7dc3841414c63a6(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `merge_xpasses`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9e0ca098d1f4e86c(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	ic907fb9cee14bd82(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}


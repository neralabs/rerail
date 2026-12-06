//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `merge_sort`'s chunk of every lane.
pub(super) unsafe fn i8bf51425561ec1eb(cx: Cx) {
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
	id2ba95d4bf020de8(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `rl_head`, called.
pub(super) unsafe extern "C" fn i8bf95a65c6be5f55(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3: i32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v21: u32;
	let mut v29: u32;
	let mut v37: u32;
	let mut v47: u32;
	let mut v55: u32;
	'b6: {
		'b3: {
			v0 = k;
			if ((a2 == 0u32)) {
				break 'b3;
			} else {
				if ((a2 == 4u32)) {
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v37 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
						v29 = v37;
						break 'b6;
					} else {
						if ((a3 > (0i64 as i32))) {
							v47 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
							v29 = v47;
							break 'b6;
						} else {
							v55 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
							v29 = v55;
							break 'b6;
						}
					}
				}
			}
		}
		v21 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v29 = v21;
		break 'b6;
	}
	return v29;
}

/// `chg_parts`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i8c109615de4dbf2b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64) {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v20: u32;
	let mut v21: u64;
	let mut v23: u32;
	let mut v25: u32;
	let mut v26: bool;
	let mut v28: u32;
	let mut v29: u32;
	let mut v54: bool;
	let mut v59: u32;
	let mut v67: u32;
	let mut v69: u32;
	let mut v73: u32;
	let mut v74: bool;
	let mut v84: u32;
	let mut v85: bool;
	let mut v88: bool;
	let mut v117: u32;
	let mut v119: u32;
	let mut v123: u32;
	let mut v124: bool;
	let mut v126: bool;
	let mut v90: u32;
	let mut v98: u32;
	let mut v135: u32;
	let mut v136: bool;
	let mut v139: bool;
	let mut v79: bool;
	let mut v109: u32;
	let mut v143: u32;
	let mut v151: u32;
	let mut v155: u32;
	let mut v196: u32;
	let mut v197: u32;
	let mut v198: u32;
	let mut v130: bool;
	let mut v165: u64;
	let mut v166: u32;
	let mut v199: u32;
	let mut v207: u32;
	let mut v186: u32;
	let mut v214: u32;
	let mut v215: u32;
	let mut v225: u32;
	let mut v180: u64;
	let mut v181: u32;
	let mut v230: u32;
	let mut v235: u64;
	let mut v236: u32;
	let mut v551: u32;
	let mut v243: u32;
	let mut v250: u32;
	let mut v251: u32;
	let mut v253: u32;
	let mut v261: u32;
	let mut v266: u64;
	let mut v267: u32;
	let mut v271: u32;
	let mut v298: u32;
	let mut v299: u32;
	let mut v300: u32;
	let mut v301: u32;
	let mut v302: u32;
	let mut v308: u32;
	let mut v309: u64;
	let mut v315: u64;
	let mut v316: u32;
	let mut v318: u64;
	let mut v324: u64;
	let mut v325: u32;
	let mut v327: u64;
	let mut v333: u64;
	let mut v334: u32;
	let mut v336: u32;
	let mut v337: u32;
	let mut v339: u32;
	let mut v341: u32;
	let mut v358: u64;
	let mut v359: u32;
	let mut v452: u64;
	let mut v453: u32;
	let mut v459: u32;
	let mut v347: u32;
	let mut v348: u32;
	let mut v349: u32;
	let mut v368: u64;
	let mut v369: u32;
	let mut v468: u32;
	let mut v469: u32;
	let mut v465: u32;
	let mut v379: u32;
	let mut v380: u32;
	let mut v391: u64;
	let mut v392: u32;
	let mut v395: u32;
	let mut v423: u32;
	let mut v430: u32;
	let mut v470: u32;
	let mut v476: u32;
	let mut v481: u64;
	let mut v482: u32;
	let mut v494: u32;
	let mut v434: u32;
	let mut v439: u64;
	let mut v440: u32;
	let mut v531: u32;
	let mut v532: u32;
	let mut v537: u64;
	let mut v538: u32;
	let mut v444: u32;
	let mut v542: u32;
	let mut v518: u32;
	let mut v507: u64;
	let mut v508: u32;
	'b4: {
		v0 = k;
		v20 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a0 as u64)) as *const u64).read_unaligned();
		v23 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v25 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v26 = (0u32 < v20);
		if v26 {
			v28 = 0u32;
			'l3: loop {
				v29 = 2u32.wrapping_mul(v23);
				(((v21.wrapping_add(((v25.wrapping_add(4u32.wrapping_mul(v29.wrapping_add(v20.wrapping_mul(2u32)).wrapping_add(v28))) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
				(((v21.wrapping_add(((v25.wrapping_add(4u32.wrapping_mul(v29.wrapping_add(v20.wrapping_mul(3u32)).wrapping_add(v28))) as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
				(((v21.wrapping_add(((v25.wrapping_add(4u32.wrapping_mul(v29.wrapping_add(v20.wrapping_mul(6u32)).wrapping_add(v28))) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
				v54 = any(&v0);
				if v54 {
					v59 = v28.wrapping_add(1u32);
					if v54 {
						if ((v59 < v20)) {
							v28 = v59;
							continue 'l3;
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	'b12: {
		if v26 {
			v67 = 0u32;
			'l11: loop {
				'b19: {
					v69 = 2560u32.wrapping_add(24u32.wrapping_mul(v67));
					v73 = (((v21.wrapping_add(((v69.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
					v74 = (v73 == 0u32);
					if v74 {
						v84 = (((v21.wrapping_add(((v69.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v85 = (v84 > 0u32);
						v88 = v85;
						break 'b19;
					} else {
						v88 = v74;
						break 'b19;
					}
				}
				'b28: {
					if v88 {
						v90 = 2u32.wrapping_mul(v23);
						v98 = (((v21.wrapping_add(((v25.wrapping_add(4u32.wrapping_mul(v90.wrapping_add(v20.wrapping_mul(0u32)).wrapping_add(v67))) as u64))) as u64)) as *const u32).read_unaligned();
						(((v21.wrapping_add(((v25.wrapping_add(4u32.wrapping_mul(v90.wrapping_add(v20.wrapping_mul(2u32)).wrapping_add(v98))) as u64))) as u64)) as *mut u32).write_unaligned(1u32);
						break 'b28;
					} else {
						break 'b28;
					}
				}
				v79 = any(&v0);
				if v79 {
					v109 = v67.wrapping_add(1u32);
					if v79 {
						if ((v109 < v20)) {
							v67 = v109;
							continue 'l11;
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
	}
	'b21: {
		if v26 {
			v117 = 0u32;
			'l20: loop {
				'b29: {
					v119 = 2560u32.wrapping_add(24u32.wrapping_mul(v117));
					v123 = (((v21.wrapping_add(((v119.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
					v124 = (v123 == 0u32);
					if v124 {
						v135 = (((v21.wrapping_add(((v119.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v136 = (v135 > 0u32);
						v139 = v136;
						break 'b29;
					} else {
						v139 = v124;
						break 'b29;
					}
				}
				'b40: {
					if ((!v139)) {
						break 'b40;
					} else {
						'b48: {
							v143 = 2u32.wrapping_mul(v23);
							v151 = (((v21.wrapping_add(((v25.wrapping_add(4u32.wrapping_mul(v143.wrapping_add(v20.wrapping_mul(0u32)).wrapping_add(v117))) as u64))) as u64)) as *const u32).read_unaligned();
							v155 = (((v21.wrapping_add(((v119.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
							if ((((v155 & 2u32)) != 0u32)) {
								v165 = v21.wrapping_add(((v25.wrapping_add(4u32.wrapping_mul(v143.wrapping_add(v20.wrapping_mul(6u32)).wrapping_add(v151))) as u64)));
								v166 = (((v165 as u64)) as *const u32).read_unaligned();
								(((v165 as u64)) as *mut u32).write_unaligned(((v166 | 8u32)));
								break 'b48;
							} else {
								break 'b48;
							}
						}
						if ((((v155 & 1u32)) != 0u32)) {
							v180 = v21.wrapping_add(((v25.wrapping_add(4u32.wrapping_mul(v143.wrapping_add(v20.wrapping_mul(6u32)).wrapping_add(v151))) as u64)));
							v181 = (((v180 as u64)) as *const u32).read_unaligned();
							(((v180 as u64)) as *mut u32).write_unaligned(((v181 | 16u32)));
							break 'b40;
						} else {
							break 'b40;
						}
					}
				}
				v130 = any(&v0);
				if v130 {
					v186 = v117.wrapping_add(1u32);
					if v130 {
						if ((v186 < v20)) {
							v117 = v186;
							continue 'l20;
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
		} else {
			break 'b21;
		}
	}
	v126 = any(&v0);
	if v126 {
		if v126 {
			if v26 {
				(v196, v197, v198) = (0u32, 0u32, 0u32);
				'l43: loop {
					'b55: {
						v199 = 2u32.wrapping_mul(v23);
						v207 = (((v21.wrapping_add(((v25.wrapping_add(4u32.wrapping_mul(v199.wrapping_add(v20.wrapping_mul(0u32)).wrapping_add(v196))) as u64))) as u64)) as *const u32).read_unaligned();
						if ((v207 != v196)) {
							(v214, v215) = (v197, v198);
							break 'b55;
						} else {
							v225 = (((v21.wrapping_add(((v25.wrapping_add(4u32.wrapping_mul(v199.wrapping_add(v20.wrapping_mul(2u32)).wrapping_add(v196))) as u64))) as u64)) as *const u32).read_unaligned();
							if ((v225 == 0u32)) {
								(v214, v215) = (v197, v198);
								break 'b55;
							} else {
								v230 = v199.wrapping_add(v20.wrapping_mul(3u32));
								v235 = v21.wrapping_add(((v25.wrapping_add(4u32.wrapping_mul(v230.wrapping_add(v196))) as u64)));
								v236 = (((v235 as u64)) as *const u32).read_unaligned();
								if ((v236 != 4294967295u32)) {
									(v214, v215) = (v197, v198);
									break 'b55;
								} else {
									if v126 {
										(((v235 as u64)) as *mut u32).write_unaligned(v197);
										v243 = v199.wrapping_add(v20.wrapping_mul(4u32));
										(((v21.wrapping_add(((v25.wrapping_add(4u32.wrapping_mul(v243.wrapping_add(v196))) as u64))) as u64)) as *mut u32).write_unaligned(v197);
										v250 = v197.wrapping_add(1u32);
										v251 = v198.wrapping_add(1u32);
										v253 = v199.wrapping_add(v20.wrapping_mul(7u32));
										(((v21.wrapping_add(((v25.wrapping_add(4u32.wrapping_mul(v253.wrapping_add(v198))) as u64))) as u64)) as *mut u32).write_unaligned(v196);
										v261 = v199.wrapping_add(v20.wrapping_mul(6u32));
										v266 = v21.wrapping_add(((v25.wrapping_add(4u32.wrapping_mul(v261.wrapping_add(v196))) as u64)));
										v267 = (((v266 as u64)) as *const u32).read_unaligned();
										(((v266 as u64)) as *mut u32).write_unaligned(((v267 | 1u32)));
										v271 = v199.wrapping_add(v20.wrapping_mul(8u32));
										(((v21.wrapping_add(((v25.wrapping_add(4u32.wrapping_mul(v271.wrapping_add(0u32))) as u64))) as u64)) as *mut u32).write_unaligned(v196);
										(((v21.wrapping_add(((v25.wrapping_add(4u32.wrapping_mul(v271.wrapping_add(1u32))) as u64))) as u64)) as *mut u32).write_unaligned(v196);
										(((v21.wrapping_add(((v25.wrapping_add(4u32.wrapping_mul(v271.wrapping_add(2u32))) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
										(((v21.wrapping_add(((v25.wrapping_add(4u32.wrapping_mul(v271.wrapping_add(3u32))) as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
										if v126 {
											(v298, v299, v300) = (1u32, v250, v251);
											'l72: loop {
												'b82: {
													v301 = v298.wrapping_sub(1u32);
													v302 = 4u32.wrapping_mul(v301);
													v308 = (((v21.wrapping_add(((v25.wrapping_add(4u32.wrapping_mul(v271.wrapping_add(v302))) as u64))) as u64)) as *const u32).read_unaligned();
													v309 = (fp as u64).wrapping_add(2304);
													v315 = v21.wrapping_add(((v25.wrapping_add(4u32.wrapping_mul(v271.wrapping_add(v302.wrapping_add(1u32)))) as u64)));
													v316 = (((v315 as u64)) as *const u32).read_unaligned();
													(((v309 as u64)) as *mut u32).write_unaligned(v316);
													v318 = (fp as u64).wrapping_add(2560);
													v324 = v21.wrapping_add(((v25.wrapping_add(4u32.wrapping_mul(v271.wrapping_add(v302.wrapping_add(2u32)))) as u64)));
													v325 = (((v324 as u64)) as *const u32).read_unaligned();
													(((v318 as u64)) as *mut u32).write_unaligned(v325);
													v327 = (fp as u64).wrapping_add(2816);
													v333 = v21.wrapping_add(((v25.wrapping_add(4u32.wrapping_mul(v271.wrapping_add(v302.wrapping_add(3u32)))) as u64)));
													v334 = (((v333 as u64)) as *const u32).read_unaligned();
													(((v327 as u64)) as *mut u32).write_unaligned(v334);
													v336 = ia60b42e86dae9950(cx, fp.wrapping_add(4608), v0[0], v0[1], a0, v309, v318, v327);
													v337 = (((v309 as u64)) as *const u32).read_unaligned();
													(((v315 as u64)) as *mut u32).write_unaligned(v337);
													v339 = (((v318 as u64)) as *const u32).read_unaligned();
													(((v324 as u64)) as *mut u32).write_unaligned(v339);
													v341 = (((v327 as u64)) as *const u32).read_unaligned();
													(((v333 as u64)) as *mut u32).write_unaligned(v341);
													if ((v336 != 4294967295u32)) {
														'b79: {
															if ((v336 == v308)) {
																v358 = v21.wrapping_add(((v25.wrapping_add(4u32.wrapping_mul(v261.wrapping_add(v308))) as u64)));
																v359 = (((v358 as u64)) as *const u32).read_unaligned();
																(((v358 as u64)) as *mut u32).write_unaligned(((v359 | 2u32)));
																break 'b79;
															} else {
																break 'b79;
															}
														}
														v368 = v21.wrapping_add(((v25.wrapping_add(4u32.wrapping_mul(v230.wrapping_add(v336))) as u64)));
														v369 = (((v368 as u64)) as *const u32).read_unaligned();
														if ((v369 == 4294967295u32)) {
															(((v368 as u64)) as *mut u32).write_unaligned(v299);
															(((v21.wrapping_add(((v25.wrapping_add(4u32.wrapping_mul(v243.wrapping_add(v336))) as u64))) as u64)) as *mut u32).write_unaligned(v299);
															v379 = v299.wrapping_add(1u32);
															v380 = v300.wrapping_add(1u32);
															(((v21.wrapping_add(((v25.wrapping_add(4u32.wrapping_mul(v253.wrapping_add(v300))) as u64))) as u64)) as *mut u32).write_unaligned(v336);
															v391 = v21.wrapping_add(((v25.wrapping_add(4u32.wrapping_mul(v261.wrapping_add(v336))) as u64)));
															v392 = (((v391 as u64)) as *const u32).read_unaligned();
															(((v391 as u64)) as *mut u32).write_unaligned(((v392 | 1u32)));
															v395 = 4u32.wrapping_mul(v298);
															(((v21.wrapping_add(((v25.wrapping_add(4u32.wrapping_mul(v271.wrapping_add(v395))) as u64))) as u64)) as *mut u32).write_unaligned(v336);
															(((v21.wrapping_add(((v25.wrapping_add(4u32.wrapping_mul(v271.wrapping_add(v395.wrapping_add(1u32)))) as u64))) as u64)) as *mut u32).write_unaligned(v336);
															(((v21.wrapping_add(((v25.wrapping_add(4u32.wrapping_mul(v271.wrapping_add(v395.wrapping_add(2u32)))) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
															(((v21.wrapping_add(((v25.wrapping_add(4u32.wrapping_mul(v271.wrapping_add(v395.wrapping_add(3u32)))) as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
															v423 = v298.wrapping_add(1u32);
															(v347, v348, v349) = (v423, v379, v380);
															break 'b82;
														} else {
															v430 = (((v21.wrapping_add(((v25.wrapping_add(4u32.wrapping_mul(v261.wrapping_add(v336))) as u64))) as u64)) as *const u32).read_unaligned();
															if ((((v430 & 1u32)) != 0u32)) {
																v434 = (((v368 as u64)) as *const u32).read_unaligned();
																v439 = v21.wrapping_add(((v25.wrapping_add(4u32.wrapping_mul(v243.wrapping_add(v308))) as u64)));
																v440 = (((v439 as u64)) as *const u32).read_unaligned();
																if ((v434 < v440)) {
																	v444 = (((v368 as u64)) as *const u32).read_unaligned();
																	(((v439 as u64)) as *mut u32).write_unaligned(v444);
																	(v347, v348, v349) = (v298, v299, v300);
																	break 'b82;
																} else {
																	(v347, v348, v349) = (v298, v299, v300);
																	break 'b82;
																}
															} else {
																(v347, v348, v349) = (v298, v299, v300);
																break 'b82;
															}
														}
													} else {
														if v126 {
															'b86: {
																v452 = v21.wrapping_add(((v25.wrapping_add(4u32.wrapping_mul(v243.wrapping_add(v308))) as u64)));
																v453 = (((v452 as u64)) as *const u32).read_unaligned();
																v459 = (((v21.wrapping_add(((v25.wrapping_add(4u32.wrapping_mul(v230.wrapping_add(v308))) as u64))) as u64)) as *const u32).read_unaligned();
																if ((v453 == v459)) {
																	(v468, v469) = (v300, 0u32);
																	'l85: loop {
																		'b101: {
																			v470 = v468.wrapping_sub(1u32);
																			v476 = (((v21.wrapping_add(((v25.wrapping_add(4u32.wrapping_mul(v253.wrapping_add(v470))) as u64))) as u64)) as *const u32).read_unaligned();
																			v481 = v21.wrapping_add(((v25.wrapping_add(4u32.wrapping_mul(v261.wrapping_add(v476))) as u64)));
																			v482 = (((v481 as u64)) as *const u32).read_unaligned();
																			(((v481 as u64)) as *mut u32).write_unaligned(((v482 & ((!1u32)))));
																			(((v21.wrapping_add(((v25.wrapping_add(4u32.wrapping_mul(v199.wrapping_add(v20.wrapping_mul(5u32)).wrapping_add(v476))) as u64))) as u64)) as *mut u32).write_unaligned(v308);
																			v494 = v469.wrapping_add(1u32);
																			if v126 {
																				if ((v476 != v308)) {
																					(v468, v469) = (v470, v494);
																					continue 'l85;
																				} else {
																					break 'b101;
																				}
																			} else {
																				break 'b101;
																			}
																		}
																		'b106: {
																			if ((v494 > 1u32)) {
																				break 'b106;
																			} else {
																				v518 = (((v21.wrapping_add(((v25.wrapping_add(4u32.wrapping_mul(v261.wrapping_add(v308))) as u64))) as u64)) as *const u32).read_unaligned();
																				if ((((v518 & 2u32)) != 0u32)) {
																					break 'b106;
																				} else {
																					v465 = v470;
																					break 'b86;
																				}
																			}
																		}
																		v507 = v21.wrapping_add(((v25.wrapping_add(4u32.wrapping_mul(v261.wrapping_add(v308))) as u64)));
																		v508 = (((v507 as u64)) as *const u32).read_unaligned();
																		(((v507 as u64)) as *mut u32).write_unaligned(((v508 | 4u32)));
																		v465 = v470;
																		break 'b86;
																	}
																} else {
																	v465 = v300;
																	break 'b86;
																}
															}
															if ((v301 > 0u32)) {
																v531 = (((v21.wrapping_add(((v25.wrapping_add(4u32.wrapping_mul(v271.wrapping_add(4u32.wrapping_mul(v301.wrapping_sub(1u32))))) as u64))) as u64)) as *const u32).read_unaligned();
																v532 = (((v452 as u64)) as *const u32).read_unaligned();
																v537 = v21.wrapping_add(((v25.wrapping_add(4u32.wrapping_mul(v243.wrapping_add(v531))) as u64)));
																v538 = (((v537 as u64)) as *const u32).read_unaligned();
																if ((v532 < v538)) {
																	v542 = (((v452 as u64)) as *const u32).read_unaligned();
																	(((v537 as u64)) as *mut u32).write_unaligned(v542);
																	(v347, v348, v349) = (v301, v299, v465);
																	break 'b82;
																} else {
																	(v347, v348, v349) = (v301, v299, v465);
																	break 'b82;
																}
															} else {
																(v347, v348, v349) = (v301, v299, v465);
																break 'b82;
															}
														} else {
															(v347, v348, v349) = (v298, v299, v300);
															break 'b82;
														}
													}
												}
												if v126 {
													if ((v347 > 0u32)) {
														(v298, v299, v300) = (v347, v348, v349);
														continue 'l72;
													} else {
														(v214, v215) = (v348, v349);
														break 'b55;
													}
												} else {
													(v214, v215) = (v348, v349);
													break 'b55;
												}
											}
										} else {
											(v214, v215) = (v250, v251);
											break 'b55;
										}
									} else {
										(v214, v215) = (v197, v198);
										break 'b55;
									}
								}
							}
						}
					}
					if v126 {
						v551 = v196.wrapping_add(1u32);
						if v126 {
							if ((v551 < v20)) {
								(v196, v197, v198) = (v551, v214, v215);
								continue 'l43;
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

/// `delta_wide_grid`, called.
pub(super) unsafe extern "C" fn i8c11cfb370a22b5b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(3) as u64);
	let mut v5: R<2>;
	let mut v15: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v23: u64;
	let mut v27: u64;
	let mut v30: u32;
	let mut v31: u32;
	let mut v49: u32;
	let mut v39: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: bool;
	let mut v64: u32;
	'b4: {
		v5 = k;
		v15 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a1 as u64)) as *const u32).read_unaligned();
		v18 = (137u32 & ((!15u32)));
		v19 = v18.wrapping_add(192u32);
		v23 = a0.wrapping_add((((v15.wrapping_mul(v19) as u64)).wrapping_mul(4u64)));
		v27 = v23.wrapping_add((((v16.wrapping_mul(36u32) as u64)).wrapping_mul(4u64)));
		if ((0u32 < v15)) {
			(v30, v31) = (0u32, 0u32);
			'l3: loop {
				(((v27.wrapping_add((((3u32.wrapping_add(v30) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v31);
				v39 = v30.wrapping_mul(v19).wrapping_add(v18).wrapping_add(64u32);
				v45 = (((a0.wrapping_add((((v39.wrapping_add(3u32.wrapping_mul(v16)) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v46 = v31.wrapping_add(v45);
				v47 = any(&v5);
				if v47 {
					v64 = v30.wrapping_add(1u32);
					if v47 {
						if ((v64 < v15)) {
							(v30, v31) = (v64, v46);
							continue 'l3;
						} else {
							v49 = v46;
							break 'b4;
						}
					} else {
						v49 = v46;
						break 'b4;
					}
				} else {
					v49 = v46;
					break 'b4;
				}
			}
		} else {
			v49 = 0u32;
			break 'b4;
		}
	}
	(((v27.wrapping_add((((3u32.wrapping_add(v15) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v49);
	(((v27.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(v49);
	(((v27.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(1u32);
	(((v27.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(1u32);
	return ;
}

/// `clif_t_ld`, called.
pub(super) unsafe extern "C" fn i8c21009365bc61f4(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u32) -> R<4> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v12: R<4>;
	let mut v19: R<4>;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: R<4>;
	'b3: {
		v2 = k;
		v9 = (a1 as u64);
		v12 = { let c0: R<4> = add64(splat64(v9 as u64), cat_w(a2, R([vdupq_n_u32(0); 2]))); ib168f9092264cb6a(cx, fp.wrapping_add(2048), v2[0], v2[1], a0, c0[0], c0[1], c0[2], c0[3], a3) };
		if ((a3 >= 8u32)) {
			v19 = v12;
			break 'b3;
		} else {
			'b6: {
				v16 = 8u32.wrapping_mul(a3);
				if ((v16 >= 64u32)) {
					v21 = (!0u64);
					v27 = v21;
					break 'b6;
				} else {
					v25 = 1u64.wrapping_shl(((v16 as u64)) as u32).wrapping_sub(1u64);
					v27 = v25;
					break 'b6;
				}
			}
			v28 = and_r(v12, splat64(v27 as u64));
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `square_map_inner`, called.
pub(super) unsafe extern "C" fn i8c282a1c4391061e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	id61a63ee2e419770(cx, fp.wrapping_add(21504), v10[0], v10[1]);
	v52 = (fp as u64).wrapping_add(38400);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = i21caf6f2fed31640(cx, fp.wrapping_add(21504), v10[0], v10[1], a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = i7ae4700ab417ae6a(cx, fp.wrapping_add(21504), v10[0], v10[1], v55);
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
				v100 = ifb64803d849ff25c(cx, fp.wrapping_add(21504), v95[0], v95[1], v49, v99);
				v102 = (((v63.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v103 = ifb64803d849ff25c(cx, fp.wrapping_add(21504), v95[0], v95[1], v49, v102);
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

/// `clif_f16_side`, called.
pub(super) unsafe extern "C" fn i8c38b7c18ccaee06(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32, a4_0: uint32x4_t, a4_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a4 = R([a4_0, a4_1]);
	let mut v5: R<2>;
	let mut v23: u32;
	let mut v29: u32;
	let mut v35: u32;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v47: u32;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v81: R<4>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v87: R<4>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v94: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v138: R<4>;
	let mut v140: R<4>;
	let mut v142: R<4>;
	let mut v146: R<4>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v158: R<4>;
	let mut v159: R<4>;
	let mut v162: R<2>;
	let mut v99: u32;
	let mut v103: u32;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<4>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<4>;
	let mut v165: R<2>;
	let mut v168: u64;
	let mut v175: u64;
	let mut v173: u64;
	'b3: {
		v5 = k;
		v23 = 4u32.wrapping_mul(a3);
		v29 = (((a1.wrapping_add((((44u32.wrapping_add(v23).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v35 = (((a1.wrapping_add((((60u32.wrapping_add(v23).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v37 = mul_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))), splat(4u32 as u32));
		v38 = i8c21009365bc61f4(cx, fp.wrapping_add(9216), v5[0], v5[1], a0, v35, v37[0], v37[1], 4u32);
		v39 = lo::<2, 4>(v38);
		v41 = { let c0: R<2> = add_r(v37, splat(4u32 as u32)); i8c21009365bc61f4(cx, fp.wrapping_add(9216), v5[0], v5[1], a0, v35, c0[0], c0[1], 4u32) };
		v42 = lo::<2, 4>(v41);
		v47 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v50 = sub_r(splat(v47.wrapping_add(255u32).wrapping_shr(8u32 as u32) as u32), v37);
		v52 = clt_r(splat(4u32 as u32), v50);
		v53 = bic_r(v5, v52);
		v54 = bsl_r(v53, v50, splat(4u32 as u32));
		v56 = and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(3u32 as u32));
		v58 = ceq_r(v56, splat(0u32 as u32));
		v59 = bic_r(v5, v58);
		v60 = any(&v59);
		if v60 {
			v64 = add_r(v39, mul_r(splat(2u32 as u32), sub_r(v56, splat(1u32 as u32))));
			v66 = clt_r(v64, v42);
			v67 = bic_r(v59, v66);
			v69 = { let c0: R<2> = bsl_r(v67, v42, v64); i8c21009365bc61f4(cx, fp.wrapping_add(9216), v59[0], v59[1], a0, v29, c0[0], c0[1], 2u32) };
			v71 = bsl_r(v59, (lo::<2, 4>(v69)), splat(0u32 as u32));
			v74 = v71;
			break 'b3;
		} else {
			v74 = splat(0u32 as u32);
			break 'b3;
		}
	}
	v76 = add_r(v39, mul_r(splat(2u32 as u32), v56));
	v78 = clt_r(v76, v42);
	v79 = bic_r(v5, v78);
	v81 = { let c0: R<2> = bsl_r(v79, v42, v76); i8c21009365bc61f4(cx, fp.wrapping_add(9216), v5[0], v5[1], a0, v29, c0[0], c0[1], 2u32) };
	v82 = lo::<2, 4>(v81);
	v84 = add_r(v39, mul_r(splat(2u32 as u32), v54));
	v87 = mul64(cat_w(and_r(a4, splat(255u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(72340172838076673u64 as u64));
	(v89, v90, v91) = (v5, v74, v74);
	'l4: loop {
		'b9: {
			v92 = any(&v89);
			if v92 {
				v124 = clt_r(v90, v82);
				v125 = and_r(v89, v124);
				v126 = any(&v125);
				if v126 {
					v129 = add_r(v84, v90);
					v131 = clt_r(v129, v42);
					v132 = bic_r(v125, v131);
					v134 = { let c0: R<2> = bsl_r(v132, v42, v129); i8c21009365bc61f4(cx, fp.wrapping_add(9216), v125[0], v125[1], a0, v29, c0[0], c0[1], 8u32) };
					v135 = orr_r(v134, splat64(9259542123273814144u64 as u64));
					v138 = sub64(v135, and_r(v87, splat64(((!9259542123273814144u64)) as u64)));
					v140 = and_r(mvn_r(v134), v87);
					v142 = mvn_r(eor_r(v134, v87));
					v146 = and_r(splat64(9259542123273814144u64 as u64), orr_r(v140, and_r(v142, mvn_r(v138))));
					v147 = sub_r(v82, v90);
					v149 = cge_r(v147, splat(8u32 as u32));
					v150 = bic_r(v125, v149);
					v158 = bsl_w(v150, and_r(v146, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(8u32 as u32), v147), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64))), v146);
					v159 = { let w0 = l64(v158); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
					v162 = bsl_r(v125, add_r(v91, (lo::<2, 4>(v159))), v91);
					if v126 {
						v165 = add_r(v90, splat(8u32 as u32));
						(v89, v90, v91) = (v125, v165, v162);
						continue 'l4;
					} else {
						v94 = v162;
						break 'b9;
					}
				} else {
					v94 = v91;
					break 'b9;
				}
			} else {
				v94 = v91;
				break 'b9;
			}
		}
		'b14: {
			v99 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = (v99.wrapping_shr(((v23.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
			v106 = add_r(v39, mul_r(splat(2u32 as u32), sub_r(v54, splat(1u32 as u32))));
			v108 = clt_r(v106, v42);
			v109 = bic_r(v5, v108);
			v111 = { let c0: R<2> = bsl_r(v109, v42, v106); i8c21009365bc61f4(cx, fp.wrapping_add(9216), v5[0], v5[1], a0, v29, c0[0], c0[1], 2u32) };
			v113 = add_r(v84, (lo::<2, 4>(v111)));
			v115 = add_r(v113, mul_r(v94, splat(v103 as u32)));
			v117 = clt_r(v115, v42);
			v118 = bic_r(v5, v117);
			v120 = { let c0: R<2> = bsl_r(v118, v42, v115); i8c21009365bc61f4(cx, fp.wrapping_add(9216), v5[0], v5[1], a0, v29, c0[0], c0[1], 8u32) };
			if ((v103 >= 8u32)) {
				v168 = (!0u64);
				v175 = v168;
				break 'b14;
			} else {
				v173 = 1u64.wrapping_shl(((v103.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
				v175 = v173;
				break 'b14;
			}
		}
		return and_r(v120, splat64(v175 as u64));
	}
}

/// `atoms_append`, called.
pub(super) unsafe extern "C" fn i8c48631870819730(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64) -> u32 {
	let k = R([k_0, k_1]);
	let mut v3: R<2>;
	let mut v23: u64;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u64;
	let mut v31: u32;
	let mut v34: u64;
	let mut v35: u32;
	let mut v39: u32;
	let mut v40: u32;
	let mut v43: u64;
	let mut v44: u32;
	let mut v48: u32;
	let mut v88: u32;
	let mut v52: u32;
	let mut v56: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v74: i32;
	let mut v77: i32;
	let mut v81: u32;
	let mut v82: u64;
	let mut v84: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v132: bool;
	let mut v135: bool;
	let mut v90: u32;
	let mut v91: u32;
	let mut v94: u32;
	let mut v95: u32;
	let mut v97: i32;
	let mut v100: i32;
	let mut v103: u32;
	let mut v104: u32;
	let mut v107: u64;
	let mut v108: u64;
	let mut v110: u32;
	let mut v112: i32;
	let mut v115: i32;
	let mut v139: u32;
	let mut v140: u32;
	let mut v151: u32;
	let mut v141: u32;
	let mut v143: u64;
	let mut v144: u32;
	let mut v149: bool;
	let mut v152: bool;
	let mut v156: u32;
	let mut v164: u32;
	let mut v165: bool;
	let mut v168: bool;
	let mut v171: bool;
	'b3: {
		v3 = k;
		v23 = (((a0 as u64)) as *const u64).read_unaligned();
		v25 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v30 = v23.wrapping_add(((v25.wrapping_add(32u32) as u64)));
		v31 = (((v30 as u64)) as *const u32).read_unaligned();
		v34 = v23.wrapping_add(((v25.wrapping_add(40u32) as u64)));
		v35 = (((v34 as u64)) as *const u32).read_unaligned();
		v39 = (((v23.wrapping_add(((v25.wrapping_add(48u32) as u64))) as u64)) as *const u32).read_unaligned();
		v40 = i88e7db76dd980587(cx, fp.wrapping_add(5120), v3[0], v3[1], a1);
		v43 = v23.wrapping_add(((v25.wrapping_add(56u32) as u64)));
		v44 = (((v43 as u64)) as *const u32).read_unaligned();
		v48 = (((v23.wrapping_add(((v25.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v31 >= v48)) {
			v88 = 4294967295u32;
			break 'b3;
		} else {
			v52 = v35.wrapping_add(v40);
			v56 = (((v23.wrapping_add(((v25.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((v52 > v56)) {
				v88 = 4294967295u32;
				break 'b3;
			} else {
				if ((v44 >= v39.wrapping_add(1u32).checked_div(4u32).unwrap_or(0).wrapping_mul(3u32))) {
					v88 = 4294967295u32;
					break 'b3;
				} else {
					'b10: {
						v69 = (((v23.wrapping_add(((v25.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
						v70 = v69.wrapping_add(v31);
						v71 = v25.wrapping_add(88u32);
						v74 = (((v71 & ((!0u32)))) as i32);
						v77 = (((v23.wrapping_add(((v71 as u64))) as u64)) as *const i32).read_unaligned();
						v81 = ((v74.wrapping_add(v77.wrapping_mul((1i64 as i32))) as u32)).wrapping_add(v35);
						v82 = (fp as u64).wrapping_add(3328);
						(((v82 as u64)) as *mut u32).write_unaligned(v27);
						v84 = (fp as u64).wrapping_add(3584);
						v85 = i455729f3d00e821b(cx, fp.wrapping_add(5120), v3[0], v3[1], a1, v82, v84);
						v86 = (v85 != 0u32);
						if v86 {
							v132 = (v85 != 4294967295u32);
							v135 = v132;
							break 'b10;
						} else {
							v135 = v86;
							break 'b10;
						}
					}
					'b14: {
						if v135 {
							(v90, v91) = (v85, v81);
							'l13: loop {
								'b18: {
									if ((0u32 < v90)) {
										(v139, v140) = (v91, 0u32);
										'l17: loop {
											v141 = v139.wrapping_add(1u32);
											v143 = v23.wrapping_add(((v139 as u64)));
											v144 = (((v84 as u64)) as *const u32).read_unaligned();
											(((v143 as u64)) as *mut u8).write_unaligned(((v144.wrapping_shr(8u32.wrapping_mul(v140) as u32) as u8)));
											v149 = any(&v3);
											if v149 {
												v156 = v140.wrapping_add(1u32);
												if v149 {
													if ((v156 < v90)) {
														(v139, v140) = (v141, v156);
														continue 'l17;
													} else {
														v151 = v141;
														break 'b18;
													}
												} else {
													v151 = v141;
													break 'b18;
												}
											} else {
												v151 = v141;
												break 'b18;
											}
										}
									} else {
										v151 = v91;
										break 'b18;
									}
								}
								v152 = any(&v3);
								if v152 {
									'b29: {
										v164 = i455729f3d00e821b(cx, fp.wrapping_add(5120), v3[0], v3[1], a1, v82, v84);
										v165 = (v164 != 0u32);
										if v165 {
											v168 = (v164 != 4294967295u32);
											v171 = v168;
											break 'b29;
										} else {
											v171 = v165;
											break 'b29;
										}
									}
									if v171 {
										(v90, v91) = (v164, v151);
										continue 'l13;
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
					}
					v94 = v25.wrapping_add(64u32);
					v95 = (!7u32);
					v97 = (((v94 & v95)) as i32);
					v100 = (((v23.wrapping_add(((v94 as u64))) as u64)) as *const i32).read_unaligned();
					v103 = (v97.wrapping_add(v100.wrapping_mul((8i64 as i32))) as u32);
					v104 = 8u32.wrapping_mul(v31);
					v107 = v23.wrapping_add(((v103.wrapping_add(v104) as u64)));
					v108 = (v52 as u64);
					(((v107 as u64)) as *mut u64).write_unaligned(v108);
					v110 = v25.wrapping_add(72u32);
					v112 = (((v110 & v95)) as i32);
					v115 = (((v23.wrapping_add(((v110 as u64))) as u64)) as *const i32).read_unaligned();
					(((v23.wrapping_add((((((v112.wrapping_add(v115.wrapping_mul((8i64 as i32))) as u32)).wrapping_add(v104)) as u64))) as u64)) as *mut u64).write_unaligned(a2);
					(((v43 as u64)) as *mut u64).write_unaligned(((v44.wrapping_add(1u32) as u64)));
					ide66375f73fed603(cx, fp.wrapping_add(5120), v3[0], v3[1], a0, v70, a2);
					(((v34 as u64)) as *mut u64).write_unaligned(v108);
					(((v30 as u64)) as *mut u64).write_unaligned(((v31.wrapping_add(1u32) as u64)));
					v88 = v70;
					break 'b3;
				}
			}
		}
	}
	return v88;
}

/// `wv_flips`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i8c790efdd31736b8(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: i32) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v1: R<2>;
	let mut v21: R<4>;
	let mut v25: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v56: u32;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	'b5: {
		v1 = k;
		v21 = lda_u64(add64(a0, splat64(176u64 as u64)), v1);
		v25 = lda_u32_o(add64(v21, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
		v30 = ceq_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v25.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
		v31 = and_r(v1, v30);
		v32 = bic_r(v1, v31);
		v33 = any(&v32);
		if v33 {
			'b6: {
				v35 = add64(a0, splat64(184u64 as u64));
				v36 = lda_u64(v35, v32);
				v37 = (a4 > (0i64 as i32));
				if v37 {
					v44 = 3u32;
					break 'b6;
				} else {
					v44 = 2u32;
					break 'b6;
				}
			}
			'b9: {
				v45 = mul_r(splat(8u32 as u32), a2);
				v51 = lda_u32_o(add64(v36, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v45, splat(v44 as u32)))), R([vdupq_n_u32(0); 2]))), v32);
				v52 = lda_u64(v35, v32);
				if v37 {
					v56 = 2u32;
					break 'b9;
				} else {
					v56 = 3u32;
					break 'b9;
				}
			}
			'b12: {
				v62 = lda_u32_o(add64(v52, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v45, splat(v56 as u32)))), R([vdupq_n_u32(0); 2]))), v32);
				v63 = id195c01f913358ef(cx, fp.wrapping_add(11264), v32[0], v32[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v51[0], v51[1], a3[0], a3[1], v62[0], v62[1]);
				v64 = ceq_r(v63, splat(4294967295u32 as u32));
				v65 = v64;
				v66 = and_r(v32, v65);
				v67 = any(&v66);
				if v67 {
					v69 = id195c01f913358ef(cx, fp.wrapping_add(11264), v66[0], v66[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v51[0], v51[1], a3[0], a3[1], v51[0], v51[1]);
					v71 = bsl_r(v66, ceq_r(v69, a3), v64);
					v74 = v71;
					break 'b12;
				} else {
					v74 = v64;
					break 'b12;
				}
			}
			v75 = bsl_r(v32, v74, splat(if true { u32::MAX } else { 0 }));
			v40 = v75;
			break 'b5;
		} else {
			v40 = splat(if true { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v40;
}

/// `phase_encplan`, called.
pub(super) unsafe extern "C" fn i8caa7d8990eae91b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64) {
	let k = R([k_0, k_1]);
	let mut v9: R<2>;
	let mut v18: R<2>;
	let mut v36: u32;
	let mut v45: i64;
	let mut v49: u64;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u32;
	let mut v55: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v73: bool;
	let mut v75: u32;
	let mut v85: u32;
	let mut v78: u64;
	let mut v79: u32;
	let mut v86: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v93: u32;
	let mut v99: bool;
	let mut v117: u32;
	let mut v120: i64;
	let mut v123: i32;
	let mut v127: u32;
	let mut v130: u32;
	let mut v131: u32;
	let mut v133: i64;
	let mut v136: i32;
	let mut v140: u32;
	let mut v141: u32;
	let mut v143: i64;
	let mut v146: i32;
	let mut v150: u32;
	let mut v101: u32;
	let mut v153: u32;
	let mut v154: R<2>;
	let mut v240: R<2>;
	let mut v241: u32;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<4>;
	let mut v245: R<4>;
	let mut v250: R<2>;
	let mut v157: u32;
	let mut v160: i64;
	let mut v163: i32;
	let mut v167: u32;
	let mut v247: u32;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v109: u32;
	let mut v172: u32;
	let mut v173: R<2>;
	let mut v211: R<2>;
	let mut v263: u32;
	let mut v264: u64;
	let mut v265: u64;
	let mut v267: u64;
	let mut v268: u32;
	let mut v269: u64;
	let mut v270: u32;
	let mut v276: u32;
	let mut v277: u64;
	let mut v279: u64;
	let mut v281: u32;
	let mut v283: u32;
	let mut v284: u32;
	let mut v294: u32;
	let mut v295: u64;
	let mut v297: u64;
	let mut v301: u32;
	let mut v302: R<2>;
	let mut v303: u32;
	let mut v304: u32;
	let mut v305: bool;
	let mut v307: bool;
	let mut v175: u32;
	let mut v176: u64;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: u32;
	let mut v187: u32;
	let mut v188: u64;
	let mut v190: u64;
	let mut v192: u64;
	let mut v194: u64;
	let mut v196: u64;
	let mut v198: u64;
	let mut v200: u64;
	let mut v202: u64;
	let mut v204: u64;
	let mut v206: u64;
	let mut v208: bool;
	let mut v212: R<2>;
	let mut v213: bool;
	let mut v311: u32;
	let mut v322: u64;
	let mut v323: u64;
	let mut v325: u64;
	let mut v326: u32;
	let mut v327: u64;
	let mut v328: u32;
	let mut v334: u32;
	let mut v335: u64;
	let mut v337: u64;
	let mut v339: u64;
	let mut v341: u64;
	let mut v343: u64;
	let mut v345: u64;
	let mut v347: u64;
	let mut v349: u64;
	let mut v351: u64;
	let mut v353: u64;
	let mut v356: u64;
	let mut v358: u64;
	let mut v361: u32;
	let mut v362: u32;
	let mut v368: u32;
	let mut v369: u64;
	let mut v371: u64;
	let mut v374: i64;
	let mut v376: i64;
	let mut v377: R<4>;
	let mut v378: R<4>;
	let mut v379: u32;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<4>;
	let mut v259: R<4>;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v232: u32;
	let mut v384: bool;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v260: R<2>;
	let mut v261: bool;
	let mut v725: R<2>;
	let mut v726: u32;
	let mut v727: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v315: u32;
	let mut v387: R<4>;
	let mut v391: bool;
	let mut v430: bool;
	let mut v715: u32;
	let mut v729: u32;
	let mut v730: u32;
	let mut v731: u64;
	let mut v733: u64;
	let mut v734: u32;
	let mut v735: u32;
	let mut v738: u32;
	let mut v739: u64;
	let mut v741: u64;
	let mut v743: u64;
	let mut v745: u64;
	let mut v747: u64;
	let mut v749: u64;
	let mut v751: u64;
	let mut v753: u64;
	let mut v755: u64;
	let mut v757: u64;
	let mut v759: bool;
	let mut v224: u32;
	let mut v316: bool;
	let mut v395: u32;
	let mut v396: u32;
	let mut v402: u32;
	let mut v403: u64;
	let mut v405: u64;
	let mut v407: u64;
	let mut v409: u64;
	let mut v411: u64;
	let mut v413: u64;
	let mut v415: u64;
	let mut v417: u64;
	let mut v419: u64;
	let mut v421: u32;
	let mut v686: u32;
	let mut v687: u32;
	let mut v688: R<2>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v694: bool;
	let mut v766: R<2>;
	let mut v770: R<2>;
	let mut v768: bool;
	let mut v319: R<2>;
	let mut v440: u64;
	let mut v433: u64;
	let mut v434: u64;
	let mut v435: u64;
	let mut v436: u64;
	let mut v438: u64;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: bool;
	let mut v771: R<2>;
	let mut v772: bool;
	let mut v774: u32;
	let mut v776: u32;
	let mut v789: u64;
	let mut v791: bool;
	let mut v441: u64;
	let mut v442: bool;
	let mut v703: u32;
	let mut v704: u32;
	let mut v705: R<2>;
	let mut v707: R<2>;
	let mut v710: R<2>;
	let mut v830: u32;
	let mut v795: R<2>;
	let mut v444: bool;
	let mut v445: R<2>;
	let mut v448: R<2>;
	let mut v711: R<2>;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v798: u32;
	let mut v800: u32;
	let mut v802: u64;
	let mut v803: u32;
	let mut v804: u64;
	let mut v805: u32;
	let mut v821: u64;
	let mut v823: bool;
	let mut v827: R<2>;
	let mut v450: R<2>;
	let mut v451: u32;
	let mut v452: R<4>;
	let mut v453: R<2>;
	let mut v456: R<2>;
	let mut v454: bool;
	let mut v457: R<2>;
	let mut v458: bool;
	let mut v463: R<2>;
	let mut v466: R<2>;
	let mut v570: u32;
	let mut v571: u32;
	let mut v581: u32;
	let mut v582: bool;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v590: R<2>;
	let mut v591: R<2>;
	let mut v592: bool;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: bool;
	let mut v596: R<2>;
	let mut v597: R<2>;
	let mut v598: R<2>;
	let mut v599: R<2>;
	let mut v601: u32;
	let mut v603: u32;
	let mut v604: u64;
	let mut v606: u32;
	let mut v607: u32;
	let mut v623: u64;
	let mut v626: u64;
	let mut v627: R<2>;
	let mut v628: bool;
	let mut v472: R<2>;
	let mut v475: R<2>;
	let mut v631: u32;
	let mut v633: u32;
	let mut v634: u32;
	let mut v650: u64;
	let mut v652: R<4>;
	let mut v655: R<4>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: bool;
	let mut v658: bool;
	let mut v659: u64;
	let mut v660: u64;
	let mut v484: bool;
	let mut v487: R<4>;
	let mut v488: R<2>;
	let mut v666: u32;
	let mut v667: R<2>;
	let mut v669: u32;
	let mut v670: R<2>;
	let mut v671: R<2>;
	let mut v674: u32;
	let mut v675: R<2>;
	let mut v494: u32;
	let mut v489: R<2>;
	let mut v490: bool;
	let mut v561: u32;
	let mut v500: u32;
	let mut v529: u64;
	let mut v504: u32;
	let mut v505: u64;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v533: R<4>;
	let mut v534: R<2>;
	let mut v507: u32;
	let mut v508: u32;
	let mut v514: u32;
	let mut v515: u64;
	let mut v523: u64;
	let mut v526: u32;
	let mut v549: u64;
	let mut v542: u64;
	let mut v543: u64;
	let mut v544: u64;
	let mut v545: u64;
	let mut v547: u64;
	let mut v551: u64;
	let mut v553: u32;
	'b4: {
		v9 = k;
		v18 = R([vdupq_n_u32(0); 2]);
		v36 = 0u32;
		v45 = 0i64;
		v49 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v50 = a0.wrapping_add(248u64);
		v51 = (((v50 as u64)) as *const u64).read_unaligned();
		v53 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
		v55 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v57 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		v59 = (((a0.wrapping_add(316u64) as u64)) as *const u32).read_unaligned();
		v61 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		v63 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v65 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		(((v51.wrapping_add(((v53 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((v51.wrapping_add(((v53.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		v73 = (0u32 < v55);
		if v73 {
			v75 = 0u32;
			'l3: loop {
				v85 = 0u32;
				'l5: loop {
					'b16: {
						v86 = (fp as u64).wrapping_add(12800);
						i19111c1204846a3b(cx, fp.wrapping_add(44032), v9[0], v9[1], v50, v75, v85);
						v88 = (fp as u64).wrapping_add(49152);
						core::ptr::copy((v88 as u64) as *const u8, (v86 as u64) as *mut u8, 32);
						v90 = (fp as u64).wrapping_add(44032);
						core::ptr::copy((v50 as u64) as *const u8, (v90 as u64) as *mut u8, 104);
						v92 = (fp as u64).wrapping_add(44080);
						v93 = (((v92 as u64)) as *const u32).read_unaligned();
						i5f6dd483378ef552(cx, fp.wrapping_add(44032), v9[0], v9[1], a0, v86, v93.wrapping_add(2u32.wrapping_mul(v75).wrapping_add(v85).wrapping_mul(128u32)));
						v99 = any(&v9);
						if v99 {
							v101 = v85.wrapping_add(1u32);
							if v99 {
								if ((v101 < 2u32)) {
									v85 = v101;
									continue 'l5;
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
					if v99 {
						v109 = v75.wrapping_add(1u32);
						if v99 {
							if ((v109 < v55)) {
								v75 = v109;
								continue 'l3;
							} else {
								break 'b4;
							}
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				}
			}
		} else {
			break 'b4;
		}
	}
	v78 = (((a1.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
	v79 = (v78 as u32);
	if ((v57 == 2u32)) {
		v117 = v79.wrapping_add(8u32);
		v120 = (((v117 & ((!3u32)))) as i64);
		v123 = (((a1.wrapping_add(((v117 as u64))) as u64)) as *const i32).read_unaligned();
		v127 = (v120.wrapping_add((((v123 as i64)).wrapping_mul((4i64 as i64)))) as u32);
		if ((0u32 < v59)) {
			(v153, v154) = (0u32, v18);
			'l17: loop {
				'b33: {
					v157 = v127.wrapping_add(v153.wrapping_mul(24u32)).wrapping_add(16u32);
					v160 = (((v157 & ((!7u32)))) as i64);
					v163 = (((a1.wrapping_add(((v157 as u64))) as u64)) as *const i32).read_unaligned();
					v167 = (v160.wrapping_add((((v163 as i64)).wrapping_mul((8i64 as i64)))) as u32);
					if ((0u32 < v61)) {
						(v172, v173) = (0u32, v154);
						'l32: loop {
							'b52: {
								v175 = v167.wrapping_add(v172.wrapping_mul(64u32));
								v176 = (fp as u64).wrapping_add(44032);
								core::ptr::copy((v50 as u64) as *const u8, (v176 as u64) as *mut u8, 104);
								v178 = (fp as u64).wrapping_add(44072);
								v179 = (((v178 as u64)) as *const u32).read_unaligned();
								v180 = (fp as u64).wrapping_add(44128);
								v181 = (((v180 as u64)) as *const u32).read_unaligned();
								v187 = v179.wrapping_add(v153.wrapping_mul(v181).wrapping_add(v172).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v188 = (fp as u64).wrapping_add(46592);
								id0776b9de6be61e1(cx, fp.wrapping_add(51712), v9[0], v9[1], v51, v187);
								v190 = (fp as u64).wrapping_add(55296);
								core::ptr::copy((v190 as u64) as *const u8, (v188 as u64) as *mut u8, 88);
								v192 = (fp as u64).wrapping_add(51712);
								core::ptr::copy((v188 as u64) as *const u8, (v192 as u64) as *mut u8, 88);
								v194 = (fp as u64).wrapping_add(54528);
								ic8b91a903ad4c6f3(cx, fp.wrapping_add(66560), v9[0], v9[1], v192, 4294967295u32, v194);
								v196 = (fp as u64).wrapping_add(62464);
								if814e95385c55f29(cx, fp.wrapping_add(66560), v9[0], v9[1], v194);
								v198 = (fp as u64).wrapping_add(79360);
								core::ptr::copy((v198 as u64) as *const u8, (v196 as u64) as *mut u8, 64);
								v200 = (fp as u64).wrapping_add(64512);
								core::ptr::copy((v196 as u64) as *const u8, (v200 as u64) as *mut u8, 64);
								v202 = (fp as u64).wrapping_add(44544);
								core::ptr::copy((v200 as u64) as *const u8, (v202 as u64) as *mut u8, 64);
								v204 = (fp as u64).wrapping_add(49664);
								core::ptr::copy((v202 as u64) as *const u8, (v204 as u64) as *mut u8, 64);
								v206 = (fp as u64).wrapping_add(13568);
								core::ptr::copy((v204 as u64) as *const u8, (v206 as u64) as *mut u8, 64);
								v208 = ib1e5d4df37639432(cx, fp.wrapping_add(44032), v9[0], v9[1], a1, v50, v175, v206, 0u32, v153, 0u32, v172, a2);
								if ((!v208)) {
									v217 = orr_r(v173, v9);
									v220 = v217;
									break 'b52;
								} else {
									v220 = v173;
									break 'b52;
								}
							}
							v221 = bic_r(v9, v220);
							v222 = any(&v221);
							if v222 {
								v224 = v172.wrapping_add(1u32);
								if v222 {
									if ((v224 < v61)) {
										(v172, v173) = (v224, v220);
										continue 'l32;
									} else {
										v211 = v220;
										break 'b33;
									}
								} else {
									v211 = v220;
									break 'b33;
								}
							} else {
								v211 = v220;
								break 'b33;
							}
						}
					} else {
						v211 = v154;
						break 'b33;
					}
				}
				v212 = bic_r(v9, v211);
				v213 = any(&v212);
				if v213 {
					v232 = v153.wrapping_add(1u32);
					if v213 {
						if ((v232 < v59)) {
							(v153, v154) = (v232, v211);
							continue 'l17;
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
		'b19: {
			v130 = v79.wrapping_add(32u32);
			v131 = (!7u32);
			v133 = (((v130 & v131)) as i64);
			v136 = (((a1.wrapping_add(((v130 as u64))) as u64)) as *const i32).read_unaligned();
			v140 = (v133.wrapping_add((((v136 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			v141 = v79.wrapping_add(40u32);
			v143 = (((v141 & v131)) as i64);
			v146 = (((a1.wrapping_add(((v141 as u64))) as u64)) as *const i32).read_unaligned();
			v150 = (v143.wrapping_add((((v146 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			if ((0u32 < v59)) {
				(v240, v241, v242, v243, v244, v245) = (v9, 0u32, splat(v36 as u32), v18, splat64(v45 as u64), splat64(v45 as u64));
				'l18: loop {
					'b49: {
						v247 = v140.wrapping_add(v241.wrapping_mul(136u32));
						if ((v57 == 3u32)) {
							'b46: {
								v263 = v55.wrapping_add(v241);
								v264 = (fp as u64).wrapping_add(13824);
								v265 = (fp as u64).wrapping_add(44032);
								if any(&v240) { core::ptr::copy((v50 as u64) as *const u8, (v265 as u64) as *mut u8, 104); }
								v267 = (fp as u64).wrapping_add(44072);
								v268 = (((base_on(&v240, (v267 as u64)) as u64)) as *const u32).read_unaligned();
								v269 = (fp as u64).wrapping_add(44128);
								v270 = (((base_on(&v240, (v269 as u64)) as u64)) as *const u32).read_unaligned();
								v276 = v268.wrapping_add(v241.wrapping_mul(v270).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v277 = (fp as u64).wrapping_add(17920);
								id0776b9de6be61e1(cx, fp.wrapping_add(44032), v240[0], v240[1], v51, v276);
								v279 = (fp as u64).wrapping_add(47616);
								if any(&v240) { core::ptr::copy((v279 as u64) as *const u8, (v277 as u64) as *mut u8, 88); }
								v281 = v59.wrapping_add(v263);
								if any(&v240) { core::ptr::copy((v50 as u64) as *const u8, (v265 as u64) as *mut u8, 104); }
								v283 = (((base_on(&v240, (v267 as u64)) as u64)) as *const u32).read_unaligned();
								v284 = (((base_on(&v240, (v269 as u64)) as u64)) as *const u32).read_unaligned();
								v294 = (((base_on(&v240, (v51.wrapping_add(((v283.wrapping_add(v281.wrapping_mul(v284).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)).wrapping_add(56u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v295 = (fp as u64).wrapping_add(15872);
								i0d6cc5f504b0298e(cx, fp.wrapping_add(44032), v240[0], v240[1], v277, v294);
								v297 = (fp as u64).wrapping_add(59392);
								if any(&v240) { core::ptr::copy((v297 as u64) as *const u8, (v295 as u64) as *mut u8, 64); }
								if any(&v240) { core::ptr::copy((v295 as u64) as *const u8, (v264 as u64) as *mut u8, 64); }
								v301 = (((base_on(&v240, (v295.wrapping_add(0u64) as u64)) as u64)) as *const u32).read_unaligned();
								v302 = bsl_r(v240, splat(v301 as u32), v242);
								v303 = v247.wrapping_add(8u32);
								v304 = v301;
								v305 = (v304 == 5u32);
								if v305 {
									v311 = 2u32;
									break 'b46;
								} else {
									v311 = 0u32;
									break 'b46;
								}
							}
							'b67: {
								if v305 {
									v315 = v263;
									break 'b67;
								} else {
									v315 = 0u32;
									break 'b67;
								}
							}
							v316 = ib1e5d4df37639432(cx, fp.wrapping_add(44032), v240[0], v240[1], a1, v50, v303, v264, v311, v241, v315, 0u32, a2);
							if ((!v316)) {
								v319 = orr_r(v243, v240);
								(v256, v257, v258, v259) = (v319, v302, v244, v245);
								break 'b49;
							} else {
								(v256, v257, v258, v259) = (v243, v302, v244, v245);
								break 'b49;
							}
						} else {
							v307 = any(&v240);
							if v307 {
								'b59: {
									v322 = (fp as u64).wrapping_add(13568);
									v323 = (fp as u64).wrapping_add(44032);
									core::ptr::copy((v50 as u64) as *const u8, (v323 as u64) as *mut u8, 104);
									v325 = (fp as u64).wrapping_add(44072);
									v326 = (((v325 as u64)) as *const u32).read_unaligned();
									v327 = (fp as u64).wrapping_add(44128);
									v328 = (((v327 as u64)) as *const u32).read_unaligned();
									v334 = v326.wrapping_add(v241.wrapping_mul(v328).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v335 = (fp as u64).wrapping_add(46592);
									id0776b9de6be61e1(cx, fp.wrapping_add(51712), v240[0], v240[1], v51, v334);
									v337 = (fp as u64).wrapping_add(55296);
									core::ptr::copy((v337 as u64) as *const u8, (v335 as u64) as *mut u8, 88);
									v339 = (fp as u64).wrapping_add(51712);
									core::ptr::copy((v335 as u64) as *const u8, (v339 as u64) as *mut u8, 88);
									v341 = (fp as u64).wrapping_add(54528);
									ic8b91a903ad4c6f3(cx, fp.wrapping_add(66560), v240[0], v240[1], v339, 4294967295u32, v341);
									v343 = (fp as u64).wrapping_add(62464);
									if814e95385c55f29(cx, fp.wrapping_add(66560), v240[0], v240[1], v341);
									v345 = (fp as u64).wrapping_add(79360);
									core::ptr::copy((v345 as u64) as *const u8, (v343 as u64) as *mut u8, 64);
									v347 = (fp as u64).wrapping_add(64512);
									core::ptr::copy((v343 as u64) as *const u8, (v347 as u64) as *mut u8, 64);
									v349 = (fp as u64).wrapping_add(44544);
									core::ptr::copy((v347 as u64) as *const u8, (v349 as u64) as *mut u8, 64);
									v351 = (fp as u64).wrapping_add(49664);
									core::ptr::copy((v349 as u64) as *const u8, (v351 as u64) as *mut u8, 64);
									v353 = (fp as u64).wrapping_add(15616);
									core::ptr::copy((v351 as u64) as *const u8, (v353 as u64) as *mut u8, 64);
									core::ptr::copy((v353 as u64) as *const u8, (v322 as u64) as *mut u8, 64);
									v356 = (fp as u64).wrapping_add(17664);
									core::ptr::copy((v322 as u64) as *const u8, (v356 as u64) as *mut u8, 64);
									v358 = (fp as u64).wrapping_add(19712);
									core::ptr::copy((v322 as u64) as *const u8, (v358 as u64) as *mut u8, 64);
									core::ptr::copy((v50 as u64) as *const u8, (v323 as u64) as *mut u8, 104);
									v361 = (((v325 as u64)) as *const u32).read_unaligned();
									v362 = (((v327 as u64)) as *const u32).read_unaligned();
									v368 = v361.wrapping_add(v241.wrapping_mul(v362).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v369 = (fp as u64).wrapping_add(25600);
									id0776b9de6be61e1(cx, fp.wrapping_add(44032), v240[0], v240[1], v51, v368);
									v371 = (fp as u64).wrapping_add(47616);
									core::ptr::copy((v371 as u64) as *const u8, (v369 as u64) as *mut u8, 88);
									v374 = (((v369.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
									v376 = (((v369.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
									v377 = bsl_w(v240, splat64(v374 as u64), v244);
									v378 = bsl_w(v240, splat64(v376 as u64), v245);
									v379 = iaaddf0f87b8de2b2(cx, fp.wrapping_add(44032), v240[0], v240[1], v49, v59, v241);
									if ((v63 > 16u32)) {
										v384 = (words2(ge64s(v378, v377))[first(&v240) & 7] != 0);
										if v384 {
											v387 = v378;
											v391 = (words2(ge64(sub64(v387, v377), splat64(262144u64 as u64)))[first(&v240) & 7] != 0);
											if v391 {
												'b91: {
													core::ptr::copy((v50 as u64) as *const u8, (v323 as u64) as *mut u8, 104);
													v395 = (((v325 as u64)) as *const u32).read_unaligned();
													v396 = (((v327 as u64)) as *const u32).read_unaligned();
													v402 = v395.wrapping_add(v241.wrapping_mul(v396).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
													v403 = (fp as u64).wrapping_add(31488);
													i1b4d89a63bb5dfa0(cx, fp.wrapping_add(44032), v240[0], v240[1], a0, v241, 0u32, v63, v402);
													v405 = (fp as u64).wrapping_add(67072);
													core::ptr::copy((v405 as u64) as *const u8, (v403 as u64) as *mut u8, 88);
													v407 = (fp as u64).wrapping_add(44032);
													core::ptr::copy((v403 as u64) as *const u8, (v407 as u64) as *mut u8, 88);
													v409 = (fp as u64).wrapping_add(46848);
													ic8b91a903ad4c6f3(cx, fp.wrapping_add(58880), v240[0], v240[1], v407, 4294967295u32, v409);
													v411 = (fp as u64).wrapping_add(54784);
													if814e95385c55f29(cx, fp.wrapping_add(58880), v240[0], v240[1], v409);
													v413 = (fp as u64).wrapping_add(71680);
													core::ptr::copy((v413 as u64) as *const u8, (v411 as u64) as *mut u8, 64);
													v415 = (fp as u64).wrapping_add(56832);
													core::ptr::copy((v411 as u64) as *const u8, (v415 as u64) as *mut u8, 64);
													v417 = (fp as u64).wrapping_add(29440);
													core::ptr::copy((v415 as u64) as *const u8, (v417 as u64) as *mut u8, 64);
													v419 = (fp as u64).wrapping_add(44032);
													core::ptr::copy((v417 as u64) as *const u8, (v419 as u64) as *mut u8, 64);
													v421 = (((v419 as u64)) as *const u32).read_unaligned();
													if ((v421 == 0u32)) {
														v440 = 0u64;
														break 'b91;
													} else {
														v433 = (fp as u64).wrapping_add(44080);
														v434 = (((v433 as u64)) as *const u64).read_unaligned();
														v435 = (fp as u64).wrapping_add(44088);
														v436 = (((v435 as u64)) as *const u64).read_unaligned();
														v438 = 8u64.wrapping_mul(v434.wrapping_add(v436));
														v440 = v438;
														break 'b91;
													}
												}
												'b105: {
													v441 = v440.wrapping_add(128u64);
													v442 = (v379 != 0u32);
													if v442 {
														v444 = ib01e37e23d4fb88f(cx, fp.wrapping_add(44032), v240[0], v240[1], a0, v241, v63);
														v445 = bsl_r(v240, splat(if v444 { u32::MAX } else { 0 }), splat(if v442 { u32::MAX } else { 0 }));
														v448 = v445;
														break 'b105;
													} else {
														v448 = splat(if v442 { u32::MAX } else { 0 });
														break 'b105;
													}
												}
												'b113: {
													if v307 {
														(v450, v451, v452, v453) = (v240, 0u32, splat64(v441 as u64), splat(3u32 as u32));
														'l112: loop {
															'b118: {
																v454 = (v451 > 0u32);
																if v454 {
																	v463 = bsl_r(v450, splat(if ((v379 == 0u32)) { u32::MAX } else { 0 }), splat(if v454 { u32::MAX } else { 0 }));
																	v466 = v463;
																	break 'b118;
																} else {
																	v466 = splat(if v454 { u32::MAX } else { 0 });
																	break 'b118;
																}
															}
															'b125: {
																v467 = v466;
																v468 = bic_r(v450, v467);
																v469 = (v451 == 1u32);
																if v469 {
																	v472 = bsl_r(v468, splat(if ((v379 != 2u32)) { u32::MAX } else { 0 }), splat(if v469 { u32::MAX } else { 0 }));
																	v475 = v472;
																	break 'b125;
																} else {
																	v475 = splat(if v469 { u32::MAX } else { 0 });
																	break 'b125;
																}
															}
															'b133: {
																v478 = orr_r(v466, and_r(v475, v448));
																v479 = and_r(v450, v478);
																v480 = bic_r(v450, v479);
																v481 = bic_r(v480, v243);
																v482 = any(&v481);
																if v482 {
																	'b134: {
																		v484 = (v451 == 0u32);
																		if v484 {
																			v494 = 1u32;
																			break 'b134;
																		} else {
																			if v469 {
																				v494 = 3u32;
																				break 'b134;
																			} else {
																				v494 = 4u32;
																				break 'b134;
																			}
																		}
																	}
																	'b143: {
																		if v484 {
																			v500 = 3u32;
																			break 'b143;
																		} else {
																			if v469 {
																				v500 = 4u32;
																				break 'b143;
																			} else {
																				v500 = 6u32;
																				break 'b143;
																			}
																		}
																	}
																	'b152: {
																		if v482 {
																			if ((v494 < v500)) {
																				(v504, v505) = (v494, 0u64);
																				'l153: loop {
																					'b156: {
																						core::ptr::copy((v50 as u64) as *const u8, (v323 as u64) as *mut u8, 104);
																						v507 = (((v325 as u64)) as *const u32).read_unaligned();
																						v508 = (((v327 as u64)) as *const u32).read_unaligned();
																						v514 = v507.wrapping_add(v241.wrapping_mul(v508).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(v504).wrapping_mul(128u32));
																						v515 = (fp as u64).wrapping_add(37632);
																						i1b4d89a63bb5dfa0(cx, fp.wrapping_add(44032), v481[0], v481[1], a0, v241, v504, v63, v514);
																						core::ptr::copy((v405 as u64) as *const u8, (v515 as u64) as *mut u8, 88);
																						core::ptr::copy((v515 as u64) as *const u8, (v407 as u64) as *mut u8, 88);
																						ic8b91a903ad4c6f3(cx, fp.wrapping_add(58880), v481[0], v481[1], v407, 4294967295u32, v409);
																						if814e95385c55f29(cx, fp.wrapping_add(58880), v481[0], v481[1], v409);
																						core::ptr::copy((v413 as u64) as *const u8, (v411 as u64) as *mut u8, 64);
																						core::ptr::copy((v411 as u64) as *const u8, (v415 as u64) as *mut u8, 64);
																						v523 = (fp as u64).wrapping_add(35584);
																						core::ptr::copy((v415 as u64) as *const u8, (v523 as u64) as *mut u8, 64);
																						core::ptr::copy((v523 as u64) as *const u8, (v419 as u64) as *mut u8, 64);
																						v526 = (((v419 as u64)) as *const u32).read_unaligned();
																						if ((v526 == 0u32)) {
																							v549 = 0u64;
																							break 'b156;
																						} else {
																							v542 = (fp as u64).wrapping_add(44080);
																							v543 = (((v542 as u64)) as *const u64).read_unaligned();
																							v544 = (fp as u64).wrapping_add(44088);
																							v545 = (((v544 as u64)) as *const u64).read_unaligned();
																							v547 = 8u64.wrapping_mul(v543.wrapping_add(v545));
																							v549 = v547;
																							break 'b156;
																						}
																					}
																					v551 = v505.wrapping_add(v549.wrapping_add(128u64));
																					if v482 {
																						v553 = v504.wrapping_add(1u32);
																						if v482 {
																							if ((v553 < v500)) {
																								(v504, v505) = (v553, v551);
																								continue 'l153;
																							} else {
																								v529 = v551;
																								break 'b152;
																							}
																						} else {
																							v529 = v551;
																							break 'b152;
																						}
																					} else {
																						v529 = v551;
																						break 'b152;
																					}
																				}
																			} else {
																				v529 = 0u64;
																				break 'b152;
																			}
																		} else {
																			v529 = 0u64;
																			break 'b152;
																		}
																	}
																	v531 = lt64(splat64(v529 as u64), v452);
																	v532 = and_r(v481, v531);
																	v533 = bsl_w(v532, splat64(v529 as u64), v452);
																	v534 = bsl_r(v532, splat(v451 as u32), v453);
																	(v487, v488) = (v533, v534);
																	break 'b133;
																} else {
																	(v487, v488) = (v452, v453);
																	break 'b133;
																}
															}
															v489 = bic_r(v450, v243);
															v490 = any(&v489);
															if v490 {
																v561 = v451.wrapping_add(1u32);
																if v490 {
																	if ((v561 < 3u32)) {
																		(v450, v451, v452, v453) = (v489, v561, v487, v488);
																		continue 'l112;
																	} else {
																		v456 = v488;
																		break 'b113;
																	}
																} else {
																	v456 = v488;
																	break 'b113;
																}
															} else {
																v456 = v488;
																break 'b113;
															}
														}
													} else {
														v456 = splat(3u32 as u32);
														break 'b113;
													}
												}
												v457 = bic_r(v240, v243);
												v458 = any(&v457);
												if v458 {
													core::ptr::copy((v50 as u64) as *const u8, (v323 as u64) as *mut u8, 104);
													v570 = (((v325 as u64)) as *const u32).read_unaligned();
													v571 = (((v327 as u64)) as *const u32).read_unaligned();
													v581 = (((v51.wrapping_add(((v570.wrapping_add(v241.wrapping_mul(v571).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)).wrapping_add(88u32) as u64))) as u64)) as *const u32).read_unaligned();
													v582 = (v581 != 0u32);
													v583 = clt_r(v456, splat(3u32 as u32));
													v584 = ceq_r(v456, splat(1u32 as u32));
													v590 = and_r(v583, ceq_r(and_r(and_r(v584, splat(if ((v379 != 2u32)) { u32::MAX } else { 0 })), splat(if v582 { u32::MAX } else { 0 })), R([vdupq_n_u32(0); 2])));
													v591 = and_r(v457, v590);
													v592 = any(&v591);
													if v592 {
														'b126: {
															v596 = ceq_r(v456, splat(0u32 as u32));
															v597 = bic_r(v591, v596);
															v598 = v584;
															v599 = bic_r(v597, v598);
															v601 = (words2(bsl_r(v599, splat(4u32 as u32), splat(3u32 as u32)))[first(&v597) & 7] as u32);
															v603 = (words2(bsl_r(v597, splat(v601 as u32), splat(1u32 as u32)))[first(&v591) & 7] as u32);
															v604 = (fp as u64).wrapping_add(35072);
															core::ptr::copy((v50 as u64) as *const u8, (v323 as u64) as *mut u8, 104);
															v606 = (((v325 as u64)) as *const u32).read_unaligned();
															v607 = (((v327 as u64)) as *const u32).read_unaligned();
															id0776b9de6be61e1(cx, fp.wrapping_add(51712), v591[0], v591[1], v51, v606.wrapping_add(v241.wrapping_mul(v607).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(v603).wrapping_mul(128u32)));
															core::ptr::copy((v337 as u64) as *const u8, (v335 as u64) as *mut u8, 88);
															core::ptr::copy((v335 as u64) as *const u8, (v339 as u64) as *mut u8, 88);
															ic8b91a903ad4c6f3(cx, fp.wrapping_add(66560), v591[0], v591[1], v339, 4294967295u32, v341);
															if814e95385c55f29(cx, fp.wrapping_add(66560), v591[0], v591[1], v341);
															core::ptr::copy((v345 as u64) as *const u8, (v343 as u64) as *mut u8, 64);
															core::ptr::copy((v343 as u64) as *const u8, (v347 as u64) as *mut u8, 64);
															core::ptr::copy((v347 as u64) as *const u8, (v349 as u64) as *mut u8, 64);
															core::ptr::copy((v349 as u64) as *const u8, (v351 as u64) as *mut u8, 64);
															v623 = (fp as u64).wrapping_add(37120);
															core::ptr::copy((v351 as u64) as *const u8, (v623 as u64) as *mut u8, 64);
															core::ptr::copy((v623 as u64) as *const u8, (v604 as u64) as *mut u8, 64);
															v626 = (fp as u64).wrapping_add(39168);
															v627 = bic_r(v591, v598);
															v628 = any(&v627);
															if v628 {
																v631 = v603.wrapping_add(1u32);
																core::ptr::copy((v50 as u64) as *const u8, (v323 as u64) as *mut u8, 104);
																v633 = (((v325 as u64)) as *const u32).read_unaligned();
																v634 = (((v327 as u64)) as *const u32).read_unaligned();
																id0776b9de6be61e1(cx, fp.wrapping_add(51712), v627[0], v627[1], v51, v633.wrapping_add(v241.wrapping_mul(v634).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(v631).wrapping_mul(128u32)));
																core::ptr::copy((v337 as u64) as *const u8, (v335 as u64) as *mut u8, 88);
																core::ptr::copy((v335 as u64) as *const u8, (v339 as u64) as *mut u8, 88);
																ic8b91a903ad4c6f3(cx, fp.wrapping_add(66560), v627[0], v627[1], v339, 4294967295u32, v341);
																if814e95385c55f29(cx, fp.wrapping_add(66560), v627[0], v627[1], v341);
																core::ptr::copy((v345 as u64) as *const u8, (v343 as u64) as *mut u8, 64);
																core::ptr::copy((v343 as u64) as *const u8, (v347 as u64) as *mut u8, 64);
																core::ptr::copy((v347 as u64) as *const u8, (v349 as u64) as *mut u8, 64);
																core::ptr::copy((v349 as u64) as *const u8, (v351 as u64) as *mut u8, 64);
																v650 = (fp as u64).wrapping_add(41216);
																core::ptr::copy((v351 as u64) as *const u8, (v650 as u64) as *mut u8, 64);
																v652 = bsl_w(v627, splat64(v650 as u64), splat64(v604 as u64));
																v655 = v652;
																break 'b126;
															} else {
																v655 = splat64(v604 as u64);
																break 'b126;
															}
														}
														{ let f = l64(v655); core::ptr::copy(f[first(&v591) & 7] as *const u8, (v626 as u64) as *mut u8, 64); }
														v658 = (words2(cne_r(v456, splat(1u32 as u32)))[first(&v591) & 7] != 0);
														v659 = ia93eaad00d007efa(cx, fp.wrapping_add(44032), v591[0], v591[1], v604, v626, v658);
														v660 = ia93eaad00d007efa(cx, fp.wrapping_add(44032), v591[0], v591[1], v322, v322, false);
														if ((v659 < v660)) {
															core::ptr::copy((v604 as u64) as *const u8, (v356 as u64) as *mut u8, 64);
															core::ptr::copy((v626 as u64) as *const u8, (v358 as u64) as *mut u8, 64);
															v666 = (words2(bsl_r(v627, splat(18u32 as u32), splat(0u32 as u32)))[first(&v591) & 7] as u32);
															v667 = bsl_r(v591, splat(v666 as u32), splat(0u32 as u32));
															v669 = (words2(bsl_r(v597, splat(1u32 as u32), splat(0u32 as u32)))[first(&v591) & 7] as u32);
															v670 = bsl_r(v591, splat(v669 as u32), splat(0u32 as u32));
															v671 = bsl_r(v591, splat(v603 as u32), splat(0u32 as u32));
															v674 = (words2(bsl_r(v627, splat(v603.wrapping_add(1u32) as u32), splat(0u32 as u32)))[first(&v591) & 7] as u32);
															v675 = bsl_r(v591, splat(v674 as u32), splat(0u32 as u32));
															(v425, v426, v427, v428, v429) = (v457, v667, v670, v671, v675);
															break 'b59;
														} else {
															(v425, v426, v427, v428, v429) = (v457, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
															break 'b59;
														}
													} else {
														(v425, v426, v427, v428, v429) = (v457, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
														break 'b59;
													}
												} else {
													(v425, v426, v427, v428, v429) = (v457, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
													break 'b59;
												}
											} else {
												(v425, v426, v427, v428, v429) = (v240, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b59;
											}
										} else {
											(v425, v426, v427, v428, v429) = (v240, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b59;
										}
									} else {
										(v425, v426, v427, v428, v429) = (v240, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b59;
									}
								}
								v430 = any(&v425);
								if v430 {
									(((a1.wrapping_add(((v247.wrapping_add(0u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v426)[last(&v425)] as u32));
									(((a1.wrapping_add(((v247.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v427)[last(&v425)] as u32));
									v686 = v247.wrapping_add(8u32);
									v687 = (words2(v428)[first(&v425) & 7] as u32);
									v688 = i9deb0f094a9c4556(cx, fp.wrapping_add(44032), v425[0], v425[1], a1, v50, v686, v356, 0u32, v241, v687, 0u32, a2);
									v690 = ceq_r(v688, R([vdupq_n_u32(0); 2]));
									v691 = and_r(v425, v690);
									v692 = orr_r(v243, v691);
									v693 = bic_r(v425, v692);
									v694 = any(&v693);
									if v694 {
										'b100: {
											v697 = cne_r(v426, splat(0u32 as u32));
											v698 = v697;
											v699 = and_r(v693, v698);
											v700 = any(&v699);
											if v700 {
												v703 = v247.wrapping_add(72u32);
												v704 = (words2(v429)[first(&v699) & 7] as u32);
												v705 = i9deb0f094a9c4556(cx, fp.wrapping_add(44032), v699[0], v699[1], a1, v50, v703, v358, 0u32, v241, v704, 0u32, a2);
												v707 = bsl_r(v699, ceq_r(v705, R([vdupq_n_u32(0); 2])), v697);
												v710 = v707;
												break 'b100;
											} else {
												v710 = v697;
												break 'b100;
											}
										}
										v711 = v710;
										v712 = and_r(v693, v711);
										v713 = orr_r(v692, v712);
										(v256, v257, v258, v259) = (v713, v242, v377, v378);
										break 'b49;
									} else {
										(v256, v257, v258, v259) = (v692, v242, v377, v378);
										break 'b49;
									}
								} else {
									(v256, v257, v258, v259) = (v243, v242, v377, v378);
									break 'b49;
								}
							} else {
								(v256, v257, v258, v259) = (v243, v242, v244, v245);
								break 'b49;
							}
						}
					}
					v260 = bic_r(v240, v256);
					v261 = any(&v260);
					if v261 {
						v715 = v241.wrapping_add(1u32);
						if v261 {
							if ((v715 < v59)) {
								(v240, v241, v242, v243, v244, v245) = (v260, v715, v257, v256, v258, v259);
								continue 'l18;
							} else {
								v250 = v256;
								break 'b19;
							}
						} else {
							v250 = v256;
							break 'b19;
						}
					} else {
						v250 = v256;
						break 'b19;
					}
				}
			} else {
				v250 = v18;
				break 'b19;
			}
		}
		v251 = bic_r(v9, v250);
		v252 = any(&v251);
		if v252 {
			if v252 {
				if v73 {
					(v725, v726, v727) = (v251, 0u32, v250);
					'l62: loop {
						'b86: {
							v729 = v150.wrapping_add(v726.wrapping_mul(200u32));
							v730 = v729.wrapping_add(8u32);
							v731 = (fp as u64).wrapping_add(44032);
							if any(&v725) { core::ptr::copy((v50 as u64) as *const u8, (v731 as u64) as *mut u8, 104); }
							v733 = (fp as u64).wrapping_add(44080);
							v734 = (((base_on(&v725, (v733 as u64)) as u64)) as *const u32).read_unaligned();
							v735 = 2u32.wrapping_mul(v726);
							v738 = v734.wrapping_add(v735.wrapping_add(0u32).wrapping_mul(128u32));
							v739 = (fp as u64).wrapping_add(46592);
							id0776b9de6be61e1(cx, fp.wrapping_add(51712), v725[0], v725[1], v51, v738);
							v741 = (fp as u64).wrapping_add(55296);
							if any(&v725) { core::ptr::copy((v741 as u64) as *const u8, (v739 as u64) as *mut u8, 88); }
							v743 = (fp as u64).wrapping_add(51712);
							if any(&v725) { core::ptr::copy((v739 as u64) as *const u8, (v743 as u64) as *mut u8, 88); }
							v745 = (fp as u64).wrapping_add(54528);
							ic8b91a903ad4c6f3(cx, fp.wrapping_add(66560), v725[0], v725[1], v743, 4294967295u32, v745);
							v747 = (fp as u64).wrapping_add(62464);
							if814e95385c55f29(cx, fp.wrapping_add(66560), v725[0], v725[1], v745);
							v749 = (fp as u64).wrapping_add(79360);
							if any(&v725) { core::ptr::copy((v749 as u64) as *const u8, (v747 as u64) as *mut u8, 64); }
							v751 = (fp as u64).wrapping_add(64512);
							if any(&v725) { core::ptr::copy((v747 as u64) as *const u8, (v751 as u64) as *mut u8, 64); }
							v753 = (fp as u64).wrapping_add(44544);
							if any(&v725) { core::ptr::copy((v751 as u64) as *const u8, (v753 as u64) as *mut u8, 64); }
							v755 = (fp as u64).wrapping_add(49664);
							if any(&v725) { core::ptr::copy((v753 as u64) as *const u8, (v755 as u64) as *mut u8, 64); }
							v757 = (fp as u64).wrapping_add(13568);
							if any(&v725) { core::ptr::copy((v755 as u64) as *const u8, (v757 as u64) as *mut u8, 64); }
							v759 = ib1e5d4df37639432(cx, fp.wrapping_add(44032), v725[0], v725[1], a1, v50, v730, v757, 1u32, v726, 0u32, 0u32, a2);
							if ((!v759)) {
								v766 = orr_r(v727, v725);
								v770 = v766;
								break 'b86;
							} else {
								v768 = any(&v725);
								if v768 {
									v774 = v729.wrapping_add(72u32);
									core::ptr::copy((v50 as u64) as *const u8, (v731 as u64) as *mut u8, 104);
									v776 = (((v733 as u64)) as *const u32).read_unaligned();
									id0776b9de6be61e1(cx, fp.wrapping_add(51712), v725[0], v725[1], v51, v776.wrapping_add(v735.wrapping_add(1u32).wrapping_mul(128u32)));
									core::ptr::copy((v741 as u64) as *const u8, (v739 as u64) as *mut u8, 88);
									core::ptr::copy((v739 as u64) as *const u8, (v743 as u64) as *mut u8, 88);
									ic8b91a903ad4c6f3(cx, fp.wrapping_add(66560), v725[0], v725[1], v743, 4294967295u32, v745);
									if814e95385c55f29(cx, fp.wrapping_add(66560), v725[0], v725[1], v745);
									core::ptr::copy((v749 as u64) as *const u8, (v747 as u64) as *mut u8, 64);
									core::ptr::copy((v747 as u64) as *const u8, (v751 as u64) as *mut u8, 64);
									core::ptr::copy((v751 as u64) as *const u8, (v753 as u64) as *mut u8, 64);
									core::ptr::copy((v753 as u64) as *const u8, (v755 as u64) as *mut u8, 64);
									v789 = (fp as u64).wrapping_add(15616);
									core::ptr::copy((v755 as u64) as *const u8, (v789 as u64) as *mut u8, 64);
									v791 = ib1e5d4df37639432(cx, fp.wrapping_add(44032), v725[0], v725[1], a1, v50, v774, v789, 1u32, v726, 1u32, 0u32, a2);
									if ((!v791)) {
										v795 = orr_r(v727, v725);
										v770 = v795;
										break 'b86;
									} else {
										if v768 {
											v798 = v729.wrapping_add(136u32);
											v800 = v59.wrapping_add(v65).wrapping_add(v726);
											core::ptr::copy((v50 as u64) as *const u8, (v731 as u64) as *mut u8, 104);
											v802 = (fp as u64).wrapping_add(44072);
											v803 = (((v802 as u64)) as *const u32).read_unaligned();
											v804 = (fp as u64).wrapping_add(44128);
											v805 = (((v804 as u64)) as *const u32).read_unaligned();
											id0776b9de6be61e1(cx, fp.wrapping_add(51712), v725[0], v725[1], v51, v803.wrapping_add(v800.wrapping_mul(v805).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)));
											core::ptr::copy((v741 as u64) as *const u8, (v739 as u64) as *mut u8, 88);
											core::ptr::copy((v739 as u64) as *const u8, (v743 as u64) as *mut u8, 88);
											ic8b91a903ad4c6f3(cx, fp.wrapping_add(66560), v725[0], v725[1], v743, 4294967295u32, v745);
											if814e95385c55f29(cx, fp.wrapping_add(66560), v725[0], v725[1], v745);
											core::ptr::copy((v749 as u64) as *const u8, (v747 as u64) as *mut u8, 64);
											core::ptr::copy((v747 as u64) as *const u8, (v751 as u64) as *mut u8, 64);
											core::ptr::copy((v751 as u64) as *const u8, (v753 as u64) as *mut u8, 64);
											core::ptr::copy((v753 as u64) as *const u8, (v755 as u64) as *mut u8, 64);
											v821 = (fp as u64).wrapping_add(17664);
											core::ptr::copy((v755 as u64) as *const u8, (v821 as u64) as *mut u8, 64);
											v823 = ib1e5d4df37639432(cx, fp.wrapping_add(44032), v725[0], v725[1], a1, v50, v798, v821, 0u32, v800, 0u32, 0u32, a2);
											if ((!v823)) {
												v827 = orr_r(v727, v725);
												v770 = v827;
												break 'b86;
											} else {
												v770 = v727;
												break 'b86;
											}
										} else {
											v770 = v727;
											break 'b86;
										}
									}
								} else {
									v770 = v727;
									break 'b86;
								}
							}
						}
						v771 = bic_r(v725, v770);
						v772 = any(&v771);
						if v772 {
							v830 = v726.wrapping_add(1u32);
							if v772 {
								if ((v830 < v55)) {
									(v725, v726, v727) = (v771, v830, v770);
									continue 'l62;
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

/// `k0_term`, called.
pub(super) unsafe extern "C" fn i8cb08b4cca8d836c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v2: R<2>;
	let mut v7: R<2>;
	let mut v17: u32;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v61: R<4>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v52: R<2>;
	let mut v77: R<2>;
	let mut v78: u32;
	let mut v72: bool;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v83: R<4>;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v87: R<2>;
	let mut v99: R<4>;
	let mut v148: u64;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v109: bool;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v122: R<4>;
	let mut v123: R<4>;
	let mut v124: R<4>;
	let mut v136: R<4>;
	let mut v141: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	'b3: {
		v2 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v17 = 0u32;
		v26 = iad1b04ef3790dc38(cx, fp.wrapping_add(3072), v2[0], v2[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1]);
		v27 = and_r(v26, splat(65535u32 as u32));
		v29 = ceq_r(v27, splat(42u32 as u32));
		v30 = and_r(v2, v29);
		v31 = bic_r(v2, v29);
		v32 = any(&v30);
		if v32 {
			v35 = lda_u64(add64(a0, splat64(176u64 as u64)), v30);
			v36 = cat_w(a2, R([vdupq_n_u32(0); 2]));
			v37 = ib901be0e6c84ae90(cx, fp.wrapping_add(2048), v30[0], v30[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1]);
			{ let c0: R<4> = splat64((0i64 as i64) as u64); let c1: R<4> = splat64((0i64 as i64) as u64); let c2: R<4> = splat64((0i64 as i64) as u64); ie1ff5c02150dbd3e(cx, fp.wrapping_add(2048), v30[0], v30[1], a1[0], a1[1], a1[2], a1[3], 3u32, v35[0], v35[1], v35[2], v35[3], v36[0], v36[1], v36[2], v36[3], v37[0], v37[1], v37[2], v37[3], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3]) };
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b8: {
		v41 = any(&v31);
		if v41 {
			'b11: {
				v44 = ceq_r(v27, splat(46u32 as u32));
				v45 = and_r(v31, v44);
				v46 = bic_r(v31, v44);
				v47 = any(&v45);
				if v47 {
					'b12: {
						v55 = add64(a0, splat64(16u64 as u64));
						v56 = lda_u64(v55, v45);
						v61 = add64(cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
						v63 = lda_u32_o(add64(v56, v61), v45);
						v65 = ceq_r(v63, splat(0u32 as u32));
						v66 = and_r(v45, v65);
						v67 = any(&v66);
						if v67 {
							sta_u32(a3, v66, a2);
							(v77, v78) = (v66, 0u32);
							break 'b12;
						} else {
							(v77, v78) = (v7, v17);
							break 'b12;
						}
					}
					v79 = bic_r(v45, v77);
					v80 = any(&v79);
					if v80 {
						v83 = lda_u64(add64(a0, splat64(176u64 as u64)), v79);
						v84 = cat_w(a2, R([vdupq_n_u32(0); 2]));
						v85 = lda_u64(v55, v79);
						v87 = lda_u32_o(add64(v85, v61), v79);
						{ let c0: R<4> = cat_w(v87, R([vdupq_n_u32(0); 2])); let c1: R<4> = splat64((0i64 as i64) as u64); let c2: R<4> = splat64((0i64 as i64) as u64); let c3: R<4> = splat64((0i64 as i64) as u64); ie1ff5c02150dbd3e(cx, fp.wrapping_add(2048), v79[0], v79[1], a1[0], a1[1], a1[2], a1[3], 4u32, v83[0], v83[1], v83[2], v83[3], v84[0], v84[1], v84[2], v84[3], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3], c3[0], c3[1], c3[2], c3[3]) };
						(v70, v71) = (v78, v77);
						break 'b11;
					} else {
						(v70, v71) = (v78, v77);
						break 'b11;
					}
				} else {
					(v70, v71) = (v17, v7);
					break 'b11;
				}
			}
			v72 = any(&v46);
			if v72 {
				'b21: {
					v93 = ceq_r(v27, splat(44u32 as u32));
					v94 = and_r(v46, v93);
					v95 = bic_r(v46, v93);
					v96 = any(&v94);
					if v96 {
						'b22: {
							v99 = fla((fp as u64).wrapping_add(1280), 4);
							v148 = (fp as u64).wrapping_add(1280);
							v100 = i9cf17bbe0c6adeba(cx, fp.wrapping_add(2048), v94[0], v94[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], v148);
							v102 = ceq_r(v100, R([vdupq_n_u32(0); 2]));
							v103 = and_r(v94, v102);
							v104 = any(&v103);
							if v104 {
								sta_u32(a3, v103, a2);
								v112 = bsl_r(v103, splat(1u32 as u32), splat(v70 as u32));
								v113 = orr_r(v71, v103);
								(v116, v117) = (v113, v112);
								break 'b22;
							} else {
								(v116, v117) = (v71, splat(v70 as u32));
								break 'b22;
							}
						}
						v118 = bic_r(v94, v116);
						v119 = any(&v118);
						if v119 {
							v122 = lda_u64(add64(a0, splat64(176u64 as u64)), v118);
							v123 = cat_w(a2, R([vdupq_n_u32(0); 2]));
							v124 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1280)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1280)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
							{ let c0: R<4> = splat64((0i64 as i64) as u64); let c1: R<4> = splat64((0i64 as i64) as u64); let c2: R<4> = splat64((0i64 as i64) as u64); ie1ff5c02150dbd3e(cx, fp.wrapping_add(2048), v118[0], v118[1], a1[0], a1[1], a1[2], a1[3], 5u32, v122[0], v122[1], v122[2], v122[3], v123[0], v123[1], v123[2], v123[3], v124[0], v124[1], v124[2], v124[3], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3]) };
							(v107, v108) = (v117, v116);
							break 'b21;
						} else {
							(v107, v108) = (v117, v116);
							break 'b21;
						}
					} else {
						(v107, v108) = (splat(v70 as u32), v71);
						break 'b21;
					}
				}
				v109 = any(&v95);
				if v109 {
					'b29: {
						v129 = ceq_r(v27, splat(43u32 as u32));
						v130 = and_r(v95, v129);
						v131 = bic_r(v95, v129);
						v132 = any(&v130);
						if v132 {
							v136 = lda_u64(add64(a0, splat64(176u64 as u64)), v130);
							{ let c0: R<4> = cat_w(a2, R([vdupq_n_u32(0); 2])); let c1: R<4> = splat64((0i64 as i64) as u64); let c2: R<4> = splat64((0i64 as i64) as u64); let c3: R<4> = splat64((0i64 as i64) as u64); let c4: R<4> = splat64((0i64 as i64) as u64); ie1ff5c02150dbd3e(cx, fp.wrapping_add(2048), v130[0], v130[1], a1[0], a1[1], a1[2], a1[3], 6u32, v136[0], v136[1], v136[2], v136[3], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3], c3[0], c3[1], c3[2], c3[3], c4[0], c4[1], c4[2], c4[3]) };
							break 'b29;
						} else {
							break 'b29;
						}
					}
					v141 = any(&v131);
					if v141 {
						sta_u32(a3, v131, a2);
						v144 = bsl_r(v131, splat(2u32 as u32), v107);
						v145 = orr_r(v108, v131);
						(v50, v51) = (v145, v144);
						break 'b8;
					} else {
						(v50, v51) = (v108, v107);
						break 'b8;
					}
				} else {
					(v50, v51) = (v108, v107);
					break 'b8;
				}
			} else {
				(v50, v51) = (v71, splat(v70 as u32));
				break 'b8;
			}
		} else {
			(v50, v51) = (v7, splat(v17 as u32));
			break 'b8;
		}
	}
	v52 = bic_r(v2, v50);
	return bsl_r(v52, splat(4294967295u32 as u32), v51);
}

/// `ch_single`, called.
pub(super) unsafe extern "C" fn i8d069a5add199687(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v4: R<2>;
	let mut v9: R<2>;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v45: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<4>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v91: R<2>;
	let mut v92: R<4>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<4>;
	let mut v109: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v124: R<4>;
	let mut v125: R<4>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v148: R<4>;
	let mut v151: R<2>;
	'b4: {
		v4 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v17 = false;
		v18 = (l64(a0)[first(&v4) & 7] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v4, v20);
		v22 = (l64(a1)[first(&v4) & 7] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v4, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v29 = { let c0: R<2> = splat(if true { u32::MAX } else { 0 }); let c1: R<4> = splat64((0i64 as i64) as u64); let c2: R<4> = splat64((0i64 as i64) as u64); idb6db451c18dba86(cx, fp.wrapping_add(10752), v4[0], v4[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a3[2], a3[3], c0[0], c0[1], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3]) };
			(v35, v36, v37, v38, v39, v40, v41, v42, v43, v44) = (v4, v29, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), v9, splat(if v17 { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat(if false { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v45 = any(&v35);
					if v45 {
						v54 = cne_r(v36, splat(4294967295u32 as u32));
						v55 = and_r(v35, v54);
						v56 = any(&v55);
						if v56 {
							'b12: {
								v59 = add64(a0, splat64(180u64 as u64));
								v60 = lda_u32(v59, v55);
								v61 = { let c0: R<2> = splat(2u32 as u32); if34589da4ce5e21a(cx, fp.wrapping_add(18432), v55[0], v55[1], a0[0], a0[1], a0[2], a0[3], v60[0], v60[1], v36[0], v36[1], c0[0], c0[1]) };
								v62 = bsl_w(v55, v61, v37);
								v63 = lda_u32(v59, v55);
								v64 = { let c0: R<2> = splat(3u32 as u32); if34589da4ce5e21a(cx, fp.wrapping_add(18432), v55[0], v55[1], a0[0], a0[1], a0[2], a0[3], v63[0], v63[1], v36[0], v36[1], c0[0], c0[1]) };
								v65 = bsl_w(v55, v64, v38);
								v66 = bsl_r(v55, splat(if false { u32::MAX } else { 0 }), v39);
								v67 = lda_u32(v59, v55);
								v68 = { let c0: R<2> = splat(4u32 as u32); if34589da4ce5e21a(cx, fp.wrapping_add(10752), v55[0], v55[1], a0[0], a0[1], a0[2], a0[3], v67[0], v67[1], v36[0], v36[1], c0[0], c0[1]) };
								v69 = id2785084b1d40e74(cx, fp.wrapping_add(10752), v55[0], v55[1], a1[0], a1[1], a1[2], a1[3], v68[0], v68[1], v68[2], v68[3]);
								v70 = v69;
								v71 = bic_r(v55, v70);
								v72 = any(&v71);
								if v72 {
									v75 = lda_u32(v59, v71);
									v76 = { let c0: R<2> = splat(4u32 as u32); if34589da4ce5e21a(cx, fp.wrapping_add(10752), v71[0], v71[1], a0[0], a0[1], a0[2], a0[3], v75[0], v75[1], v36[0], v36[1], c0[0], c0[1]) };
									v78 = lda_u32(add64(a1, splat64(432u64 as u64)), v71);
									v81 = bsl_r(v71, eq64(v76, cat_w(v78, R([vdupq_n_u32(0); 2]))), v69);
									v84 = v81;
									break 'b12;
								} else {
									v84 = v69;
									break 'b12;
								}
							}
							'b17: {
								v85 = v84;
								v86 = and_r(v55, v85);
								v87 = bic_r(v55, v86);
								v88 = bic_r(v87, v40);
								v89 = any(&v88);
								if v89 {
									v91 = lda_u32(v59, v88);
									v92 = { let c0: R<2> = splat(5u32 as u32); if34589da4ce5e21a(cx, fp.wrapping_add(10752), v88[0], v88[1], a0[0], a0[1], a0[2], a0[3], v91[0], v91[1], v36[0], v36[1], c0[0], c0[1]) };
									v93 = idfbef86da5f0f00e(cx, fp.wrapping_add(10752), v88[0], v88[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a3[2], a3[3], v62[0], v62[1], v62[2], v62[3], v65[0], v65[1], v65[2], v65[3]);
									v94 = i6e568d29ed083069(cx, fp.wrapping_add(10752), v88[0], v88[1], a1[0], a1[1], a1[2], a1[3], v92[0], v92[1], v92[2], v92[3], v93[0], v93[1]);
									v96 = ceq_r(v94, splat(4294967295u32 as u32));
									v97 = and_r(v88, v96);
									v98 = bsl_r(v97, splat(if false { u32::MAX } else { 0 }), v41);
									v99 = orr_r(v40, v97);
									v100 = bic_r(v88, v86);
									v101 = bic_r(v100, v99);
									v102 = any(&v101);
									if v102 {
										v113 = { let c0: R<4> = splat64((0i64 as i64) as u64); i064754498a81d87a(cx, fp.wrapping_add(10752), v101[0], v101[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a3[2], a3[3], v62[0], v62[1], v62[2], v62[3], v65[0], v65[1], v65[2], v65[3], c0[0], c0[1], c0[2], c0[3]) };
										v115 = ceq_r(v113, splat(4294967295u32 as u32));
										v116 = and_r(v101, v115);
										v117 = bsl_r(v116, splat(if false { u32::MAX } else { 0 }), v98);
										v118 = orr_r(v99, v116);
										v119 = bic_r(v101, v86);
										v120 = bic_r(v119, v118);
										v121 = any(&v120);
										if v121 {
											v124 = cat_w(v113, R([vdupq_n_u32(0); 2]));
											v125 = fla((fp as u64).wrapping_add(9728), 8);
											v126 = i0acb17febcbe8fb4(cx, fp.wrapping_add(10752), v120[0], v120[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], a2[2], a2[3], v124[0], v124[1], v124[2], v124[3], v125[0], v125[1], v125[2], v125[3]);
											v128 = cne_r(v126, splat(1u32 as u32));
											v129 = and_r(v120, v128);
											v130 = bsl_r(v129, splat(if false { u32::MAX } else { 0 }), v117);
											v131 = orr_r(v118, v129);
											v132 = bic_r(v120, v86);
											v133 = bic_r(v132, v131);
											v134 = v42;
											v135 = and_r(v133, v134);
											v136 = ld64n((fp as u64).wrapping_add(9728) as u64);
											v139 = and_r(v42, ne64(v43, v136));
											v140 = and_r(v133, v139);
											v141 = bsl_r(v140, splat(if false { u32::MAX } else { 0 }), v130);
											v142 = orr_r(v131, v140);
											v143 = bic_r(v133, v86);
											v144 = bic_r(v143, v142);
											v145 = bsl_r(v144, splat(if true { u32::MAX } else { 0 }), v44);
											v146 = bsl_r(v144, splat(if true { u32::MAX } else { 0 }), v42);
											v147 = ld64n((fp as u64).wrapping_add(9728) as u64);
											v148 = bsl_w(v144, v147, v43);
											(v105, v106, v107, v108, v109) = (v142, v141, v146, v148, v145);
											break 'b17;
										} else {
											(v105, v106, v107, v108, v109) = (v118, v117, v42, v43, v44);
											break 'b17;
										}
									} else {
										(v105, v106, v107, v108, v109) = (v99, v98, v42, v43, v44);
										break 'b17;
									}
								} else {
									(v105, v106, v107, v108, v109) = (v40, v41, v42, v43, v44);
									break 'b17;
								}
							}
							v110 = bic_r(v55, v105);
							v111 = any(&v110);
							if v111 {
								v151 = idb6db451c18dba86(cx, fp.wrapping_add(10752), v110[0], v110[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a3[2], a3[3], v66[0], v66[1], v62[0], v62[1], v62[2], v62[3], v65[0], v65[1], v65[2], v65[3]);
								(v35, v36, v37, v38, v39, v40, v41, v42, v43, v44) = (v110, v151, v62, v65, v66, v105, v106, v107, v108, v109);
								continue 'l3;
							} else {
								(v47, v48, v49) = (v105, v109, v106);
								break 'b9;
							}
						} else {
							(v47, v48, v49) = (v40, v44, v41);
							break 'b9;
						}
					} else {
						(v47, v48, v49) = (v40, v44, v41);
						break 'b9;
					}
				}
				v50 = bic_r(v4, v47);
				v51 = bsl_r(v50, v48, v49);
				v33 = v51;
				break 'b4;
			}
		} else {
			v31 = i46017684d74f63b5(cx, fp.wrapping_add(0), v4[0], v4[1], v18, v22, a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a3[2], a3[3]);
			v33 = v31;
			break 'b4;
		}
	}
	return v33;
}

/// `ukl_tg_exclusive_max`, called.
pub(super) unsafe extern "C" fn i8d0c4def8fe0c05e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u32, a3: u64) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v1: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u32;
	let mut v14: R<2>;
	let mut v15: u32;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v44: u32;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v61: u32;
	let mut v62: R<2>;
	let mut v63: u32;
	let mut v76: R<2>;
	let mut v77: u32;
	let mut v67: u32;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v79: R<4>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v85: R<4>;
	let mut v87: R<4>;
	let mut v94: u32;
	let mut v96: u32;
	v1 = k;
	v10 = and_r(a1, splat(7));
	v11 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-3))));
	v12 = a2.checked_div(8u32).unwrap_or(0);
	(v14, v15) = (a0, 1u32);
	'l1: loop {
		'b6: {
			v16 = { let v = words2(v14); let l = words2(splat(v15 as u32)); let b = bits(&v1); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
			v17 = iota(cx.lid0 % 32);
			v19 = cge_r(v17, splat(v15 as u32));
			v20 = bic_r(v1, v19);
			v21 = bsl_r(v20, v14, v16);
			v22 = cge_r(v10, splat(v15 as u32));
			v25 = and_r(v22, cgt_r(v21, v14));
			v26 = and_r(v1, v25);
			v27 = bsl_r(v26, v21, v14);
			v28 = any(&v1);
			if v28 {
				v44 = v15.wrapping_shl(1u32 as u32);
				if v28 {
					if ((v44 < 8u32)) {
						(v14, v15) = (v27, v44);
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
		'b11: {
			v30 = { let v = words2(v27); let l = words2(splat(1u32 as u32)); let b = bits(&v1); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
			v32 = cge_r(v17, splat(1u32 as u32));
			v33 = bic_r(v1, v32);
			v34 = bsl_r(v33, v27, v30);
			v36 = ceq_r(v10, splat(0u32 as u32));
			v37 = and_r(v1, v36);
			v38 = bsl_r(v37, splat(0u32 as u32), v34);
			v40 = ceq_r(v10, splat(7u32 as u32));
			v41 = and_r(v1, v40);
			v42 = any(&v41);
			if v42 {
				stg_u32_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v11, 4, v41, v27);
				break 'b11;
			} else {
				break 'b11;
			}
		}
		'b15: {
			if ((0u32 < v12)) {
				(v61, v62, v63) = (0u32, splat(0u32 as u32), 0u32);
				'l14: loop {
					'b18: {
						v67 = (((a3.wrapping_add((((v61 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v68 = clt_r(splat(v61 as u32), v11);
						v71 = and_r(v68, cgt_r(splat(v67 as u32), v62));
						v72 = and_r(v1, v71);
						v73 = bsl_r(v72, splat(v67 as u32), v62);
						if ((v67 > v63)) {
							v94 = v67;
							break 'b18;
						} else {
							v94 = v63;
							break 'b18;
						}
					}
					if v28 {
						v96 = v61.wrapping_add(1u32);
						if v28 {
							if ((v96 < v12)) {
								(v61, v62, v63) = (v96, v73, v94);
								continue 'l14;
							} else {
								(v76, v77) = (v73, v94);
								break 'b15;
							}
						} else {
							(v76, v77) = (v73, v94);
							break 'b15;
						}
					} else {
						(v76, v77) = (v73, v94);
						break 'b15;
					}
				}
			} else {
				(v76, v77) = (splat(0u32 as u32), 0u32);
				break 'b15;
			}
		}
		v79 = fla((fp as u64).wrapping_add(2816), 4);
		v81 = cgt_r(v76, v38);
		v82 = bic_r(v1, v81);
		{ let v = bsl_r(v82, v38, v76); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(2816)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v1, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(2816)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v85 = fla((fp as u64).wrapping_add(2944), 4);
		{ let v = splat(v77 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(2944)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v1, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(2944)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v87 = fla((fp as u64).wrapping_add(3584), 4);
		cpyw((fp as u64).wrapping_add(3584), (fp as u64).wrapping_add(2816), &v1, 8);
		return ;
	}
}


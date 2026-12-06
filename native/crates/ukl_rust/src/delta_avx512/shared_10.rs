//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `ch_counted`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b51e8031b51875a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> bool {
	let mut v2: R<1>;
	let mut v7: R<1>;
	let mut v13: bool;
	let mut v18: u32;
	let mut v22: u32;
	let mut v23: bool;
	let mut v28: u32;
	let mut v29: bool;
	let mut v32: bool;
	let mut v38: bool;
	let mut v40: u32;
	let mut v41: bool;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v54: bool;
	let mut v45: u32;
	let mut v49: u32;
	let mut v50: bool;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v69: u32;
	let mut v70: bool;
	let mut v73: bool;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v62: bool;
	let mut v79: u32;
	let mut v84: u32;
	let mut v88: u32;
	let mut v91: u32;
	let mut v96: u32;
	let mut v100: u32;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v106: u64;
	let mut v107: u32;
	let mut v119: u32;
	let mut v111: R<1>;
	let mut v113: u32;
	'b3: {
		v2 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v13 = false;
		v18 = 1200u32.wrapping_add(16u32.wrapping_mul(a3));
		v22 = (((a0.wrapping_add(((v18.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
		v23 = (v22 == 0u32);
		if v23 {
			v28 = (((a0.wrapping_add(((v18.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v29 = (v28 > 0u32);
			v32 = v29;
			break 'b3;
		} else {
			v32 = v23;
			break 'b3;
		}
	}
	'b6: {
		if ((!v32)) {
			v38 = false;
			break 'b6;
		} else {
			'b10: {
				if ((0u32 < a1)) {
					(v40, v41, v42, v43) = (0u32, v13, v7, false);
					'l9: loop {
						'b13: {
							v45 = 1200u32.wrapping_add(16u32.wrapping_mul(v40));
							v49 = (((a0.wrapping_add(((v45.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
							v50 = (v49 == 0u32);
							if v50 {
								v69 = (((a0.wrapping_add(((v45.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
								v70 = (v69 > 0u32);
								v73 = v70;
								break 'b13;
							} else {
								v73 = v50;
								break 'b13;
							}
						}
						'b16: {
							if ((!v73)) {
								(v60, v61, v62) = (v42, v41, v43);
								break 'b16;
							} else {
								v79 = (((a0.wrapping_add(((v45 as u64))) as u64)) as *const u32).read_unaligned();
								v84 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v79)) as u64))) as u64)) as *const u32).read_unaligned();
								v88 = (((a0.wrapping_add(((v84.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
								v91 = (((a0.wrapping_add(((v18 as u64))) as u64)) as *const u32).read_unaligned();
								v96 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v91)) as u64))) as u64)) as *const u32).read_unaligned();
								v100 = (((a0.wrapping_add(((v96.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
								if ((v88 != v100)) {
									(v60, v61, v62) = (v42, v41, v43);
									break 'b16;
								} else {
									v106 = a0.wrapping_add(((v45.wrapping_add(8u32) as u64)));
									v107 = (((v106 as u64)) as *const u32).read_unaligned();
									if ((((v107 & 2u32)) != 0u32)) {
										v111 = orr_r(v42, v2);
										(v60, v61, v62) = (v111, false, v43);
										break 'b16;
									} else {
										v113 = (((v106 as u64)) as *const u32).read_unaligned();
										if ((((v113 & 1u32)) != 0u32)) {
											(v60, v61, v62) = (v42, v41, true);
											break 'b16;
										} else {
											(v60, v61, v62) = (v42, v41, v43);
											break 'b16;
										}
									}
								}
							}
						}
						v63 = bic_r(v2, v60);
						v64 = any(&v63);
						if v64 {
							v119 = v40.wrapping_add(1u32);
							if v64 {
								if ((v119 < a1)) {
									(v40, v41, v42, v43) = (v119, v61, v60, v62);
									continue 'l9;
								} else {
									(v52, v53, v54) = (v60, v62, v61);
									break 'b10;
								}
							} else {
								(v52, v53, v54) = (v60, v62, v61);
								break 'b10;
							}
						} else {
							(v52, v53, v54) = (v60, v62, v61);
							break 'b10;
						}
					}
				} else {
					(v52, v53, v54) = (v7, false, v13);
					break 'b10;
				}
			}
			v55 = bic_r(v2, v52);
			v56 = if any(&v55) { v53 } else { v54 };
			v38 = v56;
			break 'b6;
		}
	}
	return v38;
}

/// `delta_batch_out`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b5bb7326039e065(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<1>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u32;
	let mut v12: u32;
	let mut v16: u32;
	let mut v21: u32;
	let mut v26: u32;
	let mut v40: R<1>;
	let mut v30: u32;
	let mut v35: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u32).read_unaligned();
		if ((v5 != 0)) {
			v12 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v16 = (((v5.wrapping_add((((v6 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v12 >= v16)) {
				return;
			} else {
				v21 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v26 = (((v5.wrapping_add((((v6.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v21 >= v26)) {
					return;
				} else {
					v30 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v35 = (((v5.wrapping_add((((v6.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v30 >= v35)) {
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
	v40 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	icb22d034315a159c(cx, fp.wrapping_add(1536), v1, v2, v3, v4, v40);
	return;
}

/// `change_rows_change_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2b6d366e918a3e46(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v59: u64;
	let mut v61: u64;
	let mut v69: u32;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v116: R<1>;
	let mut v121: u64;
	let mut v122: u32;
	let mut v127: R<1>;
	let mut v129: u64;
	let mut v131: R<1>;
	let mut v132: u32;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: u32;
	let mut v142: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (fp as u64).wrapping_add(7680);
	v45 = (fp as u64).wrapping_add(13312);
	if2ba272eb9ff867c(cx, fp.wrapping_add(20480), v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v44 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i328004bd387bf448(cx, fp.wrapping_add(27136), v53, v59);
				if ((v61 != 0u64)) {
					(((v61 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v69, v70, v71, v72) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v78 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v79 = a4.wrapping_add(v78);
							v80 = a5.wrapping_add(v78);
							v85 = (((v79.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v86 = (v85 != 0u32);
							if v86 {
								'b19: {
									v96 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v97 = (v96 != 0u32);
									if v97 {
										v112 = splat(if v97 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v53, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v113 = bsl_r(v53, v112, v70);
								v114 = (words1(v113)[first(&v53) & 15] != 0);
								v116 = bsl_r(v53, splat(if ((!v114)) { u32::MAX } else { 0 }), splat(if v86 { u32::MAX } else { 0 }));
								(v100, v101) = (v116, v113);
								break 'b18;
							} else {
								(v100, v101) = (splat(if v86 { u32::MAX } else { 0 }), v70);
								break 'b18;
							}
						}
						'b22: {
							v102 = v100;
							v103 = and_r(v53, v102);
							v104 = any(&v103);
							if v104 {
								v121 = v79.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v122 = (((v121 as u64)) as *const u32).read_unaligned();
								(((v121 as u64)) as *mut u32).write_unaligned(v122.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v127 = bic_r(v53, v102);
							if v104 {
								v129 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v44 as u64) as *const u8, (v129 as u64) as *mut u8, 176);
								v131 = bsl_r(v103, splat(1u32 as u32), v71);
								v132 = 1u32;
								v133 = bsl_r(v103, splat(v132 as u32), v72);
								(v136, v137) = (v133, v131);
								break 'b25;
							} else {
								(v136, v137) = (v72, v71);
								break 'b25;
							}
						}
						v138 = bsl_r(v127, splat(0u32 as u32), v136);
						v139 = (words1(v138)[first(&v53) & 15] as u32);
						idcc776b588feb149(cx, fp.wrapping_add(20480), v53, v79, a3, v139);
						if v54 {
							v142 = v69.wrapping_add(1u32);
							if v54 {
								if ((v142 < v43)) {
									(v69, v70, v71, v72) = (v142, v101, v137, v138);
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
		idc26627746cdbfcc(cx, fp.wrapping_add(20480), v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `sk_varint`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2bad1473a2a1593b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) -> u64 {
	let mut v3: R<1>;
	let mut v6: u64;
	let mut v7: R<1>;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v22: u32;
	let mut v24: u32;
	let mut v39: u8;
	let mut v31: u64;
	let mut v32: u32;
	let mut v37: u8;
	let mut v40: u32;
	let mut v42: u64;
	let mut v45: u64;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v53: u64;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v57: u32;
	let mut v67: u64;
	let mut v70: u64;
	v3 = k;
	v6 = 0u64;
	v7 = R([vdupq_n_u32(0); 1]);
	(v17, v18, v19, v20) = (0u32, 0u64, v6, v7);
	'l1: loop {
		'b4: {
			v21 = a0.wrapping_add(8u64);
			v22 = (((v21 as u64)) as *const u32).read_unaligned();
			v24 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			if ((v22 >= v24)) {
				(((a0.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
				v39 = 0u8;
				break 'b4;
			} else {
				v31 = (((a0 as u64)) as *const u64).read_unaligned();
				v32 = (((v21 as u64)) as *const u32).read_unaligned();
				(((v21 as u64)) as *mut u32).write_unaligned(v32.wrapping_add(1u32));
				v37 = (((v31.wrapping_add(((v32 as u64))) as u64)) as *const u8).read_unaligned();
				v39 = v37;
				break 'b4;
			}
		}
		'b7: {
			v40 = (v39 as u32);
			v42 = (((v40 & 127u32)) as u64);
			v45 = (v18 | v42.wrapping_shl(((v17 as u64)) as u32));
			if ((((v40 & 128u32)) == 0u32)) {
				v49 = orr_r(v20, v3);
				(v52, v53) = (v49, v45);
				break 'b7;
			} else {
				(v52, v53) = (v20, v19);
				break 'b7;
			}
		}
		'b12: {
			v54 = bic_r(v3, v52);
			v55 = any(&v54);
			if v55 {
				v57 = v17.wrapping_add(7u32);
				if v55 {
					if ((v57 < 64u32)) {
						(v17, v18, v19, v20) = (v57, v45, v53, v52);
						continue 'l1;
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
		'b17: {
			if v55 {
				(((a0.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
				v67 = if any(&v54) { 0u64 } else { v53 };
				v70 = v67;
				break 'b17;
			} else {
				v70 = v53;
				break 'b17;
			}
		}
		return v70;
	}
}

/// `cache_hash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2bb0ba8b535fea0d(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<1>, a1: u32, a2: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v29: R<2>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v44: u32;
	'b4: {
		v4 = k;
		if ((0u32 < a1)) {
			(v16, v17) = (0u32, splat64(0u64 as u64));
			'l3: loop {
				v21 = lda_u32(add64(a2, splat64((((v16 as u64)).wrapping_mul(4u64)) as u64)), v4);
				v22 = cat_w(v21, R([vdupq_n_u32(0); 1]));
				v24 = (16u32.wrapping_mul(v16) as u64);
				v26 = orr_r(v17, shl64(v22, (v24 as u32) % 64));
				v27 = any(&v4);
				if v27 {
					v44 = v16.wrapping_add(1u32);
					if v27 {
						if ((v44 < a1)) {
							(v16, v17) = (v44, v26);
							continue 'l3;
						} else {
							v29 = v26;
							break 'b4;
						}
					} else {
						v29 = v26;
						break 'b4;
					}
				} else {
					v29 = v26;
					break 'b4;
				}
			}
		} else {
			v29 = splat64(0u64 as u64);
			break 'b4;
		}
	}
	v30 = cat_w(a0, R([vdupq_n_u32(0); 1]));
	v34 = mul64(eor_r(v30, splat64((((a1 as u64)).wrapping_shl(40u64 as u32)) as u64)), splat64(11400714819323198485u64 as u64));
	v36 = eor_r(v34, mul64(v29, splat64(14029467366897019727u64 as u64)));
	return (lo::<1, 2>(shr64(eor_r(v36, shr64(v36, (29u64 as u32) % 64)), (32u64 as u32) % 64)));
}

/// `merge_encruns_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2bdee638116cae70(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v67: u64;
	let mut v69: u64;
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
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(7680);
	v53 = (fp as u64).wrapping_add(13312);
	if2ba272eb9ff867c(cx, fp.wrapping_add(20480), v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i328004bd387bf448(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words1(v120)[first(&v61) & 15] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = ic83fa0643b09b560(cx, fp.wrapping_add(20480), v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 15] as u32);
						idcc776b588feb149(cx, fp.wrapping_add(20480), v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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
		idc26627746cdbfcc(cx, fp.wrapping_add(20480), v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `replace_rows_clear_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2be4ad3c48922147(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<1>;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v4 = k;
		v13 = (((a2.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = ifb8ac3a607b61b54(cx, fp.wrapping_add(8704), v4, a0, v19);
			v22 = (((v20.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v23 = 320u32.wrapping_add(v22);
			v25 = (((v20.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v27 = v23.wrapping_sub(v25).checked_div(4u32).unwrap_or(0);
			v30 = v27;
			break 'b3;
		} else {
			v30 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v30 > 0u32)) {
			v35 = v30;
			break 'b6;
		} else {
			v35 = 0u32;
			break 'b6;
		}
	}
	return v35;
}

/// `consolidate_rowsout_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2befc4434a76ebcc(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v67: u64;
	let mut v69: u64;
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
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(7680);
	v53 = (fp as u64).wrapping_add(13312);
	if2ba272eb9ff867c(cx, fp.wrapping_add(20480), v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i328004bd387bf448(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words1(v120)[first(&v61) & 15] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = ib71132192eae5088(cx, fp.wrapping_add(20480), v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 15] as u32);
						idcc776b588feb149(cx, fp.wrapping_add(20480), v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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
		idc26627746cdbfcc(cx, fp.wrapping_add(20480), v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_sort_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c11090eb4dd956c(cx: Cx) {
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
	i01e82f976a3dbf39(cx, fp.wrapping_add(8192), v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `own_bloom_hash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c40f1c8e47e543a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v10: u32;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v27: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v39: R<1>;
	let mut v40: u32;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v35: R<2>;
	let mut v43: bool;
	let mut v37: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v45: R<2>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v68: u32;
	'b4: {
		v2 = k;
		v10 = 0u32;
		v16 = add_r(splat(64u32 as u32), mul_r(a2, splat(16u32 as u32)));
		v17 = add_r(v16, splat(4u32 as u32));
		v20 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2, v17), 1);
		v21 = add_r(v16, splat(8u32 as u32));
		v22 = add_r(v21, splat(0u32 as u32));
		v25 = ldg_u8_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2, v22), 1);
		v27 = i0812a81a196b9424(cx, fp.wrapping_add(10240), v2, a0, a3, v25);
		v29 = cgt_r(v20, splat(1u32 as u32));
		v30 = and_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			(v39, v40, v41, v42) = (v30, 0u32, splat64(2611923443488327891u64 as u64), splat(v10 as u32));
			'l3: loop {
				'b9: {
					v43 = any(&v39);
					if v43 {
						v51 = clt_r(splat(v40 as u32), v20);
						v52 = and_r(v39, v51);
						v53 = any(&v52);
						if v53 {
							v56 = add_r(v21, splat(v40 as u32));
							v59 = ld_u8((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v52, v56), 1);
							v61 = bsl_r(v52, v59, v42);
							v62 = i0812a81a196b9424(cx, fp.wrapping_add(10240), v52, a0, a3, v61);
							v64 = ia88dd10efad12d2e(cx, fp.wrapping_add(10240), v52, 0u64, 0u32, v41, v62);
							v65 = bsl_w(v52, v64, v41);
							if v53 {
								v68 = v40.wrapping_add(1u32);
								(v39, v40, v41, v42) = (v52, v68, v65, v61);
								continue 'l3;
							} else {
								v45 = v65;
								break 'b9;
							}
						} else {
							v45 = v41;
							break 'b9;
						}
					} else {
						v45 = v41;
						break 'b9;
					}
				}
				v46 = if271b9791f786c01(cx, fp.wrapping_add(10240), v30, 0u64, 0u32, v45, 24301u64);
				v48 = bsl_w(v30, v46, v27);
				v35 = v48;
				break 'b4;
			}
		} else {
			v35 = v27;
			break 'b4;
		}
	}
	v37 = i9adbae628bffef8b(cx, fp.wrapping_add(10240), v2, 0u64, 0u32, v35);
	return v37;
}

/// `k0_pass_docs_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c4f2eba6c48f7fd(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v11: R<1>;
	let mut v43: u32;
	let mut v56: u32;
	let mut v58: u32;
	let mut v59: u32;
	let mut v60: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v66: u32;
	let mut v70: u32;
	let mut v74: u64;
	let mut v77: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v112: R<1>;
	let mut v109: u32;
	let mut v110: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: u32;
	let mut v125: R<1>;
	let mut v121: u32;
	let mut v123: R<1>;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v136: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u64;
	let mut v147: bool;
	let mut v126: R<1>;
	let mut v151: bool;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v160: R<2>;
	let mut v162: u32;
	let mut v163: u64;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v169: u32;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v186: R<1>;
	let mut v187: u32;
	let mut v188: R<1>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v184: u32;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v189: R<2>;
	let mut v191: u32;
	let mut v192: R<1>;
	let mut v194: R<1>;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v201: R<1>;
	let mut v205: u64;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v211: R<1>;
	let mut v228: bool;
	let mut v216: u32;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v230: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v244: R<1>;
	let mut v246: R<1>;
	let mut v231: u32;
	let mut v249: R<1>;
	v11 = k;
	v43 = 0u32;
	v56 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v58 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v59 = (((a3 as u64)) as *const u32).read_unaligned();
	v60 = (fp as u64).wrapping_add(8704);
	v61 = (fp as u64).wrapping_add(14336);
	if2ba272eb9ff867c(cx, fp.wrapping_add(34304), v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v63 = (fp as u64).wrapping_add(51200);
	core::ptr::copy((v63 as u64) as *const u8, (v61 as u64) as *mut u8, 176);
	core::ptr::copy((v61 as u64) as *const u8, (v60 as u64) as *mut u8, 176);
	v66 = ibe6d247a837ab50d(cx, fp.wrapping_add(34304), v11, a5, a3, a29);
	if ((v66 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v70 = iac6657bd4d719089(cx, fp.wrapping_add(34304), v11, a5, a3, v66);
			v74 = a1.wrapping_add((((v66.wrapping_mul(v56) as u64)).wrapping_mul(4u64)));
			v77 = a2.wrapping_add(((v66.wrapping_mul(v58) as u64)));
			v83 = ((v66.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v84 = a4.wrapping_add(v83);
			v85 = a5.wrapping_add(v83);
			v86 = a29.wrapping_sub(v70);
			v87 = ceq_r(a30, splat(0u32 as u32));
			v88 = v87;
			v89 = and_r(v11, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v92 = a27.wrapping_add(0u64);
					v97 = (((v84.wrapping_add((((0u32.wrapping_add(v59) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v98 = (v86 >= v97);
					if v98 {
						v112 = splat(if v98 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v109 = (((v85.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v110 = (v109 != 0u32);
							if v110 {
								v125 = splat(if v110 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v121 = (((v85.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v123 = bsl_r(v89, splat(if ((v121 != 0u32)) { u32::MAX } else { 0 }), splat(if v110 { u32::MAX } else { 0 }));
								v125 = v123;
								break 'b13;
							}
						}
						v126 = bsl_r(v89, v125, splat(if v98 { u32::MAX } else { 0 }));
						v112 = v126;
						break 'b8;
					}
				}
				v113 = v112;
				v114 = bic_r(v89, v113);
				v116 = (words1(bsl_r(v114, splat(0u32 as u32), splat(1u32 as u32)))[first(&v89) & 15] as u32);
				(((v92 as u64)) as *mut u32).write_unaligned(v116);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v103 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v104 = (v103 != 0u32);
		if v104 {
			return ;
		} else {
			v130 = (((v74.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v131 = ifb8ac3a607b61b54(cx, fp.wrapping_add(34304), v11, v60, v130);
			v132 = (fp as u64).wrapping_add(34304);
			core::ptr::copy((v60 as u64) as *const u8, (v132 as u64) as *mut u8, 176);
			v134 = (((v77 as u64)) as *const u64).read_unaligned();
			v136 = ifb8ac3a607b61b54(cx, fp.wrapping_add(40960), v11, v132, ((v134 as u32)));
			v138 = (((v74.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v139 = ifb8ac3a607b61b54(cx, fp.wrapping_add(34304), v11, v60, v138);
			v141 = (((v136.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v147 = i26bf367cc1e72c2e(cx, fp.wrapping_add(34304), v11, v85, 2u32, ((400u32.wrapping_add(4u32.wrapping_mul((((v141 as u32)).wrapping_add(1u32)))) as u64)));
			if ((!v147)) {
				return ;
			} else {
				'b18: {
					v151 = (v86 == 0u32);
					if v151 {
						v155 = v87;
						break 'b18;
					} else {
						v155 = splat(if v151 { u32::MAX } else { 0 });
						break 'b18;
					}
				}
				'b23: {
					v156 = v155;
					v157 = and_r(v11, v156);
					v158 = any(&v157);
					if v158 {
						v160 = fla((fp as u64).wrapping_add(22016), 16);
						v162 = (((v74.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v163 = ifb8ac3a607b61b54(cx, fp.wrapping_add(34304), v157, v60, v162);
						v164 = fla((fp as u64).wrapping_add(34560), 16);
						zrob((fp as u64).wrapping_add(34560), &v157, 16);
						stj_u64(v157, splat64(v163 as u64), |j| (((fp as u64).wrapping_add(34560)).wrapping_add(j as u64 * 16)) as *mut u8);
						v167 = fla((fp as u64).wrapping_add(34568), 16);
						v169 = (((v163.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						stj_u32(v157, splat(v169 as u32), |j| (((fp as u64).wrapping_add(34568)).wrapping_add(j as u64 * 16)) as *mut u8);
						v171 = fla((fp as u64).wrapping_add(35328), 16);
						cpyb((fp as u64).wrapping_add(35328), (fp as u64).wrapping_add(34560), &v157, 16);
						v173 = fla((fp as u64).wrapping_add(22528), 16);
						cpyb((fp as u64).wrapping_add(22528), (fp as u64).wrapping_add(35328), &v157, 16);
						cpyb((fp as u64).wrapping_add(22016), (fp as u64).wrapping_add(22528), &v157, 16);
						if v158 {
							(v186, v187, v188) = (splat(v43 as u32), 0u32, splat(v43 as u32));
							'l24: loop {
								v189 = fla((fp as u64).wrapping_add(23296), 24);
								v191 = (((v139.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
								v192 = bsl_r(v157, splat(v191 as u32), v186);
								v194 = add_r(sub_r(v192, splat(3u32 as u32)), splat(v187 as u32));
								v195 = fla((fp as u64).wrapping_add(24064), 24);
								i60bf8bba5c24aafc(cx, fp.wrapping_add(34304), v157, v139, v194);
								v197 = fla((fp as u64).wrapping_add(36864), 24);
								cpyb((fp as u64).wrapping_add(24064), (fp as u64).wrapping_add(36864), &v157, 24);
								cpyb((fp as u64).wrapping_add(23296), (fp as u64).wrapping_add(24064), &v157, 24);
								v200 = ieeae38eff686917d(cx, fp.wrapping_add(34304), v157, v189);
								v201 = ia4191b04b522a59a(cx, fp.wrapping_add(34304), v157, v160, v189, v200);
								v205 = v131.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v187)) as u64)));
								v207 = ceq_r(v201, splat(4294967295u32 as u32));
								v208 = and_r(v157, v207);
								v209 = bic_r(v157, v207);
								v211 = bsl_r(v209, v201, bsl_r(v208, splat(0u32 as u32), v188));
								(((v205 as u64)) as *mut u32).write_unaligned((words1(v211)[last(&v157)] as u32));
								if v158 {
									v216 = v187.wrapping_add(1u32);
									if v158 {
										if ((v216 < 3u32)) {
											(v186, v187, v188) = (v192, v216, v211);
											continue 'l24;
										} else {
											break 'b23;
										}
									} else {
										break 'b23;
									}
								} else {
									break 'b23;
								}
							}
						} else {
							break 'b23;
						}
					} else {
						break 'b23;
					}
				}
				v178 = fla((fp as u64).wrapping_add(22016), 168);
				v179 = fla((fp as u64).wrapping_add(27392), 168);
				ibe6da8895153af58(cx, fp.wrapping_add(34304), v11, v60, v136, v139, v86);
				v181 = fla((fp as u64).wrapping_add(46080), 168);
				cpyb((fp as u64).wrapping_add(27392), (fp as u64).wrapping_add(46080), &v11, 168);
				cpyb((fp as u64).wrapping_add(22016), (fp as u64).wrapping_add(27392), &v11, 168);
				v184 = idd21e929a1985e34(cx, fp.wrapping_add(34304), v11, v60, v136, v86);
				(v224, v225, v226, v227) = (v11, a30, splat(v43 as u32), splat(0u32 as u32));
				'l25: loop {
					'b34: {
						v228 = any(&v224);
						if v228 {
							v234 = clt_r(v225, splat(v184 as u32));
							v235 = and_r(v224, v234);
							v236 = any(&v235);
							if v236 {
								v239 = i30fad87b2acca8af(cx, fp.wrapping_add(34304), v235, v178, v225);
								v240 = v239;
								v241 = and_r(v235, v240);
								v242 = bic_r(v235, v240);
								v244 = bsl_r(v242, splat(0u32 as u32), bsl_r(v241, splat(1u32 as u32), v226));
								v246 = bsl_r(v235, add_r(v227, v244), v227);
								if v236 {
									v249 = add_r(v225, splat(a31 as u32));
									(v224, v225, v226, v227) = (v235, v249, v244, v246);
									continue 'l25;
								} else {
									v230 = v246;
									break 'b34;
								}
							} else {
								v230 = v227;
								break 'b34;
							}
						} else {
							v230 = v227;
							break 'b34;
						}
					}
					v231 = i7bfe87804f6dac94(cx, fp.wrapping_add(34304), v11, v230, a30, a31, a27);
					if v90 {
						(((v131.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v86)) as u64))) as u64)) as *mut u32).write_unaligned(v231);
						return ;
					} else {
						return ;
					}
				}
			}
		}
	}
}

/// `probe_order`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c51a3b4ccfb64e3(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v6: R<1>;
	let mut v12: R<1>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v51: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v64: R<2>;
	let mut v67: R<1>;
	let mut v71: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v96: bool;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v172: R<1>;
	let mut v173: u32;
	let mut v174: R<2>;
	let mut v168: R<1>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<1>;
	let mut v114: R<1>;
	let mut v125: bool;
	let mut v175: bool;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v177: R<2>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v120: R<1>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v197: R<2>;
	let mut v201: R<2>;
	let mut v180: R<2>;
	let mut v183: R<1>;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v317: bool;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v204: u32;
	let mut v211: bool;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v163: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v213: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v341: bool;
	let mut v224: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: bool;
	let mut v232: R<1>;
	let mut v234: R<1>;
	let mut v237: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v357: R<1>;
	let mut v360: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v258: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: bool;
	let mut v245: R<1>;
	let mut v266: bool;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v274: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v284: R<1>;
	let mut v289: bool;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v298: R<1>;
	let mut v300: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v309: R<1>;
	'b4: {
		v6 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v29 = lda_u64(add64(a0, splat64(184u64 as u64)), v6);
		v30 = a1;
		v32 = sub64(v30, v29);
		v34 = lo::<1, 2>(({ let w0 = l64(v32); let w1 = l64(splat64((1i64 as i64) as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)) / ((w1[j] as i64))) as u64))) }));
		v35 = add_r(v34, splat(40u32 as u32));
		v39 = lda_u32_o(add64(v29, cat_w(add_r(v35, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v6);
		v40 = add_r(v34, splat(56u32 as u32));
		v44 = lda_u32_o(add64(v29, cat_w(add_r(v40, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v6);
		v45 = add64(a0, splat64(336u64 as u64));
		v48 = cat_w(and_r(v35, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 1]));
		v51 = lda_u32_o(add64(v29, cat_w(v35, R([vdupq_n_u32(0); 1]))), v6);
		sta_u32(v45, v6, (lo::<1, 2>(add64(v48, mul64(sx64(v51), splat64((4i64 as i64) as u64))))));
		v58 = cne_r(v44, splat(0u32 as u32));
		v59 = and_r(v6, v58);
		v60 = any(&v59);
		if v60 {
			v64 = cat_w(and_r(v40, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
			v67 = lda_u32_o(add64(v29, cat_w(v40, R([vdupq_n_u32(0); 1]))), v59);
			v71 = lo::<1, 2>(add64(v64, mul64(sx64(v67), splat64((8i64 as i64) as u64))));
			(v94, v95) = (v59, splat(0u32 as u32));
			'l3: loop {
				'b11: {
					v96 = any(&v94);
					if v96 {
						'b14: {
							v98 = clt_r(v95, v44);
							v99 = v98;
							v100 = and_r(v94, v99);
							v101 = any(&v100);
							if v101 {
								v108 = lda_u64(add64(v29, cat_w(add_r(v71, mul_r(splat(8u32 as u32), v95)), R([vdupq_n_u32(0); 1]))), v100);
								v109 = i9a4c4e55725ac993(cx, fp.wrapping_add(4608), v100, a0, 0u32);
								v111 = bsl_r(v100, lt64s(v108, v109), v98);
								v114 = v111;
								break 'b14;
							} else {
								v114 = v98;
								break 'b14;
							}
						}
						v115 = v114;
						v116 = and_r(v94, v115);
						v117 = any(&v116);
						if v117 {
							v120 = bsl_r(v116, add_r(v95, splat(1u32 as u32)), v95);
							(v94, v95) = (v116, v120);
							continue 'l3;
						} else {
							(v123, v124) = (v59, v95);
							break 'b11;
						}
					} else {
						(v123, v124) = (v59, v95);
						break 'b11;
					}
				}
				'l11: loop {
					'b25: {
						v125 = any(&v123);
						if v125 {
							'b30: {
								v141 = clt_r(v124, v44);
								v142 = v141;
								v143 = and_r(v123, v142);
								v144 = any(&v143);
								if v144 {
									v151 = lda_u64(add64(v29, cat_w(add_r(v71, mul_r(splat(8u32 as u32), v124)), R([vdupq_n_u32(0); 1]))), v143);
									v152 = i9a4c4e55725ac993(cx, fp.wrapping_add(4608), v143, a0, 0u32);
									v154 = bsl_r(v143, eq64(v151, v152), v141);
									v157 = v154;
									break 'b30;
								} else {
									v157 = v141;
									break 'b30;
								}
							}
							v158 = v157;
							v159 = and_r(v123, v158);
							v160 = any(&v159);
							if v160 {
								v163 = bsl_r(v159, add_r(v124, splat(1u32 as u32)), v124);
								(v123, v124) = (v159, v163);
								continue 'l11;
							} else {
								break 'b25;
							}
						} else {
							break 'b25;
						}
					}
					v128 = cgt_r(v95, splat(0u32 as u32));
					v129 = bic_r(v59, v128);
					v133 = bsl_r(v59, mul_r(bsl_r(v129, splat(0u32 as u32), sub_r(v95, splat(1u32 as u32))), splat(64u32 as u32)), splat(0u32 as u32));
					v134 = mul_r(v124, splat(64u32 as u32));
					v136 = clt_r(v134, v39);
					v137 = bic_r(v59, v136);
					v139 = bsl_r(v59, bsl_r(v137, v39, v134), v39);
					(v74, v75) = (v139, v133);
					break 'b4;
				}
			}
		} else {
			(v74, v75) = (v39, splat(0u32 as u32));
			break 'b4;
		}
	}
	'b13: {
		v77 = lda_u32_o(add64(a1, splat64(0u64 as u64)), v6);
		v78 = add_r(v34, splat(72u32 as u32));
		v82 = lda_u32_o(add64(v29, cat_w(add_r(v78, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v6);
		v83 = cne_r(v82, splat(0u32 as u32));
		v84 = v83;
		v85 = and_r(v6, v84);
		v86 = add64(a0, splat64(300u64 as u64));
		v87 = lda_u32(v86, v85);
		v90 = and_r(v83, cge_r(v87, v77));
		v91 = and_r(v6, v90);
		v92 = any(&v91);
		if v92 {
			(v172, v173, v174) = (v91, 0u32, splat64(2685821657736338717u64 as u64));
			'l12: loop {
				'b28: {
					v175 = any(&v172);
					if v175 {
						v192 = clt_r(splat(v173 as u32), v77);
						v193 = and_r(v172, v192);
						v194 = any(&v193);
						if v194 {
							v197 = i9a4c4e55725ac993(cx, fp.wrapping_add(4608), v193, a0, v173);
							v201 = bsl_w(v193, mul64(eor_r(v174, v197), splat64(15485907386658061715u64 as u64)), v174);
							if v194 {
								v204 = v173.wrapping_add(1u32);
								(v172, v173, v174) = (v193, v204, v201);
								continue 'l12;
							} else {
								v177 = v201;
								break 'b28;
							}
						} else {
							v177 = v174;
							break 'b28;
						}
					} else {
						v177 = v174;
						break 'b28;
					}
				}
				v180 = cat_w(and_r(v78, splat(((!0u32)) as u32)), R([vdupq_n_u32(0); 1]));
				v183 = lda_u32_o(add64(v29, cat_w(v78, R([vdupq_n_u32(0); 1]))), v91);
				v187 = lo::<1, 2>(add64(v180, mul64(sx64(v183), splat64((1i64 as i64) as u64))));
				v189 = lo::<1, 2>(shr64(v177, (56u64 as u32) % 64));
				(v207, v208, v209, v210) = (v91, v75, v74, v12);
				'l33: loop {
					'b45: {
						v211 = any(&v207);
						if v211 {
							v216 = clt_r(v208, v74);
							v217 = and_r(v207, v216);
							v218 = any(&v217);
							if v218 {
								'b55: {
									v224 = lda_u8(add64(v29, cat_w(add_r(v187, v208), R([vdupq_n_u32(0); 1]))), v217);
									v226 = ceq_r(v224, v189);
									v227 = v226;
									v228 = and_r(v217, v227);
									v229 = any(&v228);
									if v229 {
										v232 = i3aa1531551a4e563(cx, fp.wrapping_add(4608), v228, a0, v208, v77);
										v234 = bsl_r(v228, ceq_r(v232, splat((0i64 as i32) as u32)), v226);
										v237 = v234;
										break 'b55;
									} else {
										v237 = v226;
										break 'b55;
									}
								}
								v238 = v237;
								v239 = and_r(v217, v238);
								v240 = bsl_r(v239, v208, v209);
								v241 = orr_r(v210, v239);
								v242 = bic_r(v217, v241);
								v243 = any(&v242);
								if v243 {
									v245 = add_r(v208, splat(1u32 as u32));
									(v207, v208, v209, v210) = (v242, v245, v240, v241);
									continue 'l33;
								} else {
									v213 = v240;
									break 'b45;
								}
							} else {
								v213 = v209;
								break 'b45;
							}
						} else {
							v213 = v209;
							break 'b45;
						}
					}
					if v92 {
						'b62: {
							v249 = clt_r(v213, v74);
							v250 = and_r(v91, v249);
							v251 = any(&v250);
							if v251 {
								v254 = add_r(v213, splat(1u32 as u32));
								v255 = bsl_r(v250, v254, v213);
								(v264, v265) = (v250, v255);
								'l61: loop {
									'b69: {
										v266 = any(&v264);
										if v266 {
											v268 = clt_r(v265, v74);
											v269 = v268;
											v270 = and_r(v264, v269);
											v274 = lda_u8(add64(v29, cat_w(add_r(v187, v265), R([vdupq_n_u32(0); 1]))), v270);
											v278 = and_r(v268, ceq_r(v274, v189));
											v279 = and_r(v264, v278);
											v280 = any(&v279);
											if v280 {
												v284 = bsl_r(v279, add_r(v265, splat(1u32 as u32)), v265);
												(v264, v265) = (v279, v284);
												continue 'l61;
											} else {
												(v287, v288) = (v250, v265);
												break 'b69;
											}
										} else {
											(v287, v288) = (v250, v265);
											break 'b69;
										}
									}
									'l69: loop {
										v289 = any(&v287);
										if v289 {
											'b74: {
												v291 = cgt_r(v288, v254);
												v292 = v291;
												v293 = and_r(v287, v292);
												v294 = any(&v293);
												if v294 {
													v298 = i3aa1531551a4e563(cx, fp.wrapping_add(4608), v293, a0, sub_r(v288, splat(1u32 as u32)), v77);
													v300 = bsl_r(v293, cne_r(v298, splat((0i64 as i32) as u32)), v291);
													v303 = v300;
													break 'b74;
												} else {
													v303 = v291;
													break 'b74;
												}
											}
											v304 = v303;
											v305 = and_r(v287, v304);
											v306 = any(&v305);
											if v306 {
												v309 = bsl_r(v305, sub_r(v288, splat(1u32 as u32)), v288);
												(v287, v288) = (v305, v309);
												continue 'l69;
											} else {
												v258 = v288;
												break 'b62;
											}
										} else {
											v258 = v288;
											break 'b62;
										}
									}
								}
							} else {
								v258 = v213;
								break 'b62;
							}
						}
						sta_u32(add64(a0, splat64(324u64 as u64)), v91, v213);
						sta_u32(add64(a0, splat64(328u64 as u64)), v91, v258);
						v168 = v91;
						break 'b13;
					} else {
						v168 = v12;
						break 'b13;
					}
				}
			}
		} else {
			v168 = v12;
			break 'b13;
		}
	}
	v169 = bic_r(v6, v168);
	v170 = any(&v169);
	if v170 {
		(v314, v315, v316) = (v169, v75, v74);
		'l29: loop {
			'b42: {
				v317 = any(&v314);
				if v317 {
					v320 = clt_r(v315, v316);
					v321 = and_r(v314, v320);
					v322 = any(&v321);
					if v322 {
						v326 = R(core::array::from_fn(|r| vshlq_u32(add_r(v315, v316).0[r], vdupq_n_s32(-1))));
						v327 = lda_u32(v86, v321);
						v328 = i3aa1531551a4e563(cx, fp.wrapping_add(4608), v321, a0, v326, v327);
						v330 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v328.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
						v331 = and_r(v321, v330);
						v332 = bic_r(v321, v330);
						v334 = bsl_r(v331, add_r(v326, splat(1u32 as u32)), v315);
						v335 = bsl_r(v332, v326, v316);
						v336 = bic_r(v321, v168);
						(v314, v315, v316) = (v336, v334, v335);
						continue 'l29;
					} else {
						(v339, v340) = (v169, v315);
						break 'b42;
					}
				} else {
					(v339, v340) = (v169, v315);
					break 'b42;
				}
			}
			'l42: loop {
				'b54: {
					v341 = any(&v339);
					if v341 {
						'b58: {
							v348 = clt_r(v340, v39);
							v349 = v348;
							v350 = and_r(v339, v349);
							v351 = any(&v350);
							if v351 {
								v354 = lda_u32(v86, v350);
								v355 = i3aa1531551a4e563(cx, fp.wrapping_add(4608), v350, a0, v340, v354);
								v357 = bsl_r(v350, ceq_r(v355, splat((0i64 as i32) as u32)), v348);
								v360 = v357;
								break 'b58;
							} else {
								v360 = v348;
								break 'b58;
							}
						}
						v361 = v360;
						v362 = and_r(v339, v361);
						v363 = any(&v362);
						if v363 {
							v366 = bsl_r(v362, add_r(v340, splat(1u32 as u32)), v340);
							v367 = bic_r(v362, v168);
							(v339, v340) = (v367, v366);
							continue 'l42;
						} else {
							break 'b54;
						}
					} else {
						break 'b54;
					}
				}
				sta_u32(add64(a0, splat64(324u64 as u64)), v169, v315);
				sta_u32(add64(a0, splat64(328u64 as u64)), v169, v340);
				return ;
			}
		}
	} else {
		return ;
	}
}

/// `chains_names_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c83efd7ff93349a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v59: u64;
	let mut v61: u64;
	let mut v69: u32;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v116: R<1>;
	let mut v121: u64;
	let mut v122: u32;
	let mut v127: R<1>;
	let mut v129: u64;
	let mut v131: R<1>;
	let mut v132: u32;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: u32;
	let mut v142: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (fp as u64).wrapping_add(7680);
	v45 = (fp as u64).wrapping_add(13312);
	if2ba272eb9ff867c(cx, fp.wrapping_add(20480), v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v44 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i328004bd387bf448(cx, fp.wrapping_add(27136), v53, v59);
				if ((v61 != 0u64)) {
					(((v61 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v69, v70, v71, v72) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v78 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v79 = a4.wrapping_add(v78);
							v80 = a5.wrapping_add(v78);
							v85 = (((v79.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v86 = (v85 != 0u32);
							if v86 {
								'b19: {
									v96 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v97 = (v96 != 0u32);
									if v97 {
										v112 = splat(if v97 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v53, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v113 = bsl_r(v53, v112, v70);
								v114 = (words1(v113)[first(&v53) & 15] != 0);
								v116 = bsl_r(v53, splat(if ((!v114)) { u32::MAX } else { 0 }), splat(if v86 { u32::MAX } else { 0 }));
								(v100, v101) = (v116, v113);
								break 'b18;
							} else {
								(v100, v101) = (splat(if v86 { u32::MAX } else { 0 }), v70);
								break 'b18;
							}
						}
						'b22: {
							v102 = v100;
							v103 = and_r(v53, v102);
							v104 = any(&v103);
							if v104 {
								v121 = v79.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v122 = (((v121 as u64)) as *const u32).read_unaligned();
								(((v121 as u64)) as *mut u32).write_unaligned(v122.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v127 = bic_r(v53, v102);
							if v104 {
								v129 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v44 as u64) as *const u8, (v129 as u64) as *mut u8, 176);
								v131 = bsl_r(v103, splat(1u32 as u32), v71);
								v132 = 1u32;
								v133 = bsl_r(v103, splat(v132 as u32), v72);
								(v136, v137) = (v133, v131);
								break 'b25;
							} else {
								(v136, v137) = (v72, v71);
								break 'b25;
							}
						}
						v138 = bsl_r(v127, splat(0u32 as u32), v136);
						v139 = (words1(v138)[first(&v53) & 15] as u32);
						idcc776b588feb149(cx, fp.wrapping_add(20480), v53, v79, a3, v139);
						if v54 {
							v142 = v69.wrapping_add(1u32);
							if v54 {
								if ((v142 < v43)) {
									(v69, v70, v71, v72) = (v142, v101, v137, v138);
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
		idc26627746cdbfcc(cx, fp.wrapping_add(20480), v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_source_count_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2c8fadfffbe33f49(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v36: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v64: u64;
	let mut v66: u64;
	let mut v74: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v121: R<1>;
	let mut v126: u64;
	let mut v127: u32;
	let mut v132: R<1>;
	let mut v137: u64;
	let mut v138: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: R<1>;
	let mut v146: u32;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: u32;
	let mut v156: u32;
	v7 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7680);
	v50 = (fp as u64).wrapping_add(13312);
	if2ba272eb9ff867c(cx, fp.wrapping_add(20480), v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v49 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = i328004bd387bf448(cx, fp.wrapping_add(27136), v58, v64);
				if ((v66 != 0u64)) {
					(((v66 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v74, v75, v76, v77) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v83 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v84 = a4.wrapping_add(v83);
							v85 = a5.wrapping_add(v83);
							v90 = (((v84.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v91 = (v90 != 0u32);
							if v91 {
								'b19: {
									v101 = (((v85.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v102 = (v101 != 0u32);
									if v102 {
										v117 = splat(if v102 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v113 = (((v85.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v115 = bsl_r(v58, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v118 = bsl_r(v58, v117, v75);
								v119 = (words1(v118)[first(&v58) & 15] != 0);
								v121 = bsl_r(v58, splat(if ((!v119)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
								(v105, v106) = (v121, v118);
								break 'b18;
							} else {
								(v105, v106) = (splat(if v91 { u32::MAX } else { 0 }), v75);
								break 'b18;
							}
						}
						'b22: {
							v107 = v105;
							v108 = and_r(v58, v107);
							v109 = any(&v108);
							if v109 {
								v126 = v84.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v127 = (((v126 as u64)) as *const u32).read_unaligned();
								(((v126 as u64)) as *mut u32).write_unaligned(v127.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v132 = bic_r(v58, v107);
							if v109 {
								v137 = a1.wrapping_add((((v74.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v138 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v49 as u64) as *const u8, (v138 as u64) as *mut u8, 176);
								v141 = (((v137.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v142 = ifb8ac3a607b61b54(cx, fp.wrapping_add(28672), v108, v138, v141);
								v144 = (((v142.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = bsl_r(v108, splat(v144 as u32), v76);
								v146 = v144;
								v147 = bsl_r(v108, splat(v146 as u32), v77);
								(v150, v151) = (v147, v145);
								break 'b25;
							} else {
								(v150, v151) = (v77, v76);
								break 'b25;
							}
						}
						v152 = bsl_r(v132, splat(0u32 as u32), v150);
						v153 = (words1(v152)[first(&v58) & 15] as u32);
						idcc776b588feb149(cx, fp.wrapping_add(20480), v58, v84, a3, v153);
						if v59 {
							v156 = v74.wrapping_add(1u32);
							if v59 {
								if ((v156 < v46)) {
									(v74, v75, v76, v77) = (v156, v106, v151, v152);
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
		idc26627746cdbfcc(cx, fp.wrapping_add(20480), v58, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_count_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2cd1707ba1761052(cx: Cx) {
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
	ia9be2716c408a3dd(cx, fp.wrapping_add(8192), v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ukl_stc_window`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2ce2546fbc5beeb3(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: u32) {
	let mut v3: R<1>;
	let mut v13: R<2>;
	let mut v17: R<1>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v23: u64;
	let mut v29: u64;
	let mut v27: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v39: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	'b3: {
		v3 = k;
		v13 = add64(splat64(a0 as u64), a1);
		v17 = lo::<1, 2>(and_r(add64(splat64(((a0 as u64)) as u64), a1), splat64(7u64 as u64)));
		v19 = sub64(v13, cat_w(v17, R([vdupq_n_u32(0); 1])));
		v20 = mul_r(v17, splat(8u32 as u32));
		if ((a3 >= 64u32)) {
			v23 = (!0u64);
			v29 = v23;
			break 'b3;
		} else {
			v27 = 1u64.wrapping_shl(((a3 as u64)) as u32).wrapping_sub(1u64);
			v29 = v27;
			break 'b3;
		}
	}
	v30 = and_r(a2, splat64(v29 as u64));
	v31 = lda_u64(v19, v3);
	v32 = cat_w(v20, R([vdupq_n_u32(0); 1]));
	v35 = and_r(v31, mvn_r(shlv64(splat64(v29 as u64), and_r(lo::<1, 2>(v32), splat(63)))));
	sta_u64(v19, v3, orr_r(v35, shlv64(v30, and_r(lo::<1, 2>(v32), splat(63)))));
	v39 = cne_r(v20, splat(0u32 as u32));
	v43 = and_r(v39, cgt_r(add_r(v20, splat(a3 as u32)), splat(64u32 as u32)));
	v44 = and_r(v3, v43);
	v45 = any(&v44);
	if v45 {
		v47 = sub_r(splat(64u32 as u32), v20);
		v48 = add64(v19, splat64(8u64 as u64));
		v49 = lda_u64(v48, v44);
		v50 = cat_w(v47, R([vdupq_n_u32(0); 1]));
		v53 = and_r(v49, mvn_r(shrv64(splat64(v29 as u64), and_r(lo::<1, 2>(v50), splat(63)))));
		sta_u64(v48, v44, orr_r(v53, shrv64(v30, and_r(lo::<1, 2>(v50), splat(63)))));
		return ;
	} else {
		return ;
	}
}

/// `sk_register`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2cf644820b36daa4(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v10: u8;
	let mut v12: R<1>;
	let mut v13: u32;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v19: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v36: u32;
	let mut v33: R<1>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v10 = 0u8;
	(v12, v13, v14, v15) = (v1, 32u32, splat(v10 as u32), v5);
	'l1: loop {
		'b6: {
			v16 = a0.wrapping_add(51536u64);
			v19 = sub_r(add_r(mul_r(a1, splat(32u32 as u32)), splat(v13 as u32)), splat(1u32 as u32));
			v23 = ld_u32(base_on(&v12, 0u64.wrapping_add((v16 as u64))), ix_on(v12, v19), 4);
			v25 = cgt_r(v23, splat(0u32 as u32));
			v26 = and_r(v12, v25);
			v28 = bsl_r(v26, splat(((v13 as u8)) as u32), v14);
			v29 = orr_r(v15, v26);
			v30 = bic_r(v12, v29);
			v31 = any(&v30);
			if v31 {
				v36 = v13.wrapping_sub(1u32);
				if v31 {
					if ((v36 > 0u32)) {
						(v12, v13, v14, v15) = (v30, v36, v28, v29);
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
		v33 = bic_r(v1, v29);
		return bsl_r(v33, splat(0u8 as u32), v28);
	}
}

/// `layer_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2d34457fe18b1ecb(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v6: R<1>;
	let mut v11: i64;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v23: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v46: R<2>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v83: R<2>;
	let mut v85: R<1>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v93: R<2>;
	let mut v95: R<1>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	'b5: {
		v2 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v11 = 0i64;
		v16 = (l64(a0)[first(&v2) & 15] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v23 = lda_u64(add64(a0, splat64(72u64 as u64)), v2);
				v25 = ne64(v23, splat64(0u64 as u64));
				v26 = and_r(v2, v25);
				v27 = any(&v26);
				if v27 {
					{ let a = l64(v23); let xs = words1(splat(1u32 as u32)); let ys = [0; 16]; let b = bits(&v26); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					break 'b6;
				} else {
					break 'b6;
				}
			}
			'b9: {
				v37 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v2), R([vdupq_n_u32(0); 1]));
				v38 = v37;
				v39 = and_r(v2, v38);
				v40 = any(&v39);
				if v40 {
					v42 = lda_u64(a0, v39);
					v44 = lda_u32(add64(a0, splat64(44u64 as u64)), v39);
					v46 = ibf86343aaae0c354(cx, fp.wrapping_add(3584), v39, v42, sub_r(a1, v44), a2);
					(v49, v50) = (v39, v46);
					break 'b9;
				} else {
					(v49, v50) = (v6, splat64(v11 as u64));
					break 'b9;
				}
			}
			v51 = bic_r(v2, v49);
			v52 = any(&v51);
			if v52 {
				'b14: {
					v54 = add64(a0, splat64(32u64 as u64));
					v55 = lda_u64(v54, v51);
					v57 = eq64(v55, splat64(0u64 as u64));
					v58 = and_r(v51, v57);
					v59 = any(&v58);
					if v59 {
						v62 = lda_u64(a0, v58);
						v63 = i904d372a958335b7(cx, fp.wrapping_add(5120), v58, v62, 0u32, a1, a2, 0u64);
						v65 = bsl_w(v58, v63, v50);
						v66 = orr_r(v49, v58);
						(v69, v70) = (v66, v65);
						break 'b14;
					} else {
						(v69, v70) = (v49, v50);
						break 'b14;
					}
				}
				v71 = bic_r(v51, v69);
				v72 = any(&v71);
				if v72 {
					'b19: {
						v75 = lda_u32(add64(a0, splat64(40u64 as u64)), v71);
						v77 = ceq_r(v75, splat(2u32 as u32));
						v78 = and_r(v71, v77);
						v79 = bic_r(v71, v77);
						v80 = any(&v78);
						if v80 {
							v83 = lda_u64(v54, v78);
							v85 = lda_u32(add64(a0, splat64(44u64 as u64)), v78);
							v87 = i7320259feccc3f8f(cx, fp.wrapping_add(3584), v78, v83, sub_r(a1, v85), a2);
							v90 = v87;
							break 'b19;
						} else {
							v90 = splat64(v11 as u64);
							break 'b19;
						}
					}
					'b22: {
						v91 = any(&v79);
						if v91 {
							v93 = lda_u64(v54, v79);
							v95 = lda_u32(add64(a0, splat64(44u64 as u64)), v79);
							v97 = i829caf481eb20735(cx, fp.wrapping_add(3584), v79, v93, sub_r(a1, v95), a2);
							v98 = bsl_w(v79, v97, v90);
							v101 = v98;
							break 'b22;
						} else {
							v101 = v90;
							break 'b22;
						}
					}
					v102 = bsl_w(v71, v101, v70);
					v31 = v102;
					break 'b5;
				} else {
					v31 = v70;
					break 'b5;
				}
			} else {
				v31 = v50;
				break 'b5;
			}
		} else {
			v29 = i332d1f0c8b34639f(cx, fp.wrapping_add(0), v2, v16, a1, a2);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

/// `rr_counted`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2d4ef1a7d64f7c24(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	'b3: {
		v0 = k;
		v7 = i37d6c4c24989fafc(cx, fp.wrapping_add(2048), v0, a0, a1);
		v10 = ceq_r(cne_r(and_r(v7, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
		v11 = v10;
		v12 = and_r(v0, v11);
		v13 = any(&v12);
		if v13 {
			v15 = i37d6c4c24989fafc(cx, fp.wrapping_add(2048), v12, a0, a1);
			v18 = bsl_r(v12, clt_r(and_r(v15, splat(65535u32 as u32)), splat(51u32 as u32)), v10);
			v21 = v18;
			break 'b3;
		} else {
			v21 = v10;
			break 'b3;
		}
	}
	return v21;
}

/// `merge_sort_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2d6cd12c2a41101b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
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
	let mut v90: R<1>;
	let mut v95: u32;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v102: u64;
	let mut v103: u64;
	let mut v105: u64;
	let mut v109: u32;
	let mut v110: u64;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: u64;
	let mut v115: u64;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: R<1>;
	let mut v125: R<1>;
	v5 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7936);
	v51 = (fp as u64).wrapping_add(13568);
	if2ba272eb9ff867c(cx, fp.wrapping_add(38400), v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (fp as u64).wrapping_add(55296);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v56 = ibe6d247a837ab50d(cx, fp.wrapping_add(38400), v5, a5, a3, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v60 = iac6657bd4d719089(cx, fp.wrapping_add(38400), v5, a5, a3, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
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
			v90 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(16u32) as u32), a28);
			v95 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v90, splat(v95 as u32));
			v98 = and_r(v5, v97);
			v99 = bic_r(v5, v98);
			v100 = any(&v99);
			if v100 {
				v102 = (fp as u64).wrapping_add(19968);
				v103 = (fp as u64).wrapping_add(26624);
				iebc0905816ff92cb(cx, fp.wrapping_add(38400), v99, v50, v64, v67, false);
				v105 = (fp as u64).wrapping_add(57856);
				core::ptr::copy((v105 as u64) as *const u8, (v103 as u64) as *mut u8, 208);
				core::ptr::copy((v103 as u64) as *const u8, (v102 as u64) as *mut u8, 208);
				v109 = (((v103.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
				v110 = v64.wrapping_add(4u64);
				v111 = (((v110 as u64)) as *const u32).read_unaligned();
				v112 = ifb8ac3a607b61b54(cx, fp.wrapping_add(38400), v99, v50, v111);
				v113 = (fp as u64).wrapping_add(35328);
				ib6f89b729b1e0310(cx, fp.wrapping_add(38400), v99, v112, v109);
				v115 = (fp as u64).wrapping_add(41472);
				core::ptr::copy((v115 as u64) as *const u8, (v113 as u64) as *mut u8, 64);
				v118 = (((v113.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
				v120 = (((v113.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v121 = (((v110 as u64)) as *const u32).read_unaligned();
				v122 = ifb8ac3a607b61b54(cx, fp.wrapping_add(38400), v99, v50, v121);
				v123 = i3ef6077db3bb2195(cx, fp.wrapping_add(38400), v99, v102, v109, v90);
				v125 = add_r(splat(v120 as u32), mul_r(splat(4u32 as u32), v123));
				stg_u32_o((0u64.wrapping_add((v118 as u64))) as *mut u8, v125, 1, v99, v90);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `src_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2dae21bad9d5a594(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v7: i64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v64: u64;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v7 = 0i64;
		v9 = add64(a0, splat64(176u64 as u64));
		v10 = lda_u64(v9, v1);
		v12 = ne64(v10, splat64(0u64 as u64));
		v13 = and_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v16 = lda_u64(v9, v13);
			v17 = ibf86343aaae0c354(cx, fp.wrapping_add(13312), v13, v16, a1, a2);
			(v20, v21) = (v13, v17);
			break 'b3;
		} else {
			(v20, v21) = (v6, splat64(v7 as u64));
			break 'b3;
		}
	}
	'b8: {
		v22 = bic_r(v1, v20);
		v23 = any(&v22);
		if v23 {
			'b9: {
				v25 = fla((fp as u64).wrapping_add(7680), 80);
				v26 = fla((fp as u64).wrapping_add(7168), 4);
				v64 = (fp as u64).wrapping_add(7168);
				v27 = fla((fp as u64).wrapping_add(7424), 1);
				v28 = fla((fp as u64).wrapping_add(10240), 80);
				i35bf1f4cc3c64868(cx, fp.wrapping_add(13312), v22, a0, a1, v64, v27);
				v30 = fla((fp as u64).wrapping_add(29184), 80);
				cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(29184), &v22, 80);
				cpyb((fp as u64).wrapping_add(7680), (fp as u64).wrapping_add(10240), &v22, 80);
				v33 = cne_r(ld_u8(((fp as u64).wrapping_add(7424)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 1]));
				v34 = v33;
				v35 = and_r(v22, v34);
				v36 = bic_r(v22, v34);
				v37 = any(&v35);
				if v37 {
					v43 = lda_u32(add64(a0, splat64(192u64 as u64)), v35);
					v44 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(16 * r))));
					v45 = i8a1ebfe65fe2c5bf(cx, fp.wrapping_add(23040), v35, a0, v43, v44);
					v46 = fla((fp as u64).wrapping_add(19712), 80);
					i13449615d9048c8f(cx, fp.wrapping_add(23040), v35, a0, v45);
					v48 = fla((fp as u64).wrapping_add(31744), 80);
					cpyb((fp as u64).wrapping_add(19712), (fp as u64).wrapping_add(31744), &v35, 80);
					v50 = i2d34457fe18b1ecb(cx, fp.wrapping_add(23040), v35, v46, v44, a2);
					v53 = v50;
					break 'b9;
				} else {
					v53 = splat64(v7 as u64);
					break 'b9;
				}
			}
			'b12: {
				v54 = any(&v36);
				if v54 {
					v56 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(7168)).wrapping_add(0) as *const u32).add(16 * r))));
					v57 = i2d34457fe18b1ecb(cx, fp.wrapping_add(13312), v36, v25, v56, a2);
					v58 = bsl_w(v36, v57, v53);
					v61 = v58;
					break 'b12;
				} else {
					v61 = v53;
					break 'b12;
				}
			}
			v62 = bsl_w(v22, v61, v21);
			v40 = v62;
			break 'b8;
		} else {
			v40 = v21;
			break 'b8;
		}
	}
	return v40;
}

/// `house_clear`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2db7b2781996ec12(cx: Cx) {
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
	i5381f83bc66db631(cx, fp.wrapping_add(8192), v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `seq_b`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2dceac7d7ed54ae3(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) {
	let mut v0: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	v0 = k;
	v26 = ceq_r(a2, splat(0u32 as u32));
	v27 = bic_r(v0, v26);
	v28 = bsl_r(v27, splat(4u32 as u32), splat(3u32 as u32));
	v29 = lda_u64(a0, v0);
	v31 = lda_u32(add64(a0, splat64(68u64 as u64)), v0);
	v32 = add_r(v31, a1);
	v34 = lda_u32(add64(a0, splat64(40u64 as u64)), v0);
	v36 = lda_u32(add64(a0, splat64(96u64 as u64)), v0);
	v46 = lda_u32_o(add64(v29, cat_w(add_r(add_r(v34, mul_r(add_r(mul_r(add_r(mul_r(v32, v36), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
	v47 = add_r(v46, a2);
	v49 = lda_u32(add64(a0, splat64(44u64 as u64)), v0);
	v51 = add_r(mul_r(splat(2u32 as u32), a1), a2);
	v53 = lda_u32(add64(a0, splat64(92u64 as u64)), v0);
	v57 = add_r(v49, mul_r(add_r(mul_r(v51, v53), splat(0u32 as u32)), splat(64u32 as u32)));
	v58 = fla((fp as u64).wrapping_add(5120), 32);
	stj_u32(v0, v28, |j| (((fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, a1, |j| (((fp as u64).wrapping_add(5120).wrapping_add(4u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, a2, |j| (((fp as u64).wrapping_add(5120).wrapping_add(8u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, a1, |j| (((fp as u64).wrapping_add(5120).wrapping_add(12u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add(16u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, v47, |j| (((fp as u64).wrapping_add(5120).wrapping_add(20u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, v57, |j| (((fp as u64).wrapping_add(5120).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, splat(64u32 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	return ;
}

/// `packed_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2de9965d6213caa5(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v5: R<1>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v15: i64;
	let mut v25: i64;
	let mut v17: u64;
	let mut v18: i64;
	let mut v20: i64;
	let mut v22: u32;
	let mut v27: i64;
	let mut v30: i64;
	let mut v31: i64;
	let mut v35: i64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v43: i64;
	'b3: {
		v5 = k;
		v10 = id338a49a2485fb8e(cx, fp.wrapping_add(2560), v5, a0, a2);
		v12 = (((v10.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 0u32)) {
			v15 = ic82e13069c66f9d9(cx, fp.wrapping_add(2560), v5, v10, a1);
			v25 = v15;
			break 'b3;
		} else {
			v17 = id338a49a2485fb8e(cx, fp.wrapping_add(2560), v5, a0, 0u32);
			v18 = ic82e13069c66f9d9(cx, fp.wrapping_add(2560), v5, v17, a1);
			v20 = i5e965338c0b00807(cx, fp.wrapping_add(2560), v5, v10.wrapping_add(8u64), a1);
			v22 = (((v10.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			if ((v22 == 0u32)) {
				v27 = v20.wrapping_add(v18);
				v25 = v27;
				break 'b3;
			} else {
				v30 = i5e965338c0b00807(cx, fp.wrapping_add(2560), v5, v10.wrapping_add(72u64), a1);
				v31 = (v22 as i64);
				v35 = v30.wrapping_add(((v18 & (((1i64 as i64).wrapping_shl(v31 as u32)).wrapping_sub((1i64 as i64))))));
				v38 = (v20.wrapping_add(v18.wrapping_shr(v31 as u32)) as u64);
				v40 = v38.wrapping_shl(((v22 as u64)) as u32);
				v43 = (((v40 | ((v35 as u64)))) as i64);
				v25 = v43;
				break 'b3;
			}
		}
	}
	return v25;
}

/// `merge_pscan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2df3e3aee778b12f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v7: R<1>;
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
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v105: R<1>;
	let mut v102: u32;
	let mut v103: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v109: u32;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v122: u64;
	let mut v123: u64;
	let mut v125: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: u64;
	let mut v136: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v145: u64;
	let mut v147: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v152: u64;
	let mut v119: R<1>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(8704);
	v54 = (fp as u64).wrapping_add(14336);
	if2ba272eb9ff867c(cx, fp.wrapping_add(46080), v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (fp as u64).wrapping_add(62976);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = ibe6d247a837ab50d(cx, fp.wrapping_add(46080), v7, a5, a3, a29);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = iac6657bd4d719089(cx, fp.wrapping_add(46080), v7, a5, a3, v59);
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
				v109 = (words1(bsl_r(v107, splat(0u32 as u32), splat(1u32 as u32)))[first(&v82) & 15] as u32);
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
			v122 = (fp as u64).wrapping_add(20992);
			v123 = (fp as u64).wrapping_add(27648);
			iebc0905816ff92cb(cx, fp.wrapping_add(46080), v7, v53, v67, v70, false);
			v125 = (fp as u64).wrapping_add(65536);
			core::ptr::copy((v125 as u64) as *const u8, (v123 as u64) as *mut u8, 208);
			core::ptr::copy((v123 as u64) as *const u8, (v122 as u64) as *mut u8, 208);
			v129 = (((v123.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
			v130 = (fp as u64).wrapping_add(34304);
			v131 = v67.wrapping_add(4u64);
			v132 = (((v131 as u64)) as *const u32).read_unaligned();
			v133 = ifb8ac3a607b61b54(cx, fp.wrapping_add(46080), v7, v53, v132);
			v134 = (fp as u64).wrapping_add(36352);
			ib6f89b729b1e0310(cx, fp.wrapping_add(46080), v7, v133, v129);
			v136 = (fp as u64).wrapping_add(49152);
			core::ptr::copy((v136 as u64) as *const u8, (v134 as u64) as *mut u8, 64);
			core::ptr::copy((v134 as u64) as *const u8, (v130 as u64) as *mut u8, 64);
			v139 = (((v131 as u64)) as *const u32).read_unaligned();
			v140 = ifb8ac3a607b61b54(cx, fp.wrapping_add(46080), v7, v53, v139);
			v141 = (fp as u64).wrapping_add(38656);
			v143 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v144 = ifb8ac3a607b61b54(cx, fp.wrapping_add(46080), v7, v53, v143);
			v145 = (fp as u64).wrapping_add(46080);
			core::ptr::copy((v130 as u64) as *const u8, (v145 as u64) as *mut u8, 64);
			v147 = (((v145 as u64)) as *const u64).read_unaligned();
			v149 = (((v147.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v150 = (fp as u64).wrapping_add(41984);
			i1d79a193ccc6d78c(cx, fp.wrapping_add(46080), v7, v144, v122, v149);
			v152 = (fp as u64).wrapping_add(71680);
			core::ptr::copy((v152 as u64) as *const u8, (v150 as u64) as *mut u8, 104);
			core::ptr::copy((v150 as u64) as *const u8, (v141 as u64) as *mut u8, 104);
			i0344dd32d18bca9c(cx, fp.wrapping_add(46080), v7, v130, v140, a30, a31, a27, v78);
			i30dbaeea8156a93b(cx, fp.wrapping_add(46080), v7, v130, v141, a30, a31, a28);
			return ;
		}
	}
}

/// `layer_kills`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2e134c2eecea5987(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v12: i64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v39: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v42: R<1>;
	let mut v48: bool;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v62: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v66: R<1>;
	let mut v82: R<2>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v90: R<1>;
	'b4: {
		v3 = k;
		v12 = 0i64;
		v18 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v22 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v23 = if733557ff1fddecf(cx, fp.wrapping_add(5120), v3, a0, a1);
		v25 = ceq_r(v23, splat(4294967295u32 as u32));
		v26 = and_r(v3, v25);
		v27 = bic_r(v3, v26);
		v28 = any(&v27);
		if v28 {
			v31 = (((v18.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v32 = ia7350fe3951f8fe6(cx, fp.wrapping_add(6656), v27, v20, 0u32, v23, splat(5u32 as u32), 0u64);
			v35 = add_r(splat(v31 as u32), (lo::<1, 2>(v32)));
			v36 = ia7350fe3951f8fe6(cx, fp.wrapping_add(6656), v27, v20, 0u32, v23, splat(3u32 as u32), 0u64);
			v39 = add_r(v35, (lo::<1, 2>(v36)));
			(v44, v45, v46, v47) = (v27, v35, v39, splat64(v12 as u64));
			'l3: loop {
				'b9: {
					v48 = any(&v44);
					if v48 {
						v56 = clt_r(v45, v46);
						v57 = and_r(v44, v56);
						v58 = any(&v57);
						if v58 {
							'b14: {
								v62 = R(core::array::from_fn(|r| vshlq_u32(add_r(v45, v46).0[r], vdupq_n_s32(-1))));
								if ((v22 != 0u64)) {
									{ let b = bits(&v57); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v22 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
									break 'b14;
								} else {
									break 'b14;
								}
							}
							v69 = ia7350fe3951f8fe6(cx, fp.wrapping_add(6656), v57, v18, 0u32, v62, splat(1u32 as u32), 0u64);
							v71 = bsl_w(v57, v69, v47);
							v74 = clt_r((lo::<1, 2>(v71)), a2);
							v75 = and_r(v57, v74);
							v76 = bic_r(v57, v74);
							v78 = bsl_r(v75, add_r(v62, splat(1u32 as u32)), v45);
							v79 = bsl_r(v76, v62, v46);
							v80 = bic_r(v57, v26);
							(v44, v45, v46, v47) = (v80, v78, v79, v71);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				'b15: {
					v50 = clt_r(v45, v39);
					v51 = v50;
					v52 = and_r(v27, v51);
					v53 = any(&v52);
					if v53 {
						v82 = ia7350fe3951f8fe6(cx, fp.wrapping_add(6656), v52, v18, 0u32, v45, splat(1u32 as u32), 0u64);
						v86 = bsl_r(v52, ceq_r((lo::<1, 2>(v82)), a2), v50);
						v89 = v86;
						break 'b15;
					} else {
						v89 = v50;
						break 'b15;
					}
				}
				v90 = bsl_r(v27, v89, splat(if false { u32::MAX } else { 0 }));
				v42 = v90;
				break 'b4;
			}
		} else {
			v42 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v42;
}

/// `phase_sketch`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2e5e054430da3629(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<1>, a5: u32, a6: u64, a7: u64, a8: u64) {
	let mut v6: R<1>;
	let mut v26: u32;
	let mut v30: u64;
	let mut v33: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v40: u32;
	let mut v41: u32;
	let mut v43: i64;
	let mut v46: i32;
	let mut v50: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v59: u32;
	let mut v60: u64;
	let mut v61: u32;
	let mut v64: u32;
	let mut v67: u64;
	let mut v68: u32;
	let mut v62: bool;
	let mut v73: i64;
	let mut v76: i32;
	let mut v80: u32;
	let mut v81: u32;
	let mut v82: u32;
	let mut v90: u64;
	let mut v91: u32;
	let mut v93: u64;
	let mut v94: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v112: bool;
	let mut v113: bool;
	let mut v104: u64;
	let mut v106: u64;
	let mut v110: R<1>;
	let mut v123: u64;
	let mut v124: u32;
	let mut v125: u32;
	let mut v131: u32;
	let mut v135: R<1>;
	let mut v137: u32;
	let mut v140: i64;
	let mut v143: i32;
	let mut v147: u32;
	let mut v149: u32;
	let mut v150: u32;
	'b5: {
		v6 = k;
		v26 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v30 = a2.wrapping_add(((((383u32 & ((!63u32)))) as u64)));
		v33 = v30.wrapping_add(((a3.wrapping_mul(84352u32) as u64)));
		if ((v26 != 4294967295u32)) {
			v36 = ifb8ac3a607b61b54(cx, fp.wrapping_add(18944), v6, a0, v26);
			v38 = (((v36.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
			v40 = ((v38 as u32)).wrapping_add(216u32);
			v41 = (!0u32);
			v43 = (((v40 & v41)) as i64);
			v46 = (((v36.wrapping_add(((v40 as u64))) as u64)) as *const i32).read_unaligned();
			v50 = (v43.wrapping_add((((v46 as i64)).wrapping_mul((1i64 as i64)))) as u32);
			v54 = (((v36.wrapping_add(((v40.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v55 = 8u32.wrapping_mul(a3);
			if ((v54 > v55)) {
				v64 = v50.wrapping_add(v55);
				v67 = v36.wrapping_add(((v64.wrapping_add(4u32) as u64)));
				v68 = (((v67 as u64)) as *const u32).read_unaligned();
				if ((v68 > 0u32)) {
					v73 = (((v64 & v41)) as i64);
					v76 = (((v36.wrapping_add(((v64 as u64))) as u64)) as *const i32).read_unaligned();
					v80 = (v73.wrapping_add((((v76 as i64)).wrapping_mul((1i64 as i64)))) as u32);
					v81 = (((v67 as u64)) as *const u32).read_unaligned();
					v82 = v80.wrapping_add(v81);
					(v59, v60, v61) = (v80, v36, v82);
					break 'b5;
				} else {
					(v59, v60, v61) = (4294967295u32, v36, 0u32);
					break 'b5;
				}
			} else {
				(v59, v60, v61) = (4294967295u32, v36, 0u32);
				break 'b5;
			}
		} else {
			(v59, v60, v61) = (4294967295u32, 0u64, 0u32);
			break 'b5;
		}
	}
	'b10: {
		v62 = (v59 != 4294967295u32);
		if v62 {
			ieb4c3b512b752851(cx, fp.wrapping_add(18944), v6, v33, v60, v59, v61, a4, a5);
			break 'b10;
		} else {
			break 'b10;
		}
	}
	'b15: {
		v90 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
		v91 = (v90 as u32);
		v93 = (((a1.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		v94 = (v93 as u32);
		v96 = ceq_r(a4, splat(0u32 as u32));
		v97 = and_r(v6, v96);
		v98 = any(&v97);
		if v98 {
			if4da59fd5760bac9(cx, fp.wrapping_add(18944), v97, v33);
			if v62 {
				'b20: {
					v112 = i365064a8088c604f(cx, fp.wrapping_add(20992), v97, v33, v60, v59, v61, true);
					v113 = (!v112);
					if v113 {
						if4da59fd5760bac9(cx, fp.wrapping_add(20992), v97, v33);
						break 'b20;
					} else {
						break 'b20;
					}
				}
				if v113 {
					if4da59fd5760bac9(cx, fp.wrapping_add(18944), v97, v33);
					break 'b15;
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
	'b21: {
		v104 = (fp as u64).wrapping_add(10240);
		i01b005a650a63131(cx, fp.wrapping_add(18944), v6, a0, a1);
		v106 = (fp as u64).wrapping_add(35840);
		core::ptr::copy((v106 as u64) as *const u8, (v104 as u64) as *mut u8, 240);
		i6a0b783d137dd935(cx, fp.wrapping_add(18944), v6, v33, v104, a3, a4, a5, a6);
		id243503cccaab85d(cx, fp.wrapping_add(18944), v6, v33, a0, v26, a1, v94, a3, a4, a5, a6);
		v110 = iace03b2f3c044453(cx, fp.wrapping_add(18944), v6, v33, 0u64, 0u32, a4, a5, a6);
		if v98 {
			v123 = a7.wrapping_add(0u64);
			v124 = (words1(v110)[first(&v97) & 15] as u32);
			v125 = i3cef824001b0a63d(cx, fp.wrapping_add(18944), v97, a8, 1u32, v124, 8u32);
			(((v123 as u64)) as *mut u32).write_unaligned(v125);
			break 'b21;
		} else {
			break 'b21;
		}
	}
	v131 = (((a7.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	if ((v131 == 4294967295u32)) {
		return ;
	} else {
		v135 = iace03b2f3c044453(cx, fp.wrapping_add(18944), v6, v33, a1, v131, a4, a5, a6);
		if v98 {
			v137 = v91.wrapping_add(216u32);
			v140 = (((v137 & ((!0u32)))) as i64);
			v143 = (((a1.wrapping_add(((v137 as u64))) as u64)) as *const i32).read_unaligned();
			v147 = (v140.wrapping_add((((v143 as i64)).wrapping_mul((1i64 as i64)))) as u32);
			v149 = v147.wrapping_add(8u32.wrapping_mul(a3));
			v150 = (words1(v110)[first(&v97) & 15] as u32);
			ieb0199ee0caafbe6(cx, fp.wrapping_add(18944), v97, a1, v149, splat(v131 as u32), splat(v150 as u32), 1u32);
			return ;
		} else {
			return ;
		}
	}
}


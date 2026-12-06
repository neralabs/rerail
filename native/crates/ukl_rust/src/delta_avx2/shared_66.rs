//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `unheld_one`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea4d6fbda1519cd5(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u64, a4: u32, a5: u32, a6: u64, a7: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v13: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v29: u32;
	let mut v31: u32;
	let mut v35: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v66: u64;
	let mut v67: R<1>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v101: R<1>;
	let mut v103: u32;
	let mut v107: u32;
	let mut v109: u64;
	let mut v110: R<1>;
	let mut v114: R<2>;
	let mut v115: i32;
	let mut v104: R<2>;
	let mut v124: u32;
	'b5: {
		v4 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v20 = i694b1ec482453e3a(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, a1, a2);
		v22 = ceq_r(v20, R([vdupq_n_u32(0); 1]));
		v23 = and_r(v4, v22);
		v24 = bic_r(v4, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v27 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v24, a0, a1, a2, a5);
				v29 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v31 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v29 < v31)) {
					(v39, v40, v41, v42, v43, v44) = (v24, splat(0u32 as u32), splat(v29 as u32), splat(0u32 as u32), v23, v13);
					break 'b6;
				} else {
					(v39, v40, v41, v42, v43, v44) = (v24, splat(0u32 as u32), splat(v31 as u32), splat(0u32 as u32), v23, v13);
					break 'b6;
				}
			}
			'l6: loop {
				'b11: {
					v45 = any(&v39);
					if v45 {
						v51 = clt_r(v40, v41);
						v52 = and_r(v39, v51);
						v53 = any(&v52);
						if v53 {
							'b16: {
								v57 = R(core::array::from_fn(|r| vshlq_u32(add_r(v40, v41).0[r], vdupq_n_s32(-1))));
								v58 = idf0392501011c1ba(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v52, a3, v57, 0u32);
								v60 = eq64(v58, v27);
								v61 = and_r(v52, v60);
								v62 = any(&v61);
								if v62 {
									v66 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v67 = mul_r(splat(4u32 as u32), v57);
									v72 = ld_u32((0u64.wrapping_add((v66 as u64)).wrapping_add((a3 as u64))) as *const u8, ix_on(v61, v67), 1);
									v74 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v72.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v75 = and_r(v61, v74);
									v76 = bsl_r(v75, splat(0u32 as u32), v42);
									v77 = orr_r(v43, v75);
									v78 = bic_r(v61, v44);
									v79 = bic_r(v78, v77);
									v80 = orr_r(v44, v79);
									(v83, v84, v85) = (v80, v77, v76);
									break 'b16;
								} else {
									(v83, v84, v85) = (v44, v43, v42);
									break 'b16;
								}
							}
							v86 = bic_r(v52, v83);
							v87 = bic_r(v86, v84);
							v89 = lt64s(v58, v27);
							v90 = and_r(v87, v89);
							v91 = bic_r(v87, v89);
							v93 = bsl_r(v90, add_r(v57, splat(1u32 as u32)), v40);
							v94 = bsl_r(v91, v57, v41);
							(v39, v40, v41, v42, v43, v44) = (v87, v93, v94, v85, v84, v83);
							continue 'l6;
						} else {
							break 'b11;
						}
					} else {
						break 'b11;
					}
				}
				v47 = bic_r(v24, v43);
				v48 = any(&v47);
				if v48 {
					'b21: {
						if ((a6 != 0u64)) {
							'b24: {
								if v48 {
									if ((0u32 < a4)) {
										v103 = 0u32;
										'l25: loop {
											v104 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v47, a0, a1, a2, v103);
											i22d6af6622e0b950(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v47, a6, a7, v103, v104);
											if v48 {
												v124 = v103.wrapping_add(1u32);
												if v48 {
													if ((v124 < a4)) {
														v103 = v124;
														continue 'l25;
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
							v107 = ((-1i64 as i32) as u32);
							v109 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v110 = mul_r(splat(4u32 as u32), a7);
							v114 = add64(splat64(a6 as u64), add64(splat64(v109 as u64), cat_w(v110, R([vdupq_n_u32(0); 1]))));
							v115 = (v107 as i32);
							{ let i = words1(v110); stj_u32(v47, splat(v115 as u32), |j| ((0u64.wrapping_add((v109 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							i934d7ae62d1de20a(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v47, a6, a7, v115);
							break 'b21;
						} else {
							break 'b21;
						}
					}
					v101 = bsl_r(v47, splat(1u32 as u32), v42);
					v35 = v101;
					break 'b5;
				} else {
					v35 = v42;
					break 'b5;
				}
			}
		} else {
			v35 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v35;
}

/// `phase_seal`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea823543ca11e33f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64) {
	let mut v15: R<1>;
	let mut v27: u64;
	let mut v29: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: bool;
	let mut v36: u64;
	let mut v38: u64;
	let mut v40: u32;
	let mut v42: u64;
	let mut v48: u32;
	let mut v53: u64;
	let mut v55: u64;
	let mut v61: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v68: u64;
	let mut v72: u32;
	let mut v73: u32;
	let mut v76: u64;
	let mut v78: u64;
	let mut v81: u64;
	let mut v90: u64;
	let mut v93: u64;
	let mut v95: u32;
	let mut v98: u64;
	let mut v101: u64;
	let mut v104: u64;
	let mut v107: u32;
	let mut v110: u32;
	let mut v113: u64;
	let mut v115: u32;
	let mut v117: u32;
	let mut v122: u32;
	'b5: {
		v15 = k;
		v27 = (((a1 as u64)) as *const u64).read_unaligned();
		v29 = (((a0.wrapping_add(208u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v33 = (((v27.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v34 = (v33 == 0u32);
		if v34 {
			'b6: {
				v36 = (cx.fp as u64).wrapping_add(10240);
				ib89871481d1d4053(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v15, a0, a2);
				v38 = (cx.fp as u64).wrapping_add(36352);
				core::ptr::copy((v38 as u64) as *const u8, (v36 as u64) as *mut u8, 248);
				v40 = i6501c27f84d4eb11(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v15, v36);
				v42 = (((a2.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
				v48 = (((a2.wrapping_add(((((((v42 as u32)).wrapping_add(40u32)).wrapping_add(0u32)) as u64))) as u64)) as *const u32).read_unaligned();
				(((a2.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(v40);
				(((a2.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(v48);
				v53 = a2.wrapping_add(368u64);
				v55 = (((a2.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
				v61 = (((a2.wrapping_add(((((((v55 as u32)).wrapping_add(40u32)).wrapping_add(0u32)) as u64))) as u64)) as *const u32).read_unaligned();
				(((v53 as u64)) as *mut u32).write_unaligned(v61);
				v63 = a2.wrapping_add(376u64);
				v64 = v27.wrapping_add(40u64);
				v65 = (((v64 as u64)) as *const u64).read_unaligned();
				(((v63 as u64)) as *mut u64).write_unaligned(v65);
				v67 = a2.wrapping_add(384u64);
				v68 = (((v64 as u64)) as *const u64).read_unaligned();
				if ((v29 != 4294967295u32)) {
					v76 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v15, a0, v29);
					v78 = (((v76.wrapping_add(384u64) as u64)) as *const u64).read_unaligned();
					v81 = v78;
					break 'b6;
				} else {
					v81 = 0u64;
					break 'b6;
				}
			}
			(((v67 as u64)) as *mut u64).write_unaligned(v68.wrapping_add(v81));
			(((a2.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(2u32);
			(v72, v73) = (v40, v48);
			break 'b5;
		} else {
			(v72, v73) = (0u32, 0u32);
			break 'b5;
		}
	}
	if ((a3 == 0u64)) {
		return ;
	} else {
		'b11: {
			(((a3.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(56u64);
			v90 = a3.wrapping_add(328u64);
			(((v90 as u64)) as *mut u64).write_unaligned(((v33 as u64)));
			v93 = a3.wrapping_add(336u64);
			v95 = (((v27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			(((v93 as u64)) as *mut u64).write_unaligned(((v95 as u64)));
			v98 = a3.wrapping_add(344u64);
			(((v98 as u64)) as *mut u64).write_unaligned(((v72 as u64)));
			v101 = a3.wrapping_add(352u64);
			(((v101 as u64)) as *mut u64).write_unaligned(((v73 as u64)));
			v104 = a3.wrapping_add(360u64);
			if v34 {
				v107 = i713bb9077c662ad4(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v15, a0, v29, v72.wrapping_add(v73));
				v110 = v107;
				break 'b11;
			} else {
				v110 = 0u32;
				break 'b11;
			}
		}
		'b14: {
			(((v104 as u64)) as *mut u64).write_unaligned(((v110 as u64)));
			v113 = a3.wrapping_add(368u64);
			v115 = (((v31.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v117 = (((v31.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v115 < v117)) {
				v122 = v115;
				break 'b14;
			} else {
				v122 = v117;
				break 'b14;
			}
		}
		(((v113 as u64)) as *mut u64).write_unaligned(((v122 as u64)));
		return ;
	}
}

/// `ch_counted`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea862422837b04ec(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> bool {
	let mut v2: R<1>;
	let mut v7: R<1>;
	let mut v16: bool;
	let mut v18: u32;
	let mut v22: u32;
	let mut v23: bool;
	let mut v28: u32;
	let mut v29: bool;
	let mut v32: bool;
	let mut v38: bool;
	let mut v40: u32;
	let mut v41: R<1>;
	let mut v42: bool;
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
		v16 = false;
		v18 = 2784u32.wrapping_add(16u32.wrapping_mul(a3));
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
					(v40, v41, v42, v43) = (0u32, v7, false, v16);
					'l9: loop {
						'b13: {
							v45 = 2784u32.wrapping_add(16u32.wrapping_mul(v40));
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
								(v60, v61, v62) = (v41, v42, v43);
								break 'b16;
							} else {
								v79 = (((a0.wrapping_add(((v45 as u64))) as u64)) as *const u32).read_unaligned();
								v84 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v79)) as u64))) as u64)) as *const u32).read_unaligned();
								v88 = (((a0.wrapping_add(((v84.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
								v91 = (((a0.wrapping_add(((v18 as u64))) as u64)) as *const u32).read_unaligned();
								v96 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v91)) as u64))) as u64)) as *const u32).read_unaligned();
								v100 = (((a0.wrapping_add(((v96.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
								if ((v88 != v100)) {
									(v60, v61, v62) = (v41, v42, v43);
									break 'b16;
								} else {
									v106 = a0.wrapping_add(((v45.wrapping_add(8u32) as u64)));
									v107 = (((v106 as u64)) as *const u32).read_unaligned();
									if ((((v107 & 2u32)) != 0u32)) {
										v111 = orr_r(v41, v2);
										(v60, v61, v62) = (v111, v42, false);
										break 'b16;
									} else {
										v113 = (((v106 as u64)) as *const u32).read_unaligned();
										if ((((v113 & 1u32)) != 0u32)) {
											(v60, v61, v62) = (v41, true, v43);
											break 'b16;
										} else {
											(v60, v61, v62) = (v41, v42, v43);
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
									(v40, v41, v42, v43) = (v119, v60, v61, v62);
									continue 'l9;
								} else {
									(v52, v53, v54) = (v60, v61, v62);
									break 'b10;
								}
							} else {
								(v52, v53, v54) = (v60, v61, v62);
								break 'b10;
							}
						} else {
							(v52, v53, v54) = (v60, v61, v62);
							break 'b10;
						}
					}
				} else {
					(v52, v53, v54) = (v7, false, v16);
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

/// `wv_below`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iea935e9e94cf5ffc(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>) {
	let mut v1: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v54: R<2>;
	'b3: {
		v1 = k;
		v16 = cne_r(a3, splat(4294967295u32 as u32));
		v17 = v16;
		v18 = and_r(v1, v17);
		v19 = any(&v18);
		if v19 {
			v21 = add64(a0, splat64(208u64 as u64));
			v22 = fla((cx.fp as u64).wrapping_add(10752), 56);
			cpy(at((cx.fp as u64).wrapping_add(10752), iota(0), 56), l64(v21), &v18, 56);
			v24 = fla((cx.fp as u64).wrapping_add(10804), 56);
			v25 = ld_u32(((cx.fp as u64).wrapping_add(10804)) as *const u8, iota(0), 56);
			v26 = ceq_r(v25, splat(4u32 as u32));
			v27 = v26;
			v28 = and_r(v18, v27);
			v29 = fla((cx.fp as u64).wrapping_add(10796), 56);
			v30 = ld_u32(((cx.fp as u64).wrapping_add(10796)) as *const u8, iota(0), 56);
			v33 = bsl_r(v18, and_r(v26, ceq_r(v30, splat(1u32 as u32))), v16);
			v36 = v33;
			break 'b3;
		} else {
			v36 = v16;
			break 'b3;
		}
	}
	v37 = v36;
	v38 = and_r(v1, v37);
	v39 = any(&v38);
	if v39 {
		v42 = lda_u64(add64(a0, splat64(184u64 as u64)), v38);
		v49 = lda_u32(add64(v42, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v38);
		v50 = sub_r(v49, splat(1u32 as u32));
		v52 = lda_u32(add64(a0, splat64(256u64 as u64)), v38);
		v54 = add64(cat_w(v52, R([vdupq_n_u32(0); 1])), splat64((1i64 as i64) as u64));
		sta_u32(add64(a1, splat64(352u64 as u64)), v38, v50);
		sta_u64(add64(a1, splat64(360u64 as u64)), v38, v54);
		return ;
	} else {
		return ;
	}
}

/// `k0_pass_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieaa927b8e01ff489(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
				v61 = i856ffa93f7073058(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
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

/// `own_live`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieae02d5932e0fcc2(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u64, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v13: i32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v27: R<1>;
	let mut v32: R<2>;
	let mut v30: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	'b5: {
		v3 = k;
		v13 = 0i32;
		v14 = 0u32;
		v16 = (((a3.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v17 = id3d4437db440b77e(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v3, a3, a4);
		v19 = ceq_r(v17, R([vdupq_n_u32(0); 1]));
		v20 = and_r(v3, v19);
		v21 = bic_r(v3, v20);
		v22 = any(&v21);
		if v22 {
			'b6: {
				if ((v16 == 4294967295u32)) {
					v32 = splat64((0i64 as i64) as u64);
					break 'b6;
				} else {
					v30 = iaab36161509a0af1(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v21, a3, a4, v16);
					v32 = v30;
					break 'b6;
				}
			}
			(v34, v35, v36, v37, v38) = (v21, splat(a1 as u32), splat(v14 as u32), splat(if false { u32::MAX } else { 0 }), v20);
			'l7: loop {
				'b12: {
					v39 = any(&v34);
					if v39 {
						v45 = cne_r(v35, splat(a2 as u32));
						v46 = and_r(v34, v45);
						v47 = any(&v46);
						if v47 {
							'b15: {
								v50 = fla((cx.fp as u64).wrapping_add(9472), 80);
								v51 = fla((cx.fp as u64).wrapping_add(12032), 80);
								i4f0d54bad26db17e(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v46, a0, v35);
								v53 = fla((cx.fp as u64).wrapping_add(24064), 80);
								cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(24064), &v46, 80);
								cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(12032), &v46, 80);
								v57 = ld_u32(((cx.fp as u64).wrapping_add(12032).wrapping_add(52u64)) as *const u8, iota(0), 80);
								v58 = bsl_r(v46, v57, v36);
								v59 = fla((cx.fp as u64).wrapping_add(15360), 80);
								cpyb((cx.fp as u64).wrapping_add(15360), (cx.fp as u64).wrapping_add(9472), &v46, 80);
								v61 = fla((cx.fp as u64).wrapping_add(15424), 80);
								v62 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(15424)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
								v63 = v62;
								v64 = and_r(v46, v63);
								v65 = bic_r(v46, v63);
								v66 = any(&v64);
								if v66 {
									v69 = i4c2e69a4efd0921b(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v64, v59, splat64(a3 as u64), a4);
									v71 = and_r(R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v69.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(1));
									v74 = v71;
									break 'b15;
								} else {
									v74 = splat(v13 as u32);
									break 'b15;
								}
							}
							'b18: {
								v75 = any(&v65);
								if v75 {
									v77 = i1016ad30f1d8c140(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v65, v59, v32, a4);
									v79 = bsl_r(v65, and_r(v77, splat(1)), v74);
									v82 = v79;
									break 'b18;
								} else {
									v82 = v74;
									break 'b18;
								}
							}
							v84 = cne_r(v82, R([vdupq_n_u32(0); 1]));
							v85 = and_r(v46, v84);
							v86 = bsl_r(v85, splat(if false { u32::MAX } else { 0 }), v37);
							v87 = orr_r(v38, v85);
							v88 = bic_r(v46, v87);
							v89 = bsl_r(v88, v58, v35);
							(v34, v35, v36, v37, v38) = (v88, v89, v58, v86, v87);
							continue 'l7;
						} else {
							break 'b12;
						}
					} else {
						break 'b12;
					}
				}
				v41 = bic_r(v21, v38);
				v42 = bsl_r(v41, splat(if true { u32::MAX } else { 0 }), v37);
				v27 = v42;
				break 'b5;
			}
		} else {
			v27 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v27;
}

/// `ranged_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieb96187148694f99(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v8: R<1>;
	let mut v21: i64;
	let mut v23: i32;
	let mut v29: u64;
	let mut v32: u64;
	let mut v35: i64;
	let mut v37: i32;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v53: i64;
	let mut v74: i64;
	let mut v55: u32;
	let mut v59: i64;
	let mut v64: i64;
	let mut v65: u64;
	let mut v67: u32;
	let mut v69: u64;
	let mut v72: i64;
	'b3: {
		v8 = k;
		v21 = (((8u32 & ((!3u32)))) as i64);
		v23 = (((a0.wrapping_add(8u64) as u64)) as *const i32).read_unaligned();
		v29 = a0.wrapping_add(((((v21.wrapping_add((((v23 as i64)).wrapping_mul((4i64 as i64)))) as u32)) as u64)));
		v32 = v29.wrapping_add(((a2.wrapping_mul(24u32) as u64)));
		v35 = (((16u32 & ((!7u32)))) as i64);
		v37 = (((v32.wrapping_add(16u64) as u64)) as *const i32).read_unaligned();
		v43 = v32.wrapping_add(((((v35.wrapping_add((((v37 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
		v44 = a1.wrapping_shr(12u32 as u32);
		v45 = (a1 & 4095u32);
		v47 = (((v32.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v47 == 1u32)) {
			v53 = i6fa51ca3cfaf99e0(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, v43.wrapping_add(((v44.wrapping_mul(64u32) as u64))), v45);
			v74 = v53;
			break 'b3;
		} else {
			v55 = 2u32.wrapping_mul(v44);
			v59 = i6fa51ca3cfaf99e0(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, v43.wrapping_add(((v55.wrapping_mul(64u32) as u64))), v45);
			v64 = i6fa51ca3cfaf99e0(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, v43.wrapping_add(((v55.wrapping_add(1u32).wrapping_mul(64u32) as u64))), v45);
			v65 = (v59 as u64);
			v67 = (((v32.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v69 = v65.wrapping_shl(((v67 as u64)) as u32);
			v72 = (((v69 | ((v64 as u64)))) as i64);
			v74 = v72;
			break 'b3;
		}
	}
	return v74;
}

/// `ch_lower`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieba7effc3c99b9d3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u32, a4: R<1>, a5: u64, a6: u32, a7: u32, a8: bool) -> R<1> {
	let mut v24: R<1>;
	let mut v35: R<1>;
	let mut v37: u32;
	let mut v43: i64;
	let mut v60: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v77: u32;
	let mut v78: i64;
	let mut v80: u32;
	let mut v81: i64;
	let mut v83: u32;
	let mut v84: i64;
	let mut v85: R<2>;
	let mut v86: R<1>;
	let mut v92: R<1>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v90: R<1>;
	let mut v100: bool;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v139: R<1>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<1>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v106: R<1>;
	let mut v109: R<1>;
	let mut v110: i64;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: R<2>;
	let mut v117: R<1>;
	let mut v119: R<2>;
	let mut v122: R<1>;
	let mut v124: R<2>;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v129: R<2>;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v178: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v180: R<1>;
	let mut v184: R<1>;
	let mut v186: R<2>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v194: R<1>;
	let mut v196: R<2>;
	let mut v197: R<1>;
	let mut v201: R<1>;
	let mut v203: R<2>;
	let mut v205: R<1>;
	let mut v209: R<1>;
	let mut v213: R<1>;
	let mut v217: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v225: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v172: R<1>;
	let mut v237: R<1>;
	let mut v241: R<1>;
	let mut v245: R<1>;
	let mut v249: R<1>;
	let mut v253: R<1>;
	let mut v257: R<1>;
	let mut v261: R<1>;
	let mut v274: R<1>;
	let mut v275: u32;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v232: R<2>;
	let mut v234: R<1>;
	let mut v279: bool;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: bool;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v417: R<1>;
	let mut v418: u32;
	let mut v419: R<2>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v294: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v426: bool;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<1>;
	let mut v308: u32;
	let mut v309: u32;
	let mut v310: R<1>;
	let mut v312: R<2>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v403: R<1>;
	let mut v410: R<1>;
	let mut v412: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: bool;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v327: R<2>;
	let mut v328: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v336: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: bool;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v324: R<1>;
	let mut v325: bool;
	let mut v440: bool;
	let mut v431: R<1>;
	let mut v432: bool;
	let mut v362: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: bool;
	let mut v400: u32;
	let mut v444: R<1>;
	let mut v447: R<1>;
	let mut v1341: R<1>;
	let mut v1342: bool;
	let mut v365: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v372: R<1>;
	let mut v375: u32;
	let mut v376: R<1>;
	let mut v381: u32;
	let mut v382: R<1>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v389: u32;
	let mut v390: R<1>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: bool;
	let mut v1346: R<1>;
	let mut v1352: R<1>;
	let mut v1358: R<1>;
	let mut v1364: R<1>;
	let mut v1370: R<1>;
	let mut v1376: R<1>;
	let mut v1382: R<1>;
	let mut v1388: R<1>;
	let mut v1392: R<1>;
	let mut v1394: R<1>;
	let mut v1395: R<1>;
	let mut v1398: R<1>;
	let mut v1399: R<1>;
	let mut v454: bool;
	let mut v457: R<1>;
	let mut v1400: R<1>;
	let mut v1401: bool;
	let mut v468: R<1>;
	let mut v466: R<1>;
	let mut v461: R<2>;
	let mut v462: bool;
	let mut v1404: R<1>;
	let mut v1410: R<1>;
	let mut v1416: R<1>;
	let mut v1422: R<1>;
	let mut v1428: R<1>;
	let mut v1434: R<1>;
	let mut v1440: R<1>;
	let mut v1446: R<1>;
	let mut v1447: u32;
	let mut v1448: R<1>;
	let mut v1449: R<1>;
	let mut v1450: R<1>;
	let mut v469: R<1>;
	let mut v471: R<1>;
	let mut v472: u32;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v693: R<1>;
	let mut v696: R<1>;
	let mut v1451: bool;
	let mut v475: bool;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v701: R<1>;
	let mut v704: R<1>;
	let mut v705: bool;
	let mut v1460: R<1>;
	let mut v1461: R<1>;
	let mut v1462: bool;
	let mut v1453: R<1>;
	let mut v1454: R<1>;
	let mut v1455: R<1>;
	let mut v481: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: bool;
	let mut v477: R<1>;
	let mut v707: R<1>;
	let mut v708: R<1>;
	let mut v711: R<1>;
	let mut v1466: R<1>;
	let mut v1468: R<1>;
	let mut v1469: R<1>;
	let mut v1470: R<1>;
	let mut v1471: R<1>;
	let mut v1472: R<1>;
	let mut v1473: bool;
	let mut v1456: R<1>;
	let mut v1457: bool;
	let mut v490: bool;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v545: R<1>;
	let mut v546: u32;
	let mut v547: R<1>;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v717: R<2>;
	let mut v718: R<2>;
	let mut v719: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: bool;
	let mut v1476: R<2>;
	let mut v1477: R<2>;
	let mut v1478: R<1>;
	let mut v1479: R<1>;
	let mut v1481: R<1>;
	let mut v1483: R<1>;
	let mut v1484: R<1>;
	let mut v1485: R<1>;
	let mut v1486: bool;
	let mut v1489: R<1>;
	let mut v1490: R<1>;
	let mut v1491: R<1>;
	let mut v1570: R<1>;
	let mut v1574: R<1>;
	let mut v1576: R<1>;
	let mut v548: bool;
	let mut v725: R<2>;
	let mut v727: R<1>;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v1495: R<2>;
	let mut v1496: R<1>;
	let mut v1498: R<1>;
	let mut v1499: R<1>;
	let mut v1500: R<1>;
	let mut v1501: R<1>;
	let mut v1502: R<1>;
	let mut v1503: R<1>;
	let mut v1506: R<1>;
	let mut v1509: R<1>;
	let mut v1510: R<1>;
	let mut v1513: R<1>;
	let mut v1514: R<1>;
	let mut v1515: R<1>;
	let mut v1516: R<1>;
	let mut v1492: R<1>;
	let mut v1493: bool;
	let mut v507: R<1>;
	let mut v510: R<1>;
	let mut v525: R<1>;
	let mut v496: R<1>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: R<1>;
	let mut v559: R<1>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: bool;
	let mut v550: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v744: bool;
	let mut v1518: R<1>;
	let mut v1519: R<1>;
	let mut v1520: R<1>;
	let mut v1521: R<1>;
	let mut v1522: R<1>;
	let mut v1524: R<1>;
	let mut v1525: R<1>;
	let mut v1526: R<1>;
	let mut v1527: R<1>;
	let mut v1528: R<1>;
	let mut v1529: bool;
	let mut v1565: u32;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v518: u32;
	let mut v519: bool;
	let mut v497: R<1>;
	let mut v498: u64;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: bool;
	let mut v567: u64;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v575: bool;
	let mut v552: R<1>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v557: bool;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v751: R<1>;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v1533: R<1>;
	let mut v1535: R<1>;
	let mut v1541: R<1>;
	let mut v1547: R<1>;
	let mut v1549: R<2>;
	let mut v1550: R<2>;
	let mut v1555: R<1>;
	let mut v1557: R<2>;
	let mut v1558: R<2>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v535: R<1>;
	let mut v578: u32;
	let mut v581: bool;
	let mut v758: R<1>;
	let mut v761: R<1>;
	let mut v754: R<1>;
	let mut v755: bool;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: bool;
	let mut v585: R<1>;
	let mut v588: R<1>;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v768: R<1>;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v774: R<1>;
	let mut v776: R<1>;
	let mut v777: u32;
	let mut v778: R<1>;
	let mut v779: R<1>;
	let mut v780: R<1>;
	let mut v781: R<1>;
	let mut v782: R<1>;
	let mut v1338: u32;
	let mut v542: u32;
	let mut v589: R<1>;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v593: R<1>;
	let mut v596: R<1>;
	let mut v597: bool;
	let mut v783: bool;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v603: R<1>;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v796: bool;
	let mut v785: R<1>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v788: R<1>;
	let mut v789: R<1>;
	let mut v604: R<2>;
	let mut v605: R<1>;
	let mut v607: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v612: bool;
	let mut v799: R<2>;
	let mut v801: R<1>;
	let mut v803: R<1>;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v808: bool;
	let mut v790: R<1>;
	let mut v791: bool;
	let mut v614: R<1>;
	let mut v617: R<1>;
	let mut v618: u32;
	let mut v619: R<1>;
	let mut v811: R<2>;
	let mut v812: R<2>;
	let mut v813: R<1>;
	let mut v815: R<1>;
	let mut v816: R<1>;
	let mut v817: R<1>;
	let mut v818: R<1>;
	let mut v819: R<1>;
	let mut v820: bool;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v825: R<1>;
	let mut v826: R<1>;
	let mut v854: R<1>;
	let mut v855: R<1>;
	let mut v856: bool;
	let mut v620: bool;
	let mut v830: R<1>;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v833: bool;
	let mut v827: R<1>;
	let mut v828: bool;
	let mut v859: R<1>;
	let mut v860: R<1>;
	let mut v863: R<1>;
	let mut v622: bool;
	let mut v836: R<2>;
	let mut v837: R<1>;
	let mut v839: R<1>;
	let mut v842: R<1>;
	let mut v851: u32;
	let mut v864: R<1>;
	let mut v865: bool;
	let mut v626: R<1>;
	let mut v629: R<1>;
	let mut v843: R<1>;
	let mut v844: R<1>;
	let mut v845: R<1>;
	let mut v847: R<1>;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v874: R<1>;
	let mut v875: u32;
	let mut v876: R<1>;
	let mut v869: R<1>;
	let mut v870: R<1>;
	let mut v871: R<1>;
	let mut v872: R<1>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v632: bool;
	let mut v877: bool;
	let mut v637: u8;
	let mut v638: u32;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v643: bool;
	let mut v898: bool;
	let mut v879: R<1>;
	let mut v937: R<1>;
	let mut v938: R<1>;
	let mut v939: R<1>;
	let mut v942: R<1>;
	let mut v943: R<1>;
	let mut v944: R<1>;
	let mut v945: R<1>;
	let mut v946: R<1>;
	let mut v947: R<1>;
	let mut v948: R<1>;
	let mut v950: R<1>;
	let mut v952: R<1>;
	let mut v953: R<1>;
	let mut v955: R<1>;
	let mut v956: R<1>;
	let mut v957: bool;
	let mut v960: R<1>;
	let mut v961: R<1>;
	let mut v962: R<1>;
	let mut v963: R<1>;
	let mut v964: R<1>;
	let mut v648: R<2>;
	let mut v902: R<1>;
	let mut v905: R<1>;
	let mut v880: R<1>;
	let mut v882: R<1>;
	let mut v883: R<1>;
	let mut v884: R<1>;
	let mut v885: R<1>;
	let mut v886: R<1>;
	let mut v887: R<1>;
	let mut v889: R<1>;
	let mut v890: R<1>;
	let mut v891: R<1>;
	let mut v892: R<1>;
	let mut v893: R<1>;
	let mut v894: R<1>;
	let mut v895: R<1>;
	let mut v896: R<1>;
	let mut v969: R<1>;
	let mut v972: R<1>;
	let mut v973: R<1>;
	let mut v974: R<1>;
	let mut v975: bool;
	let mut v965: R<1>;
	let mut v966: R<1>;
	let mut v967: bool;
	let mut v668: R<1>;
	let mut v671: R<1>;
	let mut v649: R<2>;
	let mut v650: u64;
	let mut v654: R<1>;
	let mut v656: R<1>;
	let mut v658: R<1>;
	let mut v661: R<1>;
	let mut v662: R<1>;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v665: bool;
	let mut v906: R<1>;
	let mut v907: R<1>;
	let mut v908: bool;
	let mut v978: R<1>;
	let mut v979: R<1>;
	let mut v980: bool;
	let mut v983: R<1>;
	let mut v1013: R<1>;
	let mut v1016: R<1>;
	let mut v1017: R<1>;
	let mut v1018: bool;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v679: u32;
	let mut v680: bool;
	let mut v689: u32;
	let mut v914: u64;
	let mut v915: u32;
	let mut v917: bool;
	let mut v997: R<1>;
	let mut v998: R<1>;
	let mut v999: R<1>;
	let mut v1000: bool;
	let mut v1003: R<1>;
	let mut v986: R<1>;
	let mut v987: R<1>;
	let mut v988: R<1>;
	let mut v989: R<1>;
	let mut v992: R<1>;
	let mut v993: R<1>;
	let mut v995: R<1>;
	let mut v1022: R<1>;
	let mut v1023: R<1>;
	let mut v1024: bool;
	let mut v1027: R<1>;
	let mut v1028: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v686: R<1>;
	let mut v920: u32;
	let mut v923: R<1>;
	let mut v926: R<1>;
	let mut v1006: R<1>;
	let mut v1007: R<1>;
	let mut v1010: R<1>;
	let mut v1004: R<1>;
	let mut v1080: R<1>;
	let mut v1081: R<1>;
	let mut v1083: R<1>;
	let mut v1084: R<1>;
	let mut v1086: R<1>;
	let mut v1087: R<1>;
	let mut v1091: R<1>;
	let mut v1094: R<1>;
	let mut v1030: R<1>;
	let mut v1036: R<1>;
	let mut v1038: R<2>;
	let mut v1043: R<1>;
	let mut v1049: R<1>;
	let mut v1051: R<2>;
	let mut v1053: R<1>;
	let mut v1059: R<1>;
	let mut v1061: R<2>;
	let mut v1062: R<2>;
	let mut v1067: R<1>;
	let mut v1069: R<2>;
	let mut v1074: R<1>;
	let mut v1193: R<1>;
	let mut v1194: u32;
	let mut v1195: R<1>;
	let mut v687: R<2>;
	let mut v927: R<1>;
	let mut v928: R<1>;
	let mut v929: R<1>;
	let mut v930: R<1>;
	let mut v931: bool;
	let mut v1011: R<1>;
	let mut v1096: R<1>;
	let mut v1097: R<1>;
	let mut v1098: bool;
	let mut v1196: bool;
	let mut v933: u32;
	let mut v1100: R<2>;
	let mut v1102: R<1>;
	let mut v1103: R<1>;
	let mut v1104: R<1>;
	let mut v1105: R<1>;
	let mut v1106: bool;
	let mut v1109: R<1>;
	let mut v1215: R<1>;
	let mut v1216: R<1>;
	let mut v1217: bool;
	let mut v1198: R<1>;
	let mut v1116: R<2>;
	let mut v1117: R<2>;
	let mut v1118: R<1>;
	let mut v1120: R<1>;
	let mut v1123: R<1>;
	let mut v1111: R<1>;
	let mut v1112: R<1>;
	let mut v1113: R<1>;
	let mut v1114: bool;
	let mut v1220: R<2>;
	let mut v1222: R<1>;
	let mut v1223: R<2>;
	let mut v1224: R<2>;
	let mut v1225: R<1>;
	let mut v1226: R<1>;
	let mut v1228: R<1>;
	let mut v1230: R<1>;
	let mut v1232: R<2>;
	let mut v1235: R<1>;
	let mut v1236: R<1>;
	let mut v1237: bool;
	let mut v1201: R<1>;
	let mut v1208: R<1>;
	let mut v1210: R<1>;
	let mut v1211: R<1>;
	let mut v1212: R<1>;
	let mut v1124: R<1>;
	let mut v1125: R<1>;
	let mut v1126: bool;
	let mut v1175: R<1>;
	let mut v1178: R<1>;
	let mut v1240: R<2>;
	let mut v1241: R<1>;
	let mut v1242: R<1>;
	let mut v1245: R<1>;
	let mut v1246: R<1>;
	let mut v1247: R<1>;
	let mut v1248: R<1>;
	let mut v1251: R<1>;
	let mut v1253: R<2>;
	let mut v1254: R<1>;
	let mut v1255: R<1>;
	let mut v1256: bool;
	let mut v1259: R<1>;
	let mut v1260: R<1>;
	let mut v1128: R<2>;
	let mut v1129: R<2>;
	let mut v1130: R<1>;
	let mut v1132: R<1>;
	let mut v1133: R<1>;
	let mut v1134: bool;
	let mut v1183: R<1>;
	let mut v1184: R<1>;
	let mut v1185: R<1>;
	let mut v1186: R<1>;
	let mut v1187: R<1>;
	let mut v1188: R<1>;
	let mut v1189: R<1>;
	let mut v1299: R<1>;
	let mut v1300: R<1>;
	let mut v1301: R<1>;
	let mut v1302: R<1>;
	let mut v1303: R<1>;
	let mut v1304: R<1>;
	let mut v1305: bool;
	let mut v1261: R<1>;
	let mut v1263: R<1>;
	let mut v1266: R<1>;
	let mut v1267: R<1>;
	let mut v1270: R<1>;
	let mut v1274: R<1>;
	let mut v1280: R<1>;
	let mut v1282: R<2>;
	let mut v1283: R<2>;
	let mut v1288: R<1>;
	let mut v1290: R<2>;
	let mut v1291: R<2>;
	let mut v1296: R<1>;
	let mut v1297: bool;
	let mut v1139: R<1>;
	let mut v1142: R<1>;
	let mut v1144: R<1>;
	let mut v1145: R<1>;
	let mut v1146: R<1>;
	let mut v1147: R<1>;
	let mut v1148: bool;
	let mut v1309: R<1>;
	let mut v1312: R<1>;
	let mut v1313: R<1>;
	let mut v1314: R<1>;
	let mut v1315: bool;
	let mut v1335: u32;
	let mut v1152: R<1>;
	let mut v1154: R<1>;
	let mut v1155: R<1>;
	let mut v1157: R<1>;
	let mut v1158: R<1>;
	let mut v1160: R<1>;
	let mut v1161: R<1>;
	let mut v1166: R<1>;
	let mut v1169: R<1>;
	let mut v1318: R<1>;
	let mut v1321: R<1>;
	let mut v1170: R<1>;
	let mut v1171: R<1>;
	let mut v1172: R<1>;
	let mut v1322: bool;
	let mut v1325: R<1>;
	let mut v1326: R<1>;
	let mut v1329: R<1>;
	let mut v1332: R<1>;
	'b4: {
		v24 = k;
		v35 = R([vdupq_n_u32(0); 1]);
		v37 = 0u32;
		v43 = 0i64;
		v60 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v62 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v64 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v65 = ia318614f02f3edfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v24, a0, a2);
		v67 = ceq_r(v65, splat(4294967295u32 as u32));
		v68 = and_r(v24, v67);
		v69 = bic_r(v24, v68);
		v70 = any(&v69);
		if v70 {
			v72 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v69, a0, v60, a2, 0u32);
			v73 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v69, a0, v60, a2, 1u32);
			v74 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v69, a0, v60, a2, 2u32);
			v75 = i40082d26b5f17611(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v69, a0, a1, v72, v73);
			v77 = (((a1.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
			v78 = (v77 as i64);
			v80 = (((a1.wrapping_add(432u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 as i64);
			v83 = (((a1.wrapping_add(440u64) as u64)) as *const u32).read_unaligned();
			v84 = (v83 as i64);
			v85 = fla((cx.fp as u64).wrapping_add(12544), 4);
			v86 = id607ea762999671f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v69, a0, v72, v73, true, (0i64 as i64), (0i64 as i64));
			{ let i = words1(iota(0)); stj_u32(v69, v86, |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			(v92, v93, v94, v95, v96, v97, v98, v99) = (v69, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v100 = any(&v92);
					if v100 {
						v132 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(8 * r))));
						v134 = cne_r(v132, splat(4294967295u32 as u32));
						v135 = and_r(v92, v134);
						v136 = any(&v135);
						if v136 {
							'b14: {
								v139 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(8 * r))));
								v140 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v135, a0, v62, v139, 2u32);
								v141 = bsl_w(v135, v140, v93);
								v142 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(8 * r))));
								v143 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v135, a0, v62, v142, 3u32);
								v144 = bsl_w(v135, v143, v94);
								v145 = bsl_r(v135, splat(if false { u32::MAX } else { 0 }), v95);
								v146 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(8 * r))));
								v147 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, a0, v62, v146, 4u32);
								v148 = i947ebbcffbaaa3b0(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, a1, v147);
								v150 = ceq_r(v148, R([vdupq_n_u32(0); 1]));
								v151 = and_r(v135, v150);
								v153 = bsl_r(v151, add_r(v96, splat(1u32 as u32)), v96);
								v154 = (a3 > 0u32);
								if v154 {
									v158 = bsl_r(v151, ceq_r(v153, splat(a3 as u32)), splat(if v154 { u32::MAX } else { 0 }));
									v161 = v158;
									break 'b14;
								} else {
									v161 = splat(if v154 { u32::MAX } else { 0 });
									break 'b14;
								}
							}
							v162 = v161;
							v163 = and_r(v151, v162);
							v164 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(8 * r))));
							v165 = bsl_r(v163, v164, v97);
							v166 = bsl_r(v163, v98, v99);
							v168 = bsl_r(v135, add_r(v98, splat(1u32 as u32)), v98);
							v169 = bic_r(v135, v68);
							v170 = any(&v169);
							if v170 {
								v172 = i177cc3217e80decc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v169, a0, v72, v73, v145, v141, v144);
								{ let i = words1(iota(0)); stj_u32(v169, v172, |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								(v92, v93, v94, v95, v96, v97, v98, v99) = (v169, v141, v144, v145, v153, v165, v168, v166);
								continue 'l3;
							} else {
								(v102, v103, v104, v105) = (v153, v166, v168, v165);
								break 'b9;
							}
						} else {
							(v102, v103, v104, v105) = (v96, v99, v98, v97);
							break 'b9;
						}
					} else {
						(v102, v103, v104, v105) = (v96, v99, v98, v97);
						break 'b9;
					}
				}
				'b15: {
					v106 = ceq_r(v75, R([vdupq_n_u32(0); 1]));
					v109 = and_r(v106, ceq_r(splat(a3 as u32), add_r(v102, splat(1u32 as u32))));
					v110 = ((-1i64 as i32) as i64);
					v111 = i7d34655cd5b7fb0b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v69, a0, v72, v73, v110, v110);
					v112 = add_r(a4, splat(0u32 as u32));
					v114 = add64(splat64(a1 as u64), cat_w(v112, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v112); stj_u32(v69, (lo::<1, 2>(v72)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v117 = add_r(a4, splat(4u32 as u32));
					v119 = add64(splat64(a1 as u64), cat_w(v117, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v117); stj_u32(v69, (lo::<1, 2>(v73)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v122 = add_r(a4, splat(8u32 as u32));
					v124 = add64(splat64(a1 as u64), cat_w(v122, R([vdupq_n_u32(0); 1])));
					v125 = lo::<1, 2>(v74);
					{ let i = words1(v122); stj_u32(v69, v125, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v127 = add_r(a4, splat(12u32 as u32));
					v129 = add64(splat64(a1 as u64), cat_w(v127, R([vdupq_n_u32(0); 1])));
					if ((v64 == 4294967295u32)) {
						v178 = splat(4294967295u32 as u32);
						break 'b15;
					} else {
						if v70 {
							v225 = ie988a5f3f4b5f965(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v69, a0, v64, 0u32, v72);
							v227 = ceq_r(v225, splat(4294967295u32 as u32));
							v228 = bic_r(v69, v227);
							v229 = any(&v228);
							if v229 {
								v232 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v228, a0, v64, v225, 1u32);
								v234 = bsl_r(v228, (lo::<1, 2>(v232)), splat(4294967295u32 as u32));
								v178 = v234;
								break 'b15;
							} else {
								v178 = splat(4294967295u32 as u32);
								break 'b15;
							}
						} else {
							v178 = splat(v37 as u32);
							break 'b15;
						}
					}
				}
				'b25: {
					{ let i = words1(v127); stj_u32(v69, v178, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v180 = add_r(a4, splat(16u32 as u32));
					{ let i = words1(v180); stj_u32(v69, v103, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v184 = add_r(a4, splat(20u32 as u32));
					v186 = add64(splat64(a1 as u64), cat_w(v184, R([vdupq_n_u32(0); 1])));
					v187 = v75;
					v188 = bic_r(v69, v187);
					v189 = v109;
					v190 = bic_r(v188, v189);
					{ let i = words1(v184); stj_u32(v69, bsl_r(v188, bsl_r(v190, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v194 = add_r(a4, splat(24u32 as u32));
					v196 = add64(splat64(a1 as u64), cat_w(v194, R([vdupq_n_u32(0); 1])));
					v197 = bic_r(v69, v189);
					{ let i = words1(v194); stj_u32(v69, add_r(v104, bsl_r(v197, splat(0u32 as u32), splat(1u32 as u32))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v201 = add_r(a4, splat(28u32 as u32));
					v203 = add64(splat64(a1 as u64), cat_w(v201, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v201); stj_u32(v69, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v205 = add_r(a4, splat(32u32 as u32));
					{ let i = words1(v205); stj_u32(v69, v111, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v209 = add_r(a4, splat(36u32 as u32));
					{ let i = words1(v209); stj_u32(v69, a2, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v213 = add_r(a4, splat(40u32 as u32));
					{ let i = words1(v213); stj_u32(v69, splat(a3 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v217 = add_r(a4, splat(44u32 as u32));
					{ let i = words1(v217); stj_u32(v69, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					{ let i = words1(iota(0)); stj_u32(v69, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					v222 = and_r(v69, v189);
					v223 = any(&v222);
					if v223 {
						v237 = add_r(a4, splat(48u32 as u32));
						{ let i = words1(v237); stj_u32(v222, splat(7u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v241 = add_r(a4, splat(52u32 as u32));
						{ let i = words1(v241); stj_u32(v222, v125, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v245 = add_r(a4, splat(56u32 as u32));
						{ let i = words1(v245); stj_u32(v222, v111, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v249 = add_r(a4, splat(60u32 as u32));
						{ let i = words1(v249); stj_u32(v222, splat(511u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v253 = add_r(a4, splat(64u32 as u32));
						{ let i = words1(v253); stj_u32(v222, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v257 = add_r(a4, splat(68u32 as u32));
						{ let i = words1(v257); stj_u32(v222, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v261 = add_r(a4, splat(72u32 as u32));
						{ let i = words1(v261); stj_u32(v222, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						(v274, v275, v276, v277, v278) = (v222, 0u32, splat(0u32 as u32), v68, splat(0u32 as u32));
						'l24: loop {
							'b32: {
								v279 = any(&v274);
								if v279 {
									v288 = clt_r(splat(v275 as u32), v111);
									v289 = and_r(v274, v288);
									v290 = any(&v289);
									if v290 {
										'b42: {
											v294 = icf207c10b5b2b4e8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v289, a0, v72, v73, v110, v110, ((v275 as i64)));
											v296 = ceq_r(v294, splat(4294967295u32 as u32));
											v297 = and_r(v289, v296);
											v298 = bsl_r(v297, splat(8u32 as u32), v276);
											v299 = orr_r(v277, v297);
											v300 = bic_r(v289, v299);
											v301 = any(&v300);
											if v301 {
												'b48: {
													v304 = cat_w(v294, R([vdupq_n_u32(0); 1]));
													v305 = fla((cx.fp as u64).wrapping_add(14080), 8);
													v306 = i97a8947ee13eed71(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v300, splat64(a0 as u64), v72, v304, v305);
													v308 = 20u32.wrapping_add(4u32.wrapping_mul(v275));
													v309 = 4u32.wrapping_mul(v308);
													v310 = add_r(a4, splat(v309 as u32));
													v312 = add64(splat64(a1 as u64), cat_w(v310, R([vdupq_n_u32(0); 1])));
													{ let i = words1(v310); stj_u32(v300, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v315 = ceq_r(v306, splat(1u32 as u32));
													v316 = and_r(v300, v315);
													v317 = bic_r(v300, v315);
													v318 = any(&v316);
													if v318 {
														v327 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
														v328 = if123f50f16327a66(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v316, a1, a4, v308, v327);
														v330 = cne_r(v328, splat(4294967295u32 as u32));
														v331 = and_r(v316, v330);
														v332 = bic_r(v316, v330);
														v333 = bsl_r(v331, splat(3u32 as u32), v306);
														v336 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v328, splat(1u32 as u32))));
														v339 = ld_u32(base_on(&v331, 0u64.wrapping_add((a1 as u64))), ix_on(v331, v336), 1);
														v340 = bsl_r(v331, v339, splat(0u32 as u32));
														v341 = any(&v332);
														if v341 {
															v362 = bsl_r(v332, splat(((65024u32 | v275.wrapping_shl(16u32 as u32))) as u32), v340);
															(v344, v345) = (v333, v362);
															break 'b48;
														} else {
															(v344, v345) = (v333, v340);
															break 'b48;
														}
													} else {
														(v344, v345) = (v306, splat(0u32 as u32));
														break 'b48;
													}
												}
												v347 = ceq_r(v344, splat(6u32 as u32));
												v348 = and_r(v317, v347);
												v349 = bic_r(v317, v347);
												v350 = bsl_r(v348, splat(6u32 as u32), v298);
												v351 = orr_r(v299, v348);
												v353 = ceq_r(v344, splat(0u32 as u32));
												v354 = and_r(v349, v353);
												v355 = bsl_r(v354, splat(8u32 as u32), v350);
												v356 = orr_r(v351, v354);
												v357 = bic_r(v300, v356);
												v358 = any(&v357);
												if v358 {
													v365 = ceq_r(v344, splat(4u32 as u32));
													v368 = orr_r(v365, ceq_r(v344, splat(5u32 as u32)));
													v369 = and_r(v357, v368);
													v372 = bsl_r(v369, orr_r(v278, splat(1u32.wrapping_shl(v275 as u32) as u32)), v278);
													{ let i = words1(v310); stj_u32(v357, v344, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v375 = 4u32.wrapping_mul(v308.wrapping_add(1u32));
													v376 = add_r(a4, splat(v375 as u32));
													{ let i = words1(v376); stj_u32(v357, v345, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v381 = 4u32.wrapping_mul(v308.wrapping_add(2u32));
													v382 = add_r(a4, splat(v381 as u32));
													v384 = add64(splat64(a1 as u64), cat_w(v382, R([vdupq_n_u32(0); 1])));
													v385 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
													{ let i = words1(v382); stj_u32(v357, (lo::<1, 2>(v385)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v389 = 4u32.wrapping_mul(v308.wrapping_add(3u32));
													v390 = add_r(a4, splat(v389 as u32));
													v392 = add64(splat64(a1 as u64), cat_w(v390, R([vdupq_n_u32(0); 1])));
													v393 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
													{ let i = words1(v390); stj_u32(v357, (lo::<1, 2>(shr64(v393, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													(v321, v322, v323) = (v356, v355, v372);
													break 'b42;
												} else {
													(v321, v322, v323) = (v356, v355, v278);
													break 'b42;
												}
											} else {
												(v321, v322, v323) = (v299, v298, v278);
												break 'b42;
											}
										}
										v324 = bic_r(v289, v321);
										v325 = any(&v324);
										if v325 {
											v400 = v275.wrapping_add(1u32);
											(v274, v275, v276, v277, v278) = (v324, v400, v322, v321, v323);
											continue 'l24;
										} else {
											(v281, v282, v283) = (v321, v323, v322);
											break 'b32;
										}
									} else {
										(v281, v282, v283) = (v277, v278, v276);
										break 'b32;
									}
								} else {
									(v281, v282, v283) = (v277, v278, v276);
									break 'b32;
								}
							}
							v284 = bic_r(v222, v281);
							v285 = any(&v284);
							if v285 {
								v403 = add_r(a4, splat(76u32 as u32));
								{ let i = words1(v403); stj_u32(v284, v282, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v410 = bsl_r(v284, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v111))), splat(12u32 as u32));
								{ let i = words1(iota(0)); stj_u32(v284, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v412 = bsl_r(v284, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
								(v267, v268, v269, v270) = (v281, v410, v283, v412);
								break 'b25;
							} else {
								(v267, v268, v269, v270) = (v281, splat(12u32 as u32), v283, splat(if true { u32::MAX } else { 0 }));
								break 'b25;
							}
						}
					} else {
						(v267, v268, v269, v270) = (v68, splat(12u32 as u32), splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
						break 'b25;
					}
				}
				v271 = bic_r(v69, v267);
				v272 = any(&v271);
				if v272 {
					(v417, v418, v419, v420, v421, v422, v423, v424, v425) = (v271, 0u32, splat64(0u64 as u64), v268, v267, v269, splat(v37 as u32), splat(v37 as u32), v270);
					'l33: loop {
						'b45: {
							v426 = any(&v417);
							if v426 {
								v435 = clt_r(splat(v418 as u32), v104);
								v436 = and_r(v417, v435);
								v437 = any(&v436);
								if v437 {
									'b57: {
										v440 = (v418 == 0u32);
										if v440 {
											v444 = bsl_r(v436, cne_r(v105, splat(4294967295u32 as u32)), splat(if v440 { u32::MAX } else { 0 }));
											v447 = v444;
											break 'b57;
										} else {
											v447 = splat(if v440 { u32::MAX } else { 0 });
											break 'b57;
										}
									}
									'b65: {
										v448 = v447;
										v449 = and_r(v436, v448);
										v450 = bic_r(v436, v448);
										v451 = bsl_r(v449, v103, splat(4294967295u32 as u32));
										v452 = any(&v450);
										if v452 {
											'b68: {
												v454 = (v418 > 0u32);
												if v454 {
													v468 = splat(if v454 { u32::MAX } else { 0 });
													break 'b68;
												} else {
													v466 = bsl_r(v450, cne_r(v105, splat(4294967295u32 as u32)), splat(if v454 { u32::MAX } else { 0 }));
													v468 = v466;
													break 'b68;
												}
											}
											v469 = orr_r(v468, v109);
											(v471, v472, v473, v474) = (v450, 0u32, v451, splat(4294967295u32 as u32));
											'l72: loop {
												'b85: {
													v475 = any(&v471);
													if v475 {
														v481 = clt_r(splat(v472 as u32), v104);
														v485 = and_r(and_r(v481, ceq_r(v473, splat(4294967295u32 as u32))), v469);
														v486 = and_r(v471, v485);
														v487 = any(&v486);
														if v487 {
															'b110: {
																v490 = (a7 != 4294967295u32);
																if v490 {
																	'b109: {
																		if v490 {
																			v507 = bsl_r(v486, splat(if ((v472 < 64u32)) { u32::MAX } else { 0 }), splat(if v490 { u32::MAX } else { 0 }));
																			v510 = v507;
																			break 'b109;
																		} else {
																			v510 = splat(if v490 { u32::MAX } else { 0 });
																			break 'b109;
																		}
																	}
																	v511 = v510;
																	v512 = and_r(v486, v511);
																	v513 = bic_r(v486, v511);
																	v518 = (((base_on(&v512, (a5.wrapping_add(((a7.wrapping_add(4u32.wrapping_mul(v472)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v519 = any(&v513);
																	if v519 {
																		v521 = i0d4b93dfb493d629(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v513, a0, v72, v73, splat(v472 as u32));
																		v522 = bsl_r(v513, v521, splat(v518 as u32));
																		v496 = v522;
																		break 'b110;
																	} else {
																		v496 = splat(v518 as u32);
																		break 'b110;
																	}
																} else {
																	if ((v472 == 0u32)) {
																		v525 = id607ea762999671f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v486, a0, v72, v73, true, (0i64 as i64), (0i64 as i64));
																		v496 = v525;
																		break 'b110;
																	} else {
																		v527 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v486, a0, v62, v474, 2u32);
																		v528 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v486, a0, v62, v474, 3u32);
																		v529 = i36040cb3daf65457(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v486, a0, v72, v73, false, v527, v528);
																		v496 = v529;
																		break 'b110;
																	}
																}
															}
															'b129: {
																v497 = bsl_r(v486, v496, v474);
																v498 = (v472 as u64);
																v501 = eq64(and_r(shr64(v419, (v498 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																v502 = v501;
																v503 = and_r(v486, v502);
																v504 = any(&v503);
																if v504 {
																	v531 = i8019fbeba2177770(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v503, a0, a1, a4, v420, v72, v73, v497, v75, v109, v74);
																	v532 = bsl_r(v503, v531, v501);
																	v535 = v532;
																	break 'b129;
																} else {
																	v535 = v501;
																	break 'b129;
																}
															}
															v536 = v535;
															v537 = and_r(v486, v536);
															v538 = bsl_r(v537, splat(v472 as u32), v473);
															v539 = bic_r(v486, v421);
															v540 = any(&v539);
															if v540 {
																v542 = v472.wrapping_add(1u32);
																(v471, v472, v473, v474) = (v539, v542, v538, v497);
																continue 'l72;
															} else {
																v477 = v538;
																break 'b85;
															}
														} else {
															v477 = v473;
															break 'b85;
														}
													} else {
														v477 = v473;
														break 'b85;
													}
												}
												v478 = bic_r(v450, v421);
												v479 = cne_r(v477, splat(4294967295u32 as u32));
												(v545, v546, v547) = (v478, 0u32, v477);
												'l93: loop {
													'b113: {
														v548 = any(&v545);
														if v548 {
															v559 = clt_r(splat(v546 as u32), v104);
															v562 = and_r(v559, ceq_r(v547, splat(4294967295u32 as u32)));
															v563 = and_r(v545, v562);
															v564 = any(&v563);
															if v564 {
																v567 = (v546 as u64);
																v571 = eq64(and_r(shr64(v419, (v567 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																v572 = and_r(v563, v571);
																v573 = bsl_r(v572, splat(v546 as u32), v547);
																v574 = bic_r(v563, v421);
																v575 = any(&v574);
																if v575 {
																	v578 = v546.wrapping_add(1u32);
																	(v545, v546, v547) = (v574, v578, v573);
																	continue 'l93;
																} else {
																	v550 = v573;
																	break 'b113;
																}
															} else {
																v550 = v547;
																break 'b113;
															}
														} else {
															v550 = v547;
															break 'b113;
														}
													}
													v552 = and_r(cne_r(v550, splat(4294967295u32 as u32)), splat(if a8 { u32::MAX } else { 0 }));
													v555 = and_r(v552, ceq_r(v479, R([vdupq_n_u32(0); 1])));
													v556 = and_r(v478, v555);
													v557 = any(&v556);
													if v557 {
														'b137: {
															v581 = (a7 != 4294967295u32);
															if v581 {
																v585 = bsl_r(v556, clt_r(v550, splat(64u32 as u32)), splat(if v581 { u32::MAX } else { 0 }));
																v588 = v585;
																break 'b137;
															} else {
																v588 = splat(if v581 { u32::MAX } else { 0 });
																break 'b137;
															}
														}
														'b143: {
															v589 = v588;
															v590 = and_r(v556, v589);
															v591 = bic_r(v556, v589);
															v593 = add_r(splat(a7 as u32), mul_r(splat(4u32 as u32), v550));
															v596 = ld_u32(base_on(&v590, 0u64.wrapping_add((a5 as u64))), ix_on(v590, v593), 1);
															v597 = any(&v591);
															if v597 {
																v599 = i0d4b93dfb493d629(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v591, a0, v72, v73, v550);
																v600 = bsl_r(v591, v599, v596);
																v603 = v600;
																break 'b143;
															} else {
																v603 = v596;
																break 'b143;
															}
														}
														v604 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v556, a0, v62, v603, 4u32);
														v605 = ne64(v604, splat64(v78 as u64));
														v607 = and_r(v605, ne64(v604, splat64(v81 as u64)));
														v610 = and_r(v607, ne64(v604, splat64(v84 as u64)));
														v611 = and_r(v556, v610);
														v612 = any(&v611);
														if v612 {
															v614 = bsl_r(v611, splat(4294967295u32 as u32), v550);
															(v617, v618, v619) = (v611, 0u32, v614);
															'l153: loop {
																v620 = any(&v617);
																if v620 {
																	'b171: {
																		v622 = (v618 < 64u32);
																		if v622 {
																			v626 = bsl_r(v617, ceq_r(v619, splat(4294967295u32 as u32)), splat(if v622 { u32::MAX } else { 0 }));
																			v629 = v626;
																			break 'b171;
																		} else {
																			v629 = splat(if v622 { u32::MAX } else { 0 });
																			break 'b171;
																		}
																	}
																	v630 = v629;
																	v631 = and_r(v617, v630);
																	v632 = any(&v631);
																	if v632 {
																		'b190: {
																			v637 = (((a5.wrapping_add(((a6.wrapping_add(v618) as u64))) as u64)) as *const u8).read_unaligned();
																			v638 = (v637 as u32);
																			v639 = clt_r(splat(v638 as u32), v104);
																			v640 = v639;
																			v641 = and_r(v631, v640);
																			v642 = bic_r(v631, v640);
																			v643 = any(&v641);
																			if v643 {
																				'b196: {
																					if v581 {
																						v668 = bsl_r(v641, splat(if ((v638 < 64u32)) { u32::MAX } else { 0 }), splat(if v581 { u32::MAX } else { 0 }));
																						v671 = v668;
																						break 'b196;
																					} else {
																						v671 = splat(if v581 { u32::MAX } else { 0 });
																						break 'b196;
																					}
																				}
																				'b216: {
																					v672 = v671;
																					v673 = and_r(v641, v672);
																					v674 = bic_r(v641, v672);
																					v679 = (((base_on(&v673, (a5.wrapping_add(((a7.wrapping_add(4u32.wrapping_mul(v638)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																					v680 = any(&v674);
																					if v680 {
																						v682 = i0d4b93dfb493d629(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v674, a0, v72, v73, splat(v638 as u32));
																						v683 = bsl_r(v674, v682, splat(v679 as u32));
																						v686 = v683;
																						break 'b216;
																					} else {
																						v686 = splat(v679 as u32);
																						break 'b216;
																					}
																				}
																				v687 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v641, a0, v62, v686, 4u32);
																				v648 = v687;
																				break 'b190;
																			} else {
																				v648 = splat64(v43 as u64);
																				break 'b190;
																			}
																		}
																		v649 = bsl_w(v642, splat64(v78 as u64), v648);
																		v650 = (v637 as u64);
																		v654 = and_r(v639, eq64(and_r(shr64(v419, (v650 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64)));
																		v656 = and_r(v654, ne64(v649, splat64(v78 as u64)));
																		v658 = and_r(v656, ne64(v649, splat64(v81 as u64)));
																		v661 = and_r(v658, ne64(v649, splat64(v84 as u64)));
																		v662 = and_r(v631, v661);
																		v663 = bsl_r(v662, splat(v638 as u32), v619);
																		v664 = bic_r(v631, v421);
																		v665 = any(&v664);
																		if v665 {
																			v689 = v618.wrapping_add(1u32);
																			(v617, v618, v619) = (v664, v689, v663);
																			continue 'l153;
																		} else {
																			v457 = v663;
																			break 'b65;
																		}
																	} else {
																		v457 = v619;
																		break 'b65;
																	}
																} else {
																	v457 = v619;
																	break 'b65;
																}
															}
														} else {
															v457 = v550;
															break 'b65;
														}
													} else {
														v457 = v550;
														break 'b65;
													}
												}
											}
										} else {
											v457 = v451;
											break 'b65;
										}
									}
									'b73: {
										v461 = bsl_w(v436, orr_r(v419, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v457, R([vdupq_n_u32(0); 1]))), splat(63)))), v419);
										v462 = (a7 != 4294967295u32);
										if v462 {
											v693 = bsl_r(v436, clt_r(v457, splat(64u32 as u32)), splat(if v462 { u32::MAX } else { 0 }));
											v696 = v693;
											break 'b73;
										} else {
											v696 = splat(if v462 { u32::MAX } else { 0 });
											break 'b73;
										}
									}
									'b86: {
										v697 = v696;
										v698 = and_r(v436, v697);
										v699 = bic_r(v436, v697);
										v701 = add_r(splat(a7 as u32), mul_r(splat(4u32 as u32), v457));
										v704 = ld_u32(base_on(&v698, 0u64.wrapping_add((a5 as u64))), ix_on(v698, v701), 1);
										v705 = any(&v699);
										if v705 {
											v707 = i0d4b93dfb493d629(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v699, a0, v72, v73, v457);
											v708 = bsl_r(v699, v707, v704);
											v711 = v708;
											break 'b86;
										} else {
											v711 = v704;
											break 'b86;
										}
									}
									'b105: {
										v712 = fla((cx.fp as u64).wrapping_add(14080), 8);
										v713 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v436, a0, v62, v711, 2u32);
										{ let i = words1(iota(0)); stj_u64(v436, v713, |j| (((cx.fp as u64).wrapping_add(14080)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v715 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v436, a0, v62, v711, 3u32);
										v716 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v436, a0, v62, v711, 4u32);
										v717 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v436, a0, v62, v711, 5u32);
										v718 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
										v719 = i7dc88feb7b27530b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v436, a0, v72, v73, v718, v715);
										v721 = eq64(v716, splat64(v84 as u64));
										v722 = and_r(v436, v721);
										v723 = any(&v722);
										if v723 {
											v725 = fla((cx.fp as u64).wrapping_add(15360), 4);
											{ let i = words1(iota(0)); stj_u32(v722, v420, |j| (((cx.fp as u64).wrapping_add(15360)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											v727 = i29bdee9e79314f93(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v722, splat64(a0 as u64), splat64(a1 as u64), a4, v420, v72, v73, v711, v85, v725);
											v729 = cne_r(v727, splat(0u32 as u32));
											v730 = and_r(v722, v729);
											v731 = bsl_r(v730, v727, v422);
											v732 = orr_r(v421, v730);
											v733 = bic_r(v722, v732);
											v734 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15360)) as *const u32).add(8 * r))));
											v735 = bsl_r(v733, v734, v420);
											(v738, v739, v740, v741) = (v733, v732, v735, v731);
											break 'b105;
										} else {
											(v738, v739, v740, v741) = (v35, v421, v420, v422);
											break 'b105;
										}
									}
									'b128: {
										v742 = bic_r(v436, v738);
										v743 = bic_r(v742, v739);
										v744 = any(&v743);
										if v744 {
											'b132: {
												if v440 {
													v758 = bsl_r(v743, cne_r(v105, splat(4294967295u32 as u32)), splat(if v440 { u32::MAX } else { 0 }));
													v761 = v758;
													break 'b132;
												} else {
													v761 = splat(if v440 { u32::MAX } else { 0 });
													break 'b132;
												}
											}
											v762 = ceq_r(v105, splat(4294967295u32 as u32));
											v763 = eq64(v716, splat64(v78 as u64));
											v765 = orr_r(v762, v763);
											v766 = bic_r(v743, v765);
											v767 = v761;
											v768 = bic_r(v766, v767);
											v770 = clt_r(v457, v103);
											v771 = bic_r(v768, v770);
											v774 = bsl_r(v766, bsl_r(v768, bsl_r(v771, splat(3u32 as u32), splat(4u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
											(v776, v777, v778, v779, v780, v781, v782) = (v743, 0u32, v741, v739, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), v423);
											'l138: loop {
												'b146: {
													v783 = any(&v776);
													if v783 {
														v794 = clt_r(splat(v777 as u32), v719);
														v795 = and_r(v776, v794);
														v796 = any(&v795);
														if v796 {
															'b156: {
																v799 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																v801 = i915d6dc99bc05848(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v795, a0, v72, v73, v799, v715, ((v777 as i64)));
																v803 = ceq_r(v801, splat(4294967295u32 as u32));
																v804 = and_r(v795, v803);
																v805 = bsl_r(v804, splat(8u32 as u32), v778);
																v806 = orr_r(v779, v804);
																v807 = bic_r(v795, v806);
																v808 = any(&v807);
																if v808 {
																	v811 = cat_w(v801, R([vdupq_n_u32(0); 1]));
																	v812 = fla((cx.fp as u64).wrapping_add(16896), 8);
																	v813 = i97a8947ee13eed71(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v807, splat64(a0 as u64), v72, v811, v812);
																	v815 = ceq_r(v813, splat(0u32 as u32));
																	v816 = and_r(v807, v815);
																	v817 = bsl_r(v816, splat(8u32 as u32), v805);
																	v818 = orr_r(v806, v816);
																	v819 = bic_r(v807, v818);
																	v820 = any(&v819);
																	if v820 {
																		'b168: {
																			v830 = ceq_r(v813, splat(1u32 as u32));
																			v831 = v830;
																			v832 = and_r(v819, v831);
																			v833 = any(&v832);
																			if v833 {
																				v836 = ld64n((cx.fp as u64).wrapping_add(16896) as u64);
																				v837 = i7c3336d4a7e17fb3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v832, a1, a4, v740, v836);
																				v839 = bsl_r(v832, ceq_r(v837, splat(4294967295u32 as u32)), v830);
																				v842 = v839;
																				break 'b168;
																			} else {
																				v842 = v830;
																				break 'b168;
																			}
																		}
																		v843 = v842;
																		v844 = and_r(v819, v843);
																		v845 = bsl_r(v844, splat(if true { u32::MAX } else { 0 }), v780);
																		v847 = ceq_r(v813, splat(6u32 as u32));
																		v848 = and_r(v819, v847);
																		v849 = bsl_r(v848, splat(if true { u32::MAX } else { 0 }), v781);
																		(v823, v824, v825, v826) = (v818, v817, v845, v849);
																		break 'b156;
																	} else {
																		(v823, v824, v825, v826) = (v818, v817, v780, v781);
																		break 'b156;
																	}
																} else {
																	(v823, v824, v825, v826) = (v806, v805, v780, v781);
																	break 'b156;
																}
															}
															v827 = bic_r(v795, v823);
															v828 = any(&v827);
															if v828 {
																v851 = v777.wrapping_add(1u32);
																(v776, v777, v778, v779, v780, v781, v782) = (v827, v851, v824, v823, v825, v826, v801);
																continue 'l138;
															} else {
																(v785, v786, v787, v788, v789) = (v823, v824, v825, v826, v801);
																break 'b146;
															}
														} else {
															(v785, v786, v787, v788, v789) = (v779, v778, v780, v781, v782);
															break 'b146;
														}
													} else {
														(v785, v786, v787, v788, v789) = (v779, v778, v780, v781, v782);
														break 'b146;
													}
												}
												v790 = bic_r(v743, v785);
												v791 = any(&v790);
												if v791 {
													'b165: {
														v854 = v763;
														v855 = bic_r(v790, v854);
														v856 = any(&v855);
														if v856 {
															v859 = ib92bd2f6dbeb89b9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v855, a1, v717, v719);
															v860 = bsl_r(v855, v859, splat(4294967295u32 as u32));
															v863 = v860;
															break 'b165;
														} else {
															v863 = splat(4294967295u32 as u32);
															break 'b165;
														}
													}
													'b173: {
														v864 = and_r(v790, v854);
														v865 = any(&v864);
														if v865 {
															(v874, v875, v876) = (v864, 0u32, splat(4294967295u32 as u32));
															'l172: loop {
																'b184: {
																	v877 = any(&v874);
																	if v877 {
																		'b191: {
																			v898 = (v875 < 6u32);
																			if v898 {
																				v902 = bsl_r(v874, ceq_r(v876, splat(4294967295u32 as u32)), splat(if v898 { u32::MAX } else { 0 }));
																				v905 = v902;
																				break 'b191;
																			} else {
																				v905 = splat(if v898 { u32::MAX } else { 0 });
																				break 'b191;
																			}
																		}
																		v906 = v905;
																		v907 = and_r(v874, v906);
																		v908 = any(&v907);
																		if v908 {
																			'b217: {
																				v914 = a1.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v875))) as u64)));
																				v915 = (((v914 as u64)) as *const u32).read_unaligned();
																				v917 = (((v915 as i64)) != (0i64 as i64));
																				if v917 {
																					v920 = (((v914 as u64)) as *const u32).read_unaligned();
																					v923 = bsl_r(v907, eq64(splat64(((v920 as i64)) as u64), v717), splat(if v917 { u32::MAX } else { 0 }));
																					v926 = v923;
																					break 'b217;
																				} else {
																					v926 = splat(if v917 { u32::MAX } else { 0 });
																					break 'b217;
																				}
																			}
																			v927 = v926;
																			v928 = and_r(v907, v927);
																			v929 = bsl_r(v928, splat(v875 as u32), v876);
																			v930 = bic_r(v907, v785);
																			v931 = any(&v930);
																			if v931 {
																				v933 = v875.wrapping_add(1u32);
																				(v874, v875, v876) = (v930, v933, v929);
																				continue 'l172;
																			} else {
																				v879 = v929;
																				break 'b184;
																			}
																		} else {
																			v879 = v876;
																			break 'b184;
																		}
																	} else {
																		v879 = v876;
																		break 'b184;
																	}
																}
																v880 = bic_r(v864, v785);
																v882 = ceq_r(v879, splat(4294967295u32 as u32));
																v883 = and_r(v880, v882);
																v884 = bsl_r(v883, splat(7u32 as u32), v786);
																v885 = orr_r(v785, v883);
																v886 = bic_r(v880, v738);
																v887 = bic_r(v886, v885);
																v889 = orr_r(v787, v788);
																v890 = and_r(v887, v889);
																v891 = bsl_r(v890, splat(5u32 as u32), v884);
																v892 = orr_r(v885, v890);
																v893 = bic_r(v887, v738);
																v894 = bic_r(v893, v892);
																v895 = bsl_r(v894, splat(5u32 as u32), v789);
																v896 = bsl_r(v894, v879, v424);
																(v869, v870, v871, v872) = (v891, v892, v895, v896);
																break 'b173;
															}
														} else {
															(v869, v870, v871, v872) = (v786, v785, v789, v424);
															break 'b173;
														}
													}
													'b187: {
														if v856 {
															v937 = eq64(v716, splat64(v81 as u64));
															v938 = and_r(v855, v937);
															v939 = bic_r(v855, v937);
															v942 = and_r(ceq_r(v761, R([vdupq_n_u32(0); 1])), v787);
															v943 = and_r(v938, v942);
															v944 = bsl_r(v943, splat(4u32 as u32), v869);
															v945 = orr_r(v870, v943);
															v946 = bic_r(v938, v738);
															v947 = bic_r(v946, v945);
															v948 = bic_r(v947, v767);
															v950 = bsl_r(v947, bsl_r(v948, splat(4u32 as u32), splat(1u32 as u32)), v871);
															v952 = ceq_r(v863, splat(4294967295u32 as u32));
															v953 = bic_r(v947, v952);
															v955 = bsl_r(v947, bsl_r(v953, v863, splat(255u32 as u32)), v872);
															v956 = bsl_r(v947, splat(1u32 as u32), splat(0u32 as u32));
															v957 = any(&v939);
															if v957 {
																'b203: {
																	v969 = and_r(v788, v106);
																	v972 = orr_r(v787, and_r(v969, ceq_r(v109, R([vdupq_n_u32(0); 1]))));
																	v973 = v972;
																	v974 = bic_r(v939, v973);
																	v975 = any(&v974);
																	if v975 {
																		'b212: {
																			v978 = v106;
																			v979 = and_r(v974, v978);
																			v980 = any(&v979);
																			if v980 {
																				'b218: {
																					v997 = eq64(v717, v74);
																					v998 = v997;
																					v999 = bic_r(v979, v998);
																					v1000 = any(&v999);
																					if v1000 {
																						v1006 = ibebe7e8d121024e2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v999, a0, v717);
																						v1007 = bsl_r(v999, v1006, v997);
																						v1010 = v1007;
																						break 'b218;
																					} else {
																						v1010 = v997;
																						break 'b218;
																					}
																				}
																				v1011 = bsl_r(v979, v1010, v106);
																				v1003 = v1011;
																				break 'b212;
																			} else {
																				v1003 = v106;
																				break 'b212;
																			}
																		}
																		v1004 = bsl_r(v974, v1003, v972);
																		v983 = v1004;
																		break 'b203;
																	} else {
																		v983 = v972;
																		break 'b203;
																	}
																}
																v986 = orr_r(v761, and_r(v983, v425));
																v987 = bic_r(v939, v986);
																v988 = v983;
																v989 = bic_r(v987, v988);
																v992 = bsl_r(v939, bsl_r(v987, bsl_r(v989, splat(3u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), v950);
																v993 = bic_r(v939, v952);
																v995 = bsl_r(v939, bsl_r(v993, v863, splat(255u32 as u32)), v955);
																(v960, v961, v962, v963, v964) = (v945, v992, v995, v956, v944);
																break 'b187;
															} else {
																(v960, v961, v962, v963, v964) = (v945, v950, v955, v956, v944);
																break 'b187;
															}
														} else {
															(v960, v961, v962, v963, v964) = (v870, v871, v872, splat(0u32 as u32), v869);
															break 'b187;
														}
													}
													v965 = bic_r(v790, v738);
													v966 = bic_r(v965, v960);
													v967 = any(&v966);
													if v967 {
														'b215: {
															v1013 = ceq_r(v961, splat(1u32 as u32));
															v1016 = orr_r(v1013, ceq_r(v961, splat(2u32 as u32)));
															v1017 = and_r(v966, v1016);
															v1018 = any(&v1017);
															if v1018 {
																'b219: {
																	v1022 = ceq_r(v863, splat(4294967295u32 as u32));
																	v1023 = bic_r(v1017, v1022);
																	v1024 = any(&v1023);
																	if v1024 {
																		v1080 = ceq_r(v863, splat(2u32 as u32));
																		v1081 = bic_r(v1023, v1080);
																		v1083 = ceq_r(v863, splat(3u32 as u32));
																		v1084 = bic_r(v1081, v1083);
																		v1086 = ceq_r(v863, splat(6u32 as u32));
																		v1087 = bic_r(v1084, v1086);
																		v1091 = bsl_r(v1023, bsl_r(v1081, bsl_r(v1084, bsl_r(v1087, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32)), splat(4294967295u32 as u32));
																		v1094 = v1091;
																		break 'b219;
																	} else {
																		v1094 = splat(4294967295u32 as u32);
																		break 'b219;
																	}
																}
																'b229: {
																	v1096 = cne_r(v1094, splat(4294967295u32 as u32));
																	v1097 = and_r(v1017, v1096);
																	v1098 = any(&v1097);
																	if v1098 {
																		'b233: {
																			v1100 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																			v1102 = ia50da6b46aac53eb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1097, a0, v72, v73, v1100, v715, cat_w(v1094, R([vdupq_n_u32(0); 1])));
																			v1103 = cne_r(v1102, splat(4294967295u32 as u32));
																			v1104 = v1103;
																			v1105 = and_r(v1097, v1104);
																			v1106 = any(&v1105);
																			if v1106 {
																				v1116 = cat_w(v1102, R([vdupq_n_u32(0); 1]));
																				v1117 = fla((cx.fp as u64).wrapping_add(18688), 8);
																				v1118 = i97a8947ee13eed71(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1105, splat64(a0 as u64), v72, v1116, v1117);
																				v1120 = bsl_r(v1105, ceq_r(v1118, splat(1u32 as u32)), v1103);
																				v1123 = v1120;
																				break 'b233;
																			} else {
																				v1123 = v1103;
																				break 'b233;
																			}
																		}
																		v1124 = v1123;
																		v1125 = and_r(v1097, v1124);
																		v1126 = any(&v1125);
																		if v1126 {
																			v1128 = fla((cx.fp as u64).wrapping_add(18688), 8);
																			v1129 = ld64n((cx.fp as u64).wrapping_add(18688) as u64);
																			v1130 = i7c3336d4a7e17fb3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1125, a1, a4, v740, v1129);
																			v1132 = cne_r(v1130, splat(4294967295u32 as u32));
																			v1133 = and_r(v1125, v1132);
																			v1134 = any(&v1133);
																			if v1134 {
																				'b254: {
																					v1139 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1130, splat(1u32 as u32))));
																					v1142 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1133, v1139), 1);
																					v1144 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1142.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																					v1145 = clt_r(v1144, splat(6u32 as u32));
																					v1146 = v1145;
																					v1147 = and_r(v1133, v1146);
																					v1148 = any(&v1147);
																					if v1148 {
																						v1152 = and_r(R(core::array::from_fn(|r| vshlq_u32(v1142.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
																						v1154 = ceq_r(v1144, splat(2u32 as u32));
																						v1155 = bic_r(v1147, v1154);
																						v1157 = ceq_r(v1144, splat(3u32 as u32));
																						v1158 = bic_r(v1155, v1157);
																						v1160 = ceq_r(v1144, splat(6u32 as u32));
																						v1161 = bic_r(v1158, v1160);
																						v1166 = bsl_r(v1147, ceq_r(v1152, bsl_r(v1155, bsl_r(v1158, bsl_r(v1161, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32))), v1145);
																						v1169 = v1166;
																						break 'b254;
																					} else {
																						v1169 = v1145;
																						break 'b254;
																					}
																				}
																				v1170 = v1169;
																				v1171 = and_r(v1133, v1170);
																				v1172 = bsl_r(v1171, v1142, splat(4294967295u32 as u32));
																				v1109 = v1172;
																				break 'b229;
																			} else {
																				v1109 = splat(4294967295u32 as u32);
																				break 'b229;
																			}
																		} else {
																			v1109 = splat(4294967295u32 as u32);
																			break 'b229;
																		}
																	} else {
																		v1109 = splat(4294967295u32 as u32);
																		break 'b229;
																	}
																}
																'b240: {
																	v1111 = cne_r(v1109, splat(4294967295u32 as u32));
																	v1112 = and_r(v1017, v1111);
																	v1113 = bic_r(v1017, v1111);
																	v1114 = any(&v1112);
																	if v1114 {
																		v1175 = bsl_r(v1112, and_r(v1109, splat(255u32 as u32)), splat(255u32 as u32));
																		v1178 = v1175;
																		break 'b240;
																	} else {
																		v1178 = splat(255u32 as u32);
																		break 'b240;
																	}
																}
																v1183 = orr_r(ceq_r(and_r(v75, ceq_r(v863, splat(6u32 as u32))), R([vdupq_n_u32(0); 1])), v761);
																v1184 = and_r(v1113, v1183);
																v1185 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(8 * r))));
																v1186 = bsl_r(v1184, v1185, splat(4294967295u32 as u32));
																v1187 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(8 * r))));
																v1188 = bsl_r(v1184, v1187, v1178);
																v1189 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(8 * r))));
																{ let i = words1(iota(0)); stj_u32(v1184, add_r(v1189, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																(v1027, v1028) = (v1186, v1188);
																break 'b215;
															} else {
																(v1027, v1028) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																break 'b215;
															}
														}
														v1030 = add_r(a4, mul_r(splat(4u32 as u32), v740));
														{ let i = words1(v1030); stj_u32(v966, v961, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1036 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v740, splat(1u32 as u32))));
														v1038 = add64(splat64(a1 as u64), cat_w(v1036, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v1036); stj_u32(v966, (lo::<1, 2>(v717)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1043 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v740, splat(2u32 as u32))));
														{ let i = words1(v1043); stj_u32(v966, v719, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1049 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v740, splat(3u32 as u32))));
														v1051 = add64(splat64(a1 as u64), cat_w(v1049, R([vdupq_n_u32(0); 1])));
														v1053 = orr_r(v962, R(core::array::from_fn(|r| vshlq_u32(v774.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
														{ let i = words1(v1049); stj_u32(v966, orr_r(v1053, R(core::array::from_fn(|r| vshlq_u32(v963.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1059 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v740, splat(4u32 as u32))));
														v1061 = add64(splat64(a1 as u64), cat_w(v1059, R([vdupq_n_u32(0); 1])));
														v1062 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
														{ let i = words1(v1059); stj_u32(v966, (lo::<1, 2>(v1062)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1067 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v740, splat(5u32 as u32))));
														v1069 = add64(splat64(a1 as u64), cat_w(v1067, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v1067); stj_u32(v966, (lo::<1, 2>(v715)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v1074 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v740, splat(6u32 as u32))));
														{ let i = words1(v1074); stj_u32(v966, v1027, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														(v1193, v1194, v1195) = (v966, 0u32, splat(0u32 as u32));
														'l220: loop {
															'b232: {
																v1196 = any(&v1193);
																if v1196 {
																	v1215 = clt_r(splat(v1194 as u32), v719);
																	v1216 = and_r(v1193, v1215);
																	v1217 = any(&v1216);
																	if v1217 {
																		'b243: {
																			v1220 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																			v1222 = i915d6dc99bc05848(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1216, a0, v72, v73, v1220, v715, ((v1194 as i64)));
																			v1223 = cat_w(v1222, R([vdupq_n_u32(0); 1]));
																			v1224 = fla((cx.fp as u64).wrapping_add(18688), 8);
																			v1225 = i97a8947ee13eed71(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1216, splat64(a0 as u64), v72, v1223, v1224);
																			v1226 = add_r(v740, splat(8u32 as u32));
																			v1228 = add_r(v1226, splat(4u32.wrapping_mul(v1194) as u32));
																			v1230 = add_r(a4, mul_r(splat(4u32 as u32), v1228));
																			v1232 = add64(splat64(a1 as u64), cat_w(v1230, R([vdupq_n_u32(0); 1])));
																			{ let i = words1(v1230); stj_u32(v1216, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			v1235 = ceq_r(v1225, splat(1u32 as u32));
																			v1236 = and_r(v1216, v1235);
																			v1237 = any(&v1236);
																			if v1237 {
																				v1240 = ld64n((cx.fp as u64).wrapping_add(18688) as u64);
																				v1241 = i7c3336d4a7e17fb3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1236, a1, a4, v1228, v1240);
																				v1242 = cne_r(v1241, splat(4294967295u32 as u32));
																				v1245 = and_r(v1242, cge_r(v1241, v740));
																				v1246 = and_r(v1236, v1245);
																				v1247 = bic_r(v1236, v1245);
																				v1248 = bsl_r(v1246, splat(3u32 as u32), v1225);
																				v1251 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1241, splat(1u32 as u32))));
																				v1253 = add64(splat64(a1 as u64), cat_w(v1251, R([vdupq_n_u32(0); 1])));
																				v1254 = ld_u32(base_on(&v1246, 0u64.wrapping_add((a1 as u64))), ix_on(v1246, v1251), 1);
																				v1255 = bsl_r(v1246, v1254, splat(0u32 as u32));
																				v1256 = any(&v1247);
																				if v1256 {
																					v1299 = v1242;
																					v1300 = and_r(v1247, v1299);
																					v1301 = bic_r(v1247, v1299);
																					v1302 = bsl_r(v1300, splat(2u32 as u32), v1248);
																					v1303 = ld_u32(base_on(&v1300, 0u64.wrapping_add((a1 as u64))), ix_on(v1300, v1251), 1);
																					v1304 = bsl_r(v1300, v1303, v1255);
																					v1305 = any(&v1301);
																					if v1305 {
																						'b255: {
																							v1309 = and_r(v75, cne_r(v863, splat(4294967295u32 as u32)));
																							v1312 = and_r(v1309, splat(if ((v1194 == 0u32)) { u32::MAX } else { 0 }));
																							v1313 = and_r(v1301, v1312);
																							v1314 = bic_r(v1301, v1312);
																							v1315 = any(&v1313);
																							if v1315 {
																								v1318 = bsl_r(v1313, splat(65535u32 as u32), v1304);
																								v1321 = v1318;
																								break 'b255;
																							} else {
																								v1321 = v1304;
																								break 'b255;
																							}
																						}
																						v1322 = any(&v1314);
																						if v1322 {
																							v1325 = ceq_r(v863, splat(4294967295u32 as u32));
																							v1326 = bic_r(v1314, v1325);
																							v1329 = orr_r(v1028, R(core::array::from_fn(|r| vshlq_u32(bsl_r(v1326, v863, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
																							v1332 = bsl_r(v1314, orr_r(v1329, splat(v1194.wrapping_shl(16u32 as u32) as u32)), v1321);
																							(v1259, v1260) = (v1302, v1332);
																							break 'b243;
																						} else {
																							(v1259, v1260) = (v1302, v1321);
																							break 'b243;
																						}
																					} else {
																						(v1259, v1260) = (v1302, v1304);
																						break 'b243;
																					}
																				} else {
																					(v1259, v1260) = (v1248, v1255);
																					break 'b243;
																				}
																			} else {
																				(v1259, v1260) = (v1225, splat(0u32 as u32));
																				break 'b243;
																			}
																		}
																		v1261 = ceq_r(v1259, splat(2u32 as u32));
																		v1263 = orr_r(v1261, ceq_r(v1259, splat(4u32 as u32)));
																		v1266 = orr_r(v1263, ceq_r(v1259, splat(5u32 as u32)));
																		v1267 = and_r(v1216, v1266);
																		v1270 = bsl_r(v1267, orr_r(v1195, splat(1u32.wrapping_shl(v1194 as u32) as u32)), v1195);
																		{ let i = words1(v1230); stj_u32(v1216, v1259, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1274 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1228, splat(1u32 as u32))));
																		{ let i = words1(v1274); stj_u32(v1216, v1260, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1280 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1228, splat(2u32 as u32))));
																		v1282 = add64(splat64(a1 as u64), cat_w(v1280, R([vdupq_n_u32(0); 1])));
																		v1283 = ld64n((cx.fp as u64).wrapping_add(18688) as u64);
																		{ let i = words1(v1280); stj_u32(v1216, (lo::<1, 2>(v1283)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1288 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1228, splat(3u32 as u32))));
																		v1290 = add64(splat64(a1 as u64), cat_w(v1288, R([vdupq_n_u32(0); 1])));
																		v1291 = ld64n((cx.fp as u64).wrapping_add(18688) as u64);
																		{ let i = words1(v1288); stj_u32(v1216, (lo::<1, 2>(shr64(v1291, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v1296 = bic_r(v1216, v960);
																		v1297 = any(&v1296);
																		if v1297 {
																			v1335 = v1194.wrapping_add(1u32);
																			(v1193, v1194, v1195) = (v1296, v1335, v1270);
																			continue 'l220;
																		} else {
																			v1198 = v1270;
																			break 'b232;
																		}
																	} else {
																		v1198 = v1195;
																		break 'b232;
																	}
																} else {
																	v1198 = v1195;
																	break 'b232;
																}
															}
															v1201 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v740, splat(7u32 as u32))));
															{ let i = words1(v1201); stj_u32(v966, v1198, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1208 = bsl_r(v966, add_r(v740, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v719))), v740);
															v1210 = ne64(v716, splat64(v78 as u64));
															v1211 = and_r(v966, v1210);
															v1212 = bsl_r(v1211, splat(if false { u32::MAX } else { 0 }), v425);
															(v748, v749, v750, v751, v752, v753) = (v960, v1208, v964, v961, v962, v1212);
															break 'b128;
														}
													} else {
														(v748, v749, v750, v751, v752, v753) = (v960, v740, v964, v961, v962, v425);
														break 'b128;
													}
												} else {
													(v748, v749, v750, v751, v752, v753) = (v785, v740, v786, v789, v424, v425);
													break 'b128;
												}
											}
										} else {
											(v748, v749, v750, v751, v752, v753) = (v739, v740, v741, v423, v424, v425);
											break 'b128;
										}
									}
									v754 = bic_r(v436, v748);
									v755 = any(&v754);
									if v755 {
										v1338 = v418.wrapping_add(1u32);
										(v417, v418, v419, v420, v421, v422, v423, v424, v425) = (v754, v1338, v461, v749, v748, v750, v751, v752, v753);
										continue 'l33;
									} else {
										(v428, v429, v430) = (v748, v749, v750);
										break 'b45;
									}
								} else {
									(v428, v429, v430) = (v421, v420, v422);
									break 'b45;
								}
							} else {
								(v428, v429, v430) = (v421, v420, v422);
								break 'b45;
							}
						}
						v431 = bic_r(v271, v428);
						v432 = any(&v431);
						if v432 {
							'b62: {
								v1341 = and_r(v431, v189);
								v1342 = any(&v1341);
								if v1342 {
									v1346 = add_r(a4, mul_r(splat(4u32 as u32), v429));
									{ let i = words1(v1346); stj_u32(v1341, splat(8u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1352 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(1u32 as u32))));
									{ let i = words1(v1352); stj_u32(v1341, v125, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1358 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(2u32 as u32))));
									{ let i = words1(v1358); stj_u32(v1341, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1364 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(3u32 as u32))));
									{ let i = words1(v1364); stj_u32(v1341, splat(255u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1370 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(4u32 as u32))));
									{ let i = words1(v1370); stj_u32(v1341, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1376 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(5u32 as u32))));
									{ let i = words1(v1376); stj_u32(v1341, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1382 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(6u32 as u32))));
									{ let i = words1(v1382); stj_u32(v1341, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1388 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(7u32 as u32))));
									{ let i = words1(v1388); stj_u32(v1341, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1392 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(8 * r))));
									{ let i = words1(v201); stj_u32(v1341, v1392, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v1394 = bsl_r(v1341, splat(0u32 as u32), v430);
									v1395 = orr_r(v428, v1341);
									(v1398, v1399) = (v1395, v1394);
									break 'b62;
								} else {
									(v1398, v1399) = (v428, v430);
									break 'b62;
								}
							}
							v1400 = bic_r(v431, v1398);
							v1401 = any(&v1400);
							if v1401 {
								v1404 = add_r(a4, mul_r(splat(4u32 as u32), v429));
								{ let i = words1(v1404); stj_u32(v1400, splat(6u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1410 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(1u32 as u32))));
								{ let i = words1(v1410); stj_u32(v1400, v125, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1416 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(2u32 as u32))));
								{ let i = words1(v1416); stj_u32(v1400, v111, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1422 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(3u32 as u32))));
								{ let i = words1(v1422); stj_u32(v1400, splat(255u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1428 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(4u32 as u32))));
								{ let i = words1(v1428); stj_u32(v1400, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1434 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(5u32 as u32))));
								{ let i = words1(v1434); stj_u32(v1400, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v1440 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(6u32 as u32))));
								{ let i = words1(v1440); stj_u32(v1400, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								(v1446, v1447, v1448, v1449, v1450) = (v1400, 0u32, v1399, v1398, splat(0u32 as u32));
								'l71: loop {
									'b82: {
										v1451 = any(&v1446);
										if v1451 {
											v1460 = clt_r(splat(v1447 as u32), v111);
											v1461 = and_r(v1446, v1460);
											v1462 = any(&v1461);
											if v1462 {
												'b98: {
													v1466 = icf207c10b5b2b4e8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1461, a0, v72, v73, v110, v110, ((v1447 as i64)));
													v1468 = ceq_r(v1466, splat(4294967295u32 as u32));
													v1469 = and_r(v1461, v1468);
													v1470 = bsl_r(v1469, splat(8u32 as u32), v1448);
													v1471 = orr_r(v1449, v1469);
													v1472 = bic_r(v1461, v1471);
													v1473 = any(&v1472);
													if v1473 {
														'b106: {
															v1476 = cat_w(v1466, R([vdupq_n_u32(0); 1]));
															v1477 = fla((cx.fp as u64).wrapping_add(14080), 8);
															v1478 = i97a8947ee13eed71(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1472, splat64(a0 as u64), v72, v1476, v1477);
															v1479 = add_r(v429, splat(8u32 as u32));
															v1481 = add_r(v1479, splat(4u32.wrapping_mul(v1447) as u32));
															v1483 = ceq_r(v1478, splat(1u32 as u32));
															v1484 = and_r(v1472, v1483);
															v1485 = bic_r(v1472, v1483);
															v1486 = any(&v1484);
															if v1486 {
																v1495 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
																v1496 = i7c3336d4a7e17fb3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v1484, a1, a4, v429, v1495);
																v1498 = ceq_r(v1496, splat(4294967295u32 as u32));
																v1499 = and_r(v1484, v1498);
																v1500 = bsl_r(v1499, splat(6u32 as u32), v1470);
																v1501 = orr_r(v1471, v1499);
																v1502 = bic_r(v1484, v1501);
																v1503 = bsl_r(v1502, splat(2u32 as u32), v1478);
																v1506 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1496, splat(1u32 as u32))));
																v1509 = ld_u32(base_on(&v1502, 0u64.wrapping_add((a1 as u64))), ix_on(v1502, v1506), 1);
																v1510 = bsl_r(v1502, v1509, splat(0u32 as u32));
																(v1513, v1514, v1515, v1516) = (v1503, v1500, v1501, v1510);
																break 'b106;
															} else {
																(v1513, v1514, v1515, v1516) = (v1478, v1470, v1471, splat(0u32 as u32));
																break 'b106;
															}
														}
														v1518 = ceq_r(v1513, splat(6u32 as u32));
														v1519 = and_r(v1485, v1518);
														v1520 = bic_r(v1485, v1518);
														v1521 = bsl_r(v1519, splat(6u32 as u32), v1514);
														v1522 = orr_r(v1515, v1519);
														v1524 = ceq_r(v1513, splat(0u32 as u32));
														v1525 = and_r(v1520, v1524);
														v1526 = bsl_r(v1525, splat(8u32 as u32), v1521);
														v1527 = orr_r(v1522, v1525);
														v1528 = bic_r(v1472, v1527);
														v1529 = any(&v1528);
														if v1529 {
															v1533 = bsl_r(v1528, orr_r(v1450, splat(1u32.wrapping_shl(v1447 as u32) as u32)), v1450);
															v1535 = add_r(a4, mul_r(splat(4u32 as u32), v1481));
															{ let i = words1(v1535); stj_u32(v1528, v1513, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1541 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1481, splat(1u32 as u32))));
															{ let i = words1(v1541); stj_u32(v1528, v1516, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1547 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1481, splat(2u32 as u32))));
															v1549 = add64(splat64(a1 as u64), cat_w(v1547, R([vdupq_n_u32(0); 1])));
															v1550 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
															{ let i = words1(v1547); stj_u32(v1528, (lo::<1, 2>(v1550)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v1555 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v1481, splat(3u32 as u32))));
															v1557 = add64(splat64(a1 as u64), cat_w(v1555, R([vdupq_n_u32(0); 1])));
															v1558 = ld64n((cx.fp as u64).wrapping_add(14080) as u64);
															{ let i = words1(v1555); stj_u32(v1528, (lo::<1, 2>(shr64(v1558, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															(v1489, v1490, v1491) = (v1527, v1526, v1533);
															break 'b98;
														} else {
															(v1489, v1490, v1491) = (v1527, v1526, v1450);
															break 'b98;
														}
													} else {
														(v1489, v1490, v1491) = (v1471, v1470, v1450);
														break 'b98;
													}
												}
												v1492 = bic_r(v1461, v1489);
												v1493 = any(&v1492);
												if v1493 {
													v1565 = v1447.wrapping_add(1u32);
													(v1446, v1447, v1448, v1449, v1450) = (v1492, v1565, v1490, v1489, v1491);
													continue 'l71;
												} else {
													(v1453, v1454, v1455) = (v1489, v1491, v1490);
													break 'b82;
												}
											} else {
												(v1453, v1454, v1455) = (v1449, v1450, v1448);
												break 'b82;
											}
										} else {
											(v1453, v1454, v1455) = (v1449, v1450, v1448);
											break 'b82;
										}
									}
									v1456 = bic_r(v1400, v1453);
									v1457 = any(&v1456);
									if v1457 {
										v1570 = add_r(a4, mul_r(splat(4u32 as u32), add_r(v429, splat(7u32 as u32))));
										{ let i = words1(v1570); stj_u32(v1456, v1454, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v1574 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(8 * r))));
										{ let i = words1(v201); stj_u32(v1456, v1574, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v1576 = bsl_r(v1456, splat(0u32 as u32), v1455);
										v90 = v1576;
										break 'b4;
									} else {
										v90 = v1455;
										break 'b4;
									}
								}
							} else {
								v90 = v1399;
								break 'b4;
							}
						} else {
							v90 = v430;
							break 'b4;
						}
					}
				} else {
					v90 = v269;
					break 'b4;
				}
			}
		} else {
			v90 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v90;
}


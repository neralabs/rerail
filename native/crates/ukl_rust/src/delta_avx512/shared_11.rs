//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `merge_count_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i17c10b17c717a3a8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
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
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v127: R<1>;
	let mut v123: u32;
	let mut v125: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v135: u64;
	let mut v136: u32;
	let mut v141: R<1>;
	let mut v146: u64;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: u32;
	let mut v159: u32;
	v6 = k;
	v37 = 0u32;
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
					sta_u32(add64(v69, splat64(0u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(4u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(8u64 as u64)), v72, splat(0u32 as u32));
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
					(v85, v86, v87) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					'l13: loop {
						'b18: {
							v93 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v94 = a4.wrapping_add(v93);
							v95 = a5.wrapping_add(v93);
							v100 = (((v94.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								'b19: {
									v111 = (((v95.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v112 = (v111 != 0u32);
									if v112 {
										v127 = splat(if v112 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v123 = (((v95.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v125 = bsl_r(v61, splat(if ((v123 != 0u32)) { u32::MAX } else { 0 }), splat(if v112 { u32::MAX } else { 0 }));
										v127 = v125;
										break 'b19;
									}
								}
								v128 = bsl_r(v61, v127, v86);
								v130 = bsl_r(v61, ceq_r(v128, R([vdupq_n_u32(0); 1])), splat(if v101 { u32::MAX } else { 0 }));
								(v115, v116) = (v130, v128);
								break 'b18;
							} else {
								(v115, v116) = (splat(if v101 { u32::MAX } else { 0 }), v86);
								break 'b18;
							}
						}
						'b22: {
							v117 = v115;
							v118 = and_r(v61, v117);
							v119 = any(&v118);
							if v119 {
								v135 = v94.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v136 = (((v135 as u64)) as *const u32).read_unaligned();
								(((v135 as u64)) as *mut u32).write_unaligned(v136.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v141 = bic_r(v61, v117);
							if v119 {
								v146 = a1.wrapping_add((((v85.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v150 = id041d8fe503eac77(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v52, v146, a2.wrapping_add(((v85.wrapping_mul(v51) as u64))), a3, v94, v95);
								v151 = bsl_r(v118, v150, v87);
								v154 = v151;
								break 'b25;
							} else {
								v154 = v87;
								break 'b25;
							}
						}
						v155 = bsl_r(v141, splat(0u32 as u32), v154);
						v156 = (words1(v155)[first(&v61)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v94, a3, v156);
						if v62 {
							v159 = v85.wrapping_add(1u32);
							if v62 {
								if ((v159 < v47)) {
									(v85, v86, v87) = (v159, v116, v155);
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

/// `claim`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i17e42f4adafc5751(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v8: R<1>;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	v1 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 1]);
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19, v20, v21) = (v1, splat(v15 as u32), splat(v7 as u32), v8, splat(v7 as u32));
	'l1: loop {
		'b4: {
			v23 = sub_r(add_r(v18, splat(a3 as u32)), splat(1u32 as u32));
			v26 = and_r(v23, splat(((!a3.wrapping_sub(1u32))) as u32));
			v27 = cat_w(v26, R([vdupq_n_u32(0); 1]));
			v30 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v17, a0, a1, add64(v27, splat64(((a2 as u64)) as u64)));
			v32 = ceq_r(v30, R([vdupq_n_u32(0); 1]));
			v33 = and_r(v17, v32);
			v34 = bsl_r(v33, splat(4294967295u32 as u32), v19);
			v35 = orr_r(v20, v33);
			v36 = bic_r(v17, v35);
			v37 = any(&v36);
			if v37 {
				v40 = { let a = [(v14 as u64); 16]; let xs = words1(v18); let ys = words1(add_r(v26, splat(a2 as u32))); let b = bits(&v36); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v41 = bsl_r(v36, v40, v21);
				v43 = ceq_r(v41, v18);
				v44 = and_r(v36, v43);
				v45 = bsl_r(v44, v26, v34);
				v46 = orr_r(v35, v44);
				v47 = bic_r(v36, v46);
				v48 = bsl_r(v47, v41, v18);
				(v51, v52, v53, v54) = (v46, v48, v45, v41);
				break 'b4;
			} else {
				(v51, v52, v53, v54) = (v35, v18, v34, v21);
				break 'b4;
			}
		}
		v55 = bic_r(v17, v51);
		v56 = any(&v55);
		if v56 {
			(v17, v18, v19, v20, v21) = (v55, v52, v53, v51, v54);
			continue 'l1;
		} else {
			return v53;
		}
	}
}

/// `pl_kf`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i17eda0d3e8623dba(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v0: R<1>;
	let mut v13: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v38: u32;
	let mut v36: u32;
	let mut v40: u64;
	let mut v46: u32;
	let mut v44: u32;
	let mut v48: u64;
	let mut v54: u32;
	let mut v52: u32;
	let mut v56: u64;
	let mut v62: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v70: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v78: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v86: u32;
	let mut v84: u32;
	let mut v88: u64;
	let mut v94: u32;
	let mut v92: u32;
	let mut v96: u64;
	let mut v102: u32;
	let mut v100: u32;
	let mut v104: u64;
	'b3: {
		v0 = k;
		v13 = (((a1 as u64)) as *const u64).read_unaligned();
		v15 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v21 = (((a1.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v23 = (((a1.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v25 = (((a1.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v27 = (((a1.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v29 = (((a1.wrapping_add(64u64) as u64)) as *const u64).read_unaligned();
		v30 = (cx.fp as u64 + 8192);
		{ let f = [(a0 as u64); 16]; core::ptr::copy(f[first(&v0)] as *const u8, (v30 as u64) as *mut u8, 176); }
		v32 = (cx.fp as u64 + 8368);
		if ((v13 == 18446744073709551615u64)) {
			v38 = 4294967295u32;
			break 'b3;
		} else {
			v36 = (v13 as u32);
			v38 = v36;
			break 'b3;
		}
	}
	'b6: {
		(((v32 as u64)) as *mut u32).write_unaligned(v38);
		v40 = (cx.fp as u64 + 8372);
		if ((v15 == 18446744073709551615u64)) {
			v46 = 4294967295u32;
			break 'b6;
		} else {
			v44 = (v15 as u32);
			v46 = v44;
			break 'b6;
		}
	}
	'b9: {
		(((v40 as u64)) as *mut u32).write_unaligned(v46);
		v48 = (cx.fp as u64 + 8376);
		if ((v17 == 18446744073709551615u64)) {
			v54 = 4294967295u32;
			break 'b9;
		} else {
			v52 = (v17 as u32);
			v54 = v52;
			break 'b9;
		}
	}
	'b12: {
		(((v48 as u64)) as *mut u32).write_unaligned(v54);
		v56 = (cx.fp as u64 + 8380);
		if ((v19 == 18446744073709551615u64)) {
			v62 = 4294967295u32;
			break 'b12;
		} else {
			v60 = (v19 as u32);
			v62 = v60;
			break 'b12;
		}
	}
	'b15: {
		(((v56 as u64)) as *mut u32).write_unaligned(v62);
		v64 = (cx.fp as u64 + 8384);
		if ((v21 == 18446744073709551615u64)) {
			v70 = 4294967295u32;
			break 'b15;
		} else {
			v68 = (v21 as u32);
			v70 = v68;
			break 'b15;
		}
	}
	'b18: {
		(((v64 as u64)) as *mut u32).write_unaligned(v70);
		v72 = (cx.fp as u64 + 8388);
		if ((v23 == 18446744073709551615u64)) {
			v78 = 4294967295u32;
			break 'b18;
		} else {
			v76 = (v23 as u32);
			v78 = v76;
			break 'b18;
		}
	}
	'b21: {
		(((v72 as u64)) as *mut u32).write_unaligned(v78);
		v80 = (cx.fp as u64 + 8392);
		if ((v25 == 18446744073709551615u64)) {
			v86 = 4294967295u32;
			break 'b21;
		} else {
			v84 = (v25 as u32);
			v86 = v84;
			break 'b21;
		}
	}
	'b24: {
		(((v80 as u64)) as *mut u32).write_unaligned(v86);
		v88 = (cx.fp as u64 + 8396);
		if ((v27 == 18446744073709551615u64)) {
			v94 = 4294967295u32;
			break 'b24;
		} else {
			v92 = (v27 as u32);
			v94 = v92;
			break 'b24;
		}
	}
	'b27: {
		(((v88 as u64)) as *mut u32).write_unaligned(v94);
		v96 = (cx.fp as u64 + 8400);
		if ((v29 == 18446744073709551615u64)) {
			v102 = 4294967295u32;
			break 'b27;
		} else {
			v100 = (v29 as u32);
			v102 = v100;
			break 'b27;
		}
	}
	(((v96 as u64)) as *mut u32).write_unaligned(v102);
	v104 = (cx.fp as u64 + 15360);
	{ let f = [(v30 as u64); 16]; core::ptr::copy(f[first(&v0)] as *const u8, (v104 as u64) as *mut u8, 216); }
	return ;
}

/// `ord_a1`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i17f594a1b0a79e33(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v2: R<1>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v16: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v24: u32;
	let mut v21: u32;
	let mut v22: bool;
	let mut v30: u64;
	let mut v40: u32;
	'b4: {
		v2 = k;
		v11 = (((a0.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
		v13 = (((a0.wrapping_add(132u64) as u64)) as *const u32).read_unaligned();
		v15 = (((a0.wrapping_add(120u64) as u64)) as *const u32).read_unaligned();
		v16 = (v11 as u64);
		if ((64u64 < v16)) {
			(v19, v20) = (0u32, 64u64);
			'l3: loop {
				v21 = v19.wrapping_add(1u32);
				v22 = any(&v2);
				if v22 {
					v30 = v20.wrapping_mul(16u64);
					if v22 {
						if ((v30 < v16)) {
							(v19, v20) = (v21, v30);
							continue 'l3;
						} else {
							v24 = v21;
							break 'b4;
						}
					} else {
						v24 = v21;
						break 'b4;
					}
				} else {
					v24 = v21;
					break 'b4;
				}
			}
		} else {
			v24 = 0u32;
			break 'b4;
		}
	}
	'b11: {
		if ((v24.checked_rem(2u32).unwrap_or(0) == 0u32)) {
			v40 = v13;
			break 'b11;
		} else {
			v40 = v15;
			break 'b11;
		}
	}
	return v40;
}

/// `src_place_pass`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i181af41138a2787f(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32, a3: R<2>, a4: u32, a5: R<1>, a6: R<1>, a7: R<1>) {
	let mut v0: R<1>;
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
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v47: R<2>;
	let mut v52: R<1>;
	v0 = k;
	v11 = (l64(a0)[first(&v0)] as u64);
	v13 = eq64(a0, splat64(v11 as u64));
	v14 = bic_r(v0, v13);
	v15 = (l64(a1)[first(&v0)] as u64);
	v17 = eq64(a1, splat64(v15 as u64));
	v18 = bic_r(v0, v17);
	v19 = orr_r(v14, v18);
	v20 = (l64(a3)[first(&v0)] as u64);
	v22 = eq64(a3, splat64(v20 as u64));
	v23 = bic_r(v0, v22);
	v24 = orr_r(v19, v23);
	v25 = any(&v24);
	if v25 {
		v29 = add64(a1, splat64(((a2.wrapping_add(4u32) as u64)) as u64));
		v30 = lda_u32(v29, v0);
		v32 = cne_r(v30, splat(0u32 as u32));
		v33 = bic_r(v0, v32);
		v34 = bsl_r(v33, splat(a4 as u32), a5);
		v35 = lda_u32(v29, v0);
		v37 = cne_r(v35, splat(0u32 as u32));
		v38 = bic_r(v0, v37);
		v39 = bsl_r(v38, a5, splat(a4 as u32));
		v42 = lda_u32(add64(a1, splat64(((a2 as u64)) as u64)), v0);
		v43 = ic2450e6d88b0ab3c(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a3, v34, a6, v42, a7);
		v47 = add64(a3, cat_w(add_r(v39, mul_r(splat(4u32 as u32), v43)), R([vdupq_n_u32(0); 1])));
		v52 = lda_u32(add64(a3, cat_w(add_r(v34, mul_r(splat(4u32 as u32), a7)), R([vdupq_n_u32(0); 1]))), v0);
		sta_u32(v47, v0, v52);
		return ;
	} else {
		ie6e4c3c595d66333(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, a2, v20, a4, a5, a6, a7);
		return ;
	}
}

/// `order_open_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i183cec02bb746e99(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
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
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v127: R<1>;
	let mut v123: u32;
	let mut v125: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v135: u64;
	let mut v136: u32;
	let mut v141: R<1>;
	let mut v146: u64;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: u32;
	let mut v159: u32;
	v6 = k;
	v37 = 0u32;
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
					sta_u32(add64(v69, splat64(0u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(4u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(8u64 as u64)), v72, splat(0u32 as u32));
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
					(v85, v86, v87) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					'l13: loop {
						'b18: {
							v93 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v94 = a4.wrapping_add(v93);
							v95 = a5.wrapping_add(v93);
							v100 = (((v94.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								'b19: {
									v111 = (((v95.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v112 = (v111 != 0u32);
									if v112 {
										v127 = splat(if v112 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v123 = (((v95.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v125 = bsl_r(v61, splat(if ((v123 != 0u32)) { u32::MAX } else { 0 }), splat(if v112 { u32::MAX } else { 0 }));
										v127 = v125;
										break 'b19;
									}
								}
								v128 = bsl_r(v61, v127, v86);
								v130 = bsl_r(v61, ceq_r(v128, R([vdupq_n_u32(0); 1])), splat(if v101 { u32::MAX } else { 0 }));
								(v115, v116) = (v130, v128);
								break 'b18;
							} else {
								(v115, v116) = (splat(if v101 { u32::MAX } else { 0 }), v86);
								break 'b18;
							}
						}
						'b22: {
							v117 = v115;
							v118 = and_r(v61, v117);
							v119 = any(&v118);
							if v119 {
								v135 = v94.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v136 = (((v135 as u64)) as *const u32).read_unaligned();
								(((v135 as u64)) as *mut u32).write_unaligned(v136.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v141 = bic_r(v61, v117);
							if v119 {
								v146 = a1.wrapping_add((((v85.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v150 = i16850dd2a17c6d9d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v52, v146, a2.wrapping_add(((v85.wrapping_mul(v51) as u64))), a3, v94, v95);
								v151 = bsl_r(v118, v150, v87);
								v154 = v151;
								break 'b25;
							} else {
								v154 = v87;
								break 'b25;
							}
						}
						v155 = bsl_r(v141, splat(0u32 as u32), v154);
						v156 = (words1(v155)[first(&v61)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v94, a3, v156);
						if v62 {
							v159 = v85.wrapping_add(1u32);
							if v62 {
								if ((v159 < v47)) {
									(v85, v86, v87) = (v159, v116, v155);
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

/// `wave_seed_open_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i184038d5482f694d(cx: Cx) {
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
	i1d5a93acbb4ca685(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `po_kind`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1841ad0137f65ced(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v20: R<1>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v30: R<2>;
	let mut v28: R<2>;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0)] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = any(&v16);
		if v17 {
			v20 = lda_u32(add64(a0, splat64(180u64 as u64)), v0);
			v22 = lda_u64(add64(a1, splat64(24u64 as u64)), v0);
			v24 = lda_u64(add64(a1, splat64(32u64 as u64)), v0);
			v25 = i30b59086b1f2463c(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v22, v24, a2);
			v26 = i8af14d6d2dc8bd7f(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v20, v25, splat(4u32 as u32));
			v30 = v26;
			break 'b3;
		} else {
			v28 = iac1d5f8e7548a315(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, a2);
			v30 = v28;
			break 'b3;
		}
	}
	return v30;
}

/// `wave_retract_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i185fbaa68140535e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v110, 176);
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
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v86, a3, v142);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `runs_first`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i188aea2998c11a4b(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v11: u64;
	let mut v13: u64;
	let mut v14: R<1>;
	let mut v19: R<1>;
	let mut v23: R<1>;
	v2 = k;
	v9 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v11 = a0.wrapping_add(((v9 as u64)));
	v13 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
	v14 = mul_r(splat(4u32 as u32), a1);
	v19 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v14), 1);
	v23 = { let a = at(0u64.wrapping_add((v11 as u64)), v19, 4); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v2); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
	return ceq_r(v23, add_r(a1, splat(1u32 as u32)));
}

/// `enc_dict_limit`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1898abbde9055c6e(cx: Cx, k: R<1>, a0: R<2>) -> R<2> {
	let mut v4: R<1>;
	let mut v7: u64;
	let mut v9: u32;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: u64;
	let mut v29: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v42: R<2>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v43: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v92: R<2>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v109: R<1>;
	'b5: {
		v4 = k;
		v7 = 0u64;
		v9 = 0u32;
		v14 = (l64(a0)[first(&v4)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = any(&v17);
		if v18 {
			v21 = cne_r(lda_u8(add64(a0, splat64(88u64 as u64)), v4), R([vdupq_n_u32(0); 1]));
			v22 = v21;
			v23 = and_r(v4, v22);
			v24 = bic_r(v4, v23);
			v25 = any(&v24);
			if v25 {
				(v33, v34, v35, v36, v37, v38, v39) = (v24, splat(1u32 as u32), splat(v9 as u32), splat64(v7 as u64), splat64(v7 as u64), splat64(0u64 as u64), splat64(v7 as u64));
				'l6: loop {
					'b11: {
						v40 = any(&v33);
						if v40 {
							v45 = add64(a0, splat64(160u64 as u64));
							v46 = lda_u32(v45, v33);
							v48 = clt_r(v46, splat(32u32 as u32));
							v49 = and_r(v33, v48);
							v50 = bic_r(v33, v48);
							v51 = lda_u32(v45, v49);
							v53 = bsl_r(v50, splat(32u32 as u32), bsl_r(v49, v51, v35));
							v55 = clt_r(v34, v53);
							v56 = and_r(v33, v55);
							v57 = any(&v56);
							if v57 {
								'b14: {
									v61 = lda_u32(add64(a0, splat64(84u64 as u64)), v56);
									v62 = cat_w(v61, R([vdupq_n_u32(0); 1]));
									v63 = cat_w(v34, R([vdupq_n_u32(0); 1]));
									v68 = bsl_w(v56, add64(shr64(add64(mul64(v62, v63), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), v36);
									v69 = add64(a0, splat64(240u64 as u64));
									v70 = lda_u64(v69, v56);
									v72 = ge64(v68, v70);
									v73 = and_r(v56, v72);
									v74 = bic_r(v56, v73);
									v75 = bic_r(v74, v23);
									v76 = any(&v75);
									if v76 {
										v79 = lda_u64(v69, v75);
										v82 = mul64(sub64(sub64(v79, v68), splat64(1u64 as u64)), splat64(64u64 as u64));
										v83 = lda_u32(v45, v75);
										v84 = cat_w(v83, R([vdupq_n_u32(0); 1]));
										v85 = bsl_w(v75, { let w0 = l64(v82); let w1 = l64(v84); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2]));
										v86 = shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v63), splat(63)));
										v88 = lt64(v86, v85);
										v89 = and_r(v75, v88);
										v90 = bic_r(v75, v88);
										v92 = bsl_w(v90, v85, bsl_w(v89, v86, v37));
										v94 = lt64(v38, v92);
										v95 = and_r(v75, v94);
										v96 = bic_r(v75, v94);
										v98 = bsl_w(v96, v38, bsl_w(v95, v92, v39));
										v99 = bsl_w(v75, v98, v38);
										(v102, v103, v104) = (v92, v99, v98);
										break 'b14;
									} else {
										(v102, v103, v104) = (v37, v38, v39);
										break 'b14;
									}
								}
								v105 = bic_r(v56, v23);
								v106 = any(&v105);
								if v106 {
									v109 = bsl_r(v105, add_r(v34, splat(1u32 as u32)), v34);
									(v33, v34, v35, v36, v37, v38, v39) = (v105, v109, v53, v68, v102, v103, v104);
									continue 'l6;
								} else {
									v42 = v103;
									break 'b11;
								}
							} else {
								v42 = v38;
								break 'b11;
							}
						} else {
							v42 = v38;
							break 'b11;
						}
					}
					v43 = bsl_w(v24, v42, splat64(0u64 as u64));
					v29 = v43;
					break 'b5;
				}
			} else {
				v29 = splat64(0u64 as u64);
				break 'b5;
			}
		} else {
			v27 = i5c687eefac105b19(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v14);
			v29 = splat64(v27 as u64);
			break 'b5;
		}
	}
	return v29;
}

/// `rel_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i18bf3199e3bc03f9(cx: Cx, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v4: u64;
	let mut v6: R<1>;
	let mut v7: R<1>;
	let mut v8: bool;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v18: R<1>;
	let mut v16: u32;
	'b3: {
		v2 = k;
		v4 = (l64(a0)[first(&v2)] as u64);
		v6 = eq64(a0, splat64(v4 as u64));
		v7 = bic_r(v2, v6);
		v8 = any(&v7);
		if v8 {
			v11 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
			v13 = lda_u32(add64(a0, splat64(40u64 as u64)), v2);
			v14 = add_r(v11, v13);
			v18 = v14;
			break 'b3;
		} else {
			v16 = ia474086ddcad27ba(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v4);
			v18 = splat(v16 as u32);
			break 'b3;
		}
	}
	return v18;
}

/// `order_fences_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i18d5dd779241a891(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v4: R<1>;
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
	let mut v77: R<1>;
	let mut v82: u32;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v89: u32;
	let mut v90: bool;
	let mut v93: R<1>;
	let mut v105: R<1>;
	let mut v101: u32;
	let mut v103: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v106: R<1>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v133: R<2>;
	v4 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64 + 7936);
	v50 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64 + 47104);
	{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v4)] as *const u8, (v50 as u64) as *mut u8, 176); }
	{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v4)] as *const u8, (v49 as u64) as *mut u8, 176); }
	v55 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v59 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, a5, a3, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v47) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v77 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(16u32) as u32), a28);
			v82 = (((v73.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v83 = cge_r(v77, splat(v82 as u32));
			v84 = v83;
			v85 = bic_r(v4, v84);
			v86 = any(&v85);
			if v86 {
				'b8: {
					v89 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v90 = (v89 != 0u32);
					if v90 {
						v105 = splat(if v90 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v101 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v103 = bsl_r(v85, splat(if ((v101 != 0u32)) { u32::MAX } else { 0 }), splat(if v90 { u32::MAX } else { 0 }));
						v105 = v103;
						break 'b8;
					}
				}
				v106 = bsl_r(v85, v105, v83);
				v93 = v106;
				break 'b7;
			} else {
				v93 = v83;
				break 'b7;
			}
		}
		v94 = v93;
		v95 = and_r(v4, v94);
		v96 = bic_r(v4, v95);
		v97 = any(&v96);
		if v97 {
			v108 = fla(cx.fp as u64 + 19968, 144);
			v109 = fla(cx.fp as u64 + 24576, 144);
			i7fcdb18a2f8fe4bb(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v96, v49, v63, v66);
			v111 = fla(cx.fp as u64 + 44544, 144);
			cpy(at((cx.fp as u64 + 24576), iota(0), 144), at((cx.fp as u64 + 44544), iota(0), 144), &v96, 144);
			cpy(at((cx.fp as u64 + 19968), iota(0), 144), at((cx.fp as u64 + 24576), iota(0), 144), &v96, 144);
			v115 = (((v63.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v116 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v96, v49, v115);
			v117 = fla(cx.fp as u64 + 20092, 144);
			v118 = ld_u32(((cx.fp as u64 + 20092)) as *const u8, iota(0), 144);
			v120 = add_r(v118, mul_r(splat(8u32 as u32), v77));
			v122 = add64(splat64(v116 as u64), cat_w(v120, R([vdupq_n_u32(0); 1])));
			v123 = fla(cx.fp as u64 + 20088, 144);
			v124 = ld_u32(((cx.fp as u64 + 20088)) as *const u8, iota(0), 144);
			v127 = add_r(v124, mul_r(mul_r(splat(4u32 as u32), v77), splat(64u32 as u32)));
			v130 = ld_u32((0u64.wrapping_add((v116 as u64))) as *const u8, ix_on(v96, v127), 1);
			v131 = fla(cx.fp as u64 + 20048, 144);
			v132 = ld_u32(((cx.fp as u64 + 20048)) as *const u8, iota(0), 144);
			v133 = i06be970aa5c4b566(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v96, v108, v130, v132);
			{ let i = words1(v120); stj_u64(v96, v133, |j| ((0u64.wrapping_add((v116 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			return ;
		} else {
			return ;
		}
	}
}

/// `k0_walk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i18e4a69b8ffb368a(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v7: u32;
	let mut v46: u64;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: u64;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: u64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v125: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v160: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v177: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v194: R<2>;
	let mut v195: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v210: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v217: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v230: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v240: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v284: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: bool;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v293: R<1>;
	let mut v295: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v313: R<2>;
	let mut v314: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v324: bool;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v342: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v340: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v352: bool;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: bool;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: bool;
	let mut v365: R<1>;
	let mut v367: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: bool;
	let mut v402: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: bool;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v412: bool;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: bool;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: bool;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v386: R<2>;
	let mut v387: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: i64;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: bool;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: bool;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v452: R<1>;
	let mut v453: u32;
	let mut v454: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: bool;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: bool;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v475: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: bool;
	let mut v489: R<1>;
	'b5: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
		v46 = (l64(a0)[first(&v1)] as u64);
		v48 = eq64(a0, splat64(v46 as u64));
		v49 = bic_r(v1, v48);
		v50 = (l64(a1)[first(&v1)] as u64);
		v52 = eq64(a1, splat64(v50 as u64));
		v53 = bic_r(v1, v52);
		v54 = orr_r(v49, v53);
		v55 = (l64(a3)[first(&v1)] as u64);
		v57 = eq64(a3, splat64(v55 as u64));
		v58 = bic_r(v1, v57);
		v59 = orr_r(v54, v58);
		v60 = any(&v59);
		if v60 {
			'b6: {
				v62 = i939b60c55bfa1f2a(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v1, a0, a2);
				v63 = v62;
				v64 = and_r(v1, v63);
				v65 = any(&v64);
				if v65 {
					v71 = i9302dcac8d74f47c(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v64, a0, a1, a2, a3);
					(v74, v75) = (v64, v71);
					break 'b6;
				} else {
					(v74, v75) = (v6, splat(v7 as u32));
					break 'b6;
				}
			}
			v76 = bic_r(v1, v74);
			v77 = any(&v76);
			if v77 {
				'b11: {
					v79 = i8b3f3e5d3900307e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v76, a0, a2);
					v82 = cne_r(and_r(v79, splat(65535u32 as u32)), splat(21u32 as u32));
					v83 = and_r(v76, v82);
					v84 = any(&v83);
					if v84 {
						sta_u32(a3, v83, a2);
						v88 = bsl_r(v83, splat(4u32 as u32), v75);
						v89 = orr_r(v74, v83);
						(v92, v93) = (v89, v88);
						break 'b11;
					} else {
						(v92, v93) = (v74, v75);
						break 'b11;
					}
				}
				v94 = bic_r(v76, v92);
				v95 = any(&v94);
				if v95 {
					v97 = add64(a0, splat64(8u64 as u64));
					v98 = lda_u64(v97, v94);
					v99 = add64(a0, splat64(32u64 as u64));
					v100 = lda_u64(v97, v94);
					v101 = i31dec7980899cff0(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v94, v98, v99, v100, a2);
					(v104, v105, v106, v107, v108, v109) = (v94, v101, splat(v7 as u32), splat(0u32 as u32), splat(v7 as u32), splat(4294967295u32 as u32));
					'l14: loop {
						'b19: {
							v110 = any(&v104);
							if v110 {
								v120 = cne_r(v105, splat(4294967295u32 as u32));
								v121 = and_r(v104, v120);
								v122 = any(&v121);
								if v122 {
									v125 = i8b3f3e5d3900307e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v121, a0, v105);
									v129 = bsl_r(v121, R(core::array::from_fn(|r| vshlq_u32(and_r(v125, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), v106);
									v131 = ceq_r(v129, splat(26u32 as u32));
									v132 = and_r(v121, v131);
									v134 = ceq_r(v107, splat(0u32 as u32));
									v135 = and_r(v132, v134);
									v136 = bic_r(v132, v134);
									v138 = bsl_r(v136, v109, bsl_r(v135, v105, v108));
									v139 = bsl_r(v132, v138, v109);
									v141 = bsl_r(v132, add_r(v107, splat(1u32 as u32)), v107);
									v142 = bic_r(v121, v92);
									v143 = any(&v142);
									if v143 {
										v146 = i2514b4a18cf984fc(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v142, a0, a2, v105);
										v147 = bsl_r(v142, v146, v105);
										(v104, v105, v106, v107, v108, v109) = (v142, v147, v129, v141, v138, v139);
										continue 'l14;
									} else {
										(v112, v113) = (v141, v139);
										break 'b19;
									}
								} else {
									(v112, v113) = (v107, v109);
									break 'b19;
								}
							} else {
								(v112, v113) = (v107, v109);
								break 'b19;
							}
						}
						'b24: {
							v115 = cne_r(v112, splat(1u32 as u32));
							v116 = and_r(v94, v115);
							v117 = any(&v116);
							if v117 {
								sta_u32(a3, v116, a2);
								v151 = bsl_r(v116, splat(5u32 as u32), v93);
								v152 = orr_r(v92, v116);
								(v155, v156) = (v152, v151);
								break 'b24;
							} else {
								(v155, v156) = (v92, v93);
								break 'b24;
							}
						}
						v157 = bic_r(v94, v155);
						v158 = any(&v157);
						if v158 {
							'b29: {
								v160 = i498b3148f62ac669(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v157, a0, v113, 29u32);
								v162 = cne_r(v160, splat(4294967295u32 as u32));
								v163 = and_r(v157, v162);
								v164 = any(&v163);
								if v164 {
									sta_u32(a3, v163, v113);
									v168 = bsl_r(v163, splat(6u32 as u32), v156);
									v169 = orr_r(v155, v163);
									(v172, v173) = (v169, v168);
									break 'b29;
								} else {
									(v172, v173) = (v155, v156);
									break 'b29;
								}
							}
							v174 = bic_r(v157, v172);
							v175 = any(&v174);
							if v175 {
								'b34: {
									v177 = i498b3148f62ac669(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v174, a0, a2, 28u32);
									v179 = cne_r(v177, splat(4294967295u32 as u32));
									v180 = and_r(v174, v179);
									v181 = any(&v180);
									if v181 {
										sta_u32(a3, v180, a2);
										v185 = bsl_r(v180, splat(7u32 as u32), v173);
										v186 = orr_r(v172, v180);
										(v189, v190) = (v186, v185);
										break 'b34;
									} else {
										(v189, v190) = (v172, v173);
										break 'b34;
									}
								}
								v191 = bic_r(v174, v189);
								v192 = any(&v191);
								if v192 {
									v194 = fla(cx.fp as u64 + 1792, 8);
									v195 = i498a1a5eff90e17d(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v191, a0, v113, v194, a3);
									v197 = cne_r(v195, splat(4294967295u32 as u32));
									v198 = and_r(v191, v197);
									v199 = bsl_r(v198, v195, v190);
									v200 = orr_r(v189, v198);
									v201 = bic_r(v191, v200);
									v202 = any(&v201);
									if v202 {
										'b41: {
											v205 = add64(a0, splat64(168u64 as u64));
											v206 = lda_u64(v205, v201);
											v207 = cat_w(a2, R([vdupq_n_u32(0); 1]));
											v208 = ld64n((cx.fp as u64 + 1792) as u64);
											i2f06685e544dfde3(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v201, a1, 0u32, v206, v207, v208, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
											v210 = i498b3148f62ac669(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v201, a0, v113, 30u32);
											v212 = cne_r(v210, splat(4294967295u32 as u32));
											v213 = and_r(v201, v212);
											v214 = any(&v213);
											if v214 {
												v217 = iff23cecb6c01f127(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v213, a0, a1, a2, splat((-1i64 as i32) as u32), v210, a3);
												v219 = cne_r(v217, splat(4294967295u32 as u32));
												v220 = and_r(v213, v219);
												v221 = bsl_r(v220, v217, v199);
												v222 = orr_r(v200, v220);
												(v225, v226) = (v222, v221);
												break 'b41;
											} else {
												(v225, v226) = (v200, v199);
												break 'b41;
											}
										}
										v227 = bic_r(v201, v225);
										v228 = any(&v227);
										if v228 {
											v230 = i498b3148f62ac669(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v227, a0, a2, 27u32);
											v232 = ceq_r(v230, splat(4294967295u32 as u32));
											v233 = and_r(v227, v232);
											v234 = bsl_r(v233, splat(4294967295u32 as u32), v226);
											v235 = orr_r(v225, v233);
											v236 = bic_r(v227, v235);
											v237 = any(&v236);
											if v237 {
												'b48: {
													v240 = i8b3f3e5d3900307e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v236, a0, v230);
													v243 = cne_r(and_r(v240, splat(65535u32 as u32)), splat(23u32 as u32));
													v244 = and_r(v236, v243);
													v245 = any(&v244);
													if v245 {
														sta_u32(a3, v244, v230);
														v249 = bsl_r(v244, splat(8u32 as u32), v234);
														v250 = orr_r(v235, v244);
														(v253, v254) = (v250, v249);
														break 'b48;
													} else {
														(v253, v254) = (v235, v234);
														break 'b48;
													}
												}
												v255 = bic_r(v236, v253);
												v256 = any(&v255);
												if v256 {
													v258 = lda_u64(v97, v255);
													v259 = lda_u64(v97, v255);
													v260 = i31dec7980899cff0(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v255, v258, v99, v259, v230);
													(v263, v264, v265, v266, v267, v268, v269, v270) = (v255, v260, v253, splat(v7 as u32), splat((0i64 as i32) as u32), v254, splat(v7 as u32), splat(v7 as u32));
													'l51: loop {
														'b56: {
															v271 = any(&v263);
															if v271 {
																v279 = cne_r(v264, splat(4294967295u32 as u32));
																v280 = and_r(v263, v279);
																v281 = any(&v280);
																if v281 {
																	'b61: {
																		v284 = i463bfd845d9171a1(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v280, a0, v264);
																		v286 = ceq_r(v284, R([vdupq_n_u32(0); 1]));
																		v287 = and_r(v280, v286);
																		v288 = bic_r(v280, v287);
																		v289 = bic_r(v288, v265);
																		v290 = any(&v289);
																		if v290 {
																			'b62: {
																				v293 = i8b3f3e5d3900307e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v289, a0, v264);
																				v295 = bsl_r(v289, and_r(v293, splat(65535u32 as u32)), v266);
																				v297 = ceq_r(v295, splat(25u32 as u32));
																				v298 = and_r(v289, v297);
																				v299 = bic_r(v289, v297);
																				v300 = any(&v298);
																				if v300 {
																					v313 = lda_u64(add64(a0, splat64(176u64 as u64)), v298);
																					v314 = iacde1a917873167d(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v298, a0, a1, a2, v267, v313, v264, a3);
																					v316 = cne_r(v314, splat(4294967295u32 as u32));
																					v317 = and_r(v298, v316);
																					v318 = bsl_r(v317, v314, v268);
																					v319 = orr_r(v265, v317);
																					(v322, v323) = (v318, v319);
																					break 'b62;
																				} else {
																					(v322, v323) = (v268, v265);
																					break 'b62;
																				}
																			}
																			'b69: {
																				v324 = any(&v299);
																				if v324 {
																					'b72: {
																						v327 = ceq_r(v295, splat(26u32 as u32));
																						v328 = and_r(v299, v327);
																						v329 = bic_r(v299, v327);
																						v330 = any(&v328);
																						if v330 {
																							'b73: {
																								v342 = i498b3148f62ac669(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v328, a0, v264, 33u32);
																								v344 = ceq_r(v342, splat(4294967295u32 as u32));
																								v345 = and_r(v328, v344);
																								v346 = any(&v345);
																								if v346 {
																									sta_u32(a3, v345, v264);
																									v355 = bsl_r(v345, splat(9u32 as u32), v322);
																									v356 = orr_r(v323, v345);
																									(v359, v360) = (v356, v355);
																									break 'b73;
																								} else {
																									(v359, v360) = (v323, v322);
																									break 'b73;
																								}
																							}
																							v361 = bic_r(v328, v287);
																							v362 = bic_r(v361, v359);
																							v363 = any(&v362);
																							if v363 {
																								'b85: {
																									v365 = i8b3f3e5d3900307e(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v362, a0, v342);
																									v367 = bsl_r(v362, and_r(v365, splat(65535u32 as u32)), v269);
																									v369 = cne_r(v367, splat(25u32 as u32));
																									v370 = and_r(v362, v369);
																									v371 = any(&v370);
																									if v371 {
																										sta_u32(a3, v370, v342);
																										v375 = bsl_r(v370, splat(10u32 as u32), v360);
																										v376 = orr_r(v359, v370);
																										(v379, v380) = (v376, v375);
																										break 'b85;
																									} else {
																										(v379, v380) = (v359, v360);
																										break 'b85;
																									}
																								}
																								v381 = bic_r(v362, v287);
																								v382 = bic_r(v381, v379);
																								v383 = any(&v382);
																								if v383 {
																									v386 = lda_u64(add64(a0, splat64(184u64 as u64)), v382);
																									v387 = iacde1a917873167d(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v382, a0, a1, a2, v267, v386, v342, a3);
																									v389 = cne_r(v387, splat(4294967295u32 as u32));
																									v390 = and_r(v382, v389);
																									v391 = bsl_r(v390, v387, v380);
																									v392 = orr_r(v379, v390);
																									(v349, v350, v351) = (v391, v392, v367);
																									break 'b72;
																								} else {
																									(v349, v350, v351) = (v380, v379, v367);
																									break 'b72;
																								}
																							} else {
																								(v349, v350, v351) = (v360, v359, v269);
																								break 'b72;
																							}
																						} else {
																							(v349, v350, v351) = (v322, v323, v269);
																							break 'b72;
																						}
																					}
																					v352 = any(&v329);
																					if v352 {
																						'b84: {
																							v396 = ceq_r(v295, splat(27u32 as u32));
																							v397 = and_r(v329, v396);
																							v398 = bic_r(v329, v396);
																							v399 = any(&v397);
																							if v399 {
																								'b86: {
																									v402 = i498b3148f62ac669(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v397, a0, v264, 35u32);
																									v404 = ceq_r(v402, splat(4294967295u32 as u32));
																									v405 = and_r(v397, v404);
																									v406 = any(&v405);
																									if v406 {
																										sta_u32(a3, v405, v264);
																										v415 = bsl_r(v405, splat(11u32 as u32), v349);
																										v416 = orr_r(v350, v405);
																										(v419, v420) = (v416, v415);
																										break 'b86;
																									} else {
																										(v419, v420) = (v350, v349);
																										break 'b86;
																									}
																								}
																								v421 = bic_r(v397, v287);
																								v422 = bic_r(v421, v419);
																								v423 = any(&v422);
																								if v423 {
																									v425 = lda_u64(v205, v422);
																									v426 = sx64(v267);
																									v427 = ((-1i64 as i32) as i64);
																									v429 = lda_u64(add64(a0, splat64(192u64 as u64)), v422);
																									v430 = ia1b2d80af8129ae4(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v422, a0, v402);
																									i2f06685e544dfde3(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v422, a1, 1u32, v425, v207, v426, splat64(v427 as u64), v429, v430);
																									(v434, v435, v436, v437, v438) = (v422, splat(0u32 as u32), v270, v420, v419);
																									'l93: loop {
																										v439 = any(&v434);
																										if v439 {
																											v442 = clt_r(v435, splat(2u32 as u32));
																											v443 = and_r(v434, v442);
																											v444 = any(&v443);
																											if v444 {
																												'b100: {
																													v448 = ceq_r(v435, splat(0u32 as u32));
																													v449 = and_r(v443, v448);
																													v450 = bic_r(v443, v448);
																													v452 = bsl_r(v450, splat(36u32 as u32), bsl_r(v449, splat(34u32 as u32), v436));
																													v453 = (words1(v452)[first(&v443)] as u32);
																													v454 = i498b3148f62ac669(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v443, a0, v264, v453);
																													v456 = ceq_r(v454, splat(4294967295u32 as u32));
																													v457 = and_r(v443, v456);
																													v458 = any(&v457);
																													if v458 {
																														sta_u32(a3, v457, v264);
																														v462 = bsl_r(v457, splat(12u32 as u32), v437);
																														v463 = orr_r(v438, v457);
																														(v466, v467) = (v463, v462);
																														break 'b100;
																													} else {
																														(v466, v467) = (v438, v437);
																														break 'b100;
																													}
																												}
																												'b103: {
																													v468 = bic_r(v443, v466);
																													v469 = any(&v468);
																													if v469 {
																														v471 = lda_u64(v205, v468);
																														v472 = cat_w(v435, R([vdupq_n_u32(0); 1]));
																														i2f06685e544dfde3(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v468, a1, 2u32, v471, v207, v426, splat64(v427 as u64), v472, cat_w(v454, R([vdupq_n_u32(0); 1])));
																														v475 = i023d64050948297e(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v468, a0, a1, v454, a3);
																														v477 = cne_r(v475, splat(4294967295u32 as u32));
																														v478 = and_r(v468, v477);
																														v479 = bsl_r(v478, v475, v467);
																														v480 = orr_r(v466, v478);
																														(v483, v484) = (v480, v479);
																														break 'b103;
																													} else {
																														(v483, v484) = (v466, v467);
																														break 'b103;
																													}
																												}
																												v485 = bic_r(v443, v483);
																												v486 = any(&v485);
																												if v486 {
																													v489 = bsl_r(v485, add_r(v435, splat(1u32 as u32)), v435);
																													(v434, v435, v436, v437, v438) = (v485, v489, v452, v484, v483);
																													continue 'l93;
																												} else {
																													(v409, v410, v411) = (v484, v483, v452);
																													break 'b84;
																												}
																											} else {
																												(v409, v410, v411) = (v437, v438, v436);
																												break 'b84;
																											}
																										} else {
																											(v409, v410, v411) = (v437, v438, v436);
																											break 'b84;
																										}
																									}
																								} else {
																									(v409, v410, v411) = (v420, v419, v270);
																									break 'b84;
																								}
																							} else {
																								(v409, v410, v411) = (v349, v350, v270);
																								break 'b84;
																							}
																						}
																						v412 = any(&v398);
																						if v412 {
																							sta_u32(a3, v398, v264);
																							v493 = bsl_r(v398, splat(13u32 as u32), v409);
																							v494 = orr_r(v410, v398);
																							(v333, v334, v335, v336) = (v494, v493, v351, v411);
																							break 'b69;
																						} else {
																							(v333, v334, v335, v336) = (v410, v409, v351, v411);
																							break 'b69;
																						}
																					} else {
																						(v333, v334, v335, v336) = (v350, v349, v351, v270);
																						break 'b69;
																					}
																				} else {
																					(v333, v334, v335, v336) = (v323, v322, v269, v270);
																					break 'b69;
																				}
																			}
																			v337 = bic_r(v289, v287);
																			v338 = bic_r(v337, v333);
																			v340 = bsl_r(v338, add_r(v267, splat((1i64 as i32) as u32)), v267);
																			(v303, v304, v305, v306, v307, v308) = (v333, v295, v340, v334, v335, v336);
																			break 'b61;
																		} else {
																			(v303, v304, v305, v306, v307, v308) = (v265, v266, v267, v268, v269, v270);
																			break 'b61;
																		}
																	}
																	v309 = bic_r(v280, v303);
																	v310 = any(&v309);
																	if v310 {
																		v497 = i2514b4a18cf984fc(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v309, a0, v230, v264);
																		v498 = bsl_r(v309, v497, v264);
																		(v263, v264, v265, v266, v267, v268, v269, v270) = (v309, v498, v303, v304, v305, v306, v307, v308);
																		continue 'l51;
																	} else {
																		(v273, v274) = (v303, v306);
																		break 'b56;
																	}
																} else {
																	(v273, v274) = (v265, v268);
																	break 'b56;
																}
															} else {
																(v273, v274) = (v265, v268);
																break 'b56;
															}
														}
														v275 = bic_r(v255, v273);
														v276 = bsl_r(v275, splat(4294967295u32 as u32), v274);
														v69 = v276;
														break 'b5;
													}
												} else {
													v69 = v254;
													break 'b5;
												}
											} else {
												v69 = v234;
												break 'b5;
											}
										} else {
											v69 = v226;
											break 'b5;
										}
									} else {
										v69 = v199;
										break 'b5;
									}
								} else {
									v69 = v190;
									break 'b5;
								}
							} else {
								v69 = v173;
								break 'b5;
							}
						} else {
							v69 = v156;
							break 'b5;
						}
					}
				} else {
					v69 = v93;
					break 'b5;
				}
			} else {
				v69 = v75;
				break 'b5;
			}
		} else {
			v67 = i5455c84247b61c19(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v46, v50, a2, v55);
			v69 = v67;
			break 'b5;
		}
	}
	return v69;
}

/// `chains_scan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i190bd6b3e241a41b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v110, 176);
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
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v86, a3, v142);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_tape_end_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i190eb47d2a0b208d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v18: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i7aae7eabffe59a59(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = ifb590e3eb492c323(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `probe_of2`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1969e2bf190b1530(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<2>, a4: u32, a5: R<2>) {
	let mut v1: R<1>;
	let mut v9: R<2>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	v1 = k;
	v9 = fla(cx.fp as u64 + 6912, 368);
	v10 = (cx.fp as u64 + 18688);
	iac605dc8f59d0b75(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v1, a0, a1);
	v12 = (cx.fp as u64 + 60416);
	{ let f = [(v12 as u64); 16]; core::ptr::copy(f[first(&v1)] as *const u8, (v10 as u64) as *mut u8, 368); }
	cpy(at((cx.fp as u64 + 6912), iota(0), 368), [(v10 as u64); 16], &v1, 368);
	v15 = fla(cx.fp as u64 + 7216, 368);
	{ let i = words1(iota(0)); stj_u32(v1, splat(2u32 as u32), |j| (((cx.fp as u64 + 7216)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 7192, 368);
	v18 = (a2 as u64);
	{ let i = words1(iota(0)); stj_u64(v1, splat64(((v18 | (((a4 as u64)).wrapping_shl(4u64 as u32)))) as u64), |j| (((cx.fp as u64 + 7192)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v23 = fla(cx.fp as u64 + 7176, 368);
	{ let i = words1(iota(0)); stj_u64(v1, a3, |j| (((cx.fp as u64 + 7176)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v25 = fla(cx.fp as u64 + 7184, 368);
	{ let i = words1(iota(0)); stj_u64(v1, a5, |j| (((cx.fp as u64 + 7184)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v27 = fla(cx.fp as u64 + 30720, 368);
	cpy(at((cx.fp as u64 + 30720), iota(0), 368), at((cx.fp as u64 + 6912), iota(0), 368), &v1, 368);
	return ;
}

/// `intern_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i19b0087823c3e7d4(cx: Cx) {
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
	i2782d9aa25b1270d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_places_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i19b7bfdf6a5ab244(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v47: u64;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v68: u32;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v76: R<2>;
	let mut v78: R<1>;
	let mut v82: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: u64;
	let mut v130: u64;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<1>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v142: u64;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v150: R<2>;
	let mut v154: R<2>;
	let mut v158: R<1>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v168: R<1>;
	let mut v169: R<2>;
	let mut v170: u64;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: u64;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v182: R<2>;
	let mut v186: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<1>;
	let mut v193: R<2>;
	let mut v194: R<1>;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<1>;
	let mut v205: R<2>;
	let mut v207: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v214: R<2>;
	let mut v215: u64;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: u64;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v237: R<2>;
	let mut v241: R<2>;
	let mut v228: R<2>;
	let mut v230: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v253: R<2>;
	let mut v257: R<2>;
	let mut v260: R<1>;
	let mut v261: R<2>;
	let mut v264: R<2>;
	let mut v268: R<2>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v275: R<2>;
	let mut v277: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v284: R<2>;
	let mut v285: u64;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: u64;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v300: R<2>;
	let mut v304: R<2>;
	let mut v297: R<2>;
	let mut v310: R<2>;
	let mut v314: R<2>;
	let mut v317: R<1>;
	let mut v318: R<2>;
	let mut v319: u64;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v327: R<2>;
	let mut v331: R<2>;
	let mut v335: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: bool;
	let mut v343: R<2>;
	let mut v344: u64;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: u64;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: bool;
	let mut v357: R<2>;
	let mut v361: R<2>;
	v7 = k;
	v47 = (l64(a3)[first(&v7)] as u64);
	v49 = eq64(a3, splat64(v47 as u64));
	v50 = bic_r(v7, v49);
	v51 = any(&v50);
	if v51 {
		v53 = (cx.fp as u64 + 7936);
		v54 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v56 = (cx.fp as u64 + 144896);
		{ let f = [(v56 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v54 as u64) as *mut u8, 176); }
		{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v7)] as *const u8, (v53 as u64) as *mut u8, 176); }
		v59 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v7, a5, a3, a27);
		v61 = ceq_r(v59, splat(4294967295u32 as u32));
		v62 = and_r(v7, v61);
		v63 = bic_r(v7, v62);
		v64 = any(&v63);
		if v64 {
			'b7: {
				v68 = (words1(v59)[first(&v63)] as u32);
				v69 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v63, a5, a3, v68);
				v71 = lda_u32(add64(a3, splat64(12u64 as u64)), v63);
				v76 = bsl_w(v63, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v59, v71), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v78 = lda_u32(add64(a3, splat64(16u64 as u64)), v63);
				v82 = bsl_w(v63, add64(splat64(a2 as u64), cat_w(mul_r(v59, v78), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v88 = mul64(cat_w(mul_r(v59, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v90 = bsl_w(v63, add64(splat64(a4 as u64), v88), splat64(a4 as u64));
				v92 = bsl_w(v63, add64(splat64(a5 as u64), v88), splat64(a5 as u64));
				v95 = add_r(mul_r(sub_r(splat(a27 as u32), v69), splat(16u32 as u32)), a28);
				v96 = lda_u32(a3, v63);
				v101 = lda_u32(add64(v90, mul64(cat_w(add_r(splat(0u32 as u32), v96), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v63);
				v102 = cge_r(v95, v101);
				v103 = v102;
				v104 = bic_r(v63, v103);
				v105 = any(&v104);
				if v105 {
					v109 = lda_u32(add64(v92, splat64(360u64 as u64)), v104);
					v110 = cne_r(v109, splat(0u32 as u32));
					v111 = v110;
					v112 = bic_r(v104, v111);
					v114 = lda_u32(add64(v92, splat64(364u64 as u64)), v112);
					v117 = bsl_r(v104, orr_r(v110, cne_r(v114, splat(0u32 as u32))), v102);
					v120 = v117;
					break 'b7;
				} else {
					v120 = v102;
					break 'b7;
				}
			}
			v121 = v120;
			v122 = and_r(v63, v121);
			v123 = orr_r(v62, v122);
			v124 = bic_r(v63, v123);
			v125 = any(&v124);
			if v125 {
				'b12: {
					v127 = fla(cx.fp as u64 + 19968, 216);
					v128 = fla(cx.fp as u64 + 26880, 216);
					v129 = (l64(v76)[first(&v124)] as u64);
					v130 = (l64(v82)[first(&v124)] as u64);
					i53bcfe37238d97ab(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v124, v53, v129, v130, true);
					v132 = fla(cx.fp as u64 + 147968, 216);
					cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 147968), iota(0), 216), &v124, 216);
					cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v124, 216);
					v135 = fla(cx.fp as u64 + 33792, 64);
					v136 = add64(v76, splat64(4u64 as u64));
					v137 = lda_u32(v136, v124);
					v138 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v124, v53, v137);
					v139 = fla(cx.fp as u64 + 20180, 216);
					v140 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
					v141 = fla(cx.fp as u64 + 35840, 64);
					v142 = (l64(v138)[first(&v124)] as u64);
					v144 = eq64(v138, splat64(v142 as u64));
					v145 = bic_r(v124, v144);
					v146 = any(&v145);
					if v146 {
						i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v124, v138, v140);
						v150 = fla(cx.fp as u64 + 131072, 64);
						cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 131072), iota(0), 64), &v124, 64);
						break 'b12;
					} else {
						i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v124, v142, v140);
						v154 = fla(cx.fp as u64 + 131072, 64);
						cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 131072), iota(0), 64), &v124, 64);
						break 'b12;
					}
				}
				'b15: {
					cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v124, 64);
					v158 = lda_u32(v136, v124);
					v159 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v124, v53, v158);
					v160 = fla(cx.fp as u64 + 38144, 104);
					v162 = lda_u32(add64(v76, splat64(12u64 as u64)), v124);
					v163 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v124, v53, v162);
					v164 = fla(cx.fp as u64 + 128000, 64);
					cpy(at((cx.fp as u64 + 128000), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v124, 64);
					v166 = ld_u64(((cx.fp as u64 + 128000)) as *const u8, iota(0), 64);
					v168 = lda_u32(add64(v166, splat64(4u64 as u64)), v124);
					v169 = fla(cx.fp as u64 + 41472, 104);
					v170 = (l64(v163)[first(&v124)] as u64);
					v172 = eq64(v163, splat64(v170 as u64));
					v173 = bic_r(v124, v172);
					v174 = (l64(v127)[first(&v124)] as u64);
					v176 = eq64(v127, splat64(v174 as u64));
					v177 = bic_r(v124, v176);
					v178 = orr_r(v173, v177);
					v179 = any(&v178);
					if v179 {
						i71baf4180ce35681(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v124, v163, v127, v168);
						v182 = fla(cx.fp as u64 + 154112, 104);
						cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 154112), iota(0), 104), &v124, 104);
						break 'b15;
					} else {
						i5eacafd75abd4e11(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v124, v170, v174, v168);
						v186 = fla(cx.fp as u64 + 154112, 104);
						cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 154112), iota(0), 104), &v124, 104);
						break 'b15;
					}
				}
				'b20: {
					cpy(at((cx.fp as u64 + 38144), iota(0), 104), at((cx.fp as u64 + 41472), iota(0), 104), &v124, 104);
					v190 = ld_u64(((cx.fp as u64 + 33792)) as *const u8, iota(0), 64);
					v191 = fla(cx.fp as u64 + 38168, 104);
					v192 = ld_u32(((cx.fp as u64 + 38168)) as *const u8, iota(0), 104);
					v193 = fla(cx.fp as u64 + 38172, 104);
					v194 = ld_u32(((cx.fp as u64 + 38172)) as *const u8, iota(0), 104);
					v196 = lda_u32(add64(v190, splat64(36u64 as u64)), v124);
					v198 = cne_r(v196, splat(0u32 as u32));
					v199 = bic_r(v124, v198);
					v200 = bsl_r(v199, v192, v194);
					v201 = fla(cx.fp as u64 + 20152, 216);
					v202 = ld_u64(((cx.fp as u64 + 20152)) as *const u8, iota(0), 216);
					v203 = i03152cf326a982eb(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v124, v202);
					cpy(at((cx.fp as u64 + 128000), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v124, 64);
					v205 = ld_u64(((cx.fp as u64 + 128000)) as *const u8, iota(0), 64);
					v207 = lda_u32(add64(v205, splat64(4u64 as u64)), v124);
					v210 = clt_r(v95, mul_r(v203, v207));
					v211 = and_r(v124, v210);
					v212 = any(&v211);
					if v212 {
						'b21: {
							v214 = fla(cx.fp as u64 + 45056, 480);
							v215 = (l64(v127)[first(&v211)] as u64);
							v217 = eq64(v127, splat64(v215 as u64));
							v218 = bic_r(v211, v217);
							v219 = (l64(v159)[first(&v211)] as u64);
							v221 = eq64(v159, splat64(v219 as u64));
							v222 = bic_r(v211, v221);
							v223 = orr_r(v218, v222);
							v224 = any(&v223);
							if v224 {
								i3958cdd7bdf367b6(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v211, v127, v159);
								v237 = fla(cx.fp as u64 + 165376, 480);
								cpy(at((cx.fp as u64 + 45056), iota(0), 480), at((cx.fp as u64 + 165376), iota(0), 480), &v211, 480);
								break 'b21;
							} else {
								i8ed9bf5e85c8fc85(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v211, v215, v219);
								v241 = fla(cx.fp as u64 + 165376, 480);
								cpy(at((cx.fp as u64 + 45056), iota(0), 480), at((cx.fp as u64 + 165376), iota(0), 480), &v211, 480);
								break 'b21;
							}
						}
						i307374413c8050a2(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v211, v127, v159, v214, v95);
						break 'b20;
					} else {
						break 'b20;
					}
				}
				'b24: {
					cpy(at((cx.fp as u64 + 128000), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v124, 64);
					v228 = ld_u64(((cx.fp as u64 + 128000)) as *const u8, iota(0), 64);
					v230 = lda_u32(add64(v228, splat64(0u64 as u64)), v124);
					v232 = clt_r(v95, v230);
					v233 = and_r(v124, v232);
					v234 = any(&v233);
					if v234 {
						i1d3cd3c319a8c5e3(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v233, v127, v135, v159, v95);
						break 'b24;
					} else {
						break 'b24;
					}
				}
				'b27: {
					v249 = fla(cx.fp as u64 + 60416, 216);
					v250 = any(&v177);
					if v250 {
						i340c94a7d510101f(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v124, v127);
						v253 = fla(cx.fp as u64 + 143872, 216);
						cpy(at((cx.fp as u64 + 60416), iota(0), 216), at((cx.fp as u64 + 143872), iota(0), 216), &v124, 216);
						break 'b27;
					} else {
						i7f1844a86b64a491(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v124, v174);
						v257 = fla(cx.fp as u64 + 143872, 216);
						cpy(at((cx.fp as u64 + 60416), iota(0), 216), at((cx.fp as u64 + 143872), iota(0), 216), &v124, 216);
						break 'b27;
					}
				}
				'b30: {
					v260 = ld_u32(((cx.fp as u64 + 60416)) as *const u8, iota(0), 216);
					v261 = fla(cx.fp as u64 + 67328, 216);
					if v250 {
						i340c94a7d510101f(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v124, v127);
						v264 = fla(cx.fp as u64 + 143872, 216);
						cpy(at((cx.fp as u64 + 67328), iota(0), 216), at((cx.fp as u64 + 143872), iota(0), 216), &v124, 216);
						break 'b30;
					} else {
						i7f1844a86b64a491(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v124, v174);
						v268 = fla(cx.fp as u64 + 143872, 216);
						cpy(at((cx.fp as u64 + 67328), iota(0), 216), at((cx.fp as u64 + 143872), iota(0), 216), &v124, 216);
						break 'b30;
					}
				}
				'b35: {
					v272 = ld_u32(((cx.fp as u64 + 67328).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v273 = add_r(v260, v272);
					cpy(at((cx.fp as u64 + 128000), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v124, 64);
					v275 = ld_u64(((cx.fp as u64 + 128000)) as *const u8, iota(0), 64);
					v277 = lda_u32(add64(v275, splat64(4u64 as u64)), v124);
					v280 = clt_r(v95, mul_r(v273, v277));
					v281 = and_r(v124, v280);
					v282 = any(&v281);
					if v282 {
						'b36: {
							v284 = fla(cx.fp as u64 + 74240, 480);
							v285 = (l64(v127)[first(&v281)] as u64);
							v287 = eq64(v127, splat64(v285 as u64));
							v288 = bic_r(v281, v287);
							v289 = (l64(v159)[first(&v281)] as u64);
							v291 = eq64(v159, splat64(v289 as u64));
							v292 = bic_r(v281, v291);
							v293 = orr_r(v288, v292);
							v294 = any(&v293);
							if v294 {
								i3958cdd7bdf367b6(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v281, v127, v159);
								v300 = fla(cx.fp as u64 + 165376, 480);
								cpy(at((cx.fp as u64 + 74240), iota(0), 480), at((cx.fp as u64 + 165376), iota(0), 480), &v281, 480);
								break 'b36;
							} else {
								i8ed9bf5e85c8fc85(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v281, v285, v289);
								v304 = fla(cx.fp as u64 + 165376, 480);
								cpy(at((cx.fp as u64 + 74240), iota(0), 480), at((cx.fp as u64 + 165376), iota(0), 480), &v281, 480);
								break 'b36;
							}
						}
						ib28c7699f84c9d97(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v281, v159, v160, v284, v200, v95);
						break 'b35;
					} else {
						break 'b35;
					}
				}
				'b39: {
					v297 = fla(cx.fp as u64 + 89600, 216);
					if v250 {
						i340c94a7d510101f(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v124, v127);
						v310 = fla(cx.fp as u64 + 143872, 216);
						cpy(at((cx.fp as u64 + 89600), iota(0), 216), at((cx.fp as u64 + 143872), iota(0), 216), &v124, 216);
						break 'b39;
					} else {
						i7f1844a86b64a491(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v124, v174);
						v314 = fla(cx.fp as u64 + 143872, 216);
						cpy(at((cx.fp as u64 + 89600), iota(0), 216), at((cx.fp as u64 + 143872), iota(0), 216), &v124, 216);
						break 'b39;
					}
				}
				'b42: {
					v317 = ld_u32(((cx.fp as u64 + 89600)) as *const u8, iota(0), 216);
					v318 = fla(cx.fp as u64 + 96512, 480);
					v319 = (l64(v159)[first(&v124)] as u64);
					v321 = eq64(v159, splat64(v319 as u64));
					v322 = bic_r(v124, v321);
					v323 = orr_r(v177, v322);
					v324 = any(&v323);
					if v324 {
						i3958cdd7bdf367b6(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v124, v127, v159);
						v327 = fla(cx.fp as u64 + 165376, 480);
						cpy(at((cx.fp as u64 + 96512), iota(0), 480), at((cx.fp as u64 + 165376), iota(0), 480), &v124, 480);
						break 'b42;
					} else {
						i8ed9bf5e85c8fc85(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v124, v174, v319);
						v331 = fla(cx.fp as u64 + 165376, 480);
						cpy(at((cx.fp as u64 + 96512), iota(0), 480), at((cx.fp as u64 + 165376), iota(0), 480), &v124, 480);
						break 'b42;
					}
				}
				v335 = ld_u32(((cx.fp as u64 + 96512).wrapping_add(228u64)) as *const u8, iota(0), 480);
				v339 = clt_r(v95, mul_r(v317, add_r(v335, splat(1u32 as u32))));
				v340 = and_r(v124, v339);
				v341 = any(&v340);
				if v341 {
					'b47: {
						v343 = fla(cx.fp as u64 + 111872, 480);
						v344 = (l64(v127)[first(&v340)] as u64);
						v346 = eq64(v127, splat64(v344 as u64));
						v347 = bic_r(v340, v346);
						v348 = (l64(v159)[first(&v340)] as u64);
						v350 = eq64(v159, splat64(v348 as u64));
						v351 = bic_r(v340, v350);
						v352 = orr_r(v347, v351);
						v353 = any(&v352);
						if v353 {
							i3958cdd7bdf367b6(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v340, v127, v159);
							v357 = fla(cx.fp as u64 + 165376, 480);
							cpy(at((cx.fp as u64 + 111872), iota(0), 480), at((cx.fp as u64 + 165376), iota(0), 480), &v340, 480);
							break 'b47;
						} else {
							i8ed9bf5e85c8fc85(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v340, v344, v348);
							v361 = fla(cx.fp as u64 + 165376, 480);
							cpy(at((cx.fp as u64 + 111872), iota(0), 480), at((cx.fp as u64 + 165376), iota(0), 480), &v340, 480);
							break 'b47;
						}
					}
					ia46af7f5ed467543(Cx { fp: cx.fp.wrapping_add(128000), ..cx }, v340, v159, v160, v343, v200, v95);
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
		i5fad3509d857e1d2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, a0, a1, a2, v47, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `plan_order_order_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i19cd5c040df071d2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v108: R<1>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v145: R<1>;
	let mut v149: R<2>;
	let mut v150: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v167: R<2>;
	let mut v168: u64;
	let mut v169: u64;
	let mut v170: u64;
	let mut v171: u64;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: u64;
	let mut v179: u32;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v185: R<1>;
	v6 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v6, v58);
		v60 = bic_r(v6, v59);
		v61 = any(&v60);
		if v61 {
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v68, 176);
					v74 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(add64(v74, splat64(0u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(4u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(8u64 as u64)), v77, splat(0u32 as u32));
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v93 = any(&v89);
					if v93 {
						v98 = lda_u32(add64(a3, splat64(8u64 as u64)), v89);
						v100 = clt_r(v90, v98);
						v101 = and_r(v89, v100);
						v102 = any(&v101);
						if v102 {
							'b17: {
								v108 = mul_r(v90, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v110 = mul64(cat_w(v108, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v111 = add64(splat64(a4 as u64), v110);
								v112 = add64(splat64(a5 as u64), v110);
								v113 = lda_u32(a3, v101);
								v118 = lda_u32(add64(v111, mul64(cat_w(add_r(splat(32u32 as u32), v113), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v101);
								v119 = cne_r(v118, splat(0u32 as u32));
								v120 = v119;
								v121 = and_r(v101, v120);
								v122 = any(&v121);
								if v122 {
									v126 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v121, v108), 4);
									v127 = cne_r(v126, splat(0u32 as u32));
									v128 = v127;
									v129 = bic_r(v121, v128);
									v131 = ld_u32(base_on(&v129, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v129, v108), 4);
									v134 = bsl_r(v121, orr_r(v127, cne_r(v131, splat(0u32 as u32))), v91);
									v136 = bsl_r(v121, ceq_r(v134, R([vdupq_n_u32(0); 1])), v119);
									(v139, v140) = (v136, v134);
									break 'b17;
								} else {
									(v139, v140) = (v119, v91);
									break 'b17;
								}
							}
							'b20: {
								v141 = v139;
								v142 = and_r(v101, v141);
								v143 = any(&v142);
								if v143 {
									v145 = lda_u32(a3, v142);
									v149 = add64(v111, mul64(cat_w(add_r(splat(160u32 as u32), v145), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v150 = lda_u32(v149, v142);
									sta_u32(v149, v142, add_r(v150, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v155 = bic_r(v101, v141);
								if v143 {
									v158 = lda_u32(add64(a3, splat64(12u64 as u64)), v142);
									v162 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v90, v158), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v164 = lda_u32(add64(a3, splat64(16u64 as u64)), v142);
									v167 = add64(splat64(a2 as u64), cat_w(mul_r(v90, v164), R([vdupq_n_u32(0); 1])));
									v168 = (l64(v162)[first(&v142)] as u64);
									v169 = (l64(v167)[first(&v142)] as u64);
									v170 = (l64(v111)[first(&v142)] as u64);
									v171 = (l64(v112)[first(&v142)] as u64);
									v172 = id37a358c4c3bc150(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, splat64(v51 as u64), v168, v169, a3, v170, v171);
									v173 = bsl_r(v142, v172, v92);
									v176 = v173;
									break 'b23;
								} else {
									v176 = v92;
									break 'b23;
								}
							}
							v177 = bsl_r(v155, splat(0u32 as u32), v176);
							v178 = (l64(v111)[first(&v101)] as u64);
							v179 = (words1(v177)[first(&v101)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v101, v178, a3, v179);
							v181 = bic_r(v101, v59);
							v182 = any(&v181);
							if v182 {
								v185 = bsl_r(v181, add_r(v90, splat(1u32 as u32)), v90);
								(v89, v90, v91, v92) = (v181, v185, v140, v177);
								continue 'l9;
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
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i9727443e5c5515dd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `sk_group_add_own_rows`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i19ec6917d05e8fb4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) {
	let mut v1: R<1>;
	let mut v10: u32;
	let mut v11: R<2>;
	let mut v13: bool;
	let mut v17: u32;
	v1 = k;
	if ((a3 < a4)) {
		v10 = a3;
		'l3: loop {
			v11 = ic82b16e11dc195db(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a1, v10, a2);
			i0d65f22307b522da(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, a0, v11, 1u64);
			v13 = any(&v1);
			if v13 {
				v17 = v10.wrapping_add(1u32);
				if v13 {
					if ((v17 < a4)) {
						v10 = v17;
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

/// `consolidate_xpasses_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a43e4fc8222c63c(cx: Cx) {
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
	i242acb92461e95d5(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `sort_items`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a55896e7f2b2002(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) -> u32 {
	let mut v8: R<1>;
	let mut v16: u64;
	let mut v18: u32;
	let mut v19: bool;
	let mut v40: u32;
	'b3: {
		v8 = k;
		v16 = (((a1 as u64)) as *const u64).read_unaligned();
		v18 = (((a0.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v19 = i306df88aa2c96434(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, a0);
		if ((!v19)) {
			(((a2.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(1u32);
			v40 = 0u32;
			break 'b3;
		} else {
			(((v16.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v16.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(64u32);
			(((v16.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v16.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(64u32);
			(((v16.wrapping_add(28u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v16.wrapping_add(32u64) as u64)) as *mut u32).write_unaligned(64u32);
			(((v16.wrapping_add(36u64) as u64)) as *mut u32).write_unaligned(0u32);
			v40 = v18;
			break 'b3;
		}
	}
	return v40;
}

/// `wv_adder`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1a69be15be16fd54(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v7: u32;
	let mut v13: u32;
	let mut v18: u32;
	let mut v22: u32;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v33: R<1>;
	let mut v58: R<1>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v7 = 0u32;
	v13 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v18 = (((a0.wrapping_add(((v13.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
	v22 = (((a0.wrapping_add(((v18.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
	(v24, v25, v26, v27, v28) = (v1, splat(0u32 as u32), splat(v7 as u32), splat(v7 as u32), v5);
	'l1: loop {
		'b6: {
			v29 = any(&v24);
			if v29 {
				v37 = cle_r(v25, splat(v22 as u32));
				v38 = and_r(v24, v37);
				v39 = any(&v38);
				if v39 {
					v42 = ia40d695ef8e57a18(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v38, splat64(a0 as u64), splat(a1 as u32), v25);
					v43 = add_r(v42, splat(24u32 as u32));
					v46 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v38, v43), 1);
					v47 = bsl_r(v38, v46, v26);
					v49 = ceq_r(v47, a2);
					v50 = and_r(v38, v49);
					v51 = bsl_r(v50, v42, v27);
					v52 = orr_r(v28, v50);
					v53 = bic_r(v38, v52);
					v54 = any(&v53);
					if v54 {
						v58 = bsl_r(v53, add_r(v25, splat(1u32 as u32)), v25);
						(v24, v25, v26, v27, v28) = (v53, v58, v47, v51, v52);
						continue 'l1;
					} else {
						(v31, v32) = (v52, v51);
						break 'b6;
					}
				} else {
					(v31, v32) = (v28, v27);
					break 'b6;
				}
			} else {
				(v31, v32) = (v28, v27);
				break 'b6;
			}
		}
		v33 = bic_r(v1, v31);
		return bsl_r(v33, splat(4294967295u32 as u32), v32);
	}
}


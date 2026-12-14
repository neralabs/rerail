//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `wn_needs`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i90aa49780f4bfc49(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32, a5: R<4>) -> bool {
	let mut v13: R<2>;
	let mut v21: R<2>;
	let mut v30: bool;
	let mut v32: u64;
	let mut v36: u32;
	let mut v38: u32;
	let mut v39: u64;
	let mut v40: u32;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: bool;
	let mut v61: bool;
	let mut v54: u32;
	let mut v56: u32;
	let mut v58: u32;
	let mut v59: bool;
	let mut v50: bool;
	let mut v106: R<4>;
	let mut v108: u32;
	let mut v111: bool;
	let mut v72: bool;
	let mut v65: u32;
	let mut v67: u32;
	let mut v69: u32;
	let mut v70: bool;
	let mut v116: u32;
	let mut v113: u32;
	let mut v118: R<4>;
	let mut v120: u32;
	let mut v80: bool;
	let mut v75: u32;
	let mut v77: u32;
	let mut v78: bool;
	let mut v114: u32;
	let mut v135: u32;
	let mut v132: u32;
	let mut v137: R<4>;
	let mut v139: u32;
	let mut v86: bool;
	let mut v83: u32;
	let mut v133: u32;
	let mut v154: u32;
	let mut v91: u32;
	let mut v156: bool;
	let mut v96: u32;
	let mut v98: u32;
	let mut v99: u32;
	let mut v92: bool;
	let mut v102: u32;
	'b5: {
		v13 = k;
		v21 = R([vdupq_n_u32(0); 2]);
		v30 = false;
		v32 = (((a0.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		if ((v32 != 0u64)) {
			'b6: {
				v36 = (((a0.wrapping_add(428u64) as u64)) as *const u32).read_unaligned();
				v38 = (((a0.wrapping_add(432u64) as u64)) as *const u32).read_unaligned();
				v39 = a0.wrapping_add(384u64);
				v40 = (((v39 as u64)) as *const u32).read_unaligned();
				v41 = (a1 > v40);
				if v41 {
					v61 = v41;
					break 'b6;
				} else {
					v54 = (((a0.wrapping_add(392u64) as u64)) as *const u32).read_unaligned();
					v56 = 2u32.wrapping_mul(v54.wrapping_add(a2));
					v58 = (((a0.wrapping_add(388u64) as u64)) as *const u32).read_unaligned();
					v59 = (v56 > v58);
					v61 = v59;
					break 'b6;
				}
			}
			'b14: {
				if v61 {
					v72 = v61;
					break 'b14;
				} else {
					v65 = (((a0.wrapping_add(404u64) as u64)) as *const u32).read_unaligned();
					v67 = 2u32.wrapping_mul(v65.wrapping_add(a3));
					v69 = (((a0.wrapping_add(400u64) as u64)) as *const u32).read_unaligned();
					v70 = (v67 > v69);
					v72 = v70;
					break 'b14;
				}
			}
			'b23: {
				if v72 {
					v80 = v72;
					break 'b23;
				} else {
					v75 = v36.wrapping_add(a4);
					v77 = (((a0.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
					v78 = (v75 > v77);
					v80 = v78;
					break 'b23;
				}
			}
			'b36: {
				if v80 {
					v86 = v80;
					break 'b36;
				} else {
					'b44: {
						v83 = v36.wrapping_sub(v38);
						if ((v38 > a4)) {
							v91 = v38;
							break 'b44;
						} else {
							v91 = a4;
							break 'b44;
						}
					}
					v92 = (v83 > v91);
					v86 = v92;
					break 'b36;
				}
			}
			if ((!v86)) {
				(v44, v45, v46, v47, v48, v49) = (v21, a1, 0u32, 0u32, 0u32, false);
				break 'b5;
			} else {
				v96 = (((a0.wrapping_add(396u64) as u64)) as *const u32).read_unaligned();
				v98 = (((a0.wrapping_add(408u64) as u64)) as *const u32).read_unaligned();
				v99 = (((v39 as u64)) as *const u32).read_unaligned();
				if ((v99 > a1)) {
					v102 = (((v39 as u64)) as *const u32).read_unaligned();
					(v44, v45, v46, v47, v48, v49) = (v13, v102, v96, v98, v38, v30);
					break 'b5;
				} else {
					(v44, v45, v46, v47, v48, v49) = (v13, a1, v96, v98, v38, v30);
					break 'b5;
				}
			}
		} else {
			(v44, v45, v46, v47, v48, v49) = (v13, a1, 0u32, 0u32, 0u32, v30);
			break 'b5;
		}
	}
	'b13: {
		v50 = any(&v44);
		if v50 {
			'b17: {
				sta_u32(a5, v44, splat(v45 as u32));
				v106 = add64(a5, splat64(4u64 as u64));
				v108 = 4u32.wrapping_mul(v46.wrapping_add(a2));
				if v50 {
					if ((16u32 < v108)) {
						v113 = 16u32;
						'l20: loop {
							v114 = v113.wrapping_mul(2u32);
							if v50 {
								if ((v114 < v108)) {
									v113 = v114;
									continue 'l20;
								} else {
									v116 = v114;
									break 'b17;
								}
							} else {
								v116 = v114;
								break 'b17;
							}
						}
					} else {
						v116 = 16u32;
						break 'b17;
					}
				} else {
					v116 = 16u32;
					break 'b17;
				}
			}
			'b28: {
				sta_u32(v106, v44, splat(v116 as u32));
				v118 = add64(a5, splat64(8u64 as u64));
				v120 = 4u32.wrapping_mul(v47.wrapping_add(a3));
				if v50 {
					if ((16u32 < v120)) {
						v132 = 16u32;
						'l33: loop {
							v133 = v132.wrapping_mul(2u32);
							if v50 {
								if ((v133 < v120)) {
									v132 = v133;
									continue 'l33;
								} else {
									v135 = v133;
									break 'b28;
								}
							} else {
								v135 = v133;
								break 'b28;
							}
						}
					} else {
						v135 = 16u32;
						break 'b28;
					}
				} else {
					v135 = 16u32;
					break 'b28;
				}
			}
			'b41: {
				sta_u32(v118, v44, splat(v135 as u32));
				v137 = add64(a5, splat64(12u64 as u64));
				v139 = 2u32.wrapping_mul(v48.wrapping_add(a4));
				if ((v139 > 1024u32)) {
					v154 = v139;
					break 'b41;
				} else {
					v154 = 1024u32;
					break 'b41;
				}
			}
			sta_u32(v137, v44, splat(v154 as u32));
			v156 = if any(&v44) { true } else { v49 };
			v111 = v156;
			break 'b13;
		} else {
			v111 = v49;
			break 'b13;
		}
	}
	return v111;
}

/// `wv_own_set_chain`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i90d5e60fb47d00b8(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v49: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<4>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v98: R<4>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v110: R<4>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	'b5: {
		v3 = k;
		v21 = (l64(a0)[first(&v3) & 7] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v3, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v27 = add64(a0, splat64(192u64 as u64));
				v28 = lda_u64(v27, v3);
				v29 = lda_u64(v27, v3);
				v31 = lda_u32_o(add64(v29, splat64(324u64 as u64)), v3);
				v38 = lda_u32_o(add64(v28, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v31, a1), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v3);
				v39 = add64(a0, splat64(176u64 as u64));
				v40 = lda_u64(v39, v3);
				v41 = lda_u64(v39, v3);
				v42 = lda_u64(v39, v3);
				v44 = lda_u32_o(add64(v42, splat64(520u64 as u64)), v3);
				v49 = lda_u32_o(add64(v42, cat_w(add_r(v44, mul_r(splat(4u32 as u32), v38)), R([vdupq_n_u32(0); 2]))), v3);
				v53 = lda_u32_o(add64(v41, cat_w(add_r(v49, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
				v54 = ia3072332fb79b6bf(cx, fp.wrapping_add(11264), v3, v40, v38, v53);
				v55 = lda_u64(v39, v3);
				v58 = lda_u32_o(add64(v55, cat_w(v54, R([vdupq_n_u32(0); 2]))), v3);
				v59 = cne_r(v58, splat(6u32 as u32));
				v60 = v59;
				v61 = bic_r(v3, v60);
				v62 = any(&v61);
				if v62 {
					v68 = lda_u64(v39, v61);
					v72 = lda_u32_o(add64(v68, cat_w(add_r(v54, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v61);
					v75 = bsl_r(v61, cne_r(and_r(v72, splat(16777216u32 as u32)), splat(0u32 as u32)), v59);
					v78 = v75;
					break 'b6;
				} else {
					v78 = v59;
					break 'b6;
				}
			}
			v79 = v78;
			v80 = and_r(v3, v79);
			v81 = bic_r(v3, v80);
			v82 = any(&v81);
			if v82 {
				'b11: {
					v84 = add64(a0, splat64(184u64 as u64));
					v85 = lda_u64(v84, v81);
					v86 = lda_u64(v39, v81);
					v90 = lda_u32_o(add64(v86, cat_w(add_r(v54, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v81);
					v91 = i7baeab61bf5819cd(cx, fp.wrapping_add(11264), v81, v85, v90);
					v93 = ceq_r(v91, splat(4294967295u32 as u32));
					v94 = bic_r(v81, v93);
					v95 = any(&v94);
					if v95 {
						v98 = lda_u64(v84, v94);
						v100 = i5ca7bb0157efcb52(cx, fp.wrapping_add(11264), v94, v98, add64(a0, splat64(200u64 as u64)), v91);
						v101 = bsl_r(v94, v100, splat(4294967295u32 as u32));
						v104 = v101;
						break 'b11;
					} else {
						v104 = splat(4294967295u32 as u32);
						break 'b11;
					}
				}
				'b14: {
					v105 = cne_r(v104, splat(4294967295u32 as u32));
					v106 = v105;
					v107 = and_r(v81, v106);
					v108 = any(&v107);
					if v108 {
						v110 = lda_u64(v84, v107);
						v112 = lda_u32(add64(a0, splat64(236u64 as u64)), v107);
						v114 = add_r(mul_r(v112, splat(8u32 as u32)), v104);
						v116 = lda_u32_o(add64(v110, splat64(324u64 as u64)), v107);
						v122 = lda_u32_o(add64(v110, cat_w(add_r(add_r(v116, mul_r(splat(128u32 as u32), v114)), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v107);
						v124 = bsl_r(v107, cne_r(v122, splat(0u32 as u32)), v105);
						v127 = v124;
						break 'b14;
					} else {
						v127 = v105;
						break 'b14;
					}
				}
				v128 = bsl_r(v81, v127, splat(if false { u32::MAX } else { 0 }));
				v66 = v128;
				break 'b5;
			} else {
				v66 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v64 = i9db91934806a9221(cx, fp.wrapping_add(0), v3, v21, a1);
			v66 = v64;
			break 'b5;
		}
	}
	return v66;
}

/// `clif_t_hop`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i90e74035a89afdc5(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u32 {
	let mut v0: R<2>;
	let mut v14: u32;
	let mut v12: u32;
	let mut v15: u64;
	let mut v23: u32;
	let mut v21: u32;
	let mut v28: u32;
	let mut v33: u32;
	let mut v38: u32;
	let mut v43: u32;
	'b3: {
		v0 = k;
		if ((a3 == 4294967295u32)) {
			v14 = 4294967295u32;
			break 'b3;
		} else {
			v12 = a3.wrapping_add(1u32);
			v14 = v12;
			break 'b3;
		}
	}
	'b6: {
		v15 = (a3 as u64);
		if ((v15.wrapping_add(((a4 as u64))) > 4294967295u64)) {
			v23 = 4294967295u32;
			break 'b6;
		} else {
			v21 = a3.wrapping_add(a4);
			v23 = v21;
			break 'b6;
		}
	}
	'b9: {
		if ((v23 < v14)) {
			v28 = v14;
			break 'b9;
		} else {
			v28 = v23;
			break 'b9;
		}
	}
	'b12: {
		v33 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v28 < v33)) {
			v38 = v28;
			break 'b12;
		} else {
			v38 = v33;
			break 'b12;
		}
	}
	'b15: {
		if ((v38 < v14)) {
			v43 = v14;
			break 'b15;
		} else {
			v43 = v38;
			break 'b15;
		}
	}
	return v43;
}

/// `claim`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i9104d4cd86c3f219(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v11: u32;
	let mut v15: u64;
	let mut v16: u32;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v21: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v35: bool;
	let mut v32: R<2>;
	let mut v45: R<2>;
	let mut v46: u32;
	let mut v47: u32;
	let mut v39: u32;
	let mut v41: R<2>;
	let mut v42: u32;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: R<2>;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v11 = 0u32;
	v15 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v16 = (((v15 as u64)) as *const u32).read_unaligned();
	(v18, v19, v20) = (v16, v7, v11);
	'l1: loop {
		'b7: {
			'b4: {
				v21 = (v18 as u64);
				v23 = (a3.wrapping_sub(1u32) as u64);
				v24 = v21.wrapping_add(v23);
				v26 = (v24 & ((!v23)));
				v28 = v26.wrapping_add(((a2 as u64)));
				if ((v28 > ((4292870144u32 as u64)))) {
					break 'b4;
				} else {
					v35 = i82b155760a7a5560(cx, fp.wrapping_add(3072), v1, a0, a1, v28);
					if ((!v35)) {
						break 'b4;
					} else {
						v39 = (v26 as u32);
						v41 = { let mut b = bits(&v1); let mut o = [0; 8]; if b != 0 { let a = [(v15 as u64); 8]; let xs = words2(splat(v18 as u32)); let ys = words2(splat(((v28 as u32)) as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
						v42 = (words2(v41)[first(&v1) & 7] as u32);
						if ((v42 == v18)) {
							v51 = orr_r(v19, v1);
							(v45, v46, v47) = (v51, v18, v39);
							break 'b7;
						} else {
							(v45, v46, v47) = (v19, v42, v20);
							break 'b7;
						}
					}
				}
			}
			v32 = orr_r(v19, v1);
			(v45, v46, v47) = (v32, v18, 4294967295u32);
			break 'b7;
		}
		v48 = bic_r(v1, v45);
		v49 = any(&v48);
		if v49 {
			(v18, v19, v20) = (v46, v45, v47);
			continue 'l1;
		} else {
			return v47;
		}
	}
}

/// `rr_entry`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i91161134d339d6ea(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<2>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v15: u64;
	let mut v16: u64;
	let mut v18: u32;
	let mut v21: u64;
	let mut v26: u32;
	let mut v29: u32;
	'b3: {
		v1 = k;
		v10 = a0.wrapping_add(8u64);
		v11 = (((v10 as u64)) as *const u64).read_unaligned();
		v12 = a0.wrapping_add(40u64);
		v13 = (((v10 as u64)) as *const u64).read_unaligned();
		v14 = i3ccfc816b693c88a(cx, fp.wrapping_add(1536), v1, v11, v12, v13, a1);
		v15 = a0.wrapping_add(24u64);
		v16 = (((v15 as u64)) as *const u64).read_unaligned();
		v18 = (((v16.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		if ((v14 < v18)) {
			v21 = (((v15 as u64)) as *const u64).read_unaligned();
			v26 = (((v21.wrapping_add(((336u32.wrapping_add(4u32.wrapping_mul(v14)) as u64))) as u64)) as *const u32).read_unaligned();
			v29 = v26;
			break 'b3;
		} else {
			v29 = 0u32;
			break 'b3;
		}
	}
	return v29;
}

/// `rl_col`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i9195c47dab103301(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v17: u32;
	let mut v30: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	'b3: {
		v0 = k;
		v17 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(5u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v17 != 1u32)) {
			v30 = a2;
			break 'b3;
		} else {
			v22 = ceq_r(a2, splat(0u32 as u32));
			v23 = bic_r(v0, v22);
			v25 = ceq_r(a2, splat(1u32 as u32));
			v26 = bic_r(v23, v25);
			v28 = bsl_r(v23, bsl_r(v26, splat(4294967295u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
			v30 = v28;
			break 'b3;
		}
	}
	return v30;
}

/// `clif_tape_end`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i91b0862719a8d221(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v9: R<2>;
	let mut v10: u32;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	'b3: {
		v0 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v15 = lda_u32_o(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
		v17 = ceq_r(v15, splat(17u32 as u32));
		v18 = and_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v21 = iaeb3619a22e5edb9(cx, fp.wrapping_add(1536), v18, a0, a1, a2, a3);
			(v24, v25) = (v18, v21);
			break 'b3;
		} else {
			(v24, v25) = (v9, splat(v10 as u32));
			break 'b3;
		}
	}
	'b6: {
		v26 = bic_r(v0, v24);
		v27 = any(&v26);
		if v27 {
			v29 = idb1d134ae22cea0f(cx, fp.wrapping_add(1536), v26, a0, a1, a2, a3);
			v30 = bsl_r(v26, v29, v25);
			v33 = v30;
			break 'b6;
		} else {
			v33 = v25;
			break 'b6;
		}
	}
	return v33;
}

/// `probe_order`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i91be61d1a2d98da3(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>) {
	let mut v7: R<2>;
	let mut v10: R<2>;
	let mut v27: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: u64;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v58: R<4>;
	let mut v61: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v76: R<4>;
	let mut v79: R<2>;
	let mut v83: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v110: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<4>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v195: R<2>;
	let mut v196: u32;
	let mut v197: R<4>;
	let mut v191: R<2>;
	let mut v122: R<4>;
	let mut v123: R<4>;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v139: bool;
	let mut v198: bool;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: bool;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: bool;
	let mut v200: R<4>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v134: R<2>;
	let mut v174: R<4>;
	let mut v175: R<4>;
	let mut v177: R<2>;
	let mut v180: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v147: R<4>;
	let mut v149: R<4>;
	let mut v150: R<4>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v220: R<4>;
	let mut v224: R<4>;
	let mut v203: R<4>;
	let mut v206: R<2>;
	let mut v210: R<2>;
	let mut v212: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v340: bool;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v227: u32;
	let mut v234: bool;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: bool;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v186: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v236: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v365: bool;
	let mut v247: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: bool;
	let mut v255: R<2>;
	let mut v257: R<2>;
	let mut v260: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: bool;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v381: R<2>;
	let mut v384: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v281: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: bool;
	let mut v268: R<2>;
	let mut v289: bool;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v297: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: bool;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v307: R<2>;
	let mut v312: bool;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: bool;
	let mut v321: R<2>;
	let mut v323: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v332: R<2>;
	v7 = k;
	v10 = R([vdupq_n_u32(0); 2]);
	v27 = (l64(a0)[first(&v7) & 7] as u64);
	v29 = eq64(a0, splat64(v27 as u64));
	v30 = bic_r(v7, v29);
	v31 = (l64(a1)[first(&v7) & 7] as u64);
	v33 = eq64(a1, splat64(v31 as u64));
	v34 = bic_r(v7, v33);
	v35 = orr_r(v30, v34);
	v36 = any(&v35);
	if v36 {
		'b6: {
			v39 = lda_u64(add64(a0, splat64(184u64 as u64)), v7);
			v40 = a1;
			v42 = sub64(v40, v39);
			v44 = lo::<2, 4>(({ let w0 = l64(v42); let w1 = l64(splat64((1i64 as i64) as u64)); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as i64)) / ((w1[j] as i64))) as u64); j += 1; } _o }) }));
			v45 = add_r(v44, splat(40u32 as u32));
			v49 = lda_u32_o(add64(v39, cat_w(add_r(v45, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
			v50 = add_r(v44, splat(56u32 as u32));
			v54 = lda_u32_o(add64(v39, cat_w(add_r(v50, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
			v55 = add64(a0, splat64(340u64 as u64));
			v58 = cat_w(and_r(v45, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 2]));
			v61 = lda_u32_o(add64(v39, cat_w(v45, R([vdupq_n_u32(0); 2]))), v7);
			sta_u32(v55, v7, (lo::<2, 4>(add64(v58, mul64(sx64(v61), splat64((4i64 as i64) as u64))))));
			v68 = cne_r(v54, splat(0u32 as u32));
			v69 = and_r(v7, v68);
			v70 = any(&v69);
			if v70 {
				v76 = cat_w(and_r(v50, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
				v79 = lda_u32_o(add64(v39, cat_w(v50, R([vdupq_n_u32(0); 2]))), v69);
				v83 = lo::<2, 4>(add64(v76, mul64(sx64(v79), splat64((8i64 as i64) as u64))));
				(v108, v109) = (v69, splat(0u32 as u32));
				'l5: loop {
					'b13: {
						v110 = any(&v108);
						if v110 {
							'b16: {
								v112 = clt_r(v109, v54);
								v113 = v112;
								v114 = and_r(v108, v113);
								v115 = any(&v114);
								if v115 {
									v122 = lda_u64(add64(v39, cat_w(add_r(v83, mul_r(splat(8u32 as u32), v109)), R([vdupq_n_u32(0); 2]))), v114);
									v123 = ic3179c249ca4ee92(cx, fp.wrapping_add(4608), v114, a0, 0u32);
									v125 = bsl_r(v114, lt64s(v122, v123), v112);
									v128 = v125;
									break 'b16;
								} else {
									v128 = v112;
									break 'b16;
								}
							}
							v129 = v128;
							v130 = and_r(v108, v129);
							v131 = any(&v130);
							if v131 {
								v134 = bsl_r(v130, add_r(v109, splat(1u32 as u32)), v109);
								(v108, v109) = (v130, v134);
								continue 'l5;
							} else {
								(v137, v138) = (v69, v109);
								break 'b13;
							}
						} else {
							(v137, v138) = (v69, v109);
							break 'b13;
						}
					}
					'l13: loop {
						'b27: {
							v139 = any(&v137);
							if v139 {
								'b32: {
									v164 = clt_r(v138, v54);
									v165 = v164;
									v166 = and_r(v137, v165);
									v167 = any(&v166);
									if v167 {
										v174 = lda_u64(add64(v39, cat_w(add_r(v83, mul_r(splat(8u32 as u32), v138)), R([vdupq_n_u32(0); 2]))), v166);
										v175 = ic3179c249ca4ee92(cx, fp.wrapping_add(4608), v166, a0, 0u32);
										v177 = bsl_r(v166, eq64(v174, v175), v164);
										v180 = v177;
										break 'b32;
									} else {
										v180 = v164;
										break 'b32;
									}
								}
								v181 = v180;
								v182 = and_r(v137, v181);
								v183 = any(&v182);
								if v183 {
									v186 = bsl_r(v182, add_r(v138, splat(1u32 as u32)), v138);
									(v137, v138) = (v182, v186);
									continue 'l13;
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						}
						v142 = cgt_r(v109, splat(0u32 as u32));
						v143 = bic_r(v69, v142);
						v147 = mul64(cat_w(bsl_r(v143, splat(0u32 as u32), sub_r(v109, splat(1u32 as u32))), R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
						v149 = mul64(cat_w(v138, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
						v150 = cat_w(v49, R([vdupq_n_u32(0); 2]));
						v152 = lt64(v147, v150);
						v153 = bic_r(v69, v152);
						v156 = bsl_r(v69, bsl_r(v153, v49, (lo::<2, 4>(v147))), splat(0u32 as u32));
						v158 = lt64(v149, v150);
						v159 = bic_r(v69, v158);
						v162 = bsl_r(v69, bsl_r(v159, v49, (lo::<2, 4>(v149))), v49);
						(v86, v87) = (v162, v156);
						break 'b6;
					}
				}
			} else {
				(v86, v87) = (v49, splat(0u32 as u32));
				break 'b6;
			}
		}
		'b15: {
			v89 = lda_u32_o(add64(a1, splat64(0u64 as u64)), v7);
			v90 = add_r(v44, splat(72u32 as u32));
			v94 = lda_u32_o(add64(v39, cat_w(add_r(v90, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
			v95 = cne_r(v94, splat(0u32 as u32));
			v97 = and_r(v95, cle_r(v86, v94));
			v98 = v97;
			v99 = and_r(v7, v98);
			v100 = add64(a0, splat64(304u64 as u64));
			v101 = lda_u32(v100, v99);
			v104 = and_r(v97, cge_r(v101, v89));
			v105 = and_r(v7, v104);
			v106 = any(&v105);
			if v106 {
				(v195, v196, v197) = (v105, 0u32, splat64(2685821657736338717u64 as u64));
				'l14: loop {
					'b30: {
						v198 = any(&v195);
						if v198 {
							v215 = clt_r(splat(v196 as u32), v89);
							v216 = and_r(v195, v215);
							v217 = any(&v216);
							if v217 {
								v220 = ic3179c249ca4ee92(cx, fp.wrapping_add(4608), v216, a0, v196);
								v224 = bsl_w(v216, mul64(eor_r(v197, v220), splat64(15485907386658061715u64 as u64)), v197);
								if v217 {
									v227 = v196.wrapping_add(1u32);
									(v195, v196, v197) = (v216, v227, v224);
									continue 'l14;
								} else {
									v200 = v224;
									break 'b30;
								}
							} else {
								v200 = v197;
								break 'b30;
							}
						} else {
							v200 = v197;
							break 'b30;
						}
					}
					v203 = cat_w(and_r(v90, splat(((!0u32)) as u32)), R([vdupq_n_u32(0); 2]));
					v206 = lda_u32_o(add64(v39, cat_w(v90, R([vdupq_n_u32(0); 2]))), v105);
					v210 = lo::<2, 4>(add64(v203, mul64(sx64(v206), splat64((1i64 as i64) as u64))));
					v212 = lo::<2, 4>(shr64(v200, (56u64 as u32) % 64));
					(v230, v231, v232, v233) = (v105, v87, v86, v10);
					'l35: loop {
						'b47: {
							v234 = any(&v230);
							if v234 {
								v239 = clt_r(v231, v86);
								v240 = and_r(v230, v239);
								v241 = any(&v240);
								if v241 {
									'b57: {
										v247 = lda_u8(add64(v39, cat_w(add_r(v210, v231), R([vdupq_n_u32(0); 2]))), v240);
										v249 = ceq_r(v247, v212);
										v250 = v249;
										v251 = and_r(v240, v250);
										v252 = any(&v251);
										if v252 {
											v255 = i0a7fbfed73211d54(cx, fp.wrapping_add(4608), v251, a0, v231, v89);
											v257 = bsl_r(v251, ceq_r(v255, splat((0i64 as i32) as u32)), v249);
											v260 = v257;
											break 'b57;
										} else {
											v260 = v249;
											break 'b57;
										}
									}
									v261 = v260;
									v262 = and_r(v240, v261);
									v263 = bsl_r(v262, v231, v232);
									v264 = orr_r(v233, v262);
									v265 = bic_r(v240, v264);
									v266 = any(&v265);
									if v266 {
										v268 = add_r(v231, splat(1u32 as u32));
										(v230, v231, v232, v233) = (v265, v268, v263, v264);
										continue 'l35;
									} else {
										v236 = v263;
										break 'b47;
									}
								} else {
									v236 = v232;
									break 'b47;
								}
							} else {
								v236 = v232;
								break 'b47;
							}
						}
						if v106 {
							'b64: {
								v272 = clt_r(v236, v86);
								v273 = and_r(v105, v272);
								v274 = any(&v273);
								if v274 {
									v277 = add_r(v236, splat(1u32 as u32));
									v278 = bsl_r(v273, v277, v236);
									(v287, v288) = (v273, v278);
									'l63: loop {
										'b71: {
											v289 = any(&v287);
											if v289 {
												v291 = clt_r(v288, v86);
												v292 = v291;
												v293 = and_r(v287, v292);
												v297 = lda_u8(add64(v39, cat_w(add_r(v210, v288), R([vdupq_n_u32(0); 2]))), v293);
												v301 = and_r(v291, ceq_r(v297, v212));
												v302 = and_r(v287, v301);
												v303 = any(&v302);
												if v303 {
													v307 = bsl_r(v302, add_r(v288, splat(1u32 as u32)), v288);
													(v287, v288) = (v302, v307);
													continue 'l63;
												} else {
													(v310, v311) = (v273, v288);
													break 'b71;
												}
											} else {
												(v310, v311) = (v273, v288);
												break 'b71;
											}
										}
										'l71: loop {
											v312 = any(&v310);
											if v312 {
												'b76: {
													v314 = cgt_r(v311, v277);
													v315 = v314;
													v316 = and_r(v310, v315);
													v317 = any(&v316);
													if v317 {
														v321 = i0a7fbfed73211d54(cx, fp.wrapping_add(4608), v316, a0, sub_r(v311, splat(1u32 as u32)), v89);
														v323 = bsl_r(v316, cne_r(v321, splat((0i64 as i32) as u32)), v314);
														v326 = v323;
														break 'b76;
													} else {
														v326 = v314;
														break 'b76;
													}
												}
												v327 = v326;
												v328 = and_r(v310, v327);
												v329 = any(&v328);
												if v329 {
													v332 = bsl_r(v328, sub_r(v311, splat(1u32 as u32)), v311);
													(v310, v311) = (v328, v332);
													continue 'l71;
												} else {
													v281 = v311;
													break 'b64;
												}
											} else {
												v281 = v311;
												break 'b64;
											}
										}
									}
								} else {
									v281 = v236;
									break 'b64;
								}
							}
							sta_u32(add64(a0, splat64(328u64 as u64)), v105, v236);
							sta_u32(add64(a0, splat64(332u64 as u64)), v105, v281);
							v191 = v105;
							break 'b15;
						} else {
							v191 = v10;
							break 'b15;
						}
					}
				}
			} else {
				v191 = v10;
				break 'b15;
			}
		}
		v192 = bic_r(v7, v191);
		v193 = any(&v192);
		if v193 {
			(v337, v338, v339) = (v192, v87, v86);
			'l31: loop {
				'b44: {
					v340 = any(&v337);
					if v340 {
						v343 = clt_r(v338, v339);
						v344 = and_r(v337, v343);
						v345 = any(&v344);
						if v345 {
							v350 = add_r(v338, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(v339, v338).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
							v351 = lda_u32(v100, v344);
							v352 = i0a7fbfed73211d54(cx, fp.wrapping_add(4608), v344, a0, v350, v351);
							v354 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v352.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
							v355 = and_r(v344, v354);
							v356 = bic_r(v344, v354);
							v358 = bsl_r(v355, add_r(v350, splat(1u32 as u32)), v338);
							v359 = bsl_r(v356, v350, v339);
							v360 = bic_r(v344, v191);
							(v337, v338, v339) = (v360, v358, v359);
							continue 'l31;
						} else {
							(v363, v364) = (v192, v338);
							break 'b44;
						}
					} else {
						(v363, v364) = (v192, v338);
						break 'b44;
					}
				}
				'l44: loop {
					'b56: {
						v365 = any(&v363);
						if v365 {
							'b60: {
								v372 = clt_r(v364, v49);
								v373 = v372;
								v374 = and_r(v363, v373);
								v375 = any(&v374);
								if v375 {
									v378 = lda_u32(v100, v374);
									v379 = i0a7fbfed73211d54(cx, fp.wrapping_add(4608), v374, a0, v364, v378);
									v381 = bsl_r(v374, ceq_r(v379, splat((0i64 as i32) as u32)), v372);
									v384 = v381;
									break 'b60;
								} else {
									v384 = v372;
									break 'b60;
								}
							}
							v385 = v384;
							v386 = and_r(v363, v385);
							v387 = any(&v386);
							if v387 {
								v390 = bsl_r(v386, add_r(v364, splat(1u32 as u32)), v364);
								v391 = bic_r(v386, v191);
								(v363, v364) = (v391, v390);
								continue 'l44;
							} else {
								break 'b56;
							}
						} else {
							break 'b56;
						}
					}
					sta_u32(add64(a0, splat64(328u64 as u64)), v192, v338);
					sta_u32(add64(a0, splat64(332u64 as u64)), v192, v364);
					return ;
				}
			}
		} else {
			return ;
		}
	} else {
		i37829b0b35cbe62d(cx, fp.wrapping_add(0), v7, v27, v31);
		return ;
	}
}

/// `clif_f17_end_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i91d3e40ffcab6fca(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v24: R<2>;
	'b3: {
		v0 = k;
		v5 = (l64(a0)[first(&v0) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = (l64(a1)[first(&v0) & 7] as u64);
		v11 = eq64(a1, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = orr_r(v8, v12);
		v14 = (l64(a2)[first(&v0) & 7] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v21 = ieda6e4d47954a336(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v22 = id51d00685a834511(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3, v21);
			v26 = v22;
			break 'b3;
		} else {
			v24 = ib0d205c69b64bb2d(cx, fp.wrapping_add(0), v0, v5, v9, v14, a3);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `atoms_end`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i91fe072fbc8b3851(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v8: u64;
	let mut v10: u32;
	let mut v11: u32;
	let mut v14: i64;
	let mut v17: i32;
	let mut v21: u32;
	let mut v23: R<2>;
	let mut v26: R<2>;
	v2 = k;
	v8 = (((a0 as u64)) as *const u64).read_unaligned();
	v10 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v11 = v10.wrapping_add(64u32);
	v14 = (((v11 & ((!7u32)))) as i64);
	v17 = (((v8.wrapping_add(((v11 as u64))) as u64)) as *const i32).read_unaligned();
	v21 = (v14.wrapping_add((((v17 as i64)).wrapping_mul((8i64 as i64)))) as u32);
	v23 = add_r(splat(v21 as u32), mul_r(splat(8u32 as u32), a1));
	v26 = ldg_u32_o((0u64.wrapping_add((v8 as u64))) as *const u8, ix_on(v2, v23), 1);
	return v26;
}

/// `clif_f16_parent_step`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i9292418a496f7ee4(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: u64, a3: R<2>) -> R<4> {
	let mut v4: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v32: R<4>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v63: R<4>;
	'b5: {
		v4 = k;
		v13 = ceq_r(a3, splat(0u32 as u32));
		v14 = and_r(v4, v13);
		v15 = (4294967295u32 as u64);
		v16 = bic_r(v4, v14);
		v17 = any(&v16);
		if v17 {
			v19 = sub_r(a3, splat(1u32 as u32));
			v20 = ic2873acdd9279d2a(cx, fp.wrapping_add(4096), v16, splat64(a0 as u64), a1, splat64(a2 as u64), 0u32, v19);
			v23 = eq64(and_r(v20, splat64(1u64 as u64)), splat64(0u64 as u64));
			v24 = and_r(v16, v23);
			v26 = bsl_w(v24, cat_w(v19, R([vdupq_n_u32(0); 2])), splat64(v15 as u64));
			v27 = orr_r(v14, v24);
			v28 = bic_r(v16, v27);
			v29 = any(&v28);
			if v29 {
				v35 = lo::<2, 4>(shr64(v20, (2u64 as u32) % 64));
				v38 = cge_r(sub_r(v35, splat(1u32 as u32)), a3);
				v39 = and_r(v28, v38);
				v40 = bsl_w(v39, splat64(v15 as u64), v26);
				v41 = orr_r(v27, v39);
				v42 = bic_r(v28, v41);
				v43 = any(&v42);
				if v43 {
					v46 = sub_r(a3, v35);
					v49 = ne64(and_r(v20, splat64(2u64 as u64)), splat64(0u64 as u64));
					v50 = and_r(v42, v49);
					v51 = cat_w(v46, R([vdupq_n_u32(0); 2]));
					v52 = bsl_w(v50, v51, v40);
					v53 = orr_r(v41, v50);
					v54 = bic_r(v42, v53);
					v56 = ceq_r(v46, splat(0u32 as u32));
					v57 = and_r(v54, v56);
					v58 = bsl_w(v57, splat64(v15 as u64), v52);
					v59 = orr_r(v53, v57);
					v60 = bic_r(v54, v59);
					v63 = bsl_w(v60, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v51), v58);
					v32 = v63;
					break 'b5;
				} else {
					v32 = v40;
					break 'b5;
				}
			} else {
				v32 = v26;
				break 'b5;
			}
		} else {
			v32 = splat64(v15 as u64);
			break 'b5;
		}
	}
	return v32;
}

/// `merge_passes_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i92a1ff1b79ae3ad8(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = ieb428f7004800ab1(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v61, v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `clif_f16_first_child`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i92af8c7116692221(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	'b5: {
		v0 = k;
		v9 = (l64(a0)[first(&v0) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = (l64(a1)[first(&v0) & 7] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = orr_r(v12, v16);
		v18 = (l64(a2)[first(&v0) & 7] as u64);
		v20 = eq64(a2, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b6: {
				v25 = cne_r(a3, splat(4294967295u32 as u32));
				v26 = v25;
				v27 = and_r(v0, v26);
				v28 = any(&v27);
				if v28 {
					v34 = i00339cd243e90dd6(cx, fp.wrapping_add(1536), v27, a0, a1, a2, a3);
					v36 = bsl_r(v27, cgt_r(v34, splat(1u32 as u32)), v25);
					v39 = v36;
					break 'b6;
				} else {
					v39 = v25;
					break 'b6;
				}
			}
			v40 = v39;
			v41 = and_r(v0, v40);
			v42 = add_r(a3, splat(1u32 as u32));
			v47 = lda_u32_o(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v41);
			v50 = and_r(v39, clt_r(v42, v47));
			v51 = bic_r(v0, v50);
			v52 = bsl_r(v51, splat(4294967295u32 as u32), v42);
			v32 = v52;
			break 'b5;
		} else {
			v30 = i8b6fb4a3eb12a2b9(cx, fp.wrapping_add(0), v0, v9, v13, v18, a3);
			v32 = v30;
			break 'b5;
		}
	}
	return v32;
}

/// `merge_encruns_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i92bc1f05e12ae173(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u32;
	let mut v35: u64;
	let mut v36: u64;
	let mut v40: u32;
	let mut v42: u32;
	let mut v44: u64;
	let mut v46: u32;
	let mut v52: u32;
	let mut v56: u32;
	let mut v57: u32;
	'b3: {
		v2 = k;
		v12 = (fp as u64).wrapping_add(7424);
		v13 = (fp as u64).wrapping_add(52736);
		i3e5a1de908f58da4(cx, fp.wrapping_add(32768), v2, a0, a1, a2, false, v12.wrapping_sub(v13));
		v17 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = if4d177b29973b08b(cx, fp.wrapping_add(32768), v2, a0, v19);
		v21 = (fp as u64).wrapping_add(21248);
		v22 = (fp as u64).wrapping_add(35840);
		i8b1c1eabb9d53f55(cx, fp.wrapping_add(32768), v2, v20, v17, v21.wrapping_sub(v22));
		v25 = (((v18 as u64)) as *const u32).read_unaligned();
		v26 = if4d177b29973b08b(cx, fp.wrapping_add(32768), v2, a0, v25);
		v28 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v29 = if4d177b29973b08b(cx, fp.wrapping_add(32768), v2, a0, v28);
		v30 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v21 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		v32 = (((v30 as u64)) as *const u64).read_unaligned();
		v34 = (((v32.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v35 = (fp as u64).wrapping_add(28928);
		v36 = (fp as u64).wrapping_add(46592);
		i4994edc55f0d4ba8(cx, fp.wrapping_add(32768), v2, v29, v12, v34, v35.wrapping_sub(v36));
		v40 = (((v35.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v42 = (((v35.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v21 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		v44 = (((v30 as u64)) as *const u64).read_unaligned();
		v46 = (((v44.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v46 != 0u32)) {
			v52 = 0u32;
			break 'b3;
		} else {
			'b6: {
				if ((v42 > 1u32)) {
					v56 = v42;
					break 'b6;
				} else {
					v56 = 1u32;
					break 'b6;
				}
			}
			v57 = v40.wrapping_mul(v56);
			v52 = v57;
			break 'b3;
		}
	}
	return v52;
}

/// `chains_finish`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i9300fc82f088fde6(cx: Cx) {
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
	i63af7957685a1c04(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wv_put`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i933ab1dc8549cd14(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: R<2>, a4: R<2>, a5: u32, a6: R<2>) {
	let mut v2: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v20: u32;
	let mut v24: R<2>;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v31: R<4>;
	let mut v34: R<2>;
	let mut v36: R<4>;
	let mut v37: u32;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v63: R<2>;
	let mut v54: u32;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v76: u32;
	let mut v77: R<2>;
	let mut v65: bool;
	let mut v67: u32;
	'b4: {
		v2 = k;
		v17 = a0.wrapping_add(324u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v24 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v20 as u32), a3), splat(0u32 as u32))));
		if ((0u32 < v18)) {
			v27 = 0u32;
			'l3: loop {
				'b9: {
					v28 = 4u32.wrapping_mul(v27);
					v29 = add_r(v24, splat(v28 as u32));
					v31 = add64(splat64(a2 as u64), cat_w(v29, R([vdupq_n_u32(0); 2])));
					if ((v27 == 3u32)) {
						v63 = splat(0u32 as u32);
						break 'b9;
					} else {
						v54 = (((v17 as u64)) as *const u32).read_unaligned();
						v58 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v54 as u32), a1), splat(v27 as u32))));
						v61 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v58), 1);
						v63 = v61;
						break 'b9;
					}
				}
				{ let i = words2(v29); stj_u32(v2, v63, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v65 = any(&v2);
				if v65 {
					v67 = v27.wrapping_add(1u32);
					if v65 {
						if ((v67 < v18)) {
							v27 = v67;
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
	v34 = add_r(v24, splat(8u32 as u32));
	v36 = add64(splat64(a2 as u64), cat_w(v34, R([vdupq_n_u32(0); 2])));
	v37 = (((v17 as u64)) as *const u32).read_unaligned();
	v41 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v37 as u32), a1), splat(2u32 as u32))));
	v44 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v41), 1);
	stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v34, 1, v2, mul_r(v44, a4));
	if ((a5 != 4294967295u32)) {
		v76 = 4u32.wrapping_mul(4u32.wrapping_add(a5));
		v77 = add_r(v24, splat(v76 as u32));
		stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v77, 1, v2, a6);
		return ;
	} else {
		return ;
	}
}

/// `k0_is_shape`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i93906a48d9c22733(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v36: R<2>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	'b3: {
		v2 = k;
		v10 = add64(a0, splat64(232u64 as u64));
		v11 = lda_u64(v10, v2);
		v12 = eq64(v11, splat64((0i64 as i64) as u64));
		v13 = v12;
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v17 = i78121c91448209e2(cx, fp.wrapping_add(2560), v14, a0, a1);
			v20 = bsl_r(v14, cne_r(and_r(v17, splat(65535u32 as u32)), splat(18u32 as u32)), v12);
			v23 = v20;
			break 'b3;
		} else {
			v23 = v12;
			break 'b3;
		}
	}
	'b8: {
		v24 = v23;
		v25 = and_r(v2, v24);
		v26 = bic_r(v2, v25);
		v27 = any(&v26);
		if v27 {
			'b9: {
				v29 = icc95f7001b3f88ae(cx, fp.wrapping_add(1536), v26, a0, a1, 2u32);
				v30 = cne_r(v29, splat(4294967295u32 as u32));
				v31 = v30;
				v32 = and_r(v26, v31);
				v33 = any(&v32);
				if v33 {
					v38 = idfbe224eb1f2c582(cx, fp.wrapping_add(1536), v32, a0, v29);
					v39 = lda_u64(v10, v32);
					v41 = bsl_r(v32, eq64(v38, v39), v30);
					v44 = v41;
					break 'b9;
				} else {
					v44 = v30;
					break 'b9;
				}
			}
			v45 = bsl_r(v26, v44, splat(if false { u32::MAX } else { 0 }));
			v36 = v45;
			break 'b8;
		} else {
			v36 = splat(if false { u32::MAX } else { 0 });
			break 'b8;
		}
	}
	return v36;
}

/// `wv_key_lowest`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i93a7e41780ea4e77(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v20: i64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v35: R<2>;
	let mut v36: u32;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v33: R<2>;
	let mut v42: bool;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v67: R<4>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<4>;
	let mut v99: R<2>;
	let mut v100: R<4>;
	let mut v143: R<4>;
	let mut v144: R<4>;
	let mut v145: u64;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v108: R<4>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v152: u64;
	let mut v153: u64;
	let mut v157: u64;
	let mut v158: u64;
	let mut v109: bool;
	let mut v140: u32;
	let mut v163: R<4>;
	let mut v165: R<4>;
	let mut v166: R<4>;
	let mut v171: R<4>;
	let mut v173: R<4>;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v111: R<4>;
	let mut v115: R<2>;
	let mut v116: R<4>;
	let mut v120: R<2>;
	let mut v125: R<4>;
	let mut v128: R<4>;
	let mut v180: bool;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<4>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v138: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v182: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v183: R<2>;
	let mut v205: R<2>;
	let mut v206: u32;
	let mut v207: R<2>;
	let mut v201: R<2>;
	let mut v208: bool;
	let mut v202: R<2>;
	let mut v203: bool;
	let mut v215: R<4>;
	let mut v216: R<4>;
	let mut v220: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v210: R<2>;
	let mut v317: R<2>;
	let mut v231: R<2>;
	let mut v232: R<4>;
	let mut v235: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v243: R<4>;
	let mut v244: R<4>;
	let mut v245: R<4>;
	let mut v246: R<4>;
	let mut v247: R<4>;
	let mut v251: R<2>;
	let mut v254: R<4>;
	let mut v256: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v262: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: bool;
	let mut v271: R<2>;
	let mut v276: R<4>;
	let mut v277: R<4>;
	let mut v278: R<4>;
	let mut v282: R<2>;
	let mut v283: R<4>;
	let mut v287: R<2>;
	let mut v293: R<2>;
	let mut v296: R<2>;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v297: bool;
	let mut v314: u32;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: bool;
	let mut v305: R<4>;
	let mut v306: R<4>;
	let mut v307: R<4>;
	let mut v308: R<4>;
	let mut v309: R<4>;
	let mut v311: R<2>;
	'b4: {
		v4 = k;
		v20 = 0i64;
		v26 = ceq_r(a6, splat(4294967295u32 as u32));
		v27 = and_r(v4, v26);
		v28 = bic_r(v4, v27);
		v29 = any(&v28);
		if v29 {
			(v35, v36, v37, v38, v39, v40, v41) = (v28, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
			'l3: loop {
				'b9: {
					v42 = any(&v35);
					if v42 {
						v50 = add64(a0, splat64(176u64 as u64));
						v51 = lda_u64(v50, v35);
						v55 = lda_u32(add64(v51, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v35);
						v56 = clt_r(splat(v36 as u32), v55);
						v59 = and_r(v56, clt_r(v37, splat(2u32 as u32)));
						v60 = and_r(v35, v59);
						v61 = any(&v60);
						if v61 {
							'b16: {
								v64 = add64(a0, splat64(184u64 as u64));
								v65 = lda_u64(v64, v60);
								v66 = i4affa985f4d68392(cx, fp.wrapping_add(38912), v60, v65, a3, splat(v36 as u32));
								v67 = lda_u64(v50, v60);
								v71 = add_r(a2, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v36))) as u32));
								v74 = lda_u32(add64(v67, cat_w(v71, R([vdupq_n_u32(0); 2]))), v60);
								v75 = ceq_r(v66, splat(4294967295u32 as u32));
								v76 = cne_r(v74, splat(1u32 as u32));
								v78 = and_r(v76, cne_r(v74, splat(4u32 as u32)));
								v82 = orr_r(v75, and_r(v78, cne_r(v74, splat(5u32 as u32))));
								v83 = and_r(v60, v82);
								v84 = bic_r(v60, v83);
								v85 = bic_r(v84, v27);
								v86 = any(&v85);
								if v86 {
									'b19: {
										v90 = ceq_r(v74, splat(1u32 as u32));
										v91 = and_r(v85, v90);
										v92 = bic_r(v85, v90);
										v93 = any(&v91);
										if v93 {
											v104 = lda_u64(v64, v91);
											v105 = ica37937276c61c21(cx, fp.wrapping_add(38912), v91, a0, v104, a3, a4, a5, splat(v36 as u32));
											v108 = v105;
											break 'b19;
										} else {
											v108 = splat64(v20 as u64);
											break 'b19;
										}
									}
									'b26: {
										v109 = any(&v92);
										if v109 {
											v111 = lda_u64(v50, v92);
											v115 = lda_u32(add64(v111, cat_w(add_r(v71, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v92);
											v116 = cat_w(v115, R([vdupq_n_u32(0); 2]));
											v120 = lda_u32(add64(v111, cat_w(add_r(v71, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v92);
											v125 = bsl_w(v92, orr_r(v116, shl64(cat_w(v120, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), v108);
											v128 = v125;
											break 'b26;
										} else {
											v128 = v108;
											break 'b26;
										}
									}
									v130 = ceq_r(v37, splat(0u32 as u32));
									v131 = and_r(v85, v130);
									v132 = bic_r(v85, v130);
									v133 = bsl_r(v131, v66, v38);
									v134 = bsl_w(v131, v128, v39);
									v135 = bsl_r(v132, v66, v40);
									v136 = bsl_w(v132, v128, v41);
									v138 = bsl_r(v85, add_r(v37, splat(1u32 as u32)), v37);
									(v96, v97, v98, v99, v100) = (v138, v133, v134, v135, v136);
									break 'b16;
								} else {
									(v96, v97, v98, v99, v100) = (v37, v38, v39, v40, v41);
									break 'b16;
								}
							}
							v101 = bic_r(v60, v27);
							v102 = any(&v101);
							if v102 {
								v140 = v36.wrapping_add(1u32);
								(v35, v36, v37, v38, v39, v40, v41) = (v101, v140, v96, v97, v98, v99, v100);
								continue 'l3;
							} else {
								(v44, v45, v46, v47, v48) = (v96, v97, v99, v98, v100);
								break 'b9;
							}
						} else {
							(v44, v45, v46, v47, v48) = (v37, v38, v40, v39, v41);
							break 'b9;
						}
					} else {
						(v44, v45, v46, v47, v48) = (v37, v38, v40, v39, v41);
						break 'b9;
					}
				}
				if v29 {
					'b22: {
						v143 = fla((fp as u64).wrapping_add(12288), 384);
						v144 = fla((fp as u64).wrapping_add(24576), 384);
						v145 = (l64(a0)[first(&v28) & 7] as u64);
						v147 = eq64(a0, splat64(v145 as u64));
						v148 = bic_r(v28, v147);
						v149 = any(&v148);
						if v149 {
							v152 = (fp as u64).wrapping_add(24576);
							v153 = (fp as u64).wrapping_add(57344);
							i03a8f3bba63350a2(cx, fp.wrapping_add(38912), v28, a0, a6, v152.wrapping_sub(v153));
							break 'b22;
						} else {
							v157 = (fp as u64).wrapping_add(24576);
							v158 = (fp as u64).wrapping_add(57344);
							i0fe57e9ecf0dca34(cx, fp.wrapping_add(38912), v28, v145, a6, v157.wrapping_sub(v158));
							break 'b22;
						}
					}
					cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(24576), &v28, 384);
					v163 = fla((fp as u64).wrapping_add(12592), 384);
					stj_u32(v28, v44, |j| (((fp as u64).wrapping_add(12592)).wrapping_add(j as u64 * 384)) as *mut u8);
					v165 = fla((fp as u64).wrapping_add(12568), 384);
					v166 = cat_w(v45, R([vdupq_n_u32(0); 2]));
					stj_u64(v28, orr_r(v166, shl64(cat_w(v46, R([vdupq_n_u32(0); 2])), (4u64 as u32) % 64)), |j| (((fp as u64).wrapping_add(12568)).wrapping_add(j as u64 * 384)) as *mut u8);
					v171 = fla((fp as u64).wrapping_add(12552), 384);
					stj_u64(v28, v47, |j| (((fp as u64).wrapping_add(12552)).wrapping_add(j as u64 * 384)) as *mut u8);
					v173 = fla((fp as u64).wrapping_add(12560), 384);
					stj_u64(v28, v48, |j| (((fp as u64).wrapping_add(12560)).wrapping_add(j as u64 * 384)) as *mut u8);
					v175 = i94256fa14f289fee(cx, fp.wrapping_add(38912), v28, v143);
					(v177, v178, v179) = (v28, v175, splat(4294967295u32 as u32));
					'l25: loop {
						'b31: {
							v180 = any(&v177);
							if v180 {
								v186 = cne_r(v178, splat(4294967295u32 as u32));
								v187 = and_r(v177, v186);
								v188 = any(&v187);
								if v188 {
									'b35: {
										v192 = cge_r(v178, v179);
										v193 = and_r(v187, v192);
										v194 = bic_r(v187, v193);
										v195 = bic_r(v194, v27);
										v196 = any(&v195);
										if v196 {
											(v205, v206, v207) = (v195, 0u32, splat(if true { u32::MAX } else { 0 }));
											'l34: loop {
												'b42: {
													v208 = any(&v205);
													if v208 {
														v215 = add64(a0, splat64(176u64 as u64));
														v216 = lda_u64(v215, v205);
														v220 = lda_u32(add64(v216, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v205);
														v223 = and_r(clt_r(splat(v206 as u32), v220), v207);
														v224 = and_r(v205, v223);
														v225 = any(&v224);
														if v225 {
															'b45: {
																v231 = add_r(a2, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v206))) as u32));
																v232 = lda_u64(v215, v224);
																v235 = lda_u32(add64(v232, cat_w(v231, R([vdupq_n_u32(0); 2]))), v224);
																v237 = ceq_r(v235, splat(3u32 as u32));
																v238 = and_r(v224, v237);
																v239 = bic_r(v224, v237);
																v240 = any(&v238);
																if v240 {
																	v243 = add64(a0, splat64(184u64 as u64));
																	v244 = lda_u64(v243, v238);
																	v245 = ica37937276c61c21(cx, fp.wrapping_add(38912), v238, a0, v244, a3, a6, v178, splat(v206 as u32));
																	v246 = lda_u64(v243, v238);
																	v247 = lda_u64(v215, v238);
																	v251 = lda_u32(add64(v247, cat_w(add_r(v231, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v238);
																	v254 = ica37937276c61c21(cx, fp.wrapping_add(38912), v238, a0, v246, a3, a6, v178, and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v251.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)));
																	v256 = bsl_r(v238, eq64(v245, v254), v207);
																	v259 = v256;
																	break 'b45;
																} else {
																	v259 = v207;
																	break 'b45;
																}
															}
															'b50: {
																v260 = any(&v239);
																if v260 {
																	'b51: {
																		v262 = ceq_r(v235, splat(4u32 as u32));
																		v265 = orr_r(v262, ceq_r(v235, splat(5u32 as u32)));
																		v266 = and_r(v239, v265);
																		v267 = bic_r(v239, v265);
																		v268 = any(&v266);
																		if v268 {
																			v276 = lda_u64(add64(a0, splat64(184u64 as u64)), v266);
																			v277 = ica37937276c61c21(cx, fp.wrapping_add(38912), v266, a0, v276, a3, a6, v178, splat(v206 as u32));
																			v278 = lda_u64(v215, v266);
																			v282 = lda_u32(add64(v278, cat_w(add_r(v231, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v266);
																			v283 = cat_w(v282, R([vdupq_n_u32(0); 2]));
																			v287 = lda_u32(add64(v278, cat_w(add_r(v231, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v266);
																			v293 = bsl_r(v266, eq64(v277, orr_r(v283, shl64(cat_w(v287, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64))), v259);
																			v296 = v293;
																			break 'b51;
																		} else {
																			v296 = v259;
																			break 'b51;
																		}
																	}
																	v297 = any(&v267);
																	if v297 {
																		v300 = ceq_r(v235, splat(1u32 as u32));
																		v301 = and_r(v267, v300);
																		v302 = any(&v301);
																		if v302 {
																			v305 = add64(a0, splat64(184u64 as u64));
																			v306 = lda_u64(v305, v301);
																			v307 = ica37937276c61c21(cx, fp.wrapping_add(38912), v301, a0, v306, a3, a6, v178, splat(v206 as u32));
																			v308 = lda_u64(v305, v301);
																			v309 = ica37937276c61c21(cx, fp.wrapping_add(38912), v301, a0, v308, a3, a4, a5, splat(v206 as u32));
																			v311 = bsl_r(v301, eq64(v307, v309), v296);
																			v271 = v311;
																			break 'b50;
																		} else {
																			v271 = v296;
																			break 'b50;
																		}
																	} else {
																		v271 = v296;
																		break 'b50;
																	}
																} else {
																	v271 = v259;
																	break 'b50;
																}
															}
															v272 = bic_r(v224, v27);
															v273 = any(&v272);
															if v273 {
																v314 = v206.wrapping_add(1u32);
																(v205, v206, v207) = (v272, v314, v271);
																continue 'l34;
															} else {
																v210 = v271;
																break 'b42;
															}
														} else {
															v210 = v207;
															break 'b42;
														}
													} else {
														v210 = v207;
														break 'b42;
													}
												}
												v211 = v210;
												v212 = and_r(v195, v211);
												v213 = bsl_r(v212, v178, v179);
												v201 = v213;
												break 'b35;
											}
										} else {
											v201 = v179;
											break 'b35;
										}
									}
									v202 = bic_r(v187, v27);
									v203 = any(&v202);
									if v203 {
										v317 = i94256fa14f289fee(cx, fp.wrapping_add(38912), v202, v143);
										(v177, v178, v179) = (v202, v317, v201);
										continue 'l25;
									} else {
										v182 = v201;
										break 'b31;
									}
								} else {
									v182 = v179;
									break 'b31;
								}
							} else {
								v182 = v179;
								break 'b31;
							}
						}
						v183 = bsl_r(v28, v182, splat(4294967295u32 as u32));
						v33 = v183;
						break 'b4;
					}
				} else {
					v33 = splat(4294967295u32 as u32);
					break 'b4;
				}
			}
		} else {
			v33 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v33;
}

/// `merge_encruns_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i93c26d6523e8aae2(cx: Cx) {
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
	ib44686662cd9eeae(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `sk_varint`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i93df8d3381dffd59(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) -> u64 {
	let mut v2: R<2>;
	let mut v5: R<2>;
	let mut v11: u64;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v17: u8;
	let mut v18: u32;
	let mut v20: u64;
	let mut v23: u64;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: u64;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: u32;
	let mut v46: u64;
	let mut v49: u64;
	v2 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v11 = 0u64;
	(v13, v14, v15, v16) = (0u32, 0u64, v5, v11);
	'l1: loop {
		'b4: {
			v17 = i522242e52e37414d(cx, fp.wrapping_add(1536), v2, a0);
			v18 = (v17 as u32);
			v20 = (((v18 & 127u32)) as u64);
			v23 = (v14 | v20.wrapping_shl(((v13 as u64)) as u32));
			if ((((v18 & 128u32)) == 0u32)) {
				v28 = orr_r(v15, v2);
				(v31, v32) = (v28, v23);
				break 'b4;
			} else {
				(v31, v32) = (v15, v16);
				break 'b4;
			}
		}
		'b9: {
			v33 = bic_r(v2, v31);
			v34 = any(&v33);
			if v34 {
				v36 = v13.wrapping_add(7u32);
				if v34 {
					if ((v36 < 64u32)) {
						(v13, v14, v15, v16) = (v36, v23, v31, v32);
						continue 'l1;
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
		'b14: {
			if v34 {
				(((a0.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
				v46 = if any(&v33) { 0u64 } else { v32 };
				v49 = v46;
				break 'b14;
			} else {
				v49 = v32;
				break 'b14;
			}
		}
		return v49;
	}
}

/// `layer_serves`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i93eae3c0eb9d9b26(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v7: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v34: R<2>;
	let mut v35: u32;
	let mut v36: R<2>;
	let mut v32: R<2>;
	let mut v37: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v39: R<2>;
	let mut v55: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v61: u64;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v71: u32;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<4>;
	let mut v78: R<4>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v92: R<4>;
	let mut v95: R<4>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<4>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v118: R<2>;
	let mut v119: u32;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v135: R<4>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v156: u32;
	let mut v157: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v158: bool;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v160: R<2>;
	let mut v176: R<4>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v183: u64;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: bool;
	let mut v193: u32;
	let mut v196: u32;
	'b4: {
		v7 = k;
		v22 = ceq_r(a2, splat(0u32 as u32));
		v23 = and_r(v7, v22);
		v24 = bic_r(v7, v23);
		v25 = any(&v24);
		if v25 {
			v28 = lda_u32(add64(a0, splat64(56u64 as u64)), v24);
			v29 = cle_r(a2, v28);
			(v34, v35, v36) = (v24, 0u32, v29);
			'l3: loop {
				'b9: {
					v37 = any(&v34);
					if v37 {
						v49 = and_r(clt_r(splat(v35 as u32), a2), v36);
						v50 = and_r(v34, v49);
						v51 = any(&v50);
						if v51 {
							v55 = lda_u64(add64(a0, splat64(24u64 as u64)), v50);
							v58 = lda_u8(add64(v55, splat64(((v35 as u64)) as u64)), v50);
							v59 = v58;
							v61 = (4u32.wrapping_mul(v35) as u64);
							v66 = bsl_r(v50, ceq_r(v59, and_r((lo::<2, 4>(shr64(a1, (v61 as u32) % 64))), splat(15u32 as u32))), v36);
							v67 = bic_r(v50, v23);
							v68 = any(&v67);
							if v68 {
								v71 = v35.wrapping_add(1u32);
								(v34, v35, v36) = (v67, v71, v66);
								continue 'l3;
							} else {
								v39 = v66;
								break 'b9;
							}
						} else {
							v39 = v36;
							break 'b9;
						}
					} else {
						v39 = v36;
						break 'b9;
					}
				}
				v40 = v39;
				v41 = and_r(v24, v40);
				v42 = bsl_r(v41, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v43 = orr_r(v23, v41);
				v44 = bic_r(v24, v43);
				v45 = any(&v44);
				if v45 {
					'b16: {
						v74 = ceq_r(a2, splat(1u32 as u32));
						v75 = v74;
						v76 = and_r(v44, v75);
						v77 = add64(a0, splat64(32u64 as u64));
						v78 = lda_u64(v77, v76);
						v80 = and_r(v74, ne64(v78, splat64(0u64 as u64)));
						v81 = v80;
						v82 = and_r(v44, v81);
						v84 = lda_u32(add64(a0, splat64(40u64 as u64)), v82);
						v86 = and_r(v80, cne_r(v84, splat(2u32 as u32)));
						v87 = v86;
						v88 = and_r(v44, v87);
						v89 = any(&v88);
						if v89 {
							v92 = lda_u64(v77, v88);
							v95 = i2859f4fe16c9440d(cx, fp.wrapping_add(5632), v88, v92, and_r((lo::<2, 4>(a1)), splat(15u32 as u32)));
							v97 = bsl_r(v88, ne64(v95, splat64(0u64 as u64)), v86);
							v100 = v97;
							break 'b16;
						} else {
							v100 = v86;
							break 'b16;
						}
					}
					v101 = v100;
					v102 = and_r(v44, v101);
					v103 = bsl_r(v102, splat(if true { u32::MAX } else { 0 }), v42);
					v104 = orr_r(v43, v102);
					v105 = bic_r(v44, v104);
					v106 = any(&v105);
					if v106 {
						v109 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v105), R([vdupq_n_u32(0); 2]));
						v110 = v109;
						v111 = bic_r(v105, v110);
						v112 = lda_u64(a0, v111);
						v114 = lda_u32_o(add64(v112, splat64(36u64 as u64)), v111);
						v115 = bsl_r(v111, v114, splat(0u32 as u32));
						(v118, v119, v120, v121) = (v105, 0u32, v104, v103);
						'l19: loop {
							'b24: {
								v122 = any(&v118);
								if v122 {
									v130 = clt_r(splat(v119 as u32), v115);
									v131 = and_r(v118, v130);
									v132 = any(&v131);
									if v132 {
										v135 = ic20a5ce629f1123d(cx, fp.wrapping_add(5632), v131, a0, v119);
										v137 = lda_u32(add64(v135, splat64(0u64 as u64)), v131);
										v139 = lda_u32(add64(v135, splat64(4u64 as u64)), v131);
										v140 = ceq_r(v139, splat(2u32 as u32));
										v143 = orr_r(v140, ceq_r(v139, splat(3u32 as u32)));
										v144 = bic_r(v131, v143);
										v146 = and_r(cge_r(v137, a2), splat(1));
										v147 = ceq_r(v139, splat(0u32 as u32));
										v152 = cne_r(bsl_r(v144, and_r(and_r(v147, ceq_r(v137, a2)), splat(1)), v146), R([vdupq_n_u32(0); 2]));
										(v155, v156, v157) = (v131, 0u32, v152);
										'l25: loop {
											'b30: {
												v158 = any(&v155);
												if v158 {
													v171 = and_r(clt_r(splat(v156 as u32), a2), v157);
													v172 = and_r(v155, v171);
													v173 = any(&v172);
													if v173 {
														v176 = add64(v135, splat64(8u64 as u64));
														v180 = lda_u16(add64(v176, splat64(((2u32.wrapping_mul(v156) as u64)) as u64)), v172);
														v181 = v180;
														v183 = (4u32.wrapping_mul(v156) as u64);
														v188 = bsl_r(v172, ceq_r(v181, and_r((lo::<2, 4>(shr64(a1, (v183 as u32) % 64))), splat(15u32 as u32))), v157);
														v189 = bic_r(v172, v120);
														v190 = any(&v189);
														if v190 {
															v193 = v156.wrapping_add(1u32);
															(v155, v156, v157) = (v189, v193, v188);
															continue 'l25;
														} else {
															v160 = v188;
															break 'b30;
														}
													} else {
														v160 = v157;
														break 'b30;
													}
												} else {
													v160 = v157;
													break 'b30;
												}
											}
											v161 = bic_r(v131, v120);
											v162 = v160;
											v163 = and_r(v161, v162);
											v164 = bsl_r(v163, splat(if true { u32::MAX } else { 0 }), v121);
											v165 = orr_r(v120, v163);
											v166 = bic_r(v131, v165);
											v167 = any(&v166);
											if v167 {
												v196 = v119.wrapping_add(1u32);
												(v118, v119, v120, v121) = (v166, v196, v165, v164);
												continue 'l19;
											} else {
												(v124, v125) = (v165, v164);
												break 'b24;
											}
										}
									} else {
										(v124, v125) = (v120, v121);
										break 'b24;
									}
								} else {
									(v124, v125) = (v120, v121);
									break 'b24;
								}
							}
							v126 = bic_r(v105, v124);
							v127 = bsl_r(v126, splat(if false { u32::MAX } else { 0 }), v125);
							v32 = v127;
							break 'b4;
						}
					} else {
						v32 = v103;
						break 'b4;
					}
				} else {
					v32 = v42;
					break 'b4;
				}
			}
		} else {
			v32 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v32;
}

/// `ch_arg`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i93ede744869a83f5(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: R<4>, a4: i64, a5: i64) -> R<2> {
	let mut v0: R<2>;
	let mut v9: R<2>;
	let mut v16: u32;
	let mut v18: u32;
	let mut v31: R<2>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: u64;
	let mut v25: u64;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v57: R<4>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v67: R<4>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v77: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v88: R<2>;
	'b3: {
		v0 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v16 = 0u32;
		v18 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v18 == 4294967295u32)) {
			v31 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v22 = fla((fp as u64).wrapping_add(8192), 384);
			v23 = fla((fp as u64).wrapping_add(20480), 384);
			v24 = (fp as u64).wrapping_add(20480);
			v25 = (fp as u64).wrapping_add(65536);
			i199bd405137da707(cx, fp.wrapping_add(33792), v0, a0, v18, 0u32, a1, 1u32, a2, v24.wrapping_sub(v25));
			cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(20480), &v0, 384);
			v29 = i94256fa14f289fee(cx, fp.wrapping_add(33792), v0, v22);
			(v33, v34, v35, v36) = (v0, v29, splat(v16 as u32), v9);
			'l4: loop {
				'b9: {
					v37 = any(&v33);
					if v37 {
						v45 = cne_r(v34, splat(4294967295u32 as u32));
						v46 = and_r(v33, v45);
						v47 = any(&v46);
						if v47 {
							'b12: {
								v50 = ia5ce4cb57d8d7afa(cx, fp.wrapping_add(33792), v46, a0, splat(v18 as u32), v34, splat(2u32 as u32));
								v51 = eq64(v50, a3);
								v52 = v51;
								v53 = and_r(v46, v52);
								v54 = any(&v53);
								if v54 {
									v57 = ia5ce4cb57d8d7afa(cx, fp.wrapping_add(33792), v53, a0, splat(v18 as u32), v34, splat(3u32 as u32));
									v59 = bsl_r(v53, eq64(v57, splat64(a4 as u64)), v51);
									v62 = v59;
									break 'b12;
								} else {
									v62 = v51;
									break 'b12;
								}
							}
							'b15: {
								v63 = v62;
								v64 = and_r(v46, v63);
								v65 = any(&v64);
								if v65 {
									v67 = ia5ce4cb57d8d7afa(cx, fp.wrapping_add(33792), v64, a0, splat(v18 as u32), v34, splat(4u32 as u32));
									v69 = bsl_r(v64, eq64(v67, splat64(a5 as u64)), v62);
									v72 = v69;
									break 'b15;
								} else {
									v72 = v62;
									break 'b15;
								}
							}
							'b18: {
								v73 = v72;
								v74 = and_r(v46, v73);
								v75 = any(&v74);
								if v75 {
									v77 = ia5ce4cb57d8d7afa(cx, fp.wrapping_add(33792), v74, a0, splat(v18 as u32), v34, splat(5u32 as u32));
									v79 = bsl_r(v74, (lo::<2, 4>(v77)), v35);
									v80 = orr_r(v36, v74);
									(v83, v84) = (v80, v79);
									break 'b18;
								} else {
									(v83, v84) = (v36, v35);
									break 'b18;
								}
							}
							v85 = bic_r(v46, v83);
							v86 = any(&v85);
							if v86 {
								v88 = i94256fa14f289fee(cx, fp.wrapping_add(33792), v85, v22);
								(v33, v34, v35, v36) = (v85, v88, v84, v83);
								continue 'l4;
							} else {
								(v39, v40) = (v83, v84);
								break 'b9;
							}
						} else {
							(v39, v40) = (v36, v35);
							break 'b9;
						}
					} else {
						(v39, v40) = (v36, v35);
						break 'b9;
					}
				}
				v41 = bic_r(v0, v39);
				v42 = bsl_r(v41, splat(4294967295u32 as u32), v40);
				v31 = v42;
				break 'b3;
			}
		}
	}
	return v31;
}

/// `row_before`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i942328e7459b260e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v11: bool;
	let mut v13: u32;
	let mut v15: u64;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v24: u8;
	let mut v25: u32;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v39: R<2>;
	let mut v44: u32;
	'b4: {
		v1 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v11 = false;
		v13 = (((a0.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v15 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		if ((0u32 < v13)) {
			(v18, v19, v20, v21) = (v1, 0u32, splat(if v11 { u32::MAX } else { 0 }), v7);
			'l3: loop {
				v24 = (((base_on(&v18, (v15.wrapping_add(((v19 as u64))) as u64)) as u64)) as *const u8).read_unaligned();
				v25 = (v24 as u32);
				v26 = i44e643b17bd4521f(cx, fp.wrapping_add(7168), v18, a0, a1, v25);
				v27 = i44e643b17bd4521f(cx, fp.wrapping_add(7168), v18, a2, a3, v25);
				v29 = ne64(v26, v27);
				v30 = and_r(v18, v29);
				v32 = bsl_r(v30, lt64s(v26, v27), v20);
				v33 = orr_r(v21, v30);
				v34 = bic_r(v18, v33);
				v35 = any(&v34);
				if v35 {
					v44 = v19.wrapping_add(1u32);
					if v35 {
						if ((v44 < v13)) {
							(v18, v19, v20, v21) = (v34, v44, v32, v33);
							continue 'l3;
						} else {
							(v37, v38) = (v33, v32);
							break 'b4;
						}
					} else {
						(v37, v38) = (v33, v32);
						break 'b4;
					}
				} else {
					(v37, v38) = (v33, v32);
					break 'b4;
				}
			}
		} else {
			(v37, v38) = (v7, splat(if v11 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v39 = bic_r(v1, v37);
	return bsl_r(v39, splat(if false { u32::MAX } else { 0 }), v38);
}

/// `probe_next`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i94256fa14f289fee(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v4: R<2>;
	let mut v21: u32;
	let mut v32: u64;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v185: bool;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<4>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<4>;
	let mut v98: R<4>;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v190: R<4>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<4>;
	let mut v196: R<2>;
	let mut v197: R<4>;
	let mut v198: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: bool;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v117: R<2>;
	let mut v206: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v215: R<4>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v222: R<2>;
	let mut v412: R<4>;
	let mut v413: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: bool;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v223: bool;
	let mut v423: R<4>;
	let mut v424: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: bool;
	let mut v142: R<4>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v225: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v233: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v157: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v253: R<2>;
	let mut v255: R<4>;
	let mut v257: R<2>;
	let mut v262: R<2>;
	let mut v265: R<2>;
	let mut v234: R<2>;
	let mut v237: R<4>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v244: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v438: R<2>;
	let mut v439: bool;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v164: R<4>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v266: bool;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: bool;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v441: R<2>;
	let mut v444: R<2>;
	let mut v172: R<2>;
	let mut v268: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v276: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v314: R<2>;
	let mut v317: R<2>;
	let mut v308: R<2>;
	let mut v279: R<4>;
	let mut v281: R<2>;
	let mut v283: R<4>;
	let mut v285: R<2>;
	let mut v287: R<4>;
	let mut v288: R<2>;
	let mut v289: R<4>;
	let mut v291: R<2>;
	let mut v294: R<2>;
	let mut v277: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: bool;
	let mut v295: R<2>;
	let mut v297: R<2>;
	let mut v322: R<2>;
	let mut v324: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: bool;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: bool;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: bool;
	let mut v351: R<4>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: bool;
	let mut v358: R<2>;
	let mut v364: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: bool;
	let mut v367: R<2>;
	let mut v370: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: bool;
	let mut v380: R<4>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: bool;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v394: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: bool;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v401: R<4>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: bool;
	let mut v409: R<2>;
	'b4: {
		v2 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v21 = 0u32;
		v32 = (l64(a0)[first(&v2) & 7] as u64);
		v34 = eq64(a0, splat64(v32 as u64));
		v35 = bic_r(v2, v34);
		v36 = any(&v35);
		if v36 {
			(v43, v44, v45) = (v2, v4, splat(v21 as u32));
			'l3: loop {
				(v47, v48, v49, v50) = (v43, v4, v44, v45);
				'l5: loop {
					'b10: {
						v51 = any(&v47);
						if v51 {
							v57 = lda_u32(add64(a0, splat64(320u64 as u64)), v47);
							v58 = ceq_r(v57, splat(3u32 as u32));
							v59 = v58;
							v60 = and_r(v47, v59);
							v61 = add64(a0, splat64(328u64 as u64));
							v62 = lda_u32(v61, v60);
							v65 = and_r(v58, cne_r(v62, splat(0u32 as u32)));
							v66 = and_r(v47, v65);
							v67 = any(&v66);
							if v67 {
								'b15: {
									v70 = add64(a0, splat64(332u64 as u64));
									v71 = lda_u32(v70, v66);
									v73 = ceq_r(v71, splat(0u32 as u32));
									v74 = and_r(v66, v73);
									v75 = any(&v74);
									if v75 {
										sta_u32(v61, v74, splat(0u32 as u32));
										v79 = orr_r(v48, v74);
										v82 = v79;
										break 'b15;
									} else {
										v82 = v48;
										break 'b15;
									}
								}
								'b26: {
									v83 = bic_r(v66, v82);
									v84 = bic_r(v83, v49);
									v85 = any(&v84);
									if v85 {
										'b30: {
											v87 = lda_u32(v70, v84);
											sta_u32(v70, v84, sub_r(v87, splat(1u32 as u32)));
											v90 = lda_u32(v61, v84);
											v91 = sub_r(v90, splat(1u32 as u32));
											v92 = add64(a0, splat64(184u64 as u64));
											v94 = lda_u32(add64(v92, splat64(44u64 as u64)), v84);
											v95 = add_r(v94, v91);
											v96 = lda_u64(v92, v84);
											v98 = lda_u64(add64(a0, splat64(352u64 as u64)), v84);
											v104 = lda_u32(add64(v96, add64(v98, mul64(splat64(4u64 as u64), cat_w(v91, R([vdupq_n_u32(0); 2]))))), v84);
											sta_u32(v61, v84, v104);
											v107 = lda_u32(add64(a0, splat64(304u64 as u64)), v84);
											v108 = iee65db1a46ac68c0(cx, fp.wrapping_add(1536), v84, a0, v92, v95, v107);
											v109 = cne_r(v108, splat((0i64 as i32) as u32));
											v110 = v109;
											v111 = bic_r(v84, v110);
											v112 = any(&v111);
											if v112 {
												v119 = i8ec27f27bd7f8923(cx, fp.wrapping_add(1536), v111, a0, v92, v95);
												v120 = bsl_r(v111, v119, v109);
												v123 = v120;
												break 'b30;
											} else {
												v123 = v109;
												break 'b30;
											}
										}
										v124 = v123;
										v125 = and_r(v84, v124);
										v126 = bic_r(v84, v82);
										v127 = bic_r(v126, v125);
										v128 = bic_r(v127, v49);
										v129 = any(&v128);
										if v129 {
											'b48: {
												v132 = lda_u32(add64(a0, splat64(308u64 as u64)), v128);
												v134 = lda_u32(add64(a0, splat64(312u64 as u64)), v128);
												v135 = i40ad03bfd7bf2886(cx, fp.wrapping_add(1536), v128, a0, v132, v134, v92, v95);
												v136 = v135;
												v137 = and_r(v128, v136);
												v138 = any(&v137);
												if v138 {
													'b53: {
														v142 = lda_u64(add64(v92, splat64(72u64 as u64)), v137);
														v144 = ne64(v142, splat64(0u64 as u64));
														v145 = and_r(v137, v144);
														v146 = any(&v145);
														if v146 {
															{ let mut b = bits(&v145); if b != 0 { let a = l64(add64(v142, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
															break 'b53;
														} else {
															break 'b53;
														}
													}
													v160 = bsl_r(v137, v95, v50);
													v161 = orr_r(v49, v137);
													(v149, v150) = (v161, v160);
													break 'b48;
												} else {
													(v149, v150) = (v49, v50);
													break 'b48;
												}
											}
											v151 = bic_r(v128, v82);
											v152 = bic_r(v151, v125);
											v153 = bic_r(v152, v149);
											v154 = any(&v153);
											if v154 {
												v164 = lda_u64(add64(v92, splat64(72u64 as u64)), v153);
												v166 = ne64(v164, splat64(0u64 as u64));
												v167 = and_r(v153, v166);
												v168 = any(&v167);
												if v168 {
													{ let mut b = bits(&v167); if b != 0 { let a = l64(add64(v164, splat64(8u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
													(v115, v116) = (v149, v150);
													break 'b26;
												} else {
													(v115, v116) = (v149, v150);
													break 'b26;
												}
											} else {
												(v115, v116) = (v149, v150);
												break 'b26;
											}
										} else {
											(v115, v116) = (v49, v50);
											break 'b26;
										}
									} else {
										(v115, v116) = (v49, v50);
										break 'b26;
									}
								}
								v117 = bic_r(v83, v115);
								(v47, v48, v49, v50) = (v117, v82, v115, v116);
								continue 'l5;
							} else {
								break 'b10;
							}
						} else {
							break 'b10;
						}
					}
					'b17: {
						v53 = bic_r(v43, v49);
						v54 = any(&v53);
						if v54 {
							(v182, v183, v184) = (v53, v49, v50);
							'l16: loop {
								'b29: {
									v185 = any(&v182);
									if v185 {
										v190 = add64(a0, splat64(320u64 as u64));
										v191 = lda_u32(v190, v182);
										v192 = cne_r(v191, splat(3u32 as u32));
										v193 = v192;
										v194 = and_r(v182, v193);
										v195 = add64(a0, splat64(328u64 as u64));
										v196 = lda_u32(v195, v194);
										v197 = add64(a0, splat64(332u64 as u64));
										v198 = lda_u32(v197, v194);
										v201 = and_r(v192, clt_r(v196, v198));
										v202 = and_r(v182, v201);
										v203 = any(&v202);
										if v203 {
											'b37: {
												v206 = lda_u32(v190, v202);
												v208 = ceq_r(v206, splat(1u32 as u32));
												v209 = and_r(v202, v208);
												v210 = bic_r(v202, v208);
												v211 = any(&v209);
												if v211 {
													v215 = lda_u64(add64(a0, splat64(184u64 as u64)), v209);
													v217 = lda_u32(add64(a0, splat64(324u64 as u64)), v209);
													v218 = lda_u32(v195, v209);
													v219 = i2ebc8dd64660c3f8(cx, fp.wrapping_add(1536), v209, v215, 0u32, v217, v218);
													v222 = v219;
													break 'b37;
												} else {
													v222 = splat(v21 as u32);
													break 'b37;
												}
											}
											'b51: {
												v223 = any(&v210);
												if v223 {
													'b56: {
														v225 = lda_u32(v190, v210);
														v227 = ceq_r(v225, splat(4u32 as u32));
														v228 = and_r(v210, v227);
														v229 = bic_r(v210, v227);
														v230 = any(&v228);
														if v230 {
															v253 = lda_u32(v195, v228);
															v255 = lda_u64(add64(a0, splat64(184u64 as u64)), v228);
															v257 = lda_u32(add64(a0, splat64(340u64 as u64)), v228);
															v262 = lda_u32(add64(v255, cat_w(add_r(v257, mul_r(splat(4u32 as u32), v253)), R([vdupq_n_u32(0); 2]))), v228);
															v265 = v262;
															break 'b56;
														} else {
															v265 = splat(v21 as u32);
															break 'b56;
														}
													}
													'b70: {
														v266 = any(&v229);
														if v266 {
															'b72: {
																v268 = lda_u32(v190, v229);
																v270 = ceq_r(v268, splat(5u32 as u32));
																v271 = and_r(v229, v270);
																v272 = bic_r(v229, v270);
																v273 = any(&v271);
																if v273 {
																	v279 = add64(a0, splat64(184u64 as u64));
																	v281 = lda_u32(add64(v279, splat64(44u64 as u64)), v271);
																	v283 = lda_u64(add64(v279, splat64(32u64 as u64)), v271);
																	v285 = lda_u32(add64(a0, splat64(340u64 as u64)), v271);
																	v287 = add64(v283, cat_w(v285, R([vdupq_n_u32(0); 2])));
																	v288 = lda_u32(v195, v271);
																	v289 = i9d668b5e514190a5(cx, fp.wrapping_add(1536), v271, v287, v288);
																	v291 = add_r(v281, (lo::<2, 4>(v289)));
																	v294 = v291;
																	break 'b72;
																} else {
																	v294 = splat(v21 as u32);
																	break 'b72;
																}
															}
															v295 = lda_u32(v195, v272);
															v297 = bsl_r(v229, bsl_r(v272, v295, v294), v265);
															v276 = v297;
															break 'b70;
														} else {
															v276 = v265;
															break 'b70;
														}
													}
													v277 = bsl_r(v210, v276, v222);
													v233 = v277;
													break 'b51;
												} else {
													v233 = v222;
													break 'b51;
												}
											}
											'b67: {
												v234 = lda_u32(v195, v202);
												sta_u32(v195, v202, add_r(v234, splat(1u32 as u32)));
												v237 = add64(a0, splat64(184u64 as u64));
												v239 = lda_u32(add64(v237, splat64(44u64 as u64)), v202);
												v240 = clt_r(v233, v239);
												v241 = v240;
												v242 = bic_r(v202, v241);
												v244 = lda_u32(add64(v237, splat64(48u64 as u64)), v242);
												v247 = orr_r(v240, cge_r(v233, v244));
												v248 = and_r(v202, v247);
												v249 = bic_r(v202, v248);
												v250 = bic_r(v249, v183);
												v251 = any(&v250);
												if v251 {
													'b71: {
														v299 = lda_u32(v190, v250);
														v300 = ceq_r(v299, splat(0u32 as u32));
														v301 = v300;
														v302 = and_r(v250, v301);
														v303 = any(&v302);
														if v303 {
															v311 = lda_u32(add64(a0, splat64(336u64 as u64)), v302);
															v312 = iee65db1a46ac68c0(cx, fp.wrapping_add(1536), v302, a0, v237, v233, v311);
															v314 = bsl_r(v302, cne_r(v312, splat((0i64 as i32) as u32)), v300);
															v317 = v314;
															break 'b71;
														} else {
															v317 = v300;
															break 'b71;
														}
													}
													'b75: {
														v318 = v317;
														v319 = and_r(v250, v318);
														v320 = any(&v319);
														if v320 {
															v322 = lda_u32(v197, v319);
															sta_u32(v195, v319, v322);
															v324 = orr_r(v248, v319);
															v327 = v324;
															break 'b75;
														} else {
															v327 = v248;
															break 'b75;
														}
													}
													v328 = bic_r(v250, v327);
													v329 = bic_r(v328, v183);
													v330 = any(&v329);
													if v330 {
														'b80: {
															v333 = lda_u32(add64(a0, splat64(304u64 as u64)), v329);
															v334 = iee65db1a46ac68c0(cx, fp.wrapping_add(1536), v329, a0, v237, v233, v333);
															v335 = cne_r(v334, splat((0i64 as i32) as u32));
															v336 = v335;
															v337 = bic_r(v329, v336);
															v338 = any(&v337);
															if v338 {
																v341 = i8ec27f27bd7f8923(cx, fp.wrapping_add(1536), v337, a0, v237, v233);
																v342 = bsl_r(v337, v341, v335);
																v345 = v342;
																break 'b80;
															} else {
																v345 = v335;
																break 'b80;
															}
														}
														'b85: {
															v346 = v345;
															v347 = and_r(v329, v346);
															v348 = any(&v347);
															if v348 {
																'b86: {
																	v351 = lda_u64(add64(v237, splat64(72u64 as u64)), v347);
																	v353 = ne64(v351, splat64(0u64 as u64));
																	v354 = and_r(v347, v353);
																	v355 = any(&v354);
																	if v355 {
																		{ let mut b = bits(&v354); if b != 0 { let a = l64(add64(v351, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																		break 'b86;
																	} else {
																		break 'b86;
																	}
																}
																v367 = orr_r(v327, v347);
																v358 = v367;
																break 'b85;
															} else {
																v358 = v327;
																break 'b85;
															}
														}
														v359 = bic_r(v329, v358);
														v360 = bic_r(v359, v183);
														v361 = any(&v360);
														if v361 {
															'b93: {
																v370 = lda_u32(add64(a0, splat64(308u64 as u64)), v360);
																v372 = lda_u32(add64(a0, splat64(312u64 as u64)), v360);
																v373 = i40ad03bfd7bf2886(cx, fp.wrapping_add(1536), v360, a0, v370, v372, v237, v233);
																v374 = v373;
																v375 = and_r(v360, v374);
																v376 = any(&v375);
																if v376 {
																	'b94: {
																		v380 = lda_u64(add64(v237, splat64(72u64 as u64)), v375);
																		v382 = ne64(v380, splat64(0u64 as u64));
																		v383 = and_r(v375, v382);
																		v384 = any(&v383);
																		if v384 {
																			{ let mut b = bits(&v383); if b != 0 { let a = l64(add64(v380, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																			break 'b94;
																		} else {
																			break 'b94;
																		}
																	}
																	v397 = bsl_r(v375, v233, v184);
																	v398 = orr_r(v183, v375);
																	(v387, v388) = (v398, v397);
																	break 'b93;
																} else {
																	(v387, v388) = (v183, v184);
																	break 'b93;
																}
															}
															v389 = bic_r(v360, v358);
															v390 = bic_r(v389, v387);
															v391 = any(&v390);
															if v391 {
																v401 = lda_u64(add64(v237, splat64(72u64 as u64)), v390);
																v403 = ne64(v401, splat64(0u64 as u64));
																v404 = and_r(v390, v403);
																v405 = any(&v404);
																if v405 {
																	{ let mut b = bits(&v404); if b != 0 { let a = l64(add64(v401, splat64(8u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																	(v306, v307) = (v387, v388);
																	break 'b67;
																} else {
																	(v306, v307) = (v387, v388);
																	break 'b67;
																}
															} else {
																(v306, v307) = (v387, v388);
																break 'b67;
															}
														} else {
															(v306, v307) = (v183, v184);
															break 'b67;
														}
													} else {
														(v306, v307) = (v183, v184);
														break 'b67;
													}
												} else {
													(v306, v307) = (v183, v184);
													break 'b67;
												}
											}
											v308 = bic_r(v202, v306);
											(v182, v183, v184) = (v308, v306, v307);
											continue 'l16;
										} else {
											break 'b29;
										}
									} else {
										break 'b29;
									}
								}
								v187 = bic_r(v53, v183);
								v188 = any(&v187);
								if v188 {
									v412 = add64(a0, splat64(316u64 as u64));
									v413 = lda_u32(v412, v187);
									v415 = ceq_r(v413, splat(4294967295u32 as u32));
									v416 = and_r(v187, v415);
									v417 = bsl_r(v416, splat(4294967295u32 as u32), v184);
									v418 = orr_r(v183, v416);
									v419 = bic_r(v187, v418);
									v420 = any(&v419);
									if v420 {
										'b52: {
											v423 = add64(a0, splat64(344u64 as u64));
											v424 = lda_u32(v423, v419);
											v426 = ceq_r(v424, splat(0u32 as u32));
											v427 = and_r(v419, v426);
											v428 = any(&v427);
											if v428 {
												sta_u32(v412, v427, splat(4294967295u32 as u32));
												v432 = bsl_r(v427, splat(4294967295u32 as u32), v417);
												v433 = orr_r(v418, v427);
												(v436, v437) = (v433, v432);
												break 'b52;
											} else {
												(v436, v437) = (v418, v417);
												break 'b52;
											}
										}
										v438 = bic_r(v419, v436);
										v439 = any(&v438);
										if v439 {
											v441 = lda_u32(v423, v438);
											sta_u32(v423, v438, sub_r(v441, splat(1u32 as u32)));
											v444 = lda_u32(v412, v438);
											i68759cd4a725e0ce(cx, fp.wrapping_add(1536), v438, a0, v444);
											(v177, v178) = (v436, v437);
											break 'b17;
										} else {
											(v177, v178) = (v436, v437);
											break 'b17;
										}
									} else {
										(v177, v178) = (v418, v417);
										break 'b17;
									}
								} else {
									(v177, v178) = (v183, v184);
									break 'b17;
								}
							}
						} else {
							(v177, v178) = (v49, v50);
							break 'b17;
						}
					}
					v179 = bic_r(v43, v177);
					v180 = any(&v179);
					if v180 {
						(v43, v44, v45) = (v179, v177, v178);
						continue 'l3;
					} else {
						v41 = v178;
						break 'b4;
					}
				}
			}
		} else {
			v39 = ifb20a6c74ba8adc0(cx, fp.wrapping_add(0), v2, v32);
			v41 = v39;
			break 'b4;
		}
	}
	return v41;
}


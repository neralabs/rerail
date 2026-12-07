//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `layer_get`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i48914bcf376cec16(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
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
						v63 = i7dee85b540141b25(cx, fp.wrapping_add(5120), v58, v62, 0u32, a1, a2, 0u64);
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
							v87 = ib11019ea5abd2701(cx, fp.wrapping_add(3584), v78, v83, sub_r(a1, v85), a2);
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
							v97 = i358ceca082217fc2(cx, fp.wrapping_add(3584), v79, v93, sub_r(a1, v95), a2);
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
			v29 = id812e67c32f799b9(cx, fp.wrapping_add(0), v2, v16, a1, a2);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

/// `clif_tape_number`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i48950ff6e3a916df(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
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
		v11 = (l64(a0)[first(&v0) & 15] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0) & 15] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0) & 15] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v31 = lda_u32_o(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
				v33 = ceq_r(v31, splat(17u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = i9d70dfd1185fcd3a(cx, fp.wrapping_add(1536), v34, a0, a1, a2, a3);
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
				v49 = i92da2fb47c6e7118(cx, fp.wrapping_add(1536), v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = i4f98dd4e228bd909(cx, fp.wrapping_add(0), v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `text_unicode`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i48b3b71b4da8f568(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64) -> u32 {
	let mut v1: R<1>;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u32;
	let mut v29: u8;
	let mut v34: u32;
	let mut v35: bool;
	let mut v24: u32;
	let mut v53: u8;
	let mut v55: bool;
	let mut v58: bool;
	let mut v84: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v40: u32;
	let mut v41: u32;
	let mut v45: u32;
	let mut v48: u32;
	let mut v46: bool;
	let mut v62: u32;
	let mut v79: u32;
	let mut v92: u32;
	let mut v115: bool;
	let mut v65: bool;
	let mut v98: u8;
	let mut v137: bool;
	let mut v135: bool;
	let mut v70: u8;
	let mut v72: bool;
	let mut v75: bool;
	let mut v105: u8;
	let mut v139: bool;
	let mut v110: u32;
	let mut v111: u32;
	let mut v120: u32;
	let mut v118: u32;
	let mut v129: u32;
	let mut v131: u32;
	'b11: {
		'b12: {
			'b5: {
				v1 = k;
				v19 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v20 = (((a0 as u64)) as *const u64).read_unaligned();
				v21 = (((a1 as u64)) as *const u32).read_unaligned();
				if ((v21 < v19)) {
					v29 = (((v20.wrapping_add(((v21 as u64))) as u64)) as *const u8).read_unaligned();
					if ((((v29 as i32)) == (123i64 as i32))) {
						'b10: {
							v34 = v21.wrapping_add(1u32);
							v35 = (v34 < v19);
							if v35 {
								v53 = (((v20.wrapping_add(((v34 as u64))) as u64)) as *const u8).read_unaligned();
								v55 = (((v53 as i32)) != (125i64 as i32));
								v58 = v55;
								break 'b10;
							} else {
								v58 = v35;
								break 'b10;
							}
						}
						'b18: {
							if v58 {
								v45 = v34;
								'l17: loop {
									v46 = any(&v1);
									if v46 {
										v62 = v45.wrapping_add(1u32);
										if v46 {
											'b41: {
												v65 = (v62 < v19);
												if v65 {
													v70 = (((v20.wrapping_add(((v62 as u64))) as u64)) as *const u8).read_unaligned();
													v72 = (((v70 as i32)) != (125i64 as i32));
													v75 = v72;
													break 'b41;
												} else {
													v75 = v65;
													break 'b41;
												}
											}
											if v75 {
												v45 = v62;
												continue 'l17;
											} else {
												v48 = v62;
												break 'b18;
											}
										} else {
											v48 = v62;
											break 'b18;
										}
									} else {
										v48 = v45;
										break 'b18;
									}
								}
							} else {
								v48 = v34;
								break 'b18;
							}
						}
						if ((v48 < v19)) {
							v79 = v48.wrapping_add(1u32);
							(v38, v39, v40) = (v34, v48, v79);
							break 'b12;
						} else {
							(v38, v39, v40) = (v34, v48, v48);
							break 'b12;
						}
					} else {
						break 'b5;
					}
				} else {
					break 'b5;
				}
			}
			v24 = i5d47fe6e1d662898(cx, fp.wrapping_add(3584), v1, v20, v21, v19, 4u32);
			if ((v24 == 4294967295u32)) {
				v84 = 4294967295u32;
				break 'b11;
			} else {
				(v38, v39, v40) = (v21, v24, v24);
				break 'b12;
			}
		}
		v41 = i7e9d976bd16369dd(cx, fp.wrapping_add(3584), v1, v20, v38, v39);
		(((a1 as u64)) as *mut u32).write_unaligned(v40);
		if ((v41 == 4294967295u32)) {
			v84 = 4294967295u32;
			break 'b11;
		} else {
			'b27: {
				if ((v41 >= 55296u32)) {
					if ((v41 < 56320u32)) {
						v92 = v40.wrapping_add(1u32);
						if ((v92 < v19)) {
							v98 = (((v20.wrapping_add(((v40 as u64))) as u64)) as *const u8).read_unaligned();
							if ((((v98 as i32)) == (92i64 as i32))) {
								v105 = (((v20.wrapping_add(((v92 as u64))) as u64)) as *const u8).read_unaligned();
								if ((((v105 as i32)) == (117i64 as i32))) {
									'b50: {
										v110 = v40.wrapping_add(2u32);
										v111 = i5d47fe6e1d662898(cx, fp.wrapping_add(3584), v1, v20, v110, v19, 4u32);
										if ((v111 == 4294967295u32)) {
											v120 = 4294967295u32;
											break 'b50;
										} else {
											v118 = i7e9d976bd16369dd(cx, fp.wrapping_add(3584), v1, v20, v110, v111);
											v120 = v118;
											break 'b50;
										}
									}
									if ((v120 >= 56320u32)) {
										if ((v120 < 57344u32)) {
											(((a1 as u64)) as *mut u32).write_unaligned(v111);
											v129 = 65536u32.wrapping_add(v41.wrapping_sub(55296u32).wrapping_shl(10u32 as u32));
											v131 = v129.wrapping_add(v120.wrapping_sub(56320u32));
											v84 = v131;
											break 'b11;
										} else {
											break 'b27;
										}
									} else {
										break 'b27;
									}
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						} else {
							break 'b27;
						}
					} else {
						break 'b27;
					}
				} else {
					break 'b27;
				}
			}
			'b38: {
				v115 = (v41 < 55296u32);
				if v115 {
					v137 = v115;
					break 'b38;
				} else {
					v135 = (v41 >= 57344u32);
					if v135 {
						v139 = (v41 <= 1114111u32);
						v137 = v139;
						break 'b38;
					} else {
						v137 = v135;
						break 'b38;
					}
				}
			}
			if v137 {
				v84 = v41;
				break 'b11;
			} else {
				v84 = 4294967295u32;
				break 'b11;
			}
		}
	}
	return v84;
}

/// `ch_next_step`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i48c3ad397dd6b586(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: i64, a2: i64, a3: bool, a4: i64, a5: i64) -> R<1> {
	let mut v2: R<1>;
	let mut v14: u32;
	let mut v40: R<1>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v38: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v100: R<1>;
	'b3: {
		v2 = k;
		v14 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v14 == 4294967295u32)) {
			v40 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v18 = fla((fp as u64).wrapping_add(8960), 376);
			v19 = (fp as u64).wrapping_add(41216);
			v20 = (fp as u64).wrapping_add(53248);
			i81813b3c17175077(cx, fp.wrapping_add(77824), v2, a0, v14);
			v22 = (fp as u64).wrapping_add(95744);
			core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 376);
			core::ptr::copy((v20 as u64) as *const u8, (v19 as u64) as *mut u8, 376);
			v25 = (fp as u64).wrapping_add(41520);
			(((v25 as u64)) as *mut u32).write_unaligned(2u32);
			v27 = (fp as u64).wrapping_add(41496);
			(((v27 as u64)) as *mut u64).write_unaligned(16u64);
			v29 = (fp as u64).wrapping_add(41480);
			(((v29 as u64)) as *mut i64).write_unaligned(a1);
			v31 = (fp as u64).wrapping_add(41488);
			(((v31 as u64)) as *mut i64).write_unaligned(a2);
			v33 = (fp as u64).wrapping_add(65536);
			core::ptr::copy((v19 as u64) as *const u8, (v33 as u64) as *mut u8, 376);
			v35 = (fp as u64).wrapping_add(20992);
			core::ptr::copy((v33 as u64) as *const u8, (v35 as u64) as *mut u8, 376);
			cpy(at((fp as u64).wrapping_add(8960), iota(0), 376), [(v35 as u64); 16], &v2, 376);
			v38 = i60afb53d0346c994(cx, fp.wrapping_add(34304), v2, v18);
			(v42, v43, v44, v45, v46) = (v2, v38, splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			'l4: loop {
				v47 = any(&v42);
				if v47 {
					v50 = cne_r(v43, splat(4294967295u32 as u32));
					v51 = and_r(v42, v50);
					v52 = any(&v51);
					if v52 {
						'b11: {
							v55 = ib970d53ed4c37558(cx, fp.wrapping_add(34304), v51, a0, splat(v14 as u32), v43, splat(2u32 as u32));
							v56 = ib970d53ed4c37558(cx, fp.wrapping_add(34304), v51, a0, splat(v14 as u32), v43, splat(3u32 as u32));
							v57 = (!a3);
							if v57 {
								v60 = lt64s(splat64(a4 as u64), v55);
								v61 = eq64(splat64(a4 as u64), v55);
								v66 = bsl_r(v51, ceq_r(orr_r(v60, and_r(v61, lt64s(splat64(a5 as u64), v56))), R([vdupq_n_u32(0); 1])), splat(if v57 { u32::MAX } else { 0 }));
								v69 = v66;
								break 'b11;
							} else {
								v69 = splat(if v57 { u32::MAX } else { 0 });
								break 'b11;
							}
						}
						'b16: {
							v70 = v69;
							v71 = and_r(v51, v70);
							v72 = bic_r(v51, v71);
							v73 = any(&v72);
							if v73 {
								'b17: {
									v75 = ceq_r(v44, splat(4294967295u32 as u32));
									v76 = v75;
									v77 = bic_r(v72, v76);
									v78 = any(&v77);
									if v78 {
										v85 = lt64s(v55, v45);
										v86 = eq64(v55, v45);
										v90 = bsl_r(v77, orr_r(v85, and_r(v86, lt64s(v56, v46))), v75);
										v93 = v90;
										break 'b17;
									} else {
										v93 = v75;
										break 'b17;
									}
								}
								v94 = v93;
								v95 = and_r(v72, v94);
								v96 = bsl_r(v95, v43, v44);
								v97 = bsl_w(v95, v55, v45);
								v98 = bsl_w(v95, v56, v46);
								(v81, v82, v83) = (v96, v97, v98);
								break 'b16;
							} else {
								(v81, v82, v83) = (v44, v45, v46);
								break 'b16;
							}
						}
						if v52 {
							v100 = i60afb53d0346c994(cx, fp.wrapping_add(34304), v51, v18);
							(v42, v43, v44, v45, v46) = (v51, v100, v81, v82, v83);
							continue 'l4;
						} else {
							v40 = v81;
							break 'b3;
						}
					} else {
						v40 = v44;
						break 'b3;
					}
				} else {
					v40 = v44;
					break 'b3;
				}
			}
		}
	}
	return v40;
}

/// `house_hash_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i48df6d360b9d4efc(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<1>;
	let mut v8: u32;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u32;
	let mut v16: u32;
	let mut v21: u32;
	'b3: {
		v3 = k;
		v8 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v9 = icf4e1a1928d3c175(cx, fp.wrapping_add(14848), v3, a0, v8);
		v10 = (((a2 as u64)) as *const u64).read_unaligned();
		v12 = v9.wrapping_add(((v10 as u64)));
		v14 = (((v12.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
		v16 = (((v12.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		if ((v14 < v16)) {
			v21 = v14;
			break 'b3;
		} else {
			v21 = v16;
			break 'b3;
		}
	}
	return v21;
}

/// `sk_few_add`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i495b9d830f5acc4e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: i64) -> R<1> {
	let mut v5: R<1>;
	let mut v10: R<1>;
	let mut v15: bool;
	let mut v17: u64;
	let mut v18: u64;
	let mut v21: R<1>;
	let mut v22: u32;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v25: u64;
	let mut v28: u64;
	let mut v30: i64;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v43: u64;
	let mut v44: i64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v66: u64;
	let mut v70: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v72: R<1>;
	let mut v56: u32;
	let mut v75: u64;
	let mut v76: u64;
	let mut v82: u64;
	let mut v88: u64;
	let mut v91: R<1>;
	let mut v59: u64;
	let mut v60: u64;
	'b4: {
		v5 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v15 = false;
		v17 = a0.wrapping_add(16u64);
		v18 = (((v17 as u64)) as *const u64).read_unaligned();
		if ((0u64 < v18)) {
			(v21, v22, v23, v24) = (v5, 0u32, splat(if v15 { u32::MAX } else { 0 }), v10);
			'l3: loop {
				'b9: {
					v25 = a0.wrapping_add(1360u64);
					v28 = v25.wrapping_add((((v22 as u64)).wrapping_mul(16u64)));
					v30 = (((base_on(&v21, (v28.wrapping_add(0u64) as u64)) as u64)) as *const i64).read_unaligned();
					v32 = eq64(splat64(v30 as u64), a1);
					v33 = and_r(v21, v32);
					v34 = any(&v33);
					if v34 {
						v43 = v28.wrapping_add(8u64);
						v44 = (((v43 as u64)) as *const i64).read_unaligned();
						(((v43 as u64)) as *mut i64).write_unaligned(v44.wrapping_add(a2));
						v47 = bsl_r(v33, splat(if true { u32::MAX } else { 0 }), v23);
						v48 = orr_r(v24, v33);
						(v51, v52) = (v48, v47);
						break 'b9;
					} else {
						(v51, v52) = (v24, v23);
						break 'b9;
					}
				}
				v53 = bic_r(v21, v51);
				v54 = any(&v53);
				if v54 {
					v56 = v22.wrapping_add(1u32);
					if v54 {
						v59 = (v56 as u64);
						v60 = (((v17 as u64)) as *const u64).read_unaligned();
						if ((v59 < v60)) {
							(v21, v22, v23, v24) = (v53, v56, v52, v51);
							continue 'l3;
						} else {
							(v36, v37) = (v51, v52);
							break 'b4;
						}
					} else {
						(v36, v37) = (v51, v52);
						break 'b4;
					}
				} else {
					(v36, v37) = (v51, v52);
					break 'b4;
				}
			}
		} else {
			(v36, v37) = (v10, splat(if v15 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	'b12: {
		v38 = bic_r(v5, v36);
		v39 = any(&v38);
		if v39 {
			v66 = (((v17 as u64)) as *const u64).read_unaligned();
			if ((v66 == 64u64)) {
				v72 = bsl_r(v38, splat(if false { u32::MAX } else { 0 }), v37);
				v70 = v72;
				break 'b12;
			} else {
				if v39 {
					v75 = a0.wrapping_add(1360u64);
					v76 = (((v17 as u64)) as *const u64).read_unaligned();
					(((v75.wrapping_add((((v76 as u64)).wrapping_mul(16u64))).wrapping_add(0u64) as u64)) as *mut i64).write_unaligned((l64(a1)[last(&v38)] as i64));
					v82 = (((v17 as u64)) as *const u64).read_unaligned();
					(((v75.wrapping_add((((v82 as u64)).wrapping_mul(16u64))).wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(a2);
					v88 = (((v17 as u64)) as *const u64).read_unaligned();
					(((v17 as u64)) as *mut u64).write_unaligned(v88.wrapping_add(1u64));
					v91 = bsl_r(v38, splat(if true { u32::MAX } else { 0 }), v37);
					v70 = v91;
					break 'b12;
				} else {
					v70 = v37;
					break 'b12;
				}
			}
		} else {
			v70 = v37;
			break 'b12;
		}
	}
	return v70;
}

/// `consolidate_pscan_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4964407a8f2dd28d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v36: u32;
	'b3: {
		v2 = k;
		v10 = (fp as u64).wrapping_add(14336);
		i26449ffee4a15f8c(cx, fp.wrapping_add(26112), v2, a0, a1, a2, true);
		v12 = (fp as u64).wrapping_add(46080);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 216);
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = (fp as u64).wrapping_add(21248);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = icf4e1a1928d3c175(cx, fp.wrapping_add(26112), v2, a0, v18);
		v20 = (fp as u64).wrapping_add(23296);
		ib6f89b729b1e0310(cx, fp.wrapping_add(26112), v2, v19, v15);
		v22 = (fp as u64).wrapping_add(29184);
		core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		core::ptr::copy((v20 as u64) as *const u8, (v16 as u64) as *mut u8, 64);
		v25 = (((v17 as u64)) as *const u32).read_unaligned();
		v26 = icf4e1a1928d3c175(cx, fp.wrapping_add(26112), v2, a0, v25);
		v27 = (fp as u64).wrapping_add(26112);
		core::ptr::copy((v16 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
		v29 = (((v27 as u64)) as *const u64).read_unaligned();
		v31 = (((v29.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v31 != 0u32)) {
			v36 = 0u32;
			break 'b3;
		} else {
			v36 = 1u32;
			break 'b3;
		}
	}
	return v36;
}

/// `clif_f16_checkpoint`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4983ff823be52e26(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u64 {
	let mut v3: R<1>;
	let mut v13: u32;
	let mut v15: u32;
	let mut v20: u64;
	let mut v23: u64;
	let mut v30: u64;
	let mut v28: u64;
	'b3: {
		v3 = k;
		v13 = ie18e8bd154b0b15b(cx, fp.wrapping_add(2048), v3, a0, a1, a2, 3u32);
		v15 = id1f6c4404291d42d(cx, fp.wrapping_add(2048), v3, a0, a1, a2, 4u32, a3.wrapping_shr(7u32 as u32));
		v20 = i6f4b73abca4242f9(cx, fp.wrapping_add(4096), v3, a0, v15, (((a3 & 1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32))).wrapping_mul(v13)), 8u32);
		if ((v13 >= 8u32)) {
			v23 = (!0u64);
			v30 = v23;
			break 'b3;
		} else {
			v28 = 1u64.wrapping_shl(((v13.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v30 = v28;
			break 'b3;
		}
	}
	return ((v20 & v30));
}

/// `ord_place_pass`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i49a207907eb8de84(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: R<1>) {
	let mut v0: R<1>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: u32;
	let mut v20: u32;
	let mut v25: u32;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	'b3: {
		v0 = k;
		v13 = a1.wrapping_add(((a2.wrapping_add(4u32) as u64)));
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v14 != 0u32)) {
			v19 = a5;
			break 'b3;
		} else {
			v19 = a4;
			break 'b3;
		}
	}
	'b6: {
		v20 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v20 != 0u32)) {
			v25 = a4;
			break 'b6;
		} else {
			v25 = a5;
			break 'b6;
		}
	}
	v28 = (((a1.wrapping_add(((a2 as u64))) as u64)) as *const u32).read_unaligned();
	v29 = id6143775a9e3651a(cx, fp.wrapping_add(6144), v0, a0, a3, v19, a6, v28, a7);
	v31 = add_r(splat(v25 as u32), mul_r(splat(4u32 as u32), v29));
	v33 = add64(splat64(a3 as u64), cat_w(v31, R([vdupq_n_u32(0); 1])));
	v35 = add_r(splat(v19 as u32), mul_r(splat(4u32 as u32), a7));
	v38 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v0, v35), 1);
	stg_u32_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v31, 1, v0, v38);
	return ;
}

/// `ch_list_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i49b4bf08fceabf93(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v0: R<1>;
	let mut v17: u32;
	let mut v23: u32;
	let mut v41: u32;
	'b3: {
		v0 = k;
		v17 = (((a0.wrapping_add(((a1.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v17 == 0u32)) {
			v23 = 0u32;
			break 'b3;
		} else {
			if ((v17 == 2u32)) {
				v23 = 3u32;
				break 'b3;
			} else {
				if ((v17 == 3u32)) {
					v23 = 4u32;
					break 'b3;
				} else {
					if ((v17 == 4u32)) {
						v23 = 5u32;
						break 'b3;
					} else {
						if ((v17 == 5u32)) {
							v23 = 6u32;
							break 'b3;
						} else {
							if ((v17 == 6u32)) {
								v23 = 7u32;
								break 'b3;
							} else {
								v41 = (((a0.wrapping_add(((a1.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
								if ((v41 == 4294967295u32)) {
									v23 = 1u32;
									break 'b3;
								} else {
									v23 = 2u32;
									break 'b3;
								}
							}
						}
					}
				}
			}
		}
	}
	return v23;
}

/// `same_cols`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a0468f39141a928(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u64, a4: u32, a5: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v12: bool;
	let mut v15: R<1>;
	let mut v16: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v19: R<2>;
	let mut v20: i64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v31: R<1>;
	let mut v36: u32;
	'b4: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v12 = false;
		if ((0u32 < a5)) {
			(v15, v16, v17, v18) = (v2, 0u32, splat(if v12 { u32::MAX } else { 0 }), v10);
			'l3: loop {
				v19 = i13b7b439943db71b(cx, fp.wrapping_add(7680), v15, a0, a1, a2, v16);
				v20 = ib5053ce2072de78e(cx, fp.wrapping_add(7680), v15, a3, a4, v16);
				v22 = ne64(v19, splat64(v20 as u64));
				v23 = and_r(v15, v22);
				v24 = bsl_r(v23, splat(if false { u32::MAX } else { 0 }), v17);
				v25 = orr_r(v18, v23);
				v26 = bic_r(v15, v25);
				v27 = any(&v26);
				if v27 {
					v36 = v16.wrapping_add(1u32);
					if v27 {
						if ((v36 < a5)) {
							(v15, v16, v17, v18) = (v26, v36, v24, v25);
							continue 'l3;
						} else {
							(v29, v30) = (v25, v24);
							break 'b4;
						}
					} else {
						(v29, v30) = (v25, v24);
						break 'b4;
					}
				} else {
					(v29, v30) = (v25, v24);
					break 'b4;
				}
			}
		} else {
			(v29, v30) = (v10, splat(if v12 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v31 = bic_r(v2, v29);
	return bsl_r(v31, splat(if true { u32::MAX } else { 0 }), v30);
}

/// `house_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a727079bdd3fda8(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v58: u64;
	let mut v60: u64;
	let mut v73: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v114: R<1>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<1>;
	let mut v127: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v136: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(13312);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = i5cbde5dde234a015(cx, fp.wrapping_add(27136), v52, v58);
				if ((v60 != 0u64)) {
					(((v60.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v73 = 0u32;
					'l13: loop {
						'b18: {
							v79 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v112 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v52, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 1])), splat(if v87 { u32::MAX } else { 0 }));
								v101 = v114;
								break 'b18;
							} else {
								v101 = splat(if v87 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v102 = v101;
							v103 = and_r(v52, v102);
							v104 = any(&v103);
							if v104 {
								v119 = v80.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v120 = (((v119 as u64)) as *const u32).read_unaligned();
								(((v119 as u64)) as *mut u32).write_unaligned(v120.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v125 = bic_r(v52, v102);
							if v104 {
								v127 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v127 as u64) as *mut u8, 176);
								v131 = 1u32;
								break 'b25;
							} else {
								v131 = v39;
								break 'b25;
							}
						}
						v133 = (words1(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v52, v80, v133);
						if v53 {
							v136 = v73.wrapping_add(1u32);
							if v53 {
								if ((v136 < v42)) {
									v73 = v136;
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `order_passes`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a803a9c0a11a241(cx: Cx) {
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
	i3f525414b7f1dd89(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `clif_f16_parent_step`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a8d2b37acd1b5f3(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v32: R<2>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v63: R<2>;
	'b5: {
		v4 = k;
		v13 = ceq_r(a3, splat(0u32 as u32));
		v14 = and_r(v4, v13);
		v15 = (4294967295u32 as u64);
		v16 = bic_r(v4, v14);
		v17 = any(&v16);
		if v17 {
			v19 = sub_r(a3, splat(1u32 as u32));
			v20 = i569a7bd6448ccb4e(cx, fp.wrapping_add(4096), v16, a0, a1, a2, 0u32, v19);
			v23 = eq64(and_r(v20, splat64(1u64 as u64)), splat64(0u64 as u64));
			v24 = and_r(v16, v23);
			v26 = bsl_w(v24, cat_w(v19, R([vdupq_n_u32(0); 1])), splat64(v15 as u64));
			v27 = orr_r(v14, v24);
			v28 = bic_r(v16, v27);
			v29 = any(&v28);
			if v29 {
				v35 = lo::<1, 2>(shr64(v20, (2u64 as u32) % 64));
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
					v51 = cat_w(v46, R([vdupq_n_u32(0); 1]));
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

/// `wv_known_mask`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ade4f615a3f7d28(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v0: R<1>;
	let mut v11: u64;
	let mut v12: u32;
	let mut v15: u32;
	let mut v16: u32;
	let mut v26: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v33: bool;
	let mut v31: bool;
	let mut v38: bool;
	let mut v36: bool;
	let mut v41: u32;
	let mut v44: u32;
	let mut v45: bool;
	let mut v47: u32;
	let mut v50: u32;
	'b4: {
		v0 = k;
		v11 = a0.wrapping_add(((a1.wrapping_add(8u32) as u64)));
		v12 = (((v11 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v12)) {
			(v15, v16) = (0u32, 0u32);
			'l3: loop {
				'b7: {
					v23 = (((a0.wrapping_add(((a1.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v15)))) as u64))) as u64)) as *const u32).read_unaligned();
					v24 = (v23 == 2u32);
					if v24 {
						v33 = v24;
						break 'b7;
					} else {
						v31 = (v23 == 4u32);
						v33 = v31;
						break 'b7;
					}
				}
				'b10: {
					if v33 {
						v38 = v33;
						break 'b10;
					} else {
						v36 = (v23 == 5u32);
						v38 = v36;
						break 'b10;
					}
				}
				'b13: {
					if v38 {
						v41 = (v16 | 1u32.wrapping_shl(v15 as u32));
						v44 = v41;
						break 'b13;
					} else {
						v44 = v16;
						break 'b13;
					}
				}
				v45 = any(&v0);
				if v45 {
					v47 = v15.wrapping_add(1u32);
					if v45 {
						v50 = (((v11 as u64)) as *const u32).read_unaligned();
						if ((v47 < v50)) {
							(v15, v16) = (v47, v44);
							continue 'l3;
						} else {
							v26 = v44;
							break 'b4;
						}
					} else {
						v26 = v44;
						break 'b4;
					}
				} else {
					v26 = v44;
					break 'b4;
				}
			}
		} else {
			v26 = 0u32;
			break 'b4;
		}
	}
	return v26;
}

/// `chains_finish_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b0fbab9ede3af78(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v32: R<1>;
	let mut v92: u32;
	let mut v94: u32;
	let mut v95: u32;
	let mut v96: u64;
	let mut v97: u64;
	let mut v99: u64;
	let mut v102: u32;
	let mut v106: u32;
	let mut v110: u64;
	let mut v113: u64;
	let mut v119: u64;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u32;
	let mut v124: bool;
	let mut v131: bool;
	let mut v128: u32;
	let mut v129: bool;
	let mut v136: R<1>;
	let mut v141: u32;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v148: u64;
	let mut v150: u64;
	let mut v153: u32;
	let mut v155: u32;
	let mut v156: u64;
	let mut v157: u32;
	let mut v159: u32;
	let mut v160: u64;
	let mut v161: u32;
	let mut v164: u32;
	let mut v180: u64;
	let mut v181: u64;
	let mut v182: u32;
	let mut v183: u32;
	let mut v186: u32;
	let mut v187: u64;
	let mut v189: u64;
	let mut v166: u32;
	let mut v169: u32;
	let mut v173: u32;
	let mut v177: u32;
	let mut v214: R<1>;
	let mut v235: u32;
	let mut v206: u32;
	let mut v210: u32;
	let mut v211: bool;
	let mut v217: u64;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v237: u32;
	let mut v240: u64;
	let mut v241: u32;
	let mut v223: bool;
	let mut v224: R<1>;
	let mut v227: u32;
	let mut v253: u64;
	let mut v254: u32;
	let mut v259: u32;
	let mut v263: u32;
	let mut v264: u32;
	let mut v269: u32;
	let mut v273: u32;
	let mut v274: bool;
	let mut v290: u32;
	let mut v277: u32;
	let mut v292: u32;
	let mut v295: u64;
	let mut v296: u32;
	let mut v297: bool;
	let mut v282: u32;
	let mut v309: u32;
	let mut v311: R<1>;
	let mut v314: R<1>;
	let mut v377: u32;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v379: u32;
	let mut v382: u64;
	let mut v383: u32;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v319: bool;
	let mut v320: R<1>;
	let mut v323: R<1>;
	let mut v400: u32;
	let mut v418: R<1>;
	let mut v419: u32;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v453: R<1>;
	let mut v454: bool;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: bool;
	let mut v430: u32;
	let mut v433: u32;
	let mut v437: u32;
	let mut v441: u32;
	let mut v624: R<1>;
	let mut v626: R<1>;
	let mut v628: R<1>;
	let mut v630: R<1>;
	let mut v632: R<1>;
	let mut v634: R<1>;
	let mut v636: R<1>;
	let mut v330: u64;
	let mut v331: u32;
	let mut v410: u32;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v474: bool;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v336: u32;
	let mut v337: bool;
	let mut v470: R<1>;
	let mut v471: bool;
	let mut v476: bool;
	let mut v639: R<1>;
	let mut v640: u32;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v679: R<1>;
	let mut v680: bool;
	let mut v342: u32;
	let mut v344: R<1>;
	let mut v347: R<1>;
	let mut v615: u32;
	let mut v658: u32;
	let mut v661: u32;
	let mut v665: u32;
	let mut v669: u32;
	let mut v1051: u64;
	let mut v1052: R<1>;
	let mut v1079: u64;
	let mut v1084: u64;
	let mut v1090: R<1>;
	let mut v1091: R<1>;
	let mut v1092: bool;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: bool;
	let mut v479: R<1>;
	let mut v480: u32;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v707: R<1>;
	let mut v708: R<2>;
	let mut v709: R<1>;
	let mut v710: R<2>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v725: bool;
	let mut v352: bool;
	let mut v353: R<1>;
	let mut v356: R<1>;
	let mut v495: u32;
	let mut v496: u32;
	let mut v703: R<1>;
	let mut v704: bool;
	let mut v727: bool;
	let mut v1103: u64;
	let mut v1104: u32;
	let mut v1108: R<1>;
	let mut v1109: R<1>;
	let mut v1110: bool;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: bool;
	let mut v1043: u32;
	let mut v363: u64;
	let mut v364: u32;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v520: bool;
	let mut v730: R<1>;
	let mut v731: u32;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v743: R<1>;
	let mut v512: R<1>;
	let mut v513: bool;
	let mut v744: u32;
	let mut v749: u32;
	let mut v753: u32;
	let mut v754: u32;
	let mut v755: u32;
	let mut v369: u32;
	let mut v607: u32;
	let mut v526: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: bool;
	let mut v541: R<1>;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v768: R<1>;
	let mut v769: R<1>;
	let mut v770: R<1>;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v782: bool;
	let mut v571: u64;
	let mut v573: u32;
	let mut v574: u64;
	let mut v578: u32;
	let mut v579: u64;
	let mut v583: u32;
	let mut v584: bool;
	let mut v587: R<1>;
	let mut v546: R<1>;
	let mut v774: R<1>;
	let mut v775: bool;
	let mut v785: u64;
	let mut v787: u32;
	let mut v790: R<1>;
	let mut v791: u32;
	let mut v792: R<1>;
	let mut v604: R<1>;
	let mut v594: u64;
	let mut v598: u32;
	let mut v601: bool;
	let mut v602: R<1>;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v591: R<1>;
	let mut v551: R<1>;
	let mut v1035: u32;
	let mut v793: bool;
	let mut v605: R<1>;
	let mut v556: R<1>;
	let mut v821: bool;
	let mut v795: R<1>;
	let mut v561: R<1>;
	let mut v825: R<1>;
	let mut v828: R<1>;
	let mut v796: R<1>;
	let mut v801: R<1>;
	let mut v802: bool;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v807: R<1>;
	let mut v810: u64;
	let mut v811: u32;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v815: u32;
	let mut v816: R<1>;
	let mut v817: u32;
	let mut v819: R<1>;
	let mut v566: R<1>;
	let mut v569: R<1>;
	let mut v829: R<1>;
	let mut v830: R<1>;
	let mut v831: bool;
	let mut v856: R<1>;
	let mut v858: R<1>;
	let mut v865: R<1>;
	let mut v866: R<1>;
	let mut v867: R<1>;
	let mut v868: R<1>;
	let mut v869: R<1>;
	let mut v870: R<1>;
	let mut v871: R<1>;
	let mut v872: R<1>;
	let mut v873: R<1>;
	let mut v874: bool;
	let mut v877: R<1>;
	let mut v879: R<1>;
	let mut v884: bool;
	let mut v841: u32;
	let mut v848: R<1>;
	let mut v1001: R<1>;
	let mut v886: u64;
	let mut v888: u64;
	let mut v892: u32;
	let mut v893: u64;
	let mut v895: u32;
	let mut v896: bool;
	let mut v899: R<1>;
	let mut v845: R<1>;
	let mut v849: R<1>;
	let mut v850: bool;
	let mut v989: R<1>;
	let mut v990: u32;
	let mut v916: R<1>;
	let mut v906: u64;
	let mut v910: u32;
	let mut v913: bool;
	let mut v914: R<1>;
	let mut v900: R<1>;
	let mut v901: R<1>;
	let mut v902: R<1>;
	let mut v903: bool;
	let mut v852: u32;
	let mut v991: R<1>;
	let mut v994: R<1>;
	let mut v999: R<1>;
	let mut v917: R<1>;
	let mut v920: R<1>;
	let mut v922: R<1>;
	let mut v928: R<1>;
	let mut v1009: u32;
	let mut v929: bool;
	let mut v1017: R<1>;
	let mut v1019: R<2>;
	let mut v1020: R<1>;
	let mut v1030: bool;
	let mut v934: R<1>;
	let mut v936: R<1>;
	let mut v944: R<1>;
	let mut v946: R<1>;
	let mut v954: R<1>;
	let mut v956: R<1>;
	let mut v964: R<1>;
	let mut v966: R<1>;
	let mut v974: R<1>;
	let mut v976: R<1>;
	let mut v982: R<1>;
	let mut v984: R<1>;
	v32 = k;
	v92 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v94 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v95 = (((a3 as u64)) as *const u32).read_unaligned();
	v96 = (fp as u64).wrapping_add(7936);
	v97 = (fp as u64).wrapping_add(13568);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(49152), v32);
	v99 = (fp as u64).wrapping_add(66048);
	core::ptr::copy((v99 as u64) as *const u8, (v97 as u64) as *mut u8, 176);
	core::ptr::copy((v97 as u64) as *const u8, (v96 as u64) as *mut u8, 176);
	v102 = if762121b01fc084b(cx, fp.wrapping_add(49152), v32, a27);
	if ((v102 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v106 = id2ad57e00e046617(cx, fp.wrapping_add(49152), v32, v102);
			v110 = a1.wrapping_add((((v102.wrapping_mul(v92) as u64)).wrapping_mul(4u64)));
			v113 = a2.wrapping_add(((v102.wrapping_mul(v94) as u64)));
			v119 = ((v102.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v120 = a4.wrapping_add(v119);
			v121 = a5.wrapping_add(v119);
			v122 = v121.wrapping_add(360u64);
			v123 = (((v122 as u64)) as *const u32).read_unaligned();
			v124 = (v123 != 0u32);
			if v124 {
				v131 = v124;
				break 'b5;
			} else {
				v128 = (((v121.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v129 = (v128 != 0u32);
				v131 = v129;
				break 'b5;
			}
		}
		if v131 {
			return ;
		} else {
			v136 = add_r(splat(a27.wrapping_sub(v106).wrapping_mul(16u32) as u32), a28);
			v141 = (((v120.wrapping_add((((0u32.wrapping_add(v95) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v143 = cge_r(v136, splat(v141 as u32));
			v144 = and_r(v32, v143);
			v145 = bic_r(v32, v144);
			v146 = any(&v145);
			if v146 {
				'b14: {
					v148 = (fp as u64).wrapping_add(26880);
					i8e5c1daca7a0df65(cx, fp.wrapping_add(49152), v145, v96, v113);
					v150 = (fp as u64).wrapping_add(64000);
					core::ptr::copy((v150 as u64) as *const u8, (v148 as u64) as *mut u8, 216);
					v153 = (((v148.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
					v155 = (((v110.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v156 = icf4e1a1928d3c175(cx, fp.wrapping_add(49152), v145, v96, v155);
					v157 = idc2b57642b31b8a0(cx, fp.wrapping_add(49152), v145, v96, v113);
					v159 = (((v156.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
					v160 = v156.wrapping_add(536u64);
					v161 = (((v160 as u64)) as *const u32).read_unaligned();
					if v146 {
						if ((0u32 < v157)) {
							v164 = 0u32;
							'l15: loop {
								'b25: {
									v166 = 2560u32.wrapping_add(24u32.wrapping_mul(v164));
									v169 = (((v156.wrapping_add(((v166 as u64))) as u64)) as *const u32).read_unaligned();
									v173 = (((v156.wrapping_add(((v166.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
									v177 = (((v156.wrapping_add(((v166.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
									if ((v177 == 0u32)) {
										if ((v173 > 0u32)) {
											v206 = (((v156.wrapping_add(((v159.wrapping_add(4u32.wrapping_mul(v169)) as u64))) as u64)) as *const u32).read_unaligned();
											v210 = (((v156.wrapping_add(((v206.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
											v211 = (v210 != 0u32);
											if v211 {
												v223 = if2e464d386ad9d37(cx, fp.wrapping_add(49152), v145, v156, v206);
												v224 = bsl_r(v145, splat(if v223 { u32::MAX } else { 0 }), splat(if v211 { u32::MAX } else { 0 }));
												v214 = v224;
												break 'b25;
											} else {
												v214 = splat(if v211 { u32::MAX } else { 0 });
												break 'b25;
											}
										} else {
											v214 = splat(if false { u32::MAX } else { 0 });
											break 'b25;
										}
									} else {
										v214 = splat(if false { u32::MAX } else { 0 });
										break 'b25;
									}
								}
								v217 = v156.wrapping_add(((v166.wrapping_add(8u32) as u64)));
								v218 = v214;
								v219 = bic_r(v145, v218);
								(((v217 as u64)) as *mut u32).write_unaligned((words1(bsl_r(v219, splat(0u32 as u32), splat(1u32 as u32)))[last(&v145)] as u32));
								if v146 {
									v227 = v164.wrapping_add(1u32);
									if v146 {
										if ((v227 < v157)) {
											v164 = v227;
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
					v180 = (fp as u64).wrapping_add(38912);
					v181 = v156.wrapping_add(524u64);
					v182 = (((v181 as u64)) as *const u32).read_unaligned();
					v183 = v182.wrapping_add(7u32);
					v186 = ((v183 & ((!7u32)))).wrapping_add(0u32);
					v187 = (fp as u64).wrapping_add(39680);
					ia1588440849e6ce3(cx, fp.wrapping_add(49152), v145, v156, v157, v159, v186);
					v189 = (fp as u64).wrapping_add(52224);
					core::ptr::copy((v189 as u64) as *const u8, (v187 as u64) as *mut u8, 24);
					core::ptr::copy((v187 as u64) as *const u8, (v180 as u64) as *mut u8, 24);
					i93f1f60e488b3d1c(cx, fp.wrapping_add(49152), v145, v180);
					if v146 {
						if ((0u32 < v157)) {
							v235 = 0u32;
							'l26: loop {
								'b42: {
									v237 = 2560u32.wrapping_add(24u32.wrapping_mul(v235));
									v240 = v156.wrapping_add(((v237.wrapping_add(8u32) as u64)));
									v241 = (((v240 as u64)) as *const u32).read_unaligned();
									if ((((v241 & 1u32)) != 0u32)) {
										v253 = v156.wrapping_add(((v237 as u64)));
										v254 = (((v253 as u64)) as *const u32).read_unaligned();
										v259 = (((v156.wrapping_add(((v159.wrapping_add(4u32.wrapping_mul(v254)) as u64))) as u64)) as *const u32).read_unaligned();
										v263 = (((v156.wrapping_add(((v259.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										v264 = (((v253 as u64)) as *const u32).read_unaligned();
										v269 = (((v156.wrapping_add(((v159.wrapping_add(4u32.wrapping_mul(v264)) as u64))) as u64)) as *const u32).read_unaligned();
										v273 = (((v156.wrapping_add(((v269.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										v274 = ie754c410f24d2522(cx, fp.wrapping_add(49152), v145, v180, v263, v273, true);
										if v274 {
											v277 = (((v240 as u64)) as *const u32).read_unaligned();
											(((v240 as u64)) as *mut u32).write_unaligned(((v277 | 2u32)));
											break 'b42;
										} else {
											break 'b42;
										}
									} else {
										break 'b42;
									}
								}
								if v146 {
									v282 = v235.wrapping_add(1u32);
									if v146 {
										if ((v282 < v157)) {
											v235 = v282;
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
					if v146 {
						if ((0u32 < v157)) {
							v290 = 0u32;
							'l43: loop {
								'b57: {
									v292 = 2560u32.wrapping_add(24u32.wrapping_mul(v290));
									v295 = v156.wrapping_add(((v292.wrapping_add(12u32) as u64)));
									v296 = (((v295 as u64)) as *const u32).read_unaligned();
									v297 = (v296 == 0u32);
									if v297 {
										v309 = (((v156.wrapping_add(((v292.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
										v311 = bsl_r(v145, splat(if ((v309 > 0u32)) { u32::MAX } else { 0 }), splat(if v297 { u32::MAX } else { 0 }));
										v314 = v311;
										break 'b57;
									} else {
										v314 = splat(if v297 { u32::MAX } else { 0 });
										break 'b57;
									}
								}
								'b70: {
									v315 = v314;
									v316 = and_r(v145, v315);
									v317 = any(&v316);
									if v317 {
										v319 = i067dec1164e550be(cx, fp.wrapping_add(49152), v316, v180, v290);
										v320 = bsl_r(v316, splat(if v319 { u32::MAX } else { 0 }), v314);
										v323 = v320;
										break 'b70;
									} else {
										v323 = v314;
										break 'b70;
									}
								}
								'b85: {
									v324 = v323;
									v325 = and_r(v145, v324);
									v326 = any(&v325);
									if v326 {
										v330 = v156.wrapping_add(((v292.wrapping_add(8u32) as u64)));
										v331 = (((v330 as u64)) as *const u32).read_unaligned();
										(((v330 as u64)) as *mut u32).write_unaligned(((v331 | 8u32)));
										break 'b85;
									} else {
										break 'b85;
									}
								}
								'b105: {
									v336 = (((v295 as u64)) as *const u32).read_unaligned();
									v337 = (v336 == 0u32);
									if v337 {
										v342 = (((v156.wrapping_add(((v292.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
										v344 = bsl_r(v145, splat(if ((v342 > 0u32)) { u32::MAX } else { 0 }), splat(if v337 { u32::MAX } else { 0 }));
										v347 = v344;
										break 'b105;
									} else {
										v347 = splat(if v337 { u32::MAX } else { 0 });
										break 'b105;
									}
								}
								'b123: {
									v348 = v347;
									v349 = and_r(v145, v348);
									v350 = any(&v349);
									if v350 {
										v352 = i5a0cfc5af7df80a9(cx, fp.wrapping_add(49152), v349, v180, v290);
										v353 = bsl_r(v349, splat(if v352 { u32::MAX } else { 0 }), v347);
										v356 = v353;
										break 'b123;
									} else {
										v356 = v347;
										break 'b123;
									}
								}
								'b141: {
									v357 = v356;
									v358 = and_r(v145, v357);
									v359 = any(&v358);
									if v359 {
										v363 = v156.wrapping_add(((v292.wrapping_add(8u32) as u64)));
										v364 = (((v363 as u64)) as *const u32).read_unaligned();
										(((v363 as u64)) as *mut u32).write_unaligned(((v364 | 16u32)));
										break 'b141;
									} else {
										break 'b141;
									}
								}
								if v146 {
									v369 = v290.wrapping_add(1u32);
									if v146 {
										if ((v369 < v157)) {
											v290 = v369;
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
					if v146 {
						if ((0u32 < v157)) {
							v377 = 0u32;
							'l58: loop {
								'b71: {
									v379 = 2560u32.wrapping_add(24u32.wrapping_mul(v377));
									v382 = v156.wrapping_add(((v379.wrapping_add(8u32) as u64)));
									v383 = (((v382 as u64)) as *const u32).read_unaligned();
									if ((((v383 & 8u32)) != 0u32)) {
										(((v156.wrapping_add(((v379.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(9u32);
										break 'b71;
									} else {
										v400 = (((v382 as u64)) as *const u32).read_unaligned();
										if ((((v400 & 16u32)) != 0u32)) {
											(((v156.wrapping_add(((v379.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(12u32);
											break 'b71;
										} else {
											break 'b71;
										}
									}
								}
								if v146 {
									v410 = v377.wrapping_add(1u32);
									if v146 {
										if ((v410 < v157)) {
											v377 = v410;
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
					i93f1f60e488b3d1c(cx, fp.wrapping_add(49152), v145, v180);
					if v146 {
						if ((0u32 < v157)) {
							(v418, v419, v420, v421, v422, v423, v424, v425, v426, v427, v428) = (v145, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
							'l74: loop {
								'b88: {
									v430 = 2560u32.wrapping_add(24u32.wrapping_mul(v419));
									v433 = (((base_on(&v418, (v156.wrapping_add(((v430 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v437 = (((base_on(&v418, (v156.wrapping_add(((v430.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v441 = (((base_on(&v418, (v156.wrapping_add(((v430.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v441 != 0u32)) {
										(v461, v462, v463, v464, v465, v466, v467, v468, v469) = (v420, v421, v422, v423, v424, v425, v426, v427, v428);
										break 'b88;
									} else {
										v474 = any(&v418);
										if v474 {
											v476 = if04c66369fff784c(cx, fp.wrapping_add(49152), v418, v180, v419);
											if v474 {
												if ((0u32 < v437)) {
													(v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489) = (v418, 0u32, v420, v421, v422, v423, v424, v425, v426, v427, v428);
													'l118: loop {
														'b142: {
															'b136: {
																v495 = (((base_on(&v479, (v156.wrapping_add(((v159.wrapping_add(4u32.wrapping_mul(v433.wrapping_add(v480))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																v496 = i49b4bf08fceabf93(cx, fp.wrapping_add(49152), v479, v156, v495);
																if v476 {
																	if ((v496 == 3u32)) {
																		(v503, v504, v505, v506, v507, v508, v509, v510, v511) = (v481, v482, v483, v484, v485, v486, v487, v488, v489);
																		break 'b142;
																	} else {
																		break 'b136;
																	}
																} else {
																	break 'b136;
																}
															}
															v520 = any(&v479);
															if v520 {
																'b160: {
																	if ((v496 == 0u32)) {
																		v526 = bsl_r(v479, add_r(v481, splat(1u32 as u32)), v481);
																		(v530, v531, v532, v533, v534, v535, v536, v537) = (v526, v482, v483, v484, v485, v486, v487, v488);
																		break 'b160;
																	} else {
																		if ((v496 == 1u32)) {
																			v541 = bsl_r(v479, add_r(v482, splat(1u32 as u32)), v482);
																			(v530, v531, v532, v533, v534, v535, v536, v537) = (v481, v541, v483, v484, v485, v486, v487, v488);
																			break 'b160;
																		} else {
																			if ((v496 == 2u32)) {
																				v546 = bsl_r(v479, add_r(v483, splat(1u32 as u32)), v483);
																				(v530, v531, v532, v533, v534, v535, v536, v537) = (v481, v482, v546, v484, v485, v486, v487, v488);
																				break 'b160;
																			} else {
																				if ((v496 == 3u32)) {
																					v551 = bsl_r(v479, add_r(v484, splat(1u32 as u32)), v484);
																					(v530, v531, v532, v533, v534, v535, v536, v537) = (v481, v482, v483, v551, v485, v486, v487, v488);
																					break 'b160;
																				} else {
																					if ((v496 == 4u32)) {
																						v556 = bsl_r(v479, add_r(v485, splat(1u32 as u32)), v485);
																						(v530, v531, v532, v533, v534, v535, v536, v537) = (v481, v482, v483, v484, v556, v486, v487, v488);
																						break 'b160;
																					} else {
																						if ((v496 == 5u32)) {
																							v561 = bsl_r(v479, add_r(v486, splat(1u32 as u32)), v486);
																							(v530, v531, v532, v533, v534, v535, v536, v537) = (v481, v482, v483, v484, v485, v561, v487, v488);
																							break 'b160;
																						} else {
																							if ((v496 == 6u32)) {
																								v566 = bsl_r(v479, add_r(v487, splat(1u32 as u32)), v487);
																								(v530, v531, v532, v533, v534, v535, v536, v537) = (v481, v482, v483, v484, v485, v486, v566, v488);
																								break 'b160;
																							} else {
																								v569 = bsl_r(v479, add_r(v488, splat(1u32 as u32)), v488);
																								(v530, v531, v532, v533, v534, v535, v536, v537) = (v481, v482, v483, v484, v485, v486, v487, v569);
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
																	v538 = (v496 == 2u32);
																	if v538 {
																		'b185: {
																			v571 = (fp as u64).wrapping_add(49152);
																			core::ptr::copy((v180 as u64) as *const u8, (v571 as u64) as *mut u8, 24);
																			v573 = v495.wrapping_add(48u32);
																			v574 = (((v571 as u64)) as *const u64).read_unaligned();
																			v578 = (((v574.wrapping_add(((v573.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v579 = (((v571 as u64)) as *const u64).read_unaligned();
																			v583 = (((v579.wrapping_add(((v495.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v584 = (v578 == v583);
																			if v584 {
																				v604 = splat(if v584 { u32::MAX } else { 0 });
																				break 'b185;
																			} else {
																				v594 = (((v571 as u64)) as *const u64).read_unaligned();
																				v598 = (((v594.wrapping_add(((v573.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
																				v601 = ie754c410f24d2522(cx, fp.wrapping_add(51712), v479, v571, v578, v583, ((((v598 & 255u32)) == 255u32)));
																				v602 = bsl_r(v479, splat(if v601 { u32::MAX } else { 0 }), splat(if v584 { u32::MAX } else { 0 }));
																				v604 = v602;
																				break 'b185;
																			}
																		}
																		v605 = bsl_r(v479, v604, splat(if v538 { u32::MAX } else { 0 }));
																		v587 = v605;
																		break 'b179;
																	} else {
																		v587 = splat(if v538 { u32::MAX } else { 0 });
																		break 'b179;
																	}
																}
																v588 = v587;
																v589 = and_r(v479, v588);
																v591 = bsl_r(v589, add_r(v489, splat(1u32 as u32)), v489);
																(v503, v504, v505, v506, v507, v508, v509, v510, v511) = (v530, v531, v532, v533, v534, v535, v536, v537, v591);
																break 'b142;
															} else {
																(v503, v504, v505, v506, v507, v508, v509, v510, v511) = (v481, v482, v483, v484, v485, v486, v487, v488, v489);
																break 'b142;
															}
														}
														v512 = bic_r(v479, v144);
														v513 = any(&v512);
														if v513 {
															v607 = v480.wrapping_add(1u32);
															if v513 {
																if ((v607 < v437)) {
																	(v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489) = (v512, v607, v503, v504, v505, v506, v507, v508, v509, v510, v511);
																	continue 'l118;
																} else {
																	(v461, v462, v463, v464, v465, v466, v467, v468, v469) = (v503, v504, v505, v506, v507, v508, v509, v510, v511);
																	break 'b88;
																}
															} else {
																(v461, v462, v463, v464, v465, v466, v467, v468, v469) = (v503, v504, v505, v506, v507, v508, v509, v510, v511);
																break 'b88;
															}
														} else {
															(v461, v462, v463, v464, v465, v466, v467, v468, v469) = (v503, v504, v505, v506, v507, v508, v509, v510, v511);
															break 'b88;
														}
													}
												} else {
													(v461, v462, v463, v464, v465, v466, v467, v468, v469) = (v420, v421, v422, v423, v424, v425, v426, v427, v428);
													break 'b88;
												}
											} else {
												(v461, v462, v463, v464, v465, v466, v467, v468, v469) = (v420, v421, v422, v423, v424, v425, v426, v427, v428);
												break 'b88;
											}
										} else {
											(v461, v462, v463, v464, v465, v466, v467, v468, v469) = (v420, v421, v422, v423, v424, v425, v426, v427, v428);
											break 'b88;
										}
									}
								}
								v470 = bic_r(v418, v144);
								v471 = any(&v470);
								if v471 {
									v615 = v419.wrapping_add(1u32);
									if v471 {
										if ((v615 < v157)) {
											(v418, v419, v420, v421, v422, v423, v424, v425, v426, v427, v428) = (v470, v615, v461, v462, v463, v464, v465, v466, v467, v468, v469);
											continue 'l74;
										} else {
											(v444, v445, v446, v447, v448, v449, v450, v451, v452) = (v461, v462, v463, v464, v465, v466, v467, v469, v468);
											break 'b69;
										}
									} else {
										(v444, v445, v446, v447, v448, v449, v450, v451, v452) = (v461, v462, v463, v464, v465, v466, v467, v469, v468);
										break 'b69;
									}
								} else {
									(v444, v445, v446, v447, v448, v449, v450, v451, v452) = (v461, v462, v463, v464, v465, v466, v467, v469, v468);
									break 'b69;
								}
							}
						} else {
							(v444, v445, v446, v447, v448, v449, v450, v451, v452) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
							break 'b69;
						}
					} else {
						(v444, v445, v446, v447, v448, v449, v450, v451, v452) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
						break 'b69;
					}
				}
				v453 = bic_r(v145, v144);
				v454 = any(&v453);
				if v454 {
					'b93: {
						v624 = add_r(splat(v161 as u32), mul_r(splat(4u32 as u32), v444));
						v626 = add_r(v624, mul_r(splat(4u32 as u32), v445));
						v628 = add_r(v626, mul_r(splat(4u32 as u32), v446));
						v630 = add_r(v628, mul_r(splat(4u32 as u32), v447));
						v632 = add_r(v630, mul_r(splat(4u32 as u32), v448));
						v634 = add_r(v632, mul_r(splat(4u32 as u32), v449));
						v636 = add_r(v634, mul_r(splat(4u32 as u32), v450));
						if v454 {
							if ((0u32 < v157)) {
								(v639, v640, v641, v642, v643, v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655, v656) = (v453, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v451, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
								'l102: loop {
									'b119: {
										v658 = 2560u32.wrapping_add(24u32.wrapping_mul(v640));
										v661 = (((base_on(&v639, (v156.wrapping_add(((v658 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v665 = (((base_on(&v639, (v156.wrapping_add(((v658.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v669 = (((base_on(&v639, (v156.wrapping_add(((v658.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										if ((v669 != 0u32)) {
											v707 = bsl_r(v639, add_r(v641, splat(1u32 as u32)), v641);
											v708 = i9d87317fe33a7c6f(cx, fp.wrapping_add(49152), v639, v96, v153, v640, 0u32);
											v709 = lo::<1, 2>(v708);
											v710 = i9d87317fe33a7c6f(cx, fp.wrapping_add(49152), v639, v96, v153, v640, 1u32);
											v711 = lo::<1, 2>(v710);
											v712 = ceq_r(v642, splat(0u32 as u32));
											v714 = orr_r(v712, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v709.0[r]), vreinterpretq_s32_u32(v643.0[r])))));
											v715 = ceq_r(v709, v643);
											v719 = orr_r(v714, and_r(v715, clt_r(v711, v644)));
											v720 = and_r(v639, v719);
											v721 = bsl_r(v720, v709, v643);
											v722 = bsl_r(v720, v711, v644);
											v723 = bsl_r(v720, splat(v669 as u32), v642);
											(v687, v688, v689, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699, v700, v701, v702) = (v707, v723, v721, v722, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655, v656);
											break 'b119;
										} else {
											v725 = any(&v639);
											if v725 {
												v727 = if04c66369fff784c(cx, fp.wrapping_add(49152), v639, v180, v640);
												if v725 {
													if ((0u32 < v665)) {
														(v730, v731, v732, v733, v734, v735, v736, v737, v738, v739, v740, v741, v742, v743) = (v639, 0u32, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655, v656);
														'l147: loop {
															'b174: {
																'b165: {
																	v744 = v661.wrapping_add(v731);
																	v749 = (((base_on(&v730, (v156.wrapping_add(((v159.wrapping_add(4u32.wrapping_mul(v744)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v753 = (((base_on(&v730, (v156.wrapping_add(((v749.wrapping_add(24u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v754 = v749.wrapping_add(48u32);
																	v755 = i49b4bf08fceabf93(cx, fp.wrapping_add(49152), v730, v156, v749);
																	if v727 {
																		if ((v755 == 3u32)) {
																			(v762, v763, v764, v765, v766, v767, v768, v769, v770, v771, v772, v773) = (v732, v733, v734, v735, v736, v737, v738, v739, v740, v741, v742, v743);
																			break 'b174;
																		} else {
																			break 'b165;
																		}
																	} else {
																		break 'b165;
																	}
																}
																v782 = any(&v730);
																if v782 {
																	v785 = (v749.wrapping_add(8u32) as u64);
																	v787 = (((v156.wrapping_add(v785) as u64)) as *const u32).read_unaligned();
																	(v790, v791, v792) = (v730, 0u32, splat(4294967295u32 as u32));
																	'l184: loop {
																		'b198: {
																			v793 = any(&v790);
																			if v793 {
																				'b201: {
																					v821 = (v791 < 8u32);
																					if v821 {
																						v825 = bsl_r(v790, ceq_r(v792, splat(4294967295u32 as u32)), splat(if v821 { u32::MAX } else { 0 }));
																						v828 = v825;
																						break 'b201;
																					} else {
																						v828 = splat(if v821 { u32::MAX } else { 0 });
																						break 'b201;
																					}
																				}
																				v829 = v828;
																				v830 = and_r(v790, v829);
																				v831 = any(&v830);
																				if v831 {
																					'b217: {
																						if ((v787 != 0u32)) {
																							v841 = (((v156.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(v791))) as u64))) as u64)) as *const u32).read_unaligned();
																							if ((v841 == v787)) {
																								v845 = bsl_r(v830, splat(v791 as u32), v792);
																								v848 = v845;
																								break 'b217;
																							} else {
																								v848 = v792;
																								break 'b217;
																							}
																						} else {
																							v848 = v792;
																							break 'b217;
																						}
																					}
																					v849 = bic_r(v830, v144);
																					v850 = any(&v849);
																					if v850 {
																						v852 = v791.wrapping_add(1u32);
																						(v790, v791, v792) = (v849, v852, v848);
																						continue 'l184;
																					} else {
																						v795 = v848;
																						break 'b198;
																					}
																				} else {
																					v795 = v792;
																					break 'b198;
																				}
																			} else {
																				v795 = v792;
																				break 'b198;
																			}
																		}
																		'b206: {
																			v796 = bic_r(v730, v144);
																			if any(&v796) { (((v156.wrapping_add(((v749.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v795)[last(&v796)] as u32)); }
																			v801 = ceq_r(v795, splat(4294967295u32 as u32));
																			v802 = (v755 == 0u32);
																			v804 = and_r(v801, splat(if v802 { u32::MAX } else { 0 }));
																			v805 = and_r(v796, v804);
																			v807 = bsl_r(v805, add_r(v732, splat(1u32 as u32)), v732);
																			v810 = v156.wrapping_add(((v749.wrapping_add(28u32) as u64)));
																			v811 = (((base_on(&v796, (v810 as u64)) as u64)) as *const u32).read_unaligned();
																			v813 = cgt_r(splat(v811 as u32), v733);
																			v814 = and_r(v796, v813);
																			v815 = (((base_on(&v814, (v810 as u64)) as u64)) as *const u32).read_unaligned();
																			v816 = bsl_r(v814, splat(v815 as u32), v733);
																			v817 = i1db8fb321c4dd022(cx, fp.wrapping_add(49152), v796, v156, v749);
																			v819 = bsl_r(v796, add_r(v734, splat(v817 as u32)), v734);
																			if v802 {
																				v856 = bsl_r(v796, add_r(v735, splat(1u32 as u32)), v735);
																				v858 = add_r(splat(v161 as u32), mul_r(splat(4u32 as u32), v735));
																				{ let i = words1(v858); stj_u32(v796, splat(v744 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																				(v865, v866, v867, v868, v869, v870, v871, v872, v873) = (v856, v736, v737, v738, v739, v740, v741, v742, v743);
																				break 'b206;
																			} else {
																				if ((v755 == 1u32)) {
																					v877 = bsl_r(v796, add_r(v736, splat(1u32 as u32)), v736);
																					v879 = add_r(v624, mul_r(splat(4u32 as u32), v736));
																					{ let i = words1(v879); stj_u32(v796, splat(v744 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																					(v865, v866, v867, v868, v869, v870, v871, v872, v873) = (v735, v877, v737, v738, v739, v740, v741, v742, v743);
																					break 'b206;
																				} else {
																					'b223: {
																						v884 = (v755 == 2u32);
																						if v884 {
																							'b229: {
																								v886 = (fp as u64).wrapping_add(49152);
																								if any(&v796) { core::ptr::copy((v180 as u64) as *const u8, (v886 as u64) as *mut u8, 24); }
																								v888 = (((base_on(&v796, (v886 as u64)) as u64)) as *const u64).read_unaligned();
																								v892 = (((base_on(&v796, (v888.wrapping_add(((v754.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																								v893 = (((base_on(&v796, (v886 as u64)) as u64)) as *const u64).read_unaligned();
																								v895 = (((base_on(&v796, (v893.wrapping_add(v785) as u64)) as u64)) as *const u32).read_unaligned();
																								v896 = (v892 == v895);
																								if v896 {
																									v916 = splat(if v896 { u32::MAX } else { 0 });
																									break 'b229;
																								} else {
																									v906 = (((base_on(&v796, (v886 as u64)) as u64)) as *const u64).read_unaligned();
																									v910 = (((base_on(&v796, (v906.wrapping_add(((v754.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																									v913 = ie754c410f24d2522(cx, fp.wrapping_add(51712), v796, v886, v892, v895, ((((v910 & 255u32)) == 255u32)));
																									v914 = bsl_r(v796, splat(if v913 { u32::MAX } else { 0 }), splat(if v896 { u32::MAX } else { 0 }));
																									v916 = v914;
																									break 'b229;
																								}
																							}
																							v917 = bsl_r(v796, v916, splat(if v884 { u32::MAX } else { 0 }));
																							v899 = v917;
																							break 'b223;
																						} else {
																							v899 = splat(if v884 { u32::MAX } else { 0 });
																							break 'b223;
																						}
																					}
																					'b237: {
																						v900 = v899;
																						v901 = and_r(v796, v900);
																						v902 = bic_r(v796, v900);
																						v903 = any(&v901);
																						if v903 {
																							v920 = bsl_r(v901, add_r(v737, splat(1u32 as u32)), v737);
																							v922 = add_r(v626, mul_r(splat(4u32 as u32), v737));
																							{ let i = words1(v922); stj_u32(v901, splat(v744 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v928 = v920;
																							break 'b237;
																						} else {
																							v928 = v737;
																							break 'b237;
																						}
																					}
																					v929 = any(&v902);
																					if v929 {
																						if v884 {
																							v934 = bsl_r(v902, add_r(v738, splat(1u32 as u32)), v738);
																							v936 = add_r(v626, mul_r(splat(4u32 as u32), v738));
																							{ let i = words1(v936); stj_u32(v902, splat(v744 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							(v865, v866, v867, v868, v869, v870, v871, v872, v873) = (v735, v736, v928, v934, v739, v740, v741, v742, v743);
																							break 'b206;
																						} else {
																							if ((v755 == 3u32)) {
																								v944 = bsl_r(v902, add_r(v739, splat(1u32 as u32)), v739);
																								v946 = add_r(v628, mul_r(splat(4u32 as u32), v739));
																								{ let i = words1(v946); stj_u32(v902, splat(v744 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v865, v866, v867, v868, v869, v870, v871, v872, v873) = (v735, v736, v928, v738, v944, v740, v741, v742, v743);
																								break 'b206;
																							} else {
																								if ((v755 == 4u32)) {
																									v954 = bsl_r(v902, add_r(v740, splat(1u32 as u32)), v740);
																									v956 = add_r(v630, mul_r(splat(4u32 as u32), v740));
																									{ let i = words1(v956); stj_u32(v902, splat(v744 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v865, v866, v867, v868, v869, v870, v871, v872, v873) = (v735, v736, v928, v738, v739, v954, v741, v742, v743);
																									break 'b206;
																								} else {
																									if ((v755 == 5u32)) {
																										v964 = bsl_r(v902, add_r(v741, splat(1u32 as u32)), v741);
																										v966 = add_r(v632, mul_r(splat(4u32 as u32), v741));
																										{ let i = words1(v966); stj_u32(v902, splat(v744 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										(v865, v866, v867, v868, v869, v870, v871, v872, v873) = (v735, v736, v928, v738, v739, v740, v964, v742, v743);
																										break 'b206;
																									} else {
																										if ((v755 == 6u32)) {
																											v974 = bsl_r(v902, add_r(v742, splat(1u32 as u32)), v742);
																											v976 = add_r(v634, mul_r(splat(4u32 as u32), v742));
																											{ let i = words1(v976); stj_u32(v902, splat(v744 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v865, v866, v867, v868, v869, v870, v871, v872, v873) = (v735, v736, v928, v738, v739, v740, v741, v974, v743);
																											break 'b206;
																										} else {
																											v982 = bsl_r(v902, add_r(v743, splat(1u32 as u32)), v743);
																											v984 = add_r(v636, mul_r(splat(4u32 as u32), v743));
																											{ let i = words1(v984); stj_u32(v902, splat(v744 as u32), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											(v865, v866, v867, v868, v869, v870, v871, v872, v873) = (v735, v736, v928, v738, v739, v740, v741, v742, v982);
																											break 'b206;
																										}
																									}
																								}
																							}
																						}
																					} else {
																						(v865, v866, v867, v868, v869, v870, v871, v872, v873) = (v735, v736, v928, v738, v739, v740, v741, v742, v743);
																						break 'b206;
																					}
																				}
																			}
																		}
																		'b220: {
																			v874 = any(&v796);
																			if v874 {
																				if ((0u32 < v753)) {
																					(v989, v990) = (splat(v754 as u32), 0u32);
																					'l226: loop {
																						v991 = add_r(v989, splat(8u32 as u32));
																						v994 = ld_u32((0u64.wrapping_add((v156 as u64))) as *const u8, ix_on(v796, v991), 1);
																						v999 = bsl_r(v796, add_r(v989, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v994)))), v989);
																						if v874 {
																							v1009 = v990.wrapping_add(1u32);
																							if v874 {
																								if ((v1009 < v753)) {
																									(v989, v990) = (v999, v1009);
																									continue 'l226;
																								} else {
																									v1001 = v999;
																									break 'b220;
																								}
																							} else {
																								v1001 = v999;
																								break 'b220;
																							}
																						} else {
																							v1001 = v999;
																							break 'b220;
																						}
																					}
																				} else {
																					v1001 = splat(v754 as u32);
																					break 'b220;
																				}
																			} else {
																				v1001 = splat(v754 as u32);
																				break 'b220;
																			}
																		}
																		'b240: {
																			'b236: {
																				if ((v755 < 4u32)) {
																					if v727 {
																						break 'b240;
																					} else {
																						break 'b236;
																					}
																				} else {
																					break 'b236;
																				}
																			}
																			if ((v755 >= 4u32)) {
																				v1030 = i6cd2fd2447a3d1f7(cx, fp.wrapping_add(49152), v796, v156, v749);
																				if v1030 {
																					break 'b240;
																				} else {
																					(v762, v763, v764, v765, v766, v767, v768, v769, v770, v771, v772, v773) = (v807, v816, v819, v865, v866, v867, v868, v869, v870, v871, v872, v873);
																					break 'b174;
																				}
																			} else {
																				(v762, v763, v764, v765, v766, v767, v768, v769, v770, v771, v772, v773) = (v807, v816, v819, v865, v866, v867, v868, v869, v870, v871, v872, v873);
																				break 'b174;
																			}
																		}
																		v1017 = add_r(v1001, splat(12u32 as u32));
																		v1019 = add64(splat64(v156 as u64), cat_w(v1017, R([vdupq_n_u32(0); 1])));
																		v1020 = ld_u32(base_on(&v796, 0u64.wrapping_add((v156 as u64))), ix_on(v796, v1017), 1);
																		{ let i = words1(v1017); stj_u32(v796, orr_r(v1020, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v156 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		(v762, v763, v764, v765, v766, v767, v768, v769, v770, v771, v772, v773) = (v807, v816, v819, v865, v866, v867, v868, v869, v870, v871, v872, v873);
																		break 'b174;
																	}
																} else {
																	(v762, v763, v764, v765, v766, v767, v768, v769, v770, v771, v772, v773) = (v732, v733, v734, v735, v736, v737, v738, v739, v740, v741, v742, v743);
																	break 'b174;
																}
															}
															v774 = bic_r(v730, v144);
															v775 = any(&v774);
															if v775 {
																v1035 = v731.wrapping_add(1u32);
																if v775 {
																	if ((v1035 < v665)) {
																		(v730, v731, v732, v733, v734, v735, v736, v737, v738, v739, v740, v741, v742, v743) = (v774, v1035, v762, v763, v764, v765, v766, v767, v768, v769, v770, v771, v772, v773);
																		continue 'l147;
																	} else {
																		(v687, v688, v689, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699, v700, v701, v702) = (v641, v642, v643, v644, v762, v763, v764, v765, v766, v767, v768, v769, v770, v771, v772, v773);
																		break 'b119;
																	}
																} else {
																	(v687, v688, v689, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699, v700, v701, v702) = (v641, v642, v643, v644, v762, v763, v764, v765, v766, v767, v768, v769, v770, v771, v772, v773);
																	break 'b119;
																}
															} else {
																(v687, v688, v689, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699, v700, v701, v702) = (v641, v642, v643, v644, v762, v763, v764, v765, v766, v767, v768, v769, v770, v771, v772, v773);
																break 'b119;
															}
														}
													} else {
														(v687, v688, v689, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699, v700, v701, v702) = (v641, v642, v643, v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655, v656);
														break 'b119;
													}
												} else {
													(v687, v688, v689, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699, v700, v701, v702) = (v641, v642, v643, v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655, v656);
													break 'b119;
												}
											} else {
												(v687, v688, v689, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699, v700, v701, v702) = (v641, v642, v643, v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655, v656);
												break 'b119;
											}
										}
									}
									v703 = bic_r(v639, v144);
									v704 = any(&v703);
									if v704 {
										v1043 = v640.wrapping_add(1u32);
										if v704 {
											if ((v1043 < v157)) {
												(v639, v640, v641, v642, v643, v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655, v656) = (v703, v1043, v687, v688, v689, v690, v691, v692, v693, v694, v695, v696, v697, v698, v699, v700, v701, v702);
												continue 'l102;
											} else {
												(v672, v673, v674, v675, v676, v677, v678) = (v687, v692, v691, v693, v688, v689, v690);
												break 'b93;
											}
										} else {
											(v672, v673, v674, v675, v676, v677, v678) = (v687, v692, v691, v693, v688, v689, v690);
											break 'b93;
										}
									} else {
										(v672, v673, v674, v675, v676, v677, v678) = (v687, v692, v691, v693, v688, v689, v690);
										break 'b93;
									}
								}
							} else {
								(v672, v673, v674, v675, v676, v677, v678) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32));
								break 'b93;
							}
						} else {
							(v672, v673, v674, v675, v676, v677, v678) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32));
							break 'b93;
						}
					}
					v679 = bic_r(v453, v144);
					v680 = any(&v679);
					if v680 {
						'b122: {
							v1051 = v156.wrapping_add(508u64);
							v1052 = i5dc5c3d8599621cd(cx, fp.wrapping_add(49152), v679, v156, v157, true, v180);
							(((v1051 as u64)) as *mut u32).write_unaligned((words1(v1052)[last(&v679)] as u32));
							(((v156.wrapping_add(492u64) as u64)) as *mut u32).write_unaligned((words1(v672)[last(&v679)] as u32));
							(((v156.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words1(v673)[last(&v679)] as u32));
							(((v156.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words1(v444)[last(&v679)] as u32));
							(((v160 as u64)) as *mut u32).write_unaligned(v161);
							(((v156.wrapping_add(544u64) as u64)) as *mut u32).write_unaligned((words1(v445)[last(&v679)] as u32));
							(((v156.wrapping_add(548u64) as u64)) as *mut u32).write_unaligned((words1(v624)[last(&v679)] as u32));
							(((v156.wrapping_add(552u64) as u64)) as *mut u32).write_unaligned((words1(v446)[last(&v679)] as u32));
							(((v156.wrapping_add(556u64) as u64)) as *mut u32).write_unaligned((words1(v626)[last(&v679)] as u32));
							(((v156.wrapping_add(560u64) as u64)) as *mut u32).write_unaligned((words1(v447)[last(&v679)] as u32));
							(((v156.wrapping_add(564u64) as u64)) as *mut u32).write_unaligned((words1(v628)[last(&v679)] as u32));
							(((v156.wrapping_add(540u64) as u64)) as *mut u32).write_unaligned((words1(v674)[last(&v679)] as u32));
							(((v156.wrapping_add(568u64) as u64)) as *mut u32).write_unaligned((words1(v451)[last(&v679)] as u32));
							(((v156.wrapping_add(572u64) as u64)) as *mut u32).write_unaligned((words1(v675)[last(&v679)] as u32));
							v1079 = v156.wrapping_add(576u64);
							(((v1079 as u64)) as *mut u32).write_unaligned((words1(add_r(v448, v449))[last(&v679)] as u32));
							(((v156.wrapping_add(580u64) as u64)) as *mut u32).write_unaligned((words1(v630)[last(&v679)] as u32));
							v1084 = v156.wrapping_add(592u64);
							(((v1084 as u64)) as *mut u32).write_unaligned((words1(add_r(v450, v452))[last(&v679)] as u32));
							(((v156.wrapping_add(596u64) as u64)) as *mut u32).write_unaligned((words1(v634)[last(&v679)] as u32));
							v1090 = cne_r(v676, splat(0u32 as u32));
							v1091 = and_r(v679, v1090);
							v1092 = any(&v1091);
							if v1092 {
								(((v156.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words1(v676)[last(&v1091)] as u32));
								(((v156.wrapping_add(500u64) as u64)) as *mut i32).write_unaligned((words1(v677)[last(&v1091)] as i32));
								(((v156.wrapping_add(504u64) as u64)) as *mut u32).write_unaligned((words1(v678)[last(&v1091)] as u32));
								break 'b122;
							} else {
								break 'b122;
							}
						}
						v1103 = v121.wrapping_add(412u64);
						v1104 = (((v181 as u64)) as *const u32).read_unaligned();
						(((v1103 as u64)) as *mut u32).write_unaligned(v1104.wrapping_sub(320u32));
						v1108 = cne_r(v672, splat(0u32 as u32));
						v1109 = and_r(v679, v1108);
						v1110 = any(&v1109);
						if v1110 {
							(((v122 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v676))[last(&v1109)] as u32));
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

/// `px_hash_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b6c6a5ca40b307b(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v16: R<1>;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v35: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: u32;
	v1 = k;
	v16 = eor_r(splat(2654435769u32 as u32), orr_r(a2, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
	(v18, v19) = (0u32, v16);
	'l1: loop {
		'b4: {
			v23 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((v18 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
			v24 = and_r(v1, v23);
			v25 = any(&v24);
			if v25 {
				v30 = ibf86343aaae0c354(cx, fp.wrapping_add(2048), v24, a0, a1, splat(v18 as u32));
				v31 = v30;
				v35 = bsl_r(v24, mul_r(eor_r(v19, (lo::<1, 2>(v31))), splat(2246822519u32 as u32)), v19);
				v40 = bsl_r(v24, mul_r(eor_r(v35, (lo::<1, 2>(shr64(v31, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v19);
				v43 = v40;
				break 'b4;
			} else {
				v43 = v19;
				break 'b4;
			}
		}
		'b9: {
			v44 = any(&v1);
			if v44 {
				v46 = v18.wrapping_add(1u32);
				if v44 {
					if ((v46 < 16u32)) {
						(v18, v19) = (v46, v43);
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
		return eor_r(v43, R(core::array::from_fn(|r| vshlq_u32(v43.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	}
}

/// `sk_add_shared`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4bc404f3a9f20514(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>) -> R<2> {
	let mut v11: R<1>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v34: R<2>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v41: R<1>;
	let mut v43: u64;
	let mut v46: R<1>;
	let mut v49: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v60: u64;
	let mut v76: u64;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v89: R<1>;
	let mut v118: R<2>;
	let mut v91: u64;
	let mut v92: i64;
	let mut v93: R<2>;
	let mut v95: u64;
	let mut v96: i64;
	let mut v97: R<2>;
	let mut v98: i64;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v113: R<1>;
	let mut v116: R<2>;
	v11 = k;
	v27 = a1;
	v28 = i9adbae628bffef8b(cx, fp.wrapping_add(3072), v11, 0u64, 0u32, v27);
	v30 = v28;
	v32 = lo::<1, 2>(shr64(v30, (56u64 as u32) % 64));
	v34 = orr_r(shl64(v30, (8u64 as u32) % 64), splat64(128u64 as u64));
	(v36, v37, v38) = (v11, v34, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v39 = any(&v36);
			if v39 {
				v65 = eq64(and_r(v37, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
				v66 = and_r(v36, v65);
				v67 = any(&v66);
				if v67 {
					v71 = bsl_w(v66, shl64(v37, (1u64 as u32) % 64), v37);
					v73 = bsl_r(v66, add_r(v38, splat(1u32 as u32)), v38);
					(v36, v37, v38) = (v66, v71, v73);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v41 = add_r(v38, splat(1u32 as u32));
			i8b63b4f7f61a1fe3(cx, fp.wrapping_add(2048), v11, a0, v32, v41);
			v43 = a0.wrapping_add(336u64);
			v46 = lo::<1, 2>(and_r(shr64(v30, (8u64 as u32) % 64), splat64(255u64 as u64)));
			v49 = add64(splat64(v43 as u64), mul64(cat_w(v46, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v52 = eq64(and_r(v30, splat64(1u64 as u64)), splat64(0u64 as u64));
			v53 = bic_r(v11, v52);
			v55 = bsl_r(v53, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
			{ let a = at(0u64.wrapping_add((v43 as u64)), v46, 4); let xs = words1(v55); let ys = [0; 16]; let b = bits(&v11); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
			v60 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
			if ((v60 == 3u64)) {
				v76 = a0.wrapping_add(51536u64);
				v77 = mul_r(v32, splat(32u32 as u32));
				v79 = clt_r(v41, splat(32u32 as u32));
				v80 = bic_r(v11, v79);
				v83 = sub_r(add_r(v77, bsl_r(v80, splat(32u32 as u32), v41)), splat(1u32 as u32));
				{ let a = at(0u64.wrapping_add((v76 as u64)), v83, 4); let xs = words1(splat(1u32 as u32)); let ys = [0; 16]; let b = bits(&v11); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				v118 = splat64(0u64 as u64);
				break 'b9;
			} else {
				v91 = a0.wrapping_add(2384u64);
				v92 = (a0 as i64);
				v93 = v27;
				v95 = ((v92 as u64)).wrapping_add(24u64);
				v96 = (((v95 as u64)) as *const i64).read_unaligned();
				v97 = sub64(v93, splat64(v96 as u64));
				v98 = (((v95 as u64)) as *const i64).read_unaligned();
				v99 = ge64s(v93, splat64(v98 as u64));
				v101 = and_r(v99, ge64s(v97, splat64((0i64 as i64) as u64)));
				v104 = and_r(v101, lt64s(v97, splat64((4096i64 as i64) as u64)));
				v105 = bic_r(v11, v104);
				v107 = bsl_r(v105, splat(4294967295u32 as u32), (lo::<1, 2>(v97)));
				v113 = { let a = at(0u64.wrapping_add((v91 as u64)), v107, 4); let xs = words1(splat(1u32 as u32)); let ys = [0; 16]; let b = bits(&v11); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				v116 = add64(mul64(splat64(2u64 as u64), cat_w(v113, R([vdupq_n_u32(0); 1]))), splat64(1u64 as u64));
				v118 = v116;
				break 'b9;
			}
		}
		return v118;
	}
}

/// `merge_xpasses_more`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c40f4347a8cb0de(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> bool {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v5: R<1>;
	let mut v16: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v34: u64;
	let mut v35: u32;
	let mut v36: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v41: u32;
	let mut v53: bool;
	let mut v46: u64;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u32;
	let mut v64: bool;
	let mut v56: u32;
	let mut v58: u64;
	let mut v59: u32;
	let mut v62: bool;
	let mut v65: u64;
	let mut v67: u64;
	let mut v69: u32;
	let mut v70: u64;
	let mut v74: u32;
	let mut v75: u32;
	let mut v77: u64;
	let mut v79: u32;
	let mut v80: u32;
	let mut v81: u64;
	let mut v82: u32;
	let mut v94: bool;
	let mut v86: u32;
	let mut v88: u64;
	let mut v89: u32;
	let mut v92: bool;
	'b3: {
		v5 = k;
		v16 = (fp as u64).wrapping_add(7424);
		v17 = (fp as u64).wrapping_add(14336);
		i26449ffee4a15f8c(cx, fp.wrapping_add(28160), v5, a0, a1, a2, false);
		v19 = (fp as u64).wrapping_add(48128);
		core::ptr::copy((v19 as u64) as *const u8, (v17 as u64) as *mut u8, 216);
		core::ptr::copy((v17 as u64) as *const u8, (v16 as u64) as *mut u8, 216);
		v23 = (((v17.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v24 = (fp as u64).wrapping_add(21248);
		v25 = a1.wrapping_add(4u64);
		v26 = (((v25 as u64)) as *const u32).read_unaligned();
		v27 = icf4e1a1928d3c175(cx, fp.wrapping_add(28160), v5, a0, v26);
		v28 = (fp as u64).wrapping_add(23296);
		ib6f89b729b1e0310(cx, fp.wrapping_add(28160), v5, v27, v23);
		v30 = (fp as u64).wrapping_add(31232);
		core::ptr::copy((v30 as u64) as *const u8, (v28 as u64) as *mut u8, 64);
		core::ptr::copy((v28 as u64) as *const u8, (v24 as u64) as *mut u8, 64);
		v34 = (((v28.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v35 = (((v25 as u64)) as *const u32).read_unaligned();
		v36 = icf4e1a1928d3c175(cx, fp.wrapping_add(28160), v5, a0, v35);
		v37 = (fp as u64).wrapping_add(28160);
		core::ptr::copy((v24 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
		v39 = (((v37 as u64)) as *const u64).read_unaligned();
		v41 = (((v39.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v41 != 0u32)) {
			v53 = false;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v24 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
				v46 = (((v37 as u64)) as *const u64).read_unaligned();
				v48 = (((v46.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v49 = v34.wrapping_add(24u64);
				v50 = (((v49 as u64)) as *const u32).read_unaligned();
				if ((v50 >= v48)) {
					v64 = false;
					break 'b6;
				} else {
					v56 = 16u32.wrapping_mul(v50);
					(((v49 as u64)) as *mut u32).write_unaligned(v56);
					v58 = v34.wrapping_add(28u64);
					v59 = (((v58 as u64)) as *const u32).read_unaligned();
					(((v58 as u64)) as *mut u32).write_unaligned(((v59 ^ 1u32)));
					v62 = (v56 < v48);
					v64 = v62;
					break 'b6;
				}
			}
			'b9: {
				v65 = (fp as u64).wrapping_add(26112);
				i1e1ca59b835b7eb5(cx, fp.wrapping_add(28160), v5, v16);
				v67 = (fp as u64).wrapping_add(37888);
				core::ptr::copy((v67 as u64) as *const u8, (v65 as u64) as *mut u8, 20);
				v69 = (((v65 as u64)) as *const u32).read_unaligned();
				v70 = (fp as u64).wrapping_add(26880);
				i1e1ca59b835b7eb5(cx, fp.wrapping_add(28160), v5, v16);
				core::ptr::copy((v67 as u64) as *const u8, (v70 as u64) as *mut u8, 20);
				v74 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v75 = v69.wrapping_add(v74);
				core::ptr::copy((v24 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
				v77 = (((v37 as u64)) as *const u64).read_unaligned();
				v79 = (((v77.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v80 = v75.wrapping_mul(v79);
				v81 = v34.wrapping_add(32u64);
				v82 = (((v81 as u64)) as *const u32).read_unaligned();
				if ((v82 >= v80)) {
					v94 = false;
					break 'b9;
				} else {
					v86 = 16u32.wrapping_mul(v82);
					(((v81 as u64)) as *mut u32).write_unaligned(v86);
					v88 = v34.wrapping_add(36u64);
					v89 = (((v88 as u64)) as *const u32).read_unaligned();
					(((v88 as u64)) as *mut u32).write_unaligned(((v89 ^ 1u32)));
					v92 = (v86 < v80);
					v94 = v92;
					break 'b9;
				}
			}
			if v64 {
				v53 = v64;
				break 'b3;
			} else {
				v53 = v94;
				break 'b3;
			}
		}
	}
	return v53;
}

/// `delta_instance`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4caff4591b38563f(cx: &Cx, fp: *mut u8, k: R<1>, a1: R<2>, a2: u32) -> R<1> {
	let a0: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let mut v4: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: u32;
	let mut v48: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v58: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v56: R<1>;
	'b5: {
		v4 = k;
		v14 = (l64(a1)[first(&v4) & 15] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = any(&v17);
		if v18 {
			v20 = add64(a1, splat64(8u64 as u64));
			v21 = lda_u32(v20, v4);
			v28 = add64(splat64(a0 as u64), mul64(cat_w(mul_r(v21, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v29 = lda_u32(a1, v4);
			v34 = add64(add64(v28, mul64(cat_w(mul_r(v29, splat(36u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(12u64 as u64));
			v35 = lda_u32(v20, v4);
			v39 = lda_u32_o(add64(v34, mul64(cat_w(v35, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v4);
			v41 = cge_r(splat(a2 as u32), v39);
			v42 = and_r(v4, v41);
			v43 = bic_r(v4, v42);
			v44 = any(&v43);
			if v44 {
				(v52, v53) = (v43, splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v54 = any(&v52);
						if v54 {
							v58 = add_r(v53, splat(1u32 as u32));
							v62 = lda_u32(add64(v34, mul64(cat_w(v58, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v52);
							v64 = cle_r(v62, splat(a2 as u32));
							v65 = and_r(v52, v64);
							v66 = any(&v65);
							if v66 {
								v69 = bsl_r(v65, v58, v53);
								v70 = bic_r(v65, v42);
								(v52, v53) = (v70, v69);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					v56 = bsl_r(v43, v53, splat(4294967295u32 as u32));
					v48 = v56;
					break 'b5;
				}
			} else {
				v48 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v46 = i824a2e384a4f56f1(cx, fp.wrapping_add(0), v4, v14, a2);
			v48 = splat(v46 as u32);
			break 'b5;
		}
	}
	return v48;
}

/// `k0_reindex`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d1cd55cf9408ee5(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32) {
	let mut v6: R<1>;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u32;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: u32;
	let mut v46: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v52: R<1>;
	let mut v56: u64;
	let mut v66: u32;
	let mut v67: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v95: u32;
	let mut v103: u32;
	let mut v107: u32;
	let mut v118: u32;
	let mut v128: u32;
	let mut v132: u32;
	let mut v133: u32;
	let mut v135: u32;
	let mut v138: u32;
	let mut v140: u32;
	v6 = k;
	v23 = a0.wrapping_add(352u64);
	v24 = (((v23 as u64)) as *const u64).read_unaligned();
	v26 = 384u32.wrapping_add(((v24 as u32)));
	(v28, v29) = (v6, a2);
	'l1: loop {
		'b6: {
			v30 = any(&v28);
			if v30 {
				v39 = clt_r(v29, splat(a1 as u32));
				v40 = and_r(v28, v39);
				v41 = any(&v40);
				if v41 {
					v44 = v26.wrapping_add(32u32);
					v46 = add_r(splat(v44 as u32), mul_r(splat(4u32 as u32), v29));
					{ let i = words1(v46); stj_u32(v40, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					if v41 {
						v52 = add_r(v29, splat(a3 as u32));
						(v28, v29) = (v40, v52);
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
		'b13: {
			v34 = ceq_r(a2, splat(0u32 as u32));
			v35 = and_r(v6, v34);
			v36 = any(&v35);
			if v36 {
				'b15: {
					v56 = a0.wrapping_add(((v26 as u64)));
					(((v56 as u64)) as *mut u32).write_unaligned(0u32);
					(((a0.wrapping_add(((v26.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(5u32);
					if v36 {
						v66 = 0u32;
						'l14: loop {
							v67 = v56.wrapping_add(8u64);
							(((v67.wrapping_add(((2u32.wrapping_mul(v66) as u64))) as u64)) as *mut u16).write_unaligned(0u16);
							if v36 {
								v95 = v66.wrapping_add(1u32);
								if v36 {
									if ((v95 < 4u32)) {
										v66 = v95;
										continue 'l14;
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
					} else {
						break 'b15;
					}
				}
				(((a0.wrapping_add(((v26.wrapping_add(24u32) as u64))) as u64)) as *mut u32).write_unaligned(a1);
				(((a0.wrapping_add(((v26.wrapping_add(28u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
				v81 = v26.wrapping_add(32u32);
				(((v23 as u64)) as *mut u64).write_unaligned(((v81.wrapping_add(4u32.wrapping_mul(a1)).wrapping_sub(384u32) as u64)));
				v87 = a0.wrapping_add(360u64);
				(((v87 as u64)) as *mut u64).write_unaligned(((v26 as u64)));
				(((a0.wrapping_add(368u64) as u64)) as *mut u64).write_unaligned(0u64);
				if v36 {
					if ((384u32 < v26)) {
						v103 = 384u32;
						'l26: loop {
							'b31: {
								v107 = (((a0.wrapping_add(((v103.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
								if ((v107 <= 4u32)) {
									v118 = (((a0.wrapping_add(((v103 as u64))) as u64)) as *const u32).read_unaligned();
									if ((v118 != 4294967295u32)) {
										iaebbcc477d1c5a94(cx, fp.wrapping_add(2048), v35, a0, v103);
										break 'b31;
									} else {
										break 'b31;
									}
								} else {
									break 'b31;
								}
							}
							if v36 {
								v128 = (((a0.wrapping_add(((v103.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
								v132 = (((a0.wrapping_add(((v103.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
								v133 = v103.wrapping_add(32u32);
								v135 = 4u32.wrapping_mul(v128).wrapping_add(7u32);
								v138 = v133.wrapping_add(((v135 & ((!7u32)))));
								v140 = v138.wrapping_add(8u32.wrapping_mul(v132));
								if v36 {
									if ((v140 < v26)) {
										v103 = v140;
										continue 'l26;
									} else {
										break 'b13;
									}
								} else {
									break 'b13;
								}
							} else {
								break 'b13;
							}
						}
					} else {
						break 'b13;
					}
				} else {
					break 'b13;
				}
			} else {
				break 'b13;
			}
		}
		return ;
	}
}


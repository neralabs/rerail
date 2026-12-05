//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `ch_projects`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i685a4db45d455737(cx: Cx, k: R<1>, a0: u64, a1: u32) -> bool {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v14: bool;
	let mut v18: u32;
	let mut v19: u32;
	let mut v20: bool;
	let mut v22: u32;
	let mut v23: u32;
	let mut v34: u32;
	let mut v27: u32;
	let mut v31: u32;
	let mut v32: bool;
	let mut v38: u32;
	let mut v42: u32;
	let mut v50: u32;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v53: u32;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v57: u32;
	let mut v62: R<1>;
	let mut v67: u32;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v73: u32;
	let mut v76: u32;
	let mut v84: u32;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v96: bool;
	let mut v172: u32;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v114: bool;
	let mut v164: u32;
	let mut v98: u32;
	let mut v108: bool;
	let mut v102: u32;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v121: u32;
	let mut v125: u32;
	let mut v126: bool;
	let mut v129: bool;
	let mut v160: bool;
	let mut v161: R<1>;
	let mut v134: u32;
	let mut v138: u32;
	let mut v139: bool;
	let mut v142: bool;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v146: u32;
	let mut v149: bool;
	let mut v153: bool;
	let mut v156: bool;
	'b4: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v14 = false;
		v18 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		v19 = a1.wrapping_add(48u32);
		v20 = (0u32 < v18);
		if v20 {
			(v22, v23) = (v19, 0u32);
			'l3: loop {
				v27 = (((a0.wrapping_add(((v22.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
				v31 = v22.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v27))));
				v32 = any(&v3);
				if v32 {
					v42 = v23.wrapping_add(1u32);
					if v32 {
						if ((v42 < v18)) {
							(v22, v23) = (v31, v42);
							continue 'l3;
						} else {
							v34 = v31;
							break 'b4;
						}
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
			v34 = v19;
			break 'b4;
		}
	}
	'b12: {
		v38 = (((a0.wrapping_add(((v34.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		if v20 {
			(v50, v51, v52, v53) = (v19, v10, v14, 0u32);
			'l11: loop {
				'b18: {
					v57 = (((a0.wrapping_add(((v50.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					if ((0u32 < v57)) {
						(v67, v68, v69) = (0u32, v51, v52);
						'l17: loop {
							'b23: {
								v73 = v50.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v67))));
								v76 = (((a0.wrapping_add(((v73 as u64))) as u64)) as *const u32).read_unaligned();
								if ((v76 != 1u32)) {
									(v90, v91) = (v68, v69);
									break 'b23;
								} else {
									'b30: {
										v96 = (0u32 < v38);
										if v96 {
											v114 = true;
											break 'b30;
										} else {
											v114 = v96;
											break 'b30;
										}
									}
									'b40: {
										if v114 {
											v98 = 0u32;
											'l39: loop {
												'b45: {
													v102 = v34.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v98))));
													v105 = (((a0.wrapping_add(((v102 as u64))) as u64)) as *const u32).read_unaligned();
													v106 = (v105 == 2u32);
													if v106 {
														v121 = (((a0.wrapping_add(((v102.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
														v125 = (((a0.wrapping_add(((v73.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
														v126 = (v121 == v125);
														v129 = v126;
														break 'b45;
													} else {
														v129 = v106;
														break 'b45;
													}
												}
												'b48: {
													if v129 {
														v134 = (((a0.wrapping_add(((v102.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
														v138 = (((a0.wrapping_add(((v73.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
														v139 = (v134 == v138);
														v142 = v139;
														break 'b48;
													} else {
														v142 = v129;
														break 'b48;
													}
												}
												v143 = bic_r(v3, v68);
												v144 = any(&v143);
												if v144 {
													v146 = v98.wrapping_add(1u32);
													if v144 {
														'b55: {
															v149 = (v146 < v38);
															if v149 {
																v153 = if any(&v143) { ((!v142)) } else { v149 };
																v156 = v153;
																break 'b55;
															} else {
																v156 = v149;
																break 'b55;
															}
														}
														if v156 {
															v98 = v146;
															continue 'l39;
														} else {
															v108 = v142;
															break 'b40;
														}
													} else {
														v108 = v142;
														break 'b40;
													}
												} else {
													v108 = v142;
													break 'b40;
												}
											}
										} else {
											v108 = false;
											break 'b40;
										}
									}
									v109 = bic_r(v3, v68);
									if ((!v108)) {
										v160 = if any(&v109) { true } else { v69 };
										v161 = orr_r(v68, v109);
										(v90, v91) = (v161, v160);
										break 'b23;
									} else {
										(v90, v91) = (v68, v69);
										break 'b23;
									}
								}
							}
							v92 = bic_r(v3, v90);
							v93 = any(&v92);
							if v93 {
								v164 = v67.wrapping_add(1u32);
								if v93 {
									if ((v164 < v57)) {
										(v67, v68, v69) = (v164, v90, v91);
										continue 'l17;
									} else {
										(v79, v80) = (v90, v91);
										break 'b18;
									}
								} else {
									(v79, v80) = (v90, v91);
									break 'b18;
								}
							} else {
								(v79, v80) = (v90, v91);
								break 'b18;
							}
						}
					} else {
						(v79, v80) = (v51, v52);
						break 'b18;
					}
				}
				v84 = v50.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v57))));
				v85 = bic_r(v3, v79);
				v86 = any(&v85);
				if v86 {
					v172 = v53.wrapping_add(1u32);
					if v86 {
						if ((v172 < v18)) {
							(v50, v51, v52, v53) = (v84, v79, v80, v172);
							continue 'l11;
						} else {
							(v60, v61) = (v79, v80);
							break 'b12;
						}
					} else {
						(v60, v61) = (v79, v80);
						break 'b12;
					}
				} else {
					(v60, v61) = (v79, v80);
					break 'b12;
				}
			}
		} else {
			(v60, v61) = (v10, v14);
			break 'b12;
		}
	}
	v62 = bic_r(v3, v60);
	return (if any(&v62) { false } else { v61 });
}

/// `consolidate_enc_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6863dd5800a35d8d(cx: Cx) {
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
	iaff017e1eddf9788(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_stats_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68a9448d6600eb15(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<1>;
	let mut v8: u64;
	let mut v9: u64;
	let mut v11: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v59: u32;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v41: u64;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: u64;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u32;
	let mut v57: u32;
	'b3: {
		v2 = k;
		v8 = (cx.fp as u64).wrapping_add(7424);
		v9 = (cx.fp as u64).wrapping_add(14080);
		ifaee0b159121348e(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, a0, a1, a2, false);
		v11 = (cx.fp as u64).wrapping_add(54272);
		core::ptr::copy((v11 as u64) as *const u8, (v9 as u64) as *mut u8, 208);
		core::ptr::copy((v9 as u64) as *const u8, (v8 as u64) as *mut u8, 208);
		v14 = (cx.fp as u64).wrapping_add(20736);
		v15 = a1.wrapping_add(4u64);
		v16 = (((v15 as u64)) as *const u32).read_unaligned();
		v17 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, a0, v16);
		v18 = (cx.fp as u64).wrapping_add(7628);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = (cx.fp as u64).wrapping_add(22784);
		i437e28fc70514193(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, v17, v19);
		v22 = (cx.fp as u64).wrapping_add(37888);
		core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		core::ptr::copy((v20 as u64) as *const u8, (v14 as u64) as *mut u8, 64);
		v25 = (((v15 as u64)) as *const u32).read_unaligned();
		v26 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, a0, v25);
		v27 = (cx.fp as u64).wrapping_add(34816);
		core::ptr::copy((v14 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
		v29 = (((v27 as u64)) as *const u64).read_unaligned();
		v31 = (((v29.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v31 != 0u32)) {
			v59 = 0u32;
			break 'b3;
		} else {
			v35 = (cx.fp as u64).wrapping_add(25088);
			ie6ced5f89744d6ed(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, v8, v26);
			v37 = (cx.fp as u64).wrapping_add(58880);
			core::ptr::copy((v37 as u64) as *const u8, (v35 as u64) as *mut u8, 280);
			v39 = (cx.fp as u64).wrapping_add(34816);
			core::ptr::copy((v35 as u64) as *const u8, (v39 as u64) as *mut u8, 280);
			v41 = (cx.fp as u64).wrapping_add(34828);
			v42 = (((v41 as u64)) as *const u32).read_unaligned();
			v43 = (cx.fp as u64).wrapping_add(34840);
			v44 = (((v43 as u64)) as *const u32).read_unaligned();
			v45 = v42.wrapping_mul(v44);
			v46 = (cx.fp as u64).wrapping_add(34832);
			v47 = (((v46 as u64)) as *const u32).read_unaligned();
			v48 = (cx.fp as u64).wrapping_add(34844);
			v49 = (((v48 as u64)) as *const u32).read_unaligned();
			v51 = v45.wrapping_add(v47.wrapping_mul(v49));
			v52 = (cx.fp as u64).wrapping_add(34836);
			v53 = (((v52 as u64)) as *const u32).read_unaligned();
			v54 = (cx.fp as u64).wrapping_add(34848);
			v55 = (((v54 as u64)) as *const u32).read_unaligned();
			v57 = v51.wrapping_add(v53.wrapping_mul(v55));
			v59 = v57;
			break 'b3;
		}
	}
	return v59;
}

/// `reach`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68b3ddff28543154(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v15: u32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	'b3: {
		v3 = k;
		v15 = (((a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v18 = ge64(splat64(((v15 as u64)) as u64), a2);
		v19 = and_r(v3, v18);
		v20 = bic_r(v3, v19);
		v21 = any(&v20);
		if v21 {
			v26 = a0.wrapping_add((((30u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
			v28 = lt64(splat64(4294967295u64 as u64), a2);
			v29 = bic_r(v20, v28);
			{ let b = bits(&v20); let xs = words1(bsl_r(v29, (lo::<1, 2>(a2)), splat(4294967295u32 as u32))); let mut t = 0u32; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v26 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
			(((a0.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
			v35 = bsl_r(v20, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
			v38 = v35;
			break 'b3;
		} else {
			v38 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v38;
}

/// `chains_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68ce0a5cb2788c5c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v59: u32;
	let mut v61: u32;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v69: u32;
	let mut v73: u32;
	let mut v77: u64;
	let mut v80: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v91: R<1>;
	let mut v96: u32;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u32;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v156: u32;
	let mut v160: u32;
	let mut v164: u32;
	let mut v166: R<1>;
	let mut v169: u32;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v198: bool;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v185: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v193: u32;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v202: u32;
	let mut v203: u32;
	let mut v204: u32;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v211: R<1>;
	let mut v213: R<1>;
	let mut v215: u64;
	let mut v216: bool;
	let mut v235: R<1>;
	let mut v236: u32;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v296: R<1>;
	let mut v297: u32;
	let mut v248: u32;
	let mut v250: u64;
	let mut v251: u32;
	let mut v255: u32;
	let mut v259: R<1>;
	let mut v260: u32;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v298: bool;
	let mut v263: bool;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v277: R<1>;
	let mut v282: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v333: u32;
	let mut v290: u32;
	let mut v293: u32;
	v13 = k;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (cx.fp as u64).wrapping_add(7936);
	v64 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v66 = (cx.fp as u64).wrapping_add(42496);
	core::ptr::copy((v66 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	core::ptr::copy((v64 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v69 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v13, a5, a3, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v73 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v13, a5, a3, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v91 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(16u32) as u32), a28);
			v96 = (((v87.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v91, splat(v96 as u32));
			v98 = v97;
			v99 = bic_r(v13, v98);
			v100 = any(&v99);
			if v100 {
				'b8: {
					v103 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v104 = (v103 != 0u32);
					if v104 {
						v119 = splat(if v104 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v115 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v117 = bsl_r(v99, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
						v119 = v117;
						break 'b8;
					}
				}
				v120 = bsl_r(v99, v119, v97);
				v107 = v120;
				break 'b7;
			} else {
				v107 = v97;
				break 'b7;
			}
		}
		v108 = v107;
		v109 = and_r(v13, v108);
		v110 = bic_r(v13, v109);
		v111 = any(&v110);
		if v111 {
			v123 = cne_r(v91, splat(0u32 as u32));
			v124 = and_r(v110, v123);
			v125 = orr_r(v109, v124);
			v126 = bic_r(v110, v125);
			v127 = any(&v126);
			if v127 {
				v131 = (((v77.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v132 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v126, v63, v131);
				v133 = i8354de59e8e16fa5(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v126, v63, v80);
				(v136, v137, v138, v139, v140, v141) = (v126, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v142 = any(&v136);
						if v142 {
							v150 = splat(if ((v137 < v133)) { u32::MAX } else { 0 });
							v151 = and_r(v136, v150);
							v152 = any(&v151);
							if v152 {
								'b22: {
									v156 = 1200u32.wrapping_add(16u32.wrapping_mul(v137));
									v160 = (((v132.wrapping_add(((v156.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
									v164 = (((v132.wrapping_add(((v156.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
									v166 = bsl_r(v151, add_r(v138, splat(v160 as u32)), v138);
									v169 = (((v132.wrapping_add(((v156 as u64))) as u64)) as *const u32).read_unaligned();
									v172 = bsl_r(v151, add_r(v139, splat(v160.wrapping_mul(v169) as u32)), v139);
									v173 = (v160 > 0u32);
									if v173 {
										v178 = bsl_r(v151, cgt_r(splat(((v164 & 65535u32)) as u32), v140), splat(if v173 { u32::MAX } else { 0 }));
										v181 = v178;
										break 'b22;
									} else {
										v181 = splat(if v173 { u32::MAX } else { 0 });
										break 'b22;
									}
								}
								v182 = v181;
								v183 = and_r(v151, v182);
								v185 = bsl_r(v183, splat(((v164 & 65535u32)) as u32), v140);
								v189 = bsl_r(v151, add_r(v141, splat(v160.wrapping_mul(v164.wrapping_shr(16u32 as u32)) as u32)), v141);
								v190 = bic_r(v151, v125);
								v191 = any(&v190);
								if v191 {
									v193 = v137.wrapping_add(1u32);
									(v136, v137, v138, v139, v140, v141) = (v190, v193, v166, v172, v185, v189);
									continue 'l13;
								} else {
									(v144, v145, v146, v147) = (v189, v166, v172, v185);
									break 'b18;
								}
							} else {
								(v144, v145, v146, v147) = (v141, v138, v139, v140);
								break 'b18;
							}
						} else {
							(v144, v145, v146, v147) = (v141, v138, v139, v140);
							break 'b18;
						}
					}
					(v196, v197) = (v126, splat(16u32 as u32));
					'l21: loop {
						'b29: {
							v198 = any(&v196);
							if v198 {
								v221 = clt_r(v197, mul_r(splat(2u32 as u32), v144));
								v222 = and_r(v196, v221);
								v223 = any(&v222);
								if v223 {
									v227 = bsl_r(v222, mul_r(v197, splat(2u32 as u32)), v197);
									v228 = bic_r(v222, v125);
									(v196, v197) = (v228, v227);
									continue 'l21;
								} else {
									break 'b29;
								}
							} else {
								break 'b29;
							}
						}
						v202 = 1200u32.wrapping_add(16u32.wrapping_mul(v133)).wrapping_add(7u32);
						v203 = (!7u32);
						v204 = (v202 & v203);
						v206 = add_r(splat(v204 as u32), mul_r(splat(8u32 as u32), v197));
						v207 = mul_r(splat(4u32 as u32), v145);
						v208 = add_r(v206, v207);
						v211 = and_r(add_r(add_r(v208, v207), splat(7u32 as u32)), splat(v203 as u32));
						v213 = add_r(v211, mul_r(splat(4u32 as u32), v146));
						v215 = (l64(cat_w(v213, R([vdupq_n_u32(0); 1])))[first(&v126) & 15] as u64);
						v216 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v126, v88, 10u32, v215);
						if ((!v216)) {
							return ;
						} else {
							if v127 {
								(v235, v236, v237, v238) = (v126, 0u32, splat(0u32 as u32), v211);
								'l34: loop {
									'b39: {
										v239 = any(&v235);
										if v239 {
											v242 = splat(if ((v236 < v133)) { u32::MAX } else { 0 });
											v243 = and_r(v235, v242);
											v244 = any(&v243);
											if v244 {
												v248 = 1200u32.wrapping_add(16u32.wrapping_mul(v236));
												v250 = v132.wrapping_add(((v248 as u64)));
												v251 = (((v250 as u64)) as *const u32).read_unaligned();
												v255 = (((v132.wrapping_add(((v248.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
												(((v250 as u64)) as *mut u32).write_unaligned((words1(v237)[last(&v243)] as u32));
												(v259, v260, v261, v262) = (v243, 0u32, v237, v238);
												'l40: loop {
													'b50: {
														v263 = any(&v259);
														if v263 {
															v271 = splat(if ((v260 < v255)) { u32::MAX } else { 0 });
															v272 = and_r(v259, v271);
															v273 = any(&v272);
															if v273 {
																v277 = add_r(v206, mul_r(splat(4u32 as u32), v261));
																{ let i = words1(v277); stj_u32(v272, v262, |j| ((0u64.wrapping_add((v132 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																v282 = bsl_r(v272, add_r(v261, splat(1u32 as u32)), v261);
																v285 = bsl_r(v272, add_r(v262, splat(4u32.wrapping_mul(v251) as u32)), v262);
																v286 = bic_r(v272, v125);
																v287 = any(&v286);
																if v287 {
																	v290 = v260.wrapping_add(1u32);
																	(v259, v260, v261, v262) = (v286, v290, v282, v285);
																	continue 'l40;
																} else {
																	(v265, v266) = (v282, v285);
																	break 'b50;
																}
															} else {
																(v265, v266) = (v261, v262);
																break 'b50;
															}
														} else {
															(v265, v266) = (v261, v262);
															break 'b50;
														}
													}
													v267 = bic_r(v243, v125);
													v268 = any(&v267);
													if v268 {
														v293 = v236.wrapping_add(1u32);
														(v235, v236, v237, v238) = (v267, v293, v265, v266);
														continue 'l34;
													} else {
														(v296, v297) = (v126, 0u32);
														break 'b39;
													}
												}
											} else {
												(v296, v297) = (v126, 0u32);
												break 'b39;
											}
										} else {
											(v296, v297) = (v126, 0u32);
											break 'b39;
										}
									}
									'l39: loop {
										'b47: {
											v298 = any(&v296);
											if v298 {
												v319 = clt_r(splat(v297 as u32), mul_r(splat(2u32 as u32), v197));
												v320 = and_r(v296, v319);
												v321 = any(&v320);
												if v321 {
													(((v132.wrapping_add(((v204.wrapping_add(4u32.wrapping_mul(v297)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
													v329 = bic_r(v320, v125);
													v330 = any(&v329);
													if v330 {
														v333 = v297.wrapping_add(1u32);
														(v296, v297) = (v329, v333);
														continue 'l39;
													} else {
														break 'b47;
													}
												} else {
													break 'b47;
												}
											} else {
												break 'b47;
											}
										}
										(((v132.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(v133);
										(((v132.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned((words1(v145)[last(&v126)] as u32));
										(((v132.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned((words1(v147)[last(&v126)] as u32));
										(((v132.wrapping_add(480u64) as u64)) as *mut u32).write_unaligned((words1(v197)[last(&v126)] as u32));
										(((v132.wrapping_add(484u64) as u64)) as *mut u32).write_unaligned(v204);
										(((v132.wrapping_add(488u64) as u64)) as *mut u32).write_unaligned((words1(v206)[last(&v126)] as u32));
										(((v132.wrapping_add(504u64) as u64)) as *mut u32).write_unaligned((words1(v208)[last(&v126)] as u32));
										(((v132.wrapping_add(492u64) as u64)) as *mut u32).write_unaligned((words1(v213)[last(&v126)] as u32));
										return ;
									}
								}
							} else {
								return ;
							}
						}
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

/// `wave_source_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68d127cbc305165f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v68: u32;
	let mut v72: u32;
	let mut v76: u64;
	let mut v79: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v90: R<1>;
	let mut v95: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v140: u32;
	let mut v143: R<1>;
	let mut v144: u32;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v161: u32;
	let mut v168: u32;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v178: bool;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v201: u32;
	let mut v189: R<1>;
	let mut v193: R<1>;
	let mut v195: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v212: u32;
	let mut v207: u32;
	let mut v208: u64;
	let mut v210: u32;
	let mut v197: u32;
	let mut v213: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v217: u32;
	let mut v218: u32;
	let mut v223: u64;
	let mut v224: bool;
	let mut v233: u64;
	let mut v234: bool;
	let mut v241: u32;
	let mut v242: u64;
	let mut v243: u32;
	let mut v244: u64;
	let mut v246: u32;
	let mut v247: u64;
	let mut v250: R<1>;
	let mut v251: u32;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v265: u64;
	let mut v266: u32;
	let mut v273: u32;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v283: bool;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v328: u64;
	let mut v329: R<2>;
	let mut v330: u64;
	let mut v333: u64;
	let mut v334: R<2>;
	let mut v335: u64;
	let mut v291: u32;
	let mut v297: u64;
	let mut v302: R<1>;
	let mut v304: u32;
	let mut v310: u64;
	let mut v315: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v317: u32;
	v13 = k;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (cx.fp as u64).wrapping_add(7936);
	v63 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v65 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v65 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	core::ptr::copy((v63 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v68 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v72 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v60) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v90 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(16u32) as u32), a28);
			v95 = (((v86.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v90, splat(v95 as u32));
			v97 = v96;
			v98 = bic_r(v13, v97);
			v99 = any(&v98);
			if v99 {
				'b8: {
					v102 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v103 = (v102 != 0u32);
					if v103 {
						v118 = splat(if v103 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v116 = bsl_r(v98, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
						v118 = v116;
						break 'b8;
					}
				}
				v119 = bsl_r(v98, v118, v96);
				v106 = v119;
				break 'b7;
			} else {
				v106 = v96;
				break 'b7;
			}
		}
		v107 = v106;
		v108 = and_r(v13, v107);
		v109 = bic_r(v13, v108);
		v110 = any(&v109);
		if v110 {
			v122 = cne_r(v90, splat(0u32 as u32));
			v123 = and_r(v109, v122);
			v124 = orr_r(v108, v123);
			v125 = bic_r(v109, v124);
			v126 = any(&v125);
			if v126 {
				v130 = (((v76.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v131 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v130);
				v133 = (((v76.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v134 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v133);
				v136 = (((v134.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v138 = (((v131.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
				v139 = 4u32.wrapping_add(v138);
				v140 = (((v79 as u64)) as *const u32).read_unaligned();
				(v143, v144, v145, v146, v147) = (v125, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v148 = any(&v143);
						if v148 {
							v155 = splat(if ((v144 < v136)) { u32::MAX } else { 0 });
							v156 = and_r(v143, v155);
							v157 = any(&v156);
							if v157 {
								'b25: {
									v161 = (((v134.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v168 = (((v134.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v161.wrapping_mul(v144).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
									v171 = splat(if ((v168.wrapping_shr(28u32 as u32) != 1u32)) { u32::MAX } else { 0 });
									v172 = and_r(v156, v171);
									v173 = bic_r(v156, v172);
									v174 = bic_r(v173, v124);
									v175 = any(&v174);
									if v175 {
										v178 = i83989d6e7c58ca01(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v174, v131, v134, v144, v140);
										if v178 {
											v189 = bsl_r(v174, add_r(v145, splat(((v168 & 268435455u32)) as u32)), v145);
											(v181, v182, v183) = (v189, v146, v147);
											break 'b25;
										} else {
											v193 = bsl_r(v174, add_r(v146, splat(((v168 & 268435455u32)) as u32)), v146);
											v195 = bsl_r(v174, add_r(v147, splat(1u32 as u32)), v147);
											(v181, v182, v183) = (v145, v193, v195);
											break 'b25;
										}
									} else {
										(v181, v182, v183) = (v145, v146, v147);
										break 'b25;
									}
								}
								v184 = bic_r(v156, v124);
								v185 = any(&v184);
								if v185 {
									v197 = v144.wrapping_add(1u32);
									(v143, v144, v145, v146, v147) = (v184, v197, v181, v182, v183);
									continue 'l13;
								} else {
									(v150, v151, v152) = (v182, v181, v183);
									break 'b18;
								}
							} else {
								(v150, v151, v152) = (v146, v145, v147);
								break 'b18;
							}
						} else {
							(v150, v151, v152) = (v146, v145, v147);
							break 'b18;
						}
					}
					if v126 {
						'b30: {
							v201 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							if ((v201 != 0u32)) {
								v212 = 0u32;
								break 'b30;
							} else {
								v207 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v208 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v207);
								v210 = (((v208.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v212 = v210;
								break 'b30;
							}
						}
						v213 = v76.wrapping_add(28u64);
						v214 = (((v213 as u64)) as *const u32).read_unaligned();
						v215 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v214);
						v217 = (((v215.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v218 = 4u32.wrapping_mul(v139);
						v223 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v218 as u32), add_r(splat(v212 as u32), v150))), R([vdupq_n_u32(0); 1])))[first(&v125) & 15] as u64);
						v224 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v87, 4u32, v223);
						if ((!v224)) {
							return ;
						} else {
							if v126 {
								v233 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v218 as u32), add_r(splat(v217 as u32), v151))), R([vdupq_n_u32(0); 1])))[first(&v125) & 15] as u64);
								v234 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v87, 7u32, v233);
								if ((!v234)) {
									return ;
								} else {
									if v126 {
										v241 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
										v242 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v241);
										v243 = (((v213 as u64)) as *const u32).read_unaligned();
										v244 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v243);
										v246 = (((v76.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
										v247 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v246);
										(v250, v251, v252, v253) = (v125, 0u32, splat(v217 as u32), splat(v212 as u32));
										'l39: loop {
											'b44: {
												v254 = any(&v250);
												if v254 {
													v260 = splat(if ((v251 < v136)) { u32::MAX } else { 0 });
													v261 = and_r(v250, v260);
													v262 = any(&v261);
													if v262 {
														'b51: {
															v265 = v134.wrapping_add(324u64);
															v266 = (((v265 as u64)) as *const u32).read_unaligned();
															v273 = (((v134.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v266.wrapping_mul(v251).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
															v276 = splat(if ((v273.wrapping_shr(28u32 as u32) != 1u32)) { u32::MAX } else { 0 });
															v277 = and_r(v261, v276);
															v278 = bic_r(v261, v277);
															v279 = bic_r(v278, v124);
															v280 = any(&v279);
															if v280 {
																v283 = i83989d6e7c58ca01(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v279, v131, v134, v251, v140);
																if v283 {
																	v291 = (((v265 as u64)) as *const u32).read_unaligned();
																	v297 = v134.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v291.wrapping_mul(v251).wrapping_add(3u32))) as u64)));
																	(((v297 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(268435456u32 as u32), v252))[last(&v279)] as u32));
																	v302 = bsl_r(v279, add_r(v252, splat(((v273 & 268435455u32)) as u32)), v252);
																	(v286, v287) = (v302, v253);
																	break 'b51;
																} else {
																	v304 = (((v265 as u64)) as *const u32).read_unaligned();
																	v310 = v134.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v304.wrapping_mul(v251).wrapping_add(3u32))) as u64)));
																	(((v310 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(268435456u32 as u32), v253))[last(&v279)] as u32));
																	v315 = bsl_r(v279, add_r(v253, splat(((v273 & 268435455u32)) as u32)), v253);
																	(v286, v287) = (v252, v315);
																	break 'b51;
																}
															} else {
																(v286, v287) = (v252, v253);
																break 'b51;
															}
														}
														v288 = bic_r(v261, v124);
														v289 = any(&v288);
														if v289 {
															v317 = v251.wrapping_add(1u32);
															(v250, v251, v252, v253) = (v288, v317, v286, v287);
															continue 'l39;
														} else {
															(v256, v257) = (v287, v286);
															break 'b44;
														}
													} else {
														(v256, v257) = (v253, v252);
														break 'b44;
													}
												} else {
													(v256, v257) = (v253, v252);
													break 'b44;
												}
											}
											if v126 {
												(((v242.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v256)[last(&v125)] as u32));
												(((v242.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v139);
												(((v244.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v257)[last(&v125)] as u32));
												(((v244.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v139);
												v328 = v247.wrapping_add(336u64);
												v329 = cat_w(v152, R([vdupq_n_u32(0); 1]));
												v330 = (((v328 as u64)) as *const u64).read_unaligned();
												(((v328 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v330 as u64), v329))[last(&v125)] as u64));
												v333 = v247.wrapping_add(328u64);
												v334 = cat_w(v150, R([vdupq_n_u32(0); 1]));
												v335 = (((v333 as u64)) as *const u64).read_unaligned();
												(((v333 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v335 as u64), v334))[last(&v125)] as u64));
												return ;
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

/// `phase_enc`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68ef5b35b6833afc(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v6: R<1>;
	let mut v18: i64;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v64: R<2>;
	let mut v68: R<2>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v99: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<1>;
	let mut v106: R<2>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v121: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v139: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v155: R<1>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v152: R<2>;
	let mut v163: R<1>;
	let mut v164: u32;
	let mut v161: R<2>;
	let mut v165: bool;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v173: R<2>;
	let mut v174: u64;
	let mut v175: u64;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<1>;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: i64;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v201: R<2>;
	let mut v204: R<2>;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v211: u64;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v225: bool;
	let mut v218: u32;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v227: R<1>;
	let mut v235: R<2>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v379: R<1>;
	let mut v380: u32;
	let mut v247: R<2>;
	let mut v248: R<1>;
	let mut v250: R<2>;
	let mut v253: R<2>;
	let mut v381: bool;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v265: R<1>;
	let mut v267: R<1>;
	let mut v268: u32;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: bool;
	let mut v269: bool;
	let mut v389: R<2>;
	let mut v391: R<2>;
	let mut v392: R<1>;
	let mut v393: R<2>;
	let mut v394: R<1>;
	let mut v400: R<1>;
	let mut v401: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: u64;
	let mut v406: u64;
	let mut v408: R<2>;
	let mut v410: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v416: R<2>;
	let mut v418: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v424: R<2>;
	let mut v426: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v432: R<2>;
	let mut v434: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v440: R<2>;
	let mut v442: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v448: R<2>;
	let mut v450: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: u64;
	let mut v457: R<1>;
	let mut v458: bool;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v461: R<1>;
	let mut v464: R<1>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: u64;
	let mut v284: u64;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<2>;
	let mut v302: R<2>;
	let mut v303: u64;
	let mut v304: R<2>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v329: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v352: R<2>;
	let mut v354: R<2>;
	let mut v357: R<2>;
	let mut v361: R<2>;
	let mut v363: R<2>;
	let mut v365: R<2>;
	let mut v367: R<2>;
	let mut v369: R<1>;
	let mut v370: bool;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v470: R<1>;
	let mut v471: bool;
	let mut v373: u32;
	let mut v376: R<1>;
	let mut v473: u32;
	v6 = k;
	v18 = 0i64;
	v31 = add64(a0, splat64(328u64 as u64));
	v32 = lda_u32(v31, v6);
	v33 = bsl_r(v6, { let w0 = words1(a1); let w1 = words1(v32); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v34 = lda_u32(v31, v6);
	v35 = bsl_r(v6, { let w0 = words1(a1); let w1 = words1(v34); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v36 = add64(a0, splat64(240u64 as u64));
	v38 = lda_u64(add64(a0, splat64(216u64 as u64)), v6);
	v39 = i7ba69dea52244dc6(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v6, v36, v38, v33);
	v41 = ceq_r(v39, splat(0u32 as u32));
	v42 = and_r(v6, v41);
	v43 = bic_r(v6, v42);
	v44 = any(&v43);
	if v44 {
		'b5: {
			v46 = fla((cx.fp as u64).wrapping_add(12288), 32);
			v48 = lda_u32(add64(a0, splat64(312u64 as u64)), v43);
			v50 = ceq_r(v48, splat(2u32 as u32));
			v51 = bic_r(v43, v50);
			v52 = mul_r(v35, splat(128u32 as u32));
			v54 = bsl_r(v51, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v52.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))));
			v55 = fla((cx.fp as u64).wrapping_add(13312), 32);
			v56 = (l64(v36)[first(&v43) & 15] as u64);
			v58 = eq64(v36, splat64(v56 as u64));
			v59 = bic_r(v43, v58);
			v60 = any(&v59);
			if v60 {
				i9acc581e0e096568(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v43, v36, v33, splat(0u32 as u32), v54);
				v64 = fla((cx.fp as u64).wrapping_add(41984), 32);
				cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(41984), &v43, 32);
				break 'b5;
			} else {
				ie3e77c476c3ba232(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v43, v56, v33, splat(0u32 as u32), v54);
				v68 = fla((cx.fp as u64).wrapping_add(41984), 32);
				cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(41984), &v43, 32);
				break 'b5;
			}
		}
		'b8: {
			cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(13312), &v43, 32);
			v72 = fla((cx.fp as u64).wrapping_add(12304), 32);
			v73 = ld_u32(((cx.fp as u64).wrapping_add(12304)) as *const u8, iota(0), 32);
			v74 = sub_r(v52, v73);
			v75 = fla((cx.fp as u64).wrapping_add(12308), 32);
			v76 = ld_u32(((cx.fp as u64).wrapping_add(12308)) as *const u8, iota(0), 32);
			v77 = add_r(v74, splat(128u32 as u32));
			v79 = clt_r(v76, v77);
			v80 = bic_r(v43, v79);
			v81 = bsl_r(v80, v77, v76);
			v82 = ceq_r(v39, splat(6u32 as u32));
			v83 = i5b3f258fccf1aef8(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v43, a0, v46, splat(0u32 as u32));
			v84 = fla((cx.fp as u64).wrapping_add(48128), 32);
			cpyb((cx.fp as u64).wrapping_add(48128), (cx.fp as u64).wrapping_add(12288), &v43, 32);
			v86 = v82;
			v87 = and_r(v43, v86);
			v88 = ld_u32(((cx.fp as u64).wrapping_add(48128)) as *const u8, iota(0), 32);
			v91 = and_r(v82, ceq_r(v88, splat(0u32 as u32)));
			v92 = and_r(v43, v91);
			v93 = bic_r(v43, v91);
			v94 = any(&v92);
			if v94 {
				v96 = fla((cx.fp as u64).wrapping_add(48144), 32);
				v97 = ld_u32(((cx.fp as u64).wrapping_add(48144)) as *const u8, iota(0), 32);
				v99 = ie8597f134a0d9c59(Cx { fp: cx.fp.wrapping_add(50176), ..cx }, v92, a0, add_r(v97, splat(0u32 as u32)), splat(0u32 as u32));
				v102 = v99;
				break 'b8;
			} else {
				v102 = splat64(v18 as u64);
				break 'b8;
			}
		}
		'b11: {
			v103 = bsl_w(v93, splat64((0i64 as i64) as u64), v102);
			v104 = ld_u32(((cx.fp as u64).wrapping_add(12308)) as *const u8, iota(0), 32);
			v106 = i5b3f258fccf1aef8(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v43, a0, v46, sub_r(v104, splat(1u32 as u32)));
			v107 = ld_u32(((cx.fp as u64).wrapping_add(12308)) as *const u8, iota(0), 32);
			v108 = sub_r(v107, splat(1u32 as u32));
			cpyb((cx.fp as u64).wrapping_add(48128), (cx.fp as u64).wrapping_add(12288), &v43, 32);
			v110 = ld_u32(((cx.fp as u64).wrapping_add(48128)) as *const u8, iota(0), 32);
			v113 = and_r(v82, ceq_r(v110, splat(0u32 as u32)));
			v114 = and_r(v43, v113);
			v115 = bic_r(v43, v113);
			v116 = any(&v114);
			if v116 {
				v118 = fla((cx.fp as u64).wrapping_add(48144), 32);
				v119 = ld_u32(((cx.fp as u64).wrapping_add(48144)) as *const u8, iota(0), 32);
				v121 = ie8597f134a0d9c59(Cx { fp: cx.fp.wrapping_add(50176), ..cx }, v114, a0, add_r(v119, v108), splat(0u32 as u32));
				v124 = v121;
				break 'b11;
			} else {
				v124 = splat64(v18 as u64);
				break 'b11;
			}
		}
		'b14: {
			v125 = bsl_w(v115, splat64((0i64 as i64) as u64), v124);
			v126 = cgt_r(v74, splat(0u32 as u32));
			v127 = v126;
			v128 = and_r(v43, v127);
			v129 = bic_r(v43, v127);
			v130 = any(&v128);
			if v130 {
				v133 = i5b3f258fccf1aef8(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v128, a0, v46, sub_r(v74, splat(1u32 as u32)));
				v136 = v133;
				break 'b14;
			} else {
				v136 = splat64(v18 as u64);
				break 'b14;
			}
		}
		'b19: {
			v137 = bsl_w(v129, splat64((0i64 as i64) as u64), v136);
			if v130 {
				'b20: {
					v139 = sub_r(v74, splat(1u32 as u32));
					cpyb((cx.fp as u64).wrapping_add(48128), (cx.fp as u64).wrapping_add(12288), &v128, 32);
					v141 = and_r(v128, v86);
					v142 = ld_u32(((cx.fp as u64).wrapping_add(48128)) as *const u8, iota(0), 32);
					v145 = and_r(v82, ceq_r(v142, splat(0u32 as u32)));
					v146 = and_r(v128, v145);
					v147 = bic_r(v128, v145);
					v148 = any(&v146);
					if v148 {
						v154 = fla((cx.fp as u64).wrapping_add(48144), 32);
						v155 = ld_u32(((cx.fp as u64).wrapping_add(48144)) as *const u8, iota(0), 32);
						v157 = ie8597f134a0d9c59(Cx { fp: cx.fp.wrapping_add(50176), ..cx }, v146, a0, add_r(v155, v139), splat(0u32 as u32));
						v160 = v157;
						break 'b20;
					} else {
						v160 = splat64(v18 as u64);
						break 'b20;
					}
				}
				v161 = bsl_w(v147, splat64((0i64 as i64) as u64), v160);
				v151 = v161;
				break 'b19;
			} else {
				v151 = splat64(v18 as u64);
				break 'b19;
			}
		}
		v152 = bsl_w(v129, splat64((0i64 as i64) as u64), v151);
		(v163, v164) = (v43, 0u32);
		'l21: loop {
			'b26: {
				v165 = any(&v163);
				if v165 {
					v168 = clt_r(splat(v164 as u32), v39);
					v169 = and_r(v163, v168);
					v170 = any(&v169);
					if v170 {
						v173 = fla((cx.fp as u64).wrapping_add(15104), 48);
						v174 = (v164 as u64);
						v175 = v174.wrapping_mul(8u64);
						v176 = add64(v173, splat64(v175 as u64));
						v177 = ib98cd0dd727bba00(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v169, v164, v83, v103);
						{ let i = words1(iota(0)); stj_u64(v169, v177, |j| (((cx.fp as u64).wrapping_add(15104).wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v179 = fla((cx.fp as u64).wrapping_add(16640), 48);
						v180 = add64(v179, splat64(v175 as u64));
						v181 = ld_u64(((cx.fp as u64).wrapping_add(15104).wrapping_add((v175 as u64))) as *const u8, iota(0), 48);
						v182 = ib98cd0dd727bba00(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v169, v164, v106, v125);
						v183 = ld_u32(((cx.fp as u64).wrapping_add(12308)) as *const u8, iota(0), 32);
						v184 = iba2cacf2db2db59c(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v169, v181, v182, v183);
						{ let i = words1(iota(0)); stj_u64(v169, v184, |j| (((cx.fp as u64).wrapping_add(16640).wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v186 = fla((cx.fp as u64).wrapping_add(18176), 48);
						{ let i = words1(iota(0)); stj_u64(v169, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(18176).wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v189 = fla((cx.fp as u64).wrapping_add(19712), 48);
						v190 = add64(v189, splat64(v175 as u64));
						v191 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
						{ let i = words1(iota(0)); stj_u64(v169, splat64(v191 as u64), |j| (((cx.fp as u64).wrapping_add(19712).wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v193 = fla((cx.fp as u64).wrapping_add(21248), 48);
						v194 = add64(v193, splat64(v175 as u64));
						v195 = ib98cd0dd727bba00(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v169, v164, v137, v152);
						{ let i = words1(iota(0)); stj_u64(v169, v195, |j| (((cx.fp as u64).wrapping_add(21248).wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v197 = fla((cx.fp as u64).wrapping_add(22784), 48);
						v198 = add64(v197, splat64(v175 as u64));
						{ let i = words1(iota(0)); stj_u64(v169, splat64(((!0u64)) as u64), |j| (((cx.fp as u64).wrapping_add(22784).wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v201 = fla((cx.fp as u64).wrapping_add(25856), 48);
						{ let i = words1(iota(0)); stj_u64(v169, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(25856).wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v204 = fla((cx.fp as u64).wrapping_add(24320), 48);
						{ let i = words1(iota(0)); stj_u64(v169, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(24320).wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v207 = fla((cx.fp as u64).wrapping_add(27392), 48);
						{ let i = words1(iota(0)); stj_u64(v169, splat64(v191 as u64), |j| (((cx.fp as u64).wrapping_add(27392).wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v210 = fla((cx.fp as u64).wrapping_add(28928), 24);
						v211 = v174.wrapping_mul(4u64);
						{ let i = words1(iota(0)); stj_u32(v169, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(28928).wrapping_add((v211 as u64))).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v214 = bic_r(v169, v42);
						v215 = any(&v214);
						if v215 {
							v218 = v164.wrapping_add(1u32);
							(v163, v164) = (v214, v218);
							continue 'l21;
						} else {
							(v221, v222, v223, v224) = (v43, v74, splat(if false { u32::MAX } else { 0 }), v126);
							break 'b26;
						}
					} else {
						(v221, v222, v223, v224) = (v43, v74, splat(if false { u32::MAX } else { 0 }), v126);
						break 'b26;
					}
				} else {
					(v221, v222, v223, v224) = (v43, v74, splat(if false { u32::MAX } else { 0 }), v126);
					break 'b26;
				}
			}
			'l26: loop {
				'b33: {
					v225 = any(&v221);
					if v225 {
						v230 = clt_r(v222, v81);
						v231 = and_r(v221, v230);
						v232 = any(&v231);
						if v232 {
							'b37: {
								v235 = i5b3f258fccf1aef8(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v231, a0, v46, v222);
								cpyb((cx.fp as u64).wrapping_add(48128), (cx.fp as u64).wrapping_add(12288), &v231, 32);
								v237 = and_r(v231, v86);
								v238 = ld_u32(((cx.fp as u64).wrapping_add(48128)) as *const u8, iota(0), 32);
								v241 = and_r(v82, ceq_r(v238, splat(0u32 as u32)));
								v242 = and_r(v231, v241);
								v243 = bic_r(v231, v241);
								v244 = any(&v242);
								if v244 {
									v247 = fla((cx.fp as u64).wrapping_add(48144), 32);
									v248 = ld_u32(((cx.fp as u64).wrapping_add(48144)) as *const u8, iota(0), 32);
									v250 = ie8597f134a0d9c59(Cx { fp: cx.fp.wrapping_add(50176), ..cx }, v242, a0, add_r(v248, v222), splat(0u32 as u32));
									v253 = v250;
									break 'b37;
								} else {
									v253 = splat64(v18 as u64);
									break 'b37;
								}
							}
							v254 = bsl_w(v243, splat64((0i64 as i64) as u64), v253);
							v255 = v235;
							v258 = sub64(v255, v254);
							v259 = eor_r(v235, v254);
							v265 = bsl_r(v231, orr_r(v223, and_r(v82, lt64s(and_r(v259, eor_r(v235, v258)), splat64((0i64 as i64) as u64)))), v223);
							(v267, v268) = (v231, 0u32);
							'l40: loop {
								'b49: {
									v269 = any(&v267);
									if v269 {
										v276 = clt_r(splat(v268 as u32), v39);
										v277 = and_r(v267, v276);
										v278 = any(&v277);
										if v278 {
											v281 = ib98cd0dd727bba00(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v277, v268, v235, v254);
											v282 = fla((cx.fp as u64).wrapping_add(18176), 48);
											v283 = (v268 as u64);
											v284 = v283.wrapping_mul(8u64);
											v285 = add64(v282, splat64(v284 as u64));
											v286 = ld_u64(((cx.fp as u64).wrapping_add(18176).wrapping_add((v284 as u64))) as *const u8, iota(0), 48);
											v288 = lt64s(v281, v286);
											v289 = bic_r(v277, v288);
											v290 = ld_u64(((cx.fp as u64).wrapping_add(18176).wrapping_add((v284 as u64))) as *const u8, iota(0), 48);
											{ let i = words1(iota(0)); stj_u64(v277, bsl_w(v289, v290, v281), |j| (((cx.fp as u64).wrapping_add(18176).wrapping_add((v284 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v293 = fla((cx.fp as u64).wrapping_add(19712), 48);
											v294 = add64(v293, splat64(v284 as u64));
											v295 = ld_u64(((cx.fp as u64).wrapping_add(19712).wrapping_add((v284 as u64))) as *const u8, iota(0), 48);
											v297 = lt64s(v295, v281);
											v298 = bic_r(v277, v297);
											v299 = ld_u64(((cx.fp as u64).wrapping_add(19712).wrapping_add((v284 as u64))) as *const u8, iota(0), 48);
											{ let i = words1(iota(0)); stj_u64(v277, bsl_w(v298, v299, v281), |j| (((cx.fp as u64).wrapping_add(19712).wrapping_add((v284 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v302 = fla((cx.fp as u64).wrapping_add(28928), 24);
											v303 = v283.wrapping_mul(4u64);
											v304 = add64(v302, splat64(v303 as u64));
											v305 = ceq_r(v224, R([vdupq_n_u32(0); 1]));
											v306 = v305;
											v307 = bic_r(v277, v306);
											v308 = fla((cx.fp as u64).wrapping_add(21248), 48);
											v309 = add64(v308, splat64(v284 as u64));
											v310 = ld_u64(((cx.fp as u64).wrapping_add(21248).wrapping_add((v284 as u64))) as *const u8, iota(0), 48);
											v313 = orr_r(v305, ne64(v281, v310));
											v314 = bic_r(v277, v313);
											v315 = bsl_r(v314, splat(0u32 as u32), splat(1u32 as u32));
											v316 = ld_u32(((cx.fp as u64).wrapping_add(28928).wrapping_add((v303 as u64))) as *const u8, iota(0), 24);
											{ let i = words1(iota(0)); stj_u32(v277, add_r(v316, v315), |j| (((cx.fp as u64).wrapping_add(28928).wrapping_add((v303 as u64))).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
											{ let i = words1(iota(0)); stj_u64(v277, v281, |j| (((cx.fp as u64).wrapping_add(21248).wrapping_add((v284 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v320 = fla((cx.fp as u64).wrapping_add(33280), 16);
											v321 = fla((cx.fp as u64).wrapping_add(15104), 48);
											v323 = ld_u64(((cx.fp as u64).wrapping_add(15104).wrapping_add((v284 as u64))) as *const u8, iota(0), 48);
											v324 = fla((cx.fp as u64).wrapping_add(16640), 48);
											v326 = ld_u64(((cx.fp as u64).wrapping_add(16640).wrapping_add((v284 as u64))) as *const u8, iota(0), 48);
											v327 = fla((cx.fp as u64).wrapping_add(33792), 16);
											i49ccfd954a235c8d(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v277, v281, v323, v222, v326);
											v329 = fla((cx.fp as u64).wrapping_add(41472), 16);
											cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(41472), &v277, 16);
											cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(33792), &v277, 16);
											v332 = fla((cx.fp as u64).wrapping_add(34304), 16);
											v333 = fla((cx.fp as u64).wrapping_add(22784), 48);
											v334 = add64(v333, splat64(v284 as u64));
											v335 = ld_u64(((cx.fp as u64).wrapping_add(22784).wrapping_add((v284 as u64))) as *const u8, iota(0), 48);
											{ let i = words1(iota(0)); stj_u64(v277, v335, |j| (((cx.fp as u64).wrapping_add(34304)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v337 = fla((cx.fp as u64).wrapping_add(34312), 16);
											v338 = fla((cx.fp as u64).wrapping_add(25856), 48);
											v339 = add64(v338, splat64(v284 as u64));
											v340 = ld_u64(((cx.fp as u64).wrapping_add(25856).wrapping_add((v284 as u64))) as *const u8, iota(0), 48);
											{ let i = words1(iota(0)); stj_u64(v277, v340, |j| (((cx.fp as u64).wrapping_add(34312)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v342 = fla((cx.fp as u64).wrapping_add(34816), 16);
											v343 = fla((cx.fp as u64).wrapping_add(24320), 48);
											v344 = add64(v343, splat64(v284 as u64));
											v345 = ld_u64(((cx.fp as u64).wrapping_add(24320).wrapping_add((v284 as u64))) as *const u8, iota(0), 48);
											{ let i = words1(iota(0)); stj_u64(v277, v345, |j| (((cx.fp as u64).wrapping_add(34816)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v347 = fla((cx.fp as u64).wrapping_add(34824), 16);
											v348 = fla((cx.fp as u64).wrapping_add(27392), 48);
											v349 = add64(v348, splat64(v284 as u64));
											v350 = ld_u64(((cx.fp as u64).wrapping_add(27392).wrapping_add((v284 as u64))) as *const u8, iota(0), 48);
											{ let i = words1(iota(0)); stj_u64(v277, v350, |j| (((cx.fp as u64).wrapping_add(34824)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v352 = fla((cx.fp as u64).wrapping_add(35328), 16);
											if2a88eae280a157c(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v277, v332, v320);
											v354 = fla((cx.fp as u64).wrapping_add(38400), 16);
											cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(38400), &v277, 16);
											cpyb((cx.fp as u64).wrapping_add(34304), (cx.fp as u64).wrapping_add(35328), &v277, 16);
											v357 = fla((cx.fp as u64).wrapping_add(35840), 16);
											i6b6259689c1a1a78(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v277, v342, v320);
											cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(38400), &v277, 16);
											cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(35840), &v277, 16);
											v361 = ld_u64(((cx.fp as u64).wrapping_add(34304)) as *const u8, iota(0), 16);
											{ let i = words1(iota(0)); stj_u64(v277, v361, |j| (((cx.fp as u64).wrapping_add(22784).wrapping_add((v284 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v363 = ld_u64(((cx.fp as u64).wrapping_add(34312)) as *const u8, iota(0), 16);
											{ let i = words1(iota(0)); stj_u64(v277, v363, |j| (((cx.fp as u64).wrapping_add(25856).wrapping_add((v284 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v365 = ld_u64(((cx.fp as u64).wrapping_add(34816)) as *const u8, iota(0), 16);
											{ let i = words1(iota(0)); stj_u64(v277, v365, |j| (((cx.fp as u64).wrapping_add(24320).wrapping_add((v284 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v367 = ld_u64(((cx.fp as u64).wrapping_add(34824)) as *const u8, iota(0), 16);
											{ let i = words1(iota(0)); stj_u64(v277, v367, |j| (((cx.fp as u64).wrapping_add(27392).wrapping_add((v284 as u64))).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
											v369 = bic_r(v277, v42);
											v370 = any(&v369);
											if v370 {
												v373 = v268.wrapping_add(1u32);
												(v267, v268) = (v369, v373);
												continue 'l40;
											} else {
												break 'b49;
											}
										} else {
											break 'b49;
										}
									} else {
										break 'b49;
									}
								}
								v271 = bic_r(v231, v42);
								v272 = bsl_r(v271, splat(if true { u32::MAX } else { 0 }), v224);
								v273 = any(&v271);
								if v273 {
									v376 = add_r(v222, splat(1u32 as u32));
									(v221, v222, v223, v224) = (v271, v376, v265, v272);
									continue 'l26;
								} else {
									v227 = v265;
									break 'b33;
								}
							}
						} else {
							v227 = v223;
							break 'b33;
						}
					} else {
						v227 = v223;
						break 'b33;
					}
				}
				(v379, v380) = (v43, 0u32);
				'l36: loop {
					v381 = any(&v379);
					if v381 {
						v384 = clt_r(splat(v380 as u32), v39);
						v385 = and_r(v379, v384);
						v386 = any(&v385);
						if v386 {
							'b50: {
								v389 = fla((cx.fp as u64).wrapping_add(36864), 104);
								cpy(at((cx.fp as u64).wrapping_add(36864), iota(0), 104), l64(v36), &v385, 104);
								v391 = fla((cx.fp as u64).wrapping_add(36900), 104);
								v392 = ld_u32(((cx.fp as u64).wrapping_add(36900)) as *const u8, iota(0), 104);
								v393 = fla((cx.fp as u64).wrapping_add(36952), 104);
								v394 = ld_u32(((cx.fp as u64).wrapping_add(36952)) as *const u8, iota(0), 104);
								v400 = add_r(v392, mul_r(add_r(mul_r(add_r(mul_r(v33, v394), v35), splat(6u32 as u32)), splat(v380 as u32)), splat(64u32 as u32)));
								v401 = lda_u64(v36, v385);
								v403 = add64(v401, cat_w(v400, R([vdupq_n_u32(0); 1])));
								v404 = fla((cx.fp as u64).wrapping_add(18176), 48);
								v405 = (v380 as u64);
								v406 = v405.wrapping_mul(8u64);
								v408 = ld_u64(((cx.fp as u64).wrapping_add(18176).wrapping_add((v406 as u64))) as *const u8, iota(0), 48);
								sta_u64(v403, v385, v408);
								v410 = lda_u64(v36, v385);
								v413 = add64(v410, cat_w(add_r(v400, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
								v414 = fla((cx.fp as u64).wrapping_add(19712), 48);
								v416 = ld_u64(((cx.fp as u64).wrapping_add(19712).wrapping_add((v406 as u64))) as *const u8, iota(0), 48);
								sta_u64(v413, v385, v416);
								v418 = lda_u64(v36, v385);
								v421 = add64(v418, cat_w(add_r(v400, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
								v422 = fla((cx.fp as u64).wrapping_add(22784), 48);
								v424 = ld_u64(((cx.fp as u64).wrapping_add(22784).wrapping_add((v406 as u64))) as *const u8, iota(0), 48);
								sta_u64(v421, v385, v424);
								v426 = lda_u64(v36, v385);
								v429 = add64(v426, cat_w(add_r(v400, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
								v430 = fla((cx.fp as u64).wrapping_add(25856), 48);
								v432 = ld_u64(((cx.fp as u64).wrapping_add(25856).wrapping_add((v406 as u64))) as *const u8, iota(0), 48);
								sta_u64(v429, v385, v432);
								v434 = lda_u64(v36, v385);
								v437 = add64(v434, cat_w(add_r(v400, splat(32u32 as u32)), R([vdupq_n_u32(0); 1])));
								v438 = fla((cx.fp as u64).wrapping_add(24320), 48);
								v440 = ld_u64(((cx.fp as u64).wrapping_add(24320).wrapping_add((v406 as u64))) as *const u8, iota(0), 48);
								sta_u64(v437, v385, v440);
								v442 = lda_u64(v36, v385);
								v445 = add64(v442, cat_w(add_r(v400, splat(40u32 as u32)), R([vdupq_n_u32(0); 1])));
								v446 = fla((cx.fp as u64).wrapping_add(27392), 48);
								v448 = ld_u64(((cx.fp as u64).wrapping_add(27392).wrapping_add((v406 as u64))) as *const u8, iota(0), 48);
								sta_u64(v445, v385, v448);
								v450 = lda_u64(v36, v385);
								v453 = add64(v450, cat_w(add_r(v400, splat(56u32 as u32)), R([vdupq_n_u32(0); 1])));
								v454 = fla((cx.fp as u64).wrapping_add(28928), 24);
								v455 = v405.wrapping_mul(4u64);
								v457 = ld_u32(((cx.fp as u64).wrapping_add(28928).wrapping_add((v455 as u64))) as *const u8, iota(0), 24);
								v458 = (v380 == 0u32);
								if v458 {
									v461 = bsl_r(v385, v227, splat(if v458 { u32::MAX } else { 0 }));
									v464 = v461;
									break 'b50;
								} else {
									v464 = splat(if v458 { u32::MAX } else { 0 });
									break 'b50;
								}
							}
							v465 = v464;
							v466 = bic_r(v385, v465);
							sta_u32(v453, v385, orr_r(v457, bsl_r(v466, splat(0u32 as u32), splat(65536u32 as u32))));
							v470 = bic_r(v385, v42);
							v471 = any(&v470);
							if v471 {
								v473 = v380.wrapping_add(1u32);
								(v379, v380) = (v470, v473);
								continue 'l36;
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
	} else {
		return ;
	}
}

/// `consolidate_passes_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i690831965e74ea1f(cx: Cx) {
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
	iacf331fe5c64508f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `cache_open_open_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6934bcf1379d40af(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v69: u32;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v82: u32;
	let mut v83: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v108: R<1>;
	let mut v104: u32;
	let mut v106: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v110: R<1>;
	let mut v115: u64;
	let mut v116: u32;
	let mut v121: R<1>;
	let mut v123: R<2>;
	let mut v127: u32;
	let mut v129: u32;
	let mut v132: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v52, 176);
				v60 = (l64(v58)[first(&v52) & 15] as u64);
				v61 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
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
			if v53 {
				if ((0u32 < v42)) {
					v69 = 0u32;
					'l13: loop {
						'b18: {
							v75 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v76 = a4.wrapping_add(v75);
							v77 = a5.wrapping_add(v75);
							v82 = (((v76.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v83 = (v82 != 0u32);
							if v83 {
								'b19: {
									v93 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v94 = (v93 != 0u32);
									if v94 {
										v108 = splat(if v94 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v106 = bsl_r(v52, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
										v108 = v106;
										break 'b19;
									}
								}
								v110 = bsl_r(v52, ceq_r(v108, R([vdupq_n_u32(0); 1])), splat(if v83 { u32::MAX } else { 0 }));
								v97 = v110;
								break 'b18;
							} else {
								v97 = splat(if v83 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v98 = v97;
							v99 = and_r(v52, v98);
							v100 = any(&v99);
							if v100 {
								v115 = v76.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v116 = (((v115 as u64)) as *const u32).read_unaligned();
								(((v115 as u64)) as *mut u32).write_unaligned(v116.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v121 = bic_r(v52, v98);
							if v100 {
								v123 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v99, 176);
								v127 = 1u32;
								break 'b25;
							} else {
								v127 = v39;
								break 'b25;
							}
						}
						v129 = (words1(bsl_r(v121, splat(0u32 as u32), splat(v127 as u32)))[first(&v52) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v76, a3, v129);
						if v53 {
							v132 = v69.wrapping_add(1u32);
							if v53 {
								if ((v132 < v42)) {
									v69 = v132;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_passes_more`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6941c16821b4fbca(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> bool {
	let mut v4: R<1>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v25: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u32;
	let mut v45: bool;
	let mut v37: u32;
	let mut v39: u64;
	let mut v40: u32;
	let mut v43: bool;
	'b3: {
		v4 = k;
		v11 = (cx.fp as u64).wrapping_add(7424);
		v12 = (cx.fp as u64).wrapping_add(14080);
		ifaee0b159121348e(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v4, a0, a1, a2, true);
		v14 = (cx.fp as u64).wrapping_add(45056);
		core::ptr::copy((v14 as u64) as *const u8, (v12 as u64) as *mut u8, 208);
		core::ptr::copy((v12 as u64) as *const u8, (v11 as u64) as *mut u8, 208);
		v17 = (cx.fp as u64).wrapping_add(20736);
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v4, a0, v19);
		v21 = (cx.fp as u64).wrapping_add(7628);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = (cx.fp as u64).wrapping_add(22784);
		i437e28fc70514193(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v4, v20, v22);
		v25 = (cx.fp as u64).wrapping_add(28672);
		core::ptr::copy((v25 as u64) as *const u8, (v23 as u64) as *mut u8, 64);
		core::ptr::copy((v23 as u64) as *const u8, (v17 as u64) as *mut u8, 64);
		v28 = (((v18 as u64)) as *const u32).read_unaligned();
		v29 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v4, a0, v28);
		v30 = (((v17 as u64)) as *const u64).read_unaligned();
		v31 = (((v21 as u64)) as *const u32).read_unaligned();
		v32 = v30.wrapping_add(12u64);
		v33 = (((v32 as u64)) as *const u32).read_unaligned();
		if ((v33 >= v31)) {
			v45 = false;
			break 'b3;
		} else {
			v37 = 16u32.wrapping_mul(v33);
			(((v32 as u64)) as *mut u32).write_unaligned(v37);
			v39 = v30.wrapping_add(16u64);
			v40 = (((v39 as u64)) as *const u32).read_unaligned();
			(((v39 as u64)) as *mut u32).write_unaligned(((v40 ^ 1u32)));
			v43 = (v37 < v31);
			v45 = v43;
			break 'b3;
		}
	}
	return v45;
}

/// `own_live`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6950f6c9bf259a6e(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u64, a4: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v13: i32;
	let mut v14: bool;
	let mut v16: u32;
	let mut v17: bool;
	let mut v23: R<1>;
	let mut v28: R<2>;
	let mut v26: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	'b3: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v13 = 0i32;
		v14 = false;
		v16 = (((a3.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v17 = i185b68c7ec02a4e8(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v3, a3, a4);
		if ((!v17)) {
			v23 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		} else {
			'b6: {
				if ((v16 == 4294967295u32)) {
					v28 = splat64((0i64 as i64) as u64);
					break 'b6;
				} else {
					v26 = i1d7bb4d8a90652ba(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, a3, a4, v16);
					v28 = v26;
					break 'b6;
				}
			}
			(v30, v31, v32, v33) = (v3, splat(a1 as u32), splat(if v14 { u32::MAX } else { 0 }), v10);
			'l7: loop {
				'b12: {
					v34 = any(&v30);
					if v34 {
						v40 = cne_r(v31, splat(a2 as u32));
						v41 = and_r(v30, v40);
						v42 = any(&v41);
						if v42 {
							'b15: {
								v45 = fla((cx.fp as u64).wrapping_add(9472), 80);
								v46 = fla((cx.fp as u64).wrapping_add(12032), 80);
								ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v41, a0, v31);
								v48 = fla((cx.fp as u64).wrapping_add(24064), 80);
								cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(24064), &v41, 80);
								cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(12032), &v41, 80);
								v51 = fla((cx.fp as u64).wrapping_add(15360), 80);
								cpyb((cx.fp as u64).wrapping_add(15360), (cx.fp as u64).wrapping_add(9472), &v41, 80);
								v53 = fla((cx.fp as u64).wrapping_add(15424), 80);
								v54 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(15424)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
								v55 = v54;
								v56 = and_r(v41, v55);
								v57 = bic_r(v41, v55);
								v58 = any(&v56);
								if v58 {
									v61 = i92a4ebd1b27b8b2c(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v56, v51, splat64(a3 as u64), splat(a4 as u32));
									v63 = and_r(R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v61.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(1));
									v66 = v63;
									break 'b15;
								} else {
									v66 = splat(v13 as u32);
									break 'b15;
								}
							}
							'b18: {
								v67 = any(&v57);
								if v67 {
									v69 = i8499cdad2a733b00(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v57, v51, v28, splat(a4 as u32));
									v71 = bsl_r(v57, and_r(v69, splat(1)), v66);
									v74 = v71;
									break 'b18;
								} else {
									v74 = v66;
									break 'b18;
								}
							}
							v76 = cne_r(v74, R([vdupq_n_u32(0); 1]));
							v77 = and_r(v41, v76);
							v78 = bsl_r(v77, splat(if false { u32::MAX } else { 0 }), v32);
							v79 = orr_r(v33, v77);
							v80 = bic_r(v41, v79);
							v81 = fla((cx.fp as u64).wrapping_add(9524), 80);
							v82 = ld_u32(((cx.fp as u64).wrapping_add(9524)) as *const u8, iota(0), 80);
							v83 = bsl_r(v80, v82, v31);
							(v30, v31, v32, v33) = (v80, v83, v78, v79);
							continue 'l7;
						} else {
							break 'b12;
						}
					} else {
						break 'b12;
					}
				}
				v36 = bic_r(v3, v33);
				v37 = bsl_r(v36, splat(if true { u32::MAX } else { 0 }), v32);
				v23 = v37;
				break 'b3;
			}
		}
	}
	return v23;
}

/// `wv_index`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i697ea9b5463adaa9(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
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
	v12 = a0.wrapping_add(32u64);
	v13 = (((v10 as u64)) as *const u64).read_unaligned();
	v14 = i0a0244a36a5694e4(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v11, v12, v13, a1);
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
							v38 = i0ee95567bd82a751(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v34, a0, v17);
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
						v49 = ib2880aa895eac78d(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v34, v47, v12, v48, v17);
						v50 = (((v10 as u64)) as *const u64).read_unaligned();
						v51 = (((v10 as u64)) as *const u64).read_unaligned();
						v52 = ib2880aa895eac78d(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v34, v50, v12, v51, a1);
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

/// `merge_open`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a58d0f0062b3d27(cx: Cx) {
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
		v35 = (cx.tg as u64).wrapping_add(272);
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
	ia6e57a1ad8e539fa(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `desc_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a63324b6036d8cc(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v9: u32;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v37: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v22: R<2>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	v2 = k;
	v9 = (((a0 as u64)) as *const u32).read_unaligned();
	v10 = a0.wrapping_add(8u64);
	(v12, v13, v14) = (v2, splat(0u32 as u32), splat(v9 as u32));
	'l1: loop {
		'b6: {
			v15 = any(&v12);
			if v15 {
				v31 = clt_r(v13, v14);
				v32 = and_r(v12, v31);
				v33 = any(&v32);
				if v33 {
					v37 = R(core::array::from_fn(|r| vshlq_u32(add_r(v13, v14).0[r], vdupq_n_s32(-1))));
					v41 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, ix_on(v32, v37), 32);
					v43 = clt_r(v41, a1);
					v44 = and_r(v32, v43);
					v45 = bic_r(v32, v43);
					v47 = bsl_r(v44, add_r(v37, splat(1u32 as u32)), v13);
					v48 = bsl_r(v45, v37, v14);
					(v12, v13, v14) = (v32, v47, v48);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v17 = clt_r(v13, splat(v9 as u32));
		v18 = v17;
		v19 = and_r(v2, v18);
		v22 = add64(splat64(v10 as u64), mul64(cat_w(v13, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
		v23 = ld_u32(base_on(&v19, 0u64.wrapping_add((v10 as u64))), ix_on(v19, v13), 32);
		v26 = and_r(v17, ceq_r(v23, a1));
		v27 = bic_r(v2, v26);
		return bsl_w(v27, splat64(0u64 as u64), v22);
	}
}


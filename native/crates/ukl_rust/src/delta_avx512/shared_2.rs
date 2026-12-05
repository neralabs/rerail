//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `consolidate_rowsout_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i07e9cd2d5566b887(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v143 = i8516bddcad399a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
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
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_filter_scan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08aeb3a69815dae5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v133: u32;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: u32;
	let mut v143: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 15] as u64);
				v62 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
				if ((v62 != 0u64)) {
					(((v62 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v70, v71, v72, v73) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v79 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v113 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v114 = bsl_r(v53, v113, v71);
								v115 = (words1(v114)[first(&v53) & 15] != 0);
								v117 = bsl_r(v53, splat(if ((!v115)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
								(v101, v102) = (v117, v114);
								break 'b18;
							} else {
								(v101, v102) = (splat(if v87 { u32::MAX } else { 0 }), v71);
								break 'b18;
							}
						}
						'b22: {
							v103 = v101;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v122 = v80.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v103);
							if v105 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v104, 176);
								v132 = bsl_r(v104, splat(1u32 as u32), v72);
								v133 = 1u32;
								v134 = bsl_r(v104, splat(v133 as u32), v73);
								(v137, v138) = (v134, v132);
								break 'b25;
							} else {
								(v137, v138) = (v73, v72);
								break 'b25;
							}
						}
						v139 = bsl_r(v128, splat(0u32 as u32), v137);
						v140 = (words1(v139)[first(&v53) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
						if v54 {
							v143 = v70.wrapping_add(1u32);
							if v54 {
								if ((v143 < v43)) {
									(v70, v71, v72, v73) = (v143, v102, v138, v139);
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

/// `layer_kills_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08c537deb3d1bd5d(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v1: R<1>;
	let mut v7: bool;
	let mut v9: u64;
	let mut v17: u32;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: u32;
	'b3: {
		v1 = k;
		v7 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v9 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		if v7 {
			v17 = 0u32;
			break 'b3;
		} else {
			v12 = ia474086ddcad27ba(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v9);
			v14 = (((v9.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v15 = v12.wrapping_sub(v14);
			v17 = v15;
			break 'b3;
		}
	}
	return v17;
}

/// `delta_runs_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08e57666d41be347(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64) -> u64 {
	let mut v6: R<1>;
	let mut v16: u64;
	let mut v17: bool;
	let mut v19: u64;
	let mut v20: u32;
	let mut v28: u64;
	let mut v24: u8;
	let mut v29: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v45: u32;
	let mut v62: u64;
	let mut v66: u64;
	let mut v51: u64;
	let mut v52: bool;
	let mut v63: u64;
	let mut v64: bool;
	let mut v67: u64;
	let mut v75: u64;
	let mut v54: u32;
	let mut v84: u32;
	let mut v85: u64;
	let mut v88: u64;
	let mut v86: bool;
	let mut v99: u64;
	let mut v102: u64;
	let mut v103: bool;
	let mut v105: u32;
	'b4: {
		v6 = k;
		v16 = 1095u64.checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		v17 = (0u32 < a1);
		if v17 {
			(v19, v20) = (v16, 0u32);
			'l3: loop {
				'b9: {
					v24 = (((a0.wrapping_add(((376u32.wrapping_add(v20) as u64))) as u64)) as *const u8).read_unaligned();
					if ((((v24 as u32)) == 1u32)) {
						v45 = 8u32;
						break 'b9;
					} else {
						v45 = 4u32;
						break 'b9;
					}
				}
				v51 = v19.wrapping_add((((v45 as u64)).wrapping_mul(a2))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
				v52 = any(&v6);
				if v52 {
					v54 = v20.wrapping_add(1u32);
					if v52 {
						if ((v54 < a1)) {
							(v19, v20) = (v51, v54);
							continue 'l3;
						} else {
							v28 = v51;
							break 'b4;
						}
					} else {
						v28 = v51;
						break 'b4;
					}
				} else {
					v28 = v51;
					break 'b4;
				}
			}
		} else {
			v28 = v16;
			break 'b4;
		}
	}
	'b11: {
		v29 = 4u64.wrapping_mul(a2);
		v37 = v28.wrapping_add(v29).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v29).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		v38 = 2u64.wrapping_mul(a2);
		if ((16u64 < v38)) {
			v62 = 16u64;
			'l10: loop {
				v63 = v62.wrapping_mul(2u64);
				v64 = any(&v6);
				if v64 {
					if ((v63 < v38)) {
						v62 = v63;
						continue 'l10;
					} else {
						v66 = v63;
						break 'b11;
					}
				} else {
					v66 = v63;
					break 'b11;
				}
			}
		} else {
			v66 = 16u64;
			break 'b11;
		}
	}
	'b23: {
		v67 = 4u64.wrapping_mul(v66);
		v75 = v37.wrapping_add(v67).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v67).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		if v17 {
			(v84, v85) = (0u32, v75);
			'l22: loop {
				'b28: {
					v86 = i34d2ebdd258d1aab(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v6, a0, v84);
					if v86 {
						v99 = v85.wrapping_add(v67).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v29).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
						v102 = v99;
						break 'b28;
					} else {
						v102 = v85;
						break 'b28;
					}
				}
				v103 = any(&v6);
				if v103 {
					v105 = v84.wrapping_add(1u32);
					if v103 {
						if ((v105 < a1)) {
							(v84, v85) = (v105, v102);
							continue 'l22;
						} else {
							v88 = v102;
							break 'b23;
						}
					} else {
						v88 = v102;
						break 'b23;
					}
				} else {
					v88 = v102;
					break 'b23;
				}
			}
		} else {
			v88 = v75;
			break 'b23;
		}
	}
	return v88;
}

/// `chains_finish`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0920eef522188b97(cx: Cx) {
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
	i09d9ad56f2b03321(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `k0_pass_place`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i097378a8ee0f9902(cx: Cx) {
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
	i29dd6ee3d1f58900(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `chains_finish_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i09d9ad56f2b03321(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v28: R<1>;
	let mut v58: u32;
	let mut v70: bool;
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
	let mut v122: R<1>;
	let mut v127: u32;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v134: u32;
	let mut v135: bool;
	let mut v138: R<1>;
	let mut v150: R<1>;
	let mut v146: u32;
	let mut v148: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v161: u64;
	let mut v163: u64;
	let mut v166: u32;
	let mut v168: u32;
	let mut v169: u64;
	let mut v170: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v177: u64;
	let mut v178: u32;
	let mut v181: u32;
	let mut v182: R<1>;
	let mut v184: u32;
	let mut v187: u32;
	let mut v191: u32;
	let mut v195: u32;
	let mut v219: R<1>;
	let mut v243: u32;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v211: u32;
	let mut v215: u32;
	let mut v216: bool;
	let mut v222: u64;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v227: R<1>;
	let mut v228: u32;
	let mut v247: u32;
	let mut v250: u64;
	let mut v251: u32;
	let mut v231: bool;
	let mut v232: R<1>;
	let mut v235: u32;
	let mut v263: u32;
	let mut v268: u32;
	let mut v272: u32;
	let mut v273: R<1>;
	let mut v274: u32;
	let mut v275: bool;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v296: u32;
	let mut v297: R<1>;
	let mut v280: u32;
	let mut v299: u32;
	let mut v303: u32;
	let mut v304: bool;
	let mut v288: u32;
	let mut v316: u32;
	let mut v318: R<1>;
	let mut v321: R<1>;
	let mut v344: u32;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v346: u32;
	let mut v350: u32;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v325: bool;
	let mut v375: R<1>;
	let mut v376: u32;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v405: R<1>;
	let mut v406: bool;
	let mut v330: u64;
	let mut v331: u32;
	let mut v386: u32;
	let mut v389: u32;
	let mut v393: u32;
	let mut v397: u32;
	let mut v568: R<1>;
	let mut v570: R<1>;
	let mut v572: R<1>;
	let mut v336: u32;
	let mut v367: u32;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v425: bool;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v421: R<1>;
	let mut v422: bool;
	let mut v427: bool;
	let mut v575: R<1>;
	let mut v576: u32;
	let mut v577: R<1>;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v590: R<1>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v593: R<1>;
	let mut v616: R<1>;
	let mut v617: bool;
	let mut v559: u32;
	let mut v595: u32;
	let mut v598: u32;
	let mut v602: u32;
	let mut v606: u32;
	let mut v1064: R<1>;
	let mut v1065: R<1>;
	let mut v1066: bool;
	let mut v430: R<1>;
	let mut v431: u32;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v645: R<1>;
	let mut v646: u64;
	let mut v648: u32;
	let mut v649: u64;
	let mut v651: u64;
	let mut v653: i64;
	let mut v654: R<2>;
	let mut v656: i32;
	let mut v658: u32;
	let mut v661: i64;
	let mut v662: R<2>;
	let mut v664: u32;
	let mut v665: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v624: R<1>;
	let mut v625: R<2>;
	let mut v626: R<2>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v633: R<1>;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v678: bool;
	let mut v445: u32;
	let mut v449: u32;
	let mut v641: R<1>;
	let mut v642: bool;
	let mut v680: bool;
	let mut v1077: u64;
	let mut v1079: u32;
	let mut v1083: R<1>;
	let mut v1084: R<1>;
	let mut v1085: bool;
	let mut v457: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v1030: u32;
	let mut v1087: u64;
	let mut v464: R<1>;
	let mut v469: u32;
	let mut v683: R<1>;
	let mut v684: u32;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v480: R<1>;
	let mut v483: R<1>;
	let mut v472: R<1>;
	let mut v476: R<1>;
	let mut v474: R<1>;
	let mut v696: u32;
	let mut v701: u32;
	let mut v705: u32;
	let mut v706: u32;
	let mut v710: u32;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: bool;
	let mut v477: R<1>;
	let mut v718: R<1>;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v495: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v507: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v511: bool;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v725: R<1>;
	let mut v730: u32;
	let mut v527: u32;
	let mut v531: u32;
	let mut v532: bool;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v520: R<1>;
	let mut v521: bool;
	let mut v741: R<1>;
	let mut v744: R<1>;
	let mut v733: R<1>;
	let mut v737: R<1>;
	let mut v735: R<1>;
	let mut v546: R<1>;
	let mut v543: bool;
	let mut v544: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v540: R<1>;
	let mut v551: u32;
	let mut v745: R<1>;
	let mut v746: R<1>;
	let mut v747: R<1>;
	let mut v748: R<1>;
	let mut v749: bool;
	let mut v738: R<1>;
	let mut v547: R<1>;
	let mut v548: bool;
	let mut v549: R<1>;
	let mut v753: u64;
	let mut v754: u32;
	let mut v769: R<1>;
	let mut v770: u32;
	let mut v771: R<1>;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v772: bool;
	let mut v766: R<1>;
	let mut v767: bool;
	let mut v801: bool;
	let mut v774: R<1>;
	let mut v1022: u32;
	let mut v805: R<1>;
	let mut v808: R<1>;
	let mut v775: R<1>;
	let mut v780: R<1>;
	let mut v781: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v786: R<1>;
	let mut v789: u64;
	let mut v790: u32;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v794: u32;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v798: R<1>;
	let mut v799: bool;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v811: bool;
	let mut v836: R<1>;
	let mut v838: R<1>;
	let mut v844: R<1>;
	let mut v845: bool;
	let mut v821: u32;
	let mut v828: R<1>;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v850: R<1>;
	let mut v851: bool;
	let mut v854: R<1>;
	let mut v855: R<1>;
	let mut v856: R<1>;
	let mut v857: R<1>;
	let mut v858: R<1>;
	let mut v825: R<1>;
	let mut v829: R<1>;
	let mut v830: bool;
	let mut v862: R<1>;
	let mut v864: R<1>;
	let mut v870: R<1>;
	let mut v859: bool;
	let mut v832: u32;
	let mut v871: bool;
	let mut v976: R<1>;
	let mut v977: R<1>;
	let mut v873: R<1>;
	let mut v874: R<1>;
	let mut v875: R<1>;
	let mut v876: bool;
	let mut v941: R<1>;
	let mut v942: R<1>;
	let mut v943: R<1>;
	let mut v944: u32;
	let mut v978: R<1>;
	let mut v882: u32;
	let mut v883: u32;
	let mut v884: bool;
	let mut v887: R<1>;
	let mut v888: R<1>;
	let mut v947: R<1>;
	let mut v948: R<1>;
	let mut v951: R<1>;
	let mut v952: R<1>;
	let mut v955: R<1>;
	let mut v956: R<1>;
	let mut v959: R<1>;
	let mut v960: R<1>;
	let mut v963: R<1>;
	let mut v964: R<1>;
	let mut v966: R<1>;
	let mut v969: R<1>;
	let mut v971: R<1>;
	let mut v972: R<1>;
	let mut v973: R<1>;
	let mut v974: bool;
	let mut v1014: R<1>;
	let mut v1016: R<2>;
	let mut v1017: R<1>;
	let mut v898: R<1>;
	let mut v895: bool;
	let mut v896: R<1>;
	let mut v889: R<1>;
	let mut v890: R<1>;
	let mut v891: R<1>;
	let mut v892: bool;
	let mut v986: R<1>;
	let mut v987: u32;
	let mut v988: u32;
	let mut v989: bool;
	let mut v990: R<1>;
	let mut v993: R<1>;
	let mut v899: R<1>;
	let mut v900: bool;
	let mut v901: R<1>;
	let mut v904: R<1>;
	let mut v906: R<1>;
	let mut v912: R<1>;
	let mut v994: R<1>;
	let mut v995: R<1>;
	let mut v997: R<1>;
	let mut v1002: R<1>;
	let mut v1003: R<1>;
	let mut v1004: bool;
	let mut v913: bool;
	let mut v1006: u32;
	let mut v915: R<1>;
	let mut v916: R<1>;
	let mut v917: bool;
	let mut v921: R<1>;
	let mut v923: R<1>;
	let mut v929: R<1>;
	let mut v930: bool;
	let mut v933: R<1>;
	let mut v935: R<1>;
	v28 = k;
	v58 = 0u32;
	v70 = false;
	v87 = 0i64;
	v90 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v92 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v93 = (((a3 as u64)) as *const u32).read_unaligned();
	v94 = (cx.fp as u64).wrapping_add(7936);
	v95 = (cx.fp as u64).wrapping_add(13568);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v97 = (cx.fp as u64).wrapping_add(62464);
	core::ptr::copy((v97 as u64) as *const u8, (v95 as u64) as *mut u8, 176);
	core::ptr::copy((v95 as u64) as *const u8, (v94 as u64) as *mut u8, 176);
	v100 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, a27);
	if ((v100 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v104 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v28, a5, a3, v100);
			v108 = a1.wrapping_add((((v100.wrapping_mul(v90) as u64)).wrapping_mul(4u64)));
			v111 = a2.wrapping_add(((v100.wrapping_mul(v92) as u64)));
			v117 = ((v100.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v118 = a4.wrapping_add(v117);
			v119 = a5.wrapping_add(v117);
			v122 = add_r(splat(a27.wrapping_sub(v104).wrapping_mul(16u32) as u32), a28);
			v127 = (((v118.wrapping_add((((0u32.wrapping_add(v93) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v128 = cge_r(v122, splat(v127 as u32));
			v129 = v128;
			v130 = bic_r(v28, v129);
			v131 = any(&v130);
			if v131 {
				'b8: {
					v134 = (((v119.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v135 = (v134 != 0u32);
					if v135 {
						v150 = splat(if v135 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v146 = (((v119.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v148 = bsl_r(v130, splat(if ((v146 != 0u32)) { u32::MAX } else { 0 }), splat(if v135 { u32::MAX } else { 0 }));
						v150 = v148;
						break 'b8;
					}
				}
				v151 = bsl_r(v130, v150, v128);
				v138 = v151;
				break 'b7;
			} else {
				v138 = v128;
				break 'b7;
			}
		}
		v139 = v138;
		v140 = and_r(v28, v139);
		v141 = bic_r(v28, v140);
		v142 = any(&v141);
		if v142 {
			v154 = cne_r(v122, splat(0u32 as u32));
			v155 = and_r(v141, v154);
			v156 = orr_r(v140, v155);
			v157 = bic_r(v141, v156);
			v158 = any(&v157);
			if v158 {
				'b17: {
					v161 = (cx.fp as u64).wrapping_add(26624);
					i1666361af06a0105(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v94, v111);
					v163 = (cx.fp as u64).wrapping_add(59904);
					core::ptr::copy((v163 as u64) as *const u8, (v161 as u64) as *mut u8, 208);
					v166 = (((v161.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
					v168 = (((v108.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v169 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v94, v168);
					v170 = i6c49d3a7a9095e01(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v94, v111);
					v172 = (((v169.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
					v174 = (((v169.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
					v176 = (((v169.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
					v177 = v169.wrapping_add(504u64);
					v178 = (((v177 as u64)) as *const u32).read_unaligned();
					if v158 {
						if ((0u32 < v170)) {
							(v181, v182) = (0u32, splat(v58 as u32));
							'l18: loop {
								'b28: {
									v184 = 1200u32.wrapping_add(16u32.wrapping_mul(v181));
									v187 = (((v169.wrapping_add(((v184 as u64))) as u64)) as *const u32).read_unaligned();
									v191 = (((v169.wrapping_add(((v184.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
									v195 = (((v169.wrapping_add(((v184.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
									if ((v195 == 0u32)) {
										if ((v191 > 0u32)) {
											v211 = (((v169.wrapping_add(((v176.wrapping_add(4u32.wrapping_mul(v187)) as u64))) as u64)) as *const u32).read_unaligned();
											v215 = (((v169.wrapping_add(((v211.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
											v216 = (v215 != 0u32);
											if v216 {
												v231 = i685a4db45d455737(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v169, v211);
												v232 = bsl_r(v157, splat(if v231 { u32::MAX } else { 0 }), splat(if v216 { u32::MAX } else { 0 }));
												v219 = v232;
												break 'b28;
											} else {
												v219 = splat(if v216 { u32::MAX } else { 0 });
												break 'b28;
											}
										} else {
											v219 = splat(if false { u32::MAX } else { 0 });
											break 'b28;
										}
									} else {
										v219 = splat(if false { u32::MAX } else { 0 });
										break 'b28;
									}
								}
								v222 = v169.wrapping_add(((v184.wrapping_add(8u32) as u64)));
								v223 = v219;
								v224 = and_r(v157, v223);
								v225 = bic_r(v157, v223);
								v227 = bsl_r(v225, splat(0u32 as u32), bsl_r(v224, splat(1u32 as u32), v182));
								v228 = (words1(v227)[first(&v157) & 15] as u32);
								(((v222 as u64)) as *mut u32).write_unaligned(v228);
								if v158 {
									v235 = v181.wrapping_add(1u32);
									if v158 {
										if ((v235 < v170)) {
											(v181, v182) = (v235, v227);
											continue 'l18;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								} else {
									break 'b17;
								}
							}
						} else {
							break 'b17;
						}
					} else {
						break 'b17;
					}
				}
				'b25: {
					if v158 {
						if ((0u32 < v170)) {
							(v243, v244, v245) = (0u32, splat(v58 as u32), splat(if v70 { u32::MAX } else { 0 }));
							'l29: loop {
								'b45: {
									v247 = 1200u32.wrapping_add(16u32.wrapping_mul(v243));
									v250 = v169.wrapping_add(((v247.wrapping_add(8u32) as u64)));
									v251 = (((v250 as u64)) as *const u32).read_unaligned();
									if ((((v251 & 1u32)) != 0u32)) {
										v263 = (((v169.wrapping_add(((v247 as u64))) as u64)) as *const u32).read_unaligned();
										v268 = (((v169.wrapping_add(((v176.wrapping_add(4u32.wrapping_mul(v263)) as u64))) as u64)) as *const u32).read_unaligned();
										v272 = (((v169.wrapping_add(((v268.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										v273 = bsl_r(v157, splat(v272 as u32), v244);
										v274 = v272;
										v275 = i9c71bf1a184c7a09(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v157, v169, v170, v176, v274, v274);
										v276 = bsl_r(v157, splat(if v275 { u32::MAX } else { 0 }), v245);
										v277 = v275;
										if v277 {
											v280 = (((v250 as u64)) as *const u32).read_unaligned();
											(((v250 as u64)) as *mut u32).write_unaligned(((v280 | 2u32)));
											(v285, v286) = (v273, v276);
											break 'b45;
										} else {
											(v285, v286) = (v273, v276);
											break 'b45;
										}
									} else {
										(v285, v286) = (v244, v245);
										break 'b45;
									}
								}
								if v158 {
									v288 = v243.wrapping_add(1u32);
									if v158 {
										if ((v288 < v170)) {
											(v243, v244, v245) = (v288, v285, v286);
											continue 'l29;
										} else {
											break 'b25;
										}
									} else {
										break 'b25;
									}
								} else {
									break 'b25;
								}
							}
						} else {
							break 'b25;
						}
					} else {
						break 'b25;
					}
				}
				'b40: {
					if v158 {
						if ((0u32 < v170)) {
							(v296, v297) = (0u32, splat(if v70 { u32::MAX } else { 0 }));
							'l46: loop {
								'b60: {
									v299 = 1200u32.wrapping_add(16u32.wrapping_mul(v296));
									v303 = (((v169.wrapping_add(((v299.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
									v304 = (v303 == 0u32);
									if v304 {
										v316 = (((v169.wrapping_add(((v299.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
										v318 = bsl_r(v157, splat(if ((v316 > 0u32)) { u32::MAX } else { 0 }), splat(if v304 { u32::MAX } else { 0 }));
										v321 = v318;
										break 'b60;
									} else {
										v321 = splat(if v304 { u32::MAX } else { 0 });
										break 'b60;
									}
								}
								'b75: {
									v322 = bsl_r(v157, v321, v297);
									v323 = (words1(v322)[first(&v157) & 15] != 0);
									if v323 {
										v325 = i0afe3f5d275ffc84(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v157, v169, v170, v176, v296);
										if v325 {
											v330 = v169.wrapping_add(((v299.wrapping_add(8u32) as u64)));
											v331 = (((v330 as u64)) as *const u32).read_unaligned();
											(((v330 as u64)) as *mut u32).write_unaligned(((v331 | 8u32)));
											break 'b75;
										} else {
											break 'b75;
										}
									} else {
										break 'b75;
									}
								}
								if v158 {
									v336 = v296.wrapping_add(1u32);
									if v158 {
										if ((v336 < v170)) {
											(v296, v297) = (v336, v322);
											continue 'l46;
										} else {
											break 'b40;
										}
									} else {
										break 'b40;
									}
								} else {
									break 'b40;
								}
							}
						} else {
							break 'b40;
						}
					} else {
						break 'b40;
					}
				}
				'b57: {
					if v158 {
						if ((0u32 < v170)) {
							v344 = 0u32;
							'l61: loop {
								'b76: {
									v346 = 1200u32.wrapping_add(16u32.wrapping_mul(v344));
									v350 = (((v169.wrapping_add(((v346.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
									if ((((v350 & 8u32)) != 0u32)) {
										(((v169.wrapping_add(((v346.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(9u32);
										break 'b76;
									} else {
										break 'b76;
									}
								}
								if v158 {
									v367 = v344.wrapping_add(1u32);
									if v158 {
										if ((v367 < v170)) {
											v344 = v367;
											continue 'l61;
										} else {
											break 'b57;
										}
									} else {
										break 'b57;
									}
								} else {
									break 'b57;
								}
							}
						} else {
							break 'b57;
						}
					} else {
						break 'b57;
					}
				}
				'b72: {
					if v158 {
						if ((0u32 < v170)) {
							(v375, v376, v377, v378, v379, v380, v381, v382, v383, v384) = (v157, 0u32, splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(if v70 { u32::MAX } else { 0 }), splat(0u32 as u32));
							'l77: loop {
								'b92: {
									v386 = 1200u32.wrapping_add(16u32.wrapping_mul(v376));
									v389 = (((base_on(&v375, (v169.wrapping_add(((v386 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v393 = (((base_on(&v375, (v169.wrapping_add(((v386.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									v397 = (((base_on(&v375, (v169.wrapping_add(((v386.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v397 != 0u32)) {
										(v413, v414, v415, v416, v417, v418, v419, v420) = (v377, v378, v379, v380, v381, v382, v383, v384);
										break 'b92;
									} else {
										v425 = any(&v375);
										if v425 {
											v427 = i64360e489692eebb(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v375, v169, v170, v176, v376);
											if v425 {
												if ((0u32 < v393)) {
													(v430, v431, v432, v433, v434, v435, v436, v437, v438, v439) = (v375, 0u32, v377, v378, v379, v380, v381, v382, v383, v384);
													'l119: loop {
														'b132: {
															v445 = (((base_on(&v430, (v169.wrapping_add(((v176.wrapping_add(4u32.wrapping_mul(v389.wrapping_add(v431))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
															v449 = (((base_on(&v430, (v169.wrapping_add(((v445.wrapping_add(20u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
															if ((v449 == 0u32)) {
																v457 = bsl_r(v430, splat(0u32 as u32), v432);
																(v461, v462) = (v457, v433);
																break 'b132;
															} else {
																if ((v449 == 2u32)) {
																	v464 = bsl_r(v430, splat(3u32 as u32), v432);
																	(v461, v462) = (v464, v433);
																	break 'b132;
																} else {
																	'b147: {
																		v469 = (((base_on(&v430, (v169.wrapping_add(((v445.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																		if ((v469 == 4294967295u32)) {
																			v472 = bsl_r(v430, splat(1u32 as u32), v433);
																			v476 = v472;
																			break 'b147;
																		} else {
																			v474 = bsl_r(v430, splat(2u32 as u32), v433);
																			v476 = v474;
																			break 'b147;
																		}
																	}
																	v477 = bsl_r(v430, v476, v432);
																	(v461, v462) = (v477, v476);
																	break 'b132;
																}
															}
														}
														'b146: {
															if v427 {
																v480 = bsl_r(v430, ceq_r(v461, splat(3u32 as u32)), splat(if v427 { u32::MAX } else { 0 }));
																v483 = v480;
																break 'b146;
															} else {
																v483 = splat(if v427 { u32::MAX } else { 0 });
																break 'b146;
															}
														}
														'b157: {
															v484 = v483;
															v485 = and_r(v430, v484);
															v486 = bic_r(v430, v485);
															v487 = bic_r(v486, v156);
															v488 = any(&v487);
															if v488 {
																'b164: {
																	v491 = ceq_r(v461, splat(0u32 as u32));
																	v492 = and_r(v487, v491);
																	v493 = bic_r(v487, v491);
																	v495 = bsl_r(v492, add_r(v434, splat(1u32 as u32)), v434);
																	v497 = ceq_r(v461, splat(1u32 as u32));
																	v498 = and_r(v493, v497);
																	v499 = bic_r(v493, v497);
																	v501 = bsl_r(v498, add_r(v435, splat(1u32 as u32)), v435);
																	v502 = ceq_r(v461, splat(2u32 as u32));
																	v503 = v502;
																	v504 = and_r(v499, v503);
																	v505 = bic_r(v499, v503);
																	v507 = bsl_r(v504, add_r(v436, splat(1u32 as u32)), v436);
																	v509 = bsl_r(v505, add_r(v437, splat(1u32 as u32)), v437);
																	v510 = and_r(v487, v503);
																	v511 = any(&v510);
																	if v511 {
																		'b169: {
																			v527 = (((v169.wrapping_add(((v445.wrapping_add(48u32).wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v531 = (((v169.wrapping_add(((v445.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v532 = (v527 == v531);
																			if v532 {
																				v546 = splat(if v532 { u32::MAX } else { 0 });
																				break 'b169;
																			} else {
																				v543 = i9c71bf1a184c7a09(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v510, v169, v170, v176, v527, v531);
																				v544 = bsl_r(v510, splat(if v543 { u32::MAX } else { 0 }), splat(if v532 { u32::MAX } else { 0 }));
																				v546 = v544;
																				break 'b169;
																			}
																		}
																		v547 = bsl_r(v510, v546, v438);
																		v548 = (words1(v547)[first(&v510) & 15] != 0);
																		v549 = bsl_r(v510, splat(if v548 { u32::MAX } else { 0 }), v502);
																		(v535, v536) = (v549, v547);
																		break 'b164;
																	} else {
																		(v535, v536) = (v502, v438);
																		break 'b164;
																	}
																}
																v537 = v535;
																v538 = and_r(v487, v537);
																v540 = bsl_r(v538, add_r(v439, splat(1u32 as u32)), v439);
																(v514, v515, v516, v517, v518, v519) = (v495, v501, v507, v509, v536, v540);
																break 'b157;
															} else {
																(v514, v515, v516, v517, v518, v519) = (v434, v435, v436, v437, v438, v439);
																break 'b157;
															}
														}
														v520 = bic_r(v430, v156);
														v521 = any(&v520);
														if v521 {
															v551 = v431.wrapping_add(1u32);
															if v521 {
																if ((v551 < v393)) {
																	(v430, v431, v432, v433, v434, v435, v436, v437, v438, v439) = (v520, v551, v461, v462, v514, v515, v516, v517, v518, v519);
																	continue 'l119;
																} else {
																	(v413, v414, v415, v416, v417, v418, v419, v420) = (v461, v462, v514, v515, v516, v517, v518, v519);
																	break 'b92;
																}
															} else {
																(v413, v414, v415, v416, v417, v418, v419, v420) = (v461, v462, v514, v515, v516, v517, v518, v519);
																break 'b92;
															}
														} else {
															(v413, v414, v415, v416, v417, v418, v419, v420) = (v461, v462, v514, v515, v516, v517, v518, v519);
															break 'b92;
														}
													}
												} else {
													(v413, v414, v415, v416, v417, v418, v419, v420) = (v377, v378, v379, v380, v381, v382, v383, v384);
													break 'b92;
												}
											} else {
												(v413, v414, v415, v416, v417, v418, v419, v420) = (v377, v378, v379, v380, v381, v382, v383, v384);
												break 'b92;
											}
										} else {
											(v413, v414, v415, v416, v417, v418, v419, v420) = (v377, v378, v379, v380, v381, v382, v383, v384);
											break 'b92;
										}
									}
								}
								v421 = bic_r(v375, v156);
								v422 = any(&v421);
								if v422 {
									v559 = v376.wrapping_add(1u32);
									if v422 {
										if ((v559 < v170)) {
											(v375, v376, v377, v378, v379, v380, v381, v382, v383, v384) = (v421, v559, v413, v414, v415, v416, v417, v418, v419, v420);
											continue 'l77;
										} else {
											(v400, v401, v402, v403, v404) = (v415, v416, v417, v420, v418);
											break 'b72;
										}
									} else {
										(v400, v401, v402, v403, v404) = (v415, v416, v417, v420, v418);
										break 'b72;
									}
								} else {
									(v400, v401, v402, v403, v404) = (v415, v416, v417, v420, v418);
									break 'b72;
								}
							}
						} else {
							(v400, v401, v402, v403, v404) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
							break 'b72;
						}
					} else {
						(v400, v401, v402, v403, v404) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
						break 'b72;
					}
				}
				v405 = bic_r(v157, v156);
				v406 = any(&v405);
				if v406 {
					'b97: {
						v568 = add_r(splat(v178 as u32), mul_r(splat(4u32 as u32), v400));
						v570 = add_r(v568, mul_r(splat(4u32 as u32), v401));
						v572 = add_r(v570, mul_r(splat(4u32 as u32), v402));
						if v406 {
							if ((0u32 < v170)) {
								(v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588, v589, v590, v591, v592, v593) = (v405, 0u32, splat(0u32 as u32), splat64(v87 as u64), splat64(v87 as u64), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(if v70 { u32::MAX } else { 0 }), splat(0u32 as u32), v403, splat(0u32 as u32), splat(0u32 as u32));
								'l106: loop {
									'b120: {
										v595 = 1200u32.wrapping_add(16u32.wrapping_mul(v576));
										v598 = (((base_on(&v575, (v169.wrapping_add(((v595 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v602 = (((base_on(&v575, (v169.wrapping_add(((v595.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v606 = (((base_on(&v575, (v169.wrapping_add(((v595.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										if ((v606 != 0u32)) {
											v645 = bsl_r(v575, add_r(v577, splat(1u32 as u32)), v577);
											v646 = (cx.fp as u64).wrapping_add(45568);
											if any(&v575) { core::ptr::copy((v94 as u64) as *const u8, (v646 as u64) as *mut u8, 176); }
											v648 = ic52a541b0b1835ca(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v575, v646, v166, v576);
											v649 = (cx.fp as u64).wrapping_add(51968);
											ie730fe2d3e71e2a2(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v575, v646, v648);
											v651 = (cx.fp as u64).wrapping_add(64000);
											if any(&v575) { core::ptr::copy((v651 as u64) as *const u8, (v649 as u64) as *mut u8, 80); }
											v653 = id8c0fff25ff25d86(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v575, v649, v576, 0u32);
											v654 = bsl_w(v575, splat64(v653 as u64), v578);
											v656 = (words1((lo::<1, 2>(v654)))[first(&v575) & 15] as i32);
											if any(&v575) { core::ptr::copy((v94 as u64) as *const u8, (v646 as u64) as *mut u8, 176); }
											v658 = ic52a541b0b1835ca(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v575, v646, v166, v576);
											ie730fe2d3e71e2a2(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v575, v646, v658);
											if any(&v575) { core::ptr::copy((v651 as u64) as *const u8, (v649 as u64) as *mut u8, 80); }
											v661 = id8c0fff25ff25d86(Cx { fp: cx.fp.wrapping_add(55296), ..cx }, v575, v649, v576, 1u32);
											v662 = bsl_w(v575, splat64(v661 as u64), v579);
											v664 = (words1((lo::<1, 2>(v662)))[first(&v575) & 15] as u32);
											v665 = ceq_r(v580, splat(0u32 as u32));
											v667 = orr_r(v665, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(splat(v656 as u32).0[r]), vreinterpretq_s32_u32(v581.0[r])))));
											v668 = ceq_r(splat(v656 as u32), v581);
											v672 = orr_r(v667, and_r(v668, clt_r(splat(v664 as u32), v582)));
											v673 = and_r(v575, v672);
											v674 = bsl_r(v673, splat(v656 as u32), v581);
											v675 = bsl_r(v673, splat(v664 as u32), v582);
											v676 = bsl_r(v673, splat(v606 as u32), v580);
											(v624, v625, v626, v627, v628, v629, v630, v631, v632, v633, v634, v635, v636, v637, v638, v639, v640) = (v645, v654, v662, v676, v674, v675, v583, v584, v585, v586, v587, v588, v589, v590, v591, v592, v593);
											break 'b120;
										} else {
											v678 = any(&v575);
											if v678 {
												v680 = i64360e489692eebb(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v575, v169, v170, v176, v576);
												if v678 {
													if ((0u32 < v602)) {
														(v683, v684, v685, v686, v687, v688, v689, v690, v691, v692, v693, v694, v695) = (v575, 0u32, v583, v584, v585, v586, v587, v588, v589, v590, v591, v592, v593);
														'l145: loop {
															'b152: {
																v696 = v598.wrapping_add(v684);
																v701 = (((base_on(&v683, (v169.wrapping_add(((v176.wrapping_add(4u32.wrapping_mul(v696)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																v705 = (((base_on(&v683, (v169.wrapping_add(((v701.wrapping_add(24u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																v706 = v701.wrapping_add(48u32);
																v710 = (((base_on(&v683, (v169.wrapping_add(((v701.wrapping_add(20u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																if ((v710 == 0u32)) {
																	v718 = bsl_r(v683, splat(0u32 as u32), v685);
																	(v722, v723) = (v718, v686);
																	break 'b152;
																} else {
																	if ((v710 == 2u32)) {
																		v725 = bsl_r(v683, splat(3u32 as u32), v685);
																		(v722, v723) = (v725, v686);
																		break 'b152;
																	} else {
																		'b168: {
																			v730 = (((base_on(&v683, (v169.wrapping_add(((v701.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																			if ((v730 == 4294967295u32)) {
																				v733 = bsl_r(v683, splat(1u32 as u32), v686);
																				v737 = v733;
																				break 'b168;
																			} else {
																				v735 = bsl_r(v683, splat(2u32 as u32), v686);
																				v737 = v735;
																				break 'b168;
																			}
																		}
																		v738 = bsl_r(v683, v737, v685);
																		(v722, v723) = (v738, v737);
																		break 'b152;
																	}
																}
															}
															'b167: {
																if v680 {
																	v741 = bsl_r(v683, ceq_r(v722, splat(3u32 as u32)), splat(if v680 { u32::MAX } else { 0 }));
																	v744 = v741;
																	break 'b167;
																} else {
																	v744 = splat(if v680 { u32::MAX } else { 0 });
																	break 'b167;
																}
															}
															'b177: {
																v745 = v744;
																v746 = and_r(v683, v745);
																v747 = bic_r(v683, v746);
																v748 = bic_r(v747, v156);
																v749 = any(&v748);
																if v749 {
																	v753 = v169.wrapping_add(((v701.wrapping_add(8u32) as u64)));
																	v754 = (((v753 as u64)) as *const u32).read_unaligned();
																	(v769, v770, v771) = (v748, 0u32, splat(4294967295u32 as u32));
																	'l176: loop {
																		'b184: {
																			v772 = any(&v769);
																			if v772 {
																				'b187: {
																					v801 = (v770 < 8u32);
																					if v801 {
																						v805 = bsl_r(v769, ceq_r(v771, splat(4294967295u32 as u32)), splat(if v801 { u32::MAX } else { 0 }));
																						v808 = v805;
																						break 'b187;
																					} else {
																						v808 = splat(if v801 { u32::MAX } else { 0 });
																						break 'b187;
																					}
																				}
																				v809 = v808;
																				v810 = and_r(v769, v809);
																				v811 = any(&v810);
																				if v811 {
																					'b201: {
																						if ((v754 != 0u32)) {
																							v821 = (((v169.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(v770))) as u64))) as u64)) as *const u32).read_unaligned();
																							if ((v821 == v754)) {
																								v825 = bsl_r(v810, splat(v770 as u32), v771);
																								v828 = v825;
																								break 'b201;
																							} else {
																								v828 = v771;
																								break 'b201;
																							}
																						} else {
																							v828 = v771;
																							break 'b201;
																						}
																					}
																					v829 = bic_r(v810, v156);
																					v830 = any(&v829);
																					if v830 {
																						v832 = v770.wrapping_add(1u32);
																						(v769, v770, v771) = (v829, v832, v828);
																						continue 'l176;
																					} else {
																						v774 = v828;
																						break 'b184;
																					}
																				} else {
																					v774 = v771;
																					break 'b184;
																				}
																			} else {
																				v774 = v771;
																				break 'b184;
																			}
																		}
																		'b194: {
																			v775 = bic_r(v748, v156);
																			if any(&v775) { (((v169.wrapping_add(((v701.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v774)[last(&v775)] as u32)); }
																			v780 = ceq_r(v774, splat(4294967295u32 as u32));
																			v781 = ceq_r(v722, splat(0u32 as u32));
																			v783 = and_r(v780, v781);
																			v784 = and_r(v775, v783);
																			v786 = bsl_r(v784, add_r(v687, splat(1u32 as u32)), v687);
																			v789 = v169.wrapping_add(((v701.wrapping_add(28u32) as u64)));
																			v790 = (((base_on(&v775, (v789 as u64)) as u64)) as *const u32).read_unaligned();
																			v792 = cgt_r(splat(v790 as u32), v688);
																			v793 = and_r(v775, v792);
																			v794 = (((base_on(&v793, (v789 as u64)) as u64)) as *const u32).read_unaligned();
																			v795 = bsl_r(v793, splat(v794 as u32), v688);
																			v796 = v781;
																			v797 = and_r(v775, v796);
																			v798 = bic_r(v775, v796);
																			v799 = any(&v797);
																			if v799 {
																				v836 = bsl_r(v797, add_r(v689, splat(1u32 as u32)), v689);
																				v838 = add_r(splat(v178 as u32), mul_r(splat(4u32 as u32), v689));
																				{ let i = words1(v838); stj_u32(v797, splat(v696 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																				v844 = v836;
																				break 'b194;
																			} else {
																				v844 = v689;
																				break 'b194;
																			}
																		}
																		'b204: {
																			v845 = any(&v798);
																			if v845 {
																				'b207: {
																					v848 = ceq_r(v722, splat(1u32 as u32));
																					v849 = and_r(v798, v848);
																					v850 = bic_r(v798, v848);
																					v851 = any(&v849);
																					if v851 {
																						v862 = bsl_r(v849, add_r(v690, splat(1u32 as u32)), v690);
																						v864 = add_r(v568, mul_r(splat(4u32 as u32), v690));
																						{ let i = words1(v864); stj_u32(v849, splat(v696 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																						v870 = v862;
																						break 'b207;
																					} else {
																						v870 = v690;
																						break 'b207;
																					}
																				}
																				v871 = any(&v850);
																				if v871 {
																					'b222: {
																						v873 = ceq_r(v722, splat(2u32 as u32));
																						v874 = v873;
																						v875 = and_r(v850, v874);
																						v876 = any(&v875);
																						if v876 {
																							'b225: {
																								v882 = (((v169.wrapping_add(((v706.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																								v883 = (((v753 as u64)) as *const u32).read_unaligned();
																								v884 = (v882 == v883);
																								if v884 {
																									v898 = splat(if v884 { u32::MAX } else { 0 });
																									break 'b225;
																								} else {
																									v895 = i9c71bf1a184c7a09(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v875, v169, v170, v176, v882, v883);
																									v896 = bsl_r(v875, splat(if v895 { u32::MAX } else { 0 }), splat(if v884 { u32::MAX } else { 0 }));
																									v898 = v896;
																									break 'b225;
																								}
																							}
																							v899 = bsl_r(v875, v898, v691);
																							v900 = (words1(v899)[first(&v875) & 15] != 0);
																							v901 = bsl_r(v875, splat(if v900 { u32::MAX } else { 0 }), v873);
																							(v887, v888) = (v901, v899);
																							break 'b222;
																						} else {
																							(v887, v888) = (v873, v691);
																							break 'b222;
																						}
																					}
																					'b229: {
																						v889 = v887;
																						v890 = and_r(v850, v889);
																						v891 = bic_r(v850, v889);
																						v892 = any(&v890);
																						if v892 {
																							v904 = bsl_r(v890, add_r(v692, splat(1u32 as u32)), v692);
																							v906 = add_r(v570, mul_r(splat(4u32 as u32), v692));
																							{ let i = words1(v906); stj_u32(v890, splat(v696 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v912 = v904;
																							break 'b229;
																						} else {
																							v912 = v692;
																							break 'b229;
																						}
																					}
																					v913 = any(&v891);
																					if v913 {
																						'b240: {
																							v915 = and_r(v891, v874);
																							v916 = bic_r(v891, v874);
																							v917 = any(&v915);
																							if v917 {
																								v921 = bsl_r(v915, add_r(v693, splat(1u32 as u32)), v693);
																								v923 = add_r(v570, mul_r(splat(4u32 as u32), v693));
																								{ let i = words1(v923); stj_u32(v915, splat(v696 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								v929 = v921;
																								break 'b240;
																							} else {
																								v929 = v693;
																								break 'b240;
																							}
																						}
																						v930 = any(&v916);
																						if v930 {
																							v933 = bsl_r(v916, add_r(v694, splat(1u32 as u32)), v694);
																							v935 = add_r(v572, mul_r(splat(4u32 as u32), v694));
																							{ let i = words1(v935); stj_u32(v916, splat(v696 as u32), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							(v854, v855, v856, v857, v858) = (v870, v888, v912, v929, v933);
																							break 'b204;
																						} else {
																							(v854, v855, v856, v857, v858) = (v870, v888, v912, v929, v694);
																							break 'b204;
																						}
																					} else {
																						(v854, v855, v856, v857, v858) = (v870, v888, v912, v693, v694);
																						break 'b204;
																					}
																				} else {
																					(v854, v855, v856, v857, v858) = (v870, v691, v692, v693, v694);
																					break 'b204;
																				}
																			} else {
																				(v854, v855, v856, v857, v858) = (v690, v691, v692, v693, v694);
																				break 'b204;
																			}
																		}
																		'b214: {
																			v859 = any(&v775);
																			if v859 {
																				if ((0u32 < v705)) {
																					(v941, v942, v943, v944) = (v775, splat(v706 as u32), v695, 0u32);
																					'l217: loop {
																						'b228: {
																							v947 = ld_u32(base_on(&v941, 0u64.wrapping_add((v169 as u64))), ix_on(v941, v942), 1);
																							v948 = add_r(v942, splat(4u32 as u32));
																							v951 = ld_u32(base_on(&v941, 0u64.wrapping_add((v169 as u64))), ix_on(v941, v948), 1);
																							v952 = add_r(v942, splat(8u32 as u32));
																							v955 = ld_u32(base_on(&v941, 0u64.wrapping_add((v169 as u64))), ix_on(v941, v952), 1);
																							v956 = add_r(v942, splat(12u32 as u32));
																							v959 = ld_u32(base_on(&v941, 0u64.wrapping_add((v169 as u64))), ix_on(v941, v956), 1);
																							v960 = add_r(v942, splat(28u32 as u32));
																							v963 = ld_u32(base_on(&v941, 0u64.wrapping_add((v169 as u64))), ix_on(v941, v960), 1);
																							v964 = cne_r(v947, splat(5u32 as u32));
																							v966 = and_r(v964, cne_r(v947, splat(7u32 as u32)));
																							v969 = and_r(v966, ceq_r(and_r(v959, splat(255u32 as u32)), splat(255u32 as u32)));
																							v971 = and_r(v969, cne_r(v963, splat(0u32 as u32)));
																							v972 = v971;
																							v973 = and_r(v941, v972);
																							v974 = any(&v973);
																							if v974 {
																								v986 = orr_r(v955, R(core::array::from_fn(|r| vshlq_u32(v963.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
																								v987 = (words1(v951)[first(&v973) & 15] as u32);
																								v988 = (words1(v986)[first(&v973) & 15] as u32);
																								v989 = i6920af7e99f88e69(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v973, v169, v172, v174, v987, v988);
																								v990 = bsl_r(v973, splat(if v989 { u32::MAX } else { 0 }), v971);
																								v993 = v990;
																								break 'b228;
																							} else {
																								v993 = v971;
																								break 'b228;
																							}
																						}
																						v994 = v993;
																						v995 = and_r(v941, v994);
																						v997 = bsl_r(v995, add_r(v943, splat(1u32 as u32)), v943);
																						v1002 = bsl_r(v941, add_r(v942, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v955)))), v942);
																						v1003 = bic_r(v941, v156);
																						v1004 = any(&v1003);
																						if v1004 {
																							v1006 = v944.wrapping_add(1u32);
																							if v1004 {
																								if ((v1006 < v705)) {
																									(v941, v942, v943, v944) = (v1003, v1002, v997, v1006);
																									continue 'l217;
																								} else {
																									(v976, v977) = (v1002, v997);
																									break 'b214;
																								}
																							} else {
																								(v976, v977) = (v1002, v997);
																								break 'b214;
																							}
																						} else {
																							(v976, v977) = (v1002, v997);
																							break 'b214;
																						}
																					}
																				} else {
																					(v976, v977) = (splat(v706 as u32), v695);
																					break 'b214;
																				}
																			} else {
																				(v976, v977) = (splat(v706 as u32), v695);
																				break 'b214;
																			}
																		}
																		v978 = bic_r(v775, v156);
																		if v680 {
																			v1014 = add_r(v976, splat(12u32 as u32));
																			v1016 = add64(splat64(v169 as u64), cat_w(v1014, R([vdupq_n_u32(0); 1])));
																			v1017 = ld_u32(base_on(&v978, 0u64.wrapping_add((v169 as u64))), ix_on(v978, v1014), 1);
																			{ let i = words1(v1014); stj_u32(v978, orr_r(v1017, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			(v757, v758, v759, v760, v761, v762, v763, v764, v765) = (v786, v795, v844, v854, v855, v856, v857, v858, v977);
																			break 'b177;
																		} else {
																			(v757, v758, v759, v760, v761, v762, v763, v764, v765) = (v786, v795, v844, v854, v855, v856, v857, v858, v977);
																			break 'b177;
																		}
																	}
																} else {
																	(v757, v758, v759, v760, v761, v762, v763, v764, v765) = (v687, v688, v689, v690, v691, v692, v693, v694, v695);
																	break 'b177;
																}
															}
															v766 = bic_r(v683, v156);
															v767 = any(&v766);
															if v767 {
																v1022 = v684.wrapping_add(1u32);
																if v767 {
																	if ((v1022 < v602)) {
																		(v683, v684, v685, v686, v687, v688, v689, v690, v691, v692, v693, v694, v695) = (v766, v1022, v722, v723, v757, v758, v759, v760, v761, v762, v763, v764, v765);
																		continue 'l145;
																	} else {
																		(v624, v625, v626, v627, v628, v629, v630, v631, v632, v633, v634, v635, v636, v637, v638, v639, v640) = (v577, v578, v579, v580, v581, v582, v722, v723, v757, v758, v759, v760, v761, v762, v763, v764, v765);
																		break 'b120;
																	}
																} else {
																	(v624, v625, v626, v627, v628, v629, v630, v631, v632, v633, v634, v635, v636, v637, v638, v639, v640) = (v577, v578, v579, v580, v581, v582, v722, v723, v757, v758, v759, v760, v761, v762, v763, v764, v765);
																	break 'b120;
																}
															} else {
																(v624, v625, v626, v627, v628, v629, v630, v631, v632, v633, v634, v635, v636, v637, v638, v639, v640) = (v577, v578, v579, v580, v581, v582, v722, v723, v757, v758, v759, v760, v761, v762, v763, v764, v765);
																break 'b120;
															}
														}
													} else {
														(v624, v625, v626, v627, v628, v629, v630, v631, v632, v633, v634, v635, v636, v637, v638, v639, v640) = (v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588, v589, v590, v591, v592, v593);
														break 'b120;
													}
												} else {
													(v624, v625, v626, v627, v628, v629, v630, v631, v632, v633, v634, v635, v636, v637, v638, v639, v640) = (v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588, v589, v590, v591, v592, v593);
													break 'b120;
												}
											} else {
												(v624, v625, v626, v627, v628, v629, v630, v631, v632, v633, v634, v635, v636, v637, v638, v639, v640) = (v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588, v589, v590, v591, v592, v593);
												break 'b120;
											}
										}
									}
									v641 = bic_r(v575, v156);
									v642 = any(&v641);
									if v642 {
										v1030 = v576.wrapping_add(1u32);
										if v642 {
											if ((v1030 < v170)) {
												(v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586, v587, v588, v589, v590, v591, v592, v593) = (v641, v1030, v624, v625, v626, v627, v628, v629, v630, v631, v632, v633, v634, v635, v636, v637, v638, v639, v640);
												continue 'l106;
											} else {
												(v609, v610, v611, v612, v613, v614, v615) = (v640, v624, v633, v632, v627, v628, v629);
												break 'b97;
											}
										} else {
											(v609, v610, v611, v612, v613, v614, v615) = (v640, v624, v633, v632, v627, v628, v629);
											break 'b97;
										}
									} else {
										(v609, v610, v611, v612, v613, v614, v615) = (v640, v624, v633, v632, v627, v628, v629);
										break 'b97;
									}
								}
							} else {
								(v609, v610, v611, v612, v613, v614, v615) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32));
								break 'b97;
							}
						} else {
							(v609, v610, v611, v612, v613, v614, v615) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32));
							break 'b97;
						}
					}
					v616 = bic_r(v405, v156);
					v617 = any(&v616);
					if v617 {
						'b123: {
							(((v169.wrapping_add(476u64) as u64)) as *mut u32).write_unaligned((words1(v609)[last(&v616)] as u32));
							(((v169.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words1(v610)[last(&v616)] as u32));
							(((v169.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words1(v611)[last(&v616)] as u32));
							(((v169.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words1(v400)[last(&v616)] as u32));
							(((v177 as u64)) as *mut u32).write_unaligned(v178);
							(((v169.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words1(v401)[last(&v616)] as u32));
							(((v169.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words1(v568)[last(&v616)] as u32));
							(((v169.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words1(v402)[last(&v616)] as u32));
							(((v169.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words1(v570)[last(&v616)] as u32));
							(((v169.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words1(v404)[last(&v616)] as u32));
							(((v169.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words1(v572)[last(&v616)] as u32));
							(((v169.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words1(v612)[last(&v616)] as u32));
							(((v169.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words1(v403)[last(&v616)] as u32));
							v1064 = cne_r(v613, splat(0u32 as u32));
							v1065 = and_r(v616, v1064);
							v1066 = any(&v1065);
							if v1066 {
								(((v169.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words1(v613)[last(&v1065)] as u32));
								(((v169.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words1(v614)[last(&v1065)] as i32));
								(((v169.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words1(v615)[last(&v1065)] as u32));
								break 'b123;
							} else {
								break 'b123;
							}
						}
						v1077 = v119.wrapping_add(408u64);
						v1079 = (((v169.wrapping_add(492u64) as u64)) as *const u32).read_unaligned();
						(((v1077 as u64)) as *mut u32).write_unaligned(v1079.wrapping_sub(320u32));
						v1083 = cne_r(v610, splat(0u32 as u32));
						v1084 = and_r(v616, v1083);
						v1085 = any(&v1084);
						if v1085 {
							v1087 = v119.wrapping_add(360u64);
							(((v1087 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v613))[last(&v1084)] as u32));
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

/// `wave_gate_pick_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i09da2a1217fd23bc(cx: Cx) {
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
	i835d95728b746004(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `drop_parts_drop_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i09fd119f55daab19(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v133: u32;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: u32;
	let mut v143: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 15] as u64);
				v62 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
				if ((v62 != 0u64)) {
					(((v62 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v70, v71, v72, v73) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v79 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v113 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v114 = bsl_r(v53, v113, v71);
								v115 = (words1(v114)[first(&v53) & 15] != 0);
								v117 = bsl_r(v53, splat(if ((!v115)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
								(v101, v102) = (v117, v114);
								break 'b18;
							} else {
								(v101, v102) = (splat(if v87 { u32::MAX } else { 0 }), v71);
								break 'b18;
							}
						}
						'b22: {
							v103 = v101;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v122 = v80.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v103);
							if v105 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v104, 176);
								v132 = bsl_r(v104, splat(1u32 as u32), v72);
								v133 = 1u32;
								v134 = bsl_r(v104, splat(v133 as u32), v73);
								(v137, v138) = (v134, v132);
								break 'b25;
							} else {
								(v137, v138) = (v73, v72);
								break 'b25;
							}
						}
						v139 = bsl_r(v128, splat(0u32 as u32), v137);
						v140 = (words1(v139)[first(&v53) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
						if v54 {
							v143 = v70.wrapping_add(1u32);
							if v54 {
								if ((v143 < v43)) {
									(v70, v71, v72, v73) = (v143, v102, v138, v139);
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

/// `enc_form`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a434c283a47f86e(cx: Cx, k: R<1>, a0: u32, a1: i64, a2: i64) -> i64 {
	let mut v2: R<1>;
	let mut v16: i64;
	let mut v18: i64;
	let mut v22: i64;
	let mut v26: u64;
	let mut v29: i64;
	let mut v34: u64;
	let mut v38: i64;
	let mut v40: i64;
	let mut v42: i64;
	'b3: {
		v2 = k;
		if ((a0 == 0u32)) {
			v16 = a1;
			break 'b3;
		} else {
			if ((a0 == 1u32)) {
				v18 = a1.wrapping_shr((18i64 as i64) as u32);
				v16 = v18;
				break 'b3;
			} else {
				if ((a0 == 2u32)) {
					v22 = (a1 & (262143i64 as i64));
					v16 = v22;
					break 'b3;
				} else {
					if ((a0 == 3u32)) {
						v26 = (a1 as u64);
						v29 = (v26.wrapping_sub(((a2 as u64))) as i64);
						v16 = v29;
						break 'b3;
					} else {
						if ((a0 == 4u32)) {
							v34 = (a1.wrapping_shr((18i64 as i64) as u32) as u64);
							v38 = (v34.wrapping_sub(((a2.wrapping_shr((18i64 as i64) as u32) as u64))) as i64);
							v16 = v38;
							break 'b3;
						} else {
							v40 = (a1 & (262143i64 as i64));
							v42 = v40.wrapping_sub(((a2 & (262143i64 as i64))));
							v16 = v42;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v16;
}

/// `phase_ixopen`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a63b6418a7b5538(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v2: R<1>;
	let mut v7: u32;
	let mut v8: R<1>;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v30: u32;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: u64;
	let mut v47: u64;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v56: R<1>;
	let mut v57: u32;
	let mut v58: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v76: R<2>;
	let mut v78: u64;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: u64;
	let mut v82: R<2>;
	let mut v84: u64;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v93: u32;
	let mut v98: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<2>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<2>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<2>;
	let mut v184: u64;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v151: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v200: R<1>;
	let mut v204: R<1>;
	let mut v207: R<1>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v261: u32;
	let mut v212: R<2>;
	let mut v213: R<1>;
	let mut v216: R<1>;
	let mut v217: R<2>;
	let mut v218: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v225: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v239: R<1>;
	let mut v241: R<2>;
	let mut v242: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	v2 = k;
	v7 = 0u32;
	v8 = R([vdupq_n_u32(0); 1]);
	v26 = fla((cx.fp as u64).wrapping_add(256), 472);
	cpy(at((cx.fp as u64).wrapping_add(256), iota(0), 472), l64(a1), &v2, 472);
	(v29, v30, v31, v32, v33, v34) = (v2, 0u32, v8, splat(v7 as u32), splat(v7 as u32), splat(v7 as u32));
	'l1: loop {
		v35 = any(&v29);
		if v35 {
			v37 = ld_u32(((cx.fp as u64).wrapping_add(256)) as *const u8, iota(0), 472);
			v39 = clt_r(splat(v30 as u32), v37);
			v40 = and_r(v29, v39);
			v41 = any(&v40);
			if v41 {
				v44 = if049e1b0fd98f8d0(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v40, a0, v26, splat(v30 as u32));
				v45 = add64(v26, splat64(16u64 as u64));
				v46 = (v30 as u64);
				v47 = v46.wrapping_mul(4u64);
				v49 = ld_u32(((cx.fp as u64).wrapping_add(256).wrapping_add(16u64).wrapping_add((v47 as u64))) as *const u8, iota(0), 472);
				v50 = add_r(v44, splat(0u32 as u32));
				{ let i = words1(v50); stj_u32(v40, v49, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				(v56, v57) = (v40, 0u32);
				'l6: loop {
					'b11: {
						v58 = any(&v56);
						if v58 {
							v69 = clt_r(splat(v57 as u32), v49);
							v70 = and_r(v56, v69);
							v71 = any(&v70);
							if v71 {
								v76 = add64(add64(splat64(a0 as u64), cat_w(v44, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
								v78 = (2u32.wrapping_mul(v57) as u64);
								v79 = add64(v76, splat64(v78 as u64));
								v80 = add64(v26, splat64(56u64 as u64));
								v81 = v46.wrapping_mul(32u64);
								v82 = add64(v80, splat64(v81 as u64));
								v84 = ((v57 as u64)).wrapping_mul(4u64);
								v86 = ld_u32(((cx.fp as u64).wrapping_add(256).wrapping_add(56u64).wrapping_add((v81 as u64)).wrapping_add((v84 as u64))) as *const u8, iota(0), 472);
								{ let i = words1(v44); stj_u16(v70, and_r(v86, splat(0xffff)), |j| ((0u64.wrapping_add((a0 as u64)).wrapping_add(8u64).wrapping_add((v78 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v89 = bic_r(v70, v31);
								v90 = any(&v89);
								if v90 {
									v93 = v57.wrapping_add(1u32);
									(v56, v57) = (v89, v93);
									continue 'l6;
								} else {
									break 'b11;
								}
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					'b18: {
						v60 = bic_r(v40, v31);
						v61 = fla((cx.fp as u64).wrapping_add(260), 472);
						v62 = ld_u32(((cx.fp as u64).wrapping_add(260)) as *const u8, iota(0), 472);
						v64 = cge_r(splat(v30 as u32), v62);
						v65 = and_r(v60, v64);
						v66 = any(&v65);
						if v66 {
							'b19: {
								v98 = ld_u32(((cx.fp as u64).wrapping_add(256).wrapping_add(36u64).wrapping_add((v47 as u64))) as *const u8, iota(0), 472);
								v101 = cne_r(and_r(v98, splat(2u32 as u32)), splat(0u32 as u32));
								v102 = and_r(v65, v101);
								v103 = bic_r(v65, v101);
								v104 = any(&v102);
								if v104 {
									v115 = fla((cx.fp as u64).wrapping_add(476), 472);
									v116 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 472);
									v120 = bsl_r(v102, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v116, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))), v32);
									v123 = v120;
									break 'b19;
								} else {
									v123 = v32;
									break 'b19;
								}
							}
							v124 = bsl_r(v103, splat(0u32 as u32), v123);
							v127 = cne_r(and_r(v98, splat(4u32 as u32)), splat(0u32 as u32));
							v128 = and_r(v65, v127);
							v129 = bic_r(v65, v127);
							v130 = fla((cx.fp as u64).wrapping_add(476), 472);
							v131 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 472);
							v133 = bsl_r(v129, splat(0u32 as u32), bsl_r(v128, v131, v33));
							v134 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 472);
							v136 = i51d8653eda2a1eff(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v65, a2, 1u32, mul_r(splat(4u32 as u32), v134), splat(8u32 as u32));
							v138 = i51d8653eda2a1eff(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v65, a2, 1u32, mul_r(splat(8u32 as u32), v124), splat(8u32 as u32));
							v139 = i51d8653eda2a1eff(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v65, a2, 1u32, v133, splat(8u32 as u32));
							v140 = ceq_r(v136, splat(4294967295u32 as u32));
							v142 = orr_r(v140, ceq_r(v138, splat(4294967295u32 as u32)));
							v145 = orr_r(v142, ceq_r(v139, splat(4294967295u32 as u32)));
							v146 = and_r(v65, v145);
							v147 = orr_r(v31, v146);
							v148 = bic_r(v65, v147);
							v149 = any(&v148);
							if v149 {
								v151 = add_r(v44, splat(4u32 as u32));
								{ let i = words1(v151); stj_u32(v148, splat(2u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v155 = add_r(v44, splat(40u32 as u32));
								v156 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 472);
								ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v148, a0, v155, v136, v156, 4u32);
								ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v148, a0, add_r(v44, splat(56u32 as u32)), v138, v124, 8u32);
								ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v148, a0, add_r(v44, splat(72u32 as u32)), v139, v133, 1u32);
								(v107, v108, v109, v110) = (v148, v147, v124, v133);
								break 'b18;
							} else {
								(v107, v108, v109, v110) = (v8, v147, v124, v133);
								break 'b18;
							}
						} else {
							(v107, v108, v109, v110) = (v8, v31, v32, v33);
							break 'b18;
						}
					}
					'b26: {
						v111 = bic_r(v60, v107);
						v112 = bic_r(v111, v108);
						v113 = any(&v112);
						if v113 {
							'b27: {
								v164 = ceq_r(v49, splat(1u32 as u32));
								v165 = v164;
								v166 = and_r(v112, v165);
								v167 = fla((cx.fp as u64).wrapping_add(472), 472);
								v168 = ld_u32(((cx.fp as u64).wrapping_add(472)) as *const u8, iota(0), 472);
								v169 = add_r(v168, splat(32u32 as u32));
								v172 = ld_u32(base_on(&v166, 0u64.wrapping_add((a0 as u64))), ix_on(v166, v169), 1);
								v174 = and_r(v164, ceq_r(v172, splat(1u32 as u32)));
								v175 = v174;
								v176 = and_r(v112, v175);
								v177 = ld_u32(((cx.fp as u64).wrapping_add(472)) as *const u8, iota(0), 472);
								v181 = ld_u16(base_on(&v176, 0u64.wrapping_add((a0 as u64)).wrapping_add(16u64)), ix_on(v176, v177), 1);
								v182 = v181;
								v183 = add64(v26, splat64(56u64 as u64));
								v184 = v46.wrapping_mul(32u64);
								v187 = ld_u32(((cx.fp as u64).wrapping_add(256).wrapping_add(56u64).wrapping_add((v184 as u64)).wrapping_add(0u64)) as *const u8, iota(0), 472);
								v190 = and_r(v174, ceq_r(v182, v187));
								v191 = and_r(v112, v190);
								v192 = any(&v191);
								if v192 {
									v200 = add_r(v44, splat(4u32 as u32));
									{ let i = words1(v200); stj_u32(v191, splat(1u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v204 = orr_r(v107, v191);
									v207 = v204;
									break 'b27;
								} else {
									v207 = v107;
									break 'b27;
								}
							}
							v208 = bic_r(v112, v207);
							v209 = bic_r(v208, v108);
							v210 = any(&v209);
							if v210 {
								v212 = fla((cx.fp as u64).wrapping_add(484), 472);
								v213 = ld_u32(((cx.fp as u64).wrapping_add(484)) as *const u8, iota(0), 472);
								v216 = i51d8653eda2a1eff(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v209, a2, 1u32, mul_r(splat(4u32 as u32), add_r(v213, splat(1u32 as u32))), splat(8u32 as u32));
								v217 = fla((cx.fp as u64).wrapping_add(476), 472);
								v218 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 472);
								v220 = cgt_r(v218, splat(1u32 as u32));
								v221 = and_r(v209, v220);
								v222 = bic_r(v209, v220);
								v223 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 472);
								v225 = bsl_r(v222, splat(1u32 as u32), bsl_r(v221, v223, v34));
								v227 = i7caa12d1a3f24fa3(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v209, a2, 1u32, mul_r(splat(8u32 as u32), v225), 8u32);
								v228 = ceq_r(v216, splat(4294967295u32 as u32));
								v231 = orr_r(v228, ceq_r(v227, splat(4294967295u32 as u32)));
								v232 = and_r(v209, v231);
								v233 = orr_r(v108, v232);
								v234 = bic_r(v209, v207);
								v235 = bic_r(v234, v233);
								v236 = any(&v235);
								if v236 {
									v239 = add_r(v44, splat(24u32 as u32));
									v241 = add64(splat64(a0 as u64), cat_w(v239, R([vdupq_n_u32(0); 1])));
									v242 = ld_u32(((cx.fp as u64).wrapping_add(484)) as *const u8, iota(0), 472);
									{ let i = words1(v239); stj_u64(v235, cat_w(sub_r(v242, splat(1u32 as u32)), R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v246 = add_r(v44, splat(32u32 as u32));
									v247 = ld_u32(((cx.fp as u64).wrapping_add(484)) as *const u8, iota(0), 472);
									ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v235, a0, v246, v216, add_r(v247, splat(1u32 as u32)), 4u32);
									v250 = add_r(v44, splat(40u32 as u32));
									v251 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 472);
									ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v235, a0, v250, v227, v251, 4u32);
									v253 = add_r(v44, splat(48u32 as u32));
									v254 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 472);
									v256 = add_r(v227, mul_r(splat(4u32 as u32), v254));
									v257 = ld_u32(((cx.fp as u64).wrapping_add(476)) as *const u8, iota(0), 472);
									ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v235, a0, v253, v256, v257, 4u32);
									(v195, v196) = (v233, v225);
									break 'b26;
								} else {
									(v195, v196) = (v233, v225);
									break 'b26;
								}
							} else {
								(v195, v196) = (v108, v34);
								break 'b26;
							}
						} else {
							(v195, v196) = (v108, v34);
							break 'b26;
						}
					}
					v197 = bic_r(v40, v195);
					v198 = any(&v197);
					if v198 {
						v261 = v30.wrapping_add(1u32);
						(v29, v30, v31, v32, v33, v34) = (v197, v261, v195, v109, v110, v196);
						continue 'l1;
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

/// `probe_order`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a7b090c1857ff5e(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) {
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
		v39 = lda_u32(add64(v29, cat_w(add_r(v35, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v6);
		v40 = add_r(v34, splat(56u32 as u32));
		v44 = lda_u32(add64(v29, cat_w(add_r(v40, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v6);
		v45 = add64(a0, splat64(336u64 as u64));
		v48 = cat_w(and_r(v35, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 1]));
		v51 = lda_u32(add64(v29, cat_w(v35, R([vdupq_n_u32(0); 1]))), v6);
		sta_u32(v45, v6, (lo::<1, 2>(add64(v48, mul64(sx64(v51), splat64((4i64 as i64) as u64))))));
		v58 = cne_r(v44, splat(0u32 as u32));
		v59 = and_r(v6, v58);
		v60 = any(&v59);
		if v60 {
			v64 = cat_w(and_r(v40, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
			v67 = lda_u32(add64(v29, cat_w(v40, R([vdupq_n_u32(0); 1]))), v59);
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
								v109 = i5914a59480cc145e(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v100, a0, 0u32);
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
									v152 = i5914a59480cc145e(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v143, a0, 0u32);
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
		v77 = lda_u32(add64(a1, splat64(0u64 as u64)), v6);
		v78 = add_r(v34, splat(72u32 as u32));
		v82 = lda_u32(add64(v29, cat_w(add_r(v78, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v6);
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
							v197 = i5914a59480cc145e(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v193, a0, v173);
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
				v183 = lda_u32(add64(v29, cat_w(v78, R([vdupq_n_u32(0); 1]))), v91);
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
										v232 = i322ed909eb18655b(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v228, a0, v208, v77);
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
													v298 = i322ed909eb18655b(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v293, a0, sub_r(v288, splat(1u32 as u32)), v77);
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
						v328 = i322ed909eb18655b(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v321, a0, v326, v327);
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
								v355 = i322ed909eb18655b(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v350, a0, v340, v354);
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


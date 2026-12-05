//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `k0_pass_header`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida5e5469b7636c73(cx: Cx) {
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
	iac18d9dd4a410f53(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `fx_rounds_own`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idad7fda32ade1048(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: u32;
	let mut v16: bool;
	let mut v18: bool;
	let mut v21: bool;
	let mut v24: u32;
	let mut v26: u32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v36: bool;
	let mut v40: u32;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v15 = i5f2a2c461f4c00d0(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2);
		v16 = (v15 != 4294967295u32);
		if v16 {
			v18 = (v12 != 0u32);
			v21 = v18;
			break 'b3;
		} else {
			v21 = v16;
			break 'b3;
		}
	}
	'b6: {
		if v21 {
			v24 = v14.wrapping_mul(8u32).wrapping_add(v15);
			v26 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v32 = (((a0.wrapping_add(((v26.wrapping_add(128u32.wrapping_mul(v24)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v33 = (v32 != 0u32);
			v36 = v33;
			break 'b6;
		} else {
			v36 = v21;
			break 'b6;
		}
	}
	'b9: {
		if v36 {
			v40 = v15;
			break 'b9;
		} else {
			v40 = 4294967295u32;
			break 'b9;
		}
	}
	return v40;
}

/// `cache_is_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb02b4ce8310a8a1(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u64) -> bool {
	let mut v3: R<1>;
	let mut v10: bool;
	let mut v11: R<1>;
	let mut v13: u32;
	let mut v18: u64;
	let mut v19: u32;
	let mut v32: bool;
	let mut v26: u32;
	let mut v34: R<1>;
	let mut v35: u32;
	let mut v36: u32;
	let mut v37: bool;
	let mut v38: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v39: u64;
	let mut v43: u16;
	let mut v45: u32;
	let mut v49: u32;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v59: bool;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v69: u32;
	'b3: {
		v3 = k;
		v10 = false;
		v11 = R([vdupq_n_u32(0); 1]);
		v13 = 0u32;
		v18 = a0.wrapping_add(((a1 as u64)));
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		if ((v19 != a2)) {
			v32 = false;
			break 'b3;
		} else {
			v26 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((v26 != a3)) {
				v32 = false;
				break 'b3;
			} else {
				'b9: {
					if ((0u32 < a3)) {
						(v34, v35, v36, v37, v38) = (v3, 0u32, v13, v10, v11);
						'l8: loop {
							'b12: {
								v39 = v18.wrapping_add(8u64);
								v43 = (((base_on(&v34, (v39.wrapping_add(((2u32.wrapping_mul(v35) as u64))) as u64)) as u64)) as *const u16).read_unaligned();
								v45 = if any(&v34) { ((v43 as u32)) } else { v36 };
								v49 = (((base_on(&v34, (a4.wrapping_add((((v35 as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
								if ((v45 != v49)) {
									v59 = if any(&v34) { false } else { v37 };
									v60 = orr_r(v38, v34);
									(v63, v64) = (v60, v59);
									break 'b12;
								} else {
									(v63, v64) = (v38, v37);
									break 'b12;
								}
							}
							v65 = bic_r(v34, v63);
							v66 = any(&v65);
							if v66 {
								v69 = if any(&v65) { v35.wrapping_add(1u32) } else { v35 };
								if v66 {
									if ((v69 < a3)) {
										(v34, v35, v36, v37, v38) = (v65, v69, v45, v64, v63);
										continue 'l8;
									} else {
										(v52, v53) = (v63, v64);
										break 'b9;
									}
								} else {
									(v52, v53) = (v63, v64);
									break 'b9;
								}
							} else {
								(v52, v53) = (v63, v64);
								break 'b9;
							}
						}
					} else {
						(v52, v53) = (v11, v10);
						break 'b9;
					}
				}
				v54 = bic_r(v3, v52);
				v55 = if any(&v54) { true } else { v53 };
				v32 = v55;
				break 'b3;
			}
		}
	}
	return v32;
}

/// `clif_rel_key_mix`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb39f4477f1b0bde(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64, a3: u64) -> u64 {
	let mut v8: u64;
	let mut v9: u32;
	let mut v11: u32;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v32: u64;
	v8 = (a2 ^ a3);
	v9 = (v8 as u32);
	v11 = (v8.wrapping_shr(32u64 as u32) as u32);
	v12 = v11.wrapping_shl(16u32 as u32);
	v14 = (v12 | v11.wrapping_shr(16u32 as u32));
	v15 = v9.wrapping_shl(16u32 as u32);
	v17 = (v15 | v9.wrapping_shr(16u32 as u32));
	v18 = (v9 ^ v14);
	v20 = v18.wrapping_mul(((18446744072069020081u64 as u32)));
	v21 = (v11 ^ v17);
	v23 = v21.wrapping_mul(((18446744071661406839u64 as u32)));
	v25 = (v20 ^ v20.wrapping_shr(15u32 as u32));
	v27 = (v23 ^ v23.wrapping_shr(13u32 as u32));
	v29 = (v25 ^ v27.wrapping_shr(16u32 as u32));
	v31 = (v27 ^ v25.wrapping_shr(16u32 as u32));
	v32 = (v29 as u64);
	return (((((v31 as u64)).wrapping_shl(32u64 as u32)) | v32));
}

/// `merge_encsum_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb3f5804bab05651(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
								v143 = i448ae6e928be7e8e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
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

/// `clif_f17_parent`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idbae65bd09d4e116(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v7: u32;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v69: R<1>;
	let mut v81: bool;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v83: R<1>;
	let mut v84: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u32;
	let mut v92: u32;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	'b5: {
		v2 = k;
		v7 = 0u32;
		v17 = (l64(a0)[first(&v2) & 15] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = (l64(a1)[first(&v2) & 15] as u64);
		v23 = eq64(a1, splat64(v21 as u64));
		v24 = bic_r(v2, v23);
		v25 = orr_r(v20, v24);
		v26 = (l64(a2)[first(&v2) & 15] as u64);
		v28 = eq64(a2, splat64(v26 as u64));
		v29 = bic_r(v2, v28);
		v30 = orr_r(v25, v29);
		v31 = any(&v30);
		if v31 {
			'b7: {
				v33 = ifeb2945ae28a2716(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, a3);
				v35 = lo::<1, 2>(shr64(v33, (32u64 as u32) % 64));
				v36 = lo::<1, 2>(v33);
				v41 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
				v44 = add_r(add_r(splat(4u32 as u32), mul_r(splat(3u32 as u32), v41)), v36);
				v45 = ia13b1022ec0b00ac(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v35, v44, 1u32);
				v46 = lo::<1, 2>(v45);
				v47 = cge_r(v46, splat(240u32 as u32));
				v50 = and_r(v47, cne_r(v46, splat(255u32 as u32)));
				v51 = bic_r(v2, v50);
				v53 = bsl_r(v51, splat(0u32 as u32), sub_r(v46, splat(239u32 as u32)));
				v54 = sub_r(a3, v53);
				v56 = ia13b1022ec0b00ac(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v35, sub_r(v44, v53), 1u32);
				v57 = lo::<1, 2>(v56);
				v59 = ceq_r(v57, splat(255u32 as u32));
				v60 = and_r(v2, v59);
				v61 = any(&v60);
				if v61 {
					(v78, v79, v80) = (v60, v60, splat(v7 as u32));
					'l6: loop {
						v81 = any(&v78);
						if v81 {
							v83 = iota(cx.lid0 % 32);
							v84 = (words1(v83)[first(&v78) & 15] as u32);
							v86 = ceq_r(v83, splat(v84 as u32));
							v87 = and_r(v78, v86);
							v88 = (l64(a0)[first(&v87) & 15] as u64);
							v89 = (l64(a1)[first(&v87) & 15] as u64);
							v90 = (l64(a2)[first(&v87) & 15] as u64);
							v91 = (words1(v54)[first(&v87) & 15] as u32);
							v92 = ia79eee62d022a8d6(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v87, v88, v89, v90, 4u32, v91);
							v93 = bsl_r(v87, splat(v92 as u32), v80);
							v94 = bic_r(v78, v87);
							(v78, v79, v80) = (v94, v87, v93);
							continue 'l6;
						} else {
							v96 = bsl_r(v60, v80, v57);
							v69 = v96;
							break 'b7;
						}
					}
				} else {
					v69 = v57;
					break 'b7;
				}
			}
			v70 = ceq_r(v69, splat(0u32 as u32));
			v73 = orr_r(v70, cgt_r(v69, v54));
			v74 = bic_r(v2, v73);
			v76 = bsl_r(v74, sub_r(v54, v69), splat(4294967295u32 as u32));
			v65 = v76;
			break 'b5;
		} else {
			v63 = iad9027f48312d0e4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v17, v21, v26, a3);
			v65 = v63;
			break 'b5;
		}
	}
	return v65;
}

/// `k0_pass_docs_items_n`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idbcce1f774537cab(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v1: R<1>;
	let mut v4: u64;
	let mut v6: u64;
	let mut v8: u64;
	v1 = k;
	v4 = (((a2 as u64)) as *const u64).read_unaligned();
	v6 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v1, a0, ((v4 as u32)));
	v8 = (((v6.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
	return ((v8 as u32));
}

/// `consolidate_segments_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc014b679d4fbcb6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v1: R<1>;
	let mut v6: u64;
	let mut v7: u64;
	let mut v9: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v20: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u32;
	v1 = k;
	v6 = (cx.fp as u64).wrapping_add(7424);
	v7 = (cx.fp as u64).wrapping_add(14080);
	i00cc43451ce400ea(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, a1, a2, true);
	v9 = (cx.fp as u64).wrapping_add(45056);
	core::ptr::copy((v9 as u64) as *const u8, (v7 as u64) as *mut u8, 208);
	core::ptr::copy((v7 as u64) as *const u8, (v6 as u64) as *mut u8, 208);
	v12 = (cx.fp as u64).wrapping_add(20736);
	v13 = a1.wrapping_add(4u64);
	v14 = (((v13 as u64)) as *const u32).read_unaligned();
	v15 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, v14);
	v16 = (cx.fp as u64).wrapping_add(7628);
	v17 = (((v16 as u64)) as *const u32).read_unaligned();
	v18 = (cx.fp as u64).wrapping_add(22784);
	i437e28fc70514193(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v15, v17);
	v20 = (cx.fp as u64).wrapping_add(28672);
	core::ptr::copy((v20 as u64) as *const u8, (v18 as u64) as *mut u8, 64);
	core::ptr::copy((v18 as u64) as *const u8, (v12 as u64) as *mut u8, 64);
	v23 = (((v13 as u64)) as *const u32).read_unaligned();
	v24 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, v23);
	v25 = (((v16 as u64)) as *const u32).read_unaligned();
	return v25;
}

/// `merge_sort_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc1bd447bec66177(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v1: R<1>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v10: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v21: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v26: u32;
	v1 = k;
	v7 = (cx.fp as u64).wrapping_add(7424);
	v8 = (cx.fp as u64).wrapping_add(14080);
	i00cc43451ce400ea(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, a1, a2, false);
	v10 = (cx.fp as u64).wrapping_add(45056);
	core::ptr::copy((v10 as u64) as *const u8, (v8 as u64) as *mut u8, 208);
	core::ptr::copy((v8 as u64) as *const u8, (v7 as u64) as *mut u8, 208);
	v13 = (cx.fp as u64).wrapping_add(20736);
	v14 = a1.wrapping_add(4u64);
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	v16 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, v15);
	v17 = (cx.fp as u64).wrapping_add(7628);
	v18 = (((v17 as u64)) as *const u32).read_unaligned();
	v19 = (cx.fp as u64).wrapping_add(22784);
	i437e28fc70514193(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v16, v18);
	v21 = (cx.fp as u64).wrapping_add(28672);
	core::ptr::copy((v21 as u64) as *const u8, (v19 as u64) as *mut u8, 64);
	core::ptr::copy((v19 as u64) as *const u8, (v13 as u64) as *mut u8, 64);
	v24 = (((v14 as u64)) as *const u32).read_unaligned();
	v25 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, v24);
	v26 = i8001fc7989b94c01(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v7, v13, a5);
	return v26;
}

/// `semi_change_semi_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc1d37a81560e7e1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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

/// `phase_enckeys`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc26b187351244b8(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v3: R<1>;
	let mut v7: u32;
	let mut v12: i64;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v46: R<2>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v69: R<2>;
	let mut v70: i64;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v95: R<2>;
	let mut v99: u64;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v176: R<2>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v200: R<1>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v210: R<2>;
	let mut v213: R<2>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v133: R<2>;
	let mut v138: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v222: R<1>;
	'b3: {
		v3 = k;
		v7 = 0u32;
		v12 = 0i64;
		v23 = add64(a0, splat64(332u64 as u64));
		v24 = lda_u32(v23, v3);
		v25 = bsl_r(v3, { let w0 = words1(a1); let w1 = words1(v24); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v26 = lda_u32(v23, v3);
		v28 = and_r(bsl_r(v3, { let w0 = words1(a1); let w1 = words1(v26); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(1));
		v29 = lda_u32(v23, v3);
		v31 = R(core::array::from_fn(|r| vshlq_u32(bsl_r(v3, { let w0 = words1(a1); let w1 = words1(v29); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])).0[r], vdupq_n_s32(-1))));
		v32 = fla((cx.fp as u64).wrapping_add(12288), 32);
		v33 = add64(a0, splat64(240u64 as u64));
		v34 = fla((cx.fp as u64).wrapping_add(13312), 32);
		v35 = (l64(v33)[first(&v3) & 15] as u64);
		v37 = eq64(v33, splat64(v35 as u64));
		v38 = bic_r(v3, v37);
		v39 = any(&v38);
		if v39 {
			i239ec118486d7ffc(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v3, v33, v31, v28);
			v42 = fla((cx.fp as u64).wrapping_add(26624), 32);
			cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(26624), &v3, 32);
			break 'b3;
		} else {
			i06d1c4855d57ac1e(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v3, v35, v31, v28);
			v46 = fla((cx.fp as u64).wrapping_add(26624), 32);
			cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(26624), &v3, 32);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(13312), &v3, 32);
	v50 = mul_r(v25, splat(128u32 as u32));
	v51 = fla((cx.fp as u64).wrapping_add(12308), 32);
	v52 = ld_u32(((cx.fp as u64).wrapping_add(12308)) as *const u8, iota(0), 32);
	v53 = add_r(v50, splat(128u32 as u32));
	v55 = clt_r(v52, v53);
	v56 = bic_r(v3, v55);
	v57 = bsl_r(v56, v53, v52);
	v59 = cge_r(v50, v57);
	v60 = and_r(v3, v59);
	v61 = bic_r(v3, v60);
	v62 = any(&v61);
	if v62 {
		'b8: {
			v64 = i27b42ee2b608b4a4(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v61, a0, v32, splat(0u32 as u32));
			v65 = ld_u32(((cx.fp as u64).wrapping_add(12308)) as *const u8, iota(0), 32);
			v67 = i27b42ee2b608b4a4(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v61, a0, v32, sub_r(v65, splat(1u32 as u32)));
			v68 = ld_u32(((cx.fp as u64).wrapping_add(12308)) as *const u8, iota(0), 32);
			v69 = ie33903d831e780bb(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v61, v64, v67, v68);
			v70 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
			v72 = cgt_r(v50, splat(0u32 as u32));
			v73 = and_r(v61, v72);
			v74 = bic_r(v61, v72);
			v75 = any(&v73);
			if v75 {
				v79 = i27b42ee2b608b4a4(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v73, a0, v32, sub_r(v50, splat(1u32 as u32)));
				v82 = v79;
				break 'b8;
			} else {
				v82 = splat64(v12 as u64);
				break 'b8;
			}
		}
		v83 = bsl_w(v74, splat64((0i64 as i64) as u64), v82);
		v84 = fla((cx.fp as u64).wrapping_add(16128), 16);
		v85 = (cx.fp as u64).wrapping_add(21504);
		(((v85 as u64)) as *mut u64).write_unaligned(((!0u64)));
		v88 = (cx.fp as u64).wrapping_add(21512);
		(((v88 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v90 = (cx.fp as u64).wrapping_add(22016);
		core::ptr::copy((v85 as u64) as *const u8, (v90 as u64) as *mut u8, 16);
		v92 = (cx.fp as u64).wrapping_add(16640);
		core::ptr::copy((v90 as u64) as *const u8, (v92 as u64) as *mut u8, 16);
		cpy(at((cx.fp as u64).wrapping_add(16128), iota(0), 16), [(v92 as u64); 16], &v61, 16);
		v95 = fla((cx.fp as u64).wrapping_add(17152), 16);
		(((v85 as u64)) as *mut u64).write_unaligned(0u64);
		(((v88 as u64)) as *mut i64).write_unaligned(v70);
		core::ptr::copy((v85 as u64) as *const u8, (v90 as u64) as *mut u8, 16);
		v99 = (cx.fp as u64).wrapping_add(17664);
		core::ptr::copy((v90 as u64) as *const u8, (v99 as u64) as *mut u8, 16);
		cpy(at((cx.fp as u64).wrapping_add(17152), iota(0), 16), [(v99 as u64); 16], &v61, 16);
		(v103, v104, v105, v106, v107, v108, v109, v110, v111) = (v61, v50, splat64((9223372036854775807i64 as i64) as u64), splat64(v12 as u64), splat64(v70 as u64), splat64(v12 as u64), v83, splat(v7 as u32), splat(0u32 as u32));
		'l9: loop {
			'b14: {
				v112 = any(&v103);
				if v112 {
					v171 = clt_r(v104, v57);
					v172 = and_r(v103, v171);
					v173 = any(&v172);
					if v173 {
						v176 = i27b42ee2b608b4a4(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v172, a0, v32, v104);
						v178 = lt64s(v176, v105);
						v179 = and_r(v172, v178);
						v180 = bic_r(v172, v178);
						v182 = bsl_w(v180, v105, bsl_w(v179, v176, v106));
						v183 = bsl_w(v172, v182, v105);
						v185 = lt64s(v107, v176);
						v186 = and_r(v172, v185);
						v187 = bic_r(v172, v185);
						v189 = bsl_w(v187, v107, bsl_w(v186, v176, v108));
						v190 = bsl_w(v172, v189, v107);
						v191 = ceq_r(v104, splat(0u32 as u32));
						v194 = orr_r(v191, ne64(v176, v109));
						v195 = and_r(v172, v194);
						v196 = bic_r(v172, v194);
						v198 = bsl_r(v196, splat(0u32 as u32), bsl_r(v195, splat(1u32 as u32), v110));
						v200 = bsl_r(v172, add_r(v111, v198), v111);
						v201 = bsl_w(v172, v176, v109);
						v202 = fla((cx.fp as u64).wrapping_add(18944), 16);
						v203 = fla((cx.fp as u64).wrapping_add(19456), 16);
						ia43dc5d3aa87cd5e(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v172, v176, v64, v104, v69);
						v205 = fla((cx.fp as u64).wrapping_add(26112), 16);
						cpyb((cx.fp as u64).wrapping_add(19456), (cx.fp as u64).wrapping_add(26112), &v172, 16);
						cpyb((cx.fp as u64).wrapping_add(18944), (cx.fp as u64).wrapping_add(19456), &v172, 16);
						v208 = fla((cx.fp as u64).wrapping_add(19968), 16);
						if2a88eae280a157c(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v172, v84, v202);
						v210 = fla((cx.fp as u64).wrapping_add(23040), 16);
						cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(23040), &v172, 16);
						cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(19968), &v172, 16);
						v213 = fla((cx.fp as u64).wrapping_add(20480), 16);
						i6b6259689c1a1a78(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v172, v95, v202);
						cpyb((cx.fp as u64).wrapping_add(20480), (cx.fp as u64).wrapping_add(23040), &v172, 16);
						cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(20480), &v172, 16);
						v217 = bic_r(v172, v60);
						v218 = any(&v217);
						if v218 {
							v222 = bsl_r(v217, add_r(v104, splat(1u32 as u32)), v104);
							(v103, v104, v105, v106, v107, v108, v109, v110, v111) = (v217, v222, v183, v182, v190, v189, v201, v198, v200);
							continue 'l9;
						} else {
							(v114, v115, v116) = (v183, v190, v200);
							break 'b14;
						}
					} else {
						(v114, v115, v116) = (v105, v107, v111);
						break 'b14;
					}
				} else {
					(v114, v115, v116) = (v105, v107, v111);
					break 'b14;
				}
			}
			v117 = fla((cx.fp as u64).wrapping_add(21504), 104);
			cpy(at((cx.fp as u64).wrapping_add(21504), iota(0), 104), l64(v33), &v61, 104);
			v119 = fla((cx.fp as u64).wrapping_add(21548), 104);
			v120 = ld_u32(((cx.fp as u64).wrapping_add(21548)) as *const u8, iota(0), 104);
			v122 = add_r(mul_r(splat(2u32 as u32), v31), v28);
			v123 = fla((cx.fp as u64).wrapping_add(21596), 104);
			v124 = ld_u32(((cx.fp as u64).wrapping_add(21596)) as *const u8, iota(0), 104);
			v128 = add_r(v120, mul_r(add_r(mul_r(v122, v124), v25), splat(64u32 as u32)));
			v129 = lda_u64(v33, v61);
			sta_u64(add64(v129, cat_w(v128, R([vdupq_n_u32(0); 1]))), v61, v114);
			v133 = lda_u64(v33, v61);
			sta_u64(add64(v133, cat_w(add_r(v128, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v61, v115);
			v138 = lda_u64(v33, v61);
			v141 = add64(v138, cat_w(add_r(v128, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
			v142 = ld_u64(((cx.fp as u64).wrapping_add(16128)) as *const u8, iota(0), 16);
			sta_u64(v141, v61, v142);
			v144 = lda_u64(v33, v61);
			v147 = add64(v144, cat_w(add_r(v128, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
			v148 = fla((cx.fp as u64).wrapping_add(16136), 16);
			v149 = ld_u64(((cx.fp as u64).wrapping_add(16136)) as *const u8, iota(0), 16);
			sta_u64(v147, v61, v149);
			v151 = lda_u64(v33, v61);
			v154 = add64(v151, cat_w(add_r(v128, splat(32u32 as u32)), R([vdupq_n_u32(0); 1])));
			v155 = ld_u64(((cx.fp as u64).wrapping_add(17152)) as *const u8, iota(0), 16);
			sta_u64(v154, v61, v155);
			v157 = lda_u64(v33, v61);
			v160 = add64(v157, cat_w(add_r(v128, splat(40u32 as u32)), R([vdupq_n_u32(0); 1])));
			v161 = fla((cx.fp as u64).wrapping_add(17160), 16);
			v162 = ld_u64(((cx.fp as u64).wrapping_add(17160)) as *const u8, iota(0), 16);
			sta_u64(v160, v61, v162);
			v164 = lda_u64(v33, v61);
			sta_u32(add64(v164, cat_w(add_r(v128, splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v61, v116);
			return ;
		}
	} else {
		return ;
	}
}

/// `atom_is`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc46598a47402da1(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64) -> bool {
	let mut v2: R<1>;
	let mut v8: R<1>;
	let mut v14: bool;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v20: u32;
	let mut v23: i32;
	let mut v26: i32;
	let mut v29: u32;
	let mut v36: u32;
	let mut v34: u32;
	let mut v37: u32;
	let mut v38: u64;
	let mut v40: u64;
	let mut v41: u32;
	let mut v42: bool;
	let mut v58: bool;
	let mut v61: bool;
	let mut v44: R<1>;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: bool;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: bool;
	let mut v49: bool;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v72: R<1>;
	let mut v73: u32;
	let mut v74: bool;
	let mut v129: bool;
	let mut v132: bool;
	let mut v65: R<1>;
	let mut v66: u32;
	let mut v67: u32;
	let mut v68: bool;
	let mut v69: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v116: u32;
	let mut v117: u32;
	let mut v118: bool;
	let mut v90: u8;
	let mut v91: u32;
	let mut v92: u32;
	let mut v122: bool;
	let mut v125: bool;
	let mut v83: bool;
	let mut v84: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v106: u32;
	let mut v108: u32;
	'b3: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v14 = false;
		v16 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v20 = v16.wrapping_add(88u32);
		v23 = (((v20 & ((!0u32)))) as i32);
		v26 = (((v17.wrapping_add(((v20 as u64))) as u64)) as *const i32).read_unaligned();
		v29 = (v23.wrapping_add(v26.wrapping_mul((1i64 as i32))) as u32);
		if ((a1 == 0u32)) {
			v36 = 0u32;
			break 'b3;
		} else {
			v34 = ida0d9d663afe4310(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, a0, a1.wrapping_sub(1u32));
			v36 = v34;
			break 'b3;
		}
	}
	'b6: {
		v37 = ida0d9d663afe4310(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, a0, a1);
		v38 = (cx.fp as u64).wrapping_add(2304);
		(((v38 as u64)) as *mut u32).write_unaligned(v19);
		v40 = (cx.fp as u64).wrapping_add(2560);
		v41 = i97d993b50a5fca42(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, a2, v38, v40);
		v42 = (v41 != 0u32);
		if v42 {
			v58 = (v41 != 4294967295u32);
			v61 = v58;
			break 'b6;
		} else {
			v61 = v42;
			break 'b6;
		}
	}
	'b10: {
		if v61 {
			(v44, v45, v46, v47, v48) = (v2, v41, v36, v14, v8);
			'l9: loop {
				'b17: {
					v49 = any(&v44);
					if v49 {
						if ((0u32 < v45)) {
							(v65, v66, v67, v68, v69) = (v44, v46, 0u32, v47, v48);
							'l19: loop {
								'b30: {
									'b26: {
										if ((v66 >= v37)) {
											break 'b26;
										} else {
											v90 = (((base_on(&v65, (v17.wrapping_add(((v29.wrapping_add(v66) as u64))) as u64)) as u64)) as *const u8).read_unaligned();
											v91 = (v90 as u32);
											v92 = (((base_on(&v65, (v40 as u64)) as u64)) as *const u32).read_unaligned();
											if ((v91 != ((v92.wrapping_shr(8u32.wrapping_mul(v67) as u32) & 255u32)))) {
												break 'b26;
											} else {
												(v100, v101) = (v69, v68);
												break 'b30;
											}
										}
									}
									v83 = if any(&v65) { false } else { v68 };
									v84 = orr_r(v69, v65);
									(v100, v101) = (v84, v83);
									break 'b30;
								}
								v102 = bic_r(v65, v100);
								v103 = any(&v102);
								if v103 {
									v106 = if any(&v102) { v67.wrapping_add(1u32) } else { v67 };
									v108 = if any(&v102) { v66.wrapping_add(1u32) } else { v66 };
									if v103 {
										if ((v106 < v45)) {
											(v65, v66, v67, v68, v69) = (v102, v108, v106, v101, v100);
											continue 'l19;
										} else {
											(v72, v73, v74) = (v100, v108, v101);
											break 'b17;
										}
									} else {
										(v72, v73, v74) = (v100, v108, v101);
										break 'b17;
									}
								} else {
									(v72, v73, v74) = (v100, v66, v101);
									break 'b17;
								}
							}
						} else {
							(v72, v73, v74) = (v48, v46, v47);
							break 'b17;
						}
					} else {
						(v72, v73, v74) = (v48, v46, v47);
						break 'b17;
					}
				}
				v75 = bic_r(v44, v72);
				v76 = any(&v75);
				if v76 {
					'b29: {
						v116 = i97d993b50a5fca42(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v75, a2, v38, v40);
						v117 = if any(&v75) { v116 } else { v45 };
						v118 = (v116 != 0u32);
						if v118 {
							v122 = if any(&v75) { ((v117 != 4294967295u32)) } else { v118 };
							v125 = v122;
							break 'b29;
						} else {
							v125 = v118;
							break 'b29;
						}
					}
					if v125 {
						(v44, v45, v46, v47, v48) = (v75, v117, v73, v74, v72);
						continue 'l9;
					} else {
						(v51, v52, v53, v54) = (v72, v117, v73, v74);
						break 'b10;
					}
				} else {
					(v51, v52, v53, v54) = (v72, v45, v73, v74);
					break 'b10;
				}
			}
		} else {
			(v51, v52, v53, v54) = (v8, v41, v36, v14);
			break 'b10;
		}
	}
	'b18: {
		v55 = bic_r(v2, v51);
		v56 = (v52 == 0u32);
		if v56 {
			v129 = (v53 == v37);
			v132 = v129;
			break 'b18;
		} else {
			v132 = v56;
			break 'b18;
		}
	}
	return (if any(&v55) { v132 } else { v54 });
}

/// `enc_b`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc4ed82b3867dd3c(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v8: i64;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v35: R<1>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	'b5: {
		v1 = k;
		v8 = 0i64;
		v9 = (l64(a0)[first(&v1) & 15] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = (l64(a1)[first(&v1) & 15] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			'b6: {
				v20 = a3;
				v21 = and_r(v1, v20);
				v22 = lda_u32(a1, v21);
				v25 = and_r(a3, ceq_r(v22, splat(0u32 as u32)));
				v26 = and_r(v1, v25);
				v27 = bic_r(v1, v25);
				v28 = any(&v26);
				if v28 {
					v35 = lda_u32(add64(a1, splat64(16u64 as u64)), v26);
					v37 = ie76d2a0798ce5e4b(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v26, a0, add_r(v35, a2), splat(0u32 as u32));
					v40 = v37;
					break 'b6;
				} else {
					v40 = splat64(v8 as u64);
					break 'b6;
				}
			}
			v41 = bsl_w(v27, splat64((0i64 as i64) as u64), v40);
			v32 = v41;
			break 'b5;
		} else {
			v30 = ia472e9cc2438c414(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, v13, a2, a3);
			v32 = v30;
			break 'b5;
		}
	}
	return v32;
}

/// `layer_part_rows`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc651dd973a36094(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v1: R<1>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v18: R<2>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	v1 = k;
	v13 = fla((cx.fp as u64).wrapping_add(2816), 8);
	zrob((cx.fp as u64).wrapping_add(2816), &v1, 8);
	v15 = add64(a0, splat64(44u64 as u64));
	v16 = lda_u32(v15, v1);
	{ let i = words1(iota(0)); stj_u32(v1, v16, |j| (((cx.fp as u64).wrapping_add(2816)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
	v18 = fla((cx.fp as u64).wrapping_add(2820), 8);
	v20 = lda_u32(add64(a0, splat64(48u64 as u64)), v1);
	{ let i = words1(iota(0)); stj_u32(v1, v20, |j| (((cx.fp as u64).wrapping_add(2820)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
	v23 = lda_u32(add64(a0, splat64(60u64 as u64)), v1);
	v24 = ceq_r(v23, splat(4294967295u32 as u32));
	v25 = v24;
	v26 = bic_r(v1, v25);
	v28 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v26), R([vdupq_n_u32(0); 1]));
	v30 = orr_r(v24, v28);
	v31 = and_r(v1, v30);
	v32 = fla((cx.fp as u64).wrapping_add(3584), 8);
	cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(2816), &v31, 8);
	v34 = bic_r(v1, v31);
	v35 = any(&v34);
	if v35 {
		'b5: {
			v37 = i3676e223168c31ea(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v34, a0, a1);
			v39 = ceq_r(v37, splat(4294967295u32 as u32));
			v40 = and_r(v34, v39);
			v41 = any(&v40);
			if v41 {
				v44 = ld_u32(((cx.fp as u64).wrapping_add(2816)) as *const u8, iota(0), 8);
				{ let i = words1(iota(0)); stj_u32(v40, v44, |j| (((cx.fp as u64).wrapping_add(2820)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(2816), &v40, 8);
				v47 = orr_r(v31, v40);
				v50 = v47;
				break 'b5;
			} else {
				v50 = v31;
				break 'b5;
			}
		}
		v51 = bic_r(v34, v50);
		v52 = any(&v51);
		if v52 {
			v54 = lda_u32(v15, v51);
			v55 = add64(a0, splat64(8u64 as u64));
			v56 = lda_u64(v55, v51);
			v57 = ibf0248ebebc29c47(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v51, v56, 0u32, v37, splat(4u32 as u32), 0u64);
			{ let i = words1(iota(0)); stj_u32(v51, add_r(v54, (lo::<1, 2>(v57))), |j| (((cx.fp as u64).wrapping_add(2816)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v62 = ld_u32(((cx.fp as u64).wrapping_add(2816)) as *const u8, iota(0), 8);
			v63 = lda_u64(v55, v51);
			v64 = ibf0248ebebc29c47(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v51, v63, 0u32, v37, splat(2u32 as u32), 0u64);
			{ let i = words1(iota(0)); stj_u32(v51, add_r(v62, (lo::<1, 2>(v64))), |j| (((cx.fp as u64).wrapping_add(2820)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(2816), &v51, 8);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `enc_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idcb702c5305f2e58(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64) {
	let mut v1: R<1>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: u64;
	let mut v16: u64;
	let mut v18: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v25: u32;
	let mut v30: u32;
	let mut v32: u64;
	'b3: {
		v1 = k;
		v10 = (((a1 as u64)) as *const u64).read_unaligned();
		v12 = (((a3.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a3.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v15 = (cx.fp as u64).wrapping_add(12288);
		v16 = (cx.fp as u64).wrapping_add(23552);
		i6645eece194e1d00(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v1, a0, a2);
		v18 = (cx.fp as u64).wrapping_add(59392);
		core::ptr::copy((v18 as u64) as *const u8, (v16 as u64) as *mut u8, 240);
		core::ptr::copy((v16 as u64) as *const u8, (v15 as u64) as *mut u8, 240);
		v21 = v15.wrapping_add(240u64);
		core::ptr::copy((a3 as u64) as *const u8, (v21 as u64) as *mut u8, 104);
		v23 = (cx.fp as u64).wrapping_add(12632);
		v25 = (((v10.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		if ((v25 != 0u32)) {
			v30 = v14;
			break 'b3;
		} else {
			v30 = v12;
			break 'b3;
		}
	}
	(((v23 as u64)) as *mut u32).write_unaligned(v30);
	v32 = (cx.fp as u64).wrapping_add(31232);
	core::ptr::copy((v15 as u64) as *const u8, (v32 as u64) as *mut u8, 352);
	return ;
}

/// `keys_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idcd791811c813085(cx: Cx, k: R<1>, a0: u64) {
	let mut v4: R<1>;
	let mut v8: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v27: u32;
	let mut v28: bool;
	let mut v30: u32;
	let mut v31: u32;
	let mut v32: bool;
	let mut v41: bool;
	let mut v37: u32;
	let mut v38: u32;
	let mut v42: bool;
	let mut v46: bool;
	let mut v50: bool;
	let mut v116: bool;
	let mut v47: bool;
	let mut v52: u64;
	let mut v53: u32;
	let mut v57: u32;
	let mut v58: bool;
	let mut v61: R<1>;
	let mut v62: u32;
	let mut v63: bool;
	let mut v119: bool;
	let mut v122: bool;
	let mut v108: u32;
	let mut v64: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v66: bool;
	let mut v133: R<1>;
	let mut v134: u32;
	let mut v91: u32;
	let mut v94: u64;
	let mut v98: u32;
	let mut v100: bool;
	let mut v68: bool;
	let mut v69: u64;
	let mut v70: u32;
	let mut v75: u64;
	let mut v76: u32;
	let mut v135: bool;
	let mut v129: u64;
	let mut v130: u32;
	let mut v104: u32;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v158: u64;
	let mut v159: u32;
	let mut v162: u64;
	let mut v137: u64;
	let mut v138: u32;
	let mut v143: u64;
	let mut v144: u32;
	let mut v173: u32;
	let mut v174: u32;
	let mut v170: u32;
	let mut v179: u32;
	let mut v180: u32;
	let mut v224: u64;
	let mut v192: u64;
	let mut v193: u32;
	let mut v198: u64;
	let mut v199: u32;
	let mut v202: u64;
	let mut v203: u64;
	let mut v204: u32;
	let mut v208: u32;
	let mut v210: u32;
	let mut v228: u32;
	let mut v229: u32;
	let mut v230: u32;
	let mut v235: u64;
	let mut v236: u32;
	let mut v238: u32;
	let mut v216: u32;
	let mut v232: u32;
	let mut v233: bool;
	let mut v278: u32;
	let mut v249: u32;
	let mut v250: u32;
	let mut v252: bool;
	let mut v255: bool;
	let mut v256: u32;
	let mut v281: u64;
	let mut v258: u32;
	let mut v262: u32;
	let mut v260: u32;
	let mut v263: u32;
	let mut v268: u32;
	'b4: {
		v4 = k;
		v8 = 0u32;
		v21 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v22 = (cx.fp as u64).wrapping_add(6656);
		(((v22 as u64)) as *mut u32).write_unaligned(0u32);
		v25 = (((v21.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v27 = (((v21.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v28 = (0u32 < v27);
		if v28 {
			(v30, v31, v32) = (0u32, v8, false);
			'l3: loop {
				'b9: {
					v37 = (((v21.wrapping_add(((64u32.wrapping_add(v30.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
					v38 = if any(&v4) { v37 } else { v31 };
					if ((v38 != 8u32)) {
						v46 = v32;
						break 'b9;
					} else {
						v50 = any(&v4);
						if v50 {
							v52 = v22.wrapping_add(56u64);
							v53 = (((v22 as u64)) as *const u32).read_unaligned();
							v57 = i6175dc28ff3981b6(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, v21, v30, v52.wrapping_add((((v53 as u64)).wrapping_mul(32u64))));
							v58 = (v57 == v25);
							(v61, v62, v63) = (v4, 0u32, v58);
							'l16: loop {
								'b28: {
									v64 = any(&v61);
									if v64 {
										v86 = splat(if ((((v62 < v57)) & v63)) { u32::MAX } else { 0 });
										v87 = and_r(v61, v86);
										v88 = any(&v87);
										if v88 {
											v91 = (((v22 as u64)) as *const u32).read_unaligned();
											v94 = v52.wrapping_add((((v91 as u64)).wrapping_mul(32u64)));
											v98 = (((v94.wrapping_add((((v62 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											v100 = if any(&v87) { ((v98 == v62)) } else { v63 };
											if v88 {
												v104 = if any(&v87) { v62.wrapping_add(1u32) } else { v62 };
												(v61, v62, v63) = (v87, v104, v100);
												continue 'l16;
											} else {
												v66 = v100;
												break 'b28;
											}
										} else {
											v66 = v63;
											break 'b28;
										}
									} else {
										v66 = v63;
										break 'b28;
									}
								}
								v68 = if any(&v4) { ((v32 | v66)) } else { v32 };
								v69 = v22.wrapping_add(36u64);
								v70 = (((v22 as u64)) as *const u32).read_unaligned();
								(((v69.wrapping_add((((v70 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(8u32);
								v75 = v22.wrapping_add(16u64);
								v76 = (((v22 as u64)) as *const u32).read_unaligned();
								(((v22 as u64)) as *mut u32).write_unaligned(v76.wrapping_add(1u32));
								(((v75.wrapping_add((((v76 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v57);
								v46 = v68;
								break 'b9;
							}
						} else {
							v46 = v32;
							break 'b9;
						}
					}
				}
				v47 = any(&v4);
				if v47 {
					v108 = if any(&v4) { v30.wrapping_add(1u32) } else { v30 };
					if v47 {
						if ((v108 < v27)) {
							(v30, v31, v32) = (v108, v38, v46);
							continue 'l3;
						} else {
							v41 = v46;
							break 'b4;
						}
					} else {
						v41 = v46;
						break 'b4;
					}
				} else {
					v41 = v46;
					break 'b4;
				}
			}
		} else {
			v41 = false;
			break 'b4;
		}
	}
	v42 = any(&v4);
	if v42 {
		'b17: {
			v116 = (v25 <= 8u32);
			if v116 {
				v119 = (!v41);
				v122 = v119;
				break 'b17;
			} else {
				v122 = v116;
				break 'b17;
			}
		}
		'b30: {
			v123 = splat(if v122 { u32::MAX } else { 0 });
			v124 = and_r(v4, v123);
			v125 = any(&v124);
			if v125 {
				(v133, v134) = (v124, 0u32);
				'l29: loop {
					'b39: {
						v135 = any(&v133);
						if v135 {
							v153 = splat(if ((v134 < v25)) { u32::MAX } else { 0 });
							v154 = and_r(v133, v153);
							v155 = any(&v154);
							if v155 {
								v158 = v22.wrapping_add(56u64);
								v159 = (((v22 as u64)) as *const u32).read_unaligned();
								v162 = v158.wrapping_add((((v159 as u64)).wrapping_mul(32u64)));
								(((v162.wrapping_add((((v134 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v134);
								if v155 {
									v170 = if any(&v154) { v134.wrapping_add(1u32) } else { v134 };
									(v133, v134) = (v154, v170);
									continue 'l29;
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
					v137 = v22.wrapping_add(36u64);
					v138 = (((v22 as u64)) as *const u32).read_unaligned();
					(((v137.wrapping_add((((v138 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(8u32);
					v143 = v22.wrapping_add(16u64);
					v144 = (((v22 as u64)) as *const u32).read_unaligned();
					(((v22 as u64)) as *mut u32).write_unaligned(v144.wrapping_add(1u32));
					(((v143.wrapping_add((((v144 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v25);
					break 'b30;
				}
			} else {
				break 'b30;
			}
		}
		'b42: {
			v129 = (cx.fp as u64).wrapping_add(6660);
			v130 = (((v22 as u64)) as *const u32).read_unaligned();
			(((v129 as u64)) as *mut u32).write_unaligned(v130);
			if v42 {
				if v28 {
					(v173, v174) = (0u32, v8);
					'l45: loop {
						'b52: {
							v179 = (((v21.wrapping_add(((64u32.wrapping_add(v173.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
							v180 = if any(&v4) { v179 } else { v174 };
							if ((((v180 & 1u32)) == 0u32)) {
								break 'b52;
							} else {
								if v42 {
									v192 = v22.wrapping_add(36u64);
									v193 = (((v22 as u64)) as *const u32).read_unaligned();
									(((v192.wrapping_add((((v193 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v180);
									v198 = v22.wrapping_add(16u64);
									v199 = (((v22 as u64)) as *const u32).read_unaligned();
									v202 = v198.wrapping_add((((v199 as u64)).wrapping_mul(4u64)));
									v203 = v22.wrapping_add(56u64);
									v204 = (((v22 as u64)) as *const u32).read_unaligned();
									v208 = i6175dc28ff3981b6(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, v21, v173, v203.wrapping_add((((v204 as u64)).wrapping_mul(32u64))));
									(((v202 as u64)) as *mut u32).write_unaligned(v208);
									v210 = (((v22 as u64)) as *const u32).read_unaligned();
									(((v22 as u64)) as *mut u32).write_unaligned(v210.wrapping_add(1u32));
									break 'b52;
								} else {
									break 'b52;
								}
							}
						}
						if v42 {
							v216 = if any(&v4) { v173.wrapping_add(1u32) } else { v173 };
							if v42 {
								if ((v216 < v27)) {
									(v173, v174) = (v216, v180);
									continue 'l45;
								} else {
									break 'b42;
								}
							} else {
								break 'b42;
							}
						} else {
							break 'b42;
						}
					}
				} else {
					break 'b42;
				}
			} else {
				break 'b42;
			}
		}
		if v42 {
			'b57: {
				v224 = (cx.fp as u64).wrapping_add(6668);
				(((v224 as u64)) as *mut u32).write_unaligned(0u32);
				if v42 {
					if v28 {
						(v228, v229, v230) = (0u32, v8, v8);
						'l60: loop {
							'b70: {
								v232 = (((v21.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v233 = (v232 != 0u32);
								if v233 {
									v249 = (((v21.wrapping_add(((64u32.wrapping_add(v228.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
									v250 = if any(&v4) { v249 } else { v229 };
									v252 = if any(&v4) { ((v250 == 32u32)) } else { v233 };
									(v255, v256) = (v252, v250);
									break 'b70;
								} else {
									(v255, v256) = (v233, v229);
									break 'b70;
								}
							}
							'b73: {
								if v255 {
									v258 = if any(&v4) { 1u32 } else { v230 };
									v262 = v258;
									break 'b73;
								} else {
									v260 = if any(&v4) { 0u32 } else { v230 };
									v262 = v260;
									break 'b73;
								}
							}
							v263 = (((v224 as u64)) as *const u32).read_unaligned();
							(((v224 as u64)) as *mut u32).write_unaligned(v263.wrapping_add(v262));
							if v42 {
								v268 = if any(&v4) { v228.wrapping_add(1u32) } else { v228 };
								if v42 {
									if ((v268 < v27)) {
										(v228, v229, v230) = (v268, v256, v262);
										continue 'l60;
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
			'b67: {
				v235 = (cx.fp as u64).wrapping_add(6664);
				v236 = (((v224 as u64)) as *const u32).read_unaligned();
				v238 = (((v21.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				if ((v238 == 3u32)) {
					v278 = v25;
					break 'b67;
				} else {
					v278 = 0u32;
					break 'b67;
				}
			}
			(((v235 as u64)) as *mut u32).write_unaligned(v236.wrapping_add(v278));
			v281 = (cx.fp as u64).wrapping_add(15360);
			core::ptr::copy((v22 as u64) as *const u8, (v281 as u64) as *mut u8, 216);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `wv_of_stratum`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd0228e56226f6a4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: u32;
	let mut v11: bool;
	let mut v27: R<1>;
	let mut v15: u32;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	'b3: {
		v2 = k;
		v10 = (((a1.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		v11 = (v10 == 4294967295u32);
		if v11 {
			v27 = splat(if v11 { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v15 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
			v17 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), a2));
			v20 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v17), 1);
			v21 = add_r(v20, splat(12u32 as u32));
			v24 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v21), 1);
			v25 = ceq_r(v24, splat(v10 as u32));
			v27 = v25;
			break 'b3;
		}
	}
	return v27;
}

/// `layer_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd053d03638f465b(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: u64;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<1>;
	let mut v86: R<2>;
	let mut v88: R<1>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<2>;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v165: R<1>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v172: R<2>;
	let mut v174: R<1>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	'b3: {
		v21 = k;
		v24 = R([vdupq_n_u32(0); 1]);
		v30 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0, a1);
		v31 = fla((cx.fp as u64).wrapping_add(6216), 80);
		v32 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0);
		{ let i = words1(iota(0)); stj_u64(v21, splat64(v32 as u64), |j| (((cx.fp as u64).wrapping_add(6216)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v35 = lda_u32(add64(v30, splat64(328u64 as u64)), v21);
		v37 = ceq_r(v35, splat(810440018u32 as u32));
		v38 = and_r(v21, v37);
		v39 = any(&v38);
		if v39 {
			v41 = fla((cx.fp as u64).wrapping_add(6208), 80);
			{ let i = words1(iota(0)); stj_u8(v38, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(6208)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v43 = fla((cx.fp as u64).wrapping_add(6144), 80);
			{ let i = words1(iota(0)); stj_u64(v38, v30, |j| (((cx.fp as u64).wrapping_add(6144)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v45 = fla((cx.fp as u64).wrapping_add(6152), 80);
			{ let i = words1(iota(0)); stj_u64(v38, v30, |j| (((cx.fp as u64).wrapping_add(6152)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v47 = fla((cx.fp as u64).wrapping_add(6160), 80);
			{ let i = words1(iota(0)); stj_u64(v38, v30, |j| (((cx.fp as u64).wrapping_add(6160)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v49 = fla((cx.fp as u64).wrapping_add(6196), 80);
			v51 = lda_u32(add64(v30, splat64(64u64 as u64)), v38);
			v52 = ceq_r(v51, splat(809911634u32 as u32));
			v53 = v52;
			v54 = and_r(v38, v53);
			v56 = lda_u32(add64(v30, splat64(68u64 as u64)), v54);
			v59 = and_r(v52, cgt_r(v56, splat(0u32 as u32)));
			v60 = and_r(v38, v59);
			v61 = bic_r(v38, v59);
			v63 = lda_u32(add64(v30, splat64(72u64 as u64)), v60);
			{ let i = words1(iota(0)); stj_u32(v38, bsl_r(v61, splat(4294967295u32 as u32), v63), |j| (((cx.fp as u64).wrapping_add(6196)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v66 = fla((cx.fp as u64).wrapping_add(6188), 80);
			v67 = ld_u32(((cx.fp as u64).wrapping_add(6196)) as *const u8, iota(0), 80);
			v68 = i10bf2097af403e40(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v38, a0, v67);
			{ let i = words1(iota(0)); stj_u32(v38, v68, |j| (((cx.fp as u64).wrapping_add(6188)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v70 = fla((cx.fp as u64).wrapping_add(6192), 80);
			v71 = ld_u32(((cx.fp as u64).wrapping_add(6188)) as *const u8, iota(0), 80);
			v73 = lda_u32(add64(v30, splat64(336u64 as u64)), v38);
			v75 = lda_u32(add64(v30, splat64(332u64 as u64)), v38);
			v77 = clt_r(v73, v75);
			v78 = bic_r(v38, v77);
			{ let i = words1(iota(0)); stj_u32(v38, add_r(v71, bsl_r(v78, v75, v73)), |j| (((cx.fp as u64).wrapping_add(6192)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v82 = fla((cx.fp as u64).wrapping_add(6200), 80);
			v83 = add64(v30, splat64(344u64 as u64));
			v84 = lda_u32(v83, v38);
			{ let i = words1(iota(0)); stj_u32(v38, v84, |j| (((cx.fp as u64).wrapping_add(6200)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v86 = fla((cx.fp as u64).wrapping_add(6204), 80);
			v88 = lda_u32(add64(v30, splat64(348u64 as u64)), v38);
			{ let i = words1(iota(0)); stj_u32(v38, v88, |j| (((cx.fp as u64).wrapping_add(6204)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v90 = fla((cx.fp as u64).wrapping_add(6168), 80);
			{ let i = words1(iota(0)); stj_u64(v38, add64(v83, splat64(48u64 as u64)), |j| (((cx.fp as u64).wrapping_add(6168)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v93 = fla((cx.fp as u64).wrapping_add(6176), 80);
			{ let i = words1(iota(0)); stj_u64(v38, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6176)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v95 = fla((cx.fp as u64).wrapping_add(6184), 80);
			{ let i = words1(iota(0)); stj_u32(v38, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6184)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v97 = fla((cx.fp as u64).wrapping_add(8704), 80);
			cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(6144), &v38, 80);
			v101 = v38;
			break 'b3;
		} else {
			v101 = v24;
			break 'b3;
		}
	}
	v102 = bic_r(v21, v101);
	v103 = any(&v102);
	if v103 {
		v105 = fla((cx.fp as u64).wrapping_add(6208), 80);
		{ let i = words1(iota(0)); stj_u8(v102, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(6208)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v107 = fla((cx.fp as u64).wrapping_add(6144), 80);
		v109 = lda_u64(add64(v30, splat64(336u64 as u64)), v102);
		{ let i = words1(iota(0)); stj_u64(v102, add64(v30, v109), |j| (((cx.fp as u64).wrapping_add(6144)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v113 = fla((cx.fp as u64).wrapping_add(6152), 80);
		v115 = lda_u64(add64(v30, splat64(344u64 as u64)), v102);
		{ let i = words1(iota(0)); stj_u64(v102, add64(v30, v115), |j| (((cx.fp as u64).wrapping_add(6152)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v119 = fla((cx.fp as u64).wrapping_add(6160), 80);
		v121 = lda_u64(add64(v30, splat64(352u64 as u64)), v102);
		{ let i = words1(iota(0)); stj_u64(v102, add64(v30, v121), |j| (((cx.fp as u64).wrapping_add(6160)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v125 = fla((cx.fp as u64).wrapping_add(6188), 80);
		v126 = ld_u64(((cx.fp as u64).wrapping_add(6144)) as *const u8, iota(0), 80);
		v128 = lda_u32(add64(v126, splat64(8u64 as u64)), v102);
		{ let i = words1(iota(0)); stj_u32(v102, v128, |j| (((cx.fp as u64).wrapping_add(6188)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v130 = fla((cx.fp as u64).wrapping_add(6184), 80);
		v132 = lda_u32(add64(v30, splat64(444u64 as u64)), v102);
		{ let i = words1(iota(0)); stj_u32(v102, v132, |j| (((cx.fp as u64).wrapping_add(6184)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v134 = fla((cx.fp as u64).wrapping_add(6176), 80);
		v135 = ld_u32(((cx.fp as u64).wrapping_add(6184)) as *const u8, iota(0), 80);
		v136 = cne_r(v135, splat(0u32 as u32));
		v137 = v136;
		v138 = and_r(v102, v137);
		v139 = add64(v30, splat64(392u64 as u64));
		v140 = lda_u64(v139, v138);
		v143 = and_r(v136, ne64(v140, splat64(0u64 as u64)));
		v144 = and_r(v102, v143);
		v145 = bic_r(v102, v143);
		v146 = lda_u64(v139, v144);
		{ let i = words1(iota(0)); stj_u64(v102, bsl_w(v145, splat64(0u64 as u64), add64(v30, v146)), |j| (((cx.fp as u64).wrapping_add(6176)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v151 = fla((cx.fp as u64).wrapping_add(6192), 80);
		v152 = i2321f89629675331(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v102, v30);
		{ let i = words1(iota(0)); stj_u32(v102, v152, |j| (((cx.fp as u64).wrapping_add(6192)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v154 = fla((cx.fp as u64).wrapping_add(6196), 80);
		v155 = ld_u64(((cx.fp as u64).wrapping_add(6144)) as *const u8, iota(0), 80);
		v157 = lda_u32(add64(v155, splat64(4u64 as u64)), v102);
		v160 = cne_r(and_r(v157, splat(64u32 as u32)), splat(0u32 as u32));
		v161 = and_r(v102, v160);
		v162 = bic_r(v102, v160);
		v163 = ld_u64(((cx.fp as u64).wrapping_add(6144)) as *const u8, iota(0), 80);
		v165 = lda_u32(add64(v163, splat64(208u64 as u64)), v161);
		{ let i = words1(iota(0)); stj_u32(v102, bsl_r(v162, splat(4294967295u32 as u32), v165), |j| (((cx.fp as u64).wrapping_add(6196)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v168 = fla((cx.fp as u64).wrapping_add(6200), 80);
		v169 = add64(v30, splat64(432u64 as u64));
		v170 = lda_u32(v169, v102);
		{ let i = words1(iota(0)); stj_u32(v102, v170, |j| (((cx.fp as u64).wrapping_add(6200)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v172 = fla((cx.fp as u64).wrapping_add(6204), 80);
		v174 = lda_u32(add64(v30, splat64(436u64 as u64)), v102);
		{ let i = words1(iota(0)); stj_u32(v102, v174, |j| (((cx.fp as u64).wrapping_add(6204)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v176 = fla((cx.fp as u64).wrapping_add(6168), 80);
		{ let i = words1(iota(0)); stj_u64(v102, add64(v169, splat64(48u64 as u64)), |j| (((cx.fp as u64).wrapping_add(6168)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v179 = fla((cx.fp as u64).wrapping_add(8704), 80);
		cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(6144), &v102, 80);
		return ;
	} else {
		return ;
	}
}

/// `clif_f17_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd80918a1ff5c76b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v18: u32;
	let mut v20: R<1>;
	let mut v21: R<1>;
	v0 = k;
	v8 = ib674809de8053782(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
	v9 = ib9babe31476d274d(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
	v11 = clt_r(v9, v8);
	v12 = bic_r(v0, v11);
	v13 = bsl_r(v12, v9, v8);
	v18 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v20 = clt_r(v13, splat(v18 as u32));
	v21 = bic_r(v0, v20);
	return bsl_r(v21, splat(v18 as u32), v13);
}

/// `wave_head_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd8c2411b03bf4e4(cx: Cx) {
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
	i14b673cd866318eb(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_key_hash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idda98ac68ce6d201(cx: Cx, k: R<1>, a0: R<1>, a1: u64, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v19: R<1>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v37: R<1>;
	let mut v42: R<1>;
	let mut v46: R<1>;
	v1 = k;
	v12 = eor_r(splat(2654435769u32 as u32), a0);
	(v14, v15, v16) = (v1, splat(0u32 as u32), v12);
	'l1: loop {
		'b6: {
			v17 = any(&v14);
			if v17 {
				v24 = clt_r(v15, a2);
				v25 = and_r(v14, v24);
				v26 = any(&v25);
				if v26 {
					v32 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v25, v15), 8);
					v33 = v32;
					v37 = bsl_r(v25, mul_r(eor_r(v16, (lo::<1, 2>(v33))), splat(2246822519u32 as u32)), v16);
					v42 = bsl_r(v25, mul_r(eor_r(v37, (lo::<1, 2>(shr64(v33, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v16);
					if v26 {
						v46 = bsl_r(v25, add_r(v15, splat(1u32 as u32)), v15);
						(v14, v15, v16) = (v25, v46, v42);
						continue 'l1;
					} else {
						v19 = v42;
						break 'b6;
					}
				} else {
					v19 = v16;
					break 'b6;
				}
			} else {
				v19 = v16;
				break 'b6;
			}
		}
		return eor_r(v19, R(core::array::from_fn(|r| vshlq_u32(v19.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	}
}

/// `merge_sketch_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ide02789298b52469(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v7: R<1>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u32;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v104: R<1>;
	let mut v101: u32;
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v108: u32;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v118: R<1>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(8704);
	v53 = (cx.fp as u64).wrapping_add(14336);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(56320);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v7, a5, a3, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v78 = a29.wrapping_sub(v62);
			v80 = ceq_r(a30, splat(0u32 as u32));
			v81 = and_r(v7, v80);
			v82 = any(&v81);
			if v82 {
				'b8: {
					v84 = a27.wrapping_add(0u64);
					v89 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v90 = (v78 >= v89);
					if v90 {
						v104 = splat(if v90 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v101 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v102 = (v101 != 0u32);
							if v102 {
								v117 = splat(if v102 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v113 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v115 = bsl_r(v81, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
								v117 = v115;
								break 'b13;
							}
						}
						v118 = bsl_r(v81, v117, splat(if v90 { u32::MAX } else { 0 }));
						v104 = v118;
						break 'b8;
					}
				}
				v105 = v104;
				v106 = bic_r(v81, v105);
				v108 = (words1(bsl_r(v106, splat(0u32 as u32), splat(1u32 as u32)))[first(&v81) & 15] as u32);
				(((v84 as u64)) as *mut u32).write_unaligned(v108);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v95 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v96 = (v95 != 0u32);
		if v96 {
			return ;
		} else {
			v121 = fla((cx.fp as u64).wrapping_add(20992), 208);
			v122 = fla((cx.fp as u64).wrapping_add(27648), 208);
			i43055bf988ab0966(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v7, v52, v66, v69, false);
			v124 = fla((cx.fp as u64).wrapping_add(58880), 208);
			cpyb((cx.fp as u64).wrapping_add(27648), (cx.fp as u64).wrapping_add(58880), &v7, 208);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27648), &v7, 208);
			v127 = fla((cx.fp as u64).wrapping_add(34304), 64);
			v128 = v66.wrapping_add(4u64);
			v129 = (((v128 as u64)) as *const u32).read_unaligned();
			v130 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v7, v52, v129);
			v131 = fla((cx.fp as u64).wrapping_add(21196), 208);
			v132 = ld_u32(((cx.fp as u64).wrapping_add(21196)) as *const u8, iota(0), 208);
			v133 = fla((cx.fp as u64).wrapping_add(36352), 64);
			i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v7, v130, v132);
			v135 = fla((cx.fp as u64).wrapping_add(42496), 64);
			cpyb((cx.fp as u64).wrapping_add(36352), (cx.fp as u64).wrapping_add(42496), &v7, 64);
			cpyb((cx.fp as u64).wrapping_add(34304), (cx.fp as u64).wrapping_add(36352), &v7, 64);
			v138 = (((v128 as u64)) as *const u32).read_unaligned();
			v139 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v7, v52, v138);
			v141 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v142 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v7, v52, v141);
			ie138098f5a5a1a2c(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v7, v121, v139, v142, v78, a30, a31, a27, a28, v77);
			return ;
		}
	}
}

/// `wave_source_count_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ide1163655fefdeb0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v64: R<2>;
	let mut v66: u64;
	let mut v67: u64;
	let mut v75: u32;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v139: R<2>;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: u64;
	let mut v146: u32;
	let mut v147: R<1>;
	let mut v148: u32;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: u32;
	let mut v158: u32;
	v7 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7680);
	v50 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v49 as u64); 16], &v58, 176);
				v66 = (l64(v64)[first(&v58) & 15] as u64);
				v67 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v66);
				if ((v67 != 0u64)) {
					(((v67 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v75, v76, v77, v78) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v84 = ((v75.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v118 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v58, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v119 = bsl_r(v58, v118, v76);
								v120 = (words1(v119)[first(&v58) & 15] != 0);
								v122 = bsl_r(v58, splat(if ((!v120)) { u32::MAX } else { 0 }), splat(if v92 { u32::MAX } else { 0 }));
								(v106, v107) = (v122, v119);
								break 'b18;
							} else {
								(v106, v107) = (splat(if v92 { u32::MAX } else { 0 }), v76);
								break 'b18;
							}
						}
						'b22: {
							v108 = v106;
							v109 = and_r(v58, v108);
							v110 = any(&v109);
							if v110 {
								v127 = v85.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v58, v108);
							if v110 {
								v138 = a1.wrapping_add((((v75.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v139 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v49 as u64); 16], &v109, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = (l64(v139)[first(&v109) & 15] as u64);
								v144 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v109, v143, v142);
								v146 = (((v144.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v147 = bsl_r(v109, splat(v146 as u32), v77);
								v148 = v146;
								v149 = bsl_r(v109, splat(v148 as u32), v78);
								(v152, v153) = (v149, v147);
								break 'b25;
							} else {
								(v152, v153) = (v78, v77);
								break 'b25;
							}
						}
						v154 = bsl_r(v133, splat(0u32 as u32), v152);
						v155 = (words1(v154)[first(&v58) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v85, a3, v155);
						if v59 {
							v158 = v75.wrapping_add(1u32);
							if v59 {
								if ((v158 < v46)) {
									(v75, v76, v77, v78) = (v158, v107, v153, v154);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `delta_runs_shape_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ide32142bb6bfe12b(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v25: u64;
	let mut v29: u32;
	let mut v31: bool;
	let mut v35: u32;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 810440018u32)) {
			v17 = 344u32;
			break 'b3;
		} else {
			v17 = 432u32;
			break 'b3;
		}
	}
	v18 = 128u32.checked_div(4u32).unwrap_or(0);
	if ((0u32 < v18)) {
		v21 = 0u32;
		'l6: loop {
			v22 = 4u32.wrapping_mul(v21);
			v25 = a0.wrapping_add(((344u32.wrapping_add(v22) as u64)));
			v29 = (((a1.wrapping_add(((v17.wrapping_add(v22) as u64))) as u64)) as *const u32).read_unaligned();
			(((v25 as u64)) as *mut u32).write_unaligned(v29);
			v31 = any(&v1);
			if v31 {
				v35 = v21.wrapping_add(1u32);
				if v31 {
					if ((v35 < v18)) {
						v21 = v35;
						continue 'l6;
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

/// `part_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ide4e30d68286616e(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v0: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<1>;
	let mut v15: R<1>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v25: R<1>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v36: R<1>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v62: R<2>;
	v0 = k;
	v7 = fla((cx.fp as u64).wrapping_add(2304), 24);
	v8 = lda_u64(a0, v0);
	v9 = add64(a0, splat64(56u64 as u64));
	v10 = lda_u32(v9, v0);
	v15 = lda_u32(add64(v8, cat_w(add_r(v10, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v0);
	{ let i = words1(iota(0)); stj_u32(v0, v15, |j| (((cx.fp as u64).wrapping_add(2304)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(2308), 24);
	v18 = lda_u64(a0, v0);
	v19 = lda_u32(v9, v0);
	v25 = lda_u32(add64(v18, cat_w(add_r(v19, mul_r(splat(4u32 as u32), add_r(a1, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
	{ let i = words1(iota(0)); stj_u32(v0, v25, |j| (((cx.fp as u64).wrapping_add(2308)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v27 = fla((cx.fp as u64).wrapping_add(2312), 24);
	v28 = lda_u64(a0, v0);
	v29 = add64(a0, splat64(48u64 as u64));
	v30 = lda_u32(v29, v0);
	v31 = ld_u32(((cx.fp as u64).wrapping_add(2304)) as *const u8, iota(0), 24);
	v36 = lda_u32(add64(v28, cat_w(add_r(v30, mul_r(splat(4u32 as u32), v31)), R([vdupq_n_u32(0); 1]))), v0);
	{ let i = words1(iota(0)); stj_u32(v0, v36, |j| (((cx.fp as u64).wrapping_add(2312)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v38 = fla((cx.fp as u64).wrapping_add(2316), 24);
	v39 = lda_u64(a0, v0);
	v40 = lda_u32(v29, v0);
	v41 = ld_u32(((cx.fp as u64).wrapping_add(2308)) as *const u8, iota(0), 24);
	v46 = lda_u32(add64(v39, cat_w(add_r(v40, mul_r(splat(4u32 as u32), v41)), R([vdupq_n_u32(0); 1]))), v0);
	v47 = ld_u32(((cx.fp as u64).wrapping_add(2312)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u32(v0, sub_r(v46, v47), |j| (((cx.fp as u64).wrapping_add(2316)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v50 = fla((cx.fp as u64).wrapping_add(2320), 24);
	v51 = ld_u32(((cx.fp as u64).wrapping_add(2308)) as *const u8, iota(0), 24);
	v52 = ld_u32(((cx.fp as u64).wrapping_add(2304)) as *const u8, iota(0), 24);
	v53 = sub_r(v51, v52);
	v54 = ld_u32(((cx.fp as u64).wrapping_add(2316)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u32(v0, sub_r(v53, v54), |j| (((cx.fp as u64).wrapping_add(2320)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v57 = fla((cx.fp as u64).wrapping_add(2324), 24);
	v58 = ld_u32(((cx.fp as u64).wrapping_add(2304)) as *const u8, iota(0), 24);
	v59 = ld_u32(((cx.fp as u64).wrapping_add(2312)) as *const u8, iota(0), 24);
	{ let i = words1(iota(0)); stj_u32(v0, sub_r(v58, v59), |j| (((cx.fp as u64).wrapping_add(2324)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v62 = fla((cx.fp as u64).wrapping_add(3072), 24);
	cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(2304), &v0, 24);
	return ;
}


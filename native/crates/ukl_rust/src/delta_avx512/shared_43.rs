//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `ch_kf`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8e5c1daca7a0df65(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64) {
	let mut v0: R<1>;
	let mut v23: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v47: u32;
	let mut v45: u32;
	let mut v53: u32;
	let mut v51: u32;
	let mut v59: u32;
	let mut v57: u32;
	let mut v65: u32;
	let mut v63: u32;
	let mut v71: u32;
	let mut v69: u32;
	let mut v77: u32;
	let mut v75: u32;
	let mut v83: u32;
	let mut v81: u32;
	let mut v89: u32;
	let mut v87: u32;
	let mut v95: u32;
	let mut v93: u32;
	let mut v96: u64;
	let mut v97: u64;
	let mut v98: u64;
	'b3: {
		v0 = k;
		v23 = (((a1 as u64)) as *const u64).read_unaligned();
		v25 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v27 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v29 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v31 = (((a1.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v33 = (((a1.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v35 = (((a1.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v37 = (((a1.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v39 = (((a1.wrapping_add(64u64) as u64)) as *const u64).read_unaligned();
		v40 = (fp as u64).wrapping_add(7936);
		core::ptr::copy((a0 as u64) as *const u8, (v40 as u64) as *mut u8, 176);
		if ((v23 == 18446744073709551615u64)) {
			v47 = 4294967295u32;
			break 'b3;
		} else {
			v45 = (v23 as u32);
			v47 = v45;
			break 'b3;
		}
	}
	'b6: {
		if ((v25 == 18446744073709551615u64)) {
			v53 = 4294967295u32;
			break 'b6;
		} else {
			v51 = (v25 as u32);
			v53 = v51;
			break 'b6;
		}
	}
	'b9: {
		if ((v27 == 18446744073709551615u64)) {
			v59 = 4294967295u32;
			break 'b9;
		} else {
			v57 = (v27 as u32);
			v59 = v57;
			break 'b9;
		}
	}
	'b12: {
		if ((v29 == 18446744073709551615u64)) {
			v65 = 4294967295u32;
			break 'b12;
		} else {
			v63 = (v29 as u32);
			v65 = v63;
			break 'b12;
		}
	}
	'b15: {
		if ((v31 == 18446744073709551615u64)) {
			v71 = 4294967295u32;
			break 'b15;
		} else {
			v69 = (v31 as u32);
			v71 = v69;
			break 'b15;
		}
	}
	'b18: {
		if ((v33 == 18446744073709551615u64)) {
			v77 = 4294967295u32;
			break 'b18;
		} else {
			v75 = (v33 as u32);
			v77 = v75;
			break 'b18;
		}
	}
	'b21: {
		if ((v35 == 18446744073709551615u64)) {
			v83 = 4294967295u32;
			break 'b21;
		} else {
			v81 = (v35 as u32);
			v83 = v81;
			break 'b21;
		}
	}
	'b24: {
		if ((v37 == 18446744073709551615u64)) {
			v89 = 4294967295u32;
			break 'b24;
		} else {
			v87 = (v37 as u32);
			v89 = v87;
			break 'b24;
		}
	}
	'b27: {
		if ((v39 == 18446744073709551615u64)) {
			v95 = 4294967295u32;
			break 'b27;
		} else {
			v93 = (v39 as u32);
			v95 = v93;
			break 'b27;
		}
	}
	v96 = (fp as u64).wrapping_add(14848);
	v97 = v96.wrapping_add(0u64);
	v98 = v40.wrapping_add(0u64);
	core::ptr::copy((v98 as u64) as *const u8, (v97 as u64) as *mut u8, 176);
	(((v96.wrapping_add(176u64) as u64)) as *mut u32).write_unaligned(v47);
	(((v96.wrapping_add(180u64) as u64)) as *mut u32).write_unaligned(v53);
	(((v96.wrapping_add(184u64) as u64)) as *mut u32).write_unaligned(v59);
	(((v96.wrapping_add(188u64) as u64)) as *mut u32).write_unaligned(v65);
	(((v96.wrapping_add(192u64) as u64)) as *mut u32).write_unaligned(v71);
	(((v96.wrapping_add(196u64) as u64)) as *mut u32).write_unaligned(v77);
	(((v96.wrapping_add(200u64) as u64)) as *mut u32).write_unaligned(v83);
	(((v96.wrapping_add(204u64) as u64)) as *mut u32).write_unaligned(v89);
	(((v96.wrapping_add(208u64) as u64)) as *mut u32).write_unaligned(v95);
	return ;
}

/// `ch_shared`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8e75285ef2ab44a9(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v92: R<1>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v114: R<1>;
	'b5: {
		v3 = k;
		v14 = (l64(a0)[first(&v3) & 15] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v3, v16);
		v18 = any(&v17);
		if v18 {
			v20 = add64(a0, splat64(184u64 as u64));
			v21 = lda_u32(v20, v3);
			v23 = ceq_r(v21, splat(4294967295u32 as u32));
			v24 = and_r(v3, v23);
			v25 = bic_r(v3, v24);
			v26 = any(&v25);
			if v26 {
				'b8: {
					v32 = fla((fp as u64).wrapping_add(7936), 376);
					v33 = lda_u32(v20, v25);
					v34 = fla((fp as u64).wrapping_add(40192), 376);
					v35 = fla((fp as u64).wrapping_add(52224), 376);
					v36 = (l64(a0)[first(&v25) & 15] as u64);
					v38 = eq64(a0, splat64(v36 as u64));
					v39 = bic_r(v25, v38);
					v40 = any(&v39);
					if v40 {
						i0a6f6ce25140bde8(cx, fp.wrapping_add(76800), v25, a0, v33);
						v44 = fla((fp as u64).wrapping_add(94720), 376);
						cpyb((fp as u64).wrapping_add(52224), (fp as u64).wrapping_add(94720), &v25, 376);
						break 'b8;
					} else {
						icb4a6b1717348632(cx, fp.wrapping_add(76800), v25, v36, v33);
						v48 = fla((fp as u64).wrapping_add(94720), 376);
						cpyb((fp as u64).wrapping_add(52224), (fp as u64).wrapping_add(94720), &v25, 376);
						break 'b8;
					}
				}
				cpyb((fp as u64).wrapping_add(40192), (fp as u64).wrapping_add(52224), &v25, 376);
				v52 = fla((fp as u64).wrapping_add(40496), 376);
				stj_u32(v25, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(40496)).wrapping_add(j as u64 * 376)) as *mut u8);
				v54 = fla((fp as u64).wrapping_add(40472), 376);
				stj_u64(v25, splat64(16u64 as u64), |j| (((fp as u64).wrapping_add(40472)).wrapping_add(j as u64 * 376)) as *mut u8);
				v56 = fla((fp as u64).wrapping_add(40456), 376);
				stj_u64(v25, a1, |j| (((fp as u64).wrapping_add(40456)).wrapping_add(j as u64 * 376)) as *mut u8);
				v58 = fla((fp as u64).wrapping_add(40464), 376);
				stj_u64(v25, a2, |j| (((fp as u64).wrapping_add(40464)).wrapping_add(j as u64 * 376)) as *mut u8);
				v60 = fla((fp as u64).wrapping_add(64512), 4);
				v62 = fla((fp as u64).wrapping_add(19968), 4);
				cpyb((fp as u64).wrapping_add(7936), (fp as u64).wrapping_add(40192), &v25, 376);
				v65 = ic28d88d251fa432d(cx, fp.wrapping_add(33280), v25, v32);
				(v67, v68, v69, v70) = (v25, v65, splat(if false { u32::MAX } else { 0 }), v24);
				'l9: loop {
					'b14: {
						v71 = any(&v67);
						if v71 {
							v79 = cne_r(v68, splat(4294967295u32 as u32));
							v80 = and_r(v67, v79);
							v81 = any(&v80);
							if v81 {
								'b17: {
									v84 = lda_u32(v20, v80);
									v85 = i619b1e4c01709e64(cx, fp.wrapping_add(33280), v80, a0, v84, v68, splat(2u32 as u32));
									v86 = ne64(v85, a3);
									v87 = v86;
									v88 = and_r(v80, v87);
									v89 = any(&v88);
									if v89 {
										v92 = lda_u32(v20, v88);
										v93 = i619b1e4c01709e64(cx, fp.wrapping_add(33280), v88, a0, v92, v68, splat(5u32 as u32));
										v94 = fla((fp as u64).wrapping_add(32256), 8);
										v95 = i11a99f94c9be7376(cx, fp.wrapping_add(33280), v88, a0, a1, v93, v94);
										v97 = bsl_r(v88, ceq_r(v95, splat(1u32 as u32)), v86);
										v100 = v97;
										break 'b17;
									} else {
										v100 = v86;
										break 'b17;
									}
								}
								v101 = v100;
								v102 = and_r(v80, v101);
								v103 = fla((fp as u64).wrapping_add(32256), 8);
								v104 = ld64n((fp as u64).wrapping_add(32256) as u64);
								v107 = and_r(v100, eq64(v104, a4));
								v108 = and_r(v80, v107);
								v109 = bsl_r(v108, splat(if true { u32::MAX } else { 0 }), v69);
								v110 = orr_r(v70, v108);
								v111 = bic_r(v80, v110);
								v112 = any(&v111);
								if v112 {
									v114 = ic28d88d251fa432d(cx, fp.wrapping_add(33280), v111, v32);
									(v67, v68, v69, v70) = (v111, v114, v109, v110);
									continue 'l9;
								} else {
									(v73, v74) = (v110, v109);
									break 'b14;
								}
							} else {
								(v73, v74) = (v70, v69);
								break 'b14;
							}
						} else {
							(v73, v74) = (v70, v69);
							break 'b14;
						}
					}
					v75 = bic_r(v25, v73);
					v76 = bsl_r(v75, splat(if false { u32::MAX } else { 0 }), v74);
					v30 = v76;
					break 'b5;
				}
			} else {
				v30 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v28 = i1a213d7400e40fde(cx, fp.wrapping_add(0), v3, v14, a1, a2, a3, a4);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `wave_source_write_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8e7bea60a8bfa217(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v7: R<1>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v63: u64;
	let mut v65: u64;
	let mut v78: u32;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v119: R<1>;
	let mut v124: u64;
	let mut v125: u32;
	let mut v130: R<1>;
	let mut v135: u64;
	let mut v136: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(13312);
	if62cd387a848791b(cx, fp.wrapping_add(20480), v7);
	v51 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
				v65 = i5cbde5dde234a015(cx, fp.wrapping_add(27136), v57, v63);
				if ((v65 != 0u64)) {
					(((v65.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v78 = 0u32;
					'l13: loop {
						'b18: {
							v84 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v117 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v113 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v115 = bsl_r(v57, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v119 = bsl_r(v57, ceq_r(v117, R([vdupq_n_u32(0); 1])), splat(if v92 { u32::MAX } else { 0 }));
								v106 = v119;
								break 'b18;
							} else {
								v106 = splat(if v92 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v107 = v106;
							v108 = and_r(v57, v107);
							v109 = any(&v108);
							if v109 {
								v124 = v85.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v125 = (((v124 as u64)) as *const u32).read_unaligned();
								(((v124 as u64)) as *mut u32).write_unaligned(v125.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v130 = bic_r(v57, v107);
							if v109 {
								v135 = a1.wrapping_add((((v78.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v136 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v136 as u64) as *mut u8, 176);
								v139 = (((v135.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v140 = icf4e1a1928d3c175(cx, fp.wrapping_add(28672), v108, v136, v139);
								v142 = (((v140.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = v142;
								break 'b25;
							} else {
								v145 = v42;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v130, splat(0u32 as u32), splat(v145 as u32)))[first(&v57) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v57, v85, v147);
						if v58 {
							v150 = v78.wrapping_add(1u32);
							if v58 {
								if ((v150 < v45)) {
									v78 = v150;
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v57);
		return ;
	} else {
		return ;
	}
}

/// `wave_gate_gate_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8e7e69d57b7efaa3(cx: Cx) {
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
	i23163e8ca8b38c2c(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ch_pv_empty`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8e8b1ab77b21bc35(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	'b5: {
		v0 = k;
		v9 = i1baea0bcdcf0f9ca(cx, fp.wrapping_add(10240), v0, a0, a1, a2, a3);
		v10 = cne_r(v9, splat(4294967295u32 as u32));
		v11 = v10;
		v12 = and_r(v0, v11);
		v13 = any(&v12);
		if v13 {
			'b6: {
				v17 = add64(a1, cat_w(add_r(v9, splat(4u32 as u32)), R([vdupq_n_u32(0); 1])));
				v18 = lda_u32(v17, v12);
				v19 = ceq_r(v18, splat(1u32 as u32));
				v20 = v19;
				v21 = bic_r(v12, v20);
				v22 = any(&v21);
				if v22 {
					v27 = lda_u32(v17, v21);
					v29 = bsl_r(v21, ceq_r(v27, splat(2u32 as u32)), v19);
					v32 = v29;
					break 'b6;
				} else {
					v32 = v19;
					break 'b6;
				}
			}
			v33 = bsl_r(v12, v32, v10);
			v25 = v33;
			break 'b5;
		} else {
			v25 = v10;
			break 'b5;
		}
	}
	return v25;
}

/// `seq_line`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8e8b3de9cb271cce(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) {
	let mut v2: R<1>;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v39: u32;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	'b3: {
		v2 = k;
		v29 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v33 = (((a0.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
		v35 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
		v37 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a0.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v41 = clt_r(a1, splat(v29 as u32));
		v42 = bic_r(v2, v41);
		v45 = clt_r(a1, splat(v29.wrapping_add(v31) as u32));
		v46 = bic_r(v42, v45);
		v48 = bsl_r(v42, bsl_r(v46, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
		v49 = any(&v42);
		if v49 {
			v51 = sub_r(a1, splat(v29 as u32));
			v54 = bsl_r(v42, bsl_r(v46, sub_r(v51, splat(v31 as u32)), v51), splat(0u32 as u32));
			v57 = v54;
			break 'b3;
		} else {
			v57 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		v58 = (v33 == 2u32);
		if v58 {
			v60 = R([{ let r = 0usize; vshlq_u32(a3.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32))) }]);
			v63 = v60;
			break 'b6;
		} else {
			v63 = splat(0u32 as u32);
			break 'b6;
		}
	}
	'b9: {
		if v58 {
			v65 = sub_r(splat(v35 as u32), v63);
			v67 = clt_r(splat(4096u32 as u32), v65);
			v68 = bic_r(v2, v67);
			v69 = bsl_r(v68, v65, splat(4096u32 as u32));
			v72 = v69;
			break 'b9;
		} else {
			v72 = splat(v35 as u32);
			break 'b9;
		}
	}
	v73 = R([{ let r = 0usize; vshlq_u32(v63.0[r], vdupq_n_s32(-7)) }]);
	v79 = add_r(splat(v37 as u32), mul_r(add_r(mul_r(add_r(mul_r(a1, splat(v39 as u32)), v73), splat(6u32 as u32)), a2), splat(64u32 as u32)));
	v80 = fla((fp as u64).wrapping_add(5120), 4);
	{ let v = v48; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
	{ let v = a1; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
	{ let v = a2; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
	{ let v = v57; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(384u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
	{ let v = v63; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(512u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
	{ let v = v72; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(640u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
	{ let v = v79; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(768u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
	{ let v = splat(384u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v2, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(5120).wrapping_add(896u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
	return ;
}

/// `src_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8ea22954b35a6ebf(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: bool) {
	let mut v5: R<1>;
	let mut v28: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v36: u32;
	let mut v37: u64;
	let mut v38: u64;
	let mut v39: u32;
	let mut v41: u32;
	let mut v43: u32;
	let mut v46: u64;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u32;
	let mut v56: u64;
	let mut v58: u32;
	let mut v63: u32;
	let mut v85: u32;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v87: u64;
	let mut v88: u32;
	let mut v89: u32;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: u32;
	let mut v113: R<1>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v135: u32;
	let mut v138: u32;
	v5 = k;
	v28 = (fp as u64).wrapping_add(6400);
	core::ptr::copy((a0 as u64) as *const u8, (v28 as u64) as *mut u8, 176);
	v31 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v32 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v5, a0, v31);
	v33 = v32.wrapping_add(432u64);
	if a3 {
		'b7: {
			v36 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v37 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v5, a0, v36);
			v38 = v37.wrapping_add(344u64);
			v39 = (((a2 as u64)) as *const u32).read_unaligned();
			v41 = (((v37.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v43 = (((v37.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v41 < v43)) {
				v63 = v41;
				break 'b7;
			} else {
				v63 = v43;
				break 'b7;
			}
		}
		v64 = fla((fp as u64).wrapping_add(19968), 216);
		v65 = add64(v64, splat64(0u64 as u64));
		cpy(at((fp as u64).wrapping_add(19968).wrapping_add(0u64), iota(0), 216), [(v28.wrapping_add(0u64) as u64); 16], &v5, 176);
		stj_u64(v5, splat64(v37 as u64), |j| (((fp as u64).wrapping_add(19968).wrapping_add(176u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u64(v5, splat64(v33 as u64), |j| (((fp as u64).wrapping_add(19968).wrapping_add(184u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u64(v5, splat64(v38 as u64), |j| (((fp as u64).wrapping_add(19968).wrapping_add(192u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u32(v5, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(19968).wrapping_add(200u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u32(v5, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(19968).wrapping_add(204u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u32(v5, splat(v39 as u32), |j| (((fp as u64).wrapping_add(19968).wrapping_add(208u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u32(v5, splat(v63 as u32), |j| (((fp as u64).wrapping_add(19968).wrapping_add(212u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		return ;
	} else {
		'b8: {
			v46 = (fp as u64).wrapping_add(13312);
			core::ptr::copy((a2 as u64) as *const u8, (v46 as u64) as *mut u8, 20);
			v48 = (((v46 as u64)) as *const u32).read_unaligned();
			v49 = (fp as u64).wrapping_add(13316);
			v50 = (((v49 as u64)) as *const u32).read_unaligned();
			v51 = (fp as u64).wrapping_add(13320);
			v52 = (((v51 as u64)) as *const u32).read_unaligned();
			v53 = (((v46 as u64)) as *const u32).read_unaligned();
			v54 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v5, a0, v53);
			v55 = (((v46 as u64)) as *const u32).read_unaligned();
			v56 = icf4e1a1928d3c175(cx, fp.wrapping_add(27136), v5, a0, v55);
			v58 = (((v56.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
			if ((v58 == 810440018u32)) {
				v85 = 344u32;
				break 'b8;
			} else {
				v85 = 432u32;
				break 'b8;
			}
		}
		'b12: {
			v87 = v54.wrapping_add(((v85 as u64)));
			v88 = (((v46 as u64)) as *const u32).read_unaligned();
			v89 = (((v49 as u64)) as *const u32).read_unaligned();
			if ((0u32 < v89)) {
				(v92, v93, v94) = (splat(v88 as u32), splat(0u32 as u32), 0u32);
				'l11: loop {
					v95 = fla((fp as u64).wrapping_add(14592), 80);
					v96 = fla((fp as u64).wrapping_add(17152), 80);
					i026a0bc39dc77f50(cx, fp.wrapping_add(27136), v5, a0, v92);
					v98 = fla((fp as u64).wrapping_add(35840), 80);
					cpyb((fp as u64).wrapping_add(17152), (fp as u64).wrapping_add(35840), &v5, 80);
					cpyb((fp as u64).wrapping_add(14592), (fp as u64).wrapping_add(35840), &v5, 80);
					v102 = ld_u32(((fp as u64).wrapping_add(17152).wrapping_add(44u64)) as *const u8, iota(0), 80);
					v104 = ld_u32(((fp as u64).wrapping_add(17152).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v106 = ld_u32(((fp as u64).wrapping_add(17152).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v107 = sub_r(v104, v102);
					v108 = ieb6d156634dc6044(cx, fp.wrapping_add(27136), v5, v95);
					v110 = add_r(v93, add_r(v107, v108));
					v111 = any(&v5);
					if v111 {
						v135 = v94.wrapping_add(1u32);
						if v111 {
							v138 = (((v49 as u64)) as *const u32).read_unaligned();
							if ((v135 < v138)) {
								(v92, v93, v94) = (v106, v110, v135);
								continue 'l11;
							} else {
								v113 = v110;
								break 'b12;
							}
						} else {
							v113 = v110;
							break 'b12;
						}
					} else {
						v113 = v110;
						break 'b12;
					}
				}
			} else {
				v113 = splat(0u32 as u32);
				break 'b12;
			}
		}
		v114 = fla((fp as u64).wrapping_add(19968), 216);
		v115 = add64(v114, splat64(0u64 as u64));
		cpy(at((fp as u64).wrapping_add(19968).wrapping_add(0u64), iota(0), 216), [(v28.wrapping_add(0u64) as u64); 16], &v5, 176);
		stj_u64(v5, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(19968).wrapping_add(176u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u64(v5, splat64(v33 as u64), |j| (((fp as u64).wrapping_add(19968).wrapping_add(184u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u64(v5, splat64(v87 as u64), |j| (((fp as u64).wrapping_add(19968).wrapping_add(192u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u32(v5, splat(v48 as u32), |j| (((fp as u64).wrapping_add(19968).wrapping_add(200u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u32(v5, splat(v50 as u32), |j| (((fp as u64).wrapping_add(19968).wrapping_add(204u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u32(v5, splat(v52 as u32), |j| (((fp as u64).wrapping_add(19968).wrapping_add(208u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		stj_u32(v5, v113, |j| (((fp as u64).wrapping_add(19968).wrapping_add(212u64)).wrapping_add(j as u64 * 216)) as *mut u8);
		return ;
	}
}

/// `state_first`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8edee184c227e2e4(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u32, a2: u32, a3: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v21: R<2>;
	let mut v25: u64;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v41: R<1>;
	'b5: {
		v0 = k;
		v6 = (l64(a0)[first(&v0) & 15] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = any(&v9);
		if v10 {
			'b6: {
				v12 = fla((fp as u64).wrapping_add(6400), 376);
				v13 = fla((fp as u64).wrapping_add(37632), 376);
				v14 = fla((fp as u64).wrapping_add(49664), 376);
				if v10 {
					i0a6f6ce25140bde8(cx, fp.wrapping_add(74240), v0, a0, splat(a1 as u32));
					v21 = fla((fp as u64).wrapping_add(92160), 376);
					cpyb((fp as u64).wrapping_add(49664), (fp as u64).wrapping_add(92160), &v0, 376);
					break 'b6;
				} else {
					i81813b3c17175077(cx, fp.wrapping_add(74240), v0, v6, a1);
					v25 = (fp as u64).wrapping_add(92160);
					cpy(at((fp as u64).wrapping_add(49664), iota(0), 376), [(v25 as u64); 16], &v0, 376);
					break 'b6;
				}
			}
			cpyb((fp as u64).wrapping_add(37632), (fp as u64).wrapping_add(49664), &v0, 376);
			v29 = fla((fp as u64).wrapping_add(37936), 376);
			stj_u32(v0, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(37936)).wrapping_add(j as u64 * 376)) as *mut u8);
			v31 = fla((fp as u64).wrapping_add(37912), 376);
			stj_u64(v0, splat64(((a2 as u64)) as u64), |j| (((fp as u64).wrapping_add(37912)).wrapping_add(j as u64 * 376)) as *mut u8);
			v34 = fla((fp as u64).wrapping_add(37896), 376);
			stj_u64(v0, a3, |j| (((fp as u64).wrapping_add(37896)).wrapping_add(j as u64 * 376)) as *mut u8);
			v36 = fla((fp as u64).wrapping_add(61952), 4);
			v38 = fla((fp as u64).wrapping_add(18432), 4);
			cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(37632), &v0, 376);
			v41 = ic28d88d251fa432d(cx, fp.wrapping_add(31232), v0, v12);
			v18 = v41;
			break 'b5;
		} else {
			v16 = i3180179d5fcc8259(cx, fp.wrapping_add(0), v0, v6, a1, a2, a3);
			v18 = v16;
			break 'b5;
		}
	}
	return v18;
}

/// `item_digest`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8ee465a354724aec(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v10: R<2>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: u32;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v19: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v20: R<2>;
	let mut v34: u32;
	v2 = k;
	v10 = lda_u64_o(add64(a0, splat64(184u64 as u64)), v2);
	v12 = lda_u32_o(add64(v10, splat64(0u64 as u64)), v2);
	(v14, v15, v16) = (v2, 0u32, splat64(2611923443488327891u64 as u64));
	'l1: loop {
		'b6: {
			v17 = any(&v14);
			if v17 {
				v23 = clt_r(splat(v15 as u32), v12);
				v24 = and_r(v14, v23);
				v25 = any(&v24);
				if v25 {
					v28 = if60dd33bf0b9bc8c(cx, fp.wrapping_add(8704), v24, a0, a1, splat(v15 as u32));
					v30 = id3c63ca5a0079aac(cx, fp.wrapping_add(8704), v24, 0u64, 0u32, v16, v28);
					v31 = bsl_w(v24, v30, v16);
					if v25 {
						v34 = v15.wrapping_add(1u32);
						(v14, v15, v16) = (v24, v34, v31);
						continue 'l1;
					} else {
						v19 = v31;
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
		v20 = if75d2e9ac962df83(cx, fp.wrapping_add(8704), v2, 0u64, 0u32, v19, 24301u64);
		return v20;
	}
}

/// `ch_range_candidate`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8ee7b01741d960ca(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v11: u32;
	let mut v12: bool;
	let mut v25: R<1>;
	let mut v19: u32;
	let mut v23: u32;
	let mut v27: R<1>;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v39: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v88: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v91: u32;
	'b3: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v12 = ifefdd31fc52bb83e(cx, fp.wrapping_add(2560), v0, a0, a1);
		if ((!v12)) {
			v25 = splat(0u32 as u32);
			break 'b3;
		} else {
			v19 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v23 = a1.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v19))));
			(v27, v28, v29, v30, v31) = (v0, 1u32, splat(v23 as u32), splat(v11 as u32), v5);
			'l4: loop {
				'b9: {
					v32 = any(&v27);
					if v32 {
						'b10: {
							v39 = (v28 <= a2);
							if v39 {
								v43 = bsl_r(v27, splat(if ((v28 <= 7u32)) { u32::MAX } else { 0 }), splat(if v39 { u32::MAX } else { 0 }));
								v46 = v43;
								break 'b10;
							} else {
								v46 = splat(if v39 { u32::MAX } else { 0 });
								break 'b10;
							}
						}
						v47 = v46;
						v48 = and_r(v27, v47);
						v49 = any(&v48);
						if v49 {
							'b17: {
								v53 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v48, v29), 1);
								v55 = cne_r(v53, splat(5u32 as u32));
								v56 = and_r(v48, v55);
								v57 = bsl_r(v56, splat(0u32 as u32), v30);
								v58 = orr_r(v31, v56);
								v59 = bic_r(v48, v58);
								v60 = any(&v59);
								if v60 {
									v63 = fla((fp as u64).wrapping_add(1024), 4);
									v64 = fla((fp as u64).wrapping_add(1280), 4);
									v65 = ida5231a6ca88ff2a(cx, fp.wrapping_add(2560), v59, splat64(a0 as u64), splat(a1 as u32), v29, v63, v64);
									v66 = v65;
									v67 = and_r(v59, v66);
									v68 = bsl_r(v67, splat(v28 as u32), v57);
									v69 = orr_r(v58, v67);
									v70 = bic_r(v59, v69);
									v71 = any(&v70);
									if v71 {
										v80 = add_r(v29, splat(8u32 as u32));
										v83 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v70, v80), 1);
										v88 = bsl_r(v70, add_r(v29, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v83)))), v29);
										(v74, v75, v76) = (v69, v88, v68);
										break 'b17;
									} else {
										(v74, v75, v76) = (v69, v29, v68);
										break 'b17;
									}
								} else {
									(v74, v75, v76) = (v58, v29, v57);
									break 'b17;
								}
							}
							v77 = bic_r(v48, v74);
							v78 = any(&v77);
							if v78 {
								v91 = v28.wrapping_add(1u32);
								(v27, v28, v29, v30, v31) = (v77, v91, v75, v76, v74);
								continue 'l4;
							} else {
								(v34, v35) = (v74, v76);
								break 'b9;
							}
						} else {
							(v34, v35) = (v31, v30);
							break 'b9;
						}
					} else {
						(v34, v35) = (v31, v30);
						break 'b9;
					}
				}
				v36 = bic_r(v0, v34);
				v37 = bsl_r(v36, splat(0u32 as u32), v35);
				v25 = v37;
				break 'b3;
			}
		}
	}
	return v25;
}

/// `consolidate_pscan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8f06f861a6e3b7a6(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: R<2>;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v118: R<1>;
	v6 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(8704);
	v53 = (fp as u64).wrapping_add(14336);
	if62cd387a848791b(cx, fp.wrapping_add(46592), v6);
	v55 = (fp as u64).wrapping_add(63488);
	core::ptr::copy((v55 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = if762121b01fc084b(cx, fp.wrapping_add(46592), v6, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = id2ad57e00e046617(cx, fp.wrapping_add(46592), v6, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v78 = a29.wrapping_sub(v62);
			v80 = ceq_r(a30, splat(0u32 as u32));
			v81 = and_r(v6, v80);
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
			v121 = fla((fp as u64).wrapping_add(20992), 216);
			v122 = fla((fp as u64).wrapping_add(27904), 216);
			i8ea22954b35a6ebf(cx, fp.wrapping_add(46592), v6, v52, v66, v69, true);
			v124 = fla((fp as u64).wrapping_add(66560), 216);
			cpyb((fp as u64).wrapping_add(27904), (fp as u64).wrapping_add(66560), &v6, 216);
			cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(66560), &v6, 216);
			v128 = ld_u32(((fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v129 = fla((fp as u64).wrapping_add(34816), 64);
			v130 = v66.wrapping_add(4u64);
			v131 = (((v130 as u64)) as *const u32).read_unaligned();
			v132 = icf4e1a1928d3c175(cx, fp.wrapping_add(46592), v6, v52, v131);
			v133 = fla((fp as u64).wrapping_add(36864), 4);
			id097e43695e3481e(cx, fp.wrapping_add(46592), v6, v132, v128);
			v135 = fla((fp as u64).wrapping_add(49664), 64);
			cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(49664), &v6, 64);
			v138 = (((v130 as u64)) as *const u32).read_unaligned();
			v139 = icf4e1a1928d3c175(cx, fp.wrapping_add(46592), v6, v52, v138);
			v140 = fla((fp as u64).wrapping_add(39168), 104);
			v142 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v143 = icf4e1a1928d3c175(cx, fp.wrapping_add(46592), v6, v52, v142);
			v144 = fla((fp as u64).wrapping_add(46592), 64);
			cpyb((fp as u64).wrapping_add(46592), (fp as u64).wrapping_add(34816), &v6, 64);
			v146 = ld_u64(((fp as u64).wrapping_add(46592)) as *const u8, iota(0), 64);
			v148 = lda_u32_o(add64(v146, splat64(4u64 as u64)), v6);
			v149 = fla((fp as u64).wrapping_add(42496), 4);
			i6f989ba3f065bd7d(cx, fp.wrapping_add(46592), v6, splat64(v143 as u64), v121, v148);
			v151 = fla((fp as u64).wrapping_add(72704), 104);
			cpyb((fp as u64).wrapping_add(39168), (fp as u64).wrapping_add(72704), &v6, 104);
			ibc07c56c600d0937(cx, fp.wrapping_add(46592), v6, v129, v139, a30, a31, a27, v77);
			ief79a31c3d498e68(cx, fp.wrapping_add(46592), v6, v129, v140, a30, a31, a28);
			return ;
		}
	}
}

/// `clif_f17_cell`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8f0d94406bac80b9(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>, a5: u32, a6: u32, a7: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v14: u32;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v35: R<1>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v57: R<1>;
	let mut v58: u32;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: u64;
	let mut v63: u64;
	let mut v64: u64;
	let mut v65: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	'b5: {
		v0 = k;
		v14 = 0u32;
		v15 = (l64(a0)[first(&v0) & 15] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = (l64(a1)[first(&v0) & 15] as u64);
		v21 = eq64(a1, splat64(v19 as u64));
		v22 = bic_r(v0, v21);
		v23 = orr_r(v18, v22);
		v24 = (l64(a2)[first(&v0) & 15] as u64);
		v26 = eq64(a2, splat64(v24 as u64));
		v27 = bic_r(v0, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			v35 = lda_u32_o(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v39 = iff8aaf5e1644254b(cx, fp.wrapping_add(5120), v0, a0, a3, add_r(add_r(splat(4u32 as u32), mul_r(splat(a5 as u32), v35)), a4), 1u32);
			v40 = lo::<1, 2>(v39);
			v42 = cne_r(v40, splat(255u32 as u32));
			v43 = bic_r(v0, v42);
			v44 = any(&v43);
			if v44 {
				(v52, v53, v54) = (v43, v43, splat(v14 as u32));
				'l6: loop {
					v55 = any(&v52);
					if v55 {
						v57 = iota(cx.lid0 % 32);
						v58 = (words1(v57)[first(&v52) & 15] as u32);
						v60 = ceq_r(v57, splat(v58 as u32));
						v61 = and_r(v52, v60);
						v62 = (l64(a0)[first(&v61) & 15] as u64);
						v63 = (l64(a1)[first(&v61) & 15] as u64);
						v64 = (l64(a2)[first(&v61) & 15] as u64);
						v65 = (words1(a7)[first(&v61) & 15] as u32);
						v66 = ie6eebd05aa8ca113(cx, fp.wrapping_add(3072), v61, v62, v63, v64, a6, v65);
						v67 = bsl_r(v61, splat(v66 as u32), v54);
						v68 = bic_r(v52, v61);
						(v52, v53, v54) = (v68, v61, v67);
						continue 'l6;
					} else {
						v70 = bsl_r(v43, v54, v40);
						v48 = v70;
						break 'b5;
					}
				}
			} else {
				v48 = v40;
				break 'b5;
			}
		} else {
			v46 = i66d8854d42494dbf(cx, fp.wrapping_add(0), v0, v15, v19, v24, a3, a4, a5, a6, a7);
			v48 = v46;
			break 'b5;
		}
	}
	return v48;
}

/// `pcol_whole`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8f2c6c314768cc1d(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v14: R<1>;
	let mut v16: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v34: R<2>;
	'b5: {
		v3 = k;
		v7 = (l64(a0)[first(&v3) & 15] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v3, v9);
		v11 = any(&v10);
		if v11 {
			v14 = lda_u32_o(add64(a0, splat64(0u64 as u64)), v3);
			v16 = i7b4bcaf35c5c8c4a(cx, fp.wrapping_add(1536), v3, add64(a0, splat64(8u64 as u64)), a1);
			v18 = ceq_r(v14, splat(0u32 as u32));
			v19 = bic_r(v3, v18);
			v20 = any(&v19);
			if v20 {
				v26 = v16;
				v28 = shlv64(v26, and_r(lo::<1, 2>(cat_w(v14, R([vdupq_n_u32(0); 1]))), splat(63)));
				v30 = i7b4bcaf35c5c8c4a(cx, fp.wrapping_add(1536), v19, add64(a0, splat64(72u64 as u64)), a1);
				v34 = bsl_w(v19, orr_r(v28, v30), v16);
				v24 = v34;
				break 'b5;
			} else {
				v24 = v16;
				break 'b5;
			}
		} else {
			v22 = i785c5e920db6cad4(cx, fp.wrapping_add(0), v3, v7, a1);
			v24 = v22;
			break 'b5;
		}
	}
	return v24;
}

/// `intern_made_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8f5dd3d4b855cee6(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v9: R<1>;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v74: u32;
	let mut v75: bool;
	let mut v82: bool;
	let mut v79: u32;
	let mut v80: bool;
	let mut v87: R<1>;
	let mut v92: u32;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v108: u32;
	let mut v109: u64;
	let mut v110: u64;
	let mut v112: u32;
	let mut v113: u64;
	let mut v114: u64;
	let mut v117: u64;
	let mut v119: u32;
	let mut v121: u64;
	let mut v123: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: u32;
	let mut v132: R<1>;
	let mut v133: u32;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v137: u64;
	let mut v138: u64;
	let mut v154: u32;
	let mut v155: u64;
	let mut v156: R<2>;
	let mut v157: u64;
	let mut v158: bool;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v162: bool;
	let mut v183: u32;
	let mut v164: u64;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v169: R<1>;
	let mut v170: u32;
	let mut v179: u32;
	let mut v175: u64;
	let mut v176: u64;
	let mut v177: u32;
	v9 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7936);
	v51 = (fp as u64).wrapping_add(13568);
	if62cd387a848791b(cx, fp.wrapping_add(23552), v9);
	v53 = (fp as u64).wrapping_add(40448);
	core::ptr::copy((v53 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v56 = if762121b01fc084b(cx, fp.wrapping_add(23552), v9, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v60 = id2ad57e00e046617(cx, fp.wrapping_add(23552), v9, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v70 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v71 = a4.wrapping_add(v70);
			v72 = a5.wrapping_add(v70);
			v74 = (((v72.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v75 = (v74 != 0u32);
			if v75 {
				v82 = v75;
				break 'b5;
			} else {
				v79 = (((v72.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v80 = (v79 != 0u32);
				v82 = v80;
				break 'b5;
			}
		}
		if v82 {
			return ;
		} else {
			v87 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(16u32) as u32), a28);
			v92 = (((v71.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v94 = cge_r(v87, splat(v92 as u32));
			v95 = and_r(v9, v94);
			v96 = bic_r(v9, v95);
			v97 = any(&v96);
			if v97 {
				v100 = cne_r(v87, splat(0u32 as u32));
				v101 = and_r(v96, v100);
				v102 = orr_r(v95, v101);
				v103 = bic_r(v96, v102);
				v104 = any(&v103);
				if v104 {
					'b16: {
						v108 = (((v64.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v109 = icf4e1a1928d3c175(cx, fp.wrapping_add(23552), v103, v50, v108);
						v110 = (fp as u64).wrapping_add(20224);
						v112 = (((v64.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v113 = icf4e1a1928d3c175(cx, fp.wrapping_add(23552), v103, v50, v112);
						v114 = (fp as u64).wrapping_add(23808);
						core::ptr::write_bytes((v114 as u64) as *mut u8, 0, 16);
						(((v114 as u64)) as *mut u64).write_unaligned(v113);
						v117 = (fp as u64).wrapping_add(23816);
						v119 = (((v113.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						(((v117 as u64)) as *mut u32).write_unaligned(v119);
						v121 = (fp as u64).wrapping_add(24576);
						core::ptr::copy((v114 as u64) as *const u8, (v121 as u64) as *mut u8, 16);
						v123 = (fp as u64).wrapping_add(20736);
						core::ptr::copy((v114 as u64) as *const u8, (v110 as u64) as *mut u8, 16);
						v127 = (((v109.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v128 = v109.wrapping_add(324u64);
						v129 = (((v128 as u64)) as *const u32).read_unaligned();
						if v104 {
							if ((v129 < v127)) {
								(v132, v133) = (v103, v129);
								'l17: loop {
									'b22: {
										v137 = v109.wrapping_add(((384u32.wrapping_add(16u32.wrapping_mul(v133)) as u64)));
										v138 = (((base_on(&v132, (v137 as u64)) as u64)) as *const u64).read_unaligned();
										if ((v138 != 18446744073709551615u64)) {
											break 'b22;
										} else {
											v154 = (((base_on(&v132, (v64.wrapping_add(4u64) as u64)) as u64)) as *const u32).read_unaligned();
											v155 = icf4e1a1928d3c175(cx, fp.wrapping_add(23552), v132, v50, v154);
											v156 = fla((fp as u64).wrapping_add(22016), 24);
											v157 = (l64(v156)[first(&v132) & 15] as u64);
											v158 = i73623b5fb4edc367(cx, fp.wrapping_add(23552), v132, v109, v155, v133, v157);
											if ((!v158)) {
												break 'b22;
											} else {
												v162 = any(&v132);
												if v162 {
													'b35: {
														v164 = (fp as u64).wrapping_add(23552);
														core::ptr::copy((v110 as u64) as *const u8, (v164 as u64) as *mut u8, 16);
														v166 = fla((fp as u64).wrapping_add(24064), 24);
														cpyb((fp as u64).wrapping_add(24064), (fp as u64).wrapping_add(22016), &v132, 24);
														v168 = i43b9c35bdb893fec(cx, fp.wrapping_add(26112), v132, v166);
														v169 = iceed3d050a0a22a3(cx, fp.wrapping_add(26112), v132, splat64(v164 as u64), v166, v168);
														v170 = (words1(v169)[first(&v132) & 15] as u32);
														if ((v170 != 4294967295u32)) {
															v179 = v170;
															break 'b35;
														} else {
															v175 = (l64(v166)[first(&v132) & 15] as u64);
															v176 = (l64(v168)[first(&v132) & 15] as u64);
															v177 = i791101c831923aa7(cx, fp.wrapping_add(26112), v132, v164, v175, v176);
															v179 = v177;
															break 'b35;
														}
													}
													(((v137 as u64)) as *mut u64).write_unaligned(((v179 as u64)));
													break 'b22;
												} else {
													break 'b22;
												}
											}
										}
									}
									v149 = bic_r(v132, v102);
									v150 = any(&v149);
									if v150 {
										v183 = v133.wrapping_add(1u32);
										if v150 {
											if ((v183 < v127)) {
												(v132, v133) = (v149, v183);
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
					v141 = bic_r(v103, v102);
					v142 = any(&v141);
					if v142 {
						(((v128 as u64)) as *mut u32).write_unaligned(v127);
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
		}
	}
}

/// `probe_bound`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8f8e017869e8b883(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<1> {
	let mut v11: R<1>;
	let mut v32: u32;
	let mut v33: u64;
	let mut v40: u64;
	let mut v41: bool;
	let mut v42: u64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v67: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: u64;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v85: R<2>;
	let mut v89: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v149: R<2>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v161: R<2>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v238: R<2>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v172: R<1>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v246: R<1>;
	let mut v248: R<1>;
	let mut v251: R<1>;
	let mut v197: bool;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v199: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<2>;
	let mut v262: R<1>;
	let mut v263: R<2>;
	let mut v264: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v200: R<1>;
	let mut v273: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v218: R<1>;
	let mut v220: R<1>;
	let mut v223: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v227: R<1>;
	let mut v288: bool;
	let mut v235: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: bool;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v310: R<2>;
	let mut v317: R<1>;
	let mut v320: R<1>;
	let mut v290: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v326: R<1>;
	let mut v339: bool;
	let mut v333: R<1>;
	let mut v334: bool;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: bool;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v387: R<2>;
	let mut v389: R<2>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<2>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v399: R<1>;
	let mut v400: u32;
	let mut v401: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v362: bool;
	let mut v402: bool;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: bool;
	let mut v406: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: bool;
	let mut v404: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v414: R<2>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v424: R<1>;
	let mut v427: R<1>;
	let mut v428: u32;
	let mut v429: R<1>;
	let mut v430: bool;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v484: R<1>;
	let mut v486: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: bool;
	let mut v439: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: bool;
	let mut v432: R<1>;
	let mut v495: R<2>;
	let mut v499: R<2>;
	let mut v501: R<2>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: bool;
	let mut v508: R<1>;
	let mut v447: R<2>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v454: R<2>;
	let mut v456: u64;
	let mut v461: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: bool;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v521: u64;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: bool;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: R<2>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v543: R<1>;
	let mut v544: u32;
	let mut v545: R<1>;
	let mut v464: u32;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v471: R<1>;
	let mut v474: R<1>;
	let mut v529: R<2>;
	let mut v533: R<2>;
	let mut v546: bool;
	let mut v537: R<2>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v541: R<1>;
	let mut v556: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v561: bool;
	let mut v548: R<1>;
	let mut v476: u32;
	let mut v564: R<2>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v574: R<1>;
	let mut v577: R<1>;
	let mut v578: u32;
	let mut v579: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v554: R<1>;
	let mut v580: bool;
	let mut v589: R<1>;
	let mut v592: R<1>;
	let mut v593: R<1>;
	let mut v594: bool;
	let mut v582: R<1>;
	let mut v597: R<2>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v604: R<2>;
	let mut v606: u64;
	let mut v611: R<1>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: bool;
	let mut v614: u32;
	let mut v621: R<1>;
	let mut v622: u32;
	let mut v623: R<2>;
	let mut v619: R<1>;
	let mut v624: bool;
	let mut v631: R<1>;
	let mut v633: R<1>;
	let mut v634: R<1>;
	let mut v635: bool;
	let mut v626: R<2>;
	let mut v647: u32;
	let mut v638: R<2>;
	let mut v640: R<2>;
	let mut v641: R<2>;
	let mut v627: R<2>;
	let mut v629: R<1>;
	let mut v644: u32;
	'b4: {
		v11 = k;
		v32 = 0u32;
		v33 = 0u64;
		v40 = 0u64;
		v41 = false;
		v42 = (l64(a0)[first(&v11) & 15] as u64);
		v44 = eq64(a0, splat64(v42 as u64));
		v45 = bic_r(v11, v44);
		v46 = any(&v45);
		if v46 {
			v49 = lda_u32(add64(a0, splat64(308u64 as u64)), v11);
			(v55, v56, v57, v58, v59, v60, v61, v62, v63, v64, v65, v66) = (v11, v49, splat64(v40 as u64), splat64(v40 as u64), splat64(v40 as u64), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(if v41 { u32::MAX } else { 0 }), splat(0u32 as u32));
			'l3: loop {
				v67 = any(&v55);
				if v67 {
					v70 = cne_r(v56, splat(4294967295u32 as u32));
					v71 = and_r(v55, v70);
					v72 = any(&v71);
					if v72 {
						'b11: {
							v75 = fla((fp as u64).wrapping_add(768), 80);
							v76 = fla((fp as u64).wrapping_add(3328), 80);
							v77 = (l64(a0)[first(&v71) & 15] as u64);
							v79 = eq64(a0, splat64(v77 as u64));
							v80 = bic_r(v71, v79);
							v81 = any(&v80);
							if v81 {
								i7be600293075a3b6(cx, fp.wrapping_add(9728), v71, a0, v56);
								v85 = fla((fp as u64).wrapping_add(18432), 80);
								cpyb((fp as u64).wrapping_add(3328), (fp as u64).wrapping_add(18432), &v71, 80);
								break 'b11;
							} else {
								i026a0bc39dc77f50(cx, fp.wrapping_add(9728), v71, v77, v56);
								v89 = fla((fp as u64).wrapping_add(18432), 80);
								cpyb((fp as u64).wrapping_add(3328), (fp as u64).wrapping_add(18432), &v71, 80);
								break 'b11;
							}
						}
						cpyb((fp as u64).wrapping_add(768), (fp as u64).wrapping_add(3328), &v71, 80);
						v94 = ld_u64(((fp as u64).wrapping_add(3328).wrapping_add(0u64)) as *const u8, iota(0), 80);
						v96 = ld_u64(((fp as u64).wrapping_add(3328).wrapping_add(24u64)) as *const u8, iota(0), 80);
						v98 = ld_u64(((fp as u64).wrapping_add(3328).wrapping_add(32u64)) as *const u8, iota(0), 80);
						v100 = ld_u32(((fp as u64).wrapping_add(3328).wrapping_add(40u64)) as *const u8, iota(0), 80);
						v102 = ld_u32(((fp as u64).wrapping_add(3328).wrapping_add(44u64)) as *const u8, iota(0), 80);
						v104 = ld_u32(((fp as u64).wrapping_add(3328).wrapping_add(48u64)) as *const u8, iota(0), 80);
						v106 = ld_u32(((fp as u64).wrapping_add(3328).wrapping_add(52u64)) as *const u8, iota(0), 80);
						v108 = ld_u32(((fp as u64).wrapping_add(3328).wrapping_add(56u64)) as *const u8, iota(0), 80);
						v110 = cne_r(ld_u8(((fp as u64).wrapping_add(3328).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
						v111 = bsl_w(v71, v94, v57);
						v112 = bsl_w(v71, v96, v58);
						v113 = bsl_w(v71, v98, v59);
						v114 = bsl_r(v71, v100, v60);
						v115 = bsl_r(v71, v102, v61);
						v116 = bsl_r(v71, v104, v62);
						v117 = bsl_r(v71, v106, v63);
						v118 = bsl_r(v71, v108, v64);
						v119 = bsl_r(v71, v110, v65);
						v120 = sub_r(v116, v115);
						cpy(l64(add64(a0, splat64(184u64 as u64))), at((fp as u64).wrapping_add(3328), iota(0), 80), &v71, 80);
						v124 = ceq_r(v120, splat(0u32 as u32));
						v125 = and_r(v71, v124);
						v126 = bic_r(v71, v125);
						v127 = any(&v126);
						if v127 {
							'b18: {
								v129 = v119;
								v130 = and_r(v126, v129);
								v131 = any(&v130);
								if v131 {
									'b19: {
										v134 = add64(a0, splat64(304u64 as u64));
										v135 = lda_u32(v134, v130);
										v137 = cne_r(v135, splat(0u32 as u32));
										v138 = and_r(v130, v137);
										v139 = bic_r(v130, v137);
										v140 = any(&v138);
										if v140 {
											v149 = lda_u64(add64(a0, splat64(280u64 as u64)), v138);
											v157 = lda_u64(add64(v111, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), and_r((lo::<1, 2>(shr64(v149, (0u64 as u32) % 64))), splat(15u32 as u32)))), R([vdupq_n_u32(0); 1]))), v138);
											v160 = v157;
											break 'b19;
										} else {
											v160 = splat64(v33 as u64);
											break 'b19;
										}
									}
									v161 = bsl_w(v139, splat64(0u64 as u64), v160);
									v163 = eq64(v161, splat64(0u64 as u64));
									v164 = and_r(v130, v163);
									v166 = bsl_r(v164, add_r(v66, v120), v66);
									v167 = orr_r(v125, v164);
									v168 = bic_r(v130, v167);
									v169 = any(&v168);
									if v169 {
										v172 = lda_u32(add64(v111, splat64(632u64 as u64)), v168);
										v179 = mul64(shr64(add64(add64(v161, mul64(splat64(4u64 as u64), add64(cat_w(v172, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64));
										v180 = i6fe75966d662e33c(cx, fp.wrapping_add(9728), v168, a0, 0u32);
										v191 = lda_u32(add64(v111, add64(v161, cat_w(mul_r(splat(4u32 as u32), and_r((lo::<1, 2>(shr64(mul64(v180, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v172)), R([vdupq_n_u32(0); 1])))), v168);
										(v194, v195, v196) = (v168, v191, v166);
										'l26: loop {
											'b34: {
												v197 = any(&v194);
												if v197 {
													v203 = cne_r(v195, splat(0u32 as u32));
													v204 = and_r(v194, v203);
													v205 = any(&v204);
													if v205 {
														'b41: {
															v209 = sub_r(add_r(v115, v195), splat(1u32 as u32));
															v210 = lda_u32(v134, v204);
															v211 = i8c71909effe83b03(cx, fp.wrapping_add(9728), v204, a0, v75, v209, v210);
															v212 = ceq_r(v211, splat((0i64 as i32) as u32));
															v213 = v212;
															v214 = and_r(v204, v213);
															v215 = any(&v214);
															if v215 {
																v218 = if07c84cf029809e9(cx, fp.wrapping_add(9728), v214, a0, v75, v209);
																v220 = bsl_r(v214, ceq_r(v218, R([vdupq_n_u32(0); 1])), v212);
																v223 = v220;
																break 'b41;
															} else {
																v223 = v212;
																break 'b41;
															}
														}
														v224 = v223;
														v225 = and_r(v204, v224);
														v227 = bsl_r(v225, add_r(v196, splat(1u32 as u32)), v196);
														if v205 {
															v235 = lda_u32(add64(v111, add64(v179, cat_w(mul_r(splat(4u32 as u32), sub_r(v195, splat(1u32 as u32))), R([vdupq_n_u32(0); 1])))), v204);
															(v194, v195, v196) = (v204, v235, v227);
															continue 'l26;
														} else {
															v199 = v227;
															break 'b34;
														}
													} else {
														v199 = v196;
														break 'b34;
													}
												} else {
													v199 = v196;
													break 'b34;
												}
											}
											v200 = orr_r(v167, v168);
											(v143, v144) = (v200, v199);
											break 'b18;
										}
									} else {
										(v143, v144) = (v167, v166);
										break 'b18;
									}
								} else {
									(v143, v144) = (v125, v66);
									break 'b18;
								}
							}
							v145 = bic_r(v126, v143);
							v146 = any(&v145);
							if v146 {
								'b27: {
									v238 = add64(a0, splat64(304u64 as u64));
									v239 = lda_u32(v238, v145);
									v240 = cne_r(v239, splat(0u32 as u32));
									v241 = v240;
									v242 = and_r(v145, v241);
									v243 = any(&v242);
									if v243 {
										v246 = i3ebf691150abcae3(cx, fp.wrapping_add(9728), v242, a0, v56);
										v248 = bsl_r(v242, ceq_r(v246, R([vdupq_n_u32(0); 1])), v240);
										v251 = v248;
										break 'b27;
									} else {
										v251 = v240;
										break 'b27;
									}
								}
								v252 = v251;
								v253 = and_r(v145, v252);
								v254 = orr_r(v143, v253);
								v255 = bic_r(v145, v254);
								v256 = any(&v255);
								if v256 {
									v258 = i8cbe59dad1b0828b(cx, fp.wrapping_add(9728), v255, a0, v75);
									v259 = v258;
									v260 = and_r(v255, v259);
									v261 = add64(a0, splat64(332u64 as u64));
									v262 = lda_u32(v261, v260);
									v263 = add64(a0, splat64(328u64 as u64));
									v264 = lda_u32(v263, v260);
									v267 = bsl_r(v260, add_r(v144, sub_r(v262, v264)), v144);
									v268 = orr_r(v254, v260);
									v269 = bic_r(v255, v268);
									v270 = any(&v269);
									if v270 {
										v273 = lda_u32(v238, v269);
										v275 = ceq_r(v273, splat(0u32 as u32));
										v276 = and_r(v269, v275);
										v278 = bsl_r(v276, add_r(v267, v120), v267);
										v279 = orr_r(v268, v276);
										v280 = bic_r(v269, v279);
										v281 = any(&v280);
										if v281 {
											(v286, v287) = (v280, splat(0u32 as u32));
											'l42: loop {
												'b49: {
													v288 = any(&v286);
													if v288 {
														'b50: {
															v296 = lda_u32(v238, v286);
															v297 = clt_r(v287, v296);
															v299 = and_r(v297, clt_r(v287, v118));
															v300 = v299;
															v301 = and_r(v286, v300);
															v302 = any(&v301);
															if v302 {
																v307 = lda_u8(add64(v112, cat_w(v287, R([vdupq_n_u32(0); 1]))), v301);
																v308 = v307;
																v310 = lda_u64(add64(a0, splat64(280u64 as u64)), v301);
																v317 = bsl_r(v301, ceq_r(v308, and_r((lo::<1, 2>(shrv64(v310, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v287), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v299);
																v320 = v317;
																break 'b50;
															} else {
																v320 = v299;
																break 'b50;
															}
														}
														v321 = v320;
														v322 = and_r(v286, v321);
														v323 = any(&v322);
														if v323 {
															v326 = bsl_r(v322, add_r(v287, splat(1u32 as u32)), v287);
															(v286, v287) = (v322, v326);
															continue 'l42;
														} else {
															break 'b49;
														}
													} else {
														break 'b49;
													}
												}
												'b56: {
													v290 = lda_u32(v238, v280);
													v292 = ceq_r(v287, v290);
													v293 = and_r(v280, v292);
													v294 = any(&v293);
													if v294 {
														(v336, v337, v338) = (v293, v115, v116);
														'l55: loop {
															'b63: {
																v339 = any(&v336);
																if v339 {
																	v342 = clt_r(v337, v338);
																	v343 = and_r(v336, v342);
																	v344 = any(&v343);
																	if v344 {
																		v348 = R([{ let r = 0usize; vshlq_u32(add_r(v337, v338).0[r], vdupq_n_s32(-1)) }]);
																		v349 = i8c71909effe83b03(cx, fp.wrapping_add(9728), v343, a0, v75, v348, v287);
																		v351 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v349.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
																		v352 = and_r(v343, v351);
																		v353 = bic_r(v343, v351);
																		v355 = bsl_r(v352, add_r(v348, splat(1u32 as u32)), v337);
																		v356 = bsl_r(v353, v348, v338);
																		(v336, v337, v338) = (v343, v355, v356);
																		continue 'l55;
																	} else {
																		(v359, v360, v361) = (v293, v337, v116);
																		break 'b63;
																	}
																} else {
																	(v359, v360, v361) = (v293, v337, v116);
																	break 'b63;
																}
															}
															'l63: loop {
																'b71: {
																	v362 = any(&v359);
																	if v362 {
																		v370 = clt_r(v360, v361);
																		v371 = and_r(v359, v370);
																		v372 = any(&v371);
																		if v372 {
																			v376 = R([{ let r = 0usize; vshlq_u32(add_r(v360, v361).0[r], vdupq_n_s32(-1)) }]);
																			v377 = i8c71909effe83b03(cx, fp.wrapping_add(9728), v371, a0, v75, v376, v287);
																			v379 = R([{ let r = 0usize; vcleq_s32(vreinterpretq_s32_u32(v377.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
																			v380 = and_r(v371, v379);
																			v381 = bic_r(v371, v379);
																			v383 = bsl_r(v380, add_r(v376, splat(1u32 as u32)), v360);
																			v384 = bsl_r(v381, v376, v361);
																			(v359, v360, v361) = (v371, v383, v384);
																			continue 'l63;
																		} else {
																			break 'b71;
																		}
																	} else {
																		break 'b71;
																	}
																}
																v366 = bsl_r(v293, add_r(v278, sub_r(v360, v337)), v278);
																v367 = orr_r(v279, v293);
																(v331, v332) = (v367, v366);
																break 'b56;
															}
														}
													} else {
														(v331, v332) = (v279, v278);
														break 'b56;
													}
												}
												v333 = bic_r(v280, v331);
												v334 = any(&v333);
												if v334 {
													v387 = fla((fp as u64).wrapping_add(9728), 80);
													cpyb((fp as u64).wrapping_add(9728), (fp as u64).wrapping_add(768), &v333, 80);
													v389 = fla((fp as u64).wrapping_add(9792), 80);
													v390 = cne_r(ld_u8(((fp as u64).wrapping_add(9792)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
													v391 = v390;
													v392 = bic_r(v333, v391);
													v393 = ld_u64(((fp as u64).wrapping_add(9728)) as *const u8, iota(0), 80);
													v395 = lda_u32(add64(v393, splat64(36u64 as u64)), v392);
													v396 = bsl_r(v392, v395, splat(0u32 as u32));
													(v399, v400, v401) = (v333, 0u32, splat(4294967295u32 as u32));
													'l64: loop {
														'b74: {
															v402 = any(&v399);
															if v402 {
																v406 = clt_r(splat(v400 as u32), v396);
																v409 = and_r(v406, ceq_r(v401, splat(4294967295u32 as u32)));
																v410 = and_r(v399, v409);
																v411 = any(&v410);
																if v411 {
																	v414 = ia753f02077f7267c(cx, fp.wrapping_add(9728), v410, v75, v400);
																	v416 = lda_u32(add64(v414, splat64(4u64 as u64)), v410);
																	v417 = ceq_r(v416, splat(2u32 as u32));
																	v418 = v417;
																	v419 = and_r(v410, v418);
																	v421 = lda_u32(add64(v414, splat64(0u64 as u64)), v419);
																	v422 = lda_u32(v238, v419);
																	v424 = and_r(v417, cge_r(v421, v422));
																	(v427, v428, v429) = (v410, 0u32, v424);
																	'l75: loop {
																		'b84: {
																			v430 = any(&v427);
																			if v430 {
																				v439 = lda_u32(v238, v427);
																				v442 = and_r(clt_r(splat(v428 as u32), v439), v429);
																				v443 = and_r(v427, v442);
																				v444 = any(&v443);
																				if v444 {
																					v447 = add64(v414, splat64(8u64 as u64));
																					v451 = lda_u16(add64(v447, splat64(((2u32.wrapping_mul(v428) as u64)) as u64)), v443);
																					v452 = v451;
																					v454 = lda_u64(add64(a0, splat64(280u64 as u64)), v443);
																					v456 = (4u32.wrapping_mul(v428) as u64);
																					v461 = bsl_r(v443, ceq_r(v452, and_r((lo::<1, 2>(shr64(v454, (v456 as u32) % 64))), splat(15u32 as u32))), v429);
																					if v444 {
																						v464 = v428.wrapping_add(1u32);
																						(v427, v428, v429) = (v443, v464, v461);
																						continue 'l75;
																					} else {
																						v432 = v461;
																						break 'b84;
																					}
																				} else {
																					v432 = v429;
																					break 'b84;
																				}
																			} else {
																				v432 = v429;
																				break 'b84;
																			}
																		}
																		'b95: {
																			v434 = ceq_r(v432, R([vdupq_n_u32(0); 1]));
																			v435 = and_r(v410, v434);
																			v436 = bic_r(v410, v435);
																			v437 = any(&v436);
																			if v437 {
																				i65dd0921092252ec(cx, fp.wrapping_add(9728), v436, a0, v414);
																				v468 = lda_u32(v261, v436);
																				v469 = lda_u32(v263, v436);
																				v471 = bsl_r(v436, sub_r(v468, v469), v401);
																				v474 = v471;
																				break 'b95;
																			} else {
																				v474 = v401;
																				break 'b95;
																			}
																		}
																		if v411 {
																			v476 = v400.wrapping_add(1u32);
																			(v399, v400, v401) = (v410, v476, v474);
																			continue 'l64;
																		} else {
																			v404 = v474;
																			break 'b74;
																		}
																	}
																} else {
																	v404 = v401;
																	break 'b74;
																}
															} else {
																v404 = v401;
																break 'b74;
															}
														}
														if v334 {
															'b87: {
																v479 = ceq_r(v404, splat(4294967295u32 as u32));
																v480 = v479;
																v481 = and_r(v333, v480);
																v482 = lda_u32(v238, v481);
																v484 = and_r(v479, ceq_r(v482, splat(1u32 as u32)));
																v486 = and_r(v484, ne64(v113, splat64(0u64 as u64)));
																v489 = and_r(v486, cne_r(v114, splat(2u32 as u32)));
																v490 = and_r(v333, v489);
																v491 = any(&v490);
																if v491 {
																	v495 = lda_u64(add64(a0, splat64(280u64 as u64)), v490);
																	v499 = i6706a8d0c988bf7b(cx, fp.wrapping_add(9728), v490, v113, and_r((lo::<1, 2>(shr64(v495, (0u64 as u32) % 64))), splat(15u32 as u32)));
																	v501 = v499;
																	v503 = ne64(v501, splat64(0u64 as u64));
																	v504 = and_r(v490, v503);
																	v505 = any(&v504);
																	if v505 {
																		'b96: {
																			v518 = fla((fp as u64).wrapping_add(8192), 4);
																			v519 = i6fe75966d662e33c(cx, fp.wrapping_add(9728), v504, a0, 0u32);
																			v520 = fla((fp as u64).wrapping_add(8448), 4);
																			v521 = (l64(v501)[first(&v504) & 15] as u64);
																			v523 = eq64(v501, splat64(v521 as u64));
																			v524 = bic_r(v504, v523);
																			v525 = any(&v524);
																			if v525 {
																				id54f0c46df02fac8(cx, fp.wrapping_add(9728), v504, v501, v519);
																				v529 = fla((fp as u64).wrapping_add(11264), 4);
																				cpyw((fp as u64).wrapping_add(8448), (fp as u64).wrapping_add(11264), &v504, 8);
																				break 'b96;
																			} else {
																				ib19015367d6065d6(cx, fp.wrapping_add(9728), v504, v521, v519);
																				v533 = fla((fp as u64).wrapping_add(11264), 4);
																				cpyw((fp as u64).wrapping_add(8448), (fp as u64).wrapping_add(11264), &v504, 8);
																				break 'b96;
																			}
																		}
																		cpyw((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(8448), &v504, 8);
																		v537 = fla((fp as u64).wrapping_add(8320), 4);
																		v538 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(8320)).wrapping_add(0) as *const u32).add(16 * r)) }]);
																		v539 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(8192)).wrapping_add(0) as *const u32).add(16 * r)) }]);
																		v541 = bsl_r(v504, sub_r(v538, v539), v404);
																		v508 = v541;
																		break 'b87;
																	} else {
																		v508 = v404;
																		break 'b87;
																	}
																} else {
																	v508 = v404;
																	break 'b87;
																}
															}
															cpyb((fp as u64).wrapping_add(9728), (fp as u64).wrapping_add(768), &v333, 80);
															v510 = cne_r(ld_u8(((fp as u64).wrapping_add(9792)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
															v511 = v510;
															v512 = bic_r(v333, v511);
															v513 = ld_u64(((fp as u64).wrapping_add(9728)) as *const u8, iota(0), 80);
															v515 = lda_u32(add64(v513, splat64(36u64 as u64)), v512);
															v516 = bsl_r(v512, v515, splat(0u32 as u32));
															(v543, v544, v545) = (v333, 0u32, v508);
															'l94: loop {
																'b103: {
																	v546 = any(&v543);
																	if v546 {
																		v556 = clt_r(splat(v544 as u32), v516);
																		v559 = and_r(v556, ceq_r(v545, splat(4294967295u32 as u32)));
																		v560 = and_r(v543, v559);
																		v561 = any(&v560);
																		if v561 {
																			v564 = ia753f02077f7267c(cx, fp.wrapping_add(9728), v560, v75, v544);
																			v566 = lda_u32(add64(v564, splat64(4u64 as u64)), v560);
																			v567 = ceq_r(v566, splat(0u32 as u32));
																			v568 = v567;
																			v569 = and_r(v560, v568);
																			v571 = lda_u32(add64(v564, splat64(0u64 as u64)), v569);
																			v572 = lda_u32(v238, v569);
																			v574 = and_r(v567, ceq_r(v571, v572));
																			(v577, v578, v579) = (v560, 0u32, v574);
																			'l104: loop {
																				'b109: {
																					v580 = any(&v577);
																					if v580 {
																						v589 = lda_u32(v238, v577);
																						v592 = and_r(clt_r(splat(v578 as u32), v589), v579);
																						v593 = and_r(v577, v592);
																						v594 = any(&v593);
																						if v594 {
																							v597 = add64(v564, splat64(8u64 as u64));
																							v601 = lda_u16(add64(v597, splat64(((2u32.wrapping_mul(v578) as u64)) as u64)), v593);
																							v602 = v601;
																							v604 = lda_u64(add64(a0, splat64(280u64 as u64)), v593);
																							v606 = (4u32.wrapping_mul(v578) as u64);
																							v611 = bsl_r(v593, ceq_r(v602, and_r((lo::<1, 2>(shr64(v604, (v606 as u32) % 64))), splat(15u32 as u32))), v579);
																							if v594 {
																								v614 = v578.wrapping_add(1u32);
																								(v577, v578, v579) = (v593, v614, v611);
																								continue 'l104;
																							} else {
																								v582 = v611;
																								break 'b109;
																							}
																						} else {
																							v582 = v579;
																							break 'b109;
																						}
																					} else {
																						v582 = v579;
																						break 'b109;
																					}
																				}
																				'b115: {
																					v584 = ceq_r(v582, R([vdupq_n_u32(0); 1]));
																					v585 = and_r(v560, v584);
																					v586 = bic_r(v560, v585);
																					v587 = any(&v586);
																					if v587 {
																						(v621, v622, v623) = (v586, 0u32, splat64(2611923443488327891u64 as u64));
																						'l114: loop {
																							'b122: {
																								v624 = any(&v621);
																								if v624 {
																									v631 = lda_u32(v238, v621);
																									v633 = clt_r(splat(v622 as u32), v631);
																									v634 = and_r(v621, v633);
																									v635 = any(&v634);
																									if v635 {
																										v638 = i6fe75966d662e33c(cx, fp.wrapping_add(9728), v634, a0, v622);
																										v640 = ia36bd51a904162b8(cx, fp.wrapping_add(9728), v634, v111, 0u32, v623, v638);
																										v641 = bsl_w(v634, v640, v623);
																										if v635 {
																											v644 = v622.wrapping_add(1u32);
																											(v621, v622, v623) = (v634, v644, v641);
																											continue 'l114;
																										} else {
																											v626 = v641;
																											break 'b122;
																										}
																									} else {
																										v626 = v623;
																										break 'b122;
																									}
																								} else {
																									v626 = v623;
																									break 'b122;
																								}
																							}
																							v627 = ibcbd3c16d4f7898b(cx, fp.wrapping_add(9728), v586, v111, 0u32, v544, v626);
																							v629 = bsl_r(v586, (lo::<1, 2>(v627)), v545);
																							v619 = v629;
																							break 'b115;
																						}
																					} else {
																						v619 = v545;
																						break 'b115;
																					}
																				}
																				if v561 {
																					v647 = v544.wrapping_add(1u32);
																					(v543, v544, v545) = (v560, v647, v619);
																					continue 'l94;
																				} else {
																					v548 = v619;
																					break 'b103;
																				}
																			}
																		} else {
																			v548 = v545;
																			break 'b103;
																		}
																	} else {
																		v548 = v545;
																		break 'b103;
																	}
																}
																v550 = ceq_r(v548, splat(4294967295u32 as u32));
																v551 = bic_r(v333, v550);
																v554 = bsl_r(v333, add_r(v332, bsl_r(v551, v548, v120)), v332);
																(v55, v56, v57, v58, v59, v60, v61, v62, v63, v64, v65, v66) = (v71, v117, v111, v112, v113, v114, v115, v116, v117, v118, v119, v554);
																continue 'l3;
															}
														} else {
															(v55, v56, v57, v58, v59, v60, v61, v62, v63, v64, v65, v66) = (v71, v117, v111, v112, v113, v114, v115, v116, v117, v118, v119, v332);
															continue 'l3;
														}
													}
												} else {
													(v55, v56, v57, v58, v59, v60, v61, v62, v63, v64, v65, v66) = (v71, v117, v111, v112, v113, v114, v115, v116, v117, v118, v119, v332);
													continue 'l3;
												}
											}
										} else {
											(v55, v56, v57, v58, v59, v60, v61, v62, v63, v64, v65, v66) = (v71, v117, v111, v112, v113, v114, v115, v116, v117, v118, v119, v278);
											continue 'l3;
										}
									} else {
										(v55, v56, v57, v58, v59, v60, v61, v62, v63, v64, v65, v66) = (v71, v117, v111, v112, v113, v114, v115, v116, v117, v118, v119, v267);
										continue 'l3;
									}
								} else {
									(v55, v56, v57, v58, v59, v60, v61, v62, v63, v64, v65, v66) = (v71, v117, v111, v112, v113, v114, v115, v116, v117, v118, v119, v144);
									continue 'l3;
								}
							} else {
								(v55, v56, v57, v58, v59, v60, v61, v62, v63, v64, v65, v66) = (v71, v117, v111, v112, v113, v114, v115, v116, v117, v118, v119, v144);
								continue 'l3;
							}
						} else {
							(v55, v56, v57, v58, v59, v60, v61, v62, v63, v64, v65, v66) = (v71, v117, v111, v112, v113, v114, v115, v116, v117, v118, v119, v66);
							continue 'l3;
						}
					} else {
						v53 = v66;
						break 'b4;
					}
				} else {
					v53 = v66;
					break 'b4;
				}
			}
		} else {
			v51 = ia81bbdd34d515774(cx, fp.wrapping_add(0), v11, v42);
			v53 = v51;
			break 'b4;
		}
	}
	return v53;
}

/// `delta_begin_runs`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8fe207f9aba3f23a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64) {
	let mut v25: R<1>;
	let mut v40: u32;
	let mut v42: u32;
	let mut v52: u64;
	let mut v54: u32;
	let mut v55: u64;
	let mut v59: u64;
	let mut v60: bool;
	let mut v81: u64;
	let mut v87: u8;
	let mut v92: u64;
	let mut v97: u32;
	let mut v93: bool;
	let mut v98: u64;
	let mut v104: u64;
	let mut v106: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v114: u64;
	let mut v117: u64;
	let mut v115: u64;
	let mut v120: u64;
	let mut v124: u64;
	let mut v130: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: bool;
	let mut v148: bool;
	let mut v151: bool;
	let mut v155: u64;
	let mut v159: u64;
	let mut v169: u64;
	let mut v172: u64;
	let mut v174: u32;
	let mut v143: u64;
	let mut v182: u32;
	let mut v184: u32;
	let mut v215: u32;
	let mut v211: u64;
	v25 = k;
	v40 = i772529c17488e5ff(cx, fp.wrapping_add(2560), v25, a0, a1);
	v42 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
	(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(810440018u32);
	(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(v40);
	(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((a0.wrapping_add(340u64) as u64)) as *mut u32).write_unaligned(0u32);
	v52 = 1103u64.checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
	(v54, v55) = (0u32, v52);
	'l1: loop {
		'b4: {
			v59 = a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(v54)) as u64)));
			v60 = (v54 < v42);
			if v60 {
				v81 = v55;
				break 'b4;
			} else {
				v81 = 0u64;
				break 'b4;
			}
		}
		'b9: {
			(((v59 as u64)) as *mut u64).write_unaligned(v81);
			if v60 {
				'b10: {
					v87 = (((a0.wrapping_add(((376u32.wrapping_add(v54) as u64))) as u64)) as *const u8).read_unaligned();
					if ((((v87 as u32)) == 1u32)) {
						v97 = 8u32;
						break 'b10;
					} else {
						v97 = 4u32;
						break 'b10;
					}
				}
				v98 = (v97 as u64);
				v104 = v55.wrapping_add(v98.wrapping_mul(((v40 as u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
				v92 = v104;
				break 'b9;
			} else {
				v92 = v55;
				break 'b9;
			}
		}
		'b15: {
			v93 = any(&v25);
			if v93 {
				v106 = v54.wrapping_add(1u32);
				if v93 {
					if ((v106 < 16u32)) {
						(v54, v55) = (v106, v92);
						continue 'l1;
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
			(((a0.wrapping_add(600u64) as u64)) as *mut u64).write_unaligned(v92);
			v64 = (v40 as u64);
			v65 = 4u64.wrapping_mul(v64);
			v69 = v92.wrapping_add(v65).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
			(((a0.wrapping_add(608u64) as u64)) as *mut u64).write_unaligned(v69);
			v75 = v69.wrapping_add(v65).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
			v76 = 2u64.wrapping_mul(v64);
			if ((16u64 < v76)) {
				v114 = 16u64;
				'l20: loop {
					v115 = v114.wrapping_mul(2u64);
					if v93 {
						if ((v115 < v76)) {
							v114 = v115;
							continue 'l20;
						} else {
							v117 = v115;
							break 'b21;
						}
					} else {
						v117 = v115;
						break 'b21;
					}
				}
			} else {
				v117 = 16u64;
				break 'b21;
			}
		}
		(((a0.wrapping_add(616u64) as u64)) as *mut u64).write_unaligned(v75);
		v120 = 4u64.wrapping_mul(v117);
		v124 = v75.wrapping_add(v120).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		(((a0.wrapping_add(624u64) as u64)) as *mut u64).write_unaligned(v124);
		v130 = v124.wrapping_add(v120).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		(v139, v140) = (0u32, v130);
		'l24: loop {
			'b29: {
				v141 = (v139 < v42);
				if v141 {
					v148 = i612227e6a30c0397(cx, fp.wrapping_add(2560), v25, a0, v139);
					v151 = v148;
					break 'b29;
				} else {
					v151 = v141;
					break 'b29;
				}
			}
			'b32: {
				v155 = a0.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(v139)) as u64)));
				if v151 {
					v159 = v140;
					break 'b32;
				} else {
					v159 = 0u64;
					break 'b32;
				}
			}
			'b35: {
				(((v155 as u64)) as *mut u64).write_unaligned(v159);
				if v151 {
					v169 = v140.wrapping_add(v120).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v65).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
					v172 = v169;
					break 'b35;
				} else {
					v172 = v140;
					break 'b35;
				}
			}
			'b40: {
				if v93 {
					v174 = v139.wrapping_add(1u32);
					if v93 {
						if ((v174 < 16u32)) {
							(v139, v140) = (v174, v172);
							continue 'l24;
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
			v143 = a0.wrapping_add(632u64);
			(((v143 as u64)) as *mut u32).write_unaligned(((v117.wrapping_sub(1u64) as u32)));
			v182 = 0u32;
			'l43: loop {
				'b48: {
					v184 = 776u32.wrapping_add(16u32.wrapping_mul(v182));
					(((a0.wrapping_add(((v184 as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
					(((a0.wrapping_add(((v184.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
					(((a0.wrapping_add(((v184.wrapping_add(8u32) as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
					(((a0.wrapping_add(((v184.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
					if v93 {
						v215 = v182.wrapping_add(1u32);
						if v93 {
							if ((v215 < 16u32)) {
								v182 = v215;
								continue 'l43;
							} else {
								break 'b48;
							}
						} else {
							break 'b48;
						}
					} else {
						break 'b48;
					}
				}
				(((a0.wrapping_add(636u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((a0.wrapping_add(640u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((a0.wrapping_add(644u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((a0.wrapping_add(1032u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((a0.wrapping_add(1036u64) as u64)) as *mut u32).write_unaligned(0u32);
				v211 = a0.wrapping_add(320u64);
				(((v211 as u64)) as *mut u64).write_unaligned(v172.wrapping_sub(320u64));
				return ;
			}
		}
	}
}

/// `wave_map_write_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9041139d47976908(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v7: R<1>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v63: u64;
	let mut v65: u64;
	let mut v78: u32;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v119: R<1>;
	let mut v124: u64;
	let mut v125: u32;
	let mut v130: R<1>;
	let mut v135: u64;
	let mut v136: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(13312);
	if62cd387a848791b(cx, fp.wrapping_add(20480), v7);
	v51 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
				v65 = i5cbde5dde234a015(cx, fp.wrapping_add(27136), v57, v63);
				if ((v65 != 0u64)) {
					(((v65.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v78 = 0u32;
					'l13: loop {
						'b18: {
							v84 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v117 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v113 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v115 = bsl_r(v57, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v119 = bsl_r(v57, ceq_r(v117, R([vdupq_n_u32(0); 1])), splat(if v92 { u32::MAX } else { 0 }));
								v106 = v119;
								break 'b18;
							} else {
								v106 = splat(if v92 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v107 = v106;
							v108 = and_r(v57, v107);
							v109 = any(&v108);
							if v109 {
								v124 = v85.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v125 = (((v124 as u64)) as *const u32).read_unaligned();
								(((v124 as u64)) as *mut u32).write_unaligned(v125.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v130 = bic_r(v57, v107);
							if v109 {
								v135 = a1.wrapping_add((((v78.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v136 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v136 as u64) as *mut u8, 176);
								v139 = (((v135.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v140 = icf4e1a1928d3c175(cx, fp.wrapping_add(28672), v108, v136, v139);
								v142 = (((v140.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = v142;
								break 'b25;
							} else {
								v145 = v42;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v130, splat(0u32 as u32), splat(v145 as u32)))[first(&v57) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v57, v85, v147);
						if v58 {
							v150 = v78.wrapping_add(1u32);
							if v58 {
								if ((v150 < v45)) {
									v78 = v150;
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v57);
		return ;
	} else {
		return ;
	}
}

/// `po_joins`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9055c761deb3f5af(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v7: u64;
	let mut v8: R<2>;
	let mut v10: u32;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: u32;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: u32;
	let mut v33: R<1>;
	let mut v36: R<1>;
	'b3: {
		v3 = k;
		v7 = (((a1 as u64)) as *const u64).read_unaligned();
		v8 = iec525270b45a9852(cx, fp.wrapping_add(12288), v3, a0, a1, a2);
		v10 = (((v7.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
		v12 = ne64(v8, splat64(((v10 as i64)) as u64));
		v13 = v12;
		v14 = and_r(v3, v13);
		v15 = any(&v14);
		if v15 {
			v18 = (((v7.wrapping_add(420u64) as u64)) as *const u32).read_unaligned();
			v21 = bsl_r(v14, ne64(v8, splat64(((v18 as i64)) as u64)), v12);
			v24 = v21;
			break 'b3;
		} else {
			v24 = v12;
			break 'b3;
		}
	}
	'b6: {
		v25 = v24;
		v26 = and_r(v3, v25);
		v27 = any(&v26);
		if v27 {
			v30 = (((v7.wrapping_add(428u64) as u64)) as *const u32).read_unaligned();
			v33 = bsl_r(v26, ne64(v8, splat64(((v30 as i64)) as u64)), v24);
			v36 = v33;
			break 'b6;
		} else {
			v36 = v24;
			break 'b6;
		}
	}
	return v36;
}


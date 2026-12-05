//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `blob_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4650a45ee6175960(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v10: R<1>;
	let mut v17: bool;
	let mut v18: R<2>;
	let mut v20: i64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v59: R<1>;
	let mut v60: u32;
	let mut v61: R<1>;
	let mut v48: R<1>;
	let mut v62: bool;
	let mut v73: bool;
	let mut v64: R<1>;
	let mut v76: R<1>;
	let mut v79: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v111: u64;
	let mut v112: R<1>;
	let mut v115: R<2>;
	let mut v118: u64;
	let mut v119: R<1>;
	let mut v122: R<2>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v93: i64;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v100: u32;
	let mut v134: R<1>;
	v4 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v17 = false;
	v18 = fla((cx.fp as u64).wrapping_add(6400), 352);
	v20 = (((a2.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
	v21 = fla((cx.fp as u64).wrapping_add(36608), 352);
	v22 = fla((cx.fp as u64).wrapping_add(47872), 352);
	i9148c3092aca6e5b(Cx { fp: cx.fp.wrapping_add(70656), ..cx }, v4, a0, a1);
	v24 = fla((cx.fp as u64).wrapping_add(88064), 352);
	cpyb((cx.fp as u64).wrapping_add(47872), (cx.fp as u64).wrapping_add(88064), &v4, 352);
	cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(47872), &v4, 352);
	v27 = fla((cx.fp as u64).wrapping_add(36908), 352);
	{ let i = words1(iota(0)); stj_u32(v4, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(36908)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v29 = fla((cx.fp as u64).wrapping_add(36888), 352);
	{ let i = words1(iota(0)); stj_u64(v4, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(36888)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v31 = fla((cx.fp as u64).wrapping_add(36872), 352);
	{ let i = words1(iota(0)); stj_u64(v4, splat64(v20 as u64), |j| (((cx.fp as u64).wrapping_add(36872)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v33 = fla((cx.fp as u64).wrapping_add(59392), 352);
	cpyb((cx.fp as u64).wrapping_add(59392), (cx.fp as u64).wrapping_add(36608), &v4, 352);
	v35 = fla((cx.fp as u64).wrapping_add(17664), 352);
	cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(59392), &v4, 352);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(17664), &v4, 352);
	v38 = i9c15f99c55d1b892(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, v18);
	(v40, v41, v42, v43) = (v4, v38, v10, splat(if v17 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v44 = any(&v40);
			if v44 {
				v52 = cne_r(v41, splat(4294967295u32 as u32));
				v53 = and_r(v40, v52);
				v54 = any(&v53);
				if v54 {
					(v59, v60, v61) = (v53, 1u32, splat(if true { u32::MAX } else { 0 }));
					'l7: loop {
						'b12: {
							v62 = any(&v59);
							if v62 {
								'b13: {
									v73 = (v60 < 4u32);
									if v73 {
										v76 = bsl_r(v59, v61, splat(if v73 { u32::MAX } else { 0 }));
										v79 = v76;
										break 'b13;
									} else {
										v79 = splat(if v73 { u32::MAX } else { 0 });
										break 'b13;
									}
								}
								v80 = v79;
								v81 = and_r(v59, v80);
								v82 = any(&v81);
								if v82 {
									v84 = i14b85b64b2729c18(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v81, a0, a1, v41);
									v85 = fla((cx.fp as u64).wrapping_add(36608), 80);
									ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v81, a0, v84);
									v87 = fla((cx.fp as u64).wrapping_add(48640), 80);
									cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v81, 80);
									v89 = i26e9ce21d8745fce(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v81, v85, v41, splat(v60 as u32));
									v93 = (((a2.wrapping_add((((v60 as u64)).wrapping_mul(8u64))) as u64)) as *const i64).read_unaligned();
									v95 = bsl_r(v81, eq64(v89, splat64(v93 as u64)), v61);
									v96 = bic_r(v81, v42);
									v97 = any(&v96);
									if v97 {
										v100 = v60.wrapping_add(1u32);
										(v59, v60, v61) = (v96, v100, v95);
										continue 'l7;
									} else {
										v64 = v95;
										break 'b12;
									}
								} else {
									v64 = v61;
									break 'b12;
								}
							} else {
								v64 = v61;
								break 'b12;
							}
						}
						'b18: {
							v65 = bic_r(v53, v42);
							v67 = ceq_r(v64, R([vdupq_n_u32(0); 1]));
							v68 = and_r(v65, v67);
							v69 = bic_r(v65, v68);
							v70 = bic_r(v69, v42);
							v71 = any(&v70);
							if v71 {
								v103 = i14b85b64b2729c18(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v70, a0, a1, v41);
								v104 = fla((cx.fp as u64).wrapping_add(36608), 80);
								ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v70, a0, v103);
								v106 = fla((cx.fp as u64).wrapping_add(48640), 80);
								cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v70, 80);
								v108 = i26e9ce21d8745fce(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v70, v104, v41, splat(4u32 as u32));
								(((a3 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(v108)))[last(&v70)] as u32));
								v111 = a3.wrapping_add(4u64);
								v112 = i14b85b64b2729c18(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v70, a0, a1, v41);
								ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v70, a0, v112);
								cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v70, 80);
								v115 = i26e9ce21d8745fce(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v70, v104, v41, splat(5u32 as u32));
								(((v111 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(v115)))[last(&v70)] as u32));
								v118 = a3.wrapping_add(8u64);
								v119 = i14b85b64b2729c18(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v70, a0, a1, v41);
								ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v70, a0, v119);
								cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v70, 80);
								v122 = i26e9ce21d8745fce(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v70, v104, v41, splat(6u32 as u32));
								(((v118 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(v122)))[last(&v70)] as u32));
								v125 = bsl_r(v70, splat(if true { u32::MAX } else { 0 }), v43);
								v126 = orr_r(v42, v70);
								(v129, v130) = (v126, v125);
								break 'b18;
							} else {
								(v129, v130) = (v42, v43);
								break 'b18;
							}
						}
						v131 = bic_r(v53, v129);
						v132 = any(&v131);
						if v132 {
							v134 = i9c15f99c55d1b892(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v131, v18);
							(v40, v41, v42, v43) = (v131, v134, v129, v130);
							continue 'l1;
						} else {
							(v46, v47) = (v129, v130);
							break 'b6;
						}
					}
				} else {
					(v46, v47) = (v42, v43);
					break 'b6;
				}
			} else {
				(v46, v47) = (v42, v43);
				break 'b6;
			}
		}
		v48 = bic_r(v4, v46);
		return bsl_r(v48, splat(if false { u32::MAX } else { 0 }), v47);
	}
}

/// `enc_dict_limit`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i466b70883b9bd74a(cx: Cx, k: R<1>, a0: u64) -> u64 {
	let mut v4: R<1>;
	let mut v13: bool;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u64;
	let mut v24: u64;
	let mut v22: bool;
	let mut v38: u32;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v33: u64;
	let mut v43: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v44: bool;
	let mut v57: u64;
	let mut v62: u32;
	let mut v69: u32;
	'b3: {
		v4 = k;
		v13 = ((((a0.wrapping_add(88u64) as u64)) as *const u8).read_unaligned() != 0);
		v15 = (((a0.wrapping_add(160u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		if v13 {
			v24 = 0u64;
			break 'b3;
		} else {
			'b6: {
				v22 = (v15 < 32u32);
				if v22 {
					v38 = v15;
					break 'b6;
				} else {
					v38 = 32u32;
					break 'b6;
				}
			}
			if ((1u32 < v38)) {
				(v26, v27) = (1u32, 0u64);
				'l9: loop {
					'b12: {
						v28 = (v17 as u64);
						v29 = (v26 as u64);
						v33 = v28.wrapping_mul(v29).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
						if ((v33 >= v19)) {
							v43 = v27;
							break 'b12;
						} else {
							'b17: {
								v49 = v19.wrapping_sub(v33).wrapping_sub(1u64).wrapping_mul(64u64);
								v51 = v49.checked_div(((v15 as u64))).unwrap_or(0);
								v52 = 1u64.wrapping_shl(v29 as u32);
								if ((v52 < v51)) {
									v57 = v52;
									break 'b17;
								} else {
									v57 = v51;
									break 'b17;
								}
							}
							if ((v57 > v27)) {
								v43 = v57;
								break 'b12;
							} else {
								v43 = v27;
								break 'b12;
							}
						}
					}
					v44 = any(&v4);
					if v44 {
						v62 = v26.wrapping_add(1u32);
						if v44 {
							'b24: {
								if v22 {
									v69 = v15;
									break 'b24;
								} else {
									v69 = 32u32;
									break 'b24;
								}
							}
							if ((v62 < v69)) {
								(v26, v27) = (v62, v43);
								continue 'l9;
							} else {
								v24 = v43;
								break 'b3;
							}
						} else {
							v24 = v43;
							break 'b3;
						}
					} else {
						v24 = v43;
						break 'b3;
					}
				}
			} else {
				v24 = 0u64;
				break 'b3;
			}
		}
	}
	return v24;
}

/// `wv_xval`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4675405ae7348f4a(cx: Cx, k: R<1>, a0: u64, a1: u32) -> i64 {
	let mut v1: R<1>;
	let mut v10: u64;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: i64;
	let mut v36: i64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v30: u32;
	let mut v34: i64;
	'b3: {
		v1 = k;
		v10 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v13 = (((v10.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 2u32)) {
			v19 = (((v10.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v20 = i9c60a03cb38e84e3(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, a0, v19);
			v36 = v20;
			break 'b3;
		} else {
			v25 = (((v10.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v26 = (v25 as u64);
			v30 = (((v10.wrapping_add(((a1.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
			v34 = (((v26 | (((v30 as u64)).wrapping_shl(32u64 as u32)))) as i64);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `intern_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i468ed1b0a52f0925(cx: Cx) {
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
	id4b4812b5052f427(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `enc_region`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4692f053c9659bd6(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32, a6: u32, a7: u32) {
	let mut v0: R<1>;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v38: u64;
	let mut v41: u64;
	let mut v42: u32;
	let mut v66: u32;
	v0 = k;
	v20 = (((a0 as u64)) as *const u64).read_unaligned();
	v22 = (((a0.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
	v24 = v20.wrapping_add(((v22 as u64)));
	v25 = (((v24 as u64)) as *const u32).read_unaligned();
	v26 = v22.wrapping_add(64u32);
	v28 = v26.wrapping_add(v25.wrapping_mul(32u32));
	(((v20.wrapping_add(((v28 as u64))) as u64)) as *mut u32).write_unaligned(a1);
	(((v20.wrapping_add(((v28.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(a2);
	v38 = v20.wrapping_add(((v28.wrapping_add(8u32) as u64)));
	v41 = v20.wrapping_add(((v22.wrapping_add(4u32) as u64)));
	v42 = (((v41 as u64)) as *const u32).read_unaligned();
	(((v38 as u64)) as *mut u32).write_unaligned(v42);
	(((v20.wrapping_add(((v28.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	(((v20.wrapping_add(((v28.wrapping_add(16u32) as u64))) as u64)) as *mut u32).write_unaligned(a4);
	(((v20.wrapping_add(((v28.wrapping_add(20u32) as u64))) as u64)) as *mut u32).write_unaligned(a5);
	(((v20.wrapping_add(((v28.wrapping_add(24u32) as u64))) as u64)) as *mut u32).write_unaligned(a6);
	(((v20.wrapping_add(((v28.wrapping_add(28u32) as u64))) as u64)) as *mut u32).write_unaligned(a7);
	(((v24 as u64)) as *mut u32).write_unaligned(v25.wrapping_add(1u32));
	v66 = (((v41 as u64)) as *const u32).read_unaligned();
	(((v41 as u64)) as *mut u32).write_unaligned(v66.wrapping_add(a2));
	return ;
}

/// `delta_instance`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i46b0026be3ff77b2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v4: R<1>;
	let mut v15: u32;
	let mut v16: u32;
	let mut v23: u64;
	let mut v28: u64;
	let mut v32: u32;
	let mut v40: u32;
	let mut v37: u32;
	let mut v42: u32;
	let mut v43: u32;
	let mut v44: bool;
	let mut v52: u32;
	'b3: {
		v4 = k;
		v15 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a1 as u64)) as *const u32).read_unaligned();
		v23 = a0.wrapping_add((((v15.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
		v28 = v23.wrapping_add((((v16.wrapping_mul(36u32) as u64)).wrapping_mul(4u64))).wrapping_add(12u64);
		v32 = (((v28.wrapping_add((((v15 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((a2 >= v32)) {
			v40 = 4294967295u32;
			break 'b3;
		} else {
			v37 = (((v28.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			if ((v37 <= a2)) {
				v42 = 0u32;
				'l6: loop {
					v43 = v42.wrapping_add(1u32);
					v44 = any(&v4);
					if v44 {
						v52 = (((v28.wrapping_add((((v43.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						if ((v52 <= a2)) {
							v42 = v43;
							continue 'l6;
						} else {
							v40 = v43;
							break 'b3;
						}
					} else {
						v40 = v43;
						break 'b3;
					}
				}
			} else {
				v40 = 0u32;
				break 'b3;
			}
		}
	}
	return v40;
}

/// `delta_key_col`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i46eb5d9c93178902(cx: Cx, k: R<1>, a0: u64, a1: u32) -> bool {
	let mut v9: R<1>;
	let mut v13: R<1>;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v29: bool;
	let mut v25: u8;
	let mut v33: u32;
	let mut v34: bool;
	let mut v54: bool;
	let mut v36: u32;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v39: u64;
	let mut v42: u64;
	let mut v44: u32;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v59: u8;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v64: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v72: u32;
	let mut v75: bool;
	let mut v79: bool;
	let mut v82: bool;
	'b3: {
		v9 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v17 = false;
		v18 = a0.wrapping_add(344u64);
		v20 = (((v18.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		if ((a1 >= v20)) {
			v29 = false;
			break 'b3;
		} else {
			v25 = (((v18.wrapping_add(48u64) as u64)) as *const u8).read_unaligned();
			if ((((v25 as u32)) == a1)) {
				v29 = true;
				break 'b3;
			} else {
				'b8: {
					v33 = (((v18.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v34 = (0u32 < v33);
					if v34 {
						v54 = true;
						break 'b8;
					} else {
						v54 = v34;
						break 'b8;
					}
				}
				'b12: {
					if v54 {
						(v36, v37, v38) = (0u32, v13, v17);
						'l11: loop {
							'b17: {
								v39 = v18.wrapping_add(64u64);
								v42 = v39.wrapping_add(((v36.wrapping_mul(16u32) as u64)));
								v44 = (((v42.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								if ((v44 > 0u32)) {
									v59 = (((v42.wrapping_add(8u64) as u64)) as *const u8).read_unaligned();
									if ((((v59 as u32)) == a1)) {
										v64 = orr_r(v37, v9);
										(v67, v68) = (v64, true);
										break 'b17;
									} else {
										(v67, v68) = (v37, v38);
										break 'b17;
									}
								} else {
									(v67, v68) = (v37, v38);
									break 'b17;
								}
							}
							v69 = bic_r(v9, v67);
							v70 = any(&v69);
							if v70 {
								v72 = v36.wrapping_add(1u32);
								if v70 {
									'b24: {
										v75 = (v72 < v33);
										if v75 {
											v79 = if any(&v69) { ((v72 < 4u32)) } else { v75 };
											v82 = v79;
											break 'b24;
										} else {
											v82 = v75;
											break 'b24;
										}
									}
									if v82 {
										(v36, v37, v38) = (v72, v67, v68);
										continue 'l11;
									} else {
										(v47, v48) = (v67, v68);
										break 'b12;
									}
								} else {
									(v47, v48) = (v67, v68);
									break 'b12;
								}
							} else {
								(v47, v48) = (v67, v68);
								break 'b12;
							}
						}
					} else {
						(v47, v48) = (v13, v17);
						break 'b12;
					}
				}
				v49 = bic_r(v9, v47);
				v50 = if any(&v49) { false } else { v48 };
				v29 = v50;
				break 'b3;
			}
		}
	}
	return v29;
}

/// `ch_arg`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i46ee84e3b4019d62(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: R<1>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v43: R<1>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v41: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v74: R<1>;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v87: R<1>;
	let mut v90: R<2>;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v101: R<1>;
	let mut v104: R<2>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v115: R<1>;
	'b3: {
		v1 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v15 = 0u32;
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v17 == 4294967295u32)) {
			v43 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v21 = fla((cx.fp as u64).wrapping_add(7936), 352);
			v22 = fla((cx.fp as u64).wrapping_add(38144), 352);
			v23 = fla((cx.fp as u64).wrapping_add(49408), 352);
			i9148c3092aca6e5b(Cx { fp: cx.fp.wrapping_add(72192), ..cx }, v1, a0, splat(v17 as u32));
			v25 = fla((cx.fp as u64).wrapping_add(89600), 352);
			cpyb((cx.fp as u64).wrapping_add(49408), (cx.fp as u64).wrapping_add(89600), &v1, 352);
			cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(49408), &v1, 352);
			v28 = fla((cx.fp as u64).wrapping_add(38444), 352);
			{ let i = words1(iota(0)); stj_u32(v1, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(38444)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
			v30 = fla((cx.fp as u64).wrapping_add(38424), 352);
			{ let i = words1(iota(0)); stj_u64(v1, splat64(16u64 as u64), |j| (((cx.fp as u64).wrapping_add(38424)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
			v32 = fla((cx.fp as u64).wrapping_add(38408), 352);
			{ let i = words1(iota(0)); stj_u64(v1, a1, |j| (((cx.fp as u64).wrapping_add(38408)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
			v34 = fla((cx.fp as u64).wrapping_add(38416), 352);
			{ let i = words1(iota(0)); stj_u64(v1, a2, |j| (((cx.fp as u64).wrapping_add(38416)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
			v36 = fla((cx.fp as u64).wrapping_add(60928), 352);
			cpyb((cx.fp as u64).wrapping_add(60928), (cx.fp as u64).wrapping_add(38144), &v1, 352);
			v38 = fla((cx.fp as u64).wrapping_add(19200), 352);
			cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(60928), &v1, 352);
			cpyb((cx.fp as u64).wrapping_add(7936), (cx.fp as u64).wrapping_add(19200), &v1, 352);
			v41 = i9c15f99c55d1b892(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v1, v21);
			(v45, v46, v47, v48) = (v1, v41, splat(v15 as u32), v10);
			'l4: loop {
				'b9: {
					v49 = any(&v45);
					if v49 {
						v57 = cne_r(v46, splat(4294967295u32 as u32));
						v58 = and_r(v45, v57);
						v59 = any(&v58);
						if v59 {
							'b12: {
								v62 = i810342b2d365a4d8(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v58, a0, v17, v46);
								v63 = fla((cx.fp as u64).wrapping_add(37632), 80);
								ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v58, a0, v62);
								v65 = fla((cx.fp as u64).wrapping_add(49664), 80);
								cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v58, 80);
								v67 = i26e9ce21d8745fce(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v58, v63, v46, splat(2u32 as u32));
								v68 = eq64(v67, a3);
								v69 = v68;
								v70 = and_r(v58, v69);
								v71 = any(&v70);
								if v71 {
									v74 = i810342b2d365a4d8(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v70, a0, v17, v46);
									ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v70, a0, v74);
									cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v70, 80);
									v77 = i26e9ce21d8745fce(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v70, v63, v46, splat(3u32 as u32));
									v79 = bsl_r(v70, eq64(v77, a4), v68);
									v82 = v79;
									break 'b12;
								} else {
									v82 = v68;
									break 'b12;
								}
							}
							'b15: {
								v83 = v82;
								v84 = and_r(v58, v83);
								v85 = any(&v84);
								if v85 {
									v87 = i810342b2d365a4d8(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v84, a0, v17, v46);
									ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v84, a0, v87);
									cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v84, 80);
									v90 = i26e9ce21d8745fce(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v84, v63, v46, splat(4u32 as u32));
									v93 = bsl_r(v84, eq64(v90, cat_w(a5, R([vdupq_n_u32(0); 1]))), v82);
									v96 = v93;
									break 'b15;
								} else {
									v96 = v82;
									break 'b15;
								}
							}
							'b18: {
								v97 = v96;
								v98 = and_r(v58, v97);
								v99 = any(&v98);
								if v99 {
									v101 = i810342b2d365a4d8(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v98, a0, v17, v46);
									ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v98, a0, v101);
									cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v98, 80);
									v104 = i26e9ce21d8745fce(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v98, v63, v46, splat(5u32 as u32));
									v106 = bsl_r(v98, (lo::<1, 2>(v104)), v47);
									v107 = orr_r(v48, v98);
									(v110, v111) = (v107, v106);
									break 'b18;
								} else {
									(v110, v111) = (v48, v47);
									break 'b18;
								}
							}
							v112 = bic_r(v58, v110);
							v113 = any(&v112);
							if v113 {
								v115 = i9c15f99c55d1b892(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v112, v21);
								(v45, v46, v47, v48) = (v112, v115, v111, v110);
								continue 'l4;
							} else {
								(v51, v52) = (v110, v111);
								break 'b9;
							}
						} else {
							(v51, v52) = (v48, v47);
							break 'b9;
						}
					} else {
						(v51, v52) = (v48, v47);
						break 'b9;
					}
				}
				v53 = bic_r(v1, v51);
				v54 = bsl_r(v53, splat(4294967295u32 as u32), v52);
				v43 = v54;
				break 'b3;
			}
		}
	}
	return v43;
}

/// `wv_given`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i46eebaf56e625dd5(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v53: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v96: R<2>;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v126: R<1>;
	let mut v130: R<1>;
	let mut v131: u32;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v141: R<2>;
	let mut v145: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v155: R<1>;
	let mut v156: R<2>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v173: R<1>;
	let mut v176: R<2>;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v189: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v213: R<1>;
	let mut v219: R<1>;
	let mut v222: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v228: u32;
	'b3: {
		v4 = k;
		v26 = add64(a0, splat64(184u64 as u64));
		v27 = lda_u64(v26, v4);
		v28 = add64(a0, splat64(176u64 as u64));
		v29 = lda_u64(v28, v4);
		v33 = lda_u32(add64(v29, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v4);
		v34 = i66332c11ea42863d(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v4, v27, v33);
		v35 = ceq_r(v34, splat(4294967295u32 as u32));
		v36 = v35;
		v37 = bic_r(v4, v36);
		v38 = any(&v37);
		if v38 {
			v40 = add64(a0, splat64(192u64 as u64));
			v41 = lda_u64(v40, v37);
			v42 = lda_u64(v40, v37);
			v44 = lda_u32(add64(a0, splat64(200u64 as u64)), v37);
			v46 = lda_u32(add64(v42, splat64(324u64 as u64)), v37);
			v53 = lda_u32(add64(v41, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v46, v44), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v37);
			v60 = lda_u32(add64(a1, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v53), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v37);
			v62 = bsl_r(v37, cne_r(v60, v34), v35);
			v65 = v62;
			break 'b3;
		} else {
			v65 = v35;
			break 'b3;
		}
	}
	'b6: {
		v66 = v65;
		v67 = bic_r(v4, v66);
		v68 = any(&v67);
		if v68 {
			v70 = add64(a0, splat64(208u64 as u64));
			v71 = add64(a0, splat64(192u64 as u64));
			v72 = lda_u64(v71, v67);
			v73 = lda_u64(v71, v67);
			v75 = lda_u32(add64(a0, splat64(200u64 as u64)), v67);
			v77 = lda_u32(add64(v73, splat64(324u64 as u64)), v67);
			v84 = lda_u32(add64(v72, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v77, v75), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v67);
			v85 = idcda14a696a632c8(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v67, v70, v84);
			v87 = bsl_r(v67, ceq_r(v85, R([vdupq_n_u32(0); 1])), v65);
			v90 = v87;
			break 'b6;
		} else {
			v90 = v65;
			break 'b6;
		}
	}
	'b11: {
		v91 = v90;
		v92 = and_r(v4, v91);
		v93 = bic_r(v4, v92);
		v94 = any(&v93);
		if v94 {
			v96 = lda_u64(v26, v93);
			v103 = lda_u32(add64(v96, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v34), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v93);
			v104 = add64(a0, splat64(192u64 as u64));
			v105 = lda_u64(v104, v93);
			v106 = lda_u64(v104, v93);
			v108 = lda_u32(add64(a0, splat64(200u64 as u64)), v93);
			v110 = lda_u32(add64(v106, splat64(324u64 as u64)), v93);
			v117 = lda_u32(add64(v105, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v110, v108), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v93);
			v119 = ceq_r(v103, splat(4294967295u32 as u32));
			v120 = and_r(v93, v119);
			v121 = orr_r(v92, v120);
			v122 = bic_r(v93, v121);
			v123 = any(&v122);
			if v123 {
				(v130, v131, v132, v133) = (v122, 0u32, splat(if false { u32::MAX } else { 0 }), v121);
				'l12: loop {
					'b17: {
						v134 = any(&v130);
						if v134 {
							v141 = lda_u64(v28, v130);
							v145 = lda_u32(add64(v141, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v130);
							v147 = clt_r(splat(v131 as u32), v145);
							v148 = and_r(v130, v147);
							v149 = any(&v148);
							if v149 {
								'b20: {
									v155 = add_r(a2, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v131))) as u32));
									v156 = lda_u64(v28, v148);
									v159 = lda_u32(add64(v156, cat_w(v155, R([vdupq_n_u32(0); 1]))), v148);
									v160 = ceq_r(v159, splat(3u32 as u32));
									v161 = v160;
									v162 = and_r(v148, v161);
									v163 = any(&v162);
									if v163 {
										v166 = lda_u64(v26, v162);
										v167 = id89d7126b4c3199b(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v162, a0, v166, v34, v103, v117, splat(v131 as u32));
										v168 = lda_u64(v26, v162);
										v169 = lda_u64(v28, v162);
										v173 = lda_u32(add64(v169, cat_w(add_r(v155, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v162);
										v176 = id89d7126b4c3199b(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v162, a0, v168, v34, v103, v117, and_r(R(core::array::from_fn(|r| vshlq_u32(v173.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
										v178 = bsl_r(v162, ne64(v167, v176), v160);
										v181 = v178;
										break 'b20;
									} else {
										v181 = v160;
										break 'b20;
									}
								}
								'b25: {
									v182 = v181;
									v183 = and_r(v148, v182);
									v184 = bsl_r(v183, splat(if false { u32::MAX } else { 0 }), v132);
									v185 = orr_r(v133, v183);
									v186 = bic_r(v148, v185);
									v187 = any(&v186);
									if v187 {
										'b26: {
											v189 = ceq_r(v159, splat(4u32 as u32));
											v191 = orr_r(v189, ceq_r(v159, splat(5u32 as u32)));
											v192 = v191;
											v193 = and_r(v186, v192);
											v194 = any(&v193);
											if v194 {
												v202 = lda_u64(v26, v193);
												v203 = id89d7126b4c3199b(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v193, a0, v202, v34, v103, v117, splat(v131 as u32));
												v204 = lda_u64(v28, v193);
												v208 = lda_u32(add64(v204, cat_w(add_r(v155, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v193);
												v209 = cat_w(v208, R([vdupq_n_u32(0); 1]));
												v213 = lda_u32(add64(v204, cat_w(add_r(v155, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v193);
												v219 = bsl_r(v193, ne64(v203, orr_r(v209, shl64(cat_w(v213, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64))), v191);
												v222 = v219;
												break 'b26;
											} else {
												v222 = v191;
												break 'b26;
											}
										}
										v223 = v222;
										v224 = and_r(v186, v223);
										v225 = bsl_r(v224, splat(if false { u32::MAX } else { 0 }), v184);
										v226 = orr_r(v185, v224);
										(v197, v198) = (v226, v225);
										break 'b25;
									} else {
										(v197, v198) = (v185, v184);
										break 'b25;
									}
								}
								v199 = bic_r(v148, v197);
								v200 = any(&v199);
								if v200 {
									v228 = v131.wrapping_add(1u32);
									(v130, v131, v132, v133) = (v199, v228, v198, v197);
									continue 'l12;
								} else {
									(v136, v137) = (v197, v198);
									break 'b17;
								}
							} else {
								(v136, v137) = (v133, v132);
								break 'b17;
							}
						} else {
							(v136, v137) = (v133, v132);
							break 'b17;
						}
					}
					v138 = bic_r(v122, v136);
					v139 = bsl_r(v138, splat(if true { u32::MAX } else { 0 }), v137);
					v126 = v139;
					break 'b11;
				}
			} else {
				v126 = splat(if false { u32::MAX } else { 0 });
				break 'b11;
			}
		} else {
			v126 = splat(if false { u32::MAX } else { 0 });
			break 'b11;
		}
	}
	return v126;
}

/// `enc_stats`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i47204220138bddcb(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v0: R<1>;
	let mut v14: u64;
	let mut v17: i64;
	let mut v19: u64;
	let mut v23: i64;
	let mut v25: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v35: i64;
	let mut v37: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v47: i64;
	let mut v49: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: u32;
	let mut v61: u64;
	let mut v65: u32;
	let mut v67: u64;
	let mut v71: i64;
	let mut v73: u64;
	let mut v77: i64;
	let mut v79: u64;
	let mut v83: i64;
	let mut v85: u64;
	v0 = k;
	v14 = (cx.fp as u64).wrapping_add(512);
	v17 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const i64).read_unaligned();
	(((v14 as u64)) as *mut i64).write_unaligned(v17);
	v19 = (cx.fp as u64).wrapping_add(520);
	v23 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const i64).read_unaligned();
	(((v19 as u64)) as *mut i64).write_unaligned(v23);
	v25 = (cx.fp as u64).wrapping_add(552);
	v29 = (((a0.wrapping_add(((a1.wrapping_add(16u32) as u64))) as u64)) as *const u64).read_unaligned();
	(((v25 as u64)) as *mut u64).write_unaligned(v29);
	v31 = (cx.fp as u64).wrapping_add(560);
	v35 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const i64).read_unaligned();
	(((v31 as u64)) as *mut i64).write_unaligned(v35);
	v37 = (cx.fp as u64).wrapping_add(568);
	v41 = (((a0.wrapping_add(((a1.wrapping_add(32u32) as u64))) as u64)) as *const u64).read_unaligned();
	(((v37 as u64)) as *mut u64).write_unaligned(v41);
	v43 = (cx.fp as u64).wrapping_add(576);
	v47 = (((a0.wrapping_add(((a1.wrapping_add(40u32) as u64))) as u64)) as *const i64).read_unaligned();
	(((v43 as u64)) as *mut i64).write_unaligned(v47);
	v49 = (cx.fp as u64).wrapping_add(584);
	v53 = (((a0.wrapping_add(((a1.wrapping_add(48u32) as u64))) as u64)) as *const u64).read_unaligned();
	(((v49 as u64)) as *mut u64).write_unaligned(v53);
	v55 = (cx.fp as u64).wrapping_add(592);
	v59 = (((a0.wrapping_add(((a1.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
	(((v55 as u64)) as *mut u32).write_unaligned(v59);
	v61 = (cx.fp as u64).wrapping_add(596);
	v65 = (((a0.wrapping_add(((a1.wrapping_add(60u32) as u64))) as u64)) as *const u32).read_unaligned();
	(((v61 as u64)) as *mut u32).write_unaligned(v65);
	v67 = (cx.fp as u64).wrapping_add(528);
	v71 = (((a0.wrapping_add(((a1.wrapping_add(64u32) as u64))) as u64)) as *const i64).read_unaligned();
	(((v67 as u64)) as *mut i64).write_unaligned(v71);
	v73 = (cx.fp as u64).wrapping_add(536);
	v77 = (((a0.wrapping_add(((a1.wrapping_add(72u32) as u64))) as u64)) as *const i64).read_unaligned();
	(((v73 as u64)) as *mut i64).write_unaligned(v77);
	v79 = (cx.fp as u64).wrapping_add(544);
	v83 = (((a0.wrapping_add(((a1.wrapping_add(80u32) as u64))) as u64)) as *const i64).read_unaligned();
	(((v79 as u64)) as *mut i64).write_unaligned(v83);
	v85 = (cx.fp as u64).wrapping_add(3584);
	core::ptr::copy((v14 as u64) as *const u8, (v85 as u64) as *mut u8, 88);
	return ;
}

/// `blk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i474306e41b4ef5f3(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u64 {
	let mut v21: R<1>;
	let mut v47: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v71: u64;
	let mut v73: u64;
	let mut v75: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v81: u64;
	let mut v83: u64;
	let mut v85: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: u32;
	let mut v96: u32;
	let mut v100: u32;
	let mut v102: u64;
	let mut v107: u64;
	let mut v104: u32;
	let mut v113: u64;
	let mut v114: u32;
	let mut v118: u32;
	let mut v120: u64;
	let mut v122: u32;
	let mut v126: u64;
	let mut v127: u32;
	let mut v131: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v144: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v152: u64;
	let mut v153: u32;
	let mut v157: u32;
	let mut v159: u64;
	let mut v161: u32;
	let mut v165: u64;
	let mut v166: u32;
	let mut v170: u32;
	let mut v172: u64;
	let mut v174: u32;
	let mut v178: u64;
	let mut v179: u32;
	let mut v183: u32;
	let mut v185: u64;
	let mut v187: u32;
	let mut v191: u64;
	let mut v192: u32;
	let mut v196: u32;
	let mut v198: u64;
	let mut v200: u32;
	let mut v204: u64;
	let mut v205: u32;
	let mut v209: u32;
	let mut v211: u64;
	let mut v213: u32;
	let mut v217: u64;
	let mut v218: u32;
	let mut v222: u32;
	let mut v224: u64;
	let mut v226: u32;
	let mut v230: u64;
	let mut v231: u32;
	let mut v235: u32;
	let mut v237: u64;
	let mut v239: u32;
	let mut v243: u64;
	let mut v244: u32;
	let mut v248: u32;
	let mut v250: u64;
	let mut v252: u32;
	let mut v256: u64;
	let mut v257: u32;
	let mut v261: u32;
	let mut v263: u64;
	let mut v265: u32;
	let mut v269: u64;
	let mut v270: u32;
	let mut v274: u32;
	let mut v276: u64;
	let mut v278: u32;
	let mut v282: u64;
	let mut v283: u32;
	let mut v287: u32;
	let mut v289: u64;
	let mut v291: u32;
	let mut v295: u64;
	let mut v296: u32;
	let mut v300: u32;
	let mut v302: u64;
	let mut v304: u32;
	let mut v308: u64;
	let mut v309: u32;
	let mut v313: u32;
	let mut v315: u64;
	let mut v317: u32;
	let mut v321: u64;
	let mut v322: u32;
	let mut v326: u32;
	let mut v328: u64;
	let mut v330: u32;
	let mut v334: u64;
	let mut v335: u32;
	let mut v339: u32;
	let mut v341: u64;
	let mut v343: u32;
	let mut v348: u32;
	let mut v352: u32;
	let mut v354: u64;
	'b3: {
		v21 = k;
		v47 = (((a0 as u64)) as *const u64).read_unaligned();
		v49 = (((a0.wrapping_add(168u64) as u64)) as *const u64).read_unaligned();
		v51 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v53 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v55 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v57 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v59 = (((a0.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v61 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v63 = (((a0.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v65 = (((a0.wrapping_add(64u64) as u64)) as *const u64).read_unaligned();
		v67 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v69 = (((a0.wrapping_add(80u64) as u64)) as *const u64).read_unaligned();
		v71 = (((a0.wrapping_add(88u64) as u64)) as *const u64).read_unaligned();
		v73 = (((a0.wrapping_add(96u64) as u64)) as *const u64).read_unaligned();
		v75 = (((a0.wrapping_add(104u64) as u64)) as *const u64).read_unaligned();
		v77 = (((a0.wrapping_add(112u64) as u64)) as *const u64).read_unaligned();
		v79 = (((a0.wrapping_add(120u64) as u64)) as *const u64).read_unaligned();
		v81 = (((a0.wrapping_add(128u64) as u64)) as *const u64).read_unaligned();
		v83 = (((a0.wrapping_add(136u64) as u64)) as *const u64).read_unaligned();
		v85 = (((a0.wrapping_add(144u64) as u64)) as *const u64).read_unaligned();
		v87 = (((a0.wrapping_add(152u64) as u64)) as *const u64).read_unaligned();
		v89 = (((a0.wrapping_add(160u64) as u64)) as *const u64).read_unaligned();
		v90 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v21, v47, a1);
		v92 = (((v90.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v93 = v49.wrapping_add(0u64);
		v94 = (((v93 as u64)) as *const u32).read_unaligned();
		v96 = (v92.wrapping_shr(32u64 as u32) as u32);
		if ((v94 == v96)) {
			v100 = (((v49.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v102 = v51.wrapping_sub(((v100 as u64)));
			v107 = v102;
			break 'b3;
		} else {
			v104 = (((v93 as u64)) as *const u32).read_unaligned();
			if ((v104 == 0u32)) {
				v107 = 0u64;
				break 'b3;
			} else {
				v113 = v49.wrapping_add(8u64);
				v114 = (((v113 as u64)) as *const u32).read_unaligned();
				if ((v114 == v96)) {
					v118 = (((v49.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v120 = v53.wrapping_sub(((v118 as u64)));
					v107 = v120;
					break 'b3;
				} else {
					v122 = (((v113 as u64)) as *const u32).read_unaligned();
					if ((v122 == 0u32)) {
						v107 = 0u64;
						break 'b3;
					} else {
						v126 = v49.wrapping_add(16u64);
						v127 = (((v126 as u64)) as *const u32).read_unaligned();
						if ((v127 == v96)) {
							v131 = (((v49.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
							v133 = v55.wrapping_sub(((v131 as u64)));
							v107 = v133;
							break 'b3;
						} else {
							v135 = (((v126 as u64)) as *const u32).read_unaligned();
							if ((v135 == 0u32)) {
								v107 = 0u64;
								break 'b3;
							} else {
								v139 = v49.wrapping_add(24u64);
								v140 = (((v139 as u64)) as *const u32).read_unaligned();
								if ((v140 == v96)) {
									v144 = (((v49.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
									v146 = v57.wrapping_sub(((v144 as u64)));
									v107 = v146;
									break 'b3;
								} else {
									v148 = (((v139 as u64)) as *const u32).read_unaligned();
									if ((v148 == 0u32)) {
										v107 = 0u64;
										break 'b3;
									} else {
										v152 = v49.wrapping_add(32u64);
										v153 = (((v152 as u64)) as *const u32).read_unaligned();
										if ((v153 == v96)) {
											v157 = (((v49.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
											v159 = v59.wrapping_sub(((v157 as u64)));
											v107 = v159;
											break 'b3;
										} else {
											v161 = (((v152 as u64)) as *const u32).read_unaligned();
											if ((v161 == 0u32)) {
												v107 = 0u64;
												break 'b3;
											} else {
												v165 = v49.wrapping_add(40u64);
												v166 = (((v165 as u64)) as *const u32).read_unaligned();
												if ((v166 == v96)) {
													v170 = (((v49.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
													v172 = v61.wrapping_sub(((v170 as u64)));
													v107 = v172;
													break 'b3;
												} else {
													v174 = (((v165 as u64)) as *const u32).read_unaligned();
													if ((v174 == 0u32)) {
														v107 = 0u64;
														break 'b3;
													} else {
														v178 = v49.wrapping_add(48u64);
														v179 = (((v178 as u64)) as *const u32).read_unaligned();
														if ((v179 == v96)) {
															v183 = (((v49.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
															v185 = v63.wrapping_sub(((v183 as u64)));
															v107 = v185;
															break 'b3;
														} else {
															v187 = (((v178 as u64)) as *const u32).read_unaligned();
															if ((v187 == 0u32)) {
																v107 = 0u64;
																break 'b3;
															} else {
																v191 = v49.wrapping_add(56u64);
																v192 = (((v191 as u64)) as *const u32).read_unaligned();
																if ((v192 == v96)) {
																	v196 = (((v49.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																	v198 = v65.wrapping_sub(((v196 as u64)));
																	v107 = v198;
																	break 'b3;
																} else {
																	v200 = (((v191 as u64)) as *const u32).read_unaligned();
																	if ((v200 == 0u32)) {
																		v107 = 0u64;
																		break 'b3;
																	} else {
																		v204 = v49.wrapping_add(64u64);
																		v205 = (((v204 as u64)) as *const u32).read_unaligned();
																		if ((v205 == v96)) {
																			v209 = (((v49.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
																			v211 = v67.wrapping_sub(((v209 as u64)));
																			v107 = v211;
																			break 'b3;
																		} else {
																			v213 = (((v204 as u64)) as *const u32).read_unaligned();
																			if ((v213 == 0u32)) {
																				v107 = 0u64;
																				break 'b3;
																			} else {
																				v217 = v49.wrapping_add(72u64);
																				v218 = (((v217 as u64)) as *const u32).read_unaligned();
																				if ((v218 == v96)) {
																					v222 = (((v49.wrapping_add(76u64) as u64)) as *const u32).read_unaligned();
																					v224 = v69.wrapping_sub(((v222 as u64)));
																					v107 = v224;
																					break 'b3;
																				} else {
																					v226 = (((v217 as u64)) as *const u32).read_unaligned();
																					if ((v226 == 0u32)) {
																						v107 = 0u64;
																						break 'b3;
																					} else {
																						v230 = v49.wrapping_add(80u64);
																						v231 = (((v230 as u64)) as *const u32).read_unaligned();
																						if ((v231 == v96)) {
																							v235 = (((v49.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
																							v237 = v71.wrapping_sub(((v235 as u64)));
																							v107 = v237;
																							break 'b3;
																						} else {
																							v239 = (((v230 as u64)) as *const u32).read_unaligned();
																							if ((v239 == 0u32)) {
																								v107 = 0u64;
																								break 'b3;
																							} else {
																								v243 = v49.wrapping_add(88u64);
																								v244 = (((v243 as u64)) as *const u32).read_unaligned();
																								if ((v244 == v96)) {
																									v248 = (((v49.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
																									v250 = v73.wrapping_sub(((v248 as u64)));
																									v107 = v250;
																									break 'b3;
																								} else {
																									v252 = (((v243 as u64)) as *const u32).read_unaligned();
																									if ((v252 == 0u32)) {
																										v107 = 0u64;
																										break 'b3;
																									} else {
																										v256 = v49.wrapping_add(96u64);
																										v257 = (((v256 as u64)) as *const u32).read_unaligned();
																										if ((v257 == v96)) {
																											v261 = (((v49.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
																											v263 = v75.wrapping_sub(((v261 as u64)));
																											v107 = v263;
																											break 'b3;
																										} else {
																											v265 = (((v256 as u64)) as *const u32).read_unaligned();
																											if ((v265 == 0u32)) {
																												v107 = 0u64;
																												break 'b3;
																											} else {
																												v269 = v49.wrapping_add(104u64);
																												v270 = (((v269 as u64)) as *const u32).read_unaligned();
																												if ((v270 == v96)) {
																													v274 = (((v49.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
																													v276 = v77.wrapping_sub(((v274 as u64)));
																													v107 = v276;
																													break 'b3;
																												} else {
																													v278 = (((v269 as u64)) as *const u32).read_unaligned();
																													if ((v278 == 0u32)) {
																														v107 = 0u64;
																														break 'b3;
																													} else {
																														v282 = v49.wrapping_add(112u64);
																														v283 = (((v282 as u64)) as *const u32).read_unaligned();
																														if ((v283 == v96)) {
																															v287 = (((v49.wrapping_add(116u64) as u64)) as *const u32).read_unaligned();
																															v289 = v79.wrapping_sub(((v287 as u64)));
																															v107 = v289;
																															break 'b3;
																														} else {
																															v291 = (((v282 as u64)) as *const u32).read_unaligned();
																															if ((v291 == 0u32)) {
																																v107 = 0u64;
																																break 'b3;
																															} else {
																																v295 = v49.wrapping_add(120u64);
																																v296 = (((v295 as u64)) as *const u32).read_unaligned();
																																if ((v296 == v96)) {
																																	v300 = (((v49.wrapping_add(124u64) as u64)) as *const u32).read_unaligned();
																																	v302 = v81.wrapping_sub(((v300 as u64)));
																																	v107 = v302;
																																	break 'b3;
																																} else {
																																	v304 = (((v295 as u64)) as *const u32).read_unaligned();
																																	if ((v304 == 0u32)) {
																																		v107 = 0u64;
																																		break 'b3;
																																	} else {
																																		v308 = v49.wrapping_add(128u64);
																																		v309 = (((v308 as u64)) as *const u32).read_unaligned();
																																		if ((v309 == v96)) {
																																			v313 = (((v49.wrapping_add(132u64) as u64)) as *const u32).read_unaligned();
																																			v315 = v83.wrapping_sub(((v313 as u64)));
																																			v107 = v315;
																																			break 'b3;
																																		} else {
																																			v317 = (((v308 as u64)) as *const u32).read_unaligned();
																																			if ((v317 == 0u32)) {
																																				v107 = 0u64;
																																				break 'b3;
																																			} else {
																																				v321 = v49.wrapping_add(136u64);
																																				v322 = (((v321 as u64)) as *const u32).read_unaligned();
																																				if ((v322 == v96)) {
																																					v326 = (((v49.wrapping_add(140u64) as u64)) as *const u32).read_unaligned();
																																					v328 = v85.wrapping_sub(((v326 as u64)));
																																					v107 = v328;
																																					break 'b3;
																																				} else {
																																					v330 = (((v321 as u64)) as *const u32).read_unaligned();
																																					if ((v330 == 0u32)) {
																																						v107 = 0u64;
																																						break 'b3;
																																					} else {
																																						v334 = v49.wrapping_add(144u64);
																																						v335 = (((v334 as u64)) as *const u32).read_unaligned();
																																						if ((v335 == v96)) {
																																							v339 = (((v49.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
																																							v341 = v87.wrapping_sub(((v339 as u64)));
																																							v107 = v341;
																																							break 'b3;
																																						} else {
																																							v343 = (((v334 as u64)) as *const u32).read_unaligned();
																																							if ((v343 == 0u32)) {
																																								v107 = 0u64;
																																								break 'b3;
																																							} else {
																																								v348 = (((v49.wrapping_add(152u64) as u64)) as *const u32).read_unaligned();
																																								if ((v348 == v96)) {
																																									v352 = (((v49.wrapping_add(156u64) as u64)) as *const u32).read_unaligned();
																																									v354 = v89.wrapping_sub(((v352 as u64)));
																																									v107 = v354;
																																									break 'b3;
																																								} else {
																																									v107 = 0u64;
																																									break 'b3;
																																								}
																																							}
																																						}
																																					}
																																				}
																																			}
																																		}
																																	}
																																}
																															}
																														}
																													}
																												}
																											}
																										}
																									}
																								}
																							}
																						}
																					}
																				}
																			}
																		}
																	}
																}
															}
														}
													}
												}
											}
										}
									}
								}
							}
						}
					}
				}
			}
		}
	}
	return v107.wrapping_add(((((v92 as u32)) as u64)));
}

/// `wave_join_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i479ce9631e1c0827(cx: Cx) {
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
	i8d1f7ba376bb913d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `phase_encplan`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i47b2d25e8d74b10c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v9: R<1>;
	let mut v18: R<1>;
	let mut v46: u64;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u32;
	let mut v52: u32;
	let mut v54: u32;
	let mut v56: u32;
	let mut v58: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v70: bool;
	let mut v72: u32;
	let mut v82: u32;
	let mut v75: u64;
	let mut v76: u32;
	let mut v83: u64;
	let mut v85: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v90: u32;
	let mut v96: bool;
	let mut v114: u32;
	let mut v117: i64;
	let mut v120: i32;
	let mut v124: u32;
	let mut v127: u32;
	let mut v128: u32;
	let mut v130: i64;
	let mut v133: i32;
	let mut v137: u32;
	let mut v138: u32;
	let mut v140: i64;
	let mut v143: i32;
	let mut v147: u32;
	let mut v98: u32;
	let mut v150: u32;
	let mut v151: R<1>;
	let mut v233: R<1>;
	let mut v234: u32;
	let mut v235: R<1>;
	let mut v240: R<1>;
	let mut v154: u32;
	let mut v157: i64;
	let mut v160: i32;
	let mut v164: u32;
	let mut v237: u32;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v106: u32;
	let mut v169: u32;
	let mut v170: R<1>;
	let mut v204: R<1>;
	let mut v250: u32;
	let mut v251: u64;
	let mut v252: u64;
	let mut v254: u64;
	let mut v255: u32;
	let mut v256: u64;
	let mut v257: u32;
	let mut v263: u32;
	let mut v264: u64;
	let mut v266: u64;
	let mut v268: u32;
	let mut v270: u32;
	let mut v271: u32;
	let mut v281: u32;
	let mut v282: u64;
	let mut v284: u64;
	let mut v287: u32;
	let mut v288: u32;
	let mut v291: bool;
	let mut v172: u32;
	let mut v173: u64;
	let mut v175: u64;
	let mut v176: u32;
	let mut v177: u64;
	let mut v178: u32;
	let mut v184: u32;
	let mut v185: u64;
	let mut v187: u64;
	let mut v189: u64;
	let mut v191: u64;
	let mut v193: u64;
	let mut v195: u64;
	let mut v197: u64;
	let mut v199: u64;
	let mut v201: bool;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v295: u32;
	let mut v308: u64;
	let mut v309: u64;
	let mut v311: u64;
	let mut v312: u32;
	let mut v313: u64;
	let mut v314: u32;
	let mut v320: u32;
	let mut v321: u64;
	let mut v323: u64;
	let mut v325: u64;
	let mut v327: u64;
	let mut v329: u64;
	let mut v331: u64;
	let mut v333: u64;
	let mut v335: u64;
	let mut v338: u64;
	let mut v340: u64;
	let mut v342: u64;
	let mut v344: u32;
	let mut v345: u32;
	let mut v351: u32;
	let mut v352: u64;
	let mut v354: u64;
	let mut v357: u32;
	let mut v246: R<1>;
	let mut v210: R<1>;
	let mut v213: R<1>;
	let mut v225: u32;
	let mut v296: u32;
	let mut v361: u64;
	let mut v362: i64;
	let mut v363: i64;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v709: R<1>;
	let mut v710: u32;
	let mut v711: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v301: u32;
	let mut v367: i64;
	let mut v368: u64;
	let mut v369: i64;
	let mut v421: bool;
	let mut v699: u32;
	let mut v713: u32;
	let mut v714: u32;
	let mut v715: u64;
	let mut v717: u64;
	let mut v718: u32;
	let mut v719: u32;
	let mut v722: u32;
	let mut v723: u64;
	let mut v725: u64;
	let mut v727: u64;
	let mut v729: u64;
	let mut v731: u64;
	let mut v733: u64;
	let mut v735: u64;
	let mut v737: u64;
	let mut v739: bool;
	let mut v217: u32;
	let mut v302: bool;
	let mut v375: u64;
	let mut v378: u64;
	let mut v380: u64;
	let mut v382: u64;
	let mut v385: u64;
	let mut v387: u64;
	let mut v390: u32;
	let mut v391: u32;
	let mut v397: u32;
	let mut v398: u64;
	let mut v400: u64;
	let mut v402: u64;
	let mut v404: u64;
	let mut v406: u64;
	let mut v408: u64;
	let mut v410: u64;
	let mut v412: u32;
	let mut v670: u32;
	let mut v671: u32;
	let mut v672: R<1>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v678: bool;
	let mut v746: R<1>;
	let mut v750: R<1>;
	let mut v748: bool;
	let mut v305: R<1>;
	let mut v431: u64;
	let mut v424: u64;
	let mut v425: u64;
	let mut v426: u64;
	let mut v427: u64;
	let mut v429: u64;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v684: bool;
	let mut v751: R<1>;
	let mut v752: bool;
	let mut v754: u32;
	let mut v756: u32;
	let mut v767: u64;
	let mut v769: bool;
	let mut v432: u64;
	let mut v433: bool;
	let mut v687: u32;
	let mut v688: u32;
	let mut v689: R<1>;
	let mut v691: R<1>;
	let mut v694: R<1>;
	let mut v806: u32;
	let mut v773: R<1>;
	let mut v435: bool;
	let mut v436: R<1>;
	let mut v439: R<1>;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v776: u32;
	let mut v778: u32;
	let mut v780: u64;
	let mut v781: u32;
	let mut v782: u64;
	let mut v783: u32;
	let mut v797: u64;
	let mut v799: bool;
	let mut v803: R<1>;
	let mut v441: R<1>;
	let mut v442: u32;
	let mut v443: R<2>;
	let mut v444: R<1>;
	let mut v447: R<1>;
	let mut v445: bool;
	let mut v448: R<1>;
	let mut v449: bool;
	let mut v454: R<1>;
	let mut v457: R<1>;
	let mut v554: u32;
	let mut v555: u32;
	let mut v565: u32;
	let mut v566: bool;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v576: bool;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: bool;
	let mut v579: u64;
	let mut v582: R<2>;
	let mut v583: R<1>;
	let mut v585: u32;
	let mut v586: u32;
	let mut v593: u32;
	let mut v601: u64;
	let mut v604: u64;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: bool;
	let mut v463: R<1>;
	let mut v466: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v613: u32;
	let mut v614: u32;
	let mut v621: u32;
	let mut v629: u64;
	let mut v631: R<2>;
	let mut v634: R<2>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: bool;
	let mut v637: bool;
	let mut v638: u64;
	let mut v639: u64;
	let mut v476: u64;
	let mut v478: u32;
	let mut v481: R<2>;
	let mut v482: R<1>;
	let mut v645: u32;
	let mut v646: R<1>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v651: u32;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v658: u32;
	let mut v659: R<1>;
	let mut v517: u64;
	let mut v518: u32;
	let mut v510: u64;
	let mut v483: R<1>;
	let mut v484: bool;
	let mut v486: u32;
	let mut v487: u64;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: R<2>;
	let mut v515: R<1>;
	let mut v545: u32;
	let mut v489: u32;
	let mut v490: u32;
	let mut v496: u32;
	let mut v497: u64;
	let mut v500: u64;
	let mut v503: u64;
	let mut v507: u32;
	let mut v532: u64;
	let mut v525: u64;
	let mut v526: u64;
	let mut v527: u64;
	let mut v528: u64;
	let mut v530: u64;
	let mut v534: u64;
	let mut v536: u32;
	let mut v539: u32;
	'b4: {
		v9 = k;
		v18 = R([vdupq_n_u32(0); 1]);
		v46 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v47 = a0.wrapping_add(240u64);
		v48 = (((v47 as u64)) as *const u64).read_unaligned();
		v50 = (((a0.wrapping_add(300u64) as u64)) as *const u32).read_unaligned();
		v52 = (((a0.wrapping_add(316u64) as u64)) as *const u32).read_unaligned();
		v54 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v56 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
		v58 = (((a0.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
		v60 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v62 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		(((v48.wrapping_add(((v50 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((v48.wrapping_add(((v50.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		v70 = (0u32 < v52);
		if v70 {
			v72 = 0u32;
			'l3: loop {
				v82 = 0u32;
				'l5: loop {
					'b16: {
						v83 = (cx.fp as u64).wrapping_add(12544);
						i20178be831e93d94(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, v47, v72, v82);
						v85 = (cx.fp as u64).wrapping_add(62464);
						core::ptr::copy((v85 as u64) as *const u8, (v83 as u64) as *mut u8, 32);
						v87 = (cx.fp as u64).wrapping_add(57344);
						core::ptr::copy((v47 as u64) as *const u8, (v87 as u64) as *mut u8, 104);
						v89 = (cx.fp as u64).wrapping_add(57392);
						v90 = (((v89 as u64)) as *const u32).read_unaligned();
						i073f86a095935549(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, a0, v83, v90.wrapping_add(2u32.wrapping_mul(v72).wrapping_add(v82).wrapping_mul(128u32)));
						v96 = any(&v9);
						if v96 {
							v98 = v82.wrapping_add(1u32);
							if v96 {
								if ((v98 < 2u32)) {
									v82 = v98;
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
					if v96 {
						v106 = v72.wrapping_add(1u32);
						if v96 {
							if ((v106 < v52)) {
								v72 = v106;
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
	v75 = (((a1.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
	v76 = (v75 as u32);
	if ((v54 == 2u32)) {
		v114 = v76.wrapping_add(8u32);
		v117 = (((v114 & ((!3u32)))) as i64);
		v120 = (((a1.wrapping_add(((v114 as u64))) as u64)) as *const i32).read_unaligned();
		v124 = (v117.wrapping_add((((v120 as i64)).wrapping_mul((4i64 as i64)))) as u32);
		if ((0u32 < v56)) {
			(v150, v151) = (0u32, v18);
			'l17: loop {
				'b33: {
					v154 = v124.wrapping_add(v150.wrapping_mul(24u32)).wrapping_add(16u32);
					v157 = (((v154 & ((!7u32)))) as i64);
					v160 = (((a1.wrapping_add(((v154 as u64))) as u64)) as *const i32).read_unaligned();
					v164 = (v157.wrapping_add((((v160 as i64)).wrapping_mul((8i64 as i64)))) as u32);
					if ((0u32 < v58)) {
						(v169, v170) = (0u32, v151);
						'l32: loop {
							'b52: {
								v172 = v164.wrapping_add(v169.wrapping_mul(64u32));
								v173 = (cx.fp as u64).wrapping_add(57344);
								core::ptr::copy((v47 as u64) as *const u8, (v173 as u64) as *mut u8, 104);
								v175 = (cx.fp as u64).wrapping_add(57384);
								v176 = (((v175 as u64)) as *const u32).read_unaligned();
								v177 = (cx.fp as u64).wrapping_add(57440);
								v178 = (((v177 as u64)) as *const u32).read_unaligned();
								v184 = v176.wrapping_add(v150.wrapping_mul(v178).wrapping_add(v169).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v185 = (cx.fp as u64).wrapping_add(67840);
								i47204220138bddcb(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v9, v48, v184);
								v187 = (cx.fp as u64).wrapping_add(76288);
								core::ptr::copy((v187 as u64) as *const u8, (v185 as u64) as *mut u8, 88);
								v189 = (cx.fp as u64).wrapping_add(59904);
								i069b2859e7caf892(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v9, v185, 4294967295u32);
								v191 = (cx.fp as u64).wrapping_add(88064);
								core::ptr::copy((v191 as u64) as *const u8, (v189 as u64) as *mut u8, 248);
								v193 = (cx.fp as u64).wrapping_add(57856);
								ia7160464c4a060a5(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v9, v189);
								v195 = (cx.fp as u64).wrapping_add(85504);
								core::ptr::copy((v195 as u64) as *const u8, (v193 as u64) as *mut u8, 64);
								v197 = (cx.fp as u64).wrapping_add(70656);
								core::ptr::copy((v193 as u64) as *const u8, (v197 as u64) as *mut u8, 64);
								v199 = (cx.fp as u64).wrapping_add(13312);
								core::ptr::copy((v197 as u64) as *const u8, (v199 as u64) as *mut u8, 64);
								v201 = i5f69ed86bfb6224d(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, a1, v47, v172, v199, 0u32, v150, 0u32, v169, a2);
								if ((!v201)) {
									v210 = orr_r(v170, v9);
									v213 = v210;
									break 'b52;
								} else {
									v213 = v170;
									break 'b52;
								}
							}
							v214 = bic_r(v9, v213);
							v215 = any(&v214);
							if v215 {
								v217 = v169.wrapping_add(1u32);
								if v215 {
									if ((v217 < v58)) {
										(v169, v170) = (v217, v213);
										continue 'l32;
									} else {
										v204 = v213;
										break 'b33;
									}
								} else {
									v204 = v213;
									break 'b33;
								}
							} else {
								v204 = v213;
								break 'b33;
							}
						}
					} else {
						v204 = v151;
						break 'b33;
					}
				}
				v205 = bic_r(v9, v204);
				v206 = any(&v205);
				if v206 {
					v225 = v150.wrapping_add(1u32);
					if v206 {
						if ((v225 < v56)) {
							(v150, v151) = (v225, v204);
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
			v127 = v76.wrapping_add(32u32);
			v128 = (!7u32);
			v130 = (((v127 & v128)) as i64);
			v133 = (((a1.wrapping_add(((v127 as u64))) as u64)) as *const i32).read_unaligned();
			v137 = (v130.wrapping_add((((v133 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			v138 = v76.wrapping_add(40u32);
			v140 = (((v138 & v128)) as i64);
			v143 = (((a1.wrapping_add(((v138 as u64))) as u64)) as *const i32).read_unaligned();
			v147 = (v140.wrapping_add((((v143 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			if ((0u32 < v56)) {
				(v233, v234, v235) = (v9, 0u32, v18);
				'l18: loop {
					'b49: {
						v237 = v137.wrapping_add(v234.wrapping_mul(136u32));
						if ((v54 == 3u32)) {
							'b46: {
								v250 = v52.wrapping_add(v234);
								v251 = (cx.fp as u64).wrapping_add(13568);
								v252 = (cx.fp as u64).wrapping_add(57344);
								if any(&v233) { core::ptr::copy((v47 as u64) as *const u8, (v252 as u64) as *mut u8, 104); }
								v254 = (cx.fp as u64).wrapping_add(57384);
								v255 = (((base_on(&v233, (v254 as u64)) as u64)) as *const u32).read_unaligned();
								v256 = (cx.fp as u64).wrapping_add(57440);
								v257 = (((base_on(&v233, (v256 as u64)) as u64)) as *const u32).read_unaligned();
								v263 = v255.wrapping_add(v234.wrapping_mul(v257).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v264 = (cx.fp as u64).wrapping_add(17664);
								i47204220138bddcb(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v233, v48, v263);
								v266 = (cx.fp as u64).wrapping_add(60928);
								if any(&v233) { core::ptr::copy((v266 as u64) as *const u8, (v264 as u64) as *mut u8, 88); }
								v268 = v56.wrapping_add(v250);
								if any(&v233) { core::ptr::copy((v47 as u64) as *const u8, (v252 as u64) as *mut u8, 104); }
								v270 = (((base_on(&v233, (v254 as u64)) as u64)) as *const u32).read_unaligned();
								v271 = (((base_on(&v233, (v256 as u64)) as u64)) as *const u32).read_unaligned();
								v281 = (((base_on(&v233, (v48.wrapping_add(((v270.wrapping_add(v268.wrapping_mul(v271).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)).wrapping_add(56u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v282 = (cx.fp as u64).wrapping_add(15616);
								id86c1eb2fe08d2be(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v233, v264, v281);
								v284 = (cx.fp as u64).wrapping_add(80896);
								if any(&v233) { core::ptr::copy((v284 as u64) as *const u8, (v282 as u64) as *mut u8, 64); }
								if any(&v233) { core::ptr::copy((v282 as u64) as *const u8, (v251 as u64) as *mut u8, 64); }
								v287 = v237.wrapping_add(8u32);
								v288 = (((base_on(&v233, (v251 as u64)) as u64)) as *const u32).read_unaligned();
								if ((v288 == 5u32)) {
									v295 = 2u32;
									break 'b46;
								} else {
									v295 = 0u32;
									break 'b46;
								}
							}
							'b67: {
								v296 = (((base_on(&v233, (v251 as u64)) as u64)) as *const u32).read_unaligned();
								if ((v296 == 5u32)) {
									v301 = v250;
									break 'b67;
								} else {
									v301 = 0u32;
									break 'b67;
								}
							}
							v302 = i5f69ed86bfb6224d(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v233, a1, v47, v287, v251, v295, v234, v301, 0u32, a2);
							if ((!v302)) {
								v305 = orr_r(v235, v233);
								v246 = v305;
								break 'b49;
							} else {
								v246 = v235;
								break 'b49;
							}
						} else {
							v291 = any(&v233);
							if v291 {
								'b59: {
									v308 = (cx.fp as u64).wrapping_add(13312);
									v309 = (cx.fp as u64).wrapping_add(57344);
									core::ptr::copy((v47 as u64) as *const u8, (v309 as u64) as *mut u8, 104);
									v311 = (cx.fp as u64).wrapping_add(57384);
									v312 = (((v311 as u64)) as *const u32).read_unaligned();
									v313 = (cx.fp as u64).wrapping_add(57440);
									v314 = (((v313 as u64)) as *const u32).read_unaligned();
									v320 = v312.wrapping_add(v234.wrapping_mul(v314).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v321 = (cx.fp as u64).wrapping_add(67840);
									i47204220138bddcb(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v233, v48, v320);
									v323 = (cx.fp as u64).wrapping_add(76288);
									core::ptr::copy((v323 as u64) as *const u8, (v321 as u64) as *mut u8, 88);
									v325 = (cx.fp as u64).wrapping_add(59904);
									i069b2859e7caf892(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v233, v321, 4294967295u32);
									v327 = (cx.fp as u64).wrapping_add(88064);
									core::ptr::copy((v327 as u64) as *const u8, (v325 as u64) as *mut u8, 248);
									v329 = (cx.fp as u64).wrapping_add(57856);
									ia7160464c4a060a5(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v233, v325);
									v331 = (cx.fp as u64).wrapping_add(85504);
									core::ptr::copy((v331 as u64) as *const u8, (v329 as u64) as *mut u8, 64);
									v333 = (cx.fp as u64).wrapping_add(70656);
									core::ptr::copy((v329 as u64) as *const u8, (v333 as u64) as *mut u8, 64);
									v335 = (cx.fp as u64).wrapping_add(15360);
									core::ptr::copy((v333 as u64) as *const u8, (v335 as u64) as *mut u8, 64);
									core::ptr::copy((v335 as u64) as *const u8, (v308 as u64) as *mut u8, 64);
									v338 = (cx.fp as u64).wrapping_add(17408);
									core::ptr::copy((v308 as u64) as *const u8, (v338 as u64) as *mut u8, 64);
									v340 = (cx.fp as u64).wrapping_add(19456);
									core::ptr::copy((v308 as u64) as *const u8, (v340 as u64) as *mut u8, 64);
									v342 = (cx.fp as u64).wrapping_add(22528);
									core::ptr::copy((v47 as u64) as *const u8, (v309 as u64) as *mut u8, 104);
									v344 = (((v311 as u64)) as *const u32).read_unaligned();
									v345 = (((v313 as u64)) as *const u32).read_unaligned();
									v351 = v344.wrapping_add(v234.wrapping_mul(v345).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v352 = (cx.fp as u64).wrapping_add(25344);
									i47204220138bddcb(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v233, v48, v351);
									v354 = (cx.fp as u64).wrapping_add(60928);
									core::ptr::copy((v354 as u64) as *const u8, (v352 as u64) as *mut u8, 88);
									core::ptr::copy((v352 as u64) as *const u8, (v342 as u64) as *mut u8, 88);
									v357 = i635c1768af713e8a(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v233, v46, v56, v234);
									if ((v60 > 16u32)) {
										v361 = (cx.fp as u64).wrapping_add(22536);
										v362 = (((v361 as u64)) as *const i64).read_unaligned();
										v363 = (((v342 as u64)) as *const i64).read_unaligned();
										if ((v362 >= v363)) {
											v367 = (((v361 as u64)) as *const i64).read_unaligned();
											v368 = (v367 as u64);
											v369 = (((v342 as u64)) as *const i64).read_unaligned();
											if ((v368.wrapping_sub(((v369 as u64))) >= 262144u64)) {
												'b91: {
													v375 = (cx.fp as u64).wrapping_add(28928);
													core::ptr::write_bytes((v375 as u64) as *mut u8, 0, 12);
													(((v375 as u64)) as *mut u32).write_unaligned(1u32);
													v378 = (cx.fp as u64).wrapping_add(28932);
													(((v378 as u64)) as *mut u32).write_unaligned(3u32);
													v380 = (cx.fp as u64).wrapping_add(28936);
													(((v380 as u64)) as *mut u32).write_unaligned(4u32);
													v382 = (cx.fp as u64).wrapping_add(29440);
													core::ptr::write_bytes((v382 as u64) as *mut u8, 0, 12);
													(((v382 as u64)) as *mut u32).write_unaligned(3u32);
													v385 = (cx.fp as u64).wrapping_add(29444);
													(((v385 as u64)) as *mut u32).write_unaligned(4u32);
													v387 = (cx.fp as u64).wrapping_add(29448);
													(((v387 as u64)) as *mut u32).write_unaligned(6u32);
													core::ptr::copy((v47 as u64) as *const u8, (v309 as u64) as *mut u8, 104);
													v390 = (((v311 as u64)) as *const u32).read_unaligned();
													v391 = (((v313 as u64)) as *const u32).read_unaligned();
													v397 = v390.wrapping_add(v234.wrapping_mul(v391).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
													v398 = (cx.fp as u64).wrapping_add(40192);
													if399e678ba470259(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v233, a0, v234, 0u32, v60, v397);
													v400 = (cx.fp as u64).wrapping_add(80384);
													core::ptr::copy((v400 as u64) as *const u8, (v398 as u64) as *mut u8, 88);
													v402 = (cx.fp as u64).wrapping_add(32256);
													i069b2859e7caf892(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v233, v398, 4294967295u32);
													v404 = (cx.fp as u64).wrapping_add(72704);
													core::ptr::copy((v404 as u64) as *const u8, (v402 as u64) as *mut u8, 248);
													v406 = (cx.fp as u64).wrapping_add(30208);
													ia7160464c4a060a5(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v233, v402);
													v408 = (cx.fp as u64).wrapping_add(70144);
													core::ptr::copy((v408 as u64) as *const u8, (v406 as u64) as *mut u8, 64);
													v410 = (cx.fp as u64).wrapping_add(57344);
													core::ptr::copy((v406 as u64) as *const u8, (v410 as u64) as *mut u8, 64);
													v412 = (((v410 as u64)) as *const u32).read_unaligned();
													if ((v412 == 0u32)) {
														v431 = 0u64;
														break 'b91;
													} else {
														v424 = (cx.fp as u64).wrapping_add(57392);
														v425 = (((v424 as u64)) as *const u64).read_unaligned();
														v426 = (cx.fp as u64).wrapping_add(57400);
														v427 = (((v426 as u64)) as *const u64).read_unaligned();
														v429 = 8u64.wrapping_mul(v425.wrapping_add(v427));
														v431 = v429;
														break 'b91;
													}
												}
												'b105: {
													v432 = v431.wrapping_add(128u64);
													v433 = (v357 != 0u32);
													if v433 {
														v435 = i1d1ef2cc908d1050(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v233, a0, v234, v60);
														v436 = bsl_r(v233, splat(if v435 { u32::MAX } else { 0 }), splat(if v433 { u32::MAX } else { 0 }));
														v439 = v436;
														break 'b105;
													} else {
														v439 = splat(if v433 { u32::MAX } else { 0 });
														break 'b105;
													}
												}
												'b113: {
													if v291 {
														(v441, v442, v443, v444) = (v233, 0u32, splat64(v432 as u64), splat(3u32 as u32));
														'l112: loop {
															'b118: {
																v445 = (v442 > 0u32);
																if v445 {
																	v454 = bsl_r(v441, splat(if ((v357 == 0u32)) { u32::MAX } else { 0 }), splat(if v445 { u32::MAX } else { 0 }));
																	v457 = v454;
																	break 'b118;
																} else {
																	v457 = splat(if v445 { u32::MAX } else { 0 });
																	break 'b118;
																}
															}
															'b125: {
																v458 = v457;
																v459 = bic_r(v441, v458);
																v460 = (v442 == 1u32);
																if v460 {
																	v463 = bsl_r(v459, splat(if ((v357 != 2u32)) { u32::MAX } else { 0 }), splat(if v460 { u32::MAX } else { 0 }));
																	v466 = v463;
																	break 'b125;
																} else {
																	v466 = splat(if v460 { u32::MAX } else { 0 });
																	break 'b125;
																}
															}
															'b133: {
																v469 = orr_r(v457, and_r(v466, v439));
																v470 = and_r(v441, v469);
																v471 = bic_r(v441, v470);
																v472 = bic_r(v471, v235);
																v473 = any(&v472);
																if v473 {
																	'b136: {
																		v476 = ((v442 as u64)).wrapping_mul(4u64);
																		v478 = (((v375.wrapping_add(v476) as u64)) as *const u32).read_unaligned();
																		if v473 {
																			v517 = v382.wrapping_add(v476);
																			v518 = (((v517 as u64)) as *const u32).read_unaligned();
																			if ((v478 < v518)) {
																				(v486, v487) = (v478, 0u64);
																				'l139: loop {
																					'b146: {
																						core::ptr::copy((v47 as u64) as *const u8, (v309 as u64) as *mut u8, 104);
																						v489 = (((v311 as u64)) as *const u32).read_unaligned();
																						v490 = (((v313 as u64)) as *const u32).read_unaligned();
																						v496 = v489.wrapping_add(v234.wrapping_mul(v490).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(v486).wrapping_mul(128u32));
																						v497 = (cx.fp as u64).wrapping_add(54016);
																						if399e678ba470259(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v472, a0, v234, v486, v60, v496);
																						core::ptr::copy((v400 as u64) as *const u8, (v497 as u64) as *mut u8, 88);
																						v500 = (cx.fp as u64).wrapping_add(46080);
																						i069b2859e7caf892(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v472, v497, 4294967295u32);
																						core::ptr::copy((v404 as u64) as *const u8, (v500 as u64) as *mut u8, 248);
																						v503 = (cx.fp as u64).wrapping_add(44032);
																						ia7160464c4a060a5(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v472, v500);
																						core::ptr::copy((v408 as u64) as *const u8, (v503 as u64) as *mut u8, 64);
																						core::ptr::copy((v503 as u64) as *const u8, (v410 as u64) as *mut u8, 64);
																						v507 = (((v410 as u64)) as *const u32).read_unaligned();
																						if ((v507 == 0u32)) {
																							v532 = 0u64;
																							break 'b146;
																						} else {
																							v525 = (cx.fp as u64).wrapping_add(57392);
																							v526 = (((v525 as u64)) as *const u64).read_unaligned();
																							v527 = (cx.fp as u64).wrapping_add(57400);
																							v528 = (((v527 as u64)) as *const u64).read_unaligned();
																							v530 = 8u64.wrapping_mul(v526.wrapping_add(v528));
																							v532 = v530;
																							break 'b146;
																						}
																					}
																					v534 = v487.wrapping_add(v532.wrapping_add(128u64));
																					if v473 {
																						v536 = v486.wrapping_add(1u32);
																						if v473 {
																							v539 = (((v517 as u64)) as *const u32).read_unaligned();
																							if ((v536 < v539)) {
																								(v486, v487) = (v536, v534);
																								continue 'l139;
																							} else {
																								v510 = v534;
																								break 'b136;
																							}
																						} else {
																							v510 = v534;
																							break 'b136;
																						}
																					} else {
																						v510 = v534;
																						break 'b136;
																					}
																				}
																			} else {
																				v510 = 0u64;
																				break 'b136;
																			}
																		} else {
																			v510 = 0u64;
																			break 'b136;
																		}
																	}
																	v512 = lt64(splat64(v510 as u64), v443);
																	v513 = and_r(v472, v512);
																	v514 = bsl_w(v513, splat64(v510 as u64), v443);
																	v515 = bsl_r(v513, splat(v442 as u32), v444);
																	(v481, v482) = (v514, v515);
																	break 'b133;
																} else {
																	(v481, v482) = (v443, v444);
																	break 'b133;
																}
															}
															v483 = bic_r(v441, v235);
															v484 = any(&v483);
															if v484 {
																v545 = v442.wrapping_add(1u32);
																if v484 {
																	if ((v545 < 3u32)) {
																		(v441, v442, v443, v444) = (v483, v545, v481, v482);
																		continue 'l112;
																	} else {
																		v447 = v482;
																		break 'b113;
																	}
																} else {
																	v447 = v482;
																	break 'b113;
																}
															} else {
																v447 = v482;
																break 'b113;
															}
														}
													} else {
														v447 = splat(3u32 as u32);
														break 'b113;
													}
												}
												v448 = bic_r(v233, v235);
												v449 = any(&v448);
												if v449 {
													core::ptr::copy((v47 as u64) as *const u8, (v309 as u64) as *mut u8, 104);
													v554 = (((v311 as u64)) as *const u32).read_unaligned();
													v555 = (((v313 as u64)) as *const u32).read_unaligned();
													v565 = (((v48.wrapping_add(((v554.wrapping_add(v234.wrapping_mul(v555).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)).wrapping_add(88u32) as u64))) as u64)) as *const u32).read_unaligned();
													v566 = (v565 != 0u32);
													v567 = clt_r(v447, splat(3u32 as u32));
													v568 = ceq_r(v447, splat(1u32 as u32));
													v574 = and_r(v567, ceq_r(and_r(and_r(v568, splat(if ((v357 != 2u32)) { u32::MAX } else { 0 })), splat(if v566 { u32::MAX } else { 0 })), R([vdupq_n_u32(0); 1])));
													v575 = and_r(v448, v574);
													v576 = any(&v575);
													if v576 {
														'b126: {
															v579 = (cx.fp as u64).wrapping_add(43520);
															v582 = add64(splat64(v375 as u64), mul64(cat_w(v447, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v583 = ld_u32((0u64.wrapping_add((v375 as u64))) as *const u8, ix_on(v575, v447), 4);
															core::ptr::copy((v47 as u64) as *const u8, (v309 as u64) as *mut u8, 104);
															v585 = (((v311 as u64)) as *const u32).read_unaligned();
															v586 = (((v313 as u64)) as *const u32).read_unaligned();
															v593 = (words1(add_r(splat(v585 as u32), mul_r(add_r(splat(v234.wrapping_mul(v586).wrapping_add(0u32).wrapping_mul(6u32) as u32), v583), splat(128u32 as u32))))[first(&v575) & 15] as u32);
															i47204220138bddcb(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v575, v48, v593);
															core::ptr::copy((v323 as u64) as *const u8, (v321 as u64) as *mut u8, 88);
															i069b2859e7caf892(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v575, v321, 4294967295u32);
															core::ptr::copy((v327 as u64) as *const u8, (v325 as u64) as *mut u8, 248);
															ia7160464c4a060a5(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v575, v325);
															core::ptr::copy((v331 as u64) as *const u8, (v329 as u64) as *mut u8, 64);
															core::ptr::copy((v329 as u64) as *const u8, (v333 as u64) as *mut u8, 64);
															v601 = (cx.fp as u64).wrapping_add(45568);
															core::ptr::copy((v333 as u64) as *const u8, (v601 as u64) as *mut u8, 64);
															core::ptr::copy((v601 as u64) as *const u8, (v579 as u64) as *mut u8, 64);
															v604 = (cx.fp as u64).wrapping_add(47616);
															v605 = v568;
															v606 = bic_r(v575, v605);
															v607 = any(&v606);
															if v607 {
																v610 = ld_u32((0u64.wrapping_add((v375 as u64))) as *const u8, ix_on(v606, v447), 4);
																v611 = add_r(v610, splat(1u32 as u32));
																core::ptr::copy((v47 as u64) as *const u8, (v309 as u64) as *mut u8, 104);
																v613 = (((v311 as u64)) as *const u32).read_unaligned();
																v614 = (((v313 as u64)) as *const u32).read_unaligned();
																v621 = (words1(add_r(splat(v613 as u32), mul_r(add_r(splat(v234.wrapping_mul(v614).wrapping_add(0u32).wrapping_mul(6u32) as u32), v611), splat(128u32 as u32))))[first(&v606) & 15] as u32);
																i47204220138bddcb(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v606, v48, v621);
																core::ptr::copy((v323 as u64) as *const u8, (v321 as u64) as *mut u8, 88);
																i069b2859e7caf892(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v606, v321, 4294967295u32);
																core::ptr::copy((v327 as u64) as *const u8, (v325 as u64) as *mut u8, 248);
																ia7160464c4a060a5(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v606, v325);
																core::ptr::copy((v331 as u64) as *const u8, (v329 as u64) as *mut u8, 64);
																core::ptr::copy((v329 as u64) as *const u8, (v333 as u64) as *mut u8, 64);
																v629 = (cx.fp as u64).wrapping_add(49664);
																core::ptr::copy((v333 as u64) as *const u8, (v629 as u64) as *mut u8, 64);
																v631 = bsl_w(v606, splat64(v629 as u64), splat64(v579 as u64));
																v634 = v631;
																break 'b126;
															} else {
																v634 = splat64(v579 as u64);
																break 'b126;
															}
														}
														{ let f = l64(v634); core::ptr::copy(f[first(&v575) & 15] as *const u8, (v604 as u64) as *mut u8, 64); }
														v637 = (words1(cne_r(v447, splat(1u32 as u32)))[first(&v575) & 15] != 0);
														v638 = ie556e1cbada3e71a(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v575, v579, v604, v637);
														v639 = ie556e1cbada3e71a(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v575, v308, v308, false);
														if ((v638 < v639)) {
															core::ptr::copy((v579 as u64) as *const u8, (v338 as u64) as *mut u8, 64);
															core::ptr::copy((v604 as u64) as *const u8, (v340 as u64) as *mut u8, 64);
															v645 = (words1(bsl_r(v606, splat(18u32 as u32), splat(0u32 as u32)))[first(&v575) & 15] as u32);
															v646 = bsl_r(v575, splat(v645 as u32), splat(0u32 as u32));
															v648 = ceq_r(v447, splat(0u32 as u32));
															v649 = bic_r(v575, v648);
															v651 = (words1(bsl_r(v649, splat(1u32 as u32), splat(0u32 as u32)))[first(&v575) & 15] as u32);
															v652 = bsl_r(v575, splat(v651 as u32), splat(0u32 as u32));
															v653 = ld_u32((0u64.wrapping_add((v375 as u64))) as *const u8, ix_on(v575, v447), 4);
															v654 = bsl_r(v575, v653, splat(0u32 as u32));
															v655 = ld_u32(base_on(&v606, 0u64.wrapping_add((v375 as u64))), ix_on(v606, v447), 4);
															v658 = (words1(bsl_r(v606, add_r(v655, splat(1u32 as u32)), splat(0u32 as u32)))[first(&v575) & 15] as u32);
															v659 = bsl_r(v575, splat(v658 as u32), splat(0u32 as u32));
															(v416, v417, v418, v419, v420) = (v448, v646, v652, v654, v659);
															break 'b59;
														} else {
															(v416, v417, v418, v419, v420) = (v448, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
															break 'b59;
														}
													} else {
														(v416, v417, v418, v419, v420) = (v448, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
														break 'b59;
													}
												} else {
													(v416, v417, v418, v419, v420) = (v448, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
													break 'b59;
												}
											} else {
												(v416, v417, v418, v419, v420) = (v233, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b59;
											}
										} else {
											(v416, v417, v418, v419, v420) = (v233, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b59;
										}
									} else {
										(v416, v417, v418, v419, v420) = (v233, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b59;
									}
								}
								v421 = any(&v416);
								if v421 {
									(((a1.wrapping_add(((v237.wrapping_add(0u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v417)[last(&v416)] as u32));
									(((a1.wrapping_add(((v237.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v418)[last(&v416)] as u32));
									v670 = v237.wrapping_add(8u32);
									v671 = (words1(v419)[first(&v416) & 15] as u32);
									v672 = ie12364ec08dfd106(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v416, a1, v47, v670, v338, 0u32, v234, v671, 0u32, a2);
									v674 = ceq_r(v672, R([vdupq_n_u32(0); 1]));
									v675 = and_r(v416, v674);
									v676 = orr_r(v235, v675);
									v677 = bic_r(v416, v676);
									v678 = any(&v677);
									if v678 {
										'b100: {
											v681 = cne_r(v417, splat(0u32 as u32));
											v682 = v681;
											v683 = and_r(v677, v682);
											v684 = any(&v683);
											if v684 {
												v687 = v237.wrapping_add(72u32);
												v688 = (words1(v420)[first(&v683) & 15] as u32);
												v689 = ie12364ec08dfd106(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v683, a1, v47, v687, v340, 0u32, v234, v688, 0u32, a2);
												v691 = bsl_r(v683, ceq_r(v689, R([vdupq_n_u32(0); 1])), v681);
												v694 = v691;
												break 'b100;
											} else {
												v694 = v681;
												break 'b100;
											}
										}
										v695 = v694;
										v696 = and_r(v677, v695);
										v697 = orr_r(v676, v696);
										v246 = v697;
										break 'b49;
									} else {
										v246 = v676;
										break 'b49;
									}
								} else {
									v246 = v235;
									break 'b49;
								}
							} else {
								v246 = v235;
								break 'b49;
							}
						}
					}
					v247 = bic_r(v233, v246);
					v248 = any(&v247);
					if v248 {
						v699 = v234.wrapping_add(1u32);
						if v248 {
							if ((v699 < v56)) {
								(v233, v234, v235) = (v247, v699, v246);
								continue 'l18;
							} else {
								v240 = v246;
								break 'b19;
							}
						} else {
							v240 = v246;
							break 'b19;
						}
					} else {
						v240 = v246;
						break 'b19;
					}
				}
			} else {
				v240 = v18;
				break 'b19;
			}
		}
		v241 = bic_r(v9, v240);
		v242 = any(&v241);
		if v242 {
			if v242 {
				if v70 {
					(v709, v710, v711) = (v241, 0u32, v240);
					'l62: loop {
						'b86: {
							v713 = v147.wrapping_add(v710.wrapping_mul(200u32));
							v714 = v713.wrapping_add(8u32);
							v715 = (cx.fp as u64).wrapping_add(57344);
							if any(&v709) { core::ptr::copy((v47 as u64) as *const u8, (v715 as u64) as *mut u8, 104); }
							v717 = (cx.fp as u64).wrapping_add(57392);
							v718 = (((base_on(&v709, (v717 as u64)) as u64)) as *const u32).read_unaligned();
							v719 = 2u32.wrapping_mul(v710);
							v722 = v718.wrapping_add(v719.wrapping_add(0u32).wrapping_mul(128u32));
							v723 = (cx.fp as u64).wrapping_add(67840);
							i47204220138bddcb(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v709, v48, v722);
							v725 = (cx.fp as u64).wrapping_add(76288);
							if any(&v709) { core::ptr::copy((v725 as u64) as *const u8, (v723 as u64) as *mut u8, 88); }
							v727 = (cx.fp as u64).wrapping_add(59904);
							i069b2859e7caf892(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v709, v723, 4294967295u32);
							v729 = (cx.fp as u64).wrapping_add(88064);
							if any(&v709) { core::ptr::copy((v729 as u64) as *const u8, (v727 as u64) as *mut u8, 248); }
							v731 = (cx.fp as u64).wrapping_add(57856);
							ia7160464c4a060a5(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v709, v727);
							v733 = (cx.fp as u64).wrapping_add(85504);
							if any(&v709) { core::ptr::copy((v733 as u64) as *const u8, (v731 as u64) as *mut u8, 64); }
							v735 = (cx.fp as u64).wrapping_add(70656);
							if any(&v709) { core::ptr::copy((v731 as u64) as *const u8, (v735 as u64) as *mut u8, 64); }
							v737 = (cx.fp as u64).wrapping_add(13312);
							if any(&v709) { core::ptr::copy((v735 as u64) as *const u8, (v737 as u64) as *mut u8, 64); }
							v739 = i5f69ed86bfb6224d(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v709, a1, v47, v714, v737, 1u32, v710, 0u32, 0u32, a2);
							if ((!v739)) {
								v746 = orr_r(v711, v709);
								v750 = v746;
								break 'b86;
							} else {
								v748 = any(&v709);
								if v748 {
									v754 = v713.wrapping_add(72u32);
									core::ptr::copy((v47 as u64) as *const u8, (v715 as u64) as *mut u8, 104);
									v756 = (((v717 as u64)) as *const u32).read_unaligned();
									i47204220138bddcb(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v709, v48, v756.wrapping_add(v719.wrapping_add(1u32).wrapping_mul(128u32)));
									core::ptr::copy((v725 as u64) as *const u8, (v723 as u64) as *mut u8, 88);
									i069b2859e7caf892(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v709, v723, 4294967295u32);
									core::ptr::copy((v729 as u64) as *const u8, (v727 as u64) as *mut u8, 248);
									ia7160464c4a060a5(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v709, v727);
									core::ptr::copy((v733 as u64) as *const u8, (v731 as u64) as *mut u8, 64);
									core::ptr::copy((v731 as u64) as *const u8, (v735 as u64) as *mut u8, 64);
									v767 = (cx.fp as u64).wrapping_add(15360);
									core::ptr::copy((v735 as u64) as *const u8, (v767 as u64) as *mut u8, 64);
									v769 = i5f69ed86bfb6224d(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v709, a1, v47, v754, v767, 1u32, v710, 1u32, 0u32, a2);
									if ((!v769)) {
										v773 = orr_r(v711, v709);
										v750 = v773;
										break 'b86;
									} else {
										if v748 {
											v776 = v713.wrapping_add(136u32);
											v778 = v56.wrapping_add(v62).wrapping_add(v710);
											core::ptr::copy((v47 as u64) as *const u8, (v715 as u64) as *mut u8, 104);
											v780 = (cx.fp as u64).wrapping_add(57384);
											v781 = (((v780 as u64)) as *const u32).read_unaligned();
											v782 = (cx.fp as u64).wrapping_add(57440);
											v783 = (((v782 as u64)) as *const u32).read_unaligned();
											i47204220138bddcb(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v709, v48, v781.wrapping_add(v778.wrapping_mul(v783).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)));
											core::ptr::copy((v725 as u64) as *const u8, (v723 as u64) as *mut u8, 88);
											i069b2859e7caf892(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v709, v723, 4294967295u32);
											core::ptr::copy((v729 as u64) as *const u8, (v727 as u64) as *mut u8, 248);
											ia7160464c4a060a5(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v709, v727);
											core::ptr::copy((v733 as u64) as *const u8, (v731 as u64) as *mut u8, 64);
											core::ptr::copy((v731 as u64) as *const u8, (v735 as u64) as *mut u8, 64);
											v797 = (cx.fp as u64).wrapping_add(17408);
											core::ptr::copy((v735 as u64) as *const u8, (v797 as u64) as *mut u8, 64);
											v799 = i5f69ed86bfb6224d(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v709, a1, v47, v776, v797, 0u32, v778, 0u32, 0u32, a2);
											if ((!v799)) {
												v803 = orr_r(v711, v709);
												v750 = v803;
												break 'b86;
											} else {
												v750 = v711;
												break 'b86;
											}
										} else {
											v750 = v711;
											break 'b86;
										}
									}
								} else {
									v750 = v711;
									break 'b86;
								}
							}
						}
						v751 = bic_r(v709, v750);
						v752 = any(&v751);
						if v752 {
							v806 = v710.wrapping_add(1u32);
							if v752 {
								if ((v806 < v52)) {
									(v709, v710, v711) = (v751, v806, v750);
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

/// `consolidate_sort_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i47b91ff06c3e8ffe(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v76: R<1>;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v104: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(55296);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(16u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v5, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v89 = (v88 != 0u32);
					if v89 {
						v104 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v84, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v89 { u32::MAX } else { 0 }));
						v104 = v102;
						break 'b8;
					}
				}
				v105 = bsl_r(v84, v104, v82);
				v92 = v105;
				break 'b7;
			} else {
				v92 = v82;
				break 'b7;
			}
		}
		v93 = v92;
		v94 = and_r(v5, v93);
		v95 = bic_r(v5, v94);
		v96 = any(&v95);
		if v96 {
			v107 = fla((cx.fp as u64).wrapping_add(19968), 208);
			v108 = fla((cx.fp as u64).wrapping_add(26624), 208);
			i61c705aa082615ae(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v48, v62, v65, true);
			v110 = fla((cx.fp as u64).wrapping_add(57856), 208);
			cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(57856), &v95, 208);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26624), &v95, 208);
			v113 = fla((cx.fp as u64).wrapping_add(33280), 64);
			v114 = v62.wrapping_add(4u64);
			v115 = (((v114 as u64)) as *const u32).read_unaligned();
			v116 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v48, v115);
			v117 = fla((cx.fp as u64).wrapping_add(20172), 208);
			v118 = ld_u32(((cx.fp as u64).wrapping_add(20172)) as *const u8, iota(0), 208);
			v119 = fla((cx.fp as u64).wrapping_add(35328), 64);
			i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v116, v118);
			v121 = fla((cx.fp as u64).wrapping_add(41472), 64);
			cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(41472), &v95, 64);
			cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v95, 64);
			v124 = (((v114 as u64)) as *const u32).read_unaligned();
			v125 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v48, v124);
			v126 = ld_u64(((cx.fp as u64).wrapping_add(33280)) as *const u8, iota(0), 64);
			v127 = fla((cx.fp as u64).wrapping_add(33296), 64);
			v128 = ld_u32(((cx.fp as u64).wrapping_add(33296)) as *const u8, iota(0), 64);
			v129 = ld_u32(((cx.fp as u64).wrapping_add(20172)) as *const u8, iota(0), 208);
			v130 = i5170705bfa356853(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v107, v129, v76);
			sta_u32(add64(v126, cat_w(add_r(v128, mul_r(splat(4u32 as u32), v130)), R([vdupq_n_u32(0); 1]))), v95, v76);
			return ;
		} else {
			return ;
		}
	}
}


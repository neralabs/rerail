//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `numericBucketsKernel`'s chunk of some lanes.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d6e0e5ef01ee397(cx: Cx, k: R<1>) {
	let mut v2: R<1>;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v21: u32;
	let mut v25: u32;
	let mut v30: u32;
	let mut v35: u32;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v39: u32;
	let mut v44: u32;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v74: R<1>;
	let mut v75: u32;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v71: R<1>;
	let mut v78: bool;
	let mut v84: bool;
	let mut v80: R<1>;
	let mut v88: R<1>;
	let mut v91: R<1>;
	let mut v82: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v101: R<2>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v111: u32;
	'b5: {
		v2 = k;
		v3 = (*cx.argv.add(0) as u64);
		v4 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(5) as *const u32).read_unaligned();
		v14 = (((v3 as u64)) as *const u32).read_unaligned();
		v16 = (((v3.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v18 = (((v3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v7 != 0)) {
			v21 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v25 = (((v7.wrapping_add((((v8 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v21 >= v25)) {
				return;
			} else {
				v30 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v35 = (((v7.wrapping_add((((v8.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v30 >= v35)) {
					return;
				} else {
					v39 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v44 = (((v7.wrapping_add((((v8.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v39 >= v44)) {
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
	v49 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v51 = cge_r(v49, splat(v14 as u32));
	v52 = and_r(v2, v51);
	v53 = bic_r(v2, v52);
	v54 = any(&v53);
	if v54 {
		'b15: {
			v56 = cat_w(v49, R([vdupq_n_u32(0); 1]));
			v59 = ld_u64((0u64.wrapping_add((v4 as u64))) as *const u8, ix_on(v53, v49), 8);
			v61 = add64(splat64(v6 as u64), mul64(v56, splat64(4u64 as u64)));
			v64 = eq64(v59, splat64(((9223372036854775808u64 as i64)) as u64));
			v65 = bic_r(v53, v64);
			v66 = any(&v65);
			if v66 {
				(v74, v75, v76, v77) = (v65, 0u32, splat(0u32 as u32), splat(v16 as u32));
				'l14: loop {
					'b20: {
						v78 = any(&v74);
						if v78 {
							'b21: {
								v84 = (v75 < 32u32);
								if v84 {
									v88 = bsl_r(v74, clt_r(v76, v77), splat(if v84 { u32::MAX } else { 0 }));
									v91 = v88;
									break 'b21;
								} else {
									v91 = splat(if v84 { u32::MAX } else { 0 });
									break 'b21;
								}
							}
							v92 = v91;
							v93 = and_r(v74, v92);
							v94 = any(&v93);
							if v94 {
								v97 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(add_r(v76, v77).0[r], vdupq_n_s32(-1))));
								v101 = ld_u64((0u64.wrapping_add((v5 as u64))) as *const u8, ix_on(v93, v97), 8);
								v103 = lt64s(v101, v59);
								v104 = and_r(v93, v103);
								v105 = bic_r(v93, v103);
								v107 = bsl_r(v104, add_r(v97, splat(1u32 as u32)), v76);
								v108 = bsl_r(v105, v97, v77);
								if v94 {
									v111 = v75.wrapping_add(1u32);
									(v74, v75, v76, v77) = (v93, v111, v107, v108);
									continue 'l14;
								} else {
									v80 = v107;
									break 'b20;
								}
							} else {
								v80 = v76;
								break 'b20;
							}
						} else {
							v80 = v76;
							break 'b20;
						}
					}
					v82 = bsl_r(v65, add_r(splat(v18 as u32), v80), splat(0u32 as u32));
					v71 = v82;
					break 'b15;
				}
			} else {
				v71 = splat(0u32 as u32);
				break 'b15;
			}
		}
		{ let v: R<1> = v71; for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v6 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r], v53.0[r]); } }
		return;
	} else {
		return;
	}
}

/// `clearBucketsBatchKernel`'s region 0 (Start) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5bd9099d57b1c5e5(cx: Cx, st: *mut u8) -> u32 {
	let mut v0: R<1>;
	let mut v1: u64;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v32: bool;
	let mut v34: u32;
	let mut v38: u32;
	let mut v43: u32;
	let mut v48: u32;
	let mut v62: R<1>;
	let mut v63: u32;
	let mut v52: u32;
	let mut v57: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v75: u32;
	let mut v73: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: u32;
	let mut v89: u32;
	let mut v93: bool;
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v109: u32;
	let mut v115: u32;
	let mut v116: u64;
	let mut v120: u64;
	let mut v122: u64;
	let mut v124: u32;
	let mut v128: u64;
	let mut v129: u64;
	let mut v131: u64;
	let mut v135: u64;
	let mut v137: u64;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v141: R<1>;
	let mut v144: u32;
	'b5: {
		v0 = R([vdupq_n_u32(u32::MAX); 1]);
		v1 = (*cx.argv.add(0) as u64);
		v2 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(10) as *const u32).read_unaligned();
		v25 = (((v1 as u64)) as *const u32).read_unaligned();
		v27 = (((v1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v29 = (((v1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v31 = (((v1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v32 = (v10 != 0);
		if v32 {
			v34 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v38 = (((v10.wrapping_add((((v11 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v34 >= v38)) {
				return 4294967295;
			} else {
				v43 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v48 = (((v10.wrapping_add((((v11.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v43 >= v48)) {
					return 4294967295;
				} else {
					v52 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v57 = (((v10.wrapping_add((((v11.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v52 >= v57)) {
						return 4294967295;
					} else {
						break 'b5;
					}
				}
			}
		} else {
			break 'b5;
		}
	}
	'b12: {
		v62 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
		v63 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
		if v32 {
			v69 = (((v10.wrapping_add((((v11.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v70 = (if (1u32 as usize) < 3 { cx.l.block[(1u32 as usize)] } else { 1 }) as u32;
			v71 = v69.wrapping_mul(v70);
			v75 = v71;
			break 'b12;
		} else {
			v73 = (if (1u32 as usize) < 3 { cx.l.groups[(1u32 as usize)].wrapping_mul(cx.l.block[(1u32 as usize)]) } else { 1 }) as u32;
			v75 = v73;
			break 'b12;
		}
	}
	v76 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
	if ((v76 >= v25)) {
		return 4294967295;
	} else {
		v80 = (v76 as u64);
		v81 = v80.wrapping_mul(28u64);
		v82 = v3.wrapping_add(v81);
		v84 = (((v82.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((v84 != 0u32)) {
			return 4294967295;
		} else {
			v89 = (((v82.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			if ((v89 == 0u32)) {
				return 4294967295;
			} else {
				'b21: {
					v93 = (v63 == 0u32);
					if v93 {
						v95 = ceq_r(v62, splat(0u32 as u32));
						v98 = v95;
						break 'b21;
					} else {
						v98 = splat(if v93 { u32::MAX } else { 0 });
						break 'b21;
					}
				}
				'b24: {
					v99 = v98;
					v100 = any(&v99);
					if v100 {
						(((v9.wrapping_add(v80.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
						break 'b24;
					} else {
						break 'b24;
					}
				}
				v109 = (((v5.wrapping_add(v80.wrapping_mul(4u64)) as u64)) as *const u32).read_unaligned();
				if ((v109 == 0u32)) {
					return 4294967295;
				} else {
					v115 = (((v2.wrapping_add(v81).wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v116 = (cx.fp as u64).wrapping_add(12032);
					core::ptr::write_bytes((v116 as u64) as *mut u8, 0, 12);
					core::ptr::write_bytes((v116 as u64) as *mut u8, 0, 8);
					(((v116 as u64)) as *mut i32).write_unaligned((0i64 as i32));
					v120 = (cx.fp as u64).wrapping_add(12036);
					(((v120 as u64)) as *mut i32).write_unaligned((0i64 as i32));
					v122 = (cx.fp as u64).wrapping_add(12040);
					(((v122 as u64)) as *mut i32).write_unaligned((0i64 as i32));
					v124 = v76.wrapping_mul(v29);
					v128 = v6.wrapping_add((((v124.wrapping_mul(v27) as u64)).wrapping_mul(12u64)));
					v129 = (v124 as u64);
					v131 = v7.wrapping_add(v129.wrapping_mul(12u64));
					v135 = v8.wrapping_add((((v124.wrapping_mul(v31) as u64)).wrapping_mul(4u64)));
					v137 = v4.wrapping_add(v129.wrapping_mul(2u64));
					v138 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v62.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32)))));
					v139 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v138.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32)))));
					v141 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v138, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))));
					if ((v63 < v109)) {
						v144 = v63;
						(st.add(560) as *mut u32).write_unaligned(v31);
						(st.add(576) as *mut u32).write_unaligned(v75);
						(st.add(592) as *mut u32).write_unaligned(v109);
						(st.add(608) as *mut u32).write_unaligned(v115);
						(st.add(624) as *mut u64).write_unaligned(v116);
						(st.add(640) as *mut u64).write_unaligned(v128);
						(st.add(656) as *mut u64).write_unaligned(v131);
						(st.add(672) as *mut u64).write_unaligned(v135);
						(st.add(688) as *mut u64).write_unaligned(v137);
						(st.add(704) as *mut R<1>).write_unaligned(v139);
						(st.add(768) as *mut R<1>).write_unaligned(v141);
						(st.add(832) as *mut u32).write_unaligned(v144);
						return 1;
					} else {
						return 4294967295;
					}
				}
			}
		}
	}
}

/// `decompressRowsKernel`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5c874a8da335510e(cx: Cx) {
	let mut v7: R<1>;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v27: f32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v34: u32;
	let mut v36: u16;
	let mut v38: u16;
	let mut v40: u32;
	let mut v42: i32;
	let mut v44: f32;
	let mut v46: u32;
	let mut v47: bool;
	let mut v49: u32;
	let mut v53: u32;
	let mut v58: u32;
	let mut v63: u32;
	let mut v77: R<1>;
	let mut v67: u32;
	let mut v72: u32;
	let mut v82: u32;
	let mut v83: u32;
	let mut v84: u32;
	let mut v88: u32;
	let mut v86: u32;
	let mut v89: i32;
	let mut v91: i32;
	let mut v93: u32;
	let mut v94: R<2>;
	let mut v96: R<1>;
	let mut v97: u32;
	let mut v100: u64;
	let mut v108: u64;
	let mut v102: R<1>;
	let mut v103: u32;
	let mut v106: u64;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v112: u32;
	let mut v115: u32;
	let mut v122: u32;
	let mut v117: R<1>;
	let mut v118: u32;
	let mut v120: u32;
	let mut v125: R<1>;
	let mut v126: u32;
	let mut v129: u32;
	let mut v136: u32;
	let mut v131: R<1>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v138: u64;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: u32;
	let mut v162: R<2>;
	let mut v164: i64;
	let mut v165: R<1>;
	let mut v167: R<2>;
	let mut v169: R<1>;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v197: R<2>;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v209: R<1>;
	let mut v210: R<2>;
	let mut v215: R<2>;
	let mut v213: R<2>;
	let mut v217: R<1>;
	let mut v218: u64;
	let mut v219: R<2>;
	let mut v222: R<1>;
	let mut v223: u32;
	let mut v225: u64;
	let mut v226: i32;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v239: R<1>;
	let mut v240: R<2>;
	let mut v247: R<2>;
	let mut v250: R<1>;
	let mut v252: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v263: R<1>;
	let mut v278: R<1>;
	let mut v284: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v267: u64;
	let mut v271: R<1>;
	let mut v273: f32;
	let mut v285: R<1>;
	let mut v288: R<2>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v296: R<1>;
	let mut v299: R<2>;
	let mut v303: R<1>;
	'b5: {
		v7 = R([vdupq_n_u32(u32::MAX); 1]);
		v8 = (*cx.argv.add(0) as u64);
		v9 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(6) as *const u32).read_unaligned();
		v27 = 0.0f32;
		v32 = 0u32;
		v33 = false;
		v34 = (((v8 as u64)) as *const u32).read_unaligned();
		v36 = (((v8.wrapping_add(4u64) as u64)) as *const u16).read_unaligned();
		v38 = (((v8.wrapping_add(6u64) as u64)) as *const u16).read_unaligned();
		v40 = (((v8.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v42 = (((v8.wrapping_add(12u64) as u64)) as *const i32).read_unaligned();
		v44 = (((v8.wrapping_add(16u64) as u64)) as *const f32).read_unaligned();
		v46 = (((v8.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v47 = (v13 != 0);
		if v47 {
			v49 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v53 = (((v13.wrapping_add((((v14 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v49 >= v53)) {
				return;
			} else {
				v58 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v63 = (((v13.wrapping_add((((v14.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v58 >= v63)) {
					return;
				} else {
					v67 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v72 = (((v13.wrapping_add((((v14.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v67 >= v72)) {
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
	'b12: {
		v77 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
		if v47 {
			v82 = (((v13.wrapping_add((((v14 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v83 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
			v84 = v82.wrapping_mul(v83);
			v88 = v84;
			break 'b12;
		} else {
			v86 = (if (0u32 as usize) < 3 { cx.l.groups[(0u32 as usize)].wrapping_mul(cx.l.block[(0u32 as usize)]) } else { 1 }) as u32;
			v88 = v86;
			break 'b12;
		}
	}
	'b15: {
		v89 = (v36 as i32);
		v91 = v89.wrapping_add(((v38 as i32)));
		v93 = (v91.wrapping_add((1i64 as i32)) as u32);
		v94 = fla((cx.fp as u64).wrapping_add(12288), 4);
		{ let v: R<1> = splat(v93 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64).wrapping_add(12288)) as *mut u32).add(16 * r), v.0[r]); } }
		v96 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(16 * r))));
		v97 = (((cx.fp as u64).wrapping_add(12288).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
		if ((v97 >= 64u32)) {
			v100 = ((-1i64 as i32) as u64);
			v108 = v100;
			break 'b15;
		} else {
			v102 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(16 * r))));
			v103 = (((cx.fp as u64).wrapping_add(12288).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
			v106 = 1u64.wrapping_shl(((v103 as u64)) as u32).wrapping_sub(1u64);
			v108 = v106;
			break 'b15;
		}
	}
	'b18: {
		v109 = (v38 as u32);
		{ let v: R<1> = splat(v109 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64).wrapping_add(12288)) as *mut u32).add(16 * r), v.0[r]); } }
		v111 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(16 * r))));
		v112 = (((cx.fp as u64).wrapping_add(12288).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
		if ((v112 >= 32u32)) {
			v115 = ((-1i64 as i32) as u32);
			v122 = v115;
			break 'b18;
		} else {
			v117 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(16 * r))));
			v118 = (((cx.fp as u64).wrapping_add(12288).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
			v120 = 1u32.wrapping_shl(v118 as u32).wrapping_sub(1u32);
			v122 = v120;
			break 'b18;
		}
	}
	'b21: {
		{ let v: R<1> = splat(((v36 as u32)) as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64).wrapping_add(12288)) as *mut u32).add(16 * r), v.0[r]); } }
		v125 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(16 * r))));
		v126 = (((cx.fp as u64).wrapping_add(12288).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
		if ((v126 >= 32u32)) {
			v129 = ((-1i64 as i32) as u32);
			v136 = v129;
			break 'b21;
		} else {
			v131 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(16 * r))));
			v132 = (((cx.fp as u64).wrapping_add(12288).wrapping_add(first(&v7) as u64 * 4)) as *const u32).read_unaligned();
			v134 = 1u32.wrapping_shl(v132 as u32).wrapping_sub(1u32);
			v136 = v134;
			break 'b21;
		}
	}
	v138 = 1u64.wrapping_shl(((v91 as u64)) as u32);
	(v140, v141, v142, v143, v144, v145, v146, v147) = (v7, v77, splat(v32 as u32), splat(v27.to_bits()), splat(if v33 { u32::MAX } else { 0 }), splat(v32 as u32), splat(v27.to_bits()), splat(if v33 { u32::MAX } else { 0 }));
	'l22: loop {
		v148 = any(&v140);
		if v148 {
			v151 = clt_r(v141, splat(v40 as u32));
			v152 = and_r(v140, v151);
			v153 = any(&v152);
			if v153 {
				'b29: {
					{ let p = ((cx.fp as u64).wrapping_add(12288)) as *mut u32; let v: R<1> = v141; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v152.0[r], v.0[r], o)); } }
					v157 = fla((cx.fp as u64).wrapping_add(12800), 4);
					{ let p = ((cx.fp as u64).wrapping_add(12800)) as *mut u32; let v: R<1> = splat(v34 as u32); for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v152.0[r], v.0[r], o)); } }
					v159 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(16 * r))));
					v160 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12800)) as *const u32).add(16 * r))));
					v161 = (((cx.fp as u64).wrapping_add(12800).wrapping_add(first(&v152) as u64 * 4)) as *const u32).read_unaligned();
					v162 = fla((cx.fp as u64).wrapping_add(17920), 4);
					{ let p = ((cx.fp as u64).wrapping_add(17920)) as *mut u32; let v: R<1> = v159; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v152.0[r], v.0[r], o)); } }
					v164 = (v93 as i64);
					v165 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(17920)) as *const u32).add(16 * r))));
					v167 = mul64(splat64(v164 as u64), cat_w(v165, R([vdupq_n_u32(0); 1])));
					v169 = lo::<1, 2>(sar64(v167, ((6i64 as i64) as u32) % 64));
					v173 = lo::<1, 2>(sub64(v167, cat_w(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v169.0[r], vdupq_n_s32((((6u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 1]))));
					v175 = cge_r(v169, splat(v161 as u32));
					v176 = and_r(v152, v175);
					v177 = bic_r(v152, v176);
					v178 = any(&v177);
					if v178 {
						v182 = min_r(splat(v93 as u32), sub_r(splat(64u32 as u32), v173));
						v183 = sub_r(splat(v93 as u32), v182);
						v187 = ld_u64((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v177, v169), 8);
						v189 = shrv64(v187, and_r(lo::<1, 2>(cat_w(v173, R([vdupq_n_u32(0); 1]))), splat(63)));
						v191 = cgt_r(v183, splat(0u32 as u32));
						v192 = and_r(v177, v191);
						v193 = add_r(v169, splat(1u32 as u32));
						v197 = ld_u64(base_on(&v192, 0u64.wrapping_add((v9 as u64))), ix_on(v192, v193), 8);
						v203 = bsl_w(v177, and_r(bsl_w(v192, orr_r(v189, shlv64(v197, and_r(lo::<1, 2>(cat_w(v182, R([vdupq_n_u32(0); 1]))), splat(63)))), v189), splat64(v108 as u64)), splat64(0u64 as u64));
						v206 = v203;
						break 'b29;
					} else {
						v206 = splat64(0u64 as u64);
						break 'b29;
					}
				}
				'b32: {
					if ((v109 == 0u32)) {
						v209 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(16 * r))));
						v210 = cat_w(v209, R([vdupq_n_u32(0); 1]));
						v215 = v210;
						break 'b32;
					} else {
						v213 = and_r(v206, splat64(((v122 as u64)) as u64));
						v215 = v213;
						break 'b32;
					}
				}
				'b35: {
					v217 = bsl_r(v152, (lo::<1, 2>(v215)), v142);
					v218 = (v38 as u64);
					v219 = shr64(v206, (v218 as u32) % 64);
					v222 = lo::<1, 2>(and_r(v219, splat64(((v136 as u64)) as u64)));
					v223 = (v42 as u32);
					{ let p = ((cx.fp as u64).wrapping_add(17920)) as *mut u32; let v: R<1> = splat(v44.to_bits()); for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v152.0[r], v.0[r], o)); } }
					v225 = (v10 as u64);
					v226 = (v223 as i32);
					if ((v226 == (0i64 as i32))) {
						v229 = { let w0 = words1(v222); regs1(core::array::from_fn(|j| (((w0[j] as u32)) as f32).to_bits())) };
						v230 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(17920)) as *const u32).add(16 * r))));
						v231 = R(core::array::from_fn::<_, 1, _>(|r| vfmulq_f32_bits(v229.0[r], v230.0[r])));
						v235 = v231;
						break 'b35;
					} else {
						if ((v226 == (2i64 as i32))) {
							v263 = v222;
							v235 = v263;
							break 'b35;
						} else {
							if ((v226 == (1i64 as i32))) {
								v267 = (v225 as u64);
								v271 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v267 as u64))) as *const u32, v222.0[r], v152.0[r])));
								v235 = v271;
								break 'b35;
							} else {
								v273 = f32::from_bits(2139095040u32 as u32);
								v235 = splat(v273.to_bits());
								break 'b35;
							}
						}
					}
				}
				'b42: {
					v236 = bsl_r(v152, v235, v143);
					v239 = bsl_r(v152, ne64(and_r(v206, splat64(v138 as u64)), splat64(0u64 as u64)), v144);
					v240 = fla((cx.fp as u64).wrapping_add(16896), 12);
					{ let i = words1(iota(0)); stj_u32(v152, v217, |j| (((cx.fp as u64).wrapping_add(16896).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
					{ let i = words1(iota(0)); stj_u32(v152, v236, |j| (((cx.fp as u64).wrapping_add(16896).wrapping_add(4u64)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
					{ let i = words1(iota(0)); stj_u8(v152, and_r(v239, splat(1)), |j| (((cx.fp as u64).wrapping_add(16896).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 12)) as *mut u8); }
					v247 = fla((cx.fp as u64).wrapping_add(11008), 12);
					cpyb((cx.fp as u64).wrapping_add(11008), (cx.fp as u64).wrapping_add(16896), &v152, 12);
					v250 = ld_u32(((cx.fp as u64).wrapping_add(11008).wrapping_add(0u64)) as *const u8, iota(0), 12);
					v252 = ld_u32(((cx.fp as u64).wrapping_add(11008).wrapping_add(4u64)) as *const u8, iota(0), 12);
					v254 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(11008).wrapping_add(8u64)) as *const u8, iota(0), 12), R([vdupq_n_u32(0); 1]));
					v255 = bsl_r(v152, v250, v145);
					v256 = bsl_r(v152, v252, v146);
					v257 = bsl_r(v152, v254, v147);
					if ((v46 != 0u32)) {
						v278 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v11 as u64))) as *const u32, v255.0[r], v152.0[r])));
						v284 = v278;
						break 'b42;
					} else {
						v280 = v257;
						v281 = bic_r(v152, v280);
						v282 = bsl_r(v281, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(1065353216u32).to_bits()));
						v284 = v282;
						break 'b42;
					}
				}
				v285 = mul_r(splat(2u32 as u32), v141);
				v288 = add64(splat64(v12 as u64), mul64(cat_w(v285, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				{ let p = ((cx.fp as u64).wrapping_add(12288)) as *mut u32; let v: R<1> = ({ let w0 = words1(v256); regs1(core::array::from_fn(|j| (-(f32::from_bits(w0[j] as u32))).to_bits())) }); for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v152.0[r], v.0[r], o)); } }
				{ let p = ((cx.fp as u64).wrapping_add(12800)) as *mut u32; let v: R<1> = v256; for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v152.0[r], v.0[r], o)); } }
				v292 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12288)) as *const u32).add(16 * r))));
				v293 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12800)) as *const u32).add(16 * r))));
				v294 = R(core::array::from_fn::<_, 1, _>(|r| vfmaq_f32_bits(v292.0[r], v284.0[r], v293.0[r])));
				{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v294, v285, v152); for r in 0..1 { scatter_u32((0u64.wrapping_add((v12 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
				v296 = add_r(v285, splat(1u32 as u32));
				v299 = add64(splat64(v12 as u64), mul64(cat_w(v296, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				{ let (v, ix, km): (R<1>, R<1>, R<1>) = (R(core::array::from_fn::<_, 1, _>(|r| vfmulq_f32_bits(v256.0[r], v284.0[r]))), v296, v152); for r in 0..1 { scatter_u32((0u64.wrapping_add((v12 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
				if v153 {
					v303 = add_r(v141, splat(v88 as u32));
					(v140, v141, v142, v143, v144, v145, v146, v147) = (v152, v303, v217, v236, v239, v255, v256, v257);
					continue 'l22;
				} else {
					return;
				}
			} else {
				return;
			}
		} else {
			return;
		}
	}
}

/// `predictForestKernel`'s region 1 (Split(648, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i601f767b1f1248d3(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v13: R<1>;
	let mut v66: u32;
	let mut v105: u32;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v23: u64;
	let mut v24: u64;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v656: bool;
	let mut v658: R<1>;
	let mut v663: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v672: u32;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v692: R<1>;
	let mut v697: R<1>;
	let mut v677: R<1>;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v708: u32;
	v23 = (*cx.argv.add(9) as *const u64).read_unaligned();
	v24 = (*cx.argv.add(10) as *const u64).read_unaligned();
	v13 = (st.add(16) as *const R<1>).read_unaligned();
	v66 = (st.add(80) as *const u32).read_unaligned();
	v105 = (st.add(96) as *const u32).read_unaligned();
	v107 = (st.add(112) as *const R<1>).read_unaligned();
	v108 = (st.add(176) as *const R<1>).read_unaligned();
	v116 = (st.add(240) as *const R<1>).read_unaligned();
	v117 = (st.add(304) as *const R<1>).read_unaligned();
	v119 = (st.add(368) as *const R<1>).read_unaligned();
	v120 = (st.add(432) as *const bool).read_unaligned();
	v126 = (st.add(448) as *const R<1>).read_unaligned();
	v127 = (st.add(512) as *const R<1>).read_unaligned();
	if ((v66 == 1u32)) {
		if v120 {
			v658 = mul_r(splat(2u32 as u32), v116);
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v126, v658, v119); for r in 0..1 { scatter_u32((0u64.wrapping_add((v23 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v663 = add_r(v658, splat(1u32 as u32));
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v127, v663, v119); for r in 0..1 { scatter_u32((0u64.wrapping_add((v23 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			return 4294967295;
		} else {
			return 4294967295;
		}
	} else {
		v654 = and_r(v117, ceq_r(v108, splat(0u32 as u32)));
		v655 = and_r(v13, v654);
		v656 = any(&v655);
		if v656 {
			'b11: {
				if v656 {
					if ((0u32 < v66)) {
						(v672, v673, v674) = (0u32, splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						'l12: loop {
							v677 = mul_r(splat(2u32 as u32), add_r(splat(v672.wrapping_mul(v105) as u32), v107));
							v681 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v24 as u64))) as *const u32, v677.0[r], v655.0[r])));
							v682 = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v673.0[r], v681.0[r])));
							v683 = add_r(v677, splat(1u32 as u32));
							v687 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v24 as u64))) as *const u32, v683.0[r], v655.0[r])));
							v688 = R(core::array::from_fn::<_, 1, _>(|r| vfaddq_f32_bits(v674.0[r], v687.0[r])));
							if v656 {
								v708 = v672.wrapping_add(1u32);
								if v656 {
									if ((v708 < v66)) {
										(v672, v673, v674) = (v708, v682, v688);
										continue 'l12;
									} else {
										(v690, v691) = (v682, v688);
										break 'b11;
									}
								} else {
									(v690, v691) = (v682, v688);
									break 'b11;
								}
							} else {
								(v690, v691) = (v682, v688);
								break 'b11;
							}
						}
					} else {
						(v690, v691) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
						break 'b11;
					}
				} else {
					(v690, v691) = (splat(f32::from_bits(0u32).to_bits()), splat(f32::from_bits(0u32).to_bits()));
					break 'b11;
				}
			}
			v692 = mul_r(splat(2u32 as u32), v116);
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v690, v692, v655); for r in 0..1 { scatter_u32((0u64.wrapping_add((v23 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v697 = add_r(v692, splat(1u32 as u32));
			{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v691, v697, v655); for r in 0..1 { scatter_u32((0u64.wrapping_add((v23 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			return 4294967295;
		} else {
			return 4294967295;
		}
	}
}

/// `rowBucketOf`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c67d232c0444193(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: u64, a4: u64, a5: R<1>) -> R<1> {
	let mut v10: R<1>;
	let mut v18: R<1>;
	let mut v19: u32;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v99: R<2>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: i64;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v110: R<2>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v116: R<2>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v127: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v142: R<1>;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v139: R<1>;
	let mut v146: bool;
	let mut v140: R<1>;
	let mut v152: bool;
	let mut v148: R<1>;
	let mut v156: R<1>;
	let mut v159: R<1>;
	let mut v150: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v165: R<1>;
	let mut v166: R<2>;
	let mut v170: R<2>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v181: u32;
	'b3: {
		v10 = k;
		v18 = R([vdupq_n_u32(0); 1]);
		v19 = 0u32;
		v27 = lda_u32(add64(a0, splat64(0u64 as u64)), v10);
		v29 = ceq_r(v27, splat(2u32 as u32));
		v30 = and_r(v10, v29);
		v31 = any(&v30);
		if v31 {
			v34 = lda_u32(add64(a0, splat64(8u64 as u64)), v30);
			v35 = add_r(v34, a5);
			v39 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a2 as u64))) as *const u32, v35.0[r], v30.0[r])));
			v41 = lda_u32(add64(a0, splat64(12u64 as u64)), v30);
			v43 = clt_r(v39, v41);
			v44 = bic_r(v30, v43);
			v46 = lda_u32(add64(a0, splat64(24u64 as u64)), v44);
			v47 = bsl_r(v44, v46, v39);
			(v50, v51) = (v30, v47);
			break 'b3;
		} else {
			(v50, v51) = (v18, splat(v19 as u32));
			break 'b3;
		}
	}
	'b8: {
		v52 = bic_r(v10, v50);
		v53 = any(&v52);
		if v53 {
			'b9: {
				v56 = ceq_r(v27, splat(1u32 as u32));
				v57 = and_r(v52, v56);
				v58 = any(&v57);
				if v58 {
					v64 = lda_u32(add64(a0, splat64(8u64 as u64)), v57);
					v65 = add_r(v64, a5);
					v69 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a2 as u64))) as *const u32, v65.0[r], v57.0[r])));
					v71 = lda_u32(add64(a0, splat64(16u64 as u64)), v57);
					v72 = add64(a0, splat64(12u64 as u64));
					v73 = lda_u32(v72, v57);
					v75 = clt_r(v69, v73);
					v76 = bic_r(v57, v75);
					v77 = lda_u32(v72, v76);
					v79 = add_r(v71, bsl_r(v76, v77, v69));
					v83 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((a4 as u64))) as *const u32, v79.0[r], v57.0[r])));
					v84 = bsl_r(v57, v83, v51);
					v85 = orr_r(v50, v57);
					(v88, v89) = (v85, v84);
					break 'b9;
				} else {
					(v88, v89) = (v50, v51);
					break 'b9;
				}
			}
			v90 = bic_r(v52, v88);
			v91 = any(&v90);
			if v91 {
				'b15: {
					v94 = lda_u32(add64(a0, splat64(8u64 as u64)), v90);
					v95 = add_r(v94, a5);
					v99 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v90, v95), 8);
					v102 = lt64(splat64(9218868437227405312u64 as u64), and_r(v99, splat64(9223372036854775807u64 as u64)));
					v103 = and_r(v90, v102);
					v104 = (9223372036854775808u64 as i64);
					v105 = bic_r(v90, v103);
					v107 = eq64(v99, splat64(9223372036854775808u64 as u64));
					v108 = and_r(v105, v107);
					v110 = bsl_w(v108, splat64(0u64 as u64), v99);
					v112 = lt64s(v110, splat64((0i64 as i64) as u64));
					v113 = bic_r(v105, v112);
					v116 = bsl_w(v105, bsl_w(v113, v110, eor_r(v110, splat64((9223372036854775807i64 as i64) as u64))), splat64(v104 as u64));
					v118 = eq64(v116, splat64(v104 as u64));
					v119 = and_r(v90, v118);
					v120 = bic_r(v90, v118);
					v122 = lda_u32(add64(a0, splat64(24u64 as u64)), v119);
					v123 = any(&v120);
					if v123 {
						v127 = lda_u32(add64(a0, splat64(16u64 as u64)), v120);
						v130 = add64(splat64(a3 as u64), mul64(cat_w(v127, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64)));
						v132 = lda_u32(add64(a0, splat64(12u64 as u64)), v120);
						v134 = lda_u32(add64(a0, splat64(20u64 as u64)), v120);
						v135 = v116;
						v136 = v130;
						(v142, v143, v144, v145) = (v120, 0u32, splat(0u32 as u32), v132);
						'l14: loop {
							'b20: {
								v146 = any(&v142);
								if v146 {
									'b21: {
										v152 = (v143 < 32u32);
										if v152 {
											v156 = bsl_r(v142, clt_r(v144, v145), splat(if v152 { u32::MAX } else { 0 }));
											v159 = v156;
											break 'b21;
										} else {
											v159 = splat(if v152 { u32::MAX } else { 0 });
											break 'b21;
										}
									}
									v160 = v159;
									v161 = and_r(v142, v160);
									v162 = any(&v161);
									if v162 {
										v165 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(add_r(v144, v145).0[r], vdupq_n_s32(-1))));
										v166 = v136;
										v170 = lda_u64(add64(v166, mul64(cat_w(v165, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64))), v161);
										v173 = lt64s(v170, v135);
										v174 = and_r(v161, v173);
										v175 = bic_r(v161, v173);
										v177 = bsl_r(v174, add_r(v165, splat(1u32 as u32)), v144);
										v178 = bsl_r(v175, v165, v145);
										if v162 {
											v181 = v143.wrapping_add(1u32);
											(v142, v143, v144, v145) = (v161, v181, v177, v178);
											continue 'l14;
										} else {
											v148 = v177;
											break 'b20;
										}
									} else {
										v148 = v144;
										break 'b20;
									}
								} else {
									v148 = v144;
									break 'b20;
								}
							}
							v150 = bsl_r(v120, add_r(v134, v148), v122);
							v139 = v150;
							break 'b15;
						}
					} else {
						v139 = v122;
						break 'b15;
					}
				}
				v140 = bsl_r(v90, v139, v89);
				v61 = v140;
				break 'b8;
			} else {
				v61 = v89;
				break 'b8;
			}
		} else {
			v61 = v51;
			break 'b8;
		}
	}
	return v61;
}

/// `updatePartitionNumbersBatchKernel`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6d68c9649ef66747(cx: Cx) {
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
	let mut v19: u32;
	let mut v39: i32;
	let mut v41: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: bool;
	let mut v50: u32;
	let mut v54: u32;
	let mut v59: u32;
	let mut v64: u32;
	let mut v78: R<1>;
	let mut v68: u32;
	let mut v73: u32;
	let mut v83: u32;
	let mut v84: u32;
	let mut v85: u32;
	let mut v89: u32;
	let mut v87: u32;
	let mut v90: R<1>;
	let mut v91: u32;
	let mut v92: R<1>;
	let mut v96: u64;
	let mut v97: u64;
	let mut v98: u64;
	let mut v100: u32;
	let mut v105: u32;
	let mut v109: u64;
	let mut v110: u32;
	let mut v112: u16;
	let mut v114: u16;
	let mut v115: u32;
	let mut v117: u32;
	let mut v121: u64;
	let mut v125: u64;
	let mut v127: u64;
	let mut v131: u64;
	let mut v133: u64;
	let mut v134: u64;
	let mut v136: u32;
	let mut v139: u64;
	let mut v141: u64;
	let mut v146: u64;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v151: u32;
	let mut v152: u32;
	let mut v155: u32;
	let mut v157: bool;
	let mut v168: u32;
	let mut v177: u32;
	let mut v178: u32;
	let mut v180: u32;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v188: R<2>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v161: u32;
	let mut v194: R<1>;
	let mut v217: R<1>;
	let mut v196: R<1>;
	let mut v200: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v208: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v215: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: u16;
	let mut v221: i32;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v229: R<2>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<2>;
	let mut v235: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v245: R<1>;
	let mut v259: R<2>;
	let mut v261: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v266: R<2>;
	let mut v268: R<1>;
	let mut v270: R<1>;
	let mut v273: R<2>;
	let mut v275: R<1>;
	let mut v277: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v246: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v295: R<1>;
	let mut v308: R<1>;
	let mut v312: R<2>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v321: R<1>;
	let mut v328: R<1>;
	let mut v331: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v305: R<1>;
	let mut v342: R<1>;
	let mut v343: u32;
	let mut v344: u32;
	let mut v345: R<1>;
	let mut v346: u32;
	let mut v347: u32;
	let mut v349: u32;
	let mut v335: R<1>;
	let mut v353: R<1>;
	let mut v354: bool;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v361: R<1>;
	let mut v404: u32;
	let mut v362: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: bool;
	let mut v408: bool;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<2>;
	let mut v377: R<2>;
	let mut v379: R<2>;
	let mut v381: R<2>;
	let mut v383: R<1>;
	let mut v387: R<1>;
	let mut v389: R<2>;
	let mut v390: R<1>;
	let mut v394: R<1>;
	let mut v397: R<1>;
	let mut v410: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: bool;
	let mut v420: u64;
	let mut v424: R<1>;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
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
		v19 = (*cx.argv.add(17) as *const u32).read_unaligned();
		v39 = 0i32;
		v41 = (((v2 as u64)) as *const u32).read_unaligned();
		v43 = (((v2.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v45 = (((v2.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v47 = (((v2.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v48 = (v18 != 0);
		if v48 {
			v50 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v54 = (((v18.wrapping_add((((v19 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v50 >= v54)) {
				return;
			} else {
				v59 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v64 = (((v18.wrapping_add((((v19.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v59 >= v64)) {
					return;
				} else {
					v68 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v73 = (((v18.wrapping_add((((v19.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v68 >= v73)) {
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
	'b12: {
		v78 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
		if v48 {
			v83 = (((v18.wrapping_add((((v19 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v84 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
			v85 = v83.wrapping_mul(v84);
			v89 = v85;
			break 'b12;
		} else {
			v87 = (if (0u32 as usize) < 3 { cx.l.groups[(0u32 as usize)].wrapping_mul(cx.l.block[(0u32 as usize)]) } else { 1 }) as u32;
			v89 = v87;
			break 'b12;
		}
	}
	v90 = iota(cx.lid0);
	v91 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
	v92 = and_r(v90, splat(0xffff));
	if ((v91 >= v41)) {
		return;
	} else {
		v96 = (v91 as u64);
		v97 = v96.wrapping_mul(28u64);
		v98 = v4.wrapping_add(v97);
		v100 = (((v98.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((v100 != 0u32)) {
			return;
		} else {
			v105 = (((v98.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			if ((v105 == 0u32)) {
				return;
			} else {
				v109 = v3.wrapping_add(v97);
				v110 = (((v98 as u64)) as *const u32).read_unaligned();
				v112 = (v110.wrapping_sub(1u32) as u16);
				v114 = (((v109.wrapping_add(18u64) as u64)) as *const u16).read_unaligned();
				v115 = (v114 as u32);
				v117 = v43.checked_div(2u32).unwrap_or(0).wrapping_add(2u32);
				v121 = v5.wrapping_add((((v91.wrapping_mul(v43) as u64)).wrapping_mul(2u64)));
				v125 = v6.wrapping_add((((v91.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
				v127 = v7.wrapping_add(v96.wrapping_mul(4u64));
				v131 = v8.wrapping_add((((v91.wrapping_mul(v117) as u64)).wrapping_mul(16u64)));
				v133 = (v91.wrapping_mul(v45) as u64);
				v134 = v9.wrapping_add(v133);
				v136 = (((v98.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v139 = v10.wrapping_add((((v136 as u64)).wrapping_mul(40u64)));
				v141 = v12.wrapping_add(v133.wrapping_mul(8u64));
				v146 = v17.wrapping_add((((v115.wrapping_mul(v43).wrapping_mul(2u32) as u64)).wrapping_mul(4u64)));
				v148 = splat(words1(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v78.0[r], vdupq_n_s32(-4)))))[0]);
				v149 = v89.checked_div(16u32).unwrap_or(0);
				v151 = v43.wrapping_add(31u32).wrapping_shr(5u32 as u32);
				v152 = (words1(v148)[first(&v1) & 15] as u32);
				if ((v152 < v151)) {
					v155 = v152;
					'l21: loop {
						'b27: {
							'b26: {
								v157 = (((v112 as u32)) != 0u32);
								if v157 {
									v168 = (((v125.wrapping_add((((v155.wrapping_shr(5u32 as u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
									if ((((v168.wrapping_shr(((v155 & 31u32)) as u32) & 1u32)) == 0u32)) {
										break 'b27;
									} else {
										(v177, v178) = (0u32, 0u32);
										break 'b26;
									}
								} else {
									(v177, v178) = (0u32, 0u32);
									break 'b26;
								}
							}
							'l26: loop {
								'b32: {
									v180 = v155.wrapping_mul(32u32).wrapping_add(v177);
									v181 = v92;
									v182 = add_r(splat(v180 as u32), v181);
									v183 = clt_r(v182, splat(v43 as u32));
									v184 = v183;
									v185 = bic_r(v1, v184);
									v188 = add64(splat64(v121 as u64), mul64(cat_w(v182, R([vdupq_n_u32(0); 1])), splat64(2u64 as u64)));
									v189 = ld_i16(base_on(&v184, 0u64.wrapping_add((v121 as u64))), ix_on(v184, v182), 2);
									v192 = and_r(bsl_r(v185, splat(0u32 as u32), v189), splat(0xffff));
									if v157 {
										v194 = v192;
										v217 = v194;
										break 'b32;
									} else {
										v196 = mul_r(splat(2u32 as u32), v182);
										v200 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v146 as u64))) as *const u32, v196.0[r], v184.0[r])));
										v202 = and_r(v183, ({ let w0 = words1(v200); let w1 = words1(splat(f32::from_bits(0u32).to_bits())); regs1(core::array::from_fn(|j| (if ((f32::from_bits(w0[j] as u32)) == (f32::from_bits(w1[j] as u32))) { u32::MAX } else { 0 }))) }));
										v203 = v202;
										v204 = add_r(v196, splat(1u32 as u32));
										v208 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v146 as u64))) as *const u32, v204.0[r], v203.0[r])));
										v211 = and_r(v202, ({ let w0 = words1(v208); let w1 = words1(splat(f32::from_bits(0u32).to_bits())); regs1(core::array::from_fn(|j| (if ((f32::from_bits(w0[j] as u32)) == (f32::from_bits(w1[j] as u32))) { u32::MAX } else { 0 }))) }));
										v212 = bic_r(v1, v211);
										v215 = bsl_r(v212, splat(0u32 as u32), splat((((((-1i64 as i32) as u16)) as u32)) as u32));
										v217 = v215;
										break 'b32;
									}
								}
								'b37: {
									v218 = and_r(v217, splat(0xffff));
									v219 = v218;
									v220 = ((-1i64 as i32) as u16);
									v221 = (v220 as i32);
									v224 = and_r(v183, cne_r(v219, splat(v221 as u32)));
									v225 = any(&v224);
									if v225 {
										v229 = add64(splat64(v141 as u64), mul64(cat_w(v218, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64)));
										v230 = ld_u32((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v224, v218), 8);
										v231 = ceq_r(v230, splat((-1i64 as i32) as u32));
										v232 = v231;
										v233 = bic_r(v224, v232);
										v234 = add64(v229, splat64(4u64 as u64));
										v235 = ld_u32(base_on(&v233, 0u64.wrapping_add((v141 as u64)).wrapping_add(4u64)), ix_on(v233, v218), 8);
										v238 = orr_r(v231, ceq_r(v235, splat((-1i64 as i32) as u32)));
										v239 = and_r(v224, v238);
										v240 = bic_r(v224, v238);
										v241 = bsl_r(v239, splat(v220 as u32), v218);
										v242 = any(&v240);
										if v242 {
											'b44: {
												v259 = add64(splat64(v139 as u64), mul64(cat_w(v241, R([vdupq_n_u32(0); 1])), splat64(40u64 as u64)));
												v261 = ld_i16((0u64.wrapping_add((v139 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v240, v241), 40);
												v263 = ld_i16((0u64.wrapping_add((v139 as u64)).wrapping_add(6u64)) as *const u8, ix_on(v240, v241), 40);
												v264 = and_r(v263, splat(0xffff));
												v266 = mul64(sx64(v261), splat64(4u64 as u64));
												v268 = lda_u32(add64(splat64(v16 as u64), v266), v240);
												v270 = lda_u32(add64(splat64(v14 as u64), v266), v240);
												v273 = add64(splat64(v13 as u64), mul64(cat_w(v270, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v275 = lda_u32(add64(splat64(v15 as u64), v266), v240);
												v277 = i445bf51bda385124(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v240, v273, and_r(v275, splat(0xffff)), v182);
												v279 = ceq_r(v268, splat(1u32 as u32));
												v280 = bic_r(v240, v279);
												v281 = v277;
												v282 = v264;
												v284 = and_r(R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v281.0[r]), vreinterpretq_s32_u32(v282.0[r])))), splat(1));
												v285 = any(&v280);
												if v285 {
													'b46: {
														v289 = ceq_r(v268, splat(2u32 as u32));
														v290 = and_r(v280, v289);
														v291 = bic_r(v280, v289);
														v292 = any(&v290);
														if v292 {
															v308 = ld_u32((0u64.wrapping_add((v139 as u64)).wrapping_add(36u64)) as *const u8, ix_on(v290, v241), 40);
															v312 = add64(splat64(v11 as u64), mul64(cat_w(mul_r(v308, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v313 = v277;
															v314 = clt_r(v313, splat(512u32 as u32));
															v315 = v314;
															v316 = and_r(v290, v315);
															v321 = lda_u32(add64(v312, mul64(cat_w(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v313.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v316);
															v328 = and_r(ceq_r(and_r(v314, cne_r(and_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v321.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(and_r(v313, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32))), R([vdupq_n_u32(0); 1])), splat(1));
															v331 = v328;
															break 'b46;
														} else {
															v331 = splat(v39 as u32);
															break 'b46;
														}
													}
													v335 = bsl_r(v280, bsl_r(v291, and_r(cne_r(v281, v282), splat(1)), v331), v284);
													v295 = v335;
													break 'b44;
												} else {
													v295 = v284;
													break 'b44;
												}
											}
											v298 = cne_r(and_r(v295, splat(0xffff)), R([vdupq_n_u32(0); 1]));
											v299 = and_r(v240, v298);
											v300 = bic_r(v240, v298);
											v301 = ld_u32(base_on(&v299, 0u64.wrapping_add((v141 as u64)).wrapping_add(4u64)), ix_on(v299, v218), 8);
											v302 = ld_u32(base_on(&v300, 0u64.wrapping_add((v141 as u64))), ix_on(v300, v218), 8);
											v305 = bsl_r(v240, and_r(bsl_r(v300, v302, v301), splat(0xffff)), v241);
											v245 = v305;
											break 'b37;
										} else {
											v245 = v241;
											break 'b37;
										}
									} else {
										v245 = v218;
										break 'b37;
									}
								}
								'b45: {
									v246 = v245;
									v248 = and_r(v183, cne_r(v246, v219));
									v249 = cne_r(v246, splat(v221 as u32));
									v250 = and_r(v248, v249);
									v254 = and_r(v183, cne_r(v246, v192));
									v255 = any(&v254);
									if v255 {
										{ let i = words1(v182); stj_u16(v254, R(core::array::from_fn::<_, 1, _>(|r| vreinterpretq_u32_s32(vshrq_n_s32::<16>(vreinterpretq_s32_u32(vshlq_n_u32::<16>(v245.0[r])))))), |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 2)) as *mut u8); }
										break 'b45;
									} else {
										break 'b45;
									}
								}
								'b51: {
									v342 = and_r(v183, v249);
									v343 = bits(&v342) as u32;
									v344 = (v178 | v343);
									v345 = v250;
									v346 = bits(&v345) as u32;
									v347 = (v346.count_ones() as u32);
									v349 = (((v347 as u16)) as u32);
									if ((v349 != 0u32)) {
										'b52: {
											v353 = ceq_r(v181, splat(0u32 as u32));
											v354 = any(&v353);
											if v354 {
												v357 = { let b = bits(&v353); let x = (v349 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v127 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
												v358 = bsl_r(v353, v357, splat(0u32 as u32));
												v361 = v358;
												break 'b52;
											} else {
												v361 = splat(0u32 as u32);
												break 'b52;
											}
										}
										v362 = splat(words1(v361)[0]);
										v366 = R(core::array::from_fn::<_, 1, _>(|r| vpopcntq_u32(and_r(splat(v346 as u32), sub_r(R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v181.0[r], vdupq_n_u32(31)))))), splat(1u32 as u32))).0[r])));
										v367 = and_r(v366, splat(0xffff));
										v368 = any(&v345);
										if v368 {
											v372 = ld_u8((0u64.wrapping_add((v134 as u64))) as *const u8, ix_on(v345, v245), 1);
											v373 = v372;
											v374 = fla((cx.fp as u64).wrapping_add(26368), 16);
											zrob((cx.fp as u64).wrapping_add(26368), &v345, 16);
											{ let i = words1(iota(0)); stj_u32(v345, v182, |j| (((cx.fp as u64).wrapping_add(26368)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v377 = fla((cx.fp as u64).wrapping_add(26372), 16);
											{ let i = words1(iota(0)); stj_u16(v345, v245, |j| (((cx.fp as u64).wrapping_add(26372)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v379 = fla((cx.fp as u64).wrapping_add(26374), 16);
											{ let i = words1(iota(0)); stj_u16(v345, v373, |j| (((cx.fp as u64).wrapping_add(26374)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v381 = fla((cx.fp as u64).wrapping_add(26376), 16);
											zro(at((cx.fp as u64).wrapping_add(26376), iota(0), 16), &v345, 8);
											v383 = mul_r(splat(2u32 as u32), v182);
											v387 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v146 as u64))) as *const u32, v383.0[r], v345.0[r])));
											{ let i = words1(iota(0)); stj_u32(v345, v387, |j| (((cx.fp as u64).wrapping_add(26376)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v389 = fla((cx.fp as u64).wrapping_add(26380), 16);
											v390 = add_r(v383, splat(1u32 as u32));
											v394 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v146 as u64))) as *const u32, v390.0[r], v345.0[r])));
											{ let i = words1(iota(0)); stj_u32(v345, v394, |j| (((cx.fp as u64).wrapping_add(26380)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v397 = add_r(v362, v367);
											cpy(at(0u64.wrapping_add((v131 as u64)), v397, 16), at((cx.fp as u64).wrapping_add(26368), iota(0), 16), &v345, 16);
											break 'b51;
										} else {
											break 'b51;
										}
									} else {
										break 'b51;
									}
								}
								v404 = v177.wrapping_add(16u32);
								if ((v404 < 32u32)) {
									(v177, v178) = (v404, v344);
									continue 'l26;
								} else {
									'b59: {
										v408 = (v344 == 0u32);
										if v408 {
											v410 = ceq_r(v181, splat(0u32 as u32));
											v413 = v410;
											break 'b59;
										} else {
											v413 = splat(if v408 { u32::MAX } else { 0 });
											break 'b59;
										}
									}
									v414 = v413;
									v415 = any(&v414);
									if v415 {
										v420 = v125.wrapping_add((((v155.wrapping_shr(5u32 as u32) as u64)).wrapping_mul(4u64)));
										{ let b = bits(&v414); let xs = words1(splat(((!1u32.wrapping_shl(((v155 & 31u32)) as u32))) as u32)); let mut t = u32::MAX; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r & x; } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v420 as u64) as *mut u32).fetch_and(t, Relaxed) }; }
										break 'b27;
									} else {
										break 'b27;
									}
								}
							}
						}
						v161 = v155.wrapping_add(v149);
						if ((v161 < v151)) {
							v155 = v161;
							continue 'l21;
						} else {
							return;
						}
					}
				} else {
					return;
				}
			}
		}
	}
}

/// `clearBucketsBatchKernel`'s region 0 (Start) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6e238ea6b5521a7d(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v0: R<1>;
	let mut v1: u64;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v32: bool;
	let mut v34: u32;
	let mut v38: u32;
	let mut v43: u32;
	let mut v48: u32;
	let mut v62: R<1>;
	let mut v63: u32;
	let mut v52: u32;
	let mut v57: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v75: u32;
	let mut v73: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: u32;
	let mut v89: u32;
	let mut v93: bool;
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v110: u32;
	let mut v116: u32;
	let mut v117: u64;
	let mut v121: u64;
	let mut v123: u64;
	let mut v125: u32;
	let mut v129: u64;
	let mut v130: u64;
	let mut v132: u64;
	let mut v136: u64;
	let mut v138: u64;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v145: u32;
	'b5: {
		v0 = k;
		v1 = (*cx.argv.add(0) as u64);
		v2 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(10) as *const u32).read_unaligned();
		v25 = (((v1 as u64)) as *const u32).read_unaligned();
		v27 = (((v1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v29 = (((v1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v31 = (((v1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v32 = (v10 != 0);
		if v32 {
			v34 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v38 = (((v10.wrapping_add((((v11 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v34 >= v38)) {
				return 4294967295;
			} else {
				v43 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v48 = (((v10.wrapping_add((((v11.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v43 >= v48)) {
					return 4294967295;
				} else {
					v52 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v57 = (((v10.wrapping_add((((v11.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v52 >= v57)) {
						return 4294967295;
					} else {
						break 'b5;
					}
				}
			}
		} else {
			break 'b5;
		}
	}
	'b12: {
		v62 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
		v63 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
		if v32 {
			v69 = (((v10.wrapping_add((((v11.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v70 = (if (1u32 as usize) < 3 { cx.l.block[(1u32 as usize)] } else { 1 }) as u32;
			v71 = v69.wrapping_mul(v70);
			v75 = v71;
			break 'b12;
		} else {
			v73 = (if (1u32 as usize) < 3 { cx.l.groups[(1u32 as usize)].wrapping_mul(cx.l.block[(1u32 as usize)]) } else { 1 }) as u32;
			v75 = v73;
			break 'b12;
		}
	}
	v76 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
	if ((v76 >= v25)) {
		return 4294967295;
	} else {
		v80 = (v76 as u64);
		v81 = v80.wrapping_mul(28u64);
		v82 = v3.wrapping_add(v81);
		v84 = (((v82.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((v84 != 0u32)) {
			return 4294967295;
		} else {
			v89 = (((v82.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			if ((v89 == 0u32)) {
				return 4294967295;
			} else {
				'b21: {
					v93 = (v63 == 0u32);
					if v93 {
						v95 = ceq_r(v62, splat(0u32 as u32));
						v98 = v95;
						break 'b21;
					} else {
						v98 = splat(if v93 { u32::MAX } else { 0 });
						break 'b21;
					}
				}
				'b24: {
					v99 = v98;
					v100 = and_r(v0, v99);
					v101 = any(&v100);
					if v101 {
						(((v9.wrapping_add(v80.wrapping_mul(4u64)) as u64)) as *mut u32).write_unaligned(0u32);
						break 'b24;
					} else {
						break 'b24;
					}
				}
				v110 = (((v5.wrapping_add(v80.wrapping_mul(4u64)) as u64)) as *const u32).read_unaligned();
				if ((v110 == 0u32)) {
					return 4294967295;
				} else {
					v116 = (((v2.wrapping_add(v81).wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v117 = (cx.fp as u64).wrapping_add(12032);
					core::ptr::write_bytes((v117 as u64) as *mut u8, 0, 12);
					core::ptr::write_bytes((v117 as u64) as *mut u8, 0, 8);
					(((v117 as u64)) as *mut i32).write_unaligned((0i64 as i32));
					v121 = (cx.fp as u64).wrapping_add(12036);
					(((v121 as u64)) as *mut i32).write_unaligned((0i64 as i32));
					v123 = (cx.fp as u64).wrapping_add(12040);
					(((v123 as u64)) as *mut i32).write_unaligned((0i64 as i32));
					v125 = v76.wrapping_mul(v29);
					v129 = v6.wrapping_add((((v125.wrapping_mul(v27) as u64)).wrapping_mul(12u64)));
					v130 = (v125 as u64);
					v132 = v7.wrapping_add(v130.wrapping_mul(12u64));
					v136 = v8.wrapping_add((((v125.wrapping_mul(v31) as u64)).wrapping_mul(4u64)));
					v138 = v4.wrapping_add(v130.wrapping_mul(2u64));
					v139 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v62.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32)))));
					v140 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v139.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32)))));
					v142 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v139, splat(31u32 as u32)).0[r], vdupq_n_u32(31))))));
					if ((v63 < v110)) {
						v145 = v63;
						(st.add(16) as *mut R<1>).write_unaligned(v0);
						(st.add(80) as *mut u32).write_unaligned(v31);
						(st.add(96) as *mut u32).write_unaligned(v75);
						(st.add(112) as *mut u32).write_unaligned(v110);
						(st.add(128) as *mut u32).write_unaligned(v116);
						(st.add(144) as *mut u64).write_unaligned(v117);
						(st.add(160) as *mut u64).write_unaligned(v129);
						(st.add(176) as *mut u64).write_unaligned(v132);
						(st.add(192) as *mut u64).write_unaligned(v136);
						(st.add(208) as *mut u64).write_unaligned(v138);
						(st.add(224) as *mut R<1>).write_unaligned(v140);
						(st.add(288) as *mut R<1>).write_unaligned(v142);
						(st.add(352) as *mut u32).write_unaligned(v145);
						return 1;
					} else {
						return 4294967295;
					}
				}
			}
		}
	}
}

/// `emitFlatTreesBatchKernel`'s chunk of some lanes.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i732c38a77704d96b(cx: Cx, k: R<1>) {
	let mut v6: R<1>;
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
	let mut v20: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v52: u32;
	let mut v56: u32;
	let mut v61: u32;
	let mut v66: u32;
	let mut v80: u32;
	let mut v70: u32;
	let mut v75: u32;
	let mut v84: u64;
	let mut v85: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v90: u32;
	let mut v99: u64;
	let mut v100: u32;
	let mut v102: u32;
	let mut v104: u32;
	let mut v105: u32;
	let mut v106: u32;
	let mut v107: u64;
	let mut v108: u32;
	let mut v109: u32;
	let mut v110: u64;
	let mut v111: u32;
	let mut v112: u32;
	let mut v113: u64;
	let mut v114: u32;
	let mut v117: u64;
	let mut v119: u64;
	let mut v121: i32;
	let mut v123: f32;
	let mut v124: u64;
	let mut v125: i32;
	let mut v127: f32;
	let mut v128: f32;
	let mut v129: u32;
	let mut v133: u64;
	let mut v136: u32;
	let mut v141: u64;
	let mut v144: u64;
	let mut v150: u64;
	let mut v152: u64;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v161: u32;
	let mut v170: u32;
	let mut v171: u32;
	let mut v172: u32;
	let mut v173: i32;
	let mut v174: u32;
	let mut v175: u32;
	let mut v176: u64;
	let mut v177: u64;
	let mut v179: u32;
	let mut v181: u8;
	let mut v182: u32;
	let mut v183: u64;
	let mut v184: u8;
	let mut v185: u32;
	let mut v191: u64;
	let mut v192: u64;
	let mut v194: u64;
	let mut v196: u64;
	let mut v197: i16;
	let mut v201: u32;
	let mut v203: u16;
	let mut v206: u8;
	let mut v209: u8;
	let mut v210: u64;
	let mut v211: i16;
	let mut v212: u32;
	let mut v225: u32;
	let mut v226: u32;
	let mut v228: u32;
	let mut v229: u64;
	let mut v230: u64;
	let mut v231: u32;
	let mut v234: u64;
	let mut v236: u32;
	let mut v240: u32;
	let mut v241: u32;
	let mut v468: u64;
	let mut v469: u64;
	let mut v471: u64;
	let mut v474: u32;
	let mut v476: u64;
	let mut v478: u64;
	let mut v480: u32;
	let mut v218: u32;
	let mut v219: u32;
	let mut v220: u32;
	let mut v221: i32;
	let mut v222: u32;
	let mut v242: u32;
	let mut v243: u64;
	let mut v244: u32;
	let mut v247: u64;
	let mut v251: u64;
	let mut v254: u64;
	let mut v256: u64;
	let mut v258: u64;
	let mut v260: u64;
	let mut v262: u64;
	let mut v264: u32;
	let mut v267: u64;
	let mut v269: u64;
	let mut v270: u32;
	let mut v484: u64;
	let mut v485: i16;
	let mut v502: u8;
	let mut v503: u32;
	let mut v223: bool;
	let mut v274: u32;
	let mut v278: u64;
	let mut v279: u32;
	let mut v280: u32;
	let mut v285: u32;
	let mut v287: bool;
	let mut v289: u32;
	let mut v304: i32;
	let mut v318: i32;
	let mut v306: u64;
	let mut v308: u64;
	let mut v311: u32;
	let mut v314: u8;
	let mut v490: u64;
	let mut v493: u64;
	let mut v495: i16;
	let mut v496: u32;
	let mut v497: u64;
	let mut v498: u32;
	let mut v293: u32;
	let mut v320: u64;
	let mut v322: u64;
	let mut v324: u32;
	let mut v327: u32;
	let mut v331: u64;
	let mut v332: i32;
	let mut v335: u32;
	let mut v339: u64;
	let mut v340: i32;
	let mut v506: u32;
	let mut v507: i16;
	let mut v509: u32;
	let mut v512: u64;
	let mut v513: u64;
	let mut v515: u64;
	let mut v516: u32;
	let mut v561: u64;
	let mut v562: u64;
	let mut v567: u64;
	let mut v572: u32;
	let mut v574: u32;
	let mut v575: u32;
	let mut v576: u32;
	let mut v577: u64;
	let mut v578: u64;
	let mut v579: i32;
	let mut v583: u64;
	let mut v584: u64;
	let mut v585: i32;
	let mut v589: f32;
	let mut v590: f32;
	let mut v591: f32;
	let mut v592: u32;
	let mut v595: u64;
	let mut v596: f32;
	let mut v602: u64;
	let mut v603: f32;
	let mut v609: u64;
	let mut v298: u32;
	let mut v343: i16;
	let mut v360: bool;
	let mut v361: u32;
	let mut v540: bool;
	let mut v521: u64;
	let mut v522: i16;
	let mut v348: u64;
	let mut v351: u64;
	let mut v353: i16;
	let mut v354: u32;
	let mut v355: u64;
	let mut v356: u32;
	let mut v541: u8;
	let mut v527: u64;
	let mut v528: i16;
	let mut v363: u32;
	let mut v364: i16;
	let mut v366: u32;
	let mut v369: u64;
	let mut v370: u64;
	let mut v372: u64;
	let mut v373: u32;
	let mut v420: u64;
	let mut v421: u64;
	let mut v426: u64;
	let mut v431: u32;
	let mut v433: u32;
	let mut v434: u32;
	let mut v435: u32;
	let mut v436: u64;
	let mut v437: i32;
	let mut v439: f32;
	let mut v440: u64;
	let mut v441: i32;
	let mut v443: f32;
	let mut v444: f32;
	let mut v445: u32;
	let mut v448: u64;
	let mut v454: u64;
	let mut v457: u32;
	let mut v461: u64;
	let mut v533: u64;
	let mut v534: i32;
	let mut v535: u64;
	let mut v536: i32;
	let mut v378: u64;
	let mut v379: i16;
	let mut v544: u64;
	let mut v545: i32;
	let mut v546: u64;
	let mut v547: i32;
	let mut v384: u64;
	let mut v385: i16;
	let mut v552: u64;
	let mut v553: i32;
	let mut v554: u64;
	let mut v555: i32;
	let mut v390: bool;
	let mut v392: u64;
	let mut v393: i32;
	let mut v394: u64;
	let mut v395: i32;
	let mut v402: u64;
	let mut v403: i32;
	let mut v404: u64;
	let mut v405: i32;
	let mut v411: u64;
	let mut v412: i32;
	let mut v413: u64;
	let mut v414: i32;
	'b5: {
		v6 = k;
		v7 = (*cx.argv.add(0) as u64);
		v8 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(13) as *const u32).read_unaligned();
		v26 = (cx.tg as u64).wrapping_add(0);
		v27 = (cx.tg as u64).wrapping_add(128);
		v28 = (cx.tg as u64).wrapping_add(256);
		v29 = (cx.tg as u64).wrapping_add(288);
		v44 = false;
		v45 = (((v7 as u64)) as *const u32).read_unaligned();
		v47 = (((v7.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v49 = (((v7.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v19 != 0)) {
			v52 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v56 = (((v19.wrapping_add((((v20 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v52 >= v56)) {
				return;
			} else {
				v61 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v66 = (((v19.wrapping_add((((v20.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v61 >= v66)) {
					return;
				} else {
					v70 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v75 = (((v19.wrapping_add((((v20.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v70 >= v75)) {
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
	v80 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	if ((v80 >= v45)) {
		return;
	} else {
		v84 = (cx.fp as u64).wrapping_add(14080);
		v85 = (v80 as u64);
		v87 = v15.wrapping_add(v85.wrapping_mul(32u64));
		core::ptr::copy((v87 as u64) as *const u8, (v84 as u64) as *mut u8, 32);
		v89 = (cx.fp as u64).wrapping_add(14108);
		v90 = (((v89 as u64)) as *const u32).read_unaligned();
		if ((((v90 & 2147483648u32)) == 0u32)) {
			return;
		} else {
			v99 = v15.wrapping_add((((v80.checked_div(v47).unwrap_or(0).wrapping_mul(v47) as u64)).wrapping_mul(32u64)));
			v100 = (((v99 as u64)) as *const u32).read_unaligned();
			v102 = (((v99.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v104 = (((v99.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v105 = (((v84 as u64)) as *const u32).read_unaligned();
			v106 = v105.wrapping_sub(v100);
			v107 = (cx.fp as u64).wrapping_add(14088);
			v108 = (((v107 as u64)) as *const u32).read_unaligned();
			v109 = v108.wrapping_sub(v102);
			v110 = (cx.fp as u64).wrapping_add(14096);
			v111 = (((v110 as u64)) as *const u32).read_unaligned();
			v112 = v111.wrapping_sub(v104);
			v113 = (cx.fp as u64).wrapping_add(14084);
			v114 = (((v113 as u64)) as *const u32).read_unaligned();
			if ((v114 == 0u32)) {
				v117 = (cx.fp as u64).wrapping_add(17152);
				v119 = v10.wrapping_add(v85.wrapping_mul(12u64));
				core::ptr::copy((v119 as u64) as *const u8, (v117 as u64) as *mut u8, 12);
				v121 = (((v117 as u64)) as *const i32).read_unaligned();
				v123 = (((v121 as f32)) * f32::from_bits(813694976u32));
				v124 = (cx.fp as u64).wrapping_add(17156);
				v125 = (((v124 as u64)) as *const i32).read_unaligned();
				v127 = (((v125 as f32)) * f32::from_bits(813694976u32));
				v128 = (v123 + v127);
				v129 = (((v107 as u64)) as *const u32).read_unaligned();
				v133 = v17.wrapping_add((((v129.wrapping_mul(2u32) as u64)).wrapping_mul(4u64)));
				(((v133 as u64)) as *mut f32).write_unaligned(((v123 / v128)));
				v136 = (((v107 as u64)) as *const u32).read_unaligned();
				v141 = v17.wrapping_add((((v136.wrapping_mul(2u32).wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
				(((v141 as u64)) as *mut f32).write_unaligned(((v127 / v128)));
				v144 = v87.wrapping_add(24u64);
				(((v144 as u64)) as *mut i32).write_unaligned(((((v109 as i32)).wrapping_neg()).wrapping_sub((1i64 as i32))));
				return;
			} else {
				v150 = (cx.fp as u64).wrapping_add(17152);
				v152 = v9.wrapping_add(v85.wrapping_mul(28u64));
				core::ptr::copy((v152 as u64) as *const u8, (v150 as u64) as *mut u8, 28);
				v157 = v11.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(8u64)));
				v158 = (((v150 as u64)) as *const u32).read_unaligned();
				v159 = v26.wrapping_add(0u64);
				v161 = (((v157.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				(((v159 as u64)) as *mut u32).write_unaligned(v161);
				(((v27.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v28.wrapping_add(0u64) as u64)) as *mut u8).write_unaligned(0u8);
				(((v29.wrapping_add(0u64) as u64)) as *mut u8).write_unaligned(0u8);
				(v170, v171, v172, v173, v174) = (1u32, 0u32, 0u32, (0i64 as i32), 0u32);
				'l16: loop {
					'b28: {
						v175 = v170.wrapping_sub(1u32);
						v176 = (v175 as u64);
						v177 = v176.wrapping_mul(4u64);
						v179 = (((v26.wrapping_add(v177) as u64)) as *const u32).read_unaligned();
						v181 = (((v28.wrapping_add(v176) as u64)) as *const u8).read_unaligned();
						v182 = (v181 as u32);
						v183 = v29.wrapping_add(v176);
						v184 = (((v183 as u64)) as *const u8).read_unaligned();
						v185 = (v184 as u32);
						if ((v185 == 0u32)) {
							'b25: {
								v191 = (cx.fp as u64).wrapping_add(20992);
								v192 = (v179 as u64);
								v194 = v12.wrapping_add(v192.wrapping_mul(40u64));
								core::ptr::copy((v194 as u64) as *const u8, (v191 as u64) as *mut u8, 40);
								v196 = (cx.fp as u64).wrapping_add(20996);
								v197 = (((v196 as u64)) as *const i16).read_unaligned();
								v201 = (((v8.wrapping_add((((v197 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								v203 = (((v201 & 65535u32)) as u16);
								v206 = (((v201.wrapping_shr(16u32 as u32) & 255u32)) as u8);
								v209 = (((v201.wrapping_shr(24u32 as u32) & 255u32)) as u8);
								v210 = (cx.fp as u64).wrapping_add(20998);
								v211 = (((v210 as u64)) as *const i16).read_unaligned();
								v212 = (v211 as u32);
								if ((((v209 as u32)) == 2u32)) {
									'b30: {
										v225 = v112.wrapping_add(v171);
										v226 = (((v110 as u64)) as *const u32).read_unaligned();
										v228 = v226.wrapping_add(v171).wrapping_mul(16u32);
										v229 = (cx.fp as u64).wrapping_add(23808);
										v230 = (cx.fp as u64).wrapping_add(21028);
										v231 = (((v230 as u64)) as *const u32).read_unaligned();
										(((v229 as u64)) as *mut u32).write_unaligned(v231.wrapping_mul(16u32));
										v234 = (cx.fp as u64).wrapping_add(24064);
										(((v234 as u64)) as *mut u32).write_unaligned(0u32);
										v236 = (((v234 as u64)) as *const u32).read_unaligned();
										if ((v236 < 16u32)) {
											'l29: loop {
												v274 = (((v234 as u64)) as *const u32).read_unaligned();
												v278 = v18.wrapping_add((((v228.wrapping_add(v274) as u64)).wrapping_mul(4u64)));
												v279 = (((v229 as u64)) as *const u32).read_unaligned();
												v280 = (((v234 as u64)) as *const u32).read_unaligned();
												v285 = (((v13.wrapping_add((((v279.wrapping_add(v280) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												(((v278 as u64)) as *mut u32).write_unaligned(v285);
												v287 = any(&v6);
												if v287 {
													v293 = (((v234 as u64)) as *const u32).read_unaligned();
													(((v234 as u64)) as *mut u32).write_unaligned(v293.wrapping_add(1u32));
													if v287 {
														v298 = (((v234 as u64)) as *const u32).read_unaligned();
														if ((v298 < 16u32)) {
															continue 'l29;
														} else {
															break 'b30;
														}
													} else {
														break 'b30;
													}
												} else {
													break 'b30;
												}
											}
										} else {
											break 'b30;
										}
									}
									v289 = v171.wrapping_add(1u32);
									(v240, v241) = (v225, v289);
									break 'b25;
								} else {
									(v240, v241) = (v212, v171);
									break 'b25;
								}
							}
							'b40: {
								v242 = v172.wrapping_add(1u32);
								v243 = (cx.fp as u64).wrapping_add(23808);
								v244 = (((v84 as u64)) as *const u32).read_unaligned();
								(((v243 as u64)) as *mut u32).write_unaligned(v244.wrapping_add(v172));
								v247 = (cx.fp as u64).wrapping_add(24064);
								(((v247 as u64)) as *mut i32).write_unaligned(((v106.wrapping_add(v172) as i32)));
								v251 = (cx.fp as u64).wrapping_add(24320);
								core::ptr::write_bytes((v251 as u64) as *mut u8, 0, 16);
								(((v251 as u64)) as *mut u16).write_unaligned(v203);
								v254 = (cx.fp as u64).wrapping_add(24322);
								(((v254 as u64)) as *mut u8).write_unaligned(v206);
								v256 = (cx.fp as u64).wrapping_add(24323);
								(((v256 as u64)) as *mut u8).write_unaligned(v209);
								v258 = (cx.fp as u64).wrapping_add(24324);
								(((v258 as u64)) as *mut u32).write_unaligned(v240);
								v260 = (cx.fp as u64).wrapping_add(24328);
								(((v260 as u64)) as *mut i32).write_unaligned((0i64 as i32));
								v262 = (cx.fp as u64).wrapping_add(24332);
								(((v262 as u64)) as *mut i32).write_unaligned((0i64 as i32));
								v264 = (((v243 as u64)) as *const u32).read_unaligned();
								v267 = v16.wrapping_add((((v264 as u64)).wrapping_mul(16u64)));
								core::ptr::copy((v251 as u64) as *const u8, (v267 as u64) as *mut u8, 16);
								v269 = v27.wrapping_add(v177);
								v270 = (((v243 as u64)) as *const u32).read_unaligned();
								(((v269 as u64)) as *mut u32).write_unaligned(v270);
								if ((v170 == 1u32)) {
									v304 = (((v247 as u64)) as *const i32).read_unaligned();
									v318 = v304;
									break 'b40;
								} else {
									v306 = (cx.fp as u64).wrapping_add(24832);
									v308 = (v175.wrapping_sub(1u32) as u64);
									v311 = (((v27.wrapping_add(v308.wrapping_mul(4u64)) as u64)) as *const u32).read_unaligned();
									(((v306 as u64)) as *mut u32).write_unaligned(v311);
									v314 = (((v29.wrapping_add(v308) as u64)) as *const u8).read_unaligned();
									if ((((v314 as u32)) == 1u32)) {
										v327 = (((v306 as u64)) as *const u32).read_unaligned();
										v331 = v16.wrapping_add((((v327 as u64)).wrapping_mul(16u64))).wrapping_add(8u64);
										v332 = (((v247 as u64)) as *const i32).read_unaligned();
										(((v331 as u64)) as *mut i32).write_unaligned(v332);
										v318 = v173;
										break 'b40;
									} else {
										v335 = (((v306 as u64)) as *const u32).read_unaligned();
										v339 = v16.wrapping_add((((v335 as u64)).wrapping_mul(16u64))).wrapping_add(12u64);
										v340 = (((v247 as u64)) as *const i32).read_unaligned();
										(((v339 as u64)) as *mut i32).write_unaligned(v340);
										v318 = v173;
										break 'b40;
									}
								}
							}
							'b60: {
								(((v183 as u64)) as *mut u8).write_unaligned(1u8);
								v320 = (cx.fp as u64).wrapping_add(24832);
								v322 = v14.wrapping_add(v192.wrapping_mul(4u64));
								core::ptr::copy((v322 as u64) as *const u8, (v320 as u64) as *mut u8, 4);
								v324 = v182.wrapping_add(1u32);
								if ((v324 < v158)) {
									v343 = (((v320 as u64)) as *const i16).read_unaligned();
									if ((((v343 as i32)) >= (0i64 as i32))) {
										v348 = (cx.fp as u64).wrapping_add(25600);
										v351 = v157.wrapping_add((((v324 as u64)).wrapping_mul(8u64)));
										core::ptr::copy((v351 as u64) as *const u8, (v348 as u64) as *mut u8, 8);
										v353 = (((v320 as u64)) as *const i16).read_unaligned();
										v354 = (v353 as u32);
										v355 = (cx.fp as u64).wrapping_add(25604);
										v356 = (((v355 as u64)) as *const u32).read_unaligned();
										if ((v354 < v356)) {
											v363 = (((v348 as u64)) as *const u32).read_unaligned();
											v364 = (((v320 as u64)) as *const i16).read_unaligned();
											v366 = v363.wrapping_add(((v364 as u32)));
											v369 = v12.wrapping_add((((v366 as u64)).wrapping_mul(40u64)));
											v370 = (cx.fp as u64).wrapping_add(27648);
											core::ptr::copy((v369 as u64) as *const u8, (v370 as u64) as *mut u8, 40);
											v372 = (cx.fp as u64).wrapping_add(27680);
											v373 = (((v372 as u64)) as *const u32).read_unaligned();
											if ((v373 == 0u32)) {
												(v360, v361) = (false, v366);
												break 'b60;
											} else {
												v378 = (cx.fp as u64).wrapping_add(27652);
												v379 = (((v378 as u64)) as *const i16).read_unaligned();
												if ((((v379 as i32)) < (0i64 as i32))) {
													(v360, v361) = (false, v366);
													break 'b60;
												} else {
													v384 = (cx.fp as u64).wrapping_add(27654);
													v385 = (((v384 as u64)) as *const i16).read_unaligned();
													if ((((v385 as i32)) < (0i64 as i32))) {
														(v360, v361) = (false, v366);
														break 'b60;
													} else {
														v390 = any(&v6);
														if v390 {
															v392 = (cx.fp as u64).wrapping_add(27664);
															v393 = (((v392 as u64)) as *const i32).read_unaligned();
															v394 = (cx.fp as u64).wrapping_add(27676);
															v395 = (((v394 as u64)) as *const i32).read_unaligned();
															if ((v393.wrapping_add(v395) == (0i64 as i32))) {
																(v360, v361) = (false, v366);
																break 'b60;
															} else {
																if v390 {
																	v402 = (cx.fp as u64).wrapping_add(27656);
																	v403 = (((v402 as u64)) as *const i32).read_unaligned();
																	v404 = (cx.fp as u64).wrapping_add(27668);
																	v405 = (((v404 as u64)) as *const i32).read_unaligned();
																	if ((v403.wrapping_add(v405) == (0i64 as i32))) {
																		(v360, v361) = (false, v366);
																		break 'b60;
																	} else {
																		v411 = (cx.fp as u64).wrapping_add(27660);
																		v412 = (((v411 as u64)) as *const i32).read_unaligned();
																		v413 = (cx.fp as u64).wrapping_add(27672);
																		v414 = (((v413 as u64)) as *const i32).read_unaligned();
																		if ((v412.wrapping_add(v414) == (0i64 as i32))) {
																			(v360, v361) = (false, v366);
																			break 'b60;
																		} else {
																			(v360, v361) = (true, v366);
																			break 'b60;
																		}
																	}
																} else {
																	(v360, v361) = (v44, v366);
																	break 'b60;
																}
															}
														} else {
															(v360, v361) = (v44, v366);
															break 'b60;
														}
													}
												}
											}
										} else {
											(v360, v361) = (false, 0u32);
											break 'b60;
										}
									} else {
										(v360, v361) = (false, 0u32);
										break 'b60;
									}
								} else {
									(v360, v361) = (false, 0u32);
									break 'b60;
								}
							}
							if v360 {
								v420 = (v170 as u64);
								v421 = v420.wrapping_mul(4u64);
								(((v26.wrapping_add(v421) as u64)) as *mut u32).write_unaligned(v361);
								(((v27.wrapping_add(v421) as u64)) as *mut u32).write_unaligned(0u32);
								v426 = v28.wrapping_add(v420);
								(((v426 as u64)) as *mut u8).write_unaligned(((v324 as u8)));
								(((v29.wrapping_add(v420) as u64)) as *mut u8).write_unaligned(0u8);
								v431 = v170.wrapping_add(1u32);
								(v218, v219, v220, v221, v222) = (v431, v241, v242, v318, v174);
								break 'b28;
							} else {
								v433 = v174.wrapping_add(1u32);
								v434 = (((v107 as u64)) as *const u32).read_unaligned();
								v435 = v434.wrapping_add(v174);
								v436 = (cx.fp as u64).wrapping_add(21000);
								v437 = (((v436 as u64)) as *const i32).read_unaligned();
								v439 = (((v437 as f32)) * f32::from_bits(813694976u32));
								v440 = (cx.fp as u64).wrapping_add(21004);
								v441 = (((v440 as u64)) as *const i32).read_unaligned();
								v443 = (((v441 as f32)) * f32::from_bits(813694976u32));
								v444 = (v439 + v443);
								v445 = v435.wrapping_mul(2u32);
								v448 = v17.wrapping_add((((v445 as u64)).wrapping_mul(4u64)));
								(((v448 as u64)) as *mut f32).write_unaligned(((v439 / v444)));
								v454 = v17.wrapping_add((((v445.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
								(((v454 as u64)) as *mut f32).write_unaligned(((v443 / v444)));
								v457 = (((v243 as u64)) as *const u32).read_unaligned();
								v461 = v16.wrapping_add((((v457 as u64)).wrapping_mul(16u64))).wrapping_add(8u64);
								(((v461 as u64)) as *mut i32).write_unaligned(((((v109.wrapping_add(v174) as i32)).wrapping_neg()).wrapping_sub((1i64 as i32))));
								(v218, v219, v220, v221, v222) = (v170, v241, v242, v318, v433);
								break 'b28;
							}
						} else {
							if ((v185 == 1u32)) {
								'b35: {
									v468 = (cx.fp as u64).wrapping_add(20992);
									v469 = (v179 as u64);
									v471 = v12.wrapping_add(v469.wrapping_mul(40u64));
									core::ptr::copy((v471 as u64) as *const u8, (v468 as u64) as *mut u8, 40);
									v474 = (((v27.wrapping_add(v177) as u64)) as *const u32).read_unaligned();
									(((v183 as u64)) as *mut u8).write_unaligned(2u8);
									v476 = (cx.fp as u64).wrapping_add(22528);
									v478 = v14.wrapping_add(v469.wrapping_mul(4u64));
									core::ptr::copy((v478 as u64) as *const u8, (v476 as u64) as *mut u8, 4);
									v480 = v182.wrapping_add(1u32);
									if ((v480 < v158)) {
										v484 = (cx.fp as u64).wrapping_add(22530);
										v485 = (((v484 as u64)) as *const i16).read_unaligned();
										if ((((v485 as i32)) >= (0i64 as i32))) {
											v490 = (cx.fp as u64).wrapping_add(23296);
											v493 = v157.wrapping_add((((v480 as u64)).wrapping_mul(8u64)));
											core::ptr::copy((v493 as u64) as *const u8, (v490 as u64) as *mut u8, 8);
											v495 = (((v484 as u64)) as *const i16).read_unaligned();
											v496 = (v495 as u32);
											v497 = (cx.fp as u64).wrapping_add(23300);
											v498 = (((v497 as u64)) as *const u32).read_unaligned();
											if ((v496 < v498)) {
												'b61: {
													v506 = (((v490 as u64)) as *const u32).read_unaligned();
													v507 = (((v484 as u64)) as *const i16).read_unaligned();
													v509 = v506.wrapping_add(((v507 as u32)));
													v512 = v12.wrapping_add((((v509 as u64)).wrapping_mul(40u64)));
													v513 = (cx.fp as u64).wrapping_add(27648);
													core::ptr::copy((v512 as u64) as *const u8, (v513 as u64) as *mut u8, 40);
													v515 = (cx.fp as u64).wrapping_add(27680);
													v516 = (((v515 as u64)) as *const u32).read_unaligned();
													if ((v516 == 0u32)) {
														v540 = false;
														break 'b61;
													} else {
														v521 = (cx.fp as u64).wrapping_add(27652);
														v522 = (((v521 as u64)) as *const i16).read_unaligned();
														if ((((v522 as i32)) < (0i64 as i32))) {
															v540 = false;
															break 'b61;
														} else {
															v527 = (cx.fp as u64).wrapping_add(27654);
															v528 = (((v527 as u64)) as *const i16).read_unaligned();
															if ((((v528 as i32)) < (0i64 as i32))) {
																v540 = false;
																break 'b61;
															} else {
																v533 = (cx.fp as u64).wrapping_add(27664);
																v534 = (((v533 as u64)) as *const i32).read_unaligned();
																v535 = (cx.fp as u64).wrapping_add(27676);
																v536 = (((v535 as u64)) as *const i32).read_unaligned();
																if ((v534.wrapping_add(v536) == (0i64 as i32))) {
																	v540 = false;
																	break 'b61;
																} else {
																	v544 = (cx.fp as u64).wrapping_add(27656);
																	v545 = (((v544 as u64)) as *const i32).read_unaligned();
																	v546 = (cx.fp as u64).wrapping_add(27668);
																	v547 = (((v546 as u64)) as *const i32).read_unaligned();
																	if ((v545.wrapping_add(v547) == (0i64 as i32))) {
																		v540 = false;
																		break 'b61;
																	} else {
																		v552 = (cx.fp as u64).wrapping_add(27660);
																		v553 = (((v552 as u64)) as *const i32).read_unaligned();
																		v554 = (cx.fp as u64).wrapping_add(27672);
																		v555 = (((v554 as u64)) as *const i32).read_unaligned();
																		if ((v553.wrapping_add(v555) == (0i64 as i32))) {
																			v540 = false;
																			break 'b61;
																		} else {
																			v540 = true;
																			break 'b61;
																		}
																	}
																}
															}
														}
													}
												}
												v541 = (v540 as u8);
												(v502, v503) = (v541, v509);
												break 'b35;
											} else {
												(v502, v503) = (0u8, 0u32);
												break 'b35;
											}
										} else {
											(v502, v503) = (0u8, 0u32);
											break 'b35;
										}
									} else {
										(v502, v503) = (0u8, 0u32);
										break 'b35;
									}
								}
								if ((v502 != 0)) {
									v561 = (v170 as u64);
									v562 = v561.wrapping_mul(4u64);
									(((v26.wrapping_add(v562) as u64)) as *mut u32).write_unaligned(v503);
									(((v27.wrapping_add(v562) as u64)) as *mut u32).write_unaligned(0u32);
									v567 = v28.wrapping_add(v561);
									(((v567 as u64)) as *mut u8).write_unaligned(((v480 as u8)));
									(((v29.wrapping_add(v561) as u64)) as *mut u8).write_unaligned(0u8);
									v572 = v170.wrapping_add(1u32);
									(v218, v219, v220, v221, v222) = (v572, v171, v172, v173, v174);
									break 'b28;
								} else {
									v574 = v174.wrapping_add(1u32);
									v575 = (((v107 as u64)) as *const u32).read_unaligned();
									v576 = v575.wrapping_add(v174);
									v577 = (cx.fp as u64).wrapping_add(23808);
									v578 = (cx.fp as u64).wrapping_add(21012);
									v579 = (((v578 as u64)) as *const i32).read_unaligned();
									(((v577 as u64)) as *mut f32).write_unaligned(((((v579 as f32)) * f32::from_bits(813694976u32))));
									v583 = (cx.fp as u64).wrapping_add(24064);
									v584 = (cx.fp as u64).wrapping_add(21016);
									v585 = (((v584 as u64)) as *const i32).read_unaligned();
									(((v583 as u64)) as *mut f32).write_unaligned(((((v585 as f32)) * f32::from_bits(813694976u32))));
									v589 = (((v577 as u64)) as *const f32).read_unaligned();
									v590 = (((v583 as u64)) as *const f32).read_unaligned();
									v591 = (v589 + v590);
									v592 = v576.wrapping_mul(2u32);
									v595 = v17.wrapping_add((((v592 as u64)).wrapping_mul(4u64)));
									v596 = (((v577 as u64)) as *const f32).read_unaligned();
									(((v595 as u64)) as *mut f32).write_unaligned(((v596 / v591)));
									v602 = v17.wrapping_add((((v592.wrapping_add(1u32) as u64)).wrapping_mul(4u64)));
									v603 = (((v583 as u64)) as *const f32).read_unaligned();
									(((v602 as u64)) as *mut f32).write_unaligned(((v603 / v591)));
									v609 = v16.wrapping_add((((v474 as u64)).wrapping_mul(16u64))).wrapping_add(12u64);
									(((v609 as u64)) as *mut i32).write_unaligned(((((v109.wrapping_add(v174) as i32)).wrapping_neg()).wrapping_sub((1i64 as i32))));
									(v218, v219, v220, v221, v222) = (v170, v171, v172, v173, v574);
									break 'b28;
								}
							} else {
								(v218, v219, v220, v221, v222) = (v175, v171, v172, v173, v174);
								break 'b28;
							}
						}
					}
					'b49: {
						v223 = any(&v6);
						if v223 {
							if ((v218 > 0u32)) {
								(v170, v171, v172, v173, v174) = (v218, v219, v220, v221, v222);
								continue 'l16;
							} else {
								break 'b49;
							}
						} else {
							break 'b49;
						}
					}
					(((v87.wrapping_add(24u64) as u64)) as *mut i32).write_unaligned(v221);
					return;
				}
			}
		}
	}
}

/// `clearBucketsBatchKernel`'s chunk of every lane: its next region.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i749937371a727222(cx: Cx, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => i5bd9099d57b1c5e5(cx, st),
		1 => i853744449573e09a(cx, st),
		2 => i48685b04db4e6e24(cx, st),
		3 => i8d891abc2e110dda(cx, st),
		_ => 4294967295,
	}
}

/// `predictValuesForestKernel`'s chunk of every lane: its next region.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i78d15b98ac1f5d4a(cx: Cx, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => i288238da160edbb0(cx, st),
		1 => if845858eb025a468(cx, st),
		_ => 4294967295,
	}
}

/// `predictForestKernel`'s chunk of some lanes: its next region.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7da459d8d1b10fa5(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => ie5ab48005bdf4628(cx, k, st),
		1 => i601f767b1f1248d3(cx, k, st),
		_ => 4294967295,
	}
}

/// `clearBucketsBatchKernel`'s region 1 (Join(27)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i853744449573e09a(cx: Cx, st: *mut u8) -> u32 {
	let mut v31: u32;
	let mut v75: u32;
	let mut v109: u32;
	let mut v115: u32;
	let mut v116: u64;
	let mut v128: u64;
	let mut v131: u64;
	let mut v135: u64;
	let mut v137: u64;
	let mut v139: R<1>;
	let mut v141: R<1>;
	let mut v144: u32;
	let mut v0: R<1>;
	let mut v62: R<1>;
	let mut v148: u16;
	let mut v149: u32;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v158: u64;
	let mut v165: u64;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v170: R<2>;
	let mut v171: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v179: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	v0 = R([vdupq_n_u32(u32::MAX); 1]);
	v62 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v31 = (st.add(560) as *const u32).read_unaligned();
	v75 = (st.add(576) as *const u32).read_unaligned();
	v109 = (st.add(592) as *const u32).read_unaligned();
	v115 = (st.add(608) as *const u32).read_unaligned();
	v116 = (st.add(624) as *const u64).read_unaligned();
	v128 = (st.add(640) as *const u64).read_unaligned();
	v131 = (st.add(656) as *const u64).read_unaligned();
	v135 = (st.add(672) as *const u64).read_unaligned();
	v137 = (st.add(688) as *const u64).read_unaligned();
	v139 = (st.add(704) as *const R<1>).read_unaligned();
	v141 = (st.add(768) as *const R<1>).read_unaligned();
	v144 = (st.add(832) as *const u32).read_unaligned();
	'b3: {
		v148 = (((v137.wrapping_add((((v144 as u64)).wrapping_mul(2u64))) as u64)) as *const u16).read_unaligned();
		v149 = (v148 as u32);
		v151 = ceq_r(v62, splat(0u32 as u32));
		v152 = any(&v151);
		if v152 {
			v158 = v131.wrapping_add((((v148 as u64)).wrapping_mul(12u64)));
			core::ptr::copy((v116 as u64) as *const u8, (v158 as u64) as *mut u8, 12);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		v165 = v135.wrapping_add((((v149.wrapping_mul(v31) as u64)).wrapping_mul(4u64)));
		v166 = clt_r(v62, splat(v115 as u32));
		v167 = v166;
		v170 = add64(splat64(v165 as u64), mul64(cat_w(v139, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
		v171 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v165 as u64))) as *const u32, v139.0[r], v167.0[r])));
		v174 = and_r(v166, cne_r(and_r(v171, v141), splat(0u32 as u32)));
		v175 = v174;
		v176 = any(&v175);
		if v176 {
			v179 = add_r(splat(v149.wrapping_mul(v115) as u32), v62);
			cpy(at(0u64.wrapping_add((v128 as u64)), v179, 12), [(v116 as u64); 16], &v175, 12);
			break 'b6;
		} else {
			break 'b6;
		}
	}
	(st.add(560) as *mut u32).write_unaligned(v31);
	(st.add(576) as *mut u32).write_unaligned(v75);
	(st.add(592) as *mut u32).write_unaligned(v109);
	(st.add(608) as *mut u32).write_unaligned(v115);
	(st.add(624) as *mut u64).write_unaligned(v116);
	(st.add(640) as *mut u64).write_unaligned(v128);
	(st.add(656) as *mut u64).write_unaligned(v131);
	(st.add(672) as *mut u64).write_unaligned(v135);
	(st.add(688) as *mut u64).write_unaligned(v137);
	(st.add(704) as *mut R<1>).write_unaligned(v139);
	(st.add(768) as *mut R<1>).write_unaligned(v141);
	(st.add(832) as *mut u32).write_unaligned(v144);
	(st.add(848) as *mut R<2>).write_unaligned(v170);
	(st.add(976) as *mut R<1>).write_unaligned(v174);
	return 2;
}

/// `predictForestKernel`'s chunk of every lane: its next region.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i88e2cc8f37e1cd75(cx: Cx, st: *mut u8) -> u32 {
	match (st as *const u32).read() {
		0 => ibd5189117680d252(cx, st),
		1 => i1eae67509edd6afb(cx, st),
		_ => 4294967295,
	}
}

/// `clearBucketsBatchKernel`'s region 2 (Split(190, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i894a4c0d43dc2338(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v0: R<1>;
	let mut v31: u32;
	let mut v75: u32;
	let mut v110: u32;
	let mut v116: u32;
	let mut v117: u64;
	let mut v129: u64;
	let mut v132: u64;
	let mut v136: u64;
	let mut v138: u64;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v145: u32;
	let mut v173: R<2>;
	let mut v177: R<1>;
	let mut v62: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v199: R<1>;
	let mut v203: bool;
	v62 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v0 = (st.add(16) as *const R<1>).read_unaligned();
	v31 = (st.add(80) as *const u32).read_unaligned();
	v75 = (st.add(96) as *const u32).read_unaligned();
	v110 = (st.add(112) as *const u32).read_unaligned();
	v116 = (st.add(128) as *const u32).read_unaligned();
	v117 = (st.add(144) as *const u64).read_unaligned();
	v129 = (st.add(160) as *const u64).read_unaligned();
	v132 = (st.add(176) as *const u64).read_unaligned();
	v136 = (st.add(192) as *const u64).read_unaligned();
	v138 = (st.add(208) as *const u64).read_unaligned();
	v140 = (st.add(224) as *const R<1>).read_unaligned();
	v142 = (st.add(288) as *const R<1>).read_unaligned();
	v145 = (st.add(352) as *const u32).read_unaligned();
	v173 = (st.add(368) as *const R<2>).read_unaligned();
	v177 = (st.add(496) as *const R<1>).read_unaligned();
	'b3: {
		v194 = and_r(v177, ceq_r(and_r(v62, splat(31u32 as u32)), splat(0u32 as u32)));
		v195 = and_r(v0, v194);
		v196 = any(&v195);
		if v196 {
			{ let a = l64(v173); let xs = words1(mvn_r(v142)); let ys = [0; 16]; let b = bits(&v195); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_and((xs[j] as u32), Relaxed) as _; } } regs1(o) };
			break 'b3;
		} else {
			break 'b3;
		}
	}
	(st.add(16) as *mut R<1>).write_unaligned(v0);
	(st.add(80) as *mut u32).write_unaligned(v31);
	(st.add(96) as *mut u32).write_unaligned(v75);
	(st.add(112) as *mut u32).write_unaligned(v110);
	(st.add(128) as *mut u32).write_unaligned(v116);
	(st.add(144) as *mut u64).write_unaligned(v117);
	(st.add(160) as *mut u64).write_unaligned(v129);
	(st.add(176) as *mut u64).write_unaligned(v132);
	(st.add(192) as *mut u64).write_unaligned(v136);
	(st.add(208) as *mut u64).write_unaligned(v138);
	(st.add(224) as *mut R<1>).write_unaligned(v140);
	(st.add(288) as *mut R<1>).write_unaligned(v142);
	(st.add(352) as *mut u32).write_unaligned(v145);
	return 3;
}

/// `clearBucketsBatchKernel`'s region 3 (Split(197, 0)) of a chunk of every lane: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8d891abc2e110dda(cx: Cx, st: *mut u8) -> u32 {
	let mut v31: u32;
	let mut v75: u32;
	let mut v109: u32;
	let mut v115: u32;
	let mut v116: u64;
	let mut v128: u64;
	let mut v131: u64;
	let mut v135: u64;
	let mut v137: u64;
	let mut v139: R<1>;
	let mut v141: R<1>;
	let mut v144: u32;
	let mut v0: R<1>;
	let mut v198: u32;
	v0 = R([vdupq_n_u32(u32::MAX); 1]);
	v31 = (st.add(560) as *const u32).read_unaligned();
	v75 = (st.add(576) as *const u32).read_unaligned();
	v109 = (st.add(592) as *const u32).read_unaligned();
	v115 = (st.add(608) as *const u32).read_unaligned();
	v116 = (st.add(624) as *const u64).read_unaligned();
	v128 = (st.add(640) as *const u64).read_unaligned();
	v131 = (st.add(656) as *const u64).read_unaligned();
	v135 = (st.add(672) as *const u64).read_unaligned();
	v137 = (st.add(688) as *const u64).read_unaligned();
	v139 = (st.add(704) as *const R<1>).read_unaligned();
	v141 = (st.add(768) as *const R<1>).read_unaligned();
	v144 = (st.add(832) as *const u32).read_unaligned();
	v198 = v144.wrapping_add(v75);
	if ((v198 < v109)) {
		v144 = v198;
		(st.add(560) as *mut u32).write_unaligned(v31);
		(st.add(576) as *mut u32).write_unaligned(v75);
		(st.add(592) as *mut u32).write_unaligned(v109);
		(st.add(608) as *mut u32).write_unaligned(v115);
		(st.add(624) as *mut u64).write_unaligned(v116);
		(st.add(640) as *mut u64).write_unaligned(v128);
		(st.add(656) as *mut u64).write_unaligned(v131);
		(st.add(672) as *mut u64).write_unaligned(v135);
		(st.add(688) as *mut u64).write_unaligned(v137);
		(st.add(704) as *mut R<1>).write_unaligned(v139);
		(st.add(768) as *mut R<1>).write_unaligned(v141);
		(st.add(832) as *mut u32).write_unaligned(v144);
		return 1;
	} else {
		return 4294967295;
	}
}

/// `categoricalBucketsKernel`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8e5eb831b4a5add1(cx: Cx) {
	let mut v1: R<1>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u32;
	let mut v11: u32;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v25: u32;
	let mut v30: u32;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v34: u32;
	let mut v39: u32;
	let mut v51: R<2>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v62: R<1>;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u32).read_unaligned();
		v11 = (((v2 as u64)) as *const u32).read_unaligned();
		v13 = (((v2.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v6 != 0)) {
			v16 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v20 = (((v6.wrapping_add((((v7 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v16 >= v20)) {
				return;
			} else {
				v25 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v30 = (((v6.wrapping_add((((v7.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v25 >= v30)) {
					return;
				} else {
					v34 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v39 = (((v6.wrapping_add((((v7.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v34 >= v39)) {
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
	v44 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v46 = cge_r(v44, splat(v11 as u32));
	v47 = bic_r(v1, v46);
	v48 = any(&v47);
	if v48 {
		v51 = mul64(cat_w(v44, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
		v53 = R(core::array::from_fn::<_, 1, _>(|r| load_masked_u32(((0u64.wrapping_add((v3 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *const u32).add(16 * r), v47.0[r])));
		v54 = add64(splat64(v5 as u64), v51);
		v56 = clt_r(v53, splat(v13 as u32));
		v57 = bic_r(v47, v56);
		v58 = bsl_r(v57, splat(v13 as u32), v53);
		v62 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v4 as u64))) as *const u32, v58.0[r], v47.0[r])));
		{ let v: R<1> = v62; for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v5 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r], v47.0[r]); } }
		return;
	} else {
		return;
	}
}

/// `clearBucketsBatchKernel`'s region 3 (Split(202, 0)) of a chunk of some lanes: the region it runs next.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i91cc5435ae1f0176(cx: Cx, k: R<1>, st: *mut u8) -> u32 {
	let mut v0: R<1>;
	let mut v31: u32;
	let mut v75: u32;
	let mut v110: u32;
	let mut v116: u32;
	let mut v117: u64;
	let mut v129: u64;
	let mut v132: u64;
	let mut v136: u64;
	let mut v138: u64;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v145: u32;
	let mut v203: bool;
	let mut v205: u32;
	v0 = (st.add(16) as *const R<1>).read_unaligned();
	v31 = (st.add(80) as *const u32).read_unaligned();
	v75 = (st.add(96) as *const u32).read_unaligned();
	v110 = (st.add(112) as *const u32).read_unaligned();
	v116 = (st.add(128) as *const u32).read_unaligned();
	v117 = (st.add(144) as *const u64).read_unaligned();
	v129 = (st.add(160) as *const u64).read_unaligned();
	v132 = (st.add(176) as *const u64).read_unaligned();
	v136 = (st.add(192) as *const u64).read_unaligned();
	v138 = (st.add(208) as *const u64).read_unaligned();
	v140 = (st.add(224) as *const R<1>).read_unaligned();
	v142 = (st.add(288) as *const R<1>).read_unaligned();
	v145 = (st.add(352) as *const u32).read_unaligned();
	v203 = any(&v0);
	if v203 {
		v205 = v145.wrapping_add(v75);
		if v203 {
			if ((v205 < v110)) {
				v145 = v205;
				(st.add(16) as *mut R<1>).write_unaligned(v0);
				(st.add(80) as *mut u32).write_unaligned(v31);
				(st.add(96) as *mut u32).write_unaligned(v75);
				(st.add(112) as *mut u32).write_unaligned(v110);
				(st.add(128) as *mut u32).write_unaligned(v116);
				(st.add(144) as *mut u64).write_unaligned(v117);
				(st.add(160) as *mut u64).write_unaligned(v129);
				(st.add(176) as *mut u64).write_unaligned(v132);
				(st.add(192) as *mut u64).write_unaligned(v136);
				(st.add(208) as *mut u64).write_unaligned(v138);
				(st.add(224) as *mut R<1>).write_unaligned(v140);
				(st.add(288) as *mut R<1>).write_unaligned(v142);
				(st.add(352) as *mut u32).write_unaligned(v145);
				return 1;
			} else {
				return 4294967295;
			}
		} else {
			return 4294967295;
		}
	} else {
		return 4294967295;
	}
}

/// `rowBucketsKernel`'s chunk of some lanes.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i99035413867bdf39(cx: Cx, k: R<1>) {
	let mut v5: R<1>;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: R<1>;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v37: u32;
	let mut v42: u32;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v46: u32;
	let mut v51: u32;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v87: u32;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v124: u32;
	'b5: {
		v5 = k;
		v6 = (*cx.argv.add(0) as u64);
		v7 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(8) as *const u32).read_unaligned();
		v19 = R([vdupq_n_u32(0); 1]);
		v21 = (((v6 as u64)) as *const u32).read_unaligned();
		v23 = (((v6.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v25 = (((v6.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v13 != 0)) {
			v28 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v32 = (((v13.wrapping_add((((v14 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v28 >= v32)) {
				return;
			} else {
				v37 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v42 = (((v13.wrapping_add((((v14.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v37 >= v42)) {
					return;
				} else {
					v46 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v51 = (((v13.wrapping_add((((v14.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v46 >= v51)) {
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
	v56 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	v59 = cge_r(v56, splat(v23.wrapping_mul(v25) as u32));
	v60 = and_r(v5, v59);
	v61 = bic_r(v5, v60);
	v62 = any(&v61);
	if v62 {
		'b16: {
			v64 = bsl_r(v61, { let w0 = words1(v56); let w1 = words1(splat(v25 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
			v66 = mul_r(bsl_r(v61, { let w0 = words1(v56); let w1 = words1(splat(v25 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(8u32 as u32));
			v69 = add64(splat64(v7 as u64), mul64(cat_w(v66, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v71 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v7 as u64)).wrapping_add(4u64)) as *const u32, v66.0[r], v61.0[r])));
			v73 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v7 as u64)).wrapping_add(28u64)) as *const u32, v66.0[r], v61.0[r])));
			v75 = clt_r(v64, v73);
			v76 = and_r(v61, v75);
			v77 = any(&v76);
			if v77 {
				v80 = mul_r(splat(32u32 as u32), v64);
				v81 = bsl_r(v76, { let w0 = words1(v80); let w1 = words1(v71); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
				if v77 {
					(v86, v87, v88, v89) = (v76, 0u32, v19, splat(0u32 as u32));
					'l17: loop {
						'b22: {
							v90 = add_r(v81, splat(v87 as u32));
							v91 = cge_r(v90, splat(v21 as u32));
							v92 = mul_r(v90, v71);
							v96 = orr_r(v91, cge_r(v92, add_r(v80, splat(32u32 as u32))));
							v97 = and_r(v86, v96);
							v98 = orr_r(v88, v97);
							v99 = bic_r(v86, v98);
							v100 = bic_r(v99, v60);
							v101 = any(&v100);
							if v101 {
								v105 = v92;
								v107 = sub_r(v105, v80);
								v108 = i6c67d232c0444193(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v100, v69, v8, v9, v10, v11, v90);
								v110 = R(core::array::from_fn::<_, 1, _>(|r| vcgeq_s32(vreinterpretq_s32_u32(v107.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v111 = bic_r(v100, v110);
								v113 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v108.0[r], vreinterpretq_s32_u32(vandq_u32(v107.0[r], vdupq_n_u32(31))))));
								v119 = bsl_r(v100, orr_r(v89, bsl_r(v111, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v108.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(sub_r(R([vdupq_n_u32(0); 1]), v107).0[r], vdupq_n_u32(31))))))), v113)), v89);
								v122 = v119;
								break 'b22;
							} else {
								v122 = v89;
								break 'b22;
							}
						}
						if v101 {
							v124 = v87.wrapping_add(1u32);
							if v101 {
								if ((v124 < 34u32)) {
									(v86, v87, v88, v89) = (v100, v124, v98, v122);
									continue 'l17;
								} else {
									v84 = v122;
									break 'b16;
								}
							} else {
								v84 = v122;
								break 'b16;
							}
						} else {
							v84 = v122;
							break 'b16;
						}
					}
				} else {
					v84 = splat(0u32 as u32);
					break 'b16;
				}
			} else {
				v84 = splat(0u32 as u32);
				break 'b16;
			}
		}
		if v62 {
			{ let v: R<1> = v84; for r in 0..1 { store_masked_u32(((0u64.wrapping_add((v12 as u64)).wrapping_add((cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])) as u64).wrapping_mul(4))) as *mut u32).add(16 * r), v.0[r], v61.0[r]); } }
			return;
		} else {
			return;
		}
	} else {
		return;
	}
}


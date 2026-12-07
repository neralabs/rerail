//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `ord_of`, called.
pub(super) unsafe extern "C" fn if06a4898f4a1fde6(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64) {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v19: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: R<4>;
	let mut v26: u32;
	let mut v27: u64;
	let mut v29: u64;
	let mut v32: R<4>;
	let mut v33: u64;
	let mut v34: u32;
	let mut v37: u32;
	let mut v38: R<4>;
	let mut v40: u64;
	let mut v41: R<4>;
	let mut v42: u32;
	let mut v105: u64;
	let mut v110: u32;
	let mut v113: u32;
	let mut v115: bool;
	let mut v117: u32;
	let mut v45: R<4>;
	let mut v46: u64;
	let mut v47: u32;
	let mut v49: R<4>;
	let mut v50: u32;
	let mut v51: R<4>;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v56: u32;
	let mut v57: R<2>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v67: R<4>;
	let mut v68: R<2>;
	let mut v73: R<4>;
	let mut v75: u64;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v83: R<4>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v92: R<4>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v98: R<4>;
	let mut v99: R<2>;
	let mut v102: R<4>;
	v2 = k;
	v19 = (fp as u64).wrapping_add(6144);
	core::ptr::copy((a2 as u64) as *const u8, (v19 as u64) as *mut u8, 16);
	v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v23 = ifb64803d849ff25c(cx, fp.wrapping_add(18944), v2[0], v2[1], a0, v22);
	v24 = fla((fp as u64).wrapping_add(6912), 144);
	v26 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v27 = (fp as u64).wrapping_add(11520);
	i31b3a3c2fac97994(cx, fp.wrapping_add(18944), v2[0], v2[1], a0, v26);
	v29 = (fp as u64).wrapping_add(27648);
	core::ptr::copy((v29 as u64) as *const u8, (v27 as u64) as *mut u8, 80);
	cpy(at((fp as u64).wrapping_add(6912), iota(0), 144), [(v27 as u64); 8], &v2, 80);
	v32 = fla((fp as u64).wrapping_add(7008), 144);
	v33 = (fp as u64).wrapping_add(6152);
	v34 = (((v33 as u64)) as *const u32).read_unaligned();
	stj_u32(v2, splat(v34 as u32), |j| (((fp as u64).wrapping_add(7008)).wrapping_add(j as u64 * 144)) as *mut u8);
	v37 = 0u32;
	'l1: loop {
		'b4: {
			v38 = add64(v24, splat64(80u64 as u64));
			v40 = ((v37 as u64)).wrapping_mul(4u64);
			v41 = add64(v38, splat64(v40 as u64));
			v42 = (((v33 as u64)) as *const u32).read_unaligned();
			if ((v37 < v42)) {
				v105 = (((v19 as u64)) as *const u64).read_unaligned();
				v110 = (((v105.wrapping_shr(((16u32.wrapping_mul(v37) as u64)) as u32) as u32)) & 65535u32);
				v113 = v110;
				break 'b4;
			} else {
				v113 = 0u32;
				break 'b4;
			}
		}
		'b9: {
			stj_u32(v2, splat(v113 as u32), |j| (((fp as u64).wrapping_add(6912).wrapping_add(80u64).wrapping_add((v40 as u64))).wrapping_add(j as u64 * 144)) as *mut u8);
			v115 = any(&v2);
			if v115 {
				v117 = v37.wrapping_add(1u32);
				if v115 {
					if ((v117 < 4u32)) {
						v37 = v117;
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
		v45 = fla((fp as u64).wrapping_add(7016), 144);
		v46 = (fp as u64).wrapping_add(6156);
		v47 = (((v46 as u64)) as *const u32).read_unaligned();
		stj_u32(v2, splat(v47 as u32), |j| (((fp as u64).wrapping_add(7016)).wrapping_add(j as u64 * 144)) as *mut u8);
		v49 = fla((fp as u64).wrapping_add(7048), 144);
		v50 = (((v46 as u64)) as *const u32).read_unaligned();
		v51 = fla((fp as u64).wrapping_add(19456), 104);
		cpy(at((fp as u64).wrapping_add(19456), iota(0), 104), at((fp as u64).wrapping_add(6912), iota(0), 144), &v2, 104);
		v53 = fla((fp as u64).wrapping_add(19552), 104);
		v54 = ld_u32(((fp as u64).wrapping_add(19552)) as *const u8, iota(0), 104);
		v55 = add64(v51, splat64(80u64 as u64));
		v56 = (((fp as u64).wrapping_add(19552).wrapping_add(first(&v2) as u64 * 104)) as *const u32).read_unaligned();
		v57 = { let c0: R<2> = splat(v50 as u32); i86c99cf4fb736e56(cx, fp.wrapping_add(23552), v2[0], v2[1], v23, c0[0], c0[1], v56, v55[0], v55[1], v55[2], v55[3]) };
		stj_u8(v2, and_r(cne_r(v57, splat(4294967295u32 as u32)), splat(1)), |j| (((fp as u64).wrapping_add(7048)).wrapping_add(j as u64 * 144)) as *mut u8);
		v60 = fla((fp as u64).wrapping_add(7020), 144);
		v61 = fla((fp as u64).wrapping_add(6960), 144);
		v62 = ld_u32(((fp as u64).wrapping_add(6960)) as *const u8, iota(0), 144);
		v63 = fla((fp as u64).wrapping_add(6956), 144);
		v64 = ld_u32(((fp as u64).wrapping_add(6956)) as *const u8, iota(0), 144);
		stj_u32(v2, sub_r(v62, v64), |j| (((fp as u64).wrapping_add(7020)).wrapping_add(j as u64 * 144)) as *mut u8);
		v67 = fla((fp as u64).wrapping_add(7024), 144);
		v68 = ld_u32(((fp as u64).wrapping_add(7020)) as *const u8, iota(0), 144);
		stj_u32(v2, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v68, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))), |j| (((fp as u64).wrapping_add(7024)).wrapping_add(j as u64 * 144)) as *mut u8);
		v73 = fla((fp as u64).wrapping_add(7028), 144);
		v75 = (((v23.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		stj_u32(v2, splat(384u32.wrapping_add(((v75 as u32))) as u32), |j| (((fp as u64).wrapping_add(7028)).wrapping_add(j as u64 * 144)) as *mut u8);
		v79 = fla((fp as u64).wrapping_add(7032), 144);
		v80 = ld_u32(((fp as u64).wrapping_add(7028)) as *const u8, iota(0), 144);
		stj_u32(v2, add_r(v80, splat(32u32 as u32)), |j| (((fp as u64).wrapping_add(7032)).wrapping_add(j as u64 * 144)) as *mut u8);
		v83 = fla((fp as u64).wrapping_add(7036), 144);
		v84 = ld_u32(((fp as u64).wrapping_add(7032)) as *const u8, iota(0), 144);
		v85 = ld_u32(((fp as u64).wrapping_add(7020)) as *const u8, iota(0), 144);
		v87 = add_r(mul_r(splat(4u32 as u32), v85), splat(7u32 as u32));
		stj_u32(v2, add_r(v84, and_r(v87, splat(((!7u32)) as u32))), |j| (((fp as u64).wrapping_add(7036)).wrapping_add(j as u64 * 144)) as *mut u8);
		v92 = fla((fp as u64).wrapping_add(7040), 144);
		v93 = ld_u32(((fp as u64).wrapping_add(7036)) as *const u8, iota(0), 144);
		v94 = ld_u32(((fp as u64).wrapping_add(7024)) as *const u8, iota(0), 144);
		stj_u32(v2, add_r(v93, mul_r(splat(8u32 as u32), v94)), |j| (((fp as u64).wrapping_add(7040)).wrapping_add(j as u64 * 144)) as *mut u8);
		v98 = fla((fp as u64).wrapping_add(7044), 144);
		v99 = ld_u32(((fp as u64).wrapping_add(7040)) as *const u8, iota(0), 144);
		stj_u32(v2, add_r(v99, splat(16u32 as u32)), |j| (((fp as u64).wrapping_add(7044)).wrapping_add(j as u64 * 144)) as *mut u8);
		v102 = fla((fp as u64).wrapping_add(14336), 144);
		cpyb((fp as u64).wrapping_add(14336), (fp as u64).wrapping_add(6912), &v2, 144);
		return ;
	}
}

/// `ord_rank`, called.
pub(super) unsafe extern "C" fn if099c50c401170a1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v30: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<4>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	'b4: {
		v1 = k;
		v9 = (l64(a0)[first(&v1) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = any(&v12);
		if v13 {
			v16 = and_r(a2, splat(((!63u32)) as u32));
			v17 = add_r(v16, splat(64u32 as u32));
			v19 = clt_r(v17, splat(a1 as u32));
			v20 = bic_r(v1, v19);
			v21 = bsl_r(v20, splat(a1 as u32), v17);
			(v27, v28, v29) = (v1, v16, v16);
			'l3: loop {
				v30 = any(&v27);
				if v30 {
					v33 = clt_r(v28, v21);
					v34 = and_r(v27, v33);
					v35 = any(&v34);
					if v35 {
						'b11: {
							v38 = cne_r(v28, a2);
							v39 = v38;
							v40 = and_r(v34, v39);
							v41 = any(&v40);
							if v41 {
								v44 = add64(a0, splat64(44u64 as u64));
								v45 = lda_u32(v44, v40);
								v46 = add_r(v45, v28);
								v47 = lda_u32(v44, v40);
								v49 = { let c0: R<2> = add_r(v47, a2); if2d89963c68e743d(cx, fp.wrapping_add(10240), v40[0], v40[1], a0[0], a0[1], a0[2], a0[3], v46[0], v46[1], c0[0], c0[1]) };
								v50 = bsl_r(v40, v49, v38);
								v53 = v50;
								break 'b11;
							} else {
								v53 = v38;
								break 'b11;
							}
						}
						v54 = v53;
						v55 = bic_r(v34, v54);
						v58 = bsl_r(v34, add_r(v29, bsl_r(v55, splat(0u32 as u32), splat(1u32 as u32))), v29);
						if v35 {
							v60 = add_r(v28, splat(1u32 as u32));
							(v27, v28, v29) = (v34, v60, v58);
							continue 'l3;
						} else {
							v25 = v58;
							break 'b4;
						}
					} else {
						v25 = v29;
						break 'b4;
					}
				} else {
					v25 = v29;
					break 'b4;
				}
			}
		} else {
			v23 = i14c9d9c6d4154f95(cx, fp.wrapping_add(0), v1[0], v1[1], v9, a1, a2[0], a2[1]);
			v25 = v23;
			break 'b4;
		}
	}
	return v25;
}

/// `consolidate_rowsout_inner`, called.
pub(super) unsafe extern "C" fn if0b15d251c13cb24(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v96: R<2>;
	let mut v101: u32;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v111: R<4>;
	let mut v115: R<4>;
	let mut v117: R<2>;
	let mut v118: R<4>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: R<4>;
	let mut v124: R<4>;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: R<4>;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: R<4>;
	let mut v135: R<4>;
	let mut v137: R<2>;
	let mut v138: R<4>;
	let mut v140: R<4>;
	let mut v144: R<4>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v157: R<4>;
	let mut v159: R<4>;
	let mut v161: R<2>;
	let mut v162: R<4>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v169: R<4>;
	let mut v171: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v178: R<4>;
	let mut v180: R<4>;
	let mut v185: R<2>;
	let mut v187: R<4>;
	let mut v189: R<2>;
	let mut v192: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v211: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: bool;
	let mut v214: R<4>;
	let mut v216: R<4>;
	v6 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(7936);
	v57 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(65536), v6[0], v6[1]);
	v59 = (fp as u64).wrapping_add(82432);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = i21caf6f2fed31640(cx, fp.wrapping_add(65536), v6[0], v6[1], a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v66 = i7ae4700ab417ae6a(cx, fp.wrapping_add(65536), v6[0], v6[1], v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v83 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v84 = (v83 != 0u32);
			if v84 {
				v91 = v84;
				break 'b5;
			} else {
				v88 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v89 = (v88 != 0u32);
				v91 = v89;
				break 'b5;
			}
		}
		if v91 {
			return ;
		} else {
			v96 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v101 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = cge_r(v96, splat(v101 as u32));
			v104 = and_r(v6, v103);
			v105 = bic_r(v6, v104);
			v106 = any(&v105);
			if v106 {
				'b12: {
					v108 = fla((fp as u64).wrapping_add(19968), 216);
					v109 = fla((fp as u64).wrapping_add(26880), 216);
					i8f85d9717cb6e0f8(cx, fp.wrapping_add(65536), v105[0], v105[1], v56, v70, v73, true);
					v111 = fla((fp as u64).wrapping_add(85504), 216);
					cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(85504), &v105, 216);
					cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(26880), &v105, 216);
					v115 = ld_u64(((fp as u64).wrapping_add(26880).wrapping_add(184u64)) as *const u8, iota(0), 216);
					v117 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v118 = fla((fp as u64).wrapping_add(33792), 64);
					v119 = v70.wrapping_add(4u64);
					v120 = (((v119 as u64)) as *const u32).read_unaligned();
					v121 = ifb64803d849ff25c(cx, fp.wrapping_add(65536), v105[0], v105[1], v56, v120);
					v122 = fla((fp as u64).wrapping_add(35840), 64);
					ifbf70b6a1abee7b5(cx, fp.wrapping_add(65536), v105[0], v105[1], v121, v117[0], v117[1]);
					v124 = fla((fp as u64).wrapping_add(68608), 64);
					cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(68608), &v105, 64);
					cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(35840), &v105, 64);
					v127 = (((v119 as u64)) as *const u32).read_unaligned();
					v128 = ifb64803d849ff25c(cx, fp.wrapping_add(65536), v105[0], v105[1], v56, v127);
					v129 = fla((fp as u64).wrapping_add(38144), 104);
					v131 = (((v70.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v132 = ifb64803d849ff25c(cx, fp.wrapping_add(65536), v105[0], v105[1], v56, v131);
					v133 = fla((fp as u64).wrapping_add(65536), 64);
					cpyb((fp as u64).wrapping_add(65536), (fp as u64).wrapping_add(33792), &v105, 64);
					v135 = ld_u64(((fp as u64).wrapping_add(65536)) as *const u8, iota(0), 64);
					v137 = lda_u32_o(add64(v135, splat64(4u64 as u64)), v105);
					v138 = fla((fp as u64).wrapping_add(41472), 104);
					{ let c0: R<4> = splat64(v132 as u64); idda5479cc54eae4d(cx, fp.wrapping_add(65536), v105[0], v105[1], c0[0], c0[1], c0[2], c0[3], v108[0], v108[1], v108[2], v108[3], v137[0], v137[1]) };
					v140 = fla((fp as u64).wrapping_add(79360), 104);
					cpyb((fp as u64).wrapping_add(41472), (fp as u64).wrapping_add(79360), &v105, 104);
					cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(41472), &v105, 104);
					cpyb((fp as u64).wrapping_add(65536), (fp as u64).wrapping_add(33792), &v105, 64);
					v144 = ld_u64(((fp as u64).wrapping_add(65536)) as *const u8, iota(0), 64);
					v146 = lda_u32_o(add64(v144, splat64(0u64 as u64)), v105);
					v148 = clt_r(v96, v146);
					v149 = and_r(v105, v148);
					v150 = any(&v149);
					if v150 {
						ia89e08faf3d1bfe7(cx, fp.wrapping_add(65536), v149[0], v149[1], v108[0], v108[1], v108[2], v108[3], v118[0], v118[1], v118[2], v118[3], v96[0], v96[1]);
						ifb5da432ce7312b3(cx, fp.wrapping_add(65536), v149[0], v149[1], v108[0], v108[1], v108[2], v108[3], v118[0], v118[1], v118[2], v118[3], v96[0], v96[1]);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				'b15: {
					v157 = fla((fp as u64).wrapping_add(44800), 20);
					ib058fb9d81dff50f(cx, fp.wrapping_add(65536), v105[0], v105[1], v108[0], v108[1], v108[2], v108[3]);
					v159 = fla((fp as u64).wrapping_add(75264), 20);
					cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(75264), &v105, 20);
					v161 = ld_u32(((fp as u64).wrapping_add(44800)) as *const u8, iota(0), 20);
					v162 = fla((fp as u64).wrapping_add(45568), 20);
					ib058fb9d81dff50f(cx, fp.wrapping_add(65536), v105[0], v105[1], v108[0], v108[1], v108[2], v108[3]);
					cpyb((fp as u64).wrapping_add(45568), (fp as u64).wrapping_add(75264), &v105, 20);
					v166 = ld_u32(((fp as u64).wrapping_add(45568).wrapping_add(8u64)) as *const u8, iota(0), 20);
					v167 = add_r(v161, v166);
					cpyb((fp as u64).wrapping_add(65536), (fp as u64).wrapping_add(33792), &v105, 64);
					v169 = ld_u64(((fp as u64).wrapping_add(65536)) as *const u8, iota(0), 64);
					v171 = lda_u32_o(add64(v169, splat64(4u64 as u64)), v105);
					v174 = clt_r(v96, mul_r(v167, v171));
					v175 = and_r(v105, v174);
					v176 = any(&v175);
					if v176 {
						v178 = fla((fp as u64).wrapping_add(46336), 288);
						{ let c0: R<4> = splat64(v128 as u64); ic12d32eccb320968(cx, fp.wrapping_add(65536), v175[0], v175[1], v108[0], v108[1], v108[2], v108[3], c0[0], c0[1], c0[2], c0[3]) };
						v180 = fla((fp as u64).wrapping_add(90624), 288);
						cpyb((fp as u64).wrapping_add(46336), (fp as u64).wrapping_add(90624), &v175, 288);
						{ let c0: R<4> = splat64(v128 as u64); i677cbbf2779b6fa2(cx, fp.wrapping_add(65536), v175[0], v175[1], c0[0], c0[1], c0[2], c0[3], v129[0], v129[1], v129[2], v129[3], v178[0], v178[1], v178[2], v178[3], v96[0], v96[1]) };
						break 'b15;
					} else {
						break 'b15;
					}
				}
				v185 = i0a29032f14c1f890(cx, fp.wrapping_add(65536), v105[0], v105[1], v115[0], v115[1], v115[2], v115[3]);
				cpyb((fp as u64).wrapping_add(65536), (fp as u64).wrapping_add(33792), &v105, 64);
				v187 = ld_u64(((fp as u64).wrapping_add(65536)) as *const u8, iota(0), 64);
				v189 = lda_u32_o(add64(v187, splat64(4u64 as u64)), v105);
				v192 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v189, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
				(v194, v195) = (v105, splat(1u32 as u32));
				'l16: loop {
					'b21: {
						v196 = any(&v194);
						if v196 {
							v205 = clt_r(v195, v192);
							v206 = and_r(v194, v205);
							v207 = any(&v206);
							if v207 {
								v211 = bsl_r(v206, mul_r(v195, splat(2u32 as u32)), v195);
								(v194, v195) = (v206, v211);
								continue 'l16;
							} else {
								break 'b21;
							}
						} else {
							break 'b21;
						}
					}
					v200 = clt_r(v96, mul_r(v185, v195));
					v201 = and_r(v105, v200);
					v202 = any(&v201);
					if v202 {
						v214 = fla((fp as u64).wrapping_add(55552), 288);
						{ let c0: R<4> = splat64(v128 as u64); ic12d32eccb320968(cx, fp.wrapping_add(65536), v201[0], v201[1], v108[0], v108[1], v108[2], v108[3], c0[0], c0[1], c0[2], c0[3]) };
						v216 = fla((fp as u64).wrapping_add(90624), 288);
						cpyb((fp as u64).wrapping_add(55552), (fp as u64).wrapping_add(90624), &v201, 288);
						{ let c0: R<4> = splat64(v128 as u64); i2c6abc34b8932d6c(cx, fp.wrapping_add(65536), v201[0], v201[1], v108[0], v108[1], v108[2], v108[3], c0[0], c0[1], c0[2], c0[3], v214[0], v214[1], v214[2], v214[3], v96[0], v96[1]) };
						return ;
					} else {
						return ;
					}
				}
			} else {
				return ;
			}
		}
	}
}

/// `k0_lit`, called.
pub(super) unsafe extern "C" fn if138a39e2218c3c2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a6: u64, a7: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1]);
	let mut v0: R<2>;
	let mut v9: R<2>;
	let mut v14: u32;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v52: i64;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v110: i64;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v181: R<4>;
	let mut v183: i64;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v213: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v221: R<4>;
	let mut v223: i64;
	let mut v225: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v401: u64;
	let mut v402: i64;
	let mut v403: R<4>;
	let mut v404: R<4>;
	let mut v405: R<4>;
	let mut v407: i64;
	let mut v408: R<4>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v412: R<2>;
	let mut v413: u32;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v258: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v267: bool;
	let mut v427: R<2>;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v303: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: bool;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: bool;
	let mut v280: i64;
	let mut v281: R<4>;
	let mut v282: R<4>;
	let mut v283: R<4>;
	let mut v285: i64;
	let mut v286: R<4>;
	let mut v288: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: bool;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v312: R<2>;
	let mut v313: bool;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v295: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v322: R<2>;
	let mut v323: bool;
	let mut v389: i64;
	let mut v390: R<4>;
	let mut v391: R<4>;
	let mut v392: R<4>;
	let mut v393: i64;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v440: R<2>;
	let mut v441: bool;
	let mut v325: u64;
	let mut v326: i64;
	let mut v327: R<4>;
	let mut v328: R<4>;
	let mut v329: R<4>;
	let mut v331: i64;
	let mut v332: R<4>;
	let mut v443: i64;
	let mut v444: i64;
	let mut v447: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v336: R<2>;
	let mut v337: u32;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v457: R<2>;
	let mut v458: bool;
	let mut v460: u32;
	let mut v346: u32;
	let mut v347: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: bool;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: bool;
	let mut v363: i64;
	let mut v364: i64;
	let mut v367: R<2>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: bool;
	let mut v380: u32;
	'b3: {
		v0 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v14 = 0u32;
		v43 = ic15110963b0b8d5a(cx, fp.wrapping_add(6656), v0[0], v0[1], a0, a5[0], a5[1]);
		v44 = and_r(v43, splat(65535u32 as u32));
		(((a6 as u64)) as *mut u32).write_unaligned(4294967295u32);
		v47 = ceq_r(v44, splat(25u32 as u32));
		v48 = and_r(v0, v47);
		v49 = any(&v48);
		if v49 {
			v52 = (((a0.wrapping_add(184u64) as u64)) as *const i64).read_unaligned();
			v53 = { let c0: R<4> = splat64(v52 as u64); i3067bbfe4ff6398c(cx, fp.wrapping_add(5632), v48[0], v48[1], a0, a1, a2[0], a2[1], a3[0], a3[1], a4[0], a4[1], c0[0], c0[1], c0[2], c0[3], a5[0], a5[1], a7) };
			(v56, v57) = (v48, v53);
			break 'b3;
		} else {
			(v56, v57) = (v9, splat(v14 as u32));
			break 'b3;
		}
	}
	'b8: {
		v58 = bic_r(v0, v56);
		v59 = any(&v58);
		if v59 {
			'b11: {
				v62 = ceq_r(v44, splat(26u32 as u32));
				v63 = and_r(v58, v62);
				v64 = any(&v63);
				if v64 {
					'b12: {
						v69 = ibb7c650c0445f36a(cx, fp.wrapping_add(5632), v63[0], v63[1], a0, a5[0], a5[1], 33u32);
						v71 = ceq_r(v69, splat(4294967295u32 as u32));
						v72 = and_r(v63, v71);
						v73 = any(&v72);
						if v73 {
							(((a7 as u64)) as *mut u32).write_unaligned((words2(a5)[last(&v72)] as u32));
							v82 = bsl_r(v72, splat(9u32 as u32), v57);
							v83 = orr_r(v56, v72);
							(v86, v87) = (v83, v82);
							break 'b12;
						} else {
							(v86, v87) = (v56, v57);
							break 'b12;
						}
					}
					v88 = bic_r(v63, v86);
					v89 = any(&v88);
					if v89 {
						'b22: {
							v91 = ic15110963b0b8d5a(cx, fp.wrapping_add(6656), v88[0], v88[1], a0, v69[0], v69[1]);
							v94 = cne_r(and_r(v91, splat(65535u32 as u32)), splat(25u32 as u32));
							v95 = and_r(v88, v94);
							v96 = any(&v95);
							if v96 {
								(((a7 as u64)) as *mut u32).write_unaligned((words2(v69)[last(&v95)] as u32));
								v100 = bsl_r(v95, splat(10u32 as u32), v87);
								v101 = orr_r(v86, v95);
								(v104, v105) = (v101, v100);
								break 'b22;
							} else {
								(v104, v105) = (v86, v87);
								break 'b22;
							}
						}
						v106 = bic_r(v88, v104);
						v107 = any(&v106);
						if v107 {
							v110 = (((a0.wrapping_add(192u64) as u64)) as *const i64).read_unaligned();
							v111 = { let c0: R<4> = splat64(v110 as u64); i3067bbfe4ff6398c(cx, fp.wrapping_add(5632), v106[0], v106[1], a0, a1, a2[0], a2[1], a3[0], a3[1], a4[0], a4[1], c0[0], c0[1], c0[2], c0[3], v69[0], v69[1], a7) };
							v112 = bsl_r(v106, v111, v105);
							v113 = orr_r(v104, v106);
							(v76, v77) = (v113, v112);
							break 'b11;
						} else {
							(v76, v77) = (v104, v105);
							break 'b11;
						}
					} else {
						(v76, v77) = (v86, v87);
						break 'b11;
					}
				} else {
					(v76, v77) = (v56, v57);
					break 'b11;
				}
			}
			v78 = bic_r(v58, v76);
			v79 = any(&v78);
			if v79 {
				'b21: {
					v117 = cne_r(v44, splat(27u32 as u32));
					v118 = and_r(v78, v117);
					v119 = any(&v118);
					if v119 {
						(((a7 as u64)) as *mut u32).write_unaligned((words2(a5)[last(&v118)] as u32));
						v123 = bsl_r(v118, splat(13u32 as u32), v77);
						v124 = orr_r(v76, v118);
						(v127, v128) = (v124, v123);
						break 'b21;
					} else {
						(v127, v128) = (v76, v77);
						break 'b21;
					}
				}
				v129 = bic_r(v78, v127);
				v130 = any(&v129);
				if v130 {
					'b29: {
						v132 = ibb7c650c0445f36a(cx, fp.wrapping_add(5632), v129[0], v129[1], a0, a5[0], a5[1], 35u32);
						v134 = ceq_r(v132, splat(4294967295u32 as u32));
						v135 = and_r(v129, v134);
						v136 = any(&v135);
						if v136 {
							(((a7 as u64)) as *mut u32).write_unaligned((words2(a5)[last(&v135)] as u32));
							v140 = bsl_r(v135, splat(11u32 as u32), v128);
							v141 = orr_r(v127, v135);
							(v144, v145) = (v141, v140);
							break 'b29;
						} else {
							(v144, v145) = (v127, v128);
							break 'b29;
						}
					}
					v146 = bic_r(v129, v144);
					v147 = any(&v146);
					if v147 {
						'b34: {
							v149 = ibb7c650c0445f36a(cx, fp.wrapping_add(5632), v146[0], v146[1], a0, a5[0], a5[1], 34u32);
							v150 = ibb7c650c0445f36a(cx, fp.wrapping_add(5632), v146[0], v146[1], a0, a5[0], a5[1], 36u32);
							v152 = ceq_r(v150, splat(4294967295u32 as u32));
							v153 = bic_r(v146, v152);
							v154 = any(&v153);
							if v154 {
								v157 = ic15110963b0b8d5a(cx, fp.wrapping_add(6656), v153[0], v153[1], a0, v150[0], v150[1]);
								v159 = bsl_r(v153, and_r(v157, splat(65535u32 as u32)), splat(0u32 as u32));
								v162 = v159;
								break 'b34;
							} else {
								v162 = splat(0u32 as u32);
								break 'b34;
							}
						}
						'b37: {
							v164 = ceq_r(v149, splat(4294967295u32 as u32));
							v165 = bic_r(v146, v164);
							v166 = any(&v165);
							if v166 {
								v168 = ic15110963b0b8d5a(cx, fp.wrapping_add(6656), v165[0], v165[1], a0, v149[0], v149[1]);
								v170 = bsl_r(v165, and_r(v168, splat(65535u32 as u32)), splat(0u32 as u32));
								v173 = v170;
								break 'b37;
							} else {
								v173 = splat(0u32 as u32);
								break 'b37;
							}
						}
						'b42: {
							v174 = ceq_r(v162, splat(35u32 as u32));
							v177 = orr_r(v174, ceq_r(v173, splat(35u32 as u32)));
							v178 = and_r(v146, v177);
							v179 = any(&v178);
							if v179 {
								'b43: {
									v181 = i4b34ead0bec40856(cx, fp.wrapping_add(5632), v178[0], v178[1], a0, v132[0], v132[1]);
									v183 = (((a0.wrapping_add(216u64) as u64)) as *const i64).read_unaligned();
									v185 = ne64(v181, splat64(v183 as u64));
									v186 = and_r(v178, v185);
									v187 = any(&v186);
									if v187 {
										v195 = v174;
										v196 = bic_r(v186, v195);
										(((a7 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v196, v149, v150))[last(&v186)] as u32));
										v199 = bsl_r(v186, splat(20u32 as u32), v145);
										v200 = orr_r(v144, v186);
										(v203, v204) = (v200, v199);
										break 'b43;
									} else {
										(v203, v204) = (v144, v145);
										break 'b43;
									}
								}
								v205 = bic_r(v178, v203);
								v206 = any(&v205);
								if v206 {
									(((a6 as u64)) as *mut u32).write_unaligned((words2(a5)[last(&v205)] as u32));
									v209 = bsl_r(v205, splat(4294967295u32 as u32), v204);
									v210 = orr_r(v203, v205);
									(v190, v191) = (v210, v209);
									break 'b42;
								} else {
									(v190, v191) = (v203, v204);
									break 'b42;
								}
							} else {
								(v190, v191) = (v144, v145);
								break 'b42;
							}
						}
						v192 = bic_r(v146, v190);
						v193 = any(&v192);
						if v193 {
							'b50: {
								v213 = ceq_r(v162, splat(31u32 as u32));
								v215 = orr_r(v213, ceq_r(v162, splat(32u32 as u32)));
								v216 = v215;
								v217 = and_r(v192, v216);
								v218 = any(&v217);
								if v218 {
									v221 = i4b34ead0bec40856(cx, fp.wrapping_add(5632), v217[0], v217[1], a0, v132[0], v132[1]);
									v223 = (((a0.wrapping_add(216u64) as u64)) as *const i64).read_unaligned();
									v225 = bsl_r(v217, eq64(v221, splat64(v223 as u64)), v215);
									v228 = v225;
									break 'b50;
								} else {
									v228 = v215;
									break 'b50;
								}
							}
							'b55: {
								v229 = v228;
								v230 = and_r(v192, v229);
								v231 = any(&v230);
								if v231 {
									'b56: {
										v233 = and_r(v230, v164);
										v234 = any(&v233);
										if v234 {
											(((a7 as u64)) as *mut u32).write_unaligned((words2(a5)[last(&v233)] as u32));
											v243 = bsl_r(v233, splat(12u32 as u32), v191);
											v244 = orr_r(v190, v233);
											(v247, v248) = (v244, v243);
											break 'b56;
										} else {
											(v247, v248) = (v190, v191);
											break 'b56;
										}
									}
									v249 = bic_r(v230, v247);
									v250 = any(&v249);
									if v250 {
										'b69: {
											v252 = v213;
											v253 = and_r(v249, v252);
											v254 = bic_r(v249, v252);
											v255 = any(&v253);
											if v255 {
												'b72: {
													v258 = ibb7c650c0445f36a(cx, fp.wrapping_add(5632), v253[0], v253[1], a0, v150[0], v150[1], 39u32);
													v260 = ceq_r(v258, splat(4294967295u32 as u32));
													v261 = and_r(v253, v260);
													v262 = any(&v261);
													if v262 {
														(((a7 as u64)) as *mut u32).write_unaligned((words2(v150)[last(&v261)] as u32));
														v270 = bsl_r(v261, splat(16u32 as u32), v248);
														v271 = orr_r(v247, v261);
														(v274, v275) = (v271, v270);
														break 'b72;
													} else {
														(v274, v275) = (v247, v248);
														break 'b72;
													}
												}
												v276 = bic_r(v253, v274);
												v277 = any(&v276);
												if v277 {
													v280 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
													v281 = cat_w(a2, R([vdupq_n_u32(0); 2]));
													v282 = sx64(a3);
													v283 = sx64(a4);
													v285 = (((a0.wrapping_add(208u64) as u64)) as *const i64).read_unaligned();
													v286 = i4b34ead0bec40856(cx, fp.wrapping_add(5632), v276[0], v276[1], a0, v258[0], v258[1]);
													{ let c0: R<4> = splat64(v280 as u64); let c1: R<4> = splat64(v285 as u64); i715c066a570e0a10(cx, fp.wrapping_add(5632), v276[0], v276[1], a1, 1u32, c0[0], c0[1], c0[2], c0[3], v281[0], v281[1], v281[2], v281[3], v282[0], v282[1], v282[2], v282[3], v283[0], v283[1], v283[2], v283[3], c1[0], c1[1], c1[2], c1[3], v286[0], v286[1], v286[2], v286[3]) };
													v288 = ibb7c650c0445f36a(cx, fp.wrapping_add(5632), v276[0], v276[1], a0, v150[0], v150[1], 30u32);
													v290 = cne_r(v288, splat(4294967295u32 as u32));
													v291 = and_r(v276, v290);
													v292 = any(&v291);
													if v292 {
														v295 = i6b7d10f49d00431e(cx, fp.wrapping_add(5632), v291[0], v291[1], a0, a1, a2[0], a2[1], a3[0], a3[1], a4[0], a4[1], v288[0], v288[1], a7);
														v297 = cne_r(v295, splat(4294967295u32 as u32));
														v298 = and_r(v291, v297);
														v299 = bsl_r(v298, v295, v275);
														v300 = orr_r(v274, v298);
														(v265, v266) = (v299, v300);
														break 'b69;
													} else {
														(v265, v266) = (v275, v274);
														break 'b69;
													}
												} else {
													(v265, v266) = (v275, v274);
													break 'b69;
												}
											} else {
												(v265, v266) = (v248, v247);
												break 'b69;
											}
										}
										'b80: {
											v267 = any(&v254);
											if v267 {
												'b85: {
													v303 = ibb7c650c0445f36a(cx, fp.wrapping_add(5632), v254[0], v254[1], a0, v150[0], v150[1], 35u32);
													v305 = ceq_r(v303, splat(4294967295u32 as u32));
													v306 = and_r(v254, v305);
													v307 = any(&v306);
													if v307 {
														(((a7 as u64)) as *mut u32).write_unaligned((words2(v150)[last(&v306)] as u32));
														v316 = bsl_r(v306, splat(17u32 as u32), v265);
														v317 = orr_r(v266, v306);
														(v320, v321) = (v317, v316);
														break 'b85;
													} else {
														(v320, v321) = (v266, v265);
														break 'b85;
													}
												}
												v322 = bic_r(v254, v320);
												v323 = any(&v322);
												if v323 {
													v325 = a0.wrapping_add(176u64);
													v326 = (((v325 as u64)) as *const i64).read_unaligned();
													v327 = cat_w(a2, R([vdupq_n_u32(0); 2]));
													v328 = sx64(a3);
													v329 = sx64(a4);
													v331 = (((a0.wrapping_add(208u64) as u64)) as *const i64).read_unaligned();
													v332 = i4b34ead0bec40856(cx, fp.wrapping_add(5632), v322[0], v322[1], a0, v303[0], v303[1]);
													{ let c0: R<4> = splat64(v326 as u64); let c1: R<4> = splat64(v331 as u64); i715c066a570e0a10(cx, fp.wrapping_add(5632), v322[0], v322[1], a1, 1u32, c0[0], c0[1], c0[2], c0[3], v327[0], v327[1], v327[2], v327[3], v328[0], v328[1], v328[2], v328[3], v329[0], v329[1], v329[2], v329[3], c1[0], c1[1], c1[2], c1[3], v332[0], v332[1], v332[2], v332[3]) };
													if v323 {
														(v336, v337, v338, v339) = (v322, 0u32, v321, v320);
														'l96: loop {
															'b103: {
																if ((v337 == 0u32)) {
																	v346 = 34u32;
																	break 'b103;
																} else {
																	v346 = 36u32;
																	break 'b103;
																}
															}
															'b108: {
																v347 = ibb7c650c0445f36a(cx, fp.wrapping_add(5632), v336[0], v336[1], a0, v150[0], v150[1], v346);
																v349 = ceq_r(v347, splat(4294967295u32 as u32));
																v350 = and_r(v336, v349);
																v351 = any(&v350);
																if v351 {
																	(((a7 as u64)) as *mut u32).write_unaligned((words2(v150)[last(&v350)] as u32));
																	v354 = bsl_r(v350, splat(18u32 as u32), v338);
																	v355 = orr_r(v339, v350);
																	(v358, v359) = (v355, v354);
																	break 'b108;
																} else {
																	(v358, v359) = (v339, v338);
																	break 'b108;
																}
															}
															'b111: {
																v360 = bic_r(v336, v358);
																v361 = any(&v360);
																if v361 {
																	v363 = (((v325 as u64)) as *const i64).read_unaligned();
																	v364 = (v337 as i64);
																	{ let c0: R<4> = splat64(v363 as u64); let c1: R<4> = splat64(v364 as u64); let c2: R<4> = cat_w(v347, R([vdupq_n_u32(0); 2])); i715c066a570e0a10(cx, fp.wrapping_add(5632), v360[0], v360[1], a1, 2u32, c0[0], c0[1], c0[2], c0[3], v327[0], v327[1], v327[2], v327[3], v328[0], v328[1], v328[2], v328[3], v329[0], v329[1], v329[2], v329[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3]) };
																	v367 = ifc4abae60ed9cfd3(cx, fp.wrapping_add(5632), v360[0], v360[1], a0, a1, v347[0], v347[1], a7);
																	v369 = cne_r(v367, splat(4294967295u32 as u32));
																	v370 = and_r(v360, v369);
																	v371 = bsl_r(v370, v367, v359);
																	v372 = orr_r(v358, v370);
																	(v375, v376) = (v372, v371);
																	break 'b111;
																} else {
																	(v375, v376) = (v358, v359);
																	break 'b111;
																}
															}
															v377 = bic_r(v336, v375);
															v378 = any(&v377);
															if v378 {
																v380 = v337.wrapping_add(1u32);
																if v378 {
																	if ((v380 < 2u32)) {
																		(v336, v337, v338, v339) = (v377, v380, v376, v375);
																		continue 'l96;
																	} else {
																		(v310, v311) = (v375, v376);
																		break 'b80;
																	}
																} else {
																	(v310, v311) = (v375, v376);
																	break 'b80;
																}
															} else {
																(v310, v311) = (v375, v376);
																break 'b80;
															}
														}
													} else {
														(v310, v311) = (v320, v321);
														break 'b80;
													}
												} else {
													(v310, v311) = (v320, v321);
													break 'b80;
												}
											} else {
												(v310, v311) = (v266, v265);
												break 'b80;
											}
										}
										v312 = bic_r(v249, v310);
										v313 = any(&v312);
										if v313 {
											v389 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
											v390 = cat_w(a2, R([vdupq_n_u32(0); 2]));
											v391 = sx64(a3);
											v392 = sx64(a4);
											v393 = ((-1i64 as i32) as i64);
											{ let c0: R<4> = splat64(v389 as u64); let c1: R<4> = splat64(v393 as u64); let c2: R<4> = cat_w(v149, R([vdupq_n_u32(0); 2])); i715c066a570e0a10(cx, fp.wrapping_add(5632), v312[0], v312[1], a1, 2u32, c0[0], c0[1], c0[2], c0[3], v390[0], v390[1], v390[2], v390[3], v391[0], v391[1], v391[2], v391[3], v392[0], v392[1], v392[2], v392[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3]) };
											v396 = ifc4abae60ed9cfd3(cx, fp.wrapping_add(5632), v312[0], v312[1], a0, a1, v149[0], v149[1], a7);
											v397 = bsl_r(v312, v396, v311);
											v398 = orr_r(v310, v312);
											(v237, v238) = (v398, v397);
											break 'b55;
										} else {
											(v237, v238) = (v310, v311);
											break 'b55;
										}
									} else {
										(v237, v238) = (v247, v248);
										break 'b55;
									}
								} else {
									(v237, v238) = (v190, v191);
									break 'b55;
								}
							}
							v239 = bic_r(v192, v237);
							v240 = any(&v239);
							if v240 {
								'b66: {
									v401 = a0.wrapping_add(176u64);
									v402 = (((v401 as u64)) as *const i64).read_unaligned();
									v403 = cat_w(a2, R([vdupq_n_u32(0); 2]));
									v404 = sx64(a3);
									v405 = sx64(a4);
									v407 = (((a0.wrapping_add(200u64) as u64)) as *const i64).read_unaligned();
									v408 = i4b34ead0bec40856(cx, fp.wrapping_add(5632), v239[0], v239[1], a0, v132[0], v132[1]);
									{ let c0: R<4> = splat64(v402 as u64); let c1: R<4> = splat64(v407 as u64); i715c066a570e0a10(cx, fp.wrapping_add(5632), v239[0], v239[1], a1, 1u32, c0[0], c0[1], c0[2], c0[3], v403[0], v403[1], v403[2], v403[3], v404[0], v404[1], v404[2], v404[3], v405[0], v405[1], v405[2], v405[3], c1[0], c1[1], c1[2], c1[3], v408[0], v408[1], v408[2], v408[3]) };
									if v240 {
										(v412, v413, v414, v415) = (v239, 0u32, v238, v237);
										'l65: loop {
											'b75: {
												if ((v413 == 0u32)) {
													v427 = v149;
													break 'b75;
												} else {
													v427 = v150;
													break 'b75;
												}
											}
											'b88: {
												v429 = ceq_r(v427, splat(4294967295u32 as u32));
												v430 = and_r(v412, v429);
												v431 = any(&v430);
												if v431 {
													(((a7 as u64)) as *mut u32).write_unaligned((words2(a5)[last(&v430)] as u32));
													v434 = bsl_r(v430, splat(12u32 as u32), v414);
													v435 = orr_r(v415, v430);
													(v438, v439) = (v435, v434);
													break 'b88;
												} else {
													(v438, v439) = (v415, v414);
													break 'b88;
												}
											}
											'b95: {
												v440 = bic_r(v412, v438);
												v441 = any(&v440);
												if v441 {
													v443 = (((v401 as u64)) as *const i64).read_unaligned();
													v444 = (v413 as i64);
													{ let c0: R<4> = splat64(v443 as u64); let c1: R<4> = splat64(v444 as u64); let c2: R<4> = cat_w(v427, R([vdupq_n_u32(0); 2])); i715c066a570e0a10(cx, fp.wrapping_add(5632), v440[0], v440[1], a1, 2u32, c0[0], c0[1], c0[2], c0[3], v403[0], v403[1], v403[2], v403[3], v404[0], v404[1], v404[2], v404[3], v405[0], v405[1], v405[2], v405[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3]) };
													v447 = ifc4abae60ed9cfd3(cx, fp.wrapping_add(5632), v440[0], v440[1], a0, a1, v427[0], v427[1], a7);
													v449 = cne_r(v447, splat(4294967295u32 as u32));
													v450 = and_r(v440, v449);
													v451 = bsl_r(v450, v447, v439);
													v452 = orr_r(v438, v450);
													(v455, v456) = (v452, v451);
													break 'b95;
												} else {
													(v455, v456) = (v438, v439);
													break 'b95;
												}
											}
											v457 = bic_r(v412, v455);
											v458 = any(&v457);
											if v458 {
												v460 = v413.wrapping_add(1u32);
												if v458 {
													if ((v460 < 2u32)) {
														(v412, v413, v414, v415) = (v457, v460, v456, v455);
														continue 'l65;
													} else {
														(v418, v419) = (v455, v456);
														break 'b66;
													}
												} else {
													(v418, v419) = (v455, v456);
													break 'b66;
												}
											} else {
												(v418, v419) = (v455, v456);
												break 'b66;
											}
										}
									} else {
										(v418, v419) = (v237, v238);
										break 'b66;
									}
								}
								v420 = bic_r(v239, v418);
								v421 = bsl_r(v420, splat(4294967295u32 as u32), v419);
								v67 = v421;
								break 'b8;
							} else {
								v67 = v238;
								break 'b8;
							}
						} else {
							v67 = v191;
							break 'b8;
						}
					} else {
						v67 = v145;
						break 'b8;
					}
				} else {
					v67 = v128;
					break 'b8;
				}
			} else {
				v67 = v77;
				break 'b8;
			}
		} else {
			v67 = v57;
			break 'b8;
		}
	}
	return v67;
}

/// `src_written`, called.
pub(super) unsafe extern "C" fn if1872382aa5339e4(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64) -> bool {
	let k = R([k_0, k_1]);
	let mut v6: R<2>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v31: bool;
	let mut v29: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v39: bool;
	let mut v42: bool;
	let mut v69: bool;
	let mut v70: u32;
	let mut v72: bool;
	let mut v48: bool;
	let mut v46: bool;
	let mut v43: bool;
	let mut v60: u32;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v96: bool;
	let mut v99: bool;
	let mut v53: bool;
	let mut v51: bool;
	let mut v63: u32;
	let mut v85: bool;
	let mut v87: u32;
	let mut v101: bool;
	let mut v104: bool;
	let mut v58: bool;
	let mut v90: u32;
	let mut v108: bool;
	let mut v109: bool;
	let mut v112: u32;
	let mut v113: bool;
	let mut v116: bool;
	'b4: {
		v6 = k;
		v18 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v19 = v18.wrapping_add(24u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v20)) {
			(v23, v24) = (0u32, true);
			'l3: loop {
				'b11: {
					v29 = (((v18.wrapping_add(((64u32.wrapping_add(v23.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
					if v24 {
						'b14: {
							v39 = (v29 == 8u32);
							if v39 {
								v48 = v39;
								break 'b14;
							} else {
								v46 = (v29 == 16u32);
								v48 = v46;
								break 'b14;
							}
						}
						'b27: {
							if v48 {
								v53 = v48;
								break 'b27;
							} else {
								v51 = (v29 == 32u32);
								v53 = v51;
								break 'b27;
							}
						}
						if v53 {
							v42 = v53;
							break 'b11;
						} else {
							v58 = (((v29 & ((!6u32)))) == 1u32);
							v42 = v58;
							break 'b11;
						}
					} else {
						v42 = v24;
						break 'b11;
					}
				}
				v43 = any(&v6);
				if v43 {
					v60 = v23.wrapping_add(1u32);
					if v43 {
						v63 = (((v19 as u64)) as *const u32).read_unaligned();
						if ((v60 < v63)) {
							(v23, v24) = (v60, v42);
							continue 'l3;
						} else {
							v31 = v42;
							break 'b4;
						}
					} else {
						v31 = v42;
						break 'b4;
					}
				} else {
					v31 = v42;
					break 'b4;
				}
			}
		} else {
			v31 = true;
			break 'b4;
		}
	}
	'b13: {
		v33 = (((v18.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v34 = (((v19 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v34)) {
			(v69, v70) = (false, 0u32);
			'l12: loop {
				'b25: {
					if v69 {
						v84 = v69;
						break 'b25;
					} else {
						v81 = (((v18.wrapping_add(((64u32.wrapping_add(v70.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
						v82 = (v81 == 32u32);
						v84 = v82;
						break 'b25;
					}
				}
				v85 = any(&v6);
				if v85 {
					v87 = v70.wrapping_add(1u32);
					if v85 {
						v90 = (((v19 as u64)) as *const u32).read_unaligned();
						if ((v87 < v90)) {
							(v69, v70) = (v84, v87);
							continue 'l12;
						} else {
							v72 = v84;
							break 'b13;
						}
					} else {
						v72 = v84;
						break 'b13;
					}
				} else {
					v72 = v84;
					break 'b13;
				}
			}
		} else {
			v72 = false;
			break 'b13;
		}
	}
	'b26: {
		if v31 {
			v96 = (v33 <= 3u32);
			v99 = v96;
			break 'b26;
		} else {
			v99 = v31;
			break 'b26;
		}
	}
	'b40: {
		if v99 {
			'b43: {
				v101 = (v33 == 2u32);
				if v101 {
					v108 = v72;
					break 'b43;
				} else {
					v108 = v101;
					break 'b43;
				}
			}
			v109 = (!v108);
			v104 = v109;
			break 'b40;
		} else {
			v104 = v99;
			break 'b40;
		}
	}
	'b46: {
		if v104 {
			v112 = (((v18.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v113 = (v112 <= 16u32);
			v116 = v113;
			break 'b46;
		} else {
			v116 = v104;
			break 'b46;
		}
	}
	return v116;
}

/// `wave_head_clear_items_n`, called.
pub(super) unsafe extern "C" fn if1d0966b391113e2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v10: R<2>;
	let mut v23: u64;
	let mut v24: u32;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v41: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v64: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v76: u32;
	let mut v77: u64;
	let mut v79: u32;
	let mut v80: u32;
	let mut v82: u32;
	let mut v84: u32;
	let mut v87: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v99: u32;
	let mut v100: u64;
	let mut v102: u32;
	let mut v103: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v110: u32;
	let mut v115: u32;
	let mut v116: u32;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v133: u32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u32;
	let mut v151: u32;
	let mut v153: u32;
	let mut v156: u32;
	let mut v161: u32;
	let mut v162: u32;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v179: u32;
	let mut v184: u32;
	let mut v185: u32;
	let mut v191: u32;
	let mut v192: u64;
	let mut v194: u32;
	let mut v195: u32;
	let mut v197: u32;
	let mut v199: u32;
	let mut v202: u32;
	let mut v207: u32;
	'b3: {
		v10 = k;
		v23 = a2.wrapping_add(20u64);
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v24.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v30 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v31 = ifb64803d849ff25c(cx, fp.wrapping_add(10240), v10[0], v10[1], a0, v30);
			v33 = (((v31.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v34 = 320u32.wrapping_add(v33);
			v36 = (((v31.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v38 = v34.wrapping_sub(v36).checked_div(4u32).unwrap_or(0);
			v41 = v38;
			break 'b3;
		} else {
			v41 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v41 > 0u32)) {
			v46 = v41;
			break 'b6;
		} else {
			v46 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v47 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v47.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v53 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v54 = ifb64803d849ff25c(cx, fp.wrapping_add(10240), v10[0], v10[1], a0, v53);
			v56 = (((v54.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v57 = 320u32.wrapping_add(v56);
			v59 = (((v54.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v61 = v57.wrapping_sub(v59).checked_div(4u32).unwrap_or(0);
			v64 = v61;
			break 'b9;
		} else {
			v64 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v64 > v46)) {
			v69 = v64;
			break 'b12;
		} else {
			v69 = v46;
			break 'b12;
		}
	}
	'b15: {
		v70 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v70.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
			v76 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v77 = ifb64803d849ff25c(cx, fp.wrapping_add(10240), v10[0], v10[1], a0, v76);
			v79 = (((v77.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v80 = 320u32.wrapping_add(v79);
			v82 = (((v77.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v84 = v80.wrapping_sub(v82).checked_div(4u32).unwrap_or(0);
			v87 = v84;
			break 'b15;
		} else {
			v87 = 0u32;
			break 'b15;
		}
	}
	'b18: {
		if ((v87 > v69)) {
			v92 = v87;
			break 'b18;
		} else {
			v92 = v69;
			break 'b18;
		}
	}
	'b21: {
		v93 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v93.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
			v99 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			v100 = ifb64803d849ff25c(cx, fp.wrapping_add(10240), v10[0], v10[1], a0, v99);
			v102 = (((v100.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v103 = 320u32.wrapping_add(v102);
			v105 = (((v100.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v107 = v103.wrapping_sub(v105).checked_div(4u32).unwrap_or(0);
			v110 = v107;
			break 'b21;
		} else {
			v110 = 0u32;
			break 'b21;
		}
	}
	'b24: {
		if ((v110 > v92)) {
			v115 = v110;
			break 'b24;
		} else {
			v115 = v92;
			break 'b24;
		}
	}
	'b27: {
		v116 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v116.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
			v122 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v123 = ifb64803d849ff25c(cx, fp.wrapping_add(10240), v10[0], v10[1], a0, v122);
			v125 = (((v123.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v126 = 320u32.wrapping_add(v125);
			v128 = (((v123.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v130 = v126.wrapping_sub(v128).checked_div(4u32).unwrap_or(0);
			v133 = v130;
			break 'b27;
		} else {
			v133 = 0u32;
			break 'b27;
		}
	}
	'b30: {
		if ((v133 > v115)) {
			v138 = v133;
			break 'b30;
		} else {
			v138 = v115;
			break 'b30;
		}
	}
	'b33: {
		v139 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v139.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
			v145 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v146 = ifb64803d849ff25c(cx, fp.wrapping_add(10240), v10[0], v10[1], a0, v145);
			v148 = (((v146.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v149 = 320u32.wrapping_add(v148);
			v151 = (((v146.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v153 = v149.wrapping_sub(v151).checked_div(4u32).unwrap_or(0);
			v156 = v153;
			break 'b33;
		} else {
			v156 = 0u32;
			break 'b33;
		}
	}
	'b36: {
		if ((v156 > v138)) {
			v161 = v156;
			break 'b36;
		} else {
			v161 = v138;
			break 'b36;
		}
	}
	'b39: {
		v162 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v162.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
			v168 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v169 = ifb64803d849ff25c(cx, fp.wrapping_add(10240), v10[0], v10[1], a0, v168);
			v171 = (((v169.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v172 = 320u32.wrapping_add(v171);
			v174 = (((v169.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v176 = v172.wrapping_sub(v174).checked_div(4u32).unwrap_or(0);
			v179 = v176;
			break 'b39;
		} else {
			v179 = 0u32;
			break 'b39;
		}
	}
	'b42: {
		if ((v179 > v161)) {
			v184 = v179;
			break 'b42;
		} else {
			v184 = v161;
			break 'b42;
		}
	}
	'b45: {
		v185 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v185.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
			v191 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v192 = ifb64803d849ff25c(cx, fp.wrapping_add(10240), v10[0], v10[1], a0, v191);
			v194 = (((v192.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v195 = 320u32.wrapping_add(v194);
			v197 = (((v192.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v199 = v195.wrapping_sub(v197).checked_div(4u32).unwrap_or(0);
			v202 = v199;
			break 'b45;
		} else {
			v202 = 0u32;
			break 'b45;
		}
	}
	'b48: {
		if ((v202 > v184)) {
			v207 = v202;
			break 'b48;
		} else {
			v207 = v184;
			break 'b48;
		}
	}
	return v207;
}

/// `phase_encsum`, called.
pub(super) unsafe extern "C" fn if20d6d13d5b68347(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<4>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<4>;
	let mut v55: u64;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v34: R<4>;
	let mut v38: R<4>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	v0 = k;
	v8 = { let w0 = words2(a1); let w1 = words2(splat(6u32 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)) % ((w1[j] as u32))) as u32))) };
	v9 = { let w0 = words2(a1); let w1 = words2(splat(6u32 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)) / ((w1[j] as u32))) as u32))) };
	v10 = add64(a0, splat64(344u64 as u64));
	v11 = lda_u32(v10, v0);
	v12 = bsl_r(v0, { let w0 = words2(v9); let w1 = words2(v11); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v13 = lda_u32(v10, v0);
	v14 = bsl_r(v0, { let w0 = words2(v9); let w1 = words2(v13); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v15 = add64(a0, splat64(248u64 as u64));
	v17 = lda_u64(add64(a0, splat64(216u64 as u64)), v0);
	v18 = i6371e71ecd075e5e(cx, fp.wrapping_add(14336), v0[0], v0[1], v15[0], v15[1], v15[2], v15[3], v17[0], v17[1], v17[2], v17[3], v14[0], v14[1]);
	v20 = cge_r(v8, v18);
	v21 = and_r(v0, v20);
	v22 = bic_r(v0, v21);
	v23 = any(&v22);
	if v23 {
		'b5: {
			v25 = fla((fp as u64).wrapping_add(12544), 4);
			v55 = (fp as u64).wrapping_add(12544);
			v26 = (l64(v15)[first(&v22) & 7] as u64);
			v28 = eq64(v15, splat64(v26 as u64));
			v29 = bic_r(v22, v28);
			v30 = any(&v29);
			if v30 {
				i4f7c12b188e2b122(cx, fp.wrapping_add(14336), v22[0], v22[1], v15[0], v15[1], v15[2], v15[3], v14[0], v14[1], v8[0], v8[1], v12[0], v12[1]);
				v34 = fla((fp as u64).wrapping_add(19456), 4);
				cpyw((fp as u64).wrapping_add(12544), (fp as u64).wrapping_add(19456), &v22, 32);
				break 'b5;
			} else {
				if5217d54a800daf4(cx, fp.wrapping_add(14336), v22[0], v22[1], v26, v14[0], v14[1], v8[0], v8[1], v12[0], v12[1]);
				v38 = fla((fp as u64).wrapping_add(19456), 4);
				cpyw((fp as u64).wrapping_add(12544), (fp as u64).wrapping_add(19456), &v22, 32);
				break 'b5;
			}
		}
		v41 = fla((fp as u64).wrapping_add(14336), 104);
		cpy(at((fp as u64).wrapping_add(14336), iota(0), 104), l64(v15), &v22, 104);
		v43 = fla((fp as u64).wrapping_add(14376), 104);
		v44 = ld_u32(((fp as u64).wrapping_add(14376)) as *const u8, iota(0), 104);
		v45 = fla((fp as u64).wrapping_add(14432), 104);
		v46 = ld_u32(((fp as u64).wrapping_add(14432)) as *const u8, iota(0), 104);
		{ let c0: R<2> = add_r(v44, mul_r(add_r(mul_r(add_r(mul_r(v14, v46), v12), splat(6u32 as u32)), v8), splat(128u32 as u32))); i08bfb693bd38184a(cx, fp.wrapping_add(14336), v22[0], v22[1], a0[0], a0[1], a0[2], a0[3], v55, c0[0], c0[1]) };
		return ;
	} else {
		return ;
	}
}

/// `ic_data`, called.
pub(super) unsafe extern "C" fn if2266261b7333192(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let mut v3: R<2>;
	let mut v6: u64;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: bool;
	let mut v14: i64;
	let mut v16: R<2>;
	let mut v22: R<4>;
	let mut v26: R<4>;
	let mut v24: u64;
	'b3: {
		v3 = k;
		v6 = (l64(a0)[first(&v3) & 7] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v3, v8);
		v10 = any(&v9);
		if v10 {
			v14 = (((48u32 & ((!7u32)))) as i64);
			v16 = lda_u32_o(add64(a0, splat64(48u64 as u64)), v3);
			v22 = add64(a0, cat_w((lo::<2, 4>(add64(splat64(v14 as u64), mul64(sx64(v16), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
			v26 = v22;
			break 'b3;
		} else {
			v24 = i42c062d588453db8(cx, fp.wrapping_add(0), v3[0], v3[1], v6);
			v26 = splat64(v24 as u64);
			break 'b3;
		}
	}
	return v26;
}

/// `extra_col`, called.
pub(super) unsafe extern "C" fn if25da36de4a0c65b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v8: u32;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v23: R<2>;
	let mut v24: u32;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v28: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v45: u32;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v69: u32;
	'b4: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v12 = (l64(a0)[first(&v1) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			(v23, v24, v25, v26, v27) = (v1, 0u32, a1, splat(v8 as u32), v4);
			'l3: loop {
				'b9: {
					v28 = any(&v23);
					if v28 {
						v37 = lda_u32(add64(a0, splat64(24u64 as u64)), v23);
						v39 = clt_r(splat(v24 as u32), v37);
						v40 = and_r(v23, v39);
						v41 = any(&v40);
						if v41 {
							v45 = 64u32.wrapping_add(v24.wrapping_mul(16u32));
							v48 = lda_u32(add64(a0, splat64(((v45 as u64)) as u64)), v40);
							v49 = ceq_r(v48, splat(32u32 as u32));
							v50 = v49;
							v51 = and_r(v40, v50);
							v53 = bsl_r(v51, sub_r(v25, splat(1u32 as u32)), v25);
							v56 = bsl_r(v51, ceq_r(v25, splat(0u32 as u32)), v49);
							v57 = and_r(v40, v56);
							v61 = lda_u8(add64(a0, splat64(((v45.wrapping_add(8u32) as u64)) as u64)), v57);
							v63 = bsl_r(v57, v61, v26);
							v64 = orr_r(v27, v57);
							v65 = bic_r(v40, v64);
							v66 = any(&v65);
							if v66 {
								v69 = v24.wrapping_add(1u32);
								(v23, v24, v25, v26, v27) = (v65, v69, v53, v63, v64);
								continue 'l3;
							} else {
								(v30, v31, v32) = (v64, v53, v63);
								break 'b9;
							}
						} else {
							(v30, v31, v32) = (v27, v25, v26);
							break 'b9;
						}
					} else {
						(v30, v31, v32) = (v27, v25, v26);
						break 'b9;
					}
				}
				v33 = bic_r(v1, v30);
				v34 = bsl_r(v33, v31, v32);
				v21 = v34;
				break 'b4;
			}
		} else {
			v19 = i46435cf495ea0f93(cx, fp.wrapping_add(0), v1[0], v1[1], v12, a1[0], a1[1]);
			v21 = v19;
			break 'b4;
		}
	}
	return v21;
}

/// `consolidate_open_items_inner`, called.
pub(super) unsafe extern "C" fn if2721299c17b3c25(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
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
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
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
	let mut v101: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v114: R<2>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<2>;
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
	id61a63ee2e419770(cx, fp.wrapping_add(20480), v6[0], v6[1]);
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
				v60 = i8de33ad058794304(cx, fp.wrapping_add(27136), v52[0], v52[1], v58);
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
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 2])), splat(if v87 { u32::MAX } else { 0 }));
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
						v133 = (words2(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v52[0], v52[1], v80, v133);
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v52[0], v52[1]);
		return ;
	} else {
		return ;
	}
}

/// `phase_bloom_set`, called.
pub(super) unsafe extern "C" fn if285508a934c9626(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v3: R<2>;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v59: R<2>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v64: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v77: R<2>;
	v3 = k;
	v17 = add64(a2, splat64(24u64 as u64));
	v18 = lda_u32(v17, v3);
	v19 = bsl_r(v3, { let w0 = words2(a3); let w1 = words2(v18); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
	v20 = add64(a0, splat64(184u64 as u64));
	v21 = lda_u64(v20, v3);
	v22 = i412eecac046176e0(cx, fp.wrapping_add(18944), v3[0], v3[1], v21[0], v21[1], v21[2], v21[3], v19[0], v19[1]);
	v23 = lda_u32(v17, v3);
	v26 = R(core::array::from_fn(|r| vshlq_u32(add_r(mul_r(v23, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
	(v28, v29) = (v3, splat(1u32 as u32));
	'l1: loop {
		'b6: {
			v30 = any(&v28);
			if v30 {
				v53 = clt_r(v29, v26);
				v54 = and_r(v28, v53);
				v55 = any(&v54);
				if v55 {
					v59 = bsl_r(v54, mul_r(v29, splat(2u32 as u32)), v29);
					(v28, v29) = (v54, v59);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v32 = add64(a2, splat64(40u64 as u64));
			v33 = lda_u64(v20, v3);
			v34 = lda_u32(v17, v3);
			v36 = { let c0: R<2> = bsl_r(v3, { let w0 = words2(a3); let w1 = words2(v34); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])); iaf2b70840d81957d(cx, fp.wrapping_add(18944), v3[0], v3[1], v32[0], v32[1], v32[2], v32[3], v33[0], v33[1], v33[2], v33[3], v22[0], v22[1], c0[0], c0[1]) };
			v37 = { let c0: R<2> = splat(0u32 as u32); ic8942f42a3753fd5(cx, fp.wrapping_add(18944), v3[0], v3[1], 0u64, c0[0], c0[1], v36[0], v36[1], v36[2], v36[3]) };
			v38 = lda_u64(v20, v3);
			v39 = mul_r(v19, v29);
			v41 = lo::<2, 4>(shr64(v36, (32u64 as u32) % 64));
			v45 = { let c0: R<2> = add_r(v39, and_r(v41, sub_r(v29, splat(1u32 as u32)))); iad2d28bb85984f9f(cx, fp.wrapping_add(18944), v3[0], v3[1], a1[0], a1[1], a1[2], a1[3], v38[0], v38[1], v38[2], v38[3], v29[0], v29[1], c0[0], c0[1]) };
			v46 = lo::<2, 4>(v37);
			v48 = cne_r(v46, splat(0u32 as u32));
			v49 = and_r(v3, v48);
			v50 = any(&v49);
			if v50 {
				{ let a = l64(add64(a1, cat_w(v45, R([vdupq_n_u32(0); 2])))); let xs = words2(v46); let ys = [0; 8]; let b = bits(&v49); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_or((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				break 'b9;
			} else {
				break 'b9;
			}
		}
		v68 = lo::<2, 4>(shr64(v37, (32u64 as u32) % 64));
		v70 = cne_r(v68, splat(0u32 as u32));
		v71 = and_r(v3, v70);
		v72 = any(&v71);
		if v72 {
			{ let a = l64(add64(add64(a1, cat_w(v45, R([vdupq_n_u32(0); 2]))), splat64(4u64 as u64))); let xs = words2(v68); let ys = [0; 8]; let b = bits(&v71); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_or((xs[j] as u32), Relaxed) as _; } } regs2(o) };
			return ;
		} else {
			return ;
		}
	}
}

/// `drop_parts_clear_items`'s chunk of every lane.
pub(super) unsafe fn if2cdb23a4db33979(cx: Cx) {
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
	i90a633367d4db78b(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `by_cols`, called.
pub(super) unsafe extern "C" fn if2d89963c68e743d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v9: bool;
	let mut v10: R<4>;
	let mut v13: R<2>;
	let mut v14: u32;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v33: R<4>;
	let mut v35: u64;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v21: R<2>;
	let mut v51: u32;
	v0 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v9 = false;
	v10 = fla((fp as u64).wrapping_add(0), 104);
	cpy(at((fp as u64).wrapping_add(0), iota(0), 104), l64(a0), &v0, 104);
	(v13, v14, v15, v16) = (v0, 0u32, splat(if v9 { u32::MAX } else { 0 }), v5);
	'l1: loop {
		'b6: {
			v17 = any(&v13);
			if v17 {
				v25 = fla((fp as u64).wrapping_add(96), 104);
				v26 = ld_u32(((fp as u64).wrapping_add(96)) as *const u8, iota(0), 104);
				v28 = clt_r(splat(v14 as u32), v26);
				v29 = and_r(v13, v28);
				v30 = any(&v29);
				if v30 {
					v33 = add64(v10, splat64(80u64 as u64));
					v35 = ((v14 as u64)).wrapping_mul(4u64);
					v36 = add64(v33, splat64(v35 as u64));
					v37 = ld_u32(((fp as u64).wrapping_add(0).wrapping_add(80u64).wrapping_add((v35 as u64))) as *const u8, iota(0), 104);
					v38 = i40b03096a5ba4a9c(cx, fp.wrapping_add(5120), v29[0], v29[1], v10[0], v10[1], v10[2], v10[3], a1[0], a1[1], v37[0], v37[1]);
					v39 = ld_u32(((fp as u64).wrapping_add(0).wrapping_add(80u64).wrapping_add((v35 as u64))) as *const u8, iota(0), 104);
					v40 = i40b03096a5ba4a9c(cx, fp.wrapping_add(5120), v29[0], v29[1], v10[0], v10[1], v10[2], v10[3], a2[0], a2[1], v39[0], v39[1]);
					v42 = ne64(v38, v40);
					v43 = and_r(v29, v42);
					v45 = bsl_r(v43, lt64s(v38, v40), v15);
					v46 = orr_r(v16, v43);
					v47 = bic_r(v29, v46);
					v48 = any(&v47);
					if v48 {
						v51 = v14.wrapping_add(1u32);
						(v13, v14, v15, v16) = (v47, v51, v45, v46);
						continue 'l1;
					} else {
						(v19, v20) = (v46, v45);
						break 'b6;
					}
				} else {
					(v19, v20) = (v16, v15);
					break 'b6;
				}
			} else {
				(v19, v20) = (v16, v15);
				break 'b6;
			}
		}
		v21 = bic_r(v0, v19);
		return bsl_r(v21, clt_r(a1, a2), v20);
	}
}

/// `fx_rounds_own`, called.
pub(super) unsafe extern "C" fn if2e5b3f654d161ee(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	'b5: {
		v1 = k;
		v11 = (l64(a0)[first(&v1) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = (l64(a1)[first(&v1) & 7] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = ie18e90173722f3c3(cx, fp.wrapping_add(3072), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1]);
				v23 = cne_r(v22, splat(4294967295u32 as u32));
				v24 = v23;
				v25 = and_r(v1, v24);
				v27 = lda_u32(add64(a1, splat64(40u64 as u64)), v25);
				v29 = and_r(v23, cne_r(v27, splat(0u32 as u32)));
				v30 = v29;
				v31 = and_r(v1, v30);
				v32 = any(&v31);
				if v32 {
					v39 = lda_u32(add64(a1, splat64(36u64 as u64)), v31);
					v41 = add_r(mul_r(v39, splat(8u32 as u32)), v22);
					v43 = lda_u32_o(add64(a0, splat64(324u64 as u64)), v31);
					v49 = lda_u32_o(add64(a0, cat_w(add_r(add_r(v43, mul_r(splat(128u32 as u32), v41)), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v31);
					v51 = bsl_r(v31, cne_r(v49, splat(0u32 as u32)), v29);
					v54 = v51;
					break 'b6;
				} else {
					v54 = v29;
					break 'b6;
				}
			}
			v55 = v54;
			v56 = bic_r(v1, v55);
			v57 = bsl_r(v56, splat(4294967295u32 as u32), v22);
			v36 = v57;
			break 'b5;
		} else {
			v34 = i49ccc863f02140de(cx, fp.wrapping_add(0), v1[0], v1[1], v11, v15, a2[0], a2[1]);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

/// `wv_run_bound`, called.
pub(super) unsafe extern "C" fn if2f8e4e0efb13713(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v15: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: R<4>;
	let mut v99: u64;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v48: R<4>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v52: R<2>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v71: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v72: R<2>;
	let mut v90: R<4>;
	let mut v91: R<2>;
	let mut v96: R<2>;
	'b5: {
		v0 = k;
		v12 = add64(a0, splat64(208u64 as u64));
		v13 = fla((fp as u64).wrapping_add(11776), 56);
		cpy(at((fp as u64).wrapping_add(11776), iota(0), 56), l64(v12), &v0, 56);
		v15 = fla((fp as u64).wrapping_add(11828), 56);
		v16 = ld_u32(((fp as u64).wrapping_add(11828)) as *const u8, iota(0), 56);
		v17 = ceq_r(v16, splat(2u32 as u32));
		v18 = v17;
		v19 = and_r(v0, v18);
		v20 = fla((fp as u64).wrapping_add(11820), 56);
		v21 = ld_u32(((fp as u64).wrapping_add(11820)) as *const u8, iota(0), 56);
		v23 = and_r(v17, ceq_r(v21, splat(1u32 as u32)));
		v24 = v23;
		v25 = and_r(v0, v24);
		v26 = fla((fp as u64).wrapping_add(11816), 56);
		v27 = ld_u32(((fp as u64).wrapping_add(11816)) as *const u8, iota(0), 56);
		v30 = and_r(v23, cne_r(v27, splat(0u32 as u32)));
		v31 = and_r(v0, v30);
		v32 = bic_r(v0, v31);
		v33 = any(&v32);
		if v33 {
			v35 = fla((fp as u64).wrapping_add(9728), 4);
			v99 = (fp as u64).wrapping_add(9728);
			{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v32, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v37 = id17de8efaf290ce4(cx, fp.wrapping_add(11776), v32[0], v32[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1], v99);
			v39 = ceq_r(v37, splat(4294967295u32 as u32));
			v40 = and_r(v32, v39);
			v41 = orr_r(v31, v40);
			v42 = bic_r(v32, v41);
			v43 = any(&v42);
			if v43 {
				v48 = fla((fp as u64).wrapping_add(17408), 56);
				cpy(at((fp as u64).wrapping_add(17408), iota(0), 56), l64(v12), &v42, 56);
				v50 = ld_u64(((fp as u64).wrapping_add(17408)) as *const u8, iota(0), 56);
				v51 = fla((fp as u64).wrapping_add(17440), 56);
				v52 = ld_u32(((fp as u64).wrapping_add(17440)) as *const u8, iota(0), 56);
				v57 = lda_u32_o(add64(v50, mul64(cat_w(add_r(v52, a2), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v42);
				v58 = i7dded5eff5cf47b4(cx, fp.wrapping_add(19968), v42[0], v42[1], a0[0], a0[1], a0[2], a0[3], v57[0], v57[1]);
				v59 = add64(a0, splat64(224u64 as u64));
				v60 = lda_u64(v59, v42);
				v63 = lda_u32_o(add64(v60, cat_w(v37, R([vdupq_n_u32(0); 2]))), v42);
				(v66, v67, v68) = (v42, v63, splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v69 = any(&v66);
						if v69 {
							v75 = cne_r(v67, splat(0u32 as u32));
							v76 = and_r(v66, v75);
							v77 = any(&v76);
							if v77 {
								v80 = sub_r(v67, splat(1u32 as u32));
								v81 = i9218080dc29a5e05(cx, fp.wrapping_add(11776), v76[0], v76[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v58[0], v58[1], v58[2], v58[3], v80[0], v80[1]);
								v82 = v81;
								v83 = and_r(v76, v82);
								v85 = bsl_r(v83, add_r(v68, splat(1u32 as u32)), v68);
								v86 = bic_r(v76, v41);
								v87 = any(&v86);
								if v87 {
									v90 = lda_u64(v59, v86);
									v91 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(4 * r))));
									v96 = lda_u32(add64(v90, cat_w(add_r(v91, mul_r(splat(4u32 as u32), v80)), R([vdupq_n_u32(0); 2]))), v86);
									(v66, v67, v68) = (v86, v96, v85);
									continue 'l6;
								} else {
									v71 = v85;
									break 'b11;
								}
							} else {
								v71 = v68;
								break 'b11;
							}
						} else {
							v71 = v68;
							break 'b11;
						}
					}
					v72 = bsl_r(v42, v71, splat(0u32 as u32));
					v46 = v72;
					break 'b5;
				}
			} else {
				v46 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v46 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v46;
}

/// `merge_encsum_items_inner`, called.
pub(super) unsafe extern "C" fn if2fdb98db12fc189(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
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
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	id61a63ee2e419770(cx, fp.wrapping_add(20480), v6[0], v6[1]);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i8de33ad058794304(cx, fp.wrapping_add(27136), v60[0], v60[1], v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = i442226913c4cc1ed(cx, fp.wrapping_add(20480), v111[0], v111[1], v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v60[0], v60[1], v88, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v60[0], v60[1]);
		return ;
	} else {
		return ;
	}
}

/// `ch_rangeable`, called.
pub(super) unsafe extern "C" fn if32b8349bb77f8c9(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> bool {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v14: u32;
	let mut v18: u32;
	let mut v22: u32;
	let mut v23: bool;
	let mut v28: bool;
	let mut v26: bool;
	let mut v31: bool;
	let mut v34: bool;
	let mut v38: bool;
	let mut v41: bool;
	let mut v45: bool;
	let mut v48: bool;
	let mut v51: bool;
	let mut v54: bool;
	let mut v56: u32;
	let mut v57: bool;
	let mut v60: bool;
	'b3: {
		v0 = k;
		v14 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
		v18 = (((a0.wrapping_add(((a1.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(((a1.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
		v23 = (v14 == 2u32);
		if v23 {
			v28 = v23;
			break 'b3;
		} else {
			v26 = (v14 == 1u32);
			v28 = v26;
			break 'b3;
		}
	}
	'b6: {
		if v28 {
			v31 = (((v18 & 255u32)) == 255u32);
			v34 = v31;
			break 'b6;
		} else {
			v34 = v28;
			break 'b6;
		}
	}
	'b9: {
		if v34 {
			v38 = (((v18.wrapping_shr(8u32 as u32) & 255u32)) != 2u32);
			v41 = v38;
			break 'b9;
		} else {
			v41 = v34;
			break 'b9;
		}
	}
	'b12: {
		if v41 {
			v45 = (((v18.wrapping_shr(16u32 as u32) & 1u32)) == 0u32);
			v48 = v45;
			break 'b12;
		} else {
			v48 = v41;
			break 'b12;
		}
	}
	'b15: {
		if v48 {
			v51 = (((v18 & 536870912u32)) == 0u32);
			v54 = v51;
			break 'b15;
		} else {
			v54 = v48;
			break 'b15;
		}
	}
	'b18: {
		if v54 {
			v56 = (v22.count_ones() as u32);
			v57 = (v56 <= 2u32);
			v60 = v57;
			break 'b18;
		} else {
			v60 = v54;
			break 'b18;
		}
	}
	return v60;
}

/// `merge_encplan_inner`, called.
pub(super) unsafe extern "C" fn if3456bc3bff7b38d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v76: u32;
	let mut v77: bool;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: R<2>;
	let mut v94: u32;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v109: u64;
	let mut v110: u64;
	let mut v112: u64;
	let mut v116: u32;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: u64;
	let mut v123: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u64;
	let mut v142: u64;
	let mut v144: u64;
	v6 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7936);
	v50 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(56832), v6[0], v6[1]);
	v52 = (fp as u64).wrapping_add(73728);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = i21caf6f2fed31640(cx, fp.wrapping_add(56832), v6[0], v6[1], a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = i7ae4700ab417ae6a(cx, fp.wrapping_add(56832), v6[0], v6[1], v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v47) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v76 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v77 = (v76 != 0u32);
			if v77 {
				v84 = v77;
				break 'b5;
			} else {
				v81 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v82 = (v81 != 0u32);
				v84 = v82;
				break 'b5;
			}
		}
		if v84 {
			return ;
		} else {
			v89 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(8u32) as u32), a28);
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v6, v96);
			v98 = bic_r(v6, v97);
			v99 = any(&v98);
			if v99 {
				v102 = cne_r(v89, splat(0u32 as u32));
				v103 = and_r(v98, v102);
				v104 = orr_r(v97, v103);
				v105 = bic_r(v98, v104);
				v106 = any(&v105);
				if v106 {
					v109 = (fp as u64).wrapping_add(19968);
					v110 = (fp as u64).wrapping_add(26880);
					ia0a211cf326833a8(cx, fp.wrapping_add(56832), v105[0], v105[1], v49, v63, v66, false);
					v112 = (fp as u64).wrapping_add(76800);
					core::ptr::copy((v112 as u64) as *const u8, (v110 as u64) as *mut u8, 216);
					core::ptr::copy((v110 as u64) as *const u8, (v109 as u64) as *mut u8, 216);
					v116 = (((v110.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
					v117 = (fp as u64).wrapping_add(33792);
					v118 = v63.wrapping_add(4u64);
					v119 = (((v118 as u64)) as *const u32).read_unaligned();
					v120 = ifb64803d849ff25c(cx, fp.wrapping_add(56832), v105[0], v105[1], v49, v119);
					v121 = (fp as u64).wrapping_add(35840);
					i9bfe04c43c9cc5c3(cx, fp.wrapping_add(56832), v105[0], v105[1], v120, v116);
					v123 = (fp as u64).wrapping_add(59904);
					core::ptr::copy((v123 as u64) as *const u8, (v121 as u64) as *mut u8, 64);
					core::ptr::copy((v121 as u64) as *const u8, (v117 as u64) as *mut u8, 64);
					v126 = (((v118 as u64)) as *const u32).read_unaligned();
					v127 = ifb64803d849ff25c(cx, fp.wrapping_add(56832), v105[0], v105[1], v49, v126);
					v128 = (fp as u64).wrapping_add(38144);
					v130 = (((v63.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v131 = ifb64803d849ff25c(cx, fp.wrapping_add(56832), v105[0], v105[1], v49, v130);
					v132 = (fp as u64).wrapping_add(56832);
					core::ptr::copy((v117 as u64) as *const u8, (v132 as u64) as *mut u8, 64);
					v134 = (((v132 as u64)) as *const u64).read_unaligned();
					v136 = (((v134.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v137 = (fp as u64).wrapping_add(41472);
					i55d49e02a691170f(cx, fp.wrapping_add(56832), v105[0], v105[1], v131, v109, v136);
					v139 = (fp as u64).wrapping_add(70656);
					core::ptr::copy((v139 as u64) as *const u8, (v137 as u64) as *mut u8, 104);
					core::ptr::copy((v137 as u64) as *const u8, (v128 as u64) as *mut u8, 104);
					v142 = (fp as u64).wrapping_add(44800);
					i405eb36e858cfef8(cx, fp.wrapping_add(56832), v105[0], v105[1], v109, v117, v127, v128);
					v144 = (fp as u64).wrapping_add(89088);
					core::ptr::copy((v144 as u64) as *const u8, (v142 as u64) as *mut u8, 360);
					i8caa7d8990eae91b(cx, fp.wrapping_add(56832), v105[0], v105[1], v142, v127, v74);
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `state_get`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn if34589da4ce5e21a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v0: R<2>;
	let mut v5: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v11: R<2>;
	let mut v12: R<4>;
	let mut v14: R<4>;
	let mut v16: R<4>;
	let mut v19: R<4>;
	let mut v23: R<4>;
	let mut v26: R<4>;
	'b5: {
		v0 = k;
		v5 = (l64(a0)[first(&v0) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			'b6: {
				v11 = id857d918a69823db(cx, fp.wrapping_add(9728), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1]);
				v12 = fla((fp as u64).wrapping_add(6400), 80);
				if v9 {
					i12cad7b607542d85(cx, fp.wrapping_add(9728), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], v11[0], v11[1]);
					v19 = fla((fp as u64).wrapping_add(18432), 80);
					cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(18432), &v0, 80);
					break 'b6;
				} else {
					i4ef657b8f2763438(cx, fp.wrapping_add(9728), v0[0], v0[1], v5, v11[0], v11[1]);
					v23 = fla((fp as u64).wrapping_add(18432), 80);
					cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(18432), &v0, 80);
					break 'b6;
				}
			}
			v26 = i40b03096a5ba4a9c(cx, fp.wrapping_add(9728), v0[0], v0[1], v12[0], v12[1], v12[2], v12[3], a2[0], a2[1], a3[0], a3[1]);
			v16 = v26;
			break 'b5;
		} else {
			v14 = i4ac9b10ce3399165(cx, fp.wrapping_add(0), v0[0], v0[1], v5, a1[0], a1[1], a2[0], a2[1], a3[0], a3[1]);
			v16 = v14;
			break 'b5;
		}
	}
	return v16;
}

/// `phase_pscan`, called.
pub(super) unsafe extern "C" fn if35efa12ba215f4d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u32, a4: u64, a5: u64) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v3: R<2>;
	let mut v16: R<4>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: u32;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v25: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v55: R<4>;
	let mut v58: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v99: R<4>;
	let mut v101: R<2>;
	let mut v107: R<4>;
	let mut v111: u64;
	let mut v112: u32;
	let mut v113: u32;
	let mut v114: R<2>;
	let mut v72: R<4>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v67: R<4>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v84: R<4>;
	let mut v86: R<2>;
	let mut v89: R<4>;
	let mut v90: R<2>;
	let mut v96: u32;
	v3 = k;
	v16 = lda_u64(a0, v3);
	v18 = lda_u32_o(add64(v16, splat64(0u64 as u64)), v3);
	(v20, v21, v22) = (v3, 0u32, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v23 = any(&v20);
			if v23 {
				v33 = clt_r(splat(v21 as u32), v18);
				v34 = and_r(v20, v33);
				v35 = any(&v34);
				if v35 {
					'b13: {
						v38 = add_r(splat(v21 as u32), a2);
						v40 = clt_r(v38, v18);
						v41 = and_r(v34, v40);
						v42 = bic_r(v34, v40);
						v43 = lda_u64(a0, v41);
						v45 = lda_u32(add64(a0, splat64(52u64 as u64)), v41);
						v46 = mul_r(splat(4u32 as u32), v38);
						v50 = lda_u32(add64(v43, cat_w(add_r(v45, v46), R([vdupq_n_u32(0); 2]))), v41);
						v51 = bsl_r(v42, splat(0u32 as u32), v50);
						v52 = fla((fp as u64).wrapping_add(4608), 8);
						v53 = fla((fp as u64).wrapping_add(4864), 8);
						id7a26ec7e1edda0b(cx, fp.wrapping_add(5632), v34[0], v34[1], v51[0], v51[1], a2[0], a2[1], a3, a4);
						v55 = fla((fp as u64).wrapping_add(8704), 8);
						cpyb((fp as u64).wrapping_add(4864), (fp as u64).wrapping_add(8704), &v34, 8);
						cpyb((fp as u64).wrapping_add(4608), (fp as u64).wrapping_add(4864), &v34, 8);
						v58 = any(&v41);
						if v58 {
							'b14: {
								v62 = cne_r(v51, splat(0u32 as u32));
								v63 = and_r(v41, v62);
								v64 = any(&v63);
								if v64 {
									v72 = lda_u64(a0, v63);
									v74 = lda_u32(add64(a0, splat64(56u64 as u64)), v63);
									v75 = ld_u32(((fp as u64).wrapping_add(4608)) as *const u8, iota(0), 8);
									sta_u32(add64(v72, cat_w(add_r(v74, mul_r(splat(4u32 as u32), add_r(v22, v75))), R([vdupq_n_u32(0); 2]))), v63, v38);
									break 'b14;
								} else {
									break 'b14;
								}
							}
							v84 = lda_u64(a0, v41);
							v86 = lda_u32(add64(a0, splat64(24u64 as u64)), v41);
							v89 = add64(v84, cat_w(add_r(v86, v46), R([vdupq_n_u32(0); 2])));
							v90 = ld_u32(((fp as u64).wrapping_add(4608)) as *const u8, iota(0), 8);
							sta_u32(v89, v41, sub_r(add_r(add_r(v22, v90), v51), splat(1u32 as u32)));
							break 'b13;
						} else {
							break 'b13;
						}
					}
					v67 = fla((fp as u64).wrapping_add(4612), 8);
					v68 = ld_u32(((fp as u64).wrapping_add(4612)) as *const u8, iota(0), 8);
					v70 = bsl_r(v34, add_r(v22, v68), v22);
					if v35 {
						v96 = v21.wrapping_add(a3);
						(v20, v21, v22) = (v34, v96, v70);
						continue 'l1;
					} else {
						v25 = v70;
						break 'b6;
					}
				} else {
					v25 = v22;
					break 'b6;
				}
			} else {
				v25 = v22;
				break 'b6;
			}
		}
		v27 = cne_r(a2, splat(0u32 as u32));
		v28 = and_r(v3, v27);
		v29 = bic_r(v3, v28);
		v30 = any(&v29);
		if v30 {
			v99 = lda_u64(a0, v29);
			v101 = lda_u32(add64(a0, splat64(56u64 as u64)), v29);
			sta_u32_o(add64(v99, cat_w(add_r(v101, mul_r(splat(4u32 as u32), v25)), R([vdupq_n_u32(0); 2]))), v29, v18);
			v107 = lda_u64(a0, v29);
			sta_u32_o(add64(v107, splat64(20u64 as u64)), v29, v25);
			v111 = (((a1.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
			v112 = (v111 as u32);
			v113 = (words2(v25)[first(&v29) & 7] as u32);
			v114 = i4907d06f50ff1095(cx, fp.wrapping_add(5632), v29[0], v29[1], a1, a5, 1u32, v112, v113);
			return ;
		} else {
			return ;
		}
	}
}

/// `clif_f17_end_of`, called.
#[inline]
pub(super) unsafe extern "C" fn if38f255174c324a9(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	v0 = k;
	v5 = i3532373df5913c75(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3);
	v6 = ic04078b1666f87d5(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3, v5[0], v5[1]);
	return v6;
}

/// `clif_f17_end`, called.
pub(super) unsafe extern "C" fn if3c6850724aa97a6(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v1: R<2>;
	let mut v11: R<2>;
	let mut v15: u64;
	let mut v16: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: u32;
	let mut v34: R<2>;
	let mut v35: R<2>;
	v1 = k;
	v11 = i4cb7c6bc3c6d2565(cx, fp.wrapping_add(3584), v1[0], v1[1], a0, a1, a2, a3[0], a3[1]);
	v15 = a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)));
	v16 = (((v15 as u64)) as *const u32).read_unaligned();
	v18 = clt_r(v11, splat(v16 as u32));
	v19 = bic_r(v1, v18);
	v20 = bsl_r(v19, splat(v16 as u32), v11);
	v21 = i4cb7c6bc3c6d2565(cx, fp.wrapping_add(3584), v1[0], v1[1], a0, a1, a2, a3[0], a3[1]);
	v22 = ic93f82079bb25fb7(cx, fp.wrapping_add(5632), v1[0], v1[1], a0, a1, a2, a3[0], a3[1]);
	v24 = lo::<2, 4>(shr64(v22, (32u64 as u32) % 64));
	v26 = { let c0: R<2> = (lo::<2, 4>(v22)); i958c5bda1bee2885(cx, fp.wrapping_add(5632), v1[0], v1[1], a0, a1, a2, v24[0], v24[1], c0[0], c0[1], 2u32, 3u32, a3[0], a3[1]) };
	v27 = add_r(v21, v26);
	v29 = clt_r(v27, v20);
	v30 = bic_r(v1, v29);
	v31 = bsl_r(v30, v27, v20);
	v32 = (((v15 as u64)) as *const u32).read_unaligned();
	v34 = clt_r(v31, splat(v32 as u32));
	v35 = bic_r(v1, v34);
	return bsl_r(v35, splat(v32 as u32), v31);
}


//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `delta_net_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ice3fba3536f7f22c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v10: R<2>;
	let mut v16: i32;
	let mut v18: u32;
	let mut v19: u64;
	let mut v22: R<4>;
	let mut v23: u32;
	let mut v29: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v27: bool;
	let mut v30: R<4>;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v38: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v42: u32;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v76: bool;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v78: R<2>;
	let mut v110: R<2>;
	let mut v91: R<4>;
	let mut v92: R<4>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	'b4: {
		v4 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v16 = 0i32;
		v18 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((0u32 < v18)) {
			(v22, v23) = (splat64(2611923443488327891u64 as u64), 0u32);
			'l3: loop {
				v24 = i2fc2862418b0198b(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v4, a1, a2, v23);
				v26 = i6707d5b2d76dc0e7(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v4, 0u64, 0u32, v22, v24);
				v27 = any(&v4);
				if v27 {
					v42 = v23.wrapping_add(1u32);
					if v27 {
						if ((v42 < v18)) {
							(v22, v23) = (v26, v42);
							continue 'l3;
						} else {
							v29 = v26;
							break 'b4;
						}
					} else {
						v29 = v26;
						break 'b4;
					}
				} else {
					v29 = v26;
					break 'b4;
				}
			}
		} else {
			v29 = splat64(2611923443488327891u64 as u64);
			break 'b4;
		}
	}
	v30 = id5365e1a4c6299fc(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v4, 0u64, 0u32, v29, 24301u64);
	v32 = (((v19.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v34 = v19.wrapping_add(((v32 as u64)));
	v36 = (((v19.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v38 = and_r((lo::<2, 4>(v30)), splat(v36 as u32));
	(v50, v51, v52, v53) = (v4, v38, splat(v16 as u32), v10);
	'l7: loop {
		'b15: {
			v57 = { let a = at(0u64.wrapping_add((v34 as u64)), v51, 4); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v50); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
			v59 = ceq_r(v57, splat(0u32 as u32));
			v60 = and_r(v50, v59);
			v61 = bsl_r(v60, splat((0i64 as i32) as u32), v52);
			v62 = orr_r(v53, v60);
			v63 = bic_r(v50, v62);
			v64 = any(&v63);
			if v64 {
				(v73, v74, v75) = (v63, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
				'l14: loop {
					'b22: {
						v76 = any(&v73);
						if v76 {
							v85 = and_r(clt_r(v74, splat(v18 as u32)), v75);
							v86 = and_r(v73, v85);
							v87 = any(&v86);
							if v87 {
								v91 = id02abe6c05a9edee(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v86, v19, sub_r(v57, splat(1u32 as u32)), v74);
								v92 = i8e37a737c8672a48(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v86, a1, a2, v74);
								v94 = bsl_r(v86, eq64(v91, v92), v75);
								v95 = bic_r(v86, v62);
								v96 = any(&v95);
								if v96 {
									v100 = bsl_r(v95, add_r(v74, splat(1u32 as u32)), v74);
									(v73, v74, v75) = (v95, v100, v94);
									continue 'l14;
								} else {
									v78 = v94;
									break 'b22;
								}
							} else {
								v78 = v75;
								break 'b22;
							}
						} else {
							v78 = v75;
							break 'b22;
						}
					}
					v79 = v78;
					v80 = and_r(v63, v79);
					v81 = any(&v80);
					if v81 {
						v103 = i2b11162b33ac0135(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v80, v19, v51);
						v104 = bsl_r(v80, v103, v61);
						v105 = orr_r(v62, v80);
						(v68, v69) = (v105, v104);
						break 'b15;
					} else {
						(v68, v69) = (v62, v61);
						break 'b15;
					}
				}
			} else {
				(v68, v69) = (v62, v61);
				break 'b15;
			}
		}
		v70 = bic_r(v50, v68);
		v71 = any(&v70);
		if v71 {
			v110 = bsl_r(v70, and_r(add_r(v51, splat(1u32 as u32)), splat(v36 as u32)), v51);
			if v71 {
				(v50, v51, v52, v53) = (v70, v110, v69, v68);
				continue 'l7;
			} else {
				return v69;
			}
		} else {
			return v69;
		}
	}
}

/// `po_price`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ice4f77b7638d2763(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<4>) {
	let mut v2: R<2>;
	let mut v14: R<2>;
	let mut v23: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v44: u32;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: u32;
	let mut v53: R<2>;
	let mut v56: R<4>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v86: R<4>;
	let mut v88: R<4>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v96: R<4>;
	let mut v97: R<4>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v105: R<4>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<4>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<4>;
	let mut v130: R<4>;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v136: R<4>;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v152: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v164: R<2>;
	let mut v167: R<4>;
	let mut v170: R<2>;
	let mut v172: R<4>;
	let mut v173: R<4>;
	let mut v174: R<4>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v182: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v189: R<4>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v196: R<4>;
	let mut v198: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: bool;
	let mut v207: R<2>;
	let mut v211: R<4>;
	let mut v212: R<4>;
	let mut v215: R<4>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: bool;
	'b3: {
		v2 = k;
		v14 = R([vdupq_n_u32(0); 2]);
		v23 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v25 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a1 as u64)) as *const u64).read_unaligned();
		v27 = fla((cx.fp as u64).wrapping_add(9472), 48);
		{ let i = words2(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(9472)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v29 = fla((cx.fp as u64).wrapping_add(9480), 48);
		{ let i = words2(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v31 = fla((cx.fp as u64).wrapping_add(9488), 48);
		{ let i = words2(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v33 = fla((cx.fp as u64).wrapping_add(9496), 48);
		{ let i = words2(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(9496)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v35 = fla((cx.fp as u64).wrapping_add(9504), 48);
		{ let i = words2(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(9504)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v37 = fla((cx.fp as u64).wrapping_add(9512), 48);
		{ let i = words2(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v39 = fla((cx.fp as u64).wrapping_add(9516), 48);
		{ let i = words2(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(9516)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v41 = id7658dbb468f4c00(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v2, a0, a1, a2);
		v42 = fla((cx.fp as u64).wrapping_add(11264), 4);
		v43 = i12e29afbdf160363(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v2, splat64(a0 as u64), splat64(a1 as u64), a2, a3, v42);
		v44 = v25.wrapping_add(1448u32);
		v46 = add_r(splat(v44 as u32), mul_r(splat(4u32 as u32), a2));
		v49 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v2, v46), 1);
		v50 = ceq_r(v49, v43);
		v51 = v25.wrapping_add(936u32);
		v53 = add_r(splat(v51 as u32), mul_r(splat(8u32 as u32), a2));
		v56 = ld_u64((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v2, v53), 1);
		v57 = i4401676f5c6a38d2(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v2, a0, a1, a2);
		v58 = ceq_r(v57, R([vdupq_n_u32(0); 2]));
		v59 = v58;
		v60 = and_r(v2, v59);
		v61 = any(&v60);
		if v61 {
			v63 = i189aafe210fd91cd(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v60, a0, a1, a2);
			v64 = i2771717c9633c105(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v60, v26, v63);
			v65 = bsl_r(v60, v64, v58);
			v68 = v65;
			break 'b3;
		} else {
			v68 = v58;
			break 'b3;
		}
	}
	'b6: {
		v69 = v68;
		v70 = and_r(v2, v69);
		v71 = any(&v70);
		if v71 {
			{ let i = words2(iota(0)); stj_u32(v70, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(9516)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			v74 = v50;
			v75 = and_r(v70, v74);
			v76 = bic_r(v70, v74);
			v78 = lt64(v56, splat64(65536u64 as u64));
			v79 = bic_r(v75, v78);
			{ let i = words2(iota(0)); stj_u64(v70, bsl_w(v76, splat64(65536u64 as u64), bsl_w(v79, splat64(65536u64 as u64), v56)), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			{ let i = words2(iota(0)); stj_u32(v70, orr_r(bsl_r(v76, splat(5u32 as u32), splat(7u32 as u32)), splat(128u32 as u32)), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			v86 = ld_u64(((cx.fp as u64).wrapping_add(9480)) as *const u8, iota(0), 48);
			{ let i = words2(iota(0)); stj_u64(v70, v86, |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			v88 = fla((cx.fp as u64).wrapping_add(14336), 48);
			cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(9472), &v70, 48);
			v92 = v70;
			break 'b6;
		} else {
			v92 = v14;
			break 'b6;
		}
	}
	v93 = bic_r(v2, v92);
	v94 = any(&v93);
	if v94 {
		'b11: {
			v96 = fla((cx.fp as u64).wrapping_add(12544), 4);
			v97 = fla((cx.fp as u64).wrapping_add(12800), 4);
			v98 = ica0108308ccdf627(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v93, splat64(a0 as u64), splat64(a1 as u64), a2, v96, v97);
			v99 = ceq_r(v98, splat(4294967295u32 as u32));
			v100 = v99;
			v101 = and_r(v93, v100);
			v102 = any(&v101);
			if v102 {
				v105 = if0e8dfacfaf52ecd(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v101, a0, a1, a2);
				v106 = id7658dbb468f4c00(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v101, a0, a1, a2);
				v107 = i8e396bb75031bb60(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v101, v26, v105, v106);
				v109 = bsl_r(v101, cne_r(v107, splat(4294967295u32 as u32)), v99);
				v112 = v109;
				break 'b11;
			} else {
				v112 = v99;
				break 'b11;
			}
		}
		v113 = v112;
		v114 = and_r(v93, v113);
		v115 = fla((cx.fp as u64).wrapping_add(14336), 48);
		cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(9472), &v114, 48);
		v117 = orr_r(v92, v114);
		v118 = bic_r(v93, v117);
		v119 = any(&v118);
		if v119 {
			'b18: {
				v121 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12800)) as *const u32).add(4 * r))));
				v123 = cne_r(v121, splat(4294967295u32 as u32));
				v124 = and_r(v118, v123);
				v125 = bic_r(v118, v123);
				v126 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12800)) as *const u32).add(4 * r))));
				v127 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
				v128 = bsl_r(v125, v127, v126);
				v129 = fla((cx.fp as u64).wrapping_add(11520), 4);
				v130 = i0d0049896d3fd8f1(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v118, v41, v43, v129);
				{ let i = words2(iota(0)); stj_u32(v118, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(9516)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
				v132 = i933f22a7c70f15d2(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v118, a0, v128, 0u64, 0u32);
				{ let i = words2(iota(0)); stj_u64(v118, v132, |j| (((cx.fp as u64).wrapping_add(9496)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
				v134 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11520)) as *const u32).add(4 * r))));
				v136 = i9eb6a49e5c1304fd(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v118, splat64(a0 as u64), v128, v130, v134, add64(v27, splat64(32u64 as u64)));
				{ let i = words2(iota(0)); stj_u64(v118, v136, |j| (((cx.fp as u64).wrapping_add(9472)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
				v138 = i4401676f5c6a38d2(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v118, a0, a1, a2);
				v140 = ceq_r(v138, R([vdupq_n_u32(0); 2]));
				v141 = and_r(v118, v140);
				v142 = any(&v141);
				if v142 {
					'b19: {
						{ let i = words2(iota(0)); stj_u64(v141, splat64(65536u64 as u64), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						{ let i = words2(iota(0)); stj_u32(v141, splat(5u32 as u32), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v147 = v50;
						v148 = and_r(v141, v147);
						v149 = any(&v148);
						if v149 {
							v157 = lt64(v56, splat64(65536u64 as u64));
							v158 = bic_r(v148, v157);
							{ let i = words2(iota(0)); stj_u64(v148, bsl_w(v158, splat64(65536u64 as u64), v56), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
							{ let i = words2(iota(0)); stj_u32(v148, splat(7u32 as u32), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
							break 'b19;
						} else {
							break 'b19;
						}
					}
					v164 = ld_u32(((cx.fp as u64).wrapping_add(9512)) as *const u8, iota(0), 48);
					{ let i = words2(iota(0)); stj_u32(v141, orr_r(v164, splat(128u32 as u32)), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v167 = ld_u64(((cx.fp as u64).wrapping_add(9480)) as *const u8, iota(0), 48);
					{ let i = words2(iota(0)); stj_u64(v141, v167, |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(9472), &v141, 48);
					v170 = orr_r(v117, v141);
					v152 = v170;
					break 'b18;
				} else {
					v152 = v117;
					break 'b18;
				}
			}
			v153 = bic_r(v118, v152);
			v154 = any(&v153);
			if v154 {
				'b26: {
					v172 = ld_u64(((cx.fp as u64).wrapping_add(9496)) as *const u8, iota(0), 48);
					v173 = fla((cx.fp as u64).wrapping_add(13568), 4);
					v174 = i74d4cae74c7d2449(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v153, splat64(a0 as u64), splat64(a1 as u64), a2, v128, v43, v172, v173);
					v175 = v50;
					v176 = bic_r(v153, v175);
					{ let i = words2(iota(0)); stj_u64(v153, bsl_w(v176, v174, v56), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v179 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(13568)) as *const u32).add(4 * r))));
					{ let i = words2(iota(0)); stj_u32(v153, bsl_r(v176, v179, splat(7u32 as u32)), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v182 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11264)) as *const u32).add(4 * r))));
					v184 = cne_r(v182, splat(0u32 as u32));
					v185 = and_r(v153, v184);
					v186 = any(&v185);
					if v186 {
						'b27: {
							v189 = ld_u64(((cx.fp as u64).wrapping_add(9480)) as *const u8, iota(0), 48);
							v191 = lt64(splat64(65536u64 as u64), v189);
							v192 = and_r(v185, v191);
							v193 = any(&v192);
							if v193 {
								{ let i = words2(iota(0)); stj_u64(v192, splat64(65536u64 as u64), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
								break 'b27;
							} else {
								break 'b27;
							}
						}
						v207 = ld_u32(((cx.fp as u64).wrapping_add(9512)) as *const u8, iota(0), 48);
						{ let i = words2(iota(0)); stj_u32(v185, orr_r(v207, splat(128u32 as u32)), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						break 'b26;
					} else {
						break 'b26;
					}
				}
				'b30: {
					v196 = ld_u64(((cx.fp as u64).wrapping_add(9480)) as *const u8, iota(0), 48);
					{ let i = words2(iota(0)); stj_u64(v153, v196, |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v198 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11264)) as *const u32).add(4 * r))));
					v200 = cne_r(v198, splat(0u32 as u32));
					v201 = bic_r(v153, v200);
					v202 = any(&v201);
					if v202 {
						v211 = i096165fa9900c944(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v201, a0, a1, a2, a3, v174);
						v212 = bsl_w(v201, v211, splat64(18446744073709551615u64 as u64));
						v215 = v212;
						break 'b30;
					} else {
						v215 = splat64(18446744073709551615u64 as u64);
						break 'b30;
					}
				}
				'b33: {
					v217 = ne64(v215, splat64(18446744073709551615u64 as u64));
					v218 = and_r(v153, v217);
					v219 = any(&v218);
					if v219 {
						{ let i = words2(iota(0)); stj_u64(v218, v215, |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						break 'b33;
					} else {
						break 'b33;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(9472), &v153, 48);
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

/// `cache_open_open_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ice51a19afaffd6e7(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v115: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = i9998e6e77c67fdf5(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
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
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words2(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_rel_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ice5da2406be24998(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u32, a4: u64) -> R<4> {
	let mut v3: R<2>;
	let mut v12: R<2>;
	let mut v17: u32;
	let mut v21: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v30: u32;
	let mut v31: R<2>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v53: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v89: R<2>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v108: R<2>;
	let mut v110: R<4>;
	'b4: {
		v3 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v17 = (a4 as u32);
		v21 = (((a0.wrapping_add(((a1.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((v21 != 0u64)) as i32)) != (0i64 as i32))) {
			(v37, v38, v39, v40, v41, v42) = (v3, splat(a1 as u32), splat64(0u64 as u64), splat(0u32 as u32), splat(0u32 as u32), v12);
			'l3: loop {
				'b7: {
					v43 = add_r(v38, splat(8u32 as u32));
					v46 = ld_u32(base_on(&v37, 0u64.wrapping_add((a0 as u64))), ix_on(v37, v43), 1);
					v47 = add_r(v38, splat(144u32 as u32));
					v50 = ld_u64(base_on(&v37, 0u64.wrapping_add((a0 as u64))), ix_on(v37, v47), 1);
					v51 = bsl_w(v37, v50, v39);
					v53 = and_r(clt_r(a2, v46), splat(1));
					v60 = cne_r(and_r(and_r(v53, and_r(ne64(v51, splat64(0u64 as u64)), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
					v61 = and_r(v37, v60);
					v62 = bic_r(v37, v60);
					v63 = any(&v61);
					if v63 {
						v65 = add_r(v38, splat(4u32 as u32));
						v68 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v65), 1);
						v71 = cne_r(and_r(v68, splat(64u32 as u32)), splat(0u32 as u32));
						v72 = bic_r(v61, v71);
						v73 = bsl_r(v72, v38, splat(v17 as u32));
						v75 = add_r(v73, (lo::<2, 4>(v51)));
						v76 = add_r(v38, splat(152u32 as u32));
						v79 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v76), 1);
						v80 = add_r(v38, splat(160u32 as u32));
						v83 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v80), 1);
						v85 = and_r(ne64(v79, splat64(0u64 as u64)), splat(1));
						v89 = and_r(and_r(v85, and_r(clt_r(a2, v83), splat(1))), splat(0xff));
						v91 = add_r(v38, (lo::<2, 4>(v79)));
						v94 = cne_r(v89, splat((0i64 as i32) as u32));
						v95 = bic_r(v61, v94);
						v97 = bsl_r(v61, bsl_r(v95, v75, v91), v38);
						v100 = v97;
						break 'b7;
					} else {
						v100 = v38;
						break 'b7;
					}
				}
				v101 = bsl_r(v62, v100, v40);
				v102 = bsl_r(v62, v46, v41);
				v103 = orr_r(v42, v62);
				v104 = bic_r(v37, v103);
				v105 = any(&v104);
				if v105 {
					(v37, v38, v39, v40, v41, v42) = (v104, v100, v51, v101, v102, v103);
					continue 'l3;
				} else {
					v108 = sub_r(a2, v102);
					v110 = i5fa8c407e0023c38(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, add_r(v101, splat(40u32 as u32)), v108, a3);
					v35 = v110;
					break 'b4;
				}
			}
		} else {
			v30 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v31 = sub_r(a2, splat(v30 as u32));
			v33 = i84634076ed41b79f(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, a1.wrapping_add(40u32), v31, a3);
			v35 = v33;
			break 'b4;
		}
	}
	return v35;
}

/// `src_cmp`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iceddf67e6c51f132(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v10: i32;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<4>;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v33: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v46: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v68: R<2>;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v10 = 0i32;
		v14 = (l64(a0)[first(&v1) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = any(&v17);
		if v18 {
			v20 = add64(a0, splat64(184u64 as u64));
			v21 = lda_u64(v20, v1);
			v23 = lda_u32(add64(v21, splat64(0u64 as u64)), v1);
			(v29, v30, v31, v32) = (v1, splat(0u32 as u32), splat(v10 as u32), v5);
			'l3: loop {
				'b9: {
					v33 = any(&v29);
					if v33 {
						v41 = clt_r(v30, v23);
						v42 = and_r(v29, v41);
						v43 = any(&v42);
						if v43 {
							v46 = lda_u64(v20, v42);
							v50 = lda_u8(add64(v46, cat_w(add_r(splat(48u32 as u32), v30), R([vdupq_n_u32(0); 2]))), v42);
							v51 = v50;
							v52 = i748f21cf8c9fab23(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v42, a0, a1, v51);
							v53 = i748f21cf8c9fab23(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v42, a0, a2, v51);
							v55 = ne64(v52, v53);
							v56 = and_r(v42, v55);
							v58 = lt64s(v52, v53);
							v59 = bic_r(v56, v58);
							v61 = bsl_r(v56, bsl_r(v59, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32)), v31);
							v62 = orr_r(v32, v56);
							v63 = bic_r(v42, v62);
							v64 = any(&v63);
							if v64 {
								v68 = bsl_r(v63, add_r(v30, splat(1u32 as u32)), v30);
								(v29, v30, v31, v32) = (v63, v68, v61, v62);
								continue 'l3;
							} else {
								(v35, v36) = (v62, v61);
								break 'b9;
							}
						} else {
							(v35, v36) = (v32, v31);
							break 'b9;
						}
					} else {
						(v35, v36) = (v32, v31);
						break 'b9;
					}
				}
				v37 = bic_r(v1, v35);
				v38 = bsl_r(v37, splat((0i64 as i32) as u32), v36);
				v27 = v38;
				break 'b4;
			}
		} else {
			v25 = ib44e3d773f3bd6d2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v14, a1, a2);
			v27 = v25;
			break 'b4;
		}
	}
	return v27;
}

/// `seq_val`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icf0e32ebaf69cbd9(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v7: u32;
	let mut v9: u32;
	let mut v10: R<4>;
	let mut v14: R<4>;
	let mut v15: R<4>;
	let mut v18: R<4>;
	'b3: {
		v0 = k;
		v7 = (((a1 as u64)) as *const u32).read_unaligned();
		v9 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v10 = i98f7d2fe6ad78e42(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v0, a0, a1, a2);
		if ((v7 == 0u32)) {
			v14 = if765e60af49033ed(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v0, a0, a1, a2, ((v9 >= 3u32)));
			v15 = i4a9ca4c596b33c8f(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v0, v9, v10, v14);
			v18 = v15;
			break 'b3;
		} else {
			v18 = v10;
			break 'b3;
		}
	}
	return v18;
}

/// `kill_place`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icf740f08a3e7d08a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: u32, a5: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v11: u32;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v35: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v58: R<2>;
	let mut v63: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v92: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v67: R<2>;
	v0 = k;
	v11 = a4.wrapping_mul(16u32);
	v13 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(splat(v11 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), splat(v11 as u32));
	v15 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(splat(a4 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), splat(a4 as u32));
	v17 = add_r(a2, mul_r(splat(4u32 as u32), a5));
	v20 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v0, v17), 1);
	v22 = add_r(v13, sub_r(a5, v15));
	v25 = clt_r(sub_r(a3, v13), splat(v11 as u32));
	v26 = bic_r(v0, v25);
	v28 = bsl_r(v26, add_r(v13, splat(v11 as u32)), a3);
	(v30, v31, v32) = (v0, v13, v22);
	'l1: loop {
		'b6: {
			v33 = any(&v30);
			if v33 {
				v38 = clt_r(v31, v28);
				v39 = and_r(v30, v38);
				v40 = any(&v39);
				if v40 {
					'b10: {
						v44 = ceq_r(v31, v15);
						v45 = and_r(v39, v44);
						v46 = bic_r(v39, v45);
						v47 = any(&v46);
						if v47 {
							v52 = clt_r(sub_r(v28, v31), splat(a4 as u32));
							v53 = bic_r(v46, v52);
							v55 = bsl_r(v53, add_r(v31, splat(a4 as u32)), v28);
							(v60, v61, v62) = (v46, v31, v55);
							'l9: loop {
								'b17: {
									v63 = any(&v60);
									if v63 {
										v70 = clt_r(v61, v62);
										v71 = and_r(v60, v70);
										v72 = any(&v71);
										if v72 {
											v76 = R(core::array::from_fn(|r| vshlq_u32(add_r(v61, v62).0[r], vdupq_n_s32(-1))));
											v78 = add_r(a2, mul_r(splat(4u32 as u32), v76));
											v81 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v71, v78), 1);
											v82 = i15d3e2ef3ce3d1dd(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v71, a0, v81, v20);
											v83 = v82;
											v84 = and_r(v71, v83);
											v85 = bic_r(v71, v83);
											v87 = bsl_r(v84, add_r(v76, splat(1u32 as u32)), v61);
											v88 = bsl_r(v85, v76, v62);
											(v60, v61, v62) = (v71, v87, v88);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v67 = bsl_r(v46, add_r(v32, sub_r(v61, v31)), v32);
								v58 = v67;
								break 'b10;
							}
						} else {
							v58 = v32;
							break 'b10;
						}
					}
					if v40 {
						v92 = bsl_r(v39, add_r(v31, splat(a4 as u32)), v31);
						(v30, v31, v32) = (v39, v92, v58);
						continue 'l1;
					} else {
						v35 = v58;
						break 'b6;
					}
				} else {
					v35 = v32;
					break 'b6;
				}
			} else {
				v35 = v32;
				break 'b6;
			}
		}
		return v35;
	}
}

/// `semi_change_semi_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icf95b88dcd460e31(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v115: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = i9998e6e77c67fdf5(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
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
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words2(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `state_owner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icfb7be0f9e7c4127(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v6: u32;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v14: R<2>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v6 = 0u32;
	(v8, v9, v10, v11) = (v0, splat(a1 as u32), splat(v6 as u32), v4);
	'l1: loop {
		'b6: {
			v12 = any(&v8);
			if v12 {
				v18 = cne_r(v9, splat(4294967295u32 as u32));
				v19 = and_r(v8, v18);
				v20 = any(&v19);
				if v20 {
					v23 = fla((cx.fp as u64).wrapping_add(6400), 80);
					v24 = fla((cx.fp as u64).wrapping_add(8960), 80);
					i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v19, a0, v9);
					v26 = fla((cx.fp as u64).wrapping_add(20992), 80);
					cpyb((cx.fp as u64).wrapping_add(8960), (cx.fp as u64).wrapping_add(20992), &v19, 80);
					cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(8960), &v19, 80);
					v29 = fla((cx.fp as u64).wrapping_add(6444), 80);
					v30 = ld_u32(((cx.fp as u64).wrapping_add(6444)) as *const u8, iota(0), 80);
					v32 = cge_r(splat(a2 as u32), v30);
					v33 = and_r(v19, v32);
					v34 = fla((cx.fp as u64).wrapping_add(6448), 80);
					v35 = ld_u32(((cx.fp as u64).wrapping_add(6448)) as *const u8, iota(0), 80);
					v37 = clt_r(splat(a2 as u32), v35);
					v38 = bic_r(v33, v37);
					v40 = bsl_r(v33, bsl_r(v38, splat(4294967295u32 as u32), v9), v10);
					v41 = orr_r(v11, v33);
					v42 = bic_r(v19, v41);
					v43 = fla((cx.fp as u64).wrapping_add(6452), 80);
					v44 = ld_u32(((cx.fp as u64).wrapping_add(6452)) as *const u8, iota(0), 80);
					v45 = bsl_r(v42, v44, v9);
					(v8, v9, v10, v11) = (v42, v45, v40, v41);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v14 = bic_r(v0, v11);
		return bsl_r(v14, splat(4294967295u32 as u32), v10);
	}
}

/// `wave_filter_scan_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icfc12245cab65278(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	ifd42b971ee3f077f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `src_diff`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icfd9812c11aa874b(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v5: R<2>;
	let mut v8: i32;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<4>;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v66: R<2>;
	let mut v69: R<4>;
	let mut v70: R<2>;
	let mut v71: R<4>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v75: R<4>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v67: R<2>;
	let mut v86: R<2>;
	'b5: {
		v2 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v8 = 0i32;
		v11 = (l64(a0)[first(&v2) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v17 = add64(a0, splat64(176u64 as u64));
				v18 = lda_u64(v17, v2);
				v20 = ne64(v18, splat64(0u64 as u64));
				v21 = and_r(v2, v20);
				v22 = any(&v21);
				if v22 {
					v28 = lda_u64(v17, v21);
					v30 = lda_u64(add64(v28, splat64(600u64 as u64)), v21);
					v36 = lda_u32(add64(v28, add64(v30, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 2])))), v21);
					(v39, v40) = (v21, v36);
					break 'b6;
				} else {
					(v39, v40) = (v5, splat(v8 as u32));
					break 'b6;
				}
			}
			v41 = bic_r(v2, v39);
			v42 = any(&v41);
			if v42 {
				'b13: {
					v44 = fla((cx.fp as u64).wrapping_add(7680), 80);
					v45 = fla((cx.fp as u64).wrapping_add(7168), 4);
					v46 = fla((cx.fp as u64).wrapping_add(7424), 1);
					v47 = fla((cx.fp as u64).wrapping_add(10240), 80);
					icc777ae81c38bc3e(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v41, a0, a1, v45, v46);
					v49 = fla((cx.fp as u64).wrapping_add(29696), 80);
					cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(29696), &v41, 80);
					cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(10240), &v41, 80);
					v52 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(7424)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 2]));
					v53 = v52;
					v54 = bic_r(v41, v53);
					v55 = any(&v54);
					if v55 {
						'b14: {
							v58 = fla((cx.fp as u64).wrapping_add(7744), 80);
							v59 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(7744)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
							v60 = v59;
							v61 = and_r(v54, v60);
							v62 = bic_r(v54, v60);
							v63 = any(&v61);
							if v63 {
								v69 = ld_u64(((cx.fp as u64).wrapping_add(7680)) as *const u8, iota(0), 80);
								v70 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(7168)) as *const u32).add(4 * r))));
								v71 = fla((cx.fp as u64).wrapping_add(7724), 80);
								v72 = ld_u32(((cx.fp as u64).wrapping_add(7724)) as *const u8, iota(0), 80);
								v73 = sub_r(v70, v72);
								v75 = lda_u64(add64(v69, splat64(600u64 as u64)), v61);
								v81 = lda_u32(add64(v69, add64(v75, cat_w(mul_r(splat(4u32 as u32), v73), R([vdupq_n_u32(0); 2])))), v61);
								v84 = v81;
								break 'b14;
							} else {
								v84 = splat(v8 as u32);
								break 'b14;
							}
						}
						v86 = bsl_r(v54, bsl_r(v62, splat((1i64 as i32) as u32), v84), splat((-1i64 as i32) as u32));
						v66 = v86;
						break 'b13;
					} else {
						v66 = splat((-1i64 as i32) as u32);
						break 'b13;
					}
				}
				v67 = bsl_r(v41, v66, v40);
				v26 = v67;
				break 'b5;
			} else {
				v26 = v40;
				break 'b5;
			}
		} else {
			v24 = i7cdf6b2a9cd1842f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v11, a1);
			v26 = v24;
			break 'b5;
		}
	}
	return v26;
}

/// `wv_xemit`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id028f04fb3163304(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<4>, a5: R<2>, a6: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<4>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	'b5: {
		v1 = k;
		v14 = (l64(a0)[first(&v1) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = (l64(a4)[first(&v1) & 7] as u64);
		v20 = eq64(a4, splat64(v18 as u64));
		v21 = bic_r(v1, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b6: {
				v26 = ne64(a4, splat64(0u64 as u64));
				v27 = and_r(v1, v26);
				v28 = any(&v27);
				if v28 {
					v35 = lda_u64(add64(a0, splat64(192u64 as u64)), v27);
					v37 = lda_u32(add64(a0, splat64(200u64 as u64)), v27);
					v38 = add_r(a5, a6);
					v40 = lda_u64(add64(a0, splat64(176u64 as u64)), v27);
					v44 = lda_u32(add64(v40, cat_w(add_r(a1, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v27);
					if536f82fff38658c(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v27, v35, v37, a4, v38, a3, v44, a2);
					break 'b6;
				} else {
					break 'b6;
				}
			}
			v48 = add_r(a6, splat(1u32 as u32));
			v32 = v48;
			break 'b5;
		} else {
			v30 = idb14c0939fae482c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v14, a1, a2, a3, v18, a5, a6);
			v32 = v30;
			break 'b5;
		}
	}
	return v32;
}

/// `runs_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id02abe6c05a9edee(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v10: R<2>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v28: R<4>;
	let mut v34: R<2>;
	v0 = k;
	v10 = add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2));
	v13 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v10), 1);
	v14 = add_r(splat(376u32 as u32), a2);
	v17 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v14), 1);
	v20 = cne_r(v17, splat(0u32 as u32));
	v21 = and_r(v0, v20);
	v22 = bic_r(v0, v20);
	v28 = lda_u64(add64(splat64(a0 as u64), add64(v13, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 2])))), v21);
	v34 = lda_u32(add64(splat64(a0 as u64), add64(v13, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 2])))), v22);
	return bsl_w(v22, sx64(v34), v28);
}

/// `probe_of_cols`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id032e778e1c434f1(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64, a3: R<2>, a4: u64, a5: u32) {
	let mut v0: R<2>;
	let mut v7: R<4>;
	let mut v8: u64;
	let mut v10: u64;
	let mut v13: R<4>;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	v0 = k;
	v7 = fla((cx.fp as u64).wrapping_add(6912), 368);
	v8 = (cx.fp as u64).wrapping_add(18688);
	if4feecd3ad48b354(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v0, a0, a1);
	v10 = (cx.fp as u64).wrapping_add(60416);
	core::ptr::copy((v10 as u64) as *const u8, (v8 as u64) as *mut u8, 368);
	cpy(at((cx.fp as u64).wrapping_add(6912), iota(0), 368), [(v8 as u64); 8], &v0, 368);
	v13 = fla((cx.fp as u64).wrapping_add(7216), 368);
	{ let i = words2(iota(0)); stj_u32(v0, splat(a5 as u32), |j| (((cx.fp as u64).wrapping_add(7216)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v15 = fla((cx.fp as u64).wrapping_add(7088), 368);
	{ let i = words2(iota(0)); stj_u64(v0, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(7088)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(7208), 368);
	{ let i = words2(iota(0)); stj_u32(v0, a3, |j| (((cx.fp as u64).wrapping_add(7208)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v19 = fla((cx.fp as u64).wrapping_add(7192), 368);
	{ let i = words2(iota(0)); stj_u64(v0, splat64(a4 as u64), |j| (((cx.fp as u64).wrapping_add(7192)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v21 = fla((cx.fp as u64).wrapping_add(7200), 368);
	{ let i = words2(iota(0)); stj_u64(v0, splat64(a4 as u64), |j| (((cx.fp as u64).wrapping_add(7200)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v23 = fla((cx.fp as u64).wrapping_add(30720), 368);
	cpyb((cx.fp as u64).wrapping_add(30720), (cx.fp as u64).wrapping_add(6912), &v0, 368);
	return ;
}

/// `text_len`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id04c8be64896b5a7(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: u32;
	let mut v6: R<4>;
	let mut v8: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v28: R<2>;
	v0 = k;
	v5 = 0u32;
	v6 = fla((cx.fp as u64).wrapping_add(768), 4);
	v8 = lda_u32(add64(a0, splat64(8u64 as u64)), v0);
	{ let i = words2(iota(0)); stj_u32(v0, v8, |j| (((cx.fp as u64).wrapping_add(768)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
	(v11, v12, v13) = (v0, splat(v5 as u32), splat(0u32 as u32));
	'l1: loop {
		v14 = any(&v11);
		if v14 {
			v16 = fla((cx.fp as u64).wrapping_add(1024), 4);
			v17 = ia425a34a6e6db00d(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v11, a0, v6, v16);
			v18 = bsl_r(v11, v17, v12);
			v19 = cne_r(v17, splat(0u32 as u32));
			v22 = and_r(v19, cne_r(v18, splat(4294967295u32 as u32)));
			v23 = and_r(v11, v22);
			v24 = any(&v23);
			if v24 {
				v28 = bsl_r(v23, add_r(v13, v18), v13);
				(v11, v12, v13) = (v23, v18, v28);
				continue 'l1;
			} else {
				return v13;
			}
		} else {
			return v13;
		}
	}
}

/// `k0_pass_count`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id0663410fa20f354(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i6a597c3351064bdc(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_encsum_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id067d5cc0880225d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = iac73e35336f06184(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v142 = i05904b3775913f34(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = splat(v43 as u32);
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), v145))[first(&v60) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `po_drawn`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id06a662aec204db0(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: R<2>) {
	let mut v4: R<2>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v20: u32;
	let mut v21: R<4>;
	let mut v24: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: u64;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v45: bool;
	let mut v47: u32;
	v4 = k;
	i206c165b85d79e4d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v4, a0, a1);
	v17 = eor_r(splat64(a2 as u64), mul64(cat_w(a3, R([vdupq_n_u32(0); 2])), splat64(11400714819323198485u64 as u64)));
	(v19, v20) = (v17, 63u32);
	'l1: loop {
		v21 = add64(v19, splat64(11400714819323198485u64 as u64));
		v24 = mul64(eor_r(v21, shr64(v21, (30u64 as u32) % 64)), splat64(13787848793156543929u64 as u64));
		v27 = mul64(eor_r(v24, shr64(v24, (27u64 as u32) % 64)), splat64(10723151780598845931u64 as u64));
		v29 = eor_r(v27, shr64(v27, (31u64 as u32) % 64));
		v31 = (v20.wrapping_add(1u32) as u64);
		v33 = lo::<2, 4>(bsl_w(v4, { let w0 = l64(v29); let w1 = l64(splat64(v31 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_rem(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
		v34 = add_r(a1, splat(24u32 as u32));
		v35 = add_r(v34, splat(v20 as u32));
		v37 = add64(splat64(a0 as u64), cat_w(v35, R([vdupq_n_u32(0); 2])));
		v38 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v35), 1);
		v39 = add_r(v34, v33);
		v41 = add64(splat64(a0 as u64), cat_w(v39, R([vdupq_n_u32(0); 2])));
		v42 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v39), 1);
		{ let i = words2(v35); stj_u8(v4, v42, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		{ let i = words2(v39); stj_u8(v4, v38, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v45 = any(&v4);
		if v45 {
			v47 = v20.wrapping_sub(1u32);
			if v45 {
				if ((v47 >= 1u32)) {
					(v19, v20) = (v21, v47);
					continue 'l1;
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

/// `cache_index_room`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id06cf60fa616db22(cx: Cx, k: R<2>, a0: u64) -> u32 {
	let mut v2: R<2>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u32;
	let mut v22: u32;
	let mut v20: u32;
	let mut v23: u32;
	let mut v25: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u32;
	let mut v39: u32;
	let mut v37: u32;
	let mut v45: u32;
	let mut v49: u32;
	let mut v51: u32;
	'b3: {
		v2 = k;
		v11 = a0.wrapping_add(360u64);
		v12 = (((v11 as u64)) as *const u64).read_unaligned();
		v13 = (v12 as u32);
		if ((v13 == 0u32)) {
			v22 = 0u32;
			break 'b3;
		} else {
			v20 = (((a0.wrapping_add(((v13.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v22 = v20;
			break 'b3;
		}
	}
	'b6: {
		v23 = 2u32.wrapping_mul(v22);
		v25 = (((a0.wrapping_add(368u64) as u64)) as *const u64).read_unaligned();
		v28 = 2u32.wrapping_mul((((v25 as u32)).wrapping_add(1u32)));
		v29 = (((v11 as u64)) as *const u64).read_unaligned();
		v30 = (v29 as u32);
		if ((v30 == 0u32)) {
			v39 = 0u32;
			break 'b6;
		} else {
			v37 = (((a0.wrapping_add(((v30.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v39 = v37;
			break 'b6;
		}
	}
	'b11: {
		if ((v28 > v39)) {
			'b12: {
				if ((v23 > 16u32)) {
					v49 = v23;
					break 'b12;
				} else {
					v49 = 16u32;
					break 'b12;
				}
			}
			v51 = 32u32.wrapping_add(4u32.wrapping_mul(v49));
			v45 = v51;
			break 'b11;
		} else {
			v45 = 0u32;
			break 'b11;
		}
	}
	return v45;
}

/// `probe_past`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id07d7bfcd787ad74(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v34: R<2>;
	'b5: {
		v0 = k;
		v7 = (l64(a0)[first(&v0) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = (l64(a1)[first(&v0) & 7] as u64);
		v13 = eq64(a1, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = orr_r(v10, v14);
		v16 = any(&v15);
		if v16 {
			v18 = add64(a0, splat64(352u64 as u64));
			v19 = lda_u32(v18, v0);
			v20 = cne_r(v19, splat(4294967295u32 as u32));
			v21 = v20;
			v22 = and_r(v0, v21);
			v23 = any(&v22);
			if v23 {
				v29 = lda_u32(v18, v22);
				v30 = i48dfc2651bb78ef1(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v22, a1, a2, v29);
				v32 = lda_u64(add64(a0, splat64(360u64 as u64)), v22);
				v34 = bsl_r(v22, ge64s(v30, v32), v20);
				v27 = v34;
				break 'b5;
			} else {
				v27 = v20;
				break 'b5;
			}
		} else {
			v25 = i8689bc3e2419a2df(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, v11, a2);
			v27 = v25;
			break 'b5;
		}
	}
	return v27;
}

/// `clif_f16_number`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id0eadb3a6c10702e(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v56: R<2>;
	let mut v60: R<2>;
	'b5: {
		v2 = k;
		v13 = (l64(a0)[first(&v2) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = (l64(a1)[first(&v2) & 7] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v2) & 7] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v2, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v30 = i0783f3ab1680bdc3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a0, a1, a2, 0u32, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
			v32 = i922ac44491f9db11(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v2, a0, v30, and_r(a3, splat(1023u32 as u32)), 1u32);
			v33 = lo::<2, 4>(v32);
			v38 = lda_u32(add64(a1, splat64((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
			v40 = clt_r(v33, v38);
			v41 = and_r(v2, v40);
			v42 = bic_r(v2, v41);
			v43 = any(&v42);
			if v43 {
				v49 = ida3859570897d8ad(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v42, a0, a1, a2, 0u32, a3);
				v50 = lo::<2, 4>(v49);
				v51 = sub_r(v33, v38);
				v56 = lda_u32(add64(a1, splat64((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v42);
				v60 = bsl_r(v42, add_r(add_r(v38, mul_r(v51, v56)), v50), v33);
				v47 = v60;
				break 'b5;
			} else {
				v47 = v33;
				break 'b5;
			}
		} else {
			v45 = ibab473cec8e7d472(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v13, v17, v22, a3);
			v47 = v45;
			break 'b5;
		}
	}
	return v47;
}

/// `rl_cell`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id1631a9945359bcd(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v8: R<2>;
	let mut v10: i64;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v43: u64;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v56: R<4>;
	let mut v60: R<4>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v63: R<4>;
	let mut v67: u32;
	let mut v68: R<4>;
	let mut v70: u64;
	let mut v71: R<4>;
	let mut v72: u32;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v75: u64;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v87: R<2>;
	let mut v88: R<4>;
	let mut v89: R<4>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<4>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v102: R<4>;
	let mut v106: R<4>;
	let mut v120: R<2>;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v123: R<2>;
	let mut v127: R<2>;
	let mut v129: R<4>;
	let mut v109: R<4>;
	let mut v112: u32;
	'b5: {
		v1 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v10 = 0i64;
		v20 = (l64(a0)[first(&v1) & 7] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = (l64(a1)[first(&v1) & 7] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			'b8: {
				v31 = idca24a367738dd89(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, a1, a2, a5);
				v33 = cne_r(v31, splat(4294967295u32 as u32));
				v34 = and_r(v1, v33);
				v35 = any(&v34);
				if v35 {
					'b9: {
						v41 = icbf8622d96c7c596(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v34, a0, a3, a4);
						v42 = fla((cx.fp as u64).wrapping_add(15616), 80);
						v43 = (l64(a0)[first(&v34) & 7] as u64);
						v45 = eq64(a0, splat64(v43 as u64));
						v46 = bic_r(v34, v45);
						v47 = any(&v46);
						if v47 {
							idde38e5e2da18c85(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v34, a0, v41);
							v56 = fla((cx.fp as u64).wrapping_add(27648), 80);
							cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v34, 80);
							break 'b9;
						} else {
							i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v34, v43, v41);
							v60 = fla((cx.fp as u64).wrapping_add(27648), 80);
							cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v34, 80);
							break 'b9;
						}
					}
					v63 = i48dfc2651bb78ef1(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v34, v42, a4, v31);
					(v50, v51) = (v34, v63);
					break 'b8;
				} else {
					(v50, v51) = (v8, splat64(v10 as u64));
					break 'b8;
				}
			}
			v52 = bic_r(v1, v50);
			v53 = any(&v52);
			if v53 {
				'b15: {
					if v53 {
						v67 = 0u32;
						'l14: loop {
							'b20: {
								v68 = fla((cx.fp as u64).wrapping_add(7168), 32);
								v70 = ((v67 as u64)).wrapping_mul(8u64);
								v71 = add64(v68, splat64(v70 as u64));
								v72 = 11u32.wrapping_add(v67);
								v73 = icbf8622d96c7c596(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v52, a0, a3, a4);
								v74 = fla((cx.fp as u64).wrapping_add(15616), 80);
								v75 = (l64(a0)[first(&v52) & 7] as u64);
								v77 = eq64(a0, splat64(v75 as u64));
								v78 = bic_r(v52, v77);
								v79 = any(&v78);
								if v79 {
									idde38e5e2da18c85(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v52, a0, v73);
									v102 = fla((cx.fp as u64).wrapping_add(27648), 80);
									cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v52, 80);
									break 'b20;
								} else {
									i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v52, v75, v73);
									v106 = fla((cx.fp as u64).wrapping_add(27648), 80);
									cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v52, 80);
									break 'b20;
								}
							}
							v109 = i48dfc2651bb78ef1(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v52, v74, a4, splat(v72 as u32));
							{ let i = words2(iota(0)); stj_u64(v52, v109, |j| (((cx.fp as u64).wrapping_add(7168).wrapping_add((v70 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
							if v53 {
								v112 = v67.wrapping_add(1u32);
								if v53 {
									if ((v112 < 4u32)) {
										v67 = v112;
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
				v87 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v52);
				v88 = fla((cx.fp as u64).wrapping_add(7168), 32);
				v89 = fla((cx.fp as u64).wrapping_add(8192), 12);
				v90 = ic58451efb7d3bd81(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v52, a0, v87, v88, v89);
				v92 = ceq_r(v90, R([vdupq_n_u32(0); 2]));
				v93 = and_r(v52, v92);
				v94 = bsl_w(v93, splat64((0i64 as i64) as u64), v51);
				v95 = orr_r(v50, v93);
				v96 = bic_r(v52, v95);
				v97 = any(&v96);
				if v97 {
					v120 = ld_u32(((cx.fp as u64).wrapping_add(8192)) as *const u8, iota(0), 12);
					v121 = i84c1659e310c7803(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v96, a0, v120);
					v122 = fla((cx.fp as u64).wrapping_add(8196), 12);
					v123 = ld_u32(((cx.fp as u64).wrapping_add(8196)) as *const u8, iota(0), 12);
					v127 = lda_u32(add64(v121, cat_w(add_r(v123, splat(324u32 as u32)), R([vdupq_n_u32(0); 2]))), v96);
					v129 = bsl_w(v96, cat_w(v127, R([vdupq_n_u32(0); 2])), v94);
					v39 = v129;
					break 'b5;
				} else {
					v39 = v94;
					break 'b5;
				}
			} else {
				v39 = v51;
				break 'b5;
			}
		} else {
			v37 = i1025f7aba72a99f0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v20, v24, a2, a3, a4, a5);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `wv_of_stratum`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id184f083cc8a8005(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: u32;
	let mut v11: bool;
	let mut v27: R<2>;
	let mut v15: u32;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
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

/// `rr_view`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id18ab976201eeddb(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64) {
	let mut v24: R<2>;
	let mut v49: u32;
	let mut v54: bool;
	let mut v77: u32;
	let mut v56: u64;
	let mut v58: u32;
	let mut v64: u64;
	let mut v66: u32;
	let mut v68: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v105: u32;
	let mut v109: u64;
	let mut v110: u32;
	let mut v111: bool;
	let mut v114: u64;
	let mut v116: u32;
	let mut v118: u64;
	let mut v120: u32;
	let mut v122: u64;
	let mut v124: u32;
	let mut v126: u64;
	let mut v127: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v133: u64;
	let mut v86: u8;
	let mut v87: u32;
	let mut v89: u8;
	let mut v90: u32;
	let mut v92: u8;
	let mut v93: u32;
	let mut v95: u32;
	let mut v97: u32;
	let mut v99: u8;
	let mut v102: u32;
	let mut v158: u32;
	let mut v159: u32;
	let mut v143: u32;
	let mut v163: u8;
	let mut v164: u32;
	let mut v168: u32;
	let mut v145: u64;
	let mut v194: u32;
	let mut v149: u32;
	let mut v174: u64;
	let mut v176: u32;
	let mut v180: u64;
	let mut v181: u32;
	let mut v183: u64;
	let mut v184: u32;
	let mut v186: u64;
	let mut v189: u64;
	let mut v191: u32;
	let mut v202: u32;
	let mut v151: u64;
	let mut v153: u32;
	let mut v156: u32;
	let mut v136: u32;
	let mut v206: u64;
	let mut v211: u32;
	let mut v137: u64;
	let mut v221: u32;
	let mut v231: u32;
	let mut v234: u32;
	let mut v214: u64;
	let mut v216: u32;
	let mut v219: u32;
	v24 = k;
	v49 = 0u32;
	'l1: loop {
		'b6: {
			(((a2.wrapping_add((((v49 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
			v54 = any(&v24);
			if v54 {
				v77 = v49.wrapping_add(1u32);
				if v54 {
					if ((v77 < 34u32)) {
						v49 = v77;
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
		'b29: {
			'b13: {
				v56 = a2.wrapping_add(4u64);
				v58 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				(((v56 as u64)) as *mut u32).write_unaligned(v58);
				(((a2.wrapping_add(76u64) as u64)) as *mut u32).write_unaligned(255u32);
				(((a2.wrapping_add(80u64) as u64)) as *mut u32).write_unaligned(14641u32);
				v64 = a2.wrapping_add(92u64);
				v66 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				(((v64 as u64)) as *mut u32).write_unaligned(v66);
				v68 = a2.wrapping_add(100u64);
				v70 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				(((v68 as u64)) as *mut u32).write_unaligned(v70.wrapping_add(1u32));
				v74 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v74 == 1414548820u32)) {
					v105 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					if ((v105 == 927092801u32)) {
						'b17: {
							v109 = a0.wrapping_add(60u64);
							v110 = (((v109 as u64)) as *const u32).read_unaligned();
							v111 = (v110 == 1u32);
							(((a2.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(17u32);
							v114 = a2.wrapping_add(20u64);
							v116 = (((a0.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
							(((v114 as u64)) as *mut u32).write_unaligned(v116);
							v118 = a2.wrapping_add(24u64);
							v120 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
							(((v118 as u64)) as *mut u32).write_unaligned(v120);
							v122 = a2.wrapping_add(28u64);
							v124 = (((a0.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
							(((v122 as u64)) as *mut u32).write_unaligned(v124);
							v126 = a2.wrapping_add(32u64);
							v127 = (((v109 as u64)) as *const u32).read_unaligned();
							(((v126 as u64)) as *mut u32).write_unaligned(v127);
							v129 = a2.wrapping_add(36u64);
							v131 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							(((v129 as u64)) as *mut u32).write_unaligned(v131);
							v133 = a2.wrapping_add(40u64);
							if v111 {
								v143 = 12u32;
								break 'b17;
							} else {
								v143 = 15u32;
								break 'b17;
							}
						}
						'b25: {
							(((v133 as u64)) as *mut u32).write_unaligned(v143);
							v145 = a2.wrapping_add(44u64);
							if v111 {
								v149 = 2863311531u32;
								break 'b25;
							} else {
								v149 = 2290649225u32;
								break 'b25;
							}
						}
						(((v145 as u64)) as *mut u32).write_unaligned(v149);
						v151 = a2.wrapping_add(96u64);
						v153 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						(((v151 as u64)) as *mut u32).write_unaligned(v153);
						v156 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
						v136 = v156;
						break 'b29;
					} else {
						break 'b13;
					}
				} else {
					break 'b13;
				}
			}
			v86 = (((a0.wrapping_add(36u64) as u64)) as *const u8).read_unaligned();
			v87 = (v86 as u32);
			v89 = (((a0.wrapping_add(37u64) as u64)) as *const u8).read_unaligned();
			v90 = (v89 as u32);
			v92 = (((a0.wrapping_add(38u64) as u64)) as *const u8).read_unaligned();
			v93 = (v92 as u32);
			v95 = (v87 | v90.wrapping_shl(4u32 as u32));
			v97 = (v95 | v93.wrapping_shl(8u32 as u32));
			v99 = (((a0.wrapping_add(10u64) as u64)) as *const u8).read_unaligned();
			v102 = (v97 | (((v99 as u32)).wrapping_shl(12u32 as u32)));
			(v158, v159) = (0u32, v102);
			'l16: loop {
				'b24: {
					v163 = (((a0.wrapping_add(((32u32.wrapping_add(v158) as u64))) as u64)) as *const u8).read_unaligned();
					v164 = (v163 as u32);
					v168 = (v159 | v164.wrapping_shl(16u32.wrapping_add(4u32.wrapping_mul(v158)) as u32));
					if v54 {
						v194 = v158.wrapping_add(1u32);
						if v54 {
							if ((v194 < 4u32)) {
								(v158, v159) = (v194, v168);
								continue 'l16;
							} else {
								break 'b24;
							}
						} else {
							break 'b24;
						}
					} else {
						break 'b24;
					}
				}
				(((a2.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(16u32);
				(((a2.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v168);
				v174 = a2.wrapping_add(20u64);
				v176 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
				(((v174 as u64)) as *mut u32).write_unaligned(v176);
				(((a2.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(1u32);
				v180 = a2.wrapping_add(28u64);
				v181 = 1u32.wrapping_add(v87);
				(((v180 as u64)) as *mut u32).write_unaligned(v181);
				v183 = a2.wrapping_add(32u64);
				v184 = v181.wrapping_add(v90);
				(((v183 as u64)) as *mut u32).write_unaligned(v184);
				v186 = a2.wrapping_add(36u64);
				(((v186 as u64)) as *mut u32).write_unaligned(v184.wrapping_add(v93));
				v189 = a2.wrapping_add(40u64);
				v191 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				(((v189 as u64)) as *mut u32).write_unaligned(v191);
				v202 = 0u32;
				'l28: loop {
					'b36: {
						v206 = a2.wrapping_add((((11u32.wrapping_add(v202) as u64)).wrapping_mul(4u64)));
						v211 = (((a0.wrapping_add(((48u32.wrapping_add(4u32.wrapping_mul(v202)) as u64))) as u64)) as *const u32).read_unaligned();
						(((v206 as u64)) as *mut u32).write_unaligned(v211);
						if v54 {
							v221 = v202.wrapping_add(1u32);
							if v54 {
								if ((v221 < 8u32)) {
									v202 = v221;
									continue 'l28;
								} else {
									break 'b36;
								}
							} else {
								break 'b36;
							}
						} else {
							break 'b36;
						}
					}
					v214 = a2.wrapping_add(96u64);
					v216 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
					(((v214 as u64)) as *mut u32).write_unaligned(v216);
					v219 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
					v136 = v219;
					break 'b29;
				}
			}
		}
		'b37: {
			v137 = a2.wrapping_add(120u64);
			if ((a1 > ((v136 as u64)))) {
				v231 = v136.wrapping_add(7u32).checked_div(8u32).unwrap_or(0).wrapping_mul(8u32);
				v234 = v231;
				break 'b37;
			} else {
				v234 = 0u32;
				break 'b37;
			}
		}
		(((v137 as u64)) as *mut u32).write_unaligned(v234);
		return ;
	}
}

/// `wave_retract_header_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id1aecb39001d26be(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v11: R<2>;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v92: R<2>;
	let mut v97: u32;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v108: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v121: R<2>;
	let mut v123: u64;
	let mut v124: u32;
	let mut v130: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v136: u32;
	let mut v140: u32;
	let mut v148: u32;
	let mut v143: u32;
	let mut v150: u32;
	let mut v151: u64;
	let mut v152: u32;
	let mut v155: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v161: u32;
	let mut v164: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v167: u64;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u64;
	let mut v184: u64;
	let mut v185: u32;
	let mut v186: u64;
	let mut v188: u32;
	let mut v190: u32;
	let mut v194: u32;
	let mut v176: u32;
	let mut v202: u32;
	let mut v197: u32;
	let mut v204: u32;
	let mut v205: u64;
	let mut v206: u32;
	let mut v209: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v215: u32;
	let mut v218: u64;
	let mut v219: u32;
	let mut v220: u64;
	let mut v221: u64;
	let mut v222: u32;
	let mut v223: u64;
	let mut v225: u64;
	let mut v238: u64;
	let mut v239: u32;
	let mut v240: u64;
	let mut v242: u32;
	let mut v244: u32;
	let mut v248: u32;
	let mut v230: u32;
	let mut v256: u32;
	let mut v251: u32;
	let mut v258: u32;
	let mut v259: u64;
	let mut v260: u32;
	let mut v263: u64;
	let mut v264: u32;
	let mut v265: u64;
	let mut v269: u32;
	let mut v272: u64;
	let mut v273: u32;
	let mut v274: u64;
	let mut v275: u64;
	let mut v276: u32;
	let mut v277: u64;
	let mut v279: u64;
	let mut v292: u64;
	let mut v293: u32;
	let mut v294: u64;
	let mut v296: u32;
	let mut v298: u32;
	let mut v302: u32;
	let mut v284: u32;
	let mut v310: u32;
	let mut v305: u32;
	let mut v312: u32;
	let mut v313: u64;
	let mut v314: u32;
	let mut v317: u64;
	let mut v318: u32;
	let mut v319: u64;
	let mut v323: u32;
	let mut v326: u64;
	let mut v327: u32;
	let mut v328: u64;
	let mut v329: u64;
	let mut v330: u32;
	let mut v331: u64;
	let mut v333: u64;
	let mut v346: u64;
	let mut v347: u32;
	let mut v348: u64;
	let mut v350: u32;
	let mut v352: u32;
	let mut v356: u32;
	let mut v338: u32;
	let mut v364: u32;
	let mut v359: u32;
	let mut v366: u32;
	let mut v367: u64;
	let mut v368: u32;
	let mut v371: u64;
	let mut v372: u32;
	let mut v373: u64;
	let mut v377: u32;
	let mut v380: u64;
	let mut v381: u32;
	let mut v382: u64;
	let mut v383: u64;
	let mut v384: u32;
	let mut v385: u64;
	let mut v387: u64;
	let mut v400: u64;
	let mut v401: u32;
	let mut v402: u64;
	let mut v404: u32;
	let mut v406: u32;
	let mut v410: u32;
	let mut v392: u32;
	let mut v418: u32;
	let mut v413: u32;
	let mut v420: u32;
	let mut v421: u64;
	let mut v422: u32;
	let mut v425: u64;
	let mut v426: u32;
	let mut v427: u64;
	let mut v431: u32;
	let mut v434: u64;
	let mut v435: u32;
	let mut v436: u64;
	let mut v437: u64;
	let mut v438: u32;
	let mut v439: u64;
	let mut v441: u64;
	let mut v454: u64;
	let mut v455: u32;
	let mut v456: u64;
	let mut v458: u32;
	let mut v460: u32;
	let mut v464: u32;
	let mut v446: u32;
	let mut v472: u32;
	let mut v467: u32;
	let mut v474: u32;
	let mut v475: u64;
	let mut v476: u32;
	let mut v479: u64;
	let mut v480: u32;
	let mut v481: u64;
	let mut v485: u32;
	let mut v488: u64;
	let mut v489: u32;
	let mut v490: u64;
	let mut v491: u64;
	let mut v492: u32;
	let mut v493: u64;
	let mut v495: u64;
	let mut v508: u64;
	let mut v509: u32;
	let mut v510: u64;
	let mut v512: u32;
	let mut v514: u32;
	let mut v518: u32;
	let mut v500: u32;
	let mut v521: u32;
	let mut v523: u32;
	let mut v524: u64;
	let mut v525: u32;
	let mut v528: u64;
	let mut v529: u32;
	let mut v530: u64;
	let mut v534: u32;
	let mut v537: u64;
	let mut v538: u32;
	let mut v539: u64;
	let mut v540: u64;
	let mut v541: u32;
	let mut v542: u64;
	let mut v544: u64;
	let mut v549: u32;
	v11 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64).wrapping_add(7936);
	v65 = (cx.fp as u64).wrapping_add(13568);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64).wrapping_add(37888);
	core::ptr::copy((v67 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	core::ptr::copy((v65 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v70 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v11, a5, a3, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v74 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v11, a5, a3, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v92 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v97 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v92, splat(v97 as u32));
			v99 = v98;
			v100 = bic_r(v11, v99);
			v101 = any(&v100);
			if v101 {
				'b8: {
					v104 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v105 = (v104 != 0u32);
					if v105 {
						v120 = splat(if v105 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v118 = bsl_r(v100, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
						v120 = v118;
						break 'b8;
					}
				}
				v121 = bsl_r(v100, v120, v98);
				v108 = v121;
				break 'b7;
			} else {
				v108 = v98;
				break 'b7;
			}
		}
		v109 = v108;
		v110 = and_r(v11, v109);
		v111 = bic_r(v11, v110);
		v112 = any(&v111);
		if v112 {
			'b15: {
				v123 = v81.wrapping_add(16u64);
				v124 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v124.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					'b17: {
						v130 = v78.wrapping_add(0u64);
						v131 = (((v130 as u64)) as *const u32).read_unaligned();
						v132 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v131);
						v134 = (((v132.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v136 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v140 = v134.wrapping_add(128u32.wrapping_mul(v136.wrapping_mul(8u32).wrapping_add(0u32)));
						if v112 {
							v148 = 0u32;
							'l16: loop {
								v150 = (((v78.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								v151 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v150);
								v152 = 4u32.wrapping_mul(v148);
								v155 = v151.wrapping_add(((344u32.wrapping_add(v152) as u64)));
								v156 = (((v130 as u64)) as *const u32).read_unaligned();
								v157 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v156);
								v161 = (((v157.wrapping_add(((v140.wrapping_add(v152) as u64))) as u64)) as *const u32).read_unaligned();
								(((v155 as u64)) as *mut u32).write_unaligned(v161);
								if v112 {
									v176 = v148.wrapping_add(1u32);
									if v112 {
										if ((v176 < 32u32)) {
											v148 = v176;
											continue 'l16;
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
					}
					v164 = v78.wrapping_add(8u64);
					v165 = (((v164 as u64)) as *const u32).read_unaligned();
					v166 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v165);
					v167 = (((v64 as u64)) as *const u64).read_unaligned();
					v168 = (((v164 as u64)) as *const u32).read_unaligned();
					v169 = i743c6535af34b353(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v167, v168);
					v171 = (((v169.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i068173b0c695b8dc(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v166, v171);
					break 'b15;
				} else {
					break 'b15;
				}
			}
			'b24: {
				v143 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v143.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
					'b28: {
						v184 = v78.wrapping_add(0u64);
						v185 = (((v184 as u64)) as *const u32).read_unaligned();
						v186 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v185);
						v188 = (((v186.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v190 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v194 = v188.wrapping_add(128u32.wrapping_mul(v190.wrapping_mul(8u32).wrapping_add(1u32)));
						if v112 {
							v202 = 0u32;
							'l27: loop {
								v204 = (((v78.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v205 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v204);
								v206 = 4u32.wrapping_mul(v202);
								v209 = v205.wrapping_add(((344u32.wrapping_add(v206) as u64)));
								v210 = (((v184 as u64)) as *const u32).read_unaligned();
								v211 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v210);
								v215 = (((v211.wrapping_add(((v194.wrapping_add(v206) as u64))) as u64)) as *const u32).read_unaligned();
								(((v209 as u64)) as *mut u32).write_unaligned(v215);
								if v112 {
									v230 = v202.wrapping_add(1u32);
									if v112 {
										if ((v230 < 32u32)) {
											v202 = v230;
											continue 'l27;
										} else {
											break 'b28;
										}
									} else {
										break 'b28;
									}
								} else {
									break 'b28;
								}
							}
						} else {
							break 'b28;
						}
					}
					v218 = v78.wrapping_add(12u64);
					v219 = (((v218 as u64)) as *const u32).read_unaligned();
					v220 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v219);
					v221 = (((v64 as u64)) as *const u64).read_unaligned();
					v222 = (((v218 as u64)) as *const u32).read_unaligned();
					v223 = i743c6535af34b353(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v221, v222);
					v225 = (((v223.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i068173b0c695b8dc(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v220, v225);
					break 'b24;
				} else {
					break 'b24;
				}
			}
			'b37: {
				v197 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v197.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
					'b41: {
						v238 = v78.wrapping_add(0u64);
						v239 = (((v238 as u64)) as *const u32).read_unaligned();
						v240 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v239);
						v242 = (((v240.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v244 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v248 = v242.wrapping_add(128u32.wrapping_mul(v244.wrapping_mul(8u32).wrapping_add(2u32)));
						if v112 {
							v256 = 0u32;
							'l40: loop {
								v258 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v259 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v258);
								v260 = 4u32.wrapping_mul(v256);
								v263 = v259.wrapping_add(((344u32.wrapping_add(v260) as u64)));
								v264 = (((v238 as u64)) as *const u32).read_unaligned();
								v265 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v264);
								v269 = (((v265.wrapping_add(((v248.wrapping_add(v260) as u64))) as u64)) as *const u32).read_unaligned();
								(((v263 as u64)) as *mut u32).write_unaligned(v269);
								if v112 {
									v284 = v256.wrapping_add(1u32);
									if v112 {
										if ((v284 < 32u32)) {
											v256 = v284;
											continue 'l40;
										} else {
											break 'b41;
										}
									} else {
										break 'b41;
									}
								} else {
									break 'b41;
								}
							}
						} else {
							break 'b41;
						}
					}
					v272 = v78.wrapping_add(16u64);
					v273 = (((v272 as u64)) as *const u32).read_unaligned();
					v274 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v273);
					v275 = (((v64 as u64)) as *const u64).read_unaligned();
					v276 = (((v272 as u64)) as *const u32).read_unaligned();
					v277 = i743c6535af34b353(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v275, v276);
					v279 = (((v277.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i068173b0c695b8dc(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v274, v279);
					break 'b37;
				} else {
					break 'b37;
				}
			}
			'b50: {
				v251 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v251.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
					'b54: {
						v292 = v78.wrapping_add(0u64);
						v293 = (((v292 as u64)) as *const u32).read_unaligned();
						v294 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v293);
						v296 = (((v294.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v298 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v302 = v296.wrapping_add(128u32.wrapping_mul(v298.wrapping_mul(8u32).wrapping_add(3u32)));
						if v112 {
							v310 = 0u32;
							'l53: loop {
								v312 = (((v78.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
								v313 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v312);
								v314 = 4u32.wrapping_mul(v310);
								v317 = v313.wrapping_add(((344u32.wrapping_add(v314) as u64)));
								v318 = (((v292 as u64)) as *const u32).read_unaligned();
								v319 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v318);
								v323 = (((v319.wrapping_add(((v302.wrapping_add(v314) as u64))) as u64)) as *const u32).read_unaligned();
								(((v317 as u64)) as *mut u32).write_unaligned(v323);
								if v112 {
									v338 = v310.wrapping_add(1u32);
									if v112 {
										if ((v338 < 32u32)) {
											v310 = v338;
											continue 'l53;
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
					}
					v326 = v78.wrapping_add(20u64);
					v327 = (((v326 as u64)) as *const u32).read_unaligned();
					v328 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v327);
					v329 = (((v64 as u64)) as *const u64).read_unaligned();
					v330 = (((v326 as u64)) as *const u32).read_unaligned();
					v331 = i743c6535af34b353(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v329, v330);
					v333 = (((v331.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i068173b0c695b8dc(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v328, v333);
					break 'b50;
				} else {
					break 'b50;
				}
			}
			'b63: {
				v305 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v305.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
					'b67: {
						v346 = v78.wrapping_add(0u64);
						v347 = (((v346 as u64)) as *const u32).read_unaligned();
						v348 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v347);
						v350 = (((v348.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v352 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v356 = v350.wrapping_add(128u32.wrapping_mul(v352.wrapping_mul(8u32).wrapping_add(4u32)));
						if v112 {
							v364 = 0u32;
							'l66: loop {
								v366 = (((v78.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
								v367 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v366);
								v368 = 4u32.wrapping_mul(v364);
								v371 = v367.wrapping_add(((344u32.wrapping_add(v368) as u64)));
								v372 = (((v346 as u64)) as *const u32).read_unaligned();
								v373 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v372);
								v377 = (((v373.wrapping_add(((v356.wrapping_add(v368) as u64))) as u64)) as *const u32).read_unaligned();
								(((v371 as u64)) as *mut u32).write_unaligned(v377);
								if v112 {
									v392 = v364.wrapping_add(1u32);
									if v112 {
										if ((v392 < 32u32)) {
											v364 = v392;
											continue 'l66;
										} else {
											break 'b67;
										}
									} else {
										break 'b67;
									}
								} else {
									break 'b67;
								}
							}
						} else {
							break 'b67;
						}
					}
					v380 = v78.wrapping_add(24u64);
					v381 = (((v380 as u64)) as *const u32).read_unaligned();
					v382 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v381);
					v383 = (((v64 as u64)) as *const u64).read_unaligned();
					v384 = (((v380 as u64)) as *const u32).read_unaligned();
					v385 = i743c6535af34b353(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v383, v384);
					v387 = (((v385.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i068173b0c695b8dc(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v382, v387);
					break 'b63;
				} else {
					break 'b63;
				}
			}
			'b76: {
				v359 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v359.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
					'b80: {
						v400 = v78.wrapping_add(0u64);
						v401 = (((v400 as u64)) as *const u32).read_unaligned();
						v402 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v401);
						v404 = (((v402.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v406 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v410 = v404.wrapping_add(128u32.wrapping_mul(v406.wrapping_mul(8u32).wrapping_add(5u32)));
						if v112 {
							v418 = 0u32;
							'l79: loop {
								v420 = (((v78.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v421 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v420);
								v422 = 4u32.wrapping_mul(v418);
								v425 = v421.wrapping_add(((344u32.wrapping_add(v422) as u64)));
								v426 = (((v400 as u64)) as *const u32).read_unaligned();
								v427 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v426);
								v431 = (((v427.wrapping_add(((v410.wrapping_add(v422) as u64))) as u64)) as *const u32).read_unaligned();
								(((v425 as u64)) as *mut u32).write_unaligned(v431);
								if v112 {
									v446 = v418.wrapping_add(1u32);
									if v112 {
										if ((v446 < 32u32)) {
											v418 = v446;
											continue 'l79;
										} else {
											break 'b80;
										}
									} else {
										break 'b80;
									}
								} else {
									break 'b80;
								}
							}
						} else {
							break 'b80;
						}
					}
					v434 = v78.wrapping_add(28u64);
					v435 = (((v434 as u64)) as *const u32).read_unaligned();
					v436 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v435);
					v437 = (((v64 as u64)) as *const u64).read_unaligned();
					v438 = (((v434 as u64)) as *const u32).read_unaligned();
					v439 = i743c6535af34b353(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v437, v438);
					v441 = (((v439.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i068173b0c695b8dc(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v436, v441);
					break 'b76;
				} else {
					break 'b76;
				}
			}
			'b89: {
				v413 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v413.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
					'b93: {
						v454 = v78.wrapping_add(0u64);
						v455 = (((v454 as u64)) as *const u32).read_unaligned();
						v456 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v455);
						v458 = (((v456.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v460 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v464 = v458.wrapping_add(128u32.wrapping_mul(v460.wrapping_mul(8u32).wrapping_add(6u32)));
						if v112 {
							v472 = 0u32;
							'l92: loop {
								v474 = (((v78.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v475 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v474);
								v476 = 4u32.wrapping_mul(v472);
								v479 = v475.wrapping_add(((344u32.wrapping_add(v476) as u64)));
								v480 = (((v454 as u64)) as *const u32).read_unaligned();
								v481 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v480);
								v485 = (((v481.wrapping_add(((v464.wrapping_add(v476) as u64))) as u64)) as *const u32).read_unaligned();
								(((v479 as u64)) as *mut u32).write_unaligned(v485);
								if v112 {
									v500 = v472.wrapping_add(1u32);
									if v112 {
										if ((v500 < 32u32)) {
											v472 = v500;
											continue 'l92;
										} else {
											break 'b93;
										}
									} else {
										break 'b93;
									}
								} else {
									break 'b93;
								}
							}
						} else {
							break 'b93;
						}
					}
					v488 = v78.wrapping_add(32u64);
					v489 = (((v488 as u64)) as *const u32).read_unaligned();
					v490 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v489);
					v491 = (((v64 as u64)) as *const u64).read_unaligned();
					v492 = (((v488 as u64)) as *const u32).read_unaligned();
					v493 = i743c6535af34b353(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v491, v492);
					v495 = (((v493.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i068173b0c695b8dc(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v490, v495);
					break 'b89;
				} else {
					break 'b89;
				}
			}
			v467 = (((v123 as u64)) as *const u32).read_unaligned();
			if ((((v467.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
				'b105: {
					v508 = v78.wrapping_add(0u64);
					v509 = (((v508 as u64)) as *const u32).read_unaligned();
					v510 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v509);
					v512 = (((v510.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v514 = (((v81.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v518 = v512.wrapping_add(128u32.wrapping_mul(v514.wrapping_mul(8u32).wrapping_add(7u32)));
					if v112 {
						v521 = 0u32;
						'l104: loop {
							v523 = (((v78.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
							v524 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v523);
							v525 = 4u32.wrapping_mul(v521);
							v528 = v524.wrapping_add(((344u32.wrapping_add(v525) as u64)));
							v529 = (((v508 as u64)) as *const u32).read_unaligned();
							v530 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v529);
							v534 = (((v530.wrapping_add(((v518.wrapping_add(v525) as u64))) as u64)) as *const u32).read_unaligned();
							(((v528 as u64)) as *mut u32).write_unaligned(v534);
							if v112 {
								v549 = v521.wrapping_add(1u32);
								if v112 {
									if ((v549 < 32u32)) {
										v521 = v549;
										continue 'l104;
									} else {
										break 'b105;
									}
								} else {
									break 'b105;
								}
							} else {
								break 'b105;
							}
						}
					} else {
						break 'b105;
					}
				}
				v537 = v78.wrapping_add(36u64);
				v538 = (((v537 as u64)) as *const u32).read_unaligned();
				v539 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v64, v538);
				v540 = (((v64 as u64)) as *const u64).read_unaligned();
				v541 = (((v537 as u64)) as *const u32).read_unaligned();
				v542 = i743c6535af34b353(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v540, v541);
				v544 = (((v542.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				i068173b0c695b8dc(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v111, v539, v544);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `px_hash_row`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id1d7a36ba575a5ce(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v16: R<2>;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v35: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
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
				v30 = i148d04fcd96da425(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v24, a0, a1, v18);
				v31 = v30;
				v35 = bsl_r(v24, mul_r(eor_r(v19, (lo::<2, 4>(v31))), splat(2246822519u32 as u32)), v19);
				v40 = bsl_r(v24, mul_r(eor_r(v35, (lo::<2, 4>(shr64(v31, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v19);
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


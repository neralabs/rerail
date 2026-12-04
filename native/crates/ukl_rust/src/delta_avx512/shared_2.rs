//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `enc_pick`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i010f5bc825e88640(cx: Cx, k: R<1>, a0: u64) {
	let mut v4: R<1>;
	let mut v7: R<1>;
	let mut v14: u64;
	let mut v16: u64;
	let mut v17: bool;
	let mut v19: u64;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: i64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v49: u64;
	let mut v52: u64;
	let mut v53: u64;
	let mut v54: u64;
	let mut v55: u64;
	let mut v56: u64;
	let mut v57: u64;
	let mut v58: u64;
	let mut v59: u64;
	let mut v60: u64;
	let mut v61: u64;
	let mut v62: u64;
	let mut v63: u64;
	let mut v68: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: bool;
	let mut v81: u64;
	let mut v82: bool;
	let mut v85: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v91: R<2>;
	let mut v92: u64;
	let mut v93: u32;
	let mut v95: R<2>;
	let mut v96: u64;
	let mut v97: u32;
	let mut v99: R<2>;
	let mut v100: u32;
	let mut v105: R<2>;
	let mut v106: u64;
	let mut v108: R<2>;
	let mut v109: u64;
	let mut v111: R<2>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v119: u64;
	let mut v124: R<2>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v128: R<2>;
	let mut v129: u64;
	let mut v130: u32;
	let mut v132: R<2>;
	let mut v133: u64;
	let mut v134: u32;
	let mut v136: R<2>;
	let mut v137: u64;
	let mut v139: R<2>;
	let mut v140: u64;
	let mut v142: R<2>;
	let mut v146: u64;
	let mut v147: u64;
	let mut v148: bool;
	let mut v151: u64;
	let mut v152: u64;
	let mut v154: bool;
	let mut v157: bool;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v163: R<2>;
	let mut v164: u64;
	let mut v165: u32;
	let mut v167: R<2>;
	let mut v168: u64;
	let mut v169: i64;
	let mut v171: R<2>;
	let mut v172: u64;
	let mut v173: i64;
	let mut v175: R<2>;
	let mut v176: u64;
	let mut v177: i64;
	let mut v179: R<2>;
	let mut v180: u64;
	let mut v182: R<2>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v192: R<2>;
	let mut v193: u64;
	let mut v194: u32;
	let mut v196: R<2>;
	let mut v197: u64;
	let mut v199: R<2>;
	v4 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v14 = (cx.fp as u64 + 0);
	{ let f = [(a0 as u64); 16]; core::ptr::copy(f[first(&v4)] as *const u8, (v14 as u64) as *mut u8, 248); }
	v16 = (cx.fp as u64 + 88);
	v17 = ((((v16 as u64)) as *const u8).read_unaligned() != 0);
	if v17 {
		v19 = v14.wrapping_add(96u64);
		v20 = fla(cx.fp as u64 + 12800, 64);
		cpy(at((cx.fp as u64 + 12800), iota(0), 64), [(v19 as u64); 16], &v4, 64);
		return ;
	} else {
		'b5: {
			v23 = fla(cx.fp as u64 + 7936, 64);
			v24 = (cx.fp as u64 + 84);
			v25 = (((v24 as u64)) as *const u32).read_unaligned();
			v26 = (((v14 as u64)) as *const i64).read_unaligned();
			v27 = (cx.fp as u64 + 15360);
			(((v27 as u64)) as *mut u32).write_unaligned(0u32);
			v29 = (cx.fp as u64 + 15364);
			(((v29 as u64)) as *mut u32).write_unaligned(0u32);
			v31 = (cx.fp as u64 + 15368);
			(((v31 as u64)) as *mut u32).write_unaligned(0u32);
			v33 = (cx.fp as u64 + 15372);
			(((v33 as u64)) as *mut u32).write_unaligned(0u32);
			v35 = (cx.fp as u64 + 15376);
			(((v35 as u64)) as *mut u32).write_unaligned(v25);
			v37 = (cx.fp as u64 + 15384);
			(((v37 as u64)) as *mut i64).write_unaligned(v26);
			v39 = (cx.fp as u64 + 15392);
			(((v39 as u64)) as *mut i64).write_unaligned((0i64 as i64));
			v41 = (cx.fp as u64 + 15400);
			(((v41 as u64)) as *mut i64).write_unaligned((0i64 as i64));
			v43 = (cx.fp as u64 + 15408);
			(((v43 as u64)) as *mut u64).write_unaligned(1u64);
			v45 = (cx.fp as u64 + 15416);
			(((v45 as u64)) as *mut u64).write_unaligned(0u64);
			v47 = (cx.fp as u64 + 17408);
			{ let f = [(v27 as u64); 16]; core::ptr::copy(f[first(&v4)] as *const u8, (v47 as u64) as *mut u8, 64); }
			v49 = (cx.fp as u64 + 9984);
			{ let f = [(v47 as u64); 16]; core::ptr::copy(f[first(&v4)] as *const u8, (v49 as u64) as *mut u8, 64); }
			cpy(at((cx.fp as u64 + 7936), iota(0), 64), [(v49 as u64); 16], &v4, 64);
			v52 = (cx.fp as u64 + 200);
			v53 = (((v52 as u64)) as *const u64).read_unaligned();
			v54 = (cx.fp as u64 + 208);
			v55 = (((v54 as u64)) as *const u64).read_unaligned();
			v56 = v53.wrapping_add(v55);
			v57 = (cx.fp as u64 + 216);
			v58 = (((v57 as u64)) as *const u64).read_unaligned();
			v59 = (cx.fp as u64 + 224);
			v60 = (((v59 as u64)) as *const u64).read_unaligned();
			v61 = v58.wrapping_add(v60);
			v62 = (cx.fp as u64 + 192);
			v63 = (((v62 as u64)) as *const u64).read_unaligned();
			if ((v56 < v63)) {
				v68 = v56;
				break 'b5;
			} else {
				v68 = v63;
				break 'b5;
			}
		}
		'b8: {
			v69 = (cx.fp as u64 + 232);
			v70 = (((v69 as u64)) as *const u64).read_unaligned();
			v72 = splat(if ((v70 < v68)) { u32::MAX } else { 0 });
			v73 = and_r(v4, v72);
			v74 = bic_r(v4, v72);
			v75 = (((base_on(&v73, (v69 as u64)) as u64)) as *const u64).read_unaligned();
			v76 = if any(&v74) { v68 } else { v75 };
			v77 = (cx.fp as u64 + 240);
			v78 = (((v77 as u64)) as *const u64).read_unaligned();
			v79 = (v78 == v61);
			if v79 {
				v81 = (((v77 as u64)) as *const u64).read_unaligned();
				v82 = (v81 < v76);
				v85 = v82;
				break 'b8;
			} else {
				v85 = v79;
				break 'b8;
			}
		}
		'b11: {
			v86 = splat(if v85 { u32::MAX } else { 0 });
			v87 = and_r(v4, v86);
			v88 = any(&v87);
			if v88 {
				{ let i = words1(iota(0)); stj_u32(v87, splat(4u32 as u32), |j| (((cx.fp as u64 + 7936)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v91 = fla(cx.fp as u64 + 7940, 64);
				v92 = (cx.fp as u64 + 168);
				v93 = (((v92 as u64)) as *const u32).read_unaligned();
				{ let i = words1(iota(0)); stj_u32(v87, splat(v93 as u32), |j| (((cx.fp as u64 + 7940)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v95 = fla(cx.fp as u64 + 7944, 64);
				v96 = (cx.fp as u64 + 172);
				v97 = (((v96 as u64)) as *const u32).read_unaligned();
				{ let i = words1(iota(0)); stj_u32(v87, splat(v97 as u32), |j| (((cx.fp as u64 + 7944)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v99 = fla(cx.fp as u64 + 7948, 64);
				v100 = (((v24 as u64)) as *const u32).read_unaligned();
				{ let i = words1(iota(0)); stj_u32(v87, splat(v100.wrapping_add(128u32).wrapping_sub(1u32).wrapping_shr(7u32 as u32) as u32), |j| (((cx.fp as u64 + 7948)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v105 = fla(cx.fp as u64 + 7984, 64);
				v106 = (((v57 as u64)) as *const u64).read_unaligned();
				{ let i = words1(iota(0)); stj_u64(v87, splat64(v106 as u64), |j| (((cx.fp as u64 + 7984)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v108 = fla(cx.fp as u64 + 7992, 64);
				v109 = (((v59 as u64)) as *const u64).read_unaligned();
				{ let i = words1(iota(0)); stj_u64(v87, splat64(v109 as u64), |j| (((cx.fp as u64 + 7992)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v111 = fla(cx.fp as u64 + 12800, 64);
				cpy(at((cx.fp as u64 + 12800), iota(0), 64), at((cx.fp as u64 + 7936), iota(0), 64), &v87, 64);
				v115 = v87;
				break 'b11;
			} else {
				v115 = v7;
				break 'b11;
			}
		}
		v116 = bic_r(v4, v115);
		v117 = any(&v116);
		if v117 {
			v119 = (((v77 as u64)) as *const u64).read_unaligned();
			if ((v119 == v56)) {
				{ let i = words1(iota(0)); stj_u32(v116, splat(2u32 as u32), |j| (((cx.fp as u64 + 7936)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v124 = fla(cx.fp as u64 + 7940, 64);
				v125 = (cx.fp as u64 + 160);
				v126 = (((v125 as u64)) as *const u32).read_unaligned();
				{ let i = words1(iota(0)); stj_u32(v116, splat(v126 as u32), |j| (((cx.fp as u64 + 7940)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v128 = fla(cx.fp as u64 + 7944, 64);
				v129 = (cx.fp as u64 + 164);
				v130 = (((v129 as u64)) as *const u32).read_unaligned();
				{ let i = words1(iota(0)); stj_u32(v116, splat(v130 as u32), |j| (((cx.fp as u64 + 7944)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v132 = fla(cx.fp as u64 + 7948, 64);
				v133 = (cx.fp as u64 + 80);
				v134 = (((v133 as u64)) as *const u32).read_unaligned();
				{ let i = words1(iota(0)); stj_u32(v116, splat(v134 as u32), |j| (((cx.fp as u64 + 7948)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v136 = fla(cx.fp as u64 + 7984, 64);
				v137 = (((v52 as u64)) as *const u64).read_unaligned();
				{ let i = words1(iota(0)); stj_u64(v116, splat64(v137 as u64), |j| (((cx.fp as u64 + 7984)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v139 = fla(cx.fp as u64 + 7992, 64);
				v140 = (((v54 as u64)) as *const u64).read_unaligned();
				{ let i = words1(iota(0)); stj_u64(v116, splat64(v140 as u64), |j| (((cx.fp as u64 + 7992)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v142 = fla(cx.fp as u64 + 12800, 64);
				cpy(at((cx.fp as u64 + 12800), iota(0), 64), at((cx.fp as u64 + 7936), iota(0), 64), &v116, 64);
				return ;
			} else {
				if v117 {
					'b20: {
						v146 = (((v77 as u64)) as *const u64).read_unaligned();
						v147 = (((v69 as u64)) as *const u64).read_unaligned();
						v148 = (v146 == v147);
						if v148 {
							v151 = (((v69 as u64)) as *const u64).read_unaligned();
							v152 = (((v62 as u64)) as *const u64).read_unaligned();
							v154 = if any(&v116) { ((v151 < v152)) } else { v148 };
							v157 = v154;
							break 'b20;
						} else {
							v157 = v148;
							break 'b20;
						}
					}
					'b23: {
						v158 = splat(if v157 { u32::MAX } else { 0 });
						v159 = and_r(v116, v158);
						v160 = any(&v159);
						if v160 {
							{ let i = words1(iota(0)); stj_u32(v159, splat(3u32 as u32), |j| (((cx.fp as u64 + 7936)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
							v163 = fla(cx.fp as u64 + 7940, 64);
							v164 = (cx.fp as u64 + 176);
							v165 = (((v164 as u64)) as *const u32).read_unaligned();
							{ let i = words1(iota(0)); stj_u32(v159, splat(v165 as u32), |j| (((cx.fp as u64 + 7940)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
							v167 = fla(cx.fp as u64 + 7960, 64);
							v168 = (cx.fp as u64 + 24);
							v169 = (((v168 as u64)) as *const i64).read_unaligned();
							{ let i = words1(iota(0)); stj_u64(v159, splat64(v169 as u64), |j| (((cx.fp as u64 + 7960)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
							v171 = fla(cx.fp as u64 + 7968, 64);
							v172 = (cx.fp as u64 + 32);
							v173 = (((v172 as u64)) as *const i64).read_unaligned();
							{ let i = words1(iota(0)); stj_u64(v159, splat64(v173 as u64), |j| (((cx.fp as u64 + 7968)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
							v175 = fla(cx.fp as u64 + 7976, 64);
							v176 = (cx.fp as u64 + 184);
							v177 = (((v176 as u64)) as *const i64).read_unaligned();
							{ let i = words1(iota(0)); stj_u64(v159, splat64(v177 as u64), |j| (((cx.fp as u64 + 7976)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
							v179 = fla(cx.fp as u64 + 7984, 64);
							v180 = (((v69 as u64)) as *const u64).read_unaligned();
							{ let i = words1(iota(0)); stj_u64(v159, splat64(v180 as u64), |j| (((cx.fp as u64 + 7984)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
							v182 = fla(cx.fp as u64 + 12800, 64);
							cpy(at((cx.fp as u64 + 12800), iota(0), 64), at((cx.fp as u64 + 7936), iota(0), 64), &v159, 64);
							v184 = orr_r(v115, v159);
							v187 = v184;
							break 'b23;
						} else {
							v187 = v115;
							break 'b23;
						}
					}
					v188 = bic_r(v116, v187);
					v189 = any(&v188);
					if v189 {
						{ let i = words1(iota(0)); stj_u32(v188, splat(1u32 as u32), |j| (((cx.fp as u64 + 7936)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
						v192 = fla(cx.fp as u64 + 7940, 64);
						v193 = (cx.fp as u64 + 160);
						v194 = (((v193 as u64)) as *const u32).read_unaligned();
						{ let i = words1(iota(0)); stj_u32(v188, splat(v194 as u32), |j| (((cx.fp as u64 + 7940)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
						v196 = fla(cx.fp as u64 + 7984, 64);
						v197 = (((v62 as u64)) as *const u64).read_unaligned();
						{ let i = words1(iota(0)); stj_u64(v188, splat64(v197 as u64), |j| (((cx.fp as u64 + 7984)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
						v199 = fla(cx.fp as u64 + 12800, 64);
						cpy(at((cx.fp as u64 + 12800), iota(0), 64), at((cx.fp as u64 + 7936), iota(0), 64), &v188, 64);
						return ;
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
}

/// `rl_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0130cf6b9bd99b69(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v10: u32;
	let mut v19: u32;
	let mut v15: u64;
	let mut v16: u32;
	let mut v21: R<1>;
	let mut v22: u32;
	let mut v23: u32;
	let mut v24: R<1>;
	let mut v34: R<1>;
	let mut v35: u32;
	let mut v31: u32;
	let mut v36: R<1>;
	let mut v37: u32;
	let mut v41: u32;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: u32;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v51: u32;
	let mut v54: u32;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		if ((a1 == 0u32)) {
			v19 = 4294967295u32;
			break 'b3;
		} else {
			'b7: {
				v15 = a0.wrapping_add(320u64);
				v16 = (((v15 as u64)) as *const u32).read_unaligned();
				if ((0u32 < v16)) {
					(v21, v22, v23, v24) = (v1, 0u32, v10, v6);
					'l6: loop {
						'b10: {
							v31 = (((base_on(&v21, (a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v22).wrapping_add(0u32))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
							if ((v31 == a1)) {
								v41 = if any(&v21) { v22 } else { v23 };
								v42 = orr_r(v24, v21);
								(v45, v46) = (v42, v41);
								break 'b10;
							} else {
								(v45, v46) = (v24, v23);
								break 'b10;
							}
						}
						v47 = bic_r(v21, v45);
						v48 = any(&v47);
						if v48 {
							v51 = if any(&v47) { v22.wrapping_add(1u32) } else { v22 };
							if v48 {
								v54 = (((v15 as u64)) as *const u32).read_unaligned();
								if ((v51 < v54)) {
									(v21, v22, v23, v24) = (v47, v51, v46, v45);
									continue 'l6;
								} else {
									(v34, v35) = (v45, v46);
									break 'b7;
								}
							} else {
								(v34, v35) = (v45, v46);
								break 'b7;
							}
						} else {
							(v34, v35) = (v45, v46);
							break 'b7;
						}
					}
				} else {
					(v34, v35) = (v6, v10);
					break 'b7;
				}
			}
			v36 = bic_r(v1, v34);
			v37 = if any(&v36) { 4294967295u32 } else { v35 };
			v19 = v37;
			break 'b3;
		}
	}
	return v19;
}

/// `merge_pscan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0156b063be7239ca(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v150: u32;
	let mut v153: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7680);
	v52 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v60, 176);
				v68 = i005c5798a67d6c93(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				v70 = ne64(v68, splat64(0u64 as u64));
				v71 = and_r(v60, v70);
				v72 = any(&v71);
				if v72 {
					sta_u32(add64(v68, splat64(0u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(4u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(8u64 as u64)), v71, splat(0u32 as u32));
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
					v84 = 0u32;
					'l13: loop {
						'b18: {
							v90 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v60, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v60, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v60, v113);
							if v115 {
								v141 = a1.wrapping_add((((v84.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v145 = i9bf407aeb8247774(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v43 as u32);
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v136, splat(0u32 as u32), v148))[first(&v60)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
						if v61 {
							v153 = v84.wrapping_add(1u32);
							if v61 {
								if ((v153 < v46)) {
									v84 = v153;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_encwords_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0159b071c149944e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v28: R<2>;
	let mut v32: R<2>;
	let mut v36: u32;
	let mut v37: u64;
	let mut v38: R<2>;
	let mut v40: u32;
	let mut v41: u64;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: u64;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<2>;
	let mut v63: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<1>;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	'b3: {
		v2 = k;
		v9 = fla(cx.fp as u64 + 7424, 216);
		v10 = fla(cx.fp as u64 + 14336, 216);
		if1e0436c498d59a7(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, a1, a2, false);
		v12 = fla(cx.fp as u64 + 52736, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 52736), iota(0), 216), &v2, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v2, 216);
		v15 = fla(cx.fp as u64 + 21248, 64);
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v17);
		v19 = fla(cx.fp as u64 + 7636, 216);
		v20 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v21 = fla(cx.fp as u64 + 23296, 64);
		v23 = splat(if ((v18 == v18)) { u32::MAX } else { 0 });
		v24 = bic_r(v2, v23);
		v25 = any(&v24);
		if v25 {
			i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, splat64(v18 as u64), v20);
			v28 = fla(cx.fp as u64 + 35840, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v2, 64);
			break 'b3;
		} else {
			i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v18, v20);
			v32 = fla(cx.fp as u64 + 35840, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v2, 64);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v2, 64);
		v36 = (((v16 as u64)) as *const u32).read_unaligned();
		v37 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v36);
		v38 = fla(cx.fp as u64 + 25600, 104);
		v40 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v41 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v40);
		v42 = fla(cx.fp as u64 + 32768, 64);
		cpy(at((cx.fp as u64 + 32768), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v2, 64);
		v44 = ld_u64(((cx.fp as u64 + 32768)) as *const u8, iota(0), 64);
		v46 = lda_u32(add64(v44, splat64(4u64 as u64)), v2);
		v47 = fla(cx.fp as u64 + 28928, 104);
		v49 = splat(if ((v41 == v41)) { u32::MAX } else { 0 });
		v50 = bic_r(v2, v49);
		v51 = (l64(v9)[first(&v2)] as u64);
		v53 = eq64(v9, splat64(v51 as u64));
		v54 = bic_r(v2, v53);
		v55 = orr_r(v50, v54);
		v56 = any(&v55);
		if v56 {
			ie359246c3897969b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, splat64(v41 as u64), v9, v46);
			v59 = fla(cx.fp as u64 + 58880, 104);
			cpy(at((cx.fp as u64 + 28928), iota(0), 104), at((cx.fp as u64 + 58880), iota(0), 104), &v2, 104);
			break 'b6;
		} else {
			id0e6d2572c3ac151(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v41, v51, v46);
			v63 = fla(cx.fp as u64 + 58880, 104);
			cpy(at((cx.fp as u64 + 28928), iota(0), 104), at((cx.fp as u64 + 58880), iota(0), 104), &v2, 104);
			break 'b6;
		}
	}
	'b9: {
		cpy(at((cx.fp as u64 + 25600), iota(0), 104), at((cx.fp as u64 + 28928), iota(0), 104), &v2, 104);
		cpy(at((cx.fp as u64 + 32768), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v2, 64);
		v68 = ld_u64(((cx.fp as u64 + 32768)) as *const u8, iota(0), 64);
		v70 = lda_u32(add64(v68, splat64(8u64 as u64)), v2);
		v72 = cne_r(v70, splat(0u32 as u32));
		v73 = bic_r(v2, v72);
		v74 = any(&v73);
		if v74 {
			v76 = fla(cx.fp as u64 + 25700, 104);
			v77 = ld_u32(((cx.fp as u64 + 25700)) as *const u8, iota(0), 104);
			v79 = cne_r(v77, splat(0u32 as u32));
			v80 = and_r(v73, v79);
			v81 = bic_r(v73, v79);
			v82 = ld_u64(((cx.fp as u64 + 25600)) as *const u8, iota(0), 104);
			v83 = fla(cx.fp as u64 + 25660, 104);
			v84 = ld_u32(((cx.fp as u64 + 25660)) as *const u8, iota(0), 104);
			v88 = lda_u32(add64(v82, cat_w(add_r(v84, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v80);
			v90 = bsl_r(v73, bsl_r(v81, splat(0u32 as u32), v88), splat(0u32 as u32));
			v93 = v90;
			break 'b9;
		} else {
			v93 = splat(0u32 as u32);
			break 'b9;
		}
	}
	return v93;
}

/// `enc_dict_limit`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0165348bb16c24c4(cx: Cx, k: R<1>, a0: u64) -> u64 {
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
	let mut v47: bool;
	let mut v44: bool;
	let mut v51: u64;
	let mut v53: u64;
	let mut v54: u64;
	let mut v65: u32;
	let mut v60: u64;
	let mut v72: u32;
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
							v47 = any(&v4);
							if v47 {
								'b21: {
									v51 = v19.wrapping_sub(v33).wrapping_sub(1u64).wrapping_mul(64u64);
									v53 = v51.checked_div(((v15 as u64))).unwrap_or(0);
									v54 = 1u64.wrapping_shl(v29 as u32);
									if ((v54 < v53)) {
										v60 = v54;
										break 'b21;
									} else {
										v60 = v53;
										break 'b21;
									}
								}
								if ((v60 > v27)) {
									v43 = v60;
									break 'b12;
								} else {
									v43 = v27;
									break 'b12;
								}
							} else {
								v43 = v27;
								break 'b12;
							}
						}
					}
					v44 = any(&v4);
					if v44 {
						v65 = v26.wrapping_add(1u32);
						if v44 {
							'b26: {
								if v22 {
									v72 = v15;
									break 'b26;
								} else {
									v72 = 32u32;
									break 'b26;
								}
							}
							if ((v65 < v72)) {
								(v26, v27) = (v65, v43);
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

/// `enc_word`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i01743ae670a480c8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u64, a4: R<1>, a5: R<1>, a6: R<1>) -> R<2> {
	let mut v7: R<1>;
	let mut v24: R<1>;
	let mut v26: u64;
	let mut v28: u32;
	let mut v39: u64;
	let mut v41: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v71: R<2>;
	let mut v72: R<1>;
	let mut v75: R<2>;
	let mut v76: R<1>;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v104: R<1>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v119: bool;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v200: R<2>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v121: R<2>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v210: R<1>;
	let mut v211: R<2>;
	let mut v213: R<2>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v219: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<2>;
	let mut v222: R<1>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v231: bool;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v150: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v233: R<2>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v163: R<2>;
	let mut v165: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v178: R<2>;
	let mut v186: R<2>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v234: R<1>;
	let mut v235: R<2>;
	let mut v236: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v303: R<1>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v191: R<1>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v253: R<2>;
	let mut v256: R<2>;
	let mut v310: R<2>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v313: R<1>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v306: R<1>;
	let mut v307: bool;
	let mut v258: R<2>;
	let mut v260: R<2>;
	let mut v262: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v275: R<2>;
	let mut v283: R<2>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v322: bool;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: bool;
	let mut v288: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: bool;
	let mut v689: u64;
	let mut v693: R<2>;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v697: bool;
	let mut v700: R<1>;
	let mut v701: R<2>;
	let mut v334: R<1>;
	let mut v337: R<1>;
	let mut v340: R<2>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v324: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v503: R<1>;
	let mut v504: R<2>;
	let mut v506: R<2>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v512: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: R<2>;
	let mut v515: R<2>;
	let mut v706: R<2>;
	let mut v707: R<2>;
	let mut v709: R<1>;
	let mut v710: R<2>;
	let mut v712: R<2>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v718: R<1>;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v729: R<2>;
	let mut v721: R<1>;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v702: R<1>;
	let mut v703: R<2>;
	let mut v354: bool;
	let mut v537: bool;
	let mut v516: R<2>;
	let mut v522: R<2>;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: R<2>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: bool;
	let mut v730: bool;
	let mut v724: R<1>;
	let mut v725: bool;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: bool;
	let mut v356: R<2>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: bool;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v590: bool;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v740: bool;
	let mut v732: R<2>;
	let mut v784: R<2>;
	let mut v785: R<2>;
	let mut v787: R<1>;
	let mut v788: R<2>;
	let mut v790: R<2>;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v796: R<1>;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v801: R<2>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: bool;
	let mut v357: R<2>;
	let mut v358: R<1>;
	let mut v546: R<2>;
	let mut v548: R<1>;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v554: R<2>;
	let mut v556: R<1>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v569: R<2>;
	let mut v577: R<2>;
	let mut v578: R<1>;
	let mut v579: bool;
	let mut v593: R<2>;
	let mut v594: R<2>;
	let mut v596: R<1>;
	let mut v599: R<1>;
	let mut v744: R<2>;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v751: R<2>;
	let mut v753: R<1>;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v766: R<2>;
	let mut v774: R<2>;
	let mut v775: R<1>;
	let mut v776: bool;
	let mut v733: R<1>;
	let mut v734: R<2>;
	let mut v735: R<1>;
	let mut v802: bool;
	let mut v384: R<2>;
	let mut v385: R<1>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: bool;
	let mut v410: R<2>;
	let mut v583: R<1>;
	let mut v600: R<1>;
	let mut v602: R<2>;
	let mut v603: R<2>;
	let mut v606: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v614: R<2>;
	let mut v780: R<1>;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v811: bool;
	let mut v804: R<2>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: bool;
	let mut v615: bool;
	let mut v814: R<2>;
	let mut v815: R<2>;
	let mut v818: R<1>;
	let mut v819: R<1>;
	let mut v820: R<1>;
	let mut v805: R<2>;
	let mut v806: R<1>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v422: R<1>;
	let mut v425: R<1>;
	let mut v490: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v624: bool;
	let mut v617: R<2>;
	let mut v821: bool;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v431: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<2>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v636: R<2>;
	let mut v638: R<2>;
	let mut v639: R<2>;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v645: R<2>;
	let mut v646: R<2>;
	let mut v648: R<2>;
	let mut v651: R<2>;
	let mut v652: R<1>;
	let mut v656: R<1>;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v660: R<1>;
	let mut v661: R<1>;
	let mut v665: R<2>;
	let mut v673: R<2>;
	let mut v674: R<1>;
	let mut v675: bool;
	let mut v618: R<2>;
	let mut v619: R<1>;
	let mut v853: R<1>;
	let mut v854: R<1>;
	let mut v855: bool;
	let mut v444: bool;
	let mut v679: R<1>;
	let mut v859: R<1>;
	let mut v863: R<2>;
	let mut v866: R<1>;
	let mut v867: R<1>;
	let mut v868: R<1>;
	let mut v870: R<1>;
	let mut v871: R<1>;
	let mut v872: R<1>;
	let mut v823: R<1>;
	let mut v825: R<2>;
	let mut v826: R<2>;
	let mut v828: R<1>;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v836: R<1>;
	let mut v837: R<1>;
	let mut v841: R<2>;
	let mut v849: R<2>;
	let mut v850: bool;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: bool;
	let mut v876: R<1>;
	let mut v453: R<2>;
	let mut v455: R<2>;
	let mut v458: R<2>;
	let mut v459: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v472: R<2>;
	let mut v480: R<2>;
	let mut v481: R<1>;
	let mut v482: bool;
	let mut v486: R<1>;
	'b5: {
		v7 = k;
		v24 = R([vdupq_n_u32(0); 1]);
		v26 = 0u64;
		v28 = 0u32;
		v39 = (((a0.wrapping_add(248u64) as u64)) as *const u64).read_unaligned();
		v41 = (((a3.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v43 = (((a3.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v45 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v47 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v48 = add_r(a2, splat(0u32 as u32));
		v51 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v48), 1);
		v52 = add_r(a2, splat(4u32 as u32));
		v55 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v52), 1);
		v56 = add_r(a2, splat(8u32 as u32));
		v59 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v56), 1);
		v60 = add_r(a2, splat(12u32 as u32));
		v63 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v60), 1);
		v64 = add_r(a2, splat(16u32 as u32));
		v67 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v64), 1);
		v68 = add_r(a2, splat(24u32 as u32));
		v71 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v68), 1);
		v72 = add_r(a2, splat(32u32 as u32));
		v75 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v72), 1);
		v76 = add_r(a2, splat(40u32 as u32));
		v79 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v76), 1);
		v80 = ceq_r(v51, splat(1u32 as u32));
		v81 = ceq_r(v51, splat(3u32 as u32));
		v83 = orr_r(v80, v81);
		v84 = and_r(v7, v83);
		v85 = any(&v84);
		if v85 {
			v88 = ceq_r(v55, splat(0u32 as u32));
			v89 = and_r(v84, v88);
			v90 = bic_r(v84, v89);
			v91 = any(&v90);
			if v91 {
				v101 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
				v102 = cat_w(v55, R([vdupq_n_u32(0); 1]));
				v104 = lo::<1, 2>(bsl_w(v90, { let w0 = l64(v101); let w1 = l64(v102); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
				v105 = add64(v101, splat64(63u64 as u64));
				v107 = add64(bsl_w(v90, { let w0 = l64(v105); let w1 = l64(v102); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
				v110 = lt64(v107, cat_w(v59, R([vdupq_n_u32(0); 1])));
				v111 = bic_r(v90, v110);
				v113 = bsl_r(v111, v59, (lo::<1, 2>(v107)));
				(v116, v117, v118) = (v90, v104, splat64(0u64 as u64));
				'l6: loop {
					'b16: {
						v119 = any(&v116);
						if v119 {
							v126 = clt_r(v117, v113);
							v127 = and_r(v116, v126);
							v128 = any(&v127);
							if v128 {
								'b25: {
									v131 = i67b3d7941cee57b9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, a0, a3, v117);
									v132 = v131;
									v134 = sub64(v132, v71);
									v135 = v81;
									v136 = and_r(v127, v135);
									v137 = any(&v136);
									if v137 {
										v140 = cat_w(v117, R([vdupq_n_u32(0); 1]));
										v143 = mul64(v140, cat_w((lo::<1, 2>(v75)), R([vdupq_n_u32(0); 1])));
										v144 = cat_w(v117, R([vdupq_n_u32(0); 1]));
										v150 = shl64(mul64(v144, sar64(v75, ((32i64 as i64) as u32) % 64)), (16u64 as u32) % 64);
										v155 = sub64(v134, add64(v150, shr64(v143, (16u64 as u32) % 64)));
										v158 = bsl_w(v136, sub64(v155, v79), v134);
										v161 = v158;
										break 'b25;
									} else {
										v161 = v134;
										break 'b25;
									}
								}
								v163 = mul64(cat_w(v117, R([vdupq_n_u32(0); 1])), v102);
								v165 = ge64(v163, add64(v101, splat64(64u64 as u64)));
								v169 = orr_r(v165, ge64(v101, add64(v163, v102)));
								v170 = and_r(v127, v169);
								v171 = bic_r(v127, v170);
								v173 = ge64(v163, v101);
								v174 = bic_r(v171, v173);
								v178 = shlv64(v161, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v163, v101))), R([vdupq_n_u32(0); 1]))), splat(63)));
								v186 = bsl_w(v127, orr_r(v118, bsl_w(v171, bsl_w(v174, shrv64(v161, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v101, v163))), R([vdupq_n_u32(0); 1]))), splat(63))), v178), splat64(0u64 as u64))), v118);
								v187 = bic_r(v127, v89);
								v188 = any(&v187);
								if v188 {
									v191 = bsl_r(v187, add_r(v117, splat(1u32 as u32)), v117);
									(v116, v117, v118) = (v187, v191, v186);
									continue 'l6;
								} else {
									v121 = v186;
									break 'b16;
								}
							} else {
								v121 = v118;
								break 'b16;
							}
						} else {
							v121 = v118;
							break 'b16;
						}
					}
					v122 = bsl_w(v90, v121, splat64(0u64 as u64));
					v123 = orr_r(v89, v90);
					(v94, v95, v96) = (v123, v121, v122);
					break 'b5;
				}
			} else {
				(v94, v95, v96) = (v89, splat64(0u64 as u64), splat64(0u64 as u64));
				break 'b5;
			}
		} else {
			(v94, v95, v96) = (v24, splat64(0u64 as u64), splat64(v26 as u64));
			break 'b5;
		}
	}
	'b13: {
		v97 = bic_r(v7, v94);
		v98 = any(&v97);
		if v98 {
			'b18: {
				v195 = ceq_r(v51, splat(2u32 as u32));
				v196 = and_r(v97, v195);
				v197 = any(&v196);
				if v197 {
					v203 = ceq_r(a4, splat(0u32 as u32));
					v204 = bic_r(v196, v203);
					v205 = bsl_r(v204, v63, v55);
					v207 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
					v208 = cat_w(v205, R([vdupq_n_u32(0); 1]));
					v210 = lo::<1, 2>(bsl_w(v196, { let w0 = l64(v207); let w1 = l64(v208); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
					v211 = add64(v207, splat64(63u64 as u64));
					v213 = add64(bsl_w(v196, { let w0 = l64(v211); let w1 = l64(v208); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
					v216 = lt64(v213, cat_w(v67, R([vdupq_n_u32(0); 1])));
					v217 = bic_r(v196, v216);
					v219 = bsl_r(v217, v67, (lo::<1, 2>(v213)));
					(v228, v229, v230) = (v196, v210, v95);
					'l17: loop {
						'b28: {
							v231 = any(&v228);
							if v231 {
								v239 = clt_r(v229, v219);
								v240 = and_r(v228, v239);
								v241 = any(&v240);
								if v241 {
									'b38: {
										v244 = if3d419094f15927a(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v240, a0, a3, v229);
										v245 = and_r(v240, v203);
										v246 = bic_r(v240, v203);
										v247 = any(&v245);
										if v247 {
											v250 = i67b3d7941cee57b9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v245, a0, a3, v244);
											v251 = v250;
											v253 = sub64(v251, v71);
											v256 = v253;
											break 'b38;
										} else {
											v256 = splat64(v26 as u64);
											break 'b38;
										}
									}
									v258 = bsl_w(v246, cat_w(v244, R([vdupq_n_u32(0); 1])), v256);
									v260 = mul64(cat_w(v229, R([vdupq_n_u32(0); 1])), v208);
									v262 = ge64(v260, add64(v207, splat64(64u64 as u64)));
									v266 = orr_r(v262, ge64(v207, add64(v260, v208)));
									v267 = and_r(v240, v266);
									v268 = bic_r(v240, v267);
									v270 = ge64(v260, v207);
									v271 = bic_r(v268, v270);
									v275 = shlv64(v258, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v260, v207))), R([vdupq_n_u32(0); 1]))), splat(63)));
									v283 = bsl_w(v240, orr_r(v230, bsl_w(v268, bsl_w(v271, shrv64(v258, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v207, v260))), R([vdupq_n_u32(0); 1]))), splat(63))), v275), splat64(0u64 as u64))), v230);
									v284 = bic_r(v240, v94);
									v285 = any(&v284);
									if v285 {
										v288 = bsl_r(v284, add_r(v229, splat(1u32 as u32)), v229);
										(v228, v229, v230) = (v284, v288, v283);
										continue 'l17;
									} else {
										v233 = v283;
										break 'b28;
									}
								} else {
									v233 = v230;
									break 'b28;
								}
							} else {
								v233 = v230;
								break 'b28;
							}
						}
						v234 = bic_r(v196, v94);
						v235 = bsl_w(v234, v233, v96);
						v236 = orr_r(v94, v234);
						(v222, v223, v224) = (v236, v233, v235);
						break 'b18;
					}
				} else {
					(v222, v223, v224) = (v94, v95, v96);
					break 'b18;
				}
			}
			v225 = bic_r(v97, v222);
			v226 = any(&v225);
			if v226 {
				'b37: {
					v292 = ceq_r(v51, splat(4u32 as u32));
					v293 = and_r(v225, v292);
					v294 = any(&v293);
					if v294 {
						'b40: {
							v298 = ceq_r(a4, splat(0u32 as u32));
							v299 = and_r(v293, v298);
							v300 = any(&v299);
							if v300 {
								v310 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
								(v319, v320, v321) = (v299, v67, splat(0u32 as u32));
								'l39: loop {
									'b53: {
										v322 = any(&v319);
										if v322 {
											v328 = cgt_r(sub_r(v320, v321), splat(1u32 as u32));
											v329 = and_r(v319, v328);
											v330 = any(&v329);
											if v330 {
												v334 = R(core::array::from_fn(|r| vshlq_u32(add_r(v321, v320).0[r], vdupq_n_s32(-1))));
												v337 = add_r(add_r(splat(v41 as u32), mul_r(v334, splat(v43 as u32))), splat(48u32 as u32));
												v340 = ld_u64((0u64.wrapping_add((v39 as u64))) as *const u8, ix_on(v329, v337), 1);
												v342 = ge64(v310, v340);
												v343 = and_r(v329, v342);
												v344 = bic_r(v329, v342);
												v345 = bsl_r(v343, v334, v321);
												v346 = bsl_r(v344, v334, v320);
												v347 = bic_r(v329, v222);
												(v319, v320, v321) = (v347, v346, v345);
												continue 'l39;
											} else {
												break 'b53;
											}
										} else {
											break 'b53;
										}
									}
									v324 = bic_r(v299, v222);
									(v350, v351, v352, v353) = (v324, v321, v24, v223);
									'l59: loop {
										'b76: {
											v354 = any(&v350);
											if v354 {
												v361 = clt_r(v351, v67);
												v362 = and_r(v350, v361);
												v363 = any(&v362);
												if v363 {
													'b96: {
														v367 = add_r(splat(v41 as u32), mul_r(v351, splat(v43 as u32)));
														v368 = add_r(v367, splat(48u32 as u32));
														v371 = ld_u64((0u64.wrapping_add((v39 as u64))) as *const u8, ix_on(v362, v368), 1);
														v372 = add64(v310, splat64(64u64 as u64));
														v374 = ge64(v371, v372);
														v375 = and_r(v362, v374);
														v376 = orr_r(v352, v375);
														v377 = bic_r(v362, v376);
														v378 = bic_r(v377, v222);
														v379 = any(&v378);
														if v379 {
															v384 = ld_u64((0u64.wrapping_add((v39 as u64))) as *const u8, ix_on(v378, v367), 1);
															v385 = add_r(v367, splat(8u32 as u32));
															v388 = ld_u64((0u64.wrapping_add((v39 as u64))) as *const u8, ix_on(v378, v385), 1);
															v389 = v388;
															v390 = v384;
															v391 = sub64(v389, v390);
															v392 = { let w0 = l64(v391); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
															v394 = sub_r(splat(64u32 as u32), (lo::<1, 2>(v392)));
															v395 = mul_r(v351, splat(128u32 as u32));
															v396 = sub_r(v59, v395);
															v398 = clt_r(splat(128u32 as u32), v396);
															v399 = bic_r(v378, v398);
															v400 = bsl_r(v399, v396, splat(128u32 as u32));
															v402 = ceq_r(v394, splat(0u32 as u32));
															v403 = and_r(v378, v402);
															v404 = bic_r(v378, v376);
															v405 = bic_r(v404, v403);
															v406 = bic_r(v405, v222);
															v407 = any(&v406);
															if v407 {
																'b108: {
																	v413 = ge64(v371, v310);
																	v414 = bic_r(v406, v413);
																	v415 = any(&v414);
																	if v415 {
																		v418 = sub64(v310, v371);
																		v419 = cat_w(v394, R([vdupq_n_u32(0); 1]));
																		v422 = bsl_r(v414, (lo::<1, 2>(bsl_w(v414, { let w0 = l64(v418); let w1 = l64(v419); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), splat(0u32 as u32));
																		v425 = v422;
																		break 'b108;
																	} else {
																		v425 = splat(0u32 as u32);
																		break 'b108;
																	}
																}
																v426 = add64(v310, splat64(63u64 as u64));
																v427 = sub64(v426, v371);
																v428 = cat_w(v394, R([vdupq_n_u32(0); 1]));
																v431 = add_r((lo::<1, 2>(bsl_w(v406, { let w0 = l64(v427); let w1 = l64(v428); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), splat(1u32 as u32));
																v433 = clt_r(v400, v431);
																v434 = bic_r(v406, v433);
																v435 = bsl_r(v434, v431, v400);
																v437 = lt64(v426, v371);
																v438 = and_r(v406, v437);
																v439 = bsl_r(v438, splat(0u32 as u32), v435);
																(v441, v442, v443) = (v406, v425, v353);
																'l114: loop {
																	v444 = any(&v441);
																	if v444 {
																		v447 = clt_r(v442, v439);
																		v448 = and_r(v441, v447);
																		v449 = any(&v448);
																		if v449 {
																			v453 = i67b3d7941cee57b9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v448, a0, a3, add_r(v395, v442));
																			v455 = sub64(v453, v390);
																			v458 = add64(v371, mul64(cat_w(v442, R([vdupq_n_u32(0); 1])), v428));
																			v459 = ge64(v458, v372);
																			v463 = orr_r(v459, ge64(v310, add64(v458, v428)));
																			v464 = and_r(v448, v463);
																			v465 = bic_r(v448, v464);
																			v467 = ge64(v458, v310);
																			v468 = bic_r(v465, v467);
																			v472 = shlv64(v455, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v458, v310))), R([vdupq_n_u32(0); 1]))), splat(63)));
																			v480 = bsl_w(v448, orr_r(v443, bsl_w(v465, bsl_w(v468, shrv64(v455, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v310, v458))), R([vdupq_n_u32(0); 1]))), splat(63))), v472), splat64(0u64 as u64))), v443);
																			v481 = bic_r(v448, v222);
																			v482 = any(&v481);
																			if v482 {
																				v486 = bsl_r(v481, add_r(v442, splat(1u32 as u32)), v442);
																				(v441, v442, v443) = (v481, v486, v480);
																				continue 'l114;
																			} else {
																				v410 = v480;
																				break 'b96;
																			}
																		} else {
																			v410 = v443;
																			break 'b96;
																		}
																	} else {
																		v410 = v443;
																		break 'b96;
																	}
																}
															} else {
																v410 = v353;
																break 'b96;
															}
														} else {
															v410 = v353;
															break 'b96;
														}
													}
													if v379 {
														v490 = bsl_r(v378, add_r(v351, splat(1u32 as u32)), v351);
														(v350, v351, v352, v353) = (v378, v490, v376, v410);
														continue 'l59;
													} else {
														v356 = v410;
														break 'b76;
													}
												} else {
													v356 = v353;
													break 'b76;
												}
											} else {
												v356 = v353;
												break 'b76;
											}
										}
										v357 = bsl_w(v324, v356, v224);
										v358 = orr_r(v222, v324);
										(v313, v314, v315) = (v358, v356, v357);
										break 'b40;
									}
								}
							} else {
								(v313, v314, v315) = (v222, v223, v224);
								break 'b40;
							}
						}
						v316 = bic_r(v293, v313);
						v317 = any(&v316);
						if v317 {
							'b61: {
								v494 = cgt_r(v55, splat(0u32 as u32));
								v495 = and_r(v316, v494);
								v496 = any(&v495);
								if v496 {
									v500 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
									v501 = cat_w(v55, R([vdupq_n_u32(0); 1]));
									v503 = lo::<1, 2>(bsl_w(v495, { let w0 = l64(v500); let w1 = l64(v501); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
									v504 = add64(v500, splat64(63u64 as u64));
									v506 = add64(bsl_w(v495, { let w0 = l64(v504); let w1 = l64(v501); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
									v509 = lt64(v506, cat_w(v67, R([vdupq_n_u32(0); 1])));
									v510 = bic_r(v495, v509);
									v512 = bsl_r(v510, v67, (lo::<1, 2>(v506)));
									(v534, v535, v536) = (v495, v503, v314);
									'l60: loop {
										v537 = any(&v534);
										if v537 {
											v540 = clt_r(v535, v512);
											v541 = and_r(v534, v540);
											v542 = any(&v541);
											if v542 {
												v546 = mul64(cat_w(v535, R([vdupq_n_u32(0); 1])), v501);
												v548 = add_r(splat(v41 as u32), mul_r(v535, splat(v43 as u32)));
												v551 = ld_u64((0u64.wrapping_add((v39 as u64))) as *const u8, ix_on(v541, v548), 1);
												v552 = v551;
												v554 = sub64(v552, v71);
												v556 = ge64(v546, add64(v500, splat64(64u64 as u64)));
												v560 = orr_r(v556, ge64(v500, add64(v546, v501)));
												v561 = and_r(v541, v560);
												v562 = bic_r(v541, v561);
												v564 = ge64(v546, v500);
												v565 = bic_r(v562, v564);
												v569 = shlv64(v554, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v546, v500))), R([vdupq_n_u32(0); 1]))), splat(63)));
												v577 = bsl_w(v541, orr_r(v536, bsl_w(v562, bsl_w(v565, shrv64(v554, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v500, v546))), R([vdupq_n_u32(0); 1]))), splat(63))), v569), splat64(0u64 as u64))), v536);
												v578 = bic_r(v541, v313);
												v579 = any(&v578);
												if v579 {
													v583 = bsl_r(v578, add_r(v535, splat(1u32 as u32)), v535);
													(v534, v535, v536) = (v578, v583, v577);
													continue 'l60;
												} else {
													v515 = v577;
													break 'b61;
												}
											} else {
												v515 = v536;
												break 'b61;
											}
										} else {
											v515 = v536;
											break 'b61;
										}
									}
								} else {
									v515 = v314;
									break 'b61;
								}
							}
							v516 = cat_w(v67, R([vdupq_n_u32(0); 1]));
							v522 = mul64(add64(shr64(add64(mul64(v516, cat_w(v55, R([vdupq_n_u32(0); 1]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(64u64 as u64));
							v524 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
							v525 = add64(v524, splat64(64u64 as u64));
							v527 = ge64(v522, v525);
							v528 = and_r(v316, v527);
							v529 = bsl_w(v528, v515, v315);
							v530 = orr_r(v313, v528);
							v531 = bic_r(v316, v530);
							v532 = any(&v531);
							if v532 {
								'b89: {
									v587 = lt64(v522, v524);
									v588 = and_r(v531, v587);
									v589 = bic_r(v531, v587);
									v590 = any(&v588);
									if v590 {
										v593 = sub64(v524, v522);
										v594 = cat_w(v63, R([vdupq_n_u32(0); 1]));
										v596 = lo::<1, 2>(bsl_w(v588, { let w0 = l64(v593); let w1 = l64(v594); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
										v599 = v596;
										break 'b89;
									} else {
										v599 = splat(v28 as u32);
										break 'b89;
									}
								}
								v600 = bsl_r(v589, splat(0u32 as u32), v599);
								v602 = sub64(add64(v524, splat64(63u64 as u64)), v522);
								v603 = cat_w(v63, R([vdupq_n_u32(0); 1]));
								v606 = add_r((lo::<1, 2>(bsl_w(v531, { let w0 = l64(v602); let w1 = l64(v603); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), splat(1u32 as u32));
								v608 = clt_r(v67, v606);
								v609 = bic_r(v531, v608);
								v610 = bsl_r(v609, v606, v67);
								(v612, v613, v614) = (v531, v600, v515);
								'l97: loop {
									'b111: {
										v615 = any(&v612);
										if v615 {
											v622 = clt_r(v613, v610);
											v623 = and_r(v612, v622);
											v624 = any(&v623);
											if v624 {
												v628 = add_r(splat(v41 as u32), mul_r(v613, splat(v43 as u32)));
												v629 = add_r(v628, splat(8u32 as u32));
												v632 = ld_u64((0u64.wrapping_add((v39 as u64))) as *const u8, ix_on(v623, v629), 1);
												v633 = v632;
												v636 = ld_u64((0u64.wrapping_add((v39 as u64))) as *const u8, ix_on(v623, v628), 1);
												v638 = sub64(v633, v636);
												v639 = { let w0 = l64(v638); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
												v641 = sub_r(splat(64u32 as u32), (lo::<1, 2>(v639)));
												v642 = add_r(v628, splat(48u32 as u32));
												v645 = ld_u64((0u64.wrapping_add((v39 as u64))) as *const u8, ix_on(v623, v642), 1);
												v646 = shl64(v645, (7u64 as u32) % 64);
												v648 = orr_r(v646, cat_w(v641, R([vdupq_n_u32(0); 1])));
												v651 = add64(v522, mul64(cat_w(v613, R([vdupq_n_u32(0); 1])), v603));
												v652 = ge64(v651, v525);
												v656 = orr_r(v652, ge64(v524, add64(v651, v603)));
												v657 = and_r(v623, v656);
												v658 = bic_r(v623, v657);
												v660 = ge64(v651, v524);
												v661 = bic_r(v658, v660);
												v665 = shlv64(v648, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v651, v524))), R([vdupq_n_u32(0); 1]))), splat(63)));
												v673 = bsl_w(v623, orr_r(v614, bsl_w(v658, bsl_w(v661, shrv64(v648, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v524, v651))), R([vdupq_n_u32(0); 1]))), splat(63))), v665), splat64(0u64 as u64))), v614);
												v674 = bic_r(v623, v530);
												v675 = any(&v674);
												if v675 {
													v679 = bsl_r(v674, add_r(v613, splat(1u32 as u32)), v613);
													(v612, v613, v614) = (v674, v679, v673);
													continue 'l97;
												} else {
													v617 = v673;
													break 'b111;
												}
											} else {
												v617 = v614;
												break 'b111;
											}
										} else {
											v617 = v614;
											break 'b111;
										}
									}
									v618 = bsl_w(v531, v617, v529);
									v619 = orr_r(v530, v531);
									(v303, v304, v305) = (v619, v617, v618);
									break 'b37;
								}
							} else {
								(v303, v304, v305) = (v530, v515, v529);
								break 'b37;
							}
						} else {
							(v303, v304, v305) = (v313, v314, v315);
							break 'b37;
						}
					} else {
						(v303, v304, v305) = (v222, v223, v224);
						break 'b37;
					}
				}
				v306 = bic_r(v225, v303);
				v307 = any(&v306);
				if v307 {
					'b58: {
						v683 = ceq_r(v51, splat(5u32 as u32));
						v684 = and_r(v306, v683);
						v685 = any(&v684);
						if v685 {
							'b63: {
								v689 = v39.wrapping_add(((v45 as u64)));
								v693 = add64(splat64(v689 as u64), cat_w(mul_r(mul_r(splat(8u32 as u32), a5), splat(v47 as u32)), R([vdupq_n_u32(0); 1])));
								v695 = ceq_r(a4, splat(1u32 as u32));
								v696 = and_r(v684, v695);
								v697 = any(&v696);
								if v697 {
									v706 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
									v707 = cat_w(v55, R([vdupq_n_u32(0); 1]));
									v709 = lo::<1, 2>(bsl_w(v696, { let w0 = l64(v706); let w1 = l64(v707); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
									v710 = add64(v706, splat64(63u64 as u64));
									v712 = add64(bsl_w(v696, { let w0 = l64(v710); let w1 = l64(v707); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
									v715 = lt64(v712, cat_w(v67, R([vdupq_n_u32(0); 1])));
									v716 = bic_r(v696, v715);
									v718 = bsl_r(v716, v67, (lo::<1, 2>(v712)));
									(v727, v728, v729) = (v696, v709, v304);
									'l62: loop {
										'b83: {
											v730 = any(&v727);
											if v730 {
												v738 = clt_r(v728, v718);
												v739 = and_r(v727, v738);
												v740 = any(&v739);
												if v740 {
													v744 = mul64(cat_w(v728, R([vdupq_n_u32(0); 1])), v707);
													v748 = lda_u64(add64(v693, cat_w(mul_r(splat(8u32 as u32), v728), R([vdupq_n_u32(0); 1]))), v739);
													v749 = v748;
													v751 = sub64(v749, v71);
													v753 = ge64(v744, add64(v706, splat64(64u64 as u64)));
													v757 = orr_r(v753, ge64(v706, add64(v744, v707)));
													v758 = and_r(v739, v757);
													v759 = bic_r(v739, v758);
													v761 = ge64(v744, v706);
													v762 = bic_r(v759, v761);
													v766 = shlv64(v751, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v744, v706))), R([vdupq_n_u32(0); 1]))), splat(63)));
													v774 = bsl_w(v739, orr_r(v729, bsl_w(v759, bsl_w(v762, shrv64(v751, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v706, v744))), R([vdupq_n_u32(0); 1]))), splat(63))), v766), splat64(0u64 as u64))), v729);
													v775 = bic_r(v739, v303);
													v776 = any(&v775);
													if v776 {
														v780 = bsl_r(v775, add_r(v728, splat(1u32 as u32)), v728);
														(v727, v728, v729) = (v775, v780, v774);
														continue 'l62;
													} else {
														v732 = v774;
														break 'b83;
													}
												} else {
													v732 = v729;
													break 'b83;
												}
											} else {
												v732 = v729;
												break 'b83;
											}
										}
										v733 = bic_r(v696, v303);
										v734 = bsl_w(v733, v732, v305);
										v735 = orr_r(v303, v733);
										(v721, v722, v723) = (v735, v732, v734);
										break 'b63;
									}
								} else {
									(v721, v722, v723) = (v303, v304, v305);
									break 'b63;
								}
							}
							v724 = bic_r(v684, v721);
							v725 = any(&v724);
							if v725 {
								v784 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
								v785 = cat_w(v63, R([vdupq_n_u32(0); 1]));
								v787 = lo::<1, 2>(bsl_w(v724, { let w0 = l64(v784); let w1 = l64(v785); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
								v788 = add64(v784, splat64(63u64 as u64));
								v790 = add64(bsl_w(v724, { let w0 = l64(v788); let w1 = l64(v785); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
								v793 = lt64(v790, cat_w(v59, R([vdupq_n_u32(0); 1])));
								v794 = bic_r(v724, v793);
								v796 = bsl_r(v794, v59, (lo::<1, 2>(v790)));
								(v799, v800, v801) = (v724, v787, v722);
								'l84: loop {
									'b100: {
										v802 = any(&v799);
										if v802 {
											v809 = clt_r(v800, v796);
											v810 = and_r(v799, v809);
											v811 = any(&v810);
											if v811 {
												v814 = i67b3d7941cee57b9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v810, a0, a3, v800);
												v815 = v814;
												(v818, v819, v820) = (v810, splat(0u32 as u32), v67);
												'l107: loop {
													'b119: {
														v821 = any(&v818);
														if v821 {
															v853 = clt_r(v819, v820);
															v854 = and_r(v818, v853);
															v855 = any(&v854);
															if v855 {
																v859 = R(core::array::from_fn(|r| vshlq_u32(add_r(v819, v820).0[r], vdupq_n_s32(-1))));
																v863 = lda_u64(add64(v693, cat_w(mul_r(splat(8u32 as u32), v859), R([vdupq_n_u32(0); 1]))), v854);
																v866 = lt64s(v863, v815);
																v867 = and_r(v854, v866);
																v868 = bic_r(v854, v866);
																v870 = bsl_r(v867, add_r(v859, splat(1u32 as u32)), v819);
																v871 = bsl_r(v868, v859, v820);
																v872 = bic_r(v854, v721);
																(v818, v819, v820) = (v872, v870, v871);
																continue 'l107;
															} else {
																break 'b119;
															}
														} else {
															break 'b119;
														}
													}
													v823 = bic_r(v810, v721);
													v825 = mul64(cat_w(v800, R([vdupq_n_u32(0); 1])), v785);
													v826 = cat_w(v819, R([vdupq_n_u32(0); 1]));
													v828 = ge64(v825, add64(v784, splat64(64u64 as u64)));
													v832 = orr_r(v828, ge64(v784, add64(v825, v785)));
													v833 = and_r(v823, v832);
													v834 = bic_r(v823, v833);
													v836 = ge64(v825, v784);
													v837 = bic_r(v834, v836);
													v841 = shlv64(v826, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v825, v784))), R([vdupq_n_u32(0); 1]))), splat(63)));
													v849 = bsl_w(v823, orr_r(v801, bsl_w(v834, bsl_w(v837, shrv64(v826, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v784, v825))), R([vdupq_n_u32(0); 1]))), splat(63))), v841), splat64(0u64 as u64))), v801);
													v850 = any(&v823);
													if v850 {
														v876 = bsl_r(v823, add_r(v800, splat(1u32 as u32)), v800);
														(v799, v800, v801) = (v823, v876, v849);
														continue 'l84;
													} else {
														v804 = v849;
														break 'b100;
													}
												}
											} else {
												v804 = v801;
												break 'b100;
											}
										} else {
											v804 = v801;
											break 'b100;
										}
									}
									v805 = bsl_w(v724, v804, v723);
									v806 = orr_r(v721, v724);
									(v700, v701) = (v806, v805);
									break 'b58;
								}
							} else {
								(v700, v701) = (v721, v723);
								break 'b58;
							}
						} else {
							(v700, v701) = (v303, v305);
							break 'b58;
						}
					}
					v702 = bic_r(v306, v700);
					v703 = bsl_w(v702, splat64(0u64 as u64), v701);
					v200 = v703;
					break 'b13;
				} else {
					v200 = v305;
					break 'b13;
				}
			} else {
				v200 = v224;
				break 'b13;
			}
		} else {
			v200 = v96;
			break 'b13;
		}
	}
	return v200;
}

/// `merge_encruns`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0186b52d3cad9b18(cx: Cx) {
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
	i443f396d9355b512(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `due_to_merge`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i018b501ef116b1a2(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v6: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v27: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: u64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: R<2>;
	let mut v67: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	'b4: {
		v2 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v11 = (l64(a0)[first(&v2)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			(v22, v23, v24, v25, v26) = (v2, splat(a1 as u32), splat(a2 as u32), v6, splat(1u32 as u32));
			'l3: loop {
				v27 = any(&v22);
				if v27 {
					v30 = cne_r(v23, splat(4294967295u32 as u32));
					v31 = and_r(v22, v30);
					v32 = any(&v31);
					if v32 {
						v35 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v31, a0, v23);
						v37 = lda_u32(add64(v35, splat64(360u64 as u64)), v31);
						v39 = lda_u32(add64(v35, splat64(364u64 as u64)), v31);
						v40 = add_r(v37, v39);
						v43 = cle_r(v24, R(core::array::from_fn(|r| vshlq_u32(v40.0[r], vdupq_n_s32(-1)))));
						v44 = and_r(v31, v43);
						v45 = orr_r(v25, v44);
						v46 = bic_r(v31, v45);
						v47 = any(&v46);
						if v47 {
							'b13: {
								v51 = bsl_r(v46, add_r(v24, v40), v24);
								v53 = bsl_r(v46, add_r(v26, splat(1u32 as u32)), v26);
								v54 = fla(cx.fp as u64 + 7424, 80);
								v55 = (l64(a0)[first(&v46)] as u64);
								v57 = eq64(a0, splat64(v55 as u64));
								v58 = bic_r(v46, v57);
								v59 = any(&v58);
								if v59 {
									id71e5632ebc0cf52(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v46, a0, v23);
									v63 = fla(cx.fp as u64 + 19456, 80);
									cpy(at((cx.fp as u64 + 7424), iota(0), 80), at((cx.fp as u64 + 19456), iota(0), 80), &v46, 80);
									break 'b13;
								} else {
									ib9d12298cde722a6(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v46, v55, v23);
									v67 = fla(cx.fp as u64 + 19456, 80);
									cpy(at((cx.fp as u64 + 7424), iota(0), 80), at((cx.fp as u64 + 19456), iota(0), 80), &v46, 80);
									break 'b13;
								}
							}
							v71 = ld_u32(((cx.fp as u64 + 7424).wrapping_add(52u64)) as *const u8, iota(0), 80);
							v72 = bsl_r(v46, v71, v23);
							(v22, v23, v24, v25, v26) = (v46, v72, v51, v45, v53);
							continue 'l3;
						} else {
							(v22, v23, v24, v25, v26) = (v46, v23, v24, v45, v26);
							continue 'l3;
						}
					} else {
						v20 = v26;
						break 'b4;
					}
				} else {
					v20 = v26;
					break 'b4;
				}
			}
		} else {
			v18 = i5e58f0f920366968(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v11, a1, a2);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `merge_pscan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i01cdc0ce6a7fc6a2(cx: Cx) {
	let mut v12: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: u32;
	let mut v45: u64;
	let mut v46: u64;
	let mut v57: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v63: u32;
	let mut v67: u32;
	let mut v72: u32;
	let mut v77: u32;
	let mut v91: u32;
	let mut v92: R<1>;
	let mut v93: u32;
	let mut v94: u64;
	let mut v95: u64;
	let mut v97: u64;
	let mut v100: u32;
	let mut v81: u32;
	let mut v86: u32;
	let mut v104: u32;
	let mut v108: u64;
	let mut v111: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v120: u32;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v125: u64;
	let mut v130: u32;
	let mut v131: bool;
	let mut v145: R<1>;
	let mut v142: u32;
	let mut v143: bool;
	let mut v136: u32;
	let mut v137: bool;
	let mut v146: bool;
	let mut v154: R<1>;
	let mut v150: u32;
	let mut v152: R<1>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v172: R<2>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v175: u64;
	let mut v176: R<2>;
	let mut v177: R<1>;
	let mut v178: u32;
	let mut v179: R<2>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v162: u32;
	let mut v156: i32;
	let mut v158: R<1>;
	let mut v186: R<2>;
	let mut v190: R<2>;
	let mut v194: u32;
	let mut v195: u64;
	let mut v196: R<2>;
	let mut v198: u32;
	let mut v199: u64;
	let mut v200: R<2>;
	let mut v202: R<2>;
	let mut v203: u64;
	let mut v205: u32;
	let mut v206: R<2>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: u64;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v218: R<2>;
	let mut v222: R<2>;
	let mut v227: R<2>;
	let mut v229: R<2>;
	let mut v230: u64;
	let mut v232: u32;
	let mut v235: u32;
	let mut v236: u32;
	let mut v256: u32;
	let mut v237: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<2>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: u32;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v264: R<2>;
	let mut v269: R<1>;
	let mut v270: u32;
	let mut v267: R<2>;
	let mut v303: R<1>;
	let mut v304: u32;
	let mut v462: R<2>;
	let mut v463: u64;
	let mut v464: R<2>;
	let mut v465: R<1>;
	let mut v466: u32;
	let mut v472: R<2>;
	let mut v473: u64;
	let mut v477: u64;
	let mut v479: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v278: R<1>;
	let mut v280: R<1>;
	let mut v281: u32;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v312: R<1>;
	let mut v314: R<1>;
	let mut v315: u32;
	let mut v483: R<2>;
	let mut v485: R<2>;
	let mut v487: R<2>;
	let mut v488: u64;
	let mut v490: u32;
	let mut v493: u32;
	let mut v285: R<1>;
	let mut v287: R<2>;
	let mut v290: R<2>;
	let mut v291: R<1>;
	let mut v292: u32;
	let mut v294: R<2>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v496: u32;
	let mut v497: u64;
	let mut v516: u64;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v301: bool;
	let mut v326: R<2>;
	let mut v327: R<1>;
	let mut v498: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: u32;
	let mut v520: R<2>;
	let mut v521: u32;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: bool;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v534: R<2>;
	let mut v536: R<2>;
	let mut v538: R<1>;
	let mut v540: R<2>;
	let mut v541: u32;
	let mut v635: R<2>;
	let mut v636: u64;
	let mut v637: R<2>;
	let mut v638: R<1>;
	let mut v639: u32;
	let mut v643: u64;
	let mut v644: u64;
	let mut v646: R<2>;
	let mut v647: u64;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v429: R<2>;
	let mut v430: R<1>;
	let mut v431: u32;
	let mut v432: u32;
	let mut v433: u32;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v349: R<1>;
	let mut v350: u32;
	let mut v546: R<1>;
	let mut v547: bool;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<1>;
	let mut v453: R<2>;
	let mut v454: R<1>;
	let mut v351: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v357: R<1>;
	let mut v359: R<1>;
	let mut v360: u32;
	let mut v549: R<1>;
	let mut v552: R<2>;
	let mut v555: R<1>;
	let mut v558: R<2>;
	let mut v364: R<2>;
	let mut v365: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v372: R<2>;
	let mut v373: R<1>;
	let mut v404: u32;
	let mut v379: R<2>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v388: R<2>;
	let mut v392: u32;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v395: u32;
	let mut v396: u32;
	let mut v567: u32;
	let mut v568: R<2>;
	let mut v569: u64;
	let mut v593: R<2>;
	let mut v594: u64;
	let mut v399: u64;
	let mut v400: u32;
	let mut v402: u32;
	let mut v570: u32;
	let mut v575: u32;
	let mut v577: u64;
	let mut v581: u32;
	let mut v583: u64;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v588: R<2>;
	let mut v589: u64;
	let mut v590: u32;
	let mut v596: R<2>;
	let mut v600: R<2>;
	let mut v602: R<2>;
	let mut v604: R<2>;
	let mut v607: bool;
	let mut v415: u32;
	let mut v613: R<2>;
	let mut v614: R<1>;
	let mut v617: R<2>;
	let mut v618: u64;
	let mut v619: R<2>;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v626: u64;
	let mut v629: u64;
	let mut v630: u32;
	'b5: {
		v12 = R([vdupq_n_u32(u32::MAX); 1]);
		v13 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(3) as u64);
		v17 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v40 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v41 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v45 = (cx.tg as u64 + 0);
		v46 = (cx.tg as u64 + 272);
		v57 = (((v16.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v59 = (((v16.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v60 = (((v16 as u64)) as *const u32).read_unaligned();
		if ((v40 != 0)) {
			v63 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v67 = (((v40.wrapping_add((((v41 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v63 >= v67)) {
				return;
			} else {
				v72 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v77 = (((v40.wrapping_add((((v41.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v72 >= v77)) {
					return;
				} else {
					v81 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v86 = (((v40.wrapping_add((((v41.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v81 >= v86)) {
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
	v91 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v92 = iota(cx.lid0);
	v93 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v94 = (cx.fp as u64 + 16896);
	v95 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v12, v13, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39);
	v97 = (cx.fp as u64 + 71680);
	{ let f = [(v97 as u64); 16]; core::ptr::copy(f[first(&v12)] as *const u8, (v95 as u64) as *mut u8, 176); }
	{ let f = [(v95 as u64); 16]; core::ptr::copy(f[first(&v12)] as *const u8, (v94 as u64) as *mut u8, 176); }
	v100 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v12, v18, v16, v91);
	if ((v100 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v104 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v12, v18, v16, v100);
			v108 = v14.wrapping_add((((v100.wrapping_mul(v57) as u64)).wrapping_mul(4u64)));
			v111 = v15.wrapping_add(((v100.wrapping_mul(v59) as u64)));
			v117 = ((v100.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v118 = v17.wrapping_add(v117);
			v119 = v18.wrapping_add(v117);
			v120 = v91.wrapping_sub(v104);
			v122 = ceq_r(v92, splat(0u32 as u32));
			v123 = any(&v122);
			if v123 {
				'b17: {
					v125 = v45.wrapping_add(0u64);
					v130 = (((v118.wrapping_add((((0u32.wrapping_add(v60) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v131 = (v120 >= v130);
					if v131 {
						v145 = splat(if v131 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v142 = (((v119.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v143 = (v142 != 0u32);
							if v143 {
								v154 = splat(if v143 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v150 = (((v119.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v152 = bsl_r(v122, splat(if ((v150 != 0u32)) { u32::MAX } else { 0 }), splat(if v143 { u32::MAX } else { 0 }));
								v154 = v152;
								break 'b24;
							}
						}
						v156 = (words1(and_r(v154, splat(1)))[first(&v122)] as i32);
						v158 = bsl_r(v122, splat(if ((v156 != 0)) { u32::MAX } else { 0 }), splat(if v131 { u32::MAX } else { 0 }));
						v145 = v158;
						break 'b17;
					}
				}
				'b27: {
					v146 = (words1(v145)[first(&v122)] != 0);
					if v146 {
						v162 = 1u32;
						break 'b27;
					} else {
						v162 = 0u32;
						break 'b27;
					}
				}
				(((v125 as u64)) as *mut u32).write_unaligned(v162);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v136 = (((v45.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v137 = (v136 != 0u32);
		if v137 {
			return;
		} else {
			'b28: {
				v166 = fla(cx.fp as u64 + 29184, 216);
				v167 = fla(cx.fp as u64 + 36096, 216);
				if1e0436c498d59a7(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v12, v94, v108, v111, false);
				v169 = fla(cx.fp as u64 + 74752, 216);
				cpy(at((cx.fp as u64 + 36096), iota(0), 216), at((cx.fp as u64 + 74752), iota(0), 216), &v12, 216);
				cpy(at((cx.fp as u64 + 29184), iota(0), 216), at((cx.fp as u64 + 36096), iota(0), 216), &v12, 216);
				v172 = fla(cx.fp as u64 + 43008, 64);
				v173 = v108.wrapping_add(4u64);
				v174 = (((v173 as u64)) as *const u32).read_unaligned();
				v175 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v12, v94, v174);
				v176 = fla(cx.fp as u64 + 29396, 216);
				v177 = ld_u32(((cx.fp as u64 + 29396)) as *const u8, iota(0), 216);
				v178 = (((cx.fp as u64 + 29396).wrapping_add(first(&v12) as u64 * 216)) as *const u32).read_unaligned();
				v179 = fla(cx.fp as u64 + 45056, 64);
				v181 = splat(if ((v175 == v175)) { u32::MAX } else { 0 });
				v182 = bic_r(v12, v181);
				v183 = any(&v182);
				if v183 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v12, splat64(v175 as u64), splat(v178 as u32));
					v186 = fla(cx.fp as u64 + 57856, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 57856), iota(0), 64), &v12, 64);
					break 'b28;
				} else {
					ia271358698530942(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v12, v175, v178);
					v190 = fla(cx.fp as u64 + 57856, 64);
					cpy(at((cx.fp as u64 + 45056), iota(0), 64), at((cx.fp as u64 + 57856), iota(0), 64), &v12, 64);
					break 'b28;
				}
			}
			'b31: {
				cpy(at((cx.fp as u64 + 43008), iota(0), 64), at((cx.fp as u64 + 45056), iota(0), 64), &v12, 64);
				v194 = (((v173 as u64)) as *const u32).read_unaligned();
				v195 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v12, v94, v194);
				v196 = fla(cx.fp as u64 + 47360, 104);
				v198 = (((v108.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v199 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v12, v94, v198);
				v200 = fla(cx.fp as u64 + 54784, 64);
				cpy(at((cx.fp as u64 + 54784), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v12, 64);
				v202 = ld_u64(((cx.fp as u64 + 54784)) as *const u8, iota(0), 64);
				v203 = (((cx.fp as u64 + 54784).wrapping_add(first(&v12) as u64 * 64)) as *const u64).read_unaligned();
				v205 = (((v203.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v206 = fla(cx.fp as u64 + 50688, 104);
				v208 = splat(if ((v199 == v199)) { u32::MAX } else { 0 });
				v209 = bic_r(v12, v208);
				v210 = (l64(v166)[first(&v12)] as u64);
				v212 = eq64(v166, splat64(v210 as u64));
				v213 = bic_r(v12, v212);
				v214 = orr_r(v209, v213);
				v215 = any(&v214);
				if v215 {
					ie359246c3897969b(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v12, splat64(v199 as u64), v166, splat(v205 as u32));
					v218 = fla(cx.fp as u64 + 80896, 104);
					cpy(at((cx.fp as u64 + 50688), iota(0), 104), at((cx.fp as u64 + 80896), iota(0), 104), &v12, 104);
					break 'b31;
				} else {
					ida7d540a920baf6e(Cx { fp: cx.fp.wrapping_add(54784), ..cx }, v12, v199, v210, v205);
					v222 = fla(cx.fp as u64 + 80896, 104);
					cpy(at((cx.fp as u64 + 50688), iota(0), 104), at((cx.fp as u64 + 80896), iota(0), 104), &v12, 104);
					break 'b31;
				}
			}
			'b35: {
				cpy(at((cx.fp as u64 + 47360), iota(0), 104), at((cx.fp as u64 + 50688), iota(0), 104), &v12, 104);
				cpy(at((cx.fp as u64 + 54784), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v12, 64);
				v227 = fla(cx.fp as u64 + 60416, 64);
				cpy(at((cx.fp as u64 + 60416), iota(0), 64), at((cx.fp as u64 + 54784), iota(0), 64), &v12, 64);
				v229 = ld_u64(((cx.fp as u64 + 60416)) as *const u8, iota(0), 64);
				v230 = (((cx.fp as u64 + 60416).wrapping_add(first(&v12) as u64 * 64)) as *const u64).read_unaligned();
				v232 = (((v230.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((0u32 < v232)) {
					(v235, v236) = (0u32, 0u32);
					'l34: loop {
						'b49: {
							v237 = add_r(splat(v235 as u32), v92);
							v239 = clt_r(v237, splat(v232 as u32));
							v240 = bic_r(v12, v239);
							v241 = ld_u64(((cx.fp as u64 + 54784)) as *const u8, iota(0), 64);
							v242 = fla(cx.fp as u64 + 54836, 64);
							v243 = ld_u32(((cx.fp as u64 + 54836)) as *const u8, iota(0), 64);
							v244 = mul_r(splat(4u32 as u32), v237);
							v248 = lda_u32(add64(v241, cat_w(add_r(v243, v244), R([vdupq_n_u32(0); 1]))), v239);
							v249 = bsl_r(v240, splat(0u32 as u32), v248);
							v250 = fla(cx.fp as u64 + 59392, 8);
							v251 = and_r(v92, splat(15));
							v252 = R(core::array::from_fn(|r| vshlq_u32(v92.0[r], vdupq_n_s32(-4))));
							v253 = v93.checked_div(16u32).unwrap_or(0);
							if ((v253 <= 1u32)) {
								v264 = fla(cx.fp as u64 + 62464, 4);
								{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 62464)) as *mut u32).add(16 * r), v.0[r]); } }
								(v269, v270) = (v249, 1u32);
								'l40: loop {
									v271 = { let v = words1(v269); let l = words1(splat(v270 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v272 = iota(cx.lid0 % 32);
									v274 = cge_r(v272, splat(v270 as u32));
									v275 = bic_r(v12, v274);
									v276 = bsl_r(v275, v269, v271);
									v278 = cge_r(v251, splat(v270 as u32));
									v280 = bsl_r(v278, add_r(v269, v276), v269);
									v281 = v270.wrapping_shl(1u32 as u32);
									if ((v281 < 16u32)) {
										(v269, v270) = (v280, v281);
										continue 'l40;
									} else {
										v285 = { let v = words1(v280); let l = words1(splat(15u32 as u32)); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										{ let v: R<1> = v285; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 62464)) as *mut u32).add(16 * r), v.0[r]); } }
										v287 = fla(cx.fp as u64 + 62208, 8);
										{ let i = words1(iota(0)); stjf_u32(sub_r(v280, v249), |j| (((cx.fp as u64 + 62208)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v290 = fla(cx.fp as u64 + 62212, 8);
										v291 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 62464)) as *const u32).add(16 * r))));
										v292 = (((cx.fp as u64 + 62464).wrapping_add(first(&v12) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stjf_u32(splat(v292 as u32), |j| (((cx.fp as u64 + 62212)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v294 = fla(cx.fp as u64 + 63488, 8);
										cpy(at((cx.fp as u64 + 63488), iota(0), 8), at((cx.fp as u64 + 62208), iota(0), 8), &v12, 8);
										break 'b49;
									}
								}
							} else {
								v267 = fla(cx.fp as u64 + 62464, 4);
								(v303, v304) = (v249, 1u32);
								'l41: loop {
									v305 = { let v = words1(v303); let l = words1(splat(v304 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
									v306 = iota(cx.lid0 % 32);
									v308 = cge_r(v306, splat(v304 as u32));
									v309 = bic_r(v12, v308);
									v310 = bsl_r(v309, v303, v305);
									v312 = cge_r(v251, splat(v304 as u32));
									v314 = bsl_r(v312, add_r(v303, v310), v303);
									v315 = v304.wrapping_shl(1u32 as u32);
									if ((v315 < 16u32)) {
										(v303, v304) = (v314, v315);
										continue 'l41;
									} else {
										'b56: {
											{ let v: R<1> = v314; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 62464)) as *mut u32).add(16 * r), v.0[r]); } }
											v321 = ceq_r(v251, splat(15u32 as u32));
											v322 = any(&v321);
											if v322 {
												v326 = add64(splat64(v45 as u64), mul64(cat_w(v252, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
												v327 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 62464)) as *const u32).add(16 * r))));
												{ let i = words1(v252); stj_u32(v321, v327, |j| ((0u64.wrapping_add((v45 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b56;
											} else {
												break 'b56;
											}
										}
										'b81: {
											if ((v253 <= 16u32)) {
												v335 = clt_r(v251, splat(v253 as u32));
												v336 = bic_r(v12, v335);
												v340 = ld_u32(base_on(&v335, 0u64.wrapping_add((v45 as u64))), ix_on(v335, v251), 4);
												v341 = bsl_r(v336, splat(0u32 as u32), v340);
												(v349, v350) = (v341, 1u32);
												'l70: loop {
													v351 = { let v = words1(v349); let l = words1(splat(v350 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v353 = cge_r(v306, splat(v350 as u32));
													v354 = bic_r(v12, v353);
													v355 = bsl_r(v354, v349, v351);
													v357 = cge_r(v251, splat(v350 as u32));
													v359 = bsl_r(v357, add_r(v349, v355), v349);
													v360 = v350.wrapping_shl(1u32 as u32);
													if ((v360 < 16u32)) {
														(v349, v350) = (v359, v360);
														continue 'l70;
													} else {
														v364 = fla(cx.fp as u64 + 62208, 8);
														v365 = sub_r(v359, v341);
														v367 = { let v = words1(v365); let l = words1(and_r(v252, splat(15u32 as u32))); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														v368 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 62464)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v367, v368), v249), |j| (((cx.fp as u64 + 62208)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v372 = fla(cx.fp as u64 + 62212, 8);
														v373 = { let v = words1(v359); let l = words1(splat(15u32 as u32)); let b = bits(&v12); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
														{ let i = words1(iota(0)); stjf_u32(v373, |j| (((cx.fp as u64 + 62212)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														break 'b81;
													}
												}
											} else {
												'b79: {
													if v123 {
														'b84: {
															if v123 {
																if ((0u32 < v253)) {
																	(v395, v396) = (0u32, 0u32);
																	'l87: loop {
																		v399 = v45.wrapping_add((((v395 as u64)).wrapping_mul(4u64)));
																		v400 = (((v399 as u64)) as *const u32).read_unaligned();
																		(((v399 as u64)) as *mut u32).write_unaligned(v396);
																		v402 = v396.wrapping_add(v400);
																		if v123 {
																			v415 = v395.wrapping_add(1u32);
																			if v123 {
																				if ((v415 < v253)) {
																					(v395, v396) = (v415, v402);
																					continue 'l87;
																				} else {
																					v404 = v402;
																					break 'b84;
																				}
																			} else {
																				v404 = v402;
																				break 'b84;
																			}
																		} else {
																			v404 = v402;
																			break 'b84;
																		}
																	}
																} else {
																	v404 = 0u32;
																	break 'b84;
																}
															} else {
																v404 = 0u32;
																break 'b84;
															}
														}
														(((v45.wrapping_add((((v253 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v404);
														break 'b79;
													} else {
														break 'b79;
													}
												}
												v379 = fla(cx.fp as u64 + 62208, 8);
												v383 = ld_u32((0u64.wrapping_add((v45 as u64))) as *const u8, v252, 4);
												v384 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 62464)) as *const u32).add(16 * r))));
												{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v383, v384), v249), |j| (((cx.fp as u64 + 62208)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v388 = fla(cx.fp as u64 + 62212, 8);
												v392 = (((v45.wrapping_add((((v253 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v392 as u32), |j| (((cx.fp as u64 + 62212)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												break 'b81;
											}
										}
										v345 = fla(cx.fp as u64 + 62208, 8);
										v346 = fla(cx.fp as u64 + 63488, 8);
										cpy(at((cx.fp as u64 + 63488), iota(0), 8), at((cx.fp as u64 + 62208), iota(0), 8), &v12, 8);
										break 'b49;
									}
								}
							}
						}
						'b62: {
							v297 = fla(cx.fp as u64 + 63488, 8);
							v298 = fla(cx.fp as u64 + 59648, 8);
							cpy(at((cx.fp as u64 + 59648), iota(0), 8), at((cx.fp as u64 + 63488), iota(0), 8), &v12, 8);
							cpy(at((cx.fp as u64 + 59392), iota(0), 8), at((cx.fp as u64 + 59648), iota(0), 8), &v12, 8);
							v301 = any(&v239);
							if v301 {
								'b67: {
									v424 = cne_r(v249, splat(0u32 as u32));
									v425 = and_r(v239, v424);
									v426 = any(&v425);
									if v426 {
										v436 = ld_u64(((cx.fp as u64 + 54784)) as *const u8, iota(0), 64);
										v437 = fla(cx.fp as u64 + 54840, 64);
										v438 = ld_u32(((cx.fp as u64 + 54840)) as *const u8, iota(0), 64);
										v439 = ld_u32(((cx.fp as u64 + 59392)) as *const u8, iota(0), 8);
										sta_u32(add64(v436, cat_w(add_r(v438, mul_r(splat(4u32 as u32), add_r(splat(v236 as u32), v439))), R([vdupq_n_u32(0); 1]))), v425, v237);
										break 'b67;
									} else {
										break 'b67;
									}
								}
								v448 = ld_u64(((cx.fp as u64 + 54784)) as *const u8, iota(0), 64);
								v449 = fla(cx.fp as u64 + 54808, 64);
								v450 = ld_u32(((cx.fp as u64 + 54808)) as *const u8, iota(0), 64);
								v453 = add64(v448, cat_w(add_r(v450, v244), R([vdupq_n_u32(0); 1])));
								v454 = ld_u32(((cx.fp as u64 + 59392)) as *const u8, iota(0), 8);
								sta_u32(v453, v239, sub_r(add_r(add_r(splat(v236 as u32), v454), v249), splat(1u32 as u32)));
								break 'b62;
							} else {
								break 'b62;
							}
						}
						v429 = fla(cx.fp as u64 + 59396, 8);
						v430 = ld_u32(((cx.fp as u64 + 59396)) as *const u8, iota(0), 8);
						v431 = (((cx.fp as u64 + 59396).wrapping_add(first(&v12) as u64 * 8)) as *const u32).read_unaligned();
						v432 = v236.wrapping_add(v431);
						v433 = v235.wrapping_add(v93);
						if ((v433 < v232)) {
							(v235, v236) = (v433, v432);
							continue 'l34;
						} else {
							v256 = v432;
							break 'b35;
						}
					}
				} else {
					v256 = 0u32;
					break 'b35;
				}
			}
			'b42: {
				v258 = cne_r(v92, splat(0u32 as u32));
				v259 = bic_r(v12, v258);
				v260 = any(&v259);
				if v260 {
					v462 = ld_u64(((cx.fp as u64 + 54784)) as *const u8, iota(0), 64);
					v463 = (((cx.fp as u64 + 54784).wrapping_add(first(&v259) as u64 * 64)) as *const u64).read_unaligned();
					v464 = fla(cx.fp as u64 + 54840, 64);
					v465 = ld_u32(((cx.fp as u64 + 54840)) as *const u8, iota(0), 64);
					v466 = (((cx.fp as u64 + 54840).wrapping_add(first(&v259) as u64 * 64)) as *const u32).read_unaligned();
					(((v463.wrapping_add(((v466.wrapping_add(4u32.wrapping_mul(v256)) as u64))) as u64)) as *mut u32).write_unaligned(v232);
					v472 = ld_u64(((cx.fp as u64 + 54784)) as *const u8, iota(0), 64);
					v473 = (((cx.fp as u64 + 54784).wrapping_add(first(&v259) as u64 * 64)) as *const u64).read_unaligned();
					(((v473.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned(v256);
					v477 = (((v195.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
					v479 = i0a0519719b1b5acb(Cx { fp: cx.fp.wrapping_add(60416), ..cx }, v259, v195, v119, 1u32, ((v477 as u32)), v256);
					break 'b42;
				} else {
					break 'b42;
				}
			}
			'b53: {
				cpy(at((cx.fp as u64 + 54784), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v12, 64);
				v483 = fla(cx.fp as u64 + 56832, 104);
				cpy(at((cx.fp as u64 + 56832), iota(0), 104), at((cx.fp as u64 + 47360), iota(0), 104), &v12, 104);
				v485 = fla(cx.fp as u64 + 64000, 64);
				cpy(at((cx.fp as u64 + 64000), iota(0), 64), at((cx.fp as u64 + 54784), iota(0), 64), &v12, 64);
				v487 = ld_u64(((cx.fp as u64 + 64000)) as *const u8, iota(0), 64);
				v488 = (((cx.fp as u64 + 64000).wrapping_add(first(&v12) as u64 * 64)) as *const u64).read_unaligned();
				v490 = (((v488.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v493 = v490.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
				if ((0u32 < v493)) {
					(v496, v497) = (0u32, 0u64);
					'l52: loop {
						v498 = add_r(splat(v496 as u32), v92);
						v500 = clt_r(v498, splat(v493 as u32));
						v501 = bic_r(v12, v500);
						v502 = ld_u64(((cx.fp as u64 + 56832)) as *const u8, iota(0), 104);
						v503 = fla(cx.fp as u64 + 56844, 104);
						v504 = ld_u32(((cx.fp as u64 + 56844)) as *const u8, iota(0), 104);
						v505 = mul_r(splat(8u32 as u32), v498);
						v509 = lda_u64(add64(v502, cat_w(add_r(v504, v505), R([vdupq_n_u32(0); 1]))), v500);
						v510 = bsl_w(v501, splat64(0u64 as u64), v509);
						v511 = fla(cx.fp as u64 + 62208, 16);
						v512 = and_r(v92, splat(15));
						v513 = R(core::array::from_fn(|r| vshlq_u32(v92.0[r], vdupq_n_s32(-4))));
						v514 = v93.checked_div(16u32).unwrap_or(0);
						(v520, v521) = (v510, 1u32);
						'l57: loop {
							v522 = lo::<1, 2>(v520);
							v523 = { let v = words1(v522); let l = words1(splat(v521 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v524 = iota(cx.lid0 % 32);
							v526 = cge_r(v524, splat(v521 as u32));
							v527 = bic_r(v12, v526);
							v528 = bsl_r(v527, v522, v523);
							v530 = lo::<1, 2>(shr64(v520, (32u64 as u32) % 64));
							v531 = { let v = words1(v530); let l = words1(splat(v521 as u32)); let b = bits(&v12); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
							v534 = shl64(cat_w(bsl_r(v527, v530, v531), R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
							v536 = orr_r(v534, cat_w(v528, R([vdupq_n_u32(0); 1])));
							v538 = cge_r(v512, splat(v521 as u32));
							v540 = bsl_w(v538, add64(v520, v536), v520);
							v541 = v521.wrapping_shl(1u32 as u32);
							if ((v541 < 16u32)) {
								(v520, v521) = (v540, v541);
								continue 'l57;
							} else {
								'b80: {
									v546 = ceq_r(v512, splat(15u32 as u32));
									v547 = any(&v546);
									if v547 {
										v549 = mul_r(splat(2u32 as u32), v513);
										v552 = add64(splat64(v46 as u64), mul64(cat_w(v549, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										{ let i = words1(v549); stj_u32(v546, (lo::<1, 2>(v540)), |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v555 = add_r(v549, splat(1u32 as u32));
										v558 = add64(splat64(v46 as u64), mul64(cat_w(v555, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
										{ let i = words1(v555); stj_u32(v546, (lo::<1, 2>(shr64(v540, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((v46 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										break 'b80;
									} else {
										break 'b80;
									}
								}
								'b89: {
									if ((0u32 < v514)) {
										(v567, v568, v569) = (0u32, splat64(0u64 as u64), 0u64);
										'l88: loop {
											v570 = 2u32.wrapping_mul(v567);
											v575 = (((v46.wrapping_add((((v570.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											v577 = ((v575 as u64)).wrapping_shl(32u64 as u32);
											v581 = (((v46.wrapping_add((((v570 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											v583 = (v577 | ((v581 as u64)));
											v585 = clt_r(splat(v567 as u32), v513);
											v586 = bic_r(v12, v585);
											v588 = add64(v568, bsl_w(v586, splat64(0u64 as u64), splat64(v583 as u64)));
											v589 = v569.wrapping_add(v583);
											v590 = v567.wrapping_add(1u32);
											if ((v590 < v514)) {
												(v567, v568, v569) = (v590, v588, v589);
												continue 'l88;
											} else {
												(v593, v594) = (v588, v589);
												break 'b89;
											}
										}
									} else {
										(v593, v594) = (splat64(0u64 as u64), 0u64);
										break 'b89;
									}
								}
								'b98: {
									v596 = fla(cx.fp as u64 + 66560, 16);
									{ let i = words1(iota(0)); stjf_u64(sub64(add64(v593, v540), v510), |j| (((cx.fp as u64 + 66560)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
									v600 = fla(cx.fp as u64 + 66568, 16);
									{ let i = words1(iota(0)); stjf_u64(splat64(v594 as u64), |j| (((cx.fp as u64 + 66568)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
									v602 = fla(cx.fp as u64 + 67072, 16);
									cpy(at((cx.fp as u64 + 67072), iota(0), 16), at((cx.fp as u64 + 66560), iota(0), 16), &v12, 16);
									v604 = fla(cx.fp as u64 + 62720, 16);
									cpy(at((cx.fp as u64 + 62720), iota(0), 16), at((cx.fp as u64 + 67072), iota(0), 16), &v12, 16);
									cpy(at((cx.fp as u64 + 62208), iota(0), 16), at((cx.fp as u64 + 62720), iota(0), 16), &v12, 16);
									v607 = any(&v500);
									if v607 {
										v613 = ld_u64(((cx.fp as u64 + 56832)) as *const u8, iota(0), 104);
										v614 = ld_u32(((cx.fp as u64 + 56844)) as *const u8, iota(0), 104);
										v617 = add64(v613, cat_w(add_r(v614, v505), R([vdupq_n_u32(0); 1])));
										v618 = (v497 as u64);
										v619 = ld_u64(((cx.fp as u64 + 62208)) as *const u8, iota(0), 16);
										sta_u64(v617, v500, add64(splat64(v618 as u64), v619));
										break 'b98;
									} else {
										break 'b98;
									}
								}
								v624 = fla(cx.fp as u64 + 62216, 16);
								v625 = ld_u64(((cx.fp as u64 + 62216)) as *const u8, iota(0), 16);
								v626 = (((cx.fp as u64 + 62216).wrapping_add(first(&v12) as u64 * 16)) as *const u64).read_unaligned();
								v629 = ((((v497 as u64)).wrapping_add(v626)) as u64);
								v630 = v496.wrapping_add(v93);
								if ((v630 < v493)) {
									(v496, v497) = (v630, v629);
									continue 'l52;
								} else {
									v516 = v629;
									break 'b53;
								}
							}
						}
					}
				} else {
					v516 = 0u64;
					break 'b53;
				}
			}
			if v260 {
				v635 = ld_u64(((cx.fp as u64 + 56832)) as *const u8, iota(0), 104);
				v636 = (((cx.fp as u64 + 56832).wrapping_add(first(&v259) as u64 * 104)) as *const u64).read_unaligned();
				v637 = fla(cx.fp as u64 + 56844, 104);
				v638 = ld_u32(((cx.fp as u64 + 56844)) as *const u8, iota(0), 104);
				v639 = (((cx.fp as u64 + 56844).wrapping_add(first(&v259) as u64 * 104)) as *const u32).read_unaligned();
				v643 = v636.wrapping_add(((v639.wrapping_add(8u32.wrapping_mul(v493)) as u64)));
				v644 = (v516 as u64);
				(((v643 as u64)) as *mut u64).write_unaligned(v644);
				v646 = ld_u64(((cx.fp as u64 + 54784)) as *const u8, iota(0), 64);
				v647 = (((cx.fp as u64 + 54784).wrapping_add(first(&v259) as u64 * 64)) as *const u64).read_unaligned();
				(((v647.wrapping_add(40u64) as u64)) as *mut u64).write_unaligned(v644);
				return;
			} else {
				return;
			}
		}
	}
}

/// `consolidate_stats_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i01f79f9992cd702d(cx: Cx) {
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
	iafd403f05ec3b667(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `layer_part_rows`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i021bea9f54707b6d(cx: Cx, k: R<1>, a0: u64, a1: R<2>) {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: bool;
	let mut v23: u64;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v31: R<2>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v43: R<1>;
	let mut v45: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: R<2>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v64: R<2>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v15 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v21 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v23 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v24 = fla(cx.fp as u64 + 2816, 8);
		zro(at((cx.fp as u64 + 2816), iota(0), 8), &v1, 8);
		{ let i = words1(iota(0)); stj_u32(v1, splat(v15 as u32), |j| (((cx.fp as u64 + 2816)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v27 = fla(cx.fp as u64 + 2820, 8);
		{ let i = words1(iota(0)); stj_u32(v1, splat(v17 as u32), |j| (((cx.fp as u64 + 2820)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		if ((v19 == 4294967295u32)) {
			break 'b3;
		} else {
			if v21 {
				break 'b3;
			} else {
				'b8: {
					v37 = ibea7fbe7236d0e43(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v1, a0, a1);
					v39 = ceq_r(v37, splat(4294967295u32 as u32));
					v40 = and_r(v1, v39);
					v41 = any(&v40);
					if v41 {
						v43 = ld_u32(((cx.fp as u64 + 2816)) as *const u8, iota(0), 8);
						{ let i = words1(iota(0)); stj_u32(v40, v43, |j| (((cx.fp as u64 + 2820)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
						v45 = fla(cx.fp as u64 + 3584, 8);
						cpy(at((cx.fp as u64 + 3584), iota(0), 8), at((cx.fp as u64 + 2816), iota(0), 8), &v40, 8);
						v49 = v40;
						break 'b8;
					} else {
						v49 = v9;
						break 'b8;
					}
				}
				v50 = bic_r(v1, v49);
				v51 = any(&v50);
				if v51 {
					v53 = i575ac1b2bce2b9bc(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v50, v23, 0u32, v37, 4u32, 0u64);
					{ let i = words1(iota(0)); stj_u32(v50, add_r(splat(v15 as u32), (lo::<1, 2>(v53))), |j| (((cx.fp as u64 + 2816)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v58 = ld_u32(((cx.fp as u64 + 2816)) as *const u8, iota(0), 8);
					v59 = i575ac1b2bce2b9bc(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v50, v23, 0u32, v37, 2u32, 0u64);
					{ let i = words1(iota(0)); stj_u32(v50, add_r(v58, (lo::<1, 2>(v59))), |j| (((cx.fp as u64 + 2820)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v64 = fla(cx.fp as u64 + 3584, 8);
					cpy(at((cx.fp as u64 + 3584), iota(0), 8), at((cx.fp as u64 + 2816), iota(0), 8), &v50, 8);
					return ;
				} else {
					return ;
				}
			}
		}
	}
	v31 = fla(cx.fp as u64 + 3584, 8);
	cpy(at((cx.fp as u64 + 3584), iota(0), 8), at((cx.fp as u64 + 2816), iota(0), 8), &v1, 8);
	return ;
}

/// `ix_entry`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i021c0209f99900d3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: u32;
	let mut v11: u32;
	let mut v14: i64;
	let mut v17: i32;
	let mut v21: u32;
	v2 = k;
	v10 = (((a1.wrapping_add(216u64) as u64)) as *const u32).read_unaligned();
	v11 = v10.wrapping_add(112u32);
	v14 = (((v11 & ((!7u32)))) as i64);
	v17 = (((a0.wrapping_add(((v11 as u64))) as u64)) as *const i32).read_unaligned();
	v21 = (v14.wrapping_add((((v17 as i64)).wrapping_mul((8i64 as i64)))) as u32);
	return add_r(splat(v21 as u32), mul_r(a2, splat(120u32 as u32)));
}


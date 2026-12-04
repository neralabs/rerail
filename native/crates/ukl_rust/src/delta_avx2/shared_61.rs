//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `enc_sample`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8476127ee719fce7(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) {
	let mut v2: R<1>;
	let mut v27: i64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: R<2>;
	let mut v31: u64;
	let mut v33: u64;
	let mut v37: R<2>;
	let mut v38: i64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: u64;
	let mut v47: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: R<2>;
	let mut v58: u64;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: u32;
	let mut v75: bool;
	let mut v77: R<2>;
	let mut v106: u32;
	let mut v107: u32;
	let mut v108: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v113: u32;
	let mut v245: u32;
	let mut v82: u32;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: u64;
	let mut v88: u64;
	let mut v89: u32;
	let mut v90: u64;
	let mut v91: u32;
	let mut v97: u32;
	let mut v99: u32;
	let mut v120: u32;
	let mut v123: i64;
	let mut v127: i64;
	let mut v128: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v138: i64;
	let mut v140: u64;
	let mut v144: u64;
	let mut v146: u64;
	let mut v150: i64;
	let mut v152: R<2>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v180: u64;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v187: R<2>;
	let mut v191: u64;
	let mut v195: R<2>;
	let mut v196: u64;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v203: R<2>;
	let mut v207: u64;
	let mut v214: u32;
	let mut v215: u32;
	let mut v216: R<1>;
	let mut v219: u64;
	let mut v220: u64;
	let mut v223: u64;
	let mut v227: u64;
	let mut v228: R<2>;
	let mut v232: u32;
	let mut v235: u32;
	let mut v240: u32;
	'b4: {
		v2 = k;
		v27 = 0i64;
		v28 = a0.wrapping_add(248u64);
		v29 = (((v28 as u64)) as *const u64).read_unaligned();
		v30 = fla(cx.fp as u64 + 12800, 88);
		v31 = (cx.fp as u64 + 15616);
		if200b54bc4d9f444(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v29, a4);
		v33 = (cx.fp as u64 + 29696);
		{ let f = [(v33 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v31 as u64) as *mut u8, 88); }
		cpy(at((cx.fp as u64 + 12800), iota(0), 88), [(v31 as u64); 8], &v2, 88);
		{ let i = words1(iota(0)); stj_u64(v2, splat64((9223372036854775807i64 as i64) as u64), |j| (((cx.fp as u64 + 12800)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v37 = fla(cx.fp as u64 + 12808, 88);
		v38 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		{ let i = words1(iota(0)); stj_u64(v2, splat64(v38 as u64), |j| (((cx.fp as u64 + 12808)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v40 = fla(cx.fp as u64 + 12816, 88);
		v41 = ld_u64(((cx.fp as u64 + 12808)) as *const u8, iota(0), 88);
		{ let i = words1(iota(0)); stj_u64(v2, v41, |j| (((cx.fp as u64 + 12816)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v43 = add64(v30, splat64(40u64 as u64));
		v44 = (cx.fp as u64 + 26112);
		(((v44 as u64)) as *mut u64).write_unaligned(((!0u64)));
		v47 = (cx.fp as u64 + 26120);
		(((v47 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v49 = (cx.fp as u64 + 26624);
		{ let f = [(v44 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v49 as u64) as *mut u8, 16); }
		v51 = (cx.fp as u64 + 18432);
		{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v51 as u64) as *mut u8, 16); }
		cpy(at((cx.fp as u64 + 12800).wrapping_add(40u64), iota(0), 88), [(v51 as u64); 8], &v2, 16);
		v54 = add64(v30, splat64(56u64 as u64));
		(((v44 as u64)) as *mut u64).write_unaligned(0u64);
		(((v47 as u64)) as *mut i64).write_unaligned(v38);
		{ let f = [(v44 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v49 as u64) as *mut u8, 16); }
		v58 = (cx.fp as u64 + 18944);
		{ let f = [(v49 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v58 as u64) as *mut u8, 16); }
		cpy(at((cx.fp as u64 + 12800).wrapping_add(56u64), iota(0), 88), [(v58 as u64); 8], &v2, 16);
		v61 = fla(cx.fp as u64 + 12872, 88);
		{ let i = words1(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64 + 12872)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v63 = fla(cx.fp as u64 + 12880, 88);
		{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64 + 12880)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		v65 = fla(cx.fp as u64 + 12884, 88);
		v66 = iabbf93630aa422a3(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a3);
		{ let i = words1(iota(0)); stj_u32(v2, v66, |j| (((cx.fp as u64 + 12884)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
		if ((0u32 < a3)) {
			(v70, v71, v72, v73) = (0u32, splat64(v27 as u64), splat64(v27 as u64), splat64(v27 as u64));
			'l3: loop {
				'b9: {
					v74 = v70.checked_div(128u32).unwrap_or(0);
					v75 = any(&v2);
					if v75 {
						'b10: {
							v106 = v74.wrapping_mul(128u32);
							v107 = v70.wrapping_add(256u32);
							v108 = (v107 < a3);
							if v108 {
								v113 = v107;
								break 'b10;
							} else {
								v113 = a3;
								break 'b10;
							}
						}
						if ((v106 < v113)) {
							(v82, v83, v84, v85) = (v74, v71, v72, v73);
							'l17: loop {
								'b22: {
									v86 = (cx.fp as u64 + 26112);
									{ let f = [(v28 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v86 as u64) as *mut u8, 104); }
									v88 = (cx.fp as u64 + 26148);
									v89 = (((v88 as u64)) as *const u32).read_unaligned();
									v90 = (cx.fp as u64 + 26200);
									v91 = (((v90 as u64)) as *const u32).read_unaligned();
									v97 = v89.wrapping_add(a1.wrapping_mul(v91).wrapping_add(v82).wrapping_mul(6u32).wrapping_add(a2).wrapping_mul(64u32));
									v99 = a3.wrapping_sub(v82.wrapping_mul(128u32));
									if ((128u32 < v99)) {
										v120 = 128u32;
										break 'b22;
									} else {
										v120 = v99;
										break 'b22;
									}
								}
								'b25: {
									v123 = (((v29.wrapping_add(((v97 as u64))) as u64)) as *const i64).read_unaligned();
									v127 = (((v29.wrapping_add(((v97.wrapping_add(8u32) as u64))) as u64)) as *const i64).read_unaligned();
									v128 = (cx.fp as u64 + 20992);
									v132 = (((v29.wrapping_add(((v97.wrapping_add(16u32) as u64))) as u64)) as *const u64).read_unaligned();
									(((v128 as u64)) as *mut u64).write_unaligned(v132);
									v134 = (cx.fp as u64 + 21000);
									v138 = (((v29.wrapping_add(((v97.wrapping_add(24u32) as u64))) as u64)) as *const i64).read_unaligned();
									(((v134 as u64)) as *mut i64).write_unaligned(v138);
									v140 = (cx.fp as u64 + 21504);
									v144 = (((v29.wrapping_add(((v97.wrapping_add(32u32) as u64))) as u64)) as *const u64).read_unaligned();
									(((v140 as u64)) as *mut u64).write_unaligned(v144);
									v146 = (cx.fp as u64 + 21512);
									v150 = (((v29.wrapping_add(((v97.wrapping_add(40u32) as u64))) as u64)) as *const i64).read_unaligned();
									(((v146 as u64)) as *mut i64).write_unaligned(v150);
									v152 = ld_u64(((cx.fp as u64 + 12800)) as *const u8, iota(0), 88);
									v154 = lt64s(splat64(v123 as u64), v152);
									v155 = and_r(v2, v154);
									v156 = bic_r(v2, v154);
									v157 = bsl_w(v155, splat64(v123 as u64), v83);
									v158 = ld_u64(((cx.fp as u64 + 12800)) as *const u8, iota(0), 88);
									v159 = bsl_w(v156, v158, v157);
									{ let i = words1(iota(0)); stj_u64(v2, v159, |j| (((cx.fp as u64 + 12800)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
									v161 = ld_u64(((cx.fp as u64 + 12808)) as *const u8, iota(0), 88);
									v163 = lt64s(v161, splat64(v127 as u64));
									v164 = and_r(v2, v163);
									v165 = bic_r(v2, v163);
									v166 = bsl_w(v164, splat64(v127 as u64), v84);
									v167 = ld_u64(((cx.fp as u64 + 12808)) as *const u8, iota(0), 88);
									v168 = bsl_w(v165, v167, v166);
									{ let i = words1(iota(0)); stj_u64(v2, v168, |j| (((cx.fp as u64 + 12808)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
									v170 = ld_u64(((cx.fp as u64 + 12816)) as *const u8, iota(0), 88);
									v172 = lt64s(v170, splat64(v123 as u64));
									v173 = and_r(v2, v172);
									v174 = bic_r(v2, v172);
									v175 = bsl_w(v173, splat64(v123 as u64), v85);
									v176 = ld_u64(((cx.fp as u64 + 12816)) as *const u8, iota(0), 88);
									v177 = bsl_w(v174, v176, v175);
									{ let i = words1(iota(0)); stj_u64(v2, v177, |j| (((cx.fp as u64 + 12816)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
									v179 = fla(cx.fp as u64 + 22016, 16);
									v180 = (l64(v43)[first(&v2)] as u64);
									v182 = eq64(v43, splat64(v180 as u64));
									v183 = bic_r(v2, v182);
									v184 = any(&v183);
									if v184 {
										ibf2c3c1a4b20636b(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v43, splat64(v128 as u64));
										v187 = fla(cx.fp as u64 + 27648, 16);
										cpy(at((cx.fp as u64 + 22016), iota(0), 16), at((cx.fp as u64 + 27648), iota(0), 16), &v2, 16);
										break 'b25;
									} else {
										i5a4d1206dad91b8f(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v180, v128);
										v191 = (cx.fp as u64 + 27648);
										cpy(at((cx.fp as u64 + 22016), iota(0), 16), [(v191 as u64); 8], &v2, 16);
										break 'b25;
									}
								}
								'b28: {
									cpy(at((cx.fp as u64 + 12800).wrapping_add(40u64), iota(0), 88), at((cx.fp as u64 + 22016), iota(0), 16), &v2, 16);
									v195 = fla(cx.fp as u64 + 22528, 16);
									v196 = (l64(v54)[first(&v2)] as u64);
									v198 = eq64(v54, splat64(v196 as u64));
									v199 = bic_r(v2, v198);
									v200 = any(&v199);
									if v200 {
										i9e73e10269ec79ab(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v54, splat64(v140 as u64));
										v203 = fla(cx.fp as u64 + 27648, 16);
										cpy(at((cx.fp as u64 + 22528), iota(0), 16), at((cx.fp as u64 + 27648), iota(0), 16), &v2, 16);
										break 'b28;
									} else {
										i9acdb452637fa50b(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v196, v140);
										v207 = (cx.fp as u64 + 27648);
										cpy(at((cx.fp as u64 + 22528), iota(0), 16), [(v207 as u64); 8], &v2, 16);
										break 'b28;
									}
								}
								cpy(at((cx.fp as u64 + 12800).wrapping_add(56u64), iota(0), 88), at((cx.fp as u64 + 22528), iota(0), 16), &v2, 16);
								v214 = (((v29.wrapping_add(((v97.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
								v215 = (v214 & 65535u32);
								v216 = ld_u32(((cx.fp as u64 + 12880)) as *const u8, iota(0), 88);
								{ let i = words1(iota(0)); stj_u32(v2, add_r(v216, splat(v215 as u32)), |j| (((cx.fp as u64 + 12880)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
								v219 = (v120 as u64);
								v220 = (v127 as u64);
								v223 = (v220.wrapping_sub(((v123 as u64))).leading_zeros() as u64);
								v227 = v219.wrapping_mul(((64u32.wrapping_sub(((v223 as u32))) as u64)));
								v228 = ld_u64(((cx.fp as u64 + 12872)) as *const u8, iota(0), 88);
								{ let i = words1(iota(0)); stj_u64(v2, add64(v228, splat64(v227 as u64)), |j| (((cx.fp as u64 + 12872)).wrapping_add(i[j] as u64 * 88)) as *mut u8); }
								if v75 {
									v232 = v82.wrapping_add(1u32);
									if v75 {
										'b35: {
											v235 = v232.wrapping_mul(128u32);
											if v108 {
												v240 = v107;
												break 'b35;
											} else {
												v240 = a3;
												break 'b35;
											}
										}
										if ((v235 < v240)) {
											(v82, v83, v84, v85) = (v232, v159, v168, v177);
											continue 'l17;
										} else {
											(v102, v103, v104) = (v159, v168, v177);
											break 'b9;
										}
									} else {
										(v102, v103, v104) = (v159, v168, v177);
										break 'b9;
									}
								} else {
									(v102, v103, v104) = (v159, v168, v177);
									break 'b9;
								}
							}
						} else {
							(v102, v103, v104) = (v71, v72, v73);
							break 'b9;
						}
					} else {
						(v102, v103, v104) = (v71, v72, v73);
						break 'b9;
					}
				}
				if v75 {
					v245 = v70.wrapping_add(2048u32);
					if v75 {
						if ((v245 < a3)) {
							(v70, v71, v72, v73) = (v245, v102, v103, v104);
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
		} else {
			break 'b4;
		}
	}
	v77 = fla(cx.fp as u64 + 23040, 88);
	cpy(at((cx.fp as u64 + 23040), iota(0), 88), at((cx.fp as u64 + 12800), iota(0), 88), &v2, 88);
	return ;
}

/// `probe_bound`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i849b7ec29f82f27b(cx: Cx, k: R<1>, a0: u64) -> R<1> {
	let mut v12: R<1>;
	let mut v15: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v70: R<2>;
	let mut v74: R<2>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<2>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: u64;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v94: R<2>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v101: u64;
	let mut v102: u32;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<1>;
	let mut v115: R<2>;
	let mut v117: u64;
	let mut v121: R<1>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v129: R<2>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v223: u64;
	let mut v224: u32;
	let mut v225: bool;
	let mut v142: R<2>;
	let mut v144: R<1>;
	let mut v146: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v164: R<1>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v228: R<1>;
	let mut v230: R<1>;
	let mut v233: R<1>;
	let mut v176: bool;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v178: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: u64;
	let mut v244: u32;
	let mut v245: u64;
	let mut v246: u32;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v190: u32;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v179: R<1>;
	let mut v255: u32;
	let mut v198: R<1>;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v206: R<1>;
	let mut v260: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v210: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v212: R<2>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v268: bool;
	let mut v277: u32;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<2>;
	let mut v282: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v270: R<1>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v297: u64;
	let mut v303: R<1>;
	let mut v305: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v271: u32;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v315: R<1>;
	let mut v330: bool;
	let mut v324: R<1>;
	let mut v325: bool;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: bool;
	let mut v380: R<2>;
	let mut v382: R<2>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: R<2>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v332: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v400: bool;
	let mut v355: bool;
	let mut v406: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: bool;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: bool;
	let mut v414: u32;
	let mut v415: R<2>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v422: R<1>;
	let mut v423: u32;
	let mut v425: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v433: bool;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: u32;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v502: R<2>;
	let mut v503: R<1>;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v508: bool;
	let mut v444: u32;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: bool;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v511: R<2>;
	let mut v513: u64;
	let mut v517: R<1>;
	let mut v518: R<2>;
	let mut v520: R<2>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: bool;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v452: R<2>;
	let mut v456: R<1>;
	let mut v458: R<1>;
	let mut v460: u64;
	let mut v466: R<1>;
	let mut v468: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: bool;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v543: R<2>;
	let mut v544: u64;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: bool;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: R<2>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v570: R<1>;
	let mut v472: R<1>;
	let mut v476: u32;
	let mut v477: u32;
	let mut v479: R<1>;
	let mut v482: R<1>;
	let mut v552: R<2>;
	let mut v556: R<2>;
	let mut v571: bool;
	let mut v560: R<2>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v564: R<1>;
	let mut v585: R<1>;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v590: bool;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v485: R<1>;
	let mut v593: u32;
	let mut v594: R<2>;
	let mut v596: R<1>;
	let mut v597: R<1>;
	let mut v598: R<1>;
	let mut v599: R<1>;
	let mut v601: R<1>;
	let mut v602: u32;
	let mut v604: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v581: R<1>;
	let mut v583: R<1>;
	let mut v612: bool;
	let mut v623: u32;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v628: bool;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v631: R<2>;
	let mut v635: R<1>;
	let mut v637: R<1>;
	let mut v639: u64;
	let mut v645: R<1>;
	let mut v647: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: bool;
	let mut v651: R<1>;
	let mut v656: R<1>;
	let mut v672: u32;
	let mut v665: R<2>;
	let mut v658: R<2>;
	let mut v659: u32;
	let mut v666: R<2>;
	let mut v667: u32;
	let mut v668: R<2>;
	let mut v670: R<1>;
	let mut v688: R<1>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v663: R<2>;
	let mut v678: u32;
	let mut v681: u32;
	v12 = k;
	v15 = 0u32;
	v31 = 0u64;
	v33 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
	(v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45, v46, v47, v48, v49, v50, v51, v52) = (v12, splat(v33 as u32), splat(v15 as u32), splat64(v31 as u64), splat(0u32 as u32), splat64(v31 as u64), splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat(v15 as u32), splat(v15 as u32));
	'l1: loop {
		v53 = any(&v35);
		if v53 {
			v56 = cne_r(v36, splat(4294967295u32 as u32));
			v57 = and_r(v35, v56);
			v58 = any(&v57);
			if v58 {
				'b8: {
					v61 = fla(cx.fp as u64 + 768, 80);
					v62 = fla(cx.fp as u64 + 3328, 80);
					v64 = splat(if ((a0 == a0)) { u32::MAX } else { 0 });
					v65 = bic_r(v57, v64);
					v66 = any(&v65);
					if v66 {
						ieecb602ac9f4e84f(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v57, splat64(a0 as u64), v36);
						v70 = fla(cx.fp as u64 + 17920, 80);
						cpy(at((cx.fp as u64 + 3328), iota(0), 80), at((cx.fp as u64 + 17920), iota(0), 80), &v57, 80);
						break 'b8;
					} else {
						i0e43eaaa788dc3e8(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v57, a0, v36);
						v74 = fla(cx.fp as u64 + 17920, 80);
						cpy(at((cx.fp as u64 + 3328), iota(0), 80), at((cx.fp as u64 + 17920), iota(0), 80), &v57, 80);
						break 'b8;
					}
				}
				cpy(at((cx.fp as u64 + 768), iota(0), 80), at((cx.fp as u64 + 3328), iota(0), 80), &v57, 80);
				v78 = fla(cx.fp as u64 + 816, 80);
				v79 = ld_u32(((cx.fp as u64 + 816)) as *const u8, iota(0), 80);
				v80 = fla(cx.fp as u64 + 812, 80);
				v81 = ld_u32(((cx.fp as u64 + 812)) as *const u8, iota(0), 80);
				v82 = sub_r(v79, v81);
				v83 = fla(cx.fp as u64 + 820, 80);
				v84 = ld_u32(((cx.fp as u64 + 820)) as *const u8, iota(0), 80);
				v85 = bsl_r(v57, v84, v36);
				v86 = a0.wrapping_add(184u64);
				{ let f = at((cx.fp as u64 + 768), iota(0), 80); core::ptr::copy(f[first(&v57)] as *const u8, (v86 as u64) as *mut u8, 80); }
				v89 = ceq_r(v82, splat(0u32 as u32));
				v90 = and_r(v57, v89);
				v91 = bic_r(v57, v90);
				v92 = any(&v91);
				if v92 {
					'b15: {
						v94 = fla(cx.fp as u64 + 832, 80);
						v95 = cne_r(ld_u8(((cx.fp as u64 + 832)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
						v96 = v95;
						v97 = and_r(v91, v96);
						v98 = any(&v97);
						if v98 {
							'b16: {
								v101 = a0.wrapping_add(304u64);
								v102 = (((v101 as u64)) as *const u32).read_unaligned();
								if ((v102 != 0u32)) {
									v115 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 80);
									v117 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
									v121 = bsl_r(v97, splat(((((v117.wrapping_shr(0u64 as u32) as u32)) & 15u32)) as u32), v37);
									v126 = lda_u64(add64(v115, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), v121)), R([vdupq_n_u32(0); 1]))), v97);
									v127 = bsl_w(v97, v126, v38);
									(v131, v132) = (v127, v121);
									break 'b16;
								} else {
									v129 = bsl_w(v97, splat64(0u64 as u64), v38);
									(v131, v132) = (v129, v37);
									break 'b16;
								}
							}
							v134 = eq64(v131, splat64(0u64 as u64));
							v135 = and_r(v97, v134);
							v137 = bsl_r(v135, add_r(v39, v82), v39);
							v138 = orr_r(v90, v135);
							v139 = bic_r(v97, v138);
							v140 = any(&v139);
							if v140 {
								v142 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 80);
								v144 = lda_u32(add64(v142, splat64(632u64 as u64)), v139);
								v146 = v131;
								v154 = bsl_w(v139, mul64(shr64(add64(add64(v146, mul64(splat64(4u64 as u64), add64(cat_w(v144, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)), v40);
								v155 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 80);
								v156 = ibaa41308975b1605(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v139, splat64(a0 as u64), 0u32);
								v164 = bsl_r(v139, and_r((lo::<1, 2>(shr64(mul64(v156, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v144), v41);
								v170 = lda_u32(add64(v155, add64(v131, cat_w(mul_r(splat(4u32 as u32), v164), R([vdupq_n_u32(0); 1])))), v139);
								(v173, v174, v175) = (v139, v170, v137);
								'l23: loop {
									'b31: {
										v176 = any(&v173);
										if v176 {
											v182 = cne_r(v174, splat(0u32 as u32));
											v183 = and_r(v173, v182);
											v184 = any(&v183);
											if v184 {
												'b38: {
													v187 = ld_u32(((cx.fp as u64 + 812)) as *const u8, iota(0), 80);
													v189 = sub_r(add_r(v187, v174), splat(1u32 as u32));
													v190 = (((v101 as u64)) as *const u32).read_unaligned();
													v191 = i0a9d0cf23166d823(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v183, splat64(a0 as u64), v61, v189, splat(v190 as u32));
													v192 = ceq_r(v191, splat((0i64 as i32) as u32));
													v193 = v192;
													v194 = and_r(v183, v193);
													v195 = any(&v194);
													if v195 {
														v198 = ld_u32(((cx.fp as u64 + 812)) as *const u8, iota(0), 80);
														v201 = id716051d3eec0b9e(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v194, splat64(a0 as u64), v61, sub_r(add_r(v198, v174), splat(1u32 as u32)));
														v203 = bsl_r(v194, ceq_r(v201, R([vdupq_n_u32(0); 1])), v192);
														v206 = v203;
														break 'b38;
													} else {
														v206 = v192;
														break 'b38;
													}
												}
												v207 = v206;
												v208 = and_r(v183, v207);
												v210 = bsl_r(v208, add_r(v175, splat(1u32 as u32)), v175);
												if v184 {
													v212 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 80);
													v219 = lda_u32(add64(v212, add64(v154, cat_w(mul_r(splat(4u32 as u32), sub_r(v174, splat(1u32 as u32))), R([vdupq_n_u32(0); 1])))), v183);
													v220 = bsl_r(v183, v219, v174);
													(v173, v174, v175) = (v183, v220, v210);
													continue 'l23;
												} else {
													v178 = v210;
													break 'b31;
												}
											} else {
												v178 = v175;
												break 'b31;
											}
										} else {
											v178 = v175;
											break 'b31;
										}
									}
									v179 = orr_r(v138, v139);
									(v106, v107, v108, v109, v110, v111) = (v179, v178, v132, v131, v154, v164);
									break 'b15;
								}
							} else {
								(v106, v107, v108, v109, v110, v111) = (v138, v137, v132, v131, v40, v41);
								break 'b15;
							}
						} else {
							(v106, v107, v108, v109, v110, v111) = (v90, v39, v37, v38, v40, v41);
							break 'b15;
						}
					}
					v112 = bic_r(v91, v106);
					v113 = any(&v112);
					if v113 {
						'b24: {
							v223 = a0.wrapping_add(304u64);
							v224 = (((v223 as u64)) as *const u32).read_unaligned();
							v225 = (v224 != 0u32);
							if v225 {
								v228 = i6503cd7af7fbe708(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v112, splat64(a0 as u64), v36);
								v230 = bsl_r(v112, ceq_r(v228, R([vdupq_n_u32(0); 1])), splat(if v225 { u32::MAX } else { 0 }));
								v233 = v230;
								break 'b24;
							} else {
								v233 = splat(if v225 { u32::MAX } else { 0 });
								break 'b24;
							}
						}
						v234 = v233;
						v235 = and_r(v112, v234);
						v236 = orr_r(v106, v235);
						v237 = bic_r(v112, v236);
						v238 = any(&v237);
						if v238 {
							v240 = i64a908c68ed5283d(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v237, splat64(a0 as u64), v61);
							v241 = v240;
							v242 = and_r(v237, v241);
							v243 = a0.wrapping_add(332u64);
							v244 = (((base_on(&v242, (v243 as u64)) as u64)) as *const u32).read_unaligned();
							v245 = a0.wrapping_add(328u64);
							v246 = (((base_on(&v242, (v245 as u64)) as u64)) as *const u32).read_unaligned();
							v249 = bsl_r(v242, add_r(v107, splat(v244.wrapping_sub(v246) as u32)), v107);
							v250 = orr_r(v236, v242);
							v251 = bic_r(v237, v250);
							v252 = any(&v251);
							if v252 {
								v255 = (((v223 as u64)) as *const u32).read_unaligned();
								if ((v255 == 0u32)) {
									v260 = bsl_r(v251, add_r(v249, v82), v249);
									(v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45, v46, v47, v48, v49, v50, v51, v52) = (v57, v85, v108, v109, v260, v110, v111, v42, v43, v44, v45, v46, v47, v48, v49, v50, v51, v52);
									continue 'l1;
								} else {
									if v252 {
										(v265, v266, v267) = (v251, splat(0u32 as u32), v42);
										'l43: loop {
											'b48: {
												v268 = any(&v265);
												if v268 {
													'b49: {
														v277 = (((v223 as u64)) as *const u32).read_unaligned();
														v278 = clt_r(v266, splat(v277 as u32));
														v279 = v278;
														v280 = and_r(v265, v279);
														v281 = fla(cx.fp as u64 + 824, 80);
														v282 = ld_u32(((cx.fp as u64 + 824)) as *const u8, iota(0), 80);
														v284 = and_r(v278, clt_r(v266, v282));
														v285 = v284;
														v286 = and_r(v265, v285);
														v287 = any(&v286);
														if v287 {
															v290 = fla(cx.fp as u64 + 792, 80);
															v291 = ld_u64(((cx.fp as u64 + 792)) as *const u8, iota(0), 80);
															v294 = lda_u8(add64(v291, cat_w(v266, R([vdupq_n_u32(0); 1]))), v286);
															v295 = v294;
															v297 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
															v303 = bsl_r(v286, and_r((lo::<1, 2>(shrv64(splat64(v297 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v266), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32)), v267);
															v305 = bsl_r(v286, ceq_r(v295, v303), v284);
															(v308, v309) = (v305, v303);
															break 'b49;
														} else {
															(v308, v309) = (v284, v267);
															break 'b49;
														}
													}
													v310 = v308;
													v311 = and_r(v265, v310);
													v312 = any(&v311);
													if v312 {
														v315 = bsl_r(v311, add_r(v266, splat(1u32 as u32)), v266);
														(v265, v266, v267) = (v311, v315, v309);
														continue 'l43;
													} else {
														v270 = v309;
														break 'b48;
													}
												} else {
													v270 = v267;
													break 'b48;
												}
											}
											'b55: {
												v271 = (((v223 as u64)) as *const u32).read_unaligned();
												v273 = ceq_r(v266, splat(v271 as u32));
												v274 = and_r(v251, v273);
												v275 = any(&v274);
												if v275 {
													v318 = ld_u32(((cx.fp as u64 + 812)) as *const u8, iota(0), 80);
													v319 = ld_u32(((cx.fp as u64 + 816)) as *const u8, iota(0), 80);
													(v327, v328, v329) = (v274, v318, v319);
													'l54: loop {
														'b62: {
															v330 = any(&v327);
															if v330 {
																v335 = clt_r(v328, v329);
																v336 = and_r(v327, v335);
																v337 = any(&v336);
																if v337 {
																	v341 = R(core::array::from_fn(|r| vshlq_u32(add_r(v328, v329).0[r], vdupq_n_s32(-1))));
																	v342 = i0a9d0cf23166d823(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v336, splat64(a0 as u64), v61, v341, v266);
																	v344 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v342.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
																	v345 = and_r(v336, v344);
																	v346 = bic_r(v336, v344);
																	v348 = bsl_r(v345, add_r(v341, splat(1u32 as u32)), v328);
																	v349 = bsl_r(v346, v341, v329);
																	(v327, v328, v329) = (v336, v348, v349);
																	continue 'l54;
																} else {
																	break 'b62;
																}
															} else {
																break 'b62;
															}
														}
														v332 = ld_u32(((cx.fp as u64 + 816)) as *const u8, iota(0), 80);
														(v352, v353, v354) = (v274, v328, v332);
														'l64: loop {
															'b74: {
																v355 = any(&v352);
																if v355 {
																	v363 = clt_r(v353, v354);
																	v364 = and_r(v352, v363);
																	v365 = any(&v364);
																	if v365 {
																		v369 = R(core::array::from_fn(|r| vshlq_u32(add_r(v353, v354).0[r], vdupq_n_s32(-1))));
																		v370 = i0a9d0cf23166d823(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v364, splat64(a0 as u64), v61, v369, v266);
																		v372 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v370.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
																		v373 = and_r(v364, v372);
																		v374 = bic_r(v364, v372);
																		v376 = bsl_r(v373, add_r(v369, splat(1u32 as u32)), v353);
																		v377 = bsl_r(v374, v369, v354);
																		(v352, v353, v354) = (v364, v376, v377);
																		continue 'l64;
																	} else {
																		break 'b74;
																	}
																} else {
																	break 'b74;
																}
															}
															v359 = bsl_r(v274, add_r(v249, sub_r(v353, v328)), v249);
															v360 = orr_r(v250, v274);
															(v322, v323) = (v360, v359);
															break 'b55;
														}
													}
												} else {
													(v322, v323) = (v250, v249);
													break 'b55;
												}
											}
											v324 = bic_r(v251, v322);
											v325 = any(&v324);
											if v325 {
												v380 = fla(cx.fp as u64 + 9216, 80);
												cpy(at((cx.fp as u64 + 9216), iota(0), 80), at((cx.fp as u64 + 768), iota(0), 80), &v324, 80);
												v382 = fla(cx.fp as u64 + 9280, 80);
												v383 = cne_r(ld_u8(((cx.fp as u64 + 9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
												v384 = v383;
												v385 = and_r(v324, v384);
												v386 = bic_r(v324, v384);
												v387 = bsl_r(v385, splat(0u32 as u32), v43);
												v388 = ld_u64(((cx.fp as u64 + 9216)) as *const u8, iota(0), 80);
												v390 = lda_u32(add64(v388, splat64(36u64 as u64)), v386);
												v391 = bsl_r(v386, v390, v387);
												v392 = bsl_r(v324, v391, v44);
												(v395, v396, v397, v398, v399) = (v324, splat(0u32 as u32), splat(4294967295u32 as u32), v45, v46);
												'l63: loop {
													'b71: {
														v400 = any(&v395);
														if v400 {
															v406 = clt_r(v396, v392);
															v409 = and_r(v406, ceq_r(v397, splat(4294967295u32 as u32)));
															v410 = and_r(v395, v409);
															v411 = any(&v410);
															if v411 {
																v414 = (words1(v396)[first(&v410)] as u32);
																v415 = i3017ca466a537e85(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v410, v61, v414);
																v417 = lda_u32(add64(v415, splat64(4u64 as u64)), v410);
																v418 = ceq_r(v417, splat(2u32 as u32));
																v419 = v418;
																v420 = and_r(v410, v419);
																v422 = lda_u32(add64(v415, splat64(0u64 as u64)), v420);
																v423 = (((base_on(&v420, (v223 as u64)) as u64)) as *const u32).read_unaligned();
																v425 = and_r(v418, cge_r(v422, splat(v423 as u32)));
																(v428, v429, v430, v431, v432) = (v410, splat(0u32 as u32), v425, v398, v399);
																'l75: loop {
																	'b84: {
																		v433 = any(&v428);
																		if v433 {
																			v444 = (((v223 as u64)) as *const u32).read_unaligned();
																			v447 = and_r(clt_r(v429, splat(v444 as u32)), v430);
																			v448 = and_r(v428, v447);
																			v449 = any(&v448);
																			if v449 {
																				v452 = add64(v415, splat64(8u64 as u64));
																				v456 = lda_u16(add64(v452, cat_w(mul_r(splat(2u32 as u32), v429), R([vdupq_n_u32(0); 1]))), v448);
																				v458 = bsl_r(v448, v456, v431);
																				v460 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																				v466 = bsl_r(v448, and_r((lo::<1, 2>(shrv64(splat64(v460 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v429), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32)), v432);
																				v468 = bsl_r(v448, ceq_r(v458, v466), v430);
																				if v449 {
																					v472 = bsl_r(v448, add_r(v429, splat(1u32 as u32)), v429);
																					(v428, v429, v430, v431, v432) = (v448, v472, v468, v458, v466);
																					continue 'l75;
																				} else {
																					(v435, v436, v437) = (v468, v458, v466);
																					break 'b84;
																				}
																			} else {
																				(v435, v436, v437) = (v430, v431, v432);
																				break 'b84;
																			}
																		} else {
																			(v435, v436, v437) = (v430, v431, v432);
																			break 'b84;
																		}
																	}
																	'b95: {
																		v439 = ceq_r(v435, R([vdupq_n_u32(0); 1]));
																		v440 = and_r(v410, v439);
																		v441 = bic_r(v410, v440);
																		v442 = any(&v441);
																		if v442 {
																			i34124edcd8da6a17(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v441, splat64(a0 as u64), v415);
																			v476 = (((v243 as u64)) as *const u32).read_unaligned();
																			v477 = (((v245 as u64)) as *const u32).read_unaligned();
																			v479 = bsl_r(v441, splat(v476.wrapping_sub(v477) as u32), v397);
																			v482 = v479;
																			break 'b95;
																		} else {
																			v482 = v397;
																			break 'b95;
																		}
																	}
																	if v411 {
																		v485 = bsl_r(v410, add_r(v396, splat(1u32 as u32)), v396);
																		(v395, v396, v397, v398, v399) = (v410, v485, v482, v436, v437);
																		continue 'l63;
																	} else {
																		(v402, v403, v404) = (v482, v436, v437);
																		break 'b71;
																	}
																}
															} else {
																(v402, v403, v404) = (v397, v398, v399);
																break 'b71;
															}
														} else {
															(v402, v403, v404) = (v397, v398, v399);
															break 'b71;
														}
													}
													if v325 {
														'b87: {
															v488 = ceq_r(v402, splat(4294967295u32 as u32));
															v489 = v488;
															v490 = and_r(v324, v489);
															v491 = (((base_on(&v490, (v223 as u64)) as u64)) as *const u32).read_unaligned();
															v493 = and_r(v488, splat(if ((v491 == 1u32)) { u32::MAX } else { 0 }));
															v494 = v493;
															v495 = and_r(v324, v494);
															v496 = fla(cx.fp as u64 + 800, 80);
															v497 = ld_u64(((cx.fp as u64 + 800)) as *const u8, iota(0), 80);
															v499 = and_r(v493, ne64(v497, splat64(0u64 as u64)));
															v500 = v499;
															v501 = and_r(v324, v500);
															v502 = fla(cx.fp as u64 + 808, 80);
															v503 = ld_u32(((cx.fp as u64 + 808)) as *const u8, iota(0), 80);
															v506 = and_r(v499, cne_r(v503, splat(2u32 as u32)));
															v507 = and_r(v324, v506);
															v508 = any(&v507);
															if v508 {
																v511 = ld_u64(((cx.fp as u64 + 800)) as *const u8, iota(0), 80);
																v513 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																v517 = bsl_r(v507, splat(((((v513.wrapping_shr(0u64 as u32) as u32)) & 15u32)) as u32), v47);
																v518 = if561bbbf0d1e23ea(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v507, v511, v517);
																v520 = v518;
																v522 = ne64(v520, splat64(0u64 as u64));
																v523 = and_r(v507, v522);
																v524 = any(&v523);
																if v524 {
																	'b96: {
																		v541 = fla(cx.fp as u64 + 7168, 8);
																		v542 = ibaa41308975b1605(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v523, splat64(a0 as u64), 0u32);
																		v543 = fla(cx.fp as u64 + 7424, 8);
																		v544 = (l64(v520)[first(&v523)] as u64);
																		v546 = eq64(v520, splat64(v544 as u64));
																		v547 = bic_r(v523, v546);
																		v548 = any(&v547);
																		if v548 {
																			i4518576e165bc16d(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v523, v520, v542);
																			v552 = fla(cx.fp as u64 + 10752, 8);
																			cpy(at((cx.fp as u64 + 7424), iota(0), 8), at((cx.fp as u64 + 10752), iota(0), 8), &v523, 8);
																			break 'b96;
																		} else {
																			i3496d7854bd61157(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v523, v544, v542);
																			v556 = fla(cx.fp as u64 + 10752, 8);
																			cpy(at((cx.fp as u64 + 7424), iota(0), 8), at((cx.fp as u64 + 10752), iota(0), 8), &v523, 8);
																			break 'b96;
																		}
																	}
																	cpy(at((cx.fp as u64 + 7168), iota(0), 8), at((cx.fp as u64 + 7424), iota(0), 8), &v523, 8);
																	v560 = fla(cx.fp as u64 + 7172, 8);
																	v561 = ld_u32(((cx.fp as u64 + 7172)) as *const u8, iota(0), 8);
																	v562 = ld_u32(((cx.fp as u64 + 7168)) as *const u8, iota(0), 8);
																	v564 = bsl_r(v523, sub_r(v561, v562), v402);
																	(v527, v528) = (v564, v517);
																	break 'b87;
																} else {
																	(v527, v528) = (v402, v517);
																	break 'b87;
																}
															} else {
																(v527, v528) = (v402, v47);
																break 'b87;
															}
														}
														cpy(at((cx.fp as u64 + 9216), iota(0), 80), at((cx.fp as u64 + 768), iota(0), 80), &v324, 80);
														v530 = cne_r(ld_u8(((cx.fp as u64 + 9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
														v531 = v530;
														v532 = and_r(v324, v531);
														v533 = bic_r(v324, v531);
														v534 = bsl_r(v532, splat(0u32 as u32), v48);
														v535 = ld_u64(((cx.fp as u64 + 9216)) as *const u8, iota(0), 80);
														v537 = lda_u32(add64(v535, splat64(36u64 as u64)), v533);
														v538 = bsl_r(v533, v537, v534);
														v539 = bsl_r(v324, v538, v49);
														(v566, v567, v568, v569, v570) = (v324, splat(0u32 as u32), v527, v50, v51);
														'l94: loop {
															'b103: {
																v571 = any(&v566);
																if v571 {
																	v585 = clt_r(v567, v539);
																	v588 = and_r(v585, ceq_r(v568, splat(4294967295u32 as u32)));
																	v589 = and_r(v566, v588);
																	v590 = any(&v589);
																	if v590 {
																		v593 = (words1(v567)[first(&v589)] as u32);
																		v594 = i3017ca466a537e85(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v589, v61, v593);
																		v596 = lda_u32(add64(v594, splat64(4u64 as u64)), v589);
																		v597 = ceq_r(v596, splat(0u32 as u32));
																		v598 = v597;
																		v599 = and_r(v589, v598);
																		v601 = lda_u32(add64(v594, splat64(0u64 as u64)), v599);
																		v602 = (((base_on(&v599, (v223 as u64)) as u64)) as *const u32).read_unaligned();
																		v604 = and_r(v597, ceq_r(v601, splat(v602 as u32)));
																		(v607, v608, v609, v610, v611) = (v589, splat(0u32 as u32), v604, v569, v570);
																		'l104: loop {
																			'b109: {
																				v612 = any(&v607);
																				if v612 {
																					v623 = (((v223 as u64)) as *const u32).read_unaligned();
																					v626 = and_r(clt_r(v608, splat(v623 as u32)), v609);
																					v627 = and_r(v607, v626);
																					v628 = any(&v627);
																					if v628 {
																						v631 = add64(v594, splat64(8u64 as u64));
																						v635 = lda_u16(add64(v631, cat_w(mul_r(splat(2u32 as u32), v608), R([vdupq_n_u32(0); 1]))), v627);
																						v637 = bsl_r(v627, v635, v610);
																						v639 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																						v645 = bsl_r(v627, and_r((lo::<1, 2>(shrv64(splat64(v639 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v608), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32)), v611);
																						v647 = bsl_r(v627, ceq_r(v637, v645), v609);
																						if v628 {
																							v651 = bsl_r(v627, add_r(v608, splat(1u32 as u32)), v608);
																							(v607, v608, v609, v610, v611) = (v627, v651, v647, v637, v645);
																							continue 'l104;
																						} else {
																							(v614, v615, v616) = (v647, v637, v645);
																							break 'b109;
																						}
																					} else {
																						(v614, v615, v616) = (v609, v610, v611);
																						break 'b109;
																					}
																				} else {
																					(v614, v615, v616) = (v609, v610, v611);
																					break 'b109;
																				}
																			}
																			'b116: {
																				v618 = ceq_r(v614, R([vdupq_n_u32(0); 1]));
																				v619 = and_r(v589, v618);
																				v620 = bic_r(v589, v619);
																				v621 = any(&v620);
																				if v621 {
																					'b119: {
																						if v621 {
																							v672 = (((v223 as u64)) as *const u32).read_unaligned();
																							if ((0u32 < v672)) {
																								(v658, v659) = (splat64(2611923443488327891u64 as u64), 0u32);
																								'l122: loop {
																									v660 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 80);
																									v661 = ibaa41308975b1605(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v620, splat64(a0 as u64), v659);
																									v663 = ifc0f34beb769797a(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v620, v660, 0u32, v658, v661);
																									if v621 {
																										v678 = v659.wrapping_add(1u32);
																										if v621 {
																											v681 = (((v223 as u64)) as *const u32).read_unaligned();
																											if ((v678 < v681)) {
																												(v658, v659) = (v663, v678);
																												continue 'l122;
																											} else {
																												v665 = v663;
																												break 'b119;
																											}
																										} else {
																											v665 = v663;
																											break 'b119;
																										}
																									} else {
																										v665 = v663;
																										break 'b119;
																									}
																								}
																							} else {
																								v665 = splat64(2611923443488327891u64 as u64);
																								break 'b119;
																							}
																						} else {
																							v665 = splat64(2611923443488327891u64 as u64);
																							break 'b119;
																						}
																					}
																					v666 = ld_u64(((cx.fp as u64 + 768)) as *const u8, iota(0), 80);
																					v667 = (words1(v567)[first(&v620)] as u32);
																					v668 = i543f776e5a9c0bec(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v620, v666, 0u32, v667, v665);
																					v670 = bsl_r(v620, (lo::<1, 2>(v668)), v568);
																					v656 = v670;
																					break 'b116;
																				} else {
																					v656 = v568;
																					break 'b116;
																				}
																			}
																			if v590 {
																				v688 = bsl_r(v589, add_r(v567, splat(1u32 as u32)), v567);
																				(v566, v567, v568, v569, v570) = (v589, v688, v656, v615, v616);
																				continue 'l94;
																			} else {
																				(v573, v574, v575) = (v656, v615, v616);
																				break 'b103;
																			}
																		}
																	} else {
																		(v573, v574, v575) = (v568, v569, v570);
																		break 'b103;
																	}
																} else {
																	(v573, v574, v575) = (v568, v569, v570);
																	break 'b103;
																}
															}
															v577 = ceq_r(v573, splat(4294967295u32 as u32));
															v578 = and_r(v324, v577);
															v579 = bic_r(v324, v577);
															v581 = bsl_r(v579, v573, bsl_r(v578, v82, v52));
															v583 = bsl_r(v324, add_r(v323, v581), v323);
															(v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45, v46, v47, v48, v49, v50, v51, v52) = (v57, v85, v108, v109, v583, v110, v111, v270, v391, v392, v403, v404, v528, v538, v539, v574, v575, v581);
															continue 'l1;
														}
													} else {
														(v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45, v46, v47, v48, v49, v50, v51, v52) = (v57, v85, v108, v109, v323, v110, v111, v270, v391, v392, v403, v404, v47, v48, v49, v50, v51, v52);
														continue 'l1;
													}
												}
											} else {
												(v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45, v46, v47, v48, v49, v50, v51, v52) = (v57, v85, v108, v109, v323, v110, v111, v270, v43, v44, v45, v46, v47, v48, v49, v50, v51, v52);
												continue 'l1;
											}
										}
									} else {
										(v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45, v46, v47, v48, v49, v50, v51, v52) = (v57, v85, v108, v109, v249, v110, v111, v42, v43, v44, v45, v46, v47, v48, v49, v50, v51, v52);
										continue 'l1;
									}
								}
							} else {
								(v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45, v46, v47, v48, v49, v50, v51, v52) = (v57, v85, v108, v109, v249, v110, v111, v42, v43, v44, v45, v46, v47, v48, v49, v50, v51, v52);
								continue 'l1;
							}
						} else {
							(v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45, v46, v47, v48, v49, v50, v51, v52) = (v57, v85, v108, v109, v107, v110, v111, v42, v43, v44, v45, v46, v47, v48, v49, v50, v51, v52);
							continue 'l1;
						}
					} else {
						(v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45, v46, v47, v48, v49, v50, v51, v52) = (v57, v85, v108, v109, v107, v110, v111, v42, v43, v44, v45, v46, v47, v48, v49, v50, v51, v52);
						continue 'l1;
					}
				} else {
					(v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45, v46, v47, v48, v49, v50, v51, v52) = (v57, v85, v37, v38, v39, v40, v41, v42, v43, v44, v45, v46, v47, v48, v49, v50, v51, v52);
					continue 'l1;
				}
			} else {
				return v39;
			}
		} else {
			return v39;
		}
	}
}

/// `k0_pass_docs_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i84ebbbac55d3082c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v108: R<1>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v145: R<1>;
	let mut v149: R<2>;
	let mut v150: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v167: R<2>;
	let mut v168: u64;
	let mut v169: u64;
	let mut v170: u64;
	let mut v171: u64;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: u64;
	let mut v179: u32;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v185: R<1>;
	v6 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v6, v58);
		v60 = bic_r(v6, v59);
		v61 = any(&v60);
		if v61 {
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v68, 176);
					v74 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(add64(v74, splat64(0u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(4u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(8u64 as u64)), v77, splat(0u32 as u32));
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v93 = any(&v89);
					if v93 {
						v98 = lda_u32(add64(a3, splat64(8u64 as u64)), v89);
						v100 = clt_r(v90, v98);
						v101 = and_r(v89, v100);
						v102 = any(&v101);
						if v102 {
							'b17: {
								v108 = mul_r(v90, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v110 = mul64(cat_w(v108, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v111 = add64(splat64(a4 as u64), v110);
								v112 = add64(splat64(a5 as u64), v110);
								v113 = lda_u32(a3, v101);
								v118 = lda_u32(add64(v111, mul64(cat_w(add_r(splat(32u32 as u32), v113), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v101);
								v119 = cne_r(v118, splat(0u32 as u32));
								v120 = v119;
								v121 = and_r(v101, v120);
								v122 = any(&v121);
								if v122 {
									v126 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v121, v108), 4);
									v127 = cne_r(v126, splat(0u32 as u32));
									v128 = v127;
									v129 = bic_r(v121, v128);
									v131 = ld_u32(base_on(&v129, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v129, v108), 4);
									v134 = bsl_r(v121, orr_r(v127, cne_r(v131, splat(0u32 as u32))), v91);
									v136 = bsl_r(v121, ceq_r(v134, R([vdupq_n_u32(0); 1])), v119);
									(v139, v140) = (v136, v134);
									break 'b17;
								} else {
									(v139, v140) = (v119, v91);
									break 'b17;
								}
							}
							'b20: {
								v141 = v139;
								v142 = and_r(v101, v141);
								v143 = any(&v142);
								if v143 {
									v145 = lda_u32(a3, v142);
									v149 = add64(v111, mul64(cat_w(add_r(splat(160u32 as u32), v145), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v150 = lda_u32(v149, v142);
									sta_u32(v149, v142, add_r(v150, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v155 = bic_r(v101, v141);
								if v143 {
									v158 = lda_u32(add64(a3, splat64(12u64 as u64)), v142);
									v162 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v90, v158), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v164 = lda_u32(add64(a3, splat64(16u64 as u64)), v142);
									v167 = add64(splat64(a2 as u64), cat_w(mul_r(v90, v164), R([vdupq_n_u32(0); 1])));
									v168 = (l64(v162)[first(&v142)] as u64);
									v169 = (l64(v167)[first(&v142)] as u64);
									v170 = (l64(v111)[first(&v142)] as u64);
									v171 = (l64(v112)[first(&v142)] as u64);
									v172 = ibcb073ce1a2dcddd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, splat64(v51 as u64), v168, v169, a3, v170, v171);
									v173 = bsl_r(v142, v172, v92);
									v176 = v173;
									break 'b23;
								} else {
									v176 = v92;
									break 'b23;
								}
							}
							v177 = bsl_r(v155, splat(0u32 as u32), v176);
							v178 = (l64(v111)[first(&v101)] as u64);
							v179 = (words1(v177)[first(&v101)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v101, v178, a3, v179);
							v181 = bic_r(v101, v59);
							v182 = any(&v181);
							if v182 {
								v185 = bsl_r(v181, add_r(v90, splat(1u32 as u32)), v90);
								(v89, v90, v91, v92) = (v181, v185, v140, v177);
								continue 'l9;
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
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i9ce6331eb78b5207(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `wv_value`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i851f4fa028a08779(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: u64, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v34: R<2>;
	let mut v36: R<1>;
	let mut v38: u32;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	'b5: {
		v1 = k;
		v15 = and_r(a5, splat(255u32 as u32));
		v17 = and_r(R(core::array::from_fn(|r| vshlq_u32(a5.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
		v19 = and_r(R(core::array::from_fn(|r| vshlq_u32(a5.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
		v21 = ceq_r(v17, splat(255u32 as u32));
		v22 = and_r(v1, v21);
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			'b6: {
				v26 = ceq_r(v17, splat(6u32 as u32));
				v29 = orr_r(v26, ceq_r(v15, splat(255u32 as u32)));
				v30 = bic_r(v23, v29);
				v31 = any(&v30);
				if v31 {
					v36 = add_r(splat(4u32 as u32), v15);
					v38 = (((a3.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v42 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v38 as u32), a4), v36)));
					v45 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v30, v42), 1);
					v46 = bsl_r(v30, v45, splat(0u32 as u32));
					v49 = v46;
					break 'b6;
				} else {
					v49 = splat(0u32 as u32);
					break 'b6;
				}
			}
			v50 = i74e4ca9caba8dae4(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v23, a0, a1, a2, v17, v49, v19);
			v51 = bsl_w(v23, v50, a2);
			v34 = v51;
			break 'b5;
		} else {
			v34 = a2;
			break 'b5;
		}
	}
	return v34;
}

/// `clif_f16_end_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8521471d8f9d5012(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	let mut v24: R<1>;
	'b3: {
		v0 = k;
		v5 = (l64(a0)[first(&v0)] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = (l64(a1)[first(&v0)] as u64);
		v11 = eq64(a1, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = orr_r(v8, v12);
		v14 = (l64(a2)[first(&v0)] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v21 = ib5a60f2c3e7a8eb6(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v22 = i52fb688ab0f84e24(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3, v21);
			v26 = v22;
			break 'b3;
		} else {
			v24 = i2c73a6d621189c38(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v5, v9, v14, a3);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `wv_terms_from`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85cff4f838442132(cx: Cx, k: R<1>, a0: u64, a1: u64) -> u32 {
	let mut v5: R<1>;
	let mut v15: u32;
	let mut v16: bool;
	let mut v18: u32;
	let mut v19: bool;
	let mut v21: u32;
	let mut v24: u32;
	let mut v34: u32;
	let mut v37: u32;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: bool;
	let mut v48: bool;
	let mut v50: u32;
	let mut v27: u32;
	let mut v28: bool;
	let mut v60: bool;
	let mut v63: u32;
	let mut v66: u32;
	v5 = k;
	v15 = (((a1.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
	v16 = (v15 == 1u32);
	(v18, v19) = (0u32, true);
	'l1: loop {
		'b4: {
			v21 = 384u32.wrapping_add(8u32.wrapping_mul(v18));
			v24 = (((a1.wrapping_add(((v21 as u64))) as u64)) as *const u32).read_unaligned();
			if v16 {
				v34 = (((a1.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v18)) as u64))) as u64)) as *const u32).read_unaligned();
				v37 = v34;
				break 'b4;
			} else {
				v37 = 0u32;
				break 'b4;
			}
		}
		'b7: {
			v38 = v24.wrapping_add(v37);
			v42 = (((a1.wrapping_add(((v21.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 < v42)) {
				v47 = false;
				break 'b7;
			} else {
				v47 = v19;
				break 'b7;
			}
		}
		'b12: {
			v48 = any(&v5);
			if v48 {
				v50 = v18.wrapping_add(1u32);
				if v48 {
					if ((v50 < 8u32)) {
						(v18, v19) = (v50, v47);
						continue 'l1;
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
		'b17: {
			v27 = (((a1.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
			v28 = (v27 == 1u32);
			if v28 {
				v60 = v28;
				break 'b17;
			} else {
				v60 = v47;
				break 'b17;
			}
		}
		'b20: {
			if v60 {
				v63 = (((a0.wrapping_add(536u64) as u64)) as *const u32).read_unaligned();
				v66 = v63;
				break 'b20;
			} else {
				v66 = 0u32;
				break 'b20;
			}
		}
		return v66;
	}
}

/// `names_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85d00446eb1fe8be(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v39: R<2>;
	let mut v47: R<1>;
	'b5: {
		v0 = k;
		v8 = ia53a539db4d0c20a(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v0, a0, a1);
		v9 = and_r(v8, splat(65535u32 as u32));
		v10 = fla(cx.fp as u64 + 768, 56);
		v11 = fla(cx.fp as u64 + 2560, 24);
		i18ee190b023909d2(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, a0, a1);
		v13 = fla(cx.fp as u64 + 7168, 24);
		cpy(at((cx.fp as u64 + 2560), iota(0), 24), at((cx.fp as u64 + 7168), iota(0), 24), &v0, 24);
		cpy(at((cx.fp as u64 + 768), iota(0), 56), at((cx.fp as u64 + 2560), iota(0), 24), &v0, 24);
		v16 = fla(cx.fp as u64 + 817, 56);
		v17 = ceq_r(v9, splat(41u32 as u32));
		{ let i = words1(iota(0)); stj_u8(v0, and_r(orr_r(v17, ceq_r(v9, splat(42u32 as u32))), splat(1)), |j| (((cx.fp as u64 + 817)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
		v21 = fla(cx.fp as u64 + 816, 56);
		v22 = cne_r(ld_u8(((cx.fp as u64 + 817)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
		v23 = v22;
		v24 = bic_r(v0, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v27 = cge_r(v9, splat(51u32 as u32));
				v28 = v27;
				v29 = and_r(v24, v28);
				v30 = any(&v29);
				if v30 {
					v42 = ie1d56940850b9238(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v29, a0, a1);
					v43 = bsl_r(v29, v42, v27);
					v46 = v43;
					break 'b6;
				} else {
					v46 = v27;
					break 'b6;
				}
			}
			v47 = bsl_r(v24, v46, v22);
			v33 = v47;
			break 'b5;
		} else {
			v33 = v22;
			break 'b5;
		}
	}
	{ let i = words1(iota(0)); stj_u8(v0, and_r(v33, splat(1)), |j| (((cx.fp as u64 + 816)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
	v35 = fla(cx.fp as u64 + 818, 56);
	v37 = if3a815ffd60d91b6(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v0, splat64(a0 as u64), a1, add64(v10, splat64(24u64 as u64)));
	{ let i = words1(iota(0)); stj_u8(v0, and_r(v37, splat(1)), |j| (((cx.fp as u64 + 818)).wrapping_add(i[j] as u64 * 56)) as *mut u8); }
	v39 = fla(cx.fp as u64 + 3584, 56);
	cpy(at((cx.fp as u64 + 3584), iota(0), 56), at((cx.fp as u64 + 768), iota(0), 56), &v0, 56);
	return ;
}

/// `phase_bloom_clear`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85d03706cef1c4e3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) {
	let mut v1: R<1>;
	let mut v14: u64;
	let mut v16: u32;
	let mut v19: u32;
	let mut v22: u32;
	let mut v26: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v27: R<1>;
	'b4: {
		v1 = k;
		v14 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v16 = (((a2.wrapping_add(220u64) as u64)) as *const u32).read_unaligned();
		v19 = v16.wrapping_mul(10u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
		if ((1u32 < v19)) {
			v22 = 1u32;
			'l3: loop {
				v23 = v22.wrapping_mul(2u32);
				v24 = any(&v1);
				if v24 {
					if ((v23 < v19)) {
						v22 = v23;
						continue 'l3;
					} else {
						v26 = v23;
						break 'b4;
					}
				} else {
					v26 = v23;
					break 'b4;
				}
			}
		} else {
			v26 = 1u32;
			break 'b4;
		}
	}
	v27 = i6bcd4d77bd1782dc(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v1, a1, v14, v26, a3);
	{ let i = words1(v27); stj_u64(v1, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `wave_head_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85d76110e45d13fd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v61: u64;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v67: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v82: u32;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v90: R<2>;
	let mut v92: R<1>;
	let mut v96: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v128: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v141: R<2>;
	let mut v142: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v153: R<2>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v161: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v164: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v217: R<2>;
	let mut v218: R<1>;
	let mut v219: R<2>;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v227: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v196: R<1>;
	let mut v197: R<2>;
	let mut v198: R<1>;
	let mut v201: R<2>;
	let mut v202: R<1>;
	let mut v203: R<2>;
	let mut v207: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v176: R<1>;
	let mut v177: R<2>;
	let mut v178: R<1>;
	let mut v179: R<2>;
	let mut v180: u64;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v184: R<2>;
	let mut v185: u64;
	let mut v186: u64;
	let mut v240: bool;
	let mut v230: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v214: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v283: R<2>;
	let mut v284: R<1>;
	let mut v285: R<2>;
	let mut v287: R<1>;
	let mut v289: R<1>;
	let mut v293: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v262: R<1>;
	let mut v263: R<2>;
	let mut v264: R<1>;
	let mut v267: R<2>;
	let mut v268: R<1>;
	let mut v269: R<2>;
	let mut v273: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v242: R<1>;
	let mut v243: R<2>;
	let mut v244: R<1>;
	let mut v245: R<2>;
	let mut v246: u64;
	let mut v247: R<1>;
	let mut v248: R<2>;
	let mut v250: R<2>;
	let mut v251: u64;
	let mut v252: u64;
	let mut v306: bool;
	let mut v296: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: bool;
	let mut v280: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v349: R<2>;
	let mut v350: R<1>;
	let mut v351: R<2>;
	let mut v353: R<1>;
	let mut v355: R<1>;
	let mut v359: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v328: R<1>;
	let mut v329: R<2>;
	let mut v330: R<1>;
	let mut v333: R<2>;
	let mut v334: R<1>;
	let mut v335: R<2>;
	let mut v339: R<1>;
	let mut v341: R<1>;
	let mut v342: bool;
	let mut v308: R<1>;
	let mut v309: R<2>;
	let mut v310: R<1>;
	let mut v311: R<2>;
	let mut v312: u64;
	let mut v313: R<1>;
	let mut v314: R<2>;
	let mut v316: R<2>;
	let mut v317: u64;
	let mut v318: u64;
	let mut v372: bool;
	let mut v362: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: bool;
	let mut v346: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: bool;
	let mut v415: R<2>;
	let mut v416: R<1>;
	let mut v417: R<2>;
	let mut v419: R<1>;
	let mut v421: R<1>;
	let mut v425: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v394: R<1>;
	let mut v395: R<2>;
	let mut v396: R<1>;
	let mut v399: R<2>;
	let mut v400: R<1>;
	let mut v401: R<2>;
	let mut v405: R<1>;
	let mut v407: R<1>;
	let mut v408: bool;
	let mut v374: R<1>;
	let mut v375: R<2>;
	let mut v376: R<1>;
	let mut v377: R<2>;
	let mut v378: u64;
	let mut v379: R<1>;
	let mut v380: R<2>;
	let mut v382: R<2>;
	let mut v383: u64;
	let mut v384: u64;
	let mut v438: bool;
	let mut v428: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: bool;
	let mut v412: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: bool;
	let mut v481: R<2>;
	let mut v482: R<1>;
	let mut v483: R<2>;
	let mut v485: R<1>;
	let mut v487: R<1>;
	let mut v491: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v460: R<1>;
	let mut v461: R<2>;
	let mut v462: R<1>;
	let mut v465: R<2>;
	let mut v466: R<1>;
	let mut v467: R<2>;
	let mut v471: R<1>;
	let mut v473: R<1>;
	let mut v474: bool;
	let mut v440: R<1>;
	let mut v441: R<2>;
	let mut v442: R<1>;
	let mut v443: R<2>;
	let mut v444: u64;
	let mut v445: R<1>;
	let mut v446: R<2>;
	let mut v448: R<2>;
	let mut v449: u64;
	let mut v450: u64;
	let mut v504: bool;
	let mut v494: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: bool;
	let mut v478: R<1>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: bool;
	let mut v547: R<2>;
	let mut v548: R<1>;
	let mut v549: R<2>;
	let mut v551: R<1>;
	let mut v553: R<1>;
	let mut v557: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v526: R<1>;
	let mut v527: R<2>;
	let mut v528: R<1>;
	let mut v531: R<2>;
	let mut v532: R<1>;
	let mut v533: R<2>;
	let mut v537: R<1>;
	let mut v539: R<1>;
	let mut v540: bool;
	let mut v506: R<1>;
	let mut v507: R<2>;
	let mut v508: R<1>;
	let mut v509: R<2>;
	let mut v510: u64;
	let mut v511: R<1>;
	let mut v512: R<2>;
	let mut v514: R<2>;
	let mut v515: u64;
	let mut v516: u64;
	let mut v570: bool;
	let mut v560: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v566: bool;
	let mut v544: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v588: bool;
	let mut v613: R<2>;
	let mut v614: R<1>;
	let mut v615: R<2>;
	let mut v617: R<1>;
	let mut v619: R<1>;
	let mut v623: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v592: R<1>;
	let mut v593: R<2>;
	let mut v594: R<1>;
	let mut v597: R<2>;
	let mut v598: R<1>;
	let mut v599: R<2>;
	let mut v603: R<1>;
	let mut v605: R<1>;
	let mut v606: bool;
	let mut v572: R<1>;
	let mut v573: R<2>;
	let mut v574: R<1>;
	let mut v575: R<2>;
	let mut v576: u64;
	let mut v577: R<1>;
	let mut v578: R<2>;
	let mut v580: R<2>;
	let mut v581: u64;
	let mut v582: u64;
	let mut v628: bool;
	let mut v610: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v646: bool;
	let mut v650: R<1>;
	let mut v651: R<2>;
	let mut v652: R<1>;
	let mut v655: R<2>;
	let mut v656: R<1>;
	let mut v657: R<2>;
	let mut v661: R<1>;
	let mut v663: R<1>;
	let mut v664: bool;
	let mut v630: R<1>;
	let mut v631: R<2>;
	let mut v632: R<1>;
	let mut v633: R<2>;
	let mut v634: u64;
	let mut v635: R<1>;
	let mut v636: R<2>;
	let mut v638: R<2>;
	let mut v639: u64;
	let mut v640: u64;
	let mut v668: R<1>;
	v13 = k;
	v61 = (l64(a3)[first(&v13)] as u64);
	v63 = eq64(a3, splat64(v61 as u64));
	v64 = bic_r(v13, v63);
	v65 = any(&v64);
	if v65 {
		v67 = (cx.fp as u64 + 7936);
		v68 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v70 = (cx.fp as u64 + 37888);
		{ let f = [(v70 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v68 as u64) as *mut u8, 176); }
		{ let f = [(v68 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v67 as u64) as *mut u8, 176); }
		v73 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v13, a5, a3, a27);
		v75 = ceq_r(v73, splat(4294967295u32 as u32));
		v76 = and_r(v13, v75);
		v77 = bic_r(v13, v76);
		v78 = any(&v77);
		if v78 {
			'b7: {
				v82 = (words1(v73)[first(&v77)] as u32);
				v83 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v77, a5, a3, v82);
				v85 = lda_u32(add64(a3, splat64(12u64 as u64)), v77);
				v90 = bsl_w(v77, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v73, v85), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v92 = lda_u32(add64(a3, splat64(16u64 as u64)), v77);
				v96 = bsl_w(v77, add64(splat64(a2 as u64), cat_w(mul_r(v73, v92), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v102 = mul64(cat_w(mul_r(v73, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v104 = bsl_w(v77, add64(splat64(a4 as u64), v102), splat64(a4 as u64));
				v106 = bsl_w(v77, add64(splat64(a5 as u64), v102), splat64(a5 as u64));
				v109 = add_r(mul_r(sub_r(splat(a27 as u32), v83), splat(8u32 as u32)), a28);
				v110 = lda_u32(a3, v77);
				v115 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(0u32 as u32), v110), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v77);
				v116 = cge_r(v109, v115);
				v117 = v116;
				v118 = bic_r(v77, v117);
				v119 = any(&v118);
				if v119 {
					v123 = lda_u32(add64(v106, splat64(360u64 as u64)), v118);
					v124 = cne_r(v123, splat(0u32 as u32));
					v125 = v124;
					v126 = bic_r(v118, v125);
					v128 = lda_u32(add64(v106, splat64(364u64 as u64)), v126);
					v131 = bsl_r(v118, orr_r(v124, cne_r(v128, splat(0u32 as u32))), v116);
					v134 = v131;
					break 'b7;
				} else {
					v134 = v116;
					break 'b7;
				}
			}
			v135 = v134;
			v136 = and_r(v77, v135);
			v137 = orr_r(v76, v136);
			v138 = bic_r(v77, v137);
			v139 = any(&v138);
			if v139 {
				'b13: {
					v141 = add64(v96, splat64(16u64 as u64));
					v142 = lda_u32(v141, v138);
					v146 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v142.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v147 = and_r(v138, v146);
					v148 = any(&v147);
					if v148 {
						v151 = add64(v90, splat64(52u64 as u64));
						v152 = lda_u32(v151, v147);
						v153 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v147, v67, v152);
						v155 = lda_u32(add64(v153, splat64(324u64 as u64)), v147);
						v157 = lda_u32(add64(v96, splat64(12u64 as u64)), v147);
						v161 = add_r(v155, mul_r(splat(128u32 as u32), add_r(mul_r(v157, splat(8u32 as u32)), splat(0u32 as u32))));
						(v172, v173) = (v147, splat(0u32 as u32));
						'l12: loop {
							'b20: {
								v174 = any(&v172);
								if v174 {
									v190 = clt_r(v173, splat(32u32 as u32));
									v191 = and_r(v172, v190);
									v192 = any(&v191);
									if v192 {
										v196 = lda_u32(add64(v90, splat64(20u64 as u64)), v191);
										v197 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v191, v67, v196);
										v198 = mul_r(splat(4u32 as u32), v173);
										v201 = add64(v197, cat_w(add_r(splat(344u32 as u32), v198), R([vdupq_n_u32(0); 1])));
										v202 = lda_u32(v151, v191);
										v203 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v191, v67, v202);
										v207 = lda_u32(add64(v203, cat_w(add_r(v161, v198), R([vdupq_n_u32(0); 1]))), v191);
										sta_u32(v201, v191, v207);
										v209 = bic_r(v191, v137);
										v210 = any(&v209);
										if v210 {
											v214 = bsl_r(v209, add_r(v173, splat(1u32 as u32)), v173);
											(v172, v173) = (v209, v214);
											continue 'l12;
										} else {
											break 'b20;
										}
									} else {
										break 'b20;
									}
								} else {
									break 'b20;
								}
							}
							v176 = bic_r(v147, v137);
							v177 = add64(v90, splat64(20u64 as u64));
							v178 = lda_u32(v177, v176);
							v179 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v176, v67, v178);
							v180 = (((base_on(&v176, (v67 as u64)) as u64)) as *const u64).read_unaligned();
							v181 = lda_u32(v177, v176);
							v182 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v176, v180, v181);
							v184 = lda_u64(add64(v182, splat64(24u64 as u64)), v176);
							v185 = (l64(v179)[first(&v176)] as u64);
							v186 = (l64(v184)[first(&v176)] as u64);
							id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v176, v185, v186);
							break 'b13;
						}
					} else {
						break 'b13;
					}
				}
				'b22: {
					v164 = lda_u32(v141, v138);
					v168 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v164.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v169 = and_r(v138, v168);
					v170 = any(&v169);
					if v170 {
						v217 = add64(v90, splat64(52u64 as u64));
						v218 = lda_u32(v217, v169);
						v219 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v169, v67, v218);
						v221 = lda_u32(add64(v219, splat64(324u64 as u64)), v169);
						v223 = lda_u32(add64(v96, splat64(12u64 as u64)), v169);
						v227 = add_r(v221, mul_r(splat(128u32 as u32), add_r(mul_r(v223, splat(8u32 as u32)), splat(1u32 as u32))));
						(v238, v239) = (v169, splat(0u32 as u32));
						'l21: loop {
							'b31: {
								v240 = any(&v238);
								if v240 {
									v256 = clt_r(v239, splat(32u32 as u32));
									v257 = and_r(v238, v256);
									v258 = any(&v257);
									if v258 {
										v262 = lda_u32(add64(v90, splat64(24u64 as u64)), v257);
										v263 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v257, v67, v262);
										v264 = mul_r(splat(4u32 as u32), v239);
										v267 = add64(v263, cat_w(add_r(splat(344u32 as u32), v264), R([vdupq_n_u32(0); 1])));
										v268 = lda_u32(v217, v257);
										v269 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v257, v67, v268);
										v273 = lda_u32(add64(v269, cat_w(add_r(v227, v264), R([vdupq_n_u32(0); 1]))), v257);
										sta_u32(v267, v257, v273);
										v275 = bic_r(v257, v137);
										v276 = any(&v275);
										if v276 {
											v280 = bsl_r(v275, add_r(v239, splat(1u32 as u32)), v239);
											(v238, v239) = (v275, v280);
											continue 'l21;
										} else {
											break 'b31;
										}
									} else {
										break 'b31;
									}
								} else {
									break 'b31;
								}
							}
							v242 = bic_r(v169, v137);
							v243 = add64(v90, splat64(24u64 as u64));
							v244 = lda_u32(v243, v242);
							v245 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v242, v67, v244);
							v246 = (((base_on(&v242, (v67 as u64)) as u64)) as *const u64).read_unaligned();
							v247 = lda_u32(v243, v242);
							v248 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v242, v246, v247);
							v250 = lda_u64(add64(v248, splat64(24u64 as u64)), v242);
							v251 = (l64(v245)[first(&v242)] as u64);
							v252 = (l64(v250)[first(&v242)] as u64);
							id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v242, v251, v252);
							break 'b22;
						}
					} else {
						break 'b22;
					}
				}
				'b33: {
					v230 = lda_u32(v141, v138);
					v234 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v230.0[r], vdupq_n_s32(-(((2u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v235 = and_r(v138, v234);
					v236 = any(&v235);
					if v236 {
						v283 = add64(v90, splat64(52u64 as u64));
						v284 = lda_u32(v283, v235);
						v285 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v235, v67, v284);
						v287 = lda_u32(add64(v285, splat64(324u64 as u64)), v235);
						v289 = lda_u32(add64(v96, splat64(12u64 as u64)), v235);
						v293 = add_r(v287, mul_r(splat(128u32 as u32), add_r(mul_r(v289, splat(8u32 as u32)), splat(2u32 as u32))));
						(v304, v305) = (v235, splat(0u32 as u32));
						'l32: loop {
							'b42: {
								v306 = any(&v304);
								if v306 {
									v322 = clt_r(v305, splat(32u32 as u32));
									v323 = and_r(v304, v322);
									v324 = any(&v323);
									if v324 {
										v328 = lda_u32(add64(v90, splat64(28u64 as u64)), v323);
										v329 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v323, v67, v328);
										v330 = mul_r(splat(4u32 as u32), v305);
										v333 = add64(v329, cat_w(add_r(splat(344u32 as u32), v330), R([vdupq_n_u32(0); 1])));
										v334 = lda_u32(v283, v323);
										v335 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v323, v67, v334);
										v339 = lda_u32(add64(v335, cat_w(add_r(v293, v330), R([vdupq_n_u32(0); 1]))), v323);
										sta_u32(v333, v323, v339);
										v341 = bic_r(v323, v137);
										v342 = any(&v341);
										if v342 {
											v346 = bsl_r(v341, add_r(v305, splat(1u32 as u32)), v305);
											(v304, v305) = (v341, v346);
											continue 'l32;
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
							v308 = bic_r(v235, v137);
							v309 = add64(v90, splat64(28u64 as u64));
							v310 = lda_u32(v309, v308);
							v311 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v308, v67, v310);
							v312 = (((base_on(&v308, (v67 as u64)) as u64)) as *const u64).read_unaligned();
							v313 = lda_u32(v309, v308);
							v314 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v308, v312, v313);
							v316 = lda_u64(add64(v314, splat64(24u64 as u64)), v308);
							v317 = (l64(v311)[first(&v308)] as u64);
							v318 = (l64(v316)[first(&v308)] as u64);
							id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v308, v317, v318);
							break 'b33;
						}
					} else {
						break 'b33;
					}
				}
				'b44: {
					v296 = lda_u32(v141, v138);
					v300 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v296.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v301 = and_r(v138, v300);
					v302 = any(&v301);
					if v302 {
						v349 = add64(v90, splat64(52u64 as u64));
						v350 = lda_u32(v349, v301);
						v351 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v301, v67, v350);
						v353 = lda_u32(add64(v351, splat64(324u64 as u64)), v301);
						v355 = lda_u32(add64(v96, splat64(12u64 as u64)), v301);
						v359 = add_r(v353, mul_r(splat(128u32 as u32), add_r(mul_r(v355, splat(8u32 as u32)), splat(3u32 as u32))));
						(v370, v371) = (v301, splat(0u32 as u32));
						'l43: loop {
							'b53: {
								v372 = any(&v370);
								if v372 {
									v388 = clt_r(v371, splat(32u32 as u32));
									v389 = and_r(v370, v388);
									v390 = any(&v389);
									if v390 {
										v394 = lda_u32(add64(v90, splat64(32u64 as u64)), v389);
										v395 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v389, v67, v394);
										v396 = mul_r(splat(4u32 as u32), v371);
										v399 = add64(v395, cat_w(add_r(splat(344u32 as u32), v396), R([vdupq_n_u32(0); 1])));
										v400 = lda_u32(v349, v389);
										v401 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v389, v67, v400);
										v405 = lda_u32(add64(v401, cat_w(add_r(v359, v396), R([vdupq_n_u32(0); 1]))), v389);
										sta_u32(v399, v389, v405);
										v407 = bic_r(v389, v137);
										v408 = any(&v407);
										if v408 {
											v412 = bsl_r(v407, add_r(v371, splat(1u32 as u32)), v371);
											(v370, v371) = (v407, v412);
											continue 'l43;
										} else {
											break 'b53;
										}
									} else {
										break 'b53;
									}
								} else {
									break 'b53;
								}
							}
							v374 = bic_r(v301, v137);
							v375 = add64(v90, splat64(32u64 as u64));
							v376 = lda_u32(v375, v374);
							v377 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v374, v67, v376);
							v378 = (((base_on(&v374, (v67 as u64)) as u64)) as *const u64).read_unaligned();
							v379 = lda_u32(v375, v374);
							v380 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v374, v378, v379);
							v382 = lda_u64(add64(v380, splat64(24u64 as u64)), v374);
							v383 = (l64(v377)[first(&v374)] as u64);
							v384 = (l64(v382)[first(&v374)] as u64);
							id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v374, v383, v384);
							break 'b44;
						}
					} else {
						break 'b44;
					}
				}
				'b55: {
					v362 = lda_u32(v141, v138);
					v366 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v362.0[r], vdupq_n_s32(-(((4u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v367 = and_r(v138, v366);
					v368 = any(&v367);
					if v368 {
						v415 = add64(v90, splat64(52u64 as u64));
						v416 = lda_u32(v415, v367);
						v417 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v367, v67, v416);
						v419 = lda_u32(add64(v417, splat64(324u64 as u64)), v367);
						v421 = lda_u32(add64(v96, splat64(12u64 as u64)), v367);
						v425 = add_r(v419, mul_r(splat(128u32 as u32), add_r(mul_r(v421, splat(8u32 as u32)), splat(4u32 as u32))));
						(v436, v437) = (v367, splat(0u32 as u32));
						'l54: loop {
							'b64: {
								v438 = any(&v436);
								if v438 {
									v454 = clt_r(v437, splat(32u32 as u32));
									v455 = and_r(v436, v454);
									v456 = any(&v455);
									if v456 {
										v460 = lda_u32(add64(v90, splat64(36u64 as u64)), v455);
										v461 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v455, v67, v460);
										v462 = mul_r(splat(4u32 as u32), v437);
										v465 = add64(v461, cat_w(add_r(splat(344u32 as u32), v462), R([vdupq_n_u32(0); 1])));
										v466 = lda_u32(v415, v455);
										v467 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v455, v67, v466);
										v471 = lda_u32(add64(v467, cat_w(add_r(v425, v462), R([vdupq_n_u32(0); 1]))), v455);
										sta_u32(v465, v455, v471);
										v473 = bic_r(v455, v137);
										v474 = any(&v473);
										if v474 {
											v478 = bsl_r(v473, add_r(v437, splat(1u32 as u32)), v437);
											(v436, v437) = (v473, v478);
											continue 'l54;
										} else {
											break 'b64;
										}
									} else {
										break 'b64;
									}
								} else {
									break 'b64;
								}
							}
							v440 = bic_r(v367, v137);
							v441 = add64(v90, splat64(36u64 as u64));
							v442 = lda_u32(v441, v440);
							v443 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v440, v67, v442);
							v444 = (((base_on(&v440, (v67 as u64)) as u64)) as *const u64).read_unaligned();
							v445 = lda_u32(v441, v440);
							v446 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v440, v444, v445);
							v448 = lda_u64(add64(v446, splat64(24u64 as u64)), v440);
							v449 = (l64(v443)[first(&v440)] as u64);
							v450 = (l64(v448)[first(&v440)] as u64);
							id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v440, v449, v450);
							break 'b55;
						}
					} else {
						break 'b55;
					}
				}
				'b66: {
					v428 = lda_u32(v141, v138);
					v432 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v428.0[r], vdupq_n_s32(-(((5u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v433 = and_r(v138, v432);
					v434 = any(&v433);
					if v434 {
						v481 = add64(v90, splat64(52u64 as u64));
						v482 = lda_u32(v481, v433);
						v483 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v433, v67, v482);
						v485 = lda_u32(add64(v483, splat64(324u64 as u64)), v433);
						v487 = lda_u32(add64(v96, splat64(12u64 as u64)), v433);
						v491 = add_r(v485, mul_r(splat(128u32 as u32), add_r(mul_r(v487, splat(8u32 as u32)), splat(5u32 as u32))));
						(v502, v503) = (v433, splat(0u32 as u32));
						'l65: loop {
							'b75: {
								v504 = any(&v502);
								if v504 {
									v520 = clt_r(v503, splat(32u32 as u32));
									v521 = and_r(v502, v520);
									v522 = any(&v521);
									if v522 {
										v526 = lda_u32(add64(v90, splat64(40u64 as u64)), v521);
										v527 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v521, v67, v526);
										v528 = mul_r(splat(4u32 as u32), v503);
										v531 = add64(v527, cat_w(add_r(splat(344u32 as u32), v528), R([vdupq_n_u32(0); 1])));
										v532 = lda_u32(v481, v521);
										v533 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v521, v67, v532);
										v537 = lda_u32(add64(v533, cat_w(add_r(v491, v528), R([vdupq_n_u32(0); 1]))), v521);
										sta_u32(v531, v521, v537);
										v539 = bic_r(v521, v137);
										v540 = any(&v539);
										if v540 {
											v544 = bsl_r(v539, add_r(v503, splat(1u32 as u32)), v503);
											(v502, v503) = (v539, v544);
											continue 'l65;
										} else {
											break 'b75;
										}
									} else {
										break 'b75;
									}
								} else {
									break 'b75;
								}
							}
							v506 = bic_r(v433, v137);
							v507 = add64(v90, splat64(40u64 as u64));
							v508 = lda_u32(v507, v506);
							v509 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v506, v67, v508);
							v510 = (((base_on(&v506, (v67 as u64)) as u64)) as *const u64).read_unaligned();
							v511 = lda_u32(v507, v506);
							v512 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v506, v510, v511);
							v514 = lda_u64(add64(v512, splat64(24u64 as u64)), v506);
							v515 = (l64(v509)[first(&v506)] as u64);
							v516 = (l64(v514)[first(&v506)] as u64);
							id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v506, v515, v516);
							break 'b66;
						}
					} else {
						break 'b66;
					}
				}
				'b77: {
					v494 = lda_u32(v141, v138);
					v498 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v494.0[r], vdupq_n_s32(-(((6u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
					v499 = and_r(v138, v498);
					v500 = any(&v499);
					if v500 {
						v547 = add64(v90, splat64(52u64 as u64));
						v548 = lda_u32(v547, v499);
						v549 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v499, v67, v548);
						v551 = lda_u32(add64(v549, splat64(324u64 as u64)), v499);
						v553 = lda_u32(add64(v96, splat64(12u64 as u64)), v499);
						v557 = add_r(v551, mul_r(splat(128u32 as u32), add_r(mul_r(v553, splat(8u32 as u32)), splat(6u32 as u32))));
						(v568, v569) = (v499, splat(0u32 as u32));
						'l76: loop {
							'b86: {
								v570 = any(&v568);
								if v570 {
									v586 = clt_r(v569, splat(32u32 as u32));
									v587 = and_r(v568, v586);
									v588 = any(&v587);
									if v588 {
										v592 = lda_u32(add64(v90, splat64(44u64 as u64)), v587);
										v593 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v587, v67, v592);
										v594 = mul_r(splat(4u32 as u32), v569);
										v597 = add64(v593, cat_w(add_r(splat(344u32 as u32), v594), R([vdupq_n_u32(0); 1])));
										v598 = lda_u32(v547, v587);
										v599 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v587, v67, v598);
										v603 = lda_u32(add64(v599, cat_w(add_r(v557, v594), R([vdupq_n_u32(0); 1]))), v587);
										sta_u32(v597, v587, v603);
										v605 = bic_r(v587, v137);
										v606 = any(&v605);
										if v606 {
											v610 = bsl_r(v605, add_r(v569, splat(1u32 as u32)), v569);
											(v568, v569) = (v605, v610);
											continue 'l76;
										} else {
											break 'b86;
										}
									} else {
										break 'b86;
									}
								} else {
									break 'b86;
								}
							}
							v572 = bic_r(v499, v137);
							v573 = add64(v90, splat64(44u64 as u64));
							v574 = lda_u32(v573, v572);
							v575 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v572, v67, v574);
							v576 = (((base_on(&v572, (v67 as u64)) as u64)) as *const u64).read_unaligned();
							v577 = lda_u32(v573, v572);
							v578 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v572, v576, v577);
							v580 = lda_u64(add64(v578, splat64(24u64 as u64)), v572);
							v581 = (l64(v575)[first(&v572)] as u64);
							v582 = (l64(v580)[first(&v572)] as u64);
							id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v572, v581, v582);
							break 'b77;
						}
					} else {
						break 'b77;
					}
				}
				v560 = lda_u32(v141, v138);
				v564 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v560.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
				v565 = and_r(v138, v564);
				v566 = any(&v565);
				if v566 {
					v613 = add64(v90, splat64(52u64 as u64));
					v614 = lda_u32(v613, v565);
					v615 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v565, v67, v614);
					v617 = lda_u32(add64(v615, splat64(324u64 as u64)), v565);
					v619 = lda_u32(add64(v96, splat64(12u64 as u64)), v565);
					v623 = add_r(v617, mul_r(splat(128u32 as u32), add_r(mul_r(v619, splat(8u32 as u32)), splat(7u32 as u32))));
					(v626, v627) = (v565, splat(0u32 as u32));
					'l87: loop {
						'b94: {
							v628 = any(&v626);
							if v628 {
								v644 = clt_r(v627, splat(32u32 as u32));
								v645 = and_r(v626, v644);
								v646 = any(&v645);
								if v646 {
									v650 = lda_u32(add64(v90, splat64(48u64 as u64)), v645);
									v651 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v645, v67, v650);
									v652 = mul_r(splat(4u32 as u32), v627);
									v655 = add64(v651, cat_w(add_r(splat(344u32 as u32), v652), R([vdupq_n_u32(0); 1])));
									v656 = lda_u32(v613, v645);
									v657 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v645, v67, v656);
									v661 = lda_u32(add64(v657, cat_w(add_r(v623, v652), R([vdupq_n_u32(0); 1]))), v645);
									sta_u32(v655, v645, v661);
									v663 = bic_r(v645, v137);
									v664 = any(&v663);
									if v664 {
										v668 = bsl_r(v663, add_r(v627, splat(1u32 as u32)), v627);
										(v626, v627) = (v663, v668);
										continue 'l87;
									} else {
										break 'b94;
									}
								} else {
									break 'b94;
								}
							} else {
								break 'b94;
							}
						}
						v630 = bic_r(v565, v137);
						v631 = add64(v90, splat64(48u64 as u64));
						v632 = lda_u32(v631, v630);
						v633 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v630, v67, v632);
						v634 = (((base_on(&v630, (v67 as u64)) as u64)) as *const u64).read_unaligned();
						v635 = lda_u32(v631, v630);
						v636 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v630, v634, v635);
						v638 = lda_u64(add64(v636, splat64(24u64 as u64)), v630);
						v639 = (l64(v633)[first(&v630)] as u64);
						v640 = (l64(v638)[first(&v630)] as u64);
						id003b536ab6149f8(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v630, v639, v640);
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
		ibc952703293a7e92(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v13, a0, a1, a2, v61, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `k0_pass_stmts_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85eb4c1bf2c7f1cc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<1>;
	let mut v12: u32;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v25: u32;
	let mut v26: u32;
	let mut v35: u32;
	let mut v31: u32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v44: u32;
	'b4: {
		v4 = k;
		v12 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v13 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v4, a0, v12);
		v14 = (((a2 as u64)) as *const u64).read_unaligned();
		v16 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v4, a0, ((v14 as u32)));
		v18 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v19 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v4, a0, v18);
		v21 = (((v16.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
		v22 = (v21 as u32);
		if ((0u32 < v22)) {
			(v25, v26) = (0u32, 0u32);
			'l3: loop {
				v31 = (((v13.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(v25)) as u64))) as u64)) as *const u32).read_unaligned();
				v32 = v26.wrapping_add(v31);
				v33 = any(&v4);
				if v33 {
					v44 = v25.wrapping_add(1u32);
					if v33 {
						if ((v44 < v22)) {
							(v25, v26) = (v44, v32);
							continue 'l3;
						} else {
							v35 = v32;
							break 'b4;
						}
					} else {
						v35 = v32;
						break 'b4;
					}
				} else {
					v35 = v32;
					break 'b4;
				}
			}
		} else {
			v35 = 0u32;
			break 'b4;
		}
	}
	(((v13.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(v22)) as u64))) as u64)) as *mut u32).write_unaligned(v35);
	return v22;
}

/// `merge_stats_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i85ebfec86fbcad21(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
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
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v127: R<1>;
	let mut v123: u32;
	let mut v125: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v135: u64;
	let mut v136: u32;
	let mut v141: R<1>;
	let mut v146: u64;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: u32;
	let mut v159: u32;
	v6 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(add64(v69, splat64(0u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(4u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(8u64 as u64)), v72, splat(0u32 as u32));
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
					(v85, v86, v87) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					'l13: loop {
						'b18: {
							v93 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v94 = a4.wrapping_add(v93);
							v95 = a5.wrapping_add(v93);
							v100 = (((v94.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								'b19: {
									v111 = (((v95.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v112 = (v111 != 0u32);
									if v112 {
										v127 = splat(if v112 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v123 = (((v95.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v125 = bsl_r(v61, splat(if ((v123 != 0u32)) { u32::MAX } else { 0 }), splat(if v112 { u32::MAX } else { 0 }));
										v127 = v125;
										break 'b19;
									}
								}
								v128 = bsl_r(v61, v127, v86);
								v130 = bsl_r(v61, ceq_r(v128, R([vdupq_n_u32(0); 1])), splat(if v101 { u32::MAX } else { 0 }));
								(v115, v116) = (v130, v128);
								break 'b18;
							} else {
								(v115, v116) = (splat(if v101 { u32::MAX } else { 0 }), v86);
								break 'b18;
							}
						}
						'b22: {
							v117 = v115;
							v118 = and_r(v61, v117);
							v119 = any(&v118);
							if v119 {
								v135 = v94.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v136 = (((v135 as u64)) as *const u32).read_unaligned();
								(((v135 as u64)) as *mut u32).write_unaligned(v136.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v141 = bic_r(v61, v117);
							if v119 {
								v146 = a1.wrapping_add((((v85.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v150 = i446c06367a1951df(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v118, v52, v146, a2.wrapping_add(((v85.wrapping_mul(v51) as u64))), a3, v94, v95);
								v151 = bsl_r(v118, v150, v87);
								v154 = v151;
								break 'b25;
							} else {
								v154 = v87;
								break 'b25;
							}
						}
						v155 = bsl_r(v141, splat(0u32 as u32), v154);
						v156 = (words1(v155)[first(&v61)] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v94, a3, v156);
						if v62 {
							v159 = v85.wrapping_add(1u32);
							if v62 {
								if ((v159 < v47)) {
									(v85, v86, v87) = (v159, v116, v155);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_run_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i86009055df2966fa(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<2>;
	let mut v64: R<1>;
	let mut v65: R<2>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	'b4: {
		v1 = k;
		v7 = 0u32;
		v12 = (l64(a0)[first(&v1)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = (l64(a2)[first(&v1)] as u64);
		v18 = eq64(a2, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			v23 = add64(a0, splat64(176u64 as u64));
			v24 = lda_u64(v23, v1);
			v25 = ic362ecc0ed5000ce(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, v24, a1);
			(v31, v32, v33, v34, v35) = (v1, splat(0u32 as u32), splat(v7 as u32), splat(if true { u32::MAX } else { 0 }), splat(v7 as u32));
			'l3: loop {
				v36 = any(&v31);
				if v36 {
					v38 = lda_u64(v23, v31);
					v42 = lda_u32(add64(v38, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v31);
					v43 = bsl_r(v31, v42, v33);
					v46 = and_r(clt_r(v32, v43), v34);
					v47 = and_r(v31, v46);
					v48 = any(&v47);
					if v48 {
						'b11: {
							v54 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v25.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v32.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
							v55 = and_r(v47, v54);
							v56 = any(&v55);
							if v56 {
								v59 = i62ada3a4ebdbddf5(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v55, a2, a3, v32);
								v64 = bsl_r(v55, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v32)))), v35);
								v65 = iccf1854cde144ae9(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v55, a0, v64);
								v67 = bsl_r(v55, eq64(v59, v65), v34);
								(v70, v71) = (v67, v64);
								break 'b11;
							} else {
								(v70, v71) = (v34, v35);
								break 'b11;
							}
						}
						if v48 {
							v74 = bsl_r(v47, add_r(v32, splat(1u32 as u32)), v32);
							(v31, v32, v33, v34, v35) = (v47, v74, v43, v70, v71);
							continue 'l3;
						} else {
							v29 = v70;
							break 'b4;
						}
					} else {
						v29 = v34;
						break 'b4;
					}
				} else {
					v29 = v34;
					break 'b4;
				}
			}
		} else {
			v27 = ic2d192c18dd2472b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, a1, v16, a3);
			v29 = v27;
			break 'b4;
		}
	}
	return v29;
}


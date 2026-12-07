//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `ch_arg`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icaedd4d2e0ea0cbe(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: i64) -> R<2> {
	let mut v0: R<2>;
	let mut v9: R<2>;
	let mut v16: u32;
	let mut v18: u32;
	let mut v31: R<2>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: u64;
	let mut v25: u64;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v57: R<4>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v67: R<4>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v77: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v88: R<2>;
	'b3: {
		v0 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v16 = 0u32;
		v18 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v18 == 4294967295u32)) {
			v31 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v22 = fla((fp as u64).wrapping_add(8192), 368);
			v23 = fla((fp as u64).wrapping_add(19968), 368);
			v24 = (fp as u64).wrapping_add(19968);
			v25 = (fp as u64).wrapping_add(63488);
			ie81bc385f6fe1e0c(cx, fp.wrapping_add(32768), v0, a0, v18, 0u32, a1, 1u32, a2, v24.wrapping_sub(v25));
			cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(19968), &v0, 368);
			v29 = icc928de43f56eb5b(cx, fp.wrapping_add(32768), v0, v22);
			(v33, v34, v35, v36) = (v0, v29, splat(v16 as u32), v9);
			'l4: loop {
				'b9: {
					v37 = any(&v33);
					if v37 {
						v45 = cne_r(v34, splat(4294967295u32 as u32));
						v46 = and_r(v33, v45);
						v47 = any(&v46);
						if v47 {
							'b12: {
								v50 = i0aabe32a6f3f66e6(cx, fp.wrapping_add(32768), v46, a0, splat(v18 as u32), v34, splat(2u32 as u32));
								v51 = eq64(v50, a3);
								v52 = v51;
								v53 = and_r(v46, v52);
								v54 = any(&v53);
								if v54 {
									v57 = i0aabe32a6f3f66e6(cx, fp.wrapping_add(32768), v53, a0, splat(v18 as u32), v34, splat(3u32 as u32));
									v59 = bsl_r(v53, eq64(v57, a4), v51);
									v62 = v59;
									break 'b12;
								} else {
									v62 = v51;
									break 'b12;
								}
							}
							'b15: {
								v63 = v62;
								v64 = and_r(v46, v63);
								v65 = any(&v64);
								if v65 {
									v67 = i0aabe32a6f3f66e6(cx, fp.wrapping_add(32768), v64, a0, splat(v18 as u32), v34, splat(4u32 as u32));
									v69 = bsl_r(v64, eq64(v67, splat64(a5 as u64)), v62);
									v72 = v69;
									break 'b15;
								} else {
									v72 = v62;
									break 'b15;
								}
							}
							'b18: {
								v73 = v72;
								v74 = and_r(v46, v73);
								v75 = any(&v74);
								if v75 {
									v77 = i0aabe32a6f3f66e6(cx, fp.wrapping_add(32768), v74, a0, splat(v18 as u32), v34, splat(5u32 as u32));
									v79 = bsl_r(v74, (lo::<2, 4>(v77)), v35);
									v80 = orr_r(v36, v74);
									(v83, v84) = (v80, v79);
									break 'b18;
								} else {
									(v83, v84) = (v36, v35);
									break 'b18;
								}
							}
							v85 = bic_r(v46, v83);
							v86 = any(&v85);
							if v86 {
								v88 = icc928de43f56eb5b(cx, fp.wrapping_add(32768), v85, v22);
								(v33, v34, v35, v36) = (v85, v88, v84, v83);
								continue 'l4;
							} else {
								(v39, v40) = (v83, v84);
								break 'b9;
							}
						} else {
							(v39, v40) = (v36, v35);
							break 'b9;
						}
					} else {
						(v39, v40) = (v36, v35);
						break 'b9;
					}
				}
				v41 = bic_r(v0, v39);
				v42 = bsl_r(v41, splat(4294967295u32 as u32), v40);
				v31 = v42;
				break 'b3;
			}
		}
	}
	return v31;
}

/// `wave_head_header_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icaf15724c885153e(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v13: R<2>;
	let mut v63: u32;
	let mut v65: u32;
	let mut v66: u32;
	let mut v67: u64;
	let mut v68: u64;
	let mut v71: R<4>;
	let mut v72: u64;
	let mut v75: u64;
	let mut v76: u32;
	let mut v80: u32;
	let mut v84: u64;
	let mut v87: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v105: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v110: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v122: u64;
	let mut v123: u32;
	let mut v129: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v135: u32;
	let mut v139: u32;
	let mut v147: u32;
	let mut v142: u32;
	let mut v149: u32;
	let mut v150: u64;
	let mut v151: u32;
	let mut v154: u64;
	let mut v155: u32;
	let mut v156: u64;
	let mut v160: u32;
	let mut v163: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v166: u32;
	let mut v167: u64;
	let mut v169: u64;
	let mut v182: u64;
	let mut v183: u32;
	let mut v184: u64;
	let mut v186: u32;
	let mut v188: u32;
	let mut v192: u32;
	let mut v174: u32;
	let mut v200: u32;
	let mut v195: u32;
	let mut v202: u32;
	let mut v203: u64;
	let mut v204: u32;
	let mut v207: u64;
	let mut v208: u32;
	let mut v209: u64;
	let mut v213: u32;
	let mut v216: u64;
	let mut v217: u32;
	let mut v218: u64;
	let mut v219: u32;
	let mut v220: u64;
	let mut v222: u64;
	let mut v235: u64;
	let mut v236: u32;
	let mut v237: u64;
	let mut v239: u32;
	let mut v241: u32;
	let mut v245: u32;
	let mut v227: u32;
	let mut v253: u32;
	let mut v248: u32;
	let mut v255: u32;
	let mut v256: u64;
	let mut v257: u32;
	let mut v260: u64;
	let mut v261: u32;
	let mut v262: u64;
	let mut v266: u32;
	let mut v269: u64;
	let mut v270: u32;
	let mut v271: u64;
	let mut v272: u32;
	let mut v273: u64;
	let mut v275: u64;
	let mut v288: u64;
	let mut v289: u32;
	let mut v290: u64;
	let mut v292: u32;
	let mut v294: u32;
	let mut v298: u32;
	let mut v280: u32;
	let mut v306: u32;
	let mut v301: u32;
	let mut v308: u32;
	let mut v309: u64;
	let mut v310: u32;
	let mut v313: u64;
	let mut v314: u32;
	let mut v315: u64;
	let mut v319: u32;
	let mut v322: u64;
	let mut v323: u32;
	let mut v324: u64;
	let mut v325: u32;
	let mut v326: u64;
	let mut v328: u64;
	let mut v341: u64;
	let mut v342: u32;
	let mut v343: u64;
	let mut v345: u32;
	let mut v347: u32;
	let mut v351: u32;
	let mut v333: u32;
	let mut v359: u32;
	let mut v354: u32;
	let mut v361: u32;
	let mut v362: u64;
	let mut v363: u32;
	let mut v366: u64;
	let mut v367: u32;
	let mut v368: u64;
	let mut v372: u32;
	let mut v375: u64;
	let mut v376: u32;
	let mut v377: u64;
	let mut v378: u32;
	let mut v379: u64;
	let mut v381: u64;
	let mut v394: u64;
	let mut v395: u32;
	let mut v396: u64;
	let mut v398: u32;
	let mut v400: u32;
	let mut v404: u32;
	let mut v386: u32;
	let mut v412: u32;
	let mut v407: u32;
	let mut v414: u32;
	let mut v415: u64;
	let mut v416: u32;
	let mut v419: u64;
	let mut v420: u32;
	let mut v421: u64;
	let mut v425: u32;
	let mut v428: u64;
	let mut v429: u32;
	let mut v430: u64;
	let mut v431: u32;
	let mut v432: u64;
	let mut v434: u64;
	let mut v447: u64;
	let mut v448: u32;
	let mut v449: u64;
	let mut v451: u32;
	let mut v453: u32;
	let mut v457: u32;
	let mut v439: u32;
	let mut v465: u32;
	let mut v460: u32;
	let mut v467: u32;
	let mut v468: u64;
	let mut v469: u32;
	let mut v472: u64;
	let mut v473: u32;
	let mut v474: u64;
	let mut v478: u32;
	let mut v481: u64;
	let mut v482: u32;
	let mut v483: u64;
	let mut v484: u32;
	let mut v485: u64;
	let mut v487: u64;
	let mut v500: u64;
	let mut v501: u32;
	let mut v502: u64;
	let mut v504: u32;
	let mut v506: u32;
	let mut v510: u32;
	let mut v492: u32;
	let mut v513: u32;
	let mut v515: u32;
	let mut v516: u64;
	let mut v517: u32;
	let mut v520: u64;
	let mut v521: u32;
	let mut v522: u64;
	let mut v526: u32;
	let mut v529: u64;
	let mut v530: u32;
	let mut v531: u64;
	let mut v532: u32;
	let mut v533: u64;
	let mut v535: u64;
	let mut v540: u32;
	v13 = k;
	v63 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a3 as u64)) as *const u32).read_unaligned();
	v67 = (fp as u64).wrapping_add(7936);
	v68 = (fp as u64).wrapping_add(37888);
	ifda0216f638d56dc(cx, fp.wrapping_add(20992), v13, v67.wrapping_sub(v68));
	v71 = fla((fp as u64).wrapping_add(7936), 176);
	v72 = (l64(v71)[first(&v13) & 7] as u64);
	core::ptr::copy((v72 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	v75 = (((v67.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v76 = ic2c17aa8155b9af3(cx, fp.wrapping_add(20992), v13, a27);
	if ((v76 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v80 = ib9bd12cf59c960a7(cx, fp.wrapping_add(20992), v13, v76);
			v84 = a1.wrapping_add((((v76.wrapping_mul(v63) as u64)).wrapping_mul(4u64)));
			v87 = a2.wrapping_add(((v76.wrapping_mul(v65) as u64)));
			v93 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v94 = a4.wrapping_add(v93);
			v95 = a5.wrapping_add(v93);
			v97 = (((v95.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v98 = (v97 != 0u32);
			if v98 {
				v105 = v98;
				break 'b5;
			} else {
				v102 = (((v95.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v103 = (v102 != 0u32);
				v105 = v103;
				break 'b5;
			}
		}
		if v105 {
			return ;
		} else {
			v110 = add_r(splat(a27.wrapping_sub(v80).wrapping_mul(8u32) as u32), a28);
			v115 = (((v94.wrapping_add((((0u32.wrapping_add(v66) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v117 = cge_r(v110, splat(v115 as u32));
			v118 = and_r(v13, v117);
			v119 = bic_r(v13, v118);
			v120 = any(&v119);
			if v120 {
				'b14: {
					v122 = v87.wrapping_add(16u64);
					v123 = (((v122 as u64)) as *const u32).read_unaligned();
					if ((((v123.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
						'b16: {
							v129 = v84.wrapping_add(52u64);
							v130 = (((v129 as u64)) as *const u32).read_unaligned();
							v131 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v119, v67, v130);
							v133 = (((v131.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v135 = (((v87.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v139 = v133.wrapping_add(128u32.wrapping_mul(v135.wrapping_mul(8u32).wrapping_add(0u32)));
							if v120 {
								v147 = 0u32;
								'l15: loop {
									v149 = (((v84.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
									v150 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v119, v67, v149);
									v151 = 4u32.wrapping_mul(v147);
									v154 = v150.wrapping_add(((344u32.wrapping_add(v151) as u64)));
									v155 = (((v129 as u64)) as *const u32).read_unaligned();
									v156 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v119, v67, v155);
									v160 = (((v156.wrapping_add(((v139.wrapping_add(v151) as u64))) as u64)) as *const u32).read_unaligned();
									(((v154 as u64)) as *mut u32).write_unaligned(v160);
									if v120 {
										v174 = v147.wrapping_add(1u32);
										if v120 {
											if ((v174 < 32u32)) {
												v147 = v174;
												continue 'l15;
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
						}
						v163 = v84.wrapping_add(20u64);
						v164 = (((v163 as u64)) as *const u32).read_unaligned();
						v165 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v119, v67, v164);
						v166 = (((v163 as u64)) as *const u32).read_unaligned();
						v167 = i3a7cf7fd2e8ea61a(cx, fp.wrapping_add(20992), v119, v75, v166);
						v169 = (((v167.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i1a693f2f466c4341(cx, fp.wrapping_add(20992), v119, v165, v169);
						break 'b14;
					} else {
						break 'b14;
					}
				}
				'b23: {
					v142 = (((v122 as u64)) as *const u32).read_unaligned();
					if ((((v142.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
						'b27: {
							v182 = v84.wrapping_add(52u64);
							v183 = (((v182 as u64)) as *const u32).read_unaligned();
							v184 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v119, v67, v183);
							v186 = (((v184.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v188 = (((v87.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v192 = v186.wrapping_add(128u32.wrapping_mul(v188.wrapping_mul(8u32).wrapping_add(1u32)));
							if v120 {
								v200 = 0u32;
								'l26: loop {
									v202 = (((v84.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
									v203 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v119, v67, v202);
									v204 = 4u32.wrapping_mul(v200);
									v207 = v203.wrapping_add(((344u32.wrapping_add(v204) as u64)));
									v208 = (((v182 as u64)) as *const u32).read_unaligned();
									v209 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v119, v67, v208);
									v213 = (((v209.wrapping_add(((v192.wrapping_add(v204) as u64))) as u64)) as *const u32).read_unaligned();
									(((v207 as u64)) as *mut u32).write_unaligned(v213);
									if v120 {
										v227 = v200.wrapping_add(1u32);
										if v120 {
											if ((v227 < 32u32)) {
												v200 = v227;
												continue 'l26;
											} else {
												break 'b27;
											}
										} else {
											break 'b27;
										}
									} else {
										break 'b27;
									}
								}
							} else {
								break 'b27;
							}
						}
						v216 = v84.wrapping_add(24u64);
						v217 = (((v216 as u64)) as *const u32).read_unaligned();
						v218 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v119, v67, v217);
						v219 = (((v216 as u64)) as *const u32).read_unaligned();
						v220 = i3a7cf7fd2e8ea61a(cx, fp.wrapping_add(20992), v119, v75, v219);
						v222 = (((v220.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i1a693f2f466c4341(cx, fp.wrapping_add(20992), v119, v218, v222);
						break 'b23;
					} else {
						break 'b23;
					}
				}
				'b36: {
					v195 = (((v122 as u64)) as *const u32).read_unaligned();
					if ((((v195.wrapping_shr(2u32 as u32) & 1u32)) != 0)) {
						'b40: {
							v235 = v84.wrapping_add(52u64);
							v236 = (((v235 as u64)) as *const u32).read_unaligned();
							v237 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v119, v67, v236);
							v239 = (((v237.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v241 = (((v87.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v245 = v239.wrapping_add(128u32.wrapping_mul(v241.wrapping_mul(8u32).wrapping_add(2u32)));
							if v120 {
								v253 = 0u32;
								'l39: loop {
									v255 = (((v84.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
									v256 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v119, v67, v255);
									v257 = 4u32.wrapping_mul(v253);
									v260 = v256.wrapping_add(((344u32.wrapping_add(v257) as u64)));
									v261 = (((v235 as u64)) as *const u32).read_unaligned();
									v262 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v119, v67, v261);
									v266 = (((v262.wrapping_add(((v245.wrapping_add(v257) as u64))) as u64)) as *const u32).read_unaligned();
									(((v260 as u64)) as *mut u32).write_unaligned(v266);
									if v120 {
										v280 = v253.wrapping_add(1u32);
										if v120 {
											if ((v280 < 32u32)) {
												v253 = v280;
												continue 'l39;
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
						}
						v269 = v84.wrapping_add(28u64);
						v270 = (((v269 as u64)) as *const u32).read_unaligned();
						v271 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v119, v67, v270);
						v272 = (((v269 as u64)) as *const u32).read_unaligned();
						v273 = i3a7cf7fd2e8ea61a(cx, fp.wrapping_add(20992), v119, v75, v272);
						v275 = (((v273.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i1a693f2f466c4341(cx, fp.wrapping_add(20992), v119, v271, v275);
						break 'b36;
					} else {
						break 'b36;
					}
				}
				'b49: {
					v248 = (((v122 as u64)) as *const u32).read_unaligned();
					if ((((v248.wrapping_shr(3u32 as u32) & 1u32)) != 0)) {
						'b53: {
							v288 = v84.wrapping_add(52u64);
							v289 = (((v288 as u64)) as *const u32).read_unaligned();
							v290 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v119, v67, v289);
							v292 = (((v290.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v294 = (((v87.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v298 = v292.wrapping_add(128u32.wrapping_mul(v294.wrapping_mul(8u32).wrapping_add(3u32)));
							if v120 {
								v306 = 0u32;
								'l52: loop {
									v308 = (((v84.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v309 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v119, v67, v308);
									v310 = 4u32.wrapping_mul(v306);
									v313 = v309.wrapping_add(((344u32.wrapping_add(v310) as u64)));
									v314 = (((v288 as u64)) as *const u32).read_unaligned();
									v315 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v119, v67, v314);
									v319 = (((v315.wrapping_add(((v298.wrapping_add(v310) as u64))) as u64)) as *const u32).read_unaligned();
									(((v313 as u64)) as *mut u32).write_unaligned(v319);
									if v120 {
										v333 = v306.wrapping_add(1u32);
										if v120 {
											if ((v333 < 32u32)) {
												v306 = v333;
												continue 'l52;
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
							} else {
								break 'b53;
							}
						}
						v322 = v84.wrapping_add(32u64);
						v323 = (((v322 as u64)) as *const u32).read_unaligned();
						v324 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v119, v67, v323);
						v325 = (((v322 as u64)) as *const u32).read_unaligned();
						v326 = i3a7cf7fd2e8ea61a(cx, fp.wrapping_add(20992), v119, v75, v325);
						v328 = (((v326.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i1a693f2f466c4341(cx, fp.wrapping_add(20992), v119, v324, v328);
						break 'b49;
					} else {
						break 'b49;
					}
				}
				'b62: {
					v301 = (((v122 as u64)) as *const u32).read_unaligned();
					if ((((v301.wrapping_shr(4u32 as u32) & 1u32)) != 0)) {
						'b66: {
							v341 = v84.wrapping_add(52u64);
							v342 = (((v341 as u64)) as *const u32).read_unaligned();
							v343 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v119, v67, v342);
							v345 = (((v343.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v347 = (((v87.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v351 = v345.wrapping_add(128u32.wrapping_mul(v347.wrapping_mul(8u32).wrapping_add(4u32)));
							if v120 {
								v359 = 0u32;
								'l65: loop {
									v361 = (((v84.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
									v362 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v119, v67, v361);
									v363 = 4u32.wrapping_mul(v359);
									v366 = v362.wrapping_add(((344u32.wrapping_add(v363) as u64)));
									v367 = (((v341 as u64)) as *const u32).read_unaligned();
									v368 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v119, v67, v367);
									v372 = (((v368.wrapping_add(((v351.wrapping_add(v363) as u64))) as u64)) as *const u32).read_unaligned();
									(((v366 as u64)) as *mut u32).write_unaligned(v372);
									if v120 {
										v386 = v359.wrapping_add(1u32);
										if v120 {
											if ((v386 < 32u32)) {
												v359 = v386;
												continue 'l65;
											} else {
												break 'b66;
											}
										} else {
											break 'b66;
										}
									} else {
										break 'b66;
									}
								}
							} else {
								break 'b66;
							}
						}
						v375 = v84.wrapping_add(36u64);
						v376 = (((v375 as u64)) as *const u32).read_unaligned();
						v377 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v119, v67, v376);
						v378 = (((v375 as u64)) as *const u32).read_unaligned();
						v379 = i3a7cf7fd2e8ea61a(cx, fp.wrapping_add(20992), v119, v75, v378);
						v381 = (((v379.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i1a693f2f466c4341(cx, fp.wrapping_add(20992), v119, v377, v381);
						break 'b62;
					} else {
						break 'b62;
					}
				}
				'b75: {
					v354 = (((v122 as u64)) as *const u32).read_unaligned();
					if ((((v354.wrapping_shr(5u32 as u32) & 1u32)) != 0)) {
						'b79: {
							v394 = v84.wrapping_add(52u64);
							v395 = (((v394 as u64)) as *const u32).read_unaligned();
							v396 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v119, v67, v395);
							v398 = (((v396.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v400 = (((v87.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v404 = v398.wrapping_add(128u32.wrapping_mul(v400.wrapping_mul(8u32).wrapping_add(5u32)));
							if v120 {
								v412 = 0u32;
								'l78: loop {
									v414 = (((v84.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v415 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v119, v67, v414);
									v416 = 4u32.wrapping_mul(v412);
									v419 = v415.wrapping_add(((344u32.wrapping_add(v416) as u64)));
									v420 = (((v394 as u64)) as *const u32).read_unaligned();
									v421 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v119, v67, v420);
									v425 = (((v421.wrapping_add(((v404.wrapping_add(v416) as u64))) as u64)) as *const u32).read_unaligned();
									(((v419 as u64)) as *mut u32).write_unaligned(v425);
									if v120 {
										v439 = v412.wrapping_add(1u32);
										if v120 {
											if ((v439 < 32u32)) {
												v412 = v439;
												continue 'l78;
											} else {
												break 'b79;
											}
										} else {
											break 'b79;
										}
									} else {
										break 'b79;
									}
								}
							} else {
								break 'b79;
							}
						}
						v428 = v84.wrapping_add(40u64);
						v429 = (((v428 as u64)) as *const u32).read_unaligned();
						v430 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v119, v67, v429);
						v431 = (((v428 as u64)) as *const u32).read_unaligned();
						v432 = i3a7cf7fd2e8ea61a(cx, fp.wrapping_add(20992), v119, v75, v431);
						v434 = (((v432.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i1a693f2f466c4341(cx, fp.wrapping_add(20992), v119, v430, v434);
						break 'b75;
					} else {
						break 'b75;
					}
				}
				'b88: {
					v407 = (((v122 as u64)) as *const u32).read_unaligned();
					if ((((v407.wrapping_shr(6u32 as u32) & 1u32)) != 0)) {
						'b92: {
							v447 = v84.wrapping_add(52u64);
							v448 = (((v447 as u64)) as *const u32).read_unaligned();
							v449 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v119, v67, v448);
							v451 = (((v449.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v453 = (((v87.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v457 = v451.wrapping_add(128u32.wrapping_mul(v453.wrapping_mul(8u32).wrapping_add(6u32)));
							if v120 {
								v465 = 0u32;
								'l91: loop {
									v467 = (((v84.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
									v468 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v119, v67, v467);
									v469 = 4u32.wrapping_mul(v465);
									v472 = v468.wrapping_add(((344u32.wrapping_add(v469) as u64)));
									v473 = (((v447 as u64)) as *const u32).read_unaligned();
									v474 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v119, v67, v473);
									v478 = (((v474.wrapping_add(((v457.wrapping_add(v469) as u64))) as u64)) as *const u32).read_unaligned();
									(((v472 as u64)) as *mut u32).write_unaligned(v478);
									if v120 {
										v492 = v465.wrapping_add(1u32);
										if v120 {
											if ((v492 < 32u32)) {
												v465 = v492;
												continue 'l91;
											} else {
												break 'b92;
											}
										} else {
											break 'b92;
										}
									} else {
										break 'b92;
									}
								}
							} else {
								break 'b92;
							}
						}
						v481 = v84.wrapping_add(44u64);
						v482 = (((v481 as u64)) as *const u32).read_unaligned();
						v483 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v119, v67, v482);
						v484 = (((v481 as u64)) as *const u32).read_unaligned();
						v485 = i3a7cf7fd2e8ea61a(cx, fp.wrapping_add(20992), v119, v75, v484);
						v487 = (((v485.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i1a693f2f466c4341(cx, fp.wrapping_add(20992), v119, v483, v487);
						break 'b88;
					} else {
						break 'b88;
					}
				}
				v460 = (((v122 as u64)) as *const u32).read_unaligned();
				if ((((v460.wrapping_shr(7u32 as u32) & 1u32)) != 0)) {
					'b104: {
						v500 = v84.wrapping_add(52u64);
						v501 = (((v500 as u64)) as *const u32).read_unaligned();
						v502 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v119, v67, v501);
						v504 = (((v502.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v506 = (((v87.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v510 = v504.wrapping_add(128u32.wrapping_mul(v506.wrapping_mul(8u32).wrapping_add(7u32)));
						if v120 {
							v513 = 0u32;
							'l103: loop {
								v515 = (((v84.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
								v516 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v119, v67, v515);
								v517 = 4u32.wrapping_mul(v513);
								v520 = v516.wrapping_add(((344u32.wrapping_add(v517) as u64)));
								v521 = (((v500 as u64)) as *const u32).read_unaligned();
								v522 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v119, v67, v521);
								v526 = (((v522.wrapping_add(((v510.wrapping_add(v517) as u64))) as u64)) as *const u32).read_unaligned();
								(((v520 as u64)) as *mut u32).write_unaligned(v526);
								if v120 {
									v540 = v513.wrapping_add(1u32);
									if v120 {
										if ((v540 < 32u32)) {
											v513 = v540;
											continue 'l103;
										} else {
											break 'b104;
										}
									} else {
										break 'b104;
									}
								} else {
									break 'b104;
								}
							}
						} else {
							break 'b104;
						}
					}
					v529 = v84.wrapping_add(48u64);
					v530 = (((v529 as u64)) as *const u32).read_unaligned();
					v531 = if4efe24dd03617c6(cx, fp.wrapping_add(20992), v119, v67, v530);
					v532 = (((v529 as u64)) as *const u32).read_unaligned();
					v533 = i3a7cf7fd2e8ea61a(cx, fp.wrapping_add(20992), v119, v75, v532);
					v535 = (((v533.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i1a693f2f466c4341(cx, fp.wrapping_add(20992), v119, v531, v535);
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

/// `consolidate_stats_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icafac4972892b9db(cx: Cx) {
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
	i0893dff59afa1ff5(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `po_close`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icb1bff44fabe71bb(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: u64, a3: u64, a4: u64) -> R<2> {
	let mut v4: R<2>;
	let mut v162: R<4>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: R<4>;
	let mut v166: R<4>;
	let mut v167: u64;
	let mut v168: u64;
	let mut v169: R<4>;
	let mut v170: R<4>;
	let mut v171: u64;
	let mut v172: u64;
	let mut v173: R<4>;
	let mut v10: R<2>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v59: R<4>;
	let mut v60: u64;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v71: R<4>;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v89: R<4>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v157: u32;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v107: R<4>;
	let mut v109: R<2>;
	let mut v110: R<4>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v122: R<4>;
	let mut v123: R<4>;
	let mut v124: R<4>;
	let mut v126: R<4>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v133: R<4>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<4>;
	let mut v143: R<4>;
	let mut v145: R<4>;
	let mut v146: R<4>;
	let mut v149: R<4>;
	let mut v151: u64;
	let mut v152: R<4>;
	let mut v155: R<2>;
	v4 = k;
	v162 = fla((fp as u64).wrapping_add(0), 4);
	v163 = (fp as u64).wrapping_add(0);
	v164 = a2.wrapping_sub(v163);
	v165 = add64(v162, splat64(v164 as u64));
	v166 = fla((fp as u64).wrapping_add(0), 4);
	v167 = (fp as u64).wrapping_add(0);
	v168 = a3.wrapping_sub(v167);
	v169 = add64(v166, splat64(v168 as u64));
	v170 = fla((fp as u64).wrapping_add(0), 4);
	v171 = (fp as u64).wrapping_add(0);
	v172 = a4.wrapping_sub(v171);
	v173 = add64(v170, splat64(v172 as u64));
	v10 = R([vdupq_n_u32(0); 2]);
	v18 = 0u64;
	v19 = 0u32;
	v20 = false;
	(v22, v23, v24, v25, v26) = (v4, v10, splat64(v18 as u64), splat(v19 as u32), splat(if v20 { u32::MAX } else { 0 }));
	'l1: loop {
		(v28, v29, v30, v31, v32, v33, v34) = (v22, 0u32, v23, v24, v25, v26, splat(if false { u32::MAX } else { 0 }));
		'l2: loop {
			'b7: {
				v35 = any(&v28);
				if v35 {
					v52 = lda_u32(add64(a1, splat64(52u64 as u64)), v28);
					v54 = clt_r(splat(v29 as u32), v52);
					v55 = and_r(v28, v54);
					v56 = any(&v55);
					if v56 {
						'b14: {
							v59 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
							v60 = (v29 as u64);
							v64 = ne64(and_r(shr64(v59, (v60 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
							v65 = and_r(v55, v64);
							v66 = bic_r(v55, v65);
							v67 = bic_r(v66, v30);
							v68 = any(&v67);
							if v68 {
								'b15: {
									v71 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
									v72 = fla((fp as u64).wrapping_add(10240), 4);
									v73 = i60e886b008717b2a(cx, fp.wrapping_add(14336), v67, a0, a1, splat(v29 as u32), v71, v72);
									v74 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10240)) as *const u32).add(4 * r)); r += 1; } R(_o) };
									v75 = ceq_r(v74, splat(0u32 as u32));
									v76 = v75;
									v77 = bic_r(v67, v76);
									v78 = any(&v77);
									if v78 {
										v89 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
										v90 = i3aa5b4cd40b9e3db(cx, fp.wrapping_add(14336), v77, a0, a1, splat(v29 as u32), v89);
										v92 = bsl_r(v77, ceq_r(v90, R([vdupq_n_u32(0); 2])), v75);
										v95 = v92;
										break 'b15;
									} else {
										v95 = v75;
										break 'b15;
									}
								}
								v96 = v95;
								v97 = and_r(v67, v96);
								v98 = orr_r(v65, v97);
								v99 = bic_r(v67, v98);
								v100 = bic_r(v99, v30);
								v101 = any(&v100);
								if v101 {
									v103 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
									v104 = fla((fp as u64).wrapping_add(10496), 48);
									i9bba3c4cec5a7e1a(cx, fp.wrapping_add(27136), v100, a0, a1, splat(v29 as u32), v103, v104);
									v107 = ld_u64(((fp as u64).wrapping_add(10496).wrapping_add(8u64)) as *const u8, iota(0), 48);
									v109 = ld_u32(((fp as u64).wrapping_add(10496).wrapping_add(44u64)) as *const u8, iota(0), 48);
									v110 = bsl_w(v100, v107, v31);
									v111 = bsl_r(v100, v109, v32);
									v113 = ceq_r(v111, splat(0u32 as u32));
									v114 = and_r(v100, v113);
									v115 = bsl_r(v114, splat(if false { u32::MAX } else { 0 }), v33);
									v116 = orr_r(v30, v114);
									v117 = bic_r(v100, v98);
									v118 = bic_r(v117, v116);
									v119 = any(&v118);
									if v119 {
										'b24: {
											v122 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v168 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v168 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
											v123 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v172 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v172 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
											v124 = i2d4ad322fcbf86a8(cx, fp.wrapping_add(14336), v118, v104, v122, v123);
											{ let v: R<4> = v124; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v168 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v118, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v168 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v168 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v118, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v168 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
											v126 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v172 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v172 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
											v127 = ge64(splat64(4294967295u64 as u64), v126);
											v130 = and_r(v127, ge64(splat64(4294967295u64 as u64), v110));
											v131 = and_r(v118, v130);
											v133 = shr64(mul64(v126, v110), (16u64 as u32) % 64);
											v134 = bic_r(v118, v98);
											v135 = bic_r(v134, v131);
											v136 = any(&v135);
											if v136 {
												v140 = ge64(v126, v110);
												v141 = bic_r(v135, v140);
												v142 = bsl_w(v141, v110, v126);
												v143 = bsl_w(v141, v126, v110);
												v145 = icbb9f74aa9893f90(cx, fp.wrapping_add(15872), v135, shr64(v142, (16u64 as u32) % 64), v143);
												v146 = bsl_w(v135, v145, v133);
												v149 = v146;
												break 'b24;
											} else {
												v149 = v133;
												break 'b24;
											}
										}
										{ let v: R<4> = v149; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v172 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v118, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v172 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v172 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v118, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v172 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
										v151 = 1u64.wrapping_shl(v60 as u32);
										v152 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
										{ let v: R<4> = orr_r(v152, splat64(v151 as u64)); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v118, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v118, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
										v155 = bsl_r(v118, splat(if true { u32::MAX } else { 0 }), v34);
										(v81, v82, v83, v84, v85) = (v116, v110, v111, v115, v155);
										break 'b14;
									} else {
										(v81, v82, v83, v84, v85) = (v116, v110, v111, v115, v34);
										break 'b14;
									}
								} else {
									(v81, v82, v83, v84, v85) = (v30, v31, v32, v33, v34);
									break 'b14;
								}
							} else {
								(v81, v82, v83, v84, v85) = (v30, v31, v32, v33, v34);
								break 'b14;
							}
						}
						v86 = bic_r(v55, v81);
						v87 = any(&v86);
						if v87 {
							v157 = v29.wrapping_add(1u32);
							(v28, v29, v30, v31, v32, v33, v34) = (v86, v157, v81, v82, v83, v84, v85);
							continue 'l2;
						} else {
							(v37, v38, v39, v40, v41) = (v81, v85, v84, v82, v83);
							break 'b7;
						}
					} else {
						(v37, v38, v39, v40, v41) = (v30, v34, v33, v31, v32);
						break 'b7;
					}
				} else {
					(v37, v38, v39, v40, v41) = (v30, v34, v33, v31, v32);
					break 'b7;
				}
			}
			v42 = bic_r(v22, v37);
			v44 = ceq_r(v38, R([vdupq_n_u32(0); 2]));
			v45 = and_r(v42, v44);
			v46 = bsl_r(v45, splat(if true { u32::MAX } else { 0 }), v39);
			v47 = orr_r(v37, v45);
			v48 = bic_r(v22, v47);
			v49 = any(&v48);
			if v49 {
				(v22, v23, v24, v25, v26) = (v48, v47, v40, v41, v46);
				continue 'l1;
			} else {
				return v46;
			}
		}
	}
}

/// `semi_change_header_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icb29f01d322df55b(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v36: R<2>;
	let mut v77: u32;
	let mut v79: u32;
	let mut v80: u32;
	let mut v81: u64;
	let mut v82: u64;
	let mut v85: R<4>;
	let mut v86: u64;
	let mut v89: u64;
	let mut v90: u32;
	let mut v94: u32;
	let mut v98: u64;
	let mut v101: u64;
	let mut v107: u64;
	let mut v108: u64;
	let mut v109: u64;
	let mut v111: u32;
	let mut v112: bool;
	let mut v119: bool;
	let mut v116: u32;
	let mut v117: bool;
	let mut v124: R<2>;
	let mut v129: u32;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v136: u64;
	let mut v137: u32;
	let mut v143: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u64;
	let mut v149: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v153: u32;
	let mut v154: u64;
	let mut v156: u64;
	let mut v160: u32;
	let mut v165: u64;
	let mut v166: u32;
	let mut v167: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v174: u32;
	let mut v175: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v190: u32;
	let mut v191: u64;
	let mut v194: u32;
	let mut v195: u64;
	let mut v198: u32;
	let mut v199: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v222: u32;
	let mut v223: u64;
	let mut v226: u32;
	let mut v227: u64;
	let mut v230: u32;
	let mut v231: u64;
	let mut v234: u32;
	let mut v235: u64;
	let mut v238: u32;
	let mut v239: u64;
	let mut v242: u32;
	let mut v243: u64;
	let mut v246: u32;
	let mut v247: u64;
	let mut v250: u32;
	let mut v251: u64;
	let mut v254: u32;
	let mut v255: u64;
	let mut v258: u32;
	let mut v259: u64;
	let mut v262: u32;
	let mut v263: u64;
	let mut v266: u32;
	let mut v267: u64;
	let mut v270: u32;
	let mut v271: u64;
	let mut v274: u32;
	let mut v275: u64;
	let mut v278: u32;
	let mut v279: u64;
	let mut v282: u32;
	let mut v283: u64;
	let mut v286: u32;
	let mut v287: u64;
	let mut v290: u32;
	let mut v291: u64;
	let mut v294: u32;
	let mut v295: u64;
	let mut v296: u32;
	let mut v297: u64;
	let mut v299: u64;
	v36 = k;
	v77 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v79 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v80 = (((a3 as u64)) as *const u32).read_unaligned();
	v81 = (fp as u64).wrapping_add(7936);
	v82 = (fp as u64).wrapping_add(37376);
	ifda0216f638d56dc(cx, fp.wrapping_add(20480), v36, v81.wrapping_sub(v82));
	v85 = fla((fp as u64).wrapping_add(7936), 176);
	v86 = (l64(v85)[first(&v36) & 7] as u64);
	core::ptr::copy((v86 as u64) as *const u8, (v81 as u64) as *mut u8, 176);
	v89 = (((v81.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v90 = ic2c17aa8155b9af3(cx, fp.wrapping_add(20480), v36, a27);
	if ((v90 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v94 = ib9bd12cf59c960a7(cx, fp.wrapping_add(20480), v36, v90);
			v98 = a1.wrapping_add((((v90.wrapping_mul(v77) as u64)).wrapping_mul(4u64)));
			v101 = a2.wrapping_add(((v90.wrapping_mul(v79) as u64)));
			v107 = ((v90.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v108 = a4.wrapping_add(v107);
			v109 = a5.wrapping_add(v107);
			v111 = (((v109.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v112 = (v111 != 0u32);
			if v112 {
				v119 = v112;
				break 'b5;
			} else {
				v116 = (((v109.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v117 = (v116 != 0u32);
				v119 = v117;
				break 'b5;
			}
		}
		if v119 {
			return ;
		} else {
			v124 = add_r(splat(a27.wrapping_sub(v94).wrapping_mul(8u32) as u32), a28);
			v129 = (((v108.wrapping_add((((0u32.wrapping_add(v80) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v131 = cge_r(v124, splat(v129 as u32));
			v132 = and_r(v36, v131);
			v133 = bic_r(v36, v132);
			v134 = any(&v133);
			if v134 {
				'b12: {
					v136 = v101.wrapping_add(56u64);
					v137 = (((v136 as u64)) as *const u32).read_unaligned();
					if ((((v137.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
						v143 = v98.wrapping_add(8u64);
						v144 = (((v143 as u64)) as *const u32).read_unaligned();
						v145 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v133, v81, v144);
						v147 = (((v101.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
						v149 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v133, v81, ((v147 as u32)));
						i98a7ebda611b083b(cx, fp.wrapping_add(20480), v133, v145, v149);
						v151 = (((v143 as u64)) as *const u32).read_unaligned();
						v152 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v133, v81, v151);
						v153 = (((v143 as u64)) as *const u32).read_unaligned();
						v154 = i3a7cf7fd2e8ea61a(cx, fp.wrapping_add(20480), v133, v89, v153);
						v156 = (((v154.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						i1a693f2f466c4341(cx, fp.wrapping_add(20480), v133, v152, v156);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				v160 = (((v136 as u64)) as *const u32).read_unaligned();
				if ((((v160.wrapping_shr(1u32 as u32) & 1u32)) != 0)) {
					v165 = v98.wrapping_add(16u64);
					v166 = (((v165 as u64)) as *const u32).read_unaligned();
					v167 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v133, v81, v166);
					(((v167.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(1u32);
					v170 = (((v165 as u64)) as *const u32).read_unaligned();
					v171 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v133, v81, v170);
					(((v171.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(0u32);
					v174 = (((v165 as u64)) as *const u32).read_unaligned();
					v175 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v133, v81, v174);
					(((v175.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v178 = (((v165 as u64)) as *const u32).read_unaligned();
					v179 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v133, v81, v178);
					(((v179.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v182 = (((v165 as u64)) as *const u32).read_unaligned();
					v183 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v133, v81, v182);
					(((v183.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v186 = (((v165 as u64)) as *const u32).read_unaligned();
					v187 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v133, v81, v186);
					(((v187.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v190 = (((v165 as u64)) as *const u32).read_unaligned();
					v191 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v133, v81, v190);
					(((v191.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v194 = (((v165 as u64)) as *const u32).read_unaligned();
					v195 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v133, v81, v194);
					(((v195.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v198 = (((v165 as u64)) as *const u32).read_unaligned();
					v199 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v133, v81, v198);
					(((v199.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(0u32);
					v202 = (((v165 as u64)) as *const u32).read_unaligned();
					v203 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v133, v81, v202);
					(((v203.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(0u32);
					v206 = (((v165 as u64)) as *const u32).read_unaligned();
					v207 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v133, v81, v206);
					(((v207.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v210 = (((v165 as u64)) as *const u32).read_unaligned();
					v211 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v133, v81, v210);
					(((v211.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v214 = (((v165 as u64)) as *const u32).read_unaligned();
					v215 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v133, v81, v214);
					(((v215.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(0u32);
					v218 = (((v165 as u64)) as *const u32).read_unaligned();
					v219 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v133, v81, v218);
					(((v219.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(0u32);
					v222 = (((v165 as u64)) as *const u32).read_unaligned();
					v223 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v133, v81, v222);
					(((v223.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v226 = (((v165 as u64)) as *const u32).read_unaligned();
					v227 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v133, v81, v226);
					(((v227.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v230 = (((v165 as u64)) as *const u32).read_unaligned();
					v231 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v133, v81, v230);
					(((v231.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v234 = (((v165 as u64)) as *const u32).read_unaligned();
					v235 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v133, v81, v234);
					(((v235.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v238 = (((v165 as u64)) as *const u32).read_unaligned();
					v239 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v133, v81, v238);
					(((v239.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v242 = (((v165 as u64)) as *const u32).read_unaligned();
					v243 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v133, v81, v242);
					(((v243.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v246 = (((v165 as u64)) as *const u32).read_unaligned();
					v247 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v133, v81, v246);
					(((v247.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v250 = (((v165 as u64)) as *const u32).read_unaligned();
					v251 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v133, v81, v250);
					(((v251.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v254 = (((v165 as u64)) as *const u32).read_unaligned();
					v255 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v133, v81, v254);
					(((v255.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v258 = (((v165 as u64)) as *const u32).read_unaligned();
					v259 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v133, v81, v258);
					(((v259.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v262 = (((v165 as u64)) as *const u32).read_unaligned();
					v263 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v133, v81, v262);
					(((v263.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v266 = (((v165 as u64)) as *const u32).read_unaligned();
					v267 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v133, v81, v266);
					(((v267.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v270 = (((v165 as u64)) as *const u32).read_unaligned();
					v271 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v133, v81, v270);
					(((v271.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v274 = (((v165 as u64)) as *const u32).read_unaligned();
					v275 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v133, v81, v274);
					(((v275.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v278 = (((v165 as u64)) as *const u32).read_unaligned();
					v279 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v133, v81, v278);
					(((v279.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v282 = (((v165 as u64)) as *const u32).read_unaligned();
					v283 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v133, v81, v282);
					(((v283.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v286 = (((v165 as u64)) as *const u32).read_unaligned();
					v287 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v133, v81, v286);
					(((v287.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v290 = (((v165 as u64)) as *const u32).read_unaligned();
					v291 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v133, v81, v290);
					(((v291.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v294 = (((v165 as u64)) as *const u32).read_unaligned();
					v295 = if4efe24dd03617c6(cx, fp.wrapping_add(20480), v133, v81, v294);
					v296 = (((v165 as u64)) as *const u32).read_unaligned();
					v297 = i3a7cf7fd2e8ea61a(cx, fp.wrapping_add(20480), v133, v89, v296);
					v299 = (((v297.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i1a693f2f466c4341(cx, fp.wrapping_add(20480), v133, v295, v299);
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

/// `wv_end`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icb2deb2c43198994(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u32, a5: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v15: u32;
	let mut v25: u32;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v35: R<4>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v56: R<2>;
	let mut v58: u64;
	let mut v59: u32;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v76: u32;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v112: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v120: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v131: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v213: R<2>;
	'b5: {
		v2 = k;
		v15 = 0u32;
		v25 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v29 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v25 as u32), a3), splat(0u32 as u32))));
		v32 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v2, v29), 1);
		v33 = ie50afa1099bab5a1(cx, fp.wrapping_add(3584), v2, a0, v32, a4);
		v35 = add64(splat64(a0 as u64), cat_w(v33, R([vdupq_n_u32(0); 2])));
		v36 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v33), 1);
		v37 = ceq_r(v36, splat(6u32 as u32));
		v41 = ceq_r(orr_r(v37, ceq_r(v36, splat(8u32 as u32))), R([vdupq_n_u32(0); 2]));
		v42 = and_r(v2, v41);
		v43 = bic_r(v2, v42);
		v44 = any(&v43);
		if v44 {
			v46 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v43, v33), 1);
			v48 = ceq_r(v46, splat(8u32 as u32));
			v49 = and_r(v43, v48);
			v50 = bsl_r(v49, splat(4294967294u32 as u32), splat(4294967295u32 as u32));
			v51 = orr_r(v42, v49);
			v52 = bic_r(v43, v51);
			v53 = any(&v52);
			if v53 {
				'b8: {
					v58 = a0.wrapping_add(488u64);
					v59 = (((v58 as u64)) as *const u32).read_unaligned();
					v60 = mul_r(splat(4u32 as u32), v32);
					v61 = add_r(splat(v59 as u32), v60);
					v64 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v52, v61), 1);
					v65 = add_r(v64, splat(20u32 as u32));
					v68 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v52, v65), 1);
					v70 = ceq_r(v68, splat(0u32 as u32));
					v71 = and_r(v52, v70);
					v72 = bic_r(v52, v70);
					v73 = any(&v71);
					if v73 {
						v76 = (((v58 as u64)) as *const u32).read_unaligned();
						v77 = add_r(splat(v76 as u32), v60);
						v80 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v71, v77), 1);
						v81 = add_r(v80, splat(44u32 as u32));
						v84 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v71, v81), 1);
						v87 = v84;
						break 'b8;
					} else {
						v87 = splat(v15 as u32);
						break 'b8;
					}
				}
				'b13: {
					v88 = any(&v72);
					if v88 {
						'b14: {
							v90 = add_r(v33, splat(4u32 as u32));
							v93 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v72, v90), 1);
							v94 = ib9c49b678a185de4(cx, fp.wrapping_add(3584), v72, a1, v93);
							v95 = bsl_r(v72, v94, splat(4294967295u32 as u32));
							v96 = ceq_r(v95, splat(4294967295u32 as u32));
							v97 = v96;
							v98 = bic_r(v72, v97);
							v99 = any(&v98);
							if v99 {
								v112 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v95), splat(4u32 as u32))));
								v115 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v98, v112), 1);
								v117 = bsl_r(v98, ceq_r(v115, splat(4294967295u32 as u32)), v96);
								v120 = v117;
								break 'b14;
							} else {
								v120 = v96;
								break 'b14;
							}
						}
						v121 = v120;
						v122 = and_r(v72, v121);
						v123 = bsl_r(v122, splat(4294967293u32 as u32), v50);
						v124 = orr_r(v51, v122);
						v125 = bic_r(v72, v124);
						v126 = any(&v125);
						if v126 {
							v131 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v95), splat(4u32 as u32))));
							v134 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v125, v131), 1);
							v135 = bsl_r(v125, v134, v87);
							(v102, v103, v104, v105) = (v124, v135, v123, v95);
							break 'b13;
						} else {
							(v102, v103, v104, v105) = (v124, v87, v123, v95);
							break 'b13;
						}
					} else {
						(v102, v103, v104, v105) = (v51, v87, v50, splat(4294967295u32 as u32));
						break 'b13;
					}
				}
				v106 = bic_r(v52, v102);
				v107 = any(&v106);
				if v107 {
					v138 = ceq_r(v103, splat(4294967295u32 as u32));
					v139 = v138;
					v140 = bic_r(v106, v139);
					v144 = orr_r(v138, cne_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v103.0[r], vdupq_n_s32(-3)); r += 1; } R(_o) }), splat(a5 as u32)));
					v145 = and_r(v106, v144);
					v146 = bsl_r(v145, splat(4294967295u32 as u32), v104);
					v147 = orr_r(v102, v145);
					v148 = bic_r(v106, v147);
					v149 = any(&v148);
					if v149 {
						'b23: {
							v152 = cne_r(v105, splat(4294967295u32 as u32));
							v153 = v152;
							v154 = and_r(v148, v153);
							v155 = any(&v154);
							if v155 {
								v158 = add_r(v33, splat(12u32 as u32));
								v161 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v154, v158), 1);
								v164 = bsl_r(v154, cne_r(and_r(v161, splat(16777216u32 as u32)), splat(0u32 as u32)), v152);
								v167 = v164;
								break 'b23;
							} else {
								v167 = v152;
								break 'b23;
							}
						}
						'b28: {
							v168 = v167;
							v169 = and_r(v148, v168);
							v170 = any(&v169);
							if v170 {
								'b29: {
									v175 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v105), splat(7u32 as u32))));
									v178 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v169, v175), 1);
									v180 = ceq_r(v178, splat(4294967295u32 as u32));
									v181 = bic_r(v169, v180);
									v182 = any(&v181);
									if v182 {
										v193 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v178), splat(4u32 as u32))));
										v196 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v181, v193), 1);
										v197 = bsl_r(v181, v196, splat(4294967295u32 as u32));
										v200 = v197;
										break 'b29;
									} else {
										v200 = splat(4294967295u32 as u32);
										break 'b29;
									}
								}
								v201 = ceq_r(v200, splat(4294967295u32 as u32));
								v202 = v201;
								v203 = bic_r(v169, v202);
								v207 = orr_r(v201, cne_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v200.0[r], vdupq_n_s32(-3)); r += 1; } R(_o) }), splat(a5 as u32)));
								v208 = and_r(v169, v207);
								v209 = bsl_r(v208, splat(4294967292u32 as u32), v146);
								v210 = orr_r(v147, v208);
								(v185, v186) = (v210, v209);
								break 'b28;
							} else {
								(v185, v186) = (v147, v146);
								break 'b28;
							}
						}
						v187 = bic_r(v148, v185);
						v188 = any(&v187);
						if v188 {
							v213 = bsl_r(v187, and_r(v103, splat(7)), v186);
							v56 = v213;
							break 'b5;
						} else {
							v56 = v186;
							break 'b5;
						}
					} else {
						v56 = v146;
						break 'b5;
					}
				} else {
					v56 = v104;
					break 'b5;
				}
			} else {
				v56 = v50;
				break 'b5;
			}
		} else {
			v56 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v56;
}

/// `text_hex`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icb6c3d977d87e3a7(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v37: R<2>;
	let mut v44: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v48: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<4>;
	let mut v84: R<4>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v95: R<2>;
	'b4: {
		v4 = k;
		v16 = clt_r(a1, a2);
		v17 = v16;
		v18 = and_r(v4, v17);
		v21 = lda_u8_o(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 2]))), v18);
		v25 = and_r(v16, ceq_r(v21, splat((43i64 as i32) as u32)));
		v26 = and_r(v4, v25);
		v28 = bsl_r(v26, add_r(a1, splat(1u32 as u32)), a1);
		v30 = ceq_r(v28, a2);
		v31 = and_r(v4, v30);
		v32 = bic_r(v4, v31);
		v33 = any(&v32);
		if v33 {
			(v39, v40, v41, v42, v43) = (v32, v28, splat(4294967295u32 as u32), v31, splat64(0u64 as u64));
			'l3: loop {
				'b9: {
					v44 = any(&v39);
					if v44 {
						v54 = clt_r(v40, a2);
						v55 = and_r(v39, v54);
						v56 = any(&v55);
						if v56 {
							v61 = lda_u8(add64(a0, cat_w(v40, R([vdupq_n_u32(0); 2]))), v55);
							v62 = v61;
							v63 = sub_r(v62, splat(48u32 as u32));
							v65 = clt_r(v63, splat(10u32 as u32));
							v66 = bic_r(v55, v65);
							v68 = sub_r(orr_r(v62, splat(32u32 as u32)), splat(97u32 as u32));
							v70 = clt_r(v68, splat(6u32 as u32));
							v71 = bic_r(v66, v70);
							v74 = bsl_r(v66, bsl_r(v71, splat(16u32 as u32), add_r(v68, splat(10u32 as u32))), v63);
							v76 = ceq_r(v74, splat(16u32 as u32));
							v77 = and_r(v55, v76);
							v78 = bsl_r(v77, splat(4294967295u32 as u32), v41);
							v79 = orr_r(v42, v77);
							v80 = bic_r(v55, v79);
							v81 = mul64(v43, splat64(16u64 as u64));
							v84 = bsl_w(v80, add64(v81, cat_w(v74, R([vdupq_n_u32(0); 2]))), v43);
							v86 = lt64(splat64(4294967295u64 as u64), v84);
							v87 = and_r(v80, v86);
							v88 = bsl_r(v87, splat(4294967295u32 as u32), v78);
							v89 = orr_r(v79, v87);
							v90 = bic_r(v55, v89);
							v91 = any(&v90);
							if v91 {
								v95 = bsl_r(v90, add_r(v40, splat(1u32 as u32)), v40);
								(v39, v40, v41, v42, v43) = (v90, v95, v88, v89, v84);
								continue 'l3;
							} else {
								(v46, v47, v48) = (v89, v84, v88);
								break 'b9;
							}
						} else {
							(v46, v47, v48) = (v42, v43, v41);
							break 'b9;
						}
					} else {
						(v46, v47, v48) = (v42, v43, v41);
						break 'b9;
					}
				}
				v49 = bic_r(v32, v46);
				v51 = bsl_r(v49, (lo::<2, 4>(v47)), v48);
				v37 = v51;
				break 'b4;
			}
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v37;
}

/// `merge_place_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icb9115228ae1846a(cx: Cx) {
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
	i0ed481ae1c1a8bb0(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ch_is_test`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icb943c490b87b5d1(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<4>, a5: R<4>, a6: u64, a7: R<2>, a8: u32, a9: R<2>, a10: R<2>, a11: R<2>, a12: R<4>) -> R<2> {
	let mut v5: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v29: u32;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v202: u64;
	let mut v38: R<4>;
	let mut v203: u64;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v204: u64;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v61: R<4>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v68: R<2>;
	let mut v75: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v92: R<2>;
	let mut v93: R<4>;
	let mut v205: u64;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v121: R<2>;
	let mut v144: u32;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v157: u32;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v174: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v182: R<2>;
	let mut v175: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v192: R<2>;
	let mut v184: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v199: R<2>;
	let mut v193: R<2>;
	let mut v200: R<2>;
	'b5: {
		v5 = k;
		v19 = R([vdupq_n_u32(0); 2]);
		v20 = false;
		v26 = i0b8ba26b41236355(cx, fp.wrapping_add(12800), v5, a0, a6, a7, a8, a9);
		v27 = ib68a3ab15383f9ba(cx, fp.wrapping_add(12800), v5, a0, a6, a7, a8, a9);
		v29 = (((a1.wrapping_add(440u64) as u64)) as *const u32).read_unaligned();
		v32 = eq64(v26, splat64(((v29 as i64)) as u64));
		v33 = and_r(v5, v32);
		v34 = any(&v33);
		if v34 {
			v36 = i515d2953fe912b5e(cx, fp.wrapping_add(12800), v33, a0, a4, a5, a6, a7, a8, a9);
			v37 = fla((fp as u64).wrapping_add(10752), 4);
			v202 = (fp as u64).wrapping_add(10752);
			v38 = fla((fp as u64).wrapping_add(11008), 4);
			v203 = (fp as u64).wrapping_add(11008);
			v39 = i32755d3f3ab1eb3c(cx, fp.wrapping_add(12800), v33, splat64(a0 as u64), splat64(a1 as u64), a2, a3, a4, a5, splat64(a6 as u64), a7, splat(a8 as u32), a9, v36, v202, v203);
			v41 = ceq_r(v39, R([vdupq_n_u32(0); 2]));
			v42 = and_r(v33, v41);
			v43 = bic_r(v33, v42);
			v44 = any(&v43);
			if v44 {
				v52 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v53 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v54 = fla((fp as u64).wrapping_add(11264), 4);
				v204 = (fp as u64).wrapping_add(11264);
				v55 = i048a3ebcdac70fcf(cx, fp.wrapping_add(12800), v43, splat64(a1 as u64), v27, v36, v52, v53, v204);
				v57 = bsl_r(v43, cne_r(v55, splat(4294967295u32 as u32)), splat(if false { u32::MAX } else { 0 }));
				v58 = orr_r(v42, v43);
				(v47, v48) = (v58, v57);
				break 'b5;
			} else {
				(v47, v48) = (v42, splat(if false { u32::MAX } else { 0 }));
				break 'b5;
			}
		} else {
			(v47, v48) = (v19, splat(if v20 { u32::MAX } else { 0 }));
			break 'b5;
		}
	}
	'b9: {
		v49 = bic_r(v5, v47);
		v50 = any(&v49);
		if v50 {
			v61 = fla((fp as u64).wrapping_add(11008), 4);
			{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v49, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v63 = fla((fp as u64).wrapping_add(11264), 4);
			v64 = i515d2953fe912b5e(cx, fp.wrapping_add(12800), v49, a0, a4, a5, a6, a7, a8, a9);
			{ let v = v64; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v49, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			(v70, v71, v72, v73, v74) = (v49, v48, v47, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
			'l8: loop {
				'b14: {
					v75 = any(&v70);
					if v75 {
						v84 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						v85 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						v87 = clt_r(v84, v85);
						v88 = and_r(v70, v87);
						v89 = any(&v88);
						if v89 {
							'b21: {
								v92 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v93 = fla((fp as u64).wrapping_add(11520), 4);
								v205 = (fp as u64).wrapping_add(11520);
								v94 = i5d85693c4aa9d98f(cx, fp.wrapping_add(12800), v88, splat64(a0 as u64), splat64(a1 as u64), a4, a5, splat64(a6 as u64), a7, splat(a8 as u32), a9, v92, v205);
								v95 = ceq_r(v94, splat(0u32 as u32));
								v98 = orr_r(v95, ceq_r(v94, splat(254u32 as u32)));
								v99 = and_r(v88, v98);
								v100 = bsl_r(v99, splat(if false { u32::MAX } else { 0 }), v71);
								v101 = orr_r(v72, v99);
								v102 = bic_r(v88, v101);
								v103 = any(&v102);
								if v103 {
									'b24: {
										v106 = ceq_r(v94, splat(1u32 as u32));
										v107 = v106;
										v108 = and_r(v102, v107);
										v109 = any(&v108);
										if v109 {
											v115 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
											v116 = ibf9ea962ff9eab33(cx, fp.wrapping_add(12800), v108, a1, a2, a3, v115);
											v118 = bsl_r(v108, ceq_r(v116, splat(4294967295u32 as u32)), v106);
											v121 = v118;
											break 'b24;
										} else {
											v121 = v106;
											break 'b24;
										}
									}
									v122 = v121;
									v123 = and_r(v102, v122);
									v124 = bsl_r(v123, splat(if true { u32::MAX } else { 0 }), v73);
									v126 = ceq_r(v94, splat(6u32 as u32));
									v127 = and_r(v102, v126);
									v128 = bsl_r(v127, splat(if true { u32::MAX } else { 0 }), v74);
									(v112, v113) = (v124, v128);
									break 'b21;
								} else {
									(v112, v113) = (v73, v74);
									break 'b21;
								}
							}
							if v103 {
								v130 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								{ let v = add_r(v130, splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v102, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								(v70, v71, v72, v73, v74) = (v102, v100, v101, v112, v113);
								continue 'l8;
							} else {
								(v77, v78, v79, v80) = (v101, v112, v100, v113);
								break 'b14;
							}
						} else {
							(v77, v78, v79, v80) = (v72, v73, v71, v74);
							break 'b14;
						}
					} else {
						(v77, v78, v79, v80) = (v72, v73, v71, v74);
						break 'b14;
					}
				}
				v81 = bic_r(v49, v77);
				v82 = any(&v81);
				if v82 {
					v135 = v78;
					v136 = and_r(v81, v135);
					v137 = bsl_r(v136, splat(if false { u32::MAX } else { 0 }), v79);
					v138 = orr_r(v77, v136);
					v139 = bic_r(v81, v138);
					v140 = any(&v139);
					if v140 {
						v144 = (((a1.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
						v147 = eq64(v26, splat64(((v144 as i64)) as u64));
						v148 = and_r(v139, v147);
						v150 = bsl_r(v148, ceq_r(v80, R([vdupq_n_u32(0); 2])), v137);
						v151 = orr_r(v138, v148);
						v152 = bic_r(v139, v151);
						v153 = any(&v152);
						if v153 {
							'b33: {
								v157 = (((a1.wrapping_add(432u64) as u64)) as *const u32).read_unaligned();
								v159 = eq64(v26, splat64(((v157 as i64)) as u64));
								v160 = v159;
								v161 = bic_r(v152, v160);
								v162 = any(&v161);
								if v162 {
									'b36: {
										v165 = ceq_r(a10, R([vdupq_n_u32(0); 2]));
										v166 = and_r(v80, v165);
										v168 = and_r(v166, ceq_r(a11, R([vdupq_n_u32(0); 2])));
										v169 = v168;
										v170 = bic_r(v161, v169);
										v171 = any(&v170);
										if v171 {
											'b39: {
												v177 = v165;
												v178 = and_r(v170, v177);
												v179 = any(&v178);
												if v179 {
													'b40: {
														v186 = eq64(v27, a12);
														v187 = v186;
														v188 = bic_r(v178, v187);
														v189 = any(&v188);
														if v189 {
															v195 = i9c8344472b49570b(cx, fp.wrapping_add(12800), v188, a0, a6, a7, a8, v27);
															v196 = bsl_r(v188, v195, v186);
															v199 = v196;
															break 'b40;
														} else {
															v199 = v186;
															break 'b40;
														}
													}
													v200 = bsl_r(v178, v199, v165);
													v192 = v200;
													break 'b39;
												} else {
													v192 = v165;
													break 'b39;
												}
											}
											v193 = bsl_r(v170, v192, v168);
											v182 = v193;
											break 'b36;
										} else {
											v182 = v168;
											break 'b36;
										}
									}
									v184 = bsl_r(v161, ceq_r(v182, R([vdupq_n_u32(0); 2])), v159);
									v174 = v184;
									break 'b33;
								} else {
									v174 = v159;
									break 'b33;
								}
							}
							v175 = bsl_r(v152, v174, v150);
							v68 = v175;
							break 'b9;
						} else {
							v68 = v150;
							break 'b9;
						}
					} else {
						v68 = v137;
						break 'b9;
					}
				} else {
					v68 = v79;
					break 'b9;
				}
			}
		} else {
			v68 = v48;
			break 'b9;
		}
	}
	return v68;
}

/// `runs_set`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icba0895d6a00802d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<4>) {
	let mut v0: R<2>;
	let mut v11: R<2>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v34: bool;
	let mut v40: R<4>;
	'b3: {
		v0 = k;
		v11 = add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2));
		v14 = ldg_u64_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v11), 1);
		v15 = add_r(splat(376u32 as u32), a2);
		v18 = ldg_u8_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v15), 1);
		v21 = cne_r(v18, splat(0u32 as u32));
		v22 = and_r(v0, v21);
		v23 = bic_r(v0, v21);
		v24 = any(&v22);
		if v24 {
			sta_u64_o(add64(splat64(a0 as u64), add64(v14, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 2])))), v22, a3);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v34 = any(&v23);
	if v34 {
		v40 = add64(splat64(a0 as u64), add64(v14, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 2]))));
		sta_u32_o(v40, v23, (lo::<2, 4>(a3)));
		return ;
	} else {
		return ;
	}
}

/// `wave_semi_count_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icba86c28d6bf8907(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v11: R<2>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v61: R<4>;
	let mut v62: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v75: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v96: u64;
	let mut v97: u32;
	let mut v98: u64;
	let mut v100: u32;
	let mut v101: u64;
	let mut v103: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v108: u64;
	let mut v109: u64;
	let mut v110: u64;
	let mut v113: R<4>;
	let mut v114: u64;
	let mut v118: R<2>;
	let mut v123: u32;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v136: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: u32;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v150: u32;
	let mut v151: u64;
	let mut v153: u32;
	let mut v154: u64;
	let mut v155: u32;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v159: R<2>;
	let mut v161: u32;
	let mut v165: R<2>;
	let mut v167: R<4>;
	v11 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (fp as u64).wrapping_add(7936);
	v58 = (fp as u64).wrapping_add(41984);
	ifda0216f638d56dc(cx, fp.wrapping_add(25088), v11, v57.wrapping_sub(v58));
	v61 = fla((fp as u64).wrapping_add(7936), 176);
	v62 = (l64(v61)[first(&v11) & 7] as u64);
	core::ptr::copy((v62 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v64 = ic2c17aa8155b9af3(cx, fp.wrapping_add(25088), v11, a27);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v68 = ib9bd12cf59c960a7(cx, fp.wrapping_add(25088), v11, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v55) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v85 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v86 = (v85 != 0u32);
			if v86 {
				v93 = v86;
				break 'b5;
			} else {
				v90 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v91 = (v90 != 0u32);
				v93 = v91;
				break 'b5;
			}
		}
		if v93 {
			return ;
		} else {
			v96 = v72.wrapping_add(24u64);
			v97 = (((v96 as u64)) as *const u32).read_unaligned();
			v98 = if4efe24dd03617c6(cx, fp.wrapping_add(25088), v11, v57, v97);
			v100 = (((v72.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v101 = if4efe24dd03617c6(cx, fp.wrapping_add(25088), v11, v57, v100);
			v103 = (((v75.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v105 = (((v75.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v107 = (((v72.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
			v108 = if4efe24dd03617c6(cx, fp.wrapping_add(25088), v11, v57, v107);
			v109 = (fp as u64).wrapping_add(19712);
			v110 = (fp as u64).wrapping_add(28672);
			id5cf771a2a6cc491(cx, fp.wrapping_add(25088), v11, v72, v98, v101, 8u32, v103, v105, v108, v109.wrapping_sub(v110));
			v113 = fla((fp as u64).wrapping_add(19712), 56);
			v114 = (l64(v113)[first(&v11) & 7] as u64);
			core::ptr::copy((v114 as u64) as *const u8, (v109 as u64) as *mut u8, 56);
			v118 = add_r(splat(a27.wrapping_sub(v68).wrapping_mul(8u32) as u32), a28);
			v123 = (((v82.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v125 = cge_r(v118, splat(v123 as u32));
			v126 = and_r(v11, v125);
			v127 = bic_r(v11, v126);
			v128 = any(&v127);
			if v128 {
				v131 = (((v72.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v132 = if4efe24dd03617c6(cx, fp.wrapping_add(25088), v127, v57, v131);
				v134 = (((v72.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v135 = if4efe24dd03617c6(cx, fp.wrapping_add(25088), v127, v57, v134);
				v136 = v72.wrapping_add(20u64);
				v137 = (((v136 as u64)) as *const u32).read_unaligned();
				v138 = if4efe24dd03617c6(cx, fp.wrapping_add(25088), v127, v57, v137);
				v139 = (((v75 as u64)) as *const u32).read_unaligned();
				v140 = ia250d02919931a0e(cx, fp.wrapping_add(25088), v127, splat64(v132 as u64), v138, v135, v118, v139, 3u32);
				v142 = ceq_r(v140, splat(4294967295u32 as u32));
				v143 = and_r(v127, v142);
				v144 = orr_r(v126, v143);
				v145 = bic_r(v127, v144);
				v146 = any(&v145);
				if v146 {
					v150 = (((v72.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v151 = if4efe24dd03617c6(cx, fp.wrapping_add(25088), v145, v57, v150);
					v153 = (((v72.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v154 = if4efe24dd03617c6(cx, fp.wrapping_add(25088), v145, v57, v153);
					v155 = (((v136 as u64)) as *const u32).read_unaligned();
					v156 = if4efe24dd03617c6(cx, fp.wrapping_add(25088), v145, v57, v155);
					v157 = (((v96 as u64)) as *const u32).read_unaligned();
					v158 = if4efe24dd03617c6(cx, fp.wrapping_add(25088), v145, v57, v157);
					v159 = i40a240b11125925e(cx, fp.wrapping_add(25088), v145, splat64(v57 as u64), v132, splat64(v151 as u64), v154, v156, v158, v109, v135, v118, v140, 3u32);
					v161 = (((v135.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v165 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v161 as u32), v118), splat(3u32 as u32))));
					v167 = add64(splat64(v135 as u64), cat_w(v165, R([vdupq_n_u32(0); 2])));
					stg_u32_o((0u64.wrapping_add((v135 as u64))) as *mut u8, v165, 1, v145, orr_r(splat(805306368u32 as u32), v159));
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

/// `sk_sat_mul`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icbb9f74aa9893f90(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>) -> R<4> {
	let mut v2: R<2>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v9: R<4>;
	let mut v10: R<4>;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<4>;
	let mut v37: R<4>;
	'b3: {
		v2 = k;
		v7 = shr64(a0, (32u64 as u32) % 64);
		v8 = and_r(a0, splat64(4294967295u64 as u64));
		v9 = shr64(a1, (32u64 as u32) % 64);
		v10 = and_r(a1, splat64(4294967295u64 as u64));
		v11 = ne64(v7, splat64(0u64 as u64));
		v14 = and_r(v11, ne64(v9, splat64(0u64 as u64)));
		v15 = and_r(v2, v14);
		v16 = bic_r(v2, v15);
		v17 = any(&v16);
		if v17 {
			v19 = mul64(v7, v10);
			v21 = add64(v19, mul64(v8, v9));
			v23 = lt64(splat64(4294967295u64 as u64), v21);
			v24 = and_r(v16, v23);
			v25 = orr_r(v15, v24);
			v26 = bic_r(v16, v25);
			v27 = mul64(v8, v10);
			v29 = add64(v27, shl64(v21, (32u64 as u32) % 64));
			v31 = lt64(v29, v27);
			v32 = bic_r(v26, v31);
			v34 = bsl_w(v26, bsl_w(v32, v29, splat64(18446744073709551615u64 as u64)), splat64(18446744073709551615u64 as u64));
			v37 = v34;
			break 'b3;
		} else {
			v37 = splat64(18446744073709551615u64 as u64);
			break 'b3;
		}
	}
	return v37;
}

/// `keys_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icbc0058ac61f02f4(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64) {
	let mut v2: R<2>;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u32;
	let mut v25: bool;
	let mut v27: u32;
	let mut v28: bool;
	let mut v29: u32;
	let mut v37: u32;
	let mut v38: bool;
	let mut v31: u32;
	let mut v34: u32;
	let mut v39: bool;
	let mut v43: bool;
	let mut v44: u32;
	let mut v51: u32;
	let mut v52: bool;
	let mut v53: bool;
	let mut v45: bool;
	let mut v69: bool;
	let mut v107: u32;
	let mut v90: u32;
	let mut v104: u32;
	let mut v55: u32;
	let mut v65: bool;
	let mut v119: u32;
	let mut v60: u8;
	let mut v62: bool;
	let mut v63: bool;
	let mut v109: u32;
	let mut v110: u32;
	let mut v73: u32;
	let mut v87: bool;
	let mut v115: u32;
	let mut v144: u32;
	let mut v76: bool;
	let mut v88: u32;
	let mut v125: u32;
	let mut v128: u32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v146: u32;
	let mut v81: bool;
	let mut v141: u32;
	let mut v142: bool;
	let mut v178: u32;
	let mut v130: u32;
	let mut v157: u32;
	let mut v158: bool;
	let mut v161: bool;
	let mut v179: u32;
	let mut v180: R<4>;
	let mut v181: R<4>;
	let mut v165: u32;
	let mut v166: u32;
	let mut v168: u32;
	'b4: {
		v2 = k;
		v20 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v22 = (((v20.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v24 = (((v20.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v25 = (0u32 < v24);
		if v25 {
			(v27, v28, v29) = (0u32, false, 0u32);
			'l3: loop {
				'b9: {
					v31 = 64u32.wrapping_add(v27.wrapping_mul(16u32));
					v34 = (((v20.wrapping_add(((v31 as u64))) as u64)) as *const u32).read_unaligned();
					if ((v34 != 8u32)) {
						(v43, v44) = (v28, v29);
						break 'b9;
					} else {
						'b16: {
							v51 = (((v20.wrapping_add(((v31.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							v52 = (v51 == v22);
							v53 = (0u32 < v51);
							if v53 {
								v69 = v52;
								break 'b16;
							} else {
								v69 = v53;
								break 'b16;
							}
						}
						'b29: {
							if v69 {
								v55 = 0u32;
								'l28: loop {
									v60 = (((v20.wrapping_add(((v31.wrapping_add(8u32).wrapping_add(v55) as u64))) as u64)) as *const u8).read_unaligned();
									v62 = (((v60 as u32)) == v55);
									v63 = any(&v2);
									if v63 {
										v73 = v55.wrapping_add(1u32);
										if v63 {
											'b54: {
												v76 = (v73 < v51);
												if v76 {
													v81 = v62;
													break 'b54;
												} else {
													v81 = v76;
													break 'b54;
												}
											}
											if v81 {
												v55 = v73;
												continue 'l28;
											} else {
												v65 = v62;
												break 'b29;
											}
										} else {
											v65 = v62;
											break 'b29;
										}
									} else {
										v65 = v62;
										break 'b29;
									}
								}
							} else {
								v65 = v52;
								break 'b29;
							}
						}
						'b42: {
							if v28 {
								v87 = v28;
								break 'b42;
							} else {
								v87 = v65;
								break 'b42;
							}
						}
						v88 = v29.wrapping_add(1u32);
						(v43, v44) = (v87, v88);
						break 'b9;
					}
				}
				v45 = any(&v2);
				if v45 {
					v90 = v27.wrapping_add(1u32);
					if v45 {
						if ((v90 < v24)) {
							(v27, v28, v29) = (v90, v43, v44);
							continue 'l3;
						} else {
							(v37, v38) = (v44, v43);
							break 'b4;
						}
					} else {
						(v37, v38) = (v44, v43);
						break 'b4;
					}
				} else {
					(v37, v38) = (v44, v43);
					break 'b4;
				}
			}
		} else {
			(v37, v38) = (0u32, false);
			break 'b4;
		}
	}
	v39 = any(&v2);
	if v39 {
		'b19: {
			if ((v22 <= 8u32)) {
				if ((!v38)) {
					v104 = v37.wrapping_add(1u32);
					v107 = v104;
					break 'b19;
				} else {
					v107 = v37;
					break 'b19;
				}
			} else {
				v107 = v37;
				break 'b19;
			}
		}
		'b32: {
			if v39 {
				if v25 {
					(v109, v110) = (0u32, v107);
					'l37: loop {
						'b50: {
							v115 = (((v20.wrapping_add(((64u32.wrapping_add(v109.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
							if ((((v115 & 1u32)) != 0u32)) {
								v125 = v110.wrapping_add(1u32);
								v128 = v125;
								break 'b50;
							} else {
								v128 = v110;
								break 'b50;
							}
						}
						if v39 {
							v130 = v109.wrapping_add(1u32);
							if v39 {
								if ((v130 < v24)) {
									(v109, v110) = (v130, v128);
									continue 'l37;
								} else {
									v119 = v128;
									break 'b32;
								}
							} else {
								v119 = v128;
								break 'b32;
							}
						} else {
							v119 = v128;
							break 'b32;
						}
					}
				} else {
					v119 = v107;
					break 'b32;
				}
			} else {
				v119 = v107;
				break 'b32;
			}
		}
		'b47: {
			if v39 {
				if v25 {
					(v138, v139) = (0u32, 0u32);
					'l51: loop {
						'b64: {
							v141 = (((v20.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v142 = (v141 != 0u32);
							if v142 {
								v157 = (((v20.wrapping_add(((64u32.wrapping_add(v138.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
								v158 = (v157 == 32u32);
								v161 = v158;
								break 'b64;
							} else {
								v161 = v142;
								break 'b64;
							}
						}
						'b69: {
							if v161 {
								v165 = 1u32;
								break 'b69;
							} else {
								v165 = 0u32;
								break 'b69;
							}
						}
						v166 = v139.wrapping_add(v165);
						if v39 {
							v168 = v138.wrapping_add(1u32);
							if v39 {
								if ((v168 < v24)) {
									(v138, v139) = (v168, v166);
									continue 'l51;
								} else {
									v144 = v166;
									break 'b47;
								}
							} else {
								v144 = v166;
								break 'b47;
							}
						} else {
							v144 = v166;
							break 'b47;
						}
					}
				} else {
					v144 = 0u32;
					break 'b47;
				}
			} else {
				v144 = 0u32;
				break 'b47;
			}
		}
		'b59: {
			v146 = (((v20.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			if ((v146 == 3u32)) {
				v178 = v22;
				break 'b59;
			} else {
				v178 = 0u32;
				break 'b59;
			}
		}
		v179 = v144.wrapping_add(v178);
		v180 = fla((fp as u64).wrapping_add(9728), 20);
		v181 = add64(splat64(a1 as u64), v180);
		stj_u32(v2, splat(v119 as u32), |j| (((fp as u64).wrapping_add(9728).wrapping_add((a1 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 20)) as *mut u8);
		stj_u32(v2, splat(v107 as u32), |j| (((fp as u64).wrapping_add(9728).wrapping_add((a1 as u64)).wrapping_add(4u64)).wrapping_add(j as u64 * 20)) as *mut u8);
		stj_u32(v2, splat(v179 as u32), |j| (((fp as u64).wrapping_add(9728).wrapping_add((a1 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 20)) as *mut u8);
		stj_u32(v2, splat(v144 as u32), |j| (((fp as u64).wrapping_add(9728).wrapping_add((a1 as u64)).wrapping_add(12u64)).wrapping_add(j as u64 * 20)) as *mut u8);
		stj_u32(v2, splat(v37 as u32), |j| (((fp as u64).wrapping_add(9728).wrapping_add((a1 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 20)) as *mut u8);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_seal_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icbd0de194e5b9011(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<4>;
	let mut v48: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
	let mut v128: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(37376);
	ifda0216f638d56dc(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 7] as u64);
	core::ptr::copy((v48 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v40 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v53, v59);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v42)) {
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v53, v103);
							if v105 {
								v128 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v128 as u64) as *mut u8, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v53, v81, v134);
						if v54 {
							v137 = v74.wrapping_add(1u32);
							if v54 {
								if ((v137 < v42)) {
									v74 = v137;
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}


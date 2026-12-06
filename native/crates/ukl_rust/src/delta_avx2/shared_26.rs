//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `enc_pick`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i535d78371f887d89(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v11: u64;
	let mut v12: bool;
	let mut v14: u64;
	let mut v15: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: i64;
	let mut v22: u64;
	let mut v24: u64;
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
	let mut v43: u64;
	let mut v44: u64;
	let mut v45: u64;
	let mut v48: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v53: u64;
	let mut v56: u64;
	let mut v61: u64;
	let mut v62: u64;
	let mut v63: u32;
	let mut v65: u64;
	let mut v66: u64;
	let mut v67: u32;
	let mut v69: u64;
	let mut v70: u32;
	let mut v75: u64;
	let mut v76: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u64;
	let mut v85: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u32;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u32;
	let mut v97: u64;
	let mut v98: u64;
	let mut v99: u32;
	let mut v101: u64;
	let mut v102: u64;
	let mut v104: u64;
	let mut v105: u64;
	let mut v107: u64;
	let mut v110: u64;
	let mut v111: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u32;
	let mut v124: u64;
	let mut v125: u64;
	let mut v126: i64;
	let mut v128: u64;
	let mut v129: u64;
	let mut v130: i64;
	let mut v132: u64;
	let mut v133: u64;
	let mut v134: i64;
	let mut v136: u64;
	let mut v137: u64;
	let mut v139: u64;
	let mut v144: u64;
	let mut v145: u64;
	let mut v146: u32;
	let mut v148: u64;
	let mut v149: u64;
	let mut v151: u64;
	v1 = k;
	v9 = (fp as u64).wrapping_add(0);
	core::ptr::copy((a0 as u64) as *const u8, (v9 as u64) as *mut u8, 248);
	v11 = (fp as u64).wrapping_add(88);
	v12 = ((((v11 as u64)) as *const u8).read_unaligned() != 0);
	if v12 {
		v14 = v9.wrapping_add(96u64);
		v15 = (fp as u64).wrapping_add(12800);
		core::ptr::copy((v14 as u64) as *const u8, (v15 as u64) as *mut u8, 64);
		return ;
	} else {
		'b5: {
			v18 = (fp as u64).wrapping_add(7936);
			v19 = (fp as u64).wrapping_add(84);
			v20 = (((v19 as u64)) as *const u32).read_unaligned();
			v21 = (((v9 as u64)) as *const i64).read_unaligned();
			v22 = (fp as u64).wrapping_add(9984);
			i5d1adebf2919b2fd(cx, fp.wrapping_add(14848), v1, v20, v21);
			v24 = (fp as u64).wrapping_add(17408);
			core::ptr::copy((v24 as u64) as *const u8, (v18 as u64) as *mut u8, 64);
			v27 = (fp as u64).wrapping_add(200);
			v28 = (((v27 as u64)) as *const u64).read_unaligned();
			v29 = (fp as u64).wrapping_add(208);
			v30 = (((v29 as u64)) as *const u64).read_unaligned();
			v31 = v28.wrapping_add(v30);
			v32 = (fp as u64).wrapping_add(216);
			v33 = (((v32 as u64)) as *const u64).read_unaligned();
			v34 = (fp as u64).wrapping_add(224);
			v35 = (((v34 as u64)) as *const u64).read_unaligned();
			v36 = v33.wrapping_add(v35);
			v37 = (fp as u64).wrapping_add(192);
			v38 = (((v37 as u64)) as *const u64).read_unaligned();
			if ((v31 < v38)) {
				v43 = v31;
				break 'b5;
			} else {
				v43 = v38;
				break 'b5;
			}
		}
		'b8: {
			v44 = (fp as u64).wrapping_add(232);
			v45 = (((v44 as u64)) as *const u64).read_unaligned();
			if ((v45 < v43)) {
				v48 = (((v44 as u64)) as *const u64).read_unaligned();
				v51 = v48;
				break 'b8;
			} else {
				v51 = v43;
				break 'b8;
			}
		}
		'b13: {
			v52 = (fp as u64).wrapping_add(240);
			v53 = (((v52 as u64)) as *const u64).read_unaligned();
			if ((v53 == v36)) {
				v56 = (((v52 as u64)) as *const u64).read_unaligned();
				if ((v56 < v51)) {
					(((v18 as u64)) as *mut u32).write_unaligned(4u32);
					v61 = (fp as u64).wrapping_add(7940);
					v62 = (fp as u64).wrapping_add(168);
					v63 = (((v62 as u64)) as *const u32).read_unaligned();
					(((v61 as u64)) as *mut u32).write_unaligned(v63);
					v65 = (fp as u64).wrapping_add(7944);
					v66 = (fp as u64).wrapping_add(172);
					v67 = (((v66 as u64)) as *const u32).read_unaligned();
					(((v65 as u64)) as *mut u32).write_unaligned(v67);
					v69 = (fp as u64).wrapping_add(7948);
					v70 = (((v19 as u64)) as *const u32).read_unaligned();
					(((v69 as u64)) as *mut u32).write_unaligned(v70.wrapping_add(128u32).wrapping_sub(1u32).wrapping_shr(7u32 as u32));
					v75 = (fp as u64).wrapping_add(7984);
					v76 = (((v32 as u64)) as *const u64).read_unaligned();
					(((v75 as u64)) as *mut u64).write_unaligned(v76);
					v78 = (fp as u64).wrapping_add(7992);
					v79 = (((v34 as u64)) as *const u64).read_unaligned();
					(((v78 as u64)) as *mut u64).write_unaligned(v79);
					v81 = (fp as u64).wrapping_add(12800);
					core::ptr::copy((v18 as u64) as *const u8, (v81 as u64) as *mut u8, 64);
					return ;
				} else {
					break 'b13;
				}
			} else {
				break 'b13;
			}
		}
		v85 = (((v52 as u64)) as *const u64).read_unaligned();
		if ((v85 == v31)) {
			(((v18 as u64)) as *mut u32).write_unaligned(2u32);
			v89 = (fp as u64).wrapping_add(7940);
			v90 = (fp as u64).wrapping_add(160);
			v91 = (((v90 as u64)) as *const u32).read_unaligned();
			(((v89 as u64)) as *mut u32).write_unaligned(v91);
			v93 = (fp as u64).wrapping_add(7944);
			v94 = (fp as u64).wrapping_add(164);
			v95 = (((v94 as u64)) as *const u32).read_unaligned();
			(((v93 as u64)) as *mut u32).write_unaligned(v95);
			v97 = (fp as u64).wrapping_add(7948);
			v98 = (fp as u64).wrapping_add(80);
			v99 = (((v98 as u64)) as *const u32).read_unaligned();
			(((v97 as u64)) as *mut u32).write_unaligned(v99);
			v101 = (fp as u64).wrapping_add(7984);
			v102 = (((v27 as u64)) as *const u64).read_unaligned();
			(((v101 as u64)) as *mut u64).write_unaligned(v102);
			v104 = (fp as u64).wrapping_add(7992);
			v105 = (((v29 as u64)) as *const u64).read_unaligned();
			(((v104 as u64)) as *mut u64).write_unaligned(v105);
			v107 = (fp as u64).wrapping_add(12800);
			core::ptr::copy((v18 as u64) as *const u8, (v107 as u64) as *mut u8, 64);
			return ;
		} else {
			'b20: {
				v110 = (((v52 as u64)) as *const u64).read_unaligned();
				v111 = (((v44 as u64)) as *const u64).read_unaligned();
				if ((v110 == v111)) {
					v114 = (((v44 as u64)) as *const u64).read_unaligned();
					v115 = (((v37 as u64)) as *const u64).read_unaligned();
					if ((v114 < v115)) {
						(((v18 as u64)) as *mut u32).write_unaligned(3u32);
						v120 = (fp as u64).wrapping_add(7940);
						v121 = (fp as u64).wrapping_add(176);
						v122 = (((v121 as u64)) as *const u32).read_unaligned();
						(((v120 as u64)) as *mut u32).write_unaligned(v122);
						v124 = (fp as u64).wrapping_add(7960);
						v125 = (fp as u64).wrapping_add(24);
						v126 = (((v125 as u64)) as *const i64).read_unaligned();
						(((v124 as u64)) as *mut i64).write_unaligned(v126);
						v128 = (fp as u64).wrapping_add(7968);
						v129 = (fp as u64).wrapping_add(32);
						v130 = (((v129 as u64)) as *const i64).read_unaligned();
						(((v128 as u64)) as *mut i64).write_unaligned(v130);
						v132 = (fp as u64).wrapping_add(7976);
						v133 = (fp as u64).wrapping_add(184);
						v134 = (((v133 as u64)) as *const i64).read_unaligned();
						(((v132 as u64)) as *mut i64).write_unaligned(v134);
						v136 = (fp as u64).wrapping_add(7984);
						v137 = (((v44 as u64)) as *const u64).read_unaligned();
						(((v136 as u64)) as *mut u64).write_unaligned(v137);
						v139 = (fp as u64).wrapping_add(12800);
						core::ptr::copy((v18 as u64) as *const u8, (v139 as u64) as *mut u8, 64);
						return ;
					} else {
						break 'b20;
					}
				} else {
					break 'b20;
				}
			}
			(((v18 as u64)) as *mut u32).write_unaligned(1u32);
			v144 = (fp as u64).wrapping_add(7940);
			v145 = (fp as u64).wrapping_add(160);
			v146 = (((v145 as u64)) as *const u32).read_unaligned();
			(((v144 as u64)) as *mut u32).write_unaligned(v146);
			v148 = (fp as u64).wrapping_add(7984);
			v149 = (((v37 as u64)) as *const u64).read_unaligned();
			(((v148 as u64)) as *mut u64).write_unaligned(v149);
			v151 = (fp as u64).wrapping_add(12800);
			core::ptr::copy((v18 as u64) as *const u8, (v151 as u64) as *mut u8, 64);
			return ;
		}
	}
}

/// `keys_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i538abe46fb2bd718(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) {
	let mut v4: R<1>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: u32;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v34: R<1>;
	let mut v48: R<2>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v73: R<1>;
	let mut v74: u32;
	let mut v75: R<1>;
	let mut v71: R<1>;
	let mut v127: R<1>;
	let mut v128: u32;
	let mut v76: bool;
	let mut v129: bool;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v166: R<1>;
	let mut v167: u32;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v78: R<1>;
	let mut v118: u32;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v168: bool;
	let mut v103: R<1>;
	let mut v106: R<2>;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v80: R<1>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v87: R<2>;
	let mut v88: R<1>;
	let mut v152: R<2>;
	let mut v153: R<1>;
	let mut v156: R<2>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v137: R<2>;
	let mut v138: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v115: u32;
	let mut v163: u32;
	let mut v179: R<2>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v170: R<2>;
	let mut v221: R<1>;
	let mut v222: u32;
	let mut v193: R<2>;
	let mut v194: R<1>;
	let mut v199: R<2>;
	let mut v200: R<1>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<1>;
	let mut v210: R<1>;
	let mut v212: R<1>;
	let mut v223: bool;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v218: u32;
	let mut v245: R<2>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v225: R<2>;
	let mut v226: R<1>;
	let mut v227: R<2>;
	let mut v229: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v236: R<2>;
	let mut v254: R<2>;
	let mut v259: R<1>;
	let mut v261: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v272: u32;
	v4 = k;
	v19 = fla((fp as u64).wrapping_add(6912), 216);
	stj_u32(v4, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(6912)).wrapping_add(j as u64 * 216)) as *mut u8);
	v21 = add64(a0, splat64(184u64 as u64));
	v22 = lda_u64(v21, v4);
	v24 = lda_u32_o(add64(v22, splat64(0u64 as u64)), v4);
	v25 = lda_u64(v21, v4);
	v27 = lda_u32_o(add64(v25, splat64(24u64 as u64)), v4);
	(v29, v30, v31) = (v4, 0u32, splat(if false { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v32 = any(&v29);
			if v32 {
				v43 = clt_r(splat(v30 as u32), v27);
				v44 = and_r(v29, v43);
				v45 = any(&v44);
				if v45 {
					'b12: {
						v48 = lda_u64(v21, v44);
						v53 = lda_u32(add64(v48, splat64(((64u32.wrapping_add(v30.wrapping_mul(16u32)) as u64)) as u64)), v44);
						v55 = cne_r(v53, splat(8u32 as u32));
						v56 = and_r(v44, v55);
						v57 = bic_r(v44, v56);
						v58 = any(&v57);
						if v58 {
							v61 = lda_u64(v21, v57);
							v62 = add64(v19, splat64(56u64 as u64));
							v63 = ld_u32(((fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
							v67 = i187881cd80cec5c6(cx, fp.wrapping_add(23040), v57, v61, v30, add64(v62, mul64(cat_w(v63, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64))));
							v68 = ceq_r(v67, v24);
							(v73, v74, v75) = (v57, 0u32, v68);
							'l11: loop {
								'b24: {
									v76 = any(&v73);
									if v76 {
										v98 = and_r(clt_r(splat(v74 as u32), v67), v75);
										v99 = and_r(v73, v98);
										v100 = any(&v99);
										if v100 {
											v103 = ld_u32(((fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
											v106 = add64(v62, mul64(cat_w(v103, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
											v110 = lda_u32(add64(v106, splat64((((v74 as u64)).wrapping_mul(4u64)) as u64)), v99);
											v112 = bsl_r(v99, ceq_r(v110, splat(v74 as u32)), v75);
											if v100 {
												v115 = v74.wrapping_add(1u32);
												(v73, v74, v75) = (v99, v115, v112);
												continue 'l11;
											} else {
												v78 = v112;
												break 'b24;
											}
										} else {
											v78 = v75;
											break 'b24;
										}
									} else {
										v78 = v75;
										break 'b24;
									}
								}
								v80 = bsl_r(v57, orr_r(v31, v78), v31);
								v81 = add64(v19, splat64(36u64 as u64));
								v82 = ld_u32(((fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
								sta_u32(add64(v81, mul64(cat_w(v82, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v57, splat(8u32 as u32));
								v87 = add64(v19, splat64(16u64 as u64));
								v88 = ld_u32(((fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
								stj_u32(v57, add_r(v88, splat(1u32 as u32)), |j| (((fp as u64).wrapping_add(6912)).wrapping_add(j as u64 * 216)) as *mut u8);
								sta_u32(add64(v87, mul64(cat_w(v88, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v57, v67);
								v71 = v80;
								break 'b12;
							}
						} else {
							v71 = v31;
							break 'b12;
						}
					}
					if v45 {
						v118 = v30.wrapping_add(1u32);
						(v29, v30, v31) = (v44, v118, v71);
						continue 'l1;
					} else {
						v34 = v71;
						break 'b6;
					}
				} else {
					v34 = v31;
					break 'b6;
				}
			} else {
				v34 = v31;
				break 'b6;
			}
		}
		'b14: {
			v35 = cle_r(v24, splat(8u32 as u32));
			v38 = and_r(v35, ceq_r(v34, R([vdupq_n_u32(0); 1])));
			v39 = and_r(v4, v38);
			v40 = any(&v39);
			if v40 {
				(v127, v128) = (v39, 0u32);
				'l13: loop {
					'b27: {
						v129 = any(&v127);
						if v129 {
							v147 = clt_r(splat(v128 as u32), v24);
							v148 = and_r(v127, v147);
							v149 = any(&v148);
							if v149 {
								v152 = add64(v19, splat64(56u64 as u64));
								v153 = ld_u32(((fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
								v156 = add64(v152, mul64(cat_w(v153, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
								sta_u32(add64(v156, splat64((((v128 as u64)).wrapping_mul(4u64)) as u64)), v148, splat(v128 as u32));
								if v149 {
									v163 = v128.wrapping_add(1u32);
									(v127, v128) = (v148, v163);
									continue 'l13;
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
					v131 = add64(v19, splat64(36u64 as u64));
					v132 = ld_u32(((fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
					sta_u32_o(add64(v131, mul64(cat_w(v132, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v39, splat(8u32 as u32));
					v137 = add64(v19, splat64(16u64 as u64));
					v138 = ld_u32(((fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
					stj_u32(v39, add_r(v138, splat(1u32 as u32)), |j| (((fp as u64).wrapping_add(6912)).wrapping_add(j as u64 * 216)) as *mut u8);
					sta_u32_o(add64(v137, mul64(cat_w(v138, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v39, v24);
					break 'b14;
				}
			} else {
				break 'b14;
			}
		}
		v123 = fla((fp as u64).wrapping_add(6916), 216);
		v124 = ld_u32(((fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
		stj_u32(v4, v124, |j| (((fp as u64).wrapping_add(6916)).wrapping_add(j as u64 * 216)) as *mut u8);
		(v166, v167) = (v4, 0u32);
		'l21: loop {
			'b36: {
				v168 = any(&v166);
				if v168 {
					v174 = clt_r(splat(v167 as u32), v27);
					v175 = and_r(v166, v174);
					v176 = any(&v175);
					if v176 {
						'b40: {
							v179 = lda_u64(v21, v175);
							v184 = lda_u32(add64(v179, splat64(((64u32.wrapping_add(v167.wrapping_mul(16u32)) as u64)) as u64)), v175);
							v187 = ceq_r(and_r(v184, splat(1u32 as u32)), splat(0u32 as u32));
							v188 = and_r(v175, v187);
							v189 = bic_r(v175, v188);
							v190 = any(&v189);
							if v190 {
								v193 = add64(v19, splat64(36u64 as u64));
								v194 = ld_u32(((fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
								sta_u32(add64(v193, mul64(cat_w(v194, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v189, v184);
								v199 = add64(v19, splat64(16u64 as u64));
								v200 = ld_u32(((fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
								v203 = add64(v199, mul64(cat_w(v200, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
								v204 = lda_u64(v21, v189);
								v205 = add64(v19, splat64(56u64 as u64));
								v206 = ld_u32(((fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
								v210 = i187881cd80cec5c6(cx, fp.wrapping_add(23040), v189, v204, v167, add64(v205, mul64(cat_w(v206, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64))));
								sta_u32(v203, v189, v210);
								v212 = ld_u32(((fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
								stj_u32(v189, add_r(v212, splat(1u32 as u32)), |j| (((fp as u64).wrapping_add(6912)).wrapping_add(j as u64 * 216)) as *mut u8);
								break 'b40;
							} else {
								break 'b40;
							}
						}
						if v176 {
							v218 = v167.wrapping_add(1u32);
							(v166, v167) = (v175, v218);
							continue 'l21;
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
			v170 = fla((fp as u64).wrapping_add(6924), 216);
			stj_u32(v4, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(6924)).wrapping_add(j as u64 * 216)) as *mut u8);
			(v221, v222) = (v4, 0u32);
			'l39: loop {
				'b47: {
					v223 = any(&v221);
					if v223 {
						v240 = clt_r(splat(v222 as u32), v27);
						v241 = and_r(v221, v240);
						v242 = any(&v241);
						if v242 {
							'b50: {
								v245 = lda_u64(v21, v241);
								v247 = lda_u32(add64(v245, splat64(12u64 as u64)), v241);
								v248 = cne_r(v247, splat(0u32 as u32));
								v249 = v248;
								v250 = and_r(v241, v249);
								v251 = any(&v250);
								if v251 {
									v254 = lda_u64(v21, v250);
									v259 = lda_u32(add64(v254, splat64(((64u32.wrapping_add(v222.wrapping_mul(16u32)) as u64)) as u64)), v250);
									v261 = bsl_r(v250, ceq_r(v259, splat(32u32 as u32)), v248);
									v264 = v261;
									break 'b50;
								} else {
									v264 = v248;
									break 'b50;
								}
							}
							v265 = v264;
							v266 = bic_r(v241, v265);
							v267 = bsl_r(v266, splat(0u32 as u32), splat(1u32 as u32));
							v268 = ld_u32(((fp as u64).wrapping_add(6924)) as *const u8, iota(0), 216);
							stj_u32(v241, add_r(v268, v267), |j| (((fp as u64).wrapping_add(6924)).wrapping_add(j as u64 * 216)) as *mut u8);
							if v242 {
								v272 = v222.wrapping_add(1u32);
								(v221, v222) = (v241, v272);
								continue 'l39;
							} else {
								break 'b47;
							}
						} else {
							break 'b47;
						}
					} else {
						break 'b47;
					}
				}
				v225 = fla((fp as u64).wrapping_add(6920), 216);
				v226 = ld_u32(((fp as u64).wrapping_add(6924)) as *const u8, iota(0), 216);
				v227 = lda_u64(v21, v4);
				v229 = lda_u32_o(add64(v227, splat64(12u64 as u64)), v4);
				v231 = ceq_r(v229, splat(3u32 as u32));
				v232 = bic_r(v4, v231);
				stj_u32(v4, add_r(v226, bsl_r(v232, splat(0u32 as u32), v24)), |j| (((fp as u64).wrapping_add(6920)).wrapping_add(j as u64 * 216)) as *mut u8);
				v236 = fla((fp as u64).wrapping_add(15872), 216);
				cpyb((fp as u64).wrapping_add(15872), (fp as u64).wrapping_add(6912), &v4, 216);
				return ;
			}
		}
	}
}

/// `house_clear_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i538efb1ace1c894c(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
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
	i2a65e354c8445799(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = i6012ca756c0c0636(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `xt_full`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i538f249b6dafc4d0(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<1>, a5: u64, a6: R<1>, a7: R<1>, a8: R<1>, a9: R<1>, a10: R<1>, a11: R<1>) {
	let mut v0: R<1>;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	v0 = k;
	v25 = (fp as u64).wrapping_add(9984);
	core::ptr::copy((a0 as u64) as *const u8, (v25 as u64) as *mut u8, 176);
	v27 = v25.wrapping_add(208u64);
	core::ptr::copy((a5 as u64) as *const u8, (v27 as u64) as *mut u8, 56);
	v29 = fla((fp as u64).wrapping_add(19456), 288);
	v30 = add64(v29, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(19456).wrapping_add(0u64), iota(0), 288), [(v25.wrapping_add(0u64) as u64); 8], &v0, 176);
	cpy(at((fp as u64).wrapping_add(19456).wrapping_add(208u64), iota(0), 288), [(v27 as u64); 8], &v0, 56);
	stj_u64(v0, splat64(a1 as u64), |j| (((fp as u64).wrapping_add(19456).wrapping_add(176u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u64(v0, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(19456).wrapping_add(184u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u64(v0, splat64(a3 as u64), |j| (((fp as u64).wrapping_add(19456).wrapping_add(192u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, a4, |j| (((fp as u64).wrapping_add(19456).wrapping_add(200u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, a6, |j| (((fp as u64).wrapping_add(19456).wrapping_add(264u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, a7, |j| (((fp as u64).wrapping_add(19456).wrapping_add(268u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, a8, |j| (((fp as u64).wrapping_add(19456).wrapping_add(272u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, a9, |j| (((fp as u64).wrapping_add(19456).wrapping_add(276u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, a10, |j| (((fp as u64).wrapping_add(19456).wrapping_add(280u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v0, a11, |j| (((fp as u64).wrapping_add(19456).wrapping_add(284u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	return ;
}

/// `pcol_whole`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i539199b3b841de67(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> i64 {
	let mut v3: R<1>;
	let mut v8: u32;
	let mut v10: i64;
	let mut v23: i64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v18: i64;
	let mut v21: i64;
	'b3: {
		v3 = k;
		v8 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v10 = if0d75ac059785aa6(cx, fp.wrapping_add(1536), v3, a0.wrapping_add(8u64), a1);
		if ((v8 == 0u32)) {
			v23 = v10;
			break 'b3;
		} else {
			v14 = (v10 as u64);
			v16 = v14.wrapping_shl(((v8 as u64)) as u32);
			v18 = if0d75ac059785aa6(cx, fp.wrapping_add(1536), v3, a0.wrapping_add(72u64), a1);
			v21 = (((v16 | ((v18 as u64)))) as i64);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `wave_filter_count_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53c1a804dbb6be1b(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	i2a65e354c8445799(cx, fp.wrapping_add(20480), v7);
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
				v65 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v57, v63);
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
								v140 = i3da52405010071fc(cx, fp.wrapping_add(28672), v108, v136, v139);
								v142 = (((v140.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = v142;
								break 'b25;
							} else {
								v145 = v42;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v130, splat(0u32 as u32), splat(v145 as u32)))[first(&v57) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v57, v85, v147);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v57);
		return ;
	} else {
		return ;
	}
}

/// `wv_rwalk`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53c90f4db233d460(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: bool, a3: R<2>, a4: R<1>, a5: bool) -> R<1> {
	let mut v3: R<1>;
	let mut v17: u32;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v71: R<1>;
	let mut v73: R<2>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v121: R<1>;
	let mut v124: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v129: R<2>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<2>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v351: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: bool;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v376: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: R<1>;
	let mut v385: R<1>;
	let mut v386: R<2>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v373: R<1>;
	let mut v374: bool;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	let mut v394: bool;
	let mut v453: R<2>;
	let mut v455: R<2>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<2>;
	let mut v461: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: bool;
	let mut v178: R<2>;
	let mut v179: u64;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v165: R<1>;
	let mut v166: R<2>;
	let mut v167: R<1>;
	let mut v168: R<2>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: bool;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v473: R<2>;
	let mut v474: R<1>;
	let mut v480: R<1>;
	let mut v481: R<2>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: bool;
	let mut v187: R<2>;
	let mut v191: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<1>;
	let mut v202: R<1>;
	let mut v209: R<1>;
	let mut v212: R<1>;
	let mut v215: R<1>;
	let mut v409: R<2>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: bool;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v494: R<2>;
	let mut v495: u64;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: bool;
	let mut v502: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: u64;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v417: R<1>;
	let mut v524: R<2>;
	let mut v528: R<2>;
	let mut v503: R<2>;
	let mut v505: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v521: bool;
	let mut v225: R<2>;
	let mut v229: R<2>;
	let mut v420: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: bool;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: bool;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v234: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v429: R<2>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v553: u64;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v557: bool;
	let mut v548: R<1>;
	let mut v549: bool;
	let mut v241: bool;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v443: R<1>;
	let mut v444: bool;
	let mut v561: R<2>;
	let mut v565: R<2>;
	let mut v633: R<2>;
	let mut v634: R<1>;
	let mut v635: R<1>;
	let mut v636: R<1>;
	let mut v637: bool;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v450: R<1>;
	let mut v569: R<1>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v640: R<1>;
	let mut v641: bool;
	let mut v644: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v576: bool;
	let mut v647: R<2>;
	let mut v648: u64;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v652: bool;
	let mut v645: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v265: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v588: bool;
	let mut v578: R<1>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v656: R<2>;
	let mut v660: R<2>;
	let mut v672: bool;
	let mut v272: R<1>;
	let mut v274: R<1>;
	let mut v277: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v334: R<1>;
	let mut v337: R<1>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v593: R<1>;
	let mut v594: R<1>;
	let mut v595: bool;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v583: R<1>;
	let mut v664: R<1>;
	let mut v665: R<1>;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: bool;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v278: R<1>;
	let mut v280: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v598: R<1>;
	let mut v600: R<1>;
	let mut v603: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: bool;
	let mut v677: R<1>;
	let mut v678: bool;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: bool;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v608: bool;
	let mut v693: R<1>;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v751: R<1>;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v754: bool;
	let mut v302: R<2>;
	let mut v303: R<1>;
	let mut v305: R<1>;
	let mut v308: R<1>;
	let mut v324: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: bool;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: bool;
	let mut v621: R<1>;
	let mut v624: R<1>;
	let mut v617: R<1>;
	let mut v618: bool;
	let mut v702: R<1>;
	let mut v704: R<1>;
	let mut v707: R<1>;
	let mut v761: bool;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v630: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: bool;
	let mut v768: R<1>;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v773: bool;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v712: R<1>;
	let mut v714: R<1>;
	let mut v717: R<1>;
	let mut v776: R<2>;
	let mut v777: u64;
	let mut v779: R<1>;
	let mut v780: R<1>;
	let mut v781: bool;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v766: bool;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v722: bool;
	let mut v785: R<2>;
	let mut v789: R<2>;
	let mut v797: R<1>;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v811: R<1>;
	let mut v800: R<1>;
	let mut v801: R<1>;
	let mut v802: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v812: bool;
	let mut v803: R<1>;
	let mut v804: bool;
	let mut v735: R<1>;
	let mut v738: R<1>;
	let mut v731: R<1>;
	let mut v732: bool;
	let mut v819: R<1>;
	let mut v820: R<1>;
	let mut v821: bool;
	let mut v941: R<1>;
	let mut v942: u32;
	let mut v943: R<1>;
	let mut v944: R<1>;
	let mut v945: R<1>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v742: R<1>;
	let mut v744: R<1>;
	let mut v824: R<2>;
	let mut v825: R<2>;
	let mut v826: u64;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v830: bool;
	let mut v814: R<1>;
	let mut v815: R<1>;
	let mut v816: R<1>;
	let mut v946: bool;
	let mut v834: R<2>;
	let mut v838: R<2>;
	let mut v955: R<1>;
	let mut v956: R<1>;
	let mut v957: bool;
	let mut v948: R<1>;
	let mut v949: R<1>;
	let mut v950: R<1>;
	let mut v843: R<1>;
	let mut v844: R<1>;
	let mut v845: R<1>;
	let mut v847: R<1>;
	let mut v848: u32;
	let mut v849: R<1>;
	let mut v850: R<1>;
	let mut v851: R<1>;
	let mut v961: R<1>;
	let mut v962: R<1>;
	let mut v963: bool;
	let mut v951: R<1>;
	let mut v952: R<1>;
	let mut v852: bool;
	let mut v967: R<1>;
	let mut v861: R<1>;
	let mut v862: R<1>;
	let mut v863: bool;
	let mut v854: R<1>;
	let mut v855: R<1>;
	let mut v856: R<1>;
	let mut v970: R<1>;
	let mut v971: R<1>;
	let mut v972: R<1>;
	let mut v973: R<1>;
	let mut v974: bool;
	let mut v867: R<1>;
	let mut v868: R<1>;
	let mut v869: bool;
	let mut v857: R<1>;
	let mut v858: R<1>;
	let mut v976: R<1>;
	let mut v977: R<1>;
	let mut v980: R<1>;
	let mut v873: R<1>;
	let mut v981: R<1>;
	let mut v982: R<1>;
	let mut v983: bool;
	let mut v876: R<1>;
	let mut v877: R<1>;
	let mut v879: R<1>;
	let mut v880: R<1>;
	let mut v881: R<1>;
	let mut v882: bool;
	let mut v985: R<1>;
	let mut v987: R<1>;
	let mut v990: R<1>;
	let mut v884: R<1>;
	let mut v886: R<1>;
	let mut v889: R<1>;
	let mut v991: R<1>;
	let mut v992: R<1>;
	let mut v993: bool;
	let mut v890: R<1>;
	let mut v891: R<1>;
	let mut v892: bool;
	let mut v995: R<1>;
	let mut v997: R<1>;
	let mut v1000: R<1>;
	let mut v894: R<1>;
	let mut v896: R<1>;
	let mut v899: R<1>;
	let mut v1001: R<1>;
	let mut v1002: R<1>;
	let mut v1003: R<1>;
	let mut v1004: R<1>;
	let mut v1005: bool;
	let mut v900: R<1>;
	let mut v901: R<1>;
	let mut v902: bool;
	let mut v1007: R<1>;
	let mut v1008: R<1>;
	let mut v1011: R<1>;
	let mut v1012: R<1>;
	let mut v1013: R<1>;
	let mut v904: R<1>;
	let mut v906: R<1>;
	let mut v909: R<1>;
	let mut v1018: R<1>;
	let mut v1021: R<1>;
	let mut v1014: R<1>;
	let mut v1015: bool;
	let mut v910: R<1>;
	let mut v911: R<1>;
	let mut v912: R<1>;
	let mut v913: R<1>;
	let mut v914: bool;
	let mut v1022: R<1>;
	let mut v1023: R<1>;
	let mut v1024: R<1>;
	let mut v1025: R<1>;
	let mut v1027: u32;
	let mut v916: R<1>;
	let mut v917: R<1>;
	let mut v920: R<1>;
	let mut v921: R<1>;
	let mut v922: R<1>;
	let mut v927: R<1>;
	let mut v930: R<1>;
	let mut v923: R<1>;
	let mut v924: bool;
	let mut v931: R<1>;
	let mut v932: R<1>;
	let mut v933: R<1>;
	let mut v934: R<1>;
	let mut v936: u32;
	'b3: {
		v3 = k;
		v17 = 0u32;
		v33 = add64(a0, splat64(184u64 as u64));
		v34 = lda_u64(v33, v3);
		v35 = add64(a0, splat64(176u64 as u64));
		v36 = lda_u64(v35, v3);
		v40 = lda_u32_o(add64(v36, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
		v41 = idebbd5fad8a1e61e(cx, fp.wrapping_add(38400), v3, v34, v40);
		if a5 {
			v43 = lda_u64(v35, v3);
			v47 = lda_u32_o(add64(v43, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
			v48 = sub_r(v47, splat(1u32 as u32));
			v51 = v48;
			break 'b3;
		} else {
			v51 = splat(4294967295u32 as u32);
			break 'b3;
		}
	}
	'b8: {
		v53 = ceq_r(v41, splat(4294967295u32 as u32));
		v54 = and_r(v3, v53);
		v55 = bic_r(v3, v54);
		v56 = any(&v55);
		if v56 {
			'b11: {
				v58 = lda_u64(v35, v55);
				v60 = cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]));
				v62 = lda_u32_o(add64(v58, v60), v55);
				v66 = cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v62.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), splat(2u32 as u32));
				v67 = and_r(v55, v66);
				v68 = any(&v67);
				if v68 {
					'b14: {
						v73 = lda_u64(v35, v67);
						v75 = lda_u32_o(add64(v73, v60), v67);
						v77 = and_r(R([{ let r = 0usize; vshlq_u32(v75.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32));
						v78 = add64(a0, splat64(192u64 as u64));
						v79 = lda_u64(v78, v67);
						v80 = lda_u64(v78, v67);
						v81 = add64(a0, splat64(200u64 as u64));
						v82 = lda_u32(v81, v67);
						v84 = lda_u32_o(add64(v80, splat64(324u64 as u64)), v67);
						v91 = lda_u32_o(add64(v79, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v84, v82), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v67);
						v93 = id914289ca06ebaed(cx, fp.wrapping_add(38400), v67, a0, v41, v77, v91);
						v94 = lda_u64(v33, v67);
						v95 = add64(a0, splat64(208u64 as u64));
						v96 = ic5bb0c19ce7e1e72(cx, fp.wrapping_add(38400), v67, v94, v95, v41);
						v98 = ceq_r(v93, splat(4294967295u32 as u32));
						v99 = and_r(v67, v98);
						v100 = any(&v99);
						if v100 {
							'b17: {
								v110 = cne_r(v96, splat(4294967295u32 as u32));
								v111 = and_r(v99, v110);
								v112 = bic_r(v99, v110);
								v113 = any(&v111);
								if v113 {
									v121 = i86459246263ca104(cx, fp.wrapping_add(38400), v111, a0, a1, v96, a2, a3, a4, splat(0u32 as u32));
									v124 = v121;
									break 'b17;
								} else {
									v124 = splat(v17 as u32);
									break 'b17;
								}
							}
							v126 = bsl_r(v99, bsl_r(v112, splat(0u32 as u32), v124), splat(0u32 as u32));
							v127 = orr_r(v54, v99);
							(v116, v117) = (v127, v126);
							break 'b14;
						} else {
							(v116, v117) = (v54, splat(0u32 as u32));
							break 'b14;
						}
					}
					v118 = bic_r(v67, v116);
					v119 = any(&v118);
					if v119 {
						v129 = lda_u64(v35, v118);
						v131 = lda_u32_o(add64(v129, v60), v118);
						v134 = ceq_r(and_r(R([{ let r = 0usize; vshlq_u32(v131.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), splat(4u32 as u32));
						v135 = lda_u64(v33, v118);
						v142 = lda_u32_o(add64(v135, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v41), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v118);
						v143 = ceq_r(v142, splat(4294967295u32 as u32));
						v145 = and_r(v134, v143);
						v146 = and_r(v118, v145);
						v147 = bsl_r(v146, splat(0u32 as u32), v117);
						v148 = orr_r(v116, v146);
						v149 = bic_r(v118, v148);
						v150 = any(&v149);
						if v150 {
							'b34: {
								v153 = v134;
								v154 = and_r(v149, v153);
								v155 = bic_r(v149, v153);
								v156 = any(&v154);
								if v156 {
									v159 = v143;
									v160 = bic_r(v154, v159);
									v161 = any(&v160);
									if v161 {
										'b48: {
											v178 = fla((fp as u64).wrapping_add(44288), 80);
											v179 = (l64(a0)[first(&v160) & 7] as u64);
											v181 = eq64(a0, splat64(v179 as u64));
											v182 = bic_r(v160, v181);
											v183 = any(&v182);
											if v183 {
												icf935a467d784e4e(cx, fp.wrapping_add(47616), v160, a0, v142);
												v187 = fla((fp as u64).wrapping_add(56320), 80);
												cpyb((fp as u64).wrapping_add(44288), (fp as u64).wrapping_add(56320), &v160, 80);
												break 'b48;
											} else {
												i835d92126de305a2(cx, fp.wrapping_add(47616), v160, v179, v142);
												v191 = fla((fp as u64).wrapping_add(56320), 80);
												cpyb((fp as u64).wrapping_add(44288), (fp as u64).wrapping_add(56320), &v160, 80);
												break 'b48;
											}
										}
										v195 = ld_u32(((fp as u64).wrapping_add(44288).wrapping_add(48u64)) as *const u8, iota(0), 80);
										v196 = bsl_r(v160, v195, splat(0u32 as u32));
										v164 = v196;
										break 'b34;
									} else {
										v164 = splat(0u32 as u32);
										break 'b34;
									}
								} else {
									v164 = splat(v17 as u32);
									break 'b34;
								}
							}
							'b49: {
								v165 = bsl_r(v155, splat(0u32 as u32), v164);
								v166 = lda_u64(v33, v149);
								v167 = ic5bb0c19ce7e1e72(cx, fp.wrapping_add(38400), v149, v166, v95, v41);
								v168 = lda_u64(v35, v149);
								v170 = lda_u32_o(add64(v168, v60), v149);
								v173 = ceq_r(and_r(R([{ let r = 0usize; vshlq_u32(v170.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), splat(3u32 as u32));
								v174 = v173;
								v175 = and_r(v149, v174);
								v176 = any(&v175);
								if v176 {
									v198 = lda_u64(v78, v175);
									v199 = lda_u64(v78, v175);
									v200 = lda_u32(v81, v175);
									v202 = lda_u32_o(add64(v199, splat64(324u64 as u64)), v175);
									v209 = lda_u32_o(add64(v198, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v202, v200), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v175);
									v212 = bsl_r(v175, R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v209.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), v173);
									v215 = v212;
									break 'b49;
								} else {
									v215 = v173;
									break 'b49;
								}
							}
							'b61: {
								v216 = fla((fp as u64).wrapping_add(13056), 376);
								v217 = fla((fp as u64).wrapping_add(25088), 376);
								v218 = (l64(a0)[first(&v149) & 7] as u64);
								v220 = eq64(a0, splat64(v218 as u64));
								v221 = bic_r(v149, v220);
								v222 = any(&v221);
								if v222 {
									ia4193164940ac6f4(cx, fp.wrapping_add(38400), v149, a0, a1, v41, v93);
									v225 = fla((fp as u64).wrapping_add(73728), 376);
									cpyb((fp as u64).wrapping_add(25088), (fp as u64).wrapping_add(73728), &v149, 376);
									break 'b61;
								} else {
									i48d920056c6c7e6e(cx, fp.wrapping_add(38400), v149, v218, a1, v41, v93);
									v229 = fla((fp as u64).wrapping_add(73728), 376);
									cpyb((fp as u64).wrapping_add(25088), (fp as u64).wrapping_add(73728), &v149, 376);
									break 'b61;
								}
							}
							cpyb((fp as u64).wrapping_add(13056), (fp as u64).wrapping_add(25088), &v149, 376);
							if176a0f15ff43131(cx, fp.wrapping_add(38400), v149, a0, v216, a1, v41, v167);
							v234 = i85851599ef373591(cx, fp.wrapping_add(38400), v149, v216);
							(v236, v237, v238, v239, v240) = (v149, v234, v148, splat(0u32 as u32), v147);
							'l67: loop {
								'b84: {
									v241 = any(&v236);
									if v241 {
										v250 = cne_r(v237, splat(4294967295u32 as u32));
										v251 = and_r(v236, v250);
										v252 = any(&v251);
										if v252 {
											'b100: {
												v255 = and_r(v251, v153);
												v256 = any(&v255);
												if v256 {
													'b109: {
														v259 = cge_r(v237, v165);
														v260 = v259;
														v261 = bic_r(v255, v260);
														v262 = any(&v261);
														if v262 {
															v272 = ibc7810f9b3373e81(cx, fp.wrapping_add(38400), v261, a0, v142, v237);
															v274 = bsl_r(v261, ceq_r(v272, R([vdupq_n_u32(0); 1])), v259);
															v277 = v274;
															break 'b109;
														} else {
															v277 = v259;
															break 'b109;
														}
													}
													v278 = bsl_r(v255, v277, v134);
													v265 = v278;
													break 'b100;
												} else {
													v265 = v134;
													break 'b100;
												}
											}
											'b120: {
												v266 = v265;
												v267 = and_r(v251, v266);
												v268 = bic_r(v251, v267);
												v269 = bic_r(v268, v238);
												v270 = any(&v269);
												if v270 {
													v280 = i0b08fd56f32ce2b3(cx, fp.wrapping_add(49152), v269, a0, a1, v41, v93, v237, splat(4294967295u32 as u32));
													v282 = ceq_r(v280, R([vdupq_n_u32(0); 1]));
													v283 = and_r(v269, v282);
													v284 = orr_r(v267, v283);
													v285 = bic_r(v269, v284);
													v286 = bic_r(v285, v238);
													v287 = any(&v286);
													if v287 {
														'b135: {
															v296 = cne_r(v167, splat(4294967295u32 as u32));
															v297 = v296;
															v298 = and_r(v286, v297);
															v299 = any(&v298);
															if v299 {
																v302 = lda_u64(v33, v298);
																v303 = ic18c0f9399bd2dd3(cx, fp.wrapping_add(38400), v298, a0, v302, v95, v41, v167, v93, v237, v215);
																v305 = bsl_r(v298, ceq_r(v303, R([vdupq_n_u32(0); 1])), v296);
																v308 = v305;
																break 'b135;
															} else {
																v308 = v296;
																break 'b135;
															}
														}
														v309 = v308;
														v310 = and_r(v286, v309);
														v311 = orr_r(v284, v310);
														v312 = bic_r(v286, v311);
														v313 = bic_r(v312, v238);
														v314 = any(&v313);
														if v314 {
															v316 = i44f4fc019d0296fd(cx, fp.wrapping_add(38400), v313, a0, a1, v237, splat((1i64 as i32) as u32), a3, a4, v239);
															v317 = bsl_r(v313, v316, v239);
															if a2 {
																v320 = bsl_r(v313, v316, v240);
																v321 = orr_r(v238, v313);
																(v290, v291, v292) = (v321, v317, v320);
																break 'b120;
															} else {
																(v290, v291, v292) = (v238, v317, v240);
																break 'b120;
															}
														} else {
															(v290, v291, v292) = (v238, v239, v240);
															break 'b120;
														}
													} else {
														(v290, v291, v292) = (v238, v239, v240);
														break 'b120;
													}
												} else {
													(v290, v291, v292) = (v238, v239, v240);
													break 'b120;
												}
											}
											v293 = bic_r(v251, v290);
											v294 = any(&v293);
											if v294 {
												v324 = i85851599ef373591(cx, fp.wrapping_add(38400), v293, v216);
												(v236, v237, v238, v239, v240) = (v293, v324, v290, v291, v292);
												continue 'l67;
											} else {
												(v243, v244, v245) = (v290, v291, v292);
												break 'b84;
											}
										} else {
											(v243, v244, v245) = (v238, v239, v240);
											break 'b84;
										}
									} else {
										(v243, v244, v245) = (v238, v239, v240);
										break 'b84;
									}
								}
								v246 = bic_r(v149, v243);
								v247 = any(&v246);
								if v247 {
									'b112: {
										v328 = cne_r(v167, splat(4294967295u32 as u32));
										v329 = and_r(v246, v328);
										v330 = bic_r(v246, v328);
										v331 = any(&v329);
										if v331 {
											v334 = i86459246263ca104(cx, fp.wrapping_add(38400), v329, a0, a1, v167, a2, a3, a4, v244);
											v337 = v334;
											break 'b112;
										} else {
											v337 = splat(v17 as u32);
											break 'b112;
										}
									}
									v339 = bsl_r(v246, bsl_r(v330, v244, v337), v245);
									v340 = orr_r(v243, v246);
									(v103, v104, v105) = (v340, v339, v244);
									break 'b11;
								} else {
									(v103, v104, v105) = (v243, v245, v244);
									break 'b11;
								}
							}
						} else {
							(v103, v104, v105) = (v148, v147, splat(0u32 as u32));
							break 'b11;
						}
					} else {
						(v103, v104, v105) = (v116, v117, splat(0u32 as u32));
						break 'b11;
					}
				} else {
					(v103, v104, v105) = (v54, splat(0u32 as u32), splat(0u32 as u32));
					break 'b11;
				}
			}
			v106 = bic_r(v55, v103);
			v107 = any(&v106);
			if v107 {
				'b26: {
					v342 = lda_u64(v33, v106);
					v343 = add64(a0, splat64(208u64 as u64));
					v344 = i06eb4fff08c6e271(cx, fp.wrapping_add(38400), v106, v342, v343, v41);
					v346 = cne_r(v344, splat(4294967295u32 as u32));
					v347 = and_r(v106, v346);
					v348 = any(&v347);
					if v348 {
						v351 = fla((fp as u64).wrapping_add(38400), 56);
						cpy(at((fp as u64).wrapping_add(38400), iota(0), 56), l64(v343), &v347, 56);
						v353 = fla((fp as u64).wrapping_add(38408), 56);
						v354 = ld_u64(((fp as u64).wrapping_add(38408)) as *const u8, iota(0), 56);
						v359 = lda_u32_o(add64(v354, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v344)), R([vdupq_n_u32(0); 1]))), v347);
						v360 = i2173fd8670a20b58(cx, fp.wrapping_add(38400), v347, v343, v344);
						v362 = cge_r(v359, v360);
						v363 = and_r(v347, v362);
						v364 = bsl_r(v363, splat(0u32 as u32), v104);
						v365 = orr_r(v103, v363);
						v366 = bic_r(v347, v365);
						v367 = any(&v366);
						if v367 {
							v376 = fla((fp as u64).wrapping_add(44032), 56);
							cpy(at((fp as u64).wrapping_add(44032), iota(0), 56), l64(v343), &v366, 56);
							v378 = ld_u64(((fp as u64).wrapping_add(44032)) as *const u8, iota(0), 56);
							v379 = fla((fp as u64).wrapping_add(44064), 56);
							v380 = ld_u32(((fp as u64).wrapping_add(44064)) as *const u8, iota(0), 56);
							v385 = lda_u32_o(add64(v378, mul64(cat_w(add_r(v380, v344), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v366);
							v386 = i1a9b9e697edaab4d(cx, fp.wrapping_add(46592), v366, a0, v385);
							(v389, v390, v391, v392, v393) = (v366, v359, v365, v105, v364);
							'l29: loop {
								'b45: {
									v394 = any(&v389);
									if v394 {
										v404 = clt_r(v390, v360);
										v405 = and_r(v389, v404);
										v406 = any(&v405);
										if v406 {
											'b57: {
												v409 = i7078b09201ec8cd3(cx, fp.wrapping_add(38400), v405, a0);
												v411 = ne64(v409, splat64(0u64 as u64));
												v412 = and_r(v405, v411);
												v413 = any(&v412);
												if v413 {
													{ let mut b = bits(&v412); if b != 0 { let a = l64(add64(v409, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
													break 'b57;
												} else {
													break 'b57;
												}
											}
											'b70: {
												v420 = ibc41101360a03590(cx, fp.wrapping_add(38400), v405, a0, a1, v386, v390);
												v422 = ceq_r(v420, R([vdupq_n_u32(0); 1]));
												v423 = and_r(v405, v422);
												v424 = bic_r(v405, v423);
												v425 = bic_r(v424, v391);
												v426 = any(&v425);
												if v426 {
													v429 = lda_u64(add64(v386, splat64(600u64 as u64)), v425);
													v435 = lda_u32(add64(v386, add64(v429, cat_w(mul_r(splat(4u32 as u32), v390), R([vdupq_n_u32(0); 1])))), v425);
													v436 = i44f4fc019d0296fd(cx, fp.wrapping_add(38400), v425, a0, a1, v390, v435, a3, a4, v392);
													v437 = bsl_r(v425, v436, v392);
													if a2 {
														v446 = bsl_r(v425, v436, v393);
														v447 = orr_r(v391, v425);
														(v440, v441, v442) = (v447, v437, v446);
														break 'b70;
													} else {
														(v440, v441, v442) = (v391, v437, v393);
														break 'b70;
													}
												} else {
													(v440, v441, v442) = (v391, v392, v393);
													break 'b70;
												}
											}
											v443 = bic_r(v405, v440);
											v444 = any(&v443);
											if v444 {
												v450 = add_r(v390, splat(1u32 as u32));
												(v389, v390, v391, v392, v393) = (v443, v450, v440, v441, v442);
												continue 'l29;
											} else {
												(v396, v397, v398) = (v440, v441, v442);
												break 'b45;
											}
										} else {
											(v396, v397, v398) = (v391, v392, v393);
											break 'b45;
										}
									} else {
										(v396, v397, v398) = (v391, v392, v393);
										break 'b45;
									}
								}
								v399 = bic_r(v366, v396);
								v400 = bsl_r(v399, v397, v398);
								v401 = orr_r(v396, v399);
								(v370, v371, v372) = (v401, v400, v397);
								break 'b26;
							}
						} else {
							(v370, v371, v372) = (v365, v364, v105);
							break 'b26;
						}
					} else {
						(v370, v371, v372) = (v103, v104, v105);
						break 'b26;
					}
				}
				v373 = bic_r(v106, v370);
				v374 = any(&v373);
				if v374 {
					v453 = fla((fp as u64).wrapping_add(38400), 56);
					cpy(at((fp as u64).wrapping_add(38400), iota(0), 56), l64(v343), &v373, 56);
					v455 = fla((fp as u64).wrapping_add(38440), 56);
					v456 = ld_u32(((fp as u64).wrapping_add(38440)) as *const u8, iota(0), 56);
					v457 = cle_r(v456, splat(1u32 as u32));
					v458 = v457;
					v459 = bic_r(v373, v458);
					v460 = fla((fp as u64).wrapping_add(38444), 56);
					v461 = ld_u32(((fp as u64).wrapping_add(38444)) as *const u8, iota(0), 56);
					v465 = ceq_r(orr_r(v457, ceq_r(v461, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
					v466 = and_r(v373, v465);
					v467 = bsl_r(v466, splat(0u32 as u32), v371);
					v468 = orr_r(v370, v466);
					v469 = bic_r(v373, v468);
					v470 = any(&v469);
					if v470 {
						'b54: {
							v473 = lda_u64(v33, v469);
							v474 = mul_r(splat(8u32 as u32), v41);
							v480 = lda_u32_o(add64(v473, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v474, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v469);
							v481 = lda_u64(v33, v469);
							v487 = lda_u32_o(add64(v481, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v474, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v469);
							v488 = ceq_r(v480, splat(4294967295u32 as u32));
							v489 = v488;
							v490 = bic_r(v469, v489);
							v491 = any(&v490);
							if v491 {
								'b58: {
									v494 = fla((fp as u64).wrapping_add(44288), 80);
									v495 = (l64(a0)[first(&v490) & 7] as u64);
									v497 = eq64(a0, splat64(v495 as u64));
									v498 = bic_r(v490, v497);
									v499 = any(&v498);
									if v499 {
										icf935a467d784e4e(cx, fp.wrapping_add(47616), v490, a0, v480);
										v524 = fla((fp as u64).wrapping_add(56320), 80);
										cpyb((fp as u64).wrapping_add(44288), (fp as u64).wrapping_add(56320), &v490, 80);
										break 'b58;
									} else {
										i835d92126de305a2(cx, fp.wrapping_add(47616), v490, v495, v480);
										v528 = fla((fp as u64).wrapping_add(56320), 80);
										cpyb((fp as u64).wrapping_add(44288), (fp as u64).wrapping_add(56320), &v490, 80);
										break 'b58;
									}
								}
								v532 = ld_u32(((fp as u64).wrapping_add(44288).wrapping_add(48u64)) as *const u8, iota(0), 80);
								v533 = bsl_r(v490, v532, splat(0u32 as u32));
								v502 = v533;
								break 'b54;
							} else {
								v502 = splat(0u32 as u32);
								break 'b54;
							}
						}
						'b66: {
							v503 = lda_u64(v35, v469);
							v505 = lda_u32_o(add64(v503, v60), v469);
							v509 = cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v505.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(1u32 as u32)), splat(0u32 as u32));
							v510 = bic_r(v469, v509);
							v512 = bsl_r(v510, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
							v513 = i601e4051ebb31477(cx, fp.wrapping_add(38400), v469, a0);
							v514 = v512;
							v515 = i25fcabe879bd3b33(cx, fp.wrapping_add(38400), v469, v343, v514, v513);
							v516 = sub_r(R([vdupq_n_u32(0); 1]), v514);
							v517 = i25fcabe879bd3b33(cx, fp.wrapping_add(38400), v469, v343, v516, v513);
							v519 = ceq_r(v487, splat(4294967295u32 as u32));
							v520 = and_r(v469, v519);
							v521 = any(&v520);
							if v521 {
								v537 = orr_r(v488, ceq_r(v517, R([vdupq_n_u32(0); 1])));
								v538 = and_r(v520, v537);
								v539 = bsl_r(v538, splat(0u32 as u32), v467);
								v540 = orr_r(v468, v538);
								v541 = bic_r(v520, v540);
								v542 = any(&v541);
								if v542 {
									'b79: {
										v551 = fla((fp as u64).wrapping_add(13312), 376);
										v552 = fla((fp as u64).wrapping_add(25344), 376);
										v553 = (l64(a0)[first(&v541) & 7] as u64);
										v555 = eq64(a0, splat64(v553 as u64));
										v556 = bic_r(v541, v555);
										v557 = any(&v556);
										if v557 {
											ie6bed36d1c06fbc8(cx, fp.wrapping_add(38400), v541, a0, v480);
											v561 = fla((fp as u64).wrapping_add(56320), 376);
											cpyb((fp as u64).wrapping_add(25344), (fp as u64).wrapping_add(56320), &v541, 376);
											break 'b79;
										} else {
											i94f50d20b0a459f9(cx, fp.wrapping_add(38400), v541, v553, v480);
											v565 = fla((fp as u64).wrapping_add(56320), 376);
											cpyb((fp as u64).wrapping_add(25344), (fp as u64).wrapping_add(56320), &v541, 376);
											break 'b79;
										}
									}
									cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(25344), &v541, 376);
									v569 = i85851599ef373591(cx, fp.wrapping_add(38400), v541, v551);
									(v571, v572, v573, v574, v575) = (v541, v569, v540, v372, v539);
									'l85: loop {
										'b105: {
											v576 = any(&v571);
											if v576 {
												v586 = cne_r(v572, splat(4294967295u32 as u32));
												v587 = and_r(v571, v586);
												v588 = any(&v587);
												if v588 {
													'b121: {
														v591 = i0b08fd56f32ce2b3(cx, fp.wrapping_add(38400), v587, a0, a1, v41, v480, v572, v51);
														v592 = ceq_r(v591, R([vdupq_n_u32(0); 1]));
														v593 = v592;
														v594 = bic_r(v587, v593);
														v595 = any(&v594);
														if v595 {
															v598 = icfb2cfc9fe89a758(cx, fp.wrapping_add(38400), v594, a0, a1, v41, v572, (-1i64 as i32));
															v600 = bsl_r(v594, ceq_r(v598, R([vdupq_n_u32(0); 1])), v592);
															v603 = v600;
															break 'b121;
														} else {
															v603 = v592;
															break 'b121;
														}
													}
													'b138: {
														v604 = v603;
														v605 = and_r(v587, v604);
														v606 = bic_r(v587, v605);
														v607 = bic_r(v606, v573);
														v608 = any(&v607);
														if v608 {
															'b144: {
																v610 = i16cbb3ec1a3a5692(cx, fp.wrapping_add(38400), v607, a0, a1, v41, a5, v572, v516, v480, a3, a4, v574);
																v611 = bsl_r(v607, v610, v574);
																if a2 {
																	v621 = bsl_r(v607, cgt_r(v611, splat(0u32 as u32)), splat(if a2 { u32::MAX } else { 0 }));
																	v624 = v621;
																	break 'b144;
																} else {
																	v624 = splat(if a2 { u32::MAX } else { 0 });
																	break 'b144;
																}
															}
															v625 = v624;
															v626 = and_r(v607, v625);
															v627 = bsl_r(v626, v611, v575);
															v628 = orr_r(v573, v626);
															(v614, v615, v616) = (v628, v611, v627);
															break 'b138;
														} else {
															(v614, v615, v616) = (v573, v574, v575);
															break 'b138;
														}
													}
													v617 = bic_r(v587, v614);
													v618 = any(&v617);
													if v618 {
														v630 = i85851599ef373591(cx, fp.wrapping_add(38400), v617, v551);
														(v571, v572, v573, v574, v575) = (v617, v630, v614, v615, v616);
														continue 'l85;
													} else {
														(v578, v579, v580) = (v614, v615, v616);
														break 'b105;
													}
												} else {
													(v578, v579, v580) = (v573, v574, v575);
													break 'b105;
												}
											} else {
												(v578, v579, v580) = (v573, v574, v575);
												break 'b105;
											}
										}
										v581 = bic_r(v541, v578);
										v582 = bsl_r(v581, v579, v580);
										v583 = orr_r(v578, v581);
										(v545, v546, v547) = (v583, v579, v582);
										break 'b66;
									}
								} else {
									(v545, v546, v547) = (v540, v372, v539);
									break 'b66;
								}
							} else {
								(v545, v546, v547) = (v468, v372, v467);
								break 'b66;
							}
						}
						v548 = bic_r(v469, v545);
						v549 = any(&v548);
						if v549 {
							'b88: {
								v633 = i7078b09201ec8cd3(cx, fp.wrapping_add(38400), v548, a0);
								v634 = v515;
								v635 = and_r(v548, v634);
								v636 = bic_r(v548, v634);
								v637 = any(&v635);
								if v637 {
									v640 = bic_r(v635, v519);
									v641 = any(&v640);
									if v641 {
										'b106: {
											v647 = fla((fp as u64).wrapping_add(44288), 80);
											v648 = (l64(a0)[first(&v640) & 7] as u64);
											v650 = eq64(a0, splat64(v648 as u64));
											v651 = bic_r(v640, v650);
											v652 = any(&v651);
											if v652 {
												icf935a467d784e4e(cx, fp.wrapping_add(47616), v640, a0, v487);
												v656 = fla((fp as u64).wrapping_add(56320), 80);
												cpyb((fp as u64).wrapping_add(44288), (fp as u64).wrapping_add(56320), &v640, 80);
												break 'b106;
											} else {
												i835d92126de305a2(cx, fp.wrapping_add(47616), v640, v648, v487);
												v660 = fla((fp as u64).wrapping_add(56320), 80);
												cpyb((fp as u64).wrapping_add(44288), (fp as u64).wrapping_add(56320), &v640, 80);
												break 'b106;
											}
										}
										v664 = ld_u32(((fp as u64).wrapping_add(44288).wrapping_add(48u64)) as *const u8, iota(0), 80);
										v665 = bsl_r(v640, v664, splat(0u32 as u32));
										v644 = v665;
										break 'b88;
									} else {
										v644 = splat(0u32 as u32);
										break 'b88;
									}
								} else {
									v644 = splat(v17 as u32);
									break 'b88;
								}
							}
							v645 = bsl_r(v636, v502, v644);
							(v667, v668, v669, v670, v671) = (v548, v502, v545, v546, v547);
							'l97: loop {
								'b117: {
									v672 = any(&v667);
									if v672 {
										v681 = clt_r(v668, v645);
										v682 = and_r(v667, v681);
										v683 = any(&v682);
										if v683 {
											'b132: {
												v687 = ne64(v633, splat64(0u64 as u64));
												v688 = and_r(v682, v687);
												v689 = any(&v688);
												if v689 {
													{ let mut b = bits(&v688); if b != 0 { let a = l64(add64(v633, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
													break 'b132;
												} else {
													break 'b132;
												}
											}
											'b147: {
												v696 = ibc7810f9b3373e81(cx, fp.wrapping_add(38400), v682, a0, v487, v668);
												v697 = ceq_r(v696, R([vdupq_n_u32(0); 1]));
												v698 = v697;
												v699 = bic_r(v682, v698);
												v700 = any(&v699);
												if v700 {
													v702 = i0b08fd56f32ce2b3(cx, fp.wrapping_add(38400), v699, a0, a1, v41, v487, v668, v51);
													v704 = bsl_r(v699, ceq_r(v702, R([vdupq_n_u32(0); 1])), v697);
													v707 = v704;
													break 'b147;
												} else {
													v707 = v697;
													break 'b147;
												}
											}
											'b157: {
												v708 = v707;
												v709 = bic_r(v682, v708);
												v710 = any(&v709);
												if v710 {
													v712 = icfb2cfc9fe89a758(cx, fp.wrapping_add(38400), v709, a0, a1, v41, v668, (1i64 as i32));
													v714 = bsl_r(v709, ceq_r(v712, R([vdupq_n_u32(0); 1])), v707);
													v717 = v714;
													break 'b157;
												} else {
													v717 = v707;
													break 'b157;
												}
											}
											'b169: {
												v718 = v717;
												v719 = and_r(v682, v718);
												v720 = bic_r(v682, v719);
												v721 = bic_r(v720, v669);
												v722 = any(&v721);
												if v722 {
													'b174: {
														v724 = i16cbb3ec1a3a5692(cx, fp.wrapping_add(38400), v721, a0, a1, v41, a5, v668, v514, v487, a3, a4, v670);
														v725 = bsl_r(v721, v724, v670);
														if a2 {
															v735 = bsl_r(v721, cgt_r(v725, splat(0u32 as u32)), splat(if a2 { u32::MAX } else { 0 }));
															v738 = v735;
															break 'b174;
														} else {
															v738 = splat(if a2 { u32::MAX } else { 0 });
															break 'b174;
														}
													}
													v739 = v738;
													v740 = and_r(v721, v739);
													v741 = bsl_r(v740, v725, v671);
													v742 = orr_r(v669, v740);
													(v728, v729, v730) = (v742, v725, v741);
													break 'b169;
												} else {
													(v728, v729, v730) = (v669, v670, v671);
													break 'b169;
												}
											}
											v731 = bic_r(v682, v728);
											v732 = any(&v731);
											if v732 {
												v744 = add_r(v668, splat(1u32 as u32));
												(v667, v668, v669, v670, v671) = (v731, v744, v728, v729, v730);
												continue 'l97;
											} else {
												(v674, v675, v676) = (v728, v729, v730);
												break 'b117;
											}
										} else {
											(v674, v675, v676) = (v669, v670, v671);
											break 'b117;
										}
									} else {
										(v674, v675, v676) = (v669, v670, v671);
										break 'b117;
									}
								}
								v677 = bic_r(v548, v674);
								v678 = any(&v677);
								if v678 {
									v749 = orr_r(v488, ceq_r(v517, R([vdupq_n_u32(0); 1])));
									v750 = and_r(v677, v749);
									v751 = bsl_r(v750, v675, v676);
									v752 = orr_r(v674, v750);
									v753 = bic_r(v677, v752);
									v754 = any(&v753);
									if v754 {
										(v759, v760) = (v753, v487);
										'l141: loop {
											'b156: {
												v761 = any(&v759);
												if v761 {
													v768 = cne_r(v760, splat(4294967295u32 as u32));
													v771 = and_r(v768, cne_r(v760, v480));
													v772 = and_r(v759, v771);
													v773 = any(&v772);
													if v773 {
														'b164: {
															v776 = fla((fp as u64).wrapping_add(13824), 80);
															v777 = (l64(a0)[first(&v772) & 7] as u64);
															v779 = eq64(a0, splat64(v777 as u64));
															v780 = bic_r(v772, v779);
															v781 = any(&v780);
															if v781 {
																icf935a467d784e4e(cx, fp.wrapping_add(38400), v772, a0, v760);
																v785 = fla((fp as u64).wrapping_add(47104), 80);
																cpyb((fp as u64).wrapping_add(13824), (fp as u64).wrapping_add(47104), &v772, 80);
																break 'b164;
															} else {
																i835d92126de305a2(cx, fp.wrapping_add(38400), v772, v777, v760);
																v789 = fla((fp as u64).wrapping_add(47104), 80);
																cpyb((fp as u64).wrapping_add(13824), (fp as u64).wrapping_add(47104), &v772, 80);
																break 'b164;
															}
														}
														v793 = ld_u32(((fp as u64).wrapping_add(13824).wrapping_add(52u64)) as *const u8, iota(0), 80);
														v794 = bsl_r(v772, v793, v760);
														v795 = bic_r(v772, v752);
														(v759, v760) = (v795, v794);
														continue 'l141;
													} else {
														break 'b156;
													}
												} else {
													break 'b156;
												}
											}
											'b166: {
												v764 = ceq_r(v760, v480);
												v765 = and_r(v753, v764);
												v766 = any(&v765);
												if v766 {
													v797 = bsl_r(v765, v487, v760);
													(v806, v807, v808, v809, v810, v811) = (v765, v797, splat(v17 as u32), v752, v675, v751);
													'l165: loop {
														'b179: {
															v812 = any(&v806);
															if v812 {
																v819 = cne_r(v807, v480);
																v820 = and_r(v806, v819);
																v821 = any(&v820);
																if v821 {
																	'b185: {
																		v824 = fla((fp as u64).wrapping_add(13824), 80);
																		v825 = fla((fp as u64).wrapping_add(16384), 80);
																		v826 = (l64(a0)[first(&v820) & 7] as u64);
																		v828 = eq64(a0, splat64(v826 as u64));
																		v829 = bic_r(v820, v828);
																		v830 = any(&v829);
																		if v830 {
																			icf935a467d784e4e(cx, fp.wrapping_add(38400), v820, a0, v807);
																			v834 = fla((fp as u64).wrapping_add(47104), 80);
																			cpyb((fp as u64).wrapping_add(16384), (fp as u64).wrapping_add(47104), &v820, 80);
																			break 'b185;
																		} else {
																			i835d92126de305a2(cx, fp.wrapping_add(38400), v820, v826, v807);
																			v838 = fla((fp as u64).wrapping_add(47104), 80);
																			cpyb((fp as u64).wrapping_add(16384), (fp as u64).wrapping_add(47104), &v820, 80);
																			break 'b185;
																		}
																	}
																	cpyb((fp as u64).wrapping_add(13824), (fp as u64).wrapping_add(16384), &v820, 80);
																	v843 = ld_u32(((fp as u64).wrapping_add(16384).wrapping_add(52u64)) as *const u8, iota(0), 80);
																	v844 = bsl_r(v820, v843, v808);
																	v845 = i13888049e247ea3d(cx, fp.wrapping_add(38400), v820, v824);
																	(v847, v848, v849, v850, v851) = (v820, 0u32, v809, v810, v811);
																	'l189: loop {
																		'b197: {
																			v852 = any(&v847);
																			if v852 {
																				v861 = clt_r(splat(v848 as u32), v845);
																				v862 = and_r(v847, v861);
																				v863 = any(&v862);
																				if v863 {
																					'b203: {
																						v867 = ne64(v633, splat64(0u64 as u64));
																						v868 = and_r(v862, v867);
																						v869 = any(&v868);
																						if v869 {
																							{ let mut b = bits(&v868); if b != 0 { let a = l64(add64(v633, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																							break 'b203;
																						} else {
																							break 'b203;
																						}
																					}
																					'b209: {
																						v876 = ifcf5d962cff57905(cx, fp.wrapping_add(38400), v862, a0, v824, splat(v848 as u32));
																						v877 = ceq_r(v876, splat(4294967295u32 as u32));
																						v879 = orr_r(v877, cge_r(v876, v502));
																						v880 = v879;
																						v881 = bic_r(v862, v880);
																						v882 = any(&v881);
																						if v882 {
																							v884 = ibc7810f9b3373e81(cx, fp.wrapping_add(38400), v881, a0, v844, v876);
																							v886 = bsl_r(v881, ceq_r(v884, R([vdupq_n_u32(0); 1])), v879);
																							v889 = v886;
																							break 'b209;
																						} else {
																							v889 = v879;
																							break 'b209;
																						}
																					}
																					'b215: {
																						v890 = v889;
																						v891 = bic_r(v862, v890);
																						v892 = any(&v891);
																						if v892 {
																							v894 = i0b08fd56f32ce2b3(cx, fp.wrapping_add(38400), v891, a0, a1, v41, v480, v876, v51);
																							v896 = bsl_r(v891, ceq_r(v894, R([vdupq_n_u32(0); 1])), v889);
																							v899 = v896;
																							break 'b215;
																						} else {
																							v899 = v889;
																							break 'b215;
																						}
																					}
																					'b223: {
																						v900 = v899;
																						v901 = bic_r(v862, v900);
																						v902 = any(&v901);
																						if v902 {
																							v904 = icfb2cfc9fe89a758(cx, fp.wrapping_add(38400), v901, a0, a1, v41, v876, (-1i64 as i32));
																							v906 = bsl_r(v901, ceq_r(v904, R([vdupq_n_u32(0); 1])), v899);
																							v909 = v906;
																							break 'b223;
																						} else {
																							v909 = v899;
																							break 'b223;
																						}
																					}
																					'b231: {
																						v910 = v909;
																						v911 = and_r(v862, v910);
																						v912 = bic_r(v862, v911);
																						v913 = bic_r(v912, v849);
																						v914 = any(&v913);
																						if v914 {
																							'b232: {
																								v916 = i16cbb3ec1a3a5692(cx, fp.wrapping_add(38400), v913, a0, a1, v41, a5, v876, v516, v480, a3, a4, v850);
																								v917 = bsl_r(v913, v916, v850);
																								if a2 {
																									v927 = bsl_r(v913, cgt_r(v917, splat(0u32 as u32)), splat(if a2 { u32::MAX } else { 0 }));
																									v930 = v927;
																									break 'b232;
																								} else {
																									v930 = splat(if a2 { u32::MAX } else { 0 });
																									break 'b232;
																								}
																							}
																							v931 = v930;
																							v932 = and_r(v913, v931);
																							v933 = bsl_r(v932, v917, v851);
																							v934 = orr_r(v849, v932);
																							(v920, v921, v922) = (v934, v917, v933);
																							break 'b231;
																						} else {
																							(v920, v921, v922) = (v849, v850, v851);
																							break 'b231;
																						}
																					}
																					v923 = bic_r(v862, v920);
																					v924 = any(&v923);
																					if v924 {
																						v936 = v848.wrapping_add(1u32);
																						(v847, v848, v849, v850, v851) = (v923, v936, v920, v921, v922);
																						continue 'l189;
																					} else {
																						(v854, v855, v856) = (v920, v921, v922);
																						break 'b197;
																					}
																				} else {
																					(v854, v855, v856) = (v849, v850, v851);
																					break 'b197;
																				}
																			} else {
																				(v854, v855, v856) = (v849, v850, v851);
																				break 'b197;
																			}
																		}
																		v857 = bic_r(v820, v854);
																		v858 = bsl_r(v857, v844, v807);
																		(v806, v807, v808, v809, v810, v811) = (v857, v858, v844, v854, v855, v856);
																		continue 'l165;
																	}
																} else {
																	break 'b179;
																}
															} else {
																break 'b179;
															}
														}
														v814 = bic_r(v765, v809);
														v815 = bsl_r(v814, v810, v811);
														v816 = orr_r(v809, v814);
														(v800, v801, v802) = (v816, v810, v815);
														break 'b166;
													}
												} else {
													(v800, v801, v802) = (v752, v675, v751);
													break 'b166;
												}
											}
											v803 = bic_r(v753, v800);
											v804 = any(&v803);
											if v804 {
												(v941, v942, v943, v944, v945) = (v803, 0u32, v800, v801, v802);
												'l180: loop {
													'b188: {
														v946 = any(&v941);
														if v946 {
															v955 = clt_r(splat(v942 as u32), v502);
															v956 = and_r(v941, v955);
															v957 = any(&v956);
															if v957 {
																'b194: {
																	v961 = ne64(v633, splat64(0u64 as u64));
																	v962 = and_r(v956, v961);
																	v963 = any(&v962);
																	if v963 {
																		{ let mut b = bits(&v962); if b != 0 { let a = l64(add64(v633, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																		break 'b194;
																	} else {
																		break 'b194;
																	}
																}
																'b202: {
																	v970 = ibc7810f9b3373e81(cx, fp.wrapping_add(38400), v956, a0, v480, splat(v942 as u32));
																	v971 = ceq_r(v970, R([vdupq_n_u32(0); 1]));
																	v972 = v971;
																	v973 = bic_r(v956, v972);
																	v974 = any(&v973);
																	if v974 {
																		v976 = ibc7810f9b3373e81(cx, fp.wrapping_add(38400), v973, a0, v487, splat(v942 as u32));
																		v977 = bsl_r(v973, v976, v971);
																		v980 = v977;
																		break 'b202;
																	} else {
																		v980 = v971;
																		break 'b202;
																	}
																}
																'b208: {
																	v981 = v980;
																	v982 = bic_r(v956, v981);
																	v983 = any(&v982);
																	if v983 {
																		v985 = i0b08fd56f32ce2b3(cx, fp.wrapping_add(38400), v982, a0, a1, v41, v480, splat(v942 as u32), v51);
																		v987 = bsl_r(v982, ceq_r(v985, R([vdupq_n_u32(0); 1])), v980);
																		v990 = v987;
																		break 'b208;
																	} else {
																		v990 = v980;
																		break 'b208;
																	}
																}
																'b214: {
																	v991 = v990;
																	v992 = bic_r(v956, v991);
																	v993 = any(&v992);
																	if v993 {
																		v995 = icfb2cfc9fe89a758(cx, fp.wrapping_add(38400), v992, a0, a1, v41, splat(v942 as u32), (-1i64 as i32));
																		v997 = bsl_r(v992, ceq_r(v995, R([vdupq_n_u32(0); 1])), v990);
																		v1000 = v997;
																		break 'b214;
																	} else {
																		v1000 = v990;
																		break 'b214;
																	}
																}
																'b222: {
																	v1001 = v1000;
																	v1002 = and_r(v956, v1001);
																	v1003 = bic_r(v956, v1002);
																	v1004 = bic_r(v1003, v943);
																	v1005 = any(&v1004);
																	if v1005 {
																		'b224: {
																			v1007 = i16cbb3ec1a3a5692(cx, fp.wrapping_add(38400), v1004, a0, a1, v41, a5, splat(v942 as u32), v516, v480, a3, a4, v944);
																			v1008 = bsl_r(v1004, v1007, v944);
																			if a2 {
																				v1018 = bsl_r(v1004, cgt_r(v1008, splat(0u32 as u32)), splat(if a2 { u32::MAX } else { 0 }));
																				v1021 = v1018;
																				break 'b224;
																			} else {
																				v1021 = splat(if a2 { u32::MAX } else { 0 });
																				break 'b224;
																			}
																		}
																		v1022 = v1021;
																		v1023 = and_r(v1004, v1022);
																		v1024 = bsl_r(v1023, v1008, v945);
																		v1025 = orr_r(v943, v1023);
																		(v1011, v1012, v1013) = (v1025, v1008, v1024);
																		break 'b222;
																	} else {
																		(v1011, v1012, v1013) = (v943, v944, v945);
																		break 'b222;
																	}
																}
																v1014 = bic_r(v956, v1011);
																v1015 = any(&v1014);
																if v1015 {
																	v1027 = v942.wrapping_add(1u32);
																	(v941, v942, v943, v944, v945) = (v1014, v1027, v1011, v1012, v1013);
																	continue 'l180;
																} else {
																	(v948, v949, v950) = (v1011, v1012, v1013);
																	break 'b188;
																}
															} else {
																(v948, v949, v950) = (v943, v944, v945);
																break 'b188;
															}
														} else {
															(v948, v949, v950) = (v943, v944, v945);
															break 'b188;
														}
													}
													v951 = bic_r(v803, v948);
													v952 = bsl_r(v951, v949, v950);
													v71 = v952;
													break 'b8;
												}
											} else {
												v71 = v802;
												break 'b8;
											}
										}
									} else {
										v71 = v751;
										break 'b8;
									}
								} else {
									v71 = v676;
									break 'b8;
								}
							}
						} else {
							v71 = v547;
							break 'b8;
						}
					} else {
						v71 = v467;
						break 'b8;
					}
				} else {
					v71 = v371;
					break 'b8;
				}
			} else {
				v71 = v104;
				break 'b8;
			}
		} else {
			v71 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v71;
}

/// `merge_rowsout_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53cc47899b69a186(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
	let mut v16: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v23: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v35: u32;
	let mut v36: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v41: u32;
	let mut v67: u32;
	let mut v46: u64;
	let mut v48: u32;
	let mut v49: u64;
	let mut v51: u64;
	let mut v53: u32;
	let mut v54: u64;
	let mut v58: u32;
	let mut v59: u32;
	let mut v61: u64;
	let mut v63: u32;
	let mut v64: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v74: u64;
	let mut v76: u32;
	let mut v79: u32;
	let mut v82: u32;
	let mut v86: u32;
	let mut v83: u32;
	let mut v84: bool;
	let mut v87: u32;
	'b3: {
		v2 = k;
		v16 = (fp as u64).wrapping_add(7424);
		v17 = (fp as u64).wrapping_add(14336);
		ic8dff97a8b583b75(cx, fp.wrapping_add(39936), v2, a0, a1, a2, false);
		v19 = (fp as u64).wrapping_add(59904);
		core::ptr::copy((v19 as u64) as *const u8, (v17 as u64) as *mut u8, 216);
		core::ptr::copy((v19 as u64) as *const u8, (v16 as u64) as *mut u8, 216);
		v23 = (((v17.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v25 = (((v17.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v26 = (fp as u64).wrapping_add(21248);
		v27 = a1.wrapping_add(4u64);
		v28 = (((v27 as u64)) as *const u32).read_unaligned();
		v29 = i3da52405010071fc(cx, fp.wrapping_add(39936), v2, a0, v28);
		v30 = (fp as u64).wrapping_add(23296);
		i2aad52c6f8475174(cx, fp.wrapping_add(39936), v2, v29, v25);
		v32 = (fp as u64).wrapping_add(43008);
		core::ptr::copy((v32 as u64) as *const u8, (v26 as u64) as *mut u8, 64);
		v35 = (((v27 as u64)) as *const u32).read_unaligned();
		v36 = i3da52405010071fc(cx, fp.wrapping_add(39936), v2, a0, v35);
		v37 = (fp as u64).wrapping_add(39936);
		core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
		v39 = (((v37 as u64)) as *const u64).read_unaligned();
		v41 = (((v39.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v41 != 0u32)) {
			v67 = 0u32;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
				v46 = (((v37 as u64)) as *const u64).read_unaligned();
				v48 = (((v46.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v49 = (fp as u64).wrapping_add(25600);
				i51982775fbd0472d(cx, fp.wrapping_add(39936), v2, v16);
				v51 = (fp as u64).wrapping_add(55808);
				core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 216);
				v53 = (((v49 as u64)) as *const u32).read_unaligned();
				v54 = (fp as u64).wrapping_add(32512);
				i51982775fbd0472d(cx, fp.wrapping_add(39936), v2, v16);
				core::ptr::copy((v51 as u64) as *const u8, (v54 as u64) as *mut u8, 216);
				v58 = (((v54.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v59 = v53.wrapping_add(v58);
				core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
				v61 = (((v37 as u64)) as *const u64).read_unaligned();
				v63 = (((v61.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v64 = v59.wrapping_mul(v63);
				if ((v48 > v64)) {
					v71 = v48;
					break 'b6;
				} else {
					v71 = v64;
					break 'b6;
				}
			}
			'b10: {
				v72 = i82a11ea577231726(cx, fp.wrapping_add(39936), v2, v23);
				core::ptr::copy((v26 as u64) as *const u8, (v37 as u64) as *mut u8, 64);
				v74 = (((v37 as u64)) as *const u64).read_unaligned();
				v76 = (((v74.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v79 = v76.wrapping_mul(10u32).wrapping_add(63u32).checked_div(64u32).unwrap_or(0);
				if ((1u32 < v79)) {
					v82 = 1u32;
					'l9: loop {
						v83 = v82.wrapping_mul(2u32);
						v84 = any(&v2);
						if v84 {
							if ((v83 < v79)) {
								v82 = v83;
								continue 'l9;
							} else {
								v86 = v83;
								break 'b10;
							}
						} else {
							v86 = v83;
							break 'b10;
						}
					}
				} else {
					v86 = 1u32;
					break 'b10;
				}
			}
			v87 = v72.wrapping_mul(v86);
			if ((v71 > v87)) {
				v67 = v71;
				break 'b3;
			} else {
				v67 = v87;
				break 'b3;
			}
		}
	}
	return v67;
}

/// `ch_pv_joins`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53efe1405c24f55f(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v9: R<2>;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	'b3: {
		v3 = k;
		v8 = i49c4da3dc0568d44(cx, fp.wrapping_add(10240), v3, a0, a1, a2, a3);
		v9 = i5295e1f2e3119c74(cx, fp.wrapping_add(10240), v3, a0, a1, a2, v8);
		v11 = lda_u32(add64(a1, splat64(424u64 as u64)), v3);
		v13 = ne64(v9, cat_w(v11, R([vdupq_n_u32(0); 1])));
		v14 = v13;
		v15 = and_r(v3, v14);
		v16 = any(&v15);
		if v16 {
			v19 = lda_u32(add64(a1, splat64(420u64 as u64)), v15);
			v22 = bsl_r(v15, ne64(v9, cat_w(v19, R([vdupq_n_u32(0); 1]))), v13);
			v25 = v22;
			break 'b3;
		} else {
			v25 = v13;
			break 'b3;
		}
	}
	'b6: {
		v26 = v25;
		v27 = and_r(v3, v26);
		v28 = any(&v27);
		if v28 {
			v31 = lda_u32(add64(a1, splat64(428u64 as u64)), v27);
			v34 = bsl_r(v27, ne64(v9, cat_w(v31, R([vdupq_n_u32(0); 1]))), v25);
			v37 = v34;
			break 'b6;
		} else {
			v37 = v25;
			break 'b6;
		}
	}
	return v37;
}

/// `wave_gate_lowest`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53f35890b9fb7e4b(cx: Cx) {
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
	i0cec2d431e45d660(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wave_filter_scan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53f731f31f840f15(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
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
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v114: R<1>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<1>;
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
	i2a65e354c8445799(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v52, v58);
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
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 1])), splat(if v87 { u32::MAX } else { 0 }));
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
						v133 = (words1(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v52, v80, v133);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `packed_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i542efe5a9675c670(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v9: R<1>;
	let mut v11: i64;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v69: R<2>;
	'b5: {
		v5 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v11 = 0i64;
		v12 = (l64(a0)[first(&v5) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v5, v14);
		v16 = any(&v15);
		if v16 {
			'b6: {
				v18 = i028ee403d80374fc(cx, fp.wrapping_add(2560), v5, a0, a2);
				v20 = lda_u32(add64(v18, splat64(4u64 as u64)), v5);
				v22 = ceq_r(v20, splat(0u32 as u32));
				v23 = and_r(v5, v22);
				v24 = any(&v23);
				if v24 {
					v30 = iabf96ed33f2d83ea(cx, fp.wrapping_add(2560), v23, v18, a1);
					(v33, v34) = (v23, v30);
					break 'b6;
				} else {
					(v33, v34) = (v9, splat64(v11 as u64));
					break 'b6;
				}
			}
			v35 = bic_r(v5, v33);
			v36 = any(&v35);
			if v36 {
				v38 = i028ee403d80374fc(cx, fp.wrapping_add(2560), v35, a0, splat(0u32 as u32));
				v39 = iabf96ed33f2d83ea(cx, fp.wrapping_add(2560), v35, v38, a1);
				v41 = i11b68601c6a9a2e6(cx, fp.wrapping_add(2560), v35, add64(v18, splat64(8u64 as u64)), a1);
				v43 = lda_u32(add64(v18, splat64(0u64 as u64)), v35);
				v45 = ceq_r(v43, splat(0u32 as u32));
				v46 = and_r(v35, v45);
				v48 = bsl_w(v46, add64(v41, v39), v34);
				v49 = orr_r(v33, v46);
				v50 = bic_r(v35, v49);
				v51 = any(&v50);
				if v51 {
					v55 = i11b68601c6a9a2e6(cx, fp.wrapping_add(2560), v50, add64(v18, splat64(72u64 as u64)), a1);
					v56 = cat_w(v43, R([vdupq_n_u32(0); 1]));
					v60 = add64(v55, and_r(v39, sub64(shlv64(splat64((1i64 as i64) as u64), and_r(lo::<1, 2>(v56), splat(63))), splat64((1i64 as i64) as u64))));
					v63 = add64(v41, sarv64(v39, and_r(lo::<1, 2>(v56), splat(63))));
					v65 = shlv64(v63, and_r(lo::<1, 2>(cat_w(v43, R([vdupq_n_u32(0); 1]))), splat(63)));
					v69 = bsl_w(v50, orr_r(v65, v60), v48);
					v28 = v69;
					break 'b5;
				} else {
					v28 = v48;
					break 'b5;
				}
			} else {
				v28 = v34;
				break 'b5;
			}
		} else {
			v26 = ib724fdd5f55651b9(cx, fp.wrapping_add(0), v5, v12, a1, a2);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `clif_tape_number`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5440c980e722c5d5(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0) & 7] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0) & 7] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v31 = lda_u32_o(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
				v33 = ceq_r(v31, splat(17u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = ibcc5089fb8795de6(cx, fp.wrapping_add(1536), v34, a0, a1, a2, a3);
					(v44, v45) = (v34, v41);
					break 'b6;
				} else {
					(v44, v45) = (v5, splat(v10 as u32));
					break 'b6;
				}
			}
			v46 = bic_r(v0, v44);
			v47 = any(&v46);
			if v47 {
				v49 = idca81a58b2743811(cx, fp.wrapping_add(1536), v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = i2c21a41a3eacbf8a(cx, fp.wrapping_add(0), v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `replace_rows_header_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5456eece1a65e444(cx: Cx) {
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
	ic79ccc798ad25ea1(cx, fp.wrapping_add(8192), v1, v64);
	return;
}


//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `ukl_tg_exclusive_sum_u64`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie123dddfae11012c(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: u32, a3: u64) {
	let mut v3: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u32;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v34: u32;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v42: R<1>;
	let mut v45: R<2>;
	let mut v48: R<1>;
	let mut v51: R<2>;
	let mut v60: u32;
	let mut v61: R<2>;
	let mut v62: u64;
	let mut v84: R<2>;
	let mut v85: u64;
	let mut v63: u32;
	let mut v68: u32;
	let mut v70: u64;
	let mut v74: u32;
	let mut v76: u64;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v81: R<2>;
	let mut v82: u64;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v97: u32;
	v3 = k;
	v15 = and_r(a1, splat(7));
	v16 = R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-3))));
	v17 = a2.checked_div(8u32).unwrap_or(0);
	(v19, v20) = (a0, 1u32);
	'l1: loop {
		'b6: {
			v21 = i25d0f44f386ce6c2(cx, fp.wrapping_add(3584), v3, v19, v20);
			v23 = cge_r(v15, splat(v20 as u32));
			v24 = and_r(v3, v23);
			v26 = bsl_w(v24, add64(v19, v21), v19);
			v27 = any(&v3);
			if v27 {
				v34 = v20.wrapping_shl(1u32 as u32);
				if v27 {
					if ((v34 < 8u32)) {
						(v19, v20) = (v26, v34);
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
		'b11: {
			v30 = ceq_r(v15, splat(7u32 as u32));
			v31 = and_r(v3, v30);
			v32 = any(&v31);
			if v32 {
				v42 = mul_r(splat(2u32 as u32), v16);
				v45 = add64(splat64(a3 as u64), mul64(cat_w(v42, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				stg_u32_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v42, 4, v31, (lo::<1, 2>(v26)));
				v48 = add_r(v42, splat(1u32 as u32));
				v51 = add64(splat64(a3 as u64), mul64(cat_w(v48, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				stg_u32_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v48, 4, v31, (lo::<1, 2>(shr64(v26, (32u64 as u32) % 64))));
				break 'b11;
			} else {
				break 'b11;
			}
		}
		'b15: {
			if ((0u32 < v17)) {
				(v60, v61, v62) = (0u32, splat64(0u64 as u64), 0u64);
				'l14: loop {
					v63 = 2u32.wrapping_mul(v60);
					v68 = (((a3.wrapping_add((((v63.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v70 = ((v68 as u64)).wrapping_shl(32u64 as u32);
					v74 = (((a3.wrapping_add((((v63 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v76 = (v70 | ((v74 as u64)));
					v78 = clt_r(splat(v60 as u32), v16);
					v79 = bic_r(v3, v78);
					v81 = add64(v61, bsl_w(v79, splat64(0u64 as u64), splat64(v76 as u64)));
					v82 = v62.wrapping_add(v76);
					if v27 {
						v97 = v60.wrapping_add(1u32);
						if v27 {
							if ((v97 < v17)) {
								(v60, v61, v62) = (v97, v81, v82);
								continue 'l14;
							} else {
								(v84, v85) = (v81, v82);
								break 'b15;
							}
						} else {
							(v84, v85) = (v81, v82);
							break 'b15;
						}
					} else {
						(v84, v85) = (v81, v82);
						break 'b15;
					}
				}
			} else {
				(v84, v85) = (splat64(0u64 as u64), 0u64);
				break 'b15;
			}
		}
		v88 = sub64(add64(v84, v26), a0);
		v89 = fla((fp as u64).wrapping_add(3072), 4);
		{ let v: R<2> = v88; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v3, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v3, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
		{ let v: R<2> = splat64(v85 as u64); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v3, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v3, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(256u64)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
		return ;
	}
}

/// `wave_semi_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie135ade5c7f183b8(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v13: R<1>;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v68: u32;
	let mut v72: u32;
	let mut v76: u64;
	let mut v79: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v97: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v102: R<1>;
	let mut v107: u32;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v131: u32;
	let mut v132: u32;
	let mut v133: u32;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v154: u32;
	let mut v161: u32;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v171: bool;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v194: u32;
	let mut v182: R<1>;
	let mut v186: R<1>;
	let mut v188: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v205: u32;
	let mut v200: u32;
	let mut v201: u64;
	let mut v203: u32;
	let mut v190: u32;
	let mut v206: u64;
	let mut v207: u32;
	let mut v208: u64;
	let mut v210: u32;
	let mut v211: u32;
	let mut v216: u64;
	let mut v217: bool;
	let mut v226: u64;
	let mut v227: bool;
	let mut v234: u32;
	let mut v235: u64;
	let mut v238: u32;
	let mut v239: u64;
	let mut v240: u32;
	let mut v241: u64;
	let mut v243: u32;
	let mut v244: u64;
	let mut v247: R<1>;
	let mut v248: u32;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: bool;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v262: u64;
	let mut v263: u32;
	let mut v270: u32;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v280: bool;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v325: u64;
	let mut v326: R<2>;
	let mut v327: u64;
	let mut v288: u32;
	let mut v294: u64;
	let mut v299: R<1>;
	let mut v301: u32;
	let mut v307: u64;
	let mut v312: R<1>;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v314: u32;
	v13 = k;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (fp as u64).wrapping_add(7936);
	v63 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(25088), v13);
	v65 = (fp as u64).wrapping_add(41984);
	core::ptr::copy((v65 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	core::ptr::copy((v63 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v68 = i1589d6829c219f01(cx, fp.wrapping_add(25088), v13, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v72 = i31c96e1c255d59d3(cx, fp.wrapping_add(25088), v13, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v60) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v89 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v90 = (v89 != 0u32);
			if v90 {
				v97 = v90;
				break 'b5;
			} else {
				v94 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v95 = (v94 != 0u32);
				v97 = v95;
				break 'b5;
			}
		}
		if v97 {
			return ;
		} else {
			v102 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(8u32) as u32), a28);
			v107 = (((v86.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v109 = cge_r(v102, splat(v107 as u32));
			v110 = and_r(v13, v109);
			v111 = bic_r(v13, v110);
			v112 = any(&v111);
			if v112 {
				v115 = cne_r(v102, splat(0u32 as u32));
				v116 = and_r(v111, v115);
				v117 = orr_r(v110, v116);
				v118 = bic_r(v111, v117);
				v119 = any(&v118);
				if v119 {
					v123 = (((v76.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v124 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v118, v62, v123);
					v126 = (((v76.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v127 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v118, v62, v126);
					v129 = (((v127.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v131 = (((v124.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
					v132 = 4u32.wrapping_add(v131);
					v133 = (((v79 as u64)) as *const u32).read_unaligned();
					(v136, v137, v138, v139, v140) = (v118, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					'l12: loop {
						'b17: {
							v141 = any(&v136);
							if v141 {
								v148 = splat(if ((v137 < v129)) { u32::MAX } else { 0 });
								v149 = and_r(v136, v148);
								v150 = any(&v149);
								if v150 {
									'b24: {
										v154 = (((v127.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v161 = (((v127.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v154.wrapping_mul(v137).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
										v164 = splat(if ((v161.wrapping_shr(28u32 as u32) != 3u32)) { u32::MAX } else { 0 });
										v165 = and_r(v149, v164);
										v166 = bic_r(v149, v165);
										v167 = bic_r(v166, v117);
										v168 = any(&v167);
										if v168 {
											v171 = i4352c662d3ba7db7(cx, fp.wrapping_add(25088), v167, v124, v127, v137, v133);
											if v171 {
												v182 = bsl_r(v167, add_r(v138, splat(((v161 & 268435455u32)) as u32)), v138);
												(v174, v175, v176) = (v182, v139, v140);
												break 'b24;
											} else {
												v186 = bsl_r(v167, add_r(v139, splat(((v161 & 268435455u32)) as u32)), v139);
												v188 = bsl_r(v167, add_r(v140, splat(1u32 as u32)), v140);
												(v174, v175, v176) = (v138, v186, v188);
												break 'b24;
											}
										} else {
											(v174, v175, v176) = (v138, v139, v140);
											break 'b24;
										}
									}
									v177 = bic_r(v149, v117);
									v178 = any(&v177);
									if v178 {
										v190 = v137.wrapping_add(1u32);
										(v136, v137, v138, v139, v140) = (v177, v190, v174, v175, v176);
										continue 'l12;
									} else {
										(v143, v144, v145) = (v175, v174, v176);
										break 'b17;
									}
								} else {
									(v143, v144, v145) = (v139, v138, v140);
									break 'b17;
								}
							} else {
								(v143, v144, v145) = (v139, v138, v140);
								break 'b17;
							}
						}
						if v119 {
							'b29: {
								v194 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								if ((v194 != 0u32)) {
									v205 = 0u32;
									break 'b29;
								} else {
									v200 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v201 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v118, v62, v200);
									v203 = (((v201.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
									v205 = v203;
									break 'b29;
								}
							}
							v206 = v76.wrapping_add(28u64);
							v207 = (((v206 as u64)) as *const u32).read_unaligned();
							v208 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v118, v62, v207);
							v210 = (((v208.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v211 = 4u32.wrapping_mul(v132);
							v216 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v211 as u32), add_r(splat(v205 as u32), v143))), R([vdupq_n_u32(0); 1])))[first(&v118) & 7] as u64);
							v217 = idcafb06b740162c5(cx, fp.wrapping_add(25088), v118, v87, 4u32, v216);
							if ((!v217)) {
								return ;
							} else {
								if v119 {
									v226 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v211 as u32), add_r(splat(v210 as u32), v144))), R([vdupq_n_u32(0); 1])))[first(&v118) & 7] as u64);
									v227 = idcafb06b740162c5(cx, fp.wrapping_add(25088), v118, v87, 7u32, v226);
									if ((!v227)) {
										return ;
									} else {
										if v119 {
											v234 = (((v76.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
											v235 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v118, v62, v234);
											i6aa9d44c78d80880(cx, fp.wrapping_add(25088), v118, v124, v127, v235, v129, v133, 3u32);
											v238 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
											v239 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v118, v62, v238);
											v240 = (((v206 as u64)) as *const u32).read_unaligned();
											v241 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v118, v62, v240);
											v243 = (((v76.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
											v244 = i66e97e4abdc83e73(cx, fp.wrapping_add(25088), v118, v62, v243);
											(v247, v248, v249, v250) = (v118, 0u32, splat(v210 as u32), splat(v205 as u32));
											'l38: loop {
												'b43: {
													v251 = any(&v247);
													if v251 {
														v257 = splat(if ((v248 < v129)) { u32::MAX } else { 0 });
														v258 = and_r(v247, v257);
														v259 = any(&v258);
														if v259 {
															'b50: {
																v262 = v127.wrapping_add(324u64);
																v263 = (((v262 as u64)) as *const u32).read_unaligned();
																v270 = (((v127.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v263.wrapping_mul(v248).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
																v273 = splat(if ((v270.wrapping_shr(28u32 as u32) != 3u32)) { u32::MAX } else { 0 });
																v274 = and_r(v258, v273);
																v275 = bic_r(v258, v274);
																v276 = bic_r(v275, v117);
																v277 = any(&v276);
																if v277 {
																	v280 = i4352c662d3ba7db7(cx, fp.wrapping_add(25088), v276, v124, v127, v248, v133);
																	if v280 {
																		v288 = (((v262 as u64)) as *const u32).read_unaligned();
																		v294 = v127.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v288.wrapping_mul(v248).wrapping_add(3u32))) as u64)));
																		(((v294 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(805306368u32 as u32), v249))[last(&v276)] as u32));
																		v299 = bsl_r(v276, add_r(v249, splat(((v270 & 268435455u32)) as u32)), v249);
																		(v283, v284) = (v299, v250);
																		break 'b50;
																	} else {
																		v301 = (((v262 as u64)) as *const u32).read_unaligned();
																		v307 = v127.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v301.wrapping_mul(v248).wrapping_add(3u32))) as u64)));
																		(((v307 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(805306368u32 as u32), v250))[last(&v276)] as u32));
																		v312 = bsl_r(v276, add_r(v250, splat(((v270 & 268435455u32)) as u32)), v250);
																		(v283, v284) = (v249, v312);
																		break 'b50;
																	}
																} else {
																	(v283, v284) = (v249, v250);
																	break 'b50;
																}
															}
															v285 = bic_r(v258, v117);
															v286 = any(&v285);
															if v286 {
																v314 = v248.wrapping_add(1u32);
																(v247, v248, v249, v250) = (v285, v314, v283, v284);
																continue 'l38;
															} else {
																(v253, v254) = (v284, v283);
																break 'b43;
															}
														} else {
															(v253, v254) = (v250, v249);
															break 'b43;
														}
													} else {
														(v253, v254) = (v250, v249);
														break 'b43;
													}
												}
												if v119 {
													(((v239.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v253)[last(&v118)] as u32));
													(((v239.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v132);
													(((v241.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v254)[last(&v118)] as u32));
													(((v241.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v132);
													v325 = v244.wrapping_add(336u64);
													v326 = cat_w(v145, R([vdupq_n_u32(0); 1]));
													v327 = (((v325 as u64)) as *const u64).read_unaligned();
													(((v325 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v327 as u64), v326))[last(&v118)] as u64));
													return ;
												} else {
													return ;
												}
											}
										} else {
											return ;
										}
									}
								} else {
									return ;
								}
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
		}
	}
}

/// `text_hex`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie16656ce3f7f61fd(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v4: R<1>;
	let mut v11: R<1>;
	let mut v17: u32;
	let mut v22: u8;
	let mut v30: u32;
	let mut v27: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v39: R<1>;
	let mut v40: u64;
	let mut v41: u32;
	let mut v49: R<1>;
	let mut v50: u64;
	let mut v51: u32;
	let mut v44: u8;
	let mut v45: u32;
	let mut v46: u32;
	let mut v52: R<1>;
	let mut v54: u32;
	let mut v63: u32;
	let mut v60: u32;
	let mut v66: u32;
	let mut v69: R<1>;
	let mut v76: R<1>;
	let mut v77: u64;
	let mut v78: u32;
	let mut v71: u64;
	let mut v73: u64;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v82: R<1>;
	let mut v86: u32;
	'b5: {
		v4 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v17 = 0u32;
		if ((a1 < a2)) {
			v22 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u8).read_unaligned();
			if ((((v22 as i32)) == (43i64 as i32))) {
				v27 = a1.wrapping_add(1u32);
				v30 = v27;
				break 'b5;
			} else {
				v30 = a1;
				break 'b5;
			}
		} else {
			v30 = a1;
			break 'b5;
		}
	}
	'b8: {
		if ((v30 == a2)) {
			v36 = 4294967295u32;
			break 'b8;
		} else {
			'b12: {
				if ((v30 < a2)) {
					(v38, v39, v40, v41) = (v30, v11, 0u64, v17);
					'l11: loop {
						'b15: {
							v44 = (((a0.wrapping_add(((v38 as u64))) as u64)) as *const u8).read_unaligned();
							v45 = (v44 as u32);
							v46 = v45.wrapping_sub(48u32);
							if ((v46 < 10u32)) {
								v63 = v46;
								break 'b15;
							} else {
								v60 = ((v45 | 32u32)).wrapping_sub(97u32);
								if ((v60 < 6u32)) {
									v66 = v60.wrapping_add(10u32);
									v63 = v66;
									break 'b15;
								} else {
									v63 = 16u32;
									break 'b15;
								}
							}
						}
						'b20: {
							if ((v63 == 16u32)) {
								v69 = orr_r(v39, v4);
								(v76, v77, v78) = (v69, v40, 4294967295u32);
								break 'b20;
							} else {
								v71 = v40.wrapping_mul(16u64);
								v73 = v71.wrapping_add(((v63 as u64)));
								if ((v73 > 4294967295u64)) {
									v82 = orr_r(v39, v4);
									(v76, v77, v78) = (v82, v73, 4294967295u32);
									break 'b20;
								} else {
									(v76, v77, v78) = (v39, v73, v41);
									break 'b20;
								}
							}
						}
						v79 = bic_r(v4, v76);
						v80 = any(&v79);
						if v80 {
							v86 = if any(&v79) { v38.wrapping_add(1u32) } else { v38 };
							if v80 {
								if ((v86 < a2)) {
									(v38, v39, v40, v41) = (v86, v76, v77, v78);
									continue 'l11;
								} else {
									(v49, v50, v51) = (v76, v77, v78);
									break 'b12;
								}
							} else {
								(v49, v50, v51) = (v76, v77, v78);
								break 'b12;
							}
						} else {
							(v49, v50, v51) = (v76, v77, v78);
							break 'b12;
						}
					}
				} else {
					(v49, v50, v51) = (v11, 0u64, v17);
					break 'b12;
				}
			}
			v52 = bic_r(v4, v49);
			v54 = if any(&v52) { ((v50 as u32)) } else { v51 };
			v36 = v54;
			break 'b8;
		}
	}
	return v36;
}

/// `rl_cell`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie1aa9201ff58d32b(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v8: R<1>;
	let mut v10: i64;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v56: R<2>;
	let mut v60: R<2>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v63: R<2>;
	let mut v67: u32;
	let mut v68: R<2>;
	let mut v70: u64;
	let mut v133: u64;
	let mut v71: R<2>;
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v75: u64;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v134: u64;
	let mut v89: R<2>;
	let mut v135: u64;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<2>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v102: R<2>;
	let mut v106: R<2>;
	let mut v120: R<1>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v127: R<1>;
	let mut v129: R<2>;
	let mut v109: R<2>;
	let mut v112: u32;
	'b5: {
		v1 = k;
		v8 = R([vdupq_n_u32(0); 1]);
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
				v31 = ie1b43c6c3e1c00b1(cx, fp.wrapping_add(9216), v1, a1, a2, a5);
				v33 = cne_r(v31, splat(4294967295u32 as u32));
				v34 = and_r(v1, v33);
				v35 = any(&v34);
				if v35 {
					'b9: {
						v41 = i04206014f8d441b1(cx, fp.wrapping_add(18944), v34, a0, a3, a4);
						v42 = fla((fp as u64).wrapping_add(15616), 80);
						v43 = (l64(a0)[first(&v34) & 7] as u64);
						v45 = eq64(a0, splat64(v43 as u64));
						v46 = bic_r(v34, v45);
						v47 = any(&v46);
						if v47 {
							icd2307a64da2c4b5(cx, fp.wrapping_add(18944), v34, a0, v41);
							v56 = fla((fp as u64).wrapping_add(27648), 80);
							cpyb((fp as u64).wrapping_add(15616), (fp as u64).wrapping_add(27648), &v34, 80);
							break 'b9;
						} else {
							id0c556777846919c(cx, fp.wrapping_add(18944), v34, v43, v41);
							v60 = fla((fp as u64).wrapping_add(27648), 80);
							cpyb((fp as u64).wrapping_add(15616), (fp as u64).wrapping_add(27648), &v34, 80);
							break 'b9;
						}
					}
					v63 = i807e0ae184dc55f4(cx, fp.wrapping_add(18944), v34, v42, a4, v31);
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
								v68 = fla((fp as u64).wrapping_add(7168), 4);
								v70 = ((v67 as u64)).wrapping_mul(8u64);
								v133 = v70.wrapping_shl(5u64 as u32);
								v71 = add64(v68, splat64(v133 as u64));
								v72 = 11u32.wrapping_add(v67);
								v73 = i04206014f8d441b1(cx, fp.wrapping_add(18944), v52, a0, a3, a4);
								v74 = fla((fp as u64).wrapping_add(15616), 80);
								v75 = (l64(a0)[first(&v52) & 7] as u64);
								v77 = eq64(a0, splat64(v75 as u64));
								v78 = bic_r(v52, v77);
								v79 = any(&v78);
								if v79 {
									icd2307a64da2c4b5(cx, fp.wrapping_add(18944), v52, a0, v73);
									v102 = fla((fp as u64).wrapping_add(27648), 80);
									cpyb((fp as u64).wrapping_add(15616), (fp as u64).wrapping_add(27648), &v52, 80);
									break 'b20;
								} else {
									id0c556777846919c(cx, fp.wrapping_add(18944), v52, v75, v73);
									v106 = fla((fp as u64).wrapping_add(27648), 80);
									cpyb((fp as u64).wrapping_add(15616), (fp as u64).wrapping_add(27648), &v52, 80);
									break 'b20;
								}
							}
							v109 = i807e0ae184dc55f4(cx, fp.wrapping_add(18944), v52, v74, a4, splat(v72 as u32));
							{ let v: R<2> = v109; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v133 as u64))).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v52, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v133 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v133 as u64))).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v52, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v133 as u64))).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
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
				v87 = lda_u32_o(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v52);
				v88 = fla((fp as u64).wrapping_add(7168), 4);
				v134 = (fp as u64).wrapping_add(7168);
				v89 = fla((fp as u64).wrapping_add(8192), 4);
				v135 = (fp as u64).wrapping_add(8192);
				v90 = ia4e4c933c8233f7b(cx, fp.wrapping_add(9216), v52, a0, v87, v134, v135);
				v92 = ceq_r(v90, R([vdupq_n_u32(0); 1]));
				v93 = and_r(v52, v92);
				v94 = bsl_w(v93, splat64((0i64 as i64) as u64), v51);
				v95 = orr_r(v50, v93);
				v96 = bic_r(v52, v95);
				v97 = any(&v96);
				if v97 {
					v120 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(8192)).wrapping_add(0) as *const u32).add(8 * r))));
					v121 = i53d719770e619f85(cx, fp.wrapping_add(9216), v96, a0, v120);
					v122 = fla((fp as u64).wrapping_add(8320), 4);
					v123 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(8320)).wrapping_add(0) as *const u32).add(8 * r))));
					v127 = lda_u32_o(add64(v121, cat_w(add_r(v123, splat(324u32 as u32)), R([vdupq_n_u32(0); 1]))), v96);
					v129 = bsl_w(v96, cat_w(v127, R([vdupq_n_u32(0); 1])), v94);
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
			v37 = i7d9ce0eeb72e544d(cx, fp.wrapping_add(0), v1, v20, v24, a2, a3, a4, a5);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `rl_col`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie1b43c6c3e1c00b1(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v40: R<1>;
	let mut v38: R<1>;
	'b3: {
		v0 = k;
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			v23 = lda_u32_o(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
			v25 = cne_r(v23, splat(1u32 as u32));
			v26 = and_r(v0, v25);
			v27 = bic_r(v0, v26);
			v29 = ceq_r(a2, splat(0u32 as u32));
			v30 = bic_r(v27, v29);
			v32 = ceq_r(a2, splat(1u32 as u32));
			v33 = bic_r(v30, v32);
			v36 = bsl_r(v27, bsl_r(v30, bsl_r(v33, splat(4294967295u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), a2);
			v40 = v36;
			break 'b3;
		} else {
			v38 = id7ac07b92e2cca31(cx, fp.wrapping_add(0), v0, v11, a1, a2);
			v40 = v38;
			break 'b3;
		}
	}
	return v40;
}

/// `wave_retract_header`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie1b6cf61c6a413cd(cx: Cx) {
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
	i1ba08cb979d00457(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `ch_measure`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie1fd3f4407d6ecc8(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>) {
	let mut v5: R<1>;
	let mut v16: R<1>;
	let mut v28: u32;
	let mut v30: u32;
	let mut v32: R<1>;
	let mut v34: R<2>;
	let mut v36: R<1>;
	let mut v38: R<2>;
	let mut v40: R<1>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v93: R<1>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v118: R<2>;
	let mut v120: u32;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v128: R<1>;
	let mut v131: R<2>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v218: i64;
	let mut v219: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v152: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v172: R<2>;
	let mut v174: u32;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v197: R<2>;
	let mut v198: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v207: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v248: R<1>;
	let mut v251: R<1>;
	let mut v215: R<1>;
	v5 = k;
	v16 = R([vdupq_n_u32(0); 1]);
	v28 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
	v30 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v32 = add_r(splat(2784u32 as u32), mul_r(splat(16u32 as u32), a2));
	v34 = add64(splat64(a1 as u64), cat_w(v32, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v32); stj_u32(v5, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v36 = add_r(v32, splat(4u32 as u32));
	v38 = add64(splat64(a1 as u64), cat_w(v36, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v36); stj_u32(v5, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v40 = add_r(v32, splat(8u32 as u32));
	v42 = add64(splat64(a1 as u64), cat_w(v40, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v40); stj_u32(v5, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v44 = add_r(v32, splat(12u32 as u32));
	v46 = add64(splat64(a1 as u64), cat_w(v44, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v44); stj_u32(v5, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v48 = i50a8eb0d8f47120d(cx, fp.wrapping_add(12288), v5, splat64(a0 as u64), a2);
	v50 = ceq_r(v48, splat(4294967295u32 as u32));
	v51 = and_r(v5, v50);
	v52 = bic_r(v5, v51);
	v53 = any(&v52);
	if v53 {
		v55 = id802ef39316727ca(cx, fp.wrapping_add(22016), v52, a0, splat(v28 as u32), a2);
		v56 = fla((fp as u64).wrapping_add(18688), 80);
		id0c556777846919c(cx, fp.wrapping_add(22016), v52, a0, v55);
		v58 = fla((fp as u64).wrapping_add(30720), 80);
		cpyb((fp as u64).wrapping_add(18688), (fp as u64).wrapping_add(30720), &v52, 80);
		v60 = i807e0ae184dc55f4(cx, fp.wrapping_add(22016), v52, v56, a2, splat(0u32 as u32));
		v61 = id802ef39316727ca(cx, fp.wrapping_add(22016), v52, a0, splat(v28 as u32), a2);
		id0c556777846919c(cx, fp.wrapping_add(22016), v52, a0, v61);
		cpyb((fp as u64).wrapping_add(18688), (fp as u64).wrapping_add(30720), &v52, 80);
		v64 = i807e0ae184dc55f4(cx, fp.wrapping_add(22016), v52, v56, a2, splat(1u32 as u32));
		v65 = id7402e4e13bd99ab(cx, fp.wrapping_add(12288), v52, a0, a1, v60, v64);
		v66 = ic1704e36f29f8472(cx, fp.wrapping_add(12288), v52, a0, v60, v64, true, (0i64 as i64), (0i64 as i64));
		(v69, v70, v71, v72, v73, v74, v75, v76, v77, v78) = (v52, v66, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v79 = any(&v69);
				if v79 {
					v88 = cne_r(v70, splat(4294967295u32 as u32));
					v89 = and_r(v69, v88);
					v90 = any(&v89);
					if v90 {
						'b15: {
							v93 = id802ef39316727ca(cx, fp.wrapping_add(29696), v89, a0, splat(v30 as u32), v70);
							v94 = fla((fp as u64).wrapping_add(26368), 80);
							id0c556777846919c(cx, fp.wrapping_add(29696), v89, a0, v93);
							v96 = fla((fp as u64).wrapping_add(38400), 80);
							cpyb((fp as u64).wrapping_add(26368), (fp as u64).wrapping_add(38400), &v89, 80);
							v98 = i807e0ae184dc55f4(cx, fp.wrapping_add(29696), v89, v94, v70, splat(2u32 as u32));
							v99 = bsl_w(v89, v98, v71);
							v100 = id802ef39316727ca(cx, fp.wrapping_add(29696), v89, a0, splat(v30 as u32), v70);
							id0c556777846919c(cx, fp.wrapping_add(29696), v89, a0, v100);
							cpyb((fp as u64).wrapping_add(26368), (fp as u64).wrapping_add(38400), &v89, 80);
							v103 = i807e0ae184dc55f4(cx, fp.wrapping_add(29696), v89, v94, v70, splat(3u32 as u32));
							v104 = bsl_w(v89, v103, v72);
							v105 = bsl_r(v89, splat(if false { u32::MAX } else { 0 }), v73);
							v106 = ie2c84b5621fd3da6(cx, fp.wrapping_add(12288), v89, a0, v60, v64, v99, v104);
							v108 = bsl_r(v89, add_r(v74, splat(1u32 as u32)), v74);
							v109 = cgt_r(v106, splat(16u32 as u32));
							v112 = and_r(v109, ceq_r(v75, splat(0u32 as u32)));
							v113 = and_r(v89, v112);
							v114 = bsl_r(v113, splat(2u32 as u32), v75);
							v115 = id802ef39316727ca(cx, fp.wrapping_add(22016), v89, a0, splat(v30 as u32), v70);
							id0c556777846919c(cx, fp.wrapping_add(22016), v89, a0, v115);
							cpyb((fp as u64).wrapping_add(18688), (fp as u64).wrapping_add(30720), &v89, 80);
							v118 = i807e0ae184dc55f4(cx, fp.wrapping_add(22016), v89, v56, v70, splat(4u32 as u32));
							v120 = (((a1.wrapping_add(440u64) as u64)) as *const u32).read_unaligned();
							v123 = eq64(v118, splat64(((v120 as i64)) as u64));
							v124 = and_r(v89, v123);
							v125 = any(&v124);
							if v125 {
								'b18: {
									v128 = id802ef39316727ca(cx, fp.wrapping_add(22016), v124, a0, splat(v30 as u32), v70);
									id0c556777846919c(cx, fp.wrapping_add(22016), v124, a0, v128);
									cpyb((fp as u64).wrapping_add(18688), (fp as u64).wrapping_add(30720), &v124, 80);
									v131 = i807e0ae184dc55f4(cx, fp.wrapping_add(22016), v124, v56, v70, splat(5u32 as u32));
									v133 = ceq_r(v106, splat(0u32 as u32));
									v134 = bic_r(v124, v133);
									v137 = i6b48556d646065d9(cx, fp.wrapping_add(12288), v124, a1, v131, bsl_r(v134, sub_r(v106, splat(1u32 as u32)), splat(0u32 as u32)));
									v139 = cne_r(v137, splat(4294967295u32 as u32));
									v140 = and_r(v124, v139);
									v141 = bic_r(v124, v139);
									v142 = any(&v140);
									if v142 {
										v152 = i173d08f7fbc9f7f2(cx, fp.wrapping_add(12288), v140, a1, v137);
										v154 = cgt_r(v152, v106);
										v155 = bic_r(v140, v154);
										v158 = bsl_r(v140, add_r(v76, bsl_r(v155, v106, v152)), v76);
										v161 = v158;
										break 'b18;
									} else {
										v161 = v76;
										break 'b18;
									}
								}
								v163 = ceq_r(v114, splat(0u32 as u32));
								v164 = and_r(v141, v163);
								v165 = bsl_r(v164, splat(10u32 as u32), v114);
								(v145, v146, v147) = (v124, v161, v165);
								break 'b15;
							} else {
								(v145, v146, v147) = (v16, v76, v114);
								break 'b15;
							}
						}
						'b24: {
							v148 = bic_r(v89, v145);
							v149 = bic_r(v148, v51);
							v150 = any(&v149);
							if v150 {
								v168 = bsl_r(v149, add_r(v146, v106), v146);
								v169 = id802ef39316727ca(cx, fp.wrapping_add(22016), v149, a0, splat(v30 as u32), v70);
								id0c556777846919c(cx, fp.wrapping_add(22016), v149, a0, v169);
								cpyb((fp as u64).wrapping_add(18688), (fp as u64).wrapping_add(30720), &v149, 80);
								v172 = i807e0ae184dc55f4(cx, fp.wrapping_add(22016), v149, v56, v70, splat(4u32 as u32));
								v174 = (((a1.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
								v177 = eq64(v172, splat64(((v174 as i64)) as u64));
								v178 = and_r(v149, v177);
								v179 = orr_r(v145, v178);
								v180 = bic_r(v149, v179);
								v181 = bic_r(v180, v51);
								v182 = any(&v181);
								if v182 {
									v193 = bsl_r(v181, add_r(v77, splat(1u32 as u32)), v77);
									v194 = id802ef39316727ca(cx, fp.wrapping_add(22016), v181, a0, splat(v30 as u32), v70);
									id0c556777846919c(cx, fp.wrapping_add(22016), v181, a0, v194);
									cpyb((fp as u64).wrapping_add(18688), (fp as u64).wrapping_add(30720), &v181, 80);
									v197 = i807e0ae184dc55f4(cx, fp.wrapping_add(22016), v181, v56, v70, splat(5u32 as u32));
									v198 = i067df48eef16ca5c(cx, fp.wrapping_add(12288), v181, a1, v197, v106);
									v200 = ceq_r(v198, splat(4294967295u32 as u32));
									v201 = and_r(v181, v200);
									v202 = bic_r(v181, v200);
									v204 = bsl_r(v201, add_r(v78, splat(1u32 as u32)), v78);
									v205 = ceq_r(v65, R([vdupq_n_u32(0); 1]));
									v207 = and_r(v205, cne_r(v198, splat(6u32 as u32)));
									v210 = and_r(v207, ceq_r(v147, splat(0u32 as u32)));
									v211 = and_r(v202, v210);
									v212 = bsl_r(v211, splat(3u32 as u32), v147);
									(v185, v186, v187, v188) = (v212, v168, v193, v204);
									break 'b24;
								} else {
									(v185, v186, v187, v188) = (v147, v168, v77, v78);
									break 'b24;
								}
							} else {
								(v185, v186, v187, v188) = (v147, v146, v77, v78);
								break 'b24;
							}
						}
						v189 = bic_r(v89, v51);
						v190 = any(&v189);
						if v190 {
							v215 = i4ba38a12dfeaee6d(cx, fp.wrapping_add(12288), v189, a0, v60, v64, v105, v99, v104);
							(v69, v70, v71, v72, v73, v74, v75, v76, v77, v78) = (v189, v215, v99, v104, v105, v108, v185, v186, v187, v188);
							continue 'l3;
						} else {
							(v81, v82, v83, v84, v85) = (v108, v185, v186, v187, v188);
							break 'b8;
						}
					} else {
						(v81, v82, v83, v84, v85) = (v74, v75, v76, v77, v78);
						break 'b8;
					}
				} else {
					(v81, v82, v83, v84, v85) = (v74, v75, v76, v77, v78);
					break 'b8;
				}
			}
			if v53 {
				'b21: {
					v218 = ((-1i64 as i32) as i64);
					v219 = i4e85b589d89afe5a(cx, fp.wrapping_add(12288), v52, a0, v60, v64, v218, v218);
					v221 = cgt_r(v81, splat(64u32 as u32));
					v222 = and_r(v52, v221);
					v223 = bic_r(v52, v221);
					v224 = bsl_r(v222, splat(1u32 as u32), v82);
					v225 = cgt_r(v219, splat(16u32 as u32));
					v228 = and_r(v225, ceq_r(v224, splat(0u32 as u32)));
					v229 = and_r(v223, v228);
					v230 = bsl_r(v229, splat(2u32 as u32), v224);
					v232 = cne_r(v230, splat(0u32 as u32));
					v233 = and_r(v52, v232);
					v234 = any(&v233);
					if v234 {
						{ let i = words1(v44); stj_u32(v233, v230, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v238 = orr_r(v51, v233);
						v241 = v238;
						break 'b21;
					} else {
						v241 = v51;
						break 'b21;
					}
				}
				v242 = bic_r(v52, v241);
				v243 = any(&v242);
				if v243 {
					v245 = v65;
					v246 = bic_r(v242, v245);
					v248 = add_r(v81, bsl_r(v246, splat(1u32 as u32), splat(0u32 as u32)));
					v251 = add_r(splat(12u32 as u32), mul_r(splat(8u32 as u32), add_r(v248, splat(1u32 as u32))));
					{ let i = words1(v32); stj_u32(v242, add_r(v251, mul_r(splat(4u32 as u32), add_r(v83, v219))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					{ let i = words1(v36); stj_u32(v242, bsl_r(v246, add_r(splat(2u32 as u32), v84), splat(1u32 as u32)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					{ let i = words1(v40); stj_u32(v242, orr_r(v248, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(v85.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `rl_head`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie22dda4f9b98a316(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v11: u32;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v15 = (l64(a0)[first(&v0) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v21 = ceq_r(a2, splat(0u32 as u32));
				v24 = orr_r(v21, ceq_r(a2, splat(4u32 as u32)));
				v25 = and_r(v0, v24);
				v26 = any(&v25);
				if v26 {
					v38 = lda_u32_o(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v25);
					(v41, v42) = (v25, v38);
					break 'b6;
				} else {
					(v41, v42) = (v5, splat(v11 as u32));
					break 'b6;
				}
			}
			v43 = bic_r(v0, v41);
			v44 = any(&v43);
			if v44 {
				'b11: {
					v47 = ceq_r(a2, splat(1u32 as u32));
					v48 = and_r(v43, v47);
					v49 = any(&v48);
					if v49 {
						v58 = lda_u32_o(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v48);
						v59 = bsl_r(v48, v58, v42);
						v60 = orr_r(v41, v48);
						(v63, v64) = (v60, v59);
						break 'b11;
					} else {
						(v63, v64) = (v41, v42);
						break 'b11;
					}
				}
				v65 = bic_r(v43, v63);
				v66 = any(&v65);
				if v66 {
					'b16: {
						v69 = R(core::array::from_fn::<_, 1, _>(|r| vcgtq_s32(vreinterpretq_s32_u32(a3.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
						v70 = and_r(v65, v69);
						v71 = bic_r(v65, v69);
						v72 = any(&v70);
						if v72 {
							v81 = lda_u32_o(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v70);
							v84 = v81;
							break 'b16;
						} else {
							v84 = splat(v11 as u32);
							break 'b16;
						}
					}
					'b19: {
						v85 = any(&v71);
						if v85 {
							v93 = lda_u32_o(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v71);
							v94 = bsl_r(v71, v93, v84);
							v97 = v94;
							break 'b19;
						} else {
							v97 = v84;
							break 'b19;
						}
					}
					v98 = bsl_r(v65, v97, v64);
					v30 = v98;
					break 'b5;
				} else {
					v30 = v64;
					break 'b5;
				}
			} else {
				v30 = v42;
				break 'b5;
			}
		} else {
			v28 = i2dc5236da93a754f(cx, fp.wrapping_add(0), v0, v15, a1, a2, a3);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `wv_xv`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2467c4bc258ead2(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v26: u32;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: u32;
	let mut v37: R<2>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	'b3: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v13 = 0i64;
		v15 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(272u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(276u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(280u64) as u64)) as *const u32).read_unaligned();
		v26 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a2)));
		v27 = add_r(a1, splat(v26 as u32));
		v30 = ldg_u32_o((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v0, v27), 1);
		v32 = ceq_r(v30, splat(1u32 as u32));
		v33 = and_r(v0, v32);
		v34 = any(&v33);
		if v34 {
			v36 = i851424c887348da7(cx, fp.wrapping_add(10752), v33, a0, a2);
			v37 = i618d16d72f6a325b(cx, fp.wrapping_add(10752), v33, a0, v17, v19, v21, v23, v36);
			(v40, v41) = (v33, v37);
			break 'b3;
		} else {
			(v40, v41) = (v4, splat64(v13 as u64));
			break 'b3;
		}
	}
	'b6: {
		v42 = bic_r(v0, v40);
		v43 = any(&v42);
		if v43 {
			v45 = iad2b4a8f9f2df089(cx, fp.wrapping_add(10752), v42, a0, v27);
			v46 = bsl_w(v42, v45, v41);
			v49 = v46;
			break 'b6;
		} else {
			v49 = v41;
			break 'b6;
		}
	}
	return v49;
}

/// `runs_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie250cbed1a946b99(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v13: u64;
	let mut v17: u8;
	let mut v21: R<1>;
	let mut v26: R<2>;
	let mut v36: R<2>;
	let mut v28: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
		if ((((v17 as u32)) != 0u32)) {
			v21 = mul_r(splat(8u32 as u32), a1);
			v26 = ldg_u64_o((0u64.wrapping_add((v13 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v21), 1);
			v36 = v26;
			break 'b3;
		} else {
			v28 = mul_r(splat(4u32 as u32), a1);
			v33 = ldg_u32_o((0u64.wrapping_add((v13 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v28), 1);
			v34 = sx64(v33);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `consolidate_digests`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie27ecbb16d1787ea(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(528);
		if ((v29 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v56 >= v61)) {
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
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v67 = iota(cx.lid0);
	v68 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	ic4479535de14740b(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `delta_guard_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2bfc471cd6de592(cx: &Cx, fp: *mut u8, k: R<1>, a24: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as u64);
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as *const u64).read_unaligned();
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
	let mut v5: R<1>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v54: u32;
	let mut v56: u32;
	let mut v58: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v93: u64;
	let mut v95: u64;
	let mut v97: u64;
	let mut v99: u64;
	let mut v103: R<1>;
	let mut v104: u32;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: bool;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v127: u64;
	let mut v131: u32;
	let mut v135: u32;
	let mut v137: i32;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v157: u32;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v152: u32;
	let mut v165: u32;
	let mut v179: u32;
	let mut v187: u32;
	v5 = k;
	v48 = (((a1 as u64)) as *const u32).read_unaligned();
	v50 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
	v58 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v68 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v70 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v72 = cne_r(a24, splat(0u32 as u32));
	v73 = and_r(v5, v72);
	v74 = bic_r(v5, v73);
	v75 = any(&v74);
	if v75 {
		v77 = (fp as u64).wrapping_add(7680);
		v78 = (fp as u64).wrapping_add(13312);
		i2f16f177c457bc02(cx, fp.wrapping_add(21504), v74);
		v80 = (fp as u64).wrapping_add(38400);
		core::ptr::copy((v80 as u64) as *const u8, (v78 as u64) as *mut u8, 176);
		core::ptr::copy((v78 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
		v83 = i66e97e4abdc83e73(cx, fp.wrapping_add(21504), v74, v77, v48);
		v84 = (fp as u64).wrapping_add(19200);
		core::ptr::write_bytes((v84 as u64) as *mut u8, 0, 32);
		(((v84 as u64)) as *mut u32).write_unaligned(v50);
		v87 = (fp as u64).wrapping_add(19204);
		(((v87 as u64)) as *mut u32).write_unaligned(v52);
		v89 = (fp as u64).wrapping_add(19208);
		(((v89 as u64)) as *mut u32).write_unaligned(v54);
		v91 = (fp as u64).wrapping_add(19212);
		(((v91 as u64)) as *mut u32).write_unaligned(v56);
		v93 = (fp as u64).wrapping_add(19216);
		(((v93 as u64)) as *mut u32).write_unaligned(v58);
		v95 = (fp as u64).wrapping_add(19220);
		(((v95 as u64)) as *mut u32).write_unaligned(v60);
		v97 = (fp as u64).wrapping_add(19224);
		(((v97 as u64)) as *mut u32).write_unaligned(v62);
		v99 = (fp as u64).wrapping_add(19228);
		(((v99 as u64)) as *mut u32).write_unaligned(v64);
		(v103, v104, v105) = (v74, 0u32, splat(if true { u32::MAX } else { 0 }));
		'l3: loop {
			'b8: {
				v106 = any(&v103);
				if v106 {
					'b9: {
						v115 = (v104 < v66);
						if v115 {
							v119 = bsl_r(v103, splat(if ((v104 < 8u32)) { u32::MAX } else { 0 }), splat(if v115 { u32::MAX } else { 0 }));
							v122 = v119;
							break 'b9;
						} else {
							v122 = splat(if v115 { u32::MAX } else { 0 });
							break 'b9;
						}
					}
					v123 = v122;
					v124 = and_r(v103, v123);
					v125 = any(&v124);
					if v125 {
						'b20: {
							v127 = v83.wrapping_add(320u64);
							v131 = (((v84.wrapping_add((((v104 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v135 = (((v127.wrapping_add(((4u32.wrapping_mul(v131) as u64))) as u64)) as *const u32).read_unaligned();
							v137 = (((v135 != 0u32)) as i32);
							if ((v137 == ((((((v68.wrapping_shr(v104 as u32) & 1u32)) != 0u32)) as i32)))) {
								v145 = bsl_r(v124, splat(if false { u32::MAX } else { 0 }), v105);
								v148 = v145;
								break 'b20;
							} else {
								v148 = v105;
								break 'b20;
							}
						}
						v149 = bic_r(v124, v73);
						v150 = any(&v149);
						if v150 {
							v152 = v104.wrapping_add(1u32);
							(v103, v104, v105) = (v149, v152, v148);
							continue 'l3;
						} else {
							v108 = v148;
							break 'b8;
						}
					} else {
						v108 = v105;
						break 'b8;
					}
				} else {
					v108 = v105;
					break 'b8;
				}
			}
			v109 = v108;
			v110 = and_r(v74, v109);
			v111 = orr_r(v73, v110);
			v112 = bic_r(v74, v111);
			v113 = any(&v112);
			if v113 {
				if v113 {
					if ((0u32 < v70)) {
						v157 = 0u32;
						'l21: loop {
							'b27: {
								if v113 {
									v165 = 0u32;
									'l26: loop {
										(((a2.wrapping_add((((v157.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))).wrapping_add(32u32).wrapping_add(v165) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
										if v113 {
											v179 = v165.wrapping_add(1u32);
											if v113 {
												if ((v179 < 32u32)) {
													v165 = v179;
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
							if v113 {
								v187 = v157.wrapping_add(1u32);
								if v113 {
									if ((v187 < v70)) {
										v157 = v187;
										continue 'l21;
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
	} else {
		return ;
	}
}

/// `i128_min`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2c29be29166d510(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64) {
	let mut v0: R<1>;
	let mut v6: i64;
	let mut v8: i64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: bool;
	let mut v16: bool;
	let mut v14: bool;
	let mut v18: bool;
	let mut v23: u64;
	let mut v27: i64;
	let mut v28: u64;
	let mut v33: u64;
	let mut v35: u64;
	'b3: {
		v0 = k;
		v6 = (((a1.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v8 = (((a0.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v9 = (((a1 as u64)) as *const u64).read_unaligned();
		v10 = (((a0 as u64)) as *const u64).read_unaligned();
		v11 = (v6 < v8);
		if v11 {
			v16 = v11;
			break 'b3;
		} else {
			v14 = (v6 == v8);
			if v14 {
				v18 = (v9 < v10);
				v16 = v18;
				break 'b3;
			} else {
				v16 = v14;
				break 'b3;
			}
		}
	}
	'b8: {
		if v16 {
			v23 = v9;
			break 'b8;
		} else {
			v23 = v10;
			break 'b8;
		}
	}
	'b11: {
		if v16 {
			v27 = v6;
			break 'b11;
		} else {
			v27 = v8;
			break 'b11;
		}
	}
	v28 = (fp as u64).wrapping_add(4096);
	(((v28.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v23);
	(((v28.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(v27);
	v33 = (fp as u64).wrapping_add(1024);
	core::ptr::copy((v28 as u64) as *const u8, (v33 as u64) as *mut u8, 16);
	v35 = (fp as u64).wrapping_add(1536);
	core::ptr::copy((v33 as u64) as *const u8, (v35 as u64) as *mut u8, 16);
	return ;
}

/// `ch_arity`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2c84b5621fd3da6(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v14: u32;
	let mut v40: R<1>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v38: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v65: R<1>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	'b3: {
		v1 = k;
		v14 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v14 == 4294967295u32)) {
			v40 = splat(0u32 as u32);
			break 'b3;
		} else {
			v18 = fla((fp as u64).wrapping_add(8192), 368);
			v19 = fla((fp as u64).wrapping_add(39680), 368);
			v20 = (fp as u64).wrapping_add(51456);
			i5b811087219a0c20(cx, fp.wrapping_add(75264), v1, a0, v14);
			v22 = (fp as u64).wrapping_add(93184);
			core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 368);
			cpy(at((fp as u64).wrapping_add(39680), iota(0), 368), [(v20 as u64); 8], &v1, 368);
			v25 = fla((fp as u64).wrapping_add(39984), 368);
			stj_u32(v1, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(39984)).wrapping_add(j as u64 * 368)) as *mut u8);
			v27 = fla((fp as u64).wrapping_add(39960), 368);
			stj_u64(v1, splat64(16u64 as u64), |j| (((fp as u64).wrapping_add(39960)).wrapping_add(j as u64 * 368)) as *mut u8);
			v29 = fla((fp as u64).wrapping_add(39944), 368);
			stj_u64(v1, a1, |j| (((fp as u64).wrapping_add(39944)).wrapping_add(j as u64 * 368)) as *mut u8);
			v31 = fla((fp as u64).wrapping_add(39952), 368);
			stj_u64(v1, a2, |j| (((fp as u64).wrapping_add(39952)).wrapping_add(j as u64 * 368)) as *mut u8);
			v33 = fla((fp as u64).wrapping_add(63488), 368);
			cpyb((fp as u64).wrapping_add(63488), (fp as u64).wrapping_add(39680), &v1, 368);
			v35 = fla((fp as u64).wrapping_add(19968), 368);
			cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(63488), &v1, 368);
			cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(19968), &v1, 368);
			v38 = i69a4c17ba567d3ca(cx, fp.wrapping_add(32768), v1, v18);
			(v42, v43, v44) = (v1, v38, splat(0u32 as u32));
			'l4: loop {
				v45 = any(&v42);
				if v45 {
					v48 = cne_r(v43, splat(4294967295u32 as u32));
					v49 = and_r(v42, v48);
					v50 = any(&v49);
					if v50 {
						'b11: {
							v53 = id802ef39316727ca(cx, fp.wrapping_add(42496), v49, a0, splat(v14 as u32), v43);
							v54 = fla((fp as u64).wrapping_add(39168), 80);
							id0c556777846919c(cx, fp.wrapping_add(42496), v49, a0, v53);
							v56 = fla((fp as u64).wrapping_add(51200), 80);
							cpyb((fp as u64).wrapping_add(39168), (fp as u64).wrapping_add(51200), &v49, 80);
							v58 = i807e0ae184dc55f4(cx, fp.wrapping_add(42496), v49, v54, v43, splat(2u32 as u32));
							v59 = eq64(v58, a3);
							v60 = v59;
							v61 = and_r(v49, v60);
							v62 = any(&v61);
							if v62 {
								v65 = id802ef39316727ca(cx, fp.wrapping_add(42496), v61, a0, splat(v14 as u32), v43);
								id0c556777846919c(cx, fp.wrapping_add(42496), v61, a0, v65);
								cpyb((fp as u64).wrapping_add(39168), (fp as u64).wrapping_add(51200), &v61, 80);
								v68 = i807e0ae184dc55f4(cx, fp.wrapping_add(42496), v61, v54, v43, splat(3u32 as u32));
								v70 = bsl_r(v61, eq64(v68, a4), v59);
								v73 = v70;
								break 'b11;
							} else {
								v73 = v59;
								break 'b11;
							}
						}
						v74 = v73;
						v75 = and_r(v49, v74);
						v77 = bsl_r(v75, add_r(v44, splat(1u32 as u32)), v44);
						if v50 {
							v79 = i69a4c17ba567d3ca(cx, fp.wrapping_add(32768), v49, v18);
							(v42, v43, v44) = (v49, v79, v77);
							continue 'l4;
						} else {
							v40 = v77;
							break 'b3;
						}
					} else {
						v40 = v44;
						break 'b3;
					}
				} else {
					v40 = v44;
					break 'b3;
				}
			}
		}
	}
	return v40;
}

/// `clif_f16_get`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2d35686c3667fd9(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v12: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v16: R<1>;
	let mut v19: u64;
	let mut v26: u64;
	let mut v24: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v41: R<2>;
	'b3: {
		v4 = k;
		v12 = 0u64;
		v13 = i6c8307ce4e80357b(cx, fp.wrapping_add(3072), v4, a0, a1, a2, a3);
		v14 = 1u32.wrapping_add(a3);
		v16 = icc9cfdc00c4cd5c8(cx, fp.wrapping_add(3072), v4, a0, a1, a2, v14, R(core::array::from_fn::<_, 1, _>(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
		if ((v13 >= 8u32)) {
			v19 = (!0u64);
			v26 = v19;
			break 'b3;
		} else {
			v24 = 1u64.wrapping_shl(((v13.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v26 = v24;
			break 'b3;
		}
	}
	'b6: {
		v29 = i3e31df5fbb8a8c8a(cx, fp.wrapping_add(5120), v4, a0, v16, mul_r(and_r(a4, splat(1023u32 as u32)), splat(v13 as u32)), 8u32);
		v30 = and_r(v29, splat64(v26 as u64));
		v32 = eq64(v30, splat64(v26 as u64));
		v33 = and_r(v4, v32);
		v34 = bic_r(v4, v32);
		v35 = any(&v33);
		if v35 {
			v38 = ibaf4023f3acc3e70(cx, fp.wrapping_add(3072), v33, a0, a1, a2, a3.wrapping_add(1u32), a4);
			v41 = v38;
			break 'b6;
		} else {
			v41 = splat64(v12 as u64);
			break 'b6;
		}
	}
	return bsl_w(v34, v30, v41);
}

/// `enc_rel`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2dff35391d317a7(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v2: R<1>;
	let mut v16: u32;
	let mut v14: bool;
	let mut v26: u32;
	let mut v18: bool;
	let mut v19: u32;
	let mut v21: bool;
	let mut v39: bool;
	let mut v35: u8;
	let mut v37: bool;
	let mut v56: u8;
	let mut v40: bool;
	let mut v42: u32;
	let mut v49: u32;
	'b3: {
		v2 = k;
		if ((a2 == 0u32)) {
			v16 = 0u32;
			break 'b3;
		} else {
			'b6: {
				v14 = (a1 < 8u32);
				if v14 {
					v26 = a1;
					break 'b6;
				} else {
					v26 = 8u32;
					break 'b6;
				}
			}
			'b10: {
				if ((0u32 < v26)) {
					(v18, v19) = (false, 0u32);
					'l9: loop {
						'b15: {
							if v18 {
								v39 = v18;
								break 'b15;
							} else {
								v35 = (((a0.wrapping_add(((48u32.wrapping_add(v19) as u64))) as u64)) as *const u8).read_unaligned();
								v37 = (((v35 as u32)) == a2);
								v39 = v37;
								break 'b15;
							}
						}
						v40 = any(&v2);
						if v40 {
							v42 = v19.wrapping_add(1u32);
							if v40 {
								'b24: {
									if v14 {
										v49 = a1;
										break 'b24;
									} else {
										v49 = 8u32;
										break 'b24;
									}
								}
								if ((v42 < v49)) {
									(v18, v19) = (v39, v42);
									continue 'l9;
								} else {
									v21 = v39;
									break 'b10;
								}
							} else {
								v21 = v39;
								break 'b10;
							}
						} else {
							v21 = v39;
							break 'b10;
						}
					}
				} else {
					v21 = false;
					break 'b10;
				}
			}
			if ((!v21)) {
				v16 = 2u32;
				break 'b3;
			} else {
				v56 = (((a0.wrapping_add(48u64) as u64)) as *const u8).read_unaligned();
				if ((((v56 as u32)) == 0u32)) {
					v16 = 1u32;
					break 'b3;
				} else {
					v16 = 0u32;
					break 'b3;
				}
			}
		}
	}
	return v16;
}

/// `wv_rhead`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie30eeb96436d60c4(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: i32) -> u32 {
	let mut v0: R<1>;
	let mut v15: u64;
	let mut v16: u32;
	let mut v22: u32;
	let mut v30: u32;
	let mut v39: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v36: u32;
	let mut v37: bool;
	let mut v46: bool;
	let mut v42: u64;
	let mut v43: u32;
	let mut v44: bool;
	let mut v54: u32;
	let mut v56: u32;
	'b3: {
		v0 = k;
		v15 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v16 = 8u32.wrapping_mul(a1);
		v22 = (((v15.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v16.wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v22 != 4294967295u32)) {
			v30 = (((v15.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v16.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v39 = v30;
			break 'b3;
		} else {
			'b6: {
				v32 = a0.wrapping_add(208u64);
				v33 = (fp as u64).wrapping_add(10752);
				core::ptr::copy((v32 as u64) as *const u8, (v33 as u64) as *mut u8, 56);
				v35 = (fp as u64).wrapping_add(10792);
				v36 = (((v35 as u64)) as *const u32).read_unaligned();
				v37 = (v36 <= 1u32);
				if v37 {
					v46 = v37;
					break 'b6;
				} else {
					v42 = (fp as u64).wrapping_add(10796);
					v43 = (((v42 as u64)) as *const u32).read_unaligned();
					v44 = (v43 == 2u32);
					v46 = v44;
					break 'b6;
				}
			}
			if ((!v46)) {
				v54 = (((v15.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v16.wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v39 = v54;
				break 'b3;
			} else {
				v56 = ia8df127440206fec(cx, fp.wrapping_add(10752), v0, v15, a1, a2, a3);
				v39 = v56;
				break 'b3;
			}
		}
	}
	return v39;
}


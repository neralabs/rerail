//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `merge_enc_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1e1a045348d2b91(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v40: u64;
	let mut v41: u32;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: u64;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v61: u32;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v65: u32;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: u64;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: u64;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v85: R<2>;
	let mut v89: R<2>;
	let mut v94: R<2>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v101: R<1>;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	'b5: {
		v2 = k;
		v11 = (l64(a0)[first(&v2)] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = (l64(a3)[first(&v2)] as u64);
		v17 = eq64(a3, splat64(v15 as u64));
		v18 = bic_r(v2, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = fla(cx.fp as u64 + 7424, 208);
				v23 = fla(cx.fp as u64 + 14080, 208);
				v24 = any(&v14);
				if v24 {
					i5f854234a383bb7b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, a1, a2, false);
					v31 = fla(cx.fp as u64 + 51712, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 51712), &v2, 208);
					break 'b6;
				} else {
					i545baff063c5e294(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v11, a1, a2, false);
					v35 = fla(cx.fp as u64 + 51712, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 51712), &v2, 208);
					break 'b6;
				}
			}
			'b9: {
				cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v2, 208);
				v39 = fla(cx.fp as u64 + 20736, 64);
				v40 = a1.wrapping_add(4u64);
				v41 = (((v40 as u64)) as *const u32).read_unaligned();
				v42 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v41 as u32));
				v43 = fla(cx.fp as u64 + 7628, 208);
				v44 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v45 = fla(cx.fp as u64 + 22784, 64);
				v46 = (l64(v42)[first(&v2)] as u64);
				v48 = eq64(v42, splat64(v46 as u64));
				v49 = bic_r(v2, v48);
				v50 = any(&v49);
				if v50 {
					i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v42, v44);
					v53 = fla(cx.fp as u64 + 35328, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 35328), &v2, 64);
					break 'b9;
				} else {
					i09fd42ab084cf8ab(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v46, v44);
					v57 = fla(cx.fp as u64 + 35328, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 35328), &v2, 64);
					break 'b9;
				}
			}
			'b12: {
				cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v2, 64);
				v61 = (((v40 as u64)) as *const u32).read_unaligned();
				v62 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v61 as u32));
				v63 = fla(cx.fp as u64 + 25088, 104);
				v65 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v66 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v65 as u32));
				v67 = fla(cx.fp as u64 + 32256, 64);
				cpyb((cx.fp as u64 + 32256), (cx.fp as u64 + 20736), &v2, 64);
				v69 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
				v71 = lda_u32(add64(v69, splat64(4u64 as u64)), v2);
				v72 = fla(cx.fp as u64 + 28416, 104);
				v73 = (l64(v66)[first(&v2)] as u64);
				v75 = eq64(v66, splat64(v73 as u64));
				v76 = bic_r(v2, v75);
				v77 = (l64(v22)[first(&v2)] as u64);
				v79 = eq64(v22, splat64(v77 as u64));
				v80 = bic_r(v2, v79);
				v81 = orr_r(v76, v80);
				v82 = any(&v81);
				if v82 {
					ia4452e9f9b84b087(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v66, v22, v71);
					v85 = fla(cx.fp as u64 + 57856, 104);
					cpyb((cx.fp as u64 + 28416), (cx.fp as u64 + 57856), &v2, 104);
					break 'b12;
				} else {
					i6018827197471ebe(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v73, v77, v71);
					v89 = fla(cx.fp as u64 + 57856, 104);
					cpyb((cx.fp as u64 + 28416), (cx.fp as u64 + 57856), &v2, 104);
					break 'b12;
				}
			}
			cpyb((cx.fp as u64 + 25088), (cx.fp as u64 + 28416), &v2, 104);
			cpyb((cx.fp as u64 + 32256), (cx.fp as u64 + 20736), &v2, 64);
			v94 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
			v96 = lda_u32(add64(v94, splat64(8u64 as u64)), v2);
			v98 = cne_r(v96, splat(0u32 as u32));
			v99 = bic_r(v2, v98);
			v100 = fla(cx.fp as u64 + 25188, 104);
			v101 = ld_u32(((cx.fp as u64 + 25188)) as *const u8, iota(0), 104);
			v102 = fla(cx.fp as u64 + 25176, 104);
			v103 = ld_u32(((cx.fp as u64 + 25176)) as *const u8, iota(0), 104);
			v105 = bsl_r(v99, mul_r(v101, v103), splat(0u32 as u32));
			v28 = v105;
			break 'b5;
		} else {
			v26 = i7cd345cfd9b6de02(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v11, a1, a2, v15, a4, a5);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `wv_key_lowest`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2168281f2fdf5c2(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v12: u32;
	let mut v14: i64;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v85: R<2>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: u64;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v156: R<2>;
	let mut v160: R<2>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v117: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<2>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v127: R<1>;
	let mut v128: R<2>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v184: bool;
	let mut v129: bool;
	let mut v143: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v186: R<1>;
	let mut v131: R<1>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v137: R<1>;
	let mut v138: R<2>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v187: R<1>;
	let mut v140: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<2>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<2>;
	let mut v218: bool;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<2>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v246: R<1>;
	let mut v247: R<2>;
	let mut v250: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v266: R<1>;
	let mut v269: R<2>;
	let mut v271: R<1>;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v277: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: bool;
	let mut v286: R<1>;
	let mut v287: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v298: R<1>;
	let mut v299: R<2>;
	let mut v303: R<1>;
	let mut v308: R<2>;
	let mut v310: R<1>;
	let mut v313: R<1>;
	let mut v314: R<2>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v315: bool;
	let mut v333: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: bool;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v329: R<1>;
	'b5: {
		v4 = k;
		v12 = 0u32;
		v14 = 0i64;
		v26 = (l64(a0)[first(&v4)] as u64);
		v28 = eq64(a0, splat64(v26 as u64));
		v29 = bic_r(v4, v28);
		v30 = any(&v29);
		if v30 {
			v33 = ceq_r(a5, splat(4294967295u32 as u32));
			v34 = and_r(v4, v33);
			v35 = bic_r(v4, v34);
			v36 = any(&v35);
			if v36 {
				(v44, v45, v46, v47, v48, v49, v50, v51, v52) = (v35, splat(0u32 as u32), splat(v12 as u32), splat(0u32 as u32), splat(v12 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
				'l6: loop {
					'b11: {
						v53 = any(&v44);
						if v53 {
							v61 = add64(a0, splat64(176u64 as u64));
							v62 = lda_u64(v61, v44);
							v66 = lda_u32(add64(v62, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v44);
							v67 = bsl_r(v44, v66, v46);
							v68 = clt_r(v45, v67);
							v71 = and_r(v68, clt_r(v47, splat(2u32 as u32)));
							v72 = and_r(v44, v71);
							v73 = any(&v72);
							if v73 {
								'b16: {
									v76 = add64(a0, splat64(184u64 as u64));
									v77 = lda_u64(v76, v72);
									v78 = iab15371d32a369ec(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v72, v77, a2, v45);
									v79 = ceq_r(v78, splat(4294967295u32 as u32));
									v80 = v79;
									v81 = bic_r(v72, v80);
									v82 = any(&v81);
									if v82 {
										v85 = lda_u64(v61, v81);
										v90 = bsl_r(v81, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v45)))), v48);
										v93 = lda_u32(add64(v85, cat_w(v90, R([vdupq_n_u32(0); 1]))), v81);
										v95 = bsl_r(v81, cne_r(v93, splat(1u32 as u32)), v79);
										(v98, v99) = (v95, v90);
										break 'b16;
									} else {
										(v98, v99) = (v79, v48);
										break 'b16;
									}
								}
								'b24: {
									v100 = v98;
									v101 = and_r(v72, v100);
									v102 = bic_r(v72, v101);
									v103 = bic_r(v102, v34);
									v104 = any(&v103);
									if v104 {
										'b26: {
											v107 = ceq_r(v47, splat(0u32 as u32));
											v108 = and_r(v103, v107);
											v109 = bic_r(v103, v107);
											v110 = any(&v108);
											if v110 {
												v121 = bsl_r(v108, v78, v49);
												v122 = lda_u64(v76, v108);
												v123 = i7d595062e3e5eea4(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v108, a0, v122, a2, a3, a4, v45);
												v124 = bsl_w(v108, v123, v50);
												(v127, v128) = (v121, v124);
												break 'b26;
											} else {
												(v127, v128) = (v49, v50);
												break 'b26;
											}
										}
										'b36: {
											v129 = any(&v109);
											if v129 {
												v131 = bsl_r(v109, v78, v51);
												v132 = lda_u64(v76, v109);
												v133 = i7d595062e3e5eea4(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v109, a0, v132, a2, a3, a4, v45);
												v134 = bsl_w(v109, v133, v52);
												(v137, v138) = (v131, v134);
												break 'b36;
											} else {
												(v137, v138) = (v51, v52);
												break 'b36;
											}
										}
										v140 = bsl_r(v103, add_r(v47, splat(1u32 as u32)), v47);
										(v113, v114, v115, v116, v117) = (v140, v127, v128, v137, v138);
										break 'b24;
									} else {
										(v113, v114, v115, v116, v117) = (v47, v49, v50, v51, v52);
										break 'b24;
									}
								}
								v118 = bic_r(v72, v34);
								v119 = any(&v118);
								if v119 {
									v143 = bsl_r(v118, add_r(v45, splat(1u32 as u32)), v45);
									(v44, v45, v46, v47, v48, v49, v50, v51, v52) = (v118, v143, v67, v113, v99, v114, v115, v116, v117);
									continue 'l6;
								} else {
									(v55, v56, v57, v58, v59) = (v113, v114, v116, v115, v117);
									break 'b11;
								}
							} else {
								(v55, v56, v57, v58, v59) = (v47, v49, v51, v50, v52);
								break 'b11;
							}
						} else {
							(v55, v56, v57, v58, v59) = (v47, v49, v51, v50, v52);
							break 'b11;
						}
					}
					if v36 {
						'b21: {
							v146 = fla(cx.fp as u64 + 10752, 352);
							v147 = fla(cx.fp as u64 + 22016, 352);
							v148 = (l64(a0)[first(&v35)] as u64);
							v150 = eq64(a0, splat64(v148 as u64));
							v151 = bic_r(v35, v150);
							v152 = any(&v151);
							if v152 {
								i2f1e6dac8d2a6c50(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v35, a0, a5);
								v156 = fla(cx.fp as u64 + 52736, 352);
								cpyb((cx.fp as u64 + 22016), (cx.fp as u64 + 52736), &v35, 352);
								break 'b21;
							} else {
								id7558402f8d5fcf2(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v35, v148, a5);
								v160 = fla(cx.fp as u64 + 52736, 352);
								cpyb((cx.fp as u64 + 22016), (cx.fp as u64 + 52736), &v35, 352);
								break 'b21;
							}
						}
						cpyb((cx.fp as u64 + 10752), (cx.fp as u64 + 22016), &v35, 352);
						v164 = fla(cx.fp as u64 + 11052, 352);
						{ let i = words1(iota(0)); stj_u32(v35, v55, |j| (((cx.fp as u64 + 11052)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
						v166 = fla(cx.fp as u64 + 11032, 352);
						v167 = cat_w(v56, R([vdupq_n_u32(0); 1]));
						{ let i = words1(iota(0)); stj_u64(v35, orr_r(v167, shl64(cat_w(v57, R([vdupq_n_u32(0); 1])), (4u64 as u32) % 64)), |j| (((cx.fp as u64 + 11032)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
						v172 = fla(cx.fp as u64 + 11016, 352);
						{ let i = words1(iota(0)); stj_u64(v35, v58, |j| (((cx.fp as u64 + 11016)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
						v174 = fla(cx.fp as u64 + 11024, 352);
						{ let i = words1(iota(0)); stj_u64(v35, v59, |j| (((cx.fp as u64 + 11024)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
						v176 = i7a93b8982884d45e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v35, v146);
						(v178, v179, v180, v181, v182, v183) = (v35, v176, splat(4294967295u32 as u32), splat(v12 as u32), splat(v12 as u32), splat64(v14 as u64));
						'l25: loop {
							'b35: {
								v184 = any(&v178);
								if v184 {
									v190 = cne_r(v179, splat(4294967295u32 as u32));
									v191 = and_r(v178, v190);
									v192 = any(&v191);
									if v192 {
										'b40: {
											v196 = cge_r(v179, v180);
											v197 = and_r(v191, v196);
											v198 = bic_r(v191, v197);
											v199 = bic_r(v198, v34);
											v200 = any(&v199);
											if v200 {
												(v212, v213, v214, v215, v216, v217) = (v199, splat(0u32 as u32), v181, splat(if true { u32::MAX } else { 0 }), v182, v183);
												'l39: loop {
													'b47: {
														v218 = any(&v212);
														if v218 {
															v228 = add64(a0, splat64(176u64 as u64));
															v229 = lda_u64(v228, v212);
															v233 = lda_u32(add64(v229, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v212);
															v234 = bsl_r(v212, v233, v214);
															v237 = and_r(clt_r(v213, v234), v215);
															v238 = and_r(v212, v237);
															v239 = any(&v238);
															if v239 {
																'b50: {
																	v246 = bsl_r(v238, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v213)))), v216);
																	v247 = lda_u64(v228, v238);
																	v250 = lda_u32(add64(v247, cat_w(v246, R([vdupq_n_u32(0); 1]))), v238);
																	v252 = ceq_r(v250, splat(3u32 as u32));
																	v253 = and_r(v238, v252);
																	v254 = bic_r(v238, v252);
																	v255 = any(&v253);
																	if v255 {
																		v258 = add64(a0, splat64(184u64 as u64));
																		v259 = lda_u64(v258, v253);
																		v260 = i7d595062e3e5eea4(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v253, a0, v259, a2, a5, v179, v213);
																		v261 = lda_u64(v258, v253);
																		v262 = lda_u64(v228, v253);
																		v266 = lda_u32(add64(v262, cat_w(add_r(v246, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v253);
																		v269 = i7d595062e3e5eea4(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v253, a0, v261, a2, a5, v179, and_r(R(core::array::from_fn(|r| vshlq_u32(v266.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
																		v271 = bsl_r(v253, eq64(v260, v269), v215);
																		v274 = v271;
																		break 'b50;
																	} else {
																		v274 = v215;
																		break 'b50;
																	}
																}
																'b55: {
																	v275 = any(&v254);
																	if v275 {
																		'b56: {
																			v277 = ceq_r(v250, splat(4u32 as u32));
																			v280 = orr_r(v277, ceq_r(v250, splat(5u32 as u32)));
																			v281 = and_r(v254, v280);
																			v282 = bic_r(v254, v280);
																			v283 = any(&v281);
																			if v283 {
																				v292 = lda_u64(add64(a0, splat64(184u64 as u64)), v281);
																				v293 = i7d595062e3e5eea4(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v281, a0, v292, a2, a5, v179, v213);
																				v294 = lda_u64(v228, v281);
																				v298 = lda_u32(add64(v294, cat_w(add_r(v246, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v281);
																				v299 = cat_w(v298, R([vdupq_n_u32(0); 1]));
																				v303 = lda_u32(add64(v294, cat_w(add_r(v246, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v281);
																				v308 = bsl_w(v281, orr_r(v299, shl64(cat_w(v303, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v217);
																				v310 = bsl_r(v281, eq64(v293, v308), v274);
																				(v313, v314) = (v310, v308);
																				break 'b56;
																			} else {
																				(v313, v314) = (v274, v217);
																				break 'b56;
																			}
																		}
																		v315 = any(&v282);
																		if v315 {
																			v318 = ceq_r(v250, splat(1u32 as u32));
																			v319 = and_r(v282, v318);
																			v320 = any(&v319);
																			if v320 {
																				v323 = add64(a0, splat64(184u64 as u64));
																				v324 = lda_u64(v323, v319);
																				v325 = i7d595062e3e5eea4(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v319, a0, v324, a2, a5, v179, v213);
																				v326 = lda_u64(v323, v319);
																				v327 = i7d595062e3e5eea4(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v319, a0, v326, a2, a3, a4, v213);
																				v329 = bsl_r(v319, eq64(v325, v327), v313);
																				(v286, v287) = (v329, v314);
																				break 'b55;
																			} else {
																				(v286, v287) = (v313, v314);
																				break 'b55;
																			}
																		} else {
																			(v286, v287) = (v313, v314);
																			break 'b55;
																		}
																	} else {
																		(v286, v287) = (v274, v217);
																		break 'b55;
																	}
																}
																v288 = bic_r(v238, v34);
																v289 = any(&v288);
																if v289 {
																	v333 = bsl_r(v288, add_r(v213, splat(1u32 as u32)), v213);
																	(v212, v213, v214, v215, v216, v217) = (v288, v333, v234, v286, v246, v287);
																	continue 'l39;
																} else {
																	(v220, v221, v222, v223) = (v286, v234, v246, v287);
																	break 'b47;
																}
															} else {
																(v220, v221, v222, v223) = (v215, v234, v216, v217);
																break 'b47;
															}
														} else {
															(v220, v221, v222, v223) = (v215, v214, v216, v217);
															break 'b47;
														}
													}
													v224 = v220;
													v225 = and_r(v199, v224);
													v226 = bsl_r(v225, v179, v180);
													(v205, v206, v207, v208) = (v226, v221, v222, v223);
													break 'b40;
												}
											} else {
												(v205, v206, v207, v208) = (v180, v181, v182, v183);
												break 'b40;
											}
										}
										v209 = bic_r(v191, v34);
										v210 = any(&v209);
										if v210 {
											v336 = i7a93b8982884d45e(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v209, v146);
											v337 = bsl_r(v209, v336, v179);
											(v178, v179, v180, v181, v182, v183) = (v209, v337, v205, v206, v207, v208);
											continue 'l25;
										} else {
											v186 = v205;
											break 'b35;
										}
									} else {
										v186 = v180;
										break 'b35;
									}
								} else {
									v186 = v180;
									break 'b35;
								}
							}
							v187 = bsl_r(v35, v186, splat(4294967295u32 as u32));
							v40 = v187;
							break 'b5;
						}
					} else {
						v40 = splat(4294967295u32 as u32);
						break 'b5;
					}
				}
			} else {
				v40 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v38 = i634157c85d9d2d94(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v26, a1, a2, a3, a4, a5);
			v40 = v38;
			break 'b5;
		}
	}
	return v40;
}

/// `runs_index`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic227b689aaf32fdc(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) {
	let mut v18: R<1>;
	let mut v22: R<1>;
	let mut v23: u64;
	let mut v24: u32;
	let mut v40: u64;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v126: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v200: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v151: R<2>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v244: bool;
	let mut v204: R<2>;
	let mut v206: R<2>;
	let mut v209: R<2>;
	let mut v211: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v230: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v169: R<1>;
	let mut v172: R<2>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<2>;
	let mut v184: R<2>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<2>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v329: R<2>;
	let mut v331: R<1>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v257: R<1>;
	let mut v259: R<1>;
	let mut v260: R<2>;
	let mut v262: R<2>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v267: R<1>;
	let mut v271: R<1>;
	let mut v275: R<1>;
	let mut v276: R<2>;
	let mut v279: R<2>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<2>;
	let mut v348: R<1>;
	let mut v196: R<1>;
	let mut v288: R<1>;
	let mut v291: R<2>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v299: R<1>;
	let mut v302: R<2>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: bool;
	let mut v310: R<1>;
	let mut v313: R<2>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: bool;
	let mut v321: R<1>;
	let mut v326: R<1>;
	v18 = k;
	v22 = R([vdupq_n_u32(0); 1]);
	v23 = 0u64;
	v24 = 0u32;
	v40 = (l64(a0)[first(&v18)] as u64);
	v42 = eq64(a0, splat64(v40 as u64));
	v43 = bic_r(v18, v42);
	v44 = any(&v43);
	if v44 {
		v46 = i36689ab3cd1b9557(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, a0, a1);
		v48 = lda_u64(add64(a0, splat64(616u64 as u64)), v18);
		v50 = add64(a0, v48);
		v52 = lda_u32(add64(a0, splat64(632u64 as u64)), v18);
		v54 = and_r((lo::<1, 2>(v46)), v52);
		(v58, v59, v60, v61, v62) = (v18, v54, splat(v24 as u32), splat(if false { u32::MAX } else { 0 }), v22);
		'l3: loop {
			'b6: {
				v65 = add64(v50, mul64(cat_w(v59, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
				v66 = { let a = l64(v65); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v58); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
				v67 = bsl_r(v58, v66, v60);
				v69 = ceq_r(v67, splat(0u32 as u32));
				v70 = and_r(v58, v69);
				v71 = any(&v70);
				if v71 {
					v74 = { let a = l64(v65); let xs = words1(splat(0u32 as u32)); let ys = words1(add_r(a1, splat(1u32 as u32))); let b = bits(&v70); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
					v75 = bsl_r(v70, v74, v67);
					v77 = ceq_r(v75, splat(0u32 as u32));
					v78 = and_r(v70, v77);
					v79 = bsl_r(v78, splat(if true { u32::MAX } else { 0 }), v61);
					v80 = orr_r(v62, v78);
					v81 = bic_r(v70, v80);
					v83 = ceq_r(v75, splat(4294967295u32 as u32));
					v84 = and_r(v81, v83);
					(v87, v88, v89, v90) = (v80, v84, v75, v79);
					break 'b6;
				} else {
					(v87, v88, v89, v90) = (v62, v22, v67, v61);
					break 'b6;
				}
			}
			'b9: {
				v91 = bic_r(v58, v87);
				v92 = bic_r(v91, v88);
				v93 = any(&v92);
				if v93 {
					v96 = ibf1e5c8b01e139a5(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v92, a0, sub_r(v89, splat(1u32 as u32)), a1);
					v97 = v96;
					v98 = and_r(v92, v97);
					v99 = orr_r(v87, v98);
					v100 = bic_r(v92, v99);
					v101 = bic_r(v100, v88);
					v104 = bsl_r(v101, and_r(add_r(v59, splat(1u32 as u32)), v52), v59);
					(v107, v108) = (v99, v104);
					break 'b9;
				} else {
					(v107, v108) = (v87, v59);
					break 'b9;
				}
			}
			v109 = bic_r(v58, v107);
			v110 = any(&v109);
			if v110 {
				(v58, v59, v60, v61, v62) = (v109, v108, v67, v90, v107);
				continue 'l3;
			} else {
				'b15: {
					v114 = lda_u64(add64(a0, splat64(608u64 as u64)), v18);
					v116 = cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 1]));
					sta_u32(add64(a0, add64(v114, v116)), v18, v108);
					v121 = v90;
					v122 = and_r(v18, v121);
					v123 = any(&v122);
					if v123 {
						v126 = lda_u32(add64(a0, splat64(344u64 as u64)), v122);
						(v134, v135, v136, v137, v138) = (v122, splat(0u32 as u32), splat(v24 as u32), splat(v24 as u32), splat64(v23 as u64));
						'l14: loop {
							v139 = any(&v134);
							if v139 {
								v142 = clt_r(v135, v126);
								v143 = and_r(v134, v142);
								v144 = any(&v143);
								if v144 {
									'b30: {
										v151 = lda_u64(add64(a0, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), v135)), R([vdupq_n_u32(0); 1]))), v143);
										v153 = eq64(v151, splat64(0u64 as u64));
										v154 = and_r(v143, v153);
										v155 = bic_r(v143, v154);
										v156 = any(&v155);
										if v156 {
											v159 = v151;
											v160 = add64(a0, v159);
											v161 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v155, a0, a1, v135);
											v169 = bsl_r(v155, and_r((lo::<1, 2>(shr64(mul64(v161, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v52), v136);
											v172 = add64(v160, mul64(cat_w(v169, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											v174 = { let a = l64(v172); let xs = words1(add_r(a1, splat(1u32 as u32))); let ys = [0; 16]; let b = bits(&v155); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
											v175 = bsl_r(v155, v174, v137);
											v176 = v159;
											v184 = bsl_w(v155, mul64(shr64(add64(add64(v176, mul64(splat64(4u64 as u64), add64(cat_w(v52, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)), v138);
											sta_u32(add64(a0, add64(v184, v116)), v155, v175);
											(v191, v192, v193) = (v169, v175, v184);
											break 'b30;
										} else {
											(v191, v192, v193) = (v136, v137, v138);
											break 'b30;
										}
									}
									if v144 {
										v196 = bsl_r(v143, add_r(v135, splat(1u32 as u32)), v135);
										(v134, v135, v136, v137, v138) = (v143, v196, v191, v192, v193);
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
				'b23: {
					v130 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a2.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v131 = and_r(v18, v130);
					v132 = any(&v131);
					if v132 {
						v200 = lda_u32(add64(a0, splat64(344u64 as u64)), v131);
						(v236, v237, v238, v239, v240, v241, v242, v243) = (v131, splat(0u32 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32));
						'l22: loop {
							v244 = any(&v236);
							if v244 {
								v247 = clt_r(v237, v200);
								v248 = and_r(v236, v247);
								v249 = any(&v248);
								if v249 {
									'b38: {
										v252 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v248, a0, a1, v237);
										v253 = v252;
										v257 = lda_u8(add64(a0, cat_w(add_r(splat(376u32 as u32), v237), R([vdupq_n_u32(0); 1]))), v248);
										v259 = ceq_r(v257, splat(1u32 as u32));
										v260 = v253;
										v262 = eor_r(v260, splat64(9223372036854775808u64 as u64));
										v263 = v259;
										v264 = and_r(v248, v263);
										v265 = bic_r(v248, v263);
										v267 = bsl_r(v264, (lo::<1, 2>(v262)), v238);
										v271 = bsl_r(v265, eor_r(((lo::<1, 2>(v260))), splat(2147483648u32 as u32)), v267);
										v275 = bsl_r(v265, splat(0u32 as u32), bsl_r(v264, (lo::<1, 2>(shr64(v262, (32u64 as u32) % 64))), v239));
										v276 = add64(a0, splat64(776u64 as u64));
										v279 = add64(v276, cat_w(mul_r(splat(16u32 as u32), v237), R([vdupq_n_u32(0); 1])));
										v280 = { let a = l64(v279); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v248); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v281 = bsl_r(v248, v280, v240);
										v283 = clt_r(v271, v281);
										v284 = and_r(v248, v283);
										v285 = any(&v284);
										if v285 {
											{ let a = l64(v279); let xs = words1(v271); let ys = [0; 16]; let b = bits(&v284); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_min((xs[j] as u32), Relaxed) as _; } } regs1(o) };
											break 'b38;
										} else {
											break 'b38;
										}
									}
									'b41: {
										v291 = add64(v279, splat64(4u64 as u64));
										v292 = { let a = l64(v291); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v248); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v293 = bsl_r(v248, v292, v241);
										v295 = cgt_r(v271, v293);
										v296 = and_r(v248, v295);
										v297 = any(&v296);
										if v297 {
											{ let a = l64(v291); let xs = words1(v271); let ys = [0; 16]; let b = bits(&v296); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs1(o) };
											break 'b41;
										} else {
											break 'b41;
										}
									}
									'b44: {
										v302 = add64(v279, splat64(8u64 as u64));
										v303 = { let a = l64(v302); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v248); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v304 = bsl_r(v248, v303, v242);
										v306 = clt_r(v275, v304);
										v307 = and_r(v248, v306);
										v308 = any(&v307);
										if v308 {
											{ let a = l64(v302); let xs = words1(v275); let ys = [0; 16]; let b = bits(&v307); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_min((xs[j] as u32), Relaxed) as _; } } regs1(o) };
											break 'b44;
										} else {
											break 'b44;
										}
									}
									'b47: {
										v313 = add64(v279, splat64(12u64 as u64));
										v314 = { let a = l64(v313); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v248); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v315 = bsl_r(v248, v314, v243);
										v317 = cgt_r(v275, v315);
										v318 = and_r(v248, v317);
										v319 = any(&v318);
										if v319 {
											{ let a = l64(v313); let xs = words1(v275); let ys = [0; 16]; let b = bits(&v318); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs1(o) };
											break 'b47;
										} else {
											break 'b47;
										}
									}
									if v249 {
										v326 = bsl_r(v248, add_r(v237, splat(1u32 as u32)), v237);
										(v236, v237, v238, v239, v240, v241, v242, v243) = (v248, v326, v271, v275, v281, v293, v304, v315);
										continue 'l22;
									} else {
										break 'b23;
									}
								} else {
									break 'b23;
								}
							} else {
								break 'b23;
							}
						}
					} else {
						break 'b23;
					}
				}
				'b33: {
					v204 = lda_u64(add64(a0, splat64(624u64 as u64)), v18);
					v206 = add64(a0, v204);
					v209 = add64(v206, mul64(cat_w(v108, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
					v211 = { let a = l64(v209); let xs = words1(a2); let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					v214 = v211;
					v215 = ceq_r(v214, splat((0i64 as i32) as u32));
					v218 = and_r(v215, cne_r(a2, splat((0i64 as i32) as u32)));
					v219 = bic_r(v18, v218);
					v220 = bsl_r(v219, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32));
					v221 = cne_r(v214, splat((0i64 as i32) as u32));
					v225 = and_r(v221, ceq_r(add_r(v214, a2), splat((0i64 as i32) as u32)));
					v226 = bic_r(v18, v225);
					v230 = sub_r(v220, bsl_r(v226, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)));
					v232 = cne_r(v230, splat((0i64 as i32) as u32));
					v233 = and_r(v18, v232);
					v234 = any(&v233);
					if v234 {
						v329 = add64(a0, splat64(644u64 as u64));
						{ let a = l64(v329); let xs = words1(v230); let ys = [0; 16]; let b = bits(&v233); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
						break 'b33;
					} else {
						break 'b33;
					}
				}
				v335 = mul64(v46, sx64(a2));
				v336 = add64(a0, splat64(636u64 as u64));
				v337 = lo::<1, 2>(v335);
				v338 = { let a = l64(v336); let xs = words1(v337); let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				v341 = clt_r(add_r(v338, v337), v338);
				v342 = bic_r(v18, v341);
				v343 = bsl_r(v342, splat(0u32 as u32), splat(1u32 as u32));
				v344 = add64(a0, splat64(640u64 as u64));
				{ let a = l64(v344); let xs = words1(add_r((lo::<1, 2>(shr64(v335, (32u64 as u32) % 64))), v343)); let ys = [0; 16]; let b = bits(&v18); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
				return ;
			}
		}
	} else {
		ib042596540107bef(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v18, v40, a1, a2);
		return ;
	}
}

/// `merge_encplan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic25912886b47b22e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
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
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v127: R<2>;
	let mut v131: R<2>;
	let mut v135: u32;
	let mut v136: u64;
	let mut v137: R<2>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: u64;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v158: R<2>;
	let mut v162: R<2>;
	let mut v166: R<2>;
	let mut v167: u64;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: u64;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v184: R<2>;
	let mut v188: u64;
	v6 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7936);
	v49 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 73216);
	{ let f = [(v51 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v54 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(16u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v6, v83);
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
		v94 = and_r(v6, v93);
		v95 = bic_r(v6, v94);
		v96 = any(&v95);
		if v96 {
			'b13: {
				v107 = fla(cx.fp as u64 + 19968, 208);
				v108 = fla(cx.fp as u64 + 26624, 208);
				i545baff063c5e294(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v62, v65, false);
				v110 = fla(cx.fp as u64 + 75776, 208);
				cpyb((cx.fp as u64 + 26624), (cx.fp as u64 + 75776), &v95, 208);
				cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v95, 208);
				v113 = fla(cx.fp as u64 + 33280, 64);
				v114 = v62.wrapping_add(4u64);
				v115 = (((v114 as u64)) as *const u32).read_unaligned();
				v116 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v115);
				v117 = fla(cx.fp as u64 + 20172, 208);
				v118 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
				v119 = fla(cx.fp as u64 + 35328, 64);
				v121 = splat(if ((v116 == v116)) { u32::MAX } else { 0 });
				v122 = bic_r(v95, v121);
				v123 = any(&v122);
				if v123 {
					i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, splat64(v116 as u64), v118);
					v127 = fla(cx.fp as u64 + 59392, 64);
					cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 59392), &v95, 64);
					break 'b13;
				} else {
					i09fd42ab084cf8ab(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v116, v118);
					v131 = fla(cx.fp as u64 + 59392, 64);
					cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 59392), &v95, 64);
					break 'b13;
				}
			}
			'b16: {
				cpyb((cx.fp as u64 + 33280), (cx.fp as u64 + 35328), &v95, 64);
				v135 = (((v114 as u64)) as *const u32).read_unaligned();
				v136 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v135);
				v137 = fla(cx.fp as u64 + 37632, 104);
				v139 = (((v62.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v140 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v139);
				v141 = fla(cx.fp as u64 + 56320, 64);
				cpyb((cx.fp as u64 + 56320), (cx.fp as u64 + 33280), &v95, 64);
				v143 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 64);
				v145 = lda_u32(add64(v143, splat64(4u64 as u64)), v95);
				v146 = fla(cx.fp as u64 + 40960, 104);
				v148 = splat(if ((v140 == v140)) { u32::MAX } else { 0 });
				v149 = bic_r(v95, v148);
				v150 = (l64(v107)[first(&v95)] as u64);
				v152 = eq64(v107, splat64(v150 as u64));
				v153 = bic_r(v95, v152);
				v154 = orr_r(v149, v153);
				v155 = any(&v154);
				if v155 {
					ia4452e9f9b84b087(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, splat64(v140 as u64), v107, v145);
					v158 = fla(cx.fp as u64 + 81920, 104);
					cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 81920), &v95, 104);
					break 'b16;
				} else {
					i6018827197471ebe(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v140, v150, v145);
					v162 = fla(cx.fp as u64 + 81920, 104);
					cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 81920), &v95, 104);
					break 'b16;
				}
			}
			'b19: {
				cpyb((cx.fp as u64 + 37632), (cx.fp as u64 + 40960), &v95, 104);
				v166 = fla(cx.fp as u64 + 44288, 352);
				v167 = (l64(v113)[first(&v95)] as u64);
				v169 = eq64(v113, splat64(v167 as u64));
				v170 = bic_r(v95, v169);
				v171 = orr_r(v153, v170);
				v173 = splat(if ((v136 == v136)) { u32::MAX } else { 0 });
				v174 = bic_r(v95, v173);
				v175 = orr_r(v171, v174);
				v176 = (l64(v137)[first(&v95)] as u64);
				v178 = eq64(v137, splat64(v176 as u64));
				v179 = bic_r(v95, v178);
				v180 = orr_r(v175, v179);
				v181 = any(&v180);
				if v181 {
					iccb32a4c5248bdcc(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v107, v113, splat64(v136 as u64), v137);
					v184 = fla(cx.fp as u64 + 87552, 352);
					cpyb((cx.fp as u64 + 44288), (cx.fp as u64 + 87552), &v95, 352);
					break 'b19;
				} else {
					ifa1a9a142d246e70(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v150, v167, v136, v176);
					v188 = (cx.fp as u64 + 87552);
					cpy(at((cx.fp as u64 + 44288), iota(0), 352), [(v188 as u64); 16], &v95, 352);
					break 'b19;
				}
			}
			ic259d0b868353794(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v166, v136, v73);
			return ;
		} else {
			return ;
		}
	}
}


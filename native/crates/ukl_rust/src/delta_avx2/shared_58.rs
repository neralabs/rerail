//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `k0_term`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifdc2b620a56147f1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v7: R<1>;
	let mut v9: u32;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: i64;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v55: u64;
	let mut v56: u64;
	let mut v58: R<1>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v52: R<1>;
	let mut v77: R<1>;
	let mut v78: u32;
	let mut v72: bool;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v83: i64;
	let mut v84: R<2>;
	let mut v85: u64;
	let mut v87: R<1>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v109: bool;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v122: i64;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v136: i64;
	let mut v141: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	'b3: {
		v2 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v9 = 0u32;
		v26 = i22f128f065fb41e6(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, a2);
		v27 = and_r(v26, splat(65535u32 as u32));
		v29 = ceq_r(v27, splat(42u32 as u32));
		v30 = and_r(v2, v29);
		v31 = bic_r(v2, v29);
		v32 = any(&v30);
		if v32 {
			v35 = (((a0.wrapping_add(168u64) as u64)) as *const i64).read_unaligned();
			v36 = cat_w(a2, R([vdupq_n_u32(0); 1]));
			v37 = i596891aac3ee3d8c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v30, a0, a2);
			i350db189c5c01b68(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v30, a1, 3u32, v35, v36, v37, (0i64 as i64), (0i64 as i64), (0i64 as i64));
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b8: {
		v41 = any(&v31);
		if v41 {
			'b11: {
				v44 = ceq_r(v27, splat(46u32 as u32));
				v45 = and_r(v31, v44);
				v46 = bic_r(v31, v44);
				v47 = any(&v45);
				if v47 {
					'b12: {
						v55 = a0.wrapping_add(16u64);
						v56 = (((v55 as u64)) as *const u64).read_unaligned();
						v58 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a2));
						v61 = add64(cat_w(v58, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
						v63 = ld_u32((0u64.wrapping_add(4u64).wrapping_add((v56 as u64))) as *const u8, ix_on(v45, v58), 1);
						v65 = ceq_r(v63, splat(0u32 as u32));
						v66 = and_r(v45, v65);
						v67 = any(&v66);
						if v67 {
							(((a3 as u64)) as *mut u32).write_unaligned((words1(a2)[last(&v66)] as u32));
							(v77, v78) = (v66, 0u32);
							break 'b12;
						} else {
							(v77, v78) = (v7, v9);
							break 'b12;
						}
					}
					v79 = bic_r(v45, v77);
					v80 = any(&v79);
					if v80 {
						v83 = (((a0.wrapping_add(168u64) as u64)) as *const i64).read_unaligned();
						v84 = cat_w(a2, R([vdupq_n_u32(0); 1]));
						v85 = (((v55 as u64)) as *const u64).read_unaligned();
						v87 = ld_u32((0u64.wrapping_add(4u64).wrapping_add((v85 as u64))) as *const u8, ix_on(v79, v58), 1);
						i350db189c5c01b68(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v79, a1, 4u32, v83, v84, cat_w(v87, R([vdupq_n_u32(0); 1])), (0i64 as i64), (0i64 as i64), (0i64 as i64));
						(v70, v71) = (v78, v77);
						break 'b11;
					} else {
						(v70, v71) = (v78, v77);
						break 'b11;
					}
				} else {
					(v70, v71) = (v9, v7);
					break 'b11;
				}
			}
			v72 = any(&v46);
			if v72 {
				'b21: {
					v93 = ceq_r(v27, splat(44u32 as u32));
					v94 = and_r(v46, v93);
					v95 = bic_r(v46, v93);
					v96 = any(&v94);
					if v96 {
						'b22: {
							v99 = fla((cx.fp as u64).wrapping_add(1280), 8);
							v100 = ief943092dbbc481f(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v94, a0, a2, v99);
							v102 = ceq_r(v100, R([vdupq_n_u32(0); 1]));
							v103 = and_r(v94, v102);
							v104 = any(&v103);
							if v104 {
								(((a3 as u64)) as *mut u32).write_unaligned((words1(a2)[last(&v103)] as u32));
								v112 = bsl_r(v103, splat(1u32 as u32), splat(v70 as u32));
								v113 = orr_r(v71, v103);
								(v116, v117) = (v113, v112);
								break 'b22;
							} else {
								(v116, v117) = (v71, splat(v70 as u32));
								break 'b22;
							}
						}
						v118 = bic_r(v94, v116);
						v119 = any(&v118);
						if v119 {
							v122 = (((a0.wrapping_add(168u64) as u64)) as *const i64).read_unaligned();
							v123 = cat_w(a2, R([vdupq_n_u32(0); 1]));
							v124 = ld64n((cx.fp as u64).wrapping_add(1280) as u64);
							i350db189c5c01b68(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v118, a1, 5u32, v122, v123, v124, (0i64 as i64), (0i64 as i64), (0i64 as i64));
							(v107, v108) = (v117, v116);
							break 'b21;
						} else {
							(v107, v108) = (v117, v116);
							break 'b21;
						}
					} else {
						(v107, v108) = (splat(v70 as u32), v71);
						break 'b21;
					}
				}
				v109 = any(&v95);
				if v109 {
					'b29: {
						v129 = ceq_r(v27, splat(43u32 as u32));
						v130 = and_r(v95, v129);
						v131 = bic_r(v95, v129);
						v132 = any(&v130);
						if v132 {
							v136 = (((a0.wrapping_add(168u64) as u64)) as *const i64).read_unaligned();
							ic4ab446297c23757(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v130, a1, 6u32, v136, cat_w(a2, R([vdupq_n_u32(0); 1])), (0i64 as i64), (0i64 as i64), (0i64 as i64), (0i64 as i64));
							break 'b29;
						} else {
							break 'b29;
						}
					}
					v141 = any(&v131);
					if v141 {
						(((a3 as u64)) as *mut u32).write_unaligned((words1(a2)[last(&v131)] as u32));
						v144 = bsl_r(v131, splat(2u32 as u32), v107);
						v145 = orr_r(v108, v131);
						(v50, v51) = (v145, v144);
						break 'b8;
					} else {
						(v50, v51) = (v108, v107);
						break 'b8;
					}
				} else {
					(v50, v51) = (v108, v107);
					break 'b8;
				}
			} else {
				(v50, v51) = (v71, splat(v70 as u32));
				break 'b8;
			}
		} else {
			(v50, v51) = (v7, splat(v9 as u32));
			break 'b8;
		}
	}
	v52 = bic_r(v2, v50);
	return bsl_r(v52, splat(4294967295u32 as u32), v51);
}

/// `phase_enc`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifdce0b170fa913dc(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v6: R<1>;
	let mut v10: u32;
	let mut v19: i64;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<1>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<1>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: i64;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v167: bool;
	let mut v157: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v169: R<1>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v197: bool;
	let mut v322: bool;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v237: R<2>;
	let mut v239: R<2>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v266: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v289: R<2>;
	let mut v291: R<2>;
	let mut v294: R<2>;
	let mut v298: R<2>;
	let mut v300: R<2>;
	let mut v302: R<2>;
	let mut v304: R<2>;
	let mut v306: R<1>;
	let mut v307: bool;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v330: R<2>;
	let mut v332: R<2>;
	let mut v333: R<1>;
	let mut v334: R<2>;
	let mut v335: R<1>;
	let mut v342: R<1>;
	let mut v343: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v350: R<2>;
	let mut v352: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v358: R<2>;
	let mut v360: R<2>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v366: R<2>;
	let mut v368: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v374: R<2>;
	let mut v376: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v382: R<2>;
	let mut v384: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v390: R<2>;
	let mut v392: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v399: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v406: R<1>;
	let mut v409: R<1>;
	let mut v410: bool;
	let mut v311: R<1>;
	let mut v315: R<1>;
	let mut v414: R<1>;
	v6 = k;
	v10 = 0u32;
	v19 = 0i64;
	v32 = add64(a0, splat64(328u64 as u64));
	v33 = lda_u32(v32, v6);
	v34 = bsl_r(v6, { let w0 = words1(a1); let w1 = words1(v33); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v35 = lda_u32(v32, v6);
	v36 = bsl_r(v6, { let w0 = words1(a1); let w1 = words1(v35); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v37 = add64(a0, splat64(240u64 as u64));
	v39 = lda_u64(add64(a0, splat64(216u64 as u64)), v6);
	v40 = ib27d92629dfca078(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v6, v37, v39, v34);
	v42 = ceq_r(v40, splat(0u32 as u32));
	v43 = and_r(v6, v42);
	v44 = bic_r(v6, v43);
	v45 = any(&v44);
	if v45 {
		'b5: {
			v47 = fla((cx.fp as u64).wrapping_add(12288), 32);
			v49 = lda_u32(add64(a0, splat64(312u64 as u64)), v44);
			v51 = ceq_r(v49, splat(2u32 as u32));
			v52 = bic_r(v44, v51);
			v53 = mul_r(v36, splat(128u32 as u32));
			v55 = bsl_r(v52, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v53.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))))));
			v56 = fla((cx.fp as u64).wrapping_add(13312), 32);
			i0457c9f18528740b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v44, v37, v34, 0u32, v55);
			v58 = fla((cx.fp as u64).wrapping_add(41984), 32);
			cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(41984), &v44, 32);
			cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(13312), &v44, 32);
			v61 = fla((cx.fp as u64).wrapping_add(12304), 32);
			v62 = ld_u32(((cx.fp as u64).wrapping_add(12304)) as *const u8, iota(0), 32);
			v63 = sub_r(v53, v62);
			v64 = fla((cx.fp as u64).wrapping_add(12308), 32);
			v65 = ld_u32(((cx.fp as u64).wrapping_add(12308)) as *const u8, iota(0), 32);
			v66 = add_r(v63, splat(128u32 as u32));
			v68 = clt_r(v65, v66);
			v69 = bic_r(v44, v68);
			v70 = bsl_r(v69, v66, v65);
			v71 = ceq_r(v40, splat(6u32 as u32));
			v72 = ic6f1ff6b2d972566(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v44, a0, v47, 0u32);
			v73 = i72af9298d532fdd7(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v44, a0, v47, 0u32, v71);
			v74 = ld_u32(((cx.fp as u64).wrapping_add(12308)) as *const u8, iota(0), 32);
			v76 = ia874bc0867088b2c(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v44, a0, v47, sub_r(v74, splat(1u32 as u32)));
			v77 = ld_u32(((cx.fp as u64).wrapping_add(12308)) as *const u8, iota(0), 32);
			v79 = iccaaaad3d9f8dd9f(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v44, a0, v47, sub_r(v77, splat(1u32 as u32)), v71);
			v80 = cgt_r(v63, splat(0u32 as u32));
			v81 = v80;
			v82 = and_r(v44, v81);
			v83 = bic_r(v44, v81);
			v84 = any(&v82);
			if v84 {
				v88 = ia874bc0867088b2c(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v82, a0, v47, sub_r(v63, splat(1u32 as u32)));
				v91 = v88;
				break 'b5;
			} else {
				v91 = splat64(v19 as u64);
				break 'b5;
			}
		}
		'b8: {
			v92 = bsl_w(v83, splat64((0i64 as i64) as u64), v91);
			if v84 {
				v95 = iccaaaad3d9f8dd9f(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v82, a0, v47, sub_r(v63, splat(1u32 as u32)), v71);
				v98 = v95;
				break 'b8;
			} else {
				v98 = splat64(v19 as u64);
				break 'b8;
			}
		}
		v99 = bsl_w(v83, splat64((0i64 as i64) as u64), v98);
		(v101, v102) = (v44, splat(0u32 as u32));
		'l9: loop {
			'b14: {
				v103 = any(&v101);
				if v103 {
					v106 = clt_r(v102, v40);
					v107 = and_r(v101, v106);
					v108 = any(&v107);
					if v108 {
						v111 = fla((cx.fp as u64).wrapping_add(15104), 48);
						v112 = cat_w(v102, R([vdupq_n_u32(0); 1]));
						v113 = mul64(v112, splat64(8u64 as u64));
						v114 = add64(v111, v113);
						v115 = ibf1386fd0f2e818b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v107, v102, v72, v73);
						sta_u64(v114, v107, v115);
						v117 = fla((cx.fp as u64).wrapping_add(16640), 48);
						v118 = add64(v117, v113);
						v119 = lda_u64(v114, v107);
						v120 = ibf1386fd0f2e818b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v107, v102, v76, v79);
						v121 = ld_u32(((cx.fp as u64).wrapping_add(12308)) as *const u8, iota(0), 32);
						v122 = i41f5fe75f1e658c1(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v107, v119, v120, v121);
						sta_u64(v118, v107, v122);
						v124 = fla((cx.fp as u64).wrapping_add(18176), 48);
						sta_u64(add64(v124, v113), v107, splat64((9223372036854775807i64 as i64) as u64));
						v127 = fla((cx.fp as u64).wrapping_add(19712), 48);
						v128 = add64(v127, v113);
						v129 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
						sta_u64(v128, v107, splat64(v129 as u64));
						v131 = fla((cx.fp as u64).wrapping_add(21248), 48);
						v132 = add64(v131, v113);
						v133 = ibf1386fd0f2e818b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v107, v102, v92, v99);
						sta_u64(v132, v107, v133);
						v135 = fla((cx.fp as u64).wrapping_add(22784), 48);
						v136 = add64(v135, v113);
						sta_u64(v136, v107, splat64(((!0u64)) as u64));
						v139 = fla((cx.fp as u64).wrapping_add(25856), 48);
						sta_u64(add64(v139, v113), v107, splat64((9223372036854775807i64 as i64) as u64));
						v142 = fla((cx.fp as u64).wrapping_add(24320), 48);
						sta_u64(add64(v142, v113), v107, splat64(0u64 as u64));
						v145 = fla((cx.fp as u64).wrapping_add(27392), 48);
						sta_u64(add64(v145, v113), v107, splat64(v129 as u64));
						v148 = fla((cx.fp as u64).wrapping_add(28928), 24);
						sta_u32(add64(v148, mul64(v112, splat64(4u64 as u64))), v107, splat(0u32 as u32));
						v152 = bic_r(v107, v43);
						v153 = any(&v152);
						if v153 {
							v157 = bsl_r(v152, add_r(v102, splat(1u32 as u32)), v102);
							(v101, v102) = (v152, v157);
							continue 'l9;
						} else {
							(v160, v161, v162, v163, v164, v165, v166) = (v44, v63, splat(if false { u32::MAX } else { 0 }), v80, splat64(v19 as u64), splat64(v19 as u64), splat(v10 as u32));
							break 'b14;
						}
					} else {
						(v160, v161, v162, v163, v164, v165, v166) = (v44, v63, splat(if false { u32::MAX } else { 0 }), v80, splat64(v19 as u64), splat64(v19 as u64), splat(v10 as u32));
						break 'b14;
					}
				} else {
					(v160, v161, v162, v163, v164, v165, v166) = (v44, v63, splat(if false { u32::MAX } else { 0 }), v80, splat64(v19 as u64), splat64(v19 as u64), splat(v10 as u32));
					break 'b14;
				}
			}
			'l14: loop {
				'b21: {
					v167 = any(&v160);
					if v167 {
						v172 = clt_r(v161, v70);
						v173 = and_r(v160, v172);
						v174 = any(&v173);
						if v174 {
							v177 = ia874bc0867088b2c(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v173, a0, v47, v161);
							v178 = iccaaaad3d9f8dd9f(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v173, a0, v47, v161, v71);
							v179 = v177;
							v182 = sub64(v179, v178);
							v183 = eor_r(v177, v178);
							v189 = bsl_r(v173, orr_r(v162, and_r(v71, lt64s(and_r(v183, eor_r(v177, v182)), splat64((0i64 as i64) as u64)))), v162);
							(v192, v193, v194, v195, v196) = (v173, splat(0u32 as u32), v164, v165, v166);
							'l22: loop {
								'b30: {
									v197 = any(&v192);
									if v197 {
										v207 = clt_r(v193, v40);
										v208 = and_r(v192, v207);
										v209 = any(&v208);
										if v209 {
											v212 = ibf1386fd0f2e818b(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v208, v193, v177, v178);
											v213 = fla((cx.fp as u64).wrapping_add(18176), 48);
											v214 = cat_w(v193, R([vdupq_n_u32(0); 1]));
											v215 = mul64(v214, splat64(8u64 as u64));
											v216 = add64(v213, v215);
											v217 = lda_u64(v216, v208);
											v219 = lt64s(v212, v217);
											v220 = and_r(v208, v219);
											v221 = bic_r(v208, v219);
											v222 = bsl_w(v220, v212, v194);
											v223 = lda_u64(v216, v221);
											v224 = bsl_w(v221, v223, v222);
											sta_u64(v216, v208, v224);
											v226 = fla((cx.fp as u64).wrapping_add(19712), 48);
											v227 = add64(v226, v215);
											v228 = lda_u64(v227, v208);
											v230 = lt64s(v228, v212);
											v231 = and_r(v208, v230);
											v232 = bic_r(v208, v230);
											v233 = bsl_w(v231, v212, v195);
											v234 = lda_u64(v227, v232);
											v235 = bsl_w(v232, v234, v233);
											sta_u64(v227, v208, v235);
											v237 = fla((cx.fp as u64).wrapping_add(28928), 24);
											v239 = add64(v237, mul64(v214, splat64(4u64 as u64)));
											v240 = ceq_r(v163, R([vdupq_n_u32(0); 1]));
											v241 = v240;
											v242 = bic_r(v208, v241);
											v243 = fla((cx.fp as u64).wrapping_add(21248), 48);
											v244 = add64(v243, v215);
											v245 = lda_u64(v244, v242);
											v248 = orr_r(v240, ne64(v212, v245));
											v249 = and_r(v208, v248);
											v250 = bic_r(v208, v248);
											v252 = bsl_r(v250, splat(0u32 as u32), bsl_r(v249, splat(1u32 as u32), v196));
											v253 = lda_u32(v239, v208);
											sta_u32(v239, v208, add_r(v253, v252));
											sta_u64(v244, v208, v212);
											v257 = fla((cx.fp as u64).wrapping_add(33280), 16);
											v258 = fla((cx.fp as u64).wrapping_add(15104), 48);
											v260 = lda_u64(add64(v258, v215), v208);
											v261 = fla((cx.fp as u64).wrapping_add(16640), 48);
											v263 = lda_u64(add64(v261, v215), v208);
											v264 = fla((cx.fp as u64).wrapping_add(33792), 16);
											ia5f1fbd76d8c8475(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v208, v212, v260, v161, v263);
											v266 = fla((cx.fp as u64).wrapping_add(41472), 16);
											cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(41472), &v208, 16);
											cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(33792), &v208, 16);
											v269 = fla((cx.fp as u64).wrapping_add(34304), 16);
											v270 = fla((cx.fp as u64).wrapping_add(22784), 48);
											v271 = add64(v270, v215);
											v272 = lda_u64(v271, v208);
											{ let i = words1(iota(0)); stj_u64(v208, v272, |j| (((cx.fp as u64).wrapping_add(34304)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v274 = fla((cx.fp as u64).wrapping_add(34312), 16);
											v275 = fla((cx.fp as u64).wrapping_add(25856), 48);
											v276 = add64(v275, v215);
											v277 = lda_u64(v276, v208);
											{ let i = words1(iota(0)); stj_u64(v208, v277, |j| (((cx.fp as u64).wrapping_add(34312)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v279 = fla((cx.fp as u64).wrapping_add(34816), 16);
											v280 = fla((cx.fp as u64).wrapping_add(24320), 48);
											v281 = add64(v280, v215);
											v282 = lda_u64(v281, v208);
											{ let i = words1(iota(0)); stj_u64(v208, v282, |j| (((cx.fp as u64).wrapping_add(34816)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v284 = fla((cx.fp as u64).wrapping_add(34824), 16);
											v285 = fla((cx.fp as u64).wrapping_add(27392), 48);
											v286 = add64(v285, v215);
											v287 = lda_u64(v286, v208);
											{ let i = words1(iota(0)); stj_u64(v208, v287, |j| (((cx.fp as u64).wrapping_add(34824)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
											v289 = fla((cx.fp as u64).wrapping_add(35328), 16);
											i4703cd2a0ded8678(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v208, v269, v257);
											v291 = fla((cx.fp as u64).wrapping_add(38400), 16);
											cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(38400), &v208, 16);
											cpyb((cx.fp as u64).wrapping_add(34304), (cx.fp as u64).wrapping_add(35328), &v208, 16);
											v294 = fla((cx.fp as u64).wrapping_add(35840), 16);
											i153bdae4b9c9d3f8(Cx { fp: cx.fp.wrapping_add(36864), ..cx }, v208, v279, v257);
											cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(38400), &v208, 16);
											cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(35840), &v208, 16);
											v298 = ld_u64(((cx.fp as u64).wrapping_add(34304)) as *const u8, iota(0), 16);
											sta_u64(v271, v208, v298);
											v300 = ld_u64(((cx.fp as u64).wrapping_add(34312)) as *const u8, iota(0), 16);
											sta_u64(v276, v208, v300);
											v302 = ld_u64(((cx.fp as u64).wrapping_add(34816)) as *const u8, iota(0), 16);
											sta_u64(v281, v208, v302);
											v304 = ld_u64(((cx.fp as u64).wrapping_add(34824)) as *const u8, iota(0), 16);
											sta_u64(v286, v208, v304);
											v306 = bic_r(v208, v43);
											v307 = any(&v306);
											if v307 {
												v311 = bsl_r(v306, add_r(v193, splat(1u32 as u32)), v193);
												(v192, v193, v194, v195, v196) = (v306, v311, v224, v235, v252);
												continue 'l22;
											} else {
												(v199, v200, v201) = (v224, v235, v252);
												break 'b30;
											}
										} else {
											(v199, v200, v201) = (v194, v195, v196);
											break 'b30;
										}
									} else {
										(v199, v200, v201) = (v194, v195, v196);
										break 'b30;
									}
								}
								v202 = bic_r(v173, v43);
								v203 = bsl_r(v202, splat(if true { u32::MAX } else { 0 }), v163);
								v204 = any(&v202);
								if v204 {
									v315 = bsl_r(v202, add_r(v161, splat(1u32 as u32)), v161);
									(v160, v161, v162, v163, v164, v165, v166) = (v202, v315, v189, v203, v199, v200, v201);
									continue 'l14;
								} else {
									v169 = v189;
									break 'b21;
								}
							}
						} else {
							v169 = v162;
							break 'b21;
						}
					} else {
						v169 = v162;
						break 'b21;
					}
				}
				(v318, v319, v320, v321) = (v44, splat(0u32 as u32), splat(v10 as u32), splat(v10 as u32));
				'l23: loop {
					v322 = any(&v318);
					if v322 {
						v325 = clt_r(v319, v40);
						v326 = and_r(v318, v325);
						v327 = any(&v326);
						if v327 {
							v330 = fla((cx.fp as u64).wrapping_add(36864), 104);
							cpy(at((cx.fp as u64).wrapping_add(36864), iota(0), 104), l64(v37), &v326, 104);
							v332 = fla((cx.fp as u64).wrapping_add(36900), 104);
							v333 = ld_u32(((cx.fp as u64).wrapping_add(36900)) as *const u8, iota(0), 104);
							v334 = fla((cx.fp as u64).wrapping_add(36952), 104);
							v335 = ld_u32(((cx.fp as u64).wrapping_add(36952)) as *const u8, iota(0), 104);
							v342 = bsl_r(v326, add_r(v333, mul_r(add_r(mul_r(add_r(mul_r(v34, v335), v36), splat(6u32 as u32)), v319), splat(64u32 as u32))), v320);
							v343 = lda_u64(v37, v326);
							v345 = add64(v343, cat_w(v342, R([vdupq_n_u32(0); 1])));
							v346 = fla((cx.fp as u64).wrapping_add(18176), 48);
							v347 = cat_w(v319, R([vdupq_n_u32(0); 1]));
							v348 = mul64(v347, splat64(8u64 as u64));
							v350 = lda_u64(add64(v346, v348), v326);
							sta_u64(v345, v326, v350);
							v352 = lda_u64(v37, v326);
							v355 = add64(v352, cat_w(add_r(v342, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
							v356 = fla((cx.fp as u64).wrapping_add(19712), 48);
							v358 = lda_u64(add64(v356, v348), v326);
							sta_u64(v355, v326, v358);
							v360 = lda_u64(v37, v326);
							v363 = add64(v360, cat_w(add_r(v342, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
							v364 = fla((cx.fp as u64).wrapping_add(22784), 48);
							v366 = lda_u64(add64(v364, v348), v326);
							sta_u64(v363, v326, v366);
							v368 = lda_u64(v37, v326);
							v371 = add64(v368, cat_w(add_r(v342, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
							v372 = fla((cx.fp as u64).wrapping_add(25856), 48);
							v374 = lda_u64(add64(v372, v348), v326);
							sta_u64(v371, v326, v374);
							v376 = lda_u64(v37, v326);
							v379 = add64(v376, cat_w(add_r(v342, splat(32u32 as u32)), R([vdupq_n_u32(0); 1])));
							v380 = fla((cx.fp as u64).wrapping_add(24320), 48);
							v382 = lda_u64(add64(v380, v348), v326);
							sta_u64(v379, v326, v382);
							v384 = lda_u64(v37, v326);
							v387 = add64(v384, cat_w(add_r(v342, splat(40u32 as u32)), R([vdupq_n_u32(0); 1])));
							v388 = fla((cx.fp as u64).wrapping_add(27392), 48);
							v390 = lda_u64(add64(v388, v348), v326);
							sta_u64(v387, v326, v390);
							v392 = lda_u64(v37, v326);
							v395 = add64(v392, cat_w(add_r(v342, splat(56u32 as u32)), R([vdupq_n_u32(0); 1])));
							v396 = fla((cx.fp as u64).wrapping_add(28928), 24);
							v399 = lda_u32(add64(v396, mul64(v347, splat64(4u64 as u64))), v326);
							v402 = and_r(ceq_r(v319, splat(0u32 as u32)), v169);
							v403 = and_r(v326, v402);
							v404 = bic_r(v326, v402);
							v406 = bsl_r(v404, splat(0u32 as u32), bsl_r(v403, splat(65536u32 as u32), v321));
							sta_u32(v395, v326, orr_r(v399, v406));
							v409 = bic_r(v326, v43);
							v410 = any(&v409);
							if v410 {
								v414 = bsl_r(v409, add_r(v319, splat(1u32 as u32)), v319);
								(v318, v319, v320, v321) = (v409, v414, v342, v406);
								continue 'l23;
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
		}
	} else {
		return ;
	}
}

/// `delta_net_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife100adeb6d7b06f(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v8: R<1>;
	let mut v11: u32;
	let mut v17: i32;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v37: bool;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v39: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v67: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v98: bool;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v106: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v100: R<1>;
	let mut v136: R<1>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v125: R<1>;
	let mut v128: R<2>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	'b4: {
		v4 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v17 = 0i32;
		v18 = (l64(a0)[first(&v4) & 7] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v4, v20);
		v22 = (l64(a1)[first(&v4) & 7] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v4, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			(v34, v35, v36) = (v4, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
			'l3: loop {
				'b9: {
					v37 = any(&v34);
					if v37 {
						v53 = lda_u32(add64(a1, splat64(56u64 as u64)), v34);
						v55 = clt_r(v35, v53);
						v56 = and_r(v34, v55);
						v57 = any(&v56);
						if v57 {
							v60 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v56, a1, a2, v35);
							v62 = i48104c4e96b69729(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v56, 0u64, 0u32, v36, v60);
							v63 = bsl_w(v56, v62, v36);
							if v57 {
								v67 = bsl_r(v56, add_r(v35, splat(1u32 as u32)), v35);
								(v34, v35, v36) = (v56, v67, v63);
								continue 'l3;
							} else {
								v39 = v63;
								break 'b9;
							}
						} else {
							v39 = v36;
							break 'b9;
						}
					} else {
						v39 = v36;
						break 'b9;
					}
				}
				v40 = ibfbca435a49c6f0c(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v4, 0u64, 0u32, v39, 24301u64);
				v41 = lda_u64(a0, v4);
				v43 = lda_u64(add64(v41, splat64(616u64 as u64)), v4);
				v45 = add64(v41, v43);
				v46 = lda_u64(a0, v4);
				v48 = lda_u32(add64(v46, splat64(632u64 as u64)), v4);
				v50 = and_r((lo::<1, 2>(v40)), v48);
				(v70, v71, v72, v73, v74) = (v4, v50, splat(v11 as u32), splat(v17 as u32), v8);
				'l12: loop {
					'b16: {
						v78 = { let a = l64(add64(v45, mul64(cat_w(v71, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)))); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v70); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
						v79 = bsl_r(v70, v78, v72);
						v81 = ceq_r(v79, splat(0u32 as u32));
						v82 = and_r(v70, v81);
						v83 = bsl_r(v82, splat((0i64 as i32) as u32), v73);
						v84 = orr_r(v74, v82);
						v85 = bic_r(v70, v84);
						v86 = any(&v85);
						if v86 {
							(v95, v96, v97) = (v85, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
							'l15: loop {
								'b23: {
									v98 = any(&v95);
									if v98 {
										v106 = lda_u32(add64(a1, splat64(56u64 as u64)), v95);
										v109 = and_r(clt_r(v96, v106), v97);
										v110 = and_r(v95, v109);
										v111 = any(&v110);
										if v111 {
											v114 = lda_u64(a0, v110);
											v116 = i69e57724c7cd9d12(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v110, v114, sub_r(v79, splat(1u32 as u32)), v96);
											v117 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v110, a1, a2, v96);
											v119 = bsl_r(v110, eq64(v116, v117), v97);
											v120 = bic_r(v110, v84);
											v121 = any(&v120);
											if v121 {
												v125 = bsl_r(v120, add_r(v96, splat(1u32 as u32)), v96);
												(v95, v96, v97) = (v120, v125, v119);
												continue 'l15;
											} else {
												v100 = v119;
												break 'b23;
											}
										} else {
											v100 = v97;
											break 'b23;
										}
									} else {
										v100 = v97;
										break 'b23;
									}
								}
								v101 = v100;
								v102 = and_r(v85, v101);
								v103 = any(&v102);
								if v103 {
									v128 = lda_u64(a0, v102);
									v129 = ib32c04f33a7d028a(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v102, v128, v71);
									v130 = bsl_r(v102, v129, v83);
									v131 = orr_r(v84, v102);
									(v90, v91) = (v131, v130);
									break 'b16;
								} else {
									(v90, v91) = (v84, v83);
									break 'b16;
								}
							}
						} else {
							(v90, v91) = (v84, v83);
							break 'b16;
						}
					}
					v92 = bic_r(v70, v90);
					v93 = any(&v92);
					if v93 {
						v136 = bsl_r(v92, and_r(add_r(v71, splat(1u32 as u32)), v48), v71);
						if v93 {
							(v70, v71, v72, v73, v74) = (v92, v136, v79, v91, v90);
							continue 'l12;
						} else {
							v32 = v91;
							break 'b4;
						}
					} else {
						v32 = v91;
						break 'b4;
					}
				}
			}
		} else {
			v30 = ie758fe2f07e1490c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v18, v22, a2);
			v32 = v30;
			break 'b4;
		}
	}
	return v32;
}

/// `clif_col_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife1f43cf1784de7f(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	v3 = k;
	v18 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, a1), 1);
	v19 = cat_w(a3, R([vdupq_n_u32(0); 1]));
	v21 = cat_w(and_r(a2, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]));
	v23 = add64(shrv64(v19, and_r(lo::<1, 2>(v21), splat(63))), splat64(1u64 as u64));
	v24 = { let w0 = l64(v23); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
	v26 = sub_r(splat(63u32 as u32), (lo::<1, 2>(v24)));
	v32 = sub64(v19, shlv64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v26, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64)), and_r(lo::<1, 2>(v21), splat(63))));
	v33 = add_r(a2, v26);
	v35 = add_r(v33, splat(((18446744073709551614u64 as u32)) as u32));
	v36 = and_r(v35, splat(63u32 as u32));
	v39 = lo::<1, 2>(shrv64(v32, and_r(lo::<1, 2>(cat_w(v36, R([vdupq_n_u32(0); 1]))), splat(63))));
	v41 = add_r(R(core::array::from_fn(|r| vshlq_u32(v26.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v39);
	v43 = clt_r(v36, splat(32u32 as u32));
	v44 = bic_r(v3, v43);
	v47 = bsl_r(v44, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v35, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
	v49 = add_r(v47, splat(((18446744073709551615u64 as u32)) as u32));
	v51 = and_r((lo::<1, 2>(v32)), v49);
	v54 = add_r(add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v41.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
	v57 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v54), 1);
	v58 = add_r(a1, v57);
	return add_r(v58, mul_r(v51, v18));
}

/// `sk_count`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ife6c623e706fd671(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: i64) {
	let mut v4: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	v4 = k;
	v14 = lo::<1, 2>(and_r(shr64(a1, (8u64 as u32) % 64), splat64(255u64 as u64)));
	v15 = a0.wrapping_add(336u64);
	v18 = add64(splat64(v15 as u64), mul64(cat_w(v14, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
	v19 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v4, v14), 4);
	v20 = v19;
	v23 = eq64(and_r(a1, splat64(1u64 as u64)), splat64(0u64 as u64));
	v24 = bic_r(v4, v23);
	v26 = bsl_r(v24, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
	{ let i = words1(v14); stj_u32(v4, add_r(v20, mul_r(v26, splat(((a2 as u32)) as u32))), |j| ((0u64.wrapping_add((v15 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
	return ;
}

/// `k0_free_count`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifec69eacf7d8a035(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v10: u32;
	let mut v11: bool;
	let mut v20: bool;
	let mut v23: bool;
	let mut v28: u32;
	let mut v29: bool;
	let mut v32: bool;
	let mut v13: u32;
	let mut v14: u32;
	let mut v18: u32;
	let mut v15: u32;
	let mut v16: bool;
	let mut v39: u32;
	let mut v42: bool;
	let mut v45: bool;
	let mut v48: bool;
	let mut v53: u32;
	let mut v54: bool;
	let mut v57: bool;
	'b3: {
		v1 = k;
		v9 = (((a0.wrapping_add(376u64) as u64)) as *const u64).read_unaligned();
		v10 = (v9 as u32);
		v11 = (v10 != 0u32);
		if v11 {
			v20 = (0u32 < a1);
			v23 = v20;
			break 'b3;
		} else {
			v23 = v11;
			break 'b3;
		}
	}
	'b6: {
		if v23 {
			v28 = (((a0.wrapping_add(((v10.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v29 = (v28 == 8u32);
			v32 = v29;
			break 'b6;
		} else {
			v32 = v23;
			break 'b6;
		}
	}
	'b10: {
		if v32 {
			(v13, v14) = (0u32, v10);
			'l9: loop {
				v15 = v13.wrapping_add(1u32);
				v16 = any(&v1);
				if v16 {
					v39 = (((a0.wrapping_add(((v14.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					if v16 {
						'b17: {
							v42 = (v39 != 0u32);
							if v42 {
								v45 = (v15 < a1);
								v48 = v45;
								break 'b17;
							} else {
								v48 = v42;
								break 'b17;
							}
						}
						'b20: {
							if v48 {
								v53 = (((a0.wrapping_add(((v39.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
								v54 = (v53 == 8u32);
								v57 = v54;
								break 'b20;
							} else {
								v57 = v48;
								break 'b20;
							}
						}
						if v57 {
							(v13, v14) = (v15, v39);
							continue 'l9;
						} else {
							v18 = v15;
							break 'b10;
						}
					} else {
						v18 = v15;
						break 'b10;
					}
				} else {
					v18 = v15;
					break 'b10;
				}
			}
		} else {
			v18 = 0u32;
			break 'b10;
		}
	}
	return v18;
}

/// `change_rows_header_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifefddf7de4e9e518(cx: Cx) {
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
	i0123bed3f2fae32d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `delta_set_grid`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff045e865c06f23c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) {
	let mut v1: R<1>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v20: u32;
	let mut v23: u64;
	let mut v31: u32;
	let mut v29: u32;
	'b3: {
		v1 = k;
		v11 = (((a1 as u64)) as *const u32).read_unaligned();
		v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		(((a0.wrapping_add((((0u32.wrapping_add(v11) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(a2);
		v20 = 64u32.wrapping_add(3u32.wrapping_mul(v11));
		v23 = a0.wrapping_add((((v20 as u64)).wrapping_mul(4u64)));
		if ((v13 != 0u32)) {
			v31 = a2;
			break 'b3;
		} else {
			v29 = a2.wrapping_add(8u32).wrapping_sub(1u32).checked_div(8u32).unwrap_or(0);
			v31 = v29;
			break 'b3;
		}
	}
	(((v23 as u64)) as *mut u32).write_unaligned(v31);
	(((a0.wrapping_add((((v20.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(1u32);
	(((a0.wrapping_add((((v20.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(1u32);
	return ;
}

/// `clif_tape_end_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff1824e005e10e4f(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: R<1>;
	let mut v10: u32;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	'b3: {
		v0 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v15 = lda_u32(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
		v17 = ceq_r(v15, splat(17u32 as u32));
		v18 = and_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v21 = i9134d324dd428116(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v18, a0, a1, a2, a3);
			(v24, v25) = (v18, v21);
			break 'b3;
		} else {
			(v24, v25) = (v9, splat(v10 as u32));
			break 'b3;
		}
	}
	'b6: {
		v26 = bic_r(v0, v24);
		v27 = any(&v26);
		if v27 {
			v29 = i7b7a5ed09e499b69(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v26, a0, a1, a2, a3);
			v30 = bsl_r(v26, v29, v25);
			v33 = v30;
			break 'b6;
		} else {
			v33 = v25;
			break 'b6;
		}
	}
	return v33;
}

/// `merge_enckeys`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff304bd9aeddb902(cx: Cx) {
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
	i79f1df8bdc28861b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_same`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iff60f90ca8f6a47b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<1>, a8: R<1>, a9: R<1>, a10: R<1>, a11: u32, a12: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v18: u32;
	let mut v22: u32;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v55: R<1>;
	let mut v69: u32;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v77: R<1>;
	'b3: {
		v1 = k;
		v18 = 0u32;
		v22 = (((a6.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v26 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v22 as u32), a10), splat(0u32 as u32))));
		v29 = ld_u32((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v1, v26), 1);
		v30 = ifa47c79e99d04adc(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, a1, v29, a11);
		v31 = ib6656c89c59325e9(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v1, a1, a4, a6, a10, a11, a12);
		v32 = ceq_r(v31, a9);
		v33 = v32;
		v34 = and_r(v1, v33);
		v35 = any(&v34);
		if v35 {
			v37 = add_r(v30, splat(8u32 as u32));
			v40 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v34, v37), 1);
			v41 = add_r(a8, splat(8u32 as u32));
			v44 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v34, v41), 1);
			v46 = bsl_r(v34, ceq_r(v40, v44), v32);
			(v49, v50, v51, v52) = (v1, splat(0u32 as u32), splat(v18 as u32), v46);
			break 'b3;
		} else {
			(v49, v50, v51, v52) = (v1, splat(0u32 as u32), splat(v18 as u32), v32);
			break 'b3;
		}
	}
	'l3: loop {
		'b8: {
			v53 = any(&v49);
			if v53 {
				v57 = add_r(a8, splat(8u32 as u32));
				v60 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v49, v57), 1);
				v61 = bsl_r(v49, v60, v51);
				v64 = and_r(clt_r(v50, v61), v52);
				v65 = and_r(v49, v64);
				v66 = any(&v65);
				if v66 {
					v69 = (words1(v50)[first(&v65) & 7] as u32);
					v70 = icb41b178665bf172(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v65, a0, a1, a2, a3, a4, a5, a6, a7, a8, v69);
					v71 = icb41b178665bf172(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v65, a0, a1, a2, a3, a4, a5, a6, a10, v30, v69);
					v73 = bsl_r(v65, eq64(v70, v71), v52);
					if v66 {
						v77 = bsl_r(v65, add_r(v50, splat(1u32 as u32)), v50);
						(v49, v50, v51, v52) = (v65, v77, v61, v73);
						continue 'l3;
					} else {
						v55 = v73;
						break 'b8;
					}
				} else {
					v55 = v52;
					break 'b8;
				}
			} else {
				v55 = v52;
				break 'b8;
			}
		}
		return v55;
	}
}

/// `ukl_tg_min`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iffef56060c20f5e2(cx: Cx, k: R<1>, a0: R<1>, a1: R<1>, a2: u32, a3: u64) -> u32 {
	let mut v0: R<1>;
	let mut v6: u32;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v24: u32;
	let mut v18: u32;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v40: R<1>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v41: u32;
	let mut v65: R<1>;
	'b3: {
		v0 = k;
		v6 = 0u32;
		v11 = and_r(a1, splat(7));
		v12 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-3))));
		v13 = a2.checked_div(8u32).unwrap_or(0);
		if ((v13 <= 1u32)) {
			v16 = { let v = words1(a0); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
			v24 = v16;
			break 'b3;
		} else {
			'b6: {
				v18 = { let v = words1(a0); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
				v20 = ceq_r(v11, splat(0u32 as u32));
				v21 = and_r(v0, v20);
				v22 = any(&v21);
				if v22 {
					{ let i = words1(v12); stj_u32(v21, splat(v18 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					break 'b6;
				} else {
					break 'b6;
				}
			}
			(v34, v35, v36, v37) = (v0, v11, splat(4294967295u32 as u32), splat(v6 as u32));
			'l7: loop {
				'b12: {
					v38 = any(&v34);
					if v38 {
						v45 = clt_r(v35, splat(v13 as u32));
						v46 = and_r(v34, v45);
						v47 = any(&v46);
						if v47 {
							v52 = add64(splat64(a3 as u64), mul64(cat_w(v35, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v53 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v46, v35), 4);
							v55 = clt_r(v53, v36);
							v56 = and_r(v46, v55);
							v57 = bic_r(v46, v55);
							v58 = ld_u32(base_on(&v56, 0u64.wrapping_add((a3 as u64))), ix_on(v56, v35), 4);
							v60 = bsl_r(v57, v36, bsl_r(v56, v58, v37));
							v61 = bsl_r(v46, v60, v36);
							if v47 {
								v65 = bsl_r(v46, add_r(v35, splat(8u32 as u32)), v35);
								(v34, v35, v36, v37) = (v46, v65, v61, v60);
								continue 'l7;
							} else {
								v40 = v61;
								break 'b12;
							}
						} else {
							v40 = v36;
							break 'b12;
						}
					} else {
						v40 = v36;
						break 'b12;
					}
				}
				v41 = { let v = words1(v40); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
				v24 = v41;
				break 'b3;
			}
		}
	}
	return v24;
}

/// `k0_doc`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifffc136f5f4ca9dc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) {
	let mut v0: R<1>;
	let mut v14: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v28: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v42: u64;
	let mut v48: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v57: R<2>;
	let mut v61: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	v0 = k;
	v14 = 8u32.wrapping_mul(a3);
	v20 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(1u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v22 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, ((v20 as u32)));
	v28 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(4u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v34 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v36 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, ((v34 as u32)));
	v42 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v48 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(7u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v54 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v14.wrapping_add(3u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v56 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, ((v54 as u32)));
	v57 = fla((cx.fp as u64).wrapping_add(19200), 168);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(v22.wrapping_add(((v28 as u64))) as u64), |j| (((cx.fp as u64).wrapping_add(19200)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v61 = fla((cx.fp as u64).wrapping_add(19208), 168);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(v36.wrapping_add(((v42 as u64))) as u64), |j| (((cx.fp as u64).wrapping_add(19208)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v65 = fla((cx.fp as u64).wrapping_add(19216), 168);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(v56 as u64), |j| (((cx.fp as u64).wrapping_add(19216)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v67 = fla((cx.fp as u64).wrapping_add(19224), 168);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(19224)).wrapping_add(i[j] as u64 * 168)) as *mut u8); }
	v69 = ld_u64(((cx.fp as u64).wrapping_add(19208)) as *const u8, iota(0), 168);
	i52f1e1b1defc0b4c(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v0, v69, splat64(v48 as u64), add64(v57, splat64(32u64 as u64)));
	v72 = fla((cx.fp as u64).wrapping_add(24576), 168);
	cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(19200), &v0, 168);
	v74 = fla((cx.fp as u64).wrapping_add(6400), 168);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(24576), &v0, 168);
	v76 = fla((cx.fp as u64).wrapping_add(11776), 168);
	cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(6400), &v0, 168);
	return ;
}


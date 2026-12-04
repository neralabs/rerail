//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `sk_vput`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1bbda38c3d4e59f0(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<1>;
	let mut v9: R<2>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v13: R<1>;
	let mut v27: R<1>;
	let mut v29: R<2>;
	let mut v14: R<1>;
	let mut v16: R<2>;
	let mut v36: R<2>;
	v2 = k;
	(v8, v9, v10) = (v2, a2, a1);
	'l1: loop {
		'b6: {
			v11 = any(&v8);
			if v11 {
				v21 = ge64(v9, splat64(128u64 as u64));
				v22 = and_r(v8, v21);
				v23 = any(&v22);
				if v23 {
					v27 = bsl_r(v22, add_r(v10, splat(1u32 as u32)), v10);
					v29 = add64(splat64(a0 as u64), cat_w(v10, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v10); stj_u8(v22, and_r(lo::<1, 2>(orr_r(v9, splat64(128u64 as u64))), splat(0xff)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					if v23 {
						v36 = bsl_w(v22, shr64(v9, (7u64 as u32) % 64), v9);
						(v8, v9, v10) = (v22, v36, v27);
						continue 'l1;
					} else {
						v13 = v27;
						break 'b6;
					}
				} else {
					v13 = v10;
					break 'b6;
				}
			} else {
				v13 = v10;
				break 'b6;
			}
		}
		v14 = add_r(v13, splat(1u32 as u32));
		v16 = add64(splat64(a0 as u64), cat_w(v13, R([vdupq_n_u32(0); 1])));
		{ let i = words1(v13); stj_u8(v2, and_r(lo::<1, 2>(v9), splat(0xff)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return v14;
	}
}

/// `ch_arg`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1bcd9a02a0e4ed9e(cx: Cx, k: R<1>, a0: u64, a1: i64, a2: i64, a3: i64, a4: i64, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u32;
	let mut v10: R<1>;
	let mut v18: u32;
	let mut v30: R<1>;
	let mut v22: R<2>;
	let mut v23: u64;
	let mut v25: u64;
	let mut v28: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v56: R<2>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<2>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	'b3: {
		v0 = k;
		v9 = 0u32;
		v10 = R([vdupq_n_u32(0); 1]);
		v18 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v18 == 4294967295u32)) {
			v30 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v22 = fla(cx.fp as u64 + 8192, 368);
			v23 = (cx.fp as u64 + 19968);
			icf8f75c62a4db939(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v0, a0, v18, 0u32, a1, 1u32, a2);
			v25 = (cx.fp as u64 + 63488);
			{ let f = [(v25 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v23 as u64) as *mut u8, 368); }
			cpy(at((cx.fp as u64 + 8192), iota(0), 368), [(v23 as u64); 8], &v0, 368);
			v28 = i25140296dd4d1bb7(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v0, v22);
			(v32, v33, v34, v35) = (v0, v28, splat(v9 as u32), v10);
			'l4: loop {
				'b9: {
					v36 = any(&v32);
					if v36 {
						v44 = cne_r(v33, splat(4294967295u32 as u32));
						v45 = and_r(v32, v44);
						v46 = any(&v45);
						if v46 {
							'b12: {
								v49 = i96a66d48a6483cc4(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v45, a0, v18, v33, 2u32);
								v50 = eq64(v49, splat64(a3 as u64));
								v51 = v50;
								v52 = and_r(v45, v51);
								v53 = any(&v52);
								if v53 {
									v56 = i96a66d48a6483cc4(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v52, a0, v18, v33, 3u32);
									v58 = bsl_r(v52, eq64(v56, splat64(a4 as u64)), v50);
									v61 = v58;
									break 'b12;
								} else {
									v61 = v50;
									break 'b12;
								}
							}
							'b15: {
								v62 = v61;
								v63 = and_r(v45, v62);
								v64 = any(&v63);
								if v64 {
									v66 = i96a66d48a6483cc4(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v63, a0, v18, v33, 4u32);
									v69 = bsl_r(v63, eq64(v66, cat_w(a5, R([vdupq_n_u32(0); 1]))), v61);
									v72 = v69;
									break 'b15;
								} else {
									v72 = v61;
									break 'b15;
								}
							}
							'b18: {
								v73 = v72;
								v74 = and_r(v45, v73);
								v75 = any(&v74);
								if v75 {
									v77 = i96a66d48a6483cc4(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v74, a0, v18, v33, 5u32);
									v79 = bsl_r(v74, (lo::<1, 2>(v77)), v34);
									v80 = orr_r(v35, v74);
									(v83, v84) = (v80, v79);
									break 'b18;
								} else {
									(v83, v84) = (v35, v34);
									break 'b18;
								}
							}
							v85 = bic_r(v45, v83);
							v86 = any(&v85);
							if v86 {
								v88 = i25140296dd4d1bb7(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v85, v22);
								v89 = bsl_r(v85, v88, v33);
								(v32, v33, v34, v35) = (v85, v89, v84, v83);
								continue 'l4;
							} else {
								(v38, v39) = (v83, v84);
								break 'b9;
							}
						} else {
							(v38, v39) = (v35, v34);
							break 'b9;
						}
					} else {
						(v38, v39) = (v35, v34);
						break 'b9;
					}
				}
				v40 = bic_r(v0, v38);
				v41 = bsl_r(v40, splat(4294967295u32 as u32), v39);
				v30 = v41;
				break 'b3;
			}
		}
	}
	return v30;
}

/// `wv_index`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1be359f1161c43c9(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v22: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v10 = a0.wrapping_add(8u64);
	v11 = (((v10 as u64)) as *const u64).read_unaligned();
	v12 = a0.wrapping_add(32u64);
	v13 = (((v10 as u64)) as *const u64).read_unaligned();
	v14 = if8f23ae2602f89d7(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v11, v12, v13, a1);
	(v16, v17, v18, v19) = (v1, v14, v5, splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v25 = cne_r(v17, splat(4294967295u32 as u32));
				v26 = and_r(v16, v25);
				v27 = any(&v26);
				if v27 {
					'b9: {
						v31 = ceq_r(v17, a2);
						v32 = and_r(v26, v31);
						v33 = orr_r(v18, v32);
						v34 = bic_r(v26, v33);
						v35 = any(&v34);
						if v35 {
							v38 = i518ce7f6fcbfc449(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v34, splat64(a0 as u64), v17);
							v39 = v38;
							v40 = and_r(v34, v39);
							v42 = bsl_w(v40, add64(v19, splat64((1i64 as i64) as u64)), v19);
							v45 = v42;
							break 'b9;
						} else {
							v45 = v19;
							break 'b9;
						}
					}
					if v35 {
						v47 = i5ba93dc96d87832a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v34, splat64(a0 as u64), a1, v17);
						v48 = bsl_r(v34, v47, v17);
						(v16, v17, v18, v19) = (v34, v48, v33, v45);
						continue 'l1;
					} else {
						v22 = v45;
						break 'b6;
					}
				} else {
					v22 = v19;
					break 'b6;
				}
			} else {
				v22 = v19;
				break 'b6;
			}
		}
		return v22;
	}
}

/// `kill_less`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c1c9051aef0f53a(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	'b5: {
		v0 = k;
		v7 = (l64(a0)[first(&v0)] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			v13 = lda_u64(a0, v0);
			v14 = add64(a0, splat64(8u64 as u64));
			v15 = lda_u32(v14, v0);
			v16 = mul_r(splat(4u32 as u32), a1);
			v20 = lda_u32(add64(v13, cat_w(add_r(v15, v16), R([vdupq_n_u32(0); 1]))), v0);
			v21 = lda_u64(a0, v0);
			v22 = lda_u32(v14, v0);
			v23 = mul_r(splat(4u32 as u32), a2);
			v27 = lda_u32(add64(v21, cat_w(add_r(v22, v23), R([vdupq_n_u32(0); 1]))), v0);
			v29 = cne_r(v20, v27);
			v30 = and_r(v0, v29);
			v31 = clt_r(v20, v27);
			v32 = bic_r(v0, v30);
			v33 = any(&v32);
			if v33 {
				v39 = lda_u64(a0, v32);
				v40 = add64(a0, splat64(12u64 as u64));
				v41 = lda_u32(v40, v32);
				v45 = lda_u32(add64(v39, cat_w(add_r(v41, v16), R([vdupq_n_u32(0); 1]))), v32);
				v46 = lda_u64(a0, v32);
				v47 = lda_u32(v40, v32);
				v51 = lda_u32(add64(v46, cat_w(add_r(v47, v23), R([vdupq_n_u32(0); 1]))), v32);
				v53 = cne_r(v45, v51);
				v54 = and_r(v32, v53);
				v56 = bsl_r(v54, clt_r(v45, v51), v31);
				v57 = orr_r(v30, v54);
				v58 = bic_r(v32, v57);
				v60 = bsl_r(v58, clt_r(a1, a2), v56);
				v37 = v60;
				break 'b5;
			} else {
				v37 = v31;
				break 'b5;
			}
		} else {
			v35 = i02dd7dc3aa4626dc(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, a1, a2);
			v37 = v35;
			break 'b5;
		}
	}
	return v37;
}

/// `wave_semi_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c1e15a27e28587b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v43: u32;
	let mut v58: u64;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v79: u32;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v87: R<2>;
	let mut v89: R<1>;
	let mut v93: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v128: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v139: R<1>;
	let mut v140: R<2>;
	let mut v142: R<1>;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v191: u32;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v200: R<1>;
	let mut v202: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v216: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v224: R<1>;
	let mut v225: R<2>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v231: R<1>;
	let mut v212: R<1>;
	let mut v232: R<2>;
	let mut v233: R<1>;
	let mut v234: R<2>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v241: R<2>;
	let mut v242: u64;
	let mut v243: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v254: R<2>;
	let mut v255: u64;
	let mut v256: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v266: R<1>;
	let mut v267: R<2>;
	let mut v268: u64;
	let mut v269: u64;
	let mut v270: u64;
	let mut v271: u32;
	let mut v272: u32;
	let mut v275: R<1>;
	let mut v276: R<2>;
	let mut v277: R<1>;
	let mut v278: R<2>;
	let mut v280: R<1>;
	let mut v281: R<2>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: bool;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v305: R<2>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v312: R<1>;
	let mut v315: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v325: u32;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v348: R<1>;
	let mut v350: R<2>;
	let mut v355: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v339: R<1>;
	let mut v340: bool;
	let mut v361: bool;
	let mut v380: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v369: R<1>;
	let mut v371: R<2>;
	let mut v376: R<1>;
	v13 = k;
	v43 = 0u32;
	v58 = (l64(a3)[first(&v13)] as u64);
	v60 = eq64(a3, splat64(v58 as u64));
	v61 = bic_r(v13, v60);
	v62 = any(&v61);
	if v62 {
		v64 = (cx.fp as u64 + 7936);
		v65 = (cx.fp as u64 + 13568);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v67 = (cx.fp as u64 + 41984);
		{ let f = [(v67 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v65 as u64) as *mut u8, 176); }
		{ let f = [(v65 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v64 as u64) as *mut u8, 176); }
		v70 = i8156b72cc0cacf73(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, a27);
		v72 = ceq_r(v70, splat(4294967295u32 as u32));
		v73 = and_r(v13, v72);
		v74 = bic_r(v13, v73);
		v75 = any(&v74);
		if v75 {
			'b7: {
				v79 = (words1(v70)[first(&v74)] as u32);
				v80 = i66ed6d741cc57189(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v74, a5, a3, v79);
				v82 = lda_u32(add64(a3, splat64(12u64 as u64)), v74);
				v87 = bsl_w(v74, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v70, v82), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v89 = lda_u32(add64(a3, splat64(16u64 as u64)), v74);
				v93 = bsl_w(v74, add64(splat64(a2 as u64), cat_w(mul_r(v70, v89), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v99 = mul64(cat_w(mul_r(v70, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v101 = bsl_w(v74, add64(splat64(a4 as u64), v99), splat64(a4 as u64));
				v103 = bsl_w(v74, add64(splat64(a5 as u64), v99), splat64(a5 as u64));
				v106 = add_r(mul_r(sub_r(splat(a27 as u32), v80), splat(8u32 as u32)), a28);
				v107 = lda_u32(a3, v74);
				v112 = lda_u32(add64(v101, mul64(cat_w(add_r(splat(0u32 as u32), v107), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v74);
				v113 = cge_r(v106, v112);
				v114 = v113;
				v115 = bic_r(v74, v114);
				v116 = any(&v115);
				if v116 {
					v120 = lda_u32(add64(v103, splat64(360u64 as u64)), v115);
					v121 = cne_r(v120, splat(0u32 as u32));
					v122 = v121;
					v123 = bic_r(v115, v122);
					v125 = lda_u32(add64(v103, splat64(364u64 as u64)), v123);
					v128 = bsl_r(v115, orr_r(v121, cne_r(v125, splat(0u32 as u32))), v113);
					v131 = v128;
					break 'b7;
				} else {
					v131 = v113;
					break 'b7;
				}
			}
			v132 = v131;
			v133 = and_r(v74, v132);
			v134 = orr_r(v73, v133);
			v135 = bic_r(v74, v134);
			v136 = any(&v135);
			if v136 {
				v139 = lda_u32(add64(v87, splat64(0u64 as u64)), v135);
				v140 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v135, v64, v139);
				v142 = lda_u32(add64(v87, splat64(4u64 as u64)), v135);
				v143 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v135, v64, v142);
				v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v135);
				v147 = lda_u32(add64(v140, splat64(496u64 as u64)), v135);
				v148 = add_r(splat(4u32 as u32), v147);
				v149 = lda_u32(v93, v135);
				(v152, v153, v154, v155, v156, v157, v158) = (v135, splat(0u32 as u32), splat(v43 as u32), splat(v43 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l10: loop {
					'b15: {
						v159 = any(&v152);
						if v159 {
							v166 = clt_r(v153, v145);
							v167 = and_r(v152, v166);
							v168 = any(&v167);
							if v168 {
								'b20: {
									v172 = lda_u32(add64(v143, splat64(324u64 as u64)), v167);
									v173 = bsl_r(v167, v172, v154);
									v178 = bsl_r(v167, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v173, v153), splat(3u32 as u32)))), v155);
									v181 = lda_u32(add64(v143, cat_w(v178, R([vdupq_n_u32(0); 1]))), v167);
									v184 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v181.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(3u32 as u32));
									v185 = and_r(v167, v184);
									v186 = bic_r(v167, v185);
									v187 = bic_r(v186, v134);
									v188 = any(&v187);
									if v188 {
										v191 = (words1(v149)[first(&v187)] as u32);
										v192 = i6c19bf87272dd174(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v187, v140, v143, v153, v191);
										v193 = v192;
										v194 = and_r(v187, v193);
										v195 = bic_r(v187, v193);
										v196 = and_r(v181, splat(268435455u32 as u32));
										v198 = bsl_r(v194, add_r(v156, v196), v156);
										v200 = bsl_r(v195, add_r(v157, v196), v157);
										v202 = bsl_r(v195, add_r(v158, splat(1u32 as u32)), v158);
										(v205, v206, v207) = (v198, v200, v202);
										break 'b20;
									} else {
										(v205, v206, v207) = (v156, v157, v158);
										break 'b20;
									}
								}
								v208 = bic_r(v167, v134);
								v209 = any(&v208);
								if v209 {
									v212 = bsl_r(v208, add_r(v153, splat(1u32 as u32)), v153);
									(v152, v153, v154, v155, v156, v157, v158) = (v208, v212, v173, v178, v205, v206, v207);
									continue 'l10;
								} else {
									(v161, v162, v163) = (v206, v205, v207);
									break 'b15;
								}
							} else {
								(v161, v162, v163) = (v157, v156, v158);
								break 'b15;
							}
						} else {
							(v161, v162, v163) = (v157, v156, v158);
							break 'b15;
						}
					}
					if v136 {
						'b25: {
							v216 = lda_u32(add64(v93, splat64(4u64 as u64)), v135);
							v218 = cne_r(v216, splat(0u32 as u32));
							v219 = bic_r(v135, v218);
							v220 = any(&v219);
							if v220 {
								v224 = lda_u32(add64(v87, splat64(16u64 as u64)), v219);
								v225 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v219, v64, v224);
								v227 = lda_u32(add64(v225, splat64(320u64 as u64)), v219);
								v228 = bsl_r(v219, v227, splat(0u32 as u32));
								v231 = v228;
								break 'b25;
							} else {
								v231 = splat(0u32 as u32);
								break 'b25;
							}
						}
						v232 = add64(v87, splat64(28u64 as u64));
						v233 = lda_u32(v232, v135);
						v234 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v135, v64, v233);
						v236 = lda_u32(add64(v234, splat64(320u64 as u64)), v135);
						v237 = mul_r(splat(4u32 as u32), v148);
						v241 = cat_w(add_r(splat(384u32 as u32), mul_r(v237, add_r(v231, v161))), R([vdupq_n_u32(0); 1]));
						v242 = (l64(v103)[first(&v135)] as u64);
						v243 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v135, v242, 4u32, v241);
						v245 = ceq_r(v243, R([vdupq_n_u32(0); 1]));
						v246 = and_r(v135, v245);
						v247 = orr_r(v134, v246);
						v248 = bic_r(v135, v247);
						v249 = any(&v248);
						if v249 {
							v254 = cat_w(add_r(splat(384u32 as u32), mul_r(v237, add_r(v236, v162))), R([vdupq_n_u32(0); 1]));
							v255 = (l64(v103)[first(&v248)] as u64);
							v256 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v248, v255, 7u32, v254);
							v258 = ceq_r(v256, R([vdupq_n_u32(0); 1]));
							v259 = and_r(v248, v258);
							v260 = orr_r(v247, v259);
							v261 = bic_r(v248, v260);
							v262 = any(&v261);
							if v262 {
								v266 = lda_u32(add64(v87, splat64(68u64 as u64)), v261);
								v267 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v261, v64, v266);
								v268 = (l64(v140)[first(&v261)] as u64);
								v269 = (l64(v143)[first(&v261)] as u64);
								v270 = (l64(v267)[first(&v261)] as u64);
								v271 = (words1(v145)[first(&v261)] as u32);
								v272 = (words1(v149)[first(&v261)] as u32);
								i4269fbcdd19f0c9e(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v261, v268, v269, v270, v271, v272, 3u32);
								v275 = lda_u32(add64(v87, splat64(16u64 as u64)), v261);
								v276 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v261, v64, v275);
								v277 = lda_u32(v232, v261);
								v278 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v261, v64, v277);
								v280 = lda_u32(add64(v87, splat64(24u64 as u64)), v261);
								v281 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v261, v64, v280);
								(v284, v285, v286, v287, v288, v289, v290, v291, v292, v293) = (v261, splat(0u32 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), v236, splat(v43 as u32), splat(v43 as u32), v231);
								'l30: loop {
									'b35: {
										v294 = any(&v284);
										if v294 {
											v300 = clt_r(v285, v145);
											v301 = and_r(v284, v300);
											v302 = any(&v301);
											if v302 {
												'b42: {
													v305 = add64(v143, splat64(324u64 as u64));
													v306 = lda_u32(v305, v301);
													v307 = bsl_r(v301, v306, v286);
													v312 = bsl_r(v301, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v307, v285), splat(3u32 as u32)))), v287);
													v315 = lda_u32(add64(v143, cat_w(v312, R([vdupq_n_u32(0); 1]))), v301);
													v318 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v315.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(3u32 as u32));
													v319 = and_r(v301, v318);
													v320 = bic_r(v301, v319);
													v321 = bic_r(v320, v260);
													v322 = any(&v321);
													if v322 {
														'b43: {
															v325 = (words1(v149)[first(&v321)] as u32);
															v326 = i6c19bf87272dd174(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v321, v140, v143, v285, v325);
															v327 = v326;
															v328 = and_r(v321, v327);
															v329 = bic_r(v321, v327);
															v330 = any(&v328);
															if v330 {
																v342 = lda_u32(v305, v328);
																v343 = bsl_r(v328, v342, v288);
																v348 = bsl_r(v328, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v343, v285), splat(3u32 as u32)))), v289);
																v350 = add64(v143, cat_w(v348, R([vdupq_n_u32(0); 1])));
																sta_u32(v350, v328, orr_r(splat(805306368u32 as u32), v290));
																v355 = bsl_r(v328, add_r(v290, and_r(v315, splat(268435455u32 as u32))), v290);
																(v358, v359, v360) = (v343, v348, v355);
																break 'b43;
															} else {
																(v358, v359, v360) = (v288, v289, v290);
																break 'b43;
															}
														}
														v361 = any(&v329);
														if v361 {
															v363 = lda_u32(v305, v329);
															v364 = bsl_r(v329, v363, v291);
															v369 = bsl_r(v329, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v364, v285), splat(3u32 as u32)))), v292);
															v371 = add64(v143, cat_w(v369, R([vdupq_n_u32(0); 1])));
															sta_u32(v371, v329, orr_r(splat(805306368u32 as u32), v293));
															v376 = bsl_r(v329, add_r(v293, and_r(v315, splat(268435455u32 as u32))), v293);
															(v333, v334, v335, v336, v337, v338) = (v358, v359, v360, v364, v369, v376);
															break 'b42;
														} else {
															(v333, v334, v335, v336, v337, v338) = (v358, v359, v360, v291, v292, v293);
															break 'b42;
														}
													} else {
														(v333, v334, v335, v336, v337, v338) = (v288, v289, v290, v291, v292, v293);
														break 'b42;
													}
												}
												v339 = bic_r(v301, v260);
												v340 = any(&v339);
												if v340 {
													v380 = bsl_r(v339, add_r(v285, splat(1u32 as u32)), v285);
													(v284, v285, v286, v287, v288, v289, v290, v291, v292, v293) = (v339, v380, v307, v312, v333, v334, v335, v336, v337, v338);
													continue 'l30;
												} else {
													(v296, v297) = (v338, v335);
													break 'b35;
												}
											} else {
												(v296, v297) = (v293, v290);
												break 'b35;
											}
										} else {
											(v296, v297) = (v293, v290);
											break 'b35;
										}
									}
									if v262 {
										sta_u32(add64(v276, splat64(320u64 as u64)), v261, v296);
										sta_u32(add64(v276, splat64(324u64 as u64)), v261, v148);
										sta_u32(add64(v278, splat64(320u64 as u64)), v261, v297);
										sta_u32(add64(v278, splat64(324u64 as u64)), v261, v148);
										v391 = add64(v281, splat64(336u64 as u64));
										v392 = cat_w(v163, R([vdupq_n_u32(0); 1]));
										v393 = lda_u64(v391, v261);
										sta_u64(v391, v261, add64(v393, v392));
										return ;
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
		} else {
			return ;
		}
	} else {
		i543030f0c7b281d8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v13, a0, a1, a2, v58, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `own_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c282ad7e125d4d8(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v12: bool;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u64;
	let mut v26: u32;
	let mut v27: R<2>;
	let mut v33: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	'b3: {
		v0 = k;
		v12 = ((((a0.wrapping_add(24u64) as u64)) as *const u8).read_unaligned() != 0);
		v14 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v16 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v12 {
			v21 = a0.wrapping_add(32u64);
			v26 = (((v14.wrapping_add(((v16.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
			v27 = i989ee79ad422104f(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v0, v21, splat(v26 as u32), splat(a2 as u32));
			v33 = v27;
			break 'b3;
		} else {
			v30 = ic2892f349fd69630(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v0, v17, splat(v19.wrapping_add(40u32) as u32), splat(a1 as u32), splat(a2 as u32));
			v31 = v30;
			v33 = v31;
			break 'b3;
		}
	}
	return v33;
}

/// `merge_ranges_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c5210102a18d8b5(cx: Cx) {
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
	i06ac05108ebee23c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `square_map_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1c80233016def458(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v73: u32;
	let mut v74: R<1>;
	let mut v79: u32;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: u32;
	let mut v87: bool;
	let mut v90: R<1>;
	let mut v102: R<1>;
	let mut v98: u32;
	let mut v100: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v103: R<1>;
	let mut v106: u32;
	let mut v107: u64;
	let mut v109: u32;
	let mut v110: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v119: u64;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v124: u64;
	let mut v125: R<2>;
	v10 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64 + 7936);
	v50 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64 + 38400);
	{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v50 as u64) as *mut u8, 176); }
	{ let f = [(v50 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v49 as u64) as *mut u8, 176); }
	v55 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v10, a5, a3, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v59 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v10, a5, a3, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v69 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v70 = a4.wrapping_add(v69);
			v71 = a5.wrapping_add(v69);
			v73 = a27.wrapping_sub(v59).wrapping_mul(8u32);
			v74 = add_r(splat(v73 as u32), a28);
			v79 = (((v70.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v80 = cge_r(v74, splat(v79 as u32));
			v81 = v80;
			v82 = bic_r(v10, v81);
			v83 = any(&v82);
			if v83 {
				'b8: {
					v86 = (((v71.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v87 = (v86 != 0u32);
					if v87 {
						v102 = splat(if v87 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v98 = (((v71.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v100 = bsl_r(v82, splat(if ((v98 != 0u32)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
						v102 = v100;
						break 'b8;
					}
				}
				v103 = bsl_r(v82, v102, v80);
				v90 = v103;
				break 'b7;
			} else {
				v90 = v80;
				break 'b7;
			}
		}
		v91 = v90;
		v92 = and_r(v10, v91);
		v93 = bic_r(v10, v92);
		v94 = any(&v93);
		if v94 {
			v106 = (((v63.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v107 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v93, v49, v106);
			v109 = (((v63.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v110 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v93, v49, v109);
			v112 = (((v107.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v113 = v110.wrapping_add(320u64);
			(((v113 as u64)) as *mut u64).write_unaligned(16u64.wrapping_add(8u64.wrapping_mul(v112)));
			(((v110.wrapping_add(328u64) as u64)) as *mut u64).write_unaligned(v112);
			v119 = v107.wrapping_add(336u64);
			v121 = mul64(cat_w(v74, R([vdupq_n_u32(0); 1])), splat64(8u64 as u64));
			v123 = ld_u64((0u64.wrapping_add((v119 as u64))) as *const u8, ix_on(v93, v74), 8);
			v124 = v110.wrapping_add(336u64);
			v125 = add64(splat64(v124 as u64), v121);
			{ let i = words1(v74); stj_u64(v93, mul64(mul64(v123, v123), v123), |j| ((0u64.wrapping_add((v124 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			return ;
		} else {
			return ;
		}
	}
}

/// `tr_spec`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1cca6f2e0e0ce44c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64) -> bool {
	let mut v6: R<1>;
	let mut v12: u32;
	let mut v13: R<1>;
	let mut v16: bool;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v33: bool;
	let mut v37: u32;
	let mut v50: bool;
	let mut v47: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v62: u32;
	let mut v55: u32;
	let mut v58: u32;
	let mut v66: u32;
	let mut v108: u32;
	let mut v110: u32;
	let mut v112: u32;
	let mut v114: u32;
	let mut v120: u32;
	let mut v99: u32;
	let mut v72: u32;
	let mut v77: u64;
	let mut v81: u32;
	let mut v85: u32;
	let mut v122: u32;
	let mut v123: u32;
	let mut v124: u32;
	let mut v125: bool;
	let mut v127: u32;
	let mut v128: bool;
	let mut v90: u32;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: u32;
	let mut v135: u32;
	let mut v136: u32;
	let mut v137: u32;
	let mut v138: bool;
	let mut v141: u32;
	let mut v142: u32;
	let mut v143: bool;
	let mut v139: bool;
	let mut v157: u32;
	let mut v158: u32;
	let mut v543: u32;
	let mut v553: u32;
	let mut v147: u32;
	let mut v148: u32;
	let mut v149: u32;
	let mut v151: u32;
	let mut v154: u32;
	let mut v228: R<1>;
	let mut v229: u32;
	let mut v230: u32;
	let mut v231: u32;
	let mut v232: bool;
	let mut v564: u32;
	let mut v165: u32;
	let mut v166: u32;
	let mut v236: R<1>;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v173: u32;
	let mut v174: u32;
	let mut v239: u32;
	let mut v240: u32;
	let mut v575: u32;
	let mut v584: u32;
	let mut v217: u32;
	let mut v181: u32;
	let mut v182: u32;
	let mut v188: u32;
	let mut v250: u32;
	let mut v186: u32;
	let mut v189: u32;
	let mut v243: u32;
	let mut v244: u32;
	let mut v251: bool;
	let mut v195: u32;
	let mut v248: u32;
	let mut v279: bool;
	let mut v276: bool;
	let mut v260: u32;
	let mut v282: bool;
	let mut v285: bool;
	let mut v269: u32;
	let mut v270: u32;
	let mut v271: bool;
	let mut v334: bool;
	let mut v177: u32;
	let mut v327: u8;
	let mut v328: u32;
	let mut v331: bool;
	let mut v289: bool;
	let mut v290: u32;
	let mut v296: u8;
	let mut v299: bool;
	let mut v301: u32;
	let mut v348: bool;
	let mut v346: bool;
	let mut v352: bool;
	let mut v355: bool;
	let mut v304: u32;
	let mut v308: bool;
	let mut v336: u32;
	let mut v337: bool;
	let mut v311: bool;
	let mut v314: bool;
	let mut v339: u32;
	let mut v342: u32;
	let mut v344: bool;
	let mut v362: u32;
	let mut v364: bool;
	let mut v367: bool;
	let mut v463: bool;
	let mut v379: bool;
	let mut v376: bool;
	let mut v471: u32;
	let mut v479: u32;
	let mut v382: bool;
	let mut v385: bool;
	let mut v421: bool;
	let mut v489: u32;
	let mut v490: u32;
	let mut v369: u32;
	let mut v370: u32;
	let mut v371: bool;
	let mut v438: bool;
	let mut v431: u8;
	let mut v432: u32;
	let mut v435: bool;
	let mut v439: bool;
	let mut v442: u32;
	let mut v502: u32;
	let mut v531: u64;
	let mut v389: bool;
	let mut v390: u32;
	let mut v397: u8;
	let mut v400: bool;
	let mut v402: u32;
	let mut v445: bool;
	let mut v508: u64;
	let mut v512: u32;
	let mut v538: u32;
	let mut v449: bool;
	let mut v452: bool;
	let mut v516: u32;
	let mut v405: u32;
	let mut v409: bool;
	let mut v412: bool;
	let mut v415: bool;
	v6 = k;
	v12 = 0u32;
	v13 = R([vdupq_n_u32(0); 1]);
	v16 = false;
	v27 = 0u32;
	'l1: loop {
		'b6: {
			v28 = (v27 as u64);
			v29 = a3.wrapping_add(v28);
			v31 = (((a0.wrapping_add(v28) as u64)) as *const u32).read_unaligned();
			(((v29 as u64)) as *mut u32).write_unaligned(v31);
			v33 = any(&v6);
			if v33 {
				v37 = v27.wrapping_add(4u32);
				if v33 {
					if ((v37 < 128u32)) {
						v27 = v37;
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
			if ((a2 == 0u32)) {
				v50 = true;
				break 'b11;
			} else {
				'b15: {
					v47 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					if ((0u32 < v47)) {
						(v52, v53) = (0u32, 0u32);
						'l14: loop {
							'b20: {
								v55 = 64u32.wrapping_add(v52.wrapping_mul(16u32));
								v58 = (((a0.wrapping_add(((v55 as u64))) as u64)) as *const u32).read_unaligned();
								if ((((v58 & 1u32)) != 0u32)) {
									v66 = v53;
									break 'b20;
								} else {
									if v33 {
										'b33: {
											if v33 {
												v72 = 0u32;
												'l32: loop {
													v77 = a3.wrapping_add(((64u32.wrapping_add(v53.wrapping_mul(16u32)).wrapping_add(v72) as u64)));
													v81 = (((a0.wrapping_add(((v55.wrapping_add(v72) as u64))) as u64)) as *const u32).read_unaligned();
													(((v77 as u64)) as *mut u32).write_unaligned(v81);
													if v33 {
														v90 = if any(&v6) { v72.wrapping_add(4u32) } else { v72 };
														if v33 {
															if ((v90 < 16u32)) {
																v72 = v90;
																continue 'l32;
															} else {
																break 'b33;
															}
														} else {
															break 'b33;
														}
													} else {
														break 'b33;
													}
												}
											} else {
												break 'b33;
											}
										}
										v85 = if any(&v6) { v53.wrapping_add(1u32) } else { v53 };
										v66 = v85;
										break 'b20;
									} else {
										v66 = v53;
										break 'b20;
									}
								}
							}
							if v33 {
								v99 = if any(&v6) { v52.wrapping_add(1u32) } else { v52 };
								if v33 {
									if ((v99 < v47)) {
										(v52, v53) = (v99, v66);
										continue 'l14;
									} else {
										v62 = v66;
										break 'b15;
									}
								} else {
									v62 = v66;
									break 'b15;
								}
							} else {
								v62 = v66;
								break 'b15;
							}
						}
					} else {
						v62 = 0u32;
						break 'b15;
					}
				}
				if v33 {
					'b29: {
						v108 = (((a1.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
						v110 = (((a1.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
						v112 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v114 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						if ((v114 != 0u32)) {
							v120 = 1u32;
							break 'b29;
						} else {
							v120 = 0u32;
							break 'b29;
						}
					}
					'b41: {
						if v33 {
							(v122, v123, v124, v125) = (v12, 16u32, v62, true);
							'l40: loop {
								'b51: {
									if v33 {
										(v132, v133, v134, v135, v136, v137, v138) = (v6, v13, v122, 0u32, 0u32, v124, v125);
										'l50: loop {
											'b63: {
												v139 = any(&v132);
												if v139 {
													if ((0u32 < v110)) {
														(v147, v148, v149) = (0u32, v134, 4294967295u32);
														'l67: loop {
															'b81: {
																v151 = v108.wrapping_add(8u32.wrapping_mul(v147));
																v154 = (((a1.wrapping_add(((v151 as u64))) as u64)) as *const u32).read_unaligned();
																if ((v154 != a2)) {
																	(v165, v166) = (v148, v149);
																	break 'b81;
																} else {
																	if v139 {
																		'b105: {
																			v173 = (((a1.wrapping_add(((v151.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v174 = v173.wrapping_shr(16u32 as u32);
																			if v139 {
																				(v181, v182) = (0u32, 0u32);
																				'l104: loop {
																					v186 = if any(&v132) { v182.wrapping_add(((v174.wrapping_shr(v181 as u32) & 1u32))) } else { v182 };
																					if v139 {
																						v195 = if any(&v132) { v181.wrapping_add(1u32) } else { v181 };
																						if v139 {
																							if ((v195 < 32u32)) {
																								(v181, v182) = (v195, v186);
																								continue 'l104;
																							} else {
																								v188 = v186;
																								break 'b105;
																							}
																						} else {
																							v188 = v186;
																							break 'b105;
																						}
																					} else {
																						v188 = v186;
																						break 'b105;
																					}
																				}
																			} else {
																				v188 = 0u32;
																				break 'b105;
																			}
																		}
																		v189 = if any(&v132) { v188 } else { v148 };
																		if ((v189 == v123)) {
																			'b133: {
																				if ((v135 == 0u32)) {
																					break 'b133;
																				} else {
																					if ((v174 > v136)) {
																						break 'b133;
																					} else {
																						(v165, v166) = (v189, v149);
																						break 'b81;
																					}
																				}
																			}
																			'b149: {
																				if ((v149 == 4294967295u32)) {
																					break 'b149;
																				} else {
																					if ((v174 < v149)) {
																						break 'b149;
																					} else {
																						(v165, v166) = (v189, v149);
																						break 'b81;
																					}
																				}
																			}
																			v177 = if any(&v132) { v174 } else { v149 };
																			(v165, v166) = (v189, v177);
																			break 'b81;
																		} else {
																			(v165, v166) = (v189, v149);
																			break 'b81;
																		}
																	} else {
																		(v165, v166) = (v148, v149);
																		break 'b81;
																	}
																}
															}
															if v139 {
																v217 = if any(&v132) { v147.wrapping_add(1u32) } else { v147 };
																if v139 {
																	if ((v217 < v110)) {
																		(v147, v148, v149) = (v217, v165, v166);
																		continue 'l67;
																	} else {
																		(v157, v158) = (v166, v165);
																		break 'b63;
																	}
																} else {
																	(v157, v158) = (v166, v165);
																	break 'b63;
																}
															} else {
																(v157, v158) = (v166, v165);
																break 'b63;
															}
														}
													} else {
														(v157, v158) = (4294967295u32, v134);
														break 'b63;
													}
												} else {
													(v157, v158) = (4294967295u32, v134);
													break 'b63;
												}
											}
											'b78: {
												if v139 {
													if ((v157 == 4294967295u32)) {
														v236 = orr_r(v133, v132);
														(v228, v229, v230, v231, v232) = (v236, v135, v136, v137, v138);
														break 'b78;
													} else {
														if v139 {
															'b108: {
																v239 = if any(&v132) { 1u32 } else { v135 };
																v240 = if any(&v132) { v157 } else { v136 };
																if v139 {
																	if ((0u32.wrapping_add(v120) < v112)) {
																		(v243, v244) = (0u32, v120);
																		'l119: loop {
																			v248 = if any(&v132) { v244.wrapping_add(((v157.wrapping_shr(v243 as u32) & 1u32))) } else { v244 };
																			if v139 {
																				v260 = if any(&v132) { v243.wrapping_add(1u32) } else { v243 };
																				if v139 {
																					if ((v260.wrapping_add(v120) < v112)) {
																						(v243, v244) = (v260, v248);
																						continue 'l119;
																					} else {
																						v250 = v248;
																						break 'b108;
																					}
																				} else {
																					v250 = v248;
																					break 'b108;
																				}
																			} else {
																				v250 = v248;
																				break 'b108;
																			}
																		}
																	} else {
																		v250 = v120;
																		break 'b108;
																	}
																} else {
																	v250 = v120;
																	break 'b108;
																}
															}
															'b130: {
																v251 = (v250 <= v112);
																if v139 {
																	'b138: {
																		v279 = (0u32.wrapping_add(v120) < v112);
																		if v279 {
																			v282 = if any(&v132) { v251 } else { v279 };
																			v285 = v282;
																			break 'b138;
																		} else {
																			v285 = v279;
																			break 'b138;
																		}
																	}
																	if v285 {
																		(v269, v270, v271) = (0u32, 0u32, v251);
																		'l152: loop {
																			'b160: {
																				if ((((v157.wrapping_shr(v269 as u32) & 1u32)) == 0u32)) {
																					(v289, v290) = (v271, v270);
																					break 'b160;
																				} else {
																					v296 = (((a3.wrapping_add(((48u32.wrapping_add(v270) as u64))) as u64)) as *const u8).read_unaligned();
																					v299 = if any(&v132) { ((((v296 as u32)) == v269)) } else { v271 };
																					v301 = if any(&v132) { v270.wrapping_add(1u32) } else { v270 };
																					(v289, v290) = (v299, v301);
																					break 'b160;
																				}
																			}
																			if v139 {
																				v304 = if any(&v132) { v269.wrapping_add(1u32) } else { v269 };
																				if v139 {
																					'b180: {
																						v308 = (v304.wrapping_add(v120) < v112);
																						if v308 {
																							v311 = if any(&v132) { v289 } else { v308 };
																							v314 = v311;
																							break 'b180;
																						} else {
																							v314 = v308;
																							break 'b180;
																						}
																					}
																					if v314 {
																						(v269, v270, v271) = (v304, v290, v289);
																						continue 'l152;
																					} else {
																						v276 = v289;
																						break 'b130;
																					}
																				} else {
																					v276 = v289;
																					break 'b130;
																				}
																			} else {
																				v276 = v289;
																				break 'b130;
																			}
																		}
																	} else {
																		v276 = v251;
																		break 'b130;
																	}
																} else {
																	v276 = v251;
																	break 'b130;
																}
															}
															if v139 {
																'b155: {
																	if v276 {
																		if ((v120 != 0u32)) {
																			v327 = (((a3.wrapping_add(((48u32.wrapping_add(v250).wrapping_sub(1u32) as u64))) as u64)) as *const u8).read_unaligned();
																			v328 = (v327 as u32);
																			v331 = if any(&v132) { ((v328 == v112.wrapping_sub(1u32))) } else { v276 };
																			v334 = v331;
																			break 'b155;
																		} else {
																			v334 = v276;
																			break 'b155;
																		}
																	} else {
																		v334 = v276;
																		break 'b155;
																	}
																}
																'b163: {
																	if v139 {
																		'b166: {
																			v348 = (0u32 < v137);
																			if v348 {
																				v352 = if any(&v132) { ((!v334)) } else { v348 };
																				v355 = v352;
																				break 'b166;
																			} else {
																				v355 = v348;
																				break 'b166;
																			}
																		}
																		if v355 {
																			(v336, v337) = (0u32, v334);
																			'l177: loop {
																				'b187: {
																					v339 = 64u32.wrapping_add(v336.wrapping_mul(16u32));
																					v342 = (((a3.wrapping_add(((v339 as u64))) as u64)) as *const u32).read_unaligned();
																					v344 = (((v342 & 1u32)) != 0u32);
																					if v344 {
																						v362 = (((a3.wrapping_add(((v339.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v364 = if any(&v132) { ((v362 >= v250)) } else { v344 };
																						v367 = v364;
																						break 'b187;
																					} else {
																						v367 = v344;
																						break 'b187;
																					}
																				}
																				'b197: {
																					if v139 {
																						'b200: {
																							v379 = (0u32.wrapping_add(v120) < v112);
																							if v379 {
																								v382 = if any(&v132) { v367 } else { v379 };
																								v385 = v382;
																								break 'b200;
																							} else {
																								v385 = v379;
																								break 'b200;
																							}
																						}
																						if v385 {
																							(v369, v370, v371) = (0u32, 0u32, v367);
																							'l214: loop {
																								'b232: {
																									if ((((v157.wrapping_shr(v369 as u32) & 1u32)) == 0u32)) {
																										(v389, v390) = (v371, v370);
																										break 'b232;
																									} else {
																										v397 = (((a3.wrapping_add(((v339.wrapping_add(8u32).wrapping_add(v370) as u64))) as u64)) as *const u8).read_unaligned();
																										v400 = if any(&v132) { ((((v397 as u32)) == v369)) } else { v371 };
																										v402 = if any(&v132) { v370.wrapping_add(1u32) } else { v370 };
																										(v389, v390) = (v400, v402);
																										break 'b232;
																									}
																								}
																								if v139 {
																									v405 = if any(&v132) { v369.wrapping_add(1u32) } else { v369 };
																									if v139 {
																										'b250: {
																											v409 = (v405.wrapping_add(v120) < v112);
																											if v409 {
																												v412 = if any(&v132) { v389 } else { v409 };
																												v415 = v412;
																												break 'b250;
																											} else {
																												v415 = v409;
																												break 'b250;
																											}
																										}
																										if v415 {
																											(v369, v370, v371) = (v405, v390, v389);
																											continue 'l214;
																										} else {
																											v376 = v389;
																											break 'b197;
																										}
																									} else {
																										v376 = v389;
																										break 'b197;
																									}
																								} else {
																									v376 = v389;
																									break 'b197;
																								}
																							}
																						} else {
																							v376 = v367;
																							break 'b197;
																						}
																					} else {
																						v376 = v367;
																						break 'b197;
																					}
																				}
																				'b210: {
																					if v139 {
																						'b217: {
																							if v376 {
																								if ((v120 != 0u32)) {
																									v431 = (((a3.wrapping_add(((v339.wrapping_add(8u32).wrapping_add(v250).wrapping_sub(1u32) as u64))) as u64)) as *const u8).read_unaligned();
																									v432 = (v431 as u32);
																									v435 = if any(&v132) { ((v432 == v112.wrapping_sub(1u32))) } else { v376 };
																									v438 = v435;
																									break 'b217;
																								} else {
																									v438 = v376;
																									break 'b217;
																								}
																							} else {
																								v438 = v376;
																								break 'b217;
																							}
																						}
																						v439 = if any(&v132) { v438 } else { v337 };
																						v421 = v439;
																						break 'b210;
																					} else {
																						v421 = v337;
																						break 'b210;
																					}
																				}
																				if v139 {
																					v442 = if any(&v132) { v336.wrapping_add(1u32) } else { v336 };
																					if v139 {
																						'b239: {
																							v445 = (v442 < v137);
																							if v445 {
																								v449 = if any(&v132) { ((!v421)) } else { v445 };
																								v452 = v449;
																								break 'b239;
																							} else {
																								v452 = v445;
																								break 'b239;
																							}
																						}
																						if v452 {
																							(v336, v337) = (v442, v421);
																							continue 'l177;
																						} else {
																							v346 = v421;
																							break 'b163;
																						}
																					} else {
																						v346 = v421;
																						break 'b163;
																					}
																				} else {
																					v346 = v421;
																					break 'b163;
																				}
																			}
																		} else {
																			v346 = v334;
																			break 'b163;
																		}
																	} else {
																		v346 = v334;
																		break 'b163;
																	}
																}
																if v139 {
																	if v346 {
																		(v228, v229, v230, v231, v232) = (v133, v239, v240, v137, v138);
																		break 'b78;
																	} else {
																		if v139 {
																			'b188: {
																				if ((v137 == 4u32)) {
																					break 'b188;
																				} else {
																					if ((v250 > 8u32)) {
																						break 'b188;
																					} else {
																						if v139 {
																							'b205: {
																								v471 = 64u32.wrapping_add(v137.wrapping_mul(16u32));
																								(((a3.wrapping_add(((v471 as u64))) as u64)) as *mut u32).write_unaligned(1u32);
																								(((a3.wrapping_add(((v471.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(v250);
																								v479 = v471.wrapping_add(8u32);
																								(((a3.wrapping_add(((v479 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
																								(((a3.wrapping_add(((v471.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
																								if v139 {
																									if ((0u32.wrapping_add(v120) < v112)) {
																										(v489, v490) = (0u32, 0u32);
																										'l211: loop {
																											'b228: {
																												if ((((v157.wrapping_shr(v489 as u32) & 1u32)) == 0u32)) {
																													v502 = v490;
																													break 'b228;
																												} else {
																													if v139 {
																														v508 = a3.wrapping_add(((v479.wrapping_add(v490) as u64)));
																														(((v508 as u64)) as *mut u8).write_unaligned(((v489 as u8)));
																														v512 = if any(&v132) { v490.wrapping_add(1u32) } else { v490 };
																														v502 = v512;
																														break 'b228;
																													} else {
																														v502 = v490;
																														break 'b228;
																													}
																												}
																											}
																											if v139 {
																												v516 = if any(&v132) { v489.wrapping_add(1u32) } else { v489 };
																												if v139 {
																													if ((v516.wrapping_add(v120) < v112)) {
																														(v489, v490) = (v516, v502);
																														continue 'l211;
																													} else {
																														break 'b205;
																													}
																												} else {
																													break 'b205;
																												}
																											} else {
																												break 'b205;
																											}
																										}
																									} else {
																										break 'b205;
																									}
																								} else {
																									break 'b205;
																								}
																							}
																							if v139 {
																								'b231: {
																									if ((v120 != 0u32)) {
																										v531 = a3.wrapping_add(((v479.wrapping_add(v250).wrapping_sub(1u32) as u64)));
																										(((v531 as u64)) as *mut u8).write_unaligned(((v112.wrapping_sub(1u32) as u8)));
																										break 'b231;
																									} else {
																										break 'b231;
																									}
																								}
																								v538 = if any(&v132) { v137.wrapping_add(1u32) } else { v137 };
																								(v228, v229, v230, v231, v232) = (v133, v239, v240, v538, v138);
																								break 'b78;
																							} else {
																								(v228, v229, v230, v231, v232) = (v133, v239, v240, v137, v138);
																								break 'b78;
																							}
																						} else {
																							(v228, v229, v230, v231, v232) = (v133, v239, v240, v137, v138);
																							break 'b78;
																						}
																					}
																				}
																			}
																			v463 = if any(&v132) { false } else { v138 };
																			(v228, v229, v230, v231, v232) = (v133, v239, v240, v137, v463);
																			break 'b78;
																		} else {
																			(v228, v229, v230, v231, v232) = (v133, v239, v240, v137, v138);
																			break 'b78;
																		}
																	}
																} else {
																	(v228, v229, v230, v231, v232) = (v133, v239, v240, v137, v138);
																	break 'b78;
																}
															} else {
																(v228, v229, v230, v231, v232) = (v133, v239, v240, v137, v138);
																break 'b78;
															}
														} else {
															(v228, v229, v230, v231, v232) = (v133, v135, v136, v137, v138);
															break 'b78;
														}
													}
												} else {
													(v228, v229, v230, v231, v232) = (v133, v135, v136, v137, v138);
													break 'b78;
												}
											}
											v233 = bic_r(v132, v228);
											v234 = any(&v233);
											if v234 {
												(v132, v133, v134, v135, v136, v137, v138) = (v233, v228, v158, v229, v230, v231, v232);
												continue 'l50;
											} else {
												(v141, v142, v143) = (v158, v231, v232);
												break 'b51;
											}
										}
									} else {
										(v141, v142, v143) = (v122, v124, v125);
										break 'b51;
									}
								}
								if v33 {
									v543 = if any(&v6) { v123.wrapping_sub(1u32) } else { v123 };
									if v33 {
										if ((v543 >= 1u32)) {
											(v122, v123, v124, v125) = (v141, v543, v142, v143);
											continue 'l40;
										} else {
											(v127, v128) = (v142, v143);
											break 'b41;
										}
									} else {
										(v127, v128) = (v142, v143);
										break 'b41;
									}
								} else {
									(v127, v128) = (v142, v143);
									break 'b41;
								}
							}
						} else {
							(v127, v128) = (v62, true);
							break 'b41;
						}
					}
					if v33 {
						'b60: {
							if v33 {
								if ((v127 < 4u32)) {
									v553 = v127;
									'l66: loop {
										'b80: {
											if v33 {
												v564 = 0u32;
												'l79: loop {
													(((a3.wrapping_add(((64u32.wrapping_add(v553.wrapping_mul(16u32)).wrapping_add(v564) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
													if v33 {
														v575 = if any(&v6) { v564.wrapping_add(4u32) } else { v564 };
														if v33 {
															if ((v575 < 16u32)) {
																v564 = v575;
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
										if v33 {
											v584 = if any(&v6) { v553.wrapping_add(1u32) } else { v553 };
											if v33 {
												if ((v584 < 4u32)) {
													v553 = v584;
													continue 'l66;
												} else {
													break 'b60;
												}
											} else {
												break 'b60;
											}
										} else {
											break 'b60;
										}
									}
								} else {
									break 'b60;
								}
							} else {
								break 'b60;
							}
						}
						(((a3.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(v127);
						v50 = v128;
						break 'b11;
					} else {
						v50 = v16;
						break 'b11;
					}
				} else {
					v50 = v16;
					break 'b11;
				}
			}
		}
		return v50;
	}
}

/// `k0_pass_scan`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1cd46ce424c66ab6(cx: Cx) {
	let mut v15: R<1>;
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
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: u32;
	let mut v49: R<1>;
	let mut v50: u64;
	let mut v51: u64;
	let mut v52: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v67: u32;
	let mut v70: u32;
	let mut v74: u32;
	let mut v79: u32;
	let mut v84: u32;
	let mut v98: u32;
	let mut v99: R<1>;
	let mut v100: u32;
	let mut v101: u64;
	let mut v102: u64;
	let mut v104: u64;
	let mut v107: u32;
	let mut v88: u32;
	let mut v93: u32;
	let mut v111: u32;
	let mut v115: u64;
	let mut v118: u64;
	let mut v124: u64;
	let mut v125: u64;
	let mut v126: u64;
	let mut v127: u32;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v132: u64;
	let mut v137: u32;
	let mut v138: bool;
	let mut v152: R<1>;
	let mut v149: u32;
	let mut v150: bool;
	let mut v143: u32;
	let mut v144: bool;
	let mut v153: bool;
	let mut v161: R<1>;
	let mut v157: u32;
	let mut v159: R<1>;
	let mut v174: u32;
	let mut v175: u64;
	let mut v176: u64;
	let mut v178: u64;
	let mut v180: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v185: u64;
	let mut v186: u32;
	let mut v191: u32;
	let mut v193: u32;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: u32;
	let mut v169: u32;
	let mut v163: i32;
	let mut v165: R<1>;
	let mut v199: bool;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v211: R<1>;
	let mut v215: R<1>;
	let mut v218: R<1>;
	let mut v220: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: bool;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: u32;
	let mut v306: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: R<1>;
	let mut v311: R<2>;
	let mut v315: R<2>;
	let mut v318: R<2>;
	let mut v321: R<2>;
	let mut v323: R<2>;
	let mut v325: u64;
	let mut v326: u32;
	let mut v327: R<1>;
	let mut v329: u64;
	let mut v330: R<1>;
	let mut v331: u32;
	let mut v334: u64;
	let mut v335: R<1>;
	let mut v336: u32;
	let mut v338: u64;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: i64;
	let mut v345: R<1>;
	let mut v304: bool;
	let mut v234: u32;
	let mut v241: u32;
	let mut v242: R<1>;
	let mut v236: u32;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v293: u32;
	let mut v252: R<2>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v352: R<2>;
	let mut v357: R<1>;
	let mut v358: bool;
	let mut v360: R<1>;
	let mut v374: u32;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v294: u32;
	let mut v258: bool;
	let mut v365: R<1>;
	let mut v392: bool;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v260: R<1>;
	let mut v368: u32;
	let mut v398: bool;
	let mut v273: R<2>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v261: R<1>;
	let mut v262: u32;
	let mut v401: R<1>;
	let mut v394: R<1>;
	let mut v395: bool;
	let mut v288: R<1>;
	let mut v404: R<1>;
	let mut v405: u32;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: bool;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: R<1>;
	let mut v764: R<1>;
	let mut v773: R<1>;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v836: R<1>;
	let mut v451: R<1>;
	let mut v455: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v752: u32;
	let mut v765: R<2>;
	let mut v768: R<2>;
	let mut v769: R<1>;
	let mut v771: bool;
	let mut v774: R<1>;
	let mut v775: u64;
	let mut v837: bool;
	let mut v464: R<1>;
	let mut v465: R<2>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: u32;
	let mut v781: R<1>;
	let mut v795: R<1>;
	let mut v783: u32;
	let mut v788: u32;
	let mut v789: u64;
	let mut v790: R<1>;
	let mut v791: u32;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v840: R<1>;
	let mut v841: R<1>;
	let mut v842: bool;
	let mut v471: R<2>;
	let mut v796: u32;
	let mut v804: u64;
	let mut v806: R<1>;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v812: R<1>;
	let mut v814: R<1>;
	let mut v815: R<1>;
	let mut v816: R<1>;
	let mut v818: R<1>;
	let mut v819: R<1>;
	let mut v820: bool;
	let mut v475: R<1>;
	let mut v476: u32;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v541: R<2>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v823: R<1>;
	let mut v847: R<1>;
	let mut v848: R<1>;
	let mut v849: R<1>;
	let mut v850: R<1>;
	let mut v851: R<1>;
	let mut v869: R<1>;
	let mut v870: R<1>;
	let mut v871: R<1>;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v492: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v501: R<1>;
	let mut v502: R<2>;
	let mut v505: R<2>;
	let mut v506: R<1>;
	let mut v507: u32;
	let mut v509: R<2>;
	let mut v544: R<1>;
	let mut v545: u32;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v826: u32;
	let mut v854: u32;
	let mut v855: R<1>;
	let mut v858: R<1>;
	let mut v859: R<1>;
	let mut v861: R<2>;
	let mut v862: u32;
	let mut v865: u64;
	let mut v866: u32;
	let mut v872: R<1>;
	let mut v873: bool;
	let mut v514: u32;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v561: R<1>;
	let mut v566: R<1>;
	let mut v569: R<1>;
	let mut v570: R<1>;
	let mut v571: bool;
	let mut v715: R<1>;
	let mut v719: R<1>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v724: u64;
	let mut v726: R<1>;
	let mut v727: R<1>;
	let mut v732: R<1>;
	let mut v877: R<1>;
	let mut v888: R<1>;
	let mut v889: R<1>;
	let mut v879: u32;
	let mut v880: R<1>;
	let mut v881: R<1>;
	let mut v884: R<1>;
	let mut v886: R<1>;
	let mut v905: R<1>;
	let mut v575: u32;
	let mut v585: R<2>;
	let mut v586: R<1>;
	let mut v733: R<2>;
	let mut v735: u64;
	let mut v736: R<2>;
	let mut v737: R<2>;
	let mut v738: R<1>;
	let mut v739: u32;
	let mut v740: R<1>;
	let mut v891: R<1>;
	let mut v892: bool;
	let mut v744: u32;
	let mut v895: R<1>;
	let mut v594: R<1>;
	let mut v595: R<1>;
	let mut v596: R<1>;
	let mut v600: R<1>;
	let mut v602: R<1>;
	let mut v604: R<1>;
	let mut v605: bool;
	let mut v898: u32;
	let mut v618: R<1>;
	let mut v619: u32;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v632: R<1>;
	let mut v633: R<1>;
	let mut v635: R<1>;
	let mut v640: R<1>;
	let mut v641: R<2>;
	let mut v642: R<1>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v650: R<2>;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v693: u32;
	let mut v668: R<2>;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v677: R<2>;
	let mut v681: u32;
	let mut v657: u32;
	let mut v614: R<2>;
	let mut v615: R<2>;
	let mut v684: u32;
	let mut v685: u32;
	let mut v688: u64;
	let mut v689: u32;
	let mut v691: u32;
	let mut v704: u32;
	'b5: {
		v15 = R([vdupq_n_u32(u32::MAX); 1]);
		v16 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(3) as u64);
		v20 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v38 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v39 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v40 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v41 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v42 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v43 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v44 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v49 = R([vdupq_n_u32(0); 1]);
		v50 = (cx.tg as u64 + 0);
		v51 = (cx.tg as u64 + 528);
		v52 = 0u32;
		v64 = (((v19.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v66 = (((v19.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v67 = (((v19 as u64)) as *const u32).read_unaligned();
		if ((v43 != 0)) {
			v70 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v74 = (((v43.wrapping_add((((v44 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v70 >= v74)) {
				return;
			} else {
				v79 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v84 = (((v43.wrapping_add((((v44.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v79 >= v84)) {
					return;
				} else {
					v88 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v93 = (((v43.wrapping_add((((v44.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v88 >= v93)) {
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
	v98 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v99 = iota(cx.lid0);
	v100 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v101 = (cx.fp as u64 + 16896);
	v102 = (cx.fp as u64 + 22528);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v15, v16, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35, v36, v37, v38, v39, v40, v41, v42);
	v104 = (cx.fp as u64 + 61952);
	{ let f = [(v104 as u64); 8]; core::ptr::copy(f[first(&v15)] as *const u8, (v102 as u64) as *mut u8, 176); }
	{ let f = [(v102 as u64); 8]; core::ptr::copy(f[first(&v15)] as *const u8, (v101 as u64) as *mut u8, 176); }
	v107 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v15, v21, v19, v98);
	if ((v107 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v111 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v15, v21, v19, v107);
			v115 = v17.wrapping_add((((v107.wrapping_mul(v64) as u64)).wrapping_mul(4u64)));
			v118 = v18.wrapping_add(((v107.wrapping_mul(v66) as u64)));
			v124 = ((v107.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v125 = v20.wrapping_add(v124);
			v126 = v21.wrapping_add(v124);
			v127 = v98.wrapping_sub(v111);
			v129 = ceq_r(v99, splat(0u32 as u32));
			v130 = any(&v129);
			if v130 {
				'b17: {
					v132 = v50.wrapping_add(0u64);
					v137 = (((v125.wrapping_add((((0u32.wrapping_add(v67) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v138 = (v127 >= v137);
					if v138 {
						v152 = splat(if v138 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v149 = (((v126.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v150 = (v149 != 0u32);
							if v150 {
								v161 = splat(if v150 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v157 = (((v126.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v159 = bsl_r(v129, splat(if ((v157 != 0u32)) { u32::MAX } else { 0 }), splat(if v150 { u32::MAX } else { 0 }));
								v161 = v159;
								break 'b24;
							}
						}
						v163 = (words1(and_r(v161, splat(1)))[first(&v129)] as i32);
						v165 = bsl_r(v129, splat(if ((v163 != 0)) { u32::MAX } else { 0 }), splat(if v138 { u32::MAX } else { 0 }));
						v152 = v165;
						break 'b17;
					}
				}
				'b26: {
					v153 = (words1(v152)[first(&v129)] != 0);
					if v153 {
						v169 = 1u32;
						break 'b26;
					} else {
						v169 = 0u32;
						break 'b26;
					}
				}
				(((v132 as u64)) as *mut u32).write_unaligned(v169);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v143 = (((v50.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v144 = (v143 != 0u32);
		if v144 {
			return;
		} else {
			v174 = (((v115.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v175 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v15, v101, v174);
			v176 = (cx.fp as u64 + 45056);
			{ let f = [(v101 as u64); 8]; core::ptr::copy(f[first(&v15)] as *const u8, (v176 as u64) as *mut u8, 176); }
			v178 = (((v118 as u64)) as *const u64).read_unaligned();
			v180 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(51712), ..cx }, v15, v176, ((v178 as u32)));
			v182 = (((v115.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
			v183 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v15, v101, v182);
			v185 = (((v180.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v186 = (v185 as u32);
			v191 = (((v175.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(v186)) as u64))) as u64)) as *const u32).read_unaligned();
			(v193, v194, v195, v196, v197) = (0u32, splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), 4294967295u32);
			'l25: loop {
				v199 = ((v193 < v191));
				if v199 {
					'b33: {
						v201 = add_r(splat(v193 as u32), v99);
						v202 = clt_r(v201, splat(v191 as u32));
						v203 = v202;
						v204 = any(&v203);
						if v204 {
							v211 = bsl_r(v203, splat(420u32.wrapping_add(4u32.wrapping_mul(v186.wrapping_add(1u32))) as u32), v194);
							v215 = add_r(v211, mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v201), splat(0u32 as u32))));
							v218 = ld_u32((0u64.wrapping_add((v175 as u64))) as *const u8, ix_on(v203, v215), 1);
							v220 = bsl_r(v203, ceq_r(v218, splat(4294967295u32 as u32)), v202);
							(v223, v224) = (v220, v211);
							break 'b33;
						} else {
							(v223, v224) = (v202, v194);
							break 'b33;
						}
					}
					'b41: {
						v225 = v223;
						v226 = bic_r(v15, v225);
						v228 = bsl_r(v226, splat(4294967295u32 as u32), bsl_r(v225, v201, v195));
						v229 = and_r(v99, splat(7));
						v230 = R(core::array::from_fn(|r| vshlq_u32(v99.0[r], vdupq_n_s32(-3))));
						v231 = v100.checked_div(8u32).unwrap_or(0);
						if ((v231 <= 1u32)) {
							v234 = { let v = words1(v228); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
							(v241, v242) = (v234, v196);
							break 'b41;
						} else {
							'b48: {
								v236 = { let v = words1(v228); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
								v238 = ceq_r(v229, splat(0u32 as u32));
								v239 = any(&v238);
								if v239 {
									{ let i = words1(v230); stj_u32(v238, splat(v236 as u32), |j| ((0u64.wrapping_add((v50 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									break 'b48;
								} else {
									break 'b48;
								}
							}
							v252 = fla(cx.fp as u64 + 47104, 4);
							{ let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 47104)) as *mut u32).add(8 * r), v.0[r]); } }
							(v255, v256, v257) = (v15, v229, v196);
							'l52: loop {
								'b64: {
									v258 = any(&v255);
									if v258 {
										v266 = clt_r(v256, splat(v231 as u32));
										v267 = and_r(v255, v266);
										v268 = any(&v267);
										if v268 {
											v273 = add64(splat64(v50 as u64), mul64(cat_w(v256, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
											v274 = ld_u32((0u64.wrapping_add((v50 as u64))) as *const u8, ix_on(v267, v256), 4);
											v275 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 47104)) as *const u32).add(8 * r))));
											v277 = clt_r(v274, v275);
											v278 = and_r(v267, v277);
											v279 = bic_r(v267, v277);
											v280 = ld_u32(base_on(&v278, 0u64.wrapping_add((v50 as u64))), ix_on(v278, v256), 4);
											v281 = bsl_r(v278, v280, v257);
											v282 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 47104)) as *const u32).add(8 * r))));
											v283 = bsl_r(v279, v282, v281);
											{ let i = words1(iota(0)); stj_u32(v267, v283, |j| (((cx.fp as u64 + 47104)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v268 {
												v288 = bsl_r(v267, add_r(v256, splat(8u32 as u32)), v256);
												(v255, v256, v257) = (v267, v288, v283);
												continue 'l52;
											} else {
												v260 = v283;
												break 'b64;
											}
										} else {
											v260 = v257;
											break 'b64;
										}
									} else {
										v260 = v257;
										break 'b64;
									}
								}
								v261 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 47104)) as *const u32).add(8 * r))));
								v262 = { let v = words1(v261); let b = bits(&v15); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
								(v241, v242) = (v262, v260);
								break 'b41;
							}
						}
					}
					'b51: {
						if ((v241 < v197)) {
							v293 = v241;
							break 'b51;
						} else {
							v293 = v197;
							break 'b51;
						}
					}
					v294 = v193.wrapping_add(v100);
					(v193, v194, v195, v196, v197) = (v294, v224, v228, v242, v293);
					continue 'l25;
				} else {
					'b36: {
						if ((v197 != 4294967295u32)) {
							v297 = cne_r(v99, splat(0u32 as u32));
							v298 = bic_r(v15, v297);
							v299 = any(&v298);
							if v299 {
								v306 = fla(cx.fp as u64 + 38912, 4);
								{ let i = words1(iota(0)); stj_u32(v298, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 38912)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v308 = fla(cx.fp as u64 + 30720, 248);
								v309 = fla(cx.fp as u64 + 38656, 4);
								v310 = i500d9f00c87210c7(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v298, splat64(v101 as u64), v115, v118, splat(v197 as u32), v308, v309);
								v311 = fla(cx.fp as u64 + 39424, 152);
								zro(at((cx.fp as u64 + 39424), iota(0), 152), &v298, 152);
								zro(at((cx.fp as u64 + 39424), iota(0), 152), &v298, 36);
								{ let i = words1(iota(0)); stj_u32(v298, splat(0u32 as u32), |j| (((cx.fp as u64 + 39424)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
								v315 = fla(cx.fp as u64 + 39460, 152);
								zro(at((cx.fp as u64 + 39460), iota(0), 152), &v298, 36);
								{ let i = words1(iota(0)); stj_u32(v298, splat(0u32 as u32), |j| (((cx.fp as u64 + 39460)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
								v318 = fla(cx.fp as u64 + 39496, 152);
								zro(at((cx.fp as u64 + 39496), iota(0), 152), &v298, 72);
								{ let i = words1(iota(0)); stj_u64(v298, splat64(0u64 as u64), |j| (((cx.fp as u64 + 39496)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
								v321 = fla(cx.fp as u64 + 39568, 152);
								{ let i = words1(iota(0)); stj_u8(v298, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 39568)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
								v323 = fla(cx.fp as u64 + 39572, 152);
								{ let i = words1(iota(0)); stj_u32(v298, splat((0i64 as i32) as u32), |j| (((cx.fp as u64 + 39572)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
								v325 = v175.wrapping_add(328u64);
								v326 = (words1(v310)[first(&v298)] as u32);
								v327 = ia4b5dd195ba3509f(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v298, v308, v311, splat(v326 as u32), v306);
								(((v325 as u64)) as *mut u32).write_unaligned((words1(v327)[last(&v298)] as u32));
								v329 = v175.wrapping_add(320u64);
								v330 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38912)) as *const u32).add(8 * r))));
								v331 = (((cx.fp as u64 + 38912).wrapping_add(first(&v298) as u64 * 4)) as *const u32).read_unaligned();
								(((v329 as u64)) as *mut u64).write_unaligned(((v331 as u64)));
								v334 = v175.wrapping_add(332u64);
								v335 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 38656)) as *const u32).add(8 * r))));
								v336 = (((cx.fp as u64 + 38656).wrapping_add(first(&v298) as u64 * 4)) as *const u32).read_unaligned();
								(((v334 as u64)) as *mut u32).write_unaligned(v336);
								v338 = v175.wrapping_add(344u64);
								v339 = fla(cx.fp as u64 + 30888, 248);
								v340 = ld_u64(((cx.fp as u64 + 30888)) as *const u8, iota(0), 248);
								v341 = (((cx.fp as u64 + 30888).wrapping_add(first(&v298) as u64 * 248)) as *const i64).read_unaligned();
								(((v338 as u64)) as *mut i64).write_unaligned(v341);
								(((v126.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(2147483648u32);
								v345 = orr_r(v297, v298);
								(v302, v303) = (v49, v345);
								break 'b36;
							} else {
								(v302, v303) = (v298, v297);
								break 'b36;
							}
						} else {
							(v302, v303) = (v15, v49);
							break 'b36;
						}
					}
					v304 = any(&v302);
					if v304 {
						'b50: {
							if v304 {
								(v350, v351) = (v302, splat(0u32 as u32));
								'l49: loop {
									v352 = fla(cx.fp as u64 + 30720, 36);
									sta_u32(add64(v352, mul64(cat_w(v351, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v350, splat(0u32 as u32));
									v357 = bic_r(v350, v303);
									v358 = any(&v357);
									if v358 {
										v365 = bsl_r(v357, add_r(v351, splat(1u32 as u32)), v351);
										if v358 {
											v368 = (words1(v365)[first(&v357)] as u32);
											if ((v368 < 9u32)) {
												(v350, v351) = (v357, v365);
												continue 'l49;
											} else {
												break 'b50;
											}
										} else {
											break 'b50;
										}
									} else {
										break 'b50;
									}
								}
							} else {
								break 'b50;
							}
						}
						v360 = bic_r(v302, v303);
						(v374, v375, v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390, v391) = (0u32, splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32));
						'l55: loop {
							'b69: {
								v392 = any(&v360);
								if v392 {
									v398 = ((v374 < v191));
									if v398 {
										'b77: {
											v401 = add_r(splat(v374 as u32), v99);
											if v392 {
												(v404, v405, v406, v407, v408, v409, v410, v411, v412, v413, v414, v415, v416, v417, v418, v419, v420, v421) = (v375, 0u32, v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390, v391);
												'l76: loop {
													'b88: {
														v423 = clt_r(v401, splat(v191 as u32));
														v424 = and_r(v360, v423);
														v425 = bic_r(v360, v423);
														v426 = any(&v424);
														if v426 {
															v451 = bsl_r(v424, splat(420u32.wrapping_add(4u32.wrapping_mul(v186.wrapping_add(1u32))) as u32), v404);
															v455 = add_r(v451, mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v401), splat(v405 as u32))));
															v458 = ld_u32((0u64.wrapping_add((v175 as u64))) as *const u8, ix_on(v424, v455), 1);
															v459 = bsl_r(v424, v458, v406);
															(v462, v463) = (v459, v451);
															break 'b88;
														} else {
															(v462, v463) = (v406, v404);
															break 'b88;
														}
													}
													'b110: {
														v464 = bsl_r(v425, splat(0u32 as u32), v462);
														v465 = fla(cx.fp as u64 + 33024, 8);
														v466 = and_r(v99, splat(7));
														v467 = R(core::array::from_fn(|r| vshlq_u32(v99.0[r], vdupq_n_s32(-3))));
														v468 = v100.checked_div(8u32).unwrap_or(0);
														if ((v468 <= 1u32)) {
															'b107: {
																v471 = fla(cx.fp as u64 + 47104, 4);
																{ let i = words1(iota(0)); stj_u32(v360, splat(0u32 as u32), |j| (((cx.fp as u64 + 47104)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																if v392 {
																	(v475, v476, v477, v478) = (v464, 1u32, v407, v408);
																	'l106: loop {
																		v479 = { let v = words1(v475); let l = words1(splat(v476 as u32)); let b = bits(&v360); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																		v480 = iota(cx.lid0 % 32);
																		v482 = cge_r(v480, splat(v476 as u32));
																		v483 = and_r(v360, v482);
																		v484 = bic_r(v360, v482);
																		v486 = bsl_r(v484, v475, bsl_r(v483, v479, v477));
																		v487 = bsl_r(v360, v486, v478);
																		v489 = cge_r(v466, splat(v476 as u32));
																		v490 = and_r(v360, v489);
																		v492 = bsl_r(v490, add_r(v475, v487), v475);
																		if v392 {
																			v514 = v476.wrapping_shl(1u32 as u32);
																			if v392 {
																				if ((v514 < 8u32)) {
																					(v475, v476, v477, v478) = (v492, v514, v486, v487);
																					continue 'l106;
																				} else {
																					(v494, v495, v496) = (v492, v486, v487);
																					break 'b107;
																				}
																			} else {
																				(v494, v495, v496) = (v492, v486, v487);
																				break 'b107;
																			}
																		} else {
																			(v494, v495, v496) = (v492, v486, v487);
																			break 'b107;
																		}
																	}
																} else {
																	(v494, v495, v496) = (v464, v407, v408);
																	break 'b107;
																}
															}
															v497 = bsl_r(v360, v494, v409);
															v498 = { let v = words1(v497); let l = words1(splat(7u32 as u32)); let b = bits(&v360); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
															v499 = bsl_r(v360, v498, v410);
															{ let i = words1(iota(0)); stj_u32(v360, v499, |j| (((cx.fp as u64 + 47104)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															v501 = bsl_r(v360, v494, v411);
															v502 = fla(cx.fp as u64 + 46848, 8);
															{ let i = words1(iota(0)); stj_u32(v360, sub_r(v501, v464), |j| (((cx.fp as u64 + 46848)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v505 = fla(cx.fp as u64 + 46852, 8);
															v506 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 47104)) as *const u32).add(8 * r))));
															v507 = (((cx.fp as u64 + 47104).wrapping_add(first(&v360) as u64 * 4)) as *const u32).read_unaligned();
															{ let i = words1(iota(0)); stj_u32(v360, splat(v507 as u32), |j| (((cx.fp as u64 + 46852)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v509 = fla(cx.fp as u64 + 48128, 8);
															cpy(at((cx.fp as u64 + 48128), iota(0), 8), at((cx.fp as u64 + 46848), iota(0), 8), &v360, 8);
															(v522, v523, v524, v525, v526, v527, v528, v529, v530, v531, v532, v533, v534, v535) = (v495, v496, v497, v499, v501, v412, v413, v414, v415, v416, v417, v418, v419, v420);
															break 'b110;
														} else {
															if v392 {
																'b118: {
																	v541 = fla(cx.fp as u64 + 47104, 4);
																	if v392 {
																		(v544, v545, v546, v547) = (v464, 1u32, v412, v413);
																		'l117: loop {
																			v548 = { let v = words1(v544); let l = words1(splat(v545 as u32)); let b = bits(&v360); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																			v549 = iota(cx.lid0 % 32);
																			v551 = cge_r(v549, splat(v545 as u32));
																			v552 = and_r(v360, v551);
																			v553 = bic_r(v360, v551);
																			v555 = bsl_r(v553, v544, bsl_r(v552, v548, v546));
																			v556 = bsl_r(v360, v555, v547);
																			v558 = cge_r(v466, splat(v545 as u32));
																			v559 = and_r(v360, v558);
																			v561 = bsl_r(v559, add_r(v544, v556), v544);
																			if v392 {
																				v575 = v545.wrapping_shl(1u32 as u32);
																				if v392 {
																					if ((v575 < 8u32)) {
																						(v544, v545, v546, v547) = (v561, v575, v555, v556);
																						continue 'l117;
																					} else {
																						(v563, v564, v565) = (v561, v555, v556);
																						break 'b118;
																					}
																				} else {
																					(v563, v564, v565) = (v561, v555, v556);
																					break 'b118;
																				}
																			} else {
																				(v563, v564, v565) = (v561, v555, v556);
																				break 'b118;
																			}
																		}
																	} else {
																		(v563, v564, v565) = (v464, v412, v413);
																		break 'b118;
																	}
																}
																'b139: {
																	v566 = bsl_r(v360, v563, v414);
																	{ let i = words1(iota(0)); stj_u32(v360, v566, |j| (((cx.fp as u64 + 47104)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																	v569 = ceq_r(v466, splat(7u32 as u32));
																	v570 = and_r(v360, v569);
																	v571 = any(&v570);
																	if v571 {
																		v585 = add64(splat64(v50 as u64), mul64(cat_w(v467, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
																		v586 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 47104)) as *const u32).add(8 * r))));
																		{ let i = words1(v467); stj_u32(v570, v586, |j| ((0u64.wrapping_add((v50 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																		break 'b139;
																	} else {
																		break 'b139;
																	}
																}
																'b167: {
																	if ((v468 <= 8u32)) {
																		'b161: {
																			v594 = clt_r(v466, splat(v468 as u32));
																			v595 = and_r(v360, v594);
																			v596 = bic_r(v360, v594);
																			v600 = ld_u32(base_on(&v595, 0u64.wrapping_add((v50 as u64))), ix_on(v595, v466), 4);
																			v602 = bsl_r(v596, splat(0u32 as u32), bsl_r(v595, v600, v415));
																			if v392 {
																				(v618, v619, v620, v621) = (v602, 1u32, v416, v417);
																				'l160: loop {
																					v622 = { let v = words1(v618); let l = words1(splat(v619 as u32)); let b = bits(&v360); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																					v623 = iota(cx.lid0 % 32);
																					v625 = cge_r(v623, splat(v619 as u32));
																					v626 = and_r(v360, v625);
																					v627 = bic_r(v360, v625);
																					v629 = bsl_r(v627, v618, bsl_r(v626, v622, v620));
																					v630 = bsl_r(v360, v629, v621);
																					v632 = cge_r(v466, splat(v619 as u32));
																					v633 = and_r(v360, v632);
																					v635 = bsl_r(v633, add_r(v618, v630), v618);
																					if v392 {
																						v657 = v619.wrapping_shl(1u32 as u32);
																						if v392 {
																							if ((v657 < 8u32)) {
																								(v618, v619, v620, v621) = (v635, v657, v629, v630);
																								continue 'l160;
																							} else {
																								(v637, v638, v639) = (v635, v629, v630);
																								break 'b161;
																							}
																						} else {
																							(v637, v638, v639) = (v635, v629, v630);
																							break 'b161;
																						}
																					} else {
																						(v637, v638, v639) = (v635, v629, v630);
																						break 'b161;
																					}
																				}
																			} else {
																				(v637, v638, v639) = (v602, v416, v417);
																				break 'b161;
																			}
																		}
																		v640 = bsl_r(v360, v637, v418);
																		v641 = fla(cx.fp as u64 + 46848, 8);
																		v642 = sub_r(v640, v602);
																		v644 = { let v = words1(v642); let l = words1(and_r(v467, splat(7u32 as u32))); let b = bits(&v360); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																		v645 = bsl_r(v360, v644, v419);
																		v646 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 47104)) as *const u32).add(8 * r))));
																		{ let i = words1(iota(0)); stj_u32(v360, sub_r(add_r(v645, v646), v464), |j| (((cx.fp as u64 + 46848)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																		v650 = fla(cx.fp as u64 + 46852, 8);
																		v651 = { let v = words1(v640); let l = words1(splat(7u32 as u32)); let b = bits(&v360); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																		v652 = bsl_r(v360, v651, v420);
																		{ let i = words1(iota(0)); stj_u32(v360, v652, |j| (((cx.fp as u64 + 46852)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																		(v607, v608, v609, v610, v611, v612) = (v602, v638, v639, v640, v645, v652);
																		break 'b167;
																	} else {
																		'b164: {
																			v604 = and_r(v360, v129);
																			v605 = any(&v604);
																			if v605 {
																				'b170: {
																					if v605 {
																						if ((0u32 < v468)) {
																							(v684, v685) = (0u32, 0u32);
																							'l173: loop {
																								v688 = v50.wrapping_add((((v684 as u64)).wrapping_mul(4u64)));
																								v689 = (((v688 as u64)) as *const u32).read_unaligned();
																								(((v688 as u64)) as *mut u32).write_unaligned(v685);
																								v691 = v685.wrapping_add(v689);
																								if v605 {
																									v704 = v684.wrapping_add(1u32);
																									if v605 {
																										if ((v704 < v468)) {
																											(v684, v685) = (v704, v691);
																											continue 'l173;
																										} else {
																											v693 = v691;
																											break 'b170;
																										}
																									} else {
																										v693 = v691;
																										break 'b170;
																									}
																								} else {
																									v693 = v691;
																									break 'b170;
																								}
																							}
																						} else {
																							v693 = 0u32;
																							break 'b170;
																						}
																					} else {
																						v693 = 0u32;
																						break 'b170;
																					}
																				}
																				(((v50.wrapping_add((((v468 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v693);
																				break 'b164;
																			} else {
																				break 'b164;
																			}
																		}
																		v668 = fla(cx.fp as u64 + 46848, 8);
																		v672 = ld_u32((0u64.wrapping_add((v50 as u64))) as *const u8, ix_on(v360, v467), 4);
																		v673 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 47104)) as *const u32).add(8 * r))));
																		{ let i = words1(iota(0)); stj_u32(v360, sub_r(add_r(v672, v673), v464), |j| (((cx.fp as u64 + 46848)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																		v677 = fla(cx.fp as u64 + 46852, 8);
																		v681 = (((v50.wrapping_add((((v468 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																		{ let i = words1(iota(0)); stj_u32(v360, splat(v681 as u32), |j| (((cx.fp as u64 + 46852)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																		(v607, v608, v609, v610, v611, v612) = (v415, v416, v417, v418, v419, v420);
																		break 'b167;
																	}
																}
																v614 = fla(cx.fp as u64 + 46848, 8);
																v615 = fla(cx.fp as u64 + 48128, 8);
																cpy(at((cx.fp as u64 + 48128), iota(0), 8), at((cx.fp as u64 + 46848), iota(0), 8), &v360, 8);
																(v522, v523, v524, v525, v526, v527, v528, v529, v530, v531, v532, v533, v534, v535) = (v407, v408, v409, v410, v411, v564, v565, v566, v607, v608, v609, v610, v611, v612);
																break 'b110;
															} else {
																(v522, v523, v524, v525, v526, v527, v528, v529, v530, v531, v532, v533, v534, v535) = (v407, v408, v409, v410, v411, v412, v413, v414, v415, v416, v417, v418, v419, v420);
																break 'b110;
															}
														}
													}
													'b133: {
														v536 = fla(cx.fp as u64 + 48128, 8);
														v537 = fla(cx.fp as u64 + 33280, 8);
														cpy(at((cx.fp as u64 + 33280), iota(0), 8), at((cx.fp as u64 + 48128), iota(0), 8), &v360, 8);
														cpy(at((cx.fp as u64 + 33024), iota(0), 8), at((cx.fp as u64 + 33280), iota(0), 8), &v360, 8);
														if v426 {
															v715 = bsl_r(v424, splat(420u32.wrapping_add(4u32.wrapping_mul(v186.wrapping_add(1u32))) as u32), v421);
															v719 = add_r(v715, mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v401), splat(v405 as u32))));
															v721 = add64(splat64(v175 as u64), cat_w(v719, R([vdupq_n_u32(0); 1])));
															v722 = fla(cx.fp as u64 + 30720, 36);
															v724 = ((v405 as u64)).wrapping_mul(4u64);
															v726 = ld_u32(((cx.fp as u64 + 30720).wrapping_add((v724 as u64))) as *const u8, iota(0), 36);
															v727 = ld_u32(((cx.fp as u64 + 33024)) as *const u8, iota(0), 8);
															{ let i = words1(v719); stj_u32(v424, add_r(v726, v727), |j| ((0u64.wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v732 = v715;
															break 'b133;
														} else {
															v732 = v421;
															break 'b133;
														}
													}
													v733 = fla(cx.fp as u64 + 30720, 36);
													v735 = ((v405 as u64)).wrapping_mul(4u64);
													v736 = add64(v733, splat64(v735 as u64));
													v737 = fla(cx.fp as u64 + 33028, 8);
													v738 = ld_u32(((cx.fp as u64 + 33028)) as *const u8, iota(0), 8);
													v739 = (((cx.fp as u64 + 33028).wrapping_add(first(&v360) as u64 * 8)) as *const u32).read_unaligned();
													v740 = ld_u32(((cx.fp as u64 + 30720).wrapping_add((v735 as u64))) as *const u8, iota(0), 36);
													{ let i = words1(iota(0)); stj_u32(v360, add_r(v740, splat(v739 as u32)), |j| (((cx.fp as u64 + 30720).wrapping_add((v735 as u64))).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
													if v392 {
														v744 = v405.wrapping_add(1u32);
														if v392 {
															if ((v744 < 9u32)) {
																(v404, v405, v406, v407, v408, v409, v410, v411, v412, v413, v414, v415, v416, v417, v418, v419, v420, v421) = (v463, v744, v464, v522, v523, v524, v525, v526, v527, v528, v529, v530, v531, v532, v533, v534, v535, v732);
																continue 'l76;
															} else {
																(v428, v429, v430, v431, v432, v433, v434, v435, v436, v437, v438, v439, v440, v441, v442, v443, v444) = (v463, v464, v522, v523, v524, v525, v526, v527, v528, v529, v530, v531, v532, v533, v534, v535, v732);
																break 'b77;
															}
														} else {
															(v428, v429, v430, v431, v432, v433, v434, v435, v436, v437, v438, v439, v440, v441, v442, v443, v444) = (v463, v464, v522, v523, v524, v525, v526, v527, v528, v529, v530, v531, v532, v533, v534, v535, v732);
															break 'b77;
														}
													} else {
														(v428, v429, v430, v431, v432, v433, v434, v435, v436, v437, v438, v439, v440, v441, v442, v443, v444) = (v463, v464, v522, v523, v524, v525, v526, v527, v528, v529, v530, v531, v532, v533, v534, v535, v732);
														break 'b77;
													}
												}
											} else {
												(v428, v429, v430, v431, v432, v433, v434, v435, v436, v437, v438, v439, v440, v441, v442, v443, v444) = (v375, v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390, v391);
												break 'b77;
											}
										}
										if v392 {
											v752 = v374.wrapping_add(v100);
											(v374, v375, v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390, v391) = (v752, v428, v429, v430, v431, v432, v433, v434, v435, v436, v437, v438, v439, v440, v441, v442, v443, v444);
											continue 'l55;
										} else {
											break 'b69;
										}
									} else {
										break 'b69;
									}
								} else {
									break 'b69;
								}
							}
							'b80: {
								v394 = and_r(v360, v129);
								v395 = any(&v394);
								if v395 {
									'b86: {
										if v395 {
											(v759, v760, v761, v762, v763, v764) = (v394, splat(0u32 as u32), splat(v52 as u32), splat(v52 as u32), splat(v52 as u32), splat(0u32 as u32));
											'l85: loop {
												'b95: {
													v765 = fla(cx.fp as u64 + 30720, 36);
													v768 = add64(v765, mul64(cat_w(v760, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v769 = lda_u32(v768, v759);
													v771 = (words1(ceq_r(v769, splat(0u32 as u32)))[first(&v759)] != 0);
													if v771 {
														v781 = bsl_r(v759, splat(0u32 as u32), v761);
														v795 = v781;
														break 'b95;
													} else {
														v783 = (words1(v760)[first(&v759)] as u32);
														v788 = (((base_on(&v759, (v115.wrapping_add((((4u32.wrapping_add(v783) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
														v789 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v759, v101, v788);
														v790 = lda_u32(v768, v759);
														v791 = (words1(v790)[first(&v759)] as u32);
														v792 = i11564c02fe6f01e1(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v759, splat64(v789 as u64), v791);
														v793 = bsl_r(v759, v792, v761);
														v795 = v793;
														break 'b95;
													}
												}
												v796 = (words1(v760)[first(&v759)] as u32);
												if any(&v759) { (((v51.wrapping_add((((v796 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned((words1(v795)[last(&v759)] as u32)); }
												v804 = v175.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v796)) as u64)));
												v806 = ceq_r(v795, splat(4294967295u32 as u32));
												v807 = and_r(v759, v806);
												v808 = bic_r(v759, v806);
												v809 = bsl_r(v807, splat(4294967295u32 as u32), v762);
												v810 = lda_u32(v768, v808);
												v812 = bsl_r(v808, add_r(v795, v810), v809);
												if any(&v759) { (((v804 as u64)) as *mut u32).write_unaligned((words1(v812)[last(&v759)] as u32)); }
												v814 = bsl_r(v807, splat(0u32 as u32), v763);
												v815 = lda_u32(v768, v808);
												v816 = bsl_r(v808, v815, v814);
												v818 = bsl_r(v759, add_r(v764, v816), v764);
												v819 = bic_r(v759, v303);
												v820 = any(&v819);
												if v820 {
													v823 = bsl_r(v819, add_r(v760, splat(1u32 as u32)), v760);
													if v820 {
														v826 = (words1(v823)[first(&v819)] as u32);
														if ((v826 < 9u32)) {
															(v759, v760, v761, v762, v763, v764) = (v819, v823, v795, v812, v816, v818);
															continue 'l85;
														} else {
															v773 = v818;
															break 'b86;
														}
													} else {
														v773 = v818;
														break 'b86;
													}
												} else {
													v773 = v818;
													break 'b86;
												}
											}
										} else {
											v773 = splat(0u32 as u32);
											break 'b86;
										}
									}
									v774 = bic_r(v394, v303);
									v775 = v175.wrapping_add(336u64);
									if any(&v774) { (((v775 as u64)) as *mut u64).write_unaligned((l64(cat_w(v773, R([vdupq_n_u32(0); 1])))[last(&v774)] as u64)); }
									break 'b80;
								} else {
									break 'b80;
								}
							}
							(v832, v833, v834, v835, v836) = (v360, v99, splat(v52 as u32), splat(v52 as u32), splat(v52 as u32));
							'l87: loop {
								v837 = any(&v832);
								if v837 {
									v840 = clt_r(v833, splat(v191 as u32));
									v841 = and_r(v832, v840);
									v842 = any(&v841);
									if v842 {
										'b114: {
											if v842 {
												(v847, v848, v849, v850, v851) = (v841, v834, splat(0u32 as u32), v835, v836);
												'l113: loop {
													'b134: {
														v854 = 420u32.wrapping_add(4u32.wrapping_mul(v186.wrapping_add(1u32)));
														v855 = bsl_r(v847, splat(v854 as u32), v848);
														v858 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v833), v849));
														v859 = add_r(v855, v858);
														v861 = add64(splat64(v175 as u64), cat_w(v859, R([vdupq_n_u32(0); 1])));
														v862 = (words1(v849)[first(&v847)] as u32);
														v865 = v51.wrapping_add((((v862 as u64)).wrapping_mul(4u64)));
														v866 = (((base_on(&v847, (v865 as u64)) as u64)) as *const u32).read_unaligned();
														if ((v866 == 4294967295u32)) {
															v877 = bsl_r(v847, splat(4294967295u32 as u32), v850);
															(v888, v889) = (v877, v851);
															break 'b134;
														} else {
															v879 = (((base_on(&v847, (v865 as u64)) as u64)) as *const u32).read_unaligned();
															v880 = bsl_r(v847, splat(v854 as u32), v851);
															v881 = add_r(v880, v858);
															v884 = ld_u32(base_on(&v847, 0u64.wrapping_add((v175 as u64))), ix_on(v847, v881), 1);
															v886 = bsl_r(v847, add_r(splat(v879 as u32), v884), v850);
															(v888, v889) = (v886, v880);
															break 'b134;
														}
													}
													{ let i = words1(v859); stj_u32(v847, v888, |j| ((0u64.wrapping_add((v175 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v891 = bic_r(v847, v303);
													v892 = any(&v891);
													if v892 {
														v895 = bsl_r(v891, add_r(v849, splat(1u32 as u32)), v849);
														if v892 {
															v898 = (words1(v895)[first(&v891)] as u32);
															if ((v898 < 9u32)) {
																(v847, v848, v849, v850, v851) = (v891, v855, v895, v888, v889);
																continue 'l113;
															} else {
																(v869, v870, v871) = (v855, v888, v889);
																break 'b114;
															}
														} else {
															(v869, v870, v871) = (v855, v888, v889);
															break 'b114;
														}
													} else {
														(v869, v870, v871) = (v855, v888, v889);
														break 'b114;
													}
												}
											} else {
												(v869, v870, v871) = (v834, v835, v836);
												break 'b114;
											}
										}
										v872 = bic_r(v841, v303);
										v873 = any(&v872);
										if v873 {
											v905 = bsl_r(v872, add_r(v833, splat(v100 as u32)), v833);
											(v832, v833, v834, v835, v836) = (v872, v905, v869, v870, v871);
											continue 'l87;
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
					} else {
						return;
					}
				}
			}
		}
	}
}


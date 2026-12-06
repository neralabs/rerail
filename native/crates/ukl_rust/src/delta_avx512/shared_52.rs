//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `blob_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie02d54fa598c83eb(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64, a3: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v139: R<2>;
	let mut v140: u64;
	let mut v141: u64;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: u64;
	let mut v145: u64;
	let mut v146: R<2>;
	let mut v10: R<1>;
	let mut v17: bool;
	let mut v18: i64;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v52: R<1>;
	let mut v53: u32;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v41: R<1>;
	let mut v56: bool;
	let mut v68: bool;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v109: R<1>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v79: R<1>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: u64;
	let mut v149: u64;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v96: u32;
	let mut v136: R<1>;
	v3 = k;
	v139 = fla((cx.fp as u64).wrapping_add(0), 4);
	v140 = (cx.fp as u64).wrapping_add(0);
	v141 = a2.wrapping_sub(v140);
	v142 = add64(v139, splat64(v141 as u64));
	v143 = fla((cx.fp as u64).wrapping_add(0), 4);
	v144 = (cx.fp as u64).wrapping_add(0);
	v145 = a3.wrapping_sub(v144);
	v146 = add64(v143, splat64(v145 as u64));
	v10 = R([vdupq_n_u32(0); 1]);
	v17 = false;
	v18 = 0i64;
	v19 = fla((cx.fp as u64).wrapping_add(6400), 352);
	v21 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(0).wrapping_add((v141 as u64)).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(0).wrapping_add((v141 as u64)).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
	v22 = fla((cx.fp as u64).wrapping_add(17664), 352);
	i6abeefd7e028391f(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v3, a0, a1, 0u32, v21);
	v24 = fla((cx.fp as u64).wrapping_add(59392), 352);
	cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(59392), &v3, 352);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(17664), &v3, 352);
	v27 = i9057ea68c30f51f7(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v3, v19);
	(v29, v30, v31, v32, v33, v34, v35, v36) = (v3, v27, splat64(v18 as u64), v10, splat64(v18 as u64), splat64(v18 as u64), splat64(v18 as u64), splat(if v17 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v37 = any(&v29);
			if v37 {
				v45 = cne_r(v30, splat(4294967295u32 as u32));
				v46 = and_r(v29, v45);
				v47 = any(&v46);
				if v47 {
					(v52, v53, v54, v55) = (v46, 1u32, splat(if true { u32::MAX } else { 0 }), v31);
					'l7: loop {
						'b12: {
							v56 = any(&v52);
							if v56 {
								'b13: {
									v68 = (v53 < 4u32);
									if v68 {
										v71 = bsl_r(v52, v54, splat(if v68 { u32::MAX } else { 0 }));
										v74 = v71;
										break 'b13;
									} else {
										v74 = splat(if v68 { u32::MAX } else { 0 });
										break 'b13;
									}
								}
								v75 = v74;
								v76 = and_r(v52, v75);
								v77 = any(&v76);
								if v77 {
									v79 = i6304c2a154c82e7d(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v76, splat64(a0 as u64), splat(a1 as u32), v30);
									v80 = fla((cx.fp as u64).wrapping_add(36608), 80);
									i14696d64ed205058(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v76, a0, v79);
									v82 = fla((cx.fp as u64).wrapping_add(48640), 80);
									cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v76, 80);
									v84 = ibc8fc7de127e8620(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v76, v80, v30, splat(v53 as u32));
									v85 = bsl_w(v76, v84, v55);
									v87 = ((v53 as u64)).wrapping_mul(8u64);
									v149 = v87.wrapping_shl(5u64 as u32);
									v89 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(0).wrapping_add((v141 as u64)).wrapping_add((v149 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(0).wrapping_add((v141 as u64)).wrapping_add((v149 as u64))).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
									v91 = bsl_r(v76, eq64(v85, v89), v54);
									v92 = bic_r(v76, v32);
									v93 = any(&v92);
									if v93 {
										v96 = v53.wrapping_add(1u32);
										(v52, v53, v54, v55) = (v92, v96, v91, v85);
										continue 'l7;
									} else {
										(v58, v59) = (v91, v85);
										break 'b12;
									}
								} else {
									(v58, v59) = (v54, v55);
									break 'b12;
								}
							} else {
								(v58, v59) = (v54, v55);
								break 'b12;
							}
						}
						'b18: {
							v60 = bic_r(v46, v32);
							v62 = ceq_r(v58, R([vdupq_n_u32(0); 1]));
							v63 = and_r(v60, v62);
							v64 = bic_r(v60, v63);
							v65 = bic_r(v64, v32);
							v66 = any(&v65);
							if v66 {
								v99 = i6304c2a154c82e7d(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, splat64(a0 as u64), splat(a1 as u32), v30);
								v100 = fla((cx.fp as u64).wrapping_add(36608), 80);
								i14696d64ed205058(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, a0, v99);
								v102 = fla((cx.fp as u64).wrapping_add(48640), 80);
								cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v65, 80);
								v104 = ibc8fc7de127e8620(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, v100, v30, splat(4u32 as u32));
								v105 = bsl_w(v65, v104, v33);
								{ let v = (lo::<1, 2>(v105)); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((cx.fp as u64).wrapping_add(0).wrapping_add((v145 as u64))).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v65, v, o); for r in 0..1 { vst1q_u32((((cx.fp as u64).wrapping_add(0).wrapping_add((v145 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
								v108 = add64(v146, splat64(128u64 as u64));
								v109 = i6304c2a154c82e7d(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, splat64(a0 as u64), splat(a1 as u32), v30);
								i14696d64ed205058(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, a0, v109);
								cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v65, 80);
								v112 = ibc8fc7de127e8620(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, v100, v30, splat(5u32 as u32));
								v113 = bsl_w(v65, v112, v34);
								{ let v = (lo::<1, 2>(v113)); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((cx.fp as u64).wrapping_add(0).wrapping_add((v145 as u64)).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v65, v, o); for r in 0..1 { vst1q_u32((((cx.fp as u64).wrapping_add(0).wrapping_add((v145 as u64)).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
								v116 = add64(v146, splat64(256u64 as u64));
								v117 = i6304c2a154c82e7d(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, splat64(a0 as u64), splat(a1 as u32), v30);
								i14696d64ed205058(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, a0, v117);
								cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v65, 80);
								v120 = ibc8fc7de127e8620(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v65, v100, v30, splat(6u32 as u32));
								v121 = bsl_w(v65, v120, v35);
								{ let v = (lo::<1, 2>(v121)); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((cx.fp as u64).wrapping_add(0).wrapping_add((v145 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v65, v, o); for r in 0..1 { vst1q_u32((((cx.fp as u64).wrapping_add(0).wrapping_add((v145 as u64)).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
								v124 = bsl_r(v65, splat(if true { u32::MAX } else { 0 }), v36);
								v125 = orr_r(v32, v65);
								(v128, v129, v130, v131, v132) = (v125, v105, v113, v121, v124);
								break 'b18;
							} else {
								(v128, v129, v130, v131, v132) = (v32, v33, v34, v35, v36);
								break 'b18;
							}
						}
						v133 = bic_r(v46, v128);
						v134 = any(&v133);
						if v134 {
							v136 = i9057ea68c30f51f7(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v133, v19);
							(v29, v30, v31, v32, v33, v34, v35, v36) = (v133, v136, v59, v128, v129, v130, v131, v132);
							continue 'l1;
						} else {
							(v39, v40) = (v128, v132);
							break 'b6;
						}
					}
				} else {
					(v39, v40) = (v32, v36);
					break 'b6;
				}
			} else {
				(v39, v40) = (v32, v36);
				break 'b6;
			}
		}
		v41 = bic_r(v3, v39);
		return bsl_r(v41, splat(if false { u32::MAX } else { 0 }), v40);
	}
}

/// `clif_f16_end_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie03745186cfca086(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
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
		v5 = (l64(a0)[first(&v0) & 15] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = (l64(a1)[first(&v0) & 15] as u64);
		v11 = eq64(a1, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = orr_r(v8, v12);
		v14 = (l64(a2)[first(&v0) & 15] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v21 = i4cff745226559323(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v22 = i7512504be972dce5(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3, v21);
			v26 = v22;
			break 'b3;
		} else {
			v24 = i0b1b202335059ad7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v5, v9, v14, a3);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `house_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie086fa9e523f73ae(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v36: R<1>;
	let mut v82: u32;
	let mut v84: u32;
	let mut v85: u32;
	let mut v86: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v93: u64;
	let mut v94: u32;
	let mut v98: u32;
	let mut v102: u64;
	let mut v105: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v115: u32;
	let mut v116: bool;
	let mut v123: bool;
	let mut v120: u32;
	let mut v121: bool;
	let mut v128: R<1>;
	let mut v133: u32;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v141: u32;
	let mut v142: u64;
	let mut v146: u32;
	let mut v152: u64;
	let mut v153: u32;
	let mut v154: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v173: u32;
	let mut v174: u64;
	let mut v177: u32;
	let mut v178: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v185: u32;
	let mut v186: u64;
	let mut v189: u32;
	let mut v190: u64;
	let mut v193: u32;
	let mut v194: u64;
	let mut v197: u32;
	let mut v198: u64;
	let mut v201: u32;
	let mut v202: u64;
	let mut v205: u32;
	let mut v206: u64;
	let mut v209: u32;
	let mut v210: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v217: u32;
	let mut v218: u64;
	let mut v221: u32;
	let mut v222: u64;
	let mut v225: u32;
	let mut v226: u64;
	let mut v229: u32;
	let mut v230: u64;
	let mut v233: u32;
	let mut v234: u64;
	let mut v237: u32;
	let mut v238: u64;
	let mut v241: u32;
	let mut v242: u64;
	let mut v245: u32;
	let mut v246: u64;
	let mut v249: u32;
	let mut v250: u64;
	let mut v253: u32;
	let mut v254: u64;
	let mut v257: u32;
	let mut v258: u64;
	let mut v261: u32;
	let mut v262: u64;
	let mut v265: u32;
	let mut v266: u64;
	let mut v269: u32;
	let mut v270: u64;
	let mut v273: u32;
	let mut v274: u64;
	let mut v277: u32;
	let mut v278: u64;
	let mut v281: u32;
	let mut v282: u64;
	let mut v283: u32;
	let mut v284: u64;
	let mut v286: u64;
	v36 = k;
	v82 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v84 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3 as u64)) as *const u32).read_unaligned();
	v86 = (cx.fp as u64).wrapping_add(7936);
	v87 = (cx.fp as u64).wrapping_add(13568);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v89 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v89 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	core::ptr::copy((v87 as u64) as *const u8, (v86 as u64) as *mut u8, 176);
	v93 = (((v87.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v94 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, a27);
	if ((v94 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v98 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, v94);
			v102 = a1.wrapping_add((((v94.wrapping_mul(v82) as u64)).wrapping_mul(4u64)));
			v105 = a2.wrapping_add(((v94.wrapping_mul(v84) as u64)));
			v111 = ((v94.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v112 = a4.wrapping_add(v111);
			v113 = a5.wrapping_add(v111);
			v115 = (((v113.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v116 = (v115 != 0u32);
			if v116 {
				v123 = v116;
				break 'b5;
			} else {
				v120 = (((v113.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v121 = (v120 != 0u32);
				v123 = v121;
				break 'b5;
			}
		}
		if v123 {
			return ;
		} else {
			v128 = add_r(splat(a27.wrapping_sub(v98).wrapping_mul(16u32) as u32), a28);
			v133 = (((v112.wrapping_add((((0u32.wrapping_add(v85) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v135 = cge_r(v128, splat(v133 as u32));
			v136 = and_r(v36, v135);
			v137 = bic_r(v36, v136);
			v138 = any(&v137);
			if v138 {
				v141 = (((v102.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v142 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v141);
				ib1f9efbc795e6d07(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v142, v105.wrapping_add(16u64), 16u32);
				v146 = (((v105.wrapping_add(144u64) as u64)) as *const u32).read_unaligned();
				if ((((v146.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v152 = v102.wrapping_add(8u64);
					v153 = (((v152 as u64)) as *const u32).read_unaligned();
					v154 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v153);
					(((v154.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(7u32);
					v157 = (((v152 as u64)) as *const u32).read_unaligned();
					v158 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v157);
					(((v158.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
					v161 = (((v152 as u64)) as *const u32).read_unaligned();
					v162 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v161);
					(((v162.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v165 = (((v152 as u64)) as *const u32).read_unaligned();
					v166 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v165);
					(((v166.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v169 = (((v152 as u64)) as *const u32).read_unaligned();
					v170 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v169);
					(((v170.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v173 = (((v152 as u64)) as *const u32).read_unaligned();
					v174 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v173);
					(((v174.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v177 = (((v152 as u64)) as *const u32).read_unaligned();
					v178 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v177);
					(((v178.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v181 = (((v152 as u64)) as *const u32).read_unaligned();
					v182 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v181);
					(((v182.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v185 = (((v152 as u64)) as *const u32).read_unaligned();
					v186 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v185);
					(((v186.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(16843009u32);
					v189 = (((v152 as u64)) as *const u32).read_unaligned();
					v190 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v189);
					(((v190.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(65792u32);
					v193 = (((v152 as u64)) as *const u32).read_unaligned();
					v194 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v193);
					(((v194.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v197 = (((v152 as u64)) as *const u32).read_unaligned();
					v198 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v197);
					(((v198.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v201 = (((v152 as u64)) as *const u32).read_unaligned();
					v202 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v201);
					(((v202.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
					v205 = (((v152 as u64)) as *const u32).read_unaligned();
					v206 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v205);
					(((v206.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(394500u32);
					v209 = (((v152 as u64)) as *const u32).read_unaligned();
					v210 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v209);
					(((v210.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v213 = (((v152 as u64)) as *const u32).read_unaligned();
					v214 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v213);
					(((v214.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v217 = (((v152 as u64)) as *const u32).read_unaligned();
					v218 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v217);
					(((v218.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v221 = (((v152 as u64)) as *const u32).read_unaligned();
					v222 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v221);
					(((v222.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v225 = (((v152 as u64)) as *const u32).read_unaligned();
					v226 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v225);
					(((v226.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v229 = (((v152 as u64)) as *const u32).read_unaligned();
					v230 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v229);
					(((v230.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v233 = (((v152 as u64)) as *const u32).read_unaligned();
					v234 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v233);
					(((v234.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v237 = (((v152 as u64)) as *const u32).read_unaligned();
					v238 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v237);
					(((v238.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v241 = (((v152 as u64)) as *const u32).read_unaligned();
					v242 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v241);
					(((v242.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v245 = (((v152 as u64)) as *const u32).read_unaligned();
					v246 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v245);
					(((v246.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v249 = (((v152 as u64)) as *const u32).read_unaligned();
					v250 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v249);
					(((v250.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v253 = (((v152 as u64)) as *const u32).read_unaligned();
					v254 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v253);
					(((v254.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v257 = (((v152 as u64)) as *const u32).read_unaligned();
					v258 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v257);
					(((v258.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v261 = (((v152 as u64)) as *const u32).read_unaligned();
					v262 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v261);
					(((v262.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v265 = (((v152 as u64)) as *const u32).read_unaligned();
					v266 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v265);
					(((v266.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v269 = (((v152 as u64)) as *const u32).read_unaligned();
					v270 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v269);
					(((v270.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v273 = (((v152 as u64)) as *const u32).read_unaligned();
					v274 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v273);
					(((v274.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v277 = (((v152 as u64)) as *const u32).read_unaligned();
					v278 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v277);
					(((v278.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v281 = (((v152 as u64)) as *const u32).read_unaligned();
					v282 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v86, v281);
					v283 = (((v152 as u64)) as *const u32).read_unaligned();
					v284 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v93, v283);
					v286 = (((v284.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i206318fa4cb4aa65(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, v282, v286);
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

/// `ic_run_start`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie0947cd5ea5ab752(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v7: R<1>;
	let mut v10: u32;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: u64;
	let mut v56: R<2>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v64: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v78: R<1>;
	'b5: {
		v7 = k;
		v10 = 0u32;
		v15 = (l64(a0)[first(&v7) & 15] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v7, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v22 = lda_u32(add64(a0, splat64(12u64 as u64)), v7);
				v24 = lda_u32(add64(a0, splat64(16u64 as u64)), v7);
				v26 = cge_r(a1, v24);
				v27 = and_r(v7, v26);
				v28 = bic_r(v7, v26);
				v29 = any(&v27);
				if v29 {
					v36 = lda_u32(add64(a0, splat64(8u64 as u64)), v27);
					v39 = v36;
					break 'b6;
				} else {
					v39 = splat(v10 as u32);
					break 'b6;
				}
			}
			v40 = any(&v28);
			if v40 {
				v42 = i263417760bf7556b(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v28, a0);
				v43 = cat_w(a1, R([vdupq_n_u32(0); 1]));
				v44 = cat_w(v22, R([vdupq_n_u32(0); 1]));
				v45 = mul64(v43, v44);
				v47 = ceq_r(v22, splat(0u32 as u32));
				v48 = bic_r(v28, v47);
				v50 = cge_r(v22, splat(64u32 as u32));
				v51 = bic_r(v48, v50);
				v52 = (!0u64);
				v56 = bsl_w(v48, bsl_w(v51, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v44), splat(63))), splat64(1u64 as u64)), splat64(v52 as u64)), splat64(0u64 as u64));
				v58 = lo::<1, 2>(shr64(v45, (6u64 as u32) % 64));
				v60 = lo::<1, 2>(and_r(v45, splat64(63u64 as u64)));
				v61 = mul_r(splat(8u32 as u32), v58);
				v64 = lda_u64_o(add64(v42, cat_w(v61, R([vdupq_n_u32(0); 1]))), v28);
				v68 = lda_u64_o(add64(v42, cat_w(add_r(v61, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v28);
				v70 = shrv64(v64, and_r(lo::<1, 2>(cat_w(v60, R([vdupq_n_u32(0); 1]))), splat(63)));
				v71 = shl64(v68, (1u64 as u32) % 64);
				v78 = bsl_r(v28, (lo::<1, 2>(and_r(orr_r(v70, shlv64(v71, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v60), R([vdupq_n_u32(0); 1]))), splat(63)))), v56))), v39);
				v33 = v78;
				break 'b5;
			} else {
				v33 = v39;
				break 'b5;
			}
		} else {
			v31 = iec9a7a8136b4c1b1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, v15, a1);
			v33 = v31;
			break 'b5;
		}
	}
	return v33;
}

/// `px_insert`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie0fc471bc49bfbd1(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u64, a4: R<1>) {
	let mut v0: R<1>;
	let mut v7: u32;
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: u32;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: u32;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: u32;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v91: R<1>;
	let mut v93: R<2>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v100: u32;
	let mut v101: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v123: u32;
	v0 = k;
	v7 = 0u32;
	v16 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), a1));
	v19 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v16), 1);
	(v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33) = (v0, 0u32, splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32));
	'l1: loop {
		v34 = any(&v21);
		if v34 {
			v37 = clt_r(splat(v22 as u32), v19);
			v38 = and_r(v21, v37);
			v39 = any(&v38);
			if v39 {
				'b8: {
					v42 = bsl_r(v38, v16, v23);
					v43 = add_r(v42, splat(4u32 as u32));
					v44 = 5u32.wrapping_mul(v22);
					v46 = 4u32.wrapping_mul(v44.wrapping_add(0u32));
					v47 = add_r(v43, splat(v46 as u32));
					v50 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v38, v47), 1);
					v51 = bsl_r(v38, v50, v24);
					v53 = cne_r(v51, a2);
					v54 = and_r(v38, v53);
					v55 = bic_r(v38, v54);
					v56 = any(&v55);
					if v56 {
						v59 = bsl_r(v55, v16, v25);
						v60 = add_r(v59, splat(4u32 as u32));
						v62 = 4u32.wrapping_mul(v44.wrapping_add(1u32));
						v63 = add_r(v60, splat(v62 as u32));
						v66 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v55, v63), 1);
						v67 = bsl_r(v55, v66, v26);
						v68 = bsl_r(v55, v16, v27);
						v69 = add_r(v68, splat(4u32 as u32));
						v71 = 4u32.wrapping_mul(v44.wrapping_add(2u32));
						v72 = add_r(v69, splat(v71 as u32));
						v75 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v55, v72), 1);
						v76 = bsl_r(v55, v75, v28);
						v77 = bsl_r(v55, v16, v29);
						v78 = add_r(v77, splat(4u32 as u32));
						v80 = 4u32.wrapping_mul(v44.wrapping_add(3u32));
						v81 = add_r(v78, splat(v80 as u32));
						v84 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v55, v81), 1);
						v85 = bsl_r(v55, v84, v30);
						v86 = i7fb9fac761d291f8(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v55, a3, a4, a2, v67);
						v91 = add_r(v85, mul_r(splat(4u32 as u32), and_r(and_r(v86, sub_r(v76, splat(1u32 as u32))), splat(536870911u32 as u32))));
						v93 = add64(splat64(a0 as u64), cat_w(v91, R([vdupq_n_u32(0); 1])));
						v95 = { let a = at(0u64.wrapping_add((a0 as u64)), v91, 1); let xs = words1(add_r(a4, splat(1u32 as u32))); let ys = [0; 16]; let b = bits(&v55); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
						v96 = bsl_r(v55, v95, v31);
						v97 = bsl_r(v55, v16, v32);
						v98 = add_r(v97, splat(4u32 as u32));
						v100 = 4u32.wrapping_mul(v44.wrapping_add(4u32));
						v101 = add_r(v98, splat(v100 as u32));
						v104 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v55, v101), 1);
						v105 = bsl_r(v55, v104, v33);
						v107 = add_r(v105, mul_r(splat(4u32 as u32), a4));
						{ let i = words1(v107); stj_u32(v55, v96, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						(v113, v114, v115, v116, v117, v118, v119, v120, v121) = (v59, v67, v68, v76, v77, v85, v96, v97, v105);
						break 'b8;
					} else {
						(v113, v114, v115, v116, v117, v118, v119, v120, v121) = (v25, v26, v27, v28, v29, v30, v31, v32, v33);
						break 'b8;
					}
				}
				if v39 {
					v123 = v22.wrapping_add(1u32);
					(v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33) = (v38, v123, v42, v51, v113, v114, v115, v116, v117, v118, v119, v120, v121);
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

/// `clif_f17_first_child`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie118010deb7aa8c1(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v32: R<1>;
	let mut v30: R<1>;
	'b3: {
		v0 = k;
		v7 = (l64(a0)[first(&v0) & 15] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = (l64(a1)[first(&v0) & 15] as u64);
		v13 = eq64(a1, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = orr_r(v10, v14);
		v16 = (l64(a2)[first(&v0) & 15] as u64);
		v18 = eq64(a2, splat64(v16 as u64));
		v19 = bic_r(v0, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			v23 = ibac3662ef8a1564e(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v25 = cgt_r(v23, splat(1u32 as u32));
			v26 = bic_r(v0, v25);
			v28 = bsl_r(v26, splat(4294967295u32 as u32), add_r(a3, splat(1u32 as u32)));
			v32 = v28;
			break 'b3;
		} else {
			v30 = i5bf49ffb98a1192c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, v11, v16, a3);
			v32 = v30;
			break 'b3;
		}
	}
	return v32;
}

/// `wv_compare`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie13c8f74e202566a(cx: Cx, k: R<1>, a0: R<1>, a1: R<2>, a2: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	'b5: {
		v0 = k;
		v10 = ceq_r(a0, splat(0u32 as u32));
		v11 = and_r(v0, v10);
		v12 = eq64(a1, a2);
		v13 = bic_r(v0, v11);
		v14 = any(&v13);
		if v14 {
			v17 = ceq_r(a0, splat(1u32 as u32));
			v18 = and_r(v13, v17);
			v20 = bsl_r(v18, ne64(a1, a2), v12);
			v21 = orr_r(v11, v18);
			v22 = bic_r(v13, v21);
			v23 = any(&v22);
			if v23 {
				v29 = ceq_r(a0, splat(2u32 as u32));
				v30 = and_r(v22, v29);
				v32 = bsl_r(v30, lt64s(a1, a2), v20);
				v33 = orr_r(v21, v30);
				v34 = bic_r(v22, v33);
				v36 = ceq_r(a0, splat(3u32 as u32));
				v37 = and_r(v34, v36);
				v39 = bsl_r(v37, ge64s(a2, a1), v32);
				v40 = orr_r(v33, v37);
				v41 = bic_r(v34, v40);
				v43 = ceq_r(a0, splat(4u32 as u32));
				v44 = and_r(v41, v43);
				v46 = bsl_r(v44, lt64s(a2, a1), v39);
				v47 = orr_r(v40, v44);
				v48 = bic_r(v41, v47);
				v50 = bsl_r(v48, ge64s(a1, a2), v46);
				v26 = v50;
				break 'b5;
			} else {
				v26 = v20;
				break 'b5;
			}
		} else {
			v26 = v12;
			break 'b5;
		}
	}
	return v26;
}

/// `k0_item`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie14c34d1554b5062(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u64, a5: u64) -> u32 {
	let mut v8: R<1>;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v35: u64;
	let mut v36: u32;
	let mut v39: u32;
	let mut v43: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v58: u64;
	let mut v61: u64;
	let mut v62: u32;
	let mut v69: u64;
	let mut v72: u64;
	let mut v74: u32;
	let mut v77: u64;
	let mut v79: u32;
	let mut v82: u64;
	let mut v84: u32;
	let mut v87: u32;
	let mut v89: u32;
	let mut v95: u32;
	v8 = k;
	v26 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v27 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v8, a0, v26);
	v28 = (((a2 as u64)) as *const u64).read_unaligned();
	v30 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, ((v28 as u32)));
	v32 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
	v33 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v8, a0, v32);
	v35 = (((v30.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
	v36 = (v35 as u32);
	v39 = 400u32.wrapping_add(4u32.wrapping_mul(v36.wrapping_add(1u32)));
	v43 = v27.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v36)) as u64)));
	v44 = (((v43 as u64)) as *const u32).read_unaligned();
	v46 = v39.wrapping_add(32u32.wrapping_mul(v44));
	v47 = 2u32.wrapping_mul(a3);
	v53 = (((v27.wrapping_add(((v46.wrapping_add(4u32.wrapping_mul(v47.wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
	(((a5 as u64)) as *mut u32).write_unaligned(v53);
	v55 = (((a5 as u64)) as *const u32).read_unaligned();
	v56 = (cx.fp as u64).wrapping_add(7936);
	i4a2f00a8af0b87f3(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v8, a0, v30, v33, v55);
	v58 = (cx.fp as u64).wrapping_add(25600);
	core::ptr::copy((v58 as u64) as *const u8, (v56 as u64) as *mut u8, 168);
	core::ptr::copy((v56 as u64) as *const u8, (a4 as u64) as *mut u8, 168);
	v61 = a4.wrapping_add(168u64);
	v62 = (((a5 as u64)) as *const u32).read_unaligned();
	v69 = (((v30.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(v62).wrapping_add(0u32))) as u64))) as u64)) as *const u64).read_unaligned();
	(((v61 as u64)) as *mut i64).write_unaligned(((v69 as i64)));
	v72 = a4.wrapping_add(176u64);
	v74 = (((v27.wrapping_add(384u64) as u64)) as *const u32).read_unaligned();
	(((v72 as u64)) as *mut i64).write_unaligned(((v74 as i64)));
	v77 = a4.wrapping_add(184u64);
	v79 = (((v27.wrapping_add(388u64) as u64)) as *const u32).read_unaligned();
	(((v77 as u64)) as *mut i64).write_unaligned(((v79 as i64)));
	v82 = a4.wrapping_add(192u64);
	v84 = (((v27.wrapping_add(392u64) as u64)) as *const u32).read_unaligned();
	(((v82 as u64)) as *mut i64).write_unaligned(((v84 as i64)));
	v87 = (((v43 as u64)) as *const u32).read_unaligned();
	v89 = v39.wrapping_add(32u32.wrapping_mul(v87));
	v95 = (((v27.wrapping_add(((v89.wrapping_add(4u32.wrapping_mul(v47.wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
	return v95;
}

/// `clif_f16_number`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie153a5aabfb951e0(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v56: R<1>;
	let mut v60: R<1>;
	'b5: {
		v2 = k;
		v13 = (l64(a0)[first(&v2) & 15] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = (l64(a1)[first(&v2) & 15] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v2) & 15] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v2, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v30 = i7b1f46356920e21b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a0, a1, a2, 0u32, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
			v32 = id18fd395c03c9320(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v2, a0, v30, and_r(a3, splat(1023u32 as u32)), 1u32);
			v33 = lo::<1, 2>(v32);
			v38 = lda_u32(add64(a1, splat64((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
			v40 = clt_r(v33, v38);
			v41 = and_r(v2, v40);
			v42 = bic_r(v2, v41);
			v43 = any(&v42);
			if v43 {
				v49 = i1da083064db722b5(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v42, a0, a1, a2, 0u32, a3);
				v50 = lo::<1, 2>(v49);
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
			v45 = i4e1043c164f4de8f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v13, v17, v22, a3);
			v47 = v45;
			break 'b5;
		}
	}
	return v47;
}

/// `sk_register`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie1db1a0ea7bae38d(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u8 {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v10: u8;
	let mut v12: u32;
	let mut v13: u8;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v22: u32;
	let mut v27: u8;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: u8;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: u32;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v10 = 0u8;
	(v12, v13, v14) = (32u32, v10, v5);
	'l1: loop {
		'b4: {
			v15 = a0.wrapping_add(51536u64);
			v22 = (((v15.wrapping_add((((a1.wrapping_mul(32u32).wrapping_add(v12).wrapping_sub(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v22 > 0u32)) {
				v27 = (v12 as u8);
				v28 = orr_r(v14, v1);
				(v31, v32) = (v28, v27);
				break 'b4;
			} else {
				(v31, v32) = (v14, v13);
				break 'b4;
			}
		}
		'b9: {
			v33 = bic_r(v1, v31);
			v34 = any(&v33);
			if v34 {
				v36 = v12.wrapping_sub(1u32);
				if v34 {
					if ((v36 > 0u32)) {
						(v12, v13, v14) = (v36, v32, v31);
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
		return (if any(&v33) { 0u8 } else { v32 });
	}
}

/// `order_passes_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie22936a25dbab53c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v11: u64;
	let mut v14: u32;
	let mut v16: u32;
	let mut v18: bool;
	let mut v20: u32;
	let mut v21: u64;
	let mut v29: u32;
	let mut v26: u32;
	'b3: {
		v0 = k;
		v9 = (cx.fp as u64).wrapping_add(12032);
		iea38c2eeb85bb777(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, a1, a2);
		v11 = (cx.fp as u64).wrapping_add(31744);
		core::ptr::copy((v11 as u64) as *const u8, (v9 as u64) as *mut u8, 144);
		v14 = (((v9.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
		v16 = (((v9.wrapping_add(128u64) as u64)) as *const u32).read_unaligned();
		v18 = ((((v9.wrapping_add(136u64) as u64)) as *const u8).read_unaligned() != 0);
		v20 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v21 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v0, a0, v20);
		if v18 {
			v29 = 0u32;
			break 'b3;
		} else {
			v26 = (((v21.wrapping_add(((v16 as u64))) as u64)) as *const u32).read_unaligned();
			if ((v26 < v14)) {
				v29 = v14;
				break 'b3;
			} else {
				v29 = 0u32;
				break 'b3;
			}
		}
	}
	return v29;
}

/// `anti_rows_header_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie25d5ad92910e43c(cx: Cx) {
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
	i3ab216144d2cb14a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `phase_encsum`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2ae2e0f4d7e8dec(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v0: R<1>;
	let mut v9: u32;
	let mut v11: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v28: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u32;
	v0 = k;
	v9 = (((a0.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
	v11 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
	v12 = { let w0 = words1(a1); let w1 = words1(splat(6u32 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)) % ((w1[j] as u32))) as u32))) };
	v13 = { let w0 = words1(a1); let w1 = words1(splat(6u32 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)) / ((w1[j] as u32))) as u32))) };
	v14 = bsl_r(v0, { let w0 = words1(v13); let w1 = words1(splat(v9 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v15 = bsl_r(v0, { let w0 = words1(v13); let w1 = words1(splat(v9 as u32)); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
	v16 = a0.wrapping_add(240u64);
	v17 = i25764e7b79f51b00(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v0, v16, v11, v15);
	v19 = cge_r(v12, v17);
	v20 = and_r(v0, v19);
	v21 = bic_r(v0, v20);
	v22 = any(&v21);
	if v22 {
		v24 = fla((cx.fp as u64).wrapping_add(12288), 32);
		i136fdd15ba8c9461(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v21, v16, v15, v12, v14);
		v26 = fla((cx.fp as u64).wrapping_add(18944), 32);
		cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(18944), &v21, 32);
		v28 = (cx.fp as u64).wrapping_add(13824);
		core::ptr::copy((v16 as u64) as *const u8, (v28 as u64) as *mut u8, 104);
		v30 = (cx.fp as u64).wrapping_add(13864);
		v31 = (((v30 as u64)) as *const u32).read_unaligned();
		v32 = (cx.fp as u64).wrapping_add(13920);
		v33 = (((v32 as u64)) as *const u32).read_unaligned();
		i034a90faa6ef28c3(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v21, splat64(a0 as u64), v24, add_r(splat(v31 as u32), mul_r(add_r(mul_r(add_r(mul_r(v15, splat(v33 as u32)), v14), splat(6u32 as u32)), v12), splat(128u32 as u32))));
		return ;
	} else {
		return ;
	}
}

/// `k0_term`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2f738352d712484(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u64) -> R<1> {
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
	let mut v148: u64;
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
		v26 = i4894459dfcf0d520(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, a2);
		v27 = and_r(v26, splat(65535u32 as u32));
		v29 = ceq_r(v27, splat(42u32 as u32));
		v30 = and_r(v2, v29);
		v31 = bic_r(v2, v29);
		v32 = any(&v30);
		if v32 {
			v35 = (((a0.wrapping_add(168u64) as u64)) as *const i64).read_unaligned();
			v36 = cat_w(a2, R([vdupq_n_u32(0); 1]));
			v37 = i34c88487155b6ae1(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v30, a0, a2);
			i3ae5d4f5fcbadb73(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v30, a1, 3u32, splat64(v35 as u64), v36, v37, (0i64 as i64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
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
						i3ae5d4f5fcbadb73(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v79, a1, 4u32, splat64(v83 as u64), v84, cat_w(v87, R([vdupq_n_u32(0); 1])), (0i64 as i64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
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
							v99 = fla((cx.fp as u64).wrapping_add(1280), 4);
							v148 = (cx.fp as u64).wrapping_add(1280);
							v100 = i6f41be4ccbb2ded6(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v94, splat64(a0 as u64), a2, v148);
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
							v124 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(1280)).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(1280)).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
							i3ae5d4f5fcbadb73(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v118, a1, 5u32, splat64(v122 as u64), v123, v124, (0i64 as i64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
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
							i3ae5d4f5fcbadb73(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v130, a1, 6u32, splat64(v136 as u64), cat_w(a2, R([vdupq_n_u32(0); 1])), splat64((0i64 as i64) as u64), (0i64 as i64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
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

/// `wv_holds`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie31bba29d5059d1c(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: u64, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	'b5: {
		v2 = k;
		v17 = i85f7855b5ee04b20(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, a1, a2, a3, a4, add_r(a5, splat(32u32 as u32)));
		v19 = i85f7855b5ee04b20(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, a1, a2, a3, a4, add_r(a5, splat(48u32 as u32)));
		v20 = add_r(a5, splat(12u32 as u32));
		v23 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v20), 1);
		v24 = and_r(v23, splat(255u32 as u32));
		v26 = ceq_r(v24, splat(0u32 as u32));
		v27 = and_r(v2, v26);
		v28 = eq64(v17, v19);
		v29 = bic_r(v2, v27);
		v30 = any(&v29);
		if v30 {
			v33 = ceq_r(v24, splat(1u32 as u32));
			v34 = and_r(v29, v33);
			v36 = bsl_r(v34, ne64(v17, v19), v28);
			v37 = orr_r(v27, v34);
			v38 = bic_r(v29, v37);
			v39 = any(&v38);
			if v39 {
				v45 = ceq_r(v24, splat(2u32 as u32));
				v46 = and_r(v38, v45);
				v48 = bsl_r(v46, lt64s(v17, v19), v36);
				v49 = orr_r(v37, v46);
				v50 = bic_r(v38, v49);
				v52 = ceq_r(v24, splat(3u32 as u32));
				v53 = and_r(v50, v52);
				v55 = bsl_r(v53, ge64s(v19, v17), v48);
				v56 = orr_r(v49, v53);
				v57 = bic_r(v50, v56);
				v59 = ceq_r(v24, splat(4u32 as u32));
				v60 = and_r(v57, v59);
				v62 = bsl_r(v60, lt64s(v19, v17), v55);
				v63 = orr_r(v56, v60);
				v64 = bic_r(v57, v63);
				v66 = bsl_r(v64, ge64s(v17, v19), v62);
				v42 = v66;
				break 'b5;
			} else {
				v42 = v36;
				break 'b5;
			}
		} else {
			v42 = v28;
			break 'b5;
		}
	}
	return v42;
}

/// `k0_pass_count_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie3a2fed3d9b64129(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v40: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: u32;
	let mut v85: bool;
	let mut v92: bool;
	let mut v89: u32;
	let mut v90: bool;
	let mut v97: R<1>;
	let mut v102: u32;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v190: u64;
	let mut v113: R<1>;
	let mut v114: R<2>;
	let mut v118: R<2>;
	let mut v121: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v128: R<1>;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v136: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u64;
	let mut v142: u32;
	let mut v145: R<1>;
	let mut v146: u32;
	let mut v150: R<1>;
	let mut v154: R<1>;
	let mut v156: R<2>;
	let mut v158: u64;
	let mut v160: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v170: u32;
	let mut v180: u32;
	let mut v184: R<1>;
	v10 = k;
	v40 = 0u32;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (cx.fp as u64).wrapping_add(7936);
	v58 = (cx.fp as u64).wrapping_add(13568);
	i4bafc789a79ec58d(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v60 = (cx.fp as u64).wrapping_add(50688);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v10, a5, a3, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v67 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v10, a5, a3, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v84 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v85 = (v84 != 0u32);
			if v85 {
				v92 = v85;
				break 'b5;
			} else {
				v89 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v90 = (v89 != 0u32);
				v92 = v90;
				break 'b5;
			}
		}
		if v92 {
			return ;
		} else {
			v97 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(16u32) as u32), a28);
			v102 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v104 = cge_r(v97, splat(v102 as u32));
			v105 = and_r(v10, v104);
			v106 = bic_r(v10, v105);
			v107 = any(&v106);
			if v107 {
				'b13: {
					v109 = fla((cx.fp as u64).wrapping_add(26624), 4);
					stj_u32(v106, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(26624)).wrapping_add(j as u64 * 4)) as *mut u8);
					v111 = fla((cx.fp as u64).wrapping_add(19968), 200);
					v112 = fla((cx.fp as u64).wrapping_add(26368), 4);
					v190 = (cx.fp as u64).wrapping_add(26368);
					v113 = i0993a93cfb67d77c(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v106, v57, v71, v74, v97, v111, v190);
					v114 = fla((cx.fp as u64).wrapping_add(27136), 136);
					zrob((cx.fp as u64).wrapping_add(27136), &v106, 136);
					zro(at((cx.fp as u64).wrapping_add(27136), iota(0), 136), &v106, 32);
					stj_u32(v106, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(27136)).wrapping_add(j as u64 * 136)) as *mut u8);
					v118 = fla((cx.fp as u64).wrapping_add(27168), 136);
					zro(at((cx.fp as u64).wrapping_add(27168), iota(0), 136), &v106, 32);
					stj_u32(v106, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(27168)).wrapping_add(j as u64 * 136)) as *mut u8);
					v121 = fla((cx.fp as u64).wrapping_add(27200), 136);
					zro(at((cx.fp as u64).wrapping_add(27200), iota(0), 136), &v106, 64);
					stj_u64(v106, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(27200)).wrapping_add(j as u64 * 136)) as *mut u8);
					v124 = fla((cx.fp as u64).wrapping_add(27264), 136);
					stj_u8(v106, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(27264)).wrapping_add(j as u64 * 136)) as *mut u8);
					v126 = fla((cx.fp as u64).wrapping_add(27268), 136);
					stj_u32(v106, splat((0i64 as i32) as u32), |j| (((cx.fp as u64).wrapping_add(27268)).wrapping_add(j as u64 * 136)) as *mut u8);
					v128 = ice4a78cd261ad409(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v106, v111, v114, v113, v109);
					v130 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v131 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v106, v57, v130);
					v132 = (cx.fp as u64).wrapping_add(33792);
					core::ptr::copy((v57 as u64) as *const u8, (v132 as u64) as *mut u8, 176);
					v134 = (((v74 as u64)) as *const u64).read_unaligned();
					v136 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v106, v132, ((v134 as u32)));
					v138 = (((v71.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v139 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v106, v57, v138);
					v141 = (((v136.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
					v142 = (v141 as u32);
					if v107 {
						(v145, v146) = (splat(v40 as u32), 0u32);
						'l12: loop {
							v150 = bsl_r(v106, splat(400u32.wrapping_add(4u32.wrapping_mul(v142.wrapping_add(1u32))) as u32), v145);
							v154 = add_r(v150, mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v97), splat(v146 as u32))));
							v156 = add64(splat64(v131 as u64), cat_w(v154, R([vdupq_n_u32(0); 1])));
							v158 = ((v146 as u64)).wrapping_mul(4u64);
							v160 = ld_u32(((cx.fp as u64).wrapping_add(27136).wrapping_add((v158 as u64))) as *const u8, iota(0), 136);
							{ let i = words1(v154); stj_u32(v106, v160, |j| ((0u64.wrapping_add((v131 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							if v107 {
								v170 = v146.wrapping_add(1u32);
								if v107 {
									if ((v170 < 8u32)) {
										(v145, v146) = (v150, v170);
										continue 'l12;
									} else {
										break 'b13;
									}
								} else {
									break 'b13;
								}
							} else {
								break 'b13;
							}
						}
					} else {
						break 'b13;
					}
				}
				v164 = cne_r(v128, splat(4294967295u32 as u32));
				v165 = and_r(v106, v164);
				v166 = any(&v165);
				if v166 {
					v180 = 400u32.wrapping_add(4u32.wrapping_mul(v142.wrapping_add(1u32)));
					v184 = add_r(splat(v180 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v97), splat(0u32 as u32))));
					stg_u32_o((0u64.wrapping_add((v131 as u64))) as *mut u8, v184, 1, v165, splat(4294967295u32 as u32));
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

/// `enc_word`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4232bd92d5ebacc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<2>, a4: R<1>, a5: R<1>, a6: R<1>) -> R<2> {
	let mut v7: R<1>;
	let mut v16: u32;
	let mut v22: i64;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v40: u64;
	let mut v42: u32;
	let mut v44: u32;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v91: R<1>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v101: R<1>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v119: bool;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v204: R<2>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v121: R<2>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v214: R<1>;
	let mut v215: R<2>;
	let mut v217: R<2>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v226: R<1>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v238: bool;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v150: R<2>;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v240: R<2>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v165: R<2>;
	let mut v167: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v183: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v191: R<2>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v241: R<1>;
	let mut v242: R<2>;
	let mut v243: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v313: R<1>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v195: R<1>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v261: R<2>;
	let mut v264: R<2>;
	let mut v320: R<2>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v323: R<1>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v266: R<2>;
	let mut v268: R<2>;
	let mut v270: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<2>;
	let mut v277: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v286: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v294: R<2>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v332: bool;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v754: bool;
	let mut v298: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: bool;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: bool;
	let mut v758: u64;
	let mut v762: R<2>;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v766: bool;
	let mut v769: R<1>;
	let mut v770: R<2>;
	let mut v344: R<1>;
	let mut v346: R<1>;
	let mut v348: R<1>;
	let mut v351: R<1>;
	let mut v354: R<2>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v334: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v552: R<1>;
	let mut v553: R<2>;
	let mut v555: R<2>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v561: R<1>;
	let mut v583: R<1>;
	let mut v584: R<1>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v564: R<2>;
	let mut v775: R<2>;
	let mut v776: R<2>;
	let mut v778: R<1>;
	let mut v779: R<2>;
	let mut v781: R<2>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v787: R<1>;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v798: R<2>;
	let mut v799: R<2>;
	let mut v800: R<2>;
	let mut v790: R<1>;
	let mut v791: R<2>;
	let mut v792: R<2>;
	let mut v771: R<1>;
	let mut v772: R<2>;
	let mut v377: bool;
	let mut v588: bool;
	let mut v565: R<2>;
	let mut v571: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: R<2>;
	let mut v579: R<1>;
	let mut v580: R<1>;
	let mut v581: bool;
	let mut v801: bool;
	let mut v793: R<1>;
	let mut v794: bool;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: bool;
	let mut v379: R<2>;
	let mut v591: R<1>;
	let mut v592: R<1>;
	let mut v593: bool;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v647: bool;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v811: bool;
	let mut v803: R<2>;
	let mut v857: R<2>;
	let mut v858: R<2>;
	let mut v860: R<1>;
	let mut v861: R<2>;
	let mut v863: R<2>;
	let mut v866: R<1>;
	let mut v867: R<1>;
	let mut v869: R<1>;
	let mut v872: R<1>;
	let mut v873: R<1>;
	let mut v874: R<2>;
	let mut v875: R<2>;
	let mut v876: R<2>;
	let mut v390: R<1>;
	let mut v392: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: bool;
	let mut v380: R<2>;
	let mut v381: R<1>;
	let mut v597: R<2>;
	let mut v599: R<1>;
	let mut v601: R<1>;
	let mut v603: R<1>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v609: R<2>;
	let mut v611: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: R<2>;
	let mut v618: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v627: R<2>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v635: R<2>;
	let mut v636: R<1>;
	let mut v637: bool;
	let mut v650: R<2>;
	let mut v651: R<2>;
	let mut v653: R<1>;
	let mut v656: R<1>;
	let mut v815: R<2>;
	let mut v819: R<2>;
	let mut v820: R<2>;
	let mut v822: R<2>;
	let mut v824: R<1>;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v830: R<2>;
	let mut v831: R<1>;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v840: R<2>;
	let mut v845: R<2>;
	let mut v846: R<2>;
	let mut v848: R<2>;
	let mut v849: R<1>;
	let mut v850: bool;
	let mut v804: R<1>;
	let mut v805: R<2>;
	let mut v806: R<1>;
	let mut v877: bool;
	let mut v411: R<2>;
	let mut v412: R<1>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v421: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: bool;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v640: R<1>;
	let mut v657: R<1>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v663: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v669: R<1>;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v672: R<1>;
	let mut v673: R<2>;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v853: R<1>;
	let mut v884: R<1>;
	let mut v885: R<1>;
	let mut v886: bool;
	let mut v879: R<2>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: bool;
	let mut v676: bool;
	let mut v889: R<2>;
	let mut v890: R<2>;
	let mut v893: R<1>;
	let mut v894: R<1>;
	let mut v895: R<1>;
	let mut v880: R<2>;
	let mut v881: R<1>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v465: R<1>;
	let mut v468: R<1>;
	let mut v539: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: bool;
	let mut v678: R<2>;
	let mut v896: bool;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v474: R<1>;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v689: R<1>;
	let mut v691: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v701: R<2>;
	let mut v703: R<2>;
	let mut v704: R<2>;
	let mut v706: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v715: R<2>;
	let mut v718: R<2>;
	let mut v719: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v725: R<2>;
	let mut v726: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v735: R<2>;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v743: R<2>;
	let mut v744: R<1>;
	let mut v745: bool;
	let mut v679: R<2>;
	let mut v680: R<1>;
	let mut v931: R<1>;
	let mut v932: R<1>;
	let mut v933: bool;
	let mut v492: bool;
	let mut v748: R<1>;
	let mut v937: R<1>;
	let mut v941: R<2>;
	let mut v944: R<1>;
	let mut v945: R<1>;
	let mut v946: R<1>;
	let mut v948: R<1>;
	let mut v949: R<1>;
	let mut v950: R<1>;
	let mut v898: R<1>;
	let mut v900: R<2>;
	let mut v901: R<2>;
	let mut v903: R<1>;
	let mut v907: R<1>;
	let mut v908: R<1>;
	let mut v909: R<2>;
	let mut v910: R<1>;
	let mut v912: R<1>;
	let mut v913: R<1>;
	let mut v914: R<1>;
	let mut v919: R<2>;
	let mut v924: R<2>;
	let mut v925: R<2>;
	let mut v927: R<2>;
	let mut v928: bool;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: bool;
	let mut v953: R<1>;
	let mut v501: R<2>;
	let mut v503: R<2>;
	let mut v506: R<2>;
	let mut v507: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: R<2>;
	let mut v514: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v523: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v531: R<2>;
	let mut v532: R<1>;
	let mut v533: bool;
	let mut v536: R<1>;
	'b5: {
		v7 = k;
		v16 = 0u32;
		v22 = 0i64;
		v25 = 0u64;
		v27 = R([vdupq_n_u32(0); 1]);
		v40 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		v42 = (((a0.wrapping_add(296u64) as u64)) as *const u32).read_unaligned();
		v44 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v45 = add_r(a2, splat(0u32 as u32));
		v48 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v45), 1);
		v49 = add_r(a2, splat(4u32 as u32));
		v52 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v49), 1);
		v53 = add_r(a2, splat(8u32 as u32));
		v56 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v53), 1);
		v57 = add_r(a2, splat(12u32 as u32));
		v60 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v57), 1);
		v61 = add_r(a2, splat(16u32 as u32));
		v64 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v61), 1);
		v65 = add_r(a2, splat(24u32 as u32));
		v68 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v65), 1);
		v69 = add_r(a2, splat(32u32 as u32));
		v72 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v69), 1);
		v73 = add_r(a2, splat(40u32 as u32));
		v76 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v73), 1);
		v77 = ceq_r(v48, splat(1u32 as u32));
		v78 = ceq_r(v48, splat(3u32 as u32));
		v80 = orr_r(v77, v78);
		v81 = and_r(v7, v80);
		v82 = any(&v81);
		if v82 {
			v85 = ceq_r(v52, splat(0u32 as u32));
			v86 = and_r(v81, v85);
			v87 = bic_r(v81, v86);
			v88 = any(&v87);
			if v88 {
				v98 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
				v99 = cat_w(v52, R([vdupq_n_u32(0); 1]));
				v101 = lo::<1, 2>(bsl_w(v87, { let w0 = l64(v98); let w1 = l64(v99); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
				v102 = add64(v98, splat64(63u64 as u64));
				v104 = add64(bsl_w(v87, { let w0 = l64(v102); let w1 = l64(v99); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
				v107 = lt64(v104, cat_w(v56, R([vdupq_n_u32(0); 1])));
				v108 = bic_r(v87, v107);
				v110 = bsl_r(v108, v56, (lo::<1, 2>(v104)));
				(v113, v114, v115, v116, v117, v118) = (v87, v101, splat64(v22 as u64), splat64(v25 as u64), splat64(v25 as u64), splat64(0u64 as u64));
				'l6: loop {
					'b16: {
						v119 = any(&v113);
						if v119 {
							v126 = clt_r(v114, v110);
							v127 = and_r(v113, v126);
							v128 = any(&v127);
							if v128 {
								'b25: {
									v131 = i11f5ead2e79beca9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, splat64(a0 as u64), a3, v114);
									v132 = v131;
									v134 = sub64(v132, v68);
									v135 = v78;
									v136 = and_r(v127, v135);
									v137 = any(&v136);
									if v137 {
										v140 = cat_w(v114, R([vdupq_n_u32(0); 1]));
										v143 = mul64(v140, cat_w((lo::<1, 2>(v72)), R([vdupq_n_u32(0); 1])));
										v144 = cat_w(v114, R([vdupq_n_u32(0); 1]));
										v150 = shl64(mul64(v144, sar64(v72, ((32i64 as i64) as u32) % 64)), (16u64 as u32) % 64);
										v154 = bsl_w(v136, add64(v150, shr64(v143, (16u64 as u32) % 64)), v115);
										v156 = sub64(v134, v154);
										v159 = bsl_w(v136, sub64(v156, v76), v134);
										(v162, v163) = (v159, v154);
										break 'b25;
									} else {
										(v162, v163) = (v134, v115);
										break 'b25;
									}
								}
								v165 = mul64(cat_w(v114, R([vdupq_n_u32(0); 1])), v99);
								v167 = ge64(v165, add64(v98, splat64(64u64 as u64)));
								v171 = orr_r(v167, ge64(v98, add64(v165, v99)));
								v172 = and_r(v127, v171);
								v173 = bsl_w(v172, splat64(0u64 as u64), v116);
								v174 = bic_r(v127, v172);
								v176 = ge64(v165, v98);
								v177 = and_r(v174, v176);
								v178 = bic_r(v174, v176);
								v183 = bsl_w(v177, shlv64(v162, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v165, v98))), R([vdupq_n_u32(0); 1]))), splat(63))), v117);
								v188 = bsl_w(v178, shrv64(v162, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v98, v165))), R([vdupq_n_u32(0); 1]))), splat(63))), v183);
								v189 = bsl_w(v174, v188, v173);
								v191 = bsl_w(v127, orr_r(v118, v189), v118);
								v192 = bic_r(v127, v86);
								v193 = any(&v192);
								if v193 {
									v195 = add_r(v114, splat(1u32 as u32));
									(v113, v114, v115, v116, v117, v118) = (v192, v195, v163, v189, v188, v191);
									continue 'l6;
								} else {
									v121 = v191;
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
					v122 = bsl_w(v87, v121, splat64(0u64 as u64));
					v123 = orr_r(v86, v87);
					(v91, v92, v93) = (v123, v121, v122);
					break 'b5;
				}
			} else {
				(v91, v92, v93) = (v86, splat64(0u64 as u64), splat64(0u64 as u64));
				break 'b5;
			}
		} else {
			(v91, v92, v93) = (v27, splat64(0u64 as u64), splat64(v25 as u64));
			break 'b5;
		}
	}
	'b13: {
		v94 = bic_r(v7, v91);
		v95 = any(&v94);
		if v95 {
			'b18: {
				v199 = ceq_r(v48, splat(2u32 as u32));
				v200 = and_r(v94, v199);
				v201 = any(&v200);
				if v201 {
					v207 = ceq_r(a4, splat(0u32 as u32));
					v208 = bic_r(v200, v207);
					v209 = bsl_r(v208, v60, v52);
					v211 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
					v212 = cat_w(v209, R([vdupq_n_u32(0); 1]));
					v214 = lo::<1, 2>(bsl_w(v200, { let w0 = l64(v211); let w1 = l64(v212); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
					v215 = add64(v211, splat64(63u64 as u64));
					v217 = add64(bsl_w(v200, { let w0 = l64(v215); let w1 = l64(v212); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
					v220 = lt64(v217, cat_w(v64, R([vdupq_n_u32(0); 1])));
					v221 = bic_r(v200, v220);
					v223 = bsl_r(v221, v64, (lo::<1, 2>(v217)));
					(v232, v233, v234, v235, v236, v237) = (v200, v214, splat64(v25 as u64), splat64(v25 as u64), splat64(v25 as u64), v92);
					'l17: loop {
						'b28: {
							v238 = any(&v232);
							if v238 {
								v246 = clt_r(v233, v223);
								v247 = and_r(v232, v246);
								v248 = any(&v247);
								if v248 {
									'b38: {
										v251 = ic6552772dc646618(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v247, splat64(a0 as u64), a3, v233);
										v252 = and_r(v247, v207);
										v253 = bic_r(v247, v207);
										v254 = any(&v252);
										if v254 {
											v257 = i27ae86cee17d40a9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v252, a0, a3, v251);
											v258 = v257;
											v261 = bsl_w(v252, sub64(v258, v68), v234);
											v264 = v261;
											break 'b38;
										} else {
											v264 = v234;
											break 'b38;
										}
									}
									v266 = bsl_w(v253, cat_w(v251, R([vdupq_n_u32(0); 1])), v264);
									v268 = mul64(cat_w(v233, R([vdupq_n_u32(0); 1])), v212);
									v270 = ge64(v268, add64(v211, splat64(64u64 as u64)));
									v274 = orr_r(v270, ge64(v211, add64(v268, v212)));
									v275 = and_r(v247, v274);
									v276 = bsl_w(v275, splat64(0u64 as u64), v235);
									v277 = bic_r(v247, v275);
									v279 = ge64(v268, v211);
									v280 = and_r(v277, v279);
									v281 = bic_r(v277, v279);
									v286 = bsl_w(v280, shlv64(v266, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v268, v211))), R([vdupq_n_u32(0); 1]))), splat(63))), v236);
									v291 = bsl_w(v281, shrv64(v266, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v211, v268))), R([vdupq_n_u32(0); 1]))), splat(63))), v286);
									v292 = bsl_w(v277, v291, v276);
									v294 = bsl_w(v247, orr_r(v237, v292), v237);
									v295 = bic_r(v247, v91);
									v296 = any(&v295);
									if v296 {
										v298 = add_r(v233, splat(1u32 as u32));
										(v232, v233, v234, v235, v236, v237) = (v295, v298, v266, v292, v291, v294);
										continue 'l17;
									} else {
										v240 = v294;
										break 'b28;
									}
								} else {
									v240 = v237;
									break 'b28;
								}
							} else {
								v240 = v237;
								break 'b28;
							}
						}
						v241 = bic_r(v200, v91);
						v242 = bsl_w(v241, v240, v93);
						v243 = orr_r(v91, v241);
						(v226, v227, v228) = (v243, v240, v242);
						break 'b18;
					}
				} else {
					(v226, v227, v228) = (v91, v92, v93);
					break 'b18;
				}
			}
			v229 = bic_r(v94, v226);
			v230 = any(&v229);
			if v230 {
				'b37: {
					v302 = ceq_r(v48, splat(4u32 as u32));
					v303 = and_r(v229, v302);
					v304 = any(&v303);
					if v304 {
						'b40: {
							v308 = ceq_r(a4, splat(0u32 as u32));
							v309 = and_r(v303, v308);
							v310 = any(&v309);
							if v310 {
								v320 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
								(v329, v330, v331) = (v309, v64, splat(0u32 as u32));
								'l39: loop {
									'b53: {
										v332 = any(&v329);
										if v332 {
											v338 = cgt_r(sub_r(v330, v331), splat(1u32 as u32));
											v339 = and_r(v329, v338);
											v340 = any(&v339);
											if v340 {
												v344 = R(core::array::from_fn(|r| vshlq_u32(add_r(v331, v330).0[r], vdupq_n_s32(-1))));
												v346 = lda_u32(add64(a3, splat64(24u64 as u64)), v339);
												v348 = lda_u32(add64(a3, splat64(28u64 as u64)), v339);
												v351 = add_r(add_r(v346, mul_r(v344, v348)), splat(48u32 as u32));
												v354 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v339, v351), 1);
												v356 = ge64(v320, v354);
												v357 = and_r(v339, v356);
												v358 = bic_r(v339, v356);
												v359 = bsl_r(v357, v344, v331);
												v360 = bsl_r(v358, v344, v330);
												v361 = bic_r(v339, v226);
												(v329, v330, v331) = (v361, v360, v359);
												continue 'l39;
											} else {
												break 'b53;
											}
										} else {
											break 'b53;
										}
									}
									v334 = bic_r(v309, v226);
									(v364, v365, v366, v367, v368, v369, v370, v371, v372, v373, v374, v375, v376) = (v334, v331, v27, splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat(v16 as u32), splat64(v25 as u64), splat64(v25 as u64), v227);
									'l59: loop {
										'b76: {
											v377 = any(&v364);
											if v377 {
												v384 = clt_r(v365, v64);
												v385 = and_r(v364, v384);
												v386 = any(&v385);
												if v386 {
													'b96: {
														v390 = lda_u32(add64(a3, splat64(24u64 as u64)), v385);
														v392 = lda_u32(add64(a3, splat64(28u64 as u64)), v385);
														v394 = add_r(v390, mul_r(v365, v392));
														v395 = add_r(v394, splat(48u32 as u32));
														v398 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v385, v395), 1);
														v399 = add64(v320, splat64(64u64 as u64));
														v401 = ge64(v398, v399);
														v402 = and_r(v385, v401);
														v403 = orr_r(v366, v402);
														v404 = bic_r(v385, v403);
														v405 = bic_r(v404, v226);
														v406 = any(&v405);
														if v406 {
															v411 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v405, v394), 1);
															v412 = add_r(v394, splat(8u32 as u32));
															v415 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v405, v412), 1);
															v416 = v415;
															v417 = v411;
															v418 = sub64(v416, v417);
															v419 = { let w0 = l64(v418); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
															v421 = bsl_r(v405, (lo::<1, 2>(v419)), v367);
															v423 = bsl_r(v405, sub_r(splat(64u32 as u32), v421), v368);
															v424 = mul_r(v365, splat(128u32 as u32));
															v425 = sub_r(v56, v424);
															v427 = clt_r(splat(128u32 as u32), v425);
															v428 = and_r(v405, v427);
															v429 = bic_r(v405, v427);
															v431 = bsl_r(v429, v425, bsl_r(v428, splat(128u32 as u32), v369));
															v432 = bsl_r(v405, v431, v370);
															v434 = ceq_r(v423, splat(0u32 as u32));
															v435 = and_r(v405, v434);
															v436 = bic_r(v405, v403);
															v437 = bic_r(v436, v435);
															v438 = bic_r(v437, v226);
															v439 = any(&v438);
															if v439 {
																'b108: {
																	v454 = ge64(v398, v320);
																	v455 = and_r(v438, v454);
																	v456 = bic_r(v438, v454);
																	v457 = bsl_r(v455, splat(0u32 as u32), v371);
																	v458 = any(&v456);
																	if v458 {
																		v461 = sub64(v320, v398);
																		v462 = cat_w(v423, R([vdupq_n_u32(0); 1]));
																		v465 = bsl_r(v456, (lo::<1, 2>(bsl_w(v456, { let w0 = l64(v461); let w1 = l64(v462); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), v457);
																		v468 = v465;
																		break 'b108;
																	} else {
																		v468 = v457;
																		break 'b108;
																	}
																}
																v469 = add64(v320, splat64(63u64 as u64));
																v470 = sub64(v469, v398);
																v471 = cat_w(v423, R([vdupq_n_u32(0); 1]));
																v474 = add_r((lo::<1, 2>(bsl_w(v438, { let w0 = l64(v470); let w1 = l64(v471); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), splat(1u32 as u32));
																v476 = clt_r(v432, v474);
																v477 = and_r(v438, v476);
																v478 = bic_r(v438, v476);
																v480 = bsl_r(v478, v474, bsl_r(v477, v432, v372));
																v481 = bsl_r(v438, v480, v373);
																v483 = lt64(v469, v398);
																v484 = and_r(v438, v483);
																v485 = bsl_r(v484, splat(0u32 as u32), v481);
																(v487, v488, v489, v490, v491) = (v438, v468, v374, v375, v376);
																'l114: loop {
																	v492 = any(&v487);
																	if v492 {
																		v495 = clt_r(v488, v485);
																		v496 = and_r(v487, v495);
																		v497 = any(&v496);
																		if v497 {
																			v501 = i11f5ead2e79beca9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v496, splat64(a0 as u64), a3, add_r(v424, v488));
																			v503 = sub64(v501, v417);
																			v506 = add64(v398, mul64(cat_w(v488, R([vdupq_n_u32(0); 1])), v471));
																			v507 = ge64(v506, v399);
																			v511 = orr_r(v507, ge64(v320, add64(v506, v471)));
																			v512 = and_r(v496, v511);
																			v513 = bsl_w(v512, splat64(0u64 as u64), v489);
																			v514 = bic_r(v496, v512);
																			v516 = ge64(v506, v320);
																			v517 = and_r(v514, v516);
																			v518 = bic_r(v514, v516);
																			v523 = bsl_w(v517, shlv64(v503, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v506, v320))), R([vdupq_n_u32(0); 1]))), splat(63))), v490);
																			v528 = bsl_w(v518, shrv64(v503, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v320, v506))), R([vdupq_n_u32(0); 1]))), splat(63))), v523);
																			v529 = bsl_w(v514, v528, v513);
																			v531 = bsl_w(v496, orr_r(v491, v529), v491);
																			v532 = bic_r(v496, v226);
																			v533 = any(&v532);
																			if v533 {
																				v536 = add_r(v488, splat(1u32 as u32));
																				(v487, v488, v489, v490, v491) = (v532, v536, v529, v528, v531);
																				continue 'l114;
																			} else {
																				(v442, v443, v444, v445, v446, v447, v448, v449, v450, v451) = (v421, v423, v431, v432, v468, v480, v481, v529, v528, v531);
																				break 'b96;
																			}
																		} else {
																			(v442, v443, v444, v445, v446, v447, v448, v449, v450, v451) = (v421, v423, v431, v432, v468, v480, v481, v489, v490, v491);
																			break 'b96;
																		}
																	} else {
																		(v442, v443, v444, v445, v446, v447, v448, v449, v450, v451) = (v421, v423, v431, v432, v468, v480, v481, v489, v490, v491);
																		break 'b96;
																	}
																}
															} else {
																(v442, v443, v444, v445, v446, v447, v448, v449, v450, v451) = (v421, v423, v431, v432, v371, v372, v373, v374, v375, v376);
																break 'b96;
															}
														} else {
															(v442, v443, v444, v445, v446, v447, v448, v449, v450, v451) = (v367, v368, v369, v370, v371, v372, v373, v374, v375, v376);
															break 'b96;
														}
													}
													if v406 {
														v539 = add_r(v365, splat(1u32 as u32));
														(v364, v365, v366, v367, v368, v369, v370, v371, v372, v373, v374, v375, v376) = (v405, v539, v403, v442, v443, v444, v445, v446, v447, v448, v449, v450, v451);
														continue 'l59;
													} else {
														v379 = v451;
														break 'b76;
													}
												} else {
													v379 = v376;
													break 'b76;
												}
											} else {
												v379 = v376;
												break 'b76;
											}
										}
										v380 = bsl_w(v334, v379, v228);
										v381 = orr_r(v226, v334);
										(v323, v324, v325) = (v381, v379, v380);
										break 'b40;
									}
								}
							} else {
								(v323, v324, v325) = (v226, v227, v228);
								break 'b40;
							}
						}
						v326 = bic_r(v303, v323);
						v327 = any(&v326);
						if v327 {
							'b61: {
								v543 = cgt_r(v52, splat(0u32 as u32));
								v544 = and_r(v326, v543);
								v545 = any(&v544);
								if v545 {
									v549 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
									v550 = cat_w(v52, R([vdupq_n_u32(0); 1]));
									v552 = lo::<1, 2>(bsl_w(v544, { let w0 = l64(v549); let w1 = l64(v550); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
									v553 = add64(v549, splat64(63u64 as u64));
									v555 = add64(bsl_w(v544, { let w0 = l64(v553); let w1 = l64(v550); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
									v558 = lt64(v555, cat_w(v64, R([vdupq_n_u32(0); 1])));
									v559 = bic_r(v544, v558);
									v561 = bsl_r(v559, v64, (lo::<1, 2>(v555)));
									(v583, v584, v585, v586, v587) = (v544, v552, splat64(v25 as u64), splat64(v25 as u64), v324);
									'l60: loop {
										v588 = any(&v583);
										if v588 {
											v591 = clt_r(v584, v561);
											v592 = and_r(v583, v591);
											v593 = any(&v592);
											if v593 {
												v597 = mul64(cat_w(v584, R([vdupq_n_u32(0); 1])), v550);
												v599 = lda_u32(add64(a3, splat64(24u64 as u64)), v592);
												v601 = lda_u32(add64(a3, splat64(28u64 as u64)), v592);
												v603 = add_r(v599, mul_r(v584, v601));
												v606 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v592, v603), 1);
												v607 = v606;
												v609 = sub64(v607, v68);
												v611 = ge64(v597, add64(v549, splat64(64u64 as u64)));
												v615 = orr_r(v611, ge64(v549, add64(v597, v550)));
												v616 = and_r(v592, v615);
												v617 = bsl_w(v616, splat64(0u64 as u64), v585);
												v618 = bic_r(v592, v616);
												v620 = ge64(v597, v549);
												v621 = and_r(v618, v620);
												v622 = bic_r(v618, v620);
												v627 = bsl_w(v621, shlv64(v609, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v597, v549))), R([vdupq_n_u32(0); 1]))), splat(63))), v586);
												v632 = bsl_w(v622, shrv64(v609, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v549, v597))), R([vdupq_n_u32(0); 1]))), splat(63))), v627);
												v633 = bsl_w(v618, v632, v617);
												v635 = bsl_w(v592, orr_r(v587, v633), v587);
												v636 = bic_r(v592, v323);
												v637 = any(&v636);
												if v637 {
													v640 = add_r(v584, splat(1u32 as u32));
													(v583, v584, v585, v586, v587) = (v636, v640, v633, v632, v635);
													continue 'l60;
												} else {
													v564 = v635;
													break 'b61;
												}
											} else {
												v564 = v587;
												break 'b61;
											}
										} else {
											v564 = v587;
											break 'b61;
										}
									}
								} else {
									v564 = v324;
									break 'b61;
								}
							}
							v565 = cat_w(v64, R([vdupq_n_u32(0); 1]));
							v571 = mul64(add64(shr64(add64(mul64(v565, cat_w(v52, R([vdupq_n_u32(0); 1]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(64u64 as u64));
							v573 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
							v574 = add64(v573, splat64(64u64 as u64));
							v576 = ge64(v571, v574);
							v577 = and_r(v326, v576);
							v578 = bsl_w(v577, v564, v325);
							v579 = orr_r(v323, v577);
							v580 = bic_r(v326, v579);
							v581 = any(&v580);
							if v581 {
								'b89: {
									v644 = lt64(v571, v573);
									v645 = and_r(v580, v644);
									v646 = bic_r(v580, v644);
									v647 = any(&v645);
									if v647 {
										v650 = sub64(v573, v571);
										v651 = cat_w(v60, R([vdupq_n_u32(0); 1]));
										v653 = lo::<1, 2>(bsl_w(v645, { let w0 = l64(v650); let w1 = l64(v651); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
										v656 = v653;
										break 'b89;
									} else {
										v656 = splat(v16 as u32);
										break 'b89;
									}
								}
								v657 = bsl_r(v646, splat(0u32 as u32), v656);
								v659 = sub64(add64(v573, splat64(63u64 as u64)), v571);
								v660 = cat_w(v60, R([vdupq_n_u32(0); 1]));
								v663 = add_r((lo::<1, 2>(bsl_w(v580, { let w0 = l64(v659); let w1 = l64(v660); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])))), splat(1u32 as u32));
								v665 = clt_r(v64, v663);
								v666 = bic_r(v580, v665);
								v667 = bsl_r(v666, v663, v64);
								(v669, v670, v671, v672, v673, v674, v675) = (v580, v657, splat(v16 as u32), splat(v16 as u32), splat64(v25 as u64), splat64(v25 as u64), v564);
								'l97: loop {
									'b111: {
										v676 = any(&v669);
										if v676 {
											v683 = clt_r(v670, v667);
											v684 = and_r(v669, v683);
											v685 = any(&v684);
											if v685 {
												v689 = lda_u32(add64(a3, splat64(24u64 as u64)), v684);
												v691 = lda_u32(add64(a3, splat64(28u64 as u64)), v684);
												v693 = add_r(v689, mul_r(v670, v691));
												v694 = add_r(v693, splat(8u32 as u32));
												v697 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v684, v694), 1);
												v698 = v697;
												v701 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v684, v693), 1);
												v703 = sub64(v698, v701);
												v704 = { let w0 = l64(v703); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
												v706 = bsl_r(v684, (lo::<1, 2>(v704)), v671);
												v708 = bsl_r(v684, sub_r(splat(64u32 as u32), v706), v672);
												v709 = add_r(v693, splat(48u32 as u32));
												v712 = ld_u64((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v684, v709), 1);
												v713 = shl64(v712, (7u64 as u32) % 64);
												v715 = orr_r(v713, cat_w(v708, R([vdupq_n_u32(0); 1])));
												v718 = add64(v571, mul64(cat_w(v670, R([vdupq_n_u32(0); 1])), v660));
												v719 = ge64(v718, v574);
												v723 = orr_r(v719, ge64(v573, add64(v718, v660)));
												v724 = and_r(v684, v723);
												v725 = bsl_w(v724, splat64(0u64 as u64), v673);
												v726 = bic_r(v684, v724);
												v728 = ge64(v718, v573);
												v729 = and_r(v726, v728);
												v730 = bic_r(v726, v728);
												v735 = bsl_w(v729, shlv64(v715, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v718, v573))), R([vdupq_n_u32(0); 1]))), splat(63))), v674);
												v740 = bsl_w(v730, shrv64(v715, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v573, v718))), R([vdupq_n_u32(0); 1]))), splat(63))), v735);
												v741 = bsl_w(v726, v740, v725);
												v743 = bsl_w(v684, orr_r(v675, v741), v675);
												v744 = bic_r(v684, v579);
												v745 = any(&v744);
												if v745 {
													v748 = add_r(v670, splat(1u32 as u32));
													(v669, v670, v671, v672, v673, v674, v675) = (v744, v748, v706, v708, v741, v740, v743);
													continue 'l97;
												} else {
													v678 = v743;
													break 'b111;
												}
											} else {
												v678 = v675;
												break 'b111;
											}
										} else {
											v678 = v675;
											break 'b111;
										}
									}
									v679 = bsl_w(v580, v678, v578);
									v680 = orr_r(v579, v580);
									(v313, v314, v315) = (v680, v678, v679);
									break 'b37;
								}
							} else {
								(v313, v314, v315) = (v579, v564, v578);
								break 'b37;
							}
						} else {
							(v313, v314, v315) = (v323, v324, v325);
							break 'b37;
						}
					} else {
						(v313, v314, v315) = (v226, v227, v228);
						break 'b37;
					}
				}
				v316 = bic_r(v229, v313);
				v317 = any(&v316);
				if v317 {
					'b58: {
						v752 = ceq_r(v48, splat(5u32 as u32));
						v753 = and_r(v316, v752);
						v754 = any(&v753);
						if v754 {
							'b63: {
								v758 = v40.wrapping_add(((v42 as u64)));
								v762 = add64(splat64(v758 as u64), cat_w(mul_r(mul_r(splat(8u32 as u32), a5), splat(v44 as u32)), R([vdupq_n_u32(0); 1])));
								v764 = ceq_r(a4, splat(1u32 as u32));
								v765 = and_r(v753, v764);
								v766 = any(&v765);
								if v766 {
									v775 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
									v776 = cat_w(v52, R([vdupq_n_u32(0); 1]));
									v778 = lo::<1, 2>(bsl_w(v765, { let w0 = l64(v775); let w1 = l64(v776); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
									v779 = add64(v775, splat64(63u64 as u64));
									v781 = add64(bsl_w(v765, { let w0 = l64(v779); let w1 = l64(v776); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
									v784 = lt64(v781, cat_w(v64, R([vdupq_n_u32(0); 1])));
									v785 = bic_r(v765, v784);
									v787 = bsl_r(v785, v64, (lo::<1, 2>(v781)));
									(v796, v797, v798, v799, v800) = (v765, v778, splat64(v25 as u64), splat64(v25 as u64), v314);
									'l62: loop {
										'b83: {
											v801 = any(&v796);
											if v801 {
												v809 = clt_r(v797, v787);
												v810 = and_r(v796, v809);
												v811 = any(&v810);
												if v811 {
													v815 = mul64(cat_w(v797, R([vdupq_n_u32(0); 1])), v776);
													v819 = lda_u64(add64(v762, cat_w(mul_r(splat(8u32 as u32), v797), R([vdupq_n_u32(0); 1]))), v810);
													v820 = v819;
													v822 = sub64(v820, v68);
													v824 = ge64(v815, add64(v775, splat64(64u64 as u64)));
													v828 = orr_r(v824, ge64(v775, add64(v815, v776)));
													v829 = and_r(v810, v828);
													v830 = bsl_w(v829, splat64(0u64 as u64), v798);
													v831 = bic_r(v810, v829);
													v833 = ge64(v815, v775);
													v834 = and_r(v831, v833);
													v835 = bic_r(v831, v833);
													v840 = bsl_w(v834, shlv64(v822, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v815, v775))), R([vdupq_n_u32(0); 1]))), splat(63))), v799);
													v845 = bsl_w(v835, shrv64(v822, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v775, v815))), R([vdupq_n_u32(0); 1]))), splat(63))), v840);
													v846 = bsl_w(v831, v845, v830);
													v848 = bsl_w(v810, orr_r(v800, v846), v800);
													v849 = bic_r(v810, v313);
													v850 = any(&v849);
													if v850 {
														v853 = add_r(v797, splat(1u32 as u32));
														(v796, v797, v798, v799, v800) = (v849, v853, v846, v845, v848);
														continue 'l62;
													} else {
														v803 = v848;
														break 'b83;
													}
												} else {
													v803 = v800;
													break 'b83;
												}
											} else {
												v803 = v800;
												break 'b83;
											}
										}
										v804 = bic_r(v765, v313);
										v805 = bsl_w(v804, v803, v315);
										v806 = orr_r(v313, v804);
										(v790, v791, v792) = (v806, v803, v805);
										break 'b63;
									}
								} else {
									(v790, v791, v792) = (v313, v314, v315);
									break 'b63;
								}
							}
							v793 = bic_r(v753, v790);
							v794 = any(&v793);
							if v794 {
								v857 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
								v858 = cat_w(v60, R([vdupq_n_u32(0); 1]));
								v860 = lo::<1, 2>(bsl_w(v793, { let w0 = l64(v857); let w1 = l64(v858); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
								v861 = add64(v857, splat64(63u64 as u64));
								v863 = add64(bsl_w(v793, { let w0 = l64(v861); let w1 = l64(v858); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
								v866 = lt64(v863, cat_w(v56, R([vdupq_n_u32(0); 1])));
								v867 = bic_r(v793, v866);
								v869 = bsl_r(v867, v56, (lo::<1, 2>(v863)));
								(v872, v873, v874, v875, v876) = (v793, v860, splat64(v25 as u64), splat64(v25 as u64), v791);
								'l84: loop {
									'b100: {
										v877 = any(&v872);
										if v877 {
											v884 = clt_r(v873, v869);
											v885 = and_r(v872, v884);
											v886 = any(&v885);
											if v886 {
												v889 = i11f5ead2e79beca9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v885, splat64(a0 as u64), a3, v873);
												v890 = v889;
												(v893, v894, v895) = (v885, splat(0u32 as u32), v64);
												'l107: loop {
													'b119: {
														v896 = any(&v893);
														if v896 {
															v931 = clt_r(v894, v895);
															v932 = and_r(v893, v931);
															v933 = any(&v932);
															if v933 {
																v937 = R(core::array::from_fn(|r| vshlq_u32(add_r(v894, v895).0[r], vdupq_n_s32(-1))));
																v941 = lda_u64(add64(v762, cat_w(mul_r(splat(8u32 as u32), v937), R([vdupq_n_u32(0); 1]))), v932);
																v944 = lt64s(v941, v890);
																v945 = and_r(v932, v944);
																v946 = bic_r(v932, v944);
																v948 = bsl_r(v945, add_r(v937, splat(1u32 as u32)), v894);
																v949 = bsl_r(v946, v937, v895);
																v950 = bic_r(v932, v790);
																(v893, v894, v895) = (v950, v948, v949);
																continue 'l107;
															} else {
																break 'b119;
															}
														} else {
															break 'b119;
														}
													}
													v898 = bic_r(v885, v790);
													v900 = mul64(cat_w(v873, R([vdupq_n_u32(0); 1])), v858);
													v901 = cat_w(v894, R([vdupq_n_u32(0); 1]));
													v903 = ge64(v900, add64(v857, splat64(64u64 as u64)));
													v907 = orr_r(v903, ge64(v857, add64(v900, v858)));
													v908 = and_r(v898, v907);
													v909 = bsl_w(v908, splat64(0u64 as u64), v874);
													v910 = bic_r(v898, v908);
													v912 = ge64(v900, v857);
													v913 = and_r(v910, v912);
													v914 = bic_r(v910, v912);
													v919 = bsl_w(v913, shlv64(v901, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v900, v857))), R([vdupq_n_u32(0); 1]))), splat(63))), v875);
													v924 = bsl_w(v914, shrv64(v901, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v857, v900))), R([vdupq_n_u32(0); 1]))), splat(63))), v919);
													v925 = bsl_w(v910, v924, v909);
													v927 = bsl_w(v898, orr_r(v876, v925), v876);
													v928 = any(&v898);
													if v928 {
														v953 = add_r(v873, splat(1u32 as u32));
														(v872, v873, v874, v875, v876) = (v898, v953, v925, v924, v927);
														continue 'l84;
													} else {
														v879 = v927;
														break 'b100;
													}
												}
											} else {
												v879 = v876;
												break 'b100;
											}
										} else {
											v879 = v876;
											break 'b100;
										}
									}
									v880 = bsl_w(v793, v879, v792);
									v881 = orr_r(v790, v793);
									(v769, v770) = (v881, v880);
									break 'b58;
								}
							} else {
								(v769, v770) = (v790, v792);
								break 'b58;
							}
						} else {
							(v769, v770) = (v313, v315);
							break 'b58;
						}
					}
					v771 = bic_r(v316, v769);
					v772 = bsl_w(v771, splat64(0u64 as u64), v770);
					v204 = v772;
					break 'b13;
				} else {
					v204 = v315;
					break 'b13;
				}
			} else {
				v204 = v228;
				break 'b13;
			}
		} else {
			v204 = v93;
			break 'b13;
		}
	}
	return v204;
}

/// `ic_runs`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie43f0ca3111f43ba(cx: Cx, k: R<1>, a0: u64) -> u64 {
	let mut v3: R<1>;
	let mut v8: i64;
	let mut v10: i32;
	v3 = k;
	v8 = (((56u32 & ((!7u32)))) as i64);
	v10 = (((a0.wrapping_add(56u64) as u64)) as *const i32).read_unaligned();
	return a0.wrapping_add(((((v8.wrapping_add((((v10 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
}

/// `wv_step`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie44c73a2d1fb6cbc(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v2: R<1>;
	let mut v12: u32;
	let mut v17: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: bool;
	let mut v39: bool;
	let mut v42: bool;
	let mut v25: u32;
	let mut v26: u32;
	let mut v37: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v35: bool;
	let mut v46: u32;
	let mut v49: bool;
	let mut v52: bool;
	let mut v55: bool;
	'b3: {
		v2 = k;
		v12 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(((v12.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(((v17.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		v22 = v17.wrapping_add(48u32);
		v23 = (0u32 < a2);
		if v23 {
			v39 = (0u32 < v21);
			v42 = v39;
			break 'b3;
		} else {
			v42 = v23;
			break 'b3;
		}
	}
	'b7: {
		if v42 {
			(v25, v26) = (v22, 0u32);
			'l6: loop {
				v30 = (((a0.wrapping_add(((v25.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
				v34 = v25.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v30))));
				v35 = any(&v2);
				if v35 {
					v46 = v26.wrapping_add(1u32);
					if v35 {
						'b14: {
							v49 = (v46 < a2);
							if v49 {
								v52 = (v46 < v21);
								v55 = v52;
								break 'b14;
							} else {
								v55 = v49;
								break 'b14;
							}
						}
						if v55 {
							(v25, v26) = (v34, v46);
							continue 'l6;
						} else {
							v37 = v34;
							break 'b7;
						}
					} else {
						v37 = v34;
						break 'b7;
					}
				} else {
					v37 = v34;
					break 'b7;
				}
			}
		} else {
			v37 = v22;
			break 'b7;
		}
	}
	return v37;
}


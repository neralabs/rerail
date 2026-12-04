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
pub(super) unsafe fn i5b8307d6cbcc52f9(cx: Cx, k: R<1>, a0: u64) {
	let mut v4: R<1>;
	let mut v13: u64;
	let mut v15: u64;
	let mut v16: bool;
	let mut v18: u64;
	let mut v19: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u32;
	let mut v25: i64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v51: u64;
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
	let mut v67: u64;
	let mut v68: u64;
	let mut v69: u64;
	let mut v72: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v80: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u32;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u32;
	let mut v93: u64;
	let mut v94: u32;
	let mut v99: u64;
	let mut v100: u64;
	let mut v102: u64;
	let mut v103: u64;
	let mut v105: u64;
	let mut v109: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u32;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u32;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u32;
	let mut v125: u64;
	let mut v126: u64;
	let mut v128: u64;
	let mut v129: u64;
	let mut v131: u64;
	let mut v134: u64;
	let mut v135: u64;
	let mut v138: u64;
	let mut v139: u64;
	let mut v144: u64;
	let mut v145: u64;
	let mut v146: u32;
	let mut v148: u64;
	let mut v149: u64;
	let mut v150: i64;
	let mut v152: u64;
	let mut v153: u64;
	let mut v154: i64;
	let mut v156: u64;
	let mut v157: u64;
	let mut v158: i64;
	let mut v160: u64;
	let mut v161: u64;
	let mut v163: u64;
	let mut v168: u64;
	let mut v169: u64;
	let mut v170: u32;
	let mut v172: u64;
	let mut v173: u64;
	let mut v175: u64;
	v4 = k;
	v13 = (cx.fp as u64 + 0);
	{ let f = [(a0 as u64); 16]; core::ptr::copy(f[first(&v4)] as *const u8, (v13 as u64) as *mut u8, 248); }
	v15 = (cx.fp as u64 + 88);
	v16 = ((((v15 as u64)) as *const u8).read_unaligned() != 0);
	if v16 {
		v18 = v13.wrapping_add(96u64);
		v19 = (cx.fp as u64 + 12800);
		{ let f = [(v18 as u64); 16]; core::ptr::copy(f[first(&v4)] as *const u8, (v19 as u64) as *mut u8, 64); }
		return ;
	} else {
		'b5: {
			v22 = (cx.fp as u64 + 7936);
			v23 = (cx.fp as u64 + 84);
			v24 = (((v23 as u64)) as *const u32).read_unaligned();
			v25 = (((v13 as u64)) as *const i64).read_unaligned();
			v26 = (cx.fp as u64 + 15360);
			(((v26 as u64)) as *mut u32).write_unaligned(0u32);
			v28 = (cx.fp as u64 + 15364);
			(((v28 as u64)) as *mut u32).write_unaligned(0u32);
			v30 = (cx.fp as u64 + 15368);
			(((v30 as u64)) as *mut u32).write_unaligned(0u32);
			v32 = (cx.fp as u64 + 15372);
			(((v32 as u64)) as *mut u32).write_unaligned(0u32);
			v34 = (cx.fp as u64 + 15376);
			(((v34 as u64)) as *mut u32).write_unaligned(v24);
			v36 = (cx.fp as u64 + 15384);
			(((v36 as u64)) as *mut i64).write_unaligned(v25);
			v38 = (cx.fp as u64 + 15392);
			(((v38 as u64)) as *mut i64).write_unaligned((0i64 as i64));
			v40 = (cx.fp as u64 + 15400);
			(((v40 as u64)) as *mut i64).write_unaligned((0i64 as i64));
			v42 = (cx.fp as u64 + 15408);
			(((v42 as u64)) as *mut u64).write_unaligned(1u64);
			v44 = (cx.fp as u64 + 15416);
			(((v44 as u64)) as *mut u64).write_unaligned(0u64);
			v46 = (cx.fp as u64 + 17408);
			{ let f = [(v26 as u64); 16]; core::ptr::copy(f[first(&v4)] as *const u8, (v46 as u64) as *mut u8, 64); }
			v48 = (cx.fp as u64 + 9984);
			{ let f = [(v46 as u64); 16]; core::ptr::copy(f[first(&v4)] as *const u8, (v48 as u64) as *mut u8, 64); }
			{ let f = [(v48 as u64); 16]; core::ptr::copy(f[first(&v4)] as *const u8, (v22 as u64) as *mut u8, 64); }
			v51 = (cx.fp as u64 + 200);
			v52 = (((v51 as u64)) as *const u64).read_unaligned();
			v53 = (cx.fp as u64 + 208);
			v54 = (((v53 as u64)) as *const u64).read_unaligned();
			v55 = v52.wrapping_add(v54);
			v56 = (cx.fp as u64 + 216);
			v57 = (((v56 as u64)) as *const u64).read_unaligned();
			v58 = (cx.fp as u64 + 224);
			v59 = (((v58 as u64)) as *const u64).read_unaligned();
			v60 = v57.wrapping_add(v59);
			v61 = (cx.fp as u64 + 192);
			v62 = (((v61 as u64)) as *const u64).read_unaligned();
			if ((v55 < v62)) {
				v67 = v55;
				break 'b5;
			} else {
				v67 = v62;
				break 'b5;
			}
		}
		'b8: {
			v68 = (cx.fp as u64 + 232);
			v69 = (((v68 as u64)) as *const u64).read_unaligned();
			if ((v69 < v67)) {
				v72 = (((v68 as u64)) as *const u64).read_unaligned();
				v75 = v72;
				break 'b8;
			} else {
				v75 = v67;
				break 'b8;
			}
		}
		'b13: {
			v76 = (cx.fp as u64 + 240);
			v77 = (((v76 as u64)) as *const u64).read_unaligned();
			if ((v77 == v60)) {
				v80 = (((v76 as u64)) as *const u64).read_unaligned();
				if ((v80 < v75)) {
					(((v22 as u64)) as *mut u32).write_unaligned(4u32);
					v85 = (cx.fp as u64 + 7940);
					v86 = (cx.fp as u64 + 168);
					v87 = (((v86 as u64)) as *const u32).read_unaligned();
					(((v85 as u64)) as *mut u32).write_unaligned(v87);
					v89 = (cx.fp as u64 + 7944);
					v90 = (cx.fp as u64 + 172);
					v91 = (((v90 as u64)) as *const u32).read_unaligned();
					(((v89 as u64)) as *mut u32).write_unaligned(v91);
					v93 = (cx.fp as u64 + 7948);
					v94 = (((v23 as u64)) as *const u32).read_unaligned();
					(((v93 as u64)) as *mut u32).write_unaligned(v94.wrapping_add(128u32).wrapping_sub(1u32).wrapping_shr(7u32 as u32));
					v99 = (cx.fp as u64 + 7984);
					v100 = (((v56 as u64)) as *const u64).read_unaligned();
					(((v99 as u64)) as *mut u64).write_unaligned(v100);
					v102 = (cx.fp as u64 + 7992);
					v103 = (((v58 as u64)) as *const u64).read_unaligned();
					(((v102 as u64)) as *mut u64).write_unaligned(v103);
					v105 = (cx.fp as u64 + 12800);
					{ let f = [(v22 as u64); 16]; core::ptr::copy(f[first(&v4)] as *const u8, (v105 as u64) as *mut u8, 64); }
					return ;
				} else {
					break 'b13;
				}
			} else {
				break 'b13;
			}
		}
		v109 = (((v76 as u64)) as *const u64).read_unaligned();
		if ((v109 == v55)) {
			(((v22 as u64)) as *mut u32).write_unaligned(2u32);
			v113 = (cx.fp as u64 + 7940);
			v114 = (cx.fp as u64 + 160);
			v115 = (((v114 as u64)) as *const u32).read_unaligned();
			(((v113 as u64)) as *mut u32).write_unaligned(v115);
			v117 = (cx.fp as u64 + 7944);
			v118 = (cx.fp as u64 + 164);
			v119 = (((v118 as u64)) as *const u32).read_unaligned();
			(((v117 as u64)) as *mut u32).write_unaligned(v119);
			v121 = (cx.fp as u64 + 7948);
			v122 = (cx.fp as u64 + 80);
			v123 = (((v122 as u64)) as *const u32).read_unaligned();
			(((v121 as u64)) as *mut u32).write_unaligned(v123);
			v125 = (cx.fp as u64 + 7984);
			v126 = (((v51 as u64)) as *const u64).read_unaligned();
			(((v125 as u64)) as *mut u64).write_unaligned(v126);
			v128 = (cx.fp as u64 + 7992);
			v129 = (((v53 as u64)) as *const u64).read_unaligned();
			(((v128 as u64)) as *mut u64).write_unaligned(v129);
			v131 = (cx.fp as u64 + 12800);
			{ let f = [(v22 as u64); 16]; core::ptr::copy(f[first(&v4)] as *const u8, (v131 as u64) as *mut u8, 64); }
			return ;
		} else {
			'b20: {
				v134 = (((v76 as u64)) as *const u64).read_unaligned();
				v135 = (((v68 as u64)) as *const u64).read_unaligned();
				if ((v134 == v135)) {
					v138 = (((v68 as u64)) as *const u64).read_unaligned();
					v139 = (((v61 as u64)) as *const u64).read_unaligned();
					if ((v138 < v139)) {
						(((v22 as u64)) as *mut u32).write_unaligned(3u32);
						v144 = (cx.fp as u64 + 7940);
						v145 = (cx.fp as u64 + 176);
						v146 = (((v145 as u64)) as *const u32).read_unaligned();
						(((v144 as u64)) as *mut u32).write_unaligned(v146);
						v148 = (cx.fp as u64 + 7960);
						v149 = (cx.fp as u64 + 24);
						v150 = (((v149 as u64)) as *const i64).read_unaligned();
						(((v148 as u64)) as *mut i64).write_unaligned(v150);
						v152 = (cx.fp as u64 + 7968);
						v153 = (cx.fp as u64 + 32);
						v154 = (((v153 as u64)) as *const i64).read_unaligned();
						(((v152 as u64)) as *mut i64).write_unaligned(v154);
						v156 = (cx.fp as u64 + 7976);
						v157 = (cx.fp as u64 + 184);
						v158 = (((v157 as u64)) as *const i64).read_unaligned();
						(((v156 as u64)) as *mut i64).write_unaligned(v158);
						v160 = (cx.fp as u64 + 7984);
						v161 = (((v68 as u64)) as *const u64).read_unaligned();
						(((v160 as u64)) as *mut u64).write_unaligned(v161);
						v163 = (cx.fp as u64 + 12800);
						{ let f = [(v22 as u64); 16]; core::ptr::copy(f[first(&v4)] as *const u8, (v163 as u64) as *mut u8, 64); }
						return ;
					} else {
						break 'b20;
					}
				} else {
					break 'b20;
				}
			}
			(((v22 as u64)) as *mut u32).write_unaligned(1u32);
			v168 = (cx.fp as u64 + 7940);
			v169 = (cx.fp as u64 + 160);
			v170 = (((v169 as u64)) as *const u32).read_unaligned();
			(((v168 as u64)) as *mut u32).write_unaligned(v170);
			v172 = (cx.fp as u64 + 7984);
			v173 = (((v61 as u64)) as *const u64).read_unaligned();
			(((v172 as u64)) as *mut u64).write_unaligned(v173);
			v175 = (cx.fp as u64 + 12800);
			{ let f = [(v22 as u64); 16]; core::ptr::copy(f[first(&v4)] as *const u8, (v175 as u64) as *mut u8, 64); }
			return ;
		}
	}
}

/// `k0_pass_stmts_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b89d8a4fb3d4a10(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v26: u32;
	let mut v27: R<2>;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v32: u32;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v38: u32;
	let mut v40: R<1>;
	let mut v45: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v47: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v70: R<1>;
	'b4: {
		v4 = k;
		v14 = (l64(a0)[first(&v4)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = (l64(a3)[first(&v4)] as u64);
		v20 = eq64(a3, splat64(v18 as u64));
		v21 = bic_r(v4, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			v26 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v27 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v4, a0, splat(v26 as u32));
			v28 = (((a2 as u64)) as *const u64).read_unaligned();
			v30 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v4, a0, splat(((v28 as u32)) as u32));
			v32 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v33 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v4, a0, splat(v32 as u32));
			v35 = lda_u64(add64(v30, splat64(328u64 as u64)), v4);
			v36 = lo::<1, 2>(v35);
			(v42, v43, v44) = (v4, splat(0u32 as u32), splat(0u32 as u32));
			'l3: loop {
				'b9: {
					v45 = any(&v42);
					if v45 {
						v55 = clt_r(v43, v36);
						v56 = and_r(v42, v55);
						v57 = any(&v56);
						if v57 {
							v64 = lda_u32(add64(v27, cat_w(add_r(splat(400u32 as u32), mul_r(splat(4u32 as u32), v43)), R([vdupq_n_u32(0); 1]))), v56);
							v66 = bsl_r(v56, add_r(v44, v64), v44);
							if v57 {
								v70 = bsl_r(v56, add_r(v43, splat(1u32 as u32)), v43);
								(v42, v43, v44) = (v56, v70, v66);
								continue 'l3;
							} else {
								v47 = v66;
								break 'b9;
							}
						} else {
							v47 = v44;
							break 'b9;
						}
					} else {
						v47 = v44;
						break 'b9;
					}
				}
				sta_u32(add64(v27, cat_w(add_r(splat(400u32 as u32), mul_r(splat(4u32 as u32), v36)), R([vdupq_n_u32(0); 1]))), v4, v47);
				v40 = v36;
				break 'b4;
			}
		} else {
			v38 = if2ce2962022f8ecf(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v14, a1, a2, v18, a4, a5);
			v40 = splat(v38 as u32);
			break 'b4;
		}
	}
	return v40;
}

/// `wv_run_walk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ba9d96907064863(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: bool, a4: u64, a5: R<1>, a6: u32) -> R<1> {
	let mut v4: R<1>;
	let mut v13: u32;
	let mut v35: i32;
	let mut v36: bool;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v69: R<1>;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v54: u64;
	let mut v55: u32;
	let mut v56: R<1>;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v64: u32;
	let mut v67: u32;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v80: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v145: bool;
	let mut v132: R<1>;
	let mut v181: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v147: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: u32;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v204: R<1>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v210: R<1>;
	let mut v215: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v234: bool;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v224: R<1>;
	let mut v248: R<1>;
	let mut v250: R<2>;
	let mut v251: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v266: R<2>;
	let mut v268: R<2>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<2>;
	let mut v274: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v290: R<2>;
	let mut v293: R<1>;
	let mut v296: R<1>;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: bool;
	let mut v323: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v304: R<1>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	'b3: {
		v4 = k;
		v13 = 0u32;
		v35 = 0i32;
		v36 = false;
		v38 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v40 = (((a0.wrapping_add(224u64) as u64)) as *const u64).read_unaligned();
		v42 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v44 = (((a0.wrapping_add(248u64) as u64)) as *const u32).read_unaligned();
		v46 = (((v38.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
		if ((v46 == 0u32)) {
			v69 = splat(a6 as u32);
			break 'b3;
		} else {
			v50 = a0.wrapping_add(208u64);
			v51 = (cx.fp as u64 + 18944);
			{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v4)] as *const u8, (v51 as u64) as *mut u8, 48); }
			v53 = (((v51 as u64)) as *const u64).read_unaligned();
			v54 = (cx.fp as u64 + 18968);
			v55 = (((v54 as u64)) as *const u32).read_unaligned();
			v56 = add_r(splat(v55 as u32), a2);
			v60 = ld_u32((0u64.wrapping_add((v53 as u64))) as *const u8, ix_on(v4, v56), 4);
			v61 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v4, a0, v60);
			v62 = i974d3c2388322481(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v4, v42, a1);
			v64 = 328u32.wrapping_add(4u32.wrapping_mul(v46));
			v67 = (((v40.wrapping_add(((v64 as u64))) as u64)) as *const u32).read_unaligned();
			(v71, v72, v73, v74, v75, v76, v77) = (v4, splat(0u32 as u32), splat(4294967295u32 as u32), splat(v13 as u32), splat(v13 as u32), splat(v13 as u32), splat(v13 as u32));
			'l4: loop {
				'b9: {
					v78 = any(&v71);
					if v78 {
						v87 = clt_r(v72, splat(v67 as u32));
						v90 = and_r(v87, ceq_r(v73, splat(4294967295u32 as u32)));
						v91 = and_r(v71, v90);
						v92 = any(&v91);
						if v92 {
							'b14: {
								v95 = bsl_r(v91, splat(v64 as u32), v74);
								v96 = add_r(v95, splat(4u32 as u32));
								v97 = mul_r(splat(5u32 as u32), v72);
								v100 = add_r(v96, mul_r(splat(4u32 as u32), add_r(v97, splat(0u32 as u32))));
								v103 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v91, v100), 1);
								v104 = bsl_r(v91, v103, v75);
								v105 = ceq_r(v104, a2);
								v106 = v105;
								v107 = and_r(v91, v106);
								v108 = any(&v107);
								if v108 {
									v111 = bsl_r(v107, splat(v64 as u32), v76);
									v112 = add_r(v111, splat(4u32 as u32));
									v115 = add_r(v112, mul_r(splat(4u32 as u32), add_r(v97, splat(1u32 as u32))));
									v118 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v107, v115), 1);
									v119 = bsl_r(v107, v118, v77);
									v121 = bsl_r(v107, ceq_r(v119, v62), v105);
									(v124, v125, v126) = (v121, v111, v119);
									break 'b14;
								} else {
									(v124, v125, v126) = (v105, v76, v77);
									break 'b14;
								}
							}
							v127 = v124;
							v128 = and_r(v91, v127);
							v129 = bsl_r(v128, v72, v73);
							if v92 {
								v132 = bsl_r(v91, add_r(v72, splat(1u32 as u32)), v72);
								(v71, v72, v73, v74, v75, v76, v77) = (v91, v132, v129, v95, v104, v125, v126);
								continue 'l4;
							} else {
								v80 = v129;
								break 'b9;
							}
						} else {
							v80 = v73;
							break 'b9;
						}
					} else {
						v80 = v73;
						break 'b9;
					}
				}
				v82 = ceq_r(v80, splat(4294967295u32 as u32));
				v83 = and_r(v4, v82);
				v84 = bic_r(v4, v83);
				v85 = any(&v84);
				if v85 {
					v137 = eor_r(splat(2654435769u32 as u32), orr_r(a2, R(core::array::from_fn(|r| vshlq_u32(v62.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
					(v140, v141, v142, v143, v144) = (v84, splat(0u32 as u32), splat(v13 as u32), v137, splat(v13 as u32));
					'l15: loop {
						'b22: {
							v145 = any(&v140);
							if v145 {
								v181 = add_r(a1, splat(8u32 as u32));
								v184 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, ix_on(v140, v181), 1);
								v185 = bsl_r(v140, v184, v142);
								v187 = clt_r(v141, v185);
								v188 = and_r(v140, v187);
								v189 = any(&v188);
								if v189 {
									'b26: {
										v195 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v62.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v141.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
										v196 = and_r(v188, v195);
										v197 = any(&v196);
										if v197 {
											v204 = bsl_r(v196, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v141)))), v144);
											v205 = i9a4b3c1aab97cccd(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v196, a0, v204);
											v206 = v205;
											v210 = bsl_r(v196, mul_r(eor_r(v143, (lo::<1, 2>(v206))), splat(2246822519u32 as u32)), v143);
											v215 = bsl_r(v196, mul_r(eor_r(v210, (lo::<1, 2>(shr64(v206, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v143);
											(v218, v219) = (v215, v204);
											break 'b26;
										} else {
											(v218, v219) = (v143, v144);
											break 'b26;
										}
									}
									v220 = bic_r(v188, v83);
									v221 = any(&v220);
									if v221 {
										v224 = bsl_r(v220, add_r(v141, splat(1u32 as u32)), v141);
										(v140, v141, v142, v143, v144) = (v220, v224, v185, v218, v219);
										continue 'l15;
									} else {
										v147 = v218;
										break 'b22;
									}
								} else {
									v147 = v143;
									break 'b22;
								}
							} else {
								v147 = v143;
								break 'b22;
							}
						}
						v149 = eor_r(v147, R(core::array::from_fn(|r| vshlq_u32(v147.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
						v151 = lda_u32(add64(v61, splat64(344u64 as u64)), v84);
						v152 = sub_r(v151, splat(1u32 as u32));
						v153 = v64.wrapping_add(4u32);
						v154 = mul_r(splat(5u32 as u32), v80);
						v157 = add_r(splat(v153 as u32), mul_r(splat(4u32 as u32), add_r(v154, splat(4u32 as u32))));
						v160 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v84, v157), 1);
						v163 = add_r(splat(v153 as u32), mul_r(splat(4u32 as u32), add_r(v154, splat(3u32 as u32))));
						v166 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v84, v163), 1);
						v169 = add_r(splat(v153 as u32), mul_r(splat(4u32 as u32), add_r(v154, splat(2u32 as u32))));
						v172 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v84, v169), 1);
						v176 = add_r(v166, mul_r(splat(4u32 as u32), and_r(v149, sub_r(v172, splat(1u32 as u32)))));
						v179 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v84, v176), 1);
						(v227, v228, v229, v230, v231, v232, v233) = (v84, v179, splat(v35 as u32), v83, splat(if v36 { u32::MAX } else { 0 }), splat(a6 as u32), splat(a6 as u32));
						'l25: loop {
							'b33: {
								v234 = any(&v227);
								if v234 {
									v243 = cne_r(v228, splat(0u32 as u32));
									v244 = and_r(v227, v243);
									v245 = any(&v244);
									if v245 {
										'b38: {
											v248 = sub_r(v228, splat(1u32 as u32));
											v250 = lda_u64(add64(v61, splat64(600u64 as u64)), v244);
											v251 = mul_r(splat(4u32 as u32), v248);
											v256 = lda_u32(add64(v61, add64(v250, cat_w(v251, R([vdupq_n_u32(0); 1])))), v244);
											v257 = bsl_r(v244, v256, v229);
											v259 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v257.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v260 = and_r(v244, v259);
											v261 = bic_r(v244, v260);
											v262 = bic_r(v261, v230);
											v263 = any(&v262);
											if v263 {
												'b39: {
													v266 = fla(cx.fp as u64 + 13312, 48);
													cpy(at((cx.fp as u64 + 13312), iota(0), 48), [(v50 as u64); 16], &v262, 48);
													v268 = fla(cx.fp as u64 + 13356, 48);
													v269 = ld_u32(((cx.fp as u64 + 13356)) as *const u8, iota(0), 48);
													v270 = ceq_r(v269, splat(4u32 as u32));
													v271 = v270;
													v272 = and_r(v262, v271);
													v273 = fla(cx.fp as u64 + 13348, 48);
													v274 = ld_u32(((cx.fp as u64 + 13348)) as *const u8, iota(0), 48);
													v277 = bsl_r(v262, and_r(v270, ceq_r(v274, splat(1u32 as u32))), v231);
													v278 = v277;
													v279 = and_r(v262, v278);
													v280 = any(&v279);
													if v280 {
														v290 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v279, v61, v248, v152);
														v293 = bsl_r(v279, ge64s(v290, splat64(((v44 as i64)) as u64)), v277);
														v296 = v293;
														break 'b39;
													} else {
														v296 = v277;
														break 'b39;
													}
												}
												v297 = v296;
												v298 = and_r(v262, v297);
												v299 = orr_r(v260, v298);
												v300 = bic_r(v262, v299);
												v301 = bic_r(v300, v230);
												v302 = any(&v301);
												if v302 {
													v304 = i824f5b25552a64f0(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v301, splat64(a0 as u64), a1, v61, v248);
													v306 = ceq_r(v304, R([vdupq_n_u32(0); 1]));
													v307 = and_r(v301, v306);
													v308 = orr_r(v299, v307);
													v309 = bic_r(v301, v308);
													v310 = bic_r(v309, v230);
													v311 = any(&v310);
													if v311 {
														v315 = i3724d8d9283eb567(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v310, splat64(a0 as u64), a1, orr_r(v248, splat(2147483648u32 as u32)), splat((1i64 as i32) as u32), splat64(a4 as u64), a5, v232);
														v316 = bsl_r(v310, v315, v232);
														if a3 {
															v319 = bsl_r(v310, v315, v233);
															v320 = orr_r(v230, v310);
															(v283, v284, v285, v286) = (v320, v277, v316, v319);
															break 'b38;
														} else {
															(v283, v284, v285, v286) = (v230, v277, v316, v233);
															break 'b38;
														}
													} else {
														(v283, v284, v285, v286) = (v230, v277, v232, v233);
														break 'b38;
													}
												} else {
													(v283, v284, v285, v286) = (v230, v277, v232, v233);
													break 'b38;
												}
											} else {
												(v283, v284, v285, v286) = (v230, v231, v232, v233);
												break 'b38;
											}
										}
										v287 = bic_r(v244, v283);
										v288 = any(&v287);
										if v288 {
											v323 = add_r(v160, v251);
											v326 = ld_u32((0u64.wrapping_add((v40 as u64))) as *const u8, ix_on(v287, v323), 1);
											v327 = bsl_r(v287, v326, v228);
											(v227, v228, v229, v230, v231, v232, v233) = (v287, v327, v257, v283, v284, v285, v286);
											continue 'l25;
										} else {
											(v236, v237, v238) = (v283, v285, v286);
											break 'b33;
										}
									} else {
										(v236, v237, v238) = (v230, v232, v233);
										break 'b33;
									}
								} else {
									(v236, v237, v238) = (v230, v232, v233);
									break 'b33;
								}
							}
							v239 = bic_r(v84, v236);
							v240 = bsl_r(v239, v237, v238);
							v69 = v240;
							break 'b3;
						}
					}
				} else {
					v69 = splat(a6 as u32);
					break 'b3;
				}
			}
		}
	}
	return v69;
}

/// `wave_gate_gate_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5bb02ddd318be0fc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v101: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v138: R<1>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v148: R<1>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	v6 = k;
	v36 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v56 = cne_r(a27, splat(0u32 as u32));
		v57 = and_r(v6, v56);
		v58 = bic_r(v6, v57);
		v59 = any(&v58);
		if v59 {
			'b9: {
				v63 = lda_u32(a3, v58);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = any(&v66);
				if v67 {
					v70 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v66, 176);
					v72 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(v72, v75, splat(0u32 as u32));
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v86 = any(&v82);
					if v86 {
						v91 = lda_u32(add64(a3, splat64(8u64 as u64)), v82);
						v93 = clt_r(v83, v91);
						v94 = and_r(v82, v93);
						v95 = any(&v94);
						if v95 {
							'b17: {
								v101 = mul_r(v83, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v104 = add64(splat64(a4 as u64), v103);
								v105 = add64(splat64(a5 as u64), v103);
								v106 = lda_u32(a3, v94);
								v111 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(32u32 as u32), v106), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v94);
								v112 = cne_r(v111, splat(0u32 as u32));
								v113 = v112;
								v114 = and_r(v94, v113);
								v115 = any(&v114);
								if v115 {
									v119 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v114, v101), 4);
									v120 = cne_r(v119, splat(0u32 as u32));
									v121 = v120;
									v122 = bic_r(v114, v121);
									v124 = ld_u32(base_on(&v122, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v122, v101), 4);
									v127 = bsl_r(v114, orr_r(v120, cne_r(v124, splat(0u32 as u32))), v84);
									v129 = bsl_r(v114, ceq_r(v127, R([vdupq_n_u32(0); 1])), v112);
									(v132, v133) = (v129, v127);
									break 'b17;
								} else {
									(v132, v133) = (v112, v84);
									break 'b17;
								}
							}
							'b20: {
								v134 = v132;
								v135 = and_r(v94, v134);
								v136 = any(&v135);
								if v136 {
									v138 = lda_u32(a3, v135);
									v142 = add64(v104, mul64(cat_w(add_r(splat(160u32 as u32), v138), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v143 = lda_u32(v142, v135);
									sta_u32(v142, v135, add_r(v143, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v148 = bic_r(v94, v134);
								if v136 {
									v150 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v135, 176);
									v152 = bsl_r(v135, splat(1u32 as u32), v85);
									v155 = v152;
									break 'b23;
								} else {
									v155 = v85;
									break 'b23;
								}
							}
							v156 = bsl_r(v148, splat(0u32 as u32), v155);
							v157 = (l64(v104)[first(&v94)] as u64);
							v158 = (words1(v156)[first(&v94)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
							v160 = bic_r(v94, v57);
							v161 = any(&v160);
							if v161 {
								v164 = bsl_r(v160, add_r(v83, splat(1u32 as u32)), v83);
								(v82, v83, v84, v85) = (v160, v164, v133, v156);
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
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		ib2860d13266d6f98(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `replace_rows_replace`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5bcb57a0312ca6ee(cx: Cx) {
	let mut v8: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u32;
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v57: u32;
	let mut v61: u32;
	let mut v66: u32;
	let mut v71: u32;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v94: u32;
	let mut v75: u32;
	let mut v80: u32;
	let mut v98: u32;
	let mut v102: u64;
	let mut v105: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v119: u64;
	let mut v124: u32;
	let mut v125: bool;
	let mut v139: R<1>;
	let mut v136: u32;
	let mut v137: bool;
	let mut v130: u32;
	let mut v131: bool;
	let mut v140: bool;
	let mut v148: R<1>;
	let mut v144: u32;
	let mut v146: R<1>;
	let mut v160: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v168: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v172: u64;
	let mut v174: u64;
	let mut v176: u64;
	let mut v177: u32;
	let mut v178: u64;
	let mut v179: u32;
	let mut v156: u32;
	let mut v150: i32;
	let mut v152: R<1>;
	let mut v192: u32;
	let mut v184: u32;
	let mut v186: u32;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: u32;
	let mut v193: u64;
	let mut v194: u32;
	let mut v195: bool;
	let mut v201: bool;
	let mut v198: u32;
	let mut v199: bool;
	let mut v203: bool;
	let mut v206: bool;
	let mut v208: R<1>;
	let mut v211: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v224: u64;
	let mut v225: u32;
	let mut v226: u32;
	let mut v227: R<1>;
	let mut v229: R<1>;
	let mut v239: bool;
	let mut v233: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v241: R<1>;
	let mut v253: u64;
	let mut v254: u32;
	let mut v255: u64;
	let mut v256: u32;
	let mut v257: R<1>;
	let mut v259: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: u32;
	let mut v245: bool;
	let mut v263: R<1>;
	let mut v266: u32;
	let mut v273: u32;
	let mut v268: u32;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v312: u64;
	let mut v313: u32;
	let mut v282: R<2>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v319: u32;
	let mut v320: u32;
	let mut v287: bool;
	let mut v323: u32;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: u32;
	let mut v543: R<1>;
	let mut v544: u32;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: u32;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v330: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: bool;
	let mut v561: bool;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v289: R<1>;
	let mut v290: u32;
	let mut v338: u64;
	let mut v339: u32;
	let mut v340: u32;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v345: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v566: bool;
	let mut v309: R<1>;
	let mut v346: R<1>;
	let mut v347: R<2>;
	let mut v569: R<1>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: bool;
	let mut v349: R<2>;
	let mut v354: R<1>;
	let mut v355: u32;
	let mut v356: R<1>;
	let mut v352: R<2>;
	let mut v398: R<1>;
	let mut v399: u32;
	let mut v400: R<1>;
	let mut v577: u64;
	let mut v578: u32;
	let mut v579: u64;
	let mut v580: u32;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v585: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v363: R<1>;
	let mut v365: R<1>;
	let mut v367: R<1>;
	let mut v368: u32;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v407: R<1>;
	let mut v409: R<1>;
	let mut v411: R<1>;
	let mut v412: u32;
	let mut v586: R<1>;
	let mut v587: R<2>;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v590: u32;
	let mut v372: R<1>;
	let mut v374: R<2>;
	let mut v377: R<2>;
	let mut v378: R<1>;
	let mut v379: u32;
	let mut v381: R<2>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v418: R<1>;
	let mut v419: bool;
	let mut v593: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v392: R<1>;
	let mut v395: R<1>;
	let mut v396: bool;
	let mut v423: R<2>;
	let mut v424: R<1>;
	let mut v597: R<1>;
	let mut v598: u32;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v669: R<2>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v657: R<1>;
	let mut v525: u64;
	let mut v526: u32;
	let mut v527: u32;
	let mut v528: u32;
	let mut v529: R<1>;
	let mut v531: R<1>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v614: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v623: R<1>;
	let mut v624: R<2>;
	let mut v627: R<2>;
	let mut v628: R<1>;
	let mut v629: u32;
	let mut v631: R<2>;
	let mut v672: R<1>;
	let mut v673: u32;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v662: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: bool;
	let mut v534: R<2>;
	let mut v535: R<1>;
	let mut v536: u32;
	let mut v537: u32;
	let mut v538: u32;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v437: R<1>;
	let mut v439: R<1>;
	let mut v449: R<1>;
	let mut v450: u32;
	let mut v451: R<1>;
	let mut v636: u32;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v689: R<1>;
	let mut v694: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: bool;
	let mut v840: u64;
	let mut v841: u32;
	let mut v842: u64;
	let mut v843: u32;
	let mut v844: u32;
	let mut v845: R<1>;
	let mut v847: R<1>;
	let mut v452: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v457: R<1>;
	let mut v459: R<1>;
	let mut v461: R<1>;
	let mut v462: u32;
	let mut v703: u32;
	let mut v713: R<2>;
	let mut v714: R<1>;
	let mut v850: R<2>;
	let mut v851: R<1>;
	let mut v852: u32;
	let mut v854: u32;
	let mut v466: R<2>;
	let mut v467: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v474: R<2>;
	let mut v475: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v506: u32;
	let mut v481: R<2>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v490: R<2>;
	let mut v494: u32;
	let mut v857: u32;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v497: u32;
	let mut v498: u32;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v728: R<1>;
	let mut v730: R<1>;
	let mut v732: R<1>;
	let mut v733: bool;
	let mut v501: u64;
	let mut v502: u32;
	let mut v504: u32;
	let mut v746: R<1>;
	let mut v747: u32;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v517: u32;
	let mut v750: R<1>;
	let mut v751: R<1>;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v763: R<1>;
	let mut v768: R<1>;
	let mut v769: R<2>;
	let mut v770: R<1>;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v774: R<1>;
	let mut v778: R<2>;
	let mut v779: R<1>;
	let mut v780: R<1>;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v821: u32;
	let mut v796: R<2>;
	let mut v800: R<1>;
	let mut v801: R<1>;
	let mut v805: R<2>;
	let mut v809: u32;
	let mut v785: u32;
	let mut v742: R<2>;
	let mut v743: R<2>;
	let mut v812: u32;
	let mut v813: u32;
	let mut v816: u64;
	let mut v817: u32;
	let mut v819: u32;
	let mut v832: u32;
	'b5: {
		v8 = R([vdupq_n_u32(u32::MAX); 1]);
		v9 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(3) as u64);
		v13 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v41 = (cx.tg as u64 + 0);
		v42 = (cx.tg as u64 + 272);
		v43 = 0u32;
		v51 = (((v12.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v53 = (((v12.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v54 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((v36 != 0)) {
			v57 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v61 = (((v36.wrapping_add((((v37 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v57 >= v61)) {
				return;
			} else {
				v66 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v71 = (((v36.wrapping_add((((v37.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v66 >= v71)) {
					return;
				} else {
					v75 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v80 = (((v36.wrapping_add((((v37.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v75 >= v80)) {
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
	v85 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v86 = iota(cx.lid0);
	v87 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v88 = (cx.fp as u64 + 16896);
	v89 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v8, v9, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35);
	v91 = (cx.fp as u64 + 47616);
	{ let f = [(v91 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v89 as u64) as *mut u8, 176); }
	{ let f = [(v89 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v88 as u64) as *mut u8, 176); }
	v94 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v8, v14, v12, v85);
	if ((v94 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v98 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v8, v14, v12, v94);
			v102 = v10.wrapping_add((((v94.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v105 = v11.wrapping_add(((v94.wrapping_mul(v53) as u64)));
			v111 = ((v94.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v112 = v13.wrapping_add(v111);
			v113 = v14.wrapping_add(v111);
			v114 = v85.wrapping_sub(v98);
			v116 = ceq_r(v86, splat(0u32 as u32));
			v117 = any(&v116);
			if v117 {
				'b17: {
					v119 = v41.wrapping_add(0u64);
					v124 = (((v112.wrapping_add((((0u32.wrapping_add(v54) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v125 = (v114 >= v124);
					if v125 {
						v139 = splat(if v125 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v136 = (((v113.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v137 = (v136 != 0u32);
							if v137 {
								v148 = splat(if v137 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v144 = (((v113.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v146 = bsl_r(v116, splat(if ((v144 != 0u32)) { u32::MAX } else { 0 }), splat(if v137 { u32::MAX } else { 0 }));
								v148 = v146;
								break 'b24;
							}
						}
						v150 = (words1(and_r(v148, splat(1)))[first(&v116)] as i32);
						v152 = bsl_r(v116, splat(if ((v150 != 0)) { u32::MAX } else { 0 }), splat(if v125 { u32::MAX } else { 0 }));
						v139 = v152;
						break 'b17;
					}
				}
				'b27: {
					v140 = (words1(v139)[first(&v116)] != 0);
					if v140 {
						v156 = 1u32;
						break 'b27;
					} else {
						v156 = 0u32;
						break 'b27;
					}
				}
				(((v119 as u64)) as *mut u32).write_unaligned(v156);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v130 = (((v41.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v131 = (v130 != 0u32);
		if v131 {
			return;
		} else {
			'b28: {
				v160 = (cx.fp as u64 + 29184);
				{ let f = [(v105 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v160 as u64) as *mut u8, 32); }
				v163 = (((v102.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v164 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v8, v88, v163);
				v165 = (cx.fp as u64 + 29192);
				v166 = (((v165 as u64)) as *const u64).read_unaligned();
				v168 = v164.wrapping_add(((v166 as u64)));
				v170 = (((v102.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v171 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v8, v88, v170);
				v172 = (cx.fp as u64 + 30720);
				{ let f = [(v88 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v172 as u64) as *mut u8, 176); }
				v174 = (cx.fp as u64 + 36352);
				{ let f = [(v160 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v174 as u64) as *mut u8, 32); }
				v176 = (((v174 as u64)) as *const u64).read_unaligned();
				v177 = (v176 as u32);
				v178 = (cx.fp as u64 + 36380);
				v179 = (((v178 as u64)) as *const u32).read_unaligned();
				if ((v179 != 0u32)) {
					v192 = 0u32;
					break 'b28;
				} else {
					v184 = (((v168.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
					v186 = (((v168.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
					v188 = splat(if ((v184 < v186)) { u32::MAX } else { 0 });
					v189 = bic_r(v8, v188);
					v190 = if any(&v189) { v186 } else { v184 };
					v192 = v190;
					break 'b28;
				}
			}
			'b31: {
				v193 = (cx.fp as u64 + 36376);
				v194 = (((v193 as u64)) as *const u32).read_unaligned();
				v195 = (v194 != 0u32);
				if v195 {
					v201 = v195;
					break 'b31;
				} else {
					v198 = (((v178 as u64)) as *const u32).read_unaligned();
					v199 = (v198 != 0u32);
					v201 = v199;
					break 'b31;
				}
			}
			'b34: {
				if v201 {
					v203 = (v177 != 4294967295u32);
					v206 = v203;
					break 'b34;
				} else {
					v206 = v201;
					break 'b34;
				}
			}
			'b37: {
				if v206 {
					v208 = i300307f5d034b2ba(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v8, v172, v177);
					v211 = v208;
					break 'b37;
				} else {
					v211 = splat(0u32 as u32);
					break 'b37;
				}
			}
			(v213, v214, v215) = (v8, v86, splat(0u32 as u32));
			'l38: loop {
				'b43: {
					v216 = any(&v213);
					if v216 {
						v219 = clt_r(v214, v211);
						v220 = and_r(v213, v219);
						v221 = any(&v220);
						if v221 {
							v224 = (cx.fp as u64 + 36368);
							v225 = (((v224 as u64)) as *const u32).read_unaligned();
							v226 = (((v178 as u64)) as *const u32).read_unaligned();
							v227 = ie737ec36f2ae0fa2(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v220, splat64(v172 as u64), v177, v214, splat64(v168 as u64), v225, v226, splat64(0u64 as u64), splat(0u32 as u32));
							v229 = bsl_r(v220, add_r(v215, v227), v215);
							if v221 {
								v233 = bsl_r(v220, add_r(v214, splat(v87 as u32)), v214);
								(v213, v214, v215) = (v220, v233, v229);
								continue 'l38;
							} else {
								(v236, v237, v238) = (v8, v86, v229);
								break 'b43;
							}
						} else {
							(v236, v237, v238) = (v8, v86, v215);
							break 'b43;
						}
					} else {
						(v236, v237, v238) = (v8, v86, v215);
						break 'b43;
					}
				}
				'l43: loop {
					'b50: {
						v239 = any(&v236);
						if v239 {
							v248 = clt_r(v237, splat(v192 as u32));
							v249 = and_r(v236, v248);
							v250 = any(&v249);
							if v250 {
								v253 = (cx.fp as u64 + 36368);
								v254 = (((v253 as u64)) as *const u32).read_unaligned();
								v255 = (cx.fp as u64 + 36372);
								v256 = (((v255 as u64)) as *const u32).read_unaligned();
								v257 = ic28576804636b923(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v249, splat64(v172 as u64), v177, splat64(v168 as u64), v237, v254, v256, splat64(0u64 as u64), splat(0u32 as u32));
								v259 = bsl_r(v249, add_r(v238, v257), v238);
								if v250 {
									v263 = bsl_r(v249, add_r(v237, splat(v87 as u32)), v237);
									(v236, v237, v238) = (v249, v263, v259);
									continue 'l43;
								} else {
									v241 = v259;
									break 'b50;
								}
							} else {
								v241 = v238;
								break 'b50;
							}
						} else {
							v241 = v238;
							break 'b50;
						}
					}
					'b55: {
						v242 = and_r(v86, splat(15));
						v243 = R(core::array::from_fn(|r| vshlq_u32(v86.0[r], vdupq_n_s32(-4))));
						v244 = v87.checked_div(16u32).unwrap_or(0);
						v245 = (v244 <= 1u32);
						if v245 {
							v266 = { let v = words1(v241); let b = bits(&v8); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v273 = v266;
							break 'b55;
						} else {
							'b60: {
								v268 = { let v = words1(v241); let b = bits(&v8); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v270 = ceq_r(v242, splat(0u32 as u32));
								v271 = any(&v270);
								if v271 {
									{ let i = words1(v243); stj_u32(v270, splat(v268 as u32), |j| ((0u64.wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									break 'b60;
								} else {
									break 'b60;
								}
							}
							v282 = fla(cx.fp as u64 + 44544, 4);
							{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 44544)) as *mut u32).add(16 * r), v.0[r]); } }
							(v285, v286) = (v8, v242);
							'l62: loop {
								'b71: {
									v287 = any(&v285);
									if v287 {
										v294 = clt_r(v286, splat(v244 as u32));
										v295 = and_r(v285, v294);
										v296 = any(&v295);
										if v296 {
											v302 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, ix_on(v295, v286), 4);
											v303 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(16 * r))));
											{ let i = words1(iota(0)); stj_u32(v295, add_r(v303, v302), |j| (((cx.fp as u64 + 44544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v296 {
												v309 = bsl_r(v295, add_r(v286, splat(16u32 as u32)), v286);
												(v285, v286) = (v295, v309);
												continue 'l62;
											} else {
												break 'b71;
											}
										} else {
											break 'b71;
										}
									} else {
										break 'b71;
									}
								}
								v289 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(16 * r))));
								v290 = { let v = words1(v289); let b = bits(&v8); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v273 = v290;
								break 'b55;
							}
						}
					}
					'b61: {
						if v117 {
							v312 = v42.wrapping_add(0u64);
							v313 = i36243830e70f18a2(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v116, v171, v273);
							(((v312 as u64)) as *mut u32).write_unaligned(v313);
							break 'b61;
						} else {
							break 'b61;
						}
					}
					'b68: {
						v319 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v320 = (words1(v211)[first(&v8)] as u32);
						if ((0u32 < v320)) {
							(v323, v324, v325, v326, v327, v328, v329) = (0u32, splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), 0u32);
							'l67: loop {
								'b78: {
									v330 = add_r(splat(v323 as u32), v86);
									v332 = clt_r(v330, v211);
									v333 = bic_r(v8, v332);
									v334 = any(&v332);
									if v334 {
										v338 = (cx.fp as u64 + 36368);
										v339 = (((v338 as u64)) as *const u32).read_unaligned();
										v340 = (((v178 as u64)) as *const u32).read_unaligned();
										v341 = ie737ec36f2ae0fa2(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v332, splat64(v172 as u64), v177, v330, splat64(v168 as u64), v339, v340, splat64(0u64 as u64), splat(0u32 as u32));
										v342 = bsl_r(v332, v341, v324);
										v345 = v342;
										break 'b78;
									} else {
										v345 = v324;
										break 'b78;
									}
								}
								'b94: {
									v346 = bsl_r(v333, splat(0u32 as u32), v345);
									v347 = fla(cx.fp as u64 + 41216, 8);
									if v245 {
										v349 = fla(cx.fp as u64 + 44544, 4);
										{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 44544)) as *mut u32).add(16 * r), v.0[r]); } }
										(v354, v355, v356) = (v346, 1u32, v325);
										'l85: loop {
											v357 = { let v = words1(v354); let l = words1(splat(v355 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											v358 = iota(cx.lid0 % 32);
											v360 = cge_r(v358, splat(v355 as u32));
											v361 = bic_r(v8, v360);
											v363 = bsl_r(v361, v354, bsl_r(v360, v357, v356));
											v365 = cge_r(v242, splat(v355 as u32));
											v367 = bsl_r(v365, add_r(v354, v363), v354);
											v368 = v355.wrapping_shl(1u32 as u32);
											if ((v368 < 16u32)) {
												(v354, v355, v356) = (v367, v368, v363);
												continue 'l85;
											} else {
												v372 = { let v = words1(v367); let l = words1(splat(15u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
												{ let v: R<1> = v372; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 44544)) as *mut u32).add(16 * r), v.0[r]); } }
												v374 = fla(cx.fp as u64 + 44288, 8);
												{ let i = words1(iota(0)); stjf_u32(sub_r(v367, v346), |j| (((cx.fp as u64 + 44288)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v377 = fla(cx.fp as u64 + 44292, 8);
												v378 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(16 * r))));
												v379 = (((cx.fp as u64 + 44544).wrapping_add(first(&v8) as u64 * 4)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v379 as u32), |j| (((cx.fp as u64 + 44292)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v381 = fla(cx.fp as u64 + 45568, 8);
												cpyb((cx.fp as u64 + 45568), (cx.fp as u64 + 44288), &v8, 8);
												(v384, v385, v386, v387) = (v363, v326, v327, v328);
												break 'b94;
											}
										}
									} else {
										v352 = fla(cx.fp as u64 + 44544, 4);
										(v398, v399, v400) = (v346, 1u32, v326);
										'l86: loop {
											v401 = { let v = words1(v398); let l = words1(splat(v399 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											v402 = iota(cx.lid0 % 32);
											v404 = cge_r(v402, splat(v399 as u32));
											v405 = bic_r(v8, v404);
											v407 = bsl_r(v405, v398, bsl_r(v404, v401, v400));
											v409 = cge_r(v242, splat(v399 as u32));
											v411 = bsl_r(v409, add_r(v398, v407), v398);
											v412 = v399.wrapping_shl(1u32 as u32);
											if ((v412 < 16u32)) {
												(v398, v399, v400) = (v411, v412, v407);
												continue 'l86;
											} else {
												'b103: {
													{ let v: R<1> = v411; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 44544)) as *mut u32).add(16 * r), v.0[r]); } }
													v418 = ceq_r(v242, splat(15u32 as u32));
													v419 = any(&v418);
													if v419 {
														v423 = add64(splat64(v41 as u64), mul64(cat_w(v243, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v424 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(16 * r))));
														{ let i = words1(v243); stj_u32(v418, v424, |j| ((0u64.wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b103;
													} else {
														break 'b103;
													}
												}
												'b142: {
													if ((v244 <= 16u32)) {
														v432 = clt_r(v242, splat(v244 as u32));
														v433 = bic_r(v8, v432);
														v437 = ld_u32(base_on(&v432, 0u64.wrapping_add((v41 as u64))), ix_on(v432, v242), 4);
														v439 = bsl_r(v433, splat(0u32 as u32), bsl_r(v432, v437, v327));
														(v449, v450, v451) = (v439, 1u32, v328);
														'l120: loop {
															v452 = { let v = words1(v449); let l = words1(splat(v450 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															v454 = cge_r(v402, splat(v450 as u32));
															v455 = bic_r(v8, v454);
															v457 = bsl_r(v455, v449, bsl_r(v454, v452, v451));
															v459 = cge_r(v242, splat(v450 as u32));
															v461 = bsl_r(v459, add_r(v449, v457), v449);
															v462 = v450.wrapping_shl(1u32 as u32);
															if ((v462 < 16u32)) {
																(v449, v450, v451) = (v461, v462, v457);
																continue 'l120;
															} else {
																v466 = fla(cx.fp as u64 + 44288, 8);
																v467 = sub_r(v461, v439);
																v469 = { let v = words1(v467); let l = words1(and_r(v243, splat(15u32 as u32))); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v470 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(16 * r))));
																{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v469, v470), v346), |j| (((cx.fp as u64 + 44288)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v474 = fla(cx.fp as u64 + 44292, 8);
																v475 = { let v = words1(v461); let l = words1(splat(15u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stjf_u32(v475, |j| (((cx.fp as u64 + 44292)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																(v442, v443) = (v439, v457);
																break 'b142;
															}
														}
													} else {
														'b134: {
															if v117 {
																'b145: {
																	if v117 {
																		if ((0u32 < v244)) {
																			(v497, v498) = (0u32, 0u32);
																			'l150: loop {
																				v501 = v41.wrapping_add((((v497 as u64)).wrapping_mul(4u64)));
																				v502 = (((v501 as u64)) as *const u32).read_unaligned();
																				(((v501 as u64)) as *mut u32).write_unaligned(v498);
																				v504 = v498.wrapping_add(v502);
																				if v117 {
																					v517 = v497.wrapping_add(1u32);
																					if v117 {
																						if ((v517 < v244)) {
																							(v497, v498) = (v517, v504);
																							continue 'l150;
																						} else {
																							v506 = v504;
																							break 'b145;
																						}
																					} else {
																						v506 = v504;
																						break 'b145;
																					}
																				} else {
																					v506 = v504;
																					break 'b145;
																				}
																			}
																		} else {
																			v506 = 0u32;
																			break 'b145;
																		}
																	} else {
																		v506 = 0u32;
																		break 'b145;
																	}
																}
																(((v41.wrapping_add((((v244 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v506);
																break 'b134;
															} else {
																break 'b134;
															}
														}
														v481 = fla(cx.fp as u64 + 44288, 8);
														v485 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, v243, 4);
														v486 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v485, v486), v346), |j| (((cx.fp as u64 + 44288)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v490 = fla(cx.fp as u64 + 44292, 8);
														v494 = (((v41.wrapping_add((((v244 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stjf_u32(splat(v494 as u32), |j| (((cx.fp as u64 + 44292)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v442, v443) = (v327, v328);
														break 'b142;
													}
												}
												v445 = fla(cx.fp as u64 + 44288, 8);
												v446 = fla(cx.fp as u64 + 45568, 8);
												cpyb((cx.fp as u64 + 45568), (cx.fp as u64 + 44288), &v8, 8);
												(v384, v385, v386, v387) = (v325, v407, v442, v443);
												break 'b94;
											}
										}
									}
								}
								'b109: {
									v388 = fla(cx.fp as u64 + 45568, 8);
									v389 = fla(cx.fp as u64 + 41472, 8);
									cpyb((cx.fp as u64 + 41472), (cx.fp as u64 + 45568), &v8, 8);
									cpyb((cx.fp as u64 + 41216), (cx.fp as u64 + 41472), &v8, 8);
									v392 = cne_r(v346, splat(0u32 as u32));
									v395 = and_r(v392, splat(if ((v319 != 4294967295u32)) { u32::MAX } else { 0 }));
									v396 = any(&v395);
									if v396 {
										v525 = (cx.fp as u64 + 36368);
										v526 = (((v525 as u64)) as *const u32).read_unaligned();
										v527 = (((v178 as u64)) as *const u32).read_unaligned();
										v528 = v319.wrapping_add(v329);
										v529 = ld_u32(((cx.fp as u64 + 41216)) as *const u8, iota(0), 8);
										v531 = ie737ec36f2ae0fa2(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v395, splat64(v172 as u64), v177, v330, splat64(v168 as u64), v526, v527, splat64(v171 as u64), add_r(splat(v528 as u32), v529));
										break 'b109;
									} else {
										break 'b109;
									}
								}
								v534 = fla(cx.fp as u64 + 41220, 8);
								v535 = ld_u32(((cx.fp as u64 + 41220)) as *const u8, iota(0), 8);
								v536 = (((cx.fp as u64 + 41220).wrapping_add(first(&v8) as u64 * 8)) as *const u32).read_unaligned();
								v537 = v329.wrapping_add(v536);
								v538 = v323.wrapping_add(v87);
								if ((v538 < v320)) {
									(v323, v324, v325, v326, v327, v328, v329) = (v538, v346, v384, v385, v386, v387, v537);
									continue 'l67;
								} else {
									(v543, v544, v545, v546, v547, v548, v549, v550, v551, v552, v553, v554, v555, v556, v557, v558, v559, v560) = (v8, 0u32, splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), v537);
									break 'b68;
								}
							}
						} else {
							(v543, v544, v545, v546, v547, v548, v549, v550, v551, v552, v553, v554, v555, v556, v557, v558, v559, v560) = (v8, 0u32, splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), 0u32);
							break 'b68;
						}
					}
					'l68: loop {
						v561 = any(&v543);
						if v561 {
							v564 = splat(if ((v544 < v192)) { u32::MAX } else { 0 });
							v565 = and_r(v543, v564);
							v566 = any(&v565);
							if v566 {
								'b87: {
									v569 = add_r(splat(v544 as u32), v86);
									v571 = clt_r(v569, splat(v192 as u32));
									v572 = and_r(v565, v571);
									v573 = bic_r(v565, v571);
									v574 = any(&v572);
									if v574 {
										v577 = (cx.fp as u64 + 36368);
										v578 = (((v577 as u64)) as *const u32).read_unaligned();
										v579 = (cx.fp as u64 + 36372);
										v580 = (((v579 as u64)) as *const u32).read_unaligned();
										v581 = ic28576804636b923(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v572, splat64(v172 as u64), v177, splat64(v168 as u64), v569, v578, v580, splat64(0u64 as u64), splat(0u32 as u32));
										v582 = bsl_r(v572, v581, v545);
										v585 = v582;
										break 'b87;
									} else {
										v585 = v545;
										break 'b87;
									}
								}
								'b108: {
									v586 = bsl_r(v573, splat(0u32 as u32), v585);
									v587 = fla(cx.fp as u64 + 41216, 8);
									v588 = and_r(v86, splat(15));
									v589 = R(core::array::from_fn(|r| vshlq_u32(v86.0[r], vdupq_n_s32(-4))));
									v590 = v87.checked_div(16u32).unwrap_or(0);
									if ((v590 <= 1u32)) {
										'b105: {
											v593 = fla(cx.fp as u64 + 44544, 4);
											{ let i = words1(iota(0)); stj_u32(v565, splat(0u32 as u32), |j| (((cx.fp as u64 + 44544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v566 {
												(v597, v598, v599, v600) = (v586, 1u32, v546, v547);
												'l104: loop {
													v601 = { let v = words1(v597); let l = words1(splat(v598 as u32)); let b = bits(&v565); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v602 = iota(cx.lid0 % 32);
													v604 = cge_r(v602, splat(v598 as u32));
													v605 = and_r(v565, v604);
													v606 = bic_r(v565, v604);
													v608 = bsl_r(v606, v597, bsl_r(v605, v601, v599));
													v609 = bsl_r(v565, v608, v600);
													v611 = cge_r(v588, splat(v598 as u32));
													v612 = and_r(v565, v611);
													v614 = bsl_r(v612, add_r(v597, v609), v597);
													if v566 {
														v636 = v598.wrapping_shl(1u32 as u32);
														if v566 {
															if ((v636 < 16u32)) {
																(v597, v598, v599, v600) = (v614, v636, v608, v609);
																continue 'l104;
															} else {
																(v616, v617, v618) = (v614, v608, v609);
																break 'b105;
															}
														} else {
															(v616, v617, v618) = (v614, v608, v609);
															break 'b105;
														}
													} else {
														(v616, v617, v618) = (v614, v608, v609);
														break 'b105;
													}
												}
											} else {
												(v616, v617, v618) = (v586, v546, v547);
												break 'b105;
											}
										}
										v619 = bsl_r(v565, v616, v548);
										v620 = { let v = words1(v619); let l = words1(splat(15u32 as u32)); let b = bits(&v565); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										v621 = bsl_r(v565, v620, v549);
										{ let i = words1(iota(0)); stj_u32(v565, v621, |j| (((cx.fp as u64 + 44544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v623 = bsl_r(v565, v616, v550);
										v624 = fla(cx.fp as u64 + 44288, 8);
										{ let i = words1(iota(0)); stj_u32(v565, sub_r(v623, v586), |j| (((cx.fp as u64 + 44288)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v627 = fla(cx.fp as u64 + 44292, 8);
										v628 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(16 * r))));
										v629 = (((cx.fp as u64 + 44544).wrapping_add(first(&v565) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stj_u32(v565, splat(v629 as u32), |j| (((cx.fp as u64 + 44292)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v631 = fla(cx.fp as u64 + 45568, 8);
										cpyb((cx.fp as u64 + 45568), (cx.fp as u64 + 44288), &v565, 8);
										(v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655, v656, v657) = (v617, v618, v619, v621, v623, v551, v552, v553, v554, v555, v556, v557, v558, v559);
										break 'b108;
									} else {
										if v566 {
											'b115: {
												v669 = fla(cx.fp as u64 + 44544, 4);
												if v566 {
													(v672, v673, v674, v675) = (v586, 1u32, v551, v552);
													'l114: loop {
														v676 = { let v = words1(v672); let l = words1(splat(v673 as u32)); let b = bits(&v565); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
														v677 = iota(cx.lid0 % 32);
														v679 = cge_r(v677, splat(v673 as u32));
														v680 = and_r(v565, v679);
														v681 = bic_r(v565, v679);
														v683 = bsl_r(v681, v672, bsl_r(v680, v676, v674));
														v684 = bsl_r(v565, v683, v675);
														v686 = cge_r(v588, splat(v673 as u32));
														v687 = and_r(v565, v686);
														v689 = bsl_r(v687, add_r(v672, v684), v672);
														if v566 {
															v703 = v673.wrapping_shl(1u32 as u32);
															if v566 {
																if ((v703 < 16u32)) {
																	(v672, v673, v674, v675) = (v689, v703, v683, v684);
																	continue 'l114;
																} else {
																	(v691, v692, v693) = (v689, v683, v684);
																	break 'b115;
																}
															} else {
																(v691, v692, v693) = (v689, v683, v684);
																break 'b115;
															}
														} else {
															(v691, v692, v693) = (v689, v683, v684);
															break 'b115;
														}
													}
												} else {
													(v691, v692, v693) = (v586, v551, v552);
													break 'b115;
												}
											}
											'b139: {
												v694 = bsl_r(v565, v691, v553);
												{ let i = words1(iota(0)); stj_u32(v565, v694, |j| (((cx.fp as u64 + 44544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v697 = ceq_r(v588, splat(15u32 as u32));
												v698 = and_r(v565, v697);
												v699 = any(&v698);
												if v699 {
													v713 = add64(splat64(v41 as u64), mul64(cat_w(v589, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v714 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(16 * r))));
													{ let i = words1(v589); stj_u32(v698, v714, |j| ((0u64.wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b139;
												} else {
													break 'b139;
												}
											}
											'b166: {
												if ((v590 <= 16u32)) {
													'b158: {
														v722 = clt_r(v588, splat(v590 as u32));
														v723 = and_r(v565, v722);
														v724 = bic_r(v565, v722);
														v728 = ld_u32(base_on(&v723, 0u64.wrapping_add((v41 as u64))), ix_on(v723, v588), 4);
														v730 = bsl_r(v724, splat(0u32 as u32), bsl_r(v723, v728, v554));
														if v566 {
															(v746, v747, v748, v749) = (v730, 1u32, v555, v556);
															'l157: loop {
																v750 = { let v = words1(v746); let l = words1(splat(v747 as u32)); let b = bits(&v565); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																v751 = iota(cx.lid0 % 32);
																v753 = cge_r(v751, splat(v747 as u32));
																v754 = and_r(v565, v753);
																v755 = bic_r(v565, v753);
																v757 = bsl_r(v755, v746, bsl_r(v754, v750, v748));
																v758 = bsl_r(v565, v757, v749);
																v760 = cge_r(v588, splat(v747 as u32));
																v761 = and_r(v565, v760);
																v763 = bsl_r(v761, add_r(v746, v758), v746);
																if v566 {
																	v785 = v747.wrapping_shl(1u32 as u32);
																	if v566 {
																		if ((v785 < 16u32)) {
																			(v746, v747, v748, v749) = (v763, v785, v757, v758);
																			continue 'l157;
																		} else {
																			(v765, v766, v767) = (v763, v757, v758);
																			break 'b158;
																		}
																	} else {
																		(v765, v766, v767) = (v763, v757, v758);
																		break 'b158;
																	}
																} else {
																	(v765, v766, v767) = (v763, v757, v758);
																	break 'b158;
																}
															}
														} else {
															(v765, v766, v767) = (v730, v555, v556);
															break 'b158;
														}
													}
													v768 = bsl_r(v565, v765, v557);
													v769 = fla(cx.fp as u64 + 44288, 8);
													v770 = sub_r(v768, v730);
													v772 = { let v = words1(v770); let l = words1(and_r(v589, splat(15u32 as u32))); let b = bits(&v565); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
													v773 = bsl_r(v565, v772, v558);
													v774 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(16 * r))));
													{ let i = words1(iota(0)); stj_u32(v565, sub_r(add_r(v773, v774), v586), |j| (((cx.fp as u64 + 44288)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v778 = fla(cx.fp as u64 + 44292, 8);
													v779 = { let v = words1(v768); let l = words1(splat(15u32 as u32)); let b = bits(&v565); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
													v780 = bsl_r(v565, v779, v559);
													{ let i = words1(iota(0)); stj_u32(v565, v780, |j| (((cx.fp as u64 + 44292)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													(v735, v736, v737, v738, v739, v740) = (v730, v766, v767, v768, v773, v780);
													break 'b166;
												} else {
													'b161: {
														v732 = and_r(v565, v116);
														v733 = any(&v732);
														if v733 {
															'b169: {
																if v733 {
																	if ((0u32 < v590)) {
																		(v812, v813) = (0u32, 0u32);
																		'l174: loop {
																			v816 = v41.wrapping_add((((v812 as u64)).wrapping_mul(4u64)));
																			v817 = (((v816 as u64)) as *const u32).read_unaligned();
																			(((v816 as u64)) as *mut u32).write_unaligned(v813);
																			v819 = v813.wrapping_add(v817);
																			if v733 {
																				v832 = v812.wrapping_add(1u32);
																				if v733 {
																					if ((v832 < v590)) {
																						(v812, v813) = (v832, v819);
																						continue 'l174;
																					} else {
																						v821 = v819;
																						break 'b169;
																					}
																				} else {
																					v821 = v819;
																					break 'b169;
																				}
																			} else {
																				v821 = v819;
																				break 'b169;
																			}
																		}
																	} else {
																		v821 = 0u32;
																		break 'b169;
																	}
																} else {
																	v821 = 0u32;
																	break 'b169;
																}
															}
															(((v41.wrapping_add((((v590 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v821);
															break 'b161;
														} else {
															break 'b161;
														}
													}
													v796 = fla(cx.fp as u64 + 44288, 8);
													v800 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, ix_on(v565, v589), 4);
													v801 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(16 * r))));
													{ let i = words1(iota(0)); stj_u32(v565, sub_r(add_r(v800, v801), v586), |j| (((cx.fp as u64 + 44288)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v805 = fla(cx.fp as u64 + 44292, 8);
													v809 = (((v41.wrapping_add((((v590 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													{ let i = words1(iota(0)); stj_u32(v565, splat(v809 as u32), |j| (((cx.fp as u64 + 44292)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													(v735, v736, v737, v738, v739, v740) = (v554, v555, v556, v557, v558, v559);
													break 'b166;
												}
											}
											v742 = fla(cx.fp as u64 + 44288, 8);
											v743 = fla(cx.fp as u64 + 45568, 8);
											cpyb((cx.fp as u64 + 45568), (cx.fp as u64 + 44288), &v565, 8);
											(v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655, v656, v657) = (v546, v547, v548, v549, v550, v692, v693, v694, v735, v736, v737, v738, v739, v740);
											break 'b108;
										} else {
											(v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655, v656, v657) = (v546, v547, v548, v549, v550, v551, v552, v553, v554, v555, v556, v557, v558, v559);
											break 'b108;
										}
									}
								}
								'b129: {
									v658 = fla(cx.fp as u64 + 45568, 8);
									v659 = fla(cx.fp as u64 + 41472, 8);
									cpyb((cx.fp as u64 + 41472), (cx.fp as u64 + 45568), &v565, 8);
									cpyb((cx.fp as u64 + 41216), (cx.fp as u64 + 41472), &v565, 8);
									v662 = cne_r(v586, splat(0u32 as u32));
									v665 = and_r(v662, splat(if ((v319 != 4294967295u32)) { u32::MAX } else { 0 }));
									v666 = and_r(v565, v665);
									v667 = any(&v666);
									if v667 {
										v840 = (cx.fp as u64 + 36368);
										v841 = (((v840 as u64)) as *const u32).read_unaligned();
										v842 = (cx.fp as u64 + 36372);
										v843 = (((v842 as u64)) as *const u32).read_unaligned();
										v844 = v319.wrapping_add(v560);
										v845 = ld_u32(((cx.fp as u64 + 41216)) as *const u8, iota(0), 8);
										v847 = ic28576804636b923(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v666, splat64(v172 as u64), v177, splat64(v168 as u64), v569, v841, v843, splat64(v171 as u64), add_r(splat(v844 as u32), v845));
										break 'b129;
									} else {
										break 'b129;
									}
								}
								v850 = fla(cx.fp as u64 + 41220, 8);
								v851 = ld_u32(((cx.fp as u64 + 41220)) as *const u8, iota(0), 8);
								v852 = (((cx.fp as u64 + 41220).wrapping_add(first(&v565) as u64 * 8)) as *const u32).read_unaligned();
								v854 = if any(&v565) { v560.wrapping_add(v852) } else { v560 };
								if v566 {
									v857 = if any(&v565) { v544.wrapping_add(v87) } else { v544 };
									(v543, v544, v545, v546, v547, v548, v549, v550, v551, v552, v553, v554, v555, v556, v557, v558, v559, v560) = (v565, v857, v586, v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655, v656, v657, v854);
									continue 'l68;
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
			}
		}
	}
}

/// `keys_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5bccc2c5e689c368(cx: Cx, k: R<1>, a0: R<2>) {
	let mut v4: R<1>;
	let mut v8: u32;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v36: R<1>;
	let mut v50: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v69: R<2>;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v75: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v80: bool;
	let mut v135: bool;
	let mut v129: R<2>;
	let mut v130: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v82: R<1>;
	let mut v124: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v176: bool;
	let mut v107: R<1>;
	let mut v110: R<2>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v86: R<1>;
	let mut v91: R<2>;
	let mut v92: R<1>;
	let mut v158: R<2>;
	let mut v159: R<1>;
	let mut v162: R<2>;
	let mut v137: R<2>;
	let mut v138: R<1>;
	let mut v143: R<2>;
	let mut v144: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v120: R<1>;
	let mut v170: R<1>;
	let mut v187: R<2>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v178: R<2>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v202: R<2>;
	let mut v203: R<1>;
	let mut v208: R<2>;
	let mut v209: R<1>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<1>;
	let mut v218: R<2>;
	let mut v219: u32;
	let mut v220: R<1>;
	let mut v222: R<1>;
	let mut v236: bool;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v229: R<1>;
	let mut v258: R<2>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v238: R<2>;
	let mut v239: R<1>;
	let mut v240: R<2>;
	let mut v242: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v249: R<2>;
	let mut v267: R<2>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v275: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v290: R<1>;
	v4 = k;
	v8 = 0u32;
	v20 = fla(cx.fp as u64 + 6656, 216);
	{ let i = words1(iota(0)); stj_u32(v4, splat(0u32 as u32), |j| (((cx.fp as u64 + 6656)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
	v22 = add64(a0, splat64(184u64 as u64));
	v23 = lda_u64(v22, v4);
	v25 = lda_u32(add64(v23, splat64(0u64 as u64)), v4);
	v26 = lda_u64(v22, v4);
	v28 = lda_u32(add64(v26, splat64(24u64 as u64)), v4);
	(v30, v31, v32, v33) = (v4, splat(0u32 as u32), splat(v8 as u32), splat(if false { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v34 = any(&v30);
			if v34 {
				v45 = clt_r(v31, v28);
				v46 = and_r(v30, v45);
				v47 = any(&v46);
				if v47 {
					'b12: {
						v50 = lda_u64(v22, v46);
						v55 = lda_u32(add64(v50, cat_w(add_r(splat(64u32 as u32), mul_r(v31, splat(16u32 as u32))), R([vdupq_n_u32(0); 1]))), v46);
						v56 = bsl_r(v46, v55, v32);
						v58 = cne_r(v56, splat(8u32 as u32));
						v59 = and_r(v46, v58);
						v60 = bic_r(v46, v59);
						v61 = any(&v60);
						if v61 {
							v64 = lda_u64(v22, v60);
							v65 = add64(v20, splat64(56u64 as u64));
							v66 = ld_u32(((cx.fp as u64 + 6656)) as *const u8, iota(0), 216);
							v69 = add64(v65, mul64(cat_w(v66, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
							v70 = (words1(v31)[first(&v60)] as u32);
							v71 = i8ab231f0b76c7a23(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v60, v64, v70, v69);
							v72 = ceq_r(v71, v25);
							(v77, v78, v79) = (v60, splat(0u32 as u32), v72);
							'l11: loop {
								'b24: {
									v80 = any(&v77);
									if v80 {
										v102 = and_r(clt_r(v78, v71), v79);
										v103 = and_r(v77, v102);
										v104 = any(&v103);
										if v104 {
											v107 = ld_u32(((cx.fp as u64 + 6656)) as *const u8, iota(0), 216);
											v110 = add64(v65, mul64(cat_w(v107, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
											v114 = lda_u32(add64(v110, mul64(cat_w(v78, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v103);
											v116 = bsl_r(v103, ceq_r(v114, v78), v79);
											if v104 {
												v120 = bsl_r(v103, add_r(v78, splat(1u32 as u32)), v78);
												(v77, v78, v79) = (v103, v120, v116);
												continue 'l11;
											} else {
												v82 = v116;
												break 'b24;
											}
										} else {
											v82 = v79;
											break 'b24;
										}
									} else {
										v82 = v79;
										break 'b24;
									}
								}
								v84 = bsl_r(v60, orr_r(v33, v82), v33);
								v85 = add64(v20, splat64(36u64 as u64));
								v86 = ld_u32(((cx.fp as u64 + 6656)) as *const u8, iota(0), 216);
								sta_u32(add64(v85, mul64(cat_w(v86, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v60, splat(8u32 as u32));
								v91 = add64(v20, splat64(16u64 as u64));
								v92 = ld_u32(((cx.fp as u64 + 6656)) as *const u8, iota(0), 216);
								{ let i = words1(iota(0)); stj_u32(v60, add_r(v92, splat(1u32 as u32)), |j| (((cx.fp as u64 + 6656)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
								sta_u32(add64(v91, mul64(cat_w(v92, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v60, v71);
								v75 = v84;
								break 'b12;
							}
						} else {
							v75 = v33;
							break 'b12;
						}
					}
					if v47 {
						v124 = bsl_r(v46, add_r(v31, splat(1u32 as u32)), v31);
						(v30, v31, v32, v33) = (v46, v124, v56, v75);
						continue 'l1;
					} else {
						v36 = v75;
						break 'b6;
					}
				} else {
					v36 = v33;
					break 'b6;
				}
			} else {
				v36 = v33;
				break 'b6;
			}
		}
		'b14: {
			v37 = cle_r(v25, splat(8u32 as u32));
			v40 = and_r(v37, ceq_r(v36, R([vdupq_n_u32(0); 1])));
			v41 = and_r(v4, v40);
			v42 = any(&v41);
			if v42 {
				(v133, v134) = (v41, splat(0u32 as u32));
				'l13: loop {
					'b27: {
						v135 = any(&v133);
						if v135 {
							v153 = clt_r(v134, v25);
							v154 = and_r(v133, v153);
							v155 = any(&v154);
							if v155 {
								v158 = add64(v20, splat64(56u64 as u64));
								v159 = ld_u32(((cx.fp as u64 + 6656)) as *const u8, iota(0), 216);
								v162 = add64(v158, mul64(cat_w(v159, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
								sta_u32(add64(v162, mul64(cat_w(v134, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v154, v134);
								if v155 {
									v170 = bsl_r(v154, add_r(v134, splat(1u32 as u32)), v134);
									(v133, v134) = (v154, v170);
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
					v137 = add64(v20, splat64(36u64 as u64));
					v138 = ld_u32(((cx.fp as u64 + 6656)) as *const u8, iota(0), 216);
					sta_u32(add64(v137, mul64(cat_w(v138, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v41, splat(8u32 as u32));
					v143 = add64(v20, splat64(16u64 as u64));
					v144 = ld_u32(((cx.fp as u64 + 6656)) as *const u8, iota(0), 216);
					{ let i = words1(iota(0)); stj_u32(v41, add_r(v144, splat(1u32 as u32)), |j| (((cx.fp as u64 + 6656)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
					sta_u32(add64(v143, mul64(cat_w(v144, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v41, v25);
					break 'b14;
				}
			} else {
				break 'b14;
			}
		}
		v129 = fla(cx.fp as u64 + 6660, 216);
		v130 = ld_u32(((cx.fp as u64 + 6656)) as *const u8, iota(0), 216);
		{ let i = words1(iota(0)); stj_u32(v4, v130, |j| (((cx.fp as u64 + 6660)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		(v173, v174, v175) = (v4, splat(0u32 as u32), splat(v8 as u32));
		'l21: loop {
			'b36: {
				v176 = any(&v173);
				if v176 {
					v182 = clt_r(v174, v28);
					v183 = and_r(v173, v182);
					v184 = any(&v183);
					if v184 {
						'b40: {
							v187 = lda_u64(v22, v183);
							v192 = lda_u32(add64(v187, cat_w(add_r(splat(64u32 as u32), mul_r(v174, splat(16u32 as u32))), R([vdupq_n_u32(0); 1]))), v183);
							v193 = bsl_r(v183, v192, v175);
							v196 = ceq_r(and_r(v193, splat(1u32 as u32)), splat(0u32 as u32));
							v197 = and_r(v183, v196);
							v198 = bic_r(v183, v197);
							v199 = any(&v198);
							if v199 {
								v202 = add64(v20, splat64(36u64 as u64));
								v203 = ld_u32(((cx.fp as u64 + 6656)) as *const u8, iota(0), 216);
								sta_u32(add64(v202, mul64(cat_w(v203, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v198, v193);
								v208 = add64(v20, splat64(16u64 as u64));
								v209 = ld_u32(((cx.fp as u64 + 6656)) as *const u8, iota(0), 216);
								v212 = add64(v208, mul64(cat_w(v209, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
								v213 = lda_u64(v22, v198);
								v214 = add64(v20, splat64(56u64 as u64));
								v215 = ld_u32(((cx.fp as u64 + 6656)) as *const u8, iota(0), 216);
								v218 = add64(v214, mul64(cat_w(v215, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
								v219 = (words1(v174)[first(&v198)] as u32);
								v220 = i8ab231f0b76c7a23(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v198, v213, v219, v218);
								sta_u32(v212, v198, v220);
								v222 = ld_u32(((cx.fp as u64 + 6656)) as *const u8, iota(0), 216);
								{ let i = words1(iota(0)); stj_u32(v198, add_r(v222, splat(1u32 as u32)), |j| (((cx.fp as u64 + 6656)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
								break 'b40;
							} else {
								break 'b40;
							}
						}
						if v184 {
							v229 = bsl_r(v183, add_r(v174, splat(1u32 as u32)), v174);
							(v173, v174, v175) = (v183, v229, v193);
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
			v178 = fla(cx.fp as u64 + 6668, 216);
			{ let i = words1(iota(0)); stj_u32(v4, splat(0u32 as u32), |j| (((cx.fp as u64 + 6668)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
			(v232, v233, v234, v235) = (v4, splat(0u32 as u32), splat(v8 as u32), splat(v8 as u32));
			'l39: loop {
				'b47: {
					v236 = any(&v232);
					if v236 {
						v253 = clt_r(v233, v28);
						v254 = and_r(v232, v253);
						v255 = any(&v254);
						if v255 {
							'b50: {
								v258 = lda_u64(v22, v254);
								v260 = lda_u32(add64(v258, splat64(12u64 as u64)), v254);
								v261 = cne_r(v260, splat(0u32 as u32));
								v262 = v261;
								v263 = and_r(v254, v262);
								v264 = any(&v263);
								if v264 {
									v267 = lda_u64(v22, v263);
									v272 = lda_u32(add64(v267, cat_w(add_r(splat(64u32 as u32), mul_r(v233, splat(16u32 as u32))), R([vdupq_n_u32(0); 1]))), v263);
									v273 = bsl_r(v263, v272, v234);
									v275 = bsl_r(v263, ceq_r(v273, splat(32u32 as u32)), v261);
									(v278, v279) = (v275, v273);
									break 'b50;
								} else {
									(v278, v279) = (v261, v234);
									break 'b50;
								}
							}
							v280 = v278;
							v281 = and_r(v254, v280);
							v282 = bic_r(v254, v280);
							v284 = bsl_r(v282, splat(0u32 as u32), bsl_r(v281, splat(1u32 as u32), v235));
							v285 = ld_u32(((cx.fp as u64 + 6668)) as *const u8, iota(0), 216);
							{ let i = words1(iota(0)); stj_u32(v254, add_r(v285, v284), |j| (((cx.fp as u64 + 6668)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
							if v255 {
								v290 = bsl_r(v254, add_r(v233, splat(1u32 as u32)), v233);
								(v232, v233, v234, v235) = (v254, v290, v279, v284);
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
				v238 = fla(cx.fp as u64 + 6664, 216);
				v239 = ld_u32(((cx.fp as u64 + 6668)) as *const u8, iota(0), 216);
				v240 = lda_u64(v22, v4);
				v242 = lda_u32(add64(v240, splat64(12u64 as u64)), v4);
				v244 = ceq_r(v242, splat(3u32 as u32));
				v245 = bic_r(v4, v244);
				{ let i = words1(iota(0)); stj_u32(v4, add_r(v239, bsl_r(v245, splat(0u32 as u32), v25)), |j| (((cx.fp as u64 + 6664)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
				v249 = fla(cx.fp as u64 + 15360, 216);
				cpyb((cx.fp as u64 + 15360), (cx.fp as u64 + 6656), &v4, 216);
				return ;
			}
		}
	}
}

/// `consolidate_xpasses_again`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5bdfc919eff7b01a(cx: Cx) {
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
	i9c1b8078e5a71fc4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_place_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5befb355d9bd596c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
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
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v103: R<1>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<2>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<1>;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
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
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v68, 176);
					v74 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(v74, v77, splat(0u32 as u32));
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v88 = any(&v84);
					if v88 {
						v93 = lda_u32(add64(a3, splat64(8u64 as u64)), v84);
						v95 = clt_r(v85, v93);
						v96 = and_r(v84, v95);
						v97 = any(&v96);
						if v97 {
							'b17: {
								v103 = mul_r(v85, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v96);
								v114 = cne_r(v113, splat(0u32 as u32));
								v115 = v114;
								v116 = and_r(v96, v115);
								v117 = any(&v116);
								if v117 {
									v121 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v116, v103), 4);
									v122 = cne_r(v121, splat(0u32 as u32));
									v123 = v122;
									v124 = bic_r(v116, v123);
									v126 = ld_u32(base_on(&v124, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v124, v103), 4);
									v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v86);
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 1])), v114);
									(v134, v135) = (v131, v129);
									break 'b17;
								} else {
									(v134, v135) = (v114, v86);
									break 'b17;
								}
							}
							'b20: {
								v136 = v134;
								v137 = and_r(v96, v136);
								v138 = any(&v137);
								if v138 {
									v140 = lda_u32(a3, v137);
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v145 = lda_u32(v144, v137);
									sta_u32(v144, v137, add_r(v145, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v150 = bic_r(v96, v136);
								if v138 {
									v153 = lda_u32(add64(a3, splat64(12u64 as u64)), v137);
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 1])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = id954af46e700fb70(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
									v168 = bsl_r(v137, v167, v87);
									v171 = v168;
									break 'b23;
								} else {
									v171 = v87;
									break 'b23;
								}
							}
							v172 = bsl_r(v150, splat(0u32 as u32), v171);
							v173 = (l64(v106)[first(&v96)] as u64);
							v174 = (words1(v172)[first(&v96)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
							v176 = bic_r(v96, v59);
							v177 = any(&v176);
							if v177 {
								v180 = bsl_r(v176, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v176, v180, v135, v172);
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
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		iefcf86f82f272ef8(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `wave_head_clear_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5c03a44a44ed5e81(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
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
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: u32;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 16], &v61, 176);
				v69 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(v69, v72, splat(0u32 as u32));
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
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = i3b6d8cb8aa8ef176(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, splat(v145 as u32), v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v61)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `enc_dict_limit`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5c687eefac105b19(cx: Cx, k: R<1>, a0: u64) -> u64 {
	let mut v4: R<1>;
	let mut v7: u64;
	let mut v9: u32;
	let mut v15: bool;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u64;
	let mut v26: u64;
	let mut v24: bool;
	let mut v45: u32;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u32;
	let mut v34: u64;
	let mut v35: u64;
	let mut v40: u64;
	let mut v50: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v56: bool;
	let mut v53: bool;
	let mut v60: u64;
	let mut v62: u64;
	let mut v63: u64;
	let mut v82: u32;
	let mut v67: u64;
	let mut v71: u64;
	let mut v69: u64;
	let mut v87: u32;
	let mut v91: u32;
	let mut v89: u32;
	let mut v74: u64;
	let mut v78: u64;
	let mut v76: u64;
	let mut v79: u64;
	'b3: {
		v4 = k;
		v7 = 0u64;
		v9 = 0u32;
		v15 = ((((a0.wrapping_add(88u64) as u64)) as *const u8).read_unaligned() != 0);
		v17 = (((a0.wrapping_add(160u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v21 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		if v15 {
			v26 = 0u64;
			break 'b3;
		} else {
			'b6: {
				v24 = (v17 < 32u32);
				if v24 {
					v45 = v17;
					break 'b6;
				} else {
					v45 = 32u32;
					break 'b6;
				}
			}
			if ((1u32 < v45)) {
				(v28, v29, v30, v31, v32, v33) = (1u32, v7, v7, 0u64, v7, v9);
				'l9: loop {
					'b12: {
						v34 = (v19 as u64);
						v35 = (v28 as u64);
						v40 = if any(&v4) { v34.wrapping_mul(v35).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64) } else { v29 };
						if ((v40 >= v21)) {
							(v50, v51, v52) = (v30, v31, v32);
							break 'b12;
						} else {
							v56 = any(&v4);
							if v56 {
								'b21: {
									v60 = v21.wrapping_sub(v40).wrapping_sub(1u64).wrapping_mul(64u64);
									v62 = v60.checked_div(((v17 as u64))).unwrap_or(0);
									v63 = 1u64.wrapping_shl(v35 as u32);
									if ((v63 < v62)) {
										v67 = if any(&v4) { v63 } else { v30 };
										v71 = v67;
										break 'b21;
									} else {
										v69 = if any(&v4) { v62 } else { v30 };
										v71 = v69;
										break 'b21;
									}
								}
								'b27: {
									if ((v71 > v31)) {
										v74 = if any(&v4) { v71 } else { v32 };
										v78 = v74;
										break 'b27;
									} else {
										v76 = if any(&v4) { v31 } else { v32 };
										v78 = v76;
										break 'b27;
									}
								}
								v79 = if any(&v4) { v78 } else { v31 };
								(v50, v51, v52) = (v71, v79, v78);
								break 'b12;
							} else {
								(v50, v51, v52) = (v30, v31, v32);
								break 'b12;
							}
						}
					}
					v53 = any(&v4);
					if v53 {
						v82 = if any(&v4) { v28.wrapping_add(1u32) } else { v28 };
						if v53 {
							'b26: {
								if v24 {
									v87 = if any(&v4) { v17 } else { v33 };
									v91 = v87;
									break 'b26;
								} else {
									v89 = if any(&v4) { 32u32 } else { v33 };
									v91 = v89;
									break 'b26;
								}
							}
							if ((v82 < v91)) {
								(v28, v29, v30, v31, v32, v33) = (v82, v40, v50, v51, v52, v91);
								continue 'l9;
							} else {
								v26 = v51;
								break 'b3;
							}
						} else {
							v26 = v51;
							break 'b3;
						}
					} else {
						v26 = v51;
						break 'b3;
					}
				}
			} else {
				v26 = 0u64;
				break 'b3;
			}
		}
	}
	return v26;
}


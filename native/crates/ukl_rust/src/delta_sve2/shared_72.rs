//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `semi_row`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if7d64850c35dfa1d(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: bool, a3: R<2>, a4: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<2>;
	let mut v16: i32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v35: u64;
	let mut v38: u64;
	let mut v42: u64;
	let mut v46: u64;
	let mut v50: u32;
	let mut v52: i32;
	let mut v53: u32;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v60: R<4>;
	let mut v61: u64;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v68: R<2>;
	let mut v78: R<4>;
	let mut v82: R<4>;
	let mut v69: u64;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v88: R<4>;
	let mut v89: u64;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v96: R<2>;
	let mut v104: R<4>;
	let mut v108: R<4>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: u32;
	let mut v116: bool;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v139: R<2>;
	let mut v125: u32;
	let mut v127: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v131: R<2>;
	let mut v132: R<4>;
	let mut v133: u64;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v145: R<4>;
	let mut v149: R<4>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v166: R<2>;
	let mut v152: R<4>;
	let mut v153: R<2>;
	let mut v157: R<2>;
	let mut v168: u32;
	let mut v170: bool;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v194: R<2>;
	let mut v179: u64;
	let mut v180: u32;
	let mut v182: u32;
	let mut v183: u32;
	let mut v185: u32;
	let mut v186: R<2>;
	let mut v187: R<4>;
	let mut v188: u64;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: bool;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v202: R<4>;
	let mut v206: R<4>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: bool;
	let mut v209: R<4>;
	let mut v210: R<2>;
	let mut v214: R<2>;
	let mut v226: u32;
	let mut v228: u32;
	let mut v230: u32;
	let mut v231: R<2>;
	let mut v232: R<4>;
	let mut v233: u64;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v241: R<4>;
	let mut v245: R<4>;
	let mut v248: R<4>;
	let mut v249: u32;
	let mut v250: u64;
	let mut v251: u32;
	let mut v252: R<2>;
	let mut v254: R<2>;
	let mut v255: u64;
	let mut v256: u32;
	let mut v257: u32;
	let mut v258: R<2>;
	let mut v260: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v271: R<2>;
	'b5: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v16 = 0i32;
		v19 = (cx.fp as u64).wrapping_add(6656);
		v20 = (cx.fp as u64).wrapping_add(9984);
		core::ptr::write_bytes((v20 as u64) as *mut u8, 0, 8);
		v22 = (((a1 as u64)) as *const u64).read_unaligned();
		(((v20 as u64)) as *mut u32).write_unaligned(((v22 as u32)));
		v25 = (cx.fp as u64).wrapping_add(9988);
		v27 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		(((v25 as u64)) as *mut u32).write_unaligned(((v27 as u32)));
		v30 = (cx.fp as u64).wrapping_add(10240);
		core::ptr::copy((v20 as u64) as *const u8, (v30 as u64) as *mut u8, 8);
		v32 = (cx.fp as u64).wrapping_add(6912);
		core::ptr::copy((v30 as u64) as *const u8, (v32 as u64) as *mut u8, 8);
		core::ptr::copy((v32 as u64) as *const u8, (v19 as u64) as *mut u8, 8);
		v35 = (cx.fp as u64).wrapping_add(7168);
		core::ptr::write_bytes((v20 as u64) as *mut u8, 0, 8);
		v38 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		(((v20 as u64)) as *mut u32).write_unaligned(((v38 as u32)));
		v42 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		(((v25 as u64)) as *mut u32).write_unaligned(((v42 as u32)));
		core::ptr::copy((v20 as u64) as *const u8, (v30 as u64) as *mut u8, 8);
		v46 = (cx.fp as u64).wrapping_add(7424);
		core::ptr::copy((v30 as u64) as *const u8, (v46 as u64) as *mut u8, 8);
		core::ptr::copy((v46 as u64) as *const u8, (v35 as u64) as *mut u8, 8);
		v50 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v52 = (((v50 != 0u32)) as i32);
		v53 = (((v19 as u64)) as *const u32).read_unaligned();
		v54 = ic222cab10c98ad23(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v0, a0, splat(v53 as u32), a3);
		v55 = cne_r(v54, splat(4294967295u32 as u32));
		v56 = v55;
		v57 = and_r(v0, v56);
		v58 = any(&v57);
		if v58 {
			'b6: {
				v60 = fla((cx.fp as u64).wrapping_add(16128), 80);
				v61 = (l64(a0)[first(&v57) & 7] as u64);
				v63 = eq64(a0, splat64(v61 as u64));
				v64 = bic_r(v57, v63);
				v65 = any(&v64);
				if v65 {
					i49d095a5ba5c9448(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v57, a0, v54);
					v78 = fla((cx.fp as u64).wrapping_add(28160), 80);
					cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v57, 80);
					break 'b6;
				} else {
					i3c7835495efc858e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v57, v61, v54);
					v82 = fla((cx.fp as u64).wrapping_add(28160), 80);
					cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v57, 80);
					break 'b6;
				}
			}
			v85 = ife5c02d1ef820247(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v57, a0, splat(v53 as u32), v54, v60, a3);
			v86 = bsl_r(v57, v85, v55);
			v68 = v86;
			break 'b5;
		} else {
			v68 = v55;
			break 'b5;
		}
	}
	'b11: {
		v69 = (cx.fp as u64).wrapping_add(6660);
		v70 = (((v69 as u64)) as *const u32).read_unaligned();
		v71 = ic222cab10c98ad23(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v0, a0, splat(v70 as u32), a3);
		v72 = cne_r(v71, splat(4294967295u32 as u32));
		v73 = v72;
		v74 = and_r(v0, v73);
		v75 = any(&v74);
		if v75 {
			'b12: {
				v88 = fla((cx.fp as u64).wrapping_add(16128), 80);
				v89 = (l64(a0)[first(&v74) & 7] as u64);
				v91 = eq64(a0, splat64(v89 as u64));
				v92 = bic_r(v74, v91);
				v93 = any(&v92);
				if v93 {
					i49d095a5ba5c9448(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v74, a0, v71);
					v104 = fla((cx.fp as u64).wrapping_add(28160), 80);
					cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v74, 80);
					break 'b12;
				} else {
					i3c7835495efc858e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v74, v89, v71);
					v108 = fla((cx.fp as u64).wrapping_add(28160), 80);
					cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v74, 80);
					break 'b12;
				}
			}
			v111 = ife5c02d1ef820247(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v74, a0, splat(v70 as u32), v71, v88, a3);
			v112 = bsl_r(v74, v111, v72);
			v96 = v112;
			break 'b11;
		} else {
			v96 = v72;
			break 'b11;
		}
	}
	'b17: {
		v99 = and_r(v68, ceq_r(v96, R([vdupq_n_u32(0); 2])));
		v100 = and_r(v0, v99);
		v101 = any(&v100);
		if v101 {
			'b18: {
				v114 = (((v19 as u64)) as *const u32).read_unaligned();
				sta_u32(a4, v100, splat(v114 as u32));
				v116 = (!a2);
				if v116 {
					v139 = splat(if v116 { u32::MAX } else { 0 });
					break 'b18;
				} else {
					'b23: {
						v125 = (((v35 as u64)) as *const u32).read_unaligned();
						v127 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
						v128 = (((v19 as u64)) as *const u32).read_unaligned();
						v130 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v131 = ic222cab10c98ad23(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v100, a0, splat(v128 as u32), a3);
						v132 = fla((cx.fp as u64).wrapping_add(16128), 80);
						v133 = (l64(a0)[first(&v100) & 7] as u64);
						v135 = eq64(a0, splat64(v133 as u64));
						v136 = bic_r(v100, v135);
						v137 = any(&v136);
						if v137 {
							i49d095a5ba5c9448(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v100, a0, v131);
							v145 = fla((cx.fp as u64).wrapping_add(28160), 80);
							cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v100, 80);
							break 'b23;
						} else {
							i3c7835495efc858e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v100, v133, v131);
							v149 = fla((cx.fp as u64).wrapping_add(28160), 80);
							cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v100, 80);
							break 'b23;
						}
					}
					v152 = i5c34867c4219767c(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v100, v132, a3, splat(v130 as u32));
					v153 = if7df922ffea5be77(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v100, a0, v125, v127, v152);
					v157 = bsl_r(v100, cne_r(and_r(cne_r(v153, splat(4294967295u32 as u32)), splat(1)), splat(v52 as u32)), splat(if v116 { u32::MAX } else { 0 }));
					v139 = v157;
					break 'b18;
				}
			}
			v140 = v139;
			v141 = bic_r(v100, v140);
			v142 = bsl_r(v141, splat((0i64 as i32) as u32), splat((-1i64 as i32) as u32));
			(v119, v120) = (v100, v142);
			break 'b17;
		} else {
			(v119, v120) = (v6, splat(v16 as u32));
			break 'b17;
		}
	}
	'b26: {
		v121 = bic_r(v0, v119);
		v122 = any(&v121);
		if v122 {
			'b29: {
				v159 = ceq_r(v68, R([vdupq_n_u32(0); 2]));
				v161 = and_r(v96, v159);
				v162 = and_r(v121, v161);
				v163 = any(&v162);
				if v163 {
					'b30: {
						v168 = (((v69 as u64)) as *const u32).read_unaligned();
						sta_u32(a4, v162, splat(v168 as u32));
						v170 = (!a2);
						if v170 {
							v194 = splat(if v170 { u32::MAX } else { 0 });
							break 'b30;
						} else {
							'b35: {
								v179 = (cx.fp as u64).wrapping_add(7172);
								v180 = (((v179 as u64)) as *const u32).read_unaligned();
								v182 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
								v183 = (((v69 as u64)) as *const u32).read_unaligned();
								v185 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v186 = ic222cab10c98ad23(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v162, a0, splat(v183 as u32), a3);
								v187 = fla((cx.fp as u64).wrapping_add(16128), 80);
								v188 = (l64(a0)[first(&v162) & 7] as u64);
								v190 = eq64(a0, splat64(v188 as u64));
								v191 = bic_r(v162, v190);
								v192 = any(&v191);
								if v192 {
									i49d095a5ba5c9448(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v162, a0, v186);
									v202 = fla((cx.fp as u64).wrapping_add(28160), 80);
									cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v162, 80);
									break 'b35;
								} else {
									i3c7835495efc858e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v162, v188, v186);
									v206 = fla((cx.fp as u64).wrapping_add(28160), 80);
									cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v162, 80);
									break 'b35;
								}
							}
							v209 = i5c34867c4219767c(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v162, v187, a3, splat(v185 as u32));
							v210 = if7df922ffea5be77(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v162, a0, v180, v182, v209);
							v214 = bsl_r(v162, cne_r(and_r(cne_r(v210, splat(4294967295u32 as u32)), splat(1)), splat(v52 as u32)), splat(if v170 { u32::MAX } else { 0 }));
							v194 = v214;
							break 'b30;
						}
					}
					v195 = v194;
					v196 = bic_r(v162, v195);
					v198 = bsl_r(v162, bsl_r(v196, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)), v120);
					v199 = orr_r(v119, v162);
					(v173, v174) = (v199, v198);
					break 'b29;
				} else {
					(v173, v174) = (v119, v120);
					break 'b29;
				}
			}
			v175 = bic_r(v121, v173);
			v176 = any(&v175);
			if v176 {
				v218 = orr_r(v159, splat(if ((!a2)) { u32::MAX } else { 0 }));
				v219 = and_r(v175, v218);
				v220 = bsl_r(v219, splat((0i64 as i32) as u32), v174);
				v221 = orr_r(v173, v219);
				v222 = bic_r(v175, v221);
				v223 = any(&v222);
				if v223 {
					'b40: {
						v226 = (((v69 as u64)) as *const u32).read_unaligned();
						sta_u32(a4, v222, splat(v226 as u32));
						v228 = (((v69 as u64)) as *const u32).read_unaligned();
						v230 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v231 = ic222cab10c98ad23(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v222, a0, splat(v228 as u32), a3);
						v232 = fla((cx.fp as u64).wrapping_add(16128), 80);
						v233 = (l64(a0)[first(&v222) & 7] as u64);
						v235 = eq64(a0, splat64(v233 as u64));
						v236 = bic_r(v222, v235);
						v237 = any(&v236);
						if v237 {
							i49d095a5ba5c9448(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v222, a0, v231);
							v241 = fla((cx.fp as u64).wrapping_add(28160), 80);
							cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v222, 80);
							break 'b40;
						} else {
							i3c7835495efc858e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v222, v233, v231);
							v245 = fla((cx.fp as u64).wrapping_add(28160), 80);
							cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v222, 80);
							break 'b40;
						}
					}
					v248 = i5c34867c4219767c(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v222, v232, a3, splat(v230 as u32));
					v249 = (((v35 as u64)) as *const u32).read_unaligned();
					v250 = a1.wrapping_add(44u64);
					v251 = (((v250 as u64)) as *const u32).read_unaligned();
					v252 = if7df922ffea5be77(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v222, a0, v249, v251, v248);
					v254 = and_r(cne_r(v252, splat(4294967295u32 as u32)), splat(1));
					v255 = (cx.fp as u64).wrapping_add(7172);
					v256 = (((v255 as u64)) as *const u32).read_unaligned();
					v257 = (((v250 as u64)) as *const u32).read_unaligned();
					v258 = if7df922ffea5be77(Cx { fp: cx.fp.wrapping_add(16896), ..cx }, v222, a0, v256, v257, v248);
					v260 = and_r(cne_r(v258, splat(4294967295u32 as u32)), splat(1));
					v262 = ceq_r(v260, v254);
					v263 = and_r(v222, v262);
					v264 = bsl_r(v263, splat((0i64 as i32) as u32), v220);
					v265 = orr_r(v221, v263);
					v266 = bic_r(v222, v265);
					v268 = cne_r(v260, splat(v52 as u32));
					v269 = bic_r(v266, v268);
					v271 = bsl_r(v266, bsl_r(v269, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32)), v264);
					v166 = v271;
					break 'b26;
				} else {
					v166 = v220;
					break 'b26;
				}
			} else {
				v166 = v174;
				break 'b26;
			}
		} else {
			v166 = v120;
			break 'b26;
		}
	}
	return v166;
}

/// `text_ascii`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if7de440f7168ff8c(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v9: u32;
	let mut v10: u32;
	let mut v15: u32;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v27: R<2>;
	let mut v28: u32;
	let mut v23: u8;
	let mut v29: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: u32;
	'b3: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v9 = 0u32;
		v10 = a1.wrapping_add(a3);
		if ((v10 < a2)) {
			v15 = v10;
			break 'b3;
		} else {
			v15 = a2;
			break 'b3;
		}
	}
	'b7: {
		if ((a1 < v15)) {
			(v18, v19, v20) = (a1, v5, v9);
			'l6: loop {
				'b10: {
					v23 = (((a0.wrapping_add(((v18 as u64))) as u64)) as *const u8).read_unaligned();
					if ((((v23 as u32)) >= 128u32)) {
						v34 = orr_r(v19, v0);
						(v37, v38) = (v34, 4294967295u32);
						break 'b10;
					} else {
						(v37, v38) = (v19, v20);
						break 'b10;
					}
				}
				v39 = bic_r(v0, v37);
				v40 = any(&v39);
				if v40 {
					v42 = v18.wrapping_add(1u32);
					if v40 {
						if ((v42 < v15)) {
							(v18, v19, v20) = (v42, v37, v38);
							continue 'l6;
						} else {
							(v27, v28) = (v37, v38);
							break 'b7;
						}
					} else {
						(v27, v28) = (v37, v38);
						break 'b7;
					}
				} else {
					(v27, v28) = (v37, v38);
					break 'b7;
				}
			}
		} else {
			(v27, v28) = (v5, v9);
			break 'b7;
		}
	}
	v29 = bic_r(v0, v27);
	return (if any(&v29) { v15 } else { v28 });
}

/// `state_first`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if7df922ffea5be77(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: u32, a3: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: u64;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: bool;
	let mut v12: R<4>;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v21: R<4>;
	let mut v25: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v41: R<2>;
	'b5: {
		v0 = k;
		v6 = (l64(a0)[first(&v0) & 7] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = any(&v9);
		if v10 {
			'b6: {
				v12 = fla((cx.fp as u64).wrapping_add(6400), 368);
				v13 = fla((cx.fp as u64).wrapping_add(37120), 368);
				v14 = fla((cx.fp as u64).wrapping_add(48896), 368);
				if v10 {
					i0b9e7e8dfc0fa9ca(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v0, a0, splat(a1 as u32));
					v21 = fla((cx.fp as u64).wrapping_add(90624), 368);
					cpyb((cx.fp as u64).wrapping_add(48896), (cx.fp as u64).wrapping_add(90624), &v0, 368);
					break 'b6;
				} else {
					id528aef835c229bf(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v0, v6, splat(a1 as u32));
					v25 = fla((cx.fp as u64).wrapping_add(90624), 368);
					cpyb((cx.fp as u64).wrapping_add(48896), (cx.fp as u64).wrapping_add(90624), &v0, 368);
					break 'b6;
				}
			}
			cpyb((cx.fp as u64).wrapping_add(37120), (cx.fp as u64).wrapping_add(48896), &v0, 368);
			v29 = fla((cx.fp as u64).wrapping_add(37424), 368);
			{ let i = words2(iota(0)); stj_u32(v0, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(37424)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v31 = fla((cx.fp as u64).wrapping_add(37400), 368);
			{ let i = words2(iota(0)); stj_u64(v0, splat64(((a2 as u64)) as u64), |j| (((cx.fp as u64).wrapping_add(37400)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v34 = fla((cx.fp as u64).wrapping_add(37384), 368);
			{ let i = words2(iota(0)); stj_u64(v0, a3, |j| (((cx.fp as u64).wrapping_add(37384)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v36 = fla((cx.fp as u64).wrapping_add(60928), 368);
			cpyb((cx.fp as u64).wrapping_add(60928), (cx.fp as u64).wrapping_add(37120), &v0, 368);
			v38 = fla((cx.fp as u64).wrapping_add(18176), 368);
			cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(60928), &v0, 368);
			cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18176), &v0, 368);
			v41 = ie66c5609a80ee3a8(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v0, v12);
			v18 = v41;
			break 'b5;
		} else {
			v16 = i37df65b0eee4b7c6(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6, a1, a2, a3);
			v18 = v16;
			break 'b5;
		}
	}
	return v18;
}

/// `change_rows_header`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if7e26beb33129406(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
	i2ef1eb274abb8d74(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_flips`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if82f72f93a8b0e6f(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: i32) -> R<2> {
	let mut v1: R<2>;
	let mut v21: u64;
	let mut v23: u64;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v55: u32;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	'b5: {
		v1 = k;
		v21 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v23 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v24 = add_r(a1, splat(12u32 as u32));
		v27 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v1, v24), 1);
		v32 = ceq_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v27.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
		v33 = and_r(v1, v32);
		v34 = bic_r(v1, v33);
		v35 = any(&v34);
		if v35 {
			'b6: {
				v37 = (a4 > (0i64 as i32));
				if v37 {
					v44 = 3u32;
					break 'b6;
				} else {
					v44 = 2u32;
					break 'b6;
				}
			}
			'b9: {
				v45 = mul_r(splat(8u32 as u32), a2);
				v48 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v45, splat(v44 as u32))));
				v51 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v34, v48), 1);
				if v37 {
					v55 = 2u32;
					break 'b9;
				} else {
					v55 = 3u32;
					break 'b9;
				}
			}
			'b12: {
				v58 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v45, splat(v55 as u32))));
				v61 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v34, v58), 1);
				v62 = i420050252359210b(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v34, a0, a1, a2, v51, a3, v61);
				v63 = ceq_r(v62, splat(4294967295u32 as u32));
				v64 = v63;
				v65 = and_r(v34, v64);
				v66 = any(&v65);
				if v66 {
					v68 = i420050252359210b(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v65, a0, a1, a2, v51, a3, v51);
					v70 = bsl_r(v65, ceq_r(v68, a3), v63);
					v73 = v70;
					break 'b12;
				} else {
					v73 = v63;
					break 'b12;
				}
			}
			v74 = bsl_r(v34, v73, splat(if true { u32::MAX } else { 0 }));
			v40 = v74;
			break 'b5;
		} else {
			v40 = splat(if true { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v40;
}

/// `rel_create`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if87690b565affd74(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: u64;
	let mut v37: R<2>;
	let mut v58: u32;
	let mut v45: R<2>;
	let mut v49: R<2>;
	let mut v55: R<4>;
	let mut v56: bool;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v77: u32;
	let mut v64: u32;
	let mut v80: R<2>;
	let mut v82: R<4>;
	let mut v69: u32;
	let mut v86: u32;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: u32;
	let mut v94: R<2>;
	let mut v98: R<2>;
	'b5: {
		v2 = k;
		v25 = 256u32.wrapping_add(a4.wrapping_add(1u32).wrapping_mul(776u32));
		v26 = iad05500c78143b95(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a1, a2, v25, 64u32);
		v28 = ceq_r(v26, splat(4294967295u32 as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			'b8: {
				v33 = (cx.fp as u64).wrapping_add(2304);
				(((v33 as u64)) as *mut u32).write_unaligned(0u32);
				if v31 {
					v58 = (((v33 as u64)) as *const u32).read_unaligned();
					if ((v58 < v25)) {
						'l9: loop {
							v39 = (((v33 as u64)) as *const u32).read_unaligned();
							v40 = add_r(v26, splat(v39 as u32));
							{ let i = words2(v40); stj_u64(v30, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							if v31 {
								v64 = (((v33 as u64)) as *const u32).read_unaligned();
								(((v33 as u64)) as *mut u32).write_unaligned(v64.wrapping_add(8u32));
								if v31 {
									v69 = (((v33 as u64)) as *const u32).read_unaligned();
									if ((v69 < v25)) {
										continue 'l9;
									} else {
										break 'b8;
									}
								} else {
									break 'b8;
								}
							} else {
								break 'b8;
							}
						}
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			'b14: {
				v45 = add_r(v26, splat(0u32 as u32));
				{ let i = words2(v45); stj_u32(v30, splat(a4 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v49 = add_r(v26, splat(208u32 as u32));
				{ let i = words2(v49); stj_u32(v30, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v55 = add64(add64(splat64(a0 as u64), cat_w(v26, R([vdupq_n_u32(0); 2]))), splat64(16u64 as u64));
				v56 = (a5 == 4294967295u32);
				if v56 {
					v77 = 0u32;
					break 'b14;
				} else {
					v77 = a5;
					break 'b14;
				}
			}
			'b21: {
				{ let i = words2(v26); stj_u16(v30, splat(((v77 as u16)) as u32), |j| ((0u64.wrapping_add((a0 as u64)).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v80 = add_r(v26, splat(32u32 as u32));
				v82 = add64(splat64(a0 as u64), cat_w(v80, R([vdupq_n_u32(0); 2])));
				if v56 {
					v86 = 0u32;
					break 'b21;
				} else {
					v86 = 1u32;
					break 'b21;
				}
			}
			{ let i = words2(v80); stj_u32(v30, splat(v86 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v88 = add_r(v26, splat(40u32 as u32));
			v89 = add_r(v26, splat(256u32 as u32));
			v90 = i67d084dc53a2efef(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a6);
			i487e44f80240ac63(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a0, v88, v89, a3, a4, v90);
			core::ptr::write_bytes((v33 as u64) as *mut u8, 0, 4);
			(((v33 as u64)) as *mut u32).write_unaligned(4u32);
			v94 = add_r(v26, splat(72u32 as u32));
			i487e44f80240ac63(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a0, v94, add_r(v89, splat(a4.wrapping_mul(776u32) as u32)), v33, 1u32, 6u32);
			v98 = bsl_r(v30, v26, splat(4294967295u32 as u32));
			v37 = v98;
			break 'b5;
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v37;
}

/// `k0_pass_scan_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if895259473d602be(cx: Cx) {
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
	ifa7ad6ec6d07a3a1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_sketch_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if896181ad48fdc1b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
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
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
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
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	iea5046d70a4e8990(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = iffbaf2d70bffb8ba(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = i622291fdd3b73000(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i20a37d332bbbba89(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i426fca0a437b39bc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `own_get`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if8c6073b407378ee(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v9: i64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v32: R<4>;
	let mut v33: bool;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v44: R<4>;
	'b3: {
		v0 = k;
		v9 = 0i64;
		v13 = cne_r(lda_u8(add64(a0, splat64(24u64 as u64)), v0), R([vdupq_n_u32(0); 2]));
		v14 = v13;
		v15 = and_r(v0, v14);
		v16 = bic_r(v0, v14);
		v17 = any(&v15);
		if v17 {
			v19 = add64(a0, splat64(32u64 as u64));
			v21 = lda_u64(add64(a0, splat64(8u64 as u64)), v15);
			v23 = lda_u32(add64(a0, splat64(20u64 as u64)), v15);
			v28 = lda_u32(add64(v21, cat_w(add_r(v23, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v15);
			v29 = i6dcca313b69298a3(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v15, v19, v28, a2);
			v32 = v29;
			break 'b3;
		} else {
			v32 = splat64(v9 as u64);
			break 'b3;
		}
	}
	'b6: {
		v33 = any(&v16);
		if v33 {
			v35 = lda_u64(a0, v16);
			v37 = lda_u32(add64(a0, splat64(16u64 as u64)), v16);
			v39 = ibc843359ed18ccca(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v16, v35, add_r(v37, splat(40u32 as u32)), a1, a2);
			v41 = bsl_w(v16, v39, v32);
			v44 = v41;
			break 'b6;
		} else {
			v44 = v32;
			break 'b6;
		}
	}
	return v44;
}

/// `wv_end_rel`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if93b3ad50496045c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v14: u32;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v23: u32;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	'b3: {
		v2 = k;
		v14 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v18 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v14 as u32), a3), splat(0u32 as u32))));
		v21 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v2, v18), 1);
		v23 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v25 = add_r(splat(v23 as u32), mul_r(splat(4u32 as u32), v21));
		v28 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v25), 1);
		v29 = add_r(v28, splat(20u32 as u32));
		v32 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v29), 1);
		v34 = ceq_r(v32, splat(0u32 as u32));
		v35 = bic_r(v2, v34);
		v36 = any(&v35);
		if v36 {
			v38 = i66f0d16b01f4045c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v35, a0, v21, a4);
			v39 = add_r(v38, splat(4u32 as u32));
			v42 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v35, v39), 1);
			v43 = i18bf10a65148881b(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v35, a1, v42);
			v44 = bsl_r(v35, v43, splat(4294967295u32 as u32));
			v47 = v44;
			break 'b3;
		} else {
			v47 = splat(4294967295u32 as u32);
			break 'b3;
		}
	}
	return v47;
}

/// `merge_open`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if93ed881454475ef(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
	i6b6f535f8f4f5d5e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `wv_next`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn if9f50719f0796704(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<2>;
	let mut v9: u32;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v49: u32;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v9 = 0u32;
		v15 = ceq_r(a1, splat(2u32 as u32));
		v16 = and_r(v0, v15);
		v17 = any(&v16);
		if v17 {
			v19 = a0.wrapping_add(8u64);
			v20 = (((v19 as u64)) as *const u64).read_unaligned();
			v21 = a0.wrapping_add(40u64);
			v22 = (((v19 as u64)) as *const u64).read_unaligned();
			v23 = i365157d975139c36(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v16, v20, v21, v22, a3);
			v24 = (((v19 as u64)) as *const u64).read_unaligned();
			v25 = (((v19 as u64)) as *const u64).read_unaligned();
			v26 = i365157d975139c36(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v16, v24, v21, v25, a2);
			v28 = clt_r(v23, v26);
			v29 = bic_r(v16, v28);
			v30 = bsl_r(v29, splat(4294967295u32 as u32), v23);
			(v33, v34) = (v16, v30);
			break 'b3;
		} else {
			(v33, v34) = (v6, splat(v9 as u32));
			break 'b3;
		}
	}
	'b8: {
		v35 = bic_r(v0, v33);
		v36 = any(&v35);
		if v36 {
			'b9: {
				v39 = ceq_r(a1, splat(3u32 as u32));
				v40 = and_r(v35, v39);
				v41 = any(&v40);
				if v41 {
					v46 = add_r(a3, splat(1u32 as u32));
					v49 = (((a0.wrapping_add(40u64).wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v51 = clt_r(v46, splat(v49 as u32));
					v52 = bic_r(v40, v51);
					v54 = bsl_r(v40, bsl_r(v52, splat(4294967295u32 as u32), v46), v34);
					v55 = orr_r(v33, v40);
					(v58, v59) = (v55, v54);
					break 'b9;
				} else {
					(v58, v59) = (v33, v34);
					break 'b9;
				}
			}
			v60 = bic_r(v35, v58);
			v61 = bsl_r(v60, splat(4294967295u32 as u32), v59);
			v44 = v61;
			break 'b8;
		} else {
			v44 = v34;
			break 'b8;
		}
	}
	return v44;
}

/// `k0_pass_keep`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ifa307011711c2147(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
	i8f7939ece6372823(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `wave_join_count_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ifa38045adb9bdbdf(cx: Cx) {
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
	i619a922b81c42282(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_pass_scan_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ifa7ad6ec6d07a3a1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
	let mut v60: u64;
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
	let mut v128: R<4>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	iea5046d70a4e8990(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = (l64(v58)[first(&v52) & 7] as u64);
				v61 = iffbaf2d70bffb8ba(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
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
			if v53 {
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
										v111 = bsl_r(v52, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v52, v103);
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
							v126 = bic_r(v52, v103);
							if v105 {
								v128 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 7] as u32);
						i20a37d332bbbba89(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
						if v53 {
							v137 = v74.wrapping_add(1u32);
							if v53 {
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
		i426fca0a437b39bc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `fx_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ifa8d67ca11f4601d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32, a6: u64) {
	let mut v3: R<2>;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v27: u64;
	v3 = k;
	v22 = (((a1.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
	v24 = (((a1.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
	v26 = (((a1.wrapping_add(368u64) as u64)) as *const u32).read_unaligned();
	v27 = (cx.fp as u64).wrapping_add(3584);
	(((v27.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(a0);
	(((v27.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(a1);
	(((v27.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(a2);
	(((v27.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(a6);
	(((v27.wrapping_add(32u64) as u64)) as *mut u32).write_unaligned(a3);
	(((v27.wrapping_add(36u64) as u64)) as *mut u32).write_unaligned(a4);
	(((v27.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(v22);
	(((v27.wrapping_add(44u64) as u64)) as *mut u32).write_unaligned(v24);
	(((v27.wrapping_add(48u64) as u64)) as *mut u32).write_unaligned(v26);
	(((v27.wrapping_add(52u64) as u64)) as *mut u32).write_unaligned(a5);
	return ;
}

/// `wave_head_settle_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ifae578dfe8a5c1ea(cx: Cx) {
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
	i2274b9c932cc64ce(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_head_col`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ifaff56d6f8ebc366(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u32, a8: u32, a9: u32) -> i64 {
	let mut v2: R<2>;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v39: u32;
	let mut v43: u32;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v58: i64;
	let mut v88: i64;
	let mut v60: u32;
	let mut v67: u32;
	let mut v68: u64;
	let mut v69: u64;
	let mut v71: u64;
	let mut v80: u64;
	let mut v81: i64;
	let mut v86: i64;
	'b3: {
		v2 = k;
		v23 = (((a5.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v24 = a6.wrapping_add(324u64);
		v25 = (((v24 as u64)) as *const u32).read_unaligned();
		v32 = (((a6.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v25.wrapping_mul(a7).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v34 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a1.wrapping_add(((v34.wrapping_add(4u32.wrapping_mul(v32)) as u64))) as u64)) as *const u32).read_unaligned();
		v43 = (((a1.wrapping_add(((v39.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v43 != 0u32)) {
			v46 = (cx.fp as u64).wrapping_add(39168);
			i5e2e2005f810834c(Cx { fp: cx.fp.wrapping_add(57856), ..cx }, v2, a0, a1, a4, a6, a7, a5, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
			v48 = (cx.fp as u64).wrapping_add(77312);
			core::ptr::copy((v48 as u64) as *const u8, (v46 as u64) as *mut u8, 288);
			v50 = (cx.fp as u64).wrapping_add(48640);
			core::ptr::copy((v46 as u64) as *const u8, (v50 as u64) as *mut u8, 288);
			v52 = (cx.fp as u64).wrapping_add(9472);
			core::ptr::copy((v50 as u64) as *const u8, (v52 as u64) as *mut u8, 288);
			v58 = if529aeaeef9bf613(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v2, v52, a8.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9)))));
			v88 = v58;
			break 'b3;
		} else {
			v60 = (((v24 as u64)) as *const u32).read_unaligned();
			v67 = (((a6.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v60.wrapping_mul(a7).wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v68 = (cx.fp as u64).wrapping_add(18944);
			v69 = (cx.fp as u64).wrapping_add(24576);
			id3f89d98c09fa94f(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v2, a0, a2, v67, a3, v23);
			v71 = (cx.fp as u64).wrapping_add(48640);
			core::ptr::copy((v71 as u64) as *const u8, (v69 as u64) as *mut u8, 176);
			core::ptr::copy((v69 as u64) as *const u8, (v68 as u64) as *mut u8, 176);
			v80 = (((a2.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(v67).wrapping_add(0u32))) as u64))) as u64)) as *const u64).read_unaligned();
			v81 = (v80 as i64);
			v86 = i33cd1ab62f1e184f(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v2, a1, v68, v81, a6, a7, a8.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9)))));
			v88 = v86;
			break 'b3;
		}
	}
	return v88;
}

/// `k0_pass_docs_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ifb1747fd7a4d481f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v21: R<2>;
	let mut v76: u32;
	let mut v78: u32;
	let mut v79: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v83: u64;
	let mut v86: u32;
	let mut v90: u32;
	let mut v94: u64;
	let mut v97: u64;
	let mut v103: u64;
	let mut v104: u64;
	let mut v105: u64;
	let mut v106: u32;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v112: u64;
	let mut v117: u32;
	let mut v118: bool;
	let mut v132: R<2>;
	let mut v129: u32;
	let mut v130: bool;
	let mut v123: u32;
	let mut v124: bool;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v136: u32;
	let mut v145: R<2>;
	let mut v141: u32;
	let mut v143: R<2>;
	let mut v150: u32;
	let mut v151: u64;
	let mut v152: u64;
	let mut v154: u64;
	let mut v156: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v161: u64;
	let mut v167: bool;
	let mut v146: R<2>;
	let mut v171: bool;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v180: R<4>;
	let mut v182: u32;
	let mut v183: u64;
	let mut v184: R<4>;
	let mut v187: R<4>;
	let mut v189: u32;
	let mut v191: R<4>;
	let mut v193: R<4>;
	let mut v196: u64;
	let mut v197: R<4>;
	let mut v199: R<4>;
	let mut v200: u64;
	let mut v201: u32;
	let mut v203: u32;
	let mut v204: R<4>;
	let mut v206: u64;
	let mut v209: R<4>;
	let mut v210: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v216: u64;
	let mut v218: u32;
	let mut v224: R<4>;
	let mut v225: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v231: u64;
	let mut v233: u32;
	let mut v239: R<4>;
	let mut v240: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v246: u64;
	let mut v248: u32;
	let mut v254: R<4>;
	let mut v255: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v261: u64;
	let mut v263: u32;
	let mut v269: R<4>;
	let mut v270: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v276: u64;
	let mut v278: u32;
	let mut v284: R<4>;
	let mut v285: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v291: u64;
	let mut v293: u32;
	let mut v299: R<4>;
	let mut v300: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v306: u64;
	let mut v308: u32;
	let mut v314: R<4>;
	let mut v315: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v321: u64;
	let mut v323: u32;
	let mut v329: R<4>;
	let mut v330: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v336: u64;
	let mut v338: u32;
	let mut v344: R<4>;
	let mut v345: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v351: u64;
	let mut v353: u32;
	let mut v359: R<4>;
	let mut v360: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v368: R<4>;
	let mut v369: R<4>;
	let mut v371: R<4>;
	let mut v374: u32;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: bool;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: bool;
	let mut v381: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: bool;
	let mut v382: u32;
	let mut v396: R<4>;
	let mut v397: R<4>;
	let mut v398: R<4>;
	let mut v399: R<4>;
	let mut v400: R<2>;
	let mut v402: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: bool;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v419: R<2>;
	let mut v421: R<2>;
	v21 = k;
	v76 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v78 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v79 = (((a3 as u64)) as *const u32).read_unaligned();
	v80 = (cx.fp as u64).wrapping_add(8704);
	v81 = (cx.fp as u64).wrapping_add(14336);
	iea5046d70a4e8990(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v21, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v83 = (cx.fp as u64).wrapping_add(51712);
	core::ptr::copy((v83 as u64) as *const u8, (v81 as u64) as *mut u8, 176);
	core::ptr::copy((v81 as u64) as *const u8, (v80 as u64) as *mut u8, 176);
	v86 = i84fa93e355e4e6a5(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v21, a5, a3, a29);
	if ((v86 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v90 = i6d82be474b5b26e9(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v21, a5, a3, v86);
			v94 = a1.wrapping_add((((v86.wrapping_mul(v76) as u64)).wrapping_mul(4u64)));
			v97 = a2.wrapping_add(((v86.wrapping_mul(v78) as u64)));
			v103 = ((v86.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v104 = a4.wrapping_add(v103);
			v105 = a5.wrapping_add(v103);
			v106 = a29.wrapping_sub(v90);
			v107 = ceq_r(a30, splat(0u32 as u32));
			v108 = v107;
			v109 = and_r(v21, v108);
			v110 = any(&v109);
			if v110 {
				'b8: {
					v112 = a27.wrapping_add(0u64);
					v117 = (((v104.wrapping_add((((0u32.wrapping_add(v79) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v118 = (v106 >= v117);
					if v118 {
						v132 = splat(if v118 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v129 = (((v105.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v130 = (v129 != 0u32);
							if v130 {
								v145 = splat(if v130 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v141 = (((v105.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v143 = bsl_r(v109, splat(if ((v141 != 0u32)) { u32::MAX } else { 0 }), splat(if v130 { u32::MAX } else { 0 }));
								v145 = v143;
								break 'b13;
							}
						}
						v146 = bsl_r(v109, v145, splat(if v118 { u32::MAX } else { 0 }));
						v132 = v146;
						break 'b8;
					}
				}
				v133 = v132;
				v134 = bic_r(v109, v133);
				v136 = (words2(bsl_r(v134, splat(0u32 as u32), splat(1u32 as u32)))[first(&v109) & 7] as u32);
				(((v112 as u64)) as *mut u32).write_unaligned(v136);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v123 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v124 = (v123 != 0u32);
		if v124 {
			return ;
		} else {
			v150 = (((v94.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v151 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v21, v80, v150);
			v152 = (cx.fp as u64).wrapping_add(34816);
			core::ptr::copy((v80 as u64) as *const u8, (v152 as u64) as *mut u8, 176);
			v154 = (((v97 as u64)) as *const u64).read_unaligned();
			v156 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(41472), ..cx }, v21, v152, ((v154 as u32)));
			v158 = (((v94.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
			v159 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v21, v80, v158);
			v161 = (((v156.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v167 = i0749433bd1feba87(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v21, v105, 2u32, ((436u32.wrapping_add(4u32.wrapping_mul((((v161 as u32)).wrapping_add(1u32)))) as u64)));
			if ((!v167)) {
				return ;
			} else {
				'b18: {
					v171 = (v106 == 0u32);
					if v171 {
						v175 = v107;
						break 'b18;
					} else {
						v175 = splat(if v171 { u32::MAX } else { 0 });
						break 'b18;
					}
				}
				'b21: {
					v176 = v175;
					v177 = and_r(v21, v176);
					v178 = any(&v177);
					if v178 {
						v180 = fla((cx.fp as u64).wrapping_add(22016), 16);
						v182 = (((v94.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v183 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v177, v80, v182);
						v184 = fla((cx.fp as u64).wrapping_add(35072), 16);
						zrob((cx.fp as u64).wrapping_add(35072), &v177, 16);
						{ let i = words2(iota(0)); stj_u64(v177, splat64(v183 as u64), |j| (((cx.fp as u64).wrapping_add(35072)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v187 = fla((cx.fp as u64).wrapping_add(35080), 16);
						v189 = (((v183.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						{ let i = words2(iota(0)); stj_u32(v177, splat(v189 as u32), |j| (((cx.fp as u64).wrapping_add(35080)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v191 = fla((cx.fp as u64).wrapping_add(35840), 16);
						cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(35072), &v177, 16);
						v193 = fla((cx.fp as u64).wrapping_add(22528), 16);
						cpyb((cx.fp as u64).wrapping_add(22528), (cx.fp as u64).wrapping_add(35840), &v177, 16);
						cpyb((cx.fp as u64).wrapping_add(22016), (cx.fp as u64).wrapping_add(22528), &v177, 16);
						v196 = v151.wrapping_add(388u64);
						v197 = fla((cx.fp as u64).wrapping_add(34816), 16);
						cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(22016), &v177, 16);
						v199 = fla((cx.fp as u64).wrapping_add(35840), 24);
						v200 = v159.wrapping_add(332u64);
						v201 = (((v200 as u64)) as *const u32).read_unaligned();
						v203 = v201.wrapping_sub(31u32).wrapping_add(27u32);
						v204 = fla((cx.fp as u64).wrapping_add(36608), 24);
						ib6729b492a9fec16(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v177, v159, v203);
						v206 = (cx.fp as u64).wrapping_add(40960);
						cpy(at((cx.fp as u64).wrapping_add(36608), iota(0), 24), [(v206 as u64); 8], &v177, 24);
						cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(36608), &v177, 24);
						v209 = iea75d15feff161b1(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v177, v199);
						v210 = iea880f5b2a6bf01a(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v177, v197, v199, v209);
						v212 = ceq_r(v210, splat(4294967295u32 as u32));
						v213 = bic_r(v177, v212);
						(((v196 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v213, v210, splat(0u32 as u32)))[last(&v177)] as u32));
						v216 = v151.wrapping_add(392u64);
						cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(22016), &v177, 16);
						v218 = (((v200 as u64)) as *const u32).read_unaligned();
						ib6729b492a9fec16(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v177, v159, v218.wrapping_sub(31u32).wrapping_add(28u32));
						cpy(at((cx.fp as u64).wrapping_add(36608), iota(0), 24), [(v206 as u64); 8], &v177, 24);
						cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(36608), &v177, 24);
						v224 = iea75d15feff161b1(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v177, v199);
						v225 = iea880f5b2a6bf01a(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v177, v197, v199, v224);
						v227 = ceq_r(v225, splat(4294967295u32 as u32));
						v228 = bic_r(v177, v227);
						(((v216 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v228, v225, splat(0u32 as u32)))[last(&v177)] as u32));
						v231 = v151.wrapping_add(396u64);
						cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(22016), &v177, 16);
						v233 = (((v200 as u64)) as *const u32).read_unaligned();
						ib6729b492a9fec16(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v177, v159, v233.wrapping_sub(31u32).wrapping_add(29u32));
						cpy(at((cx.fp as u64).wrapping_add(36608), iota(0), 24), [(v206 as u64); 8], &v177, 24);
						cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(36608), &v177, 24);
						v239 = iea75d15feff161b1(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v177, v199);
						v240 = iea880f5b2a6bf01a(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v177, v197, v199, v239);
						v242 = ceq_r(v240, splat(4294967295u32 as u32));
						v243 = bic_r(v177, v242);
						(((v231 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v243, v240, splat(0u32 as u32)))[last(&v177)] as u32));
						v246 = v151.wrapping_add(400u64);
						cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(22016), &v177, 16);
						v248 = (((v200 as u64)) as *const u32).read_unaligned();
						ib6729b492a9fec16(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v177, v159, v248.wrapping_sub(31u32).wrapping_add(21u32));
						cpy(at((cx.fp as u64).wrapping_add(36608), iota(0), 24), [(v206 as u64); 8], &v177, 24);
						cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(36608), &v177, 24);
						v254 = iea75d15feff161b1(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v177, v199);
						v255 = iea880f5b2a6bf01a(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v177, v197, v199, v254);
						v257 = ceq_r(v255, splat(4294967295u32 as u32));
						v258 = bic_r(v177, v257);
						(((v246 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v258, v255, splat(0u32 as u32)))[last(&v177)] as u32));
						v261 = v151.wrapping_add(404u64);
						cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(22016), &v177, 16);
						v263 = (((v200 as u64)) as *const u32).read_unaligned();
						ib6729b492a9fec16(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v177, v159, v263.wrapping_sub(31u32).wrapping_add(22u32));
						cpy(at((cx.fp as u64).wrapping_add(36608), iota(0), 24), [(v206 as u64); 8], &v177, 24);
						cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(36608), &v177, 24);
						v269 = iea75d15feff161b1(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v177, v199);
						v270 = iea880f5b2a6bf01a(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v177, v197, v199, v269);
						v272 = ceq_r(v270, splat(4294967295u32 as u32));
						v273 = bic_r(v177, v272);
						(((v261 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v273, v270, splat(0u32 as u32)))[last(&v177)] as u32));
						v276 = v151.wrapping_add(408u64);
						cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(22016), &v177, 16);
						v278 = (((v200 as u64)) as *const u32).read_unaligned();
						ib6729b492a9fec16(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v177, v159, v278.wrapping_sub(31u32).wrapping_add(23u32));
						cpy(at((cx.fp as u64).wrapping_add(36608), iota(0), 24), [(v206 as u64); 8], &v177, 24);
						cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(36608), &v177, 24);
						v284 = iea75d15feff161b1(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v177, v199);
						v285 = iea880f5b2a6bf01a(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v177, v197, v199, v284);
						v287 = ceq_r(v285, splat(4294967295u32 as u32));
						v288 = bic_r(v177, v287);
						(((v276 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v288, v285, splat(0u32 as u32)))[last(&v177)] as u32));
						v291 = v151.wrapping_add(412u64);
						cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(22016), &v177, 16);
						v293 = (((v200 as u64)) as *const u32).read_unaligned();
						ib6729b492a9fec16(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v177, v159, v293.wrapping_sub(31u32).wrapping_add(30u32));
						cpy(at((cx.fp as u64).wrapping_add(36608), iota(0), 24), [(v206 as u64); 8], &v177, 24);
						cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(36608), &v177, 24);
						v299 = iea75d15feff161b1(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v177, v199);
						v300 = iea880f5b2a6bf01a(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v177, v197, v199, v299);
						v302 = ceq_r(v300, splat(4294967295u32 as u32));
						v303 = bic_r(v177, v302);
						(((v291 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v303, v300, splat(0u32 as u32)))[last(&v177)] as u32));
						v306 = v151.wrapping_add(416u64);
						cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(22016), &v177, 16);
						v308 = (((v200 as u64)) as *const u32).read_unaligned();
						ib6729b492a9fec16(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v177, v159, v308.wrapping_sub(31u32).wrapping_add(7u32));
						cpy(at((cx.fp as u64).wrapping_add(36608), iota(0), 24), [(v206 as u64); 8], &v177, 24);
						cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(36608), &v177, 24);
						v314 = iea75d15feff161b1(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v177, v199);
						v315 = iea880f5b2a6bf01a(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v177, v197, v199, v314);
						v317 = ceq_r(v315, splat(4294967295u32 as u32));
						v318 = bic_r(v177, v317);
						(((v306 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v318, v315, splat(0u32 as u32)))[last(&v177)] as u32));
						v321 = v151.wrapping_add(420u64);
						cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(22016), &v177, 16);
						v323 = (((v200 as u64)) as *const u32).read_unaligned();
						ib6729b492a9fec16(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v177, v159, v323.wrapping_sub(31u32).wrapping_add(24u32));
						cpy(at((cx.fp as u64).wrapping_add(36608), iota(0), 24), [(v206 as u64); 8], &v177, 24);
						cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(36608), &v177, 24);
						v329 = iea75d15feff161b1(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v177, v199);
						v330 = iea880f5b2a6bf01a(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v177, v197, v199, v329);
						v332 = ceq_r(v330, splat(4294967295u32 as u32));
						v333 = bic_r(v177, v332);
						(((v321 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v333, v330, splat(0u32 as u32)))[last(&v177)] as u32));
						v336 = v151.wrapping_add(424u64);
						cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(22016), &v177, 16);
						v338 = (((v200 as u64)) as *const u32).read_unaligned();
						ib6729b492a9fec16(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v177, v159, v338.wrapping_sub(31u32).wrapping_add(25u32));
						cpy(at((cx.fp as u64).wrapping_add(36608), iota(0), 24), [(v206 as u64); 8], &v177, 24);
						cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(36608), &v177, 24);
						v344 = iea75d15feff161b1(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v177, v199);
						v345 = iea880f5b2a6bf01a(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v177, v197, v199, v344);
						v347 = ceq_r(v345, splat(4294967295u32 as u32));
						v348 = bic_r(v177, v347);
						(((v336 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v348, v345, splat(0u32 as u32)))[last(&v177)] as u32));
						v351 = v151.wrapping_add(428u64);
						cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(22016), &v177, 16);
						v353 = (((v200 as u64)) as *const u32).read_unaligned();
						ib6729b492a9fec16(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v177, v159, v353.wrapping_sub(31u32).wrapping_add(26u32));
						cpy(at((cx.fp as u64).wrapping_add(36608), iota(0), 24), [(v206 as u64); 8], &v177, 24);
						cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(36608), &v177, 24);
						v359 = iea75d15feff161b1(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v177, v199);
						v360 = iea880f5b2a6bf01a(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v177, v197, v199, v359);
						v362 = ceq_r(v360, splat(4294967295u32 as u32));
						v363 = bic_r(v177, v362);
						(((v351 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v363, v360, splat(0u32 as u32)))[last(&v177)] as u32));
						break 'b21;
					} else {
						break 'b21;
					}
				}
				v368 = fla((cx.fp as u64).wrapping_add(22016), 176);
				v369 = fla((cx.fp as u64).wrapping_add(27648), 176);
				i315c69b7a2fbece3(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v21, v80, v156, v159, v106);
				v371 = fla((cx.fp as u64).wrapping_add(47104), 176);
				cpyb((cx.fp as u64).wrapping_add(27648), (cx.fp as u64).wrapping_add(47104), &v21, 176);
				cpyb((cx.fp as u64).wrapping_add(22016), (cx.fp as u64).wrapping_add(27648), &v21, 176);
				v374 = i6af04e5dfd8a66d2(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v21, v80, v156, v106);
				(v376, v377, v378) = (v21, a30, splat(0u32 as u32));
				'l22: loop {
					'b27: {
						v379 = any(&v376);
						if v379 {
							v385 = clt_r(v377, splat(v374 as u32));
							v386 = and_r(v376, v385);
							v387 = any(&v386);
							if v387 {
								'b32: {
									v390 = cne_r(v377, splat(0u32 as u32));
									v391 = v390;
									v392 = and_r(v386, v391);
									v393 = any(&v392);
									if v393 {
										v396 = add64(v368, splat64(8u64 as u64));
										v397 = ld_u64(((cx.fp as u64).wrapping_add(22016).wrapping_add(8u64)) as *const u8, iota(0), 176);
										v398 = add64(v368, splat64(40u64 as u64));
										v399 = ld_u64(((cx.fp as u64).wrapping_add(22016).wrapping_add(8u64)) as *const u8, iota(0), 176);
										v400 = idb52839092a7c6af(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v392, v397, v398, v399, v377);
										v402 = bsl_r(v392, ceq_r(v400, splat(0u32 as u32)), v390);
										v405 = v402;
										break 'b32;
									} else {
										v405 = v390;
										break 'b32;
									}
								}
								'b35: {
									v406 = v405;
									v407 = and_r(v386, v406);
									v408 = any(&v407);
									if v408 {
										v410 = i6d91d214a3c012ae(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v407, v368, v377);
										v411 = bsl_r(v407, v410, v405);
										v414 = v411;
										break 'b35;
									} else {
										v414 = v405;
										break 'b35;
									}
								}
								v415 = v414;
								v416 = bic_r(v386, v415);
								v419 = bsl_r(v386, add_r(v378, bsl_r(v416, splat(0u32 as u32), splat(1u32 as u32))), v378);
								if v387 {
									v421 = add_r(v377, splat(a31 as u32));
									(v376, v377, v378) = (v386, v421, v419);
									continue 'l22;
								} else {
									v381 = v419;
									break 'b27;
								}
							} else {
								v381 = v378;
								break 'b27;
							}
						} else {
							v381 = v378;
							break 'b27;
						}
					}
					v382 = ic39b3d687c59d9bd(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v21, v381, a30, a31, a27);
					if v110 {
						(((v151.wrapping_add(((436u32.wrapping_add(4u32.wrapping_mul(v106)) as u64))) as u64)) as *mut u32).write_unaligned(v382);
						return ;
					} else {
						return ;
					}
				}
			}
		}
	}
}

/// `bloom_x`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ifb28b5d208e2265b(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v8: u32;
	let mut v11: u64;
	let mut v12: u32;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v24: u32;
	let mut v25: bool;
	let mut v29: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: u32;
	let mut v52: u32;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v11 = a0.wrapping_add(24u64);
		v12 = (((v11 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v12)) {
			(v15, v16, v17, v18, v19) = (v1, 0u32, a1, splat(v8 as u32), v5);
			'l3: loop {
				'b7: {
					v24 = (((base_on(&v15, (a0.wrapping_add(((64u32.wrapping_add(v16.wrapping_mul(16u32)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v25 = (v24 == 16u32);
					if v25 {
						v35 = bsl_r(v15, sub_r(v17, splat(1u32 as u32)), v17);
						v37 = bsl_r(v15, ceq_r(v17, splat(0u32 as u32)), splat(if v25 { u32::MAX } else { 0 }));
						(v40, v41) = (v37, v35);
						break 'b7;
					} else {
						(v40, v41) = (splat(if v25 { u32::MAX } else { 0 }), v17);
						break 'b7;
					}
				}
				v42 = v40;
				v43 = and_r(v15, v42);
				v44 = bsl_r(v43, splat(v16 as u32), v18);
				v45 = orr_r(v19, v43);
				v46 = bic_r(v15, v45);
				v47 = any(&v46);
				if v47 {
					v49 = v16.wrapping_add(1u32);
					if v47 {
						v52 = (((v11 as u64)) as *const u32).read_unaligned();
						if ((v49 < v52)) {
							(v15, v16, v17, v18, v19) = (v46, v49, v41, v44, v45);
							continue 'l3;
						} else {
							(v27, v28) = (v45, v44);
							break 'b4;
						}
					} else {
						(v27, v28) = (v45, v44);
						break 'b4;
					}
				} else {
					(v27, v28) = (v45, v44);
					break 'b4;
				}
			}
		} else {
			(v27, v28) = (v5, splat(v8 as u32));
			break 'b4;
		}
	}
	v29 = bic_r(v1, v27);
	return bsl_r(v29, splat(4294967295u32 as u32), v28);
}

/// `intern_made_hash_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ifb45dc3691a7ba99(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v9: R<2>;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v68: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v73: R<2>;
	let mut v78: u32;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v85: u32;
	let mut v86: bool;
	let mut v89: R<2>;
	let mut v101: R<2>;
	let mut v97: u32;
	let mut v99: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v102: R<2>;
	let mut v105: u32;
	let mut v106: u64;
	let mut v107: u64;
	let mut v109: u32;
	let mut v110: u64;
	let mut v111: u64;
	let mut v114: u64;
	let mut v116: u32;
	let mut v118: u64;
	let mut v120: u64;
	let mut v124: u32;
	let mut v125: R<2>;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: R<4>;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v139: R<4>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v148: R<2>;
	let mut v150: R<4>;
	v9 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	iea5046d70a4e8990(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v9, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(39936);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i84fa93e355e4e6a5(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v9, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i6d82be474b5b26e9(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v9, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v68 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v69 = a4.wrapping_add(v68);
			v70 = a5.wrapping_add(v68);
			v73 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v78 = (((v69.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v79 = cge_r(v73, splat(v78 as u32));
			v80 = v79;
			v81 = bic_r(v9, v80);
			v82 = any(&v81);
			if v82 {
				'b8: {
					v85 = (((v70.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v86 = (v85 != 0u32);
					if v86 {
						v101 = splat(if v86 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v97 = (((v70.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v99 = bsl_r(v81, splat(if ((v97 != 0u32)) { u32::MAX } else { 0 }), splat(if v86 { u32::MAX } else { 0 }));
						v101 = v99;
						break 'b8;
					}
				}
				v102 = bsl_r(v81, v101, v79);
				v89 = v102;
				break 'b7;
			} else {
				v89 = v79;
				break 'b7;
			}
		}
		v90 = v89;
		v91 = and_r(v9, v90);
		v92 = bic_r(v9, v91);
		v93 = any(&v92);
		if v93 {
			v105 = (((v62.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v106 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v92, v48, v105);
			v107 = (cx.fp as u64).wrapping_add(20224);
			v109 = (((v62.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v110 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v92, v48, v109);
			v111 = (cx.fp as u64).wrapping_add(23296);
			core::ptr::write_bytes((v111 as u64) as *mut u8, 0, 16);
			(((v111 as u64)) as *mut u64).write_unaligned(v110);
			v114 = (cx.fp as u64).wrapping_add(23304);
			v116 = (((v110.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			(((v114 as u64)) as *mut u32).write_unaligned(v116);
			v118 = (cx.fp as u64).wrapping_add(24064);
			core::ptr::copy((v111 as u64) as *const u8, (v118 as u64) as *mut u8, 16);
			v120 = (cx.fp as u64).wrapping_add(20736);
			core::ptr::copy((v118 as u64) as *const u8, (v120 as u64) as *mut u8, 16);
			core::ptr::copy((v120 as u64) as *const u8, (v107 as u64) as *mut u8, 16);
			v124 = (((v106.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v125 = add_r(splat(v124 as u32), v73);
			v127 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v128 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v92, v48, v127);
			v129 = fla((cx.fp as u64).wrapping_add(21504), 24);
			v130 = i154ce15c33fe8d6b(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v92, v106, v128, v125, v129);
			v132 = ceq_r(v130, R([vdupq_n_u32(0); 2]));
			v133 = and_r(v92, v132);
			v134 = orr_r(v91, v133);
			v135 = bic_r(v92, v134);
			v136 = any(&v135);
			if v136 {
				v139 = iea75d15feff161b1(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v135, v129);
				v140 = iea880f5b2a6bf01a(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v135, splat64(v107 as u64), v129, v139);
				v142 = cne_r(v140, splat(4294967295u32 as u32));
				v143 = and_r(v135, v142);
				v144 = any(&v143);
				if v144 {
					v148 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v125));
					v150 = add64(splat64(v106 as u64), cat_w(v148, R([vdupq_n_u32(0); 2])));
					{ let i = words2(v148); stj_u64(v143, cat_w(v140, R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v106 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					return ;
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

/// `refs_header_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ifb7e0945521d194d(cx: Cx) {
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
	i99748f894d12e6ce(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_head_size_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ifc529c786cd9e0c6(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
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
	let mut v85: R<2>;
	let mut v90: u32;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: u32;
	let mut v133: R<2>;
	let mut v134: u32;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v143: u32;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v150: u64;
	let mut v151: u32;
	let mut v158: u32;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v166: u32;
	let mut v173: u32;
	let mut v174: u32;
	let mut v178: u32;
	let mut v180: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v197: bool;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: bool;
	let mut v192: u32;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v200: R<2>;
	let mut v205: u64;
	let mut v206: bool;
	let mut v224: u32;
	let mut v225: u64;
	let mut v232: R<2>;
	let mut v233: u32;
	let mut v234: bool;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v252: u32;
	v7 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (cx.fp as u64).wrapping_add(7936);
	v58 = (cx.fp as u64).wrapping_add(13568);
	iea5046d70a4e8990(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v60 = (cx.fp as u64).wrapping_add(39424);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = i84fa93e355e4e6a5(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v7, a5, a3, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = i6d82be474b5b26e9(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v7, a5, a3, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v85 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v90 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v91 = cge_r(v85, splat(v90 as u32));
			v92 = v91;
			v93 = bic_r(v7, v92);
			v94 = any(&v93);
			if v94 {
				'b8: {
					v97 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v98 = (v97 != 0u32);
					if v98 {
						v113 = splat(if v98 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v111 = bsl_r(v93, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
						v113 = v111;
						break 'b8;
					}
				}
				v114 = bsl_r(v93, v113, v91);
				v101 = v114;
				break 'b7;
			} else {
				v101 = v91;
				break 'b7;
			}
		}
		v102 = v101;
		v103 = and_r(v7, v102);
		v104 = bic_r(v7, v103);
		v105 = any(&v104);
		if v105 {
			v117 = cne_r(v85, splat(0u32 as u32));
			v118 = and_r(v104, v117);
			v119 = orr_r(v103, v118);
			v120 = bic_r(v104, v119);
			v121 = any(&v120);
			if v121 {
				v125 = (((v71.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v126 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v120, v57, v125);
				v128 = (((v71.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v129 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v120, v57, v128);
				v130 = (((v74 as u64)) as *const u32).read_unaligned();
				(v133, v134, v135, v136) = (v120, 0u32, splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v137 = any(&v133);
						if v137 {
							v143 = (((v126.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v145 = splat(if ((v134 < v143)) { u32::MAX } else { 0 });
							v146 = and_r(v133, v145);
							v147 = any(&v146);
							if v147 {
								'b22: {
									v150 = v126.wrapping_add(324u64);
									v151 = (((v150 as u64)) as *const u32).read_unaligned();
									v158 = (((v126.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v151.wrapping_mul(v134).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
									v161 = splat(if ((v158.wrapping_shr(28u32 as u32) == 6u32)) { u32::MAX } else { 0 });
									v162 = and_r(v146, v161);
									v163 = any(&v162);
									if v163 {
										v166 = (((v150 as u64)) as *const u32).read_unaligned();
										v173 = (((v126.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v166.wrapping_mul(v134).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
										v174 = i5cba2fcc9f8e1e8d(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v162, v129, v173, v130);
										v178 = (((v129.wrapping_add(((v174.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										v180 = bsl_r(v162, add_r(v135, splat(1u32 as u32)), v135);
										v182 = cgt_r(splat(v178 as u32), v136);
										v183 = and_r(v162, v182);
										v184 = bsl_r(v183, splat(v178 as u32), v136);
										(v187, v188) = (v180, v184);
										break 'b22;
									} else {
										(v187, v188) = (v135, v136);
										break 'b22;
									}
								}
								v189 = bic_r(v146, v119);
								v190 = any(&v189);
								if v190 {
									v192 = v134.wrapping_add(1u32);
									(v133, v134, v135, v136) = (v189, v192, v187, v188);
									continue 'l13;
								} else {
									(v139, v140) = (v187, v188);
									break 'b18;
								}
							} else {
								(v139, v140) = (v135, v136);
								break 'b18;
							}
						} else {
							(v139, v140) = (v135, v136);
							break 'b18;
						}
					}
					(v195, v196) = (v120, splat(16u32 as u32));
					'l21: loop {
						'b29: {
							v197 = any(&v195);
							if v197 {
								v211 = clt_r(v196, mul_r(splat(2u32 as u32), v139));
								v212 = and_r(v195, v211);
								v213 = any(&v212);
								if v213 {
									v217 = bsl_r(v212, mul_r(v196, splat(2u32 as u32)), v196);
									v218 = bic_r(v212, v119);
									(v195, v196) = (v218, v217);
									continue 'l21;
								} else {
									break 'b29;
								}
							} else {
								break 'b29;
							}
						}
						v200 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v196));
						v205 = (l64(cat_w(add_r(v200, mul_r(mul_r(splat(8u32 as u32), v140), v196)), R([vdupq_n_u32(0); 2])))[first(&v120) & 7] as u64);
						v206 = i0749433bd1feba87(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v120, v82, 4u32, v205);
						if ((!v206)) {
							return ;
						} else {
							if v121 {
								v224 = (((v71.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v225 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v120, v57, v224);
								(((v225.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v196)[last(&v120)] as u32));
								(((v225.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned((words2(v140)[last(&v120)] as u32));
								(v232, v233) = (v120, 0u32);
								'l34: loop {
									v234 = any(&v232);
									if v234 {
										v238 = clt_r(splat(v233 as u32), mul_r(splat(4u32 as u32), v196));
										v239 = and_r(v232, v238);
										v240 = any(&v239);
										if v240 {
											(((v225.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v233)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
											v248 = bic_r(v239, v119);
											v249 = any(&v248);
											if v249 {
												v252 = v233.wrapping_add(1u32);
												(v232, v233) = (v248, v252);
												continue 'l34;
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

/// `change_rows_clear_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ifc813d8742a4299d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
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
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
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
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	iea5046d70a4e8990(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = iffbaf2d70bffb8ba(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = i9c5f04259e414365(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i20a37d332bbbba89(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i426fca0a437b39bc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}


//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `semi_row`, called.
pub(super) unsafe fn i5559a1e509bbc387(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: bool, a3: R<2>, a4: R<4>) -> R<2> {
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
	let mut v55: u64;
	let mut v56: u32;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v64: u32;
	let mut v66: bool;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v89: R<2>;
	let mut v75: u32;
	let mut v77: u32;
	let mut v78: u32;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v83: u64;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v95: R<4>;
	let mut v99: R<4>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v128: R<2>;
	let mut v102: R<4>;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v130: u32;
	let mut v132: bool;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v107: R<4>;
	let mut v111: R<4>;
	let mut v156: R<2>;
	let mut v141: u64;
	let mut v142: u32;
	let mut v144: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v148: R<2>;
	let mut v149: R<4>;
	let mut v150: u64;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v115: R<2>;
	let mut v119: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v164: R<4>;
	let mut v168: R<4>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v171: R<4>;
	let mut v172: R<4>;
	let mut v173: R<4>;
	let mut v200: u32;
	let mut v202: u32;
	let mut v204: u32;
	let mut v205: R<2>;
	let mut v206: R<4>;
	let mut v207: u64;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v176: R<4>;
	let mut v180: R<4>;
	let mut v215: R<4>;
	let mut v219: R<4>;
	let mut v184: R<2>;
	let mut v188: R<2>;
	let mut v222: R<4>;
	let mut v223: u32;
	let mut v224: u64;
	let mut v225: u32;
	let mut v226: R<4>;
	let mut v227: R<4>;
	let mut v230: R<4>;
	let mut v234: R<4>;
	let mut v238: R<2>;
	let mut v240: R<2>;
	let mut v241: u64;
	let mut v242: u32;
	let mut v243: u32;
	let mut v246: R<4>;
	let mut v250: R<4>;
	let mut v254: R<2>;
	let mut v256: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v267: R<2>;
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
		v54 = id0b63a68993204cb(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, splat(v53 as u32), a3);
		v55 = (cx.fp as u64).wrapping_add(6660);
		v56 = (((v55 as u64)) as *const u32).read_unaligned();
		v57 = id0b63a68993204cb(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, splat(v56 as u32), a3);
		v60 = and_r(v54, ceq_r(v57, R([vdupq_n_u32(0); 2])));
		v61 = and_r(v0, v60);
		v62 = any(&v61);
		if v62 {
			'b6: {
				v64 = (((v19 as u64)) as *const u32).read_unaligned();
				sta_u32(a4, v61, splat(v64 as u32));
				v66 = (!a2);
				if v66 {
					v89 = splat(if v66 { u32::MAX } else { 0 });
					break 'b6;
				} else {
					'b11: {
						v75 = (((v35 as u64)) as *const u32).read_unaligned();
						v77 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
						v78 = (((v19 as u64)) as *const u32).read_unaligned();
						v80 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v81 = i38532465f3514256(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v61, a0, splat(v78 as u32), a3);
						v82 = fla((cx.fp as u64).wrapping_add(16128), 80);
						v83 = (l64(a0)[first(&v61) & 7] as u64);
						v85 = eq64(a0, splat64(v83 as u64));
						v86 = bic_r(v61, v85);
						v87 = any(&v86);
						if v87 {
							i0637b494440bbd62(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v61, a0, v81);
							v95 = fla((cx.fp as u64).wrapping_add(28160), 80);
							cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v61, 80);
							break 'b11;
						} else {
							ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v61, v83, v81);
							v99 = fla((cx.fp as u64).wrapping_add(28160), 80);
							cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v61, 80);
							break 'b11;
						}
					}
					'b20: {
						v102 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v61, v82, a3, splat(v80 as u32));
						v103 = fla((cx.fp as u64).wrapping_add(23296), 368);
						v104 = fla((cx.fp as u64).wrapping_add(35072), 368);
						if v87 {
							iac89018542e8be7f(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v61, a0, splat(v75 as u32), v77, v102);
							v107 = fla((cx.fp as u64).wrapping_add(77824), 368);
							cpyb((cx.fp as u64).wrapping_add(35072), (cx.fp as u64).wrapping_add(77824), &v61, 368);
							break 'b20;
						} else {
							i0840bdd4a08c360f(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v61, v83, splat(v75 as u32), v77, v102);
							v111 = fla((cx.fp as u64).wrapping_add(77824), 368);
							cpyb((cx.fp as u64).wrapping_add(35072), (cx.fp as u64).wrapping_add(77824), &v61, 368);
							break 'b20;
						}
					}
					cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(35072), &v61, 368);
					v115 = ica4d8a07c4503dc4(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v61, v103);
					v119 = bsl_r(v61, cne_r(and_r(cne_r(v115, splat(4294967295u32 as u32)), splat(1)), splat(v52 as u32)), splat(if v66 { u32::MAX } else { 0 }));
					v89 = v119;
					break 'b6;
				}
			}
			v90 = v89;
			v91 = bic_r(v61, v90);
			v92 = bsl_r(v91, splat((0i64 as i32) as u32), splat((-1i64 as i32) as u32));
			(v69, v70) = (v61, v92);
			break 'b5;
		} else {
			(v69, v70) = (v6, splat(v16 as u32));
			break 'b5;
		}
	}
	'b14: {
		v71 = bic_r(v0, v69);
		v72 = any(&v71);
		if v72 {
			'b19: {
				v121 = ceq_r(v54, R([vdupq_n_u32(0); 2]));
				v123 = and_r(v57, v121);
				v124 = and_r(v71, v123);
				v125 = any(&v124);
				if v125 {
					'b21: {
						v130 = (((v55 as u64)) as *const u32).read_unaligned();
						sta_u32(a4, v124, splat(v130 as u32));
						v132 = (!a2);
						if v132 {
							v156 = splat(if v132 { u32::MAX } else { 0 });
							break 'b21;
						} else {
							'b26: {
								v141 = (cx.fp as u64).wrapping_add(7172);
								v142 = (((v141 as u64)) as *const u32).read_unaligned();
								v144 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
								v145 = (((v55 as u64)) as *const u32).read_unaligned();
								v147 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v148 = i38532465f3514256(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v124, a0, splat(v145 as u32), a3);
								v149 = fla((cx.fp as u64).wrapping_add(16128), 80);
								v150 = (l64(a0)[first(&v124) & 7] as u64);
								v152 = eq64(a0, splat64(v150 as u64));
								v153 = bic_r(v124, v152);
								v154 = any(&v153);
								if v154 {
									i0637b494440bbd62(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v124, a0, v148);
									v164 = fla((cx.fp as u64).wrapping_add(28160), 80);
									cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v124, 80);
									break 'b26;
								} else {
									ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v124, v150, v148);
									v168 = fla((cx.fp as u64).wrapping_add(28160), 80);
									cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v124, 80);
									break 'b26;
								}
							}
							'b33: {
								v171 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v124, v149, a3, splat(v147 as u32));
								v172 = fla((cx.fp as u64).wrapping_add(23296), 368);
								v173 = fla((cx.fp as u64).wrapping_add(35072), 368);
								if v154 {
									iac89018542e8be7f(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v124, a0, splat(v142 as u32), v144, v171);
									v176 = fla((cx.fp as u64).wrapping_add(77824), 368);
									cpyb((cx.fp as u64).wrapping_add(35072), (cx.fp as u64).wrapping_add(77824), &v124, 368);
									break 'b33;
								} else {
									i0840bdd4a08c360f(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v124, v150, splat(v142 as u32), v144, v171);
									v180 = fla((cx.fp as u64).wrapping_add(77824), 368);
									cpyb((cx.fp as u64).wrapping_add(35072), (cx.fp as u64).wrapping_add(77824), &v124, 368);
									break 'b33;
								}
							}
							cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(35072), &v124, 368);
							v184 = ica4d8a07c4503dc4(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v124, v172);
							v188 = bsl_r(v124, cne_r(and_r(cne_r(v184, splat(4294967295u32 as u32)), splat(1)), splat(v52 as u32)), splat(if v132 { u32::MAX } else { 0 }));
							v156 = v188;
							break 'b21;
						}
					}
					v157 = v156;
					v158 = bic_r(v124, v157);
					v160 = bsl_r(v124, bsl_r(v158, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)), v70);
					v161 = orr_r(v69, v124);
					(v135, v136) = (v161, v160);
					break 'b19;
				} else {
					(v135, v136) = (v69, v70);
					break 'b19;
				}
			}
			v137 = bic_r(v71, v135);
			v138 = any(&v137);
			if v138 {
				v192 = orr_r(v121, splat(if ((!a2)) { u32::MAX } else { 0 }));
				v193 = and_r(v137, v192);
				v194 = bsl_r(v193, splat((0i64 as i32) as u32), v136);
				v195 = orr_r(v135, v193);
				v196 = bic_r(v137, v195);
				v197 = any(&v196);
				if v197 {
					'b34: {
						v200 = (((v55 as u64)) as *const u32).read_unaligned();
						sta_u32(a4, v196, splat(v200 as u32));
						v202 = (((v55 as u64)) as *const u32).read_unaligned();
						v204 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v205 = i38532465f3514256(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v196, a0, splat(v202 as u32), a3);
						v206 = fla((cx.fp as u64).wrapping_add(16128), 80);
						v207 = (l64(a0)[first(&v196) & 7] as u64);
						v209 = eq64(a0, splat64(v207 as u64));
						v210 = bic_r(v196, v209);
						v211 = any(&v210);
						if v211 {
							i0637b494440bbd62(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v196, a0, v205);
							v215 = fla((cx.fp as u64).wrapping_add(28160), 80);
							cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v196, 80);
							break 'b34;
						} else {
							ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v196, v207, v205);
							v219 = fla((cx.fp as u64).wrapping_add(28160), 80);
							cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v196, 80);
							break 'b34;
						}
					}
					'b37: {
						v222 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v196, v206, a3, splat(v204 as u32));
						v223 = (((v35 as u64)) as *const u32).read_unaligned();
						v224 = a1.wrapping_add(44u64);
						v225 = (((v224 as u64)) as *const u32).read_unaligned();
						v226 = fla((cx.fp as u64).wrapping_add(23296), 368);
						v227 = fla((cx.fp as u64).wrapping_add(35072), 368);
						if v211 {
							iac89018542e8be7f(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v196, a0, splat(v223 as u32), v225, v222);
							v230 = fla((cx.fp as u64).wrapping_add(77824), 368);
							cpyb((cx.fp as u64).wrapping_add(35072), (cx.fp as u64).wrapping_add(77824), &v196, 368);
							break 'b37;
						} else {
							i0840bdd4a08c360f(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v196, v207, splat(v223 as u32), v225, v222);
							v234 = fla((cx.fp as u64).wrapping_add(77824), 368);
							cpyb((cx.fp as u64).wrapping_add(35072), (cx.fp as u64).wrapping_add(77824), &v196, 368);
							break 'b37;
						}
					}
					'b40: {
						cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(35072), &v196, 368);
						v238 = ica4d8a07c4503dc4(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v196, v226);
						v240 = and_r(cne_r(v238, splat(4294967295u32 as u32)), splat(1));
						v241 = (cx.fp as u64).wrapping_add(7172);
						v242 = (((v241 as u64)) as *const u32).read_unaligned();
						v243 = (((v224 as u64)) as *const u32).read_unaligned();
						if v211 {
							iac89018542e8be7f(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v196, a0, splat(v242 as u32), v243, v222);
							v246 = fla((cx.fp as u64).wrapping_add(77824), 368);
							cpyb((cx.fp as u64).wrapping_add(35072), (cx.fp as u64).wrapping_add(77824), &v196, 368);
							break 'b40;
						} else {
							i0840bdd4a08c360f(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v196, v207, splat(v242 as u32), v243, v222);
							v250 = fla((cx.fp as u64).wrapping_add(77824), 368);
							cpyb((cx.fp as u64).wrapping_add(35072), (cx.fp as u64).wrapping_add(77824), &v196, 368);
							break 'b40;
						}
					}
					cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(35072), &v196, 368);
					v254 = ica4d8a07c4503dc4(Cx { fp: cx.fp.wrapping_add(47616), ..cx }, v196, v226);
					v256 = and_r(cne_r(v254, splat(4294967295u32 as u32)), splat(1));
					v258 = ceq_r(v256, v240);
					v259 = and_r(v196, v258);
					v260 = bsl_r(v259, splat((0i64 as i32) as u32), v194);
					v261 = orr_r(v195, v259);
					v262 = bic_r(v196, v261);
					v264 = cne_r(v256, splat(v52 as u32));
					v265 = bic_r(v262, v264);
					v267 = bsl_r(v262, bsl_r(v265, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32)), v260);
					v128 = v267;
					break 'b14;
				} else {
					v128 = v194;
					break 'b14;
				}
			} else {
				v128 = v136;
				break 'b14;
			}
		} else {
			v128 = v70;
			break 'b14;
		}
	}
	return v128;
}

/// `ch_key_step`, called.
pub(super) unsafe fn i555d8d70348c7656(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v18: R<2>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	v3 = k;
	v11 = ia0867e30c7c0f04f(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, a1, a2, true, (0i64 as i64), (0i64 as i64));
	(v13, v14, v15) = (v3, splat(0u32 as u32), v11);
	'l1: loop {
		'b6: {
			v16 = any(&v13);
			if v16 {
				v20 = clt_r(v14, a3);
				v23 = and_r(v20, cne_r(v15, splat(4294967295u32 as u32)));
				v24 = and_r(v13, v23);
				v25 = any(&v24);
				if v25 {
					v28 = i888f2e8d36c8078e(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v24, a0, v15);
					v29 = i1cf0ff684439e4b4(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v24, a0, v15);
					v30 = i75892ae2c06c1847(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v24, a0, a1, a2, false, v28, v29);
					v31 = bsl_r(v24, v30, v15);
					if v25 {
						v35 = bsl_r(v24, add_r(v14, splat(1u32 as u32)), v14);
						(v13, v14, v15) = (v24, v35, v31);
						continue 'l1;
					} else {
						v18 = v31;
						break 'b6;
					}
				} else {
					v18 = v15;
					break 'b6;
				}
			} else {
				v18 = v15;
				break 'b6;
			}
		}
		return v18;
	}
}

/// `wave_source_scan_items`'s chunk of every lane.
pub(super) unsafe fn i557cca0fca78c1b0(cx: Cx) {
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
	i45d5540155f6ff71(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_bound`, called.
pub(super) unsafe fn i55a4147d6721abce(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<2>, a9: R<2>, a10: u32) -> R<2> {
	let mut v3: R<2>;
	let mut v15: R<2>;
	let mut v19: u32;
	let mut v29: u64;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v48: u64;
	let mut v49: u32;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v58: u32;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v143: R<4>;
	let mut v145: R<4>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v110: u32;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v118: R<4>;
	let mut v119: R<4>;
	let mut v121: R<4>;
	let mut v127: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v163: R<4>;
	let mut v165: R<4>;
	let mut v167: R<4>;
	let mut v169: R<4>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v182: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v193: R<2>;
	let mut v194: R<2>;
	'b3: {
		v3 = k;
		v15 = R([vdupq_n_u32(0); 2]);
		v19 = 0u32;
		v29 = (((a6.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v32 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v3, a9), 1);
		v33 = ceq_r(v32, splat(6u32 as u32));
		v36 = orr_r(v33, ceq_r(v32, splat(8u32 as u32)));
		v37 = and_r(v3, v36);
		v38 = any(&v37);
		if v38 {
			v40 = i4dcc2dcdac4b48f3(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v37, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, 0u64, 0u32);
			(v43, v44) = (v37, v40);
			break 'b3;
		} else {
			(v43, v44) = (v15, splat(v19 as u32));
			break 'b3;
		}
	}
	'b8: {
		v45 = bic_r(v3, v43);
		v46 = any(&v45);
		if v46 {
			'b11: {
				v48 = a7.wrapping_add(324u64);
				v49 = (((v48 as u64)) as *const u32).read_unaligned();
				v53 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v49 as u32), a8), splat(0u32 as u32))));
				v56 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v45, v53), 1);
				v58 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
				v60 = add_r(splat(v58 as u32), mul_r(splat(4u32 as u32), v56));
				v63 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v45, v60), 1);
				v64 = add_r(v63, splat(20u32 as u32));
				v67 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v45, v64), 1);
				v69 = ceq_r(v67, splat(0u32 as u32));
				v70 = and_r(v45, v69);
				v71 = any(&v70);
				if v71 {
					v76 = ceq_r(v32, splat(3u32 as u32));
					v79 = orr_r(v76, ceq_r(v32, splat(4u32 as u32)));
					v80 = and_r(v70, v79);
					v81 = bsl_r(v80, splat(1u32 as u32), v44);
					v82 = orr_r(v43, v80);
					v83 = bic_r(v70, v82);
					v84 = any(&v83);
					if v84 {
						'b16: {
							v92 = cne_r(v32, splat(1u32 as u32));
							v95 = and_r(v92, cne_r(v32, splat(2u32 as u32)));
							v96 = and_r(v83, v95);
							v97 = any(&v96);
							if v97 {
								v100 = i4dcc2dcdac4b48f3(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v96, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, 0u64, 0u32);
								v101 = bsl_r(v96, v100, v81);
								v102 = orr_r(v82, v96);
								(v105, v106) = (v102, v101);
								break 'b16;
							} else {
								(v105, v106) = (v82, v81);
								break 'b16;
							}
						}
						v107 = bic_r(v83, v105);
						v108 = any(&v107);
						if v108 {
							v110 = (((v48 as u64)) as *const u32).read_unaligned();
							v114 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v110 as u32), a8), splat(1u32 as u32))));
							v117 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v107, v114), 1);
							v118 = fla((cx.fp as u64).wrapping_add(10240), 176);
							v119 = fla((cx.fp as u64).wrapping_add(15872), 176);
							i91c0ea4b911f07e5(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v107, a0, a2, v117, a3, v29);
							v121 = fla((cx.fp as u64).wrapping_add(47616), 176);
							cpyb((cx.fp as u64).wrapping_add(15872), (cx.fp as u64).wrapping_add(47616), &v107, 176);
							cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(15872), &v107, 176);
							v127 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v117), splat(0u32 as u32))));
							v130 = ld_u64((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v107, v127), 1);
							v132 = id7c2627ae42605fd(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v107, splat64(a1 as u64), v118, v130, splat64(a7 as u64), a8, a9);
							v133 = bsl_r(v107, v132, v106);
							v134 = orr_r(v105, v107);
							(v87, v88) = (v134, v133);
							break 'b11;
						} else {
							(v87, v88) = (v105, v106);
							break 'b11;
						}
					} else {
						(v87, v88) = (v82, v81);
						break 'b11;
					}
				} else {
					(v87, v88) = (v43, v44);
					break 'b11;
				}
			}
			v89 = bic_r(v45, v87);
			v90 = any(&v89);
			if v90 {
				'b21: {
					v138 = ceq_r(v32, splat(1u32 as u32));
					v139 = and_r(v89, v138);
					v140 = any(&v139);
					if v140 {
						v143 = fla((cx.fp as u64).wrapping_add(9984), 288);
						i322871dc8637b567(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v139, a0, a1, a4, a7, a8, a6);
						v145 = fla((cx.fp as u64).wrapping_add(47616), 288);
						cpyb((cx.fp as u64).wrapping_add(9984), (cx.fp as u64).wrapping_add(47616), &v139, 288);
						v147 = i0a8c38b8ccc4cce8(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v139, v143, a9);
						v148 = bsl_r(v139, v147, v88);
						v149 = orr_r(v87, v139);
						(v152, v153) = (v149, v148);
						break 'b21;
					} else {
						(v152, v153) = (v87, v88);
						break 'b21;
					}
				}
				v154 = bic_r(v89, v152);
				v155 = any(&v154);
				if v155 {
					'b26: {
						v158 = ceq_r(v32, splat(2u32 as u32));
						v159 = and_r(v154, v158);
						v160 = any(&v159);
						if v160 {
							v163 = fla((cx.fp as u64).wrapping_add(19200), 4);
							{ let i = words2(iota(0)); stj_u32(v159, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(19200)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v165 = fla((cx.fp as u64).wrapping_add(19456), 4);
							{ let i = words2(iota(0)); stj_u32(v159, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(19456)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v167 = fla((cx.fp as u64).wrapping_add(19712), 288);
							i322871dc8637b567(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v159, a0, a1, a4, a7, a8, a6);
							v169 = fla((cx.fp as u64).wrapping_add(47616), 288);
							cpyb((cx.fp as u64).wrapping_add(19712), (cx.fp as u64).wrapping_add(47616), &v159, 288);
							v171 = i34039e8aa5311ee0(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v159, v167, a9, v163, v165);
							v172 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(19200)) as *const u32).add(4 * r))));
							v173 = bsl_r(v159, v172, v153);
							v174 = orr_r(v152, v159);
							(v177, v178) = (v174, v173);
							break 'b26;
						} else {
							(v177, v178) = (v152, v153);
							break 'b26;
						}
					}
					v179 = bic_r(v154, v177);
					v180 = any(&v179);
					if v180 {
						v182 = ceq_r(v32, splat(3u32 as u32));
						v185 = orr_r(v182, ceq_r(v32, splat(4u32 as u32)));
						v186 = and_r(v179, v185);
						v187 = bsl_r(v186, splat(1u32 as u32), v178);
						v188 = orr_r(v177, v186);
						v189 = bic_r(v179, v188);
						v190 = any(&v189);
						if v190 {
							v193 = i4dcc2dcdac4b48f3(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v189, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, 0u64, 0u32);
							v194 = bsl_r(v189, v193, v187);
							v74 = v194;
							break 'b8;
						} else {
							v74 = v187;
							break 'b8;
						}
					} else {
						v74 = v178;
						break 'b8;
					}
				} else {
					v74 = v153;
					break 'b8;
				}
			} else {
				v74 = v88;
				break 'b8;
			}
		} else {
			v74 = v44;
			break 'b8;
		}
	}
	return v74;
}

/// `layer_of`, called.
pub(super) unsafe fn i55fc0f37df2d9e81(cx: Cx, k: R<2>, a0: u64, a1: u32) {
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: u64;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v49: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v66: R<4>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v84: R<2>;
	let mut v86: R<4>;
	let mut v88: R<2>;
	let mut v90: R<4>;
	let mut v93: R<4>;
	let mut v95: R<4>;
	let mut v97: R<4>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v105: R<4>;
	let mut v107: R<4>;
	let mut v109: R<4>;
	let mut v113: R<4>;
	let mut v115: R<4>;
	let mut v119: R<4>;
	let mut v121: R<4>;
	let mut v125: R<4>;
	let mut v126: R<4>;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v134: R<4>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<4>;
	let mut v140: R<4>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<4>;
	let mut v151: R<4>;
	let mut v152: R<2>;
	let mut v154: R<4>;
	let mut v155: R<4>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<4>;
	let mut v165: R<2>;
	let mut v168: R<4>;
	let mut v169: R<4>;
	let mut v170: R<2>;
	let mut v172: R<4>;
	let mut v174: R<2>;
	let mut v176: R<4>;
	let mut v179: R<4>;
	'b3: {
		v21 = k;
		v24 = R([vdupq_n_u32(0); 2]);
		v30 = i61582eca893e5f8f(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0, a1);
		v31 = fla((cx.fp as u64).wrapping_add(6216), 80);
		v32 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0);
		{ let i = words2(iota(0)); stj_u64(v21, splat64(v32 as u64), |j| (((cx.fp as u64).wrapping_add(6216)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v35 = lda_u32(add64(v30, splat64(328u64 as u64)), v21);
		v37 = ceq_r(v35, splat(810440018u32 as u32));
		v38 = and_r(v21, v37);
		v39 = any(&v38);
		if v39 {
			v41 = fla((cx.fp as u64).wrapping_add(6208), 80);
			{ let i = words2(iota(0)); stj_u8(v38, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(6208)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v43 = fla((cx.fp as u64).wrapping_add(6144), 80);
			{ let i = words2(iota(0)); stj_u64(v38, v30, |j| (((cx.fp as u64).wrapping_add(6144)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v45 = fla((cx.fp as u64).wrapping_add(6152), 80);
			{ let i = words2(iota(0)); stj_u64(v38, v30, |j| (((cx.fp as u64).wrapping_add(6152)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v47 = fla((cx.fp as u64).wrapping_add(6160), 80);
			{ let i = words2(iota(0)); stj_u64(v38, v30, |j| (((cx.fp as u64).wrapping_add(6160)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v49 = fla((cx.fp as u64).wrapping_add(6196), 80);
			v51 = lda_u32(add64(v30, splat64(64u64 as u64)), v38);
			v52 = ceq_r(v51, splat(809911634u32 as u32));
			v53 = v52;
			v54 = and_r(v38, v53);
			v56 = lda_u32(add64(v30, splat64(68u64 as u64)), v54);
			v59 = and_r(v52, cgt_r(v56, splat(0u32 as u32)));
			v60 = and_r(v38, v59);
			v61 = bic_r(v38, v59);
			v63 = lda_u32(add64(v30, splat64(72u64 as u64)), v60);
			{ let i = words2(iota(0)); stj_u32(v38, bsl_r(v61, splat(4294967295u32 as u32), v63), |j| (((cx.fp as u64).wrapping_add(6196)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v66 = fla((cx.fp as u64).wrapping_add(6188), 80);
			v67 = ld_u32(((cx.fp as u64).wrapping_add(6196)) as *const u8, iota(0), 80);
			v68 = i6520cbf02770c0e5(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v38, a0, v67);
			{ let i = words2(iota(0)); stj_u32(v38, v68, |j| (((cx.fp as u64).wrapping_add(6188)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v70 = fla((cx.fp as u64).wrapping_add(6192), 80);
			v71 = ld_u32(((cx.fp as u64).wrapping_add(6188)) as *const u8, iota(0), 80);
			v73 = lda_u32(add64(v30, splat64(336u64 as u64)), v38);
			v75 = lda_u32(add64(v30, splat64(332u64 as u64)), v38);
			v77 = clt_r(v73, v75);
			v78 = bic_r(v38, v77);
			{ let i = words2(iota(0)); stj_u32(v38, add_r(v71, bsl_r(v78, v75, v73)), |j| (((cx.fp as u64).wrapping_add(6192)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v82 = fla((cx.fp as u64).wrapping_add(6200), 80);
			v83 = add64(v30, splat64(344u64 as u64));
			v84 = lda_u32(v83, v38);
			{ let i = words2(iota(0)); stj_u32(v38, v84, |j| (((cx.fp as u64).wrapping_add(6200)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v86 = fla((cx.fp as u64).wrapping_add(6204), 80);
			v88 = lda_u32(add64(v30, splat64(348u64 as u64)), v38);
			{ let i = words2(iota(0)); stj_u32(v38, v88, |j| (((cx.fp as u64).wrapping_add(6204)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v90 = fla((cx.fp as u64).wrapping_add(6168), 80);
			{ let i = words2(iota(0)); stj_u64(v38, add64(v83, splat64(48u64 as u64)), |j| (((cx.fp as u64).wrapping_add(6168)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v93 = fla((cx.fp as u64).wrapping_add(6176), 80);
			{ let i = words2(iota(0)); stj_u64(v38, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6176)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v95 = fla((cx.fp as u64).wrapping_add(6184), 80);
			{ let i = words2(iota(0)); stj_u32(v38, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6184)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v97 = fla((cx.fp as u64).wrapping_add(8704), 80);
			cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(6144), &v38, 80);
			v101 = v38;
			break 'b3;
		} else {
			v101 = v24;
			break 'b3;
		}
	}
	v102 = bic_r(v21, v101);
	v103 = any(&v102);
	if v103 {
		v105 = fla((cx.fp as u64).wrapping_add(6208), 80);
		{ let i = words2(iota(0)); stj_u8(v102, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(6208)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v107 = fla((cx.fp as u64).wrapping_add(6144), 80);
		v109 = lda_u64(add64(v30, splat64(336u64 as u64)), v102);
		{ let i = words2(iota(0)); stj_u64(v102, add64(v30, v109), |j| (((cx.fp as u64).wrapping_add(6144)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v113 = fla((cx.fp as u64).wrapping_add(6152), 80);
		v115 = lda_u64(add64(v30, splat64(344u64 as u64)), v102);
		{ let i = words2(iota(0)); stj_u64(v102, add64(v30, v115), |j| (((cx.fp as u64).wrapping_add(6152)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v119 = fla((cx.fp as u64).wrapping_add(6160), 80);
		v121 = lda_u64(add64(v30, splat64(352u64 as u64)), v102);
		{ let i = words2(iota(0)); stj_u64(v102, add64(v30, v121), |j| (((cx.fp as u64).wrapping_add(6160)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v125 = fla((cx.fp as u64).wrapping_add(6188), 80);
		v126 = ld_u64(((cx.fp as u64).wrapping_add(6144)) as *const u8, iota(0), 80);
		v128 = lda_u32(add64(v126, splat64(8u64 as u64)), v102);
		{ let i = words2(iota(0)); stj_u32(v102, v128, |j| (((cx.fp as u64).wrapping_add(6188)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v130 = fla((cx.fp as u64).wrapping_add(6184), 80);
		v132 = lda_u32(add64(v30, splat64(444u64 as u64)), v102);
		{ let i = words2(iota(0)); stj_u32(v102, v132, |j| (((cx.fp as u64).wrapping_add(6184)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v134 = fla((cx.fp as u64).wrapping_add(6176), 80);
		v135 = ld_u32(((cx.fp as u64).wrapping_add(6184)) as *const u8, iota(0), 80);
		v136 = cne_r(v135, splat(0u32 as u32));
		v137 = v136;
		v138 = and_r(v102, v137);
		v139 = add64(v30, splat64(392u64 as u64));
		v140 = lda_u64(v139, v138);
		v143 = and_r(v136, ne64(v140, splat64(0u64 as u64)));
		v144 = and_r(v102, v143);
		v145 = bic_r(v102, v143);
		v146 = lda_u64(v139, v144);
		{ let i = words2(iota(0)); stj_u64(v102, bsl_w(v145, splat64(0u64 as u64), add64(v30, v146)), |j| (((cx.fp as u64).wrapping_add(6176)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v151 = fla((cx.fp as u64).wrapping_add(6192), 80);
		v152 = ifbd28d874d0349d0(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v102, v30);
		{ let i = words2(iota(0)); stj_u32(v102, v152, |j| (((cx.fp as u64).wrapping_add(6192)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v154 = fla((cx.fp as u64).wrapping_add(6196), 80);
		v155 = ld_u64(((cx.fp as u64).wrapping_add(6144)) as *const u8, iota(0), 80);
		v157 = lda_u32(add64(v155, splat64(4u64 as u64)), v102);
		v160 = cne_r(and_r(v157, splat(64u32 as u32)), splat(0u32 as u32));
		v161 = and_r(v102, v160);
		v162 = bic_r(v102, v160);
		v163 = ld_u64(((cx.fp as u64).wrapping_add(6144)) as *const u8, iota(0), 80);
		v165 = lda_u32(add64(v163, splat64(208u64 as u64)), v161);
		{ let i = words2(iota(0)); stj_u32(v102, bsl_r(v162, splat(4294967295u32 as u32), v165), |j| (((cx.fp as u64).wrapping_add(6196)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v168 = fla((cx.fp as u64).wrapping_add(6200), 80);
		v169 = add64(v30, splat64(432u64 as u64));
		v170 = lda_u32(v169, v102);
		{ let i = words2(iota(0)); stj_u32(v102, v170, |j| (((cx.fp as u64).wrapping_add(6200)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v172 = fla((cx.fp as u64).wrapping_add(6204), 80);
		v174 = lda_u32(add64(v30, splat64(436u64 as u64)), v102);
		{ let i = words2(iota(0)); stj_u32(v102, v174, |j| (((cx.fp as u64).wrapping_add(6204)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v176 = fla((cx.fp as u64).wrapping_add(6168), 80);
		{ let i = words2(iota(0)); stj_u64(v102, add64(v169, splat64(48u64 as u64)), |j| (((cx.fp as u64).wrapping_add(6168)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v179 = fla((cx.fp as u64).wrapping_add(8704), 80);
		cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(6144), &v102, 80);
		return ;
	} else {
		return ;
	}
}

/// `plan_lines_list`'s chunk of every lane.
pub(super) unsafe fn i5616a1fa8e75332b(cx: Cx) {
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
	ib51a6356da9f5c73(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `text_ascii`, called.
pub(super) unsafe fn i563a8c3082c7adc0(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: u32;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v30: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v57: R<2>;
	'b4: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v6 = 0u32;
		v10 = (l64(a0)[first(&v0) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			v16 = add_r(a1, splat(a3 as u32));
			v18 = clt_r(v16, a2);
			v19 = bic_r(v0, v18);
			v20 = bsl_r(v19, a2, v16);
			(v26, v27, v28, v29) = (v0, a1, splat(v6 as u32), v5);
			'l3: loop {
				'b9: {
					v30 = any(&v26);
					if v30 {
						v38 = clt_r(v27, v20);
						v39 = and_r(v26, v38);
						v40 = any(&v39);
						if v40 {
							v45 = lda_u8(add64(a0, cat_w(v27, R([vdupq_n_u32(0); 2]))), v39);
							v48 = cge_r(v45, splat(128u32 as u32));
							v49 = and_r(v39, v48);
							v50 = bsl_r(v49, splat(4294967295u32 as u32), v28);
							v51 = orr_r(v29, v49);
							v52 = bic_r(v39, v51);
							v53 = any(&v52);
							if v53 {
								v57 = bsl_r(v52, add_r(v27, splat(1u32 as u32)), v27);
								(v26, v27, v28, v29) = (v52, v57, v50, v51);
								continue 'l3;
							} else {
								(v32, v33) = (v51, v50);
								break 'b9;
							}
						} else {
							(v32, v33) = (v29, v28);
							break 'b9;
						}
					} else {
						(v32, v33) = (v29, v28);
						break 'b9;
					}
				}
				v34 = bic_r(v0, v32);
				v35 = bsl_r(v34, v20, v33);
				v24 = v35;
				break 'b4;
			}
		} else {
			v22 = ibd56e14355c61bad(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v10, a1, a2, a3);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `clif_tape_first_child`, called.
pub(super) unsafe fn i563dfa148b9776ac(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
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
				v31 = lda_u32(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
				v33 = ceq_r(v31, splat(17u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = i5f3e574e397c72bb(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v34, a0, a1, a2, a3);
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
				v49 = i4a87a38e5738070b(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v46, a0, a1, a2, a3);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = ifc725ecf8792c46c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, v20, a3);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `probe_next`, called.
pub(super) unsafe fn i56492465e2f5d7e6(cx: Cx, k: R<2>, a0: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v4: R<2>;
	let mut v20: u32;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v44: u32;
	let mut v45: bool;
	let mut v49: u32;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v59: u64;
	let mut v60: u32;
	let mut v61: u32;
	let mut v62: u64;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v68: u64;
	let mut v74: u32;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v159: u32;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v147: u64;
	let mut v148: u32;
	let mut v334: u64;
	let mut v335: u32;
	let mut v97: u32;
	let mut v99: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v166: u64;
	let mut v168: u32;
	let mut v169: u32;
	let mut v170: u32;
	let mut v175: R<2>;
	let mut v172: u32;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v111: u64;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v108: R<2>;
	let mut v176: u32;
	let mut v179: u64;
	let mut v181: u32;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v186: u32;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v195: u32;
	let mut v197: u64;
	let mut v199: u32;
	let mut v204: u32;
	let mut v206: u32;
	let mut v343: u32;
	let mut v122: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v225: u32;
	let mut v226: bool;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v209: u64;
	let mut v211: u32;
	let mut v213: u64;
	let mut v215: u32;
	let mut v217: u64;
	let mut v218: u32;
	let mut v219: R<4>;
	let mut v221: R<2>;
	let mut v223: u32;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v129: u64;
	let mut v235: u32;
	let mut v236: R<2>;
	let mut v238: R<2>;
	let mut v241: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v134: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v327: u32;
	let mut v328: u32;
	let mut v246: u32;
	let mut v248: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: bool;
	let mut v257: u32;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v275: u64;
	let mut v279: R<2>;
	let mut v285: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v288: R<2>;
	let mut v291: u32;
	let mut v293: u32;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: bool;
	let mut v301: u64;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v312: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: bool;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v319: u64;
	let mut v324: R<2>;
	v2 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v20 = 0u32;
	(v31, v32, v33) = (v2, v4, splat(v20 as u32));
	'l1: loop {
		(v35, v36, v37) = (v31, v32, v33);
		'l2: loop {
			'b7: {
				v38 = any(&v35);
				if v38 {
					'b8: {
						v44 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v45 = (v44 == 3u32);
						if v45 {
							v49 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
							v51 = bsl_r(v35, splat(if ((v49 != 0u32)) { u32::MAX } else { 0 }), splat(if v45 { u32::MAX } else { 0 }));
							v54 = v51;
							break 'b8;
						} else {
							v54 = splat(if v45 { u32::MAX } else { 0 });
							break 'b8;
						}
					}
					v55 = v54;
					v56 = and_r(v35, v55);
					v57 = any(&v56);
					if v57 {
						'b23: {
							v59 = a0.wrapping_add(328u64);
							v60 = (((v59 as u64)) as *const u32).read_unaligned();
							v61 = v60.wrapping_sub(1u32);
							v62 = a0.wrapping_add(184u64);
							v64 = (((v62.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v65 = v64.wrapping_add(v61);
							v66 = (((v62 as u64)) as *const u64).read_unaligned();
							v68 = (((a0.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
							v74 = (((v66.wrapping_add(((v68.wrapping_add(((4u32.wrapping_mul(v61) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
							(((v59 as u64)) as *mut u32).write_unaligned(v74);
							v77 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
							v78 = ie62a7fe0879f755e(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v56, a0, v62, v65, v77);
							v79 = cne_r(v78, splat((0i64 as i32) as u32));
							v80 = v79;
							v81 = bic_r(v56, v80);
							v82 = any(&v81);
							if v82 {
								v85 = idb5e30baae13f631(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v81, a0, v62, v65);
								v86 = bsl_r(v81, v85, v79);
								v89 = v86;
								break 'b23;
							} else {
								v89 = v79;
								break 'b23;
							}
						}
						'b35: {
							v90 = v89;
							v91 = and_r(v56, v90);
							v92 = bic_r(v56, v91);
							v93 = bic_r(v92, v36);
							v94 = any(&v93);
							if v94 {
								'b43: {
									v97 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
									v99 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
									v100 = i6b77f8a7182f2b3a(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v93, a0, v97, v99, v62, v65);
									v101 = v100;
									v102 = and_r(v93, v101);
									v103 = any(&v102);
									if v103 {
										'b48: {
											v111 = (((v62.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
											if ((v111 != 0u64)) {
												{ let b = bits(&v102); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v111.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
												break 'b48;
											} else {
												break 'b48;
											}
										}
										v125 = bsl_r(v102, splat(v65 as u32), v37);
										v126 = orr_r(v36, v102);
										(v115, v116) = (v126, v125);
										break 'b43;
									} else {
										(v115, v116) = (v36, v37);
										break 'b43;
									}
								}
								v117 = bic_r(v93, v91);
								v118 = bic_r(v117, v115);
								v119 = any(&v118);
								if v119 {
									v129 = (((v62.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
									if ((v129 != 0u64)) {
										{ let b = bits(&v118); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v129.wrapping_add(8u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
										(v106, v107) = (v115, v116);
										break 'b35;
									} else {
										(v106, v107) = (v115, v116);
										break 'b35;
									}
								} else {
									(v106, v107) = (v115, v116);
									break 'b35;
								}
							} else {
								(v106, v107) = (v36, v37);
								break 'b35;
							}
						}
						v108 = bic_r(v56, v106);
						(v35, v36, v37) = (v108, v106, v107);
						continue 'l2;
					} else {
						break 'b7;
					}
				} else {
					break 'b7;
				}
			}
			'b15: {
				v40 = bic_r(v31, v36);
				v41 = any(&v40);
				if v41 {
					'b20: {
						if v41 {
							v156 = a0.wrapping_add(328u64);
							v157 = (((v156 as u64)) as *const u32).read_unaligned();
							v158 = a0.wrapping_add(332u64);
							v159 = (((v158 as u64)) as *const u32).read_unaligned();
							if ((v157 < v159)) {
								(v144, v145, v146) = (v40, v36, v37);
								'l24: loop {
									'b36: {
										v147 = a0.wrapping_add(320u64);
										v148 = (((base_on(&v144, (v147 as u64)) as u64)) as *const u32).read_unaligned();
										if ((v148 == 1u32)) {
											v166 = (((base_on(&v144, (a0.wrapping_add(184u64) as u64)) as u64)) as *const u64).read_unaligned();
											v168 = (((base_on(&v144, (a0.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
											v169 = (((base_on(&v144, (v156 as u64)) as u64)) as *const u32).read_unaligned();
											v170 = ia66eb474474b84b1(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v144, v166, 0u32, v168, v169);
											v175 = splat(v170 as u32);
											break 'b36;
										} else {
											v172 = (((base_on(&v144, (v147 as u64)) as u64)) as *const u32).read_unaligned();
											if ((v172 == 4u32)) {
												v195 = (((base_on(&v144, (v156 as u64)) as u64)) as *const u32).read_unaligned();
												v197 = (((base_on(&v144, (a0.wrapping_add(184u64) as u64)) as u64)) as *const u64).read_unaligned();
												v199 = (((base_on(&v144, (a0.wrapping_add(340u64) as u64)) as u64)) as *const u32).read_unaligned();
												v204 = (((base_on(&v144, (v197.wrapping_add(((v199.wrapping_add(4u32.wrapping_mul(v195)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
												v175 = splat(v204 as u32);
												break 'b36;
											} else {
												v206 = (((base_on(&v144, (v147 as u64)) as u64)) as *const u32).read_unaligned();
												if ((v206 == 5u32)) {
													v209 = a0.wrapping_add(184u64);
													v211 = (((base_on(&v144, (v209.wrapping_add(44u64) as u64)) as u64)) as *const u32).read_unaligned();
													v213 = (((base_on(&v144, (v209.wrapping_add(32u64) as u64)) as u64)) as *const u64).read_unaligned();
													v215 = (((base_on(&v144, (a0.wrapping_add(340u64) as u64)) as u64)) as *const u32).read_unaligned();
													v217 = v213.wrapping_add(((v215 as u64)));
													v218 = (((base_on(&v144, (v156 as u64)) as u64)) as *const u32).read_unaligned();
													v219 = i575b67babbdc3088(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v144, v217, v218);
													v221 = add_r(splat(v211 as u32), (lo::<2, 4>(v219)));
													v175 = v221;
													break 'b36;
												} else {
													v223 = (((base_on(&v144, (v156 as u64)) as u64)) as *const u32).read_unaligned();
													v175 = splat(v223 as u32);
													break 'b36;
												}
											}
										}
									}
									'b53: {
										v176 = (((base_on(&v144, (v156 as u64)) as u64)) as *const u32).read_unaligned();
										if any(&v144) { (((v156 as u64)) as *mut u32).write_unaligned(v176.wrapping_add(1u32)); }
										v179 = a0.wrapping_add(184u64);
										v181 = (((base_on(&v144, (v179.wrapping_add(44u64) as u64)) as u64)) as *const u32).read_unaligned();
										v182 = clt_r(v175, splat(v181 as u32));
										v183 = v182;
										v184 = bic_r(v144, v183);
										v186 = (((base_on(&v184, (v179.wrapping_add(48u64) as u64)) as u64)) as *const u32).read_unaligned();
										v189 = orr_r(v182, cge_r(v175, splat(v186 as u32)));
										v190 = and_r(v144, v189);
										v191 = bic_r(v144, v190);
										v192 = bic_r(v191, v145);
										v193 = any(&v192);
										if v193 {
											'b56: {
												v225 = (((v147 as u64)) as *const u32).read_unaligned();
												v226 = (v225 == 0u32);
												if v226 {
													v235 = (((a0.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
													v236 = id93240a256068abf(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v192, a0, v179, v175, v235);
													v238 = bsl_r(v192, cne_r(v236, splat((0i64 as i32) as u32)), splat(if v226 { u32::MAX } else { 0 }));
													v241 = v238;
													break 'b56;
												} else {
													v241 = splat(if v226 { u32::MAX } else { 0 });
													break 'b56;
												}
											}
											'b63: {
												v242 = v241;
												v243 = and_r(v192, v242);
												v244 = any(&v243);
												if v244 {
													v246 = (((v158 as u64)) as *const u32).read_unaligned();
													(((v156 as u64)) as *mut u32).write_unaligned(v246);
													v248 = orr_r(v190, v243);
													v251 = v248;
													break 'b63;
												} else {
													v251 = v190;
													break 'b63;
												}
											}
											v252 = bic_r(v192, v251);
											v253 = bic_r(v252, v145);
											v254 = any(&v253);
											if v254 {
												'b68: {
													v257 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
													v258 = id93240a256068abf(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v253, a0, v179, v175, v257);
													v259 = cne_r(v258, splat((0i64 as i32) as u32));
													v260 = v259;
													v261 = bic_r(v253, v260);
													v262 = any(&v261);
													if v262 {
														v265 = ifa0fea372ac19155(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v261, a0, v179, v175);
														v266 = bsl_r(v261, v265, v259);
														v269 = v266;
														break 'b68;
													} else {
														v269 = v259;
														break 'b68;
													}
												}
												'b73: {
													v270 = v269;
													v271 = and_r(v253, v270);
													v272 = any(&v271);
													if v272 {
														'b74: {
															v275 = (((v179.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
															if ((v275 != 0u64)) {
																{ let b = bits(&v271); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v275.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																break 'b74;
															} else {
																break 'b74;
															}
														}
														v288 = orr_r(v251, v271);
														v279 = v288;
														break 'b73;
													} else {
														v279 = v251;
														break 'b73;
													}
												}
												v280 = bic_r(v253, v279);
												v281 = bic_r(v280, v145);
												v282 = any(&v281);
												if v282 {
													'b81: {
														v291 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
														v293 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
														v294 = i8cb882c2138b9ea4(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v281, a0, v291, v293, v179, v175);
														v295 = v294;
														v296 = and_r(v281, v295);
														v297 = any(&v296);
														if v297 {
															'b82: {
																v301 = (((v179.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
																if ((v301 != 0u64)) {
																	{ let b = bits(&v296); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v301.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																	break 'b82;
																} else {
																	break 'b82;
																}
															}
															v315 = bsl_r(v296, v175, v146);
															v316 = orr_r(v145, v296);
															(v305, v306) = (v316, v315);
															break 'b81;
														} else {
															(v305, v306) = (v145, v146);
															break 'b81;
														}
													}
													v307 = bic_r(v281, v279);
													v308 = bic_r(v307, v305);
													v309 = any(&v308);
													if v309 {
														v319 = (((v179.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
														if ((v319 != 0u64)) {
															{ let b = bits(&v308); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v319.wrapping_add(8u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
															(v229, v230) = (v305, v306);
															break 'b53;
														} else {
															(v229, v230) = (v305, v306);
															break 'b53;
														}
													} else {
														(v229, v230) = (v305, v306);
														break 'b53;
													}
												} else {
													(v229, v230) = (v145, v146);
													break 'b53;
												}
											} else {
												(v229, v230) = (v145, v146);
												break 'b53;
											}
										} else {
											(v229, v230) = (v145, v146);
											break 'b53;
										}
									}
									v231 = bic_r(v144, v229);
									v232 = any(&v231);
									if v232 {
										v327 = (((v156 as u64)) as *const u32).read_unaligned();
										v328 = (((v158 as u64)) as *const u32).read_unaligned();
										if ((v327 < v328)) {
											(v144, v145, v146) = (v231, v229, v230);
											continue 'l24;
										} else {
											(v151, v152) = (v229, v230);
											break 'b20;
										}
									} else {
										(v151, v152) = (v229, v230);
										break 'b20;
									}
								}
							} else {
								(v151, v152) = (v36, v37);
								break 'b20;
							}
						} else {
							(v151, v152) = (v36, v37);
							break 'b20;
						}
					}
					v153 = bic_r(v40, v151);
					v154 = any(&v153);
					if v154 {
						v334 = a0.wrapping_add(316u64);
						v335 = (((v334 as u64)) as *const u32).read_unaligned();
						if ((v335 == 4294967295u32)) {
							v339 = bsl_r(v153, splat(4294967295u32 as u32), v152);
							v340 = orr_r(v151, v153);
							(v139, v140) = (v340, v339);
							break 'b15;
						} else {
							if v154 {
								v343 = (((v334 as u64)) as *const u32).read_unaligned();
								i294183c00ff56ec5(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v153, a0, v343);
								(v139, v140) = (v151, v152);
								break 'b15;
							} else {
								(v139, v140) = (v151, v152);
								break 'b15;
							}
						}
					} else {
						(v139, v140) = (v151, v152);
						break 'b15;
					}
				} else {
					(v139, v140) = (v36, v37);
					break 'b15;
				}
			}
			v141 = bic_r(v31, v139);
			v142 = any(&v141);
			if v142 {
				(v31, v32, v33) = (v141, v139, v140);
				continue 'l1;
			} else {
				return v140;
			}
		}
	}
}

/// `doc_of`, called.
pub(super) unsafe fn i56707b02d0f003fe(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64) {
	let mut v3: R<2>;
	let mut v9: u64;
	let mut v12: u32;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: R<4>;
	let mut v32: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v49: R<4>;
	v3 = k;
	v9 = (cx.fp as u64).wrapping_add(6144);
	core::ptr::copy((a2 as u64) as *const u8, (v9 as u64) as *mut u8, 32);
	v12 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v13 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, v12);
	v14 = (((v9 as u64)) as *const u64).read_unaligned();
	v16 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v17 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, v16);
	v18 = (cx.fp as u64).wrapping_add(6160);
	v19 = (((v18 as u64)) as *const u64).read_unaligned();
	v20 = (cx.fp as u64).wrapping_add(6168);
	v21 = (((v20 as u64)) as *const u64).read_unaligned();
	v23 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v24 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, v23);
	v26 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v27 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v3, a0, v26);
	v28 = fla((cx.fp as u64).wrapping_add(20224), 176);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(v13.wrapping_add(((v14 as u64))) as u64), |j| (((cx.fp as u64).wrapping_add(20224)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v32 = fla((cx.fp as u64).wrapping_add(20232), 176);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(v17.wrapping_add(((v19 as u64))) as u64), |j| (((cx.fp as u64).wrapping_add(20232)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v36 = fla((cx.fp as u64).wrapping_add(20240), 176);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(v24 as u64), |j| (((cx.fp as u64).wrapping_add(20240)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v38 = fla((cx.fp as u64).wrapping_add(20248), 176);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(v27 as u64), |j| (((cx.fp as u64).wrapping_add(20248)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v40 = fla((cx.fp as u64).wrapping_add(20256), 176);
	{ let i = words2(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(20256)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v42 = ld_u64(((cx.fp as u64).wrapping_add(20232)) as *const u8, iota(0), 176);
	i87dee815de6aeb53(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v3, v42, splat64(v21 as u64), add64(v28, splat64(40u64 as u64)));
	v45 = fla((cx.fp as u64).wrapping_add(26112), 176);
	cpyb((cx.fp as u64).wrapping_add(26112), (cx.fp as u64).wrapping_add(20224), &v3, 176);
	v47 = fla((cx.fp as u64).wrapping_add(7168), 176);
	cpyb((cx.fp as u64).wrapping_add(7168), (cx.fp as u64).wrapping_add(26112), &v3, 176);
	v49 = fla((cx.fp as u64).wrapping_add(12800), 176);
	cpyb((cx.fp as u64).wrapping_add(12800), (cx.fp as u64).wrapping_add(7168), &v3, 176);
	return ;
}

/// `kept_of`, called.
pub(super) unsafe fn i56748bddd786333b(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: R<4>, a5: i32, a6: u64, a7: u32, a8: u64, a9: u32, a10: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v22: u32;
	let mut v23: u32;
	let mut v24: R<4>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v37: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v65: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v71: u32;
	let mut v81: R<2>;
	let mut v83: u64;
	let mut v84: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v76: R<4>;
	let mut v78: R<4>;
	let mut v111: R<2>;
	let mut v118: R<2>;
	let mut v97: u32;
	v2 = k;
	v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v23 = (((a1 as u64)) as *const u32).read_unaligned();
	v24 = fla((cx.fp as u64).wrapping_add(8192), 368);
	v25 = fla((cx.fp as u64).wrapping_add(19968), 368);
	i0291ad1482718732(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v2, a0, v22, a2, a4);
	v27 = fla((cx.fp as u64).wrapping_add(63488), 368);
	cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(63488), &v2, 368);
	cpyb((cx.fp as u64).wrapping_add(8192), (cx.fp as u64).wrapping_add(19968), &v2, 368);
	v30 = ica4d8a07c4503dc4(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v2, v24);
	(v32, v33, v34) = (v2, v30, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v35 = any(&v32);
			if v35 {
				v40 = cne_r(v33, splat(4294967295u32 as u32));
				v41 = and_r(v32, v40);
				v42 = any(&v41);
				if v42 {
					'b9: {
						v45 = id22d9cdad8cf4eb8(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v41, a0, v23, v33);
						v46 = v45;
						v47 = and_r(v41, v46);
						v48 = any(&v47);
						if v48 {
							v51 = id22d9cdad8cf4eb8(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v47, a0, v22, v33);
							v52 = bsl_r(v47, v51, v45);
							v55 = v52;
							break 'b9;
						} else {
							v55 = v45;
							break 'b9;
						}
					}
					'b14: {
						v57 = ceq_r(v55, R([vdupq_n_u32(0); 2]));
						v58 = and_r(v41, v57);
						v59 = bic_r(v41, v58);
						v60 = any(&v59);
						if v60 {
							'b17: {
								if ((a6 != 0u64)) {
									'b22: {
										if v60 {
											if ((0u32 < a3)) {
												v71 = 0u32;
												'l25: loop {
													v72 = add_r(splat(a7 as u32), v34);
													v73 = i758575f0a11eb009(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v59, a0, v22, v33);
													v74 = fla((cx.fp as u64).wrapping_add(39680), 80);
													ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v59, a0, v73);
													v76 = fla((cx.fp as u64).wrapping_add(51712), 80);
													cpyb((cx.fp as u64).wrapping_add(39680), (cx.fp as u64).wrapping_add(51712), &v59, 80);
													v78 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(43008), ..cx }, v59, v74, v33, splat(v71 as u32));
													i38ac87805eb4f2d8(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v59, a6, v72, v71, v78);
													if v60 {
														v97 = v71.wrapping_add(1u32);
														if v60 {
															if ((v97 < a3)) {
																v71 = v97;
																continue 'l25;
															} else {
																break 'b22;
															}
														} else {
															break 'b22;
														}
													} else {
														break 'b22;
													}
												}
											} else {
												break 'b22;
											}
										} else {
											break 'b22;
										}
									}
									v81 = add_r(splat(a7 as u32), v34);
									v83 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v84 = mul_r(splat(4u32 as u32), v81);
									{ let i = words2(v84); stj_u32(v59, splat(a5 as u32), |j| ((0u64.wrapping_add((v83 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									i0c409ba07c1bdbd5(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v59, a6, v81, a5);
									break 'b17;
								} else {
									break 'b17;
								}
							}
							'b28: {
								if ((a8 != 0u64)) {
									if ((((a5 as u32)) == a10)) {
										v111 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(splat(a9 as u32), v34)));
										{ let i = words2(v111); stj_u64(v59, a4, |j| ((0u64.wrapping_add((a8 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										break 'b28;
									} else {
										break 'b28;
									}
								} else {
									break 'b28;
								}
							}
							v118 = bsl_r(v59, add_r(v34, splat(1u32 as u32)), v34);
							v65 = v118;
							break 'b14;
						} else {
							v65 = v34;
							break 'b14;
						}
					}
					if v42 {
						v120 = ica4d8a07c4503dc4(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v41, v24);
						v121 = bsl_r(v41, v120, v33);
						(v32, v33, v34) = (v41, v121, v65);
						continue 'l1;
					} else {
						v37 = v65;
						break 'b6;
					}
				} else {
					v37 = v34;
					break 'b6;
				}
			} else {
				v37 = v34;
				break 'b6;
			}
		}
		return v37;
	}
}

/// `merge_ranges_inner`, called.
pub(super) unsafe fn i56add91b64850263(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v78: R<2>;
	let mut v83: u32;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v106: R<2>;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v107: R<2>;
	let mut v109: R<4>;
	let mut v110: R<4>;
	let mut v112: R<4>;
	let mut v115: R<4>;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: R<4>;
	let mut v120: R<2>;
	let mut v121: R<4>;
	let mut v123: R<4>;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: R<4>;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: R<4>;
	let mut v134: R<4>;
	let mut v136: R<2>;
	let mut v137: R<4>;
	let mut v139: R<4>;
	let mut v142: R<4>;
	let mut v144: R<4>;
	let mut v145: R<4>;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v155: R<4>;
	let mut v157: R<4>;
	let mut v162: R<4>;
	let mut v164: R<4>;
	let mut v166: R<2>;
	let mut v167: R<4>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v174: R<4>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v183: R<4>;
	let mut v185: R<4>;
	let mut v187: R<4>;
	let mut v188: R<4>;
	let mut v189: R<2>;
	let mut v190: R<4>;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	v7 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64).wrapping_add(7936);
	v51 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64).wrapping_add(100864);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v56 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v7, a5, a3, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v60 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v7, a5, a3, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v78 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(8u32) as u32), a28);
			v83 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v84 = cge_r(v78, splat(v83 as u32));
			v85 = v84;
			v86 = bic_r(v7, v85);
			v87 = any(&v86);
			if v87 {
				'b8: {
					v90 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v91 = (v90 != 0u32);
					if v91 {
						v106 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v102 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v104 = bsl_r(v86, splat(if ((v102 != 0u32)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
						v106 = v104;
						break 'b8;
					}
				}
				v107 = bsl_r(v86, v106, v84);
				v94 = v107;
				break 'b7;
			} else {
				v94 = v84;
				break 'b7;
			}
		}
		v95 = v94;
		v96 = and_r(v7, v95);
		v97 = bic_r(v7, v96);
		v98 = any(&v97);
		if v98 {
			'b13: {
				v109 = fla((cx.fp as u64).wrapping_add(19968), 216);
				v110 = fla((cx.fp as u64).wrapping_add(26880), 216);
				i910d46b8baf53b6f(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, v50, v64, v67, false);
				v112 = fla((cx.fp as u64).wrapping_add(103936), 216);
				cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(103936), &v97, 216);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v97, 216);
				v115 = fla((cx.fp as u64).wrapping_add(33792), 64);
				v116 = v64.wrapping_add(4u64);
				v117 = (((v116 as u64)) as *const u32).read_unaligned();
				v118 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, v50, v117);
				v119 = fla((cx.fp as u64).wrapping_add(20180), 216);
				v120 = ld_u32(((cx.fp as u64).wrapping_add(20180)) as *const u8, iota(0), 216);
				v121 = fla((cx.fp as u64).wrapping_add(35840), 64);
				if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, v118, v120);
				v123 = fla((cx.fp as u64).wrapping_add(87040), 64);
				cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(87040), &v97, 64);
				cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v97, 64);
				v126 = (((v116 as u64)) as *const u32).read_unaligned();
				v127 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, v50, v126);
				v128 = fla((cx.fp as u64).wrapping_add(38144), 104);
				v130 = (((v64.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v131 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, v50, v130);
				v132 = fla((cx.fp as u64).wrapping_add(83968), 64);
				cpyb((cx.fp as u64).wrapping_add(83968), (cx.fp as u64).wrapping_add(33792), &v97, 64);
				v134 = ld_u64(((cx.fp as u64).wrapping_add(83968)) as *const u8, iota(0), 64);
				v136 = lda_u32(add64(v134, splat64(4u64 as u64)), v97);
				v137 = fla((cx.fp as u64).wrapping_add(41472), 104);
				i00c8dd84ede31406(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, splat64(v131 as u64), v109, v136);
				v139 = fla((cx.fp as u64).wrapping_add(110080), 104);
				cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(110080), &v97, 104);
				cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(41472), &v97, 104);
				v142 = fla((cx.fp as u64).wrapping_add(83968), 216);
				cpyb((cx.fp as u64).wrapping_add(83968), (cx.fp as u64).wrapping_add(19968), &v97, 216);
				v144 = fla((cx.fp as u64).wrapping_add(84152), 216);
				v145 = ld_u64(((cx.fp as u64).wrapping_add(84152)) as *const u8, iota(0), 216);
				v147 = lda_u32(add64(v145, splat64(0u64 as u64)), v97);
				v150 = clt_r(v78, add_r(v147, splat(8u32 as u32)));
				v151 = and_r(v97, v150);
				v152 = any(&v151);
				if v152 {
					v155 = fla((cx.fp as u64).wrapping_add(44800), 288);
					i010f277199b5ed14(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v151, v109, splat64(v127 as u64));
					v157 = fla((cx.fp as u64).wrapping_add(109056), 288);
					cpyb((cx.fp as u64).wrapping_add(44800), (cx.fp as u64).wrapping_add(109056), &v151, 288);
					i4d0b4ccfb038d471(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v151, splat64(v127 as u64), v128, v155, v78);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			v162 = fla((cx.fp as u64).wrapping_add(54016), 216);
			i7dc046e9cabfa69d(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, v109);
			v164 = fla((cx.fp as u64).wrapping_add(99840), 216);
			cpyb((cx.fp as u64).wrapping_add(54016), (cx.fp as u64).wrapping_add(99840), &v97, 216);
			v166 = ld_u32(((cx.fp as u64).wrapping_add(54016)) as *const u8, iota(0), 216);
			v167 = fla((cx.fp as u64).wrapping_add(60928), 216);
			i7dc046e9cabfa69d(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, v109);
			cpyb((cx.fp as u64).wrapping_add(60928), (cx.fp as u64).wrapping_add(99840), &v97, 216);
			v171 = ld_u32(((cx.fp as u64).wrapping_add(60928).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v172 = add_r(v166, v171);
			cpyb((cx.fp as u64).wrapping_add(83968), (cx.fp as u64).wrapping_add(33792), &v97, 64);
			v174 = ld_u64(((cx.fp as u64).wrapping_add(83968)) as *const u8, iota(0), 64);
			v176 = lda_u32(add64(v174, splat64(4u64 as u64)), v97);
			v179 = clt_r(v78, mul_r(v172, v176));
			v180 = and_r(v97, v179);
			v181 = any(&v180);
			if v181 {
				v183 = fla((cx.fp as u64).wrapping_add(67840), 480);
				ib5f0a2436a199448(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v180, v109, splat64(v127 as u64));
				v185 = fla((cx.fp as u64).wrapping_add(121344), 480);
				cpyb((cx.fp as u64).wrapping_add(67840), (cx.fp as u64).wrapping_add(121344), &v180, 480);
				v187 = ld_u64(((cx.fp as u64).wrapping_add(33792)) as *const u8, iota(0), 64);
				v188 = fla((cx.fp as u64).wrapping_add(38168), 104);
				v189 = ld_u32(((cx.fp as u64).wrapping_add(38168)) as *const u8, iota(0), 104);
				v190 = fla((cx.fp as u64).wrapping_add(38172), 104);
				v191 = ld_u32(((cx.fp as u64).wrapping_add(38172)) as *const u8, iota(0), 104);
				v193 = lda_u32(add64(v187, splat64(36u64 as u64)), v180);
				v195 = cne_r(v193, splat(0u32 as u32));
				v196 = bic_r(v180, v195);
				i25e5727f8c2e96e6(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v180, splat64(v127 as u64), v128, v183, bsl_r(v196, v189, v191), v78);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `square_map_items`'s chunk of every lane.
pub(super) unsafe fn i56bf8bd24b229a06(cx: Cx) {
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
	ib63d4015d595ffb3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_pass_place_items_n`, called.
pub(super) unsafe fn i56e6e22961968776(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v5: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v25: u64;
	let mut v35: u32;
	let mut v33: u32;
	'b3: {
		v5 = k;
		v13 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v14 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v13);
		v15 = (((a2 as u64)) as *const u64).read_unaligned();
		v17 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v5, a0, ((v15 as u32)));
		v19 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v20 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v19);
		v22 = (((v17.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
		v23 = (v22 as u32);
		v25 = (((v14.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
		if ((v25 != 18446744073709551615u64)) {
			v35 = 0u32;
			break 'b3;
		} else {
			v33 = (((v14.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(v23)) as u64))) as u64)) as *const u32).read_unaligned();
			v35 = v33;
			break 'b3;
		}
	}
	return v35;
}

/// `clif_f17_group`, called.
pub(super) unsafe fn i56e7040f14f4d86d(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<4>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v43: R<2>;
	let mut v47: R<4>;
	let mut v52: R<2>;
	let mut v56: R<4>;
	let mut v60: R<4>;
	let mut v58: R<4>;
	'b3: {
		v2 = k;
		v13 = (l64(a0)[first(&v2) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = (l64(a1)[first(&v2) & 7] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v2) & 7] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v2, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v29 = cat_w(a3, R([vdupq_n_u32(0); 2]));
			v34 = lda_u32(add64(a1, splat64((((44u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
			v38 = lo::<2, 4>(shr64(mul64(v29, cat_w(v34, R([vdupq_n_u32(0); 2]))), (35u64 as u32) % 64));
			v43 = lda_u32(add64(a1, splat64((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
			v47 = shl64(cat_w(add_r(v43, mul_r(v38, splat(64u32 as u32))), R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
			v52 = lda_u32(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
			v56 = orr_r(v47, cat_w(sub_r(a3, mul_r(v38, v52)), R([vdupq_n_u32(0); 2])));
			v60 = v56;
			break 'b3;
		} else {
			v58 = ia9baab9a11c13eb3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v13, v17, v22, a3);
			v60 = v58;
			break 'b3;
		}
	}
	return v60;
}

/// `rr_entry`, called.
pub(super) unsafe fn i56fd61b9d6aaf369(cx: Cx, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v0: R<2>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: u32;
	v0 = k;
	v9 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
	v10 = a0.wrapping_add(8u64);
	v11 = (((v10 as u64)) as *const u64).read_unaligned();
	v12 = a0.wrapping_add(40u64);
	v13 = (((v10 as u64)) as *const u64).read_unaligned();
	v14 = i9a27b5e7d4e439b4(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v0, v11, v12, v13, a1);
	v19 = (((v9.wrapping_add(((336u32.wrapping_add(4u32.wrapping_mul(v14)) as u64))) as u64)) as *const u32).read_unaligned();
	return v19;
}

/// `merge_sketch`'s chunk of every lane.
pub(super) unsafe fn i5705140466f1a83b(cx: Cx) {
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
	ibf0f0c0247897c14(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `probe_of_cols`, called.
pub(super) unsafe fn i572ace6d6107c5c5(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>, a4: R<4>, a5: R<2>) {
	let mut v0: R<2>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v16: R<4>;
	let mut v20: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v34: R<4>;
	'b3: {
		v0 = k;
		v7 = fla((cx.fp as u64).wrapping_add(6912), 368);
		v8 = fla((cx.fp as u64).wrapping_add(18688), 368);
		v9 = (l64(a0)[first(&v0) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = any(&v12);
		if v13 {
			i57dd984754dfcd06(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v0, a0, a1);
			v16 = fla((cx.fp as u64).wrapping_add(60416), 368);
			cpyb((cx.fp as u64).wrapping_add(18688), (cx.fp as u64).wrapping_add(60416), &v0, 368);
			break 'b3;
		} else {
			ic978fda851c43683(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v0, v9, a1);
			v20 = fla((cx.fp as u64).wrapping_add(60416), 368);
			cpyb((cx.fp as u64).wrapping_add(18688), (cx.fp as u64).wrapping_add(60416), &v0, 368);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(18688), &v0, 368);
	v24 = fla((cx.fp as u64).wrapping_add(7216), 368);
	{ let i = words2(iota(0)); stj_u32(v0, a5, |j| (((cx.fp as u64).wrapping_add(7216)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v26 = fla((cx.fp as u64).wrapping_add(7088), 368);
	{ let i = words2(iota(0)); stj_u64(v0, a2, |j| (((cx.fp as u64).wrapping_add(7088)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v28 = fla((cx.fp as u64).wrapping_add(7208), 368);
	{ let i = words2(iota(0)); stj_u32(v0, a3, |j| (((cx.fp as u64).wrapping_add(7208)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v30 = fla((cx.fp as u64).wrapping_add(7192), 368);
	{ let i = words2(iota(0)); stj_u64(v0, a4, |j| (((cx.fp as u64).wrapping_add(7192)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v32 = fla((cx.fp as u64).wrapping_add(7200), 368);
	{ let i = words2(iota(0)); stj_u64(v0, a4, |j| (((cx.fp as u64).wrapping_add(7200)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v34 = fla((cx.fp as u64).wrapping_add(30720), 368);
	cpyb((cx.fp as u64).wrapping_add(30720), (cx.fp as u64).wrapping_add(6912), &v0, 368);
	return ;
}

/// `delta_guard`'s chunk of every lane.
pub(super) unsafe fn i57503164170f44eb(cx: Cx) {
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
	let mut v27: u32;
	let mut v33: u32;
	let mut v37: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v61: R<2>;
	let mut v51: u32;
	let mut v56: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(1) as u64);
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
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
		v27 = (*cx.argv.add(25) as *const u32).read_unaligned();
		if ((v26 != 0)) {
			v33 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v37 = (((v26.wrapping_add((((v27 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v33 >= v37)) {
				return;
			} else {
				v42 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v47 = (((v26.wrapping_add((((v27.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v42 >= v47)) {
					return;
				} else {
					v51 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v56 = (((v26.wrapping_add((((v27.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v51 >= v56)) {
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
	v61 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	ifb0cdf3505d95760(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v61);
	return;
}

/// `ic_get`, called.
pub(super) unsafe fn i575b67babbdc3088(cx: Cx, k: R<2>, a0: u64, a1: u32) -> R<4> {
	let mut v17: R<2>;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v36: i64;
	let mut v42: R<4>;
	let mut v44: u64;
	let mut v45: u64;
	let mut v46: u64;
	let mut v47: u64;
	let mut v55: u64;
	let mut v85: u32;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v57: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v63: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v77: i64;
	let mut v79: u64;
	let mut v82: u64;
	let mut v92: bool;
	let mut v150: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v160: u64;
	let mut v155: u64;
	let mut v156: u64;
	let mut v157: u64;
	let mut v158: u64;
	let mut v214: u64;
	let mut v215: u64;
	let mut v216: u32;
	let mut v218: u32;
	let mut v219: u64;
	let mut v220: u64;
	let mut v225: u64;
	let mut v226: u64;
	let mut v227: u64;
	let mut v228: u64;
	let mut v231: u64;
	let mut v232: u64;
	let mut v233: u64;
	let mut v234: u64;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v94: u64;
	let mut v95: R<4>;
	let mut v96: u64;
	let mut v97: R<4>;
	let mut v162: i64;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: i64;
	let mut v168: u64;
	let mut v169: i64;
	let mut v173: u64;
	let mut v177: i64;
	let mut v179: i64;
	let mut v180: i64;
	let mut v182: i64;
	let mut v187: u64;
	let mut v240: u64;
	let mut v348: u64;
	let mut v121: u64;
	let mut v189: u32;
	let mut v191: u32;
	let mut v192: u32;
	let mut v195: u64;
	let mut v199: u64;
	let mut v201: u64;
	let mut v202: u64;
	let mut v207: u64;
	let mut v209: u64;
	let mut v212: u64;
	let mut v242: u32;
	let mut v244: u32;
	let mut v245: u32;
	let mut v248: u64;
	let mut v252: u64;
	let mut v254: u64;
	let mut v255: u64;
	let mut v260: u64;
	let mut v261: u64;
	let mut v263: u64;
	let mut v266: u64;
	let mut v269: u64;
	let mut v350: u32;
	let mut v352: u32;
	let mut v353: u32;
	let mut v356: u64;
	let mut v360: u64;
	let mut v362: u64;
	let mut v363: u64;
	let mut v368: u64;
	let mut v369: u64;
	let mut v370: u64;
	let mut v371: u64;
	let mut v374: u64;
	let mut v377: u64;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v129: R<4>;
	let mut v130: R<2>;
	let mut v133: R<4>;
	let mut v135: R<4>;
	let mut v136: R<4>;
	let mut v143: R<4>;
	let mut v145: u64;
	let mut v148: u64;
	let mut v274: u64;
	let mut v382: u64;
	let mut v276: u32;
	let mut v278: u32;
	let mut v279: u32;
	let mut v282: u64;
	let mut v286: u64;
	let mut v288: u64;
	let mut v289: u64;
	let mut v294: u64;
	let mut v296: u32;
	let mut v297: u64;
	let mut v298: u64;
	let mut v300: u64;
	let mut v301: u64;
	let mut v303: u64;
	let mut v306: u64;
	let mut v309: u64;
	let mut v384: u32;
	let mut v386: u32;
	let mut v387: u32;
	let mut v390: u64;
	let mut v394: u64;
	let mut v396: u64;
	let mut v397: u64;
	let mut v404: i64;
	let mut v406: u64;
	let mut v409: u64;
	let mut v314: u64;
	let mut v316: u32;
	let mut v318: u32;
	let mut v319: u32;
	let mut v322: u64;
	let mut v326: u64;
	let mut v328: u64;
	let mut v329: u64;
	let mut v334: u64;
	let mut v336: i64;
	let mut v338: i64;
	let mut v340: u64;
	let mut v343: u64;
	'b3: {
		v17 = k;
		v30 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v36 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		if ((v30 == 0u32)) {
			v42 = splat64(v36 as u64);
			break 'b3;
		} else {
			if ((v30 == 1u32)) {
				'b10: {
					v44 = i0b9b152169375139(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
					v45 = (a1 as u64);
					v46 = (v32 as u64);
					v47 = v45.wrapping_mul(v46);
					if ((v32 == 0u32)) {
						v55 = 0u64;
						break 'b10;
					} else {
						if ((v32 >= 64u32)) {
							v79 = (!0u64);
							v55 = v79;
							break 'b10;
						} else {
							v82 = 1u64.wrapping_shl(v46 as u32).wrapping_sub(1u64);
							v55 = v82;
							break 'b10;
						}
					}
				}
				v57 = (v47.wrapping_shr(6u64 as u32) as u32);
				v59 = (((v47 & 63u64)) as u32);
				v60 = 8u32.wrapping_mul(v57);
				v63 = (((v44.wrapping_add(((v60 as u64))) as u64)) as *const u64).read_unaligned();
				v67 = (((v44.wrapping_add(((v60.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
				v69 = v63.wrapping_shr(((v59 as u64)) as u32);
				v70 = v67.wrapping_shl(1u64 as u32);
				v77 = v36.wrapping_add(((((((v69 | v70.wrapping_shl(((63u32.wrapping_sub(v59) as u64)) as u32))) & v55)) as i64)));
				v42 = splat64(v77 as u64);
				break 'b3;
			} else {
				if ((v30 == 2u32)) {
					v85 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					(v89, v90, v91) = (v17, splat(v85 as u32), splat(0u32 as u32));
					'l13: loop {
						'b24: {
							v92 = any(&v89);
							if v92 {
								v102 = cgt_r(sub_r(v90, v91), splat(1u32 as u32));
								v103 = and_r(v89, v102);
								v104 = any(&v103);
								if v104 {
									v108 = R(core::array::from_fn(|r| vshlq_u32(add_r(v91, v90).0[r], vdupq_n_s32(-1))));
									v109 = ib25f13895849d26e(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v103, a0, v108);
									v111 = cle_r(v109, splat(a1 as u32));
									v112 = and_r(v103, v111);
									v113 = bic_r(v103, v111);
									v114 = bsl_r(v112, v108, v91);
									v115 = bsl_r(v113, v108, v90);
									(v89, v90, v91) = (v103, v115, v114);
									continue 'l13;
								} else {
									break 'b24;
								}
							} else {
								break 'b24;
							}
						}
						'b43: {
							v94 = i0b9b152169375139(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
							v95 = cat_w(v91, R([vdupq_n_u32(0); 2]));
							v96 = (v32 as u64);
							v97 = mul64(v95, splat64(v96 as u64));
							if ((v32 == 0u32)) {
								v121 = 0u64;
								break 'b43;
							} else {
								if ((v32 >= 64u32)) {
									v145 = (!0u64);
									v121 = v145;
									break 'b43;
								} else {
									v148 = 1u64.wrapping_shl(v96 as u32).wrapping_sub(1u64);
									v121 = v148;
									break 'b43;
								}
							}
						}
						v123 = lo::<2, 4>(shr64(v97, (6u64 as u32) % 64));
						v125 = lo::<2, 4>(and_r(v97, splat64(63u64 as u64)));
						v126 = mul_r(splat(8u32 as u32), v123);
						v129 = ld_u64((0u64.wrapping_add((v94 as u64))) as *const u8, ix_on(v17, v126), 1);
						v130 = add_r(v126, splat(8u32 as u32));
						v133 = ld_u64((0u64.wrapping_add((v94 as u64))) as *const u8, ix_on(v17, v130), 1);
						v135 = shrv64(v129, and_r(lo::<2, 4>(cat_w(v125, R([vdupq_n_u32(0); 2]))), splat(63)));
						v136 = shl64(v133, (1u64 as u32) % 64);
						v143 = add64(splat64(v36 as u64), and_r(orr_r(v135, shlv64(v136, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v125), R([vdupq_n_u32(0); 2]))), splat(63)))), splat64(v121 as u64)));
						v42 = v143;
						break 'b3;
					}
				} else {
					if ((v30 == 3u32)) {
						'b25: {
							v150 = (v32 == 0u32);
							if v150 {
								v160 = 0u64;
								break 'b25;
							} else {
								'b34: {
									v155 = i0b9b152169375139(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
									v156 = (a1 as u64);
									v157 = (v32 as u64);
									v158 = v156.wrapping_mul(v157);
									if v150 {
										v187 = 0u64;
										break 'b34;
									} else {
										if ((v32 >= 64u32)) {
											v209 = (!0u64);
											v187 = v209;
											break 'b34;
										} else {
											v212 = 1u64.wrapping_shl(v157 as u32).wrapping_sub(1u64);
											v187 = v212;
											break 'b34;
										}
									}
								}
								v189 = (v158.wrapping_shr(6u64 as u32) as u32);
								v191 = (((v158 & 63u64)) as u32);
								v192 = 8u32.wrapping_mul(v189);
								v195 = (((v155.wrapping_add(((v192 as u64))) as u64)) as *const u64).read_unaligned();
								v199 = (((v155.wrapping_add(((v192.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v201 = v195.wrapping_shr(((v191 as u64)) as u32);
								v202 = v199.wrapping_shl(1u64 as u32);
								v207 = (((v201 | v202.wrapping_shl(((63u32.wrapping_sub(v191) as u64)) as u32))) & v187);
								v160 = v207;
								break 'b25;
							}
						}
						v162 = (((a0.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
						v163 = (v162 as u64);
						v164 = (a1 as u64);
						v165 = (v163 as i64);
						v168 = v164.wrapping_mul(((((v165 as u32)) as u64)));
						v169 = (a1 as i64);
						v173 = ((v169.wrapping_mul(v165.wrapping_shr((32i64 as i64) as u32)) as u64)).wrapping_shl(16u64 as u32);
						v177 = v36.wrapping_add(((v173.wrapping_add(v168.wrapping_shr(16u64 as u32)) as i64)));
						v179 = (((a0.wrapping_add(40u64) as u64)) as *const i64).read_unaligned();
						v180 = v177.wrapping_add(v179);
						v182 = v180.wrapping_add(((v160 as i64)));
						v42 = splat64(v182 as u64);
						break 'b3;
					} else {
						if ((v30 == 4u32)) {
							'b37: {
								v214 = i41532665ed449ef5(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
								v215 = (v214 as u64);
								v216 = a1.wrapping_shr(7u32 as u32);
								v218 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v219 = (v218 as u64);
								v220 = (v32 as u64);
								v225 = v219.wrapping_mul(v220).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64).wrapping_mul(64u64);
								v226 = (v215 as u64);
								v227 = (v216 as u64);
								v228 = v227.wrapping_mul(v220);
								if ((v32 == 0u32)) {
									v240 = 0u64;
									break 'b37;
								} else {
									if ((v32 >= 64u32)) {
										v266 = (!0u64);
										v240 = v266;
										break 'b37;
									} else {
										v269 = 1u64.wrapping_shl(v220 as u32).wrapping_sub(1u64);
										v240 = v269;
										break 'b37;
									}
								}
							}
							'b50: {
								v242 = (v228.wrapping_shr(6u64 as u32) as u32);
								v244 = (((v228 & 63u64)) as u32);
								v245 = 8u32.wrapping_mul(v242);
								v248 = (((v226.wrapping_add(((v245 as u64))) as u64)) as *const u64).read_unaligned();
								v252 = (((v226.wrapping_add(((v245.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v254 = v248.wrapping_shr(((v244 as u64)) as u32);
								v255 = v252.wrapping_shl(1u64 as u32);
								v260 = (((v254 | v255.wrapping_shl(((63u32.wrapping_sub(v244) as u64)) as u32))) & v240);
								v261 = (v34 as u64);
								v263 = v225.wrapping_add(v227.wrapping_mul(v261));
								if ((v34 == 0u32)) {
									v274 = 0u64;
									break 'b50;
								} else {
									if ((v34 >= 64u32)) {
										v306 = (!0u64);
										v274 = v306;
										break 'b50;
									} else {
										v309 = 1u64.wrapping_shl(v261 as u32).wrapping_sub(1u64);
										v274 = v309;
										break 'b50;
									}
								}
							}
							'b58: {
								v276 = (v263.wrapping_shr(6u64 as u32) as u32);
								v278 = (((v263 & 63u64)) as u32);
								v279 = 8u32.wrapping_mul(v276);
								v282 = (((v226.wrapping_add(((v279 as u64))) as u64)) as *const u64).read_unaligned();
								v286 = (((v226.wrapping_add(((v279.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v288 = v282.wrapping_shr(((v278 as u64)) as u32);
								v289 = v286.wrapping_shl(1u64 as u32);
								v294 = (((v288 | v289.wrapping_shl(((63u32.wrapping_sub(v278) as u64)) as u32))) & v274);
								v296 = (((v294 & 127u64)) as u32);
								v297 = i0b9b152169375139(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
								v298 = v294.wrapping_shr(7u64 as u32);
								v300 = (((a1 & 127u32)) as u64);
								v301 = (v296 as u64);
								v303 = v298.wrapping_add(v300.wrapping_mul(v301));
								if ((v296 == 0u32)) {
									v314 = 0u64;
									break 'b58;
								} else {
									if ((v296 >= 64u32)) {
										v340 = (!0u64);
										v314 = v340;
										break 'b58;
									} else {
										v343 = 1u64.wrapping_shl(v301 as u32).wrapping_sub(1u64);
										v314 = v343;
										break 'b58;
									}
								}
							}
							v316 = (v303.wrapping_shr(6u64 as u32) as u32);
							v318 = (((v303 & 63u64)) as u32);
							v319 = 8u32.wrapping_mul(v316);
							v322 = (((v297.wrapping_add(((v319 as u64))) as u64)) as *const u64).read_unaligned();
							v326 = (((v297.wrapping_add(((v319.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
							v328 = v322.wrapping_shr(((v318 as u64)) as u32);
							v329 = v326.wrapping_shl(1u64 as u32);
							v334 = (((v328 | v329.wrapping_shl(((63u32.wrapping_sub(v318) as u64)) as u32))) & v314);
							v336 = v36.wrapping_add(((v260 as i64)));
							v338 = v336.wrapping_add(((v334 as i64)));
							v42 = splat64(v338 as u64);
							break 'b3;
						} else {
							'b40: {
								v231 = i0b9b152169375139(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
								v232 = (a1 as u64);
								v233 = (v34 as u64);
								v234 = v232.wrapping_mul(v233);
								if ((v34 == 0u32)) {
									v348 = 0u64;
									break 'b40;
								} else {
									if ((v34 >= 64u32)) {
										v374 = (!0u64);
										v348 = v374;
										break 'b40;
									} else {
										v377 = 1u64.wrapping_shl(v233 as u32).wrapping_sub(1u64);
										v348 = v377;
										break 'b40;
									}
								}
							}
							'b53: {
								v350 = (v234.wrapping_shr(6u64 as u32) as u32);
								v352 = (((v234 & 63u64)) as u32);
								v353 = 8u32.wrapping_mul(v350);
								v356 = (((v231.wrapping_add(((v353 as u64))) as u64)) as *const u64).read_unaligned();
								v360 = (((v231.wrapping_add(((v353.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
								v362 = v356.wrapping_shr(((v352 as u64)) as u32);
								v363 = v360.wrapping_shl(1u64 as u32);
								v368 = (((v362 | v363.wrapping_shl(((63u32.wrapping_sub(v352) as u64)) as u32))) & v348);
								v369 = i41532665ed449ef5(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
								v370 = (v32 as u64);
								v371 = v368.wrapping_mul(v370);
								if ((v32 == 0u32)) {
									v382 = 0u64;
									break 'b53;
								} else {
									if ((v32 >= 64u32)) {
										v406 = (!0u64);
										v382 = v406;
										break 'b53;
									} else {
										v409 = 1u64.wrapping_shl(v370 as u32).wrapping_sub(1u64);
										v382 = v409;
										break 'b53;
									}
								}
							}
							v384 = (v371.wrapping_shr(6u64 as u32) as u32);
							v386 = (((v371 & 63u64)) as u32);
							v387 = 8u32.wrapping_mul(v384);
							v390 = (((v369.wrapping_add(((v387 as u64))) as u64)) as *const u64).read_unaligned();
							v394 = (((v369.wrapping_add(((v387.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
							v396 = v390.wrapping_shr(((v386 as u64)) as u32);
							v397 = v394.wrapping_shl(1u64 as u32);
							v404 = v36.wrapping_add(((((((v396 | v397.wrapping_shl(((63u32.wrapping_sub(v386) as u64)) as u32))) & v382)) as i64)));
							v42 = splat64(v404 as u64);
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v42;
}


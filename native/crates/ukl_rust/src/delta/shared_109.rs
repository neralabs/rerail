//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `consolidate_place_items`'s chunk of every lane.
pub(super) unsafe fn ifecbd5fd1acf1392(cx: Cx) {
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
	i3c8e63206012c017(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `stats_of`, called.
pub(super) unsafe fn ifedb31f3161a479b(cx: Cx, k: R<2>, a0: u64, a1: u64) {
	let mut v4: R<2>;
	let mut v19: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v30: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v43: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v50: u32;
	let mut v51: u64;
	let mut v53: u64;
	let mut v54: u64;
	let mut v60: u32;
	let mut v70: u32;
	let mut v63: u32;
	let mut v68: u32;
	let mut v75: bool;
	let mut v77: u32;
	let mut v57: u64;
	v4 = k;
	v19 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v21 = (((v19.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v22 = (cx.fp as u64 + 6912);
	v23 = v22.wrapping_add(40u64);
	v24 = (cx.fp as u64 + 16128);
	i69b643167bec5af4(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v4, a0, a1);
	v26 = (cx.fp as u64 + 50176);
	{ let f = [(v26 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v24 as u64) as *mut u8, 240); }
	{ let f = [(v24 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v23 as u64) as *mut u8, 240); }
	v30 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
	(((v22 as u64)) as *mut u32).write_unaligned(((v30 as u32)));
	v33 = (cx.fp as u64 + 6916);
	v35 = (((a1.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
	(((v33 as u64)) as *mut u32).write_unaligned(((v35 as u32)));
	v38 = (cx.fp as u64 + 6920);
	v40 = (((a1.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
	(((v38 as u64)) as *mut u32).write_unaligned(((v40 as u32)));
	v43 = (cx.fp as u64 + 6924);
	(((v43 as u64)) as *mut u32).write_unaligned(v21);
	v45 = (cx.fp as u64 + 6928);
	(((v45 as u64)) as *mut u32).write_unaligned(6u32);
	v47 = (cx.fp as u64 + 6932);
	(((v47 as u64)) as *mut u32).write_unaligned(2u32);
	v50 = 0u32;
	'l1: loop {
		'b4: {
			v51 = v22.wrapping_add(24u64);
			v53 = ((v50 as u64)).wrapping_mul(4u64);
			v54 = v51.wrapping_add(v53);
			if ((v50 == 0u32)) {
				v60 = i06192742d3c87aba(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v4, v23);
				v70 = v60;
				break 'b4;
			} else {
				v63 = (((v22.wrapping_add(v53) as u64)) as *const u32).read_unaligned();
				v68 = (((a1.wrapping_add(((v63.wrapping_add(40u32).wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
				v70 = v68;
				break 'b4;
			}
		}
		'b9: {
			(((v54 as u64)) as *mut u32).write_unaligned(v70.wrapping_add(1024u32).wrapping_sub(1u32).checked_div(1024u32).unwrap_or(0));
			v75 = any(&v4);
			if v75 {
				v77 = v50.wrapping_add(1u32);
				if v75 {
					if ((v77 < 3u32)) {
						v50 = v77;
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
		v57 = (cx.fp as u64 + 24064);
		{ let f = [(v22 as u64); 8]; core::ptr::copy(f[first(&v4)] as *const u8, (v57 as u64) as *mut u8, 280); }
		return ;
	}
}

/// `state_get`, called.
pub(super) unsafe fn ifef6999b6163784d(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u32) -> R<4> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<4>;
	let mut v8: R<4>;
	let mut v10: R<4>;
	v0 = k;
	v5 = i6229144da768993e(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
	v6 = fla(cx.fp as u64 + 6400, 80);
	i9789d9f202dcc230(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v5);
	v8 = fla(cx.fp as u64 + 18432, 80);
	cpyb((cx.fp as u64 + 6400), (cx.fp as u64 + 18432), &v0, 80);
	v10 = i1b946283b0bb7b3e(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, v6, a2, splat(a3 as u32));
	return v10;
}

/// `delta_runs_end`, called.
pub(super) unsafe fn iff00ac86af19c977(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u64) -> u64 {
	let mut v6: R<2>;
	let mut v16: u64;
	let mut v17: bool;
	let mut v19: u64;
	let mut v20: u32;
	let mut v28: u64;
	let mut v24: u8;
	let mut v29: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v45: u32;
	let mut v62: u64;
	let mut v66: u64;
	let mut v51: u64;
	let mut v52: bool;
	let mut v63: u64;
	let mut v64: bool;
	let mut v67: u64;
	let mut v75: u64;
	let mut v54: u32;
	let mut v84: u32;
	let mut v85: u64;
	let mut v88: u64;
	let mut v86: bool;
	let mut v99: u64;
	let mut v102: u64;
	let mut v103: bool;
	let mut v105: u32;
	'b4: {
		v6 = k;
		v16 = 1095u64.checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		v17 = (0u32 < a1);
		if v17 {
			(v19, v20) = (v16, 0u32);
			'l3: loop {
				'b9: {
					v24 = (((a0.wrapping_add(((376u32.wrapping_add(v20) as u64))) as u64)) as *const u8).read_unaligned();
					if ((((v24 as u32)) == 1u32)) {
						v45 = 8u32;
						break 'b9;
					} else {
						v45 = 4u32;
						break 'b9;
					}
				}
				v51 = v19.wrapping_add((((v45 as u64)).wrapping_mul(a2))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
				v52 = any(&v6);
				if v52 {
					v54 = v20.wrapping_add(1u32);
					if v52 {
						if ((v54 < a1)) {
							(v19, v20) = (v51, v54);
							continue 'l3;
						} else {
							v28 = v51;
							break 'b4;
						}
					} else {
						v28 = v51;
						break 'b4;
					}
				} else {
					v28 = v51;
					break 'b4;
				}
			}
		} else {
			v28 = v16;
			break 'b4;
		}
	}
	'b11: {
		v29 = 4u64.wrapping_mul(a2);
		v37 = v28.wrapping_add(v29).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v29).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		v38 = 2u64.wrapping_mul(a2);
		if ((16u64 < v38)) {
			v62 = 16u64;
			'l10: loop {
				v63 = v62.wrapping_mul(2u64);
				v64 = any(&v6);
				if v64 {
					if ((v63 < v38)) {
						v62 = v63;
						continue 'l10;
					} else {
						v66 = v63;
						break 'b11;
					}
				} else {
					v66 = v63;
					break 'b11;
				}
			}
		} else {
			v66 = 16u64;
			break 'b11;
		}
	}
	'b23: {
		v67 = 4u64.wrapping_mul(v66);
		v75 = v37.wrapping_add(v67).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v67).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		if v17 {
			(v84, v85) = (0u32, v75);
			'l22: loop {
				'b28: {
					v86 = i358e1b068912476f(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v6, a0, v84);
					if v86 {
						v99 = v85.wrapping_add(v67).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v29).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
						v102 = v99;
						break 'b28;
					} else {
						v102 = v85;
						break 'b28;
					}
				}
				v103 = any(&v6);
				if v103 {
					v105 = v84.wrapping_add(1u32);
					if v103 {
						if ((v105 < a1)) {
							(v84, v85) = (v105, v102);
							continue 'l22;
						} else {
							v88 = v102;
							break 'b23;
						}
					} else {
						v88 = v102;
						break 'b23;
					}
				} else {
					v88 = v102;
					break 'b23;
				}
			}
		} else {
			v88 = v75;
			break 'b23;
		}
	}
	return v88;
}

/// `own_get`, called.
pub(super) unsafe fn iff018c3bdbf2442b(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> R<4> {
	let mut v0: R<2>;
	let mut v12: bool;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u64;
	let mut v26: u32;
	let mut v27: R<4>;
	let mut v33: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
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
			v27 = i5c355b2ceb0541f1(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v0, v21, splat(v26 as u32), splat(a2 as u32));
			v33 = v27;
			break 'b3;
		} else {
			v30 = i5a9dfbd6cb330e0f(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, v17, splat(v19.wrapping_add(40u32) as u32), splat(a1 as u32), splat(a2 as u32));
			v31 = v30;
			v33 = v31;
			break 'b3;
		}
	}
	return v33;
}

/// `seq_val`, called.
pub(super) unsafe fn iff214731f7e7a52d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v7: u32;
	let mut v9: u32;
	let mut v10: R<4>;
	let mut v14: R<4>;
	let mut v15: R<4>;
	let mut v18: R<4>;
	'b3: {
		v0 = k;
		v7 = (((a1 as u64)) as *const u32).read_unaligned();
		v9 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v10 = i008e7da1ae9bc03e(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, a1, a2);
		if ((v7 == 0u32)) {
			v14 = i4bfb12fbaf1bfbc2(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, a0, a1, a2, ((v9 >= 3u32)));
			v15 = i1b7299066cb59223(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v0, v9, v10, v14);
			v18 = v15;
			break 'b3;
		} else {
			v18 = v10;
			break 'b3;
		}
	}
	return v18;
}

/// `consolidate_open`'s chunk of every lane.
pub(super) unsafe fn iff85ca0d9a8e384a(cx: Cx) {
	let mut v8: R<2>;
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
	let mut v42: u32;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v58: u32;
	let mut v62: u32;
	let mut v67: u32;
	let mut v72: u32;
	let mut v86: u32;
	let mut v87: R<2>;
	let mut v88: u32;
	let mut v89: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v95: u32;
	let mut v76: u32;
	let mut v81: u32;
	let mut v99: u32;
	let mut v103: u64;
	let mut v106: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v120: u64;
	let mut v125: u32;
	let mut v126: bool;
	let mut v140: R<2>;
	let mut v137: u32;
	let mut v138: bool;
	let mut v131: u32;
	let mut v132: bool;
	let mut v141: bool;
	let mut v149: R<2>;
	let mut v145: u32;
	let mut v147: R<2>;
	let mut v161: R<4>;
	let mut v162: R<4>;
	let mut v164: R<4>;
	let mut v167: R<4>;
	let mut v168: u64;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: R<4>;
	let mut v172: R<2>;
	let mut v173: u32;
	let mut v174: R<4>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v157: u32;
	let mut v151: i32;
	let mut v153: R<2>;
	let mut v181: R<4>;
	let mut v185: u64;
	let mut v189: u32;
	let mut v190: u64;
	let mut v191: R<4>;
	let mut v193: R<4>;
	let mut v194: u64;
	let mut v195: R<4>;
	let mut v196: R<2>;
	let mut v197: u32;
	let mut v198: R<4>;
	let mut v199: R<2>;
	let mut v200: u32;
	let mut v203: u32;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: u32;
	let mut v227: u32;
	let mut v210: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v215: R<2>;
	let mut v217: R<4>;
	let mut v218: R<2>;
	let mut v220: R<2>;
	let mut v221: R<4>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: u32;
	let mut v228: R<4>;
	let mut v229: u64;
	let mut v230: R<4>;
	let mut v231: R<2>;
	let mut v232: u32;
	let mut v233: R<2>;
	let mut v234: u32;
	let mut v239: R<4>;
	let mut v244: R<2>;
	let mut v245: u32;
	let mut v246: R<2>;
	let mut v242: R<4>;
	let mut v284: R<2>;
	let mut v285: u32;
	let mut v286: R<2>;
	let mut v425: u32;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: u32;
	let mut v449: u32;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v253: R<2>;
	let mut v255: R<2>;
	let mut v257: R<2>;
	let mut v258: u32;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v293: R<2>;
	let mut v295: R<2>;
	let mut v297: R<2>;
	let mut v298: u32;
	let mut v432: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v437: R<2>;
	let mut v439: R<4>;
	let mut v440: R<2>;
	let mut v442: R<2>;
	let mut v443: R<4>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: u32;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: bool;
	let mut v262: R<2>;
	let mut v264: R<4>;
	let mut v267: R<4>;
	let mut v268: R<2>;
	let mut v269: u32;
	let mut v271: R<4>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v304: R<2>;
	let mut v305: bool;
	let mut v457: R<4>;
	let mut v462: R<2>;
	let mut v463: u32;
	let mut v464: R<2>;
	let mut v460: R<4>;
	let mut v502: R<2>;
	let mut v503: u32;
	let mut v504: R<2>;
	let mut v643: R<4>;
	let mut v644: u64;
	let mut v645: R<2>;
	let mut v646: u32;
	let mut v647: R<2>;
	let mut v648: u32;
	let mut v654: R<4>;
	let mut v655: u64;
	let mut v656: R<2>;
	let mut v657: u32;
	let mut v658: R<2>;
	let mut v659: u32;
	let mut v665: R<4>;
	let mut v666: u64;
	let mut v669: R<4>;
	let mut v670: u64;
	let mut v673: R<4>;
	let mut v674: u64;
	let mut v675: R<4>;
	let mut v676: R<2>;
	let mut v677: u32;
	let mut v278: R<4>;
	let mut v279: R<4>;
	let mut v282: bool;
	let mut v309: R<4>;
	let mut v310: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v471: R<2>;
	let mut v473: R<2>;
	let mut v475: R<2>;
	let mut v476: u32;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v511: R<2>;
	let mut v513: R<2>;
	let mut v515: R<2>;
	let mut v516: u32;
	let mut v411: R<2>;
	let mut v480: R<2>;
	let mut v482: R<4>;
	let mut v485: R<4>;
	let mut v486: R<2>;
	let mut v487: u32;
	let mut v489: R<4>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v522: R<2>;
	let mut v523: bool;
	let mut v687: R<4>;
	let mut v688: u64;
	let mut v690: u32;
	let mut v692: R<2>;
	let mut v695: R<2>;
	let mut v416: R<4>;
	let mut v417: R<2>;
	let mut v418: u32;
	let mut v419: u32;
	let mut v420: u32;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v323: R<2>;
	let mut v325: R<2>;
	let mut v335: R<2>;
	let mut v336: u32;
	let mut v337: R<2>;
	let mut v496: R<4>;
	let mut v497: R<4>;
	let mut v500: bool;
	let mut v527: R<4>;
	let mut v528: R<2>;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v698: bool;
	let mut v338: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v343: R<2>;
	let mut v345: R<2>;
	let mut v347: R<2>;
	let mut v348: u32;
	let mut v629: R<2>;
	let mut v700: R<4>;
	let mut v702: u32;
	let mut v703: u64;
	let mut v705: R<4>;
	let mut v706: u64;
	let mut v708: u32;
	let mut v709: R<4>;
	let mut v711: R<2>;
	let mut v712: R<2>;
	let mut v713: u64;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v717: R<2>;
	let mut v718: bool;
	let mut v352: R<4>;
	let mut v353: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v360: R<4>;
	let mut v361: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v392: u32;
	let mut v367: R<4>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v376: R<4>;
	let mut v380: u32;
	let mut v634: R<4>;
	let mut v635: R<2>;
	let mut v636: u32;
	let mut v637: u32;
	let mut v638: u32;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v541: R<2>;
	let mut v543: R<2>;
	let mut v553: R<2>;
	let mut v554: u32;
	let mut v555: R<2>;
	let mut v722: R<4>;
	let mut v726: u64;
	let mut v331: R<4>;
	let mut v332: R<4>;
	let mut v383: u32;
	let mut v384: u32;
	let mut v556: R<2>;
	let mut v558: R<2>;
	let mut v559: R<2>;
	let mut v561: R<2>;
	let mut v563: R<2>;
	let mut v565: R<2>;
	let mut v566: u32;
	let mut v731: u64;
	let mut v732: u32;
	let mut v733: bool;
	let mut v387: u64;
	let mut v388: u32;
	let mut v390: u32;
	let mut v570: R<4>;
	let mut v571: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v578: R<4>;
	let mut v579: R<2>;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v610: u32;
	let mut v585: R<4>;
	let mut v589: R<2>;
	let mut v590: R<2>;
	let mut v594: R<4>;
	let mut v598: u32;
	let mut v741: R<2>;
	let mut v737: u32;
	let mut v739: R<2>;
	let mut v403: u32;
	let mut v549: R<4>;
	let mut v550: R<4>;
	let mut v601: u32;
	let mut v602: u32;
	let mut v743: i32;
	let mut v605: u64;
	let mut v606: u32;
	let mut v608: u32;
	let mut v747: R<4>;
	let mut v748: bool;
	let mut v621: u32;
	let mut v755: R<4>;
	let mut v759: u64;
	let mut v751: u32;
	let mut v752: bool;
	let mut v770: R<2>;
	let mut v766: u32;
	let mut v768: R<2>;
	let mut v772: i32;
	let mut v776: R<4>;
	let mut v777: bool;
	let mut v781: R<4>;
	let mut v785: u64;
	'b5: {
		v8 = R([vdupq_n_u32(u32::MAX); 2]);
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
		v42 = 0u32;
		v52 = (((v12.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v54 = (((v12.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v55 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((v36 != 0)) {
			v58 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v62 = (((v36.wrapping_add((((v37 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v58 >= v62)) {
				return;
			} else {
				v67 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v72 = (((v36.wrapping_add((((v37.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v67 >= v72)) {
					return;
				} else {
					v76 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v81 = (((v36.wrapping_add((((v37.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v76 >= v81)) {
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
	v86 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v87 = iota(cx.lid0);
	v88 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v89 = (cx.fp as u64 + 16896);
	v90 = (cx.fp as u64 + 22528);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v8, v9, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35);
	v92 = (cx.fp as u64 + 101376);
	{ let f = [(v92 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v90 as u64) as *mut u8, 176); }
	{ let f = [(v90 as u64); 8]; core::ptr::copy(f[first(&v8)] as *const u8, (v89 as u64) as *mut u8, 176); }
	v95 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v8, v14, v12, v86);
	if ((v95 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v99 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v8, v14, v12, v95);
			v103 = v10.wrapping_add((((v95.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v106 = v11.wrapping_add(((v95.wrapping_mul(v54) as u64)));
			v112 = ((v95.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v113 = v13.wrapping_add(v112);
			v114 = v14.wrapping_add(v112);
			v115 = v86.wrapping_sub(v99);
			v117 = ceq_r(v87, splat(0u32 as u32));
			v118 = any(&v117);
			if v118 {
				'b17: {
					v120 = v41.wrapping_add(0u64);
					v125 = (((v113.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v126 = (v115 >= v125);
					if v126 {
						v140 = splat(if v126 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v137 = (((v114.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v138 = (v137 != 0u32);
							if v138 {
								v149 = splat(if v138 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v145 = (((v114.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v147 = bsl_r(v117, splat(if ((v145 != 0u32)) { u32::MAX } else { 0 }), splat(if v138 { u32::MAX } else { 0 }));
								v149 = v147;
								break 'b24;
							}
						}
						v151 = (words2(and_r(v149, splat(1)))[first(&v117)] as i32);
						v153 = bsl_r(v117, splat(if ((v151 != 0)) { u32::MAX } else { 0 }), splat(if v126 { u32::MAX } else { 0 }));
						v140 = v153;
						break 'b17;
					}
				}
				'b27: {
					v141 = (words2(v140)[first(&v117)] != 0);
					if v141 {
						v157 = 1u32;
						break 'b27;
					} else {
						v157 = 0u32;
						break 'b27;
					}
				}
				(((v120 as u64)) as *mut u32).write_unaligned(v157);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v131 = (((v41.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v132 = (v131 != 0u32);
		if v132 {
			return;
		} else {
			'b28: {
				v161 = fla(cx.fp as u64 + 29184, 208);
				v162 = fla(cx.fp as u64 + 35840, 208);
				ied2ce734295833d6(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v8, v89, v103, v106, true);
				v164 = fla(cx.fp as u64 + 103936, 208);
				cpyb((cx.fp as u64 + 35840), (cx.fp as u64 + 103936), &v8, 208);
				cpyb((cx.fp as u64 + 29184), (cx.fp as u64 + 35840), &v8, 208);
				v167 = fla(cx.fp as u64 + 42496, 64);
				v168 = v103.wrapping_add(4u64);
				v169 = (((v168 as u64)) as *const u32).read_unaligned();
				v170 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v8, v89, v169);
				v171 = fla(cx.fp as u64 + 29388, 208);
				v172 = ld_u32(((cx.fp as u64 + 29388)) as *const u8, iota(0), 208);
				v173 = (((cx.fp as u64 + 29388).wrapping_add(first(&v8) as u64 * 208)) as *const u32).read_unaligned();
				v174 = fla(cx.fp as u64 + 44544, 64);
				v176 = splat(if ((v170 == v170)) { u32::MAX } else { 0 });
				v177 = bic_r(v8, v176);
				v178 = any(&v177);
				if v178 {
					ie87e1bc2c60190ed(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v8, splat64(v170 as u64), splat(v173 as u32));
					v181 = fla(cx.fp as u64 + 87552, 64);
					cpyb((cx.fp as u64 + 44544), (cx.fp as u64 + 87552), &v8, 64);
					break 'b28;
				} else {
					ic16d842278ce6572(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v8, v170, v173);
					v185 = (cx.fp as u64 + 87552);
					cpy(at((cx.fp as u64 + 44544), iota(0), 64), [(v185 as u64); 8], &v8, 64);
					break 'b28;
				}
			}
			'b32: {
				cpyb((cx.fp as u64 + 42496), (cx.fp as u64 + 44544), &v8, 64);
				v189 = (((v168 as u64)) as *const u32).read_unaligned();
				v190 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v8, v89, v189);
				v191 = fla(cx.fp as u64 + 84480, 64);
				cpyb((cx.fp as u64 + 84480), (cx.fp as u64 + 42496), &v8, 64);
				v193 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
				v194 = (((cx.fp as u64 + 84480).wrapping_add(first(&v8) as u64 * 64)) as *const u64).read_unaligned();
				v195 = fla(cx.fp as u64 + 84508, 64);
				v196 = ld_u32(((cx.fp as u64 + 84508)) as *const u8, iota(0), 64);
				v197 = (((cx.fp as u64 + 84508).wrapping_add(first(&v8) as u64 * 64)) as *const u32).read_unaligned();
				v198 = fla(cx.fp as u64 + 84492, 64);
				v199 = ld_u32(((cx.fp as u64 + 84492)) as *const u8, iota(0), 64);
				v200 = (((cx.fp as u64 + 84492).wrapping_add(first(&v8) as u64 * 64)) as *const u32).read_unaligned();
				if ((0u32 < v200)) {
					(v203, v204, v205, v206, v207, v208, v209) = (0u32, splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), 0u32);
					'l31: loop {
						'b49: {
							v210 = add_r(splat(v203 as u32), v87);
							v212 = clt_r(v210, splat(v200 as u32));
							v213 = bic_r(v8, v212);
							v215 = add_r(splat(v197 as u32), mul_r(splat(4u32 as u32), v210));
							v217 = add64(splat64(v194 as u64), cat_w(v215, R([vdupq_n_u32(0); 2])));
							v218 = ld_u32(base_on(&v212, 0u64.wrapping_add((v194 as u64))), ix_on(v212, v215), 1);
							v220 = bsl_r(v213, splat(0u32 as u32), bsl_r(v212, v218, v204));
							v221 = fla(cx.fp as u64 + 91136, 8);
							v222 = and_r(v87, splat(7));
							v223 = R(core::array::from_fn(|r| vshlq_u32(v87.0[r], vdupq_n_s32(-3))));
							v224 = v88.checked_div(8u32).unwrap_or(0);
							if ((v224 <= 1u32)) {
								v239 = fla(cx.fp as u64 + 94208, 4);
								{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 94208)) as *mut u32).add(4 * r), v.0[r]); } }
								(v244, v245, v246) = (v220, 1u32, v205);
								'l37: loop {
									v247 = { let v = words2(v244); let l = words2(splat(v245 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
									v248 = iota(cx.lid0 % 32);
									v250 = cge_r(v248, splat(v245 as u32));
									v251 = bic_r(v8, v250);
									v253 = bsl_r(v251, v244, bsl_r(v250, v247, v246));
									v255 = cge_r(v222, splat(v245 as u32));
									v257 = bsl_r(v255, add_r(v244, v253), v244);
									v258 = v245.wrapping_shl(1u32 as u32);
									if ((v258 < 8u32)) {
										(v244, v245, v246) = (v257, v258, v253);
										continue 'l37;
									} else {
										v262 = { let v = words2(v257); let l = words2(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
										{ let v: R<2> = v262; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 94208)) as *mut u32).add(4 * r), v.0[r]); } }
										v264 = fla(cx.fp as u64 + 93952, 8);
										{ let i = words2(iota(0)); stjf_u32(sub_r(v257, v220), |j| (((cx.fp as u64 + 93952)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v267 = fla(cx.fp as u64 + 93956, 8);
										v268 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(4 * r))));
										v269 = (((cx.fp as u64 + 94208).wrapping_add(first(&v8) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words2(iota(0)); stjf_u32(splat(v269 as u32), |j| (((cx.fp as u64 + 93956)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v271 = fla(cx.fp as u64 + 95232, 8);
										cpyb((cx.fp as u64 + 95232), (cx.fp as u64 + 93952), &v8, 8);
										(v274, v275, v276, v277) = (v253, v206, v207, v208);
										break 'b49;
									}
								}
							} else {
								v242 = fla(cx.fp as u64 + 94208, 4);
								(v284, v285, v286) = (v220, 1u32, v206);
								'l38: loop {
									v287 = { let v = words2(v284); let l = words2(splat(v285 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
									v288 = iota(cx.lid0 % 32);
									v290 = cge_r(v288, splat(v285 as u32));
									v291 = bic_r(v8, v290);
									v293 = bsl_r(v291, v284, bsl_r(v290, v287, v286));
									v295 = cge_r(v222, splat(v285 as u32));
									v297 = bsl_r(v295, add_r(v284, v293), v284);
									v298 = v285.wrapping_shl(1u32 as u32);
									if ((v298 < 8u32)) {
										(v284, v285, v286) = (v297, v298, v293);
										continue 'l38;
									} else {
										'b57: {
											{ let v: R<2> = v297; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 94208)) as *mut u32).add(4 * r), v.0[r]); } }
											v304 = ceq_r(v222, splat(7u32 as u32));
											v305 = any(&v304);
											if v305 {
												v309 = add64(splat64(v41 as u64), mul64(cat_w(v223, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												v310 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(4 * r))));
												{ let i = words2(v223); stj_u32(v304, v310, |j| ((0u64.wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b57;
											} else {
												break 'b57;
											}
										}
										'b91: {
											if ((v224 <= 8u32)) {
												v318 = clt_r(v222, splat(v224 as u32));
												v319 = bic_r(v8, v318);
												v323 = ld_u32(base_on(&v318, 0u64.wrapping_add((v41 as u64))), ix_on(v318, v222), 4);
												v325 = bsl_r(v319, splat(0u32 as u32), bsl_r(v318, v323, v207));
												(v335, v336, v337) = (v325, 1u32, v208);
												'l73: loop {
													v338 = { let v = words2(v335); let l = words2(splat(v336 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
													v340 = cge_r(v288, splat(v336 as u32));
													v341 = bic_r(v8, v340);
													v343 = bsl_r(v341, v335, bsl_r(v340, v338, v337));
													v345 = cge_r(v222, splat(v336 as u32));
													v347 = bsl_r(v345, add_r(v335, v343), v335);
													v348 = v336.wrapping_shl(1u32 as u32);
													if ((v348 < 8u32)) {
														(v335, v336, v337) = (v347, v348, v343);
														continue 'l73;
													} else {
														v352 = fla(cx.fp as u64 + 93952, 8);
														v353 = sub_r(v347, v325);
														v355 = { let v = words2(v353); let l = words2(and_r(v223, splat(7u32 as u32))); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
														v356 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(4 * r))));
														{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v355, v356), v220), |j| (((cx.fp as u64 + 93952)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v360 = fla(cx.fp as u64 + 93956, 8);
														v361 = { let v = words2(v347); let l = words2(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
														{ let i = words2(iota(0)); stjf_u32(v361, |j| (((cx.fp as u64 + 93956)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v328, v329) = (v325, v343);
														break 'b91;
													}
												}
											} else {
												'b85: {
													if v118 {
														'b94: {
															if v118 {
																if ((0u32 < v224)) {
																	(v383, v384) = (0u32, 0u32);
																	'l101: loop {
																		v387 = v41.wrapping_add((((v383 as u64)).wrapping_mul(4u64)));
																		v388 = (((v387 as u64)) as *const u32).read_unaligned();
																		(((v387 as u64)) as *mut u32).write_unaligned(v384);
																		v390 = v384.wrapping_add(v388);
																		if v118 {
																			v403 = v383.wrapping_add(1u32);
																			if v118 {
																				if ((v403 < v224)) {
																					(v383, v384) = (v403, v390);
																					continue 'l101;
																				} else {
																					v392 = v390;
																					break 'b94;
																				}
																			} else {
																				v392 = v390;
																				break 'b94;
																			}
																		} else {
																			v392 = v390;
																			break 'b94;
																		}
																	}
																} else {
																	v392 = 0u32;
																	break 'b94;
																}
															} else {
																v392 = 0u32;
																break 'b94;
															}
														}
														(((v41.wrapping_add((((v224 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v392);
														break 'b85;
													} else {
														break 'b85;
													}
												}
												v367 = fla(cx.fp as u64 + 93952, 8);
												v371 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, v223, 4);
												v372 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(4 * r))));
												{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v371, v372), v220), |j| (((cx.fp as u64 + 93952)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v376 = fla(cx.fp as u64 + 93956, 8);
												v380 = (((v41.wrapping_add((((v224 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words2(iota(0)); stjf_u32(splat(v380 as u32), |j| (((cx.fp as u64 + 93956)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v328, v329) = (v207, v208);
												break 'b91;
											}
										}
										v331 = fla(cx.fp as u64 + 93952, 8);
										v332 = fla(cx.fp as u64 + 95232, 8);
										cpyb((cx.fp as u64 + 95232), (cx.fp as u64 + 93952), &v8, 8);
										(v274, v275, v276, v277) = (v205, v293, v328, v329);
										break 'b49;
									}
								}
							}
						}
						'b64: {
							v278 = fla(cx.fp as u64 + 95232, 8);
							v279 = fla(cx.fp as u64 + 91392, 8);
							cpyb((cx.fp as u64 + 91392), (cx.fp as u64 + 95232), &v8, 8);
							cpyb((cx.fp as u64 + 91136), (cx.fp as u64 + 91392), &v8, 8);
							v282 = any(&v212);
							if v282 {
								v411 = ld_u32(((cx.fp as u64 + 91136)) as *const u8, iota(0), 8);
								{ let i = words2(v215); stj_u32(v212, add_r(splat(v209 as u32), v411), |j| ((0u64.wrapping_add((v194 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b64;
							} else {
								break 'b64;
							}
						}
						v416 = fla(cx.fp as u64 + 91140, 8);
						v417 = ld_u32(((cx.fp as u64 + 91140)) as *const u8, iota(0), 8);
						v418 = (((cx.fp as u64 + 91140).wrapping_add(first(&v8) as u64 * 8)) as *const u32).read_unaligned();
						v419 = v209.wrapping_add(v418);
						v420 = v203.wrapping_add(v88);
						if ((v420 < v200)) {
							(v203, v204, v205, v206, v207, v208, v209) = (v420, v220, v274, v275, v276, v277, v419);
							continue 'l31;
						} else {
							v227 = v419;
							break 'b32;
						}
					}
				} else {
					v227 = 0u32;
					break 'b32;
				}
			}
			'b40: {
				v228 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
				v229 = (((cx.fp as u64 + 84480).wrapping_add(first(&v8) as u64 * 64)) as *const u64).read_unaligned();
				v230 = fla(cx.fp as u64 + 84512, 64);
				v231 = ld_u32(((cx.fp as u64 + 84512)) as *const u8, iota(0), 64);
				v232 = (((cx.fp as u64 + 84512).wrapping_add(first(&v8) as u64 * 64)) as *const u32).read_unaligned();
				v233 = ld_u32(((cx.fp as u64 + 84492)) as *const u8, iota(0), 64);
				v234 = (((cx.fp as u64 + 84492).wrapping_add(first(&v8) as u64 * 64)) as *const u32).read_unaligned();
				if ((0u32 < v234)) {
					(v425, v426, v427, v428, v429, v430, v431) = (0u32, splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), splat(v42 as u32), 0u32);
					'l39: loop {
						'b67: {
							v432 = add_r(splat(v425 as u32), v87);
							v434 = clt_r(v432, splat(v234 as u32));
							v435 = bic_r(v8, v434);
							v437 = add_r(splat(v232 as u32), mul_r(splat(4u32 as u32), v432));
							v439 = add64(splat64(v229 as u64), cat_w(v437, R([vdupq_n_u32(0); 2])));
							v440 = ld_u32(base_on(&v434, 0u64.wrapping_add((v229 as u64))), ix_on(v434, v437), 1);
							v442 = bsl_r(v435, splat(0u32 as u32), bsl_r(v434, v440, v426));
							v443 = fla(cx.fp as u64 + 91136, 8);
							v444 = and_r(v87, splat(7));
							v445 = R(core::array::from_fn(|r| vshlq_u32(v87.0[r], vdupq_n_s32(-3))));
							v446 = v88.checked_div(8u32).unwrap_or(0);
							if ((v446 <= 1u32)) {
								v457 = fla(cx.fp as u64 + 94208, 4);
								{ let v: R<2> = splat(0u32 as u32); for r in 0..2 { vst1q_u32((((cx.fp as u64 + 94208)) as *mut u32).add(4 * r), v.0[r]); } }
								(v462, v463, v464) = (v442, 1u32, v427);
								'l52: loop {
									v465 = { let v = words2(v462); let l = words2(splat(v463 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
									v466 = iota(cx.lid0 % 32);
									v468 = cge_r(v466, splat(v463 as u32));
									v469 = bic_r(v8, v468);
									v471 = bsl_r(v469, v462, bsl_r(v468, v465, v464));
									v473 = cge_r(v444, splat(v463 as u32));
									v475 = bsl_r(v473, add_r(v462, v471), v462);
									v476 = v463.wrapping_shl(1u32 as u32);
									if ((v476 < 8u32)) {
										(v462, v463, v464) = (v475, v476, v471);
										continue 'l52;
									} else {
										v480 = { let v = words2(v475); let l = words2(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
										{ let v: R<2> = v480; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 94208)) as *mut u32).add(4 * r), v.0[r]); } }
										v482 = fla(cx.fp as u64 + 93952, 8);
										{ let i = words2(iota(0)); stjf_u32(sub_r(v475, v442), |j| (((cx.fp as u64 + 93952)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v485 = fla(cx.fp as u64 + 93956, 8);
										v486 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(4 * r))));
										v487 = (((cx.fp as u64 + 94208).wrapping_add(first(&v8) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words2(iota(0)); stjf_u32(splat(v487 as u32), |j| (((cx.fp as u64 + 93956)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v489 = fla(cx.fp as u64 + 95232, 8);
										cpyb((cx.fp as u64 + 95232), (cx.fp as u64 + 93952), &v8, 8);
										(v492, v493, v494, v495) = (v471, v428, v429, v430);
										break 'b67;
									}
								}
							} else {
								v460 = fla(cx.fp as u64 + 94208, 4);
								(v502, v503, v504) = (v442, 1u32, v428);
								'l53: loop {
									v505 = { let v = words2(v502); let l = words2(splat(v503 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
									v506 = iota(cx.lid0 % 32);
									v508 = cge_r(v506, splat(v503 as u32));
									v509 = bic_r(v8, v508);
									v511 = bsl_r(v509, v502, bsl_r(v508, v505, v504));
									v513 = cge_r(v444, splat(v503 as u32));
									v515 = bsl_r(v513, add_r(v502, v511), v502);
									v516 = v503.wrapping_shl(1u32 as u32);
									if ((v516 < 8u32)) {
										(v502, v503, v504) = (v515, v516, v511);
										continue 'l53;
									} else {
										'b78: {
											{ let v: R<2> = v515; for r in 0..2 { vst1q_u32((((cx.fp as u64 + 94208)) as *mut u32).add(4 * r), v.0[r]); } }
											v522 = ceq_r(v444, splat(7u32 as u32));
											v523 = any(&v522);
											if v523 {
												v527 = add64(splat64(v41 as u64), mul64(cat_w(v445, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
												v528 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(4 * r))));
												{ let i = words2(v445); stj_u32(v522, v528, |j| ((0u64.wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												break 'b78;
											} else {
												break 'b78;
											}
										}
										'b111: {
											if ((v446 <= 8u32)) {
												v536 = clt_r(v444, splat(v446 as u32));
												v537 = bic_r(v8, v536);
												v541 = ld_u32(base_on(&v536, 0u64.wrapping_add((v41 as u64))), ix_on(v536, v444), 4);
												v543 = bsl_r(v537, splat(0u32 as u32), bsl_r(v536, v541, v429));
												(v553, v554, v555) = (v543, 1u32, v430);
												'l97: loop {
													v556 = { let v = words2(v553); let l = words2(splat(v554 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
													v558 = cge_r(v506, splat(v554 as u32));
													v559 = bic_r(v8, v558);
													v561 = bsl_r(v559, v553, bsl_r(v558, v556, v555));
													v563 = cge_r(v444, splat(v554 as u32));
													v565 = bsl_r(v563, add_r(v553, v561), v553);
													v566 = v554.wrapping_shl(1u32 as u32);
													if ((v566 < 8u32)) {
														(v553, v554, v555) = (v565, v566, v561);
														continue 'l97;
													} else {
														v570 = fla(cx.fp as u64 + 93952, 8);
														v571 = sub_r(v565, v543);
														v573 = { let v = words2(v571); let l = words2(and_r(v445, splat(7u32 as u32))); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
														v574 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(4 * r))));
														{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v573, v574), v442), |j| (((cx.fp as u64 + 93952)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v578 = fla(cx.fp as u64 + 93956, 8);
														v579 = { let v = words2(v565); let l = words2(splat(7u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs2(core::array::from_fn(f)) };
														{ let i = words2(iota(0)); stjf_u32(v579, |j| (((cx.fp as u64 + 93956)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v546, v547) = (v543, v561);
														break 'b111;
													}
												}
											} else {
												'b106: {
													if v118 {
														'b114: {
															if v118 {
																if ((0u32 < v446)) {
																	(v601, v602) = (0u32, 0u32);
																	'l118: loop {
																		v605 = v41.wrapping_add((((v601 as u64)).wrapping_mul(4u64)));
																		v606 = (((v605 as u64)) as *const u32).read_unaligned();
																		(((v605 as u64)) as *mut u32).write_unaligned(v602);
																		v608 = v602.wrapping_add(v606);
																		if v118 {
																			v621 = v601.wrapping_add(1u32);
																			if v118 {
																				if ((v621 < v446)) {
																					(v601, v602) = (v621, v608);
																					continue 'l118;
																				} else {
																					v610 = v608;
																					break 'b114;
																				}
																			} else {
																				v610 = v608;
																				break 'b114;
																			}
																		} else {
																			v610 = v608;
																			break 'b114;
																		}
																	}
																} else {
																	v610 = 0u32;
																	break 'b114;
																}
															} else {
																v610 = 0u32;
																break 'b114;
															}
														}
														(((v41.wrapping_add((((v446 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v610);
														break 'b106;
													} else {
														break 'b106;
													}
												}
												v585 = fla(cx.fp as u64 + 93952, 8);
												v589 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, v445, 4);
												v590 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64 + 94208)) as *const u32).add(4 * r))));
												{ let i = words2(iota(0)); stjf_u32(sub_r(add_r(v589, v590), v442), |j| (((cx.fp as u64 + 93952)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v594 = fla(cx.fp as u64 + 93956, 8);
												v598 = (((v41.wrapping_add((((v446 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												{ let i = words2(iota(0)); stjf_u32(splat(v598 as u32), |j| (((cx.fp as u64 + 93956)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												(v546, v547) = (v429, v430);
												break 'b111;
											}
										}
										v549 = fla(cx.fp as u64 + 93952, 8);
										v550 = fla(cx.fp as u64 + 95232, 8);
										cpyb((cx.fp as u64 + 95232), (cx.fp as u64 + 93952), &v8, 8);
										(v492, v493, v494, v495) = (v427, v511, v546, v547);
										break 'b67;
									}
								}
							}
						}
						'b86: {
							v496 = fla(cx.fp as u64 + 95232, 8);
							v497 = fla(cx.fp as u64 + 91392, 8);
							cpyb((cx.fp as u64 + 91392), (cx.fp as u64 + 95232), &v8, 8);
							cpyb((cx.fp as u64 + 91136), (cx.fp as u64 + 91392), &v8, 8);
							v500 = any(&v434);
							if v500 {
								v629 = ld_u32(((cx.fp as u64 + 91136)) as *const u8, iota(0), 8);
								{ let i = words2(v437); stj_u32(v434, add_r(splat(v431 as u32), v629), |j| ((0u64.wrapping_add((v229 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b86;
							} else {
								break 'b86;
							}
						}
						v634 = fla(cx.fp as u64 + 91140, 8);
						v635 = ld_u32(((cx.fp as u64 + 91140)) as *const u8, iota(0), 8);
						v636 = (((cx.fp as u64 + 91140).wrapping_add(first(&v8) as u64 * 8)) as *const u32).read_unaligned();
						v637 = v431.wrapping_add(v636);
						v638 = v425.wrapping_add(v88);
						if ((v638 < v234)) {
							(v425, v426, v427, v428, v429, v430, v431) = (v638, v442, v492, v493, v494, v495, v637);
							continue 'l39;
						} else {
							v449 = v637;
							break 'b40;
						}
					}
				} else {
					v449 = 0u32;
					break 'b40;
				}
			}
			'b54: {
				v450 = cne_r(v87, splat(0u32 as u32));
				v451 = v450;
				v452 = bic_r(v8, v451);
				v453 = any(&v452);
				if v453 {
					v643 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
					v644 = (((cx.fp as u64 + 84480).wrapping_add(first(&v452) as u64 * 64)) as *const u64).read_unaligned();
					v645 = ld_u32(((cx.fp as u64 + 84508)) as *const u8, iota(0), 64);
					v646 = (((cx.fp as u64 + 84508).wrapping_add(first(&v452) as u64 * 64)) as *const u32).read_unaligned();
					v647 = ld_u32(((cx.fp as u64 + 84492)) as *const u8, iota(0), 64);
					v648 = (((cx.fp as u64 + 84492).wrapping_add(first(&v452) as u64 * 64)) as *const u32).read_unaligned();
					(((v644.wrapping_add(((v646.wrapping_add(4u32.wrapping_mul(v648)) as u64))) as u64)) as *mut u32).write_unaligned(v227);
					v654 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
					v655 = (((cx.fp as u64 + 84480).wrapping_add(first(&v452) as u64 * 64)) as *const u64).read_unaligned();
					v656 = ld_u32(((cx.fp as u64 + 84512)) as *const u8, iota(0), 64);
					v657 = (((cx.fp as u64 + 84512).wrapping_add(first(&v452) as u64 * 64)) as *const u32).read_unaligned();
					v658 = ld_u32(((cx.fp as u64 + 84492)) as *const u8, iota(0), 64);
					v659 = (((cx.fp as u64 + 84492).wrapping_add(first(&v452) as u64 * 64)) as *const u32).read_unaligned();
					(((v655.wrapping_add(((v657.wrapping_add(4u32.wrapping_mul(v659)) as u64))) as u64)) as *mut u32).write_unaligned(v449);
					v665 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
					v666 = (((cx.fp as u64 + 84480).wrapping_add(first(&v452) as u64 * 64)) as *const u64).read_unaligned();
					(((v666.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(v227);
					v669 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
					v670 = (((cx.fp as u64 + 84480).wrapping_add(first(&v452) as u64 * 64)) as *const u64).read_unaligned();
					(((v670.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(v449);
					v673 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
					v674 = (((cx.fp as u64 + 84480).wrapping_add(first(&v452) as u64 * 64)) as *const u64).read_unaligned();
					v675 = fla(cx.fp as u64 + 84528, 64);
					v676 = ld_u32(((cx.fp as u64 + 84528)) as *const u8, iota(0), 64);
					v677 = (((cx.fp as u64 + 84528).wrapping_add(first(&v452) as u64 * 64)) as *const u32).read_unaligned();
					(((v674.wrapping_add(((v677.wrapping_add(4u32.wrapping_mul(v227)) as u64))) as u64)) as *mut u32).write_unaligned(v449);
					break 'b54;
				} else {
					break 'b54;
				}
			}
			'b70: {
				if v453 {
					cpyb((cx.fp as u64 + 84480), (cx.fp as u64 + 42496), &v452, 64);
					v687 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
					v688 = (((cx.fp as u64 + 84480).wrapping_add(first(&v452) as u64 * 64)) as *const u64).read_unaligned();
					v690 = (((v688.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v692 = bsl_r(v452, splat(if ((v690 != 0u32)) { u32::MAX } else { 0 }), v450);
					v695 = v692;
					break 'b70;
				} else {
					v695 = v450;
					break 'b70;
				}
			}
			v696 = v695;
			v697 = bic_r(v8, v696);
			v698 = any(&v697);
			if v698 {
				'b100: {
					v700 = fla(cx.fp as u64 + 46848, 104);
					v702 = (((v103.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v703 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v697, v89, v702);
					cpyb((cx.fp as u64 + 84480), (cx.fp as u64 + 42496), &v697, 64);
					v705 = ld_u64(((cx.fp as u64 + 84480)) as *const u8, iota(0), 64);
					v706 = (((cx.fp as u64 + 84480).wrapping_add(first(&v697) as u64 * 64)) as *const u64).read_unaligned();
					v708 = (((v706.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v709 = fla(cx.fp as u64 + 50176, 104);
					v711 = splat(if ((v703 == v703)) { u32::MAX } else { 0 });
					v712 = bic_r(v697, v711);
					v713 = (l64(v161)[first(&v697)] as u64);
					v715 = eq64(v161, splat64(v713 as u64));
					v716 = bic_r(v697, v715);
					v717 = orr_r(v712, v716);
					v718 = any(&v717);
					if v718 {
						i6f1a1859c848851d(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v697, splat64(v703 as u64), v161, splat(v708 as u32));
						v722 = fla(cx.fp as u64 + 110080, 104);
						cpyb((cx.fp as u64 + 50176), (cx.fp as u64 + 110080), &v697, 104);
						break 'b100;
					} else {
						icd19500903a878d0(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v697, v703, v713, v708);
						v726 = (cx.fp as u64 + 110080);
						cpy(at((cx.fp as u64 + 50176), iota(0), 104), [(v726 as u64); 8], &v697, 104);
						break 'b100;
					}
				}
				'b115: {
					cpyb((cx.fp as u64 + 46848), (cx.fp as u64 + 50176), &v697, 104);
					i903cafc2c9cc4174(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v697, v161, v167, v190, v700, 3u32, v114);
					v731 = v114.wrapping_add(360u64);
					v732 = (((v731 as u64)) as *const u32).read_unaligned();
					v733 = (v732 != 0u32);
					if v733 {
						v741 = splat(if v733 { u32::MAX } else { 0 });
						break 'b115;
					} else {
						v737 = (((v114.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v739 = bsl_r(v697, splat(if ((v737 != 0u32)) { u32::MAX } else { 0 }), splat(if v733 { u32::MAX } else { 0 }));
						v741 = v739;
						break 'b115;
					}
				}
				'b127: {
					v743 = (words2(and_r(v741, splat(1)))[first(&v697)] as i32);
					if ((!((v743 != 0)))) {
						'b130: {
							v747 = fla(cx.fp as u64 + 53504, 472);
							v748 = any(&v716);
							if v748 {
								i9cbbdd235a09c338(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v697, v161, splat64(v190 as u64));
								v755 = fla(cx.fp as u64 + 121344, 472);
								cpyb((cx.fp as u64 + 53504), (cx.fp as u64 + 121344), &v697, 472);
								break 'b130;
							} else {
								i63804ae9a36c95cb(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v697, v713, v190);
								v759 = (cx.fp as u64 + 121344);
								cpy(at((cx.fp as u64 + 53504), iota(0), 472), [(v759 as u64); 8], &v697, 472);
								break 'b130;
							}
						}
						i33184a7fbfd6c087(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v697, v190, v747, v114);
						break 'b127;
					} else {
						break 'b127;
					}
				}
				'b135: {
					v751 = (((v731 as u64)) as *const u32).read_unaligned();
					v752 = (v751 != 0u32);
					if v752 {
						v770 = splat(if v752 { u32::MAX } else { 0 });
						break 'b135;
					} else {
						v766 = (((v114.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v768 = bsl_r(v697, splat(if ((v766 != 0u32)) { u32::MAX } else { 0 }), splat(if v752 { u32::MAX } else { 0 }));
						v770 = v768;
						break 'b135;
					}
				}
				v772 = (words2(and_r(v770, splat(1)))[first(&v697)] as i32);
				if ((!((v772 != 0)))) {
					'b140: {
						v776 = fla(cx.fp as u64 + 68608, 472);
						v777 = any(&v716);
						if v777 {
							i9cbbdd235a09c338(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v697, v161, splat64(v190 as u64));
							v781 = fla(cx.fp as u64 + 121344, 472);
							cpyb((cx.fp as u64 + 68608), (cx.fp as u64 + 121344), &v697, 472);
							break 'b140;
						} else {
							i63804ae9a36c95cb(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v697, v713, v190);
							v785 = (cx.fp as u64 + 121344);
							cpy(at((cx.fp as u64 + 68608), iota(0), 472), [(v785 as u64); 8], &v697, 472);
							break 'b140;
						}
					}
					i5a96d648e8103f87(Cx { fp: cx.fp.wrapping_add(84480), ..cx }, v697, v161, v190, v776, v114);
					return;
				} else {
					return;
				}
			} else {
				return;
			}
		}
	}
}

/// `state_get`, called.
pub(super) unsafe fn iff86e5aca1ca8464(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<4>;
	let mut v8: R<4>;
	let mut v10: R<4>;
	v0 = k;
	v5 = id3428fec0fb8c6cf(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
	v6 = fla(cx.fp as u64 + 6400, 80);
	i9789d9f202dcc230(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v5);
	v8 = fla(cx.fp as u64 + 18432, 80);
	cpyb((cx.fp as u64 + 6400), (cx.fp as u64 + 18432), &v0, 80);
	v10 = i1b946283b0bb7b3e(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, v6, splat(a2 as u32), a3);
	return v10;
}

/// `wv_rfits`, called.
pub(super) unsafe fn iff8b756d2ec2900c(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v7: R<2>;
	let mut v9: u32;
	let mut v19: bool;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v43: bool;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v67: R<2>;
	let mut v68: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v79: R<4>;
	let mut v80: R<4>;
	let mut v84: R<2>;
	let mut v87: R<4>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v99: R<4>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v119: R<4>;
	let mut v120: R<4>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	'b4: {
		v2 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v9 = 0u32;
		v19 = false;
		v20 = (l64(a0)[first(&v2)] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v2, v22);
		v24 = (l64(a2)[first(&v2)] as u64);
		v26 = eq64(a2, splat64(v24 as u64));
		v27 = bic_r(v2, v26);
		v28 = orr_r(v23, v27);
		v29 = any(&v28);
		if v29 {
			(v36, v37, v38, v39, v40, v41, v42) = (v2, splat(0u32 as u32), splat(v9 as u32), splat(v9 as u32), splat(if v19 { u32::MAX } else { 0 }), v7, splat(if v19 { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v43 = any(&v36);
					if v43 {
						v50 = add64(a0, splat64(176u64 as u64));
						v51 = lda_u64(v50, v36);
						v55 = lda_u32(add64(v51, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v36);
						v56 = bsl_r(v36, v55, v38);
						v58 = clt_r(v37, v56);
						v59 = and_r(v36, v58);
						v60 = any(&v59);
						if v60 {
							'b12: {
								v67 = bsl_r(v59, add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v37)))), v39);
								v68 = lda_u64(v50, v59);
								v69 = cat_w(v67, R([vdupq_n_u32(0); 2]));
								v71 = lda_u32(add64(v68, v69), v59);
								v73 = ceq_r(v71, splat(3u32 as u32));
								v74 = and_r(v59, v73);
								v75 = bic_r(v59, v73);
								v76 = any(&v74);
								if v76 {
									v79 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v74, a2, a3, v37);
									v80 = lda_u64(v50, v74);
									v84 = lda_u32(add64(v80, cat_w(add_r(v67, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v74);
									v87 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v74, a2, a3, and_r(R(core::array::from_fn(|r| vshlq_u32(v84.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
									v89 = ne64(v79, v87);
									v90 = and_r(v74, v89);
									v91 = bsl_r(v90, splat(if false { u32::MAX } else { 0 }), v40);
									v92 = orr_r(v41, v90);
									(v95, v96) = (v91, v92);
									break 'b12;
								} else {
									(v95, v96) = (v40, v41);
									break 'b12;
								}
							}
							'b17: {
								v97 = any(&v75);
								if v97 {
									'b18: {
										v99 = lda_u64(v50, v75);
										v101 = lda_u32(add64(v99, v69), v75);
										v102 = ceq_r(v101, splat(2u32 as u32));
										v104 = orr_r(v102, ceq_r(v101, splat(4u32 as u32)));
										v107 = bsl_r(v75, orr_r(v104, ceq_r(v101, splat(5u32 as u32))), v42);
										v108 = v107;
										v109 = and_r(v75, v108);
										v110 = any(&v109);
										if v110 {
											v119 = i6ec1abd6c96c65a2(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v109, a2, a3, v37);
											v120 = ib44999566a8d472e(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v109, a0, v67);
											v122 = bsl_r(v109, ne64(v119, v120), v107);
											v125 = v122;
											break 'b18;
										} else {
											v125 = v107;
											break 'b18;
										}
									}
									v126 = v125;
									v127 = and_r(v75, v126);
									v128 = bsl_r(v127, splat(if false { u32::MAX } else { 0 }), v95);
									v129 = orr_r(v96, v127);
									(v113, v114, v115) = (v129, v128, v107);
									break 'b17;
								} else {
									(v113, v114, v115) = (v96, v95, v42);
									break 'b17;
								}
							}
							v116 = bic_r(v59, v113);
							v117 = any(&v116);
							if v117 {
								v132 = bsl_r(v116, add_r(v37, splat(1u32 as u32)), v37);
								(v36, v37, v38, v39, v40, v41, v42) = (v116, v132, v56, v67, v114, v113, v115);
								continue 'l3;
							} else {
								(v45, v46) = (v113, v114);
								break 'b9;
							}
						} else {
							(v45, v46) = (v41, v40);
							break 'b9;
						}
					} else {
						(v45, v46) = (v41, v40);
						break 'b9;
					}
				}
				v47 = bic_r(v2, v45);
				v48 = bsl_r(v47, splat(if true { u32::MAX } else { 0 }), v46);
				v34 = v48;
				break 'b4;
			}
		} else {
			v32 = ibd9071d312a08068(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v20, a1, v24, a3);
			v34 = v32;
			break 'b4;
		}
	}
	return v34;
}

/// `cache_commit_commit`'s chunk of every lane.
pub(super) unsafe fn iffd5b7d7617a3205(cx: Cx) {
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
	i5c0774b7bda5a0c2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}


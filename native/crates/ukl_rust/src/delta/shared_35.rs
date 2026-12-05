//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `enc_sizes`, called.
pub(super) unsafe fn i6ed44480cb31df22(cx: Cx, k: R<2>, a0: u64, a1: u32) {
	let mut v9: R<2>;
	let mut v26: u32;
	let mut v27: i64;
	let mut v29: i64;
	let mut v30: u64;
	let mut v31: u64;
	let mut v33: i64;
	let mut v35: u32;
	let mut v37: i64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v43: bool;
	let mut v48: bool;
	let mut v46: bool;
	let mut v50: u64;
	let mut v54: i64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v71: u64;
	let mut v73: u64;
	let mut v75: u64;
	let mut v77: u64;
	let mut v80: bool;
	let mut v82: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v96: u64;
	let mut v97: u64;
	let mut v98: i64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: i64;
	let mut v103: u64;
	let mut v104: u64;
	let mut v105: u64;
	let mut v110: u32;
	let mut v115: u64;
	let mut v117: u64;
	let mut v120: i64;
	let mut v122: bool;
	let mut v123: u64;
	let mut v124: u64;
	let mut v126: u64;
	let mut v128: u64;
	let mut v130: u64;
	let mut v131: i64;
	let mut v132: bool;
	let mut v136: bool;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v141: u64;
	let mut v142: u64;
	let mut v146: u64;
	let mut v147: u32;
	let mut v157: u64;
	let mut v158: u64;
	let mut v159: u64;
	let mut v161: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: u32;
	let mut v174: u64;
	let mut v175: u64;
	let mut v179: u64;
	let mut v180: bool;
	let mut v182: u64;
	let mut v192: u64;
	let mut v184: u64;
	let mut v185: u32;
	let mut v190: u64;
	let mut v194: u64;
	let mut v196: u64;
	let mut v206: u64;
	let mut v198: u64;
	let mut v199: u32;
	let mut v204: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v214: u64;
	let mut v218: u64;
	let mut v219: u64;
	let mut v224: u64;
	let mut v228: u64;
	let mut v229: u64;
	let mut v230: u32;
	let mut v235: u64;
	let mut v236: u32;
	let mut v244: u64;
	let mut v245: u64;
	let mut v246: u64;
	let mut v250: u64;
	let mut v251: u64;
	let mut v252: u64;
	let mut v255: u64;
	let mut v256: u64;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: u64;
	let mut v262: u64;
	let mut v263: u64;
	let mut v264: u64;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: u64;
	let mut v271: u64;
	let mut v273: u64;
	let mut v274: u64;
	let mut v276: u64;
	'b3: {
		v9 = k;
		v26 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a0 as u64)) as *const i64).read_unaligned();
		v29 = (((a0.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v30 = a0.wrapping_add(40u64);
		v31 = (((v30 as u64)) as *const u64).read_unaligned();
		v33 = (((a0.wrapping_add(48u64) as u64)) as *const i64).read_unaligned();
		v35 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v37 = (((a0.wrapping_add(16u64) as u64)) as *const i64).read_unaligned();
		v39 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v40 = (cx.fp as u64).wrapping_add(3072);
		core::ptr::copy((a0 as u64) as *const u8, (v40 as u64) as *mut u8, 88);
		v42 = (cx.fp as u64).wrapping_add(3160);
		v43 = (v26 == 0u32);
		if v43 {
			v48 = v43;
			break 'b3;
		} else {
			v46 = (v27 == v29);
			v48 = v46;
			break 'b3;
		}
	}
	'b6: {
		(((v42 as u64)) as *mut u8).write_unaligned((v48 as u8));
		v50 = v40.wrapping_add(96u64);
		if v43 {
			v54 = (0i64 as i64);
			break 'b6;
		} else {
			v54 = v27;
			break 'b6;
		}
	}
	v55 = (cx.fp as u64).wrapping_add(24064);
	(((v55 as u64)) as *mut u32).write_unaligned(0u32);
	v57 = (cx.fp as u64).wrapping_add(24068);
	(((v57 as u64)) as *mut u32).write_unaligned(0u32);
	v59 = (cx.fp as u64).wrapping_add(24072);
	(((v59 as u64)) as *mut u32).write_unaligned(0u32);
	v61 = (cx.fp as u64).wrapping_add(24076);
	(((v61 as u64)) as *mut u32).write_unaligned(0u32);
	v63 = (cx.fp as u64).wrapping_add(24080);
	(((v63 as u64)) as *mut u32).write_unaligned(v26);
	v65 = (cx.fp as u64).wrapping_add(24088);
	(((v65 as u64)) as *mut i64).write_unaligned(v54);
	v67 = (cx.fp as u64).wrapping_add(24096);
	(((v67 as u64)) as *mut i64).write_unaligned((0i64 as i64));
	v69 = (cx.fp as u64).wrapping_add(24104);
	(((v69 as u64)) as *mut i64).write_unaligned((0i64 as i64));
	v71 = (cx.fp as u64).wrapping_add(24112);
	(((v71 as u64)) as *mut u64).write_unaligned(1u64);
	v73 = (cx.fp as u64).wrapping_add(24120);
	(((v73 as u64)) as *mut u64).write_unaligned(0u64);
	v75 = (cx.fp as u64).wrapping_add(26112);
	core::ptr::copy((v55 as u64) as *const u8, (v75 as u64) as *mut u8, 64);
	v77 = (cx.fp as u64).wrapping_add(11008);
	core::ptr::copy((v75 as u64) as *const u8, (v77 as u64) as *mut u8, 64);
	core::ptr::copy((v77 as u64) as *const u8, (v50 as u64) as *mut u8, 64);
	v80 = ((((v42 as u64)) as *const u8).read_unaligned() != 0);
	if v80 {
		v82 = (cx.fp as u64).wrapping_add(15360);
		core::ptr::copy((v40 as u64) as *const u8, (v82 as u64) as *mut u8, 248);
		return ;
	} else {
		'b11: {
			v85 = (cx.fp as u64).wrapping_add(13312);
			v86 = a0.wrapping_add(56u64);
			v87 = (cx.fp as u64).wrapping_add(23552);
			core::ptr::copy((v86 as u64) as *const u8, (v87 as u64) as *mut u8, 16);
			v89 = (cx.fp as u64).wrapping_add(24064);
			core::ptr::copy((v30 as u64) as *const u8, (v89 as u64) as *mut u8, 16);
			v91 = (cx.fp as u64).wrapping_add(24576);
			v92 = (((v87 as u64)) as *const u64).read_unaligned();
			v93 = (((v89 as u64)) as *const u64).read_unaligned();
			(((v91 as u64)) as *mut u64).write_unaligned(v92.wrapping_sub(v93));
			v96 = (cx.fp as u64).wrapping_add(24584);
			v97 = (cx.fp as u64).wrapping_add(23560);
			v98 = (((v97 as u64)) as *const i64).read_unaligned();
			v99 = (v98 as u64);
			v100 = (cx.fp as u64).wrapping_add(24072);
			v101 = (((v100 as u64)) as *const i64).read_unaligned();
			v103 = v99.wrapping_sub(((v101 as u64)));
			v104 = (((v87 as u64)) as *const u64).read_unaligned();
			v105 = (((v89 as u64)) as *const u64).read_unaligned();
			if ((v104 < v105)) {
				v110 = 1u32;
				break 'b11;
			} else {
				v110 = 0u32;
				break 'b11;
			}
		}
		'b14: {
			(((v96 as u64)) as *mut i64).write_unaligned(((v103.wrapping_sub(((v110 as u64))) as i64)));
			v115 = (cx.fp as u64).wrapping_add(25088);
			core::ptr::copy((v91 as u64) as *const u8, (v115 as u64) as *mut u8, 16);
			v117 = (cx.fp as u64).wrapping_add(13824);
			core::ptr::copy((v115 as u64) as *const u8, (v117 as u64) as *mut u8, 16);
			core::ptr::copy((v117 as u64) as *const u8, (v85 as u64) as *mut u8, 16);
			v120 = (v31 as i64);
			v122 = (v120.wrapping_shr((63i64 as i64) as u32) == v33);
			v123 = (cx.fp as u64).wrapping_add(3304);
			v124 = (!0u64);
			(((v123 as u64)) as *mut u64).write_unaligned(v124);
			v126 = (cx.fp as u64).wrapping_add(3248);
			(((v126 as u64)) as *mut u32).write_unaligned(64u32);
			v128 = (cx.fp as u64).wrapping_add(3256);
			(((v128 as u64)) as *mut i64).write_unaligned((0i64 as i64));
			v130 = (cx.fp as u64).wrapping_add(13320);
			v131 = (((v130 as u64)) as *const i64).read_unaligned();
			v132 = (v131 == (0i64 as i64));
			if v132 {
				v136 = v122;
				break 'b14;
			} else {
				v136 = v132;
				break 'b14;
			}
		}
		'b17: {
			v137 = splat(if v136 { u32::MAX } else { 0 });
			v138 = and_r(v9, v137);
			v139 = any(&v138);
			if v139 {
				v141 = (((v85 as u64)) as *const u64).read_unaligned();
				v142 = (v141.leading_zeros() as u64);
				(((v126 as u64)) as *mut u32).write_unaligned(64u32.wrapping_sub(((v142 as u32))));
				v146 = (v26 as u64);
				v147 = (((v126 as u64)) as *const u32).read_unaligned();
				(((v123 as u64)) as *mut u64).write_unaligned(v146.wrapping_mul(((v147 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64));
				(((v128 as u64)) as *mut i64).write_unaligned(v120);
				break 'b17;
			} else {
				break 'b17;
			}
		}
		'b20: {
			v157 = (cx.fp as u64).wrapping_add(3232);
			v158 = (v29 as u64);
			v159 = (v27 as u64);
			v161 = (v158.wrapping_sub(v159).leading_zeros() as u64);
			(((v157 as u64)) as *mut u32).write_unaligned(64u32.wrapping_sub(((v161 as u32))));
			v165 = (cx.fp as u64).wrapping_add(3264);
			v166 = (v26 as u64);
			v167 = (((v157 as u64)) as *const u32).read_unaligned();
			(((v165 as u64)) as *mut u64).write_unaligned(v166.wrapping_mul(((v167 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64));
			v174 = (cx.fp as u64).wrapping_add(3236);
			v175 = (v166.leading_zeros() as u64);
			(((v174 as u64)) as *mut u32).write_unaligned(64u32.wrapping_sub(((v175 as u32))));
			v179 = (cx.fp as u64).wrapping_add(3272);
			v180 = (v35 > a1);
			if v180 {
				v182 = v124.checked_div(4u64).unwrap_or(0);
				v192 = v182;
				break 'b20;
			} else {
				v184 = (v35 as u64);
				v185 = (((v157 as u64)) as *const u32).read_unaligned();
				v190 = v184.wrapping_mul(((v185 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				v192 = v190;
				break 'b20;
			}
		}
		'b23: {
			(((v179 as u64)) as *mut u64).write_unaligned(v192);
			v194 = (cx.fp as u64).wrapping_add(3280);
			if v180 {
				v196 = v124.checked_div(4u64).unwrap_or(0);
				v206 = v196;
				break 'b23;
			} else {
				v198 = (v35 as u64);
				v199 = (((v174 as u64)) as *const u32).read_unaligned();
				v204 = v198.wrapping_mul(((v199 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				v206 = v204;
				break 'b23;
			}
		}
		'b26: {
			(((v194 as u64)) as *mut u64).write_unaligned(v206);
			v210 = v26.wrapping_add(128u32).wrapping_sub(1u32).wrapping_shr(7u32 as u32);
			v211 = (cx.fp as u64).wrapping_add(3240);
			v214 = ((((v37 as u64)).wrapping_sub(v159)).leading_zeros() as u64);
			(((v211 as u64)) as *mut u32).write_unaligned(64u32.wrapping_sub(((v214 as u32))));
			v218 = (cx.fp as u64).wrapping_add(3244);
			v219 = (v39.leading_zeros() as u64);
			(((v218 as u64)) as *mut u32).write_unaligned(7u32.wrapping_add(64u32.wrapping_sub(((v219 as u32)))));
			v224 = (cx.fp as u64).wrapping_add(3288);
			(((v224 as u64)) as *mut u64).write_unaligned(v39.checked_div(64u64).unwrap_or(0).wrapping_add(2u64));
			v228 = (cx.fp as u64).wrapping_add(3296);
			v229 = (v210 as u64);
			v230 = (((v211 as u64)) as *const u32).read_unaligned();
			v235 = v229.wrapping_mul(((v230 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
			v236 = (((v218 as u64)) as *const u32).read_unaligned();
			(((v228 as u64)) as *mut u64).write_unaligned(v235.wrapping_add(v229.wrapping_mul(((v236 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64)));
			v244 = (((v165 as u64)) as *const u64).read_unaligned();
			v245 = (((v179 as u64)) as *const u64).read_unaligned();
			v246 = (((v194 as u64)) as *const u64).read_unaligned();
			if ((v245.wrapping_add(v246) < v244)) {
				v250 = (((v179 as u64)) as *const u64).read_unaligned();
				v251 = (((v194 as u64)) as *const u64).read_unaligned();
				v252 = v250.wrapping_add(v251);
				v255 = v252;
				break 'b26;
			} else {
				v255 = v244;
				break 'b26;
			}
		}
		v256 = (((v123 as u64)) as *const u64).read_unaligned();
		v258 = splat(if ((v256 < v255)) { u32::MAX } else { 0 });
		v259 = and_r(v9, v258);
		v260 = bic_r(v9, v258);
		v261 = (((base_on(&v259, (v123 as u64)) as u64)) as *const u64).read_unaligned();
		v262 = if any(&v260) { v255 } else { v261 };
		v263 = (((v224 as u64)) as *const u64).read_unaligned();
		v264 = (((v228 as u64)) as *const u64).read_unaligned();
		v267 = splat(if ((v263.wrapping_add(v264) < v262)) { u32::MAX } else { 0 });
		v268 = and_r(v9, v267);
		v269 = bic_r(v9, v267);
		v270 = (((base_on(&v268, (v224 as u64)) as u64)) as *const u64).read_unaligned();
		v271 = (((base_on(&v268, (v228 as u64)) as u64)) as *const u64).read_unaligned();
		v273 = if any(&v269) { v262 } else { v270.wrapping_add(v271) };
		v274 = (cx.fp as u64).wrapping_add(3312);
		(((v274 as u64)) as *mut u64).write_unaligned(v273);
		v276 = (cx.fp as u64).wrapping_add(15360);
		core::ptr::copy((v40 as u64) as *const u8, (v276 as u64) as *mut u8, 248);
		return ;
	}
}

/// `intern_scan`'s chunk of every lane.
pub(super) unsafe fn i6f2813eb09f2dfe1(cx: Cx) {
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
	i233d0aeb154c0b75(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `consolidate_header_items_inner`, called.
pub(super) unsafe fn i6f358312c1253537(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v115: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v60 = i01424d517342ba6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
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
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words2(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_xpasses_items_inner`, called.
pub(super) unsafe fn i6f455c000b6d2e6f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	let mut v142: R<2>;
	let mut v145: R<2>;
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
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v142 = i521abe90fa4374f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = splat(v43 as u32);
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), v145))[first(&v60) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `claim`, called.
pub(super) unsafe fn i6f6e77cf99b2c312(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v10: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v10 = 0u32;
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19, v20) = (v1, splat(v15 as u32), splat(v10 as u32), v7);
	'l1: loop {
		'b4: {
			v22 = sub_r(add_r(v18, a3), splat(1u32 as u32));
			v25 = and_r(v22, mvn_r(sub_r(a3, splat(1u32 as u32))));
			v26 = cat_w(v25, R([vdupq_n_u32(0); 2]));
			v29 = if3c3f1fec38a7e9d(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v17, a0, a1, add64(v26, cat_w(a2, R([vdupq_n_u32(0); 2]))));
			v31 = ceq_r(v29, R([vdupq_n_u32(0); 2]));
			v32 = and_r(v17, v31);
			v33 = bsl_r(v32, splat(4294967295u32 as u32), v19);
			v34 = orr_r(v20, v32);
			v35 = bic_r(v17, v34);
			v36 = any(&v35);
			if v36 {
				v39 = { let a = [(v14 as u64); 8]; let xs = words2(v18); let ys = words2(add_r(v25, a2)); let b = bits(&v35); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v41 = ceq_r(v39, v18);
				v42 = and_r(v35, v41);
				v43 = bsl_r(v42, v25, v33);
				v44 = orr_r(v34, v42);
				v45 = bic_r(v35, v44);
				v46 = bsl_r(v45, v39, v18);
				(v49, v50, v51) = (v44, v46, v43);
				break 'b4;
			} else {
				(v49, v50, v51) = (v34, v18, v33);
				break 'b4;
			}
		}
		v52 = bic_r(v17, v49);
		v53 = any(&v52);
		if v53 {
			(v17, v18, v19, v20) = (v52, v50, v51, v49);
			continue 'l1;
		} else {
			return v51;
		}
	}
}

/// `ch_rules`, called.
pub(super) unsafe fn i6f90d9e98be2854d(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<4>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v17: R<4>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	'b3: {
		v0 = k;
		v6 = lda_u64(a1, v0);
		v8 = eq64(v6, splat64(18446744073709551615u64 as u64));
		v9 = bic_r(v0, v8);
		v13 = ceq_r(bsl_r(v9, (lo::<2, 4>(v6)), splat(4294967295u32 as u32)), splat(4294967295u32 as u32));
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			v17 = lda_u64(a1, v14);
			v19 = eq64(v17, splat64(18446744073709551615u64 as u64));
			v20 = bic_r(v14, v19);
			v23 = i4b6eb9013c3f6507(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v14, a0, bsl_r(v20, (lo::<2, 4>(v17)), splat(4294967295u32 as u32)));
			v24 = bsl_r(v14, v23, splat(0u32 as u32));
			v27 = v24;
			break 'b3;
		} else {
			v27 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v27;
}

/// `rr_number`, called.
pub(super) unsafe fn i6f9c82587df881fd(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>) -> R<2> {
	let mut v5: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v42: u64;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v50: R<4>;
	let mut v54: R<4>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<4>;
	let mut v66: R<4>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<4>;
	let mut v85: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<4>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v114: R<2>;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v127: R<4>;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v137: R<4>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v148: R<4>;
	let mut v149: bool;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v158: R<4>;
	let mut v162: R<2>;
	'b5: {
		v5 = k;
		v17 = (l64(a0)[first(&v5) & 7] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v5, v19);
		v21 = (l64(a2)[first(&v5) & 7] as u64);
		v23 = eq64(a2, splat64(v21 as u64));
		v24 = bic_r(v5, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			v28 = i4e059ede5928e9a4(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v5, a0, a1);
			v31 = cne_r(and_r(v28, splat(65535u32 as u32)), splat(44u32 as u32));
			v32 = and_r(v5, v31);
			v33 = bic_r(v5, v32);
			v34 = any(&v33);
			if v34 {
				'b8: {
					v40 = fla((cx.fp as u64).wrapping_add(768), 24);
					v41 = fla((cx.fp as u64).wrapping_add(1536), 24);
					v42 = (l64(a0)[first(&v33) & 7] as u64);
					v44 = eq64(a0, splat64(v42 as u64));
					v45 = bic_r(v33, v44);
					v46 = any(&v45);
					if v46 {
						i09fca59333c93440(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v33, a0, a1);
						v50 = fla((cx.fp as u64).wrapping_add(5632), 24);
						cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(5632), &v33, 24);
						break 'b8;
					} else {
						ib27e6225865f0a65(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v33, v42, a1);
						v54 = fla((cx.fp as u64).wrapping_add(5632), 24);
						cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(5632), &v33, 24);
						break 'b8;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(768), (cx.fp as u64).wrapping_add(1536), &v33, 24);
				v58 = fla((cx.fp as u64).wrapping_add(776), 24);
				v59 = ld_u32(((cx.fp as u64).wrapping_add(776)) as *const u8, iota(0), 24);
				v60 = fla((cx.fp as u64).wrapping_add(780), 24);
				v61 = ld_u32(((cx.fp as u64).wrapping_add(780)) as *const u8, iota(0), 24);
				v62 = clt_r(v59, v61);
				v63 = v62;
				v64 = and_r(v33, v63);
				v65 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 24);
				v66 = cat_w(v59, R([vdupq_n_u32(0); 2]));
				v68 = lda_u8(add64(v65, v66), v64);
				v71 = and_r(v62, ceq_r(v68, splat((45i64 as i32) as u32)));
				v72 = ld_u32(((cx.fp as u64).wrapping_add(780)) as *const u8, iota(0), 24);
				v73 = clt_r(v59, v72);
				v74 = v73;
				v75 = and_r(v33, v74);
				v76 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 24);
				v78 = lda_u8(add64(v76, v66), v75);
				v80 = ceq_r(v78, splat((45i64 as i32) as u32));
				v81 = v80;
				v82 = bic_r(v75, v81);
				v83 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 24);
				v85 = lda_u8(add64(v83, v66), v82);
				v90 = and_r(v73, orr_r(v80, ceq_r(v85, splat((43i64 as i32) as u32))));
				v91 = and_r(v33, v90);
				v93 = bsl_r(v91, add_r(v59, splat(1u32 as u32)), v59);
				v94 = ld_u32(((cx.fp as u64).wrapping_add(780)) as *const u8, iota(0), 24);
				v96 = ceq_r(v93, v94);
				v97 = and_r(v33, v96);
				v98 = orr_r(v32, v97);
				v99 = bic_r(v33, v98);
				v100 = any(&v99);
				if v100 {
					v102 = v71;
					v103 = bic_r(v99, v102);
					v104 = bsl_w(v103, splat64(9223372036854775807u64 as u64), splat64(9223372036854775808u64 as u64));
					(v107, v108, v109, v110, v111) = (v99, v93, splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v98);
					'l11: loop {
						'b16: {
							v112 = any(&v107);
							if v112 {
								v120 = ld_u32(((cx.fp as u64).wrapping_add(780)) as *const u8, iota(0), 24);
								v122 = clt_r(v108, v120);
								v123 = and_r(v107, v122);
								v124 = any(&v123);
								if v124 {
									v127 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 24);
									v130 = lda_u8(add64(v127, cat_w(v108, R([vdupq_n_u32(0); 2]))), v123);
									v132 = sub_r(v130, splat(48u32 as u32));
									v133 = cgt_r(v132, splat(9u32 as u32));
									v134 = v133;
									v135 = bic_r(v123, v134);
									v136 = cat_w(v132, R([vdupq_n_u32(0); 2]));
									v137 = sub64(v104, v136);
									v141 = orr_r(v133, lt64(({ let w0 = l64(v137); let w1 = l64(splat64(10u64 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as u64)) / ((w1[j] as u64))) as u64))) }), v109));
									v142 = and_r(v123, v141);
									v143 = bsl_r(v142, splat(if false { u32::MAX } else { 0 }), v110);
									v144 = orr_r(v111, v142);
									v145 = bic_r(v123, v144);
									v148 = bsl_w(v145, add64(mul64(v109, splat64(10u64 as u64)), v136), v109);
									v149 = any(&v145);
									if v149 {
										v153 = bsl_r(v145, add_r(v108, splat(1u32 as u32)), v108);
										(v107, v108, v109, v110, v111) = (v145, v153, v148, v143, v144);
										continue 'l11;
									} else {
										(v114, v115, v116) = (v144, v148, v143);
										break 'b16;
									}
								} else {
									(v114, v115, v116) = (v111, v109, v110);
									break 'b16;
								}
							} else {
								(v114, v115, v116) = (v111, v109, v110);
								break 'b16;
							}
						}
						v117 = bic_r(v99, v114);
						v118 = any(&v117);
						if v118 {
							v156 = bic_r(v117, v102);
							v158 = sub64(splat64(0u64 as u64), v115);
							sta_u64(a2, v117, bsl_w(v156, v115, v158));
							v162 = bsl_r(v117, splat(if true { u32::MAX } else { 0 }), v116);
							v38 = v162;
							break 'b5;
						} else {
							v38 = v116;
							break 'b5;
						}
					}
				} else {
					v38 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v38 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v36 = i78230160ae16b88f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v17, a1, v21);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

/// `sk_varint`, called.
pub(super) unsafe fn i6fa733a21cacadef(cx: Cx, k: R<2>, a0: u64) -> u64 {
	let mut v2: R<2>;
	let mut v5: R<2>;
	let mut v10: u64;
	let mut v13: R<2>;
	let mut v14: u32;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: R<2>;
	let mut v18: u8;
	let mut v19: u32;
	let mut v21: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v32: u64;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: u64;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: u32;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v52: u64;
	let mut v55: u64;
	v2 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v10 = 0u64;
	(v13, v14, v15, v16, v17) = (v2, 0u32, 0u64, v10, v5);
	'l1: loop {
		'b4: {
			v18 = ib048dce55672c92e(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v13, a0);
			v19 = (v18 as u32);
			v21 = (((v19 & 127u32)) as u64);
			v24 = (v15 | v21.wrapping_shl(((v14 as u64)) as u32));
			v25 = if any(&v13) { v24 } else { v15 };
			if ((((v19 & 128u32)) == 0u32)) {
				v32 = if any(&v13) { v24 } else { v16 };
				v33 = orr_r(v17, v13);
				(v36, v37) = (v33, v32);
				break 'b4;
			} else {
				(v36, v37) = (v17, v16);
				break 'b4;
			}
		}
		'b9: {
			v38 = bic_r(v13, v36);
			v39 = any(&v38);
			if v39 {
				v42 = if any(&v38) { v14.wrapping_add(7u32) } else { v14 };
				if v39 {
					if ((v42 < 64u32)) {
						(v13, v14, v15, v16, v17) = (v38, v42, v25, v37, v36);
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
		'b14: {
			v29 = bic_r(v2, v36);
			v30 = any(&v29);
			if v30 {
				(((a0.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
				v52 = if any(&v29) { 0u64 } else { v37 };
				v55 = v52;
				break 'b14;
			} else {
				v55 = v37;
				break 'b14;
			}
		}
		return v55;
	}
}

/// `probe_val`, called.
pub(super) unsafe fn i6fa7e84a90514410(cx: Cx, k: R<2>, a0: u64, a1: u32) -> i64 {
	let mut v2: R<2>;
	let mut v15: u64;
	let mut v16: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v26: i64;
	let mut v31: i64;
	let mut v29: i64;
	let mut v33: u64;
	let mut v34: u32;
	let mut v39: i64;
	let mut v41: u64;
	let mut v43: u32;
	let mut v45: u64;
	let mut v51: i64;
	'b7: {
		v2 = k;
		v15 = a0.wrapping_add(176u64);
		v16 = (((v15 as u64)) as *const u64).read_unaligned();
		if ((v16 == 0u64)) {
			if ((a1 == 0u32)) {
				v26 = (((a0.wrapping_add(264u64) as u64)) as *const i64).read_unaligned();
				v31 = v26;
				break 'b7;
			} else {
				v29 = (((a0.wrapping_add(272u64) as u64)) as *const i64).read_unaligned();
				v31 = v29;
				break 'b7;
			}
		} else {
			v21 = a0.wrapping_add(300u64);
			v22 = (((v21 as u64)) as *const u32).read_unaligned();
			if ((v22 != 4294967295u32)) {
				v33 = (((v15 as u64)) as *const u64).read_unaligned();
				v34 = (((v21 as u64)) as *const u32).read_unaligned();
				v39 = (((v33.wrapping_add(((v34.wrapping_add(8u32.wrapping_mul(a1)) as u64))) as u64)) as *const i64).read_unaligned();
				v31 = v39;
				break 'b7;
			} else {
				v41 = (((v15 as u64)) as *const u64).read_unaligned();
				v43 = (((a0.wrapping_add(296u64) as u64)) as *const u32).read_unaligned();
				v45 = (((a0.wrapping_add(288u64) as u64)) as *const u64).read_unaligned();
				v51 = i43a07b67cb6eb116(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v2, v41, v43, ((((v45.wrapping_shr(((4u32.wrapping_mul(a1) as u64)) as u32) as u32)) & 15u32)));
				v31 = v51;
				break 'b7;
			}
		}
	}
	return v31;
}

/// `intern_hash`'s chunk of every lane.
pub(super) unsafe fn i7042b46f3299c48e(cx: Cx) {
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
	if30d6664de5c484e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_level`, called.
pub(super) unsafe fn i704c1dea04ec46d9(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: R<2>) -> R<4> {
	let mut v5: R<2>;
	let mut v13: R<2>;
	let mut v17: u32;
	let mut v30: i64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u64;
	let mut v35: u32;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v44: u32;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v66: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v68: R<4>;
	let mut v77: R<2>;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v91: R<2>;
	let mut v93: R<4>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v101: R<4>;
	let mut v102: R<4>;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v309: R<2>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v164: u32;
	let mut v167: R<2>;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: u32;
	let mut v190: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v196: R<4>;
	let mut v197: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v220: R<2>;
	let mut v222: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v237: R<2>;
	let mut v238: R<4>;
	let mut v240: R<2>;
	let mut v242: R<4>;
	let mut v243: R<4>;
	let mut v246: R<4>;
	let mut v247: bool;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: bool;
	let mut v256: R<4>;
	let mut v262: R<2>;
	let mut v266: R<2>;
	let mut v267: R<4>;
	let mut v269: R<2>;
	let mut v271: R<4>;
	let mut v272: R<4>;
	let mut v275: R<4>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<4>;
	let mut v276: bool;
	let mut v278: R<2>;
	let mut v280: R<2>;
	let mut v281: u32;
	let mut v285: R<2>;
	let mut v288: R<2>;
	let mut v290: R<2>;
	let mut v294: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<4>;
	let mut v302: R<4>;
	let mut v304: R<4>;
	let mut v305: R<4>;
	v5 = k;
	v13 = R([vdupq_n_u32(0); 2]);
	v17 = 0u32;
	v30 = 0i64;
	v31 = (((a3 as u64)) as *const u64).read_unaligned();
	v33 = (((a3.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
	v34 = a4.wrapping_add(324u64);
	v35 = (((v34 as u64)) as *const u32).read_unaligned();
	v39 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v35 as u32), a5), splat(0u32 as u32))));
	v42 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v5, v39), 1);
	v44 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v46 = add_r(splat(v44 as u32), mul_r(splat(4u32 as u32), v42));
	v49 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v5, v46), 1);
	v50 = add_r(v49, splat(24u32 as u32));
	v53 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v5, v50), 1);
	v54 = fla((cx.fp as u64).wrapping_add(8960), 288);
	v55 = fla((cx.fp as u64).wrapping_add(18176), 288);
	i322871dc8637b567(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v5, a0, a1, a2, a4, a5, a3);
	v57 = fla((cx.fp as u64).wrapping_add(48128), 288);
	cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(48128), &v5, 288);
	cpyb((cx.fp as u64).wrapping_add(8960), (cx.fp as u64).wrapping_add(18176), &v5, 288);
	(v61, v62, v63, v64, v65) = (v5, splat(0u32 as u32), v13, splat64(v30 as u64), splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v66 = any(&v61);
			if v66 {
				v72 = clt_r(v62, v53);
				v73 = and_r(v61, v72);
				v74 = any(&v73);
				if v74 {
					'b11: {
						v77 = i068f508edfe86a40(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v73, a1, v42, v62);
						v79 = add64(splat64(a1 as u64), cat_w(v77, R([vdupq_n_u32(0); 2])));
						v80 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v73, v77), 1);
						v81 = ceq_r(v80, splat(6u32 as u32));
						v84 = orr_r(v81, ceq_r(v80, splat(8u32 as u32)));
						v85 = and_r(v73, v84);
						v86 = orr_r(v63, v85);
						v87 = bic_r(v73, v86);
						v88 = any(&v87);
						if v88 {
							'b12: {
								v91 = add_r(v77, splat(24u32 as u32));
								v93 = add64(splat64(a1 as u64), cat_w(v91, R([vdupq_n_u32(0); 2])));
								v94 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v87, v91), 1);
								v95 = ceq_r(v94, splat(4294967295u32 as u32));
								v96 = v95;
								v97 = bic_r(v87, v96);
								v98 = any(&v97);
								if v98 {
									v104 = add_r(v77, splat(12u32 as u32));
									v107 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v97, v104), 1);
									v110 = bsl_r(v97, cne_r(and_r(v107, splat(255u32 as u32)), splat(255u32 as u32)), v95);
									v113 = v110;
									break 'b12;
								} else {
									v113 = v95;
									break 'b12;
								}
							}
							'b17: {
								v114 = v113;
								v115 = bic_r(v87, v114);
								v116 = any(&v115);
								if v116 {
									v118 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v115, v77), 1);
									v120 = bsl_r(v115, ceq_r(v118, splat(7u32 as u32)), v113);
									v123 = v120;
									break 'b17;
								} else {
									v123 = v113;
									break 'b17;
								}
							}
							v124 = v123;
							v125 = and_r(v87, v124);
							v126 = bic_r(v87, v125);
							v127 = any(&v126);
							if v127 {
								'b22: {
									v129 = add_r(v77, splat(4u32 as u32));
									v132 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v126, v129), 1);
									v133 = i71431aa99c991e87(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v126, a2, v132);
									v134 = ceq_r(v133, splat(4294967295u32 as u32));
									v135 = v134;
									v136 = bic_r(v126, v135);
									v137 = any(&v136);
									if v137 {
										v143 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v133), splat(4u32 as u32))));
										v146 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v136, v143), 1);
										v148 = bsl_r(v136, ceq_r(v146, splat(4294967295u32 as u32)), v134);
										v151 = v148;
										break 'b22;
									} else {
										v151 = v134;
										break 'b22;
									}
								}
								'b25: {
									v152 = v151;
									v153 = bic_r(v126, v152);
									v154 = any(&v153);
									if v154 {
										v159 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v133), splat(4u32 as u32))));
										v162 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v153, v159), 1);
										v164 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v167 = add_r(add_r(splat(v164 as u32), mul_r(splat(128u32 as u32), v162)), splat(8u32 as u32));
										v170 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v153, v167), 1);
										v173 = bsl_r(v153, ceq_r(cne_r(v170, splat(0u32 as u32)), R([vdupq_n_u32(0); 2])), v151);
										v176 = v173;
										break 'b25;
									} else {
										v176 = v151;
										break 'b25;
									}
								}
								v177 = v176;
								v178 = and_r(v126, v177);
								v179 = orr_r(v125, v178);
								v180 = bic_r(v126, v86);
								v181 = bic_r(v180, v179);
								v182 = any(&v181);
								if v182 {
									'b30: {
										v184 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v181, v91), 1);
										v185 = add_r(splat(4u32 as u32), v184);
										v186 = (((v34 as u64)) as *const u32).read_unaligned();
										v190 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v186 as u32), a5), v185)));
										v193 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v181, v190), 1);
										v194 = add_r(v77, splat(12u32 as u32));
										v196 = add64(splat64(a1 as u64), cat_w(v194, R([vdupq_n_u32(0); 2])));
										v197 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v181, v194), 1);
										v201 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v197.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
										v202 = and_r(v181, v201);
										v203 = bic_r(v181, v201);
										v204 = any(&v202);
										if v204 {
											v207 = ie094b41c1a91b6e4(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v202, a2, a3, v133);
											v210 = v207;
											break 'b30;
										} else {
											v210 = splat(v17 as u32);
											break 'b30;
										}
									}
									'b33: {
										v211 = bsl_r(v203, splat(4294967295u32 as u32), v210);
										v212 = ceq_r(v211, splat(4294967295u32 as u32));
										v215 = and_r(v212, cne_r(and_r(v193, splat(2147483648u32 as u32)), splat(0u32 as u32)));
										v216 = v215;
										v217 = and_r(v181, v216);
										v218 = any(&v217);
										if v218 {
											v220 = i04086903577342e4(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v217, a2, a3, v133);
											v222 = bsl_r(v217, cne_r(v220, splat(4294967295u32 as u32)), v215);
											v225 = v222;
											break 'b33;
										} else {
											v225 = v215;
											break 'b33;
										}
									}
									'b36: {
										v226 = v225;
										v227 = and_r(v181, v226);
										v228 = bic_r(v181, v226);
										v229 = any(&v227);
										if v229 {
											v231 = i04086903577342e4(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v227, a2, a3, v133);
											v232 = i04086903577342e4(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v227, a2, a3, v133);
											v233 = add_r(splat(v33 as u32), v232);
											v237 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v227, v233), 4);
											v238 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v227, a0, v237);
											v240 = lda_u32(add64(v238, splat64(344u64 as u64)), v227);
											v242 = iddb6529e2d4c277a(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v227, a0, a3, v231, v193, sub_r(v240, splat(1u32 as u32)));
											v243 = bsl_w(v227, v242, v64);
											v246 = v243;
											break 'b36;
										} else {
											v246 = v64;
											break 'b36;
										}
									}
									'b41: {
										v247 = any(&v228);
										if v247 {
											'b42: {
												v250 = cne_r(v211, splat(4294967295u32 as u32));
												v251 = and_r(v228, v250);
												v252 = bic_r(v228, v250);
												v253 = any(&v251);
												if v253 {
													v262 = add_r(splat(v33 as u32), v211);
													v266 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v251, v262), 4);
													v267 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v251, a0, v266);
													v269 = lda_u32(add64(v267, splat64(344u64 as u64)), v251);
													v271 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v251, v267, v193, sub_r(v269, splat(1u32 as u32)));
													v272 = bsl_w(v251, v271, v246);
													v275 = v272;
													break 'b42;
												} else {
													v275 = v246;
													break 'b42;
												}
											}
											v276 = any(&v252);
											if v276 {
												v278 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v252, v194), 1);
												v280 = and_r(R(core::array::from_fn(|r| vshlq_u32(v278.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
												v281 = (((v34 as u64)) as *const u32).read_unaligned();
												v285 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v281 as u32), a5), splat(2u32 as u32))));
												v288 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v252, v285), 1);
												v290 = i85e66bd2296e7fa7(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v252, v54, v133, v280, v288);
												v294 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v133), splat(1u32 as u32))));
												v297 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v252, v294), 1);
												v298 = sub_r(v297, splat(1u32 as u32));
												v299 = ibed0439fe1ddd212(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v252, a0, v290, v193);
												v300 = fla((cx.fp as u64).wrapping_add(36608), 80);
												ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v252, a0, v299);
												v302 = fla((cx.fp as u64).wrapping_add(48640), 80);
												cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v252, 80);
												v304 = i21d92105dde6c84e(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v252, v300, v193, v298);
												v305 = bsl_w(v252, v304, v275);
												v256 = v305;
												break 'b41;
											} else {
												v256 = v275;
												break 'b41;
											}
										} else {
											v256 = v246;
											break 'b41;
										}
									}
									v258 = lt64s(v65, v256);
									v259 = and_r(v181, v258);
									v260 = bsl_w(v259, v256, v65);
									(v101, v102) = (v256, v260);
									break 'b11;
								} else {
									(v101, v102) = (v64, v65);
									break 'b11;
								}
							} else {
								(v101, v102) = (v64, v65);
								break 'b11;
							}
						} else {
							(v101, v102) = (v64, v65);
							break 'b11;
						}
					}
					if v88 {
						v309 = bsl_r(v87, add_r(v62, splat(1u32 as u32)), v62);
						(v61, v62, v63, v64, v65) = (v87, v309, v86, v101, v102);
						continue 'l1;
					} else {
						v68 = v102;
						break 'b6;
					}
				} else {
					v68 = v65;
					break 'b6;
				}
			} else {
				v68 = v65;
				break 'b6;
			}
		}
		return add64(v68, splat64((1i64 as i64) as u64));
	}
}

/// `wv_key_lowest`, called.
pub(super) unsafe fn i70a7f4d3d3a38aac(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v20: i64;
	let mut v25: u64;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v48: R<2>;
	let mut v49: R<4>;
	let mut v50: bool;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v72: R<4>;
	let mut v73: R<4>;
	let mut v74: R<2>;
	let mut v75: R<4>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<4>;
	let mut v107: R<2>;
	let mut v108: R<4>;
	let mut v152: R<4>;
	let mut v153: R<4>;
	let mut v154: u64;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v112: R<4>;
	let mut v113: R<4>;
	let mut v116: R<4>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v162: R<4>;
	let mut v166: R<4>;
	let mut v117: bool;
	let mut v149: R<2>;
	let mut v170: R<4>;
	let mut v172: R<4>;
	let mut v173: R<4>;
	let mut v178: R<4>;
	let mut v180: R<4>;
	let mut v182: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v119: R<4>;
	let mut v123: R<2>;
	let mut v124: R<4>;
	let mut v128: R<2>;
	let mut v133: R<4>;
	let mut v136: R<4>;
	let mut v187: bool;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<4>;
	let mut v143: R<2>;
	let mut v144: R<4>;
	let mut v146: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v189: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: bool;
	let mut v190: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v208: R<2>;
	let mut v215: bool;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v222: R<4>;
	let mut v223: R<4>;
	let mut v227: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v217: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v238: R<2>;
	let mut v239: R<4>;
	let mut v242: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: bool;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v250: R<4>;
	let mut v251: R<4>;
	let mut v252: R<4>;
	let mut v253: R<4>;
	let mut v254: R<4>;
	let mut v258: R<2>;
	let mut v261: R<4>;
	let mut v263: R<2>;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v269: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v278: R<2>;
	let mut v283: R<4>;
	let mut v284: R<4>;
	let mut v285: R<4>;
	let mut v289: R<2>;
	let mut v290: R<4>;
	let mut v294: R<2>;
	let mut v300: R<2>;
	let mut v303: R<2>;
	let mut v279: R<2>;
	let mut v280: bool;
	let mut v304: bool;
	let mut v322: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: bool;
	let mut v312: R<4>;
	let mut v313: R<4>;
	let mut v314: R<4>;
	let mut v315: R<4>;
	let mut v316: R<4>;
	let mut v318: R<2>;
	'b5: {
		v4 = k;
		v20 = 0i64;
		v25 = (l64(a0)[first(&v4) & 7] as u64);
		v27 = eq64(a0, splat64(v25 as u64));
		v28 = bic_r(v4, v27);
		v29 = any(&v28);
		if v29 {
			v32 = ceq_r(a5, splat(4294967295u32 as u32));
			v33 = and_r(v4, v32);
			v34 = bic_r(v4, v33);
			v35 = any(&v34);
			if v35 {
				(v43, v44, v45, v46, v47, v48, v49) = (v34, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
				'l6: loop {
					'b11: {
						v50 = any(&v43);
						if v50 {
							v58 = add64(a0, splat64(176u64 as u64));
							v59 = lda_u64(v58, v43);
							v63 = lda_u32(add64(v59, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v43);
							v64 = clt_r(v44, v63);
							v67 = and_r(v64, clt_r(v45, splat(2u32 as u32)));
							v68 = and_r(v43, v67);
							v69 = any(&v68);
							if v69 {
								'b18: {
									v72 = add64(a0, splat64(184u64 as u64));
									v73 = lda_u64(v72, v68);
									v74 = id34828185720a773(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v68, v73, a2, v44);
									v75 = lda_u64(v58, v68);
									v79 = add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v44))));
									v82 = lda_u32(add64(v75, cat_w(v79, R([vdupq_n_u32(0); 2]))), v68);
									v83 = ceq_r(v74, splat(4294967295u32 as u32));
									v84 = cne_r(v82, splat(1u32 as u32));
									v86 = and_r(v84, cne_r(v82, splat(4u32 as u32)));
									v90 = orr_r(v83, and_r(v86, cne_r(v82, splat(5u32 as u32))));
									v91 = and_r(v68, v90);
									v92 = bic_r(v68, v91);
									v93 = bic_r(v92, v33);
									v94 = any(&v93);
									if v94 {
										'b21: {
											v98 = ceq_r(v82, splat(1u32 as u32));
											v99 = and_r(v93, v98);
											v100 = bic_r(v93, v98);
											v101 = any(&v99);
											if v101 {
												v112 = lda_u64(v72, v99);
												v113 = i0fcfa59e2136ae4d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v99, a0, v112, a2, a3, a4, v44);
												v116 = v113;
												break 'b21;
											} else {
												v116 = splat64(v20 as u64);
												break 'b21;
											}
										}
										'b28: {
											v117 = any(&v100);
											if v117 {
												v119 = lda_u64(v58, v100);
												v123 = lda_u32(add64(v119, cat_w(add_r(v79, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v100);
												v124 = cat_w(v123, R([vdupq_n_u32(0); 2]));
												v128 = lda_u32(add64(v119, cat_w(add_r(v79, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v100);
												v133 = bsl_w(v100, orr_r(v124, shl64(cat_w(v128, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), v116);
												v136 = v133;
												break 'b28;
											} else {
												v136 = v116;
												break 'b28;
											}
										}
										v138 = ceq_r(v45, splat(0u32 as u32));
										v139 = and_r(v93, v138);
										v140 = bic_r(v93, v138);
										v141 = bsl_r(v139, v74, v46);
										v142 = bsl_w(v139, v136, v47);
										v143 = bsl_r(v140, v74, v48);
										v144 = bsl_w(v140, v136, v49);
										v146 = bsl_r(v93, add_r(v45, splat(1u32 as u32)), v45);
										(v104, v105, v106, v107, v108) = (v146, v141, v142, v143, v144);
										break 'b18;
									} else {
										(v104, v105, v106, v107, v108) = (v45, v46, v47, v48, v49);
										break 'b18;
									}
								}
								v109 = bic_r(v68, v33);
								v110 = any(&v109);
								if v110 {
									v149 = bsl_r(v109, add_r(v44, splat(1u32 as u32)), v44);
									(v43, v44, v45, v46, v47, v48, v49) = (v109, v149, v104, v105, v106, v107, v108);
									continue 'l6;
								} else {
									(v52, v53, v54, v55, v56) = (v104, v105, v107, v106, v108);
									break 'b11;
								}
							} else {
								(v52, v53, v54, v55, v56) = (v45, v46, v48, v47, v49);
								break 'b11;
							}
						} else {
							(v52, v53, v54, v55, v56) = (v45, v46, v48, v47, v49);
							break 'b11;
						}
					}
					if v35 {
						'b24: {
							v152 = fla((cx.fp as u64).wrapping_add(11776), 368);
							v153 = fla((cx.fp as u64).wrapping_add(23552), 368);
							v154 = (l64(a0)[first(&v34) & 7] as u64);
							v156 = eq64(a0, splat64(v154 as u64));
							v157 = bic_r(v34, v156);
							v158 = any(&v157);
							if v158 {
								i57dd984754dfcd06(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v34, a0, a5);
								v162 = fla((cx.fp as u64).wrapping_add(55296), 368);
								cpyb((cx.fp as u64).wrapping_add(23552), (cx.fp as u64).wrapping_add(55296), &v34, 368);
								break 'b24;
							} else {
								ic978fda851c43683(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v34, v154, a5);
								v166 = fla((cx.fp as u64).wrapping_add(55296), 368);
								cpyb((cx.fp as u64).wrapping_add(23552), (cx.fp as u64).wrapping_add(55296), &v34, 368);
								break 'b24;
							}
						}
						cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(23552), &v34, 368);
						v170 = fla((cx.fp as u64).wrapping_add(12080), 368);
						{ let i = words2(iota(0)); stj_u32(v34, v52, |j| (((cx.fp as u64).wrapping_add(12080)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
						v172 = fla((cx.fp as u64).wrapping_add(12056), 368);
						v173 = cat_w(v53, R([vdupq_n_u32(0); 2]));
						{ let i = words2(iota(0)); stj_u64(v34, orr_r(v173, shl64(cat_w(v54, R([vdupq_n_u32(0); 2])), (4u64 as u32) % 64)), |j| (((cx.fp as u64).wrapping_add(12056)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
						v178 = fla((cx.fp as u64).wrapping_add(12040), 368);
						{ let i = words2(iota(0)); stj_u64(v34, v55, |j| (((cx.fp as u64).wrapping_add(12040)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
						v180 = fla((cx.fp as u64).wrapping_add(12048), 368);
						{ let i = words2(iota(0)); stj_u64(v34, v56, |j| (((cx.fp as u64).wrapping_add(12048)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
						v182 = i41b3b71b08bdd25e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v34, v152);
						(v184, v185, v186) = (v34, v182, splat(4294967295u32 as u32));
						'l27: loop {
							'b33: {
								v187 = any(&v184);
								if v187 {
									v193 = cne_r(v185, splat(4294967295u32 as u32));
									v194 = and_r(v184, v193);
									v195 = any(&v194);
									if v195 {
										'b37: {
											v199 = cge_r(v185, v186);
											v200 = and_r(v194, v199);
											v201 = bic_r(v194, v200);
											v202 = bic_r(v201, v33);
											v203 = any(&v202);
											if v203 {
												(v212, v213, v214) = (v202, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
												'l36: loop {
													'b44: {
														v215 = any(&v212);
														if v215 {
															v222 = add64(a0, splat64(176u64 as u64));
															v223 = lda_u64(v222, v212);
															v227 = lda_u32(add64(v223, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v212);
															v230 = and_r(clt_r(v213, v227), v214);
															v231 = and_r(v212, v230);
															v232 = any(&v231);
															if v232 {
																'b47: {
																	v238 = add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v213))));
																	v239 = lda_u64(v222, v231);
																	v242 = lda_u32(add64(v239, cat_w(v238, R([vdupq_n_u32(0); 2]))), v231);
																	v244 = ceq_r(v242, splat(3u32 as u32));
																	v245 = and_r(v231, v244);
																	v246 = bic_r(v231, v244);
																	v247 = any(&v245);
																	if v247 {
																		v250 = add64(a0, splat64(184u64 as u64));
																		v251 = lda_u64(v250, v245);
																		v252 = i0fcfa59e2136ae4d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v245, a0, v251, a2, a5, v185, v213);
																		v253 = lda_u64(v250, v245);
																		v254 = lda_u64(v222, v245);
																		v258 = lda_u32(add64(v254, cat_w(add_r(v238, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v245);
																		v261 = i0fcfa59e2136ae4d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v245, a0, v253, a2, a5, v185, and_r(R(core::array::from_fn(|r| vshlq_u32(v258.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
																		v263 = bsl_r(v245, eq64(v252, v261), v214);
																		v266 = v263;
																		break 'b47;
																	} else {
																		v266 = v214;
																		break 'b47;
																	}
																}
																'b52: {
																	v267 = any(&v246);
																	if v267 {
																		'b53: {
																			v269 = ceq_r(v242, splat(4u32 as u32));
																			v272 = orr_r(v269, ceq_r(v242, splat(5u32 as u32)));
																			v273 = and_r(v246, v272);
																			v274 = bic_r(v246, v272);
																			v275 = any(&v273);
																			if v275 {
																				v283 = lda_u64(add64(a0, splat64(184u64 as u64)), v273);
																				v284 = i0fcfa59e2136ae4d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v273, a0, v283, a2, a5, v185, v213);
																				v285 = lda_u64(v222, v273);
																				v289 = lda_u32(add64(v285, cat_w(add_r(v238, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v273);
																				v290 = cat_w(v289, R([vdupq_n_u32(0); 2]));
																				v294 = lda_u32(add64(v285, cat_w(add_r(v238, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v273);
																				v300 = bsl_r(v273, eq64(v284, orr_r(v290, shl64(cat_w(v294, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64))), v266);
																				v303 = v300;
																				break 'b53;
																			} else {
																				v303 = v266;
																				break 'b53;
																			}
																		}
																		v304 = any(&v274);
																		if v304 {
																			v307 = ceq_r(v242, splat(1u32 as u32));
																			v308 = and_r(v274, v307);
																			v309 = any(&v308);
																			if v309 {
																				v312 = add64(a0, splat64(184u64 as u64));
																				v313 = lda_u64(v312, v308);
																				v314 = i0fcfa59e2136ae4d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v308, a0, v313, a2, a5, v185, v213);
																				v315 = lda_u64(v312, v308);
																				v316 = i0fcfa59e2136ae4d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v308, a0, v315, a2, a3, a4, v213);
																				v318 = bsl_r(v308, eq64(v314, v316), v303);
																				v278 = v318;
																				break 'b52;
																			} else {
																				v278 = v303;
																				break 'b52;
																			}
																		} else {
																			v278 = v303;
																			break 'b52;
																		}
																	} else {
																		v278 = v266;
																		break 'b52;
																	}
																}
																v279 = bic_r(v231, v33);
																v280 = any(&v279);
																if v280 {
																	v322 = bsl_r(v279, add_r(v213, splat(1u32 as u32)), v213);
																	(v212, v213, v214) = (v279, v322, v278);
																	continue 'l36;
																} else {
																	v217 = v278;
																	break 'b44;
																}
															} else {
																v217 = v214;
																break 'b44;
															}
														} else {
															v217 = v214;
															break 'b44;
														}
													}
													v218 = v217;
													v219 = and_r(v202, v218);
													v220 = bsl_r(v219, v185, v186);
													v208 = v220;
													break 'b37;
												}
											} else {
												v208 = v186;
												break 'b37;
											}
										}
										v209 = bic_r(v194, v33);
										v210 = any(&v209);
										if v210 {
											v325 = i41b3b71b08bdd25e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v209, v152);
											v326 = bsl_r(v209, v325, v185);
											(v184, v185, v186) = (v209, v326, v208);
											continue 'l27;
										} else {
											v189 = v208;
											break 'b33;
										}
									} else {
										v189 = v186;
										break 'b33;
									}
								} else {
									v189 = v186;
									break 'b33;
								}
							}
							v190 = bsl_r(v34, v189, splat(4294967295u32 as u32));
							v39 = v190;
							break 'b5;
						}
					} else {
						v39 = splat(4294967295u32 as u32);
						break 'b5;
					}
				}
			} else {
				v39 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v37 = ice5dc8f635643967(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v25, a1, a2, a3, a4, a5);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `probe_of2`, called.
pub(super) unsafe fn i713e6d1384514405(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: i64, a4: u32, a5: R<4>) {
	let mut v1: R<2>;
	let mut v9: R<4>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v18: u64;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	v1 = k;
	v9 = fla((cx.fp as u64).wrapping_add(6912), 368);
	v10 = (cx.fp as u64).wrapping_add(18688);
	i1490985849d93c70(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v1, a0, a1);
	v12 = (cx.fp as u64).wrapping_add(60416);
	core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 368);
	cpy(at((cx.fp as u64).wrapping_add(6912), iota(0), 368), [(v10 as u64); 8], &v1, 368);
	v15 = fla((cx.fp as u64).wrapping_add(7216), 368);
	{ let i = words2(iota(0)); stj_u32(v1, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(7216)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(7192), 368);
	v18 = (a2 as u64);
	{ let i = words2(iota(0)); stj_u64(v1, splat64(((v18 | (((a4 as u64)).wrapping_shl(4u64 as u32)))) as u64), |j| (((cx.fp as u64).wrapping_add(7192)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v23 = fla((cx.fp as u64).wrapping_add(7176), 368);
	{ let i = words2(iota(0)); stj_u64(v1, splat64(a3 as u64), |j| (((cx.fp as u64).wrapping_add(7176)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v25 = fla((cx.fp as u64).wrapping_add(7184), 368);
	{ let i = words2(iota(0)); stj_u64(v1, a5, |j| (((cx.fp as u64).wrapping_add(7184)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v27 = fla((cx.fp as u64).wrapping_add(30720), 368);
	cpyb((cx.fp as u64).wrapping_add(30720), (cx.fp as u64).wrapping_add(6912), &v1, 368);
	return ;
}

/// `house_header`'s chunk of every lane.
pub(super) unsafe fn i71416e32b2e6e5ba(cx: Cx) {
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
	i68fdc189576edccf(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `rl_find`, called.
pub(super) unsafe fn i71431aa99c991e87(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v18: R<2>;
	let mut v24: bool;
	let mut v32: u32;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v56: R<2>;
	'b4: {
		v1 = k;
		v11 = ceq_r(a1, splat(0u32 as u32));
		v12 = and_r(v1, v11);
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			(v20, v21, v22, v23) = (v13, splat(0u32 as u32), splat(4294967295u32 as u32), v12);
			'l3: loop {
				'b9: {
					v24 = any(&v20);
					if v24 {
						v32 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v34 = clt_r(v21, splat(v32 as u32));
						v35 = and_r(v20, v34);
						v36 = any(&v35);
						if v36 {
							v42 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v21), splat(0u32 as u32))));
							v45 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v35, v42), 1);
							v47 = ceq_r(v45, a1);
							v48 = and_r(v35, v47);
							v49 = bsl_r(v48, v21, v22);
							v50 = orr_r(v23, v48);
							v51 = bic_r(v35, v50);
							v52 = any(&v51);
							if v52 {
								v56 = bsl_r(v51, add_r(v21, splat(1u32 as u32)), v21);
								(v20, v21, v22, v23) = (v51, v56, v49, v50);
								continue 'l3;
							} else {
								(v26, v27) = (v50, v49);
								break 'b9;
							}
						} else {
							(v26, v27) = (v23, v22);
							break 'b9;
						}
					} else {
						(v26, v27) = (v23, v22);
						break 'b9;
					}
				}
				v28 = bic_r(v13, v26);
				v29 = bsl_r(v28, splat(4294967295u32 as u32), v27);
				v18 = v29;
				break 'b4;
			}
		} else {
			v18 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v18;
}

/// `plan_order_patterns_inner`, called.
pub(super) unsafe fn i717f7cb65df9edbb(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v18: R<2>;
	let mut v63: u32;
	let mut v64: u32;
	let mut v65: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: u32;
	let mut v75: u32;
	let mut v79: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v90: R<2>;
	let mut v95: u32;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v119: R<2>;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v157: R<2>;
	let mut v161: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: u32;
	let mut v145: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v148: u32;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v170: R<2>;
	let mut v176: bool;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v178: R<2>;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v201: u32;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v226: u32;
	let mut v228: u32;
	let mut v229: u32;
	let mut v231: u32;
	let mut v233: u32;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v239: bool;
	let mut v222: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v241: R<2>;
	let mut v249: R<2>;
	let mut v252: R<2>;
	let mut v255: R<2>;
	let mut v258: R<2>;
	let mut v261: R<2>;
	let mut v264: R<2>;
	let mut v267: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v284: R<2>;
	let mut v291: bool;
	let mut v285: R<2>;
	let mut v286: bool;
	let mut v295: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v293: R<2>;
	let mut v382: R<2>;
	let mut v304: R<2>;
	let mut v307: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: bool;
	let mut v316: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v323: R<2>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v369: bool;
	let mut v327: u32;
	let mut v328: R<2>;
	let mut v329: R<4>;
	let mut v344: R<4>;
	let mut v345: R<2>;
	let mut v324: R<2>;
	let mut v325: bool;
	let mut v373: R<2>;
	let mut v378: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: u64;
	let mut v340: R<4>;
	let mut v342: R<2>;
	let mut v346: u32;
	let mut v347: u64;
	let mut v348: u32;
	let mut v349: R<2>;
	let mut v351: R<2>;
	let mut v364: R<2>;
	let mut v355: u32;
	v18 = k;
	v63 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3 as u64)) as *const u32).read_unaligned();
	v65 = (cx.fp as u64).wrapping_add(7936);
	v66 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v18, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v68 = (cx.fp as u64).wrapping_add(42496);
	core::ptr::copy((v68 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	core::ptr::copy((v66 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	v71 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v18, a5, a3, a27);
	if ((v71 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v75 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v18, a5, a3, v71);
			v79 = a1.wrapping_add((((v71.wrapping_mul(v63) as u64)).wrapping_mul(4u64)));
			v85 = ((v71.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v90 = add_r(splat(a27.wrapping_sub(v75).wrapping_mul(8u32) as u32), a28);
			v95 = (((v86.wrapping_add((((0u32.wrapping_add(v64) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v90, splat(v95 as u32));
			v97 = v96;
			v98 = bic_r(v18, v97);
			v99 = any(&v98);
			if v99 {
				'b8: {
					v102 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v103 = (v102 != 0u32);
					if v103 {
						v118 = splat(if v103 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v116 = bsl_r(v98, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
						v118 = v116;
						break 'b8;
					}
				}
				v119 = bsl_r(v98, v118, v96);
				v106 = v119;
				break 'b7;
			} else {
				v106 = v96;
				break 'b7;
			}
		}
		v107 = v106;
		v108 = and_r(v18, v107);
		v109 = bic_r(v18, v108);
		v110 = any(&v109);
		if v110 {
			v122 = (((v79.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v123 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v109, v65, v122);
			v125 = (((v79.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v126 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v109, v65, v125);
			v128 = (((v79.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v129 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v109, v65, v128);
			v131 = (((v123.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
			v133 = (((v123.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
			(v136, v137) = (v109, splat(0u32 as u32));
			'l11: loop {
				'b16: {
					v138 = any(&v136);
					if v138 {
						v151 = clt_r(v137, splat(v133 as u32));
						v152 = and_r(v136, v151);
						v153 = any(&v152);
						if v153 {
							v157 = add_r(splat(v131 as u32), mul_r(splat(8u32 as u32), v137));
							{ let i = words2(v157); stj_u32(v152, splat(0u32 as u32), |j| ((0u64.wrapping_add((v123 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v161 = add_r(v157, splat(4u32 as u32));
							{ let i = words2(v161); stj_u32(v152, splat(0u32 as u32), |j| ((0u64.wrapping_add((v123 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v165 = bic_r(v152, v108);
							v166 = any(&v165);
							if v166 {
								v170 = bsl_r(v165, add_r(v137, splat(1u32 as u32)), v137);
								(v136, v137) = (v165, v170);
								continue 'l11;
							} else {
								break 'b16;
							}
						} else {
							break 'b16;
						}
					} else {
						break 'b16;
					}
				}
				v140 = v123.wrapping_add(476u64);
				v142 = (((v123.wrapping_add(448u64) as u64)) as *const u32).read_unaligned();
				v143 = i371b45834030664b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v109, v123, v142);
				(((v140 as u64)) as *mut u32).write_unaligned(v143);
				v145 = v123.wrapping_add(496u64);
				v146 = (((v145 as u64)) as *const u32).read_unaligned();
				v147 = v123.wrapping_add(452u64);
				v148 = (((v147 as u64)) as *const u32).read_unaligned();
				(v173, v174, v175) = (v109, splat(0u32 as u32), splat(v146 as u32));
				'l19: loop {
					'b24: {
						v176 = any(&v173);
						if v176 {
							v181 = clt_r(v174, splat(v148 as u32));
							v182 = and_r(v173, v181);
							v183 = any(&v182);
							if v183 {
								'b29: {
									v188 = add_r(add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), v174)), splat(16u32 as u32));
									v191 = ld_u32((0u64.wrapping_add((v126 as u64))) as *const u8, ix_on(v182, v188), 1);
									v193 = ceq_r(v191, splat(0u32 as u32));
									v194 = and_r(v182, v193);
									v195 = bic_r(v182, v194);
									v196 = bic_r(v195, v108);
									v197 = any(&v196);
									if v197 {
										v201 = (((v123.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
										v203 = add_r(splat(v201 as u32), mul_r(splat(4u32 as u32), v174));
										v206 = ld_u32((0u64.wrapping_add((v123 as u64))) as *const u8, ix_on(v196, v203), 1);
										v207 = add_r(v206, splat(28u32 as u32));
										v210 = ld_u32((0u64.wrapping_add((v123 as u64))) as *const u8, ix_on(v196, v207), 1);
										v212 = cgt_r(v210, v175);
										v213 = and_r(v196, v212);
										v214 = bsl_r(v213, v210, v175);
										v217 = v214;
										break 'b29;
									} else {
										v217 = v175;
										break 'b29;
									}
								}
								v218 = bic_r(v182, v108);
								v219 = any(&v218);
								if v219 {
									v222 = bsl_r(v218, add_r(v174, splat(1u32 as u32)), v174);
									(v173, v174, v175) = (v218, v222, v217);
									continue 'l19;
								} else {
									v178 = v217;
									break 'b24;
								}
							} else {
								v178 = v175;
								break 'b24;
							}
						} else {
							v178 = v175;
							break 'b24;
						}
					}
					if v110 {
						(((v145 as u64)) as *mut u32).write_unaligned((words2(v178)[last(&v109)] as u32));
						v226 = (((v147 as u64)) as *const u32).read_unaligned();
						v228 = 336u32.wrapping_add(1704u32.wrapping_mul(v226));
						v229 = (((v147 as u64)) as *const u32).read_unaligned();
						v231 = v228.wrapping_add(4u32.wrapping_mul(v229));
						v233 = (((v129.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						(v236, v237, v238) = (v109, splat(0u32 as u32), splat(0u32 as u32));
						'l30: loop {
							'b37: {
								v239 = any(&v236);
								if v239 {
									v244 = clt_r(v237, splat(v233 as u32));
									v245 = and_r(v236, v244);
									v246 = any(&v245);
									if v246 {
										'b43: {
											v249 = mul_r(splat(8u32 as u32), v237);
											v252 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v249, splat(0u32 as u32))));
											v255 = ld_u32((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v245, v252), 1);
											v258 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v249, splat(3u32 as u32))));
											v261 = ld_u32((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v245, v258), 1);
											v264 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v249, splat(2u32 as u32))));
											v267 = ld_u32((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v245, v264), 1);
											v269 = cne_r(v261, splat(4294967295u32 as u32));
											v270 = bic_r(v245, v269);
											v271 = bsl_r(v270, v267, v261);
											v272 = ceq_r(v255, splat(0u32 as u32));
											v275 = orr_r(v272, ceq_r(v271, splat(4294967295u32 as u32)));
											v276 = and_r(v245, v275);
											v277 = bic_r(v245, v276);
											v278 = bic_r(v277, v108);
											v279 = any(&v278);
											if v279 {
												(v288, v289, v290) = (v278, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
												'l42: loop {
													'b50: {
														v291 = any(&v288);
														if v291 {
															v295 = clt_r(v289, splat(v133 as u32));
															v298 = and_r(v295, ceq_r(v290, R([vdupq_n_u32(0); 2])));
															v299 = and_r(v288, v298);
															v300 = any(&v299);
															if v300 {
																'b57: {
																	v304 = add_r(splat(v131 as u32), mul_r(splat(8u32 as u32), v289));
																	v307 = ld_u32((0u64.wrapping_add((v123 as u64))) as *const u8, ix_on(v299, v304), 1);
																	v309 = cne_r(v307, v255);
																	v310 = and_r(v299, v309);
																	v311 = bic_r(v299, v310);
																	v312 = bic_r(v311, v108);
																	v313 = any(&v312);
																	if v313 {
																		'b61: {
																			v316 = add_r(v304, splat(4u32 as u32));
																			v319 = ld_u32((0u64.wrapping_add((v123 as u64))) as *const u8, ix_on(v312, v316), 1);
																			v320 = R(core::array::from_fn(|r| vshlq_u32(v319.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32)))));
																			if v313 {
																				(v327, v328, v329) = (0u32, splat(0u32 as u32), splat64(0u64 as u64));
																				'l60: loop {
																					v333 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v320.0[r], vdupq_n_s32(-(((v327 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
																					v334 = and_r(v312, v333);
																					v335 = (v327 as u64);
																					v340 = bsl_w(v334, orr_r(v329, shlv64(splat64(v335 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v328), R([vdupq_n_u32(0); 2]))), splat(63)))), v329);
																					v342 = bsl_r(v334, add_r(v328, splat(1u32 as u32)), v328);
																					if v313 {
																						v355 = v327.wrapping_add(1u32);
																						if v313 {
																							if ((v355 < 16u32)) {
																								(v327, v328, v329) = (v355, v342, v340);
																								continue 'l60;
																							} else {
																								(v344, v345) = (v340, v342);
																								break 'b61;
																							}
																						} else {
																							(v344, v345) = (v340, v342);
																							break 'b61;
																						}
																					} else {
																						(v344, v345) = (v340, v342);
																						break 'b61;
																					}
																				}
																			} else {
																				(v344, v345) = (splat64(0u64 as u64), splat(0u32 as u32));
																				break 'b61;
																			}
																		}
																		v346 = (words2(v271)[first(&v312) & 7] as u32);
																		v347 = (l64(v344)[first(&v312) & 7] as u64);
																		v348 = (words2(v345)[first(&v312) & 7] as u32);
																		v349 = ied20b6cf3d884edf(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v312, v65, v346, v347, v348);
																		v351 = bsl_r(v312, ceq_r(v349, R([vdupq_n_u32(0); 2])), v290);
																		v323 = v351;
																		break 'b57;
																	} else {
																		v323 = v290;
																		break 'b57;
																	}
																}
																v324 = bic_r(v299, v108);
																v325 = any(&v324);
																if v325 {
																	v364 = bsl_r(v324, add_r(v289, splat(1u32 as u32)), v289);
																	(v288, v289, v290) = (v324, v364, v323);
																	continue 'l42;
																} else {
																	v293 = v323;
																	break 'b50;
																}
															} else {
																v293 = v290;
																break 'b50;
															}
														} else {
															v293 = v290;
															break 'b50;
														}
													}
													if v279 {
														v367 = v293;
														v368 = and_r(v278, v367);
														v369 = any(&v368);
														if v369 {
															v373 = add_r(splat(v231 as u32), mul_r(splat(4u32 as u32), v238));
															{ let i = words2(v373); stj_u32(v368, v255, |j| ((0u64.wrapping_add((v126 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v378 = bsl_r(v368, add_r(v238, splat(1u32 as u32)), v238);
															v284 = v378;
															break 'b43;
														} else {
															v284 = v238;
															break 'b43;
														}
													} else {
														v284 = v238;
														break 'b43;
													}
												}
											} else {
												v284 = v238;
												break 'b43;
											}
										}
										v285 = bic_r(v245, v108);
										v286 = any(&v285);
										if v286 {
											v382 = bsl_r(v285, add_r(v237, splat(1u32 as u32)), v237);
											(v236, v237, v238) = (v285, v382, v284);
											continue 'l30;
										} else {
											v241 = v284;
											break 'b37;
										}
									} else {
										v241 = v238;
										break 'b37;
									}
								} else {
									v241 = v238;
									break 'b37;
								}
							}
							if v110 {
								(((v126.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned((words2(v241)[last(&v109)] as u32));
								return ;
							} else {
								return ;
							}
						}
					} else {
						return ;
					}
				}
			}
		} else {
			return ;
		}
	}
}

/// `named_blocks_named_blocks`'s chunk of every lane.
pub(super) unsafe fn i71868005ed7421d4(cx: Cx) {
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
	ib6ea4db8b690ba38(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}


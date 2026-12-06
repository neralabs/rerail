//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `wave_head_clear_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if33dec85b8503bb0(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v10: R<2>;
	let mut v23: u64;
	let mut v24: u32;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v41: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v64: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v76: u32;
	let mut v77: u64;
	let mut v79: u32;
	let mut v80: u32;
	let mut v82: u32;
	let mut v84: u32;
	let mut v87: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v99: u32;
	let mut v100: u64;
	let mut v102: u32;
	let mut v103: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v110: u32;
	let mut v115: u32;
	let mut v116: u32;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v133: u32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u32;
	let mut v151: u32;
	let mut v153: u32;
	let mut v156: u32;
	let mut v161: u32;
	let mut v162: u32;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v179: u32;
	let mut v184: u32;
	let mut v185: u32;
	let mut v191: u32;
	let mut v192: u64;
	let mut v194: u32;
	let mut v195: u32;
	let mut v197: u32;
	let mut v199: u32;
	let mut v202: u32;
	let mut v207: u32;
	'b3: {
		v10 = k;
		v23 = a2.wrapping_add(20u64);
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v24.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v30 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v31 = i658f86c8e68d155d(cx, fp.wrapping_add(10240), v10, a0, v30);
			v33 = (((v31.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v34 = 320u32.wrapping_add(v33);
			v36 = (((v31.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v38 = v34.wrapping_sub(v36).checked_div(4u32).unwrap_or(0);
			v41 = v38;
			break 'b3;
		} else {
			v41 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v41 > 0u32)) {
			v46 = v41;
			break 'b6;
		} else {
			v46 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v47 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v47.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v53 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v54 = i658f86c8e68d155d(cx, fp.wrapping_add(10240), v10, a0, v53);
			v56 = (((v54.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v57 = 320u32.wrapping_add(v56);
			v59 = (((v54.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v61 = v57.wrapping_sub(v59).checked_div(4u32).unwrap_or(0);
			v64 = v61;
			break 'b9;
		} else {
			v64 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v64 > v46)) {
			v69 = v64;
			break 'b12;
		} else {
			v69 = v46;
			break 'b12;
		}
	}
	'b15: {
		v70 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v70.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
			v76 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v77 = i658f86c8e68d155d(cx, fp.wrapping_add(10240), v10, a0, v76);
			v79 = (((v77.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v80 = 320u32.wrapping_add(v79);
			v82 = (((v77.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v84 = v80.wrapping_sub(v82).checked_div(4u32).unwrap_or(0);
			v87 = v84;
			break 'b15;
		} else {
			v87 = 0u32;
			break 'b15;
		}
	}
	'b18: {
		if ((v87 > v69)) {
			v92 = v87;
			break 'b18;
		} else {
			v92 = v69;
			break 'b18;
		}
	}
	'b21: {
		v93 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v93.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
			v99 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			v100 = i658f86c8e68d155d(cx, fp.wrapping_add(10240), v10, a0, v99);
			v102 = (((v100.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v103 = 320u32.wrapping_add(v102);
			v105 = (((v100.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v107 = v103.wrapping_sub(v105).checked_div(4u32).unwrap_or(0);
			v110 = v107;
			break 'b21;
		} else {
			v110 = 0u32;
			break 'b21;
		}
	}
	'b24: {
		if ((v110 > v92)) {
			v115 = v110;
			break 'b24;
		} else {
			v115 = v92;
			break 'b24;
		}
	}
	'b27: {
		v116 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v116.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
			v122 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v123 = i658f86c8e68d155d(cx, fp.wrapping_add(10240), v10, a0, v122);
			v125 = (((v123.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v126 = 320u32.wrapping_add(v125);
			v128 = (((v123.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v130 = v126.wrapping_sub(v128).checked_div(4u32).unwrap_or(0);
			v133 = v130;
			break 'b27;
		} else {
			v133 = 0u32;
			break 'b27;
		}
	}
	'b30: {
		if ((v133 > v115)) {
			v138 = v133;
			break 'b30;
		} else {
			v138 = v115;
			break 'b30;
		}
	}
	'b33: {
		v139 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v139.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
			v145 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v146 = i658f86c8e68d155d(cx, fp.wrapping_add(10240), v10, a0, v145);
			v148 = (((v146.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v149 = 320u32.wrapping_add(v148);
			v151 = (((v146.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v153 = v149.wrapping_sub(v151).checked_div(4u32).unwrap_or(0);
			v156 = v153;
			break 'b33;
		} else {
			v156 = 0u32;
			break 'b33;
		}
	}
	'b36: {
		if ((v156 > v138)) {
			v161 = v156;
			break 'b36;
		} else {
			v161 = v138;
			break 'b36;
		}
	}
	'b39: {
		v162 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v162.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
			v168 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v169 = i658f86c8e68d155d(cx, fp.wrapping_add(10240), v10, a0, v168);
			v171 = (((v169.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v172 = 320u32.wrapping_add(v171);
			v174 = (((v169.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v176 = v172.wrapping_sub(v174).checked_div(4u32).unwrap_or(0);
			v179 = v176;
			break 'b39;
		} else {
			v179 = 0u32;
			break 'b39;
		}
	}
	'b42: {
		if ((v179 > v161)) {
			v184 = v179;
			break 'b42;
		} else {
			v184 = v161;
			break 'b42;
		}
	}
	'b45: {
		v185 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v185.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
			v191 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v192 = i658f86c8e68d155d(cx, fp.wrapping_add(10240), v10, a0, v191);
			v194 = (((v192.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v195 = 320u32.wrapping_add(v194);
			v197 = (((v192.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v199 = v195.wrapping_sub(v197).checked_div(4u32).unwrap_or(0);
			v202 = v199;
			break 'b45;
		} else {
			v202 = 0u32;
			break 'b45;
		}
	}
	'b48: {
		if ((v202 > v184)) {
			v207 = v202;
			break 'b48;
		} else {
			v207 = v184;
			break 'b48;
		}
	}
	return v207;
}

/// `sw_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if3594141d02f52bd(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32) {
	let mut v7: R<2>;
	let mut v52: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v60: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v67: u32;
	let mut v69: u32;
	let mut v72: u32;
	let mut v76: u32;
	let mut v81: u32;
	let mut v88: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v96: u32;
	let mut v99: u32;
	let mut v101: u32;
	let mut v103: u32;
	let mut v104: u32;
	let mut v106: u32;
	let mut v107: u32;
	let mut v108: bool;
	let mut v112: u32;
	let mut v115: u32;
	let mut v122: u32;
	let mut v120: u32;
	let mut v125: u32;
	let mut v131: u32;
	let mut v127: u32;
	let mut v129: u32;
	let mut v136: u32;
	let mut v141: u32;
	let mut v146: u32;
	let mut v150: u32;
	let mut v151: u32;
	let mut v156: u32;
	let mut v161: u32;
	let mut v162: u32;
	let mut v166: u32;
	let mut v167: u64;
	'b3: {
		v7 = k;
		v52 = (((a1.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v54 = (((a1.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v55 = (fp as u64).wrapping_add(17664);
		ifb929bde3b3be0aa(cx, fp.wrapping_add(29696), v7, a1);
		v57 = (fp as u64).wrapping_add(45568);
		core::ptr::copy((v57 as u64) as *const u8, (v55 as u64) as *mut u8, 216);
		v60 = (((v55.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v62 = (((v55.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v64 = (((v55.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v66 = v60.wrapping_add(v62).wrapping_mul(a2);
		v67 = (!63u32);
		v69 = ((383u32 & v67)).wrapping_add(4194304u32);
		v72 = v52.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
		v76 = (v69.wrapping_add(8u32.wrapping_mul(v52)).wrapping_add(63u32) & v67);
		v81 = (v76.wrapping_add(8u32.wrapping_mul(v72.wrapping_add(1u32))).wrapping_add(63u32) & v67);
		v88 = (v81.wrapping_add(16u32.wrapping_mul(24u32.wrapping_mul(v52.checked_div(1024u32).unwrap_or(0).wrapping_add(1u32)))).wrapping_add(63u32) & v67);
		v92 = (v88.wrapping_add(8u32.wrapping_mul(v66)).wrapping_add(63u32) & v67);
		v93 = 4u32.wrapping_mul(v66);
		v96 = (v92.wrapping_add(v93).wrapping_add(63u32) & v67);
		v99 = (v96.wrapping_add(v93).wrapping_add(63u32) & v67);
		v101 = (((v54.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v103 = (((v54.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v104 = a2.wrapping_add(128u32);
		v106 = v104.wrapping_sub(1u32).checked_div(128u32).unwrap_or(0);
		v107 = v104.checked_div(128u32).unwrap_or(0);
		v108 = (v103 == 2u32);
		if v108 {
			v112 = a2.wrapping_add(4096u32).wrapping_sub(1u32).wrapping_shr(12u32 as u32);
			v115 = v112;
			break 'b3;
		} else {
			v115 = 1u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v103 == 0u32)) {
			v122 = 0u32;
			break 'b6;
		} else {
			v120 = v101.wrapping_add(2u32.wrapping_mul(v62));
			v122 = v120;
			break 'b6;
		}
	}
	'b9: {
		if v108 {
			v125 = 2u32.wrapping_mul(v101).wrapping_mul(v115);
			v131 = v125;
			break 'b9;
		} else {
			v127 = 4u32.wrapping_mul(v101);
			v129 = v127.wrapping_add(6u32.wrapping_mul(v64));
			v131 = v129;
			break 'b9;
		}
	}
	v136 = (v99.wrapping_add(384u32.wrapping_mul(v122).wrapping_mul(v106)).wrapping_add(63u32) & v67);
	v141 = (v136.wrapping_add(768u32.wrapping_mul(v122).wrapping_mul(v115)).wrapping_add(63u32) & v67);
	v146 = (v141.wrapping_add(128u32.wrapping_mul(v64).wrapping_mul(v107)).wrapping_add(63u32) & v67);
	v150 = (v146.wrapping_add(256u32.wrapping_mul(v64)).wrapping_add(63u32) & v67);
	v151 = 4u32.wrapping_mul(v62);
	v156 = (v150.wrapping_add(v151.wrapping_mul(a2.wrapping_add(1u32))).wrapping_add(63u32) & v67);
	v161 = (v156.wrapping_add(8u32.wrapping_mul(v62).wrapping_mul(a2)).wrapping_add(63u32) & v67);
	v162 = v161.wrapping_add(64u32);
	v166 = (v162.wrapping_add(32u32.wrapping_mul(v131)).wrapping_add(63u32) & v67);
	v167 = (fp as u64).wrapping_add(26112);
	(((v167.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(a0);
	(((v167.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(v69);
	(((v167.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(v76);
	(((v167.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v81);
	(((v167.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned(v88);
	(((v167.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(v92);
	(((v167.wrapping_add(28u64) as u64)) as *mut u32).write_unaligned(v96);
	(((v167.wrapping_add(32u64) as u64)) as *mut u32).write_unaligned(v166);
	(((v167.wrapping_add(36u64) as u64)) as *mut u32).write_unaligned(v99);
	(((v167.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(v136);
	(((v167.wrapping_add(44u64) as u64)) as *mut u32).write_unaligned(v141);
	(((v167.wrapping_add(48u64) as u64)) as *mut u32).write_unaligned(v146);
	(((v167.wrapping_add(52u64) as u64)) as *mut u32).write_unaligned(v150);
	(((v167.wrapping_add(56u64) as u64)) as *mut u32).write_unaligned(v156);
	(((v167.wrapping_add(60u64) as u64)) as *mut u32).write_unaligned(v161);
	(((v167.wrapping_add(64u64) as u64)) as *mut u32).write_unaligned(a2);
	(((v167.wrapping_add(68u64) as u64)) as *mut u32).write_unaligned(v101);
	(((v167.wrapping_add(72u64) as u64)) as *mut u32).write_unaligned(v103);
	(((v167.wrapping_add(76u64) as u64)) as *mut u32).write_unaligned(v64);
	(((v167.wrapping_add(80u64) as u64)) as *mut u32).write_unaligned(v62);
	(((v167.wrapping_add(84u64) as u64)) as *mut u32).write_unaligned(v60);
	(((v167.wrapping_add(88u64) as u64)) as *mut u32).write_unaligned(v106);
	(((v167.wrapping_add(92u64) as u64)) as *mut u32).write_unaligned(v107);
	(((v167.wrapping_add(96u64) as u64)) as *mut u32).write_unaligned(v115);
	(((v167.wrapping_add(100u64) as u64)) as *mut u32).write_unaligned(v122);
	return ;
}

/// `clif_bloom_may`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if3690a9f65274c17(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v23: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	'b5: {
		v4 = k;
		v14 = (l64(a0)[first(&v4) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = any(&v17);
		if v18 {
			v23 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v4);
			v28 = cne_r(and_r(eq64(cat_w(v23, R([vdupq_n_u32(0); 2])), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
			v29 = and_r(v4, v28);
			v30 = bic_r(v4, v28);
			v31 = bsl_r(v29, splat(1u32 as u32), splat(0u32 as u32));
			v32 = any(&v30);
			if v32 {
				v39 = lo::<2, 4>(shr64(a2, (32u64 as u32) % 64));
				v42 = and_r(v39, add_r(v23, splat(((18446744073709551615u64 as u32)) as u32)));
				v45 = lda_u32_o(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 2]))), v30);
				v47 = v45;
				v48 = add_r(a1, splat(0u32 as u32));
				v50 = and_r(v48, splat(((18446744073709551608u64 as u32)) as u32));
				v52 = add_r(v50, mul_r(v47, splat(8u32 as u32)));
				v57 = lda_u64_o(add64(a0, cat_w(add_r(v52, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v42.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))); r += 1; } R(_o) })), R([vdupq_n_u32(0); 2]))), v30);
				v58 = i9ede062d02f20607(cx, fp.wrapping_add(7680), v30, a0, a1, a2);
				v63 = cne_r(and_r(eq64(and_r(v57, v58), v58), splat(1)), splat((0i64 as i32) as u32));
				v64 = bic_r(v30, v63);
				v66 = bsl_r(v30, bsl_r(v64, splat(0u32 as u32), splat(1u32 as u32)), v31);
				v36 = v66;
				break 'b5;
			} else {
				v36 = v31;
				break 'b5;
			}
		} else {
			v34 = i68a03d2ca01bee6b(cx, fp.wrapping_add(0), v4, v14, a1, a2);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

/// `pcol_whole`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if376e1070511ea88(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v8: u32;
	let mut v10: R<4>;
	let mut v23: R<4>;
	let mut v14: R<4>;
	let mut v15: u64;
	let mut v16: R<4>;
	let mut v18: R<4>;
	let mut v21: R<4>;
	'b3: {
		v3 = k;
		v8 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v10 = i4641b08ecb56df25(cx, fp.wrapping_add(1536), v3, a0.wrapping_add(8u64), a1);
		if ((v8 == 0u32)) {
			v23 = v10;
			break 'b3;
		} else {
			v14 = v10;
			v15 = (v8 as u64);
			v16 = shl64(v14, (v15 as u32) % 64);
			v18 = i4641b08ecb56df25(cx, fp.wrapping_add(1536), v3, a0.wrapping_add(72u64), a1);
			v21 = orr_r(v16, v18);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `wave_head_settle_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if393c0c11cb9de38(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v16: R<2>;
	let mut v65: u32;
	let mut v67: u32;
	let mut v68: u32;
	let mut v69: u64;
	let mut v70: u64;
	let mut v72: u64;
	let mut v75: u32;
	let mut v79: u32;
	let mut v83: u64;
	let mut v86: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v96: u32;
	let mut v97: bool;
	let mut v104: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v109: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: u64;
	let mut v140: u32;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v156: u32;
	let mut v158: u32;
	let mut v159: u32;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: u64;
	let mut v171: u64;
	let mut v172: u32;
	let mut v173: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v180: u64;
	let mut v182: u64;
	let mut v186: u32;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v198: R<2>;
	let mut v199: R<4>;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v209: R<4>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: bool;
	let mut v218: u32;
	let mut v219: u64;
	let mut v221: R<2>;
	let mut v224: R<2>;
	let mut v227: R<2>;
	let mut v216: bool;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v258: u32;
	let mut v262: R<2>;
	let mut v265: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v233: R<2>;
	let mut v235: R<4>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: bool;
	let mut v273: R<2>;
	let mut v275: R<2>;
	let mut v278: R<2>;
	let mut v248: u32;
	let mut v252: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: bool;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v288: R<2>;
	let mut v290: u32;
	let mut v293: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: bool;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v309: R<2>;
	let mut v310: u64;
	let mut v312: R<2>;
	let mut v315: R<2>;
	let mut v317: R<4>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v323: R<2>;
	let mut v326: R<2>;
	let mut v328: R<4>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: bool;
	let mut v335: R<2>;
	let mut v341: R<2>;
	let mut v344: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v350: R<2>;
	let mut v351: R<4>;
	let mut v353: R<4>;
	let mut v355: R<4>;
	let mut v357: R<2>;
	let mut v360: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: bool;
	let mut v361: R<2>;
	let mut v363: u32;
	let mut v367: R<2>;
	v16 = k;
	v65 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v67 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v68 = (((a3 as u64)) as *const u32).read_unaligned();
	v69 = (fp as u64).wrapping_add(7936);
	v70 = (fp as u64).wrapping_add(13568);
	i37f034e2b89f9f23(cx, fp.wrapping_add(28672), v16);
	v72 = (fp as u64).wrapping_add(45568);
	core::ptr::copy((v72 as u64) as *const u8, (v70 as u64) as *mut u8, 176);
	core::ptr::copy((v70 as u64) as *const u8, (v69 as u64) as *mut u8, 176);
	v75 = ic2c17aa8155b9af3(cx, fp.wrapping_add(28672), v16, a27);
	if ((v75 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v79 = ib9bd12cf59c960a7(cx, fp.wrapping_add(28672), v16, v75);
			v83 = a1.wrapping_add((((v75.wrapping_mul(v65) as u64)).wrapping_mul(4u64)));
			v86 = a2.wrapping_add(((v75.wrapping_mul(v67) as u64)));
			v92 = ((v75.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v93 = a4.wrapping_add(v92);
			v94 = a5.wrapping_add(v92);
			v95 = v94.wrapping_add(360u64);
			v96 = (((v95 as u64)) as *const u32).read_unaligned();
			v97 = (v96 != 0u32);
			if v97 {
				v104 = v97;
				break 'b5;
			} else {
				v101 = (((v94.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v102 = (v101 != 0u32);
				v104 = v102;
				break 'b5;
			}
		}
		if v104 {
			return ;
		} else {
			v109 = add_r(splat(a27.wrapping_sub(v79).wrapping_mul(8u32) as u32), a28);
			v114 = (((v93.wrapping_add((((0u32.wrapping_add(v68) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v116 = cge_r(v109, splat(v114 as u32));
			v117 = and_r(v16, v116);
			v118 = bic_r(v16, v117);
			v119 = any(&v118);
			if v119 {
				v122 = (((v83.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v123 = i658f86c8e68d155d(cx, fp.wrapping_add(28672), v118, v69, v122);
				v125 = (((v83.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v126 = i658f86c8e68d155d(cx, fp.wrapping_add(28672), v118, v69, v125);
				v128 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v129 = i658f86c8e68d155d(cx, fp.wrapping_add(28672), v118, v69, v128);
				v131 = (((v83.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v132 = i658f86c8e68d155d(cx, fp.wrapping_add(28672), v118, v69, v131);
				v134 = (((v83.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v135 = i658f86c8e68d155d(cx, fp.wrapping_add(28672), v118, v69, v134);
				v137 = (((v83.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v138 = i658f86c8e68d155d(cx, fp.wrapping_add(28672), v118, v69, v137);
				v139 = v135.wrapping_add(324u64);
				v140 = (((v139 as u64)) as *const u32).read_unaligned();
				v144 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v140 as u32), v109), splat(3u32 as u32))));
				v147 = ldg_u32_o((0u64.wrapping_add((v135 as u64))) as *const u8, ix_on(v118, v144), 1);
				v149 = cne_r(v147, splat(1610612737u32 as u32));
				v150 = and_r(v118, v149);
				v151 = orr_r(v117, v150);
				v152 = bic_r(v118, v151);
				v153 = any(&v152);
				if v153 {
					'b16: {
						v156 = (((v86 as u64)) as *const u32).read_unaligned();
						v158 = (((v86.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v159 = (((v139 as u64)) as *const u32).read_unaligned();
						v163 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v159 as u32), v109), splat(0u32 as u32))));
						v166 = ldg_u32_o((0u64.wrapping_add((v135 as u64))) as *const u8, ix_on(v152, v163), 1);
						v167 = ie50afa1099bab5a1(cx, fp.wrapping_add(28672), v152, v123, v166, v156);
						v168 = i02622702679181ed(cx, fp.wrapping_add(28672), v152, v123, v132, v135, v109, v156);
						v169 = i95ae4fc3d7eb66ab(cx, fp.wrapping_add(28672), v152, v123, v132, v135, v109, v156, v158);
						v170 = (fp as u64).wrapping_add(22784);
						v171 = v83.wrapping_add(56u64);
						v172 = (((v171 as u64)) as *const u32).read_unaligned();
						v173 = i658f86c8e68d155d(cx, fp.wrapping_add(28672), v152, v69, v172);
						v175 = (((v83.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
						v176 = i658f86c8e68d155d(cx, fp.wrapping_add(28672), v152, v69, v175);
						v178 = (((v83.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v179 = i658f86c8e68d155d(cx, fp.wrapping_add(28672), v152, v69, v178);
						v180 = (fp as u64).wrapping_add(24576);
						ib4e65cb38e3db20f(cx, fp.wrapping_add(28672), v152, v83, v173, v176, 5u32, v158, 2u32, v179);
						v182 = (fp as u64).wrapping_add(32256);
						core::ptr::copy((v182 as u64) as *const u8, (v180 as u64) as *mut u8, 56);
						core::ptr::copy((v180 as u64) as *const u8, (v170 as u64) as *mut u8, 56);
						v186 = (((v180.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v188 = cne_r(v168, splat(4294967295u32 as u32));
						v189 = and_r(v152, v188);
						v190 = bic_r(v152, v188);
						v191 = any(&v189);
						if v191 {
							'b17: {
								v194 = ic01243322824e10a(cx, fp.wrapping_add(28672), v189, v69, v123, v126, v129, v132, v170, v135, v138, v109, v167, v169, v156, v158);
								v195 = add_r(v167, splat(8u32 as u32));
								v198 = ldg_u32_o((0u64.wrapping_add((v123 as u64))) as *const u8, ix_on(v189, v195), 1);
								v199 = ia5a4a3eae03cf5f7(cx, fp.wrapping_add(28672), v189, v69, v132, v138, v194, v198, v168);
								v200 = mul_r(splat(4u32 as u32), v194);
								v203 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v200, splat(1u32 as u32))));
								v206 = ldg_u32_o((0u64.wrapping_add((v138 as u64))) as *const u8, ix_on(v189, v203), 1);
								v209 = add64(v199, sx64(v206));
								v211 = lt64s(v209, splat64((0i64 as i64) as u64));
								v212 = and_r(v189, v211);
								v213 = any(&v212);
								if v213 {
									v218 = (((v171 as u64)) as *const u32).read_unaligned();
									v219 = i658f86c8e68d155d(cx, fp.wrapping_add(28672), v212, v69, v218);
									{ let mut b = bits(&v212); if b != 0 { let a = [(v219.wrapping_add(324u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(3u32 as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o }; } } }
									(((v95 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 3u32)));
									v224 = orr_r(v151, v212);
									v227 = v224;
									break 'b17;
								} else {
									v227 = v151;
									break 'b17;
								}
							}
							v228 = bic_r(v189, v227);
							v229 = any(&v228);
							if v229 {
								v233 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v200, splat(2u32 as u32))));
								v235 = add64(splat64(v138 as u64), cat_w(v233, R([vdupq_n_u32(0); 2])));
								stg_u32_o((0u64.wrapping_add((v138 as u64))) as *mut u8, v233, 1, v228, (lo::<2, 4>(v199)));
								v238 = eq64(v199, splat64((0i64 as i64) as u64));
								v239 = eq64(v209, splat64((0i64 as i64) as u64));
								v240 = and_r(v238, splat(1));
								v243 = ceq_r(v240, and_r(v239, splat(1)));
								v244 = and_r(v228, v243);
								v245 = any(&v244);
								if v245 {
									v248 = (((v139 as u64)) as *const u32).read_unaligned();
									v252 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v248 as u32), v109), splat(3u32 as u32))));
									stg_u32_o((0u64.wrapping_add((v135 as u64))) as *mut u8, v252, 1, v244, splat(1879048190u32 as u32));
									break 'b16;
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
					v216 = any(&v190);
					if v216 {
						'b26: {
							v258 = (((v139 as u64)) as *const u32).read_unaligned();
							v262 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v258 as u32), v109), splat(2u32 as u32))));
							v265 = ldg_u32_o((0u64.wrapping_add((v135 as u64))) as *const u8, ix_on(v190, v262), 1);
							v267 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v265.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) };
							v268 = v267;
							v269 = and_r(v190, v268);
							v270 = any(&v269);
							if v270 {
								v273 = ic7d7ed50b1f76e78(cx, fp.wrapping_add(28672), v269, v123, v132, v135, v109, v156);
								v275 = bsl_r(v269, cne_r(v273, splat(4294967295u32 as u32)), v267);
								v278 = v275;
								break 'b26;
							} else {
								v278 = v267;
								break 'b26;
							}
						}
						v279 = v278;
						v280 = and_r(v190, v279);
						v281 = any(&v280);
						if v281 {
							'b33: {
								v283 = ic7d7ed50b1f76e78(cx, fp.wrapping_add(28672), v280, v123, v132, v135, v109, v156);
								v284 = and_r(v169, splat(2147483647u32 as u32));
								v285 = ic01243322824e10a(cx, fp.wrapping_add(28672), v280, v69, v123, v126, v129, v132, v170, v135, v138, v109, v167, v284, v156, v158);
								v286 = cne_r(v285, splat(4294967295u32 as u32));
								v288 = add_r(splat(v158.wrapping_mul(8u32) as u32), v284);
								v290 = (((v132.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
								v293 = add_r(add_r(splat(v290 as u32), mul_r(splat(128u32 as u32), v288)), splat(8u32 as u32));
								v296 = ldg_u32_o((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v280, v293), 1);
								v297 = cne_r(v296, splat(0u32 as u32));
								v300 = and_r(v297, splat(if ((v186 != 0u32)) { u32::MAX } else { 0 }));
								v301 = and_r(v280, v300);
								v302 = any(&v301);
								if v302 {
									'b34: {
										v305 = ic01243322824e10a(cx, fp.wrapping_add(28672), v301, v69, v123, v126, v129, v132, v170, v135, v138, v109, v167, v169, v156, v158);
										v306 = add_r(v167, splat(8u32 as u32));
										v309 = ldg_u32_o((0u64.wrapping_add((v123 as u64))) as *const u8, ix_on(v301, v306), 1);
										v310 = (fp as u64).wrapping_add(28672);
										core::ptr::copy((v69 as u64) as *const u8, (v310 as u64) as *mut u8, 176);
										v312 = mul_r(splat(8u32 as u32), v283);
										v315 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v312, splat(2u32 as u32))));
										v317 = add64(splat64(v132 as u64), cat_w(v315, R([vdupq_n_u32(0); 2])));
										v318 = ld_u32((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v301, v315), 1);
										v319 = i176ca183360314f9(cx, fp.wrapping_add(36352), v301, v310, v138, v305, v309, v318);
										v323 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v305), splat(2u32 as u32))));
										v326 = ldg_u32_o((0u64.wrapping_add((v138 as u64))) as *const u8, ix_on(v301, v323), 1);
										v328 = cat_w(sub_r(splat(4294967295u32 as u32), v326), R([vdupq_n_u32(0); 2]));
										v329 = ceq_r(v319, splat(4294967295u32 as u32));
										v330 = v329;
										v331 = bic_r(v301, v330);
										v332 = any(&v331);
										if v332 {
											v341 = ld_u32((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v331, v315), 1);
											v344 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v312, splat(1u32 as u32))));
											v347 = ldg_u32_o((0u64.wrapping_add((v132 as u64))) as *const u8, ix_on(v331, v344), 1);
											v348 = sub_r(v347, splat(1u32 as u32));
											core::ptr::copy((v69 as u64) as *const u8, (v310 as u64) as *mut u8, 176);
											v350 = i682bb0f122bca55e(cx, fp.wrapping_add(38400), v331, v310, v341, v319);
											v351 = fla((fp as u64).wrapping_add(35072), 80);
											id9d54fb3f9a63d3e(cx, fp.wrapping_add(38400), v331, v310, v350);
											v353 = fla((fp as u64).wrapping_add(47104), 80);
											cpyb((fp as u64).wrapping_add(35072), (fp as u64).wrapping_add(47104), &v331, 80);
											v355 = i09973015d4c5aecc(cx, fp.wrapping_add(38400), v331, v351, v319, v348);
											v357 = bsl_r(v331, lt64s(v355, v328), v329);
											v360 = v357;
											break 'b34;
										} else {
											v360 = v329;
											break 'b34;
										}
									}
									v361 = bsl_r(v301, v360, splat(if false { u32::MAX } else { 0 }));
									v335 = v361;
									break 'b33;
								} else {
									v335 = splat(if false { u32::MAX } else { 0 });
									break 'b33;
								}
							}
							v337 = orr_r(v286, v335);
							v338 = and_r(v280, v337);
							v339 = any(&v338);
							if v339 {
								v363 = (((v139 as u64)) as *const u32).read_unaligned();
								v367 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v363 as u32), v109), splat(3u32 as u32))));
								stg_u32_o((0u64.wrapping_add((v135 as u64))) as *mut u8, v367, 1, v338, splat(1879048191u32 as u32));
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
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `claim`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if3953bb0f720b151(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v10: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v21: u32;
	let mut v24: u32;
	let mut v25: u64;
	let mut v28: bool;
	let mut v31: R<2>;
	let mut v38: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v34: R<2>;
	let mut v35: u32;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<2>;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v10 = 0u32;
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19) = (v15, v7, v10);
	'l1: loop {
		'b4: {
			v21 = v17.wrapping_add(a3).wrapping_sub(1u32);
			v24 = (v21 & ((!a3.wrapping_sub(1u32))));
			v25 = (v24 as u64);
			v28 = ide5e70a0c2d208a8(cx, fp.wrapping_add(2560), v1, a0, a1, v25.wrapping_add(((a2 as u64))));
			if ((!v28)) {
				v31 = orr_r(v18, v1);
				(v38, v39, v40) = (v31, v17, 4294967295u32);
				break 'b4;
			} else {
				v34 = { let mut b = bits(&v1); let mut o = [0; 8]; if b != 0 { let a = [(v14 as u64); 8]; let xs = words2(splat(v17 as u32)); let ys = words2(splat(v24.wrapping_add(a2) as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v35 = (words2(v34)[first(&v1) & 7] as u32);
				if ((v35 == v17)) {
					v44 = orr_r(v18, v1);
					(v38, v39, v40) = (v44, v17, v24);
					break 'b4;
				} else {
					(v38, v39, v40) = (v18, v35, v19);
					break 'b4;
				}
			}
		}
		v41 = bic_r(v1, v38);
		v42 = any(&v41);
		if v42 {
			(v17, v18, v19) = (v39, v38, v40);
			continue 'l1;
		} else {
			return v40;
		}
	}
}

/// `consolidate_encruns_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if3c084bb44266caa(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i5469aadf7c7943b3(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `k0_atom`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if3c4364491fe2563(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: R<2>, a4: i64, a5: R<2>, a6: u64) -> R<2> {
	let mut v0: R<2>;
	let mut v14: R<4>;
	let mut v59: u64;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v23: i64;
	let mut v24: i64;
	let mut v25: R<4>;
	let mut v26: i64;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: i64;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	'b5: {
		v0 = k;
		v14 = fla((fp as u64).wrapping_add(1792), 4);
		v59 = (fp as u64).wrapping_add(1792);
		v15 = ia5278434cb3454dd(cx, fp.wrapping_add(3072), v0, splat64(a0 as u64), a5, v59, splat64(a6 as u64));
		v17 = cne_r(v15, splat(4294967295u32 as u32));
		v18 = and_r(v0, v17);
		v19 = bic_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			v23 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
			v24 = (a2 as i64);
			v25 = sx64(a3);
			v26 = ((-1i64 as i32) as i64);
			v27 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1792)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1792)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			i01cad06afebfd41b(cx, fp.wrapping_add(3072), v19, a1, 1u32, splat64(v23 as u64), splat64(v24 as u64), v25, splat64(v26 as u64), splat64(a4 as u64), v27);
			v29 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1792)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1792)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
			v31 = (((a0.wrapping_add(184u64) as u64)) as *const i64).read_unaligned();
			v33 = i5a936966ef843459(cx, fp.wrapping_add(3072), v19, a0, a1, splat(a2 as u32), a3, a5, v29, splat(if ((a4 == v31)) { u32::MAX } else { 0 }), a6);
			v35 = cne_r(v33, splat(4294967295u32 as u32));
			v36 = and_r(v19, v35);
			v37 = bsl_r(v36, v33, v15);
			v38 = orr_r(v18, v36);
			v39 = bic_r(v19, v38);
			v40 = any(&v39);
			if v40 {
				'b8: {
					v45 = i2f37f2ce09559fee(cx, fp.wrapping_add(3072), v39, a0, a5, 30u32);
					v47 = ceq_r(v45, splat(4294967295u32 as u32));
					v48 = bic_r(v39, v47);
					v49 = any(&v48);
					if v49 {
						v52 = i99612311ec64ec8b(cx, fp.wrapping_add(3072), v48, a0, a1, splat(a2 as u32), a3, v45, a6);
						v53 = bsl_r(v48, v52, splat(4294967295u32 as u32));
						v56 = v53;
						break 'b8;
					} else {
						v56 = splat(4294967295u32 as u32);
						break 'b8;
					}
				}
				v57 = bsl_r(v39, v56, v37);
				v43 = v57;
				break 'b5;
			} else {
				v43 = v37;
				break 'b5;
			}
		} else {
			v43 = v15;
			break 'b5;
		}
	}
	return v43;
}

/// `consolidate_rowsout_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if437151020aba673(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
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
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	i37f034e2b89f9f23(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i81472c7df5287549(cx, fp.wrapping_add(27136), v60, v66);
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
								v142 = ied6cc02ae3b8f04a(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `semi_group`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if452a1297a4f80f9(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: bool, a3: u64, a4: u64, a5: u64, a6: R<2>, a7: u32, a8: u64, a9: u64) {
	let mut v3: R<2>;
	let mut v23: u32;
	let mut v29: i32;
	let mut v35: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v51: u64;
	let mut v54: u64;
	let mut v58: u64;
	let mut v62: u64;
	let mut v65: u64;
	let mut v66: u32;
	let mut v67: bool;
	let mut v69: bool;
	let mut v72: bool;
	let mut v76: u64;
	let mut v77: u32;
	let mut v78: bool;
	let mut v73: bool;
	let mut v80: u64;
	let mut v81: u32;
	let mut v82: bool;
	let mut v85: bool;
	let mut v86: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v93: u32;
	let mut v95: bool;
	let mut v96: u64;
	let mut v97: u64;
	let mut v102: u32;
	let mut v106: u32;
	let mut v110: bool;
	let mut v114: bool;
	let mut v119: u32;
	let mut v123: bool;
	let mut v125: bool;
	let mut v128: bool;
	let mut v130: i32;
	let mut v131: u32;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v171: bool;
	let mut v151: R<4>;
	let mut v557: u64;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: bool;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v189: u32;
	let mut v190: R<4>;
	let mut v558: u64;
	let mut v191: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v175: u32;
	let mut v176: u32;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v164: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v225: u64;
	let mut v208: u32;
	let mut v237: u32;
	let mut v240: u32;
	let mut v230: u32;
	let mut v231: R<4>;
	let mut v233: u32;
	let mut v210: R<2>;
	let mut v222: R<2>;
	let mut v242: u64;
	let mut v250: u32;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v213: u32;
	let mut v215: u32;
	let mut v216: R<4>;
	let mut v217: R<2>;
	let mut v219: R<2>;
	let mut v244: u32;
	let mut v247: u32;
	let mut v253: R<2>;
	let mut v254: R<4>;
	let mut v559: u64;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v268: R<2>;
	let mut v271: R<2>;
	let mut v392: u32;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v417: R<2>;
	let mut v272: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v396: R<4>;
	let mut v560: u64;
	let mut v398: R<4>;
	let mut v400: u32;
	let mut v402: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v407: u32;
	let mut v408: bool;
	let mut v409: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v415: R<2>;
	let mut v419: u32;
	let mut v420: R<2>;
	let mut v279: R<2>;
	let mut v282: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v428: R<2>;
	let mut v283: R<2>;
	let mut v284: R<4>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: R<4>;
	let mut v291: R<4>;
	let mut v294: R<4>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<4>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: bool;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: bool;
	let mut v435: u32;
	let mut v437: u32;
	let mut v438: R<4>;
	let mut v440: R<2>;
	let mut v443: R<2>;
	let mut v342: u64;
	let mut v343: u32;
	let mut v313: R<2>;
	let mut v314: bool;
	let mut v445: R<2>;
	let mut v446: R<4>;
	let mut v316: u32;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v333: u64;
	let mut v334: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v362: u32;
	let mut v363: R<2>;
	let mut v364: R<4>;
	let mut v366: R<4>;
	let mut v368: R<4>;
	let mut v370: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v452: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: R<4>;
	let mut v324: R<4>;
	let mut v326: R<4>;
	let mut v376: R<4>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: R<4>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: bool;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<4>;
	let mut v458: R<4>;
	let mut v461: R<4>;
	let mut v462: R<2>;
	let mut v463: R<4>;
	let mut v467: R<4>;
	let mut v468: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v474: R<4>;
	let mut v349: u32;
	let mut v384: u32;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v483: R<2>;
	let mut v352: u32;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: bool;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: R<4>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v505: u64;
	let mut v506: R<2>;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v518: bool;
	let mut v521: u32;
	let mut v523: u32;
	let mut v524: R<4>;
	let mut v541: u64;
	let mut v528: R<4>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v531: R<4>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: R<4>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v537: bool;
	let mut v542: R<2>;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v545: R<2>;
	let mut v547: R<2>;
	let mut v549: u32;
	'b5: {
		v3 = k;
		v23 = 0u32;
		v29 = 0i32;
		v35 = (fp as u64).wrapping_add(7936);
		v36 = (fp as u64).wrapping_add(19200);
		core::ptr::write_bytes((v36 as u64) as *mut u8, 0, 8);
		v38 = (((a1 as u64)) as *const u64).read_unaligned();
		(((v36 as u64)) as *mut u32).write_unaligned(((v38 as u32)));
		v41 = (fp as u64).wrapping_add(19204);
		v43 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		(((v41 as u64)) as *mut u32).write_unaligned(((v43 as u32)));
		v46 = (fp as u64).wrapping_add(19456);
		core::ptr::copy((v36 as u64) as *const u8, (v46 as u64) as *mut u8, 8);
		v48 = (fp as u64).wrapping_add(8192);
		core::ptr::copy((v46 as u64) as *const u8, (v48 as u64) as *mut u8, 8);
		core::ptr::copy((v48 as u64) as *const u8, (v35 as u64) as *mut u8, 8);
		v51 = (fp as u64).wrapping_add(8448);
		core::ptr::write_bytes((v36 as u64) as *mut u8, 0, 8);
		v54 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		(((v36 as u64)) as *mut u32).write_unaligned(((v54 as u32)));
		v58 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		(((v41 as u64)) as *mut u32).write_unaligned(((v58 as u32)));
		core::ptr::copy((v36 as u64) as *const u8, (v46 as u64) as *mut u8, 8);
		v62 = (fp as u64).wrapping_add(8704);
		core::ptr::copy((v46 as u64) as *const u8, (v62 as u64) as *mut u8, 8);
		core::ptr::copy((v62 as u64) as *const u8, (v51 as u64) as *mut u8, 8);
		v65 = (fp as u64).wrapping_add(7940);
		v66 = (((v65 as u64)) as *const u32).read_unaligned();
		v67 = (v66 != 4294967295u32);
		if v67 {
			v69 = (!a2);
			if v69 {
				v72 = v69;
				break 'b5;
			} else {
				v76 = (fp as u64).wrapping_add(8452);
				v77 = (((v76 as u64)) as *const u32).read_unaligned();
				v78 = (v77 != 4294967295u32);
				v72 = v78;
				break 'b5;
			}
		} else {
			v72 = v67;
			break 'b5;
		}
	}
	'b8: {
		v73 = (a5 != 0u64);
		if v73 {
			v80 = (fp as u64).wrapping_add(8452);
			v81 = (((v80 as u64)) as *const u32).read_unaligned();
			v82 = (v81 != 4294967295u32);
			v85 = v82;
			break 'b8;
		} else {
			v85 = v73;
			break 'b8;
		}
	}
	'b11: {
		v86 = (fp as u64).wrapping_add(9472);
		v87 = (fp as u64).wrapping_add(10240);
		i7f6bb2e4692140c3(cx, fp.wrapping_add(18944), v3, a0, v35);
		v89 = (fp as u64).wrapping_add(31232);
		core::ptr::copy((v89 as u64) as *const u8, (v87 as u64) as *mut u8, 24);
		core::ptr::copy((v87 as u64) as *const u8, (v86 as u64) as *mut u8, 24);
		v93 = (((v87.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v95 = ((((v87.wrapping_add(20u64) as u64)) as *const u8).read_unaligned() != 0);
		v96 = (fp as u64).wrapping_add(11008);
		v97 = (fp as u64).wrapping_add(11776);
		i7f6bb2e4692140c3(cx, fp.wrapping_add(18944), v3, a0, v51);
		core::ptr::copy((v89 as u64) as *const u8, (v97 as u64) as *mut u8, 24);
		core::ptr::copy((v97 as u64) as *const u8, (v96 as u64) as *mut u8, 24);
		v102 = (((v97.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v72 {
			v106 = v93;
			break 'b11;
		} else {
			v106 = 0u32;
			break 'b11;
		}
	}
	'b16: {
		if a2 {
			if v85 {
				v110 = v85;
				break 'b16;
			} else {
				if v72 {
					v114 = (!v95);
					v110 = v114;
					break 'b16;
				} else {
					v110 = v72;
					break 'b16;
				}
			}
		} else {
			v110 = a2;
			break 'b16;
		}
	}
	'b21: {
		if v110 {
			v119 = v102;
			break 'b21;
		} else {
			v119 = 0u32;
			break 'b21;
		}
	}
	'b24: {
		if v72 {
			v123 = a2;
			break 'b24;
		} else {
			v123 = v72;
			break 'b24;
		}
	}
	'b27: {
		if v123 {
			v125 = (!v95);
			v128 = v125;
			break 'b27;
		} else {
			v128 = v123;
			break 'b27;
		}
	}
	v130 = (((a1.wrapping_add(52u64) as u64)) as *const i32).read_unaligned();
	v131 = (v130 as u32);
	(v133, v134, v135) = (v3, a6, splat(0u32 as u32));
	'l28: loop {
		'b33: {
			v136 = any(&v133);
			if v136 {
				v139 = clt_r(v134, splat(v106 as u32));
				v140 = and_r(v133, v139);
				v141 = any(&v140);
				if v141 {
					'b38: {
						v144 = i831ff346a86fcc2c(cx, fp.wrapping_add(18944), v140, splat64(a0 as u64), v86, v134);
						v145 = cne_r(v144, splat(4294967295u32 as u32));
						v146 = v145;
						v147 = and_r(v140, v146);
						v148 = any(&v147);
						if v148 {
							v151 = fla((fp as u64).wrapping_add(14336), 4);
							v557 = (fp as u64).wrapping_add(14336);
							v152 = i6e533a5bddf57d8c(cx, fp.wrapping_add(18944), v147, splat64(a0 as u64), a1, a2, v144, v557);
							v154 = bsl_r(v147, cne_r(v152, splat((0i64 as i32) as u32)), v145);
							v157 = v154;
							break 'b38;
						} else {
							v157 = v145;
							break 'b38;
						}
					}
					v158 = v157;
					v159 = bic_r(v140, v158);
					v162 = bsl_r(v140, add_r(v135, bsl_r(v159, splat(0u32 as u32), splat(1u32 as u32))), v135);
					if v141 {
						v164 = add_r(v134, splat(a7 as u32));
						(v133, v134, v135) = (v140, v164, v162);
						continue 'l28;
					} else {
						(v167, v168, v169, v170) = (v3, a6, splat(0u32 as u32), v162);
						break 'b33;
					}
				} else {
					(v167, v168, v169, v170) = (v3, a6, splat(0u32 as u32), v135);
					break 'b33;
				}
			} else {
				(v167, v168, v169, v170) = (v3, a6, splat(0u32 as u32), v135);
				break 'b33;
			}
		}
		'l33: loop {
			'b41: {
				v171 = any(&v167);
				if v171 {
					v183 = clt_r(v168, splat(v119 as u32));
					v184 = and_r(v167, v183);
					v185 = any(&v184);
					if v185 {
						'b50: {
							v189 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v190 = fla((fp as u64).wrapping_add(14336), 4);
							v558 = (fp as u64).wrapping_add(14336);
							v191 = i49211b20494d697f(cx, fp.wrapping_add(18944), v184, splat64(a0 as u64), splat64(v96 as u64), splat64(v51 as u64), v189, v168, v558);
							v195 = ceq_r(v191, splat((0i64 as i32) as u32));
							v196 = and_r(v184, v195);
							v197 = bic_r(v184, v196);
							v198 = any(&v197);
							if v198 {
								'b54: {
									if v85 {
										v208 = 1u32;
										break 'b54;
									} else {
										v208 = 0u32;
										break 'b54;
									}
								}
								v210 = bsl_r(v197, add_r(v169, splat(v208 as u32)), v169);
								if v128 {
									v213 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v215 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v216 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
									v217 = i5152c49958a218d0(cx, fp.wrapping_add(18944), v197, a0, v35, v213, v215, v216, splat((0i64 as i32) as u32), 0u64, splat(0u32 as u32), 0u64, splat(0u32 as u32), v131);
									v219 = bsl_r(v197, add_r(v170, v217), v170);
									(v203, v204) = (v210, v219);
									break 'b50;
								} else {
									(v203, v204) = (v210, v170);
									break 'b50;
								}
							} else {
								(v203, v204) = (v169, v170);
								break 'b50;
							}
						}
						if v185 {
							v222 = add_r(v168, splat(a7 as u32));
							(v167, v168, v169, v170) = (v184, v222, v203, v204);
							continue 'l33;
						} else {
							(v173, v174) = (v204, v203);
							break 'b41;
						}
					} else {
						(v173, v174) = (v170, v169);
						break 'b41;
					}
				} else {
					(v173, v174) = (v170, v169);
					break 'b41;
				}
			}
			'b53: {
				v175 = i61bcfa55701745d2(cx, fp.wrapping_add(18944), v3, v173, a6, a7, a8);
				v176 = i61bcfa55701745d2(cx, fp.wrapping_add(18944), v3, v174, a6, a7, a8);
				v178 = ceq_r(a6, splat(0u32 as u32));
				v179 = and_r(v3, v178);
				v180 = any(&v179);
				if v180 {
					'b57: {
						v225 = a9.wrapping_add(0u64);
						if v72 {
							v237 = i2e1f70c4a9369532(cx, fp.wrapping_add(18944), v179, a3, v175);
							v240 = v237;
							break 'b57;
						} else {
							v240 = 4294967295u32;
							break 'b57;
						}
					}
					'b66: {
						(((v225 as u64)) as *mut u32).write_unaligned(v240);
						v242 = a9.wrapping_add(4u64);
						if v85 {
							v244 = i2e1f70c4a9369532(cx, fp.wrapping_add(18944), v179, a5, v176);
							v247 = v244;
							break 'b66;
						} else {
							v247 = 4294967295u32;
							break 'b66;
						}
					}
					(((v242 as u64)) as *mut u32).write_unaligned(v247);
					break 'b53;
				} else {
					break 'b53;
				}
			}
			'b65: {
				v230 = (((a9.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v231 = fla((fp as u64).wrapping_add(14336), 4);
				v233 = (((a9.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				{ let v = splat(v233 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v3, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				if ((0u32 < v106)) {
					(v250, v251, v252) = (0u32, splat(0u32 as u32), splat(0u32 as u32));
					'l64: loop {
						'b71: {
							v253 = add_r(splat(v250 as u32), a6);
							v254 = fla((fp as u64).wrapping_add(15872), 4);
							v559 = (fp as u64).wrapping_add(15872);
							{ let v = splat(4294967295u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v3, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							v257 = clt_r(v253, splat(v106 as u32));
							v258 = and_r(v3, v257);
							v259 = bic_r(v3, v257);
							v260 = any(&v258);
							if v260 {
								v268 = i831ff346a86fcc2c(cx, fp.wrapping_add(18944), v258, splat64(a0 as u64), v86, v253);
								v271 = v268;
								break 'b71;
							} else {
								v271 = splat(v23 as u32);
								break 'b71;
							}
						}
						'b78: {
							v272 = bsl_r(v259, splat(4294967295u32 as u32), v271);
							v274 = cne_r(v272, splat(4294967295u32 as u32));
							v275 = and_r(v3, v274);
							v276 = bic_r(v3, v274);
							v277 = any(&v275);
							if v277 {
								v279 = i6e533a5bddf57d8c(cx, fp.wrapping_add(18944), v275, splat64(a0 as u64), a1, a2, v272, v559);
								v282 = v279;
								break 'b78;
							} else {
								v282 = splat(v29 as u32);
								break 'b78;
							}
						}
						'b86: {
							v283 = bsl_r(v276, splat((0i64 as i32) as u32), v282);
							v284 = fla((fp as u64).wrapping_add(16640), 8);
							v285 = cne_r(v283, splat((0i64 as i32) as u32));
							v286 = v285;
							v287 = bic_r(v3, v286);
							v288 = bsl_r(v287, splat(0u32 as u32), splat(1u32 as u32));
							v289 = fla((fp as u64).wrapping_add(16896), 8);
							ibacf1d2b5ce49682(cx, fp.wrapping_add(18944), v3, v288, a6, a7, a8);
							v291 = fla((fp as u64).wrapping_add(22016), 8);
							cpyb((fp as u64).wrapping_add(16896), (fp as u64).wrapping_add(22016), &v3, 8);
							cpyb((fp as u64).wrapping_add(16640), (fp as u64).wrapping_add(16896), &v3, 8);
							v294 = fla((fp as u64).wrapping_add(17152), 8);
							v298 = and_r(v285, ceq_r(v283, splat(v131 as u32)));
							v299 = bic_r(v3, v298);
							v300 = bsl_r(v299, splat(0u32 as u32), splat(1u32 as u32));
							v301 = fla((fp as u64).wrapping_add(17408), 8);
							ibacf1d2b5ce49682(cx, fp.wrapping_add(18944), v3, v300, a6, a7, a8);
							cpyb((fp as u64).wrapping_add(17408), (fp as u64).wrapping_add(22016), &v3, 8);
							cpyb((fp as u64).wrapping_add(17152), (fp as u64).wrapping_add(17408), &v3, 8);
							v307 = and_r(v285, splat(if ((v230 != 4294967295u32)) { u32::MAX } else { 0 }));
							v308 = and_r(v3, v307);
							v309 = any(&v308);
							if v309 {
								'b90: {
									if v309 {
										v342 = a1.wrapping_add(32u64);
										v343 = (((v342 as u64)) as *const u32).read_unaligned();
										if ((0u32 < v343)) {
											v316 = 0u32;
											'l95: loop {
												v317 = add_r(splat(v230 as u32), v251);
												v318 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
												v319 = add_r(v317, v318);
												v320 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
												v321 = i682bb0f122bca55e(cx, fp.wrapping_add(28672), v308, a0, v320, v272);
												v322 = fla((fp as u64).wrapping_add(25344), 80);
												id9d54fb3f9a63d3e(cx, fp.wrapping_add(28672), v308, a0, v321);
												v324 = fla((fp as u64).wrapping_add(37376), 80);
												cpyb((fp as u64).wrapping_add(25344), (fp as u64).wrapping_add(37376), &v308, 80);
												v326 = i09973015d4c5aecc(cx, fp.wrapping_add(28672), v308, v322, v272, splat(v316 as u32));
												icba0895d6a00802d(cx, fp.wrapping_add(18944), v308, a3, v319, splat(v316 as u32), v326);
												if v309 {
													v349 = v316.wrapping_add(1u32);
													if v309 {
														v352 = (((v342 as u64)) as *const u32).read_unaligned();
														if ((v349 < v352)) {
															v316 = v349;
															continue 'l95;
														} else {
															break 'b90;
														}
													} else {
														break 'b90;
													}
												} else {
													break 'b90;
												}
											}
										} else {
											break 'b90;
										}
									} else {
										break 'b90;
									}
								}
								v329 = add_r(splat(v230 as u32), v251);
								v330 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
								v331 = add_r(v329, v330);
								v333 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v334 = mul_r(splat(4u32 as u32), v331);
								{ let i = words2(v334); stj_u32(v308, v283, |j| ((0u64.wrapping_add((v333 as u64)).wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								ia8b57153808a9988(cx, fp.wrapping_add(20480), v308, a3, v331, v283);
								break 'b86;
							} else {
								break 'b86;
							}
						}
						'b96: {
							v313 = and_r(v3, v298);
							v314 = any(&v313);
							if v314 {
								v358 = ld_u32(((fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
								v359 = add_r(v252, v358);
								v360 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v362 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v363 = i682bb0f122bca55e(cx, fp.wrapping_add(28672), v313, a0, v360, v272);
								v364 = fla((fp as u64).wrapping_add(25344), 80);
								id9d54fb3f9a63d3e(cx, fp.wrapping_add(28672), v313, a0, v363);
								v366 = fla((fp as u64).wrapping_add(37376), 80);
								cpyb((fp as u64).wrapping_add(25344), (fp as u64).wrapping_add(37376), &v313, 80);
								v368 = i09973015d4c5aecc(cx, fp.wrapping_add(28672), v313, v364, v272, splat(v362 as u32));
								v370 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v359));
								{ let i = words2(v370); stj_u64(v313, v368, |j| ((0u64.wrapping_add((a4 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b96;
							} else {
								break 'b96;
							}
						}
						v376 = fla((fp as u64).wrapping_add(16644), 8);
						v377 = ld_u32(((fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
						v378 = add_r(v251, v377);
						v379 = fla((fp as u64).wrapping_add(17156), 8);
						v380 = ld_u32(((fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
						v381 = add_r(v252, v380);
						v382 = any(&v3);
						if v382 {
							v384 = v250.wrapping_add(a7);
							if v382 {
								if ((v384 < v106)) {
									(v250, v251, v252) = (v384, v378, v381);
									continue 'l64;
								} else {
									(v262, v263) = (v378, v381);
									break 'b65;
								}
							} else {
								(v262, v263) = (v378, v381);
								break 'b65;
							}
						} else {
							(v262, v263) = (v378, v381);
							break 'b65;
						}
					}
				} else {
					(v262, v263) = (splat(0u32 as u32), splat(0u32 as u32));
					break 'b65;
				}
			}
			'b73: {
				if ((0u32 < v119)) {
					(v392, v393, v394, v395) = (0u32, splat(0u32 as u32), v262, v263);
					'l72: loop {
						'b79: {
							v396 = fla((fp as u64).wrapping_add(15616), 4);
							v560 = (fp as u64).wrapping_add(15616);
							{ let v: R<4> = splat64((0i64 as i64) as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v3, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v3, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
							v398 = fla((fp as u64).wrapping_add(15872), 4);
							v400 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v402 = i49211b20494d697f(cx, fp.wrapping_add(18944), v3, splat64(a0 as u64), splat64(v96 as u64), splat64(v51 as u64), v400, add_r(splat(v392 as u32), a6), v560);
							{ let v = v402; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v3, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							v404 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v405 = ceq_r(v404, splat((1i64 as i32) as u32));
							v407 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
							v408 = (v407 != 0u32);
							v409 = and_r(v405, splat(1));
							v412 = cne_r(v409, splat(((v408 as i32)) as u32));
							v413 = bic_r(v3, v412);
							v415 = bsl_r(v413, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
							if v128 {
								v424 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v425 = cne_r(v424, splat((0i64 as i32) as u32));
								v428 = v425;
								break 'b79;
							} else {
								v428 = splat(if v128 { u32::MAX } else { 0 });
								break 'b79;
							}
						}
						'b87: {
							v429 = v428;
							v430 = and_r(v3, v429);
							v431 = bic_r(v3, v429);
							v432 = any(&v430);
							if v432 {
								v435 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v437 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v438 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
								v440 = i5152c49958a218d0(cx, fp.wrapping_add(18944), v430, a0, v35, v435, v437, v438, v415, 0u64, splat(0u32 as u32), 0u64, splat(0u32 as u32), v131);
								v443 = v440;
								break 'b87;
							} else {
								v443 = splat(v23 as u32);
								break 'b87;
							}
						}
						'b97: {
							v445 = bsl_r(v431, splat(0u32 as u32), v443);
							v446 = fla((fp as u64).wrapping_add(16640), 8);
							if v85 {
								v448 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v449 = cne_r(v448, splat((0i64 as i32) as u32));
								v452 = v449;
								break 'b97;
							} else {
								v452 = splat(if v85 { u32::MAX } else { 0 });
								break 'b97;
							}
						}
						'b108: {
							v453 = v452;
							v454 = bic_r(v3, v453);
							v455 = bsl_r(v454, splat(0u32 as u32), splat(1u32 as u32));
							v456 = fla((fp as u64).wrapping_add(16896), 8);
							ibacf1d2b5ce49682(cx, fp.wrapping_add(18944), v3, v455, a6, a7, a8);
							v458 = fla((fp as u64).wrapping_add(22016), 8);
							cpyb((fp as u64).wrapping_add(16896), (fp as u64).wrapping_add(22016), &v3, 8);
							cpyb((fp as u64).wrapping_add(16640), (fp as u64).wrapping_add(16896), &v3, 8);
							v461 = fla((fp as u64).wrapping_add(17152), 8);
							v462 = v445;
							v463 = fla((fp as u64).wrapping_add(17408), 8);
							ibacf1d2b5ce49682(cx, fp.wrapping_add(18944), v3, v462, a6, a7, a8);
							cpyb((fp as u64).wrapping_add(17408), (fp as u64).wrapping_add(22016), &v3, 8);
							cpyb((fp as u64).wrapping_add(17152), (fp as u64).wrapping_add(17408), &v3, 8);
							v467 = fla((fp as u64).wrapping_add(17920), 8);
							v468 = v415;
							v471 = ceq_r(v468, splat(v131 as u32));
							v472 = bic_r(v3, v471);
							v473 = bsl_r(v472, splat(0u32 as u32), v462);
							v474 = fla((fp as u64).wrapping_add(18176), 8);
							ibacf1d2b5ce49682(cx, fp.wrapping_add(18944), v3, v473, a6, a7, a8);
							cpyb((fp as u64).wrapping_add(18176), (fp as u64).wrapping_add(22016), &v3, 8);
							cpyb((fp as u64).wrapping_add(17920), (fp as u64).wrapping_add(18176), &v3, 8);
							if v85 {
								v479 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v480 = cne_r(v479, splat((0i64 as i32) as u32));
								v483 = v480;
								break 'b108;
							} else {
								v483 = splat(if v85 { u32::MAX } else { 0 });
								break 'b108;
							}
						}
						'b115: {
							v484 = v483;
							v485 = and_r(v3, v484);
							v486 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v489 = and_r(v483, cne_r(v486, splat(4294967295u32 as u32)));
							v490 = and_r(v3, v489);
							v491 = any(&v490);
							if v491 {
								v493 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v494 = add_r(v493, v393);
								v495 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
								v496 = add_r(v494, v495);
								v497 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
								icba0895d6a00802d(cx, fp.wrapping_add(18944), v490, a5, v496, splat(0u32 as u32), v497);
								v499 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v500 = add_r(v499, v393);
								v501 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
								v502 = add_r(v500, v501);
								v503 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v505 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v506 = mul_r(splat(4u32 as u32), v502);
								{ let i = words2(v506); stj_u32(v490, v503, |j| ((0u64.wrapping_add((v505 as u64)).wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								ia8b57153808a9988(cx, fp.wrapping_add(20480), v490, a5, v502, v503);
								break 'b115;
							} else {
								break 'b115;
							}
						}
						'b120: {
							v516 = cne_r(v462, splat(0u32 as u32));
							v517 = and_r(v3, v516);
							v518 = any(&v517);
							if v518 {
								'b121: {
									v521 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v523 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v524 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
									if ((v230 != 4294967295u32)) {
										v541 = a3;
										break 'b121;
									} else {
										v541 = 0u64;
										break 'b121;
									}
								}
								v542 = add_r(splat(v230 as u32), v394);
								v543 = ld_u32(((fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
								v544 = add_r(v542, v543);
								v545 = ld_u32(((fp as u64).wrapping_add(17920)) as *const u8, iota(0), 8);
								v547 = i5152c49958a218d0(cx, fp.wrapping_add(18944), v517, a0, v35, v521, v523, v524, v468, v541, v544, a4, add_r(v395, v545), v131);
								break 'b120;
							} else {
								break 'b120;
							}
						}
						v528 = fla((fp as u64).wrapping_add(16644), 8);
						v529 = ld_u32(((fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
						v530 = add_r(v393, v529);
						v531 = fla((fp as u64).wrapping_add(17156), 8);
						v532 = ld_u32(((fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
						v533 = add_r(v394, v532);
						v534 = fla((fp as u64).wrapping_add(17924), 8);
						v535 = ld_u32(((fp as u64).wrapping_add(17924)) as *const u8, iota(0), 8);
						v536 = add_r(v395, v535);
						v537 = any(&v3);
						if v537 {
							v549 = v392.wrapping_add(a7);
							if v537 {
								if ((v549 < v119)) {
									(v392, v393, v394, v395) = (v549, v530, v533, v536);
									continue 'l72;
								} else {
									v417 = v536;
									break 'b73;
								}
							} else {
								v417 = v536;
								break 'b73;
							}
						} else {
							v417 = v536;
							break 'b73;
						}
					}
				} else {
					v417 = v263;
					break 'b73;
				}
			}
			v419 = (words2(v417)[first(&v3) & 7] as u32);
			v420 = i6e405eb096d24fd7(cx, fp.wrapping_add(18944), v3, a4, v419, a6, a7, a8);
			return ;
		}
	}
}

/// `merge_places`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if4784b4235413022(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i227c5c02d0ae7e06(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `chains_scan_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if4a9a398ff25a70a(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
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
	let mut v58: u64;
	let mut v60: u64;
	let mut v73: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v114: R<2>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<2>;
	let mut v127: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v136: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(13312);
	i37f034e2b89f9f23(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = i81472c7df5287549(cx, fp.wrapping_add(27136), v52, v58);
				if ((v60 != 0u64)) {
					(((v60.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v73 = 0u32;
					'l13: loop {
						'b18: {
							v79 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v112 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v52, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 2])), splat(if v87 { u32::MAX } else { 0 }));
								v101 = v114;
								break 'b18;
							} else {
								v101 = splat(if v87 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v102 = v101;
							v103 = and_r(v52, v102);
							v104 = any(&v103);
							if v104 {
								v119 = v80.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v120 = (((v119 as u64)) as *const u32).read_unaligned();
								(((v119 as u64)) as *mut u32).write_unaligned(v120.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v125 = bic_r(v52, v102);
							if v104 {
								v127 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v127 as u64) as *mut u8, 176);
								v131 = 1u32;
								break 'b25;
							} else {
								v131 = v39;
								break 'b25;
							}
						}
						v133 = (words2(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v52, v80, v133);
						if v53 {
							v136 = v73.wrapping_add(1u32);
							if v53 {
								if ((v136 < v42)) {
									v73 = v136;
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `wave_source_count_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if4bf46450cba4cf8(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i049bcabc34cee27b(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ch_derived`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if4cb64713f2da520(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v11: R<4>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v26: R<2>;
	let mut v28: R<4>;
	let mut v29: u64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v36: R<2>;
	let mut v39: R<4>;
	let mut v43: R<4>;
	let mut v50: R<2>;
	let mut v51: u32;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v54: bool;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v75: R<4>;
	let mut v76: u64;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v83: R<2>;
	let mut v89: R<4>;
	let mut v93: R<4>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<4>;
	let mut v102: u64;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v118: R<4>;
	let mut v122: R<4>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v125: R<4>;
	let mut v127: R<2>;
	let mut v129: u32;
	'b5: {
		v2 = k;
		v11 = add64(a0, splat64(176u64 as u64));
		v12 = lda_u32(v11, v2);
		v14 = ceq_r(v12, splat(4294967295u32 as u32));
		v15 = and_r(v2, v14);
		v16 = bic_r(v2, v15);
		v17 = any(&v16);
		if v17 {
			'b8: {
				v19 = lda_u32(v11, v16);
				v21 = ceq_r(v19, splat(4294967295u32 as u32));
				v22 = bic_r(v16, v21);
				v23 = any(&v22);
				if v23 {
					'b9: {
						v28 = fla((fp as u64).wrapping_add(14080), 80);
						v29 = (l64(a0)[first(&v22) & 7] as u64);
						v31 = eq64(a0, splat64(v29 as u64));
						v32 = bic_r(v22, v31);
						v33 = any(&v32);
						if v33 {
							i465de5757e52a9a6(cx, fp.wrapping_add(17408), v22, a0, v19);
							v39 = fla((fp as u64).wrapping_add(26112), 80);
							cpyb((fp as u64).wrapping_add(14080), (fp as u64).wrapping_add(26112), &v22, 80);
							break 'b9;
						} else {
							id9d54fb3f9a63d3e(cx, fp.wrapping_add(17408), v22, v29, v19);
							v43 = fla((fp as u64).wrapping_add(26112), 80);
							cpyb((fp as u64).wrapping_add(14080), (fp as u64).wrapping_add(26112), &v22, 80);
							break 'b9;
						}
					}
					v47 = ld_u32(((fp as u64).wrapping_add(14080).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v48 = bsl_r(v22, v47, splat(0u32 as u32));
					v36 = v48;
					break 'b8;
				} else {
					v36 = splat(0u32 as u32);
					break 'b8;
				}
			}
			(v50, v51, v52, v53) = (v16, 0u32, splat(if false { u32::MAX } else { 0 }), v15);
			'l10: loop {
				'b15: {
					v54 = any(&v50);
					if v54 {
						v62 = clt_r(splat(v51 as u32), v36);
						v63 = and_r(v50, v62);
						v64 = any(&v63);
						if v64 {
							'b20: {
								v67 = lda_u32(v11, v63);
								v68 = i759358e59feccf4d(cx, fp.wrapping_add(17920), v63, a0, v67, splat(v51 as u32));
								v69 = cne_r(v68, splat(4294967295u32 as u32));
								v70 = v69;
								v71 = and_r(v63, v70);
								v72 = any(&v71);
								if v72 {
									'b21: {
										v75 = fla((fp as u64).wrapping_add(14592), 80);
										v76 = (l64(a0)[first(&v71) & 7] as u64);
										v78 = eq64(a0, splat64(v76 as u64));
										v79 = bic_r(v71, v78);
										v80 = any(&v79);
										if v80 {
											i465de5757e52a9a6(cx, fp.wrapping_add(17920), v71, a0, v68);
											v89 = fla((fp as u64).wrapping_add(26624), 80);
											cpyb((fp as u64).wrapping_add(14592), (fp as u64).wrapping_add(26624), &v71, 80);
											break 'b21;
										} else {
											id9d54fb3f9a63d3e(cx, fp.wrapping_add(17920), v71, v76, v68);
											v93 = fla((fp as u64).wrapping_add(26624), 80);
											cpyb((fp as u64).wrapping_add(14592), (fp as u64).wrapping_add(26624), &v71, 80);
											break 'b21;
										}
									}
									v96 = i36a619d5bd3d99b0(cx, fp.wrapping_add(17920), v71, a0, v67, v68, v75, splat(v51 as u32));
									v97 = bsl_r(v71, v96, v69);
									v83 = v97;
									break 'b20;
								} else {
									v83 = v69;
									break 'b20;
								}
							}
							'b26: {
								v84 = v83;
								v85 = and_r(v63, v84);
								v86 = any(&v85);
								if v86 {
									'b27: {
										v99 = lda_u32(v11, v85);
										v100 = i759358e59feccf4d(cx, fp.wrapping_add(17920), v85, a0, v99, splat(v51 as u32));
										v101 = fla((fp as u64).wrapping_add(14592), 80);
										v102 = (l64(a0)[first(&v85) & 7] as u64);
										v104 = eq64(a0, splat64(v102 as u64));
										v105 = bic_r(v85, v104);
										v106 = any(&v105);
										if v106 {
											i465de5757e52a9a6(cx, fp.wrapping_add(17920), v85, a0, v100);
											v118 = fla((fp as u64).wrapping_add(26624), 80);
											cpyb((fp as u64).wrapping_add(14592), (fp as u64).wrapping_add(26624), &v85, 80);
											break 'b27;
										} else {
											id9d54fb3f9a63d3e(cx, fp.wrapping_add(17920), v85, v102, v100);
											v122 = fla((fp as u64).wrapping_add(26624), 80);
											cpyb((fp as u64).wrapping_add(14592), (fp as u64).wrapping_add(26624), &v85, 80);
											break 'b27;
										}
									}
									v125 = i09973015d4c5aecc(cx, fp.wrapping_add(17920), v85, v101, splat(v51 as u32), splat(2u32 as u32));
									v127 = bsl_r(v85, eq64(v125, a1), v83);
									v109 = v127;
									break 'b26;
								} else {
									v109 = v83;
									break 'b26;
								}
							}
							v110 = v109;
							v111 = and_r(v63, v110);
							v112 = bsl_r(v111, splat(if true { u32::MAX } else { 0 }), v52);
							v113 = orr_r(v53, v111);
							v114 = bic_r(v63, v113);
							v115 = any(&v114);
							if v115 {
								v129 = v51.wrapping_add(1u32);
								(v50, v51, v52, v53) = (v114, v129, v112, v113);
								continue 'l10;
							} else {
								(v56, v57) = (v113, v112);
								break 'b15;
							}
						} else {
							(v56, v57) = (v53, v52);
							break 'b15;
						}
					} else {
						(v56, v57) = (v53, v52);
						break 'b15;
					}
				}
				v58 = bic_r(v16, v56);
				v59 = bsl_r(v58, splat(if false { u32::MAX } else { 0 }), v57);
				v26 = v59;
				break 'b5;
			}
		} else {
			v26 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v26;
}

/// `rl_col`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if51f6bcb4a72cce8(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	v0 = k;
	v14 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(5u32 as u32))));
	v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v14), 1);
	v19 = cne_r(v17, splat(1u32 as u32));
	v20 = and_r(v0, v19);
	v21 = bic_r(v0, v20);
	v23 = ceq_r(a2, splat(0u32 as u32));
	v24 = bic_r(v21, v23);
	v26 = ceq_r(a2, splat(1u32 as u32));
	v27 = bic_r(v24, v26);
	return bsl_r(v21, bsl_r(v24, bsl_r(v27, splat(4294967295u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), a2);
}

/// `consolidate_ranges`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn if5507747f4003bf8(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	id9716bee6ca6f83e(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}


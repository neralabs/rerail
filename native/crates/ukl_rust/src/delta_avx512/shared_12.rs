//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `k0_pass_clear_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i279bf6110dc6d56c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v11: R<1>;
	let mut v25: u64;
	let mut v26: u32;
	let mut v32: u32;
	let mut v33: u64;
	let mut v35: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v40: u32;
	let mut v43: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v58: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v63: u32;
	let mut v66: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v78: u32;
	let mut v79: u64;
	let mut v81: u32;
	let mut v82: u32;
	let mut v84: u32;
	let mut v86: u32;
	let mut v89: u32;
	let mut v94: u32;
	let mut v95: u32;
	let mut v101: u32;
	let mut v102: u64;
	let mut v104: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v109: u32;
	let mut v112: u32;
	let mut v117: u32;
	let mut v118: u32;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v132: u32;
	let mut v135: u32;
	let mut v140: u32;
	let mut v141: u32;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u32;
	let mut v151: u32;
	let mut v153: u32;
	let mut v155: u32;
	let mut v158: u32;
	let mut v163: u32;
	let mut v164: u32;
	let mut v170: u32;
	let mut v171: u64;
	let mut v173: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v178: u32;
	let mut v181: u32;
	let mut v186: u32;
	let mut v187: u32;
	let mut v193: u32;
	let mut v194: u64;
	let mut v196: u32;
	let mut v197: u32;
	let mut v199: u32;
	let mut v201: u32;
	let mut v204: u32;
	let mut v209: u32;
	let mut v210: u32;
	let mut v216: u32;
	let mut v217: u64;
	let mut v219: u32;
	let mut v220: u32;
	let mut v222: u32;
	let mut v224: u32;
	let mut v227: u32;
	let mut v232: u32;
	'b3: {
		v11 = k;
		v25 = a2.wrapping_add(20u64);
		v26 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v26.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v32 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v33 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v11, a0, v32);
			v35 = (((v33.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v36 = 320u32.wrapping_add(v35);
			v38 = (((v33.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v40 = v36.wrapping_sub(v38).checked_div(4u32).unwrap_or(0);
			v43 = v40;
			break 'b3;
		} else {
			v43 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v43 > 0u32)) {
			v48 = v43;
			break 'b6;
		} else {
			v48 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v49 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v49.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v55 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v56 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v11, a0, v55);
			v58 = (((v56.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v59 = 320u32.wrapping_add(v58);
			v61 = (((v56.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v63 = v59.wrapping_sub(v61).checked_div(4u32).unwrap_or(0);
			v66 = v63;
			break 'b9;
		} else {
			v66 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v66 > v48)) {
			v71 = v66;
			break 'b12;
		} else {
			v71 = v48;
			break 'b12;
		}
	}
	'b15: {
		v72 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v72.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
			v78 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v79 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v11, a0, v78);
			v81 = (((v79.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v82 = 320u32.wrapping_add(v81);
			v84 = (((v79.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v86 = v82.wrapping_sub(v84).checked_div(4u32).unwrap_or(0);
			v89 = v86;
			break 'b15;
		} else {
			v89 = 0u32;
			break 'b15;
		}
	}
	'b18: {
		if ((v89 > v71)) {
			v94 = v89;
			break 'b18;
		} else {
			v94 = v71;
			break 'b18;
		}
	}
	'b21: {
		v95 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v95.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
			v101 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v102 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v11, a0, v101);
			v104 = (((v102.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v105 = 320u32.wrapping_add(v104);
			v107 = (((v102.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v109 = v105.wrapping_sub(v107).checked_div(4u32).unwrap_or(0);
			v112 = v109;
			break 'b21;
		} else {
			v112 = 0u32;
			break 'b21;
		}
	}
	'b24: {
		if ((v112 > v94)) {
			v117 = v112;
			break 'b24;
		} else {
			v117 = v94;
			break 'b24;
		}
	}
	'b27: {
		v118 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v118.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
			v124 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			v125 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v11, a0, v124);
			v127 = (((v125.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v128 = 320u32.wrapping_add(v127);
			v130 = (((v125.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v132 = v128.wrapping_sub(v130).checked_div(4u32).unwrap_or(0);
			v135 = v132;
			break 'b27;
		} else {
			v135 = 0u32;
			break 'b27;
		}
	}
	'b30: {
		if ((v135 > v117)) {
			v140 = v135;
			break 'b30;
		} else {
			v140 = v117;
			break 'b30;
		}
	}
	'b33: {
		v141 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v141.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
			v147 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v148 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v11, a0, v147);
			v150 = (((v148.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v151 = 320u32.wrapping_add(v150);
			v153 = (((v148.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v155 = v151.wrapping_sub(v153).checked_div(4u32).unwrap_or(0);
			v158 = v155;
			break 'b33;
		} else {
			v158 = 0u32;
			break 'b33;
		}
	}
	'b36: {
		if ((v158 > v140)) {
			v163 = v158;
			break 'b36;
		} else {
			v163 = v140;
			break 'b36;
		}
	}
	'b39: {
		v164 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v164.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
			v170 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v171 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v11, a0, v170);
			v173 = (((v171.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v174 = 320u32.wrapping_add(v173);
			v176 = (((v171.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v178 = v174.wrapping_sub(v176).checked_div(4u32).unwrap_or(0);
			v181 = v178;
			break 'b39;
		} else {
			v181 = 0u32;
			break 'b39;
		}
	}
	'b42: {
		if ((v181 > v163)) {
			v186 = v181;
			break 'b42;
		} else {
			v186 = v163;
			break 'b42;
		}
	}
	'b45: {
		v187 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v187.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
			v193 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v194 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v11, a0, v193);
			v196 = (((v194.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v197 = 320u32.wrapping_add(v196);
			v199 = (((v194.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v201 = v197.wrapping_sub(v199).checked_div(4u32).unwrap_or(0);
			v204 = v201;
			break 'b45;
		} else {
			v204 = 0u32;
			break 'b45;
		}
	}
	'b48: {
		if ((v204 > v186)) {
			v209 = v204;
			break 'b48;
		} else {
			v209 = v186;
			break 'b48;
		}
	}
	'b51: {
		v210 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v210.wrapping_shr(8u32 as u32) & 1u32)) != 0u32)) {
			v216 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v217 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v11, a0, v216);
			v219 = (((v217.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v220 = 320u32.wrapping_add(v219);
			v222 = (((v217.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v224 = v220.wrapping_sub(v222).checked_div(4u32).unwrap_or(0);
			v227 = v224;
			break 'b51;
		} else {
			v227 = 0u32;
			break 'b51;
		}
	}
	'b54: {
		if ((v227 > v209)) {
			v232 = v227;
			break 'b54;
		} else {
			v232 = v209;
			break 'b54;
		}
	}
	return v232;
}

/// `clif_f16_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i27a46979527d0e42(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v42: R<1>;
	let mut v40: R<1>;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0) & 15] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0) & 15] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v0) & 15] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v0, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v24 = i73165e4593f85ce7(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
			v25 = icbed0f58bb9da7e9(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
			v27 = clt_r(v25, v24);
			v28 = bic_r(v0, v27);
			v29 = bsl_r(v28, v25, v24);
			v34 = lda_u32(add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v36 = clt_r(v29, v34);
			v37 = bic_r(v0, v36);
			v38 = bsl_r(v37, v34, v29);
			v42 = v38;
			break 'b3;
		} else {
			v40 = i337948620f40b1ba(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, v17, a3);
			v42 = v40;
			break 'b3;
		}
	}
	return v42;
}

/// `probe_open`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i27e92a67f21a1e06(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v13: R<1>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v49: u64;
	let mut v53: u64;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v57: u64;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v61: u64;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v65: u64;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: u64;
	let mut v73: u32;
	let mut v74: bool;
	let mut v77: u32;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: u32;
	let mut v100: R<1>;
	let mut v104: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v107: u64;
	let mut v108: u64;
	let mut v170: u32;
	let mut v171: bool;
	let mut v115: R<2>;
	let mut v116: u64;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v178: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v139: u64;
	let mut v141: R<2>;
	let mut v150: R<2>;
	let mut v151: i64;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v183: u32;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v200: u32;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v212: u32;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<2>;
	let mut v217: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v232: u64;
	let mut v239: R<1>;
	let mut v242: R<1>;
	let mut v255: bool;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: u32;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: bool;
	let mut v257: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: u32;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<2>;
	let mut v287: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v258: R<1>;
	let mut v259: bool;
	let mut v295: R<2>;
	let mut v297: u64;
	let mut v301: R<2>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: bool;
	let mut v308: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: R<1>;
	let mut v519: bool;
	let mut v312: R<2>;
	let mut v313: i64;
	let mut v314: R<2>;
	let mut v315: u64;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: bool;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v323: R<2>;
	let mut v327: R<2>;
	let mut v348: R<2>;
	let mut v350: R<2>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<2>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v360: R<1>;
	let mut v529: bool;
	let mut v332: u64;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v337: R<2>;
	let mut v341: R<1>;
	let mut v343: R<2>;
	let mut v344: R<1>;
	let mut v346: R<1>;
	let mut v367: bool;
	let mut v361: R<1>;
	let mut v362: bool;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: bool;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: bool;
	let mut v511: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v375: u32;
	let mut v376: R<2>;
	let mut v378: R<1>;
	let mut v380: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: u32;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: u32;
	let mut v400: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: bool;
	let mut v417: u32;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: bool;
	let mut v408: R<1>;
	let mut v425: R<2>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v432: u64;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: bool;
	let mut v409: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: bool;
	let mut v445: R<1>;
	let mut v448: R<1>;
	let mut v449: bool;
	let mut v452: R<1>;
	let mut v458: R<1>;
	let mut v461: R<1>;
	let mut v453: R<1>;
	let mut v454: bool;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: bool;
	let mut v507: R<1>;
	let mut v491: u32;
	let mut v475: R<2>;
	let mut v468: R<2>;
	let mut v469: u32;
	let mut v476: R<2>;
	let mut v477: u32;
	let mut v478: R<2>;
	let mut v485: u32;
	let mut v489: R<1>;
	let mut v470: R<2>;
	let mut v471: i64;
	let mut v473: R<2>;
	let mut v497: u32;
	let mut v500: u32;
	'b3: {
		v13 = k;
		v43 = fla((cx.fp as u64).wrapping_add(512), 80);
		v44 = fla((cx.fp as u64).wrapping_add(3072), 80);
		ic39a098b853ecdfa(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v13, a0, a1);
		v46 = fla((cx.fp as u64).wrapping_add(17408), 80);
		cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(17408), &v13, 80);
		cpyb((cx.fp as u64).wrapping_add(512), (cx.fp as u64).wrapping_add(3072), &v13, 80);
		v49 = a0.wrapping_add(184u64);
		{ let f = at((cx.fp as u64).wrapping_add(512), iota(0), 80); core::ptr::copy(f[first(&v13) & 15] as *const u8, (v49 as u64) as *mut u8, 80); }
		(((a0.wrapping_add(312u64) as u64)) as *mut u32).write_unaligned(a1);
		v53 = a0.wrapping_add(316u64);
		v54 = fla((cx.fp as u64).wrapping_add(564), 80);
		v55 = ld_u32(((cx.fp as u64).wrapping_add(564)) as *const u8, iota(0), 80);
		(((v53 as u64)) as *mut u32).write_unaligned((words1(v55)[last(&v13)] as u32));
		v57 = a0.wrapping_add(328u64);
		v58 = fla((cx.fp as u64).wrapping_add(556), 80);
		v59 = ld_u32(((cx.fp as u64).wrapping_add(556)) as *const u8, iota(0), 80);
		(((v57 as u64)) as *mut u32).write_unaligned((words1(v59)[last(&v13)] as u32));
		v61 = a0.wrapping_add(332u64);
		v62 = fla((cx.fp as u64).wrapping_add(560), 80);
		v63 = ld_u32(((cx.fp as u64).wrapping_add(560)) as *const u8, iota(0), 80);
		(((v61 as u64)) as *mut u32).write_unaligned((words1(v63)[last(&v13)] as u32));
		v65 = a0.wrapping_add(320u64);
		(((v65 as u64)) as *mut u32).write_unaligned(2u32);
		v67 = ld_u32(((cx.fp as u64).wrapping_add(560)) as *const u8, iota(0), 80);
		v68 = ld_u32(((cx.fp as u64).wrapping_add(556)) as *const u8, iota(0), 80);
		v69 = ceq_r(v67, v68);
		v70 = v69;
		v71 = bic_r(v13, v70);
		v72 = a0.wrapping_add(304u64);
		v73 = (((base_on(&v71, (v72 as u64)) as u64)) as *const u32).read_unaligned();
		v74 = (v73 == 0u32);
		if v74 {
			v77 = (((base_on(&v71, (a0.wrapping_add(352u64) as u64)) as u64)) as *const u32).read_unaligned();
			v79 = bsl_r(v71, splat(if ((v77 == 4294967295u32)) { u32::MAX } else { 0 }), splat(if v74 { u32::MAX } else { 0 }));
			v82 = v79;
			break 'b3;
		} else {
			v82 = splat(if v74 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	v84 = orr_r(v69, v82);
	v85 = and_r(v13, v84);
	v86 = bic_r(v13, v85);
	v87 = any(&v86);
	if v87 {
		'b10: {
			v89 = fla((cx.fp as u64).wrapping_add(576), 80);
			v90 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(576)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
			v91 = v90;
			v92 = and_r(v86, v91);
			v93 = any(&v92);
			if v93 {
				v96 = (((v72 as u64)) as *const u32).read_unaligned();
				if ((v96 == 0u32)) {
					v104 = orr_r(v85, v92);
					v100 = v104;
					break 'b10;
				} else {
					if v93 {
						'b19: {
							v107 = a0.wrapping_add(280u64);
							v108 = (((v107 as u64)) as *const u64).read_unaligned();
							if ((((((v108.wrapping_shr(0u64 as u32) as u32)) & 15u32)) < 16u32)) {
								v115 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
								v116 = (((v107 as u64)) as *const u64).read_unaligned();
								v124 = lda_u64(add64(v115, splat64(((648u32.wrapping_add(8u32.wrapping_mul(((((v116.wrapping_shr(0u64 as u32) as u32)) & 15u32)))) as u64)) as u64)), v92);
								v127 = v124;
								break 'b19;
							} else {
								v127 = splat64(0u64 as u64);
								break 'b19;
							}
						}
						v129 = eq64(v127, splat64(0u64 as u64));
						v130 = and_r(v92, v129);
						v131 = orr_r(v85, v130);
						v132 = bic_r(v92, v131);
						v133 = any(&v132);
						if v133 {
							v135 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
							v137 = lda_u32(add64(v135, splat64(632u64 as u64)), v132);
							(((v65 as u64)) as *mut u32).write_unaligned(3u32);
							v139 = a0.wrapping_add(344u64);
							v141 = v127;
							(((v139 as u64)) as *mut u64).write_unaligned((l64(mul64(shr64(add64(add64(v141, mul64(splat64(4u64 as u64), add64(cat_w(v137, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)))[last(&v132)] as u64));
							v150 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
							v151 = i353b3e71095f28a5(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v132, a0, 0u32);
							v164 = lda_u32(add64(v150, add64(v127, cat_w(mul_r(splat(4u32 as u32), and_r(splat(((((((((((v151 as u64)) as i64)) as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) as u32), v137)), R([vdupq_n_u32(0); 1])))), v132);
							(((v57 as u64)) as *mut u32).write_unaligned((words1(v164)[last(&v132)] as u32));
							(((v61 as u64)) as *mut u32).write_unaligned(0u32);
							v167 = orr_r(v131, v132);
							v100 = v167;
							break 'b10;
						} else {
							v100 = v131;
							break 'b10;
						}
					} else {
						v100 = v85;
						break 'b10;
					}
				}
			} else {
				v100 = v85;
				break 'b10;
			}
		}
		v101 = bic_r(v86, v100);
		v102 = any(&v101);
		if v102 {
			'b20: {
				v170 = (((v72 as u64)) as *const u32).read_unaligned();
				v171 = (v170 != 0u32);
				if v171 {
					v174 = i4461937bb1bc0c84(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v101, a0, a1);
					v175 = ceq_r(v174, R([vdupq_n_u32(0); 1]));
					v178 = v175;
					break 'b20;
				} else {
					v178 = splat(if v171 { u32::MAX } else { 0 });
					break 'b20;
				}
			}
			'b25: {
				v179 = v178;
				v180 = and_r(v101, v179);
				v181 = any(&v180);
				if v181 {
					v183 = (((v57 as u64)) as *const u32).read_unaligned();
					(((v61 as u64)) as *mut u32).write_unaligned(v183);
					v185 = orr_r(v100, v180);
					v188 = v185;
					break 'b25;
				} else {
					v188 = v100;
					break 'b25;
				}
			}
			v189 = bic_r(v101, v188);
			v190 = any(&v189);
			if v190 {
				v192 = i636b15ed0b3b9863(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v189, splat64(a0 as u64), v43);
				v193 = v192;
				v194 = and_r(v189, v193);
				v195 = orr_r(v188, v194);
				v196 = bic_r(v189, v195);
				v197 = any(&v196);
				if v197 {
					v200 = (((v72 as u64)) as *const u32).read_unaligned();
					if ((v200 == 0u32)) {
						return ;
					} else {
						if v197 {
							(v208, v209) = (v196, splat(0u32 as u32));
							'l34: loop {
								'b39: {
									v210 = any(&v208);
									if v210 {
										'b40: {
											v212 = (((v72 as u64)) as *const u32).read_unaligned();
											v213 = clt_r(v209, splat(v212 as u32));
											v214 = v213;
											v215 = and_r(v208, v214);
											v216 = fla((cx.fp as u64).wrapping_add(568), 80);
											v217 = ld_u32(((cx.fp as u64).wrapping_add(568)) as *const u8, iota(0), 80);
											v219 = and_r(v213, clt_r(v209, v217));
											v220 = v219;
											v221 = and_r(v208, v220);
											v222 = any(&v221);
											if v222 {
												v225 = fla((cx.fp as u64).wrapping_add(536), 80);
												v226 = ld_u64(((cx.fp as u64).wrapping_add(536)) as *const u8, iota(0), 80);
												v229 = lda_u8(add64(v226, cat_w(v209, R([vdupq_n_u32(0); 1]))), v221);
												v230 = v229;
												v232 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
												v239 = bsl_r(v221, ceq_r(v230, and_r((lo::<1, 2>(shrv64(splat64(v232 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v209), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v219);
												v242 = v239;
												break 'b40;
											} else {
												v242 = v219;
												break 'b40;
											}
										}
										v243 = v242;
										v244 = and_r(v208, v243);
										v245 = any(&v244);
										if v245 {
											v248 = bsl_r(v244, add_r(v209, splat(1u32 as u32)), v209);
											v249 = bic_r(v244, v195);
											(v208, v209) = (v249, v248);
											continue 'l34;
										} else {
											(v252, v253, v254) = (v196, splat(0u32 as u32), v195);
											break 'b39;
										}
									} else {
										(v252, v253, v254) = (v196, splat(0u32 as u32), v195);
										break 'b39;
									}
								}
								'l39: loop {
									'b47: {
										v255 = any(&v252);
										if v255 {
											v261 = clt_r(v253, splat(2u32 as u32));
											v262 = v261;
											v263 = and_r(v252, v262);
											v264 = (((base_on(&v263, (v72 as u64)) as u64)) as *const u32).read_unaligned();
											v267 = and_r(v261, clt_r(v209, splat(v264 as u32)));
											v268 = and_r(v252, v267);
											v269 = any(&v268);
											if v269 {
												'b54: {
													v272 = ceq_r(v253, splat(1u32 as u32));
													v273 = v272;
													v274 = and_r(v268, v273);
													v275 = (((base_on(&v274, (v72 as u64)) as u64)) as *const u32).read_unaligned();
													v277 = and_r(v272, splat(if ((v275 == 1u32)) { u32::MAX } else { 0 }));
													v278 = v277;
													v279 = and_r(v268, v278);
													v280 = fla((cx.fp as u64).wrapping_add(544), 80);
													v281 = ld_u64(((cx.fp as u64).wrapping_add(544)) as *const u8, iota(0), 80);
													v283 = and_r(v277, ne64(v281, splat64(0u64 as u64)));
													v284 = v283;
													v285 = and_r(v268, v284);
													v286 = fla((cx.fp as u64).wrapping_add(552), 80);
													v287 = ld_u32(((cx.fp as u64).wrapping_add(552)) as *const u8, iota(0), 80);
													v290 = and_r(v283, cne_r(v287, splat(2u32 as u32)));
													v291 = and_r(v268, v290);
													v292 = any(&v291);
													if v292 {
														v295 = ld_u64(((cx.fp as u64).wrapping_add(544)) as *const u8, iota(0), 80);
														v297 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
														v301 = ie0d73d43b57738e4(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v291, v295, splat(((((v297.wrapping_shr(0u64 as u32) as u32)) & 15u32)) as u32));
														v303 = ne64(v301, splat64(0u64 as u64));
														v304 = and_r(v291, v303);
														v305 = any(&v304);
														if v305 {
															'b62: {
																v312 = fla((cx.fp as u64).wrapping_add(6400), 8);
																v313 = i353b3e71095f28a5(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v304, a0, 0u32);
																v314 = fla((cx.fp as u64).wrapping_add(6656), 8);
																v315 = (l64(v301)[first(&v304) & 15] as u64);
																v317 = eq64(v301, splat64(v315 as u64));
																v318 = bic_r(v304, v317);
																v319 = any(&v318);
																if v319 {
																	ie564ac4fb69f97a8(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v304, v301, splat64(v313 as u64));
																	v323 = fla((cx.fp as u64).wrapping_add(10240), 8);
																	cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(10240), &v304, 8);
																	break 'b62;
																} else {
																	ib82ce47e77774709(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v304, v315, v313);
																	v327 = fla((cx.fp as u64).wrapping_add(10240), 8);
																	cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(10240), &v304, 8);
																	break 'b62;
																}
															}
															cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(6656), &v304, 8);
															(((v65 as u64)) as *mut u32).write_unaligned(5u32);
															v332 = a0.wrapping_add(340u64);
															v334 = add64(v301, splat64(136u64 as u64));
															v335 = ld_u64(((cx.fp as u64).wrapping_add(544)) as *const u8, iota(0), 80);
															v337 = sub64(v334, v335);
															(((v332 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(({ let w0 = l64(v337); let w1 = l64(splat64((1i64 as i64) as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)) / ((w1[j] as i64))) as u64))) }))))[last(&v304)] as u32));
															v341 = ld_u32(((cx.fp as u64).wrapping_add(6400)) as *const u8, iota(0), 8);
															(((v57 as u64)) as *mut u32).write_unaligned((words1(v341)[last(&v304)] as u32));
															v343 = fla((cx.fp as u64).wrapping_add(6404), 8);
															v344 = ld_u32(((cx.fp as u64).wrapping_add(6404)) as *const u8, iota(0), 8);
															(((v61 as u64)) as *mut u32).write_unaligned((words1(v344)[last(&v304)] as u32));
															v346 = orr_r(v254, v304);
															v308 = v346;
															break 'b54;
														} else {
															v308 = v254;
															break 'b54;
														}
													} else {
														v308 = v254;
														break 'b54;
													}
												}
												'b64: {
													v309 = bic_r(v268, v308);
													v310 = any(&v309);
													if v310 {
														v348 = fla((cx.fp as u64).wrapping_add(8704), 80);
														cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(512), &v309, 80);
														v350 = fla((cx.fp as u64).wrapping_add(8768), 80);
														v351 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(8768)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
														v352 = v351;
														v353 = bic_r(v309, v352);
														v354 = ld_u64(((cx.fp as u64).wrapping_add(8704)) as *const u8, iota(0), 80);
														v356 = lda_u32(add64(v354, splat64(36u64 as u64)), v353);
														v357 = bsl_r(v353, v356, splat(0u32 as u32));
														(v364, v365, v366) = (v309, splat(0u32 as u32), v308);
														'l63: loop {
															v367 = any(&v364);
															if v367 {
																v370 = clt_r(v365, v357);
																v371 = and_r(v364, v370);
																v372 = any(&v371);
																if v372 {
																	v375 = (words1(v365)[first(&v371) & 15] as u32);
																	v376 = i6b94e8ae66fa8f3c(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v371, v43, v375);
																	v378 = lda_u32(add64(v376, splat64(0u64 as u64)), v371);
																	v380 = lda_u32(add64(v376, splat64(4u64 as u64)), v371);
																	v382 = ceq_r(v253, splat(0u32 as u32));
																	v383 = and_r(v371, v382);
																	v384 = bic_r(v371, v382);
																	v385 = ceq_r(v380, splat(2u32 as u32));
																	v386 = v385;
																	v387 = and_r(v383, v386);
																	v388 = (((base_on(&v387, (v72 as u64)) as u64)) as *const u32).read_unaligned();
																	v391 = and_r(and_r(v385, cge_r(v378, splat(v388 as u32))), splat(1));
																	v392 = ceq_r(v380, splat(0u32 as u32));
																	v393 = v392;
																	v394 = and_r(v384, v393);
																	v395 = (((base_on(&v394, (v72 as u64)) as u64)) as *const u32).read_unaligned();
																	v400 = cne_r(bsl_r(v384, and_r(and_r(v392, ceq_r(v378, splat(v395 as u32))), splat(1)), v391), R([vdupq_n_u32(0); 1]));
																	(v403, v404, v405) = (v371, splat(0u32 as u32), v400);
																	'l76: loop {
																		'b81: {
																			v406 = any(&v403);
																			if v406 {
																				v417 = (((v72 as u64)) as *const u32).read_unaligned();
																				v420 = and_r(clt_r(v404, splat(v417 as u32)), v405);
																				v421 = and_r(v403, v420);
																				v422 = any(&v421);
																				if v422 {
																					v425 = add64(v376, splat64(8u64 as u64));
																					v429 = lda_u16(add64(v425, cat_w(mul_r(splat(2u32 as u32), v404), R([vdupq_n_u32(0); 1]))), v421);
																					v430 = v429;
																					v432 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																					v439 = bsl_r(v421, ceq_r(v430, and_r((lo::<1, 2>(shrv64(splat64(v432 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v404), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v405);
																					v440 = bic_r(v421, v366);
																					v441 = any(&v440);
																					if v441 {
																						v445 = bsl_r(v440, add_r(v404, splat(1u32 as u32)), v404);
																						(v403, v404, v405) = (v440, v445, v439);
																						continue 'l76;
																					} else {
																						v408 = v439;
																						break 'b81;
																					}
																				} else {
																					v408 = v405;
																					break 'b81;
																				}
																			} else {
																				v408 = v405;
																				break 'b81;
																			}
																		}
																		'b88: {
																			v409 = bic_r(v371, v366);
																			v411 = ceq_r(v408, R([vdupq_n_u32(0); 1]));
																			v412 = and_r(v409, v411);
																			v413 = bic_r(v409, v412);
																			v414 = bic_r(v413, v366);
																			v415 = any(&v414);
																			if v415 {
																				'b89: {
																					v448 = and_r(v414, v382);
																					v449 = any(&v448);
																					if v449 {
																						(((v65 as u64)) as *mut u32).write_unaligned(4u32);
																						i523fbc6dd85233b7(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v448, splat64(a0 as u64), v376);
																						v458 = orr_r(v366, v448);
																						v461 = v458;
																						break 'b89;
																					} else {
																						v461 = v366;
																						break 'b89;
																					}
																				}
																				v462 = bic_r(v414, v412);
																				v463 = bic_r(v462, v461);
																				v464 = any(&v463);
																				if v464 {
																					'b98: {
																						if v464 {
																							v491 = (((v72 as u64)) as *const u32).read_unaligned();
																							if ((0u32 < v491)) {
																								(v468, v469) = (splat64(2611923443488327891u64 as u64), 0u32);
																								'l99: loop {
																									v470 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
																									v471 = i353b3e71095f28a5(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v463, a0, v469);
																									v473 = i2748db4f2d84bf73(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v463, v470, 0u32, v468, splat64(((v471 as u64)) as u64));
																									if v464 {
																										v497 = v469.wrapping_add(1u32);
																										if v464 {
																											v500 = (((v72 as u64)) as *const u32).read_unaligned();
																											if ((v497 < v500)) {
																												(v468, v469) = (v473, v497);
																												continue 'l99;
																											} else {
																												v475 = v473;
																												break 'b98;
																											}
																										} else {
																											v475 = v473;
																											break 'b98;
																										}
																									} else {
																										v475 = v473;
																										break 'b98;
																									}
																								}
																							} else {
																								v475 = splat64(2611923443488327891u64 as u64);
																								break 'b98;
																							}
																						} else {
																							v475 = splat64(2611923443488327891u64 as u64);
																							break 'b98;
																						}
																					}
																					v476 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
																					v477 = (words1(v365)[first(&v463) & 15] as u32);
																					v478 = i7d51b1de771b419d(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v463, v476, 0u32, v477, v475);
																					(((v65 as u64)) as *mut u32).write_unaligned(1u32);
																					(((a0.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned((words1(v365)[last(&v463)] as u32));
																					(((v57 as u64)) as *mut u32).write_unaligned((words1((lo::<1, 2>(shr64(v478, (32u64 as u32) % 64))))[last(&v463)] as u32));
																					v485 = (((v57 as u64)) as *const u32).read_unaligned();
																					(((v61 as u64)) as *mut u32).write_unaligned((words1(add_r(splat(v485 as u32), (lo::<1, 2>(v478))))[last(&v463)] as u32));
																					v489 = orr_r(v461, v463);
																					v452 = v489;
																					break 'b88;
																				} else {
																					v452 = v461;
																					break 'b88;
																				}
																			} else {
																				v452 = v366;
																				break 'b88;
																			}
																		}
																		v453 = bic_r(v371, v452);
																		v454 = any(&v453);
																		if v454 {
																			v507 = bsl_r(v453, add_r(v365, splat(1u32 as u32)), v365);
																			(v364, v365, v366) = (v453, v507, v452);
																			continue 'l63;
																		} else {
																			v360 = v452;
																			break 'b64;
																		}
																	}
																} else {
																	v360 = v366;
																	break 'b64;
																}
															} else {
																v360 = v366;
																break 'b64;
															}
														}
													} else {
														v360 = v308;
														break 'b64;
													}
												}
												v361 = bic_r(v268, v360);
												v362 = any(&v361);
												if v362 {
													v511 = bsl_r(v361, add_r(v253, splat(1u32 as u32)), v253);
													(v252, v253, v254) = (v361, v511, v360);
													continue 'l39;
												} else {
													v257 = v360;
													break 'b47;
												}
											} else {
												v257 = v254;
												break 'b47;
											}
										} else {
											v257 = v254;
											break 'b47;
										}
									}
									v258 = bic_r(v196, v257);
									v259 = any(&v258);
									if v259 {
										v515 = ceq_r(v209, splat(0u32 as u32));
										v516 = and_r(v258, v515);
										v517 = orr_r(v257, v516);
										v518 = bic_r(v258, v517);
										v519 = any(&v518);
										if v519 {
											v522 = ld_u32(((cx.fp as u64).wrapping_add(556)) as *const u8, iota(0), 80);
											v523 = ld_u32(((cx.fp as u64).wrapping_add(560)) as *const u8, iota(0), 80);
											(v526, v527, v528) = (v518, v522, v523);
											'l61: loop {
												'b73: {
													v529 = any(&v526);
													if v529 {
														v537 = clt_r(v527, v528);
														v538 = and_r(v526, v537);
														v539 = any(&v538);
														if v539 {
															v543 = R(core::array::from_fn(|r| vshlq_u32(add_r(v527, v528).0[r], vdupq_n_s32(-1))));
															v544 = i404345e4380a15a0(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v538, splat64(a0 as u64), v43, v543, v209);
															v546 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v544.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
															v547 = and_r(v538, v546);
															v548 = bic_r(v538, v546);
															v550 = bsl_r(v547, add_r(v543, splat(1u32 as u32)), v527);
															v551 = bsl_r(v548, v543, v528);
															v552 = bic_r(v538, v517);
															(v526, v527, v528) = (v552, v550, v551);
															continue 'l61;
														} else {
															break 'b73;
														}
													} else {
														break 'b73;
													}
												}
												(((v65 as u64)) as *mut u32).write_unaligned(0u32);
												(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned((words1(v209)[last(&v518)] as u32));
												(((v57 as u64)) as *mut u32).write_unaligned((words1(v527)[last(&v518)] as u32));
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
	} else {
		return ;
	}
}

/// `k0_pass_clear_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i27f45814857cf92b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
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
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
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
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = i279bf6110dc6d56c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_pscan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i27fa624ad6fd9c5e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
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
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: R<1>;
	let mut v145: R<1>;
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
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = i0983f03d0b234559(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = splat(v43 as u32);
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), v145))[first(&v60) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_proposed`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2804c5b92da27788(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u64, a4: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v22: u32;
	let mut v24: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: u64;
	let mut v44: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v54: u32;
	let mut v61: u32;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v70: R<1>;
	let mut v74: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v113: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v114: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v132: R<1>;
	let mut v139: R<1>;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v145: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: R<1>;
	let mut v161: R<1>;
	let mut v162: R<2>;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v171: R<1>;
	let mut v172: R<1>;
	'b5: {
		v2 = k;
		v22 = 0u32;
		v24 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v26 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v31 = add_r(a2, splat(4u32 as u32));
		v34 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v2, v31), 1);
		v35 = i62f59a8eab5620f6(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v2, v24, v34);
		v36 = add_r(a2, splat(12u32 as u32));
		v39 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v2, v36), 1);
		v41 = and_r(R(core::array::from_fn(|r| vshlq_u32(v39.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
		v42 = fla((cx.fp as u64).wrapping_add(10752), 280);
		v43 = a0.wrapping_add(208u64);
		v44 = add_r(a1, splat(24u32 as u32));
		v46 = add64(splat64(v26 as u64), cat_w(v44, R([vdupq_n_u32(0); 1])));
		v47 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v2, v44), 1);
		v48 = fla((cx.fp as u64).wrapping_add(19712), 280);
		i20bdd2871cb2080f(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v2, a0, v26, v24, v28, v30, v43, v47, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
		v50 = fla((cx.fp as u64).wrapping_add(81920), 280);
		cpyb((cx.fp as u64).wrapping_add(19712), (cx.fp as u64).wrapping_add(81920), &v2, 280);
		cpyb((cx.fp as u64).wrapping_add(10752), (cx.fp as u64).wrapping_add(19712), &v2, 280);
		v54 = (((v28.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v61 = (((v28.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v54.wrapping_mul(v30).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v63 = i84011b0a27b8c39a(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v2, v42, v35, v41, splat(((v61 as i32)) as u32));
		v65 = ceq_r(v63, splat(4294967295u32 as u32));
		v66 = and_r(v2, v65);
		v67 = bic_r(v2, v66);
		v68 = any(&v67);
		if v68 {
			v70 = ceq_r(v41, splat(4u32 as u32));
			v74 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v35), splat(2u32 as u32))));
			v77 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v67, v74), 1);
			v80 = and_r(v70, ceq_r(v77, splat(4294967295u32 as u32)));
			v81 = and_r(v67, v80);
			v82 = orr_r(v66, v81);
			v83 = bic_r(v67, v82);
			v84 = any(&v83);
			if v84 {
				'b8: {
					v89 = v70;
					v90 = and_r(v83, v89);
					v91 = bic_r(v83, v89);
					v92 = any(&v90);
					if v92 {
						v95 = ie455c75107f9554f(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v90, a0, v77);
						v98 = v95;
						break 'b8;
					} else {
						v98 = splat(v22 as u32);
						break 'b8;
					}
				}
				v99 = bsl_r(v91, splat(0u32 as u32), v98);
				v100 = fla((cx.fp as u64).wrapping_add(29696), 368);
				v101 = fla((cx.fp as u64).wrapping_add(41472), 368);
				ib83062f41fe6533f(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v83, v42, a2, v35, v63);
				v103 = fla((cx.fp as u64).wrapping_add(97792), 368);
				cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(97792), &v83, 368);
				cpyb((cx.fp as u64).wrapping_add(29696), (cx.fp as u64).wrapping_add(41472), &v83, 368);
				v106 = i0dc43cf5463cfc0c(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v83, v100);
				(v108, v109, v110) = (v83, v106, splat(0u32 as u32));
				'l9: loop {
					'b14: {
						v111 = any(&v108);
						if v111 {
							v117 = cne_r(v109, splat(4294967295u32 as u32));
							v118 = and_r(v108, v117);
							v119 = any(&v118);
							if v119 {
								'b19: {
									v122 = and_r(v118, v89);
									v123 = any(&v122);
									if v123 {
										'b20: {
											v126 = cge_r(v109, v99);
											v127 = v126;
											v128 = bic_r(v122, v127);
											v129 = any(&v128);
											if v129 {
												v139 = i69198699c40bf27a(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v128, a0, v77, v109);
												v141 = bsl_r(v128, ceq_r(v139, R([vdupq_n_u32(0); 1])), v126);
												v144 = v141;
												break 'b20;
											} else {
												v144 = v126;
												break 'b20;
											}
										}
										v145 = bsl_r(v122, v144, v70);
										v132 = v145;
										break 'b19;
									} else {
										v132 = v70;
										break 'b19;
									}
								}
								'b25: {
									v133 = v132;
									v134 = and_r(v118, v133);
									v135 = bic_r(v118, v134);
									v136 = bic_r(v135, v82);
									v137 = any(&v136);
									if v137 {
										v147 = i6f8545a9ba5c7a22(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v136, v42, a2, v35, v63, v109);
										v149 = ceq_r(v147, R([vdupq_n_u32(0); 1]));
										v150 = and_r(v136, v149);
										v151 = orr_r(v134, v150);
										v152 = bic_r(v136, v151);
										v153 = bic_r(v152, v82);
										v154 = any(&v153);
										if v154 {
											v161 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v153, v44), 1);
											v162 = fla((cx.fp as u64).wrapping_add(53504), 280);
											i84158f37144e6495(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v153, a0, v26, v24, v28, v30, v43, 4294967295u32, a2, v35, v63, v109, v161);
											cpyb((cx.fp as u64).wrapping_add(53504), (cx.fp as u64).wrapping_add(81920), &v153, 280);
											v166 = i9c84b3df0c0da1a6(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v153, v162, a1, false, splat64(a3 as u64), add_r(a4, v110));
											v168 = bsl_r(v153, add_r(v110, v166), v110);
											v157 = v168;
											break 'b25;
										} else {
											v157 = v110;
											break 'b25;
										}
									} else {
										v157 = v110;
										break 'b25;
									}
								}
								v158 = bic_r(v118, v82);
								v159 = any(&v158);
								if v159 {
									v171 = i0dc43cf5463cfc0c(Cx { fp: cx.fp.wrapping_add(62976), ..cx }, v158, v100);
									v172 = bsl_r(v158, v171, v109);
									(v108, v109, v110) = (v158, v172, v157);
									continue 'l9;
								} else {
									v113 = v157;
									break 'b14;
								}
							} else {
								v113 = v110;
								break 'b14;
							}
						} else {
							v113 = v110;
							break 'b14;
						}
					}
					v114 = bsl_r(v83, v113, splat(0u32 as u32));
					v87 = v114;
					break 'b5;
				}
			} else {
				v87 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v87 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v87;
}

/// `rr_counted`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i280a5807b4b47951(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v13: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	'b5: {
		v0 = k;
		v7 = (l64(a0)[first(&v0) & 15] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			v13 = if0e058276178d9f7(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1);
			v16 = ceq_r(cne_r(and_r(v13, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
			v17 = v16;
			v18 = and_r(v0, v17);
			v19 = any(&v18);
			if v19 {
				v25 = if0e058276178d9f7(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v18, a0, a1);
				v28 = bsl_r(v18, clt_r(and_r(v25, splat(65535u32 as u32)), splat(51u32 as u32)), v16);
				v23 = v28;
				break 'b5;
			} else {
				v23 = v16;
				break 'b5;
			}
		} else {
			v21 = ia9d7543333ffe25b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, a1);
			v23 = v21;
			break 'b5;
		}
	}
	return v23;
}

/// `delta_refer`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i28196ab82a2ed30b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) {
	let mut v4: R<1>;
	let mut v20: u32;
	let mut v21: u32;
	let mut v29: u32;
	let mut v22: u32;
	let mut v25: u64;
	let mut v26: u32;
	let mut v30: bool;
	let mut v34: u32;
	let mut v35: bool;
	let mut v41: bool;
	let mut v61: u32;
	let mut v43: u32;
	let mut v46: u64;
	let mut v47: u32;
	let mut v51: u64;
	let mut v56: u32;
	let mut v58: u32;
	'b4: {
		v4 = k;
		(((a0.wrapping_add(64u64) as u64)) as *mut u32).write_unaligned(809911634u32);
		if ((0u32 < a2)) {
			(v20, v21) = (0u32, 0u32);
			'l3: loop {
				'b9: {
					v22 = 2u32.wrapping_mul(v20);
					v25 = a1.wrapping_add((((v22 as u64)).wrapping_mul(4u64)));
					v26 = (((v25 as u64)) as *const u32).read_unaligned();
					if ((v26 == 4294967295u32)) {
						v34 = v21;
						break 'b9;
					} else {
						if ((v21 >= 30u32)) {
							v34 = v21;
							break 'b9;
						} else {
							v41 = any(&v4);
							if v41 {
								v43 = 8u32.wrapping_mul(v21);
								v46 = a0.wrapping_add(((72u32.wrapping_add(v43) as u64)));
								v47 = (((v25 as u64)) as *const u32).read_unaligned();
								(((v46 as u64)) as *mut u32).write_unaligned(v47);
								v51 = a0.wrapping_add(((76u32.wrapping_add(v43) as u64)));
								v56 = (((a1.wrapping_add((((v22.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
								(((v51 as u64)) as *mut u32).write_unaligned(v56);
								v58 = v21.wrapping_add(1u32);
								v34 = v58;
								break 'b9;
							} else {
								v34 = v21;
								break 'b9;
							}
						}
					}
				}
				v35 = any(&v4);
				if v35 {
					v61 = v20.wrapping_add(1u32);
					if v35 {
						if ((v61 < a2)) {
							(v20, v21) = (v61, v34);
							continue 'l3;
						} else {
							v29 = v34;
							break 'b4;
						}
					} else {
						v29 = v34;
						break 'b4;
					}
				} else {
					v29 = v34;
					break 'b4;
				}
			}
		} else {
			v29 = 0u32;
			break 'b4;
		}
	}
	v30 = any(&v4);
	if v30 {
		(((a0.wrapping_add(68u64) as u64)) as *mut u32).write_unaligned(v29);
		return ;
	} else {
		return ;
	}
}

/// `merge_sketch_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i289450e1fab1a5d9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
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
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: R<1>;
	let mut v145: R<1>;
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
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = i2b2fa7af124e0b95(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = splat(v43 as u32);
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), v145))[first(&v60) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `sk_group_add_own`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i28c7956c68051f4d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: u32, a5: u64) {
	let mut v7: R<1>;
	let mut v16: i64;
	let mut v21: u64;
	let mut v24: u32;
	let mut v27: u32;
	let mut v28: R<1>;
	let mut v30: u64;
	let mut v31: u32;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v50: R<1>;
	let mut v48: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: u32;
	let mut v55: i64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v67: u64;
	let mut v68: i64;
	let mut v69: R<2>;
	let mut v70: i64;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v81: R<1>;
	let mut v92: u32;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v108: u32;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: u32;
	let mut v153: u32;
	let mut v151: u32;
	let mut v99: bool;
	let mut v118: u32;
	let mut v172: u32;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: u64;
	let mut v155: u32;
	let mut v131: u64;
	let mut v132: u64;
	let mut v135: u64;
	let mut v136: u64;
	let mut v139: u64;
	let mut v140: u64;
	let mut v141: u64;
	let mut v156: R<2>;
	let mut v164: u32;
	v7 = k;
	v16 = 0i64;
	v21 = 0u64;
	v24 = ib09c392eb358cae3(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v7, a1);
	if ((0u32 < v24)) {
		v27 = 0u32;
		'l3: loop {
			'b6: {
				v28 = add_r(splat(v27 as u32), a3);
				v30 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
				v31 = (v30 as u32);
				v33 = clt_r(v28, splat(v24 as u32));
				v34 = and_r(v7, v33);
				v35 = bic_r(v7, v33);
				v36 = any(&v34);
				if v36 {
					v40 = i4f2af43533180863(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v34, a1, v28, a2);
					v43 = v40;
					break 'b6;
				} else {
					v43 = splat64(v16 as u64);
					break 'b6;
				}
			}
			'b9: {
				v44 = bsl_w(v35, splat64((0i64 as i64) as u64), v43);
				v45 = (v31 == 3u32);
				if v45 {
					v50 = splat(if v45 { u32::MAX } else { 0 });
					break 'b9;
				} else {
					v48 = (v31 == 1u32);
					if v48 {
						v61 = cge_r(v28, splat(v24 as u32));
						v62 = v61;
						v63 = bic_r(v7, v62);
						v64 = any(&v63);
						if v64 {
							v67 = a0.wrapping_add(24u64);
							v68 = (((v67 as u64)) as *const i64).read_unaligned();
							v69 = sub64(v44, splat64(v68 as u64));
							v70 = (((v67 as u64)) as *const i64).read_unaligned();
							v71 = ge64s(v44, splat64(v70 as u64));
							v73 = and_r(v71, ge64s(v69, splat64((0i64 as i64) as u64)));
							v76 = and_r(v73, lt64s(v69, splat64((4096i64 as i64) as u64)));
							v77 = bic_r(v63, v76);
							v81 = bsl_r(v63, cne_r(bsl_r(v77, splat(4294967295u32 as u32), (lo::<1, 2>(v69))), splat(4294967295u32 as u32)), v61);
							v50 = v81;
							break 'b9;
						} else {
							v50 = v61;
							break 'b9;
						}
					} else {
						v50 = splat(if v48 { u32::MAX } else { 0 });
						break 'b9;
					}
				}
			}
			'b16: {
				v51 = v50;
				v52 = bic_r(v7, v51);
				v54 = iddffb64587f4aa6f(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v7, bsl_r(v52, splat(0u32 as u32), splat(1u32 as u32)), a3, a4, a5);
				v55 = (a5 as i64);
				v57 = ceq_r(a3, splat(0u32 as u32));
				v58 = and_r(v7, v57);
				v59 = any(&v58);
				if v59 {
					((((((v55 as u64)).wrapping_add(0u64)) as u64)) as *mut u32).write_unaligned(v54);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b26: {
				v92 = ((((((v55 as u64)).wrapping_add(0u64)) as u64)) as *const u32).read_unaligned();
				if ((v92 != 0u32)) {
					'b23: {
						if v36 {
							v101 = i023156818c29dc49(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v34, a0, v44);
							v104 = v101;
							break 'b23;
						} else {
							v104 = splat64(v21 as u64);
							break 'b23;
						}
					}
					v105 = bsl_w(v35, splat64(0u64 as u64), v104);
					v108 = ic9e9e2e95a9f06f2(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v7, (lo::<1, 2>(and_r(v105, splat64(65535u64 as u64)))), a3, a4, a5);
					v111 = ic9e9e2e95a9f06f2(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v7, (lo::<1, 2>(shr64(v105, (16u64 as u32) % 64))), a3, a4, a5);
					v113 = eq64(v105, splat64(1u64 as u64));
					v114 = bic_r(v7, v113);
					v116 = ic9e9e2e95a9f06f2(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v7, bsl_r(v114, splat(0u32 as u32), splat(1u32 as u32)), a3, a4, a5);
					if v59 {
						'b38: {
							v118 = v24.wrapping_sub(v27);
							if ((v118 < a4)) {
								v124 = v118;
								break 'b38;
							} else {
								v124 = a4;
								break 'b38;
							}
						}
						v125 = (v124 as u64);
						v126 = (((a0 as u64)) as *const u64).read_unaligned();
						(((a0 as u64)) as *mut u64).write_unaligned(v126.wrapping_add(v125));
						if ((v31 == 1u32)) {
							v131 = a0.wrapping_add(40u64);
							v132 = (v108 as u64);
							v135 = v132.wrapping_add((((v111 as u64)).wrapping_shl(16u64 as u32)));
							v136 = (((v131 as u64)) as *const u64).read_unaligned();
							(((v131 as u64)) as *mut u64).write_unaligned(v136.wrapping_add(v135));
							v139 = a0.wrapping_add(32u64);
							v140 = (v116 as u64);
							v141 = (((v139 as u64)) as *const u64).read_unaligned();
							(((v139 as u64)) as *mut u64).write_unaligned(v141.wrapping_add(v140));
							break 'b26;
						} else {
							break 'b26;
						}
					} else {
						break 'b26;
					}
				} else {
					if v59 {
						'b29: {
							if ((v24.wrapping_sub(v27) < a4)) {
								v153 = v24;
								break 'b29;
							} else {
								v151 = v27.wrapping_add(a4);
								v153 = v151;
								break 'b29;
							}
						}
						if v59 {
							if ((v27 < v153)) {
								v155 = v27;
								'l45: loop {
									v156 = icf5e8ad8e45f6dd7(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v58, a1, v155, a2);
									i9358375d7d11320f(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v58, a0, v156, 1u64);
									if v59 {
										v164 = v155.wrapping_add(1u32);
										if v59 {
											if ((v164 < v153)) {
												v155 = v164;
												continue 'l45;
											} else {
												break 'b26;
											}
										} else {
											break 'b26;
										}
									} else {
										break 'b26;
									}
								}
							} else {
								break 'b26;
							}
						} else {
							break 'b26;
						}
					} else {
						break 'b26;
					}
				}
			}
			v99 = any(&v7);
			if v99 {
				v172 = v27.wrapping_add(a4);
				if v99 {
					if ((v172 < v24)) {
						v27 = v172;
						continue 'l3;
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

/// `wave_head_settle_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i2906f74d1edeea6e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v15: R<1>;
	let mut v64: u32;
	let mut v66: u32;
	let mut v67: u32;
	let mut v68: u64;
	let mut v69: u64;
	let mut v71: u64;
	let mut v74: u32;
	let mut v78: u32;
	let mut v82: u64;
	let mut v85: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v96: R<1>;
	let mut v101: u32;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v124: R<1>;
	let mut v120: u32;
	let mut v122: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v125: R<1>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v145: u64;
	let mut v146: u32;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v162: u32;
	let mut v164: u32;
	let mut v165: u32;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: u64;
	let mut v177: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v183: u64;
	let mut v185: u64;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v199: R<1>;
	let mut v200: R<2>;
	let mut v201: R<1>;
	let mut v204: R<1>;
	let mut v207: R<1>;
	let mut v210: R<2>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v219: u32;
	let mut v220: u64;
	let mut v222: R<1>;
	let mut v223: u64;
	let mut v226: R<1>;
	let mut v229: R<1>;
	let mut v217: bool;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v260: u32;
	let mut v264: R<1>;
	let mut v267: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v235: R<1>;
	let mut v237: R<2>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v275: R<1>;
	let mut v277: R<1>;
	let mut v280: R<1>;
	let mut v250: u32;
	let mut v254: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: bool;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v290: R<1>;
	let mut v292: u32;
	let mut v295: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: u64;
	let mut v303: u32;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: bool;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v315: R<1>;
	let mut v316: R<2>;
	let mut v318: R<1>;
	let mut v321: R<1>;
	let mut v323: R<2>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v329: R<1>;
	let mut v332: R<1>;
	let mut v334: R<2>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: bool;
	let mut v341: R<1>;
	let mut v347: R<1>;
	let mut v350: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v356: R<1>;
	let mut v357: R<2>;
	let mut v359: R<2>;
	let mut v361: R<2>;
	let mut v363: R<1>;
	let mut v366: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: bool;
	let mut v367: R<1>;
	let mut v369: u32;
	let mut v373: R<1>;
	v15 = k;
	v64 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v67 = (((a3 as u64)) as *const u32).read_unaligned();
	v68 = (cx.fp as u64).wrapping_add(7936);
	v69 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v15, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v71 = (cx.fp as u64).wrapping_add(45056);
	core::ptr::copy((v71 as u64) as *const u8, (v69 as u64) as *mut u8, 176);
	core::ptr::copy((v69 as u64) as *const u8, (v68 as u64) as *mut u8, 176);
	v74 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v15, a5, a3, a27);
	if ((v74 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v78 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v15, a5, a3, v74);
			v82 = a1.wrapping_add((((v74.wrapping_mul(v64) as u64)).wrapping_mul(4u64)));
			v85 = a2.wrapping_add(((v74.wrapping_mul(v66) as u64)));
			v91 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v92 = a4.wrapping_add(v91);
			v93 = a5.wrapping_add(v91);
			v96 = add_r(splat(a27.wrapping_sub(v78).wrapping_mul(16u32) as u32), a28);
			v101 = (((v92.wrapping_add((((0u32.wrapping_add(v67) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v102 = cge_r(v96, splat(v101 as u32));
			v103 = v102;
			v104 = bic_r(v15, v103);
			v105 = any(&v104);
			if v105 {
				'b8: {
					v108 = (((v93.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v109 = (v108 != 0u32);
					if v109 {
						v124 = splat(if v109 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v120 = (((v93.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v122 = bsl_r(v104, splat(if ((v120 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
						v124 = v122;
						break 'b8;
					}
				}
				v125 = bsl_r(v104, v124, v102);
				v112 = v125;
				break 'b7;
			} else {
				v112 = v102;
				break 'b7;
			}
		}
		v113 = v112;
		v114 = and_r(v15, v113);
		v115 = bic_r(v15, v114);
		v116 = any(&v115);
		if v116 {
			v128 = (((v82.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v129 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v115, v68, v128);
			v131 = (((v82.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v132 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v115, v68, v131);
			v134 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v135 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v115, v68, v134);
			v137 = (((v82.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v138 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v115, v68, v137);
			v140 = (((v82.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v141 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v115, v68, v140);
			v143 = (((v82.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v144 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v115, v68, v143);
			v145 = v141.wrapping_add(324u64);
			v146 = (((v145 as u64)) as *const u32).read_unaligned();
			v150 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v146 as u32), v96), splat(3u32 as u32))));
			v153 = ld_u32((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v115, v150), 1);
			v155 = cne_r(v153, splat(1610612737u32 as u32));
			v156 = and_r(v115, v155);
			v157 = orr_r(v114, v156);
			v158 = bic_r(v115, v157);
			v159 = any(&v158);
			if v159 {
				'b17: {
					v162 = (((v85 as u64)) as *const u32).read_unaligned();
					v164 = (((v85.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v165 = (((v145 as u64)) as *const u32).read_unaligned();
					v169 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v165 as u32), v96), splat(0u32 as u32))));
					v172 = ld_u32((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v158, v169), 1);
					v173 = i8e3211e560709fda(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v158, v129, v172, v162);
					v174 = ia6c0a9f0cfe37ce6(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v158, v129, v138, v141, v96, v162);
					v175 = icfb96d3f19a061c8(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v158, v129, v138, v141, v96, v162, v164);
					v176 = (cx.fp as u64).wrapping_add(22784);
					v177 = v82.wrapping_add(56u64);
					v178 = (((v177 as u64)) as *const u32).read_unaligned();
					v179 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v158, v68, v178);
					v181 = (((v82.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
					v182 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v158, v68, v181);
					v183 = (cx.fp as u64).wrapping_add(24320);
					i9455de3e6e5dc828(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v158, v82, v179, v182, 5u32, v164, 2u32);
					v185 = (cx.fp as u64).wrapping_add(31232);
					core::ptr::copy((v185 as u64) as *const u8, (v183 as u64) as *mut u8, 48);
					core::ptr::copy((v183 as u64) as *const u8, (v176 as u64) as *mut u8, 48);
					v189 = cne_r(v174, splat(4294967295u32 as u32));
					v190 = and_r(v158, v189);
					v191 = bic_r(v158, v189);
					v192 = any(&v190);
					if v192 {
						'b18: {
							v195 = iee9989862a3ebcfb(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v190, v68, v129, v132, v135, v138, v176, v141, v144, v96, v173, v175, v162, v164);
							v196 = add_r(v173, splat(8u32 as u32));
							v199 = ld_u32((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v190, v196), 1);
							v200 = i49df6f4010b63ac6(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v190, v68, v138, v144, v195, v199, v174);
							v201 = mul_r(splat(4u32 as u32), v195);
							v204 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v201, splat(1u32 as u32))));
							v207 = ld_u32((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v190, v204), 1);
							v210 = add64(v200, sx64(v207));
							v212 = lt64s(v210, splat64((0i64 as i64) as u64));
							v213 = and_r(v190, v212);
							v214 = any(&v213);
							if v214 {
								v219 = (((v177 as u64)) as *const u32).read_unaligned();
								v220 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v213, v68, v219);
								{ let a = [(v220.wrapping_add(324u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(3u32 as u32)); let b = bits(&v213); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
								v223 = v93.wrapping_add(360u64);
								(((v223 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 3u32)));
								v226 = orr_r(v157, v213);
								v229 = v226;
								break 'b18;
							} else {
								v229 = v157;
								break 'b18;
							}
						}
						v230 = bic_r(v190, v229);
						v231 = any(&v230);
						if v231 {
							v235 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v201, splat(2u32 as u32))));
							v237 = add64(splat64(v144 as u64), cat_w(v235, R([vdupq_n_u32(0); 1])));
							{ let i = words1(v235); stj_u32(v230, (lo::<1, 2>(v200)), |j| ((0u64.wrapping_add((v144 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v240 = eq64(v200, splat64((0i64 as i64) as u64));
							v241 = eq64(v210, splat64((0i64 as i64) as u64));
							v242 = and_r(v240, splat(1));
							v245 = ceq_r(v242, and_r(v241, splat(1)));
							v246 = and_r(v230, v245);
							v247 = any(&v246);
							if v247 {
								v250 = (((v145 as u64)) as *const u32).read_unaligned();
								v254 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v250 as u32), v96), splat(3u32 as u32))));
								{ let i = words1(v254); stj_u32(v246, splat(1879048190u32 as u32), |j| ((0u64.wrapping_add((v141 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b17;
							} else {
								break 'b17;
							}
						} else {
							break 'b17;
						}
					} else {
						break 'b17;
					}
				}
				v217 = any(&v191);
				if v217 {
					'b27: {
						v260 = (((v145 as u64)) as *const u32).read_unaligned();
						v264 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v260 as u32), v96), splat(2u32 as u32))));
						v267 = ld_u32((0u64.wrapping_add((v141 as u64))) as *const u8, ix_on(v191, v264), 1);
						v269 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v267.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
						v270 = v269;
						v271 = and_r(v191, v270);
						v272 = any(&v271);
						if v272 {
							v275 = icc9fe9b5bf3a43fe(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v271, v129, v138, v141, v96, v162);
							v277 = bsl_r(v271, cne_r(v275, splat(4294967295u32 as u32)), v269);
							v280 = v277;
							break 'b27;
						} else {
							v280 = v269;
							break 'b27;
						}
					}
					v281 = v280;
					v282 = and_r(v191, v281);
					v283 = any(&v282);
					if v283 {
						'b34: {
							v285 = icc9fe9b5bf3a43fe(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v282, v129, v138, v141, v96, v162);
							v286 = and_r(v175, splat(2147483647u32 as u32));
							v287 = iee9989862a3ebcfb(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v282, v68, v129, v132, v135, v138, v176, v141, v144, v96, v173, v286, v162, v164);
							v288 = cne_r(v287, splat(4294967295u32 as u32));
							v290 = add_r(splat(v164.wrapping_mul(8u32) as u32), v286);
							v292 = (((v138.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v295 = add_r(add_r(splat(v292 as u32), mul_r(splat(128u32 as u32), v290)), splat(8u32 as u32));
							v298 = ld_u32((0u64.wrapping_add((v138 as u64))) as *const u8, ix_on(v282, v295), 1);
							v299 = cne_r(v298, splat(0u32 as u32));
							v300 = v299;
							v301 = and_r(v282, v300);
							v302 = (cx.fp as u64).wrapping_add(22816);
							v303 = (((base_on(&v301, (v302 as u64)) as u64)) as *const u32).read_unaligned();
							v306 = and_r(v299, splat(if ((v303 != 0u32)) { u32::MAX } else { 0 }));
							v307 = and_r(v282, v306);
							v308 = any(&v307);
							if v308 {
								'b35: {
									v311 = iee9989862a3ebcfb(Cx { fp: cx.fp.wrapping_add(28160), ..cx }, v307, v68, v129, v132, v135, v138, v176, v141, v144, v96, v173, v175, v162, v164);
									v312 = add_r(v173, splat(8u32 as u32));
									v315 = ld_u32((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v307, v312), 1);
									v316 = fla((cx.fp as u64).wrapping_add(28160), 176);
									cpy(at((cx.fp as u64).wrapping_add(28160), iota(0), 176), [(v68 as u64); 16], &v307, 176);
									v318 = mul_r(splat(8u32 as u32), v285);
									v321 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v318, splat(2u32 as u32))));
									v323 = add64(splat64(v138 as u64), cat_w(v321, R([vdupq_n_u32(0); 1])));
									v324 = ld_u32((0u64.wrapping_add((v138 as u64))) as *const u8, ix_on(v307, v321), 1);
									v325 = i1c94b2db06a431b5(Cx { fp: cx.fp.wrapping_add(35840), ..cx }, v307, v316, splat64(v144 as u64), v311, v315, v324);
									v329 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v311), splat(2u32 as u32))));
									v332 = ld_u32((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v307, v329), 1);
									v334 = cat_w(sub_r(splat(4294967295u32 as u32), v332), R([vdupq_n_u32(0); 1]));
									v335 = ceq_r(v325, splat(4294967295u32 as u32));
									v336 = v335;
									v337 = bic_r(v307, v336);
									v338 = any(&v337);
									if v338 {
										v347 = ld_u32((0u64.wrapping_add((v138 as u64))) as *const u8, ix_on(v337, v321), 1);
										v350 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v318, splat(1u32 as u32))));
										v353 = ld_u32((0u64.wrapping_add((v138 as u64))) as *const u8, ix_on(v337, v350), 1);
										v354 = sub_r(v353, splat(1u32 as u32));
										cpy(at((cx.fp as u64).wrapping_add(28160), iota(0), 176), [(v68 as u64); 16], &v337, 176);
										v356 = ie75be8337ef76110(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v337, v316, v347, v325);
										v357 = fla((cx.fp as u64).wrapping_add(34560), 80);
										i25c6997ab6ef93cd(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v337, v316, v356);
										v359 = fla((cx.fp as u64).wrapping_add(46592), 80);
										cpyb((cx.fp as u64).wrapping_add(34560), (cx.fp as u64).wrapping_add(46592), &v337, 80);
										v361 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v337, v357, v325, v354);
										v363 = bsl_r(v337, lt64s(v361, v334), v335);
										v366 = v363;
										break 'b35;
									} else {
										v366 = v335;
										break 'b35;
									}
								}
								v367 = bsl_r(v307, v366, splat(if false { u32::MAX } else { 0 }));
								v341 = v367;
								break 'b34;
							} else {
								v341 = splat(if false { u32::MAX } else { 0 });
								break 'b34;
							}
						}
						v343 = orr_r(v288, v341);
						v344 = and_r(v282, v343);
						v345 = any(&v344);
						if v345 {
							v369 = (((v145 as u64)) as *const u32).read_unaligned();
							v373 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v369 as u32), v96), splat(3u32 as u32))));
							{ let i = words1(v373); stj_u32(v344, splat(1879048191u32 as u32), |j| ((0u64.wrapping_add((v141 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `merge_sketch_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i291c172f5e33cde7(cx: Cx) {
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
	i289450e1fab1a5d9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `sk_decode_in`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i294179afa8122a4d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: bool) -> bool {
	let mut v11: R<1>;
	let mut v18: R<1>;
	let mut v33: bool;
	let mut v39: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u8;
	let mut v59: bool;
	let mut v53: u8;
	let mut v54: u32;
	let mut v56: u64;
	let mut v61: u32;
	let mut v62: u64;
	let mut v64: u64;
	let mut v65: u8;
	let mut v67: bool;
	let mut v69: u32;
	let mut v77: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: i64;
	let mut v96: u32;
	let mut v92: u64;
	let mut v93: bool;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v117: R<1>;
	let mut v118: u32;
	let mut v154: u64;
	let mut v155: u64;
	let mut v157: i64;
	let mut v113: bool;
	let mut v119: bool;
	let mut v174: R<1>;
	let mut v175: u32;
	let mut v256: u64;
	let mut v261: R<1>;
	let mut v262: u64;
	let mut v263: bool;
	let mut v264: R<1>;
	let mut v420: u32;
	let mut v422: bool;
	let mut v425: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v176: bool;
	let mut v169: u64;
	let mut v170: u64;
	let mut v195: R<1>;
	let mut v196: u64;
	let mut v197: u64;
	let mut v198: bool;
	let mut v199: R<1>;
	let mut v265: bool;
	let mut v426: bool;
	let mut v128: u64;
	let mut v131: u64;
	let mut v132: u64;
	let mut v133: u64;
	let mut v135: i64;
	let mut v141: u64;
	let mut v142: u64;
	let mut v145: u64;
	let mut v146: u32;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v200: bool;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v347: u64;
	let mut v350: u32;
	let mut v366: R<1>;
	let mut v367: u64;
	let mut v368: u64;
	let mut v369: bool;
	let mut v370: R<1>;
	let mut v151: u32;
	let mut v184: u64;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v278: u64;
	let mut v279: i64;
	let mut v280: u64;
	let mut v282: i64;
	let mut v283: bool;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v352: u64;
	let mut v371: bool;
	let mut v192: u32;
	let mut v213: u64;
	let mut v215: u64;
	let mut v216: bool;
	let mut v218: bool;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v288: bool;
	let mut v291: bool;
	let mut v304: bool;
	let mut v358: u32;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: bool;
	let mut v373: R<1>;
	let mut v374: bool;
	let mut v229: u64;
	let mut v230: u64;
	let mut v233: u64;
	let mut v236: u64;
	let mut v239: u64;
	let mut v240: u64;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: bool;
	let mut v311: bool;
	let mut v308: bool;
	let mut v309: bool;
	let mut v384: u64;
	let mut v386: u64;
	let mut v387: bool;
	let mut v389: bool;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: bool;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: bool;
	let mut v375: R<1>;
	let mut v376: bool;
	let mut v301: u64;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: bool;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v400: u64;
	let mut v403: u64;
	let mut v404: u64;
	let mut v247: u64;
	let mut v322: R<1>;
	let mut v323: u64;
	let mut v324: bool;
	let mut v411: u64;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v332: u64;
	let mut v333: i64;
	let mut v334: u64;
	let mut v336: R<1>;
	let mut v337: bool;
	let mut v341: u64;
	'b3: {
		v11 = k;
		v18 = R([vdupq_n_u32(0); 1]);
		v33 = false;
		v39 = (cx.fp as u64).wrapping_add(1280);
		core::ptr::write_bytes((v39 as u64) as *mut u8, 0, 24);
		(((v39 as u64)) as *mut u64).write_unaligned(a1);
		v42 = (cx.fp as u64).wrapping_add(1288);
		(((v42 as u64)) as *mut u32).write_unaligned(a2);
		v44 = (cx.fp as u64).wrapping_add(1292);
		(((v44 as u64)) as *mut u32).write_unaligned(a3);
		v46 = (cx.fp as u64).wrapping_add(1296);
		(((v46 as u64)) as *mut u8).write_unaligned((true as u8));
		v48 = i4d0672715c7f1fdb(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v39);
		if ((((v48 as u32)) != 1u32)) {
			v59 = false;
			break 'b3;
		} else {
			v53 = i4d0672715c7f1fdb(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v39);
			v54 = (v53 as u32);
			ibebb5cfbfea26198(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, a0);
			v56 = i62f1c494c5b52881(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v39);
			(((a0 as u64)) as *mut u64).write_unaligned(v56);
			v61 = 0u32;
			'l4: loop {
				'b9: {
					v62 = a0.wrapping_add(80u64);
					v64 = v62.wrapping_add(((v61 as u64)));
					v65 = i4d0672715c7f1fdb(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v39);
					(((v64 as u64)) as *mut u8).write_unaligned(v65);
					v67 = any(&v11);
					if v67 {
						v69 = v61.wrapping_add(1u32);
						if v67 {
							if ((v69 < 256u32)) {
								v61 = v69;
								continue 'l4;
							} else {
								v77 = 0u32;
								break 'b9;
							}
						} else {
							v77 = 0u32;
							break 'b9;
						}
					} else {
						v77 = 0u32;
						break 'b9;
					}
				}
				'l9: loop {
					'b16: {
						v78 = a0.wrapping_add(336u64);
						v81 = v78.wrapping_add((((v77 as u64)).wrapping_mul(4u64)));
						v82 = i62f1c494c5b52881(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v39);
						v84 = (v82.wrapping_shr(1u64 as u32) as i64);
						(((v81 as u64)) as *mut i32).write_unaligned(((((v84 ^ (((((v82 & 1u64)) as i64)).wrapping_neg()))) as i32)));
						if v67 {
							v96 = v77.wrapping_add(1u32);
							if v67 {
								if ((v96 < 256u32)) {
									v77 = v96;
									continue 'l9;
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
					v92 = i62f1c494c5b52881(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v39);
					v93 = ((((v46 as u64)) as *const u8).read_unaligned() != 0);
					if ((!v93)) {
						v59 = false;
						break 'b3;
					} else {
						'b27: {
							if ((v54 == 0u32)) {
								if ((v92 > 64u64)) {
									(v111, v112) = (v18, false);
									break 'b27;
								} else {
									(v117, v118) = (v11, 0u32);
									'l28: loop {
										v119 = any(&v117);
										if v119 {
											v123 = splat(if ((((v118 as u64)) < v92)) { u32::MAX } else { 0 });
											v124 = and_r(v117, v123);
											v125 = any(&v124);
											if v125 {
												v128 = a0.wrapping_add(1360u64);
												v131 = v128.wrapping_add((((v118 as u64)).wrapping_mul(16u64)));
												v132 = v131.wrapping_add(0u64);
												v133 = i62f1c494c5b52881(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v124, v39);
												v135 = (v133.wrapping_shr(1u64 as u32) as i64);
												(((v132 as u64)) as *mut i64).write_unaligned(((v135 ^ (((((v133 & 1u64)) as i64)).wrapping_neg()))));
												v141 = v131.wrapping_add(8u64);
												v142 = i62f1c494c5b52881(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v124, v39);
												(((v141 as u64)) as *mut i64).write_unaligned(((v142 as i64)));
												v145 = a0.wrapping_add(16u64);
												v146 = v118.wrapping_add(1u32);
												(((v145 as u64)) as *mut u64).write_unaligned(((v146 as u64)));
												if v125 {
													v151 = if any(&v124) { v146 } else { v118 };
													(v117, v118) = (v124, v151);
													continue 'l28;
												} else {
													(v111, v112) = (v11, v33);
													break 'b27;
												}
											} else {
												(v111, v112) = (v11, v33);
												break 'b27;
											}
										} else {
											(v111, v112) = (v11, v33);
											break 'b27;
										}
									}
								}
							} else {
								if ((v54 == 1u32)) {
									'b38: {
										v154 = a0.wrapping_add(24u64);
										v155 = i62f1c494c5b52881(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v11, v39);
										v157 = (v155.wrapping_shr(1u64 as u32) as i64);
										(((v154 as u64)) as *mut i64).write_unaligned(((v157 ^ (((((v155 & 1u64)) as i64)).wrapping_neg()))));
										if ((!a4)) {
											(v174, v175) = (v11, 0u32);
											'l37: loop {
												v176 = any(&v174);
												if v176 {
													v179 = splat(if ((v175 < 4096u32)) { u32::MAX } else { 0 });
													v180 = and_r(v174, v179);
													v181 = any(&v180);
													if v181 {
														v184 = a0.wrapping_add(2384u64);
														(((v184.wrapping_add((((v175 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
														if v181 {
															v192 = if any(&v180) { v175.wrapping_add(1u32) } else { v175 };
															(v174, v175) = (v180, v192);
															continue 'l37;
														} else {
															break 'b38;
														}
													} else {
														break 'b38;
													}
												} else {
													break 'b38;
												}
											}
										} else {
											break 'b38;
										}
									}
									v169 = a0.wrapping_add(32u64);
									v170 = a0.wrapping_add(40u64);
									(((v170 as u64)) as *mut u64).write_unaligned(0u64);
									(((v169 as u64)) as *mut u64).write_unaligned(0u64);
									(v195, v196, v197, v198, v199) = (v11, 0u64, 0u64, v33, v18);
									'l47: loop {
										'b67: {
											v200 = any(&v195);
											if v200 {
												v208 = splat(if ((v196 < v92)) { u32::MAX } else { 0 });
												v209 = and_r(v195, v208);
												v210 = any(&v209);
												if v210 {
													'b88: {
														v213 = i62f1c494c5b52881(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v209, v39);
														v215 = if any(&v209) { v197.wrapping_add(v213) } else { v197 };
														v216 = (v196 > 0u64);
														v218 = (v216 & ((v213 == 0u64)));
														v221 = splat(if ((v218 | ((v215 >= 4096u64)))) { u32::MAX } else { 0 });
														v222 = and_r(v209, v221);
														v223 = if any(&v222) { false } else { v198 };
														v224 = orr_r(v199, v222);
														v225 = bic_r(v209, v224);
														v226 = any(&v225);
														if v226 {
															v229 = i62f1c494c5b52881(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v225, v39);
															v230 = a0.wrapping_add(2384u64);
															v233 = v230.wrapping_add((((v215 as u64)).wrapping_mul(4u64)));
															(((v233 as u64)) as *mut u32).write_unaligned(((v229 as u32)));
															v236 = (((v169 as u64)) as *const u64).read_unaligned();
															(((v169 as u64)) as *mut u64).write_unaligned(v236.wrapping_add(1u64));
															v239 = v229.wrapping_mul(v229);
															v240 = (((v170 as u64)) as *const u64).read_unaligned();
															(((v170 as u64)) as *mut u64).write_unaligned(v240.wrapping_add(v239));
															break 'b88;
														} else {
															break 'b88;
														}
													}
													if v226 {
														v247 = if any(&v225) { v196.wrapping_add(1u64) } else { v196 };
														(v195, v196, v197, v198, v199) = (v225, v247, v215, v223, v224);
														continue 'l47;
													} else {
														(v202, v203) = (v224, v223);
														break 'b67;
													}
												} else {
													(v202, v203) = (v199, v198);
													break 'b67;
												}
											} else {
												(v202, v203) = (v199, v198);
												break 'b67;
											}
										}
										v204 = bic_r(v11, v202);
										v205 = any(&v204);
										if v205 {
											(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(1u64);
											(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
											(v111, v112) = (v204, v203);
											break 'b27;
										} else {
											(v111, v112) = (v204, v203);
											break 'b27;
										}
									}
								} else {
									if ((v54 == 2u32)) {
										v256 = (cx.fp as u64).wrapping_add(2560);
										core::ptr::copy((v39 as u64) as *const u8, (v256 as u64) as *mut u8, 24);
										(v261, v262, v263, v264) = (v11, 0u64, v33, v18);
										'l39: loop {
											'b60: {
												v265 = any(&v261);
												if v265 {
													v273 = splat(if ((v262 < v92)) { u32::MAX } else { 0 });
													v274 = and_r(v261, v273);
													v275 = any(&v274);
													if v275 {
														'b80: {
															v278 = i62f1c494c5b52881(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v274, v39);
															v279 = (v278 as i64);
															v280 = i62f1c494c5b52881(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v274, v39);
															v282 = (((v279 as u64)) as i64);
															v283 = (v282 >= (0i64 as i64));
															if v283 {
																v288 = if any(&v274) { ((((v282 as u64)) < 4294967296u64)) } else { v283 };
																v291 = v288;
																break 'b80;
															} else {
																v291 = v283;
																break 'b80;
															}
														}
														v293 = splat(if ((!v291)) { u32::MAX } else { 0 });
														v294 = and_r(v274, v293);
														v295 = if any(&v294) { false } else { v263 };
														v296 = orr_r(v264, v294);
														v297 = bic_r(v274, v296);
														v298 = any(&v297);
														if v298 {
															v301 = if any(&v297) { v262.wrapping_add(1u64) } else { v262 };
															(v261, v262, v263, v264) = (v297, v301, v295, v296);
															continue 'l39;
														} else {
															(v267, v268) = (v296, v295);
															break 'b60;
														}
													} else {
														(v267, v268) = (v264, v263);
														break 'b60;
													}
												} else {
													(v267, v268) = (v264, v263);
													break 'b60;
												}
											}
											v269 = bic_r(v11, v267);
											v270 = any(&v269);
											if v270 {
												'b91: {
													v304 = (v92 > 1024u64);
													if v304 {
														v311 = v304;
														break 'b91;
													} else {
														v308 = ((((v46 as u64)) as *const u8).read_unaligned() != 0);
														v309 = (!v308);
														v311 = v309;
														break 'b91;
													}
												}
												v312 = splat(if v311 { u32::MAX } else { 0 });
												v313 = and_r(v269, v312);
												v314 = if any(&v313) { false } else { v268 };
												v315 = orr_r(v267, v313);
												v316 = bic_r(v269, v315);
												v317 = any(&v316);
												if v317 {
													ib9eb7e5df3c8910b(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v316, a0);
													(v322, v323) = (v316, 0u64);
													'l103: loop {
														v324 = any(&v322);
														if v324 {
															v327 = splat(if ((v323 < v92)) { u32::MAX } else { 0 });
															v328 = and_r(v322, v327);
															v329 = any(&v328);
															if v329 {
																v332 = i62f1c494c5b52881(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v328, v256);
																v333 = (v332 as i64);
																v334 = i62f1c494c5b52881(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v328, v256);
																ief0da7a727b40765(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v328, a0, v333, v334);
																v336 = bic_r(v328, v315);
																v337 = any(&v336);
																if v337 {
																	v341 = if any(&v336) { v323.wrapping_add(1u64) } else { v323 };
																	(v322, v323) = (v336, v341);
																	continue 'l103;
																} else {
																	(v111, v112) = (v316, v314);
																	break 'b27;
																}
															} else {
																(v111, v112) = (v316, v314);
																break 'b27;
															}
														} else {
															(v111, v112) = (v316, v314);
															break 'b27;
														}
													}
												} else {
													(v111, v112) = (v316, v314);
													break 'b27;
												}
											} else {
												(v111, v112) = (v269, v268);
												break 'b27;
											}
										}
									} else {
										if ((v54 == 3u32)) {
											'b62: {
												if ((!a4)) {
													v347 = (a0 as u64);
													v350 = 0u32;
													'l61: loop {
														v352 = ((v347 as u64)).wrapping_add(51536u64);
														(((v352.wrapping_add((((v350 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
														if v67 {
															v358 = v350.wrapping_add(1u32);
															if v67 {
																if ((v358 < 8192u32)) {
																	v350 = v358;
																	continue 'l61;
																} else {
																	(v366, v367, v368, v369, v370) = (v11, 0u64, 0u64, v33, v18);
																	break 'b62;
																}
															} else {
																(v366, v367, v368, v369, v370) = (v11, 0u64, 0u64, v33, v18);
																break 'b62;
															}
														} else {
															(v366, v367, v368, v369, v370) = (v11, 0u64, 0u64, v33, v18);
															break 'b62;
														}
													}
												} else {
													(v366, v367, v368, v369, v370) = (v11, 0u64, 0u64, v33, v18);
													break 'b62;
												}
											}
											'l62: loop {
												'b87: {
													v371 = any(&v366);
													if v371 {
														v379 = splat(if ((v367 < v92)) { u32::MAX } else { 0 });
														v380 = and_r(v366, v379);
														v381 = any(&v380);
														if v381 {
															'b102: {
																v384 = i62f1c494c5b52881(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v380, v39);
																v386 = if any(&v380) { v368.wrapping_add(v384) } else { v368 };
																v387 = (v367 > 0u64);
																v389 = (v387 & ((v384 == 0u64)));
																v392 = splat(if ((v389 | ((v386 >= 8192u64)))) { u32::MAX } else { 0 });
																v393 = and_r(v380, v392);
																v394 = if any(&v393) { false } else { v369 };
																v395 = orr_r(v370, v393);
																v396 = bic_r(v380, v395);
																v397 = any(&v396);
																if v397 {
																	v400 = a0.wrapping_add(51536u64);
																	v403 = v400.wrapping_add((((v386 as u64)).wrapping_mul(4u64)));
																	v404 = i62f1c494c5b52881(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v396, v39);
																	(((v403 as u64)) as *mut u32).write_unaligned(((v404 as u32)));
																	break 'b102;
																} else {
																	break 'b102;
																}
															}
															if v397 {
																v411 = if any(&v396) { v367.wrapping_add(1u64) } else { v367 };
																(v366, v367, v368, v369, v370) = (v396, v411, v386, v394, v395);
																continue 'l62;
															} else {
																(v373, v374) = (v395, v394);
																break 'b87;
															}
														} else {
															(v373, v374) = (v370, v369);
															break 'b87;
														}
													} else {
														(v373, v374) = (v370, v369);
														break 'b87;
													}
												}
												v375 = bic_r(v11, v373);
												v376 = any(&v375);
												if v376 {
													(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
													(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
													(v111, v112) = (v375, v374);
													break 'b27;
												} else {
													(v111, v112) = (v375, v374);
													break 'b27;
												}
											}
										} else {
											v59 = false;
											break 'b3;
										}
									}
								}
							}
						}
						'b42: {
							v113 = ((((base_on(&v111, (v46 as u64)) as u64)) as *const u8).read_unaligned() != 0);
							if v113 {
								v420 = (((base_on(&v111, (v42 as u64)) as u64)) as *const u32).read_unaligned();
								v422 = if any(&v111) { ((v420 == a3)) } else { v113 };
								v425 = v422;
								break 'b42;
							} else {
								v425 = v113;
								break 'b42;
							}
						}
						v426 = if any(&v111) { v425 } else { v112 };
						v59 = v426;
						break 'b3;
					}
				}
			}
		}
	}
	return v59;
}


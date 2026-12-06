//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `po_price`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9eb35026f6e56306(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<2>) {
	let mut v4: R<1>;
	let mut v15: R<1>;
	let mut v20: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: R<2>;
	let mut v326: u64;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v320: u64;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v321: u64;
	let mut v51: R<1>;
	let mut v52: u32;
	let mut v56: u64;
	let mut v57: u32;
	let mut v58: R<1>;
	let mut v59: u32;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: u32;
	let mut v71: u64;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v95: R<1>;
	let mut v101: u64;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v322: u64;
	let mut v113: R<2>;
	let mut v323: u64;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v121: R<2>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<2>;
	let mut v324: u64;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v155: R<1>;
	let mut v156: R<2>;
	let mut v157: R<1>;
	let mut v161: R<2>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v171: R<1>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v177: R<2>;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v209: u64;
	let mut v199: R<1>;
	let mut v202: R<2>;
	let mut v205: R<1>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v330: u64;
	let mut v215: R<2>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v220: R<1>;
	let mut v223: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v230: R<2>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v243: R<1>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v331: u64;
	let mut v251: R<1>;
	let mut v253: R<1>;
	let mut v256: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v263: R<2>;
	let mut v276: R<1>;
	let mut v279: R<2>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v284: R<2>;
	let mut v264: R<2>;
	let mut v265: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v271: R<2>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v297: R<2>;
	let mut v299: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v309: R<2>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: bool;
	'b3: {
		v4 = k;
		v15 = R([vdupq_n_u32(0); 1]);
		v20 = 0u64;
		v28 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a1 as u64)) as *const u64).read_unaligned();
		v32 = fla((fp as u64).wrapping_add(11520), 4);
		v326 = (fp as u64).wrapping_add(11520);
		{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v4, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(128) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v4, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
		v34 = fla((fp as u64).wrapping_add(11776), 4);
		{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v4, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v4, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
		v36 = fla((fp as u64).wrapping_add(12032), 4);
		{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v4, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v4, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
		v38 = fla((fp as u64).wrapping_add(12288), 4);
		{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v4, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(128) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v4, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
		v40 = fla((fp as u64).wrapping_add(12544), 4);
		{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v4, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(128) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v4, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
		v42 = fla((fp as u64).wrapping_add(12800), 4);
		{ let v = splat(0u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v4, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
		v44 = fla((fp as u64).wrapping_add(12928), 4);
		{ let v = splat(0u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12928)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v4, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12928)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
		v46 = i136a96183ccbf781(cx, fp.wrapping_add(19456), v4, a0, a1, a2);
		v47 = fla((fp as u64).wrapping_add(13312), 4);
		v320 = (fp as u64).wrapping_add(13312);
		v48 = ia253a0789b8b7f86(cx, fp.wrapping_add(19456), v4, splat64(a0 as u64), splat64(a1 as u64), splat(a2 as u32), a3, v320);
		v49 = fla((fp as u64).wrapping_add(14080), 4);
		v321 = (fp as u64).wrapping_add(14080);
		{ let v = splat(4294967295u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v4, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
		v51 = i3d28d2fb76074ce7(cx, fp.wrapping_add(19456), v4, splat64(a0 as u64), splat64(a1 as u64), splat(a2 as u32), a3, v321);
		v52 = v30.wrapping_add(1448u32);
		v56 = v28.wrapping_add(((v52.wrapping_add(4u32.wrapping_mul(a2)) as u64)));
		v57 = (((v56 as u64)) as *const u32).read_unaligned();
		v58 = ceq_r(splat(v57 as u32), v48);
		v59 = (((v56 as u64)) as *const u32).read_unaligned();
		v61 = cne_r(v51, splat(4294967295u32 as u32));
		v62 = bic_r(v4, v61);
		v65 = ceq_r(splat(v59 as u32), orr_r(v48, bsl_r(v62, splat(0u32 as u32), splat(2147483648u32 as u32))));
		v66 = v30.wrapping_add(936u32);
		v71 = (((v28.wrapping_add(((v66.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
		v72 = i8b006707db9a9874(cx, fp.wrapping_add(19456), v4, a0, a1, a2);
		v73 = ceq_r(v72, R([vdupq_n_u32(0); 1]));
		v74 = v73;
		v75 = and_r(v4, v74);
		v76 = any(&v75);
		if v76 {
			v78 = i1d48c8791a5c1ee6(cx, fp.wrapping_add(19456), v75, a0, a1, a2);
			v79 = i3e2acf600683c08c(cx, fp.wrapping_add(19456), v75, v31, v78);
			v80 = bsl_r(v75, v79, v73);
			v83 = v80;
			break 'b3;
		} else {
			v83 = v73;
			break 'b3;
		}
	}
	'b8: {
		v84 = v83;
		v85 = and_r(v4, v84);
		v86 = any(&v85);
		if v86 {
			'b9: {
				{ let v = splat(1u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12928)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v85, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12928)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
				v89 = v58;
				v90 = and_r(v85, v89);
				v91 = bic_r(v85, v89);
				if ((v71 < 65536u64)) {
					v101 = v71;
					break 'b9;
				} else {
					v101 = 65536u64;
					break 'b9;
				}
			}
			{ let v: R<2> = bsl_w(v91, splat64(65536u64 as u64), splat64(v101 as u64)); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v85, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v85, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
			{ let v = orr_r(bsl_r(v91, splat(5u32 as u32), splat(7u32 as u32)), splat(128u32 as u32)); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v85, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
			v107 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
			{ let v: R<2> = v107; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v85, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v85, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
			v109 = fla((fp as u64).wrapping_add(17920), 4);
			cpyw((fp as u64).wrapping_add(17920), (fp as u64).wrapping_add(11520), &v85, 48);
			v95 = v85;
			break 'b8;
		} else {
			v95 = v15;
			break 'b8;
		}
	}
	v96 = bic_r(v4, v95);
	v97 = any(&v96);
	if v97 {
		'b14: {
			v112 = fla((fp as u64).wrapping_add(15360), 4);
			v322 = (fp as u64).wrapping_add(15360);
			v113 = fla((fp as u64).wrapping_add(15616), 4);
			v323 = (fp as u64).wrapping_add(15616);
			v114 = i3ab1ec58b5e05c2f(cx, fp.wrapping_add(19456), v96, splat64(a0 as u64), splat64(a1 as u64), splat(a2 as u32), v322, v323);
			v115 = ceq_r(v114, splat(4294967295u32 as u32));
			v116 = v115;
			v117 = and_r(v96, v116);
			v118 = any(&v117);
			if v118 {
				v121 = iafff788295b6536e(cx, fp.wrapping_add(19456), v117, a0, a1, a2);
				v122 = i136a96183ccbf781(cx, fp.wrapping_add(19456), v117, a0, a1, a2);
				v123 = i739bcc51bf7f2e50(cx, fp.wrapping_add(19456), v117, v31, v121, v122);
				v125 = bsl_r(v117, cne_r(v123, splat(4294967295u32 as u32)), v115);
				v128 = v125;
				break 'b14;
			} else {
				v128 = v115;
				break 'b14;
			}
		}
		v129 = v128;
		v130 = and_r(v96, v129);
		v131 = fla((fp as u64).wrapping_add(17920), 4);
		cpyw((fp as u64).wrapping_add(17920), (fp as u64).wrapping_add(11520), &v130, 48);
		v133 = orr_r(v95, v130);
		v134 = bic_r(v96, v133);
		v135 = any(&v134);
		if v135 {
			'b19: {
				v137 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(16 * r))));
				v139 = cne_r(v137, splat(4294967295u32 as u32));
				v140 = and_r(v134, v139);
				v141 = bic_r(v134, v139);
				v142 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(16 * r))));
				v143 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(16 * r))));
				v144 = bsl_r(v141, v143, v142);
				v145 = fla((fp as u64).wrapping_add(13568), 4);
				v324 = (fp as u64).wrapping_add(13568);
				v146 = i34f3c3372270dac3(cx, fp.wrapping_add(19456), v134, v46, v48, v324);
				{ let v = splat(1u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12928)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v134, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12928)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
				v148 = i13db9087e38e45ad(cx, fp.wrapping_add(19456), v134, a0, v144, 0u64, 0u32);
				{ let v: R<2> = v148; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v134, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(128) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v134, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
				v150 = and_r(v134, v61);
				v151 = bic_r(v134, v61);
				v152 = any(&v150);
				if v152 {
					v155 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(16 * r))));
					v156 = cat_w(v155, R([vdupq_n_u32(0); 1]));
					v157 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13568)).wrapping_add(0) as *const u32).add(16 * r))));
					v161 = orr_r(v146, shlv64(v156, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v157), R([vdupq_n_u32(0); 1]))), splat(63))));
					v162 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13568)).wrapping_add(0) as *const u32).add(16 * r))));
					v163 = add_r(v162, splat(1u32 as u32));
					v164 = add64(v32, splat64(1024u64 as u64));
					v165 = ib823a071d519a2ba(cx, fp.wrapping_add(19456), v150, splat64(a0 as u64), v144, v161, v163, v326.wrapping_add(1024u64));
					v168 = v165;
					break 'b19;
				} else {
					v168 = splat64(v20 as u64);
					break 'b19;
				}
			}
			'b22: {
				v169 = any(&v151);
				if v169 {
					v171 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13568)).wrapping_add(0) as *const u32).add(16 * r))));
					v172 = add64(v32, splat64(1024u64 as u64));
					v173 = ib823a071d519a2ba(cx, fp.wrapping_add(19456), v151, splat64(a0 as u64), v144, v146, v171, v326.wrapping_add(1024u64));
					v174 = bsl_w(v151, v173, v168);
					v177 = v174;
					break 'b22;
				} else {
					v177 = v168;
					break 'b22;
				}
			}
			'b27: {
				{ let v: R<2> = v177; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v134, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(128) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v134, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
				v179 = i8b006707db9a9874(cx, fp.wrapping_add(19456), v134, a0, a1, a2);
				v181 = ceq_r(v179, R([vdupq_n_u32(0); 1]));
				v182 = and_r(v134, v181);
				v183 = any(&v182);
				if v183 {
					'b30: {
						{ let v: R<2> = splat64(65536u64 as u64); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v182, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v182, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
						{ let v = splat(5u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v182, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
						v187 = v58;
						v188 = and_r(v182, v187);
						v189 = any(&v188);
						if v189 {
							'b33: {
								if ((v71 < 65536u64)) {
									v209 = v71;
									break 'b33;
								} else {
									v209 = 65536u64;
									break 'b33;
								}
							}
							{ let v: R<2> = splat64(v209 as u64); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v188, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v188, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
							{ let v = splat(7u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v188, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
							break 'b30;
						} else {
							break 'b30;
						}
					}
					v199 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(16 * r))));
					{ let v = orr_r(v199, splat(128u32 as u32)); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v182, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v202 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
					{ let v: R<2> = v202; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v182, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v182, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
					cpyw((fp as u64).wrapping_add(17920), (fp as u64).wrapping_add(11520), &v182, 48);
					v205 = orr_r(v133, v182);
					v192 = v205;
					break 'b27;
				} else {
					v192 = v133;
					break 'b27;
				}
			}
			v193 = bic_r(v134, v192);
			v194 = any(&v193);
			if v194 {
				'b38: {
					v213 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
					v214 = fla((fp as u64).wrapping_add(16384), 4);
					v330 = (fp as u64).wrapping_add(16384);
					v215 = ia497c800940ffdd4(cx, fp.wrapping_add(19456), v193, splat64(a0 as u64), splat64(a1 as u64), splat(a2 as u32), v144, v48, v213, v330);
					v216 = v65;
					v217 = bic_r(v193, v216);
					{ let v: R<2> = bsl_w(v217, v215, splat64(v71 as u64)); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v193, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v193, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
					v220 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(16384)).wrapping_add(0) as *const u32).add(16 * r))));
					{ let v = bsl_r(v217, v220, splat(7u32 as u32)); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v193, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
					v223 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13312)).wrapping_add(0) as *const u32).add(16 * r))));
					v225 = cne_r(v223, splat(0u32 as u32));
					v226 = and_r(v193, v225);
					v227 = any(&v226);
					if v227 {
						'b39: {
							v230 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
							v232 = lt64(splat64(65536u64 as u64), v230);
							v233 = and_r(v226, v232);
							v234 = any(&v233);
							if v234 {
								{ let v: R<2> = splat64(65536u64 as u64); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v233, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v233, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
								break 'b39;
							} else {
								break 'b39;
							}
						}
						v243 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(16 * r))));
						{ let v = orr_r(v243, splat(128u32 as u32)); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v226, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
						break 'b38;
					} else {
						break 'b38;
					}
				}
				'b44: {
					v237 = and_r(v193, v61);
					v238 = any(&v237);
					if v238 {
						v249 = orr_r(a3, splat64(1u64.wrapping_shl(((a2 as u64)) as u32) as u64));
						v250 = fla((fp as u64).wrapping_add(17152), 4);
						v331 = (fp as u64).wrapping_add(17152);
						v251 = ia253a0789b8b7f86(cx, fp.wrapping_add(19456), v237, splat64(a0 as u64), splat64(a1 as u64), v51, v249, v331);
						v253 = add_r(splat(v52 as u32), mul_r(splat(4u32 as u32), v51));
						v256 = ldg_u32_o((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v237, v253), 1);
						v258 = ceq_r(v256, v251);
						v259 = and_r(v237, v258);
						v260 = any(&v259);
						if v260 {
							v276 = add_r(splat(v66 as u32), mul_r(splat(8u32 as u32), v51));
							v279 = ldg_u64_o((0u64.wrapping_add((v28 as u64))) as *const u8, ix_on(v259, v276), 1);
							v281 = lt64(v279, splat64(65536u64 as u64));
							v282 = bic_r(v259, v281);
							v284 = bsl_w(v259, bsl_w(v282, splat64(65536u64 as u64), v279), splat64(65536u64 as u64));
							v263 = v284;
							break 'b44;
						} else {
							v263 = splat64(65536u64 as u64);
							break 'b44;
						}
					} else {
						v263 = splat64(65536u64 as u64);
						break 'b44;
					}
				}
				'b47: {
					v264 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(0) as *const u32).add(16 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11776)).wrapping_add(128) as *const u32).add(16 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
					v265 = ge64(splat64(4294967295u64 as u64), v264);
					v268 = and_r(v265, ge64(splat64(4294967295u64 as u64), v263));
					v269 = and_r(v193, v268);
					v271 = shr64(mul64(v264, v263), (16u64 as u32) % 64);
					v272 = bic_r(v193, v269);
					v273 = any(&v272);
					if v273 {
						v288 = ge64(v264, v263);
						v289 = bic_r(v272, v288);
						v290 = bsl_w(v289, v263, v264);
						v291 = bsl_w(v289, v264, v263);
						v293 = i7c6e1ab0a97d014c(cx, fp.wrapping_add(20992), v272, shr64(v290, (16u64 as u32) % 64), v291);
						v294 = bsl_w(v272, v293, v271);
						v297 = v294;
						break 'b47;
					} else {
						v297 = v271;
						break 'b47;
					}
				}
				'b50: {
					{ let v: R<2> = v297; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v193, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v193, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
					v299 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(13312)).wrapping_add(0) as *const u32).add(16 * r))));
					v301 = cne_r(v299, splat(0u32 as u32));
					v302 = bic_r(v193, v301);
					v303 = any(&v302);
					if v303 {
						v305 = i43e6d199843772c4(cx, fp.wrapping_add(19456), v302, a0, a1, a2, a3, v215);
						v306 = bsl_w(v302, v305, splat64(18446744073709551615u64 as u64));
						v309 = v306;
						break 'b50;
					} else {
						v309 = splat64(18446744073709551615u64 as u64);
						break 'b50;
					}
				}
				'b53: {
					v311 = ne64(v309, splat64(18446744073709551615u64 as u64));
					v312 = and_r(v193, v311);
					v313 = any(&v312);
					if v313 {
						{ let v: R<2> = v309; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v312, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *const u32).add(16 * r)))); let w: R<1> = bsl_r(v312, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(12032)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
						break 'b53;
					} else {
						break 'b53;
					}
				}
				cpyw((fp as u64).wrapping_add(17920), (fp as u64).wrapping_add(11520), &v193, 48);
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

/// `ch_next_step`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9eb7279d62983219(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<2>, a5: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v14: u32;
	let mut v40: R<1>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v38: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v103: R<1>;
	'b3: {
		v2 = k;
		v14 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v14 == 4294967295u32)) {
			v40 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v18 = fla((fp as u64).wrapping_add(8960), 376);
			v19 = fla((fp as u64).wrapping_add(41216), 376);
			v20 = (fp as u64).wrapping_add(53248);
			i81813b3c17175077(cx, fp.wrapping_add(77824), v2, a0, v14);
			v22 = (fp as u64).wrapping_add(95744);
			core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 376);
			cpy(at((fp as u64).wrapping_add(41216), iota(0), 376), [(v20 as u64); 16], &v2, 376);
			v25 = fla((fp as u64).wrapping_add(41520), 376);
			stj_u32(v2, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(41520)).wrapping_add(j as u64 * 376)) as *mut u8);
			v27 = fla((fp as u64).wrapping_add(41496), 376);
			stj_u64(v2, splat64(16u64 as u64), |j| (((fp as u64).wrapping_add(41496)).wrapping_add(j as u64 * 376)) as *mut u8);
			v29 = fla((fp as u64).wrapping_add(41480), 376);
			stj_u64(v2, a1, |j| (((fp as u64).wrapping_add(41480)).wrapping_add(j as u64 * 376)) as *mut u8);
			v31 = fla((fp as u64).wrapping_add(41488), 376);
			stj_u64(v2, a2, |j| (((fp as u64).wrapping_add(41488)).wrapping_add(j as u64 * 376)) as *mut u8);
			v33 = fla((fp as u64).wrapping_add(65536), 376);
			cpyb((fp as u64).wrapping_add(65536), (fp as u64).wrapping_add(41216), &v2, 376);
			v35 = fla((fp as u64).wrapping_add(20992), 376);
			cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(65536), &v2, 376);
			cpyb((fp as u64).wrapping_add(8960), (fp as u64).wrapping_add(20992), &v2, 376);
			v38 = i60afb53d0346c994(cx, fp.wrapping_add(34304), v2, v18);
			(v42, v43, v44, v45, v46) = (v2, v38, splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			'l4: loop {
				v47 = any(&v42);
				if v47 {
					v50 = cne_r(v43, splat(4294967295u32 as u32));
					v51 = and_r(v42, v50);
					v52 = any(&v51);
					if v52 {
						'b11: {
							v55 = ib970d53ed4c37558(cx, fp.wrapping_add(34304), v51, a0, splat(v14 as u32), v43, splat(2u32 as u32));
							v56 = ib970d53ed4c37558(cx, fp.wrapping_add(34304), v51, a0, splat(v14 as u32), v43, splat(3u32 as u32));
							v57 = ceq_r(a3, R([vdupq_n_u32(0); 1]));
							v58 = v57;
							v59 = and_r(v51, v58);
							v60 = any(&v59);
							if v60 {
								v63 = lt64s(a4, v55);
								v64 = eq64(a4, v55);
								v69 = bsl_r(v59, ceq_r(orr_r(v63, and_r(v64, lt64s(a5, v56))), R([vdupq_n_u32(0); 1])), v57);
								v72 = v69;
								break 'b11;
							} else {
								v72 = v57;
								break 'b11;
							}
						}
						'b16: {
							v73 = v72;
							v74 = and_r(v51, v73);
							v75 = bic_r(v51, v74);
							v76 = any(&v75);
							if v76 {
								'b17: {
									v78 = ceq_r(v44, splat(4294967295u32 as u32));
									v79 = v78;
									v80 = bic_r(v75, v79);
									v81 = any(&v80);
									if v81 {
										v88 = lt64s(v55, v45);
										v89 = eq64(v55, v45);
										v93 = bsl_r(v80, orr_r(v88, and_r(v89, lt64s(v56, v46))), v78);
										v96 = v93;
										break 'b17;
									} else {
										v96 = v78;
										break 'b17;
									}
								}
								v97 = v96;
								v98 = and_r(v75, v97);
								v99 = bsl_r(v98, v43, v44);
								v100 = bsl_w(v98, v55, v45);
								v101 = bsl_w(v98, v56, v46);
								(v84, v85, v86) = (v99, v100, v101);
								break 'b16;
							} else {
								(v84, v85, v86) = (v44, v45, v46);
								break 'b16;
							}
						}
						if v52 {
							v103 = i60afb53d0346c994(cx, fp.wrapping_add(34304), v51, v18);
							(v42, v43, v44, v45, v46) = (v51, v103, v84, v85, v86);
							continue 'l4;
						} else {
							v40 = v84;
							break 'b3;
						}
					} else {
						v40 = v44;
						break 'b3;
					}
				} else {
					v40 = v44;
					break 'b3;
				}
			}
		}
	}
	return v40;
}

/// `house_clear_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9ed71fb60b9d55f1(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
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
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(20480), v6);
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
				v68 = i5cbde5dde234a015(cx, fp.wrapping_add(27136), v60, v66);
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
								v142 = idfa918bd8b88263f(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `layer_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9ed97bdfbfe94ba1(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v154: R<1>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	'b3: {
		v16 = k;
		v19 = R([vdupq_n_u32(0); 1]);
		v38 = i7ff1abb7f3b124a0(cx, fp.wrapping_add(11264), v16, a0, a1);
		v39 = i01e04e347b5ca260(cx, fp.wrapping_add(11264), v16, a0);
		v41 = lda_u32(add64(v38, splat64(328u64 as u64)), v16);
		v43 = ceq_r(v41, splat(810440018u32 as u32));
		v44 = and_r(v16, v43);
		v45 = any(&v44);
		if v45 {
			v48 = lda_u32(add64(v38, splat64(64u64 as u64)), v44);
			v49 = ceq_r(v48, splat(809911634u32 as u32));
			v50 = v49;
			v51 = and_r(v44, v50);
			v53 = lda_u32(add64(v38, splat64(68u64 as u64)), v51);
			v56 = and_r(v49, cgt_r(v53, splat(0u32 as u32)));
			v57 = and_r(v44, v56);
			v58 = bic_r(v44, v56);
			v60 = lda_u32(add64(v38, splat64(72u64 as u64)), v57);
			v61 = bsl_r(v58, splat(4294967295u32 as u32), v60);
			v62 = i5d606e96ba9cc048(cx, fp.wrapping_add(11264), v44, a0, v61);
			v64 = lda_u32(add64(v38, splat64(336u64 as u64)), v44);
			v66 = lda_u32(add64(v38, splat64(332u64 as u64)), v44);
			v68 = clt_r(v64, v66);
			v69 = bic_r(v44, v68);
			v71 = add_r(v62, bsl_r(v69, v66, v64));
			v72 = add64(v38, splat64(344u64 as u64));
			v73 = lda_u32(v72, v44);
			v75 = lda_u32(add64(v38, splat64(348u64 as u64)), v44);
			v76 = add64(v72, splat64(48u64 as u64));
			v77 = fla((fp as u64).wrapping_add(8704), 80);
			stj_u64(v44, v38, |j| (((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v44, v38, |j| (((fp as u64).wrapping_add(8704).wrapping_add(8u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v44, v38, |j| (((fp as u64).wrapping_add(8704).wrapping_add(16u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v44, v76, |j| (((fp as u64).wrapping_add(8704).wrapping_add(24u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v44, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(8704).wrapping_add(32u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v44, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(8704).wrapping_add(40u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v44, v62, |j| (((fp as u64).wrapping_add(8704).wrapping_add(44u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v44, v71, |j| (((fp as u64).wrapping_add(8704).wrapping_add(48u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v44, v61, |j| (((fp as u64).wrapping_add(8704).wrapping_add(52u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v44, v73, |j| (((fp as u64).wrapping_add(8704).wrapping_add(56u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v44, v75, |j| (((fp as u64).wrapping_add(8704).wrapping_add(60u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u8(v44, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(8704).wrapping_add(64u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v44, v39, |j| (((fp as u64).wrapping_add(8704).wrapping_add(72u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			v106 = v44;
			break 'b3;
		} else {
			v106 = v19;
			break 'b3;
		}
	}
	v107 = bic_r(v16, v106);
	v108 = any(&v107);
	if v108 {
		v111 = lda_u64(add64(v38, splat64(336u64 as u64)), v107);
		v113 = add64(v38, v111);
		v115 = lda_u64(add64(v38, splat64(344u64 as u64)), v107);
		v117 = add64(v38, v115);
		v119 = lda_u64(add64(v38, splat64(352u64 as u64)), v107);
		v121 = add64(v38, v119);
		v123 = lda_u32(add64(v113, splat64(8u64 as u64)), v107);
		v125 = lda_u32(add64(v38, splat64(444u64 as u64)), v107);
		v126 = cne_r(v125, splat(0u32 as u32));
		v127 = v126;
		v128 = and_r(v107, v127);
		v129 = add64(v38, splat64(392u64 as u64));
		v130 = lda_u64(v129, v128);
		v133 = and_r(v126, ne64(v130, splat64(0u64 as u64)));
		v134 = and_r(v107, v133);
		v135 = bic_r(v107, v133);
		v136 = lda_u64(v129, v134);
		v139 = bsl_w(v135, splat64(0u64 as u64), add64(v38, v136));
		v140 = ib3620f85b849fb06(cx, fp.wrapping_add(11264), v107, v38);
		v142 = lda_u32(add64(v113, splat64(4u64 as u64)), v107);
		v145 = cne_r(and_r(v142, splat(64u32 as u32)), splat(0u32 as u32));
		v146 = and_r(v107, v145);
		v147 = bic_r(v107, v145);
		v149 = lda_u32(add64(v113, splat64(208u64 as u64)), v146);
		v150 = bsl_r(v147, splat(4294967295u32 as u32), v149);
		v151 = add64(v38, splat64(432u64 as u64));
		v152 = lda_u32(v151, v107);
		v154 = lda_u32(add64(v38, splat64(436u64 as u64)), v107);
		v155 = add64(v151, splat64(48u64 as u64));
		v156 = fla((fp as u64).wrapping_add(8704), 80);
		stj_u64(v107, v113, |j| (((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v107, v117, |j| (((fp as u64).wrapping_add(8704).wrapping_add(8u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v107, v121, |j| (((fp as u64).wrapping_add(8704).wrapping_add(16u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v107, v155, |j| (((fp as u64).wrapping_add(8704).wrapping_add(24u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v107, v139, |j| (((fp as u64).wrapping_add(8704).wrapping_add(32u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v107, v125, |j| (((fp as u64).wrapping_add(8704).wrapping_add(40u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v107, v123, |j| (((fp as u64).wrapping_add(8704).wrapping_add(44u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v107, v140, |j| (((fp as u64).wrapping_add(8704).wrapping_add(48u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v107, v150, |j| (((fp as u64).wrapping_add(8704).wrapping_add(52u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v107, v152, |j| (((fp as u64).wrapping_add(8704).wrapping_add(56u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v107, v154, |j| (((fp as u64).wrapping_add(8704).wrapping_add(60u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u8(v107, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(8704).wrapping_add(64u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v107, v39, |j| (((fp as u64).wrapping_add(8704).wrapping_add(72u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		return ;
	} else {
		return ;
	}
}

/// `rr_next`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f378b0484a5d204(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	v0 = k;
	v7 = a0.wrapping_add(8u64);
	v8 = (((v7 as u64)) as *const u64).read_unaligned();
	v9 = a0.wrapping_add(40u64);
	v10 = (((v7 as u64)) as *const u64).read_unaligned();
	v11 = i930f32abfa34951a(cx, fp.wrapping_add(1536), v0, v8, v9, v10, a2);
	v12 = (((v7 as u64)) as *const u64).read_unaligned();
	v13 = (((v7 as u64)) as *const u64).read_unaligned();
	v14 = i930f32abfa34951a(cx, fp.wrapping_add(1536), v0, v12, v9, v13, a1);
	v16 = clt_r(v11, v14);
	v17 = bic_r(v0, v16);
	return bsl_r(v17, splat(4294967295u32 as u32), v11);
}

/// `desc_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f3fee2b13e40aea(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v15: R<1>;
	let mut v16: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v25: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v47: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	'b4: {
		v2 = k;
		v9 = (l64(a0)[first(&v2) & 15] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = any(&v12);
		if v13 {
			v15 = lda_u32_o(a0, v2);
			v16 = add64(a0, splat64(8u64 as u64));
			(v22, v23, v24) = (v2, splat(0u32 as u32), v15);
			'l3: loop {
				'b9: {
					v25 = any(&v22);
					if v25 {
						v41 = clt_r(v23, v24);
						v42 = and_r(v22, v41);
						v43 = any(&v42);
						if v43 {
							v47 = R(core::array::from_fn(|r| vshlq_u32(add_r(v23, v24).0[r], vdupq_n_s32(-1))));
							v51 = lda_u32(add64(v16, mul64(cat_w(v47, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64))), v42);
							v53 = clt_r(v51, a1);
							v54 = and_r(v42, v53);
							v55 = bic_r(v42, v53);
							v57 = bsl_r(v54, add_r(v47, splat(1u32 as u32)), v23);
							v58 = bsl_r(v55, v47, v24);
							(v22, v23, v24) = (v42, v57, v58);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v27 = clt_r(v23, v15);
				v28 = v27;
				v29 = and_r(v2, v28);
				v32 = add64(v16, mul64(cat_w(v23, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
				v33 = lda_u32_o(v32, v29);
				v36 = and_r(v27, ceq_r(v33, a1));
				v37 = bic_r(v2, v36);
				v38 = bsl_w(v37, splat64(0u64 as u64), v32);
				v20 = v38;
				break 'b4;
			}
		} else {
			v18 = i8221a142766d4a0c(cx, fp.wrapping_add(0), v2, v9, a1);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `phase_ixopen`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9fa5e30f43c427b9(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v2: R<1>;
	let mut v7: R<1>;
	let mut v17: u32;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v30: u32;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v53: R<1>;
	let mut v54: u32;
	let mut v55: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v73: R<2>;
	let mut v75: u64;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: u64;
	let mut v79: R<2>;
	let mut v81: u64;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v90: u32;
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v110: R<2>;
	let mut v111: R<1>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v118: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<2>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v135: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<2>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v165: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<2>;
	let mut v177: u64;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v188: R<1>;
	let mut v144: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v192: R<1>;
	let mut v196: R<1>;
	let mut v199: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v252: u32;
	let mut v204: R<2>;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v210: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v230: R<1>;
	let mut v232: R<2>;
	let mut v233: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	v2 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v17 = 0u32;
	v26 = fla((fp as u64).wrapping_add(256), 480);
	cpy(at((fp as u64).wrapping_add(256), iota(0), 480), l64(a1), &v2, 480);
	(v29, v30, v31) = (v2, 0u32, v7);
	'l1: loop {
		v32 = any(&v29);
		if v32 {
			v34 = ld_u32(((fp as u64).wrapping_add(256)) as *const u8, iota(0), 480);
			v36 = clt_r(splat(v30 as u32), v34);
			v37 = and_r(v29, v36);
			v38 = any(&v37);
			if v38 {
				v41 = i0d4daac7b98816d6(cx, fp.wrapping_add(18944), v37, splat64(a0 as u64), v26, splat(v30 as u32));
				v42 = add64(v26, splat64(16u64 as u64));
				v43 = (v30 as u64);
				v44 = v43.wrapping_mul(4u64);
				v46 = ld_u32(((fp as u64).wrapping_add(256).wrapping_add(16u64).wrapping_add((v44 as u64))) as *const u8, iota(0), 480);
				v47 = add_r(v41, splat(0u32 as u32));
				{ let i = words1(v47); stj_u32(v37, v46, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				(v53, v54) = (v37, 0u32);
				'l6: loop {
					'b11: {
						v55 = any(&v53);
						if v55 {
							v66 = clt_r(splat(v54 as u32), v46);
							v67 = and_r(v53, v66);
							v68 = any(&v67);
							if v68 {
								v73 = add64(add64(splat64(a0 as u64), cat_w(v41, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
								v75 = (2u32.wrapping_mul(v54) as u64);
								v76 = add64(v73, splat64(v75 as u64));
								v77 = add64(v26, splat64(56u64 as u64));
								v78 = v43.wrapping_mul(32u64);
								v79 = add64(v77, splat64(v78 as u64));
								v81 = ((v54 as u64)).wrapping_mul(4u64);
								v83 = ld_u32(((fp as u64).wrapping_add(256).wrapping_add(56u64).wrapping_add((v78 as u64)).wrapping_add((v81 as u64))) as *const u8, iota(0), 480);
								{ let i = words1(v41); stj_u16(v67, and_r(v83, splat(0xffff)), |j| ((0u64.wrapping_add((a0 as u64)).wrapping_add(8u64).wrapping_add((v75 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v86 = bic_r(v67, v31);
								v87 = any(&v86);
								if v87 {
									v90 = v54.wrapping_add(1u32);
									(v53, v54) = (v86, v90);
									continue 'l6;
								} else {
									break 'b11;
								}
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					'b18: {
						v57 = bic_r(v37, v31);
						v58 = fla((fp as u64).wrapping_add(260), 480);
						v59 = ld_u32(((fp as u64).wrapping_add(260)) as *const u8, iota(0), 480);
						v61 = cge_r(splat(v30 as u32), v59);
						v62 = and_r(v57, v61);
						v63 = any(&v62);
						if v63 {
							'b19: {
								v95 = ld_u32(((fp as u64).wrapping_add(256).wrapping_add(36u64).wrapping_add((v44 as u64))) as *const u8, iota(0), 480);
								v98 = cne_r(and_r(v95, splat(2u32 as u32)), splat(0u32 as u32));
								v99 = and_r(v62, v98);
								v100 = bic_r(v62, v98);
								v101 = any(&v99);
								if v101 {
									v110 = fla((fp as u64).wrapping_add(476), 480);
									v111 = ld_u32(((fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
									v114 = R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v111, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6))));
									v117 = v114;
									break 'b19;
								} else {
									v117 = splat(v17 as u32);
									break 'b19;
								}
							}
							v118 = bsl_r(v100, splat(0u32 as u32), v117);
							v121 = cne_r(and_r(v95, splat(4u32 as u32)), splat(0u32 as u32));
							v122 = and_r(v62, v121);
							v123 = bic_r(v62, v121);
							v124 = fla((fp as u64).wrapping_add(476), 480);
							v125 = ld_u32(((fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
							v126 = bsl_r(v123, splat(0u32 as u32), v125);
							v127 = ld_u32(((fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
							v129 = iafc0bca12cf658e0(cx, fp.wrapping_add(18944), v62, a2, 1u32, mul_r(splat(4u32 as u32), v127), splat(8u32 as u32));
							v131 = i6a89911faf4b158a(cx, fp.wrapping_add(18944), v62, a2, 1u32, mul_r(splat(8u32 as u32), v118), 8u32);
							v132 = i6a89911faf4b158a(cx, fp.wrapping_add(18944), v62, a2, 1u32, v126, 8u32);
							v133 = ceq_r(v129, splat(4294967295u32 as u32));
							v135 = orr_r(v133, ceq_r(v131, splat(4294967295u32 as u32)));
							v138 = orr_r(v135, ceq_r(v132, splat(4294967295u32 as u32)));
							v139 = and_r(v62, v138);
							v140 = orr_r(v31, v139);
							v141 = bic_r(v62, v140);
							v142 = any(&v141);
							if v142 {
								v144 = add_r(v41, splat(4u32 as u32));
								{ let i = words1(v144); stj_u32(v141, splat(2u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v148 = add_r(v41, splat(40u32 as u32));
								v149 = ld_u32(((fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
								i40bde13271f4a668(cx, fp.wrapping_add(18944), v141, a0, v148, v129, v149, 4u32);
								i40bde13271f4a668(cx, fp.wrapping_add(18944), v141, a0, add_r(v41, splat(56u32 as u32)), v131, v118, 8u32);
								i40bde13271f4a668(cx, fp.wrapping_add(18944), v141, a0, add_r(v41, splat(72u32 as u32)), v132, v126, 1u32);
								(v104, v105) = (v141, v140);
								break 'b18;
							} else {
								(v104, v105) = (v7, v140);
								break 'b18;
							}
						} else {
							(v104, v105) = (v7, v31);
							break 'b18;
						}
					}
					'b26: {
						v106 = bic_r(v57, v104);
						v107 = bic_r(v106, v105);
						v108 = any(&v107);
						if v108 {
							'b27: {
								v157 = ceq_r(v46, splat(1u32 as u32));
								v158 = v157;
								v159 = and_r(v107, v158);
								v160 = fla((fp as u64).wrapping_add(472), 480);
								v161 = ld_u32(((fp as u64).wrapping_add(472)) as *const u8, iota(0), 480);
								v162 = add_r(v161, splat(32u32 as u32));
								v165 = ld_u32(base_on(&v159, 0u64.wrapping_add((a0 as u64))), ix_on(v159, v162), 1);
								v167 = and_r(v157, ceq_r(v165, splat(1u32 as u32)));
								v168 = v167;
								v169 = and_r(v107, v168);
								v170 = ld_u32(((fp as u64).wrapping_add(472)) as *const u8, iota(0), 480);
								v174 = ld_u16(base_on(&v169, 0u64.wrapping_add((a0 as u64)).wrapping_add(16u64)), ix_on(v169, v170), 1);
								v175 = v174;
								v176 = add64(v26, splat64(56u64 as u64));
								v177 = v43.wrapping_mul(32u64);
								v180 = ld_u32(((fp as u64).wrapping_add(256).wrapping_add(56u64).wrapping_add((v177 as u64)).wrapping_add(0u64)) as *const u8, iota(0), 480);
								v183 = and_r(v167, ceq_r(v175, v180));
								v184 = and_r(v107, v183);
								v185 = any(&v184);
								if v185 {
									v192 = add_r(v41, splat(4u32 as u32));
									{ let i = words1(v192); stj_u32(v184, splat(1u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v196 = orr_r(v104, v184);
									v199 = v196;
									break 'b27;
								} else {
									v199 = v104;
									break 'b27;
								}
							}
							v200 = bic_r(v107, v199);
							v201 = bic_r(v200, v105);
							v202 = any(&v201);
							if v202 {
								v204 = fla((fp as u64).wrapping_add(484), 480);
								v205 = ld_u32(((fp as u64).wrapping_add(484)) as *const u8, iota(0), 480);
								v208 = iafc0bca12cf658e0(cx, fp.wrapping_add(18944), v201, a2, 1u32, mul_r(splat(4u32 as u32), add_r(v205, splat(1u32 as u32))), splat(8u32 as u32));
								v209 = fla((fp as u64).wrapping_add(476), 480);
								v210 = ld_u32(((fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
								v212 = cgt_r(v210, splat(1u32 as u32));
								v213 = and_r(v201, v212);
								v214 = bic_r(v201, v212);
								v215 = ld_u32(((fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
								v218 = i6a89911faf4b158a(cx, fp.wrapping_add(18944), v201, a2, 1u32, mul_r(splat(8u32 as u32), bsl_r(v214, splat(1u32 as u32), v215)), 8u32);
								v219 = ceq_r(v208, splat(4294967295u32 as u32));
								v222 = orr_r(v219, ceq_r(v218, splat(4294967295u32 as u32)));
								v223 = and_r(v201, v222);
								v224 = orr_r(v105, v223);
								v225 = bic_r(v201, v199);
								v226 = bic_r(v225, v224);
								v227 = any(&v226);
								if v227 {
									v230 = add_r(v41, splat(24u32 as u32));
									v232 = add64(splat64(a0 as u64), cat_w(v230, R([vdupq_n_u32(0); 1])));
									v233 = ld_u32(((fp as u64).wrapping_add(484)) as *const u8, iota(0), 480);
									{ let i = words1(v230); stj_u64(v226, cat_w(sub_r(v233, splat(1u32 as u32)), R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v237 = add_r(v41, splat(32u32 as u32));
									v238 = ld_u32(((fp as u64).wrapping_add(484)) as *const u8, iota(0), 480);
									i40bde13271f4a668(cx, fp.wrapping_add(18944), v226, a0, v237, v208, add_r(v238, splat(1u32 as u32)), 4u32);
									v241 = add_r(v41, splat(40u32 as u32));
									v242 = ld_u32(((fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
									i40bde13271f4a668(cx, fp.wrapping_add(18944), v226, a0, v241, v218, v242, 4u32);
									v244 = add_r(v41, splat(48u32 as u32));
									v245 = ld_u32(((fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
									v247 = add_r(v218, mul_r(splat(4u32 as u32), v245));
									v248 = ld_u32(((fp as u64).wrapping_add(476)) as *const u8, iota(0), 480);
									i40bde13271f4a668(cx, fp.wrapping_add(18944), v226, a0, v244, v247, v248, 4u32);
									v188 = v224;
									break 'b26;
								} else {
									v188 = v224;
									break 'b26;
								}
							} else {
								v188 = v105;
								break 'b26;
							}
						} else {
							v188 = v105;
							break 'b26;
						}
					}
					v189 = bic_r(v37, v188);
					v190 = any(&v189);
					if v190 {
						v252 = v30.wrapping_add(1u32);
						(v29, v30, v31) = (v189, v252, v188);
						continue 'l1;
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
	}
}

/// `own_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9fb8bc2e9d9d330f(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v8: R<1>;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v53: bool;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v84: i64;
	let mut v86: R<1>;
	let mut v92: R<2>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v77: R<1>;
	let mut v119: bool;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v186: R<1>;
	let mut v187: u32;
	let mut v188: R<2>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v121: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v189: bool;
	let mut v146: bool;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v191: R<2>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v207: R<1>;
	let mut v209: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v220: R<1>;
	let mut v221: u32;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v161: R<2>;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v217: u32;
	let mut v224: bool;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v231: R<2>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v239: R<2>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v181: R<1>;
	let mut v253: u32;
	'b5: {
		v8 = k;
		v20 = add64(a1, splat64(48u64 as u64));
		v21 = lda_u32(v20, v8);
		v22 = add64(a1, splat64(44u64 as u64));
		v23 = lda_u32(v22, v8);
		v25 = ceq_r(v21, v23);
		v26 = and_r(v8, v25);
		v27 = bic_r(v8, v26);
		v28 = any(&v27);
		if v28 {
			'b7: {
				v30 = lda_u64(a1, v27);
				v32 = lda_u32_o(add64(v30, splat64(36u64 as u64)), v27);
				v34 = ceq_r(v32, splat(0u32 as u32));
				v35 = and_r(v27, v34);
				v36 = any(&v35);
				if v36 {
					v41 = lda_u32(v22, v35);
					(v49, v50, v51, v52) = (v35, v41, splat(4294967295u32 as u32), v26);
					'l6: loop {
						'b14: {
							v53 = any(&v49);
							if v53 {
								v61 = lda_u32(v20, v49);
								v63 = clt_r(v50, v61);
								v64 = and_r(v49, v63);
								v65 = any(&v64);
								if v65 {
									v68 = ic2a6adbf217b35bf(cx, fp.wrapping_add(12288), v64, a0, a1, v50, a2);
									v69 = v68;
									v70 = and_r(v64, v69);
									v71 = bsl_r(v70, v50, v51);
									v72 = orr_r(v52, v70);
									v73 = bic_r(v64, v72);
									v74 = any(&v73);
									if v74 {
										v77 = add_r(v50, splat(1u32 as u32));
										(v49, v50, v51, v52) = (v73, v77, v71, v72);
										continue 'l6;
									} else {
										(v55, v56) = (v72, v71);
										break 'b14;
									}
								} else {
									(v55, v56) = (v52, v51);
									break 'b14;
								}
							} else {
								(v55, v56) = (v52, v51);
								break 'b14;
							}
						}
						v57 = bic_r(v35, v55);
						v58 = bsl_r(v57, splat(4294967295u32 as u32), v56);
						v59 = orr_r(v55, v57);
						(v44, v45) = (v59, v58);
						break 'b7;
					}
				} else {
					(v44, v45) = (v26, splat(4294967295u32 as u32));
					break 'b7;
				}
			}
			v46 = bic_r(v27, v44);
			v47 = any(&v46);
			if v47 {
				'b20: {
					v80 = lda_u64(a1, v46);
					v81 = lda_u64(a1, v46);
					v84 = (((112u32 & ((!7u32)))) as i64);
					v86 = lda_u32_o(add64(v81, splat64(112u64 as u64)), v46);
					v92 = add64(v80, cat_w((lo::<1, 2>(add64(splat64(v84 as u64), mul64(sx64(v86), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
					v94 = lda_u32(add64(v92, splat64(0u64 as u64)), v46);
					v96 = lda_u32(add64(v92, splat64(4u64 as u64)), v46);
					v98 = cne_r(v96, splat(0u32 as u32));
					v99 = and_r(v46, v98);
					v100 = any(&v99);
					if v100 {
						v104 = lda_u16(add64(v92, splat64(8u64 as u64)), v99);
						v105 = v104;
						v106 = i242ed5b1632b4d14(cx, fp.wrapping_add(12288), v99, a0, a2, v105);
						v107 = lda_u32(v22, v99);
						v108 = lda_u32(v20, v99);
						(v116, v117, v118) = (v99, v107, v108);
						'l19: loop {
							'b27: {
								v119 = any(&v116);
								if v119 {
									v124 = clt_r(v117, v118);
									v125 = and_r(v116, v124);
									v126 = any(&v125);
									if v126 {
										v130 = R(core::array::from_fn(|r| vshlq_u32(add_r(v117, v118).0[r], vdupq_n_s32(-1))));
										v131 = i48914bcf376cec16(cx, fp.wrapping_add(12288), v125, a1, v130, v105);
										v133 = lt64s(v131, v106);
										v134 = and_r(v125, v133);
										v135 = bic_r(v125, v133);
										v137 = bsl_r(v134, add_r(v130, splat(1u32 as u32)), v117);
										v138 = bsl_r(v135, v130, v118);
										v139 = bic_r(v125, v44);
										(v116, v117, v118) = (v139, v137, v138);
										continue 'l19;
									} else {
										break 'b27;
									}
								} else {
									break 'b27;
								}
							}
							v121 = bic_r(v99, v44);
							(v142, v143, v144, v145) = (v121, v117, v45, v44);
							'l29: loop {
								'b39: {
									v146 = any(&v142);
									if v146 {
										'b43: {
											v154 = lda_u32(v20, v142);
											v155 = clt_r(v143, v154);
											v156 = v155;
											v157 = and_r(v142, v156);
											v158 = any(&v157);
											if v158 {
												v161 = i48914bcf376cec16(cx, fp.wrapping_add(12288), v157, a1, v143, v105);
												v163 = bsl_r(v157, eq64(v161, v106), v155);
												v166 = v163;
												break 'b43;
											} else {
												v166 = v155;
												break 'b43;
											}
										}
										v167 = v166;
										v168 = and_r(v142, v167);
										v169 = any(&v168);
										if v169 {
											v171 = ic2a6adbf217b35bf(cx, fp.wrapping_add(12288), v168, a0, a1, v143, a2);
											v172 = v171;
											v173 = and_r(v168, v172);
											v174 = bsl_r(v173, v143, v144);
											v175 = orr_r(v145, v173);
											v176 = bic_r(v168, v175);
											v177 = any(&v176);
											if v177 {
												v181 = bsl_r(v176, add_r(v143, splat(1u32 as u32)), v143);
												(v142, v143, v144, v145) = (v176, v181, v174, v175);
												continue 'l29;
											} else {
												(v148, v149) = (v175, v174);
												break 'b39;
											}
										} else {
											(v148, v149) = (v145, v144);
											break 'b39;
										}
									} else {
										(v148, v149) = (v145, v144);
										break 'b39;
									}
								}
								v150 = bic_r(v121, v148);
								v151 = bsl_r(v150, splat(4294967295u32 as u32), v149);
								v152 = orr_r(v148, v150);
								(v111, v112) = (v152, v151);
								break 'b20;
							}
						}
					} else {
						(v111, v112) = (v44, v45);
						break 'b20;
					}
				}
				v113 = bic_r(v46, v111);
				v114 = any(&v113);
				if v114 {
					(v186, v187, v188) = (v113, 0u32, splat64(2611923443488327891u64 as u64));
					'l28: loop {
						'b36: {
							v189 = any(&v186);
							if v189 {
								v197 = clt_r(splat(v187 as u32), v94);
								v198 = and_r(v186, v197);
								v199 = any(&v198);
								if v199 {
									v202 = lda_u64(a1, v198);
									v203 = add64(v92, splat64(8u64 as u64));
									v207 = lda_u16(add64(v203, splat64(((2u32.wrapping_mul(v187) as u64)) as u64)), v198);
									v209 = i242ed5b1632b4d14(cx, fp.wrapping_add(12288), v198, a0, a2, v207);
									v211 = i799332520f463e16(cx, fp.wrapping_add(12288), v198, v202, 0u32, v188, v209);
									v212 = bsl_w(v198, v211, v188);
									v213 = bic_r(v198, v111);
									v214 = any(&v213);
									if v214 {
										v217 = v187.wrapping_add(1u32);
										(v186, v187, v188) = (v213, v217, v212);
										continue 'l28;
									} else {
										v191 = v212;
										break 'b36;
									}
								} else {
									v191 = v188;
									break 'b36;
								}
							} else {
								v191 = v188;
								break 'b36;
							}
						}
						v192 = lda_u64(a1, v113);
						v193 = i7b2a346331084323(cx, fp.wrapping_add(12288), v113, v192, 0u32, 0u32, v191);
						v194 = v193;
						(v220, v221, v222, v223) = (v113, 0u32, v112, v111);
						'l42: loop {
							'b50: {
								v224 = any(&v220);
								if v224 {
									v231 = v194;
									v234 = clt_r(splat(v221 as u32), (lo::<1, 2>(v231)));
									v235 = and_r(v220, v234);
									v236 = any(&v235);
									if v236 {
										v239 = lda_u64(a1, v235);
										v243 = ibf807c0611de5ad9(cx, fp.wrapping_add(12288), v235, v239, 0u32, splat(0u32 as u32), add_r((lo::<1, 2>(shr64(v231, (32u64 as u32) % 64))), splat(v221 as u32)));
										v244 = ic2a6adbf217b35bf(cx, fp.wrapping_add(12288), v235, a0, a1, v243, a2);
										v245 = v244;
										v246 = and_r(v235, v245);
										v247 = bsl_r(v246, v243, v222);
										v248 = orr_r(v223, v246);
										v249 = bic_r(v235, v248);
										v250 = any(&v249);
										if v250 {
											v253 = v221.wrapping_add(1u32);
											(v220, v221, v222, v223) = (v249, v253, v247, v248);
											continue 'l42;
										} else {
											(v226, v227) = (v248, v247);
											break 'b50;
										}
									} else {
										(v226, v227) = (v223, v222);
										break 'b50;
									}
								} else {
									(v226, v227) = (v223, v222);
									break 'b50;
								}
							}
							v228 = bic_r(v113, v226);
							v229 = bsl_r(v228, splat(4294967295u32 as u32), v227);
							v39 = v229;
							break 'b5;
						}
					}
				} else {
					v39 = v112;
					break 'b5;
				}
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v39 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v39;
}

/// `tr_spec`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9fbe55644bd6e177(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64) -> bool {
	let mut v6: R<1>;
	let mut v12: R<1>;
	let mut v24: bool;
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
	let mut v70: u32;
	let mut v101: u32;
	let mut v103: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v75: u64;
	let mut v79: u32;
	let mut v113: u32;
	let mut v92: u32;
	let mut v84: u32;
	let mut v82: u32;
	let mut v115: u32;
	let mut v116: u32;
	let mut v117: bool;
	let mut v119: u32;
	let mut v120: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: u32;
	let mut v127: u32;
	let mut v128: u32;
	let mut v129: bool;
	let mut v132: u32;
	let mut v133: bool;
	let mut v130: bool;
	let mut v146: u32;
	let mut v436: u32;
	let mut v446: u32;
	let mut v137: u32;
	let mut v138: u32;
	let mut v140: u32;
	let mut v143: u32;
	let mut v217: R<1>;
	let mut v218: u32;
	let mut v219: u32;
	let mut v220: u32;
	let mut v221: bool;
	let mut v457: u32;
	let mut v153: u32;
	let mut v225: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v160: u32;
	let mut v161: u32;
	let mut v162: u32;
	let mut v228: u32;
	let mut v229: u32;
	let mut v467: u32;
	let mut v475: u32;
	let mut v206: u32;
	let mut v167: u32;
	let mut v168: u32;
	let mut v173: u32;
	let mut v236: u32;
	let mut v171: u32;
	let mut v237: u32;
	let mut v179: u32;
	let mut v189: u32;
	let mut v246: u32;
	let mut v239: u32;
	let mut v240: u32;
	let mut v247: bool;
	let mut v244: u32;
	let mut v275: bool;
	let mut v273: bool;
	let mut v255: u32;
	let mut v278: bool;
	let mut v281: bool;
	let mut v309: bool;
	let mut v307: bool;
	let mut v264: u32;
	let mut v313: bool;
	let mut v316: bool;
	let mut v268: u8;
	let mut v269: u32;
	let mut v270: u32;
	let mut v271: bool;
	let mut v285: u32;
	let mut v298: u32;
	let mut v288: bool;
	let mut v300: u32;
	let mut v303: u32;
	let mut v305: bool;
	let mut v291: bool;
	let mut v294: bool;
	let mut v323: u32;
	let mut v325: bool;
	let mut v328: bool;
	let mut v384: bool;
	let mut v392: u32;
	let mut v400: u32;
	let mut v342: bool;
	let mut v340: bool;
	let mut v345: bool;
	let mut v348: bool;
	let mut v410: u32;
	let mut v419: u32;
	let mut v365: u32;
	let mut v413: u64;
	let mut v414: u32;
	let mut v330: u32;
	let mut v368: bool;
	let mut v426: u32;
	let mut v335: u8;
	let mut v336: u32;
	let mut v337: u32;
	let mut v338: bool;
	let mut v372: bool;
	let mut v375: bool;
	let mut v352: u32;
	let mut v355: bool;
	let mut v358: bool;
	let mut v361: bool;
	v6 = k;
	v12 = R([vdupq_n_u32(0); 1]);
	v24 = false;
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
									v70 = 0u32;
									'l21: loop {
										'b33: {
											v75 = a3.wrapping_add(((64u32.wrapping_add(v53.wrapping_mul(16u32)).wrapping_add(v70) as u64)));
											v79 = (((a0.wrapping_add(((v55.wrapping_add(v70) as u64))) as u64)) as *const u32).read_unaligned();
											(((v75 as u64)) as *mut u32).write_unaligned(v79);
											if v33 {
												v84 = v70.wrapping_add(4u32);
												if v33 {
													if ((v84 < 16u32)) {
														v70 = v84;
														continue 'l21;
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
										v82 = v53.wrapping_add(1u32);
										v66 = v82;
										break 'b20;
									}
								}
							}
							if v33 {
								v92 = v52.wrapping_add(1u32);
								if v33 {
									if ((v92 < v47)) {
										(v52, v53) = (v92, v66);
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
					'b28: {
						v101 = (((a1.wrapping_add(516u64) as u64)) as *const u32).read_unaligned();
						v103 = (((a1.wrapping_add(512u64) as u64)) as *const u32).read_unaligned();
						v105 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v107 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						if ((v107 != 0u32)) {
							v113 = 1u32;
							break 'b28;
						} else {
							v113 = 0u32;
							break 'b28;
						}
					}
					'b41: {
						if v33 {
							(v115, v116, v117) = (16u32, v62, true);
							'l40: loop {
								'b47: {
									if v33 {
										(v124, v125, v126, v127, v128, v129) = (v6, v12, 0u32, 0u32, v116, v117);
										'l46: loop {
											'b59: {
												v130 = any(&v124);
												if v130 {
													if ((0u32 < v103)) {
														(v137, v138) = (0u32, 4294967295u32);
														'l63: loop {
															'b77: {
																v140 = v101.wrapping_add(8u32.wrapping_mul(v137));
																v143 = (((a1.wrapping_add(((v140 as u64))) as u64)) as *const u32).read_unaligned();
																if ((v143 != a2)) {
																	v153 = v138;
																	break 'b77;
																} else {
																	if v130 {
																		'b101: {
																			v160 = (((a1.wrapping_add(((v140.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v161 = v160.wrapping_shr(8u32 as u32);
																			v162 = v161.wrapping_shr(8u32 as u32);
																			if v130 {
																				(v167, v168) = (0u32, 0u32);
																				'l100: loop {
																					v171 = v168.wrapping_add(((v162.wrapping_shr(v167 as u32) & 1u32)));
																					if v130 {
																						v179 = v167.wrapping_add(1u32);
																						if v130 {
																							if ((v179 < 32u32)) {
																								(v167, v168) = (v179, v171);
																								continue 'l100;
																							} else {
																								v173 = v171;
																								break 'b101;
																							}
																						} else {
																							v173 = v171;
																							break 'b101;
																						}
																					} else {
																						v173 = v171;
																						break 'b101;
																					}
																				}
																			} else {
																				v173 = 0u32;
																				break 'b101;
																			}
																		}
																		'b117: {
																			if ((((v161 & 255u32)) != 0u32)) {
																				v189 = 1u32;
																				break 'b117;
																			} else {
																				v189 = 0u32;
																				break 'b117;
																			}
																		}
																		if ((v173.wrapping_add(v189) == v115)) {
																			'b135: {
																				if ((v126 == 0u32)) {
																					break 'b135;
																				} else {
																					if ((v161 > v127)) {
																						break 'b135;
																					} else {
																						v153 = v138;
																						break 'b77;
																					}
																				}
																			}
																			if ((v138 == 4294967295u32)) {
																				v153 = v161;
																				break 'b77;
																			} else {
																				if ((v161 < v138)) {
																					v153 = v161;
																					break 'b77;
																				} else {
																					v153 = v138;
																					break 'b77;
																				}
																			}
																		} else {
																			v153 = v138;
																			break 'b77;
																		}
																	} else {
																		v153 = v138;
																		break 'b77;
																	}
																}
															}
															if v130 {
																v206 = v137.wrapping_add(1u32);
																if v130 {
																	if ((v206 < v103)) {
																		(v137, v138) = (v206, v153);
																		continue 'l63;
																	} else {
																		v146 = v153;
																		break 'b59;
																	}
																} else {
																	v146 = v153;
																	break 'b59;
																}
															} else {
																v146 = v153;
																break 'b59;
															}
														}
													} else {
														v146 = 4294967295u32;
														break 'b59;
													}
												} else {
													v146 = 4294967295u32;
													break 'b59;
												}
											}
											'b74: {
												if v130 {
													if ((v146 == 4294967295u32)) {
														v225 = orr_r(v125, v124);
														(v217, v218, v219, v220, v221) = (v225, v126, v127, v128, v129);
														break 'b74;
													} else {
														if v130 {
															'b102: {
																v228 = if any(&v124) { 1u32 } else { v126 };
																v229 = if any(&v124) { v146 } else { v127 };
																if ((((v146 & 255u32)) != 0u32)) {
																	v236 = 1u32;
																	break 'b102;
																} else {
																	v236 = 0u32;
																	break 'b102;
																}
															}
															'b120: {
																v237 = v113.wrapping_add(v236);
																if v130 {
																	if ((0u32.wrapping_add(v113) < v105)) {
																		(v239, v240) = (0u32, v237);
																		'l125: loop {
																			v244 = v240.wrapping_add(((v146.wrapping_shr(8u32.wrapping_add(v239) as u32) & 1u32)));
																			if v130 {
																				v255 = v239.wrapping_add(1u32);
																				if v130 {
																					if ((v255.wrapping_add(v113) < v105)) {
																						(v239, v240) = (v255, v244);
																						continue 'l125;
																					} else {
																						v246 = v244;
																						break 'b120;
																					}
																				} else {
																					v246 = v244;
																					break 'b120;
																				}
																			} else {
																				v246 = v244;
																				break 'b120;
																			}
																		}
																	} else {
																		v246 = v237;
																		break 'b120;
																	}
																} else {
																	v246 = v237;
																	break 'b120;
																}
															}
															'b134: {
																v247 = (v246 <= v105);
																if v130 {
																	'b140: {
																		v275 = (0u32 < v246);
																		if v275 {
																			v278 = if any(&v124) { v247 } else { v275 };
																			v281 = v278;
																			break 'b140;
																		} else {
																			v281 = v275;
																			break 'b140;
																		}
																	}
																	if v281 {
																		v264 = 0u32;
																		'l154: loop {
																			v268 = (((a3.wrapping_add(((48u32.wrapping_add(v264) as u64))) as u64)) as *const u8).read_unaligned();
																			v269 = (v268 as u32);
																			v270 = i1028a089c9e287cc(cx, fp.wrapping_add(6144), v124, v146, v264, v113, v105);
																			v271 = (v269 == v270);
																			if v130 {
																				v285 = v264.wrapping_add(1u32);
																				if v130 {
																					'b176: {
																						v288 = (v285 < v246);
																						if v288 {
																							v291 = if any(&v124) { v271 } else { v288 };
																							v294 = v291;
																							break 'b176;
																						} else {
																							v294 = v288;
																							break 'b176;
																						}
																					}
																					if v294 {
																						v264 = v285;
																						continue 'l154;
																					} else {
																						v273 = v271;
																						break 'b134;
																					}
																				} else {
																					v273 = v271;
																					break 'b134;
																				}
																			} else {
																				v273 = v271;
																				break 'b134;
																			}
																		}
																	} else {
																		v273 = v247;
																		break 'b134;
																	}
																} else {
																	v273 = v247;
																	break 'b134;
																}
															}
															'b151: {
																if v130 {
																	'b155: {
																		v309 = (0u32 < v128);
																		if v309 {
																			v313 = if any(&v124) { ((!v273)) } else { v309 };
																			v316 = v313;
																			break 'b155;
																		} else {
																			v316 = v309;
																			break 'b155;
																		}
																	}
																	if v316 {
																		v298 = 0u32;
																		'l166: loop {
																			'b177: {
																				v300 = 64u32.wrapping_add(v298.wrapping_mul(16u32));
																				v303 = (((a3.wrapping_add(((v300 as u64))) as u64)) as *const u32).read_unaligned();
																				v305 = (((v303 & 1u32)) != 0u32);
																				if v305 {
																					v323 = (((a3.wrapping_add(((v300.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																					v325 = if any(&v124) { ((v323 >= v246)) } else { v305 };
																					v328 = v325;
																					break 'b177;
																				} else {
																					v328 = v305;
																					break 'b177;
																				}
																			}
																			'b188: {
																				if v130 {
																					'b192: {
																						v342 = (0u32 < v246);
																						if v342 {
																							v345 = if any(&v124) { v328 } else { v342 };
																							v348 = v345;
																							break 'b192;
																						} else {
																							v348 = v342;
																							break 'b192;
																						}
																					}
																					if v348 {
																						v330 = 0u32;
																						'l202: loop {
																							v335 = (((a3.wrapping_add(((v300.wrapping_add(8u32).wrapping_add(v330) as u64))) as u64)) as *const u8).read_unaligned();
																							v336 = (v335 as u32);
																							v337 = i1028a089c9e287cc(cx, fp.wrapping_add(6144), v124, v146, v330, v113, v105);
																							v338 = (v336 == v337);
																							if v130 {
																								v352 = v330.wrapping_add(1u32);
																								if v130 {
																									'b218: {
																										v355 = (v352 < v246);
																										if v355 {
																											v358 = if any(&v124) { v338 } else { v355 };
																											v361 = v358;
																											break 'b218;
																										} else {
																											v361 = v355;
																											break 'b218;
																										}
																									}
																									if v361 {
																										v330 = v352;
																										continue 'l202;
																									} else {
																										v340 = v338;
																										break 'b188;
																									}
																								} else {
																									v340 = v338;
																									break 'b188;
																								}
																							} else {
																								v340 = v338;
																								break 'b188;
																							}
																						}
																					} else {
																						v340 = v328;
																						break 'b188;
																					}
																				} else {
																					v340 = v328;
																					break 'b188;
																				}
																			}
																			if v130 {
																				v365 = v298.wrapping_add(1u32);
																				if v130 {
																					'b209: {
																						v368 = (v365 < v128);
																						if v368 {
																							v372 = if any(&v124) { ((!v340)) } else { v368 };
																							v375 = v372;
																							break 'b209;
																						} else {
																							v375 = v368;
																							break 'b209;
																						}
																					}
																					if v375 {
																						v298 = v365;
																						continue 'l166;
																					} else {
																						v307 = v340;
																						break 'b151;
																					}
																				} else {
																					v307 = v340;
																					break 'b151;
																				}
																			} else {
																				v307 = v340;
																				break 'b151;
																			}
																		}
																	} else {
																		v307 = v273;
																		break 'b151;
																	}
																} else {
																	v307 = v273;
																	break 'b151;
																}
															}
															if v307 {
																(v217, v218, v219, v220, v221) = (v125, v228, v229, v128, v129);
																break 'b74;
															} else {
																if v130 {
																	'b173: {
																		if ((v128 == 4u32)) {
																			break 'b173;
																		} else {
																			if ((v246 > 8u32)) {
																				break 'b173;
																			} else {
																				if v130 {
																					'b191: {
																						v392 = 64u32.wrapping_add(v128.wrapping_mul(16u32));
																						(((a3.wrapping_add(((v392 as u64))) as u64)) as *mut u32).write_unaligned(1u32);
																						(((a3.wrapping_add(((v392.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(v246);
																						v400 = v392.wrapping_add(8u32);
																						(((a3.wrapping_add(((v400 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
																						(((a3.wrapping_add(((v392.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
																						if v130 {
																							if ((0u32 < v246)) {
																								v410 = 0u32;
																								'l195: loop {
																									v413 = a3.wrapping_add(((v400.wrapping_add(v410) as u64)));
																									v414 = i1028a089c9e287cc(cx, fp.wrapping_add(6144), v124, v146, v410, v113, v105);
																									(((v413 as u64)) as *mut u8).write_unaligned(((v414 as u8)));
																									if v130 {
																										v426 = v410.wrapping_add(1u32);
																										if v130 {
																											if ((v426 < v246)) {
																												v410 = v426;
																												continue 'l195;
																											} else {
																												break 'b191;
																											}
																										} else {
																											break 'b191;
																										}
																									} else {
																										break 'b191;
																									}
																								}
																							} else {
																								break 'b191;
																							}
																						} else {
																							break 'b191;
																						}
																					}
																					v419 = if any(&v124) { v128.wrapping_add(1u32) } else { v128 };
																					(v217, v218, v219, v220, v221) = (v125, v228, v229, v419, v129);
																					break 'b74;
																				} else {
																					(v217, v218, v219, v220, v221) = (v125, v228, v229, v128, v129);
																					break 'b74;
																				}
																			}
																		}
																	}
																	v384 = if any(&v124) { false } else { v129 };
																	(v217, v218, v219, v220, v221) = (v125, v228, v229, v128, v384);
																	break 'b74;
																} else {
																	(v217, v218, v219, v220, v221) = (v125, v228, v229, v128, v129);
																	break 'b74;
																}
															}
														} else {
															(v217, v218, v219, v220, v221) = (v125, v126, v127, v128, v129);
															break 'b74;
														}
													}
												} else {
													(v217, v218, v219, v220, v221) = (v125, v126, v127, v128, v129);
													break 'b74;
												}
											}
											v222 = bic_r(v124, v217);
											v223 = any(&v222);
											if v223 {
												(v124, v125, v126, v127, v128, v129) = (v222, v217, v218, v219, v220, v221);
												continue 'l46;
											} else {
												(v132, v133) = (v220, v221);
												break 'b47;
											}
										}
									} else {
										(v132, v133) = (v116, v117);
										break 'b47;
									}
								}
								if v33 {
									v436 = v115.wrapping_sub(1u32);
									if v33 {
										if ((v436 >= 1u32)) {
											(v115, v116, v117) = (v436, v132, v133);
											continue 'l40;
										} else {
											(v119, v120) = (v132, v133);
											break 'b41;
										}
									} else {
										(v119, v120) = (v132, v133);
										break 'b41;
									}
								} else {
									(v119, v120) = (v132, v133);
									break 'b41;
								}
							}
						} else {
							(v119, v120) = (v62, true);
							break 'b41;
						}
					}
					if v33 {
						'b56: {
							if v33 {
								if ((v119 < 4u32)) {
									v446 = v119;
									'l62: loop {
										'b76: {
											if v33 {
												v457 = 0u32;
												'l75: loop {
													(((a3.wrapping_add(((64u32.wrapping_add(v446.wrapping_mul(16u32)).wrapping_add(v457) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
													if v33 {
														v467 = v457.wrapping_add(4u32);
														if v33 {
															if ((v467 < 16u32)) {
																v457 = v467;
																continue 'l75;
															} else {
																break 'b76;
															}
														} else {
															break 'b76;
														}
													} else {
														break 'b76;
													}
												}
											} else {
												break 'b76;
											}
										}
										if v33 {
											v475 = v446.wrapping_add(1u32);
											if v33 {
												if ((v475 < 4u32)) {
													v446 = v475;
													continue 'l62;
												} else {
													break 'b56;
												}
											} else {
												break 'b56;
											}
										} else {
											break 'b56;
										}
									}
								} else {
									break 'b56;
								}
							} else {
								break 'b56;
							}
						}
						(((a3.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(v119);
						v50 = v120;
						break 'b11;
					} else {
						v50 = v24;
						break 'b11;
					}
				} else {
					v50 = v24;
					break 'b11;
				}
			}
		}
		return v50;
	}
}

/// `wave_filter_count_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9fd12ed9cfe15afb(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v11: R<1>;
	let mut v55: u32;
	let mut v57: u32;
	let mut v58: u32;
	let mut v59: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v65: u32;
	let mut v69: u32;
	let mut v73: u64;
	let mut v76: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v94: bool;
	let mut v91: u32;
	let mut v92: bool;
	let mut v99: R<1>;
	let mut v104: u32;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v112: u32;
	let mut v113: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: u32;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v132: u64;
	let mut v133: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u32;
	let mut v143: u32;
	let mut v144: u64;
	let mut v145: u64;
	let mut v147: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v154: u32;
	let mut v155: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v160: R<1>;
	let mut v162: u32;
	let mut v166: R<1>;
	let mut v168: R<2>;
	v11 = k;
	v55 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v58 = (((a3 as u64)) as *const u32).read_unaligned();
	v59 = (fp as u64).wrapping_add(7936);
	v60 = (fp as u64).wrapping_add(13568);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(25088), v11);
	v62 = (fp as u64).wrapping_add(41984);
	core::ptr::copy((v62 as u64) as *const u8, (v60 as u64) as *mut u8, 176);
	core::ptr::copy((v60 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	v65 = if762121b01fc084b(cx, fp.wrapping_add(25088), v11, a27);
	if ((v65 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v69 = id2ad57e00e046617(cx, fp.wrapping_add(25088), v11, v65);
			v73 = a1.wrapping_add((((v65.wrapping_mul(v55) as u64)).wrapping_mul(4u64)));
			v76 = a2.wrapping_add(((v65.wrapping_mul(v57) as u64)));
			v82 = ((v65.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v83 = a4.wrapping_add(v82);
			v84 = a5.wrapping_add(v82);
			v86 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v87 = (v86 != 0u32);
			if v87 {
				v94 = v87;
				break 'b5;
			} else {
				v91 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v92 = (v91 != 0u32);
				v94 = v92;
				break 'b5;
			}
		}
		if v94 {
			return ;
		} else {
			v99 = add_r(splat(a27.wrapping_sub(v69).wrapping_mul(16u32) as u32), a28);
			v104 = (((v83.wrapping_add((((0u32.wrapping_add(v58) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v106 = cge_r(v99, splat(v104 as u32));
			v107 = and_r(v11, v106);
			v108 = bic_r(v11, v107);
			v109 = any(&v108);
			if v109 {
				v112 = (((v73.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v113 = icf4e1a1928d3c175(cx, fp.wrapping_add(25088), v108, v59, v112);
				v115 = (((v73.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v116 = icf4e1a1928d3c175(cx, fp.wrapping_add(25088), v108, v59, v115);
				v117 = v73.wrapping_add(20u64);
				v118 = (((v117 as u64)) as *const u32).read_unaligned();
				v119 = icf4e1a1928d3c175(cx, fp.wrapping_add(25088), v108, v59, v118);
				v120 = (((v76 as u64)) as *const u32).read_unaligned();
				v121 = v76.wrapping_add(8u64);
				v122 = (((v121 as u64)) as *const u32).read_unaligned();
				v123 = ie7be094458a4c316(cx, fp.wrapping_add(25088), v108, v113, v119, v116, v99, v120, 5u32, v122);
				v125 = ceq_r(v123, splat(4294967295u32 as u32));
				v126 = and_r(v108, v125);
				v127 = orr_r(v107, v126);
				v128 = bic_r(v108, v127);
				v129 = any(&v128);
				if v129 {
					v132 = (fp as u64).wrapping_add(20736);
					v133 = v73.wrapping_add(24u64);
					v134 = (((v133 as u64)) as *const u32).read_unaligned();
					v135 = icf4e1a1928d3c175(cx, fp.wrapping_add(25088), v128, v59, v134);
					v137 = (((v73.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
					v138 = icf4e1a1928d3c175(cx, fp.wrapping_add(25088), v128, v59, v137);
					v140 = (((v76.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v141 = (((v121 as u64)) as *const u32).read_unaligned();
					v143 = (((v73.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
					v144 = icf4e1a1928d3c175(cx, fp.wrapping_add(25088), v128, v59, v143);
					v145 = (fp as u64).wrapping_add(22528);
					i22c34b18c1947f56(cx, fp.wrapping_add(25088), v128, v73, v135, v138, 8u32, v140, v141, v144);
					v147 = (fp as u64).wrapping_add(28672);
					core::ptr::copy((v147 as u64) as *const u8, (v145 as u64) as *mut u8, 56);
					core::ptr::copy((v145 as u64) as *const u8, (v132 as u64) as *mut u8, 56);
					v151 = (((v73.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v152 = icf4e1a1928d3c175(cx, fp.wrapping_add(25088), v128, v59, v151);
					v154 = (((v73.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v155 = icf4e1a1928d3c175(cx, fp.wrapping_add(25088), v128, v59, v154);
					v156 = (((v117 as u64)) as *const u32).read_unaligned();
					v157 = icf4e1a1928d3c175(cx, fp.wrapping_add(25088), v128, v59, v156);
					v158 = (((v133 as u64)) as *const u32).read_unaligned();
					v159 = icf4e1a1928d3c175(cx, fp.wrapping_add(25088), v128, v59, v158);
					v160 = ic52052a3a8d635d7(cx, fp.wrapping_add(25088), v128, v59, v113, v152, v155, v157, v159, v132, v116, v99, v123, 5u32);
					v162 = (((v116.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v166 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v162 as u32), v99), splat(3u32 as u32))));
					v168 = add64(splat64(v116 as u64), cat_w(v166, R([vdupq_n_u32(0); 1])));
					stg_u32_o((0u64.wrapping_add((v116 as u64))) as *mut u8, v166, 1, v128, orr_r(splat(1342177280u32 as u32), v160));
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

/// `delta_tab`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia00a3a82d2e474a1(cx: &Cx, fp: *mut u8, k: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a4: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v0: R<1>;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v32: u64;
	let mut v33: u64;
	v0 = k;
	v25 = (fp as u64).wrapping_add(5632);
	v26 = v25.wrapping_add(8u64);
	v27 = (fp as u64).wrapping_add(11264);
	i4eed44577f2bb0c2(cx, fp.wrapping_add(22528), v0);
	v29 = (fp as u64).wrapping_add(33280);
	core::ptr::copy((v29 as u64) as *const u8, (v27 as u64) as *mut u8, 168);
	core::ptr::copy((v27 as u64) as *const u8, (v26 as u64) as *mut u8, 168);
	v32 = (fp as u64).wrapping_add(16896);
	v33 = v32.wrapping_add(8u64);
	core::ptr::copy((v26 as u64) as *const u8, (v33 as u64) as *mut u8, 168);
	(((v32.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(a0);
	return ;
}

/// `clif_bloom_may`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia0224d9c80bdc96d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	'b3: {
		v4 = k;
		v14 = add_r(a1, splat(4u32 as u32));
		v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v14), 1);
		v22 = cne_r(and_r(eq64(cat_w(v17, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
		v23 = and_r(v4, v22);
		v24 = bic_r(v4, v22);
		v25 = bsl_r(v23, splat(1u32 as u32), splat(0u32 as u32));
		v26 = any(&v24);
		if v26 {
			v29 = lo::<1, 2>(shr64(a2, (32u64 as u32) % 64));
			v32 = and_r(v29, add_r(v17, splat(((18446744073709551615u64 as u32)) as u32)));
			v35 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v24, a1), 1);
			v37 = v35;
			v38 = add_r(a1, splat(0u32 as u32));
			v40 = and_r(v38, splat(((18446744073709551608u64 as u32)) as u32));
			v42 = add_r(v40, mul_r(v37, splat(8u32 as u32)));
			v44 = add_r(v42, R(core::array::from_fn(|r| vshlq_u32(v32.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))));
			v47 = ldg_u64_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v24, v44), 1);
			v48 = ie108a7a9ec0b4d51(cx, fp.wrapping_add(7680), v24, a0, a1, a2);
			v53 = cne_r(and_r(eq64(and_r(v47, v48), v48), splat(1)), splat((0i64 as i32) as u32));
			v54 = bic_r(v24, v53);
			v56 = bsl_r(v24, bsl_r(v54, splat(0u32 as u32), splat(1u32 as u32)), v25);
			v59 = v56;
			break 'b3;
		} else {
			v59 = v25;
			break 'b3;
		}
	}
	return v59;
}

/// `merge_sort_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia03c21b0b2cff3ea(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	iad8ac4c61811cf04(cx, fp.wrapping_add(8192), v1, v64);
	return;
}


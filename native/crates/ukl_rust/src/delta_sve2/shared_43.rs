//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `house_header_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i83e5c233de5b8fb5(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v36: R<2>;
	let mut v83: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v94: u64;
	let mut v95: u32;
	let mut v99: u32;
	let mut v103: u64;
	let mut v106: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v116: u32;
	let mut v117: bool;
	let mut v124: bool;
	let mut v121: u32;
	let mut v122: bool;
	let mut v129: R<2>;
	let mut v134: u32;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v142: u32;
	let mut v143: u64;
	let mut v147: u32;
	let mut v153: u64;
	let mut v154: u32;
	let mut v155: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v162: u32;
	let mut v163: u64;
	let mut v166: u32;
	let mut v167: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v174: u32;
	let mut v175: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v190: u32;
	let mut v191: u64;
	let mut v194: u32;
	let mut v195: u64;
	let mut v198: u32;
	let mut v199: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v218: u32;
	let mut v219: u64;
	let mut v222: u32;
	let mut v223: u64;
	let mut v226: u32;
	let mut v227: u64;
	let mut v230: u32;
	let mut v231: u64;
	let mut v234: u32;
	let mut v235: u64;
	let mut v238: u32;
	let mut v239: u64;
	let mut v242: u32;
	let mut v243: u64;
	let mut v246: u32;
	let mut v247: u64;
	let mut v250: u32;
	let mut v251: u64;
	let mut v254: u32;
	let mut v255: u64;
	let mut v258: u32;
	let mut v259: u64;
	let mut v262: u32;
	let mut v263: u64;
	let mut v266: u32;
	let mut v267: u64;
	let mut v270: u32;
	let mut v271: u64;
	let mut v274: u32;
	let mut v275: u64;
	let mut v278: u32;
	let mut v279: u64;
	let mut v282: u32;
	let mut v283: u64;
	let mut v284: u32;
	let mut v285: u64;
	let mut v287: u64;
	v36 = k;
	v83 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3 as u64)) as *const u32).read_unaligned();
	v87 = (fp as u64).wrapping_add(7936);
	v88 = (fp as u64).wrapping_add(13568);
	i10479d4debb85a5b(cx, fp.wrapping_add(20480), v36);
	v90 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v90 as u64) as *const u8, (v88 as u64) as *mut u8, 176);
	core::ptr::copy((v88 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	v94 = (((v88.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v95 = ia215259217eebe44(cx, fp.wrapping_add(20480), v36, a27);
	if ((v95 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v99 = i6506bd37c82c5674(cx, fp.wrapping_add(20480), v36, v95);
			v103 = a1.wrapping_add((((v95.wrapping_mul(v83) as u64)).wrapping_mul(4u64)));
			v106 = a2.wrapping_add(((v95.wrapping_mul(v85) as u64)));
			v112 = ((v95.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v113 = a4.wrapping_add(v112);
			v114 = a5.wrapping_add(v112);
			v116 = (((v114.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v117 = (v116 != 0u32);
			if v117 {
				v124 = v117;
				break 'b5;
			} else {
				v121 = (((v114.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v122 = (v121 != 0u32);
				v124 = v122;
				break 'b5;
			}
		}
		if v124 {
			return ;
		} else {
			v129 = add_r(splat(a27.wrapping_sub(v99).wrapping_mul(8u32) as u32), a28);
			v134 = (((v113.wrapping_add((((0u32.wrapping_add(v86) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v136 = cge_r(v129, splat(v134 as u32));
			v137 = and_r(v36, v136);
			v138 = bic_r(v36, v137);
			v139 = any(&v138);
			if v139 {
				v142 = (((v103.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v143 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v138, v87, v142);
				i8dd811d9ea268d05(cx, fp.wrapping_add(20480), v138, v143, v106.wrapping_add(16u64), 16u32);
				v147 = (((v106.wrapping_add(144u64) as u64)) as *const u32).read_unaligned();
				if ((((v147.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v153 = v103.wrapping_add(8u64);
					v154 = (((v153 as u64)) as *const u32).read_unaligned();
					v155 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v138, v87, v154);
					(((v155.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(7u32);
					v158 = (((v153 as u64)) as *const u32).read_unaligned();
					v159 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v138, v87, v158);
					(((v159.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
					v162 = (((v153 as u64)) as *const u32).read_unaligned();
					v163 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v138, v87, v162);
					(((v163.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
					v166 = (((v153 as u64)) as *const u32).read_unaligned();
					v167 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v138, v87, v166);
					(((v167.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
					v170 = (((v153 as u64)) as *const u32).read_unaligned();
					v171 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v138, v87, v170);
					(((v171.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
					v174 = (((v153 as u64)) as *const u32).read_unaligned();
					v175 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v138, v87, v174);
					(((v175.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
					v178 = (((v153 as u64)) as *const u32).read_unaligned();
					v179 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v138, v87, v178);
					(((v179.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
					v182 = (((v153 as u64)) as *const u32).read_unaligned();
					v183 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v138, v87, v182);
					(((v183.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
					v186 = (((v153 as u64)) as *const u32).read_unaligned();
					v187 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v138, v87, v186);
					(((v187.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(16843009u32);
					v190 = (((v153 as u64)) as *const u32).read_unaligned();
					v191 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v138, v87, v190);
					(((v191.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(65792u32);
					v194 = (((v153 as u64)) as *const u32).read_unaligned();
					v195 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v138, v87, v194);
					(((v195.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
					v198 = (((v153 as u64)) as *const u32).read_unaligned();
					v199 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v138, v87, v198);
					(((v199.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
					v202 = (((v153 as u64)) as *const u32).read_unaligned();
					v203 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v138, v87, v202);
					(((v203.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
					v206 = (((v153 as u64)) as *const u32).read_unaligned();
					v207 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v138, v87, v206);
					(((v207.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(394500u32);
					v210 = (((v153 as u64)) as *const u32).read_unaligned();
					v211 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v138, v87, v210);
					(((v211.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
					v214 = (((v153 as u64)) as *const u32).read_unaligned();
					v215 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v138, v87, v214);
					(((v215.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
					v218 = (((v153 as u64)) as *const u32).read_unaligned();
					v219 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v138, v87, v218);
					(((v219.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
					v222 = (((v153 as u64)) as *const u32).read_unaligned();
					v223 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v138, v87, v222);
					(((v223.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
					v226 = (((v153 as u64)) as *const u32).read_unaligned();
					v227 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v138, v87, v226);
					(((v227.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
					v230 = (((v153 as u64)) as *const u32).read_unaligned();
					v231 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v138, v87, v230);
					(((v231.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
					v234 = (((v153 as u64)) as *const u32).read_unaligned();
					v235 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v138, v87, v234);
					(((v235.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
					v238 = (((v153 as u64)) as *const u32).read_unaligned();
					v239 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v138, v87, v238);
					(((v239.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
					v242 = (((v153 as u64)) as *const u32).read_unaligned();
					v243 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v138, v87, v242);
					(((v243.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
					v246 = (((v153 as u64)) as *const u32).read_unaligned();
					v247 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v138, v87, v246);
					(((v247.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
					v250 = (((v153 as u64)) as *const u32).read_unaligned();
					v251 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v138, v87, v250);
					(((v251.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
					v254 = (((v153 as u64)) as *const u32).read_unaligned();
					v255 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v138, v87, v254);
					(((v255.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
					v258 = (((v153 as u64)) as *const u32).read_unaligned();
					v259 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v138, v87, v258);
					(((v259.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
					v262 = (((v153 as u64)) as *const u32).read_unaligned();
					v263 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v138, v87, v262);
					(((v263.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
					v266 = (((v153 as u64)) as *const u32).read_unaligned();
					v267 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v138, v87, v266);
					(((v267.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
					v270 = (((v153 as u64)) as *const u32).read_unaligned();
					v271 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v138, v87, v270);
					(((v271.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
					v274 = (((v153 as u64)) as *const u32).read_unaligned();
					v275 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v138, v87, v274);
					(((v275.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
					v278 = (((v153 as u64)) as *const u32).read_unaligned();
					v279 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v138, v87, v278);
					(((v279.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
					v282 = (((v153 as u64)) as *const u32).read_unaligned();
					v283 = ic615d51c72033cfa(cx, fp.wrapping_add(20480), v138, v87, v282);
					v284 = (((v153 as u64)) as *const u32).read_unaligned();
					v285 = i20da52abc35fd108(cx, fp.wrapping_add(20480), v138, v94, v284);
					v287 = (((v285.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i2fbb0bc42e9d9057(cx, fp.wrapping_add(20480), v138, v283, v287);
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

/// `uglycl_gate_run_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i84356cb4c3408331(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v5: R<2>;
	let mut v36: R<2>;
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
	let mut v83: u64;
	let mut v84: u32;
	let mut v85: bool;
	let mut v92: bool;
	let mut v89: u32;
	let mut v90: bool;
	let mut v97: R<2>;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v109: u32;
	let mut v111: u32;
	let mut v113: u32;
	let mut v115: u32;
	let mut v134: R<2>;
	let mut v121: u32;
	let mut v123: u32;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: bool;
	let mut v141: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v186: R<2>;
	let mut v189: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v282: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: bool;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v214: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v211: bool;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: bool;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v226: R<2>;
	let mut v228: R<4>;
	let mut v229: R<4>;
	let mut v231: R<4>;
	let mut v233: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v312: R<4>;
	let mut v315: R<4>;
	let mut v316: R<4>;
	let mut v317: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v310: bool;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: bool;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v325: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v264: R<4>;
	let mut v266: R<4>;
	let mut v267: R<4>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v271: R<2>;
	let mut v274: R<2>;
	let mut v278: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: bool;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v352: R<2>;
	let mut v353: R<4>;
	let mut v356: R<4>;
	let mut v357: R<4>;
	let mut v358: R<2>;
	let mut v360: R<4>;
	let mut v362: R<2>;
	let mut v363: u32;
	let mut v364: u32;
	let mut v365: u32;
	let mut v366: u32;
	let mut v348: R<2>;
	let mut v349: R<2>;
	v5 = k;
	v36 = R([vdupq_n_u32(0); 2]);
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (fp as u64).wrapping_add(7936);
	v58 = (fp as u64).wrapping_add(13568);
	i10479d4debb85a5b(cx, fp.wrapping_add(25088), v5);
	v60 = (fp as u64).wrapping_add(41984);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = ia215259217eebe44(cx, fp.wrapping_add(25088), v5, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v67 = i6506bd37c82c5674(cx, fp.wrapping_add(25088), v5, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v83 = v82.wrapping_add(360u64);
			v84 = (((v83 as u64)) as *const u32).read_unaligned();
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
			v97 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v102 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v104 = cge_r(v97, splat(v102 as u32));
			v105 = and_r(v5, v104);
			v106 = bic_r(v5, v105);
			v107 = any(&v106);
			if v107 {
				'b12: {
					v109 = (((v74 as u64)) as *const u32).read_unaligned();
					v111 = (((v74.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v113 = 320u32.wrapping_add(4u32.wrapping_mul(v109));
					v115 = (((v82.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					if ((v113 > v115)) {
						v134 = splat(4u32 as u32);
						break 'b12;
					} else {
						v121 = 320u32.wrapping_add(4u32.wrapping_mul(v111));
						v123 = (((v82.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						if ((v121 > v123)) {
							v134 = splat(4u32 as u32);
							break 'b12;
						} else {
							v128 = (((v71.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v129 = ic615d51c72033cfa(cx, fp.wrapping_add(25088), v106, v57, v128);
							v131 = (((v71.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
							v132 = ic615d51c72033cfa(cx, fp.wrapping_add(25088), v106, v57, v131);
							(v136, v137, v138, v139, v140) = (v106, splat(0u32 as u32), splat(0u32 as u32), v36, splat(0u32 as u32));
							'l17: loop {
								v141 = any(&v136);
								if v141 {
									v144 = clt_r(v137, splat(v109 as u32));
									v145 = and_r(v136, v144);
									v146 = any(&v145);
									if v146 {
										'b28: {
											v150 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v137));
											v153 = ld_u32((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v145, v150), 1);
											v154 = ceq_r(v153, splat(1u32 as u32));
											v155 = ceq_r(v153, splat(2u32 as u32));
											v156 = orr_r(v154, v155);
											v157 = ceq_r(v153, splat(3u32 as u32));
											v159 = orr_r(v156, v157);
											v160 = and_r(v145, v159);
											v161 = any(&v160);
											if v161 {
												v164 = add_r(v137, splat(1u32 as u32));
												v166 = cge_r(v164, splat(v109 as u32));
												v167 = and_r(v160, v166);
												v168 = bsl_r(v167, splat(2u32 as u32), v138);
												v169 = orr_r(v139, v167);
												v170 = bic_r(v160, v169);
												v171 = bic_r(v170, v105);
												v172 = any(&v171);
												if v172 {
													'b35: {
														v186 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v164));
														v189 = ld_u32((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v171, v186), 1);
														v191 = bsl_r(v171, add_r(v137, splat(2u32 as u32)), v137);
														v192 = v157;
														v193 = and_r(v171, v192);
														v194 = bic_r(v171, v192);
														v195 = any(&v193);
														if v195 {
															v199 = ceq_r(v140, splat(0u32 as u32));
															v200 = and_r(v193, v199);
															v201 = bsl_r(v200, splat(3u32 as u32), v168);
															v202 = orr_r(v169, v200);
															v203 = bic_r(v193, v202);
															v204 = bic_r(v203, v105);
															v205 = any(&v204);
															if v205 {
																v214 = bsl_r(v204, sub_r(v140, splat(1u32 as u32)), v140);
																v216 = cge_r(v189, splat(v111 as u32));
																v217 = and_r(v204, v216);
																v218 = bsl_r(v217, splat(4u32 as u32), v201);
																v219 = orr_r(v202, v217);
																v220 = bic_r(v204, v219);
																v221 = bic_r(v220, v105);
																v222 = any(&v221);
																if v222 {
																	v226 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v189));
																	v228 = add64(splat64(v132 as u64), cat_w(v226, R([vdupq_n_u32(0); 2])));
																	v229 = fla((fp as u64).wrapping_add(21248), 4);
																	v231 = mul64(cat_w(v214, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
																	v233 = lda_u32(add64(v229, shl64(v231, (5u64 as u32) % 64)), v221);
																	{ let i = words2(v226); stj_u32(v221, v233, |j| ((0u64.wrapping_add((v132 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	(v208, v209, v210) = (v214, v218, v219);
																	break 'b35;
																} else {
																	(v208, v209, v210) = (v214, v218, v219);
																	break 'b35;
																}
															} else {
																(v208, v209, v210) = (v140, v201, v202);
																break 'b35;
															}
														} else {
															(v208, v209, v210) = (v140, v168, v169);
															break 'b35;
														}
													}
													'b48: {
														v211 = any(&v194);
														if v211 {
															v238 = ceq_r(v208, splat(16u32 as u32));
															v239 = and_r(v194, v238);
															v240 = bsl_r(v239, splat(3u32 as u32), v209);
															v241 = orr_r(v210, v239);
															v242 = bic_r(v194, v241);
															v243 = bic_r(v242, v105);
															v244 = any(&v243);
															if v244 {
																v255 = and_r(v155, cge_r(v189, splat(v111 as u32)));
																v256 = and_r(v243, v255);
																v257 = bsl_r(v256, splat(4u32 as u32), v240);
																v258 = orr_r(v241, v256);
																v259 = bic_r(v243, v258);
																v260 = bic_r(v259, v105);
																v261 = any(&v260);
																if v261 {
																	v264 = fla((fp as u64).wrapping_add(21248), 4);
																	v266 = mul64(cat_w(v208, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
																	v267 = add64(v264, shl64(v266, (5u64 as u32) % 64));
																	v268 = v154;
																	v269 = bic_r(v260, v268);
																	v271 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v189));
																	v274 = ld_u32(base_on(&v269, 0u64.wrapping_add((v132 as u64))), ix_on(v269, v271), 1);
																	{ let v = bsl_r(v269, v274, v189); sta_u32(v267, v260, v); }
																	v278 = bsl_r(v260, add_r(v208, splat(1u32 as u32)), v208);
																	(v247, v248, v249) = (v258, v278, v257);
																	break 'b48;
																} else {
																	(v247, v248, v249) = (v258, v208, v257);
																	break 'b48;
																}
															} else {
																(v247, v248, v249) = (v241, v208, v240);
																break 'b48;
															}
														} else {
															(v247, v248, v249) = (v210, v208, v209);
															break 'b48;
														}
													}
													v250 = bic_r(v171, v247);
													v251 = bic_r(v250, v105);
													(v175, v176, v177, v178, v179) = (v247, v251, v191, v248, v249);
													break 'b28;
												} else {
													(v175, v176, v177, v178, v179) = (v169, v36, v137, v140, v168);
													break 'b28;
												}
											} else {
												(v175, v176, v177, v178, v179) = (v139, v36, v137, v140, v138);
												break 'b28;
											}
										}
										'b38: {
											v180 = bic_r(v145, v175);
											v181 = bic_r(v180, v176);
											v182 = bic_r(v181, v105);
											v183 = any(&v182);
											if v183 {
												'b45: {
													v282 = bsl_r(v182, add_r(v177, splat(1u32 as u32)), v177);
													v284 = ceq_r(v153, splat(19u32 as u32));
													v285 = and_r(v182, v284);
													v286 = bic_r(v182, v284);
													v287 = any(&v285);
													if v287 {
														v298 = ceq_r(v178, splat(0u32 as u32));
														v299 = and_r(v285, v298);
														v300 = bsl_r(v299, splat(3u32 as u32), v179);
														v301 = orr_r(v175, v299);
														v302 = bic_r(v285, v301);
														v303 = bic_r(v302, v176);
														v304 = bic_r(v303, v105);
														v305 = any(&v304);
														if v305 {
															v312 = fla((fp as u64).wrapping_add(21248), 4);
															v315 = mul64(cat_w(sub_r(v178, splat(1u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
															v316 = add64(v312, shl64(v315, (5u64 as u32) % 64));
															v317 = lda_u32(v316, v304);
															v319 = ceq_r(v317, splat(0u32 as u32));
															v320 = bic_r(v304, v319);
															{ let v = bsl_r(v320, splat(0u32 as u32), splat(1u32 as u32)); sta_u32(v316, v304, v); }
															(v308, v309) = (v300, v301);
															break 'b45;
														} else {
															(v308, v309) = (v300, v301);
															break 'b45;
														}
													} else {
														(v308, v309) = (v179, v175);
														break 'b45;
													}
												}
												v310 = any(&v286);
												if v310 {
													'b57: {
														v325 = cge_r(v153, splat(4u32 as u32));
														v328 = and_r(v325, cle_r(v153, splat(18u32 as u32)));
														v329 = and_r(v286, v328);
														v330 = bic_r(v286, v328);
														v331 = any(&v329);
														if v331 {
															v335 = clt_r(v178, splat(2u32 as u32));
															v336 = and_r(v329, v335);
															v337 = bsl_r(v336, splat(3u32 as u32), v308);
															v338 = orr_r(v309, v336);
															v339 = bic_r(v329, v338);
															v340 = bic_r(v339, v176);
															v341 = bic_r(v340, v105);
															v342 = any(&v341);
															if v342 {
																v352 = bsl_r(v341, sub_r(v178, splat(1u32 as u32)), v178);
																v353 = fla((fp as u64).wrapping_add(21248), 4);
																v356 = mul64(cat_w(sub_r(v352, splat(1u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
																v357 = add64(v353, shl64(v356, (5u64 as u32) % 64));
																v358 = lda_u32(v357, v341);
																v360 = mul64(cat_w(v352, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
																v362 = lda_u32(add64(v353, shl64(v360, (5u64 as u32) % 64)), v341);
																v363 = (words2(v153)[first(&v341) & 7] as u32);
																v364 = (words2(v358)[first(&v341) & 7] as u32);
																v365 = (words2(v362)[first(&v341) & 7] as u32);
																v366 = id45ee7afdb2a8cae(cx, fp.wrapping_add(25088), v341, v363, v364, v365);
																{ let v = splat(v366 as u32); sta_u32(v357, v341, v); }
																(v345, v346, v347) = (v337, v338, v352);
																break 'b57;
															} else {
																(v345, v346, v347) = (v337, v338, v178);
																break 'b57;
															}
														} else {
															(v345, v346, v347) = (v308, v309, v178);
															break 'b57;
														}
													}
													v348 = bsl_r(v330, splat(1u32 as u32), v345);
													v349 = orr_r(v346, v330);
													(v290, v291, v292, v293) = (v349, v282, v348, v347);
													break 'b38;
												} else {
													(v290, v291, v292, v293) = (v309, v282, v308, v178);
													break 'b38;
												}
											} else {
												(v290, v291, v292, v293) = (v175, v177, v179, v178);
												break 'b38;
											}
										}
										v294 = bic_r(v145, v290);
										v295 = bic_r(v294, v105);
										(v136, v137, v138, v139, v140) = (v295, v291, v292, v290, v293);
										continue 'l17;
									} else {
										v134 = v138;
										break 'b12;
									}
								} else {
									v134 = v138;
									break 'b12;
								}
							}
						}
					}
				}
				if v107 {
					v371 = cne_r(v134, splat(0u32 as u32));
					v372 = and_r(v106, v371);
					v373 = any(&v372);
					if v373 {
						(((v83 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v134))[last(&v372)] as u32));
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
}

/// `probe_open_below`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i844e7b962fc4b853(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64) -> bool {
	let mut v10: R<2>;
	let mut v16: R<2>;
	let mut v37: bool;
	let mut v39: u32;
	let mut v41: u64;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: bool;
	let mut v48: u64;
	let mut v49: u64;
	let mut v50: u32;
	let mut v58: bool;
	let mut v55: u32;
	let mut v56: bool;
	let mut v67: bool;
	let mut v70: bool;
	let mut v73: u8;
	let mut v74: u32;
	let mut v76: u64;
	let mut v80: bool;
	let mut v83: bool;
	let mut v60: u32;
	let mut v64: u32;
	let mut v61: u32;
	let mut v62: bool;
	let mut v87: bool;
	let mut v90: bool;
	let mut v93: bool;
	let mut v118: u8;
	let mut v119: u32;
	let mut v120: u32;
	let mut v214: u32;
	let mut v212: u32;
	let mut v97: u8;
	let mut v98: u32;
	let mut v100: u64;
	let mut v106: bool;
	let mut v109: bool;
	let mut v128: u32;
	let mut v129: u32;
	let mut v135: u32;
	let mut v131: u32;
	let mut v132: i32;
	let mut v217: u32;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v140: u32;
	let mut v143: u32;
	let mut v144: u32;
	let mut v152: u32;
	let mut v153: u32;
	let mut v159: u32;
	let mut v220: u64;
	let mut v222: u32;
	let mut v223: bool;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v145: bool;
	let mut v155: u32;
	let mut v156: i32;
	let mut v233: u32;
	let mut v234: bool;
	let mut v237: bool;
	let mut v164: u32;
	let mut v167: u32;
	let mut v168: u32;
	let mut v176: u32;
	let mut v177: u32;
	let mut v186: u32;
	let mut v169: bool;
	let mut v179: u32;
	let mut v180: u32;
	let mut v181: i64;
	let mut v183: i64;
	let mut v239: u64;
	let mut v243: u16;
	let mut v244: u32;
	let mut v245: u32;
	let mut v246: bool;
	let mut v249: bool;
	let mut v198: u32;
	let mut v201: u32;
	let mut v202: u32;
	let mut v203: bool;
	let mut v275: bool;
	let mut v251: u32;
	let mut v269: bool;
	let mut v252: u64;
	let mut v256: u16;
	let mut v257: u32;
	let mut v259: u64;
	let mut v265: bool;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v270: R<2>;
	let mut v279: u32;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v293: bool;
	let mut v282: bool;
	let mut v297: R<2>;
	let mut v298: bool;
	let mut v285: bool;
	let mut v288: bool;
	let mut v379: u32;
	let mut v307: i64;
	let mut v311: u32;
	let mut v312: u64;
	let mut v313: u32;
	let mut v316: i64;
	let mut v319: i32;
	let mut v327: u64;
	let mut v331: u32;
	let mut v335: u32;
	let mut v336: u64;
	let mut v337: u32;
	let mut v358: u32;
	let mut v339: u32;
	let mut v340: u32;
	let mut v360: bool;
	let mut v361: R<2>;
	let mut v342: u32;
	let mut v344: u64;
	let mut v346: u32;
	let mut v351: u32;
	let mut v352: u32;
	let mut v353: i64;
	let mut v355: i64;
	let mut v368: u32;
	let mut v371: u32;
	let mut v372: u32;
	'b3: {
		v10 = k;
		v16 = R([vdupq_n_u32(0); 2]);
		v37 = false;
		v39 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v41 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v43 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v45 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v47 = ((((a1.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v48 = (((a1 as u64)) as *const u64).read_unaligned();
		v49 = a0.wrapping_add(352u64);
		v50 = (((v49 as u64)) as *const u32).read_unaligned();
		if ((v50 == 4294967295u32)) {
			v58 = false;
			break 'b3;
		} else {
			'b6: {
				v55 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
				v56 = (0u32 < v55);
				if v56 {
					v67 = (0u32 < v39);
					v70 = v67;
					break 'b6;
				} else {
					v70 = v56;
					break 'b6;
				}
			}
			'b9: {
				if v70 {
					v73 = (((v41.wrapping_add(0u64) as u64)) as *const u8).read_unaligned();
					v74 = (v73 as u32);
					v76 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
					v80 = (v74 == ((((v76.wrapping_shr(0u64 as u32) as u32)) & 15u32)));
					v83 = v80;
					break 'b9;
				} else {
					v83 = v70;
					break 'b9;
				}
			}
			'b13: {
				if v83 {
					v60 = 0u32;
					'l12: loop {
						v61 = v60.wrapping_add(1u32);
						v62 = any(&v10);
						if v62 {
							'b23: {
								v87 = (v61 < v55);
								if v87 {
									v90 = (v61 < v39);
									v93 = v90;
									break 'b23;
								} else {
									v93 = v87;
									break 'b23;
								}
							}
							'b33: {
								if v93 {
									v97 = (((v41.wrapping_add(((v61 as u64))) as u64)) as *const u8).read_unaligned();
									v98 = (v97 as u32);
									v100 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
									v106 = (v98 == ((((v100.wrapping_shr(((4u32.wrapping_mul(v61) as u64)) as u32) as u32)) & 15u32)));
									v109 = v106;
									break 'b33;
								} else {
									v109 = v93;
									break 'b33;
								}
							}
							if v109 {
								v60 = v61;
								continue 'l12;
							} else {
								v64 = v61;
								break 'b13;
							}
						} else {
							v64 = v61;
							break 'b13;
						}
					}
				} else {
					v64 = 0u32;
					break 'b13;
				}
			}
			'b22: {
				if ((v64 == v55)) {
					if ((v55 < v39)) {
						v118 = (((v41.wrapping_add(((v55 as u64))) as u64)) as *const u8).read_unaligned();
						v119 = (v118 as u32);
						v120 = (((v49 as u64)) as *const u32).read_unaligned();
						if ((v119 == v120)) {
							'b35: {
								if ((v43 < v45)) {
									(v128, v129) = (v43, v45);
									'l34: loop {
										'b46: {
											v131 = v128.wrapping_add(v129).checked_div(2u32).unwrap_or(0);
											v132 = i52b758473f82c88c(cx, fp.wrapping_add(5632), v10, a0, a1, v131, v55);
											if ((v132 < (0i64 as i32))) {
												v140 = v131.wrapping_add(1u32);
												(v143, v144) = (v140, v129);
												break 'b46;
											} else {
												(v143, v144) = (v128, v131);
												break 'b46;
											}
										}
										v145 = any(&v10);
										if v145 {
											if ((v143 < v144)) {
												(v128, v129) = (v143, v144);
												continue 'l34;
											} else {
												v135 = v143;
												break 'b35;
											}
										} else {
											v135 = v143;
											break 'b35;
										}
									}
								} else {
									v135 = v43;
									break 'b35;
								}
							}
							'b48: {
								if ((v135 < v45)) {
									(v152, v153) = (v135, v45);
									'l47: loop {
										'b60: {
											v155 = v152.wrapping_add(v153).checked_div(2u32).unwrap_or(0);
											v156 = i52b758473f82c88c(cx, fp.wrapping_add(5632), v10, a0, a1, v155, v55);
											if ((v156 <= (0i64 as i32))) {
												v164 = v155.wrapping_add(1u32);
												(v167, v168) = (v164, v153);
												break 'b60;
											} else {
												(v167, v168) = (v152, v155);
												break 'b60;
											}
										}
										v169 = any(&v10);
										if v169 {
											if ((v167 < v168)) {
												(v152, v153) = (v167, v168);
												continue 'l47;
											} else {
												v159 = v167;
												break 'b48;
											}
										} else {
											v159 = v167;
											break 'b48;
										}
									}
								} else {
									v159 = v135;
									break 'b48;
								}
							}
							'b62: {
								if ((v135 < v159)) {
									(v176, v177) = (v135, v159);
									'l61: loop {
										'b72: {
											v179 = v176.wrapping_add(v177).checked_div(2u32).unwrap_or(0);
											v180 = (((v49 as u64)) as *const u32).read_unaligned();
											v181 = i7568b23e47e517c8(cx, fp.wrapping_add(5632), v10, a1, v179, v180);
											v183 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
											if ((v181 < v183)) {
												v198 = v179.wrapping_add(1u32);
												(v201, v202) = (v198, v177);
												break 'b72;
											} else {
												(v201, v202) = (v176, v179);
												break 'b72;
											}
										}
										v203 = any(&v10);
										if v203 {
											if ((v201 < v202)) {
												(v176, v177) = (v201, v202);
												continue 'l61;
											} else {
												v186 = v201;
												break 'b62;
											}
										} else {
											v186 = v201;
											break 'b62;
										}
									}
								} else {
									v186 = v135;
									break 'b62;
								}
							}
							(((a0.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
							(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned(v55);
							(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(v135);
							(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(v186);
							v58 = true;
							break 'b3;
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
			'b32: {
				if v47 {
					v214 = 0u32;
					break 'b32;
				} else {
					v212 = (((v48.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v214 = v212;
					break 'b32;
				}
			}
			'b45: {
				if ((0u32 < v214)) {
					(v217, v218, v219) = (0u32, v16, v37);
					'l44: loop {
						'b57: {
							v220 = ia9a44d6e349543dd(cx, fp.wrapping_add(5632), v10, a1, v217);
							v222 = (((v220.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v223 = (v222 == 2u32);
							if v223 {
								v233 = (((v220.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
								v234 = (v233 > v55);
								v237 = v234;
								break 'b57;
							} else {
								v237 = v223;
								break 'b57;
							}
						}
						'b69: {
							if v237 {
								v239 = v220.wrapping_add(8u64);
								v243 = (((v239.wrapping_add(((2u32.wrapping_mul(v55) as u64))) as u64)) as *const u16).read_unaligned();
								v244 = (v243 as u32);
								v245 = (((v49 as u64)) as *const u32).read_unaligned();
								v246 = (v244 == v245);
								v249 = v246;
								break 'b69;
							} else {
								v249 = v237;
								break 'b69;
							}
						}
						'b77: {
							if v56 {
								v275 = v249;
								break 'b77;
							} else {
								v275 = v56;
								break 'b77;
							}
						}
						'b83: {
							if v275 {
								v251 = 0u32;
								'l82: loop {
									v252 = v220.wrapping_add(8u64);
									v256 = (((v252.wrapping_add(((2u32.wrapping_mul(v251) as u64))) as u64)) as *const u16).read_unaligned();
									v257 = (v256 as u32);
									v259 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
									v265 = (v257 == ((((v259.wrapping_shr(((4u32.wrapping_mul(v251) as u64)) as u32) as u32)) & 15u32)));
									v266 = bic_r(v10, v218);
									v267 = any(&v266);
									if v267 {
										v279 = v251.wrapping_add(1u32);
										if v267 {
											'b99: {
												v282 = (v279 < v55);
												if v282 {
													v285 = if any(&v266) { v265 } else { v282 };
													v288 = v285;
													break 'b99;
												} else {
													v288 = v282;
													break 'b99;
												}
											}
											if v288 {
												v251 = v279;
												continue 'l82;
											} else {
												v269 = v265;
												break 'b83;
											}
										} else {
											v269 = v265;
											break 'b83;
										}
									} else {
										v269 = v265;
										break 'b83;
									}
								}
							} else {
								v269 = v249;
								break 'b83;
							}
						}
						'b90: {
							v270 = bic_r(v10, v218);
							if ((!v269)) {
								(v295, v296) = (v218, v219);
								break 'b90;
							} else {
								v293 = any(&v270);
								if v293 {
									'b102: {
										(((a0.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(4u32);
										if ((v55 != 0u32)) {
											i33a604b7514c717e(cx, fp.wrapping_add(5632), v270, a0, v220);
											break 'b102;
										} else {
											v307 = (v220 as i64);
											v311 = (v307.wrapping_sub(((v48 as i64))).checked_div((1i64 as i64)).unwrap_or(0) as u32);
											v312 = a0.wrapping_add(340u64);
											v313 = v311.wrapping_add(40u32);
											v316 = (((v313 & ((!3u32)))) as i64);
											v319 = (((v48.wrapping_add(((v313 as u64))) as u64)) as *const i32).read_unaligned();
											(((v312 as u64)) as *mut u32).write_unaligned(((v316.wrapping_add((((v319 as i64)).wrapping_mul((4i64 as i64)))) as u32)));
											(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(0u32);
											v327 = a0.wrapping_add(332u64);
											v331 = (((v48.wrapping_add(((v313.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
											(((v327 as u64)) as *mut u32).write_unaligned(v331);
											break 'b102;
										}
									}
									'b111: {
										v335 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
										v336 = a0.wrapping_add(332u64);
										v337 = (((v336 as u64)) as *const u32).read_unaligned();
										if v293 {
											if ((v335 < v337)) {
												(v339, v340) = (v335, v337);
												'l112: loop {
													'b115: {
														v342 = v339.wrapping_add(v340).checked_div(2u32).unwrap_or(0);
														v344 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
														v346 = (((a0.wrapping_add(340u64) as u64)) as *const u32).read_unaligned();
														v351 = (((v344.wrapping_add(((v346.wrapping_add(4u32.wrapping_mul(v342)) as u64))) as u64)) as *const u32).read_unaligned();
														v352 = (((v49 as u64)) as *const u32).read_unaligned();
														v353 = i7568b23e47e517c8(cx, fp.wrapping_add(5632), v270, a1, v351, v352);
														v355 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
														if ((v353 < v355)) {
															v368 = v342.wrapping_add(1u32);
															(v371, v372) = (v368, v340);
															break 'b115;
														} else {
															(v371, v372) = (v339, v342);
															break 'b115;
														}
													}
													if v293 {
														if ((v371 < v372)) {
															(v339, v340) = (v371, v372);
															continue 'l112;
														} else {
															v358 = v371;
															break 'b111;
														}
													} else {
														v358 = v371;
														break 'b111;
													}
												}
											} else {
												v358 = v335;
												break 'b111;
											}
										} else {
											v358 = v335;
											break 'b111;
										}
									}
									(((v336 as u64)) as *mut u32).write_unaligned(v358);
									v360 = if any(&v270) { true } else { v219 };
									v361 = orr_r(v218, v270);
									(v295, v296) = (v361, v360);
									break 'b90;
								} else {
									(v295, v296) = (v218, v219);
									break 'b90;
								}
							}
						}
						v297 = bic_r(v10, v295);
						v298 = any(&v297);
						if v298 {
							v379 = v217.wrapping_add(1u32);
							if v298 {
								if ((v379 < v214)) {
									(v217, v218, v219) = (v379, v295, v296);
									continue 'l44;
								} else {
									(v225, v226) = (v295, v296);
									break 'b45;
								}
							} else {
								(v225, v226) = (v295, v296);
								break 'b45;
							}
						} else {
							(v225, v226) = (v295, v296);
							break 'b45;
						}
					}
				} else {
					(v225, v226) = (v16, v37);
					break 'b45;
				}
			}
			v227 = bic_r(v10, v225);
			v228 = if any(&v227) { false } else { v226 };
			v58 = v228;
			break 'b3;
		}
	}
	return v58;
}

/// `layer_kills_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i84abe53036b4510b(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: u64;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: bool;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: u32;
	let mut v20: R<2>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	'b5: {
		v1 = k;
		v6 = (l64(a0)[first(&v1) & 7] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v1, v8);
		v10 = any(&v9);
		if v10 {
			v13 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v1), R([vdupq_n_u32(0); 2]));
			v14 = v13;
			v15 = bic_r(v1, v14);
			v16 = any(&v15);
			if v16 {
				v22 = add64(a0, splat64(16u64 as u64));
				v23 = lda_u64(v22, v15);
				v24 = i4081054453975a81(cx, fp.wrapping_add(3072), v15, v23);
				v25 = lda_u64(v22, v15);
				v27 = lda_u32_o(add64(v25, splat64(8u64 as u64)), v15);
				v29 = bsl_r(v15, sub_r(v24, v27), splat(0u32 as u32));
				v20 = v29;
				break 'b5;
			} else {
				v20 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v18 = i5b2b9be2d0159a11(cx, fp.wrapping_add(0), v1, v6);
			v20 = splat(v18 as u32);
			break 'b5;
		}
	}
	return v20;
}

/// `consolidate_sort_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i84c40c85973fc5b1(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	i10479d4debb85a5b(cx, fp.wrapping_add(20480), v6);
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
				v68 = ib5638b3030290b67(cx, fp.wrapping_add(27136), v60, v66);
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
								v142 = i2760982919d6a61f(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `clif_f16_side`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i84dd810b47fc7bcc(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u64 {
	let mut v5: R<2>;
	let mut v23: u32;
	let mut v29: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: u32;
	let mut v41: u64;
	let mut v42: u32;
	let mut v47: u32;
	let mut v50: u32;
	let mut v55: u32;
	let mut v57: u32;
	let mut v66: u32;
	let mut v63: u32;
	let mut v68: u32;
	let mut v73: u32;
	let mut v79: u32;
	let mut v74: u64;
	let mut v75: u32;
	let mut v80: u64;
	let mut v81: u32;
	let mut v83: u32;
	let mut v86: u64;
	let mut v89: u32;
	let mut v90: u32;
	let mut v94: u32;
	let mut v91: u32;
	let mut v99: u32;
	let mut v103: u32;
	let mut v106: u32;
	let mut v113: u32;
	let mut v155: u32;
	let mut v114: u64;
	let mut v115: u64;
	let mut v118: u64;
	let mut v120: u64;
	let mut v122: u64;
	let mut v126: u64;
	let mut v127: u32;
	let mut v156: u64;
	let mut v158: u32;
	let mut v160: u32;
	let mut v137: u64;
	let mut v135: u64;
	let mut v165: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: bool;
	let mut v166: u64;
	let mut v145: u32;
	let mut v169: u64;
	let mut v176: u64;
	let mut v174: u64;
	'b3: {
		v5 = k;
		v23 = 4u32.wrapping_mul(a3);
		v29 = (((a1.wrapping_add((((44u32.wrapping_add(v23).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v35 = (((a1.wrapping_add((((60u32.wrapping_add(v23).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v37 = a4.wrapping_shr(10u32 as u32).wrapping_mul(4u32);
		v38 = i9c5f41e028bc8e44(cx, fp.wrapping_add(9216), v5, a0, v35, v37, 4u32);
		v39 = (v38 as u32);
		v41 = i9c5f41e028bc8e44(cx, fp.wrapping_add(9216), v5, a0, v35, v37.wrapping_add(4u32), 4u32);
		v42 = (v41 as u32);
		v47 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v50 = v47.wrapping_add(255u32).wrapping_shr(8u32 as u32).wrapping_sub(v37);
		if ((4u32 < v50)) {
			v55 = 4u32;
			break 'b3;
		} else {
			v55 = v50;
			break 'b3;
		}
	}
	'b6: {
		v57 = (a4.wrapping_shr(8u32 as u32) & 3u32);
		if ((v57 == 0u32)) {
			v66 = 0u32;
			break 'b6;
		} else {
			'b11: {
				v63 = v39.wrapping_add(2u32.wrapping_mul(v57.wrapping_sub(1u32)));
				if ((v63 < v42)) {
					v73 = v63;
					break 'b11;
				} else {
					v73 = v42;
					break 'b11;
				}
			}
			v74 = i9c5f41e028bc8e44(cx, fp.wrapping_add(9216), v5, a0, v29, v73, 2u32);
			v75 = (v74 as u32);
			v66 = v75;
			break 'b6;
		}
	}
	'b12: {
		v68 = v39.wrapping_add(2u32.wrapping_mul(v57));
		if ((v68 < v42)) {
			v79 = v68;
			break 'b12;
		} else {
			v79 = v42;
			break 'b12;
		}
	}
	'b16: {
		v80 = i9c5f41e028bc8e44(cx, fp.wrapping_add(9216), v5, a0, v29, v79, 2u32);
		v81 = (v80 as u32);
		v83 = v39.wrapping_add(2u32.wrapping_mul(v55));
		v86 = ((((a4 & 255u32)) as u64)).wrapping_mul(72340172838076673u64);
		if ((v66 < v81)) {
			(v89, v90) = (v66, v66);
			'l15: loop {
				'b21: {
					v91 = v83.wrapping_add(v89);
					if ((v91 < v42)) {
						v113 = v91;
						break 'b21;
					} else {
						v113 = v42;
						break 'b21;
					}
				}
				'b27: {
					v114 = i9c5f41e028bc8e44(cx, fp.wrapping_add(9216), v5, a0, v29, v113, 8u32);
					v115 = (v114 | 9259542123273814144u64);
					v118 = v115.wrapping_sub(((v86 & ((!9259542123273814144u64)))));
					v120 = (((!v114)) & v86);
					v122 = (!((v114 ^ v86)));
					v126 = (9259542123273814144u64 & ((v120 | ((v122 & ((!v118)))))));
					v127 = v81.wrapping_sub(v89);
					if ((v127 >= 8u32)) {
						v137 = v126;
						break 'b27;
					} else {
						v135 = (v126 & 1u64.wrapping_shl(((8u32.wrapping_mul(v127) as u64)) as u32).wrapping_sub(1u64));
						v137 = v135;
						break 'b27;
					}
				}
				v140 = (((((v137 as u64)) as u64)).count_ones() as u64);
				v142 = v90.wrapping_add(((v140 as u32)));
				v143 = any(&v5);
				if v143 {
					v145 = v89.wrapping_add(8u32);
					if v143 {
						if ((v145 < v81)) {
							(v89, v90) = (v145, v142);
							continue 'l15;
						} else {
							v94 = v142;
							break 'b16;
						}
					} else {
						v94 = v142;
						break 'b16;
					}
				} else {
					v94 = v142;
					break 'b16;
				}
			}
		} else {
			v94 = v66;
			break 'b16;
		}
	}
	'b22: {
		v99 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v103 = (v99.wrapping_shr(((v23.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
		v106 = v39.wrapping_add(2u32.wrapping_mul(v55.wrapping_sub(1u32)));
		if ((v106 < v42)) {
			v155 = v106;
			break 'b22;
		} else {
			v155 = v42;
			break 'b22;
		}
	}
	'b28: {
		v156 = i9c5f41e028bc8e44(cx, fp.wrapping_add(9216), v5, a0, v29, v155, 2u32);
		v158 = v83.wrapping_add(((v156 as u32)));
		v160 = v158.wrapping_add(v94.wrapping_mul(v103));
		if ((v160 < v42)) {
			v165 = v160;
			break 'b28;
		} else {
			v165 = v42;
			break 'b28;
		}
	}
	'b35: {
		v166 = i9c5f41e028bc8e44(cx, fp.wrapping_add(9216), v5, a0, v29, v165, 8u32);
		if ((v103 >= 8u32)) {
			v169 = (!0u64);
			v176 = v169;
			break 'b35;
		} else {
			v174 = 1u64.wrapping_shl(((v103.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v176 = v174;
			break 'b35;
		}
	}
	return ((v166 & v176));
}

/// `ch_lower_fn`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i84e99c1d125e2892(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<4>, a5: R<4>, a6: R<2>, a7: u64, a8: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v424: R<4>;
	let mut v425: u64;
	let mut v426: u64;
	let mut v427: R<4>;
	let mut v428: R<4>;
	let mut v429: u64;
	let mut v430: u64;
	let mut v431: R<4>;
	let mut v13: R<2>;
	let mut v19: u32;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v40: u64;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v47: R<4>;
	let mut v51: R<4>;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v59: R<4>;
	let mut v63: R<4>;
	let mut v66: R<4>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<4>;
	let mut v72: R<4>;
	let mut v76: R<4>;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v81: R<4>;
	let mut v434: u64;
	let mut v83: R<4>;
	let mut v432: u64;
	let mut v84: R<4>;
	let mut v433: u64;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v180: R<4>;
	let mut v187: R<4>;
	let mut v188: R<2>;
	let mut v200: R<4>;
	let mut v207: R<4>;
	let mut v214: R<4>;
	let mut v220: R<4>;
	let mut v223: R<2>;
	let mut v224: u32;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v244: R<2>;
	let mut v245: u32;
	let mut v246: R<2>;
	let mut v250: R<4>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v257: R<2>;
	let mut v258: R<4>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: bool;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v270: R<2>;
	let mut v417: R<2>;
	let mut v421: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: bool;
	let mut v283: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v296: R<2>;
	let mut v299: R<2>;
	let mut v284: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v312: R<4>;
	let mut v313: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: bool;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v300: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v307: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: bool;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: bool;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v363: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v371: R<2>;
	let mut v373: R<2>;
	let mut v375: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v382: R<2>;
	let mut v394: R<4>;
	let mut v395: R<4>;
	let mut v402: R<4>;
	let mut v403: R<4>;
	let mut v410: R<2>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v412: u32;
	'b3: {
		v3 = k;
		v424 = fla((fp as u64).wrapping_add(0), 4);
		v425 = (fp as u64).wrapping_add(0);
		v426 = a7.wrapping_sub(v425);
		v427 = add64(v424, splat64(v426 as u64));
		v428 = fla((fp as u64).wrapping_add(0), 4);
		v429 = (fp as u64).wrapping_add(0);
		v430 = a8.wrapping_sub(v429);
		v431 = add64(v428, splat64(v430 as u64));
		v13 = R([vdupq_n_u32(0); 2]);
		v19 = 0u32;
		v36 = add64(a0, splat64(180u64 as u64));
		v37 = lda_u32(v36, v3);
		v38 = i3c4ce2bbba60dee5(cx, fp.wrapping_add(33280), v3, a0, v37, a6);
		v39 = fla((fp as u64).wrapping_add(29952), 80);
		v40 = (l64(a0)[first(&v3) & 7] as u64);
		v42 = eq64(a0, splat64(v40 as u64));
		v43 = bic_r(v3, v42);
		v44 = any(&v43);
		if v44 {
			id066f32d934c4585(cx, fp.wrapping_add(33280), v3, a0, v38);
			v47 = fla((fp as u64).wrapping_add(41984), 80);
			cpyb((fp as u64).wrapping_add(29952), (fp as u64).wrapping_add(41984), &v3, 80);
			break 'b3;
		} else {
			i58705c9b4b9f16b9(cx, fp.wrapping_add(33280), v3, v40, v38);
			v51 = fla((fp as u64).wrapping_add(41984), 80);
			cpyb((fp as u64).wrapping_add(29952), (fp as u64).wrapping_add(41984), &v3, 80);
			break 'b3;
		}
	}
	'b6: {
		v54 = i0317259ba8ad839f(cx, fp.wrapping_add(33280), v3, v39, a6, splat(2u32 as u32));
		v55 = lda_u32(v36, v3);
		v56 = i3c4ce2bbba60dee5(cx, fp.wrapping_add(33280), v3, a0, v55, a6);
		if v44 {
			id066f32d934c4585(cx, fp.wrapping_add(33280), v3, a0, v56);
			v59 = fla((fp as u64).wrapping_add(41984), 80);
			cpyb((fp as u64).wrapping_add(29952), (fp as u64).wrapping_add(41984), &v3, 80);
			break 'b6;
		} else {
			i58705c9b4b9f16b9(cx, fp.wrapping_add(33280), v3, v40, v56);
			v63 = fla((fp as u64).wrapping_add(41984), 80);
			cpyb((fp as u64).wrapping_add(29952), (fp as u64).wrapping_add(41984), &v3, 80);
			break 'b6;
		}
	}
	'b9: {
		v66 = i0317259ba8ad839f(cx, fp.wrapping_add(33280), v3, v39, a6, splat(3u32 as u32));
		v67 = lda_u32(v36, v3);
		v68 = i3c4ce2bbba60dee5(cx, fp.wrapping_add(25600), v3, a0, v67, a6);
		v69 = fla((fp as u64).wrapping_add(22272), 80);
		if v44 {
			id066f32d934c4585(cx, fp.wrapping_add(25600), v3, a0, v68);
			v72 = fla((fp as u64).wrapping_add(34304), 80);
			cpyb((fp as u64).wrapping_add(22272), (fp as u64).wrapping_add(34304), &v3, 80);
			break 'b9;
		} else {
			i58705c9b4b9f16b9(cx, fp.wrapping_add(25600), v3, v40, v68);
			v76 = fla((fp as u64).wrapping_add(34304), 80);
			cpyb((fp as u64).wrapping_add(22272), (fp as u64).wrapping_add(34304), &v3, 80);
			break 'b9;
		}
	}
	'b12: {
		v79 = i0317259ba8ad839f(cx, fp.wrapping_add(25600), v3, v69, a6, splat(5u32 as u32));
		v80 = i26c82d4d1c13b74e(cx, fp.wrapping_add(15872), v3, a0, a4, a5, v54, v66);
		v81 = fla((fp as u64).wrapping_add(10496), 4);
		v434 = (fp as u64).wrapping_add(10496);
		{ let v = splat(4294967295u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v3, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v83 = fla((fp as u64).wrapping_add(9984), 4);
		v432 = (fp as u64).wrapping_add(9984);
		v84 = fla((fp as u64).wrapping_add(10240), 4);
		v433 = (fp as u64).wrapping_add(10240);
		v85 = ic8061f1d3d2363bc(cx, fp.wrapping_add(15872), v3, a0, a1, a2, a3, a4, a5, a6, v80, v432, v433);
		v86 = v85;
		v87 = and_r(v3, v86);
		v88 = bic_r(v3, v86);
		v89 = any(&v87);
		if v89 {
			v91 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(9984)).wrapping_add(0) as *const u32).add(4 * r))));
			v92 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(0) as *const u32).add(4 * r))));
			v93 = ie0bff5965425d913(cx, fp.wrapping_add(15872), v87, a1, v79, v80, v91, v92, v434);
			v96 = v93;
			break 'b12;
		} else {
			v96 = splat(v19 as u32);
			break 'b12;
		}
	}
	'b15: {
		v97 = bsl_r(v88, splat(4294967295u32 as u32), v96);
		v99 = ceq_r(v97, splat(4294967295u32 as u32));
		v100 = and_r(v3, v99);
		v101 = any(&v100);
		if v101 {
			v104 = ceq_r(v80, splat(0u32 as u32));
			v105 = bic_r(v100, v104);
			v108 = i593bfa1ee7f53452(cx, fp.wrapping_add(15872), v100, a1, v79, bsl_r(v105, sub_r(v80, splat(1u32 as u32)), splat(0u32 as u32)));
			v110 = ceq_r(v108, splat(4294967295u32 as u32));
			v111 = bic_r(v100, v110);
			v112 = bsl_r(v111, splat(11u32 as u32), splat(10u32 as u32));
			(v115, v116) = (v100, v112);
			break 'b15;
		} else {
			(v115, v116) = (v13, splat(v19 as u32));
			break 'b15;
		}
	}
	'b20: {
		v117 = bic_r(v3, v115);
		v118 = any(&v117);
		if v118 {
			'b21: {
				v120 = sub_r(v80, splat(1u32 as u32));
				v121 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(4 * r))));
				v122 = ibc55c89373b35c4d(cx, fp.wrapping_add(15872), v117, a1, v121);
				v123 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(4 * r))));
				v129 = lda_u32_o(add64(a1, cat_w(add_r(add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v123)), splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v117);
				v130 = and_r(v129, splat(255u32 as u32));
				v132 = cne_r(v97, splat(0u32 as u32));
				v133 = and_r(v117, v132);
				v134 = any(&v133);
				if v134 {
					v139 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(4 * r))));
					v140 = add_r(splat(1u32 as u32), v97);
					v142 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v139));
					v147 = lda_u32_o(add64(a1, cat_w(add_r(v142, mul_r(splat(4u32 as u32), v140)), R([vdupq_n_u32(0); 2]))), v133);
					v150 = bsl_r(v133, and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v147.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), v130);
					v153 = bsl_r(v133, and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v147.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(15u32 as u32)), v120);
					v155 = bsl_r(v133, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v147.0[r], vdupq_n_s32(-(((20u32 as u32) % 32) as i32))))), splat(528u32 as u32));
					v157 = and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v147.0[r], vdupq_n_s32(-(((4u32 as u32) % 32) as i32))))), splat(15u32 as u32));
					v160 = and_r(v122, clt_r(v157, splat(2u32 as u32)));
					v161 = bic_r(v133, v160);
					v164 = bsl_r(v133, bsl_r(v161, v157, sub_r(splat(1u32 as u32), v157)), v120);
					(v167, v168, v169, v170) = (v153, v150, v155, v164);
					break 'b21;
				} else {
					(v167, v168, v169, v170) = (v120, v130, splat(528u32 as u32), v120);
					break 'b21;
				}
			}
			sta_u32_o(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), a3)), R([vdupq_n_u32(0); 2]))), v117, splat(9u32 as u32));
			v180 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2])));
			sta_u32_o(v180, v117, (lo::<2, 4>(v79)));
			v187 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2])));
			v188 = add_r(v167, splat(1u32 as u32));
			sta_u32_o(v187, v117, v188);
			sta_u32_o(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v117, v168);
			v200 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2])));
			sta_u32_o(v200, v117, (lo::<2, 4>(v54)));
			v207 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2])));
			sta_u32_o(v207, v117, (lo::<2, 4>(v66)));
			v214 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2])));
			sta_u32(v214, v117, splat(4294967295u32 as u32));
			v220 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(a3, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2])));
			sta_u32(v220, v117, splat(0u32 as u32));
			(v223, v224, v225, v226, v227, v228) = (v117, 0u32, splat(4294967295u32 as u32), v116, v115, splat(0u32 as u32));
			'l22: loop {
				'b27: {
					v229 = any(&v223);
					if v229 {
						v239 = cle_r(splat(v224 as u32), v167);
						v240 = and_r(v223, v239);
						v241 = any(&v240);
						if v241 {
							'b34: {
								v244 = add_r(a3, splat(8u32 as u32));
								v245 = 4u32.wrapping_mul(v224);
								v246 = add_r(v244, splat(v245 as u32));
								v250 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), v246)), R([vdupq_n_u32(0); 2])));
								sta_u32(v250, v240, splat(0u32 as u32));
								v253 = ceq_r(splat(v224 as u32), v167);
								v254 = bic_r(v240, v253);
								v257 = bsl_r(v254, and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v169.0[r], vdupq_n_s32(-(((v245 as u32) % 32) as i32))))), splat(15u32 as u32)), splat(4294967295u32 as u32));
								v258 = fla((fp as u64).wrapping_add(14336), 8);
								{ let o = ld64n((fp as u64).wrapping_add(14336) as u64); st64n((fp as u64).wrapping_add(14336) as u64, bsl_w(v240, splat64((0i64 as i64) as u64), o)); }
								v261 = cne_r(v257, splat(15u32 as u32));
								v262 = and_r(v240, v261);
								v263 = any(&v262);
								if v263 {
									'b37: {
										v266 = bic_r(v262, v253);
										v267 = any(&v266);
										if v267 {
											'b40: {
												v278 = ceq_r(v257, splat(14u32 as u32));
												v279 = bic_r(v266, v278);
												v280 = any(&v279);
												if v280 {
													v292 = and_r(v122, clt_r(v257, splat(2u32 as u32)));
													v293 = bic_r(v279, v292);
													v296 = bsl_r(v279, bsl_r(v293, v257, sub_r(splat(1u32 as u32), v257)), v120);
													v299 = v296;
													break 'b40;
												} else {
													v299 = v120;
													break 'b40;
												}
											}
											v300 = bsl_r(v266, v299, v170);
											v283 = v300;
											break 'b37;
										} else {
											v283 = v170;
											break 'b37;
										}
									}
									'b46: {
										v284 = i3e65cbee0ce05eac(cx, fp.wrapping_add(15872), v262, a0, a1, a4, a5, a6, v283);
										v286 = ceq_r(v284, splat(4294967295u32 as u32));
										v287 = bic_r(v262, v286);
										v288 = any(&v287);
										if v288 {
											v303 = i2e26a3660db06edc(cx, fp.wrapping_add(15872), v287, a0, a4, cat_w(v284, R([vdupq_n_u32(0); 2])), v258);
											v304 = bsl_r(v287, v303, splat(0u32 as u32));
											v307 = v304;
											break 'b46;
										} else {
											v307 = splat(0u32 as u32);
											break 'b46;
										}
									}
									v308 = bsl_r(v262, v307, splat(7u32 as u32));
									v309 = and_r(v262, v286);
									{ let o = ld64n((fp as u64).wrapping_add(14336) as u64); st64n((fp as u64).wrapping_add(14336) as u64, bsl_w(v309, splat64((0i64 as i64) as u64), o)); }
									v270 = v308;
									break 'b34;
								} else {
									v270 = splat(7u32 as u32);
									break 'b34;
								}
							}
							'b45: {
								v272 = ceq_r(v270, splat(1u32 as u32));
								v273 = and_r(v240, v272);
								v274 = bic_r(v240, v272);
								v275 = any(&v273);
								if v275 {
									v312 = ld64n((fp as u64).wrapping_add(14336) as u64);
									v313 = i0978926a3f0b12c5(cx, fp.wrapping_add(15872), v273, a1, a2, v246, v312);
									v315 = cne_r(v313, splat(4294967295u32 as u32));
									v316 = and_r(v273, v315);
									v317 = bic_r(v273, v315);
									v318 = bsl_r(v316, splat(2u32 as u32), v270);
									v324 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(v313, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v316);
									v325 = bsl_r(v316, v324, splat(0u32 as u32));
									v326 = any(&v317);
									if v326 {
										'b51: {
											v351 = and_r(v317, v253);
											v352 = bic_r(v317, v253);
											v353 = any(&v351);
											if v353 {
												v356 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v426 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
												v357 = bsl_r(v351, v356, v225);
												v358 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v426 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
												{ let v = add_r(v358, splat(1u32 as u32)); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v426 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v351, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v426 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
												v363 = bsl_r(v351, orr_r(orr_r(v357, splat(64768u32 as u32)), splat(0u32 as u32)), v325);
												(v366, v367) = (v363, v357);
												break 'b51;
											} else {
												(v366, v367) = (v325, v225);
												break 'b51;
											}
										}
										v368 = bsl_r(v352, splat(11u32 as u32), v226);
										v369 = orr_r(v227, v352);
										(v329, v330, v331, v332, v333) = (v318, v368, v369, v366, v367);
										break 'b45;
									} else {
										(v329, v330, v331, v332, v333) = (v318, v226, v227, v325, v225);
										break 'b45;
									}
								} else {
									(v329, v330, v331, v332, v333) = (v270, v226, v227, splat(0u32 as u32), v225);
									break 'b45;
								}
							}
							'b52: {
								v335 = ceq_r(v329, splat(6u32 as u32));
								v336 = and_r(v274, v335);
								v337 = bic_r(v274, v335);
								v339 = cne_r(splat(v224 as u32), v167);
								v340 = and_r(v336, v339);
								v341 = bsl_r(v340, splat(11u32 as u32), v330);
								v342 = orr_r(v331, v340);
								v344 = ceq_r(v329, splat(0u32 as u32));
								v345 = and_r(v337, v344);
								v346 = bsl_r(v345, splat(8u32 as u32), v341);
								v347 = orr_r(v342, v345);
								v348 = bic_r(v240, v347);
								v349 = any(&v348);
								if v349 {
									v371 = ceq_r(v329, splat(2u32 as u32));
									v373 = orr_r(v371, ceq_r(v329, splat(4u32 as u32)));
									v375 = orr_r(v373, ceq_r(v329, splat(5u32 as u32)));
									v378 = orr_r(v375, ceq_r(v329, splat(7u32 as u32)));
									v379 = and_r(v348, v378);
									v382 = bsl_r(v379, orr_r(v228, splat(1u32.wrapping_shl(v224 as u32) as u32)), v228);
									sta_u32(v250, v348, v329);
									sta_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(v246, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v348, v332);
									v394 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(v246, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2])));
									v395 = ld64n((fp as u64).wrapping_add(14336) as u64);
									sta_u32(v394, v348, (lo::<2, 4>(v395)));
									v402 = add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), add_r(v246, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
									v403 = ld64n((fp as u64).wrapping_add(14336) as u64);
									sta_u32(v402, v348, (lo::<2, 4>(shr64(v403, (32u64 as u32) % 64))));
									v410 = v382;
									break 'b52;
								} else {
									v410 = v228;
									break 'b52;
								}
							}
							if v349 {
								v412 = v224.wrapping_add(1u32);
								(v223, v224, v225, v226, v227, v228) = (v348, v412, v333, v346, v347, v410);
								continue 'l22;
							} else {
								(v231, v232, v233, v234) = (v347, v333, v410, v346);
								break 'b27;
							}
						} else {
							(v231, v232, v233, v234) = (v227, v225, v228, v226);
							break 'b27;
						}
					} else {
						(v231, v232, v233, v234) = (v227, v225, v228, v226);
						break 'b27;
					}
				}
				v235 = bic_r(v117, v231);
				v236 = any(&v235);
				if v236 {
					sta_u32(v214, v235, v232);
					sta_u32(v220, v235, v233);
					v417 = add_r(a3, splat(8u32 as u32));
					{ let v = add_r(v417, mul_r(splat(4u32 as u32), v188)); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v430 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v235, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v430 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v421 = bsl_r(v235, splat(0u32 as u32), v234);
					v137 = v421;
					break 'b20;
				} else {
					v137 = v234;
					break 'b20;
				}
			}
		} else {
			v137 = v116;
			break 'b20;
		}
	}
	return v137;
}

/// `wave_source_scan_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i84e9a7e6d30e700f(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v13: R<2>;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v68: u32;
	let mut v72: u32;
	let mut v76: u64;
	let mut v79: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v97: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v102: R<2>;
	let mut v107: u32;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v131: u32;
	let mut v132: u32;
	let mut v133: u32;
	let mut v136: R<2>;
	let mut v137: u32;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v154: u32;
	let mut v161: u32;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v171: bool;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v194: u32;
	let mut v182: R<2>;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v205: u32;
	let mut v200: u32;
	let mut v201: u64;
	let mut v203: u32;
	let mut v190: u32;
	let mut v206: u64;
	let mut v207: u32;
	let mut v208: u64;
	let mut v210: u32;
	let mut v211: u32;
	let mut v216: u64;
	let mut v217: bool;
	let mut v226: u64;
	let mut v227: bool;
	let mut v234: u32;
	let mut v235: u64;
	let mut v238: u32;
	let mut v239: u64;
	let mut v240: u32;
	let mut v241: u64;
	let mut v243: u32;
	let mut v244: u64;
	let mut v247: R<2>;
	let mut v248: u32;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: bool;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v262: u64;
	let mut v263: u32;
	let mut v270: u32;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v280: bool;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v325: u64;
	let mut v326: R<4>;
	let mut v327: u64;
	let mut v288: u32;
	let mut v294: u64;
	let mut v299: R<2>;
	let mut v301: u32;
	let mut v307: u64;
	let mut v312: R<2>;
	let mut v285: R<2>;
	let mut v286: bool;
	let mut v314: u32;
	v13 = k;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (fp as u64).wrapping_add(7936);
	v63 = (fp as u64).wrapping_add(13568);
	i10479d4debb85a5b(cx, fp.wrapping_add(25088), v13);
	v65 = (fp as u64).wrapping_add(41984);
	core::ptr::copy((v65 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	core::ptr::copy((v63 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v68 = ia215259217eebe44(cx, fp.wrapping_add(25088), v13, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v72 = i6506bd37c82c5674(cx, fp.wrapping_add(25088), v13, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v60) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v89 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v90 = (v89 != 0u32);
			if v90 {
				v97 = v90;
				break 'b5;
			} else {
				v94 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v95 = (v94 != 0u32);
				v97 = v95;
				break 'b5;
			}
		}
		if v97 {
			return ;
		} else {
			v102 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(8u32) as u32), a28);
			v107 = (((v86.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v109 = cge_r(v102, splat(v107 as u32));
			v110 = and_r(v13, v109);
			v111 = bic_r(v13, v110);
			v112 = any(&v111);
			if v112 {
				v115 = cne_r(v102, splat(0u32 as u32));
				v116 = and_r(v111, v115);
				v117 = orr_r(v110, v116);
				v118 = bic_r(v111, v117);
				v119 = any(&v118);
				if v119 {
					v123 = (((v76.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v124 = ic615d51c72033cfa(cx, fp.wrapping_add(25088), v118, v62, v123);
					v126 = (((v76.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v127 = ic615d51c72033cfa(cx, fp.wrapping_add(25088), v118, v62, v126);
					v129 = (((v127.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v131 = (((v124.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
					v132 = 4u32.wrapping_add(v131);
					v133 = (((v79 as u64)) as *const u32).read_unaligned();
					(v136, v137, v138, v139, v140) = (v118, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					'l12: loop {
						'b17: {
							v141 = any(&v136);
							if v141 {
								v148 = splat(if ((v137 < v129)) { u32::MAX } else { 0 });
								v149 = and_r(v136, v148);
								v150 = any(&v149);
								if v150 {
									'b24: {
										v154 = (((v127.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v161 = (((v127.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v154.wrapping_mul(v137).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
										v164 = splat(if ((v161.wrapping_shr(28u32 as u32) != 1u32)) { u32::MAX } else { 0 });
										v165 = and_r(v149, v164);
										v166 = bic_r(v149, v165);
										v167 = bic_r(v166, v117);
										v168 = any(&v167);
										if v168 {
											v171 = i919c6eb12be9d486(cx, fp.wrapping_add(25088), v167, v124, v127, v137, v133);
											if v171 {
												v182 = bsl_r(v167, add_r(v138, splat(((v161 & 268435455u32)) as u32)), v138);
												(v174, v175, v176) = (v182, v139, v140);
												break 'b24;
											} else {
												v186 = bsl_r(v167, add_r(v139, splat(((v161 & 268435455u32)) as u32)), v139);
												v188 = bsl_r(v167, add_r(v140, splat(1u32 as u32)), v140);
												(v174, v175, v176) = (v138, v186, v188);
												break 'b24;
											}
										} else {
											(v174, v175, v176) = (v138, v139, v140);
											break 'b24;
										}
									}
									v177 = bic_r(v149, v117);
									v178 = any(&v177);
									if v178 {
										v190 = v137.wrapping_add(1u32);
										(v136, v137, v138, v139, v140) = (v177, v190, v174, v175, v176);
										continue 'l12;
									} else {
										(v143, v144, v145) = (v175, v174, v176);
										break 'b17;
									}
								} else {
									(v143, v144, v145) = (v139, v138, v140);
									break 'b17;
								}
							} else {
								(v143, v144, v145) = (v139, v138, v140);
								break 'b17;
							}
						}
						if v119 {
							'b29: {
								v194 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								if ((v194 != 0u32)) {
									v205 = 0u32;
									break 'b29;
								} else {
									v200 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v201 = ic615d51c72033cfa(cx, fp.wrapping_add(25088), v118, v62, v200);
									v203 = (((v201.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
									v205 = v203;
									break 'b29;
								}
							}
							v206 = v76.wrapping_add(28u64);
							v207 = (((v206 as u64)) as *const u32).read_unaligned();
							v208 = ic615d51c72033cfa(cx, fp.wrapping_add(25088), v118, v62, v207);
							v210 = (((v208.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v211 = 4u32.wrapping_mul(v132);
							v216 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v211 as u32), add_r(splat(v205 as u32), v143))), R([vdupq_n_u32(0); 2])))[first(&v118) & 7] as u64);
							v217 = if537d84ca135c3d2(cx, fp.wrapping_add(25088), v118, v87, 4u32, v216);
							if ((!v217)) {
								return ;
							} else {
								if v119 {
									v226 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v211 as u32), add_r(splat(v210 as u32), v144))), R([vdupq_n_u32(0); 2])))[first(&v118) & 7] as u64);
									v227 = if537d84ca135c3d2(cx, fp.wrapping_add(25088), v118, v87, 7u32, v226);
									if ((!v227)) {
										return ;
									} else {
										if v119 {
											v234 = (((v76.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
											v235 = ic615d51c72033cfa(cx, fp.wrapping_add(25088), v118, v62, v234);
											i55575303f6515ff0(cx, fp.wrapping_add(25088), v118, v124, v127, v235, v129, v133, 1u32);
											v238 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
											v239 = ic615d51c72033cfa(cx, fp.wrapping_add(25088), v118, v62, v238);
											v240 = (((v206 as u64)) as *const u32).read_unaligned();
											v241 = ic615d51c72033cfa(cx, fp.wrapping_add(25088), v118, v62, v240);
											v243 = (((v76.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
											v244 = ic615d51c72033cfa(cx, fp.wrapping_add(25088), v118, v62, v243);
											(v247, v248, v249, v250) = (v118, 0u32, splat(v210 as u32), splat(v205 as u32));
											'l38: loop {
												'b43: {
													v251 = any(&v247);
													if v251 {
														v257 = splat(if ((v248 < v129)) { u32::MAX } else { 0 });
														v258 = and_r(v247, v257);
														v259 = any(&v258);
														if v259 {
															'b50: {
																v262 = v127.wrapping_add(324u64);
																v263 = (((v262 as u64)) as *const u32).read_unaligned();
																v270 = (((v127.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v263.wrapping_mul(v248).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
																v273 = splat(if ((v270.wrapping_shr(28u32 as u32) != 1u32)) { u32::MAX } else { 0 });
																v274 = and_r(v258, v273);
																v275 = bic_r(v258, v274);
																v276 = bic_r(v275, v117);
																v277 = any(&v276);
																if v277 {
																	v280 = i919c6eb12be9d486(cx, fp.wrapping_add(25088), v276, v124, v127, v248, v133);
																	if v280 {
																		v288 = (((v262 as u64)) as *const u32).read_unaligned();
																		v294 = v127.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v288.wrapping_mul(v248).wrapping_add(3u32))) as u64)));
																		(((v294 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(268435456u32 as u32), v249))[last(&v276)] as u32));
																		v299 = bsl_r(v276, add_r(v249, splat(((v270 & 268435455u32)) as u32)), v249);
																		(v283, v284) = (v299, v250);
																		break 'b50;
																	} else {
																		v301 = (((v262 as u64)) as *const u32).read_unaligned();
																		v307 = v127.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v301.wrapping_mul(v248).wrapping_add(3u32))) as u64)));
																		(((v307 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(268435456u32 as u32), v250))[last(&v276)] as u32));
																		v312 = bsl_r(v276, add_r(v250, splat(((v270 & 268435455u32)) as u32)), v250);
																		(v283, v284) = (v249, v312);
																		break 'b50;
																	}
																} else {
																	(v283, v284) = (v249, v250);
																	break 'b50;
																}
															}
															v285 = bic_r(v258, v117);
															v286 = any(&v285);
															if v286 {
																v314 = v248.wrapping_add(1u32);
																(v247, v248, v249, v250) = (v285, v314, v283, v284);
																continue 'l38;
															} else {
																(v253, v254) = (v284, v283);
																break 'b43;
															}
														} else {
															(v253, v254) = (v250, v249);
															break 'b43;
														}
													} else {
														(v253, v254) = (v250, v249);
														break 'b43;
													}
												}
												if v119 {
													(((v239.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v253)[last(&v118)] as u32));
													(((v239.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v132);
													(((v241.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v254)[last(&v118)] as u32));
													(((v241.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v132);
													v325 = v244.wrapping_add(336u64);
													v326 = cat_w(v145, R([vdupq_n_u32(0); 2]));
													v327 = (((v325 as u64)) as *const u64).read_unaligned();
													(((v325 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v327 as u64), v326))[last(&v118)] as u64));
													return ;
												} else {
													return ;
												}
											}
										} else {
											return ;
										}
									}
								} else {
									return ;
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
		}
	}
}

/// `consolidate_encruns_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i8516eccf3e25eb19(cx: Cx) {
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
	i309d648066ac925d(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `merge_seal`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i859f3847e4296194(cx: Cx) {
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
	ica4a8226416ec3b7(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `delta_batch_in_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i85e04518d080bba0(cx: &Cx, fp: *mut u8, k: R<2>, a3: R<2>) {
	let a0: u64 = (*cx.argv.add(0) as u64);
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let mut v6: R<2>;
	let mut v20: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v33: u32;
	let mut v34: bool;
	let mut v43: u64;
	let mut v44: u32;
	let mut v49: u32;
	let mut v56: u64;
	let mut v69: u32;
	let mut v76: u32;
	let mut v105: u32;
	let mut v88: u64;
	let mut v93: u32;
	let mut v97: u32;
	v6 = k;
	v20 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v21 = (((a0 as u64)) as *const u32).read_unaligned();
	v23 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v25 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v27 = cne_r(a3, splat(0u32 as u32));
	v28 = and_r(v6, v27);
	v29 = bic_r(v6, v28);
	v30 = any(&v29);
	if v30 {
		'b5: {
			v33 = (((a2.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v34 = (v33 != 0u32);
			if v34 {
				(((a2.wrapping_add((((8u32.wrapping_add(v20) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(1u32);
				break 'b5;
			} else {
				v43 = a2.wrapping_add(8u64);
				v44 = (((v43 as u64)) as *const u32).read_unaligned();
				(((v43 as u64)) as *mut u32).write_unaligned(v44.wrapping_add(1u32));
				break 'b5;
			}
		}
		if v30 {
			if ((0u32 < v21)) {
				v49 = 0u32;
				'l10: loop {
					'b13: {
						v56 = a1.wrapping_add((((v49.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
						if v34 {
							(((v56.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
							break 'b13;
						} else {
							break 'b13;
						}
					}
					'b18: {
						if v30 {
							if ((0u32 < v23)) {
								v69 = 0u32;
								'l19: loop {
									'b26: {
										v76 = (((a2.wrapping_add((((v25.wrapping_add(v49.wrapping_mul(v23)).wrapping_add(v69) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
										if ((v76 != 4294967295u32)) {
											v88 = v56.wrapping_add((((60u32.wrapping_add(v69) as u64)).wrapping_mul(4u64)));
											v93 = (((a2.wrapping_add((((72u32.wrapping_add(v76) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											(((v88 as u64)) as *mut u32).write_unaligned(v93);
											break 'b26;
										} else {
											break 'b26;
										}
									}
									if v30 {
										v97 = v69.wrapping_add(1u32);
										if v30 {
											if ((v97 < v23)) {
												v69 = v97;
												continue 'l19;
											} else {
												break 'b18;
											}
										} else {
											break 'b18;
										}
									} else {
										break 'b18;
									}
								}
							} else {
								break 'b18;
							}
						} else {
							break 'b18;
						}
					}
					if v30 {
						v105 = v49.wrapping_add(1u32);
						if v30 {
							if ((v105 < v21)) {
								v49 = v105;
								continue 'l10;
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
		return ;
	}
}

/// `ch_stratum`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i8621ecf6304f0667(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<4>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	let mut v29: u64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v36: R<2>;
	let mut v40: R<4>;
	let mut v44: R<4>;
	let mut v37: R<2>;
	let mut v47: R<4>;
	let mut v49: R<2>;
	'b5: {
		v0 = k;
		v7 = add64(a0, splat64(204u64 as u64));
		v8 = lda_u32(v7, v0);
		v10 = ceq_r(v8, splat(4294967295u32 as u32));
		v11 = and_r(v0, v10);
		v12 = bic_r(v0, v11);
		v13 = any(&v12);
		if v13 {
			'b8: {
				v15 = lda_u32(v7, v12);
				v16 = (words2(v15)[first(&v12) & 7] as u32);
				v17 = idf22fa2055956bc4(cx, fp.wrapping_add(8192), v12, a0, v16, 0u32, a1);
				v19 = ceq_r(v17, splat(4294967295u32 as u32));
				v20 = bic_r(v12, v19);
				v21 = any(&v20);
				if v21 {
					'b9: {
						v26 = lda_u32(v7, v20);
						v27 = i3c4ce2bbba60dee5(cx, fp.wrapping_add(17920), v20, a0, v26, v17);
						v28 = fla((fp as u64).wrapping_add(14592), 80);
						v29 = (l64(a0)[first(&v20) & 7] as u64);
						v31 = eq64(a0, splat64(v29 as u64));
						v32 = bic_r(v20, v31);
						v33 = any(&v32);
						if v33 {
							id066f32d934c4585(cx, fp.wrapping_add(17920), v20, a0, v27);
							v40 = fla((fp as u64).wrapping_add(26624), 80);
							cpyb((fp as u64).wrapping_add(14592), (fp as u64).wrapping_add(26624), &v20, 80);
							break 'b9;
						} else {
							i58705c9b4b9f16b9(cx, fp.wrapping_add(17920), v20, v29, v27);
							v44 = fla((fp as u64).wrapping_add(26624), 80);
							cpyb((fp as u64).wrapping_add(14592), (fp as u64).wrapping_add(26624), &v20, 80);
							break 'b9;
						}
					}
					v47 = i0317259ba8ad839f(cx, fp.wrapping_add(17920), v20, v28, v17, splat(1u32 as u32));
					v49 = bsl_r(v20, (lo::<2, 4>(v47)), splat(4294967295u32 as u32));
					v36 = v49;
					break 'b8;
				} else {
					v36 = splat(4294967295u32 as u32);
					break 'b8;
				}
			}
			v37 = bsl_r(v12, v36, splat(4294967295u32 as u32));
			v24 = v37;
			break 'b5;
		} else {
			v24 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v24;
}

/// `merge_encsum_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i862feb4f0d33fd1c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v29: u32;
	let mut v30: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u32;
	let mut v39: u64;
	let mut v41: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u64;
	let mut v50: u32;
	let mut v57: u32;
	let mut v55: u32;
	'b3: {
		v2 = k;
		v12 = (fp as u64).wrapping_add(7424);
		v13 = (fp as u64).wrapping_add(14336);
		idaf36acec298b4e3(cx, fp.wrapping_add(32768), v2, a0, a1, a2, false);
		v15 = (fp as u64).wrapping_add(52736);
		core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		core::ptr::copy((v13 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		v19 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v20 = (fp as u64).wrapping_add(21248);
		v21 = a1.wrapping_add(4u64);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = ic615d51c72033cfa(cx, fp.wrapping_add(32768), v2, a0, v22);
		v24 = (fp as u64).wrapping_add(23296);
		ieb18acef1b9e67bd(cx, fp.wrapping_add(32768), v2, v23, v19);
		v26 = (fp as u64).wrapping_add(35840);
		core::ptr::copy((v26 as u64) as *const u8, (v24 as u64) as *mut u8, 64);
		core::ptr::copy((v24 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		v29 = (((v21 as u64)) as *const u32).read_unaligned();
		v30 = ic615d51c72033cfa(cx, fp.wrapping_add(32768), v2, a0, v29);
		v32 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v33 = ic615d51c72033cfa(cx, fp.wrapping_add(32768), v2, a0, v32);
		v34 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v36 = (((v34 as u64)) as *const u64).read_unaligned();
		v38 = (((v36.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v39 = (fp as u64).wrapping_add(28928);
		i056812388f808bfe(cx, fp.wrapping_add(32768), v2, v33, v12, v38);
		v41 = (fp as u64).wrapping_add(58880);
		core::ptr::copy((v41 as u64) as *const u8, (v39 as u64) as *mut u8, 104);
		v44 = (((v39.wrapping_add(96u64) as u64)) as *const u32).read_unaligned();
		v46 = (((v39.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v20 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v48 = (((v34 as u64)) as *const u64).read_unaligned();
		v50 = (((v48.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v50 != 0u32)) {
			v57 = 0u32;
			break 'b3;
		} else {
			v55 = v46.wrapping_mul(v44).wrapping_mul(6u32);
			v57 = v55;
			break 'b3;
		}
	}
	return v57;
}


//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `merge_ranks_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i92d5bea24cfbc0f2(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v57: R<4>;
	let mut v58: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: bool;
	let mut v86: u32;
	let mut v87: bool;
	let mut v94: R<2>;
	let mut v99: u32;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v106: R<4>;
	let mut v107: u64;
	let mut v108: u64;
	let mut v112: R<2>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: R<4>;
	let mut v117: u64;
	let mut v118: u64;
	let mut v122: R<4>;
	let mut v124: R<2>;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<4>;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v135: R<4>;
	let mut v136: u64;
	let mut v137: u64;
	let mut v141: R<4>;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v156: R<4>;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v165: R<4>;
	let mut v166: R<4>;
	let mut v167: R<2>;
	let mut v168: R<4>;
	let mut v169: R<2>;
	let mut v170: R<4>;
	let mut v177: R<4>;
	let mut v180: R<4>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v191: R<4>;
	let mut v192: u64;
	let mut v193: u64;
	let mut v196: R<2>;
	let mut v197: R<4>;
	let mut v198: u64;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v205: R<4>;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v214: R<4>;
	let mut v215: u64;
	let mut v216: u64;
	let mut v219: R<4>;
	let mut v220: u64;
	let mut v221: u64;
	let mut v224: R<4>;
	let mut v225: u64;
	let mut v228: R<2>;
	let mut v229: R<4>;
	let mut v230: u64;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v237: R<4>;
	let mut v239: R<2>;
	let mut v241: R<2>;
	v6 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(84480);
	ifda0216f638d56dc(cx, fp.wrapping_add(67584), v6, v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(7936), 176);
	v58 = (l64(v57)[first(&v6) & 7] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = ic2c17aa8155b9af3(cx, fp.wrapping_add(67584), v6, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v64 = ib9bd12cf59c960a7(cx, fp.wrapping_add(67584), v6, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v51) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v81 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v82 = (v81 != 0u32);
			if v82 {
				v89 = v82;
				break 'b5;
			} else {
				v86 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v87 = (v86 != 0u32);
				v89 = v87;
				break 'b5;
			}
		}
		if v89 {
			return ;
		} else {
			v94 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(8u32) as u32), a28);
			v99 = (((v78.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v94, splat(v99 as u32));
			v102 = and_r(v6, v101);
			v103 = bic_r(v6, v102);
			v104 = any(&v103);
			if v104 {
				'b12: {
					v106 = fla((fp as u64).wrapping_add(19968), 216);
					v107 = (fp as u64).wrapping_add(19968);
					v108 = (fp as u64).wrapping_add(87552);
					i0e2e9fe770bd96dc(cx, fp.wrapping_add(67584), v103, v53, v68, v71, false, v107.wrapping_sub(v108));
					v112 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v113 = v68.wrapping_add(4u64);
					v114 = (((v113 as u64)) as *const u32).read_unaligned();
					v115 = if4efe24dd03617c6(cx, fp.wrapping_add(67584), v103, v53, v114);
					v116 = fla((fp as u64).wrapping_add(33792), 64);
					v117 = (fp as u64).wrapping_add(33792);
					v118 = (fp as u64).wrapping_add(70656);
					i7c01ab7a53887ba9(cx, fp.wrapping_add(67584), v103, v115, v112, v117.wrapping_sub(v118));
					v122 = ld_u64(((fp as u64).wrapping_add(33792).wrapping_add(0u64)) as *const u8, iota(0), 64);
					v124 = ld_u32(((fp as u64).wrapping_add(33792).wrapping_add(16u64)) as *const u8, iota(0), 64);
					v125 = (((v113 as u64)) as *const u32).read_unaligned();
					v126 = if4efe24dd03617c6(cx, fp.wrapping_add(67584), v103, v53, v125);
					v128 = (((v68.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v129 = if4efe24dd03617c6(cx, fp.wrapping_add(67584), v103, v53, v128);
					v130 = fla((fp as u64).wrapping_add(67584), 64);
					cpyb((fp as u64).wrapping_add(67584), (fp as u64).wrapping_add(33792), &v103, 64);
					v132 = ld_u64(((fp as u64).wrapping_add(67584)) as *const u8, iota(0), 64);
					v134 = lda_u32_o(add64(v132, splat64(4u64 as u64)), v103);
					v135 = fla((fp as u64).wrapping_add(38144), 104);
					v136 = (fp as u64).wrapping_add(38144);
					v137 = (fp as u64).wrapping_add(81408);
					id078272466add6b3(cx, fp.wrapping_add(67584), v103, splat64(v129 as u64), v106, v134, v136.wrapping_sub(v137));
					v141 = ld_u64(((fp as u64).wrapping_add(38144).wrapping_add(0u64)) as *const u8, iota(0), 104);
					v143 = ld_u32(((fp as u64).wrapping_add(38144).wrapping_add(24u64)) as *const u8, iota(0), 104);
					v145 = lda_u32_o(add64(v122, splat64(20u64 as u64)), v103);
					v147 = clt_r(v94, v145);
					v148 = and_r(v103, v147);
					v149 = any(&v148);
					if v149 {
						ifff0cf9eced846c2(cx, fp.wrapping_add(67584), v148, v106, v116, v135, splat64(v126 as u64), v94);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				'b15: {
					cpyb((fp as u64).wrapping_add(67584), (fp as u64).wrapping_add(33792), &v103, 64);
					v156 = ld_u64(((fp as u64).wrapping_add(67584)) as *const u8, iota(0), 64);
					v158 = lda_u32_o(add64(v156, splat64(0u64 as u64)), v103);
					v160 = clt_r(v94, v158);
					v161 = and_r(v103, v160);
					v162 = any(&v161);
					if v162 {
						cpyb((fp as u64).wrapping_add(67584), (fp as u64).wrapping_add(33792), &v161, 64);
						v165 = ld_u64(((fp as u64).wrapping_add(67584)) as *const u8, iota(0), 64);
						v166 = fla((fp as u64).wrapping_add(67608), 64);
						v167 = ld_u32(((fp as u64).wrapping_add(67608)) as *const u8, iota(0), 64);
						v168 = fla((fp as u64).wrapping_add(67628), 64);
						v169 = ld_u32(((fp as u64).wrapping_add(67628)) as *const u8, iota(0), 64);
						v170 = fla((fp as u64).wrapping_add(70144), 16);
						stj_u64(v161, v165, |j| (((fp as u64).wrapping_add(70144).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
						stj_u32(v161, v167, |j| (((fp as u64).wrapping_add(70144).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
						stj_u32(v161, v169, |j| (((fp as u64).wrapping_add(70144).wrapping_add(12u64)).wrapping_add(j as u64 * 16)) as *mut u8);
						v177 = fla((fp as u64).wrapping_add(44800), 16);
						cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(70144), &v161, 16);
						cpyb((fp as u64).wrapping_add(67584), (fp as u64).wrapping_add(33792), &v161, 64);
						v180 = ld_u64(((fp as u64).wrapping_add(67584)) as *const u8, iota(0), 64);
						v182 = lda_u32_o(add64(v180, splat64(0u64 as u64)), v161);
						v183 = i89c77afc38ed748d(cx, fp.wrapping_add(67584), v161, v177, v182, v94);
						sta_u32_o(add64(v122, cat_w(add_r(v124, mul_r(splat(4u32 as u32), v183)), R([vdupq_n_u32(0); 2]))), v161, v94);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				v191 = fla((fp as u64).wrapping_add(45312), 20);
				v192 = (fp as u64).wrapping_add(45312);
				v193 = (fp as u64).wrapping_add(77312);
				i37c2d5f43ea20e27(cx, fp.wrapping_add(67584), v103, v106, v192.wrapping_sub(v193));
				v196 = ld_u32(((fp as u64).wrapping_add(45312)) as *const u8, iota(0), 20);
				v197 = fla((fp as u64).wrapping_add(46080), 20);
				v198 = (fp as u64).wrapping_add(46080);
				i37c2d5f43ea20e27(cx, fp.wrapping_add(67584), v103, v106, v198.wrapping_sub(v193));
				v202 = ld_u32(((fp as u64).wrapping_add(46080).wrapping_add(8u64)) as *const u8, iota(0), 20);
				v203 = add_r(v196, v202);
				cpyb((fp as u64).wrapping_add(67584), (fp as u64).wrapping_add(33792), &v103, 64);
				v205 = ld_u64(((fp as u64).wrapping_add(67584)) as *const u8, iota(0), 64);
				v207 = lda_u32_o(add64(v205, splat64(4u64 as u64)), v103);
				v210 = clt_r(v94, mul_r(v203, v207));
				v211 = and_r(v103, v210);
				v212 = any(&v211);
				if v212 {
					v214 = fla((fp as u64).wrapping_add(56064), 288);
					v215 = (fp as u64).wrapping_add(56064);
					v216 = (fp as u64).wrapping_add(92672);
					ie3a98a2bd22c32d0(cx, fp.wrapping_add(67584), v211, v106, splat64(v126 as u64), v215.wrapping_sub(v216));
					v219 = fla((fp as u64).wrapping_add(46848), 288);
					v220 = (fp as u64).wrapping_add(46848);
					v221 = (fp as u64).wrapping_add(89600);
					i0e273c376c559a29(cx, fp.wrapping_add(67584), v211, v135, v214, splat64(v126 as u64), v220.wrapping_sub(v221));
					v224 = fla((fp as u64).wrapping_add(65280), 20);
					v225 = (fp as u64).wrapping_add(65280);
					i37c2d5f43ea20e27(cx, fp.wrapping_add(67584), v211, v106, v225.wrapping_sub(v193));
					v228 = ld_u32(((fp as u64).wrapping_add(65280)) as *const u8, iota(0), 20);
					v229 = fla((fp as u64).wrapping_add(66048), 20);
					v230 = (fp as u64).wrapping_add(66048);
					i37c2d5f43ea20e27(cx, fp.wrapping_add(67584), v211, v106, v230.wrapping_sub(v193));
					v234 = ld_u32(((fp as u64).wrapping_add(66048).wrapping_add(8u64)) as *const u8, iota(0), 20);
					v235 = add_r(v228, v234);
					cpyb((fp as u64).wrapping_add(67584), (fp as u64).wrapping_add(33792), &v211, 64);
					v237 = ld_u64(((fp as u64).wrapping_add(67584)) as *const u8, iota(0), 64);
					v239 = lda_u32_o(add64(v237, splat64(4u64 as u64)), v211);
					v241 = id4e59b03791f8e3b(cx, fp.wrapping_add(67584), v211, v219, mul_r(v235, v239), v94);
					sta_u32_o(add64(v141, cat_w(add_r(v143, mul_r(splat(4u32 as u32), v241)), R([vdupq_n_u32(0); 2]))), v211, v94);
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

/// `po_walk`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i92dd5293d5e8b524(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: u64, a5: u64, a6: R<4>, a7: bool, a8: u64) -> R<2> {
	let mut v7: R<2>;
	let mut v742: R<4>;
	let mut v743: u64;
	let mut v744: u64;
	let mut v745: R<4>;
	let mut v746: R<4>;
	let mut v747: u64;
	let mut v748: u64;
	let mut v749: R<4>;
	let mut v750: R<4>;
	let mut v751: u64;
	let mut v752: u64;
	let mut v753: R<4>;
	let mut v21: R<2>;
	let mut v23: u64;
	let mut v35: u32;
	let mut v42: bool;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v55: R<4>;
	let mut v59: u32;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v83: R<2>;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<4>;
	let mut v90: R<4>;
	let mut v91: R<4>;
	let mut v92: R<4>;
	let mut v93: R<2>;
	let mut v94: R<4>;
	let mut v95: R<4>;
	let mut v96: R<4>;
	let mut v97: R<4>;
	let mut v98: R<4>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<4>;
	let mut v65: R<2>;
	let mut v71: bool;
	let mut v104: bool;
	let mut v73: u32;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v117: R<2>;
	let mut v118: u32;
	let mut v119: R<4>;
	let mut v120: R<2>;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<4>;
	let mut v127: R<4>;
	let mut v128: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v129: bool;
	let mut v695: R<2>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<4>;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v136: R<2>;
	let mut v137: R<4>;
	let mut v138: R<4>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v151: u64;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: bool;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v704: u32;
	let mut v705: R<2>;
	let mut v702: R<2>;
	let mut v162: R<4>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v171: R<2>;
	let mut v172: R<4>;
	let mut v173: R<4>;
	let mut v174: R<4>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<4>;
	let mut v179: R<4>;
	let mut v180: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v282: R<2>;
	let mut v283: R<4>;
	let mut v284: R<4>;
	let mut v285: R<4>;
	let mut v286: R<2>;
	let mut v287: R<4>;
	let mut v288: R<4>;
	let mut v289: R<4>;
	let mut v290: R<4>;
	let mut v291: R<2>;
	let mut v292: R<4>;
	let mut v293: R<4>;
	let mut v294: R<4>;
	let mut v295: R<4>;
	let mut v296: R<4>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<4>;
	let mut v706: u64;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v712: bool;
	let mut v716: R<4>;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v189: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v304: R<4>;
	let mut v306: R<4>;
	let mut v308: R<4>;
	let mut v309: R<4>;
	let mut v311: R<4>;
	let mut v312: R<4>;
	let mut v314: R<4>;
	let mut v315: R<4>;
	let mut v317: R<4>;
	let mut v318: R<4>;
	let mut v320: R<2>;
	let mut v321: R<4>;
	let mut v325: R<2>;
	let mut v326: u32;
	let mut v327: R<2>;
	let mut v302: R<2>;
	let mut v725: R<4>;
	let mut v729: R<2>;
	let mut v732: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v272: u32;
	let mut v328: bool;
	let mut v197: R<4>;
	let mut v200: R<4>;
	let mut v202: R<4>;
	let mut v204: R<2>;
	let mut v206: R<2>;
	let mut v207: R<4>;
	let mut v208: R<4>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: bool;
	let mut v330: R<2>;
	let mut v734: u32;
	let mut v221: R<4>;
	let mut v222: R<4>;
	let mut v223: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v229: R<4>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v341: u64;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: bool;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<4>;
	let mut v239: R<4>;
	let mut v241: R<4>;
	let mut v242: R<4>;
	let mut v245: R<4>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v354: R<2>;
	let mut v373: R<2>;
	let mut v374: u32;
	let mut v375: R<2>;
	let mut v376: R<4>;
	let mut v377: R<4>;
	let mut v378: R<4>;
	let mut v379: R<4>;
	let mut v380: R<4>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: R<4>;
	let mut v387: R<4>;
	let mut v388: R<4>;
	let mut v389: R<4>;
	let mut v390: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v401: R<4>;
	let mut v402: R<2>;
	let mut v403: R<4>;
	let mut v404: R<4>;
	let mut v405: R<4>;
	let mut v406: R<4>;
	let mut v407: R<4>;
	let mut v408: R<4>;
	let mut v409: R<4>;
	let mut v410: R<4>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v246: R<4>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: bool;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: bool;
	let mut v413: R<2>;
	let mut v414: bool;
	let mut v251: R<4>;
	let mut v254: R<2>;
	let mut v258: R<4>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v363: R<2>;
	let mut v419: R<4>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v428: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v624: bool;
	let mut v269: R<4>;
	let mut v270: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: bool;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: bool;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v631: R<2>;
	let mut v632: R<4>;
	let mut v633: R<4>;
	let mut v634: R<2>;
	let mut v637: R<2>;
	let mut v638: R<2>;
	let mut v640: R<4>;
	let mut v641: R<2>;
	let mut v642: R<2>;
	let mut v643: bool;
	let mut v370: u32;
	let mut v441: R<2>;
	let mut v443: R<2>;
	let mut v446: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: R<4>;
	let mut v650: R<4>;
	let mut v652: R<4>;
	let mut v653: R<4>;
	let mut v656: R<4>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: bool;
	let mut v657: R<4>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: bool;
	let mut v458: R<2>;
	let mut v459: R<4>;
	let mut v460: R<4>;
	let mut v461: R<4>;
	let mut v462: R<4>;
	let mut v463: R<4>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<4>;
	let mut v470: R<4>;
	let mut v471: R<4>;
	let mut v472: R<4>;
	let mut v473: R<2>;
	let mut v662: R<4>;
	let mut v665: R<2>;
	let mut v669: R<4>;
	let mut v671: R<2>;
	let mut v672: R<2>;
	let mut v679: R<4>;
	let mut v477: R<2>;
	let mut v479: R<2>;
	let mut v482: R<2>;
	let mut v474: R<2>;
	let mut v475: bool;
	let mut v685: R<4>;
	let mut v687: R<4>;
	let mut v689: R<4>;
	let mut v691: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: bool;
	let mut v609: u32;
	let mut v490: R<4>;
	let mut v493: R<4>;
	let mut v495: R<4>;
	let mut v497: R<4>;
	let mut v499: R<4>;
	let mut v501: R<4>;
	let mut v503: R<2>;
	let mut v505: R<2>;
	let mut v506: R<4>;
	let mut v507: R<4>;
	let mut v508: R<4>;
	let mut v509: R<4>;
	let mut v510: R<4>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v520: bool;
	let mut v523: R<4>;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: bool;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v536: bool;
	let mut v539: R<2>;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v549: bool;
	let mut v552: R<2>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v543: bool;
	let mut v556: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: bool;
	let mut v562: R<2>;
	let mut v553: R<2>;
	let mut v593: R<2>;
	let mut v596: R<4>;
	let mut v598: R<4>;
	let mut v600: R<4>;
	let mut v602: R<4>;
	let mut v604: R<2>;
	let mut v606: R<2>;
	let mut v566: R<4>;
	let mut v568: R<4>;
	let mut v569: R<4>;
	let mut v570: R<4>;
	let mut v571: R<4>;
	let mut v572: R<4>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v576: R<4>;
	let mut v578: R<4>;
	let mut v579: R<4>;
	let mut v580: R<4>;
	let mut v581: R<4>;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v587: R<2>;
	let mut v590: R<2>;
	let mut v564: R<2>;
	let mut v591: R<2>;
	'b4: {
		v7 = k;
		v742 = fla((fp as u64).wrapping_add(0), 4);
		v743 = (fp as u64).wrapping_add(0);
		v744 = a4.wrapping_sub(v743);
		v745 = add64(v742, splat64(v744 as u64));
		v746 = fla((fp as u64).wrapping_add(0), 4);
		v747 = (fp as u64).wrapping_add(0);
		v748 = a5.wrapping_sub(v747);
		v749 = add64(v746, splat64(v748 as u64));
		v750 = fla((fp as u64).wrapping_add(0), 4);
		v751 = (fp as u64).wrapping_add(0);
		v752 = a8.wrapping_sub(v751);
		v753 = add64(v750, splat64(v752 as u64));
		v21 = R([vdupq_n_u32(0); 2]);
		v23 = 0u64;
		v35 = 0u32;
		v42 = false;
		v45 = lda_u32(add64(a1, splat64(56u64 as u64)), v7);
		v46 = add64(a1, splat64(52u64 as u64));
		v47 = lda_u32(v46, v7);
		v49 = ceq_r(v47, splat(64u32 as u32));
		v50 = bic_r(v7, v49);
		v51 = lda_u32(v46, v50);
		v55 = bsl_w(v50, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v51, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(18446744073709551615u64 as u64));
		if a7 {
			v59 = 0u32;
			'l3: loop {
				sta_u8(add64(a6, cat_w(add_r(add_r(v45, splat(88u32 as u32)), splat(v59 as u32)), R([vdupq_n_u32(0); 2]))), v7, splat(0u8 as u32));
				v65 = add_r(v45, splat(152u32 as u32));
				sta_u32(add64(a6, cat_w(add_r(v65, splat(4u32.wrapping_mul(v59) as u32)), R([vdupq_n_u32(0); 2]))), v7, splat(0u32 as u32));
				v71 = any(&v7);
				if v71 {
					v73 = v59.wrapping_add(1u32);
					if v71 {
						if ((v73 < 64u32)) {
							v59 = v73;
							continue 'l3;
						} else {
							(v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103) = (v7, a2, v21, splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(if v42 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
							break 'b4;
						}
					} else {
						(v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103) = (v7, a2, v21, splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(if v42 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
						break 'b4;
					}
				} else {
					(v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103) = (v7, a2, v21, splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(if v42 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
					break 'b4;
				}
			}
		} else {
			(v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103) = (v7, a2, v21, splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(if v42 { u32::MAX } else { 0 }), splat64(0u64 as u64), splat64(65536u64 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat64(v23 as u64), splat(v35 as u32), splat(v35 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64(0u64 as u64));
			break 'b4;
		}
	}
	'l4: loop {
		'b13: {
			v104 = any(&v81);
			if v104 {
				v110 = ne64(v82, v55);
				v111 = and_r(v81, v110);
				v112 = any(&v111);
				if v112 {
					(v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127, v128) = (v111, 0u32, v82, v83, v84, v85, v86, v87, v88, v89, v90, splat(if false { u32::MAX } else { 0 }));
					'l16: loop {
						'b26: {
							v129 = any(&v117);
							if v129 {
								v144 = lda_u32(v46, v117);
								v146 = clt_r(splat(v118 as u32), v144);
								v147 = and_r(v117, v146);
								v148 = any(&v147);
								if v148 {
									'b38: {
										v151 = (v118 as u64);
										v155 = ne64(and_r(shr64(v119, (v151 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
										v156 = and_r(v147, v155);
										v157 = bic_r(v147, v156);
										v158 = bic_r(v157, v120);
										v159 = any(&v158);
										if v159 {
											'b44: {
												v162 = fla((fp as u64).wrapping_add(15104), 4);
												v163 = ic5464bd4619416a3(cx, fp.wrapping_add(22016), v158, a0, a1, splat(v118 as u32), v119, v162);
												v164 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15104)) as *const u32).add(4 * r)); r += 1; } R(_o) };
												v165 = ceq_r(v164, splat(0u32 as u32));
												v166 = v165;
												v167 = bic_r(v158, v166);
												v168 = any(&v167);
												if v168 {
													v184 = i7ed8ac80279927b2(cx, fp.wrapping_add(22016), v167, a0, a1, splat(v118 as u32), v119);
													v186 = bsl_r(v167, ceq_r(v184, R([vdupq_n_u32(0); 2])), v165);
													v189 = v186;
													break 'b44;
												} else {
													v189 = v165;
													break 'b44;
												}
											}
											v190 = v189;
											v191 = and_r(v158, v190);
											v192 = orr_r(v156, v191);
											v193 = bic_r(v158, v192);
											v194 = bic_r(v193, v120);
											v195 = any(&v194);
											if v195 {
												v197 = fla((fp as u64).wrapping_add(15360), 48);
												i2a84ce1f18df4e12(cx, fp.wrapping_add(36864), v194, a0, a1, splat(v118 as u32), v119, v197);
												v200 = ld_u64(((fp as u64).wrapping_add(15360).wrapping_add(8u64)) as *const u8, iota(0), 48);
												v202 = ld_u64(((fp as u64).wrapping_add(15360).wrapping_add(24u64)) as *const u8, iota(0), 48);
												v204 = ld_u32(((fp as u64).wrapping_add(15360).wrapping_add(40u64)) as *const u8, iota(0), 48);
												v206 = ld_u32(((fp as u64).wrapping_add(15360).wrapping_add(44u64)) as *const u8, iota(0), 48);
												v207 = bsl_w(v194, v200, v121);
												v208 = bsl_w(v194, v202, v122);
												v209 = bsl_r(v194, v204, v123);
												v210 = bsl_r(v194, v206, v124);
												v212 = ceq_r(v210, splat(0u32 as u32));
												v213 = and_r(v194, v212);
												v214 = bsl_r(v213, splat(if false { u32::MAX } else { 0 }), v125);
												v215 = orr_r(v120, v213);
												v216 = bic_r(v194, v192);
												v217 = bic_r(v216, v215);
												v218 = any(&v217);
												if v218 {
													'b70: {
														v221 = i3e12d41fd0e284d5(cx, fp.wrapping_add(22016), v217, v197, v126, v127);
														v222 = bsl_w(v217, v221, v126);
														v223 = ge64(splat64(4294967295u64 as u64), v127);
														v226 = and_r(v223, ge64(splat64(4294967295u64 as u64), v207));
														v227 = and_r(v217, v226);
														v229 = shr64(mul64(v127, v207), (16u64 as u32) % 64);
														v230 = bic_r(v217, v192);
														v231 = bic_r(v230, v227);
														v232 = any(&v231);
														if v232 {
															v236 = ge64(v127, v207);
															v237 = bic_r(v231, v236);
															v238 = bsl_w(v237, v207, v127);
															v239 = bsl_w(v237, v127, v207);
															v241 = icbb9f74aa9893f90(cx, fp.wrapping_add(23552), v231, shr64(v238, (16u64 as u32) % 64), v239);
															v242 = bsl_w(v231, v241, v229);
															v245 = v242;
															break 'b70;
														} else {
															v245 = v229;
															break 'b70;
														}
													}
													'b82: {
														v246 = bsl_w(v217, v245, v127);
														if a7 {
															v251 = add64(a6, cat_w(add_r(add_r(v45, splat(88u32 as u32)), splat(v118 as u32)), R([vdupq_n_u32(0); 2])));
															sta_u8(v251, v217, and_r(v209, splat(0xff)));
															v254 = add_r(v45, splat(152u32 as u32));
															v258 = add64(a6, cat_w(add_r(v254, splat(4u32.wrapping_mul(v118) as u32)), R([vdupq_n_u32(0); 2])));
															v260 = lt64(splat64(4294967295u64 as u64), v208);
															v261 = bic_r(v217, v260);
															sta_u32(v258, v217, bsl_r(v261, (lo::<2, 4>(v208)), splat(4294967295u32 as u32)));
															break 'b82;
														} else {
															break 'b82;
														}
													}
													v269 = bsl_w(v217, orr_r(v119, splat64(1u64.wrapping_shl(v151 as u32) as u64)), v119);
													v270 = bsl_r(v217, splat(if true { u32::MAX } else { 0 }), v128);
													(v171, v172, v173, v174, v175, v176, v177, v178, v179, v180) = (v215, v269, v207, v208, v209, v210, v214, v222, v246, v270);
													break 'b38;
												} else {
													(v171, v172, v173, v174, v175, v176, v177, v178, v179, v180) = (v215, v119, v207, v208, v209, v210, v214, v126, v127, v128);
													break 'b38;
												}
											} else {
												(v171, v172, v173, v174, v175, v176, v177, v178, v179, v180) = (v120, v119, v121, v122, v123, v124, v125, v126, v127, v128);
												break 'b38;
											}
										} else {
											(v171, v172, v173, v174, v175, v176, v177, v178, v179, v180) = (v120, v119, v121, v122, v123, v124, v125, v126, v127, v128);
											break 'b38;
										}
									}
									v181 = bic_r(v147, v171);
									v182 = any(&v181);
									if v182 {
										v272 = v118.wrapping_add(1u32);
										(v117, v118, v119, v120, v121, v122, v123, v124, v125, v126, v127, v128) = (v181, v272, v172, v171, v173, v174, v175, v176, v177, v178, v179, v180);
										continue 'l16;
									} else {
										(v131, v132, v133, v134, v135, v136, v137, v138, v139, v140) = (v171, v180, v173, v174, v172, v177, v178, v179, v175, v176);
										break 'b26;
									}
								} else {
									(v131, v132, v133, v134, v135, v136, v137, v138, v139, v140) = (v120, v128, v121, v122, v119, v125, v126, v127, v123, v124);
									break 'b26;
								}
							} else {
								(v131, v132, v133, v134, v135, v136, v137, v138, v139, v140) = (v120, v128, v121, v122, v119, v125, v126, v127, v123, v124);
								break 'b26;
							}
						}
						'b41: {
							v141 = bic_r(v111, v131);
							v142 = any(&v141);
							if v142 {
								v275 = v132;
								v276 = and_r(v141, v275);
								v277 = bic_r(v141, v276);
								v278 = bic_r(v277, v131);
								v279 = any(&v278);
								if v279 {
									v304 = fla((fp as u64).wrapping_add(15104), 48);
									stj_u64(v278, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(15104)).wrapping_add(j as u64 * 48)) as *mut u8);
									v306 = fla((fp as u64).wrapping_add(15112), 48);
									stj_u64(v278, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(15112)).wrapping_add(j as u64 * 48)) as *mut u8);
									v308 = bsl_w(v278, splat64(0u64 as u64), v91);
									v309 = fla((fp as u64).wrapping_add(15120), 48);
									stj_u64(v278, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(15120)).wrapping_add(j as u64 * 48)) as *mut u8);
									v311 = bsl_w(v278, splat64(0u64 as u64), v133);
									v312 = fla((fp as u64).wrapping_add(15128), 48);
									stj_u64(v278, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(15128)).wrapping_add(j as u64 * 48)) as *mut u8);
									v314 = bsl_w(v278, splat64(0u64 as u64), v92);
									v315 = fla((fp as u64).wrapping_add(15136), 48);
									stj_u64(v278, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(15136)).wrapping_add(j as u64 * 48)) as *mut u8);
									v317 = bsl_w(v278, splat64(0u64 as u64), v134);
									v318 = fla((fp as u64).wrapping_add(15144), 48);
									stj_u32(v278, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(15144)).wrapping_add(j as u64 * 48)) as *mut u8);
									v320 = bsl_r(v278, splat(0u32 as u32), v93);
									v321 = fla((fp as u64).wrapping_add(15148), 48);
									stj_u32(v278, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(15148)).wrapping_add(j as u64 * 48)) as *mut u8);
									(v325, v326, v327) = (v278, 0u32, splat(if false { u32::MAX } else { 0 }));
									'l47: loop {
										'b59: {
											v328 = any(&v325);
											if v328 {
												v332 = lda_u32(v46, v325);
												v333 = clt_r(splat(v326 as u32), v332);
												v336 = and_r(v333, ceq_r(v327, R([vdupq_n_u32(0); 2])));
												v337 = and_r(v325, v336);
												v338 = any(&v337);
												if v338 {
													'b71: {
														v341 = (v326 as u64);
														v344 = eq64(and_r(shr64(v135, (v341 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
														v345 = v344;
														v346 = and_r(v337, v345);
														v347 = any(&v346);
														if v347 {
															v350 = ifb1bb7b2351f4d7a(cx, fp.wrapping_add(22016), v346, a0, a1, splat(v326 as u32));
															v351 = bsl_r(v346, v350, v344);
															v354 = v351;
															break 'b71;
														} else {
															v354 = v344;
															break 'b71;
														}
													}
													'b83: {
														v355 = v354;
														v356 = and_r(v337, v355);
														v357 = any(&v356);
														if v357 {
															v359 = i7ed8ac80279927b2(cx, fp.wrapping_add(22016), v356, a0, a1, splat(v326 as u32), v135);
															v360 = bsl_r(v356, v359, v354);
															v363 = v360;
															break 'b83;
														} else {
															v363 = v354;
															break 'b83;
														}
													}
													v364 = v363;
													v365 = and_r(v337, v364);
													v366 = bsl_r(v365, splat(if true { u32::MAX } else { 0 }), v327);
													v367 = bic_r(v337, v131);
													v368 = any(&v367);
													if v368 {
														v370 = v326.wrapping_add(1u32);
														(v325, v326, v327) = (v367, v370, v366);
														continue 'l47;
													} else {
														v330 = v366;
														break 'b59;
													}
												} else {
													v330 = v327;
													break 'b59;
												}
											} else {
												v330 = v327;
												break 'b59;
											}
										}
										'b73: {
											if v279 {
												(v373, v374, v375, v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390) = (v278, 0u32, v131, v94, v95, v96, v97, v98, v99, v100, v136, splat(4294967295u32 as u32), splat(if false { u32::MAX } else { 0 }), v308, v311, v314, v317, v320);
												'l72: loop {
													'b84: {
														v392 = ceq_r(a3, splat(2u32 as u32));
														v393 = and_r(v373, v392);
														v394 = bic_r(v373, v392);
														v395 = any(&v393);
														if v395 {
															v419 = lda_u64(add64(a1, splat64(16u64 as u64)), v393);
															v424 = lda_u8(add64(v419, cat_w(add_r(add_r(v45, splat(24u32 as u32)), splat(v374 as u32)), R([vdupq_n_u32(0); 2]))), v393);
															v425 = v424;
															v428 = v425;
															break 'b84;
														} else {
															v428 = splat(v35 as u32);
															break 'b84;
														}
													}
													'b93: {
														v429 = bsl_r(v394, splat(v374 as u32), v428);
														v430 = lda_u32(v46, v373);
														v431 = cge_r(v429, v430);
														v436 = orr_r(v431, ne64(and_r(shrv64(v135, and_r(lo::<2, 4>(cat_w(v429, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
														v437 = v436;
														v438 = bic_r(v373, v437);
														v439 = any(&v438);
														if v439 {
															v441 = ifb1bb7b2351f4d7a(cx, fp.wrapping_add(22016), v438, a0, a1, v429);
															v443 = bsl_r(v438, ceq_r(v441, R([vdupq_n_u32(0); 2])), v436);
															v446 = v443;
															break 'b93;
														} else {
															v446 = v436;
															break 'b93;
														}
													}
													'b101: {
														v447 = v446;
														v448 = and_r(v373, v447);
														v449 = bic_r(v373, v448);
														v450 = bic_r(v449, v375);
														v451 = any(&v450);
														if v451 {
															'b103: {
																v453 = v330;
																v454 = and_r(v450, v453);
																v455 = any(&v454);
																if v455 {
																	v477 = i7ed8ac80279927b2(cx, fp.wrapping_add(22016), v454, a0, a1, v429, v135);
																	v479 = bsl_r(v454, ceq_r(v477, R([vdupq_n_u32(0); 2])), v330);
																	v482 = v479;
																	break 'b103;
																} else {
																	v482 = v330;
																	break 'b103;
																}
															}
															v483 = v482;
															v484 = and_r(v450, v483);
															v485 = orr_r(v448, v484);
															v486 = bic_r(v450, v485);
															v487 = bic_r(v486, v375);
															v488 = any(&v487);
															if v488 {
																v490 = fla((fp as u64).wrapping_add(17664), 48);
																i2a84ce1f18df4e12(cx, fp.wrapping_add(36864), v487, a0, a1, v429, v135, v490);
																v493 = ld_u64(((fp as u64).wrapping_add(17664).wrapping_add(0u64)) as *const u8, iota(0), 48);
																v495 = ld_u64(((fp as u64).wrapping_add(17664).wrapping_add(8u64)) as *const u8, iota(0), 48);
																v497 = ld_u64(((fp as u64).wrapping_add(17664).wrapping_add(16u64)) as *const u8, iota(0), 48);
																v499 = ld_u64(((fp as u64).wrapping_add(17664).wrapping_add(24u64)) as *const u8, iota(0), 48);
																v501 = ld_u64(((fp as u64).wrapping_add(17664).wrapping_add(32u64)) as *const u8, iota(0), 48);
																v503 = ld_u32(((fp as u64).wrapping_add(17664).wrapping_add(40u64)) as *const u8, iota(0), 48);
																v505 = ld_u32(((fp as u64).wrapping_add(17664).wrapping_add(44u64)) as *const u8, iota(0), 48);
																v506 = bsl_w(v487, v493, v376);
																v507 = bsl_w(v487, v495, v377);
																v508 = bsl_w(v487, v497, v378);
																v509 = bsl_w(v487, v499, v379);
																v510 = bsl_w(v487, v501, v380);
																v511 = bsl_r(v487, v503, v381);
																v512 = bsl_r(v487, v505, v382);
																v514 = ceq_r(v512, splat(0u32 as u32));
																v515 = and_r(v487, v514);
																v516 = bsl_r(v515, splat(if false { u32::MAX } else { 0 }), v383);
																v517 = orr_r(v375, v515);
																v518 = bic_r(v487, v485);
																v519 = bic_r(v518, v517);
																v520 = any(&v519);
																if v520 {
																	'b118: {
																		v523 = fla((fp as u64).wrapping_add(20736), 4);
																		v524 = ic5464bd4619416a3(cx, fp.wrapping_add(22016), v519, a0, a1, v429, v135, v523);
																		v525 = cne_r(v524, splat(0u32 as u32));
																		v526 = and_r(v525, splat(1));
																		v528 = ceq_r(v384, splat(4294967295u32 as u32));
																		v529 = bic_r(v519, v528);
																		v530 = any(&v529);
																		if v530 {
																			'b121: {
																				v534 = cne_r(a3, splat(1u32 as u32));
																				v535 = bic_r(v529, v534);
																				v536 = any(&v535);
																				if v536 {
																					'b126: {
																						v546 = and_r(v525, ceq_r(v385, R([vdupq_n_u32(0); 2])));
																						v547 = v546;
																						v548 = bic_r(v535, v547);
																						v549 = any(&v548);
																						if v549 {
																							'b127: {
																								v556 = ceq_r(v526, and_r(v385, splat(1)));
																								v557 = v556;
																								v558 = and_r(v548, v557);
																								v559 = any(&v558);
																								if v559 {
																									v566 = fla((fp as u64).wrapping_add(22016), 48);
																									cpyb((fp as u64).wrapping_add(22016), (fp as u64).wrapping_add(17664), &v558, 48);
																									v568 = ld_u64(((fp as u64).wrapping_add(22016)) as *const u8, iota(0), 48);
																									v569 = icbb9f74aa9893f90(cx, fp.wrapping_add(24064), v558, v568, splat64(65536u64 as u64));
																									v570 = fla((fp as u64).wrapping_add(22024), 48);
																									v571 = ld_u64(((fp as u64).wrapping_add(22024)) as *const u8, iota(0), 48);
																									v572 = add64(v569, v571);
																									v574 = lt64(v572, v569);
																									v575 = bic_r(v558, v574);
																									v576 = bsl_w(v575, v572, splat64(18446744073709551615u64 as u64));
																									cpyb((fp as u64).wrapping_add(22016), (fp as u64).wrapping_add(15104), &v558, 48);
																									v578 = ld_u64(((fp as u64).wrapping_add(22016)) as *const u8, iota(0), 48);
																									v579 = icbb9f74aa9893f90(cx, fp.wrapping_add(24064), v558, v578, splat64(65536u64 as u64));
																									v580 = ld_u64(((fp as u64).wrapping_add(22024)) as *const u8, iota(0), 48);
																									v581 = add64(v579, v580);
																									v583 = lt64(v581, v579);
																									v584 = bic_r(v558, v583);
																									v587 = bsl_r(v558, lt64(v576, bsl_w(v584, v581, splat64(18446744073709551615u64 as u64))), v556);
																									v590 = v587;
																									break 'b127;
																								} else {
																									v590 = v556;
																									break 'b127;
																								}
																							}
																							v591 = bsl_r(v548, v590, v546);
																							v562 = v591;
																							break 'b126;
																						} else {
																							v562 = v546;
																							break 'b126;
																						}
																					}
																					v564 = bsl_r(v535, and_r(v562, splat(1)), splat((0i64 as i32) as u32));
																					v552 = v564;
																					break 'b121;
																				} else {
																					v552 = splat((0i64 as i32) as u32);
																					break 'b121;
																				}
																			}
																			v553 = bsl_r(v529, v552, splat((1i64 as i32) as u32));
																			v539 = v553;
																			break 'b118;
																		} else {
																			v539 = splat((1i64 as i32) as u32);
																			break 'b118;
																		}
																	}
																	v541 = cne_r(v539, R([vdupq_n_u32(0); 2]));
																	v542 = and_r(v519, v541);
																	v543 = any(&v542);
																	if v543 {
																		v593 = bsl_r(v542, v429, v384);
																		stj_u64(v542, v506, |j| (((fp as u64).wrapping_add(15104)).wrapping_add(j as u64 * 48)) as *mut u8);
																		stj_u64(v542, v507, |j| (((fp as u64).wrapping_add(15112)).wrapping_add(j as u64 * 48)) as *mut u8);
																		v596 = bsl_w(v542, v507, v386);
																		stj_u64(v542, v508, |j| (((fp as u64).wrapping_add(15120)).wrapping_add(j as u64 * 48)) as *mut u8);
																		v598 = bsl_w(v542, v508, v387);
																		stj_u64(v542, v509, |j| (((fp as u64).wrapping_add(15128)).wrapping_add(j as u64 * 48)) as *mut u8);
																		v600 = bsl_w(v542, v509, v388);
																		stj_u64(v542, v510, |j| (((fp as u64).wrapping_add(15136)).wrapping_add(j as u64 * 48)) as *mut u8);
																		v602 = bsl_w(v542, v510, v389);
																		stj_u32(v542, v511, |j| (((fp as u64).wrapping_add(15144)).wrapping_add(j as u64 * 48)) as *mut u8);
																		v604 = bsl_r(v542, v511, v390);
																		stj_u32(v542, v512, |j| (((fp as u64).wrapping_add(15148)).wrapping_add(j as u64 * 48)) as *mut u8);
																		v606 = bsl_r(v542, v525, v385);
																		(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473) = (v517, v506, v507, v508, v509, v510, v511, v512, v516, v593, v606, v596, v598, v600, v602, v604);
																		break 'b101;
																	} else {
																		(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473) = (v517, v506, v507, v508, v509, v510, v511, v512, v516, v384, v385, v386, v387, v388, v389, v390);
																		break 'b101;
																	}
																} else {
																	(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473) = (v517, v506, v507, v508, v509, v510, v511, v512, v516, v384, v385, v386, v387, v388, v389, v390);
																	break 'b101;
																}
															} else {
																(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473) = (v375, v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390);
																break 'b101;
															}
														} else {
															(v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473) = (v375, v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390);
															break 'b101;
														}
													}
													v474 = bic_r(v373, v458);
													v475 = any(&v474);
													if v475 {
														v609 = v374.wrapping_add(1u32);
														if v475 {
															if ((v609 < 64u32)) {
																(v373, v374, v375, v376, v377, v378, v379, v380, v381, v382, v383, v384, v385, v386, v387, v388, v389, v390) = (v474, v609, v458, v459, v460, v461, v462, v463, v464, v465, v466, v467, v468, v469, v470, v471, v472, v473);
																continue 'l72;
															} else {
																(v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410, v411, v412) = (v458, v467, v466, v468, v469, v473, v471, v470, v472, v459, v460, v461, v462, v463, v464, v465);
																break 'b73;
															}
														} else {
															(v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410, v411, v412) = (v458, v467, v466, v468, v469, v473, v471, v470, v472, v459, v460, v461, v462, v463, v464, v465);
															break 'b73;
														}
													} else {
														(v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410, v411, v412) = (v458, v467, v466, v468, v469, v473, v471, v470, v472, v459, v460, v461, v462, v463, v464, v465);
														break 'b73;
													}
												}
											} else {
												(v397, v398, v399, v400, v401, v402, v403, v404, v405, v406, v407, v408, v409, v410, v411, v412) = (v131, splat(4294967295u32 as u32), v136, splat(if false { u32::MAX } else { 0 }), v308, v320, v314, v311, v317, v94, v95, v96, v97, v98, v99, v100);
												break 'b73;
											}
										}
										v413 = bic_r(v278, v397);
										v414 = any(&v413);
										if v414 {
											v618 = ceq_r(v398, splat(4294967295u32 as u32));
											v619 = and_r(v413, v618);
											v620 = bsl_r(v619, splat(if false { u32::MAX } else { 0 }), v399);
											v621 = orr_r(v397, v619);
											v622 = bic_r(v413, v276);
											v623 = bic_r(v622, v621);
											v624 = any(&v623);
											if v624 {
												'b94: {
													v628 = ceq_r(v400, R([vdupq_n_u32(0); 2]));
													v629 = and_r(v623, v628);
													v631 = bsl_r(v629, add_r(v101, splat(1u32 as u32)), v101);
													v632 = i3e12d41fd0e284d5(cx, fp.wrapping_add(22016), v623, v304, v137, v138);
													v633 = bsl_w(v623, v632, v137);
													v634 = ge64(splat64(4294967295u64 as u64), v138);
													v637 = and_r(v634, ge64(splat64(4294967295u64 as u64), v401));
													v638 = and_r(v623, v637);
													v640 = shr64(mul64(v138, v401), (16u64 as u32) % 64);
													v641 = bic_r(v623, v276);
													v642 = bic_r(v641, v638);
													v643 = any(&v642);
													if v643 {
														v647 = ge64(v138, v401);
														v648 = bic_r(v642, v647);
														v649 = bsl_w(v648, v401, v138);
														v650 = bsl_w(v648, v138, v401);
														v652 = icbb9f74aa9893f90(cx, fp.wrapping_add(23552), v642, shr64(v649, (16u64 as u32) % 64), v650);
														v653 = bsl_w(v642, v652, v640);
														v656 = v653;
														break 'b94;
													} else {
														v656 = v640;
														break 'b94;
													}
												}
												'b102: {
													v657 = bsl_w(v623, v656, v138);
													if a7 {
														v662 = add64(a6, cat_w(add_r(add_r(v45, splat(88u32 as u32)), v398), R([vdupq_n_u32(0); 2])));
														sta_u8(v662, v623, and_r(v402, splat(0xff)));
														v665 = add_r(v45, splat(152u32 as u32));
														v669 = add64(a6, cat_w(add_r(v665, mul_r(splat(4u32 as u32), v398)), R([vdupq_n_u32(0); 2])));
														v671 = lt64(splat64(4294967295u64 as u64), v403);
														v672 = bic_r(v623, v671);
														sta_u32(v669, v623, bsl_r(v672, (lo::<2, 4>(v403)), splat(4294967295u32 as u32)));
														v679 = add64(a6, cat_w(add_r(add_r(v45, splat(24u32 as u32)), v102), R([vdupq_n_u32(0); 2])));
														sta_u8(v679, v623, and_r(v398, splat(0xff)));
														break 'b102;
													} else {
														break 'b102;
													}
												}
												v685 = shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v398, R([vdupq_n_u32(0); 2]))), splat(63)));
												v687 = bsl_w(v623, orr_r(v103, v685), v103);
												v689 = bsl_w(v623, orr_r(v135, v685), v135);
												v691 = bsl_r(v623, add_r(v102, splat(1u32 as u32)), v102);
												(v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301) = (v621, v689, v404, v405, v620, v633, v657, v401, v403, v402, v406, v407, v408, v409, v410, v411, v412, v631, v691, v687);
												break 'b41;
											} else {
												(v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301) = (v621, v135, v404, v405, v620, v137, v138, v401, v403, v402, v406, v407, v408, v409, v410, v411, v412, v101, v102, v103);
												break 'b41;
											}
										} else {
											(v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301) = (v397, v135, v404, v405, v399, v137, v138, v401, v403, v402, v406, v407, v408, v409, v410, v411, v412, v101, v102, v103);
											break 'b41;
										}
									}
								} else {
									(v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301) = (v131, v135, v133, v134, v136, v137, v138, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103);
									break 'b41;
								}
							} else {
								(v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301) = (v131, v135, v133, v134, v136, v137, v138, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103);
								break 'b41;
							}
						}
						v302 = bic_r(v111, v282);
						(v81, v82, v83, v84, v85, v86, v87, v88, v89, v90, v91, v92, v93, v94, v95, v96, v97, v98, v99, v100, v101, v102, v103) = (v302, v283, v282, v284, v285, v139, v140, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296, v297, v298, v299, v300, v301);
						continue 'l4;
					}
				} else {
					break 'b13;
				}
			} else {
				break 'b13;
			}
		}
		'b23: {
			v106 = bic_r(v7, v83);
			v107 = any(&v106);
			if v107 {
				'b29: {
					if a7 {
						'b35: {
							if v107 {
								(v704, v705) = (0u32, v102);
								'l34: loop {
									'b48: {
										v706 = (v704 as u64);
										v710 = eq64(and_r(shr64(v103, (v706 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
										v711 = and_r(v106, v710);
										v712 = any(&v711);
										if v712 {
											v725 = add64(a6, cat_w(add_r(add_r(v45, splat(24u32 as u32)), v705), R([vdupq_n_u32(0); 2])));
											sta_u8(v725, v711, splat(((v704 as u8)) as u32));
											v729 = bsl_r(v711, add_r(v705, splat(1u32 as u32)), v705);
											v732 = v729;
											break 'b48;
										} else {
											v732 = v705;
											break 'b48;
										}
									}
									if v107 {
										v734 = v704.wrapping_add(1u32);
										if v107 {
											if ((v734 < 64u32)) {
												(v704, v705) = (v734, v732);
												continue 'l34;
											} else {
												break 'b35;
											}
										} else {
											break 'b35;
										}
									} else {
										break 'b35;
									}
								}
							} else {
								break 'b35;
							}
						}
						v716 = add64(a6, cat_w(add_r(v45, splat(1704u32 as u32)), R([vdupq_n_u32(0); 2])));
						sta_u64_o(v716, v106, shr64(v90, (16u64 as u32) % 64));
						break 'b29;
					} else {
						break 'b29;
					}
				}
				{ let v: R<4> = v89; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v744 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v106, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v744 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v744 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v106, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v744 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
				{ let v = v101; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v748 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v106, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v748 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				{ let v = v102; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v752 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v106, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v752 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v702 = bsl_r(v106, splat(if true { u32::MAX } else { 0 }), v88);
				v695 = v702;
				break 'b23;
			} else {
				v695 = v88;
				break 'b23;
			}
		}
		return v695;
	}
}

/// `probe_order`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9365d35c17e8f036(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64) {
	let mut v7: R<2>;
	let mut v13: R<2>;
	let mut v28: u64;
	let mut v29: i64;
	let mut v33: u32;
	let mut v34: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v47: i64;
	let mut v50: i32;
	let mut v60: i64;
	let mut v63: i32;
	let mut v67: u32;
	let mut v68: bool;
	let mut v71: u32;
	let mut v72: u32;
	let mut v92: i64;
	let mut v93: i64;
	let mut v94: bool;
	let mut v97: bool;
	let mut v74: u32;
	let mut v75: u32;
	let mut v79: u32;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v82: u32;
	let mut v86: u32;
	let mut v177: u32;
	let mut v318: bool;
	let mut v83: u32;
	let mut v84: bool;
	let mut v87: bool;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: bool;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v101: bool;
	let mut v128: i64;
	let mut v129: i64;
	let mut v130: bool;
	let mut v133: bool;
	let mut v184: u64;
	let mut v185: u32;
	let mut v192: u64;
	let mut v328: R<2>;
	let mut v330: u32;
	let mut v331: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v343: bool;
	let mut v108: i64;
	let mut v109: i64;
	let mut v110: bool;
	let mut v113: bool;
	let mut v186: i64;
	let mut v189: u64;
	let mut v190: bool;
	let mut v195: i64;
	let mut v198: i32;
	let mut v202: u32;
	let mut v204: u32;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: bool;
	let mut v117: u32;
	let mut v121: u32;
	let mut v209: u32;
	let mut v217: R<2>;
	let mut v218: u32;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v228: R<2>;
	let mut v357: u32;
	let mut v358: R<2>;
	let mut v360: R<2>;
	let mut v363: R<2>;
	let mut v118: u32;
	let mut v119: bool;
	let mut v224: u8;
	let mut v226: bool;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: bool;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: bool;
	let mut v137: bool;
	let mut v153: u32;
	let mut v156: u32;
	let mut v236: R<2>;
	let mut v238: R<2>;
	let mut v241: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v261: R<2>;
	let mut v369: R<2>;
	let mut v144: i64;
	let mut v145: i64;
	let mut v146: bool;
	let mut v149: bool;
	let mut v158: u64;
	let mut v160: u64;
	let mut v161: u64;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: bool;
	let mut v269: bool;
	let mut v164: u32;
	let mut v167: u32;
	let mut v249: u32;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v277: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: bool;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v287: R<2>;
	let mut v292: bool;
	let mut v170: u32;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: bool;
	let mut v301: R<2>;
	let mut v303: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: bool;
	let mut v312: R<2>;
	'b5: {
		v7 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v28 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v29 = (a1 as i64);
		v33 = (v29.wrapping_sub(((v28 as i64))).checked_div((1i64 as i64)).unwrap_or(0) as u32);
		v34 = v33.wrapping_add(40u32);
		v38 = (((v28.wrapping_add(((v34.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		v39 = v33.wrapping_add(56u32);
		v43 = (((v28.wrapping_add(((v39.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		v44 = a0.wrapping_add(340u64);
		v47 = (((v34 & ((!3u32)))) as i64);
		v50 = (((v28.wrapping_add(((v34 as u64))) as u64)) as *const i32).read_unaligned();
		(((v44 as u64)) as *mut u32).write_unaligned(((v47.wrapping_add((((v50 as i64)).wrapping_mul((4i64 as i64)))) as u32)));
		if ((v43 != 0u32)) {
			'b6: {
				v60 = (((v39 & ((!7u32)))) as i64);
				v63 = (((v28.wrapping_add(((v39 as u64))) as u64)) as *const i32).read_unaligned();
				v67 = (v60.wrapping_add((((v63 as i64)).wrapping_mul((8i64 as i64)))) as u32);
				v68 = (0u32 < v43);
				if v68 {
					v92 = (((v28.wrapping_add(((v67.wrapping_add(0u32) as u64))) as u64)) as *const i64).read_unaligned();
					v93 = ie346babcab6553d9(cx, fp.wrapping_add(4608), v7, a0, 0u32);
					v94 = (v92 < v93);
					v97 = v94;
					break 'b6;
				} else {
					v97 = v68;
					break 'b6;
				}
			}
			'b15: {
				if v97 {
					v82 = 0u32;
					'l14: loop {
						v83 = v82.wrapping_add(1u32);
						v84 = any(&v7);
						if v84 {
							'b36: {
								v101 = (v83 < v43);
								if v101 {
									v108 = (((v28.wrapping_add(((v67.wrapping_add(8u32.wrapping_mul(v83)) as u64))) as u64)) as *const i64).read_unaligned();
									v109 = ie346babcab6553d9(cx, fp.wrapping_add(4608), v7, a0, 0u32);
									v110 = (v108 < v109);
									v113 = v110;
									break 'b36;
								} else {
									v113 = v101;
									break 'b36;
								}
							}
							if v113 {
								v82 = v83;
								continue 'l14;
							} else {
								v86 = v83;
								break 'b15;
							}
						} else {
							v86 = v83;
							break 'b15;
						}
					}
				} else {
					v86 = 0u32;
					break 'b15;
				}
			}
			'b31: {
				v87 = (v86 < v43);
				if v87 {
					v128 = (((v28.wrapping_add(((v67.wrapping_add(8u32.wrapping_mul(v86)) as u64))) as u64)) as *const i64).read_unaligned();
					v129 = ie346babcab6553d9(cx, fp.wrapping_add(4608), v7, a0, 0u32);
					v130 = (v128 == v129);
					v133 = v130;
					break 'b31;
				} else {
					v133 = v87;
					break 'b31;
				}
			}
			'b49: {
				if v133 {
					v117 = v86;
					'l48: loop {
						v118 = v117.wrapping_add(1u32);
						v119 = any(&v7);
						if v119 {
							'b73: {
								v137 = (v118 < v43);
								if v137 {
									v144 = (((v28.wrapping_add(((v67.wrapping_add(8u32.wrapping_mul(v118)) as u64))) as u64)) as *const i64).read_unaligned();
									v145 = ie346babcab6553d9(cx, fp.wrapping_add(4608), v7, a0, 0u32);
									v146 = (v144 == v145);
									v149 = v146;
									break 'b73;
								} else {
									v149 = v137;
									break 'b73;
								}
							}
							if v149 {
								v117 = v118;
								continue 'l48;
							} else {
								v121 = v118;
								break 'b49;
							}
						} else {
							v121 = v118;
							break 'b49;
						}
					}
				} else {
					v121 = v86;
					break 'b49;
				}
			}
			'b69: {
				if ((v86 > 0u32)) {
					v153 = v86.wrapping_sub(1u32);
					v156 = v153;
					break 'b69;
				} else {
					v156 = 0u32;
					break 'b69;
				}
			}
			'b82: {
				v158 = ((v156 as u64)).wrapping_mul(64u64);
				v160 = ((v121 as u64)).wrapping_mul(64u64);
				v161 = (v38 as u64);
				if ((v158 < v161)) {
					v164 = (v158 as u32);
					v167 = v164;
					break 'b82;
				} else {
					v167 = v38;
					break 'b82;
				}
			}
			if ((v160 < v161)) {
				v170 = (v160 as u32);
				(v71, v72) = (v170, v167);
				break 'b5;
			} else {
				(v71, v72) = (v38, v167);
				break 'b5;
			}
		} else {
			(v71, v72) = (v38, 0u32);
			break 'b5;
		}
	}
	'b13: {
		v74 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v75 = v33.wrapping_add(72u32);
		v79 = (((v28.wrapping_add(((v75.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v79 != 0u32)) {
			if ((v71 <= v79)) {
				v177 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
				if ((v177 >= v74)) {
					'b33: {
						if ((0u32 < v74)) {
							(v184, v185) = (2685821657736338717u64, 0u32);
							'l32: loop {
								v186 = ie346babcab6553d9(cx, fp.wrapping_add(4608), v7, a0, v185);
								v189 = ((v184 ^ ((v186 as u64)))).wrapping_mul(15485907386658061715u64);
								v190 = any(&v7);
								if v190 {
									v209 = v185.wrapping_add(1u32);
									if v190 {
										if ((v209 < v74)) {
											(v184, v185) = (v189, v209);
											continue 'l32;
										} else {
											v192 = v189;
											break 'b33;
										}
									} else {
										v192 = v189;
										break 'b33;
									}
								} else {
									v192 = v189;
									break 'b33;
								}
							}
						} else {
							v192 = 2685821657736338717u64;
							break 'b33;
						}
					}
					'b53: {
						v195 = (((v75 & ((!0u32)))) as i64);
						v198 = (((v28.wrapping_add(((v75 as u64))) as u64)) as *const i32).read_unaligned();
						v202 = (v195.wrapping_add((((v198 as i64)).wrapping_mul((1i64 as i64)))) as u32);
						v204 = (v192.wrapping_shr(56u64 as u32) as u32);
						if ((v72 < v71)) {
							(v217, v218, v219, v220) = (v7, v72, splat(v71 as u32), v13);
							'l52: loop {
								'b70: {
									v224 = (((base_on(&v217, (v28.wrapping_add(((v202.wrapping_add(v218) as u64))) as u64)) as u64)) as *const u8).read_unaligned();
									v226 = (((v224 as u32)) == v204);
									if v226 {
										v236 = id13d44dcd273337c(cx, fp.wrapping_add(4608), v217, a0, v218, v74);
										v238 = bsl_r(v217, ceq_r(v236, splat((0i64 as i32) as u32)), splat(if v226 { u32::MAX } else { 0 }));
										v241 = v238;
										break 'b70;
									} else {
										v241 = splat(if v226 { u32::MAX } else { 0 });
										break 'b70;
									}
								}
								v242 = v241;
								v243 = and_r(v217, v242);
								v244 = bsl_r(v243, splat(v218 as u32), v219);
								v245 = orr_r(v220, v243);
								v246 = bic_r(v217, v245);
								v247 = any(&v246);
								if v247 {
									v249 = v218.wrapping_add(1u32);
									if v247 {
										if ((v249 < v71)) {
											(v217, v218, v219, v220) = (v246, v249, v244, v245);
											continue 'l52;
										} else {
											v228 = v244;
											break 'b53;
										}
									} else {
										v228 = v244;
										break 'b53;
									}
								} else {
									v228 = v244;
									break 'b53;
								}
							}
						} else {
							v228 = splat(v71 as u32);
							break 'b53;
						}
					}
					'b72: {
						v230 = clt_r(v228, splat(v71 as u32));
						v231 = and_r(v7, v230);
						v232 = any(&v231);
						if v232 {
							v257 = add_r(v228, splat(1u32 as u32));
							v258 = bsl_r(v231, v257, v228);
							(v267, v268) = (v231, v258);
							'l71: loop {
								'b87: {
									v269 = any(&v267);
									if v269 {
										v271 = clt_r(v268, splat(v71 as u32));
										v272 = v271;
										v273 = and_r(v267, v272);
										v274 = add_r(splat(v202 as u32), v268);
										v277 = ld_u8(base_on(&v273, 0u64.wrapping_add((v28 as u64))), ix_on(v273, v274), 1);
										v281 = and_r(v271, ceq_r(v277, splat(v204 as u32)));
										v282 = and_r(v267, v281);
										v283 = any(&v282);
										if v283 {
											v287 = bsl_r(v282, add_r(v268, splat(1u32 as u32)), v268);
											(v267, v268) = (v282, v287);
											continue 'l71;
										} else {
											(v290, v291) = (v231, v268);
											break 'b87;
										}
									} else {
										(v290, v291) = (v231, v268);
										break 'b87;
									}
								}
								'l87: loop {
									v292 = any(&v290);
									if v292 {
										'b96: {
											v294 = cgt_r(v291, v257);
											v295 = v294;
											v296 = and_r(v290, v295);
											v297 = any(&v296);
											if v297 {
												v301 = i5b030b0faadc6ac6(cx, fp.wrapping_add(4608), v296, a0, sub_r(v291, splat(1u32 as u32)), v74);
												v303 = bsl_r(v296, cne_r(v301, splat((0i64 as i32) as u32)), v294);
												v306 = v303;
												break 'b96;
											} else {
												v306 = v294;
												break 'b96;
											}
										}
										v307 = v306;
										v308 = and_r(v290, v307);
										v309 = any(&v308);
										if v309 {
											v312 = bsl_r(v308, sub_r(v291, splat(1u32 as u32)), v291);
											(v290, v291) = (v308, v312);
											continue 'l87;
										} else {
											v261 = v291;
											break 'b72;
										}
									} else {
										v261 = v291;
										break 'b72;
									}
								}
							}
						} else {
							v261 = v228;
							break 'b72;
						}
					}
					(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned((words2(v228)[last(&v7)] as u32));
					(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned((words2(v261)[last(&v7)] as u32));
					return ;
				} else {
					(v315, v316, v317) = (v7, splat(v72 as u32), splat(v71 as u32));
					break 'b13;
				}
			} else {
				(v315, v316, v317) = (v7, splat(v72 as u32), splat(v71 as u32));
				break 'b13;
			}
		} else {
			(v315, v316, v317) = (v7, splat(v72 as u32), splat(v71 as u32));
			break 'b13;
		}
	}
	'l13: loop {
		'b28: {
			v318 = any(&v315);
			if v318 {
				v321 = clt_r(v316, v317);
				v322 = and_r(v315, v321);
				v323 = any(&v322);
				if v323 {
					v328 = add_r(v316, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(v317, v316).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
					v330 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
					v331 = ia99038bb45791aa8(cx, fp.wrapping_add(4608), v322, a0, v328, splat(v330 as u32));
					v333 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v331.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
					v334 = and_r(v322, v333);
					v335 = bic_r(v322, v333);
					v337 = bsl_r(v334, add_r(v328, splat(1u32 as u32)), v316);
					v338 = bsl_r(v335, v328, v317);
					(v315, v316, v317) = (v322, v337, v338);
					continue 'l13;
				} else {
					(v341, v342) = (v7, v316);
					break 'b28;
				}
			} else {
				(v341, v342) = (v7, v316);
				break 'b28;
			}
		}
		'l28: loop {
			'b45: {
				v343 = any(&v341);
				if v343 {
					'b54: {
						v350 = clt_r(v342, splat(v38 as u32));
						v351 = v350;
						v352 = and_r(v341, v351);
						v353 = any(&v352);
						if v353 {
							v357 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
							v358 = i5b030b0faadc6ac6(cx, fp.wrapping_add(4608), v352, a0, v342, v357);
							v360 = bsl_r(v352, ceq_r(v358, splat((0i64 as i32) as u32)), v350);
							v363 = v360;
							break 'b54;
						} else {
							v363 = v350;
							break 'b54;
						}
					}
					v364 = v363;
					v365 = and_r(v341, v364);
					v366 = any(&v365);
					if v366 {
						v369 = bsl_r(v365, add_r(v342, splat(1u32 as u32)), v342);
						(v341, v342) = (v365, v369);
						continue 'l28;
					} else {
						break 'b45;
					}
				} else {
					break 'b45;
				}
			}
			(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned((words2(v316)[last(&v7)] as u32));
			(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned((words2(v342)[last(&v7)] as u32));
			return ;
		}
	}
}

/// `merge_pscan_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9376409b3518dcf6(cx: Cx) {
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
	ic9cbd9329603fa51(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `delta_sort_again`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i93787f842bfa281e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32) -> bool {
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v10: u32;
	let mut v19: bool;
	let mut v15: u64;
	let mut v16: u64;
	let mut v24: u32;
	let mut v22: u32;
	let mut v28: u64;
	let mut v29: u32;
	let mut v32: bool;
	'b3: {
		v2 = k;
		v9 = a0.wrapping_add(((a1 as u64)));
		v10 = (((v9 as u64)) as *const u32).read_unaligned();
		if ((v10 >= a2)) {
			v19 = false;
			break 'b3;
		} else {
			'b6: {
				v15 = 16u64.wrapping_mul(((v10 as u64)));
				v16 = (a2 as u64);
				if ((v15 >= v16)) {
					v24 = a2;
					break 'b6;
				} else {
					v22 = (v15 as u32);
					v24 = v22;
					break 'b6;
				}
			}
			(((v9 as u64)) as *mut u32).write_unaligned(v24);
			v28 = a0.wrapping_add(((a1.wrapping_add(4u32) as u64)));
			v29 = (((v28 as u64)) as *const u32).read_unaligned();
			(((v28 as u64)) as *mut u32).write_unaligned(((v29 ^ 1u32)));
			v32 = (v15 < v16);
			v19 = v32;
			break 'b3;
		}
	}
	return v19;
}

/// `state_owner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i93fbeb6f2a8d4d80(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v13: u32;
	let mut v14: bool;
	let mut v42: bool;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: u32;
	let mut v19: u32;
	let mut v35: R<2>;
	let mut v36: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v24: R<4>;
	let mut v25: u64;
	let mut v28: u32;
	let mut v30: u32;
	let mut v32: u32;
	let mut v37: R<2>;
	let mut v54: R<2>;
	let mut v55: u32;
	let mut v56: u32;
	let mut v51: u32;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v52: R<2>;
	let mut v60: u32;
	let mut v63: bool;
	let mut v67: bool;
	let mut v70: bool;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v13 = 0u32;
		v14 = (a1 != 4294967295u32);
		if v14 {
			v42 = true;
			break 'b3;
		} else {
			v42 = v14;
			break 'b3;
		}
	}
	'b7: {
		if v42 {
			(v16, v17, v18, v19) = (a1, v6, 0u32, v13);
			'l6: loop {
				'b12: {
					v20 = (fp as u64).wrapping_add(9216);
					v21 = (fp as u64).wrapping_add(20992);
					i9fb269cff1ab29a1(cx, fp.wrapping_add(12288), v1, a0, v16, v20.wrapping_sub(v21));
					v24 = fla((fp as u64).wrapping_add(9216), 80);
					v25 = (l64(v24)[first(&v1) & 7] as u64);
					core::ptr::copy((v25 as u64) as *const u8, (v20 as u64) as *mut u8, 80);
					v28 = (((v20.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v30 = (((v20.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v32 = (((v20.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					if ((a2 >= v28)) {
						'b13: {
							if ((a2 < v30)) {
								v51 = v16;
								break 'b13;
							} else {
								v51 = 4294967295u32;
								break 'b13;
							}
						}
						v52 = orr_r(v17, v1);
						(v54, v55, v56) = (v52, v16, v51);
						break 'b12;
					} else {
						(v54, v55, v56) = (v17, v32, v19);
						break 'b12;
					}
				}
				v57 = bic_r(v1, v54);
				v58 = any(&v57);
				if v58 {
					v60 = v18.wrapping_add(1u32);
					if v58 {
						'b20: {
							v63 = (v55 != 4294967295u32);
							if v63 {
								v67 = if any(&v57) { ((v60 < 65u32)) } else { v63 };
								v70 = v67;
								break 'b20;
							} else {
								v70 = v63;
								break 'b20;
							}
						}
						if v70 {
							(v16, v17, v18, v19) = (v55, v54, v60, v56);
							continue 'l6;
						} else {
							(v35, v36) = (v54, v56);
							break 'b7;
						}
					} else {
						(v35, v36) = (v54, v56);
						break 'b7;
					}
				} else {
					(v35, v36) = (v54, v56);
					break 'b7;
				}
			}
		} else {
			(v35, v36) = (v6, v13);
			break 'b7;
		}
	}
	v37 = bic_r(v1, v35);
	return (if any(&v37) { 4294967295u32 } else { v36 });
}

/// `clif_f16_columns`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i93fe61e39863301a(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v32: u32;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0) & 7] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v0) & 7] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v0, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v30 = lda_u32_o(add64(a1, splat64((((20u32.wrapping_add(4u32.wrapping_mul(a3)).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v34 = v30;
			break 'b3;
		} else {
			v32 = ia3adf44949998dcf(cx, fp.wrapping_add(0), v0, v8, v12, v17, a3);
			v34 = splat(v32 as u32);
			break 'b3;
		}
	}
	return v34;
}

/// `xt_full`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i94567b11e17c67f3(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u32, a6: u32, a7: u32, a8: u32, a9: u32, a10: u32, a11: u64) {
	let mut v0: R<2>;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	v0 = k;
	v26 = (fp as u64).wrapping_add(9728);
	core::ptr::copy((a0 as u64) as *const u8, (v26 as u64) as *mut u8, 176);
	v28 = v26.wrapping_add(200u64);
	core::ptr::copy((a4 as u64) as *const u8, (v28 as u64) as *mut u8, 56);
	v30 = fla((fp as u64).wrapping_add(19456), 296);
	v31 = add64(splat64(a11 as u64), v30);
	v32 = add64(v31, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(0u64), iota(0), 296), [(v26.wrapping_add(0u64) as u64); 8], &v0, 176);
	cpy(at((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(200u64), iota(0), 296), [(v28 as u64); 8], &v0, 56);
	stj_u64(v0, splat64(a1 as u64), |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(176u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	stj_u64(v0, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(184u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	stj_u64(v0, splat64(a3 as u64), |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(192u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	stj_u32(v0, splat(a5 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(256u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	stj_u32(v0, splat(a6 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(260u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	stj_u32(v0, splat(a7 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(264u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	stj_u32(v0, splat(a8 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(268u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	stj_u32(v0, splat(a9 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(272u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	stj_u32(v0, splat(a10 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(276u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	stj_u64(v0, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(280u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	stj_u64(v0, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(288u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	return ;
}

/// `merge_place`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9470782e3cbe32e2(cx: Cx) {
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
	idaa639b43d38582f(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `ic_run_start`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i94836d66719d5af9(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v7: R<2>;
	let mut v11: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v26: u32;
	let mut v29: u32;
	let mut v30: bool;
	let mut v32: u64;
	let mut v33: R<4>;
	let mut v34: u64;
	let mut v35: R<4>;
	let mut v39: R<2>;
	let mut v44: u64;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v56: R<4>;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v66: R<2>;
	let mut v68: u64;
	let mut v71: u64;
	'b3: {
		v7 = k;
		v11 = 0u32;
		v16 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v20 = cge_r(a1, splat(v18 as u32));
		v21 = and_r(v7, v20);
		v22 = bic_r(v7, v20);
		v23 = any(&v21);
		if v23 {
			v26 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v29 = v26;
			break 'b3;
		} else {
			v29 = v11;
			break 'b3;
		}
	}
	'b8: {
		v30 = any(&v22);
		if v30 {
			'b9: {
				v32 = i3c1decf99773ebc6(cx, fp.wrapping_add(1536), v22, a0);
				v33 = cat_w(a1, R([vdupq_n_u32(0); 2]));
				v34 = (v16 as u64);
				v35 = mul64(v33, splat64(v34 as u64));
				if ((v16 == 0u32)) {
					v44 = 0u64;
					break 'b9;
				} else {
					if ((v16 >= 64u32)) {
						v68 = (!0u64);
						v44 = v68;
						break 'b9;
					} else {
						v71 = 1u64.wrapping_shl(v34 as u32).wrapping_sub(1u64);
						v44 = v71;
						break 'b9;
					}
				}
			}
			v46 = lo::<2, 4>(shr64(v35, (6u64 as u32) % 64));
			v48 = lo::<2, 4>(and_r(v35, splat64(63u64 as u64)));
			v49 = mul_r(splat(8u32 as u32), v46);
			v52 = ldg_u64_o((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v22, v49), 1);
			v53 = add_r(v49, splat(8u32 as u32));
			v56 = ldg_u64_o((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v22, v53), 1);
			v58 = shrv64(v52, and_r(lo::<2, 4>(cat_w(v48, R([vdupq_n_u32(0); 2]))), splat(63)));
			v59 = shl64(v56, (1u64 as u32) % 64);
			v66 = bsl_r(v22, (lo::<2, 4>(and_r(orr_r(v58, shlv64(v59, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v48), R([vdupq_n_u32(0); 2]))), splat(63)))), splat64(v44 as u64)))), splat(v29 as u32));
			v39 = v66;
			break 'b8;
		} else {
			v39 = splat(v29 as u32);
			break 'b8;
		}
	}
	return v39;
}

/// `intern_made_scan_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i9488cb2b7fc5ab98(cx: Cx) {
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
	iebcecd706e283d90(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `cache_open_open_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i94af19125220b388(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v15: R<2>;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v62: R<4>;
	let mut v63: u64;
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
	let mut v99: R<2>;
	let mut v104: u32;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u64;
	let mut v125: bool;
	let mut v129: u64;
	let mut v130: bool;
	let mut v133: bool;
	let mut v136: u64;
	let mut v140: u32;
	v15 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (fp as u64).wrapping_add(7936);
	v59 = (fp as u64).wrapping_add(38400);
	ifda0216f638d56dc(cx, fp.wrapping_add(21504), v15, v58.wrapping_sub(v59));
	v62 = fla((fp as u64).wrapping_add(7936), 176);
	v63 = (l64(v62)[first(&v15) & 7] as u64);
	core::ptr::copy((v63 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v65 = ic2c17aa8155b9af3(cx, fp.wrapping_add(21504), v15, a27);
	if ((v65 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v69 = ib9bd12cf59c960a7(cx, fp.wrapping_add(21504), v15, v65);
			v73 = a1.wrapping_add((((v65.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v76 = a2.wrapping_add(((v65.wrapping_mul(v56) as u64)));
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
			v99 = add_r(splat(a27.wrapping_sub(v69).wrapping_mul(8u32) as u32), a28);
			v104 = (((v83.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v106 = cge_r(v99, splat(v104 as u32));
			v107 = and_r(v15, v106);
			v108 = bic_r(v15, v107);
			v109 = any(&v108);
			if v109 {
				v112 = cne_r(v99, splat(0u32 as u32));
				v113 = and_r(v108, v112);
				v114 = orr_r(v107, v113);
				v115 = bic_r(v108, v114);
				v116 = any(&v115);
				if v116 {
					'b14: {
						v120 = (((v73.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v121 = if4efe24dd03617c6(cx, fp.wrapping_add(21504), v115, v58, v120);
						v122 = (((v76 as u64)) as *const u64).read_unaligned();
						v123 = v121.wrapping_add(336u64);
						v124 = (((v123 as u64)) as *const u64).read_unaligned();
						v125 = (v124 == 0u64);
						if v125 {
							v129 = (((v121.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
							v130 = (v129 == v122);
							v133 = v130;
							break 'b14;
						} else {
							v133 = v125;
							break 'b14;
						}
					}
					'b17: {
						(((v121.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(64u64);
						v136 = v121.wrapping_add(344u64);
						if v133 {
							v140 = 1u32;
							break 'b17;
						} else {
							v140 = 0u32;
							break 'b17;
						}
					}
					'b20: {
						(((v136 as u64)) as *mut u64).write_unaligned(((v140 as u64)));
						if ((!v133)) {
							(((v121.wrapping_add(352u64) as u64)) as *mut u64).write_unaligned(0u64);
							(((v121.wrapping_add(360u64) as u64)) as *mut u64).write_unaligned(0u64);
							(((v121.wrapping_add(368u64) as u64)) as *mut u64).write_unaligned(0u64);
							(((v121.wrapping_add(376u64) as u64)) as *mut u64).write_unaligned(0u64);
							(((v121.wrapping_add(328u64) as u64)) as *mut u64).write_unaligned(0u64);
							break 'b20;
						} else {
							break 'b20;
						}
					}
					(((v123 as u64)) as *mut u64).write_unaligned(1u64);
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

/// `clif_rows_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i94c1a4be89c9d8db(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v43: u32;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: u64;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: R<4>;
	let mut v53: R<2>;
	'b4: {
		v1 = k;
		v9 = 0u64;
		v10 = (l64(a0)[first(&v1) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v19 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
			v20 = add_r(a1, splat(24u32 as u32));
			v23 = lda_u32_o(add64(a0, cat_w(v20, R([vdupq_n_u32(0); 2]))), v1);
			v25 = v23;
			v27 = and_r(v20, splat(((18446744073709551608u64 as u32)) as u32));
			v29 = add_r(v27, mul_r(v25, splat(8u32 as u32)));
			v31 = add_r(v29, mul_r(a3, splat(776u32 as u32)));
			(v37, v38, v39) = (v1, v1, splat64(v9 as u64));
			'l3: loop {
				v40 = any(&v37);
				if v40 {
					v42 = iota(cx.lid0 % 32);
					v43 = (words2(v42)[first(&v37) & 7] as u32);
					v45 = ceq_r(v42, splat(v43 as u32));
					v46 = and_r(v37, v45);
					v47 = (l64(a0)[first(&v46) & 7] as u64);
					v48 = (words2(v31)[first(&v46) & 7] as u32);
					v49 = (words2(v19)[first(&v46) & 7] as u32);
					v50 = (words2(a2)[first(&v46) & 7] as u32);
					v51 = ic07582859f682a39(cx, fp.wrapping_add(3072), v46, v47, v48, v49, v50);
					v52 = bsl_w(v46, splat64(v51 as u64), v39);
					v53 = bic_r(v37, v46);
					(v37, v38, v39) = (v53, v46, v52);
					continue 'l3;
				} else {
					v35 = v39;
					break 'b4;
				}
			}
		} else {
			v33 = ieb17f86f3b8f7ff3(cx, fp.wrapping_add(0), v1, v10, a1, a2, a3);
			v35 = v33;
			break 'b4;
		}
	}
	return v35;
}

/// `chg_find`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i94f07347f7cc5560(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v3: R<2>;
	let mut v11: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	v0 = k;
	v3 = R([vdupq_n_u32(0); 2]);
	v11 = 0u32;
	v17 = ((a1 ^ a1.wrapping_shr(16u32 as u32))).wrapping_mul(2146121005u32);
	v19 = (v17 ^ v17.wrapping_shr(15u32 as u32));
	v20 = add64(a0, splat64(16u64 as u64));
	v21 = lda_u32(v20, v0);
	v23 = and_r(splat(v19 as u32), sub_r(v21, splat(1u32 as u32)));
	(v25, v26, v27, v28) = (v0, v23, splat(v11 as u32), v3);
	'l1: loop {
		'b4: {
			v29 = lda_u64(a0, v25);
			v30 = mul_r(splat(2u32 as u32), v26);
			v31 = add_r(v30, splat(1u32 as u32));
			v32 = add64(a0, splat64(8u64 as u64));
			v33 = lda_u32(v32, v25);
			v39 = lda_u32(add64(v29, cat_w(add_r(v33, mul_r(splat(4u32 as u32), add_r(splat(0u32 as u32), v31))), R([vdupq_n_u32(0); 2]))), v25);
			v41 = ceq_r(v39, splat(0u32 as u32));
			v42 = and_r(v25, v41);
			v43 = bsl_r(v42, splat(4294967295u32 as u32), v27);
			v44 = orr_r(v28, v42);
			v45 = bic_r(v25, v44);
			v46 = any(&v45);
			if v46 {
				v48 = lda_u64(a0, v45);
				v49 = lda_u32(v32, v45);
				v55 = lda_u32(add64(v48, cat_w(add_r(v49, mul_r(splat(4u32 as u32), add_r(splat(0u32 as u32), v30))), R([vdupq_n_u32(0); 2]))), v45);
				v57 = ceq_r(v55, splat(a1 as u32));
				v58 = and_r(v45, v57);
				v60 = bsl_r(v58, sub_r(v39, splat(1u32 as u32)), v43);
				v61 = orr_r(v44, v58);
				(v64, v65) = (v61, v60);
				break 'b4;
			} else {
				(v64, v65) = (v44, v43);
				break 'b4;
			}
		}
		v66 = bic_r(v25, v64);
		v67 = any(&v66);
		if v67 {
			v69 = add_r(v26, splat(1u32 as u32));
			v70 = lda_u32(v20, v66);
			v72 = and_r(v69, sub_r(v70, splat(1u32 as u32)));
			if v67 {
				(v25, v26, v27, v28) = (v66, v72, v65, v64);
				continue 'l1;
			} else {
				return v65;
			}
		} else {
			return v65;
		}
	}
}

/// `runs_net`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i951f8936caa68913(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> i32 {
	let mut v1: R<2>;
	let mut v6: u64;
	let mut v12: u32;
	let mut v13: i32;
	v1 = k;
	v6 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
	v12 = (((a0.wrapping_add(((v6.wrapping_add(4u64.wrapping_mul(((a1 as u64)))) as u64))) as u64)) as *const u32).read_unaligned();
	v13 = i3453afe4e46fe144(cx, fp.wrapping_add(1024), v1, a0, v12);
	return v13;
}

/// `rr_leaf`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i95262f01340e7cc4(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	'b3: {
		v0 = k;
		v8 = i84889dff9703e1c8(cx, fp.wrapping_add(2048), v0, a0, a1);
		v11 = ceq_r(cne_r(and_r(v8, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
		v12 = v11;
		v13 = and_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			v16 = a0.wrapping_add(8u64);
			v17 = (((v16 as u64)) as *const u64).read_unaligned();
			v18 = a0.wrapping_add(40u64);
			v19 = (((v16 as u64)) as *const u64).read_unaligned();
			v20 = ie6c334f13be08b43(cx, fp.wrapping_add(1024), v13, v17, v18, v19, a1);
			v22 = bsl_r(v13, ceq_r(v20, splat(4294967295u32 as u32)), v11);
			v25 = v22;
			break 'b3;
		} else {
			v25 = v11;
			break 'b3;
		}
	}
	return v25;
}

/// `k0_pass_count_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i953dd8d6410cd7c4(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	ifda0216f638d56dc(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = ie9253be96135818e(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v61, v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `ic_data`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i956a659849854fd2(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) -> u64 {
	let mut v3: R<2>;
	let mut v8: i64;
	let mut v10: i32;
	v3 = k;
	v8 = (((48u32 & ((!7u32)))) as i64);
	v10 = (((a0.wrapping_add(48u64) as u64)) as *const i32).read_unaligned();
	return a0.wrapping_add(((((v8.wrapping_add((((v10 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
}

/// `claim`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i957494c29fce0569(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v11: u32;
	let mut v15: u64;
	let mut v16: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v11 = 0u32;
	v15 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v16 = (((v15 as u64)) as *const u32).read_unaligned();
	(v18, v19, v20, v21) = (v1, splat(v16 as u32), splat(v11 as u32), v7);
	'l1: loop {
		'b4: {
			v22 = cat_w(v19, R([vdupq_n_u32(0); 2]));
			v24 = cat_w(sub_r(a3, splat(1u32 as u32)), R([vdupq_n_u32(0); 2]));
			v25 = add64(v22, v24);
			v27 = and_r(v25, mvn_r(v24));
			v29 = add64(v27, cat_w(a2, R([vdupq_n_u32(0); 2])));
			v31 = lt64(splat64(((4292870144u32 as u64)) as u64), v29);
			v32 = v31;
			v33 = bic_r(v18, v32);
			v34 = any(&v33);
			if v34 {
				v36 = i76d19a73e3c2516c(cx, fp.wrapping_add(3072), v33, a0, a1, v29);
				v38 = bsl_r(v33, ceq_r(v36, R([vdupq_n_u32(0); 2])), v31);
				v41 = v38;
				break 'b4;
			} else {
				v41 = v31;
				break 'b4;
			}
		}
		'b7: {
			v42 = v41;
			v43 = and_r(v18, v42);
			v44 = bsl_r(v43, splat(4294967295u32 as u32), v20);
			v45 = orr_r(v21, v43);
			v46 = bic_r(v18, v45);
			v47 = any(&v46);
			if v47 {
				v49 = lo::<2, 4>(v27);
				v51 = { let mut b = bits(&v46); let mut o = [0; 8]; if b != 0 { let a = [(v15 as u64); 8]; let xs = words2(v19); let ys = words2((lo::<2, 4>(v29))); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v53 = ceq_r(v51, v19);
				v54 = and_r(v46, v53);
				v55 = bsl_r(v54, v49, v44);
				v56 = orr_r(v45, v54);
				v57 = bic_r(v46, v56);
				v58 = bsl_r(v57, v51, v19);
				(v61, v62, v63) = (v56, v58, v55);
				break 'b7;
			} else {
				(v61, v62, v63) = (v45, v19, v44);
				break 'b7;
			}
		}
		v64 = bic_r(v18, v61);
		v65 = any(&v64);
		if v65 {
			(v18, v19, v20, v21) = (v64, v62, v63, v61);
			continue 'l1;
		} else {
			return v63;
		}
	}
}

/// `ch_lkey`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i95889de8396aa83c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<2>, a5: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v10: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	'b3: {
		v0 = k;
		v10 = cne_r(a4, splat(4294967295u32 as u32));
		v13 = and_r(v10, clt_r(a5, splat(64u32 as u32)));
		v14 = and_r(v0, v13);
		v15 = bic_r(v0, v13);
		v17 = add_r(a4, mul_r(splat(4u32 as u32), a5));
		v20 = ldg_u32_o(base_on(&v14, 0u64.wrapping_add((a3 as u64))), ix_on(v14, v17), 1);
		v21 = any(&v15);
		if v21 {
			v23 = ia9da2eb509384b3e(cx, fp.wrapping_add(10240), v15, a0, a1, a2, a5);
			v24 = bsl_r(v15, v23, v20);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v20;
			break 'b3;
		}
	}
	return v27;
}


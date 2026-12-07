//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_head_settle_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b5d21842168d6d6(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v16: R<1>;
	let mut v66: u32;
	let mut v68: u32;
	let mut v69: u32;
	let mut v70: u64;
	let mut v71: u64;
	let mut v74: R<2>;
	let mut v75: u64;
	let mut v77: u32;
	let mut v81: u32;
	let mut v85: u64;
	let mut v88: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v96: u64;
	let mut v97: u64;
	let mut v98: u32;
	let mut v99: bool;
	let mut v106: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v111: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: u64;
	let mut v142: u32;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v158: u32;
	let mut v160: u32;
	let mut v161: u32;
	let mut v165: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: u64;
	let mut v173: u32;
	let mut v174: u64;
	let mut v176: u32;
	let mut v177: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: u64;
	let mut v182: u64;
	let mut v185: R<2>;
	let mut v186: u64;
	let mut v189: u32;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v201: R<1>;
	let mut v202: R<2>;
	let mut v203: R<1>;
	let mut v206: R<1>;
	let mut v209: R<1>;
	let mut v212: R<2>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v221: u32;
	let mut v222: u64;
	let mut v224: R<1>;
	let mut v227: R<1>;
	let mut v230: R<1>;
	let mut v219: bool;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v261: u32;
	let mut v265: R<1>;
	let mut v268: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v236: R<1>;
	let mut v238: R<2>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v276: R<1>;
	let mut v278: R<1>;
	let mut v281: R<1>;
	let mut v251: u32;
	let mut v255: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v291: R<1>;
	let mut v293: u32;
	let mut v296: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: bool;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v312: R<1>;
	let mut v313: u64;
	let mut v315: R<1>;
	let mut v318: R<1>;
	let mut v320: R<2>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v326: R<1>;
	let mut v329: R<1>;
	let mut v331: R<2>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: bool;
	let mut v338: R<1>;
	let mut v344: R<1>;
	let mut v347: R<1>;
	let mut v350: R<1>;
	let mut v352: R<2>;
	let mut v354: R<1>;
	let mut v357: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: bool;
	let mut v358: R<1>;
	let mut v360: u32;
	let mut v364: R<1>;
	v16 = k;
	v66 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v68 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v69 = (((a3 as u64)) as *const u32).read_unaligned();
	v70 = (fp as u64).wrapping_add(7936);
	v71 = (fp as u64).wrapping_add(45568);
	ic086693179f2f1dc(cx, fp.wrapping_add(28672), v16, v70.wrapping_sub(v71));
	v74 = fla((fp as u64).wrapping_add(7936), 176);
	v75 = (l64(v74)[first(&v16) & 15] as u64);
	core::ptr::copy((v75 as u64) as *const u8, (v70 as u64) as *mut u8, 176);
	v77 = if762121b01fc084b(cx, fp.wrapping_add(28672), v16, a27);
	if ((v77 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v81 = id2ad57e00e046617(cx, fp.wrapping_add(28672), v16, v77);
			v85 = a1.wrapping_add((((v77.wrapping_mul(v66) as u64)).wrapping_mul(4u64)));
			v88 = a2.wrapping_add(((v77.wrapping_mul(v68) as u64)));
			v94 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v95 = a4.wrapping_add(v94);
			v96 = a5.wrapping_add(v94);
			v97 = v96.wrapping_add(360u64);
			v98 = (((v97 as u64)) as *const u32).read_unaligned();
			v99 = (v98 != 0u32);
			if v99 {
				v106 = v99;
				break 'b5;
			} else {
				v103 = (((v96.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v104 = (v103 != 0u32);
				v106 = v104;
				break 'b5;
			}
		}
		if v106 {
			return ;
		} else {
			v111 = add_r(splat(a27.wrapping_sub(v81).wrapping_mul(16u32) as u32), a28);
			v116 = (((v95.wrapping_add((((0u32.wrapping_add(v69) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v118 = cge_r(v111, splat(v116 as u32));
			v119 = and_r(v16, v118);
			v120 = bic_r(v16, v119);
			v121 = any(&v120);
			if v121 {
				v124 = (((v85.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v125 = icf4e1a1928d3c175(cx, fp.wrapping_add(28672), v120, v70, v124);
				v127 = (((v85.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v128 = icf4e1a1928d3c175(cx, fp.wrapping_add(28672), v120, v70, v127);
				v130 = (((v85.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v131 = icf4e1a1928d3c175(cx, fp.wrapping_add(28672), v120, v70, v130);
				v133 = (((v85.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v134 = icf4e1a1928d3c175(cx, fp.wrapping_add(28672), v120, v70, v133);
				v136 = (((v85.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v137 = icf4e1a1928d3c175(cx, fp.wrapping_add(28672), v120, v70, v136);
				v139 = (((v85.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v140 = icf4e1a1928d3c175(cx, fp.wrapping_add(28672), v120, v70, v139);
				v141 = v137.wrapping_add(324u64);
				v142 = (((v141 as u64)) as *const u32).read_unaligned();
				v146 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v142 as u32), v111), splat(3u32 as u32))));
				v149 = ldg_u32_o((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v120, v146), 1);
				v151 = cne_r(v149, splat(1610612737u32 as u32));
				v152 = and_r(v120, v151);
				v153 = orr_r(v119, v152);
				v154 = bic_r(v120, v153);
				v155 = any(&v154);
				if v155 {
					'b16: {
						v158 = (((v88 as u64)) as *const u32).read_unaligned();
						v160 = (((v88.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v161 = (((v141 as u64)) as *const u32).read_unaligned();
						v165 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v161 as u32), v111), splat(0u32 as u32))));
						v168 = ldg_u32_o((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v154, v165), 1);
						v169 = i87f6cc60ea8e3fa5(cx, fp.wrapping_add(28672), v154, v125, v168, v158);
						v170 = i860427cd393c593f(cx, fp.wrapping_add(28672), v154, splat64(v125 as u64), v134, v137, v111, v158);
						v171 = id6376222f8be3444(cx, fp.wrapping_add(28672), v154, v125, v134, v137, v111, v158, v160);
						v172 = v85.wrapping_add(56u64);
						v173 = (((v172 as u64)) as *const u32).read_unaligned();
						v174 = icf4e1a1928d3c175(cx, fp.wrapping_add(28672), v154, v70, v173);
						v176 = (((v85.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
						v177 = icf4e1a1928d3c175(cx, fp.wrapping_add(28672), v154, v70, v176);
						v179 = (((v85.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v180 = icf4e1a1928d3c175(cx, fp.wrapping_add(28672), v154, v70, v179);
						v181 = (fp as u64).wrapping_add(22784);
						v182 = (fp as u64).wrapping_add(32256);
						i27403fcc039bc34a(cx, fp.wrapping_add(28672), v154, v85, v174, v177, 5u32, v160, 2u32, v180, v181.wrapping_sub(v182));
						v185 = fla((fp as u64).wrapping_add(22784), 56);
						v186 = (l64(v185)[first(&v154) & 15] as u64);
						core::ptr::copy((v186 as u64) as *const u8, (v181 as u64) as *mut u8, 56);
						v189 = (((v181.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v191 = cne_r(v170, splat(4294967295u32 as u32));
						v192 = and_r(v154, v191);
						v193 = bic_r(v154, v191);
						v194 = any(&v192);
						if v194 {
							'b17: {
								v197 = i778367b4a324495a(cx, fp.wrapping_add(28672), v192, v70, v125, v128, v131, v134, v181, v137, v140, v111, v169, v171, v158, v160);
								v198 = add_r(v169, splat(8u32 as u32));
								v201 = ldg_u32_o((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v192, v198), 1);
								v202 = i5936a5a772106cd0(cx, fp.wrapping_add(28672), v192, v70, v134, v140, v197, v201, v170);
								v203 = mul_r(splat(4u32 as u32), v197);
								v206 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v203, splat(1u32 as u32))));
								v209 = ldg_u32_o((0u64.wrapping_add((v140 as u64))) as *const u8, ix_on(v192, v206), 1);
								v212 = add64(v202, sx64(v209));
								v214 = lt64s(v212, splat64((0i64 as i64) as u64));
								v215 = and_r(v192, v214);
								v216 = any(&v215);
								if v216 {
									v221 = (((v172 as u64)) as *const u32).read_unaligned();
									v222 = icf4e1a1928d3c175(cx, fp.wrapping_add(28672), v215, v70, v221);
									{ let mut b = bits(&v215); if b != 0 { let a = [(v222.wrapping_add(324u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(3u32 as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o }; } } }
									(((v97 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 3u32)));
									v227 = orr_r(v153, v215);
									v230 = v227;
									break 'b17;
								} else {
									v230 = v153;
									break 'b17;
								}
							}
							v231 = bic_r(v192, v230);
							v232 = any(&v231);
							if v232 {
								v236 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v203, splat(2u32 as u32))));
								v238 = add64(splat64(v140 as u64), cat_w(v236, R([vdupq_n_u32(0); 1])));
								stg_u32_o((0u64.wrapping_add((v140 as u64))) as *mut u8, v236, 1, v231, (lo::<1, 2>(v202)));
								v241 = eq64(v202, splat64((0i64 as i64) as u64));
								v242 = eq64(v212, splat64((0i64 as i64) as u64));
								v243 = and_r(v241, splat(1));
								v246 = ceq_r(v243, and_r(v242, splat(1)));
								v247 = and_r(v231, v246);
								v248 = any(&v247);
								if v248 {
									v251 = (((v141 as u64)) as *const u32).read_unaligned();
									v255 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v251 as u32), v111), splat(3u32 as u32))));
									stg_u32_o((0u64.wrapping_add((v137 as u64))) as *mut u8, v255, 1, v247, splat(1879048190u32 as u32));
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
					v219 = any(&v193);
					if v219 {
						'b26: {
							v261 = (((v141 as u64)) as *const u32).read_unaligned();
							v265 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v261 as u32), v111), splat(2u32 as u32))));
							v268 = ldg_u32_o((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v193, v265), 1);
							v270 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v268.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
							v271 = v270;
							v272 = and_r(v193, v271);
							v273 = any(&v272);
							if v273 {
								v276 = id4ba4ad76c7e3da9(cx, fp.wrapping_add(28672), v272, v125, v134, v137, v111, v158);
								v278 = bsl_r(v272, cne_r(v276, splat(4294967295u32 as u32)), v270);
								v281 = v278;
								break 'b26;
							} else {
								v281 = v270;
								break 'b26;
							}
						}
						v282 = v281;
						v283 = and_r(v193, v282);
						v284 = any(&v283);
						if v284 {
							'b33: {
								v286 = id4ba4ad76c7e3da9(cx, fp.wrapping_add(28672), v283, v125, v134, v137, v111, v158);
								v287 = and_r(v171, splat(2147483647u32 as u32));
								v288 = i778367b4a324495a(cx, fp.wrapping_add(28672), v283, v70, v125, v128, v131, v134, v181, v137, v140, v111, v169, v287, v158, v160);
								v289 = cne_r(v288, splat(4294967295u32 as u32));
								v291 = add_r(splat(v160.wrapping_mul(8u32) as u32), v287);
								v293 = (((v134.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
								v296 = add_r(add_r(splat(v293 as u32), mul_r(splat(128u32 as u32), v291)), splat(8u32 as u32));
								v299 = ldg_u32_o((0u64.wrapping_add((v134 as u64))) as *const u8, ix_on(v283, v296), 1);
								v300 = cne_r(v299, splat(0u32 as u32));
								v303 = and_r(v300, splat(if ((v189 != 0u32)) { u32::MAX } else { 0 }));
								v304 = and_r(v283, v303);
								v305 = any(&v304);
								if v305 {
									'b34: {
										v308 = i778367b4a324495a(cx, fp.wrapping_add(28672), v304, v70, v125, v128, v131, v134, v181, v137, v140, v111, v169, v171, v158, v160);
										v309 = add_r(v169, splat(8u32 as u32));
										v312 = ldg_u32_o((0u64.wrapping_add((v125 as u64))) as *const u8, ix_on(v304, v309), 1);
										v313 = (fp as u64).wrapping_add(28672);
										core::ptr::copy((v70 as u64) as *const u8, (v313 as u64) as *mut u8, 176);
										v315 = mul_r(splat(8u32 as u32), v286);
										v318 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v315, splat(2u32 as u32))));
										v320 = add64(splat64(v134 as u64), cat_w(v318, R([vdupq_n_u32(0); 1])));
										v321 = ld_u32((0u64.wrapping_add((v134 as u64))) as *const u8, ix_on(v304, v318), 1);
										v322 = ic3400555c7563b12(cx, fp.wrapping_add(36352), v304, v313, v140, v308, v312, v321);
										v326 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v308), splat(2u32 as u32))));
										v329 = ldg_u32_o((0u64.wrapping_add((v140 as u64))) as *const u8, ix_on(v304, v326), 1);
										v331 = cat_w(sub_r(splat(4294967295u32 as u32), v329), R([vdupq_n_u32(0); 1]));
										v332 = ceq_r(v322, splat(4294967295u32 as u32));
										v333 = v332;
										v334 = bic_r(v304, v333);
										v335 = any(&v334);
										if v335 {
											v344 = ld_u32((0u64.wrapping_add((v134 as u64))) as *const u8, ix_on(v334, v318), 1);
											v347 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v315, splat(1u32 as u32))));
											v350 = ldg_u32_o((0u64.wrapping_add((v134 as u64))) as *const u8, ix_on(v334, v347), 1);
											v352 = i4a0c317ed7bcc2bd(cx, fp.wrapping_add(28672), v334, v70, v344, v322, sub_r(v350, splat(1u32 as u32)));
											v354 = bsl_r(v334, lt64s(v352, v331), v332);
											v357 = v354;
											break 'b34;
										} else {
											v357 = v332;
											break 'b34;
										}
									}
									v358 = bsl_r(v304, v357, splat(if false { u32::MAX } else { 0 }));
									v338 = v358;
									break 'b33;
								} else {
									v338 = splat(if false { u32::MAX } else { 0 });
									break 'b33;
								}
							}
							v340 = orr_r(v289, v338);
							v341 = and_r(v283, v340);
							v342 = any(&v341);
							if v342 {
								v360 = (((v141 as u64)) as *const u32).read_unaligned();
								v364 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v360 as u32), v111), splat(3u32 as u32))));
								stg_u32_o((0u64.wrapping_add((v137 as u64))) as *mut u8, v364, 1, v341, splat(1879048191u32 as u32));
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

/// `consolidate_encsum_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b687002d5dad29b(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v5: R<1>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: u32;
	let mut v77: bool;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: R<1>;
	let mut v94: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v101: R<2>;
	let mut v102: u64;
	let mut v103: u64;
	let mut v107: R<1>;
	let mut v108: u64;
	let mut v109: u32;
	let mut v110: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v125: R<1>;
	let mut v126: u64;
	let mut v127: u64;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: u64;
	let mut v133: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(73728);
	ic086693179f2f1dc(cx, fp.wrapping_add(56832), v5, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7936), 176);
	v53 = (l64(v52)[first(&v5) & 15] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = if762121b01fc084b(cx, fp.wrapping_add(56832), v5, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = id2ad57e00e046617(cx, fp.wrapping_add(56832), v5, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v46) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v76 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v77 = (v76 != 0u32);
			if v77 {
				v84 = v77;
				break 'b5;
			} else {
				v81 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v82 = (v81 != 0u32);
				v84 = v82;
				break 'b5;
			}
		}
		if v84 {
			return ;
		} else {
			v89 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(16u32) as u32), a28);
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v5, v96);
			v98 = bic_r(v5, v97);
			v99 = any(&v98);
			if v99 {
				v101 = fla((fp as u64).wrapping_add(19968), 216);
				v102 = (fp as u64).wrapping_add(19968);
				v103 = (fp as u64).wrapping_add(76800);
				i0ee279d87f083a91(cx, fp.wrapping_add(56832), v98, v48, v63, v66, true, v102.wrapping_sub(v103));
				v107 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v108 = v63.wrapping_add(4u64);
				v109 = (((v108 as u64)) as *const u32).read_unaligned();
				v110 = icf4e1a1928d3c175(cx, fp.wrapping_add(56832), v98, v48, v109);
				v111 = (fp as u64).wrapping_add(33792);
				v112 = (fp as u64).wrapping_add(59904);
				i861da499a9c61209(cx, fp.wrapping_add(56832), v98, v110, v107, v111.wrapping_sub(v112));
				v115 = (((v108 as u64)) as *const u32).read_unaligned();
				v116 = icf4e1a1928d3c175(cx, fp.wrapping_add(56832), v98, v48, v115);
				v118 = (((v63.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v119 = icf4e1a1928d3c175(cx, fp.wrapping_add(56832), v98, v48, v118);
				v120 = fla((fp as u64).wrapping_add(33792), 64);
				v121 = fla((fp as u64).wrapping_add(56832), 64);
				cpyb((fp as u64).wrapping_add(56832), (fp as u64).wrapping_add(33792), &v98, 64);
				v123 = ld_u64(((fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
				v125 = lda_u32_o(add64(v123, splat64(4u64 as u64)), v98);
				v126 = (fp as u64).wrapping_add(38144);
				v127 = (fp as u64).wrapping_add(70656);
				i9a6f2a680ac4f9e6(cx, fp.wrapping_add(56832), v98, splat64(v119 as u64), v101, v125, v126.wrapping_sub(v127));
				v130 = fla((fp as u64).wrapping_add(38144), 104);
				v131 = fla((fp as u64).wrapping_add(44800), 360);
				v132 = (fp as u64).wrapping_add(44800);
				v133 = (fp as u64).wrapping_add(89088);
				ic7ed1b0f3f7332f7(cx, fp.wrapping_add(56832), v98, v101, v120, splat64(v116 as u64), v130, v132.wrapping_sub(v133));
				i7947b77077f27f2e(cx, fp.wrapping_add(56832), v98, v131, v89);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `clif_tape_parent`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6bfb253857db3dec(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v3: R<1>;
	let mut v16: u32;
	let mut v19: u32;
	let mut v26: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v28: u64;
	let mut v33: u64;
	let mut v30: u64;
	let mut v31: bool;
	let mut v34: u32;
	'b3: {
		v3 = k;
		v16 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v16 == 17u32)) {
			v19 = i8763e36e954e6176(cx, fp.wrapping_add(1536), v3, a0, a1, a2, a3);
			v26 = v19;
			break 'b3;
		} else {
			'b7: {
				v21 = ia80a8b49d7af41c2(cx, fp.wrapping_add(3584), v3, a0, a1, a2, a3);
				v22 = 1u64.wrapping_shl(32u64 as u32);
				if ((((v21 & v22)) != 0u64)) {
					v28 = v21;
					'l6: loop {
						v30 = ia80a8b49d7af41c2(cx, fp.wrapping_add(3584), v3, a0, a1, a2, ((v28 as u32)));
						v31 = any(&v3);
						if v31 {
							if ((((v30 & v22)) != 0u64)) {
								v28 = v30;
								continue 'l6;
							} else {
								v33 = v30;
								break 'b7;
							}
						} else {
							v33 = v30;
							break 'b7;
						}
					}
				} else {
					v33 = v21;
					break 'b7;
				}
			}
			v34 = (v33 as u32);
			v26 = v34;
			break 'b3;
		}
	}
	return v26;
}

/// `clif_rows_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c22c444e36d5329(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v35: R<1>;
	let mut v33: R<1>;
	'b3: {
		v1 = k;
		v9 = (l64(a0)[first(&v1) & 15] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = any(&v12);
		if v13 {
			v18 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
			v19 = add_r(a1, splat(24u32 as u32));
			v22 = lda_u32_o(add64(a0, cat_w(v19, R([vdupq_n_u32(0); 1]))), v1);
			v24 = v22;
			v26 = and_r(v19, splat(((18446744073709551608u64 as u32)) as u32));
			v28 = add_r(v26, mul_r(v24, splat(8u32 as u32)));
			v31 = i24ad1c17121a8165(cx, fp.wrapping_add(3072), v1, a0, add_r(v28, splat(a3.wrapping_mul(776u32) as u32)), v18, a2);
			v35 = v31;
			break 'b3;
		} else {
			v33 = i32fb441d4a3564f3(cx, fp.wrapping_add(0), v1, v9, a1, a2, a3);
			v35 = v33;
			break 'b3;
		}
	}
	return v35;
}

/// `anti_rows_anti`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c303e90fc4d5859(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(272);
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
	i43039af9dbfe0d9a(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `order_passes_more`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c5358406f96f915(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> bool {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v1: R<1>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: u64;
	let mut v23: u64;
	let mut v24: u32;
	let mut v38: bool;
	let mut v28: u32;
	let mut v32: u64;
	let mut v33: u32;
	let mut v36: bool;
	'b3: {
		v1 = k;
		v11 = (fp as u64).wrapping_add(12032);
		v12 = (fp as u64).wrapping_add(31744);
		ie69160b75187ce92(cx, fp.wrapping_add(17408), v1, a0, a1, a2, v11.wrapping_sub(v12));
		v16 = (((v11.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
		v18 = (((v11.wrapping_add(128u64) as u64)) as *const u32).read_unaligned();
		v20 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v21 = icf4e1a1928d3c175(cx, fp.wrapping_add(17408), v1, a0, v20);
		v23 = v21.wrapping_add(((v18 as u64)));
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((v24 >= v16)) {
			v38 = false;
			break 'b3;
		} else {
			v28 = 16u32.wrapping_mul(v24);
			(((v23 as u64)) as *mut u32).write_unaligned(v28);
			v32 = v21.wrapping_add(((v18.wrapping_add(4u32) as u64)));
			v33 = (((v32 as u64)) as *const u32).read_unaligned();
			(((v32 as u64)) as *mut u32).write_unaligned(((v33 ^ 1u32)));
			v36 = (v28 < v16);
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `order_open`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c541ad596b3fe53(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<1>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i1861d9a00f6d5881(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `phase_bloom_open`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c8c34142440ba71(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: R<2>, a3: u64) {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: u32;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v62: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v71: R<2>;
	let mut v77: u32;
	v0 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v17 = add64(a0, splat64(184u64 as u64));
	v18 = lda_u64(v17, v0);
	v19 = i6cad8e42b8aaccad(cx, fp.wrapping_add(18432), v0, v18);
	(v21, v22, v23) = (v0, 0u32, v7);
	'l1: loop {
		v24 = any(&v21);
		if v24 {
			v27 = clt_r(splat(v22 as u32), v19);
			v28 = and_r(v21, v27);
			v29 = any(&v28);
			if v29 {
				v33 = lda_u32(add64(a2, splat64(24u64 as u64)), v28);
				v36 = R([{ let r = 0usize; vshlq_u32(add_r(mul_r(v33, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6)) }]);
				(v39, v40) = (v28, splat(1u32 as u32));
				'l6: loop {
					'b11: {
						v41 = any(&v39);
						if v41 {
							v56 = clt_r(v40, v36);
							v57 = and_r(v39, v56);
							v58 = any(&v57);
							if v58 {
								v62 = bsl_r(v57, mul_r(v40, splat(2u32 as u32)), v40);
								(v39, v40) = (v57, v62);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					'b14: {
						v43 = i34451a7278878ad4(cx, fp.wrapping_add(18432), v28, a3, 1u32, 64u32, 64u32);
						v45 = i2f225670a87e8256(cx, fp.wrapping_add(18432), v28, a3, 1u32, mul_r(splat(8u32 as u32), v40), 64u32);
						v46 = ceq_r(v43, splat(4294967295u32 as u32));
						v49 = orr_r(v46, ceq_r(v45, splat(4294967295u32 as u32)));
						v50 = and_r(v28, v49);
						v51 = orr_r(v23, v50);
						v52 = bic_r(v28, v51);
						v53 = any(&v52);
						if v53 {
							i4bd09bf1fd30154d(cx, fp.wrapping_add(18432), v52, a1, v43, v45, v40, 8u32);
							v66 = lda_u64(v17, v52);
							v67 = ia8a7e118733e2133(cx, fp.wrapping_add(18432), v52, v66, splat(v22 as u32));
							v69 = add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v67));
							v71 = add64(splat64(a1 as u64), cat_w(v69, R([vdupq_n_u32(0); 1])));
							{ let i = words1(v69); stj_u64(v52, cat_w(v43, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							break 'b14;
						} else {
							break 'b14;
						}
					}
					if v53 {
						v77 = v22.wrapping_add(1u32);
						(v21, v22, v23) = (v52, v77, v51);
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

/// `semi_change_semi_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c8f48187c78f2a8(cx: Cx) {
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
	i90adb3b515cfe0bc(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `blooms_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6cad8e42b8aaccad(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v18: R<1>;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v14: u32;
	let mut v16: R<1>;
	let mut v21: bool;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v44: u32;
	'b4: {
		v1 = k;
		v7 = (l64(a0)[first(&v1) & 15] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v1, v9);
		v11 = any(&v10);
		if v11 {
			(v18, v19, v20) = (v1, 0u32, splat(0u32 as u32));
			'l3: loop {
				v21 = any(&v18);
				if v21 {
					v24 = lda_u32(add64(a0, splat64(24u64 as u64)), v18);
					v26 = clt_r(splat(v19 as u32), v24);
					v27 = and_r(v18, v26);
					v28 = any(&v27);
					if v28 {
						v35 = lda_u32(add64(a0, splat64(((64u32.wrapping_add(v19.wrapping_mul(16u32)) as u64)) as u64)), v27);
						v37 = ceq_r(v35, splat(16u32 as u32));
						v38 = bic_r(v27, v37);
						v41 = bsl_r(v27, add_r(v20, bsl_r(v38, splat(0u32 as u32), splat(1u32 as u32))), v20);
						if v28 {
							v44 = v19.wrapping_add(1u32);
							(v18, v19, v20) = (v27, v44, v41);
							continue 'l3;
						} else {
							v16 = v41;
							break 'b4;
						}
					} else {
						v16 = v20;
						break 'b4;
					}
				} else {
					v16 = v20;
					break 'b4;
				}
			}
		} else {
			v14 = i224c20f21a38bc26(cx, fp.wrapping_add(0), v1, v7);
			v16 = splat(v14 as u32);
			break 'b4;
		}
	}
	return v16;
}

/// `bloom_x`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6cdfc8d571aca20d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v8: u32;
	let mut v11: u64;
	let mut v12: u32;
	let mut v15: R<1>;
	let mut v16: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v24: u32;
	let mut v25: bool;
	let mut v29: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u32;
	let mut v52: u32;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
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

/// `house_hash_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6d25a6fc0119ac0a(cx: Cx) {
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
	i5da89c84b2713793(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `k0_own`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6d30feef41b49391(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	v0 = k;
	v7 = (fp as u64).wrapping_add(2048);
	core::ptr::write_bytes((v7 as u64) as *mut u8, 0, 16);
	(((v7 as u64)) as *mut u32).write_unaligned(0u32);
	v10 = (fp as u64).wrapping_add(2052);
	(((v10 as u64)) as *mut u32).write_unaligned(0u32);
	v12 = (fp as u64).wrapping_add(2056);
	(((v12 as u64)) as *mut u32).write_unaligned(0u32);
	v14 = (fp as u64).wrapping_add(2060);
	(((v14 as u64)) as *mut u32).write_unaligned(0u32);
	v16 = iacc4f86672539c16(cx, fp.wrapping_add(3072), v0, a0, a1, 0u32, v7);
	v17 = cne_r(v16, splat(4294967295u32 as u32));
	v18 = v17;
	v19 = and_r(v0, v18);
	v20 = add_r(v16, splat(24u32 as u32));
	v23 = ldg_u32_o(base_on(&v19, 0u64.wrapping_add((a0 as u64))), ix_on(v19, v20), 1);
	v26 = and_r(v17, ceq_r(v23, splat(9u32 as u32)));
	v27 = bic_r(v0, v26);
	return bsl_r(v27, splat(4294967295u32 as u32), v16);
}

/// `rl_cell`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6d49ef0292e2b7a3(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v10: i64;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v36: R<2>;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v41: u64;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v67: u32;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v82: R<1>;
	let mut v84: R<2>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v10 = 0i64;
		v20 = if8e5b63ce8836c45(cx, fp.wrapping_add(9216), v1, a1, a2, a5);
		v22 = cne_r(v20, splat(4294967295u32 as u32));
		v23 = and_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = i4a0c317ed7bcc2bd(cx, fp.wrapping_add(9216), v23, a0, a3, a4, v20);
			(v29, v30) = (v23, v26);
			break 'b3;
		} else {
			(v29, v30) = (v9, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b8: {
		v31 = bic_r(v1, v29);
		v32 = any(&v31);
		if v32 {
			'b10: {
				if v32 {
					v38 = 0u32;
					'l9: loop {
						v39 = fla((fp as u64).wrapping_add(7168), 32);
						v41 = ((v38 as u64)).wrapping_mul(8u64);
						v42 = add64(v39, splat64(v41 as u64));
						v44 = i4db864dcd7d71a9d(cx, fp.wrapping_add(9216), v31, a0, a3, a4, 11u32.wrapping_add(v38));
						stj_u64(v31, v44, |j| (((fp as u64).wrapping_add(7168).wrapping_add((v41 as u64))).wrapping_add(j as u64 * 32)) as *mut u8);
						if v32 {
							v67 = v38.wrapping_add(1u32);
							if v32 {
								if ((v67 < 4u32)) {
									v38 = v67;
									continue 'l9;
								} else {
									break 'b10;
								}
							} else {
								break 'b10;
							}
						} else {
							break 'b10;
						}
					}
				} else {
					break 'b10;
				}
			}
			v50 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(6u32 as u32))));
			v53 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v31, v50), 1);
			v54 = fla((fp as u64).wrapping_add(7168), 32);
			v55 = fla((fp as u64).wrapping_add(8192), 12);
			v56 = i1a3687ead3f1da17(cx, fp.wrapping_add(9216), v31, splat64(a0 as u64), v53, v54, v55);
			v58 = ceq_r(v56, R([vdupq_n_u32(0); 1]));
			v59 = and_r(v31, v58);
			v60 = bsl_w(v59, splat64((0i64 as i64) as u64), v30);
			v61 = orr_r(v29, v59);
			v62 = bic_r(v31, v61);
			v63 = any(&v62);
			if v63 {
				v75 = ld_u32(((fp as u64).wrapping_add(8192)) as *const u8, iota(0), 12);
				v76 = i67af165203c5a94a(cx, fp.wrapping_add(9216), v62, a0, v75);
				v77 = fla((fp as u64).wrapping_add(8196), 12);
				v78 = ld_u32(((fp as u64).wrapping_add(8196)) as *const u8, iota(0), 12);
				v82 = lda_u32_o(add64(v76, cat_w(add_r(v78, splat(324u32 as u32)), R([vdupq_n_u32(0); 1]))), v62);
				v84 = bsl_w(v62, cat_w(v82, R([vdupq_n_u32(0); 1])), v60);
				v36 = v84;
				break 'b8;
			} else {
				v36 = v60;
				break 'b8;
			}
		} else {
			v36 = v30;
			break 'b8;
		}
	}
	return v36;
}

/// `merge_encplan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6d9ada23a79995e0(cx: Cx) {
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
	i68d8d3898184a629(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `runs_first`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6d9f54f1c1904298(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v25: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v35: R<1>;
	let mut v33: R<1>;
	'b3: {
		v2 = k;
		v8 = (l64(a0)[first(&v2) & 15] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v2, v10);
		v12 = any(&v11);
		if v12 {
			v15 = lda_u64(add64(a0, splat64(616u64 as u64)), v2);
			v17 = add64(a0, v15);
			v19 = lda_u64(add64(a0, splat64(608u64 as u64)), v2);
			v25 = lda_u32_o(add64(a0, add64(v19, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v2);
			v29 = { let mut b = bits(&v2); let mut o = [0; 16]; if b != 0 { let a = l64(add64(v17, mul64(cat_w(v25, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
			v31 = ceq_r(v29, add_r(a1, splat(1u32 as u32)));
			v35 = v31;
			break 'b3;
		} else {
			v33 = i70f5c22e8083a243(cx, fp.wrapping_add(0), v2, v8, a1);
			v35 = v33;
			break 'b3;
		}
	}
	return v35;
}

/// `replaced_one`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6dd226160abd0667(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64, a3: R<1>, a4: u32, a5: u32, a6: u64, a7: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: u64;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: R<1>;
	let mut v142: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: u64;
	let mut v64: u64;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: u64;
	let mut v182: u64;
	let mut v186: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v76: R<1>;
	let mut v150: R<1>;
	let mut v193: bool;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v152: u32;
	let mut v157: u64;
	let mut v158: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v96: R<1>;
	let mut v153: R<2>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v102: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v171: u32;
	let mut v215: R<1>;
	let mut v104: R<1>;
	let mut v139: R<1>;
	let mut v221: R<2>;
	let mut v222: u64;
	let mut v226: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v106: R<1>;
	let mut v107: u32;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v117: u64;
	let mut v118: R<1>;
	let mut v235: bool;
	let mut v309: u32;
	let mut v299: u64;
	let mut v300: u64;
	let mut v303: R<2>;
	let mut v304: u64;
	let mut v307: u32;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v229: R<1>;
	let mut v131: u32;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v252: R<1>;
	let mut v311: u32;
	let mut v312: R<1>;
	let mut v258: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v378: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v260: R<1>;
	let mut v295: R<1>;
	let mut v380: u32;
	let mut v385: R<1>;
	let mut v387: u64;
	let mut v388: R<1>;
	let mut v326: R<1>;
	let mut v262: R<1>;
	let mut v263: u32;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v273: u64;
	let mut v274: R<1>;
	let mut v381: R<1>;
	let mut v382: R<2>;
	let mut v330: R<1>;
	let mut v264: R<1>;
	let mut v265: R<2>;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v401: u32;
	let mut v332: R<1>;
	let mut v367: u32;
	let mut v287: u32;
	let mut v334: R<1>;
	let mut v335: u32;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v345: u64;
	let mut v346: R<1>;
	let mut v336: R<1>;
	let mut v337: R<2>;
	let mut v339: R<1>;
	let mut v340: bool;
	let mut v359: u32;
	'b5: {
		v2 = k;
		v19 = a2.wrapping_add(600u64);
		v20 = (((v19 as u64)) as *const u64).read_unaligned();
		v21 = mul_r(splat(4u32 as u32), a3);
		v22 = cat_w(v21, R([vdupq_n_u32(0); 1]));
		v26 = ld_u32((0u64.wrapping_add((v20 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v2, v21), 1);
		v28 = ceq_r(v26, splat((0i64 as i32) as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			'b8: {
				v33 = (((v19 as u64)) as *const u64).read_unaligned();
				v37 = ld_u32((0u64.wrapping_add((v33 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v30, v21), 1);
				v39 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v37.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
				v40 = and_r(v30, v39);
				v41 = any(&v40);
				if v41 {
					'b9: {
						if ((a1 == 4294967295u32)) {
							break 'b9;
						} else {
							if ((a5 == 0u32)) {
								break 'b9;
							} else {
								if v41 {
									v61 = fla((fp as u64).wrapping_add(7680), 368);
									v62 = fla((fp as u64).wrapping_add(19456), 368);
									v63 = (fp as u64).wrapping_add(19456);
									v64 = (fp as u64).wrapping_add(62976);
									i10a8f2cceb55d52d(cx, fp.wrapping_add(44032), v40, a0, a1, a2, a3, a5, v63.wrapping_sub(v64));
									cpyb((fp as u64).wrapping_add(7680), (fp as u64).wrapping_add(19456), &v40, 368);
									v68 = ic972d4fdf4d330e0(cx, fp.wrapping_add(44032), v40, v61);
									(v71, v72, v73) = (v40, v68, splat(0u32 as u32));
									'l18: loop {
										'b31: {
											v74 = any(&v71);
											if v74 {
												v82 = cne_r(v72, splat(4294967295u32 as u32));
												v83 = and_r(v71, v82);
												v84 = any(&v83);
												if v84 {
													'b45: {
														v87 = i4ebc815e1fdcac2e(cx, fp.wrapping_add(44032), v83, a0, a1, v72, a2, a3, a5);
														v88 = v87;
														v89 = and_r(v83, v88);
														v90 = any(&v89);
														if v90 {
															'b54: {
																if ((a6 != 0u64)) {
																	'b63: {
																		if v90 {
																			if ((0u32 < a4)) {
																				(v106, v107) = (v89, 0u32);
																				'l69: loop {
																					v108 = add_r(a7, v73);
																					v109 = i4a0c317ed7bcc2bd(cx, fp.wrapping_add(44032), v106, a0, splat(a1 as u32), v72, splat(v107 as u32));
																					ie240f68871c3129d(cx, fp.wrapping_add(44032), v106, a6, v108, v107, v109);
																					v111 = bic_r(v106, v29);
																					v112 = any(&v111);
																					if v112 {
																						v131 = v107.wrapping_add(1u32);
																						if v112 {
																							if ((v131 < a4)) {
																								(v106, v107) = (v111, v131);
																								continue 'l69;
																							} else {
																								break 'b63;
																							}
																						} else {
																							break 'b63;
																						}
																					} else {
																						break 'b63;
																					}
																				}
																			} else {
																				break 'b63;
																			}
																		} else {
																			break 'b63;
																		}
																	}
																	v114 = bic_r(v89, v29);
																	v115 = add_r(a7, v73);
																	v117 = (((base_on(&v114, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v118 = mul_r(splat(4u32 as u32), v115);
																	{ let i = words1(v118); stj_u32(v114, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v117 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	i0d70682d4eb91e0a(cx, fp.wrapping_add(45568), v114, a6, v115, (-1i64 as i32));
																	v102 = v114;
																	break 'b54;
																} else {
																	v102 = v89;
																	break 'b54;
																}
															}
															v104 = bsl_r(v102, add_r(v73, splat(1u32 as u32)), v73);
															v96 = v104;
															break 'b45;
														} else {
															v96 = v73;
															break 'b45;
														}
													}
													v97 = bic_r(v83, v29);
													v98 = any(&v97);
													if v98 {
														v139 = ic972d4fdf4d330e0(cx, fp.wrapping_add(44032), v97, v61);
														(v71, v72, v73) = (v97, v139, v96);
														continue 'l18;
													} else {
														v76 = v96;
														break 'b31;
													}
												} else {
													v76 = v73;
													break 'b31;
												}
											} else {
												v76 = v73;
												break 'b31;
											}
										}
										v77 = bic_r(v40, v29);
										v78 = bsl_r(v77, v76, splat(0u32 as u32));
										v79 = orr_r(v29, v77);
										(v49, v50) = (v79, v78);
										break 'b8;
									}
								} else {
									(v49, v50) = (v29, splat(0u32 as u32));
									break 'b8;
								}
							}
						}
					}
					v54 = orr_r(v29, v40);
					(v49, v50) = (v54, splat(0u32 as u32));
					break 'b8;
				} else {
					(v49, v50) = (v29, splat(0u32 as u32));
					break 'b8;
				}
			}
			v51 = bic_r(v30, v49);
			v52 = any(&v51);
			if v52 {
				v142 = (a1 == 4294967295u32);
				if v142 {
					'b27: {
						if ((a6 != 0u64)) {
							'b34: {
								if v52 {
									if ((0u32 < a4)) {
										v152 = 0u32;
										'l39: loop {
											v153 = ifd25853bdc49a619(cx, fp.wrapping_add(44032), v51, a2, a3, v152);
											ie240f68871c3129d(cx, fp.wrapping_add(44032), v51, a6, a7, v152, v153);
											if v52 {
												v171 = v152.wrapping_add(1u32);
												if v52 {
													if ((v171 < a4)) {
														v152 = v171;
														continue 'l39;
													} else {
														break 'b34;
													}
												} else {
													break 'b34;
												}
											} else {
												break 'b34;
											}
										}
									} else {
										break 'b34;
									}
								} else {
									break 'b34;
								}
							}
							v157 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v158 = mul_r(splat(4u32 as u32), a7);
							stg_u32_o((0u64.wrapping_add((v157 as u64)).wrapping_add((a6 as u64))) as *mut u8, v158, 1, v51, splat((1i64 as i32) as u32));
							i0d70682d4eb91e0a(cx, fp.wrapping_add(45568), v51, a6, a7, (1i64 as i32));
							break 'b27;
						} else {
							break 'b27;
						}
					}
					v150 = bsl_r(v51, splat(1u32 as u32), v50);
					v44 = v150;
					break 'b5;
				} else {
					if v52 {
						v179 = fla((fp as u64).wrapping_add(7424), 368);
						v180 = fla((fp as u64).wrapping_add(19200), 368);
						v181 = (fp as u64).wrapping_add(19200);
						v182 = (fp as u64).wrapping_add(62976);
						i10a8f2cceb55d52d(cx, fp.wrapping_add(44032), v51, a0, a1, a2, a3, a5, v181.wrapping_sub(v182));
						cpyb((fp as u64).wrapping_add(7424), (fp as u64).wrapping_add(19200), &v51, 368);
						v186 = ic972d4fdf4d330e0(cx, fp.wrapping_add(44032), v51, v179);
						(v189, v190, v191, v192) = (v51, v186, v50, v49);
						'l28: loop {
							'b42: {
								v193 = any(&v189);
								if v193 {
									v201 = cne_r(v190, splat(4294967295u32 as u32));
									v202 = and_r(v189, v201);
									v203 = any(&v202);
									if v203 {
										v206 = i4ebc815e1fdcac2e(cx, fp.wrapping_add(44032), v202, a0, a1, v190, a2, a3, a4);
										v207 = v206;
										v208 = and_r(v202, v207);
										v209 = bsl_r(v208, splat(0u32 as u32), v191);
										v210 = orr_r(v192, v208);
										v211 = bic_r(v202, v210);
										v212 = any(&v211);
										if v212 {
											v215 = ic972d4fdf4d330e0(cx, fp.wrapping_add(44032), v211, v179);
											(v189, v190, v191, v192) = (v211, v215, v209, v210);
											continue 'l28;
										} else {
											(v195, v196) = (v210, v209);
											break 'b42;
										}
									} else {
										(v195, v196) = (v192, v191);
										break 'b42;
									}
								} else {
									(v195, v196) = (v192, v191);
									break 'b42;
								}
							}
							v197 = bic_r(v51, v195);
							v198 = any(&v197);
							if v198 {
								'b77: {
									if ((a5 > 0u32)) {
										v221 = fla((fp as u64).wrapping_add(31232), 368);
										v222 = (fp as u64).wrapping_add(31232);
										i10a8f2cceb55d52d(cx, fp.wrapping_add(44032), v197, a0, a1, a2, a3, a5, v222.wrapping_sub(v182));
										cpyb((fp as u64).wrapping_add(7424), (fp as u64).wrapping_add(31232), &v197, 368);
										v226 = ic972d4fdf4d330e0(cx, fp.wrapping_add(44032), v197, v179);
										(v232, v233, v234) = (v197, v226, splat(0u32 as u32));
										'l66: loop {
											v235 = any(&v232);
											if v235 {
												v238 = cne_r(v233, splat(4294967295u32 as u32));
												v239 = and_r(v232, v238);
												v240 = any(&v239);
												if v240 {
													'b92: {
														v243 = i4ebc815e1fdcac2e(cx, fp.wrapping_add(44032), v239, a0, a1, v233, a2, a3, a5);
														v244 = v243;
														v245 = and_r(v239, v244);
														v246 = any(&v245);
														if v246 {
															'b99: {
																if ((a6 != 0u64)) {
																	'b109: {
																		if v246 {
																			if ((0u32 < a4)) {
																				(v262, v263) = (v245, 0u32);
																				'l114: loop {
																					v264 = add_r(a7, v234);
																					v265 = i31ef6102826fb309(cx, fp.wrapping_add(44032), v262, a0, a1, v233, v263);
																					ie240f68871c3129d(cx, fp.wrapping_add(44032), v262, a6, v264, v263, v265);
																					v267 = bic_r(v262, v195);
																					v268 = any(&v267);
																					if v268 {
																						v287 = v263.wrapping_add(1u32);
																						if v268 {
																							if ((v287 < a4)) {
																								(v262, v263) = (v267, v287);
																								continue 'l114;
																							} else {
																								break 'b109;
																							}
																						} else {
																							break 'b109;
																						}
																					} else {
																						break 'b109;
																					}
																				}
																			} else {
																				break 'b109;
																			}
																		} else {
																			break 'b109;
																		}
																	}
																	v270 = bic_r(v245, v195);
																	v271 = add_r(a7, v234);
																	v273 = (((base_on(&v270, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v274 = mul_r(splat(4u32 as u32), v271);
																	{ let i = words1(v274); stj_u32(v270, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v273 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	i0d70682d4eb91e0a(cx, fp.wrapping_add(45568), v270, a6, v271, (-1i64 as i32));
																	v258 = v270;
																	break 'b99;
																} else {
																	v258 = v245;
																	break 'b99;
																}
															}
															v260 = bsl_r(v258, add_r(v234, splat(1u32 as u32)), v234);
															v252 = v260;
															break 'b92;
														} else {
															v252 = v234;
															break 'b92;
														}
													}
													v253 = bic_r(v239, v195);
													v254 = any(&v253);
													if v254 {
														v295 = ic972d4fdf4d330e0(cx, fp.wrapping_add(44032), v253, v179);
														(v232, v233, v234) = (v253, v295, v252);
														continue 'l66;
													} else {
														v229 = v252;
														break 'b77;
													}
												} else {
													v229 = v234;
													break 'b77;
												}
											} else {
												v229 = v234;
												break 'b77;
											}
										}
									} else {
										'b72: {
											if v142 {
												v309 = 0u32;
												break 'b72;
											} else {
												v299 = (fp as u64).wrapping_add(49920);
												v300 = (fp as u64).wrapping_add(61952);
												i5276a6ec48bf910f(cx, fp.wrapping_add(53248), v197, a0, a1, v299.wrapping_sub(v300));
												v303 = fla((fp as u64).wrapping_add(49920), 80);
												v304 = (l64(v303)[first(&v197) & 15] as u64);
												core::ptr::copy((v304 as u64) as *const u8, (v299 as u64) as *mut u8, 80);
												v307 = (((v299.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
												v309 = v307;
												break 'b72;
											}
										}
										if v198 {
											if ((0u32 < v309)) {
												(v311, v312) = (0u32, splat(0u32 as u32));
												'l96: loop {
													'b113: {
														v313 = i32dbab7bf5d7afbd(cx, fp.wrapping_add(44032), v197, a0, a1, v311);
														v314 = v313;
														v315 = and_r(v197, v314);
														v316 = any(&v315);
														if v316 {
															'b119: {
																if ((a6 != 0u64)) {
																	'b128: {
																		if v316 {
																			if ((0u32 < a4)) {
																				(v334, v335) = (v315, 0u32);
																				'l135: loop {
																					v336 = add_r(a7, v312);
																					v337 = i7c1f7f12b1eaee8b(cx, fp.wrapping_add(44032), v334, a0, a1, v311, v335);
																					ie240f68871c3129d(cx, fp.wrapping_add(44032), v334, a6, v336, v335, v337);
																					v339 = bic_r(v334, v195);
																					v340 = any(&v339);
																					if v340 {
																						v359 = v335.wrapping_add(1u32);
																						if v340 {
																							if ((v359 < a4)) {
																								(v334, v335) = (v339, v359);
																								continue 'l135;
																							} else {
																								break 'b128;
																							}
																						} else {
																							break 'b128;
																						}
																					} else {
																						break 'b128;
																					}
																				}
																			} else {
																				break 'b128;
																			}
																		} else {
																			break 'b128;
																		}
																	}
																	v342 = bic_r(v315, v195);
																	v343 = add_r(a7, v312);
																	v345 = (((base_on(&v342, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v346 = mul_r(splat(4u32 as u32), v343);
																	{ let i = words1(v346); stj_u32(v342, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v345 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	i0d70682d4eb91e0a(cx, fp.wrapping_add(45568), v342, a6, v343, (-1i64 as i32));
																	v330 = v342;
																	break 'b119;
																} else {
																	v330 = v315;
																	break 'b119;
																}
															}
															v332 = bsl_r(v330, add_r(v312, splat(1u32 as u32)), v312);
															v326 = v332;
															break 'b113;
														} else {
															v326 = v312;
															break 'b113;
														}
													}
													if v198 {
														v367 = v311.wrapping_add(1u32);
														if v198 {
															if ((v367 < v309)) {
																(v311, v312) = (v367, v326);
																continue 'l96;
															} else {
																v229 = v326;
																break 'b77;
															}
														} else {
															v229 = v326;
															break 'b77;
														}
													} else {
														v229 = v326;
														break 'b77;
													}
												}
											} else {
												v229 = splat(0u32 as u32);
												break 'b77;
											}
										} else {
											v229 = splat(0u32 as u32);
											break 'b77;
										}
									}
								}
								'b95: {
									if ((a6 != 0u64)) {
										'b104: {
											if v198 {
												if ((0u32 < a4)) {
													v380 = 0u32;
													'l110: loop {
														v381 = add_r(a7, v229);
														v382 = ifd25853bdc49a619(cx, fp.wrapping_add(44032), v197, a2, a3, v380);
														ie240f68871c3129d(cx, fp.wrapping_add(44032), v197, a6, v381, v380, v382);
														if v198 {
															v401 = v380.wrapping_add(1u32);
															if v198 {
																if ((v401 < a4)) {
																	v380 = v401;
																	continue 'l110;
																} else {
																	break 'b104;
																}
															} else {
																break 'b104;
															}
														} else {
															break 'b104;
														}
													}
												} else {
													break 'b104;
												}
											} else {
												break 'b104;
											}
										}
										v385 = add_r(a7, v229);
										v387 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v388 = mul_r(splat(4u32 as u32), v385);
										stg_u32_o((0u64.wrapping_add((v387 as u64)).wrapping_add((a6 as u64))) as *mut u8, v388, 1, v197, splat((1i64 as i32) as u32));
										i0d70682d4eb91e0a(cx, fp.wrapping_add(45568), v197, a6, v385, (1i64 as i32));
										break 'b95;
									} else {
										break 'b95;
									}
								}
								v378 = bsl_r(v197, add_r(v229, splat(1u32 as u32)), v196);
								v44 = v378;
								break 'b5;
							} else {
								v44 = v196;
								break 'b5;
							}
						}
					} else {
						v44 = v50;
						break 'b5;
					}
				}
			} else {
				v44 = v50;
				break 'b5;
			}
		} else {
			v44 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v44;
}


//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `intern_scan_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0686ce915a0d6d2c(cx: &Cx, fp: *mut u8, k: R<2>, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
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
	let mut v13: R<2>;
	let mut v57: bool;
	let mut v58: u32;
	let mut v69: u64;
	let mut v76: u32;
	let mut v78: u32;
	let mut v79: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v84: R<4>;
	let mut v85: u64;
	let mut v87: u32;
	let mut v91: u32;
	let mut v95: u64;
	let mut v98: u64;
	let mut v104: u64;
	let mut v105: u64;
	let mut v106: u64;
	let mut v107: u32;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v113: u64;
	let mut v118: u32;
	let mut v119: bool;
	let mut v133: R<2>;
	let mut v130: u32;
	let mut v131: bool;
	let mut v124: u32;
	let mut v125: bool;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v137: u32;
	let mut v146: R<2>;
	let mut v142: u32;
	let mut v144: R<2>;
	let mut v150: R<4>;
	let mut v151: R<4>;
	let mut v152: u64;
	let mut v153: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v160: u64;
	let mut v163: u64;
	let mut v165: u32;
	let mut v168: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v173: u32;
	let mut v174: u64;
	let mut v175: R<4>;
	let mut v176: R<4>;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v182: R<4>;
	let mut v183: R<2>;
	let mut v184: u64;
	let mut v185: u64;
	let mut v186: u64;
	let mut v189: R<4>;
	let mut v190: R<4>;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v199: u64;
	let mut v201: u64;
	let mut v202: u64;
	let mut v203: u32;
	let mut v207: u32;
	let mut v209: u64;
	let mut v210: u32;
	let mut v214: u32;
	let mut v216: u64;
	let mut v217: u32;
	let mut v221: u32;
	let mut v223: u64;
	let mut v224: u32;
	let mut v228: u32;
	let mut v231: u32;
	let mut v235: u64;
	let mut v239: u64;
	let mut v241: R<2>;
	let mut v242: u32;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v147: R<2>;
	let mut v247: bool;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: bool;
	let mut v256: u64;
	let mut v258: u32;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v265: R<4>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v278: R<4>;
	let mut v279: R<4>;
	let mut v280: u64;
	let mut v281: u64;
	let mut v284: R<4>;
	let mut v288: R<2>;
	let mut v290: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v645: u64;
	let mut v646: u32;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v306: R<4>;
	let mut v307: R<4>;
	let mut v310: R<4>;
	let mut v311: R<4>;
	let mut v313: R<4>;
	let mut v314: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v325: R<4>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v330: R<2>;
	let mut v333: R<4>;
	let mut v334: R<2>;
	let mut v338: R<2>;
	let mut v339: u32;
	let mut v340: R<2>;
	let mut v341: bool;
	let mut v352: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: bool;
	let mut v343: R<2>;
	let mut v360: u32;
	let mut v363: u64;
	let mut v364: u32;
	let mut v365: bool;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: bool;
	let mut v372: u32;
	let mut v374: R<2>;
	let mut v377: R<2>;
	let mut v401: R<4>;
	let mut v402: R<2>;
	let mut v405: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: bool;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: u64;
	let mut v409: u64;
	let mut v412: u64;
	let mut v416: u64;
	let mut v417: u32;
	let mut v421: u32;
	let mut v423: u64;
	let mut v424: u32;
	let mut v428: u32;
	let mut v430: u64;
	let mut v431: u32;
	let mut v435: u32;
	let mut v436: R<4>;
	let mut v437: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: R<4>;
	let mut v444: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: bool;
	let mut v382: u32;
	let mut v383: R<4>;
	let mut v384: u64;
	let mut v385: u64;
	let mut v388: R<4>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v393: R<2>;
	let mut v460: u32;
	let mut v461: u32;
	let mut v464: i32;
	let mut v465: u64;
	let mut v468: i32;
	let mut v472: u32;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: R<4>;
	let mut v476: R<4>;
	let mut v477: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v499: bool;
	let mut v485: R<2>;
	let mut v487: u32;
	let mut v488: R<4>;
	let mut v490: u32;
	let mut v493: R<2>;
	let mut v494: bool;
	let mut v398: u32;
	let mut v550: R<4>;
	let mut v551: R<4>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v554: R<2>;
	let mut v557: R<2>;
	let mut v558: R<2>;
	let mut v559: bool;
	let mut v501: R<2>;
	let mut v589: R<2>;
	let mut v590: u32;
	let mut v564: R<2>;
	let mut v565: u32;
	let mut v566: R<2>;
	let mut v503: u32;
	let mut v504: u32;
	let mut v505: u32;
	let mut v507: i32;
	let mut v508: u64;
	let mut v511: i32;
	let mut v513: i32;
	let mut v514: u32;
	let mut v515: R<2>;
	let mut v518: R<2>;
	let mut v520: R<4>;
	let mut v521: R<2>;
	let mut v527: u32;
	let mut v528: u32;
	let mut v530: i32;
	let mut v531: u64;
	let mut v534: i32;
	let mut v536: i32;
	let mut v537: u32;
	let mut v538: R<2>;
	let mut v541: R<2>;
	let mut v545: u32;
	let mut v546: R<2>;
	let mut v548: R<2>;
	let mut v597: R<2>;
	let mut v598: R<2>;
	let mut v599: bool;
	let mut v567: bool;
	let mut v601: R<4>;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v608: bool;
	let mut v611: R<2>;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v572: bool;
	let mut v614: R<4>;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v619: u32;
	let mut v620: R<2>;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v630: R<2>;
	let mut v576: R<2>;
	let mut v578: R<4>;
	let mut v579: R<2>;
	let mut v580: u32;
	let mut v631: R<2>;
	let mut v632: R<2>;
	let mut v634: R<2>;
	let mut v638: R<2>;
	let mut v641: R<4>;
	let mut v642: R<2>;
	let mut v586: u32;
	v13 = k;
	v57 = false;
	v58 = 0u32;
	v69 = 0u64;
	v76 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v78 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v79 = (((a3 as u64)) as *const u32).read_unaligned();
	v80 = (fp as u64).wrapping_add(8704);
	v81 = (fp as u64).wrapping_add(63488);
	ifda0216f638d56dc(cx, fp.wrapping_add(46592), v13, v80.wrapping_sub(v81));
	v84 = fla((fp as u64).wrapping_add(8704), 176);
	v85 = (l64(v84)[first(&v13) & 7] as u64);
	core::ptr::copy((v85 as u64) as *const u8, (v80 as u64) as *mut u8, 176);
	v87 = ic2c17aa8155b9af3(cx, fp.wrapping_add(46592), v13, a29);
	if ((v87 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v91 = ib9bd12cf59c960a7(cx, fp.wrapping_add(46592), v13, v87);
			v95 = a1.wrapping_add((((v87.wrapping_mul(v76) as u64)).wrapping_mul(4u64)));
			v98 = a2.wrapping_add(((v87.wrapping_mul(v78) as u64)));
			v104 = ((v87.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v105 = a4.wrapping_add(v104);
			v106 = a5.wrapping_add(v104);
			v107 = a29.wrapping_sub(v91);
			v109 = ceq_r(a30, splat(0u32 as u32));
			v110 = and_r(v13, v109);
			v111 = any(&v110);
			if v111 {
				'b8: {
					v113 = a27.wrapping_add(0u64);
					v118 = (((v105.wrapping_add((((0u32.wrapping_add(v79) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v119 = (v107 >= v118);
					if v119 {
						v133 = splat(if v119 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v130 = (((v106.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v131 = (v130 != 0u32);
							if v131 {
								v146 = splat(if v131 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v142 = (((v106.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v144 = bsl_r(v110, splat(if ((v142 != 0u32)) { u32::MAX } else { 0 }), splat(if v131 { u32::MAX } else { 0 }));
								v146 = v144;
								break 'b13;
							}
						}
						v147 = bsl_r(v110, v146, splat(if v119 { u32::MAX } else { 0 }));
						v133 = v147;
						break 'b8;
					}
				}
				v134 = v133;
				v135 = bic_r(v110, v134);
				v137 = (words2(bsl_r(v135, splat(0u32 as u32), splat(1u32 as u32)))[first(&v110) & 7] as u32);
				(((v113 as u64)) as *mut u32).write_unaligned(v137);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v124 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v125 = (v124 != 0u32);
		if v125 {
			return ;
		} else {
			v150 = fla((fp as u64).wrapping_add(20992), 176);
			v151 = fla((fp as u64).wrapping_add(26624), 176);
			v152 = (fp as u64).wrapping_add(26624);
			v153 = (fp as u64).wrapping_add(59392);
			id4b0adb4086bde6e(cx, fp.wrapping_add(46592), v13, v80, v95, v98, v152.wrapping_sub(v153));
			cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(26624), &v13, 176);
			v158 = (((v95.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v159 = if4efe24dd03617c6(cx, fp.wrapping_add(46592), v13, v80, v158);
			v160 = (fp as u64).wrapping_add(32256);
			core::ptr::write_bytes((v160 as u64) as *mut u8, 0, 16);
			(((v160 as u64)) as *mut u64).write_unaligned(v159);
			v163 = (fp as u64).wrapping_add(32264);
			v165 = (((v159.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			(((v163 as u64)) as *mut u32).write_unaligned(v165);
			v168 = (((v160.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
			v170 = (((v95.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v171 = if4efe24dd03617c6(cx, fp.wrapping_add(46592), v13, v80, v170);
			v173 = (((v95.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v174 = if4efe24dd03617c6(cx, fp.wrapping_add(46592), v13, v80, v173);
			v175 = fla((fp as u64).wrapping_add(21016), 176);
			v176 = ld_u64(((fp as u64).wrapping_add(21016)) as *const u8, iota(0), 176);
			v178 = lda_u32_o(add64(v176, splat64(332u64 as u64)), v13);
			v181 = ld_u32(((fp as u64).wrapping_add(20992).wrapping_add(40u64).wrapping_add(4u64)) as *const u8, iota(0), 176);
			v182 = ld_u64(((fp as u64).wrapping_add(21016)) as *const u8, iota(0), 176);
			v183 = sub_r(v178, splat(1u32 as u32));
			v184 = (((fp as u64).wrapping_add(21016).wrapping_add(first(&v13) as u64 * 176)) as *const u64).read_unaligned();
			v185 = (fp as u64).wrapping_add(34304);
			v186 = (fp as u64).wrapping_add(49152);
			i1d88c416057e27ff(cx, fp.wrapping_add(46592), v13, v184, v183, v185.wrapping_sub(v186));
			v189 = fla((fp as u64).wrapping_add(34304), 24);
			v190 = i00739841f17372bf(cx, fp.wrapping_add(46592), v13, v189);
			v191 = ia371aa6119aee298(cx, fp.wrapping_add(46592), v13, splat64(v160 as u64), v189, v190);
			v193 = ceq_r(v191, splat(4294967295u32 as u32));
			v194 = bic_r(v13, v193);
			v195 = bsl_r(v194, splat(0u32 as u32), v178);
			v196 = add_r(v195, splat(2u32 as u32));
			v198 = add_r(v196, mul_r(splat(2u32 as u32), v181));
			v199 = (fp as u64).wrapping_add(46592);
			core::ptr::copy((v160 as u64) as *const u8, (v199 as u64) as *mut u8, 16);
			v201 = (((v199 as u64)) as *const u64).read_unaligned();
			v202 = (fp as u64).wrapping_add(46600);
			v203 = (((v202 as u64)) as *const u32).read_unaligned();
			v207 = (((v201.wrapping_add(((v203.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
			core::ptr::copy((v160 as u64) as *const u8, (v199 as u64) as *mut u8, 16);
			v209 = (((v199 as u64)) as *const u64).read_unaligned();
			v210 = (((v202 as u64)) as *const u32).read_unaligned();
			v214 = (((v209.wrapping_add(((v210.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
			core::ptr::copy((v160 as u64) as *const u8, (v199 as u64) as *mut u8, 16);
			v216 = (((v199 as u64)) as *const u64).read_unaligned();
			v217 = (((v202 as u64)) as *const u32).read_unaligned();
			v221 = (((v216.wrapping_add(((v217.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			core::ptr::copy((v160 as u64) as *const u8, (v199 as u64) as *mut u8, 16);
			v223 = (((v199 as u64)) as *const u64).read_unaligned();
			v224 = (((v202 as u64)) as *const u32).read_unaligned();
			v228 = (((v223.wrapping_add(((v224.wrapping_add(48u32) as u64))) as u64)) as *const u32).read_unaligned();
			v231 = v228.wrapping_add(1u32).checked_div(4u32).unwrap_or(0).wrapping_mul(3u32);
			v235 = a28.wrapping_add((((2u32.wrapping_mul(a31) as u64)).wrapping_mul(4u64)));
			v239 = a28.wrapping_add((((3u32.wrapping_mul(a31) as u64)).wrapping_mul(4u64)));
			(v241, v242, v243, v244, v245, v246) = (v13, 0u32, splat(if v57 { u32::MAX } else { 0 }), splat(if v57 { u32::MAX } else { 0 }), splat(v58 as u32), splat(v58 as u32));
			'l14: loop {
				'b19: {
					v247 = any(&v241);
					if v247 {
						v251 = clt_r(splat(v242 as u32), v198);
						v252 = and_r(v241, v251);
						v253 = any(&v252);
						if v253 {
							'b24: {
								v256 = i523a397e23159335(cx, fp.wrapping_add(46592), v252, v150, v171, v195, v198, v242, v239, a30, a31, a27);
								v258 = (v256.wrapping_shr(32u64 as u32) as u32);
								v261 = clt_r(a30, splat(((v256 as u32)) as u32));
								v262 = and_r(v252, v261);
								v263 = bic_r(v252, v261);
								v265 = mul64(cat_w(a30, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v267 = ld_u32(base_on(&v262, 0u64.wrapping_add((v239 as u64))), ix_on(v262, a30), 4);
								v268 = bsl_r(v263, splat(4294967295u32 as u32), v267);
								v269 = bsl_r(v252, splat(if false { u32::MAX } else { 0 }), v243);
								v270 = bsl_r(v252, splat(if false { u32::MAX } else { 0 }), v244);
								v271 = bsl_r(v252, splat(4294967295u32 as u32), v245);
								v273 = cne_r(v268, splat(4294967295u32 as u32));
								v274 = and_r(v252, v273);
								v275 = any(&v274);
								if v275 {
									v278 = fla((fp as u64).wrapping_add(38656), 32);
									v279 = fla((fp as u64).wrapping_add(39680), 32);
									v280 = (fp as u64).wrapping_add(39680);
									v281 = (fp as u64).wrapping_add(54272);
									icdab99a71bc1d608(cx, fp.wrapping_add(46592), v274, v150, v171, v174, v195, v268, v280.wrapping_sub(v281));
									v284 = add64(v278, splat64(0u64 as u64));
									cpy(at((fp as u64).wrapping_add(38656).wrapping_add(0u64), iota(0), 32), at((fp as u64).wrapping_add(39680).wrapping_add(0u64), iota(0), 32), &v274, 24);
									v288 = cne_r(ld_u8(((fp as u64).wrapping_add(39680).wrapping_add(24u64)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 2]));
									v290 = cne_r(ld_u8(((fp as u64).wrapping_add(39680).wrapping_add(25u64)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 2]));
									v292 = ld_u32(((fp as u64).wrapping_add(39680).wrapping_add(28u64)) as *const u8, iota(0), 32);
									v293 = bsl_r(v274, v288, v269);
									v294 = bsl_r(v274, v290, v270);
									v295 = bsl_r(v274, v292, v271);
									(v298, v299, v300) = (v293, v294, v295);
									break 'b24;
								} else {
									(v298, v299, v300) = (v269, v270, v271);
									break 'b24;
								}
							}
							'b27: {
								v301 = v298;
								v302 = and_r(v252, v301);
								v303 = bic_r(v252, v301);
								v304 = any(&v302);
								if v304 {
									v306 = fla((fp as u64).wrapping_add(38656), 32);
									v307 = i00739841f17372bf(cx, fp.wrapping_add(46592), v302, v306);
									v310 = v307;
									break 'b27;
								} else {
									v310 = splat64(v69 as u64);
									break 'b27;
								}
							}
							'b30: {
								v311 = bsl_w(v303, splat64(0u64 as u64), v310);
								if v304 {
									v313 = fla((fp as u64).wrapping_add(38656), 32);
									v314 = ia371aa6119aee298(cx, fp.wrapping_add(46592), v302, splat64(v160 as u64), v313, v311);
									v317 = v314;
									break 'b30;
								} else {
									v317 = splat(v58 as u32);
									break 'b30;
								}
							}
							v318 = bsl_r(v303, splat(4294967295u32 as u32), v317);
							v319 = and_r(v298, v299);
							v320 = ceq_r(v318, splat(4294967295u32 as u32));
							v321 = and_r(v319, v320);
							v322 = mul_r(splat(2u32 as u32), a30);
							v325 = add64(splat64(a28 as u64), mul64(cat_w(v322, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
							v326 = v321;
							v327 = bic_r(v252, v326);
							{ let i = words2(v322); stj_u32(v252, bsl_r(v327, splat(4294967295u32 as u32), v268), |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v330 = add_r(v322, splat(1u32 as u32));
							v333 = add64(splat64(a28 as u64), mul64(cat_w(v330, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
							v334 = lo::<2, 4>(v311);
							{ let i = words2(v330); stj_u32(v252, v334, |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							(v338, v339, v340) = (v252, 0u32, splat(4294967295u32 as u32));
							'l31: loop {
								'b36: {
									v341 = any(&v338);
									if v341 {
										v352 = and_r(v321, clt_r(splat(v339 as u32), a30));
										v355 = and_r(v352, ceq_r(v340, splat(4294967295u32 as u32)));
										v356 = and_r(v338, v355);
										v357 = any(&v356);
										if v357 {
											'b41: {
												v360 = 2u32.wrapping_mul(v339);
												v363 = a28.wrapping_add((((v360 as u64)).wrapping_mul(4u64)));
												v364 = (((v363 as u64)) as *const u32).read_unaligned();
												v365 = (v364 != 4294967295u32);
												if v365 {
													v372 = (((a28.wrapping_add((((v360.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v374 = bsl_r(v356, ceq_r(splat(v372 as u32), v334), splat(if v365 { u32::MAX } else { 0 }));
													v377 = v374;
													break 'b41;
												} else {
													v377 = splat(if v365 { u32::MAX } else { 0 });
													break 'b41;
												}
											}
											'b47: {
												v378 = v377;
												v379 = and_r(v356, v378);
												v380 = any(&v379);
												if v380 {
													v382 = (((v363 as u64)) as *const u32).read_unaligned();
													v383 = fla((fp as u64).wrapping_add(41984), 32);
													v384 = (fp as u64).wrapping_add(41984);
													v385 = (fp as u64).wrapping_add(54272);
													icdab99a71bc1d608(cx, fp.wrapping_add(46592), v379, v150, v171, v174, v195, splat(v382 as u32), v384.wrapping_sub(v385));
													v388 = fla((fp as u64).wrapping_add(38656), 32);
													v389 = i453745db4145bb70(cx, fp.wrapping_add(46592), v379, v383, v388);
													v390 = bsl_r(v379, v389, v377);
													v393 = v390;
													break 'b47;
												} else {
													v393 = v377;
													break 'b47;
												}
											}
											v394 = v393;
											v395 = and_r(v356, v394);
											v396 = bsl_r(v395, splat(v339 as u32), v340);
											if v357 {
												v398 = v339.wrapping_add(1u32);
												(v338, v339, v340) = (v356, v398, v396);
												continue 'l31;
											} else {
												v343 = v396;
												break 'b36;
											}
										} else {
											v343 = v340;
											break 'b36;
										}
									} else {
										v343 = v340;
										break 'b36;
									}
								}
								'b42: {
									v345 = and_r(v321, ceq_r(v343, splat(4294967295u32 as u32)));
									v346 = v345;
									v347 = and_r(v252, v346);
									v348 = bic_r(v252, v346);
									v349 = any(&v347);
									if v349 {
										v401 = fla((fp as u64).wrapping_add(38656), 32);
										v402 = ic9653e61269be6d8(cx, fp.wrapping_add(46592), v347, v401);
										v405 = v402;
										break 'b42;
									} else {
										v405 = splat(v58 as u32);
										break 'b42;
									}
								}
								'b49: {
									v406 = bsl_r(v348, splat(0u32 as u32), v405);
									v407 = bsl_r(v348, splat(0u32 as u32), splat(1u32 as u32));
									v408 = (fp as u64).wrapping_add(42240);
									v409 = (fp as u64).wrapping_add(49664);
									iffac975b450d753c(cx, fp.wrapping_add(46592), v252, v407, a30, a31, a27, v408.wrapping_sub(v409));
									v412 = (fp as u64).wrapping_add(42752);
									iffac975b450d753c(cx, fp.wrapping_add(46592), v252, v406, a30, a31, a27, v412.wrapping_sub(v409));
									core::ptr::copy((v160 as u64) as *const u8, (v199 as u64) as *mut u8, 16);
									v416 = (((v199 as u64)) as *const u64).read_unaligned();
									v417 = (((v202 as u64)) as *const u32).read_unaligned();
									v421 = (((v416.wrapping_add(((v417.wrapping_add(32u32) as u64))) as u64)) as *const u32).read_unaligned();
									core::ptr::copy((v160 as u64) as *const u8, (v199 as u64) as *mut u8, 16);
									v423 = (((v199 as u64)) as *const u64).read_unaligned();
									v424 = (((v202 as u64)) as *const u32).read_unaligned();
									v428 = (((v423.wrapping_add(((v424.wrapping_add(40u32) as u64))) as u64)) as *const u32).read_unaligned();
									core::ptr::copy((v160 as u64) as *const u8, (v199 as u64) as *mut u8, 16);
									v430 = (((v199 as u64)) as *const u64).read_unaligned();
									v431 = (((v202 as u64)) as *const u32).read_unaligned();
									v435 = (((v430.wrapping_add(((v431.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
									v436 = fla((fp as u64).wrapping_add(42240), 8);
									v437 = ld_u32(((fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
									v440 = and_r(v345, clt_r(add_r(splat(v421 as u32), v437), splat(v214 as u32)));
									v441 = v440;
									v442 = and_r(v252, v441);
									v443 = fla((fp as u64).wrapping_add(42752), 8);
									v444 = ld_u32(((fp as u64).wrapping_add(42752)) as *const u8, iota(0), 8);
									v448 = and_r(v440, cle_r(add_r(add_r(splat(v428 as u32), v444), v406), splat(v221 as u32)));
									v449 = v448;
									v450 = and_r(v252, v449);
									v451 = ld_u32(((fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
									v455 = and_r(v448, clt_r(add_r(splat(v435 as u32), v451), splat(v231 as u32)));
									v456 = and_r(v252, v455);
									v457 = any(&v456);
									if v457 {
										core::ptr::copy((v160 as u64) as *const u8, (v199 as u64) as *mut u8, 16);
										v460 = (((v202 as u64)) as *const u32).read_unaligned();
										v461 = v460.wrapping_add(88u32);
										v464 = (((v461 & ((!0u32)))) as i32);
										v465 = (((v199 as u64)) as *const u64).read_unaligned();
										v468 = (((v465.wrapping_add(((v461 as u64))) as u64)) as *const i32).read_unaligned();
										v472 = ((v464.wrapping_add(v468.wrapping_mul((1i64 as i32))) as u32)).wrapping_add(v428);
										v473 = ld_u32(((fp as u64).wrapping_add(42752)) as *const u8, iota(0), 8);
										v474 = add_r(splat(v472 as u32), v473);
										v475 = fla((fp as u64).wrapping_add(44800), 4);
										v476 = fla((fp as u64).wrapping_add(38664), 32);
										v477 = ld_u32(((fp as u64).wrapping_add(38664)) as *const u8, iota(0), 32);
										stj_u32(v456, v477, |j| (((fp as u64).wrapping_add(44800)).wrapping_add(j as u64 * 4)) as *mut u8);
										(v496, v497, v498) = (v456, v246, v474);
										'l48: loop {
											'b58: {
												v499 = any(&v496);
												if v499 {
													v550 = fla((fp as u64).wrapping_add(38656), 32);
													v551 = fla((fp as u64).wrapping_add(45056), 4);
													v552 = i64ffb809ae7228db(cx, fp.wrapping_add(46592), v496, v550, v475, v551);
													v553 = bsl_r(v496, v552, v497);
													v554 = cne_r(v552, splat(0u32 as u32));
													v557 = and_r(v554, cne_r(v553, splat(4294967295u32 as u32)));
													v558 = and_r(v496, v557);
													v559 = any(&v558);
													if v559 {
														(v564, v565, v566) = (v558, 0u32, v498);
														'l60: loop {
															v567 = any(&v564);
															if v567 {
																v570 = clt_r(splat(v565 as u32), v553);
																v571 = and_r(v564, v570);
																v572 = any(&v571);
																if v572 {
																	v576 = bsl_r(v571, add_r(v566, splat(1u32 as u32)), v566);
																	v578 = add64(splat64(v168 as u64), cat_w(v566, R([vdupq_n_u32(0); 2])));
																	v579 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(45056)) as *const u32).add(4 * r))));
																	v580 = 8u32.wrapping_mul(v565);
																	{ let i = words2(v566); stj_u8(v571, and_r(R(core::array::from_fn(|r| vshlq_u32(v579.0[r], vdupq_n_s32(-(((v580 as u32) % 32) as i32))))), splat(0xff)), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	if v572 {
																		v586 = v565.wrapping_add(1u32);
																		(v564, v565, v566) = (v571, v586, v576);
																		continue 'l60;
																	} else {
																		(v496, v497, v498) = (v558, v553, v576);
																		continue 'l48;
																	}
																} else {
																	(v496, v497, v498) = (v558, v553, v566);
																	continue 'l48;
																}
															} else {
																(v496, v497, v498) = (v558, v553, v566);
																continue 'l48;
															}
														}
													} else {
														v501 = v553;
														break 'b58;
													}
												} else {
													v501 = v497;
													break 'b58;
												}
											}
											core::ptr::copy((v160 as u64) as *const u8, (v199 as u64) as *mut u8, 16);
											v503 = (((v202 as u64)) as *const u32).read_unaligned();
											v504 = v503.wrapping_add(64u32);
											v505 = (!7u32);
											v507 = (((v504 & v505)) as i32);
											v508 = (((v199 as u64)) as *const u64).read_unaligned();
											v511 = (((v508.wrapping_add(((v504 as u64))) as u64)) as *const i32).read_unaligned();
											v513 = v507.wrapping_add(v511.wrapping_mul((8i64 as i32)));
											v514 = (v513 as u32);
											v515 = ld_u32(((fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
											v518 = add_r(splat(v514 as u32), mul_r(splat(8u32 as u32), add_r(splat(v421 as u32), v515)));
											v520 = add64(splat64(v168 as u64), cat_w(v518, R([vdupq_n_u32(0); 2])));
											v521 = ld_u32(((fp as u64).wrapping_add(42752)) as *const u8, iota(0), 8);
											{ let i = words2(v518); stj_u64(v456, cat_w(add_r(add_r(splat(v428 as u32), v521), v406), R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											core::ptr::copy((v160 as u64) as *const u8, (v199 as u64) as *mut u8, 16);
											v527 = (((v202 as u64)) as *const u32).read_unaligned();
											v528 = v527.wrapping_add(72u32);
											v530 = (((v528 & v505)) as i32);
											v531 = (((v199 as u64)) as *const u64).read_unaligned();
											v534 = (((v531.wrapping_add(((v528 as u64))) as u64)) as *const i32).read_unaligned();
											v536 = v530.wrapping_add(v534.wrapping_mul((8i64 as i32)));
											v537 = (v536 as u32);
											v538 = ld_u32(((fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
											v541 = add_r(splat(v537 as u32), mul_r(splat(8u32 as u32), add_r(splat(v421 as u32), v538)));
											{ let i = words2(v541); stj_u64(v456, v311, |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v545 = v207.wrapping_add(v421);
											v546 = ld_u32(((fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
											v548 = bsl_r(v456, add_r(splat(v545 as u32), v546), splat(4294967295u32 as u32));
											(v481, v482) = (v548, v501);
											break 'b49;
										}
									} else {
										(v481, v482) = (splat(4294967295u32 as u32), v246);
										break 'b49;
									}
								}
								'b59: {
									{ let i = words2(a30); stj_u32(v252, v481, |j| ((0u64.wrapping_add((v235 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v485 = bic_r(v252, v455);
									v487 = i5c9a47e6c6b75ac0(cx, fp.wrapping_add(46592), v252, bsl_r(v485, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
									v488 = fla((fp as u64).wrapping_add(44800), 4);
									v490 = i5c9a47e6c6b75ac0(cx, fp.wrapping_add(46592), v252, bsl_r(v485, splat(0u32 as u32), v406), a30, a31, a27);
									stj_u32(v252, splat(v490 as u32), |j| (((fp as u64).wrapping_add(44800)).wrapping_add(j as u64 * 4)) as *mut u8);
									v493 = and_r(v252, v109);
									v494 = any(&v493);
									if v494 {
										v589 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(44800)) as *const u32).add(4 * r))));
										v590 = (((fp as u64).wrapping_add(44800).wrapping_add(first(&v493) as u64 * 4)) as *const u32).read_unaligned();
										i495cd5251bf063f1(cx, fp.wrapping_add(46592), v493, v160, v207, v421, v487, v435, v428, v590);
										break 'b59;
									} else {
										break 'b59;
									}
								}
								'b67: {
									v597 = and_r(v298, cne_r(v300, splat(4294967295u32 as u32)));
									v598 = and_r(v252, v597);
									v599 = any(&v598);
									if v599 {
										'b70: {
											v601 = fla((fp as u64).wrapping_add(45056), 4);
											stj_u32(v598, v318, |j| (((fp as u64).wrapping_add(45056)).wrapping_add(j as u64 * 4)) as *mut u8);
											v605 = and_r(ceq_r(v299, R([vdupq_n_u32(0); 2])), v320);
											v606 = and_r(v598, v605);
											v607 = bic_r(v598, v605);
											v608 = any(&v606);
											if v608 {
												v614 = fla((fp as u64).wrapping_add(38656), 32);
												v615 = ia371aa6119aee298(cx, fp.wrapping_add(46592), v606, splat64(v160 as u64), v614, v311);
												v616 = cne_r(v615, splat(4294967295u32 as u32));
												v617 = v616;
												v618 = and_r(v606, v617);
												v619 = v207.wrapping_add(v421);
												v620 = ld_u32(((fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
												v624 = and_r(v616, clt_r(v615, add_r(splat(v619 as u32), v620)));
												v625 = bic_r(v606, v624);
												stj_u32(v606, bsl_r(v625, splat(0u32 as u32), v615), |j| (((fp as u64).wrapping_add(45056)).wrapping_add(j as u64 * 4)) as *mut u8);
												v630 = v615;
												break 'b70;
											} else {
												v630 = v482;
												break 'b70;
											}
										}
										v631 = and_r(v607, v346);
										v632 = bic_r(v607, v346);
										stj_u32(v631, v481, |j| (((fp as u64).wrapping_add(45056)).wrapping_add(j as u64 * 4)) as *mut u8);
										v634 = and_r(v632, v326);
										v638 = ld_u32(base_on(&v634, 0u64.wrapping_add((v235 as u64))), ix_on(v634, v343), 4);
										stj_u32(v634, v638, |j| (((fp as u64).wrapping_add(45056)).wrapping_add(j as u64 * 4)) as *mut u8);
										v641 = add64(splat64(v171 as u64), cat_w(v300, R([vdupq_n_u32(0); 2])));
										v642 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(45056)) as *const u32).add(4 * r))));
										{ let i = words2(v300); stj_u32(v598, v642, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v611 = v630;
										break 'b67;
									} else {
										v611 = v482;
										break 'b67;
									}
								}
								(v241, v242, v243, v244, v245, v246) = (v252, v258, v298, v299, v300, v611);
								continue 'l14;
							}
						} else {
							break 'b19;
						}
					} else {
						break 'b19;
					}
				}
				if v111 {
					v645 = v106.wrapping_add(380u64);
					v646 = (((fp as u64).wrapping_add(20992).wrapping_add(40u64).wrapping_add(4u64).wrapping_add(first(&v110) as u64 * 176)) as *const u32).read_unaligned();
					(((v645 as u64)) as *mut u32).write_unaligned(8u32.wrapping_add(8u32.wrapping_mul(v646)));
					return ;
				} else {
					return ;
				}
			}
		}
	}
}

/// `merge_stats_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i06c2b497cbe78c79(cx: &Cx, fp: *mut u8, k: R<2>, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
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
	let mut v7: R<2>;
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
	let mut v80: u32;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v106: R<2>;
	let mut v103: u32;
	let mut v104: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: u32;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v123: R<4>;
	let mut v124: u64;
	let mut v125: u64;
	let mut v129: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u64;
	let mut v134: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: R<4>;
	let mut v143: R<4>;
	let mut v145: R<4>;
	let mut v147: R<2>;
	let mut v148: u64;
	let mut v149: u64;
	let mut v152: R<4>;
	let mut v153: R<4>;
	let mut v154: u64;
	let mut v155: u64;
	let mut v120: R<2>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(8704);
	v54 = (fp as u64).wrapping_add(72704);
	ifda0216f638d56dc(cx, fp.wrapping_add(55808), v7, v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(8704), 176);
	v58 = (l64(v57)[first(&v7) & 7] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = ic2c17aa8155b9af3(cx, fp.wrapping_add(55808), v7, a29);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v64 = ib9bd12cf59c960a7(cx, fp.wrapping_add(55808), v7, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v51) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v80 = a29.wrapping_sub(v64);
			v82 = ceq_r(a30, splat(0u32 as u32));
			v83 = and_r(v7, v82);
			v84 = any(&v83);
			if v84 {
				'b8: {
					v86 = a27.wrapping_add(0u64);
					v91 = (((v78.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v92 = (v80 >= v91);
					if v92 {
						v106 = splat(if v92 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v103 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v104 = (v103 != 0u32);
							if v104 {
								v119 = splat(if v104 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v115 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v117 = bsl_r(v83, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
								v119 = v117;
								break 'b13;
							}
						}
						v120 = bsl_r(v83, v119, splat(if v92 { u32::MAX } else { 0 }));
						v106 = v120;
						break 'b8;
					}
				}
				v107 = v106;
				v108 = bic_r(v83, v107);
				v110 = (words2(bsl_r(v108, splat(0u32 as u32), splat(1u32 as u32)))[first(&v83) & 7] as u32);
				(((v86 as u64)) as *mut u32).write_unaligned(v110);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v97 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v98 = (v97 != 0u32);
		if v98 {
			return ;
		} else {
			v123 = fla((fp as u64).wrapping_add(20992), 216);
			v124 = (fp as u64).wrapping_add(20992);
			v125 = (fp as u64).wrapping_add(75776);
			i611b8821592718e6(cx, fp.wrapping_add(55808), v7, v53, v68, v71, false, v124.wrapping_sub(v125));
			v129 = ld_u32(((fp as u64).wrapping_add(20992).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v130 = v68.wrapping_add(4u64);
			v131 = (((v130 as u64)) as *const u32).read_unaligned();
			v132 = if4efe24dd03617c6(cx, fp.wrapping_add(55808), v7, v53, v131);
			v133 = (fp as u64).wrapping_add(34816);
			v134 = (fp as u64).wrapping_add(58880);
			i4f9879bb9be50fdf(cx, fp.wrapping_add(55808), v7, v132, v129, v133.wrapping_sub(v134));
			v137 = (((v130 as u64)) as *const u32).read_unaligned();
			v138 = if4efe24dd03617c6(cx, fp.wrapping_add(55808), v7, v53, v137);
			v140 = (((v68.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v141 = if4efe24dd03617c6(cx, fp.wrapping_add(55808), v7, v53, v140);
			v142 = fla((fp as u64).wrapping_add(34816), 64);
			v143 = fla((fp as u64).wrapping_add(55808), 64);
			cpyb((fp as u64).wrapping_add(55808), (fp as u64).wrapping_add(34816), &v7, 64);
			v145 = ld_u64(((fp as u64).wrapping_add(55808)) as *const u8, iota(0), 64);
			v147 = lda_u32_o(add64(v145, splat64(4u64 as u64)), v7);
			v148 = (fp as u64).wrapping_add(39168);
			v149 = (fp as u64).wrapping_add(81920);
			i8a87e6dde98c91d8(cx, fp.wrapping_add(55808), v7, splat64(v141 as u64), v123, v147, v148.wrapping_sub(v149));
			v152 = fla((fp as u64).wrapping_add(39168), 104);
			v153 = fla((fp as u64).wrapping_add(45824), 288);
			v154 = (fp as u64).wrapping_add(45824);
			v155 = (fp as u64).wrapping_add(80896);
			ia0fa645c98be55b1(cx, fp.wrapping_add(55808), v7, v123, splat64(v138 as u64), v154.wrapping_sub(v155));
			i6b6c465c226339e1(cx, fp.wrapping_add(55808), v7, splat64(v138 as u64), v152, v153, v80, a30, a31, a28);
			return ;
		}
	}
}

/// `consolidate_digests_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i06cb0744136e8cb4(cx: Cx) {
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
	i1cf6aa633377d2ae(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `enc_pick`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i06d2b97f709fdc4a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64) {
	let mut v1: R<2>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v13: bool;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: i64;
	let mut v23: u64;
	let mut v24: u64;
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
	let mut v37: u64;
	let mut v38: u64;
	let mut v43: u64;
	let mut v44: u64;
	let mut v45: u64;
	let mut v48: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v53: u64;
	let mut v56: u64;
	let mut v61: u64;
	let mut v62: u64;
	let mut v63: u32;
	let mut v65: u64;
	let mut v66: u64;
	let mut v67: u32;
	let mut v69: u64;
	let mut v70: u32;
	let mut v75: u64;
	let mut v76: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v86: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u32;
	let mut v94: u64;
	let mut v95: u64;
	let mut v96: u32;
	let mut v98: u64;
	let mut v99: u64;
	let mut v100: u32;
	let mut v102: u64;
	let mut v103: u64;
	let mut v105: u64;
	let mut v106: u64;
	let mut v108: u64;
	let mut v109: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v116: u64;
	let mut v117: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u32;
	let mut v126: u64;
	let mut v127: u64;
	let mut v128: i64;
	let mut v130: u64;
	let mut v131: u64;
	let mut v132: i64;
	let mut v134: u64;
	let mut v135: u64;
	let mut v136: i64;
	let mut v138: u64;
	let mut v139: u64;
	let mut v141: u64;
	let mut v142: u64;
	let mut v147: u64;
	let mut v148: u64;
	let mut v149: u32;
	let mut v151: u64;
	let mut v152: u64;
	let mut v154: u64;
	let mut v155: u64;
	v1 = k;
	v10 = (fp as u64).wrapping_add(0);
	core::ptr::copy((a0 as u64) as *const u8, (v10 as u64) as *mut u8, 248);
	v12 = (fp as u64).wrapping_add(88);
	v13 = ((((v12 as u64)) as *const u8).read_unaligned() != 0);
	if v13 {
		v15 = v10.wrapping_add(96u64);
		v16 = (fp as u64).wrapping_add(12800);
		v17 = a1.wrapping_add(v16);
		core::ptr::copy((v15 as u64) as *const u8, (v17 as u64) as *mut u8, 64);
		return ;
	} else {
		'b5: {
			v20 = (fp as u64).wrapping_add(84);
			v21 = (((v20 as u64)) as *const u32).read_unaligned();
			v22 = (((v10 as u64)) as *const i64).read_unaligned();
			v23 = (fp as u64).wrapping_add(7936);
			v24 = (fp as u64).wrapping_add(17408);
			i6d01dd3ca9ff9a08(cx, fp.wrapping_add(14848), v1, v21, v22, v23.wrapping_sub(v24));
			v27 = (fp as u64).wrapping_add(200);
			v28 = (((v27 as u64)) as *const u64).read_unaligned();
			v29 = (fp as u64).wrapping_add(208);
			v30 = (((v29 as u64)) as *const u64).read_unaligned();
			v31 = v28.wrapping_add(v30);
			v32 = (fp as u64).wrapping_add(216);
			v33 = (((v32 as u64)) as *const u64).read_unaligned();
			v34 = (fp as u64).wrapping_add(224);
			v35 = (((v34 as u64)) as *const u64).read_unaligned();
			v36 = v33.wrapping_add(v35);
			v37 = (fp as u64).wrapping_add(192);
			v38 = (((v37 as u64)) as *const u64).read_unaligned();
			if ((v31 < v38)) {
				v43 = v31;
				break 'b5;
			} else {
				v43 = v38;
				break 'b5;
			}
		}
		'b8: {
			v44 = (fp as u64).wrapping_add(232);
			v45 = (((v44 as u64)) as *const u64).read_unaligned();
			if ((v45 < v43)) {
				v48 = (((v44 as u64)) as *const u64).read_unaligned();
				v51 = v48;
				break 'b8;
			} else {
				v51 = v43;
				break 'b8;
			}
		}
		'b13: {
			v52 = (fp as u64).wrapping_add(240);
			v53 = (((v52 as u64)) as *const u64).read_unaligned();
			if ((v53 == v36)) {
				v56 = (((v52 as u64)) as *const u64).read_unaligned();
				if ((v56 < v51)) {
					(((v23 as u64)) as *mut u32).write_unaligned(4u32);
					v61 = (fp as u64).wrapping_add(7940);
					v62 = (fp as u64).wrapping_add(168);
					v63 = (((v62 as u64)) as *const u32).read_unaligned();
					(((v61 as u64)) as *mut u32).write_unaligned(v63);
					v65 = (fp as u64).wrapping_add(7944);
					v66 = (fp as u64).wrapping_add(172);
					v67 = (((v66 as u64)) as *const u32).read_unaligned();
					(((v65 as u64)) as *mut u32).write_unaligned(v67);
					v69 = (fp as u64).wrapping_add(7948);
					v70 = (((v20 as u64)) as *const u32).read_unaligned();
					(((v69 as u64)) as *mut u32).write_unaligned(v70.wrapping_add(128u32).wrapping_sub(1u32).wrapping_shr(7u32 as u32));
					v75 = (fp as u64).wrapping_add(7984);
					v76 = (((v32 as u64)) as *const u64).read_unaligned();
					(((v75 as u64)) as *mut u64).write_unaligned(v76);
					v78 = (fp as u64).wrapping_add(7992);
					v79 = (((v34 as u64)) as *const u64).read_unaligned();
					(((v78 as u64)) as *mut u64).write_unaligned(v79);
					v81 = (fp as u64).wrapping_add(12800);
					v82 = a1.wrapping_add(v81);
					core::ptr::copy((v23 as u64) as *const u8, (v82 as u64) as *mut u8, 64);
					return ;
				} else {
					break 'b13;
				}
			} else {
				break 'b13;
			}
		}
		v86 = (((v52 as u64)) as *const u64).read_unaligned();
		if ((v86 == v31)) {
			(((v23 as u64)) as *mut u32).write_unaligned(2u32);
			v90 = (fp as u64).wrapping_add(7940);
			v91 = (fp as u64).wrapping_add(160);
			v92 = (((v91 as u64)) as *const u32).read_unaligned();
			(((v90 as u64)) as *mut u32).write_unaligned(v92);
			v94 = (fp as u64).wrapping_add(7944);
			v95 = (fp as u64).wrapping_add(164);
			v96 = (((v95 as u64)) as *const u32).read_unaligned();
			(((v94 as u64)) as *mut u32).write_unaligned(v96);
			v98 = (fp as u64).wrapping_add(7948);
			v99 = (fp as u64).wrapping_add(80);
			v100 = (((v99 as u64)) as *const u32).read_unaligned();
			(((v98 as u64)) as *mut u32).write_unaligned(v100);
			v102 = (fp as u64).wrapping_add(7984);
			v103 = (((v27 as u64)) as *const u64).read_unaligned();
			(((v102 as u64)) as *mut u64).write_unaligned(v103);
			v105 = (fp as u64).wrapping_add(7992);
			v106 = (((v29 as u64)) as *const u64).read_unaligned();
			(((v105 as u64)) as *mut u64).write_unaligned(v106);
			v108 = (fp as u64).wrapping_add(12800);
			v109 = a1.wrapping_add(v108);
			core::ptr::copy((v23 as u64) as *const u8, (v109 as u64) as *mut u8, 64);
			return ;
		} else {
			'b20: {
				v112 = (((v52 as u64)) as *const u64).read_unaligned();
				v113 = (((v44 as u64)) as *const u64).read_unaligned();
				if ((v112 == v113)) {
					v116 = (((v44 as u64)) as *const u64).read_unaligned();
					v117 = (((v37 as u64)) as *const u64).read_unaligned();
					if ((v116 < v117)) {
						(((v23 as u64)) as *mut u32).write_unaligned(3u32);
						v122 = (fp as u64).wrapping_add(7940);
						v123 = (fp as u64).wrapping_add(176);
						v124 = (((v123 as u64)) as *const u32).read_unaligned();
						(((v122 as u64)) as *mut u32).write_unaligned(v124);
						v126 = (fp as u64).wrapping_add(7960);
						v127 = (fp as u64).wrapping_add(24);
						v128 = (((v127 as u64)) as *const i64).read_unaligned();
						(((v126 as u64)) as *mut i64).write_unaligned(v128);
						v130 = (fp as u64).wrapping_add(7968);
						v131 = (fp as u64).wrapping_add(32);
						v132 = (((v131 as u64)) as *const i64).read_unaligned();
						(((v130 as u64)) as *mut i64).write_unaligned(v132);
						v134 = (fp as u64).wrapping_add(7976);
						v135 = (fp as u64).wrapping_add(184);
						v136 = (((v135 as u64)) as *const i64).read_unaligned();
						(((v134 as u64)) as *mut i64).write_unaligned(v136);
						v138 = (fp as u64).wrapping_add(7984);
						v139 = (((v44 as u64)) as *const u64).read_unaligned();
						(((v138 as u64)) as *mut u64).write_unaligned(v139);
						v141 = (fp as u64).wrapping_add(12800);
						v142 = a1.wrapping_add(v141);
						core::ptr::copy((v23 as u64) as *const u8, (v142 as u64) as *mut u8, 64);
						return ;
					} else {
						break 'b20;
					}
				} else {
					break 'b20;
				}
			}
			(((v23 as u64)) as *mut u32).write_unaligned(1u32);
			v147 = (fp as u64).wrapping_add(7940);
			v148 = (fp as u64).wrapping_add(160);
			v149 = (((v148 as u64)) as *const u32).read_unaligned();
			(((v147 as u64)) as *mut u32).write_unaligned(v149);
			v151 = (fp as u64).wrapping_add(7984);
			v152 = (((v37 as u64)) as *const u64).read_unaligned();
			(((v151 as u64)) as *mut u64).write_unaligned(v152);
			v154 = (fp as u64).wrapping_add(12800);
			v155 = a1.wrapping_add(v154);
			core::ptr::copy((v23 as u64) as *const u8, (v155 as u64) as *mut u8, 64);
			return ;
		}
	}
}

/// `clif_f17_cell`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i070c0275d4de52c0(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: R<2>, a5: u32, a6: u32, a7: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v14: u32;
	let mut v19: u32;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v32: R<2>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	'b4: {
		v0 = k;
		v14 = 0u32;
		v19 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v23 = i7d1b1da7f474d6dc(cx, fp.wrapping_add(5120), v0, a0, a3, add_r(splat(4u32.wrapping_add(a5.wrapping_mul(v19)) as u32), a4), 1u32);
		v24 = lo::<2, 4>(v23);
		v26 = cne_r(v24, splat(255u32 as u32));
		v27 = bic_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			(v34, v35, v36) = (v27, v27, splat(v14 as u32));
			'l3: loop {
				v37 = any(&v34);
				if v37 {
					v39 = iota(cx.lid0 % 32);
					v40 = (words2(v39)[first(&v34) & 7] as u32);
					v42 = ceq_r(v39, splat(v40 as u32));
					v43 = and_r(v34, v42);
					v44 = (words2(a7)[first(&v43) & 7] as u32);
					v45 = i26812921695202d3(cx, fp.wrapping_add(3072), v43, a0, a1, a2, a6, v44);
					v46 = bsl_r(v43, splat(v45 as u32), v36);
					v47 = bic_r(v34, v43);
					(v34, v35, v36) = (v47, v43, v46);
					continue 'l3;
				} else {
					v49 = bsl_r(v27, v36, v24);
					v32 = v49;
					break 'b4;
				}
			}
		} else {
			v32 = v24;
			break 'b4;
		}
	}
	return v32;
}

/// `k0_relation`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i071ad4e344fa4e16(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: u64, a3: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v31: R<4>;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: R<4>;
	let mut v7: R<2>;
	let mut v9: u32;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	'b3: {
		v0 = k;
		v31 = fla((fp as u64).wrapping_add(0), 4);
		v32 = (fp as u64).wrapping_add(0);
		v33 = a2.wrapping_sub(v32);
		v34 = add64(v31, splat64(v33 as u64));
		v7 = R([vdupq_n_u32(0); 2]);
		v9 = 0u32;
		v10 = i63daedeb70e1daea(cx, fp.wrapping_add(2048), v0, a0, a1, 7u32);
		v12 = ceq_r(v10, splat(4294967295u32 as u32));
		v13 = and_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			sta_u32_o(a3, v13, a1);
			(v19, v20) = (v13, 3u32);
			break 'b3;
		} else {
			(v19, v20) = (v7, v9);
			break 'b3;
		}
	}
	'b6: {
		v21 = bic_r(v0, v19);
		v22 = any(&v21);
		if v22 {
			v24 = i3dc966733ac5d69b(cx, fp.wrapping_add(2048), v21, a0, v10);
			{ let v: R<4> = v24; let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v33 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v21, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v33 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v33 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v21, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v33 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
			v26 = bsl_r(v21, splat(4294967295u32 as u32), splat(v20 as u32));
			v29 = v26;
			break 'b6;
		} else {
			v29 = splat(v20 as u32);
			break 'b6;
		}
	}
	return v29;
}

/// `delta_set_grid`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i07574266ea5c7eb2(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a2: u32) {
	let a1: u64 = (*cx.argv.add(3) as u64);
	let mut v1: R<2>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v20: u32;
	let mut v23: u64;
	let mut v31: u32;
	let mut v29: u32;
	'b3: {
		v1 = k;
		v11 = (((a1 as u64)) as *const u32).read_unaligned();
		v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		(((a0.wrapping_add((((0u32.wrapping_add(v11) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(a2);
		v20 = 64u32.wrapping_add(3u32.wrapping_mul(v11));
		v23 = a0.wrapping_add((((v20 as u64)).wrapping_mul(4u64)));
		if ((v13 != 0u32)) {
			v31 = a2;
			break 'b3;
		} else {
			v29 = a2.wrapping_add(8u32).wrapping_sub(1u32).checked_div(8u32).unwrap_or(0);
			v31 = v29;
			break 'b3;
		}
	}
	(((v23 as u64)) as *mut u32).write_unaligned(v31);
	(((a0.wrapping_add((((v20.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(1u32);
	(((a0.wrapping_add((((v20.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(1u32);
	return ;
}

/// `change_rows_clear_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i07841a2a13f81cbd(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
								v143 = i8b618e136e02b905(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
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

/// `phase_open`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i07a0d3580f37ab1e(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: u64, a3: R<4>, a4: u32, a5: u64) {
	let mut v13: R<2>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: u32;
	let mut v53: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: R<4>;
	let mut v104: u64;
	let mut v321: u64;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v55: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: u64;
	let mut v73: R<4>;
	let mut v319: u64;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: u32;
	let mut v79: u32;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: u32;
	let mut v83: R<2>;
	let mut v84: u32;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v119: u32;
	let mut v122: R<4>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v130: R<2>;
	let mut v131: R<4>;
	let mut v132: u64;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v146: u64;
	let mut v147: u64;
	let mut v151: u64;
	let mut v152: u64;
	let mut v139: R<4>;
	let mut v140: u64;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<4>;
	let mut v162: R<4>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v168: R<2>;
	let mut v172: R<2>;
	let mut v174: R<4>;
	let mut v177: R<2>;
	let mut v179: R<4>;
	let mut v180: R<2>;
	let mut v184: u64;
	let mut v185: u64;
	let mut v189: u64;
	let mut v190: u64;
	let mut v194: R<2>;
	let mut v195: u32;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v212: R<2>;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v224: R<4>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v234: u32;
	let mut v235: R<2>;
	let mut v237: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v245: u32;
	let mut v246: R<2>;
	let mut v248: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v264: u64;
	let mut v267: u64;
	let mut v270: u64;
	let mut v275: u32;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v286: u32;
	let mut v294: u32;
	let mut v295: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: bool;
	let mut v304: R<2>;
	let mut v308: u64;
	let mut v305: R<2>;
	let mut v306: bool;
	let mut v314: R<2>;
	let mut v316: R<2>;
	v13 = k;
	v39 = add64(a0, splat64(184u64 as u64));
	v40 = lda_u64(v39, v13);
	v42 = lda_u32_o(add64(v40, splat64(0u64 as u64)), v13);
	v43 = lda_u64(a1, v13);
	v45 = lda_u32_o(add64(v43, splat64(0u64 as u64)), v13);
	v46 = lda_u64(a1, v13);
	v48 = lda_u32_o(add64(v46, splat64(4u64 as u64)), v13);
	v49 = sub_r(v45, v48);
	(v51, v52) = (v13, 0u32);
	'l1: loop {
		'b6: {
			v53 = any(&v51);
			if v53 {
				v97 = clt_r(splat(v52 as u32), v42);
				v98 = and_r(v51, v97);
				v99 = any(&v98);
				if v99 {
					v102 = fla((fp as u64).wrapping_add(14080), 4);
					v104 = ((v52 as u64)).wrapping_mul(4u64);
					v321 = v104.wrapping_shl(5u64 as u32);
					v105 = add64(v102, splat64(v321 as u64));
					v106 = lda_u64(v39, v98);
					v110 = lda_u8(add64(v106, splat64(((32u32.wrapping_add(v52) as u64)) as u64)), v98);
					v113 = ceq_r(v110, splat(1u32 as u32));
					v114 = bic_r(v98, v113);
					{ let v = bsl_r(v114, splat(65540u32 as u32), splat(8u32 as u32)); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(14080).wrapping_add((v321 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v98, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14080).wrapping_add((v321 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					if v99 {
						v119 = v52.wrapping_add(1u32);
						(v51, v52) = (v98, v119);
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
		v55 = (fp as u64).wrapping_add(16128);
		core::ptr::write_bytes((v55 as u64) as *mut u8, 0, 24);
		(((v55 as u64)) as *mut u32).write_unaligned(65540u32);
		v58 = (fp as u64).wrapping_add(16132);
		(((v58 as u64)) as *mut u32).write_unaligned(8u32);
		v60 = (fp as u64).wrapping_add(16136);
		(((v60 as u64)) as *mut u32).write_unaligned(4u32);
		v62 = (fp as u64).wrapping_add(16140);
		(((v62 as u64)) as *mut u32).write_unaligned(4u32);
		v64 = (fp as u64).wrapping_add(16144);
		(((v64 as u64)) as *mut u32).write_unaligned(4u32);
		v66 = (fp as u64).wrapping_add(16148);
		(((v66 as u64)) as *mut u32).write_unaligned(4u32);
		v68 = (fp as u64).wrapping_add(16896);
		core::ptr::write_bytes((v68 as u64) as *mut u8, 0, 8);
		(((v68 as u64)) as *mut u32).write_unaligned(65540u32);
		v71 = (fp as u64).wrapping_add(16900);
		(((v71 as u64)) as *mut u32).write_unaligned(4u32);
		v73 = fla((fp as u64).wrapping_add(14080), 4);
		v319 = (fp as u64).wrapping_add(14080);
		v74 = lda_u64(v39, v13);
		v76 = lda_u8_o(add64(v74, splat64(48u64 as u64)), v13);
		v77 = v76;
		v78 = (words2(v42)[first(&v13) & 7] as u32);
		v79 = (words2(v77)[first(&v13) & 7] as u32);
		v80 = (words2(v48)[first(&v13) & 7] as u32);
		v81 = id2a719d58b33bd23(cx, fp.wrapping_add(26112), v13, a2, a5, 1u32, v319, v78, v79, v80);
		v82 = (words2(v45)[first(&v13) & 7] as u32);
		v83 = i4a4c6de64818e110(cx, fp.wrapping_add(26112), v13, a2, a5, 1u32, v55, 6u32, 0u32, v82);
		v84 = (words2(v49)[first(&v13) & 7] as u32);
		v85 = i4a4c6de64818e110(cx, fp.wrapping_add(26112), v13, a2, a5, 1u32, v68, 2u32, 0u32, v84);
		v86 = ceq_r(v81, splat(4294967295u32 as u32));
		v88 = orr_r(v86, ceq_r(v83, splat(4294967295u32 as u32)));
		v91 = orr_r(v88, ceq_r(v85, splat(4294967295u32 as u32)));
		v92 = and_r(v13, v91);
		v93 = bic_r(v13, v92);
		v94 = any(&v93);
		if v94 {
			'b15: {
				v122 = add64(a0, splat64(208u64 as u64));
				v123 = lda_u32(v122, v93);
				v125 = cne_r(v123, splat(4294967295u32 as u32));
				v126 = and_r(v93, v125);
				v127 = any(&v126);
				if v127 {
					'b16: {
						v130 = lda_u32(v122, v126);
						v131 = fla((fp as u64).wrapping_add(20480), 80);
						v132 = (l64(a0)[first(&v126) & 7] as u64);
						v134 = eq64(a0, splat64(v132 as u64));
						v135 = bic_r(v126, v134);
						v136 = any(&v135);
						if v136 {
							v146 = (fp as u64).wrapping_add(20480);
							v147 = (fp as u64).wrapping_add(34816);
							i2e24687f1d87f898(cx, fp.wrapping_add(26112), v126, a0, v130, v146.wrapping_sub(v147));
							break 'b16;
						} else {
							v151 = (fp as u64).wrapping_add(20480);
							v152 = (fp as u64).wrapping_add(34816);
							i561c043f70141061(cx, fp.wrapping_add(26112), v126, v132, v130, v151.wrapping_sub(v152));
							break 'b16;
						}
					}
					v157 = ld_u32(((fp as u64).wrapping_add(20480).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v158 = lda_u32(v122, v126);
					v159 = lda_u32(v122, v126);
					v160 = i68faf86f9c46b729(cx, fp.wrapping_add(26112), v126, a0, v159);
					v162 = lda_u64_o(add64(v160, splat64(336u64 as u64)), v126);
					v163 = lo::<2, 4>(v162);
					v164 = add_r(v81, splat(8u32 as u32));
					stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v164, 1, v126, v157);
					v168 = add_r(v81, splat(208u32 as u32));
					stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v168, 1, v126, v158);
					v172 = add_r(v81, splat(144u32 as u32));
					v174 = add64(splat64(a2 as u64), cat_w(v172, R([vdupq_n_u32(0); 2])));
					stg_u64_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v172, 1, v126, cat_w(v163, R([vdupq_n_u32(0); 2])));
					v177 = add_r(v81, splat(4u32 as u32));
					v179 = add64(splat64(a2 as u64), cat_w(v177, R([vdupq_n_u32(0); 2])));
					v180 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v126, v177), 1);
					{ let i = words2(v177); stj_u32(v126, orr_r(v180, splat(82u32 as u32)), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b15;
				} else {
					break 'b15;
				}
			}
			'b19: {
				v139 = fla((fp as u64).wrapping_add(17920), 216);
				v140 = (l64(a0)[first(&v93) & 7] as u64);
				v142 = eq64(a0, splat64(v140 as u64));
				v143 = bic_r(v93, v142);
				v144 = any(&v143);
				if v144 {
					v184 = (fp as u64).wrapping_add(17920);
					v185 = (fp as u64).wrapping_add(41984);
					i058ed2e033d09dab(cx, fp.wrapping_add(26112), v93, a0, v184.wrapping_sub(v185));
					break 'b19;
				} else {
					v189 = (fp as u64).wrapping_add(17920);
					v190 = (fp as u64).wrapping_add(41984);
					i6ee181cb281b12ea(cx, fp.wrapping_add(26112), v93, v140, v189.wrapping_sub(v190));
					break 'b19;
				}
			}
			'b22: {
				v194 = ld_u32(((fp as u64).wrapping_add(17920)) as *const u8, iota(0), 216);
				v195 = (((fp as u64).wrapping_add(17920).wrapping_add(first(&v93) as u64 * 216)) as *const u32).read_unaligned();
				v196 = i671ae16ab7d03feb(cx, fp.wrapping_add(26112), v93, a2, a5, 1u32, v81, v195, true);
				v197 = ceq_r(v196, R([vdupq_n_u32(0); 2]));
				v198 = v197;
				v199 = bic_r(v93, v198);
				v200 = any(&v199);
				if v200 {
					v202 = i671ae16ab7d03feb(cx, fp.wrapping_add(26112), v199, a2, a5, 1u32, v83, 0u32, false);
					v204 = bsl_r(v199, ceq_r(v202, R([vdupq_n_u32(0); 2])), v197);
					v207 = v204;
					break 'b22;
				} else {
					v207 = v197;
					break 'b22;
				}
			}
			'b25: {
				v208 = v207;
				v209 = bic_r(v93, v208);
				v210 = any(&v209);
				if v210 {
					v212 = i671ae16ab7d03feb(cx, fp.wrapping_add(26112), v209, a2, a5, 1u32, v85, 0u32, false);
					v214 = bsl_r(v209, ceq_r(v212, R([vdupq_n_u32(0); 2])), v207);
					v217 = v214;
					break 'b25;
				} else {
					v217 = v207;
					break 'b25;
				}
			}
			v218 = v217;
			v219 = and_r(v93, v218);
			v220 = orr_r(v92, v219);
			v221 = bic_r(v93, v220);
			v222 = any(&v221);
			if v222 {
				'b30: {
					v224 = lda_u64(v39, v221);
					v226 = lda_u32_o(add64(v224, splat64(12u64 as u64)), v221);
					v227 = cne_r(v226, splat(0u32 as u32));
					v228 = ceq_r(v227, R([vdupq_n_u32(0); 2]));
					v229 = v228;
					v230 = and_r(v221, v229);
					v231 = any(&v230);
					if v231 {
						v234 = (words2(v48)[first(&v230) & 7] as u32);
						v235 = ia181078aa6c1692a(cx, fp.wrapping_add(26112), v230, a2, a5, 1u32, v81, v234);
						v237 = bsl_r(v230, ceq_r(v235, R([vdupq_n_u32(0); 2])), v228);
						v240 = v237;
						break 'b30;
					} else {
						v240 = v228;
						break 'b30;
					}
				}
				'b33: {
					v241 = v240;
					v242 = bic_r(v221, v241);
					v243 = any(&v242);
					if v243 {
						v245 = (words2(v49)[first(&v242) & 7] as u32);
						v246 = ia181078aa6c1692a(cx, fp.wrapping_add(26112), v242, a2, a5, 1u32, v85, v245);
						v248 = bsl_r(v242, ceq_r(v246, R([vdupq_n_u32(0); 2])), v240);
						v251 = v248;
						break 'b33;
					} else {
						v251 = v240;
						break 'b33;
					}
				}
				v252 = v251;
				v253 = and_r(v221, v252);
				v254 = orr_r(v220, v253);
				v255 = bic_r(v221, v254);
				v256 = any(&v255);
				if v256 {
					'b39: {
						(((a2.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(240u64);
						(((a2.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(811155788u32);
						(((a2.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(1u32);
						v264 = a2.wrapping_add(336u64);
						(((v264 as u64)) as *mut u64).write_unaligned((l64(cat_w(v81, R([vdupq_n_u32(0); 2])))[last(&v255)] as u64));
						v267 = a2.wrapping_add(344u64);
						(((v267 as u64)) as *mut u64).write_unaligned((l64(cat_w(v83, R([vdupq_n_u32(0); 2])))[last(&v255)] as u64));
						v270 = a2.wrapping_add(352u64);
						(((v270 as u64)) as *mut u64).write_unaligned((l64(cat_w(v85, R([vdupq_n_u32(0); 2])))[last(&v255)] as u64));
						if v256 {
							v275 = 360u32;
							'l38: loop {
								(((a2.wrapping_add(((v275 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
								if v256 {
									v286 = v275.wrapping_add(4u32);
									if v256 {
										if ((v286 < 432u32)) {
											v275 = v286;
											continue 'l38;
										} else {
											break 'b39;
										}
									} else {
										break 'b39;
									}
								} else {
									break 'b39;
								}
							}
						} else {
							break 'b39;
						}
					}
					'b48: {
						v280 = v227;
						v281 = and_r(v255, v280);
						v282 = any(&v281);
						if v282 {
							v294 = (words2(v48)[first(&v281) & 7] as u32);
							v295 = i44370c0c0bdb3a0a(cx, fp.wrapping_add(26112), v281, a0, a2, v294, a5);
							v297 = ceq_r(v295, splat(4294967295u32 as u32));
							v298 = and_r(v281, v297);
							v299 = orr_r(v254, v298);
							v300 = bic_r(v281, v299);
							v301 = any(&v300);
							if v301 {
								v308 = a2.wrapping_add(392u64);
								(((v308 as u64)) as *mut u64).write_unaligned((l64(cat_w(v295, R([vdupq_n_u32(0); 2])))[last(&v300)] as u64));
								v304 = v299;
								break 'b48;
							} else {
								v304 = v299;
								break 'b48;
							}
						} else {
							v304 = v254;
							break 'b48;
						}
					}
					v305 = bic_r(v255, v304);
					v306 = any(&v305);
					if v306 {
						v314 = lda_u32_o(add64(a3, splat64(32u64 as u64)), v305);
						v316 = ibc4d6ef0d830f952(cx, fp.wrapping_add(26112), v305, a5, a4, cat_w(v314, R([vdupq_n_u32(0); 2])));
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
	}
}

/// `phase_enckeys`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i084153de4fdbfe92(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v3: R<2>;
	let mut v15: i64;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v36: u64;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: u64;
	let mut v43: u64;
	let mut v47: u64;
	let mut v48: u64;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: R<4>;
	let mut v68: R<4>;
	let mut v69: R<4>;
	let mut v70: i64;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v79: R<4>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v84: u64;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v88: R<4>;
	let mut v90: R<4>;
	let mut v91: R<4>;
	let mut v92: R<4>;
	let mut v93: R<4>;
	let mut v95: R<4>;
	let mut v97: R<4>;
	let mut v98: R<4>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<4>;
	let mut v103: R<4>;
	let mut v104: R<4>;
	let mut v105: R<2>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v110: bool;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v112: R<4>;
	let mut v113: R<4>;
	let mut v114: R<4>;
	let mut v115: R<4>;
	let mut v116: R<4>;
	let mut v117: R<4>;
	let mut v118: R<2>;
	let mut v172: R<4>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v177: R<4>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v182: R<4>;
	let mut v183: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v190: R<2>;
	let mut v191: R<4>;
	let mut v192: u64;
	let mut v193: u64;
	let mut v196: R<4>;
	let mut v197: R<4>;
	let mut v198: u64;
	let mut v199: u64;
	let mut v204: R<4>;
	let mut v206: R<4>;
	let mut v207: R<4>;
	let mut v208: R<4>;
	let mut v209: R<4>;
	let mut v210: u64;
	let mut v215: R<4>;
	let mut v217: R<4>;
	let mut v218: R<4>;
	let mut v219: R<4>;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v119: R<4>;
	let mut v121: R<4>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v125: R<4>;
	let mut v126: R<2>;
	let mut v130: R<2>;
	let mut v131: R<4>;
	let mut v135: R<4>;
	let mut v140: R<4>;
	let mut v145: R<4>;
	let mut v150: R<4>;
	let mut v155: R<4>;
	let mut v160: R<4>;
	let mut v224: R<2>;
	'b3: {
		v3 = k;
		v15 = 0i64;
		v25 = add64(a0, splat64(340u64 as u64));
		v26 = lda_u32(v25, v3);
		v27 = bsl_r(v3, { let w0 = words2(a1); let w1 = words2(v26); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v28 = lda_u32(v25, v3);
		v30 = and_r(bsl_r(v3, { let w0 = words2(a1); let w1 = words2(v28); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), splat(1));
		v31 = lda_u32(v25, v3);
		v33 = R(core::array::from_fn(|r| vshlq_u32(bsl_r(v3, { let w0 = words2(a1); let w1 = words2(v31); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])).0[r], vdupq_n_s32(-1))));
		v34 = add64(a0, splat64(248u64 as u64));
		v35 = fla((fp as u64).wrapping_add(12544), 32);
		v36 = (l64(v34)[first(&v3) & 7] as u64);
		v38 = eq64(v34, splat64(v36 as u64));
		v39 = bic_r(v3, v38);
		v40 = any(&v39);
		if v40 {
			v42 = (fp as u64).wrapping_add(12544);
			v43 = (fp as u64).wrapping_add(27136);
			i5ee483b3fb9ba3df(cx, fp.wrapping_add(22016), v3, v34, v33, v30, v42.wrapping_sub(v43));
			break 'b3;
		} else {
			v47 = (fp as u64).wrapping_add(12544);
			v48 = (fp as u64).wrapping_add(27136);
			i379e8c6fc520fae9(cx, fp.wrapping_add(22016), v3, v36, v33, v30, v47.wrapping_sub(v48));
			break 'b3;
		}
	}
	v53 = ld_u32(((fp as u64).wrapping_add(12544).wrapping_add(20u64)) as *const u8, iota(0), 32);
	v54 = mul_r(v27, splat(128u32 as u32));
	v55 = add_r(v54, splat(128u32 as u32));
	v57 = clt_r(v53, v55);
	v58 = bic_r(v3, v57);
	v59 = bsl_r(v58, v55, v53);
	v61 = cge_r(v54, v59);
	v62 = and_r(v3, v61);
	v63 = bic_r(v3, v62);
	v64 = any(&v63);
	if v64 {
		'b8: {
			v66 = if4bfa876e99777fe(cx, fp.wrapping_add(22016), v63, a0, v35, splat(0u32 as u32));
			v68 = if4bfa876e99777fe(cx, fp.wrapping_add(22016), v63, a0, v35, sub_r(v53, splat(1u32 as u32)));
			v69 = ib12db17f187bc3e4(cx, fp.wrapping_add(22016), v63, v66, v68, v53);
			v70 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
			v72 = cgt_r(v54, splat(0u32 as u32));
			v73 = and_r(v63, v72);
			v74 = bic_r(v63, v72);
			v75 = any(&v73);
			if v75 {
				v79 = if4bfa876e99777fe(cx, fp.wrapping_add(22016), v73, a0, v35, sub_r(v54, splat(1u32 as u32)));
				v82 = v79;
				break 'b8;
			} else {
				v82 = splat64(v15 as u64);
				break 'b8;
			}
		}
		v83 = bsl_w(v74, splat64((0i64 as i64) as u64), v82);
		v84 = (!0u64);
		v85 = fla((fp as u64).wrapping_add(16384), 16);
		v86 = add64(v85, splat64(0u64 as u64));
		stj_u64(v63, splat64(v84 as u64), |j| (((fp as u64).wrapping_add(16384).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
		v88 = add64(v85, splat64(8u64 as u64));
		stj_u64(v63, splat64((9223372036854775807i64 as i64) as u64), |j| (((fp as u64).wrapping_add(16384).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
		v90 = ld_u64(((fp as u64).wrapping_add(16384).wrapping_add(0u64)) as *const u8, iota(0), 16);
		v91 = ld_u64(((fp as u64).wrapping_add(16384).wrapping_add(8u64)) as *const u8, iota(0), 16);
		v92 = fla((fp as u64).wrapping_add(17408), 16);
		v93 = add64(v92, splat64(0u64 as u64));
		stj_u64(v63, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17408).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
		v95 = add64(v92, splat64(8u64 as u64));
		stj_u64(v63, splat64(v70 as u64), |j| (((fp as u64).wrapping_add(17408).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
		v97 = ld_u64(((fp as u64).wrapping_add(17408).wrapping_add(0u64)) as *const u8, iota(0), 16);
		v98 = ld_u64(((fp as u64).wrapping_add(17408).wrapping_add(8u64)) as *const u8, iota(0), 16);
		(v100, v101, v102, v103, v104, v105, v106, v107, v108, v109) = (v63, v54, splat64((9223372036854775807i64 as i64) as u64), splat64(v70 as u64), v83, splat(0u32 as u32), v90, v91, v97, v98);
		'l9: loop {
			'b14: {
				v110 = any(&v100);
				if v110 {
					v167 = clt_r(v101, v59);
					v168 = and_r(v100, v167);
					v169 = any(&v168);
					if v169 {
						v172 = if4bfa876e99777fe(cx, fp.wrapping_add(22016), v168, a0, v35, v101);
						v174 = lt64s(v172, v102);
						v175 = bic_r(v168, v174);
						v177 = bsl_w(v168, bsl_w(v175, v102, v172), v102);
						v179 = lt64s(v103, v172);
						v180 = bic_r(v168, v179);
						v182 = bsl_w(v168, bsl_w(v180, v103, v172), v103);
						v183 = ceq_r(v101, splat(0u32 as u32));
						v186 = orr_r(v183, ne64(v172, v104));
						v187 = bic_r(v168, v186);
						v190 = bsl_r(v168, add_r(v105, bsl_r(v187, splat(0u32 as u32), splat(1u32 as u32))), v105);
						v191 = bsl_w(v168, v172, v104);
						v192 = (fp as u64).wrapping_add(19200);
						v193 = (fp as u64).wrapping_add(26624);
						ie6e1f528888e4001(cx, fp.wrapping_add(22016), v168, v172, v66, v101, v69, v192.wrapping_sub(v193));
						v196 = fla((fp as u64).wrapping_add(19200), 16);
						v197 = fla((fp as u64).wrapping_add(20224), 16);
						v198 = (fp as u64).wrapping_add(20224);
						v199 = (fp as u64).wrapping_add(23552);
						i8cedc3fd798f79df(cx, fp.wrapping_add(22016), v168, v85, v196, v198.wrapping_sub(v199));
						cpyb((fp as u64).wrapping_add(16384), (fp as u64).wrapping_add(20224), &v168, 16);
						v204 = ld_u64(((fp as u64).wrapping_add(20224).wrapping_add(0u64)) as *const u8, iota(0), 16);
						v206 = ld_u64(((fp as u64).wrapping_add(20224).wrapping_add(8u64)) as *const u8, iota(0), 16);
						v207 = bsl_w(v168, v204, v106);
						v208 = bsl_w(v168, v206, v107);
						v209 = fla((fp as u64).wrapping_add(20736), 16);
						v210 = (fp as u64).wrapping_add(20736);
						i723feb5461a690f3(cx, fp.wrapping_add(22016), v168, v92, v196, v210.wrapping_sub(v199));
						cpyb((fp as u64).wrapping_add(17408), (fp as u64).wrapping_add(20736), &v168, 16);
						v215 = ld_u64(((fp as u64).wrapping_add(20736).wrapping_add(0u64)) as *const u8, iota(0), 16);
						v217 = ld_u64(((fp as u64).wrapping_add(20736).wrapping_add(8u64)) as *const u8, iota(0), 16);
						v218 = bsl_w(v168, v215, v108);
						v219 = bsl_w(v168, v217, v109);
						v220 = bic_r(v168, v62);
						v221 = any(&v220);
						if v221 {
							v224 = add_r(v101, splat(1u32 as u32));
							(v100, v101, v102, v103, v104, v105, v106, v107, v108, v109) = (v220, v224, v177, v182, v191, v190, v207, v208, v218, v219);
							continue 'l9;
						} else {
							(v112, v113, v114, v115, v116, v117, v118) = (v177, v182, v207, v208, v218, v219, v190);
							break 'b14;
						}
					} else {
						(v112, v113, v114, v115, v116, v117, v118) = (v102, v103, v106, v107, v108, v109, v105);
						break 'b14;
					}
				} else {
					(v112, v113, v114, v115, v116, v117, v118) = (v102, v103, v106, v107, v108, v109, v105);
					break 'b14;
				}
			}
			v119 = fla((fp as u64).wrapping_add(22016), 104);
			cpy(at((fp as u64).wrapping_add(22016), iota(0), 104), l64(v34), &v63, 104);
			v121 = fla((fp as u64).wrapping_add(22060), 104);
			v122 = ld_u32(((fp as u64).wrapping_add(22060)) as *const u8, iota(0), 104);
			v124 = add_r(mul_r(splat(2u32 as u32), v33), v30);
			v125 = fla((fp as u64).wrapping_add(22108), 104);
			v126 = ld_u32(((fp as u64).wrapping_add(22108)) as *const u8, iota(0), 104);
			v130 = add_r(v122, mul_r(add_r(mul_r(v124, v126), v27), splat(64u32 as u32)));
			v131 = lda_u64(v34, v63);
			sta_u64_o(add64(v131, cat_w(v130, R([vdupq_n_u32(0); 2]))), v63, v112);
			v135 = lda_u64(v34, v63);
			sta_u64_o(add64(v135, cat_w(add_r(v130, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v63, v113);
			v140 = lda_u64(v34, v63);
			sta_u64_o(add64(v140, cat_w(add_r(v130, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v63, v114);
			v145 = lda_u64(v34, v63);
			sta_u64_o(add64(v145, cat_w(add_r(v130, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v63, v115);
			v150 = lda_u64(v34, v63);
			sta_u64_o(add64(v150, cat_w(add_r(v130, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v63, v116);
			v155 = lda_u64(v34, v63);
			sta_u64_o(add64(v155, cat_w(add_r(v130, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v63, v117);
			v160 = lda_u64(v34, v63);
			sta_u32_o(add64(v160, cat_w(add_r(v130, splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v63, v118);
			return ;
		}
	} else {
		return ;
	}
}

/// `rl_cell`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i086dd6586630ba3a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<2>, a5: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v9: R<2>;
	let mut v10: i64;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v36: R<4>;
	let mut v38: u32;
	let mut v39: R<4>;
	let mut v41: u64;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v67: u32;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v82: R<2>;
	let mut v84: R<4>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v10 = 0i64;
		v20 = if1ec7d2038d1db45(cx, fp.wrapping_add(9216), v1, a1, a2, a5);
		v22 = cne_r(v20, splat(4294967295u32 as u32));
		v23 = and_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = icfd6f952892266bb(cx, fp.wrapping_add(9216), v23, a0, a3, a4, v20);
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
						v44 = i32958baabeb3a744(cx, fp.wrapping_add(9216), v31, a0, a3, a4, 11u32.wrapping_add(v38));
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
			v56 = ie4a39d38be855acd(cx, fp.wrapping_add(9216), v31, splat64(a0 as u64), v53, v54, v55);
			v58 = ceq_r(v56, R([vdupq_n_u32(0); 2]));
			v59 = and_r(v31, v58);
			v60 = bsl_w(v59, splat64((0i64 as i64) as u64), v30);
			v61 = orr_r(v29, v59);
			v62 = bic_r(v31, v61);
			v63 = any(&v62);
			if v63 {
				v75 = ld_u32(((fp as u64).wrapping_add(8192)) as *const u8, iota(0), 12);
				v76 = i874e2f824ac30ba5(cx, fp.wrapping_add(9216), v62, a0, v75);
				v77 = fla((fp as u64).wrapping_add(8196), 12);
				v78 = ld_u32(((fp as u64).wrapping_add(8196)) as *const u8, iota(0), 12);
				v82 = lda_u32_o(add64(v76, cat_w(add_r(v78, splat(324u32 as u32)), R([vdupq_n_u32(0); 2]))), v62);
				v84 = bsl_w(v62, cat_w(v82, R([vdupq_n_u32(0); 2])), v60);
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

/// `house_clear_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i08889b8e99297032(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
								v143 = i6fffe38f3e9e8bc7(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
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

/// `probe_cmp`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i08a36d8c028dda02(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v12: i32;
	let mut v17: R<2>;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v22: u64;
	let mut v28: R<4>;
	let mut v29: i64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v44: R<2>;
	let mut v49: u32;
	'b4: {
		v1 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v12 = 0i32;
		if ((0u32 < a3)) {
			(v17, v18, v19, v20) = (v1, 0u32, splat(v12 as u32), v7);
			'l3: loop {
				v22 = (((base_on(&v17, (a0.wrapping_add(280u64) as u64)) as u64)) as *const u64).read_unaligned();
				v28 = i43a38651d2516e75(cx, fp.wrapping_add(4608), v17, a1, a2, ((((v22.wrapping_shr(((4u32.wrapping_mul(v18) as u64)) as u32) as u32)) & 15u32)));
				v29 = i68d48602704be2a7(cx, fp.wrapping_add(4608), v17, a0, v18);
				v31 = ne64(v28, splat64(v29 as u64));
				v32 = and_r(v17, v31);
				v34 = lt64s(v28, splat64(v29 as u64));
				v35 = bic_r(v32, v34);
				v37 = bsl_r(v32, bsl_r(v35, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32)), v19);
				v38 = orr_r(v20, v32);
				v39 = bic_r(v17, v38);
				v40 = any(&v39);
				if v40 {
					v49 = v18.wrapping_add(1u32);
					if v40 {
						if ((v49 < a3)) {
							(v17, v18, v19, v20) = (v39, v49, v37, v38);
							continue 'l3;
						} else {
							(v42, v43) = (v38, v37);
							break 'b4;
						}
					} else {
						(v42, v43) = (v38, v37);
						break 'b4;
					}
				} else {
					(v42, v43) = (v38, v37);
					break 'b4;
				}
			}
		} else {
			(v42, v43) = (v7, splat(v12 as u32));
			break 'b4;
		}
	}
	v44 = bic_r(v1, v42);
	return bsl_r(v44, splat((0i64 as i32) as u32), v43);
}

/// `ch_free`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i094be47a616c0d3d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> bool {
	let mut v2: R<2>;
	let mut v6: R<2>;
	let mut v11: bool;
	let mut v14: u64;
	let mut v15: u32;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v27: u32;
	let mut v32: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v45: u32;
	let mut v48: u32;
	'b4: {
		v2 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v11 = false;
		v14 = a0.wrapping_add(((a1.wrapping_add(8u32) as u64)));
		v15 = (((v14 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v15)) {
			(v18, v19, v20) = (0u32, v6, v11);
			'l3: loop {
				'b7: {
					v27 = (((a0.wrapping_add(((a1.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v18)))) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v27 == 6u32)) {
						v37 = orr_r(v19, v2);
						(v40, v41) = (v37, true);
						break 'b7;
					} else {
						(v40, v41) = (v19, v20);
						break 'b7;
					}
				}
				v42 = bic_r(v2, v40);
				v43 = any(&v42);
				if v43 {
					v45 = v18.wrapping_add(1u32);
					if v43 {
						v48 = (((v14 as u64)) as *const u32).read_unaligned();
						if ((v45 < v48)) {
							(v18, v19, v20) = (v45, v40, v41);
							continue 'l3;
						} else {
							(v30, v31) = (v40, v41);
							break 'b4;
						}
					} else {
						(v30, v31) = (v40, v41);
						break 'b4;
					}
				} else {
					(v30, v31) = (v40, v41);
					break 'b4;
				}
			}
		} else {
			(v30, v31) = (v6, v11);
			break 'b4;
		}
	}
	v32 = bic_r(v2, v30);
	return (if any(&v32) { false } else { v31 });
}

/// `consolidate_ranks_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i097b0b50f33acbbb(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
								v143 = i2e6bccebdc549560(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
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

/// `ch_negates_own`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i098f858d9f5c66ad(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> bool {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v18: bool;
	let mut v22: u64;
	let mut v23: u32;
	let mut v28: u32;
	let mut v32: u32;
	let mut v33: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v43: u32;
	let mut v46: u32;
	let mut v47: R<2>;
	let mut v48: u32;
	let mut v49: bool;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v53: u32;
	let mut v57: u32;
	let mut v64: R<2>;
	let mut v86: u32;
	let mut v90: u32;
	let mut v92: R<2>;
	let mut v93: u32;
	let mut v94: bool;
	let mut v79: bool;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v69: R<2>;
	let mut v98: u32;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v18 = false;
		v22 = a0.wrapping_add(((2784u32.wrapping_add(16u32.wrapping_mul(a3)) as u64)));
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		v28 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v23)) as u64))) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(((v28.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		v33 = (((v22 as u64)) as *const u32).read_unaligned();
		v38 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v33)) as u64))) as u64)) as *const u32).read_unaligned();
		v39 = v38.wrapping_add(48u32);
		v43 = (((a0.wrapping_add(((v38.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v43)) {
			(v46, v47, v48, v49) = (v39, v8, 0u32, v18);
			'l3: loop {
				'b12: {
					'b9: {
						v53 = (((a0.wrapping_add(((v46.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v57 = (((a0.wrapping_add(((v46.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
						if ((((v57.wrapping_shr(16u32 as u32) & 1u32)) != 0u32)) {
							if ((((v57 & 255u32)) == 255u32)) {
								'b13: {
									if ((v53 == v32)) {
										break 'b13;
									} else {
										v79 = i8a0e8dc400584b63(cx, fp.wrapping_add(3584), v3, a0, a1, a2, v53, v32);
										if v79 {
											break 'b13;
										} else {
											break 'b9;
										}
									}
								}
								v69 = orr_r(v47, v3);
								(v92, v93, v94) = (v69, v46, true);
								break 'b12;
							} else {
								break 'b9;
							}
						} else {
							break 'b9;
						}
					}
					v86 = (((a0.wrapping_add(((v46.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					v90 = v46.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v86))));
					(v92, v93, v94) = (v47, v90, v49);
					break 'b12;
				}
				v95 = bic_r(v3, v92);
				v96 = any(&v95);
				if v96 {
					v98 = v48.wrapping_add(1u32);
					if v96 {
						if ((v98 < v43)) {
							(v46, v47, v48, v49) = (v93, v92, v98, v94);
							continue 'l3;
						} else {
							(v62, v63) = (v92, v94);
							break 'b4;
						}
					} else {
						(v62, v63) = (v92, v94);
						break 'b4;
					}
				} else {
					(v62, v63) = (v92, v94);
					break 'b4;
				}
			}
		} else {
			(v62, v63) = (v8, v18);
			break 'b4;
		}
	}
	v64 = bic_r(v3, v62);
	return (if any(&v64) { false } else { v63 });
}

/// `clif_f17_end`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i0993ed4a0ec6581a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v8: u32;
	let mut v9: u32;
	let mut v14: u32;
	let mut v19: u32;
	let mut v24: u32;
	'b3: {
		v0 = k;
		v8 = i598e6262a61fcdcd(cx, fp.wrapping_add(2048), v0, a0, a1, a2, a3);
		v9 = ida205f87425ddb9c(cx, fp.wrapping_add(2048), v0, a0, a1, a2, a3);
		if ((v9 < v8)) {
			v14 = v8;
			break 'b3;
		} else {
			v14 = v9;
			break 'b3;
		}
	}
	'b6: {
		v19 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v14 < v19)) {
			v24 = v14;
			break 'b6;
		} else {
			v24 = v19;
			break 'b6;
		}
	}
	return v24;
}


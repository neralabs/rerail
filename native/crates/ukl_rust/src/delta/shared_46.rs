//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `ch_analyse`.
#[inline(never)]
pub(super) unsafe fn ie4bbcd46849f3e7f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>, x4: R<4>, x5: R<4>, x6: R<2>) -> R<2> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x9 = [[0u8; 208]; 8];
	let mut x18 = [[0u8; 208]; 8];
	let mut x41 = [[0u8; 208]; 8];
	let mut x47 = [[0u8; 208]; 8];
	let mut x54 = [[0u8; 208]; 8];
	let mut x59 = [[0u8; 208]; 8];
	let mut x64 = [[0u8; 208]; 8];
	let mut x66 = [[0u8; 208]; 8];
	let mut x68 = [[0u8; 208]; 8];
	let mut x15: u32 = 0;
	let mut x23: u32 = 0;
	let mut x26: u32 = 0;
	let mut x33: u32 = 0;
	let mut x37: u32 = 0;
	let mut x39: u32 = 0;
	let mut x50: u32 = 0;
	let mut x56: u32 = 0;
	let mut x62: u32 = 0;
	let [mut x7, mut x8, mut x10, mut x11, mut x14, mut x16, mut x19, mut x22, mut x24, mut x27, mut x28, mut x30, mut x34, mut x36, mut x38, mut x40, mut x42, mut x44, mut x45, mut x46, mut x48, mut x52, mut x53, mut x55, mut x57, mut x60, mut x63, mut x65, mut x67, mut x69] = [Z2; 30];
	let [mut x12, mut x13, mut x17, mut x20, mut x21, mut x25, mut x29, mut x31, mut x32, mut x35, mut x43, mut x49, mut x51, mut x58, mut x61] = [Z4; 15];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if ((a0) == (4294967295u32)) {
		res = Z2;
		return res;
	}
	let t0 = splat(32u32);
	let t1 = cgt_r(x3, t0);
	let t2 = live & t1;
	{
		let t3 = splat(1u32);
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = Z2;
		x7 = t4;
		x8 = t4;
		let t5 = ic2501c0538e846b5(l, lid0, live, x0, x4, x5);
		let t6 = words2(live);
		for j in 0..8 { if t6[j] != 0 { core::ptr::copy(((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x9.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
		x10 = i57f635dfcafdb72d(l, lid0, live, x9.as_mut_ptr() as *const u8, 0u32);
		let mut t7 = live;
		loop {
			let t8 = splat(4294967295u32);
			let t9 = cne_r(x10, t8);
			t7 = t7 & t9;
			if !any(&t7) { break; }
			let t10 = x8;
			x8 = x8 - t7;
			let t11 = t7 & live;
			x10 = i57f635dfcafdb72d(l, lid0, t11, x9.as_mut_ptr() as *const u8, 0u32);
		}
		let t12 = splat(64u32);
		let t13 = cgt_r(x8, t12);
		let t14 = live & t13;
		{
			let t15 = splat(1u32);
			res = bsl_r(t14, t15, res);
			live = live & !t14;
		}
		if any(&live) {
			let t16 = splat64(0i64 as u64);
			x11 = i7dbdae0436ccd8e1(l, lid0, live, x0, x4, x5, 1i32 != 0, t16, t16);
			let mut t17 = live;
			loop {
				let t18 = splat(4294967295u32);
				let t19 = cne_r(x11, t18);
				t17 = t17 & t19;
				if !any(&t17) { break; }
				let mut t20 = Z2;
				x12 = i13051206617fb895(l, lid0, t17, x0, x11);
				x13 = i01879d3765351561(l, lid0, t17, x0, x11);
				let t21 = lt64s(x12, splat64(0i64 as u64));
				let t22 = ge64s(x12, splat64(64i64 as u64));
				let t23 = t21 | t22;
				let t24 = ge64s(x13, splat64(64i64 as u64));
				let t25 = t23 | t24;
				let t26 = t17 & t25;
				{
					let t27 = splat(1u32);
					res = bsl_r(t26, t27, res);
					live = live & !t26;
				}
				let t28: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t17[r], live[r]), t20[r])));
				if any(&t28) {
					let t29 = splat64(x1 as usize as u64);
					let t30 = i0384e824da11eec9(l, lid0, t28, x0, t29, x11);
					let t31 = !t30;
					let t32 = t28 & t31;
					if any(&t32) {
						t20 = t20 | t32;
					}
					let t33: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t28[r], live[r]), t20[r])));
					if any(&t33) {
						x14 = t18;
						x15 = 0u32;
						let mut t34 = t33;
						loop {
							let t35 = ceq_r(x14, t18);
							let t36: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x15 < 4u32 { u32::MAX } else { 0 }), t35[r])));
							t34 = t34 & t36;
							if !any(&t34) { break; }
							let t37: R<4>;
							let t38 = bits(&t34);
							if t38.count_ones() <= 2 {
								let mut t39 = [0u32; 16];
								let mut t40 = t38;
								while t40 != 0 {
									let j = t40.trailing_zeros() as usize;
									t40 &= t40 - 1;
									let t41 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 29u32.wrapping_add(x15));
									let t42: u64 = t41 as u64;
									t39[j] = t42 as u32;
									t39[8 + j] = (t42 >> 32) as u32;
								}
								t37 = regs4(t39);
							} else {
								let t43 = i2d811dd0d40d6ed8(l, lid0, t34, x1, 29u32.wrapping_add(x15));
								t37 = splat64(t43 as u64);
							}
							let t44 = ne64(t37, splat64(0i64 as u64));
							let t45 = t34 & t44;
							let mut t46: R<2> = t44;
							if any(&t45) {
								let t47: R<4>;
								let t48 = bits(&t45);
								if t48.count_ones() <= 2 {
									let mut t49 = [0u32; 16];
									let mut t50 = t48;
									while t50 != 0 {
										let j = t50.trailing_zeros() as usize;
										t50 &= t50 - 1;
										let t51 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 29u32.wrapping_add(x15));
										let t52: u64 = t51 as u64;
										t49[j] = t52 as u32;
										t49[8 + j] = (t52 >> 32) as u32;
									}
									t47 = regs4(t49);
								} else {
									let t53 = i2d811dd0d40d6ed8(l, lid0, t45, x1, 29u32.wrapping_add(x15));
									t47 = splat64(t53 as u64);
								}
								let t54 = splat64(a1 as usize as u64);
								let t55 = splat(a0);
								let t56 = splat(5u32);
								let t57 = ib22974c45b223b2c(l, lid0, t45, t54, t55, x11, t56);
								let t58 = eq64(t47, t57);
								t46 = bsl_r(t45, t58, t46);
							}
							let t59 = t34 & t46;
							{
								let t60 = splat(x15);
								x14 = bsl_r(t59, t60, x14);
							}
							let t61 = t34 & live;
							let t62 = x15;
							x15 = x15.wrapping_add(1u32);
						}
						let t63 = ceq_r(x14, t18);
						let t64 = t33 & t63;
						{
							let t65 = splat(13u32);
							res = bsl_r(t64, t65, res);
							live = live & !t64;
						}
						let t66: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t33[r], live[r]), t20[r])));
						if any(&t66) {
							let t67 = splat(168u32);
							let t68 = t67 * x7;
							x16 = x2 + t68;
							let t69: R<2> = lo(x12);
							let t70 = x16 + t4;
							let t71 = words2(t70);
							stj_u32(t66, t69, |j| (x1 as *mut u8).add(t71[j] as usize * 1));
							let t72 = splat(1u32);
							let t73 = x14 + t72;
							let t74 = splat(4u32);
							let t75 = x16 + t74;
							let t76 = words2(t75);
							stj_u32(t66, t73, |j| (x1 as *mut u8).add(t76[j] as usize * 1));
							let t77 = splat(8u32);
							let t78 = x16 + t77;
							let t79 = words2(t78);
							stj_u32(t66, x7, |j| (x1 as *mut u8).add(t79[j] as usize * 1));
							let t80 = splat(12u32);
							let t81 = x16 + t80;
							let t82 = words2(t81);
							stj_u32(t66, t4, |j| (x1 as *mut u8).add(t82[j] as usize * 1));
							let t83 = splat(16u32);
							let t84 = x16 + t83;
							let t85 = words2(t84);
							stj_u32(t66, t4, |j| (x1 as *mut u8).add(t85[j] as usize * 1));
							let t86 = splat(20u32);
							let t87 = x16 + t86;
							let t88 = words2(t87);
							stj_u32(t66, t4, |j| (x1 as *mut u8).add(t88[j] as usize * 1));
							let t89 = x16 + t0;
							let t90 = words2(t89);
							stj_u32(t66, t4, |j| (x1 as *mut u8).add(t90[j] as usize * 1));
							let t91 = splat(36u32);
							let t92 = x16 + t91;
							let t93 = words2(t92);
							stj_u32(t66, t4, |j| (x1 as *mut u8).add(t93[j] as usize * 1));
							let t94 = splat(24u32);
							let t95 = x16 + t94;
							let t96 = splat64(0u64);
							let t97 = words2(t95);
							stj_u64(t66, t96, |j| (x1 as *mut u8).add(t97[j] as usize * 1));
							let t98 = x7;
							x7 = x7 - t66;
						}
					}
				}
				let t99 = t17 & live;
				let t100 = i13051206617fb895(l, lid0, t99, x0, x11);
				let t101 = i01879d3765351561(l, lid0, t99, x0, x11);
				let t102 = i7dbdae0436ccd8e1(l, lid0, t99, x0, x4, x5, 0i32 != 0, t100, t101);
				x11 = bsl_r(t99, t102, x11);
				t17 = t17 & live;
			}
			if any(&live) {
				let t103 = splat64(0u64);
				x17 = bsl_w(live, t103, x17);
				let t104 = ic2501c0538e846b5(l, lid0, live, x0, x4, x5);
				let t105 = words2(live);
				for j in 0..8 { if t105[j] != 0 { core::ptr::copy(((t104.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x18.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
				let t106 = i57f635dfcafdb72d(l, lid0, live, x18.as_mut_ptr() as *const u8, 0u32);
				x19 = bsl_r(live, t106, x19);
				let mut t107 = live;
				loop {
					let t108 = splat(4294967295u32);
					let t109 = cne_r(x19, t108);
					t107 = t107 & t109;
					if !any(&t107) { break; }
					let mut t110 = Z2;
					x20 = i13051206617fb895(l, lid0, t107, x0, x19);
					x21 = i01879d3765351561(l, lid0, t107, x0, x19);
					let t111 = ge64s(x21, splat64(0i64 as u64));
					let t112 = t107 & !t111;
					let mut t113: R<2> = t111;
					if any(&t112) {
						let t114 = splat64(x1 as usize as u64);
						let t115 = i0384e824da11eec9(l, lid0, t112, x0, t114, x19);
						t113 = bsl_r(t112, t115, t113);
					}
					let t116 = t107 & t113;
					if any(&t116) {
						t110 = t110 | t116;
					}
					let t117: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t107[r], live[r]), t110[r])));
					if any(&t117) {
						x22 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						x23 = 0u32;
						x24 = icfb3d2082cf714c9(l, lid0, t117, x0, x4, x5, x20, x21);
						let mut t118 = t117;
						loop {
							let t119 = splat(x23);
							let t120 = clt_r(t119, x24);
							let t121 = t120 & x22;
							t118 = t118 & t121;
							if !any(&t118) { break; }
							let t122 = splat64(x1 as usize as u64);
							let t123 = splat(x23);
							let t124 = ic98e7ffd3d19992c(l, lid0, t118, x0, t122, x4, x5, x19, t123, &mut x25);
							let t125 = splat(1u32);
							let t126 = ceq_r(t124, t125);
							let t127 = t118 & t126;
							let mut t128: R<2> = t126;
							if any(&t127) {
								let t129 = i07d4fc492c7088af(l, lid0, t127, x0, x1, x4, x5, x25);
								t128 = bsl_r(t127, t129, t128);
							}
							let t130 = t118 & t128;
							{
								let t131 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								x22 = bsl_r(t130, t131, x22);
							}
							let t132 = t118 & live;
							let t133 = x23;
							x23 = x23.wrapping_add(1u32);
						}
						let t134 = t117 & x22;
						{
							let t135: R<2> = lo(x20);
							let t136 = shlv64(splat64(1u64), t135);
							let t137 = x17 | t136;
							x17 = bsl_w(t134, t137, x17);
						}
					}
					let t138 = t107 & live;
					let t139 = i57f635dfcafdb72d(l, lid0, t138, x18.as_mut_ptr() as *const u8, 0u32);
					x19 = bsl_r(t138, t139, x19);
				}
				x26 = 0u32;
				let mut t140 = live;
				loop {
					let t141 = splat(x26);
					let t142 = clt_r(t141, x3);
					t140 = t140 & t142;
					if !any(&t140) { break; }
					let mut t143 = Z2;
					let t144 = splat(168u32.wrapping_mul(x26));
					x27 = x2 + t144;
					x28 = t4;
					let t145: R<4>;
					let t146 = bits(&t140);
					if t146.count_ones() <= 2 {
						let t147 = words2(x27);
						let mut t148 = [0u32; 16];
						let mut t149 = t146;
						while t149 != 0 {
							let j = t149.trailing_zeros() as usize;
							t149 &= t149 - 1;
							let t150 = if359ff6b56e8e44a(l, lid0, splat(u32::MAX), x1, t147[j]);
							let t151: u64 = t150 as u64;
							t148[j] = t151 as u32;
							t148[8 + j] = (t151 >> 32) as u32;
						}
						t145 = regs4(t148);
					} else {
						let t152 = splat64(x1 as usize as u64);
						t145 = i1e933406717761bf(l, lid0, t140, t152, x27);
					}
					x29 = t145;
					x30 = i7dbdae0436ccd8e1(l, lid0, t140, x0, x4, x5, 1i32 != 0, t16, t16);
					let mut t153 = t140;
					loop {
						let t154 = splat(4294967295u32);
						let t155 = cne_r(x30, t154);
						t153 = t153 & t155;
						if !any(&t153) { break; }
						let mut t156 = Z2;
						x31 = i13051206617fb895(l, lid0, t153, x0, x30);
						x32 = i01879d3765351561(l, lid0, t153, x0, x30);
						let t157 = ne64(x31, x29);
						let t158 = lt64s(x32, splat64(0i64 as u64));
						let t159 = t157 | t158;
						let t160 = t153 & t159;
						if any(&t160) {
							t156 = t156 | t160;
						}
						let t161: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t153[r], live[r]), t156[r])));
						if any(&t161) {
							x33 = 0u32;
							x34 = icfb3d2082cf714c9(l, lid0, t161, x0, x4, x5, x31, x32);
							let mut t162 = t161;
							loop {
								let t163 = splat(x33);
								let t164 = clt_r(t163, x34);
								t162 = t162 & t164;
								if !any(&t162) { break; }
								let mut t165 = Z2;
								let t166 = splat64(x1 as usize as u64);
								let t167 = splat(x33);
								let t168 = ic98e7ffd3d19992c(l, lid0, t162, x0, t166, x4, x5, x30, t167, &mut x35);
								let t169 = splat(1u32);
								let t170 = cne_r(t168, t169);
								let t171 = t162 & t170;
								if any(&t171) {
									t165 = t165 | t171;
								}
								let t172: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t162[r], live[r]), t165[r])));
								if any(&t172) {
									x36 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
									x37 = 0u32;
									let mut t173 = t172;
									loop {
										let t174 = splat(x37);
										let t175 = clt_r(t174, x28);
										t173 = t173 & t175;
										if !any(&t173) { break; }
										let t176 = t173 & !x36;
										let mut t177: R<2> = x36;
										if any(&t176) {
											let t178: R<4>;
											let t179 = bits(&t176);
											if t179.count_ones() <= 2 {
												let t180 = words2(x27);
												let mut t181 = [0u32; 16];
												let mut t182 = t179;
												while t182 != 0 {
													let j = t182.trailing_zeros() as usize;
													t182 &= t182 - 1;
													let t183 = ibea4d9f4ddb81805(l, lid0, splat(u32::MAX), x1, t180[j], x37);
													let t184: u64 = t183 as u64;
													t181[j] = t184 as u32;
													t181[8 + j] = (t184 >> 32) as u32;
												}
												t178 = regs4(t181);
											} else {
												let t185 = splat64(x1 as usize as u64);
												let t186 = splat(x37);
												t178 = i500d08dd0fe91648(l, lid0, t176, t185, x27, t186);
											}
											let t187 = eq64(t178, x35);
											t177 = bsl_r(t176, t187, t177);
										}
										x36 = bsl_r(t173, t177, x36);
										let t188 = t173 & live;
										let t189 = x37;
										x37 = x37.wrapping_add(1u32);
									}
									let t190 = t172 & !x36;
									let mut t191: R<2> = x36;
									if any(&t190) {
										let t192 = i91666255e24c37ca(l, lid0, t190, x0, x4, x5, x29, x35);
										let t193 = !t192;
										t191 = bsl_r(t190, t193, t191);
									}
									let t194 = t172 & t191;
									if any(&t194) {
										t165 = t165 | t194;
									}
									let t195: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t172[r], live[r]), t165[r])));
									if any(&t195) {
										let t196 = x28 + t169;
										let t197 = splat(16u32);
										let t198 = cge_r(t196, t197);
										let t199 = t195 & t198;
										{
											let t200 = splat(2u32);
											res = bsl_r(t199, t200, res);
											live = live & !t199;
										}
										let t201: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t195[r], live[r]), t165[r])));
										if any(&t201) {
											let t202 = splat(40u32);
											let t203 = x27 + t202;
											let t204 = splat(8u32);
											let t205 = t204 * x28;
											let t206 = t203 + t205;
											let t207 = words2(t206);
											stj_u64(t201, x35, |j| (x1 as *mut u8).add(t207[j] as usize * 1));
											let t208 = x28;
											x28 = x28 - t201;
										}
									}
								}
								let t209 = t162 & live;
								let t210 = x33;
								x33 = x33.wrapping_add(1u32);
								t162 = t162 & live;
							}
						}
						let t211 = t153 & live;
						let t212 = i13051206617fb895(l, lid0, t211, x0, x30);
						let t213 = i01879d3765351561(l, lid0, t211, x0, x30);
						let t214 = i7dbdae0436ccd8e1(l, lid0, t211, x0, x4, x5, 0i32 != 0, t212, t213);
						x30 = bsl_r(t211, t214, x30);
						t153 = t153 & live;
					}
					let t215: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t140[r], live[r]), t143[r])));
					if any(&t215) {
						x38 = t4;
						x39 = 0u32;
						let mut t216 = t215;
						loop {
							let t217 = splat(x39);
							let t218 = clt_r(t217, x28);
							t216 = t216 & t218;
							if !any(&t216) { break; }
							x40 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							let t219 = ic2501c0538e846b5(l, lid0, t216, x0, x4, x5);
							let t220 = words2(t216);
							for j in 0..8 { if t220[j] != 0 { core::ptr::copy(((t219.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x41.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
							x42 = i57f635dfcafdb72d(l, lid0, t216, x41.as_mut_ptr() as *const u8, 0u32);
							let mut t221 = t216;
							loop {
								let t222 = splat(4294967295u32);
								let t223 = cne_r(x42, t222);
								let t224 = !x40;
								let t225 = t223 & t224;
								t221 = t221 & t225;
								if !any(&t221) { break; }
								let t226 = i13051206617fb895(l, lid0, t221, x0, x42);
								let t227 = eq64(t226, x29);
								let t228 = t221 & t227;
								let mut t229: R<2> = t227;
								if any(&t228) {
									let t230 = i01879d3765351561(l, lid0, t228, x0, x42);
									let t231 = ge64s(t230, splat64(0i64 as u64));
									t229 = bsl_r(t228, t231, t229);
								}
								let t232 = t221 & t229;
								let mut t233: R<2> = t229;
								if any(&t232) {
									let t234: R<4>;
									let t235 = bits(&t232);
									if t235.count_ones() <= 2 {
										let t236 = words2(x27);
										let mut t237 = [0u32; 16];
										let mut t238 = t235;
										while t238 != 0 {
											let j = t238.trailing_zeros() as usize;
											t238 &= t238 - 1;
											let t239 = ibea4d9f4ddb81805(l, lid0, splat(u32::MAX), x1, t236[j], x39);
											let t240: u64 = t239 as u64;
											t237[j] = t240 as u32;
											t237[8 + j] = (t240 >> 32) as u32;
										}
										t234 = regs4(t237);
									} else {
										let t241 = splat64(x1 as usize as u64);
										let t242 = splat(x39);
										t234 = i500d08dd0fe91648(l, lid0, t232, t241, x27, t242);
									}
									let t243 = splat64(x1 as usize as u64);
									let t244 = i6f846ffac2ebf84d(l, lid0, t232, x0, t243, x4, x5, x42, t234);
									t233 = bsl_r(t232, t244, t233);
								}
								x40 = bsl_r(t221, t233, x40);
								let t245 = t221 & live;
								let t246 = i57f635dfcafdb72d(l, lid0, t245, x41.as_mut_ptr() as *const u8, 0u32);
								x42 = bsl_r(t245, t246, x42);
							}
							let t247 = !x40;
							let t248 = t216 & t247;
							{
								let t249 = splat(1u32.wrapping_shl(x39 as u32));
								let t250 = x38 | t249;
								x38 = bsl_r(t248, t250, x38);
							}
							let t251 = t216 & live;
							let t252 = x39;
							x39 = x39.wrapping_add(1u32);
						}
						x43 = t103;
						x44 = t4;
						x45 = t4;
						let mut t253 = Z2;
						let t254 = t215 & x6;
						let t255 = t215 & !x6;
						{
							let t256 = splat(1u32);
							t253 = bsl_r(t254, t256, t253);
						}
						{
							let t257 = cne_r(x38, t4);
							let mut t258 = Z2;
							let t259 = t255 & t257;
							let t260 = t255 & !t257;
							{
								let t261 = splat(1u32);
								t258 = bsl_r(t259, t261, t258);
							}
							{
								t258 = bsl_r(t260, t4, t258);
							}
							let t262 = splat(1u32);
							let t263 = t262 + t258;
							t253 = bsl_r(t255, t263, t253);
						}
						x46 = t253;
						let t264 = cne_r(x38, t4);
						let t265 = t215 & t264;
						if any(&t265) {
							let t266 = ic2501c0538e846b5(l, lid0, t265, x0, x4, x5);
							let t267 = words2(t265);
							for j in 0..8 { if t267[j] != 0 { core::ptr::copy(((t266.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x47.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
							x48 = i57f635dfcafdb72d(l, lid0, t265, x47.as_mut_ptr() as *const u8, 0u32);
							let mut t268 = t265;
							loop {
								let t269 = splat(4294967295u32);
								let t270 = cne_r(x48, t269);
								t268 = t268 & t270;
								if !any(&t268) { break; }
								let mut t271 = Z2;
								x49 = i13051206617fb895(l, lid0, t268, x0, x48);
								let t272: R<2> = lo(x49);
								let t273 = shrv64(x17, t272);
								let t274 = splat(1u32);
								let t275 = lo(t273) & t274;
								let t276 = eq64(cat_w(t275, Z2), splat64(0u64));
								let t277 = t268 & t276;
								if any(&t277) {
									t271 = t271 | t277;
								}
								let t278: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t268[r], live[r]), t271[r])));
								if any(&t278) {
									x50 = 0u32;
									let mut t279 = t278;
									loop {
										let t280 = splat(x50);
										let t281 = clt_r(t280, x28);
										t279 = t279 & t281;
										if !any(&t279) { break; }
										let t282: R<2> = R(core::array::from_fn(|r| vshlq_u32(x38[r], vnegq_s32(vdupq_n_s32((x50 & 31) as i32)))));
										let t283 = t282 & t274;
										let t284 = cne_r(t283, t4);
										let t285 = t279 & t284;
										let mut t286: R<2> = t284;
										if any(&t285) {
											let t287: R<4>;
											let t288 = bits(&t285);
											if t288.count_ones() <= 2 {
												let t289 = words2(x27);
												let mut t290 = [0u32; 16];
												let mut t291 = t288;
												while t291 != 0 {
													let j = t291.trailing_zeros() as usize;
													t291 &= t291 - 1;
													let t292 = ibea4d9f4ddb81805(l, lid0, splat(u32::MAX), x1, t289[j], x50);
													let t293: u64 = t292 as u64;
													t290[j] = t293 as u32;
													t290[8 + j] = (t293 >> 32) as u32;
												}
												t287 = regs4(t290);
											} else {
												let t294 = splat64(x1 as usize as u64);
												let t295 = splat(x50);
												t287 = i500d08dd0fe91648(l, lid0, t285, t294, x27, t295);
											}
											let t296 = splat64(x1 as usize as u64);
											let t297 = i2e9e1a21b568a077(l, lid0, t285, x0, t296, x4, x5, x48, t287);
											t286 = bsl_r(t285, t297, t286);
										}
										let t298 = t279 & t286;
										{
											let t299: R<2> = lo(x49);
											let t300 = shlv64(splat64(1u64), t299);
											let t301 = x43 | t300;
											x43 = bsl_w(t298, t301, x43);
										}
										let t302 = t279 & live;
										let t303 = x50;
										x50 = x50.wrapping_add(1u32);
									}
								}
								let t304 = t268 & live;
								let t305 = i57f635dfcafdb72d(l, lid0, t304, x47.as_mut_ptr() as *const u8, 0u32);
								x48 = bsl_r(t304, t305, x48);
							}
							x51 = t103;
							let mut t306 = t265;
							loop {
								let t307 = !x51;
								let t308 = x43 & t307;
								let t309 = ne64(t308, splat64(0u64));
								t306 = t306 & t309;
								if !any(&t306) { break; }
								let mut t310 = Z2;
								let t311 = !x51;
								let t312 = x43 & t311;
								let t313: R<2>;
								let t314 = bits(&t306);
								if t314.count_ones() <= 2 {
									let t315 = words4(t312);
									let mut t316 = [0u32; 8];
									let mut t317 = t314;
									while t317 != 0 {
										let j = t317.trailing_zeros() as usize;
										t317 &= t317 - 1;
										let t318 = i45d40a537f1db57c(l, lid0, splat(u32::MAX), (t315[8 + j] as u64) << 32 | t315[j] as u64);
										t316[j] = t318;
									}
									t313 = regs2(t316);
								} else {
									t313 = i652df109aec80a27(l, lid0, t306, t312);
								}
								x52 = t313;
								let t319: R<2> = lo(x52);
								let t320 = shlv64(splat64(1u64), t319);
								let t321 = x51 | t320;
								x51 = bsl_w(t306, t321, x51);
								let t322 = splat(4294967295u32);
								x53 = t322;
								let t323 = ic2501c0538e846b5(l, lid0, t306, x0, x4, x5);
								let t324 = words2(t306);
								for j in 0..8 { if t324[j] != 0 { core::ptr::copy(((t323.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x54.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
								x55 = i57f635dfcafdb72d(l, lid0, t306, x54.as_mut_ptr() as *const u8, 0u32);
								let mut t325 = t306;
								loop {
									let t326 = cne_r(x55, t322);
									let t327 = ceq_r(x53, t322);
									let t328 = t326 & t327;
									t325 = t325 & t328;
									if !any(&t325) { break; }
									let t329 = i13051206617fb895(l, lid0, t325, x0, x55);
									let t330: R<2> = lo(x52);
									let t331 = eq64(t329, cat_w(t330, Z2));
									let t332 = t325 & t331;
									let mut t333: R<2> = t331;
									if any(&t332) {
										let t334 = i01879d3765351561(l, lid0, t332, x0, x55);
										let t335 = eq64(t334, splat64(((-1i32) as i64) as u64));
										t333 = bsl_r(t332, t335, t333);
									}
									let t336 = t325 & t333;
									{
										x53 = bsl_r(t336, x55, x53);
									}
									let t337 = t325 & live;
									let t338 = i57f635dfcafdb72d(l, lid0, t337, x54.as_mut_ptr() as *const u8, 0u32);
									x55 = bsl_r(t337, t338, x55);
								}
								let t339 = ceq_r(x53, t322);
								let t340 = t306 & t339;
								if any(&t340) {
									t310 = t310 | t340;
								}
								let t341: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t306[r], live[r]), t310[r])));
								if any(&t341) {
									x56 = 0u32;
									let t342 = cat_w(lo(x52), Z2);
									let t343 = splat64(((-1i32) as i64) as u64);
									x57 = icfb3d2082cf714c9(l, lid0, t341, x0, x4, x5, t342, t343);
									let mut t344 = t341;
									loop {
										let t345 = splat(x56);
										let t346 = clt_r(t345, x57);
										t344 = t344 & t346;
										if !any(&t344) { break; }
										let mut t347 = Z2;
										let t348 = splat64(x1 as usize as u64);
										let t349 = splat(x56);
										let t350 = ic98e7ffd3d19992c(l, lid0, t344, x0, t348, x4, x5, x53, t349, &mut x58);
										let t351 = splat(1u32);
										let t352 = cne_r(t350, t351);
										let t353 = t344 & t352;
										if any(&t353) {
											t347 = t347 | t353;
										}
										let t354: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t344[r], live[r]), t347[r])));
										if any(&t354) {
											let t355 = ic2501c0538e846b5(l, lid0, t354, x0, x4, x5);
											let t356 = words2(t354);
											for j in 0..8 { if t356[j] != 0 { core::ptr::copy(((t355.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x59.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
											x60 = i57f635dfcafdb72d(l, lid0, t354, x59.as_mut_ptr() as *const u8, 0u32);
											let mut t357 = t354;
											loop {
												let t358 = cne_r(x60, t322);
												t357 = t357 & t358;
												if !any(&t357) { break; }
												x61 = i13051206617fb895(l, lid0, t357, x0, x60);
												let t359: R<2> = lo(x61);
												let t360 = shrv64(x17, t359);
												let t361 = lo(t360) & t351;
												let t362 = ne64(cat_w(t361, Z2), splat64(0u64));
												let t363: R<2> = lo(x61);
												let t364 = shrv64(x43, t363);
												let t365 = lo(t364) & t351;
												let t366 = eq64(cat_w(t365, Z2), splat64(0u64));
												let t367 = t362 & t366;
												let t368 = t357 & t367;
												let mut t369: R<2> = t367;
												if any(&t368) {
													let t370 = splat64(x1 as usize as u64);
													let t371 = i2e9e1a21b568a077(l, lid0, t368, x0, t370, x4, x5, x60, x58);
													t369 = bsl_r(t368, t371, t369);
												}
												let t372 = t357 & t369;
												{
													let t373: R<2> = lo(x61);
													let t374 = shlv64(splat64(1u64), t373);
													let t375 = x43 | t374;
													x43 = bsl_w(t372, t375, x43);
												}
												let t376 = t357 & live;
												let t377 = i57f635dfcafdb72d(l, lid0, t376, x59.as_mut_ptr() as *const u8, 0u32);
												x60 = bsl_r(t376, t377, x60);
											}
										}
										let t378 = t344 & live;
										let t379 = x56;
										x56 = x56.wrapping_add(1u32);
									}
								}
							}
							x62 = 0u32;
							let mut t380 = t265;
							loop {
								let t381 = splat(x62);
								let t382 = clt_r(t381, x28);
								t380 = t380 & t382;
								if !any(&t380) { break; }
								x63 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								let t383 = ic2501c0538e846b5(l, lid0, t380, x0, x4, x5);
								let t384 = words2(t380);
								for j in 0..8 { if t384[j] != 0 { core::ptr::copy(((t383.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x64.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
								x65 = i57f635dfcafdb72d(l, lid0, t380, x64.as_mut_ptr() as *const u8, 0u32);
								let mut t385 = t380;
								loop {
									let t386 = splat(4294967295u32);
									let t387 = cne_r(x65, t386);
									let t388 = !x63;
									let t389 = t387 & t388;
									t385 = t385 & t389;
									if !any(&t385) { break; }
									let t390 = i01879d3765351561(l, lid0, t385, x0, x65);
									let t391 = lt64s(t390, splat64(0i64 as u64));
									let t392 = t385 & t391;
									let mut t393: R<2> = t391;
									if any(&t392) {
										let t394 = i13051206617fb895(l, lid0, t392, x0, x65);
										let t395: R<2> = lo(t394);
										let t396 = shrv64(x43, t395);
										let t397 = splat(1u32);
										let t398 = lo(t396) & t397;
										let t399 = ne64(cat_w(t398, Z2), splat64(0u64));
										t393 = bsl_r(t392, t399, t393);
									}
									let t400 = t385 & t393;
									let mut t401: R<2> = t393;
									if any(&t400) {
										let t402: R<4>;
										let t403 = bits(&t400);
										if t403.count_ones() <= 2 {
											let t404 = words2(x27);
											let mut t405 = [0u32; 16];
											let mut t406 = t403;
											while t406 != 0 {
												let j = t406.trailing_zeros() as usize;
												t406 &= t406 - 1;
												let t407 = ibea4d9f4ddb81805(l, lid0, splat(u32::MAX), x1, t404[j], x62);
												let t408: u64 = t407 as u64;
												t405[j] = t408 as u32;
												t405[8 + j] = (t408 >> 32) as u32;
											}
											t402 = regs4(t405);
										} else {
											let t409 = splat64(x1 as usize as u64);
											let t410 = splat(x62);
											t402 = i500d08dd0fe91648(l, lid0, t400, t409, x27, t410);
										}
										let t411 = splat64(x1 as usize as u64);
										let t412 = i6f846ffac2ebf84d(l, lid0, t400, x0, t411, x4, x5, x65, t402);
										t401 = bsl_r(t400, t412, t401);
									}
									x63 = bsl_r(t385, t401, x63);
									let t413 = t385 & live;
									let t414 = i57f635dfcafdb72d(l, lid0, t413, x64.as_mut_ptr() as *const u8, 0u32);
									x65 = bsl_r(t413, t414, x65);
								}
								let t415 = t380 & x63;
								{
									let t416 = splat(1u32.wrapping_shl(x62 as u32));
									let t417 = x44 | t416;
									x44 = bsl_r(t415, t417, x44);
								}
								let t418 = t380 & live;
								let t419 = x62;
								x62 = x62.wrapping_add(1u32);
							}
							let t420 = !x44;
							let t421 = x38 & t420;
							let t422 = cne_r(t421, t4);
							let t423 = t265 & t422;
							{
								let t424 = splat(14u32);
								res = bsl_r(t423, t424, res);
								live = live & !t423;
							}
							let t425: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t265[r], live[r]), t143[r])));
							if any(&t425) {
								let t426 = splat(1u32);
								x45 = bsl_r(t425, t426, x45);
								let t427 = !x6;
								let t428 = t425 & t427;
								if any(&t428) {
									let t429 = ic2501c0538e846b5(l, lid0, t428, x0, x4, x5);
									let t430 = words2(t428);
									for j in 0..8 { if t430[j] != 0 { core::ptr::copy(((t429.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x66.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
									x67 = i57f635dfcafdb72d(l, lid0, t428, x66.as_mut_ptr() as *const u8, 0u32);
									let mut t431 = t428;
									loop {
										let t432 = splat(4294967295u32);
										let t433 = cne_r(x67, t432);
										t431 = t431 & t433;
										if !any(&t431) { break; }
										let t434 = i01879d3765351561(l, lid0, t431, x0, x67);
										let t435 = lt64s(t434, splat64(0i64 as u64));
										let t436 = t431 & t435;
										let mut t437: R<2> = t435;
										if any(&t436) {
											let t438 = i13051206617fb895(l, lid0, t436, x0, x67);
											let t439: R<2> = lo(t438);
											let t440 = shrv64(x43, t439);
											let t441 = lo(t440) & t426;
											let t442 = ne64(cat_w(t441, Z2), splat64(0u64));
											t437 = bsl_r(t436, t442, t437);
										}
										let t443 = t431 & t437;
										let mut t444: R<2> = t437;
										if any(&t443) {
											let t445 = splat64(a1 as usize as u64);
											let t446 = splat(a0);
											let t447 = splat(4u32);
											let t448 = ib22974c45b223b2c(l, lid0, t443, t445, t446, x67, t447);
											let t449: R<2>;
											let t450 = bits(&t443);
											if t450.count_ones() <= 2 {
												let t451 = words4(t448);
												let mut t452 = [0u32; 8];
												let mut t453 = t450;
												while t453 != 0 {
													let j = t453.trailing_zeros() as usize;
													t453 &= t453 - 1;
													let t454 = icbed154f2bface7a(l, lid0, splat(u32::MAX), x1, ((t451[8 + j] as u64) << 32 | t451[j] as u64) as i64);
													t452[j] = if t454 { u32::MAX } else { 0 };
												}
												t449 = regs2(t452);
											} else {
												let t455 = splat64(x1 as usize as u64);
												t449 = i8b09ae887d7f6382(l, lid0, t443, t455, t448);
											}
											let t456 = !t449;
											t444 = bsl_r(t443, t456, t444);
										}
										let t457 = t431 & t444;
										{
											let t458 = x45;
											x45 = x45 - t457;
										}
										let t459 = t431 & live;
										let t460 = i57f635dfcafdb72d(l, lid0, t459, x66.as_mut_ptr() as *const u8, 0u32);
										x67 = bsl_r(t459, t460, x67);
									}
								}
							}
						}
						let t461: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t215[r], live[r]), t143[r])));
						if any(&t461) {
							let t462 = ic2501c0538e846b5(l, lid0, t461, x0, x4, x5);
							let t463 = words2(t461);
							for j in 0..8 { if t463[j] != 0 { core::ptr::copy(((t462.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x68.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
							let t464 = !x6;
							let t465 = t461 & t464;
							if any(&t465) {
								x69 = i57f635dfcafdb72d(l, lid0, t465, x68.as_mut_ptr() as *const u8, 0u32);
								let mut t466 = t465;
								loop {
									let t467 = splat(4294967295u32);
									let t468 = cne_r(x69, t467);
									t466 = t466 & t468;
									if !any(&t466) { break; }
									let t469 = i13051206617fb895(l, lid0, t466, x0, x69);
									let t470 = eq64(t469, x29);
									let t471 = t466 & t470;
									let mut t472: R<2> = t470;
									if any(&t471) {
										let t473 = i01879d3765351561(l, lid0, t471, x0, x69);
										let t474 = ge64s(t473, splat64(0i64 as u64));
										t472 = bsl_r(t471, t474, t472);
									}
									let t475 = t466 & t472;
									let mut t476: R<2> = t472;
									if any(&t475) {
										let t477 = splat64(a1 as usize as u64);
										let t478 = splat(a0);
										let t479 = splat(4u32);
										let t480 = ib22974c45b223b2c(l, lid0, t475, t477, t478, x69, t479);
										let t481: R<2>;
										let t482 = bits(&t475);
										if t482.count_ones() <= 2 {
											let t483 = words4(t480);
											let mut t484 = [0u32; 8];
											let mut t485 = t482;
											while t485 != 0 {
												let j = t485.trailing_zeros() as usize;
												t485 &= t485 - 1;
												let t486 = icbed154f2bface7a(l, lid0, splat(u32::MAX), x1, ((t483[8 + j] as u64) << 32 | t483[j] as u64) as i64);
												t484[j] = if t486 { u32::MAX } else { 0 };
											}
											t481 = regs2(t484);
										} else {
											let t487 = splat64(x1 as usize as u64);
											t481 = i8b09ae887d7f6382(l, lid0, t475, t487, t480);
										}
										let t488 = !t481;
										t476 = bsl_r(t475, t488, t476);
									}
									let t489 = t466 & t476;
									{
										let t490 = x46;
										x46 = x46 - t489;
									}
									let t491 = t466 & live;
									let t492 = i57f635dfcafdb72d(l, lid0, t491, x68.as_mut_ptr() as *const u8, 0u32);
									x69 = bsl_r(t491, t492, x69);
								}
							}
							let t493 = splat(12u32);
							let t494 = x27 + t493;
							let t495 = words2(t494);
							stj_u32(t461, x28, |j| (x1 as *mut u8).add(t495[j] as usize * 1));
							let t496 = splat(16u32);
							let t497 = x27 + t496;
							let t498 = words2(t497);
							stj_u32(t461, x44, |j| (x1 as *mut u8).add(t498[j] as usize * 1));
							let t499 = splat(20u32);
							let t500 = x27 + t499;
							let t501 = words2(t500);
							stj_u32(t461, x38, |j| (x1 as *mut u8).add(t501[j] as usize * 1));
							let t502 = x27 + t0;
							let t503 = words2(t502);
							stj_u32(t461, x45, |j| (x1 as *mut u8).add(t503[j] as usize * 1));
							let t504 = splat(36u32);
							let t505 = x27 + t504;
							let t506 = words2(t505);
							stj_u32(t461, x46, |j| (x1 as *mut u8).add(t506[j] as usize * 1));
							let t507 = splat(24u32);
							let t508 = x27 + t507;
							let t509 = words2(t508);
							stj_u64(t461, x43, |j| (x1 as *mut u8).add(t509[j] as usize * 1));
						}
					}
					let t510 = t140 & live;
					let t511 = x26;
					x26 = x26.wrapping_add(1u32);
					t140 = t140 & live;
				}
				if any(&live) {
					res = bsl_r(live, t4, res);
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `merge_seal_inner`.
pub(super) unsafe fn ie4f8702828b0f22a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
	let mut live = splat(u32::MAX);
	x8 = ib87c6892dfcb26ac(l, lid0, arg5, x3, x6);
	if ((x8) == (4294967295u32)) {
		return;
	}
	x9 = i3582eea3a10c77e6(l, lid0, arg5, x3, x8);
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(8u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = cge_r(t0, t1);
	let t3 = !t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5: R<2>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = regs2(t7);
		} else {
			let t10 = ia64281cdbdba3f28(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = bsl_r(t3, t5, t4);
	}
	{
		live = live & !t4;
	}
	if any(&live) {
		let t11 = idd32b09375fe1f49(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i8011cc25480912c7(l, lid0, live, t12, (t11.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let mut t14: bool = 0i32 != 0;
		if t14 {
			t14 = ((t11.as_ptr().wrapping_add(8usize) as *const *const u8).read_unaligned().wrapping_add(340usize) as *const u32).read_unaligned() != 0u32;
		}
		if t14 {
			i6e6ec539398cf4ef(l, lid0, live, t13.as_ptr(), 5u32);
		}
		let t15 = i736016fbe3cc6873(l, lid0, live, t13.as_ptr());
		if !(t15) {
			i54bfba3838f86ed2(l, lid0, live, t11.as_ptr(), x13);
		}
		ie694459689eb8cf9(l, lid0, live, t11.as_ptr(), t13.as_ptr(), x13, 0u64 as u64 as usize as *const u8);
		let t16 = i736016fbe3cc6873(l, lid0, live, t13.as_ptr());
		if !(t16) {
			(arg5.wrapping_add(93u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x13.wrapping_add(320usize) as *const u64).read_unaligned() as u32);
		}
		let t17 = i736016fbe3cc6873(l, lid0, live, t13.as_ptr());
		if t17 {
			(arg5.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2147483648u32 | ((t13.as_ptr() as *const *const u8).read_unaligned().wrapping_add(8usize) as *const u32).read_unaligned());
		}
	}
}

/// `consolidate_xpasses_items_n`.
pub(super) unsafe fn ie4f9c64b44fae902(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i09079509f58307b1(l, lid0, live, t2.as_ptr());
		let t6 = i87c56e5e4d20cdae(l, lid0, live, (t2.as_ptr() as *const *const u8).read_unaligned(), 24u32, t5);
		let t7 = i506ec0c0a150216d(l, lid0, live, t0.as_ptr());
		let t8 = i506ec0c0a150216d(l, lid0, live, t0.as_ptr());
		let t9 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
		let t10: u32 = (t7.as_ptr() as *const u32).read_unaligned().wrapping_add((t8.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t9);
		let t11 = i87c56e5e4d20cdae(l, lid0, live, (t2.as_ptr() as *const *const u8).read_unaligned(), 32u32, t10);
		t4 = t6.wrapping_add(t11);
	}
	res = t4;
	return res;
}

/// `ukl_atomic_exchange`.
pub(super) unsafe fn ie4fc8ca953bb18c1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = words4(x0);
	let t1 = words2(x1);
	let mut t2 = [0u32; 8];
	let t3 = words2(live);
	for j in 0..8 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr((((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).swap(t1[j] as u32, Relaxed) as u32; } }
	res = R([vld1q_u32(t2.as_ptr().add(0)), vld1q_u32(t2.as_ptr().add(4))]);
	return res;
}

/// `delta_work_reset`.
#[inline]
pub(super) unsafe fn ie526d3dee86cc62b(l: &Launch, lid0: u32, arg0: *const u8) {
	let mut x1: *const u8 = core::ptr::null();
	let mut live = splat(u32::MAX);
	x1 = id5db5c6602de181a(l, lid0, splat(u32::MAX), arg0);
	if ((x1) != (((0u64) as u64 as usize as *const u8))) {
		(x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
		(x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
		(x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32);
	}
}

/// `k0_walk`.
pub(super) unsafe fn ie5754769cd9ba679(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 36], x1b: *const u8, x1i: u32, x2: R<2>, x3: &mut R<2>) -> R<2> {
	let mut x4: *const u8 = core::ptr::null();
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17] = [Z2; 12];
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i569a3f4a0b351370(l, lid0, live, &mut (*x0), x2);
	let t1 = live & t0;
	if any(&t1) {
		let t2 = i7dc01fc12c0c341b(l, lid0, t1, &mut (*x0), x1b, x1i, x2, &mut (*x3));
		res = bsl_r(t1, t2, res);
		live = live & !t1;
	}
	if any(&live) {
		let t3 = i99a4191c8c8b927e(l, lid0, live, &mut (*x0), x2);
		let t4 = splat(21u32);
		let t5 = cne_r(t3, t4);
		let t6 = live & t5;
		if any(&t6) {
			let mut t7 = t6;
			loop {
				(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t7, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
				let t8 = splat(4u32);
				res = bsl_r(t7, t8, res);
				live = live & !t7;
				t7 = t7 & live;
				if any(&t7) {
					let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t7 = t7 & t9;
				}
				if !any(&t7) { break; }
			}
		}
		if any(&live) {
			let t10 = splat(4294967295u32);
			x5 = t10;
			let t11 = Z2;
			x6 = t11;
			x7 = id7b78e7d020d5b1a(l, lid0, live, &mut (*x0), x2);
			let mut t12 = live;
			loop {
				let t13 = cne_r(x7, t10);
				t12 = t12 & t13;
				if !any(&t12) { break; }
				let t14 = i79663a4cc72b7b73(l, lid0, t12, &mut (*x0), x7);
				let t15 = splat(26u32);
				let t16 = ceq_r(t14, t15);
				let t17 = t12 & t16;
				{
					let t18 = ceq_r(x6, t11);
					let mut t19 = Z2;
					let t20 = t17 & t18;
					let t21 = t17 & !t18;
					{
						t19 = bsl_r(t20, x7, t19);
					}
					{
						t19 = bsl_r(t21, x5, t19);
					}
					x5 = bsl_r(t17, t19, x5);
					let t22 = x6;
					x6 = x6 - t17;
				}
				let t23 = t12 & live;
				x7 = i9c7fe64791786153(l, lid0, t23, &mut (*x0), x2, x7);
			}
			let t24 = splat(1u32);
			let t25 = cne_r(x6, t24);
			let t26 = live & t25;
			if any(&t26) {
				let mut t27 = t26;
				loop {
					(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t27, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
					let t28 = splat(5u32);
					res = bsl_r(t27, t28, res);
					live = live & !t27;
					t27 = t27 & live;
					if any(&t27) {
						let t29 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t27 = t27 & t29;
					}
					if !any(&t27) { break; }
				}
			}
			if any(&live) {
				let t30 = i860bfbfeb8515542(l, lid0, live, &mut (*x0), x5, 29u32);
				let t31 = cne_r(t30, t10);
				let t32 = live & t31;
				if any(&t32) {
					let mut t33 = t32;
					loop {
						(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t33, x5, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
						let t34 = splat(6u32);
						res = bsl_r(t33, t34, res);
						live = live & !t33;
						t33 = t33 & live;
						if any(&t33) {
							let t35 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							t33 = t33 & t35;
						}
						if !any(&t33) { break; }
					}
				}
				if any(&live) {
					let t36 = i860bfbfeb8515542(l, lid0, live, &mut (*x0), x2, 28u32);
					let t37 = cne_r(t36, t10);
					let t38 = live & t37;
					if any(&t38) {
						let mut t39 = t38;
						loop {
							(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t39, x2, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
							let t40 = splat(7u32);
							res = bsl_r(t39, t40, res);
							live = live & !t39;
							t39 = t39 & live;
							if any(&t39) {
								let t41 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								t39 = t39 & t41;
							}
							if !any(&t39) { break; }
						}
					}
					if any(&live) {
						let mut t42 = live;
						loop {
							x9 = i84d31ea10e7221d1(l, lid0, t42, &mut (*x0), x5, &mut x8, &mut (*x3));
							let t43 = cne_r(x9, t10);
							let t44 = t42 & t43;
							{
								res = bsl_r(t44, x9, res);
								live = live & !t44;
							}
							t42 = t42 & live;
							if any(&t42) {
								let t45 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								t42 = t42 & t45;
							}
							if !any(&t42) { break; }
						}
						if any(&live) {
							let t46 = cat_w(lo(x2), Z2);
							let t47 = splat64(0i64 as u64);
							i291dc1c62342b9aa(l, lid0, live, x1b, x1i, 0u32, (*x0)[22], t46, x8, t47, t47, t47);
							x10 = i860bfbfeb8515542(l, lid0, live, &mut (*x0), x5, 30u32);
							let t48 = cne_r(x10, t10);
							let t49 = live & t48;
							if any(&t49) {
								let mut t50 = t49;
								loop {
									let t51 = splat((-1i32) as u32);
									let t52 = splat((-1i32) as u32);
									x11 = i8e88928ebc58f560(l, lid0, t50, &mut (*x0), x1b, x1i, x2, t51, t52, x10, &mut (*x3));
									let t53 = cne_r(x11, t10);
									let t54 = t50 & t53;
									{
										res = bsl_r(t54, x11, res);
										live = live & !t54;
									}
									t50 = t50 & live;
									if any(&t50) {
										let t55 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
										t50 = t50 & t55;
									}
									if !any(&t50) { break; }
								}
							}
							if any(&live) {
								x12 = i860bfbfeb8515542(l, lid0, live, &mut (*x0), x2, 27u32);
								let t56 = ceq_r(x12, t10);
								let t57 = live & t56;
								{
									res = bsl_r(t57, t10, res);
									live = live & !t57;
								}
								if any(&live) {
									let t58 = i99a4191c8c8b927e(l, lid0, live, &mut (*x0), x12);
									let t59 = splat(23u32);
									let t60 = cne_r(t58, t59);
									let t61 = live & t60;
									if any(&t61) {
										let mut t62 = t61;
										loop {
											(*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0] = bsl_r(t62, x12, (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[0]);
											let t63 = splat(8u32);
											res = bsl_r(t62, t63, res);
											live = live & !t62;
											t62 = t62 & live;
											if any(&t62) {
												let t64 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
												t62 = t62 & t64;
											}
											if !any(&t62) { break; }
										}
									}
									if any(&live) {
										x13 = splat(0i32 as u32);
										x14 = id7b78e7d020d5b1a(l, lid0, live, &mut (*x0), x12);
										let mut t65 = live;
										loop {
											let t66 = cne_r(x14, t10);
											t65 = t65 & t66;
											if !any(&t65) { break; }
											let mut t67 = Z2;
											let t68 = i316d2a12fcf9c57d(l, lid0, t65, &mut (*x0), x14);
											let t69 = !t68;
											let t70 = t65 & t69;
											if any(&t70) {
												t67 = t67 | t70;
											}
											let t71: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t65[r], live[r]), t67[r])));
											if any(&t71) {
												let mut t72 = t71;
												loop {
													let t73 = splat((-1i32) as u32);
													x16 = i75803de1237530d7(l, lid0, t72, &mut (*x0), x1b, x1i, x2, x13, t73, x14, &mut x15, &mut (*x3));
													let t74 = cne_r(x16, t10);
													let t75 = t72 & t74;
													{
														res = bsl_r(t75, x16, res);
														live = live & !t75;
													}
													t72 = t72 & live;
													if any(&t72) {
														let t76 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
														t72 = t72 & t76;
													}
													if !any(&t72) { break; }
												}
												let t77: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t71[r], live[r]), t67[r])));
												if any(&t77) {
													let t78 = cne_r(x15, t10);
													let t79 = t77 & t78;
													if any(&t79) {
														let mut t80 = t79;
														loop {
															x17 = ife46589ee2e49917(l, lid0, t80, &mut (*x0), x1b, x1i, x2, x13, x15, &mut (*x3));
															let t81 = cne_r(x17, t10);
															let t82 = t80 & t81;
															{
																res = bsl_r(t82, x17, res);
																live = live & !t82;
															}
															t80 = t80 & live;
															if any(&t80) {
																let t83 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
																t80 = t80 & t83;
															}
															if !any(&t80) { break; }
														}
													}
													let t84: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t77[r], live[r]), t67[r])));
													if any(&t84) {
														let t85 = x13;
														x13 = x13 - t84;
													}
												}
											}
											let t86 = t65 & live;
											let t87 = i9c7fe64791786153(l, lid0, t86, &mut (*x0), x12, x14);
											x14 = bsl_r(t86, t87, x14);
											t65 = t65 & live;
										}
										if any(&live) {
											res = bsl_r(live, t10, res);
											live = live & !live;
										}
									}
								}
							}
						}
					}
				}
			}
		}
	}
	res
}

/// `ukl_tg_agree`.
pub(super) unsafe fn ie582e0d07ffefe09(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: u32, arg8: *const u8) -> u32 {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = iota(x1);
	let t1 = Z2;
	let t2 = ceq_r(t0, t1);
	let t3 = live & t2;
	{
		let t4 = bits(&t3);
		if t4 != 0 {
		    let j = 31 - t4.leading_zeros() as usize;
		    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(x0)[j]);
		}
	}
	i07563fa947a53de0(l, lid0, live);
	x3 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	i07563fa947a53de0(l, lid0, live);
	res = x3;
	return res;
}

/// `wv_map_holds`.
pub(super) unsafe fn ie5be04454fa57d12(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2b: *const u8, x2i: u32, x3: R<2>, x4: R<2>, x5: &mut [R<4>; 16], x6: R<2>) -> R<2> {
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10] = [Z2; 4];
	let mut x12 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(268435455u32);
	let t1 = x4 & t0;
	let t2 = splat(1u32);
	x7 = t1 - t2;
	let t3 = splat(2147483648u32);
	let t4 = x4 & t3;
	let t5 = Z2;
	let t6 = cne_r(t4, t5);
	let t7 = live & t6;
	if any(&t7) {
		let t8 = iota(x2i);
		let t9 = ix_on(t7, t8);
		let t10 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t9, 120);
		let t11 = splat(8u32);
		let t12 = t11 * x7;
		let t13 = t12 + t5;
		let t14 = splat(4u32);
		let t15 = t14 * t13;
		let t16 = splat(480u32);
		let t17 = t16 + t15;
		let t18: R<2> = lo(t17);
		let t19 = t10 + cat_w(t18, Z2);
		x8 = lda_u32(t19, t7);
		let t20: R<2>;
		let t21 = bits(&t7);
		if t21.count_ones() <= 2 {
			let t22 = words4(x1);
			let t23 = words2(x8);
			let mut t24 = [0u32; 8];
			let mut t25 = t21;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t22[8 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8, t23[j], 2u32);
				t24[j] = t26;
			}
			t20 = regs2(t24);
		} else {
			t20 = iac98e9ce7091c25a(l, lid0, t7, x1, x8, 2u32);
		}
		x9 = t20;
		let t27 = ix_on(t7, t8);
		let t28 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t27, 120);
		let t29 = t11 * x7;
		let t30 = t29 + t2;
		let t31 = t14 * t30;
		let t32 = t16 + t31;
		let t33: R<2> = lo(t32);
		let t34 = t28 + cat_w(t33, Z2);
		x10 = lda_u32(t34, t7);
		x11 = 0u32;
		let mut t35 = t7;
		loop {
			let t36 = splat(x11);
			let t37 = clt_r(t36, x6);
			t35 = t35 & t37;
			if !any(&t35) { break; }
			let t38 = splat(x11);
			let t39 = i475c2383d8ba51d9(l, lid0, t35, x0, x1, x8, x9, x10, t38);
			let t40 = (x11 as u64).wrapping_mul(8u64) as usize / 8;
			let t41 = ne64(t39, (*x5)[t40]);
			let t42 = t35 & t41;
			{
				let t43 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t42, t43, res);
				live = live & !t42;
			}
			let t44 = t35 & live;
			let t45 = x11;
			x11 = x11.wrapping_add(1u32);
			t35 = t35 & live;
		}
		let t46 = t7 & live;
		if any(&t46) {
			let t47 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t46, t47, res);
			live = live & !t46;
		}
	}
	if any(&live) {
		let t48: R<4>;
		let t49 = bits(&live);
		if t49.count_ones() <= 2 {
			let t50 = words4(x0);
			let t51 = words2(x3);
			let mut t52 = [0u32; 16];
			let mut t53 = t49;
			while t53 != 0 {
				let j = t53.trailing_zeros() as usize;
				t53 &= t53 - 1;
				let t54 = iec06a9e3618a3b3a(l, lid0, splat(u32::MAX), ((t50[8 + j] as u64) << 32 | t50[j] as u64) as usize as *const u8, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t51[j]);
				let t55: u64 = t54 as usize as u64;
				t52[j] = t55 as u32;
				t52[8 + j] = (t55 >> 32) as u32;
			}
			t48 = regs4(t52);
		} else {
			t48 = i267111b96051d50f(l, lid0, live, x0, x2b, x2i, x3);
		}
		x12 = t48;
		let t56 = addrs_w(x12, live);
		x13 = 0u32;
		let mut t57 = live;
		loop {
			let t58 = splat(x13);
			let t59 = clt_r(t58, x6);
			t57 = t57 & t59;
			if !any(&t57) { break; }
			let t60: R<4>;
			let t61 = bits(&t57);
			if t61.count_ones() <= 2 {
				let t62 = words4(x12);
				let t63 = words2(x7);
				let mut t64 = [0u32; 16];
				let mut t65 = t61;
				while t65 != 0 {
					let j = t65.trailing_zeros() as usize;
					t65 &= t65 - 1;
					let t66 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t62[8 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8, t63[j], x13);
					let t67: u64 = t66 as u64;
					t64[j] = t67 as u32;
					t64[8 + j] = (t67 >> 32) as u32;
				}
				t60 = regs4(t64);
			} else {
				let t68 = splat(x13);
				t60 = i1c5ec8f209decd30(l, lid0, t57, x12, x7, t68);
			}
			let t69 = (x13 as u64).wrapping_mul(8u64) as usize / 8;
			let t70 = ne64(t60, (*x5)[t69]);
			let t71 = t57 & t70;
			{
				let t72 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t71, t72, res);
				live = live & !t71;
			}
			let t73 = t57 & live;
			let t74 = x13;
			x13 = x13.wrapping_add(1u32);
			t57 = t57 & live;
		}
		if any(&live) {
			let t75 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t75, res);
			live = live & !live;
		}
	}
	res
}

/// `po_cost`.
pub(super) unsafe fn ie5ca3500dbe54e61(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 48);
	let t3 = splat64(65536u64);
	let t4 = ifa48334e9f5ddb03(l, lid0, live, t2, t3);
	let t5 = ix_on(live, t0);
	let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 48);
	res = i439aef31cc1a78b9(l, lid0, live, t4, t6);
	return res;
}

/// `layer_kills`.
pub(super) unsafe fn ie6024811b42918d3(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: R<2>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a2: *const u8 = (x0.wrapping_add(72usize) as *const *const u8).read_unaligned();
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 6];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = ib2681b627c3889d7(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4: R<2>;
		let t5 = bits(&live);
		if t5.count_ones() <= 2 {
			let mut t6 = [0u32; 8];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), a0);
				t6[j] = t8;
			}
			t4 = regs2(t6);
		} else {
			let t9 = i155e2e3d3c310fd2(l, lid0, live, a0);
			t4 = splat(t9);
		}
		let t10: R<4>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let t12 = words2(x3);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), a1, t12[j], 5u32);
				t13[j] = vgetq_lane_u32::<0>(t15[0]);
				t13[8 + j] = vgetq_lane_u32::<0>(t15[2]);
			}
			t10 = regs4(t13);
		} else {
			let t16 = splat64(a1 as usize as u64);
			let t17 = splat(5u32);
			t10 = iafb2cfadabd7f763(l, lid0, live, t16, x3, t17);
		}
		let t18: R<2> = lo(t10);
		x4 = t4 + t18;
		let t19: R<4>;
		let t20 = bits(&live);
		if t20.count_ones() <= 2 {
			let t21 = words2(x3);
			let mut t22 = [0u32; 16];
			let mut t23 = t20;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), a1, t21[j], 3u32);
				t22[j] = vgetq_lane_u32::<0>(t24[0]);
				t22[8 + j] = vgetq_lane_u32::<0>(t24[2]);
			}
			t19 = regs4(t22);
		} else {
			let t25 = splat64(a1 as usize as u64);
			let t26 = splat(3u32);
			t19 = iafb2cfadabd7f763(l, lid0, live, t25, x3, t26);
		}
		x5 = lo(t19);
		x6 = x4;
		x7 = x4 + x5;
		let mut t27 = live;
		loop {
			let t28 = clt_r(x6, x7);
			t27 = t27 & t28;
			if !any(&t27) { break; }
			let t29 = x6 + x7;
			x8 = R(core::array::from_fn(|r| vshlq_u32(t29[r], vdupq_n_s32(-1))));
			ied0335fec0661bcb(l, lid0, t27, a2, 1u32);
			let t30: R<4>;
			let t31 = bits(&t27);
			if t31.count_ones() <= 2 {
				let t32 = words2(x8);
				let mut t33 = [0u32; 16];
				let mut t34 = t31;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					let t35 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), a0, t32[j], 1u32);
					t33[j] = vgetq_lane_u32::<0>(t35[0]);
					t33[8 + j] = vgetq_lane_u32::<0>(t35[2]);
				}
				t30 = regs4(t33);
			} else {
				let t36 = splat64(a0 as usize as u64);
				let t37 = splat(1u32);
				t30 = iafb2cfadabd7f763(l, lid0, t27, t36, x8, t37);
			}
			let t38: R<2> = lo(t30);
			let t39 = clt_r(t38, x2);
			let t40 = t27 & t39;
			{
				let t41 = splat(1u32);
				let t42 = x8 + t41;
				x6 = bsl_r(t40, t42, x6);
			}
			let t43 = t27 & !t39;
			{
				x7 = bsl_r(t43, x8, x7);
			}
		}
		let t44 = x4 + x5;
		let t45 = clt_r(x6, t44);
		let t46 = live & t45;
		let mut t47: R<2> = t45;
		if any(&t46) {
			let t48: R<4>;
			let t49 = bits(&t46);
			if t49.count_ones() <= 2 {
				let t50 = words2(x6);
				let mut t51 = [0u32; 16];
				let mut t52 = t49;
				while t52 != 0 {
					let j = t52.trailing_zeros() as usize;
					t52 &= t52 - 1;
					let t53 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), a0, t50[j], 1u32);
					t51[j] = vgetq_lane_u32::<0>(t53[0]);
					t51[8 + j] = vgetq_lane_u32::<0>(t53[2]);
				}
				t48 = regs4(t51);
			} else {
				let t54 = splat64(a0 as usize as u64);
				let t55 = splat(1u32);
				t48 = iafb2cfadabd7f763(l, lid0, t46, t54, x6, t55);
			}
			let t56: R<2> = lo(t48);
			let t57 = ceq_r(t56, x2);
			t47 = bsl_r(t46, t57, t47);
		}
		res = bsl_r(live, t47, res);
		live = live & !live;
	}
	res
}

/// `phase_seal`.
pub(super) unsafe fn ie694459689eb8cf9(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8) {
    let a0: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
    let a2: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a3: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x4 = (a0.wrapping_add(8usize) as *const u32).read_unaligned();
	x5 = 0u32;
	x6 = 0u32;
	if ((x4) == (0u32)) {
		let t0 = i120d37b0b793a85f(l, lid0, live, x0, x2);
		x5 = id0f7700759e2e227(l, lid0, live, t0.as_ptr());
		let t1 = ieae8c45a690e4b58(l, lid0, live, x2);
		x6 = iab27b13fd62717fc(l, lid0, live, x2, t1);
		(x2.wrapping_add(360usize) as *mut u32).write_unaligned(x5);
		(x2.wrapping_add(364usize) as *mut u32).write_unaligned(x6);
		let t2 = i9d514009506246fc(l, lid0, live, x2);
		let t3 = iab27b13fd62717fc(l, lid0, live, x2, t2);
		(x2.wrapping_add(368usize) as *mut u32).write_unaligned(t3);
		(x2.wrapping_add(376usize) as *mut u64).write_unaligned((a0.wrapping_add(40usize) as *const u64).read_unaligned());
		let t4: u64;
		if ((a1) != (4294967295u32)) {
			let t5 = if760e5411abc21d8(l, lid0, live, a2, a1);
			t4 = (t5.wrapping_add(384usize) as *const u64).read_unaligned();
		} else {
			t4 = 0u64;
		}
		(x2.wrapping_add(384usize) as *mut u64).write_unaligned((a0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add(t4));
		(x2.wrapping_add(332usize) as *mut u32).write_unaligned(2u32);
	}
	if ((x3) == (((0u64) as u64 as usize as *const u8))) {
		return;
	}
	(x3.wrapping_add(320usize) as *mut u64).write_unaligned(56u64);
	(x3.wrapping_add(328usize) as *mut u64).write_unaligned(x4 as u64);
	let t6 = i09079509f58307b1(l, lid0, live, x1);
	(x3.wrapping_add(336usize) as *mut u64).write_unaligned(t6 as u64);
	(x3.wrapping_add(344usize) as *mut u64).write_unaligned(x5 as u64);
	(x3.wrapping_add(352usize) as *mut u64).write_unaligned(x6 as u64);
	let t7: u32;
	if ((x4) == (0u32)) {
		t7 = i068e497978ae1f36(l, lid0, live, a2, a1, x5.wrapping_add(x6));
	} else {
		t7 = 0u32;
	}
	(x3.wrapping_add(360usize) as *mut u64).write_unaligned(t7 as u64);
	let t8 = ib982d6185cf64269(l, lid0, live, a3);
	(x3.wrapping_add(368usize) as *mut u64).write_unaligned(t8 as u64);
}

/// `wave_retract_scan_items_inner`.
pub(super) unsafe fn ie69891b56793a53c(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					ie526d3dee86cc62b(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<2>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = regs2(t9);
					t6 = !t7;
				}
				x10 = t6;
				let t12 = x10 & live;
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z2;
				let t14 = live & x10;
				let t15 = live & !x10;
				if any(&t14) {
					let t16: R<2>;
					let t17 = bits(&t14);
					if t17.count_ones() <= 2 {
						let mut t18 = [0u32; 8];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = icafd5679984919d8(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = icafd5679984919d8(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = bsl_r(t14, t16, t13);
				}
				{
					t13 = bsl_r(t15, t1, t13);
				}
				let t30 = bits(&live);
				let t31 = words2(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					if86a1b14a932516f(l, lid0, x8, x3, t31[j]);
				}
				let t33 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t34 = bits(&live);
			let mut t35 = t34;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				i8a5db54fa690bdfb(l, lid0, arg5, x3);
			}
		}
	}
}

/// `atoms_find`.
pub(super) unsafe fn ie69e4b38b9e0f029(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<4>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i0770a6795668aa05(l, lid0, live, x0, 0u32);
	let t0 = i0770a6795668aa05(l, lid0, live, x0, 32u32);
	x4 = x3.wrapping_add(t0);
	x5 = i0770a6795668aa05(l, lid0, live, x0, 48u32);
	x6 = ib161abb0e61ee47a(l, lid0, live, x0, 80u32, 8u32);
	let t1 = shr64(x2, 32u64 as u32);
	x7 = lo(t1);
	let t2: R<2> = lo(x2);
	let t3 = splat(x5);
	x8 = t2 & t3;
	't4: loop {
		if !true { break; }
		let t5 = splat(8u32);
		let t6 = t5 * x8;
		let t7 = splat(x6);
		let t8 = t7 + t6;
		let t9 = ix_on(live, t8);
		x9 = ld_u32(a0 as *const u8, t9, 1);
		let t10 = Z2;
		let t11 = ceq_r(x9, t10);
		let t12 = t11 & live;
		if any(&t12) {
			res = splat(4294967295u32);
			return res;
		}
		let t13 = splat(1u32);
		x10 = x9 - t13;
		let t14 = t5 * x8;
		let t15 = splat(x6);
		let t16 = t15 + t14;
		let t17 = splat(4u32);
		let t18 = t16 + t17;
		let t19 = ix_on(live, t18);
		let t20 = ld_u32(a0 as *const u8, t19, 1);
		let t21 = ceq_r(t20, x7);
		let t22 = splat(x3);
		let t23 = cge_r(x10, t22);
		let t24 = t21 & t23;
		let t25 = splat(x4);
		let t26 = clt_r(x10, t25);
		let t27 = t24 & t26;
		let t28 = live & t27;
		let mut t29: R<2> = t27;
		if any(&t28) {
			let t30 = splat(x3);
			let t31 = x10 - t30;
			let t32: R<2>;
			let t33 = bits(&t28);
			if t33.count_ones() <= 2 {
				let t34 = words2(t31);
				let mut t35 = [0u32; 8];
				let mut t36 = t33;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					let t37 = i99e4c972ca5a8ad3(l, lid0, splat(u32::MAX), x0, t34[j], x1);
					t35[j] = vgetq_lane_u32::<0>(t37[0]);
				}
				t32 = regs2(t35);
			} else {
				t32 = ie23573a2fb38bb3f(l, lid0, t28, x0, t31, x1);
			}
			t29 = bsl_r(t28, t32, t29);
		}
		let t38 = t29 & live;
		if any(&t38) {
			res = x10;
			return res;
		}
		let t39 = x8 + t13;
		let t40 = splat(x5);
		x8 = t39 & t40;
	}
	res
}

/// `phase_dscan`.
pub(super) unsafe fn ie6dc338a1aad12d7(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, arg8_x4: *const u8) {
	let mut x5: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let [mut x6, mut x9, mut x10_0, mut x10_8] = [Z4; 4];
	let mut live = splat(u32::MAX);
	let t0 = i09079509f58307b1(l, lid0, splat(u32::MAX), x0);
	x5 = t0.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	let t1 = splat64(0u64);
	x6 = t1;
	x7 = 0u32;
	loop {
		if !(x7 < x5) { break; }
		x8 = x2.wrapping_add(x7);
		let t2 = iota(x8);
		let t3 = splat(x5);
		let t4 = clt_r(t2, t3);
		let mut t5 = Z4;
		let t6 = !t4;
		if any(&t4) {
			let t7: R<4>;
			if (8u32) == 8u32 && ((x8.wrapping_mul(8u32).wrapping_add((x1.wrapping_add(12usize) as *const u32).read_unaligned())) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&t4) {
				let t8 = ((x1 as *const *const u8).read_unaligned() as *const u8).add((x8.wrapping_mul(8u32).wrapping_add((x1.wrapping_add(12usize) as *const u32).read_unaligned()) as usize) * 1);
				let t9 = vld2q_u32((t8 as *const u32).add(0));
				let t10 = vld2q_u32((t8 as *const u32).add(8));
				t7 = R([t9.0, t10.0, t9.1, t10.1]);
			} else {
				let mut t11 = Z4;
				if ((x8.wrapping_mul(8u32).wrapping_add((x1.wrapping_add(12usize) as *const u32).read_unaligned())) as u64) + 7 * ((8u32) as u64) <= u32::MAX as u64 && all(&t4) {
					let t12 = ((x1 as *const *const u8).read_unaligned() as *const u8).add((x8.wrapping_mul(8u32).wrapping_add((x1.wrapping_add(12usize) as *const u32).read_unaligned()) as usize) * 1);
					let t13 = (8u32 as usize) * 1;
					t11 = ldj_u64(|j| t12.add(j * t13) as *const u8);
				} else {
					let t14: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(8u32).wrapping_add((x1.wrapping_add(12usize) as *const u32).read_unaligned())), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32))));
					let t15 = ix_on(t4, t14);
					t11 = ld_u64((x1 as *const *const u8).read_unaligned() as *const u8, t15, 1);
				}
				t7 = t11;
			}
			t5 = bsl_w(t4, t7, t5);
		}
		{
			t5 = bsl_w(t6, t1, t5);
		}
		x9 = t5;
		let t16 = i24f7515e5b43807d(l, lid0, x9, x2, x3, arg8_x4);
		let t17 = iota(0u32);
		x10_0 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t17, 16);
		x10_8 = ld_u64((t16.as_ptr() as *const u8).wrapping_add(8) as *const u8, t17, 16);
		if (((x8) as u64 + 7) <= u32::MAX as u64 && ((x8) as u64) >= ((x5) as u64)) {
		} else if ((x8) as u64 + 7) < ((x5) as u64) {
			let t18 = x6 + x10_0;
			let t19: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(8u32).wrapping_add((x1.wrapping_add(12usize) as *const u32).read_unaligned())), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32))));
			let t20 = words2(t19);
			stjf_u64(t18, |j| ((x1 as *const *const u8).read_unaligned() as *mut u8).add(t20[j] as usize * 1));
		} else {
			let t21 = splat(x5);
			let t22 = clt_r(t2, t21);
			let t23 = live & t22;
			{
				let t24 = x6 + x10_0;
				let t25: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x8.wrapping_mul(8u32).wrapping_add((x1.wrapping_add(12usize) as *const u32).read_unaligned())), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(8u32))));
				let t26 = words2(t25);
				stj_u64(t23, t24, |j| ((x1 as *const *const u8).read_unaligned() as *mut u8).add(t26[j] as usize * 1));
			}
		}
		x6 = x6 + x10_8;
		x7 = x7.wrapping_add(x3);
	}
	if (((x2) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x2) as u64) || ((0u32) as u64) > ((x2) as u64 + 7))) {
		return;
	} else {
		let t27 = iota(x2);
		let t28 = Z2;
		let t29 = cne_r(t27, t28);
		let t30 = live & t29;
		{
			live = live & !t30;
		}
		if any(&live) {
			let t31 = words4(x6);
			let t32 = bits(&live);
			if t32 != 0 { let j = 31 - t32.leading_zeros() as usize; ((x1 as *const *const u8).read_unaligned().wrapping_add(((x1.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_add(8u32.wrapping_mul(x5)) as u64) as usize) as *mut u64).write_unaligned((t31[8 + j] as u64) << 32 | t31[j] as u64); }
			let t33 = words4(x6);
			let t34 = bits(&live);
			if t34 != 0 { let j = 31 - t34.leading_zeros() as usize; ((x0 as *const *const u8).read_unaligned().wrapping_add(40usize) as *mut u64).write_unaligned((t33[8 + j] as u64) << 32 | t33[j] as u64); }
		}
	}
}

/// `sk_remove`.
pub(super) unsafe fn ie6e0bcc41fc15828(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, mut x2: u64) {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u64 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x4, mut x5, mut x11, mut x12] = [Z2; 4];
	let mut x3 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	let t0: u64;
	if ((x2) < ((x0 as *const u64).read_unaligned())) {
		t0 = x2;
	} else {
		t0 = (x0 as *const u64).read_unaligned();
	}
	x2 = t0;
	if ((x2) == (0u64)) {
		return;
	}
	x3 = ia759442367c80db3(l, lid0, live, x1);
	x4 = id3920262b53e903a(l, lid0, live, x3);
	x5 = i43d0fbee369d1fce(l, lid0, live, x3);
	i1893de426340f050(l, lid0, live, x0, x3, (x2 as i64).wrapping_neg());
	(x0 as *mut u64).write_unaligned((x0 as *const u64).read_unaligned().wrapping_sub(x2));
	if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (2u64)) {
		i5e79fc73b24d01df(l, lid0, live, x0, x1, x2);
	} else {
		if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (1u64)) {
			ifbf9035fa4b2c381(l, lid0, live, x0, x1, x2);
		} else {
			if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (0u64)) {
				let t1 = i69fb0dbee3ba0dd2(l, lid0, live, x0, x1, x2 as i64);
				let t2 = ne64(t1, splat64(0i64 as u64));
				let t3 = live & t2;
				{
					live = live & !t3;
				}
				if any(&live) {
					x6 = 0u32;
					loop {
						if !(x6 < 256u32) { break; }
						(x0.wrapping_add(80usize).wrapping_add((x6 as u64) as usize) as *mut u8).write_unaligned(0u8);
						let t4 = x6;
						x6 = x6.wrapping_add(1u32);
					}
					x7 = 0u32;
					't5: loop {
						if !((x7 as u64) < (x0.wrapping_add(16usize) as *const u64).read_unaligned()) { break; }
						't6: {
							if (((x0.wrapping_add(1360usize).wrapping_add((((x7) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) <= (0i64)) {
								break 't6;
							}
							let t7: i64 = (x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
							x8 = i82d5e9f9a24ae36f(l, lid0, live, t7);
							x9 = i9c95cad1ff42e2de(l, lid0, live, x8);
							x10 = i57e3d928ef3cb995(l, lid0, live, x8);
							if ((x10) > ((((x0.wrapping_add(80usize).wrapping_add(((x9) as u64) as usize) as *const u8).read_unaligned()) as u32))) {
								(x0.wrapping_add(80usize).wrapping_add((x9 as u64) as usize) as *mut u8).write_unaligned(x10 as u8);
							}
						}
						let t8 = x7;
						x7 = x7.wrapping_add(1u32);
					}
				}
			} else {
				x11 = ib0878767ac240d2f(l, lid0, live, x4, x5);
				let t9 = ix_on(live, x11);
				let t10 = x0.wrapping_add(51536usize) as *const u32;
				let mut t11 = Z2;
				let t12 = words2(t9);
				t11 = ldj_u32(|j| t10.add(t12[j] as usize) as *const u8);
				let t13 = splat(x2 as u32);
				let t14 = cgt_r(t11, t13);
				let mut t15 = Z2;
				let t16 = live & t14;
				let t17 = live & !t14;
				if any(&t16) {
					let t18 = ix_on(t16, x11);
					let t19 = x0.wrapping_add(51536usize) as *const u32;
					let mut t20 = Z2;
					let t21 = words2(t18);
					t20 = ldj_u32(|j| t19.add(t21[j] as usize) as *const u8);
					let t22 = splat(x2 as u32);
					let t23 = t20 - t22;
					t15 = bsl_r(t16, t23, t15);
				}
				{
					let t24 = Z2;
					t15 = bsl_r(t17, t24, t15);
				}
				let t25 = words2(x11);
				stj_u32(live, t15, |j| (x0.wrapping_add(51536usize) as *mut u32).add(t25[j] as usize) as *mut u8);
				let t26 = splat(32u32);
				let t27 = clt_r(x5, t26);
				let mut t28 = Z2;
				let t29 = live & t27;
				let t30 = live & !t27;
				{
					t28 = bsl_r(t29, x5, t28);
				}
				{
					t28 = bsl_r(t30, t26, t28);
				}
				x12 = t28;
				let t31 = ix_on(live, x11);
				let t32 = x0.wrapping_add(51536usize) as *const u32;
				let mut t33 = Z2;
				let t34 = words2(t31);
				t33 = ldj_u32(|j| t32.add(t34[j] as usize) as *const u8);
				let t35 = Z2;
				let t36 = ceq_r(t33, t35);
				let t37 = ix_on(live, x4);
				let t38 = ld_u8(x0.wrapping_add(80usize) as *const u8, t37, 1);
				let t39 = cge_r(x12, t38);
				let t40 = t36 & t39;
				let t41 = live & t40;
				if any(&t41) {
					let t42 = i8023114378e37f59(l, lid0, t41, x0, x4);
					let t43 = words2(x4);
					stj_u8(t41, t42, |j| (x0.wrapping_add(80usize) as *mut u8).add(t43[j] as usize * 1));
				}
			}
		}
	}
}

/// `chains_names_items_n`.
#[inline]
pub(super) unsafe fn ie72d2c5fae4a2480(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `wv_bound`.
pub(super) unsafe fn ie73a3ab2f55d8924(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: u32, x9: R<2>, x10: u32) -> R<2> {
    let a0: *const u8 = (x6.wrapping_add(24usize) as *const *const u8).read_unaligned();
	let mut x13: u32 = 0;
	let [mut x11, mut x12, mut x14, mut x15] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	x11 = i57573a10148c7564(l, lid0, live, t0, x9);
	let t1 = i9bf1d2051ef4eca5(l, lid0, live, x11);
	let t2 = live & t1;
	if any(&t2) {
		let t3 = splat64(0u64);
		let t4 = Z2;
		let t5 = i55f3b3904fb96572(l, lid0, t2, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, t3, t4);
		res = bsl_r(t2, t5, res);
		live = live & !t2;
	}
	if any(&live) {
		let t6: R<2>;
		let t7 = bits(&live);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 0u32);
				t8[j] = t10;
			}
			t6 = regs2(t8);
		} else {
			let t11 = splat64(x7 as usize as u64);
			let t12 = iota(x8);
			let t13 = Z2;
			t6 = i3440cf059c1b5924(l, lid0, live, t11, t12, t13);
		}
		let t14 = ix_on(live, t6);
		let t15 = ld_u32(x7 as *const u8, t14, 1);
		let t16: R<2>;
		let t17 = bits(&live);
		if t17.count_ones() <= 2 {
			let t18 = words2(t15);
			let mut t19 = [0u32; 8];
			let mut t20 = t17;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = ib7c12dc98e9d51e0(l, lid0, splat(u32::MAX), x1, t18[j]);
				t19[j] = t21;
			}
			t16 = regs2(t19);
		} else {
			t16 = i4d09d2c046d1e3a3(l, lid0, live, x1, t15);
		}
		let t22 = Z2;
		let t23 = ceq_r(t16, t22);
		let t24 = live & t23;
		if any(&t24) {
			let t25 = splat(3u32);
			let t26 = ceq_r(x11, t25);
			let t27 = splat(4u32);
			let t28 = ceq_r(x11, t27);
			let t29 = t26 | t28;
			let t30 = t24 & t29;
			{
				let t31 = splat(1u32);
				res = bsl_r(t30, t31, res);
				live = live & !t30;
			}
			let t32 = t24 & live;
			if any(&t32) {
				let t33 = splat(1u32);
				let t34 = cne_r(x11, t33);
				let t35 = splat(2u32);
				let t36 = cne_r(x11, t35);
				let t37 = t34 & t36;
				let t38 = t32 & t37;
				if any(&t38) {
					let t39 = splat64(0u64);
					let t40 = i55f3b3904fb96572(l, lid0, t38, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, t39, t22);
					res = bsl_r(t38, t40, res);
					live = live & !t38;
				}
				let t41 = t32 & live;
				if any(&t41) {
					let t42: R<2>;
					let t43 = bits(&t41);
					if t43.count_ones() <= 2 {
						let mut t44 = [0u32; 8];
						let mut t45 = t43;
						while t45 != 0 {
							let j = t45.trailing_zeros() as usize;
							t45 &= t45 - 1;
							let t46 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 1u32);
							t44[j] = t46;
						}
						t42 = regs2(t44);
					} else {
						let t47 = splat64(x7 as usize as u64);
						let t48 = iota(x8);
						t42 = i3440cf059c1b5924(l, lid0, t41, t47, t48, t33);
					}
					let t49 = ix_on(t41, t42);
					x12 = ld_u32(x7 as *const u8, t49, 1);
					let t50 = ia258e27c05138de0(l, lid0, t41, arg0, x2, x12, x3, a0);
					let t51: R<4>;
					let t52 = bits(&t41);
					if t52.count_ones() <= 2 {
						let t53 = words2(x12);
						let mut t54 = [0u32; 16];
						let mut t55 = t52;
						while t55 != 0 {
							let j = t55.trailing_zeros() as usize;
							t55 &= t55 - 1;
							let t56 = i3fb2d955a343f832(l, lid0, splat(u32::MAX), x2, t53[j]);
							let t57: u64 = t56 as u64;
							t54[j] = t57 as u32;
							t54[8 + j] = (t57 >> 32) as u32;
						}
						t51 = regs4(t54);
					} else {
						t51 = i0f38248479890c42(l, lid0, t41, x2, x12);
					}
					let t58: R<2>;
					let t59 = bits(&t41);
					if t59.count_ones() <= 2 {
						let t60 = words4(t51);
						let t61 = words2(x9);
						let mut t62 = [0u32; 8];
						let mut t63 = t59;
						while t63 != 0 {
							let j = t63.trailing_zeros() as usize;
							t63 &= t63 - 1;
							let t64: *const u8 = ((t50.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
							let t65 = icc35528061379caa(l, lid0, x1, t64, ((t60[8 + j] as u64) << 32 | t60[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t61[j]);
							t62[j] = vgetq_lane_u32::<0>(t65[0]);
						}
						t58 = regs2(t62);
					} else {
						let t66 = iota(0u32);
						let t67: R<2> = R(core::array::from_fn(|r| vmulq_u32(t66[r], vdupq_n_u32(176))));
						let t68: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t66[r], vdupq_n_u32(176))));
						let t69 = cat_w(lo(t67), lo(t68));
						let t70 = splat64((t50.as_ptr() as *const u8) as usize as u64) + t69;
						let t71 = cat_w(lo(t70), hi(t70));
						t58 = i1d6218ec35952fbc(l, lid0, t41, x1, t71, t51, x7, x8, x9);
					}
					res = bsl_r(t41, t58, res);
					live = live & !t41;
				}
			}
		}
		if any(&live) {
			let t72 = splat(1u32);
			let t73 = ceq_r(x11, t72);
			let t74 = live & t73;
			if any(&t74) {
				let t75 = splat64(x4 as usize as u64);
				let t76 = iota(x8);
				let t77 = ic62722e6e7455203(l, lid0, t74, arg0, x1, t75, x7, t76, x6);
				let t78 = i6e2c083dc4d1a87d(l, lid0, t74, t77.as_ptr() as *const u8, 0u32, x9);
				res = bsl_r(t74, t78, res);
				live = live & !t74;
			}
			if any(&live) {
				let t79 = splat(2u32);
				let t80 = ceq_r(x11, t79);
				let t81 = live & t80;
				if any(&t81) {
					x14 = t22;
					x15 = t22;
					let t82 = splat64(x4 as usize as u64);
					let t83 = iota(x8);
					let t84 = ic62722e6e7455203(l, lid0, t81, arg0, x1, t82, x7, t83, x6);
					let t85 = t84.as_ptr() as *const u8;
					let t86 = i4c77a01dfc5ebdf9(l, lid0, t81, t85, 0u32, x9, &mut x14, &mut x15);
					res = bsl_r(t81, x14, res);
					live = live & !t81;
				}
				if any(&live) {
					let t87 = splat(3u32);
					let t88 = ceq_r(x11, t87);
					let t89 = splat(4u32);
					let t90 = ceq_r(x11, t89);
					let t91 = t88 | t90;
					let t92 = live & t91;
					{
						res = bsl_r(t92, t72, res);
						live = live & !t92;
					}
					if any(&live) {
						let t93 = splat64(0u64);
						let t94 = i55f3b3904fb96572(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, t93, t22);
						res = bsl_r(live, t94, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `ch_pv_head_arity`.
pub(super) unsafe fn ie756332fb99b4538(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2b: *const u8, x2i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(28u64 as usize) as *const u8, t1, 56);
	let t3 = Z2;
	let t4 = ceq_r(t2, t3);
	let t5 = live & t4;
	if any(&t5) {
		let t6 = ix_on(t5, t0);
		let t7 = ld_u64(x2b as *const u8, t6, 56);
		let t8 = ix_on(t5, t0);
		let t9 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t8, 56);
		let t10 = splat64(((-1i32) as i64) as u64);
		let t11 = splat64(((-1i32) as i64) as u64);
		let t12 = icfb3d2082cf714c9(l, lid0, t5, x0, t7, t9, t10, t11);
		res = bsl_r(t5, t12, res);
		live = live & !t5;
	}
	if any(&live) {
		let t13 = ix_on(live, t0);
		let t14 = ld_u32(x2b.wrapping_add(28u64 as usize) as *const u8, t13, 56);
		let t15 = splat(1u32);
		let t16 = ceq_r(t14, t15);
		let t17 = live & t16;
		if any(&t17) {
			let t18 = ix_on(t17, t0);
			let t19 = ld_u32(x2b.wrapping_add(32u64 as usize) as *const u8, t18, 56);
			let t20: R<2>;
			let t21 = bits(&t17);
			if t21.count_ones() <= 2 {
				let t22 = words2(t19);
				let mut t23 = [0u32; 8];
				let mut t24 = t21;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t22[j], 16u32);
					t23[j] = t25;
				}
				t20 = regs2(t23);
			} else {
				let t26 = splat64(x1 as usize as u64);
				t20 = i1d6107b802806e0e(l, lid0, t17, t26, t19, 16u32);
			}
			let t27: R<2>;
			let t28 = bits(&t17);
			if t28.count_ones() <= 2 {
				let t29 = words2(t20);
				let mut t30 = [0u32; 8];
				let mut t31 = t28;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32 = iad66f4e48ed3ecd0(l, lid0, splat(u32::MAX), t29[j]);
					t30[j] = t32;
				}
				t27 = regs2(t30);
			} else {
				t27 = i61ffaba85f7e2bd3(l, lid0, t17, t20);
			}
			res = bsl_r(t17, t27, res);
			live = live & !t17;
		}
		if any(&live) {
			let t33 = ix_on(live, t0);
			let t34 = ld_u32(x2b.wrapping_add(32u64 as usize) as *const u8, t33, 56);
			let t35: R<2>;
			let t36 = bits(&live);
			if t36.count_ones() <= 2 {
				let t37 = words2(t34);
				let mut t38 = [0u32; 8];
				let mut t39 = t36;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t37[j], 12u32);
					t38[j] = t40;
				}
				t35 = regs2(t38);
			} else {
				let t41 = splat64(x1 as usize as u64);
				t35 = i1d6107b802806e0e(l, lid0, live, t41, t34, 12u32);
			}
			let t42 = t35 + t15;
			res = bsl_r(live, t42, res);
			live = live & !live;
		}
	}
	res
}

/// `clif_t_ld`.
pub(super) unsafe fn ie75edc22f2c4ec81(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u64 {
	let mut x4: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x4 = i40f0a2e2ea178c11(l, lid0, live, x0, (x1 as u64).wrapping_add(x2 as u64), x3);
	let t0: u64;
	if ((x3) >= (8u32)) {
		t0 = x4;
	} else {
		let t1 = i344bf3fe82f86c8c(l, lid0, live, 8u32.wrapping_mul(x3));
		t0 = x4 & t1;
	}
	res = t0;
	return res;
}

/// `wv_proposed`.
pub(super) unsafe fn ie788b8319f7f9986(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<4>, x4: R<2>) -> R<2> {
	let mut x13 = [[0u8; 208]; 8];
	let mut x8: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x11, mut x12, mut x14] = [Z2; 8];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 120);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 120);
	let t5 = id903ea0259d66032(l, lid0, live, t4, x2);
	x5 = i1a46d011370c78c3(l, lid0, live, t2, t5);
	let t6 = ix_on(live, t0);
	let t7 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t6, 120);
	x6 = i781c451ddbdf025e(l, lid0, live, t7, x2);
	let t8 = Z2;
	x7 = t8;
	let t9 = ix_on(live, t0);
	let t10 = ld_u64(x0b as *const u8, t9, 120);
	let t11 = ix_on(live, t0);
	let t12 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t11, 120);
	let t13 = ix_on(live, t0);
	let t14 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 120);
	let t15 = ix_on(live, t0);
	let t16 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t15, 120);
	let t17 = ix_on(live, t0);
	let t18 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t17, 120);
	let t19 = ix_on(live, t0);
	let t20 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t19, 120);
	let t21 = ic0feac778f5355a9(l, lid0, live, t20, x1);
	let t22 = splat(4294967295u32);
	let t23 = i926b6ac31b2c1475(l, lid0, live, t10, t12, t14, t16, t18, x0b.wrapping_add(40u64 as usize), x0i, t21, t22, t8, t8, t8, t22);
	let t24 = ix_on(live, t0);
	let t25 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t24, 120);
	let t26 = ix_on(live, t0);
	let t27 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t26, 120);
	let t28 = ix_on(live, t0);
	let t29 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t28, 120);
	let t30 = splat(2u32);
	let t31 = i3440cf059c1b5924(l, lid0, live, t27, t29, t30);
	let t32: R<2> = lo(t31);
	let t33 = t25 + cat_w(t32, Z2);
	let t34 = lda_u32(t33, live);
	x9 = i8f09894f348f5fe2(l, lid0, live, t23.as_ptr() as *const u8, 0u32, x5, x6, t34);
	let t35 = ceq_r(x9, t22);
	let t36 = live & t35;
	{
		res = bsl_r(t36, t8, res);
		live = live & !t36;
	}
	if any(&live) {
		let t37 = splat(4u32);
		x10 = ceq_r(x6, t37);
		let t38 = ix_on(live, t0);
		let t39 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t38, 120);
		let t40: R<2>;
		let t41 = bits(&live);
		if t41.count_ones() <= 2 {
			let t42 = words4(t39);
			let t43 = words2(x5);
			let mut t44 = [0u32; 8];
			let mut t45 = t41;
			while t45 != 0 {
				let j = t45.trailing_zeros() as usize;
				t45 &= t45 - 1;
				let t46 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t42[8 + j] as u64) << 32 | t42[j] as u64) as usize as *const u8, t43[j], 2u32);
				t44[j] = t46;
			}
			t40 = regs2(t44);
		} else {
			t40 = iac98e9ce7091c25a(l, lid0, live, t39, x5, 2u32);
		}
		x11 = t40;
		let t47 = ceq_r(x11, t22);
		let t48 = x10 & t47;
		let t49 = live & t48;
		{
			res = bsl_r(t49, t8, res);
			live = live & !t49;
		}
		if any(&live) {
			let mut t50 = Z2;
			let t51 = live & x10;
			let t52 = live & !x10;
			if any(&t51) {
				let t53 = ix_on(t51, t0);
				let t54 = ld_u64(x0b as *const u8, t53, 120);
				let t55: R<2>;
				let t56 = bits(&t51);
				if t56.count_ones() <= 2 {
					let t57 = words4(t54);
					let t58 = words2(x11);
					let mut t59 = [0u32; 8];
					let mut t60 = t56;
					while t60 != 0 {
						let j = t60.trailing_zeros() as usize;
						t60 &= t60 - 1;
						let t61 = ifee354f3b36d2602(l, lid0, splat(u32::MAX), ((t57[8 + j] as u64) << 32 | t57[j] as u64) as usize as *const u8, t58[j]);
						t59[j] = vgetq_lane_u32::<0>(t61[0]);
					}
					t55 = regs2(t59);
				} else {
					t55 = icc4964c5f18c2c5d(l, lid0, t51, t54, x11);
				}
				t50 = bsl_r(t51, t55, t50);
			}
			{
				t50 = bsl_r(t52, t8, t50);
			}
			x12 = t50;
			let t62 = iea2271da19bdb293(l, lid0, live, t23.as_ptr() as *const u8, 0u32, x2, x5, x9);
			let t63 = words2(live);
			for j in 0..8 { if t63[j] != 0 { core::ptr::copy(((t62.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x13.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
			x14 = i57f635dfcafdb72d(l, lid0, live, x13.as_mut_ptr() as *const u8, 0u32);
			let mut t64 = live;
			loop {
				let t65 = cne_r(x14, t22);
				t64 = t64 & t65;
				if !any(&t64) { break; }
				let mut t66 = Z2;
				let t67 = t64 & x10;
				let mut t68: R<2> = x10;
				if any(&t67) {
					let t69 = cge_r(x14, x12);
					let t70 = t67 & !t69;
					let mut t71: R<2> = t69;
					if any(&t70) {
						let t72 = ix_on(t70, t0);
						let t73 = ld_u64(x0b as *const u8, t72, 120);
						let t74 = ifb4fe82a4a368ba3(l, lid0, t70, t73, x11, x14);
						let t75 = !t74;
						t71 = bsl_r(t70, t75, t71);
					}
					t68 = bsl_r(t67, t71, t68);
				}
				let t76 = t64 & t68;
				if any(&t76) {
					t66 = t66 | t76;
				}
				let t77: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t64[r], live[r]), t66[r])));
				if any(&t77) {
					let t78 = ibbd8566de4ae0561(l, lid0, t77, t23.as_ptr() as *const u8, 0u32, x2, x5, x9, x14);
					let t79 = !t78;
					let t80 = t77 & t79;
					if any(&t80) {
						t66 = t66 | t80;
					}
					let t81: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t77[r], live[r]), t66[r])));
					if any(&t81) {
						let t82 = ix_on(t81, t0);
						let t83 = ld_u64(x0b as *const u8, t82, 120);
						let t84 = ix_on(t81, t0);
						let t85 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t84, 120);
						let t86 = ix_on(t81, t0);
						let t87 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t86, 120);
						let t88 = ix_on(t81, t0);
						let t89 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t88, 120);
						let t90 = ix_on(t81, t0);
						let t91 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t90, 120);
						let t92 = ix_on(t81, t0);
						let t93 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t92, 120);
						let t94: R<2>;
						let t95 = bits(&t81);
						if t95.count_ones() <= 2 {
							let t96 = words4(t93);
							let t97 = words2(x1);
							let mut t98 = [0u32; 8];
							let mut t99 = t95;
							while t99 != 0 {
								let j = t99.trailing_zeros() as usize;
								t99 &= t99 - 1;
								let t100 = ia8c1ceacce0f0c69(l, lid0, splat(u32::MAX), ((t96[8 + j] as u64) << 32 | t96[j] as u64) as usize as *const u8, t97[j]);
								t98[j] = t100;
							}
							t94 = regs2(t98);
						} else {
							t94 = ic0feac778f5355a9(l, lid0, t81, t93, x1);
						}
						let t101 = i926b6ac31b2c1475(l, lid0, t81, t83, t85, t87, t89, t91, x0b.wrapping_add(40u64 as usize), x0i, t22, x2, x5, x9, x14, t94);
						let t102 = x4 + x7;
						let t103 = if92370a94b30f1e7(l, lid0, t81, t101.as_ptr() as *const u8, 0u32, x1, 0i32 != 0, x3, t102);
						let t104 = x7 + t103;
						x7 = bsl_r(t81, t104, x7);
					}
				}
				let t105 = t64 & live;
				let t106 = i57f635dfcafdb72d(l, lid0, t105, x13.as_mut_ptr() as *const u8, 0u32);
				x14 = bsl_r(t105, t106, x14);
			}
			res = bsl_r(live, x7, res);
			live = live & !live;
		}
	}
	res
}

/// `wave_semi_write_items_inner`.
pub(super) unsafe fn ie7e92b99d2907283(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					ie526d3dee86cc62b(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<2>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = regs2(t9);
					t6 = !t7;
				}
				x10 = t6;
				let t12 = x10 & live;
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z2;
				let t14 = live & x10;
				let t15 = live & !x10;
				if any(&t14) {
					let t16: R<2>;
					let t17 = bits(&t14);
					if t17.count_ones() <= 2 {
						let mut t18 = [0u32; 8];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = i61be20f1050b4d30(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i61be20f1050b4d30(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = bsl_r(t14, t16, t13);
				}
				{
					t13 = bsl_r(t15, t1, t13);
				}
				let t30 = bits(&live);
				let t31 = words2(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					if86a1b14a932516f(l, lid0, x8, x3, t31[j]);
				}
				let t33 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t34 = bits(&live);
			let mut t35 = t34;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				i8a5db54fa690bdfb(l, lid0, arg5, x3);
			}
		}
	}
}

/// `atom_is`.
pub(super) unsafe fn ie83aca704b3666ee(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2b: *const u8, x2i: u32) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 5];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = ib161abb0e61ee47a(l, lid0, live, x0, 88u32, 1u32);
	let t0 = Z2;
	let t1 = ceq_r(x1, t0);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		t2 = bsl_r(t3, t0, t2);
	}
	if any(&t4) {
		let t5 = splat(1u32);
		let t6 = x1 - t5;
		let t7: R<2>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = words2(t6);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i8789064763663711(l, lid0, splat(u32::MAX), x0, t9[j]);
				t10[j] = t12;
			}
			t7 = regs2(t10);
		} else {
			t7 = i85189773dee835a0(l, lid0, t4, x0, t6);
		}
		t2 = bsl_r(t4, t7, t2);
	}
	x4 = t2;
	x5 = i85189773dee835a0(l, lid0, live, x0, x1);
	let t13 = iota(x2i);
	let t14 = ix_on(live, t13);
	x6 = ld_u32(x2b.wrapping_add(8u64 as usize) as *const u8, t14, 32);
	let mut t15 = live;
	loop {
		let t16 = i65d3f2a85b7d1d24(l, lid0, t15, x2b, x2i, &mut x6, &mut x7);
		x8 = bsl_r(t15, t16, x8);
		let t17 = cne_r(t16, t0);
		let t18 = splat(4294967295u32);
		let t19 = cne_r(x8, t18);
		let t20 = t17 & t19;
		t15 = t15 & t20;
		if !any(&t15) { break; }
		x9 = 0u32;
		let mut t21 = t15;
		loop {
			let t22 = splat(x9);
			let t23 = clt_r(t22, x8);
			t21 = t21 & t23;
			if !any(&t21) { break; }
			let t24 = cge_r(x4, x5);
			let t25 = splat(x3);
			let t26 = t25 + x4;
			let t27 = ix_on(t21, t26);
			let t28 = ld_u8(a0 as *const u8, t27, 1);
			let t29: R<2> = R(core::array::from_fn(|r| vshlq_u32(x7[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))));
			let t30 = splat(255u32);
			let t31 = t29 & t30;
			let t32 = cne_r(t28, t31);
			let t33 = t24 | t32;
			let t34 = t21 & t33;
			{
				let t35 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t34, t35, res);
				live = live & !t34;
			}
			let t36 = t21 & live;
			let t37 = x9;
			x9 = x9.wrapping_add(1u32);
			let t38 = x4;
			x4 = x4 - t36;
			t21 = t21 & live;
		}
		t15 = t15 & live;
	}
	if any(&live) {
		let t39 = ceq_r(x8, t0);
		let t40 = ceq_r(x4, x5);
		let t41 = t39 & t40;
		res = bsl_r(live, t41, res);
		live = live & !live;
	}
	res
}

/// `delta_key_next_at`.
#[inline]
pub(super) unsafe fn ie86df168e04c778f(l: &Launch, lid0: u32, k: R<2>, x0: u64, x1: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	res = i0139c86ddb239e64(l, lid0, live, x0.wrapping_add(4u64.wrapping_mul((x1 as u64).wrapping_add(1u64))));
	return res;
}

/// `cache_index_one`.
pub(super) unsafe fn ie883873d3317f3e4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) {
	let mut x5: [R<2>; 4] = [Z2; 4];
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x2 = if6cfa2182ee8fe25(l, lid0, live, x0);
	x3 = ia472937c579aa773(l, lid0, live, x0);
	x4 = (x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	x6 = 0u32;
	loop {
		if !(x6 < 4u32) { break; }
		let t0 = i94d9672ba2518313(l, lid0, live, x0, x1, x6);
		let t1 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t2 = splat(t0);
		x5[t1] = bsl_r(live, t2, x5[t1]);
		let t3 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t4 = splat((x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned());
	let t5 = i7c18cd262a36a9ac(l, lid0, live, t4, x4, &mut x5);
	let t6 = splat(x2.wrapping_sub(1u32));
	x7 = t5 & t6;
	loop {
		let t7 = splat(4u32);
		let t8 = t7 * x7;
		let t9 = splat(x3);
		let t10 = t9 + t8;
		let t11 = ix_on(live, t10);
		let t12 = ld_u32(x0 as *const u8, t11, 1);
		let t13 = Z2;
		let t14 = cne_r(t12, t13);
		let t15 = t14 & live;
		if !any(&t15) { break; }
		let t16 = splat(1u32);
		let t17 = x7 + t16;
		let t18 = splat(x2.wrapping_sub(1u32));
		x7 = t17 & t18;
	}
	let t19 = splat(4u32);
	let t20 = t19 * x7;
	let t21 = splat(x3);
	let t22 = t21 + t20;
	let t23 = splat(x1);
	let t24 = words2(t22);
	stj_u32(live, t23, |j| (x0 as *mut u8).add(t24[j] as usize * 1));
	(x0.wrapping_add(368usize) as *mut u64).write_unaligned((x0.wrapping_add(368usize) as *const u64).read_unaligned().wrapping_add(1u64));
}

/// `blooms_n`.
pub(super) unsafe fn ie887d30dd9d84611(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x1 = 0u32;
	x2 = 0u32;
	loop {
		if !(x2 < (x0.wrapping_add(24usize) as *const u32).read_unaligned()) { break; }
		let t0 = ic8b6703c8ebe9a0a(l, lid0, live, x0, x2);
		let t1: u32;
		if ((t0) == (16u32)) {
			t1 = 1u32;
		} else {
			t1 = 0u32;
		}
		x1 = x1.wrapping_add(t1);
		let t2 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = x1;
	return res;
}

/// `k0_index_for`.
pub(super) unsafe fn ie8c4148a3aa998d1(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = if6cfa2182ee8fe25(l, lid0, live, x0);
	x3 = (x0.wrapping_add(368usize) as *const u64).read_unaligned() as u32;
	let mut t0: bool = x1 == 0u32;
	if !t0 {
		t0 = 2u32.wrapping_mul(x3.wrapping_add(x1)) <= x2;
	}
	if t0 {
		res = x2;
		return res;
	}
	let t1: u32;
	if ((x2) > ((16u32).checked_div(2u32).unwrap_or(0))) {
		t1 = 2u32.wrapping_mul(x2);
	} else {
		t1 = 16u32;
	}
	x2 = t1;
	loop {
		if !(2u32.wrapping_mul(x3.wrapping_add(x1)) > x2) { break; }
		x2 = x2.wrapping_mul(2u32);
	}
	res = x2;
	return res;
}

/// `po_key_order`.
pub(super) unsafe fn ie8d03947708eac90(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) {
	let mut x2: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x2 = 0u32;
	loop {
		if !(x2 < 64u32) { break; }
		let t0 = splat(24u32);
		let t1 = x1 + t0;
		let t2 = splat(x2);
		let t3 = t1 + t2;
		let t4 = splat((x2 as u8) as u32);
		let t5 = words2(t3);
		stj_u8(live, t4, |j| (x0 as *mut u8).add(t5[j] as usize * 1));
		let t6 = splat(88u32);
		let t7 = x1 + t6;
		let t8 = splat(x2);
		let t9 = t7 + t8;
		let t10 = splat(0u8 as u32);
		let t11 = words2(t9);
		stj_u8(live, t10, |j| (x0 as *mut u8).add(t11[j] as usize * 1));
		let t12 = splat(152u32);
		let t13 = x1 + t12;
		let t14 = splat(4u32.wrapping_mul(x2));
		let t15 = t13 + t14;
		let t16 = Z2;
		let t17 = words2(t15);
		stj_u32(live, t16, |j| (x0 as *mut u8).add(t17[j] as usize * 1));
		let t18 = x2;
		x2 = x2.wrapping_add(1u32);
	}
}


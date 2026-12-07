//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `reach`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i33e515bd44c9eac0(l: &Launch, lid0: u32, k: R<1>, arg5: *const u8, x1: u32, x2: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ge64(splat64((arg5.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64), x2);
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	{
		let t2 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t1[0], t2[0], res[0])]);
		live = R([vbicq_u32(live[0], t1[0])]);
	}
	if any(&live) {
		let t3 = lt64(splat64(4294967295u64), x2);
		let mut t4 = Z1;
		let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
		let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
		{
			let t7 = splat(4294967295u32);
			t4 = R([vbslq_u32(t5[0], t7[0], t4[0])]);
		}
		{
			let t8: R<1> = R([x2[0]]);
			t4 = R([vbslq_u32(t6[0], t8[0], t4[0])]);
		}
		let t9 = i00ebfe2efd1583b5(l, lid0, live, arg5.wrapping_add((30u32.wrapping_add(x1) as u64).wrapping_mul(4u64) as usize), t4);
		if any(&live) { (arg5.wrapping_add(91u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32); }
		let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t10[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `replaced_one`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i33fdb93f767c8384(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: u32, x2: *const u8, x3: u32, x4: u32, x5: u32, x6: *const u8, x7: R<1>) -> R<1> {
	let mut x9 = [[0u8; 208]; 8];
	let mut x13 = [[0u8; 208]; 8];
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let [mut x8, mut x10, mut x14, mut x15, mut x16, mut x19] = [Z1; 6];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x2 as usize as u64);
	let t1 = iota(x3);
	let t2 = i1c16358baa90b734(l, lid0, live, t0, t1);
	let t3 = splat(0i32 as u32);
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	{
		let t6 = Z1;
		res = R([vbslq_u32(t5[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t7: R<1>;
		let t8 = bits(&live);
		if t8.count_ones() <= 2 {
			let mut t9 = [0u32; 8];
			let mut t10 = t8;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), x2, x3.wrapping_add(j as u32));
				t9[j] = t11 as u32;
			}
			t7 = core::mem::transmute::<[u32; 8], R<1>>(t9);
		} else {
			let t12 = splat64(x2 as usize as u64);
			t7 = i1c16358baa90b734(l, lid0, live, t12, t1);
		}
		let t13: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t7[0]), vreinterpretq_s32_u32(t3[0]))]);
		let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
		if any(&t14) {
			let mut t15: bool = x1 == 4294967295u32;
			if !t15 {
				t15 = x5 == 0u32;
			}
			if t15 {
				let t16 = Z1;
				res = R([vbslq_u32(t14[0], t16[0], res[0])]);
				live = R([vbicq_u32(live[0], t14[0])]);
			}
			let t17: R<1> = R([vandq_u32(t14[0], live[0])]);
			if any(&t17) {
				x8 = Z1;
				let t18 = splat64(arg0 as usize as u64);
				let t19 = splat(x1);
				let t20 = splat64(x2 as usize as u64);
				let t21 = splat(x5);
				let t22 = i1197c1799dfb742f(l, lid0, t17, t18, t19, t20, t1, t21);
				let t23 = core::mem::transmute::<R<1>, [u32; 8]>(t17);
				for j in 0..8 { if t23[j] != 0 { core::ptr::copy(((t22.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x9.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
				x10 = i2b3b70dd274c23c8(l, lid0, t17, x9.as_mut_ptr() as *const u8, 0u32);
				let mut t24 = t17;
				loop {
					let t25 = splat(4294967295u32);
					let t26: R<1> = R([vcneq_u32(x10[0], t25[0])]);
					t24 = R([vandq_u32(t24[0], t26[0])]);
					if !any(&t24) { break; }
					let t27 = i0583c4d3ca82a96b(l, lid0, t24, arg0, x1, x10, x2, t1, x5);
					let t28: R<1> = R([vandq_u32(t24[0], t27[0])]);
					if any(&t28) {
						if ((x6) != (((0u64) as u64 as usize as *const u8))) {
							x11 = 0u32;
							loop {
								if !(x11 < x4) { break; }
								let t29: R<1> = R([vaddq_u32(x7[0], x8[0])]);
								let t30 = splat64(arg0 as usize as u64);
								let t31 = splat(x1);
								let t32 = splat(x11);
								let t33 = i726eb9c947aab882(l, lid0, t28, t30, t31, x10, t32);
								let t34 = bits(&t28);
								if t34.count_ones() <= 2 {
									let t35 = core::mem::transmute::<R<1>, [u32; 8]>(t29);
									let t36 = core::mem::transmute::<R<2>, [u32; 16]>(t33);
									let mut t37 = t34;
									while t37 != 0 {
										let j = t37.trailing_zeros() as usize;
										t37 &= t37 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t35[j], x11, ((t36[8 + j] as u64) << 32 | t36[j] as u64) as i64);
									}
								} else {
									let t38 = splat64(x6 as usize as u64);
									let t39 = splat(x11);
									ieada0311f9031904(l, lid0, t28, t38, t29, t39, t33);
								}
								let t40 = x11;
								x11 = x11.wrapping_add(1u32);
							}
							let t41: R<1> = R([vaddq_u32(x7[0], x8[0])]);
							let t42 = splat64(x6 as usize as u64);
							let t43 = splat((-1i32) as u32);
							i1795bd3a2d78c4bf(l, lid0, t28, t42, t41, t43);
						}
						let t44 = x8;
						x8 = R([vsubq_u32(x8[0], t28[0])]);
					}
					let t45: R<1> = R([vandq_u32(t24[0], live[0])]);
					x10 = i2b3b70dd274c23c8(l, lid0, t45, x9.as_mut_ptr() as *const u8, 0u32);
				}
				res = R([vbslq_u32(t17[0], x8[0], res[0])]);
				live = R([vbicq_u32(live[0], t17[0])]);
			}
		}
		if any(&live) {
			if ((x1) == (4294967295u32)) {
				if ((x6) != (((0u64) as u64 as usize as *const u8))) {
					x12 = 0u32;
					loop {
						if !(x12 < x4) { break; }
						let t46: R<2>;
						let t47 = bits(&live);
						if t47.count_ones() <= 2 {
							let mut t48 = [0u32; 16];
							let mut t49 = t47;
							while t49 != 0 {
								let j = t49.trailing_zeros() as usize;
								t49 &= t49 - 1;
								let t50 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x2, x3.wrapping_add(j as u32), x12);
								let t51: u64 = t50 as u64;
								t48[j] = t51 as u32;
								t48[8 + j] = (t51 >> 32) as u32;
							}
							t46 = core::mem::transmute::<[u32; 16], R<2>>(t48);
						} else {
							let t52 = splat64(x2 as usize as u64);
							let t53 = splat(x12);
							t46 = ida10d64194e4ab8c(l, lid0, live, t52, t1, t53);
						}
						let t54 = bits(&live);
						if t54.count_ones() <= 2 {
							let t55 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
							let t56 = core::mem::transmute::<R<2>, [u32; 16]>(t46);
							let mut t57 = t54;
							while t57 != 0 {
								let j = t57.trailing_zeros() as usize;
								t57 &= t57 - 1;
								ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t55[j], x12, ((t56[8 + j] as u64) << 32 | t56[j] as u64) as i64);
							}
						} else {
							let t58 = splat64(x6 as usize as u64);
							let t59 = splat(x12);
							ieada0311f9031904(l, lid0, live, t58, x7, t59, t46);
						}
						let t60 = x12;
						x12 = x12.wrapping_add(1u32);
					}
					let t61 = splat64(x6 as usize as u64);
					let t62 = splat(1i32 as u32);
					i1795bd3a2d78c4bf(l, lid0, live, t61, x7, t62);
				}
				let t63 = splat(1u32);
				res = R([vbslq_u32(live[0], t63[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
			if any(&live) {
				let t64 = splat64(arg0 as usize as u64);
				let t65 = splat(x1);
				let t66 = splat64(x2 as usize as u64);
				let t67 = splat(x5);
				let t68 = i1197c1799dfb742f(l, lid0, live, t64, t65, t66, t1, t67);
				let t69 = core::mem::transmute::<R<1>, [u32; 8]>(live);
				for j in 0..8 { if t69[j] != 0 { core::ptr::copy(((t68.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x13.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
				x14 = i2b3b70dd274c23c8(l, lid0, live, x13.as_mut_ptr() as *const u8, 0u32);
				let mut t70 = live;
				loop {
					let t71 = splat(4294967295u32);
					let t72: R<1> = R([vcneq_u32(x14[0], t71[0])]);
					t70 = R([vandq_u32(t70[0], t72[0])]);
					if !any(&t70) { break; }
					let t73 = i0583c4d3ca82a96b(l, lid0, t70, arg0, x1, x14, x2, t1, x4);
					let t74: R<1> = R([vandq_u32(t70[0], t73[0])]);
					{
						let t75 = Z1;
						res = R([vbslq_u32(t74[0], t75[0], res[0])]);
						live = R([vbicq_u32(live[0], t74[0])]);
					}
					let t76: R<1> = R([vandq_u32(t70[0], live[0])]);
					x14 = i2b3b70dd274c23c8(l, lid0, t76, x13.as_mut_ptr() as *const u8, 0u32);
					t70 = R([vandq_u32(t70[0], live[0])]);
				}
				if any(&live) {
					x15 = Z1;
					if ((x5) > (0u32)) {
						let t77 = splat64(arg0 as usize as u64);
						let t78 = splat(x1);
						let t79 = splat64(x2 as usize as u64);
						let t80 = splat(x5);
						let t81 = i1197c1799dfb742f(l, lid0, live, t77, t78, t79, t1, t80);
						let t82 = core::mem::transmute::<R<1>, [u32; 8]>(live);
						for j in 0..8 { if t82[j] != 0 { core::ptr::copy(((t81.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x13.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
						x16 = i2b3b70dd274c23c8(l, lid0, live, x13.as_mut_ptr() as *const u8, 0u32);
						let mut t83 = live;
						loop {
							let t84 = splat(4294967295u32);
							let t85: R<1> = R([vcneq_u32(x16[0], t84[0])]);
							t83 = R([vandq_u32(t83[0], t85[0])]);
							if !any(&t83) { break; }
							let t86 = i0583c4d3ca82a96b(l, lid0, t83, arg0, x1, x16, x2, t1, x5);
							let t87: R<1> = R([vandq_u32(t83[0], t86[0])]);
							if any(&t87) {
								if ((x6) != (((0u64) as u64 as usize as *const u8))) {
									x17 = 0u32;
									loop {
										if !(x17 < x4) { break; }
										let t88: R<1> = R([vaddq_u32(x7[0], x15[0])]);
										let t89 = splat64(arg0 as usize as u64);
										let t90 = splat(x1);
										let t91 = splat(x17);
										let t92 = i726eb9c947aab882(l, lid0, t87, t89, t90, x16, t91);
										let t93 = bits(&t87);
										if t93.count_ones() <= 2 {
											let t94 = core::mem::transmute::<R<1>, [u32; 8]>(t88);
											let t95 = core::mem::transmute::<R<2>, [u32; 16]>(t92);
											let mut t96 = t93;
											while t96 != 0 {
												let j = t96.trailing_zeros() as usize;
												t96 &= t96 - 1;
												ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t94[j], x17, ((t95[8 + j] as u64) << 32 | t95[j] as u64) as i64);
											}
										} else {
											let t97 = splat64(x6 as usize as u64);
											let t98 = splat(x17);
											ieada0311f9031904(l, lid0, t87, t97, t88, t98, t92);
										}
										let t99 = x17;
										x17 = x17.wrapping_add(1u32);
									}
									let t100: R<1> = R([vaddq_u32(x7[0], x15[0])]);
									let t101 = splat64(x6 as usize as u64);
									let t102 = splat((-1i32) as u32);
									i1795bd3a2d78c4bf(l, lid0, t87, t101, t100, t102);
								}
								let t103 = x15;
								x15 = R([vsubq_u32(x15[0], t87[0])]);
							}
							let t104: R<1> = R([vandq_u32(t83[0], live[0])]);
							x16 = i2b3b70dd274c23c8(l, lid0, t104, x13.as_mut_ptr() as *const u8, 0u32);
						}
					} else {
						x18 = 0u32;
						let t105: R<1>;
						let t106 = bits(&live);
						if t106.count_ones() <= 2 {
							let mut t107 = [0u32; 8];
							let mut t108 = t106;
							while t108 != 0 {
								let j = t108.trailing_zeros() as usize;
								t108 &= t108 - 1;
								let t109 = iccbc2e91b7e306fc(l, lid0, splat(u32::MAX), arg0, x1);
								t107[j] = t109;
							}
							t105 = core::mem::transmute::<[u32; 8], R<1>>(t107);
						} else {
							let t110 = iccbc2e91b7e306fc(l, lid0, live, arg0, x1);
							t105 = splat(t110);
						}
						x19 = t105;
						loop {
							let t111 = splat(x18);
							let t112: R<1> = R([vcltq_u32(t111[0], x19[0])]);
							let t113: R<1> = R([vandq_u32(t112[0], live[0])]);
							if !any(&t113) { break; }
							let t114 = ibe49fed8773dc5ad(l, lid0, live, arg0, x1, x18);
							let t115: R<1> = R([vandq_u32(live[0], t114[0])]);
							if any(&t115) {
								if ((x6) != (((0u64) as u64 as usize as *const u8))) {
									x20 = 0u32;
									loop {
										if !(x20 < x4) { break; }
										let t116: R<1> = R([vaddq_u32(x7[0], x15[0])]);
										let t117 = i6c77ecc72b3b2191(l, lid0, t115, arg0, x1, x18, x20);
										let t118 = bits(&t115);
										if t118.count_ones() <= 2 {
											let t119 = core::mem::transmute::<R<1>, [u32; 8]>(t116);
											let t120 = core::mem::transmute::<R<2>, [u32; 16]>(t117);
											let mut t121 = t118;
											while t121 != 0 {
												let j = t121.trailing_zeros() as usize;
												t121 &= t121 - 1;
												ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t119[j], x20, ((t120[8 + j] as u64) << 32 | t120[j] as u64) as i64);
											}
										} else {
											let t122 = splat64(x6 as usize as u64);
											let t123 = splat(x20);
											ieada0311f9031904(l, lid0, t115, t122, t116, t123, t117);
										}
										let t124 = x20;
										x20 = x20.wrapping_add(1u32);
									}
									let t125: R<1> = R([vaddq_u32(x7[0], x15[0])]);
									let t126 = splat64(x6 as usize as u64);
									let t127 = splat((-1i32) as u32);
									i1795bd3a2d78c4bf(l, lid0, t115, t126, t125, t127);
								}
								let t128 = x15;
								x15 = R([vsubq_u32(x15[0], t115[0])]);
							}
							let t129 = x18;
							x18 = x18.wrapping_add(1u32);
						}
					}
					if ((x6) != (((0u64) as u64 as usize as *const u8))) {
						x21 = 0u32;
						loop {
							if !(x21 < x4) { break; }
							let t130: R<1> = R([vaddq_u32(x7[0], x15[0])]);
							let t131: R<2>;
							let t132 = bits(&live);
							if t132.count_ones() <= 2 {
								let mut t133 = [0u32; 16];
								let mut t134 = t132;
								while t134 != 0 {
									let j = t134.trailing_zeros() as usize;
									t134 &= t134 - 1;
									let t135 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x2, x3.wrapping_add(j as u32), x21);
									let t136: u64 = t135 as u64;
									t133[j] = t136 as u32;
									t133[8 + j] = (t136 >> 32) as u32;
								}
								t131 = core::mem::transmute::<[u32; 16], R<2>>(t133);
							} else {
								let t137 = splat64(x2 as usize as u64);
								let t138 = splat(x21);
								t131 = ida10d64194e4ab8c(l, lid0, live, t137, t1, t138);
							}
							let t139 = bits(&live);
							if t139.count_ones() <= 2 {
								let t140 = core::mem::transmute::<R<1>, [u32; 8]>(t130);
								let t141 = core::mem::transmute::<R<2>, [u32; 16]>(t131);
								let mut t142 = t139;
								while t142 != 0 {
									let j = t142.trailing_zeros() as usize;
									t142 &= t142 - 1;
									ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t140[j], x21, ((t141[8 + j] as u64) << 32 | t141[j] as u64) as i64);
								}
							} else {
								let t143 = splat64(x6 as usize as u64);
								let t144 = splat(x21);
								ieada0311f9031904(l, lid0, live, t143, t130, t144, t131);
							}
							let t145 = x21;
							x21 = x21.wrapping_add(1u32);
						}
						let t146: R<1> = R([vaddq_u32(x7[0], x15[0])]);
						let t147 = splat64(x6 as usize as u64);
						let t148 = splat(1i32 as u32);
						i1795bd3a2d78c4bf(l, lid0, live, t147, t146, t148);
					}
					let t149 = splat(1u32);
					let t150: R<1> = R([vaddq_u32(x15[0], t149[0])]);
					res = R([vbslq_u32(live[0], t150[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `wv_proposed`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i341f3ff7314760f6(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<2>, x4: R<1>) -> R<1> {
	let mut x13 = [[0u8; 208]; 8];
	let mut x8: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x11, mut x12, mut x14] = [Z1; 8];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 144);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 144);
	let t5 = i7c06c1558ed043dc(l, lid0, live, t4, x2);
	x5 = id5731f759ce68c43(l, lid0, live, t2, t5);
	let t6 = ix_on(live, t0);
	let t7 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t6, 144);
	x6 = i4e7f85ed6c92bde8(l, lid0, live, t7, x2);
	let t8 = Z1;
	x7 = t8;
	let t9 = ix_on(live, t0);
	let t10 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t9, 144);
	let t11 = iad5df55d7c5124bd(l, lid0, live, t10, x1);
	let t12 = splat(4294967295u32);
	let t13 = i9578202902f62476(l, lid0, live, x0b, x0i, t11, t12, t8, t8, t8, t12);
	let t14 = ix_on(live, t0);
	let t15 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t14, 144);
	let t16 = ix_on(live, t0);
	let t17 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t16, 144);
	let t18 = ix_on(live, t0);
	let t19 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t18, 144);
	let t20 = splat(2u32);
	let t21 = i5eb6b67aede8ef98(l, lid0, live, t17, t19, t20);
	let t22: R<1> = R([t21[0]]);
	let t23 = t15 + cat_w(t22, Z1);
	let t24 = lda_u32(t23, live);
	x9 = if887195a38fa21e0(l, lid0, live, t13.as_ptr() as *const u8, 0u32, x5, x6, t24);
	let t25: R<1> = R([vceqq_u32(x9[0], t12[0])]);
	let t26: R<1> = R([vandq_u32(live[0], t25[0])]);
	{
		res = R([vbslq_u32(t26[0], t8[0], res[0])]);
		live = R([vbicq_u32(live[0], t26[0])]);
	}
	if any(&live) {
		let t27 = splat(4u32);
		x10 = R([vceqq_u32(x6[0], t27[0])]);
		let t28 = ix_on(live, t0);
		let t29 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t28, 144);
		let t30: R<1>;
		let t31 = bits(&live);
		if t31.count_ones() <= 2 {
			let t32 = core::mem::transmute::<R<2>, [u32; 16]>(t29);
			let t33 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
			let mut t34 = [0u32; 8];
			let mut t35 = t31;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				let t36 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t32[8 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8, t33[j], 2u32);
				t34[j] = t36;
			}
			t30 = core::mem::transmute::<[u32; 8], R<1>>(t34);
		} else {
			t30 = i5fc9e3d704c246fd(l, lid0, live, t29, x5, 2u32);
		}
		x11 = t30;
		let t37: R<1> = R([vceqq_u32(x11[0], t12[0])]);
		let t38: R<1> = R([vandq_u32(x10[0], t37[0])]);
		let t39: R<1> = R([vandq_u32(live[0], t38[0])]);
		{
			res = R([vbslq_u32(t39[0], t8[0], res[0])]);
			live = R([vbicq_u32(live[0], t39[0])]);
		}
		if any(&live) {
			let mut t40 = Z1;
			let t41: R<1> = R([vandq_u32(live[0], x10[0])]);
			let t42: R<1> = R([vbicq_u32(live[0], x10[0])]);
			if any(&t41) {
				let t43 = ix_on(t41, t0);
				let t44 = ld_u64(x0b as *const u8, t43, 144);
				let t45: R<1>;
				let t46 = bits(&t41);
				if t46.count_ones() <= 2 {
					let t47 = core::mem::transmute::<R<2>, [u32; 16]>(t44);
					let t48 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
					let mut t49 = [0u32; 8];
					let mut t50 = t46;
					while t50 != 0 {
						let j = t50.trailing_zeros() as usize;
						t50 &= t50 - 1;
						let t51 = i9301eb663a8d2ccb(l, lid0, splat(u32::MAX), ((t47[8 + j] as u64) << 32 | t47[j] as u64) as usize as *const u8, t48[j]);
						t49[j] = vgetq_lane_u32::<0>(t51[0]);
					}
					t45 = core::mem::transmute::<[u32; 8], R<1>>(t49);
				} else {
					t45 = ia931b8b27c609d86(l, lid0, t41, t44, x11);
				}
				t40 = R([vbslq_u32(t41[0], t45[0], t40[0])]);
			}
			{
				t40 = R([vbslq_u32(t42[0], t8[0], t40[0])]);
			}
			x12 = t40;
			let t52 = i8a875c5c48248a7e(l, lid0, live, t13.as_ptr() as *const u8, 0u32, x2, x5, x9);
			let t53 = core::mem::transmute::<R<1>, [u32; 8]>(live);
			for j in 0..8 { if t53[j] != 0 { core::ptr::copy(((t52.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x13.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
			x14 = idbb6018b887d2e5d(l, lid0, live, x13.as_mut_ptr() as *const u8, 0u32);
			let mut t54 = live;
			loop {
				let t55: R<1> = R([vcneq_u32(x14[0], t12[0])]);
				t54 = R([vandq_u32(t54[0], t55[0])]);
				if !any(&t54) { break; }
				let mut t56 = Z1;
				let t57: R<1> = R([vandq_u32(t54[0], x10[0])]);
				let mut t58: R<1> = x10;
				if any(&t57) {
					let t59: R<1> = R([vcgeq_u32(x14[0], x12[0])]);
					let t60: R<1> = R([vbicq_u32(t57[0], t59[0])]);
					let mut t61: R<1> = t59;
					if any(&t60) {
						let t62 = ix_on(t60, t0);
						let t63 = ld_u64(x0b as *const u8, t62, 144);
						let t64 = i528d0ba5eb22eeb9(l, lid0, t60, t63, x11, x14);
						let t65: R<1> = R([vmvnq_u32(t64[0])]);
						t61 = R([vbslq_u32(t60[0], t65[0], t61[0])]);
					}
					t58 = R([vbslq_u32(t57[0], t61[0], t58[0])]);
				}
				let t66: R<1> = R([vandq_u32(t54[0], t58[0])]);
				if any(&t66) {
					t56 = R([vorrq_u32(t56[0], t66[0])]);
				}
				let t67: R<1> = R([vbicq_u32(vandq_u32(t54[0], live[0]), t56[0])]);
				if any(&t67) {
					let t68 = ia6755e58fef5f79f(l, lid0, t67, t13.as_ptr() as *const u8, 0u32, x2, x5, x9, x14);
					let t69: R<1> = R([vmvnq_u32(t68[0])]);
					let t70: R<1> = R([vandq_u32(t67[0], t69[0])]);
					if any(&t70) {
						t56 = R([vorrq_u32(t56[0], t70[0])]);
					}
					let t71: R<1> = R([vbicq_u32(vandq_u32(t67[0], live[0]), t56[0])]);
					if any(&t71) {
						let t72 = ix_on(t71, t0);
						let t73 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t72, 144);
						let t74: R<1>;
						let t75 = bits(&t71);
						if t75.count_ones() <= 2 {
							let t76 = core::mem::transmute::<R<2>, [u32; 16]>(t73);
							let t77 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
							let mut t78 = [0u32; 8];
							let mut t79 = t75;
							while t79 != 0 {
								let j = t79.trailing_zeros() as usize;
								t79 &= t79 - 1;
								let t80 = ic5dbd219deeb38f0(l, lid0, splat(u32::MAX), ((t76[8 + j] as u64) << 32 | t76[j] as u64) as usize as *const u8, t77[j]);
								t78[j] = t80;
							}
							t74 = core::mem::transmute::<[u32; 8], R<1>>(t78);
						} else {
							t74 = iad5df55d7c5124bd(l, lid0, t71, t73, x1);
						}
						let t81 = i9578202902f62476(l, lid0, t71, x0b, x0i, t12, x2, x5, x9, x14, t74);
						let t82: R<1> = R([vaddq_u32(x4[0], x7[0])]);
						let t83 = i54ccffaaf278ffdf(l, lid0, t71, t81.as_ptr() as *const u8, 0u32, x1, 0i32 != 0, x3, t82);
						let t84: R<1> = R([vaddq_u32(x7[0], t83[0])]);
						x7 = R([vbslq_u32(t71[0], t84[0], x7[0])]);
					}
				}
				let t85: R<1> = R([vandq_u32(t54[0], live[0])]);
				let t86 = idbb6018b887d2e5d(l, lid0, t85, x13.as_mut_ptr() as *const u8, 0u32);
				x14 = R([vbslq_u32(t85[0], t86[0], x14[0])]);
			}
			res = R([vbslq_u32(live[0], x7[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `wv_kernel`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3420d3421d66160d(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let mut t0: bool = x0 == 4u32;
	if !t0 {
		t0 = x0 == 10u32;
	}
	let t1: u32;
	if t0 {
		t1 = 3u32;
	} else {
		let t2: u32;
		if ((x0) == (7u32)) {
			t2 = 1u32;
		} else {
			let t3: u32;
			if ((x0) == (8u32)) {
				t3 = 6u32;
			} else {
				t3 = x0;
			}
			t2 = t3;
		}
		t1 = t2;
	}
	res = t1;
	return res;
}

/// `wv_gsum`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3428aa567cd1dffa(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x1[0])]);
	let t2 = splat(1u32);
	let t3: R<1> = R([vaddq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmulq_u32(t0[0], t3[0])]);
	let t5 = splat(384u32);
	let t6: R<1> = R([vaddq_u32(t5[0], t4[0])]);
	let t7 = ix_on(live, t6);
	let t8 = ld_u32(x0 as *const u8, t7, 1);
	let t9: R<1> = R([vmulq_u32(t0[0], x1[0])]);
	let t10 = splat(2u32);
	let t11: R<1> = R([vaddq_u32(t9[0], t10[0])]);
	let t12: R<1> = R([vmulq_u32(t0[0], t11[0])]);
	let t13: R<1> = R([vaddq_u32(t5[0], t12[0])]);
	let t14 = ix_on(live, t13);
	let t15 = ld_u32(x0 as *const u8, t14, 1);
	let t16: R<1> = R([t15[0]]);
	let t17 = shl64(cat_w(t16, Z1), 32u64 as u32);
	let t18: R<1> = R([t8[0]]);
	res = cat_w(t18, Z1) | t17;
	return res;
}

/// `wv_levelled`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i34384edc517d1117(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(324u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(128u32);
	let t3: R<1> = R([vmulq_u32(t2[0], x1[0])]);
	let t4: R<1> = R([vaddq_u32(t1[0], t3[0])]);
	let t5 = splat(8u32);
	let t6: R<1> = R([vaddq_u32(t4[0], t5[0])]);
	let t7: R<1> = R([t6[0]]);
	let t8 = x0 + cat_w(t7, Z1);
	let t9 = lda_u32(t8, live);
	let t10 = Z1;
	res = R([vcneq_u32(t9[0], t10[0])]);
	return res;
}

/// `wv_gw_at`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3454b666cfa3062e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i494a69caff6ca1dc(l, lid0, live, x0);
	let t1 = splat(4u32);
	let t2: R<1> = R([vmulq_u32(t1[0], x1[0])]);
	let t3 = splat(x2);
	let t4: R<1> = R([vaddq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([vmulq_u32(t1[0], t4[0])]);
	let t6 = splat(t0);
	res = R([vaddq_u32(t6[0], t5[0])]);
	return res;
}

/// `clif_bloom_may`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i345e5da101564836(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u64) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut x5: u64 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u8 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u64 = 0;
	let mut x23: u64 = 0;
	let mut x24: u64 = 0;
	let mut x25: u8 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = 0u32;
	x4 = 0u64;
	x5 = 0u64;
	x6 = 0u32;
	x3 = x1;
	x4 = x2;
	x7 = (x0.wrapping_add((x3.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	x5 = x7 as u64;
	x8 = (x5 == 0u64) as u8;
	if ((((x8) as i32)) != (0i32)) {
		x9 = 1u32;
		x10 = x9;
		x6 = x10;
	} else {
		x11 = x4.wrapping_shr(32u64 as u32) as u32;
		x12 = (x5 as u32).wrapping_add(18446744073709551615u64 as u32);
		x13 = x11 & x12;
		x14 = (x0.wrapping_add((x3 as u64) as usize) as *const u32).read_unaligned();
		x15 = (x14 as i32) as u32;
		x16 = x3.wrapping_add(0u32);
		x17 = x16 & (18446744073709551608u64 as u32);
		x18 = x15.wrapping_mul(8u32);
		x19 = x17.wrapping_add(x18);
		let t0: u32;
		if ((3u32) < (32u32)) {
			t0 = x13.wrapping_shl(3u32 as u32);
		} else {
			t0 = 0u32;
		}
		x20 = t0;
		x21 = x19.wrapping_add(x20);
		x22 = (x0.wrapping_add((x21 as u64) as usize) as *const u64).read_unaligned();
		x23 = i1338ada4d665977c(l, lid0, live, x0, x3, x4);
		x24 = x22 & x23;
		x25 = (x24 == x23) as u8;
		x26 = 1u32;
		x27 = 0u32;
		let t1: u32;
		if ((((x25) as i32)) != (0i32)) {
			t1 = x26;
		} else {
			t1 = x27;
		}
		x28 = t1;
		x29 = x28;
		x6 = x29;
	}
	res = x6;
	return res;
}

/// `clif_rows_len`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3475f7f6d2f9e02d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = 0u32;
	x2 = x1;
	x3 = (x0.wrapping_add((x2 as u64) as usize) as *const u32).read_unaligned();
	res = x3;
	return res;
}

/// `probe_open`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i349e9928859bd0ca(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) {
	let mut x2: u32 = 0;
	let mut x6: u32 = 0;
	let mut x9: u32 = 0;
	let mut x15: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x4, mut x5, mut x10, mut x12, mut x13, mut x14, mut x19, mut x20, mut x21, mut x8_0, mut x8_4] = [Z1; 11];
	let [mut x3, mut x7, mut x11, mut x16, mut x18] = [Z2; 5];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 208);
	let t3 = i8606449c724b172b(l, lid0, live, t2, x1);
	let t4 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t4[j] != 0 { core::ptr::copy(((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), (x0b.wrapping_add(16u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 80); } }
	let t5 = words1(t0);
	stj_u32(live, x1, |j| (x0b.wrapping_add(144u64 as usize) as *mut u8).add(t5[j] as usize * 208));
	let t6 = iota(0u32);
	let t7 = ix_on(live, t6);
	let t8 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t7, 80);
	let t9 = words1(t0);
	stj_u32(live, t8, |j| (x0b.wrapping_add(148u64 as usize) as *mut u8).add(t9[j] as usize * 208));
	let t10 = ix_on(live, t6);
	let t11 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t10, 80);
	let t12 = words1(t0);
	stj_u32(live, t11, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t12[j] as usize * 208));
	let t13 = ix_on(live, t6);
	let t14 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t13, 80);
	let t15 = words1(t0);
	stj_u32(live, t14, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t15[j] as usize * 208));
	let t16 = splat(2u32);
	let t17 = words1(t0);
	stj_u32(live, t16, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t17[j] as usize * 208));
	let t18 = ix_on(live, t6);
	let t19 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t18, 80);
	let t20 = ix_on(live, t6);
	let t21 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t20, 80);
	let t22: R<1> = R([vceqq_u32(t19[0], t21[0])]);
	let t23 = ix_on(live, t0);
	let t24 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t23, 208);
	let t25 = Z1;
	let t26: R<1> = R([vceqq_u32(t24[0], t25[0])]);
	let t27 = ix_on(live, t0);
	let t28 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t27, 208);
	let t29 = splat(4294967295u32);
	let t30: R<1> = R([vceqq_u32(t28[0], t29[0])]);
	let t31: R<1> = R([vandq_u32(t26[0], t30[0])]);
	let t32: R<1> = R([vorrq_u32(t22[0], t31[0])]);
	let t33: R<1> = R([vandq_u32(live[0], t32[0])]);
	{
		live = R([vbicq_u32(live[0], t33[0])]);
	}
	if any(&live) {
		let t34 = ix_on(live, t6);
		let t35 = ld_u8((t3.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t34, 80);
		let t36: R<1> = R([vtstq_u32(t35[0], t35[0])]);
		let t37: R<1> = R([vandq_u32(live[0], t36[0])]);
		if any(&t37) {
			let t38 = ix_on(t37, t0);
			let t39 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t38, 208);
			let t40: R<1> = R([vceqq_u32(t39[0], t25[0])]);
			let t41: R<1> = R([vandq_u32(t37[0], t40[0])]);
			{
				live = R([vbicq_u32(live[0], t41[0])]);
			}
			let t42: R<1> = R([vandq_u32(t37[0], live[0])]);
			if any(&t42) {
				let t43: R<1>;
				let t44 = bits(&t42);
				if t44.count_ones() <= 2 {
					let mut t45 = [0u32; 8];
					let mut t46 = t44;
					while t46 != 0 {
						let j = t46.trailing_zeros() as usize;
						t46 &= t46 - 1;
						let t47 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), 0u32);
						t45[j] = t47;
					}
					t43 = core::mem::transmute::<[u32; 8], R<1>>(t45);
				} else {
					let t48: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(208))]);
					let t49: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(208))]);
					let t50 = cat_w(lo(t48), lo(t49));
					let t51 = splat64(x0b as usize as u64) + t50;
					let t52 = cat_w(lo(t51), hi(t51));
					t43 = i046cb95311d890c8(l, lid0, t42, t52, t25);
				}
				let t53 = splat(16u32);
				let t54: R<1> = R([vcltq_u32(t43[0], t53[0])]);
				let mut t55 = Z2;
				let t56: R<1> = R([vandq_u32(t42[0], t54[0])]);
				let t57: R<1> = R([vbicq_u32(t42[0], t54[0])]);
				if any(&t56) {
					let t58 = ix_on(t56, t6);
					let t59 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t58, 80);
					let t60: R<1>;
					let t61 = bits(&t56);
					if t61.count_ones() <= 2 {
						let mut t62 = [0u32; 8];
						let mut t63 = t61;
						while t63 != 0 {
							let j = t63.trailing_zeros() as usize;
							t63 &= t63 - 1;
							let t64 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), 0u32);
							t62[j] = t64;
						}
						t60 = core::mem::transmute::<[u32; 8], R<1>>(t62);
					} else {
						let t65: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(208))]);
						let t66: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(208))]);
						let t67 = cat_w(lo(t65), lo(t66));
						let t68 = splat64(x0b as usize as u64) + t67;
						let t69 = cat_w(lo(t68), hi(t68));
						t60 = i046cb95311d890c8(l, lid0, t56, t69, t25);
					}
					let t70 = splat(8u32);
					let t71: R<1> = R([vmulq_u32(t70[0], t60[0])]);
					let t72 = splat(648u32);
					let t73: R<1> = R([vaddq_u32(t72[0], t71[0])]);
					let t74: R<1> = R([t73[0]]);
					let t75 = t59 + cat_w(t74, Z1);
					let t76 = lda_u64(t75, t56);
					t55 = R(core::array::from_fn(|r| vbslq_u32(t56[0], t76[r], t55[r])));
				}
				{
					let t77 = splat64(0u64);
					t55 = R(core::array::from_fn(|r| vbslq_u32(t57[0], t77[r], t55[r])));
				}
				x3 = t55;
				let t78 = eq64(x3, splat64(0u64));
				let t79: R<1> = R([vandq_u32(t42[0], t78[0])]);
				{
					live = R([vbicq_u32(live[0], t79[0])]);
				}
				let t80: R<1> = R([vandq_u32(t42[0], live[0])]);
				if any(&t80) {
					let t81 = ix_on(t80, t6);
					let t82 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t81, 80);
					let t83 = t82 + splat64(632u64);
					x4 = lda_u32(t83, t80);
					let t84 = splat(3u32);
					let t85 = words1(t0);
					stj_u32(t80, t84, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t85[j] as usize * 208));
					let t86: R<2>;
					let t87 = bits(&t80);
					if t87.count_ones() <= 2 {
						let t88 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
						let t89 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
						let mut t90 = [0u32; 16];
						let mut t91 = t87;
						while t91 != 0 {
							let j = t91.trailing_zeros() as usize;
							t91 &= t91 - 1;
							let t92 = i76770aa9d4fe605b(l, lid0, splat(u32::MAX), (t88[8 + j] as u64) << 32 | t88[j] as u64, t89[j]);
							let t93: u64 = t92;
							t90[j] = t93 as u32;
							t90[8 + j] = (t93 >> 32) as u32;
						}
						t86 = core::mem::transmute::<[u32; 16], R<2>>(t90);
					} else {
						t86 = i37f75ddbc29308b4(l, lid0, t80, x3, x4);
					}
					let t94 = words1(t0);
					stj_u64(t80, t86, |j| (x0b.wrapping_add(176u64 as usize) as *mut u8).add(t94[j] as usize * 208));
					let t95 = ix_on(t80, t6);
					let t96 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t95, 80);
					let t97: R<2>;
					let t98 = bits(&t80);
					if t98.count_ones() <= 2 {
						let mut t99 = [0u32; 16];
						let mut t100 = t98;
						while t100 != 0 {
							let j = t100.trailing_zeros() as usize;
							t100 &= t100 - 1;
							let t101 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), 0u32);
							let t102: u64 = t101 as u64;
							t99[j] = t102 as u32;
							t99[8 + j] = (t102 >> 32) as u32;
						}
						t97 = core::mem::transmute::<[u32; 16], R<2>>(t99);
					} else {
						let t103: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(208))]);
						let t104: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(208))]);
						let t105 = cat_w(lo(t103), lo(t104));
						let t106 = splat64(x0b as usize as u64) + t105;
						let t107 = cat_w(lo(t106), hi(t106));
						t97 = ib450a0b110bca58b(l, lid0, t80, t107, 0u32);
					}
					let t108: R<1>;
					let t109 = bits(&t80);
					if t109.count_ones() <= 2 {
						let t110 = core::mem::transmute::<R<2>, [u32; 16]>(t97);
						let t111 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
						let mut t112 = [0u32; 8];
						let mut t113 = t109;
						while t113 != 0 {
							let j = t113.trailing_zeros() as usize;
							t113 &= t113 - 1;
							let t114 = i87318ad3e22927be(l, lid0, splat(u32::MAX), ((t110[8 + j] as u64) << 32 | t110[j] as u64) as i64, t111[j]);
							t112[j] = t114;
						}
						t108 = core::mem::transmute::<[u32; 8], R<1>>(t112);
					} else {
						t108 = i3e5aa0d5c66006d2(l, lid0, t80, t97, x4);
					}
					let t115 = splat(4u32);
					let t116: R<1> = R([vmulq_u32(t115[0], t108[0])]);
					let t117: R<1> = R([t116[0]]);
					let t118 = x3 + cat_w(t117, Z1);
					let t119 = t96 + t118;
					let t120 = lda_u32(t119, t80);
					let t121 = words1(t0);
					stj_u32(t80, t120, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t121[j] as usize * 208));
					let t122 = words1(t0);
					stj_u32(t80, t25, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t122[j] as usize * 208));
					live = R([vbicq_u32(live[0], t80[0])]);
				}
			}
		}
		if any(&live) {
			let t123 = ix_on(live, t0);
			let t124 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t123, 208);
			let t125: R<1> = R([vcneq_u32(t124[0], t25[0])]);
			let t126: R<1> = R([vandq_u32(live[0], t125[0])]);
			let mut t127: R<1> = t125;
			if any(&t126) {
				let t128: R<1>;
				let t129 = bits(&t126);
				if t129.count_ones() <= 2 {
					let t130 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
					let mut t131 = [0u32; 8];
					let mut t132 = t129;
					while t132 != 0 {
						let j = t132.trailing_zeros() as usize;
						t132 &= t132 - 1;
						let t133 = i97abe7a30354f859(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), t130[j]);
						t131[j] = if t133 { u32::MAX } else { 0 };
					}
					t128 = core::mem::transmute::<[u32; 8], R<1>>(t131);
				} else {
					t128 = i5b9b270e9562338a(l, lid0, t126, x0b, x0i, x1);
				}
				let t134: R<1> = R([vmvnq_u32(t128[0])]);
				t127 = R([vbslq_u32(t126[0], t134[0], t127[0])]);
			}
			let t135: R<1> = R([vandq_u32(live[0], t127[0])]);
			if any(&t135) {
				let t136 = ix_on(t135, t0);
				let t137 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t136, 208);
				let t138 = words1(t0);
				stj_u32(t135, t137, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t138[j] as usize * 208));
				live = R([vbicq_u32(live[0], t135[0])]);
			}
			if any(&live) {
				let t139 = i64f2eacd5792ef43(l, lid0, live, x0b, x0i, t3.as_ptr() as *const u8, 0u32);
				let t140: R<1> = R([vandq_u32(live[0], t139[0])]);
				{
					live = R([vbicq_u32(live[0], t140[0])]);
				}
				if any(&live) {
					let t141 = ix_on(live, t0);
					let t142 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t141, 208);
					let t143: R<1> = R([vceqq_u32(t142[0], t25[0])]);
					let t144: R<1> = R([vandq_u32(live[0], t143[0])]);
					{
						live = R([vbicq_u32(live[0], t144[0])]);
					}
					if any(&live) {
						x5 = t25;
						let mut t145 = live;
						loop {
							let t146 = ix_on(t145, t0);
							let t147 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t146, 208);
							let t148: R<1> = R([vcltq_u32(x5[0], t147[0])]);
							let t149 = ix_on(t145, t6);
							let t150 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(56u64 as usize) as *const u8, t149, 80);
							let t151: R<1> = R([vcltq_u32(x5[0], t150[0])]);
							let t152: R<1> = R([vandq_u32(t148[0], t151[0])]);
							let t153: R<1> = R([vandq_u32(t145[0], t152[0])]);
							let mut t154: R<1> = t152;
							if any(&t153) {
								let t155 = ix_on(t153, t6);
								let t156 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t155, 80);
								let t157: R<1> = R([x5[0]]);
								let t158 = t156 + cat_w(t157, Z1);
								let t159 = lda_u8(t158, t153);
								let t160: R<1>;
								let t161 = bits(&t153);
								if t161.count_ones() <= 2 {
									let t162 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
									let mut t163 = [0u32; 8];
									let mut t164 = t161;
									while t164 != 0 {
										let j = t164.trailing_zeros() as usize;
										t164 &= t164 - 1;
										let t165 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), t162[j]);
										t163[j] = t165;
									}
									t160 = core::mem::transmute::<[u32; 8], R<1>>(t163);
								} else {
									let t166: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(208))]);
									let t167: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(208))]);
									let t168 = cat_w(lo(t166), lo(t167));
									let t169 = splat64(x0b as usize as u64) + t168;
									let t170 = cat_w(lo(t169), hi(t169));
									t160 = i046cb95311d890c8(l, lid0, t153, t170, x5);
								}
								let t171: R<1> = R([vceqq_u32(t159[0], t160[0])]);
								t154 = R([vbslq_u32(t153[0], t171[0], t154[0])]);
							}
							t145 = R([vandq_u32(t145[0], t154[0])]);
							if !any(&t145) { break; }
							let t172 = x5;
							x5 = R([vsubq_u32(x5[0], t145[0])]);
						}
						x6 = 0u32;
						let mut t173 = live;
						loop {
							let mut t174 = splat(if x6 < 2u32 { u32::MAX } else { 0 });
							if (((x6) < (2u32))) {
								let t175 = ix_on(t173, t0);
								let t176 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t175, 208);
								t174 = R([vcltq_u32(x5[0], t176[0])]);
							}
							t173 = R([vandq_u32(t173[0], t174[0])]);
							if !any(&t173) { break; }
							let mut t177 = Z1;
							let mut t178 = splat(if x6 == 1u32 { u32::MAX } else { 0 });
							if (((x6) == (1u32))) {
								let t179 = ix_on(t173, t0);
								let t180 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t179, 208);
								let t181 = splat(1u32);
								t178 = R([vceqq_u32(t180[0], t181[0])]);
							}
							let t182 = ix_on(t173, t6);
							let t183 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t182, 80);
							let t184 = ne64(t183, splat64(0u64));
							let t185: R<1> = R([vandq_u32(t178[0], t184[0])]);
							let t186 = ix_on(t173, t6);
							let t187 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t186, 80);
							let t188: R<1> = R([vcneq_u32(t187[0], t16[0])]);
							let t189: R<1> = R([vandq_u32(t185[0], t188[0])]);
							let t190: R<1> = R([vandq_u32(t173[0], t189[0])]);
							if any(&t190) {
								let t191 = ix_on(t190, t6);
								let t192 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t191, 80);
								let t193: R<1>;
								let t194 = bits(&t190);
								if t194.count_ones() <= 2 {
									let mut t195 = [0u32; 8];
									let mut t196 = t194;
									while t196 != 0 {
										let j = t196.trailing_zeros() as usize;
										t196 &= t196 - 1;
										let t197 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), 0u32);
										t195[j] = t197;
									}
									t193 = core::mem::transmute::<[u32; 8], R<1>>(t195);
								} else {
									let t198: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(208))]);
									let t199: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(208))]);
									let t200 = cat_w(lo(t198), lo(t199));
									let t201 = splat64(x0b as usize as u64) + t200;
									let t202 = cat_w(lo(t201), hi(t201));
									t193 = i046cb95311d890c8(l, lid0, t190, t202, t25);
								}
								let t203: R<2>;
								let t204 = bits(&t190);
								if t204.count_ones() <= 2 {
									let t205 = core::mem::transmute::<R<2>, [u32; 16]>(t192);
									let t206 = core::mem::transmute::<R<1>, [u32; 8]>(t193);
									let mut t207 = [0u32; 16];
									let mut t208 = t204;
									while t208 != 0 {
										let j = t208.trailing_zeros() as usize;
										t208 &= t208 - 1;
										let t209 = i82c196956b6d4d35(l, lid0, splat(u32::MAX), ((t205[8 + j] as u64) << 32 | t205[j] as u64) as usize as *const u8, t206[j]);
										let t210: u64 = t209 as usize as u64;
										t207[j] = t210 as u32;
										t207[8 + j] = (t210 >> 32) as u32;
									}
									t203 = core::mem::transmute::<[u32; 16], R<2>>(t207);
								} else {
									t203 = i041a820f3f3153ad(l, lid0, t190, t192, t193);
								}
								x7 = t203;
								let t211 = addrs_w(x7, t190);
								let t212 = ne64(x7, splat64(0u64));
								let t213: R<1> = R([vandq_u32(t190[0], t212[0])]);
								if any(&t213) {
									let t214: R<2>;
									let t215 = bits(&t213);
									if t215.count_ones() <= 2 {
										let mut t216 = [0u32; 16];
										let mut t217 = t215;
										while t217 != 0 {
											let j = t217.trailing_zeros() as usize;
											t217 &= t217 - 1;
											let t218 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), 0u32);
											let t219: u64 = t218 as u64;
											t216[j] = t219 as u32;
											t216[8 + j] = (t219 >> 32) as u32;
										}
										t214 = core::mem::transmute::<[u32; 16], R<2>>(t216);
									} else {
										let t220: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(208))]);
										let t221: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(208))]);
										let t222 = cat_w(lo(t220), lo(t221));
										let t223 = splat64(x0b as usize as u64) + t222;
										let t224 = cat_w(lo(t223), hi(t223));
										t214 = ib450a0b110bca58b(l, lid0, t213, t224, 0u32);
									}
									let t225 = i76916c19f6a6947e(l, lid0, t213, x7, t214);
									let t226 = ix_on(t213, t6);
									let t227 = ld_u32((t225.as_ptr() as *const u8) as *const u8, t226, 8);
									x8_0 = R([vbslq_u32(t213[0], t227[0], x8_0[0])]);
									let t228 = ix_on(t213, t6);
									let t229 = ld_u32((t225.as_ptr() as *const u8).wrapping_add(4) as *const u8, t228, 8);
									x8_4 = R([vbslq_u32(t213[0], t229[0], x8_4[0])]);
									let t230 = splat(5u32);
									let t231 = words1(t0);
									stj_u32(t213, t230, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t231[j] as usize * 208));
									let t232 = x7 + splat64(136u64);
									let t233: [usize; 8] = core::array::from_fn(|j| t211[j].wrapping_add(136u64 as u64 as usize));
									let t234 = ix_on(t213, t6);
									let t235 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t234, 80);
									let t236 = t232 - t235;
									let t237: u64 = 1i64 as u64;
									let t238 = splat(t237 as u32);
									let t239 = splat((t237 >> 32) as u32);
									let (mut t240xl, mut t240xh, mut t240yl, mut t240yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
									vst1q_u32(t240xl.as_mut_ptr().add(0), t236[0]); vst1q_u32(t240xh.as_mut_ptr().add(0), t236[1]); vst1q_u32(t240yl.as_mut_ptr().add(0), t238[0]); vst1q_u32(t240yh.as_mut_ptr().add(0), t239[0]);
									for j in 0..8 { let q = (((t240xh[j] as u64) << 32 | t240xl[j] as u64) as i64).checked_div(((t240yh[j] as u64) << 32 | t240yl[j] as u64) as i64).unwrap_or(0) as u64; t240xl[j] = q as u32; t240xh[j] = (q >> 32) as u32; }
									let t241: R<1> = R([vld1q_u32(t240xl.as_ptr().add(0))]);
									let t242: R<1> = R([vld1q_u32(t240xh.as_ptr().add(0))]);
									let t243 = cat_w(t241, t242);
									let t244: R<1> = R([t243[0]]);
									let t245 = words1(t0);
									stj_u32(t213, t244, |j| (x0b.wrapping_add(172u64 as usize) as *mut u8).add(t245[j] as usize * 208));
									let t246 = words1(t0);
									stj_u32(t213, x8_0, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t246[j] as usize * 208));
									let t247 = words1(t0);
									stj_u32(t213, x8_4, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t247[j] as usize * 208));
									live = R([vbicq_u32(live[0], t213[0])]);
								}
							}
							let t248: R<1> = R([vbicq_u32(vandq_u32(t173[0], live[0]), t177[0])]);
							if any(&t248) {
								x9 = 0u32;
								let t249: R<1>;
								let t250 = bits(&t248);
								if t250.count_ones() <= 2 {
									let mut t251 = [0u32; 8];
									let mut t252 = t250;
									while t252 != 0 {
										let j = t252.trailing_zeros() as usize;
										t252 &= t252 - 1;
										let t253: *const u8 = ((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
										let t254 = id58af15ebada9a13(l, lid0, splat(u32::MAX), t253);
										t251[j] = t254;
									}
									t249 = core::mem::transmute::<[u32; 8], R<1>>(t251);
								} else {
									t249 = i1d154bedb7f4de09(l, lid0, t248, t3.as_ptr() as *const u8, 0u32);
								}
								x10 = t249;
								let mut t255 = t248;
								loop {
									let t256 = splat(x9);
									let t257: R<1> = R([vcltq_u32(t256[0], x10[0])]);
									t255 = R([vandq_u32(t255[0], t257[0])]);
									if !any(&t255) { break; }
									let mut t258 = Z1;
									let t259: R<2>;
									let t260 = bits(&t255);
									if t260.count_ones() <= 2 {
										let mut t261 = [0u32; 16];
										let mut t262 = t260;
										while t262 != 0 {
											let j = t262.trailing_zeros() as usize;
											t262 &= t262 - 1;
											let t263: *const u8 = ((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
											let t264 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), t263, x9);
											let t265: u64 = t264 as usize as u64;
											t261[j] = t265 as u32;
											t261[8 + j] = (t265 >> 32) as u32;
										}
										t259 = core::mem::transmute::<[u32; 16], R<2>>(t261);
									} else {
										t259 = i8c672693af5a6bcf(l, lid0, t255, t3.as_ptr() as *const u8, 0u32, x9);
									}
									x11 = t259;
									let t266 = addrs_w(x11, t255);
									let t267 = x11 + splat64(0u64);
									let t268: [usize; 8] = core::array::from_fn(|j| t266[j].wrapping_add(0u64 as u64 as usize));
									x12 = ldj_u32(|j| (t268[j] as *const u8) as *const u8);
									let t269 = x11 + splat64(4u64);
									let t270: [usize; 8] = core::array::from_fn(|j| t266[j].wrapping_add(4u64 as u64 as usize));
									x13 = ldj_u32(|j| (t270[j] as *const u8) as *const u8);
									let t271: R<1>;
									if ((x6) == (0u32)) {
										let t272: R<1> = R([vceqq_u32(x13[0], t16[0])]);
										let t273 = ix_on(t255, t0);
										let t274 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t273, 208);
										let t275: R<1> = R([vcgeq_u32(x12[0], t274[0])]);
										let t276: R<1> = R([vandq_u32(t272[0], t275[0])]);
										t271 = R([vshrq_n_u32::<31>(t276[0])]);
									} else {
										let t277: R<1> = R([vceqq_u32(x13[0], t25[0])]);
										let t278 = ix_on(t255, t0);
										let t279 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t278, 208);
										let t280: R<1> = R([vceqq_u32(x12[0], t279[0])]);
										let t281: R<1> = R([vandq_u32(t277[0], t280[0])]);
										t271 = R([vshrq_n_u32::<31>(t281[0])]);
									}
									x14 = R([vtstq_u32(t271[0], t271[0])]);
									x15 = 0u32;
									let mut t282 = t255;
									loop {
										let t283 = ix_on(t282, t0);
										let t284 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t283, 208);
										let t285 = splat(x15);
										let t286: R<1> = R([vcltq_u32(t285[0], t284[0])]);
										let t287: R<1> = R([vandq_u32(t286[0], x14[0])]);
										t282 = R([vandq_u32(t282[0], t287[0])]);
										if !any(&t282) { break; }
										let t288: R<1>;
										let t289 = bits(&t282);
										if t289.count_ones() <= 2 {
											let t290 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
											let mut t291 = [0u32; 8];
											let mut t292 = t289;
											while t292 != 0 {
												let j = t292.trailing_zeros() as usize;
												t292 &= t292 - 1;
												let t293 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t290[8 + j] as u64) << 32 | t290[j] as u64) as usize as *const u8, x15);
												t291[j] = t293;
											}
											t288 = core::mem::transmute::<[u32; 8], R<1>>(t291);
										} else {
											let t294 = splat(x15);
											t288 = i71630803d8011a34(l, lid0, t282, x11, t294);
										}
										let t295: R<1>;
										let t296 = bits(&t282);
										if t296.count_ones() <= 2 {
											let mut t297 = [0u32; 8];
											let mut t298 = t296;
											while t298 != 0 {
												let j = t298.trailing_zeros() as usize;
												t298 &= t298 - 1;
												let t299 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), x15);
												t297[j] = t299;
											}
											t295 = core::mem::transmute::<[u32; 8], R<1>>(t297);
										} else {
											let t300: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(208))]);
											let t301: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(208))]);
											let t302 = cat_w(lo(t300), lo(t301));
											let t303 = splat64(x0b as usize as u64) + t302;
											let t304 = cat_w(lo(t303), hi(t303));
											let t305 = splat(x15);
											t295 = i046cb95311d890c8(l, lid0, t282, t304, t305);
										}
										let t306: R<1> = R([vceqq_u32(t288[0], t295[0])]);
										x14 = R([vbslq_u32(t282[0], t306[0], x14[0])]);
										let t307: R<1> = R([vandq_u32(t282[0], live[0])]);
										let t308 = x15;
										x15 = x15.wrapping_add(1u32);
									}
									let t309: R<1> = R([vmvnq_u32(x14[0])]);
									let t310: R<1> = R([vandq_u32(t255[0], t309[0])]);
									if any(&t310) {
										t258 = R([vorrq_u32(t258[0], t310[0])]);
									}
									let t311: R<1> = R([vbicq_u32(vandq_u32(t255[0], live[0]), t258[0])]);
									if any(&t311) {
										if ((x6) == (0u32)) {
											let t312 = splat(4u32);
											let t313 = words1(t0);
											stj_u32(t311, t312, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t313[j] as usize * 208));
											let t314: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(208))]);
											let t315: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(208))]);
											let t316 = cat_w(lo(t314), lo(t315));
											let t317 = splat64(x0b as usize as u64) + t316;
											let t318 = cat_w(lo(t317), hi(t317));
											i2bf616801962a084(l, lid0, t311, t318, x11);
											live = R([vbicq_u32(live[0], t311[0])]);
										}
										let t319: R<1> = R([vbicq_u32(vandq_u32(t311[0], live[0]), t258[0])]);
										if any(&t319) {
											x16 = splat64(2611923443488327891u64);
											x17 = 0u32;
											let mut t320 = t319;
											loop {
												let t321 = ix_on(t320, t0);
												let t322 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t321, 208);
												let t323 = splat(x17);
												let t324: R<1> = R([vcltq_u32(t323[0], t322[0])]);
												t320 = R([vandq_u32(t320[0], t324[0])]);
												if !any(&t320) { break; }
												let t325 = ix_on(t320, t6);
												let t326 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t325, 80);
												let t327: R<2>;
												let t328 = bits(&t320);
												if t328.count_ones() <= 2 {
													let mut t329 = [0u32; 16];
													let mut t330 = t328;
													while t330 != 0 {
														let j = t330.trailing_zeros() as usize;
														t330 &= t330 - 1;
														let t331 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), x17);
														let t332: u64 = t331 as u64;
														t329[j] = t332 as u32;
														t329[8 + j] = (t332 >> 32) as u32;
													}
													t327 = core::mem::transmute::<[u32; 16], R<2>>(t329);
												} else {
													let t333: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(208))]);
													let t334: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(208))]);
													let t335 = cat_w(lo(t333), lo(t334));
													let t336 = splat64(x0b as usize as u64) + t335;
													let t337 = cat_w(lo(t336), hi(t336));
													t327 = ib450a0b110bca58b(l, lid0, t320, t337, x17);
												}
												let t338: R<2>;
												let t339 = bits(&t320);
												if t339.count_ones() <= 2 {
													let t340 = core::mem::transmute::<R<2>, [u32; 16]>(t326);
													let t341 = core::mem::transmute::<R<2>, [u32; 16]>(x16);
													let t342 = core::mem::transmute::<R<2>, [u32; 16]>(t327);
													let mut t343 = [0u32; 16];
													let mut t344 = t339;
													while t344 != 0 {
														let j = t344.trailing_zeros() as usize;
														t344 &= t344 - 1;
														let t345 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), ((t340[8 + j] as u64) << 32 | t340[j] as u64) as usize as *const u8, 0u32, (t341[8 + j] as u64) << 32 | t341[j] as u64, (t342[8 + j] as u64) << 32 | t342[j] as u64);
														let t346: u64 = t345;
														t343[j] = t346 as u32;
														t343[8 + j] = (t346 >> 32) as u32;
													}
													t338 = core::mem::transmute::<[u32; 16], R<2>>(t343);
												} else {
													t338 = i9746db4fcee249a6(l, lid0, t320, t326, 0u32, x16, t327);
												}
												x16 = R(core::array::from_fn(|r| vbslq_u32(t320[0], t338[r], x16[r])));
												let t347: R<1> = R([vandq_u32(t320[0], live[0])]);
												let t348 = x17;
												x17 = x17.wrapping_add(1u32);
											}
											let t349 = ix_on(t319, t6);
											let t350 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t349, 80);
											let t351: R<2>;
											let t352 = bits(&t319);
											if t352.count_ones() <= 2 {
												let t353 = core::mem::transmute::<R<2>, [u32; 16]>(t350);
												let t354 = core::mem::transmute::<R<2>, [u32; 16]>(x16);
												let mut t355 = [0u32; 16];
												let mut t356 = t352;
												while t356 != 0 {
													let j = t356.trailing_zeros() as usize;
													t356 &= t356 - 1;
													let t357 = i3d892b08e7df27b8(l, lid0, splat(u32::MAX), ((t353[8 + j] as u64) << 32 | t353[j] as u64) as usize as *const u8, 0u32, x9, (t354[8 + j] as u64) << 32 | t354[j] as u64);
													let t358: u64 = t357;
													t355[j] = t358 as u32;
													t355[8 + j] = (t358 >> 32) as u32;
												}
												t351 = core::mem::transmute::<[u32; 16], R<2>>(t355);
											} else {
												t351 = ic27d7adb93d375ca(l, lid0, t319, t350, 0u32, x9, x16);
											}
											x18 = t351;
											let t359 = splat(1u32);
											let t360 = words1(t0);
											stj_u32(t319, t359, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t360[j] as usize * 208));
											let t361 = splat(x9);
											let t362 = words1(t0);
											stj_u32(t319, t361, |j| (x0b.wrapping_add(156u64 as usize) as *mut u8).add(t362[j] as usize * 208));
											let t363 = shr64(x18, 32u64 as u32);
											let t364: R<1> = R([t363[0]]);
											let t365 = words1(t0);
											stj_u32(t319, t364, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t365[j] as usize * 208));
											let t366 = ix_on(t319, t0);
											let t367 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t366, 208);
											let t368: R<1> = R([x18[0]]);
											let t369: R<1> = R([vaddq_u32(t367[0], t368[0])]);
											let t370 = words1(t0);
											stj_u32(t319, t369, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t370[j] as usize * 208));
											live = R([vbicq_u32(live[0], t319[0])]);
										}
									}
									let t371: R<1> = R([vandq_u32(t255[0], live[0])]);
									let t372 = x9;
									x9 = x9.wrapping_add(1u32);
									t255 = R([vandq_u32(t255[0], live[0])]);
								}
							}
							let t373: R<1> = R([vandq_u32(t173[0], live[0])]);
							let t374 = x6;
							x6 = x6.wrapping_add(1u32);
							t173 = R([vandq_u32(t173[0], live[0])]);
						}
						if any(&live) {
							let t375: R<1> = R([vceqq_u32(x5[0], t25[0])]);
							let t376: R<1> = R([vandq_u32(live[0], t375[0])]);
							{
								live = R([vbicq_u32(live[0], t376[0])]);
							}
							if any(&live) {
								let t377 = ix_on(live, t6);
								x19 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t377, 80);
								let t378 = ix_on(live, t6);
								x20 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t378, 80);
								let mut t379 = live;
								loop {
									let t380: R<1> = R([vcltq_u32(x19[0], x20[0])]);
									t379 = R([vandq_u32(t379[0], t380[0])]);
									if !any(&t379) { break; }
									let t381: R<1> = R([vaddq_u32(x19[0], x20[0])]);
									x21 = R([vshlq_u32(t381[0], vdupq_n_s32(-1))]);
									let t382: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(208))]);
									let t383: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(208))]);
									let t384 = cat_w(lo(t382), lo(t383));
									let t385 = splat64(x0b as usize as u64) + t384;
									let t386 = cat_w(lo(t385), hi(t385));
									let t387 = i485640264fbfc78d(l, lid0, t379, t386, t3.as_ptr() as *const u8, 0u32, x21, x5);
									let t388 = splat(0i32 as u32);
									let t389: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t387[0]), vreinterpretq_s32_u32(t388[0]))]);
									let t390: R<1> = R([vandq_u32(t379[0], t389[0])]);
									{
										let t391 = splat(1u32);
										let t392: R<1> = R([vaddq_u32(x21[0], t391[0])]);
										x19 = R([vbslq_u32(t390[0], t392[0], x19[0])]);
									}
									let t393: R<1> = R([vbicq_u32(t379[0], t389[0])]);
									{
										x20 = R([vbslq_u32(t393[0], x21[0], x20[0])]);
									}
								}
								let t394 = words1(t0);
								stj_u32(live, t25, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t394[j] as usize * 208));
								let t395 = words1(t0);
								stj_u32(live, x5, |j| (x0b.wrapping_add(168u64 as usize) as *mut u8).add(t395[j] as usize * 208));
								let t396 = words1(t0);
								stj_u32(live, x19, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t396[j] as usize * 208));
							}
						}
					}
				}
			}
		}
	}
}

/// `src_written`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i34b270b57e2bb40c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> bool {
    let a0: *const u8 = (x0.wrapping_add(24usize) as *const *const u8).read_unaligned();
	let mut x1: *const u8 = core::ptr::null();
	let mut x2: bool = false;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: bool = false;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x1 = a0;
	x2 = 1i32 != 0;
	x3 = 0u32;
	loop {
		if !(x3 < (x1.wrapping_add(24usize) as *const u32).read_unaligned()) { break; }
		x4 = i369924d78e255c9f(l, lid0, live, x1, x3);
		let mut t0: bool = x2;
		if t0 {
			let mut t1: bool = x4 == 8u32;
			if !t1 {
				t1 = x4 == 16u32;
			}
			let mut t2: bool = t1;
			if !t2 {
				t2 = x4 == 32u32;
			}
			let mut t3: bool = t2;
			if !t3 {
				t3 = (x4 & (!6u32)) == 1u32;
			}
			t0 = t3;
		}
		x2 = t0;
		let t4 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	x5 = (x1.wrapping_add(12usize) as *const u32).read_unaligned();
	x6 = 0i32 != 0;
	x7 = 0u32;
	loop {
		if !(x7 < (x1.wrapping_add(24usize) as *const u32).read_unaligned()) { break; }
		let mut t5: bool = x6;
		if !t5 {
			let t6 = i369924d78e255c9f(l, lid0, live, x1, x7);
			t5 = t6 == 32u32;
		}
		x6 = t5;
		let t7 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let mut t8: bool = x2;
	if t8 {
		t8 = x5 <= 3u32;
	}
	let mut t9: bool = t8;
	if t9 {
		let mut t10: bool = x5 == 2u32;
		if t10 {
			t10 = x6;
		}
		t9 = !t10;
	}
	let mut t11: bool = t9;
	if t11 {
		t11 = (x1.wrapping_add(0usize) as *const u32).read_unaligned() <= 16u32;
	}
	res = t11;
	return res;
}

/// `wave_semi_scan_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i34e35b18512bcc10(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: *const u8 = core::ptr::null();
	let mut x24: *const u8 = core::ptr::null();
	let mut x25: *const u8 = core::ptr::null();
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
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
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
		} else {
			let t10 = i43961c6d73e6846f(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = R([vbslq_u32(t3[0], t5[0], t4[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = i6c8e98bfafafbb28(l, lid0, live, x12);
		x14 = 0u32;
		x15 = 0u32;
		x16 = 0u32;
		x17 = i0062eac0917f9572(l, lid0, live, x11);
		x18 = (arg2 as *const u32).read_unaligned();
		x19 = 0u32;
		't11: loop {
			if !(x19 < x13) { break; }
			't12: {
				let t13 = ida1ddee9d697f8f3(l, lid0, live, x12, x19, 3u32);
				x20 = (x12.wrapping_add((t13 as u64) as usize) as *const u32).read_unaligned();
				if (((x20).wrapping_shr((28u32) as u32)) != (3u32)) {
					break 't12;
				}
				let t14 = i6f91336f2336839a(l, lid0, live, x11, x12, x19, x18);
				if t14 {
					x15 = x15.wrapping_add(x20 & 268435455u32);
				} else {
					x14 = x14.wrapping_add(x20 & 268435455u32);
					let t15 = x16;
					x16 = x16.wrapping_add(1u32);
				}
			}
			let t16 = x19;
			x19 = x19.wrapping_add(1u32);
		}
		let t17: u32;
		if (((arg2.wrapping_add(4usize) as *const u32).read_unaligned()) != (0u32)) {
			t17 = 0u32;
		} else {
			let t18 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			t17 = i6c8e98bfafafbb28(l, lid0, live, t18);
		}
		x21 = t17;
		let t19 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x22 = i6c8e98bfafafbb28(l, lid0, live, t19);
		let t20: u64 = 384u32.wrapping_add(4u32.wrapping_mul(x17).wrapping_mul(x21.wrapping_add(x14))) as u64;
		let t21 = ia847df80af381a4b(l, lid0, live, arg5, 4u32, t20);
		if !(t21) {
			return;
		}
		let t22: u64 = 384u32.wrapping_add(4u32.wrapping_mul(x17).wrapping_mul(x22.wrapping_add(x15))) as u64;
		let t23 = ia847df80af381a4b(l, lid0, live, arg5, 7u32, t22);
		if !(t23) {
			return;
		}
		let t24 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(17u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i0a3059b8b2135902(l, lid0, live, x11, x12, t24, x13, x18, 3u32);
		x23 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x24 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x25 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x26 = x21;
		x27 = x22;
		x28 = 0u32;
		't25: loop {
			if !(x28 < x13) { break; }
			't26: {
				let t27 = ida1ddee9d697f8f3(l, lid0, live, x12, x28, 3u32);
				x29 = (x12.wrapping_add((t27 as u64) as usize) as *const u32).read_unaligned();
				if (((x29).wrapping_shr((28u32) as u32)) != (3u32)) {
					break 't26;
				}
				let t28 = i6f91336f2336839a(l, lid0, live, x11, x12, x28, x18);
				if t28 {
					let t29 = ida1ddee9d697f8f3(l, lid0, live, x12, x28, 3u32);
					(x12.wrapping_add((t29 as u64) as usize) as *mut u32).write_unaligned(805306368u32 | x27);
					x27 = x27.wrapping_add(x29 & 268435455u32);
				} else {
					let t30 = ida1ddee9d697f8f3(l, lid0, live, x12, x28, 3u32);
					(x12.wrapping_add((t30 as u64) as usize) as *mut u32).write_unaligned(805306368u32 | x26);
					x26 = x26.wrapping_add(x29 & 268435455u32);
				}
			}
			let t31 = x28;
			x28 = x28.wrapping_add(1u32);
		}
		(x23.wrapping_add(320usize) as *mut u32).write_unaligned(x26);
		(x23.wrapping_add(324usize) as *mut u32).write_unaligned(x17);
		(x24.wrapping_add(320usize) as *mut u32).write_unaligned(x27);
		(x24.wrapping_add(324usize) as *mut u32).write_unaligned(x17);
		let mut t32: bool = 3u32 == 1u32;
		if !t32 {
			t32 = 3u32 == 2u32;
		}
		let mut t33: bool = t32;
		if !t33 {
			t33 = 3u32 == 3u32;
		}
		if t33 {
			(x25.wrapping_add(336usize) as *mut u64).write_unaligned((x25.wrapping_add(336usize) as *const u64).read_unaligned().wrapping_add(x16 as u64));
		}
	}
}

/// `own_row`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i35014abff3753d9e(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x3, mut x5, mut x6, mut x8, mut x9, mut x10, mut x15] = [Z1; 7];
	let [mut x4, mut x7, mut x11, mut x13] = [Z2; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t1, 80);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t3, 80);
	let t5: R<1> = R([vceqq_u32(t2[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	{
		let t7 = splat(4294967295u32);
		res = R([vbslq_u32(t6[0], t7[0], res[0])]);
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t8 = ix_on(live, t0);
		let t9 = ld_u64(x1b as *const u8, t8, 80);
		let t10 = t9 + splat64(36u64);
		let t11 = lda_u32(t10, live);
		let t12 = Z1;
		let t13: R<1> = R([vceqq_u32(t11[0], t12[0])]);
		let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
		if any(&t14) {
			let t15 = ix_on(t14, t0);
			x3 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t15, 80);
			let mut t16 = t14;
			loop {
				let t17 = ix_on(t16, t0);
				let t18 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t17, 80);
				let t19: R<1> = R([vcltq_u32(x3[0], t18[0])]);
				t16 = R([vandq_u32(t16[0], t19[0])]);
				if !any(&t16) { break; }
				let t20 = i87362c40f01ecb75(l, lid0, t16, x0b, x0i, x1b, x1i, x3, x2);
				let t21: R<1> = R([vandq_u32(t16[0], t20[0])]);
				{
					res = R([vbslq_u32(t21[0], x3[0], res[0])]);
					live = R([vbicq_u32(live[0], t21[0])]);
				}
				let t22: R<1> = R([vandq_u32(t16[0], live[0])]);
				let t23 = splat(1u32);
				let t24: R<1> = R([vaddq_u32(x3[0], t23[0])]);
				let t25 = x3;
				x3 = t24;
				t16 = R([vandq_u32(t16[0], live[0])]);
			}
			let t26: R<1> = R([vandq_u32(t14[0], live[0])]);
			if any(&t26) {
				let t27 = splat(4294967295u32);
				res = R([vbslq_u32(t26[0], t27[0], res[0])]);
				live = R([vbicq_u32(live[0], t26[0])]);
			}
		}
		if any(&live) {
			let t28 = ix_on(live, t0);
			let t29 = ld_u64(x1b as *const u8, t28, 80);
			let t30 = ix_on(live, t0);
			let t31 = ld_u64(x1b as *const u8, t30, 80);
			let t32: R<1>;
			let t33 = bits(&live);
			if t33.count_ones() <= 2 {
				let t34 = core::mem::transmute::<R<2>, [u32; 16]>(t31);
				let mut t35 = [0u32; 8];
				let mut t36 = t33;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					let t37 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), ((t34[8 + j] as u64) << 32 | t34[j] as u64) as usize as *const u8, 112u32, 8u32);
					t35[j] = t37;
				}
				t32 = core::mem::transmute::<[u32; 8], R<1>>(t35);
			} else {
				let t38 = splat(112u32);
				t32 = i9b1c3f4b861184ea(l, lid0, live, t31, t38, 8u32);
			}
			let t39: R<1> = R([t32[0]]);
			x4 = t29 + cat_w(t39, Z1);
			let t40 = addrs_w(x4, live);
			let t41 = x4 + splat64(0u64);
			let t42: [usize; 8] = core::array::from_fn(|j| t40[j].wrapping_add(0u64 as u64 as usize));
			x5 = ldj_u32(|j| (t42[j] as *const u8) as *const u8);
			let t43 = x4 + splat64(4u64);
			let t44: [usize; 8] = core::array::from_fn(|j| t40[j].wrapping_add(4u64 as u64 as usize));
			let t45 = ldj_u32(|j| (t44[j] as *const u8) as *const u8);
			let t46: R<1> = R([vcneq_u32(t45[0], t12[0])]);
			let t47: R<1> = R([vandq_u32(live[0], t46[0])]);
			if any(&t47) {
				let t48 = x4 + splat64(8u64);
				let t49: [usize; 8] = core::array::from_fn(|j| t40[j].wrapping_add(8u64 as u64 as usize));
				x6 = ldj_u16(|j| (t49[j] as *const u8) as *const u8);
				x7 = ie9973d9df5f86198(l, lid0, t47, x0b, x0i, x2, x6);
				let t50 = ix_on(t47, t0);
				x8 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t50, 80);
				let t51 = ix_on(t47, t0);
				x9 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t51, 80);
				let mut t52 = t47;
				loop {
					let t53: R<1> = R([vcltq_u32(x8[0], x9[0])]);
					t52 = R([vandq_u32(t52[0], t53[0])]);
					if !any(&t52) { break; }
					let t54: R<1> = R([vaddq_u32(x8[0], x9[0])]);
					x10 = R([vshlq_u32(t54[0], vdupq_n_s32(-1))]);
					let t55 = ie6dfbb56dc12d7be(l, lid0, t52, x1b, x1i, x10, x6);
					let t56 = lt64s(t55, x7);
					let t57: R<1> = R([vandq_u32(t52[0], t56[0])]);
					{
						let t58 = splat(1u32);
						let t59: R<1> = R([vaddq_u32(x10[0], t58[0])]);
						x8 = R([vbslq_u32(t57[0], t59[0], x8[0])]);
					}
					let t60: R<1> = R([vbicq_u32(t52[0], t56[0])]);
					{
						x9 = R([vbslq_u32(t60[0], x10[0], x9[0])]);
					}
				}
				let mut t61 = t47;
				loop {
					let t62 = ix_on(t61, t0);
					let t63 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t62, 80);
					let t64: R<1> = R([vcltq_u32(x8[0], t63[0])]);
					let t65: R<1> = R([vandq_u32(t61[0], t64[0])]);
					let mut t66: R<1> = t64;
					if any(&t65) {
						let t67 = ie6dfbb56dc12d7be(l, lid0, t65, x1b, x1i, x8, x6);
						let t68 = eq64(t67, x7);
						t66 = R([vbslq_u32(t65[0], t68[0], t66[0])]);
					}
					t61 = R([vandq_u32(t61[0], t66[0])]);
					if !any(&t61) { break; }
					let t69 = i87362c40f01ecb75(l, lid0, t61, x0b, x0i, x1b, x1i, x8, x2);
					let t70: R<1> = R([vandq_u32(t61[0], t69[0])]);
					{
						res = R([vbslq_u32(t70[0], x8[0], res[0])]);
						live = R([vbicq_u32(live[0], t70[0])]);
					}
					let t71: R<1> = R([vandq_u32(t61[0], live[0])]);
					let t72 = splat(1u32);
					let t73: R<1> = R([vaddq_u32(x8[0], t72[0])]);
					let t74 = x8;
					x8 = t73;
					t61 = R([vandq_u32(t61[0], live[0])]);
				}
				let t75: R<1> = R([vandq_u32(t47[0], live[0])]);
				if any(&t75) {
					let t76 = splat(4294967295u32);
					res = R([vbslq_u32(t75[0], t76[0], res[0])]);
					live = R([vbicq_u32(live[0], t75[0])]);
				}
			}
			if any(&live) {
				x11 = splat64(2611923443488327891u64);
				x12 = 0u32;
				let mut t77 = live;
				loop {
					let t78 = splat(x12);
					let t79: R<1> = R([vcltq_u32(t78[0], x5[0])]);
					t77 = R([vandq_u32(t77[0], t79[0])]);
					if !any(&t77) { break; }
					let t80 = ix_on(t77, t0);
					let t81 = ld_u64(x1b as *const u8, t80, 80);
					let t82 = x4 + splat64(8u64);
					let t83: [usize; 8] = core::array::from_fn(|j| t40[j].wrapping_add(8u64 as u64 as usize));
					let t84 = t82 + splat64(2u32.wrapping_mul(x12) as u64);
					let t85: [usize; 8] = core::array::from_fn(|j| t83[j].wrapping_add((2u32.wrapping_mul(x12) as u64) as u64 as usize));
					let t86 = ldj_u16(|j| (t85[j] as *const u8) as *const u8);
					let t87 = ie9973d9df5f86198(l, lid0, t77, x0b, x0i, x2, t86);
					let t88: R<2>;
					let t89 = bits(&t77);
					if t89.count_ones() <= 2 {
						let t90 = core::mem::transmute::<R<2>, [u32; 16]>(t81);
						let t91 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
						let t92 = core::mem::transmute::<R<2>, [u32; 16]>(t87);
						let mut t93 = [0u32; 16];
						let mut t94 = t89;
						while t94 != 0 {
							let j = t94.trailing_zeros() as usize;
							t94 &= t94 - 1;
							let t95 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), ((t90[8 + j] as u64) << 32 | t90[j] as u64) as usize as *const u8, 0u32, (t91[8 + j] as u64) << 32 | t91[j] as u64, (t92[8 + j] as u64) << 32 | t92[j] as u64);
							let t96: u64 = t95;
							t93[j] = t96 as u32;
							t93[8 + j] = (t96 >> 32) as u32;
						}
						t88 = core::mem::transmute::<[u32; 16], R<2>>(t93);
					} else {
						t88 = i9746db4fcee249a6(l, lid0, t77, t81, 0u32, x11, t87);
					}
					x11 = R(core::array::from_fn(|r| vbslq_u32(t77[0], t88[r], x11[r])));
					let t97: R<1> = R([vandq_u32(t77[0], live[0])]);
					let t98 = x12;
					x12 = x12.wrapping_add(1u32);
				}
				let t99 = ix_on(live, t0);
				let t100 = ld_u64(x1b as *const u8, t99, 80);
				let t101: R<2>;
				let t102 = bits(&live);
				if t102.count_ones() <= 2 {
					let t103 = core::mem::transmute::<R<2>, [u32; 16]>(t100);
					let t104 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
					let mut t105 = [0u32; 16];
					let mut t106 = t102;
					while t106 != 0 {
						let j = t106.trailing_zeros() as usize;
						t106 &= t106 - 1;
						let t107 = i3d892b08e7df27b8(l, lid0, splat(u32::MAX), ((t103[8 + j] as u64) << 32 | t103[j] as u64) as usize as *const u8, 0u32, 0u32, (t104[8 + j] as u64) << 32 | t104[j] as u64);
						let t108: u64 = t107;
						t105[j] = t108 as u32;
						t105[8 + j] = (t108 >> 32) as u32;
					}
					t101 = core::mem::transmute::<[u32; 16], R<2>>(t105);
				} else {
					t101 = ic27d7adb93d375ca(l, lid0, live, t100, 0u32, 0u32, x11);
				}
				x13 = t101;
				x14 = 0u32;
				let mut t109 = live;
				loop {
					let t110: R<1> = R([x13[0]]);
					let t111 = splat(x14);
					let t112: R<1> = R([vcltq_u32(t111[0], t110[0])]);
					t109 = R([vandq_u32(t109[0], t112[0])]);
					if !any(&t109) { break; }
					let t113 = ix_on(t109, t0);
					let t114 = ld_u64(x1b as *const u8, t113, 80);
					let t115 = shr64(x13, 32u64 as u32);
					let t116: R<1> = R([t115[0]]);
					let t117 = splat(x14);
					let t118: R<1> = R([vaddq_u32(t116[0], t117[0])]);
					let t119: R<1>;
					let t120 = bits(&t109);
					if t120.count_ones() <= 2 {
						let t121 = core::mem::transmute::<R<2>, [u32; 16]>(t114);
						let t122 = core::mem::transmute::<R<1>, [u32; 8]>(t118);
						let mut t123 = [0u32; 8];
						let mut t124 = t120;
						while t124 != 0 {
							let j = t124.trailing_zeros() as usize;
							t124 &= t124 - 1;
							let t125 = i865fa900732b7e2f(l, lid0, splat(u32::MAX), ((t121[8 + j] as u64) << 32 | t121[j] as u64) as usize as *const u8, 0u32, 0u32, t122[j]);
							t123[j] = t125;
						}
						t119 = core::mem::transmute::<[u32; 8], R<1>>(t123);
					} else {
						t119 = ibaa008ab1e0cd56f(l, lid0, t109, t114, 0u32, t12, t118);
					}
					x15 = t119;
					let t126 = i87362c40f01ecb75(l, lid0, t109, x0b, x0i, x1b, x1i, x15, x2);
					let t127: R<1> = R([vandq_u32(t109[0], t126[0])]);
					{
						res = R([vbslq_u32(t127[0], x15[0], res[0])]);
						live = R([vbicq_u32(live[0], t127[0])]);
					}
					let t128: R<1> = R([vandq_u32(t109[0], live[0])]);
					let t129 = x14;
					x14 = x14.wrapping_add(1u32);
					t109 = R([vandq_u32(t109[0], live[0])]);
				}
				if any(&live) {
					let t130 = splat(4294967295u32);
					res = R([vbslq_u32(live[0], t130[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `ch_view_node_col`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i353605ab1b6da8e1(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(2u32);
	let t1: R<1> = R([vceqq_u32(x0[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		let t5 = splat(3u32);
		t2 = R([vbslq_u32(t3[0], t5[0], t2[0])]);
	}
	{
		let t6 = splat(3u32);
		let t7: R<1> = R([vceqq_u32(x0[0], t6[0])]);
		let mut t8 = Z1;
		let t9: R<1> = R([vandq_u32(t4[0], t7[0])]);
		let t10: R<1> = R([vbicq_u32(t4[0], t7[0])]);
		{
			t8 = R([vbslq_u32(t9[0], t0[0], t8[0])]);
		}
		{
			let t11 = splat(6u32);
			let t12: R<1> = R([vceqq_u32(x0[0], t11[0])]);
			let mut t13 = Z1;
			let t14: R<1> = R([vandq_u32(t10[0], t12[0])]);
			let t15: R<1> = R([vbicq_u32(t10[0], t12[0])]);
			{
				let t16 = splat(4294967295u32);
				t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
			}
			{
				let t17 = splat(1u32);
				t13 = R([vbslq_u32(t15[0], t17[0], t13[0])]);
			}
			t8 = R([vbslq_u32(t10[0], t13[0], t8[0])]);
		}
		t2 = R([vbslq_u32(t4[0], t8[0], t2[0])]);
	}
	res = t2;
	return res;
}

/// `ch_lower_fn`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i35493cba2245b8f3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>, x3: R<1>, x4: R<2>, x5: R<2>, x6: R<1>, x7: &mut R<1>, x8: &mut R<1>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x26: u32 = 0;
	let [mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x27, mut x28, mut x29, mut x30, mut x32, mut x33, mut x34] = [Z1; 21];
	let [mut x9, mut x10, mut x11, mut x31] = [Z2; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x9 = i28f2cc2fe7408237(l, lid0, live, x0, x6);
	x10 = ia88efc4e3f2d8073(l, lid0, live, x0, x6);
	let t0 = splat64(a0 as usize as u64);
	let t1 = splat(a1);
	let t2 = splat(5u32);
	x11 = ie66e47c31f67939d(l, lid0, live, t0, t1, x6, t2);
	x12 = ie8e949bf2fc88d66(l, lid0, live, x0, x4, x5, x9, x10);
	let t3 = splat(4294967295u32);
	x15 = t3;
	let t4 = i581b211b637d0ec6(l, lid0, live, x0, x1, x2, x3, x4, x5, x6, x12, &mut x13, &mut x14);
	let mut t5 = Z1;
	let t6: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t4[0])]);
	if any(&t6) {
		let t8 = splat64(x1 as usize as u64);
		let t9 = ic30c50c8b55f097b(l, lid0, t6, t8, x11, x12, x13, x14, &mut x15);
		t5 = R([vbslq_u32(t6[0], t9[0], t5[0])]);
	}
	{
		t5 = R([vbslq_u32(t7[0], t3[0], t5[0])]);
	}
	x16 = t5;
	let t10: R<1> = R([vceqq_u32(x16[0], t3[0])]);
	let t11: R<1> = R([vandq_u32(live[0], t10[0])]);
	if any(&t11) {
		let t12 = Z1;
		let t13: R<1> = R([vceqq_u32(x12[0], t12[0])]);
		let mut t14 = Z1;
		let t15: R<1> = R([vandq_u32(t11[0], t13[0])]);
		let t16: R<1> = R([vbicq_u32(t11[0], t13[0])]);
		{
			t14 = R([vbslq_u32(t15[0], t12[0], t14[0])]);
		}
		{
			let t17 = splat(1u32);
			let t18: R<1> = R([vsubq_u32(x12[0], t17[0])]);
			t14 = R([vbslq_u32(t16[0], t18[0], t14[0])]);
		}
		let t19: R<1>;
		let t20 = bits(&t11);
		if t20.count_ones() <= 2 {
			let t21 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
			let t22 = core::mem::transmute::<R<1>, [u32; 8]>(t14);
			let mut t23 = [0u32; 8];
			let mut t24 = t20;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = i5b15aa6af28abf99(l, lid0, splat(u32::MAX), x1, ((t21[8 + j] as u64) << 32 | t21[j] as u64) as i64, t22[j]);
				t23[j] = t25;
			}
			t19 = core::mem::transmute::<[u32; 8], R<1>>(t23);
		} else {
			let t26 = splat64(x1 as usize as u64);
			t19 = ib78d51f9eb30ea9d(l, lid0, t11, t26, x11, t14);
		}
		let t27: R<1> = R([vceqq_u32(t19[0], t3[0])]);
		let mut t28 = Z1;
		let t29: R<1> = R([vandq_u32(t11[0], t27[0])]);
		let t30: R<1> = R([vbicq_u32(t11[0], t27[0])]);
		{
			let t31 = splat(10u32);
			t28 = R([vbslq_u32(t29[0], t31[0], t28[0])]);
		}
		{
			let t32 = splat(11u32);
			t28 = R([vbslq_u32(t30[0], t32[0], t28[0])]);
		}
		res = R([vbslq_u32(t11[0], t28[0], res[0])]);
		live = R([vbicq_u32(live[0], t11[0])]);
	}
	if any(&live) {
		let t33 = splat(1u32);
		x17 = R([vsubq_u32(x12[0], t33[0])]);
		let t34: R<1>;
		let t35 = bits(&live);
		if t35.count_ones() <= 2 {
			let t36 = core::mem::transmute::<R<1>, [u32; 8]>(x15);
			let mut t37 = [0u32; 8];
			let mut t38 = t35;
			while t38 != 0 {
				let j = t38.trailing_zeros() as usize;
				t38 &= t38 - 1;
				let t39 = idbefb54a0955186d(l, lid0, splat(u32::MAX), x1, t36[j]);
				t37[j] = if t39 { u32::MAX } else { 0 };
			}
			t34 = core::mem::transmute::<[u32; 8], R<1>>(t37);
		} else {
			let t40 = splat64(x1 as usize as u64);
			t34 = id448eb15a6b06b6c(l, lid0, live, t40, x15);
		}
		x18 = t34;
		let t41: R<1>;
		let t42 = bits(&live);
		if t42.count_ones() <= 2 {
			let t43 = core::mem::transmute::<R<1>, [u32; 8]>(x15);
			let mut t44 = [0u32; 8];
			let mut t45 = t42;
			while t45 != 0 {
				let j = t45.trailing_zeros() as usize;
				t45 &= t45 - 1;
				let t46 = i9833b5c5f577dee1(l, lid0, splat(u32::MAX), x1, t43[j]);
				t44[j] = t46;
			}
			t41 = core::mem::transmute::<[u32; 8], R<1>>(t44);
		} else {
			t41 = idb2fdb2ca82903be(l, lid0, live, x1, x15);
		}
		x19 = t41;
		x20 = x17;
		x21 = splat(528u32);
		x22 = x17;
		let t47 = Z1;
		let t48: R<1> = R([vcneq_u32(x16[0], t47[0])]);
		let t49: R<1> = R([vandq_u32(live[0], t48[0])]);
		{
			let t50: R<1> = R([vaddq_u32(t33[0], x16[0])]);
			let t51: R<1>;
			let t52 = bits(&t49);
			if t52.count_ones() <= 2 {
				let t53 = core::mem::transmute::<R<1>, [u32; 8]>(x15);
				let t54 = core::mem::transmute::<R<1>, [u32; 8]>(t50);
				let mut t55 = [0u32; 8];
				let mut t56 = t52;
				while t56 != 0 {
					let j = t56.trailing_zeros() as usize;
					t56 &= t56 - 1;
					let t57 = i620aca10881b087b(l, lid0, splat(u32::MAX), x1, t53[j], t54[j]);
					t55[j] = t57;
				}
				t51 = core::mem::transmute::<[u32; 8], R<1>>(t55);
			} else {
				let t58 = splat64(x1 as usize as u64);
				t51 = i3e91ac5fac0f36e0(l, lid0, t49, t58, x15, t50);
			}
			x23 = t51;
			let t59: R<1> = R([vshlq_u32(x23[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
			let t60 = splat(255u32);
			let t61: R<1> = R([vandq_u32(t59[0], t60[0])]);
			x19 = R([vbslq_u32(t49[0], t61[0], x19[0])]);
			let t62: R<1> = R([vshlq_u32(x23[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
			let t63 = splat(15u32);
			let t64: R<1> = R([vandq_u32(t62[0], t63[0])]);
			x20 = R([vbslq_u32(t49[0], t64[0], x20[0])]);
			let t65: R<1> = R([vshlq_u32(x23[0], vnegq_s32(vdupq_n_s32((20u32 & 31) as i32)))]);
			x21 = R([vbslq_u32(t49[0], t65[0], x21[0])]);
			let t66: R<1> = R([vshlq_u32(x23[0], vnegq_s32(vdupq_n_s32((4u32 & 31) as i32)))]);
			let t67: R<1> = R([vandq_u32(t66[0], t63[0])]);
			let t68: R<1>;
			let t69 = bits(&t49);
			if t69.count_ones() <= 2 {
				let t70 = core::mem::transmute::<R<1>, [u32; 8]>(t67);
				let t71 = core::mem::transmute::<R<1>, [u32; 8]>(x18);
				let mut t72 = [0u32; 8];
				let mut t73 = t69;
				while t73 != 0 {
					let j = t73.trailing_zeros() as usize;
					t73 &= t73 - 1;
					let t74 = i78ce11b17dacbd26(l, lid0, splat(u32::MAX), t70[j], t71[j] != 0);
					t72[j] = t74;
				}
				t68 = core::mem::transmute::<[u32; 8], R<1>>(t72);
			} else {
				t68 = i64bf722434a89e9e(l, lid0, t49, t67, x18);
			}
			x22 = R([vbslq_u32(t49[0], t68[0], x22[0])]);
		}
		let t75 = splat(4u32);
		let t76: R<1> = R([vmulq_u32(t75[0], x3[0])]);
		let t77: R<1> = R([vaddq_u32(x2[0], t76[0])]);
		let t78 = splat(9u32);
		let t79 = words1(t77);
		stj_u32(live, t78, |j| (x1 as *mut u8).add(t79[j] as usize * 1));
		let t80: R<1> = R([x11[0]]);
		let t81: R<1> = R([vaddq_u32(x3[0], t33[0])]);
		let t82: R<1> = R([vmulq_u32(t75[0], t81[0])]);
		let t83: R<1> = R([vaddq_u32(x2[0], t82[0])]);
		let t84 = words1(t83);
		stj_u32(live, t80, |j| (x1 as *mut u8).add(t84[j] as usize * 1));
		let t85: R<1> = R([vaddq_u32(x20[0], t33[0])]);
		let t86 = splat(2u32);
		let t87: R<1> = R([vaddq_u32(x3[0], t86[0])]);
		let t88: R<1> = R([vmulq_u32(t75[0], t87[0])]);
		let t89: R<1> = R([vaddq_u32(x2[0], t88[0])]);
		let t90 = words1(t89);
		stj_u32(live, t85, |j| (x1 as *mut u8).add(t90[j] as usize * 1));
		let t91 = splat(3u32);
		let t92: R<1> = R([vaddq_u32(x3[0], t91[0])]);
		let t93: R<1> = R([vmulq_u32(t75[0], t92[0])]);
		let t94: R<1> = R([vaddq_u32(x2[0], t93[0])]);
		let t95 = words1(t94);
		stj_u32(live, x19, |j| (x1 as *mut u8).add(t95[j] as usize * 1));
		let t96: R<1> = R([x9[0]]);
		let t97: R<1> = R([vaddq_u32(x3[0], t75[0])]);
		let t98: R<1> = R([vmulq_u32(t75[0], t97[0])]);
		let t99: R<1> = R([vaddq_u32(x2[0], t98[0])]);
		let t100 = words1(t99);
		stj_u32(live, t96, |j| (x1 as *mut u8).add(t100[j] as usize * 1));
		let t101: R<1> = R([x10[0]]);
		let t102: R<1> = R([vaddq_u32(x3[0], t2[0])]);
		let t103: R<1> = R([vmulq_u32(t75[0], t102[0])]);
		let t104: R<1> = R([vaddq_u32(x2[0], t103[0])]);
		let t105 = words1(t104);
		stj_u32(live, t101, |j| (x1 as *mut u8).add(t105[j] as usize * 1));
		let t106 = splat(6u32);
		let t107: R<1> = R([vaddq_u32(x3[0], t106[0])]);
		let t108: R<1> = R([vmulq_u32(t75[0], t107[0])]);
		let t109: R<1> = R([vaddq_u32(x2[0], t108[0])]);
		let t110 = words1(t109);
		stj_u32(live, t3, |j| (x1 as *mut u8).add(t110[j] as usize * 1));
		let t111 = splat(7u32);
		let t112: R<1> = R([vaddq_u32(x3[0], t111[0])]);
		let t113: R<1> = R([vmulq_u32(t75[0], t112[0])]);
		let t114: R<1> = R([vaddq_u32(x2[0], t113[0])]);
		let t115 = words1(t114);
		stj_u32(live, t47, |j| (x1 as *mut u8).add(t115[j] as usize * 1));
		x24 = t3;
		x25 = t47;
		x26 = 0u32;
		let mut t116 = live;
		loop {
			let t117 = splat(x26);
			let t118: R<1> = R([vcleq_u32(t117[0], x20[0])]);
			t116 = R([vandq_u32(t116[0], t118[0])]);
			if !any(&t116) { break; }
			let t119 = splat(8u32);
			let t120: R<1> = R([vaddq_u32(x3[0], t119[0])]);
			let t121 = splat(4u32.wrapping_mul(x26));
			x27 = R([vaddq_u32(t120[0], t121[0])]);
			let t122: R<1> = R([vmulq_u32(t75[0], x27[0])]);
			let t123: R<1> = R([vaddq_u32(x2[0], t122[0])]);
			let t124 = words1(t123);
			stj_u32(t116, t47, |j| (x1 as *mut u8).add(t124[j] as usize * 1));
			let t125 = splat(x26);
			let t126: R<1> = R([vceqq_u32(t125[0], x20[0])]);
			let mut t127 = Z1;
			let t128: R<1> = R([vandq_u32(t116[0], t126[0])]);
			let t129: R<1> = R([vbicq_u32(t116[0], t126[0])]);
			{
				t127 = R([vbslq_u32(t128[0], t3[0], t127[0])]);
			}
			{
				let t130: R<1> = R([vshlq_u32(x21[0], vnegq_s32(vdupq_n_s32((4u32.wrapping_mul(x26) & 31) as i32)))]);
				let t131 = splat(15u32);
				let t132: R<1> = R([vandq_u32(t130[0], t131[0])]);
				t127 = R([vbslq_u32(t129[0], t132[0], t127[0])]);
			}
			x28 = t127;
			x29 = t111;
			x30 = t47;
			let t133 = splat64(0i64 as u64);
			x31 = t133;
			let t134 = splat(15u32);
			let t135: R<1> = R([vcneq_u32(x28[0], t134[0])]);
			let t136: R<1> = R([vandq_u32(t116[0], t135[0])]);
			if any(&t136) {
				let t137 = splat(x26);
				let t138: R<1> = R([vceqq_u32(t137[0], x20[0])]);
				let mut t139 = Z1;
				let t140: R<1> = R([vandq_u32(t136[0], t138[0])]);
				let t141: R<1> = R([vbicq_u32(t136[0], t138[0])]);
				{
					t139 = R([vbslq_u32(t140[0], x22[0], t139[0])]);
				}
				if any(&t141) {
					let t142 = splat(14u32);
					let t143: R<1> = R([vceqq_u32(x28[0], t142[0])]);
					let mut t144 = Z1;
					let t145: R<1> = R([vandq_u32(t141[0], t143[0])]);
					let t146: R<1> = R([vbicq_u32(t141[0], t143[0])]);
					{
						t144 = R([vbslq_u32(t145[0], x17[0], t144[0])]);
					}
					if any(&t146) {
						let t147: R<1>;
						let t148 = bits(&t146);
						if t148.count_ones() <= 2 {
							let t149 = core::mem::transmute::<R<1>, [u32; 8]>(x28);
							let t150 = core::mem::transmute::<R<1>, [u32; 8]>(x18);
							let mut t151 = [0u32; 8];
							let mut t152 = t148;
							while t152 != 0 {
								let j = t152.trailing_zeros() as usize;
								t152 &= t152 - 1;
								let t153 = i78ce11b17dacbd26(l, lid0, splat(u32::MAX), t149[j], t150[j] != 0);
								t151[j] = t153;
							}
							t147 = core::mem::transmute::<[u32; 8], R<1>>(t151);
						} else {
							t147 = i64bf722434a89e9e(l, lid0, t146, x28, x18);
						}
						t144 = R([vbslq_u32(t146[0], t147[0], t144[0])]);
					}
					t139 = R([vbslq_u32(t141[0], t144[0], t139[0])]);
				}
				x32 = t139;
				let t154 = splat64(x1 as usize as u64);
				x33 = i5d79743b52ef3971(l, lid0, t136, x0, t154, x4, x5, x6, x32);
				let t155: R<1> = R([vceqq_u32(x33[0], t3[0])]);
				let mut t156 = Z1;
				let t157: R<1> = R([vandq_u32(t136[0], t155[0])]);
				let t158: R<1> = R([vbicq_u32(t136[0], t155[0])]);
				{
					t156 = R([vbslq_u32(t157[0], t47[0], t156[0])]);
				}
				if any(&t158) {
					let t159 = cat_w(lo(x33), Z1);
					let t160 = i3fa33d6c9ecdfd8b(l, lid0, t158, x0, x4, t159, &mut x31);
					t156 = R([vbslq_u32(t158[0], t160[0], t156[0])]);
				}
				x29 = R([vbslq_u32(t136[0], t156[0], x29[0])]);
				let t161: R<1> = R([vceqq_u32(x33[0], t3[0])]);
				let t162: R<1> = R([vandq_u32(t136[0], t161[0])]);
				{
					x31 = R(core::array::from_fn(|r| vbslq_u32(t162[0], t133[r], x31[r])));
				}
			}
			let t163: R<1> = R([vceqq_u32(x29[0], t33[0])]);
			let t164: R<1> = R([vandq_u32(t116[0], t163[0])]);
			if any(&t164) {
				let t165: R<1>;
				let t166 = bits(&t164);
				if t166.count_ones() <= 2 {
					let t167 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
					let t168 = core::mem::transmute::<R<1>, [u32; 8]>(x27);
					let t169 = core::mem::transmute::<R<2>, [u32; 16]>(x31);
					let mut t170 = [0u32; 8];
					let mut t171 = t166;
					while t171 != 0 {
						let j = t171.trailing_zeros() as usize;
						t171 &= t171 - 1;
						let t172 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t167[j], t168[j], ((t169[8 + j] as u64) << 32 | t169[j] as u64) as i64);
						t170[j] = t172;
					}
					t165 = core::mem::transmute::<[u32; 8], R<1>>(t170);
				} else {
					t165 = i942dc814623c258a(l, lid0, t164, x1, x2, x27, x31);
				}
				x34 = t165;
				let t173: R<1> = R([vcneq_u32(x34[0], t3[0])]);
				let t174: R<1> = R([vandq_u32(t164[0], t173[0])]);
				if any(&t174) {
					x29 = R([vbslq_u32(t174[0], t86[0], x29[0])]);
					let t175: R<1> = R([vaddq_u32(x34[0], t33[0])]);
					let t176: R<1> = R([vmulq_u32(t75[0], t175[0])]);
					let t177: R<1> = R([vaddq_u32(x2[0], t176[0])]);
					let t178 = ix_on(t174, t177);
					let t179 = ld_u32(x1 as *const u8, t178, 1);
					x30 = R([vbslq_u32(t174[0], t179[0], x30[0])]);
				}
				let t180: R<1> = R([vbicq_u32(t164[0], t173[0])]);
				if any(&t180) {
					let t181 = splat(x26);
					let t182: R<1> = R([vceqq_u32(t181[0], x20[0])]);
					let t183: R<1> = R([vandq_u32(t180[0], t182[0])]);
					if any(&t183) {
						x24 = R([vbslq_u32(t183[0], (*(core::ptr::addr_of_mut!(*x7) as *mut [R<1>; 1]))[0].0[0], x24[0])]);
						let t184: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x7) as *mut [R<1>; 1]))[0].0[0], t33[0])]);
						(*(core::ptr::addr_of_mut!(*x7) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t183[0], t184[0], (*(core::ptr::addr_of_mut!(*x7) as *mut [R<1>; 1]))[0].0[0])]);
						let t185: R<1>;
						let t186 = bits(&t183);
						if t186.count_ones() <= 2 {
							let t187 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
							let mut t188 = [0u32; 8];
							let mut t189 = t186;
							while t189 != 0 {
								let j = t189.trailing_zeros() as usize;
								t189 &= t189 - 1;
								let t190 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), t187[j], 253u32, 0u32);
								t188[j] = t190;
							}
							t185 = core::mem::transmute::<[u32; 8], R<1>>(t188);
						} else {
							let t191 = splat(253u32);
							t185 = i0ccbb6aa19eaf48c(l, lid0, t183, x24, t191, 0u32);
						}
						x30 = R([vbslq_u32(t183[0], t185[0], x30[0])]);
					}
					let t192: R<1> = R([vbicq_u32(t180[0], t182[0])]);
					{
						let t193 = splat(11u32);
						res = R([vbslq_u32(t192[0], t193[0], res[0])]);
						live = R([vbicq_u32(live[0], t192[0])]);
					}
				}
			}
			let t194: R<1> = R([vbicq_u32(t116[0], t163[0])]);
			if any(&t194) {
				let t195: R<1> = R([vceqq_u32(x29[0], t106[0])]);
				let t196: R<1> = R([vandq_u32(t194[0], t195[0])]);
				if any(&t196) {
					let t197 = splat(x26);
					let t198: R<1> = R([vcneq_u32(t197[0], x20[0])]);
					let t199: R<1> = R([vandq_u32(t196[0], t198[0])]);
					{
						let t200 = splat(11u32);
						res = R([vbslq_u32(t199[0], t200[0], res[0])]);
						live = R([vbicq_u32(live[0], t199[0])]);
					}
				}
				let t201: R<1> = R([vbicq_u32(t194[0], t195[0])]);
				if any(&t201) {
					let t202: R<1> = R([vceqq_u32(x29[0], t47[0])]);
					let t203: R<1> = R([vandq_u32(t201[0], t202[0])]);
					{
						res = R([vbslq_u32(t203[0], t119[0], res[0])]);
						live = R([vbicq_u32(live[0], t203[0])]);
					}
				}
			}
			let t204: R<1> = R([vandq_u32(t116[0], live[0])]);
			if any(&t204) {
				let t205: R<1> = R([vceqq_u32(x29[0], t86[0])]);
				let t206: R<1> = R([vceqq_u32(x29[0], t75[0])]);
				let t207: R<1> = R([vorrq_u32(t205[0], t206[0])]);
				let t208: R<1> = R([vceqq_u32(x29[0], t2[0])]);
				let t209: R<1> = R([vorrq_u32(t207[0], t208[0])]);
				let t210: R<1> = R([vceqq_u32(x29[0], t111[0])]);
				let t211: R<1> = R([vorrq_u32(t209[0], t210[0])]);
				let t212: R<1> = R([vandq_u32(t204[0], t211[0])]);
				{
					let t213 = splat(1u32.wrapping_shl(x26 as u32));
					let t214: R<1> = R([vorrq_u32(x25[0], t213[0])]);
					x25 = R([vbslq_u32(t212[0], t214[0], x25[0])]);
				}
				let t215: R<1> = R([vmulq_u32(t75[0], x27[0])]);
				let t216: R<1> = R([vaddq_u32(x2[0], t215[0])]);
				let t217 = words1(t216);
				stj_u32(t204, x29, |j| (x1 as *mut u8).add(t217[j] as usize * 1));
				let t218: R<1> = R([vaddq_u32(x27[0], t33[0])]);
				let t219: R<1> = R([vmulq_u32(t75[0], t218[0])]);
				let t220: R<1> = R([vaddq_u32(x2[0], t219[0])]);
				let t221 = words1(t220);
				stj_u32(t204, x30, |j| (x1 as *mut u8).add(t221[j] as usize * 1));
				let t222: R<1> = R([x31[0]]);
				let t223: R<1> = R([vaddq_u32(x27[0], t86[0])]);
				let t224: R<1> = R([vmulq_u32(t75[0], t223[0])]);
				let t225: R<1> = R([vaddq_u32(x2[0], t224[0])]);
				let t226 = words1(t225);
				stj_u32(t204, t222, |j| (x1 as *mut u8).add(t226[j] as usize * 1));
				let t227 = shr64(x31, 32u64 as u32);
				let t228: R<1> = R([t227[0]]);
				let t229: R<1> = R([vaddq_u32(x27[0], t91[0])]);
				let t230: R<1> = R([vmulq_u32(t75[0], t229[0])]);
				let t231: R<1> = R([vaddq_u32(x2[0], t230[0])]);
				let t232 = words1(t231);
				stj_u32(t204, t228, |j| (x1 as *mut u8).add(t232[j] as usize * 1));
			}
			let t233: R<1> = R([vandq_u32(t116[0], live[0])]);
			let t234 = x26;
			x26 = x26.wrapping_add(1u32);
			t116 = R([vandq_u32(t116[0], live[0])]);
		}
		if any(&live) {
			let t235: R<1> = R([vaddq_u32(x3[0], t106[0])]);
			let t236: R<1> = R([vmulq_u32(t75[0], t235[0])]);
			let t237: R<1> = R([vaddq_u32(x2[0], t236[0])]);
			let t238 = words1(t237);
			stj_u32(live, x24, |j| (x1 as *mut u8).add(t238[j] as usize * 1));
			let t239: R<1> = R([vaddq_u32(x3[0], t111[0])]);
			let t240: R<1> = R([vmulq_u32(t75[0], t239[0])]);
			let t241: R<1> = R([vaddq_u32(x2[0], t240[0])]);
			let t242 = words1(t241);
			stj_u32(live, x25, |j| (x1 as *mut u8).add(t242[j] as usize * 1));
			let t243 = splat(8u32);
			let t244: R<1> = R([vaddq_u32(x3[0], t243[0])]);
			let t245: R<1> = R([vaddq_u32(x20[0], t33[0])]);
			let t246: R<1> = R([vmulq_u32(t75[0], t245[0])]);
			let t247: R<1> = R([vaddq_u32(t244[0], t246[0])]);
			(*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t247[0], (*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0].0[0])]);
			res = R([vbslq_u32(live[0], t47[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `own_live`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i357ea2888a1ba8cd(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3b: *const u8, x3i: u32, x4: R<1>) -> R<1> {
	let mut x7: u32 = 0;
	let mut x6 = Z1;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i610e5ce143c83d76(l, lid0, live, x3b, x3i, x4);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x5 = id0695e48ca7b7639(l, lid0, live, x3b, x3i, x4);
		x6 = x1;
		let mut t4 = live;
		loop {
			let t5: R<1> = R([vcneq_u32(x6[0], x2[0])]);
			t4 = R([vandq_u32(t4[0], t5[0])]);
			if !any(&t4) { break; }
			let t6 = i8606449c724b172b(l, lid0, t4, x0, x6);
			let t7 = i50a18c2f15f193fd(l, lid0, t4, t6.as_ptr() as *const u8, 0u32, x3b, x3i, x5, x4);
			let t8: R<1> = R([vandq_u32(t4[0], t7[0])]);
			{
				let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t8[0], t9[0], res[0])]);
				live = R([vbicq_u32(live[0], t8[0])]);
			}
			let t10: R<1> = R([vandq_u32(t4[0], live[0])]);
			if any(&t10) {
				let t11 = iota(0u32);
				let t12 = ix_on(t10, t11);
				x6 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t12, 80);
			}
			let t13: R<1> = R([vandq_u32(t4[0], live[0])]);
			t4 = R([vandq_u32(t4[0], live[0])]);
		}
		if any(&live) {
			let t14 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t14[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `delta_first`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3582eea3a10c77e6(l: &Launch, lid0: u32, arg5: *const u8, x1: *const u8, x2: u32) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = i17446045e25d06db(l, lid0, arg5, x1);
	res = (t0.wrapping_add(3u64.wrapping_mul(4u64) as usize).wrapping_add((x2 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `umax`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3587e9efd9ca59e9(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) > (x1)) {
		t0 = x0;
	} else {
		t0 = x1;
	}
	res = t0;
	return res;
}

/// `wave_head_groups_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i358c9b5e6cafacf2(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i6c8e98bfafafbb28(l, lid0, live, t0);
	return res;
}

/// `wv_room_value`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i358eb926e38b5413(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((384u32.wrapping_add(16u32.wrapping_mul(x1)) as u64) as usize) as *const u64).read_unaligned() as i64;
	return res;
}

/// `sk_label_put`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i35b2ba8b658743f1(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: i64, x2: u64) {
	let mut x3: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	if ((x2) == (0u64)) {
		return;
	}
	ia24cedc4624d8b5a(l, lid0, live, x0);
	x3 = if83b8e17a12650f2(l, lid0, live, x0, x1);
	if (((x0.wrapping_add(18768usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((0u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) == (-1i64)) {
		let t0 = (x0.wrapping_add(56usize) as *const u64).read_unaligned();
		(x0.wrapping_add(56usize) as *mut u64).write_unaligned((x0.wrapping_add(56usize) as *const u64).read_unaligned().wrapping_add(1u64));
	}
	(x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(x1);
	(x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(x2 as i64);
	(x0.wrapping_add(64usize) as *mut u64).write_unaligned((x0.wrapping_add(64usize) as *const u64).read_unaligned().wrapping_add(x2.wrapping_mul(x2)));
}

/// `wn_pow2`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3613f6bb128e645b(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut x1: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = 16u32;
	loop {
		if !(x1 < x0) { break; }
		x1 = x1.wrapping_mul(2u32);
	}
	res = x1;
	return res;
}

/// `anti_rows_anti_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i361983a813197899(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `ukl_tg_exclusive_max`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3623d47dbc186c85(l: &Launch, lid0: u32, x0: R<1>, x1: u32, x2: u32, arg8: *const u8) -> [[u8; 8]; 8] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15_4: u32 = 0;
	let [mut x7, mut x9, mut x10, mut x15_0] = [Z1; 4];
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 8]; 8] = [[0u8; 8]; 8];
	x4 = x1 & 7u32;
	x5 = x1 >> 3;
	x6 = x2.checked_div(8u32).unwrap_or(0);
	x7 = x0;
	x8 = 1u32;
	loop {
		if !(x8 < 8u32) { break; }
		x9 = ia43c7531c8b189b5(l, lid0, splat(u32::MAX), x7, x8);
		let t0: R<1> = R([vcgtq_u32(x9[0], x7[0])]);
		let t1 = iota(x4);
		let t2 = splat(x8);
		let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(t3[0], t0[0])]);
		{
			x7 = R([vbslq_u32(t4[0], x9[0], x7[0])]);
		}
		x8 = x8.wrapping_shl(1u32 as u32);
	}
	x10 = ia43c7531c8b189b5(l, lid0, splat(u32::MAX), x7, 1u32);
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t5 = iota(x4);
		let t6 = Z1;
		let t7: R<1> = R([vceqq_u32(t5[0], t6[0])]);
		let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
		{
			x10 = R([vbslq_u32(t8[0], t6[0], x10[0])]);
		}
	}
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((7u32) as u64) < ((x4) as u64) || ((7u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t9 = iota(x4);
		let t10 = splat(7u32);
		let t11: R<1> = R([vceqq_u32(t9[0], t10[0])]);
		let t12: R<1> = R([vandq_u32(live[0], t11[0])]);
		{
			let t13 = bits(&t12);
			if t13 != 0 {
			    let j = 31 - t13.leading_zeros() as usize;
			    (arg8.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x7)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x11 = 0u32;
	x12 = 0u32;
	x13 = 0u32;
	loop {
		if !(x13 < x6) { break; }
		x14 = (arg8.wrapping_add((x13 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
		let mut t14: bool = x13 < x5;
		if t14 {
			t14 = x14 > x11;
		}
		if t14 {
			x11 = x14;
		}
		if ((x14) > (x12)) {
			x12 = x14;
		}
		let t15 = x13;
		x13 = x13.wrapping_add(1u32);
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	let t16 = splat(x11);
	let t17: R<1> = R([vcgtq_u32(t16[0], x10[0])]);
	let mut t18 = Z1;
	let t19: R<1> = R([vmvnq_u32(t17[0])]);
	{
		let t20 = splat(x11);
		t18 = R([vbslq_u32(t17[0], t20[0], t18[0])]);
	}
	{
		t18 = R([vbslq_u32(t19[0], x10[0], t18[0])]);
	}
	x15_0 = t18;
	x15_4 = x12;
	let mut t21 = [[0u8; 8]; 8];
	let t22 = core::mem::transmute::<R<1>, [u32; 8]>(x15_0);
	for j in 0..8 { (t21[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t22[j]); (t21[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(x15_4); }
	for j in 0..8 { { res[j] = (((t21.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
	return res;
}

/// `wv_mode`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i363156668c3be407(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<1>) -> R<2> {
	let [mut x5, mut x6, mut x7, mut x8, mut x9] = [Z1; 5];
	let [mut x4, mut x10, mut x11] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 144);
	let t2 = addrs_w(x4, live);
	x5 = i1501218a68f73c85(l, lid0, live, x4, x3);
	x6 = i603cbd761f180792(l, lid0, live, x1);
	let t3 = Z1;
	x7 = i76407ef7fb0397e1(l, lid0, live, x3, t3);
	let t4 = i8923314ba697ade8(l, lid0, live, x4, x7);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	let mut t6: R<1> = t4;
	if any(&t5) {
		let t7 = i8e2827107af12bdb(l, lid0, t5, x0b, x0i, x1, x2, x7);
		let t8 = ne64(t7, x2);
		t6 = R([vbslq_u32(t5[0], t8[0], t6[0])]);
	}
	let t9: R<1> = R([vandq_u32(live[0], t6[0])]);
	{
		let t10 = splat64(0u64.wrapping_shl(32u64 as u32));
		res = R(core::array::from_fn(|r| vbslq_u32(t9[0], t10[r], res[r])));
		live = R([vbicq_u32(live[0], t9[0])]);
	}
	if any(&live) {
		let t11 = splat(6u32);
		let t12: R<1> = R([vceqq_u32(x5[0], t11[0])]);
		let t13: R<1> = R([vandq_u32(live[0], t12[0])]);
		{
			let t14 = splat64(1u64.wrapping_shl(32u64 as u32));
			res = R(core::array::from_fn(|r| vbslq_u32(t13[0], t14[r], res[r])));
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		if any(&live) {
			let t15 = splat(2u32);
			let t16: R<1> = R([vceqq_u32(x5[0], t15[0])]);
			let mut t17 = Z1;
			let t18: R<1> = R([vandq_u32(live[0], t16[0])]);
			let t19: R<1> = R([vbicq_u32(live[0], t16[0])]);
			{
				let t20 = splat(3u32);
				t17 = R([vbslq_u32(t18[0], t20[0], t17[0])]);
			}
			{
				let t21 = splat(3u32);
				let t22: R<1> = R([vceqq_u32(x5[0], t21[0])]);
				let mut t23 = Z1;
				let t24: R<1> = R([vandq_u32(t19[0], t22[0])]);
				let t25: R<1> = R([vbicq_u32(t19[0], t22[0])]);
				{
					t23 = R([vbslq_u32(t24[0], t15[0], t23[0])]);
				}
				{
					let t26 = splat(1u32);
					t23 = R([vbslq_u32(t25[0], t26[0], t23[0])]);
				}
				t17 = R([vbslq_u32(t19[0], t23[0], t17[0])]);
			}
			let t27: R<1>;
			let t28 = bits(&live);
			if t28.count_ones() <= 2 {
				let t29 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let t30 = core::mem::transmute::<R<1>, [u32; 8]>(t17);
				let mut t31 = [0u32; 8];
				let mut t32 = t28;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					let t33 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t29[j], t30[j]);
					t31[j] = t33;
				}
				t27 = core::mem::transmute::<[u32; 8], R<1>>(t31);
			} else {
				t27 = i76407ef7fb0397e1(l, lid0, live, x3, t17);
			}
			x8 = t27;
			let t34: R<1>;
			let t35 = bits(&live);
			if t35.count_ones() <= 2 {
				let t36 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let mut t37 = [0u32; 8];
				let mut t38 = t35;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t36[j], 1u32);
					t37[j] = t39;
				}
				t34 = core::mem::transmute::<[u32; 8], R<1>>(t37);
			} else {
				let t40 = splat(1u32);
				t34 = i76407ef7fb0397e1(l, lid0, live, x3, t40);
			}
			x9 = t34;
			let t41: R<1>;
			let t42 = bits(&live);
			if t42.count_ones() <= 2 {
				let t43 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
				let t44 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
				let mut t45 = [0u32; 8];
				let mut t46 = t42;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = id042711a209e12bd(l, lid0, splat(u32::MAX), ((t43[8 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8, t44[j]);
					t45[j] = if t47 { u32::MAX } else { 0 };
				}
				t41 = core::mem::transmute::<[u32; 8], R<1>>(t45);
			} else {
				t41 = i8923314ba697ade8(l, lid0, live, x4, x8);
			}
			let t48: R<1> = R([vandq_u32(live[0], t41[0])]);
			if any(&t48) {
				x10 = i8e2827107af12bdb(l, lid0, t48, x0b, x0i, x1, x2, x8);
				let t49 = lt64s(x10, splat64(0i64 as u64));
				let t50: R<1> = R([x6[0]]);
				let t51 = ge64s(x10, cat_w(t50, Z1));
				let t52: R<1> = R([vorrq_u32(t49[0], t51[0])]);
				let t53: R<1> = R([vandq_u32(t48[0], t52[0])]);
				{
					let t54 = splat64(0u64.wrapping_shl(32u64 as u32));
					res = R(core::array::from_fn(|r| vbslq_u32(t53[0], t54[r], res[r])));
					live = R([vbicq_u32(live[0], t53[0])]);
				}
				let t55: R<1> = R([vandq_u32(t48[0], live[0])]);
				if any(&t55) {
					let t56 = splat64(1u64.wrapping_shl(32u64 as u32)) | x10;
					res = R(core::array::from_fn(|r| vbslq_u32(t55[0], t56[r], res[r])));
					live = R([vbicq_u32(live[0], t55[0])]);
				}
			}
			if any(&live) {
				let t57: R<1> = R([vceqq_u32(x5[0], t15[0])]);
				let t58 = splat(3u32);
				let t59: R<1> = R([vceqq_u32(x5[0], t58[0])]);
				let t60: R<1> = R([vorrq_u32(t57[0], t59[0])]);
				let t61: R<1> = R([vandq_u32(live[0], t60[0])]);
				let mut t62: R<1> = t60;
				if any(&t61) {
					let t63: R<1>;
					let t64 = bits(&t61);
					if t64.count_ones() <= 2 {
						let t65 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
						let t66 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
						let mut t67 = [0u32; 8];
						let mut t68 = t64;
						while t68 != 0 {
							let j = t68.trailing_zeros() as usize;
							t68 &= t68 - 1;
							let t69 = id042711a209e12bd(l, lid0, splat(u32::MAX), ((t65[8 + j] as u64) << 32 | t65[j] as u64) as usize as *const u8, t66[j]);
							t67[j] = if t69 { u32::MAX } else { 0 };
						}
						t63 = core::mem::transmute::<[u32; 8], R<1>>(t67);
					} else {
						t63 = i8923314ba697ade8(l, lid0, t61, x4, x9);
					}
					t62 = R([vbslq_u32(t61[0], t63[0], t62[0])]);
				}
				let t70: R<1> = R([vandq_u32(live[0], t62[0])]);
				if any(&t70) {
					x11 = i8e2827107af12bdb(l, lid0, t70, x0b, x0i, x1, x2, x9);
					let t71 = lt64s(x11, splat64(0i64 as u64));
					let t72: R<1> = R([x6[0]]);
					let t73 = ge64s(x11, cat_w(t72, Z1));
					let t74: R<1> = R([vorrq_u32(t71[0], t73[0])]);
					let t75: R<1> = R([vandq_u32(t70[0], t74[0])]);
					{
						let t76 = splat64(0u64.wrapping_shl(32u64 as u32));
						res = R(core::array::from_fn(|r| vbslq_u32(t75[0], t76[r], res[r])));
						live = R([vbicq_u32(live[0], t75[0])]);
					}
					let t77: R<1> = R([vandq_u32(t70[0], live[0])]);
					if any(&t77) {
						let t78 = splat64(2u64.wrapping_shl(32u64 as u32)) | x11;
						res = R(core::array::from_fn(|r| vbslq_u32(t77[0], t78[r], res[r])));
						live = R([vbicq_u32(live[0], t77[0])]);
					}
				}
				if any(&live) {
					let t79: R<1> = R([vceqq_u32(x6[0], t3[0])]);
					let mut t80 = Z1;
					let t81: R<1> = R([vandq_u32(live[0], t79[0])]);
					let t82: R<1> = R([vbicq_u32(live[0], t79[0])]);
					{
						t80 = R([vbslq_u32(t81[0], t3[0], t80[0])]);
					}
					{
						t80 = R([vbslq_u32(t82[0], t58[0], t80[0])]);
					}
					let t83: R<1> = R([t80[0]]);
					let t84 = shl64(cat_w(t83, Z1), 32u64 as u32);
					res = R(core::array::from_fn(|r| vbslq_u32(live[0], t84[r], res[r])));
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `rr_field`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i36459058a5d01fbd(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = ie73f551d53e0ac68(l, lid0, live, x0, x1);
	let t1 = splat(!2147483648u32);
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	res = R([vshlq_u32(t2[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	return res;
}

/// `ch_ar`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i364c5a67ee7f8991(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(x2) as u64) as usize) as *const u32).read_unaligned();
	return res;
}


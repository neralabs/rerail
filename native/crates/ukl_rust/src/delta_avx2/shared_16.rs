//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `merge_digests_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i492f948cd7364ec5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x6_204: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i841aecc0a15585cd(l, lid0, live, x0, x1, x2, 0i32 != 0);
	x6_204 = (t0.as_ptr().wrapping_add(204) as *const u32).read_unaligned();
	let t1 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, x6_204);
	x8 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i31094903b6b44f74(l, lid0, live, t2.as_ptr());
		t4 = t5.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	}
	res = t4;
	return res;
}

/// `clif_tape_start`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i494622a4101fef55(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x1 + splat64((12u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t1 = lda_u32(t0, live);
	let t2 = splat(17u32);
	let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5: R<1>;
		let t6 = bits(&t4);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t8 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t9 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let t10 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t11 = [0u32; 8];
			let mut t12 = t6;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = ie7cbda5e26d8f67c(l, lid0, splat(u32::MAX), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j]);
				t11[j] = vgetq_lane_u32::<0>(t13[0]);
			}
			t5 = core::mem::transmute::<[u32; 8], R<1>>(t11);
		} else {
			t5 = i60e5e1b0d9ba1423(l, lid0, t4, x0, x1, x2, x3);
		}
		res = R([vbslq_u32(t4[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t14: R<1>;
		let t15 = bits(&live);
		if t15.count_ones() <= 2 {
			let t16 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t17 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t18 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let t19 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t20 = [0u32; 8];
			let mut t21 = t15;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = ibd97e34dbff8a734(l, lid0, splat(u32::MAX), ((t16[8 + j] as u64) << 32 | t16[j] as u64) as usize as *const u8, ((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j]);
				t20[j] = t22;
			}
			t14 = core::mem::transmute::<[u32; 8], R<1>>(t20);
		} else {
			t14 = ie76245fb995fac5d(l, lid0, live, x0, x1, x2, x3);
		}
		res = R([vbslq_u32(live[0], t14[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `replaced_one`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i498d150a757e5dfc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: *const u8, x3: u32, x4: u32, x5: u32, x6: *const u8, x7: R<1>) -> R<1> {
	let mut x13 = [[0u8; 352]; 8];
	let mut x9: u32 = 0;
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
				let t18 = splat(x1);
				let t19 = splat64(x2 as usize as u64);
				let t20 = splat(x5);
				let t21 = idf071c0c2d7ac255(l, lid0, t17, x0, t18, t19, t1, t20);
				x10 = ic6ab53fcbc6a6b30(l, lid0, t17, t21.as_ptr() as *const u8, 0u32);
				let mut t22 = t17;
				loop {
					let t23 = splat(4294967295u32);
					let t24: R<1> = R([vcneq_u32(x10[0], t23[0])]);
					t22 = R([vandq_u32(t22[0], t24[0])]);
					if !any(&t22) { break; }
					let t25 = i3bdbe58320b33fb4(l, lid0, t22, x0, x1, x10, x2, t1, x5);
					let t26: R<1> = R([vandq_u32(t22[0], t25[0])]);
					if any(&t26) {
						if ((x6) != (((0u64) as u64 as usize as *const u8))) {
							x11 = 0u32;
							loop {
								if !(x11 < x4) { break; }
								let t27: R<1> = R([vaddq_u32(x7[0], x8[0])]);
								let t28 = splat(x1);
								let t29 = splat(x11);
								let t30 = ic1a56cf9cc48f4da(l, lid0, t26, x0, t28, x10, t29);
								let t31 = bits(&t26);
								if t31.count_ones() <= 2 {
									let t32 = core::mem::transmute::<R<1>, [u32; 8]>(t27);
									let t33 = core::mem::transmute::<R<2>, [u32; 16]>(t30);
									let mut t34 = t31;
									while t34 != 0 {
										let j = t34.trailing_zeros() as usize;
										t34 &= t34 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t32[j], x11, ((t33[8 + j] as u64) << 32 | t33[j] as u64) as i64);
									}
								} else {
									let t35 = splat64(x6 as usize as u64);
									let t36 = splat(x11);
									ieada0311f9031904(l, lid0, t26, t35, t27, t36, t30);
								}
								let t37 = x11;
								x11 = x11.wrapping_add(1u32);
							}
							let t38: R<1> = R([vaddq_u32(x7[0], x8[0])]);
							let t39 = splat64(x6 as usize as u64);
							let t40 = splat((-1i32) as u32);
							ib8e9fc331c43d1be(l, lid0, t26, t39, t38, t40);
						}
						let t41 = x8;
						x8 = R([vsubq_u32(x8[0], t26[0])]);
					}
					let t42: R<1> = R([vandq_u32(t22[0], live[0])]);
					x10 = ic6ab53fcbc6a6b30(l, lid0, t42, t21.as_ptr() as *const u8, 0u32);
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
						let t43: R<2>;
						let t44 = bits(&live);
						if t44.count_ones() <= 2 {
							let mut t45 = [0u32; 16];
							let mut t46 = t44;
							while t46 != 0 {
								let j = t46.trailing_zeros() as usize;
								t46 &= t46 - 1;
								let t47 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x2, x3.wrapping_add(j as u32), x12);
								let t48: u64 = t47 as u64;
								t45[j] = t48 as u32;
								t45[8 + j] = (t48 >> 32) as u32;
							}
							t43 = core::mem::transmute::<[u32; 16], R<2>>(t45);
						} else {
							let t49 = splat64(x2 as usize as u64);
							let t50 = splat(x12);
							t43 = ida10d64194e4ab8c(l, lid0, live, t49, t1, t50);
						}
						let t51 = bits(&live);
						if t51.count_ones() <= 2 {
							let t52 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
							let t53 = core::mem::transmute::<R<2>, [u32; 16]>(t43);
							let mut t54 = t51;
							while t54 != 0 {
								let j = t54.trailing_zeros() as usize;
								t54 &= t54 - 1;
								ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t52[j], x12, ((t53[8 + j] as u64) << 32 | t53[j] as u64) as i64);
							}
						} else {
							let t55 = splat64(x6 as usize as u64);
							let t56 = splat(x12);
							ieada0311f9031904(l, lid0, live, t55, x7, t56, t43);
						}
						let t57 = x12;
						x12 = x12.wrapping_add(1u32);
					}
					let t58 = splat64(x6 as usize as u64);
					let t59 = splat(1i32 as u32);
					ib8e9fc331c43d1be(l, lid0, live, t58, x7, t59);
				}
				let t60 = splat(1u32);
				res = R([vbslq_u32(live[0], t60[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
			if any(&live) {
				let t61 = splat(x1);
				let t62 = splat64(x2 as usize as u64);
				let t63 = splat(x5);
				let t64 = idf071c0c2d7ac255(l, lid0, live, x0, t61, t62, t1, t63);
				let t65 = core::mem::transmute::<R<1>, [u32; 8]>(live);
				for j in 0..8 { if t65[j] != 0 { core::ptr::copy(((t64.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(352)), ((x13.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(352)) as *mut u8, 352); } }
				x14 = ic6ab53fcbc6a6b30(l, lid0, live, x13.as_mut_ptr() as *const u8, 0u32);
				let mut t66 = live;
				loop {
					let t67 = splat(4294967295u32);
					let t68: R<1> = R([vcneq_u32(x14[0], t67[0])]);
					t66 = R([vandq_u32(t66[0], t68[0])]);
					if !any(&t66) { break; }
					let t69 = i3bdbe58320b33fb4(l, lid0, t66, x0, x1, x14, x2, t1, x4);
					let t70: R<1> = R([vandq_u32(t66[0], t69[0])]);
					{
						let t71 = Z1;
						res = R([vbslq_u32(t70[0], t71[0], res[0])]);
						live = R([vbicq_u32(live[0], t70[0])]);
					}
					let t72: R<1> = R([vandq_u32(t66[0], live[0])]);
					x14 = ic6ab53fcbc6a6b30(l, lid0, t72, x13.as_mut_ptr() as *const u8, 0u32);
					t66 = R([vandq_u32(t66[0], live[0])]);
				}
				if any(&live) {
					x15 = Z1;
					if ((x5) > (0u32)) {
						let t73 = splat(x1);
						let t74 = splat64(x2 as usize as u64);
						let t75 = splat(x5);
						let t76 = idf071c0c2d7ac255(l, lid0, live, x0, t73, t74, t1, t75);
						let t77 = core::mem::transmute::<R<1>, [u32; 8]>(live);
						for j in 0..8 { if t77[j] != 0 { core::ptr::copy(((t76.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(352)), ((x13.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(352)) as *mut u8, 352); } }
						x16 = ic6ab53fcbc6a6b30(l, lid0, live, x13.as_mut_ptr() as *const u8, 0u32);
						let mut t78 = live;
						loop {
							let t79 = splat(4294967295u32);
							let t80: R<1> = R([vcneq_u32(x16[0], t79[0])]);
							t78 = R([vandq_u32(t78[0], t80[0])]);
							if !any(&t78) { break; }
							let t81 = i3bdbe58320b33fb4(l, lid0, t78, x0, x1, x16, x2, t1, x5);
							let t82: R<1> = R([vandq_u32(t78[0], t81[0])]);
							if any(&t82) {
								if ((x6) != (((0u64) as u64 as usize as *const u8))) {
									x17 = 0u32;
									loop {
										if !(x17 < x4) { break; }
										let t83: R<1> = R([vaddq_u32(x7[0], x15[0])]);
										let t84 = splat(x1);
										let t85 = splat(x17);
										let t86 = ic1a56cf9cc48f4da(l, lid0, t82, x0, t84, x16, t85);
										let t87 = bits(&t82);
										if t87.count_ones() <= 2 {
											let t88 = core::mem::transmute::<R<1>, [u32; 8]>(t83);
											let t89 = core::mem::transmute::<R<2>, [u32; 16]>(t86);
											let mut t90 = t87;
											while t90 != 0 {
												let j = t90.trailing_zeros() as usize;
												t90 &= t90 - 1;
												ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t88[j], x17, ((t89[8 + j] as u64) << 32 | t89[j] as u64) as i64);
											}
										} else {
											let t91 = splat64(x6 as usize as u64);
											let t92 = splat(x17);
											ieada0311f9031904(l, lid0, t82, t91, t83, t92, t86);
										}
										let t93 = x17;
										x17 = x17.wrapping_add(1u32);
									}
									let t94: R<1> = R([vaddq_u32(x7[0], x15[0])]);
									let t95 = splat64(x6 as usize as u64);
									let t96 = splat((-1i32) as u32);
									ib8e9fc331c43d1be(l, lid0, t82, t95, t94, t96);
								}
								let t97 = x15;
								x15 = R([vsubq_u32(x15[0], t82[0])]);
							}
							let t98: R<1> = R([vandq_u32(t78[0], live[0])]);
							x16 = ic6ab53fcbc6a6b30(l, lid0, t98, x13.as_mut_ptr() as *const u8, 0u32);
						}
					} else {
						x18 = 0u32;
						let t99: R<1>;
						let t100 = bits(&live);
						if t100.count_ones() <= 2 {
							let mut t101 = [0u32; 8];
							let mut t102 = t100;
							while t102 != 0 {
								let j = t102.trailing_zeros() as usize;
								t102 &= t102 - 1;
								let t103 = i13f97dcb2cb5dce7(l, lid0, splat(u32::MAX), x0, x1);
								t101[j] = t103;
							}
							t99 = core::mem::transmute::<[u32; 8], R<1>>(t101);
						} else {
							let t104 = i13f97dcb2cb5dce7(l, lid0, live, x0, x1);
							t99 = splat(t104);
						}
						x19 = t99;
						loop {
							let t105 = splat(x18);
							let t106: R<1> = R([vcltq_u32(t105[0], x19[0])]);
							let t107: R<1> = R([vandq_u32(t106[0], live[0])]);
							if !any(&t107) { break; }
							let t108 = i88ce29b69248c4fa(l, lid0, live, x0, x1, x18);
							let t109: R<1> = R([vandq_u32(live[0], t108[0])]);
							if any(&t109) {
								if ((x6) != (((0u64) as u64 as usize as *const u8))) {
									x20 = 0u32;
									loop {
										if !(x20 < x4) { break; }
										let t110: R<1> = R([vaddq_u32(x7[0], x15[0])]);
										let t111 = i0c69809f2ea739ef(l, lid0, t109, x0, x1, x18, x20);
										let t112 = bits(&t109);
										if t112.count_ones() <= 2 {
											let t113 = core::mem::transmute::<R<1>, [u32; 8]>(t110);
											let t114 = core::mem::transmute::<R<2>, [u32; 16]>(t111);
											let mut t115 = t112;
											while t115 != 0 {
												let j = t115.trailing_zeros() as usize;
												t115 &= t115 - 1;
												ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t113[j], x20, ((t114[8 + j] as u64) << 32 | t114[j] as u64) as i64);
											}
										} else {
											let t116 = splat64(x6 as usize as u64);
											let t117 = splat(x20);
											ieada0311f9031904(l, lid0, t109, t116, t110, t117, t111);
										}
										let t118 = x20;
										x20 = x20.wrapping_add(1u32);
									}
									let t119: R<1> = R([vaddq_u32(x7[0], x15[0])]);
									let t120 = splat64(x6 as usize as u64);
									let t121 = splat((-1i32) as u32);
									ib8e9fc331c43d1be(l, lid0, t109, t120, t119, t121);
								}
								let t122 = x15;
								x15 = R([vsubq_u32(x15[0], t109[0])]);
							}
							let t123 = x18;
							x18 = x18.wrapping_add(1u32);
						}
					}
					if ((x6) != (((0u64) as u64 as usize as *const u8))) {
						x21 = 0u32;
						loop {
							if !(x21 < x4) { break; }
							let t124: R<1> = R([vaddq_u32(x7[0], x15[0])]);
							let t125: R<2>;
							let t126 = bits(&live);
							if t126.count_ones() <= 2 {
								let mut t127 = [0u32; 16];
								let mut t128 = t126;
								while t128 != 0 {
									let j = t128.trailing_zeros() as usize;
									t128 &= t128 - 1;
									let t129 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x2, x3.wrapping_add(j as u32), x21);
									let t130: u64 = t129 as u64;
									t127[j] = t130 as u32;
									t127[8 + j] = (t130 >> 32) as u32;
								}
								t125 = core::mem::transmute::<[u32; 16], R<2>>(t127);
							} else {
								let t131 = splat64(x2 as usize as u64);
								let t132 = splat(x21);
								t125 = ida10d64194e4ab8c(l, lid0, live, t131, t1, t132);
							}
							let t133 = bits(&live);
							if t133.count_ones() <= 2 {
								let t134 = core::mem::transmute::<R<1>, [u32; 8]>(t124);
								let t135 = core::mem::transmute::<R<2>, [u32; 16]>(t125);
								let mut t136 = t133;
								while t136 != 0 {
									let j = t136.trailing_zeros() as usize;
									t136 &= t136 - 1;
									ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x6, t134[j], x21, ((t135[8 + j] as u64) << 32 | t135[j] as u64) as i64);
								}
							} else {
								let t137 = splat64(x6 as usize as u64);
								let t138 = splat(x21);
								ieada0311f9031904(l, lid0, live, t137, t124, t138, t125);
							}
							let t139 = x21;
							x21 = x21.wrapping_add(1u32);
						}
						let t140: R<1> = R([vaddq_u32(x7[0], x15[0])]);
						let t141 = splat64(x6 as usize as u64);
						let t142 = splat(1i32 as u32);
						ib8e9fc331c43d1be(l, lid0, live, t141, t140, t142);
					}
					let t143 = splat(1u32);
					let t144: R<1> = R([vaddq_u32(x15[0], t143[0])]);
					res = R([vbslq_u32(live[0], t144[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `wv_head_key`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i49941f676b708af7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<1>, x8: R<1>, x9b: *const u8, x9i: u32) -> R<1> {
	let mut x11: u32 = 0;
	let mut x10 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	x10 = i6b371e870e33c626(l, lid0, live, t0, x8);
	x11 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x11);
		let t3: R<1> = R([vcltq_u32(t2[0], x10[0])]);
		t1 = R([vandq_u32(t1[0], t3[0])]);
		if !any(&t1) { break; }
		let t4 = ibc31e0c056c2255e(l, lid0, t1, x0, x1, x2, x3, x4, x5, x6, x7, x8, x11);
		let t5 = iota(x9i);
		let t6 = words1(t5);
		stj_u64(t1, t4, |j| (x9b.wrapping_add((x11 as u64).wrapping_mul(8u64) as usize) as *mut u8).add(t6[j] as usize * 128));
		let t7: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t8 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	res = x10;
	return res;
}

/// `merge_ranks_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i499ca38b9eee4a1a(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z1;
		let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			live = R([vbicq_u32(live[0], t4[0])]);
		}
		if any(&live) {
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i4b0f5b149704c945(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<1>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 8];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = core::mem::transmute::<[u32; 8], R<1>>(t10);
					t7 = R([vmvnq_u32(t8[0])]);
				}
				x32 = t7;
				let t13: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z1;
				let t15: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t16: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t15) {
					let t17: R<1>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 8];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = ibd8b500de386d90e(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 8], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = ibd8b500de386d90e(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
				}
				{
					t14 = R([vbslq_u32(t16[0], t2[0], t14[0])]);
				}
				let t31 = bits(&live);
				let t32 = core::mem::transmute::<R<1>, [u32; 8]>(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					i1f8468974e8540cf(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `choice_bytes`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i49a101448e8aa1ce(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u64 {
    let a0: u32 = (x0 as *const u32).read_unaligned();
    let a1: u64 = (x0.wrapping_add(48usize) as *const u64).read_unaligned();
    let a2: u64 = (x0.wrapping_add(56usize) as *const u64).read_unaligned();
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	let t0: u64;
	if ((a0) == (0u32)) {
		t0 = 0u64;
	} else {
		t0 = 8u64.wrapping_mul(a1.wrapping_add(a2));
	}
	res = t0;
	return res;
}

/// `layer_end`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i49d7f23fe7ab4cee(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut x1: *const u8 = core::ptr::null();
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x1 = x0.wrapping_add((x0.wrapping_add(336usize) as *const u64).read_unaligned() as usize);
	x2 = (x0.wrapping_add(444usize) as *const u32).read_unaligned();
	let mut t0: bool = x2 == 0u32;
	if !t0 {
		t0 = (x0.wrapping_add(392usize) as *const u64).read_unaligned() == 0u64;
	}
	if t0 {
		res = ie017ed5be37861dc(l, lid0, live, x1);
		return res;
	}
	let t1 = ie713fe6cb41d6eb5(l, lid0, live, x1);
	let t2: u32;
	if ((x2) == (2u32)) {
		t2 = 4u32;
	} else {
		t2 = 4u32;
	}
	res = t1.wrapping_add((x0.wrapping_add((x0.wrapping_add(392usize) as *const u64).read_unaligned() as usize).wrapping_add((t2 as u64) as usize) as *const u32).read_unaligned());
	return res;
}

/// `wave_semi_scan_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i49f2409324a6fb56(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: *const u8 = core::ptr::null();
	let mut x34: *const u8 = core::ptr::null();
	let mut x35: u32 = 0;
	let mut x36: u32 = 0;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let mut x42: u32 = 0;
	let mut x43: u32 = 0;
	let mut x44: u32 = 0;
	let mut x45: *const u8 = core::ptr::null();
	let mut x46: *const u8 = core::ptr::null();
	let mut x47: *const u8 = core::ptr::null();
	let mut x48: u32 = 0;
	let mut x49: u32 = 0;
	let mut x50: u32 = 0;
	let mut x51: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(8u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
		} else {
			let t11 = i43961c6d73e6846f(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		x33 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x34 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x35 = i6c8e98bfafafbb28(l, lid0, live, x34);
		x36 = 0u32;
		x37 = 0u32;
		x38 = 0u32;
		x39 = ibdb7485fa58ac7c8(l, lid0, live, x33);
		x40 = (arg2 as *const u32).read_unaligned();
		x41 = 0u32;
		't12: loop {
			if !(x41 < x35) { break; }
			't13: {
				let t14 = ida1ddee9d697f8f3(l, lid0, live, x34, x41, 3u32);
				x42 = (x34.wrapping_add((t14 as u64) as usize) as *const u32).read_unaligned();
				if (((x42).wrapping_shr((28u32) as u32)) != (3u32)) {
					break 't13;
				}
				let t15 = i72c8acca3779576b(l, lid0, live, x33, x34, x41, x40);
				if t15 {
					x37 = x37.wrapping_add(x42 & 268435455u32);
				} else {
					x36 = x36.wrapping_add(x42 & 268435455u32);
					let t16 = x38;
					x38 = x38.wrapping_add(1u32);
				}
			}
			let t17 = x41;
			x41 = x41.wrapping_add(1u32);
		}
		let t18: u32;
		if (((arg2.wrapping_add(4usize) as *const u32).read_unaligned()) != (0u32)) {
			t18 = 0u32;
		} else {
			let t19 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			t18 = i6c8e98bfafafbb28(l, lid0, live, t19);
		}
		x43 = t18;
		let t20 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x44 = i6c8e98bfafafbb28(l, lid0, live, t20);
		let t21: u64 = 384u32.wrapping_add(4u32.wrapping_mul(x39).wrapping_mul(x43.wrapping_add(x36))) as u64;
		let t22 = ia690b10a7c1dba0c(l, lid0, live, arg5, 4u32, t21);
		if !(t22) {
			return;
		}
		let t23: u64 = 384u32.wrapping_add(4u32.wrapping_mul(x39).wrapping_mul(x44.wrapping_add(x37))) as u64;
		let t24 = ia690b10a7c1dba0c(l, lid0, live, arg5, 7u32, t23);
		if !(t24) {
			return;
		}
		x45 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x46 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x47 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x48 = x43;
		x49 = x44;
		x50 = 0u32;
		't25: loop {
			if !(x50 < x35) { break; }
			't26: {
				let t27 = ida1ddee9d697f8f3(l, lid0, live, x34, x50, 3u32);
				x51 = (x34.wrapping_add((t27 as u64) as usize) as *const u32).read_unaligned();
				if (((x51).wrapping_shr((28u32) as u32)) != (3u32)) {
					break 't26;
				}
				let t28 = i72c8acca3779576b(l, lid0, live, x33, x34, x50, x40);
				if t28 {
					let t29 = ida1ddee9d697f8f3(l, lid0, live, x34, x50, 3u32);
					(x34.wrapping_add((t29 as u64) as usize) as *mut u32).write_unaligned(805306368u32 | x49);
					x49 = x49.wrapping_add(x51 & 268435455u32);
				} else {
					let t30 = ida1ddee9d697f8f3(l, lid0, live, x34, x50, 3u32);
					(x34.wrapping_add((t30 as u64) as usize) as *mut u32).write_unaligned(805306368u32 | x48);
					x48 = x48.wrapping_add(x51 & 268435455u32);
				}
			}
			let t31 = x50;
			x50 = x50.wrapping_add(1u32);
		}
		(x45.wrapping_add(320usize) as *mut u32).write_unaligned(x48);
		(x45.wrapping_add(324usize) as *mut u32).write_unaligned(x39);
		(x46.wrapping_add(320usize) as *mut u32).write_unaligned(x49);
		(x46.wrapping_add(324usize) as *mut u32).write_unaligned(x39);
		(x47.wrapping_add(336usize) as *mut u64).write_unaligned((x47.wrapping_add(336usize) as *const u64).read_unaligned().wrapping_add(x38 as u64));
	}
}

/// `rr_counted`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i49f4b276d410a801(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = ib1e6527a95959415(l, lid0, live, x0, x1);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4: R<1>;
		let t5 = bits(&t2);
		if t5.count_ones() <= 2 {
			let t6 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t8 = [0u32; 8];
			let mut t9 = t5;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i8756c6ce6d86c79e(l, lid0, splat(u32::MAX), ((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8, t7[j]);
				t8[j] = vgetq_lane_u32::<0>(t10[0]);
			}
			t4 = core::mem::transmute::<[u32; 8], R<1>>(t8);
		} else {
			t4 = i2a73983932b5b5b6(l, lid0, t2, x0, x1);
		}
		let t11 = splat(51u32);
		let t12: R<1> = R([vcltq_u32(t4[0], t11[0])]);
		t3 = R([vbslq_u32(t2[0], t12[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `consolidate_segments_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a53600cc7d082aa(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z1;
		let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			live = R([vbicq_u32(live[0], t4[0])]);
		}
		if any(&live) {
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i4b0f5b149704c945(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<1>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 8];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = core::mem::transmute::<[u32; 8], R<1>>(t10);
					t7 = R([vmvnq_u32(t8[0])]);
				}
				x32 = t7;
				let t13: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z1;
				let t15: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t16: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t15) {
					let t17: R<1>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 8];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = i04731970150600e1(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 8], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i04731970150600e1(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
				}
				{
					t14 = R([vbslq_u32(t16[0], t2[0], t14[0])]);
				}
				let t31 = bits(&live);
				let t32 = core::mem::transmute::<R<1>, [u32; 8]>(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					i1f8468974e8540cf(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `i128_line`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a6fccf0760b6d5b(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<2>) -> [[u8; 16]; 8] {
	let [mut x2, mut x3, mut x4_0, mut x4_8] = [Z2; 4];
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	if !any(&live) { return res; }
	let t0: R<1> = R([x0[0]]);
	x2 = cat_w(t0, Z1) * x1;
	let t1 = cat_w(lo(x0), Z1);
	let t2 = core::mem::transmute::<[[u32; 8]; 2], R<2>>(::rerail_ukl_lanes::words64(::rerail_ukl_lanes::lib_ukl::ukl_umulhi64(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(t1)), ::rerail_ukl_lanes::of64::<u64, 8>(core::mem::transmute::<R<2>, [[u32; 8]; 2]>(x1)))));
	let t3 = lt64s(x1, splat64(0i64 as u64));
	let mut t4 = Z2;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	{
		let t7 = cat_w(lo(x0), Z1);
		t4 = R(core::array::from_fn(|r| vbslq_u32(t5[0], t7[r], t4[r])));
	}
	{
		let t8 = splat64(0u64);
		t4 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t8[r], t4[r])));
	}
	x3 = t2 - t4;
	let t9 = shr64(x2, 16u64 as u32);
	let t10 = shl64(x3, 48u64 as u32);
	x4_0 = t9 | t10;
	x4_8 = sar64(x3, 16i64 as u32);
	let mut t11 = [[0u8; 16]; 8];
	let t12 = core::mem::transmute::<R<2>, [u32; 16]>(x4_0);
	let t13 = core::mem::transmute::<R<2>, [u32; 16]>(x4_8);
	for j in 0..8 { (t11[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t12[8 + j] as u64) << 32 | t12[j] as u64); (t11[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t13[8 + j] as u64) << 32 | t13[j] as u64) as i64); }
	for j in 0..8 { { res[j] = (((t11.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `probe_cmp`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a82305817329906(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: *const u8, x2: R<1>, x3: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2: R<1> = R([vcltq_u32(t1[0], x3[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3: R<1>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let mut t6 = [0u32; 8];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i6cf357adfb835b57(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, x4);
				t6[j] = t8;
			}
			t3 = core::mem::transmute::<[u32; 8], R<1>>(t6);
		} else {
			let t9 = splat(x4);
			t3 = i365feb83d7ee1fe2(l, lid0, t0, x0, t9);
		}
		x5 = i8c621b52ae7d09d0(l, lid0, t0, x1, x2, t3);
		let t10: R<2>;
		let t11 = bits(&t0);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ieb272e1d7911abcf(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x4);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[8 + j] = (t16 >> 32) as u32;
			}
			t10 = core::mem::transmute::<[u32; 16], R<2>>(t13);
		} else {
			t10 = i01d0765df0b07b90(l, lid0, t0, x0, x4);
		}
		x6 = t10;
		let t17 = ne64(x5, x6);
		let t18: R<1> = R([vandq_u32(t0[0], t17[0])]);
		{
			let t19 = lt64s(x5, x6);
			let mut t20 = Z1;
			let t21: R<1> = R([vandq_u32(t18[0], t19[0])]);
			let t22: R<1> = R([vbicq_u32(t18[0], t19[0])]);
			{
				let t23 = splat((-1i32) as u32);
				t20 = R([vbslq_u32(t21[0], t23[0], t20[0])]);
			}
			{
				let t24 = splat(1i32 as u32);
				t20 = R([vbslq_u32(t22[0], t24[0], t20[0])]);
			}
			res = R([vbslq_u32(t18[0], t20[0], res[0])]);
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		let t25: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t26 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t27 = splat(0i32 as u32);
		res = R([vbslq_u32(live[0], t27[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wave_semi_count_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ab2458b08616e8e(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z1;
		let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			live = R([vbicq_u32(live[0], t4[0])]);
		}
		if any(&live) {
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i4b0f5b149704c945(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<1>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 8];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = core::mem::transmute::<[u32; 8], R<1>>(t10);
					t7 = R([vmvnq_u32(t8[0])]);
				}
				x32 = t7;
				let t13: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z1;
				let t15: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t16: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t15) {
					let t17: R<1>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 8];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = i2bd7fce4ae1c4a5d(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 8], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i2bd7fce4ae1c4a5d(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
				}
				{
					t14 = R([vbslq_u32(t16[0], t2[0], t14[0])]);
				}
				let t31 = bits(&live);
				let t32 = core::mem::transmute::<R<1>, [u32; 8]>(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					i1f8468974e8540cf(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `rr_next`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b018fc862dce8d0(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	let t1 = lda_u64(t0, live);
	let t2 = x0 + splat64(32u64);
	let t3 = x0 + splat64(8u64);
	let t4 = lda_u64(t3, live);
	x3 = if17eb05fc7c0f95c(l, lid0, live, t1, t2, t4, x2);
	let t5 = x0 + splat64(8u64);
	let t6 = lda_u64(t5, live);
	let t7 = x0 + splat64(32u64);
	let t8 = x0 + splat64(8u64);
	let t9 = lda_u64(t8, live);
	let t10 = if17eb05fc7c0f95c(l, lid0, live, t6, t7, t9, x1);
	let t11: R<1> = R([vcltq_u32(x3[0], t10[0])]);
	let mut t12 = Z1;
	let t13: R<1> = R([vandq_u32(live[0], t11[0])]);
	let t14: R<1> = R([vbicq_u32(live[0], t11[0])]);
	{
		t12 = R([vbslq_u32(t13[0], x3[0], t12[0])]);
	}
	{
		let t15 = splat(4294967295u32);
		t12 = R([vbslq_u32(t14[0], t15[0], t12[0])]);
	}
	res = t12;
	return res;
}

/// `delta_work_reset`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b0f5b149704c945(l: &Launch, lid0: u32, x0: *const u8) {
	let mut x1: *const u8 = core::ptr::null();
	let mut live = splat(u32::MAX);
	x1 = i9b06c6fc5c7d5fe9(l, lid0, splat(u32::MAX), x0);
	if ((x1) != (((0u64) as u64 as usize as *const u8))) {
		(x1 as *mut u32).write_unaligned(0u32);
	}
}

/// `sk_end_few`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b12ae3841e89677(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: u64) {
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x5, mut x6] = [Z1; 2];
	let mut x3 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x3 = x1 & splat64((!4096i64.wrapping_sub(1i64)) as u64);
	x4 = (x0.wrapping_add(16usize) as *const u64).read_unaligned() as u32;
	x5 = ib7c24f594b631e17(l, lid0, live, x1);
	x6 = ib7c24f594b631e17(l, lid0, live, x1);
	x7 = 0u32;
	loop {
		if !(x7 < x4) { break; }
		let t0 = ge64s(splat64((x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64), x3);
		let t1: R<1> = R([vandq_u32(x5[0], t0[0])]);
		let t2 = splat64((x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64) - x3;
		let t3 = lt64s(t2, splat64(4096i64 as u64));
		x5 = R([vandq_u32(t1[0], t3[0])]);
		let t4: R<1> = R([vandq_u32(live[0], x6[0])]);
		let mut t5: R<1> = x6;
		if any(&t4) {
			let t6: R<1>;
			let t7 = bits(&t4);
			if t7.count_ones() <= 2 {
				let mut t8 = [0u32; 8];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10: i64 = (x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
					let t11 = i0811a12302195364(l, lid0, splat(u32::MAX), t10);
					t8[j] = if t11 { u32::MAX } else { 0 };
				}
				t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
			} else {
				let t12: i64 = (x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
				let t13 = i0811a12302195364(l, lid0, t4, t12);
				t6 = splat(if t13 { u32::MAX } else { 0 });
			}
			t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
		}
		x6 = t5;
		let t14 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let t15: R<1> = R([vandq_u32(live[0], x5[0])]);
	if any(&t15) {
		x8 = 0u32;
		loop {
			if !(x8 < 4096u32) { break; }
			if any(&t15) { (x0.wrapping_add(2384usize).wrapping_add((x8 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32); }
			let t16 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t17 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
		let t18 = bits(&t15);
		if t18 != 0 { let j = 31 - t18.leading_zeros() as usize; (x0.wrapping_add(24usize) as *mut i64).write_unaligned(((t17[8 + j] as u64) << 32 | t17[j] as u64) as i64); }
		if any(&t15) { (x0.wrapping_add(32usize) as *mut u64).write_unaligned(0u64); }
		if any(&t15) { (x0.wrapping_add(40usize) as *mut u64).write_unaligned(0u64); }
		x9 = 0u32;
		loop {
			if !(x9 < x4) { break; }
			let t19: u32;
			if (((x0.wrapping_add(1360usize).wrapping_add((((x9) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) > (0i64)) {
				t19 = 1u32;
			} else {
				t19 = 0u32;
			}
			if any(&t15) { (x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(t19 as u64)); }
			let t20 = splat64((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64) - x3;
			let t21: R<1> = R([t20[0]]);
			let t22 = splat((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u32);
			let t23 = words1(t21);
			stj_u32(t15, t22, |j| (x0.wrapping_add(2384usize) as *mut u32).add(t23[j] as usize) as *mut u8);
			if any(&t15) { (x0.wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add(((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64).wrapping_mul((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64))); }
			let t24 = x9;
			x9 = x9.wrapping_add(1u32);
		}
		let t25: R<1>;
		let t26 = bits(&t15);
		if t26.count_ones() <= 2 {
			let t27 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let mut t28 = [0u32; 8];
			let mut t29 = t26;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i6872a027d986fbe8(l, lid0, splat(u32::MAX), x0, ((t27[8 + j] as u64) << 32 | t27[j] as u64) as i64, x2);
				t28[j] = if t30 { u32::MAX } else { 0 };
			}
			t25 = core::mem::transmute::<[u32; 8], R<1>>(t28);
		} else {
			t25 = i100fd5a2e5555371(l, lid0, t15, x0, x1, x2);
		}
		if any(&t15) { (x0.wrapping_add(8usize) as *mut u64).write_unaligned(1u64); }
		if any(&t15) { (x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64); }
	}
	let t31: R<1> = R([vbicq_u32(live[0], x5[0])]);
	if any(&t31) {
		let t32: R<1> = R([vandq_u32(t31[0], x6[0])]);
		if any(&t32) {
			let t33 = bits(&t32);
			if t33.count_ones() <= 2 {
				let mut t34 = t33;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					i81cd153d6211179d(l, lid0, splat(u32::MAX), x0);
				}
			} else {
				i81cd153d6211179d(l, lid0, t32, x0);
			}
			x10 = 0u32;
			loop {
				if !(x10 < x4) { break; }
				let t35 = bits(&t32);
				if t35.count_ones() <= 2 {
					let mut t36 = t35;
					while t36 != 0 {
						let j = t36.trailing_zeros() as usize;
						t36 &= t36 - 1;
						let t37: i64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
						let t38: u64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
						i0f3e62bc27053fe6(l, lid0, splat(u32::MAX), x0, t37, t38);
					}
				} else {
					let t39: i64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
					let t40: u64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
					i0f3e62bc27053fe6(l, lid0, t32, x0, t39, t40);
				}
				let t41 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t42: R<1>;
			let t43 = bits(&t32);
			if t43.count_ones() <= 2 {
				let t44 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
				let mut t45 = [0u32; 8];
				let mut t46 = t43;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = ide3e054979cf834b(l, lid0, splat(u32::MAX), x0, ((t44[8 + j] as u64) << 32 | t44[j] as u64) as i64, x2);
					t45[j] = if t47 { u32::MAX } else { 0 };
				}
				t42 = core::mem::transmute::<[u32; 8], R<1>>(t45);
			} else {
				t42 = i15cee5bb1043ec40(l, lid0, t32, x0, x1, x2);
			}
		}
		let t48: R<1> = R([vbicq_u32(t31[0], x6[0])]);
		if any(&t48) {
			let t49 = bits(&t48);
			if t49.count_ones() <= 2 {
				let mut t50 = t49;
				while t50 != 0 {
					let j = t50.trailing_zeros() as usize;
					t50 &= t50 - 1;
					i799eab891560be4c(l, lid0, splat(u32::MAX), x0);
				}
			} else {
				i799eab891560be4c(l, lid0, t48, x0);
			}
			x11 = 0u32;
			loop {
				if !(x11 < x4) { break; }
				let t51 = bits(&t48);
				if t51.count_ones() <= 2 {
					let mut t52 = t51;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53: i64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
						let t54: u64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
						if90b34d1ad332616(l, lid0, splat(u32::MAX), x0, t53, t54);
					}
				} else {
					let t55: i64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
					let t56: u64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
					if90b34d1ad332616(l, lid0, t48, x0, t55, t56);
				}
				let t57 = x11;
				x11 = x11.wrapping_add(1u32);
			}
			let t58 = bits(&t48);
			if t58.count_ones() <= 2 {
				let t59 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
				let mut t60 = t58;
				while t60 != 0 {
					let j = t60.trailing_zeros() as usize;
					t60 &= t60 - 1;
					if90b34d1ad332616(l, lid0, splat(u32::MAX), x0, ((t59[8 + j] as u64) << 32 | t59[j] as u64) as i64, x2);
				}
			} else {
				i44cf830eee7c01d0(l, lid0, t48, x0, x1, x2);
			}
			let t61 = bits(&t48);
			if t61.count_ones() <= 2 {
				let mut t62 = t61;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					id69a61805849c379(l, lid0, splat(u32::MAX), x0);
				}
			} else {
				id69a61805849c379(l, lid0, t48, x0);
			}
		}
	}
}

/// `clif_f17_end`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b17756640ebb13e(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<1>) -> R<1> {
	let mut x4 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = i60e5e1b0d9ba1423(l, lid0, live, x0, x1, x2, x3);
	let t0 = i7fc65d4461de94e2(l, lid0, live, x0, x1, x2, x3);
	let t1 = core::mem::transmute::<[u32; 8], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_max::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t0)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(x4)))));
	let t2 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t3 = lda_u32(t2, live);
	res = core::mem::transmute::<[u32; 8], R<1>>(::rerail_ukl_lanes::words32(::rerail_ukl_lanes::lib_ukl::ukl_min::<u32, _, _, _, 8>(::rerail_ukl_lanes::of_mask::<8>(core::mem::transmute::<R<1>, [u32; 8]>(live)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t1)), ::rerail_ukl_lanes::of32::<u32, 8>(core::mem::transmute::<R<1>, [u32; 8]>(t3)))));
	return res;
}

/// `shape_ix_key`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b513513f7fb3c00(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32, x2: R<2>) -> R<1> {
	let mut x3: u32 = 0;
	let mut x5: u32 = 0;
	let mut x4 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = 64u32.wrapping_add(x1.wrapping_mul(16u32));
	let t0 = x0 + splat64(x3.wrapping_add(4u32) as u64);
	x4 = lda_u32(t0, live);
	x5 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x5);
		let t3: R<1> = R([vcltq_u32(t2[0], x4[0])]);
		t1 = R([vandq_u32(t1[0], t3[0])]);
		if !any(&t1) { break; }
		let t4 = x0 + splat64(x3.wrapping_add(8u32).wrapping_add(x5) as u64);
		let t5 = lda_u8(t4, t1);
		let t6 = x2 + splat64((x5 as u64).wrapping_mul(4u64));
		sta_u32(t6, t1, t5);
		let t7: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t8 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `is_delta`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b7806d9e7fd4f05(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(328u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(810440018u32);
	res = R([vceqq_u32(t1[0], t2[0])]);
	return res;
}

/// `clif_f16_end_stated`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4bb65e38f4504c28(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i9416e15677131d08(l, lid0, live, x0, x1, x2, x3);
	let t1 = i2093eebab288ce8f(l, lid0, live, x0, x1, x2, x3);
	res = t0.wrapping_add(t1);
	return res;
}

/// `atom_is`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4bbe35fddf790907(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: *const u8) -> R<1> {
    let a0: u32 = (x2.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x6, mut x7, mut x8] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = if4f8b1f886891105(l, lid0, live, x0, 88u32, 1u32);
	let t0: u32;
	if ((x1) == (0u32)) {
		t0 = 0u32;
	} else {
		t0 = i8eaea66ddcbc26ce(l, lid0, live, x0, x1.wrapping_sub(1u32));
	}
	x4 = t0;
	x5 = i8eaea66ddcbc26ce(l, lid0, live, x0, x1);
	x6 = splat(a0);
	let mut t1 = live;
	loop {
		let t2 = i2aef0eb0a90c4382(l, lid0, t1, x2, &mut x6, &mut x7);
		x8 = R([vbslq_u32(t1[0], t2[0], x8[0])]);
		let t3 = Z1;
		let t4: R<1> = R([vcneq_u32(t2[0], t3[0])]);
		let t5 = splat(4294967295u32);
		let t6: R<1> = R([vcneq_u32(x8[0], t5[0])]);
		let t7: R<1> = R([vandq_u32(t4[0], t6[0])]);
		t1 = R([vandq_u32(t1[0], t7[0])]);
		if !any(&t1) { break; }
		x9 = 0u32;
		let mut t8 = t1;
		loop {
			let t9 = splat(x9);
			let t10: R<1> = R([vcltq_u32(t9[0], x8[0])]);
			t8 = R([vandq_u32(t8[0], t10[0])]);
			if !any(&t8) { break; }
			let mut t11 = splat(if x4 >= x5 { u32::MAX } else { 0 });
			if !(((x4) >= (x5))) {
				let t12: R<1> = R([vshlq_u32(x7[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))]);
				let t13 = splat(255u32);
				let t14: R<1> = R([vandq_u32(t12[0], t13[0])]);
				let t15 = splat((a1.wrapping_add((x3.wrapping_add(x4) as u64) as usize) as *const u8).read_unaligned() as u32);
				t11 = R([vcneq_u32(t15[0], t14[0])]);
			}
			let t16: R<1> = R([vandq_u32(t11[0], t8[0])]);
			if any(&t16) {
				let t17 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t8[0], t17[0], res[0])]);
				live = R([vbicq_u32(live[0], t8[0])]);
			}
			let t18: R<1> = R([vandq_u32(t8[0], live[0])]);
			let t19 = x9;
			x9 = x9.wrapping_add(1u32);
			let t20 = x4;
			x4 = x4.wrapping_add(1u32);
			t8 = R([vandq_u32(t8[0], live[0])]);
		}
		t1 = R([vandq_u32(t1[0], live[0])]);
	}
	if any(&live) {
		let t21 = Z1;
		let t22: R<1> = R([vceqq_u32(x8[0], t21[0])]);
		let t23 = splat(if x4 == x5 { u32::MAX } else { 0 });
		let t24: R<1> = R([vandq_u32(t22[0], t23[0])]);
		res = R([vbslq_u32(live[0], t24[0], res[0])]);
		return res;
	}
	res
}

/// `consolidate_passes_again_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4bf6bfb4125c3806(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z1;
		let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			live = R([vbicq_u32(live[0], t4[0])]);
		}
		if any(&live) {
			x29 = 0u32;
			't5: loop {
				if !(x29 < ph.w) { break; }
				't6: {
					x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32 { u32::MAX } else { 0 });
					if !((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32))) {
						let t8: R<1>;
						let t9 = bits(&live);
						let mut t10 = [0u32; 8];
						let mut t11 = t9;
						while t11 != 0 {
							let j = t11.trailing_zeros() as usize;
							t11 &= t11 - 1;
							let t12 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
							t10[j] = if t12 { u32::MAX } else { 0 };
						}
						t8 = core::mem::transmute::<[u32; 8], R<1>>(t10);
						t7 = t8;
					}
					let t13: R<1> = R([vandq_u32(t7[0], live[0])]);
					if any(&t13) {
						let t14 = bits(&live);
						let mut t15 = t14;
						while t15 != 0 {
							let j = t15.trailing_zeros() as usize;
							t15 &= t15 - 1;
							i1f8468974e8540cf(l, lid0, x30, ph, 0u32);
						}
						break 't6;
					}
					let t16: R<1>;
					let t17 = bits(&live);
					let mut t18 = [0u32; 8];
					let mut t19 = t17;
					while t19 != 0 {
						let j = t19.trailing_zeros() as usize;
						t19 &= t19 - 1;
						let t20: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t21: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t22: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t23: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t24 = ibfb24b891f58f7ef(l, lid0, t0.as_ptr(), t20, t21, ph, t22, t23);
						t18[j] = if t24 { u32::MAX } else { 0 };
					}
					t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					x32 = t16;
					let mut t25 = Z1;
					let t26: R<1> = R([vandq_u32(live[0], x32[0])]);
					let t27: R<1> = R([vbicq_u32(live[0], x32[0])]);
					{
						let t28 = splat(1u32);
						t25 = R([vbslq_u32(t26[0], t28[0], t25[0])]);
					}
					{
						t25 = R([vbslq_u32(t27[0], t2[0], t25[0])]);
					}
					let t29 = bits(&live);
					if t29 != 0 {
					    let j = 31 - t29.leading_zeros() as usize;
					    (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t25)[j]);
					}
					let t30: R<1> = R([vandq_u32(x32[0], live[0])]);
					if any(&t30) {
						(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t31 = Z1;
					let t32: R<1> = R([vandq_u32(live[0], x32[0])]);
					let t33: R<1> = R([vbicq_u32(live[0], x32[0])]);
					if any(&t32) {
						let t34: R<1>;
						let t35 = bits(&t32);
						if t35.count_ones() <= 2 {
							let mut t36 = [0u32; 8];
							let mut t37 = t35;
							while t37 != 0 {
								let j = t37.trailing_zeros() as usize;
								t37 &= t37 - 1;
								let t38: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
								let t39: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
								let t40: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t41: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t42 = i298c6c0e0da46d99(l, lid0, splat(u32::MAX), t0.as_ptr(), t38, t39, ph, t40, t41);
								t36[j] = t42;
							}
							t34 = core::mem::transmute::<[u32; 8], R<1>>(t36);
						} else {
							let t43: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t44: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t45: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t46: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t47 = i298c6c0e0da46d99(l, lid0, t32, t0.as_ptr(), t43, t44, ph, t45, t46);
							t34 = splat(t47);
						}
						t31 = R([vbslq_u32(t32[0], t34[0], t31[0])]);
					}
					{
						t31 = R([vbslq_u32(t33[0], t2[0], t31[0])]);
					}
					let t48 = bits(&live);
					let t49 = core::mem::transmute::<R<1>, [u32; 8]>(t31);
					let mut t50 = t48;
					while t50 != 0 {
						let j = t50.trailing_zeros() as usize;
						t50 &= t50 - 1;
						i1f8468974e8540cf(l, lid0, x30, ph, t49[j]);
					}
				}
				let t51 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t52 = bits(&live);
			let mut t53 = t52;
			while t53 != 0 {
				let j = t53.trailing_zeros() as usize;
				t53 &= t53 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `replace_rows_replace_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c1880b7d5aea565(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z1;
		let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			live = R([vbicq_u32(live[0], t4[0])]);
		}
		if any(&live) {
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i4b0f5b149704c945(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<1>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 8];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = core::mem::transmute::<[u32; 8], R<1>>(t10);
					t7 = R([vmvnq_u32(t8[0])]);
				}
				x32 = t7;
				let t13: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z1;
				let t15: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t16: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t15) {
					let t17: R<1>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 8];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = i90b7b4e4cfcb64c5(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 8], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = i90b7b4e4cfcb64c5(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
				}
				{
					t14 = R([vbslq_u32(t16[0], t2[0], t14[0])]);
				}
				let t31 = bits(&live);
				let t32 = core::mem::transmute::<R<1>, [u32; 8]>(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					i1f8468974e8540cf(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `merge_segments_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c1a829285d20605(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: *const u8 = core::ptr::null();
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(8u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
		} else {
			let t11 = i43961c6d73e6846f(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t12 = iaa81c77728185438(l, lid0, live, t0.as_ptr(), arg1, arg2, 0i32 != 0);
		let t13 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t15, 208);
		let t17 = ia88c326129157283(l, lid0, live, t13, t16);
		x35 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i1b93effd49a87901(l, lid0, live, t12.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x32);
	}
}

/// `delta_first`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c2ae06c35142095(l: &Launch, lid0: u32, arg5: *const u8, ph: &PhaseP, x2: u32) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0 = ie2465308462b2f60(l, lid0, arg5, ph);
	res = (t0.wrapping_add(3u64.wrapping_mul(4u64) as usize).wrapping_add((x2 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `merge_xpasses_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c5fc68c2fc3c298(l: &Launch, lid0: u32, tab: *const u8, mut arg1: *const u8, mut arg2: *const u8, ph: &PhaseP, mut arg4: *const u8, mut arg5: *const u8, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32, x27: u32, x28: u32) {
    let a0: u32 = ph.ns;
    let a1: u32 = ph.ps;
    let a2: u32 = ph.k;
	let mut x29: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: *const u8 = core::ptr::null();
	let mut x36: u32 = 0;
	let mut x37 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	x30 = i1cd563c92c82b2cd(l, lid0, arg5, ph, x27);
	if ((x30) == (4294967295u32)) {
		return;
	}
	x31 = i4c2ae06c35142095(l, lid0, arg5, ph, x30);
	arg1 = arg1.wrapping_add(((x30.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x30.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x30.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x32 = x28.wrapping_add(x27.wrapping_sub(x31).wrapping_mul(8u32));
	let t1 = iota(x32);
	let t2 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3: R<1> = R([vcgeq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmvnq_u32(t3[0])]);
	let mut t5: R<1> = t3;
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t8[j] = if t10 { u32::MAX } else { 0 };
			}
			t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
		} else {
			let t11 = i43961c6d73e6846f(l, lid0, t4, arg5);
			t6 = splat(if t11 { u32::MAX } else { 0 });
		}
		t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t12 = iaa81c77728185438(l, lid0, live, t0.as_ptr(), arg1, arg2, 0i32 != 0);
		let t13 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t12.as_ptr() as *const u8).wrapping_add(204u64 as usize) as *const u8, t15, 208);
		let t17 = ia88c326129157283(l, lid0, live, t13, t16);
		x35 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = i3263a9b19f7c8ac8(l, lid0, live, t0.as_ptr(), (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t19 = iea67eccbc5506dda(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t20 = i970a5148cfafe7aa(l, lid0, live, t18, t12.as_ptr() as *const u8, 0u32, t19);
		let t21 = ix_on(live, t14);
		let t22 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t21, 64);
		let t23 = iafa774092d0910a3(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		x37 = i6531413071c4047c(l, lid0, live, t22, 24u32, t23);
		let t24: R<1> = R([vcltq_u32(t1[0], x37[0])]);
		let t25: R<1> = R([vandq_u32(live[0], t24[0])]);
		if any(&t25) {
			let t26 = i86bfd904adce98a5(l, lid0, t25, t17.as_ptr() as *const u8, 0u32);
			let t27 = ix_on(t25, t14);
			let t28 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t27, 64);
			let t29 = ix_on(t25, t14);
			let t30 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t29, 64);
			let t31 = ix_on(t25, t14);
			let t32 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t31, 64);
			let t33 = ix_on(t25, t14);
			let t34 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t33, 64);
			let t35: R<1>;
			let t36 = bits(&t25);
			if t36.count_ones() <= 2 {
				let mut t37 = [0u32; 8];
				let mut t38 = t36;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39: *const u8 = ((t17.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t40 = i31094903b6b44f74(l, lid0, splat(u32::MAX), t39);
					t37[j] = t40;
				}
				t35 = core::mem::transmute::<[u32; 8], R<1>>(t37);
			} else {
				t35 = iafa774092d0910a3(l, lid0, t25, t17.as_ptr() as *const u8, 0u32);
			}
			let t41 = bits(&t25);
			if t41.count_ones() <= 2 {
				let t42 = core::mem::transmute::<R<2>, [u32; 16]>(t28);
				let t43 = core::mem::transmute::<R<2>, [u32; 16]>(t30);
				let t44 = core::mem::transmute::<R<1>, [u32; 8]>(t32);
				let t45 = core::mem::transmute::<R<1>, [u32; 8]>(t34);
				let t46 = core::mem::transmute::<R<1>, [u32; 8]>(t35);
				let mut t47 = t41;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					let t48: *const u8 = ((t26.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
					ic391731326a70e7b(l, lid0, t48, ((t42[8 + j] as u64) << 32 | t42[j] as u64) as usize as *const u8, 24u32, ((t43[8 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8, t44[j], t45[j], t46[j], x32.wrapping_add(j as u32));
				}
			} else {
				i6d2ac677a6df5281(l, lid0, t25, t26.as_ptr() as *const u8, 0u32, t28, 24u32, t30, t32, t34, t35, x32);
			}
		}
		let t49: R<1> = R([vbicq_u32(live[0], t24[0])]);
		if any(&t49) {
			let t50 = i5d29cd83865be9c0(l, lid0, t49, t12.as_ptr() as *const u8, 0u32, x35);
			let t51 = iff581e21f3d812a8(l, lid0, t49, t20.as_ptr() as *const u8, 0u32, t50.as_ptr() as *const u8, 0u32, x35);
			let t52 = ix_on(t49, t14);
			let t53 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t52, 64);
			let t54 = ix_on(t49, t14);
			let t55 = ld_u64((t20.as_ptr() as *const u8) as *const u8, t54, 104);
			let t56 = ix_on(t49, t14);
			let t57 = ld_u32((t20.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t56, 104);
			let t58 = ix_on(t49, t14);
			let t59 = ld_u32((t20.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t58, 104);
			let t60 = i3ebb15387aaaf876(l, lid0, t49, t12.as_ptr() as *const u8, 0u32);
			let t61 = ix_on(t49, t14);
			let t62 = ld_u32((t60.as_ptr() as *const u8) as *const u8, t61, 216);
			let t63 = i3ebb15387aaaf876(l, lid0, t49, t12.as_ptr() as *const u8, 0u32);
			let t64 = ix_on(t49, t14);
			let t65 = ld_u32((t63.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t64, 216);
			let t66: R<1> = R([vaddq_u32(t62[0], t65[0])]);
			let t67: R<1>;
			let t68 = bits(&t49);
			if t68.count_ones() <= 2 {
				let mut t69 = [0u32; 8];
				let mut t70 = t68;
				while t70 != 0 {
					let j = t70.trailing_zeros() as usize;
					t70 &= t70 - 1;
					let t71: *const u8 = ((t17.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t72 = ibb398414e703c345(l, lid0, splat(u32::MAX), t71);
					t69[j] = t72;
				}
				t67 = core::mem::transmute::<[u32; 8], R<1>>(t69);
			} else {
				t67 = iea67eccbc5506dda(l, lid0, t49, t17.as_ptr() as *const u8, 0u32);
			}
			let t73: R<1> = R([vmulq_u32(t66[0], t67[0])]);
			let t74: R<1> = R([vsubq_u32(t1[0], x37[0])]);
			i420489c4a707a95d(l, lid0, t49, t51.as_ptr() as *const u8, 0u32, t53, 32u32, t55, t57, t59, t73, t74);
		}
	}
}

/// `rr_leaf`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c7793472ccec27d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iaf06b1955351c079(l, lid0, live, x0, x1);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4: R<1>;
		let t5 = bits(&t2);
		if t5.count_ones() <= 2 {
			let mut t6 = [0u32; 8];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i633f8e133623fbd8(l, lid0, splat(u32::MAX), (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x1);
				t6[j] = vgetq_lane_u32::<0>(t8[0]);
			}
			t4 = core::mem::transmute::<[u32; 8], R<1>>(t6);
		} else {
			t4 = i633f8e133623fbd8(l, lid0, t2, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x1);
		}
		let t9 = splat(4294967295u32);
		let t10: R<1> = R([vceqq_u32(t4[0], t9[0])]);
		t3 = R([vbslq_u32(t2[0], t10[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `phase_ixplace`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4cbbbefe644938be(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<1>, x4: u32) {
	let [mut x5, mut x6, mut x7, mut x8, mut x9] = [Z1; 5];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t1, 472);
	let t3 = iota(x4);
	let mut t4x = [0u32; 8];
	let mut t4y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t4x.as_mut_ptr().add(8 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(8 * r), t2[r]); }
	for j in 0..8 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	x5 = R([vld1q_u32(t4x.as_ptr().add(0))]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t5, 472);
	let mut t7x = [0u32; 8];
	let mut t7y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t7x.as_mut_ptr().add(8 * r), t3[r]); vst1q_u32(t7y.as_mut_ptr().add(8 * r), t6[r]); }
	for j in 0..8 { t7x[j] = (t7x[j] as u32).checked_rem(t7y[j] as u32).unwrap_or(0) as u32; }
	x6 = R([vld1q_u32(t7x.as_ptr().add(0))]);
	let t8 = ix_on(live, t0);
	let t9 = ld_u32(x2b as *const u8, t8, 472);
	let t10: R<1> = R([vcgeq_u32(x5[0], t9[0])]);
	let t11: R<1> = R([vandq_u32(live[0], t10[0])]);
	{
		live = R([vbicq_u32(live[0], t11[0])]);
	}
	if any(&live) {
		x7 = i7bd9da8edf13e8ee(l, lid0, live, x0, x2b, x2i, x5);
		let t12 = iota(x1i);
		let t13 = ix_on(live, t12);
		let t14 = ld_u64(x1b as *const u8, t13, 104);
		let t15: R<1> = R([vmlaq_u32(vdupq_n_u32(x4.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
		let t16: R<1> = R([vaddq_u32(x3[0], t15[0])]);
		let t17: R<1> = R([t16[0]]);
		let t18 = t14 + cat_w(t17, Z1);
		x8 = lda_u32(t18, live);
		let t19 = ix_on(live, t0);
		let t20 = ld_u32(x2b.wrapping_add(4u64 as usize) as *const u8, t19, 472);
		let t21: R<1> = R([vcgeq_u32(x5[0], t20[0])]);
		let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
		if any(&t22) {
			let t23 = ix_on(t22, t0);
			let t24 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t23, 472);
			let mut t25x = [0u32; 8];
			let mut t25y = [0u32; 8];
			for r in 0..1 { vst1q_u32(t25x.as_mut_ptr().add(8 * r), x8[r]); vst1q_u32(t25y.as_mut_ptr().add(8 * r), t24[r]); }
			for j in 0..8 { t25x[j] = (t25x[j] as u32).checked_rem(t25y[j] as u32).unwrap_or(0) as u32; }
			x9 = R([vld1q_u32(t25x.as_ptr().add(0))]);
			let t26 = ix_on(t22, t0);
			let t27 = ld_u32(x2b.wrapping_add(224u64 as usize) as *const u8, t26, 472);
			let t28: R<1> = R([vaddq_u32(t27[0], x9[0])]);
			let t29 = splat(40u32);
			let t30: R<1> = R([vaddq_u32(x7[0], t29[0])]);
			let t31: R<1>;
			let t32 = bits(&t22);
			if t32.count_ones() <= 2 {
				let t33 = core::mem::transmute::<R<1>, [u32; 8]>(t30);
				let mut t34 = [0u32; 8];
				let mut t35 = t32;
				while t35 != 0 {
					let j = t35.trailing_zeros() as usize;
					t35 &= t35 - 1;
					let t36 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x0, t33[j], 4u32);
					t34[j] = t36;
				}
				t31 = core::mem::transmute::<[u32; 8], R<1>>(t34);
			} else {
				let t37 = splat64(x0 as usize as u64);
				t31 = i9b1c3f4b861184ea(l, lid0, t22, t37, t30, 4u32);
			}
			let t38 = splat(4u32);
			let t39: R<1> = R([vmulq_u32(t38[0], x6[0])]);
			let t40: R<1> = R([vaddq_u32(t31[0], t39[0])]);
			let t41 = words1(t40);
			stj_u32(t22, t28, |j| (x0 as *mut u8).add(t41[j] as usize * 1));
			let t42 = splat(72u32);
			let t43: R<1> = R([vaddq_u32(x7[0], t42[0])]);
			let t44: R<1>;
			let t45 = bits(&t22);
			if t45.count_ones() <= 2 {
				let t46 = core::mem::transmute::<R<1>, [u32; 8]>(t43);
				let mut t47 = [0u32; 8];
				let mut t48 = t45;
				while t48 != 0 {
					let j = t48.trailing_zeros() as usize;
					t48 &= t48 - 1;
					let t49 = i6cd9c82ced3f1e84(l, lid0, splat(u32::MAX), x0, t46[j]);
					t47[j] = t49;
				}
				t44 = core::mem::transmute::<[u32; 8], R<1>>(t47);
			} else {
				let t50 = splat64(x0 as usize as u64);
				t44 = ia794f45399d118eb(l, lid0, t22, t50, t43);
			}
			let t51 = Z1;
			let t52: R<1> = R([vcneq_u32(t44[0], t51[0])]);
			let t53: R<1> = R([vandq_u32(t22[0], t52[0])]);
			if any(&t53) {
				let t54: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(472))]);
				let t55: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(472))]);
				let t56 = cat_w(lo(t54), lo(t55));
				let t57 = splat64(x2b.wrapping_add(56u64 as usize) as usize as u64) + t56;
				let t58 = cat_w(lo(t57), hi(t57));
				let t59: R<1> = R([vshlq_n_u32::<5>(x5[0])]);
				let t60: R<1> = R([vshrq_n_u32::<27>(x5[0])]);
				let t61 = cat_w(t59, t60);
				let t62 = t58 + t61;
				let t63: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(472))]);
				let t64: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(472))]);
				let t65 = cat_w(lo(t63), lo(t64));
				let t66 = splat64(x2b.wrapping_add(16u64 as usize) as usize as u64) + t65;
				let t67 = cat_w(lo(t66), hi(t66));
				let t68: R<1> = R([vshlq_n_u32::<2>(x5[0])]);
				let t69: R<1> = R([vshrq_n_u32::<30>(x5[0])]);
				let t70 = cat_w(t68, t69);
				let t71 = t67 + t70;
				let t72 = lda_u32(t71, t53);
				let t73 = i5e3952ce2db56b0d(l, lid0, t53, x2b.wrapping_add(232u64 as usize), x2i, x9, t62, t72);
				let t74: R<1> = R([vandq_u32(t73[0], vdupq_n_u32(255))]);
				let t75: R<1> = R([vaddq_u32(x7[0], t42[0])]);
				let t76: R<1>;
				let t77 = bits(&t53);
				if t77.count_ones() <= 2 {
					let t78 = core::mem::transmute::<R<1>, [u32; 8]>(t75);
					let mut t79 = [0u32; 8];
					let mut t80 = t77;
					while t80 != 0 {
						let j = t80.trailing_zeros() as usize;
						t80 &= t80 - 1;
						let t81 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x0, t78[j], 1u32);
						t79[j] = t81;
					}
					t76 = core::mem::transmute::<[u32; 8], R<1>>(t79);
				} else {
					let t82 = splat64(x0 as usize as u64);
					t76 = i9b1c3f4b861184ea(l, lid0, t53, t82, t75, 1u32);
				}
				let t83: R<1> = R([t76[0]]);
				let t84 = splat64(x0 as usize as u64) + cat_w(t83, Z1);
				let t85 = cat_w(lo(t84), hi(t84));
				let t86: R<1> = R([x6[0]]);
				let t87 = t85 + cat_w(t86, Z1);
				sta_u8(t87, t53, t74);
			}
			let t88 = splat(56u32);
			let t89: R<1> = R([vaddq_u32(x7[0], t88[0])]);
			let t90: R<1>;
			let t91 = bits(&t22);
			if t91.count_ones() <= 2 {
				let t92 = core::mem::transmute::<R<1>, [u32; 8]>(t89);
				let mut t93 = [0u32; 8];
				let mut t94 = t91;
				while t94 != 0 {
					let j = t94.trailing_zeros() as usize;
					t94 &= t94 - 1;
					let t95 = i6cd9c82ced3f1e84(l, lid0, splat(u32::MAX), x0, t92[j]);
					t93[j] = t95;
				}
				t90 = core::mem::transmute::<[u32; 8], R<1>>(t93);
			} else {
				let t96 = splat64(x0 as usize as u64);
				t90 = ia794f45399d118eb(l, lid0, t22, t96, t89);
			}
			let t97: R<1> = R([vcneq_u32(t90[0], t51[0])]);
			let t98: R<1> = R([vandq_u32(x6[0], vdupq_n_u32(63u32))]);
			let t99: R<1> = R([vceqq_u32(t98[0], t51[0])]);
			let t100: R<1> = R([vandq_u32(t97[0], t99[0])]);
			let t101: R<1> = R([vandq_u32(t22[0], t100[0])]);
			if any(&t101) {
				let t102: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(472))]);
				let t103: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(472))]);
				let t104 = cat_w(lo(t102), lo(t103));
				let t105 = splat64(x2b.wrapping_add(56u64 as usize) as usize as u64) + t104;
				let t106 = cat_w(lo(t105), hi(t105));
				let t107: R<1> = R([vshlq_n_u32::<5>(x5[0])]);
				let t108: R<1> = R([vshrq_n_u32::<27>(x5[0])]);
				let t109 = cat_w(t107, t108);
				let t110 = t106 + t109;
				let t111 = t110 + splat64(0u64.wrapping_mul(4u64));
				let t112 = lda_u32(t111, t101);
				let t113 = i85f6fab0f1e482a8(l, lid0, t101, x2b.wrapping_add(232u64 as usize), x2i, x9, t112);
				let t114: R<1> = R([vaddq_u32(x7[0], t88[0])]);
				let t115: R<1>;
				let t116 = bits(&t101);
				if t116.count_ones() <= 2 {
					let t117 = core::mem::transmute::<R<1>, [u32; 8]>(t114);
					let mut t118 = [0u32; 8];
					let mut t119 = t116;
					while t119 != 0 {
						let j = t119.trailing_zeros() as usize;
						t119 &= t119 - 1;
						let t120 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x0, t117[j], 8u32);
						t118[j] = t120;
					}
					t115 = core::mem::transmute::<[u32; 8], R<1>>(t118);
				} else {
					let t121 = splat64(x0 as usize as u64);
					t115 = i9b1c3f4b861184ea(l, lid0, t101, t121, t114, 8u32);
				}
				let t122: R<1> = R([vshlq_u32(x6[0], vdupq_n_s32(-6))]);
				let t123 = splat(8u32);
				let t124: R<1> = R([vmulq_u32(t123[0], t122[0])]);
				let t125: R<1> = R([vaddq_u32(t115[0], t124[0])]);
				let t126 = words1(t125);
				stj_u64(t101, t113, |j| (x0 as *mut u8).add(t126[j] as usize * 1));
			}
			live = R([vbicq_u32(live[0], t22[0])]);
		}
		if any(&live) {
			let t127 = i762c3d951776a804(l, lid0, live, x0, x2b, x2i, x5);
			let t128: R<1> = R([vandq_u32(live[0], t127[0])]);
			{
				live = R([vbicq_u32(live[0], t128[0])]);
			}
			if any(&live) {
				let t129 = ix_on(live, t0);
				let t130 = ld_u32(x2b.wrapping_add(224u64 as usize) as *const u8, t129, 472);
				let t131 = ix_on(live, t0);
				let t132 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t131, 472);
				let mut t133x = [0u32; 8];
				let mut t133y = [0u32; 8];
				for r in 0..1 { vst1q_u32(t133x.as_mut_ptr().add(8 * r), x8[r]); vst1q_u32(t133y.as_mut_ptr().add(8 * r), t132[r]); }
				for j in 0..8 { t133x[j] = (t133x[j] as u32).checked_rem(t133y[j] as u32).unwrap_or(0) as u32; }
				let t134: R<1> = R([vld1q_u32(t133x.as_ptr().add(0))]);
				let t135: R<1> = R([vaddq_u32(t130[0], t134[0])]);
				let t136 = splat(40u32);
				let t137: R<1> = R([vaddq_u32(x7[0], t136[0])]);
				let t138 = splat64(x0 as usize as u64);
				let t139 = i9b1c3f4b861184ea(l, lid0, live, t138, t137, 4u32);
				let t140 = splat(4u32);
				let t141: R<1> = R([vmulq_u32(t140[0], x6[0])]);
				let t142: R<1> = R([vaddq_u32(t139[0], t141[0])]);
				let t143 = words1(t142);
				stj_u32(live, t135, |j| (x0 as *mut u8).add(t143[j] as usize * 1));
				let t144 = ix_on(live, t12);
				let t145 = ld_u64(x1b as *const u8, t144, 104);
				let t146 = ix_on(live, t12);
				let t147 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t146, 104);
				let t148 = splat(8u32);
				let t149: R<1> = R([vmulq_u32(t148[0], x8[0])]);
				let t150: R<1> = R([vaddq_u32(t147[0], t149[0])]);
				let t151: R<1> = R([t150[0]]);
				let t152 = t145 + cat_w(t151, Z1);
				let t153 = lda_u64(t152, live);
				let t154 = shr64(t153, 32u64 as u32);
				let t155: R<1> = R([t154[0]]);
				let t156 = splat(!1u32);
				let t157: R<1> = R([vandq_u32(t155[0], t156[0])]);
				let t158 = splat(48u32);
				let t159: R<1> = R([vaddq_u32(x7[0], t158[0])]);
				let t160 = splat64(x0 as usize as u64);
				let t161 = i9b1c3f4b861184ea(l, lid0, live, t160, t159, 4u32);
				let t162: R<1> = R([vmulq_u32(t140[0], x6[0])]);
				let t163: R<1> = R([vaddq_u32(t161[0], t162[0])]);
				let t164 = words1(t163);
				stj_u32(live, t157, |j| (x0 as *mut u8).add(t164[j] as usize * 1));
			}
		}
	}
}

/// `i128_max`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d053d48d59f3043(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> [[u8; 16]; 8] {
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	let t0 = i372f517e2ef7337d(l, lid0, live, x0b, x0i, x1b, x1i);
	let t1 = i927d5541c11323ba(l, lid0, live, t0, x1b, x1i, x0b, x0i);
	for j in 0..8 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `rec_a`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d3fc0f9a8c091bd(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
    let a0: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(88usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = a0.wrapping_add(x1.wrapping_mul(a1).wrapping_add(x2).wrapping_mul(6u32).wrapping_add(x3).wrapping_mul(64u32));
	return res;
}

/// `ch_loc_src`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d7abf1f3b9c786e(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = x0.wrapping_shr(8u32 as u32) & 255u32;
	return res;
}

/// `blob_find`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d7e3e6b55ecd03b(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: &mut [R<2>; 4], x3: &mut [R<1>; 3]) -> R<1> {
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = 0u64.wrapping_mul(8u64) as usize / 8;
	let t1 = i266083ce6bd7e15f(l, lid0, live, x0b, x0i, x1, 0u32, (*x2)[t0]);
	x5 = ic6ab53fcbc6a6b30(l, lid0, live, t1.as_ptr() as *const u8, 0u32);
	let mut t2 = live;
	loop {
		let t3 = splat(4294967295u32);
		let t4: R<1> = R([vcneq_u32(x5[0], t3[0])]);
		t2 = R([vandq_u32(t2[0], t4[0])]);
		if !any(&t2) { break; }
		let mut t5 = Z1;
		x6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x7 = 1u32;
		let mut t6 = t2;
		loop {
			let t7: R<1> = R([vandq_u32(vdupq_n_u32(if x7 < 4u32 { u32::MAX } else { 0 }), x6[0])]);
			t6 = R([vandq_u32(t6[0], t7[0])]);
			if !any(&t6) { break; }
			let t8 = splat(x7);
			let t9 = i29b986ea6e139985(l, lid0, t6, x0b, x0i, x1, x5, t8);
			let t10 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
			let t11 = eq64(t9, (*x2)[t10]);
			x6 = R([vbslq_u32(t6[0], t11[0], x6[0])]);
			let t12: R<1> = R([vandq_u32(t6[0], live[0])]);
			let t13 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t14: R<1> = R([vmvnq_u32(x6[0])]);
		let t15: R<1> = R([vandq_u32(t2[0], t14[0])]);
		if any(&t15) {
			t5 = R([vorrq_u32(t5[0], t15[0])]);
		}
		let t16: R<1> = R([vbicq_u32(vandq_u32(t2[0], live[0]), t5[0])]);
		if any(&t16) {
			let t17 = splat(4u32);
			let t18 = i29b986ea6e139985(l, lid0, t16, x0b, x0i, x1, x5, t17);
			let t19: R<1> = R([t18[0]]);
			(*x3)[0] = R([vbslq_u32(t16[0], t19[0], (*x3)[0][0])]);
			let t20 = splat(5u32);
			let t21 = i29b986ea6e139985(l, lid0, t16, x0b, x0i, x1, x5, t20);
			let t22: R<1> = R([t21[0]]);
			(*x3)[1] = R([vbslq_u32(t16[0], t22[0], (*x3)[1][0])]);
			let t23 = splat(6u32);
			let t24 = i29b986ea6e139985(l, lid0, t16, x0b, x0i, x1, x5, t23);
			let t25: R<1> = R([t24[0]]);
			(*x3)[2] = R([vbslq_u32(t16[0], t25[0], (*x3)[2][0])]);
			let t26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t16[0], t26[0], res[0])]);
			live = R([vbicq_u32(live[0], t16[0])]);
		}
		let t27: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t28 = ic6ab53fcbc6a6b30(l, lid0, t27, t1.as_ptr() as *const u8, 0u32);
		x5 = R([vbslq_u32(t27[0], t28[0], x5[0])]);
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
	if any(&live) {
		let t29 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t29[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wv_held_before`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4daa46dbb56d055d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: u32, x8: R<1>, x9: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat64(x4 as usize as u64);
	let t1 = i5fc9e3d704c246fd(l, lid0, live, t0, x9, 2u32);
	res = i6dfa96545856093b(l, lid0, live, x0, x1, x2, x3, x4, x5, x6, x7, x8, t1);
	return res;
}

/// `semi_change_header_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4dab30c34c948fef(l: &Launch, lid0: u32, tab: *const u8, slots: *const u32, p_: *const u8, ph: &PhaseP, ctl: *mut u32, meter: *mut u32, blk0: *mut u8, blk1: *mut u8, blk2: *mut u8, blk3: *mut u8, blk4: *mut u8, blk5: *mut u8, blk6: *mut u8, blk7: *mut u8, blk8: *mut u8, blk9: *mut u8, blk10: *mut u8, blk11: *mut u8, blk12: *mut u8, blk13: *mut u8, blk14: *mut u8, blk15: *mut u8, blk16: *mut u8, blk17: *mut u8, blk18: *mut u8, blk19: *mut u8, blkd: *const u32) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x30: *const u8 = core::ptr::null();
	let mut x31: *const u8 = core::ptr::null();
	let mut x32 = Z1;
	let mut live = splat(u32::MAX);
	let t0 = i8ed26b9395511df8(l, lid0, splat(u32::MAX), tab, (blk0 as *const u8), (blk1 as *const u8), (blk2 as *const u8), (blk3 as *const u8), (blk4 as *const u8), (blk5 as *const u8), (blk6 as *const u8), (blk7 as *const u8), (blk8 as *const u8), (blk9 as *const u8), (blk10 as *const u8), (blk11 as *const u8), (blk12 as *const u8), (blk13 as *const u8), (blk14 as *const u8), (blk15 as *const u8), (blk16 as *const u8), (blk17 as *const u8), (blk18 as *const u8), (blk19 as *const u8), (blkd as *const u8));
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t1 = iota(gid0);
		let t2 = Z1;
		let t3: R<1> = R([vcneq_u32(t1[0], t2[0])]);
		let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
		{
			live = R([vbicq_u32(live[0], t4[0])]);
		}
		if any(&live) {
			if ((ph.k) == (0u32)) {
				let t5 = bits(&live);
				let mut t6 = t5;
				while t6 != 0 {
					let j = t6.trailing_zeros() as usize;
					t6 &= t6 - 1;
					i4b0f5b149704c945(l, lid0, t0.as_ptr());
				}
			}
			x29 = 0u32;
			loop {
				if !(x29 < ph.w) { break; }
				x30 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x31 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t7 = splat(if (x30.wrapping_add((32u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x30.wrapping_add(((((32u32).wrapping_add(ph.k)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t8: R<1>;
					let t9 = bits(&live);
					let mut t10 = [0u32; 8];
					let mut t11 = t9;
					while t11 != 0 {
						let j = t11.trailing_zeros() as usize;
						t11 &= t11 - 1;
						let t12 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x31);
						t10[j] = if t12 { u32::MAX } else { 0 };
					}
					t8 = core::mem::transmute::<[u32; 8], R<1>>(t10);
					t7 = R([vmvnq_u32(t8[0])]);
				}
				x32 = t7;
				let t13: R<1> = R([vandq_u32(x32[0], live[0])]);
				if any(&t13) {
					(x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x30.wrapping_add((160u32.wrapping_add(ph.k) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t14 = Z1;
				let t15: R<1> = R([vandq_u32(live[0], x32[0])]);
				let t16: R<1> = R([vbicq_u32(live[0], x32[0])]);
				if any(&t15) {
					let t17: R<1>;
					let t18 = bits(&t15);
					if t18.count_ones() <= 2 {
						let mut t19 = [0u32; 8];
						let mut t20 = t18;
						while t20 != 0 {
							let j = t20.trailing_zeros() as usize;
							t20 &= t20 - 1;
							let t21: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
							let t22: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
							let t23: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t25 = ib216347e954b4817(l, lid0, splat(u32::MAX), t0.as_ptr(), t21, t22, ph, t23, t24);
							t19[j] = t25;
						}
						t17 = core::mem::transmute::<[u32; 8], R<1>>(t19);
					} else {
						let t26: *const u8 = (slots as *const u8).wrapping_add((x29.wrapping_mul(ph.ns) as u64).wrapping_mul(4u64) as usize);
						let t27: *const u8 = (p_ as *const u8).wrapping_add((x29.wrapping_mul(ph.ps) as u64) as usize);
						let t28: *const u8 = (ctl as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29: *const u8 = (meter as *const u8).wrapping_add((x29.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t30 = ib216347e954b4817(l, lid0, t15, t0.as_ptr(), t26, t27, ph, t28, t29);
						t17 = splat(t30);
					}
					t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
				}
				{
					t14 = R([vbslq_u32(t16[0], t2[0], t14[0])]);
				}
				let t31 = bits(&live);
				let t32 = core::mem::transmute::<R<1>, [u32; 8]>(t14);
				let mut t33 = t31;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					i1f8468974e8540cf(l, lid0, x30, ph, t32[j]);
				}
				let t34 = x29;
				x29 = x29.wrapping_add(1u32);
			}
			let t35 = bits(&live);
			let mut t36 = t35;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				ifa39a623ee81741a(l, lid0, meter, ph);
			}
		}
	}
}

/// `consolidate_places_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4db376203b45a97f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, ph: &PhaseP, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i841aecc0a15585cd(l, lid0, live, x0, x1, x2, 1i32 != 0);
	let t1 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(204usize) as *const u32).read_unaligned());
	x8 = i3263a9b19f7c8ac8(l, lid0, live, x0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i31094903b6b44f74(l, lid0, live, t2.as_ptr());
		let t6 = idd89a2e4db34e5d8(l, lid0, live, t0.as_ptr());
		let t7 = idd89a2e4db34e5d8(l, lid0, live, t0.as_ptr());
		let t8 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		let t9: u32 = (t6.as_ptr() as *const u32).read_unaligned().wrapping_add((t7.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t8);
		let t10 = i3587e9efd9ca59e9(l, lid0, live, t5, t9);
		let t11 = idd89a2e4db34e5d8(l, lid0, live, t0.as_ptr());
		let t12 = i326d2c74463e9e67(l, lid0, live, t0.as_ptr(), x8);
		let t13: u32 = (t11.as_ptr() as *const u32).read_unaligned().wrapping_mul((t12.as_ptr().wrapping_add(228usize) as *const u32).read_unaligned().wrapping_add(1u32));
		let t14 = i3587e9efd9ca59e9(l, lid0, live, t10, t13);
		let t15 = ic2fb3db72f4cba9e(l, lid0, live, (t0.as_ptr().wrapping_add(184usize) as *const *const u8).read_unaligned());
		let t16 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		t4 = i3587e9efd9ca59e9(l, lid0, live, t14, t15.wrapping_mul(t16));
	}
	res = t4;
	return res;
}


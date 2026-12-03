//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wave_head_scan_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i653c7cdc7d14b71b(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: *const u8 = core::ptr::null();
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x21: u32 = 0;
	let mut x23: u32 = 0;
	let mut x25: *const u8 = core::ptr::null();
	let mut x28: u32 = 0;
	let mut x30: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: u32 = 0;
	let mut x38: u32 = 0;
	let mut x44: u32 = 0;
	let mut x47: u32 = 0;
	let mut x49: u32 = 0;
	let mut x56: u32 = 0;
	let mut x57: u32 = 0;
	let mut x59: u32 = 0;
	let mut x63: u32 = 0;
	let mut x65: u32 = 0;
	let mut x66: u32 = 0;
	let mut x68: u32 = 0;
	let mut x71: u32 = 0;
	let [mut x20, mut x24, mut x26, mut x27, mut x31, mut x32, mut x33, mut x34, mut x37, mut x39, mut x41, mut x42, mut x45, mut x46, mut x48, mut x50, mut x51, mut x52, mut x54, mut x55, mut x58, mut x60, mut x61, mut x62, mut x64, mut x67, mut x69, mut x70] = [Z1; 28];
	let [mut x22, mut x29, mut x40, mut x43, mut x53] = [Z2; 5];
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
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(16u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 16];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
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
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x15 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x16 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x17 = (arg2 as *const u32).read_unaligned();
		x18 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
		x19 = i6c8e98bfafafbb28(l, lid0, live, x15);
		let t11 = Z1;
		x20 = t11;
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = i556270d6317fc0ac(l, lid0, live, arg1, t12, t13, 5u32, x18, 2u32);
		x22 = splat64(0u64);
		x23 = 0u32;
		loop {
			if !(x23 < x19) { break; }
			let t15 = i5e0933b11dac0683(l, lid0, live, x11, x14, x15, x23, x17, x18);
			let t16 = splat(4294967295u32);
			let t17: R<1> = R([vcneq_u32(t15[0], t16[0])]);
			let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
			let mut t19: R<1> = t17;
			if any(&t18) {
				let t20: R<1>;
				let t21 = bits(&t18);
				if t21.count_ones() <= 2 {
					let mut t22 = [0u32; 16];
					let mut t23 = t21;
					while t23 != 0 {
						let j = t23.trailing_zeros() as usize;
						t23 &= t23 - 1;
						let t24 = i024f2b6bfc85a9a8(l, lid0, splat(u32::MAX), x11, x14, x15, x23, x17);
						t22[j] = vgetq_lane_u32::<0>(t24[0]);
					}
					t20 = core::mem::transmute::<[u32; 16], R<1>>(t22);
				} else {
					t20 = i024f2b6bfc85a9a8(l, lid0, t18, x11, x14, x15, x23, x17);
				}
				t19 = R([vbslq_u32(t18[0], t20[0], t19[0])]);
			}
			let t25: R<1> = R([vandq_u32(live[0], t19[0])]);
			{
				let t26 = x20;
				x20 = R([vsubq_u32(x20[0], t25[0])]);
			}
			let t27 = x23;
			x23 = x23.wrapping_add(1u32);
		}
		let t28 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t29 = i95883d5f5c3defea(l, lid0, live, t28);
		x24 = splat(t29);
		let t30: R<1> = R([vcgtq_u32(x20[0], t11[0])]);
		let t31: R<1> = R([vandq_u32(live[0], t30[0])]);
		let mut t32: R<1> = t30;
		if any(&t31) {
			let t33: R<1> = R([vaddq_u32(x24[0], x20[0])]);
			let t34 = splat(32u32);
			let t35: R<1> = R([vmulq_u32(t34[0], t33[0])]);
			let t36 = splat(448u32);
			let t37: R<1> = R([vaddq_u32(t36[0], t35[0])]);
			let t38 = cat_w(lo(t37), Z1);
			let t39 = i33e515bd44c9eac0(l, lid0, t31, arg5, 14u32, t38);
			let t40: R<1> = R([vmvnq_u32(t39[0])]);
			t32 = R([vbslq_u32(t31[0], t40[0], t32[0])]);
		}
		let t41: R<1> = R([vandq_u32(live[0], t32[0])]);
		{
			live = R([vbicq_u32(live[0], t41[0])]);
		}
		if any(&live) {
			x25 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let mut t42: bool = (x25.wrapping_add(352usize) as *const u32).read_unaligned() != 0u32;
			if t42 {
				t42 = (x25.wrapping_add(360usize) as *const u32).read_unaligned() == 0u32;
			}
			if t42 {
				x26 = t11;
				x27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x28 = 0u32;
				loop {
					if !(x28 < 8u32) { break; }
					let mut t43 = Z1;
					let t44 = i793a484afe7d18bd(l, lid0, live, x14, x18.wrapping_mul(8u32).wrapping_add(x28));
					if !(t44) {
						t43 = R([vorrq_u32(t43[0], live[0])]);
					}
					let t45: R<1> = R([vbicq_u32(vandq_u32(live[0], live[0]), t43[0])]);
					if any(&t45) {
						let t46 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						x27 = R([vbslq_u32(t45[0], t46[0], x27[0])]);
						let t47: R<2>;
						let t48 = bits(&t45);
						if t48.count_ones() <= 2 {
							let mut t49 = [0u32; 32];
							let mut t50 = t48;
							while t50 != 0 {
								let j = t50.trailing_zeros() as usize;
								t50 &= t50 - 1;
								let t51: u32 = (arg1.wrapping_add((5u32.wrapping_add(x28) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t52 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t51);
								let t53: u64 = t52 as usize as u64;
								t49[j] = t53 as u32;
								t49[16 + j] = (t53 >> 32) as u32;
							}
							t47 = core::mem::transmute::<[u32; 32], R<2>>(t49);
						} else {
							let t54: u32 = (arg1.wrapping_add((5u32.wrapping_add(x28) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t55 = i23fa898e87babca6(l, lid0, t45, arg0, t54);
							t47 = splat64(t55 as usize as u64);
						}
						x29 = t47;
						let t56 = addrs_w(x29, t45);
						let t57: R<1>;
						let t58 = bits(&t45);
						if t58.count_ones() <= 2 {
							let t59 = core::mem::transmute::<R<2>, [u32; 32]>(x29);
							let mut t60 = [0u32; 16];
							let mut t61 = t58;
							while t61 != 0 {
								let j = t61.trailing_zeros() as usize;
								t61 &= t61 - 1;
								let t62 = i9d717b69ec7f538a(l, lid0, splat(u32::MAX), ((t59[16 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8);
								t60[j] = if t62 { u32::MAX } else { 0 };
							}
							t57 = core::mem::transmute::<[u32; 16], R<1>>(t60);
						} else {
							t57 = i4b7806d9e7fd4f05(l, lid0, t45, x29);
						}
						let t63: R<1> = R([vandq_u32(t45[0], t57[0])]);
						{
							let t64 = x29 + splat64(332u64);
							let t65: [usize; 16] = core::array::from_fn(|j| t56[j].wrapping_add(332u64 as u64 as usize));
							let t66 = ldj_u32(|j| (t65[j] as *const u8) as *const u8);
							let t67: R<1> = R([vaddq_u32(x26[0], t66[0])]);
							x26 = R([vbslq_u32(t63[0], t67[0], x26[0])]);
						}
					}
					let t68 = x28;
					x28 = x28.wrapping_add(1u32);
				}
				x30 = 0u32;
				let mut t69 = live;
				loop {
					let t70: R<1>;
					let t71 = bits(&t69);
					if t71.count_ones() <= 2 {
						let mut t72 = [0u32; 16];
						let mut t73 = t71;
						while t73 != 0 {
							let j = t73.trailing_zeros() as usize;
							t73 &= t73 - 1;
							let t74 = i0b93bd43c346be7b(l, lid0, splat(u32::MAX), x14);
							t72[j] = t74;
						}
						t70 = core::mem::transmute::<[u32; 16], R<1>>(t72);
					} else {
						let t75 = i0b93bd43c346be7b(l, lid0, t69, x14);
						t70 = splat(t75);
					}
					let t76 = splat(x30);
					let t77: R<1> = R([vcltq_u32(t76[0], t70[0])]);
					t69 = R([vandq_u32(t69[0], t77[0])]);
					if !any(&t69) { break; }
					let t78: R<1>;
					let t79 = bits(&t69);
					if t79.count_ones() <= 2 {
						let mut t80 = [0u32; 16];
						let mut t81 = t79;
						while t81 != 0 {
							let j = t81.trailing_zeros() as usize;
							t81 &= t81 - 1;
							let t82 = i096e30986a79374c(l, lid0, splat(u32::MAX), x14, x30, 4u32);
							t80[j] = t82;
						}
						t78 = core::mem::transmute::<[u32; 16], R<1>>(t80);
					} else {
						let t83 = i096e30986a79374c(l, lid0, t69, x14, x30, 4u32);
						t78 = splat(t83);
					}
					x31 = t78;
					let t84 = splat(4294967295u32);
					let t85: R<1> = R([vcneq_u32(x31[0], t84[0])]);
					let t86: R<1> = R([vshlq_u32(x31[0], vdupq_n_s32(-3))]);
					let t87 = splat(x18);
					let t88: R<1> = R([vceqq_u32(t86[0], t87[0])]);
					let t89: R<1> = R([vandq_u32(t85[0], t88[0])]);
					let t90: R<1> = R([vandq_u32(t69[0], t89[0])]);
					let mut t91: R<1> = t89;
					if any(&t90) {
						let t92: R<1>;
						let t93 = bits(&t90);
						if t93.count_ones() <= 2 {
							let t94 = core::mem::transmute::<R<1>, [u32; 16]>(x31);
							let mut t95 = [0u32; 16];
							let mut t96 = t93;
							while t96 != 0 {
								let j = t96.trailing_zeros() as usize;
								t96 &= t96 - 1;
								let t97 = i793a484afe7d18bd(l, lid0, splat(u32::MAX), x14, t94[j]);
								t95[j] = if t97 { u32::MAX } else { 0 };
							}
							t92 = core::mem::transmute::<[u32; 16], R<1>>(t95);
						} else {
							let t98 = splat64(x14 as usize as u64);
							t92 = i34384edc517d1117(l, lid0, t90, t98, x31);
						}
						t91 = R([vbslq_u32(t90[0], t92[0], t91[0])]);
					}
					let t99: R<1> = R([vandq_u32(t69[0], t91[0])]);
					if any(&t99) {
						let t100: R<1>;
						let t101 = bits(&t99);
						if t101.count_ones() <= 2 {
							let mut t102 = [0u32; 16];
							let mut t103 = t101;
							while t103 != 0 {
								let j = t103.trailing_zeros() as usize;
								t103 &= t103 - 1;
								let t104 = i096e30986a79374c(l, lid0, splat(u32::MAX), x14, x30, 2u32);
								t102[j] = t104;
							}
							t100 = core::mem::transmute::<[u32; 16], R<1>>(t102);
						} else {
							let t105 = i096e30986a79374c(l, lid0, t99, x14, x30, 2u32);
							t100 = splat(t105);
						}
						let t106: R<1>;
						let t107 = bits(&t99);
						if t107.count_ones() <= 2 {
							let t108 = core::mem::transmute::<R<1>, [u32; 16]>(t100);
							let mut t109 = [0u32; 16];
							let mut t110 = t107;
							while t110 != 0 {
								let j = t110.trailing_zeros() as usize;
								t110 &= t110 - 1;
								let t111 = i79a67b89af92e6ed(l, lid0, splat(u32::MAX), arg0, t108[j]);
								t109[j] = t111;
							}
							t106 = core::mem::transmute::<[u32; 16], R<1>>(t109);
						} else {
							let t112 = splat64(arg0 as usize as u64);
							t106 = i36cda4196f0d0a2c(l, lid0, t99, t112, t100);
						}
						let t113: R<1> = R([vaddq_u32(x26[0], t106[0])]);
						x26 = R([vbslq_u32(t99[0], t113[0], x26[0])]);
					}
					let t114: R<1> = R([vandq_u32(t69[0], live[0])]);
					let t115 = x30;
					x30 = x30.wrapping_add(1u32);
				}
				let t116: R<1> = R([vandq_u32(live[0], x27[0])]);
				if any(&t116) {
					let t117 = splat(16u32);
					x32 = t117;
					let mut t118 = t116;
					loop {
						let t119 = bits(&t118);
						if t119.count_ones() <= 2 {
							let mut t120 = t119;
							while t120 != 0 {
								let j = t120.trailing_zeros() as usize;
								t120 &= t120 - 1;
								let t121 = core::mem::transmute::<R<1>, [u32; 16]>(x26);
								let mut x26_j: u32 = t121[j];
								let t122 = core::mem::transmute::<R<1>, [u32; 16]>(x32);
								let mut x32_j: u32 = t122[j];
								loop {
									if !(x32_j < 2u32.wrapping_mul(x26_j)) { break; }
									x32_j = x32_j.wrapping_mul(2u32);
								}
								let mut t123 = words1(x32);
								t123[j] = x32_j as u32;
								x32 = regs1(t123);
							}
							break;
						}
						let t124 = splat(2u32);
						let t125: R<1> = R([vmulq_u32(t124[0], x26[0])]);
						let t126: R<1> = R([vcltq_u32(x32[0], t125[0])]);
						t118 = R([vandq_u32(t118[0], t126[0])]);
						if !any(&t118) { break; }
						let t127: R<1> = R([vmulq_u32(x32[0], t124[0])]);
						x32 = R([vbslq_u32(t118[0], t127[0], x32[0])]);
					}
					x33 = t11;
					let t128: R<1>;
					let t129 = bits(&t116);
					if t129.count_ones() <= 2 {
						let t130 = core::mem::transmute::<R<1>, [u32; 16]>(x32);
						let mut t131 = [0u32; 16];
						let mut t132 = t129;
						while t132 != 0 {
							let j = t132.trailing_zeros() as usize;
							t132 &= t132 - 1;
							let t133 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t130[j]);
							t131[j] = t133;
						}
						t128 = core::mem::transmute::<[u32; 16], R<1>>(t131);
					} else {
						t128 = i6014be497089977a(l, lid0, t116, x32);
					}
					let t134 = splat(4u32);
					let t135: R<1> = R([vaddq_u32(t128[0], t134[0])]);
					let t136 = splat(160u32);
					x34 = R([vaddq_u32(t135[0], t136[0])]);
					x35 = (x11.wrapping_add(520usize) as *const u32).read_unaligned();
					x36 = 0u32;
					't137: loop {
						if !(x36 < x35) { break; }
						let t138: R<1>;
						let t139 = bits(&t116);
						if t139.count_ones() <= 2 {
							let mut t140 = [0u32; 16];
							let mut t141 = t139;
							while t141 != 0 {
								let j = t141.trailing_zeros() as usize;
								t141 &= t141 - 1;
								let t142 = if0fc942ef121545b(l, lid0, splat(u32::MAX), x11, 520u32, x36);
								t140[j] = t142;
							}
							t138 = core::mem::transmute::<[u32; 16], R<1>>(t140);
						} else {
							let t143 = if0fc942ef121545b(l, lid0, t116, x11, 520u32, x36);
							t138 = splat(t143);
						}
						let t144: R<1>;
						let t145 = bits(&t116);
						if t145.count_ones() <= 2 {
							let t146 = core::mem::transmute::<R<1>, [u32; 16]>(t138);
							let mut t147 = [0u32; 16];
							let mut t148 = t145;
							while t148 != 0 {
								let j = t148.trailing_zeros() as usize;
								t148 &= t148 - 1;
								let t149 = ib46858e26e0899ab(l, lid0, splat(u32::MAX), x11, t146[j]);
								t147[j] = t149;
							}
							t144 = core::mem::transmute::<[u32; 16], R<1>>(t147);
						} else {
							let t150 = splat64(x11 as usize as u64);
							t144 = i8b008846a4031683(l, lid0, t116, t150, t138);
						}
						let t151 = splat(24u32);
						let t152: R<1> = R([vaddq_u32(t144[0], t151[0])]);
						let t153 = ix_on(t116, t152);
						x37 = ld_u32(x11 as *const u8, t153, 1);
						x38 = 1u32;
						let mut t154 = t116;
						loop {
							let t155 = splat(x38);
							let t156: R<1> = R([vcltq_u32(t155[0], x37[0])]);
							t154 = R([vandq_u32(t154[0], t156[0])]);
							if !any(&t154) { break; }
							let mut t157 = Z1;
							let t158: R<1>;
							let t159 = bits(&t154);
							if t159.count_ones() <= 2 {
								let mut t160 = [0u32; 16];
								let mut t161 = t159;
								while t161 != 0 {
									let j = t161.trailing_zeros() as usize;
									t161 &= t161 - 1;
									let t162 = i096ef74dacac9ace(l, lid0, splat(u32::MAX), x11, x14, x18, x36, x38);
									t160[j] = vgetq_lane_u32::<0>(t162[0]);
								}
								t158 = core::mem::transmute::<[u32; 16], R<1>>(t160);
							} else {
								t158 = i096ef74dacac9ace(l, lid0, t154, x11, x14, x18, x36, x38);
							}
							x39 = t158;
							let t163: R<1> = R([vceqq_u32(x39[0], t11[0])]);
							let t164: R<1> = R([vbicq_u32(t154[0], t163[0])]);
							let mut t165: R<1> = t163;
							if any(&t164) {
								let t166: R<1>;
								let t167 = bits(&t164);
								if t167.count_ones() <= 2 {
									let t168 = core::mem::transmute::<R<1>, [u32; 16]>(x39);
									let mut t169 = [0u32; 16];
									let mut t170 = t167;
									while t170 != 0 {
										let j = t170.trailing_zeros() as usize;
										t170 &= t170 - 1;
										let t171 = ieb757ecdd52abe18(l, lid0, splat(u32::MAX), x11, x14, x18, x36, x38, t168[j]);
										t169[j] = vgetq_lane_u32::<0>(t171[0]);
									}
									t166 = core::mem::transmute::<[u32; 16], R<1>>(t169);
								} else {
									t166 = idb18e8f67e48f0a9(l, lid0, t164, x11, x14, x18, x36, x38, x39);
								}
								let t172: R<1> = R([vmvnq_u32(t166[0])]);
								t165 = R([vbslq_u32(t164[0], t172[0], t165[0])]);
							}
							let t173: R<1> = R([vandq_u32(t154[0], t165[0])]);
							if any(&t173) {
								t157 = R([vorrq_u32(t157[0], t173[0])]);
							}
							let t174: R<1> = R([vbicq_u32(vandq_u32(t154[0], live[0]), t157[0])]);
							if any(&t174) {
								let t175 = splat(1u32);
								let t176: R<1> = R([vsubq_u32(x39[0], t175[0])]);
								let t177 = splat(255u32);
								let t178: R<1> = R([vandq_u32(t176[0], t177[0])]);
								let t179 = splat(5u32);
								let t180: R<1> = R([vaddq_u32(t179[0], t178[0])]);
								let t181 = ix_on(t174, t180);
								let t182 = arg1 as *const u32;
								let mut t183 = Z1;
								let t184 = words1(t181);
								t183 = ldj_u32(|j| t182.add(t184[j] as usize) as *const u8);
								let t185: R<2>;
								let t186 = bits(&t174);
								if t186.count_ones() <= 2 {
									let t187 = core::mem::transmute::<R<1>, [u32; 16]>(t183);
									let mut t188 = [0u32; 32];
									let mut t189 = t186;
									while t189 != 0 {
										let j = t189.trailing_zeros() as usize;
										t189 &= t189 - 1;
										let t190 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t187[j]);
										let t191: u64 = t190 as usize as u64;
										t188[j] = t191 as u32;
										t188[16 + j] = (t191 >> 32) as u32;
									}
									t185 = core::mem::transmute::<[u32; 32], R<2>>(t188);
								} else {
									let t192 = splat64(arg0 as usize as u64);
									t185 = i24e21c856eda1733(l, lid0, t174, t192, t183);
								}
								x40 = t185;
								let t193 = addrs_w(x40, t174);
								let t194: R<1>;
								let t195 = bits(&t174);
								if t195.count_ones() <= 2 {
									let t196 = core::mem::transmute::<R<2>, [u32; 32]>(x40);
									let mut t197 = [0u32; 16];
									let mut t198 = t195;
									while t198 != 0 {
										let j = t198.trailing_zeros() as usize;
										t198 &= t198 - 1;
										let t199 = i9d717b69ec7f538a(l, lid0, splat(u32::MAX), ((t196[16 + j] as u64) << 32 | t196[j] as u64) as usize as *const u8);
										t197[j] = if t199 { u32::MAX } else { 0 };
									}
									t194 = core::mem::transmute::<[u32; 16], R<1>>(t197);
								} else {
									t194 = i4b7806d9e7fd4f05(l, lid0, t174, x40);
								}
								let mut t200 = Z1;
								let t201: R<1> = R([vandq_u32(t174[0], t194[0])]);
								let t202: R<1> = R([vbicq_u32(t174[0], t194[0])]);
								{
									let t203 = x40 + splat64(332u64);
									let t204: [usize; 16] = core::array::from_fn(|j| t193[j].wrapping_add(332u64 as u64 as usize));
									let t205 = ldj_u32(|j| (t204[j] as *const u8) as *const u8);
									t200 = R([vbslq_u32(t201[0], t205[0], t200[0])]);
								}
								{
									t200 = R([vbslq_u32(t202[0], t11[0], t200[0])]);
								}
								x41 = t200;
								x42 = t117;
								let mut t206 = t174;
								loop {
									let t207 = bits(&t206);
									if t207.count_ones() <= 2 {
										let mut t208 = t207;
										while t208 != 0 {
											let j = t208.trailing_zeros() as usize;
											t208 &= t208 - 1;
											let t209 = core::mem::transmute::<R<1>, [u32; 16]>(x41);
											let mut x41_j: u32 = t209[j];
											let t210 = core::mem::transmute::<R<1>, [u32; 16]>(x42);
											let mut x42_j: u32 = t210[j];
											loop {
												if !(x42_j < 2u32.wrapping_mul(x41_j)) { break; }
												x42_j = x42_j.wrapping_mul(2u32);
											}
											let mut t211 = words1(x42);
											t211[j] = x42_j as u32;
											x42 = regs1(t211);
										}
										break;
									}
									let t212 = splat(2u32);
									let t213: R<1> = R([vmulq_u32(t212[0], x41[0])]);
									let t214: R<1> = R([vcltq_u32(x42[0], t213[0])]);
									t206 = R([vandq_u32(t206[0], t214[0])]);
									if !any(&t206) { break; }
									let t215: R<1> = R([vmulq_u32(x42[0], t212[0])]);
									x42 = R([vbslq_u32(t206[0], t215[0], x42[0])]);
								}
								let t216 = x33;
								x33 = R([vsubq_u32(x33[0], t174[0])]);
								let t217: R<1> = R([vaddq_u32(x42[0], x41[0])]);
								let t218: R<1> = R([vmulq_u32(t134[0], t217[0])]);
								let t219: R<1> = R([vaddq_u32(x34[0], t218[0])]);
								x34 = R([vbslq_u32(t174[0], t219[0], x34[0])]);
							}
							let t220: R<1> = R([vandq_u32(t154[0], live[0])]);
							let t221 = x38;
							x38 = x38.wrapping_add(1u32);
						}
						let t222 = x36;
						x36 = x36.wrapping_add(1u32);
					}
					let t223 = splat(8u32);
					let t224: R<1> = R([vcgtq_u32(x33[0], t223[0])]);
					let t225: R<1> = R([vandq_u32(t116[0], t224[0])]);
					if any(&t225) {
						i8dc886d8eb193ee0(l, lid0, t225, x25, arg5, 5u32);
						live = R([vbicq_u32(live[0], t225[0])]);
					}
					let t226: R<1> = R([vandq_u32(t116[0], live[0])]);
					if any(&t226) {
						let t227 = cat_w(lo(x34), Z1);
						let t228 = i33e515bd44c9eac0(l, lid0, t226, arg5, 15u32, t227);
						let t229: R<1> = R([vmvnq_u32(t228[0])]);
						let t230: R<1> = R([vandq_u32(t226[0], t229[0])]);
						{
							live = R([vbicq_u32(live[0], t230[0])]);
						}
						let t231: R<1> = R([vandq_u32(t226[0], live[0])]);
						if any(&t231) {
							let t232: R<2>;
							let t233 = bits(&t231);
							if t233.count_ones() <= 2 {
								let mut t234 = [0u32; 32];
								let mut t235 = t233;
								while t235 != 0 {
									let j = t235.trailing_zeros() as usize;
									t235 &= t235 - 1;
									let t236 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									let t237: u64 = t236 as usize as u64;
									t234[j] = t237 as u32;
									t234[16 + j] = (t237 >> 32) as u32;
								}
								t232 = core::mem::transmute::<[u32; 32], R<2>>(t234);
							} else {
								let t238 = i23fa898e87babca6(l, lid0, t231, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
								t232 = splat64(t238 as usize as u64);
							}
							x43 = t232;
							let t239 = addrs_w(x43, t231);
							x44 = 0u32;
							let mut t240 = t231;
							loop {
								let t241 = splat(x44);
								let t242: R<1> = R([vcltq_u32(t241[0], x32[0])]);
								t240 = R([vandq_u32(t240[0], t242[0])]);
								if !any(&t240) { break; }
								let t243 = x43 + splat64(328u32.wrapping_add(4u32.wrapping_mul(x44)) as u64);
								let t244: [usize; 16] = core::array::from_fn(|j| t239[j].wrapping_add((328u32.wrapping_add(4u32.wrapping_mul(x44)) as u64) as u64 as usize));
								sta_u32(t243, t240, t11);
								let t245: R<1> = R([vandq_u32(t240[0], live[0])]);
								let t246 = x44;
								x44 = x44.wrapping_add(1u32);
							}
							let t247 = x43 + splat64(320u64);
							let t248: [usize; 16] = core::array::from_fn(|j| t239[j].wrapping_add(320u64 as u64 as usize));
							sta_u32(t247, t231, x32);
							let t249: R<1>;
							let t250 = bits(&t231);
							if t250.count_ones() <= 2 {
								let t251 = core::mem::transmute::<R<1>, [u32; 16]>(x32);
								let mut t252 = [0u32; 16];
								let mut t253 = t250;
								while t253 != 0 {
									let j = t253.trailing_zeros() as usize;
									t253 &= t253 - 1;
									let t254 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t251[j]);
									t252[j] = t254;
								}
								t249 = core::mem::transmute::<[u32; 16], R<1>>(t252);
							} else {
								t249 = i6014be497089977a(l, lid0, t231, x32);
							}
							let t255: R<1> = R([t249[0]]);
							let t256 = x43 + cat_w(t255, Z1);
							sta_u32(t256, t231, x33);
							x45 = t11;
							let t257: R<1>;
							let t258 = bits(&t231);
							if t258.count_ones() <= 2 {
								let t259 = core::mem::transmute::<R<1>, [u32; 16]>(x32);
								let mut t260 = [0u32; 16];
								let mut t261 = t258;
								while t261 != 0 {
									let j = t261.trailing_zeros() as usize;
									t261 &= t261 - 1;
									let t262 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t259[j]);
									t260[j] = t262;
								}
								t257 = core::mem::transmute::<[u32; 16], R<1>>(t260);
							} else {
								t257 = i6014be497089977a(l, lid0, t231, x32);
							}
							let t263: R<1> = R([vaddq_u32(t257[0], t134[0])]);
							x46 = R([vaddq_u32(t263[0], t136[0])]);
							x47 = 0u32;
							't264: loop {
								if !(x47 < x35) { break; }
								let t265: R<1>;
								let t266 = bits(&t231);
								if t266.count_ones() <= 2 {
									let mut t267 = [0u32; 16];
									let mut t268 = t266;
									while t268 != 0 {
										let j = t268.trailing_zeros() as usize;
										t268 &= t268 - 1;
										let t269 = if0fc942ef121545b(l, lid0, splat(u32::MAX), x11, 520u32, x47);
										t267[j] = t269;
									}
									t265 = core::mem::transmute::<[u32; 16], R<1>>(t267);
								} else {
									let t270 = if0fc942ef121545b(l, lid0, t231, x11, 520u32, x47);
									t265 = splat(t270);
								}
								let t271: R<1>;
								let t272 = bits(&t231);
								if t272.count_ones() <= 2 {
									let t273 = core::mem::transmute::<R<1>, [u32; 16]>(t265);
									let mut t274 = [0u32; 16];
									let mut t275 = t272;
									while t275 != 0 {
										let j = t275.trailing_zeros() as usize;
										t275 &= t275 - 1;
										let t276 = ib46858e26e0899ab(l, lid0, splat(u32::MAX), x11, t273[j]);
										t274[j] = t276;
									}
									t271 = core::mem::transmute::<[u32; 16], R<1>>(t274);
								} else {
									let t277 = splat64(x11 as usize as u64);
									t271 = i8b008846a4031683(l, lid0, t231, t277, t265);
								}
								let t278 = splat(24u32);
								let t279: R<1> = R([vaddq_u32(t271[0], t278[0])]);
								let t280 = ix_on(t231, t279);
								x48 = ld_u32(x11 as *const u8, t280, 1);
								x49 = 1u32;
								let mut t281 = t231;
								loop {
									let t282 = splat(x49);
									let t283: R<1> = R([vcltq_u32(t282[0], x48[0])]);
									t281 = R([vandq_u32(t281[0], t283[0])]);
									if !any(&t281) { break; }
									let mut t284 = Z1;
									let t285: R<1>;
									let t286 = bits(&t281);
									if t286.count_ones() <= 2 {
										let mut t287 = [0u32; 16];
										let mut t288 = t286;
										while t288 != 0 {
											let j = t288.trailing_zeros() as usize;
											t288 &= t288 - 1;
											let t289 = i096ef74dacac9ace(l, lid0, splat(u32::MAX), x11, x14, x18, x47, x49);
											t287[j] = vgetq_lane_u32::<0>(t289[0]);
										}
										t285 = core::mem::transmute::<[u32; 16], R<1>>(t287);
									} else {
										t285 = i096ef74dacac9ace(l, lid0, t281, x11, x14, x18, x47, x49);
									}
									x50 = t285;
									let t290: R<1> = R([vceqq_u32(x50[0], t11[0])]);
									let t291: R<1> = R([vbicq_u32(t281[0], t290[0])]);
									let mut t292: R<1> = t290;
									if any(&t291) {
										let t293: R<1>;
										let t294 = bits(&t291);
										if t294.count_ones() <= 2 {
											let t295 = core::mem::transmute::<R<1>, [u32; 16]>(x50);
											let mut t296 = [0u32; 16];
											let mut t297 = t294;
											while t297 != 0 {
												let j = t297.trailing_zeros() as usize;
												t297 &= t297 - 1;
												let t298 = ieb757ecdd52abe18(l, lid0, splat(u32::MAX), x11, x14, x18, x47, x49, t295[j]);
												t296[j] = vgetq_lane_u32::<0>(t298[0]);
											}
											t293 = core::mem::transmute::<[u32; 16], R<1>>(t296);
										} else {
											t293 = idb18e8f67e48f0a9(l, lid0, t291, x11, x14, x18, x47, x49, x50);
										}
										let t299: R<1> = R([vmvnq_u32(t293[0])]);
										t292 = R([vbslq_u32(t291[0], t299[0], t292[0])]);
									}
									let t300: R<1> = R([vandq_u32(t281[0], t292[0])]);
									if any(&t300) {
										t284 = R([vorrq_u32(t284[0], t300[0])]);
									}
									let t301: R<1> = R([vbicq_u32(vandq_u32(t281[0], live[0]), t284[0])]);
									if any(&t301) {
										let t302 = splat(1u32);
										let t303: R<1> = R([vsubq_u32(x50[0], t302[0])]);
										let t304 = splat(255u32);
										x51 = R([vandq_u32(t303[0], t304[0])]);
										let t305: R<1>;
										let t306 = bits(&t301);
										if t306.count_ones() <= 2 {
											let t307 = core::mem::transmute::<R<1>, [u32; 16]>(x32);
											let mut t308 = [0u32; 16];
											let mut t309 = t306;
											while t309 != 0 {
												let j = t309.trailing_zeros() as usize;
												t309 &= t309 - 1;
												let t310 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t307[j]);
												t308[j] = t310;
											}
											t305 = core::mem::transmute::<[u32; 16], R<1>>(t308);
										} else {
											t305 = i6014be497089977a(l, lid0, t301, x32);
										}
										let t311: R<1> = R([vaddq_u32(t305[0], t134[0])]);
										let t312 = splat(20u32);
										let t313: R<1> = R([vmulq_u32(t312[0], x45[0])]);
										x52 = R([vaddq_u32(t311[0], t313[0])]);
										let t314 = splat(5u32);
										let t315: R<1> = R([vaddq_u32(t314[0], x51[0])]);
										let t316 = ix_on(t301, t315);
										let t317 = arg1 as *const u32;
										let mut t318 = Z1;
										let t319 = words1(t316);
										t318 = ldj_u32(|j| t317.add(t319[j] as usize) as *const u8);
										let t320: R<2>;
										let t321 = bits(&t301);
										if t321.count_ones() <= 2 {
											let t322 = core::mem::transmute::<R<1>, [u32; 16]>(t318);
											let mut t323 = [0u32; 32];
											let mut t324 = t321;
											while t324 != 0 {
												let j = t324.trailing_zeros() as usize;
												t324 &= t324 - 1;
												let t325 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t322[j]);
												let t326: u64 = t325 as usize as u64;
												t323[j] = t326 as u32;
												t323[16 + j] = (t326 >> 32) as u32;
											}
											t320 = core::mem::transmute::<[u32; 32], R<2>>(t323);
										} else {
											let t327 = splat64(arg0 as usize as u64);
											t320 = i24e21c856eda1733(l, lid0, t301, t327, t318);
										}
										x53 = t320;
										let t328 = addrs_w(x53, t301);
										let t329: R<1>;
										let t330 = bits(&t301);
										if t330.count_ones() <= 2 {
											let t331 = core::mem::transmute::<R<2>, [u32; 32]>(x53);
											let mut t332 = [0u32; 16];
											let mut t333 = t330;
											while t333 != 0 {
												let j = t333.trailing_zeros() as usize;
												t333 &= t333 - 1;
												let t334 = i9d717b69ec7f538a(l, lid0, splat(u32::MAX), ((t331[16 + j] as u64) << 32 | t331[j] as u64) as usize as *const u8);
												t332[j] = if t334 { u32::MAX } else { 0 };
											}
											t329 = core::mem::transmute::<[u32; 16], R<1>>(t332);
										} else {
											t329 = i4b7806d9e7fd4f05(l, lid0, t301, x53);
										}
										let mut t335 = Z1;
										let t336: R<1> = R([vandq_u32(t301[0], t329[0])]);
										let t337: R<1> = R([vbicq_u32(t301[0], t329[0])]);
										{
											let t338 = x53 + splat64(332u64);
											let t339: [usize; 16] = core::array::from_fn(|j| t328[j].wrapping_add(332u64 as u64 as usize));
											let t340 = ldj_u32(|j| (t339[j] as *const u8) as *const u8);
											t335 = R([vbslq_u32(t336[0], t340[0], t335[0])]);
										}
										{
											t335 = R([vbslq_u32(t337[0], t11[0], t335[0])]);
										}
										x54 = t335;
										x55 = t117;
										let mut t341 = t301;
										loop {
											let t342 = bits(&t341);
											if t342.count_ones() <= 2 {
												let mut t343 = t342;
												while t343 != 0 {
													let j = t343.trailing_zeros() as usize;
													t343 &= t343 - 1;
													let t344 = core::mem::transmute::<R<1>, [u32; 16]>(x54);
													let mut x54_j: u32 = t344[j];
													let t345 = core::mem::transmute::<R<1>, [u32; 16]>(x55);
													let mut x55_j: u32 = t345[j];
													loop {
														if !(x55_j < 2u32.wrapping_mul(x54_j)) { break; }
														x55_j = x55_j.wrapping_mul(2u32);
													}
													let mut t346 = words1(x55);
													t346[j] = x55_j as u32;
													x55 = regs1(t346);
												}
												break;
											}
											let t347 = splat(2u32);
											let t348: R<1> = R([vmulq_u32(t347[0], x54[0])]);
											let t349: R<1> = R([vcltq_u32(x55[0], t348[0])]);
											t341 = R([vandq_u32(t341[0], t349[0])]);
											if !any(&t341) { break; }
											let t350: R<1> = R([vmulq_u32(x55[0], t347[0])]);
											x55 = R([vbslq_u32(t341[0], t350[0], x55[0])]);
										}
										let t351: R<1> = R([vaddq_u32(x52[0], t11[0])]);
										let t352: R<1> = R([t351[0]]);
										let t353 = x43 + cat_w(t352, Z1);
										sta_u32(t353, t301, x51);
										let t354: R<1> = R([vsubq_u32(x50[0], t302[0])]);
										let t355: R<1> = R([vshlq_u32(t354[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
										let t356: R<1> = R([vaddq_u32(x52[0], t134[0])]);
										let t357: R<1> = R([t356[0]]);
										let t358 = x43 + cat_w(t357, Z1);
										sta_u32(t358, t301, t355);
										let t359: R<1> = R([vaddq_u32(x52[0], t223[0])]);
										let t360: R<1> = R([t359[0]]);
										let t361 = x43 + cat_w(t360, Z1);
										sta_u32(t361, t301, x55);
										let t362 = splat(12u32);
										let t363: R<1> = R([vaddq_u32(x52[0], t362[0])]);
										let t364: R<1> = R([t363[0]]);
										let t365 = x43 + cat_w(t364, Z1);
										sta_u32(t365, t301, x46);
										let t366: R<1> = R([vmulq_u32(t134[0], x55[0])]);
										let t367: R<1> = R([vaddq_u32(x46[0], t366[0])]);
										let t368: R<1> = R([vaddq_u32(x52[0], t117[0])]);
										let t369: R<1> = R([t368[0]]);
										let t370 = x43 + cat_w(t369, Z1);
										sta_u32(t370, t301, t367);
										x56 = 0u32;
										let mut t371 = t301;
										loop {
											let t372 = splat(x56);
											let t373: R<1> = R([vcltq_u32(t372[0], x55[0])]);
											t371 = R([vandq_u32(t371[0], t373[0])]);
											if !any(&t371) { break; }
											let t374 = splat(4u32.wrapping_mul(x56));
											let t375: R<1> = R([vaddq_u32(x46[0], t374[0])]);
											let t376: R<1> = R([t375[0]]);
											let t377 = x43 + cat_w(t376, Z1);
											sta_u32(t377, t371, t11);
											let t378: R<1> = R([vandq_u32(t371[0], live[0])]);
											let t379 = x56;
											x56 = x56.wrapping_add(1u32);
										}
										let t380: R<1> = R([vaddq_u32(x55[0], x54[0])]);
										let t381: R<1> = R([vmulq_u32(t134[0], t380[0])]);
										let t382: R<1> = R([vaddq_u32(x46[0], t381[0])]);
										x46 = R([vbslq_u32(t301[0], t382[0], x46[0])]);
										let t383 = x45;
										x45 = R([vsubq_u32(x45[0], t301[0])]);
									}
									let t384: R<1> = R([vandq_u32(t281[0], live[0])]);
									let t385 = x49;
									x49 = x49.wrapping_add(1u32);
								}
								let t386 = x47;
								x47 = x47.wrapping_add(1u32);
							}
							let t387 = bits(&t231);
							if t387 != 0 {
							    let j = 31 - t387.leading_zeros() as usize;
							    (x25.wrapping_add(360usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x32)[j]);
							}
						}
					}
				}
			}
			if any(&live) {
				x57 = 0u32;
				let mut t388 = live;
				loop {
					let t389 = splat(if x57 < 8u32 { u32::MAX } else { 0 });
					t388 = R([vandq_u32(t388[0], t389[0])]);
					if !any(&t388) { break; }
					let mut t390 = Z1;
					x58 = t11;
					x59 = 0u32;
					loop {
						if !(x59 < x19) { break; }
						x60 = ib39f284181e0e540(l, lid0, t388, arg0, x11, x12, x13, x14, t14.as_ptr(), x15, x16, x59, x17, x18);
						let t391 = splat(4294967295u32);
						let t392: R<1> = R([vcneq_u32(x60[0], t391[0])]);
						let t393: R<1> = R([vandq_u32(t388[0], t392[0])]);
						let mut t394: R<1> = t392;
						if any(&t393) {
							let t395: R<1>;
							let t396 = bits(&t393);
							if t396.count_ones() <= 2 {
								let mut t397 = [0u32; 16];
								let mut t398 = t396;
								while t398 != 0 {
									let j = t398.trailing_zeros() as usize;
									t398 &= t398 - 1;
									let t399 = i0af45443a29043b6(l, lid0, splat(u32::MAX), x11, x14, x15, x59, x17);
									t397[j] = vgetq_lane_u32::<0>(t399[0]);
								}
								t395 = core::mem::transmute::<[u32; 16], R<1>>(t397);
							} else {
								t395 = i0af45443a29043b6(l, lid0, t393, x11, x14, x15, x59, x17);
							}
							let t400 = splat(x57);
							let t401: R<1> = R([vceqq_u32(t395[0], t400[0])]);
							t394 = R([vbslq_u32(t393[0], t401[0], t394[0])]);
						}
						let t402: R<1> = R([vandq_u32(t388[0], t394[0])]);
						if any(&t402) {
							let t403: R<1>;
							let t404 = bits(&t402);
							if t404.count_ones() <= 2 {
								let t405 = core::mem::transmute::<R<1>, [u32; 16]>(x60);
								let mut t406 = [0u32; 16];
								let mut t407 = t404;
								while t407 != 0 {
									let j = t407.trailing_zeros() as usize;
									t407 &= t407 - 1;
									let t408 = i99d65954ff583573(l, lid0, splat(u32::MAX), x16, t405[j]);
									t406[j] = t408;
								}
								t403 = core::mem::transmute::<[u32; 16], R<1>>(t406);
							} else {
								t403 = i13a2fef9f00fbee4(l, lid0, t402, x16, x60);
							}
							let t409: R<1> = R([vaddq_u32(x58[0], t403[0])]);
							x58 = R([vbslq_u32(t402[0], t409[0], x58[0])]);
						}
						let t410 = x59;
						x59 = x59.wrapping_add(1u32);
					}
					let t411: R<1> = R([vceqq_u32(x58[0], t11[0])]);
					let t412: R<1> = R([vandq_u32(t388[0], t411[0])]);
					if any(&t412) {
						t390 = R([vorrq_u32(t390[0], t412[0])]);
					}
					let t413: R<1> = R([vbicq_u32(vandq_u32(t388[0], live[0]), t390[0])]);
					if any(&t413) {
						let t414: R<2>;
						let t415 = bits(&t413);
						if t415.count_ones() <= 2 {
							let mut t416 = [0u32; 32];
							let mut t417 = t415;
							while t417 != 0 {
								let j = t417.trailing_zeros() as usize;
								t417 &= t417 - 1;
								let t418: u32 = (arg1.wrapping_add((5u32.wrapping_add(x57) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t419 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t418);
								let t420: u64 = t419 as usize as u64;
								t416[j] = t420 as u32;
								t416[16 + j] = (t420 >> 32) as u32;
							}
							t414 = core::mem::transmute::<[u32; 32], R<2>>(t416);
						} else {
							let t421: u32 = (arg1.wrapping_add((5u32.wrapping_add(x57) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t422 = i23fa898e87babca6(l, lid0, t413, arg0, t421);
							t414 = splat64(t422 as usize as u64);
						}
						x61 = i5867f467bf142651(l, lid0, t413, t414, x58);
						let t423 = splat(4294967295u32);
						let t424: R<1> = R([vceqq_u32(x61[0], t423[0])]);
						let mut t425 = Z1;
						let t426: R<1> = R([vandq_u32(t413[0], t424[0])]);
						let t427: R<1> = R([vbicq_u32(t413[0], t424[0])]);
						{
							let t428 = splat(268435455u32);
							t425 = R([vbslq_u32(t426[0], t428[0], t425[0])]);
						}
						{
							t425 = R([vbslq_u32(t427[0], x61[0], t425[0])]);
						}
						x62 = t425;
						x63 = 0u32;
						let mut t429 = t413;
						loop {
							let t430 = splat(if x63 < x19 { u32::MAX } else { 0 });
							t429 = R([vandq_u32(t429[0], t430[0])]);
							if !any(&t429) { break; }
							let mut t431 = Z1;
							x64 = ib39f284181e0e540(l, lid0, t429, arg0, x11, x12, x13, x14, t14.as_ptr(), x15, x16, x63, x17, x18);
							let t432: R<1> = R([vceqq_u32(x64[0], t423[0])]);
							let t433: R<1> = R([vbicq_u32(t429[0], t432[0])]);
							let mut t434: R<1> = t432;
							if any(&t433) {
								let t435: R<1>;
								let t436 = bits(&t433);
								if t436.count_ones() <= 2 {
									let mut t437 = [0u32; 16];
									let mut t438 = t436;
									while t438 != 0 {
										let j = t438.trailing_zeros() as usize;
										t438 &= t438 - 1;
										let t439 = i0af45443a29043b6(l, lid0, splat(u32::MAX), x11, x14, x15, x63, x17);
										t437[j] = vgetq_lane_u32::<0>(t439[0]);
									}
									t435 = core::mem::transmute::<[u32; 16], R<1>>(t437);
								} else {
									t435 = i0af45443a29043b6(l, lid0, t433, x11, x14, x15, x63, x17);
								}
								let t440 = splat(x57);
								let t441: R<1> = R([vcneq_u32(t435[0], t440[0])]);
								t434 = R([vbslq_u32(t433[0], t441[0], t434[0])]);
							}
							let t442: R<1> = R([vbicq_u32(t429[0], t434[0])]);
							let mut t443: R<1> = t434;
							if any(&t442) {
								let t444: R<1>;
								let t445 = bits(&t442);
								if t445.count_ones() <= 2 {
									let t446 = core::mem::transmute::<R<1>, [u32; 16]>(x64);
									let mut t447 = [0u32; 16];
									let mut t448 = t445;
									while t448 != 0 {
										let j = t448.trailing_zeros() as usize;
										t448 &= t448 - 1;
										let t449 = i99d65954ff583573(l, lid0, splat(u32::MAX), x16, t446[j]);
										t447[j] = t449;
									}
									t444 = core::mem::transmute::<[u32; 16], R<1>>(t447);
								} else {
									t444 = i13a2fef9f00fbee4(l, lid0, t442, x16, x64);
								}
								let t450: R<1> = R([vceqq_u32(t444[0], t11[0])]);
								t443 = R([vbslq_u32(t442[0], t450[0], t443[0])]);
							}
							let t451: R<1> = R([vandq_u32(t429[0], t443[0])]);
							if any(&t451) {
								t431 = R([vorrq_u32(t431[0], t451[0])]);
							}
							let t452: R<1> = R([vbicq_u32(vandq_u32(t429[0], live[0]), t431[0])]);
							if any(&t452) {
								let t453 = splat(4u32);
								let t454: R<1> = R([vmulq_u32(t453[0], x64[0])]);
								let t455 = splat(3u32);
								let t456: R<1> = R([vaddq_u32(t454[0], t455[0])]);
								let t457: R<1> = R([vmulq_u32(t453[0], t456[0])]);
								let t458 = splat(384u32);
								let t459: R<1> = R([vaddq_u32(t458[0], t457[0])]);
								let t460 = words1(t459);
								stj_u32(t452, x62, |j| (x16 as *mut u8).add(t460[j] as usize * 1));
								let t461 = splat(268435455u32);
								let t462: R<1> = R([vcneq_u32(x62[0], t461[0])]);
								let t463: R<1> = R([vandq_u32(t452[0], t462[0])]);
								if any(&t463) {
									let t464: R<1>;
									let t465 = bits(&t463);
									if t465.count_ones() <= 2 {
										let t466 = core::mem::transmute::<R<1>, [u32; 16]>(x64);
										let mut t467 = [0u32; 16];
										let mut t468 = t465;
										while t468 != 0 {
											let j = t468.trailing_zeros() as usize;
											t468 &= t468 - 1;
											let t469 = i99d65954ff583573(l, lid0, splat(u32::MAX), x16, t466[j]);
											t467[j] = t469;
										}
										t464 = core::mem::transmute::<[u32; 16], R<1>>(t467);
									} else {
										t464 = i13a2fef9f00fbee4(l, lid0, t463, x16, x64);
									}
									let t470: R<1> = R([vaddq_u32(x62[0], t464[0])]);
									x62 = R([vbslq_u32(t463[0], t470[0], x62[0])]);
									let t471: R<1>;
									let t472 = bits(&t463);
									if t472.count_ones() <= 2 {
										let t473 = core::mem::transmute::<R<1>, [u32; 16]>(x64);
										let mut t474 = [0u32; 16];
										let mut t475 = t472;
										while t475 != 0 {
											let j = t475.trailing_zeros() as usize;
											t475 &= t475 - 1;
											let t476 = i99d65954ff583573(l, lid0, splat(u32::MAX), x16, t473[j]);
											t474[j] = t476;
										}
										t471 = core::mem::transmute::<[u32; 16], R<1>>(t474);
									} else {
										t471 = i13a2fef9f00fbee4(l, lid0, t463, x16, x64);
									}
									let t477: R<1> = R([t471[0]]);
									let t478 = x22 + cat_w(t477, Z1);
									x22 = R(core::array::from_fn(|r| vbslq_u32(t463[0], t478[r], x22[r])));
								}
							}
							let t479: R<1> = R([vandq_u32(t429[0], live[0])]);
							let t480 = x63;
							x63 = x63.wrapping_add(1u32);
						}
					}
					let t481: R<1> = R([vandq_u32(t388[0], live[0])]);
					let t482 = x57;
					x57 = x57.wrapping_add(1u32);
				}
				x65 = 0u32;
				let mut t483 = live;
				loop {
					let t484 = splat(if x65 < x19 { u32::MAX } else { 0 });
					t483 = R([vandq_u32(t483[0], t484[0])]);
					if !any(&t483) { break; }
					let mut t485 = Z1;
					let t486: R<1>;
					let t487 = bits(&t483);
					if t487.count_ones() <= 2 {
						let mut t488 = [0u32; 16];
						let mut t489 = t487;
						while t489 != 0 {
							let j = t489.trailing_zeros() as usize;
							t489 &= t489 - 1;
							let t490 = i5e0933b11dac0683(l, lid0, splat(u32::MAX), x11, x14, x15, x65, x17, x18);
							t488[j] = vgetq_lane_u32::<0>(t490[0]);
						}
						t486 = core::mem::transmute::<[u32; 16], R<1>>(t488);
					} else {
						t486 = i5e0933b11dac0683(l, lid0, t483, x11, x14, x15, x65, x17, x18);
					}
					let t491 = splat(4294967295u32);
					let t492: R<1> = R([vceqq_u32(t486[0], t491[0])]);
					let t493: R<1> = R([vbicq_u32(t483[0], t492[0])]);
					let mut t494: R<1> = t492;
					if any(&t493) {
						let t495: R<1>;
						let t496 = bits(&t493);
						if t496.count_ones() <= 2 {
							let mut t497 = [0u32; 16];
							let mut t498 = t496;
							while t498 != 0 {
								let j = t498.trailing_zeros() as usize;
								t498 &= t498 - 1;
								let t499 = i024f2b6bfc85a9a8(l, lid0, splat(u32::MAX), x11, x14, x15, x65, x17);
								t497[j] = vgetq_lane_u32::<0>(t499[0]);
							}
							t495 = core::mem::transmute::<[u32; 16], R<1>>(t497);
						} else {
							t495 = i024f2b6bfc85a9a8(l, lid0, t493, x11, x14, x15, x65, x17);
						}
						let t500: R<1> = R([vmvnq_u32(t495[0])]);
						t494 = R([vbslq_u32(t493[0], t500[0], t494[0])]);
					}
					let t501: R<1> = R([vandq_u32(t483[0], t494[0])]);
					if any(&t501) {
						t485 = R([vorrq_u32(t485[0], t501[0])]);
					}
					let t502: R<1> = R([vbicq_u32(vandq_u32(t483[0], live[0]), t485[0])]);
					if any(&t502) {
						let t503 = splat(1610612736u32);
						let t504: R<1> = R([vorrq_u32(t503[0], x24[0])]);
						let t505: R<1>;
						let t506 = bits(&t502);
						if t506.count_ones() <= 2 {
							let mut t507 = [0u32; 16];
							let mut t508 = t506;
							while t508 != 0 {
								let j = t508.trailing_zeros() as usize;
								t508 &= t508 - 1;
								let t509 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x15, x65, 3u32);
								t507[j] = t509;
							}
							t505 = core::mem::transmute::<[u32; 16], R<1>>(t507);
						} else {
							let t510 = ida1ddee9d697f8f3(l, lid0, t502, x15, x65, 3u32);
							t505 = splat(t510);
						}
						let t511 = words1(t505);
						stj_u32(t502, t504, |j| (x15 as *mut u8).add(t511[j] as usize * 1));
						let t512 = x24;
						x24 = R([vsubq_u32(x24[0], t502[0])]);
					}
					let t513: R<1> = R([vandq_u32(t483[0], live[0])]);
					let t514 = x65;
					x65 = x65.wrapping_add(1u32);
				}
				let t515 = bits(&live);
				if t515 != 0 {
				    let j = 31 - t515.leading_zeros() as usize;
				    (x25.wrapping_add(320usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x24)[j]);
				}
				x66 = 0u32;
				let mut t516 = live;
				loop {
					let t517 = splat(if x66 < 8u32 { u32::MAX } else { 0 });
					t516 = R([vandq_u32(t516[0], t517[0])]);
					if !any(&t516) { break; }
					let mut t518 = Z1;
					x67 = t11;
					x68 = 0u32;
					loop {
						if !(x68 < x19) { break; }
						let t519: R<1>;
						let t520 = bits(&t516);
						if t520.count_ones() <= 2 {
							let mut t521 = [0u32; 16];
							let mut t522 = t520;
							while t522 != 0 {
								let j = t522.trailing_zeros() as usize;
								t522 &= t522 - 1;
								let t523 = i5e0933b11dac0683(l, lid0, splat(u32::MAX), x11, x14, x15, x68, x17, x18);
								t521[j] = vgetq_lane_u32::<0>(t523[0]);
							}
							t519 = core::mem::transmute::<[u32; 16], R<1>>(t521);
						} else {
							t519 = i5e0933b11dac0683(l, lid0, t516, x11, x14, x15, x68, x17, x18);
						}
						let t524 = splat(x66);
						let t525: R<1> = R([vceqq_u32(t519[0], t524[0])]);
						let t526: R<1> = R([vandq_u32(t516[0], t525[0])]);
						let mut t527: R<1> = t525;
						if any(&t526) {
							let t528: R<1>;
							let t529 = bits(&t526);
							if t529.count_ones() <= 2 {
								let mut t530 = [0u32; 16];
								let mut t531 = t529;
								while t531 != 0 {
									let j = t531.trailing_zeros() as usize;
									t531 &= t531 - 1;
									let t532 = i024f2b6bfc85a9a8(l, lid0, splat(u32::MAX), x11, x14, x15, x68, x17);
									t530[j] = vgetq_lane_u32::<0>(t532[0]);
								}
								t528 = core::mem::transmute::<[u32; 16], R<1>>(t530);
							} else {
								t528 = i024f2b6bfc85a9a8(l, lid0, t526, x11, x14, x15, x68, x17);
							}
							let t533: R<1> = R([vmvnq_u32(t528[0])]);
							t527 = R([vbslq_u32(t526[0], t533[0], t527[0])]);
						}
						let t534: R<1> = R([vandq_u32(t516[0], t527[0])]);
						{
							let t535 = x67;
							x67 = R([vsubq_u32(x67[0], t534[0])]);
						}
						let t536 = x68;
						x68 = x68.wrapping_add(1u32);
					}
					let t537: R<1> = R([vceqq_u32(x67[0], t11[0])]);
					let t538: R<1> = R([vandq_u32(t516[0], t537[0])]);
					if any(&t538) {
						t518 = R([vorrq_u32(t518[0], t538[0])]);
					}
					let t539: R<1> = R([vbicq_u32(vandq_u32(t516[0], live[0]), t518[0])]);
					if any(&t539) {
						let t540: R<2>;
						let t541 = bits(&t539);
						if t541.count_ones() <= 2 {
							let mut t542 = [0u32; 32];
							let mut t543 = t541;
							while t543 != 0 {
								let j = t543.trailing_zeros() as usize;
								t543 &= t543 - 1;
								let t544: u32 = (arg1.wrapping_add((5u32.wrapping_add(x66) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t545 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t544);
								let t546: u64 = t545 as usize as u64;
								t542[j] = t546 as u32;
								t542[16 + j] = (t546 >> 32) as u32;
							}
							t540 = core::mem::transmute::<[u32; 32], R<2>>(t542);
						} else {
							let t547: u32 = (arg1.wrapping_add((5u32.wrapping_add(x66) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t548 = i23fa898e87babca6(l, lid0, t539, arg0, t547);
							t540 = splat64(t548 as usize as u64);
						}
						x69 = i5867f467bf142651(l, lid0, t539, t540, x67);
						let t549 = splat(4294967295u32);
						let t550: R<1> = R([vceqq_u32(x69[0], t549[0])]);
						let mut t551 = Z1;
						let t552: R<1> = R([vandq_u32(t539[0], t550[0])]);
						let t553: R<1> = R([vbicq_u32(t539[0], t550[0])]);
						{
							let t554 = splat(268435455u32);
							t551 = R([vbslq_u32(t552[0], t554[0], t551[0])]);
						}
						{
							t551 = R([vbslq_u32(t553[0], x69[0], t551[0])]);
						}
						x70 = t551;
						x71 = 0u32;
						let mut t555 = t539;
						loop {
							let t556 = splat(if x71 < x19 { u32::MAX } else { 0 });
							t555 = R([vandq_u32(t555[0], t556[0])]);
							if !any(&t555) { break; }
							let mut t557 = Z1;
							let t558: R<1>;
							let t559 = bits(&t555);
							if t559.count_ones() <= 2 {
								let mut t560 = [0u32; 16];
								let mut t561 = t559;
								while t561 != 0 {
									let j = t561.trailing_zeros() as usize;
									t561 &= t561 - 1;
									let t562 = i5e0933b11dac0683(l, lid0, splat(u32::MAX), x11, x14, x15, x71, x17, x18);
									t560[j] = vgetq_lane_u32::<0>(t562[0]);
								}
								t558 = core::mem::transmute::<[u32; 16], R<1>>(t560);
							} else {
								t558 = i5e0933b11dac0683(l, lid0, t555, x11, x14, x15, x71, x17, x18);
							}
							let t563 = splat(x66);
							let t564: R<1> = R([vcneq_u32(t558[0], t563[0])]);
							let t565: R<1> = R([vbicq_u32(t555[0], t564[0])]);
							let mut t566: R<1> = t564;
							if any(&t565) {
								let t567: R<1>;
								let t568 = bits(&t565);
								if t568.count_ones() <= 2 {
									let mut t569 = [0u32; 16];
									let mut t570 = t568;
									while t570 != 0 {
										let j = t570.trailing_zeros() as usize;
										t570 &= t570 - 1;
										let t571 = i024f2b6bfc85a9a8(l, lid0, splat(u32::MAX), x11, x14, x15, x71, x17);
										t569[j] = vgetq_lane_u32::<0>(t571[0]);
									}
									t567 = core::mem::transmute::<[u32; 16], R<1>>(t569);
								} else {
									t567 = i024f2b6bfc85a9a8(l, lid0, t565, x11, x14, x15, x71, x17);
								}
								t566 = R([vbslq_u32(t565[0], t567[0], t566[0])]);
							}
							let t572: R<1> = R([vandq_u32(t555[0], t566[0])]);
							if any(&t572) {
								t557 = R([vorrq_u32(t557[0], t572[0])]);
							}
							let t573: R<1> = R([vbicq_u32(vandq_u32(t555[0], live[0]), t557[0])]);
							if any(&t573) {
								let t574 = splat(1610612736u32);
								let t575: R<1> = R([vorrq_u32(t574[0], x70[0])]);
								let t576: R<1>;
								let t577 = bits(&t573);
								if t577.count_ones() <= 2 {
									let mut t578 = [0u32; 16];
									let mut t579 = t577;
									while t579 != 0 {
										let j = t579.trailing_zeros() as usize;
										t579 &= t579 - 1;
										let t580 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x15, x71, 3u32);
										t578[j] = t580;
									}
									t576 = core::mem::transmute::<[u32; 16], R<1>>(t578);
								} else {
									let t581 = ida1ddee9d697f8f3(l, lid0, t573, x15, x71, 3u32);
									t576 = splat(t581);
								}
								let t582 = words1(t576);
								stj_u32(t573, t575, |j| (x15 as *mut u8).add(t582[j] as usize * 1));
								let t583 = splat(268435455u32);
								let t584: R<1> = R([vcneq_u32(x70[0], t583[0])]);
								let t585: R<1> = R([vandq_u32(t573[0], t584[0])]);
								{
									let t586 = x70;
									x70 = R([vsubq_u32(x70[0], t585[0])]);
									let t587 = x22 + splat64(1u64);
									let t588 = x22;
									x22 = R(core::array::from_fn(|r| vbslq_u32(t585[0], t587[r], x22[r])));
								}
							}
							let t589: R<1> = R([vandq_u32(t555[0], live[0])]);
							let t590 = x71;
							x71 = x71.wrapping_add(1u32);
						}
					}
					let t591: R<1> = R([vandq_u32(t516[0], live[0])]);
					let t592 = x66;
					x66 = x66.wrapping_add(1u32);
				}
				let t593 = splat64((x25.wrapping_add(344usize) as *const u64).read_unaligned()) + x22;
				let t594 = core::mem::transmute::<R<2>, [u32; 32]>(t593);
				let t595 = bits(&live);
				if t595 != 0 { let j = 31 - t595.leading_zeros() as usize; (x25.wrapping_add(344usize) as *mut u64).write_unaligned((t594[16 + j] as u64) << 32 | t594[j] as u64); }
			}
		}
	}
}

/// `wave_join_scan_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6546d5ced39b7cf6(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(16u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 16];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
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
		x17 = ibdb7485fa58ac7c8(l, lid0, live, x11);
		x18 = (arg2 as *const u32).read_unaligned();
		x19 = 0u32;
		't11: loop {
			if !(x19 < x13) { break; }
			't12: {
				let t13 = ida1ddee9d697f8f3(l, lid0, live, x12, x19, 3u32);
				x20 = (x12.wrapping_add((t13 as u64) as usize) as *const u32).read_unaligned();
				if (((x20).wrapping_shr((28u32) as u32)) != (2u32)) {
					break 't12;
				}
				let t14 = i72c8acca3779576b(l, lid0, live, x11, x12, x19, x18);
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
		let t21 = i13d2d51d43a9d28e(l, lid0, live, arg5, 4u32, t20);
		if !(t21) {
			return;
		}
		let t22: u64 = 384u32.wrapping_add(4u32.wrapping_mul(x17).wrapping_mul(x22.wrapping_add(x15))) as u64;
		let t23 = i13d2d51d43a9d28e(l, lid0, live, arg5, 7u32, t22);
		if !(t23) {
			return;
		}
		x23 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x24 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x25 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x26 = x21;
		x27 = x22;
		x28 = 0u32;
		't24: loop {
			if !(x28 < x13) { break; }
			't25: {
				let t26 = ida1ddee9d697f8f3(l, lid0, live, x12, x28, 3u32);
				x29 = (x12.wrapping_add((t26 as u64) as usize) as *const u32).read_unaligned();
				if (((x29).wrapping_shr((28u32) as u32)) != (2u32)) {
					break 't25;
				}
				let t27 = i72c8acca3779576b(l, lid0, live, x11, x12, x28, x18);
				if t27 {
					let t28 = ida1ddee9d697f8f3(l, lid0, live, x12, x28, 3u32);
					(x12.wrapping_add((t28 as u64) as usize) as *mut u32).write_unaligned(536870912u32 | x27);
					x27 = x27.wrapping_add(x29 & 268435455u32);
				} else {
					let t29 = ida1ddee9d697f8f3(l, lid0, live, x12, x28, 3u32);
					(x12.wrapping_add((t29 as u64) as usize) as *mut u32).write_unaligned(536870912u32 | x26);
					x26 = x26.wrapping_add(x29 & 268435455u32);
				}
			}
			let t30 = x28;
			x28 = x28.wrapping_add(1u32);
		}
		(x23.wrapping_add(320usize) as *mut u32).write_unaligned(x26);
		(x23.wrapping_add(324usize) as *mut u32).write_unaligned(x17);
		(x24.wrapping_add(320usize) as *mut u32).write_unaligned(x27);
		(x24.wrapping_add(324usize) as *mut u32).write_unaligned(x17);
		let mut t31: bool = 2u32 == 1u32;
		if !t31 {
			t31 = 2u32 == 2u32;
		}
		let mut t32: bool = t31;
		if !t32 {
			t32 = 2u32 == 3u32;
		}
		if t32 {
			(x25.wrapping_add(336usize) as *mut u64).write_unaligned((x25.wrapping_add(336usize) as *const u64).read_unaligned().wrapping_add(x16 as u64));
			if ((2u32) != (3u32)) {
				(x25.wrapping_add(328usize) as *mut u64).write_unaligned((x25.wrapping_add(328usize) as *const u64).read_unaligned().wrapping_add(x14 as u64));
			}
		}
	}
}

/// `consolidate_passes_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6564c6be76bafd7d(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_0: *const u8 = core::ptr::null();
	let mut x6_36: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if8f9aedd80c5c525(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	x6_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, x6_36);
	x7_0 = (t2.as_ptr() as *const *const u8).read_unaligned();
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = ia4a1ab86f8177c7b(l, lid0, live, x7_0, 12u32, x6_36);
	return res;
}

/// `i128_top`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i657546445d0f8f16(l: &Launch, lid0: u32, k: R<1>) -> [u8; 16] {
	let mut x0_0: u64 = 0;
	let mut x0_8: i64 = 0;
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	if !any(&live) { return res; }
	x0_0 = !0u64;
	x0_8 = 9223372036854775807i64;
	let mut t0 = [0u8; 16];
	(t0.as_mut_ptr().add(0) as *mut u64).write_unaligned(x0_0);
	(t0.as_mut_ptr().add(8) as *mut i64).write_unaligned(x0_8);
	res = (t0.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `own_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i658249f7e78aff5c(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(24u64 as usize) as *const u8, t1, 112);
	let t3: R<1> = R([vtstq_u32(t2[0], t2[0])]);
	let mut t4 = Z2;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 112);
		let t9 = ix_on(t5, t0);
		let t10 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t9, 112);
		let t11 = splat(4u32);
		let t12: R<1> = R([vmulq_u32(t11[0], x1[0])]);
		let t13: R<1> = R([vaddq_u32(t10[0], t12[0])]);
		let t14: R<1> = R([t13[0]]);
		let t15 = t8 + cat_w(t14, Z1);
		let t16 = lda_u32(t15, t5);
		let t17 = i42f72f4e50dbb2c3(l, lid0, t5, x0b.wrapping_add(32u64 as usize), x0i, t16, x2);
		t4 = R(core::array::from_fn(|r| vbslq_u32(t5[0], t17[r], t4[r])));
	}
	if any(&t6) {
		let t18 = ix_on(t6, t0);
		let t19 = ld_u64(x0b as *const u8, t18, 112);
		let t20 = ix_on(t6, t0);
		let t21 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t20, 112);
		let t22: R<2>;
		let t23 = bits(&t6);
		if t23.count_ones() <= 2 {
			let t24 = core::mem::transmute::<R<2>, [u32; 32]>(t19);
			let t25 = core::mem::transmute::<R<1>, [u32; 16]>(t21);
			let t26 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let t27 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t28 = [0u32; 32];
			let mut t29 = t23;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i7e5ffe48d8d65498(l, lid0, splat(u32::MAX), ((t24[16 + j] as u64) << 32 | t24[j] as u64) as usize as *const u8, t25[j], t26[j], t27[j]);
				t28[j] = vgetq_lane_u32::<0>(t30[0]);
				t28[16 + j] = vgetq_lane_u32::<0>(t30[1]);
			}
			t22 = core::mem::transmute::<[u32; 32], R<2>>(t28);
		} else {
			t22 = ic3bf9e2590c16834(l, lid0, t6, t19, t21, x1, x2);
		}
		t4 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t22[r], t4[r])));
	}
	res = t4;
	return res;
}

/// `ix_entry`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i65975e1788e362ae(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b.wrapping_add(216u64 as usize) as *const u8, t1, 304);
	let t3 = splat(112u32);
	let t4: R<1> = R([vaddq_u32(t2[0], t3[0])]);
	let t5 = splat64(x0 as usize as u64);
	let t6 = i9b1c3f4b861184ea(l, lid0, live, t5, t4, 8u32);
	let t7 = splat(120u32);
	let t8: R<1> = R([vmulq_u32(x2[0], t7[0])]);
	res = R([vaddq_u32(t6[0], t8[0])]);
	return res;
}

/// `layer_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i65bfa0175d23efec(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(72u64);
	let t1 = lda_u64(t0, live);
	i86173b322fc9a2a3(l, lid0, live, t1, 1u32);
	let t2 = x0 + splat64(64u64);
	let t3 = lda_u8(t2, live);
	let t4: R<1> = R([vtstq_u32(t3[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	if any(&t5) {
		let t6 = addrs_w(x0, t5);
		let t7 = ldj_u64(|j| (t6[j] as *const u8) as *const u8);
		let t8 = x0 + splat64(44u64);
		let t9: [usize; 16] = core::array::from_fn(|j| t6[j].wrapping_add(44u64 as u64 as usize));
		let t10 = ldj_u32(|j| (t9[j] as *const u8) as *const u8);
		let t11: R<1> = R([vsubq_u32(x1[0], t10[0])]);
		let t12: R<2>;
		let t13 = bits(&t5);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<2>, [u32; 32]>(t7);
			let t15 = core::mem::transmute::<R<1>, [u32; 16]>(t11);
			let t16 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let mut t17 = [0u32; 32];
			let mut t18 = t13;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t14[16 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j], t16[j]);
				let t20: u64 = t19 as u64;
				t17[j] = t20 as u32;
				t17[16 + j] = (t20 >> 32) as u32;
			}
			t12 = core::mem::transmute::<[u32; 32], R<2>>(t17);
		} else {
			t12 = ida10d64194e4ab8c(l, lid0, t5, t7, t11, x2);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t5[0], t12[r], res[r])));
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		let t21 = x0 + splat64(32u64);
		let t22 = lda_u64(t21, live);
		let t23 = eq64(t22, splat64(0u64));
		let t24: R<1> = R([vandq_u32(live[0], t23[0])]);
		if any(&t24) {
			let t25 = lda_u64(x0, t24);
			let t26: R<2>;
			let t27 = bits(&t24);
			if t27.count_ones() <= 2 {
				let t28 = core::mem::transmute::<R<2>, [u32; 32]>(t25);
				let t29 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
				let t30 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t31 = [0u32; 32];
				let mut t32 = t27;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					let t33 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), ((t28[16 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j], t30[j]);
					t31[j] = vgetq_lane_u32::<0>(t33[0]);
					t31[16 + j] = vgetq_lane_u32::<0>(t33[1]);
				}
				t26 = core::mem::transmute::<[u32; 32], R<2>>(t31);
			} else {
				t26 = ifcc406ae282bdf4e(l, lid0, t24, t25, x1, x2);
			}
			res = R(core::array::from_fn(|r| vbslq_u32(t24[0], t26[r], res[r])));
			live = R([vbicq_u32(live[0], t24[0])]);
		}
		if any(&live) {
			let t34 = x0 + splat64(40u64);
			let t35 = lda_u32(t34, live);
			let t36 = splat(2u32);
			let t37: R<1> = R([vceqq_u32(t35[0], t36[0])]);
			let mut t38 = Z2;
			let t39: R<1> = R([vandq_u32(live[0], t37[0])]);
			let t40: R<1> = R([vbicq_u32(live[0], t37[0])]);
			if any(&t39) {
				let t41 = x0 + splat64(32u64);
				let t42 = lda_u64(t41, t39);
				let t43 = x0 + splat64(44u64);
				let t44 = lda_u32(t43, t39);
				let t45: R<1> = R([vsubq_u32(x1[0], t44[0])]);
				let t46: R<2>;
				let t47 = bits(&t39);
				if t47.count_ones() <= 2 {
					let t48 = core::mem::transmute::<R<2>, [u32; 32]>(t42);
					let t49 = core::mem::transmute::<R<1>, [u32; 16]>(t45);
					let t50 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let mut t51 = [0u32; 32];
					let mut t52 = t47;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53 = i24e2a540df547c1d(l, lid0, splat(u32::MAX), ((t48[16 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8, t49[j], t50[j]);
						let t54: u64 = t53 as u64;
						t51[j] = t54 as u32;
						t51[16 + j] = (t54 >> 32) as u32;
					}
					t46 = core::mem::transmute::<[u32; 32], R<2>>(t51);
				} else {
					t46 = i6a907a1fd05b018b(l, lid0, t39, t42, t45, x2);
				}
				t38 = R(core::array::from_fn(|r| vbslq_u32(t39[0], t46[r], t38[r])));
			}
			if any(&t40) {
				let t55 = x0 + splat64(32u64);
				let t56 = lda_u64(t55, t40);
				let t57 = x0 + splat64(44u64);
				let t58 = lda_u32(t57, t40);
				let t59: R<1> = R([vsubq_u32(x1[0], t58[0])]);
				let t60: R<2>;
				let t61 = bits(&t40);
				if t61.count_ones() <= 2 {
					let t62 = core::mem::transmute::<R<2>, [u32; 32]>(t56);
					let t63 = core::mem::transmute::<R<1>, [u32; 16]>(t59);
					let t64 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
					let mut t65 = [0u32; 32];
					let mut t66 = t61;
					while t66 != 0 {
						let j = t66.trailing_zeros() as usize;
						t66 &= t66 - 1;
						let t67 = i9eed04bc3e56aedf(l, lid0, splat(u32::MAX), ((t62[16 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8, t63[j], t64[j]);
						let t68: u64 = t67 as u64;
						t65[j] = t68 as u32;
						t65[16 + j] = (t68 >> 32) as u32;
					}
					t60 = core::mem::transmute::<[u32; 32], R<2>>(t65);
				} else {
					t60 = i3875a2bc9f07d6cd(l, lid0, t40, t56, t59, x2);
				}
				t38 = R(core::array::from_fn(|r| vbslq_u32(t40[0], t60[r], t38[r])));
			}
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t38[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `fx_own`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i65c44fa4aefaaf28(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: *const u8, x2: R<1>) -> R<1> {
    let a0: u32 = (x1.wrapping_add(28usize) as *const u32).read_unaligned();
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i5fc9e3d704c246fd(l, lid0, live, x0, x2, 4u32);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vshlq_u32(x3[0], vdupq_n_s32(-3))]);
	let t3 = splat(a0);
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(t1[0], t4[0])]);
	let mut t6 = Z1;
	let t7: R<1> = R([vandq_u32(live[0], t5[0])]);
	let t8: R<1> = R([vbicq_u32(live[0], t5[0])]);
	{
		let t9: R<1> = R([vandq_u32(x3[0], vdupq_n_u32(7u32))]);
		t6 = R([vbslq_u32(t7[0], t9[0], t6[0])]);
	}
	{
		t6 = R([vbslq_u32(t8[0], t0[0], t6[0])]);
	}
	res = t6;
	return res;
}

/// `ukl_sg_shuffle_xor_u64`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i662b0223043f9759(l: &Launch, lid0: u32, x0: R<2>, x1: u32) -> R<2> {
	let [mut x2, mut x3] = [Z1; 2];
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	let t0: R<1> = R([x0[0]]);
	x2 = ic75f83983a7ac625(l, lid0, t0, x1);
	let t1 = shr64(x0, 32u64 as u32);
	let t2: R<1> = R([t1[0]]);
	x3 = ic75f83983a7ac625(l, lid0, t2, x1);
	let t3: R<1> = R([x3[0]]);
	let t4 = shl64(cat_w(t3, Z1), 32u64 as u32);
	let t5: R<1> = R([x2[0]]);
	res = t4 | cat_w(t5, Z1);
	return res;
}

/// `ch_rules`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i66cbcdea38c251b5(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8) -> u32 {
    let a0: u64 = (x1 as *const u64).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = if6753cef51633a2d(l, lid0, live, a0);
	let t1: u32;
	if ((t0) == (4294967295u32)) {
		t1 = 0u32;
	} else {
		let t2 = if6753cef51633a2d(l, lid0, live, a0);
		t1 = i79a67b89af92e6ed(l, lid0, live, arg0, t2);
	}
	res = t1;
	return res;
}

/// `delta_key_col`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i67207689baed5b99(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> bool {
	let mut x2: *const u8 = core::ptr::null();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x2 = x0.wrapping_add(344usize);
	if ((x1) >= ((x2.wrapping_add(0usize) as *const u32).read_unaligned())) {
		res = 0i32 != 0;
		return res;
	}
	if (((((x2.wrapping_add(48usize) as *const u8).read_unaligned()) as u32)) == (x1)) {
		res = 1i32 != 0;
		return res;
	}
	x3 = (x2.wrapping_add(24usize) as *const u32).read_unaligned();
	x4 = 0u32;
	't0: loop {
		let mut t1: bool = x4 < x3;
		if t1 {
			t1 = x4 < 4u32;
		}
		if !t1 { break; }
		x5 = x2.wrapping_add(64usize).wrapping_add((x4.wrapping_mul(16u32) as u64) as usize);
		let mut t2: bool = (x5.wrapping_add(4usize) as *const u32).read_unaligned() > 0u32;
		if t2 {
			t2 = ((x5.wrapping_add(8usize) as *const u8).read_unaligned() as u32) == x1;
		}
		if t2 {
			res = 1i32 != 0;
			return res;
		}
		let t3 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	res = 0i32 != 0;
	return res;
}

/// `sk_zigzag`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6754608daadf64a0(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = shl64(x0, 1i64 as u32);
	let t1 = sar64(x0, 63i64 as u32);
	res = t0 ^ t1;
	return res;
}

/// `rec_a`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i677e160a51be405f(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t1, 184);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(88u64 as usize) as *const u8, t3, 184);
	let t5: R<1> = R([vmulq_u32(x1[0], t4[0])]);
	let t6: R<1> = R([vaddq_u32(t5[0], x2[0])]);
	let t7 = splat(6u32);
	let t8: R<1> = R([vmulq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([vaddq_u32(t8[0], x3[0])]);
	let t10 = splat(64u32);
	let t11: R<1> = R([vmulq_u32(t9[0], t10[0])]);
	res = R([vaddq_u32(t2[0], t11[0])]);
	return res;
}

/// `sk_add_shared`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i67a33d1755c73771(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>) -> R<2> {
	let [mut x3, mut x4] = [Z1; 2];
	let [mut x2, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = i2359ab7ea0ed9f54(l, lid0, live, x1);
	x3 = i5aa00a19c3fbfef0(l, lid0, live, x2);
	x4 = ie4bbd2ef4cb219d2(l, lid0, live, x2);
	ie3d0a506c9f3ffaf(l, lid0, live, x0, x3, x4);
	let t0 = ie2ce9d5c0b08a4d6(l, lid0, live, x2);
	let t1 = i8fa391c66739d81b(l, lid0, live, x2);
	i78d3567123ae05ac(l, lid0, live, x0.wrapping_add(336usize), t0, t1);
	if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (3u64)) {
		let t2 = if322c36acae7367f(l, lid0, live, x3, x4);
		let t3 = splat(1u32);
		i4cd57f57ba400b85(l, lid0, live, x0.wrapping_add(51536usize), t2, t3);
		res = splat64(0u64);
		return res;
	}
	let t4 = ifc23fee657993e91(l, lid0, live, x0, x1);
	let t5: R<1> = R([vshlq_n_u32::<2>(t4[0])]);
	let t6: R<1> = R([vshrq_n_u32::<30>(t4[0])]);
	let t7 = cat_w(t5, t6);
	let t8 = splat64(x0.wrapping_add(2384usize) as usize as u64) + t7;
	let t9 = cat_w(lo(t8), hi(t8));
	let t10 = splat(1u32);
	let t11 = i0ea53484ad1218db(l, lid0, live, t9, t10);
	x5 = cat_w(lo(t11), Z1);
	let t12 = splat64(2u64) * x5;
	res = t12 + splat64(1u64);
	return res;
}

/// `k0_pass_keep_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i67bce5e573d2ba74(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: *const u8 = core::ptr::null();
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: bool = false;
	let mut x34: u32 = 0;
	let mut x37: u32 = 0;
	let mut x38: u32 = 0;
	let mut x46: u32 = 0;
	let mut x47: u32 = 0;
	let mut x51: u32 = 0;
	let mut x52: u32 = 0;
	let [mut x19, mut x28, mut x29, mut x35, mut x36, mut x39, mut x40, mut x41, mut x42, mut x45, mut x48, mut x49, mut x50, mut x43_0, mut x44_0, mut x43_4, mut x44_4] = [Z1; 17];
	let mut live = splat(u32::MAX);
	x11 = ib87c6892dfcb26ac(l, lid0, arg5, x3, x8);
	if ((x11) == (4294967295u32)) {
		return;
	}
	x12 = i3582eea3a10c77e6(l, lid0, arg5, x3, x11);
	arg1 = arg1.wrapping_add(((x11.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x11.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x11.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x11.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	x13 = x8.wrapping_sub(x12);
	if (((x9) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 15))) {
	} else {
		let t0 = iota(x9);
		let t1 = Z1;
		let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<1>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 16];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = core::mem::transmute::<[u32; 16], R<1>>(t7);
				t4 = t5;
			}
			let mut t10 = Z1;
			let t11: R<1> = R([vandq_u32(t3[0], t4[0])]);
			let t12: R<1> = R([vbicq_u32(t3[0], t4[0])]);
			{
				let t13 = splat(1u32);
				t10 = R([vbslq_u32(t11[0], t13[0], t10[0])]);
			}
			{
				t10 = R([vbslq_u32(t12[0], t1[0], t10[0])]);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t10)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	x15 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	if (((x15.wrapping_add(320usize) as *const u64).read_unaligned()) != (18446744073709551615u64)) {
		return;
	}
	x16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	if (((x9) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 15))) {
		i1524a186ede64168(l, lid0, splat(u32::MAX));
		x20 = 0u32;
		't15: loop {
			if !(x20 < 8u32) { break; }
			if (((x15.wrapping_add((((352u32).wrapping_add((4u32).wrapping_mul(x20))) as u64) as usize) as *const u32).read_unaligned()) == (4294967295u32)) {
				return;
			}
			let t16 = x20;
			x20 = x20.wrapping_add(1u32);
		}
		x21 = i57debe07090db760(l, lid0, splat(u32::MAX), arg0, arg2);
		x22 = iedeb8262966b3b5c(l, lid0, splat(u32::MAX), x21);
		x23 = i6874341529fc457a(l, lid0, splat(u32::MAX), x15, x22);
		x24 = 64u32;
		x25 = 0u32;
		x26 = 0u32;
		loop {
			if !(x26 < x22) { break; }
			x27 = x9.wrapping_add(x26);
			let t17 = iota(x27);
			let t18 = splat(x22);
			let t19: R<1> = R([vcltq_u32(t17[0], t18[0])]);
			let mut t20: R<1> = t19;
			if any(&t19) {
				let t21: R<2>;
				let t22 = bits(&t19);
				if t22.count_ones() <= 2 {
					let mut t23 = [0u32; 32];
					let mut t24 = t22;
					while t24 != 0 {
						let j = t24.trailing_zeros() as usize;
						t24 &= t24 - 1;
						let t25 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x21, x27.wrapping_add(j as u32));
						let t26: u64 = t25 as u64;
						t23[j] = t26 as u32;
						t23[16 + j] = (t26 >> 32) as u32;
					}
					t21 = core::mem::transmute::<[u32; 32], R<2>>(t23);
				} else {
					t21 = iad27f547e8f12d89(l, lid0, t19, x21, t17);
				}
				let t27: R<1> = R([t21[0]]);
				let t28: R<1>;
				let t29 = bits(&t19);
				if t29.count_ones() <= 2 {
					let t30 = core::mem::transmute::<R<1>, [u32; 16]>(t27);
					let mut t31 = [0u32; 16];
					let mut t32 = t29;
					while t32 != 0 {
						let j = t32.trailing_zeros() as usize;
						t32 &= t32 - 1;
						let t33 = i3a2bcfc8cb4ea878(l, lid0, splat(u32::MAX), x16, t30[j]);
						t31[j] = t33;
					}
					t28 = core::mem::transmute::<[u32; 16], R<1>>(t31);
				} else {
					t28 = ie753be31fd6aa15a(l, lid0, t19, x16, t27);
				}
				let t34 = splat(4294967295u32);
				let t35: R<1> = R([vceqq_u32(t28[0], t34[0])]);
				t20 = R([vbslq_u32(t19[0], t35[0], t20[0])]);
			}
			x28 = t20;
			let mut t36 = Z1;
			let t37: R<1> = R([vmvnq_u32(x28[0])]);
			{
				let t38 = splat(1u32);
				t36 = R([vbslq_u32(x28[0], t38[0], t36[0])]);
			}
			{
				let t39 = Z1;
				t36 = R([vbslq_u32(t37[0], t39[0], t36[0])]);
			}
			let t40 = i1900aeba042390b3(l, lid0, splat(u32::MAX), t36, x9, x10, arg8);
			x25 = x25.wrapping_add(t40);
			x26 = x26.wrapping_add(x10);
		}
		let t41 = splat(x25);
		x25 = i1f7bb67239c20698(l, lid0, splat(u32::MAX), t41, x9, arg8);
		let t42 = Z1;
		x29 = t42;
		if (((x9) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 15))) {
		} else {
			let t43 = iota(x9);
			let t44: R<1> = R([vceqq_u32(t43[0], t42[0])]);
			let t45: R<1> = R([vandq_u32(live[0], t44[0])]);
			{
				let t46: R<1>;
				let t47 = bits(&t45);
				let mut t48 = [0u32; 16];
				let mut t49 = t47;
				while t49 != 0 {
					let j = t49.trailing_zeros() as usize;
					t49 &= t49 - 1;
					let t50 = if4a789fdf7d52a3e(l, lid0, x16, x25);
					t48[j] = t50;
				}
				t46 = core::mem::transmute::<[u32; 16], R<1>>(t48);
				x29 = R([vbslq_u32(t45[0], t46[0], x29[0])]);
			}
		}
		x30 = i1f7bb67239c20698(l, lid0, splat(u32::MAX), x29, x9, arg8);
		x31 = i882a268fddb8d7ab(l, lid0, splat(u32::MAX), x16, x25);
		let t51 = icdebbcf750390b4c(l, lid0, splat(u32::MAX), x16);
		let t52: u32;
		if ((x31) != (t51)) {
			t52 = 32u32.wrapping_add(4u32.wrapping_mul(x31));
		} else {
			t52 = 0u32;
		}
		x32 = t52;
		let t53: u64 = 384u64.wrapping_add((x16.wrapping_add(352usize) as *const u64).read_unaligned()).wrapping_add(x32 as u64).wrapping_add((x25.wrapping_sub(x30) as u64).wrapping_mul(x24 as u64));
		x33 = i13d2d51d43a9d28e(l, lid0, splat(u32::MAX), arg5, 12u32, t53);
		let t54: u32;
		if x33 {
			t54 = 1u32;
		} else {
			t54 = 0u32;
		}
		let t55 = splat(t54);
		let t56 = i84c8f47fe652d41b(l, lid0, splat(u32::MAX), t55, x9, x10, arg8);
		let t57 = splat(t56);
		let t58 = i1f7bb67239c20698(l, lid0, splat(u32::MAX), t57, x9, arg8);
		if ((t58) == (0u32)) {
			return;
		}
		if ((x32) != (0u32)) {
			iaeacf93e43525826(l, lid0, splat(u32::MAX), x16, x31, x9, x10);
		}
		x34 = 384u32.wrapping_add((x16.wrapping_add(352usize) as *const u64).read_unaligned() as u32);
		x35 = t42;
		x36 = t42;
		x37 = 0u32;
		loop {
			if !(x37 < x22) { break; }
			x38 = x9.wrapping_add(x37);
			x39 = t42;
			let t59 = splat(4294967295u32);
			x40 = t59;
			x41 = t42;
			if (((x38) as u64 + 15) <= u32::MAX as u64 && ((x38) as u64) >= ((x22) as u64)) {
			} else if ((x38) as u64 + 15) < ((x22) as u64) {
				let t60 = iota(x38);
				let t61 = iad27f547e8f12d89(l, lid0, splat(u32::MAX), x21, t60);
				x39 = R([t61[0]]);
				x40 = ie753be31fd6aa15a(l, lid0, splat(u32::MAX), x16, x39);
				let t62: R<1>;
				if (4u32) == 4u32 && ((x38.wrapping_mul(4u32).wrapping_add(400u32)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 {
					let t63 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(400u32) as usize) * 1);
					t62 = R(core::array::from_fn(|r| vld1q_u32((t63 as *const u32).add(16 * r))));
				} else {
					let mut t64 = Z1;
					if ((x38.wrapping_mul(4u32).wrapping_add(400u32)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 {
						let t65 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(400u32) as usize) * 1);
						let t66 = (4u32 as usize) * 1;
						t64 = ldj_u32(|j| t65.add(j * t66) as *const u8);
					} else {
						let t67: R<1> = R([vmlaq_u32(vdupq_n_u32(x38.wrapping_mul(4u32).wrapping_add(400u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
						t64 = ld_u32(x15 as *const u8, t67, 1);
					}
					t62 = t64;
				}
				x41 = t62;
			} else {
				let t68 = iota(x38);
				let t69 = splat(x22);
				let t70: R<1> = R([vcltq_u32(t68[0], t69[0])]);
				let t71: R<1> = R([vandq_u32(live[0], t70[0])]);
				if any(&t71) {
					let t72: R<2>;
					let t73 = bits(&t71);
					if t73.count_ones() <= 2 {
						let mut t74 = [0u32; 32];
						let mut t75 = t73;
						while t75 != 0 {
							let j = t75.trailing_zeros() as usize;
							t75 &= t75 - 1;
							let t76 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x21, x38.wrapping_add(j as u32));
							let t77: u64 = t76 as u64;
							t74[j] = t77 as u32;
							t74[16 + j] = (t77 >> 32) as u32;
						}
						t72 = core::mem::transmute::<[u32; 32], R<2>>(t74);
					} else {
						t72 = iad27f547e8f12d89(l, lid0, t71, x21, t68);
					}
					let t78: R<1> = R([t72[0]]);
					x39 = R([vbslq_u32(t71[0], t78[0], x39[0])]);
					let t79: R<1>;
					let t80 = bits(&t71);
					if t80.count_ones() <= 2 {
						let t81 = core::mem::transmute::<R<1>, [u32; 16]>(x39);
						let mut t82 = [0u32; 16];
						let mut t83 = t80;
						while t83 != 0 {
							let j = t83.trailing_zeros() as usize;
							t83 &= t83 - 1;
							let t84 = i3a2bcfc8cb4ea878(l, lid0, splat(u32::MAX), x16, t81[j]);
							t82[j] = t84;
						}
						t79 = core::mem::transmute::<[u32; 16], R<1>>(t82);
					} else {
						t79 = ie753be31fd6aa15a(l, lid0, t71, x16, x39);
					}
					x40 = R([vbslq_u32(t71[0], t79[0], x40[0])]);
					let t85: R<1>;
					if (4u32) == 4u32 && ((x38.wrapping_mul(4u32).wrapping_add(400u32)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&t71) {
						let t86 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(400u32) as usize) * 1);
						t85 = R(core::array::from_fn(|r| vld1q_u32((t86 as *const u32).add(16 * r))));
					} else {
						let mut t87 = Z1;
						if ((x38.wrapping_mul(4u32).wrapping_add(400u32)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&t71) {
							let t88 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(400u32) as usize) * 1);
							let t89 = (4u32 as usize) * 1;
							t87 = ldj_u32(|j| t88.add(j * t89) as *const u8);
						} else {
							let t90: R<1> = R([vmlaq_u32(vdupq_n_u32(x38.wrapping_mul(4u32).wrapping_add(400u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
							let t91 = ix_on(t71, t90);
							t87 = ld_u32(x15 as *const u8, t91, 1);
						}
						t85 = t87;
					}
					x41 = R([vbslq_u32(t71[0], t85[0], x41[0])]);
				}
			}
			let t92: R<1> = R([vceqq_u32(x40[0], t59[0])]);
			let t93 = iota(x38);
			let t94 = splat(x22);
			let t95: R<1> = R([vcltq_u32(t93[0], t94[0])]);
			x42 = R([vandq_u32(t95[0], t92[0])]);
			let mut t96 = Z1;
			let t97: R<1> = R([vmvnq_u32(x42[0])]);
			{
				let t98 = splat(1u32);
				t96 = R([vbslq_u32(x42[0], t98[0], t96[0])]);
			}
			{
				t96 = R([vbslq_u32(t97[0], t42[0], t96[0])]);
			}
			let t99 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), t96, x9, x10, arg8);
			let t100 = iota(0u32);
			x43_0 = ld_u32((t99.as_ptr() as *const u8) as *const u8, t100, 8);
			x43_4 = ld_u32((t99.as_ptr() as *const u8).wrapping_add(4) as *const u8, t100, 8);
			let t101 = ic28e8299ae6df8b2(l, lid0, splat(u32::MAX), x41, x9, x10, arg8);
			x44_0 = ld_u32((t101.as_ptr() as *const u8) as *const u8, t100, 8);
			x44_4 = ld_u32((t101.as_ptr() as *const u8).wrapping_add(4) as *const u8, t100, 8);
			let t102 = splat(x30);
			let t103: R<1> = R([vcltq_u32(x36[0], t102[0])]);
			let mut t104 = Z1;
			let t105: R<1> = R([vmvnq_u32(t103[0])]);
			{
				let t106 = splat(x30);
				let t107: R<1> = R([vsubq_u32(t106[0], x36[0])]);
				let t108: R<1> = R([vcltq_u32(t107[0], x43_4[0])]);
				let mut t109 = Z1;
				let t110: R<1> = R([vandq_u32(t103[0], t108[0])]);
				let t111: R<1> = R([vbicq_u32(t103[0], t108[0])]);
				{
					let t112 = splat(x30);
					let t113: R<1> = R([vsubq_u32(t112[0], x36[0])]);
					t109 = R([vbslq_u32(t110[0], t113[0], t109[0])]);
				}
				{
					t109 = R([vbslq_u32(t111[0], x43_4[0], t109[0])]);
				}
				t104 = R([vbslq_u32(t103[0], t109[0], t104[0])]);
			}
			{
				t104 = R([vbslq_u32(t105[0], t42[0], t104[0])]);
			}
			x45 = t104;
			if (((x9) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 15))) {
			} else {
				let t114 = iota(x9);
				let t115: R<1> = R([vceqq_u32(t114[0], t42[0])]);
				let t116: R<1> = R([vandq_u32(live[0], t115[0])]);
				{
					x46 = 0u32;
					let mut t117 = t116;
					loop {
						let t118 = splat(x46);
						let t119: R<1> = R([vcltq_u32(t118[0], x45[0])]);
						t117 = R([vandq_u32(t117[0], t119[0])]);
						if !any(&t117) { break; }
						x47 = (x16.wrapping_add(376usize) as *const u64).read_unaligned() as u32;
						if any(&t117) { (arg8_x7.wrapping_add((1u32.wrapping_add(x46) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x47); }
						if any(&t117) { (x16.wrapping_add(376usize) as *mut u64).write_unaligned((x16.wrapping_add((x47.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() as u64); }
						let t120: R<1> = R([vandq_u32(t117[0], live[0])]);
						let t121 = x46;
						x46 = x46.wrapping_add(1u32);
					}
				}
			}
			i1524a186ede64168(l, lid0, splat(u32::MAX));
			if (((x38) as u64 + 15) <= u32::MAX as u64 && ((x38) as u64) >= ((x22) as u64)) {
			} else if ((x38) as u64 + 15) < ((x22) as u64) {
				x48 = R([vaddq_u32(x36[0], x43_0[0])]);
				let t122: R<1> = R([vcneq_u32(x40[0], t59[0])]);
				let mut t123 = Z1;
				let t124: R<1> = R([vmvnq_u32(t122[0])]);
				{
					t123 = R([vbslq_u32(t122[0], x40[0], t123[0])]);
				}
				if any(&t124) {
					let t125 = splat(x30);
					let t126: R<1> = R([vcltq_u32(x48[0], t125[0])]);
					let mut t127 = Z1;
					let t128: R<1> = R([vandq_u32(t124[0], t126[0])]);
					let t129: R<1> = R([vbicq_u32(t124[0], t126[0])]);
					if any(&t128) {
						let t130 = splat(1u32);
						let t131: R<1> = R([vaddq_u32(t130[0], x43_0[0])]);
						let t132 = ix_on(t128, t131);
						let t133 = arg8_x7 as *const u32;
						let mut t134 = Z1;
						let t135 = words1(t132);
						t134 = ldj_u32(|j| t133.add(t135[j] as usize) as *const u8);
						t127 = R([vbslq_u32(t128[0], t134[0], t127[0])]);
					}
					{
						let t136 = splat(x30);
						let t137: R<1> = R([vsubq_u32(x48[0], t136[0])]);
						let t138 = splat(x24);
						let t139: R<1> = R([vmulq_u32(t137[0], t138[0])]);
						let t140 = splat(x34);
						let t141: R<1> = R([vaddq_u32(t140[0], t139[0])]);
						t127 = R([vbslq_u32(t129[0], t141[0], t127[0])]);
					}
					t123 = R([vbslq_u32(t124[0], t127[0], t123[0])]);
				}
				x49 = t123;
				x50 = R([vaddq_u32(x35[0], x44_0[0])]);
				let t142 = splat(4u32);
				let t143: R<1> = R([vaddq_u32(x49[0], t142[0])]);
				let t144 = words1(t143);
				stjf_u32(t42, |j| (x16 as *mut u8).add(t144[j] as usize * 1));
				x51 = 0u32;
				loop {
					if !(x51 < 4u32) { break; }
					let t145 = splat(0u16 as u32);
					let t146 = words1(x49);
					stjf_u16(t145, |j| (x16.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x51) as u64) as usize) as *mut u8).add(t146[j] as usize * 1));
					let t147 = x51;
					x51 = x51.wrapping_add(1u32);
				}
				let t148 = splat(24u32);
				let t149: R<1> = R([vaddq_u32(x49[0], t148[0])]);
				let t150 = splat(8u32);
				let t151 = words1(t149);
				stjf_u32(t150, |j| (x16 as *mut u8).add(t151[j] as usize * 1));
				let t152 = splat(28u32);
				let t153: R<1> = R([vaddq_u32(x49[0], t152[0])]);
				let t154 = words1(t153);
				stjf_u32(t42, |j| (x16 as *mut u8).add(t154[j] as usize * 1));
				x52 = 0u32;
				loop {
					if !(x52 < 8u32) { break; }
					let t155: R<1> = R([vaddq_u32(x50[0], x41[0])]);
					let t156 = i62bb23e3987d8d8f(l, lid0, splat(u32::MAX), x15, x22, x23, t155, x52);
					let t157 = i62bb23e3987d8d8f(l, lid0, splat(u32::MAX), x15, x22, x23, x50, x52);
					let t158: R<1> = R([vsubq_u32(t156[0], t157[0])]);
					let t159 = splat(32u32);
					let t160: R<1> = R([vaddq_u32(x49[0], t159[0])]);
					let t161 = splat(4u32.wrapping_mul(x52));
					let t162: R<1> = R([vaddq_u32(t160[0], t161[0])]);
					let t163 = words1(t162);
					stjf_u32(t158, |j| (x16 as *mut u8).add(t163[j] as usize * 1));
					let t164 = x52;
					x52 = x52.wrapping_add(1u32);
				}
				let t165 = words1(x49);
				stjf_u32(x39, |j| (x16 as *mut u8).add(t165[j] as usize * 1));
				if any(&x42) {
					i05da7e2a2e2a47e3(l, lid0, x42, x16, x49);
				}
			} else {
				let t166 = splat(x22);
				let t167: R<1> = R([vcltq_u32(t93[0], t166[0])]);
				let t168: R<1> = R([vandq_u32(live[0], t167[0])]);
				if any(&t168) {
					x48 = R([vaddq_u32(x36[0], x43_0[0])]);
					let t169: R<1> = R([vcneq_u32(x40[0], t59[0])]);
					let mut t170 = Z1;
					let t171: R<1> = R([vandq_u32(t168[0], t169[0])]);
					let t172: R<1> = R([vbicq_u32(t168[0], t169[0])]);
					{
						t170 = R([vbslq_u32(t171[0], x40[0], t170[0])]);
					}
					if any(&t172) {
						let t173 = splat(x30);
						let t174: R<1> = R([vcltq_u32(x48[0], t173[0])]);
						let mut t175 = Z1;
						let t176: R<1> = R([vandq_u32(t172[0], t174[0])]);
						let t177: R<1> = R([vbicq_u32(t172[0], t174[0])]);
						if any(&t176) {
							let t178 = splat(1u32);
							let t179: R<1> = R([vaddq_u32(t178[0], x43_0[0])]);
							let t180 = ix_on(t176, t179);
							let t181 = arg8_x7 as *const u32;
							let mut t182 = Z1;
							let t183 = words1(t180);
							t182 = ldj_u32(|j| t181.add(t183[j] as usize) as *const u8);
							t175 = R([vbslq_u32(t176[0], t182[0], t175[0])]);
						}
						{
							let t184 = splat(x30);
							let t185: R<1> = R([vsubq_u32(x48[0], t184[0])]);
							let t186 = splat(x24);
							let t187: R<1> = R([vmulq_u32(t185[0], t186[0])]);
							let t188 = splat(x34);
							let t189: R<1> = R([vaddq_u32(t188[0], t187[0])]);
							t175 = R([vbslq_u32(t177[0], t189[0], t175[0])]);
						}
						t170 = R([vbslq_u32(t172[0], t175[0], t170[0])]);
					}
					x49 = t170;
					x50 = R([vaddq_u32(x35[0], x44_0[0])]);
					let t190 = splat(4u32);
					let t191: R<1> = R([vaddq_u32(x49[0], t190[0])]);
					let t192 = words1(t191);
					stj_u32(t168, t42, |j| (x16 as *mut u8).add(t192[j] as usize * 1));
					x51 = 0u32;
					loop {
						if !(x51 < 4u32) { break; }
						let t193 = splat(0u16 as u32);
						let t194 = words1(x49);
						stj_u16(t168, t193, |j| (x16.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x51) as u64) as usize) as *mut u8).add(t194[j] as usize * 1));
						let t195 = x51;
						x51 = x51.wrapping_add(1u32);
					}
					let t196 = splat(24u32);
					let t197: R<1> = R([vaddq_u32(x49[0], t196[0])]);
					let t198 = splat(8u32);
					let t199 = words1(t197);
					stj_u32(t168, t198, |j| (x16 as *mut u8).add(t199[j] as usize * 1));
					let t200 = splat(28u32);
					let t201: R<1> = R([vaddq_u32(x49[0], t200[0])]);
					let t202 = words1(t201);
					stj_u32(t168, t42, |j| (x16 as *mut u8).add(t202[j] as usize * 1));
					x52 = 0u32;
					loop {
						if !(x52 < 8u32) { break; }
						let t203: R<1> = R([vaddq_u32(x50[0], x41[0])]);
						let t204: R<1>;
						let t205 = bits(&t168);
						if t205.count_ones() <= 2 {
							let t206 = core::mem::transmute::<R<1>, [u32; 16]>(t203);
							let mut t207 = [0u32; 16];
							let mut t208 = t205;
							while t208 != 0 {
								let j = t208.trailing_zeros() as usize;
								t208 &= t208 - 1;
								let t209 = id4852f5a57736384(l, lid0, splat(u32::MAX), x15, x22, x23, t206[j], x52);
								t207[j] = t209;
							}
							t204 = core::mem::transmute::<[u32; 16], R<1>>(t207);
						} else {
							t204 = i62bb23e3987d8d8f(l, lid0, t168, x15, x22, x23, t203, x52);
						}
						let t210: R<1>;
						let t211 = bits(&t168);
						if t211.count_ones() <= 2 {
							let t212 = core::mem::transmute::<R<1>, [u32; 16]>(x50);
							let mut t213 = [0u32; 16];
							let mut t214 = t211;
							while t214 != 0 {
								let j = t214.trailing_zeros() as usize;
								t214 &= t214 - 1;
								let t215 = id4852f5a57736384(l, lid0, splat(u32::MAX), x15, x22, x23, t212[j], x52);
								t213[j] = t215;
							}
							t210 = core::mem::transmute::<[u32; 16], R<1>>(t213);
						} else {
							t210 = i62bb23e3987d8d8f(l, lid0, t168, x15, x22, x23, x50, x52);
						}
						let t216: R<1> = R([vsubq_u32(t204[0], t210[0])]);
						let t217 = splat(32u32);
						let t218: R<1> = R([vaddq_u32(x49[0], t217[0])]);
						let t219 = splat(4u32.wrapping_mul(x52));
						let t220: R<1> = R([vaddq_u32(t218[0], t219[0])]);
						let t221 = words1(t220);
						stj_u32(t168, t216, |j| (x16 as *mut u8).add(t221[j] as usize * 1));
						let t222 = x52;
						x52 = x52.wrapping_add(1u32);
					}
					let t223 = words1(x49);
					stj_u32(t168, x39, |j| (x16 as *mut u8).add(t223[j] as usize * 1));
					let t224: R<1> = R([vandq_u32(t168[0], x42[0])]);
					if any(&t224) {
						i05da7e2a2e2a47e3(l, lid0, t224, x16, x49);
					}
				}
			}
			x36 = R([vaddq_u32(x36[0], x43_4[0])]);
			x35 = R([vaddq_u32(x35[0], x44_4[0])]);
			i1524a186ede64168(l, lid0, splat(u32::MAX));
			x37 = x37.wrapping_add(x10);
		}
		if (((x9) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 15))) {
		} else {
			let t225 = iota(x9);
			let t226: R<1> = R([vceqq_u32(t225[0], t42[0])]);
			let t227: R<1> = R([vandq_u32(live[0], t226[0])]);
			{
				if any(&t227) { (x16.wrapping_add(368usize) as *mut u64).write_unaligned((x16.wrapping_add(368usize) as *const u64).read_unaligned().wrapping_add(x25 as u64)); }
				if ((x25) > (x30)) {
					if any(&t227) { (x16.wrapping_add(352usize) as *mut u64).write_unaligned(x34.wrapping_add(x25.wrapping_sub(x30).wrapping_mul(x24)).wrapping_sub(384u32) as u64); }
				}
			}
		}
	} else {
		let t228 = iota(x9);
		let t229 = Z1;
		let t230: R<1> = R([vceqq_u32(t228[0], t229[0])]);
		let t231: R<1> = R([vandq_u32(live[0], t230[0])]);
		if any(&t231) {
			x18 = 0u32;
			let mut t232 = t231;
			loop {
				let t233: R<1>;
				let t234 = bits(&t232);
				let mut t235 = [0u32; 16];
				let mut t236 = t234;
				while t236 != 0 {
					let j = t236.trailing_zeros() as usize;
					t236 &= t236 - 1;
					let t237 = i2f8ba3661375c634(l, lid0, x17);
					t235[j] = t237;
				}
				t233 = core::mem::transmute::<[u32; 16], R<1>>(t235);
				let t238 = splat(x18);
				let t239: R<1> = R([vcltq_u32(t238[0], t233[0])]);
				t232 = R([vandq_u32(t232[0], t239[0])]);
				if !any(&t232) { break; }
				let mut t240 = Z1;
				let t241: R<2>;
				let t242 = bits(&t232);
				let mut t243 = [0u32; 32];
				let mut t244 = t242;
				while t244 != 0 {
					let j = t244.trailing_zeros() as usize;
					t244 &= t244 - 1;
					let t245 = ic7474d6b40a5db1b(l, lid0, x17, x18);
					let t246: u64 = t245 as u64;
					t243[j] = t246 as u32;
					t243[16 + j] = (t246 >> 32) as u32;
				}
				t241 = core::mem::transmute::<[u32; 32], R<2>>(t243);
				let t247: R<1> = R([t241[0]]);
				let t248: R<1>;
				let t249 = bits(&t232);
				let t250 = core::mem::transmute::<R<1>, [u32; 16]>(t247);
				let mut t251 = [0u32; 16];
				let mut t252 = t249;
				while t252 != 0 {
					let j = t252.trailing_zeros() as usize;
					t252 &= t252 - 1;
					let t253 = i96e62f9ad7b0f2c5(l, lid0, splat(u32::MAX), x16, t250[j]);
					t251[j] = t253;
				}
				t248 = core::mem::transmute::<[u32; 16], R<1>>(t251);
				x19 = t248;
				let t254 = splat(4294967295u32);
				let t255: R<1> = R([vceqq_u32(x19[0], t254[0])]);
				let t256: R<1> = R([vandq_u32(t232[0], t255[0])]);
				if any(&t256) {
					t240 = R([vorrq_u32(t240[0], t256[0])]);
				}
				let t257: R<1> = R([vbicq_u32(vandq_u32(t232[0], live[0]), t240[0])]);
				if any(&t257) {
					let t258 = words1(x19);
					stj_u32(t257, t254, |j| (x16 as *mut u8).add(t258[j] as usize * 1));
					let t259 = splat(8u32);
					let t260: R<1> = R([vaddq_u32(x19[0], t259[0])]);
					let t261 = splat((x16.wrapping_add(376usize) as *const u64).read_unaligned() as u32);
					let t262 = words1(t260);
					stj_u32(t257, t261, |j| (x16 as *mut u8).add(t262[j] as usize * 1));
					let t263 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
					let t264 = bits(&t257);
					if t264 != 0 { let j = 31 - t264.leading_zeros() as usize; (x16.wrapping_add(376usize) as *mut u64).write_unaligned((t263[j] as usize).wrapping_mul(1) as u64); }
				}
				let t265: R<1> = R([vandq_u32(t232[0], live[0])]);
				let t266 = x18;
				x18 = x18.wrapping_add(1u32);
			}
		}
		i1524a186ede64168(l, lid0, live);
		x20 = 0u32;
		't267: loop {
			if !(x20 < 8u32) { break; }
			if (((x15.wrapping_add((((352u32).wrapping_add((4u32).wrapping_mul(x20))) as u64) as usize) as *const u32).read_unaligned()) == (4294967295u32)) {
				return;
			}
			let t268 = x20;
			x20 = x20.wrapping_add(1u32);
		}
		x21 = i57debe07090db760(l, lid0, live, arg0, arg2);
		x22 = iedeb8262966b3b5c(l, lid0, live, x21);
		x23 = i6874341529fc457a(l, lid0, live, x15, x22);
		x24 = 64u32;
		x25 = 0u32;
		x26 = 0u32;
		loop {
			if !(x26 < x22) { break; }
			x27 = x9.wrapping_add(x26);
			let t269 = iota(x27);
			let t270 = splat(x22);
			let t271: R<1> = R([vcltq_u32(t269[0], t270[0])]);
			let t272: R<1> = R([vandq_u32(live[0], t271[0])]);
			let mut t273: R<1> = t271;
			if any(&t272) {
				let t274: R<2>;
				let t275 = bits(&t272);
				if t275.count_ones() <= 2 {
					let mut t276 = [0u32; 32];
					let mut t277 = t275;
					while t277 != 0 {
						let j = t277.trailing_zeros() as usize;
						t277 &= t277 - 1;
						let t278 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x21, x27.wrapping_add(j as u32));
						let t279: u64 = t278 as u64;
						t276[j] = t279 as u32;
						t276[16 + j] = (t279 >> 32) as u32;
					}
					t274 = core::mem::transmute::<[u32; 32], R<2>>(t276);
				} else {
					t274 = iad27f547e8f12d89(l, lid0, t272, x21, t269);
				}
				let t280: R<1> = R([t274[0]]);
				let t281: R<1>;
				let t282 = bits(&t272);
				if t282.count_ones() <= 2 {
					let t283 = core::mem::transmute::<R<1>, [u32; 16]>(t280);
					let mut t284 = [0u32; 16];
					let mut t285 = t282;
					while t285 != 0 {
						let j = t285.trailing_zeros() as usize;
						t285 &= t285 - 1;
						let t286 = i3a2bcfc8cb4ea878(l, lid0, splat(u32::MAX), x16, t283[j]);
						t284[j] = t286;
					}
					t281 = core::mem::transmute::<[u32; 16], R<1>>(t284);
				} else {
					t281 = ie753be31fd6aa15a(l, lid0, t272, x16, t280);
				}
				let t287 = splat(4294967295u32);
				let t288: R<1> = R([vceqq_u32(t281[0], t287[0])]);
				t273 = R([vbslq_u32(t272[0], t288[0], t273[0])]);
			}
			x28 = t273;
			let mut t289 = Z1;
			let t290: R<1> = R([vandq_u32(live[0], x28[0])]);
			let t291: R<1> = R([vbicq_u32(live[0], x28[0])]);
			{
				let t292 = splat(1u32);
				t289 = R([vbslq_u32(t290[0], t292[0], t289[0])]);
			}
			{
				t289 = R([vbslq_u32(t291[0], t229[0], t289[0])]);
			}
			let t293 = i1900aeba042390b3(l, lid0, live, t289, x9, x10, arg8);
			x25 = x25.wrapping_add(t293);
			x26 = x26.wrapping_add(x10);
		}
		let t294 = splat(x25);
		x25 = i1f7bb67239c20698(l, lid0, live, t294, x9, arg8);
		x29 = t229;
		let t295: R<1> = R([vceqq_u32(t228[0], t229[0])]);
		let t296: R<1> = R([vandq_u32(live[0], t295[0])]);
		{
			let t297: R<1>;
			let t298 = bits(&t296);
			let mut t299 = [0u32; 16];
			let mut t300 = t298;
			while t300 != 0 {
				let j = t300.trailing_zeros() as usize;
				t300 &= t300 - 1;
				let t301 = if4a789fdf7d52a3e(l, lid0, x16, x25);
				t299[j] = t301;
			}
			t297 = core::mem::transmute::<[u32; 16], R<1>>(t299);
			x29 = R([vbslq_u32(t296[0], t297[0], x29[0])]);
		}
		x30 = i1f7bb67239c20698(l, lid0, live, x29, x9, arg8);
		x31 = i882a268fddb8d7ab(l, lid0, live, x16, x25);
		let t302 = icdebbcf750390b4c(l, lid0, live, x16);
		let t303: u32;
		if ((x31) != (t302)) {
			t303 = 32u32.wrapping_add(4u32.wrapping_mul(x31));
		} else {
			t303 = 0u32;
		}
		x32 = t303;
		let t304: u64 = 384u64.wrapping_add((x16.wrapping_add(352usize) as *const u64).read_unaligned()).wrapping_add(x32 as u64).wrapping_add((x25.wrapping_sub(x30) as u64).wrapping_mul(x24 as u64));
		x33 = i13d2d51d43a9d28e(l, lid0, live, arg5, 12u32, t304);
		let t305: u32;
		if x33 {
			t305 = 1u32;
		} else {
			t305 = 0u32;
		}
		let t306 = splat(t305);
		let t307 = i84c8f47fe652d41b(l, lid0, live, t306, x9, x10, arg8);
		let t308 = splat(t307);
		let t309 = i1f7bb67239c20698(l, lid0, live, t308, x9, arg8);
		if ((t309) == (0u32)) {
			return;
		}
		if ((x32) != (0u32)) {
			iaeacf93e43525826(l, lid0, live, x16, x31, x9, x10);
		}
		x34 = 384u32.wrapping_add((x16.wrapping_add(352usize) as *const u64).read_unaligned() as u32);
		x35 = t229;
		x36 = t229;
		x37 = 0u32;
		loop {
			if !(x37 < x22) { break; }
			x38 = x9.wrapping_add(x37);
			x39 = t229;
			let t310 = splat(4294967295u32);
			x40 = t310;
			x41 = t229;
			let t311 = iota(x38);
			let t312 = splat(x22);
			let t313: R<1> = R([vcltq_u32(t311[0], t312[0])]);
			let t314: R<1> = R([vandq_u32(live[0], t313[0])]);
			if any(&t314) {
				let t315: R<2>;
				let t316 = bits(&t314);
				if t316.count_ones() <= 2 {
					let mut t317 = [0u32; 32];
					let mut t318 = t316;
					while t318 != 0 {
						let j = t318.trailing_zeros() as usize;
						t318 &= t318 - 1;
						let t319 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x21, x38.wrapping_add(j as u32));
						let t320: u64 = t319 as u64;
						t317[j] = t320 as u32;
						t317[16 + j] = (t320 >> 32) as u32;
					}
					t315 = core::mem::transmute::<[u32; 32], R<2>>(t317);
				} else {
					t315 = iad27f547e8f12d89(l, lid0, t314, x21, t311);
				}
				let t321: R<1> = R([t315[0]]);
				x39 = R([vbslq_u32(t314[0], t321[0], x39[0])]);
				let t322: R<1>;
				let t323 = bits(&t314);
				if t323.count_ones() <= 2 {
					let t324 = core::mem::transmute::<R<1>, [u32; 16]>(x39);
					let mut t325 = [0u32; 16];
					let mut t326 = t323;
					while t326 != 0 {
						let j = t326.trailing_zeros() as usize;
						t326 &= t326 - 1;
						let t327 = i3a2bcfc8cb4ea878(l, lid0, splat(u32::MAX), x16, t324[j]);
						t325[j] = t327;
					}
					t322 = core::mem::transmute::<[u32; 16], R<1>>(t325);
				} else {
					t322 = ie753be31fd6aa15a(l, lid0, t314, x16, x39);
				}
				x40 = R([vbslq_u32(t314[0], t322[0], x40[0])]);
				let t328: R<1>;
				if (4u32) == 4u32 && ((x38.wrapping_mul(4u32).wrapping_add(400u32)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&t314) {
					let t329 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(400u32) as usize) * 1);
					t328 = R(core::array::from_fn(|r| vld1q_u32((t329 as *const u32).add(16 * r))));
				} else {
					let mut t330 = Z1;
					if ((x38.wrapping_mul(4u32).wrapping_add(400u32)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&t314) {
						let t331 = (x15 as *const u8).add((x38.wrapping_mul(4u32).wrapping_add(400u32) as usize) * 1);
						let t332 = (4u32 as usize) * 1;
						t330 = ldj_u32(|j| t331.add(j * t332) as *const u8);
					} else {
						let t333: R<1> = R([vmlaq_u32(vdupq_n_u32(x38.wrapping_mul(4u32).wrapping_add(400u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
						let t334 = ix_on(t314, t333);
						t330 = ld_u32(x15 as *const u8, t334, 1);
					}
					t328 = t330;
				}
				x41 = R([vbslq_u32(t314[0], t328[0], x41[0])]);
			}
			let t335: R<1> = R([vceqq_u32(x40[0], t310[0])]);
			let t336 = splat(x22);
			let t337: R<1> = R([vcltq_u32(t311[0], t336[0])]);
			x42 = R([vandq_u32(t337[0], t335[0])]);
			let mut t338 = Z1;
			let t339: R<1> = R([vandq_u32(live[0], x42[0])]);
			let t340: R<1> = R([vbicq_u32(live[0], x42[0])]);
			{
				let t341 = splat(1u32);
				t338 = R([vbslq_u32(t339[0], t341[0], t338[0])]);
			}
			{
				t338 = R([vbslq_u32(t340[0], t229[0], t338[0])]);
			}
			let t342 = ic28e8299ae6df8b2(l, lid0, live, t338, x9, x10, arg8);
			let t343 = iota(0u32);
			let t344 = ix_on(live, t343);
			x43_0 = ld_u32((t342.as_ptr() as *const u8) as *const u8, t344, 8);
			let t345 = ix_on(live, t343);
			x43_4 = ld_u32((t342.as_ptr() as *const u8).wrapping_add(4) as *const u8, t345, 8);
			let t346 = ic28e8299ae6df8b2(l, lid0, live, x41, x9, x10, arg8);
			let t347 = ix_on(live, t343);
			x44_0 = ld_u32((t346.as_ptr() as *const u8) as *const u8, t347, 8);
			let t348 = ix_on(live, t343);
			x44_4 = ld_u32((t346.as_ptr() as *const u8).wrapping_add(4) as *const u8, t348, 8);
			let t349 = splat(x30);
			let t350: R<1> = R([vcltq_u32(x36[0], t349[0])]);
			let mut t351 = Z1;
			let t352: R<1> = R([vandq_u32(live[0], t350[0])]);
			let t353: R<1> = R([vbicq_u32(live[0], t350[0])]);
			{
				let t354 = splat(x30);
				let t355: R<1> = R([vsubq_u32(t354[0], x36[0])]);
				let t356: R<1> = R([vcltq_u32(t355[0], x43_4[0])]);
				let mut t357 = Z1;
				let t358: R<1> = R([vandq_u32(t352[0], t356[0])]);
				let t359: R<1> = R([vbicq_u32(t352[0], t356[0])]);
				{
					let t360 = splat(x30);
					let t361: R<1> = R([vsubq_u32(t360[0], x36[0])]);
					t357 = R([vbslq_u32(t358[0], t361[0], t357[0])]);
				}
				{
					t357 = R([vbslq_u32(t359[0], x43_4[0], t357[0])]);
				}
				t351 = R([vbslq_u32(t352[0], t357[0], t351[0])]);
			}
			{
				t351 = R([vbslq_u32(t353[0], t229[0], t351[0])]);
			}
			x45 = t351;
			let t362: R<1> = R([vceqq_u32(t228[0], t229[0])]);
			let t363: R<1> = R([vandq_u32(live[0], t362[0])]);
			{
				x46 = 0u32;
				let mut t364 = t363;
				loop {
					let t365 = splat(x46);
					let t366: R<1> = R([vcltq_u32(t365[0], x45[0])]);
					t364 = R([vandq_u32(t364[0], t366[0])]);
					if !any(&t364) { break; }
					x47 = (x16.wrapping_add(376usize) as *const u64).read_unaligned() as u32;
					if any(&t364) { (arg8_x7.wrapping_add((1u32.wrapping_add(x46) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x47); }
					if any(&t364) { (x16.wrapping_add(376usize) as *mut u64).write_unaligned((x16.wrapping_add((x47.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() as u64); }
					let t367: R<1> = R([vandq_u32(t364[0], live[0])]);
					let t368 = x46;
					x46 = x46.wrapping_add(1u32);
				}
			}
			i1524a186ede64168(l, lid0, live);
			let t369 = splat(x22);
			let t370: R<1> = R([vcltq_u32(t311[0], t369[0])]);
			let t371: R<1> = R([vandq_u32(live[0], t370[0])]);
			if any(&t371) {
				x48 = R([vaddq_u32(x36[0], x43_0[0])]);
				let t372: R<1> = R([vcneq_u32(x40[0], t310[0])]);
				let mut t373 = Z1;
				let t374: R<1> = R([vandq_u32(t371[0], t372[0])]);
				let t375: R<1> = R([vbicq_u32(t371[0], t372[0])]);
				{
					t373 = R([vbslq_u32(t374[0], x40[0], t373[0])]);
				}
				if any(&t375) {
					let t376 = splat(x30);
					let t377: R<1> = R([vcltq_u32(x48[0], t376[0])]);
					let mut t378 = Z1;
					let t379: R<1> = R([vandq_u32(t375[0], t377[0])]);
					let t380: R<1> = R([vbicq_u32(t375[0], t377[0])]);
					if any(&t379) {
						let t381 = splat(1u32);
						let t382: R<1> = R([vaddq_u32(t381[0], x43_0[0])]);
						let t383 = ix_on(t379, t382);
						let t384 = arg8_x7 as *const u32;
						let mut t385 = Z1;
						let t386 = words1(t383);
						t385 = ldj_u32(|j| t384.add(t386[j] as usize) as *const u8);
						t378 = R([vbslq_u32(t379[0], t385[0], t378[0])]);
					}
					{
						let t387 = splat(x30);
						let t388: R<1> = R([vsubq_u32(x48[0], t387[0])]);
						let t389 = splat(x24);
						let t390: R<1> = R([vmulq_u32(t388[0], t389[0])]);
						let t391 = splat(x34);
						let t392: R<1> = R([vaddq_u32(t391[0], t390[0])]);
						t378 = R([vbslq_u32(t380[0], t392[0], t378[0])]);
					}
					t373 = R([vbslq_u32(t375[0], t378[0], t373[0])]);
				}
				x49 = t373;
				x50 = R([vaddq_u32(x35[0], x44_0[0])]);
				let t393 = splat(4u32);
				let t394: R<1> = R([vaddq_u32(x49[0], t393[0])]);
				let t395 = words1(t394);
				stj_u32(t371, t229, |j| (x16 as *mut u8).add(t395[j] as usize * 1));
				x51 = 0u32;
				loop {
					if !(x51 < 4u32) { break; }
					let t396 = splat(0u16 as u32);
					let t397 = words1(x49);
					stj_u16(t371, t396, |j| (x16.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x51) as u64) as usize) as *mut u8).add(t397[j] as usize * 1));
					let t398 = x51;
					x51 = x51.wrapping_add(1u32);
				}
				let t399 = splat(24u32);
				let t400: R<1> = R([vaddq_u32(x49[0], t399[0])]);
				let t401 = splat(8u32);
				let t402 = words1(t400);
				stj_u32(t371, t401, |j| (x16 as *mut u8).add(t402[j] as usize * 1));
				let t403 = splat(28u32);
				let t404: R<1> = R([vaddq_u32(x49[0], t403[0])]);
				let t405 = words1(t404);
				stj_u32(t371, t229, |j| (x16 as *mut u8).add(t405[j] as usize * 1));
				x52 = 0u32;
				loop {
					if !(x52 < 8u32) { break; }
					let t406: R<1> = R([vaddq_u32(x50[0], x41[0])]);
					let t407: R<1>;
					let t408 = bits(&t371);
					if t408.count_ones() <= 2 {
						let t409 = core::mem::transmute::<R<1>, [u32; 16]>(t406);
						let mut t410 = [0u32; 16];
						let mut t411 = t408;
						while t411 != 0 {
							let j = t411.trailing_zeros() as usize;
							t411 &= t411 - 1;
							let t412 = id4852f5a57736384(l, lid0, splat(u32::MAX), x15, x22, x23, t409[j], x52);
							t410[j] = t412;
						}
						t407 = core::mem::transmute::<[u32; 16], R<1>>(t410);
					} else {
						t407 = i62bb23e3987d8d8f(l, lid0, t371, x15, x22, x23, t406, x52);
					}
					let t413: R<1>;
					let t414 = bits(&t371);
					if t414.count_ones() <= 2 {
						let t415 = core::mem::transmute::<R<1>, [u32; 16]>(x50);
						let mut t416 = [0u32; 16];
						let mut t417 = t414;
						while t417 != 0 {
							let j = t417.trailing_zeros() as usize;
							t417 &= t417 - 1;
							let t418 = id4852f5a57736384(l, lid0, splat(u32::MAX), x15, x22, x23, t415[j], x52);
							t416[j] = t418;
						}
						t413 = core::mem::transmute::<[u32; 16], R<1>>(t416);
					} else {
						t413 = i62bb23e3987d8d8f(l, lid0, t371, x15, x22, x23, x50, x52);
					}
					let t419: R<1> = R([vsubq_u32(t407[0], t413[0])]);
					let t420 = splat(32u32);
					let t421: R<1> = R([vaddq_u32(x49[0], t420[0])]);
					let t422 = splat(4u32.wrapping_mul(x52));
					let t423: R<1> = R([vaddq_u32(t421[0], t422[0])]);
					let t424 = words1(t423);
					stj_u32(t371, t419, |j| (x16 as *mut u8).add(t424[j] as usize * 1));
					let t425 = x52;
					x52 = x52.wrapping_add(1u32);
				}
				let t426 = words1(x49);
				stj_u32(t371, x39, |j| (x16 as *mut u8).add(t426[j] as usize * 1));
				let t427: R<1> = R([vandq_u32(t371[0], x42[0])]);
				if any(&t427) {
					i05da7e2a2e2a47e3(l, lid0, t427, x16, x49);
				}
			}
			x36 = R([vaddq_u32(x36[0], x43_4[0])]);
			x35 = R([vaddq_u32(x35[0], x44_4[0])]);
			i1524a186ede64168(l, lid0, live);
			x37 = x37.wrapping_add(x10);
		}
		let t428: R<1> = R([vceqq_u32(t228[0], t229[0])]);
		let t429: R<1> = R([vandq_u32(live[0], t428[0])]);
		{
			if any(&t429) { (x16.wrapping_add(368usize) as *mut u64).write_unaligned((x16.wrapping_add(368usize) as *const u64).read_unaligned().wrapping_add(x25 as u64)); }
			if ((x25) > (x30)) {
				if any(&t429) { (x16.wrapping_add(352usize) as *mut u64).write_unaligned(x34.wrapping_add(x25.wrapping_sub(x30).wrapping_mul(x24)).wrapping_sub(384u32) as u64); }
			}
		}
	}
}


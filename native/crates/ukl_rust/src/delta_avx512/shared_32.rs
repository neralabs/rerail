//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wave_head_scan_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i89b5b80ce9215c5e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	let [mut x20, mut x24, mut x26, mut x27, mut x31, mut x32, mut x33, mut x34, mut x35, mut x37, mut x39, mut x41, mut x42, mut x45, mut x46, mut x48, mut x50, mut x51, mut x52, mut x54, mut x55, mut x58, mut x60, mut x61, mut x62, mut x64, mut x67, mut x69, mut x70, mut x72] = [Z1; 30];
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
		let t14 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t15 = ie9b6294900e29a40(l, lid0, live, arg1, t12, t13, 5u32, x18, 2u32, t14);
		x22 = splat64(0u64);
		x23 = 0u32;
		loop {
			if !(x23 < x19) { break; }
			let t16 = iceca8e2f0c22e496(l, lid0, live, x11, x14, x15, x23, x17, x18);
			let t17 = splat(4294967295u32);
			let t18: R<1> = R([vcneq_u32(t16[0], t17[0])]);
			let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
			let mut t20: R<1> = t18;
			if any(&t19) {
				let t21: R<1>;
				let t22 = bits(&t19);
				if t22.count_ones() <= 2 {
					let mut t23 = [0u32; 16];
					let mut t24 = t22;
					while t24 != 0 {
						let j = t24.trailing_zeros() as usize;
						t24 &= t24 - 1;
						let t25 = i3ba7e686f7be7010(l, lid0, splat(u32::MAX), x11, x14, x15, x23, x17);
						t23[j] = vgetq_lane_u32::<0>(t25[0]);
					}
					t21 = core::mem::transmute::<[u32; 16], R<1>>(t23);
				} else {
					t21 = i3ba7e686f7be7010(l, lid0, t19, x11, x14, x15, x23, x17);
				}
				t20 = R([vbslq_u32(t19[0], t21[0], t20[0])]);
			}
			let t26: R<1> = R([vandq_u32(live[0], t20[0])]);
			{
				let t27 = x20;
				x20 = R([vsubq_u32(x20[0], t26[0])]);
			}
			let t28 = x23;
			x23 = x23.wrapping_add(1u32);
		}
		let t29 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t30 = i95883d5f5c3defea(l, lid0, live, t29);
		x24 = splat(t30);
		let t31: R<1> = R([vcgtq_u32(x20[0], t11[0])]);
		let t32: R<1> = R([vandq_u32(live[0], t31[0])]);
		let mut t33: R<1> = t31;
		if any(&t32) {
			let t34: R<1> = R([vaddq_u32(x24[0], x20[0])]);
			let t35 = splat(32u32);
			let t36: R<1> = R([vmulq_u32(t35[0], t34[0])]);
			let t37 = splat(480u32);
			let t38: R<1> = R([vaddq_u32(t37[0], t36[0])]);
			let t39 = cat_w(lo(t38), Z1);
			let t40 = i33e515bd44c9eac0(l, lid0, t32, arg5, 14u32, t39);
			let t41: R<1> = R([vmvnq_u32(t40[0])]);
			t33 = R([vbslq_u32(t32[0], t41[0], t33[0])]);
		}
		let t42: R<1> = R([vandq_u32(live[0], t33[0])]);
		{
			live = R([vbicq_u32(live[0], t42[0])]);
		}
		if any(&live) {
			x25 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let mut t43: bool = (x25.wrapping_add(352usize) as *const u32).read_unaligned() != 0u32;
			if t43 {
				t43 = (x25.wrapping_add(360usize) as *const u32).read_unaligned() == 0u32;
			}
			if t43 {
				x26 = t11;
				x27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x28 = 0u32;
				loop {
					if !(x28 < 8u32) { break; }
					let mut t44 = Z1;
					let t45 = i793a484afe7d18bd(l, lid0, live, x14, x18.wrapping_mul(8u32).wrapping_add(x28));
					if !(t45) {
						t44 = R([vorrq_u32(t44[0], live[0])]);
					}
					let t46: R<1> = R([vbicq_u32(vandq_u32(live[0], live[0]), t44[0])]);
					if any(&t46) {
						let t47 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						x27 = R([vbslq_u32(t46[0], t47[0], x27[0])]);
						let t48: R<2>;
						let t49 = bits(&t46);
						if t49.count_ones() <= 2 {
							let mut t50 = [0u32; 32];
							let mut t51 = t49;
							while t51 != 0 {
								let j = t51.trailing_zeros() as usize;
								t51 &= t51 - 1;
								let t52: u32 = (arg1.wrapping_add((5u32.wrapping_add(x28) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t53 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t52);
								let t54: u64 = t53 as usize as u64;
								t50[j] = t54 as u32;
								t50[16 + j] = (t54 >> 32) as u32;
							}
							t48 = core::mem::transmute::<[u32; 32], R<2>>(t50);
						} else {
							let t55: u32 = (arg1.wrapping_add((5u32.wrapping_add(x28) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t56 = i23fa898e87babca6(l, lid0, t46, arg0, t55);
							t48 = splat64(t56 as usize as u64);
						}
						x29 = t48;
						let t57 = addrs_w(x29, t46);
						let t58: R<1>;
						let t59 = bits(&t46);
						if t59.count_ones() <= 2 {
							let t60 = core::mem::transmute::<R<2>, [u32; 32]>(x29);
							let mut t61 = [0u32; 16];
							let mut t62 = t59;
							while t62 != 0 {
								let j = t62.trailing_zeros() as usize;
								t62 &= t62 - 1;
								let t63 = i9d717b69ec7f538a(l, lid0, splat(u32::MAX), ((t60[16 + j] as u64) << 32 | t60[j] as u64) as usize as *const u8);
								t61[j] = if t63 { u32::MAX } else { 0 };
							}
							t58 = core::mem::transmute::<[u32; 16], R<1>>(t61);
						} else {
							t58 = i4b7806d9e7fd4f05(l, lid0, t46, x29);
						}
						let t64: R<1> = R([vandq_u32(t46[0], t58[0])]);
						{
							let t65 = x29 + splat64(332u64);
							let t66: [usize; 16] = core::array::from_fn(|j| t57[j].wrapping_add(332u64 as u64 as usize));
							let t67 = ldj_u32(|j| (t66[j] as *const u8) as *const u8);
							let t68: R<1> = R([vaddq_u32(x26[0], t67[0])]);
							x26 = R([vbslq_u32(t64[0], t68[0], x26[0])]);
						}
					}
					let t69 = x28;
					x28 = x28.wrapping_add(1u32);
				}
				x30 = 0u32;
				let mut t70 = live;
				loop {
					let t71: R<1>;
					let t72 = bits(&t70);
					if t72.count_ones() <= 2 {
						let mut t73 = [0u32; 16];
						let mut t74 = t72;
						while t74 != 0 {
							let j = t74.trailing_zeros() as usize;
							t74 &= t74 - 1;
							let t75 = i0b93bd43c346be7b(l, lid0, splat(u32::MAX), x14);
							t73[j] = t75;
						}
						t71 = core::mem::transmute::<[u32; 16], R<1>>(t73);
					} else {
						let t76 = i0b93bd43c346be7b(l, lid0, t70, x14);
						t71 = splat(t76);
					}
					let t77 = splat(x30);
					let t78: R<1> = R([vcltq_u32(t77[0], t71[0])]);
					t70 = R([vandq_u32(t70[0], t78[0])]);
					if !any(&t70) { break; }
					let t79: R<1>;
					let t80 = bits(&t70);
					if t80.count_ones() <= 2 {
						let mut t81 = [0u32; 16];
						let mut t82 = t80;
						while t82 != 0 {
							let j = t82.trailing_zeros() as usize;
							t82 &= t82 - 1;
							let t83 = i096e30986a79374c(l, lid0, splat(u32::MAX), x14, x30, 4u32);
							t81[j] = t83;
						}
						t79 = core::mem::transmute::<[u32; 16], R<1>>(t81);
					} else {
						let t84 = i096e30986a79374c(l, lid0, t70, x14, x30, 4u32);
						t79 = splat(t84);
					}
					x31 = t79;
					let t85 = splat(4294967295u32);
					let t86: R<1> = R([vcneq_u32(x31[0], t85[0])]);
					let t87: R<1> = R([vshlq_u32(x31[0], vdupq_n_s32(-3))]);
					let t88 = splat(x18);
					let t89: R<1> = R([vceqq_u32(t87[0], t88[0])]);
					let t90: R<1> = R([vandq_u32(t86[0], t89[0])]);
					let t91: R<1> = R([vandq_u32(t70[0], t90[0])]);
					let mut t92: R<1> = t90;
					if any(&t91) {
						let t93: R<1>;
						let t94 = bits(&t91);
						if t94.count_ones() <= 2 {
							let t95 = core::mem::transmute::<R<1>, [u32; 16]>(x31);
							let mut t96 = [0u32; 16];
							let mut t97 = t94;
							while t97 != 0 {
								let j = t97.trailing_zeros() as usize;
								t97 &= t97 - 1;
								let t98 = i793a484afe7d18bd(l, lid0, splat(u32::MAX), x14, t95[j]);
								t96[j] = if t98 { u32::MAX } else { 0 };
							}
							t93 = core::mem::transmute::<[u32; 16], R<1>>(t96);
						} else {
							let t99 = splat64(x14 as usize as u64);
							t93 = i34384edc517d1117(l, lid0, t91, t99, x31);
						}
						t92 = R([vbslq_u32(t91[0], t93[0], t92[0])]);
					}
					let t100: R<1> = R([vandq_u32(t70[0], t92[0])]);
					if any(&t100) {
						let t101: R<1>;
						let t102 = bits(&t100);
						if t102.count_ones() <= 2 {
							let mut t103 = [0u32; 16];
							let mut t104 = t102;
							while t104 != 0 {
								let j = t104.trailing_zeros() as usize;
								t104 &= t104 - 1;
								let t105 = i096e30986a79374c(l, lid0, splat(u32::MAX), x14, x30, 2u32);
								t103[j] = t105;
							}
							t101 = core::mem::transmute::<[u32; 16], R<1>>(t103);
						} else {
							let t106 = i096e30986a79374c(l, lid0, t100, x14, x30, 2u32);
							t101 = splat(t106);
						}
						let t107: R<1>;
						let t108 = bits(&t100);
						if t108.count_ones() <= 2 {
							let t109 = core::mem::transmute::<R<1>, [u32; 16]>(t101);
							let mut t110 = [0u32; 16];
							let mut t111 = t108;
							while t111 != 0 {
								let j = t111.trailing_zeros() as usize;
								t111 &= t111 - 1;
								let t112 = i79a67b89af92e6ed(l, lid0, splat(u32::MAX), arg0, t109[j]);
								t110[j] = t112;
							}
							t107 = core::mem::transmute::<[u32; 16], R<1>>(t110);
						} else {
							let t113 = splat64(arg0 as usize as u64);
							t107 = i36cda4196f0d0a2c(l, lid0, t100, t113, t101);
						}
						let t114: R<1> = R([vaddq_u32(x26[0], t107[0])]);
						x26 = R([vbslq_u32(t100[0], t114[0], x26[0])]);
					}
					let t115: R<1> = R([vandq_u32(t70[0], live[0])]);
					let t116 = x30;
					x30 = x30.wrapping_add(1u32);
				}
				let t117: R<1> = R([vandq_u32(live[0], x27[0])]);
				if any(&t117) {
					let t118 = splat(16u32);
					x32 = t118;
					let mut t119 = t117;
					loop {
						let t120 = bits(&t119);
						if t120.count_ones() <= 2 {
							let mut t121 = t120;
							while t121 != 0 {
								let j = t121.trailing_zeros() as usize;
								t121 &= t121 - 1;
								let t122 = core::mem::transmute::<R<1>, [u32; 16]>(x26);
								let mut x26_j: u32 = t122[j];
								let t123 = core::mem::transmute::<R<1>, [u32; 16]>(x32);
								let mut x32_j: u32 = t123[j];
								loop {
									if !(x32_j < 2u32.wrapping_mul(x26_j)) { break; }
									x32_j = x32_j.wrapping_mul(2u32);
								}
								let mut t124 = words1(x32);
								t124[j] = x32_j as u32;
								x32 = regs1(t124);
							}
							break;
						}
						let t125 = splat(2u32);
						let t126: R<1> = R([vmulq_u32(t125[0], x26[0])]);
						let t127: R<1> = R([vcltq_u32(x32[0], t126[0])]);
						t119 = R([vandq_u32(t119[0], t127[0])]);
						if !any(&t119) { break; }
						let t128: R<1> = R([vmulq_u32(x32[0], t125[0])]);
						x32 = R([vbslq_u32(t119[0], t128[0], x32[0])]);
					}
					x33 = t11;
					let t129: R<1>;
					let t130 = bits(&t117);
					if t130.count_ones() <= 2 {
						let t131 = core::mem::transmute::<R<1>, [u32; 16]>(x32);
						let mut t132 = [0u32; 16];
						let mut t133 = t130;
						while t133 != 0 {
							let j = t133.trailing_zeros() as usize;
							t133 &= t133 - 1;
							let t134 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t131[j]);
							t132[j] = t134;
						}
						t129 = core::mem::transmute::<[u32; 16], R<1>>(t132);
					} else {
						t129 = i6014be497089977a(l, lid0, t117, x32);
					}
					let t135 = splat(4u32);
					let t136: R<1> = R([vaddq_u32(t129[0], t135[0])]);
					let t137 = splat(160u32);
					x34 = R([vaddq_u32(t136[0], t137[0])]);
					let t138: R<1>;
					let t139 = bits(&t117);
					if t139.count_ones() <= 2 {
						let mut t140 = [0u32; 16];
						let mut t141 = t139;
						while t141 != 0 {
							let j = t141.trailing_zeros() as usize;
							t141 &= t141 - 1;
							let t142 = i85be1d29ea4fe8dc(l, lid0, splat(u32::MAX), x11);
							t140[j] = t142;
						}
						t138 = core::mem::transmute::<[u32; 16], R<1>>(t140);
					} else {
						let t143 = i85be1d29ea4fe8dc(l, lid0, t117, x11);
						t138 = splat(t143);
					}
					x35 = t138;
					x36 = 0u32;
					let mut t144 = t117;
					loop {
						let t145 = splat(x36);
						let t146: R<1> = R([vcltq_u32(t145[0], x35[0])]);
						t144 = R([vandq_u32(t144[0], t146[0])]);
						if !any(&t144) { break; }
						let mut t147 = Z1;
						let t148: R<1>;
						let t149 = bits(&t144);
						if t149.count_ones() <= 2 {
							let mut t150 = [0u32; 16];
							let mut t151 = t149;
							while t151 != 0 {
								let j = t151.trailing_zeros() as usize;
								t151 &= t151 - 1;
								let t152 = ie6fb055942485464(l, lid0, splat(u32::MAX), x11, x36);
								t150[j] = t152;
							}
							t148 = core::mem::transmute::<[u32; 16], R<1>>(t150);
						} else {
							let t153 = ie6fb055942485464(l, lid0, t144, x11, x36);
							t148 = splat(t153);
						}
						let t154: R<1>;
						let t155 = bits(&t144);
						if t155.count_ones() <= 2 {
							let t156 = core::mem::transmute::<R<1>, [u32; 16]>(t148);
							let mut t157 = [0u32; 16];
							let mut t158 = t155;
							while t158 != 0 {
								let j = t158.trailing_zeros() as usize;
								t158 &= t158 - 1;
								let t159 = iee1d838fefbc5380(l, lid0, splat(u32::MAX), x11, t156[j]);
								t157[j] = t159;
							}
							t154 = core::mem::transmute::<[u32; 16], R<1>>(t157);
						} else {
							let t160 = splat64(x11 as usize as u64);
							t154 = i3efa102eeb2d1d20(l, lid0, t144, t160, t148);
						}
						let t161 = splat(24u32);
						let t162: R<1> = R([vaddq_u32(t154[0], t161[0])]);
						let t163 = ix_on(t144, t162);
						x37 = ld_u32(x11 as *const u8, t163, 1);
						x38 = 1u32;
						let mut t164 = t144;
						loop {
							let t165 = splat(x38);
							let t166: R<1> = R([vcltq_u32(t165[0], x37[0])]);
							t164 = R([vandq_u32(t164[0], t166[0])]);
							if !any(&t164) { break; }
							let mut t167 = Z1;
							let t168: R<1>;
							let t169 = bits(&t164);
							if t169.count_ones() <= 2 {
								let mut t170 = [0u32; 16];
								let mut t171 = t169;
								while t171 != 0 {
									let j = t171.trailing_zeros() as usize;
									t171 &= t171 - 1;
									let t172 = i843e06db5bb76fd8(l, lid0, splat(u32::MAX), x11, x14, x18, x36, x38);
									t170[j] = vgetq_lane_u32::<0>(t172[0]);
								}
								t168 = core::mem::transmute::<[u32; 16], R<1>>(t170);
							} else {
								t168 = i843e06db5bb76fd8(l, lid0, t164, x11, x14, x18, x36, x38);
							}
							x39 = t168;
							let t173: R<1> = R([vceqq_u32(x39[0], t11[0])]);
							let t174: R<1> = R([vbicq_u32(t164[0], t173[0])]);
							let mut t175: R<1> = t173;
							if any(&t174) {
								let t176: R<1>;
								let t177 = bits(&t174);
								if t177.count_ones() <= 2 {
									let t178 = core::mem::transmute::<R<1>, [u32; 16]>(x39);
									let mut t179 = [0u32; 16];
									let mut t180 = t177;
									while t180 != 0 {
										let j = t180.trailing_zeros() as usize;
										t180 &= t180 - 1;
										let t181 = ide19aaa1b44e3899(l, lid0, splat(u32::MAX), x11, x14, x18, x36, x38, t178[j]);
										t179[j] = vgetq_lane_u32::<0>(t181[0]);
									}
									t176 = core::mem::transmute::<[u32; 16], R<1>>(t179);
								} else {
									t176 = i1c049b81585b8fb2(l, lid0, t174, x11, x14, x18, x36, x38, x39);
								}
								let t182: R<1> = R([vmvnq_u32(t176[0])]);
								t175 = R([vbslq_u32(t174[0], t182[0], t175[0])]);
							}
							let t183: R<1> = R([vandq_u32(t164[0], t175[0])]);
							if any(&t183) {
								t167 = R([vorrq_u32(t167[0], t183[0])]);
							}
							let t184: R<1> = R([vbicq_u32(vandq_u32(t164[0], live[0]), t167[0])]);
							if any(&t184) {
								let t185 = splat(1u32);
								let t186: R<1> = R([vsubq_u32(x39[0], t185[0])]);
								let t187 = splat(255u32);
								let t188: R<1> = R([vandq_u32(t186[0], t187[0])]);
								let t189 = splat(5u32);
								let t190: R<1> = R([vaddq_u32(t189[0], t188[0])]);
								let t191 = ix_on(t184, t190);
								let t192 = arg1 as *const u32;
								let mut t193 = Z1;
								let t194 = words1(t191);
								t193 = ldj_u32(|j| t192.add(t194[j] as usize) as *const u8);
								let t195: R<2>;
								let t196 = bits(&t184);
								if t196.count_ones() <= 2 {
									let t197 = core::mem::transmute::<R<1>, [u32; 16]>(t193);
									let mut t198 = [0u32; 32];
									let mut t199 = t196;
									while t199 != 0 {
										let j = t199.trailing_zeros() as usize;
										t199 &= t199 - 1;
										let t200 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t197[j]);
										let t201: u64 = t200 as usize as u64;
										t198[j] = t201 as u32;
										t198[16 + j] = (t201 >> 32) as u32;
									}
									t195 = core::mem::transmute::<[u32; 32], R<2>>(t198);
								} else {
									let t202 = splat64(arg0 as usize as u64);
									t195 = i24e21c856eda1733(l, lid0, t184, t202, t193);
								}
								x40 = t195;
								let t203 = addrs_w(x40, t184);
								let t204: R<1>;
								let t205 = bits(&t184);
								if t205.count_ones() <= 2 {
									let t206 = core::mem::transmute::<R<2>, [u32; 32]>(x40);
									let mut t207 = [0u32; 16];
									let mut t208 = t205;
									while t208 != 0 {
										let j = t208.trailing_zeros() as usize;
										t208 &= t208 - 1;
										let t209 = i9d717b69ec7f538a(l, lid0, splat(u32::MAX), ((t206[16 + j] as u64) << 32 | t206[j] as u64) as usize as *const u8);
										t207[j] = if t209 { u32::MAX } else { 0 };
									}
									t204 = core::mem::transmute::<[u32; 16], R<1>>(t207);
								} else {
									t204 = i4b7806d9e7fd4f05(l, lid0, t184, x40);
								}
								let mut t210 = Z1;
								let t211: R<1> = R([vandq_u32(t184[0], t204[0])]);
								let t212: R<1> = R([vbicq_u32(t184[0], t204[0])]);
								{
									let t213 = x40 + splat64(332u64);
									let t214: [usize; 16] = core::array::from_fn(|j| t203[j].wrapping_add(332u64 as u64 as usize));
									let t215 = ldj_u32(|j| (t214[j] as *const u8) as *const u8);
									t210 = R([vbslq_u32(t211[0], t215[0], t210[0])]);
								}
								{
									t210 = R([vbslq_u32(t212[0], t11[0], t210[0])]);
								}
								x41 = t210;
								x42 = t118;
								let mut t216 = t184;
								loop {
									let t217 = bits(&t216);
									if t217.count_ones() <= 2 {
										let mut t218 = t217;
										while t218 != 0 {
											let j = t218.trailing_zeros() as usize;
											t218 &= t218 - 1;
											let t219 = core::mem::transmute::<R<1>, [u32; 16]>(x41);
											let mut x41_j: u32 = t219[j];
											let t220 = core::mem::transmute::<R<1>, [u32; 16]>(x42);
											let mut x42_j: u32 = t220[j];
											loop {
												if !(x42_j < 2u32.wrapping_mul(x41_j)) { break; }
												x42_j = x42_j.wrapping_mul(2u32);
											}
											let mut t221 = words1(x42);
											t221[j] = x42_j as u32;
											x42 = regs1(t221);
										}
										break;
									}
									let t222 = splat(2u32);
									let t223: R<1> = R([vmulq_u32(t222[0], x41[0])]);
									let t224: R<1> = R([vcltq_u32(x42[0], t223[0])]);
									t216 = R([vandq_u32(t216[0], t224[0])]);
									if !any(&t216) { break; }
									let t225: R<1> = R([vmulq_u32(x42[0], t222[0])]);
									x42 = R([vbslq_u32(t216[0], t225[0], x42[0])]);
								}
								let t226 = x33;
								x33 = R([vsubq_u32(x33[0], t184[0])]);
								let t227: R<1> = R([vaddq_u32(x42[0], x41[0])]);
								let t228: R<1> = R([vmulq_u32(t135[0], t227[0])]);
								let t229: R<1> = R([vaddq_u32(x34[0], t228[0])]);
								x34 = R([vbslq_u32(t184[0], t229[0], x34[0])]);
							}
							let t230: R<1> = R([vandq_u32(t164[0], live[0])]);
							let t231 = x38;
							x38 = x38.wrapping_add(1u32);
						}
						let t232: R<1> = R([vandq_u32(t144[0], live[0])]);
						let t233 = x36;
						x36 = x36.wrapping_add(1u32);
					}
					let t234 = splat(8u32);
					let t235: R<1> = R([vcgtq_u32(x33[0], t234[0])]);
					let t236: R<1> = R([vandq_u32(t117[0], t235[0])]);
					if any(&t236) {
						i8dc886d8eb193ee0(l, lid0, t236, x25, arg5, 5u32);
						live = R([vbicq_u32(live[0], t236[0])]);
					}
					let t237: R<1> = R([vandq_u32(t117[0], live[0])]);
					if any(&t237) {
						let t238 = cat_w(lo(x34), Z1);
						let t239 = i33e515bd44c9eac0(l, lid0, t237, arg5, 15u32, t238);
						let t240: R<1> = R([vmvnq_u32(t239[0])]);
						let t241: R<1> = R([vandq_u32(t237[0], t240[0])]);
						{
							live = R([vbicq_u32(live[0], t241[0])]);
						}
						let t242: R<1> = R([vandq_u32(t237[0], live[0])]);
						if any(&t242) {
							let t243: R<2>;
							let t244 = bits(&t242);
							if t244.count_ones() <= 2 {
								let mut t245 = [0u32; 32];
								let mut t246 = t244;
								while t246 != 0 {
									let j = t246.trailing_zeros() as usize;
									t246 &= t246 - 1;
									let t247 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									let t248: u64 = t247 as usize as u64;
									t245[j] = t248 as u32;
									t245[16 + j] = (t248 >> 32) as u32;
								}
								t243 = core::mem::transmute::<[u32; 32], R<2>>(t245);
							} else {
								let t249 = i23fa898e87babca6(l, lid0, t242, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
								t243 = splat64(t249 as usize as u64);
							}
							x43 = t243;
							let t250 = addrs_w(x43, t242);
							x44 = 0u32;
							let mut t251 = t242;
							loop {
								let t252 = splat(x44);
								let t253: R<1> = R([vcltq_u32(t252[0], x32[0])]);
								t251 = R([vandq_u32(t251[0], t253[0])]);
								if !any(&t251) { break; }
								let t254 = x43 + splat64(328u32.wrapping_add(4u32.wrapping_mul(x44)) as u64);
								let t255: [usize; 16] = core::array::from_fn(|j| t250[j].wrapping_add((328u32.wrapping_add(4u32.wrapping_mul(x44)) as u64) as u64 as usize));
								sta_u32(t254, t251, t11);
								let t256: R<1> = R([vandq_u32(t251[0], live[0])]);
								let t257 = x44;
								x44 = x44.wrapping_add(1u32);
							}
							let t258 = x43 + splat64(320u64);
							let t259: [usize; 16] = core::array::from_fn(|j| t250[j].wrapping_add(320u64 as u64 as usize));
							sta_u32(t258, t242, x32);
							let t260: R<1>;
							let t261 = bits(&t242);
							if t261.count_ones() <= 2 {
								let t262 = core::mem::transmute::<R<1>, [u32; 16]>(x32);
								let mut t263 = [0u32; 16];
								let mut t264 = t261;
								while t264 != 0 {
									let j = t264.trailing_zeros() as usize;
									t264 &= t264 - 1;
									let t265 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t262[j]);
									t263[j] = t265;
								}
								t260 = core::mem::transmute::<[u32; 16], R<1>>(t263);
							} else {
								t260 = i6014be497089977a(l, lid0, t242, x32);
							}
							let t266: R<1> = R([t260[0]]);
							let t267 = x43 + cat_w(t266, Z1);
							sta_u32(t267, t242, x33);
							x45 = t11;
							let t268: R<1>;
							let t269 = bits(&t242);
							if t269.count_ones() <= 2 {
								let t270 = core::mem::transmute::<R<1>, [u32; 16]>(x32);
								let mut t271 = [0u32; 16];
								let mut t272 = t269;
								while t272 != 0 {
									let j = t272.trailing_zeros() as usize;
									t272 &= t272 - 1;
									let t273 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t270[j]);
									t271[j] = t273;
								}
								t268 = core::mem::transmute::<[u32; 16], R<1>>(t271);
							} else {
								t268 = i6014be497089977a(l, lid0, t242, x32);
							}
							let t274: R<1> = R([vaddq_u32(t268[0], t135[0])]);
							x46 = R([vaddq_u32(t274[0], t137[0])]);
							x47 = 0u32;
							let mut t275 = t242;
							loop {
								let t276 = splat(x47);
								let t277: R<1> = R([vcltq_u32(t276[0], x35[0])]);
								t275 = R([vandq_u32(t275[0], t277[0])]);
								if !any(&t275) { break; }
								let mut t278 = Z1;
								let t279: R<1>;
								let t280 = bits(&t275);
								if t280.count_ones() <= 2 {
									let mut t281 = [0u32; 16];
									let mut t282 = t280;
									while t282 != 0 {
										let j = t282.trailing_zeros() as usize;
										t282 &= t282 - 1;
										let t283 = ie6fb055942485464(l, lid0, splat(u32::MAX), x11, x47);
										t281[j] = t283;
									}
									t279 = core::mem::transmute::<[u32; 16], R<1>>(t281);
								} else {
									let t284 = ie6fb055942485464(l, lid0, t275, x11, x47);
									t279 = splat(t284);
								}
								let t285: R<1>;
								let t286 = bits(&t275);
								if t286.count_ones() <= 2 {
									let t287 = core::mem::transmute::<R<1>, [u32; 16]>(t279);
									let mut t288 = [0u32; 16];
									let mut t289 = t286;
									while t289 != 0 {
										let j = t289.trailing_zeros() as usize;
										t289 &= t289 - 1;
										let t290 = iee1d838fefbc5380(l, lid0, splat(u32::MAX), x11, t287[j]);
										t288[j] = t290;
									}
									t285 = core::mem::transmute::<[u32; 16], R<1>>(t288);
								} else {
									let t291 = splat64(x11 as usize as u64);
									t285 = i3efa102eeb2d1d20(l, lid0, t275, t291, t279);
								}
								let t292 = splat(24u32);
								let t293: R<1> = R([vaddq_u32(t285[0], t292[0])]);
								let t294 = ix_on(t275, t293);
								x48 = ld_u32(x11 as *const u8, t294, 1);
								x49 = 1u32;
								let mut t295 = t275;
								loop {
									let t296 = splat(x49);
									let t297: R<1> = R([vcltq_u32(t296[0], x48[0])]);
									t295 = R([vandq_u32(t295[0], t297[0])]);
									if !any(&t295) { break; }
									let mut t298 = Z1;
									let t299: R<1>;
									let t300 = bits(&t295);
									if t300.count_ones() <= 2 {
										let mut t301 = [0u32; 16];
										let mut t302 = t300;
										while t302 != 0 {
											let j = t302.trailing_zeros() as usize;
											t302 &= t302 - 1;
											let t303 = i843e06db5bb76fd8(l, lid0, splat(u32::MAX), x11, x14, x18, x47, x49);
											t301[j] = vgetq_lane_u32::<0>(t303[0]);
										}
										t299 = core::mem::transmute::<[u32; 16], R<1>>(t301);
									} else {
										t299 = i843e06db5bb76fd8(l, lid0, t295, x11, x14, x18, x47, x49);
									}
									x50 = t299;
									let t304: R<1> = R([vceqq_u32(x50[0], t11[0])]);
									let t305: R<1> = R([vbicq_u32(t295[0], t304[0])]);
									let mut t306: R<1> = t304;
									if any(&t305) {
										let t307: R<1>;
										let t308 = bits(&t305);
										if t308.count_ones() <= 2 {
											let t309 = core::mem::transmute::<R<1>, [u32; 16]>(x50);
											let mut t310 = [0u32; 16];
											let mut t311 = t308;
											while t311 != 0 {
												let j = t311.trailing_zeros() as usize;
												t311 &= t311 - 1;
												let t312 = ide19aaa1b44e3899(l, lid0, splat(u32::MAX), x11, x14, x18, x47, x49, t309[j]);
												t310[j] = vgetq_lane_u32::<0>(t312[0]);
											}
											t307 = core::mem::transmute::<[u32; 16], R<1>>(t310);
										} else {
											t307 = i1c049b81585b8fb2(l, lid0, t305, x11, x14, x18, x47, x49, x50);
										}
										let t313: R<1> = R([vmvnq_u32(t307[0])]);
										t306 = R([vbslq_u32(t305[0], t313[0], t306[0])]);
									}
									let t314: R<1> = R([vandq_u32(t295[0], t306[0])]);
									if any(&t314) {
										t298 = R([vorrq_u32(t298[0], t314[0])]);
									}
									let t315: R<1> = R([vbicq_u32(vandq_u32(t295[0], live[0]), t298[0])]);
									if any(&t315) {
										let t316 = splat(1u32);
										let t317: R<1> = R([vsubq_u32(x50[0], t316[0])]);
										let t318 = splat(255u32);
										x51 = R([vandq_u32(t317[0], t318[0])]);
										let t319: R<1>;
										let t320 = bits(&t315);
										if t320.count_ones() <= 2 {
											let t321 = core::mem::transmute::<R<1>, [u32; 16]>(x32);
											let mut t322 = [0u32; 16];
											let mut t323 = t320;
											while t323 != 0 {
												let j = t323.trailing_zeros() as usize;
												t323 &= t323 - 1;
												let t324 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t321[j]);
												t322[j] = t324;
											}
											t319 = core::mem::transmute::<[u32; 16], R<1>>(t322);
										} else {
											t319 = i6014be497089977a(l, lid0, t315, x32);
										}
										let t325: R<1> = R([vaddq_u32(t319[0], t135[0])]);
										let t326 = splat(20u32);
										let t327: R<1> = R([vmulq_u32(t326[0], x45[0])]);
										x52 = R([vaddq_u32(t325[0], t327[0])]);
										let t328 = splat(5u32);
										let t329: R<1> = R([vaddq_u32(t328[0], x51[0])]);
										let t330 = ix_on(t315, t329);
										let t331 = arg1 as *const u32;
										let mut t332 = Z1;
										let t333 = words1(t330);
										t332 = ldj_u32(|j| t331.add(t333[j] as usize) as *const u8);
										let t334: R<2>;
										let t335 = bits(&t315);
										if t335.count_ones() <= 2 {
											let t336 = core::mem::transmute::<R<1>, [u32; 16]>(t332);
											let mut t337 = [0u32; 32];
											let mut t338 = t335;
											while t338 != 0 {
												let j = t338.trailing_zeros() as usize;
												t338 &= t338 - 1;
												let t339 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t336[j]);
												let t340: u64 = t339 as usize as u64;
												t337[j] = t340 as u32;
												t337[16 + j] = (t340 >> 32) as u32;
											}
											t334 = core::mem::transmute::<[u32; 32], R<2>>(t337);
										} else {
											let t341 = splat64(arg0 as usize as u64);
											t334 = i24e21c856eda1733(l, lid0, t315, t341, t332);
										}
										x53 = t334;
										let t342 = addrs_w(x53, t315);
										let t343: R<1>;
										let t344 = bits(&t315);
										if t344.count_ones() <= 2 {
											let t345 = core::mem::transmute::<R<2>, [u32; 32]>(x53);
											let mut t346 = [0u32; 16];
											let mut t347 = t344;
											while t347 != 0 {
												let j = t347.trailing_zeros() as usize;
												t347 &= t347 - 1;
												let t348 = i9d717b69ec7f538a(l, lid0, splat(u32::MAX), ((t345[16 + j] as u64) << 32 | t345[j] as u64) as usize as *const u8);
												t346[j] = if t348 { u32::MAX } else { 0 };
											}
											t343 = core::mem::transmute::<[u32; 16], R<1>>(t346);
										} else {
											t343 = i4b7806d9e7fd4f05(l, lid0, t315, x53);
										}
										let mut t349 = Z1;
										let t350: R<1> = R([vandq_u32(t315[0], t343[0])]);
										let t351: R<1> = R([vbicq_u32(t315[0], t343[0])]);
										{
											let t352 = x53 + splat64(332u64);
											let t353: [usize; 16] = core::array::from_fn(|j| t342[j].wrapping_add(332u64 as u64 as usize));
											let t354 = ldj_u32(|j| (t353[j] as *const u8) as *const u8);
											t349 = R([vbslq_u32(t350[0], t354[0], t349[0])]);
										}
										{
											t349 = R([vbslq_u32(t351[0], t11[0], t349[0])]);
										}
										x54 = t349;
										x55 = t118;
										let mut t355 = t315;
										loop {
											let t356 = bits(&t355);
											if t356.count_ones() <= 2 {
												let mut t357 = t356;
												while t357 != 0 {
													let j = t357.trailing_zeros() as usize;
													t357 &= t357 - 1;
													let t358 = core::mem::transmute::<R<1>, [u32; 16]>(x54);
													let mut x54_j: u32 = t358[j];
													let t359 = core::mem::transmute::<R<1>, [u32; 16]>(x55);
													let mut x55_j: u32 = t359[j];
													loop {
														if !(x55_j < 2u32.wrapping_mul(x54_j)) { break; }
														x55_j = x55_j.wrapping_mul(2u32);
													}
													let mut t360 = words1(x55);
													t360[j] = x55_j as u32;
													x55 = regs1(t360);
												}
												break;
											}
											let t361 = splat(2u32);
											let t362: R<1> = R([vmulq_u32(t361[0], x54[0])]);
											let t363: R<1> = R([vcltq_u32(x55[0], t362[0])]);
											t355 = R([vandq_u32(t355[0], t363[0])]);
											if !any(&t355) { break; }
											let t364: R<1> = R([vmulq_u32(x55[0], t361[0])]);
											x55 = R([vbslq_u32(t355[0], t364[0], x55[0])]);
										}
										let t365: R<1> = R([vaddq_u32(x52[0], t11[0])]);
										let t366: R<1> = R([t365[0]]);
										let t367 = x43 + cat_w(t366, Z1);
										sta_u32(t367, t315, x51);
										let t368: R<1> = R([vsubq_u32(x50[0], t316[0])]);
										let t369: R<1> = R([vshlq_u32(t368[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
										let t370: R<1> = R([vaddq_u32(x52[0], t135[0])]);
										let t371: R<1> = R([t370[0]]);
										let t372 = x43 + cat_w(t371, Z1);
										sta_u32(t372, t315, t369);
										let t373: R<1> = R([vaddq_u32(x52[0], t234[0])]);
										let t374: R<1> = R([t373[0]]);
										let t375 = x43 + cat_w(t374, Z1);
										sta_u32(t375, t315, x55);
										let t376 = splat(12u32);
										let t377: R<1> = R([vaddq_u32(x52[0], t376[0])]);
										let t378: R<1> = R([t377[0]]);
										let t379 = x43 + cat_w(t378, Z1);
										sta_u32(t379, t315, x46);
										let t380: R<1> = R([vmulq_u32(t135[0], x55[0])]);
										let t381: R<1> = R([vaddq_u32(x46[0], t380[0])]);
										let t382: R<1> = R([vaddq_u32(x52[0], t118[0])]);
										let t383: R<1> = R([t382[0]]);
										let t384 = x43 + cat_w(t383, Z1);
										sta_u32(t384, t315, t381);
										x56 = 0u32;
										let mut t385 = t315;
										loop {
											let t386 = splat(x56);
											let t387: R<1> = R([vcltq_u32(t386[0], x55[0])]);
											t385 = R([vandq_u32(t385[0], t387[0])]);
											if !any(&t385) { break; }
											let t388 = splat(4u32.wrapping_mul(x56));
											let t389: R<1> = R([vaddq_u32(x46[0], t388[0])]);
											let t390: R<1> = R([t389[0]]);
											let t391 = x43 + cat_w(t390, Z1);
											sta_u32(t391, t385, t11);
											let t392: R<1> = R([vandq_u32(t385[0], live[0])]);
											let t393 = x56;
											x56 = x56.wrapping_add(1u32);
										}
										let t394: R<1> = R([vaddq_u32(x55[0], x54[0])]);
										let t395: R<1> = R([vmulq_u32(t135[0], t394[0])]);
										let t396: R<1> = R([vaddq_u32(x46[0], t395[0])]);
										x46 = R([vbslq_u32(t315[0], t396[0], x46[0])]);
										let t397 = x45;
										x45 = R([vsubq_u32(x45[0], t315[0])]);
									}
									let t398: R<1> = R([vandq_u32(t295[0], live[0])]);
									let t399 = x49;
									x49 = x49.wrapping_add(1u32);
								}
								let t400: R<1> = R([vandq_u32(t275[0], live[0])]);
								let t401 = x47;
								x47 = x47.wrapping_add(1u32);
							}
							let t402 = bits(&t242);
							if t402 != 0 {
							    let j = 31 - t402.leading_zeros() as usize;
							    (x25.wrapping_add(360usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x32)[j]);
							}
						}
					}
				}
			}
			if any(&live) {
				x57 = 0u32;
				let mut t403 = live;
				loop {
					let t404 = splat(if x57 < 8u32 { u32::MAX } else { 0 });
					t403 = R([vandq_u32(t403[0], t404[0])]);
					if !any(&t403) { break; }
					let mut t405 = Z1;
					x58 = t11;
					x59 = 0u32;
					loop {
						if !(x59 < x19) { break; }
						x60 = icb912ff322d3fc74(l, lid0, t403, arg0, x11, x12, x13, x14, t15.as_ptr(), x15, x16, x59, x17, x18);
						let t406 = splat(4294967295u32);
						let t407: R<1> = R([vcneq_u32(x60[0], t406[0])]);
						let t408: R<1> = R([vandq_u32(t403[0], t407[0])]);
						let mut t409: R<1> = t407;
						if any(&t408) {
							let t410: R<1>;
							let t411 = bits(&t408);
							if t411.count_ones() <= 2 {
								let mut t412 = [0u32; 16];
								let mut t413 = t411;
								while t413 != 0 {
									let j = t413.trailing_zeros() as usize;
									t413 &= t413 - 1;
									let t414 = i0165000a0ae5fa7e(l, lid0, splat(u32::MAX), x11, x14, x15, x59, x17);
									t412[j] = vgetq_lane_u32::<0>(t414[0]);
								}
								t410 = core::mem::transmute::<[u32; 16], R<1>>(t412);
							} else {
								t410 = i0165000a0ae5fa7e(l, lid0, t408, x11, x14, x15, x59, x17);
							}
							let t415 = splat(x57);
							let t416: R<1> = R([vceqq_u32(t410[0], t415[0])]);
							t409 = R([vbslq_u32(t408[0], t416[0], t409[0])]);
						}
						let t417: R<1> = R([vandq_u32(t403[0], t409[0])]);
						if any(&t417) {
							let t418: R<1>;
							let t419 = bits(&t417);
							if t419.count_ones() <= 2 {
								let t420 = core::mem::transmute::<R<1>, [u32; 16]>(x60);
								let mut t421 = [0u32; 16];
								let mut t422 = t419;
								while t422 != 0 {
									let j = t422.trailing_zeros() as usize;
									t422 &= t422 - 1;
									let t423 = i99d65954ff583573(l, lid0, splat(u32::MAX), x16, t420[j]);
									t421[j] = t423;
								}
								t418 = core::mem::transmute::<[u32; 16], R<1>>(t421);
							} else {
								t418 = i13a2fef9f00fbee4(l, lid0, t417, x16, x60);
							}
							let t424: R<1> = R([vaddq_u32(x58[0], t418[0])]);
							x58 = R([vbslq_u32(t417[0], t424[0], x58[0])]);
						}
						let t425 = x59;
						x59 = x59.wrapping_add(1u32);
					}
					let t426: R<1> = R([vceqq_u32(x58[0], t11[0])]);
					let t427: R<1> = R([vandq_u32(t403[0], t426[0])]);
					if any(&t427) {
						t405 = R([vorrq_u32(t405[0], t427[0])]);
					}
					let t428: R<1> = R([vbicq_u32(vandq_u32(t403[0], live[0]), t405[0])]);
					if any(&t428) {
						let t429: R<2>;
						let t430 = bits(&t428);
						if t430.count_ones() <= 2 {
							let mut t431 = [0u32; 32];
							let mut t432 = t430;
							while t432 != 0 {
								let j = t432.trailing_zeros() as usize;
								t432 &= t432 - 1;
								let t433: u32 = (arg1.wrapping_add((5u32.wrapping_add(x57) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t434 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t433);
								let t435: u64 = t434 as usize as u64;
								t431[j] = t435 as u32;
								t431[16 + j] = (t435 >> 32) as u32;
							}
							t429 = core::mem::transmute::<[u32; 32], R<2>>(t431);
						} else {
							let t436: u32 = (arg1.wrapping_add((5u32.wrapping_add(x57) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t437 = i23fa898e87babca6(l, lid0, t428, arg0, t436);
							t429 = splat64(t437 as usize as u64);
						}
						x61 = i5867f467bf142651(l, lid0, t428, t429, x58);
						let t438 = splat(4294967295u32);
						let t439: R<1> = R([vceqq_u32(x61[0], t438[0])]);
						let mut t440 = Z1;
						let t441: R<1> = R([vandq_u32(t428[0], t439[0])]);
						let t442: R<1> = R([vbicq_u32(t428[0], t439[0])]);
						{
							let t443 = splat(268435455u32);
							t440 = R([vbslq_u32(t441[0], t443[0], t440[0])]);
						}
						{
							t440 = R([vbslq_u32(t442[0], x61[0], t440[0])]);
						}
						x62 = t440;
						x63 = 0u32;
						let mut t444 = t428;
						loop {
							let t445 = splat(if x63 < x19 { u32::MAX } else { 0 });
							t444 = R([vandq_u32(t444[0], t445[0])]);
							if !any(&t444) { break; }
							let mut t446 = Z1;
							x64 = icb912ff322d3fc74(l, lid0, t444, arg0, x11, x12, x13, x14, t15.as_ptr(), x15, x16, x63, x17, x18);
							let t447: R<1> = R([vceqq_u32(x64[0], t438[0])]);
							let t448: R<1> = R([vbicq_u32(t444[0], t447[0])]);
							let mut t449: R<1> = t447;
							if any(&t448) {
								let t450: R<1>;
								let t451 = bits(&t448);
								if t451.count_ones() <= 2 {
									let mut t452 = [0u32; 16];
									let mut t453 = t451;
									while t453 != 0 {
										let j = t453.trailing_zeros() as usize;
										t453 &= t453 - 1;
										let t454 = i0165000a0ae5fa7e(l, lid0, splat(u32::MAX), x11, x14, x15, x63, x17);
										t452[j] = vgetq_lane_u32::<0>(t454[0]);
									}
									t450 = core::mem::transmute::<[u32; 16], R<1>>(t452);
								} else {
									t450 = i0165000a0ae5fa7e(l, lid0, t448, x11, x14, x15, x63, x17);
								}
								let t455 = splat(x57);
								let t456: R<1> = R([vcneq_u32(t450[0], t455[0])]);
								t449 = R([vbslq_u32(t448[0], t456[0], t449[0])]);
							}
							let t457: R<1> = R([vbicq_u32(t444[0], t449[0])]);
							let mut t458: R<1> = t449;
							if any(&t457) {
								let t459: R<1>;
								let t460 = bits(&t457);
								if t460.count_ones() <= 2 {
									let t461 = core::mem::transmute::<R<1>, [u32; 16]>(x64);
									let mut t462 = [0u32; 16];
									let mut t463 = t460;
									while t463 != 0 {
										let j = t463.trailing_zeros() as usize;
										t463 &= t463 - 1;
										let t464 = i99d65954ff583573(l, lid0, splat(u32::MAX), x16, t461[j]);
										t462[j] = t464;
									}
									t459 = core::mem::transmute::<[u32; 16], R<1>>(t462);
								} else {
									t459 = i13a2fef9f00fbee4(l, lid0, t457, x16, x64);
								}
								let t465: R<1> = R([vceqq_u32(t459[0], t11[0])]);
								t458 = R([vbslq_u32(t457[0], t465[0], t458[0])]);
							}
							let t466: R<1> = R([vandq_u32(t444[0], t458[0])]);
							if any(&t466) {
								t446 = R([vorrq_u32(t446[0], t466[0])]);
							}
							let t467: R<1> = R([vbicq_u32(vandq_u32(t444[0], live[0]), t446[0])]);
							if any(&t467) {
								let t468 = splat(4u32);
								let t469: R<1> = R([vmulq_u32(t468[0], x64[0])]);
								let t470 = splat(3u32);
								let t471: R<1> = R([vaddq_u32(t469[0], t470[0])]);
								let t472: R<1> = R([vmulq_u32(t468[0], t471[0])]);
								let t473 = splat(384u32);
								let t474: R<1> = R([vaddq_u32(t473[0], t472[0])]);
								let t475 = words1(t474);
								stj_u32(t467, x62, |j| (x16 as *mut u8).add(t475[j] as usize * 1));
								let t476 = splat(268435455u32);
								let t477: R<1> = R([vcneq_u32(x62[0], t476[0])]);
								let t478: R<1> = R([vandq_u32(t467[0], t477[0])]);
								if any(&t478) {
									let t479: R<1>;
									let t480 = bits(&t478);
									if t480.count_ones() <= 2 {
										let t481 = core::mem::transmute::<R<1>, [u32; 16]>(x64);
										let mut t482 = [0u32; 16];
										let mut t483 = t480;
										while t483 != 0 {
											let j = t483.trailing_zeros() as usize;
											t483 &= t483 - 1;
											let t484 = i99d65954ff583573(l, lid0, splat(u32::MAX), x16, t481[j]);
											t482[j] = t484;
										}
										t479 = core::mem::transmute::<[u32; 16], R<1>>(t482);
									} else {
										t479 = i13a2fef9f00fbee4(l, lid0, t478, x16, x64);
									}
									let t485: R<1> = R([vaddq_u32(x62[0], t479[0])]);
									x62 = R([vbslq_u32(t478[0], t485[0], x62[0])]);
									let t486: R<1>;
									let t487 = bits(&t478);
									if t487.count_ones() <= 2 {
										let t488 = core::mem::transmute::<R<1>, [u32; 16]>(x64);
										let mut t489 = [0u32; 16];
										let mut t490 = t487;
										while t490 != 0 {
											let j = t490.trailing_zeros() as usize;
											t490 &= t490 - 1;
											let t491 = i99d65954ff583573(l, lid0, splat(u32::MAX), x16, t488[j]);
											t489[j] = t491;
										}
										t486 = core::mem::transmute::<[u32; 16], R<1>>(t489);
									} else {
										t486 = i13a2fef9f00fbee4(l, lid0, t478, x16, x64);
									}
									let t492: R<1> = R([t486[0]]);
									let t493 = x22 + cat_w(t492, Z1);
									x22 = R(core::array::from_fn(|r| vbslq_u32(t478[0], t493[r], x22[r])));
								}
							}
							let t494: R<1> = R([vandq_u32(t444[0], live[0])]);
							let t495 = x63;
							x63 = x63.wrapping_add(1u32);
						}
					}
					let t496: R<1> = R([vandq_u32(t403[0], live[0])]);
					let t497 = x57;
					x57 = x57.wrapping_add(1u32);
				}
				x65 = 0u32;
				let mut t498 = live;
				loop {
					let t499 = splat(if x65 < x19 { u32::MAX } else { 0 });
					t498 = R([vandq_u32(t498[0], t499[0])]);
					if !any(&t498) { break; }
					let mut t500 = Z1;
					let t501: R<1>;
					let t502 = bits(&t498);
					if t502.count_ones() <= 2 {
						let mut t503 = [0u32; 16];
						let mut t504 = t502;
						while t504 != 0 {
							let j = t504.trailing_zeros() as usize;
							t504 &= t504 - 1;
							let t505 = iceca8e2f0c22e496(l, lid0, splat(u32::MAX), x11, x14, x15, x65, x17, x18);
							t503[j] = vgetq_lane_u32::<0>(t505[0]);
						}
						t501 = core::mem::transmute::<[u32; 16], R<1>>(t503);
					} else {
						t501 = iceca8e2f0c22e496(l, lid0, t498, x11, x14, x15, x65, x17, x18);
					}
					let t506 = splat(4294967295u32);
					let t507: R<1> = R([vceqq_u32(t501[0], t506[0])]);
					let t508: R<1> = R([vbicq_u32(t498[0], t507[0])]);
					let mut t509: R<1> = t507;
					if any(&t508) {
						let t510: R<1>;
						let t511 = bits(&t508);
						if t511.count_ones() <= 2 {
							let mut t512 = [0u32; 16];
							let mut t513 = t511;
							while t513 != 0 {
								let j = t513.trailing_zeros() as usize;
								t513 &= t513 - 1;
								let t514 = i3ba7e686f7be7010(l, lid0, splat(u32::MAX), x11, x14, x15, x65, x17);
								t512[j] = vgetq_lane_u32::<0>(t514[0]);
							}
							t510 = core::mem::transmute::<[u32; 16], R<1>>(t512);
						} else {
							t510 = i3ba7e686f7be7010(l, lid0, t508, x11, x14, x15, x65, x17);
						}
						let t515: R<1> = R([vmvnq_u32(t510[0])]);
						t509 = R([vbslq_u32(t508[0], t515[0], t509[0])]);
					}
					let t516: R<1> = R([vandq_u32(t498[0], t509[0])]);
					if any(&t516) {
						t500 = R([vorrq_u32(t500[0], t516[0])]);
					}
					let t517: R<1> = R([vbicq_u32(vandq_u32(t498[0], live[0]), t500[0])]);
					if any(&t517) {
						let t518 = splat(1610612736u32);
						let t519: R<1> = R([vorrq_u32(t518[0], x24[0])]);
						let t520: R<1>;
						let t521 = bits(&t517);
						if t521.count_ones() <= 2 {
							let mut t522 = [0u32; 16];
							let mut t523 = t521;
							while t523 != 0 {
								let j = t523.trailing_zeros() as usize;
								t523 &= t523 - 1;
								let t524 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x15, x65, 3u32);
								t522[j] = t524;
							}
							t520 = core::mem::transmute::<[u32; 16], R<1>>(t522);
						} else {
							let t525 = ida1ddee9d697f8f3(l, lid0, t517, x15, x65, 3u32);
							t520 = splat(t525);
						}
						let t526 = words1(t520);
						stj_u32(t517, t519, |j| (x15 as *mut u8).add(t526[j] as usize * 1));
						let t527 = x24;
						x24 = R([vsubq_u32(x24[0], t517[0])]);
					}
					let t528: R<1> = R([vandq_u32(t498[0], live[0])]);
					let t529 = x65;
					x65 = x65.wrapping_add(1u32);
				}
				let t530 = bits(&live);
				if t530 != 0 {
				    let j = 31 - t530.leading_zeros() as usize;
				    (x25.wrapping_add(320usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x24)[j]);
				}
				x66 = 0u32;
				let mut t531 = live;
				loop {
					let t532 = splat(if x66 < 8u32 { u32::MAX } else { 0 });
					t531 = R([vandq_u32(t531[0], t532[0])]);
					if !any(&t531) { break; }
					let mut t533 = Z1;
					x67 = t11;
					x68 = 0u32;
					loop {
						if !(x68 < x19) { break; }
						let t534: R<1>;
						let t535 = bits(&t531);
						if t535.count_ones() <= 2 {
							let mut t536 = [0u32; 16];
							let mut t537 = t535;
							while t537 != 0 {
								let j = t537.trailing_zeros() as usize;
								t537 &= t537 - 1;
								let t538 = iceca8e2f0c22e496(l, lid0, splat(u32::MAX), x11, x14, x15, x68, x17, x18);
								t536[j] = vgetq_lane_u32::<0>(t538[0]);
							}
							t534 = core::mem::transmute::<[u32; 16], R<1>>(t536);
						} else {
							t534 = iceca8e2f0c22e496(l, lid0, t531, x11, x14, x15, x68, x17, x18);
						}
						let t539 = splat(x66);
						let t540: R<1> = R([vceqq_u32(t534[0], t539[0])]);
						let t541: R<1> = R([vandq_u32(t531[0], t540[0])]);
						let mut t542: R<1> = t540;
						if any(&t541) {
							let t543: R<1>;
							let t544 = bits(&t541);
							if t544.count_ones() <= 2 {
								let mut t545 = [0u32; 16];
								let mut t546 = t544;
								while t546 != 0 {
									let j = t546.trailing_zeros() as usize;
									t546 &= t546 - 1;
									let t547 = i3ba7e686f7be7010(l, lid0, splat(u32::MAX), x11, x14, x15, x68, x17);
									t545[j] = vgetq_lane_u32::<0>(t547[0]);
								}
								t543 = core::mem::transmute::<[u32; 16], R<1>>(t545);
							} else {
								t543 = i3ba7e686f7be7010(l, lid0, t541, x11, x14, x15, x68, x17);
							}
							let t548: R<1> = R([vmvnq_u32(t543[0])]);
							t542 = R([vbslq_u32(t541[0], t548[0], t542[0])]);
						}
						let t549: R<1> = R([vandq_u32(t531[0], t542[0])]);
						{
							let t550 = x67;
							x67 = R([vsubq_u32(x67[0], t549[0])]);
						}
						let t551: R<1> = R([vbicq_u32(t531[0], t542[0])]);
						if any(&t551) {
							let t552: R<1>;
							let t553 = bits(&t551);
							if t553.count_ones() <= 2 {
								let mut t554 = [0u32; 16];
								let mut t555 = t553;
								while t555 != 0 {
									let j = t555.trailing_zeros() as usize;
									t555 &= t555 - 1;
									let t556 = i9aea5640682ff237(l, lid0, splat(u32::MAX), x11, x14, x15, x68, x17, x18);
									t554[j] = vgetq_lane_u32::<0>(t556[0]);
								}
								t552 = core::mem::transmute::<[u32; 16], R<1>>(t554);
							} else {
								t552 = i9aea5640682ff237(l, lid0, t551, x11, x14, x15, x68, x17, x18);
							}
							let t557 = splat(x66);
							let t558: R<1> = R([vceqq_u32(t552[0], t557[0])]);
							let t559: R<1> = R([vandq_u32(t551[0], t558[0])]);
							if any(&t559) {
								let t560 = i2c3fd5623df2650d(l, lid0, t559, arg0, x11, x12, x13, x14, t15.as_ptr(), x15, x16, x68, x17, x18);
								let t561: R<1>;
								let t562 = bits(&t559);
								if t562.count_ones() <= 2 {
									let mut t563 = [0u32; 16];
									let mut t564 = t562;
									while t564 != 0 {
										let j = t564.trailing_zeros() as usize;
										t564 &= t564 - 1;
										let t565 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x15, x68, 0u32);
										t563[j] = t565;
									}
									t561 = core::mem::transmute::<[u32; 16], R<1>>(t563);
								} else {
									let t566 = ida1ddee9d697f8f3(l, lid0, t559, x15, x68, 0u32);
									t561 = splat(t566);
								}
								let t567 = ix_on(t559, t561);
								let t568 = ld_u32(x15 as *const u8, t567, 1);
								let t569: R<1>;
								let t570 = bits(&t559);
								if t570.count_ones() <= 2 {
									let t571 = core::mem::transmute::<R<1>, [u32; 16]>(t568);
									let mut t572 = [0u32; 16];
									let mut t573 = t570;
									while t573 != 0 {
										let j = t573.trailing_zeros() as usize;
										t573 &= t573 - 1;
										let t574 = i6c26bb9a131a7cc4(l, lid0, splat(u32::MAX), x11, t571[j], x17);
										t572[j] = t574;
									}
									t569 = core::mem::transmute::<[u32; 16], R<1>>(t572);
								} else {
									let t575 = splat64(x11 as usize as u64);
									let t576 = splat(x17);
									t569 = i3268e3e4b94dcb0a(l, lid0, t559, t575, t568, t576);
								}
								let t577: R<1>;
								let t578 = bits(&t559);
								if t578.count_ones() <= 2 {
									let t579 = core::mem::transmute::<R<1>, [u32; 16]>(t569);
									let mut t580 = [0u32; 16];
									let mut t581 = t578;
									while t581 != 0 {
										let j = t581.trailing_zeros() as usize;
										t581 &= t581 - 1;
										let t582 = i0a7eb0a490c131f0(l, lid0, splat(u32::MAX), x11, t579[j]);
										t580[j] = t582;
									}
									t577 = core::mem::transmute::<[u32; 16], R<1>>(t580);
								} else {
									t577 = ifbdf1c5eaa55e07d(l, lid0, t559, x11, t569);
								}
								let t583: R<1>;
								let t584 = bits(&t559);
								if t584.count_ones() <= 2 {
									let t585 = core::mem::transmute::<R<1>, [u32; 16]>(t560);
									let t586 = core::mem::transmute::<R<1>, [u32; 16]>(t577);
									let mut t587 = [0u32; 16];
									let mut t588 = t584;
									while t588 != 0 {
										let j = t588.trailing_zeros() as usize;
										t588 &= t588 - 1;
										let t589 = i5ec7be106458a0a2(l, lid0, splat(u32::MAX), x16, x15, x68, t585[j], t586[j]);
										t587[j] = t589;
									}
									t583 = core::mem::transmute::<[u32; 16], R<1>>(t587);
								} else {
									t583 = ib64ff2fd7cea63dd(l, lid0, t559, x16, x15, x68, t560, t577);
								}
								let t590: R<1> = R([vaddq_u32(x67[0], t583[0])]);
								x67 = R([vbslq_u32(t559[0], t590[0], x67[0])]);
							}
						}
						let t591 = x68;
						x68 = x68.wrapping_add(1u32);
					}
					let t592: R<1> = R([vceqq_u32(x67[0], t11[0])]);
					let t593: R<1> = R([vandq_u32(t531[0], t592[0])]);
					if any(&t593) {
						t533 = R([vorrq_u32(t533[0], t593[0])]);
					}
					let t594: R<1> = R([vbicq_u32(vandq_u32(t531[0], live[0]), t533[0])]);
					if any(&t594) {
						let t595: R<2>;
						let t596 = bits(&t594);
						if t596.count_ones() <= 2 {
							let mut t597 = [0u32; 32];
							let mut t598 = t596;
							while t598 != 0 {
								let j = t598.trailing_zeros() as usize;
								t598 &= t598 - 1;
								let t599: u32 = (arg1.wrapping_add((5u32.wrapping_add(x66) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t600 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t599);
								let t601: u64 = t600 as usize as u64;
								t597[j] = t601 as u32;
								t597[16 + j] = (t601 >> 32) as u32;
							}
							t595 = core::mem::transmute::<[u32; 32], R<2>>(t597);
						} else {
							let t602: u32 = (arg1.wrapping_add((5u32.wrapping_add(x66) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t603 = i23fa898e87babca6(l, lid0, t594, arg0, t602);
							t595 = splat64(t603 as usize as u64);
						}
						x69 = i5867f467bf142651(l, lid0, t594, t595, x67);
						let t604 = splat(4294967295u32);
						let t605: R<1> = R([vceqq_u32(x69[0], t604[0])]);
						let mut t606 = Z1;
						let t607: R<1> = R([vandq_u32(t594[0], t605[0])]);
						let t608: R<1> = R([vbicq_u32(t594[0], t605[0])]);
						{
							let t609 = splat(268435455u32);
							t606 = R([vbslq_u32(t607[0], t609[0], t606[0])]);
						}
						{
							t606 = R([vbslq_u32(t608[0], x69[0], t606[0])]);
						}
						x70 = t606;
						x71 = 0u32;
						let mut t610 = t594;
						loop {
							let t611 = splat(if x71 < x19 { u32::MAX } else { 0 });
							t610 = R([vandq_u32(t610[0], t611[0])]);
							if !any(&t610) { break; }
							let mut t612 = Z1;
							let t613: R<1>;
							let t614 = bits(&t610);
							if t614.count_ones() <= 2 {
								let mut t615 = [0u32; 16];
								let mut t616 = t614;
								while t616 != 0 {
									let j = t616.trailing_zeros() as usize;
									t616 &= t616 - 1;
									let t617 = i9aea5640682ff237(l, lid0, splat(u32::MAX), x11, x14, x15, x71, x17, x18);
									t615[j] = vgetq_lane_u32::<0>(t617[0]);
								}
								t613 = core::mem::transmute::<[u32; 16], R<1>>(t615);
							} else {
								t613 = i9aea5640682ff237(l, lid0, t610, x11, x14, x15, x71, x17, x18);
							}
							let t618 = splat(x66);
							let t619: R<1> = R([vceqq_u32(t613[0], t618[0])]);
							let mut t620 = Z1;
							let t621: R<1> = R([vandq_u32(t610[0], t619[0])]);
							let t622: R<1> = R([vbicq_u32(t610[0], t619[0])]);
							if any(&t621) {
								let t623 = i2c3fd5623df2650d(l, lid0, t621, arg0, x11, x12, x13, x14, t15.as_ptr(), x15, x16, x71, x17, x18);
								let t624: R<1>;
								let t625 = bits(&t621);
								if t625.count_ones() <= 2 {
									let mut t626 = [0u32; 16];
									let mut t627 = t625;
									while t627 != 0 {
										let j = t627.trailing_zeros() as usize;
										t627 &= t627 - 1;
										let t628 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x15, x71, 0u32);
										t626[j] = t628;
									}
									t624 = core::mem::transmute::<[u32; 16], R<1>>(t626);
								} else {
									let t629 = ida1ddee9d697f8f3(l, lid0, t621, x15, x71, 0u32);
									t624 = splat(t629);
								}
								let t630 = ix_on(t621, t624);
								let t631 = ld_u32(x15 as *const u8, t630, 1);
								let t632: R<1>;
								let t633 = bits(&t621);
								if t633.count_ones() <= 2 {
									let t634 = core::mem::transmute::<R<1>, [u32; 16]>(t631);
									let mut t635 = [0u32; 16];
									let mut t636 = t633;
									while t636 != 0 {
										let j = t636.trailing_zeros() as usize;
										t636 &= t636 - 1;
										let t637 = i6c26bb9a131a7cc4(l, lid0, splat(u32::MAX), x11, t634[j], x17);
										t635[j] = t637;
									}
									t632 = core::mem::transmute::<[u32; 16], R<1>>(t635);
								} else {
									let t638 = splat64(x11 as usize as u64);
									let t639 = splat(x17);
									t632 = i3268e3e4b94dcb0a(l, lid0, t621, t638, t631, t639);
								}
								let t640: R<1>;
								let t641 = bits(&t621);
								if t641.count_ones() <= 2 {
									let t642 = core::mem::transmute::<R<1>, [u32; 16]>(t632);
									let mut t643 = [0u32; 16];
									let mut t644 = t641;
									while t644 != 0 {
										let j = t644.trailing_zeros() as usize;
										t644 &= t644 - 1;
										let t645 = i0a7eb0a490c131f0(l, lid0, splat(u32::MAX), x11, t642[j]);
										t643[j] = t645;
									}
									t640 = core::mem::transmute::<[u32; 16], R<1>>(t643);
								} else {
									t640 = ifbdf1c5eaa55e07d(l, lid0, t621, x11, t632);
								}
								let t646: R<1>;
								let t647 = bits(&t621);
								if t647.count_ones() <= 2 {
									let t648 = core::mem::transmute::<R<1>, [u32; 16]>(t623);
									let t649 = core::mem::transmute::<R<1>, [u32; 16]>(t640);
									let mut t650 = [0u32; 16];
									let mut t651 = t647;
									while t651 != 0 {
										let j = t651.trailing_zeros() as usize;
										t651 &= t651 - 1;
										let t652 = i5ec7be106458a0a2(l, lid0, splat(u32::MAX), x16, x15, x71, t648[j], t649[j]);
										t650[j] = t652;
									}
									t646 = core::mem::transmute::<[u32; 16], R<1>>(t650);
								} else {
									t646 = ib64ff2fd7cea63dd(l, lid0, t621, x16, x15, x71, t623, t640);
								}
								t620 = R([vbslq_u32(t621[0], t646[0], t620[0])]);
							}
							{
								t620 = R([vbslq_u32(t622[0], t11[0], t620[0])]);
							}
							x72 = t620;
							let t653: R<1> = R([vcgtq_u32(x72[0], t11[0])]);
							let t654: R<1> = R([vandq_u32(t610[0], t653[0])]);
							if any(&t654) {
								let t655 = splat(1610612736u32);
								let t656: R<1> = R([vorrq_u32(t655[0], x70[0])]);
								let t657: R<1>;
								let t658 = bits(&t654);
								if t658.count_ones() <= 2 {
									let mut t659 = [0u32; 16];
									let mut t660 = t658;
									while t660 != 0 {
										let j = t660.trailing_zeros() as usize;
										t660 &= t660 - 1;
										let t661 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x15, x71, 3u32);
										t659[j] = t661;
									}
									t657 = core::mem::transmute::<[u32; 16], R<1>>(t659);
								} else {
									let t662 = ida1ddee9d697f8f3(l, lid0, t654, x15, x71, 3u32);
									t657 = splat(t662);
								}
								let t663 = words1(t657);
								stj_u32(t654, t656, |j| (x15 as *mut u8).add(t663[j] as usize * 1));
								let t664 = splat(268435455u32);
								let t665: R<1> = R([vcneq_u32(x70[0], t664[0])]);
								let t666: R<1> = R([vandq_u32(t654[0], t665[0])]);
								{
									let t667: R<1> = R([vaddq_u32(x70[0], x72[0])]);
									x70 = R([vbslq_u32(t666[0], t667[0], x70[0])]);
									let t668: R<1> = R([x72[0]]);
									let t669 = x22 + cat_w(t668, Z1);
									x22 = R(core::array::from_fn(|r| vbslq_u32(t666[0], t669[r], x22[r])));
								}
								t612 = R([vorrq_u32(t612[0], t654[0])]);
							}
							let t670: R<1> = R([vbicq_u32(vandq_u32(t610[0], live[0]), t612[0])]);
							if any(&t670) {
								let t671: R<1>;
								let t672 = bits(&t670);
								if t672.count_ones() <= 2 {
									let mut t673 = [0u32; 16];
									let mut t674 = t672;
									while t674 != 0 {
										let j = t674.trailing_zeros() as usize;
										t674 &= t674 - 1;
										let t675 = iceca8e2f0c22e496(l, lid0, splat(u32::MAX), x11, x14, x15, x71, x17, x18);
										t673[j] = vgetq_lane_u32::<0>(t675[0]);
									}
									t671 = core::mem::transmute::<[u32; 16], R<1>>(t673);
								} else {
									t671 = iceca8e2f0c22e496(l, lid0, t670, x11, x14, x15, x71, x17, x18);
								}
								let t676 = splat(x66);
								let t677: R<1> = R([vcneq_u32(t671[0], t676[0])]);
								let t678: R<1> = R([vbicq_u32(t670[0], t677[0])]);
								let mut t679: R<1> = t677;
								if any(&t678) {
									let t680: R<1>;
									let t681 = bits(&t678);
									if t681.count_ones() <= 2 {
										let mut t682 = [0u32; 16];
										let mut t683 = t681;
										while t683 != 0 {
											let j = t683.trailing_zeros() as usize;
											t683 &= t683 - 1;
											let t684 = i3ba7e686f7be7010(l, lid0, splat(u32::MAX), x11, x14, x15, x71, x17);
											t682[j] = vgetq_lane_u32::<0>(t684[0]);
										}
										t680 = core::mem::transmute::<[u32; 16], R<1>>(t682);
									} else {
										t680 = i3ba7e686f7be7010(l, lid0, t678, x11, x14, x15, x71, x17);
									}
									t679 = R([vbslq_u32(t678[0], t680[0], t679[0])]);
								}
								let t685: R<1> = R([vandq_u32(t670[0], t679[0])]);
								if any(&t685) {
									t612 = R([vorrq_u32(t612[0], t685[0])]);
								}
								let t686: R<1> = R([vbicq_u32(vandq_u32(t670[0], live[0]), t612[0])]);
								if any(&t686) {
									let t687 = splat(1610612736u32);
									let t688: R<1> = R([vorrq_u32(t687[0], x70[0])]);
									let t689: R<1>;
									let t690 = bits(&t686);
									if t690.count_ones() <= 2 {
										let mut t691 = [0u32; 16];
										let mut t692 = t690;
										while t692 != 0 {
											let j = t692.trailing_zeros() as usize;
											t692 &= t692 - 1;
											let t693 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x15, x71, 3u32);
											t691[j] = t693;
										}
										t689 = core::mem::transmute::<[u32; 16], R<1>>(t691);
									} else {
										let t694 = ida1ddee9d697f8f3(l, lid0, t686, x15, x71, 3u32);
										t689 = splat(t694);
									}
									let t695 = words1(t689);
									stj_u32(t686, t688, |j| (x15 as *mut u8).add(t695[j] as usize * 1));
									let t696 = splat(268435455u32);
									let t697: R<1> = R([vcneq_u32(x70[0], t696[0])]);
									let t698: R<1> = R([vandq_u32(t686[0], t697[0])]);
									{
										let t699 = x70;
										x70 = R([vsubq_u32(x70[0], t698[0])]);
										let t700 = x22 + splat64(1u64);
										let t701 = x22;
										x22 = R(core::array::from_fn(|r| vbslq_u32(t698[0], t700[r], x22[r])));
									}
								}
							}
							let t702: R<1> = R([vandq_u32(t610[0], live[0])]);
							let t703 = x71;
							x71 = x71.wrapping_add(1u32);
						}
					}
					let t704: R<1> = R([vandq_u32(t531[0], live[0])]);
					let t705 = x66;
					x66 = x66.wrapping_add(1u32);
				}
				let t706 = splat64((x25.wrapping_add(344usize) as *const u64).read_unaligned()) + x22;
				let t707 = core::mem::transmute::<R<2>, [u32; 32]>(t706);
				let t708 = bits(&live);
				if t708 != 0 { let j = 31 - t708.leading_zeros() as usize; (x25.wrapping_add(344usize) as *mut u64).write_unaligned((t707[16 + j] as u64) << 32 | t707[j] as u64); }
			}
		}
	}
}

/// `consolidate_enckeys_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a3d8a2070828d12(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 15))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z1;
		let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			live = R([vbicq_u32(live[0], t3[0])]);
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					i07c9c1b771c1a842(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<1>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 16];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 16], R<1>>(t9);
					t6 = R([vmvnq_u32(t7[0])]);
				}
				x10 = t6;
				let t12: R<1> = R([vandq_u32(x10[0], live[0])]);
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z1;
				let t14: R<1> = R([vandq_u32(live[0], x10[0])]);
				let t15: R<1> = R([vbicq_u32(live[0], x10[0])]);
				if any(&t14) {
					let t16: R<1>;
					let t17 = bits(&t14);
					if t17.count_ones() <= 2 {
						let mut t18 = [0u32; 16];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = i56621dd61f351bb8(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i56621dd61f351bb8(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 16]>(t13);
				let mut t32 = t30;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					i64171258a33c2bed(l, lid0, x8, x3, t31[j]);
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

/// `ch_analyse`.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8a4f61521ef69950(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>, x3: R<1>, x4: R<2>, x5: R<2>, x6: R<1>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x9 = [[0u8; 208]; 16];
	let mut x18 = [[0u8; 208]; 16];
	let mut x41 = [[0u8; 208]; 16];
	let mut x47 = [[0u8; 208]; 16];
	let mut x54 = [[0u8; 208]; 16];
	let mut x59 = [[0u8; 208]; 16];
	let mut x64 = [[0u8; 208]; 16];
	let mut x66 = [[0u8; 208]; 16];
	let mut x68 = [[0u8; 208]; 16];
	let mut x15: u32 = 0;
	let mut x23: u32 = 0;
	let mut x26: u32 = 0;
	let mut x33: u32 = 0;
	let mut x37: u32 = 0;
	let mut x39: u32 = 0;
	let mut x50: u32 = 0;
	let mut x56: u32 = 0;
	let mut x62: u32 = 0;
	let [mut x7, mut x8, mut x10, mut x11, mut x14, mut x16, mut x19, mut x22, mut x24, mut x27, mut x28, mut x30, mut x34, mut x36, mut x38, mut x40, mut x42, mut x44, mut x45, mut x46, mut x48, mut x52, mut x53, mut x55, mut x57, mut x60, mut x63, mut x65, mut x67, mut x69] = [Z1; 30];
	let [mut x12, mut x13, mut x17, mut x20, mut x21, mut x25, mut x29, mut x31, mut x32, mut x35, mut x43, mut x49, mut x51, mut x58, mut x61] = [Z2; 15];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if ((a0) == (4294967295u32)) {
		res = Z1;
		return res;
	}
	let t0 = splat(32u32);
	let t1: R<1> = R([vcgtq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(1u32);
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4 = Z1;
		x7 = t4;
		x8 = t4;
		let t5 = i9e732bb0c433a34c(l, lid0, live, x0, x4, x5);
		let t6 = core::mem::transmute::<R<1>, [u32; 16]>(live);
		for j in 0..16 { if t6[j] != 0 { core::ptr::copy(((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x9.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
		x10 = i73db4e1a9f328985(l, lid0, live, x9.as_mut_ptr() as *const u8, 0u32);
		let mut t7 = live;
		loop {
			let t8 = splat(4294967295u32);
			let t9: R<1> = R([vcneq_u32(x10[0], t8[0])]);
			t7 = R([vandq_u32(t7[0], t9[0])]);
			if !any(&t7) { break; }
			let t10 = x8;
			x8 = R([vsubq_u32(x8[0], t7[0])]);
			let t11: R<1> = R([vandq_u32(t7[0], live[0])]);
			x10 = i73db4e1a9f328985(l, lid0, t11, x9.as_mut_ptr() as *const u8, 0u32);
		}
		let t12 = splat(64u32);
		let t13: R<1> = R([vcgtq_u32(x8[0], t12[0])]);
		let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
		{
			let t15 = splat(1u32);
			res = R([vbslq_u32(t14[0], t15[0], res[0])]);
			live = R([vbicq_u32(live[0], t14[0])]);
		}
		if any(&live) {
			let t16 = splat64(0i64 as u64);
			x11 = i8f0a5f94d9f4c15f(l, lid0, live, x0, x4, x5, 1i32 != 0, t16, t16);
			let mut t17 = live;
			loop {
				let t18 = splat(4294967295u32);
				let t19: R<1> = R([vcneq_u32(x11[0], t18[0])]);
				t17 = R([vandq_u32(t17[0], t19[0])]);
				if !any(&t17) { break; }
				let mut t20 = Z1;
				x12 = i7d19448374910ed6(l, lid0, t17, x0, x11);
				x13 = i4482cd6f36c0d1a2(l, lid0, t17, x0, x11);
				let t21 = lt64s(x12, splat64(0i64 as u64));
				let t22 = ge64s(x12, splat64(64i64 as u64));
				let t23: R<1> = R([vorrq_u32(t21[0], t22[0])]);
				let t24 = ge64s(x13, splat64(64i64 as u64));
				let t25: R<1> = R([vorrq_u32(t23[0], t24[0])]);
				let t26: R<1> = R([vandq_u32(t17[0], t25[0])]);
				{
					let t27 = splat(1u32);
					res = R([vbslq_u32(t26[0], t27[0], res[0])]);
					live = R([vbicq_u32(live[0], t26[0])]);
				}
				let t28: R<1> = R([vbicq_u32(vandq_u32(t17[0], live[0]), t20[0])]);
				if any(&t28) {
					let t29 = splat64(x1 as usize as u64);
					let t30 = ibb1f684c5def415d(l, lid0, t28, x0, t29, x11);
					let t31: R<1> = R([vmvnq_u32(t30[0])]);
					let t32: R<1> = R([vandq_u32(t28[0], t31[0])]);
					if any(&t32) {
						t20 = R([vorrq_u32(t20[0], t32[0])]);
					}
					let t33: R<1> = R([vbicq_u32(vandq_u32(t28[0], live[0]), t20[0])]);
					if any(&t33) {
						x14 = t18;
						x15 = 0u32;
						let mut t34 = t33;
						loop {
							let t35: R<1> = R([vceqq_u32(x14[0], t18[0])]);
							let t36: R<1> = R([vandq_u32(vdupq_n_u32(if x15 < 4u32 { u32::MAX } else { 0 }), t35[0])]);
							t34 = R([vandq_u32(t34[0], t36[0])]);
							if !any(&t34) { break; }
							let t37: R<2>;
							let t38 = bits(&t34);
							if t38.count_ones() <= 2 {
								let mut t39 = [0u32; 32];
								let mut t40 = t38;
								while t40 != 0 {
									let j = t40.trailing_zeros() as usize;
									t40 &= t40 - 1;
									let t41 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 29u32.wrapping_add(x15));
									let t42: u64 = t41 as u64;
									t39[j] = t42 as u32;
									t39[16 + j] = (t42 >> 32) as u32;
								}
								t37 = core::mem::transmute::<[u32; 32], R<2>>(t39);
							} else {
								let t43 = i33c18fc931fb820f(l, lid0, t34, x1, 29u32.wrapping_add(x15));
								t37 = splat64(t43 as u64);
							}
							let t44 = ne64(t37, splat64(0i64 as u64));
							let t45: R<1> = R([vandq_u32(t34[0], t44[0])]);
							let mut t46: R<1> = t44;
							if any(&t45) {
								let t47: R<2>;
								let t48 = bits(&t45);
								if t48.count_ones() <= 2 {
									let mut t49 = [0u32; 32];
									let mut t50 = t48;
									while t50 != 0 {
										let j = t50.trailing_zeros() as usize;
										t50 &= t50 - 1;
										let t51 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 29u32.wrapping_add(x15));
										let t52: u64 = t51 as u64;
										t49[j] = t52 as u32;
										t49[16 + j] = (t52 >> 32) as u32;
									}
									t47 = core::mem::transmute::<[u32; 32], R<2>>(t49);
								} else {
									let t53 = i33c18fc931fb820f(l, lid0, t45, x1, 29u32.wrapping_add(x15));
									t47 = splat64(t53 as u64);
								}
								let t54 = splat64(a1 as usize as u64);
								let t55 = splat(a0);
								let t56 = splat(5u32);
								let t57 = i35c2d45e0abb7129(l, lid0, t45, t54, t55, x11, t56);
								let t58 = eq64(t47, t57);
								t46 = R([vbslq_u32(t45[0], t58[0], t46[0])]);
							}
							let t59: R<1> = R([vandq_u32(t34[0], t46[0])]);
							{
								let t60 = splat(x15);
								x14 = R([vbslq_u32(t59[0], t60[0], x14[0])]);
							}
							let t61: R<1> = R([vandq_u32(t34[0], live[0])]);
							let t62 = x15;
							x15 = x15.wrapping_add(1u32);
						}
						let t63: R<1> = R([vceqq_u32(x14[0], t18[0])]);
						let t64: R<1> = R([vandq_u32(t33[0], t63[0])]);
						{
							let t65 = splat(13u32);
							res = R([vbslq_u32(t64[0], t65[0], res[0])]);
							live = R([vbicq_u32(live[0], t64[0])]);
						}
						let t66: R<1> = R([vbicq_u32(vandq_u32(t33[0], live[0]), t20[0])]);
						if any(&t66) {
							let t67 = splat(168u32);
							let t68: R<1> = R([vmulq_u32(t67[0], x7[0])]);
							x16 = R([vaddq_u32(x2[0], t68[0])]);
							let t69: R<1> = R([x12[0]]);
							let t70: R<1> = R([vaddq_u32(x16[0], t4[0])]);
							let t71 = words1(t70);
							stj_u32(t66, t69, |j| (x1 as *mut u8).add(t71[j] as usize * 1));
							let t72 = splat(1u32);
							let t73: R<1> = R([vaddq_u32(x14[0], t72[0])]);
							let t74 = splat(4u32);
							let t75: R<1> = R([vaddq_u32(x16[0], t74[0])]);
							let t76 = words1(t75);
							stj_u32(t66, t73, |j| (x1 as *mut u8).add(t76[j] as usize * 1));
							let t77 = splat(8u32);
							let t78: R<1> = R([vaddq_u32(x16[0], t77[0])]);
							let t79 = words1(t78);
							stj_u32(t66, x7, |j| (x1 as *mut u8).add(t79[j] as usize * 1));
							let t80 = splat(12u32);
							let t81: R<1> = R([vaddq_u32(x16[0], t80[0])]);
							let t82 = words1(t81);
							stj_u32(t66, t4, |j| (x1 as *mut u8).add(t82[j] as usize * 1));
							let t83 = splat(16u32);
							let t84: R<1> = R([vaddq_u32(x16[0], t83[0])]);
							let t85 = words1(t84);
							stj_u32(t66, t4, |j| (x1 as *mut u8).add(t85[j] as usize * 1));
							let t86 = splat(20u32);
							let t87: R<1> = R([vaddq_u32(x16[0], t86[0])]);
							let t88 = words1(t87);
							stj_u32(t66, t4, |j| (x1 as *mut u8).add(t88[j] as usize * 1));
							let t89: R<1> = R([vaddq_u32(x16[0], t0[0])]);
							let t90 = words1(t89);
							stj_u32(t66, t4, |j| (x1 as *mut u8).add(t90[j] as usize * 1));
							let t91 = splat(36u32);
							let t92: R<1> = R([vaddq_u32(x16[0], t91[0])]);
							let t93 = words1(t92);
							stj_u32(t66, t4, |j| (x1 as *mut u8).add(t93[j] as usize * 1));
							let t94 = splat(24u32);
							let t95: R<1> = R([vaddq_u32(x16[0], t94[0])]);
							let t96 = splat64(0u64);
							let t97 = words1(t95);
							stj_u64(t66, t96, |j| (x1 as *mut u8).add(t97[j] as usize * 1));
							let t98 = x7;
							x7 = R([vsubq_u32(x7[0], t66[0])]);
						}
					}
				}
				let t99: R<1> = R([vandq_u32(t17[0], live[0])]);
				let t100 = i7d19448374910ed6(l, lid0, t99, x0, x11);
				let t101 = i4482cd6f36c0d1a2(l, lid0, t99, x0, x11);
				let t102 = i8f0a5f94d9f4c15f(l, lid0, t99, x0, x4, x5, 0i32 != 0, t100, t101);
				x11 = R([vbslq_u32(t99[0], t102[0], x11[0])]);
				t17 = R([vandq_u32(t17[0], live[0])]);
			}
			if any(&live) {
				let t103 = splat64(0u64);
				x17 = R(core::array::from_fn(|r| vbslq_u32(live[0], t103[r], x17[r])));
				let t104 = i9e732bb0c433a34c(l, lid0, live, x0, x4, x5);
				let t105 = core::mem::transmute::<R<1>, [u32; 16]>(live);
				for j in 0..16 { if t105[j] != 0 { core::ptr::copy(((t104.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x18.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
				let t106 = i73db4e1a9f328985(l, lid0, live, x18.as_mut_ptr() as *const u8, 0u32);
				x19 = R([vbslq_u32(live[0], t106[0], x19[0])]);
				let mut t107 = live;
				loop {
					let t108 = splat(4294967295u32);
					let t109: R<1> = R([vcneq_u32(x19[0], t108[0])]);
					t107 = R([vandq_u32(t107[0], t109[0])]);
					if !any(&t107) { break; }
					let mut t110 = Z1;
					x20 = i7d19448374910ed6(l, lid0, t107, x0, x19);
					x21 = i4482cd6f36c0d1a2(l, lid0, t107, x0, x19);
					let t111 = ge64s(x21, splat64(0i64 as u64));
					let t112: R<1> = R([vbicq_u32(t107[0], t111[0])]);
					let mut t113: R<1> = t111;
					if any(&t112) {
						let t114 = splat64(x1 as usize as u64);
						let t115 = ibb1f684c5def415d(l, lid0, t112, x0, t114, x19);
						t113 = R([vbslq_u32(t112[0], t115[0], t113[0])]);
					}
					let t116: R<1> = R([vandq_u32(t107[0], t113[0])]);
					if any(&t116) {
						t110 = R([vorrq_u32(t110[0], t116[0])]);
					}
					let t117: R<1> = R([vbicq_u32(vandq_u32(t107[0], live[0]), t110[0])]);
					if any(&t117) {
						x22 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						x23 = 0u32;
						x24 = ibecb21b3fae94846(l, lid0, t117, x0, x4, x5, x20, x21);
						let mut t118 = t117;
						loop {
							let t119 = splat(x23);
							let t120: R<1> = R([vcltq_u32(t119[0], x24[0])]);
							let t121: R<1> = R([vandq_u32(t120[0], x22[0])]);
							t118 = R([vandq_u32(t118[0], t121[0])]);
							if !any(&t118) { break; }
							let t122 = splat64(x1 as usize as u64);
							let t123 = splat(x23);
							let t124 = i64bc1c7bca73450e(l, lid0, t118, x0, t122, x4, x5, x19, t123, &mut x25);
							let t125 = splat(1u32);
							let t126: R<1> = R([vceqq_u32(t124[0], t125[0])]);
							let t127: R<1> = R([vandq_u32(t118[0], t126[0])]);
							let mut t128: R<1> = t126;
							if any(&t127) {
								let t129 = iac89ea73da467496(l, lid0, t127, x0, x1, x4, x5, x25);
								t128 = R([vbslq_u32(t127[0], t129[0], t128[0])]);
							}
							let t130: R<1> = R([vandq_u32(t118[0], t128[0])]);
							{
								let t131 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								x22 = R([vbslq_u32(t130[0], t131[0], x22[0])]);
							}
							let t132: R<1> = R([vandq_u32(t118[0], live[0])]);
							let t133 = x23;
							x23 = x23.wrapping_add(1u32);
						}
						let t134: R<1> = R([vandq_u32(t117[0], x22[0])]);
						{
							let t135: R<1> = R([x20[0]]);
							let t136 = shlv64(splat64(1u64), t135);
							let t137 = x17 | t136;
							x17 = R(core::array::from_fn(|r| vbslq_u32(t134[0], t137[r], x17[r])));
						}
					}
					let t138: R<1> = R([vandq_u32(t107[0], live[0])]);
					let t139 = i73db4e1a9f328985(l, lid0, t138, x18.as_mut_ptr() as *const u8, 0u32);
					x19 = R([vbslq_u32(t138[0], t139[0], x19[0])]);
				}
				x26 = 0u32;
				let mut t140 = live;
				loop {
					let t141 = splat(x26);
					let t142: R<1> = R([vcltq_u32(t141[0], x3[0])]);
					t140 = R([vandq_u32(t140[0], t142[0])]);
					if !any(&t140) { break; }
					let mut t143 = Z1;
					let t144 = splat(168u32.wrapping_mul(x26));
					x27 = R([vaddq_u32(x2[0], t144[0])]);
					x28 = t4;
					let t145: R<2>;
					let t146 = bits(&t140);
					if t146.count_ones() <= 2 {
						let t147 = core::mem::transmute::<R<1>, [u32; 16]>(x27);
						let mut t148 = [0u32; 32];
						let mut t149 = t146;
						while t149 != 0 {
							let j = t149.trailing_zeros() as usize;
							t149 &= t149 - 1;
							let t150 = ic749f2aafec7a6e5(l, lid0, splat(u32::MAX), x1, t147[j]);
							let t151: u64 = t150 as u64;
							t148[j] = t151 as u32;
							t148[16 + j] = (t151 >> 32) as u32;
						}
						t145 = core::mem::transmute::<[u32; 32], R<2>>(t148);
					} else {
						let t152 = splat64(x1 as usize as u64);
						t145 = i8349fdfae9a40bd4(l, lid0, t140, t152, x27);
					}
					x29 = t145;
					x30 = i8f0a5f94d9f4c15f(l, lid0, t140, x0, x4, x5, 1i32 != 0, t16, t16);
					let mut t153 = t140;
					loop {
						let t154 = splat(4294967295u32);
						let t155: R<1> = R([vcneq_u32(x30[0], t154[0])]);
						t153 = R([vandq_u32(t153[0], t155[0])]);
						if !any(&t153) { break; }
						let mut t156 = Z1;
						x31 = i7d19448374910ed6(l, lid0, t153, x0, x30);
						x32 = i4482cd6f36c0d1a2(l, lid0, t153, x0, x30);
						let t157 = ne64(x31, x29);
						let t158 = lt64s(x32, splat64(0i64 as u64));
						let t159: R<1> = R([vorrq_u32(t157[0], t158[0])]);
						let t160: R<1> = R([vandq_u32(t153[0], t159[0])]);
						if any(&t160) {
							t156 = R([vorrq_u32(t156[0], t160[0])]);
						}
						let t161: R<1> = R([vbicq_u32(vandq_u32(t153[0], live[0]), t156[0])]);
						if any(&t161) {
							x33 = 0u32;
							x34 = ibecb21b3fae94846(l, lid0, t161, x0, x4, x5, x31, x32);
							let mut t162 = t161;
							loop {
								let t163 = splat(x33);
								let t164: R<1> = R([vcltq_u32(t163[0], x34[0])]);
								t162 = R([vandq_u32(t162[0], t164[0])]);
								if !any(&t162) { break; }
								let mut t165 = Z1;
								let t166 = splat64(x1 as usize as u64);
								let t167 = splat(x33);
								let t168 = i64bc1c7bca73450e(l, lid0, t162, x0, t166, x4, x5, x30, t167, &mut x35);
								let t169 = splat(1u32);
								let t170: R<1> = R([vcneq_u32(t168[0], t169[0])]);
								let t171: R<1> = R([vandq_u32(t162[0], t170[0])]);
								if any(&t171) {
									t165 = R([vorrq_u32(t165[0], t171[0])]);
								}
								let t172: R<1> = R([vbicq_u32(vandq_u32(t162[0], live[0]), t165[0])]);
								if any(&t172) {
									x36 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
									x37 = 0u32;
									let mut t173 = t172;
									loop {
										let t174 = splat(x37);
										let t175: R<1> = R([vcltq_u32(t174[0], x28[0])]);
										t173 = R([vandq_u32(t173[0], t175[0])]);
										if !any(&t173) { break; }
										let t176: R<1> = R([vbicq_u32(t173[0], x36[0])]);
										let mut t177: R<1> = x36;
										if any(&t176) {
											let t178: R<2>;
											let t179 = bits(&t176);
											if t179.count_ones() <= 2 {
												let t180 = core::mem::transmute::<R<1>, [u32; 16]>(x27);
												let mut t181 = [0u32; 32];
												let mut t182 = t179;
												while t182 != 0 {
													let j = t182.trailing_zeros() as usize;
													t182 &= t182 - 1;
													let t183 = if1017b8a9e56e99a(l, lid0, splat(u32::MAX), x1, t180[j], x37);
													let t184: u64 = t183 as u64;
													t181[j] = t184 as u32;
													t181[16 + j] = (t184 >> 32) as u32;
												}
												t178 = core::mem::transmute::<[u32; 32], R<2>>(t181);
											} else {
												let t185 = splat64(x1 as usize as u64);
												let t186 = splat(x37);
												t178 = ie2dd5800d7881037(l, lid0, t176, t185, x27, t186);
											}
											let t187 = eq64(t178, x35);
											t177 = R([vbslq_u32(t176[0], t187[0], t177[0])]);
										}
										x36 = R([vbslq_u32(t173[0], t177[0], x36[0])]);
										let t188: R<1> = R([vandq_u32(t173[0], live[0])]);
										let t189 = x37;
										x37 = x37.wrapping_add(1u32);
									}
									let t190: R<1> = R([vbicq_u32(t172[0], x36[0])]);
									let mut t191: R<1> = x36;
									if any(&t190) {
										let t192 = ia897256240629e25(l, lid0, t190, x0, x4, x5, x29, x35);
										let t193: R<1> = R([vmvnq_u32(t192[0])]);
										t191 = R([vbslq_u32(t190[0], t193[0], t191[0])]);
									}
									let t194: R<1> = R([vandq_u32(t172[0], t191[0])]);
									if any(&t194) {
										t165 = R([vorrq_u32(t165[0], t194[0])]);
									}
									let t195: R<1> = R([vbicq_u32(vandq_u32(t172[0], live[0]), t165[0])]);
									if any(&t195) {
										let t196: R<1> = R([vaddq_u32(x28[0], t169[0])]);
										let t197 = splat(16u32);
										let t198: R<1> = R([vcgeq_u32(t196[0], t197[0])]);
										let t199: R<1> = R([vandq_u32(t195[0], t198[0])]);
										{
											let t200 = splat(2u32);
											res = R([vbslq_u32(t199[0], t200[0], res[0])]);
											live = R([vbicq_u32(live[0], t199[0])]);
										}
										let t201: R<1> = R([vbicq_u32(vandq_u32(t195[0], live[0]), t165[0])]);
										if any(&t201) {
											let t202 = splat(40u32);
											let t203: R<1> = R([vaddq_u32(x27[0], t202[0])]);
											let t204 = splat(8u32);
											let t205: R<1> = R([vmulq_u32(t204[0], x28[0])]);
											let t206: R<1> = R([vaddq_u32(t203[0], t205[0])]);
											let t207 = words1(t206);
											stj_u64(t201, x35, |j| (x1 as *mut u8).add(t207[j] as usize * 1));
											let t208 = x28;
											x28 = R([vsubq_u32(x28[0], t201[0])]);
										}
									}
								}
								let t209: R<1> = R([vandq_u32(t162[0], live[0])]);
								let t210 = x33;
								x33 = x33.wrapping_add(1u32);
								t162 = R([vandq_u32(t162[0], live[0])]);
							}
						}
						let t211: R<1> = R([vandq_u32(t153[0], live[0])]);
						let t212 = i7d19448374910ed6(l, lid0, t211, x0, x30);
						let t213 = i4482cd6f36c0d1a2(l, lid0, t211, x0, x30);
						let t214 = i8f0a5f94d9f4c15f(l, lid0, t211, x0, x4, x5, 0i32 != 0, t212, t213);
						x30 = R([vbslq_u32(t211[0], t214[0], x30[0])]);
						t153 = R([vandq_u32(t153[0], live[0])]);
					}
					let t215: R<1> = R([vbicq_u32(vandq_u32(t140[0], live[0]), t143[0])]);
					if any(&t215) {
						x38 = t4;
						x39 = 0u32;
						let mut t216 = t215;
						loop {
							let t217 = splat(x39);
							let t218: R<1> = R([vcltq_u32(t217[0], x28[0])]);
							t216 = R([vandq_u32(t216[0], t218[0])]);
							if !any(&t216) { break; }
							x40 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							let t219 = i9e732bb0c433a34c(l, lid0, t216, x0, x4, x5);
							let t220 = core::mem::transmute::<R<1>, [u32; 16]>(t216);
							for j in 0..16 { if t220[j] != 0 { core::ptr::copy(((t219.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x41.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
							x42 = i73db4e1a9f328985(l, lid0, t216, x41.as_mut_ptr() as *const u8, 0u32);
							let mut t221 = t216;
							loop {
								let t222 = splat(4294967295u32);
								let t223: R<1> = R([vcneq_u32(x42[0], t222[0])]);
								let t224: R<1> = R([vmvnq_u32(x40[0])]);
								let t225: R<1> = R([vandq_u32(t223[0], t224[0])]);
								t221 = R([vandq_u32(t221[0], t225[0])]);
								if !any(&t221) { break; }
								let t226 = i7d19448374910ed6(l, lid0, t221, x0, x42);
								let t227 = eq64(t226, x29);
								let t228: R<1> = R([vandq_u32(t221[0], t227[0])]);
								let mut t229: R<1> = t227;
								if any(&t228) {
									let t230 = i4482cd6f36c0d1a2(l, lid0, t228, x0, x42);
									let t231 = ge64s(t230, splat64(0i64 as u64));
									t229 = R([vbslq_u32(t228[0], t231[0], t229[0])]);
								}
								let t232: R<1> = R([vandq_u32(t221[0], t229[0])]);
								let mut t233: R<1> = t229;
								if any(&t232) {
									let t234: R<2>;
									let t235 = bits(&t232);
									if t235.count_ones() <= 2 {
										let t236 = core::mem::transmute::<R<1>, [u32; 16]>(x27);
										let mut t237 = [0u32; 32];
										let mut t238 = t235;
										while t238 != 0 {
											let j = t238.trailing_zeros() as usize;
											t238 &= t238 - 1;
											let t239 = if1017b8a9e56e99a(l, lid0, splat(u32::MAX), x1, t236[j], x39);
											let t240: u64 = t239 as u64;
											t237[j] = t240 as u32;
											t237[16 + j] = (t240 >> 32) as u32;
										}
										t234 = core::mem::transmute::<[u32; 32], R<2>>(t237);
									} else {
										let t241 = splat64(x1 as usize as u64);
										let t242 = splat(x39);
										t234 = ie2dd5800d7881037(l, lid0, t232, t241, x27, t242);
									}
									let t243 = splat64(x1 as usize as u64);
									let t244 = i8f395e3b5ec9b59a(l, lid0, t232, x0, t243, x4, x5, x42, t234);
									t233 = R([vbslq_u32(t232[0], t244[0], t233[0])]);
								}
								x40 = R([vbslq_u32(t221[0], t233[0], x40[0])]);
								let t245: R<1> = R([vandq_u32(t221[0], live[0])]);
								let t246 = i73db4e1a9f328985(l, lid0, t245, x41.as_mut_ptr() as *const u8, 0u32);
								x42 = R([vbslq_u32(t245[0], t246[0], x42[0])]);
							}
							let t247: R<1> = R([vmvnq_u32(x40[0])]);
							let t248: R<1> = R([vandq_u32(t216[0], t247[0])]);
							{
								let t249 = splat(1u32.wrapping_shl(x39 as u32));
								let t250: R<1> = R([vorrq_u32(x38[0], t249[0])]);
								x38 = R([vbslq_u32(t248[0], t250[0], x38[0])]);
							}
							let t251: R<1> = R([vandq_u32(t216[0], live[0])]);
							let t252 = x39;
							x39 = x39.wrapping_add(1u32);
						}
						x43 = t103;
						x44 = t4;
						x45 = t4;
						let mut t253 = Z1;
						let t254: R<1> = R([vandq_u32(t215[0], x6[0])]);
						let t255: R<1> = R([vbicq_u32(t215[0], x6[0])]);
						{
							let t256 = splat(1u32);
							t253 = R([vbslq_u32(t254[0], t256[0], t253[0])]);
						}
						{
							let t257: R<1> = R([vcneq_u32(x38[0], t4[0])]);
							let mut t258 = Z1;
							let t259: R<1> = R([vandq_u32(t255[0], t257[0])]);
							let t260: R<1> = R([vbicq_u32(t255[0], t257[0])]);
							{
								let t261 = splat(1u32);
								t258 = R([vbslq_u32(t259[0], t261[0], t258[0])]);
							}
							{
								t258 = R([vbslq_u32(t260[0], t4[0], t258[0])]);
							}
							let t262 = splat(1u32);
							let t263: R<1> = R([vaddq_u32(t262[0], t258[0])]);
							t253 = R([vbslq_u32(t255[0], t263[0], t253[0])]);
						}
						x46 = t253;
						let t264: R<1> = R([vcneq_u32(x38[0], t4[0])]);
						let t265: R<1> = R([vandq_u32(t215[0], t264[0])]);
						if any(&t265) {
							let t266 = i9e732bb0c433a34c(l, lid0, t265, x0, x4, x5);
							let t267 = core::mem::transmute::<R<1>, [u32; 16]>(t265);
							for j in 0..16 { if t267[j] != 0 { core::ptr::copy(((t266.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x47.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
							x48 = i73db4e1a9f328985(l, lid0, t265, x47.as_mut_ptr() as *const u8, 0u32);
							let mut t268 = t265;
							loop {
								let t269 = splat(4294967295u32);
								let t270: R<1> = R([vcneq_u32(x48[0], t269[0])]);
								t268 = R([vandq_u32(t268[0], t270[0])]);
								if !any(&t268) { break; }
								let mut t271 = Z1;
								x49 = i7d19448374910ed6(l, lid0, t268, x0, x48);
								let t272: R<1> = R([x49[0]]);
								let t273 = shrv64(x17, t272);
								let t274 = splat(1u32);
								let t275: R<1> = R([vandq_u32(t273[0], t274[0])]);
								let t276 = eq64(cat_w(t275, Z1), splat64(0u64));
								let t277: R<1> = R([vandq_u32(t268[0], t276[0])]);
								if any(&t277) {
									t271 = R([vorrq_u32(t271[0], t277[0])]);
								}
								let t278: R<1> = R([vbicq_u32(vandq_u32(t268[0], live[0]), t271[0])]);
								if any(&t278) {
									x50 = 0u32;
									let mut t279 = t278;
									loop {
										let t280 = splat(x50);
										let t281: R<1> = R([vcltq_u32(t280[0], x28[0])]);
										t279 = R([vandq_u32(t279[0], t281[0])]);
										if !any(&t279) { break; }
										let t282: R<1> = R([vshlq_u32(x38[0], vnegq_s32(vdupq_n_s32((x50 & 31) as i32)))]);
										let t283: R<1> = R([vandq_u32(t282[0], t274[0])]);
										let t284: R<1> = R([vcneq_u32(t283[0], t4[0])]);
										let t285: R<1> = R([vandq_u32(t279[0], t284[0])]);
										let mut t286: R<1> = t284;
										if any(&t285) {
											let t287: R<2>;
											let t288 = bits(&t285);
											if t288.count_ones() <= 2 {
												let t289 = core::mem::transmute::<R<1>, [u32; 16]>(x27);
												let mut t290 = [0u32; 32];
												let mut t291 = t288;
												while t291 != 0 {
													let j = t291.trailing_zeros() as usize;
													t291 &= t291 - 1;
													let t292 = if1017b8a9e56e99a(l, lid0, splat(u32::MAX), x1, t289[j], x50);
													let t293: u64 = t292 as u64;
													t290[j] = t293 as u32;
													t290[16 + j] = (t293 >> 32) as u32;
												}
												t287 = core::mem::transmute::<[u32; 32], R<2>>(t290);
											} else {
												let t294 = splat64(x1 as usize as u64);
												let t295 = splat(x50);
												t287 = ie2dd5800d7881037(l, lid0, t285, t294, x27, t295);
											}
											let t296 = splat64(x1 as usize as u64);
											let t297 = ia70887a74dee8d3e(l, lid0, t285, x0, t296, x4, x5, x48, t287);
											t286 = R([vbslq_u32(t285[0], t297[0], t286[0])]);
										}
										let t298: R<1> = R([vandq_u32(t279[0], t286[0])]);
										{
											let t299: R<1> = R([x49[0]]);
											let t300 = shlv64(splat64(1u64), t299);
											let t301 = x43 | t300;
											x43 = R(core::array::from_fn(|r| vbslq_u32(t298[0], t301[r], x43[r])));
										}
										let t302: R<1> = R([vandq_u32(t279[0], live[0])]);
										let t303 = x50;
										x50 = x50.wrapping_add(1u32);
									}
								}
								let t304: R<1> = R([vandq_u32(t268[0], live[0])]);
								let t305 = i73db4e1a9f328985(l, lid0, t304, x47.as_mut_ptr() as *const u8, 0u32);
								x48 = R([vbslq_u32(t304[0], t305[0], x48[0])]);
							}
							x51 = t103;
							let mut t306 = t265;
							loop {
								let t307 = !x51;
								let t308 = x43 & t307;
								let t309 = ne64(t308, splat64(0u64));
								t306 = R([vandq_u32(t306[0], t309[0])]);
								if !any(&t306) { break; }
								let mut t310 = Z1;
								let t311 = !x51;
								let t312 = x43 & t311;
								let t313: R<1>;
								let t314 = bits(&t306);
								if t314.count_ones() <= 2 {
									let t315 = core::mem::transmute::<R<2>, [u32; 32]>(t312);
									let mut t316 = [0u32; 16];
									let mut t317 = t314;
									while t317 != 0 {
										let j = t317.trailing_zeros() as usize;
										t317 &= t317 - 1;
										let t318 = i5cdd584c9bcaa26f(l, lid0, splat(u32::MAX), (t315[16 + j] as u64) << 32 | t315[j] as u64);
										t316[j] = t318;
									}
									t313 = core::mem::transmute::<[u32; 16], R<1>>(t316);
								} else {
									t313 = i26bf56edfd41bef0(l, lid0, t306, t312);
								}
								x52 = t313;
								let t319: R<1> = R([x52[0]]);
								let t320 = shlv64(splat64(1u64), t319);
								let t321 = x51 | t320;
								x51 = R(core::array::from_fn(|r| vbslq_u32(t306[0], t321[r], x51[r])));
								let t322 = splat(4294967295u32);
								x53 = t322;
								let t323 = i9e732bb0c433a34c(l, lid0, t306, x0, x4, x5);
								let t324 = core::mem::transmute::<R<1>, [u32; 16]>(t306);
								for j in 0..16 { if t324[j] != 0 { core::ptr::copy(((t323.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x54.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
								x55 = i73db4e1a9f328985(l, lid0, t306, x54.as_mut_ptr() as *const u8, 0u32);
								let mut t325 = t306;
								loop {
									let t326: R<1> = R([vcneq_u32(x55[0], t322[0])]);
									let t327: R<1> = R([vceqq_u32(x53[0], t322[0])]);
									let t328: R<1> = R([vandq_u32(t326[0], t327[0])]);
									t325 = R([vandq_u32(t325[0], t328[0])]);
									if !any(&t325) { break; }
									let t329 = i7d19448374910ed6(l, lid0, t325, x0, x55);
									let t330: R<1> = R([x52[0]]);
									let t331 = eq64(t329, cat_w(t330, Z1));
									let t332: R<1> = R([vandq_u32(t325[0], t331[0])]);
									let mut t333: R<1> = t331;
									if any(&t332) {
										let t334 = i4482cd6f36c0d1a2(l, lid0, t332, x0, x55);
										let t335 = eq64(t334, splat64(((-1i32) as i64) as u64));
										t333 = R([vbslq_u32(t332[0], t335[0], t333[0])]);
									}
									let t336: R<1> = R([vandq_u32(t325[0], t333[0])]);
									{
										x53 = R([vbslq_u32(t336[0], x55[0], x53[0])]);
									}
									let t337: R<1> = R([vandq_u32(t325[0], live[0])]);
									let t338 = i73db4e1a9f328985(l, lid0, t337, x54.as_mut_ptr() as *const u8, 0u32);
									x55 = R([vbslq_u32(t337[0], t338[0], x55[0])]);
								}
								let t339: R<1> = R([vceqq_u32(x53[0], t322[0])]);
								let t340: R<1> = R([vandq_u32(t306[0], t339[0])]);
								if any(&t340) {
									t310 = R([vorrq_u32(t310[0], t340[0])]);
								}
								let t341: R<1> = R([vbicq_u32(vandq_u32(t306[0], live[0]), t310[0])]);
								if any(&t341) {
									x56 = 0u32;
									let t342 = cat_w(lo(x52), Z1);
									let t343 = splat64(((-1i32) as i64) as u64);
									x57 = ibecb21b3fae94846(l, lid0, t341, x0, x4, x5, t342, t343);
									let mut t344 = t341;
									loop {
										let t345 = splat(x56);
										let t346: R<1> = R([vcltq_u32(t345[0], x57[0])]);
										t344 = R([vandq_u32(t344[0], t346[0])]);
										if !any(&t344) { break; }
										let mut t347 = Z1;
										let t348 = splat64(x1 as usize as u64);
										let t349 = splat(x56);
										let t350 = i64bc1c7bca73450e(l, lid0, t344, x0, t348, x4, x5, x53, t349, &mut x58);
										let t351 = splat(1u32);
										let t352: R<1> = R([vcneq_u32(t350[0], t351[0])]);
										let t353: R<1> = R([vandq_u32(t344[0], t352[0])]);
										if any(&t353) {
											t347 = R([vorrq_u32(t347[0], t353[0])]);
										}
										let t354: R<1> = R([vbicq_u32(vandq_u32(t344[0], live[0]), t347[0])]);
										if any(&t354) {
											let t355 = i9e732bb0c433a34c(l, lid0, t354, x0, x4, x5);
											let t356 = core::mem::transmute::<R<1>, [u32; 16]>(t354);
											for j in 0..16 { if t356[j] != 0 { core::ptr::copy(((t355.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x59.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
											x60 = i73db4e1a9f328985(l, lid0, t354, x59.as_mut_ptr() as *const u8, 0u32);
											let mut t357 = t354;
											loop {
												let t358: R<1> = R([vcneq_u32(x60[0], t322[0])]);
												t357 = R([vandq_u32(t357[0], t358[0])]);
												if !any(&t357) { break; }
												x61 = i7d19448374910ed6(l, lid0, t357, x0, x60);
												let t359: R<1> = R([x61[0]]);
												let t360 = shrv64(x17, t359);
												let t361: R<1> = R([vandq_u32(t360[0], t351[0])]);
												let t362 = ne64(cat_w(t361, Z1), splat64(0u64));
												let t363: R<1> = R([x61[0]]);
												let t364 = shrv64(x43, t363);
												let t365: R<1> = R([vandq_u32(t364[0], t351[0])]);
												let t366 = eq64(cat_w(t365, Z1), splat64(0u64));
												let t367: R<1> = R([vandq_u32(t362[0], t366[0])]);
												let t368: R<1> = R([vandq_u32(t357[0], t367[0])]);
												let mut t369: R<1> = t367;
												if any(&t368) {
													let t370 = splat64(x1 as usize as u64);
													let t371 = ia70887a74dee8d3e(l, lid0, t368, x0, t370, x4, x5, x60, x58);
													t369 = R([vbslq_u32(t368[0], t371[0], t369[0])]);
												}
												let t372: R<1> = R([vandq_u32(t357[0], t369[0])]);
												{
													let t373: R<1> = R([x61[0]]);
													let t374 = shlv64(splat64(1u64), t373);
													let t375 = x43 | t374;
													x43 = R(core::array::from_fn(|r| vbslq_u32(t372[0], t375[r], x43[r])));
												}
												let t376: R<1> = R([vandq_u32(t357[0], live[0])]);
												let t377 = i73db4e1a9f328985(l, lid0, t376, x59.as_mut_ptr() as *const u8, 0u32);
												x60 = R([vbslq_u32(t376[0], t377[0], x60[0])]);
											}
										}
										let t378: R<1> = R([vandq_u32(t344[0], live[0])]);
										let t379 = x56;
										x56 = x56.wrapping_add(1u32);
									}
								}
							}
							x62 = 0u32;
							let mut t380 = t265;
							loop {
								let t381 = splat(x62);
								let t382: R<1> = R([vcltq_u32(t381[0], x28[0])]);
								t380 = R([vandq_u32(t380[0], t382[0])]);
								if !any(&t380) { break; }
								x63 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								let t383 = i9e732bb0c433a34c(l, lid0, t380, x0, x4, x5);
								let t384 = core::mem::transmute::<R<1>, [u32; 16]>(t380);
								for j in 0..16 { if t384[j] != 0 { core::ptr::copy(((t383.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x64.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
								x65 = i73db4e1a9f328985(l, lid0, t380, x64.as_mut_ptr() as *const u8, 0u32);
								let mut t385 = t380;
								loop {
									let t386 = splat(4294967295u32);
									let t387: R<1> = R([vcneq_u32(x65[0], t386[0])]);
									let t388: R<1> = R([vmvnq_u32(x63[0])]);
									let t389: R<1> = R([vandq_u32(t387[0], t388[0])]);
									t385 = R([vandq_u32(t385[0], t389[0])]);
									if !any(&t385) { break; }
									let t390 = i4482cd6f36c0d1a2(l, lid0, t385, x0, x65);
									let t391 = lt64s(t390, splat64(0i64 as u64));
									let t392: R<1> = R([vandq_u32(t385[0], t391[0])]);
									let mut t393: R<1> = t391;
									if any(&t392) {
										let t394 = i7d19448374910ed6(l, lid0, t392, x0, x65);
										let t395: R<1> = R([t394[0]]);
										let t396 = shrv64(x43, t395);
										let t397 = splat(1u32);
										let t398: R<1> = R([vandq_u32(t396[0], t397[0])]);
										let t399 = ne64(cat_w(t398, Z1), splat64(0u64));
										t393 = R([vbslq_u32(t392[0], t399[0], t393[0])]);
									}
									let t400: R<1> = R([vandq_u32(t385[0], t393[0])]);
									let mut t401: R<1> = t393;
									if any(&t400) {
										let t402: R<2>;
										let t403 = bits(&t400);
										if t403.count_ones() <= 2 {
											let t404 = core::mem::transmute::<R<1>, [u32; 16]>(x27);
											let mut t405 = [0u32; 32];
											let mut t406 = t403;
											while t406 != 0 {
												let j = t406.trailing_zeros() as usize;
												t406 &= t406 - 1;
												let t407 = if1017b8a9e56e99a(l, lid0, splat(u32::MAX), x1, t404[j], x62);
												let t408: u64 = t407 as u64;
												t405[j] = t408 as u32;
												t405[16 + j] = (t408 >> 32) as u32;
											}
											t402 = core::mem::transmute::<[u32; 32], R<2>>(t405);
										} else {
											let t409 = splat64(x1 as usize as u64);
											let t410 = splat(x62);
											t402 = ie2dd5800d7881037(l, lid0, t400, t409, x27, t410);
										}
										let t411 = splat64(x1 as usize as u64);
										let t412 = i8f395e3b5ec9b59a(l, lid0, t400, x0, t411, x4, x5, x65, t402);
										t401 = R([vbslq_u32(t400[0], t412[0], t401[0])]);
									}
									x63 = R([vbslq_u32(t385[0], t401[0], x63[0])]);
									let t413: R<1> = R([vandq_u32(t385[0], live[0])]);
									let t414 = i73db4e1a9f328985(l, lid0, t413, x64.as_mut_ptr() as *const u8, 0u32);
									x65 = R([vbslq_u32(t413[0], t414[0], x65[0])]);
								}
								let t415: R<1> = R([vandq_u32(t380[0], x63[0])]);
								{
									let t416 = splat(1u32.wrapping_shl(x62 as u32));
									let t417: R<1> = R([vorrq_u32(x44[0], t416[0])]);
									x44 = R([vbslq_u32(t415[0], t417[0], x44[0])]);
								}
								let t418: R<1> = R([vandq_u32(t380[0], live[0])]);
								let t419 = x62;
								x62 = x62.wrapping_add(1u32);
							}
							let t420: R<1> = R([vmvnq_u32(x44[0])]);
							let t421: R<1> = R([vandq_u32(x38[0], t420[0])]);
							let t422: R<1> = R([vcneq_u32(t421[0], t4[0])]);
							let t423: R<1> = R([vandq_u32(t265[0], t422[0])]);
							{
								let t424 = splat(14u32);
								res = R([vbslq_u32(t423[0], t424[0], res[0])]);
								live = R([vbicq_u32(live[0], t423[0])]);
							}
							let t425: R<1> = R([vbicq_u32(vandq_u32(t265[0], live[0]), t143[0])]);
							if any(&t425) {
								let t426 = splat(1u32);
								x45 = R([vbslq_u32(t425[0], t426[0], x45[0])]);
								let t427: R<1> = R([vmvnq_u32(x6[0])]);
								let t428: R<1> = R([vandq_u32(t425[0], t427[0])]);
								if any(&t428) {
									let t429 = i9e732bb0c433a34c(l, lid0, t428, x0, x4, x5);
									let t430 = core::mem::transmute::<R<1>, [u32; 16]>(t428);
									for j in 0..16 { if t430[j] != 0 { core::ptr::copy(((t429.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x66.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
									x67 = i73db4e1a9f328985(l, lid0, t428, x66.as_mut_ptr() as *const u8, 0u32);
									let mut t431 = t428;
									loop {
										let t432 = splat(4294967295u32);
										let t433: R<1> = R([vcneq_u32(x67[0], t432[0])]);
										t431 = R([vandq_u32(t431[0], t433[0])]);
										if !any(&t431) { break; }
										let t434 = i4482cd6f36c0d1a2(l, lid0, t431, x0, x67);
										let t435 = lt64s(t434, splat64(0i64 as u64));
										let t436: R<1> = R([vandq_u32(t431[0], t435[0])]);
										let mut t437: R<1> = t435;
										if any(&t436) {
											let t438 = i7d19448374910ed6(l, lid0, t436, x0, x67);
											let t439: R<1> = R([t438[0]]);
											let t440 = shrv64(x43, t439);
											let t441: R<1> = R([vandq_u32(t440[0], t426[0])]);
											let t442 = ne64(cat_w(t441, Z1), splat64(0u64));
											t437 = R([vbslq_u32(t436[0], t442[0], t437[0])]);
										}
										let t443: R<1> = R([vandq_u32(t431[0], t437[0])]);
										let mut t444: R<1> = t437;
										if any(&t443) {
											let t445 = splat64(a1 as usize as u64);
											let t446 = splat(a0);
											let t447 = splat(4u32);
											let t448 = i35c2d45e0abb7129(l, lid0, t443, t445, t446, x67, t447);
											let t449: R<1>;
											let t450 = bits(&t443);
											if t450.count_ones() <= 2 {
												let t451 = core::mem::transmute::<R<2>, [u32; 32]>(t448);
												let mut t452 = [0u32; 16];
												let mut t453 = t450;
												while t453 != 0 {
													let j = t453.trailing_zeros() as usize;
													t453 &= t453 - 1;
													let t454 = i2010b12be95456c5(l, lid0, splat(u32::MAX), x1, ((t451[16 + j] as u64) << 32 | t451[j] as u64) as i64);
													t452[j] = if t454 { u32::MAX } else { 0 };
												}
												t449 = core::mem::transmute::<[u32; 16], R<1>>(t452);
											} else {
												let t455 = splat64(x1 as usize as u64);
												t449 = iff1fc6988d50357f(l, lid0, t443, t455, t448);
											}
											let t456: R<1> = R([vmvnq_u32(t449[0])]);
											t444 = R([vbslq_u32(t443[0], t456[0], t444[0])]);
										}
										let t457: R<1> = R([vandq_u32(t431[0], t444[0])]);
										{
											let t458 = x45;
											x45 = R([vsubq_u32(x45[0], t457[0])]);
										}
										let t459: R<1> = R([vandq_u32(t431[0], live[0])]);
										let t460 = i73db4e1a9f328985(l, lid0, t459, x66.as_mut_ptr() as *const u8, 0u32);
										x67 = R([vbslq_u32(t459[0], t460[0], x67[0])]);
									}
								}
							}
						}
						let t461: R<1> = R([vbicq_u32(vandq_u32(t215[0], live[0]), t143[0])]);
						if any(&t461) {
							let t462 = i9e732bb0c433a34c(l, lid0, t461, x0, x4, x5);
							let t463 = core::mem::transmute::<R<1>, [u32; 16]>(t461);
							for j in 0..16 { if t463[j] != 0 { core::ptr::copy(((t462.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x68.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
							let t464: R<1> = R([vmvnq_u32(x6[0])]);
							let t465: R<1> = R([vandq_u32(t461[0], t464[0])]);
							if any(&t465) {
								x69 = i73db4e1a9f328985(l, lid0, t465, x68.as_mut_ptr() as *const u8, 0u32);
								let mut t466 = t465;
								loop {
									let t467 = splat(4294967295u32);
									let t468: R<1> = R([vcneq_u32(x69[0], t467[0])]);
									t466 = R([vandq_u32(t466[0], t468[0])]);
									if !any(&t466) { break; }
									let t469 = i7d19448374910ed6(l, lid0, t466, x0, x69);
									let t470 = eq64(t469, x29);
									let t471: R<1> = R([vandq_u32(t466[0], t470[0])]);
									let mut t472: R<1> = t470;
									if any(&t471) {
										let t473 = i4482cd6f36c0d1a2(l, lid0, t471, x0, x69);
										let t474 = ge64s(t473, splat64(0i64 as u64));
										t472 = R([vbslq_u32(t471[0], t474[0], t472[0])]);
									}
									let t475: R<1> = R([vandq_u32(t466[0], t472[0])]);
									let mut t476: R<1> = t472;
									if any(&t475) {
										let t477 = splat64(a1 as usize as u64);
										let t478 = splat(a0);
										let t479 = splat(4u32);
										let t480 = i35c2d45e0abb7129(l, lid0, t475, t477, t478, x69, t479);
										let t481: R<1>;
										let t482 = bits(&t475);
										if t482.count_ones() <= 2 {
											let t483 = core::mem::transmute::<R<2>, [u32; 32]>(t480);
											let mut t484 = [0u32; 16];
											let mut t485 = t482;
											while t485 != 0 {
												let j = t485.trailing_zeros() as usize;
												t485 &= t485 - 1;
												let t486 = i2010b12be95456c5(l, lid0, splat(u32::MAX), x1, ((t483[16 + j] as u64) << 32 | t483[j] as u64) as i64);
												t484[j] = if t486 { u32::MAX } else { 0 };
											}
											t481 = core::mem::transmute::<[u32; 16], R<1>>(t484);
										} else {
											let t487 = splat64(x1 as usize as u64);
											t481 = iff1fc6988d50357f(l, lid0, t475, t487, t480);
										}
										let t488: R<1> = R([vmvnq_u32(t481[0])]);
										t476 = R([vbslq_u32(t475[0], t488[0], t476[0])]);
									}
									let t489: R<1> = R([vandq_u32(t466[0], t476[0])]);
									{
										let t490 = x46;
										x46 = R([vsubq_u32(x46[0], t489[0])]);
									}
									let t491: R<1> = R([vandq_u32(t466[0], live[0])]);
									let t492 = i73db4e1a9f328985(l, lid0, t491, x68.as_mut_ptr() as *const u8, 0u32);
									x69 = R([vbslq_u32(t491[0], t492[0], x69[0])]);
								}
							}
							let t493 = splat(12u32);
							let t494: R<1> = R([vaddq_u32(x27[0], t493[0])]);
							let t495 = words1(t494);
							stj_u32(t461, x28, |j| (x1 as *mut u8).add(t495[j] as usize * 1));
							let t496 = splat(16u32);
							let t497: R<1> = R([vaddq_u32(x27[0], t496[0])]);
							let t498 = words1(t497);
							stj_u32(t461, x44, |j| (x1 as *mut u8).add(t498[j] as usize * 1));
							let t499 = splat(20u32);
							let t500: R<1> = R([vaddq_u32(x27[0], t499[0])]);
							let t501 = words1(t500);
							stj_u32(t461, x38, |j| (x1 as *mut u8).add(t501[j] as usize * 1));
							let t502: R<1> = R([vaddq_u32(x27[0], t0[0])]);
							let t503 = words1(t502);
							stj_u32(t461, x45, |j| (x1 as *mut u8).add(t503[j] as usize * 1));
							let t504 = splat(36u32);
							let t505: R<1> = R([vaddq_u32(x27[0], t504[0])]);
							let t506 = words1(t505);
							stj_u32(t461, x46, |j| (x1 as *mut u8).add(t506[j] as usize * 1));
							let t507 = splat(24u32);
							let t508: R<1> = R([vaddq_u32(x27[0], t507[0])]);
							let t509 = words1(t508);
							stj_u64(t461, x43, |j| (x1 as *mut u8).add(t509[j] as usize * 1));
						}
					}
					let t510: R<1> = R([vandq_u32(t140[0], live[0])]);
					let t511 = x26;
					x26 = x26.wrapping_add(1u32);
					t140 = R([vandq_u32(t140[0], live[0])]);
				}
				if any(&live) {
					res = R([vbslq_u32(live[0], t4[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}


//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wave_head_scan_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb49f1545f581269(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	let [mut x20, mut x24, mut x26, mut x27, mut x31, mut x32, mut x33, mut x34, mut x35, mut x37, mut x39, mut x41, mut x42, mut x45, mut x46, mut x48, mut x50, mut x51, mut x52, mut x54, mut x55, mut x58, mut x60, mut x61, mut x62, mut x64, mut x67, mut x69, mut x70] = [Z1; 29];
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
			let t16 = i83fa59a4959f6ff7(l, lid0, live, x11, x14, x15, x23, x17, x18);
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
						x60 = ie11e48f1876853ef(l, lid0, t403, arg0, x11, x12, x13, x14, t15.as_ptr(), x15, x16, x59, x17, x18);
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
							x64 = ie11e48f1876853ef(l, lid0, t444, arg0, x11, x12, x13, x14, t15.as_ptr(), x15, x16, x63, x17, x18);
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
							let t505 = i83fa59a4959f6ff7(l, lid0, splat(u32::MAX), x11, x14, x15, x65, x17, x18);
							t503[j] = vgetq_lane_u32::<0>(t505[0]);
						}
						t501 = core::mem::transmute::<[u32; 16], R<1>>(t503);
					} else {
						t501 = i83fa59a4959f6ff7(l, lid0, t498, x11, x14, x15, x65, x17, x18);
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
								let t538 = i83fa59a4959f6ff7(l, lid0, splat(u32::MAX), x11, x14, x15, x68, x17, x18);
								t536[j] = vgetq_lane_u32::<0>(t538[0]);
							}
							t534 = core::mem::transmute::<[u32; 16], R<1>>(t536);
						} else {
							t534 = i83fa59a4959f6ff7(l, lid0, t531, x11, x14, x15, x68, x17, x18);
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
						let t551 = x68;
						x68 = x68.wrapping_add(1u32);
					}
					let t552: R<1> = R([vceqq_u32(x67[0], t11[0])]);
					let t553: R<1> = R([vandq_u32(t531[0], t552[0])]);
					if any(&t553) {
						t533 = R([vorrq_u32(t533[0], t553[0])]);
					}
					let t554: R<1> = R([vbicq_u32(vandq_u32(t531[0], live[0]), t533[0])]);
					if any(&t554) {
						let t555: R<2>;
						let t556 = bits(&t554);
						if t556.count_ones() <= 2 {
							let mut t557 = [0u32; 32];
							let mut t558 = t556;
							while t558 != 0 {
								let j = t558.trailing_zeros() as usize;
								t558 &= t558 - 1;
								let t559: u32 = (arg1.wrapping_add((5u32.wrapping_add(x66) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t560 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t559);
								let t561: u64 = t560 as usize as u64;
								t557[j] = t561 as u32;
								t557[16 + j] = (t561 >> 32) as u32;
							}
							t555 = core::mem::transmute::<[u32; 32], R<2>>(t557);
						} else {
							let t562: u32 = (arg1.wrapping_add((5u32.wrapping_add(x66) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t563 = i23fa898e87babca6(l, lid0, t554, arg0, t562);
							t555 = splat64(t563 as usize as u64);
						}
						x69 = i5867f467bf142651(l, lid0, t554, t555, x67);
						let t564 = splat(4294967295u32);
						let t565: R<1> = R([vceqq_u32(x69[0], t564[0])]);
						let mut t566 = Z1;
						let t567: R<1> = R([vandq_u32(t554[0], t565[0])]);
						let t568: R<1> = R([vbicq_u32(t554[0], t565[0])]);
						{
							let t569 = splat(268435455u32);
							t566 = R([vbslq_u32(t567[0], t569[0], t566[0])]);
						}
						{
							t566 = R([vbslq_u32(t568[0], x69[0], t566[0])]);
						}
						x70 = t566;
						x71 = 0u32;
						let mut t570 = t554;
						loop {
							let t571 = splat(if x71 < x19 { u32::MAX } else { 0 });
							t570 = R([vandq_u32(t570[0], t571[0])]);
							if !any(&t570) { break; }
							let mut t572 = Z1;
							let t573: R<1>;
							let t574 = bits(&t570);
							if t574.count_ones() <= 2 {
								let mut t575 = [0u32; 16];
								let mut t576 = t574;
								while t576 != 0 {
									let j = t576.trailing_zeros() as usize;
									t576 &= t576 - 1;
									let t577 = i83fa59a4959f6ff7(l, lid0, splat(u32::MAX), x11, x14, x15, x71, x17, x18);
									t575[j] = vgetq_lane_u32::<0>(t577[0]);
								}
								t573 = core::mem::transmute::<[u32; 16], R<1>>(t575);
							} else {
								t573 = i83fa59a4959f6ff7(l, lid0, t570, x11, x14, x15, x71, x17, x18);
							}
							let t578 = splat(x66);
							let t579: R<1> = R([vcneq_u32(t573[0], t578[0])]);
							let t580: R<1> = R([vbicq_u32(t570[0], t579[0])]);
							let mut t581: R<1> = t579;
							if any(&t580) {
								let t582: R<1>;
								let t583 = bits(&t580);
								if t583.count_ones() <= 2 {
									let mut t584 = [0u32; 16];
									let mut t585 = t583;
									while t585 != 0 {
										let j = t585.trailing_zeros() as usize;
										t585 &= t585 - 1;
										let t586 = i3ba7e686f7be7010(l, lid0, splat(u32::MAX), x11, x14, x15, x71, x17);
										t584[j] = vgetq_lane_u32::<0>(t586[0]);
									}
									t582 = core::mem::transmute::<[u32; 16], R<1>>(t584);
								} else {
									t582 = i3ba7e686f7be7010(l, lid0, t580, x11, x14, x15, x71, x17);
								}
								t581 = R([vbslq_u32(t580[0], t582[0], t581[0])]);
							}
							let t587: R<1> = R([vandq_u32(t570[0], t581[0])]);
							if any(&t587) {
								t572 = R([vorrq_u32(t572[0], t587[0])]);
							}
							let t588: R<1> = R([vbicq_u32(vandq_u32(t570[0], live[0]), t572[0])]);
							if any(&t588) {
								let t589 = splat(1610612736u32);
								let t590: R<1> = R([vorrq_u32(t589[0], x70[0])]);
								let t591: R<1>;
								let t592 = bits(&t588);
								if t592.count_ones() <= 2 {
									let mut t593 = [0u32; 16];
									let mut t594 = t592;
									while t594 != 0 {
										let j = t594.trailing_zeros() as usize;
										t594 &= t594 - 1;
										let t595 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x15, x71, 3u32);
										t593[j] = t595;
									}
									t591 = core::mem::transmute::<[u32; 16], R<1>>(t593);
								} else {
									let t596 = ida1ddee9d697f8f3(l, lid0, t588, x15, x71, 3u32);
									t591 = splat(t596);
								}
								let t597 = words1(t591);
								stj_u32(t588, t590, |j| (x15 as *mut u8).add(t597[j] as usize * 1));
								let t598 = splat(268435455u32);
								let t599: R<1> = R([vcneq_u32(x70[0], t598[0])]);
								let t600: R<1> = R([vandq_u32(t588[0], t599[0])]);
								{
									let t601 = x70;
									x70 = R([vsubq_u32(x70[0], t600[0])]);
									let t602 = x22 + splat64(1u64);
									let t603 = x22;
									x22 = R(core::array::from_fn(|r| vbslq_u32(t600[0], t602[r], x22[r])));
								}
							}
							let t604: R<1> = R([vandq_u32(t570[0], live[0])]);
							let t605 = x71;
							x71 = x71.wrapping_add(1u32);
						}
					}
					let t606: R<1> = R([vandq_u32(t531[0], live[0])]);
					let t607 = x66;
					x66 = x66.wrapping_add(1u32);
				}
				let t608 = splat64((x25.wrapping_add(344usize) as *const u64).read_unaligned()) + x22;
				let t609 = core::mem::transmute::<R<2>, [u32; 32]>(t608);
				let t610 = bits(&live);
				if t610 != 0 { let j = 31 - t610.leading_zeros() as usize; (x25.wrapping_add(344usize) as *mut u64).write_unaligned((t609[16 + j] as u64) << 32 | t609[j] as u64); }
			}
		}
	}
}

/// `clif_f16_start`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb63414ee8087003(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i6fc9e7a31181365f(l, lid0, live, x0, x1, x2);
	let t1 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t2 = lda_u32(t1, live);
	res = idac1e0f63776b4cc(l, lid0, live, t0, t2);
	return res;
}

/// `rec_b`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibb7674d75d83d8a0(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t1, 192);
	let t3 = splat(2u32);
	let t4: R<1> = R([vmulq_u32(t3[0], x1[0])]);
	let t5: R<1> = R([vaddq_u32(t4[0], x2[0])]);
	let t6 = ix_on(live, t0);
	let t7 = ld_u32(x0b.wrapping_add(92u64 as usize) as *const u8, t6, 192);
	let t8: R<1> = R([vmulq_u32(t5[0], t7[0])]);
	let t9: R<1> = R([vaddq_u32(t8[0], x3[0])]);
	let t10 = splat(64u32);
	let t11: R<1> = R([vmulq_u32(t9[0], t10[0])]);
	res = R([vaddq_u32(t2[0], t11[0])]);
	return res;
}

/// `probe_val`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibbf8b7bab701af3c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	if (((x0.wrapping_add(8usize) as *const *const u8).read_unaligned()) == (((0u64) as u64 as usize as *const u8))) {
		let t0: i64;
		if ((x1) == (0u32)) {
			t0 = (x0.wrapping_add(96usize) as *const i64).read_unaligned();
		} else {
			t0 = (x0.wrapping_add(104usize) as *const i64).read_unaligned();
		}
		res = t0;
		return res;
	}
	if (((x0.wrapping_add(132usize) as *const u32).read_unaligned()) != (4294967295u32)) {
		res = ((x0.wrapping_add(8usize) as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(132usize) as *const u32).read_unaligned().wrapping_add(8u32.wrapping_mul(x1)) as u64) as usize) as *const i64).read_unaligned();
		return res;
	}
	let t1: u32 = ((x0.wrapping_add(120usize) as *const u64).read_unaligned().wrapping_shr((4u32.wrapping_mul(x1) as u64) as u32) as u32) & 15u32;
	res = i4f183bad7316eb74(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), (x0.wrapping_add(128usize) as *const u32).read_unaligned(), t1);
	return res;
}

/// `probe_none`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc1ed14890ec2f46(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> [u8; 208] {
	let mut x2 = [0u8; 208];
	let mut live = k;
	let mut res: [u8; 208] = [0u8; 208];
	if !any(&live) { return res; }
	((x2.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x0);
	((x2.as_mut_ptr() as *const u8).wrapping_add(140usize) as *mut u32).write_unaligned(x1);
	((x2.as_mut_ptr() as *const u8).wrapping_add(144usize) as *mut u32).write_unaligned(4294967295u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(148usize) as *mut u32).write_unaligned(x1);
	((x2.as_mut_ptr() as *const u8).wrapping_add(136usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(152usize) as *mut u32).write_unaligned(2u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(156usize) as *mut u32).write_unaligned(4294967295u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(160usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(164usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(168usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(172usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(176usize) as *mut u64).write_unaligned(0u64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(184usize) as *mut u32).write_unaligned(4294967295u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(192usize) as *mut i64).write_unaligned(0i64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(200usize) as *mut i64).write_unaligned(0i64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(0u64 as u64 as usize as *const u8);
	((x2.as_mut_ptr() as *const u8).wrapping_add(128usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(132usize) as *mut u32).write_unaligned(4294967295u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(96usize) as *mut i64).write_unaligned(0i64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(104usize) as *mut i64).write_unaligned(0i64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(112usize) as *mut u64).write_unaligned(0u64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(120usize) as *mut u64).write_unaligned(0u64);
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 208]).read_unaligned();
	return res;
}

/// `merge_sort_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc20968873cce2b3(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = i4be8b3c344c51e9f(l, lid0, live, t0.as_ptr(), t2.as_ptr(), x5);
	let t3 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i9275b3101f096f32(l, lid0, live, (t0.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned(), t3, (x2.wrapping_add(16usize) as *const u32).read_unaligned(), x8.wrapping_add(432usize));
	res = x9;
	return res;
}

/// `rel_get`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc61fadce402ebef(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = i0f670d6835133b61(l, lid0, live, x0, 0u32, x1, x2, 0u64);
	return res;
}

/// `enc_forms`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibc7919842fe8f80f(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t1, 192);
	let t3: R<1> = R([vcltq_u32(x2[0], t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u32(x0b.wrapping_add(72u64 as usize) as *const u8, t5, 192);
		let t7 = splat(1u32);
		let t8: R<1> = R([vcneq_u32(t6[0], t7[0])]);
		let mut t9 = Z1;
		let t10: R<1> = R([vandq_u32(t4[0], t8[0])]);
		let t11: R<1> = R([vbicq_u32(t4[0], t8[0])]);
		{
			t9 = R([vbslq_u32(t10[0], t7[0], t9[0])]);
		}
		if any(&t11) {
			let t12 = ix_on(t11, t0);
			let t13 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t12, 192);
			let t14: R<1>;
			let t15 = bits(&t11);
			if t15.count_ones() <= 2 {
				let t16 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
				let t17 = core::mem::transmute::<R<1>, [u32; 16]>(t13);
				let t18 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
				let mut t19 = [0u32; 16];
				let mut t20 = t15;
				while t20 != 0 {
					let j = t20.trailing_zeros() as usize;
					t20 &= t20 - 1;
					let t21 = i59c15114f03ac938(l, lid0, splat(u32::MAX), ((t16[16 + j] as u64) << 32 | t16[j] as u64) as usize as *const u8, t17[j], t18[j]);
					t19[j] = t21;
				}
				t14 = core::mem::transmute::<[u32; 16], R<1>>(t19);
			} else {
				t14 = i62ef088df2aa164c(l, lid0, t11, x1, t13, x2);
			}
			let t22 = Z1;
			let t23: R<1> = R([vcneq_u32(t14[0], t22[0])]);
			let mut t24 = Z1;
			let t25: R<1> = R([vandq_u32(t11[0], t23[0])]);
			let t26: R<1> = R([vbicq_u32(t11[0], t23[0])]);
			{
				let t27 = splat(6u32);
				t24 = R([vbslq_u32(t25[0], t27[0], t24[0])]);
			}
			{
				let t28 = splat(3u32);
				t24 = R([vbslq_u32(t26[0], t28[0], t24[0])]);
			}
			t9 = R([vbslq_u32(t11[0], t24[0], t9[0])]);
		}
		res = R([vbslq_u32(t4[0], t9[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t29 = ix_on(live, t0);
		let t30 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t29, 192);
		let t31 = ix_on(live, t0);
		let t32 = ld_u32(x0b.wrapping_add(80u64 as usize) as *const u8, t31, 192);
		let t33: R<1> = R([vaddq_u32(t30[0], t32[0])]);
		let t34: R<1> = R([vcgeq_u32(x2[0], t33[0])]);
		let t35 = ix_on(live, t0);
		let t36 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t35, 192);
		let t37: R<1> = R([vsubq_u32(x2[0], t36[0])]);
		let t38 = ix_on(live, t0);
		let t39 = ld_u32(x0b.wrapping_add(80u64 as usize) as *const u8, t38, 192);
		let t40: R<1> = R([vsubq_u32(t37[0], t39[0])]);
		let t41 = ix_on(live, t0);
		let t42 = ld_u32(x0b.wrapping_add(76u64 as usize) as *const u8, t41, 192);
		let t43: R<1> = R([vcgeq_u32(t40[0], t42[0])]);
		let t44: R<1> = R([vandq_u32(t34[0], t43[0])]);
		let t45: R<1> = R([vandq_u32(live[0], t44[0])]);
		{
			let t46 = Z1;
			res = R([vbslq_u32(t45[0], t46[0], res[0])]);
			live = R([vbicq_u32(live[0], t45[0])]);
		}
		if any(&live) {
			let t47 = splat(1u32);
			res = R([vbslq_u32(live[0], t47[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `k0_item`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibcf0a954b55e32d3(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: R<1>, x4b: *const u8, x4i: u32, x5: &mut R<1>) -> R<1> {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: *const u8 = core::ptr::null();
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = i57debe07090db760(l, lid0, live, arg0, arg2);
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = iedeb8262966b3b5c(l, lid0, live, x7);
	let t0 = iabd999a9a86e77a5(l, lid0, live, x9);
	let t1 = i6fb247a44eee1e74(l, lid0, live, x6, x9);
	let t2 = splat(2u32);
	let t3: R<1> = R([vmulq_u32(t2[0], x3[0])]);
	let t4 = Z1;
	let t5: R<1> = R([vaddq_u32(t3[0], t4[0])]);
	let t6 = splat(4u32);
	let t7: R<1> = R([vmulq_u32(t6[0], t5[0])]);
	let t8 = splat(t0.wrapping_add(36u32.wrapping_mul(t1)));
	let t9: R<1> = R([vaddq_u32(t8[0], t7[0])]);
	let t10 = ix_on(live, t9);
	let t11 = ld_u32(x6 as *const u8, t10, 1);
	(*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t11[0], (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0].0[0])]);
	let t12 = i6149a585546ca756(l, lid0, live, arg0, x7, x8, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0]);
	let t13 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t13[j] != 0 { core::ptr::copy(((t12.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176)), (x4b as *const u8).wrapping_add((x4i.wrapping_add(j as u32) as usize).wrapping_mul(288)) as *mut u8, 176); } }
	let t14 = iad27f547e8f12d89(l, lid0, live, x7, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0]);
	let t15 = iota(x4i);
	let t16 = words1(t15);
	stj_u64(live, t14, |j| (x4b.wrapping_add(176u64 as usize) as *mut u8).add(t16[j] as usize * 288));
	let t17 = splat64(((x6.wrapping_add(388usize) as *const u32).read_unaligned() as i64) as u64);
	let t18 = words1(t15);
	stj_u64(live, t17, |j| (x4b.wrapping_add(184u64 as usize) as *mut u8).add(t18[j] as usize * 288));
	let t19 = splat64(((x6.wrapping_add(392usize) as *const u32).read_unaligned() as i64) as u64);
	let t20 = words1(t15);
	stj_u64(live, t19, |j| (x4b.wrapping_add(192u64 as usize) as *mut u8).add(t20[j] as usize * 288));
	let t21 = splat64(((x6.wrapping_add(396usize) as *const u32).read_unaligned() as i64) as u64);
	let t22 = words1(t15);
	stj_u64(live, t21, |j| (x4b.wrapping_add(200u64 as usize) as *mut u8).add(t22[j] as usize * 288));
	let t23 = splat64(((x6.wrapping_add(412usize) as *const u32).read_unaligned() as i64) as u64);
	let t24 = words1(t15);
	stj_u64(live, t23, |j| (x4b.wrapping_add(208u64 as usize) as *mut u8).add(t24[j] as usize * 288));
	let t25 = splat64(((x6.wrapping_add(416usize) as *const u32).read_unaligned() as i64) as u64);
	let t26 = words1(t15);
	stj_u64(live, t25, |j| (x4b.wrapping_add(216u64 as usize) as *mut u8).add(t26[j] as usize * 288));
	let t27 = splat64(((x6.wrapping_add(400usize) as *const u32).read_unaligned() as i64) as u64);
	let t28 = words1(t15);
	stj_u64(live, t27, |j| (x4b.wrapping_add(224u64 as usize) as *mut u8).add(t28[j] as usize * 288));
	let t29 = splat64(((x6.wrapping_add(404usize) as *const u32).read_unaligned() as i64) as u64);
	let t30 = words1(t15);
	stj_u64(live, t29, |j| (x4b.wrapping_add(232u64 as usize) as *mut u8).add(t30[j] as usize * 288));
	let t31 = splat64(((x6.wrapping_add(408usize) as *const u32).read_unaligned() as i64) as u64);
	let t32 = words1(t15);
	stj_u64(live, t31, |j| (x4b.wrapping_add(240u64 as usize) as *mut u8).add(t32[j] as usize * 288));
	let t33 = splat64(((x6.wrapping_add(420usize) as *const u32).read_unaligned() as i64) as u64);
	let t34 = words1(t15);
	stj_u64(live, t33, |j| (x4b.wrapping_add(248u64 as usize) as *mut u8).add(t34[j] as usize * 288));
	let t35 = splat64(((x6.wrapping_add(424usize) as *const u32).read_unaligned() as i64) as u64);
	let t36 = words1(t15);
	stj_u64(live, t35, |j| (x4b.wrapping_add(256u64 as usize) as *mut u8).add(t36[j] as usize * 288));
	let t37 = splat64(x6 as usize as u64);
	let t38 = words1(t15);
	stj_u64(live, t37, |j| (x4b.wrapping_add(264u64 as usize) as *mut u8).add(t38[j] as usize * 288));
	let t39 = splat(x9);
	let t40 = words1(t15);
	stj_u32(live, t39, |j| (x4b.wrapping_add(272u64 as usize) as *mut u8).add(t40[j] as usize * 288));
	let t41 = words1(t15);
	stj_u32(live, x3, |j| (x4b.wrapping_add(276u64 as usize) as *mut u8).add(t41[j] as usize * 288));
	let t42 = words1(t15);
	stj_u32(live, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0], |j| (x4b.wrapping_add(280u64 as usize) as *mut u8).add(t42[j] as usize * 288));
	let t43 = iabd999a9a86e77a5(l, lid0, live, x9);
	let t44 = i6fb247a44eee1e74(l, lid0, live, x6, x9);
	let t45: R<1> = R([vmulq_u32(t2[0], x3[0])]);
	let t46 = splat(1u32);
	let t47: R<1> = R([vaddq_u32(t45[0], t46[0])]);
	let t48: R<1> = R([vmulq_u32(t6[0], t47[0])]);
	let t49 = splat(t43.wrapping_add(36u32.wrapping_mul(t44)));
	let t50: R<1> = R([vaddq_u32(t49[0], t48[0])]);
	let t51 = ix_on(live, t50);
	res = ld_u32(x6 as *const u8, t51, 1);
	return res;
}

/// `wave_join_count_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibcfd127bb8111ebb(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i6c8e98bfafafbb28(l, lid0, live, t0);
	return res;
}

/// `intern_scan_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd03912201acf7ca(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `wv_set_row`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd061457d81b382a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(8u32.wrapping_mul((x0.wrapping_add(324usize) as *const u32).read_unaligned()));
	let t1: R<1> = R([vmulq_u32(t0[0], x1[0])]);
	let t2 = splat(384u32.wrapping_add(16u32.wrapping_mul((x0.wrapping_add(320usize) as *const u32).read_unaligned())));
	res = R([vaddq_u32(t2[0], t1[0])]);
	return res;
}

/// `i128_pick`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd10874c239b7478(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32) -> [[u8; 16]; 16] {
	let [mut x3_0, mut x3_8] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 16]; 16] = [[0u8; 16]; 16];
	if !any(&live) { return res; }
	let mut t0 = Z2;
	let t1: R<1> = R([vandq_u32(live[0], x0[0])]);
	let t2: R<1> = R([vbicq_u32(live[0], x0[0])]);
	if any(&t1) {
		let t3 = iota(x1i);
		let t4 = ix_on(t1, t3);
		let t5 = ld_u64(x1b as *const u8, t4, 16);
		t0 = R(core::array::from_fn(|r| vbslq_u32(t1[0], t5[r], t0[r])));
	}
	if any(&t2) {
		let t6 = iota(x2i);
		let t7 = ix_on(t2, t6);
		let t8 = ld_u64(x2b as *const u8, t7, 16);
		t0 = R(core::array::from_fn(|r| vbslq_u32(t2[0], t8[r], t0[r])));
	}
	x3_0 = t0;
	let mut t9 = Z2;
	let t10: R<1> = R([vandq_u32(live[0], x0[0])]);
	let t11: R<1> = R([vbicq_u32(live[0], x0[0])]);
	if any(&t10) {
		let t12 = iota(x1i);
		let t13 = ix_on(t10, t12);
		let t14 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t13, 16);
		t9 = R(core::array::from_fn(|r| vbslq_u32(t10[0], t14[r], t9[r])));
	}
	if any(&t11) {
		let t15 = iota(x2i);
		let t16 = ix_on(t11, t15);
		let t17 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t16, 16);
		t9 = R(core::array::from_fn(|r| vbslq_u32(t11[0], t17[r], t9[r])));
	}
	x3_8 = t9;
	let mut t18 = [[0u8; 16]; 16];
	let t19 = core::mem::transmute::<R<2>, [u32; 32]>(x3_0);
	let t20 = core::mem::transmute::<R<2>, [u32; 32]>(x3_8);
	for j in 0..16 { (t18[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t19[16 + j] as u64) << 32 | t19[j] as u64); (t18[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t20[16 + j] as u64) << 32 | t20[j] as u64) as i64); }
	for j in 0..16 { { res[j] = (((t18.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `state_get`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd39f3c7ac914b14(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i785e2817ffd84874(l, lid0, live, x0, x1, x2);
	let t1 = splat64(x0 as usize as u64);
	let t2 = i134db8613b1ab0de(l, lid0, live, t1, t0);
	let t3 = splat(x2);
	let t4 = splat(x3);
	res = i81ec57fa4bfb0930(l, lid0, live, t2.as_ptr() as *const u8, 0u32, t3, t4);
	return res;
}

/// `k0_pass_scan_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd6483ca9693a879(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i061bd83fd2f3be87(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i061bd83fd2f3be87(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `semi_key`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd78982129eb9cb4(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: u32, x3: R<1>, x4: &mut R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = 1i32 != 0;
	let t1 = ic1beadb6af54abce(l, lid0, live, arg0, x1, x2, t0, x3, &mut (*x4));
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(1i32 as u32);
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4 = 0i32 != 0;
		let t5 = ic1beadb6af54abce(l, lid0, live, arg0, x1, x2, t4, x3, &mut (*x4));
		let mut t6 = Z1;
		let t7: R<1> = R([vandq_u32(live[0], t5[0])]);
		let t8: R<1> = R([vbicq_u32(live[0], t5[0])]);
		{
			let t9 = splat((-1i32) as u32);
			t6 = R([vbslq_u32(t7[0], t9[0], t6[0])]);
		}
		{
			let t10 = splat(0i32 as u32);
			t6 = R([vbslq_u32(t8[0], t10[0], t6[0])]);
		}
		res = R([vbslq_u32(live[0], t6[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `probe_cmp`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibd9324792f64ff4f(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>) -> R<1> {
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
			let t5 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t6 = [0u32; 16];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), ((t5[16 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, x4);
				t6[j] = t8;
			}
			t3 = core::mem::transmute::<[u32; 16], R<1>>(t6);
		} else {
			let t9 = splat(x4);
			t3 = i046cb95311d890c8(l, lid0, t0, x0, t9);
		}
		x5 = ic4134684a6deac3e(l, lid0, t0, x1b, x1i, x2, t3);
		let t10: R<2>;
		let t11 = bits(&t0);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let mut t13 = [0u32; 32];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), ((t12[16 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x4);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[16 + j] = (t16 >> 32) as u32;
			}
			t10 = core::mem::transmute::<[u32; 32], R<2>>(t13);
		} else {
			t10 = ib7ea59d01a9d09cb(l, lid0, t0, x0, x4);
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

/// `clif_f16_side`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibda2be0d5585d43e(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> u64 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u64 = 0;
	let mut x17: u64 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u64 = 0;
	let mut x21: u64 = 0;
	let mut x22: u64 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u64 = 0;
	x4 = i8efd9c99f6e4b838(l, lid0, splat(u32::MAX), x0, x1, 44u32.wrapping_add(4u32.wrapping_mul(x2)));
	x5 = i8efd9c99f6e4b838(l, lid0, splat(u32::MAX), x0, x1, 60u32.wrapping_add(4u32.wrapping_mul(x2)));
	x6 = x3.wrapping_shr(10u32 as u32);
	let t0 = ifdf990ae77f4e02b(l, lid0, splat(u32::MAX), x0, x1, x5, x6.wrapping_mul(4u32), 4u32);
	x7 = t0 as u32;
	let t1 = ifdf990ae77f4e02b(l, lid0, splat(u32::MAX), x0, x1, x5, x6.wrapping_mul(4u32).wrapping_add(4u32), 4u32);
	x8 = t1 as u32;
	let t2 = i8efd9c99f6e4b838(l, lid0, splat(u32::MAX), x0, x1, 4u32);
	x9 = t2.wrapping_add(255u32).wrapping_shr(8u32 as u32);
	x10 = i5a8e63d4f8652547(l, lid0, splat(u32::MAX), 4u32, x9.wrapping_sub(x6.wrapping_mul(4u32)));
	x11 = x3.wrapping_shr(8u32 as u32) & 3u32;
	let t3: u32;
	if ((x11) == (0u32)) {
		t3 = 0u32;
	} else {
		let t4 = i5a8e63d4f8652547(l, lid0, splat(u32::MAX), x7.wrapping_add(2u32.wrapping_mul(x11.wrapping_sub(1u32))), x8);
		let t5 = ifdf990ae77f4e02b(l, lid0, splat(u32::MAX), x0, x1, x4, t4, 2u32);
		t3 = t5 as u32;
	}
	x12 = t3;
	let t6 = i5a8e63d4f8652547(l, lid0, splat(u32::MAX), x7.wrapping_add(2u32.wrapping_mul(x11)), x8);
	let t7 = ifdf990ae77f4e02b(l, lid0, splat(u32::MAX), x0, x1, x4, t6, 2u32);
	x13 = t7 as u32;
	x14 = x7.wrapping_add(2u32.wrapping_mul(x10));
	x15 = x3 & 255u32;
	x16 = 9259542123273814144u64;
	x17 = (x15 as u64).wrapping_mul(72340172838076673u64);
	x18 = x12;
	x19 = x12;
	loop {
		if !(x19 < x13) { break; }
		let t8 = i5a8e63d4f8652547(l, lid0, splat(u32::MAX), x14.wrapping_add(x19), x8);
		x20 = ifdf990ae77f4e02b(l, lid0, splat(u32::MAX), x0, x1, x4, t8, 8u32);
		x21 = (x20 | x16).wrapping_sub(x17 & (!x16));
		x22 = x16 & (((!x20) & x17) | ((!(x20 ^ x17)) & (!x21)));
		x23 = x13.wrapping_sub(x19);
		let t9: u64;
		if ((x23) >= (8u32)) {
			t9 = x22;
		} else {
			t9 = x22 & 1u64.wrapping_shl((8u32.wrapping_mul(x23) as u64) as u32).wrapping_sub(1u64);
		}
		let t10 = i810d938260f55650(l, lid0, splat(u32::MAX), t9);
		x18 = x18.wrapping_add(t10);
		x19 = x19.wrapping_add(8u32);
	}
	x12 = x18;
	let t11 = i8efd9c99f6e4b838(l, lid0, splat(u32::MAX), x0, x1, 16u32);
	x24 = t11.wrapping_shr((4u32.wrapping_mul(x2).wrapping_add(16u32) & 31u32) as u32) & 15u32;
	let t12 = i5a8e63d4f8652547(l, lid0, splat(u32::MAX), x7.wrapping_add(2u32.wrapping_mul(x10.wrapping_sub(1u32))), x8);
	let t13 = ifdf990ae77f4e02b(l, lid0, splat(u32::MAX), x0, x1, x4, t12, 2u32);
	x25 = t13 as u32;
	x26 = i5a8e63d4f8652547(l, lid0, splat(u32::MAX), x14.wrapping_add(x25).wrapping_add(x12.wrapping_mul(x24)), x8);
	let t14 = ifdf990ae77f4e02b(l, lid0, splat(u32::MAX), x0, x1, x4, x26, 8u32);
	let t15 = i23d466352d98c3fc(l, lid0, splat(u32::MAX), x24);
	res = t14 & t15;
	return res;
}

/// `merge_stats_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibdd5359f609cf162(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = if57ed0de0523c2c6(l, lid0, live, t0.as_ptr(), x8);
		t4 = i98854e79d964f87d(l, lid0, live, t5.as_ptr());
	}
	res = t4;
	return res;
}

/// `wave_source_count_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibdfe278a8b529165(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i73eb3fd03774fbb0(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i73eb3fd03774fbb0(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `enc_b`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe1f146320daeb4e(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b as *const u8, t1, 32);
	let t3 = Z1;
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(x3[0], t4[0])]);
	let mut t6 = Z2;
	let t7: R<1> = R([vandq_u32(live[0], t5[0])]);
	let t8: R<1> = R([vbicq_u32(live[0], t5[0])]);
	if any(&t7) {
		let t9 = ix_on(t7, t0);
		let t10 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t9, 32);
		let t11: R<1> = R([vaddq_u32(t10[0], x2[0])]);
		let t12 = i41fc74cc41f83f38(l, lid0, t7, x0b, x0i, t11, t3);
		t6 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t12[r], t6[r])));
	}
	{
		let t13 = splat64(0i64 as u64);
		t6 = R(core::array::from_fn(|r| vbslq_u32(t8[0], t13[r], t6[r])));
	}
	res = t6;
	return res;
}

/// `runs_nets`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe37619447d73233(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	res = x0.wrapping_add((x0.wrapping_add(624usize) as *const u64).read_unaligned() as usize);
	return res;
}

/// `ic_runs`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe3b12774145c74b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	let t0 = idbd574e8f70b9cd0(l, lid0, live, x0, 56u32, 8u32);
	res = x0.wrapping_add((t0 as u64) as usize);
	return res;
}

/// `text_next`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe52f8ac600b8d44(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: &mut R<1>, x2: &mut R<1>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a2: bool = (x0.wrapping_add(16usize) as *const bool).read_unaligned();
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(a0);
	let t1: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(t1[0], live[0])]);
	if any(&t2) {
		res = Z1;
		return res;
	}
	let t3 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
	let t4 = splat(1u32);
	let t5: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t4[0])]);
	(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t5[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
	let t6 = ix_on(live, t3);
	x3 = ld_u8(a1 as *const u8, t6, 1);
	let t7 = splat(92u32);
	let t8: R<1> = R([vcneq_u32(x3[0], t7[0])]);
	let t9: R<1> = R([vorrq_u32(vdupq_n_u32(if !a2 { u32::MAX } else { 0 }), t8[0])]);
	let t10: R<1> = R([vandq_u32(t9[0], live[0])]);
	if any(&t10) {
		let t11 = splat(128u32);
		let t12: R<1> = R([vcltq_u32(x3[0], t11[0])]);
		let mut t13 = Z1;
		let t14: R<1> = R([vandq_u32(live[0], t12[0])]);
		let t15: R<1> = R([vbicq_u32(live[0], t12[0])]);
		{
			t13 = R([vbslq_u32(t14[0], t4[0], t13[0])]);
		}
		{
			let t16 = splat(224u32);
			let t17: R<1> = R([vcltq_u32(x3[0], t16[0])]);
			let mut t18 = Z1;
			let t19: R<1> = R([vandq_u32(t15[0], t17[0])]);
			let t20: R<1> = R([vbicq_u32(t15[0], t17[0])]);
			{
				let t21 = splat(2u32);
				t18 = R([vbslq_u32(t19[0], t21[0], t18[0])]);
			}
			{
				let t22 = splat(240u32);
				let t23: R<1> = R([vcltq_u32(x3[0], t22[0])]);
				let mut t24 = Z1;
				let t25: R<1> = R([vandq_u32(t20[0], t23[0])]);
				let t26: R<1> = R([vbicq_u32(t20[0], t23[0])]);
				{
					let t27 = splat(3u32);
					t24 = R([vbslq_u32(t25[0], t27[0], t24[0])]);
				}
				{
					let t28 = splat(4u32);
					t24 = R([vbslq_u32(t26[0], t28[0], t24[0])]);
				}
				t18 = R([vbslq_u32(t20[0], t24[0], t18[0])]);
			}
			t13 = R([vbslq_u32(t15[0], t18[0], t13[0])]);
		}
		x4 = t13;
		(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x3[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
		x5 = 1u32;
		loop {
			let t29 = splat(x5);
			let t30: R<1> = R([vcltq_u32(t29[0], x4[0])]);
			let t31: R<1> = R([vcltq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t0[0])]);
			let t32: R<1> = R([vandq_u32(t30[0], t31[0])]);
			let t33: R<1> = R([vandq_u32(t32[0], live[0])]);
			if !any(&t33) { break; }
			let t34 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
			let t35: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t4[0])]);
			(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t35[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
			let t36 = ix_on(live, t34);
			let t37 = ld_u8(a1 as *const u8, t36, 1);
			let t38: R<1> = R([vshlq_u32(t37[0], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))]);
			let t39: R<1> = R([vorrq_u32((*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0], t38[0])]);
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t39[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			let t40 = x5;
			x5 = x5.wrapping_add(1u32);
		}
		res = x4;
		return res;
	}
	let t41: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t0[0])]);
	let t42: R<1> = R([vandq_u32(t41[0], live[0])]);
	if any(&t42) {
		let t43 = if4a548d2324559dc(l, lid0, live, t7, &mut (*x2));
		res = splat(t43);
		return res;
	}
	let t44 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
	let t45: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t4[0])]);
	(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t45[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
	let t46 = ix_on(live, t44);
	x6 = ld_u8(a1 as *const u8, t46, 1);
	let t47 = R([vdupq_n_u32(6)]);
	let t48: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(117u32)), vdupq_n_u32(5), t47[0])]);
	let t49: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(114u32)), vdupq_n_u32(4), t48[0])]);
	let t50: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(116u32)), vdupq_n_u32(3), t49[0])]);
	let t51: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(110u32)), vdupq_n_u32(2), t50[0])]);
	let t52: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(92u32)), vdupq_n_u32(1), t51[0])]);
	let t53: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(34u32)), Z, t52[0])]);
	let t54 = t53;
	't55: {
		let t56: R<1> = R([vandq_u32(live[0], vcleq_u32(t54[0], Z))]);
		if any(&t56) {
			let t57 = splat(34u32);
			let t58 = if4a548d2324559dc(l, lid0, t56, t57, &mut (*x2));
			let t59 = splat(t58);
			res = R([vbslq_u32(t56[0], t59[0], res[0])]);
			live = R([vbicq_u32(live[0], t56[0])]);
		}
		let t60: R<1> = R([vandq_u32(live[0], vcleq_u32(t54[0], vdupq_n_u32(1)))]);
		if any(&t60) {
			let t61 = if4a548d2324559dc(l, lid0, t60, t7, &mut (*x2));
			let t62 = splat(t61);
			res = R([vbslq_u32(t60[0], t62[0], res[0])]);
			live = R([vbicq_u32(live[0], t60[0])]);
		}
		let t63: R<1> = R([vandq_u32(live[0], vcleq_u32(t54[0], vdupq_n_u32(2)))]);
		if any(&t63) {
			let t64 = splat(10u32);
			let t65 = if4a548d2324559dc(l, lid0, t63, t64, &mut (*x2));
			let t66 = splat(t65);
			res = R([vbslq_u32(t63[0], t66[0], res[0])]);
			live = R([vbicq_u32(live[0], t63[0])]);
		}
		let t67: R<1> = R([vandq_u32(live[0], vcleq_u32(t54[0], vdupq_n_u32(3)))]);
		if any(&t67) {
			let t68 = splat(9u32);
			let t69 = if4a548d2324559dc(l, lid0, t67, t68, &mut (*x2));
			let t70 = splat(t69);
			res = R([vbslq_u32(t67[0], t70[0], res[0])]);
			live = R([vbicq_u32(live[0], t67[0])]);
		}
		let t71: R<1> = R([vandq_u32(live[0], vcleq_u32(t54[0], vdupq_n_u32(4)))]);
		if any(&t71) {
			let t72 = splat(13u32);
			let t73 = if4a548d2324559dc(l, lid0, t71, t72, &mut (*x2));
			let t74 = splat(t73);
			res = R([vbslq_u32(t71[0], t74[0], res[0])]);
			live = R([vbicq_u32(live[0], t71[0])]);
		}
		let t75: R<1> = R([vandq_u32(live[0], vcleq_u32(t54[0], vdupq_n_u32(5)))]);
		if any(&t75) {
			let t76 = i64e0c9f3bfe358cb(l, lid0, t75, x0, &mut (*x1));
			x7 = R([vbslq_u32(t75[0], t76[0], x7[0])]);
			let t77 = splat(4294967295u32);
			let t78: R<1> = R([vceqq_u32(x7[0], t77[0])]);
			let mut t79 = Z1;
			let t80: R<1> = R([vandq_u32(t75[0], t78[0])]);
			let t81: R<1> = R([vbicq_u32(t75[0], t78[0])]);
			{
				t79 = R([vbslq_u32(t80[0], t77[0], t79[0])]);
			}
			if any(&t81) {
				let t82 = if4a548d2324559dc(l, lid0, t81, x7, &mut (*x2));
				let t83 = splat(t82);
				t79 = R([vbslq_u32(t81[0], t83[0], t79[0])]);
			}
			res = R([vbslq_u32(t75[0], t79[0], res[0])]);
			live = R([vbicq_u32(live[0], t75[0])]);
		}
		let t84: R<1> = R([vandq_u32(live[0], vcleq_u32(t54[0], vdupq_n_u32(6)))]);
		if any(&t84) {
			let t85 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
			let t86: R<1> = R([vsubq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t4[0])]);
			(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t84[0], t86[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
			let t87 = if4a548d2324559dc(l, lid0, t84, t7, &mut (*x2));
			let t88 = splat(t87);
			res = R([vbslq_u32(t84[0], t88[0], res[0])]);
			live = R([vbicq_u32(live[0], t84[0])]);
		}
	}
	res
}

/// `house_word`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibe660331f38e0100(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2>;
	if (40u32) == 8u32 && ((x1.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add((8u32).wrapping_mul(x2))) as u64) + 15 * ((40u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t1 = (x0 as *const u8).add((x1.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(8u32.wrapping_mul(x2)) as usize) * 1);
		let t2 = vld2q_u32((t1 as *const u32).add(0));
		t0 = R([t2.0, t2.1]);
	} else {
		let mut t3 = Z2;
		if ((x1.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add((8u32).wrapping_mul(x2))) as u64) + 15 * ((40u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t4 = (x0 as *const u8).add((x1.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(8u32.wrapping_mul(x2)) as usize) * 1);
			let t5 = (40u32 as usize) * 1;
			t3 = ldj_u64(|j| t4.add(j * t5) as *const u8);
		} else {
			let t6: R<1> = R([vmlaq_u32(vdupq_n_u32(x1.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(8u32.wrapping_mul(x2))), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(40u32))]);
			let t7 = ix_on(live, t6);
			t3 = ld_u64(x0 as *const u8, t7, 1);
		}
		t0 = t3;
	}
	res = t0;
	return res;
}

/// `clif_f16_view`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibec2856a1e328437(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x1 + splat64((x2.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	res = lda_u32(t0, live);
	return res;
}

/// `wv_proposed`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibec65a89844ec1d6(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<2>, x4: R<1>) -> R<1> {
	let mut x13 = [[0u8; 208]; 16];
	let mut x8: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x11, mut x12, mut x14] = [Z1; 8];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 120);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 120);
	let t5 = i7c06c1558ed043dc(l, lid0, live, t4, x2);
	x5 = id498eff907f92423(l, lid0, live, t2, t5);
	let t6 = ix_on(live, t0);
	let t7 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t6, 120);
	x6 = i4e7f85ed6c92bde8(l, lid0, live, t7, x2);
	let t8 = Z1;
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
	let t21 = iad5df55d7c5124bd(l, lid0, live, t20, x1);
	let t22 = splat(4294967295u32);
	let t23 = i801c678f97a6cd5d(l, lid0, live, t10, t12, t14, t16, t18, x0b.wrapping_add(40u64 as usize), x0i, t21, t22, t8, t8, t8, t22);
	let t24 = ix_on(live, t0);
	let t25 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t24, 120);
	let t26 = ix_on(live, t0);
	let t27 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t26, 120);
	let t28 = ix_on(live, t0);
	let t29 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t28, 120);
	let t30 = splat(2u32);
	let t31 = i5eb6b67aede8ef98(l, lid0, live, t27, t29, t30);
	let t32: R<1> = R([t31[0]]);
	let t33 = t25 + cat_w(t32, Z1);
	let t34 = lda_u32(t33, live);
	x9 = ib7942784f7b0431c(l, lid0, live, t23.as_ptr() as *const u8, 0u32, x5, x6, t34);
	let t35: R<1> = R([vceqq_u32(x9[0], t22[0])]);
	let t36: R<1> = R([vandq_u32(live[0], t35[0])]);
	{
		res = R([vbslq_u32(t36[0], t8[0], res[0])]);
		live = R([vbicq_u32(live[0], t36[0])]);
	}
	if any(&live) {
		let t37 = splat(4u32);
		x10 = R([vceqq_u32(x6[0], t37[0])]);
		let t38 = ix_on(live, t0);
		let t39 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t38, 120);
		let t40: R<1>;
		let t41 = bits(&live);
		if t41.count_ones() <= 2 {
			let t42 = core::mem::transmute::<R<2>, [u32; 32]>(t39);
			let t43 = core::mem::transmute::<R<1>, [u32; 16]>(x5);
			let mut t44 = [0u32; 16];
			let mut t45 = t41;
			while t45 != 0 {
				let j = t45.trailing_zeros() as usize;
				t45 &= t45 - 1;
				let t46 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t42[16 + j] as u64) << 32 | t42[j] as u64) as usize as *const u8, t43[j], 2u32);
				t44[j] = t46;
			}
			t40 = core::mem::transmute::<[u32; 16], R<1>>(t44);
		} else {
			t40 = i5fc9e3d704c246fd(l, lid0, live, t39, x5, 2u32);
		}
		x11 = t40;
		let t47: R<1> = R([vceqq_u32(x11[0], t22[0])]);
		let t48: R<1> = R([vandq_u32(x10[0], t47[0])]);
		let t49: R<1> = R([vandq_u32(live[0], t48[0])]);
		{
			res = R([vbslq_u32(t49[0], t8[0], res[0])]);
			live = R([vbicq_u32(live[0], t49[0])]);
		}
		if any(&live) {
			let mut t50 = Z1;
			let t51: R<1> = R([vandq_u32(live[0], x10[0])]);
			let t52: R<1> = R([vbicq_u32(live[0], x10[0])]);
			if any(&t51) {
				let t53 = ix_on(t51, t0);
				let t54 = ld_u64(x0b as *const u8, t53, 120);
				let t55: R<1>;
				let t56 = bits(&t51);
				if t56.count_ones() <= 2 {
					let t57 = core::mem::transmute::<R<2>, [u32; 32]>(t54);
					let t58 = core::mem::transmute::<R<1>, [u32; 16]>(x11);
					let mut t59 = [0u32; 16];
					let mut t60 = t56;
					while t60 != 0 {
						let j = t60.trailing_zeros() as usize;
						t60 &= t60 - 1;
						let t61 = iee458facd14e4bd0(l, lid0, splat(u32::MAX), ((t57[16 + j] as u64) << 32 | t57[j] as u64) as usize as *const u8, t58[j]);
						t59[j] = vgetq_lane_u32::<0>(t61[0]);
					}
					t55 = core::mem::transmute::<[u32; 16], R<1>>(t59);
				} else {
					t55 = i1076c85d08a18ff8(l, lid0, t51, t54, x11);
				}
				t50 = R([vbslq_u32(t51[0], t55[0], t50[0])]);
			}
			{
				t50 = R([vbslq_u32(t52[0], t8[0], t50[0])]);
			}
			x12 = t50;
			let t62 = i92deb87be45d8b16(l, lid0, live, t23.as_ptr() as *const u8, 0u32, x2, x5, x9);
			let t63 = core::mem::transmute::<R<1>, [u32; 16]>(live);
			for j in 0..16 { if t63[j] != 0 { core::ptr::copy(((t62.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x13.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
			x14 = i096bc9f7df4d6733(l, lid0, live, x13.as_mut_ptr() as *const u8, 0u32);
			let mut t64 = live;
			loop {
				let t65: R<1> = R([vcneq_u32(x14[0], t22[0])]);
				t64 = R([vandq_u32(t64[0], t65[0])]);
				if !any(&t64) { break; }
				let mut t66 = Z1;
				let t67: R<1> = R([vandq_u32(t64[0], x10[0])]);
				let mut t68: R<1> = x10;
				if any(&t67) {
					let t69: R<1> = R([vcgeq_u32(x14[0], x12[0])]);
					let t70: R<1> = R([vbicq_u32(t67[0], t69[0])]);
					let mut t71: R<1> = t69;
					if any(&t70) {
						let t72 = ix_on(t70, t0);
						let t73 = ld_u64(x0b as *const u8, t72, 120);
						let t74 = ic8804ddb89aa1363(l, lid0, t70, t73, x11, x14);
						let t75: R<1> = R([vmvnq_u32(t74[0])]);
						t71 = R([vbslq_u32(t70[0], t75[0], t71[0])]);
					}
					t68 = R([vbslq_u32(t67[0], t71[0], t68[0])]);
				}
				let t76: R<1> = R([vandq_u32(t64[0], t68[0])]);
				if any(&t76) {
					t66 = R([vorrq_u32(t66[0], t76[0])]);
				}
				let t77: R<1> = R([vbicq_u32(vandq_u32(t64[0], live[0]), t66[0])]);
				if any(&t77) {
					let t78 = idcea9400387bc94d(l, lid0, t77, t23.as_ptr() as *const u8, 0u32, x2, x5, x9, x14);
					let t79: R<1> = R([vmvnq_u32(t78[0])]);
					let t80: R<1> = R([vandq_u32(t77[0], t79[0])]);
					if any(&t80) {
						t66 = R([vorrq_u32(t66[0], t80[0])]);
					}
					let t81: R<1> = R([vbicq_u32(vandq_u32(t77[0], live[0]), t66[0])]);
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
						let t94: R<1>;
						let t95 = bits(&t81);
						if t95.count_ones() <= 2 {
							let t96 = core::mem::transmute::<R<2>, [u32; 32]>(t93);
							let t97 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
							let mut t98 = [0u32; 16];
							let mut t99 = t95;
							while t99 != 0 {
								let j = t99.trailing_zeros() as usize;
								t99 &= t99 - 1;
								let t100 = ic5dbd219deeb38f0(l, lid0, splat(u32::MAX), ((t96[16 + j] as u64) << 32 | t96[j] as u64) as usize as *const u8, t97[j]);
								t98[j] = t100;
							}
							t94 = core::mem::transmute::<[u32; 16], R<1>>(t98);
						} else {
							t94 = iad5df55d7c5124bd(l, lid0, t81, t93, x1);
						}
						let t101 = i801c678f97a6cd5d(l, lid0, t81, t83, t85, t87, t89, t91, x0b.wrapping_add(40u64 as usize), x0i, t22, x2, x5, x9, x14, t94);
						let t102: R<1> = R([vaddq_u32(x4[0], x7[0])]);
						let t103 = i40a2b3d7d09d0219(l, lid0, t81, t101.as_ptr() as *const u8, 0u32, x1, 0i32 != 0, x3, t102);
						let t104: R<1> = R([vaddq_u32(x7[0], t103[0])]);
						x7 = R([vbslq_u32(t81[0], t104[0], x7[0])]);
					}
				}
				let t105: R<1> = R([vandq_u32(t64[0], live[0])]);
				let t106 = i096bc9f7df4d6733(l, lid0, t105, x13.as_mut_ptr() as *const u8, 0u32);
				x14 = R([vbslq_u32(t105[0], t106[0], x14[0])]);
			}
			res = R([vbslq_u32(live[0], x7[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `ch_arity`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibecb21b3fae94846(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<2>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(16usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x6 = [[0u8; 208]; 16];
	let [mut x5, mut x7] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if ((a0) == (4294967295u32)) {
		res = Z1;
		return res;
	}
	x5 = Z1;
	let t0 = i4c9f629ea6ab4098(l, lid0, live, a1, a0, 0u32, x1, 1u32, x2);
	let t1 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
	x7 = i73db4e1a9f328985(l, lid0, live, x6.as_mut_ptr() as *const u8, 0u32);
	let mut t2 = live;
	loop {
		let t3 = splat(4294967295u32);
		let t4: R<1> = R([vcneq_u32(x7[0], t3[0])]);
		t2 = R([vandq_u32(t2[0], t4[0])]);
		if !any(&t2) { break; }
		let t5 = splat64(a1 as usize as u64);
		let t6 = splat(a0);
		let t7 = splat(2u32);
		let t8 = i35c2d45e0abb7129(l, lid0, t2, t5, t6, x7, t7);
		let t9 = eq64(t8, x3);
		let t10: R<1> = R([vandq_u32(t2[0], t9[0])]);
		let mut t11: R<1> = t9;
		if any(&t10) {
			let t12 = splat(3u32);
			let t13 = i35c2d45e0abb7129(l, lid0, t10, t5, t6, x7, t12);
			let t14 = eq64(t13, x4);
			t11 = R([vbslq_u32(t10[0], t14[0], t11[0])]);
		}
		let t15: R<1> = R([vandq_u32(t2[0], t11[0])]);
		{
			let t16 = x5;
			x5 = R([vsubq_u32(x5[0], t15[0])]);
		}
		let t17: R<1> = R([vandq_u32(t2[0], live[0])]);
		x7 = i73db4e1a9f328985(l, lid0, t17, x6.as_mut_ptr() as *const u8, 0u32);
	}
	res = x5;
	return res;
}

/// `layer_part_rows`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ibee5f59461fdcb3a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>) -> [[u8; 8]; 16] {
    let a0: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(48usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(60usize) as *const u32).read_unaligned();
    let a3: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a4: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let [mut x3, mut x2_0, mut x2_4] = [Z1; 3];
	let mut live = k;
	let mut res: [[u8; 8]; 16] = [[0u8; 8]; 16];
	if !any(&live) { return res; }
	let t0 = Z1;
	x2_0 = t0;
	x2_4 = t0;
	let t1 = splat(a0);
	x2_0 = t1;
	x2_4 = splat(a1);
	let mut t2: bool = a2 == 4294967295u32;
	if !t2 {
		t2 = a3;
	}
	if t2 {
		let mut t3 = [[0u8; 8]; 16];
		let t4 = core::mem::transmute::<R<1>, [u32; 16]>(x2_0);
		let t5 = core::mem::transmute::<R<1>, [u32; 16]>(x2_4);
		for j in 0..16 { (t3[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t4[j]); (t3[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t5[j]); }
		for j in 0..16 { { res[j] = (((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		return res;
	}
	x3 = i283942dd52ea3fda(l, lid0, live, x0, x1);
	let t6 = splat(4294967295u32);
	let t7: R<1> = R([vceqq_u32(x3[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	if any(&t8) {
		x2_4 = R([vbslq_u32(t8[0], x2_0[0], x2_4[0])]);
		let mut t9 = [[0u8; 8]; 16];
		let t10 = core::mem::transmute::<R<1>, [u32; 16]>(x2_0);
		let t11 = core::mem::transmute::<R<1>, [u32; 16]>(x2_4);
		for j in 0..16 { (t9[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t10[j]); (t9[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t11[j]); }
		let t12 = core::mem::transmute::<R<1>, [u32; 16]>(t8);
		for j in 0..16 { if t12[j] != 0 { res[j] = (((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		live = R([vbicq_u32(live[0], t8[0])]);
	}
	if any(&live) {
		let t13: R<2>;
		let t14 = bits(&live);
		if t14.count_ones() <= 2 {
			let t15 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t16 = [0u32; 32];
			let mut t17 = t14;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), a4, t15[j], 4u32);
				t16[j] = vgetq_lane_u32::<0>(t18[0]);
				t16[16 + j] = vgetq_lane_u32::<0>(t18[1]);
			}
			t13 = core::mem::transmute::<[u32; 32], R<2>>(t16);
		} else {
			let t19 = splat64(a4 as usize as u64);
			let t20 = splat(4u32);
			t13 = ifcc406ae282bdf4e(l, lid0, live, t19, x3, t20);
		}
		let t21: R<1> = R([t13[0]]);
		x2_0 = R([vaddq_u32(t1[0], t21[0])]);
		let t22: R<2>;
		let t23 = bits(&live);
		if t23.count_ones() <= 2 {
			let t24 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t25 = [0u32; 32];
			let mut t26 = t23;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), a4, t24[j], 2u32);
				t25[j] = vgetq_lane_u32::<0>(t27[0]);
				t25[16 + j] = vgetq_lane_u32::<0>(t27[1]);
			}
			t22 = core::mem::transmute::<[u32; 32], R<2>>(t25);
		} else {
			let t28 = splat64(a4 as usize as u64);
			let t29 = splat(2u32);
			t22 = ifcc406ae282bdf4e(l, lid0, live, t28, x3, t29);
		}
		let t30: R<1> = R([t22[0]]);
		x2_4 = R([vaddq_u32(x2_0[0], t30[0])]);
		let mut t31 = [[0u8; 8]; 16];
		let t32 = core::mem::transmute::<R<1>, [u32; 16]>(x2_0);
		let t33 = core::mem::transmute::<R<1>, [u32; 16]>(x2_4);
		for j in 0..16 { (t31[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t32[j]); (t31[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t33[j]); }
		let t34 = core::mem::transmute::<R<1>, [u32; 16]>(live);
		for j in 0..16 { if t34[j] != 0 { res[j] = (((t31.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}


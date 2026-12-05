//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wave_head_scan_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i61c58898892da7ae(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
			let t16 = i266138b07be78a8d(l, lid0, live, x11, x14, x15, x23, x17, x18);
			let t17 = splat(4294967295u32);
			let t18: R<1> = R([vcneq_u32(t16[0], t17[0])]);
			let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
			let mut t20: R<1> = t18;
			if any(&t19) {
				let t21: R<1>;
				let t22 = bits(&t19);
				if t22.count_ones() <= 2 {
					let mut t23 = [0u32; 8];
					let mut t24 = t22;
					while t24 != 0 {
						let j = t24.trailing_zeros() as usize;
						t24 &= t24 - 1;
						let t25 = iac4933a38f1421b1(l, lid0, splat(u32::MAX), x11, x14, x15, x23, x17);
						t23[j] = vgetq_lane_u32::<0>(t25[0]);
					}
					t21 = core::mem::transmute::<[u32; 8], R<1>>(t23);
				} else {
					t21 = iac4933a38f1421b1(l, lid0, t19, x11, x14, x15, x23, x17);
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
							let mut t50 = [0u32; 16];
							let mut t51 = t49;
							while t51 != 0 {
								let j = t51.trailing_zeros() as usize;
								t51 &= t51 - 1;
								let t52: u32 = (arg1.wrapping_add((5u32.wrapping_add(x28) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t53 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t52);
								let t54: u64 = t53 as usize as u64;
								t50[j] = t54 as u32;
								t50[8 + j] = (t54 >> 32) as u32;
							}
							t48 = core::mem::transmute::<[u32; 16], R<2>>(t50);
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
							let t60 = core::mem::transmute::<R<2>, [u32; 16]>(x29);
							let mut t61 = [0u32; 8];
							let mut t62 = t59;
							while t62 != 0 {
								let j = t62.trailing_zeros() as usize;
								t62 &= t62 - 1;
								let t63 = i9d717b69ec7f538a(l, lid0, splat(u32::MAX), ((t60[8 + j] as u64) << 32 | t60[j] as u64) as usize as *const u8);
								t61[j] = if t63 { u32::MAX } else { 0 };
							}
							t58 = core::mem::transmute::<[u32; 8], R<1>>(t61);
						} else {
							t58 = i4b7806d9e7fd4f05(l, lid0, t46, x29);
						}
						let t64: R<1> = R([vandq_u32(t46[0], t58[0])]);
						{
							let t65 = x29 + splat64(332u64);
							let t66: [usize; 8] = core::array::from_fn(|j| t57[j].wrapping_add(332u64 as u64 as usize));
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
						let mut t73 = [0u32; 8];
						let mut t74 = t72;
						while t74 != 0 {
							let j = t74.trailing_zeros() as usize;
							t74 &= t74 - 1;
							let t75 = i0b93bd43c346be7b(l, lid0, splat(u32::MAX), x14);
							t73[j] = t75;
						}
						t71 = core::mem::transmute::<[u32; 8], R<1>>(t73);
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
						let mut t81 = [0u32; 8];
						let mut t82 = t80;
						while t82 != 0 {
							let j = t82.trailing_zeros() as usize;
							t82 &= t82 - 1;
							let t83 = i096e30986a79374c(l, lid0, splat(u32::MAX), x14, x30, 4u32);
							t81[j] = t83;
						}
						t79 = core::mem::transmute::<[u32; 8], R<1>>(t81);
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
							let t95 = core::mem::transmute::<R<1>, [u32; 8]>(x31);
							let mut t96 = [0u32; 8];
							let mut t97 = t94;
							while t97 != 0 {
								let j = t97.trailing_zeros() as usize;
								t97 &= t97 - 1;
								let t98 = i793a484afe7d18bd(l, lid0, splat(u32::MAX), x14, t95[j]);
								t96[j] = if t98 { u32::MAX } else { 0 };
							}
							t93 = core::mem::transmute::<[u32; 8], R<1>>(t96);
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
							let mut t103 = [0u32; 8];
							let mut t104 = t102;
							while t104 != 0 {
								let j = t104.trailing_zeros() as usize;
								t104 &= t104 - 1;
								let t105 = i096e30986a79374c(l, lid0, splat(u32::MAX), x14, x30, 2u32);
								t103[j] = t105;
							}
							t101 = core::mem::transmute::<[u32; 8], R<1>>(t103);
						} else {
							let t106 = i096e30986a79374c(l, lid0, t100, x14, x30, 2u32);
							t101 = splat(t106);
						}
						let t107: R<1>;
						let t108 = bits(&t100);
						if t108.count_ones() <= 2 {
							let t109 = core::mem::transmute::<R<1>, [u32; 8]>(t101);
							let mut t110 = [0u32; 8];
							let mut t111 = t108;
							while t111 != 0 {
								let j = t111.trailing_zeros() as usize;
								t111 &= t111 - 1;
								let t112 = i79a67b89af92e6ed(l, lid0, splat(u32::MAX), arg0, t109[j]);
								t110[j] = t112;
							}
							t107 = core::mem::transmute::<[u32; 8], R<1>>(t110);
						} else {
							let t113 = splat64(arg0 as usize as u64);
							t107 = ibe3dc124cb947aad(l, lid0, t100, t113, t101);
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
								let t122 = core::mem::transmute::<R<1>, [u32; 8]>(x26);
								let mut x26_j: u32 = t122[j];
								let t123 = core::mem::transmute::<R<1>, [u32; 8]>(x32);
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
						let t131 = core::mem::transmute::<R<1>, [u32; 8]>(x32);
						let mut t132 = [0u32; 8];
						let mut t133 = t130;
						while t133 != 0 {
							let j = t133.trailing_zeros() as usize;
							t133 &= t133 - 1;
							let t134 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t131[j]);
							t132[j] = t134;
						}
						t129 = core::mem::transmute::<[u32; 8], R<1>>(t132);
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
						let mut t140 = [0u32; 8];
						let mut t141 = t139;
						while t141 != 0 {
							let j = t141.trailing_zeros() as usize;
							t141 &= t141 - 1;
							let t142 = iac64aaa9ba7b8741(l, lid0, splat(u32::MAX), x11);
							t140[j] = t142;
						}
						t138 = core::mem::transmute::<[u32; 8], R<1>>(t140);
					} else {
						let t143 = iac64aaa9ba7b8741(l, lid0, t117, x11);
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
							let mut t150 = [0u32; 8];
							let mut t151 = t149;
							while t151 != 0 {
								let j = t151.trailing_zeros() as usize;
								t151 &= t151 - 1;
								let t152 = i15fcd1a59d87bbe6(l, lid0, splat(u32::MAX), x11, x36);
								t150[j] = t152;
							}
							t148 = core::mem::transmute::<[u32; 8], R<1>>(t150);
						} else {
							let t153 = i15fcd1a59d87bbe6(l, lid0, t144, x11, x36);
							t148 = splat(t153);
						}
						let t154: R<1>;
						let t155 = bits(&t144);
						if t155.count_ones() <= 2 {
							let t156 = core::mem::transmute::<R<1>, [u32; 8]>(t148);
							let mut t157 = [0u32; 8];
							let mut t158 = t155;
							while t158 != 0 {
								let j = t158.trailing_zeros() as usize;
								t158 &= t158 - 1;
								let t159 = ib46858e26e0899ab(l, lid0, splat(u32::MAX), x11, t156[j]);
								t157[j] = t159;
							}
							t154 = core::mem::transmute::<[u32; 8], R<1>>(t157);
						} else {
							let t160 = splat64(x11 as usize as u64);
							t154 = i8b008846a4031683(l, lid0, t144, t160, t148);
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
								let mut t170 = [0u32; 8];
								let mut t171 = t169;
								while t171 != 0 {
									let j = t171.trailing_zeros() as usize;
									t171 &= t171 - 1;
									let t172 = ic58fd18bbabcca99(l, lid0, splat(u32::MAX), x11, x14, x18, x36, x38);
									t170[j] = vgetq_lane_u32::<0>(t172[0]);
								}
								t168 = core::mem::transmute::<[u32; 8], R<1>>(t170);
							} else {
								t168 = ic58fd18bbabcca99(l, lid0, t164, x11, x14, x18, x36, x38);
							}
							x39 = t168;
							let t173: R<1> = R([vceqq_u32(x39[0], t11[0])]);
							let t174: R<1> = R([vbicq_u32(t164[0], t173[0])]);
							let mut t175: R<1> = t173;
							if any(&t174) {
								let t176: R<1>;
								let t177 = bits(&t174);
								if t177.count_ones() <= 2 {
									let t178 = core::mem::transmute::<R<1>, [u32; 8]>(x39);
									let mut t179 = [0u32; 8];
									let mut t180 = t177;
									while t180 != 0 {
										let j = t180.trailing_zeros() as usize;
										t180 &= t180 - 1;
										let t181 = i87b7d0afb64ceb1f(l, lid0, splat(u32::MAX), x11, x14, x18, x36, x38, t178[j]);
										t179[j] = vgetq_lane_u32::<0>(t181[0]);
									}
									t176 = core::mem::transmute::<[u32; 8], R<1>>(t179);
								} else {
									t176 = i9992ed5c1553530e(l, lid0, t174, x11, x14, x18, x36, x38, x39);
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
									let t197 = core::mem::transmute::<R<1>, [u32; 8]>(t193);
									let mut t198 = [0u32; 16];
									let mut t199 = t196;
									while t199 != 0 {
										let j = t199.trailing_zeros() as usize;
										t199 &= t199 - 1;
										let t200 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t197[j]);
										let t201: u64 = t200 as usize as u64;
										t198[j] = t201 as u32;
										t198[8 + j] = (t201 >> 32) as u32;
									}
									t195 = core::mem::transmute::<[u32; 16], R<2>>(t198);
								} else {
									let t202 = splat64(arg0 as usize as u64);
									t195 = icec95f702faee30a(l, lid0, t184, t202, t193);
								}
								x40 = t195;
								let t203 = addrs_w(x40, t184);
								let t204: R<1>;
								let t205 = bits(&t184);
								if t205.count_ones() <= 2 {
									let t206 = core::mem::transmute::<R<2>, [u32; 16]>(x40);
									let mut t207 = [0u32; 8];
									let mut t208 = t205;
									while t208 != 0 {
										let j = t208.trailing_zeros() as usize;
										t208 &= t208 - 1;
										let t209 = i9d717b69ec7f538a(l, lid0, splat(u32::MAX), ((t206[8 + j] as u64) << 32 | t206[j] as u64) as usize as *const u8);
										t207[j] = if t209 { u32::MAX } else { 0 };
									}
									t204 = core::mem::transmute::<[u32; 8], R<1>>(t207);
								} else {
									t204 = i4b7806d9e7fd4f05(l, lid0, t184, x40);
								}
								let mut t210 = Z1;
								let t211: R<1> = R([vandq_u32(t184[0], t204[0])]);
								let t212: R<1> = R([vbicq_u32(t184[0], t204[0])]);
								{
									let t213 = x40 + splat64(332u64);
									let t214: [usize; 8] = core::array::from_fn(|j| t203[j].wrapping_add(332u64 as u64 as usize));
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
											let t219 = core::mem::transmute::<R<1>, [u32; 8]>(x41);
											let mut x41_j: u32 = t219[j];
											let t220 = core::mem::transmute::<R<1>, [u32; 8]>(x42);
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
						ib8e5a06b888390a3(l, lid0, t236, x25, arg5, 5u32);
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
								let mut t245 = [0u32; 16];
								let mut t246 = t244;
								while t246 != 0 {
									let j = t246.trailing_zeros() as usize;
									t246 &= t246 - 1;
									let t247 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									let t248: u64 = t247 as usize as u64;
									t245[j] = t248 as u32;
									t245[8 + j] = (t248 >> 32) as u32;
								}
								t243 = core::mem::transmute::<[u32; 16], R<2>>(t245);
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
								let t255: [usize; 8] = core::array::from_fn(|j| t250[j].wrapping_add((328u32.wrapping_add(4u32.wrapping_mul(x44)) as u64) as u64 as usize));
								sta_u32(t254, t251, t11);
								let t256: R<1> = R([vandq_u32(t251[0], live[0])]);
								let t257 = x44;
								x44 = x44.wrapping_add(1u32);
							}
							let t258 = x43 + splat64(320u64);
							let t259: [usize; 8] = core::array::from_fn(|j| t250[j].wrapping_add(320u64 as u64 as usize));
							sta_u32(t258, t242, x32);
							let t260: R<1>;
							let t261 = bits(&t242);
							if t261.count_ones() <= 2 {
								let t262 = core::mem::transmute::<R<1>, [u32; 8]>(x32);
								let mut t263 = [0u32; 8];
								let mut t264 = t261;
								while t264 != 0 {
									let j = t264.trailing_zeros() as usize;
									t264 &= t264 - 1;
									let t265 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t262[j]);
									t263[j] = t265;
								}
								t260 = core::mem::transmute::<[u32; 8], R<1>>(t263);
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
								let t270 = core::mem::transmute::<R<1>, [u32; 8]>(x32);
								let mut t271 = [0u32; 8];
								let mut t272 = t269;
								while t272 != 0 {
									let j = t272.trailing_zeros() as usize;
									t272 &= t272 - 1;
									let t273 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t270[j]);
									t271[j] = t273;
								}
								t268 = core::mem::transmute::<[u32; 8], R<1>>(t271);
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
									let mut t281 = [0u32; 8];
									let mut t282 = t280;
									while t282 != 0 {
										let j = t282.trailing_zeros() as usize;
										t282 &= t282 - 1;
										let t283 = i15fcd1a59d87bbe6(l, lid0, splat(u32::MAX), x11, x47);
										t281[j] = t283;
									}
									t279 = core::mem::transmute::<[u32; 8], R<1>>(t281);
								} else {
									let t284 = i15fcd1a59d87bbe6(l, lid0, t275, x11, x47);
									t279 = splat(t284);
								}
								let t285: R<1>;
								let t286 = bits(&t275);
								if t286.count_ones() <= 2 {
									let t287 = core::mem::transmute::<R<1>, [u32; 8]>(t279);
									let mut t288 = [0u32; 8];
									let mut t289 = t286;
									while t289 != 0 {
										let j = t289.trailing_zeros() as usize;
										t289 &= t289 - 1;
										let t290 = ib46858e26e0899ab(l, lid0, splat(u32::MAX), x11, t287[j]);
										t288[j] = t290;
									}
									t285 = core::mem::transmute::<[u32; 8], R<1>>(t288);
								} else {
									let t291 = splat64(x11 as usize as u64);
									t285 = i8b008846a4031683(l, lid0, t275, t291, t279);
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
										let mut t301 = [0u32; 8];
										let mut t302 = t300;
										while t302 != 0 {
											let j = t302.trailing_zeros() as usize;
											t302 &= t302 - 1;
											let t303 = ic58fd18bbabcca99(l, lid0, splat(u32::MAX), x11, x14, x18, x47, x49);
											t301[j] = vgetq_lane_u32::<0>(t303[0]);
										}
										t299 = core::mem::transmute::<[u32; 8], R<1>>(t301);
									} else {
										t299 = ic58fd18bbabcca99(l, lid0, t295, x11, x14, x18, x47, x49);
									}
									x50 = t299;
									let t304: R<1> = R([vceqq_u32(x50[0], t11[0])]);
									let t305: R<1> = R([vbicq_u32(t295[0], t304[0])]);
									let mut t306: R<1> = t304;
									if any(&t305) {
										let t307: R<1>;
										let t308 = bits(&t305);
										if t308.count_ones() <= 2 {
											let t309 = core::mem::transmute::<R<1>, [u32; 8]>(x50);
											let mut t310 = [0u32; 8];
											let mut t311 = t308;
											while t311 != 0 {
												let j = t311.trailing_zeros() as usize;
												t311 &= t311 - 1;
												let t312 = i87b7d0afb64ceb1f(l, lid0, splat(u32::MAX), x11, x14, x18, x47, x49, t309[j]);
												t310[j] = vgetq_lane_u32::<0>(t312[0]);
											}
											t307 = core::mem::transmute::<[u32; 8], R<1>>(t310);
										} else {
											t307 = i9992ed5c1553530e(l, lid0, t305, x11, x14, x18, x47, x49, x50);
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
											let t321 = core::mem::transmute::<R<1>, [u32; 8]>(x32);
											let mut t322 = [0u32; 8];
											let mut t323 = t320;
											while t323 != 0 {
												let j = t323.trailing_zeros() as usize;
												t323 &= t323 - 1;
												let t324 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t321[j]);
												t322[j] = t324;
											}
											t319 = core::mem::transmute::<[u32; 8], R<1>>(t322);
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
											let t336 = core::mem::transmute::<R<1>, [u32; 8]>(t332);
											let mut t337 = [0u32; 16];
											let mut t338 = t335;
											while t338 != 0 {
												let j = t338.trailing_zeros() as usize;
												t338 &= t338 - 1;
												let t339 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t336[j]);
												let t340: u64 = t339 as usize as u64;
												t337[j] = t340 as u32;
												t337[8 + j] = (t340 >> 32) as u32;
											}
											t334 = core::mem::transmute::<[u32; 16], R<2>>(t337);
										} else {
											let t341 = splat64(arg0 as usize as u64);
											t334 = icec95f702faee30a(l, lid0, t315, t341, t332);
										}
										x53 = t334;
										let t342 = addrs_w(x53, t315);
										let t343: R<1>;
										let t344 = bits(&t315);
										if t344.count_ones() <= 2 {
											let t345 = core::mem::transmute::<R<2>, [u32; 16]>(x53);
											let mut t346 = [0u32; 8];
											let mut t347 = t344;
											while t347 != 0 {
												let j = t347.trailing_zeros() as usize;
												t347 &= t347 - 1;
												let t348 = i9d717b69ec7f538a(l, lid0, splat(u32::MAX), ((t345[8 + j] as u64) << 32 | t345[j] as u64) as usize as *const u8);
												t346[j] = if t348 { u32::MAX } else { 0 };
											}
											t343 = core::mem::transmute::<[u32; 8], R<1>>(t346);
										} else {
											t343 = i4b7806d9e7fd4f05(l, lid0, t315, x53);
										}
										let mut t349 = Z1;
										let t350: R<1> = R([vandq_u32(t315[0], t343[0])]);
										let t351: R<1> = R([vbicq_u32(t315[0], t343[0])]);
										{
											let t352 = x53 + splat64(332u64);
											let t353: [usize; 8] = core::array::from_fn(|j| t342[j].wrapping_add(332u64 as u64 as usize));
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
													let t358 = core::mem::transmute::<R<1>, [u32; 8]>(x54);
													let mut x54_j: u32 = t358[j];
													let t359 = core::mem::transmute::<R<1>, [u32; 8]>(x55);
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
							    (x25.wrapping_add(360usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x32)[j]);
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
						x60 = ia826f8dfd7484ab8(l, lid0, t403, arg0, x11, x12, x13, x14, t15.as_ptr(), x15, x16, x59, x17, x18);
						let t406 = splat(4294967295u32);
						let t407: R<1> = R([vcneq_u32(x60[0], t406[0])]);
						let t408: R<1> = R([vandq_u32(t403[0], t407[0])]);
						let mut t409: R<1> = t407;
						if any(&t408) {
							let t410: R<1>;
							let t411 = bits(&t408);
							if t411.count_ones() <= 2 {
								let mut t412 = [0u32; 8];
								let mut t413 = t411;
								while t413 != 0 {
									let j = t413.trailing_zeros() as usize;
									t413 &= t413 - 1;
									let t414 = i40475e6f4363a50f(l, lid0, splat(u32::MAX), x11, x14, x15, x59, x17);
									t412[j] = vgetq_lane_u32::<0>(t414[0]);
								}
								t410 = core::mem::transmute::<[u32; 8], R<1>>(t412);
							} else {
								t410 = i40475e6f4363a50f(l, lid0, t408, x11, x14, x15, x59, x17);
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
								let t420 = core::mem::transmute::<R<1>, [u32; 8]>(x60);
								let mut t421 = [0u32; 8];
								let mut t422 = t419;
								while t422 != 0 {
									let j = t422.trailing_zeros() as usize;
									t422 &= t422 - 1;
									let t423 = i99d65954ff583573(l, lid0, splat(u32::MAX), x16, t420[j]);
									t421[j] = t423;
								}
								t418 = core::mem::transmute::<[u32; 8], R<1>>(t421);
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
							let mut t431 = [0u32; 16];
							let mut t432 = t430;
							while t432 != 0 {
								let j = t432.trailing_zeros() as usize;
								t432 &= t432 - 1;
								let t433: u32 = (arg1.wrapping_add((5u32.wrapping_add(x57) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t434 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t433);
								let t435: u64 = t434 as usize as u64;
								t431[j] = t435 as u32;
								t431[8 + j] = (t435 >> 32) as u32;
							}
							t429 = core::mem::transmute::<[u32; 16], R<2>>(t431);
						} else {
							let t436: u32 = (arg1.wrapping_add((5u32.wrapping_add(x57) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t437 = i23fa898e87babca6(l, lid0, t428, arg0, t436);
							t429 = splat64(t437 as usize as u64);
						}
						x61 = i5e3ec8b09dba24e5(l, lid0, t428, t429, x58);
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
							x64 = ia826f8dfd7484ab8(l, lid0, t444, arg0, x11, x12, x13, x14, t15.as_ptr(), x15, x16, x63, x17, x18);
							let t447: R<1> = R([vceqq_u32(x64[0], t438[0])]);
							let t448: R<1> = R([vbicq_u32(t444[0], t447[0])]);
							let mut t449: R<1> = t447;
							if any(&t448) {
								let t450: R<1>;
								let t451 = bits(&t448);
								if t451.count_ones() <= 2 {
									let mut t452 = [0u32; 8];
									let mut t453 = t451;
									while t453 != 0 {
										let j = t453.trailing_zeros() as usize;
										t453 &= t453 - 1;
										let t454 = i40475e6f4363a50f(l, lid0, splat(u32::MAX), x11, x14, x15, x63, x17);
										t452[j] = vgetq_lane_u32::<0>(t454[0]);
									}
									t450 = core::mem::transmute::<[u32; 8], R<1>>(t452);
								} else {
									t450 = i40475e6f4363a50f(l, lid0, t448, x11, x14, x15, x63, x17);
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
									let t461 = core::mem::transmute::<R<1>, [u32; 8]>(x64);
									let mut t462 = [0u32; 8];
									let mut t463 = t460;
									while t463 != 0 {
										let j = t463.trailing_zeros() as usize;
										t463 &= t463 - 1;
										let t464 = i99d65954ff583573(l, lid0, splat(u32::MAX), x16, t461[j]);
										t462[j] = t464;
									}
									t459 = core::mem::transmute::<[u32; 8], R<1>>(t462);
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
										let t481 = core::mem::transmute::<R<1>, [u32; 8]>(x64);
										let mut t482 = [0u32; 8];
										let mut t483 = t480;
										while t483 != 0 {
											let j = t483.trailing_zeros() as usize;
											t483 &= t483 - 1;
											let t484 = i99d65954ff583573(l, lid0, splat(u32::MAX), x16, t481[j]);
											t482[j] = t484;
										}
										t479 = core::mem::transmute::<[u32; 8], R<1>>(t482);
									} else {
										t479 = i13a2fef9f00fbee4(l, lid0, t478, x16, x64);
									}
									let t485: R<1> = R([vaddq_u32(x62[0], t479[0])]);
									x62 = R([vbslq_u32(t478[0], t485[0], x62[0])]);
									let t486: R<1>;
									let t487 = bits(&t478);
									if t487.count_ones() <= 2 {
										let t488 = core::mem::transmute::<R<1>, [u32; 8]>(x64);
										let mut t489 = [0u32; 8];
										let mut t490 = t487;
										while t490 != 0 {
											let j = t490.trailing_zeros() as usize;
											t490 &= t490 - 1;
											let t491 = i99d65954ff583573(l, lid0, splat(u32::MAX), x16, t488[j]);
											t489[j] = t491;
										}
										t486 = core::mem::transmute::<[u32; 8], R<1>>(t489);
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
						let mut t503 = [0u32; 8];
						let mut t504 = t502;
						while t504 != 0 {
							let j = t504.trailing_zeros() as usize;
							t504 &= t504 - 1;
							let t505 = i266138b07be78a8d(l, lid0, splat(u32::MAX), x11, x14, x15, x65, x17, x18);
							t503[j] = vgetq_lane_u32::<0>(t505[0]);
						}
						t501 = core::mem::transmute::<[u32; 8], R<1>>(t503);
					} else {
						t501 = i266138b07be78a8d(l, lid0, t498, x11, x14, x15, x65, x17, x18);
					}
					let t506 = splat(4294967295u32);
					let t507: R<1> = R([vceqq_u32(t501[0], t506[0])]);
					let t508: R<1> = R([vbicq_u32(t498[0], t507[0])]);
					let mut t509: R<1> = t507;
					if any(&t508) {
						let t510: R<1>;
						let t511 = bits(&t508);
						if t511.count_ones() <= 2 {
							let mut t512 = [0u32; 8];
							let mut t513 = t511;
							while t513 != 0 {
								let j = t513.trailing_zeros() as usize;
								t513 &= t513 - 1;
								let t514 = iac4933a38f1421b1(l, lid0, splat(u32::MAX), x11, x14, x15, x65, x17);
								t512[j] = vgetq_lane_u32::<0>(t514[0]);
							}
							t510 = core::mem::transmute::<[u32; 8], R<1>>(t512);
						} else {
							t510 = iac4933a38f1421b1(l, lid0, t508, x11, x14, x15, x65, x17);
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
							let mut t522 = [0u32; 8];
							let mut t523 = t521;
							while t523 != 0 {
								let j = t523.trailing_zeros() as usize;
								t523 &= t523 - 1;
								let t524 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x15, x65, 3u32);
								t522[j] = t524;
							}
							t520 = core::mem::transmute::<[u32; 8], R<1>>(t522);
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
				    (x25.wrapping_add(320usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x24)[j]);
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
							let mut t536 = [0u32; 8];
							let mut t537 = t535;
							while t537 != 0 {
								let j = t537.trailing_zeros() as usize;
								t537 &= t537 - 1;
								let t538 = i266138b07be78a8d(l, lid0, splat(u32::MAX), x11, x14, x15, x68, x17, x18);
								t536[j] = vgetq_lane_u32::<0>(t538[0]);
							}
							t534 = core::mem::transmute::<[u32; 8], R<1>>(t536);
						} else {
							t534 = i266138b07be78a8d(l, lid0, t531, x11, x14, x15, x68, x17, x18);
						}
						let t539 = splat(x66);
						let t540: R<1> = R([vceqq_u32(t534[0], t539[0])]);
						let t541: R<1> = R([vandq_u32(t531[0], t540[0])]);
						let mut t542: R<1> = t540;
						if any(&t541) {
							let t543: R<1>;
							let t544 = bits(&t541);
							if t544.count_ones() <= 2 {
								let mut t545 = [0u32; 8];
								let mut t546 = t544;
								while t546 != 0 {
									let j = t546.trailing_zeros() as usize;
									t546 &= t546 - 1;
									let t547 = iac4933a38f1421b1(l, lid0, splat(u32::MAX), x11, x14, x15, x68, x17);
									t545[j] = vgetq_lane_u32::<0>(t547[0]);
								}
								t543 = core::mem::transmute::<[u32; 8], R<1>>(t545);
							} else {
								t543 = iac4933a38f1421b1(l, lid0, t541, x11, x14, x15, x68, x17);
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
							let mut t557 = [0u32; 16];
							let mut t558 = t556;
							while t558 != 0 {
								let j = t558.trailing_zeros() as usize;
								t558 &= t558 - 1;
								let t559: u32 = (arg1.wrapping_add((5u32.wrapping_add(x66) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t560 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t559);
								let t561: u64 = t560 as usize as u64;
								t557[j] = t561 as u32;
								t557[8 + j] = (t561 >> 32) as u32;
							}
							t555 = core::mem::transmute::<[u32; 16], R<2>>(t557);
						} else {
							let t562: u32 = (arg1.wrapping_add((5u32.wrapping_add(x66) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t563 = i23fa898e87babca6(l, lid0, t554, arg0, t562);
							t555 = splat64(t563 as usize as u64);
						}
						x69 = i5e3ec8b09dba24e5(l, lid0, t554, t555, x67);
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
								let mut t575 = [0u32; 8];
								let mut t576 = t574;
								while t576 != 0 {
									let j = t576.trailing_zeros() as usize;
									t576 &= t576 - 1;
									let t577 = i266138b07be78a8d(l, lid0, splat(u32::MAX), x11, x14, x15, x71, x17, x18);
									t575[j] = vgetq_lane_u32::<0>(t577[0]);
								}
								t573 = core::mem::transmute::<[u32; 8], R<1>>(t575);
							} else {
								t573 = i266138b07be78a8d(l, lid0, t570, x11, x14, x15, x71, x17, x18);
							}
							let t578 = splat(x66);
							let t579: R<1> = R([vcneq_u32(t573[0], t578[0])]);
							let t580: R<1> = R([vbicq_u32(t570[0], t579[0])]);
							let mut t581: R<1> = t579;
							if any(&t580) {
								let t582: R<1>;
								let t583 = bits(&t580);
								if t583.count_ones() <= 2 {
									let mut t584 = [0u32; 8];
									let mut t585 = t583;
									while t585 != 0 {
										let j = t585.trailing_zeros() as usize;
										t585 &= t585 - 1;
										let t586 = iac4933a38f1421b1(l, lid0, splat(u32::MAX), x11, x14, x15, x71, x17);
										t584[j] = vgetq_lane_u32::<0>(t586[0]);
									}
									t582 = core::mem::transmute::<[u32; 8], R<1>>(t584);
								} else {
									t582 = iac4933a38f1421b1(l, lid0, t580, x11, x14, x15, x71, x17);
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
									let mut t593 = [0u32; 8];
									let mut t594 = t592;
									while t594 != 0 {
										let j = t594.trailing_zeros() as usize;
										t594 &= t594 - 1;
										let t595 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x15, x71, 3u32);
										t593[j] = t595;
									}
									t591 = core::mem::transmute::<[u32; 8], R<1>>(t593);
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
				let t609 = core::mem::transmute::<R<2>, [u32; 16]>(t608);
				let t610 = bits(&live);
				if t610 != 0 { let j = 31 - t610.leading_zeros() as usize; (x25.wrapping_add(344usize) as *mut u64).write_unaligned((t609[8 + j] as u64) << 32 | t609[j] as u64); }
			}
		}
	}
}

/// `fx_rounds_own`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i621bfe29fa52caec(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> u32 {
    let a0: u32 = (x1.wrapping_add(40usize) as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(36usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = i9485cf7ab08bfcc9(l, lid0, live, x0, x1, x2);
	let mut t0: bool = x3 != 4294967295u32;
	if t0 {
		t0 = a0 != 0u32;
	}
	let mut t1: bool = t0;
	if t1 {
		t1 = i793a484afe7d18bd(l, lid0, live, x0, a1.wrapping_mul(8u32).wrapping_add(x3));
	}
	let t2: u32;
	if t1 {
		t2 = x3;
	} else {
		t2 = 4294967295u32;
	}
	res = t2;
	return res;
}

/// `ukl_tg_sum`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6223205258cc3a4b(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: u32, x2: u32, arg8: *const u8) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x8 = Z1;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = x1 & 7u32;
	x5 = x1 >> 3;
	x6 = x2.checked_div(8u32).unwrap_or(0);
	if ((x6) <= (1u32)) {
		res = i82364be371bf28a3(l, lid0, live, x0);
		return res;
	}
	x7 = i82364be371bf28a3(l, lid0, live, x0);
	let t0 = iota(x4);
	let t1 = Z1;
	let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		if any(&t3) { (arg8.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x7); }
	}
	i20df2760bcb5ce2d(l, lid0, live);
	x8 = t1;
	x9 = x4;
	let mut t4 = live;
	loop {
		let t5 = bits(&t4);
		if t5.count_ones() <= 2 {
			let mut t6 = t5;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
				let mut x8_j: u32 = t7[j];
				let mut x9_j: u32 = x9.wrapping_add(j as u32);
				loop {
					if !(x9_j < x6) { break; }
					x8_j = x8_j.wrapping_add((arg8.wrapping_add((x9_j as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					x9_j = x9_j.wrapping_add(8u32);
				}
				let mut t8 = words1(x8);
				t8[j] = x8_j as u32;
				x8 = regs1(t8);
			}
			break;
		}
		let t9 = iota(x9);
		let t10 = splat(x6);
		let t11: R<1> = R([vcltq_u32(t9[0], t10[0])]);
		t4 = R([vandq_u32(t4[0], t11[0])]);
		if !any(&t4) { break; }
		let mut t12: R<1>;
		if all(&t4) {
			let t13 = (arg8 as *const u32).add(x9 as usize);
			t12 = R([vld1q_u32(t13.add(0))]);
		} else {
			let t14 = ix_on(t4, t9);
			let t15 = arg8 as *const u32;
			let mut t16 = Z1;
			let t17 = words1(t14);
			t16 = ldj_u32(|j| t15.add(t17[j] as usize) as *const u8);
			t12 = t16;
		}
		let t18: R<1> = R([vaddq_u32(x8[0], t12[0])]);
		x8 = R([vbslq_u32(t4[0], t18[0], x8[0])]);
		let t19: R<1> = R([vandq_u32(t4[0], live[0])]);
		x9 = x9.wrapping_add(8u32);
	}
	x10 = i82364be371bf28a3(l, lid0, live, x8);
	i20df2760bcb5ce2d(l, lid0, live);
	res = x10;
	return res;
}

/// `plan_order_patterns_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i622a64c96e556395(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x27: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: bool = false;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u64 = 0;
	let mut x34: u32 = 0;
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
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = (x11.wrapping_add(484usize) as *const u32).read_unaligned();
		x15 = (x11.wrapping_add(480usize) as *const u32).read_unaligned();
		x16 = 0u32;
		loop {
			if !(x16 < x15) { break; }
			(x11.wrapping_add((x14.wrapping_add(8u32.wrapping_mul(x16)) as u64) as usize) as *mut u32).write_unaligned(0u32);
			(x11.wrapping_add((x14.wrapping_add(8u32.wrapping_mul(x16)).wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(0u32);
			let t11 = x16;
			x16 = x16.wrapping_add(1u32);
		}
		let t12 = icc30f15b3f1ab895(l, lid0, live, x11, (x11.wrapping_add(448usize) as *const u32).read_unaligned());
		(x11.wrapping_add(476usize) as *mut u32).write_unaligned(t12);
		x17 = (x11.wrapping_add(496usize) as *const u32).read_unaligned();
		x18 = 0u32;
		x19 = (x11.wrapping_add(452usize) as *const u32).read_unaligned();
		't13: loop {
			if !(x18 < x19) { break; }
			't14: {
				if (((x12.wrapping_add(((((336u32).wrapping_add((1704u32).wrapping_mul(x18))).wrapping_add(16u32)) as u64) as usize) as *const u32).read_unaligned()) == (0u32)) {
					break 't14;
				}
				x20 = (x11.wrapping_add(((x11.wrapping_add(((x11.wrapping_add(488usize) as *const u32).read_unaligned().wrapping_add(4u32.wrapping_mul(x18)) as u64) as usize) as *const u32).read_unaligned().wrapping_add(28u32) as u64) as usize) as *const u32).read_unaligned();
				if ((x20) > (x17)) {
					x17 = x20;
				}
			}
			let t15 = x18;
			x18 = x18.wrapping_add(1u32);
		}
		(x11.wrapping_add(496usize) as *mut u32).write_unaligned(x17);
		x21 = 336u32.wrapping_add(1704u32.wrapping_mul((x11.wrapping_add(452usize) as *const u32).read_unaligned())).wrapping_add(4u32.wrapping_mul((x11.wrapping_add(452usize) as *const u32).read_unaligned()));
		x22 = 0u32;
		x23 = 0u32;
		x24 = (x13.wrapping_add(320usize) as *const u32).read_unaligned();
		't16: loop {
			if !(x23 < x24) { break; }
			't17: {
				x25 = (x13.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x23).wrapping_add(0u32))) as u64) as usize) as *const u32).read_unaligned();
				x26 = (x13.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x23).wrapping_add(3u32))) as u64) as usize) as *const u32).read_unaligned();
				x27 = (x13.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x23).wrapping_add(2u32))) as u64) as usize) as *const u32).read_unaligned();
				let t18: u32;
				if ((x26) != (4294967295u32)) {
					t18 = x26;
				} else {
					t18 = x27;
				}
				x28 = t18;
				let mut t19: bool = x25 == 0u32;
				if !t19 {
					t19 = x28 == 4294967295u32;
				}
				if t19 {
					break 't17;
				}
				x29 = 0i32 != 0;
				x30 = 0u32;
				't20: loop {
					let mut t21: bool = x30 < x15;
					if t21 {
						t21 = !x29;
					}
					if !t21 { break; }
					't22: {
						if (((x11.wrapping_add((((x14).wrapping_add((8u32).wrapping_mul(x30))) as u64) as usize) as *const u32).read_unaligned()) != (x25)) {
							break 't22;
						}
						x31 = (x11.wrapping_add((x14.wrapping_add(8u32.wrapping_mul(x30)).wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned().wrapping_shr(16u32 as u32);
						x32 = 0u32;
						x33 = 0u64;
						x34 = 0u32;
						loop {
							if !(x34 < 16u32) { break; }
							if (((((x31).wrapping_shr((x34) as u32)) & (1u32))) != (0u32)) {
								x33 = x33 | (x34 as u64).wrapping_shl((4u32.wrapping_mul(x32) as u64) as u32);
								let t23 = x32;
								x32 = x32.wrapping_add(1u32);
							}
							let t24 = x34;
							x34 = x34.wrapping_add(1u32);
						}
						let t25 = i9b383bed230ac782(l, lid0, live, arg0, x28, x33, x32);
						x29 = !t25;
					}
					let t26 = x30;
					x30 = x30.wrapping_add(1u32);
				}
				if x29 {
					(x12.wrapping_add((x21.wrapping_add(4u32.wrapping_mul(x22)) as u64) as usize) as *mut u32).write_unaligned(x25);
					let t27 = x22;
					x22 = x22.wrapping_add(1u32);
				}
			}
			let t28 = x23;
			x23 = x23.wrapping_add(1u32);
		}
		(x12.wrapping_add(324usize) as *mut u32).write_unaligned(x22);
	}
}

/// `cache_index_one`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i625509923022d693(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) {
	let mut x5: [R<1>; 4] = [Z1; 4];
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7 = Z1;
	let mut live = k;
	if !any(&live) { return; }
	x2 = icdebbcf750390b4c(l, lid0, live, x0);
	x3 = i6a300a9cb5326aca(l, lid0, live, x0);
	x4 = (x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	x6 = 0u32;
	loop {
		if !(x6 < 4u32) { break; }
		let t0 = iedeb92724043aa38(l, lid0, live, x0, x1, x6);
		let t1 = x6 as usize;
		let t2 = splat(t0);
		x5[t1] = R([vbslq_u32(live[0], t2[0], x5[t1][0])]);
		let t3 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t4 = splat((x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned());
	let t5 = ic3c5c2a3ce208a54(l, lid0, live, t4, x4, &mut x5);
	let t6 = splat(x2.wrapping_sub(1u32));
	x7 = R([vandq_u32(t5[0], t6[0])]);
	loop {
		let t7 = splat(4u32);
		let t8: R<1> = R([vmulq_u32(t7[0], x7[0])]);
		let t9 = splat(x3);
		let t10: R<1> = R([vaddq_u32(t9[0], t8[0])]);
		let t11 = ix_on(live, t10);
		let t12 = ld_u32(x0 as *const u8, t11, 1);
		let t13 = Z1;
		let t14: R<1> = R([vcneq_u32(t12[0], t13[0])]);
		let t15: R<1> = R([vandq_u32(t14[0], live[0])]);
		if !any(&t15) { break; }
		let t16 = splat(1u32);
		let t17: R<1> = R([vaddq_u32(x7[0], t16[0])]);
		let t18 = splat(x2.wrapping_sub(1u32));
		x7 = R([vandq_u32(t17[0], t18[0])]);
	}
	let t19 = splat(4u32);
	let t20: R<1> = R([vmulq_u32(t19[0], x7[0])]);
	let t21 = splat(x3);
	let t22: R<1> = R([vaddq_u32(t21[0], t20[0])]);
	let t23 = splat(x1);
	let t24 = words1(t22);
	stj_u32(live, t23, |j| (x0 as *mut u8).add(t24[j] as usize * 1));
	(x0.wrapping_add(368usize) as *mut u64).write_unaligned((x0.wrapping_add(368usize) as *const u64).read_unaligned().wrapping_add(1u64));
}

/// `replace_group`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6285619820cabe63(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: u32, x5: u32, arg8: *const u8, arg8_x7: *const u8) {
    let a0: u64 = (x1 as *const u64).read_unaligned();
    let a1: u32 = (x1.wrapping_add(28usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(24usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(16usize) as *const u32).read_unaligned();
    let a4: u32 = (x1.wrapping_add(20usize) as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let [mut x10, mut x15, mut x18, mut x22, mut x19_0, mut x23_0, mut x19_4, mut x23_4] = [Z1; 8];
	let mut live = splat(u32::MAX);
	x8 = a0 as u32;
	let t0: u32;
	if ((a1) != (0u32)) {
		t0 = 0u32;
	} else {
		t0 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), x2);
	}
	x9 = t0;
	let t1 = Z1;
	x10 = t1;
	let mut t2: bool = a2 != 0u32;
	if !t2 {
		t2 = a1 != 0u32;
	}
	let mut t3: bool = t2;
	if t3 {
		t3 = x8 != 4294967295u32;
	}
	let t4: u32;
	if t3 {
		t4 = iee0e3351c6cb8711(l, lid0, splat(u32::MAX), arg0, x8);
	} else {
		t4 = 0u32;
	}
	x11 = t4;
	x12 = x4;
	loop {
		let t5 = iota(x12);
		let t6 = splat(x11);
		let t7: R<1> = R([vcltq_u32(t5[0], t6[0])]);
		if !all(&t7) { break; }
		let t8 = i9e31530a30b1d237(l, lid0, splat(u32::MAX), arg0, x8, x12, x2, a3, a1, 0u64 as u64 as usize as *const u8, t1);
		x10 = R([vaddq_u32(x10[0], t8[0])]);
		x12 = x12.wrapping_add(x5);
	}
	let mut t9 = live;
	loop {
		let t10 = iota(x12);
		let t11 = splat(x11);
		let t12: R<1> = R([vcltq_u32(t10[0], t11[0])]);
		t9 = R([vandq_u32(t9[0], t12[0])]);
		if !any(&t9) { break; }
		let t13 = i9e31530a30b1d237(l, lid0, t9, arg0, x8, x12, x2, a3, a1, 0u64 as u64 as usize as *const u8, t1);
		let t14: R<1> = R([vaddq_u32(x10[0], t13[0])]);
		x10 = R([vbslq_u32(t9[0], t14[0], x10[0])]);
		let t15: R<1> = R([vandq_u32(t9[0], live[0])]);
		x12 = x12.wrapping_add(x5);
	}
	x13 = x4;
	loop {
		let t16 = iota(x13);
		let t17 = splat(x9);
		let t18: R<1> = R([vcltq_u32(t16[0], t17[0])]);
		if !all(&t18) { break; }
		let t19 = ia67e7e20b78f71ae(l, lid0, splat(u32::MAX), arg0, x8, x2, x13, a3, a4, 0u64 as u64 as usize as *const u8, t1);
		x10 = R([vaddq_u32(x10[0], t19[0])]);
		x13 = x13.wrapping_add(x5);
	}
	let mut t20 = live;
	loop {
		let t21 = iota(x13);
		let t22 = splat(x9);
		let t23: R<1> = R([vcltq_u32(t21[0], t22[0])]);
		t20 = R([vandq_u32(t20[0], t23[0])]);
		if !any(&t20) { break; }
		let t24 = ia67e7e20b78f71ae(l, lid0, t20, arg0, x8, x2, x13, a3, a4, 0u64 as u64 as usize as *const u8, t1);
		let t25: R<1> = R([vaddq_u32(x10[0], t24[0])]);
		x10 = R([vbslq_u32(t20[0], t25[0], x10[0])]);
		let t26: R<1> = R([vandq_u32(t20[0], live[0])]);
		x13 = x13.wrapping_add(x5);
	}
	let t27 = i6223205258cc3a4b(l, lid0, splat(u32::MAX), x10, x4, x5, arg8);
	x10 = splat(t27);
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t28 = iota(x4);
		let t29: R<1> = R([vceqq_u32(t28[0], t1[0])]);
		let t30: R<1> = R([vandq_u32(live[0], t29[0])]);
		{
			let t31 = splat64(x3 as usize as u64);
			let t32 = i5e3ec8b09dba24e5(l, lid0, t30, t31, x10);
			let t33 = bits(&t30);
			if t33 != 0 {
			    let j = 31 - t33.leading_zeros() as usize;
			    (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t32)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x14 = (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x15 = t1;
	x16 = 0u32;
	loop {
		if !(x16 < x11) { break; }
		x17 = x4.wrapping_add(x16);
		let t34 = iota(x17);
		let t35 = splat(x11);
		let t36: R<1> = R([vcltq_u32(t34[0], t35[0])]);
		let mut t37 = Z1;
		let t38: R<1> = R([vmvnq_u32(t36[0])]);
		if any(&t36) {
			let t39 = i9e31530a30b1d237(l, lid0, t36, arg0, x8, x17, x2, a3, a1, 0u64 as u64 as usize as *const u8, t1);
			t37 = R([vbslq_u32(t36[0], t39[0], t37[0])]);
		}
		{
			t37 = R([vbslq_u32(t38[0], t1[0], t37[0])]);
		}
		x18 = t37;
		let t40 = ib959f363e7329cc2(l, lid0, splat(u32::MAX), x18, x4, x5, arg8);
		let t41 = iota(0u32);
		x19_0 = ld_u32((t40.as_ptr() as *const u8) as *const u8, t41, 8);
		x19_4 = ld_u32((t40.as_ptr() as *const u8).wrapping_add(4) as *const u8, t41, 8);
		let t42: R<1> = R([vcneq_u32(x18[0], t1[0])]);
		let t43 = splat(if x14 != 4294967295u32 { u32::MAX } else { 0 });
		let t44: R<1> = R([vandq_u32(t42[0], t43[0])]);
		if any(&t44) {
			let t45 = splat(x14);
			let t46: R<1> = R([vaddq_u32(t45[0], x15[0])]);
			let t47: R<1> = R([vaddq_u32(t46[0], x19_0[0])]);
			let t48 = i9e31530a30b1d237(l, lid0, t44, arg0, x8, x17, x2, a3, a1, x3, t47);
		}
		x15 = R([vaddq_u32(x15[0], x19_4[0])]);
		x16 = x16.wrapping_add(x5);
	}
	x20 = 0u32;
	loop {
		if !(x20 < x9) { break; }
		x21 = x4.wrapping_add(x20);
		let t49 = iota(x21);
		let t50 = splat(x9);
		let t51: R<1> = R([vcltq_u32(t49[0], t50[0])]);
		let mut t52 = Z1;
		let t53: R<1> = R([vmvnq_u32(t51[0])]);
		if any(&t51) {
			let t54 = ia67e7e20b78f71ae(l, lid0, t51, arg0, x8, x2, x21, a3, a4, 0u64 as u64 as usize as *const u8, t1);
			t52 = R([vbslq_u32(t51[0], t54[0], t52[0])]);
		}
		{
			t52 = R([vbslq_u32(t53[0], t1[0], t52[0])]);
		}
		x22 = t52;
		let t55 = ib959f363e7329cc2(l, lid0, splat(u32::MAX), x22, x4, x5, arg8);
		let t56 = iota(0u32);
		x23_0 = ld_u32((t55.as_ptr() as *const u8) as *const u8, t56, 8);
		x23_4 = ld_u32((t55.as_ptr() as *const u8).wrapping_add(4) as *const u8, t56, 8);
		let t57: R<1> = R([vcneq_u32(x22[0], t1[0])]);
		let t58 = splat(if x14 != 4294967295u32 { u32::MAX } else { 0 });
		let t59: R<1> = R([vandq_u32(t57[0], t58[0])]);
		if any(&t59) {
			let t60 = splat(x14);
			let t61: R<1> = R([vaddq_u32(t60[0], x15[0])]);
			let t62: R<1> = R([vaddq_u32(t61[0], x23_0[0])]);
			let t63 = ia67e7e20b78f71ae(l, lid0, t59, arg0, x8, x2, x21, a3, a4, x3, t62);
		}
		x15 = R([vaddq_u32(x15[0], x23_4[0])]);
		x20 = x20.wrapping_add(x5);
	}
}

/// `cache_open_open_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i62a364f654cb8a82(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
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
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 8], R<1>>(t9);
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
						let mut t18 = [0u32; 8];
						let mut t19 = t17;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							let t20: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t21: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t22: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t23: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t24 = ie8b9bdb68e9147d2(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ie8b9bdb68e9147d2(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(t13);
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

/// `phase_ranges`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i62b18ab8fea6f35a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: u32) {
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x12] = [Z1; 4];
	let [mut x7, mut x8, mut x10, mut x11] = [Z2; 4];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = Z1;
	x4 = t0;
	x5 = iota(x3);
	x6 = t0;
	let mut t1 = live;
	loop {
		let t2 = bits(&t1);
		if t2.count_ones() <= 2 {
			let mut t3 = t2;
			while t3 != 0 {
				let j = t3.trailing_zeros() as usize;
				t3 &= t3 - 1;
				let t4 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let mut x4_j: u32 = t4[j];
				let t5 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let mut x5_j: u32 = t5[j];
				let t6 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut x6_j: u32 = t6[j];
				loop {
					if !(x5_j >= ((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120)) as usize as u64) as u64).wrapping_add(12u64).wrapping_add((x4_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned()) { break; }
					x6_j = x6_j.wrapping_add(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120)) as usize as u64) as u64).wrapping_add(12u64).wrapping_add((x4_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned().wrapping_mul(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120)) as usize as u64) as u64).wrapping_add(24u64).wrapping_add((x4_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned()));
					x5_j = x5_j.wrapping_sub(((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120)) as usize as u64) as u64).wrapping_add(12u64).wrapping_add((x4_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned());
					let t7 = x4_j;
					x4_j = x4_j.wrapping_add(1u32);
				}
				let mut t8 = words1(x4);
				t8[j] = x4_j as u32;
				x4 = regs1(t8);
				let mut t9 = words1(x5);
				t9[j] = x5_j as u32;
				x5 = regs1(t9);
				let mut t10 = words1(x6);
				t10[j] = x6_j as u32;
				x6 = regs1(t10);
			}
			break;
		}
		let t11 = iota(x2i);
		let t12: R<1> = R([vmulq_u32(t11[0], vdupq_n_u32(120))]);
		let t13: R<1> = R([vmulhiq_u32(t11[0], vdupq_n_u32(120))]);
		let t14 = cat_w(lo(t12), lo(t13));
		let t15 = splat64(x2b.wrapping_add(12u64 as usize) as usize as u64) + t14;
		let t16 = cat_w(lo(t15), hi(t15));
		let t17: R<1> = R([vshlq_n_u32::<2>(x4[0])]);
		let t18: R<1> = R([vshrq_n_u32::<30>(x4[0])]);
		let t19 = cat_w(t17, t18);
		let t20 = t16 + t19;
		let t21 = lda_u32(t20, t1);
		let t22: R<1> = R([vcgeq_u32(x5[0], t21[0])]);
		t1 = R([vandq_u32(t1[0], t22[0])]);
		if !any(&t1) { break; }
		let t23: R<1> = R([vmulq_u32(t11[0], vdupq_n_u32(120))]);
		let t24: R<1> = R([vmulhiq_u32(t11[0], vdupq_n_u32(120))]);
		let t25 = cat_w(lo(t23), lo(t24));
		let t26 = splat64(x2b.wrapping_add(12u64 as usize) as usize as u64) + t25;
		let t27 = cat_w(lo(t26), hi(t26));
		let t28: R<1> = R([vshlq_n_u32::<2>(x4[0])]);
		let t29: R<1> = R([vshrq_n_u32::<30>(x4[0])]);
		let t30 = cat_w(t28, t29);
		let t31 = t27 + t30;
		let t32 = lda_u32(t31, t1);
		let t33: R<1> = R([vmulq_u32(t11[0], vdupq_n_u32(120))]);
		let t34: R<1> = R([vmulhiq_u32(t11[0], vdupq_n_u32(120))]);
		let t35 = cat_w(lo(t33), lo(t34));
		let t36 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t35;
		let t37 = cat_w(lo(t36), hi(t36));
		let t38: R<1> = R([vshlq_n_u32::<2>(x4[0])]);
		let t39: R<1> = R([vshrq_n_u32::<30>(x4[0])]);
		let t40 = cat_w(t38, t39);
		let t41 = t37 + t40;
		let t42 = lda_u32(t41, t1);
		let t43: R<1> = R([vmulq_u32(t32[0], t42[0])]);
		let t44: R<1> = R([vaddq_u32(x6[0], t43[0])]);
		x6 = R([vbslq_u32(t1[0], t44[0], x6[0])]);
		let t45: R<1> = R([vmulq_u32(t11[0], vdupq_n_u32(120))]);
		let t46: R<1> = R([vmulhiq_u32(t11[0], vdupq_n_u32(120))]);
		let t47 = cat_w(lo(t45), lo(t46));
		let t48 = splat64(x2b.wrapping_add(12u64 as usize) as usize as u64) + t47;
		let t49 = cat_w(lo(t48), hi(t48));
		let t50: R<1> = R([vshlq_n_u32::<2>(x4[0])]);
		let t51: R<1> = R([vshrq_n_u32::<30>(x4[0])]);
		let t52 = cat_w(t50, t51);
		let t53 = t49 + t52;
		let t54 = lda_u32(t53, t1);
		let t55: R<1> = R([vsubq_u32(x5[0], t54[0])]);
		x5 = R([vbslq_u32(t1[0], t55[0], x5[0])]);
		let t56 = x4;
		x4 = R([vsubq_u32(x4[0], t1[0])]);
	}
	let t57 = iota(x2i);
	let t58: R<1> = R([vmulq_u32(t57[0], vdupq_n_u32(120))]);
	let t59: R<1> = R([vmulhiq_u32(t57[0], vdupq_n_u32(120))]);
	let t60 = cat_w(lo(t58), lo(t59));
	let t61 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t60;
	let t62 = cat_w(lo(t61), hi(t61));
	let t63: R<1> = R([vshlq_n_u32::<2>(x4[0])]);
	let t64: R<1> = R([vshrq_n_u32::<30>(x4[0])]);
	let t65 = cat_w(t63, t64);
	let t66 = t62 + t65;
	let t67 = lda_u32(t66, live);
	let t68: R<1> = R([vmulq_u32(x5[0], t67[0])]);
	x6 = R([vaddq_u32(x6[0], t68[0])]);
	x7 = splat64(9223372036854775807i64 as u64);
	x8 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
	x9 = 0u32;
	let mut t69 = live;
	loop {
		let t70 = bits(&t69);
		if t70.count_ones() <= 2 {
			let mut t71 = t70;
			while t71 != 0 {
				let j = t71.trailing_zeros() as usize;
				t71 &= t71 - 1;
				let t72 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let mut x4_j: u32 = t72[j];
				let t73 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut x6_j: u32 = t73[j];
				let t74 = core::mem::transmute::<R<2>, [u32; 16]>(x7);
				let mut x7_j: i64 = ((t74[8 + j] as u64) << 32 | t74[j] as u64) as i64;
				let t75 = core::mem::transmute::<R<2>, [u32; 16]>(x8);
				let mut x8_j: i64 = ((t75[8 + j] as u64) << 32 | t75[j] as u64) as i64;
				let mut x9_j: u32 = x9;
				let t76 = core::mem::transmute::<R<2>, [u32; 16]>(x10);
				let mut x10_j: i64 = ((t76[8 + j] as u64) << 32 | t76[j] as u64) as i64;
				let t77 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
				let mut x11_j: i64 = ((t77[8 + j] as u64) << 32 | t77[j] as u64) as i64;
				loop {
					if !(x9_j < ((((x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120)) as usize as u64) as u64).wrapping_add(24u64).wrapping_add((x4_j as u64).wrapping_mul(4u64)) as *const u32).read_unaligned()) { break; }
					x10_j = ((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(104)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(104)) as usize as u64) as u64).wrapping_add(16u64) as *const u32).read_unaligned().wrapping_add(16u32.wrapping_mul(x6_j.wrapping_add(x9_j))) as u64) as usize) as *const i64).read_unaligned();
					x11_j = ((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(104)) as usize as u64) as *const *const u8).read_unaligned().wrapping_add((((((x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(104)) as usize as u64) as u64).wrapping_add(16u64) as *const u32).read_unaligned().wrapping_add(16u32.wrapping_mul(x6_j.wrapping_add(x9_j))).wrapping_add(8u32) as u64) as usize) as *const i64).read_unaligned();
					let t78: i64;
					if ((x10_j) < (x7_j)) {
						t78 = x10_j;
					} else {
						t78 = x7_j;
					}
					x7_j = t78;
					let t79: i64;
					if ((x11_j) > (x8_j)) {
						t79 = x11_j;
					} else {
						t79 = x8_j;
					}
					x8_j = t79;
					let t80 = x9_j;
					x9_j = x9_j.wrapping_add(1u32);
				}
				let mut t81 = words2(x7);
				t81[j] = x7_j as u32;
				t81[8 + j] = (x7_j as u64 >> 32) as u32;
				x7 = regs2(t81);
				let mut t82 = words2(x8);
				t82[j] = x8_j as u32;
				t82[8 + j] = (x8_j as u64 >> 32) as u32;
				x8 = regs2(t82);
				let mut t83 = words2(x10);
				t83[j] = x10_j as u32;
				t83[8 + j] = (x10_j as u64 >> 32) as u32;
				x10 = regs2(t83);
				let mut t84 = words2(x11);
				t84[j] = x11_j as u32;
				t84[8 + j] = (x11_j as u64 >> 32) as u32;
				x11 = regs2(t84);
			}
			break;
		}
		let t85: R<1> = R([vmulq_u32(t57[0], vdupq_n_u32(120))]);
		let t86: R<1> = R([vmulhiq_u32(t57[0], vdupq_n_u32(120))]);
		let t87 = cat_w(lo(t85), lo(t86));
		let t88 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t87;
		let t89 = cat_w(lo(t88), hi(t88));
		let t90: R<1> = R([vshlq_n_u32::<2>(x4[0])]);
		let t91: R<1> = R([vshrq_n_u32::<30>(x4[0])]);
		let t92 = cat_w(t90, t91);
		let t93 = t89 + t92;
		let t94 = lda_u32(t93, t69);
		let t95 = splat(x9);
		let t96: R<1> = R([vcltq_u32(t95[0], t94[0])]);
		t69 = R([vandq_u32(t69[0], t96[0])]);
		if !any(&t69) { break; }
		let t97 = iota(x1i);
		let t98 = ix_on(t69, t97);
		let t99 = ld_u64(x1b as *const u8, t98, 104);
		let t100 = ix_on(t69, t97);
		let t101 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t100, 104);
		let t102 = splat(x9);
		let t103: R<1> = R([vaddq_u32(x6[0], t102[0])]);
		let t104 = splat(16u32);
		let t105: R<1> = R([vmulq_u32(t104[0], t103[0])]);
		let t106: R<1> = R([vaddq_u32(t101[0], t105[0])]);
		let t107: R<1> = R([t106[0]]);
		let t108 = t99 + cat_w(t107, Z1);
		x10 = lda_u64(t108, t69);
		let t109 = ix_on(t69, t97);
		let t110 = ld_u64(x1b as *const u8, t109, 104);
		let t111 = ix_on(t69, t97);
		let t112 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t111, 104);
		let t113 = splat(x9);
		let t114: R<1> = R([vaddq_u32(x6[0], t113[0])]);
		let t115: R<1> = R([vmulq_u32(t104[0], t114[0])]);
		let t116: R<1> = R([vaddq_u32(t112[0], t115[0])]);
		let t117 = splat(8u32);
		let t118: R<1> = R([vaddq_u32(t116[0], t117[0])]);
		let t119: R<1> = R([t118[0]]);
		let t120 = t110 + cat_w(t119, Z1);
		x11 = lda_u64(t120, t69);
		let t121 = lt64s(x10, x7);
		let mut t122 = Z2;
		let t123: R<1> = R([vandq_u32(t69[0], t121[0])]);
		let t124: R<1> = R([vbicq_u32(t69[0], t121[0])]);
		{
			t122 = R(core::array::from_fn(|r| vbslq_u32(t123[0], x10[r], t122[r])));
		}
		{
			t122 = R(core::array::from_fn(|r| vbslq_u32(t124[0], x7[r], t122[r])));
		}
		x7 = R(core::array::from_fn(|r| vbslq_u32(t69[0], t122[r], x7[r])));
		let t125 = lt64s(x8, x11);
		let mut t126 = Z2;
		let t127: R<1> = R([vandq_u32(t69[0], t125[0])]);
		let t128: R<1> = R([vbicq_u32(t69[0], t125[0])]);
		{
			t126 = R(core::array::from_fn(|r| vbslq_u32(t127[0], x11[r], t126[r])));
		}
		{
			t126 = R(core::array::from_fn(|r| vbslq_u32(t128[0], x8[r], t126[r])));
		}
		x8 = R(core::array::from_fn(|r| vbslq_u32(t69[0], t126[r], x8[r])));
		let t129: R<1> = R([vandq_u32(t69[0], live[0])]);
		let t130 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t131: R<1> = R([vmulq_u32(t57[0], vdupq_n_u32(120))]);
	let t132: R<1> = R([vmulhiq_u32(t57[0], vdupq_n_u32(120))]);
	let t133 = cat_w(lo(t131), lo(t132));
	let t134 = splat64(x2b as usize as u64) + t133;
	let t135 = cat_w(lo(t134), hi(t134));
	let t136: R<1> = R([vshlq_n_u32::<2>(x4[0])]);
	let t137: R<1> = R([vshrq_n_u32::<30>(x4[0])]);
	let t138 = cat_w(t136, t137);
	let t139 = t135 + t138;
	let t140 = lda_u32(t139, live);
	let t141 = splat(120u32);
	let t142: R<1> = R([vaddq_u32(t140[0], t141[0])]);
	let t143 = splat64(x0 as usize as u64);
	x12 = i9b1c3f4b861184ea(l, lid0, live, t143, t142, 8u32);
	let t144 = splat(16u32);
	let t145: R<1> = R([vmulq_u32(t144[0], x5[0])]);
	let t146: R<1> = R([vaddq_u32(x12[0], t145[0])]);
	let t147 = words1(t146);
	stj_u64(live, x7, |j| (x0 as *mut u8).add(t147[j] as usize * 1));
	let t148: R<1> = R([vmulq_u32(t144[0], x5[0])]);
	let t149: R<1> = R([vaddq_u32(x12[0], t148[0])]);
	let t150 = splat(8u32);
	let t151: R<1> = R([vaddq_u32(t149[0], t150[0])]);
	let t152 = words1(t151);
	stj_u64(live, x8, |j| (x0 as *mut u8).add(t152[j] as usize * 1));
}

/// `blob_find`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i62d643cfb466c923(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: &mut [R<2>; 4], x3: &mut [R<1>; 3]) -> R<1> {
	let mut x4 = [[0u8; 200]; 8];
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = 0i32 as usize;
	let t1 = i1b10311cb0d47a03(l, lid0, live, x0, x1, 0u32, (*x2)[t0]);
	let t2 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t2[j] != 0 { core::ptr::copy(((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
	x5 = ie47044fa25510567(l, lid0, live, x4.as_mut_ptr() as *const u8, 0u32);
	let mut t3 = live;
	loop {
		let t4 = splat(4294967295u32);
		let t5: R<1> = R([vcneq_u32(x5[0], t4[0])]);
		t3 = R([vandq_u32(t3[0], t5[0])]);
		if !any(&t3) { break; }
		let mut t6 = Z1;
		x6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x7 = 1u32;
		let mut t7 = t3;
		loop {
			let t8: R<1> = R([vandq_u32(vdupq_n_u32(if x7 < 4u32 { u32::MAX } else { 0 }), x6[0])]);
			t7 = R([vandq_u32(t7[0], t8[0])]);
			if !any(&t7) { break; }
			let t9 = splat(x7);
			let t10 = ie26c776c012e6ba3(l, lid0, t7, x0, x1, x5, t9);
			let t11 = x7 as usize;
			let t12 = eq64(t10, (*x2)[t11]);
			x6 = R([vbslq_u32(t7[0], t12[0], x6[0])]);
			let t13: R<1> = R([vandq_u32(t7[0], live[0])]);
			let t14 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t15: R<1> = R([vmvnq_u32(x6[0])]);
		let t16: R<1> = R([vandq_u32(t3[0], t15[0])]);
		if any(&t16) {
			t6 = R([vorrq_u32(t6[0], t16[0])]);
		}
		let t17: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t6[0])]);
		if any(&t17) {
			let t18 = splat(4u32);
			let t19 = ie26c776c012e6ba3(l, lid0, t17, x0, x1, x5, t18);
			let t20: R<1> = R([t19[0]]);
			(*x3)[0] = R([vbslq_u32(t17[0], t20[0], (*x3)[0][0])]);
			let t21 = splat(5u32);
			let t22 = ie26c776c012e6ba3(l, lid0, t17, x0, x1, x5, t21);
			let t23: R<1> = R([t22[0]]);
			(*x3)[1] = R([vbslq_u32(t17[0], t23[0], (*x3)[1][0])]);
			let t24 = splat(6u32);
			let t25 = ie26c776c012e6ba3(l, lid0, t17, x0, x1, x5, t24);
			let t26: R<1> = R([t25[0]]);
			(*x3)[2] = R([vbslq_u32(t17[0], t26[0], (*x3)[2][0])]);
			let t27 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t17[0], t27[0], res[0])]);
			live = R([vbicq_u32(live[0], t17[0])]);
		}
		let t28: R<1> = R([vandq_u32(t3[0], live[0])]);
		let t29 = ie47044fa25510567(l, lid0, t28, x4.as_mut_ptr() as *const u8, 0u32);
		x5 = R([vbslq_u32(t28[0], t29[0], x5[0])]);
		t3 = R([vandq_u32(t3[0], live[0])]);
	}
	if any(&live) {
		let t30 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t30[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `delta_below`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i62d8bbccd25488cd(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let mut t0: bool = (x0.wrapping_add(64usize) as *const u32).read_unaligned() == 809911634u32;
	if t0 {
		t0 = (x0.wrapping_add(68usize) as *const u32).read_unaligned() > 0u32;
	}
	let t1: u32;
	if t0 {
		t1 = (x0.wrapping_add(72usize) as *const u32).read_unaligned();
	} else {
		t1 = 4294967295u32;
	}
	res = t1;
	return res;
}

/// `wave_source_write_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i636be1eea4857e21(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
	let mut x16: u32 = 0;
	let [mut x13, mut x15, mut x17, mut x19, mut x20, mut x21, mut x22, mut x23] = [Z1; 8];
	let mut x18 = Z2;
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
		let t11 = splat64(x12 as usize as u64);
		let t12 = splat(3u32);
		let t13 = i5eb6b67aede8ef98(l, lid0, live, t11, t0, t12);
		let t14 = ix_on(live, t13);
		x13 = ld_u32(x12 as *const u8, t14, 1);
		x14 = (arg2 as *const u32).read_unaligned();
		let t15: R<1> = R([vshlq_u32(x13[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
		let t16 = splat(1u32);
		let t17: R<1> = R([vcneq_u32(t15[0], t16[0])]);
		let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
		{
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		if any(&live) {
			let t19 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x15 = i566f639857e32893(l, lid0, live, x11, t19, x12, x10, x14, 1u32);
			let t20 = splat(4294967295u32);
			let t21: R<1> = R([vceqq_u32(x15[0], t20[0])]);
			let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
			{
				live = R([vbicq_u32(live[0], t22[0])]);
			}
			if any(&live) {
				let t23 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t24 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t25 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(18u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t26 = ie9b6294900e29a40(l, lid0, live, arg1, t23, t24, 8u32, (arg2.wrapping_add(12usize) as *const u32).read_unaligned(), (arg2.wrapping_add(8usize) as *const u32).read_unaligned(), t25);
				x17 = id8f91d3b44be06f4(l, lid0, live, x11, x12, x10, x14);
				let mut t27 = Z2;
				let t28: R<1> = R([vandq_u32(live[0], x17[0])]);
				let t29: R<1> = R([vbicq_u32(live[0], x17[0])]);
				if any(&t28) {
					let t30: R<2>;
					let t31 = bits(&t28);
					if t31.count_ones() <= 2 {
						let mut t32 = [0u32; 16];
						let mut t33 = t31;
						while t33 != 0 {
							let j = t33.trailing_zeros() as usize;
							t33 &= t33 - 1;
							let t34 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t35: u64 = t34 as usize as u64;
							t32[j] = t35 as u32;
							t32[8 + j] = (t35 >> 32) as u32;
						}
						t30 = core::mem::transmute::<[u32; 16], R<2>>(t32);
					} else {
						let t36 = i23fa898e87babca6(l, lid0, t28, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t30 = splat64(t36 as usize as u64);
					}
					t27 = R(core::array::from_fn(|r| vbslq_u32(t28[0], t30[r], t27[r])));
				}
				if any(&t29) {
					let t37: R<2>;
					let t38 = bits(&t29);
					if t38.count_ones() <= 2 {
						let mut t39 = [0u32; 16];
						let mut t40 = t38;
						while t40 != 0 {
							let j = t40.trailing_zeros() as usize;
							t40 &= t40 - 1;
							let t41 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t42: u64 = t41 as usize as u64;
							t39[j] = t42 as u32;
							t39[8 + j] = (t42 >> 32) as u32;
						}
						t37 = core::mem::transmute::<[u32; 16], R<2>>(t39);
					} else {
						let t43 = i23fa898e87babca6(l, lid0, t29, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t37 = splat64(t43 as usize as u64);
					}
					t27 = R(core::array::from_fn(|r| vbslq_u32(t29[0], t37[r], t27[r])));
				}
				x18 = t27;
				let t44 = addrs_w(x18, live);
				let t45 = splat(268435455u32);
				x19 = R([vandq_u32(x13[0], t45[0])]);
				let t46 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t47 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t48 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t49 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				x20 = i1d488c613d1eb16c(l, lid0, live, arg0, x11, t46, t47, t48, t49, t26.as_ptr(), x12, x10, x15, 1u32);
				let t50 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t51 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t52 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t53 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				x21 = ibae575c015d6bee0(l, lid0, live, arg0, x11, t50, t51, t52, t53, t26.as_ptr(), x12, x10, x15, 1u32, x18, x19);
				x22 = R([vaddq_u32(x19[0], x21[0])]);
				let mut t54 = live;
				loop {
					let t55: R<1> = R([vaddq_u32(x19[0], x20[0])]);
					let t56: R<1> = R([vcltq_u32(x22[0], t55[0])]);
					t54 = R([vandq_u32(t54[0], t56[0])]);
					if !any(&t54) { break; }
					let t57 = bits(&t54);
					if t57.count_ones() <= 2 {
						let t58 = core::mem::transmute::<R<2>, [u32; 16]>(x18);
						let t59 = core::mem::transmute::<R<1>, [u32; 8]>(x22);
						let mut t60 = t57;
						while t60 != 0 {
							let j = t60.trailing_zeros() as usize;
							t60 &= t60 - 1;
							ia4d682d569154817(l, lid0, splat(u32::MAX), ((t58[8 + j] as u64) << 32 | t58[j] as u64) as usize as *const u8, t59[j]);
						}
					} else {
						i5ac83b123c673d8f(l, lid0, t54, x18, x22);
					}
					let t61: R<1> = R([vandq_u32(t54[0], live[0])]);
					let t62: R<1> = R([vaddq_u32(x22[0], t16[0])]);
					let t63 = x22;
					x22 = t62;
				}
				let mut t64: bool = 1u32 == 1u32;
				if !t64 {
					t64 = 1u32 == 2u32;
				}
				let t65: R<1> = R([vmvnq_u32(x17[0])]);
				let t66: R<1> = R([vandq_u32(vdupq_n_u32(if t64 { u32::MAX } else { 0 }), t65[0])]);
				let t67 = Z1;
				let t68: R<1> = R([vcneq_u32(x21[0], t67[0])]);
				let t69: R<1> = R([vandq_u32(t66[0], t68[0])]);
				let t70: R<1> = R([vandq_u32(live[0], t69[0])]);
				{
					let t71: R<2>;
					let t72 = bits(&t70);
					if t72.count_ones() <= 2 {
						let mut t73 = [0u32; 16];
						let mut t74 = t72;
						while t74 != 0 {
							let j = t74.trailing_zeros() as usize;
							t74 &= t74 - 1;
							let t75 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t76: u64 = t75 as usize as u64;
							t73[j] = t76 as u32;
							t73[8 + j] = (t76 >> 32) as u32;
						}
						t71 = core::mem::transmute::<[u32; 16], R<2>>(t73);
					} else {
						let t77 = i23fa898e87babca6(l, lid0, t70, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t71 = splat64(t77 as usize as u64);
					}
					i18dd5391171cd949(l, lid0, t70, t71, 328u32, x21);
				}
				let mut t78: bool = 1u32 == 1u32;
				if !t78 {
					t78 = 1u32 == 2u32;
				}
				let t79: R<1> = R([vmvnq_u32(x17[0])]);
				let t80: R<1> = R([vandq_u32(vdupq_n_u32(if t78 { u32::MAX } else { 0 }), t79[0])]);
				let t81: R<1> = R([vcneq_u32(x21[0], t67[0])]);
				let t82: R<1> = R([vandq_u32(t80[0], t81[0])]);
				let t83: R<1> = R([vandq_u32(live[0], t82[0])]);
				let mut t84: R<1> = t82;
				if any(&t83) {
					let t85: R<1>;
					let t86 = bits(&t83);
					if t86.count_ones() <= 2 {
						let t87 = core::mem::transmute::<R<1>, [u32; 8]>(x15);
						let mut t88 = [0u32; 8];
						let mut t89 = t86;
						while t89 != 0 {
							let j = t89.trailing_zeros() as usize;
							t89 &= t89 - 1;
							let t90 = ice186aa41091bec4(l, lid0, splat(u32::MAX), x11, t87[j]);
							t88[j] = if t90 { u32::MAX } else { 0 };
						}
						t85 = core::mem::transmute::<[u32; 8], R<1>>(t88);
					} else {
						t85 = i7748aecea744287c(l, lid0, t83, x11, x15);
					}
					t84 = R([vbslq_u32(t83[0], t85[0], t84[0])]);
				}
				let t91: R<1> = R([vandq_u32(live[0], t84[0])]);
				{
					let t92: R<2>;
					let t93 = bits(&t91);
					if t93.count_ones() <= 2 {
						let mut t94 = [0u32; 16];
						let mut t95 = t93;
						while t95 != 0 {
							let j = t95.trailing_zeros() as usize;
							t95 &= t95 - 1;
							let t96 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t97: u64 = t96 as usize as u64;
							t94[j] = t97 as u32;
							t94[8 + j] = (t97 >> 32) as u32;
						}
						t92 = core::mem::transmute::<[u32; 16], R<2>>(t94);
					} else {
						let t98 = i23fa898e87babca6(l, lid0, t91, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t92 = splat64(t98 as usize as u64);
					}
					i18dd5391171cd949(l, lid0, t91, t92, 376u32, x21);
				}
				let t99: R<1> = R([vmvnq_u32(x17[0])]);
				let t100: R<1> = R([vandq_u32(vdupq_n_u32(if 1u32 == 2u32 { u32::MAX } else { 0 }), t99[0])]);
				let mut t101 = Z1;
				let t102: R<1> = R([vandq_u32(live[0], t100[0])]);
				let t103: R<1> = R([vbicq_u32(live[0], t100[0])]);
				if any(&t102) {
					let t104: R<2>;
					let t105 = bits(&t102);
					if t105.count_ones() <= 2 {
						let mut t106 = [0u32; 16];
						let mut t107 = t105;
						while t107 != 0 {
							let j = t107.trailing_zeros() as usize;
							t107 &= t107 - 1;
							let t108 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t109: u64 = t108 as usize as u64;
							t106[j] = t109 as u32;
							t106[8 + j] = (t109 >> 32) as u32;
						}
						t104 = core::mem::transmute::<[u32; 16], R<2>>(t106);
					} else {
						let t110 = i23fa898e87babca6(l, lid0, t102, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t104 = splat64(t110 as usize as u64);
					}
					let t111 = i63eebb4bf329b0a8(l, lid0, t102, arg0, x11, t104, t26.as_ptr(), x12, x10, x15);
					t101 = R([vbslq_u32(t102[0], t111[0], t101[0])]);
				}
				{
					t101 = R([vbslq_u32(t103[0], t67[0], t101[0])]);
				}
				x23 = t101;
				let t112: R<1> = R([vcneq_u32(x23[0], t67[0])]);
				let t113: R<1> = R([vandq_u32(live[0], t112[0])]);
				{
					let t114: R<2>;
					let t115 = bits(&t113);
					if t115.count_ones() <= 2 {
						let mut t116 = [0u32; 16];
						let mut t117 = t115;
						while t117 != 0 {
							let j = t117.trailing_zeros() as usize;
							t117 &= t117 - 1;
							let t118 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t119: u64 = t118 as usize as u64;
							t116[j] = t119 as u32;
							t116[8 + j] = (t119 >> 32) as u32;
						}
						t114 = core::mem::transmute::<[u32; 16], R<2>>(t116);
					} else {
						let t120 = i23fa898e87babca6(l, lid0, t113, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t114 = splat64(t120 as usize as u64);
					}
					i18dd5391171cd949(l, lid0, t113, t114, 336u32, x23);
				}
			}
		}
	}
}

/// `rr_number`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i63777e1e9be09d25(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 34], x1: R<1>, x2: &mut R<2>) -> R<1> {
	let [mut x4, mut x5, mut x8, mut x3_8, mut x3_12] = [Z1; 5];
	let [mut x6, mut x7, mut x3_0] = [Z2; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i03a09f49498356a4(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(44u32);
	let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t3[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5 = i0ccf79b6a41dd4a0(l, lid0, live, &mut (*x0), x1);
		let t6 = iota(0u32);
		let t7 = ix_on(live, t6);
		x3_0 = ld_u64((t5.as_ptr() as *const u8) as *const u8, t7, 24);
		let t8 = addrs_w(x3_0, live);
		let t9 = ix_on(live, t6);
		x3_8 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(8) as *const u8, t9, 24);
		let t10 = ix_on(live, t6);
		x3_12 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(12) as *const u8, t10, 24);
		x4 = x3_8;
		let t11: R<1> = R([vcltq_u32(x4[0], x3_12[0])]);
		let t12: R<1> = R([vandq_u32(live[0], t11[0])]);
		let mut t13: R<1> = t11;
		if any(&t12) {
			let t14: R<1> = R([x4[0]]);
			let t15 = x3_0 + cat_w(t14, Z1);
			let t16 = lda_u8(t15, t12);
			let t17 = splat(45i32 as u32);
			let t18: R<1> = R([vceqq_u32(t16[0], t17[0])]);
			t13 = R([vbslq_u32(t12[0], t18[0], t13[0])]);
		}
		x5 = t13;
		let t19: R<1> = R([vcltq_u32(x4[0], x3_12[0])]);
		let t20: R<1> = R([vandq_u32(live[0], t19[0])]);
		let mut t21: R<1> = t19;
		if any(&t20) {
			let t22: R<1> = R([x4[0]]);
			let t23 = x3_0 + cat_w(t22, Z1);
			let t24 = lda_u8(t23, t20);
			let t25 = splat(45i32 as u32);
			let t26: R<1> = R([vceqq_u32(t24[0], t25[0])]);
			let t27: R<1> = R([vbicq_u32(t20[0], t26[0])]);
			let mut t28: R<1> = t26;
			if any(&t27) {
				let t29: R<1> = R([x4[0]]);
				let t30 = x3_0 + cat_w(t29, Z1);
				let t31 = lda_u8(t30, t27);
				let t32 = splat(43i32 as u32);
				let t33: R<1> = R([vceqq_u32(t31[0], t32[0])]);
				t28 = R([vbslq_u32(t27[0], t33[0], t28[0])]);
			}
			t21 = R([vbslq_u32(t20[0], t28[0], t21[0])]);
		}
		let t34: R<1> = R([vandq_u32(live[0], t21[0])]);
		{
			let t35 = x4;
			x4 = R([vsubq_u32(x4[0], t34[0])]);
		}
		let t36: R<1> = R([vceqq_u32(x4[0], x3_12[0])]);
		let t37: R<1> = R([vandq_u32(live[0], t36[0])]);
		{
			let t38 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t37[0], t38[0], res[0])]);
			live = R([vbicq_u32(live[0], t37[0])]);
		}
		if any(&live) {
			x6 = splat64(0u64);
			let mut t39 = Z2;
			let t40: R<1> = R([vandq_u32(live[0], x5[0])]);
			let t41: R<1> = R([vbicq_u32(live[0], x5[0])]);
			{
				let t42 = splat64(9223372036854775808u64);
				t39 = R(core::array::from_fn(|r| vbslq_u32(t40[0], t42[r], t39[r])));
			}
			{
				let t43 = splat64(9223372036854775807u64);
				t39 = R(core::array::from_fn(|r| vbslq_u32(t41[0], t43[r], t39[r])));
			}
			x7 = t39;
			let mut t44 = live;
			loop {
				let t45: R<1> = R([vcltq_u32(x4[0], x3_12[0])]);
				t44 = R([vandq_u32(t44[0], t45[0])]);
				if !any(&t44) { break; }
				let t46: R<1> = R([x4[0]]);
				let t47 = x3_0 + cat_w(t46, Z1);
				let t48 = lda_u8(t47, t44);
				let t49 = splat(48u32);
				x8 = R([vsubq_u32(t48[0], t49[0])]);
				let t50 = splat(9u32);
				let t51: R<1> = R([vcgtq_u32(x8[0], t50[0])]);
				let t52: R<1> = R([x8[0]]);
				let t53 = x7 - cat_w(t52, Z1);
				let t54 = splat(10u32);
				let (mut t55xl, mut t55xh, mut t55yl, mut t55yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
				vst1q_u32(t55xl.as_mut_ptr().add(0), t53[0]); vst1q_u32(t55xh.as_mut_ptr().add(0), t53[1]); vst1q_u32(t55yl.as_mut_ptr().add(0), t54[0]); vst1q_u32(t55yh.as_mut_ptr().add(0), Z);
				for j in 0..8 { let q = (((t55xh[j] as u64) << 32 | t55xl[j] as u64) as u64).checked_div(((t55yh[j] as u64) << 32 | t55yl[j] as u64) as u64).unwrap_or(0) as u64; t55xl[j] = q as u32; t55xh[j] = (q >> 32) as u32; }
				let t56: R<1> = R([vld1q_u32(t55xl.as_ptr().add(0))]);
				let t57: R<1> = R([vld1q_u32(t55xh.as_ptr().add(0))]);
				let t58 = cat_w(t56, t57);
				let t59 = lt64(t58, x6);
				let t60: R<1> = R([vorrq_u32(t51[0], t59[0])]);
				let t61: R<1> = R([vandq_u32(t44[0], t60[0])]);
				{
					let t62 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(t61[0], t62[0], res[0])]);
					live = R([vbicq_u32(live[0], t61[0])]);
				}
				let t63: R<1> = R([vandq_u32(t44[0], live[0])]);
				if any(&t63) {
					let t64 = x6 * splat64(10u64);
					let t65: R<1> = R([x8[0]]);
					let t66 = t64 + cat_w(t65, Z1);
					x6 = R(core::array::from_fn(|r| vbslq_u32(t63[0], t66[r], x6[r])));
				}
				let t67: R<1> = R([vandq_u32(t44[0], live[0])]);
				let t68 = splat(1u32);
				let t69: R<1> = R([vaddq_u32(x4[0], t68[0])]);
				let t70 = x4;
				x4 = t69;
				t44 = R([vandq_u32(t44[0], live[0])]);
			}
			if any(&live) {
				let mut t71 = Z2;
				let t72: R<1> = R([vandq_u32(live[0], x5[0])]);
				let t73: R<1> = R([vbicq_u32(live[0], x5[0])]);
				{
					let t74 = splat64(0u64) - x6;
					t71 = R(core::array::from_fn(|r| vbslq_u32(t72[0], t74[r], t71[r])));
				}
				{
					t71 = R(core::array::from_fn(|r| vbslq_u32(t73[0], x6[r], t71[r])));
				}
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t71[r], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0].0[r])));
				let t75 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(live[0], t75[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `merge_header_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6399917cc34b4fba(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `intern_made_hash_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i63ca752fdd884c65(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = (t0.wrapping_add(320usize) as *const u32).read_unaligned().wrapping_sub((t1.wrapping_add(324usize) as *const u32).read_unaligned());
	return res;
}

/// `xt_full`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i63d09f8fb20771bd(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<1>, x5: *const u8, x6: R<1>, x7: R<1>, x8: R<1>, x9: R<1>, x10: R<1>, x11: R<1>) -> [u8; 120] {
	let mut x12 = [0u8; 120];
	let mut live = k;
	let mut res: [u8; 120] = [0u8; 120];
	if !any(&live) { return res; }
	let t0 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
	let t1 = bits(&live);
	if t1 != 0 { let j = 31 - t1.leading_zeros() as usize; ((x12.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8); }
	let t2 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
	let t3 = bits(&live);
	if t3 != 0 { let j = 31 - t3.leading_zeros() as usize; ((x12.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(((t2[8 + j] as u64) << 32 | t2[j] as u64) as usize as *const u8); }
	let t4 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
	let t5 = bits(&live);
	if t5 != 0 { let j = 31 - t5.leading_zeros() as usize; ((x12.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(((t4[8 + j] as u64) << 32 | t4[j] as u64) as usize as *const u8); }
	let t6 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
	let t7 = bits(&live);
	if t7 != 0 { let j = 31 - t7.leading_zeros() as usize; ((x12.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8); }
	let t8 = bits(&live);
	if t8 != 0 {
	    let j = 31 - t8.leading_zeros() as usize;
	    ((x12.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x4)[j]);
	}
	if any(&live) { core::ptr::copy(x5, (x12.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u8, 56); }
	let t9 = bits(&live);
	if t9 != 0 {
	    let j = 31 - t9.leading_zeros() as usize;
	    ((x12.as_mut_ptr() as *const u8).wrapping_add(96usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x6)[j]);
	}
	let t10 = bits(&live);
	if t10 != 0 {
	    let j = 31 - t10.leading_zeros() as usize;
	    ((x12.as_mut_ptr() as *const u8).wrapping_add(100usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x7)[j]);
	}
	let t11 = bits(&live);
	if t11 != 0 {
	    let j = 31 - t11.leading_zeros() as usize;
	    ((x12.as_mut_ptr() as *const u8).wrapping_add(104usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x8)[j]);
	}
	let t12 = bits(&live);
	if t12 != 0 {
	    let j = 31 - t12.leading_zeros() as usize;
	    ((x12.as_mut_ptr() as *const u8).wrapping_add(108usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x9)[j]);
	}
	let t13 = bits(&live);
	if t13 != 0 {
	    let j = 31 - t13.leading_zeros() as usize;
	    ((x12.as_mut_ptr() as *const u8).wrapping_add(112usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x10)[j]);
	}
	let t14 = bits(&live);
	if t14 != 0 {
	    let j = 31 - t14.leading_zeros() as usize;
	    ((x12.as_mut_ptr() as *const u8).wrapping_add(116usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x11)[j]);
	}
	res = ((x12.as_mut_ptr() as *const u8) as *const [u8; 120]).read_unaligned();
	return res;
}


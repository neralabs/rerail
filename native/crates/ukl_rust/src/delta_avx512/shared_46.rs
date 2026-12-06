//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wave_head_scan_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic10d8d9923690a13(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x25: [R<1>; 6] = [Z1; 6];
	let mut x69: [R<1>; 6] = [Z1; 6];
	let mut x74: [R<1>; 6] = [Z1; 6];
	let mut x79: [R<1>; 6] = [Z1; 6];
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
	let mut x20: u32 = 0;
	let mut x22: u32 = 0;
	let mut x24: u32 = 0;
	let mut x28: *const u8 = core::ptr::null();
	let mut x31: u32 = 0;
	let mut x33: u32 = 0;
	let mut x39: u32 = 0;
	let mut x41: u32 = 0;
	let mut x47: u32 = 0;
	let mut x50: u32 = 0;
	let mut x52: u32 = 0;
	let mut x59: u32 = 0;
	let mut x60: u32 = 0;
	let mut x62: u32 = 0;
	let mut x66: u32 = 0;
	let mut x68: u32 = 0;
	let mut x71: u32 = 0;
	let mut x73: u32 = 0;
	let mut x78: u32 = 0;
	let [mut x21, mut x26, mut x27, mut x29, mut x30, mut x34, mut x35, mut x36, mut x37, mut x38, mut x40, mut x42, mut x44, mut x45, mut x48, mut x49, mut x51, mut x53, mut x54, mut x55, mut x57, mut x58, mut x61, mut x63, mut x64, mut x65, mut x67, mut x70, mut x72, mut x75, mut x76, mut x77, mut x80, mut x81, mut x82] = [Z1; 35];
	let [mut x23, mut x32, mut x43, mut x46, mut x56] = [Z2; 5];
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
		x19 = (arg2.wrapping_add(8usize) as *const u32).read_unaligned();
		x20 = i6c8e98bfafafbb28(l, lid0, live, x15);
		let t11 = Z1;
		x21 = t11;
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t15 = ie9b6294900e29a40(l, lid0, live, arg1, t12, t13, 5u32, x18, 2u32, t14);
		x23 = splat64(0u64);
		x24 = 0u32;
		loop {
			if !(x24 < x20) { break; }
			let t16 = i1fd082d6bd7e271c(l, lid0, live, x11, x14, x15, x24, x17, x18);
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
						let t25 = i50e9d17a658261fd(l, lid0, splat(u32::MAX), x11, x14, x15, x24, x17);
						t23[j] = vgetq_lane_u32::<0>(t25[0]);
					}
					t21 = core::mem::transmute::<[u32; 16], R<1>>(t23);
				} else {
					t21 = i50e9d17a658261fd(l, lid0, t19, x11, x14, x15, x24, x17);
				}
				t20 = R([vbslq_u32(t19[0], t21[0], t20[0])]);
			}
			let t26: R<1> = R([vandq_u32(live[0], t20[0])]);
			{
				let t27 = x21;
				x21 = R([vsubq_u32(x21[0], t26[0])]);
			}
			let t28 = splat(x24);
			let t29 = t15.as_ptr();
			x26 = i6d7b676cf1cbc261(l, lid0, live, arg0, x11, x12, x13, x14, t29, x15, x16, t28, x17, x18, &mut x25);
			let t30: R<1> = R([vcneq_u32(x26[0], t17[0])]);
			let t31: R<1> = R([vandq_u32(live[0], t30[0])]);
			let mut t32: R<1> = t30;
			if any(&t31) {
				let t33: R<1>;
				let t34 = bits(&t31);
				if t34.count_ones() <= 2 {
					let t35 = core::mem::transmute::<R<1>, [u32; 16]>(x26);
					let t36 = core::mem::transmute::<R<1>, [u32; 16]>(x25[1]);
					let mut t37 = [0u32; 16];
					let mut t38 = t34;
					while t38 != 0 {
						let j = t38.trailing_zeros() as usize;
						t38 &= t38 - 1;
						let t39 = ib7cd043709f96309(l, lid0, x16, t35[j], t36[j], x19);
						t37[j] = vgetq_lane_u32::<0>(t39[0]);
					}
					t33 = core::mem::transmute::<[u32; 16], R<1>>(t37);
				} else {
					t33 = i3c3d7e47dd371a0b(l, lid0, t31, x16, x26, x25[1], x19);
				}
				t32 = R([vbslq_u32(t31[0], t33[0], t32[0])]);
			}
			let t40: R<1> = R([vandq_u32(live[0], t32[0])]);
			{
				let t41 = x21;
				x21 = R([vsubq_u32(x21[0], t40[0])]);
			}
			let t42 = x24;
			x24 = x24.wrapping_add(1u32);
		}
		let t43 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t44 = i95883d5f5c3defea(l, lid0, live, t43);
		x27 = splat(t44);
		let t45: R<1> = R([vcgtq_u32(x21[0], t11[0])]);
		let t46: R<1> = R([vandq_u32(live[0], t45[0])]);
		let mut t47: R<1> = t45;
		if any(&t46) {
			let t48: R<1> = R([vaddq_u32(x27[0], x21[0])]);
			let t49 = splat(32u32);
			let t50: R<1> = R([vmulq_u32(t49[0], t48[0])]);
			let t51 = splat(480u32);
			let t52: R<1> = R([vaddq_u32(t51[0], t50[0])]);
			let t53 = cat_w(lo(t52), Z1);
			let t54 = i33e515bd44c9eac0(l, lid0, t46, arg5, 14u32, t53);
			let t55: R<1> = R([vmvnq_u32(t54[0])]);
			t47 = R([vbslq_u32(t46[0], t55[0], t47[0])]);
		}
		let t56: R<1> = R([vandq_u32(live[0], t47[0])]);
		{
			live = R([vbicq_u32(live[0], t56[0])]);
		}
		if any(&live) {
			x28 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let mut t57: bool = (x28.wrapping_add(352usize) as *const u32).read_unaligned() != 0u32;
			if t57 {
				t57 = (x28.wrapping_add(360usize) as *const u32).read_unaligned() == 0u32;
			}
			if t57 {
				x29 = t11;
				x30 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x31 = 0u32;
				loop {
					if !(x31 < 8u32) { break; }
					let mut t58 = Z1;
					let t59 = i793a484afe7d18bd(l, lid0, live, x14, x18.wrapping_mul(8u32).wrapping_add(x31));
					if !(t59) {
						t58 = R([vorrq_u32(t58[0], live[0])]);
					}
					let t60: R<1> = R([vbicq_u32(vandq_u32(live[0], live[0]), t58[0])]);
					if any(&t60) {
						let t61 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						x30 = R([vbslq_u32(t60[0], t61[0], x30[0])]);
						let t62: R<2>;
						let t63 = bits(&t60);
						if t63.count_ones() <= 2 {
							let mut t64 = [0u32; 32];
							let mut t65 = t63;
							while t65 != 0 {
								let j = t65.trailing_zeros() as usize;
								t65 &= t65 - 1;
								let t66: u32 = (arg1.wrapping_add((5u32.wrapping_add(x31) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t67 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t66);
								let t68: u64 = t67 as usize as u64;
								t64[j] = t68 as u32;
								t64[16 + j] = (t68 >> 32) as u32;
							}
							t62 = core::mem::transmute::<[u32; 32], R<2>>(t64);
						} else {
							let t69: u32 = (arg1.wrapping_add((5u32.wrapping_add(x31) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t70 = i23fa898e87babca6(l, lid0, t60, arg0, t69);
							t62 = splat64(t70 as usize as u64);
						}
						x32 = t62;
						let t71 = addrs_w(x32, t60);
						let t72: R<1>;
						let t73 = bits(&t60);
						if t73.count_ones() <= 2 {
							let t74 = core::mem::transmute::<R<2>, [u32; 32]>(x32);
							let mut t75 = [0u32; 16];
							let mut t76 = t73;
							while t76 != 0 {
								let j = t76.trailing_zeros() as usize;
								t76 &= t76 - 1;
								let t77 = i9d717b69ec7f538a(l, lid0, splat(u32::MAX), ((t74[16 + j] as u64) << 32 | t74[j] as u64) as usize as *const u8);
								t75[j] = if t77 { u32::MAX } else { 0 };
							}
							t72 = core::mem::transmute::<[u32; 16], R<1>>(t75);
						} else {
							t72 = i4b7806d9e7fd4f05(l, lid0, t60, x32);
						}
						let t78: R<1> = R([vandq_u32(t60[0], t72[0])]);
						{
							let t79 = x32 + splat64(332u64);
							let t80: [usize; 16] = core::array::from_fn(|j| t71[j].wrapping_add(332u64 as u64 as usize));
							let t81 = ldj_u32(|j| (t80[j] as *const u8) as *const u8);
							let t82: R<1> = R([vaddq_u32(x29[0], t81[0])]);
							x29 = R([vbslq_u32(t78[0], t82[0], x29[0])]);
						}
					}
					let t83 = x31;
					x31 = x31.wrapping_add(1u32);
				}
				x33 = 0u32;
				let mut t84 = live;
				loop {
					let t85: R<1>;
					let t86 = bits(&t84);
					if t86.count_ones() <= 2 {
						let mut t87 = [0u32; 16];
						let mut t88 = t86;
						while t88 != 0 {
							let j = t88.trailing_zeros() as usize;
							t88 &= t88 - 1;
							let t89 = i0b93bd43c346be7b(l, lid0, splat(u32::MAX), x14);
							t87[j] = t89;
						}
						t85 = core::mem::transmute::<[u32; 16], R<1>>(t87);
					} else {
						let t90 = i0b93bd43c346be7b(l, lid0, t84, x14);
						t85 = splat(t90);
					}
					let t91 = splat(x33);
					let t92: R<1> = R([vcltq_u32(t91[0], t85[0])]);
					t84 = R([vandq_u32(t84[0], t92[0])]);
					if !any(&t84) { break; }
					let t93: R<1>;
					let t94 = bits(&t84);
					if t94.count_ones() <= 2 {
						let mut t95 = [0u32; 16];
						let mut t96 = t94;
						while t96 != 0 {
							let j = t96.trailing_zeros() as usize;
							t96 &= t96 - 1;
							let t97 = i096e30986a79374c(l, lid0, splat(u32::MAX), x14, x33, 4u32);
							t95[j] = t97;
						}
						t93 = core::mem::transmute::<[u32; 16], R<1>>(t95);
					} else {
						let t98 = i096e30986a79374c(l, lid0, t84, x14, x33, 4u32);
						t93 = splat(t98);
					}
					x34 = t93;
					let t99 = splat(4294967295u32);
					let t100: R<1> = R([vcneq_u32(x34[0], t99[0])]);
					let t101: R<1> = R([vshlq_u32(x34[0], vdupq_n_s32(-3))]);
					let t102 = splat(x18);
					let t103: R<1> = R([vceqq_u32(t101[0], t102[0])]);
					let t104: R<1> = R([vandq_u32(t100[0], t103[0])]);
					let t105: R<1> = R([vandq_u32(t84[0], t104[0])]);
					let mut t106: R<1> = t104;
					if any(&t105) {
						let t107: R<1>;
						let t108 = bits(&t105);
						if t108.count_ones() <= 2 {
							let t109 = core::mem::transmute::<R<1>, [u32; 16]>(x34);
							let mut t110 = [0u32; 16];
							let mut t111 = t108;
							while t111 != 0 {
								let j = t111.trailing_zeros() as usize;
								t111 &= t111 - 1;
								let t112 = i793a484afe7d18bd(l, lid0, splat(u32::MAX), x14, t109[j]);
								t110[j] = if t112 { u32::MAX } else { 0 };
							}
							t107 = core::mem::transmute::<[u32; 16], R<1>>(t110);
						} else {
							let t113 = splat64(x14 as usize as u64);
							t107 = i34384edc517d1117(l, lid0, t105, t113, x34);
						}
						t106 = R([vbslq_u32(t105[0], t107[0], t106[0])]);
					}
					let t114: R<1> = R([vandq_u32(t84[0], t106[0])]);
					if any(&t114) {
						let t115: R<1>;
						let t116 = bits(&t114);
						if t116.count_ones() <= 2 {
							let mut t117 = [0u32; 16];
							let mut t118 = t116;
							while t118 != 0 {
								let j = t118.trailing_zeros() as usize;
								t118 &= t118 - 1;
								let t119 = i096e30986a79374c(l, lid0, splat(u32::MAX), x14, x33, 2u32);
								t117[j] = t119;
							}
							t115 = core::mem::transmute::<[u32; 16], R<1>>(t117);
						} else {
							let t120 = i096e30986a79374c(l, lid0, t114, x14, x33, 2u32);
							t115 = splat(t120);
						}
						let t121: R<1>;
						let t122 = bits(&t114);
						if t122.count_ones() <= 2 {
							let t123 = core::mem::transmute::<R<1>, [u32; 16]>(t115);
							let mut t124 = [0u32; 16];
							let mut t125 = t122;
							while t125 != 0 {
								let j = t125.trailing_zeros() as usize;
								t125 &= t125 - 1;
								let t126 = i79a67b89af92e6ed(l, lid0, splat(u32::MAX), arg0, t123[j]);
								t124[j] = t126;
							}
							t121 = core::mem::transmute::<[u32; 16], R<1>>(t124);
						} else {
							let t127 = splat64(arg0 as usize as u64);
							t121 = i36cda4196f0d0a2c(l, lid0, t114, t127, t115);
						}
						let t128: R<1> = R([vaddq_u32(x29[0], t121[0])]);
						x29 = R([vbslq_u32(t114[0], t128[0], x29[0])]);
					}
					let t129: R<1> = R([vandq_u32(t84[0], live[0])]);
					let t130 = x33;
					x33 = x33.wrapping_add(1u32);
				}
				let t131: R<1> = R([vandq_u32(live[0], x30[0])]);
				if any(&t131) {
					let t132 = splat(16u32);
					x35 = t132;
					let mut t133 = t131;
					loop {
						let t134 = bits(&t133);
						if t134.count_ones() <= 2 {
							let mut t135 = t134;
							while t135 != 0 {
								let j = t135.trailing_zeros() as usize;
								t135 &= t135 - 1;
								let t136 = core::mem::transmute::<R<1>, [u32; 16]>(x29);
								let mut x29_j: u32 = t136[j];
								let t137 = core::mem::transmute::<R<1>, [u32; 16]>(x35);
								let mut x35_j: u32 = t137[j];
								loop {
									if !(x35_j < 2u32.wrapping_mul(x29_j)) { break; }
									x35_j = x35_j.wrapping_mul(2u32);
								}
								let mut t138 = words1(x35);
								t138[j] = x35_j as u32;
								x35 = regs1(t138);
							}
							break;
						}
						let t139 = splat(2u32);
						let t140: R<1> = R([vmulq_u32(t139[0], x29[0])]);
						let t141: R<1> = R([vcltq_u32(x35[0], t140[0])]);
						t133 = R([vandq_u32(t133[0], t141[0])]);
						if !any(&t133) { break; }
						let t142: R<1> = R([vmulq_u32(x35[0], t139[0])]);
						x35 = R([vbslq_u32(t133[0], t142[0], x35[0])]);
					}
					x36 = t11;
					let t143: R<1>;
					let t144 = bits(&t131);
					if t144.count_ones() <= 2 {
						let t145 = core::mem::transmute::<R<1>, [u32; 16]>(x35);
						let mut t146 = [0u32; 16];
						let mut t147 = t144;
						while t147 != 0 {
							let j = t147.trailing_zeros() as usize;
							t147 &= t147 - 1;
							let t148 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t145[j]);
							t146[j] = t148;
						}
						t143 = core::mem::transmute::<[u32; 16], R<1>>(t146);
					} else {
						t143 = i6014be497089977a(l, lid0, t131, x35);
					}
					let t149 = splat(4u32);
					let t150: R<1> = R([vaddq_u32(t143[0], t149[0])]);
					let t151 = splat(160u32);
					x37 = R([vaddq_u32(t150[0], t151[0])]);
					let t152: R<1>;
					let t153 = bits(&t131);
					if t153.count_ones() <= 2 {
						let mut t154 = [0u32; 16];
						let mut t155 = t153;
						while t155 != 0 {
							let j = t155.trailing_zeros() as usize;
							t155 &= t155 - 1;
							let t156 = i85be1d29ea4fe8dc(l, lid0, splat(u32::MAX), x11);
							t154[j] = t156;
						}
						t152 = core::mem::transmute::<[u32; 16], R<1>>(t154);
					} else {
						let t157 = i85be1d29ea4fe8dc(l, lid0, t131, x11);
						t152 = splat(t157);
					}
					x38 = t152;
					x39 = 0u32;
					let mut t158 = t131;
					loop {
						let t159 = splat(x39);
						let t160: R<1> = R([vcltq_u32(t159[0], x38[0])]);
						t158 = R([vandq_u32(t158[0], t160[0])]);
						if !any(&t158) { break; }
						let mut t161 = Z1;
						let t162: R<1>;
						let t163 = bits(&t158);
						if t163.count_ones() <= 2 {
							let mut t164 = [0u32; 16];
							let mut t165 = t163;
							while t165 != 0 {
								let j = t165.trailing_zeros() as usize;
								t165 &= t165 - 1;
								let t166 = ie6fb055942485464(l, lid0, splat(u32::MAX), x11, x39);
								t164[j] = t166;
							}
							t162 = core::mem::transmute::<[u32; 16], R<1>>(t164);
						} else {
							let t167 = ie6fb055942485464(l, lid0, t158, x11, x39);
							t162 = splat(t167);
						}
						let t168: R<1>;
						let t169 = bits(&t158);
						if t169.count_ones() <= 2 {
							let t170 = core::mem::transmute::<R<1>, [u32; 16]>(t162);
							let mut t171 = [0u32; 16];
							let mut t172 = t169;
							while t172 != 0 {
								let j = t172.trailing_zeros() as usize;
								t172 &= t172 - 1;
								let t173 = iee1d838fefbc5380(l, lid0, splat(u32::MAX), x11, t170[j]);
								t171[j] = t173;
							}
							t168 = core::mem::transmute::<[u32; 16], R<1>>(t171);
						} else {
							let t174 = splat64(x11 as usize as u64);
							t168 = i3efa102eeb2d1d20(l, lid0, t158, t174, t162);
						}
						let t175 = splat(24u32);
						let t176: R<1> = R([vaddq_u32(t168[0], t175[0])]);
						let t177 = ix_on(t158, t176);
						x40 = ld_u32(x11 as *const u8, t177, 1);
						x41 = 1u32;
						let mut t178 = t158;
						loop {
							let t179 = splat(x41);
							let t180: R<1> = R([vcltq_u32(t179[0], x40[0])]);
							t178 = R([vandq_u32(t178[0], t180[0])]);
							if !any(&t178) { break; }
							let mut t181 = Z1;
							let t182: R<1>;
							let t183 = bits(&t178);
							if t183.count_ones() <= 2 {
								let mut t184 = [0u32; 16];
								let mut t185 = t183;
								while t185 != 0 {
									let j = t185.trailing_zeros() as usize;
									t185 &= t185 - 1;
									let t186 = i843e06db5bb76fd8(l, lid0, splat(u32::MAX), x11, x14, x18, x39, x41);
									t184[j] = vgetq_lane_u32::<0>(t186[0]);
								}
								t182 = core::mem::transmute::<[u32; 16], R<1>>(t184);
							} else {
								t182 = i843e06db5bb76fd8(l, lid0, t178, x11, x14, x18, x39, x41);
							}
							x42 = t182;
							let t187: R<1> = R([vceqq_u32(x42[0], t11[0])]);
							let t188: R<1> = R([vbicq_u32(t178[0], t187[0])]);
							let mut t189: R<1> = t187;
							if any(&t188) {
								let t190: R<1>;
								let t191 = bits(&t188);
								if t191.count_ones() <= 2 {
									let t192 = core::mem::transmute::<R<1>, [u32; 16]>(x42);
									let mut t193 = [0u32; 16];
									let mut t194 = t191;
									while t194 != 0 {
										let j = t194.trailing_zeros() as usize;
										t194 &= t194 - 1;
										let t195 = ide19aaa1b44e3899(l, lid0, splat(u32::MAX), x11, x14, x18, x39, x41, t192[j]);
										t193[j] = vgetq_lane_u32::<0>(t195[0]);
									}
									t190 = core::mem::transmute::<[u32; 16], R<1>>(t193);
								} else {
									t190 = i1c049b81585b8fb2(l, lid0, t188, x11, x14, x18, x39, x41, x42);
								}
								let t196: R<1> = R([vmvnq_u32(t190[0])]);
								t189 = R([vbslq_u32(t188[0], t196[0], t189[0])]);
							}
							let t197: R<1> = R([vandq_u32(t178[0], t189[0])]);
							if any(&t197) {
								t181 = R([vorrq_u32(t181[0], t197[0])]);
							}
							let t198: R<1> = R([vbicq_u32(vandq_u32(t178[0], live[0]), t181[0])]);
							if any(&t198) {
								let t199 = splat(1u32);
								let t200: R<1> = R([vsubq_u32(x42[0], t199[0])]);
								let t201 = splat(255u32);
								let t202: R<1> = R([vandq_u32(t200[0], t201[0])]);
								let t203 = splat(5u32);
								let t204: R<1> = R([vaddq_u32(t203[0], t202[0])]);
								let t205 = ix_on(t198, t204);
								let t206 = arg1 as *const u32;
								let mut t207 = Z1;
								let t208 = words1(t205);
								t207 = ldj_u32(|j| t206.add(t208[j] as usize) as *const u8);
								let t209: R<2>;
								let t210 = bits(&t198);
								if t210.count_ones() <= 2 {
									let t211 = core::mem::transmute::<R<1>, [u32; 16]>(t207);
									let mut t212 = [0u32; 32];
									let mut t213 = t210;
									while t213 != 0 {
										let j = t213.trailing_zeros() as usize;
										t213 &= t213 - 1;
										let t214 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t211[j]);
										let t215: u64 = t214 as usize as u64;
										t212[j] = t215 as u32;
										t212[16 + j] = (t215 >> 32) as u32;
									}
									t209 = core::mem::transmute::<[u32; 32], R<2>>(t212);
								} else {
									let t216 = splat64(arg0 as usize as u64);
									t209 = i24e21c856eda1733(l, lid0, t198, t216, t207);
								}
								x43 = t209;
								let t217 = addrs_w(x43, t198);
								let t218: R<1>;
								let t219 = bits(&t198);
								if t219.count_ones() <= 2 {
									let t220 = core::mem::transmute::<R<2>, [u32; 32]>(x43);
									let mut t221 = [0u32; 16];
									let mut t222 = t219;
									while t222 != 0 {
										let j = t222.trailing_zeros() as usize;
										t222 &= t222 - 1;
										let t223 = i9d717b69ec7f538a(l, lid0, splat(u32::MAX), ((t220[16 + j] as u64) << 32 | t220[j] as u64) as usize as *const u8);
										t221[j] = if t223 { u32::MAX } else { 0 };
									}
									t218 = core::mem::transmute::<[u32; 16], R<1>>(t221);
								} else {
									t218 = i4b7806d9e7fd4f05(l, lid0, t198, x43);
								}
								let mut t224 = Z1;
								let t225: R<1> = R([vandq_u32(t198[0], t218[0])]);
								let t226: R<1> = R([vbicq_u32(t198[0], t218[0])]);
								{
									let t227 = x43 + splat64(332u64);
									let t228: [usize; 16] = core::array::from_fn(|j| t217[j].wrapping_add(332u64 as u64 as usize));
									let t229 = ldj_u32(|j| (t228[j] as *const u8) as *const u8);
									t224 = R([vbslq_u32(t225[0], t229[0], t224[0])]);
								}
								{
									t224 = R([vbslq_u32(t226[0], t11[0], t224[0])]);
								}
								x44 = t224;
								x45 = t132;
								let mut t230 = t198;
								loop {
									let t231 = bits(&t230);
									if t231.count_ones() <= 2 {
										let mut t232 = t231;
										while t232 != 0 {
											let j = t232.trailing_zeros() as usize;
											t232 &= t232 - 1;
											let t233 = core::mem::transmute::<R<1>, [u32; 16]>(x44);
											let mut x44_j: u32 = t233[j];
											let t234 = core::mem::transmute::<R<1>, [u32; 16]>(x45);
											let mut x45_j: u32 = t234[j];
											loop {
												if !(x45_j < 2u32.wrapping_mul(x44_j)) { break; }
												x45_j = x45_j.wrapping_mul(2u32);
											}
											let mut t235 = words1(x45);
											t235[j] = x45_j as u32;
											x45 = regs1(t235);
										}
										break;
									}
									let t236 = splat(2u32);
									let t237: R<1> = R([vmulq_u32(t236[0], x44[0])]);
									let t238: R<1> = R([vcltq_u32(x45[0], t237[0])]);
									t230 = R([vandq_u32(t230[0], t238[0])]);
									if !any(&t230) { break; }
									let t239: R<1> = R([vmulq_u32(x45[0], t236[0])]);
									x45 = R([vbslq_u32(t230[0], t239[0], x45[0])]);
								}
								let t240 = x36;
								x36 = R([vsubq_u32(x36[0], t198[0])]);
								let t241: R<1> = R([vaddq_u32(x45[0], x44[0])]);
								let t242: R<1> = R([vmulq_u32(t149[0], t241[0])]);
								let t243: R<1> = R([vaddq_u32(x37[0], t242[0])]);
								x37 = R([vbslq_u32(t198[0], t243[0], x37[0])]);
							}
							let t244: R<1> = R([vandq_u32(t178[0], live[0])]);
							let t245 = x41;
							x41 = x41.wrapping_add(1u32);
						}
						let t246: R<1> = R([vandq_u32(t158[0], live[0])]);
						let t247 = x39;
						x39 = x39.wrapping_add(1u32);
					}
					let t248 = splat(8u32);
					let t249: R<1> = R([vcgtq_u32(x36[0], t248[0])]);
					let t250: R<1> = R([vandq_u32(t131[0], t249[0])]);
					if any(&t250) {
						i8dc886d8eb193ee0(l, lid0, t250, x28, arg5, 5u32);
						live = R([vbicq_u32(live[0], t250[0])]);
					}
					let t251: R<1> = R([vandq_u32(t131[0], live[0])]);
					if any(&t251) {
						let t252 = cat_w(lo(x37), Z1);
						let t253 = i33e515bd44c9eac0(l, lid0, t251, arg5, 15u32, t252);
						let t254: R<1> = R([vmvnq_u32(t253[0])]);
						let t255: R<1> = R([vandq_u32(t251[0], t254[0])]);
						{
							live = R([vbicq_u32(live[0], t255[0])]);
						}
						let t256: R<1> = R([vandq_u32(t251[0], live[0])]);
						if any(&t256) {
							let t257: R<2>;
							let t258 = bits(&t256);
							if t258.count_ones() <= 2 {
								let mut t259 = [0u32; 32];
								let mut t260 = t258;
								while t260 != 0 {
									let j = t260.trailing_zeros() as usize;
									t260 &= t260 - 1;
									let t261 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									let t262: u64 = t261 as usize as u64;
									t259[j] = t262 as u32;
									t259[16 + j] = (t262 >> 32) as u32;
								}
								t257 = core::mem::transmute::<[u32; 32], R<2>>(t259);
							} else {
								let t263 = i23fa898e87babca6(l, lid0, t256, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
								t257 = splat64(t263 as usize as u64);
							}
							x46 = t257;
							let t264 = addrs_w(x46, t256);
							x47 = 0u32;
							let mut t265 = t256;
							loop {
								let t266 = splat(x47);
								let t267: R<1> = R([vcltq_u32(t266[0], x35[0])]);
								t265 = R([vandq_u32(t265[0], t267[0])]);
								if !any(&t265) { break; }
								let t268 = x46 + splat64(328u32.wrapping_add(4u32.wrapping_mul(x47)) as u64);
								let t269: [usize; 16] = core::array::from_fn(|j| t264[j].wrapping_add((328u32.wrapping_add(4u32.wrapping_mul(x47)) as u64) as u64 as usize));
								sta_u32(t268, t265, t11);
								let t270: R<1> = R([vandq_u32(t265[0], live[0])]);
								let t271 = x47;
								x47 = x47.wrapping_add(1u32);
							}
							let t272 = x46 + splat64(320u64);
							let t273: [usize; 16] = core::array::from_fn(|j| t264[j].wrapping_add(320u64 as u64 as usize));
							sta_u32(t272, t256, x35);
							let t274: R<1>;
							let t275 = bits(&t256);
							if t275.count_ones() <= 2 {
								let t276 = core::mem::transmute::<R<1>, [u32; 16]>(x35);
								let mut t277 = [0u32; 16];
								let mut t278 = t275;
								while t278 != 0 {
									let j = t278.trailing_zeros() as usize;
									t278 &= t278 - 1;
									let t279 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t276[j]);
									t277[j] = t279;
								}
								t274 = core::mem::transmute::<[u32; 16], R<1>>(t277);
							} else {
								t274 = i6014be497089977a(l, lid0, t256, x35);
							}
							let t280: R<1> = R([t274[0]]);
							let t281 = x46 + cat_w(t280, Z1);
							sta_u32(t281, t256, x36);
							x48 = t11;
							let t282: R<1>;
							let t283 = bits(&t256);
							if t283.count_ones() <= 2 {
								let t284 = core::mem::transmute::<R<1>, [u32; 16]>(x35);
								let mut t285 = [0u32; 16];
								let mut t286 = t283;
								while t286 != 0 {
									let j = t286.trailing_zeros() as usize;
									t286 &= t286 - 1;
									let t287 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t284[j]);
									t285[j] = t287;
								}
								t282 = core::mem::transmute::<[u32; 16], R<1>>(t285);
							} else {
								t282 = i6014be497089977a(l, lid0, t256, x35);
							}
							let t288: R<1> = R([vaddq_u32(t282[0], t149[0])]);
							x49 = R([vaddq_u32(t288[0], t151[0])]);
							x50 = 0u32;
							let mut t289 = t256;
							loop {
								let t290 = splat(x50);
								let t291: R<1> = R([vcltq_u32(t290[0], x38[0])]);
								t289 = R([vandq_u32(t289[0], t291[0])]);
								if !any(&t289) { break; }
								let mut t292 = Z1;
								let t293: R<1>;
								let t294 = bits(&t289);
								if t294.count_ones() <= 2 {
									let mut t295 = [0u32; 16];
									let mut t296 = t294;
									while t296 != 0 {
										let j = t296.trailing_zeros() as usize;
										t296 &= t296 - 1;
										let t297 = ie6fb055942485464(l, lid0, splat(u32::MAX), x11, x50);
										t295[j] = t297;
									}
									t293 = core::mem::transmute::<[u32; 16], R<1>>(t295);
								} else {
									let t298 = ie6fb055942485464(l, lid0, t289, x11, x50);
									t293 = splat(t298);
								}
								let t299: R<1>;
								let t300 = bits(&t289);
								if t300.count_ones() <= 2 {
									let t301 = core::mem::transmute::<R<1>, [u32; 16]>(t293);
									let mut t302 = [0u32; 16];
									let mut t303 = t300;
									while t303 != 0 {
										let j = t303.trailing_zeros() as usize;
										t303 &= t303 - 1;
										let t304 = iee1d838fefbc5380(l, lid0, splat(u32::MAX), x11, t301[j]);
										t302[j] = t304;
									}
									t299 = core::mem::transmute::<[u32; 16], R<1>>(t302);
								} else {
									let t305 = splat64(x11 as usize as u64);
									t299 = i3efa102eeb2d1d20(l, lid0, t289, t305, t293);
								}
								let t306 = splat(24u32);
								let t307: R<1> = R([vaddq_u32(t299[0], t306[0])]);
								let t308 = ix_on(t289, t307);
								x51 = ld_u32(x11 as *const u8, t308, 1);
								x52 = 1u32;
								let mut t309 = t289;
								loop {
									let t310 = splat(x52);
									let t311: R<1> = R([vcltq_u32(t310[0], x51[0])]);
									t309 = R([vandq_u32(t309[0], t311[0])]);
									if !any(&t309) { break; }
									let mut t312 = Z1;
									let t313: R<1>;
									let t314 = bits(&t309);
									if t314.count_ones() <= 2 {
										let mut t315 = [0u32; 16];
										let mut t316 = t314;
										while t316 != 0 {
											let j = t316.trailing_zeros() as usize;
											t316 &= t316 - 1;
											let t317 = i843e06db5bb76fd8(l, lid0, splat(u32::MAX), x11, x14, x18, x50, x52);
											t315[j] = vgetq_lane_u32::<0>(t317[0]);
										}
										t313 = core::mem::transmute::<[u32; 16], R<1>>(t315);
									} else {
										t313 = i843e06db5bb76fd8(l, lid0, t309, x11, x14, x18, x50, x52);
									}
									x53 = t313;
									let t318: R<1> = R([vceqq_u32(x53[0], t11[0])]);
									let t319: R<1> = R([vbicq_u32(t309[0], t318[0])]);
									let mut t320: R<1> = t318;
									if any(&t319) {
										let t321: R<1>;
										let t322 = bits(&t319);
										if t322.count_ones() <= 2 {
											let t323 = core::mem::transmute::<R<1>, [u32; 16]>(x53);
											let mut t324 = [0u32; 16];
											let mut t325 = t322;
											while t325 != 0 {
												let j = t325.trailing_zeros() as usize;
												t325 &= t325 - 1;
												let t326 = ide19aaa1b44e3899(l, lid0, splat(u32::MAX), x11, x14, x18, x50, x52, t323[j]);
												t324[j] = vgetq_lane_u32::<0>(t326[0]);
											}
											t321 = core::mem::transmute::<[u32; 16], R<1>>(t324);
										} else {
											t321 = i1c049b81585b8fb2(l, lid0, t319, x11, x14, x18, x50, x52, x53);
										}
										let t327: R<1> = R([vmvnq_u32(t321[0])]);
										t320 = R([vbslq_u32(t319[0], t327[0], t320[0])]);
									}
									let t328: R<1> = R([vandq_u32(t309[0], t320[0])]);
									if any(&t328) {
										t312 = R([vorrq_u32(t312[0], t328[0])]);
									}
									let t329: R<1> = R([vbicq_u32(vandq_u32(t309[0], live[0]), t312[0])]);
									if any(&t329) {
										let t330 = splat(1u32);
										let t331: R<1> = R([vsubq_u32(x53[0], t330[0])]);
										let t332 = splat(255u32);
										x54 = R([vandq_u32(t331[0], t332[0])]);
										let t333: R<1>;
										let t334 = bits(&t329);
										if t334.count_ones() <= 2 {
											let t335 = core::mem::transmute::<R<1>, [u32; 16]>(x35);
											let mut t336 = [0u32; 16];
											let mut t337 = t334;
											while t337 != 0 {
												let j = t337.trailing_zeros() as usize;
												t337 &= t337 - 1;
												let t338 = i0bd1cdfa0cb3bdb2(l, lid0, splat(u32::MAX), t335[j]);
												t336[j] = t338;
											}
											t333 = core::mem::transmute::<[u32; 16], R<1>>(t336);
										} else {
											t333 = i6014be497089977a(l, lid0, t329, x35);
										}
										let t339: R<1> = R([vaddq_u32(t333[0], t149[0])]);
										let t340 = splat(20u32);
										let t341: R<1> = R([vmulq_u32(t340[0], x48[0])]);
										x55 = R([vaddq_u32(t339[0], t341[0])]);
										let t342 = splat(5u32);
										let t343: R<1> = R([vaddq_u32(t342[0], x54[0])]);
										let t344 = ix_on(t329, t343);
										let t345 = arg1 as *const u32;
										let mut t346 = Z1;
										let t347 = words1(t344);
										t346 = ldj_u32(|j| t345.add(t347[j] as usize) as *const u8);
										let t348: R<2>;
										let t349 = bits(&t329);
										if t349.count_ones() <= 2 {
											let t350 = core::mem::transmute::<R<1>, [u32; 16]>(t346);
											let mut t351 = [0u32; 32];
											let mut t352 = t349;
											while t352 != 0 {
												let j = t352.trailing_zeros() as usize;
												t352 &= t352 - 1;
												let t353 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t350[j]);
												let t354: u64 = t353 as usize as u64;
												t351[j] = t354 as u32;
												t351[16 + j] = (t354 >> 32) as u32;
											}
											t348 = core::mem::transmute::<[u32; 32], R<2>>(t351);
										} else {
											let t355 = splat64(arg0 as usize as u64);
											t348 = i24e21c856eda1733(l, lid0, t329, t355, t346);
										}
										x56 = t348;
										let t356 = addrs_w(x56, t329);
										let t357: R<1>;
										let t358 = bits(&t329);
										if t358.count_ones() <= 2 {
											let t359 = core::mem::transmute::<R<2>, [u32; 32]>(x56);
											let mut t360 = [0u32; 16];
											let mut t361 = t358;
											while t361 != 0 {
												let j = t361.trailing_zeros() as usize;
												t361 &= t361 - 1;
												let t362 = i9d717b69ec7f538a(l, lid0, splat(u32::MAX), ((t359[16 + j] as u64) << 32 | t359[j] as u64) as usize as *const u8);
												t360[j] = if t362 { u32::MAX } else { 0 };
											}
											t357 = core::mem::transmute::<[u32; 16], R<1>>(t360);
										} else {
											t357 = i4b7806d9e7fd4f05(l, lid0, t329, x56);
										}
										let mut t363 = Z1;
										let t364: R<1> = R([vandq_u32(t329[0], t357[0])]);
										let t365: R<1> = R([vbicq_u32(t329[0], t357[0])]);
										{
											let t366 = x56 + splat64(332u64);
											let t367: [usize; 16] = core::array::from_fn(|j| t356[j].wrapping_add(332u64 as u64 as usize));
											let t368 = ldj_u32(|j| (t367[j] as *const u8) as *const u8);
											t363 = R([vbslq_u32(t364[0], t368[0], t363[0])]);
										}
										{
											t363 = R([vbslq_u32(t365[0], t11[0], t363[0])]);
										}
										x57 = t363;
										x58 = t132;
										let mut t369 = t329;
										loop {
											let t370 = bits(&t369);
											if t370.count_ones() <= 2 {
												let mut t371 = t370;
												while t371 != 0 {
													let j = t371.trailing_zeros() as usize;
													t371 &= t371 - 1;
													let t372 = core::mem::transmute::<R<1>, [u32; 16]>(x57);
													let mut x57_j: u32 = t372[j];
													let t373 = core::mem::transmute::<R<1>, [u32; 16]>(x58);
													let mut x58_j: u32 = t373[j];
													loop {
														if !(x58_j < 2u32.wrapping_mul(x57_j)) { break; }
														x58_j = x58_j.wrapping_mul(2u32);
													}
													let mut t374 = words1(x58);
													t374[j] = x58_j as u32;
													x58 = regs1(t374);
												}
												break;
											}
											let t375 = splat(2u32);
											let t376: R<1> = R([vmulq_u32(t375[0], x57[0])]);
											let t377: R<1> = R([vcltq_u32(x58[0], t376[0])]);
											t369 = R([vandq_u32(t369[0], t377[0])]);
											if !any(&t369) { break; }
											let t378: R<1> = R([vmulq_u32(x58[0], t375[0])]);
											x58 = R([vbslq_u32(t369[0], t378[0], x58[0])]);
										}
										let t379: R<1> = R([vaddq_u32(x55[0], t11[0])]);
										let t380: R<1> = R([t379[0]]);
										let t381 = x46 + cat_w(t380, Z1);
										sta_u32(t381, t329, x54);
										let t382: R<1> = R([vsubq_u32(x53[0], t330[0])]);
										let t383: R<1> = R([vshlq_u32(t382[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
										let t384: R<1> = R([vaddq_u32(x55[0], t149[0])]);
										let t385: R<1> = R([t384[0]]);
										let t386 = x46 + cat_w(t385, Z1);
										sta_u32(t386, t329, t383);
										let t387: R<1> = R([vaddq_u32(x55[0], t248[0])]);
										let t388: R<1> = R([t387[0]]);
										let t389 = x46 + cat_w(t388, Z1);
										sta_u32(t389, t329, x58);
										let t390 = splat(12u32);
										let t391: R<1> = R([vaddq_u32(x55[0], t390[0])]);
										let t392: R<1> = R([t391[0]]);
										let t393 = x46 + cat_w(t392, Z1);
										sta_u32(t393, t329, x49);
										let t394: R<1> = R([vmulq_u32(t149[0], x58[0])]);
										let t395: R<1> = R([vaddq_u32(x49[0], t394[0])]);
										let t396: R<1> = R([vaddq_u32(x55[0], t132[0])]);
										let t397: R<1> = R([t396[0]]);
										let t398 = x46 + cat_w(t397, Z1);
										sta_u32(t398, t329, t395);
										x59 = 0u32;
										let mut t399 = t329;
										loop {
											let t400 = splat(x59);
											let t401: R<1> = R([vcltq_u32(t400[0], x58[0])]);
											t399 = R([vandq_u32(t399[0], t401[0])]);
											if !any(&t399) { break; }
											let t402 = splat(4u32.wrapping_mul(x59));
											let t403: R<1> = R([vaddq_u32(x49[0], t402[0])]);
											let t404: R<1> = R([t403[0]]);
											let t405 = x46 + cat_w(t404, Z1);
											sta_u32(t405, t399, t11);
											let t406: R<1> = R([vandq_u32(t399[0], live[0])]);
											let t407 = x59;
											x59 = x59.wrapping_add(1u32);
										}
										let t408: R<1> = R([vaddq_u32(x58[0], x57[0])]);
										let t409: R<1> = R([vmulq_u32(t149[0], t408[0])]);
										let t410: R<1> = R([vaddq_u32(x49[0], t409[0])]);
										x49 = R([vbslq_u32(t329[0], t410[0], x49[0])]);
										let t411 = x48;
										x48 = R([vsubq_u32(x48[0], t329[0])]);
									}
									let t412: R<1> = R([vandq_u32(t309[0], live[0])]);
									let t413 = x52;
									x52 = x52.wrapping_add(1u32);
								}
								let t414: R<1> = R([vandq_u32(t289[0], live[0])]);
								let t415 = x50;
								x50 = x50.wrapping_add(1u32);
							}
							let t416 = bits(&t256);
							if t416 != 0 {
							    let j = 31 - t416.leading_zeros() as usize;
							    (x28.wrapping_add(360usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x35)[j]);
							}
						}
					}
				}
			}
			if any(&live) {
				x60 = 0u32;
				let mut t417 = live;
				loop {
					let t418 = splat(if x60 < 8u32 { u32::MAX } else { 0 });
					t417 = R([vandq_u32(t417[0], t418[0])]);
					if !any(&t417) { break; }
					let mut t419 = Z1;
					x61 = t11;
					x62 = 0u32;
					loop {
						if !(x62 < x20) { break; }
						x63 = iff026c837b9cce49(l, lid0, t417, arg0, x11, x12, x13, x14, t15.as_ptr(), x15, x16, x62, x17, x18);
						let t420 = splat(4294967295u32);
						let t421: R<1> = R([vcneq_u32(x63[0], t420[0])]);
						let t422: R<1> = R([vandq_u32(t417[0], t421[0])]);
						let mut t423: R<1> = t421;
						if any(&t422) {
							let t424: R<1>;
							let t425 = bits(&t422);
							if t425.count_ones() <= 2 {
								let mut t426 = [0u32; 16];
								let mut t427 = t425;
								while t427 != 0 {
									let j = t427.trailing_zeros() as usize;
									t427 &= t427 - 1;
									let t428 = ia977ca34b0a15ae3(l, lid0, splat(u32::MAX), x11, x14, x15, x62, x17);
									t426[j] = vgetq_lane_u32::<0>(t428[0]);
								}
								t424 = core::mem::transmute::<[u32; 16], R<1>>(t426);
							} else {
								t424 = ia977ca34b0a15ae3(l, lid0, t422, x11, x14, x15, x62, x17);
							}
							let t429 = splat(x60);
							let t430: R<1> = R([vceqq_u32(t424[0], t429[0])]);
							t423 = R([vbslq_u32(t422[0], t430[0], t423[0])]);
						}
						let t431: R<1> = R([vandq_u32(t417[0], t423[0])]);
						if any(&t431) {
							let t432: R<1>;
							let t433 = bits(&t431);
							if t433.count_ones() <= 2 {
								let t434 = core::mem::transmute::<R<1>, [u32; 16]>(x63);
								let mut t435 = [0u32; 16];
								let mut t436 = t433;
								while t436 != 0 {
									let j = t436.trailing_zeros() as usize;
									t436 &= t436 - 1;
									let t437 = i99d65954ff583573(l, lid0, splat(u32::MAX), x16, t434[j]);
									t435[j] = t437;
								}
								t432 = core::mem::transmute::<[u32; 16], R<1>>(t435);
							} else {
								t432 = i13a2fef9f00fbee4(l, lid0, t431, x16, x63);
							}
							let t438: R<1> = R([vaddq_u32(x61[0], t432[0])]);
							x61 = R([vbslq_u32(t431[0], t438[0], x61[0])]);
						}
						let t439 = x62;
						x62 = x62.wrapping_add(1u32);
					}
					let t440: R<1> = R([vceqq_u32(x61[0], t11[0])]);
					let t441: R<1> = R([vandq_u32(t417[0], t440[0])]);
					if any(&t441) {
						t419 = R([vorrq_u32(t419[0], t441[0])]);
					}
					let t442: R<1> = R([vbicq_u32(vandq_u32(t417[0], live[0]), t419[0])]);
					if any(&t442) {
						let t443: R<2>;
						let t444 = bits(&t442);
						if t444.count_ones() <= 2 {
							let mut t445 = [0u32; 32];
							let mut t446 = t444;
							while t446 != 0 {
								let j = t446.trailing_zeros() as usize;
								t446 &= t446 - 1;
								let t447: u32 = (arg1.wrapping_add((5u32.wrapping_add(x60) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t448 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t447);
								let t449: u64 = t448 as usize as u64;
								t445[j] = t449 as u32;
								t445[16 + j] = (t449 >> 32) as u32;
							}
							t443 = core::mem::transmute::<[u32; 32], R<2>>(t445);
						} else {
							let t450: u32 = (arg1.wrapping_add((5u32.wrapping_add(x60) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t451 = i23fa898e87babca6(l, lid0, t442, arg0, t450);
							t443 = splat64(t451 as usize as u64);
						}
						x64 = i5867f467bf142651(l, lid0, t442, t443, x61);
						let t452 = splat(4294967295u32);
						let t453: R<1> = R([vceqq_u32(x64[0], t452[0])]);
						let mut t454 = Z1;
						let t455: R<1> = R([vandq_u32(t442[0], t453[0])]);
						let t456: R<1> = R([vbicq_u32(t442[0], t453[0])]);
						{
							let t457 = splat(268435455u32);
							t454 = R([vbslq_u32(t455[0], t457[0], t454[0])]);
						}
						{
							t454 = R([vbslq_u32(t456[0], x64[0], t454[0])]);
						}
						x65 = t454;
						x66 = 0u32;
						let mut t458 = t442;
						loop {
							let t459 = splat(if x66 < x20 { u32::MAX } else { 0 });
							t458 = R([vandq_u32(t458[0], t459[0])]);
							if !any(&t458) { break; }
							let mut t460 = Z1;
							x67 = iff026c837b9cce49(l, lid0, t458, arg0, x11, x12, x13, x14, t15.as_ptr(), x15, x16, x66, x17, x18);
							let t461: R<1> = R([vceqq_u32(x67[0], t452[0])]);
							let t462: R<1> = R([vbicq_u32(t458[0], t461[0])]);
							let mut t463: R<1> = t461;
							if any(&t462) {
								let t464: R<1>;
								let t465 = bits(&t462);
								if t465.count_ones() <= 2 {
									let mut t466 = [0u32; 16];
									let mut t467 = t465;
									while t467 != 0 {
										let j = t467.trailing_zeros() as usize;
										t467 &= t467 - 1;
										let t468 = ia977ca34b0a15ae3(l, lid0, splat(u32::MAX), x11, x14, x15, x66, x17);
										t466[j] = vgetq_lane_u32::<0>(t468[0]);
									}
									t464 = core::mem::transmute::<[u32; 16], R<1>>(t466);
								} else {
									t464 = ia977ca34b0a15ae3(l, lid0, t462, x11, x14, x15, x66, x17);
								}
								let t469 = splat(x60);
								let t470: R<1> = R([vcneq_u32(t464[0], t469[0])]);
								t463 = R([vbslq_u32(t462[0], t470[0], t463[0])]);
							}
							let t471: R<1> = R([vbicq_u32(t458[0], t463[0])]);
							let mut t472: R<1> = t463;
							if any(&t471) {
								let t473: R<1>;
								let t474 = bits(&t471);
								if t474.count_ones() <= 2 {
									let t475 = core::mem::transmute::<R<1>, [u32; 16]>(x67);
									let mut t476 = [0u32; 16];
									let mut t477 = t474;
									while t477 != 0 {
										let j = t477.trailing_zeros() as usize;
										t477 &= t477 - 1;
										let t478 = i99d65954ff583573(l, lid0, splat(u32::MAX), x16, t475[j]);
										t476[j] = t478;
									}
									t473 = core::mem::transmute::<[u32; 16], R<1>>(t476);
								} else {
									t473 = i13a2fef9f00fbee4(l, lid0, t471, x16, x67);
								}
								let t479: R<1> = R([vceqq_u32(t473[0], t11[0])]);
								t472 = R([vbslq_u32(t471[0], t479[0], t472[0])]);
							}
							let t480: R<1> = R([vandq_u32(t458[0], t472[0])]);
							if any(&t480) {
								t460 = R([vorrq_u32(t460[0], t480[0])]);
							}
							let t481: R<1> = R([vbicq_u32(vandq_u32(t458[0], live[0]), t460[0])]);
							if any(&t481) {
								let t482 = splat(4u32);
								let t483: R<1> = R([vmulq_u32(t482[0], x67[0])]);
								let t484 = splat(3u32);
								let t485: R<1> = R([vaddq_u32(t483[0], t484[0])]);
								let t486: R<1> = R([vmulq_u32(t482[0], t485[0])]);
								let t487 = splat(384u32);
								let t488: R<1> = R([vaddq_u32(t487[0], t486[0])]);
								let t489 = words1(t488);
								stj_u32(t481, x65, |j| (x16 as *mut u8).add(t489[j] as usize * 1));
								let t490 = splat(268435455u32);
								let t491: R<1> = R([vcneq_u32(x65[0], t490[0])]);
								let t492: R<1> = R([vandq_u32(t481[0], t491[0])]);
								if any(&t492) {
									let t493: R<1>;
									let t494 = bits(&t492);
									if t494.count_ones() <= 2 {
										let t495 = core::mem::transmute::<R<1>, [u32; 16]>(x67);
										let mut t496 = [0u32; 16];
										let mut t497 = t494;
										while t497 != 0 {
											let j = t497.trailing_zeros() as usize;
											t497 &= t497 - 1;
											let t498 = i99d65954ff583573(l, lid0, splat(u32::MAX), x16, t495[j]);
											t496[j] = t498;
										}
										t493 = core::mem::transmute::<[u32; 16], R<1>>(t496);
									} else {
										t493 = i13a2fef9f00fbee4(l, lid0, t492, x16, x67);
									}
									let t499: R<1> = R([vaddq_u32(x65[0], t493[0])]);
									x65 = R([vbslq_u32(t492[0], t499[0], x65[0])]);
									let t500: R<1>;
									let t501 = bits(&t492);
									if t501.count_ones() <= 2 {
										let t502 = core::mem::transmute::<R<1>, [u32; 16]>(x67);
										let mut t503 = [0u32; 16];
										let mut t504 = t501;
										while t504 != 0 {
											let j = t504.trailing_zeros() as usize;
											t504 &= t504 - 1;
											let t505 = i99d65954ff583573(l, lid0, splat(u32::MAX), x16, t502[j]);
											t503[j] = t505;
										}
										t500 = core::mem::transmute::<[u32; 16], R<1>>(t503);
									} else {
										t500 = i13a2fef9f00fbee4(l, lid0, t492, x16, x67);
									}
									let t506: R<1> = R([t500[0]]);
									let t507 = x23 + cat_w(t506, Z1);
									x23 = R(core::array::from_fn(|r| vbslq_u32(t492[0], t507[r], x23[r])));
								}
							}
							let t508: R<1> = R([vandq_u32(t458[0], live[0])]);
							let t509 = x66;
							x66 = x66.wrapping_add(1u32);
						}
					}
					let t510: R<1> = R([vandq_u32(t417[0], live[0])]);
					let t511 = x60;
					x60 = x60.wrapping_add(1u32);
				}
				x68 = 0u32;
				let mut t512 = live;
				loop {
					let t513 = splat(if x68 < x20 { u32::MAX } else { 0 });
					t512 = R([vandq_u32(t512[0], t513[0])]);
					if !any(&t512) { break; }
					let mut t514 = Z1;
					let t515: R<1>;
					let t516 = bits(&t512);
					if t516.count_ones() <= 2 {
						let mut t517 = [0u32; 16];
						let mut t518 = t516;
						while t518 != 0 {
							let j = t518.trailing_zeros() as usize;
							t518 &= t518 - 1;
							let t519 = i1fd082d6bd7e271c(l, lid0, splat(u32::MAX), x11, x14, x15, x68, x17, x18);
							t517[j] = vgetq_lane_u32::<0>(t519[0]);
						}
						t515 = core::mem::transmute::<[u32; 16], R<1>>(t517);
					} else {
						t515 = i1fd082d6bd7e271c(l, lid0, t512, x11, x14, x15, x68, x17, x18);
					}
					let t520 = splat(4294967295u32);
					let t521: R<1> = R([vcneq_u32(t515[0], t520[0])]);
					let t522: R<1> = R([vandq_u32(t512[0], t521[0])]);
					let mut t523: R<1> = t521;
					if any(&t522) {
						let t524: R<1>;
						let t525 = bits(&t522);
						if t525.count_ones() <= 2 {
							let mut t526 = [0u32; 16];
							let mut t527 = t525;
							while t527 != 0 {
								let j = t527.trailing_zeros() as usize;
								t527 &= t527 - 1;
								let t528 = i50e9d17a658261fd(l, lid0, splat(u32::MAX), x11, x14, x15, x68, x17);
								t526[j] = vgetq_lane_u32::<0>(t528[0]);
							}
							t524 = core::mem::transmute::<[u32; 16], R<1>>(t526);
						} else {
							t524 = i50e9d17a658261fd(l, lid0, t522, x11, x14, x15, x68, x17);
						}
						t523 = R([vbslq_u32(t522[0], t524[0], t523[0])]);
					}
					let t529: R<1> = R([vandq_u32(t512[0], t523[0])]);
					{
						let t530 = splat(1610612736u32);
						let t531: R<1> = R([vorrq_u32(t530[0], x27[0])]);
						let t532: R<1>;
						let t533 = bits(&t529);
						if t533.count_ones() <= 2 {
							let mut t534 = [0u32; 16];
							let mut t535 = t533;
							while t535 != 0 {
								let j = t535.trailing_zeros() as usize;
								t535 &= t535 - 1;
								let t536 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x15, x68, 3u32);
								t534[j] = t536;
							}
							t532 = core::mem::transmute::<[u32; 16], R<1>>(t534);
						} else {
							let t537 = ida1ddee9d697f8f3(l, lid0, t529, x15, x68, 3u32);
							t532 = splat(t537);
						}
						let t538 = words1(t532);
						stj_u32(t529, t531, |j| (x15 as *mut u8).add(t538[j] as usize * 1));
						let t539 = x27;
						x27 = R([vsubq_u32(x27[0], t529[0])]);
					}
					let t540 = splat(x68);
					let t541 = t15.as_ptr();
					x70 = i6d7b676cf1cbc261(l, lid0, t512, arg0, x11, x12, x13, x14, t541, x15, x16, t540, x17, x18, &mut x69);
					let t542: R<1> = R([vceqq_u32(x70[0], t520[0])]);
					let t543: R<1> = R([vandq_u32(t512[0], t542[0])]);
					if any(&t543) {
						t514 = R([vorrq_u32(t514[0], t543[0])]);
					}
					let t544: R<1> = R([vbicq_u32(vandq_u32(t512[0], live[0]), t514[0])]);
					if any(&t544) {
						let t545: R<1>;
						let t546 = bits(&t544);
						if t546.count_ones() <= 2 {
							let t547 = core::mem::transmute::<R<1>, [u32; 16]>(x70);
							let mut t548 = [0u32; 16];
							let mut t549 = t546;
							while t549 != 0 {
								let j = t549.trailing_zeros() as usize;
								t549 &= t549 - 1;
								let t550 = i0e792f2cc39c296f(l, lid0, splat(u32::MAX), x16, t547[j]);
								t548[j] = t550;
							}
							t545 = core::mem::transmute::<[u32; 16], R<1>>(t548);
						} else {
							t545 = i2566268ce603d243(l, lid0, t544, x16, x70);
						}
						let t551 = splat(9u32);
						let t552: R<1> = R([vaddq_u32(x69[1][0], t551[0])]);
						let t553 = splat(8u32);
						let t554: R<1> = R([vmulq_u32(t553[0], t552[0])]);
						let t555: R<1> = R([vaddq_u32(t545[0], t554[0])]);
						let t556 = splat64(268435455i64 as u64);
						let t557 = words1(t555);
						stj_u64(t544, t556, |j| (x16 as *mut u8).add(t557[j] as usize * 1));
						let t558: R<1>;
						let t559 = bits(&t544);
						if t559.count_ones() <= 2 {
							let t560 = core::mem::transmute::<R<1>, [u32; 16]>(x70);
							let mut t561 = [0u32; 16];
							let mut t562 = t559;
							while t562 != 0 {
								let j = t562.trailing_zeros() as usize;
								t562 &= t562 - 1;
								let t563 = i0e792f2cc39c296f(l, lid0, splat(u32::MAX), x16, t560[j]);
								t561[j] = t563;
							}
							t558 = core::mem::transmute::<[u32; 16], R<1>>(t561);
						} else {
							t558 = i2566268ce603d243(l, lid0, t544, x16, x70);
						}
						let t564 = splat(10u32);
						let t565: R<1> = R([vaddq_u32(x69[1][0], t564[0])]);
						let t566: R<1> = R([vmulq_u32(t553[0], t565[0])]);
						let t567: R<1> = R([vaddq_u32(t558[0], t566[0])]);
						let t568 = words1(t567);
						stj_u64(t544, t556, |j| (x16 as *mut u8).add(t568[j] as usize * 1));
						let t569: R<1>;
						let t570 = bits(&t544);
						if t570.count_ones() <= 2 {
							let t571 = core::mem::transmute::<R<1>, [u32; 16]>(x70);
							let t572 = core::mem::transmute::<R<1>, [u32; 16]>(x69[1]);
							let mut t573 = [0u32; 16];
							let mut t574 = t570;
							while t574 != 0 {
								let j = t574.trailing_zeros() as usize;
								t574 &= t574 - 1;
								let t575 = ib7cd043709f96309(l, lid0, x16, t571[j], t572[j], x19);
								t573[j] = vgetq_lane_u32::<0>(t575[0]);
							}
							t569 = core::mem::transmute::<[u32; 16], R<1>>(t573);
						} else {
							t569 = i3c3d7e47dd371a0b(l, lid0, t544, x16, x70, x69[1], x19);
						}
						let t576: R<1> = R([vandq_u32(t544[0], t569[0])]);
						{
							let t577: R<1>;
							let t578 = bits(&t576);
							if t578.count_ones() <= 2 {
								let t579 = core::mem::transmute::<R<1>, [u32; 16]>(x70);
								let mut t580 = [0u32; 16];
								let mut t581 = t578;
								while t581 != 0 {
									let j = t581.trailing_zeros() as usize;
									t581 &= t581 - 1;
									let t582 = i0e792f2cc39c296f(l, lid0, splat(u32::MAX), x16, t579[j]);
									t580[j] = t582;
								}
								t577 = core::mem::transmute::<[u32; 16], R<1>>(t580);
							} else {
								t577 = i2566268ce603d243(l, lid0, t576, x16, x70);
							}
							let t583: R<1> = R([vaddq_u32(x69[1][0], t564[0])]);
							let t584: R<1> = R([vmulq_u32(t553[0], t583[0])]);
							let t585: R<1> = R([vaddq_u32(t577[0], t584[0])]);
							let t586 = cat_w(lo(x27), Z1);
							let t587 = words1(t585);
							stj_u64(t576, t586, |j| (x16 as *mut u8).add(t587[j] as usize * 1));
							let t588 = x27;
							x27 = R([vsubq_u32(x27[0], t576[0])]);
						}
					}
					let t589: R<1> = R([vandq_u32(t512[0], live[0])]);
					let t590 = x68;
					x68 = x68.wrapping_add(1u32);
				}
				let t591 = bits(&live);
				if t591 != 0 {
				    let j = 31 - t591.leading_zeros() as usize;
				    (x28.wrapping_add(320usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(x27)[j]);
				}
				x71 = 0u32;
				let mut t592 = live;
				loop {
					let t593 = splat(if x71 < 8u32 { u32::MAX } else { 0 });
					t592 = R([vandq_u32(t592[0], t593[0])]);
					if !any(&t592) { break; }
					let mut t594 = Z1;
					x72 = t11;
					x73 = 0u32;
					loop {
						if !(x73 < x20) { break; }
						let t595 = splat(x73);
						let t596 = t15.as_ptr();
						x75 = i6d7b676cf1cbc261(l, lid0, t592, arg0, x11, x12, x13, x14, t596, x15, x16, t595, x17, x18, &mut x74);
						let t597 = splat(4294967295u32);
						let t598: R<1> = R([vcneq_u32(x75[0], t597[0])]);
						let t599 = splat(x71);
						let t600: R<1> = R([vceqq_u32(x74[4][0], t599[0])]);
						let t601: R<1> = R([vandq_u32(t598[0], t600[0])]);
						let t602: R<1> = R([vandq_u32(t592[0], t601[0])]);
						if any(&t602) {
							let t603: R<1>;
							let t604 = bits(&t602);
							if t604.count_ones() <= 2 {
								let t605 = core::mem::transmute::<R<1>, [u32; 16]>(x75);
								let t606 = core::mem::transmute::<R<1>, [u32; 16]>(x74[1]);
								let mut t607 = [0u32; 16];
								let mut t608 = t604;
								while t608 != 0 {
									let j = t608.trailing_zeros() as usize;
									t608 &= t608 - 1;
									let t609 = i91c33df2c4002827(l, lid0, x16, t605[j], t606[j], x19);
									t607[j] = vgetq_lane_u32::<0>(t609[0]);
								}
								t603 = core::mem::transmute::<[u32; 16], R<1>>(t607);
							} else {
								t603 = id115d4bbcc87201c(l, lid0, t602, x16, x75, x74[1], x19);
							}
							let t610: R<1> = R([vaddq_u32(x72[0], t603[0])]);
							x72 = R([vbslq_u32(t602[0], t610[0], x72[0])]);
						}
						let t611: R<1>;
						let t612 = bits(&t592);
						if t612.count_ones() <= 2 {
							let mut t613 = [0u32; 16];
							let mut t614 = t612;
							while t614 != 0 {
								let j = t614.trailing_zeros() as usize;
								t614 &= t614 - 1;
								let t615 = i1fd082d6bd7e271c(l, lid0, splat(u32::MAX), x11, x14, x15, x73, x17, x18);
								t613[j] = vgetq_lane_u32::<0>(t615[0]);
							}
							t611 = core::mem::transmute::<[u32; 16], R<1>>(t613);
						} else {
							t611 = i1fd082d6bd7e271c(l, lid0, t592, x11, x14, x15, x73, x17, x18);
						}
						let t616 = splat(x71);
						let t617: R<1> = R([vceqq_u32(t611[0], t616[0])]);
						let t618: R<1> = R([vandq_u32(t592[0], t617[0])]);
						let mut t619: R<1> = t617;
						if any(&t618) {
							let t620: R<1>;
							let t621 = bits(&t618);
							if t621.count_ones() <= 2 {
								let mut t622 = [0u32; 16];
								let mut t623 = t621;
								while t623 != 0 {
									let j = t623.trailing_zeros() as usize;
									t623 &= t623 - 1;
									let t624 = i50e9d17a658261fd(l, lid0, splat(u32::MAX), x11, x14, x15, x73, x17);
									t622[j] = vgetq_lane_u32::<0>(t624[0]);
								}
								t620 = core::mem::transmute::<[u32; 16], R<1>>(t622);
							} else {
								t620 = i50e9d17a658261fd(l, lid0, t618, x11, x14, x15, x73, x17);
							}
							let t625: R<1> = R([vmvnq_u32(t620[0])]);
							t619 = R([vbslq_u32(t618[0], t625[0], t619[0])]);
						}
						let t626: R<1> = R([vandq_u32(t592[0], t619[0])]);
						{
							let t627 = x72;
							x72 = R([vsubq_u32(x72[0], t626[0])]);
						}
						let t628: R<1> = R([vbicq_u32(t592[0], t619[0])]);
						if any(&t628) {
							let t629: R<1>;
							let t630 = bits(&t628);
							if t630.count_ones() <= 2 {
								let mut t631 = [0u32; 16];
								let mut t632 = t630;
								while t632 != 0 {
									let j = t632.trailing_zeros() as usize;
									t632 &= t632 - 1;
									let t633 = i04636005e873ce24(l, lid0, splat(u32::MAX), x11, x14, x15, x73, x17, x18);
									t631[j] = vgetq_lane_u32::<0>(t633[0]);
								}
								t629 = core::mem::transmute::<[u32; 16], R<1>>(t631);
							} else {
								t629 = i04636005e873ce24(l, lid0, t628, x11, x14, x15, x73, x17, x18);
							}
							let t634 = splat(x71);
							let t635: R<1> = R([vceqq_u32(t629[0], t634[0])]);
							let t636: R<1> = R([vandq_u32(t628[0], t635[0])]);
							if any(&t636) {
								let t637 = ie68c2e5bb95ca38b(l, lid0, t636, arg0, x11, x12, x13, x14, t15.as_ptr(), x15, x16, x73, x17, x18);
								let t638: R<1>;
								let t639 = bits(&t636);
								if t639.count_ones() <= 2 {
									let mut t640 = [0u32; 16];
									let mut t641 = t639;
									while t641 != 0 {
										let j = t641.trailing_zeros() as usize;
										t641 &= t641 - 1;
										let t642 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x15, x73, 0u32);
										t640[j] = t642;
									}
									t638 = core::mem::transmute::<[u32; 16], R<1>>(t640);
								} else {
									let t643 = ida1ddee9d697f8f3(l, lid0, t636, x15, x73, 0u32);
									t638 = splat(t643);
								}
								let t644 = ix_on(t636, t638);
								let t645 = ld_u32(x15 as *const u8, t644, 1);
								let t646: R<1>;
								let t647 = bits(&t636);
								if t647.count_ones() <= 2 {
									let t648 = core::mem::transmute::<R<1>, [u32; 16]>(t645);
									let mut t649 = [0u32; 16];
									let mut t650 = t647;
									while t650 != 0 {
										let j = t650.trailing_zeros() as usize;
										t650 &= t650 - 1;
										let t651 = i6c26bb9a131a7cc4(l, lid0, splat(u32::MAX), x11, t648[j], x17);
										t649[j] = t651;
									}
									t646 = core::mem::transmute::<[u32; 16], R<1>>(t649);
								} else {
									let t652 = splat64(x11 as usize as u64);
									let t653 = splat(x17);
									t646 = i3268e3e4b94dcb0a(l, lid0, t636, t652, t645, t653);
								}
								let t654: R<1>;
								let t655 = bits(&t636);
								if t655.count_ones() <= 2 {
									let t656 = core::mem::transmute::<R<1>, [u32; 16]>(t646);
									let mut t657 = [0u32; 16];
									let mut t658 = t655;
									while t658 != 0 {
										let j = t658.trailing_zeros() as usize;
										t658 &= t658 - 1;
										let t659 = i0a7eb0a490c131f0(l, lid0, splat(u32::MAX), x11, t656[j]);
										t657[j] = t659;
									}
									t654 = core::mem::transmute::<[u32; 16], R<1>>(t657);
								} else {
									t654 = ifbdf1c5eaa55e07d(l, lid0, t636, x11, t646);
								}
								let t660: R<1>;
								let t661 = bits(&t636);
								if t661.count_ones() <= 2 {
									let t662 = core::mem::transmute::<R<1>, [u32; 16]>(t637);
									let t663 = core::mem::transmute::<R<1>, [u32; 16]>(t654);
									let mut t664 = [0u32; 16];
									let mut t665 = t661;
									while t665 != 0 {
										let j = t665.trailing_zeros() as usize;
										t665 &= t665 - 1;
										let t666 = i5ec7be106458a0a2(l, lid0, splat(u32::MAX), x16, x15, x73, t662[j], t663[j]);
										t664[j] = t666;
									}
									t660 = core::mem::transmute::<[u32; 16], R<1>>(t664);
								} else {
									t660 = ib64ff2fd7cea63dd(l, lid0, t636, x16, x15, x73, t637, t654);
								}
								let t667: R<1> = R([vaddq_u32(x72[0], t660[0])]);
								x72 = R([vbslq_u32(t636[0], t667[0], x72[0])]);
							}
						}
						let t668 = x73;
						x73 = x73.wrapping_add(1u32);
					}
					let t669: R<1> = R([vceqq_u32(x72[0], t11[0])]);
					let t670: R<1> = R([vandq_u32(t592[0], t669[0])]);
					if any(&t670) {
						t594 = R([vorrq_u32(t594[0], t670[0])]);
					}
					let t671: R<1> = R([vbicq_u32(vandq_u32(t592[0], live[0]), t594[0])]);
					if any(&t671) {
						let t672: R<2>;
						let t673 = bits(&t671);
						if t673.count_ones() <= 2 {
							let mut t674 = [0u32; 32];
							let mut t675 = t673;
							while t675 != 0 {
								let j = t675.trailing_zeros() as usize;
								t675 &= t675 - 1;
								let t676: u32 = (arg1.wrapping_add((5u32.wrapping_add(x71) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
								let t677 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t676);
								let t678: u64 = t677 as usize as u64;
								t674[j] = t678 as u32;
								t674[16 + j] = (t678 >> 32) as u32;
							}
							t672 = core::mem::transmute::<[u32; 32], R<2>>(t674);
						} else {
							let t679: u32 = (arg1.wrapping_add((5u32.wrapping_add(x71) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
							let t680 = i23fa898e87babca6(l, lid0, t671, arg0, t679);
							t672 = splat64(t680 as usize as u64);
						}
						x76 = i5867f467bf142651(l, lid0, t671, t672, x72);
						let t681 = splat(4294967295u32);
						let t682: R<1> = R([vceqq_u32(x76[0], t681[0])]);
						let mut t683 = Z1;
						let t684: R<1> = R([vandq_u32(t671[0], t682[0])]);
						let t685: R<1> = R([vbicq_u32(t671[0], t682[0])]);
						{
							let t686 = splat(268435455u32);
							t683 = R([vbslq_u32(t684[0], t686[0], t683[0])]);
						}
						{
							t683 = R([vbslq_u32(t685[0], x76[0], t683[0])]);
						}
						x77 = t683;
						x78 = 0u32;
						let mut t687 = t671;
						loop {
							let t688 = splat(if x78 < x20 { u32::MAX } else { 0 });
							t687 = R([vandq_u32(t687[0], t688[0])]);
							if !any(&t687) { break; }
							let mut t689 = Z1;
							let t690 = splat(x78);
							let t691 = t15.as_ptr();
							x80 = i6d7b676cf1cbc261(l, lid0, t687, arg0, x11, x12, x13, x14, t691, x15, x16, t690, x17, x18, &mut x79);
							let t692: R<1> = R([vcneq_u32(x80[0], t681[0])]);
							let t693: R<1> = R([vandq_u32(t687[0], t692[0])]);
							if any(&t693) {
								let t694 = splat(x71);
								let t695: R<1> = R([vceqq_u32(x79[4][0], t694[0])]);
								let mut t696 = Z1;
								let t697: R<1> = R([vandq_u32(t693[0], t695[0])]);
								let t698: R<1> = R([vbicq_u32(t693[0], t695[0])]);
								if any(&t697) {
									let t699: R<1>;
									let t700 = bits(&t697);
									if t700.count_ones() <= 2 {
										let t701 = core::mem::transmute::<R<1>, [u32; 16]>(x80);
										let t702 = core::mem::transmute::<R<1>, [u32; 16]>(x79[1]);
										let mut t703 = [0u32; 16];
										let mut t704 = t700;
										while t704 != 0 {
											let j = t704.trailing_zeros() as usize;
											t704 &= t704 - 1;
											let t705 = i91c33df2c4002827(l, lid0, x16, t701[j], t702[j], x19);
											t703[j] = vgetq_lane_u32::<0>(t705[0]);
										}
										t699 = core::mem::transmute::<[u32; 16], R<1>>(t703);
									} else {
										t699 = id115d4bbcc87201c(l, lid0, t697, x16, x80, x79[1], x19);
									}
									t696 = R([vbslq_u32(t697[0], t699[0], t696[0])]);
								}
								{
									t696 = R([vbslq_u32(t698[0], t11[0], t696[0])]);
								}
								x81 = t696;
								let t706: R<1> = R([vcgtq_u32(x81[0], t11[0])]);
								let t707: R<1> = R([vandq_u32(t693[0], t706[0])]);
								{
									let t708: R<1>;
									let t709 = bits(&t707);
									if t709.count_ones() <= 2 {
										let t710 = core::mem::transmute::<R<1>, [u32; 16]>(x80);
										let mut t711 = [0u32; 16];
										let mut t712 = t709;
										while t712 != 0 {
											let j = t712.trailing_zeros() as usize;
											t712 &= t712 - 1;
											let t713 = i0e792f2cc39c296f(l, lid0, splat(u32::MAX), x16, t710[j]);
											t711[j] = t713;
										}
										t708 = core::mem::transmute::<[u32; 16], R<1>>(t711);
									} else {
										t708 = i2566268ce603d243(l, lid0, t707, x16, x80);
									}
									let t714 = splat(9u32);
									let t715: R<1> = R([vaddq_u32(x79[1][0], t714[0])]);
									let t716 = splat(8u32);
									let t717: R<1> = R([vmulq_u32(t716[0], t715[0])]);
									let t718: R<1> = R([vaddq_u32(t708[0], t717[0])]);
									let t719 = cat_w(lo(x77), Z1);
									let t720 = words1(t718);
									stj_u64(t707, t719, |j| (x16 as *mut u8).add(t720[j] as usize * 1));
									let t721 = splat(268435455u32);
									let t722: R<1> = R([vcneq_u32(x77[0], t721[0])]);
									let t723: R<1> = R([vandq_u32(t707[0], t722[0])]);
									{
										let t724: R<1> = R([vaddq_u32(x77[0], x81[0])]);
										x77 = R([vbslq_u32(t723[0], t724[0], x77[0])]);
										let t725: R<1> = R([x81[0]]);
										let t726 = x23 + cat_w(t725, Z1);
										x23 = R(core::array::from_fn(|r| vbslq_u32(t723[0], t726[r], x23[r])));
									}
								}
								t689 = R([vorrq_u32(t689[0], t693[0])]);
							}
							let t727: R<1> = R([vbicq_u32(vandq_u32(t687[0], live[0]), t689[0])]);
							if any(&t727) {
								let t728: R<1>;
								let t729 = bits(&t727);
								if t729.count_ones() <= 2 {
									let mut t730 = [0u32; 16];
									let mut t731 = t729;
									while t731 != 0 {
										let j = t731.trailing_zeros() as usize;
										t731 &= t731 - 1;
										let t732 = i04636005e873ce24(l, lid0, splat(u32::MAX), x11, x14, x15, x78, x17, x18);
										t730[j] = vgetq_lane_u32::<0>(t732[0]);
									}
									t728 = core::mem::transmute::<[u32; 16], R<1>>(t730);
								} else {
									t728 = i04636005e873ce24(l, lid0, t727, x11, x14, x15, x78, x17, x18);
								}
								let t733 = splat(x71);
								let t734: R<1> = R([vceqq_u32(t728[0], t733[0])]);
								let mut t735 = Z1;
								let t736: R<1> = R([vandq_u32(t727[0], t734[0])]);
								let t737: R<1> = R([vbicq_u32(t727[0], t734[0])]);
								if any(&t736) {
									let t738 = ie68c2e5bb95ca38b(l, lid0, t736, arg0, x11, x12, x13, x14, t15.as_ptr(), x15, x16, x78, x17, x18);
									let t739: R<1>;
									let t740 = bits(&t736);
									if t740.count_ones() <= 2 {
										let mut t741 = [0u32; 16];
										let mut t742 = t740;
										while t742 != 0 {
											let j = t742.trailing_zeros() as usize;
											t742 &= t742 - 1;
											let t743 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x15, x78, 0u32);
											t741[j] = t743;
										}
										t739 = core::mem::transmute::<[u32; 16], R<1>>(t741);
									} else {
										let t744 = ida1ddee9d697f8f3(l, lid0, t736, x15, x78, 0u32);
										t739 = splat(t744);
									}
									let t745 = ix_on(t736, t739);
									let t746 = ld_u32(x15 as *const u8, t745, 1);
									let t747: R<1>;
									let t748 = bits(&t736);
									if t748.count_ones() <= 2 {
										let t749 = core::mem::transmute::<R<1>, [u32; 16]>(t746);
										let mut t750 = [0u32; 16];
										let mut t751 = t748;
										while t751 != 0 {
											let j = t751.trailing_zeros() as usize;
											t751 &= t751 - 1;
											let t752 = i6c26bb9a131a7cc4(l, lid0, splat(u32::MAX), x11, t749[j], x17);
											t750[j] = t752;
										}
										t747 = core::mem::transmute::<[u32; 16], R<1>>(t750);
									} else {
										let t753 = splat64(x11 as usize as u64);
										let t754 = splat(x17);
										t747 = i3268e3e4b94dcb0a(l, lid0, t736, t753, t746, t754);
									}
									let t755: R<1>;
									let t756 = bits(&t736);
									if t756.count_ones() <= 2 {
										let t757 = core::mem::transmute::<R<1>, [u32; 16]>(t747);
										let mut t758 = [0u32; 16];
										let mut t759 = t756;
										while t759 != 0 {
											let j = t759.trailing_zeros() as usize;
											t759 &= t759 - 1;
											let t760 = i0a7eb0a490c131f0(l, lid0, splat(u32::MAX), x11, t757[j]);
											t758[j] = t760;
										}
										t755 = core::mem::transmute::<[u32; 16], R<1>>(t758);
									} else {
										t755 = ifbdf1c5eaa55e07d(l, lid0, t736, x11, t747);
									}
									let t761: R<1>;
									let t762 = bits(&t736);
									if t762.count_ones() <= 2 {
										let t763 = core::mem::transmute::<R<1>, [u32; 16]>(t738);
										let t764 = core::mem::transmute::<R<1>, [u32; 16]>(t755);
										let mut t765 = [0u32; 16];
										let mut t766 = t762;
										while t766 != 0 {
											let j = t766.trailing_zeros() as usize;
											t766 &= t766 - 1;
											let t767 = i5ec7be106458a0a2(l, lid0, splat(u32::MAX), x16, x15, x78, t763[j], t764[j]);
											t765[j] = t767;
										}
										t761 = core::mem::transmute::<[u32; 16], R<1>>(t765);
									} else {
										t761 = ib64ff2fd7cea63dd(l, lid0, t736, x16, x15, x78, t738, t755);
									}
									t735 = R([vbslq_u32(t736[0], t761[0], t735[0])]);
								}
								{
									t735 = R([vbslq_u32(t737[0], t11[0], t735[0])]);
								}
								x82 = t735;
								let t768: R<1> = R([vcgtq_u32(x82[0], t11[0])]);
								let t769: R<1> = R([vandq_u32(t727[0], t768[0])]);
								if any(&t769) {
									let t770 = splat(1610612736u32);
									let t771: R<1> = R([vorrq_u32(t770[0], x77[0])]);
									let t772: R<1>;
									let t773 = bits(&t769);
									if t773.count_ones() <= 2 {
										let mut t774 = [0u32; 16];
										let mut t775 = t773;
										while t775 != 0 {
											let j = t775.trailing_zeros() as usize;
											t775 &= t775 - 1;
											let t776 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x15, x78, 3u32);
											t774[j] = t776;
										}
										t772 = core::mem::transmute::<[u32; 16], R<1>>(t774);
									} else {
										let t777 = ida1ddee9d697f8f3(l, lid0, t769, x15, x78, 3u32);
										t772 = splat(t777);
									}
									let t778 = words1(t772);
									stj_u32(t769, t771, |j| (x15 as *mut u8).add(t778[j] as usize * 1));
									let t779 = splat(268435455u32);
									let t780: R<1> = R([vcneq_u32(x77[0], t779[0])]);
									let t781: R<1> = R([vandq_u32(t769[0], t780[0])]);
									{
										let t782: R<1> = R([vaddq_u32(x77[0], x82[0])]);
										x77 = R([vbslq_u32(t781[0], t782[0], x77[0])]);
										let t783: R<1> = R([x82[0]]);
										let t784 = x23 + cat_w(t783, Z1);
										x23 = R(core::array::from_fn(|r| vbslq_u32(t781[0], t784[r], x23[r])));
									}
									t689 = R([vorrq_u32(t689[0], t769[0])]);
								}
								let t785: R<1> = R([vbicq_u32(vandq_u32(t727[0], live[0]), t689[0])]);
								if any(&t785) {
									let t786: R<1>;
									let t787 = bits(&t785);
									if t787.count_ones() <= 2 {
										let mut t788 = [0u32; 16];
										let mut t789 = t787;
										while t789 != 0 {
											let j = t789.trailing_zeros() as usize;
											t789 &= t789 - 1;
											let t790 = i1fd082d6bd7e271c(l, lid0, splat(u32::MAX), x11, x14, x15, x78, x17, x18);
											t788[j] = vgetq_lane_u32::<0>(t790[0]);
										}
										t786 = core::mem::transmute::<[u32; 16], R<1>>(t788);
									} else {
										t786 = i1fd082d6bd7e271c(l, lid0, t785, x11, x14, x15, x78, x17, x18);
									}
									let t791 = splat(x71);
									let t792: R<1> = R([vcneq_u32(t786[0], t791[0])]);
									let t793: R<1> = R([vbicq_u32(t785[0], t792[0])]);
									let mut t794: R<1> = t792;
									if any(&t793) {
										let t795: R<1>;
										let t796 = bits(&t793);
										if t796.count_ones() <= 2 {
											let mut t797 = [0u32; 16];
											let mut t798 = t796;
											while t798 != 0 {
												let j = t798.trailing_zeros() as usize;
												t798 &= t798 - 1;
												let t799 = i50e9d17a658261fd(l, lid0, splat(u32::MAX), x11, x14, x15, x78, x17);
												t797[j] = vgetq_lane_u32::<0>(t799[0]);
											}
											t795 = core::mem::transmute::<[u32; 16], R<1>>(t797);
										} else {
											t795 = i50e9d17a658261fd(l, lid0, t793, x11, x14, x15, x78, x17);
										}
										t794 = R([vbslq_u32(t793[0], t795[0], t794[0])]);
									}
									let t800: R<1> = R([vandq_u32(t785[0], t794[0])]);
									if any(&t800) {
										t689 = R([vorrq_u32(t689[0], t800[0])]);
									}
									let t801: R<1> = R([vbicq_u32(vandq_u32(t785[0], live[0]), t689[0])]);
									if any(&t801) {
										let t802 = splat(1610612736u32);
										let t803: R<1> = R([vorrq_u32(t802[0], x77[0])]);
										let t804: R<1>;
										let t805 = bits(&t801);
										if t805.count_ones() <= 2 {
											let mut t806 = [0u32; 16];
											let mut t807 = t805;
											while t807 != 0 {
												let j = t807.trailing_zeros() as usize;
												t807 &= t807 - 1;
												let t808 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x15, x78, 3u32);
												t806[j] = t808;
											}
											t804 = core::mem::transmute::<[u32; 16], R<1>>(t806);
										} else {
											let t809 = ida1ddee9d697f8f3(l, lid0, t801, x15, x78, 3u32);
											t804 = splat(t809);
										}
										let t810 = words1(t804);
										stj_u32(t801, t803, |j| (x15 as *mut u8).add(t810[j] as usize * 1));
										let t811 = splat(268435455u32);
										let t812: R<1> = R([vcneq_u32(x77[0], t811[0])]);
										let t813: R<1> = R([vandq_u32(t801[0], t812[0])]);
										{
											let t814 = x77;
											x77 = R([vsubq_u32(x77[0], t813[0])]);
											let t815 = x23 + splat64(1u64);
											let t816 = x23;
											x23 = R(core::array::from_fn(|r| vbslq_u32(t813[0], t815[r], x23[r])));
										}
									}
								}
							}
							let t817: R<1> = R([vandq_u32(t687[0], live[0])]);
							let t818 = x78;
							x78 = x78.wrapping_add(1u32);
						}
					}
					let t819: R<1> = R([vandq_u32(t592[0], live[0])]);
					let t820 = x71;
					x71 = x71.wrapping_add(1u32);
				}
				let t821 = splat64((x28.wrapping_add(344usize) as *const u64).read_unaligned()) + x23;
				let t822 = core::mem::transmute::<R<2>, [u32; 32]>(t821);
				let t823 = bits(&live);
				if t823 != 0 { let j = 31 - t823.leading_zeros() as usize; (x28.wrapping_add(344usize) as *mut u64).write_unaligned((t822[16 + j] as u64) << 32 | t822[j] as u64); }
			}
		}
	}
}

/// `wave_head_header_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic189fab750f7ac40(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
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
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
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
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x11 = (t11.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(0u32)));
			x12 = 0u32;
			loop {
				if !(x12 < 32u32) { break; }
				let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t13.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x12)) as u64) as usize) as *mut u32).write_unaligned((t12.wrapping_add((x11.wrapping_add(4u32.wrapping_mul(x12)) as u64) as usize) as *const u32).read_unaligned());
				let t14 = x12;
				x12 = x12.wrapping_add(1u32);
			}
			let t15 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t16 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t15, (t16.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((1u32) as u32)) & (1u32))) != 0) {
			let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x13 = (t17.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(1u32)));
			x14 = 0u32;
			loop {
				if !(x14 < 32u32) { break; }
				let t18 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t19 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t19.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x14)) as u64) as usize) as *mut u32).write_unaligned((t18.wrapping_add((x13.wrapping_add(4u32.wrapping_mul(x14)) as u64) as usize) as *const u32).read_unaligned());
				let t20 = x14;
				x14 = x14.wrapping_add(1u32);
			}
			let t21 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t22 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t21, (t22.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((2u32) as u32)) & (1u32))) != 0) {
			let t23 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x15 = (t23.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(2u32)));
			x16 = 0u32;
			loop {
				if !(x16 < 32u32) { break; }
				let t24 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t25 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t25.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x16)) as u64) as usize) as *mut u32).write_unaligned((t24.wrapping_add((x15.wrapping_add(4u32.wrapping_mul(x16)) as u64) as usize) as *const u32).read_unaligned());
				let t26 = x16;
				x16 = x16.wrapping_add(1u32);
			}
			let t27 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t28 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t27, (t28.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((3u32) as u32)) & (1u32))) != 0) {
			let t29 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x17 = (t29.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(3u32)));
			x18 = 0u32;
			loop {
				if !(x18 < 32u32) { break; }
				let t30 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t31 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t31.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x18)) as u64) as usize) as *mut u32).write_unaligned((t30.wrapping_add((x17.wrapping_add(4u32.wrapping_mul(x18)) as u64) as usize) as *const u32).read_unaligned());
				let t32 = x18;
				x18 = x18.wrapping_add(1u32);
			}
			let t33 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t34 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(8u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t33, (t34.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((4u32) as u32)) & (1u32))) != 0) {
			let t35 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x19 = (t35.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(4u32)));
			x20 = 0u32;
			loop {
				if !(x20 < 32u32) { break; }
				let t36 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t37 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t37.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x20)) as u64) as usize) as *mut u32).write_unaligned((t36.wrapping_add((x19.wrapping_add(4u32.wrapping_mul(x20)) as u64) as usize) as *const u32).read_unaligned());
				let t38 = x20;
				x20 = x20.wrapping_add(1u32);
			}
			let t39 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t40 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(9u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t39, (t40.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((5u32) as u32)) & (1u32))) != 0) {
			let t41 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x21 = (t41.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(5u32)));
			x22 = 0u32;
			loop {
				if !(x22 < 32u32) { break; }
				let t42 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t43 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t43.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x22)) as u64) as usize) as *mut u32).write_unaligned((t42.wrapping_add((x21.wrapping_add(4u32.wrapping_mul(x22)) as u64) as usize) as *const u32).read_unaligned());
				let t44 = x22;
				x22 = x22.wrapping_add(1u32);
			}
			let t45 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t46 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t45, (t46.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((6u32) as u32)) & (1u32))) != 0) {
			let t47 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x23 = (t47.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(6u32)));
			x24 = 0u32;
			loop {
				if !(x24 < 32u32) { break; }
				let t48 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t49 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t49.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x24)) as u64) as usize) as *mut u32).write_unaligned((t48.wrapping_add((x23.wrapping_add(4u32.wrapping_mul(x24)) as u64) as usize) as *const u32).read_unaligned());
				let t50 = x24;
				x24 = x24.wrapping_add(1u32);
			}
			let t51 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t52 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t51, (t52.wrapping_add(24usize) as *const u64).read_unaligned());
		}
		if ((((((arg2.wrapping_add(16usize) as *const u32).read_unaligned()).wrapping_shr((7u32) as u32)) & (1u32))) != 0) {
			let t53 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x25 = (t53.wrapping_add(324usize) as *const u32).read_unaligned().wrapping_add(128u32.wrapping_mul((arg2.wrapping_add(12usize) as *const u32).read_unaligned().wrapping_mul(8u32).wrapping_add(7u32)));
			x26 = 0u32;
			loop {
				if !(x26 < 32u32) { break; }
				let t54 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t55 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				(t55.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x26)) as u64) as usize) as *mut u32).write_unaligned((t54.wrapping_add((x25.wrapping_add(4u32.wrapping_mul(x26)) as u64) as usize) as *const u32).read_unaligned());
				let t56 = x26;
				x26 = x26.wrapping_add(1u32);
			}
			let t57 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t58 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(12u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t57, (t58.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

/// `po_walk`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic195eaa9d240758c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, mut x2: R<2>, x3: R<1>, x4: &mut R<2>, x5: &mut R<1>, x6: *const u8, x7: bool, x8: &mut R<1>) -> R<1> {
	let mut x16: u32 = 0;
	let mut x18: u32 = 0;
	let mut x20: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x28: u32 = 0;
	let mut x33: u32 = 0;
	let [mut x9, mut x13, mut x14, mut x17, mut x19, mut x21, mut x23, mut x24, mut x27, mut x29, mut x30, mut x31, mut x32, mut x22_40, mut x22_44] = [Z1; 15];
	let [mut x10, mut x11, mut x12, mut x15, mut x22_0, mut x22_8, mut x22_16, mut x22_24, mut x22_32] = [Z2; 9];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	x9 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t1, 128);
	let t2 = splat64(0u64);
	x10 = t2;
	x11 = splat64(65536u64);
	x12 = t2;
	let t3 = Z1;
	x13 = t3;
	x14 = t3;
	let t4 = ix_on(live, t0);
	let t5 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t4, 128);
	let t6 = splat(64u32);
	let t7: R<1> = R([vceqq_u32(t5[0], t6[0])]);
	let mut t8 = Z2;
	let t9: R<1> = R([vandq_u32(live[0], t7[0])]);
	let t10: R<1> = R([vbicq_u32(live[0], t7[0])]);
	{
		let t11 = splat64(18446744073709551615u64);
		t8 = R(core::array::from_fn(|r| vbslq_u32(t9[0], t11[r], t8[r])));
	}
	if any(&t10) {
		let t12 = ix_on(t10, t0);
		let t13 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t12, 128);
		let t14: R<1> = R([t13[0]]);
		let t15 = shlv64(splat64(1u64), t14);
		let t16 = t15 - splat64(1u64);
		t8 = R(core::array::from_fn(|r| vbslq_u32(t10[0], t16[r], t8[r])));
	}
	x15 = t8;
	if x7 {
		x16 = 0u32;
		loop {
			if !(x16 < 64u32) { break; }
			let t17 = splat(88u32);
			let t18: R<1> = R([vaddq_u32(x9[0], t17[0])]);
			let t19 = splat(x16);
			let t20: R<1> = R([vaddq_u32(t18[0], t19[0])]);
			let t21 = splat(0u8 as u32);
			let t22 = words1(t20);
			stj_u8(live, t21, |j| (x6 as *mut u8).add(t22[j] as usize * 1));
			let t23 = splat(152u32);
			let t24: R<1> = R([vaddq_u32(x9[0], t23[0])]);
			let t25 = splat(4u32.wrapping_mul(x16));
			let t26: R<1> = R([vaddq_u32(t24[0], t25[0])]);
			let t27 = words1(t26);
			stj_u32(live, t3, |j| (x6 as *mut u8).add(t27[j] as usize * 1));
			let t28 = x16;
			x16 = x16.wrapping_add(1u32);
		}
	}
	let mut t29 = live;
	loop {
		let t30 = ne64(x2, x15);
		t29 = R([vandq_u32(t29[0], t30[0])]);
		if !any(&t29) { break; }
		let mut t31 = Z1;
		x17 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		x18 = 0u32;
		let mut t32 = t29;
		loop {
			let t33 = ix_on(t32, t0);
			let t34 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t33, 128);
			let t35 = splat(x18);
			let t36: R<1> = R([vcltq_u32(t35[0], t34[0])]);
			t32 = R([vandq_u32(t32[0], t36[0])]);
			if !any(&t32) { break; }
			let mut t37 = Z1;
			let t38 = shr64(x2, (x18 as u64) as u32);
			let t39 = splat(1u32);
			let t40: R<1> = R([vandq_u32(t38[0], t39[0])]);
			let t41 = ne64(cat_w(t40, Z1), splat64(0u64));
			let t42: R<1> = R([vandq_u32(t32[0], t41[0])]);
			if any(&t42) {
				t37 = R([vorrq_u32(t37[0], t42[0])]);
			}
			let t43: R<1> = R([vbicq_u32(vandq_u32(t32[0], live[0]), t37[0])]);
			if any(&t43) {
				let t44 = splat(x18);
				let t45 = i569da5beb552cc80(l, lid0, t43, x0, x1b, x1i, t44, x2, &mut x19);
				let t46: R<1> = R([vceqq_u32(x19[0], t3[0])]);
				let t47: R<1> = R([vbicq_u32(t43[0], t46[0])]);
				let mut t48: R<1> = t46;
				if any(&t47) {
					let t49 = splat(x18);
					let t50 = id76add4bafb6ca73(l, lid0, t47, x0, x1b, x1i, t49, x2);
					let t51: R<1> = R([vmvnq_u32(t50[0])]);
					t48 = R([vbslq_u32(t47[0], t51[0], t48[0])]);
				}
				let t52: R<1> = R([vandq_u32(t43[0], t48[0])]);
				if any(&t52) {
					t37 = R([vorrq_u32(t37[0], t52[0])]);
				}
				let t53: R<1> = R([vbicq_u32(vandq_u32(t43[0], live[0]), t37[0])]);
				if any(&t53) {
					let t54 = splat(x18);
					let t55 = if56b4f8ccdbd3dd1(l, lid0, t53, x0, x1b, x1i, t54, x2);
					let t56 = iota(0u32);
					let t57 = ix_on(t53, t56);
					let t58 = ld_u32((t55.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t57, 48);
					let t59: R<1> = R([vceqq_u32(t58[0], t3[0])]);
					let t60: R<1> = R([vandq_u32(t53[0], t59[0])]);
					{
						let t61 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(t60[0], t61[0], res[0])]);
						live = R([vbicq_u32(live[0], t60[0])]);
					}
					let t62: R<1> = R([vbicq_u32(vandq_u32(t53[0], live[0]), t37[0])]);
					if any(&t62) {
						let t63: R<2>;
						let t64 = bits(&t62);
						if t64.count_ones() <= 2 {
							let t65 = core::mem::transmute::<R<2>, [u32; 32]>(x10);
							let t66 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
							let mut t67 = [0u32; 32];
							let mut t68 = t64;
							while t68 != 0 {
								let j = t68.trailing_zeros() as usize;
								t68 &= t68 - 1;
								let t69: *const u8 = ((t55.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
								let t70 = if970ca69a8884664(l, lid0, splat(u32::MAX), t69, (t65[16 + j] as u64) << 32 | t65[j] as u64, (t66[16 + j] as u64) << 32 | t66[j] as u64);
								let t71: u64 = t70;
								t67[j] = t71 as u32;
								t67[16 + j] = (t71 >> 32) as u32;
							}
							t63 = core::mem::transmute::<[u32; 32], R<2>>(t67);
						} else {
							t63 = ib96c0cc276989e1c(l, lid0, t62, t55.as_ptr() as *const u8, 0u32, x10, x11);
						}
						x10 = R(core::array::from_fn(|r| vbslq_u32(t62[0], t63[r], x10[r])));
						let t72 = ix_on(t62, t56);
						let t73 = ld_u64((t55.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t72, 48);
						let t74: R<2>;
						let t75 = bits(&t62);
						if t75.count_ones() <= 2 {
							let t76 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
							let t77 = core::mem::transmute::<R<2>, [u32; 32]>(t73);
							let mut t78 = [0u32; 32];
							let mut t79 = t75;
							while t79 != 0 {
								let j = t79.trailing_zeros() as usize;
								t79 &= t79 - 1;
								let t80 = ib808d7228f9513aa(l, lid0, splat(u32::MAX), (t76[16 + j] as u64) << 32 | t76[j] as u64, (t77[16 + j] as u64) << 32 | t77[j] as u64);
								let t81: u64 = t80;
								t78[j] = t81 as u32;
								t78[16 + j] = (t81 >> 32) as u32;
							}
							t74 = core::mem::transmute::<[u32; 32], R<2>>(t78);
						} else {
							t74 = ia210ed33ad3fda8d(l, lid0, t62, x11, t73);
						}
						x11 = R(core::array::from_fn(|r| vbslq_u32(t62[0], t74[r], x11[r])));
						if x7 {
							let t82 = ix_on(t62, t56);
							let t83 = ld_u32((t55.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t82, 48);
							let t84: R<1> = R([vandq_u32(t83[0], vdupq_n_u32(255))]);
							let t85 = splat(88u32);
							let t86: R<1> = R([vaddq_u32(x9[0], t85[0])]);
							let t87 = splat(x18);
							let t88: R<1> = R([vaddq_u32(t86[0], t87[0])]);
							let t89 = words1(t88);
							stj_u8(t62, t84, |j| (x6 as *mut u8).add(t89[j] as usize * 1));
							let t90 = ix_on(t62, t56);
							let t91 = ld_u64((t55.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t90, 48);
							let t92 = lt64(splat64(4294967295u64), t91);
							let mut t93 = Z1;
							let t94: R<1> = R([vandq_u32(t62[0], t92[0])]);
							let t95: R<1> = R([vbicq_u32(t62[0], t92[0])]);
							{
								let t96 = splat(4294967295u32);
								t93 = R([vbslq_u32(t94[0], t96[0], t93[0])]);
							}
							if any(&t95) {
								let t97 = ix_on(t95, t56);
								let t98 = ld_u64((t55.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t97, 48);
								let t99: R<1> = R([t98[0]]);
								t93 = R([vbslq_u32(t95[0], t99[0], t93[0])]);
							}
							let t100 = splat(152u32);
							let t101: R<1> = R([vaddq_u32(x9[0], t100[0])]);
							let t102 = splat(4u32.wrapping_mul(x18));
							let t103: R<1> = R([vaddq_u32(t101[0], t102[0])]);
							let t104 = words1(t103);
							stj_u32(t62, t93, |j| (x6 as *mut u8).add(t104[j] as usize * 1));
						}
						let t105 = x2 | splat64(1u64.wrapping_shl((x18 as u64) as u32));
						x2 = R(core::array::from_fn(|r| vbslq_u32(t62[0], t105[r], x2[r])));
						let t106 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						x17 = R([vbslq_u32(t62[0], t106[0], x17[0])]);
					}
				}
			}
			let t107: R<1> = R([vandq_u32(t32[0], live[0])]);
			let t108 = x18;
			x18 = x18.wrapping_add(1u32);
			t32 = R([vandq_u32(t32[0], live[0])]);
		}
		let t109: R<1> = R([vbicq_u32(vandq_u32(t29[0], live[0]), t31[0])]);
		if any(&t109) {
			let t110: R<1> = R([vandq_u32(t109[0], x17[0])]);
			if any(&t110) {
				t31 = R([vorrq_u32(t31[0], t110[0])]);
			}
			let t111: R<1> = R([vbicq_u32(vandq_u32(t109[0], live[0]), t31[0])]);
			if any(&t111) {
				let t112 = splat(4294967295u32);
				x21 = t112;
				x22_0 = t2;
				x22_8 = t2;
				x22_16 = t2;
				x22_24 = t2;
				x22_32 = t2;
				x22_40 = t3;
				x22_44 = t3;
				x23 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x24 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x25 = 0u32;
				let mut t113 = t111;
				loop {
					let t114 = ix_on(t113, t0);
					let t115 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t114, 128);
					let t116 = splat(x25);
					let t117: R<1> = R([vcltq_u32(t116[0], t115[0])]);
					let t118: R<1> = R([vmvnq_u32(x24[0])]);
					let t119: R<1> = R([vandq_u32(t117[0], t118[0])]);
					t113 = R([vandq_u32(t113[0], t119[0])]);
					if !any(&t113) { break; }
					let t120 = shr64(x2, (x25 as u64) as u32);
					let t121 = splat(1u32);
					let t122: R<1> = R([vandq_u32(t120[0], t121[0])]);
					let t123 = eq64(cat_w(t122, Z1), splat64(0u64));
					let t124: R<1> = R([vandq_u32(t113[0], t123[0])]);
					let mut t125: R<1> = t123;
					if any(&t124) {
						let t126 = splat(x25);
						let t127 = ic3bcbd9097c69576(l, lid0, t124, x0, x1b, x1i, t126);
						t125 = R([vbslq_u32(t124[0], t127[0], t125[0])]);
					}
					let t128: R<1> = R([vandq_u32(t113[0], t125[0])]);
					let mut t129: R<1> = t125;
					if any(&t128) {
						let t130 = splat(x25);
						let t131 = id76add4bafb6ca73(l, lid0, t128, x0, x1b, x1i, t130, x2);
						t129 = R([vbslq_u32(t128[0], t131[0], t129[0])]);
					}
					let t132: R<1> = R([vandq_u32(t113[0], t129[0])]);
					{
						let t133 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						x24 = R([vbslq_u32(t132[0], t133[0], x24[0])]);
					}
					let t134: R<1> = R([vandq_u32(t113[0], live[0])]);
					let t135 = x25;
					x25 = x25.wrapping_add(1u32);
				}
				x26 = 0u32;
				let mut t136 = t111;
				loop {
					let t137 = splat(if x26 < 64u32 { u32::MAX } else { 0 });
					t136 = R([vandq_u32(t136[0], t137[0])]);
					if !any(&t136) { break; }
					let mut t138 = Z1;
					let t139 = splat(2u32);
					let t140: R<1> = R([vceqq_u32(x3[0], t139[0])]);
					let mut t141 = Z1;
					let t142: R<1> = R([vandq_u32(t136[0], t140[0])]);
					let t143: R<1> = R([vbicq_u32(t136[0], t140[0])]);
					if any(&t142) {
						let t144 = ix_on(t142, t0);
						let t145 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t144, 128);
						let t146 = splat(24u32);
						let t147: R<1> = R([vaddq_u32(x9[0], t146[0])]);
						let t148 = splat(x26);
						let t149: R<1> = R([vaddq_u32(t147[0], t148[0])]);
						let t150: R<1> = R([t149[0]]);
						let t151 = t145 + cat_w(t150, Z1);
						let t152 = lda_u8(t151, t142);
						t141 = R([vbslq_u32(t142[0], t152[0], t141[0])]);
					}
					{
						let t153 = splat(x26);
						t141 = R([vbslq_u32(t143[0], t153[0], t141[0])]);
					}
					x27 = t141;
					let t154 = ix_on(t136, t0);
					let t155 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t154, 128);
					let t156: R<1> = R([vcgeq_u32(x27[0], t155[0])]);
					let t157: R<1> = R([x27[0]]);
					let t158 = shrv64(x2, t157);
					let t159 = splat(1u32);
					let t160: R<1> = R([vandq_u32(t158[0], t159[0])]);
					let t161 = ne64(cat_w(t160, Z1), splat64(0u64));
					let t162: R<1> = R([vorrq_u32(t156[0], t161[0])]);
					let t163: R<1> = R([vbicq_u32(t136[0], t162[0])]);
					let mut t164: R<1> = t162;
					if any(&t163) {
						let t165 = ic3bcbd9097c69576(l, lid0, t163, x0, x1b, x1i, x27);
						let t166: R<1> = R([vmvnq_u32(t165[0])]);
						t164 = R([vbslq_u32(t163[0], t166[0], t164[0])]);
					}
					let t167: R<1> = R([vandq_u32(t136[0], t164[0])]);
					if any(&t167) {
						t138 = R([vorrq_u32(t138[0], t167[0])]);
					}
					let t168: R<1> = R([vbicq_u32(vandq_u32(t136[0], live[0]), t138[0])]);
					if any(&t168) {
						let t169: R<1> = R([vandq_u32(t168[0], x24[0])]);
						let mut t170: R<1> = x24;
						if any(&t169) {
							let t171 = id76add4bafb6ca73(l, lid0, t169, x0, x1b, x1i, x27, x2);
							let t172: R<1> = R([vmvnq_u32(t171[0])]);
							t170 = R([vbslq_u32(t169[0], t172[0], t170[0])]);
						}
						let t173: R<1> = R([vandq_u32(t168[0], t170[0])]);
						if any(&t173) {
							t138 = R([vorrq_u32(t138[0], t173[0])]);
						}
						let t174: R<1> = R([vbicq_u32(vandq_u32(t168[0], live[0]), t138[0])]);
						if any(&t174) {
							let t175 = if56b4f8ccdbd3dd1(l, lid0, t174, x0, x1b, x1i, x27, x2);
							let t176 = iota(0u32);
							let t177 = ix_on(t174, t176);
							let t178 = ld_u32((t175.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t177, 48);
							let t179: R<1> = R([vceqq_u32(t178[0], t3[0])]);
							let t180: R<1> = R([vandq_u32(t174[0], t179[0])]);
							{
								let t181 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								res = R([vbslq_u32(t180[0], t181[0], res[0])]);
								live = R([vbicq_u32(live[0], t180[0])]);
							}
							let t182: R<1> = R([vbicq_u32(vandq_u32(t174[0], live[0]), t138[0])]);
							if any(&t182) {
								let t183 = i569da5beb552cc80(l, lid0, t182, x0, x1b, x1i, x27, x2, &mut x29);
								x30 = R([vcneq_u32(t183[0], t3[0])]);
								let t184: R<1> = R([vceqq_u32(x21[0], t112[0])]);
								let mut t185 = Z1;
								let t186: R<1> = R([vandq_u32(t182[0], t184[0])]);
								let t187: R<1> = R([vbicq_u32(t182[0], t184[0])]);
								{
									let t188 = splat(1i32 as u32);
									t185 = R([vbslq_u32(t186[0], t188[0], t185[0])]);
								}
								if any(&t187) {
									let t189: R<1> = R([vcneq_u32(x3[0], t159[0])]);
									let mut t190 = Z1;
									let t191: R<1> = R([vandq_u32(t187[0], t189[0])]);
									let t192: R<1> = R([vbicq_u32(t187[0], t189[0])]);
									{
										let t193 = splat(0i32 as u32);
										t190 = R([vbslq_u32(t191[0], t193[0], t190[0])]);
									}
									if any(&t192) {
										let t194: R<1> = R([vmvnq_u32(x23[0])]);
										let t195: R<1> = R([vandq_u32(x30[0], t194[0])]);
										let t196: R<1> = R([vbicq_u32(t192[0], t195[0])]);
										let mut t197: R<1> = t195;
										if any(&t196) {
											let t198: R<1> = R([vshrq_n_u32::<31>(x30[0])]);
											let t199: R<1> = R([vshrq_n_u32::<31>(x23[0])]);
											let t200: R<1> = R([vceqq_u32(t198[0], t199[0])]);
											let t201: R<1> = R([vandq_u32(t196[0], t200[0])]);
											let mut t202: R<1> = t200;
											if any(&t201) {
												let t203: R<2>;
												let t204 = bits(&t201);
												if t204.count_ones() <= 2 {
													let mut t205 = [0u32; 32];
													let mut t206 = t204;
													while t206 != 0 {
														let j = t206.trailing_zeros() as usize;
														t206 &= t206 - 1;
														let t207: *const u8 = ((t175.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
														let t208 = icdd56873006fd63e(l, lid0, splat(u32::MAX), t207);
														let t209: u64 = t208;
														t205[j] = t209 as u32;
														t205[16 + j] = (t209 >> 32) as u32;
													}
													t203 = core::mem::transmute::<[u32; 32], R<2>>(t205);
												} else {
													t203 = i8514cd365766357c(l, lid0, t201, t175.as_ptr() as *const u8, 0u32);
												}
												let mut t210 = [[0u8; 48]; 16];
												let t211 = core::mem::transmute::<R<2>, [u32; 32]>(x22_0);
												let t212 = core::mem::transmute::<R<2>, [u32; 32]>(x22_8);
												let t213 = core::mem::transmute::<R<2>, [u32; 32]>(x22_16);
												let t214 = core::mem::transmute::<R<2>, [u32; 32]>(x22_24);
												let t215 = core::mem::transmute::<R<2>, [u32; 32]>(x22_32);
												let t216 = core::mem::transmute::<R<1>, [u32; 16]>(x22_40);
												let t217 = core::mem::transmute::<R<1>, [u32; 16]>(x22_44);
												for j in 0..16 { (t210[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t211[16 + j] as u64) << 32 | t211[j] as u64); (t210[j].as_mut_ptr().add(8) as *mut u64).write_unaligned((t212[16 + j] as u64) << 32 | t212[j] as u64); (t210[j].as_mut_ptr().add(16) as *mut u64).write_unaligned((t213[16 + j] as u64) << 32 | t213[j] as u64); (t210[j].as_mut_ptr().add(24) as *mut u64).write_unaligned((t214[16 + j] as u64) << 32 | t214[j] as u64); (t210[j].as_mut_ptr().add(32) as *mut u64).write_unaligned((t215[16 + j] as u64) << 32 | t215[j] as u64); (t210[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t216[j]); (t210[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t217[j]); }
												let t218: R<2>;
												let t219 = bits(&t201);
												if t219.count_ones() <= 2 {
													let mut t220 = [0u32; 32];
													let mut t221 = t219;
													while t221 != 0 {
														let j = t221.trailing_zeros() as usize;
														t221 &= t221 - 1;
														let t222: *const u8 = ((t210.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
														let t223 = icdd56873006fd63e(l, lid0, splat(u32::MAX), t222);
														let t224: u64 = t223;
														t220[j] = t224 as u32;
														t220[16 + j] = (t224 >> 32) as u32;
													}
													t218 = core::mem::transmute::<[u32; 32], R<2>>(t220);
												} else {
													t218 = i8514cd365766357c(l, lid0, t201, t210.as_ptr() as *const u8, 0u32);
												}
												let t225 = lt64(t203, t218);
												t202 = R([vbslq_u32(t201[0], t225[0], t202[0])]);
											}
											t197 = R([vbslq_u32(t196[0], t202[0], t197[0])]);
										}
										let t226: R<1> = R([vshrq_n_u32::<31>(t197[0])]);
										t190 = R([vbslq_u32(t192[0], t226[0], t190[0])]);
									}
									t185 = R([vbslq_u32(t187[0], t190[0], t185[0])]);
								}
								x31 = R([vtstq_u32(t185[0], t185[0])]);
								let t227: R<1> = R([vandq_u32(t182[0], x31[0])]);
								if any(&t227) {
									x21 = R([vbslq_u32(t227[0], x27[0], x21[0])]);
									let t228 = ix_on(t227, t176);
									let t229 = ld_u64((t175.as_ptr() as *const u8) as *const u8, t228, 48);
									x22_0 = R(core::array::from_fn(|r| vbslq_u32(t227[0], t229[r], x22_0[r])));
									let t230 = ix_on(t227, t176);
									let t231 = ld_u64((t175.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t230, 48);
									x22_8 = R(core::array::from_fn(|r| vbslq_u32(t227[0], t231[r], x22_8[r])));
									let t232 = ix_on(t227, t176);
									let t233 = ld_u64((t175.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t232, 48);
									x22_16 = R(core::array::from_fn(|r| vbslq_u32(t227[0], t233[r], x22_16[r])));
									let t234 = ix_on(t227, t176);
									let t235 = ld_u64((t175.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t234, 48);
									x22_24 = R(core::array::from_fn(|r| vbslq_u32(t227[0], t235[r], x22_24[r])));
									let t236 = ix_on(t227, t176);
									let t237 = ld_u64((t175.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t236, 48);
									x22_32 = R(core::array::from_fn(|r| vbslq_u32(t227[0], t237[r], x22_32[r])));
									let t238 = ix_on(t227, t176);
									let t239 = ld_u32((t175.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t238, 48);
									x22_40 = R([vbslq_u32(t227[0], t239[0], x22_40[0])]);
									let t240 = ix_on(t227, t176);
									let t241 = ld_u32((t175.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t240, 48);
									x22_44 = R([vbslq_u32(t227[0], t241[0], x22_44[0])]);
									x23 = R([vbslq_u32(t227[0], x30[0], x23[0])]);
								}
							}
						}
					}
					let t242: R<1> = R([vandq_u32(t136[0], live[0])]);
					let t243 = x26;
					x26 = x26.wrapping_add(1u32);
					t136 = R([vandq_u32(t136[0], live[0])]);
				}
				let t244: R<1> = R([vbicq_u32(vandq_u32(t111[0], live[0]), t31[0])]);
				if any(&t244) {
					let t245: R<1> = R([vceqq_u32(x21[0], t112[0])]);
					let t246: R<1> = R([vandq_u32(t244[0], t245[0])]);
					{
						let t247 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(t246[0], t247[0], res[0])]);
						live = R([vbicq_u32(live[0], t246[0])]);
					}
					let t248: R<1> = R([vbicq_u32(vandq_u32(t244[0], live[0]), t31[0])]);
					if any(&t248) {
						let t249: R<1> = R([vmvnq_u32(x23[0])]);
						let t250: R<1> = R([vandq_u32(t248[0], t249[0])]);
						{
							let t251 = x14;
							x14 = R([vsubq_u32(x14[0], t250[0])]);
						}
						let mut t252 = [[0u8; 48]; 16];
						let t253 = core::mem::transmute::<R<2>, [u32; 32]>(x22_0);
						let t254 = core::mem::transmute::<R<2>, [u32; 32]>(x22_8);
						let t255 = core::mem::transmute::<R<2>, [u32; 32]>(x22_16);
						let t256 = core::mem::transmute::<R<2>, [u32; 32]>(x22_24);
						let t257 = core::mem::transmute::<R<2>, [u32; 32]>(x22_32);
						let t258 = core::mem::transmute::<R<1>, [u32; 16]>(x22_40);
						let t259 = core::mem::transmute::<R<1>, [u32; 16]>(x22_44);
						for j in 0..16 { (t252[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t253[16 + j] as u64) << 32 | t253[j] as u64); (t252[j].as_mut_ptr().add(8) as *mut u64).write_unaligned((t254[16 + j] as u64) << 32 | t254[j] as u64); (t252[j].as_mut_ptr().add(16) as *mut u64).write_unaligned((t255[16 + j] as u64) << 32 | t255[j] as u64); (t252[j].as_mut_ptr().add(24) as *mut u64).write_unaligned((t256[16 + j] as u64) << 32 | t256[j] as u64); (t252[j].as_mut_ptr().add(32) as *mut u64).write_unaligned((t257[16 + j] as u64) << 32 | t257[j] as u64); (t252[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t258[j]); (t252[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t259[j]); }
						let t260: R<2>;
						let t261 = bits(&t248);
						if t261.count_ones() <= 2 {
							let t262 = core::mem::transmute::<R<2>, [u32; 32]>(x10);
							let t263 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
							let mut t264 = [0u32; 32];
							let mut t265 = t261;
							while t265 != 0 {
								let j = t265.trailing_zeros() as usize;
								t265 &= t265 - 1;
								let t266: *const u8 = ((t252.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
								let t267 = if970ca69a8884664(l, lid0, splat(u32::MAX), t266, (t262[16 + j] as u64) << 32 | t262[j] as u64, (t263[16 + j] as u64) << 32 | t263[j] as u64);
								let t268: u64 = t267;
								t264[j] = t268 as u32;
								t264[16 + j] = (t268 >> 32) as u32;
							}
							t260 = core::mem::transmute::<[u32; 32], R<2>>(t264);
						} else {
							t260 = ib96c0cc276989e1c(l, lid0, t248, t252.as_ptr() as *const u8, 0u32, x10, x11);
						}
						x10 = R(core::array::from_fn(|r| vbslq_u32(t248[0], t260[r], x10[r])));
						let t269: R<2>;
						let t270 = bits(&t248);
						if t270.count_ones() <= 2 {
							let t271 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
							let t272 = core::mem::transmute::<R<2>, [u32; 32]>(x22_8);
							let mut t273 = [0u32; 32];
							let mut t274 = t270;
							while t274 != 0 {
								let j = t274.trailing_zeros() as usize;
								t274 &= t274 - 1;
								let t275 = ib808d7228f9513aa(l, lid0, splat(u32::MAX), (t271[16 + j] as u64) << 32 | t271[j] as u64, (t272[16 + j] as u64) << 32 | t272[j] as u64);
								let t276: u64 = t275;
								t273[j] = t276 as u32;
								t273[16 + j] = (t276 >> 32) as u32;
							}
							t269 = core::mem::transmute::<[u32; 32], R<2>>(t273);
						} else {
							t269 = ia210ed33ad3fda8d(l, lid0, t248, x11, x22_8);
						}
						x11 = R(core::array::from_fn(|r| vbslq_u32(t248[0], t269[r], x11[r])));
						if x7 {
							let t277: R<1> = R([vandq_u32(x22_40[0], vdupq_n_u32(255))]);
							let t278 = splat(88u32);
							let t279: R<1> = R([vaddq_u32(x9[0], t278[0])]);
							let t280: R<1> = R([vaddq_u32(t279[0], x21[0])]);
							let t281 = words1(t280);
							stj_u8(t248, t277, |j| (x6 as *mut u8).add(t281[j] as usize * 1));
							let t282 = lt64(splat64(4294967295u64), x22_24);
							let mut t283 = Z1;
							let t284: R<1> = R([vandq_u32(t248[0], t282[0])]);
							let t285: R<1> = R([vbicq_u32(t248[0], t282[0])]);
							{
								t283 = R([vbslq_u32(t284[0], t112[0], t283[0])]);
							}
							{
								let t286: R<1> = R([x22_24[0]]);
								t283 = R([vbslq_u32(t285[0], t286[0], t283[0])]);
							}
							let t287 = splat(152u32);
							let t288: R<1> = R([vaddq_u32(x9[0], t287[0])]);
							let t289 = splat(4u32);
							let t290: R<1> = R([vmulq_u32(t289[0], x21[0])]);
							let t291: R<1> = R([vaddq_u32(t288[0], t290[0])]);
							let t292 = words1(t291);
							stj_u32(t248, t283, |j| (x6 as *mut u8).add(t292[j] as usize * 1));
							let t293: R<1> = R([vandq_u32(x21[0], vdupq_n_u32(255))]);
							let t294 = splat(24u32);
							let t295: R<1> = R([vaddq_u32(x9[0], t294[0])]);
							let t296: R<1> = R([vaddq_u32(t295[0], x13[0])]);
							let t297 = words1(t296);
							stj_u8(t248, t293, |j| (x6 as *mut u8).add(t297[j] as usize * 1));
						}
						let t298: R<1> = R([x21[0]]);
						let t299 = shlv64(splat64(1u64), t298);
						let t300 = x12 | t299;
						x12 = R(core::array::from_fn(|r| vbslq_u32(t248[0], t300[r], x12[r])));
						let t301: R<1> = R([x21[0]]);
						let t302 = shlv64(splat64(1u64), t301);
						let t303 = x2 | t302;
						x2 = R(core::array::from_fn(|r| vbslq_u32(t248[0], t303[r], x2[r])));
						let t304 = x13;
						x13 = R([vsubq_u32(x13[0], t248[0])]);
					}
				}
			}
		}
		t29 = R([vandq_u32(t29[0], live[0])]);
	}
	if any(&live) {
		if x7 {
			x32 = R([vbslq_u32(live[0], x13[0], x32[0])]);
			x33 = 0u32;
			loop {
				if !(x33 < 64u32) { break; }
				let t305 = shr64(x12, (x33 as u64) as u32);
				let t306 = splat(1u32);
				let t307: R<1> = R([vandq_u32(t305[0], t306[0])]);
				let t308 = eq64(cat_w(t307, Z1), splat64(0u64));
				let t309: R<1> = R([vandq_u32(live[0], t308[0])]);
				{
					let t310 = splat(24u32);
					let t311: R<1> = R([vaddq_u32(x9[0], t310[0])]);
					let t312: R<1> = R([vaddq_u32(t311[0], x32[0])]);
					let t313 = splat((x33 as u8) as u32);
					let t314 = words1(t312);
					stj_u8(t309, t313, |j| (x6 as *mut u8).add(t314[j] as usize * 1));
					let t315 = x32;
					x32 = R([vsubq_u32(x32[0], t309[0])]);
				}
				let t316 = x33;
				x33 = x33.wrapping_add(1u32);
			}
		}
		(*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], x10[r], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<2>; 1]))[0].0[r])));
		(*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x14[0], (*(core::ptr::addr_of_mut!(*x5) as *mut [R<1>; 1]))[0].0[0])]);
		(*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], x13[0], (*(core::ptr::addr_of_mut!(*x8) as *mut [R<1>; 1]))[0].0[0])]);
		let t317 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t317[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `intern_place`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1abf1badf47cabd(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32, x5: u32, x6: u32) {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x7: u32 = 0;
	let mut live = splat(u32::MAX);
	if ((x3) == (0u32)) {
		return;
	}
	x7 = x2;
	loop {
		if !(x7 < x2.wrapping_add(x3)) { break; }
		let t0 = if4f8b1f886891105(l, lid0, splat(u32::MAX), x0, 72u32, 8u32);
		let t1: u64 = (a0.wrapping_add((t0.wrapping_add(8u32.wrapping_mul(x7)) as u64) as usize) as *const u64).read_unaligned();
		icfec4711ccae5f52(l, lid0, splat(u32::MAX), x0, x1.wrapping_add(x7), t1);
		let t2 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	i6bb0d06247a0251e(l, lid0, splat(u32::MAX), x0, 56u32, x4.wrapping_add(x3));
	i6bb0d06247a0251e(l, lid0, splat(u32::MAX), x0, 40u32, x5.wrapping_add(x6));
	i6bb0d06247a0251e(l, lid0, splat(u32::MAX), x0, 32u32, x2.wrapping_add(x3));
}


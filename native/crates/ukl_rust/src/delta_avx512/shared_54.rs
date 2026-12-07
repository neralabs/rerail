//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wave_head_scan_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida6c76e55689cb6e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
			let t16 = i2ccd6b2f8c530d9c(l, lid0, live, x11, x14, x15, x24, x17, x18);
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
						let t25 = ice51ca79c6e3fbbc(l, lid0, splat(u32::MAX), x11, x14, x15, x24, x17);
						t23[j] = vgetq_lane_u32::<0>(t25[0]);
					}
					t21 = core::mem::transmute::<[u32; 16], R<1>>(t23);
				} else {
					t21 = ice51ca79c6e3fbbc(l, lid0, t19, x11, x14, x15, x24, x17);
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
			x26 = ib0bf20082a64e355(l, lid0, live, arg0, x11, x12, x13, x14, t29, x15, x16, t28, x17, x18, &mut x25);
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
						x63 = i53059f327fba6dd8(l, lid0, t417, arg0, x11, x12, x13, x14, t15.as_ptr(), x15, x16, x62, x17, x18);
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
									let t428 = i7be50a7baa4c0922(l, lid0, splat(u32::MAX), x11, x14, x15, x62, x17);
									t426[j] = vgetq_lane_u32::<0>(t428[0]);
								}
								t424 = core::mem::transmute::<[u32; 16], R<1>>(t426);
							} else {
								t424 = i7be50a7baa4c0922(l, lid0, t422, x11, x14, x15, x62, x17);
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
							x67 = i53059f327fba6dd8(l, lid0, t458, arg0, x11, x12, x13, x14, t15.as_ptr(), x15, x16, x66, x17, x18);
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
										let t468 = i7be50a7baa4c0922(l, lid0, splat(u32::MAX), x11, x14, x15, x66, x17);
										t466[j] = vgetq_lane_u32::<0>(t468[0]);
									}
									t464 = core::mem::transmute::<[u32; 16], R<1>>(t466);
								} else {
									t464 = i7be50a7baa4c0922(l, lid0, t462, x11, x14, x15, x66, x17);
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
							let t519 = i2ccd6b2f8c530d9c(l, lid0, splat(u32::MAX), x11, x14, x15, x68, x17, x18);
							t517[j] = vgetq_lane_u32::<0>(t519[0]);
						}
						t515 = core::mem::transmute::<[u32; 16], R<1>>(t517);
					} else {
						t515 = i2ccd6b2f8c530d9c(l, lid0, t512, x11, x14, x15, x68, x17, x18);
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
								let t528 = ice51ca79c6e3fbbc(l, lid0, splat(u32::MAX), x11, x14, x15, x68, x17);
								t526[j] = vgetq_lane_u32::<0>(t528[0]);
							}
							t524 = core::mem::transmute::<[u32; 16], R<1>>(t526);
						} else {
							t524 = ice51ca79c6e3fbbc(l, lid0, t522, x11, x14, x15, x68, x17);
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
					x70 = ib0bf20082a64e355(l, lid0, t512, arg0, x11, x12, x13, x14, t541, x15, x16, t540, x17, x18, &mut x69);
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
						x75 = ib0bf20082a64e355(l, lid0, t592, arg0, x11, x12, x13, x14, t596, x15, x16, t595, x17, x18, &mut x74);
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
								let t615 = i2ccd6b2f8c530d9c(l, lid0, splat(u32::MAX), x11, x14, x15, x73, x17, x18);
								t613[j] = vgetq_lane_u32::<0>(t615[0]);
							}
							t611 = core::mem::transmute::<[u32; 16], R<1>>(t613);
						} else {
							t611 = i2ccd6b2f8c530d9c(l, lid0, t592, x11, x14, x15, x73, x17, x18);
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
									let t624 = ice51ca79c6e3fbbc(l, lid0, splat(u32::MAX), x11, x14, x15, x73, x17);
									t622[j] = vgetq_lane_u32::<0>(t624[0]);
								}
								t620 = core::mem::transmute::<[u32; 16], R<1>>(t622);
							} else {
								t620 = ice51ca79c6e3fbbc(l, lid0, t618, x11, x14, x15, x73, x17);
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
									let t633 = ica7d1e473efea0c4(l, lid0, splat(u32::MAX), x11, x14, x15, x73, x17, x18);
									t631[j] = vgetq_lane_u32::<0>(t633[0]);
								}
								t629 = core::mem::transmute::<[u32; 16], R<1>>(t631);
							} else {
								t629 = ica7d1e473efea0c4(l, lid0, t628, x11, x14, x15, x73, x17, x18);
							}
							let t634 = splat(x71);
							let t635: R<1> = R([vceqq_u32(t629[0], t634[0])]);
							let t636: R<1> = R([vandq_u32(t628[0], t635[0])]);
							if any(&t636) {
								let t637 = i279b9381350a0f09(l, lid0, t636, arg0, x11, x12, x13, x14, t15.as_ptr(), x15, x16, x73, x17, x18);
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
							x80 = ib0bf20082a64e355(l, lid0, t687, arg0, x11, x12, x13, x14, t691, x15, x16, t690, x17, x18, &mut x79);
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
										let t732 = ica7d1e473efea0c4(l, lid0, splat(u32::MAX), x11, x14, x15, x78, x17, x18);
										t730[j] = vgetq_lane_u32::<0>(t732[0]);
									}
									t728 = core::mem::transmute::<[u32; 16], R<1>>(t730);
								} else {
									t728 = ica7d1e473efea0c4(l, lid0, t727, x11, x14, x15, x78, x17, x18);
								}
								let t733 = splat(x71);
								let t734: R<1> = R([vceqq_u32(t728[0], t733[0])]);
								let mut t735 = Z1;
								let t736: R<1> = R([vandq_u32(t727[0], t734[0])]);
								let t737: R<1> = R([vbicq_u32(t727[0], t734[0])]);
								if any(&t736) {
									let t738 = i279b9381350a0f09(l, lid0, t736, arg0, x11, x12, x13, x14, t15.as_ptr(), x15, x16, x78, x17, x18);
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
											let t790 = i2ccd6b2f8c530d9c(l, lid0, splat(u32::MAX), x11, x14, x15, x78, x17, x18);
											t788[j] = vgetq_lane_u32::<0>(t790[0]);
										}
										t786 = core::mem::transmute::<[u32; 16], R<1>>(t788);
									} else {
										t786 = i2ccd6b2f8c530d9c(l, lid0, t785, x11, x14, x15, x78, x17, x18);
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
												let t799 = ice51ca79c6e3fbbc(l, lid0, splat(u32::MAX), x11, x14, x15, x78, x17);
												t797[j] = vgetq_lane_u32::<0>(t799[0]);
											}
											t795 = core::mem::transmute::<[u32; 16], R<1>>(t797);
										} else {
											t795 = ice51ca79c6e3fbbc(l, lid0, t793, x11, x14, x15, x78, x17);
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

/// `consolidate_rowsout_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida732482aadc73b4(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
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
		let t11 = i20f84c9e63179739(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = i9f1df5d194b99a0f(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = ib27b4457c0149f1e(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = iafa774092d0910a3(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t21: R<1> = R([vcltq_u32(t0[0], t20[0])]);
		let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
		if any(&t22) {
			i0b6ea5396992ff1d(l, lid0, t22, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x10);
			i9cdeaafaa7465984(l, lid0, t22, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x10);
		}
		let t23 = i73380b2fb1bbd127(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t24 = ix_on(live, t13);
		let t25 = ld_u32((t23.as_ptr() as *const u8) as *const u8, t24, 216);
		let t26 = i73380b2fb1bbd127(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t27 = ix_on(live, t13);
		let t28 = ld_u32((t26.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t27, 216);
		let t29: R<1> = R([vaddq_u32(t25[0], t28[0])]);
		let t30 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t31: R<1> = R([vmulq_u32(t29[0], t30[0])]);
		let t32: R<1> = R([vcltq_u32(t0[0], t31[0])]);
		let t33: R<1> = R([vandq_u32(live[0], t32[0])]);
		if any(&t33) {
			let t34 = i99f166f8ee1450ae(l, lid0, t33, t11.as_ptr() as *const u8, 0u32, x13);
			i1335a02def11dddb(l, lid0, t33, x13, t19.as_ptr() as *const u8, 0u32, t34.as_ptr() as *const u8, 0u32, x10);
		}
		let t35 = ix_on(live, t13);
		let t36 = ld_u64((t11.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t35, 48);
		let t37 = i74984a7de449e320(l, lid0, live, t36);
		let t38 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t39 = i385733f61a2e9b05(l, lid0, live, t38);
		let t40: R<1> = R([vmulq_u32(t37[0], t39[0])]);
		let t41: R<1> = R([vcltq_u32(t0[0], t40[0])]);
		let t42: R<1> = R([vandq_u32(live[0], t41[0])]);
		if any(&t42) {
			let t43 = i99f166f8ee1450ae(l, lid0, t42, t11.as_ptr() as *const u8, 0u32, x13);
			let t44 = bits(&t42);
			if t44.count_ones() <= 2 {
				let mut t45 = t44;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46: *const u8 = ((t11.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
					let t47: *const u8 = ((t43.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(312));
					ib772f7f6ddff1bdd(l, lid0, t46, x13, t47, x10.wrapping_add(j as u32));
				}
			} else {
				i791a63b696bb1918(l, lid0, t42, t11.as_ptr() as *const u8, 0u32, x13, t43.as_ptr() as *const u8, 0u32, x10);
			}
		}
	}
}

/// `ukl_min`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idac1e0f63776b4cc(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vcltq_u32(x0[0], x1[0])]);
	let mut t1 = Z1;
	let t2: R<1> = R([vandq_u32(live[0], t0[0])]);
	let t3: R<1> = R([vbicq_u32(live[0], t0[0])]);
	{
		t1 = R([vbslq_u32(t2[0], x0[0], t1[0])]);
	}
	{
		t1 = R([vbslq_u32(t3[0], x1[0], t1[0])]);
	}
	res = t1;
	return res;
}

/// `own_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idac4477b569f652c(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(24u64 as usize) as *const u8, t1, 120);
	let t3: R<1> = R([vtstq_u32(t2[0], t2[0])]);
	let mut t4 = Z2;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 120);
		let t9 = ix_on(t5, t0);
		let t10 = ld_u32(x0b.wrapping_add(20u64 as usize) as *const u8, t9, 120);
		let t11 = splat(4u32);
		let t12: R<1> = R([vmulq_u32(t11[0], x1[0])]);
		let t13: R<1> = R([vaddq_u32(t10[0], t12[0])]);
		let t14: R<1> = R([t13[0]]);
		let t15 = t8 + cat_w(t14, Z1);
		let t16 = lda_u32(t15, t5);
		let t17 = i231739c9ccc8d75f(l, lid0, t5, x0b.wrapping_add(32u64 as usize), x0i, t16, x2);
		t4 = R(core::array::from_fn(|r| vbslq_u32(t5[0], t17[r], t4[r])));
	}
	if any(&t6) {
		let t18 = ix_on(t6, t0);
		let t19 = ld_u64(x0b as *const u8, t18, 120);
		let t20 = ix_on(t6, t0);
		let t21 = ld_u32(x0b.wrapping_add(16u64 as usize) as *const u8, t20, 120);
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

/// `shape_ix_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idaf11e0ce7804221(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	let t1: R<1> = R([vmulq_u32(x1[0], t0[0])]);
	let t2 = splat(64u32);
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	let t4 = splat(4u32);
	let t5: R<1> = R([vaddq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([t5[0]]);
	let t7 = x0 + cat_w(t6, Z1);
	res = lda_u32(t7, live);
	return res;
}

/// `wv_next`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb067ffc786e3db7(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(2u32);
	let t1: R<1> = R([vceqq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	if any(&t2) {
		let t3: R<1>;
		let t4 = bits(&t2);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
			let t6 = core::mem::transmute::<R<1>, [u32; 16]>(x2);
			let t7 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t8 = [0u32; 16];
			let mut t9 = t4;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i3f69060f908daa37(l, lid0, splat(u32::MAX), ((t5[16 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, t6[j], t7[j]);
				t8[j] = vgetq_lane_u32::<0>(t10[0]);
			}
			t3 = core::mem::transmute::<[u32; 16], R<1>>(t8);
		} else {
			t3 = i4cd3f952feb2586f(l, lid0, t2, x0, x2, x3);
		}
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t11 = splat(3u32);
		let t12: R<1> = R([vceqq_u32(x1[0], t11[0])]);
		let t13: R<1> = R([vandq_u32(live[0], t12[0])]);
		if any(&t13) {
			let t14 = splat(1u32);
			let t15: R<1> = R([vaddq_u32(x3[0], t14[0])]);
			let t16: R<1>;
			let t17 = bits(&t13);
			if t17.count_ones() <= 2 {
				let t18 = core::mem::transmute::<R<2>, [u32; 32]>(x0);
				let mut t19 = [0u32; 16];
				let mut t20 = t17;
				while t20 != 0 {
					let j = t20.trailing_zeros() as usize;
					t20 &= t20 - 1;
					let t21 = i3c46e1469933f40d(l, lid0, splat(u32::MAX), ((t18[16 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8);
					t19[j] = t21;
				}
				t16 = core::mem::transmute::<[u32; 16], R<1>>(t19);
			} else {
				t16 = i603cbd761f180792(l, lid0, t13, x0);
			}
			let t22: R<1> = R([vcltq_u32(t15[0], t16[0])]);
			let mut t23 = Z1;
			let t24: R<1> = R([vandq_u32(t13[0], t22[0])]);
			let t25: R<1> = R([vbicq_u32(t13[0], t22[0])]);
			{
				let t26: R<1> = R([vaddq_u32(x3[0], t14[0])]);
				t23 = R([vbslq_u32(t24[0], t26[0], t23[0])]);
			}
			{
				let t27 = splat(4294967295u32);
				t23 = R([vbslq_u32(t25[0], t27[0], t23[0])]);
			}
			res = R([vbslq_u32(t13[0], t23[0], res[0])]);
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		if any(&live) {
			let t28 = splat(4294967295u32);
			res = R([vbslq_u32(live[0], t28[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `merge_xpasses_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb15ea7e59d67d17(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
	let mut x15 = Z1;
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
		let t11 = i20f84c9e63179739(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = i9f1df5d194b99a0f(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = ib27b4457c0149f1e(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = ix_on(live, t13);
		let t21 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t20, 64);
		let t22 = iafa774092d0910a3(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		x15 = i6531413071c4047c(l, lid0, live, t21, 24u32, t22);
		let t23: R<1> = R([vcltq_u32(t0[0], x15[0])]);
		let t24: R<1> = R([vandq_u32(live[0], t23[0])]);
		if any(&t24) {
			let t25 = i951cd31b1ec4a04a(l, lid0, t24, t16.as_ptr() as *const u8, 0u32);
			let t26 = ix_on(t24, t13);
			let t27 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t26, 64);
			let t28 = ix_on(t24, t13);
			let t29 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t28, 64);
			let t30 = ix_on(t24, t13);
			let t31 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t30, 64);
			let t32 = ix_on(t24, t13);
			let t33 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t32, 64);
			let t34: R<1>;
			let t35 = bits(&t24);
			if t35.count_ones() <= 2 {
				let mut t36 = [0u32; 16];
				let mut t37 = t35;
				while t37 != 0 {
					let j = t37.trailing_zeros() as usize;
					t37 &= t37 - 1;
					let t38: *const u8 = ((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t39 = i31094903b6b44f74(l, lid0, splat(u32::MAX), t38);
					t36[j] = t39;
				}
				t34 = core::mem::transmute::<[u32; 16], R<1>>(t36);
			} else {
				t34 = iafa774092d0910a3(l, lid0, t24, t16.as_ptr() as *const u8, 0u32);
			}
			let t40 = bits(&t24);
			if t40.count_ones() <= 2 {
				let t41 = core::mem::transmute::<R<2>, [u32; 32]>(t27);
				let t42 = core::mem::transmute::<R<2>, [u32; 32]>(t29);
				let t43 = core::mem::transmute::<R<1>, [u32; 16]>(t31);
				let t44 = core::mem::transmute::<R<1>, [u32; 16]>(t33);
				let t45 = core::mem::transmute::<R<1>, [u32; 16]>(t34);
				let mut t46 = t40;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47: *const u8 = ((t25.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
					ic391731326a70e7b(l, lid0, t47, ((t41[16 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8, 24u32, ((t42[16 + j] as u64) << 32 | t42[j] as u64) as usize as *const u8, t43[j], t44[j], t45[j], x10.wrapping_add(j as u32));
				}
			} else {
				i6a932a09aea4f183(l, lid0, t24, t25.as_ptr() as *const u8, 0u32, t27, 24u32, t29, t31, t33, t34, x10);
			}
		}
		let t48: R<1> = R([vbicq_u32(live[0], t23[0])]);
		if any(&t48) {
			let t49 = i99f166f8ee1450ae(l, lid0, t48, t11.as_ptr() as *const u8, 0u32, x13);
			let t50 = i90ca076c0962a76e(l, lid0, t48, t19.as_ptr() as *const u8, 0u32, t49.as_ptr() as *const u8, 0u32, x13);
			let t51 = ix_on(t48, t13);
			let t52 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t51, 64);
			let t53 = ix_on(t48, t13);
			let t54 = ld_u64((t19.as_ptr() as *const u8) as *const u8, t53, 104);
			let t55 = ix_on(t48, t13);
			let t56 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t55, 104);
			let t57 = ix_on(t48, t13);
			let t58 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t57, 104);
			let t59 = i73380b2fb1bbd127(l, lid0, t48, t11.as_ptr() as *const u8, 0u32);
			let t60 = ix_on(t48, t13);
			let t61 = ld_u32((t59.as_ptr() as *const u8) as *const u8, t60, 216);
			let t62 = i73380b2fb1bbd127(l, lid0, t48, t11.as_ptr() as *const u8, 0u32);
			let t63 = ix_on(t48, t13);
			let t64 = ld_u32((t62.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t63, 216);
			let t65: R<1> = R([vaddq_u32(t61[0], t64[0])]);
			let t66: R<1>;
			let t67 = bits(&t48);
			if t67.count_ones() <= 2 {
				let mut t68 = [0u32; 16];
				let mut t69 = t67;
				while t69 != 0 {
					let j = t69.trailing_zeros() as usize;
					t69 &= t69 - 1;
					let t70: *const u8 = ((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t71 = ibb398414e703c345(l, lid0, splat(u32::MAX), t70);
					t68[j] = t71;
				}
				t66 = core::mem::transmute::<[u32; 16], R<1>>(t68);
			} else {
				t66 = iea67eccbc5506dda(l, lid0, t48, t16.as_ptr() as *const u8, 0u32);
			}
			let t72: R<1> = R([vmulq_u32(t65[0], t66[0])]);
			let t73: R<1> = R([vsubq_u32(t0[0], x15[0])]);
			ib324a745601ff628(l, lid0, t48, t50.as_ptr() as *const u8, 0u32, t52, 32u32, t54, t56, t58, t72, t73);
		}
	}
}

/// `runs_len`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb16c44b2d552bb4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x1 = (x0.wrapping_add(336usize) as *const u32).read_unaligned();
	x2 = (x0.wrapping_add(332usize) as *const u32).read_unaligned();
	let t0: u32;
	if ((x1) < (x2)) {
		t0 = x1;
	} else {
		t0 = x2;
	}
	res = t0;
	return res;
}

/// `ch_fn_f`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb2fdb2ca82903be(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat64(x0 as usize as u64);
	let t1 = splat(1u32);
	let t2 = i3e91ac5fac0f36e0(l, lid0, live, t0, x1, t1);
	let t3 = splat(255u32);
	res = R([vandq_u32(t2[0], t3[0])]);
	return res;
}

/// `merge_passes_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb58cdd64753b330(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
	let [mut x12_16, mut x12_20] = [Z1; 2];
	let mut x12_0 = Z2;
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
		let t11 = i20f84c9e63179739(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = i9f1df5d194b99a0f(l, lid0, live, t12, t15);
		let t17 = ix_on(live, t13);
		x12_0 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t17, 64);
		let t18 = addrs_w(x12_0, live);
		let t19 = ix_on(live, t13);
		x12_16 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(16) as *const u8, t19, 64);
		let t20 = ix_on(live, t13);
		x12_20 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(20) as *const u8, t20, 64);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t21 = ix_on(live, t13);
		let t22 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t21, 48);
		i9e080d0ad6fe812d(l, lid0, live, t11.as_ptr() as *const u8, 0u32, x12_0, 12u32, x12_0, x12_16, x12_20, t22, x10);
	}
}

/// `layer_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb9eb35dcb1b2178(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> [[u8; 80]; 16] {
	let mut x3 = [[0u8; 80]; 16];
	let mut x2: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: [[u8; 80]; 16] = [[0u8; 80]; 16];
	if !any(&live) { return res; }
	x2 = i23fa898e87babca6(l, lid0, live, x0, x1);
	let t0 = i3190d2aeec91e013(l, lid0, live, x0);
	let t1 = splat64(t0 as usize as u64);
	let t2 = iota(0u32);
	let t3 = words1(t2);
	stj_u64(live, t1, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(72u64 as usize) as *mut u8).add(t3[j] as usize * 80));
	let t4 = i9d717b69ec7f538a(l, lid0, live, x2);
	if t4 {
		let t5 = splat(if 1i32 != 0 { 1 } else { 0 });
		let t6 = words1(t2);
		stj_u8(live, t5, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *mut u8).add(t6[j] as usize * 80));
		let t7 = splat64(x2 as usize as u64);
		let t8 = words1(t2);
		stj_u64(live, t7, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t8[j] as usize * 80));
		let t9 = splat64(x2 as usize as u64);
		let t10 = words1(t2);
		stj_u64(live, t9, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t10[j] as usize * 80));
		let t11 = splat64(x2 as usize as u64);
		let t12 = words1(t2);
		stj_u64(live, t11, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t12[j] as usize * 80));
		let t13 = i62d8bbccd25488cd(l, lid0, live, x2);
		let t14 = splat(t13);
		let t15 = words1(t2);
		stj_u32(live, t14, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *mut u8).add(t15[j] as usize * 80));
		let t16 = ix_on(live, t2);
		let t17 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t16, 80);
		let t18 = splat64(x0 as usize as u64);
		let t19 = i43b1945caa0dc020(l, lid0, live, t18, t17);
		let t20 = words1(t2);
		stj_u32(live, t19, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t20[j] as usize * 80));
		let t21 = ix_on(live, t2);
		let t22 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t21, 80);
		let t23 = idb16c44b2d552bb4(l, lid0, live, x2);
		let t24 = splat(t23);
		let t25: R<1> = R([vaddq_u32(t22[0], t24[0])]);
		let t26 = words1(t2);
		stj_u32(live, t25, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t26[j] as usize * 80));
		let t27 = splat((x2.wrapping_add(344usize) as *const u32).read_unaligned());
		let t28 = words1(t2);
		stj_u32(live, t27, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t28[j] as usize * 80));
		let t29 = splat((x2.wrapping_add(348usize) as *const u32).read_unaligned());
		let t30 = words1(t2);
		stj_u32(live, t29, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t30[j] as usize * 80));
		let t31 = splat64(x2.wrapping_add(344usize).wrapping_add(48usize) as usize as u64);
		let t32 = words1(t2);
		stj_u64(live, t31, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t32[j] as usize * 80));
		let t33 = splat64(0u64);
		let t34 = words1(t2);
		stj_u64(live, t33, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t34[j] as usize * 80));
		let t35 = Z1;
		let t36 = words1(t2);
		stj_u32(live, t35, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t36[j] as usize * 80));
		for j in 0..16 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
		return res;
	}
	let t37 = splat(if 0i32 != 0 { 1 } else { 0 });
	let t38 = words1(t2);
	stj_u8(live, t37, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize) as *mut u8).add(t38[j] as usize * 80));
	let t39 = splat64(x2.wrapping_add((x2.wrapping_add(336usize) as *const u64).read_unaligned() as usize) as usize as u64);
	let t40 = words1(t2);
	stj_u64(live, t39, |j| ((x3.as_mut_ptr() as *const u8) as *mut u8).add(t40[j] as usize * 80));
	let t41 = splat64(x2.wrapping_add((x2.wrapping_add(344usize) as *const u64).read_unaligned() as usize) as usize as u64);
	let t42 = words1(t2);
	stj_u64(live, t41, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t42[j] as usize * 80));
	let t43 = splat64(x2.wrapping_add((x2.wrapping_add(352usize) as *const u64).read_unaligned() as usize) as usize as u64);
	let t44 = words1(t2);
	stj_u64(live, t43, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t44[j] as usize * 80));
	let t45 = ix_on(live, t2);
	let t46 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t45, 80);
	let t47 = i802454d4e888592b(l, lid0, live, t46);
	let t48 = words1(t2);
	stj_u32(live, t47, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t48[j] as usize * 80));
	let t49 = splat((x2.wrapping_add(444usize) as *const u32).read_unaligned());
	let t50 = words1(t2);
	stj_u32(live, t49, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t50[j] as usize * 80));
	let t51 = ix_on(live, t2);
	let t52 = ld_u32((x3.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t51, 80);
	let t53 = Z1;
	let t54: R<1> = R([vcneq_u32(t52[0], t53[0])]);
	let t55 = splat(if (x2.wrapping_add(392usize) as *const u64).read_unaligned() != 0u64 { u32::MAX } else { 0 });
	let t56: R<1> = R([vandq_u32(t54[0], t55[0])]);
	let mut t57 = Z2;
	let t58: R<1> = R([vandq_u32(live[0], t56[0])]);
	let t59: R<1> = R([vbicq_u32(live[0], t56[0])]);
	{
		let t60 = splat64(x2.wrapping_add((x2.wrapping_add(392usize) as *const u64).read_unaligned() as usize) as usize as u64);
		t57 = R(core::array::from_fn(|r| vbslq_u32(t58[0], t60[r], t57[r])));
	}
	{
		let t61 = splat64(0u64);
		t57 = R(core::array::from_fn(|r| vbslq_u32(t59[0], t61[r], t57[r])));
	}
	let t62 = words1(t2);
	stj_u64(live, t57, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t62[j] as usize * 80));
	let t63 = if298084b9426c423(l, lid0, live, x2);
	let t64 = splat(t63);
	let t65 = words1(t2);
	stj_u32(live, t64, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *mut u8).add(t65[j] as usize * 80));
	let t66 = ix_on(live, t2);
	let t67 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t66, 80);
	let t68 = t67 + splat64(4u64);
	let t69 = lda_u32(t68, live);
	let t70 = splat(64u32);
	let t71: R<1> = R([vandq_u32(t69[0], t70[0])]);
	let t72: R<1> = R([vcneq_u32(t71[0], t53[0])]);
	let mut t73 = Z1;
	let t74: R<1> = R([vandq_u32(live[0], t72[0])]);
	let t75: R<1> = R([vbicq_u32(live[0], t72[0])]);
	if any(&t74) {
		let t76 = ix_on(t74, t2);
		let t77 = ld_u64((x3.as_mut_ptr() as *const u8) as *const u8, t76, 80);
		let t78 = t77 + splat64(208u64);
		let t79 = lda_u32(t78, t74);
		t73 = R([vbslq_u32(t74[0], t79[0], t73[0])]);
	}
	{
		let t80 = splat(4294967295u32);
		t73 = R([vbslq_u32(t75[0], t80[0], t73[0])]);
	}
	let t81 = words1(t2);
	stj_u32(live, t73, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *mut u8).add(t81[j] as usize * 80));
	let t82 = splat((x2.wrapping_add(432usize) as *const u32).read_unaligned());
	let t83 = words1(t2);
	stj_u32(live, t82, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(56u64 as usize) as *mut u8).add(t83[j] as usize * 80));
	let t84 = splat((x2.wrapping_add(436usize) as *const u32).read_unaligned());
	let t85 = words1(t2);
	stj_u32(live, t84, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(60u64 as usize) as *mut u8).add(t85[j] as usize * 80));
	let t86 = splat64(x2.wrapping_add(432usize).wrapping_add(48usize) as usize as u64);
	let t87 = words1(t2);
	stj_u64(live, t86, |j| ((x3.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t87[j] as usize * 80));
	for j in 0..16 { { res[j] = (((x3.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
	return res;
}

/// `state_first`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idbb809a84ca2e689(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: R<2>) -> R<1> {
	let mut x4 = [[0u8; 208]; 16];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x0 as usize as u64);
	let t1 = splat(x1);
	let t2 = i41ff470613f9dc09(l, lid0, live, t0, t1, x2, x3);
	let t3 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t3[j] != 0 { core::ptr::copy(((t2.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
	res = i73db4e1a9f328985(l, lid0, live, x4.as_mut_ptr() as *const u8, 0u32);
	return res;
}

/// `span_at`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idbd574e8f70b9cd0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = ((x1 & (!x2.wrapping_sub(1u32))) as i64).wrapping_add(((x0.wrapping_add((x1 as u64) as usize) as *const i32).read_unaligned() as i64).wrapping_mul(x2 as i64)) as u32;
	return res;
}

/// `layer_kills`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idbd867a245bca7d3(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<1>) -> R<1> {
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 6];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i17ca2dbdc74675fe(l, lid0, live, x0b, x0i, x1);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vceqq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4 = iota(x0i);
		let t5 = ix_on(live, t4);
		let t6 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t5, 80);
		let t7: R<1>;
		let t8 = bits(&live);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 32]>(t6);
			let mut t10 = [0u32; 16];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t9[16 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8);
				t10[j] = t12;
			}
			t7 = core::mem::transmute::<[u32; 16], R<1>>(t10);
		} else {
			t7 = i802454d4e888592b(l, lid0, live, t6);
		}
		let t13 = ix_on(live, t4);
		let t14 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t13, 80);
		let t15: R<2>;
		let t16 = bits(&live);
		if t16.count_ones() <= 2 {
			let t17 = core::mem::transmute::<R<2>, [u32; 32]>(t14);
			let t18 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t19 = [0u32; 32];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), ((t17[16 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, t18[j], 5u32);
				t19[j] = vgetq_lane_u32::<0>(t21[0]);
				t19[16 + j] = vgetq_lane_u32::<0>(t21[1]);
			}
			t15 = core::mem::transmute::<[u32; 32], R<2>>(t19);
		} else {
			let t22 = splat(5u32);
			t15 = ifcc406ae282bdf4e(l, lid0, live, t14, x3, t22);
		}
		let t23: R<1> = R([t15[0]]);
		x4 = R([vaddq_u32(t7[0], t23[0])]);
		let t24 = ix_on(live, t4);
		let t25 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t24, 80);
		let t26: R<2>;
		let t27 = bits(&live);
		if t27.count_ones() <= 2 {
			let t28 = core::mem::transmute::<R<2>, [u32; 32]>(t25);
			let t29 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
			let mut t30 = [0u32; 32];
			let mut t31 = t27;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), ((t28[16 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j], 3u32);
				t30[j] = vgetq_lane_u32::<0>(t32[0]);
				t30[16 + j] = vgetq_lane_u32::<0>(t32[1]);
			}
			t26 = core::mem::transmute::<[u32; 32], R<2>>(t30);
		} else {
			let t33 = splat(3u32);
			t26 = ifcc406ae282bdf4e(l, lid0, live, t25, x3, t33);
		}
		x5 = R([t26[0]]);
		x6 = x4;
		x7 = R([vaddq_u32(x4[0], x5[0])]);
		let mut t34 = live;
		loop {
			let t35: R<1> = R([vcltq_u32(x6[0], x7[0])]);
			t34 = R([vandq_u32(t34[0], t35[0])]);
			if !any(&t34) { break; }
			let t36: R<1> = R([vaddq_u32(x6[0], x7[0])]);
			x8 = R([vshlq_u32(t36[0], vdupq_n_s32(-1))]);
			let t37 = ix_on(t34, t4);
			let t38 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t37, 80);
			i08f10f040bc01b3c(l, lid0, t34, t38, 1u32);
			let t39 = ix_on(t34, t4);
			let t40 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t39, 80);
			let t41: R<2>;
			let t42 = bits(&t34);
			if t42.count_ones() <= 2 {
				let t43 = core::mem::transmute::<R<2>, [u32; 32]>(t40);
				let t44 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
				let mut t45 = [0u32; 32];
				let mut t46 = t42;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), ((t43[16 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8, t44[j], 1u32);
					t45[j] = vgetq_lane_u32::<0>(t47[0]);
					t45[16 + j] = vgetq_lane_u32::<0>(t47[1]);
				}
				t41 = core::mem::transmute::<[u32; 32], R<2>>(t45);
			} else {
				let t48 = splat(1u32);
				t41 = ifcc406ae282bdf4e(l, lid0, t34, t40, x8, t48);
			}
			let t49: R<1> = R([t41[0]]);
			let t50: R<1> = R([vcltq_u32(t49[0], x2[0])]);
			let t51: R<1> = R([vandq_u32(t34[0], t50[0])]);
			{
				let t52 = splat(1u32);
				let t53: R<1> = R([vaddq_u32(x8[0], t52[0])]);
				x6 = R([vbslq_u32(t51[0], t53[0], x6[0])]);
			}
			let t54: R<1> = R([vbicq_u32(t34[0], t50[0])]);
			{
				x7 = R([vbslq_u32(t54[0], x8[0], x7[0])]);
			}
		}
		let t55: R<1> = R([vaddq_u32(x4[0], x5[0])]);
		let t56: R<1> = R([vcltq_u32(x6[0], t55[0])]);
		let t57: R<1> = R([vandq_u32(live[0], t56[0])]);
		let mut t58: R<1> = t56;
		if any(&t57) {
			let t59 = ix_on(t57, t4);
			let t60 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t59, 80);
			let t61: R<2>;
			let t62 = bits(&t57);
			if t62.count_ones() <= 2 {
				let t63 = core::mem::transmute::<R<2>, [u32; 32]>(t60);
				let t64 = core::mem::transmute::<R<1>, [u32; 16]>(x6);
				let mut t65 = [0u32; 32];
				let mut t66 = t62;
				while t66 != 0 {
					let j = t66.trailing_zeros() as usize;
					t66 &= t66 - 1;
					let t67 = i5b1c99225d1588e5(l, lid0, splat(u32::MAX), ((t63[16 + j] as u64) << 32 | t63[j] as u64) as usize as *const u8, t64[j], 1u32);
					t65[j] = vgetq_lane_u32::<0>(t67[0]);
					t65[16 + j] = vgetq_lane_u32::<0>(t67[1]);
				}
				t61 = core::mem::transmute::<[u32; 32], R<2>>(t65);
			} else {
				let t68 = splat(1u32);
				t61 = ifcc406ae282bdf4e(l, lid0, t57, t60, x6, t68);
			}
			let t69: R<1> = R([t61[0]]);
			let t70: R<1> = R([vceqq_u32(t69[0], x2[0])]);
			t58 = R([vbslq_u32(t57[0], t70[0], t58[0])]);
		}
		res = R([vbslq_u32(live[0], t58[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ch_fn_swap`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idbefb54a0955186d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let t0 = i620aca10881b087b(l, lid0, live, x0, x1, 1u32);
	res = (t0.wrapping_shr(16u32 as u32) & 1u32) != 0u32;
	return res;
}

/// `col_val`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc02e0ed499a2234(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	res = (((x0.wrapping_add((x1.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned() as u64) | ((x0.wrapping_add((x1.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32)) as i64;
	return res;
}

/// `ch_part_counted`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc19dbed593e3931(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> bool {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = ib0e24b87f2ca8428(l, lid0, live, x0, x1);
	x2 = ((x0.wrapping_add((t0.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() & 234881024u32).wrapping_shr(25u32 as u32);
	x3 = (x0.wrapping_add((x1.wrapping_add(20u32) as u64) as usize) as *const u32).read_unaligned();
	let mut t1: bool = x3 == 3u32;
	if !t1 {
		t1 = x3 == 5u32;
	}
	let mut t2: bool = t1;
	if !t2 {
		t2 = x2 == 3u32;
	}
	let mut t3: bool = t2;
	if !t3 {
		t3 = x2 == 4u32;
	}
	res = t3;
	return res;
}

/// `st_agg_op`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc400aaf1ce8a1b9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = ((x0.wrapping_add((x1.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() & 234881024u32).wrapping_shr(25u32 as u32);
	return res;
}


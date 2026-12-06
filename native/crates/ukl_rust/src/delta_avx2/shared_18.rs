//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wave_head_window_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i43e20fdb0ae87d62(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x22: [R<1>; 6] = [Z1; 6];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: *const u8 = core::ptr::null();
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x37: u64 = 0;
	let [mut x23, mut x24, mut x25, mut x26, mut x34, mut x35, mut x36, mut x38, mut x39, mut x42, mut x44, mut x45] = [Z1; 12];
	let [mut x27, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x40, mut x41, mut x43, mut x46, mut x47] = [Z2; 12];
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
		x17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(17u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x18 = (arg2 as *const u32).read_unaligned();
		x19 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
		x20 = (arg2.wrapping_add(8usize) as *const u32).read_unaligned();
		let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = ie9b6294900e29a40(l, lid0, live, arg1, t11, t12, 5u32, x19, 2u32, t13);
		let t15 = t14.as_ptr();
		x23 = ie8bafc4e07baeee7(l, lid0, live, arg0, x11, x12, x13, x14, t15, x15, x16, t0, x18, x19, &mut x22);
		let t16 = splat(4294967295u32);
		let t17: R<1> = R([vceqq_u32(x23[0], t16[0])]);
		let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
		{
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		if any(&live) {
			x24 = x22[1];
			x25 = x22[0];
			x26 = i2566268ce603d243(l, lid0, live, x16, x23);
			let t19 = i2566268ce603d243(l, lid0, live, x16, x23);
			let t20 = splat(1u32);
			let t21: R<1> = R([vaddq_u32(x24[0], t20[0])]);
			let t22 = splat(8u32);
			let t23: R<1> = R([vmulq_u32(t22[0], t21[0])]);
			let t24: R<1> = R([vaddq_u32(t19[0], t23[0])]);
			let t25 = ix_on(live, t24);
			x27 = ld_u64(x16 as *const u8, t25, 1);
			let t26: R<1> = R([x27[0]]);
			let t27 = i3454b666cfa3062e(l, lid0, live, x16, x23, 1u32);
			let t28 = ix_on(live, t27);
			let t29 = ld_u32(x16 as *const u8, t28, 1);
			let t30 = sx64(t29);
			let t31: R<1> = R([t26[0]]);
			x28 = cat_w(t31, Z1) + t30;
			let t32 = shr64(x27, 32u64 as u32);
			let t33: R<1> = R([t32[0]]);
			let t34 = i3454b666cfa3062e(l, lid0, live, x16, x23, 2u32);
			let t35 = ix_on(live, t34);
			let t36 = ld_u32(x16 as *const u8, t35, 1);
			let t37 = sx64(t36);
			let t38: R<1> = R([t33[0]]);
			x29 = cat_w(t38, Z1) + t37;
			let t39 = i2566268ce603d243(l, lid0, live, x16, x23);
			let t40 = splat(5u32);
			let t41: R<1> = R([vaddq_u32(x24[0], t40[0])]);
			let t42: R<1> = R([vmulq_u32(t22[0], t41[0])]);
			let t43: R<1> = R([vaddq_u32(t39[0], t42[0])]);
			let t44 = ix_on(live, t43);
			let t45 = ld_u64(x16 as *const u8, t44, 1);
			let t46: R<1> = R([t45[0]]);
			x30 = cat_w(lo(t46), Z1);
			let t47 = i2566268ce603d243(l, lid0, live, x16, x23);
			let t48 = splat(2u32);
			let t49: R<1> = R([vaddq_u32(x24[0], t48[0])]);
			let t50: R<1> = R([vmulq_u32(t22[0], t49[0])]);
			let t51: R<1> = R([vaddq_u32(t47[0], t50[0])]);
			let t52 = ix_on(live, t51);
			x31 = ld_u64(x16 as *const u8, t52, 1);
			let t53 = splat64(0i64 as u64);
			x33 = t53;
			let t54 = i3454b666cfa3062e(l, lid0, live, x16, x23, 3u32);
			let t55 = ix_on(live, t54);
			let t56 = ld_u32(x16 as *const u8, t55, 1);
			x34 = ib8e647faa0e778b5(l, lid0, live, x16, t56, x24, x25);
			let t57 = Z1;
			x35 = t57;
			let t58 = i3454b666cfa3062e(l, lid0, live, x16, x23, 3u32);
			let t59 = words1(t58);
			stj_u32(live, x34, |j| (x16 as *mut u8).add(t59[j] as usize * 1));
			let t60 = ifdc3e647ce911520(l, lid0, live, x20);
			if !(t60) {
				x32 = x28;
				x33 = i5323374fd293c9c9(l, lid0, live, x16, x34, x24);
			} else {
				x36 = id65af0c890cda92e(l, lid0, live, x17, x16, x26, x22[2], x24);
				let t61: R<1> = R([vcneq_u32(x36[0], t16[0])]);
				let t62 = splat(if x20 == 5u32 { u32::MAX } else { 0 });
				let t63: R<1> = R([vandq_u32(t61[0], t62[0])]);
				let t64: R<1> = R([vandq_u32(live[0], t63[0])]);
				if any(&t64) {
					let t65: R<1> = R([x31[0]]);
					i27e5aa44c51023d4(l, lid0, t64, x17, x36, t65);
				}
				let t66: R<1> = R([vceqq_u32(x36[0], t16[0])]);
				let t67: R<1> = R([vandq_u32(live[0], t66[0])]);
				if any(&t67) {
					let t68: R<1> = R([x31[0]]);
					let t69 = i4aca37ec4e8aac49(l, lid0, t67, x17, x16, x26, x22[2], x24, t68);
					x36 = R([vbslq_u32(t67[0], t69[0], x36[0])]);
				}
				let t70 = i6fdfea794f07005c(l, lid0, live, x17, x36, x25);
				let t71: R<1> = R([vaddq_u32(x36[0], t22[0])]);
				let t72 = i10464fd7240d0ad5(l, lid0, live, x17, 0u32);
				let t73 = splat(8u32.wrapping_mul(t72));
				let t74: R<1> = R([vaddq_u32(t71[0], t73[0])]);
				let t75 = splat(20u32);
				let t76: R<1> = R([vaddq_u32(t74[0], t75[0])]);
				let t77 = ix_on(live, t76);
				x38 = ld_u32(x17 as *const u8, t77, 1);
				x32 = x28 - x30;
				let t78: R<1> = R([x38[0]]);
				let t79 = cat_w(t78, Z1) - x32;
				let t80 = lt64s(x32, t79);
				let t81: R<1> = R([vandq_u32(live[0], t80[0])]);
				if any(&t81) {
					let t82 = ib118124ab9e8f8b3(l, lid0, t81, x17, x16, x26, x36, x25, x22[2], x24);
					x38 = R([vbslq_u32(t81[0], t82[0], x38[0])]);
				}
				x39 = x34;
				let mut t83 = live;
				loop {
					let t84: R<1> = R([vcneq_u32(x39[0], t57[0])]);
					t83 = R([vandq_u32(t83[0], t84[0])]);
					if !any(&t83) { break; }
					let t85: R<2>;
					let t86 = bits(&t83);
					if t86.count_ones() <= 2 {
						let t87 = core::mem::transmute::<R<1>, [u32; 8]>(x39);
						let t88 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
						let mut t89 = [0u32; 16];
						let mut t90 = t86;
						while t90 != 0 {
							let j = t90.trailing_zeros() as usize;
							t90 &= t90 - 1;
							let t91 = i474a90082156f088(l, lid0, x16, t87[j], t88[j]);
							let t92: u64 = t91 as u64;
							t89[j] = t92 as u32;
							t89[8 + j] = (t92 >> 32) as u32;
						}
						t85 = core::mem::transmute::<[u32; 16], R<2>>(t89);
					} else {
						t85 = i5323374fd293c9c9(l, lid0, t83, x16, x39, x24);
					}
					x40 = t85;
					let t93: R<1> = R([vsubq_u32(x39[0], t20[0])]);
					let t94 = splat(4u32);
					let t95: R<1> = R([vmulq_u32(t94[0], t93[0])]);
					let t96: R<1> = R([vaddq_u32(t95[0], t48[0])]);
					let t97: R<1> = R([vmulq_u32(t94[0], t96[0])]);
					let t98 = splat(384u32);
					let t99: R<1> = R([vaddq_u32(t98[0], t97[0])]);
					let t100 = ix_on(t83, t99);
					let t101 = ld_u32(x16 as *const u8, t100, 1);
					let t102: R<1> = R([vsubq_u32(x39[0], t20[0])]);
					let t103: R<1> = R([vmulq_u32(t94[0], t102[0])]);
					let t104: R<1> = R([vaddq_u32(t103[0], t20[0])]);
					let t105: R<1> = R([vmulq_u32(t94[0], t104[0])]);
					let t106: R<1> = R([vaddq_u32(t98[0], t105[0])]);
					let t107 = ix_on(t83, t106);
					let t108 = ld_u32(x16 as *const u8, t107, 1);
					let t109 = sx64(t108);
					let t110: R<1> = R([t101[0]]);
					x41 = cat_w(t110, Z1) + t109;
					let t111: R<1>;
					let t112 = bits(&t83);
					if t112.count_ones() <= 2 {
						let t113 = core::mem::transmute::<R<1>, [u32; 8]>(x39);
						let t114 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
						let mut t115 = [0u32; 8];
						let mut t116 = t112;
						while t116 != 0 {
							let j = t116.trailing_zeros() as usize;
							t116 &= t116 - 1;
							let t117 = i980e1ba3199b9e14(l, lid0, x16, t113[j], t114[j]);
							t115[j] = t117;
						}
						t111 = core::mem::transmute::<[u32; 8], R<1>>(t115);
					} else {
						t111 = i2102b9b2a062ae0a(l, lid0, t83, x16, x39, x24);
					}
					x39 = t111;
					x42 = lt64s(x32, x31);
					let t118: R<1> = R([vmvnq_u32(x42[0])]);
					let t119: R<1> = R([vandq_u32(t83[0], t118[0])]);
					if any(&t119) {
						x43 = t53;
						let t120 = x22[2];
						let t121 = 0i32 != 0;
						let t122 = i678effb51a701f20(l, lid0, t119, x17, x16, x26, x36, x25, t120, x24, t121, &mut x38, &mut x43);
						let t123: R<1>;
						let t124 = bits(&t119);
						if t124.count_ones() <= 2 {
							let t125 = core::mem::transmute::<R<1>, [u32; 8]>(x25);
							let t126 = core::mem::transmute::<R<2>, [u32; 16]>(x40);
							let t127 = core::mem::transmute::<R<2>, [u32; 16]>(x43);
							let mut t128 = [0u32; 8];
							let mut t129 = t124;
							while t129 != 0 {
								let j = t129.trailing_zeros() as usize;
								t129 &= t129 - 1;
								let t130 = i683642ad3f58906b(l, lid0, splat(u32::MAX), t125[j], ((t126[8 + j] as u64) << 32 | t126[j] as u64) as i64, ((t127[8 + j] as u64) << 32 | t127[j] as u64) as i64);
								t128[j] = if t130 { u32::MAX } else { 0 };
							}
							t123 = core::mem::transmute::<[u32; 8], R<1>>(t128);
						} else {
							t123 = ibc9696348bf0613f(l, lid0, t119, x25, x40, x43);
						}
						x42 = R([vbslq_u32(t119[0], t123[0], x42[0])]);
						let t131: R<1> = R([vandq_u32(t119[0], x42[0])]);
						if any(&t131) {
							let t132: R<1>;
							let t133 = bits(&t131);
							if t133.count_ones() <= 2 {
								let t134 = core::mem::transmute::<R<1>, [u32; 8]>(x26);
								let t135 = core::mem::transmute::<R<1>, [u32; 8]>(x22[2]);
								let t136 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
								let t137 = core::mem::transmute::<R<2>, [u32; 16]>(x43);
								let mut t138 = [0u32; 8];
								let mut t139 = t133;
								while t139 != 0 {
									let j = t139.trailing_zeros() as usize;
									t139 &= t139 - 1;
									let t140 = ie82216b5310b9cc4(l, lid0, x17, x16, t134[j], t135[j], t136[j], ((t137[8 + j] as u64) << 32 | t137[j] as u64) as i64);
									t138[j] = vgetq_lane_u32::<0>(t140[0]);
								}
								t132 = core::mem::transmute::<[u32; 8], R<1>>(t138);
							} else {
								let t141 = splat64(x17 as usize as u64);
								t132 = if7052acd7f6e292e(l, lid0, t131, t141, x16, x26, x22[2], x24, x43);
							}
							x44 = t132;
							let t142: R<1> = R([vaddq_u32(x44[0], t22[0])]);
							let t143: R<1>;
							let t144 = bits(&t131);
							if t144.count_ones() <= 2 {
								let mut t145 = [0u32; 8];
								let mut t146 = t144;
								while t146 != 0 {
									let j = t146.trailing_zeros() as usize;
									t146 &= t146 - 1;
									let t147 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x17, 0u32);
									t145[j] = t147;
								}
								t143 = core::mem::transmute::<[u32; 8], R<1>>(t145);
							} else {
								let t148 = i10464fd7240d0ad5(l, lid0, t131, x17, 0u32);
								t143 = splat(t148);
							}
							let t149: R<1> = R([vaddq_u32(t143[0], t20[0])]);
							let t150: R<1> = R([vmulq_u32(t22[0], t149[0])]);
							let t151: R<1> = R([vaddq_u32(t142[0], t150[0])]);
							let t152 = ix_on(t131, t151);
							let t153 = ld_u32(x17 as *const u8, t152, 1);
							let t154: R<1> = R([t153[0]]);
							let t155 = x29 + cat_w(t154, Z1);
							x29 = R(core::array::from_fn(|r| vbslq_u32(t131[0], t155[r], x29[r])));
							i3d06648cb9f16103(l, lid0, t131, x17, x44);
							let t156: R<1>;
							let t157 = bits(&t131);
							if t157.count_ones() <= 2 {
								let t158 = core::mem::transmute::<R<1>, [u32; 8]>(x38);
								let mut t159 = [0u32; 8];
								let mut t160 = t157;
								while t160 != 0 {
									let j = t160.trailing_zeros() as usize;
									t160 &= t160 - 1;
									let t161: *const u8 = ((t70.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8));
									let t162 = ic52704c0f7a0921d(l, lid0, x17, t161, t158[j]);
									t159[j] = t162;
								}
								t156 = core::mem::transmute::<[u32; 8], R<1>>(t159);
							} else {
								t156 = i472403d5dcdf7775(l, lid0, t131, x17, t70.as_ptr() as *const u8, 0u32, x38);
							}
							x38 = R([vbslq_u32(t131[0], t156[0], x38[0])]);
							let t163 = x32 - splat64(1i64 as u64);
							let t164 = x32;
							x32 = R(core::array::from_fn(|r| vbslq_u32(t131[0], t163[r], x32[r])));
						}
					}
					let t165: R<1>;
					let t166 = bits(&t83);
					if t166.count_ones() <= 2 {
						let t167 = core::mem::transmute::<R<1>, [u32; 8]>(x26);
						let t168 = core::mem::transmute::<R<1>, [u32; 8]>(x22[2]);
						let t169 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
						let t170 = core::mem::transmute::<R<2>, [u32; 16]>(x40);
						let mut t171 = [0u32; 8];
						let mut t172 = t166;
						while t172 != 0 {
							let j = t172.trailing_zeros() as usize;
							t172 &= t172 - 1;
							let t173 = ie82216b5310b9cc4(l, lid0, x17, x16, t167[j], t168[j], t169[j], ((t170[8 + j] as u64) << 32 | t170[j] as u64) as i64);
							t171[j] = vgetq_lane_u32::<0>(t173[0]);
						}
						t165 = core::mem::transmute::<[u32; 8], R<1>>(t171);
					} else {
						let t174 = splat64(x17 as usize as u64);
						t165 = if7052acd7f6e292e(l, lid0, t83, t174, x16, x26, x22[2], x24, x40);
					}
					x45 = t165;
					let t175: R<1> = R([vcneq_u32(x45[0], t16[0])]);
					let t176: R<1> = R([vandq_u32(x42[0], t175[0])]);
					let t177: R<1> = R([vandq_u32(t83[0], t176[0])]);
					{
						let t178: R<1> = R([x41[0]]);
						let t179: R<1> = R([vaddq_u32(x45[0], t22[0])]);
						let t180: R<1>;
						let t181 = bits(&t177);
						if t181.count_ones() <= 2 {
							let mut t182 = [0u32; 8];
							let mut t183 = t181;
							while t183 != 0 {
								let j = t183.trailing_zeros() as usize;
								t183 &= t183 - 1;
								let t184 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x17, 0u32);
								t182[j] = t184;
							}
							t180 = core::mem::transmute::<[u32; 8], R<1>>(t182);
						} else {
							let t185 = i10464fd7240d0ad5(l, lid0, t177, x17, 0u32);
							t180 = splat(t185);
						}
						let t186: R<1> = R([vaddq_u32(t180[0], t20[0])]);
						let t187: R<1> = R([vmulq_u32(t22[0], t186[0])]);
						let t188: R<1> = R([vaddq_u32(t179[0], t187[0])]);
						let t189 = words1(t188);
						stj_u32(t177, t178, |j| (x17 as *mut u8).add(t189[j] as usize * 1));
					}
					let t190: R<1> = R([vbicq_u32(t83[0], t176[0])]);
					if any(&t190) {
						let t191: R<1> = R([vandq_u32(t190[0], x42[0])]);
						if any(&t191) {
							let t192: R<1>;
							let t193 = bits(&t191);
							if t193.count_ones() <= 2 {
								let t194 = core::mem::transmute::<R<1>, [u32; 8]>(x38);
								let t195 = core::mem::transmute::<R<2>, [u32; 16]>(x40);
								let mut t196 = [0u32; 8];
								let mut t197 = t193;
								while t197 != 0 {
									let j = t197.trailing_zeros() as usize;
									t197 &= t197 - 1;
									let t198: *const u8 = ((t70.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8));
									let t199 = if61dbf92631dc002(l, lid0, splat(u32::MAX), x17, t198, t194[j], ((t195[8 + j] as u64) << 32 | t195[j] as u64) as i64);
									t196[j] = t199;
								}
								t192 = core::mem::transmute::<[u32; 8], R<1>>(t196);
							} else {
								t192 = ia5d1eefeaaa0c69c(l, lid0, t191, x17, t70.as_ptr() as *const u8, 0u32, x38, x40);
							}
							x38 = R([vbslq_u32(t191[0], t192[0], x38[0])]);
							let t200: R<1> = R([x41[0]]);
							i915d92fbf4d00538(l, lid0, t191, x17, x16, x26, x22[2], x24, x40, t200);
						}
						let t201: R<1> = R([vbicq_u32(t190[0], x42[0])]);
						{
							let t202 = x29 + x41;
							x29 = R(core::array::from_fn(|r| vbslq_u32(t201[0], t202[r], x29[r])));
						}
					}
					let t203: R<1> = R([vandq_u32(t83[0], x42[0])]);
					{
						let t204 = x32 + splat64(1i64 as u64);
						let t205 = x32;
						x32 = R(core::array::from_fn(|r| vbslq_u32(t203[0], t204[r], x32[r])));
					}
					let t206: R<1> = R([vandq_u32(t83[0], live[0])]);
				}
				let t207: R<1> = R([vaddq_u32(x36[0], t22[0])]);
				let t208 = i10464fd7240d0ad5(l, lid0, live, x17, 0u32);
				let t209 = splat(8u32.wrapping_mul(t208));
				let t210: R<1> = R([vaddq_u32(t207[0], t209[0])]);
				let t211: R<1> = R([vaddq_u32(t210[0], t75[0])]);
				let t212 = words1(t211);
				stj_u32(live, x38, |j| (x17 as *mut u8).add(t212[j] as usize * 1));
				let t213 = eq64(x32, splat64(0i64 as u64));
				let t214: R<1> = R([vandq_u32(live[0], t213[0])]);
				if any(&t214) {
					let t215 = eq64(x29, splat64(0i64 as u64));
					let mut t216 = Z1;
					let t217: R<1> = R([vandq_u32(t214[0], t215[0])]);
					let t218: R<1> = R([vbicq_u32(t214[0], t215[0])]);
					{
						t216 = R([vbslq_u32(t217[0], t20[0], t216[0])]);
					}
					{
						t216 = R([vbslq_u32(t218[0], t48[0], t216[0])]);
					}
					x35 = R([vbslq_u32(t214[0], t216[0], x35[0])]);
					if40bdd2df25d7ba5(l, lid0, t214, x17, x16, x26, x36, x25, x22[2], x24);
					let t219: R<1> = R([vceqq_u32(x35[0], t20[0])]);
					let t220: R<1> = R([vandq_u32(t214[0], t219[0])]);
					if any(&t220) {
						i40c878244f26750e(l, lid0, t220, x17, x36);
					}
					let t221: R<1> = R([vbicq_u32(t214[0], t219[0])]);
					{
						let t222: R<1> = R([vaddq_u32(x36[0], t22[0])]);
						let t223: R<1>;
						let t224 = bits(&t221);
						if t224.count_ones() <= 2 {
							let mut t225 = [0u32; 8];
							let mut t226 = t224;
							while t226 != 0 {
								let j = t226.trailing_zeros() as usize;
								t226 &= t226 - 1;
								let t227 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x17, 0u32);
								t225[j] = t227;
							}
							t223 = core::mem::transmute::<[u32; 8], R<1>>(t225);
						} else {
							let t228 = i10464fd7240d0ad5(l, lid0, t221, x17, 0u32);
							t223 = splat(t228);
						}
						let t229: R<1> = R([vmulq_u32(t22[0], t223[0])]);
						let t230: R<1> = R([vaddq_u32(t222[0], t229[0])]);
						let t231: R<1> = R([vaddq_u32(t230[0], t57[0])]);
						let t232 = words1(t231);
						stj_u32(t221, t57, |j| (x17 as *mut u8).add(t232[j] as usize * 1));
						let t233: R<1> = R([x29[0]]);
						let t234: R<1> = R([vaddq_u32(x36[0], t22[0])]);
						let t235: R<1>;
						let t236 = bits(&t221);
						if t236.count_ones() <= 2 {
							let mut t237 = [0u32; 8];
							let mut t238 = t236;
							while t238 != 0 {
								let j = t238.trailing_zeros() as usize;
								t238 &= t238 - 1;
								let t239 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x17, 0u32);
								t237[j] = t239;
							}
							t235 = core::mem::transmute::<[u32; 8], R<1>>(t237);
						} else {
							let t240 = i10464fd7240d0ad5(l, lid0, t221, x17, 0u32);
							t235 = splat(t240);
						}
						let t241: R<1> = R([vmulq_u32(t22[0], t235[0])]);
						let t242: R<1> = R([vaddq_u32(t234[0], t241[0])]);
						let t243 = splat(4u32);
						let t244: R<1> = R([vaddq_u32(t242[0], t243[0])]);
						let t245 = words1(t244);
						stj_u32(t221, t233, |j| (x17 as *mut u8).add(t245[j] as usize * 1));
					}
				}
				let t246: R<1> = R([vbicq_u32(live[0], t213[0])]);
				if any(&t246) {
					x46 = t53;
					x47 = t53;
					let t247 = x22[2];
					let t248 = 1i32 != 0;
					let t249 = i678effb51a701f20(l, lid0, t246, x17, x16, x26, x36, x25, t247, x24, t248, &mut x38, &mut x46);
					let t250 = x22[2];
					let t251 = 0i32 != 0;
					let t252 = i678effb51a701f20(l, lid0, t246, x17, x16, x26, x36, x25, t250, x24, t251, &mut x38, &mut x47);
					x33 = R(core::array::from_fn(|r| vbslq_u32(t246[0], x46[r], x33[r])));
					let t253: R<1> = R([vaddq_u32(x36[0], t22[0])]);
					let t254: R<1>;
					let t255 = bits(&t246);
					if t255.count_ones() <= 2 {
						let mut t256 = [0u32; 8];
						let mut t257 = t255;
						while t257 != 0 {
							let j = t257.trailing_zeros() as usize;
							t257 &= t257 - 1;
							let t258 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x17, 0u32);
							t256[j] = t258;
						}
						t254 = core::mem::transmute::<[u32; 8], R<1>>(t256);
					} else {
						let t259 = i10464fd7240d0ad5(l, lid0, t246, x17, 0u32);
						t254 = splat(t259);
					}
					let t260: R<1> = R([vmulq_u32(t22[0], t254[0])]);
					let t261: R<1> = R([vaddq_u32(t253[0], t260[0])]);
					let t262: R<1> = R([vaddq_u32(t261[0], t75[0])]);
					let t263 = words1(t262);
					stj_u32(t246, x38, |j| (x17 as *mut u8).add(t263[j] as usize * 1));
					let t264: R<1> = R([x32[0]]);
					let t265: R<1> = R([vaddq_u32(x36[0], t22[0])]);
					let t266: R<1>;
					let t267 = bits(&t246);
					if t267.count_ones() <= 2 {
						let mut t268 = [0u32; 8];
						let mut t269 = t267;
						while t269 != 0 {
							let j = t269.trailing_zeros() as usize;
							t269 &= t269 - 1;
							let t270 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x17, 0u32);
							t268[j] = t270;
						}
						t266 = core::mem::transmute::<[u32; 8], R<1>>(t268);
					} else {
						let t271 = i10464fd7240d0ad5(l, lid0, t246, x17, 0u32);
						t266 = splat(t271);
					}
					let t272: R<1> = R([vmulq_u32(t22[0], t266[0])]);
					let t273: R<1> = R([vaddq_u32(t265[0], t272[0])]);
					let t274: R<1> = R([vaddq_u32(t273[0], t57[0])]);
					let t275 = words1(t274);
					stj_u32(t246, t264, |j| (x17 as *mut u8).add(t275[j] as usize * 1));
					let t276: R<1> = R([x29[0]]);
					let t277: R<1> = R([vaddq_u32(x36[0], t22[0])]);
					let t278: R<1>;
					let t279 = bits(&t246);
					if t279.count_ones() <= 2 {
						let mut t280 = [0u32; 8];
						let mut t281 = t279;
						while t281 != 0 {
							let j = t281.trailing_zeros() as usize;
							t281 &= t281 - 1;
							let t282 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x17, 0u32);
							t280[j] = t282;
						}
						t278 = core::mem::transmute::<[u32; 8], R<1>>(t280);
					} else {
						let t283 = i10464fd7240d0ad5(l, lid0, t246, x17, 0u32);
						t278 = splat(t283);
					}
					let t284: R<1> = R([vmulq_u32(t22[0], t278[0])]);
					let t285: R<1> = R([vaddq_u32(t277[0], t284[0])]);
					let t286 = splat(4u32);
					let t287: R<1> = R([vaddq_u32(t285[0], t286[0])]);
					let t288 = words1(t287);
					stj_u32(t246, t276, |j| (x17 as *mut u8).add(t288[j] as usize * 1));
					let t289: R<1> = R([vaddq_u32(x36[0], t22[0])]);
					let t290: R<1>;
					let t291 = bits(&t246);
					if t291.count_ones() <= 2 {
						let mut t292 = [0u32; 8];
						let mut t293 = t291;
						while t293 != 0 {
							let j = t293.trailing_zeros() as usize;
							t293 &= t293 - 1;
							let t294 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x17, 0u32);
							t292[j] = t294;
						}
						t290 = core::mem::transmute::<[u32; 8], R<1>>(t292);
					} else {
						let t295 = i10464fd7240d0ad5(l, lid0, t246, x17, 0u32);
						t290 = splat(t295);
					}
					let t296: R<1> = R([vmulq_u32(t22[0], t290[0])]);
					let t297: R<1> = R([vaddq_u32(t289[0], t296[0])]);
					let t298 = splat(32u32);
					let t299: R<1> = R([vaddq_u32(t297[0], t298[0])]);
					let t300 = words1(t299);
					stj_u64(t246, x33, |j| (x17 as *mut u8).add(t300[j] as usize * 1));
					let t301: R<1> = R([vaddq_u32(x36[0], t22[0])]);
					let t302: R<1>;
					let t303 = bits(&t246);
					if t303.count_ones() <= 2 {
						let mut t304 = [0u32; 8];
						let mut t305 = t303;
						while t305 != 0 {
							let j = t305.trailing_zeros() as usize;
							t305 &= t305 - 1;
							let t306 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x17, 0u32);
							t304[j] = t306;
						}
						t302 = core::mem::transmute::<[u32; 8], R<1>>(t304);
					} else {
						let t307 = i10464fd7240d0ad5(l, lid0, t246, x17, 0u32);
						t302 = splat(t307);
					}
					let t308: R<1> = R([vmulq_u32(t22[0], t302[0])]);
					let t309: R<1> = R([vaddq_u32(t301[0], t308[0])]);
					let t310 = splat(40u32);
					let t311: R<1> = R([vaddq_u32(t309[0], t310[0])]);
					let t312 = words1(t311);
					stj_u64(t246, x47, |j| (x17 as *mut u8).add(t312[j] as usize * 1));
					let t313: R<1> = R([vaddq_u32(x36[0], t22[0])]);
					let t314: R<1>;
					let t315 = bits(&t246);
					if t315.count_ones() <= 2 {
						let mut t316 = [0u32; 8];
						let mut t317 = t315;
						while t317 != 0 {
							let j = t317.trailing_zeros() as usize;
							t317 &= t317 - 1;
							let t318 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x17, 0u32);
							t316[j] = t318;
						}
						t314 = core::mem::transmute::<[u32; 8], R<1>>(t316);
					} else {
						let t319 = i10464fd7240d0ad5(l, lid0, t246, x17, 0u32);
						t314 = splat(t319);
					}
					let t320: R<1> = R([vmulq_u32(t22[0], t314[0])]);
					let t321: R<1> = R([vaddq_u32(t313[0], t320[0])]);
					let t322 = splat(24u32);
					let t323: R<1> = R([vaddq_u32(t321[0], t322[0])]);
					let t324 = ix_on(t246, t323);
					let t325 = ld_u32(x17 as *const u8, t324, 1);
					let t326: R<1> = R([vorrq_u32(t325[0], t20[0])]);
					let t327: R<1> = R([vaddq_u32(x36[0], t22[0])]);
					let t328: R<1>;
					let t329 = bits(&t246);
					if t329.count_ones() <= 2 {
						let mut t330 = [0u32; 8];
						let mut t331 = t329;
						while t331 != 0 {
							let j = t331.trailing_zeros() as usize;
							t331 &= t331 - 1;
							let t332 = i10464fd7240d0ad5(l, lid0, splat(u32::MAX), x17, 0u32);
							t330[j] = t332;
						}
						t328 = core::mem::transmute::<[u32; 8], R<1>>(t330);
					} else {
						let t333 = i10464fd7240d0ad5(l, lid0, t246, x17, 0u32);
						t328 = splat(t333);
					}
					let t334: R<1> = R([vmulq_u32(t22[0], t328[0])]);
					let t335: R<1> = R([vaddq_u32(t327[0], t334[0])]);
					let t336: R<1> = R([vaddq_u32(t335[0], t322[0])]);
					let t337 = words1(t336);
					stj_u32(t246, t326, |j| (x17 as *mut u8).add(t337[j] as usize * 1));
				}
			}
			let t338: R<1> = R([x32[0]]);
			let t339: R<1> = R([x29[0]]);
			let t340: R<1> = R([t339[0]]);
			let t341 = shl64(cat_w(t340, Z1), 32u64 as u32);
			let t342: R<1> = R([t338[0]]);
			let t343 = cat_w(t342, Z1) | t341;
			let t344 = i2566268ce603d243(l, lid0, live, x16, x23);
			let t345 = splat(6u32);
			let t346: R<1> = R([vaddq_u32(x24[0], t345[0])]);
			let t347: R<1> = R([vmulq_u32(t22[0], t346[0])]);
			let t348: R<1> = R([vaddq_u32(t344[0], t347[0])]);
			let t349 = words1(t348);
			stj_u64(live, t343, |j| (x16 as *mut u8).add(t349[j] as usize * 1));
			let t350 = i2566268ce603d243(l, lid0, live, x16, x23);
			let t351 = splat(7u32);
			let t352: R<1> = R([vaddq_u32(x24[0], t351[0])]);
			let t353: R<1> = R([vmulq_u32(t22[0], t352[0])]);
			let t354: R<1> = R([vaddq_u32(t350[0], t353[0])]);
			let t355 = words1(t354);
			stj_u64(live, x33, |j| (x16 as *mut u8).add(t355[j] as usize * 1));
			let t356 = i2566268ce603d243(l, lid0, live, x16, x23);
			let t357: R<1> = R([vaddq_u32(x24[0], t22[0])]);
			let t358: R<1> = R([vmulq_u32(t22[0], t357[0])]);
			let t359: R<1> = R([vaddq_u32(t356[0], t358[0])]);
			let t360 = cat_w(lo(x35), Z1);
			let t361 = words1(t359);
			stj_u64(live, t360, |j| (x16 as *mut u8).add(t361[j] as usize * 1));
		}
	}
}

/// `src_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i440ae5bbf197d76d(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 312);
	let t3 = ne64(t2, splat64(0u64));
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t5, 312);
		let t7: R<2>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<2>, [u32; 16]>(t6);
			let t10 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let t11 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t12 = [0u32; 16];
			let mut t13 = t8;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j], t11[j]);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t7 = core::mem::transmute::<[u32; 16], R<2>>(t12);
		} else {
			t7 = ida10d64194e4ab8c(l, lid0, t4, t6, x1, x2);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t4[0], t7[r], res[r])));
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t16 = i4de264f04be4aa27(l, lid0, live, x0b, x0i, x1, &mut x3, &mut x4);
		let mut t17 = Z2;
		let t18: R<1> = R([vandq_u32(live[0], x4[0])]);
		let t19: R<1> = R([vbicq_u32(live[0], x4[0])]);
		if any(&t18) {
			let t20 = ix_on(t18, t0);
			let t21 = ld_u64(x0b as *const u8, t20, 312);
			let t22 = ix_on(t18, t0);
			let t23 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t22, 312);
			let t24 = ie66e47c31f67939d(l, lid0, t18, t21, t23, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t18[0], t24[r], t17[r])));
		}
		if any(&t19) {
			let t25 = ie6dfbb56dc12d7be(l, lid0, t19, t16.as_ptr() as *const u8, 0u32, x3, x2);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t19[0], t25[r], t17[r])));
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t17[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wv_single`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i44a1e57209d3f4f7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	x2 = icd90e39e546fe129(l, lid0, live, x0, x1);
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x2[0], t0[0])]);
	let t2 = splat(5u32);
	let t3: R<1> = R([vceqq_u32(x2[0], t2[0])]);
	let t4: R<1> = R([vorrq_u32(t1[0], t3[0])]);
	let t5 = splat(6u32);
	let t6: R<1> = R([vceqq_u32(x2[0], t5[0])]);
	res = R([vorrq_u32(t4[0], t6[0])]);
	return res;
}

/// `text_hex`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i44b6451f94dd9343(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, mut x1: R<1>, x2: R<1>) -> R<1> {
	let [mut x4, mut x5] = [Z1; 2];
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0: R<1> = R([vcltq_u32(x1[0], x2[0])]);
	let t1: R<1> = R([x1[0]]);
	let t2 = x0 + cat_w(t1, Z1);
	let t3 = lda_u8(t2, live);
	let t4 = splat(43i32 as u32);
	let t5: R<1> = R([vceqq_u32(t3[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(t0[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	{
		let t8 = x1;
		x1 = R([vsubq_u32(x1[0], t7[0])]);
	}
	let t9: R<1> = R([vceqq_u32(x1[0], x2[0])]);
	let t10: R<1> = R([vandq_u32(live[0], t9[0])]);
	{
		let t11 = splat(4294967295u32);
		res = R([vbslq_u32(t10[0], t11[0], res[0])]);
		live = R([vbicq_u32(live[0], t10[0])]);
	}
	if any(&live) {
		x3 = splat64(0u64);
		let mut t12 = live;
		loop {
			let t13: R<1> = R([vcltq_u32(x1[0], x2[0])]);
			t12 = R([vandq_u32(t12[0], t13[0])]);
			if !any(&t12) { break; }
			let t14: R<1> = R([x1[0]]);
			let t15 = x0 + cat_w(t14, Z1);
			x4 = lda_u8(t15, t12);
			let t16 = splat(48u32);
			let t17: R<1> = R([vsubq_u32(x4[0], t16[0])]);
			let t18 = splat(10u32);
			let t19: R<1> = R([vcltq_u32(t17[0], t18[0])]);
			let mut t20 = Z1;
			let t21: R<1> = R([vandq_u32(t12[0], t19[0])]);
			let t22: R<1> = R([vbicq_u32(t12[0], t19[0])]);
			{
				let t23: R<1> = R([vsubq_u32(x4[0], t16[0])]);
				t20 = R([vbslq_u32(t21[0], t23[0], t20[0])]);
			}
			{
				let t24 = splat(32u32);
				let t25: R<1> = R([vorrq_u32(x4[0], t24[0])]);
				let t26 = splat(97u32);
				let t27: R<1> = R([vsubq_u32(t25[0], t26[0])]);
				let t28 = splat(6u32);
				let t29: R<1> = R([vcltq_u32(t27[0], t28[0])]);
				let mut t30 = Z1;
				let t31: R<1> = R([vandq_u32(t22[0], t29[0])]);
				let t32: R<1> = R([vbicq_u32(t22[0], t29[0])]);
				{
					let t33: R<1> = R([vorrq_u32(x4[0], t24[0])]);
					let t34: R<1> = R([vsubq_u32(t33[0], t26[0])]);
					let t35: R<1> = R([vaddq_u32(t34[0], t18[0])]);
					t30 = R([vbslq_u32(t31[0], t35[0], t30[0])]);
				}
				{
					let t36 = splat(16u32);
					t30 = R([vbslq_u32(t32[0], t36[0], t30[0])]);
				}
				t20 = R([vbslq_u32(t22[0], t30[0], t20[0])]);
			}
			x5 = t20;
			let t37 = splat(16u32);
			let t38: R<1> = R([vceqq_u32(x5[0], t37[0])]);
			let t39: R<1> = R([vandq_u32(t12[0], t38[0])]);
			{
				let t40 = splat(4294967295u32);
				res = R([vbslq_u32(t39[0], t40[0], res[0])]);
				live = R([vbicq_u32(live[0], t39[0])]);
			}
			let t41: R<1> = R([vandq_u32(t12[0], live[0])]);
			if any(&t41) {
				let t42 = x3 * splat64(16u64);
				let t43: R<1> = R([x5[0]]);
				let t44 = t42 + cat_w(t43, Z1);
				x3 = R(core::array::from_fn(|r| vbslq_u32(t41[0], t44[r], x3[r])));
				let t45 = lt64(splat64(4294967295u64), x3);
				let t46: R<1> = R([vandq_u32(t41[0], t45[0])]);
				{
					let t47 = splat(4294967295u32);
					res = R([vbslq_u32(t46[0], t47[0], res[0])]);
					live = R([vbicq_u32(live[0], t46[0])]);
				}
			}
			let t48: R<1> = R([vandq_u32(t12[0], live[0])]);
			let t49 = splat(1u32);
			let t50: R<1> = R([vaddq_u32(x1[0], t49[0])]);
			let t51 = x1;
			x1 = t50;
			t12 = R([vandq_u32(t12[0], live[0])]);
		}
		if any(&live) {
			let t52: R<1> = R([x3[0]]);
			res = R([vbslq_u32(live[0], t52[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `ukl_atomic_max`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i44b6f6fa60418a4c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
	let mut t2 = [0u32; 8];
	let t3 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr((((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).fetch_max(t1[j] as u32, Relaxed) as u32; } }
	return res;
}

/// `layer_serves`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i44c7eb0feb761f61(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x3, mut x6, mut x8, mut x9, mut x10] = [Z1; 5];
	let mut x7 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x2[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(t1[0], live[0])]);
	if any(&t2) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t3 = iota(x0i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x0b.wrapping_add(56u64 as usize) as *const u8, t4, 80);
	x3 = R([vcleq_u32(x2[0], t5[0])]);
	x4 = 0u32;
	let mut t6 = live;
	loop {
		let t7 = bits(&t6);
		if t7.count_ones() <= 2 {
			let mut t8 = t7;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
				let mut x1_j: u64 = (t9[8 + j] as u64) << 32 | t9[j] as u64;
				let t10 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut x2_j: u32 = t10[j];
				let t11 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let mut x3_j: bool = t11[j] != 0;
				let mut x4_j: u32 = x4;
				loop {
					let mut t12: bool = x4_j < x2_j;
					if t12 {
						t12 = x3_j;
					}
					if !t12 { break; }
					x3_j = ((((((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(80)) as usize as u64) as u64).wrapping_add(24u64) as *const *const u8).read_unaligned().wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as u32) == ((x1_j.wrapping_shr((4u32.wrapping_mul(x4_j) as u64) as u32) as u32) & 15u32);
					let t13 = x4_j;
					x4_j = x4_j.wrapping_add(1u32);
				}
				let mut t14 = words1(x3);
				t14[j] = if x3_j { u32::MAX } else { 0 };
				x3 = regs1(t14);
			}
			break;
		}
		let t15 = splat(x4);
		let t16: R<1> = R([vcltq_u32(t15[0], x2[0])]);
		let t17: R<1> = R([vandq_u32(t16[0], x3[0])]);
		t6 = R([vandq_u32(t6[0], t17[0])]);
		if !any(&t6) { break; }
		let t18 = ix_on(t6, t3);
		let t19 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t18, 80);
		let t20 = t19 + splat64(x4 as u64);
		let t21 = lda_u8(t20, t6);
		let t22 = shr64(x1, (4u32.wrapping_mul(x4) as u64) as u32);
		let t23: R<1> = R([t22[0]]);
		let t24 = splat(15u32);
		let t25: R<1> = R([vandq_u32(t23[0], t24[0])]);
		let t26: R<1> = R([vceqq_u32(t21[0], t25[0])]);
		x3 = R([vbslq_u32(t6[0], t26[0], x3[0])]);
		let t27: R<1> = R([vandq_u32(t6[0], live[0])]);
		let t28 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t29: R<1> = R([vandq_u32(live[0], x3[0])]);
	{
		let t30 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t29[0], t30[0], res[0])]);
		live = R([vbicq_u32(live[0], t29[0])]);
	}
	if any(&live) {
		let t31 = splat(1u32);
		let t32: R<1> = R([vceqq_u32(x2[0], t31[0])]);
		let t33 = ix_on(live, t3);
		let t34 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t33, 80);
		let t35 = ne64(t34, splat64(0u64));
		let t36: R<1> = R([vandq_u32(t32[0], t35[0])]);
		let t37 = ix_on(live, t3);
		let t38 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t37, 80);
		let t39 = splat(2u32);
		let t40: R<1> = R([vcneq_u32(t38[0], t39[0])]);
		let t41: R<1> = R([vandq_u32(t36[0], t40[0])]);
		let t42: R<1> = R([vandq_u32(live[0], t41[0])]);
		let mut t43: R<1> = t41;
		if any(&t42) {
			let t44 = ix_on(t42, t3);
			let t45 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t44, 80);
			let t46: R<1> = R([x1[0]]);
			let t47 = splat(15u32);
			let t48: R<1> = R([vandq_u32(t46[0], t47[0])]);
			let t49: R<2>;
			let t50 = bits(&t42);
			if t50.count_ones() <= 2 {
				let t51 = core::mem::transmute::<R<2>, [u32; 16]>(t45);
				let t52 = core::mem::transmute::<R<1>, [u32; 8]>(t48);
				let mut t53 = [0u32; 16];
				let mut t54 = t50;
				while t54 != 0 {
					let j = t54.trailing_zeros() as usize;
					t54 &= t54 - 1;
					let t55 = i82c196956b6d4d35(l, lid0, splat(u32::MAX), ((t51[8 + j] as u64) << 32 | t51[j] as u64) as usize as *const u8, t52[j]);
					let t56: u64 = t55 as usize as u64;
					t53[j] = t56 as u32;
					t53[8 + j] = (t56 >> 32) as u32;
				}
				t49 = core::mem::transmute::<[u32; 16], R<2>>(t53);
			} else {
				t49 = i041a820f3f3153ad(l, lid0, t42, t45, t48);
			}
			let t57 = ne64(t49, splat64(0u64));
			t43 = R([vbslq_u32(t42[0], t57[0], t43[0])]);
		}
		let t58: R<1> = R([vandq_u32(live[0], t43[0])]);
		{
			let t59 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t58[0], t59[0], res[0])]);
			live = R([vbicq_u32(live[0], t58[0])]);
		}
		if any(&live) {
			x5 = 0u32;
			let t60: R<1>;
			let t61 = bits(&live);
			if t61.count_ones() <= 2 {
				let mut t62 = [0u32; 8];
				let mut t63 = t61;
				while t63 != 0 {
					let j = t63.trailing_zeros() as usize;
					t63 &= t63 - 1;
					let t64 = id58af15ebada9a13(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(80)));
					t62[j] = t64;
				}
				t60 = core::mem::transmute::<[u32; 8], R<1>>(t62);
			} else {
				t60 = i1d154bedb7f4de09(l, lid0, live, x0b, x0i);
			}
			x6 = t60;
			let mut t65 = live;
			loop {
				let t66 = splat(x5);
				let t67: R<1> = R([vcltq_u32(t66[0], x6[0])]);
				t65 = R([vandq_u32(t65[0], t67[0])]);
				if !any(&t65) { break; }
				let t68: R<2>;
				let t69 = bits(&t65);
				if t69.count_ones() <= 2 {
					let mut t70 = [0u32; 16];
					let mut t71 = t69;
					while t71 != 0 {
						let j = t71.trailing_zeros() as usize;
						t71 &= t71 - 1;
						let t72 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(80)), x5);
						let t73: u64 = t72 as usize as u64;
						t70[j] = t73 as u32;
						t70[8 + j] = (t73 >> 32) as u32;
					}
					t68 = core::mem::transmute::<[u32; 16], R<2>>(t70);
				} else {
					t68 = i8c672693af5a6bcf(l, lid0, t65, x0b, x0i, x5);
				}
				x7 = t68;
				let t74 = addrs_w(x7, t65);
				let t75 = x7 + splat64(0u64);
				let t76: [usize; 8] = core::array::from_fn(|j| t74[j].wrapping_add(0u64 as u64 as usize));
				x8 = ldj_u32(|j| (t76[j] as *const u8) as *const u8);
				let t77 = x7 + splat64(4u64);
				let t78: [usize; 8] = core::array::from_fn(|j| t74[j].wrapping_add(4u64 as u64 as usize));
				x9 = ldj_u32(|j| (t78[j] as *const u8) as *const u8);
				let t79: R<1> = R([vceqq_u32(x9[0], t39[0])]);
				let t80 = splat(3u32);
				let t81: R<1> = R([vceqq_u32(x9[0], t80[0])]);
				let t82: R<1> = R([vorrq_u32(t79[0], t81[0])]);
				let mut t83 = Z1;
				let t84: R<1> = R([vandq_u32(t65[0], t82[0])]);
				let t85: R<1> = R([vbicq_u32(t65[0], t82[0])]);
				{
					let t86: R<1> = R([vcgeq_u32(x8[0], x2[0])]);
					let t87: R<1> = R([vshrq_n_u32::<31>(t86[0])]);
					t83 = R([vbslq_u32(t84[0], t87[0], t83[0])]);
				}
				{
					let t88: R<1> = R([vceqq_u32(x9[0], t0[0])]);
					let t89: R<1> = R([vceqq_u32(x8[0], x2[0])]);
					let t90: R<1> = R([vandq_u32(t88[0], t89[0])]);
					let t91: R<1> = R([vshrq_n_u32::<31>(t90[0])]);
					t83 = R([vbslq_u32(t85[0], t91[0], t83[0])]);
				}
				x10 = R([vtstq_u32(t83[0], t83[0])]);
				x11 = 0u32;
				let mut t92 = t65;
				loop {
					let t93 = splat(x11);
					let t94: R<1> = R([vcltq_u32(t93[0], x2[0])]);
					let t95: R<1> = R([vandq_u32(t94[0], x10[0])]);
					t92 = R([vandq_u32(t92[0], t95[0])]);
					if !any(&t92) { break; }
					let t96: R<1>;
					let t97 = bits(&t92);
					if t97.count_ones() <= 2 {
						let t98 = core::mem::transmute::<R<2>, [u32; 16]>(x7);
						let mut t99 = [0u32; 8];
						let mut t100 = t97;
						while t100 != 0 {
							let j = t100.trailing_zeros() as usize;
							t100 &= t100 - 1;
							let t101 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t98[8 + j] as u64) << 32 | t98[j] as u64) as usize as *const u8, x11);
							t99[j] = t101;
						}
						t96 = core::mem::transmute::<[u32; 8], R<1>>(t99);
					} else {
						let t102 = splat(x11);
						t96 = i71630803d8011a34(l, lid0, t92, x7, t102);
					}
					let t103 = shr64(x1, (4u32.wrapping_mul(x11) as u64) as u32);
					let t104: R<1> = R([t103[0]]);
					let t105 = splat(15u32);
					let t106: R<1> = R([vandq_u32(t104[0], t105[0])]);
					let t107: R<1> = R([vceqq_u32(t96[0], t106[0])]);
					x10 = R([vbslq_u32(t92[0], t107[0], x10[0])]);
					let t108: R<1> = R([vandq_u32(t92[0], live[0])]);
					let t109 = x11;
					x11 = x11.wrapping_add(1u32);
				}
				let t110: R<1> = R([vandq_u32(t65[0], x10[0])]);
				{
					let t111 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(t110[0], t111[0], res[0])]);
					live = R([vbicq_u32(live[0], t110[0])]);
				}
				let t112: R<1> = R([vandq_u32(t65[0], live[0])]);
				let t113 = x5;
				x5 = x5.wrapping_add(1u32);
				t65 = R([vandq_u32(t65[0], live[0])]);
			}
			if any(&live) {
				let t114 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(live[0], t114[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `wave_map_count_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i44c7ed54041e07fa(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i1eb34e55893f8a91(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i1eb34e55893f8a91(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wv_port`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i44d2a94f248d944c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32) -> R<1> {
	let mut x7: u32 = 0;
	let [mut x6, mut x8] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = i9b6a291d6d0ac2a4(l, lid0, live, x0, x1, x2, x3, x4, x5);
	let t0 = ida1ddee9d697f8f3(l, lid0, live, x2, x3, 0u32);
	x7 = i6c26bb9a131a7cc4(l, lid0, live, x0, (x2.wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned(), x4);
	let t1 = ida1ddee9d697f8f3(l, lid0, live, x2, x3, 2u32);
	let mut t2 = splat(if ((x2.wrapping_add((t1 as u64) as usize) as *const u32).read_unaligned() as i32) < 0i32 { u32::MAX } else { 0 });
	if ((((((x2.wrapping_add(((t1) as u64) as usize) as *const u32).read_unaligned()) as i32)) < (0i32))) {
		let t3 = i2de9e6798f17b39e(l, lid0, live, x0, x1, x2, x3, x4);
		let t4 = splat(4294967295u32);
		t2 = R([vceqq_u32(t3[0], t4[0])]);
	}
	let t5: R<1> = R([vandq_u32(live[0], t2[0])]);
	let mut t6: R<1> = t2;
	if any(&t5) {
		let t7: R<1>;
		let t8 = bits(&t5);
		if t8.count_ones() <= 2 {
			let mut t9 = [0u32; 8];
			let mut t10 = t8;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = i5b157b12ed25e48f(l, lid0, splat(u32::MAX), x0, x7);
				t9[j] = if t11 { u32::MAX } else { 0 };
			}
			t7 = core::mem::transmute::<[u32; 8], R<1>>(t9);
		} else {
			let t12 = i5b157b12ed25e48f(l, lid0, t5, x0, x7);
			t7 = splat(if t12 { u32::MAX } else { 0 });
		}
		let t13: R<1> = R([vmvnq_u32(t7[0])]);
		t6 = R([vbslq_u32(t5[0], t13[0], t6[0])]);
	}
	let t14: R<1> = R([vandq_u32(live[0], t6[0])]);
	let mut t15: R<1> = t6;
	if any(&t14) {
		let t16: R<1>;
		let t17 = bits(&t14);
		if t17.count_ones() <= 2 {
			let mut t18 = [0u32; 8];
			let mut t19 = t17;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20 = ibd14fec1350702d3(l, lid0, splat(u32::MAX), x0, x7);
				t18[j] = if t20 { u32::MAX } else { 0 };
			}
			t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
		} else {
			let t21 = ibd14fec1350702d3(l, lid0, t14, x0, x7);
			t16 = splat(if t21 { u32::MAX } else { 0 });
		}
		let t22: R<1> = R([vmvnq_u32(t16[0])]);
		t15 = R([vbslq_u32(t14[0], t22[0], t15[0])]);
	}
	x8 = t15;
	let mut t23 = Z1;
	let t24: R<1> = R([vandq_u32(live[0], x8[0])]);
	let t25: R<1> = R([vbicq_u32(live[0], x8[0])]);
	{
		let t26 = splat(2147483648u32);
		t23 = R([vbslq_u32(t24[0], t26[0], t23[0])]);
	}
	{
		let t27 = Z1;
		t23 = R([vbslq_u32(t25[0], t27[0], t23[0])]);
	}
	res = R([vorrq_u32(x6[0], t23[0])]);
	return res;
}

/// `delta_walk`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i452c62fb3619d241(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	{
		let t2 = x0 + splat64(1u64.wrapping_mul(4u64));
		let t3 = splat(x1);
		let t4 = i6f740536c8e71488(l, lid0, t1, t2, t3);
	}
}

/// `merge_xpasses_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i457c7858b0ccd4dc(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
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
		let t5 = i31094903b6b44f74(l, lid0, live, t2.as_ptr());
		let t6 = ia4a1ab86f8177c7b(l, lid0, live, (t2.as_ptr() as *const *const u8).read_unaligned(), 24u32, t5);
		let t7 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t8 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t9 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		let t10: u32 = (t7.as_ptr() as *const u32).read_unaligned().wrapping_add((t8.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t9);
		let t11 = ia4a1ab86f8177c7b(l, lid0, live, (t2.as_ptr() as *const *const u8).read_unaligned(), 32u32, t10);
		t4 = t6.wrapping_add(t11);
	}
	res = t4;
	return res;
}

/// `ch_pv_waits_at`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i457d8bae70a5d568(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2b: *const u8, x2i: u32, x3: R<1>, x4: R<2>, x5: R<1>, x6: R<1>) -> R<1> {
	let mut x9: u32 = 0;
	let mut x12: u32 = 0;
	let [mut x7, mut x8, mut x10] = [Z1; 3];
	let mut x11 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	x7 = i46561ee2326a7aac(l, lid0, live, x0, t0, x2b, x2i, x3);
	let t1 = splat64(x1 as usize as u64);
	let t2 = i8b77244ceb7879f3(l, lid0, live, x0, t1, x2b, x2i, x7);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	{
		let t5 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t4[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t6 = splat64(x1 as usize as u64);
		x8 = ie8cd3526ec4f212f(l, lid0, live, x0, t6, x2b, x2i, x7);
		x9 = 0u32;
		let t7: R<1>;
		let t8 = bits(&live);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), x1, t9[j], 12u32);
				t10[j] = t12;
			}
			t7 = core::mem::transmute::<[u32; 8], R<1>>(t10);
		} else {
			let t13 = splat64(x1 as usize as u64);
			t7 = ie9dee7158312ecf0(l, lid0, live, t13, x8, 12u32);
		}
		x10 = t7;
		let mut t14 = live;
		loop {
			let t15 = splat(x9);
			let t16: R<1> = R([vcltq_u32(t15[0], x10[0])]);
			t14 = R([vandq_u32(t14[0], t16[0])]);
			if !any(&t14) { break; }
			let mut t17 = Z1;
			let t18: R<2>;
			let t19 = bits(&t14);
			if t19.count_ones() <= 2 {
				let t20 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
				let mut t21 = [0u32; 16];
				let mut t22 = t19;
				while t22 != 0 {
					let j = t22.trailing_zeros() as usize;
					t22 &= t22 - 1;
					let t23 = ib6f5ad8b632b4f82(l, lid0, splat(u32::MAX), x1, t20[j], x9);
					let t24: u64 = t23 as u64;
					t21[j] = t24 as u32;
					t21[8 + j] = (t24 >> 32) as u32;
				}
				t18 = core::mem::transmute::<[u32; 16], R<2>>(t21);
			} else {
				let t25 = splat64(x1 as usize as u64);
				let t26 = splat(x9);
				t18 = if30d68ace53489cf(l, lid0, t14, t25, x8, t26);
			}
			x11 = t18;
			let t27: R<1>;
			let t28 = bits(&t14);
			if t28.count_ones() <= 2 {
				let t29 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
				let t30 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let t31 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
				let mut t32 = [0u32; 8];
				let mut t33 = t28;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t29[j], t30[j], ((t31[8 + j] as u64) << 32 | t31[j] as u64) as i64);
					t32[j] = t34;
				}
				t27 = core::mem::transmute::<[u32; 8], R<1>>(t32);
			} else {
				t27 = i942dc814623c258a(l, lid0, t14, x1, x5, x6, x11);
			}
			let t35 = splat(4294967295u32);
			let t36: R<1> = R([vcneq_u32(t27[0], t35[0])]);
			let t37: R<1> = R([vandq_u32(t14[0], t36[0])]);
			if any(&t37) {
				t17 = R([vorrq_u32(t17[0], t37[0])]);
			}
			let t38: R<1> = R([vbicq_u32(vandq_u32(t14[0], live[0]), t17[0])]);
			if any(&t38) {
				x12 = 0u32;
				let mut t39 = t38;
				loop {
					let t40 = iota(x2i);
					let t41 = ix_on(t39, t40);
					let t42 = ld_u32(x2b.wrapping_add(48u64 as usize) as *const u8, t41, 56);
					let t43 = splat(x12);
					let t44: R<1> = R([vcltq_u32(t43[0], t42[0])]);
					t39 = R([vandq_u32(t39[0], t44[0])]);
					if !any(&t39) { break; }
					let t45 = splat(x12);
					let t46: R<1> = R([vcneq_u32(t45[0], x3[0])]);
					let t47 = shr64(x4, (x12 as u64) as u32);
					let t48 = splat(1u32);
					let t49: R<1> = R([vandq_u32(t47[0], t48[0])]);
					let t50 = eq64(cat_w(t49, Z1), splat64(0u64));
					let t51: R<1> = R([vandq_u32(t46[0], t50[0])]);
					let t52: R<1> = R([vandq_u32(t39[0], t51[0])]);
					let mut t53: R<1> = t51;
					if any(&t52) {
						let t54 = splat64(x1 as usize as u64);
						let t55 = splat(x12);
						let t56 = i46561ee2326a7aac(l, lid0, t52, x0, t54, x2b, x2i, t55);
						let t57 = splat64(x1 as usize as u64);
						let t58 = ieb89e1febac88e0f(l, lid0, t52, x0, t57, x2b, x2i, t56, x11);
						t53 = R([vbslq_u32(t52[0], t58[0], t53[0])]);
					}
					let t59: R<1> = R([vandq_u32(t39[0], t53[0])]);
					{
						let t60 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(t59[0], t60[0], res[0])]);
						live = R([vbicq_u32(live[0], t59[0])]);
					}
					let t61: R<1> = R([vandq_u32(t39[0], live[0])]);
					let t62 = x12;
					x12 = x12.wrapping_add(1u32);
					t39 = R([vandq_u32(t39[0], live[0])]);
				}
			}
			let t63: R<1> = R([vandq_u32(t14[0], live[0])]);
			let t64 = x9;
			x9 = x9.wrapping_add(1u32);
			t14 = R([vandq_u32(t14[0], live[0])]);
		}
		if any(&live) {
			let t65 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t65[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `shape_ix_col`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i45a7f71f59c91c44(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((64u32.wrapping_add(x1.wrapping_mul(16u32)).wrapping_add(8u32).wrapping_add(x2) as u64) as usize) as *const u8).read_unaligned() as u32;
	return res;
}

/// `wv_mode`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i45a86ef88e982243(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<1>) -> R<2> {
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
		let t7 = i0e4e591f80b26cee(l, lid0, t5, x0b, x0i, x1, x2, x7);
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
				x10 = i0e4e591f80b26cee(l, lid0, t48, x0b, x0i, x1, x2, x8);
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
					x11 = i0e4e591f80b26cee(l, lid0, t70, x0b, x0i, x1, x2, x9);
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

/// `extra_col`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i45ced1c6e7bab206(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, mut x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = 0u32;
	't0: loop {
		if !(x2 < (x0.wrapping_add(24usize) as *const u32).read_unaligned()) { break; }
		let t1 = i369924d78e255c9f(l, lid0, live, x0, x2);
		let mut t2: bool = t1 == 32u32;
		if t2 {
			let t3 = x1;
			x1 = x1.wrapping_sub(1u32);
			t2 = t3 == 0u32;
		}
		if t2 {
			res = (x0.wrapping_add((64u32.wrapping_add(x2.wrapping_mul(16u32)).wrapping_add(8u32) as u64) as usize) as *const u8).read_unaligned() as u32;
			return res;
		}
		let t4 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = x1;
	return res;
}

/// `st_rel`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i45f0b33370fd0a0b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `order_rank_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i462f6cfce40c783d(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x7: *const u8 = core::ptr::null();
	let mut x6_108: u32 = 0;
	let mut x6_136: bool = false;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ic2162f4df4cdfd21(l, lid0, live, arg0, x1, x2);
	x6_108 = (t0.as_ptr().wrapping_add(108) as *const u32).read_unaligned();
	x6_136 = (t0.as_ptr().wrapping_add(136) as *const bool).read_unaligned();
	x7 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1: u32;
	if x6_136 {
		t1 = 0u32;
	} else {
		t1 = x6_108;
	}
	res = t1;
	return res;
}

/// `ch_record_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i464d7e76580f78b7(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: R<2>) -> R<1> {
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2: R<1> = R([vcltq_u32(t1[0], x2[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = splat(176u32.wrapping_mul(x4));
		let t4: R<1> = R([vaddq_u32(x1[0], t3[0])]);
		let t5: R<2>;
		let t6 = bits(&t0);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t8 = core::mem::transmute::<R<1>, [u32; 8]>(t4);
			let mut t9 = [0u32; 16];
			let mut t10 = t6;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = ic749f2aafec7a6e5(l, lid0, splat(u32::MAX), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, t8[j]);
				let t12: u64 = t11 as u64;
				t9[j] = t12 as u32;
				t9[8 + j] = (t12 >> 32) as u32;
			}
			t5 = core::mem::transmute::<[u32; 16], R<2>>(t9);
		} else {
			t5 = i8349fdfae9a40bd4(l, lid0, t0, x0, t4);
		}
		let t13 = eq64(t5, x3);
		let t14: R<1> = R([vandq_u32(t0[0], t13[0])]);
		{
			let t15 = splat(176u32.wrapping_mul(x4));
			let t16: R<1> = R([vaddq_u32(x1[0], t15[0])]);
			res = R([vbslq_u32(t14[0], t16[0], res[0])]);
			live = R([vbicq_u32(live[0], t14[0])]);
		}
		let t17: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t18 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t19 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t19[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ch_pv_step`.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i46561ee2326a7aac(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2b: *const u8, x2i: u32, x3: R<1>) -> R<1> {
	let [mut x4, mut x5] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = x3;
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(28u64 as usize) as *const u8, t1, 56);
	let t3 = splat(2u32);
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	let mut t6: R<1> = t4;
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u32(x2b.wrapping_add(32u64 as usize) as *const u8, t7, 56);
		let t9: R<1>;
		let t10 = bits(&t5);
		if t10.count_ones() <= 2 {
			let t11 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t12 = core::mem::transmute::<R<1>, [u32; 8]>(t8);
			let mut t13 = [0u32; 8];
			let mut t14 = t10;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i364c5a67ee7f8991(l, lid0, splat(u32::MAX), ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, t12[j], 20u32);
				t13[j] = t15;
			}
			t9 = core::mem::transmute::<[u32; 8], R<1>>(t13);
		} else {
			t9 = ie9dee7158312ecf0(l, lid0, t5, x1, t8, 20u32);
		}
		let t16 = Z1;
		let t17: R<1> = R([vcneq_u32(t9[0], t16[0])]);
		t6 = R([vbslq_u32(t5[0], t17[0], t6[0])]);
	}
	let t18: R<1> = R([vandq_u32(live[0], t6[0])]);
	if any(&t18) {
		let t19 = Z1;
		let t20: R<1> = R([vceqq_u32(x3[0], t19[0])]);
		let t21: R<1> = R([vandq_u32(t18[0], t20[0])]);
		{
			let t22 = splat(4294967294u32);
			res = R([vbslq_u32(t21[0], t22[0], res[0])]);
			live = R([vbicq_u32(live[0], t21[0])]);
		}
		let t23: R<1> = R([vandq_u32(t18[0], live[0])]);
		if any(&t23) {
			let t24 = splat(1u32);
			let t25: R<1> = R([vsubq_u32(x3[0], t24[0])]);
			x4 = R([vbslq_u32(t23[0], t25[0], x4[0])]);
		}
	}
	if any(&live) {
		let t26 = ix_on(live, t0);
		let t27 = ld_u64(x2b as *const u8, t26, 56);
		let t28 = ix_on(live, t0);
		let t29 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t28, 56);
		let t30 = splat64(0i64 as u64);
		x5 = ifcf376b0e11d9b4f(l, lid0, live, x0, t27, t29, 1i32 != 0, t30, t30);
		let mut t31 = live;
		loop {
			let t32 = splat(4294967295u32);
			let t33: R<1> = R([vcneq_u32(x5[0], t32[0])]);
			t31 = R([vandq_u32(t31[0], t33[0])]);
			if !any(&t31) { break; }
			let mut t34 = Z1;
			let t35 = ix_on(t31, t0);
			let t36 = ld_u32(x2b.wrapping_add(28u64 as usize) as *const u8, t35, 56);
			let t37 = ix_on(t31, t0);
			let t38 = ld_u32(x2b.wrapping_add(32u64 as usize) as *const u8, t37, 56);
			let t39 = i5f6f8f803e027156(l, lid0, t31, x0, x1, t36, t38, x5);
			let t40: R<1> = R([vmvnq_u32(t39[0])]);
			let t41: R<1> = R([vandq_u32(t31[0], t40[0])]);
			if any(&t41) {
				t34 = R([vorrq_u32(t34[0], t41[0])]);
			}
			let t42: R<1> = R([vbicq_u32(vandq_u32(t31[0], live[0]), t34[0])]);
			if any(&t42) {
				let t43 = Z1;
				let t44: R<1> = R([vceqq_u32(x4[0], t43[0])]);
				let t45: R<1> = R([vandq_u32(t42[0], t44[0])]);
				{
					res = R([vbslq_u32(t45[0], x5[0], res[0])]);
					live = R([vbicq_u32(live[0], t45[0])]);
				}
				let t46: R<1> = R([vbicq_u32(vandq_u32(t42[0], live[0]), t34[0])]);
				if any(&t46) {
					let t47 = x4;
					x4 = R([vaddq_u32(x4[0], t46[0])]);
				}
			}
			let t48: R<1> = R([vandq_u32(t31[0], live[0])]);
			if any(&t48) {
				let t49 = ix_on(t48, t0);
				let t50 = ld_u64(x2b as *const u8, t49, 56);
				let t51 = ix_on(t48, t0);
				let t52 = ld_u64(x2b.wrapping_add(8u64 as usize) as *const u8, t51, 56);
				let t53 = i28f2cc2fe7408237(l, lid0, t48, x0, x5);
				let t54 = ia88efc4e3f2d8073(l, lid0, t48, x0, x5);
				let t55 = ifcf376b0e11d9b4f(l, lid0, t48, x0, t50, t52, 0i32 != 0, t53, t54);
				x5 = R([vbslq_u32(t48[0], t55[0], x5[0])]);
			}
			t31 = R([vandq_u32(t31[0], live[0])]);
		}
		if any(&live) {
			let t56 = splat(4294967295u32);
			res = R([vbslq_u32(live[0], t56[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `probe_bound`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i466fc70e958dbce4(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let mut x3: u32 = 0;
	let mut x17: u32 = 0;
	let mut x21: u32 = 0;
	let mut x24: u32 = 0;
	let mut x28: u32 = 0;
	let mut x30: u32 = 0;
	let [mut x1, mut x2, mut x4, mut x5, mut x7, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x18, mut x20, mut x25, mut x27, mut x23_0, mut x23_4] = [Z1; 19];
	let [mut x6, mut x8, mut x19, mut x22, mut x26, mut x29] = [Z2; 6];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	x1 = t0;
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	x2 = ld_u32(x0b.wrapping_add(140u64 as usize) as *const u8, t2, 208);
	let mut t3 = live;
	loop {
		let t4 = splat(4294967295u32);
		let t5: R<1> = R([vcneq_u32(x2[0], t4[0])]);
		t3 = R([vandq_u32(t3[0], t5[0])]);
		if !any(&t3) { break; }
		let mut t6 = Z1;
		let t7 = ix_on(t3, t1);
		let t8 = ld_u64(x0b as *const u8, t7, 208);
		let t9 = i8606449c724b172b(l, lid0, t3, t8, x2);
		x4 = x2;
		let t10 = iota(0u32);
		let t11 = ix_on(t3, t10);
		let t12 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t11, 80);
		let t13 = ix_on(t3, t10);
		let t14 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t13, 80);
		x5 = R([vsubq_u32(t12[0], t14[0])]);
		let t15 = ix_on(t3, t10);
		let t16 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t15, 80);
		x2 = R([vbslq_u32(t3[0], t16[0], x2[0])]);
		let t17 = core::mem::transmute::<R<1>, [u32; 8]>(t3);
		for j in 0..8 { if t17[j] != 0 { core::ptr::copy(((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), (x0b.wrapping_add(16u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 80); } }
		let t18: R<1> = R([vceqq_u32(x5[0], t0[0])]);
		let t19: R<1> = R([vandq_u32(t3[0], t18[0])]);
		if any(&t19) {
			t6 = R([vorrq_u32(t6[0], t19[0])]);
		}
		let t20: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t6[0])]);
		if any(&t20) {
			let t21 = ix_on(t20, t10);
			let t22 = ld_u8((t9.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t21, 80);
			let t23: R<1> = R([vtstq_u32(t22[0], t22[0])]);
			let t24: R<1> = R([vandq_u32(t20[0], t23[0])]);
			if any(&t24) {
				let t25 = ix_on(t24, t1);
				let t26 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t25, 208);
				let t27: R<1> = R([vcneq_u32(t26[0], t0[0])]);
				let mut t28 = Z2;
				let t29: R<1> = R([vandq_u32(t24[0], t27[0])]);
				let t30: R<1> = R([vbicq_u32(t24[0], t27[0])]);
				if any(&t29) {
					let t31 = ix_on(t29, t10);
					let t32 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t31, 80);
					let t33: R<1>;
					let t34 = bits(&t29);
					if t34.count_ones() <= 2 {
						let mut t35 = [0u32; 8];
						let mut t36 = t34;
						while t36 != 0 {
							let j = t36.trailing_zeros() as usize;
							t36 &= t36 - 1;
							let t37 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), 0u32);
							t35[j] = t37;
						}
						t33 = core::mem::transmute::<[u32; 8], R<1>>(t35);
					} else {
						let t38: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(208))]);
						let t39: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(208))]);
						let t40 = cat_w(lo(t38), lo(t39));
						let t41 = splat64(x0b as usize as u64) + t40;
						let t42 = cat_w(lo(t41), hi(t41));
						t33 = i046cb95311d890c8(l, lid0, t29, t42, t0);
					}
					let t43 = splat(8u32);
					let t44: R<1> = R([vmulq_u32(t43[0], t33[0])]);
					let t45 = splat(648u32);
					let t46: R<1> = R([vaddq_u32(t45[0], t44[0])]);
					let t47: R<1> = R([t46[0]]);
					let t48 = t32 + cat_w(t47, Z1);
					let t49 = lda_u64(t48, t29);
					t28 = R(core::array::from_fn(|r| vbslq_u32(t29[0], t49[r], t28[r])));
				}
				{
					let t50 = splat64(0u64);
					t28 = R(core::array::from_fn(|r| vbslq_u32(t30[0], t50[r], t28[r])));
				}
				x6 = t28;
				let t51 = eq64(x6, splat64(0u64));
				let t52: R<1> = R([vandq_u32(t24[0], t51[0])]);
				if any(&t52) {
					let t53: R<1> = R([vaddq_u32(x1[0], x5[0])]);
					x1 = R([vbslq_u32(t52[0], t53[0], x1[0])]);
					t6 = R([vorrq_u32(t6[0], t52[0])]);
				}
				let t54: R<1> = R([vbicq_u32(vandq_u32(t24[0], live[0]), t6[0])]);
				if any(&t54) {
					let t55 = ix_on(t54, t10);
					let t56 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t55, 80);
					let t57 = t56 + splat64(632u64);
					x7 = lda_u32(t57, t54);
					let t58: R<2>;
					let t59 = bits(&t54);
					if t59.count_ones() <= 2 {
						let t60 = core::mem::transmute::<R<2>, [u32; 16]>(x6);
						let t61 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
						let mut t62 = [0u32; 16];
						let mut t63 = t59;
						while t63 != 0 {
							let j = t63.trailing_zeros() as usize;
							t63 &= t63 - 1;
							let t64 = i76770aa9d4fe605b(l, lid0, splat(u32::MAX), (t60[8 + j] as u64) << 32 | t60[j] as u64, t61[j]);
							let t65: u64 = t64;
							t62[j] = t65 as u32;
							t62[8 + j] = (t65 >> 32) as u32;
						}
						t58 = core::mem::transmute::<[u32; 16], R<2>>(t62);
					} else {
						t58 = i37f75ddbc29308b4(l, lid0, t54, x6, x7);
					}
					x8 = t58;
					let t66 = ix_on(t54, t10);
					let t67 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t66, 80);
					let t68: R<2>;
					let t69 = bits(&t54);
					if t69.count_ones() <= 2 {
						let mut t70 = [0u32; 16];
						let mut t71 = t69;
						while t71 != 0 {
							let j = t71.trailing_zeros() as usize;
							t71 &= t71 - 1;
							let t72 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), 0u32);
							let t73: u64 = t72 as u64;
							t70[j] = t73 as u32;
							t70[8 + j] = (t73 >> 32) as u32;
						}
						t68 = core::mem::transmute::<[u32; 16], R<2>>(t70);
					} else {
						let t74: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(208))]);
						let t75: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(208))]);
						let t76 = cat_w(lo(t74), lo(t75));
						let t77 = splat64(x0b as usize as u64) + t76;
						let t78 = cat_w(lo(t77), hi(t77));
						t68 = ib450a0b110bca58b(l, lid0, t54, t78, 0u32);
					}
					let t79: R<1>;
					let t80 = bits(&t54);
					if t80.count_ones() <= 2 {
						let t81 = core::mem::transmute::<R<2>, [u32; 16]>(t68);
						let t82 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
						let mut t83 = [0u32; 8];
						let mut t84 = t80;
						while t84 != 0 {
							let j = t84.trailing_zeros() as usize;
							t84 &= t84 - 1;
							let t85 = i87318ad3e22927be(l, lid0, splat(u32::MAX), ((t81[8 + j] as u64) << 32 | t81[j] as u64) as i64, t82[j]);
							t83[j] = t85;
						}
						t79 = core::mem::transmute::<[u32; 8], R<1>>(t83);
					} else {
						t79 = i3e5aa0d5c66006d2(l, lid0, t54, t68, x7);
					}
					let t86 = splat(4u32);
					let t87: R<1> = R([vmulq_u32(t86[0], t79[0])]);
					let t88: R<1> = R([t87[0]]);
					let t89 = x6 + cat_w(t88, Z1);
					let t90 = t67 + t89;
					x9 = lda_u32(t90, t54);
					let mut t91 = t54;
					loop {
						let t92: R<1> = R([vcneq_u32(x9[0], t0[0])]);
						t91 = R([vandq_u32(t91[0], t92[0])]);
						if !any(&t91) { break; }
						let t93 = ix_on(t91, t10);
						let t94 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t93, 80);
						let t95: R<1> = R([vaddq_u32(t94[0], x9[0])]);
						let t96 = splat(1u32);
						let t97: R<1> = R([vsubq_u32(t95[0], t96[0])]);
						let t98 = ix_on(t91, t1);
						let t99 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t98, 208);
						let t100: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(208))]);
						let t101: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(208))]);
						let t102 = cat_w(lo(t100), lo(t101));
						let t103 = splat64(x0b as usize as u64) + t102;
						let t104 = cat_w(lo(t103), hi(t103));
						let t105 = i086b432f25f1b3e0(l, lid0, t91, t104, t9.as_ptr() as *const u8, 0u32, t97, t99);
						let t106 = splat(0i32 as u32);
						let t107: R<1> = R([vceqq_u32(t105[0], t106[0])]);
						let t108: R<1> = R([vandq_u32(t91[0], t107[0])]);
						let mut t109: R<1> = t107;
						if any(&t108) {
							let t110 = ix_on(t108, t10);
							let t111 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t110, 80);
							let t112: R<1> = R([vaddq_u32(t111[0], x9[0])]);
							let t113: R<1> = R([vsubq_u32(t112[0], t96[0])]);
							let t114: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(208))]);
							let t115: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(208))]);
							let t116 = cat_w(lo(t114), lo(t115));
							let t117 = splat64(x0b as usize as u64) + t116;
							let t118 = cat_w(lo(t117), hi(t117));
							let t119 = i6ba7b517d615110a(l, lid0, t108, t118, t9.as_ptr() as *const u8, 0u32, t113);
							let t120: R<1> = R([vmvnq_u32(t119[0])]);
							t109 = R([vbslq_u32(t108[0], t120[0], t109[0])]);
						}
						let t121: R<1> = R([vandq_u32(t91[0], t109[0])]);
						{
							let t122 = x1;
							x1 = R([vsubq_u32(x1[0], t121[0])]);
						}
						let t123: R<1> = R([vandq_u32(t91[0], live[0])]);
						if any(&t123) {
							let t124 = ix_on(t123, t10);
							let t125 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t124, 80);
							let t126: R<1> = R([vsubq_u32(x9[0], t96[0])]);
							let t127: R<1> = R([vmulq_u32(t86[0], t126[0])]);
							let t128: R<1> = R([t127[0]]);
							let t129 = x8 + cat_w(t128, Z1);
							let t130 = t125 + t129;
							let t131 = lda_u32(t130, t123);
							x9 = R([vbslq_u32(t123[0], t131[0], x9[0])]);
						}
					}
					t6 = R([vorrq_u32(t6[0], t54[0])]);
				}
			}
			let t132: R<1> = R([vbicq_u32(vandq_u32(t20[0], live[0]), t6[0])]);
			if any(&t132) {
				let t133 = ix_on(t132, t1);
				let t134 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t133, 208);
				let t135: R<1> = R([vcneq_u32(t134[0], t0[0])]);
				let t136: R<1> = R([vandq_u32(t132[0], t135[0])]);
				let mut t137: R<1> = t135;
				if any(&t136) {
					let t138: R<1>;
					let t139 = bits(&t136);
					if t139.count_ones() <= 2 {
						let t140 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
						let mut t141 = [0u32; 8];
						let mut t142 = t139;
						while t142 != 0 {
							let j = t142.trailing_zeros() as usize;
							t142 &= t142 - 1;
							let t143 = i97abe7a30354f859(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), t140[j]);
							t141[j] = if t143 { u32::MAX } else { 0 };
						}
						t138 = core::mem::transmute::<[u32; 8], R<1>>(t141);
					} else {
						t138 = i5b9b270e9562338a(l, lid0, t136, x0b, x0i, x4);
					}
					let t144: R<1> = R([vmvnq_u32(t138[0])]);
					t137 = R([vbslq_u32(t136[0], t144[0], t137[0])]);
				}
				let t145: R<1> = R([vandq_u32(t132[0], t137[0])]);
				if any(&t145) {
					t6 = R([vorrq_u32(t6[0], t145[0])]);
				}
				let t146: R<1> = R([vbicq_u32(vandq_u32(t132[0], live[0]), t6[0])]);
				if any(&t146) {
					let t147 = ibe189199c7c1274f(l, lid0, t146, x0b, x0i, t9.as_ptr() as *const u8, 0u32);
					let t148: R<1> = R([vandq_u32(t146[0], t147[0])]);
					if any(&t148) {
						let t149 = ix_on(t148, t1);
						let t150 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t149, 208);
						let t151 = ix_on(t148, t1);
						let t152 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t151, 208);
						let t153: R<1> = R([vsubq_u32(t150[0], t152[0])]);
						let t154: R<1> = R([vaddq_u32(x1[0], t153[0])]);
						x1 = R([vbslq_u32(t148[0], t154[0], x1[0])]);
						t6 = R([vorrq_u32(t6[0], t148[0])]);
					}
					let t155: R<1> = R([vbicq_u32(vandq_u32(t146[0], live[0]), t6[0])]);
					if any(&t155) {
						let t156 = ix_on(t155, t1);
						let t157 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t156, 208);
						let t158: R<1> = R([vceqq_u32(t157[0], t0[0])]);
						let t159: R<1> = R([vandq_u32(t155[0], t158[0])]);
						if any(&t159) {
							let t160: R<1> = R([vaddq_u32(x1[0], x5[0])]);
							x1 = R([vbslq_u32(t159[0], t160[0], x1[0])]);
							t6 = R([vorrq_u32(t6[0], t159[0])]);
						}
						let t161: R<1> = R([vbicq_u32(vandq_u32(t155[0], live[0]), t6[0])]);
						if any(&t161) {
							x10 = t0;
							let mut t162 = t161;
							loop {
								let t163 = ix_on(t162, t1);
								let t164 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t163, 208);
								let t165: R<1> = R([vcltq_u32(x10[0], t164[0])]);
								let t166 = ix_on(t162, t10);
								let t167 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(56u64 as usize) as *const u8, t166, 80);
								let t168: R<1> = R([vcltq_u32(x10[0], t167[0])]);
								let t169: R<1> = R([vandq_u32(t165[0], t168[0])]);
								let t170: R<1> = R([vandq_u32(t162[0], t169[0])]);
								let mut t171: R<1> = t169;
								if any(&t170) {
									let t172 = ix_on(t170, t10);
									let t173 = ld_u64((t9.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t172, 80);
									let t174: R<1> = R([x10[0]]);
									let t175 = t173 + cat_w(t174, Z1);
									let t176 = lda_u8(t175, t170);
									let t177: R<1>;
									let t178 = bits(&t170);
									if t178.count_ones() <= 2 {
										let t179 = core::mem::transmute::<R<1>, [u32; 8]>(x10);
										let mut t180 = [0u32; 8];
										let mut t181 = t178;
										while t181 != 0 {
											let j = t181.trailing_zeros() as usize;
											t181 &= t181 - 1;
											let t182 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), t179[j]);
											t180[j] = t182;
										}
										t177 = core::mem::transmute::<[u32; 8], R<1>>(t180);
									} else {
										let t183: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(208))]);
										let t184: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(208))]);
										let t185 = cat_w(lo(t183), lo(t184));
										let t186 = splat64(x0b as usize as u64) + t185;
										let t187 = cat_w(lo(t186), hi(t186));
										t177 = i046cb95311d890c8(l, lid0, t170, t187, x10);
									}
									let t188: R<1> = R([vceqq_u32(t176[0], t177[0])]);
									t171 = R([vbslq_u32(t170[0], t188[0], t171[0])]);
								}
								t162 = R([vandq_u32(t162[0], t171[0])]);
								if !any(&t162) { break; }
								let t189 = x10;
								x10 = R([vsubq_u32(x10[0], t162[0])]);
							}
							let t190 = ix_on(t161, t1);
							let t191 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t190, 208);
							let t192: R<1> = R([vceqq_u32(x10[0], t191[0])]);
							let t193: R<1> = R([vandq_u32(t161[0], t192[0])]);
							if any(&t193) {
								let t194 = ix_on(t193, t10);
								x11 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t194, 80);
								let t195 = ix_on(t193, t10);
								x12 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t195, 80);
								let mut t196 = t193;
								loop {
									let t197: R<1> = R([vcltq_u32(x11[0], x12[0])]);
									t196 = R([vandq_u32(t196[0], t197[0])]);
									if !any(&t196) { break; }
									let t198: R<1> = R([vaddq_u32(x11[0], x12[0])]);
									x13 = R([vshlq_u32(t198[0], vdupq_n_s32(-1))]);
									let t199: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(208))]);
									let t200: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(208))]);
									let t201 = cat_w(lo(t199), lo(t200));
									let t202 = splat64(x0b as usize as u64) + t201;
									let t203 = cat_w(lo(t202), hi(t202));
									let t204 = i086b432f25f1b3e0(l, lid0, t196, t203, t9.as_ptr() as *const u8, 0u32, x13, x10);
									let t205 = splat(0i32 as u32);
									let t206: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t204[0]), vreinterpretq_s32_u32(t205[0]))]);
									let t207: R<1> = R([vandq_u32(t196[0], t206[0])]);
									{
										let t208 = splat(1u32);
										let t209: R<1> = R([vaddq_u32(x13[0], t208[0])]);
										x11 = R([vbslq_u32(t207[0], t209[0], x11[0])]);
									}
									let t210: R<1> = R([vbicq_u32(t196[0], t206[0])]);
									{
										x12 = R([vbslq_u32(t210[0], x13[0], x12[0])]);
									}
								}
								x14 = x11;
								let t211 = ix_on(t193, t10);
								x12 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t211, 80);
								let mut t212 = t193;
								loop {
									let t213: R<1> = R([vcltq_u32(x11[0], x12[0])]);
									t212 = R([vandq_u32(t212[0], t213[0])]);
									if !any(&t212) { break; }
									let t214: R<1> = R([vaddq_u32(x11[0], x12[0])]);
									x15 = R([vshlq_u32(t214[0], vdupq_n_s32(-1))]);
									let t215: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(208))]);
									let t216: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(208))]);
									let t217 = cat_w(lo(t215), lo(t216));
									let t218 = splat64(x0b as usize as u64) + t217;
									let t219 = cat_w(lo(t218), hi(t218));
									let t220 = i086b432f25f1b3e0(l, lid0, t212, t219, t9.as_ptr() as *const u8, 0u32, x15, x10);
									let t221 = splat(0i32 as u32);
									let t222: R<1> = R([vcleq_s32(vreinterpretq_s32_u32(t220[0]), vreinterpretq_s32_u32(t221[0]))]);
									let t223: R<1> = R([vandq_u32(t212[0], t222[0])]);
									{
										let t224 = splat(1u32);
										let t225: R<1> = R([vaddq_u32(x15[0], t224[0])]);
										x11 = R([vbslq_u32(t223[0], t225[0], x11[0])]);
									}
									let t226: R<1> = R([vbicq_u32(t212[0], t222[0])]);
									{
										x12 = R([vbslq_u32(t226[0], x15[0], x12[0])]);
									}
								}
								let t227: R<1> = R([vsubq_u32(x11[0], x14[0])]);
								let t228: R<1> = R([vaddq_u32(x1[0], t227[0])]);
								x1 = R([vbslq_u32(t193[0], t228[0], x1[0])]);
								t6 = R([vorrq_u32(t6[0], t193[0])]);
							}
							let t229: R<1> = R([vbicq_u32(vandq_u32(t161[0], live[0]), t6[0])]);
							if any(&t229) {
								x16 = t4;
								x17 = 0u32;
								let t230: R<1>;
								let t231 = bits(&t229);
								if t231.count_ones() <= 2 {
									let mut t232 = [0u32; 8];
									let mut t233 = t231;
									while t233 != 0 {
										let j = t233.trailing_zeros() as usize;
										t233 &= t233 - 1;
										let t234: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
										let t235 = id58af15ebada9a13(l, lid0, splat(u32::MAX), t234);
										t232[j] = t235;
									}
									t230 = core::mem::transmute::<[u32; 8], R<1>>(t232);
								} else {
									t230 = i1d154bedb7f4de09(l, lid0, t229, t9.as_ptr() as *const u8, 0u32);
								}
								x18 = t230;
								let mut t236 = t229;
								loop {
									let t237 = splat(x17);
									let t238: R<1> = R([vcltq_u32(t237[0], x18[0])]);
									let t239: R<1> = R([vceqq_u32(x16[0], t4[0])]);
									let t240: R<1> = R([vandq_u32(t238[0], t239[0])]);
									t236 = R([vandq_u32(t236[0], t240[0])]);
									if !any(&t236) { break; }
									let mut t241 = Z1;
									let t242: R<2>;
									let t243 = bits(&t236);
									if t243.count_ones() <= 2 {
										let mut t244 = [0u32; 16];
										let mut t245 = t243;
										while t245 != 0 {
											let j = t245.trailing_zeros() as usize;
											t245 &= t245 - 1;
											let t246: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
											let t247 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), t246, x17);
											let t248: u64 = t247 as usize as u64;
											t244[j] = t248 as u32;
											t244[8 + j] = (t248 >> 32) as u32;
										}
										t242 = core::mem::transmute::<[u32; 16], R<2>>(t244);
									} else {
										t242 = i8c672693af5a6bcf(l, lid0, t236, t9.as_ptr() as *const u8, 0u32, x17);
									}
									x19 = t242;
									let t249 = addrs_w(x19, t236);
									let t250 = x19 + splat64(4u64);
									let t251: [usize; 8] = core::array::from_fn(|j| t249[j].wrapping_add(4u64 as u64 as usize));
									let t252 = ldj_u32(|j| (t251[j] as *const u8) as *const u8);
									let t253 = splat(2u32);
									let t254: R<1> = R([vceqq_u32(t252[0], t253[0])]);
									let t255 = x19 + splat64(0u64);
									let t256: [usize; 8] = core::array::from_fn(|j| t249[j].wrapping_add(0u64 as u64 as usize));
									let t257 = ldj_u32(|j| (t256[j] as *const u8) as *const u8);
									let t258 = ix_on(t236, t1);
									let t259 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t258, 208);
									let t260: R<1> = R([vcgeq_u32(t257[0], t259[0])]);
									x20 = R([vandq_u32(t254[0], t260[0])]);
									x21 = 0u32;
									let mut t261 = t236;
									loop {
										let t262 = ix_on(t261, t1);
										let t263 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t262, 208);
										let t264 = splat(x21);
										let t265: R<1> = R([vcltq_u32(t264[0], t263[0])]);
										let t266: R<1> = R([vandq_u32(t265[0], x20[0])]);
										t261 = R([vandq_u32(t261[0], t266[0])]);
										if !any(&t261) { break; }
										let t267: R<1>;
										let t268 = bits(&t261);
										if t268.count_ones() <= 2 {
											let t269 = core::mem::transmute::<R<2>, [u32; 16]>(x19);
											let mut t270 = [0u32; 8];
											let mut t271 = t268;
											while t271 != 0 {
												let j = t271.trailing_zeros() as usize;
												t271 &= t271 - 1;
												let t272 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t269[8 + j] as u64) << 32 | t269[j] as u64) as usize as *const u8, x21);
												t270[j] = t272;
											}
											t267 = core::mem::transmute::<[u32; 8], R<1>>(t270);
										} else {
											let t273 = splat(x21);
											t267 = i71630803d8011a34(l, lid0, t261, x19, t273);
										}
										let t274: R<1>;
										let t275 = bits(&t261);
										if t275.count_ones() <= 2 {
											let mut t276 = [0u32; 8];
											let mut t277 = t275;
											while t277 != 0 {
												let j = t277.trailing_zeros() as usize;
												t277 &= t277 - 1;
												let t278 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), x21);
												t276[j] = t278;
											}
											t274 = core::mem::transmute::<[u32; 8], R<1>>(t276);
										} else {
											let t279: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(208))]);
											let t280: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(208))]);
											let t281 = cat_w(lo(t279), lo(t280));
											let t282 = splat64(x0b as usize as u64) + t281;
											let t283 = cat_w(lo(t282), hi(t282));
											let t284 = splat(x21);
											t274 = i046cb95311d890c8(l, lid0, t261, t283, t284);
										}
										let t285: R<1> = R([vceqq_u32(t267[0], t274[0])]);
										x20 = R([vbslq_u32(t261[0], t285[0], x20[0])]);
										let t286: R<1> = R([vandq_u32(t261[0], live[0])]);
										let t287 = x21;
										x21 = x21.wrapping_add(1u32);
									}
									let t288: R<1> = R([vmvnq_u32(x20[0])]);
									let t289: R<1> = R([vandq_u32(t236[0], t288[0])]);
									if any(&t289) {
										t241 = R([vorrq_u32(t241[0], t289[0])]);
									}
									let t290: R<1> = R([vbicq_u32(vandq_u32(t236[0], live[0]), t241[0])]);
									if any(&t290) {
										let t291: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(208))]);
										let t292: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(208))]);
										let t293 = cat_w(lo(t291), lo(t292));
										let t294 = splat64(x0b as usize as u64) + t293;
										let t295 = cat_w(lo(t294), hi(t294));
										iaa884c4a758c8f56(l, lid0, t290, t295, x19);
										let t296 = ix_on(t290, t1);
										let t297 = ld_u32(x0b.wrapping_add(164u64 as usize) as *const u8, t296, 208);
										let t298 = ix_on(t290, t1);
										let t299 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t298, 208);
										let t300: R<1> = R([vsubq_u32(t297[0], t299[0])]);
										x16 = R([vbslq_u32(t290[0], t300[0], x16[0])]);
									}
									let t301: R<1> = R([vandq_u32(t236[0], live[0])]);
									let t302 = x17;
									x17 = x17.wrapping_add(1u32);
								}
								let t303: R<1> = R([vceqq_u32(x16[0], t4[0])]);
								let t304 = ix_on(t229, t1);
								let t305 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t304, 208);
								let t306 = splat(1u32);
								let t307: R<1> = R([vceqq_u32(t305[0], t306[0])]);
								let t308: R<1> = R([vandq_u32(t303[0], t307[0])]);
								let t309 = ix_on(t229, t10);
								let t310 = ld_u64((t9.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t309, 80);
								let t311 = ne64(t310, splat64(0u64));
								let t312: R<1> = R([vandq_u32(t308[0], t311[0])]);
								let t313 = ix_on(t229, t10);
								let t314 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t313, 80);
								let t315 = splat(2u32);
								let t316: R<1> = R([vcneq_u32(t314[0], t315[0])]);
								let t317: R<1> = R([vandq_u32(t312[0], t316[0])]);
								let t318: R<1> = R([vandq_u32(t229[0], t317[0])]);
								if any(&t318) {
									let t319 = ix_on(t318, t10);
									let t320 = ld_u64((t9.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t319, 80);
									let t321: R<1>;
									let t322 = bits(&t318);
									if t322.count_ones() <= 2 {
										let mut t323 = [0u32; 8];
										let mut t324 = t322;
										while t324 != 0 {
											let j = t324.trailing_zeros() as usize;
											t324 &= t324 - 1;
											let t325 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), 0u32);
											t323[j] = t325;
										}
										t321 = core::mem::transmute::<[u32; 8], R<1>>(t323);
									} else {
										let t326: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(208))]);
										let t327: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(208))]);
										let t328 = cat_w(lo(t326), lo(t327));
										let t329 = splat64(x0b as usize as u64) + t328;
										let t330 = cat_w(lo(t329), hi(t329));
										t321 = i046cb95311d890c8(l, lid0, t318, t330, t0);
									}
									let t331: R<2>;
									let t332 = bits(&t318);
									if t332.count_ones() <= 2 {
										let t333 = core::mem::transmute::<R<2>, [u32; 16]>(t320);
										let t334 = core::mem::transmute::<R<1>, [u32; 8]>(t321);
										let mut t335 = [0u32; 16];
										let mut t336 = t332;
										while t336 != 0 {
											let j = t336.trailing_zeros() as usize;
											t336 &= t336 - 1;
											let t337 = i82c196956b6d4d35(l, lid0, splat(u32::MAX), ((t333[8 + j] as u64) << 32 | t333[j] as u64) as usize as *const u8, t334[j]);
											let t338: u64 = t337 as usize as u64;
											t335[j] = t338 as u32;
											t335[8 + j] = (t338 >> 32) as u32;
										}
										t331 = core::mem::transmute::<[u32; 16], R<2>>(t335);
									} else {
										t331 = i041a820f3f3153ad(l, lid0, t318, t320, t321);
									}
									x22 = t331;
									let t339 = addrs_w(x22, t318);
									let t340 = ne64(x22, splat64(0u64));
									let t341: R<1> = R([vandq_u32(t318[0], t340[0])]);
									if any(&t341) {
										let t342: R<2>;
										let t343 = bits(&t341);
										if t343.count_ones() <= 2 {
											let mut t344 = [0u32; 16];
											let mut t345 = t343;
											while t345 != 0 {
												let j = t345.trailing_zeros() as usize;
												t345 &= t345 - 1;
												let t346 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), 0u32);
												let t347: u64 = t346 as u64;
												t344[j] = t347 as u32;
												t344[8 + j] = (t347 >> 32) as u32;
											}
											t342 = core::mem::transmute::<[u32; 16], R<2>>(t344);
										} else {
											let t348: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(208))]);
											let t349: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(208))]);
											let t350 = cat_w(lo(t348), lo(t349));
											let t351 = splat64(x0b as usize as u64) + t350;
											let t352 = cat_w(lo(t351), hi(t351));
											t342 = ib450a0b110bca58b(l, lid0, t341, t352, 0u32);
										}
										let t353 = i76916c19f6a6947e(l, lid0, t341, x22, t342);
										let t354 = ix_on(t341, t10);
										let t355 = ld_u32((t353.as_ptr() as *const u8) as *const u8, t354, 8);
										x23_0 = R([vbslq_u32(t341[0], t355[0], x23_0[0])]);
										let t356 = ix_on(t341, t10);
										let t357 = ld_u32((t353.as_ptr() as *const u8).wrapping_add(4) as *const u8, t356, 8);
										x23_4 = R([vbslq_u32(t341[0], t357[0], x23_4[0])]);
										let t358: R<1> = R([vsubq_u32(x23_4[0], x23_0[0])]);
										x16 = R([vbslq_u32(t341[0], t358[0], x16[0])]);
									}
								}
								x24 = 0u32;
								let t359: R<1>;
								let t360 = bits(&t229);
								if t360.count_ones() <= 2 {
									let mut t361 = [0u32; 8];
									let mut t362 = t360;
									while t362 != 0 {
										let j = t362.trailing_zeros() as usize;
										t362 &= t362 - 1;
										let t363: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
										let t364 = id58af15ebada9a13(l, lid0, splat(u32::MAX), t363);
										t361[j] = t364;
									}
									t359 = core::mem::transmute::<[u32; 8], R<1>>(t361);
								} else {
									t359 = i1d154bedb7f4de09(l, lid0, t229, t9.as_ptr() as *const u8, 0u32);
								}
								x25 = t359;
								let mut t365 = t229;
								loop {
									let t366 = splat(x24);
									let t367: R<1> = R([vcltq_u32(t366[0], x25[0])]);
									let t368: R<1> = R([vceqq_u32(x16[0], t4[0])]);
									let t369: R<1> = R([vandq_u32(t367[0], t368[0])]);
									t365 = R([vandq_u32(t365[0], t369[0])]);
									if !any(&t365) { break; }
									let mut t370 = Z1;
									let t371: R<2>;
									let t372 = bits(&t365);
									if t372.count_ones() <= 2 {
										let mut t373 = [0u32; 16];
										let mut t374 = t372;
										while t374 != 0 {
											let j = t374.trailing_zeros() as usize;
											t374 &= t374 - 1;
											let t375: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
											let t376 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), t375, x24);
											let t377: u64 = t376 as usize as u64;
											t373[j] = t377 as u32;
											t373[8 + j] = (t377 >> 32) as u32;
										}
										t371 = core::mem::transmute::<[u32; 16], R<2>>(t373);
									} else {
										t371 = i8c672693af5a6bcf(l, lid0, t365, t9.as_ptr() as *const u8, 0u32, x24);
									}
									x26 = t371;
									let t378 = addrs_w(x26, t365);
									let t379 = x26 + splat64(4u64);
									let t380: [usize; 8] = core::array::from_fn(|j| t378[j].wrapping_add(4u64 as u64 as usize));
									let t381 = ldj_u32(|j| (t380[j] as *const u8) as *const u8);
									let t382: R<1> = R([vceqq_u32(t381[0], t0[0])]);
									let t383 = x26 + splat64(0u64);
									let t384: [usize; 8] = core::array::from_fn(|j| t378[j].wrapping_add(0u64 as u64 as usize));
									let t385 = ldj_u32(|j| (t384[j] as *const u8) as *const u8);
									let t386 = ix_on(t365, t1);
									let t387 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t386, 208);
									let t388: R<1> = R([vceqq_u32(t385[0], t387[0])]);
									x27 = R([vandq_u32(t382[0], t388[0])]);
									x28 = 0u32;
									let mut t389 = t365;
									loop {
										let t390 = ix_on(t389, t1);
										let t391 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t390, 208);
										let t392 = splat(x28);
										let t393: R<1> = R([vcltq_u32(t392[0], t391[0])]);
										let t394: R<1> = R([vandq_u32(t393[0], x27[0])]);
										t389 = R([vandq_u32(t389[0], t394[0])]);
										if !any(&t389) { break; }
										let t395: R<1>;
										let t396 = bits(&t389);
										if t396.count_ones() <= 2 {
											let t397 = core::mem::transmute::<R<2>, [u32; 16]>(x26);
											let mut t398 = [0u32; 8];
											let mut t399 = t396;
											while t399 != 0 {
												let j = t399.trailing_zeros() as usize;
												t399 &= t399 - 1;
												let t400 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t397[8 + j] as u64) << 32 | t397[j] as u64) as usize as *const u8, x28);
												t398[j] = t400;
											}
											t395 = core::mem::transmute::<[u32; 8], R<1>>(t398);
										} else {
											let t401 = splat(x28);
											t395 = i71630803d8011a34(l, lid0, t389, x26, t401);
										}
										let t402: R<1>;
										let t403 = bits(&t389);
										if t403.count_ones() <= 2 {
											let mut t404 = [0u32; 8];
											let mut t405 = t403;
											while t405 != 0 {
												let j = t405.trailing_zeros() as usize;
												t405 &= t405 - 1;
												let t406 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), x28);
												t404[j] = t406;
											}
											t402 = core::mem::transmute::<[u32; 8], R<1>>(t404);
										} else {
											let t407: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(208))]);
											let t408: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(208))]);
											let t409 = cat_w(lo(t407), lo(t408));
											let t410 = splat64(x0b as usize as u64) + t409;
											let t411 = cat_w(lo(t410), hi(t410));
											let t412 = splat(x28);
											t402 = i046cb95311d890c8(l, lid0, t389, t411, t412);
										}
										let t413: R<1> = R([vceqq_u32(t395[0], t402[0])]);
										x27 = R([vbslq_u32(t389[0], t413[0], x27[0])]);
										let t414: R<1> = R([vandq_u32(t389[0], live[0])]);
										let t415 = x28;
										x28 = x28.wrapping_add(1u32);
									}
									let t416: R<1> = R([vmvnq_u32(x27[0])]);
									let t417: R<1> = R([vandq_u32(t365[0], t416[0])]);
									if any(&t417) {
										t370 = R([vorrq_u32(t370[0], t417[0])]);
									}
									let t418: R<1> = R([vbicq_u32(vandq_u32(t365[0], live[0]), t370[0])]);
									if any(&t418) {
										x29 = splat64(2611923443488327891u64);
										x30 = 0u32;
										let mut t419 = t418;
										loop {
											let t420 = ix_on(t419, t1);
											let t421 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t420, 208);
											let t422 = splat(x30);
											let t423: R<1> = R([vcltq_u32(t422[0], t421[0])]);
											t419 = R([vandq_u32(t419[0], t423[0])]);
											if !any(&t419) { break; }
											let t424 = ix_on(t419, t10);
											let t425 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t424, 80);
											let t426: R<2>;
											let t427 = bits(&t419);
											if t427.count_ones() <= 2 {
												let mut t428 = [0u32; 16];
												let mut t429 = t427;
												while t429 != 0 {
													let j = t429.trailing_zeros() as usize;
													t429 &= t429 - 1;
													let t430 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), x30);
													let t431: u64 = t430 as u64;
													t428[j] = t431 as u32;
													t428[8 + j] = (t431 >> 32) as u32;
												}
												t426 = core::mem::transmute::<[u32; 16], R<2>>(t428);
											} else {
												let t432: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(208))]);
												let t433: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(208))]);
												let t434 = cat_w(lo(t432), lo(t433));
												let t435 = splat64(x0b as usize as u64) + t434;
												let t436 = cat_w(lo(t435), hi(t435));
												t426 = ib450a0b110bca58b(l, lid0, t419, t436, x30);
											}
											let t437: R<2>;
											let t438 = bits(&t419);
											if t438.count_ones() <= 2 {
												let t439 = core::mem::transmute::<R<2>, [u32; 16]>(t425);
												let t440 = core::mem::transmute::<R<2>, [u32; 16]>(x29);
												let t441 = core::mem::transmute::<R<2>, [u32; 16]>(t426);
												let mut t442 = [0u32; 16];
												let mut t443 = t438;
												while t443 != 0 {
													let j = t443.trailing_zeros() as usize;
													t443 &= t443 - 1;
													let t444 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), ((t439[8 + j] as u64) << 32 | t439[j] as u64) as usize as *const u8, 0u32, (t440[8 + j] as u64) << 32 | t440[j] as u64, (t441[8 + j] as u64) << 32 | t441[j] as u64);
													let t445: u64 = t444;
													t442[j] = t445 as u32;
													t442[8 + j] = (t445 >> 32) as u32;
												}
												t437 = core::mem::transmute::<[u32; 16], R<2>>(t442);
											} else {
												t437 = i9746db4fcee249a6(l, lid0, t419, t425, 0u32, x29, t426);
											}
											x29 = R(core::array::from_fn(|r| vbslq_u32(t419[0], t437[r], x29[r])));
											let t446: R<1> = R([vandq_u32(t419[0], live[0])]);
											let t447 = x30;
											x30 = x30.wrapping_add(1u32);
										}
										let t448 = ix_on(t418, t10);
										let t449 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t448, 80);
										let t450: R<2>;
										let t451 = bits(&t418);
										if t451.count_ones() <= 2 {
											let t452 = core::mem::transmute::<R<2>, [u32; 16]>(t449);
											let t453 = core::mem::transmute::<R<2>, [u32; 16]>(x29);
											let mut t454 = [0u32; 16];
											let mut t455 = t451;
											while t455 != 0 {
												let j = t455.trailing_zeros() as usize;
												t455 &= t455 - 1;
												let t456 = i3d892b08e7df27b8(l, lid0, splat(u32::MAX), ((t452[8 + j] as u64) << 32 | t452[j] as u64) as usize as *const u8, 0u32, x24, (t453[8 + j] as u64) << 32 | t453[j] as u64);
												let t457: u64 = t456;
												t454[j] = t457 as u32;
												t454[8 + j] = (t457 >> 32) as u32;
											}
											t450 = core::mem::transmute::<[u32; 16], R<2>>(t454);
										} else {
											t450 = ic27d7adb93d375ca(l, lid0, t418, t449, 0u32, x24, x29);
										}
										let t458: R<1> = R([t450[0]]);
										x16 = R([vbslq_u32(t418[0], t458[0], x16[0])]);
									}
									let t459: R<1> = R([vandq_u32(t365[0], live[0])]);
									let t460 = x24;
									x24 = x24.wrapping_add(1u32);
								}
								let t461: R<1> = R([vceqq_u32(x16[0], t4[0])]);
								let mut t462 = Z1;
								let t463: R<1> = R([vandq_u32(t229[0], t461[0])]);
								let t464: R<1> = R([vbicq_u32(t229[0], t461[0])]);
								{
									t462 = R([vbslq_u32(t463[0], x5[0], t462[0])]);
								}
								{
									t462 = R([vbslq_u32(t464[0], x16[0], t462[0])]);
								}
								let t465: R<1> = R([vaddq_u32(x1[0], t462[0])]);
								x1 = R([vbslq_u32(t229[0], t465[0], x1[0])]);
							}
						}
					}
				}
			}
		}
		let t466: R<1> = R([vandq_u32(t3[0], live[0])]);
	}
	res = x1;
	return res;
}


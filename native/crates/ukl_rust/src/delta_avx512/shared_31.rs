//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wave_head_claim_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab22b46a6d9bc68b(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x36 = [[0u8; 128]; 16];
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
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x28: u32 = 0;
	let mut x32: u32 = 0;
	let [mut x19, mut x20, mut x23, mut x24, mut x25, mut x26, mut x27, mut x30, mut x31, mut x33, mut x34, mut x35, mut x37, mut x38] = [Z1; 14];
	let mut x29 = Z2;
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
		let t11 = splat64(x15 as usize as u64);
		let t12 = splat(3u32);
		let t13 = i5eb6b67aede8ef98(l, lid0, live, t11, t0, t12);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32(x15 as *const u8, t14, 1);
		let t16: R<1> = R([vshlq_u32(t15[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
		let t17 = splat(6u32);
		let t18: R<1> = R([vcneq_u32(t16[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(live[0], t18[0])]);
		{
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		if any(&live) {
			x17 = (arg2 as *const u32).read_unaligned();
			x18 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
			x19 = i047f81433028186d(l, lid0, live, x11, x14, x15, t0, x17);
			let t20 = splat64(x15 as usize as u64);
			let t21 = Z1;
			let t22 = i5eb6b67aede8ef98(l, lid0, live, t20, t0, t21);
			let t23 = ix_on(live, t22);
			let t24 = ld_u32(x15 as *const u8, t23, 1);
			let t25 = splat64(x11 as usize as u64);
			let t26 = splat(x17);
			x20 = iec8b658c75863f83(l, lid0, live, t25, t24, t26);
			x21 = (x16.wrapping_add(320usize) as *const u32).read_unaligned().wrapping_sub(1u32);
			let t27 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t28 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t29 = i556270d6317fc0ac(l, lid0, live, arg1, t27, t28, 5u32, x18, 2u32);
			let t30 = splat64(x15 as usize as u64);
			let t31 = splat(2u32);
			let t32 = i5eb6b67aede8ef98(l, lid0, live, t30, t0, t31);
			let t33 = ix_on(live, t32);
			x23 = ld_u32(x15 as *const u8, t33, 1);
			let t34 = i5edbeee4f68fe844(l, lid0, live, x11, x14, x15, t0, x17);
			let t35 = splat(4294967295u32);
			x24 = R([vcneq_u32(t34[0], t35[0])]);
			x25 = i89467fc391a1afe0(l, lid0, live, x11, x14, x15, t0, x17, x18);
			let t36 = i32d1d5f512ce29f6(l, lid0, live, arg0, x11, x12, x13, x14, t29.as_ptr(), x15, t0, x20, x25);
			let t37 = splat(x21);
			x26 = R([vandq_u32(t36[0], t37[0])]);
			x27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			x28 = 0u32;
			let mut t38 = live;
			let mut t39 = Z1;
			loop {
				let t40 = splat(if x28 <= x21 { u32::MAX } else { 0 });
				t38 = R([vandq_u32(vbicq_u32(t38[0], t39[0]), t40[0])]);
				if !any(&t38) { break; }
				let t41 = splat(16u32);
				let t42: R<1> = R([vmulq_u32(t41[0], x26[0])]);
				let t43: R<1> = R([t42[0]]);
				let t44 = splat64(x16.wrapping_add(384usize) as usize as u64) + cat_w(t43, Z1);
				x29 = cat_w(lo(t44), hi(t44));
				let t45 = addrs_w(x29, t38);
				let t46: R<1>;
				let t47 = bits(&t38);
				if t47.count_ones() <= 2 {
					let t48 = core::mem::transmute::<R<2>, [u32; 32]>(x29);
					let mut t49 = [0u32; 16];
					let mut t50 = t47;
					while t50 != 0 {
						let j = t50.trailing_zeros() as usize;
						t50 &= t50 - 1;
						let t51 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t48[16 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8);
						t49[j] = t51;
					}
					t46 = core::mem::transmute::<[u32; 16], R<1>>(t49);
				} else {
					t46 = i37864869d0862691(l, lid0, t38, x29);
				}
				x30 = t46;
				let t52: R<1> = R([vceqq_u32(x30[0], t21[0])]);
				let t53: R<1> = R([vandq_u32(t38[0], t52[0])]);
				{
					let t54 = iota(x10.wrapping_add(1u32));
					let t55 = i7de927e637aaac8c(l, lid0, t53, x29, t21, t54);
					x30 = R([vbslq_u32(t53[0], t55[0], x30[0])]);
				}
				let t56: R<1> = R([vceqq_u32(x30[0], t21[0])]);
				let t57: R<1> = R([vandq_u32(t38[0], t56[0])]);
				if any(&t57) {
					let t58 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					x27 = R([vbslq_u32(t57[0], t58[0], x27[0])]);
					let t59: R<1>;
					let t60 = bits(&t57);
					if t60.count_ones() <= 2 {
						let t61 = core::mem::transmute::<R<1>, [u32; 16]>(x26);
						let mut t62 = [0u32; 16];
						let mut t63 = t60;
						while t63 != 0 {
							let j = t63.trailing_zeros() as usize;
							t63 &= t63 - 1;
							let t64 = ia9eea6f7ff942b5a(l, lid0, splat(u32::MAX), x16, t61[j]);
							t62[j] = t64;
						}
						t59 = core::mem::transmute::<[u32; 16], R<1>>(t62);
					} else {
						t59 = ibd061457d81b382a(l, lid0, t57, x16, x26);
					}
					x31 = t59;
					x32 = 0u32;
					let mut t65 = t57;
					loop {
						let t66: R<1>;
						let t67 = bits(&t65);
						if t67.count_ones() <= 2 {
							let t68 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
							let mut t69 = [0u32; 16];
							let mut t70 = t67;
							while t70 != 0 {
								let j = t70.trailing_zeros() as usize;
								t70 &= t70 - 1;
								let t71 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), x11, t68[j]);
								t69[j] = t71;
							}
							t66 = core::mem::transmute::<[u32; 16], R<1>>(t69);
						} else {
							let t72 = splat64(x11 as usize as u64);
							t66 = i6b371e870e33c626(l, lid0, t65, t72, x20);
						}
						let t73 = splat(x32);
						let t74: R<1> = R([vcltq_u32(t73[0], t66[0])]);
						t65 = R([vandq_u32(t65[0], t74[0])]);
						if !any(&t65) { break; }
						let t75 = ia4596d090e3ae76f(l, lid0, t65, arg0, x11, x12, x13, x14, t29.as_ptr(), x15, t0, x20, x32);
						let t76 = splat(8u32.wrapping_mul(x32));
						let t77: R<1> = R([vaddq_u32(x31[0], t76[0])]);
						let t78 = words1(t77);
						stj_u64(t65, t75, |j| (x16 as *mut u8).add(t78[j] as usize * 1));
						let t79: R<1> = R([vandq_u32(t65[0], live[0])]);
						let t80 = x32;
						x32 = x32.wrapping_add(1u32);
					}
					t39 = R([vorrq_u32(t39[0], t57[0])]);
				}
				let t81: R<1> = R([vbicq_u32(vandq_u32(t38[0], live[0]), t39[0])]);
				if any(&t81) {
					let t82 = splat(1u32);
					let t83: R<1> = R([vsubq_u32(x30[0], t82[0])]);
					let t84 = icdbacd87d9e4b3c8(l, lid0, t81, arg0, x11, x12, x13, x14, t29.as_ptr(), x15, t0, x20, x25, t83, x17, x18);
					let t85: R<1> = R([vandq_u32(t81[0], t84[0])]);
					if any(&t85) {
						t39 = R([vorrq_u32(t39[0], t85[0])]);
					}
					let t86: R<1> = R([vbicq_u32(vandq_u32(t81[0], live[0]), t39[0])]);
					if any(&t86) {
						let t87: R<1> = R([vaddq_u32(x26[0], t82[0])]);
						let t88 = splat(x21);
						let t89: R<1> = R([vandq_u32(t87[0], t88[0])]);
						x26 = R([vbslq_u32(t86[0], t89[0], x26[0])]);
					}
				}
				let t90: R<1> = R([vbicq_u32(vandq_u32(t38[0], live[0]), t39[0])]);
				let t91 = x28;
				x28 = x28.wrapping_add(1u32);
			}
			let t92: R<1> = R([vandq_u32(live[0], x24[0])]);
			{
				let t93 = splat(4u32);
				let t94: R<1> = R([vmulq_u32(t93[0], x26[0])]);
				let t95 = splat(1u32);
				let t96: R<1> = R([vaddq_u32(t94[0], t95[0])]);
				let t97: R<1> = R([vmulq_u32(t93[0], t96[0])]);
				let t98: R<1> = R([t97[0]]);
				let t99 = splat64(x16.wrapping_add(384usize) as usize as u64) + cat_w(t98, Z1);
				let t100 = cat_w(lo(t99), hi(t99));
				let t101 = id4b06221d51aeabb(l, lid0, t92, t100, x23);
				x33 = R([vbslq_u32(t92[0], x27[0], x33[0])]);
			}
			let t102: R<1> = R([vbicq_u32(live[0], x24[0])]);
			if any(&t102) {
				let t103 = splat(2147483647u32);
				x34 = R([vandq_u32(x25[0], t103[0])]);
				let t104 = splat(x18.wrapping_mul(8u32));
				let t105: R<1> = R([vaddq_u32(t104[0], x34[0])]);
				let t106: R<1>;
				let t107 = bits(&t102);
				if t107.count_ones() <= 2 {
					let t108 = core::mem::transmute::<R<1>, [u32; 16]>(t105);
					let mut t109 = [0u32; 16];
					let mut t110 = t107;
					while t110 != 0 {
						let j = t110.trailing_zeros() as usize;
						t110 &= t110 - 1;
						let t111 = i793a484afe7d18bd(l, lid0, splat(u32::MAX), x14, t108[j]);
						t109[j] = if t111 { u32::MAX } else { 0 };
					}
					t106 = core::mem::transmute::<[u32; 16], R<1>>(t109);
				} else {
					let t112 = splat64(x14 as usize as u64);
					t106 = i34384edc517d1117(l, lid0, t102, t112, t105);
				}
				x35 = t106;
				let t113: R<1> = R([vandq_u32(t102[0], x35[0])]);
				if any(&t113) {
					let t114 = splat(4u32);
					let t115: R<1> = R([vmulq_u32(t114[0], x26[0])]);
					let t116: R<1> = R([vaddq_u32(t115[0], t31[0])]);
					let t117: R<1> = R([vmulq_u32(t114[0], t116[0])]);
					let t118 = i7fa4b9e877371353(l, lid0, t113, arg0, x11, x14, t29.as_ptr(), x15, x10);
					let t119: R<1> = R([t118[0]]);
					let t120: R<1> = R([vsubq_u32(t35[0], t119[0])]);
					let t121: R<1> = R([t117[0]]);
					let t122 = splat64(x16.wrapping_add(384usize) as usize as u64) + cat_w(t121, Z1);
					let t123 = cat_w(lo(t122), hi(t122));
					let t124 = if5155aa0a9a14fc5(l, lid0, t113, t123, t120);
				}
				let t125: R<1> = R([vmvnq_u32(x27[0])]);
				let t126: R<1> = R([vandq_u32(t102[0], t125[0])]);
				{
					let t127 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x33 = R([vbslq_u32(t126[0], t127[0], x33[0])]);
				}
				let t128: R<1> = R([vbicq_u32(t102[0], t125[0])]);
				if any(&t128) {
					let t129 = splat(if (t29.as_ptr().wrapping_add(32usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
					let t130: R<1> = R([vandq_u32(x35[0], t129[0])]);
					let t131: R<1> = R([vandq_u32(t128[0], t130[0])]);
					if any(&t131) {
						x37 = i91413fd9aa239ed2(l, lid0, t131, arg0, x11, x12, x13, x14, t29.as_ptr(), x15, t0, x20, x36.as_mut_ptr() as *const u8, 0u32);
						let t132 = splat64(arg0 as usize as u64);
						let t133 = splat64(x14 as usize as u64);
						x38 = i3fcba49fa3bf03cf(l, lid0, t131, t132, t133, t29.as_ptr(), x34, x36.as_mut_ptr() as *const u8, 0u32, x37);
						let t134 = splat(0i32 as u32);
						let t135: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x23[0]), vreinterpretq_s32_u32(t134[0]))]);
						let t136: R<1> = R([vandq_u32(t131[0], t135[0])]);
						{
							let t137: R<1> = R([vceqq_u32(x38[0], t21[0])]);
							x33 = R([vbslq_u32(t136[0], t137[0], x33[0])]);
						}
						let t138: R<1> = R([vbicq_u32(t131[0], t135[0])]);
						if any(&t138) {
							let t139: R<1> = R([vceqq_u32(x38[0], t21[0])]);
							let t140: R<1> = R([vandq_u32(t138[0], t139[0])]);
							if any(&t140) {
								let t141: R<1> = R([vceqq_u32(x19[0], t35[0])]);
								let t142: R<1> = R([vbicq_u32(t140[0], t141[0])]);
								let mut t143: R<1> = t141;
								if any(&t142) {
									let t144 = ib14e86a559684e40(l, lid0, t142, arg0, x14, x16, x26, x37, x19);
									let t145: R<1> = R([vceqq_u32(t144[0], t35[0])]);
									t143 = R([vbslq_u32(t142[0], t145[0], t143[0])]);
								}
								x33 = R([vbslq_u32(t140[0], t143[0], x33[0])]);
							}
							let t146: R<1> = R([vbicq_u32(t138[0], t139[0])]);
							if any(&t146) {
								let t147 = splat(2147483648u32);
								let t148: R<1> = R([vandq_u32(x38[0], t147[0])]);
								let t149: R<1> = R([vceqq_u32(t148[0], t21[0])]);
								let t150: R<1> = R([vandq_u32(t146[0], t149[0])]);
								let mut t151: R<1> = t149;
								if any(&t150) {
									let t152: R<2>;
									let t153 = bits(&t150);
									if t153.count_ones() <= 2 {
										let t154 = core::mem::transmute::<R<1>, [u32; 16]>(x34);
										let mut t155 = [0u32; 32];
										let mut t156 = t153;
										while t156 != 0 {
											let j = t156.trailing_zeros() as usize;
											t156 &= t156 - 1;
											let t157 = ib6fb8de835a43ea0(l, lid0, splat(u32::MAX), arg0, t29.as_ptr(), t154[j]);
											let t158: u64 = t157 as usize as u64;
											t155[j] = t158 as u32;
											t155[16 + j] = (t158 >> 32) as u32;
										}
										t152 = core::mem::transmute::<[u32; 32], R<2>>(t155);
									} else {
										let t159 = splat64(arg0 as usize as u64);
										t152 = i60db4647eb154cc9(l, lid0, t150, t159, t29.as_ptr(), x34);
									}
									let t160 = splat(268435455u32);
									let t161: R<1> = R([vandq_u32(x38[0], t160[0])]);
									let t162 = splat(1u32);
									let t163: R<1> = R([vsubq_u32(t161[0], t162[0])]);
									let t164: R<1>;
									let t165 = bits(&t150);
									if t165.count_ones() <= 2 {
										let t166 = core::mem::transmute::<R<2>, [u32; 32]>(t152);
										let t167 = core::mem::transmute::<R<1>, [u32; 16]>(t163);
										let mut t168 = [0u32; 16];
										let mut t169 = t165;
										while t169 != 0 {
											let j = t169.trailing_zeros() as usize;
											t169 &= t169 - 1;
											let t170 = i831f1dd950df02ec(l, lid0, splat(u32::MAX), ((t166[16 + j] as u64) << 32 | t166[j] as u64) as usize as *const u8, t167[j]);
											t168[j] = t170 as u32;
										}
										t164 = core::mem::transmute::<[u32; 16], R<1>>(t168);
									} else {
										t164 = i1c16358baa90b734(l, lid0, t150, t152, t163);
									}
									let t171: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t164[0]), vreinterpretq_s32_u32(t134[0]))]);
									t151 = R([vbslq_u32(t150[0], t171[0], t151[0])]);
								}
								x33 = R([vbslq_u32(t146[0], t151[0], x33[0])]);
							}
						}
					}
					let t172: R<1> = R([vbicq_u32(t128[0], t130[0])]);
					if any(&t172) {
						let t173: R<1> = R([vceqq_u32(x19[0], t35[0])]);
						let t174: R<1> = R([vbicq_u32(t172[0], t173[0])]);
						let mut t175: R<1> = t173;
						if any(&t174) {
							let t176: R<1>;
							let t177 = bits(&t174);
							if t177.count_ones() <= 2 {
								let t178 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
								let mut t179 = [0u32; 16];
								let mut t180 = t177;
								while t180 != 0 {
									let j = t180.trailing_zeros() as usize;
									t180 &= t180 - 1;
									let t181 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), x11, t178[j]);
									t179[j] = t181;
								}
								t176 = core::mem::transmute::<[u32; 16], R<1>>(t179);
							} else {
								let t182 = splat64(x11 as usize as u64);
								t176 = i6b371e870e33c626(l, lid0, t174, t182, x20);
							}
							let t183 = ib14e86a559684e40(l, lid0, t174, arg0, x14, x16, x26, t176, x19);
							let t184: R<1> = R([vcneq_u32(t183[0], t35[0])]);
							let t185 = splat(0i32 as u32);
							let t186: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x23[0]), vreinterpretq_s32_u32(t185[0]))]);
							let t187: R<1> = R([vshrq_n_u32::<31>(t184[0])]);
							let t188: R<1> = R([vshrq_n_u32::<31>(t186[0])]);
							let t189: R<1> = R([vceqq_u32(t187[0], t188[0])]);
							t175 = R([vbslq_u32(t174[0], t189[0], t175[0])]);
						}
						x33 = R([vbslq_u32(t172[0], t175[0], x33[0])]);
					}
				}
			}
			let t190: R<1> = R([vmvnq_u32(x33[0])]);
			let t191: R<1> = R([vandq_u32(live[0], t190[0])]);
			{
				let t192: R<1>;
				let t193 = bits(&t191);
				if t193.count_ones() <= 2 {
					let mut t194 = [0u32; 16];
					let mut t195 = t193;
					while t195 != 0 {
						let j = t195.trailing_zeros() as usize;
						t195 &= t195 - 1;
						let t196 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x15, x10.wrapping_add(j as u32), 3u32);
						t194[j] = t196;
					}
					t192 = core::mem::transmute::<[u32; 16], R<1>>(t194);
				} else {
					let t197 = splat64(x15 as usize as u64);
					t192 = i5eb6b67aede8ef98(l, lid0, t191, t197, t0, t12);
				}
				let t198 = splat(1879048191u32);
				let t199 = words1(t192);
				stj_u32(t191, t198, |j| (x15 as *mut u8).add(t199[j] as usize * 1));
			}
		}
	}
}

/// `st_arity`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab2b78b9b400bc01(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `delta_runs_shape_like`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab393d33c61eec29(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) {
	let mut x2: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x2 = 0u32;
	loop {
		if !(x2 < 128u32.checked_div(4u32).unwrap_or(0)) { break; }
		(x0.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x2)) as u64) as usize) as *mut u32).write_unaligned((x1.wrapping_add((344u32.wrapping_add(4u32.wrapping_mul(x2)) as u64) as usize) as *const u32).read_unaligned());
		let t0 = x2;
		x2 = x2.wrapping_add(1u32);
	}
}

/// `wave_retract_header_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab5889ed5bddec01(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `wave_retract_scan_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iabf9c24c955fa955(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `merge_rowsout_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac06d3442f09c90e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i2c9bed2bcd406934(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t14, 40);
		let t16 = i9f1df5d194b99a0f(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = ifaf1a6fbb6f826b8(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = iafa774092d0910a3(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t21: R<1> = R([vcltq_u32(t0[0], t20[0])]);
		let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
		if any(&t22) {
			ib7baa55a62171691(l, lid0, t22, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x10);
			i2ddc7f752d2f5ae6(l, lid0, t22, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x10);
		}
		let t23 = i62c20ef25663bf5f(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t24 = ix_on(live, t13);
		let t25 = ld_u32((t23.as_ptr() as *const u8) as *const u8, t24, 216);
		let t26 = i62c20ef25663bf5f(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t27 = ix_on(live, t13);
		let t28 = ld_u32((t26.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t27, 216);
		let t29: R<1> = R([vaddq_u32(t25[0], t28[0])]);
		let t30 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t31: R<1> = R([vmulq_u32(t29[0], t30[0])]);
		let t32: R<1> = R([vcltq_u32(t0[0], t31[0])]);
		let t33: R<1> = R([vandq_u32(live[0], t32[0])]);
		if any(&t33) {
			let t34 = i155971bb4d3d76a8(l, lid0, t33, t11.as_ptr() as *const u8, 0u32, x13);
			iad0fc2d4d1baf3af(l, lid0, t33, x13, t19.as_ptr() as *const u8, 0u32, t34.as_ptr() as *const u8, 0u32, x10);
		}
		let t35 = ix_on(live, t13);
		let t36 = ld_u64((t11.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t35, 40);
		let t37 = i74984a7de449e320(l, lid0, live, t36);
		let t38 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t39 = i385733f61a2e9b05(l, lid0, live, t38);
		let t40: R<1> = R([vmulq_u32(t37[0], t39[0])]);
		let t41: R<1> = R([vcltq_u32(t0[0], t40[0])]);
		let t42: R<1> = R([vandq_u32(live[0], t41[0])]);
		if any(&t42) {
			let t43 = i155971bb4d3d76a8(l, lid0, t42, t11.as_ptr() as *const u8, 0u32, x13);
			let t44 = bits(&t42);
			if t44.count_ones() <= 2 {
				let mut t45 = t44;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46: *const u8 = ((t11.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40));
					let t47: *const u8 = ((t43.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(304));
					ib772f7f6ddff1bdd(l, lid0, t46, x13, t47, x10.wrapping_add(j as u32));
				}
			} else {
				i31b8ae5722c732c1(l, lid0, t42, t11.as_ptr() as *const u8, 0u32, x13, t43.as_ptr() as *const u8, 0u32, x10);
			}
		}
	}
}

/// `wv_px_chains`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac64aaa9ba7b8741(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(520usize) as *const u32).read_unaligned().wrapping_add((x0.wrapping_add(528usize) as *const u32).read_unaligned());
	return res;
}

/// `ch_loc_col`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iacc2235152d60125(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = x0.wrapping_shr(16u32 as u32) & 255u32;
	return res;
}

/// `atoms_find`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iacfba33cefde65c7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<2>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = ib4824771414547f4(l, lid0, live, x0, 0u32);
	let t0 = ib4824771414547f4(l, lid0, live, x0, 32u32);
	x4 = x3.wrapping_add(t0);
	x5 = ib4824771414547f4(l, lid0, live, x0, 48u32);
	x6 = if4f8b1f886891105(l, lid0, live, x0, 80u32, 8u32);
	let t1 = shr64(x2, 32u64 as u32);
	x7 = R([t1[0]]);
	let t2: R<1> = R([x2[0]]);
	let t3 = splat(x5);
	x8 = R([vandq_u32(t2[0], t3[0])]);
	let mut t4 = live;
	loop {
		let t5 = splat(if true { u32::MAX } else { 0 });
		t4 = R([vandq_u32(t4[0], t5[0])]);
		if !any(&t4) { break; }
		let t6 = splat(8u32);
		let t7: R<1> = R([vmulq_u32(t6[0], x8[0])]);
		let t8 = splat(x6);
		let t9: R<1> = R([vaddq_u32(t8[0], t7[0])]);
		let t10 = ix_on(t4, t9);
		x9 = ld_u32(a0 as *const u8, t10, 1);
		let t11 = Z1;
		let t12: R<1> = R([vceqq_u32(x9[0], t11[0])]);
		let t13: R<1> = R([vandq_u32(t4[0], t12[0])]);
		{
			let t14 = splat(4294967295u32);
			res = R([vbslq_u32(t13[0], t14[0], res[0])]);
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		let t15: R<1> = R([vandq_u32(t4[0], live[0])]);
		if any(&t15) {
			let t16 = splat(1u32);
			x10 = R([vsubq_u32(x9[0], t16[0])]);
			let t17: R<1> = R([vmulq_u32(t6[0], x8[0])]);
			let t18 = splat(x6);
			let t19: R<1> = R([vaddq_u32(t18[0], t17[0])]);
			let t20 = splat(4u32);
			let t21: R<1> = R([vaddq_u32(t19[0], t20[0])]);
			let t22 = ix_on(t15, t21);
			let t23 = ld_u32(a0 as *const u8, t22, 1);
			let t24: R<1> = R([vceqq_u32(t23[0], x7[0])]);
			let t25 = splat(x3);
			let t26: R<1> = R([vcgeq_u32(x10[0], t25[0])]);
			let t27: R<1> = R([vandq_u32(t24[0], t26[0])]);
			let t28 = splat(x4);
			let t29: R<1> = R([vcltq_u32(x10[0], t28[0])]);
			let t30: R<1> = R([vandq_u32(t27[0], t29[0])]);
			let t31: R<1> = R([vandq_u32(t15[0], t30[0])]);
			let mut t32: R<1> = t30;
			if any(&t31) {
				let t33 = splat(x3);
				let t34: R<1> = R([vsubq_u32(x10[0], t33[0])]);
				let t35: R<1>;
				let t36 = bits(&t31);
				if t36.count_ones() <= 2 {
					let t37 = core::mem::transmute::<R<1>, [u32; 16]>(t34);
					let mut t38 = [0u32; 16];
					let mut t39 = t36;
					while t39 != 0 {
						let j = t39.trailing_zeros() as usize;
						t39 &= t39 - 1;
						let t40 = ic09a807fc5542f37(l, lid0, splat(u32::MAX), x0, t37[j], x1);
						t38[j] = vgetq_lane_u32::<0>(t40[0]);
					}
					t35 = core::mem::transmute::<[u32; 16], R<1>>(t38);
				} else {
					t35 = i0231337b459376f0(l, lid0, t31, x0, t34, x1);
				}
				t32 = R([vbslq_u32(t31[0], t35[0], t32[0])]);
			}
			let t41: R<1> = R([vandq_u32(t15[0], t32[0])]);
			{
				res = R([vbslq_u32(t41[0], x10[0], res[0])]);
				live = R([vbicq_u32(live[0], t41[0])]);
			}
		}
		let t42: R<1> = R([vandq_u32(t4[0], live[0])]);
		let t43 = splat(1u32);
		let t44: R<1> = R([vaddq_u32(x8[0], t43[0])]);
		let t45 = splat(x5);
		x8 = R([vandq_u32(t44[0], t45[0])]);
		t4 = R([vandq_u32(t4[0], live[0])]);
	}
	res
}

/// `phase_ixhash`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad0fc2d4d1baf3af(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: u32) {
	let mut x4 = Z1;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t1, 304);
	let t3 = iota(x3);
	let mut t4x = [0u32; 16];
	let mut t4y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t4x.as_mut_ptr().add(16 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(16 * r), t2[r]); }
	for j in 0..16 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	x4 = R([vld1q_u32(t4x.as_ptr().add(0))]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x2b as *const u8, t5, 304);
	let t7: R<1> = R([vcgeq_u32(x4[0], t6[0])]);
	let t8: R<1> = R([vbicq_u32(live[0], t7[0])]);
	let mut t9: R<1> = t7;
	if any(&t8) {
		let t10: R<1>;
		let t11 = bits(&t8);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<1>, [u32; 16]>(x4);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i3af3ceb5f3563f73(l, lid0, splat(u32::MAX), x0, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(304)), t12[j]);
				t13[j] = if t15 { u32::MAX } else { 0 };
			}
			t10 = core::mem::transmute::<[u32; 16], R<1>>(t13);
		} else {
			t10 = i3723ed3da87e0b22(l, lid0, t8, x0, x2b, x2i, x4);
		}
		t9 = R([vbslq_u32(t8[0], t10[0], t9[0])]);
	}
	let mut t16 = Z2;
	let t17: R<1> = R([vandq_u32(live[0], t9[0])]);
	let t18: R<1> = R([vbicq_u32(live[0], t9[0])]);
	{
		let t19 = splat64(0u64);
		t16 = R(core::array::from_fn(|r| vbslq_u32(t17[0], t19[r], t16[r])));
	}
	if any(&t18) {
		let t20 = ix_on(t18, t0);
		let t21 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t20, 304);
		let mut t22x = [0u32; 16];
		let mut t22y = [0u32; 16];
		for r in 0..1 { vst1q_u32(t22x.as_mut_ptr().add(16 * r), t3[r]); vst1q_u32(t22y.as_mut_ptr().add(16 * r), t21[r]); }
		for j in 0..16 { t22x[j] = (t22x[j] as u32).checked_rem(t22y[j] as u32).unwrap_or(0) as u32; }
		let t23: R<1> = R([vld1q_u32(t22x.as_ptr().add(0))]);
		let t24: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(304))]);
		let t25: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(304))]);
		let t26 = cat_w(lo(t24), lo(t25));
		let t27 = splat64(x2b.wrapping_add(56u64 as usize) as usize as u64) + t26;
		let t28 = cat_w(lo(t27), hi(t27));
		let t29: R<1> = R([vshlq_n_u32::<5>(x4[0])]);
		let t30: R<1> = R([vshrq_n_u32::<27>(x4[0])]);
		let t31 = cat_w(t29, t30);
		let t32 = t28 + t31;
		let t33: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(304))]);
		let t34: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(304))]);
		let t35 = cat_w(lo(t33), lo(t34));
		let t36 = splat64(x2b.wrapping_add(16u64 as usize) as usize as u64) + t35;
		let t37 = cat_w(lo(t36), hi(t36));
		let t38: R<1> = R([vshlq_n_u32::<2>(x4[0])]);
		let t39: R<1> = R([vshrq_n_u32::<30>(x4[0])]);
		let t40 = cat_w(t38, t39);
		let t41 = t37 + t40;
		let t42 = lda_u32(t41, t18);
		let t43 = ic4ab9c2c785d21c5(l, lid0, t18, x2b.wrapping_add(232u64 as usize), x2i, t23, t32, t42);
		t16 = R(core::array::from_fn(|r| vbslq_u32(t18[0], t43[r], t16[r])));
	}
	let t44 = iota(x1i);
	let t45 = ix_on(live, t44);
	let t46 = ld_u64(x1b as *const u8, t45, 104);
	let t47 = ix_on(live, t44);
	let t48 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t47, 104);
	let t49: R<1> = R([vmlaq_u32(vdupq_n_u32(x3.wrapping_mul(8u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32))]);
	let t50: R<1> = R([vaddq_u32(t48[0], t49[0])]);
	let t51: R<1> = R([t50[0]]);
	let t52 = t46 + cat_w(t51, Z1);
	sta_u64(t52, live, t16);
}

/// `docs_module`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad27f547e8f12d89(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x1[0])]);
	let t2 = Z1;
	let t3: R<1> = R([vaddq_u32(t1[0], t2[0])]);
	let t4: R<1> = R([vmulq_u32(t0[0], t3[0])]);
	let t5 = splat(352u32);
	let t6: R<1> = R([vaddq_u32(t5[0], t4[0])]);
	let t7 = ix_on(live, t6);
	res = ld_u64(x0 as *const u8, t7, 1);
	return res;
}

/// `st_adds`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad5df55d7c5124bd(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(24u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	res = lda_u32(t3, live);
	return res;
}

/// `ch_view_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad5eb08a509cbcdc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: i64, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x3 = 0u32;
	't0: loop {
		if !(x3 < 7u32) { break; }
		let t1 = i33c18fc931fb820f(l, lid0, live, x0, x3);
		let mut t2: bool = t1 != 0i64;
		if t2 {
			let t3 = i33c18fc931fb820f(l, lid0, live, x0, x3);
			t2 = t3 == x1;
		}
		let mut t4: bool = t2;
		if t4 {
			let t5 = ic77ae4622f2e0427(l, lid0, live, x3);
			t4 = t5 == x2;
		}
		if t4 {
			res = x3;
			return res;
		}
		let t6 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	res = 4294967295u32;
	return res;
}

/// `sk_label_add`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad8f16fdb2e20327(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: u64) -> R<1> {
	let mut x3 = Z1;
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ib7c24f594b631e17(l, lid0, live, x1);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let mut t4 = splat(if (x0.wrapping_add(56usize) as *const u64).read_unaligned() >= 1024u64 { u32::MAX } else { 0 });
		if ((((x0.wrapping_add(56usize) as *const u64).read_unaligned()) >= (1024u64))) {
			let t5: R<1>;
			let t6 = bits(&live);
			if t6.count_ones() <= 2 {
				let t7 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
				let mut t8 = [0u32; 16];
				let mut t9 = t6;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10 = if83b8e17a12650f2(l, lid0, splat(u32::MAX), x0, ((t7[16 + j] as u64) << 32 | t7[j] as u64) as i64);
					t8[j] = t10;
				}
				t5 = core::mem::transmute::<[u32; 16], R<1>>(t8);
			} else {
				t5 = iff4c754c44077276(l, lid0, live, x0, x1);
			}
			let t11 = ix_on(live, t5);
			let t12 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t11, 16);
			t4 = eq64(t12, splat64((-1i64) as u64));
		}
		let t13: R<1> = R([vandq_u32(live[0], t4[0])]);
		{
			let t14 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t13[0], t14[0], res[0])]);
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		if any(&live) {
			let t15 = bits(&live);
			if t15.count_ones() <= 2 {
				let mut t16 = t15;
				while t16 != 0 {
					let j = t16.trailing_zeros() as usize;
					t16 &= t16 - 1;
					ia24cedc4624d8b5a(l, lid0, splat(u32::MAX), x0);
				}
			} else {
				ia24cedc4624d8b5a(l, lid0, live, x0);
			}
			let t17: R<1>;
			let t18 = bits(&live);
			if t18.count_ones() <= 2 {
				let t19 = core::mem::transmute::<R<2>, [u32; 32]>(x1);
				let mut t20 = [0u32; 16];
				let mut t21 = t18;
				while t21 != 0 {
					let j = t21.trailing_zeros() as usize;
					t21 &= t21 - 1;
					let t22 = if83b8e17a12650f2(l, lid0, splat(u32::MAX), x0, ((t19[16 + j] as u64) << 32 | t19[j] as u64) as i64);
					t20[j] = t22;
				}
				t17 = core::mem::transmute::<[u32; 16], R<1>>(t20);
			} else {
				t17 = iff4c754c44077276(l, lid0, live, x0, x1);
			}
			x3 = t17;
			let t23 = ix_on(live, x3);
			let t24 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t23, 16);
			let t25 = eq64(t24, splat64((-1i64) as u64));
			let t26: R<1> = R([vandq_u32(live[0], t25[0])]);
			{
				let t27 = words1(x3);
				stj_u64(t26, x1, |j| (x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut u8).add(t27[j] as usize * 16));
				let t28 = splat64(0i64 as u64);
				let t29 = words1(x3);
				stj_u64(t26, t28, |j| (x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut u8).add(t29[j] as usize * 16));
				let t30 = (x0.wrapping_add(56usize) as *const u64).read_unaligned();
				if any(&t26) { (x0.wrapping_add(56usize) as *mut u64).write_unaligned((x0.wrapping_add(56usize) as *const u64).read_unaligned().wrapping_add(1u64)); }
			}
			let t31: R<1> = R([vbicq_u32(live[0], t25[0])]);
			if any(&t31) {
				let t32 = ix_on(t31, x3);
				let t33 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t32, 16);
				let t34 = eq64(t33, splat64(0i64 as u64));
				let t35: R<1> = R([vandq_u32(t31[0], t34[0])]);
				{
					let t36 = (x0.wrapping_add(72usize) as *const u64).read_unaligned();
					if any(&t35) { (x0.wrapping_add(72usize) as *mut u64).write_unaligned((x0.wrapping_add(72usize) as *const u64).read_unaligned().wrapping_sub(1u64)); }
				}
			}
			let t37 = ix_on(live, x3);
			x4 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t37, 16);
			let t38 = splat64(2u64) * x4;
			let t39 = t38 * splat64(x2);
			let t40 = t39 + splat64(x2.wrapping_mul(x2));
			let t41 = splat64((x0.wrapping_add(64usize) as *const u64).read_unaligned()) + t40;
			let t42 = core::mem::transmute::<R<2>, [u32; 32]>(t41);
			let t43 = bits(&live);
			if t43 != 0 { let j = 31 - t43.leading_zeros() as usize; (x0.wrapping_add(64usize) as *mut u64).write_unaligned((t42[16 + j] as u64) << 32 | t42[j] as u64); }
			let t44 = ix_on(live, x3);
			let t45 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u8, t44, 16);
			let t46 = t45 + splat64((x2 as i64) as u64);
			let t47 = words1(x3);
			stj_u64(live, t46, |j| (x0.wrapping_add(18768usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut u8).add(t47[j] as usize * 16));
			let t48 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t48[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `fx_removing`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iadb7f030fcd238ef(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t1, 88);
	let t3 = splat(2u32);
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t5, 88);
	let t7 = splat(1u32);
	let t8: R<1> = R([vceqq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([vandq_u32(t4[0], t8[0])]);
	let t10 = ix_on(live, t0);
	let t11 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t10, 88);
	let t12 = Z1;
	let t13: R<1> = R([vcneq_u32(t11[0], t12[0])]);
	res = R([vandq_u32(t9[0], t13[0])]);
	return res;
}

/// `wv_outputs`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iadc088ddd9d19956(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: u32, x9: R<1>, x10: u32, x11: R<2>, x12: R<1>) -> R<1> {
	let mut x14: u32 = 0;
	let [mut x13, mut x16, mut x17, mut x19, mut x20, mut x21, mut x22, mut x24, mut x25, mut x26] = [Z1; 10];
	let [mut x15, mut x18, mut x23] = [Z2; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	let t1 = ie3f59bb709e17b41(l, lid0, live, t0, x9);
	let t2 = i432ee795c44c84ee(l, lid0, live, t1);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	if any(&t3) {
		let t4 = ne64(x11, splat64(0u64));
		let t5: R<1> = R([vandq_u32(t3[0], t4[0])]);
		{
			let t6 = bits(&t5);
			if t6.count_ones() <= 2 {
				let t7 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
				let t8 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
				let mut t9 = t6;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					i98747490a51aa722(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), ((t7[16 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, t8[j], 1i32, 4294967295u32, 0u32);
				}
			} else {
				let t10 = splat64(x7 as usize as u64);
				let t11 = iota(x8);
				let t12 = splat(1i32 as u32);
				let t13 = splat(4294967295u32);
				let t14 = Z1;
				i530c0a62a65041a1(l, lid0, t5, t10, t11, x11, x12, t12, t13, t14);
			}
		}
		let t15 = splat(1u32);
		res = R([vbslq_u32(t3[0], t15[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t16: R<1>;
		let t17 = bits(&live);
		if t17.count_ones() <= 2 {
			let mut t18 = [0u32; 16];
			let mut t19 = t17;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 0u32);
				t18[j] = t20;
			}
			t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
		} else {
			let t21 = splat64(x7 as usize as u64);
			let t22 = iota(x8);
			let t23 = Z1;
			t16 = i5eb6b67aede8ef98(l, lid0, live, t21, t22, t23);
		}
		let t24 = ix_on(live, t16);
		let t25 = ld_u32(x7 as *const u8, t24, 1);
		let t26: R<1>;
		let t27 = bits(&live);
		if t27.count_ones() <= 2 {
			let t28 = core::mem::transmute::<R<1>, [u32; 16]>(t25);
			let mut t29 = [0u32; 16];
			let mut t30 = t27;
			while t30 != 0 {
				let j = t30.trailing_zeros() as usize;
				t30 &= t30 - 1;
				let t31 = i40d7fc972253f69e(l, lid0, splat(u32::MAX), x1, t28[j]);
				t29[j] = t31;
			}
			t26 = core::mem::transmute::<[u32; 16], R<1>>(t29);
		} else {
			t26 = ie87b9e27d1fb4d24(l, lid0, live, x1, t25);
		}
		let t32 = Z1;
		let t33: R<1> = R([vcneq_u32(t26[0], t32[0])]);
		let t34: R<1> = R([vandq_u32(live[0], t33[0])]);
		if any(&t34) {
			let t35 = iota(x8);
			let t36 = ic8e42795002328b7(l, lid0, t34, arg0, x1, x4, x7, t35, x6);
			let t37 = i5924e8d5f72c05d5(l, lid0, t34, t36.as_ptr() as *const u8, 0u32, x5, x9, x11, x12);
			res = R([vbslq_u32(t34[0], t37[0], res[0])]);
			live = R([vbicq_u32(live[0], t34[0])]);
		}
		if any(&live) {
			let t38: R<1>;
			let t39 = bits(&live);
			if t39.count_ones() <= 2 {
				let mut t40 = [0u32; 16];
				let mut t41 = t39;
				while t41 != 0 {
					let j = t41.trailing_zeros() as usize;
					t41 &= t41 - 1;
					let t42 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 1u32);
					t40[j] = t42;
				}
				t38 = core::mem::transmute::<[u32; 16], R<1>>(t40);
			} else {
				let t43 = splat64(x7 as usize as u64);
				let t44 = iota(x8);
				let t45 = splat(1u32);
				t38 = i5eb6b67aede8ef98(l, lid0, live, t43, t44, t45);
			}
			let t46 = ix_on(live, t38);
			x13 = ld_u32(x7 as *const u8, t46, 1);
			let t47 = i0f4f9439a8f8e9c9(l, lid0, live, arg0, x2, x13, x3);
			let t48: R<2>;
			let t49 = bits(&live);
			if t49.count_ones() <= 2 {
				let t50 = core::mem::transmute::<R<1>, [u32; 16]>(x13);
				let mut t51 = [0u32; 32];
				let mut t52 = t49;
				while t52 != 0 {
					let j = t52.trailing_zeros() as usize;
					t52 &= t52 - 1;
					let t53 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x2, t50[j]);
					let t54: u64 = t53 as u64;
					t51[j] = t54 as u32;
					t51[16 + j] = (t54 >> 32) as u32;
				}
				t48 = core::mem::transmute::<[u32; 32], R<2>>(t51);
			} else {
				t48 = iad27f547e8f12d89(l, lid0, live, x2, x13);
			}
			x15 = t48;
			x16 = t32;
			let mut t55: bool = x10 == 1u32;
			if !t55 {
				t55 = x10 == 2u32;
			}
			if t55 {
				let t56: R<1>;
				let t57 = bits(&live);
				if t57.count_ones() <= 2 {
					let t58 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
					let mut t59 = [0u32; 16];
					let mut t60 = t57;
					while t60 != 0 {
						let j = t60.trailing_zeros() as usize;
						t60 &= t60 - 1;
						let t61 = ic5dbd219deeb38f0(l, lid0, splat(u32::MAX), x1, t58[j]);
						t59[j] = t61;
					}
					t56 = core::mem::transmute::<[u32; 16], R<1>>(t59);
				} else {
					let t62 = splat64(x1 as usize as u64);
					t56 = iad5df55d7c5124bd(l, lid0, live, t62, x9);
				}
				x17 = t56;
				let t63: R<2>;
				let t64 = bits(&live);
				if t64.count_ones() <= 2 {
					let t65 = core::mem::transmute::<R<2>, [u32; 32]>(x15);
					let t66 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
					let mut t67 = [0u32; 32];
					let mut t68 = t64;
					while t68 != 0 {
						let j = t68.trailing_zeros() as usize;
						t68 &= t68 - 1;
						let t69: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
						let t70 = i140bac435834a0e3(l, lid0, x1, t69, ((t65[16 + j] as u64) << 32 | t65[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t66[j]);
						t67[j] = vgetq_lane_u32::<0>(t70[0]);
						t67[16 + j] = vgetq_lane_u32::<0>(t70[1]);
					}
					t63 = core::mem::transmute::<[u32; 32], R<2>>(t67);
				} else {
					let t71 = iota(0u32);
					let t72: R<1> = R([vmulq_u32(t71[0], vdupq_n_u32(168))]);
					let t73: R<1> = R([vmulhiq_u32(t71[0], vdupq_n_u32(168))]);
					let t74 = cat_w(lo(t72), lo(t73));
					let t75 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t74;
					let t76 = cat_w(lo(t75), hi(t75));
					t63 = if15eec92dc387f5c(l, lid0, live, x1, t76, x15, x7, x8, x9);
				}
				x18 = t63;
				x19 = R([x18[0]]);
				let t77 = shr64(x18, 32u64 as u32);
				x20 = R([t77[0]]);
				let t78: R<1>;
				let t79 = bits(&live);
				if t79.count_ones() <= 2 {
					let t80 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
					let t81 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
					let mut t82 = [0u32; 16];
					let mut t83 = t79;
					while t83 != 0 {
						let j = t83.trailing_zeros() as usize;
						t83 &= t83 - 1;
						let t84: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
						let t85 = i76acb8dbef277f11(l, lid0, splat(u32::MAX), t84, t80[j], t81[j]);
						t82[j] = vgetq_lane_u32::<0>(t85[0]);
					}
					t78 = core::mem::transmute::<[u32; 16], R<1>>(t82);
				} else {
					let t86 = iota(0u32);
					let t87: R<1> = R([vmulq_u32(t86[0], vdupq_n_u32(168))]);
					let t88: R<1> = R([vmulhiq_u32(t86[0], vdupq_n_u32(168))]);
					let t89 = cat_w(lo(t87), lo(t88));
					let t90 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t89;
					let t91 = cat_w(lo(t90), hi(t90));
					t78 = i4233f30ef9952b84(l, lid0, live, t91, x20, x19);
				}
				x21 = t78;
				let mut t92 = live;
				loop {
					let t93 = splat(4294967295u32);
					let t94: R<1> = R([vcneq_u32(x21[0], t93[0])]);
					t92 = R([vandq_u32(t92[0], t94[0])]);
					if !any(&t92) { break; }
					let t95: R<1>;
					let t96 = bits(&t92);
					if t96.count_ones() <= 2 {
						let t97 = core::mem::transmute::<R<2>, [u32; 32]>(x15);
						let t98 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
						let t99 = core::mem::transmute::<R<1>, [u32; 16]>(x21);
						let mut t100 = [0u32; 16];
						let mut t101 = t96;
						while t101 != 0 {
							let j = t101.trailing_zeros() as usize;
							t101 &= t101 - 1;
							let t102: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t103 = i80ed2983b35b6e2b(l, lid0, x1, t102, ((t97[16 + j] as u64) << 32 | t97[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t98[j], t99[j]);
							t100[j] = vgetq_lane_u32::<0>(t103[0]);
						}
						t95 = core::mem::transmute::<[u32; 16], R<1>>(t100);
					} else {
						let t104 = iota(0u32);
						let t105: R<1> = R([vmulq_u32(t104[0], vdupq_n_u32(168))]);
						let t106: R<1> = R([vmulhiq_u32(t104[0], vdupq_n_u32(168))]);
						let t107 = cat_w(lo(t105), lo(t106));
						let t108 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t107;
						let t109 = cat_w(lo(t108), hi(t108));
						t95 = i039ab9986397a9a1(l, lid0, t92, x1, t109, x15, x7, x8, x9, x21);
					}
					let t110: R<1> = R([vandq_u32(t92[0], t95[0])]);
					{
						let t111 = ne64(x11, splat64(0u64));
						let t112: R<1> = R([vandq_u32(t110[0], t111[0])]);
						{
							let t113: R<1> = R([vaddq_u32(x12[0], x16[0])]);
							let t114 = bits(&t112);
							if t114.count_ones() <= 2 {
								let t115 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
								let t116 = core::mem::transmute::<R<1>, [u32; 16]>(t113);
								let t117 = core::mem::transmute::<R<1>, [u32; 16]>(x17);
								let t118 = core::mem::transmute::<R<1>, [u32; 16]>(x21);
								let mut t119 = t114;
								while t119 != 0 {
									let j = t119.trailing_zeros() as usize;
									t119 &= t119 - 1;
									i98747490a51aa722(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), ((t115[16 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8, t116[j], 1i32, t117[j], t118[j]);
								}
							} else {
								let t120 = splat64(x7 as usize as u64);
								let t121 = iota(x8);
								let t122 = splat(1i32 as u32);
								i530c0a62a65041a1(l, lid0, t112, t120, t121, x11, t113, t122, x17, x21);
							}
						}
						let t123 = x16;
						x16 = R([vsubq_u32(x16[0], t110[0])]);
					}
					let t124: R<1> = R([vandq_u32(t92[0], live[0])]);
					let t125: R<1>;
					let t126 = bits(&t124);
					if t126.count_ones() <= 2 {
						let t127 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
						let t128 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
						let t129 = core::mem::transmute::<R<1>, [u32; 16]>(x21);
						let mut t130 = [0u32; 16];
						let mut t131 = t126;
						while t131 != 0 {
							let j = t131.trailing_zeros() as usize;
							t131 &= t131 - 1;
							let t132: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t133 = i31efad080ea63b2f(l, lid0, splat(u32::MAX), t132, t127[j], t128[j], t129[j]);
							t130[j] = vgetq_lane_u32::<0>(t133[0]);
						}
						t125 = core::mem::transmute::<[u32; 16], R<1>>(t130);
					} else {
						let t134 = iota(0u32);
						let t135: R<1> = R([vmulq_u32(t134[0], vdupq_n_u32(168))]);
						let t136: R<1> = R([vmulhiq_u32(t134[0], vdupq_n_u32(168))]);
						let t137 = cat_w(lo(t135), lo(t136));
						let t138 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t137;
						let t139 = cat_w(lo(t138), hi(t138));
						t125 = iaa488a4acb8e10e9(l, lid0, t124, t139, x20, x19, x21);
					}
					x21 = t125;
				}
				res = R([vbslq_u32(live[0], x16[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
			if any(&live) {
				if ((x10) == (3u32)) {
					x22 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					let t140: R<2>;
					let t141 = bits(&live);
					if t141.count_ones() <= 2 {
						let t142 = core::mem::transmute::<R<2>, [u32; 32]>(x15);
						let t143 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
						let mut t144 = [0u32; 32];
						let mut t145 = t141;
						while t145 != 0 {
							let j = t145.trailing_zeros() as usize;
							t145 &= t145 - 1;
							let t146: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t147 = i140bac435834a0e3(l, lid0, x1, t146, ((t142[16 + j] as u64) << 32 | t142[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t143[j]);
							t144[j] = vgetq_lane_u32::<0>(t147[0]);
							t144[16 + j] = vgetq_lane_u32::<0>(t147[1]);
						}
						t140 = core::mem::transmute::<[u32; 32], R<2>>(t144);
					} else {
						let t148 = iota(0u32);
						let t149: R<1> = R([vmulq_u32(t148[0], vdupq_n_u32(168))]);
						let t150: R<1> = R([vmulhiq_u32(t148[0], vdupq_n_u32(168))]);
						let t151 = cat_w(lo(t149), lo(t150));
						let t152 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t151;
						let t153 = cat_w(lo(t152), hi(t152));
						t140 = if15eec92dc387f5c(l, lid0, live, x1, t153, x15, x7, x8, x9);
					}
					x23 = t140;
					x24 = R([x23[0]]);
					let t154 = shr64(x23, 32u64 as u32);
					x25 = R([t154[0]]);
					let t155: R<1>;
					let t156 = bits(&live);
					if t156.count_ones() <= 2 {
						let t157 = core::mem::transmute::<R<1>, [u32; 16]>(x25);
						let t158 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
						let mut t159 = [0u32; 16];
						let mut t160 = t156;
						while t160 != 0 {
							let j = t160.trailing_zeros() as usize;
							t160 &= t160 - 1;
							let t161: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t162 = i76acb8dbef277f11(l, lid0, splat(u32::MAX), t161, t157[j], t158[j]);
							t159[j] = vgetq_lane_u32::<0>(t162[0]);
						}
						t155 = core::mem::transmute::<[u32; 16], R<1>>(t159);
					} else {
						let t163 = iota(0u32);
						let t164: R<1> = R([vmulq_u32(t163[0], vdupq_n_u32(168))]);
						let t165: R<1> = R([vmulhiq_u32(t163[0], vdupq_n_u32(168))]);
						let t166 = cat_w(lo(t164), lo(t165));
						let t167 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t166;
						let t168 = cat_w(lo(t167), hi(t167));
						t155 = i4233f30ef9952b84(l, lid0, live, t168, x25, x24);
					}
					x26 = t155;
					let mut t169 = live;
					let mut t170 = Z1;
					loop {
						let t171 = splat(4294967295u32);
						let t172: R<1> = R([vcneq_u32(x26[0], t171[0])]);
						t169 = R([vandq_u32(vbicq_u32(t169[0], t170[0]), t172[0])]);
						if !any(&t169) { break; }
						let t173: R<1>;
						let t174 = bits(&t169);
						if t174.count_ones() <= 2 {
							let t175 = core::mem::transmute::<R<2>, [u32; 32]>(x15);
							let t176 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
							let t177 = core::mem::transmute::<R<1>, [u32; 16]>(x26);
							let mut t178 = [0u32; 16];
							let mut t179 = t174;
							while t179 != 0 {
								let j = t179.trailing_zeros() as usize;
								t179 &= t179 - 1;
								let t180: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
								let t181 = i80ed2983b35b6e2b(l, lid0, x1, t180, ((t175[16 + j] as u64) << 32 | t175[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t176[j], t177[j]);
								t178[j] = vgetq_lane_u32::<0>(t181[0]);
							}
							t173 = core::mem::transmute::<[u32; 16], R<1>>(t178);
						} else {
							let t182 = iota(0u32);
							let t183: R<1> = R([vmulq_u32(t182[0], vdupq_n_u32(168))]);
							let t184: R<1> = R([vmulhiq_u32(t182[0], vdupq_n_u32(168))]);
							let t185 = cat_w(lo(t183), lo(t184));
							let t186 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t185;
							let t187 = cat_w(lo(t186), hi(t186));
							t173 = i039ab9986397a9a1(l, lid0, t169, x1, t187, x15, x7, x8, x9, x26);
						}
						let t188: R<1> = R([vandq_u32(t169[0], t173[0])]);
						if any(&t188) {
							let t189 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
							x22 = R([vbslq_u32(t188[0], t189[0], x22[0])]);
							t170 = R([vorrq_u32(t170[0], t188[0])]);
						}
						let t190: R<1> = R([vbicq_u32(vandq_u32(t169[0], live[0]), t170[0])]);
						let t191: R<1>;
						let t192 = bits(&t190);
						if t192.count_ones() <= 2 {
							let t193 = core::mem::transmute::<R<1>, [u32; 16]>(x25);
							let t194 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
							let t195 = core::mem::transmute::<R<1>, [u32; 16]>(x26);
							let mut t196 = [0u32; 16];
							let mut t197 = t192;
							while t197 != 0 {
								let j = t197.trailing_zeros() as usize;
								t197 &= t197 - 1;
								let t198: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
								let t199 = i31efad080ea63b2f(l, lid0, splat(u32::MAX), t198, t193[j], t194[j], t195[j]);
								t196[j] = vgetq_lane_u32::<0>(t199[0]);
							}
							t191 = core::mem::transmute::<[u32; 16], R<1>>(t196);
						} else {
							let t200 = iota(0u32);
							let t201: R<1> = R([vmulq_u32(t200[0], vdupq_n_u32(168))]);
							let t202: R<1> = R([vmulhiq_u32(t200[0], vdupq_n_u32(168))]);
							let t203 = cat_w(lo(t201), lo(t202));
							let t204 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t203;
							let t205 = cat_w(lo(t204), hi(t204));
							t191 = iaa488a4acb8e10e9(l, lid0, t190, t205, x25, x24, x26);
						}
						x26 = t191;
					}
					let t206: R<1>;
					let t207 = bits(&live);
					if t207.count_ones() <= 2 {
						let t208 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
						let mut t209 = [0u32; 16];
						let mut t210 = t207;
						while t210 != 0 {
							let j = t210.trailing_zeros() as usize;
							t210 &= t210 - 1;
							let t211 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), x1, t208[j]);
							t209[j] = if t211 { u32::MAX } else { 0 };
						}
						t206 = core::mem::transmute::<[u32; 16], R<1>>(t209);
					} else {
						let t212 = splat64(x1 as usize as u64);
						t206 = i9b718872bf565273(l, lid0, live, t212, x9);
					}
					let t213: R<1> = R([vshrq_n_u32::<31>(x22[0])]);
					let t214: R<1> = R([vshrq_n_u32::<31>(t206[0])]);
					let t215: R<1> = R([vcneq_u32(t213[0], t214[0])]);
					let mut t216 = Z1;
					let t217: R<1> = R([vandq_u32(live[0], t215[0])]);
					let t218: R<1> = R([vbicq_u32(live[0], t215[0])]);
					{
						let t219 = splat(1u32);
						t216 = R([vbslq_u32(t217[0], t219[0], t216[0])]);
					}
					{
						t216 = R([vbslq_u32(t218[0], t32[0], t216[0])]);
					}
					x16 = t216;
				} else {
					let t220: R<1>;
					let t221 = bits(&live);
					if t221.count_ones() <= 2 {
						let t222 = core::mem::transmute::<R<2>, [u32; 32]>(x15);
						let t223 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
						let mut t224 = [0u32; 16];
						let mut t225 = t221;
						while t225 != 0 {
							let j = t225.trailing_zeros() as usize;
							t225 &= t225 - 1;
							let t226: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t227 = ie3311545432d75b0(l, lid0, x1, t226, ((t222[16 + j] as u64) << 32 | t222[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t223[j]);
							t224[j] = vgetq_lane_u32::<0>(t227[0]);
						}
						t220 = core::mem::transmute::<[u32; 16], R<1>>(t224);
					} else {
						let t228 = iota(0u32);
						let t229: R<1> = R([vmulq_u32(t228[0], vdupq_n_u32(168))]);
						let t230: R<1> = R([vmulhiq_u32(t228[0], vdupq_n_u32(168))]);
						let t231 = cat_w(lo(t229), lo(t230));
						let t232 = splat64((t47.as_ptr() as *const u8) as usize as u64) + t231;
						let t233 = cat_w(lo(t232), hi(t232));
						t220 = i576086d3134f1a1a(l, lid0, live, x1, t233, x15, x7, x8, x9);
					}
					let mut t234 = Z1;
					let t235: R<1> = R([vandq_u32(live[0], t220[0])]);
					let t236: R<1> = R([vbicq_u32(live[0], t220[0])]);
					{
						let t237 = splat(1u32);
						t234 = R([vbslq_u32(t235[0], t237[0], t234[0])]);
					}
					{
						t234 = R([vbslq_u32(t236[0], t32[0], t234[0])]);
					}
					x16 = t234;
				}
				let t238 = splat(1u32);
				let t239: R<1> = R([vceqq_u32(x16[0], t238[0])]);
				let t240 = ne64(x11, splat64(0u64));
				let t241: R<1> = R([vandq_u32(t239[0], t240[0])]);
				let t242: R<1> = R([vandq_u32(live[0], t241[0])]);
				{
					let t243 = bits(&t242);
					if t243.count_ones() <= 2 {
						let t244 = core::mem::transmute::<R<2>, [u32; 32]>(x11);
						let t245 = core::mem::transmute::<R<1>, [u32; 16]>(x12);
						let mut t246 = t243;
						while t246 != 0 {
							let j = t246.trailing_zeros() as usize;
							t246 &= t246 - 1;
							i98747490a51aa722(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), ((t244[16 + j] as u64) << 32 | t244[j] as u64) as usize as *const u8, t245[j], 1i32, 4294967295u32, 0u32);
						}
					} else {
						let t247 = splat64(x7 as usize as u64);
						let t248 = iota(x8);
						let t249 = splat(1i32 as u32);
						let t250 = splat(4294967295u32);
						i530c0a62a65041a1(l, lid0, t242, t247, t248, x11, x12, t249, t250, t32);
					}
				}
				res = R([vbslq_u32(live[0], x16[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `consolidate_places_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaddeee4004e71006(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i2c9bed2bcd406934(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t14, 40);
		let t16 = i9f1df5d194b99a0f(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = ifaf1a6fbb6f826b8(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = ix_on(live, t13);
		let t21 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t20, 64);
		let t22 = ix_on(live, t13);
		let t23 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t22, 104);
		let t24 = ix_on(live, t13);
		let t25 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t24, 104);
		x15 = i869658fcd4733343(l, lid0, live, t21, 32u32, t23, t25);
		let t26 = ix_on(live, t13);
		let t27 = ld_u64((t11.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t26, 40);
		let t28 = i74984a7de449e320(l, lid0, live, t27);
		let t29 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t30: R<1> = R([vmulq_u32(t28[0], t29[0])]);
		let t31: R<1> = R([vcltq_u32(t0[0], t30[0])]);
		let t32: R<1> = R([vandq_u32(live[0], t31[0])]);
		if any(&t32) {
			let t33 = i155971bb4d3d76a8(l, lid0, t32, t11.as_ptr() as *const u8, 0u32, x13);
			i5d5533e93a7a17e1(l, lid0, t32, t11.as_ptr() as *const u8, 0u32, x13, t33.as_ptr() as *const u8, 0u32, x10);
		}
		let t34 = iafa774092d0910a3(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t35: R<1> = R([vcltq_u32(t0[0], t34[0])]);
		let t36: R<1> = R([vandq_u32(live[0], t35[0])]);
		if any(&t36) {
			i67edf65a05b437e5(l, lid0, t36, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, x10);
		}
		let t37 = i62c20ef25663bf5f(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t38 = ix_on(live, t13);
		let t39 = ld_u32((t37.as_ptr() as *const u8) as *const u8, t38, 216);
		let t40 = i62c20ef25663bf5f(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t41 = ix_on(live, t13);
		let t42 = ld_u32((t40.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t41, 216);
		let t43: R<1> = R([vaddq_u32(t39[0], t42[0])]);
		let t44 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t45: R<1> = R([vmulq_u32(t43[0], t44[0])]);
		let t46: R<1> = R([vcltq_u32(t0[0], t45[0])]);
		let t47: R<1> = R([vandq_u32(live[0], t46[0])]);
		if any(&t47) {
			let t48 = i155971bb4d3d76a8(l, lid0, t47, t11.as_ptr() as *const u8, 0u32, x13);
			i2f73bddec5be57b1(l, lid0, t47, x13, t19.as_ptr() as *const u8, 0u32, t48.as_ptr() as *const u8, 0u32, x15, x10);
		}
		let t49 = i62c20ef25663bf5f(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t50 = ix_on(live, t13);
		let t51 = ld_u32((t49.as_ptr() as *const u8) as *const u8, t50, 216);
		let t52 = i155971bb4d3d76a8(l, lid0, live, t11.as_ptr() as *const u8, 0u32, x13);
		let t53 = ix_on(live, t13);
		let t54 = ld_u32((t52.as_ptr() as *const u8).wrapping_add(228u64 as usize) as *const u8, t53, 304);
		let t55 = splat(1u32);
		let t56: R<1> = R([vaddq_u32(t54[0], t55[0])]);
		let t57: R<1> = R([vmulq_u32(t51[0], t56[0])]);
		let t58: R<1> = R([vcltq_u32(t0[0], t57[0])]);
		let t59: R<1> = R([vandq_u32(live[0], t58[0])]);
		if any(&t59) {
			let t60 = i155971bb4d3d76a8(l, lid0, t59, t11.as_ptr() as *const u8, 0u32, x13);
			let t61 = bits(&t59);
			if t61.count_ones() <= 2 {
				let t62 = core::mem::transmute::<R<1>, [u32; 16]>(x15);
				let mut t63 = t61;
				while t63 != 0 {
					let j = t63.trailing_zeros() as usize;
					t63 &= t63 - 1;
					let t64: *const u8 = ((t19.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(104));
					let t65: *const u8 = ((t60.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(304));
					ie8b46ff15853b96b(l, lid0, x13, t64, t65, t62[j], x10.wrapping_add(j as u32));
				}
			} else {
				if9b9070f606326e6(l, lid0, t59, x13, t19.as_ptr() as *const u8, 0u32, t60.as_ptr() as *const u8, 0u32, x15, x10);
			}
		}
	}
}

/// `rel_own_len`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae1f517d99912b43(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(40u32).wrapping_add(0u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `chains_finish_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae4bda76f6d9fe42(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `state_get`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iae91517f75f7df19(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i785e2817ffd84874(l, lid0, live, x0, x1, x2);
	let t1 = splat64(x0 as usize as u64);
	let t2 = i134db8613b1ab0de(l, lid0, live, t1, t0);
	let t3 = splat(x2);
	let t4 = splat(x3);
	res = i034dcc8d62770ea2(l, lid0, live, t2.as_ptr() as *const u8, 0u32, t3, t4);
	return res;
}

/// `k0_reindex`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaeacf93e43525826(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7 = Z1;
	let mut live = k;
	if !any(&live) { return; }
	x4 = 384u32.wrapping_add((x0.wrapping_add(352usize) as *const u64).read_unaligned() as u32);
	x5 = x2;
	let mut t0 = live;
	loop {
		let t1 = iota(x5);
		let t2 = splat(x1);
		let t3: R<1> = R([vcltq_u32(t1[0], t2[0])]);
		t0 = R([vandq_u32(t0[0], t3[0])]);
		if !any(&t0) { break; }
		let t4 = Z1;
		let t5: R<1> = R([vmlaq_u32(vdupq_n_u32(x5.wrapping_mul(4u32).wrapping_add(x4.wrapping_add(32u32))), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
		let t6 = words1(t5);
		stj_u32(t0, t4, |j| (x0 as *mut u8).add(t6[j] as usize * 1));
		let t7: R<1> = R([vandq_u32(t0[0], live[0])]);
		x5 = x5.wrapping_add(x3);
	}
	i1524a186ede64168(l, lid0, live);
	let t8 = iota(x2);
	let t9 = Z1;
	let t10: R<1> = R([vceqq_u32(t8[0], t9[0])]);
	let t11: R<1> = R([vandq_u32(live[0], t10[0])]);
	if any(&t11) {
		if any(&t11) { (x0.wrapping_add((x4 as u64) as usize) as *mut u32).write_unaligned(0u32); }
		if any(&t11) { (x0.wrapping_add((x4.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(5u32); }
		x6 = 0u32;
		loop {
			if !(x6 < 4u32) { break; }
			if any(&t11) { (x0.wrapping_add((x4 as u64) as usize).wrapping_add(8usize).wrapping_add((2u32.wrapping_mul(x6) as u64) as usize) as *mut u16).write_unaligned(0u16); }
			let t12 = x6;
			x6 = x6.wrapping_add(1u32);
		}
		if any(&t11) { (x0.wrapping_add((x4.wrapping_add(24u32) as u64) as usize) as *mut u32).write_unaligned(x1); }
		if any(&t11) { (x0.wrapping_add((x4.wrapping_add(28u32) as u64) as usize) as *mut u32).write_unaligned(0u32); }
		if any(&t11) { (x0.wrapping_add(352usize) as *mut u64).write_unaligned(x4.wrapping_add(32u32).wrapping_add(4u32.wrapping_mul(x1)).wrapping_sub(384u32) as u64); }
		if any(&t11) { (x0.wrapping_add(360usize) as *mut u64).write_unaligned(x4 as u64); }
		if any(&t11) { (x0.wrapping_add(368usize) as *mut u64).write_unaligned(0u64); }
		x7 = splat(384u32);
		loop {
			let t13 = splat(x4);
			let t14: R<1> = R([vcltq_u32(x7[0], t13[0])]);
			let t15: R<1> = R([vandq_u32(t14[0], t11[0])]);
			if !any(&t15) { break; }
			let t16 = splat(4u32);
			let t17: R<1> = R([vaddq_u32(x7[0], t16[0])]);
			let t18 = ix_on(t11, t17);
			let t19 = ld_u32(x0 as *const u8, t18, 1);
			let t20: R<1> = R([vcleq_u32(t19[0], t16[0])]);
			let t21 = ix_on(t11, x7);
			let t22 = ld_u32(x0 as *const u8, t21, 1);
			let t23 = splat(4294967295u32);
			let t24: R<1> = R([vcneq_u32(t22[0], t23[0])]);
			let t25: R<1> = R([vandq_u32(t20[0], t24[0])]);
			let t26: R<1> = R([vandq_u32(t25[0], t11[0])]);
			if any(&t26) {
				let t27 = bits(&t11);
				let t28 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
				let mut t29 = t27;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					i5603100753022c9b(l, lid0, splat(u32::MAX), x0, t28[j]);
				}
			}
			let t30: R<1>;
			let t31 = bits(&t11);
			let t32 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
			let mut t33 = [0u32; 16];
			let mut t34 = t31;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				let t35 = icfbf9a2ce19e136f(l, lid0, splat(u32::MAX), x0, t32[j]);
				t33[j] = t35;
			}
			t30 = core::mem::transmute::<[u32; 16], R<1>>(t33);
			x7 = t30;
		}
	}
	i1524a186ede64168(l, lid0, live);
}

/// `consolidate_pscan_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf186dca77b0a11d(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ie862e0bcbcb851d7(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ie862e0bcbcb851d7(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `k0_pass_place_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf1fa1bd0491a414(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11 = [[0u8; 200]; 16];
	let mut x19 = [[0u8; 136]; 16];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x20: u32 = 0;
	let [mut x12, mut x13, mut x14] = [Z1; 3];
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
		x13 = splat(4294967295u32);
		let t11 = x11.as_mut_ptr() as *const u8;
		x14 = ic8d0e22a2c5c15e8(l, lid0, live, arg0, arg1, arg2, t0, t11, 0u32, &mut x12);
		x15 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x16 = i57debe07090db760(l, lid0, live, arg0, arg2);
		x17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x18 = iedeb8262966b3b5c(l, lid0, live, x16);
		let t12 = core::mem::transmute::<R<1>, [u32; 16]>(live);
		for j in 0..16 { if t12[j] != 0 { core::ptr::write_bytes(((x19.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 136); } }
		let t13 = core::mem::transmute::<R<1>, [u32; 16]>(live);
		for j in 0..16 { if t13[j] != 0 { core::ptr::write_bytes(((x19.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
		let t14 = Z1;
		let t15 = iota(0u32);
		let t16 = words1(t15);
		stj_u32(live, t14, |j| ((x19.as_mut_ptr() as *const u8) as *mut u8).add(t16[j] as usize * 136));
		let t17 = core::mem::transmute::<R<1>, [u32; 16]>(live);
		for j in 0..16 { if t17[j] != 0 { core::ptr::write_bytes(((x19.as_mut_ptr() as *const u8).wrapping_add(32) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
		let t18 = words1(t15);
		stj_u32(live, t14, |j| ((x19.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t18[j] as usize * 136));
		let t19 = core::mem::transmute::<R<1>, [u32; 16]>(live);
		for j in 0..16 { if t19[j] != 0 { core::ptr::write_bytes(((x19.as_mut_ptr() as *const u8).wrapping_add(64) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(136)) as *mut u8, 0, 64); } }
		let t20 = splat64(0u64);
		let t21 = words1(t15);
		stj_u64(live, t20, |j| ((x19.as_mut_ptr() as *const u8).wrapping_add(64) as *mut u8).add(t21[j] as usize * 136));
		let t22 = splat(if 1i32 != 0 { 1 } else { 0 });
		let t23 = words1(t15);
		stj_u8(live, t22, |j| ((x19.as_mut_ptr() as *const u8).wrapping_add(128) as *mut u8).add(t23[j] as usize * 136));
		let t24 = splat(((arg2.wrapping_add(8usize) as *const i64).read_unaligned() as i32) as u32);
		let t25 = words1(t15);
		stj_u32(live, t24, |j| ((x19.as_mut_ptr() as *const u8).wrapping_add(132) as *mut u8).add(t25[j] as usize * 136));
		x20 = 0u32;
		loop {
			if !(x20 < 8u32) { break; }
			let t26 = ifaeaa7447b81b56f(l, lid0, live, x18);
			let t27: R<1>;
			if (8u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(8u32).wrapping_add(x20).wrapping_mul(4u32).wrapping_add(t26)) as u64) + 15 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t28 = (x15 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(x20).wrapping_mul(4u32).wrapping_add(t26) as usize) * 1);
				t27 = R(core::array::from_fn(|r| vld1q_u32((t28 as *const u32).add(16 * r))));
			} else {
				let mut t29 = Z1;
				if ((x10.wrapping_mul(8u32).wrapping_add(x20).wrapping_mul(4u32).wrapping_add(t26)) as u64) + 15 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
					let t30 = (x15 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(x20).wrapping_mul(4u32).wrapping_add(t26) as usize) * 1);
					let t31 = (8u32.wrapping_mul(4u32) as usize) * 1;
					t29 = ldj_u32(|j| t30.add(j * t31) as *const u8);
				} else {
					let t32: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(x20).wrapping_mul(4u32).wrapping_add(t26)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
					let t33 = ix_on(live, t32);
					t29 = ld_u32(x15 as *const u8, t33, 1);
				}
				t27 = t29;
			}
			let t34 = words1(t15);
			stj_u32(live, t27, |j| ((x19.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize).wrapping_add((x20 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t34[j] as usize * 136));
			let t35: u32 = (arg1.wrapping_add((4u32.wrapping_add(x20) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
			let t36 = i23fa898e87babca6(l, lid0, live, arg0, t35);
			let t37 = splat64(t36 as usize as u64);
			let t38 = words1(t15);
			stj_u64(live, t37, |j| ((x19.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize).wrapping_add((x20 as u64).wrapping_mul(8u64) as usize) as *mut u8).add(t38[j] as usize * 136));
			let t39 = x20;
			x20 = x20.wrapping_add(1u32);
		}
		let t40 = x11.as_mut_ptr() as *const u8;
		let t41 = x19.as_mut_ptr() as *const u8;
		let t42 = i951112aea2a5a020(l, lid0, live, t40, 0u32, t41, 0u32, x14, &mut x13);
	}
}

/// `merge_enckeys_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf52464243e9d8b4(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i2c9bed2bcd406934(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t14, 40);
		let t16 = i9f1df5d194b99a0f(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = ifaf1a6fbb6f826b8(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = i32aaf0d32a4883b4(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, t19.as_ptr() as *const u8, 0u32);
		i69afc518726cff4e(l, lid0, live, t20.as_ptr() as *const u8, 0u32, x10);
	}
}

/// `ch_counted`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf72914f51c62db3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> bool {
	let mut x4: bool = false;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	let t0 = i7bf2f0baf37b246f(l, lid0, live, x0, x3);
	if !(t0) {
		res = 0i32 != 0;
		return res;
	}
	x4 = 0i32 != 0;
	x5 = 0u32;
	't1: loop {
		if !(x5 < x1) { break; }
		't2: {
			let t3 = i7bf2f0baf37b246f(l, lid0, live, x0, x5);
			let mut t4: bool = !t3;
			if !t4 {
				let t5 = i6e8e0a5e0a7139d8(l, lid0, live, x0, x2, x5);
				let t6 = i6e8e0a5e0a7139d8(l, lid0, live, x0, x2, x3);
				t4 = t5 != t6;
			}
			if t4 {
				break 't2;
			}
			let t7 = i25f768ffde258994(l, lid0, live, x0, x5);
			if ((((t7) & (2u32))) != (0u32)) {
				res = 0i32 != 0;
				return res;
			}
			let t8 = i25f768ffde258994(l, lid0, live, x0, x5);
			if ((((t8) & (1u32))) != (0u32)) {
				x4 = 1i32 != 0;
			}
		}
		let t9 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `clif_rel_key_mix`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaf83e601bf64e9f9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u64, x3: u64) -> u64 {
	let mut x4: u32 = 0;
	let mut x5: u64 = 0;
	let mut x6: u64 = 0;
	let mut x7: u64 = 0;
	let mut x8: u64 = 0;
	let mut x9: u64 = 0;
	let mut x10: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x4 = 0u32;
	x5 = 0u64;
	x6 = 0u64;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x7 = x5 ^ x6;
	x8 = x7.wrapping_mul(11400714819323198485u64);
	x9 = x8.wrapping_shr(29u64 as u32);
	x10 = x8 ^ x9;
	res = x10;
	return res;
}

/// `n_out`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iafa774092d0910a3(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = t2 + splat64(0u64);
	res = lda_u32(t3, live);
	return res;
}

/// `phase_sketch`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib017c0bbc353321e(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32, x5: u32, arg8: *const u8, arg8_x7: *const u8, arg5: *const u8) {
    let a0: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: *const u8 = core::ptr::null();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x18: u32 = 0;
	let mut x17 = Z1;
	let mut live = splat(u32::MAX);
	x9 = x2.wrapping_add(((383u32 & (!63u32)) as u64) as usize).wrapping_add((x3.wrapping_mul(84352u32) as u64) as usize);
	x10 = 0u64 as u64 as usize as *const u8;
	x11 = 4294967295u32;
	x12 = 0u32;
	if ((a0) != (4294967295u32)) {
		x10 = i23fa898e87babca6(l, lid0, splat(u32::MAX), a1, a0);
		x13 = (x10.wrapping_add(336usize) as *const u64).read_unaligned() as u32;
		x14 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x10, x13.wrapping_add(216u32), 1u32);
		let t0 = i6cd9c82ced3f1e84(l, lid0, splat(u32::MAX), x10, x13.wrapping_add(216u32));
		let mut t1: bool = t0 > 8u32.wrapping_mul(x3);
		if t1 {
			let t2 = i6cd9c82ced3f1e84(l, lid0, splat(u32::MAX), x10, x14.wrapping_add(8u32.wrapping_mul(x3)));
			t1 = t2 > 0u32;
		}
		if t1 {
			x11 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x10, x14.wrapping_add(8u32.wrapping_mul(x3)), 1u32);
			let t3 = i6cd9c82ced3f1e84(l, lid0, splat(u32::MAX), x10, x14.wrapping_add(8u32.wrapping_mul(x3)));
			x12 = x11.wrapping_add(t3);
		}
	}
	if ((x11) != (4294967295u32)) {
		ic51006b3beebfbb2(l, lid0, x9, x10, x11, x12, x4, x5);
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x15 = i5d1e6755a9f85b05(l, lid0, splat(u32::MAX), x1);
	x16 = i5f24ed675e925d7d(l, lid0, splat(u32::MAX), x1);
	if (((x4) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 15))) {
	} else {
		let t4 = iota(x4);
		let t5 = Z1;
		let t6: R<1> = R([vceqq_u32(t4[0], t5[0])]);
		let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
		{
			let t8 = bits(&t7);
			let mut t9 = t8;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				iea1a89895a6ffe6b(l, lid0, x9);
			}
			let mut t10 = splat(if x11 != 4294967295u32 { u32::MAX } else { 0 });
			if (((x11) != (4294967295u32))) {
				let t11: R<1>;
				let t12 = bits(&t7);
				let mut t13 = [0u32; 16];
				let mut t14 = t12;
				while t14 != 0 {
					let j = t14.trailing_zeros() as usize;
					t14 &= t14 - 1;
					let t15 = ibf0c11b4d563f5fb(l, lid0, x9, x10, x11, x12);
					t13[j] = if t15 { u32::MAX } else { 0 };
				}
				t11 = core::mem::transmute::<[u32; 16], R<1>>(t13);
				t10 = R([vmvnq_u32(t11[0])]);
			}
			let t16: R<1> = R([vandq_u32(t10[0], t7[0])]);
			if any(&t16) {
				let t17 = bits(&t7);
				let mut t18 = t17;
				while t18 != 0 {
					let j = t18.trailing_zeros() as usize;
					t18 &= t18 - 1;
					iea1a89895a6ffe6b(l, lid0, x9);
				}
			}
		}
	}
	i1524a186ede64168(l, lid0, splat(u32::MAX));
	let t19 = i51ca57f8c0a59267(l, lid0, splat(u32::MAX), x0, x1);
	i8fbfac1153aba9c2(l, lid0, x9, t19.as_ptr(), x3, x4, x5, arg8);
	ie8480308cbf9ff7b(l, lid0, x9, a1, a0, x1, x16, x3, x4, x5, arg8);
	x17 = if73bd9d42e478513(l, lid0, x9, 0u64 as u64 as usize as *const u8, 0u32, x4, x5, arg8);
	if (((x4) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 15))) {
	} else {
		let t20 = iota(x4);
		let t21 = Z1;
		let t22: R<1> = R([vceqq_u32(t20[0], t21[0])]);
		let t23: R<1> = R([vandq_u32(live[0], t22[0])]);
		{
			let t24 = splat(8u32);
			let t25 = i59c3730dd6eb9d73(l, lid0, t23, arg5, 1u32, x17, t24);
			let t26 = bits(&t23);
			if t26 != 0 {
			    let j = 31 - t26.leading_zeros() as usize;
			    (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 16]>(t25)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x18 = (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	if ((x18) == (4294967295u32)) {
		return;
	}
	let t27 = if73bd9d42e478513(l, lid0, x9, x1, x18, x4, x5, arg8);
	if (((x4) as u64 + 15) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 15))) {
	} else {
		let t28 = iota(x4);
		let t29 = Z1;
		let t30: R<1> = R([vceqq_u32(t28[0], t29[0])]);
		let t31: R<1> = R([vandq_u32(live[0], t30[0])]);
		{
			let t32: R<1>;
			let t33 = bits(&t31);
			let mut t34 = [0u32; 16];
			let mut t35 = t33;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				let t36 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x1, x15.wrapping_add(216u32), 1u32);
				t34[j] = t36;
			}
			t32 = core::mem::transmute::<[u32; 16], R<1>>(t34);
			let t37 = splat(8u32.wrapping_mul(x3));
			let t38: R<1> = R([vaddq_u32(t32[0], t37[0])]);
			let t39 = bits(&t31);
			let t40 = core::mem::transmute::<R<1>, [u32; 16]>(t38);
			let t41 = core::mem::transmute::<R<1>, [u32; 16]>(x17);
			let mut t42 = t39;
			while t42 != 0 {
				let j = t42.trailing_zeros() as usize;
				t42 &= t42 - 1;
				i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x1, t40[j], x18, t41[j], 1u32);
			}
		}
	}
}

/// `delta_key_next_at`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib078bf246a262a09(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0: R<1> = R([x1[0]]);
	let t1 = splat64((1u64 as usize as *const u8) as usize as u64) + cat_w(t0, Z1);
	let t2 = cat_w(lo(t1), hi(t1));
	let t3 = splat64(4u64) * t2;
	let t4 = x0 + t3;
	res = ie4051d8ded6a0e11(l, lid0, live, t4);
	return res;
}

/// `text_next`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib0cdb9cfcff2ff03(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32) -> R<1> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b as *const u8, t1, 40);
	let t3 = iota(x0i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t4, 40);
	let t6: R<1> = R([vcgeq_u32(t2[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	{
		let t8 = Z1;
		res = R([vbslq_u32(t7[0], t8[0], res[0])]);
		live = R([vbicq_u32(live[0], t7[0])]);
	}
	if any(&live) {
		let t9 = ix_on(live, t3);
		let t10 = ld_u64(x0b as *const u8, t9, 40);
		let t11 = ix_on(live, t0);
		let t12 = ld_u32(x1b as *const u8, t11, 40);
		let t13 = t12;
		let t14 = splat(1u32);
		let t15: R<1> = R([vaddq_u32(t12[0], t14[0])]);
		let t16 = words1(t0);
		stj_u32(live, t15, |j| (x1b as *mut u8).add(t16[j] as usize * 40));
		let t17: R<1> = R([t13[0]]);
		let t18 = t10 + cat_w(t17, Z1);
		x3 = lda_u8(t18, live);
		let t19 = ix_on(live, t3);
		let t20 = ld_u8(x0b.wrapping_add(16u64 as usize) as *const u8, t19, 40);
		let t21: R<1> = R([vceqzq_u32(t20[0])]);
		let t22 = splat(92u32);
		let t23: R<1> = R([vcneq_u32(x3[0], t22[0])]);
		let t24: R<1> = R([vorrq_u32(t21[0], t23[0])]);
		let t25: R<1> = R([vandq_u32(live[0], t24[0])]);
		if any(&t25) {
			let t26 = splat(128u32);
			let t27: R<1> = R([vcltq_u32(x3[0], t26[0])]);
			let mut t28 = Z1;
			let t29: R<1> = R([vandq_u32(t25[0], t27[0])]);
			let t30: R<1> = R([vbicq_u32(t25[0], t27[0])]);
			{
				t28 = R([vbslq_u32(t29[0], t14[0], t28[0])]);
			}
			{
				let t31 = splat(224u32);
				let t32: R<1> = R([vcltq_u32(x3[0], t31[0])]);
				let mut t33 = Z1;
				let t34: R<1> = R([vandq_u32(t30[0], t32[0])]);
				let t35: R<1> = R([vbicq_u32(t30[0], t32[0])]);
				{
					let t36 = splat(2u32);
					t33 = R([vbslq_u32(t34[0], t36[0], t33[0])]);
				}
				{
					let t37 = splat(240u32);
					let t38: R<1> = R([vcltq_u32(x3[0], t37[0])]);
					let mut t39 = Z1;
					let t40: R<1> = R([vandq_u32(t35[0], t38[0])]);
					let t41: R<1> = R([vbicq_u32(t35[0], t38[0])]);
					{
						let t42 = splat(3u32);
						t39 = R([vbslq_u32(t40[0], t42[0], t39[0])]);
					}
					{
						let t43 = splat(4u32);
						t39 = R([vbslq_u32(t41[0], t43[0], t39[0])]);
					}
					t33 = R([vbslq_u32(t35[0], t39[0], t33[0])]);
				}
				t28 = R([vbslq_u32(t30[0], t33[0], t28[0])]);
			}
			x4 = t28;
			let t44 = iota(x2i);
			let t45 = words1(t44);
			stj_u32(t25, x3, |j| (x2b as *mut u8).add(t45[j] as usize * 40));
			x5 = 1u32;
			let mut t46 = t25;
			loop {
				let t47 = splat(x5);
				let t48: R<1> = R([vcltq_u32(t47[0], x4[0])]);
				let t49 = ix_on(t46, t0);
				let t50 = ld_u32(x1b as *const u8, t49, 40);
				let t51 = ix_on(t46, t3);
				let t52 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t51, 40);
				let t53: R<1> = R([vcltq_u32(t50[0], t52[0])]);
				let t54: R<1> = R([vandq_u32(t48[0], t53[0])]);
				t46 = R([vandq_u32(t46[0], t54[0])]);
				if !any(&t46) { break; }
				let t55 = ix_on(t46, t44);
				let t56 = ld_u32(x2b as *const u8, t55, 40);
				let t57 = ix_on(t46, t3);
				let t58 = ld_u64(x0b as *const u8, t57, 40);
				let t59 = ix_on(t46, t0);
				let t60 = ld_u32(x1b as *const u8, t59, 40);
				let t61 = t60;
				let t62: R<1> = R([vaddq_u32(t60[0], t14[0])]);
				let t63 = words1(t0);
				stj_u32(t46, t62, |j| (x1b as *mut u8).add(t63[j] as usize * 40));
				let t64: R<1> = R([t61[0]]);
				let t65 = t58 + cat_w(t64, Z1);
				let t66 = lda_u8(t65, t46);
				let t67: R<1> = R([vshlq_u32(t66[0], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))]);
				let t68: R<1> = R([vorrq_u32(t56[0], t67[0])]);
				let t69 = words1(t44);
				stj_u32(t46, t68, |j| (x2b as *mut u8).add(t69[j] as usize * 40));
				let t70: R<1> = R([vandq_u32(t46[0], live[0])]);
				let t71 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = R([vbslq_u32(t25[0], x4[0], res[0])]);
			live = R([vbicq_u32(live[0], t25[0])]);
		}
		if any(&live) {
			let t72 = ix_on(live, t0);
			let t73 = ld_u32(x1b as *const u8, t72, 40);
			let t74 = ix_on(live, t3);
			let t75 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t74, 40);
			let t76: R<1> = R([vcgeq_u32(t73[0], t75[0])]);
			let t77: R<1> = R([vandq_u32(live[0], t76[0])]);
			if any(&t77) {
				let t78: R<1>;
				let t79 = bits(&t77);
				if t79.count_ones() <= 2 {
					let mut t80 = [0u32; 16];
					let mut t81 = t79;
					while t81 != 0 {
						let j = t81.trailing_zeros() as usize;
						t81 &= t81 - 1;
						let t82 = id3f687ad0e2f3038(l, lid0, splat(u32::MAX), 92u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
						t80[j] = t82;
					}
					t78 = core::mem::transmute::<[u32; 16], R<1>>(t80);
				} else {
					t78 = iffd6f69c934f0972(l, lid0, t77, t22, x2b, x2i);
				}
				res = R([vbslq_u32(t77[0], t78[0], res[0])]);
				live = R([vbicq_u32(live[0], t77[0])]);
			}
			if any(&live) {
				let t83 = ix_on(live, t3);
				let t84 = ld_u64(x0b as *const u8, t83, 40);
				let t85 = ix_on(live, t0);
				let t86 = ld_u32(x1b as *const u8, t85, 40);
				let t87 = t86;
				let t88: R<1> = R([vaddq_u32(t86[0], t14[0])]);
				let t89 = words1(t0);
				stj_u32(live, t88, |j| (x1b as *mut u8).add(t89[j] as usize * 40));
				let t90: R<1> = R([t87[0]]);
				let t91 = t84 + cat_w(t90, Z1);
				x6 = lda_u8(t91, live);
				let t92 = R([vdupq_n_u32(6)]);
				let t93: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(117u32)), vdupq_n_u32(5), t92[0])]);
				let t94: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(114u32)), vdupq_n_u32(4), t93[0])]);
				let t95: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(116u32)), vdupq_n_u32(3), t94[0])]);
				let t96: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(110u32)), vdupq_n_u32(2), t95[0])]);
				let t97: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(92u32)), vdupq_n_u32(1), t96[0])]);
				let t98: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(34u32)), Z, t97[0])]);
				let t99 = t98;
				't100: {
					let t101: R<1> = R([vandq_u32(live[0], vcleq_u32(t99[0], Z))]);
					if any(&t101) {
						let t102: R<1>;
						let t103 = bits(&t101);
						if t103.count_ones() <= 2 {
							let mut t104 = [0u32; 16];
							let mut t105 = t103;
							while t105 != 0 {
								let j = t105.trailing_zeros() as usize;
								t105 &= t105 - 1;
								let t106 = id3f687ad0e2f3038(l, lid0, splat(u32::MAX), 34u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t104[j] = t106;
							}
							t102 = core::mem::transmute::<[u32; 16], R<1>>(t104);
						} else {
							let t107 = splat(34u32);
							t102 = iffd6f69c934f0972(l, lid0, t101, t107, x2b, x2i);
						}
						res = R([vbslq_u32(t101[0], t102[0], res[0])]);
						live = R([vbicq_u32(live[0], t101[0])]);
					}
					let t108: R<1> = R([vandq_u32(live[0], vcleq_u32(t99[0], vdupq_n_u32(1)))]);
					if any(&t108) {
						let t109: R<1>;
						let t110 = bits(&t108);
						if t110.count_ones() <= 2 {
							let mut t111 = [0u32; 16];
							let mut t112 = t110;
							while t112 != 0 {
								let j = t112.trailing_zeros() as usize;
								t112 &= t112 - 1;
								let t113 = id3f687ad0e2f3038(l, lid0, splat(u32::MAX), 92u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t111[j] = t113;
							}
							t109 = core::mem::transmute::<[u32; 16], R<1>>(t111);
						} else {
							t109 = iffd6f69c934f0972(l, lid0, t108, t22, x2b, x2i);
						}
						res = R([vbslq_u32(t108[0], t109[0], res[0])]);
						live = R([vbicq_u32(live[0], t108[0])]);
					}
					let t114: R<1> = R([vandq_u32(live[0], vcleq_u32(t99[0], vdupq_n_u32(2)))]);
					if any(&t114) {
						let t115: R<1>;
						let t116 = bits(&t114);
						if t116.count_ones() <= 2 {
							let mut t117 = [0u32; 16];
							let mut t118 = t116;
							while t118 != 0 {
								let j = t118.trailing_zeros() as usize;
								t118 &= t118 - 1;
								let t119 = id3f687ad0e2f3038(l, lid0, splat(u32::MAX), 10u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t117[j] = t119;
							}
							t115 = core::mem::transmute::<[u32; 16], R<1>>(t117);
						} else {
							let t120 = splat(10u32);
							t115 = iffd6f69c934f0972(l, lid0, t114, t120, x2b, x2i);
						}
						res = R([vbslq_u32(t114[0], t115[0], res[0])]);
						live = R([vbicq_u32(live[0], t114[0])]);
					}
					let t121: R<1> = R([vandq_u32(live[0], vcleq_u32(t99[0], vdupq_n_u32(3)))]);
					if any(&t121) {
						let t122: R<1>;
						let t123 = bits(&t121);
						if t123.count_ones() <= 2 {
							let mut t124 = [0u32; 16];
							let mut t125 = t123;
							while t125 != 0 {
								let j = t125.trailing_zeros() as usize;
								t125 &= t125 - 1;
								let t126 = id3f687ad0e2f3038(l, lid0, splat(u32::MAX), 9u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t124[j] = t126;
							}
							t122 = core::mem::transmute::<[u32; 16], R<1>>(t124);
						} else {
							let t127 = splat(9u32);
							t122 = iffd6f69c934f0972(l, lid0, t121, t127, x2b, x2i);
						}
						res = R([vbslq_u32(t121[0], t122[0], res[0])]);
						live = R([vbicq_u32(live[0], t121[0])]);
					}
					let t128: R<1> = R([vandq_u32(live[0], vcleq_u32(t99[0], vdupq_n_u32(4)))]);
					if any(&t128) {
						let t129: R<1>;
						let t130 = bits(&t128);
						if t130.count_ones() <= 2 {
							let mut t131 = [0u32; 16];
							let mut t132 = t130;
							while t132 != 0 {
								let j = t132.trailing_zeros() as usize;
								t132 &= t132 - 1;
								let t133 = id3f687ad0e2f3038(l, lid0, splat(u32::MAX), 13u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t131[j] = t133;
							}
							t129 = core::mem::transmute::<[u32; 16], R<1>>(t131);
						} else {
							let t134 = splat(13u32);
							t129 = iffd6f69c934f0972(l, lid0, t128, t134, x2b, x2i);
						}
						res = R([vbslq_u32(t128[0], t129[0], res[0])]);
						live = R([vbicq_u32(live[0], t128[0])]);
					}
					let t135: R<1> = R([vandq_u32(live[0], vcleq_u32(t99[0], vdupq_n_u32(5)))]);
					if any(&t135) {
						let t136: R<1>;
						let t137 = bits(&t135);
						if t137.count_ones() <= 2 {
							let mut t138 = [0u32; 16];
							let mut t139 = t137;
							while t139 != 0 {
								let j = t139.trailing_zeros() as usize;
								t139 &= t139 - 1;
								let t140 = i92b5538626bfea90(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40)), (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t138[j] = t140;
							}
							t136 = core::mem::transmute::<[u32; 16], R<1>>(t138);
						} else {
							t136 = i7c76c7b0229cf34c(l, lid0, t135, x0b, x0i, x1b, x1i);
						}
						x7 = R([vbslq_u32(t135[0], t136[0], x7[0])]);
						let t141 = splat(4294967295u32);
						let t142: R<1> = R([vceqq_u32(x7[0], t141[0])]);
						let mut t143 = Z1;
						let t144: R<1> = R([vandq_u32(t135[0], t142[0])]);
						let t145: R<1> = R([vbicq_u32(t135[0], t142[0])]);
						{
							t143 = R([vbslq_u32(t144[0], t141[0], t143[0])]);
						}
						if any(&t145) {
							let t146: R<1>;
							let t147 = bits(&t145);
							if t147.count_ones() <= 2 {
								let t148 = core::mem::transmute::<R<1>, [u32; 16]>(x7);
								let mut t149 = [0u32; 16];
								let mut t150 = t147;
								while t150 != 0 {
									let j = t150.trailing_zeros() as usize;
									t150 &= t150 - 1;
									let t151 = id3f687ad0e2f3038(l, lid0, splat(u32::MAX), t148[j], (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
									t149[j] = t151;
								}
								t146 = core::mem::transmute::<[u32; 16], R<1>>(t149);
							} else {
								t146 = iffd6f69c934f0972(l, lid0, t145, x7, x2b, x2i);
							}
							t143 = R([vbslq_u32(t145[0], t146[0], t143[0])]);
						}
						res = R([vbslq_u32(t135[0], t143[0], res[0])]);
						live = R([vbicq_u32(live[0], t135[0])]);
					}
					let t152: R<1> = R([vandq_u32(live[0], vcleq_u32(t99[0], vdupq_n_u32(6)))]);
					if any(&t152) {
						let t153 = ix_on(t152, t0);
						let t154 = ld_u32(x1b as *const u8, t153, 40);
						let t155 = t154;
						let t156: R<1> = R([vsubq_u32(t154[0], t14[0])]);
						let t157 = words1(t0);
						stj_u32(t152, t156, |j| (x1b as *mut u8).add(t157[j] as usize * 40));
						let t158: R<1>;
						let t159 = bits(&t152);
						if t159.count_ones() <= 2 {
							let mut t160 = [0u32; 16];
							let mut t161 = t159;
							while t161 != 0 {
								let j = t161.trailing_zeros() as usize;
								t161 &= t161 - 1;
								let t162 = id3f687ad0e2f3038(l, lid0, splat(u32::MAX), 92u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t160[j] = t162;
							}
							t158 = core::mem::transmute::<[u32; 16], R<1>>(t160);
						} else {
							t158 = iffd6f69c934f0972(l, lid0, t152, t22, x2b, x2i);
						}
						res = R([vbslq_u32(t152[0], t158[0], res[0])]);
						live = R([vbicq_u32(live[0], t152[0])]);
					}
				}
			}
		}
	}
	res
}

/// `consolidate_rowsout_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib0d5337d2544a8a9(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i681c76dabf71d110(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i681c76dabf71d110(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `cand_id`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib1211c1c153555eb(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, mut x2: R<1>) -> R<1> {
    let a0: bool = (x1.wrapping_add(20usize) as *const bool).read_unaligned();
    let a1: u32 = (x1.wrapping_add(12usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(8usize) as *const u32).read_unaligned();
    let a3: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
    let a4: u32 = (x1 as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let [mut x5, mut x6] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	if a0 {
		res = x2;
		return res;
	}
	let t0 = splat(a1.wrapping_sub(a2));
	let t1: R<1> = R([vcltq_u32(x2[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(a2);
		let t4: R<1> = R([vaddq_u32(t3[0], x2[0])]);
		res = R([vbslq_u32(t2[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t5 = splat(a1.wrapping_sub(a2));
		x2 = R([vsubq_u32(x2[0], t5[0])]);
		x3 = a3;
		let mut t6 = live;
		loop {
			let mut t7: bool = x3 != a4;
			if t7 {
				t7 = x3 != 4294967295u32;
			}
			let t8 = splat(if t7 { u32::MAX } else { 0 });
			t6 = R([vandq_u32(t6[0], t8[0])]);
			if !any(&t6) { break; }
			let t9 = iccf92246b536d40a(l, lid0, t6, arg0, x3);
			let t10: R<1>;
			let t11 = bits(&t6);
			if t11.count_ones() <= 2 {
				let mut t12 = [0u32; 16];
				let mut t13 = t11;
				while t13 != 0 {
					let j = t13.trailing_zeros() as usize;
					t13 &= t13 - 1;
					let t14 = ib1c631c7e82f2595(l, lid0, splat(u32::MAX), t9.as_ptr());
					t12[j] = t14;
				}
				t10 = core::mem::transmute::<[u32; 16], R<1>>(t12);
			} else {
				let t15 = ib1c631c7e82f2595(l, lid0, t6, t9.as_ptr());
				t10 = splat(t15);
			}
			x5 = t10;
			let t16: R<1> = R([vcltq_u32(x2[0], x5[0])]);
			let t17: R<1> = R([vandq_u32(t6[0], t16[0])]);
			if any(&t17) {
				let t18 = splat64(arg0 as usize as u64);
				x6 = i2759d94fda253cd0(l, lid0, t17, t18, t9.as_ptr(), x2);
				let t19 = splat(a2);
				let t20: R<1> = R([vcltq_u32(x6[0], t19[0])]);
				let mut t21 = Z1;
				let t22: R<1> = R([vandq_u32(t17[0], t20[0])]);
				let t23: R<1> = R([vbicq_u32(t17[0], t20[0])]);
				{
					t21 = R([vbslq_u32(t22[0], x6[0], t21[0])]);
				}
				{
					let t24 = splat(4294967295u32);
					t21 = R([vbslq_u32(t23[0], t24[0], t21[0])]);
				}
				res = R([vbslq_u32(t17[0], t21[0], res[0])]);
				live = R([vbicq_u32(live[0], t17[0])]);
			}
			let t25: R<1> = R([vandq_u32(t6[0], live[0])]);
			if any(&t25) {
				x2 = R([vsubq_u32(x2[0], x5[0])]);
				x3 = (t9.as_ptr().wrapping_add(52usize) as *const u32).read_unaligned();
			}
			let t26: R<1> = R([vandq_u32(t6[0], live[0])]);
			t6 = R([vandq_u32(t6[0], live[0])]);
		}
		if any(&live) {
			let t27 = splat(4294967295u32);
			res = R([vbslq_u32(live[0], t27[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `wv_held_before`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ib14e86a559684e40(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: R<1>, x4: R<1>, x5: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat64(x1 as usize as u64);
	let t1 = i5fc9e3d704c246fd(l, lid0, live, t0, x5, 2u32);
	res = id718a04df9e50f90(l, lid0, live, arg0, x2, x3, x4, t1);
	return res;
}


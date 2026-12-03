//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wave_head_write_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3311aba5fdc91a6e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x38 = [[0u8; 128]; 8];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: *const u8 = core::ptr::null();
	let mut x14: *const u8 = core::ptr::null();
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x25: u32 = 0;
	let mut x31: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x42: u32 = 0;
	let [mut x17, mut x20, mut x21, mut x22, mut x23, mut x24, mut x26, mut x27, mut x32, mut x36, mut x37, mut x40, mut x43] = [Z1; 13];
	let [mut x28, mut x29, mut x30, mut x33, mut x39, mut x41] = [Z2; 6];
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
		let t11 = splat64(x15 as usize as u64);
		let t12 = splat(3u32);
		let t13 = i5eb6b67aede8ef98(l, lid0, live, t11, t0, t12);
		let t14 = ix_on(live, t13);
		x17 = ld_u32(x15 as *const u8, t14, 1);
		let t15: R<1> = R([vshlq_u32(x17[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
		let t16 = splat(6u32);
		let t17: R<1> = R([vcneq_u32(t15[0], t16[0])]);
		let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
		{
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		if any(&live) {
			x18 = (arg2 as *const u32).read_unaligned();
			x19 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
			x20 = iaab80d2482503645(l, lid0, live, x11, x14, x15, t0, x18);
			x21 = i59f27088b8cc8d38(l, lid0, live, x11, x14, x15, t0, x18, x19);
			let t19 = ic1ed42fd1b467e8a(l, lid0, live, x21);
			let t20: R<1> = R([vmvnq_u32(t19[0])]);
			let t21: R<1> = R([vandq_u32(live[0], t20[0])]);
			{
				live = R([vbicq_u32(live[0], t21[0])]);
			}
			if any(&live) {
				let t22 = splat64(x15 as usize as u64);
				let t23 = Z1;
				let t24 = i5eb6b67aede8ef98(l, lid0, live, t22, t0, t23);
				let t25 = ix_on(live, t24);
				let t26 = ld_u32(x15 as *const u8, t25, 1);
				let t27 = splat64(x11 as usize as u64);
				let t28 = splat(x18);
				x22 = if5c1a8d9aa4812fb(l, lid0, live, t27, t26, t28);
				let t29 = splat(268435455u32);
				x23 = R([vandq_u32(x17[0], t29[0])]);
				let t30 = splat64(x11 as usize as u64);
				x24 = i6b371e870e33c626(l, lid0, live, t30, x22);
				let t31 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t32 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t33 = i556270d6317fc0ac(l, lid0, live, arg1, t31, t32, 5u32, x19, 2u32);
				let t34 = splat(x19.wrapping_mul(8u32));
				let t35: R<1> = R([vaddq_u32(t34[0], x21[0])]);
				let t36 = splat64(x14 as usize as u64);
				x26 = i34384edc517d1117(l, lid0, live, t36, t35);
				let t37 = i1dfa2587f22159a6(l, lid0, live, x11, x14, x15, t0, x18);
				let t38 = splat(4294967295u32);
				let t39: R<1> = R([vcneq_u32(t37[0], t38[0])]);
				let t40: R<1> = R([vandq_u32(live[0], t39[0])]);
				if any(&t40) {
					x27 = i91f9786cf36e6e43(l, lid0, t40, arg0, x11, x12, x13, x14, t33.as_ptr(), x15, x16, x10, x18, x19);
					let t41: R<1> = R([vceqq_u32(x27[0], t38[0])]);
					let t42: R<1> = R([vandq_u32(t40[0], t41[0])]);
					{
						live = R([vbicq_u32(live[0], t42[0])]);
					}
					let t43: R<1> = R([vandq_u32(t40[0], live[0])]);
					if any(&t43) {
						let t44 = splat(4u32);
						let t45: R<1> = R([vmulq_u32(t44[0], x27[0])]);
						let t46 = splat(2u32);
						let t47: R<1> = R([vaddq_u32(t45[0], t46[0])]);
						let t48: R<1> = R([vmulq_u32(t44[0], t47[0])]);
						let t49 = splat(384u32);
						let t50: R<1> = R([vaddq_u32(t49[0], t48[0])]);
						let t51 = ix_on(t43, t50);
						let t52 = ld_u32(x16 as *const u8, t51, 1);
						x28 = cat_w(lo(t52), Z1);
						let t53: R<1> = R([vmulq_u32(t44[0], x27[0])]);
						let t54 = splat(1u32);
						let t55: R<1> = R([vaddq_u32(t53[0], t54[0])]);
						let t56: R<1> = R([vmulq_u32(t44[0], t55[0])]);
						let t57: R<1> = R([vaddq_u32(t49[0], t56[0])]);
						let t58 = ix_on(t43, t57);
						let t59 = ld_u32(x16 as *const u8, t58, 1);
						let t60 = sx64(t59);
						x29 = x28 + t60;
						let t61: R<1> = R([vcneq_u32(x23[0], t29[0])]);
						let t62 = splat(268435454u32);
						let t63: R<1> = R([vcneq_u32(x23[0], t62[0])]);
						let t64: R<1> = R([vandq_u32(t61[0], t63[0])]);
						let t65: R<1> = R([vandq_u32(t43[0], t64[0])]);
						if any(&t65) {
							let t66 = splat(5u32);
							let t67: R<1> = R([vaddq_u32(t66[0], x21[0])]);
							let t68 = ix_on(t65, t67);
							let t69 = arg1 as *const u32;
							let mut t70 = Z1;
							let t71 = words1(t68);
							t70 = ldj_u32(|j| t69.add(t71[j] as usize) as *const u8);
							let t72: R<2>;
							let t73 = bits(&t65);
							if t73.count_ones() <= 2 {
								let t74 = core::mem::transmute::<R<1>, [u32; 8]>(t70);
								let mut t75 = [0u32; 16];
								let mut t76 = t73;
								while t76 != 0 {
									let j = t76.trailing_zeros() as usize;
									t76 &= t76 - 1;
									let t77 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t74[j]);
									let t78: u64 = t77 as usize as u64;
									t75[j] = t78 as u32;
									t75[8 + j] = (t78 >> 32) as u32;
								}
								t72 = core::mem::transmute::<[u32; 16], R<2>>(t75);
							} else {
								let t79 = splat64(arg0 as usize as u64);
								t72 = i46ba30499d95dd4a(l, lid0, t65, t79, t70);
							}
							x30 = t72;
							let t80 = addrs_w(x30, t65);
							x31 = 0u32;
							let mut t81 = t65;
							loop {
								let t82 = splat(x31);
								let t83: R<1> = R([vcltq_u32(t82[0], x24[0])]);
								t81 = R([vandq_u32(t81[0], t83[0])]);
								if !any(&t81) { break; }
								let t84 = i35c908f18606f176(l, lid0, t81, arg0, x11, x12, x13, x14, t33.as_ptr(), x15, t0, x22, x31);
								let t85 = bits(&t81);
								if t85.count_ones() <= 2 {
									let t86 = core::mem::transmute::<R<2>, [u32; 16]>(x30);
									let t87 = core::mem::transmute::<R<1>, [u32; 8]>(x23);
									let t88 = core::mem::transmute::<R<2>, [u32; 16]>(t84);
									let mut t89 = t85;
									while t89 != 0 {
										let j = t89.trailing_zeros() as usize;
										t89 &= t89 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t86[8 + j] as u64) << 32 | t86[j] as u64) as usize as *const u8, t87[j], x31, ((t88[8 + j] as u64) << 32 | t88[j] as u64) as i64);
									}
								} else {
									let t90 = splat(x31);
									ieada0311f9031904(l, lid0, t81, x30, x23, t90, t84);
								}
								let t91: R<1> = R([vandq_u32(t81[0], live[0])]);
								let t92 = x31;
								x31 = x31.wrapping_add(1u32);
							}
							let t93: R<1> = R([vandq_u32(t65[0], x26[0])]);
							if any(&t93) {
								let t94 = i1d33e4773952f759(l, lid0, t93, arg0, x11, x14, t33.as_ptr(), x15, x10);
								let t95 = bits(&t93);
								if t95.count_ones() <= 2 {
									let t96 = core::mem::transmute::<R<2>, [u32; 16]>(x30);
									let t97 = core::mem::transmute::<R<1>, [u32; 8]>(x23);
									let t98 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
									let t99 = core::mem::transmute::<R<2>, [u32; 16]>(t94);
									let mut t100 = t95;
									while t100 != 0 {
										let j = t100.trailing_zeros() as usize;
										t100 &= t100 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t96[8 + j] as u64) << 32 | t96[j] as u64) as usize as *const u8, t97[j], t98[j], ((t99[8 + j] as u64) << 32 | t99[j] as u64) as i64);
									}
								} else {
									ieada0311f9031904(l, lid0, t93, x30, x23, x24, t94);
								}
							}
							let t101 = eq64(x28, splat64(0i64 as u64));
							let mut t102 = Z1;
							let t103: R<1> = R([vandq_u32(t65[0], t101[0])]);
							let t104: R<1> = R([vbicq_u32(t65[0], t101[0])]);
							{
								let t105 = splat(1i32 as u32);
								t102 = R([vbslq_u32(t103[0], t105[0], t102[0])]);
							}
							{
								let t106 = splat((-1i32) as u32);
								t102 = R([vbslq_u32(t104[0], t106[0], t102[0])]);
							}
							iaee5656c67a2d849(l, lid0, t65, x30, x23, t102);
						}
						let t107: R<1> = R([vmulq_u32(t44[0], x27[0])]);
						let t108: R<1> = R([vaddq_u32(t107[0], t12[0])]);
						let t109: R<1> = R([vmulq_u32(t44[0], t108[0])]);
						let t110: R<1> = R([vaddq_u32(t49[0], t109[0])]);
						let t111 = ix_on(t43, t110);
						x32 = ld_u32(x16 as *const u8, t111, 1);
						let t112 = eq64(x28, x29);
						let t113: R<1> = R([vceqq_u32(x32[0], t29[0])]);
						let t114: R<1> = R([vorrq_u32(t112[0], t113[0])]);
						let t115: R<1> = R([vandq_u32(t43[0], t114[0])]);
						{
							live = R([vbicq_u32(live[0], t115[0])]);
						}
						let t116: R<1> = R([vandq_u32(t43[0], live[0])]);
						if any(&t116) {
							let t117: R<1>;
							let t118 = bits(&t116);
							if t118.count_ones() <= 2 {
								let mut t119 = [0u32; 8];
								let mut t120 = t118;
								while t120 != 0 {
									let j = t120.trailing_zeros() as usize;
									t120 &= t120 - 1;
									let t121 = i40475e6f4363a50f(l, lid0, splat(u32::MAX), x11, x14, x15, x10.wrapping_add(j as u32), x18);
									t119[j] = vgetq_lane_u32::<0>(t121[0]);
								}
								t117 = core::mem::transmute::<[u32; 8], R<1>>(t119);
							} else {
								t117 = if32fd5c7eb1b1666(l, lid0, t116, x11, x14, x15, x10, x18);
							}
							let t122 = splat(5u32);
							let t123: R<1> = R([vaddq_u32(t122[0], t117[0])]);
							let t124 = ix_on(t116, t123);
							let t125 = arg1 as *const u32;
							let mut t126 = Z1;
							let t127 = words1(t124);
							t126 = ldj_u32(|j| t125.add(t127[j] as usize) as *const u8);
							let t128: R<2>;
							let t129 = bits(&t116);
							if t129.count_ones() <= 2 {
								let t130 = core::mem::transmute::<R<1>, [u32; 8]>(t126);
								let mut t131 = [0u32; 16];
								let mut t132 = t129;
								while t132 != 0 {
									let j = t132.trailing_zeros() as usize;
									t132 &= t132 - 1;
									let t133 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t130[j]);
									let t134: u64 = t133 as usize as u64;
									t131[j] = t134 as u32;
									t131[8 + j] = (t134 >> 32) as u32;
								}
								t128 = core::mem::transmute::<[u32; 16], R<2>>(t131);
							} else {
								let t135 = splat64(arg0 as usize as u64);
								t128 = i46ba30499d95dd4a(l, lid0, t116, t135, t126);
							}
							x33 = t128;
							let t136 = addrs_w(x33, t116);
							let t137 = lt64s(splat64(0i64 as u64), x28);
							let t138: R<1> = R([vandq_u32(t116[0], t137[0])]);
							if any(&t138) {
								x34 = 0u32;
								let mut t139 = t138;
								loop {
									let t140 = splat(x34);
									let t141: R<1> = R([vcltq_u32(t140[0], x24[0])]);
									t139 = R([vandq_u32(t139[0], t141[0])]);
									if !any(&t139) { break; }
									let t142 = i35c908f18606f176(l, lid0, t139, arg0, x11, x12, x13, x14, t33.as_ptr(), x15, t0, x22, x34);
									let t143 = bits(&t139);
									if t143.count_ones() <= 2 {
										let t144 = core::mem::transmute::<R<2>, [u32; 16]>(x33);
										let t145 = core::mem::transmute::<R<1>, [u32; 8]>(x32);
										let t146 = core::mem::transmute::<R<2>, [u32; 16]>(t142);
										let mut t147 = t143;
										while t147 != 0 {
											let j = t147.trailing_zeros() as usize;
											t147 &= t147 - 1;
											ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t144[8 + j] as u64) << 32 | t144[j] as u64) as usize as *const u8, t145[j], x34, ((t146[8 + j] as u64) << 32 | t146[j] as u64) as i64);
										}
									} else {
										let t148 = splat(x34);
										ieada0311f9031904(l, lid0, t139, x33, x32, t148, t142);
									}
									let t149: R<1> = R([vandq_u32(t139[0], live[0])]);
									let t150 = x34;
									x34 = x34.wrapping_add(1u32);
								}
								let t151 = bits(&t138);
								if t151.count_ones() <= 2 {
									let t152 = core::mem::transmute::<R<2>, [u32; 16]>(x33);
									let t153 = core::mem::transmute::<R<1>, [u32; 8]>(x32);
									let t154 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
									let t155 = core::mem::transmute::<R<2>, [u32; 16]>(x28);
									let mut t156 = t151;
									while t156 != 0 {
										let j = t156.trailing_zeros() as usize;
										t156 &= t156 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t152[8 + j] as u64) << 32 | t152[j] as u64) as usize as *const u8, t153[j], t154[j], ((t155[8 + j] as u64) << 32 | t155[j] as u64) as i64);
									}
								} else {
									ieada0311f9031904(l, lid0, t138, x33, x32, x24, x28);
								}
								let t157 = splat((-1i32) as u32);
								iaee5656c67a2d849(l, lid0, t138, x33, x32, t157);
								let t158 = x32;
								x32 = R([vsubq_u32(x32[0], t138[0])]);
							}
							let t159 = lt64s(splat64(0i64 as u64), x29);
							let t160: R<1> = R([vandq_u32(t116[0], t159[0])]);
							if any(&t160) {
								x35 = 0u32;
								let mut t161 = t160;
								loop {
									let t162 = splat(x35);
									let t163: R<1> = R([vcltq_u32(t162[0], x24[0])]);
									t161 = R([vandq_u32(t161[0], t163[0])]);
									if !any(&t161) { break; }
									let t164 = i35c908f18606f176(l, lid0, t161, arg0, x11, x12, x13, x14, t33.as_ptr(), x15, t0, x22, x35);
									let t165 = bits(&t161);
									if t165.count_ones() <= 2 {
										let t166 = core::mem::transmute::<R<2>, [u32; 16]>(x33);
										let t167 = core::mem::transmute::<R<1>, [u32; 8]>(x32);
										let t168 = core::mem::transmute::<R<2>, [u32; 16]>(t164);
										let mut t169 = t165;
										while t169 != 0 {
											let j = t169.trailing_zeros() as usize;
											t169 &= t169 - 1;
											ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t166[8 + j] as u64) << 32 | t166[j] as u64) as usize as *const u8, t167[j], x35, ((t168[8 + j] as u64) << 32 | t168[j] as u64) as i64);
										}
									} else {
										let t170 = splat(x35);
										ieada0311f9031904(l, lid0, t161, x33, x32, t170, t164);
									}
									let t171: R<1> = R([vandq_u32(t161[0], live[0])]);
									let t172 = x35;
									x35 = x35.wrapping_add(1u32);
								}
								let t173 = bits(&t160);
								if t173.count_ones() <= 2 {
									let t174 = core::mem::transmute::<R<2>, [u32; 16]>(x33);
									let t175 = core::mem::transmute::<R<1>, [u32; 8]>(x32);
									let t176 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
									let t177 = core::mem::transmute::<R<2>, [u32; 16]>(x29);
									let mut t178 = t173;
									while t178 != 0 {
										let j = t178.trailing_zeros() as usize;
										t178 &= t178 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t174[8 + j] as u64) << 32 | t174[j] as u64) as usize as *const u8, t175[j], t176[j], ((t177[8 + j] as u64) << 32 | t177[j] as u64) as i64);
									}
								} else {
									ieada0311f9031904(l, lid0, t160, x33, x32, x24, x29);
								}
								let t179 = splat(1i32 as u32);
								iaee5656c67a2d849(l, lid0, t160, x33, x32, t179);
							}
							live = R([vbicq_u32(live[0], t116[0])]);
						}
					}
				}
				if any(&live) {
					let t180: R<1> = R([vceqq_u32(x23[0], t29[0])]);
					let t181: R<1> = R([vandq_u32(live[0], t180[0])]);
					{
						live = R([vbicq_u32(live[0], t181[0])]);
					}
					if any(&live) {
						let t182 = splat64(x15 as usize as u64);
						let t183 = splat(2u32);
						let t184 = i5eb6b67aede8ef98(l, lid0, live, t182, t0, t183);
						let t185 = ix_on(live, t184);
						x36 = ld_u32(x15 as *const u8, t185, 1);
						let t186 = splat(if (t33.as_ptr().wrapping_add(32usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
						x37 = R([vandq_u32(x26[0], t186[0])]);
						let t187: R<1> = R([vandq_u32(live[0], x37[0])]);
						if any(&t187) {
							let t188 = id0cf6158a7a94c26(l, lid0, t187, arg0, x11, x12, x13, x14, t33.as_ptr(), x15, t0, x22, x38.as_mut_ptr() as *const u8, 0u32);
						}
						let t189 = splat(0i32 as u32);
						let t190: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x36[0]), vreinterpretq_s32_u32(t189[0]))]);
						let t191: R<1> = R([vandq_u32(live[0], t190[0])]);
						if any(&t191) {
							let t192: R<2>;
							let t193 = bits(&t191);
							if t193.count_ones() <= 2 {
								let mut t194 = [0u32; 16];
								let mut t195 = t193;
								while t195 != 0 {
									let j = t195.trailing_zeros() as usize;
									t195 &= t195 - 1;
									let t196 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									let t197: u64 = t196 as usize as u64;
									t194[j] = t197 as u32;
									t194[8 + j] = (t197 >> 32) as u32;
								}
								t192 = core::mem::transmute::<[u32; 16], R<2>>(t194);
							} else {
								let t198 = i23fa898e87babca6(l, lid0, t191, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
								t192 = splat64(t198 as usize as u64);
							}
							x39 = t192;
							let t199 = addrs_w(x39, t191);
							x40 = i70535653fefbe721(l, lid0, t191, arg0, x11, x12, x13, x14, t33.as_ptr(), x15, x10, x22, x20);
							let t200 = splat(8u32);
							let t201: R<1> = R([vmulq_u32(t200[0], x23[0])]);
							let t202: R<1> = R([vaddq_u32(t201[0], t23[0])]);
							let t203 = splat(4u32);
							let t204: R<1> = R([vmulq_u32(t203[0], t202[0])]);
							let t205 = splat(448u32);
							let t206: R<1> = R([vaddq_u32(t205[0], t204[0])]);
							let t207: R<1> = R([t206[0]]);
							let t208 = x39 + cat_w(t207, Z1);
							sta_u32(t208, t191, x20);
							let t209: R<1> = R([vmulq_u32(t200[0], x23[0])]);
							let t210 = splat(1u32);
							let t211: R<1> = R([vaddq_u32(t209[0], t210[0])]);
							let t212: R<1> = R([vmulq_u32(t203[0], t211[0])]);
							let t213: R<1> = R([vaddq_u32(t205[0], t212[0])]);
							let t214: R<1> = R([t213[0]]);
							let t215 = x39 + cat_w(t214, Z1);
							sta_u32(t215, t191, x40);
							let t216: R<1> = R([vmulq_u32(t200[0], x23[0])]);
							let t217: R<1> = R([vaddq_u32(t216[0], t183[0])]);
							let t218: R<1> = R([vmulq_u32(t203[0], t217[0])]);
							let t219: R<1> = R([vaddq_u32(t205[0], t218[0])]);
							let t220: R<1> = R([t219[0]]);
							let t221 = x39 + cat_w(t220, Z1);
							sta_u32(t221, t191, t23);
							let t222: R<1> = R([vmulq_u32(t200[0], x23[0])]);
							let t223: R<1> = R([vaddq_u32(t222[0], t12[0])]);
							let t224: R<1> = R([vmulq_u32(t203[0], t223[0])]);
							let t225: R<1> = R([vaddq_u32(t205[0], t224[0])]);
							let t226: R<1> = R([t225[0]]);
							let t227 = x39 + cat_w(t226, Z1);
							sta_u32(t227, t191, t29);
							let mut t228 = Z1;
							let t229: R<1> = R([vandq_u32(t191[0], x37[0])]);
							let t230: R<1> = R([vbicq_u32(t191[0], x37[0])]);
							if any(&t229) {
								let t231: R<1>;
								let t232 = bits(&t229);
								if t232.count_ones() <= 2 {
									let t233 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
									let mut t234 = [0u32; 8];
									let mut t235 = t232;
									while t235 != 0 {
										let j = t235.trailing_zeros() as usize;
										t235 &= t235 - 1;
										let t236 = i096e30986a79374c(l, lid0, splat(u32::MAX), x14, t233[j], 2u32);
										t234[j] = t236;
									}
									t231 = core::mem::transmute::<[u32; 8], R<1>>(t234);
								} else {
									let t237 = splat64(x14 as usize as u64);
									t231 = i5fc9e3d704c246fd(l, lid0, t229, t237, x20, 2u32);
								}
								let t238: R<1>;
								let t239 = bits(&t229);
								if t239.count_ones() <= 2 {
									let t240 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
									let mut t241 = [0u32; 8];
									let mut t242 = t239;
									while t242 != 0 {
										let j = t242.trailing_zeros() as usize;
										t242 &= t242 - 1;
										let t243 = i096e30986a79374c(l, lid0, splat(u32::MAX), x14, t240[j], 1u32);
										t241[j] = t243;
									}
									t238 = core::mem::transmute::<[u32; 8], R<1>>(t241);
								} else {
									let t244 = splat64(x14 as usize as u64);
									t238 = i5fc9e3d704c246fd(l, lid0, t229, t244, x20, 1u32);
								}
								let t245: R<1> = R([vsubq_u32(t238[0], t210[0])]);
								let t246 = splat64(arg0 as usize as u64);
								let t247 = i726eb9c947aab882(l, lid0, t229, t246, t231, x40, t245);
								let t248: R<1> = R([t247[0]]);
								t228 = R([vbslq_u32(t229[0], t248[0], t228[0])]);
							}
							{
								t228 = R([vbslq_u32(t230[0], t23[0], t228[0])]);
							}
							let t249: R<1> = R([vmulq_u32(t200[0], x23[0])]);
							let t250: R<1> = R([vaddq_u32(t249[0], t203[0])]);
							let t251: R<1> = R([vmulq_u32(t203[0], t250[0])]);
							let t252: R<1> = R([vaddq_u32(t205[0], t251[0])]);
							let t253: R<1> = R([t252[0]]);
							let t254 = x39 + cat_w(t253, Z1);
							sta_u32(t254, t191, t228);
							let mut t255 = Z1;
							let t256: R<1> = R([vandq_u32(t191[0], x37[0])]);
							let t257: R<1> = R([vbicq_u32(t191[0], x37[0])]);
							{
								t255 = R([vbslq_u32(t256[0], t210[0], t255[0])]);
							}
							{
								t255 = R([vbslq_u32(t257[0], t23[0], t255[0])]);
							}
							let t258: R<1> = R([vmulq_u32(t200[0], x23[0])]);
							let t259 = splat(5u32);
							let t260: R<1> = R([vaddq_u32(t258[0], t259[0])]);
							let t261: R<1> = R([vmulq_u32(t203[0], t260[0])]);
							let t262: R<1> = R([vaddq_u32(t205[0], t261[0])]);
							let t263: R<1> = R([t262[0]]);
							let t264 = x39 + cat_w(t263, Z1);
							sta_u32(t264, t191, t255);
							let t265: R<1> = R([vmulq_u32(t200[0], x23[0])]);
							let t266: R<1> = R([vaddq_u32(t265[0], t16[0])]);
							let t267: R<1> = R([vmulq_u32(t203[0], t266[0])]);
							let t268: R<1> = R([vaddq_u32(t205[0], t267[0])]);
							let t269: R<1> = R([t268[0]]);
							let t270 = x39 + cat_w(t269, Z1);
							sta_u32(t270, t191, t23);
							let t271: R<1> = R([vmulq_u32(t200[0], x23[0])]);
							let t272 = splat(7u32);
							let t273: R<1> = R([vaddq_u32(t271[0], t272[0])]);
							let t274: R<1> = R([vmulq_u32(t203[0], t273[0])]);
							let t275: R<1> = R([vaddq_u32(t205[0], t274[0])]);
							let t276: R<1> = R([t275[0]]);
							let t277 = x39 + cat_w(t276, Z1);
							sta_u32(t277, t191, t23);
							let t278: R<1> = R([vandq_u32(t191[0], x37[0])]);
							if any(&t278) {
								let t279: R<2>;
								let t280 = bits(&t278);
								if t280.count_ones() <= 2 {
									let mut t281 = [0u32; 16];
									let mut t282 = t280;
									while t282 != 0 {
										let j = t282.trailing_zeros() as usize;
										t282 &= t282 - 1;
										let t283 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
										let t284: u64 = t283 as usize as u64;
										t281[j] = t284 as u32;
										t281[8 + j] = (t284 >> 32) as u32;
									}
									t279 = core::mem::transmute::<[u32; 16], R<2>>(t281);
								} else {
									let t285 = i23fa898e87babca6(l, lid0, t278, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									t279 = splat64(t285 as usize as u64);
								}
								let t286: R<1> = R([vshlq_u32(x21[0], vdupq_n_s32((28u32 & 31) as i32))]);
								let t287 = splat(2147483648u32);
								let t288: R<1> = R([vorrq_u32(t287[0], t286[0])]);
								let t289: R<1> = R([vaddq_u32(x23[0], t210[0])]);
								let t290: R<1> = R([vorrq_u32(t288[0], t289[0])]);
								let t291 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								icb5f91e501162952(l, lid0, t278, arg0, x14, t33.as_ptr(), t279, x21, x38.as_mut_ptr() as *const u8, 0u32, x24, t291, t290);
							}
							live = R([vbicq_u32(live[0], t191[0])]);
						}
						if any(&live) {
							let t292 = splat(5u32);
							let t293: R<1> = R([vaddq_u32(t292[0], x21[0])]);
							let t294 = ix_on(live, t293);
							let t295 = arg1 as *const u32;
							let mut t296 = Z1;
							let t297 = words1(t294);
							t296 = ldj_u32(|j| t295.add(t297[j] as usize) as *const u8);
							let t298 = splat64(arg0 as usize as u64);
							x41 = i46ba30499d95dd4a(l, lid0, live, t298, t296);
							let t299 = addrs_w(x41, live);
							x42 = 0u32;
							let mut t300 = live;
							loop {
								let t301 = splat(x42);
								let t302: R<1> = R([vcltq_u32(t301[0], x24[0])]);
								t300 = R([vandq_u32(t300[0], t302[0])]);
								if !any(&t300) { break; }
								let t303 = i35c908f18606f176(l, lid0, t300, arg0, x11, x12, x13, x14, t33.as_ptr(), x15, t0, x22, x42);
								let t304 = bits(&t300);
								if t304.count_ones() <= 2 {
									let t305 = core::mem::transmute::<R<2>, [u32; 16]>(x41);
									let t306 = core::mem::transmute::<R<1>, [u32; 8]>(x23);
									let t307 = core::mem::transmute::<R<2>, [u32; 16]>(t303);
									let mut t308 = t304;
									while t308 != 0 {
										let j = t308.trailing_zeros() as usize;
										t308 &= t308 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t305[8 + j] as u64) << 32 | t305[j] as u64) as usize as *const u8, t306[j], x42, ((t307[8 + j] as u64) << 32 | t307[j] as u64) as i64);
									}
								} else {
									let t309 = splat(x42);
									ieada0311f9031904(l, lid0, t300, x41, x23, t309, t303);
								}
								let t310: R<1> = R([vandq_u32(t300[0], live[0])]);
								let t311 = x42;
								x42 = x42.wrapping_add(1u32);
							}
							let mut t312 = Z1;
							let t313: R<1> = R([vandq_u32(live[0], x26[0])]);
							let t314: R<1> = R([vbicq_u32(live[0], x26[0])]);
							if any(&t313) {
								let t315: R<1>;
								let t316 = bits(&t313);
								if t316.count_ones() <= 2 {
									let mut t317 = [0u32; 8];
									let mut t318 = t316;
									while t318 != 0 {
										let j = t318.trailing_zeros() as usize;
										t318 &= t318 - 1;
										let t319 = i50321490c9300ff2(l, lid0, splat(u32::MAX), x11, x14, x15, x10.wrapping_add(j as u32), x18, x19);
										t317[j] = vgetq_lane_u32::<0>(t319[0]);
									}
									t315 = core::mem::transmute::<[u32; 8], R<1>>(t317);
								} else {
									t315 = i3c9670dfa41a49a7(l, lid0, t313, x11, x14, x15, t0, x18, x19);
								}
								let t320 = iae9fae3f8e8f29d6(l, lid0, t313, arg0, x11, x12, x13, x14, t33.as_ptr(), x15, x16, t0, x22, t315, x18, x19);
								t312 = R([vbslq_u32(t313[0], t320[0], t312[0])]);
							}
							{
								t312 = R([vbslq_u32(t314[0], t38[0], t312[0])]);
							}
							x43 = t312;
							let t321: R<1> = R([vandq_u32(live[0], x26[0])]);
							if any(&t321) {
								let t322 = splat(4u32);
								let t323: R<1> = R([vmulq_u32(t322[0], x43[0])]);
								let t324: R<1> = R([vaddq_u32(t323[0], t183[0])]);
								let t325: R<1> = R([vmulq_u32(t322[0], t324[0])]);
								let t326 = splat(384u32);
								let t327: R<1> = R([vaddq_u32(t326[0], t325[0])]);
								let t328 = ix_on(t321, t327);
								let t329 = ld_u32(x16 as *const u8, t328, 1);
								let t330: R<1> = R([vsubq_u32(t38[0], t329[0])]);
								let t331 = bits(&t321);
								if t331.count_ones() <= 2 {
									let t332 = core::mem::transmute::<R<2>, [u32; 16]>(x41);
									let t333 = core::mem::transmute::<R<1>, [u32; 8]>(x23);
									let t334 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
									let t335 = core::mem::transmute::<R<1>, [u32; 8]>(t330);
									let mut t336 = t331;
									while t336 != 0 {
										let j = t336.trailing_zeros() as usize;
										t336 &= t336 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t332[8 + j] as u64) << 32 | t332[j] as u64) as usize as *const u8, t333[j], t334[j], ((t335[j] as usize).wrapping_mul(1) as u64) as i64);
									}
								} else {
									let t337 = cat_w(lo(t330), Z1);
									ieada0311f9031904(l, lid0, t321, x41, x23, x24, t337);
								}
							}
							iaee5656c67a2d849(l, lid0, live, x41, x23, x36);
							let t338: R<1> = R([vandq_u32(live[0], x37[0])]);
							if any(&t338) {
								let t339: R<2>;
								let t340 = bits(&t338);
								if t340.count_ones() <= 2 {
									let mut t341 = [0u32; 16];
									let mut t342 = t340;
									while t342 != 0 {
										let j = t342.trailing_zeros() as usize;
										t342 &= t342 - 1;
										let t343 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
										let t344: u64 = t343 as usize as u64;
										t341[j] = t344 as u32;
										t341[8 + j] = (t344 >> 32) as u32;
									}
									t339 = core::mem::transmute::<[u32; 16], R<2>>(t341);
								} else {
									let t345 = i23fa898e87babca6(l, lid0, t338, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									t339 = splat64(t345 as usize as u64);
								}
								let t346 = i70535653fefbe721(l, lid0, t338, arg0, x11, x12, x13, x14, t33.as_ptr(), x15, x10, x22, x20);
								let t347: R<1> = R([vcneq_u32(t346[0], t38[0])]);
								let t348: R<1> = R([vshlq_u32(x21[0], vdupq_n_s32((28u32 & 31) as i32))]);
								let t349 = splat(1u32);
								let t350: R<1> = R([vaddq_u32(x23[0], t349[0])]);
								let t351: R<1> = R([vorrq_u32(t348[0], t350[0])]);
								icb5f91e501162952(l, lid0, t338, arg0, x14, t33.as_ptr(), t339, x21, x38.as_mut_ptr() as *const u8, 0u32, x24, t347, t351);
							}
							let t352: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x36[0]), vreinterpretq_s32_u32(t189[0]))]);
							let t353: R<1> = R([vandq_u32(x37[0], t352[0])]);
							let t354: R<1> = R([vandq_u32(live[0], t353[0])]);
							{
								let t355: R<2>;
								let t356 = bits(&t354);
								if t356.count_ones() <= 2 {
									let mut t357 = [0u32; 16];
									let mut t358 = t356;
									while t358 != 0 {
										let j = t358.trailing_zeros() as usize;
										t358 &= t358 - 1;
										let t359 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
										let t360: u64 = t359 as usize as u64;
										t357[j] = t360 as u32;
										t357[8 + j] = (t360 >> 32) as u32;
									}
									t355 = core::mem::transmute::<[u32; 16], R<2>>(t357);
								} else {
									let t361 = i23fa898e87babca6(l, lid0, t354, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									t355 = splat64(t361 as usize as u64);
								}
								let t362: R<2>;
								let t363 = bits(&t354);
								if t363.count_ones() <= 2 {
									let mut t364 = [0u32; 16];
									let mut t365 = t363;
									while t365 != 0 {
										let j = t365.trailing_zeros() as usize;
										t365 &= t365 - 1;
										let t366 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
										let t367: u64 = t366 as usize as u64;
										t364[j] = t367 as u32;
										t364[8 + j] = (t367 >> 32) as u32;
									}
									t362 = core::mem::transmute::<[u32; 16], R<2>>(t364);
								} else {
									let t368 = i23fa898e87babca6(l, lid0, t354, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									t362 = splat64(t368 as usize as u64);
								}
								let t369 = t362 + splat64(360u64);
								let t370 = lda_u32(t369, t354);
								i48841945a05f40a5(l, lid0, t354, t355, t370, x21, x41, x23);
							}
						}
					}
				}
			}
		}
	}
}

/// `rr_string`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3353cb63d218ba0b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<2>) -> R<1> {
	let mut x4_16: bool = false;
	let mut x4_17: u8 = 0;
	let mut x4_18: u16 = 0;
	let mut x4_20: u32 = 0;
	let [mut x3_8, mut x4_8, mut x3_12, mut x4_12] = [Z1; 4];
	let [mut x3_0, mut x4_0] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i61ac4058412499c8(l, lid0, live, x0, x1);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x3_0 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t2, 24);
	let t3 = addrs_w(x3_0, live);
	let t4 = ix_on(live, t1);
	x3_8 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t4, 24);
	let t5 = ix_on(live, t1);
	x3_12 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(12) as *const u8, t5, 24);
	let t6 = i5d05aeab48c00782(l, lid0, live, x0, x1);
	let t7 = splat(46u32);
	let t8: R<1> = R([vcneq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([vsubq_u32(x3_12[0], x3_8[0])]);
	let t10 = splat(2u32);
	let t11: R<1> = R([vcltq_u32(t9[0], t10[0])]);
	let t12: R<1> = R([vorrq_u32(t8[0], t11[0])]);
	let t13: R<1> = R([x3_8[0]]);
	let t14 = x3_0 + cat_w(t13, Z1);
	let t15 = lda_u8(t14, live);
	let t16 = splat(34i32 as u32);
	let t17: R<1> = R([vcneq_u32(t15[0], t16[0])]);
	let t18: R<1> = R([vorrq_u32(t12[0], t17[0])]);
	let t19 = splat(1u32);
	let t20: R<1> = R([vsubq_u32(x3_12[0], t19[0])]);
	let t21: R<1> = R([t20[0]]);
	let t22 = x3_0 + cat_w(t21, Z1);
	let t23 = lda_u8(t22, live);
	let t24: R<1> = R([vcneq_u32(t23[0], t16[0])]);
	let t25: R<1> = R([vorrq_u32(t18[0], t24[0])]);
	let t26: R<1> = R([vandq_u32(live[0], t25[0])]);
	{
		let t27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t26[0], t27[0], res[0])]);
		live = R([vbicq_u32(live[0], t26[0])]);
	}
	if any(&live) {
		x4_0 = splat64((0usize as *const u8) as usize as u64);
		let t28 = addrs_w(x4_0, live);
		let t29 = Z1;
		x4_8 = t29;
		x4_12 = t29;
		x4_16 = false;
		x4_17 = 0u8;
		x4_18 = 0u16;
		x4_20 = 0u32;
		x4_0 = x3_0;
		let t30 = addrs_w(x4_0, live);
		x4_8 = R([vaddq_u32(x3_8[0], t19[0])]);
		x4_12 = R([vsubq_u32(x3_12[0], t19[0])]);
		x4_16 = 1i32 != 0;
		sta_u64(x2, live, x4_0);
		let t31 = x2 + splat64(8u64);
		sta_u32(t31, live, x4_8);
		let t32 = x2 + splat64(12u64);
		sta_u32(t32, live, x4_12);
		let t33 = x2 + splat64(16u64);
		let t34 = core::mem::transmute::<R<2>, [u32; 16]>(t33);
		let t35 = core::mem::transmute::<R<1>, [u32; 8]>(live);
		for j in 0..8 { if t35[j] != 0 { ((((t34[8 + j] as u64) << 32 | t34[j] as u64) as usize as *const u8) as *mut u8).write_unaligned(x4_16 as u8); } }
		let t36 = x2 + splat64(17u64);
		let t37 = splat(x4_17 as u32);
		sta_u8(t36, live, t37);
		let t38 = x2 + splat64(18u64);
		let t39 = splat(x4_18 as u32);
		sta_u16(t38, live, t39);
		let t40 = x2 + splat64(20u64);
		let t41 = splat(x4_20);
		sta_u32(t40, live, t41);
		let mut t42 = [[0u8; 24]; 8];
		let t43 = core::mem::transmute::<R<2>, [u32; 16]>(x4_0);
		let t44 = core::mem::transmute::<R<1>, [u32; 8]>(x4_8);
		let t45 = core::mem::transmute::<R<1>, [u32; 8]>(x4_12);
		for j in 0..8 { (t42[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t43[8 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8); (t42[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t44[j]); (t42[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t45[j]); (t42[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x4_16); (t42[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x4_17); (t42[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x4_18); (t42[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x4_20); }
		let t46: R<1>;
		let t47 = bits(&live);
		if t47.count_ones() <= 2 {
			let mut t48 = [0u32; 8];
			let mut t49 = t47;
			while t49 != 0 {
				let j = t49.trailing_zeros() as usize;
				t49 &= t49 - 1;
				let t50: *const u8 = ((t42.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t51 = i98c01bc4a4fca4f2(l, lid0, splat(u32::MAX), t50);
				t48[j] = vgetq_lane_u32::<0>(t51[0]);
			}
			t46 = core::mem::transmute::<[u32; 8], R<1>>(t48);
		} else {
			t46 = i302f6e1bb6f336e2(l, lid0, live, t42.as_ptr() as *const u8, 0u32);
		}
		res = R([vbslq_u32(live[0], t46[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `rel_end`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i33913ec16f0e851f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = ie713fe6cb41d6eb5(l, lid0, live, x0);
	let t1 = i59cdcb0c9f4abee9(l, lid0, live, x0, 0u32);
	res = t0.wrapping_add(t1);
	return res;
}

/// `own_alive`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i339977a5a530a9c8(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<1> {
	let mut x2 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t1, 80);
	let t3: R<1> = R([vceqzq_u32(t2[0])]);
	let t4: R<1> = R([vandq_u32(live[0], t3[0])]);
	{
		let t5 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t4[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t6, 80);
		x2 = R([vsubq_u32(x1[0], t7[0])]);
		let t8 = ix_on(live, t0);
		let t9 = ld_u64(x0b as *const u8, t8, 80);
		let t10: R<1>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 16]>(t9);
			let t13 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t14 = [0u32; 8];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i08907385b38ebd81(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, t13[j]);
				t14[j] = if t16 { u32::MAX } else { 0 };
			}
			t10 = core::mem::transmute::<[u32; 8], R<1>>(t14);
		} else {
			t10 = i2af5ae17bf97d19d(l, lid0, live, t9, x2);
		}
		let t17: R<1> = R([vandq_u32(live[0], t10[0])]);
		let mut t18: R<1> = t10;
		if any(&t17) {
			let t19 = ix_on(t17, t0);
			let t20 = ld_u64(x0b as *const u8, t19, 80);
			let t21: R<1>;
			let t22 = bits(&t17);
			if t22.count_ones() <= 2 {
				let t23 = core::mem::transmute::<R<2>, [u32; 16]>(t20);
				let t24 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t25 = [0u32; 8];
				let mut t26 = t22;
				while t26 != 0 {
					let j = t26.trailing_zeros() as usize;
					t26 &= t26 - 1;
					let t27 = ia71573b6ad53452b(l, lid0, splat(u32::MAX), ((t23[8 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8, t24[j]);
					t25[j] = t27 as u32;
				}
				t21 = core::mem::transmute::<[u32; 8], R<1>>(t25);
			} else {
				t21 = i04388703f7e34912(l, lid0, t17, t20, x2);
			}
			let t28 = splat(0i32 as u32);
			let t29: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(t21[0]), vreinterpretq_s32_u32(t28[0]))]);
			t18 = R([vbslq_u32(t17[0], t29[0], t18[0])]);
		}
		res = R([vbslq_u32(live[0], t18[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `consolidate_segments_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i33a010b6328da7a7(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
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
		let t11 = i2e8a740feb0b898f(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t14, 40);
		let t16 = ia88c326129157283(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		ib5f6adfedac4650b(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x10);
	}
}

/// `wv_xfits`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i33a0162e60b0e6cc(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<1>, x4: R<1>) -> R<1> {
	let mut x5: u32 = 0;
	let mut x6 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x5 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x0i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 88);
		let t4: R<1>;
		let t5 = bits(&t0);
		if t5.count_ones() <= 2 {
			let t6 = core::mem::transmute::<R<2>, [u32; 16]>(t3);
			let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t8 = [0u32; 8];
			let mut t9 = t5;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8, t7[j]);
				t8[j] = t10;
			}
			t4 = core::mem::transmute::<[u32; 8], R<1>>(t8);
		} else {
			t4 = i6b371e870e33c626(l, lid0, t0, t3, x1);
		}
		let t11 = splat(x5);
		let t12: R<1> = R([vcltq_u32(t11[0], t4[0])]);
		t0 = R([vandq_u32(t0[0], t12[0])]);
		if !any(&t0) { break; }
		let t13: R<1>;
		let t14 = bits(&t0);
		if t14.count_ones() <= 2 {
			let t15 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t16 = [0u32; 8];
			let mut t17 = t14;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t15[j], x5);
				t16[j] = t18;
			}
			t13 = core::mem::transmute::<[u32; 8], R<1>>(t16);
		} else {
			let t19 = splat(x5);
			t13 = i76407ef7fb0397e1(l, lid0, t0, x1, t19);
		}
		x6 = t13;
		let t20 = ix_on(t0, t1);
		let t21 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t20, 88);
		let t22: R<1> = R([x6[0]]);
		let t23 = t21 + cat_w(t22, Z1);
		let t24 = lda_u32(t23, t0);
		let t25 = splat(3u32);
		let t26: R<1> = R([vceqq_u32(t24[0], t25[0])]);
		let t27: R<1> = R([vandq_u32(t0[0], t26[0])]);
		if any(&t27) {
			let t28 = ix_on(t27, t1);
			let t29 = ld_u64(x0b as *const u8, t28, 88);
			let t30 = ix_on(t27, t1);
			let t31 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t30, 88);
			let t32 = splat(x5);
			let t33 = icc9678a2b72a5c91(l, lid0, t27, t29, t31, x2, x3, x4, t32);
			let t34 = ix_on(t27, t1);
			let t35 = ld_u64(x0b as *const u8, t34, 88);
			let t36 = ix_on(t27, t1);
			let t37 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t36, 88);
			let t38 = ix_on(t27, t1);
			let t39 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t38, 88);
			let t40 = splat(4u32);
			let t41: R<1> = R([vaddq_u32(x6[0], t40[0])]);
			let t42: R<1> = R([t41[0]]);
			let t43 = t39 + cat_w(t42, Z1);
			let t44 = lda_u32(t43, t27);
			let t45: R<1> = R([vshlq_u32(t44[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
			let t46 = splat(255u32);
			let t47: R<1> = R([vandq_u32(t45[0], t46[0])]);
			let t48 = icc9678a2b72a5c91(l, lid0, t27, t35, t37, x2, x3, x4, t47);
			let t49 = ne64(t33, t48);
			let t50: R<1> = R([vandq_u32(t27[0], t49[0])]);
			{
				let t51 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t50[0], t51[0], res[0])]);
				live = R([vbicq_u32(live[0], t50[0])]);
			}
		}
		let t52: R<1> = R([vbicq_u32(t0[0], t26[0])]);
		if any(&t52) {
			let t53 = ix_on(t52, t1);
			let t54 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t53, 88);
			let t55: R<1>;
			let t56 = bits(&t52);
			if t56.count_ones() <= 2 {
				let t57 = core::mem::transmute::<R<2>, [u32; 16]>(t54);
				let t58 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut t59 = [0u32; 8];
				let mut t60 = t56;
				while t60 != 0 {
					let j = t60.trailing_zeros() as usize;
					t60 &= t60 - 1;
					let t61 = id042711a209e12bd(l, lid0, splat(u32::MAX), ((t57[8 + j] as u64) << 32 | t57[j] as u64) as usize as *const u8, t58[j]);
					t59[j] = if t61 { u32::MAX } else { 0 };
				}
				t55 = core::mem::transmute::<[u32; 8], R<1>>(t59);
			} else {
				t55 = i8923314ba697ade8(l, lid0, t52, t54, x6);
			}
			let t62: R<1> = R([vandq_u32(t52[0], t55[0])]);
			let mut t63: R<1> = t55;
			if any(&t62) {
				let t64 = ix_on(t62, t1);
				let t65 = ld_u64(x0b as *const u8, t64, 88);
				let t66 = ix_on(t62, t1);
				let t67 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t66, 88);
				let t68 = splat(x5);
				let t69 = icc9678a2b72a5c91(l, lid0, t62, t65, t67, x2, x3, x4, t68);
				let t70 = i9f39f1d89efebfe9(l, lid0, t62, x0b, x0i, x6);
				let t71 = ne64(t69, t70);
				t63 = R([vbslq_u32(t62[0], t71[0], t63[0])]);
			}
			let t72: R<1> = R([vandq_u32(t52[0], t63[0])]);
			{
				let t73 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t72[0], t73[0], res[0])]);
				live = R([vbicq_u32(live[0], t72[0])]);
			}
		}
		let t74: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t75 = x5;
		x5 = x5.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t76 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t76[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ch_name`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i33c18fc931fb820f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((320u32.wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned() as i64;
	return res;
}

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

/// `drop_parts_drop_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i33fdfc011d89e45a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					ifbd03ab25f4d2ce4(l, lid0, arg0);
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
							let t24 = ic7b9d6ba740827b6(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ic7b9d6ba740827b6(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wave_retract_header_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i340f1c9d7f3d6631(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					ifbd03ab25f4d2ce4(l, lid0, arg0);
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
							let t24 = iab5889ed5bddec01(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = iab5889ed5bddec01(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `house_probe_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i343f24698cd9a5cb(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: *const u8 = core::ptr::null();
	let mut x19: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x25: u32 = 0;
	let mut x26: u32 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x15_8: u32 = 0;
	let [mut x20, mut x24, mut x27, mut x29, mut x28_0, mut x28_4] = [Z1; 6];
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
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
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
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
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
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t10)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	x15_8 = (arg2.wrapping_add(8) as *const u32).read_unaligned();
	x16 = id6cb6480bc2e3961(l, lid0, splat(u32::MAX), arg1, arg0, arg2);
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x19 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), x16);
	let t15 = Z1;
	x20 = t15;
	x21 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), x18);
	x22 = x9;
	loop {
		let t16 = iota(x22);
		let t17 = splat(x19);
		let t18: R<1> = R([vcltq_u32(t16[0], t17[0])]);
		if !all(&t18) { break; }
		let t19 = idda14db96be546b4(l, lid0, splat(u32::MAX), arg0, x17, x18, x21, x15_8, x22);
		let mut t20 = Z1;
		let t21: R<1> = R([vmvnq_u32(t19[0])]);
		{
			let t22 = splat(1u32);
			t20 = R([vbslq_u32(t19[0], t22[0], t20[0])]);
		}
		{
			t20 = R([vbslq_u32(t21[0], t15[0], t20[0])]);
		}
		x20 = R([vaddq_u32(x20[0], t20[0])]);
		x22 = x22.wrapping_add(x10);
	}
	let mut t23 = live;
	loop {
		let t24 = iota(x22);
		let t25 = splat(x19);
		let t26: R<1> = R([vcltq_u32(t24[0], t25[0])]);
		t23 = R([vandq_u32(t23[0], t26[0])]);
		if !any(&t23) { break; }
		let t27 = idda14db96be546b4(l, lid0, t23, arg0, x17, x18, x21, x15_8, x22);
		let mut t28 = Z1;
		let t29: R<1> = R([vandq_u32(t23[0], t27[0])]);
		let t30: R<1> = R([vbicq_u32(t23[0], t27[0])]);
		{
			let t31 = splat(1u32);
			t28 = R([vbslq_u32(t29[0], t31[0], t28[0])]);
		}
		{
			t28 = R([vbslq_u32(t30[0], t15[0], t28[0])]);
		}
		let t32: R<1> = R([vaddq_u32(x20[0], t28[0])]);
		x20 = R([vbslq_u32(t23[0], t32[0], x20[0])]);
		let t33: R<1> = R([vandq_u32(t23[0], live[0])]);
		x22 = x22.wrapping_add(x10);
	}
	let t34 = i6223205258cc3a4b(l, lid0, splat(u32::MAX), x20, x9, x10, arg8);
	x20 = splat(t34);
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t35 = iota(x9);
		let t36: R<1> = R([vceqq_u32(t35[0], t15[0])]);
		let t37: R<1> = R([vandq_u32(live[0], t36[0])]);
		{
			let t38 = splat64(x18 as usize as u64);
			let t39 = i5e3ec8b09dba24e5(l, lid0, t37, t38, x20);
			let t40 = bits(&t37);
			if t40 != 0 {
			    let j = 31 - t40.leading_zeros() as usize;
			    (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t39)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x23 = (arg8_x7.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x24 = t15;
	x25 = 0u32;
	loop {
		if !(x25 < x19) { break; }
		x26 = x9.wrapping_add(x25);
		let t41 = iota(x26);
		let t42 = splat(x19);
		let t43: R<1> = R([vcltq_u32(t41[0], t42[0])]);
		let mut t44: R<1> = t43;
		if any(&t43) {
			let t45 = idda14db96be546b4(l, lid0, t43, arg0, x17, x18, x21, x15_8, x26);
			t44 = R([vbslq_u32(t43[0], t45[0], t44[0])]);
		}
		let mut t46 = Z1;
		let t47: R<1> = R([vmvnq_u32(t44[0])]);
		{
			let t48 = splat(1u32);
			t46 = R([vbslq_u32(t44[0], t48[0], t46[0])]);
		}
		{
			t46 = R([vbslq_u32(t47[0], t15[0], t46[0])]);
		}
		x27 = t46;
		let t49 = ib959f363e7329cc2(l, lid0, splat(u32::MAX), x27, x9, x10, arg8);
		let t50 = iota(0u32);
		x28_0 = ld_u32((t49.as_ptr() as *const u8) as *const u8, t50, 8);
		x28_4 = ld_u32((t49.as_ptr() as *const u8).wrapping_add(4) as *const u8, t50, 8);
		let t51: R<1> = R([vcneq_u32(x27[0], t15[0])]);
		let t52 = splat(if x23 != 4294967295u32 { u32::MAX } else { 0 });
		let t53: R<1> = R([vandq_u32(t51[0], t52[0])]);
		if any(&t53) {
			let t54 = splat(x23);
			let t55: R<1> = R([vaddq_u32(t54[0], x24[0])]);
			x29 = R([vaddq_u32(t55[0], x28_0[0])]);
			x30 = 0u32;
			loop {
				if !(x30 < 4u32) { break; }
				let t56: R<2>;
				let t57 = bits(&t53);
				if t57.count_ones() <= 2 {
					let mut t58 = [0u32; 16];
					let mut t59 = t57;
					while t59 != 0 {
						let j = t59.trailing_zeros() as usize;
						t59 &= t59 - 1;
						let t60 = i9289edb44abadcb5(l, lid0, splat(u32::MAX), x17, x26.wrapping_add(j as u32), x30);
						let t61: u64 = t60 as u64;
						t58[j] = t61 as u32;
						t58[8 + j] = (t61 >> 32) as u32;
					}
					t56 = core::mem::transmute::<[u32; 16], R<2>>(t58);
				} else {
					t56 = i762bee3b00dd7ed0(l, lid0, t53, x17, x26, x30);
				}
				let t62 = bits(&t53);
				if t62.count_ones() <= 2 {
					let t63 = core::mem::transmute::<R<1>, [u32; 8]>(x29);
					let t64 = core::mem::transmute::<R<2>, [u32; 16]>(t56);
					let mut t65 = t62;
					while t65 != 0 {
						let j = t65.trailing_zeros() as usize;
						t65 &= t65 - 1;
						ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x18, t63[j], x30, ((t64[8 + j] as u64) << 32 | t64[j] as u64) as i64);
					}
				} else {
					let t66 = splat64(x18 as usize as u64);
					let t67 = splat(x30);
					ieada0311f9031904(l, lid0, t53, t66, x29, t67, t56);
				}
				let t68 = x30;
				x30 = x30.wrapping_add(1u32);
			}
			x31 = 0u32;
			loop {
				if !(x31 < 3u32) { break; }
				let t69: R<2>;
				let t70 = bits(&t53);
				if t70.count_ones() <= 2 {
					let mut t71 = [0u32; 16];
					let mut t72 = t70;
					while t72 != 0 {
						let j = t72.trailing_zeros() as usize;
						t72 &= t72 - 1;
						let t73 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), x16, x26.wrapping_add(j as u32), x31);
						let t74: u64 = t73 as u64;
						t71[j] = t74 as u32;
						t71[8 + j] = (t74 >> 32) as u32;
					}
					t69 = core::mem::transmute::<[u32; 16], R<2>>(t71);
				} else {
					let t75 = splat64(x16 as usize as u64);
					let t76 = splat(x31);
					t69 = ida10d64194e4ab8c(l, lid0, t53, t75, t41, t76);
				}
				let t77 = bits(&t53);
				if t77.count_ones() <= 2 {
					let t78 = core::mem::transmute::<R<1>, [u32; 8]>(x29);
					let t79 = core::mem::transmute::<R<2>, [u32; 16]>(t69);
					let mut t80 = t77;
					while t80 != 0 {
						let j = t80.trailing_zeros() as usize;
						t80 &= t80 - 1;
						ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x18, t78[j], 4u32.wrapping_add(x31), ((t79[8 + j] as u64) << 32 | t79[j] as u64) as i64);
					}
				} else {
					let t81 = splat64(x18 as usize as u64);
					let t82 = splat(4u32.wrapping_add(x31));
					ieada0311f9031904(l, lid0, t53, t81, x29, t82, t69);
				}
				let t83 = x31;
				x31 = x31.wrapping_add(1u32);
			}
			let t84 = splat64(x18 as usize as u64);
			let t85 = splat(1i32 as u32);
			i1795bd3a2d78c4bf(l, lid0, t53, t84, x29, t85);
		}
		if (((x26) as u64 + 7) <= u32::MAX as u64 && ((x26) as u64) >= ((x19) as u64)) {
		} else if ((x26) as u64 + 7) < ((x19) as u64) {
			let t86: R<1> = R([vcneq_u32(x27[0], t15[0])]);
			let t87 = splat(if x23 != 4294967295u32 { u32::MAX } else { 0 });
			let t88: R<1> = R([vandq_u32(t86[0], t87[0])]);
			let mut t89 = Z1;
			let t90: R<1> = R([vmvnq_u32(t88[0])]);
			{
				let t91 = splat(1u32);
				t89 = R([vbslq_u32(t88[0], t91[0], t89[0])]);
			}
			{
				t89 = R([vbslq_u32(t90[0], t15[0], t89[0])]);
			}
			let t92: R<1> = R([vmlaq_u32(vdupq_n_u32(x26.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(32u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(40u32))]);
			let t93 = words1(t92);
			stjf_u32(t89, |j| (x17 as *mut u8).add(t93[j] as usize * 1));
		} else {
			let t94 = splat(x19);
			let t95: R<1> = R([vcltq_u32(t41[0], t94[0])]);
			let t96: R<1> = R([vandq_u32(live[0], t95[0])]);
			{
				let t97: R<1> = R([vcneq_u32(x27[0], t15[0])]);
				let t98 = splat(if x23 != 4294967295u32 { u32::MAX } else { 0 });
				let t99: R<1> = R([vandq_u32(t97[0], t98[0])]);
				let mut t100 = Z1;
				let t101: R<1> = R([vandq_u32(t96[0], t99[0])]);
				let t102: R<1> = R([vbicq_u32(t96[0], t99[0])]);
				{
					let t103 = splat(1u32);
					t100 = R([vbslq_u32(t101[0], t103[0], t100[0])]);
				}
				{
					t100 = R([vbslq_u32(t102[0], t15[0], t100[0])]);
				}
				let t104: R<1> = R([vmlaq_u32(vdupq_n_u32(x26.wrapping_mul(40u32).wrapping_add(320u32).wrapping_add(32u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(40u32))]);
				let t105 = words1(t104);
				stj_u32(t96, t100, |j| (x17 as *mut u8).add(t105[j] as usize * 1));
			}
		}
		x24 = R([vaddq_u32(x24[0], x28_4[0])]);
		x25 = x25.wrapping_add(x10);
	}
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

/// `consolidate_passes_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i348911485cfc2453(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					ifbd03ab25f4d2ce4(l, lid0, arg0);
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
							let t24 = i6564c6be76bafd7d(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i6564c6be76bafd7d(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `merge_stats_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i354370d7d1adeba2(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					ifbd03ab25f4d2ce4(l, lid0, arg0);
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
							let t24 = i15e70509e5525f46(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i15e70509e5525f46(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `text_byte`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i35a69df8a2675193(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t1, 40);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t3, 40);
	let t5: R<1> = R([vceqq_u32(t2[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	if any(&t6) {
		let t7: R<1>;
		let t8 = bits(&t6);
		if t8.count_ones() <= 2 {
			let mut t9 = [0u32; 8];
			let mut t10 = t8;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11: *const u8 = (x0b.wrapping_add(24u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40));
				let t12: *const u8 = (x0b.wrapping_add(28u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40));
				let t13 = i129d2bda71099435(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40)), t11, t12);
				t9[j] = t13;
			}
			t7 = core::mem::transmute::<[u32; 8], R<1>>(t9);
		} else {
			t7 = ia69078f9362704d6(l, lid0, t6, x0b, x0i, x0b.wrapping_add(24u64 as usize), x0i, x0b.wrapping_add(28u64 as usize), x0i);
		}
		let t14 = words1(t0);
		stj_u32(t6, t7, |j| (x0b.wrapping_add(32u64 as usize) as *mut u8).add(t14[j] as usize * 40));
		let t15 = Z1;
		let t16 = words1(t0);
		stj_u32(t6, t15, |j| (x0b.wrapping_add(36u64 as usize) as *mut u8).add(t16[j] as usize * 40));
		let t17 = ix_on(t6, t0);
		let t18 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t17, 40);
		let t19: R<1> = R([vceqq_u32(t18[0], t15[0])]);
		let t20: R<1> = R([vandq_u32(t6[0], t19[0])]);
		{
			let t21 = splat((-1i32) as u32);
			res = R([vbslq_u32(t20[0], t21[0], res[0])]);
			live = R([vbicq_u32(live[0], t20[0])]);
		}
		let t22: R<1> = R([vandq_u32(t6[0], live[0])]);
		if any(&t22) {
			let t23 = ix_on(t22, t0);
			let t24 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t23, 40);
			let t25 = splat(4294967295u32);
			let t26: R<1> = R([vceqq_u32(t24[0], t25[0])]);
			let t27: R<1> = R([vandq_u32(t22[0], t26[0])]);
			{
				let t28 = splat((-2i32) as u32);
				res = R([vbslq_u32(t27[0], t28[0], res[0])]);
				live = R([vbicq_u32(live[0], t27[0])]);
			}
		}
	}
	if any(&live) {
		let t29 = ix_on(live, t0);
		let t30 = ld_u32(x0b.wrapping_add(28u64 as usize) as *const u8, t29, 40);
		let t31 = ix_on(live, t0);
		let t32 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t31, 40);
		let t33 = t32;
		let t34 = splat(1u32);
		let t35: R<1> = R([vaddq_u32(t32[0], t34[0])]);
		let t36 = words1(t0);
		stj_u32(live, t35, |j| (x0b.wrapping_add(36u64 as usize) as *mut u8).add(t36[j] as usize * 40));
		let t37 = splat(8u32);
		let t38: R<1> = R([vmulq_u32(t37[0], t33[0])]);
		let t39: R<1> = R([vshlq_u32(t30[0], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(t38[0], vdupq_n_u32(31)))))]);
		let t40 = splat(255u32);
		let t41: R<1> = R([vandq_u32(t39[0], t40[0])]);
		res = R([vbslq_u32(live[0], t41[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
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

/// `wv_head_col`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i35c908f18606f176(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<1>, x8: R<1>, x9: u32) -> R<2> {
	let mut x11: u32 = 0;
	let mut x10 = Z1;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x6 as usize as u64);
	let t1 = Z1;
	let t2 = i5eb6b67aede8ef98(l, lid0, live, t0, x7, t1);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x6 as *const u8, t3, 1);
	let t5 = ie87b9e27d1fb4d24(l, lid0, live, x1, t4);
	let t6: R<1> = R([vcneq_u32(t5[0], t1[0])]);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	if any(&t7) {
		let t8 = i66203369f83ff588(l, lid0, t7, arg0, x1, x4, x6, x7, x5);
		let t9: R<1>;
		let t10 = bits(&t7);
		if t10.count_ones() <= 2 {
			let t11 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
			let mut t12 = [0u32; 8];
			let mut t13 = t10;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t11[j], x9);
				t12[j] = t14;
			}
			t9 = core::mem::transmute::<[u32; 8], R<1>>(t12);
		} else {
			let t15 = splat(x9);
			t9 = i76407ef7fb0397e1(l, lid0, t7, x8, t15);
		}
		let t16 = idb90aadf775d81ef(l, lid0, t7, t8.as_ptr() as *const u8, 0u32, t9);
		res = R(core::array::from_fn(|r| vbslq_u32(t7[0], t16[r], res[r])));
		live = R([vbicq_u32(live[0], t7[0])]);
	}
	if any(&live) {
		let t17: R<1>;
		let t18 = bits(&live);
		if t18.count_ones() <= 2 {
			let t19 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
			let mut t20 = [0u32; 8];
			let mut t21 = t18;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x6, t19[j], 1u32);
				t20[j] = t22;
			}
			t17 = core::mem::transmute::<[u32; 8], R<1>>(t20);
		} else {
			let t23 = splat64(x6 as usize as u64);
			let t24 = splat(1u32);
			t17 = i5eb6b67aede8ef98(l, lid0, live, t23, x7, t24);
		}
		let t25 = ix_on(live, t17);
		x10 = ld_u32(x6 as *const u8, t25, 1);
		let t26 = ie25ddbdbebf5c963(l, lid0, live, arg0, x2, x10, x3);
		let t27: R<2>;
		let t28 = bits(&live);
		if t28.count_ones() <= 2 {
			let t29 = core::mem::transmute::<R<1>, [u32; 8]>(x10);
			let mut t30 = [0u32; 16];
			let mut t31 = t28;
			while t31 != 0 {
				let j = t31.trailing_zeros() as usize;
				t31 &= t31 - 1;
				let t32 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x2, t29[j]);
				let t33: u64 = t32 as u64;
				t30[j] = t33 as u32;
				t30[8 + j] = (t33 >> 32) as u32;
			}
			t27 = core::mem::transmute::<[u32; 16], R<2>>(t30);
		} else {
			t27 = iad27f547e8f12d89(l, lid0, live, x2, x10);
		}
		let t34: R<1>;
		let t35 = bits(&live);
		if t35.count_ones() <= 2 {
			let t36 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
			let mut t37 = [0u32; 8];
			let mut t38 = t35;
			while t38 != 0 {
				let j = t38.trailing_zeros() as usize;
				t38 &= t38 - 1;
				let t39 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t36[j], x9);
				t37[j] = t39;
			}
			t34 = core::mem::transmute::<[u32; 8], R<1>>(t37);
		} else {
			let t40 = splat(x9);
			t34 = i76407ef7fb0397e1(l, lid0, live, x8, t40);
		}
		let t41: R<2>;
		let t42 = bits(&live);
		if t42.count_ones() <= 2 {
			let t43 = core::mem::transmute::<R<2>, [u32; 16]>(t27);
			let t44 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
			let t45 = core::mem::transmute::<R<1>, [u32; 8]>(t34);
			let mut t46 = [0u32; 16];
			let mut t47 = t42;
			while t47 != 0 {
				let j = t47.trailing_zeros() as usize;
				t47 &= t47 - 1;
				let t48: *const u8 = ((t26.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
				let t49 = id7e2924bb77e2250(l, lid0, splat(u32::MAX), x1, t48, ((t43[8 + j] as u64) << 32 | t43[j] as u64) as i64, x6, t44[j], t45[j]);
				t46[j] = vgetq_lane_u32::<0>(t49[0]);
				t46[8 + j] = vgetq_lane_u32::<0>(t49[1]);
			}
			t41 = core::mem::transmute::<[u32; 16], R<2>>(t46);
		} else {
			let t50 = iota(0u32);
			let t51: R<1> = R([vmulq_u32(t50[0], vdupq_n_u32(168))]);
			let t52: R<1> = R([vmulhiq_u32(t50[0], vdupq_n_u32(168))]);
			let t53 = cat_w(lo(t51), lo(t52));
			let t54 = splat64((t26.as_ptr() as *const u8) as usize as u64) + t53;
			let t55 = cat_w(lo(t54), hi(t54));
			t41 = i5e3cab80d71b48eb(l, lid0, live, x1, t55, t27, x6, x7, t34);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t41[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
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

/// `sk_add`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i365bc05819eaba37(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: u64) {
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u64 = 0;
	let [mut x4, mut x5, mut x7] = [Z1; 3];
	let mut x3 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	if ((x2) == (0u64)) {
		return;
	}
	x3 = i2359ab7ea0ed9f54(l, lid0, live, x1);
	x4 = i5aa00a19c3fbfef0(l, lid0, live, x3);
	x5 = i29557fe04999b2a7(l, lid0, live, x3);
	let t0 = ix_on(live, x4);
	let t1 = ld_u8(x0.wrapping_add(80usize) as *const u8, t0, 1);
	let t2: R<1> = R([vcgtq_u32(x5[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4: R<1> = R([vandq_u32(x5[0], vdupq_n_u32(255))]);
		let t5 = words1(x4);
		stj_u8(t3, t4, |j| (x0.wrapping_add(80usize) as *mut u8).add(t5[j] as usize * 1));
	}
	if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (3u64)) {
		let t6 = if322c36acae7367f(l, lid0, live, x4, x5);
		let t7 = ix_on(live, t6);
		let t8 = x0.wrapping_add(51536usize) as *const u32;
		let mut t9 = Z1;
		let t10 = words1(t7);
		t9 = ldj_u32(|j| t8.add(t10[j] as usize) as *const u8);
		let t11 = splat(x2 as u32);
		let t12: R<1> = R([vaddq_u32(t9[0], t11[0])]);
		let t13 = words1(t6);
		stj_u32(live, t12, |j| (x0.wrapping_add(51536usize) as *mut u32).add(t13[j] as usize) as *mut u8);
	}
	i399d9dc57ea65b75(l, lid0, live, x0, x3, x2 as i64);
	(x0 as *mut u64).write_unaligned((x0 as *const u64).read_unaligned().wrapping_add(x2));
	if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (2u64)) {
		let t14 = i01c8bcdbaa983924(l, lid0, live, x0, x1, x2);
		let t15: R<1> = R([vandq_u32(live[0], t14[0])]);
		{
			live = R([vbicq_u32(live[0], t15[0])]);
		}
		if any(&live) {
			i799eab891560be4c(l, lid0, live, x0);
			x6 = 0u32;
			loop {
				if !((x6 as u64) < (x0.wrapping_add(48usize) as *const u64).read_unaligned()) { break; }
				let mut t16: bool = (x0.wrapping_add(18768usize).wrapping_add((x6 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != (-1i64);
				if t16 {
					t16 = (x0.wrapping_add(18768usize).wrapping_add((x6 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() > 0i64;
				}
				if t16 {
					let t17: i64 = (x0.wrapping_add(18768usize).wrapping_add((x6 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
					let t18: u64 = (x0.wrapping_add(18768usize).wrapping_add((x6 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
					i5762d2261d77eb42(l, lid0, live, x0, t17, t18);
				}
				let t19 = x6;
				x6 = x6.wrapping_add(1u32);
			}
			i14f3a14b315b983d(l, lid0, live, x0, x1, x2);
			id69a61805849c379(l, lid0, live, x0);
		}
	} else {
		if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (1u64)) {
			let t20 = i100fd5a2e5555371(l, lid0, live, x0, x1, x2);
			let t21: R<1> = R([vandq_u32(live[0], t20[0])]);
			{
				live = R([vbicq_u32(live[0], t21[0])]);
			}
			if any(&live) {
				let t22 = ib7c24f594b631e17(l, lid0, live, x1);
				let t23 = splat(if (x0.wrapping_add(32usize) as *const u64).read_unaligned() < 1024u64 { u32::MAX } else { 0 });
				x7 = R([vandq_u32(t22[0], t23[0])]);
				let t24: R<1> = R([vandq_u32(live[0], x7[0])]);
				{
					let t25 = bits(&t24);
					if t25.count_ones() <= 2 {
						let mut t26 = t25;
						while t26 != 0 {
							let j = t26.trailing_zeros() as usize;
							t26 &= t26 - 1;
							i81cd153d6211179d(l, lid0, splat(u32::MAX), x0);
						}
					} else {
						i81cd153d6211179d(l, lid0, t24, x0);
					}
				}
				let t27: R<1> = R([vbicq_u32(live[0], x7[0])]);
				{
					let t28 = bits(&t27);
					if t28.count_ones() <= 2 {
						let mut t29 = t28;
						while t29 != 0 {
							let j = t29.trailing_zeros() as usize;
							t29 &= t29 - 1;
							i799eab891560be4c(l, lid0, splat(u32::MAX), x0);
						}
					} else {
						i799eab891560be4c(l, lid0, t27, x0);
					}
				}
				x8 = 0u32;
				't30: loop {
					if !(x8 < 4096u32) { break; }
					't31: {
						x9 = (x0.wrapping_add(2384usize).wrapping_add((x8 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64;
						if ((x9) == (0u64)) {
							break 't31;
						}
						let t32: R<1> = R([vandq_u32(live[0], x7[0])]);
						{
							let t33 = bits(&t32);
							if t33.count_ones() <= 2 {
								let mut t34 = t33;
								while t34 != 0 {
									let j = t34.trailing_zeros() as usize;
									t34 &= t34 - 1;
									i35b2ba8b658743f1(l, lid0, splat(u32::MAX), x0, (x0.wrapping_add(24usize) as *const i64).read_unaligned().wrapping_add(x8 as i64), x9);
								}
							} else {
								i35b2ba8b658743f1(l, lid0, t32, x0, (x0.wrapping_add(24usize) as *const i64).read_unaligned().wrapping_add(x8 as i64), x9);
							}
						}
						let t35: R<1> = R([vbicq_u32(live[0], x7[0])]);
						{
							let t36 = bits(&t35);
							if t36.count_ones() <= 2 {
								let mut t37 = t36;
								while t37 != 0 {
									let j = t37.trailing_zeros() as usize;
									t37 &= t37 - 1;
									i5762d2261d77eb42(l, lid0, splat(u32::MAX), x0, (x0.wrapping_add(24usize) as *const i64).read_unaligned().wrapping_add(x8 as i64), x9);
								}
							} else {
								i5762d2261d77eb42(l, lid0, t35, x0, (x0.wrapping_add(24usize) as *const i64).read_unaligned().wrapping_add(x8 as i64), x9);
							}
						}
					}
					let t38 = x8;
					x8 = x8.wrapping_add(1u32);
				}
				let t39: R<1> = R([vandq_u32(live[0], x7[0])]);
				if any(&t39) {
					let t40: R<1>;
					let t41 = bits(&t39);
					if t41.count_ones() <= 2 {
						let t42 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
						let mut t43 = [0u32; 8];
						let mut t44 = t41;
						while t44 != 0 {
							let j = t44.trailing_zeros() as usize;
							t44 &= t44 - 1;
							let t45 = id4f92de0a7d7b1fd(l, lid0, splat(u32::MAX), x0, ((t42[8 + j] as u64) << 32 | t42[j] as u64) as i64, x2);
							t43[j] = if t45 { u32::MAX } else { 0 };
						}
						t40 = core::mem::transmute::<[u32; 8], R<1>>(t43);
					} else {
						t40 = i01c8bcdbaa983924(l, lid0, t39, x0, x1, x2);
					}
				}
				let t46: R<1> = R([vbicq_u32(live[0], x7[0])]);
				if any(&t46) {
					let t47 = bits(&t46);
					if t47.count_ones() <= 2 {
						let t48 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
						let mut t49 = t47;
						while t49 != 0 {
							let j = t49.trailing_zeros() as usize;
							t49 &= t49 - 1;
							i5762d2261d77eb42(l, lid0, splat(u32::MAX), x0, ((t48[8 + j] as u64) << 32 | t48[j] as u64) as i64, x2);
						}
					} else {
						i14f3a14b315b983d(l, lid0, t46, x0, x1, x2);
					}
					let t50 = bits(&t46);
					if t50.count_ones() <= 2 {
						let mut t51 = t50;
						while t51 != 0 {
							let j = t51.trailing_zeros() as usize;
							t51 &= t51 - 1;
							id69a61805849c379(l, lid0, splat(u32::MAX), x0);
						}
					} else {
						id69a61805849c379(l, lid0, t46, x0);
					}
				}
			}
		} else {
			if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (0u64)) {
				let t52 = iad9818b27a50287b(l, lid0, live, x0, x1, x2 as i64);
				let t53: R<1> = R([vmvnq_u32(t52[0])]);
				let t54: R<1> = R([vandq_u32(live[0], t53[0])]);
				if any(&t54) {
					let t55 = bits(&t54);
					if t55.count_ones() <= 2 {
						let t56 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
						let mut t57 = t55;
						while t57 != 0 {
							let j = t57.trailing_zeros() as usize;
							t57 &= t57 - 1;
							i4ea6c23c99a3b0f3(l, lid0, splat(u32::MAX), x0, ((t56[8 + j] as u64) << 32 | t56[j] as u64) as i64, x2);
						}
					} else {
						i4923f20d84116f98(l, lid0, t54, x0, x1, x2);
					}
				}
			}
		}
	}
}

/// `shape_ix_kind`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i369924d78e255c9f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((64u32.wrapping_add(x1.wrapping_mul(16u32)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `wv_xval`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i36b7b42d3112fca2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x1);
	let t1 = ld_u32(a0 as *const u8, t0, 1);
	let t2 = splat(2u32);
	let t3: R<1> = R([vceqq_u32(t1[0], t2[0])]);
	let mut t4 = Z2;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	if any(&t5) {
		let t7 = splat(4u32);
		let t8: R<1> = R([vaddq_u32(x1[0], t7[0])]);
		let t9 = ix_on(t5, t8);
		let t10 = ld_u32(a0 as *const u8, t9, 1);
		let t11 = i152f1059414b46f7(l, lid0, t5, x0, t10);
		t4 = R(core::array::from_fn(|r| vbslq_u32(t5[0], t11[r], t4[r])));
	}
	if any(&t6) {
		let t12: R<2>;
		let t13 = bits(&t6);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t15 = [0u32; 16];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = idc02e0ed499a2234(l, lid0, splat(u32::MAX), a0, t14[j]);
				let t18: u64 = t17 as u64;
				t15[j] = t18 as u32;
				t15[8 + j] = (t18 >> 32) as u32;
			}
			t12 = core::mem::transmute::<[u32; 16], R<2>>(t15);
		} else {
			let t19 = splat64(a0 as usize as u64);
			t12 = i6b87902b078cd66c(l, lid0, t6, t19, x1);
		}
		t4 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t12[r], t4[r])));
	}
	res = t4;
	return res;
}

/// `enc_bits`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i36ce1f07c91d220a(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i61797481f6227663(l, lid0, live, x0);
	let t1 = splat(64u32);
	res = R([vsubq_u32(t1[0], t0[0])]);
	return res;
}

/// `wave_semi_count_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i37110869e29a0a31(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i6c8e98bfafafbb28(l, lid0, live, t0);
	return res;
}

/// `ix_ordered`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3723ed3da87e0b22(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i65975e1788e362ae(l, lid0, live, x0, x1b, x1i, x2);
	let t1 = splat(4u32);
	let t2: R<1> = R([vaddq_u32(t0[0], t1[0])]);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x0 as *const u8, t3, 1);
	let t5 = Z1;
	res = R([vcneq_u32(t4[0], t5[0])]);
	return res;
}

/// `i128_lt`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i372f517e2ef7337d(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 16);
	let t3 = iota(x1i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t4, 16);
	let t6 = lt64s(t2, t5);
	let t7 = ix_on(live, t0);
	let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 16);
	let t9 = ix_on(live, t3);
	let t10 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t9, 16);
	let t11 = eq64(t8, t10);
	let t12 = ix_on(live, t0);
	let t13 = ld_u64(x0b as *const u8, t12, 16);
	let t14 = ix_on(live, t3);
	let t15 = ld_u64(x1b as *const u8, t14, 16);
	let t16 = lt64(t13, t15);
	let t17: R<1> = R([vandq_u32(t11[0], t16[0])]);
	res = R([vorrq_u32(t6[0], t17[0])]);
	return res;
}

/// `wv_adder`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i374348aecf310442(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i8b008846a4031683(l, lid0, live, x0, x1);
	let t1 = splat(24u32);
	let t2: R<1> = R([vaddq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([t2[0]]);
	let t4 = x0 + cat_w(t3, Z1);
	x3 = lda_u32(t4, live);
	x4 = 0u32;
	let mut t5 = live;
	loop {
		let t6 = splat(x4);
		let t7: R<1> = R([vcleq_u32(t6[0], x3[0])]);
		t5 = R([vandq_u32(t5[0], t7[0])]);
		if !any(&t5) { break; }
		let t8: R<1>;
		let t9 = bits(&t5);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t11 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t12 = [0u32; 8];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = iefafc038501827ae(l, lid0, splat(u32::MAX), ((t10[8 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8, t11[j], x4);
				t12[j] = t14;
			}
			t8 = core::mem::transmute::<[u32; 8], R<1>>(t12);
		} else {
			let t15 = splat(x4);
			t8 = if5c1a8d9aa4812fb(l, lid0, t5, x0, x1, t15);
		}
		x5 = t8;
		let t16: R<1>;
		let t17 = bits(&t5);
		if t17.count_ones() <= 2 {
			let t18 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t19 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
			let mut t20 = [0u32; 8];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = ic5dbd219deeb38f0(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j]);
				t20[j] = t22;
			}
			t16 = core::mem::transmute::<[u32; 8], R<1>>(t20);
		} else {
			t16 = iad5df55d7c5124bd(l, lid0, t5, x0, x5);
		}
		let t23: R<1> = R([vceqq_u32(t16[0], x2[0])]);
		let t24: R<1> = R([vandq_u32(t5[0], t23[0])]);
		{
			res = R([vbslq_u32(t24[0], x5[0], res[0])]);
			live = R([vbicq_u32(live[0], t24[0])]);
		}
		let t25: R<1> = R([vandq_u32(t5[0], live[0])]);
		let t26 = x4;
		x4 = x4.wrapping_add(1u32);
		t5 = R([vandq_u32(t5[0], live[0])]);
	}
	if any(&live) {
		let t27 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t27[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}


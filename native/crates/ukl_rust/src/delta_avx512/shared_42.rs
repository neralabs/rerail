//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wave_head_write_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4178b367899b7cb(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x39 = [[0u8; 128]; 16];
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
	let mut x43: u32 = 0;
	let [mut x17, mut x20, mut x21, mut x22, mut x23, mut x24, mut x26, mut x27, mut x32, mut x36, mut x37, mut x38, mut x41] = [Z1; 13];
	let [mut x28, mut x29, mut x30, mut x33, mut x40, mut x42] = [Z2; 6];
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
			x20 = i047f81433028186d(l, lid0, live, x11, x14, x15, t0, x18);
			x21 = id715e510f5acaaa3(l, lid0, live, x11, x14, x15, t0, x18, x19);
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
				x22 = iec8b658c75863f83(l, lid0, live, t27, t26, t28);
				let t29 = splat(268435455u32);
				x23 = R([vandq_u32(x17[0], t29[0])]);
				let t30 = splat64(x11 as usize as u64);
				x24 = i6b371e870e33c626(l, lid0, live, t30, x22);
				let t31 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t32 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t33 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t34 = ie9b6294900e29a40(l, lid0, live, arg1, t31, t32, 5u32, x19, 2u32, t33);
				let t35 = splat(x19.wrapping_mul(8u32));
				let t36: R<1> = R([vaddq_u32(t35[0], x21[0])]);
				let t37 = splat64(x14 as usize as u64);
				x26 = i34384edc517d1117(l, lid0, live, t37, t36);
				let t38 = i5edbeee4f68fe844(l, lid0, live, x11, x14, x15, t0, x18);
				let t39 = splat(4294967295u32);
				let t40: R<1> = R([vcneq_u32(t38[0], t39[0])]);
				let t41: R<1> = R([vandq_u32(live[0], t40[0])]);
				if any(&t41) {
					x27 = i7b458bfcfb0e6828(l, lid0, t41, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, x16, x10, x18, x19);
					let t42: R<1> = R([vceqq_u32(x27[0], t39[0])]);
					let t43: R<1> = R([vandq_u32(t41[0], t42[0])]);
					{
						live = R([vbicq_u32(live[0], t43[0])]);
					}
					let t44: R<1> = R([vandq_u32(t41[0], live[0])]);
					if any(&t44) {
						let t45 = splat(4u32);
						let t46: R<1> = R([vmulq_u32(t45[0], x27[0])]);
						let t47 = splat(2u32);
						let t48: R<1> = R([vaddq_u32(t46[0], t47[0])]);
						let t49: R<1> = R([vmulq_u32(t45[0], t48[0])]);
						let t50 = splat(384u32);
						let t51: R<1> = R([vaddq_u32(t50[0], t49[0])]);
						let t52 = ix_on(t44, t51);
						let t53 = ld_u32(x16 as *const u8, t52, 1);
						x28 = cat_w(lo(t53), Z1);
						let t54: R<1> = R([vmulq_u32(t45[0], x27[0])]);
						let t55 = splat(1u32);
						let t56: R<1> = R([vaddq_u32(t54[0], t55[0])]);
						let t57: R<1> = R([vmulq_u32(t45[0], t56[0])]);
						let t58: R<1> = R([vaddq_u32(t50[0], t57[0])]);
						let t59 = ix_on(t44, t58);
						let t60 = ld_u32(x16 as *const u8, t59, 1);
						let t61 = sx64(t60);
						x29 = x28 + t61;
						let t62: R<1> = R([vcneq_u32(x23[0], t29[0])]);
						let t63 = splat(268435454u32);
						let t64: R<1> = R([vcneq_u32(x23[0], t63[0])]);
						let t65: R<1> = R([vandq_u32(t62[0], t64[0])]);
						let t66: R<1> = R([vandq_u32(t44[0], t65[0])]);
						if any(&t66) {
							let t67 = splat(5u32);
							let t68: R<1> = R([vaddq_u32(t67[0], x21[0])]);
							let t69 = ix_on(t66, t68);
							let t70 = arg1 as *const u32;
							let mut t71 = Z1;
							let t72 = words1(t69);
							t71 = ldj_u32(|j| t70.add(t72[j] as usize) as *const u8);
							let t73: R<2>;
							let t74 = bits(&t66);
							if t74.count_ones() <= 2 {
								let t75 = core::mem::transmute::<R<1>, [u32; 16]>(t71);
								let mut t76 = [0u32; 32];
								let mut t77 = t74;
								while t77 != 0 {
									let j = t77.trailing_zeros() as usize;
									t77 &= t77 - 1;
									let t78 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t75[j]);
									let t79: u64 = t78 as usize as u64;
									t76[j] = t79 as u32;
									t76[16 + j] = (t79 >> 32) as u32;
								}
								t73 = core::mem::transmute::<[u32; 32], R<2>>(t76);
							} else {
								let t80 = splat64(arg0 as usize as u64);
								t73 = i24e21c856eda1733(l, lid0, t66, t80, t71);
							}
							x30 = t73;
							let t81 = addrs_w(x30, t66);
							x31 = 0u32;
							let mut t82 = t66;
							loop {
								let t83 = splat(x31);
								let t84: R<1> = R([vcltq_u32(t83[0], x24[0])]);
								t82 = R([vandq_u32(t82[0], t84[0])]);
								if !any(&t82) { break; }
								let t85 = i712f1501156371bd(l, lid0, t82, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, x31);
								let t86 = bits(&t82);
								if t86.count_ones() <= 2 {
									let t87 = core::mem::transmute::<R<2>, [u32; 32]>(x30);
									let t88 = core::mem::transmute::<R<1>, [u32; 16]>(x23);
									let t89 = core::mem::transmute::<R<2>, [u32; 32]>(t85);
									let mut t90 = t86;
									while t90 != 0 {
										let j = t90.trailing_zeros() as usize;
										t90 &= t90 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t87[16 + j] as u64) << 32 | t87[j] as u64) as usize as *const u8, t88[j], x31, ((t89[16 + j] as u64) << 32 | t89[j] as u64) as i64);
									}
								} else {
									let t91 = splat(x31);
									ieada0311f9031904(l, lid0, t82, x30, x23, t91, t85);
								}
								let t92: R<1> = R([vandq_u32(t82[0], live[0])]);
								let t93 = x31;
								x31 = x31.wrapping_add(1u32);
							}
							let t94: R<1> = R([vandq_u32(t66[0], x26[0])]);
							if any(&t94) {
								let t95 = i18b8606bc3f3863b(l, lid0, t94, arg0, x11, x14, t34.as_ptr(), x15, x10);
								let t96 = bits(&t94);
								if t96.count_ones() <= 2 {
									let t97 = core::mem::transmute::<R<2>, [u32; 32]>(x30);
									let t98 = core::mem::transmute::<R<1>, [u32; 16]>(x23);
									let t99 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
									let t100 = core::mem::transmute::<R<2>, [u32; 32]>(t95);
									let mut t101 = t96;
									while t101 != 0 {
										let j = t101.trailing_zeros() as usize;
										t101 &= t101 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t97[16 + j] as u64) << 32 | t97[j] as u64) as usize as *const u8, t98[j], t99[j], ((t100[16 + j] as u64) << 32 | t100[j] as u64) as i64);
									}
								} else {
									ieada0311f9031904(l, lid0, t94, x30, x23, x24, t95);
								}
							}
							let t102 = eq64(x28, splat64(0i64 as u64));
							let mut t103 = Z1;
							let t104: R<1> = R([vandq_u32(t66[0], t102[0])]);
							let t105: R<1> = R([vbicq_u32(t66[0], t102[0])]);
							{
								let t106 = splat(1i32 as u32);
								t103 = R([vbslq_u32(t104[0], t106[0], t103[0])]);
							}
							{
								let t107 = splat((-1i32) as u32);
								t103 = R([vbslq_u32(t105[0], t107[0], t103[0])]);
							}
							i71ad8730d9fcc6f8(l, lid0, t66, x30, x23, t103);
						}
						let t108: R<1> = R([vmulq_u32(t45[0], x27[0])]);
						let t109: R<1> = R([vaddq_u32(t108[0], t12[0])]);
						let t110: R<1> = R([vmulq_u32(t45[0], t109[0])]);
						let t111: R<1> = R([vaddq_u32(t50[0], t110[0])]);
						let t112 = ix_on(t44, t111);
						x32 = ld_u32(x16 as *const u8, t112, 1);
						let t113 = eq64(x28, x29);
						let t114: R<1> = R([vceqq_u32(x32[0], t29[0])]);
						let t115: R<1> = R([vorrq_u32(t113[0], t114[0])]);
						let t116: R<1> = R([vandq_u32(t44[0], t115[0])]);
						{
							live = R([vbicq_u32(live[0], t116[0])]);
						}
						let t117: R<1> = R([vandq_u32(t44[0], live[0])]);
						if any(&t117) {
							let t118: R<1>;
							let t119 = bits(&t117);
							if t119.count_ones() <= 2 {
								let mut t120 = [0u32; 16];
								let mut t121 = t119;
								while t121 != 0 {
									let j = t121.trailing_zeros() as usize;
									t121 &= t121 - 1;
									let t122 = i0af45443a29043b6(l, lid0, splat(u32::MAX), x11, x14, x15, x10.wrapping_add(j as u32), x18);
									t120[j] = vgetq_lane_u32::<0>(t122[0]);
								}
								t118 = core::mem::transmute::<[u32; 16], R<1>>(t120);
							} else {
								t118 = ie15dbfa514386c4e(l, lid0, t117, x11, x14, x15, x10, x18);
							}
							let t123 = splat(5u32);
							let t124: R<1> = R([vaddq_u32(t123[0], t118[0])]);
							let t125 = ix_on(t117, t124);
							let t126 = arg1 as *const u32;
							let mut t127 = Z1;
							let t128 = words1(t125);
							t127 = ldj_u32(|j| t126.add(t128[j] as usize) as *const u8);
							let t129: R<2>;
							let t130 = bits(&t117);
							if t130.count_ones() <= 2 {
								let t131 = core::mem::transmute::<R<1>, [u32; 16]>(t127);
								let mut t132 = [0u32; 32];
								let mut t133 = t130;
								while t133 != 0 {
									let j = t133.trailing_zeros() as usize;
									t133 &= t133 - 1;
									let t134 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t131[j]);
									let t135: u64 = t134 as usize as u64;
									t132[j] = t135 as u32;
									t132[16 + j] = (t135 >> 32) as u32;
								}
								t129 = core::mem::transmute::<[u32; 32], R<2>>(t132);
							} else {
								let t136 = splat64(arg0 as usize as u64);
								t129 = i24e21c856eda1733(l, lid0, t117, t136, t127);
							}
							x33 = t129;
							let t137 = addrs_w(x33, t117);
							let t138 = lt64s(splat64(0i64 as u64), x28);
							let t139: R<1> = R([vandq_u32(t117[0], t138[0])]);
							if any(&t139) {
								x34 = 0u32;
								let mut t140 = t139;
								loop {
									let t141 = splat(x34);
									let t142: R<1> = R([vcltq_u32(t141[0], x24[0])]);
									t140 = R([vandq_u32(t140[0], t142[0])]);
									if !any(&t140) { break; }
									let t143 = i712f1501156371bd(l, lid0, t140, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, x34);
									let t144 = bits(&t140);
									if t144.count_ones() <= 2 {
										let t145 = core::mem::transmute::<R<2>, [u32; 32]>(x33);
										let t146 = core::mem::transmute::<R<1>, [u32; 16]>(x32);
										let t147 = core::mem::transmute::<R<2>, [u32; 32]>(t143);
										let mut t148 = t144;
										while t148 != 0 {
											let j = t148.trailing_zeros() as usize;
											t148 &= t148 - 1;
											ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t145[16 + j] as u64) << 32 | t145[j] as u64) as usize as *const u8, t146[j], x34, ((t147[16 + j] as u64) << 32 | t147[j] as u64) as i64);
										}
									} else {
										let t149 = splat(x34);
										ieada0311f9031904(l, lid0, t140, x33, x32, t149, t143);
									}
									let t150: R<1> = R([vandq_u32(t140[0], live[0])]);
									let t151 = x34;
									x34 = x34.wrapping_add(1u32);
								}
								let t152 = bits(&t139);
								if t152.count_ones() <= 2 {
									let t153 = core::mem::transmute::<R<2>, [u32; 32]>(x33);
									let t154 = core::mem::transmute::<R<1>, [u32; 16]>(x32);
									let t155 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
									let t156 = core::mem::transmute::<R<2>, [u32; 32]>(x28);
									let mut t157 = t152;
									while t157 != 0 {
										let j = t157.trailing_zeros() as usize;
										t157 &= t157 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t153[16 + j] as u64) << 32 | t153[j] as u64) as usize as *const u8, t154[j], t155[j], ((t156[16 + j] as u64) << 32 | t156[j] as u64) as i64);
									}
								} else {
									ieada0311f9031904(l, lid0, t139, x33, x32, x24, x28);
								}
								let t158 = splat((-1i32) as u32);
								i71ad8730d9fcc6f8(l, lid0, t139, x33, x32, t158);
								let t159 = x32;
								x32 = R([vsubq_u32(x32[0], t139[0])]);
							}
							let t160 = lt64s(splat64(0i64 as u64), x29);
							let t161: R<1> = R([vandq_u32(t117[0], t160[0])]);
							if any(&t161) {
								x35 = 0u32;
								let mut t162 = t161;
								loop {
									let t163 = splat(x35);
									let t164: R<1> = R([vcltq_u32(t163[0], x24[0])]);
									t162 = R([vandq_u32(t162[0], t164[0])]);
									if !any(&t162) { break; }
									let t165 = i712f1501156371bd(l, lid0, t162, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, x35);
									let t166 = bits(&t162);
									if t166.count_ones() <= 2 {
										let t167 = core::mem::transmute::<R<2>, [u32; 32]>(x33);
										let t168 = core::mem::transmute::<R<1>, [u32; 16]>(x32);
										let t169 = core::mem::transmute::<R<2>, [u32; 32]>(t165);
										let mut t170 = t166;
										while t170 != 0 {
											let j = t170.trailing_zeros() as usize;
											t170 &= t170 - 1;
											ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t167[16 + j] as u64) << 32 | t167[j] as u64) as usize as *const u8, t168[j], x35, ((t169[16 + j] as u64) << 32 | t169[j] as u64) as i64);
										}
									} else {
										let t171 = splat(x35);
										ieada0311f9031904(l, lid0, t162, x33, x32, t171, t165);
									}
									let t172: R<1> = R([vandq_u32(t162[0], live[0])]);
									let t173 = x35;
									x35 = x35.wrapping_add(1u32);
								}
								let t174 = bits(&t161);
								if t174.count_ones() <= 2 {
									let t175 = core::mem::transmute::<R<2>, [u32; 32]>(x33);
									let t176 = core::mem::transmute::<R<1>, [u32; 16]>(x32);
									let t177 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
									let t178 = core::mem::transmute::<R<2>, [u32; 32]>(x29);
									let mut t179 = t174;
									while t179 != 0 {
										let j = t179.trailing_zeros() as usize;
										t179 &= t179 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t175[16 + j] as u64) << 32 | t175[j] as u64) as usize as *const u8, t176[j], t177[j], ((t178[16 + j] as u64) << 32 | t178[j] as u64) as i64);
									}
								} else {
									ieada0311f9031904(l, lid0, t161, x33, x32, x24, x29);
								}
								let t180 = splat(1i32 as u32);
								i71ad8730d9fcc6f8(l, lid0, t161, x33, x32, t180);
							}
							live = R([vbicq_u32(live[0], t117[0])]);
						}
					}
				}
				if any(&live) {
					let t181: R<1> = R([vceqq_u32(x23[0], t29[0])]);
					let t182: R<1> = R([vandq_u32(live[0], t181[0])]);
					{
						live = R([vbicq_u32(live[0], t182[0])]);
					}
					if any(&live) {
						let t183 = splat64(x15 as usize as u64);
						let t184 = splat(2u32);
						let t185 = i5eb6b67aede8ef98(l, lid0, live, t183, t0, t184);
						let t186 = ix_on(live, t185);
						x36 = ld_u32(x15 as *const u8, t186, 1);
						let t187 = i89467fc391a1afe0(l, lid0, live, x11, x14, x15, t0, x18, x19);
						x37 = i21900ca842f4bf21(l, lid0, live, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, x16, t0, x22, t187, x18, x19);
						let t188 = splat(if (t34.as_ptr().wrapping_add(40usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
						x38 = R([vandq_u32(x26[0], t188[0])]);
						let t189: R<1> = R([vandq_u32(live[0], x38[0])]);
						if any(&t189) {
							let t190 = i100092656e99e231(l, lid0, t189, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, x39.as_mut_ptr() as *const u8, 0u32);
						}
						let t191 = splat(0i32 as u32);
						let t192: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x36[0]), vreinterpretq_s32_u32(t191[0]))]);
						let t193: R<1> = R([vandq_u32(live[0], t192[0])]);
						if any(&t193) {
							let t194: R<2>;
							let t195 = bits(&t193);
							if t195.count_ones() <= 2 {
								let mut t196 = [0u32; 32];
								let mut t197 = t195;
								while t197 != 0 {
									let j = t197.trailing_zeros() as usize;
									t197 &= t197 - 1;
									let t198 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									let t199: u64 = t198 as usize as u64;
									t196[j] = t199 as u32;
									t196[16 + j] = (t199 >> 32) as u32;
								}
								t194 = core::mem::transmute::<[u32; 32], R<2>>(t196);
							} else {
								let t200 = i23fa898e87babca6(l, lid0, t193, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
								t194 = splat64(t200 as usize as u64);
							}
							x40 = t194;
							let t201 = addrs_w(x40, t193);
							x41 = i8989df5b0d0f9b80(l, lid0, t193, arg0, x14, x16, x37, x24, x20);
							let t202 = splat(8u32);
							let t203: R<1> = R([vmulq_u32(t202[0], x23[0])]);
							let t204: R<1> = R([vaddq_u32(t203[0], t23[0])]);
							let t205 = splat(4u32);
							let t206: R<1> = R([vmulq_u32(t205[0], t204[0])]);
							let t207 = splat(480u32);
							let t208: R<1> = R([vaddq_u32(t207[0], t206[0])]);
							let t209: R<1> = R([t208[0]]);
							let t210 = x40 + cat_w(t209, Z1);
							sta_u32(t210, t193, x20);
							let t211: R<1> = R([vmulq_u32(t202[0], x23[0])]);
							let t212 = splat(1u32);
							let t213: R<1> = R([vaddq_u32(t211[0], t212[0])]);
							let t214: R<1> = R([vmulq_u32(t205[0], t213[0])]);
							let t215: R<1> = R([vaddq_u32(t207[0], t214[0])]);
							let t216: R<1> = R([t215[0]]);
							let t217 = x40 + cat_w(t216, Z1);
							sta_u32(t217, t193, x41);
							let t218: R<1> = R([vmulq_u32(t202[0], x23[0])]);
							let t219: R<1> = R([vaddq_u32(t218[0], t184[0])]);
							let t220: R<1> = R([vmulq_u32(t205[0], t219[0])]);
							let t221: R<1> = R([vaddq_u32(t207[0], t220[0])]);
							let t222: R<1> = R([t221[0]]);
							let t223 = x40 + cat_w(t222, Z1);
							sta_u32(t223, t193, t23);
							let t224: R<1> = R([vmulq_u32(t202[0], x23[0])]);
							let t225: R<1> = R([vaddq_u32(t224[0], t12[0])]);
							let t226: R<1> = R([vmulq_u32(t205[0], t225[0])]);
							let t227: R<1> = R([vaddq_u32(t207[0], t226[0])]);
							let t228: R<1> = R([t227[0]]);
							let t229 = x40 + cat_w(t228, Z1);
							sta_u32(t229, t193, t29);
							let mut t230 = Z1;
							let t231: R<1> = R([vandq_u32(t193[0], x38[0])]);
							let t232: R<1> = R([vbicq_u32(t193[0], x38[0])]);
							if any(&t231) {
								let t233: R<1>;
								let t234 = bits(&t231);
								if t234.count_ones() <= 2 {
									let t235 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
									let mut t236 = [0u32; 16];
									let mut t237 = t234;
									while t237 != 0 {
										let j = t237.trailing_zeros() as usize;
										t237 &= t237 - 1;
										let t238 = i096e30986a79374c(l, lid0, splat(u32::MAX), x14, t235[j], 2u32);
										t236[j] = t238;
									}
									t233 = core::mem::transmute::<[u32; 16], R<1>>(t236);
								} else {
									let t239 = splat64(x14 as usize as u64);
									t233 = i5fc9e3d704c246fd(l, lid0, t231, t239, x20, 2u32);
								}
								let t240: R<1>;
								let t241 = bits(&t231);
								if t241.count_ones() <= 2 {
									let t242 = core::mem::transmute::<R<1>, [u32; 16]>(x20);
									let mut t243 = [0u32; 16];
									let mut t244 = t241;
									while t244 != 0 {
										let j = t244.trailing_zeros() as usize;
										t244 &= t244 - 1;
										let t245 = i096e30986a79374c(l, lid0, splat(u32::MAX), x14, t242[j], 1u32);
										t243[j] = t245;
									}
									t240 = core::mem::transmute::<[u32; 16], R<1>>(t243);
								} else {
									let t246 = splat64(x14 as usize as u64);
									t240 = i5fc9e3d704c246fd(l, lid0, t231, t246, x20, 1u32);
								}
								let t247: R<1> = R([vsubq_u32(t240[0], t212[0])]);
								let t248 = splat64(arg0 as usize as u64);
								let t249 = i82db13a05fa554d4(l, lid0, t231, t248, t233, x41, t247);
								let t250: R<1> = R([t249[0]]);
								t230 = R([vbslq_u32(t231[0], t250[0], t230[0])]);
							}
							{
								t230 = R([vbslq_u32(t232[0], t23[0], t230[0])]);
							}
							let t251: R<1> = R([vmulq_u32(t202[0], x23[0])]);
							let t252: R<1> = R([vaddq_u32(t251[0], t205[0])]);
							let t253: R<1> = R([vmulq_u32(t205[0], t252[0])]);
							let t254: R<1> = R([vaddq_u32(t207[0], t253[0])]);
							let t255: R<1> = R([t254[0]]);
							let t256 = x40 + cat_w(t255, Z1);
							sta_u32(t256, t193, t230);
							let mut t257 = Z1;
							let t258: R<1> = R([vandq_u32(t193[0], x38[0])]);
							let t259: R<1> = R([vbicq_u32(t193[0], x38[0])]);
							{
								t257 = R([vbslq_u32(t258[0], t212[0], t257[0])]);
							}
							{
								t257 = R([vbslq_u32(t259[0], t23[0], t257[0])]);
							}
							let t260: R<1> = R([vmulq_u32(t202[0], x23[0])]);
							let t261 = splat(5u32);
							let t262: R<1> = R([vaddq_u32(t260[0], t261[0])]);
							let t263: R<1> = R([vmulq_u32(t205[0], t262[0])]);
							let t264: R<1> = R([vaddq_u32(t207[0], t263[0])]);
							let t265: R<1> = R([t264[0]]);
							let t266 = x40 + cat_w(t265, Z1);
							sta_u32(t266, t193, t257);
							let t267: R<1> = R([vmulq_u32(t202[0], x23[0])]);
							let t268: R<1> = R([vaddq_u32(t267[0], t16[0])]);
							let t269: R<1> = R([vmulq_u32(t205[0], t268[0])]);
							let t270: R<1> = R([vaddq_u32(t207[0], t269[0])]);
							let t271: R<1> = R([t270[0]]);
							let t272 = x40 + cat_w(t271, Z1);
							sta_u32(t272, t193, t23);
							let t273: R<1> = R([vmulq_u32(t202[0], x23[0])]);
							let t274 = splat(7u32);
							let t275: R<1> = R([vaddq_u32(t273[0], t274[0])]);
							let t276: R<1> = R([vmulq_u32(t205[0], t275[0])]);
							let t277: R<1> = R([vaddq_u32(t207[0], t276[0])]);
							let t278: R<1> = R([t277[0]]);
							let t279 = x40 + cat_w(t278, Z1);
							sta_u32(t279, t193, t23);
							let t280: R<1> = R([vandq_u32(t193[0], x38[0])]);
							if any(&t280) {
								let t281: R<2>;
								let t282 = bits(&t280);
								if t282.count_ones() <= 2 {
									let mut t283 = [0u32; 32];
									let mut t284 = t282;
									while t284 != 0 {
										let j = t284.trailing_zeros() as usize;
										t284 &= t284 - 1;
										let t285 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
										let t286: u64 = t285 as usize as u64;
										t283[j] = t286 as u32;
										t283[16 + j] = (t286 >> 32) as u32;
									}
									t281 = core::mem::transmute::<[u32; 32], R<2>>(t283);
								} else {
									let t287 = i23fa898e87babca6(l, lid0, t280, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									t281 = splat64(t287 as usize as u64);
								}
								let t288: R<1> = R([vshlq_u32(x21[0], vdupq_n_s32((28u32 & 31) as i32))]);
								let t289 = splat(2147483648u32);
								let t290: R<1> = R([vorrq_u32(t289[0], t288[0])]);
								let t291: R<1> = R([vaddq_u32(x23[0], t212[0])]);
								let t292: R<1> = R([vorrq_u32(t290[0], t291[0])]);
								let t293 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								ib9d5b216d719ee80(l, lid0, t280, arg0, x14, t34.as_ptr(), t281, x21, x39.as_mut_ptr() as *const u8, 0u32, x24, t293, t292);
							}
							live = R([vbicq_u32(live[0], t193[0])]);
						}
						if any(&live) {
							let t294 = splat(5u32);
							let t295: R<1> = R([vaddq_u32(t294[0], x21[0])]);
							let t296 = ix_on(live, t295);
							let t297 = arg1 as *const u32;
							let mut t298 = Z1;
							let t299 = words1(t296);
							t298 = ldj_u32(|j| t297.add(t299[j] as usize) as *const u8);
							let t300 = splat64(arg0 as usize as u64);
							x42 = i24e21c856eda1733(l, lid0, live, t300, t298);
							let t301 = addrs_w(x42, live);
							x43 = 0u32;
							let mut t302 = live;
							loop {
								let t303 = splat(x43);
								let t304: R<1> = R([vcltq_u32(t303[0], x24[0])]);
								t302 = R([vandq_u32(t302[0], t304[0])]);
								if !any(&t302) { break; }
								let t305 = i712f1501156371bd(l, lid0, t302, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, x43);
								let t306 = bits(&t302);
								if t306.count_ones() <= 2 {
									let t307 = core::mem::transmute::<R<2>, [u32; 32]>(x42);
									let t308 = core::mem::transmute::<R<1>, [u32; 16]>(x23);
									let t309 = core::mem::transmute::<R<2>, [u32; 32]>(t305);
									let mut t310 = t306;
									while t310 != 0 {
										let j = t310.trailing_zeros() as usize;
										t310 &= t310 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t307[16 + j] as u64) << 32 | t307[j] as u64) as usize as *const u8, t308[j], x43, ((t309[16 + j] as u64) << 32 | t309[j] as u64) as i64);
									}
								} else {
									let t311 = splat(x43);
									ieada0311f9031904(l, lid0, t302, x42, x23, t311, t305);
								}
								let t312: R<1> = R([vandq_u32(t302[0], live[0])]);
								let t313 = x43;
								x43 = x43.wrapping_add(1u32);
							}
							let t314: R<1> = R([vandq_u32(live[0], x26[0])]);
							if any(&t314) {
								let t315 = splat(4u32);
								let t316: R<1> = R([vmulq_u32(t315[0], x37[0])]);
								let t317: R<1> = R([vaddq_u32(t316[0], t184[0])]);
								let t318: R<1> = R([vmulq_u32(t315[0], t317[0])]);
								let t319 = splat(384u32);
								let t320: R<1> = R([vaddq_u32(t319[0], t318[0])]);
								let t321 = ix_on(t314, t320);
								let t322 = ld_u32(x16 as *const u8, t321, 1);
								let t323: R<1> = R([vsubq_u32(t39[0], t322[0])]);
								let t324 = bits(&t314);
								if t324.count_ones() <= 2 {
									let t325 = core::mem::transmute::<R<2>, [u32; 32]>(x42);
									let t326 = core::mem::transmute::<R<1>, [u32; 16]>(x23);
									let t327 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
									let t328 = core::mem::transmute::<R<1>, [u32; 16]>(t323);
									let mut t329 = t324;
									while t329 != 0 {
										let j = t329.trailing_zeros() as usize;
										t329 &= t329 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t325[16 + j] as u64) << 32 | t325[j] as u64) as usize as *const u8, t326[j], t327[j], ((t328[j] as usize).wrapping_mul(1) as u64) as i64);
									}
								} else {
									let t330 = cat_w(lo(t323), Z1);
									ieada0311f9031904(l, lid0, t314, x42, x23, x24, t330);
								}
							}
							i71ad8730d9fcc6f8(l, lid0, live, x42, x23, x36);
							let t331: R<1> = R([vandq_u32(live[0], x38[0])]);
							if any(&t331) {
								let t332: R<2>;
								let t333 = bits(&t331);
								if t333.count_ones() <= 2 {
									let mut t334 = [0u32; 32];
									let mut t335 = t333;
									while t335 != 0 {
										let j = t335.trailing_zeros() as usize;
										t335 &= t335 - 1;
										let t336 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
										let t337: u64 = t336 as usize as u64;
										t334[j] = t337 as u32;
										t334[16 + j] = (t337 >> 32) as u32;
									}
									t332 = core::mem::transmute::<[u32; 32], R<2>>(t334);
								} else {
									let t338 = i23fa898e87babca6(l, lid0, t331, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									t332 = splat64(t338 as usize as u64);
								}
								let t339 = i8989df5b0d0f9b80(l, lid0, t331, arg0, x14, x16, x37, x24, x20);
								let t340: R<1> = R([vcneq_u32(t339[0], t39[0])]);
								let t341: R<1> = R([vshlq_u32(x21[0], vdupq_n_s32((28u32 & 31) as i32))]);
								let t342 = splat(1u32);
								let t343: R<1> = R([vaddq_u32(x23[0], t342[0])]);
								let t344: R<1> = R([vorrq_u32(t341[0], t343[0])]);
								ib9d5b216d719ee80(l, lid0, t331, arg0, x14, t34.as_ptr(), t332, x21, x39.as_mut_ptr() as *const u8, 0u32, x24, t340, t344);
							}
							let t345: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x36[0]), vreinterpretq_s32_u32(t191[0]))]);
							let t346: R<1> = R([vandq_u32(x38[0], t345[0])]);
							let t347: R<1> = R([vandq_u32(live[0], t346[0])]);
							{
								let t348: R<2>;
								let t349 = bits(&t347);
								if t349.count_ones() <= 2 {
									let mut t350 = [0u32; 32];
									let mut t351 = t349;
									while t351 != 0 {
										let j = t351.trailing_zeros() as usize;
										t351 &= t351 - 1;
										let t352 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
										let t353: u64 = t352 as usize as u64;
										t350[j] = t353 as u32;
										t350[16 + j] = (t353 >> 32) as u32;
									}
									t348 = core::mem::transmute::<[u32; 32], R<2>>(t350);
								} else {
									let t354 = i23fa898e87babca6(l, lid0, t347, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									t348 = splat64(t354 as usize as u64);
								}
								let t355: R<2>;
								let t356 = bits(&t347);
								if t356.count_ones() <= 2 {
									let mut t357 = [0u32; 32];
									let mut t358 = t356;
									while t358 != 0 {
										let j = t358.trailing_zeros() as usize;
										t358 &= t358 - 1;
										let t359 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
										let t360: u64 = t359 as usize as u64;
										t357[j] = t360 as u32;
										t357[16 + j] = (t360 >> 32) as u32;
									}
									t355 = core::mem::transmute::<[u32; 32], R<2>>(t357);
								} else {
									let t361 = i23fa898e87babca6(l, lid0, t347, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									t355 = splat64(t361 as usize as u64);
								}
								let t362 = t355 + splat64(360u64);
								let t363 = lda_u32(t362, t347);
								i09ea9922e79d706e(l, lid0, t347, t348, t363, x21, x42, x23);
							}
						}
					}
				}
			}
		}
	}
}

/// `wv_owner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4560c54a33318fc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat64(x0 as usize as u64);
	let t1 = ie3f59bb709e17b41(l, lid0, live, t0, x1);
	let t2 = i432ee795c44c84ee(l, lid0, live, t1);
	let mut t3 = Z1;
	let t4: R<1> = R([vandq_u32(live[0], t2[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t2[0])]);
	{
		let t6 = splat(5u32);
		t3 = R([vbslq_u32(t4[0], t6[0], t3[0])]);
	}
	if any(&t5) {
		let t7: R<1>;
		let t8 = bits(&t5);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t10 = [0u32; 16];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = ic848a1b9e59e9e96(l, lid0, splat(u32::MAX), x0, t9[j]);
				t10[j] = t12;
			}
			t7 = core::mem::transmute::<[u32; 16], R<1>>(t10);
		} else {
			let t13 = splat64(x0 as usize as u64);
			t7 = ie3f59bb709e17b41(l, lid0, t5, t13, x1);
		}
		let t14: R<1>;
		let t15 = bits(&t5);
		if t15.count_ones() <= 2 {
			let t16 = core::mem::transmute::<R<1>, [u32; 16]>(t7);
			let mut t17 = [0u32; 16];
			let mut t18 = t15;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = id46bae68a696b38f(l, lid0, splat(u32::MAX), t16[j]);
				t17[j] = t19;
			}
			t14 = core::mem::transmute::<[u32; 16], R<1>>(t17);
		} else {
			t14 = if6b32ef2b360713a(l, lid0, t5, t7);
		}
		t3 = R([vbslq_u32(t5[0], t14[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `sk_sat_add`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic48619a771d6bc6f(l: &Launch, lid0: u32, k: R<1>, x0: u64, x1: u64) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	let t0: u64;
	if (((x0).wrapping_add(x1)) < (x0)) {
		t0 = 18446744073709551615u64;
	} else {
		t0 = x0.wrapping_add(x1);
	}
	res = t0;
	return res;
}

/// `delta_runs_cap`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic48bd467b4119623(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u64) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u64 = 0;
	let mut x4: u64 = 0;
	let mut x5: u64 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(344usize) as *const u32).read_unaligned();
	x3 = 0u64;
	x4 = x1;
	loop {
		if !(x3 < x4) { break; }
		x5 = x3.wrapping_add(x4.wrapping_sub(x3).wrapping_add(1u64).checked_div(2u64).unwrap_or(0));
		let t0 = i2d39d3493fc836ce(l, lid0, live, x0, x2, x5);
		if (((320u64).wrapping_add((t0).wrapping_sub(320u64))) <= (x1)) {
			x3 = x5;
		} else {
			x4 = x5.wrapping_sub(1u64);
		}
	}
	res = x3 as u32;
	return res;
}

/// `merge_seal_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic49bb9c94ce0fe8a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = if35e1a0d8dddc37a(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = if35e1a0d8dddc37a(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `rr_number`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic49c27649fa5046c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: &mut R<2>) -> R<1> {
	let [mut x4, mut x5, mut x8, mut x3_8, mut x3_12] = [Z1; 5];
	let [mut x6, mut x7, mut x3_0] = [Z2; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i35bdedd5006cfd63(l, lid0, live, x0, x1);
	let t1 = splat(44u32);
	let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t3[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5 = i276c671bf3c0fa59(l, lid0, live, x0, x1);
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
		let t12: R<1> = R([x4[0]]);
		let t13 = x3_0 + cat_w(t12, Z1);
		let t14 = lda_u8(t13, live);
		let t15 = splat(45i32 as u32);
		let t16: R<1> = R([vceqq_u32(t14[0], t15[0])]);
		x5 = R([vandq_u32(t11[0], t16[0])]);
		let t17: R<1> = R([vcltq_u32(x4[0], x3_12[0])]);
		let t18: R<1> = R([x4[0]]);
		let t19 = x3_0 + cat_w(t18, Z1);
		let t20 = lda_u8(t19, live);
		let t21: R<1> = R([vceqq_u32(t20[0], t15[0])]);
		let t22: R<1> = R([x4[0]]);
		let t23 = x3_0 + cat_w(t22, Z1);
		let t24 = lda_u8(t23, live);
		let t25 = splat(43i32 as u32);
		let t26: R<1> = R([vceqq_u32(t24[0], t25[0])]);
		let t27: R<1> = R([vorrq_u32(t21[0], t26[0])]);
		let t28: R<1> = R([vandq_u32(t17[0], t27[0])]);
		let t29: R<1> = R([vandq_u32(live[0], t28[0])]);
		{
			let t30 = x4;
			x4 = R([vsubq_u32(x4[0], t29[0])]);
		}
		let t31: R<1> = R([vceqq_u32(x4[0], x3_12[0])]);
		let t32: R<1> = R([vandq_u32(live[0], t31[0])]);
		{
			let t33 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t32[0], t33[0], res[0])]);
			live = R([vbicq_u32(live[0], t32[0])]);
		}
		if any(&live) {
			x6 = splat64(0u64);
			let mut t34 = Z2;
			let t35: R<1> = R([vandq_u32(live[0], x5[0])]);
			let t36: R<1> = R([vbicq_u32(live[0], x5[0])]);
			{
				let t37 = splat64(9223372036854775808u64);
				t34 = R(core::array::from_fn(|r| vbslq_u32(t35[0], t37[r], t34[r])));
			}
			{
				let t38 = splat64(9223372036854775807u64);
				t34 = R(core::array::from_fn(|r| vbslq_u32(t36[0], t38[r], t34[r])));
			}
			x7 = t34;
			let mut t39 = live;
			loop {
				let t40: R<1> = R([vcltq_u32(x4[0], x3_12[0])]);
				t39 = R([vandq_u32(t39[0], t40[0])]);
				if !any(&t39) { break; }
				let t41: R<1> = R([x4[0]]);
				let t42 = x3_0 + cat_w(t41, Z1);
				let t43 = lda_u8(t42, t39);
				let t44 = splat(48u32);
				x8 = R([vsubq_u32(t43[0], t44[0])]);
				let t45 = splat(9u32);
				let t46: R<1> = R([vcgtq_u32(x8[0], t45[0])]);
				let t47: R<1> = R([x8[0]]);
				let t48 = x7 - cat_w(t47, Z1);
				let t49 = splat(10u32);
				let (mut t50xl, mut t50xh, mut t50yl, mut t50yh) = ([0u32; 16], [0u32; 16], [0u32; 16], [0u32; 16]);
				vst1q_u32(t50xl.as_mut_ptr().add(0), t48[0]); vst1q_u32(t50xh.as_mut_ptr().add(0), t48[1]); vst1q_u32(t50yl.as_mut_ptr().add(0), t49[0]); vst1q_u32(t50yh.as_mut_ptr().add(0), Z);
				for j in 0..16 { let q = (((t50xh[j] as u64) << 32 | t50xl[j] as u64) as u64).checked_div(((t50yh[j] as u64) << 32 | t50yl[j] as u64) as u64).unwrap_or(0) as u64; t50xl[j] = q as u32; t50xh[j] = (q >> 32) as u32; }
				let t51: R<1> = R([vld1q_u32(t50xl.as_ptr().add(0))]);
				let t52: R<1> = R([vld1q_u32(t50xh.as_ptr().add(0))]);
				let t53 = cat_w(t51, t52);
				let t54 = lt64(t53, x6);
				let t55: R<1> = R([vorrq_u32(t46[0], t54[0])]);
				let t56: R<1> = R([vandq_u32(t39[0], t55[0])]);
				{
					let t57 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = R([vbslq_u32(t56[0], t57[0], res[0])]);
					live = R([vbicq_u32(live[0], t56[0])]);
				}
				let t58: R<1> = R([vandq_u32(t39[0], live[0])]);
				if any(&t58) {
					let t59 = x6 * splat64(10u64);
					let t60: R<1> = R([x8[0]]);
					let t61 = t59 + cat_w(t60, Z1);
					x6 = R(core::array::from_fn(|r| vbslq_u32(t58[0], t61[r], x6[r])));
				}
				let t62: R<1> = R([vandq_u32(t39[0], live[0])]);
				let t63 = splat(1u32);
				let t64: R<1> = R([vaddq_u32(x4[0], t63[0])]);
				let t65 = x4;
				x4 = t64;
				t39 = R([vandq_u32(t39[0], live[0])]);
			}
			if any(&live) {
				let mut t66 = Z2;
				let t67: R<1> = R([vandq_u32(live[0], x5[0])]);
				let t68: R<1> = R([vbicq_u32(live[0], x5[0])]);
				{
					let t69 = splat64(0u64) - x6;
					t66 = R(core::array::from_fn(|r| vbslq_u32(t67[0], t69[r], t66[r])));
				}
				{
					t66 = R(core::array::from_fn(|r| vbslq_u32(t68[0], x6[r], t66[r])));
				}
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = R(core::array::from_fn(|r| vbslq_u32(live[0], t66[r], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0].0[r])));
				let t70 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(live[0], t70[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `state_owner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4a258fd651f7426(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let [mut x3, mut x4_44, mut x4_48, mut x4_52] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x3[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = ie8835a0165756e3e(l, lid0, t0, x0, x3);
		let t4 = iota(0u32);
		let t5 = ix_on(t0, t4);
		x4_44 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44) as *const u8, t5, 80);
		let t6 = ix_on(t0, t4);
		x4_48 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48) as *const u8, t6, 80);
		let t7 = ix_on(t0, t4);
		x4_52 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(52) as *const u8, t7, 80);
		let t8: R<1> = R([vcgeq_u32(x2[0], x4_44[0])]);
		let t9: R<1> = R([vandq_u32(t0[0], t8[0])]);
		{
			let t10: R<1> = R([vcltq_u32(x2[0], x4_48[0])]);
			let mut t11 = Z1;
			let t12: R<1> = R([vandq_u32(t9[0], t10[0])]);
			let t13: R<1> = R([vbicq_u32(t9[0], t10[0])]);
			{
				t11 = R([vbslq_u32(t12[0], x3[0], t11[0])]);
			}
			{
				t11 = R([vbslq_u32(t13[0], t1[0], t11[0])]);
			}
			res = R([vbslq_u32(t9[0], t11[0], res[0])]);
			live = R([vbicq_u32(live[0], t9[0])]);
		}
		let t14: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t14) {
			x3 = x4_52;
		}
		let t15: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t16 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t16[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `k0_start`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4ce134b78e2f2de(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: R<1>, x4: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(x2);
	let t1: R<1> = R([vceqq_u32(x3[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		let t5 = splat((x0.wrapping_add((352u32.wrapping_add(4u32.wrapping_mul(x4)) as u64) as usize) as *const u32).read_unaligned());
		t2 = R([vbslq_u32(t3[0], t5[0], t2[0])]);
	}
	if any(&t4) {
		let t6: R<1>;
		let t7 = bits(&t4);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 16];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = iabd999a9a86e77a5(l, lid0, splat(u32::MAX), x1);
				t8[j] = t10;
			}
			t6 = core::mem::transmute::<[u32; 16], R<1>>(t8);
		} else {
			let t11 = iabd999a9a86e77a5(l, lid0, t4, x1);
			t6 = splat(t11);
		}
		let t12 = splat(9u32);
		let t13: R<1> = R([vmulq_u32(t12[0], x3[0])]);
		let t14 = splat(x4);
		let t15: R<1> = R([vaddq_u32(t13[0], t14[0])]);
		let t16 = splat(4u32);
		let t17: R<1> = R([vmulq_u32(t16[0], t15[0])]);
		let t18: R<1> = R([vaddq_u32(t6[0], t17[0])]);
		let t19 = ix_on(t4, t18);
		let t20 = ld_u32(x0 as *const u8, t19, 1);
		t2 = R([vbslq_u32(t4[0], t20[0], t2[0])]);
	}
	res = t2;
	return res;
}

/// `ukl_max`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic4e8f11043595ce3(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) < (x1)) {
		t0 = x1;
	} else {
		t0 = x0;
	}
	res = t0;
	return res;
}

/// `sk_clear_form`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic51006b3beebfbb2(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, x5: u32) {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut live = splat(u32::MAX);
	let t0: u32;
	if (((x3).wrapping_sub(x2)) >= (2u32)) {
		t0 = (x1.wrapping_add((x2.wrapping_add(1u32) as u64) as usize) as *const u8).read_unaligned() as u32;
	} else {
		t0 = 4294967295u32;
	}
	x6 = t0;
	if ((x6) == (1u32)) {
		x7 = x4;
		loop {
			let t1 = iota(x7);
			let t2 = splat(4096u32);
			let t3: R<1> = R([vcltq_u32(t1[0], t2[0])]);
			if !all(&t3) { break; }
			let t4 = Z1;
			let t5 = (x0.wrapping_add(2384usize) as *mut u32).add(x7 as usize);
			vst1q_u32(t5.add(0), t4[0]);
			x7 = x7.wrapping_add(x5);
		}
		let mut t6 = live;
		loop {
			let t7 = iota(x7);
			let t8 = splat(4096u32);
			let t9: R<1> = R([vcltq_u32(t7[0], t8[0])]);
			t6 = R([vandq_u32(t6[0], t9[0])]);
			if !any(&t6) { break; }
			let t10 = Z1;
			let t11 = (x0.wrapping_add(2384usize) as *mut u32).add(x7 as usize);
			if all(&t6) {
				vst1q_u32(t11.add(0), t10[0]);
			} else {
				stj_u32(t6, t10, |j| t11.add(j) as *mut u8);
			}
			let t12: R<1> = R([vandq_u32(t6[0], live[0])]);
			x7 = x7.wrapping_add(x5);
		}
	}
	if ((x6) == (3u32)) {
		x8 = x4;
		loop {
			let t13 = iota(x8);
			let t14 = splat(8192u32);
			let t15: R<1> = R([vcltq_u32(t13[0], t14[0])]);
			if !all(&t15) { break; }
			let t16 = Z1;
			let t17 = (x0.wrapping_add(51536usize) as *mut u32).add(x8 as usize);
			vst1q_u32(t17.add(0), t16[0]);
			x8 = x8.wrapping_add(x5);
		}
		let mut t18 = live;
		loop {
			let t19 = iota(x8);
			let t20 = splat(8192u32);
			let t21: R<1> = R([vcltq_u32(t19[0], t20[0])]);
			t18 = R([vandq_u32(t18[0], t21[0])]);
			if !any(&t18) { break; }
			let t22 = Z1;
			let t23 = (x0.wrapping_add(51536usize) as *mut u32).add(x8 as usize);
			if all(&t18) {
				vst1q_u32(t23.add(0), t22[0]);
			} else {
				stj_u32(t18, t22, |j| t23.add(j) as *mut u8);
			}
			let t24: R<1> = R([vandq_u32(t18[0], live[0])]);
			x8 = x8.wrapping_add(x5);
		}
	}
}

/// `replace_rows_header_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic55eff0582db80ef(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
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
		if ((((((arg2.wrapping_add(32usize) as *const u32).read_unaligned()).wrapping_shr((0u32) as u32)) & (1u32))) != 0) {
			let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t13: *const u8 = t12.wrapping_add((((arg2.wrapping_add(8usize) as *const u64).read_unaligned() as u32) as u64) as usize);
			iab393d33c61eec29(l, lid0, live, t11, t13);
			let t14 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t15 = i063dfadfd87d1465(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ia76c3198d4ef67f3(l, lid0, live, t14, (t15.wrapping_add(24usize) as *const u64).read_unaligned());
		}
	}
}

/// `ord_place`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic59facdea39563b0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, x5: u32) -> R<1> {
	let mut x6: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15] = [Z1; 9];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = x4.wrapping_mul(16u32);
	let t0 = iota(x5);
	let t1 = splat(x6);
	let mut t2x = [0u32; 16];
	let mut t2y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t2x.as_mut_ptr().add(16 * r), t0[r]); vst1q_u32(t2y.as_mut_ptr().add(16 * r), t1[r]); }
	for j in 0..16 { t2x[j] = (t2x[j] as u32).checked_div(t2y[j] as u32).unwrap_or(0) as u32; }
	let t3: R<1> = R([vld1q_u32(t2x.as_ptr().add(0))]);
	let t4 = splat(x6);
	x7 = R([vmulq_u32(t3[0], t4[0])]);
	let t5 = splat(x4);
	let mut t6x = [0u32; 16];
	let mut t6y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t6x.as_mut_ptr().add(16 * r), t0[r]); vst1q_u32(t6y.as_mut_ptr().add(16 * r), t5[r]); }
	for j in 0..16 { t6x[j] = (t6x[j] as u32).checked_div(t6y[j] as u32).unwrap_or(0) as u32; }
	let t7: R<1> = R([vld1q_u32(t6x.as_ptr().add(0))]);
	let t8 = splat(x4);
	x8 = R([vmulq_u32(t7[0], t8[0])]);
	let t9: R<1>;
	if (4u32) == 4u32 && ((x5.wrapping_mul(4u32).wrapping_add(x2)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t10 = (x1 as *const u8).add((x5.wrapping_mul(4u32).wrapping_add(x2) as usize) * 1);
		t9 = R(core::array::from_fn(|r| vld1q_u32((t10 as *const u32).add(16 * r))));
	} else {
		let mut t11 = Z1;
		if ((x5.wrapping_mul(4u32).wrapping_add(x2)) as u64) + 15 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t12 = (x1 as *const u8).add((x5.wrapping_mul(4u32).wrapping_add(x2) as usize) * 1);
			let t13 = (4u32 as usize) * 1;
			t11 = ldj_u32(|j| t12.add(j * t13) as *const u8);
		} else {
			let t14: R<1> = R([vmlaq_u32(vdupq_n_u32(x5.wrapping_mul(4u32).wrapping_add(x2)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t15 = ix_on(live, t14);
			t11 = ld_u32(x1 as *const u8, t15, 1);
		}
		t9 = t11;
	}
	x9 = t9;
	let t16: R<1> = R([vsubq_u32(t0[0], x8[0])]);
	x10 = R([vaddq_u32(x7[0], t16[0])]);
	let t17 = splat(x3);
	let t18: R<1> = R([vsubq_u32(t17[0], x7[0])]);
	let t19 = splat(x6);
	let t20: R<1> = R([vcltq_u32(t18[0], t19[0])]);
	let mut t21 = Z1;
	let t22: R<1> = R([vandq_u32(live[0], t20[0])]);
	let t23: R<1> = R([vbicq_u32(live[0], t20[0])]);
	{
		let t24 = splat(x3);
		t21 = R([vbslq_u32(t22[0], t24[0], t21[0])]);
	}
	{
		let t25 = splat(x6);
		let t26: R<1> = R([vaddq_u32(x7[0], t25[0])]);
		t21 = R([vbslq_u32(t23[0], t26[0], t21[0])]);
	}
	x11 = t21;
	x12 = x7;
	let mut t27 = live;
	loop {
		let t28: R<1> = R([vcltq_u32(x12[0], x11[0])]);
		t27 = R([vandq_u32(t27[0], t28[0])]);
		if !any(&t27) { break; }
		let mut t29 = Z1;
		let t30: R<1> = R([vceqq_u32(x12[0], x8[0])]);
		let t31: R<1> = R([vandq_u32(t27[0], t30[0])]);
		if any(&t31) {
			t29 = R([vorrq_u32(t29[0], t31[0])]);
		}
		let t32: R<1> = R([vbicq_u32(vandq_u32(t27[0], live[0]), t29[0])]);
		if any(&t32) {
			x13 = x12;
			let t33: R<1> = R([vsubq_u32(x11[0], x12[0])]);
			let t34 = splat(x4);
			let t35: R<1> = R([vcltq_u32(t33[0], t34[0])]);
			let mut t36 = Z1;
			let t37: R<1> = R([vandq_u32(t32[0], t35[0])]);
			let t38: R<1> = R([vbicq_u32(t32[0], t35[0])]);
			{
				t36 = R([vbslq_u32(t37[0], x11[0], t36[0])]);
			}
			{
				let t39 = splat(x4);
				let t40: R<1> = R([vaddq_u32(x12[0], t39[0])]);
				t36 = R([vbslq_u32(t38[0], t40[0], t36[0])]);
			}
			x14 = t36;
			let mut t41 = t32;
			loop {
				let t42: R<1> = R([vcltq_u32(x13[0], x14[0])]);
				t41 = R([vandq_u32(t41[0], t42[0])]);
				if !any(&t41) { break; }
				let t43: R<1> = R([vaddq_u32(x13[0], x14[0])]);
				x15 = R([vshlq_u32(t43[0], vdupq_n_s32(-1))]);
				let t44 = splat(4u32);
				let t45: R<1> = R([vmulq_u32(t44[0], x15[0])]);
				let t46 = splat(x2);
				let t47: R<1> = R([vaddq_u32(t46[0], t45[0])]);
				let t48 = ix_on(t41, t47);
				let t49 = ld_u32(x1 as *const u8, t48, 1);
				let t50 = i253e0dd0264d720e(l, lid0, t41, x0, t49, x9);
				let t51: R<1> = R([vandq_u32(t41[0], t50[0])]);
				{
					let t52 = splat(1u32);
					let t53: R<1> = R([vaddq_u32(x15[0], t52[0])]);
					x13 = R([vbslq_u32(t51[0], t53[0], x13[0])]);
				}
				let t54: R<1> = R([vbicq_u32(t41[0], t50[0])]);
				{
					x14 = R([vbslq_u32(t54[0], x15[0], x14[0])]);
				}
			}
			let t55: R<1> = R([vsubq_u32(x13[0], x12[0])]);
			let t56: R<1> = R([vaddq_u32(x10[0], t55[0])]);
			x10 = R([vbslq_u32(t32[0], t56[0], x10[0])]);
		}
		let t57: R<1> = R([vandq_u32(t27[0], live[0])]);
		let t58 = splat(x4);
		let t59: R<1> = R([vaddq_u32(x12[0], t58[0])]);
		x12 = R([vbslq_u32(t57[0], t59[0], x12[0])]);
	}
	res = x10;
	return res;
}

/// `plan_order_order_items_n`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5b2a7800ead58d5(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	if (((x2.wrapping_add(80usize) as *const u64).read_unaligned()) != (0u64)) {
		let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		res = (t0.wrapping_add(320usize) as *const u32).read_unaligned();
		return res;
	}
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = (t1.wrapping_add(452usize) as *const u32).read_unaligned();
	return res;
}

/// `px_word`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5c4b77ac9088e54(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i0bd1cdfa0cb3bdb2(l, lid0, live, x1);
	res = (x0.wrapping_add((t0.wrapping_add(4u32).wrapping_add(4u32.wrapping_mul(5u32.wrapping_mul(x2).wrapping_add(x3))) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `st_adds`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5dbd219deeb38f0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `sk_vput`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5de1b2bef998174(l: &Launch, lid0: u32, x0: *const u8, mut x1: u32, mut x2: u64) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	loop {
		if !(x2 >= 128u64) { break; }
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
		(x0.wrapping_add((t0 as u64) as usize) as *mut u8).write_unaligned((x2 | 128u64) as u8);
		x2 = x2.wrapping_shr(7u64 as u32);
	}
	let t1 = x1;
	x1 = x1.wrapping_add(1u32);
	(x0.wrapping_add((t1 as u64) as usize) as *mut u8).write_unaligned(x2 as u8);
	res = x1;
	return res;
}

/// `rr_of`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5ea95a42490b92f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u64, x2: *const u8, x3: u64, x4: u64, x5: *const u8, x6: *const u8) -> [u8; 176] {
	let mut x7 = [0u8; 176];
	let mut live = k;
	let mut res: [u8; 176] = [0u8; 176];
	if !any(&live) { return res; }
	((x7.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x0.wrapping_add(x1 as usize));
	((x7.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(x2.wrapping_add(x3 as usize));
	((x7.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(x5);
	((x7.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(x6);
	((x7.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(0u64 as u64 as usize as *const u8);
	let t0: *const u8 = ((x7.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const *const u8).read_unaligned();
	ife3eae1a980f51a3(l, lid0, live, t0, x4, (x7.as_mut_ptr() as *const u8).wrapping_add(40usize));
	res = ((x7.as_mut_ptr() as *const u8) as *const [u8; 176]).read_unaligned();
	return res;
}

/// `rr_lang_names`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic639b04a99bb38ef(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(332usize) as *const u32).read_unaligned();
	return res;
}

/// `ic_line`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6522407b9f492f1(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<2>) -> R<2> {
	let [mut x2, mut x3] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	let t0: R<1> = R([x1[0]]);
	let t1: R<1> = R([x0[0]]);
	let t2: R<1> = R([t0[0]]);
	x2 = cat_w(t1, Z1) * cat_w(t2, Z1);
	let t3 = sar64(x1, 32i64 as u32);
	let t4: R<1> = R([x0[0]]);
	x3 = cat_w(t4, Z1) * t3;
	let t5 = shl64(x3, 16u64 as u32);
	let t6 = shr64(x2, 16u64 as u32);
	res = t5 + t6;
	return res;
}

/// `wave_seed_seed_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic69c0d4c4e44bc2c(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let [mut x16, mut x17, mut x18, mut x19] = [Z1; 4];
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
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x14 = (arg2.wrapping_add(8usize) as *const u32).read_unaligned();
		x15 = i50f14941f585e4f8(l, lid0, live, x13);
		let t11 = splat64(x13 as usize as u64);
		let t12 = Z1;
		x16 = i5eb6b67aede8ef98(l, lid0, live, t11, t0, t12);
		x18 = t12;
		x19 = t12;
		if ((x14) == (0u32)) {
			x20 = (x11.wrapping_add(500usize) as *const u32).read_unaligned();
			let t13 = splat(x20);
			let mut t14x = [0u32; 16];
			let mut t14y = [0u32; 16];
			for r in 0..1 { vst1q_u32(t14x.as_mut_ptr().add(16 * r), t0[r]); vst1q_u32(t14y.as_mut_ptr().add(16 * r), t13[r]); }
			for j in 0..16 { t14x[j] = (t14x[j] as u32).checked_rem(t14y[j] as u32).unwrap_or(0) as u32; }
			let t15: R<1> = R([vld1q_u32(t14x.as_ptr().add(0))]);
			x17 = i18020c1d9e92c5db(l, lid0, live, x11, 500u32, t15);
			let t16 = splat(x20);
			let mut t17x = [0u32; 16];
			let mut t17y = [0u32; 16];
			for r in 0..1 { vst1q_u32(t17x.as_mut_ptr().add(16 * r), t0[r]); vst1q_u32(t17y.as_mut_ptr().add(16 * r), t16[r]); }
			for j in 0..16 { t17x[j] = (t17x[j] as u32).checked_div(t17y[j] as u32).unwrap_or(0) as u32; }
			x18 = R([vld1q_u32(t17x.as_ptr().add(0))]);
		} else {
			if ((x14) == (1u32)) {
				x17 = i18020c1d9e92c5db(l, lid0, live, x11, 512u32, t0);
			} else {
				if ((x14) == (2u32)) {
					let t18 = i59cd80ad08d379e9(l, lid0, live, x11, x12);
					let t19 = iota(x10.wrapping_add(t18));
					x17 = i18020c1d9e92c5db(l, lid0, live, x11, 520u32, t19);
				} else {
					x21 = (x11.wrapping_add(528usize) as *const u32).read_unaligned();
					let t20 = splat(x21);
					let mut t21x = [0u32; 16];
					let mut t21y = [0u32; 16];
					for r in 0..1 { vst1q_u32(t21x.as_mut_ptr().add(16 * r), t0[r]); vst1q_u32(t21y.as_mut_ptr().add(16 * r), t20[r]); }
					for j in 0..16 { t21x[j] = (t21x[j] as u32).checked_rem(t21y[j] as u32).unwrap_or(0) as u32; }
					let t22: R<1> = R([vld1q_u32(t21x.as_ptr().add(0))]);
					x17 = i18020c1d9e92c5db(l, lid0, live, x11, 528u32, t22);
					let t23: R<1>;
					if (((x12.wrapping_add(352usize) as *const u32).read_unaligned()) != (0u32)) {
						let t24 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						let t25 = splat(x21);
						let mut t26x = [0u32; 16];
						let mut t26y = [0u32; 16];
						for r in 0..1 { vst1q_u32(t26x.as_mut_ptr().add(16 * r), t0[r]); vst1q_u32(t26y.as_mut_ptr().add(16 * r), t25[r]); }
						for j in 0..16 { t26x[j] = (t26x[j] as u32).checked_div(t26y[j] as u32).unwrap_or(0) as u32; }
						let t27: R<1> = R([vld1q_u32(t26x.as_ptr().add(0))]);
						let t28 = splat(4u32);
						let t29: R<1> = R([vmulq_u32(t28[0], t27[0])]);
						let t30 = splat(384u32);
						let t31: R<1> = R([vaddq_u32(t30[0], t29[0])]);
						let t32 = ix_on(live, t31);
						t23 = ld_u32(t24 as *const u8, t32, 1);
					} else {
						let t33 = splat(x21);
						let mut t34x = [0u32; 16];
						let mut t34y = [0u32; 16];
						for r in 0..1 { vst1q_u32(t34x.as_mut_ptr().add(16 * r), t0[r]); vst1q_u32(t34y.as_mut_ptr().add(16 * r), t33[r]); }
						for j in 0..16 { t34x[j] = (t34x[j] as u32).checked_div(t34y[j] as u32).unwrap_or(0) as u32; }
						t23 = R([vld1q_u32(t34x.as_ptr().add(0))]);
					}
					x18 = t23;
					let t35 = splat(8u32);
					let t36: R<1> = R([vmulq_u32(t35[0], x18[0])]);
					let t37 = splat(1u32);
					let t38: R<1> = R([vaddq_u32(t36[0], t37[0])]);
					let t39 = splat(4u32);
					let t40: R<1> = R([vmulq_u32(t39[0], t38[0])]);
					let t41 = splat(480u32);
					let t42: R<1> = R([vaddq_u32(t41[0], t40[0])]);
					let t43 = ix_on(live, t42);
					x19 = ld_u32(x12 as *const u8, t43, 1);
				}
			}
		}
		x22 = 0u32;
		loop {
			if !(x22 < x15) { break; }
			let t44 = splat(4u32.wrapping_mul(x22));
			let t45: R<1> = R([vaddq_u32(x16[0], t44[0])]);
			let t46 = words1(t45);
			stj_u32(live, t12, |j| (x13 as *mut u8).add(t46[j] as usize * 1));
			let t47 = x22;
			x22 = x22.wrapping_add(1u32);
		}
		let t48: R<1> = R([vaddq_u32(x16[0], t12[0])]);
		let t49 = words1(t48);
		stj_u32(live, x17, |j| (x13 as *mut u8).add(t49[j] as usize * 1));
		let t50 = splat(4u32);
		let t51: R<1> = R([vaddq_u32(x16[0], t50[0])]);
		let t52 = words1(t51);
		stj_u32(live, x18, |j| (x13 as *mut u8).add(t52[j] as usize * 1));
		let t53 = splat(8u32);
		let t54: R<1> = R([vaddq_u32(x16[0], t53[0])]);
		let t55 = splat(1u32);
		let t56 = words1(t54);
		stj_u32(live, t55, |j| (x13 as *mut u8).add(t56[j] as usize * 1));
		if ((x15) > (4u32)) {
			let t57 = splat(16u32);
			let t58: R<1> = R([vaddq_u32(x16[0], t57[0])]);
			let t59 = words1(t58);
			stj_u32(live, x19, |j| (x13 as *mut u8).add(t59[j] as usize * 1));
		}
	}
}

/// `ukl_atomic_load`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6a60a85d1b7b2a5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0 as *const u32).read_unaligned();
	return res;
}

/// `sk_atomic_less`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6cf0ad741cf116b(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: R<1>) {
	let [mut x2, mut x3] = [Z1; 2];
	let mut x1 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let t0: R<1> = R([vshlq_n_u32::<2>(x0i[0])]);
	let t1: R<1> = R([vshrq_n_u32::<30>(x0i[0])]);
	let t2 = cat_w(t0, t1);
	let t3 = splat64(x0b as usize as u64) + t2;
	x1 = cat_w(lo(t3), hi(t3));
	x2 = lda_u32(x1, live);
	let mut t4 = live;
	loop {
		let t5 = Z1;
		let t6: R<1> = R([vcneq_u32(x2[0], t5[0])]);
		t4 = R([vandq_u32(t4[0], t6[0])]);
		if !any(&t4) { break; }
		let t7 = splat(1u32);
		let t8: R<1> = R([vsubq_u32(x2[0], t7[0])]);
		x3 = i7de927e637aaac8c(l, lid0, t4, x1, x2, t8);
		let t9: R<1> = R([vceqq_u32(x3[0], x2[0])]);
		let t10: R<1> = R([vandq_u32(t4[0], t9[0])]);
		{
			live = R([vbicq_u32(live[0], t10[0])]);
		}
		let t11: R<1> = R([vandq_u32(t4[0], live[0])]);
		if any(&t11) {
			x2 = x3;
		}
		let t12: R<1> = R([vandq_u32(t4[0], live[0])]);
		t4 = R([vandq_u32(t4[0], live[0])]);
	}
}

/// `sk_byte`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6e841ff9eba1675(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 24);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t3, 24);
	let t5: R<1> = R([vcgeq_u32(t2[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	if any(&t6) {
		let t7 = splat(if 0i32 != 0 { 1 } else { 0 });
		let t8 = words1(t0);
		stj_u8(t6, t7, |j| (x0b.wrapping_add(16u64 as usize) as *mut u8).add(t8[j] as usize * 24));
		let t9 = splat(0u8 as u32);
		res = R([vbslq_u32(t6[0], t9[0], res[0])]);
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x0b as *const u8, t10, 24);
		let t12 = ix_on(live, t0);
		let t13 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t12, 24);
		let t14 = t13;
		let t15 = splat(1u32);
		let t16: R<1> = R([vaddq_u32(t13[0], t15[0])]);
		let t17 = words1(t0);
		stj_u32(live, t16, |j| (x0b.wrapping_add(8u64 as usize) as *mut u8).add(t17[j] as usize * 24));
		let t18: R<1> = R([t14[0]]);
		let t19 = t11 + cat_w(t18, Z1);
		let t20 = lda_u8(t19, live);
		res = R([vbslq_u32(live[0], t20[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `parts_get`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7474d6b40a5db1b(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> i64 {
	let mut live = splat(u32::MAX);
	let mut res: i64 = 0;
	res = (x0.wrapping_add((336u32.wrapping_add(8u32.wrapping_mul(x1)) as u64) as usize) as *const i64).read_unaligned();
	return res;
}

/// `consolidate_encsum_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic748a670f9e40a07(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i3a552e4c8260414d(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i3a552e4c8260414d(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ukl_sg_shuffle_xor`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic75f83983a7ac625(l: &Launch, lid0: u32, x0: R<1>, x1: u32) -> R<1> {
	let mut live = splat(u32::MAX);
	let mut res = Z1;
	let t0 = core::mem::transmute::<R<1>, [u32; 16]>(x0);
	let t1 = splat(x1 & 15u32);
	let t2 = core::mem::transmute::<R<1>, [u32; 16]>(t1);
	let mut t3 = [0u32; 16];
	for j in 0..16 { let v: u32 = match Some((j ^ t2[j] as usize) & 15) { Some(s) if (65535u32 >> s) & 1 != 0 => t0[s], Some(_) if !false => 0, _ => 0 }; t3[j] = v; }
	res = core::mem::transmute::<[u32; 16], R<1>>(t3);
	return res;
}

/// `ch_view_arity`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic77ae4622f2e0427(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) == (0u32)) {
		t0 = 5u32;
	} else {
		let mut t1: bool = x0 == 2u32;
		if !t1 {
			t1 = x0 == 3u32;
		}
		let t2: u32;
		if t1 {
			t2 = 4u32;
		} else {
			t2 = 3u32;
		}
		t0 = t2;
	}
	res = t0;
	return res;
}

/// `merge_segments_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic78a891038e63f1f(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		i81f5ffec6deb2dde(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x10);
	}
}

/// `ukl_atomic_cas`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic79e5f9823173c29(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let mut t0 = [0u32; 16];
	let t1 = core::mem::transmute::<R<1>, [u32; 16]>(live);
	for j in 0..16 { if t1[j] != 0 { t0[j] = AtomicU32::from_ptr(x0 as *mut u32).compare_exchange(x1 as u32, x2 as u32, Relaxed, Relaxed).unwrap_or_else(|x| x) as u32; } }
	return res;
}

/// `rel_continue_far`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7a97ec65ebd02c0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: u32, x3: u32, x4: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(8u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2 = splat(x4);
	let t3 = words1(t1);
	stj_u32(live, t2, |j| (x0 as *mut u8).add(t3[j] as usize * 1));
	let t4 = splat(208u32);
	let t5: R<1> = R([vaddq_u32(x1[0], t4[0])]);
	let t6 = splat(x2);
	let t7 = words1(t5);
	stj_u32(live, t6, |j| (x0 as *mut u8).add(t7[j] as usize * 1));
	let t8 = splat(144u32);
	let t9: R<1> = R([vaddq_u32(x1[0], t8[0])]);
	let t10 = splat64((x3 as i64) as u64);
	let t11 = words1(t9);
	stj_u64(live, t10, |j| (x0 as *mut u8).add(t11[j] as usize * 1));
	let t12 = splat(4u32);
	let t13: R<1> = R([vaddq_u32(x1[0], t12[0])]);
	let t14 = ix_on(live, t13);
	let t15 = ld_u32(x0 as *const u8, t14, 1);
	let t16 = splat(82u32);
	let t17: R<1> = R([vorrq_u32(t15[0], t16[0])]);
	let t18 = words1(t13);
	stj_u32(live, t17, |j| (x0 as *mut u8).add(t18[j] as usize * 1));
}

/// `fx_runs`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7abe6beb690d881(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> *const u8 {
    let a0: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a1: u32 = (x1.wrapping_add(32usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	let t0: u32 = (a0.wrapping_add((a1.wrapping_add(x2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	res = i23fa898e87babca6(l, lid0, live, x0, t0);
	return res;
}

/// `drop_parts_drop_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7b9d6ba740827b6(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `st_op`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic848a1b9e59e9e96(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `rr_extra`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic8561217ef64f226(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i5b3cdf1b7f03a38b(l, lid0, live, x0, x1);
	let t1 = splat(2147483648u32);
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	let t3 = Z1;
	res = R([vcneq_u32(t2[0], t3[0])]);
	return res;
}

/// `state_live`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic8804ddb89aa1363(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	x3 = i44227a70812e0d62(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4 = i134db8613b1ab0de(l, lid0, t2, x0, x3);
		let t5 = i53f84efd37c87b54(l, lid0, t2, x0, x1, x3, t4.as_ptr() as *const u8, 0u32, x2);
		t3 = R([vbslq_u32(t2[0], t5[0], t3[0])]);
	}
	res = t3;
	return res;
}

/// `merge_xpasses_more`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9362513f1dc6773(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> bool {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: bool = false;
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	let t0 = i25387e31e9d877d6(l, lid0, splat(u32::MAX), arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, splat(u32::MAX), t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, splat(u32::MAX), t2.as_ptr());
	if t3 {
		res = 0i32 != 0;
		return res;
	}
	let t4 = i31094903b6b44f74(l, lid0, splat(u32::MAX), t2.as_ptr());
	x9 = i0ae9de9c8bf4cb17(l, lid0, (t2.as_ptr() as *const *const u8).read_unaligned(), 24u32, t4);
	let t5 = i7e18a80d14e51ea7(l, lid0, splat(u32::MAX), t0.as_ptr());
	let t6 = i7e18a80d14e51ea7(l, lid0, splat(u32::MAX), t0.as_ptr());
	let t7 = ibb398414e703c345(l, lid0, splat(u32::MAX), t2.as_ptr());
	let t8: u32 = (t5.as_ptr() as *const u32).read_unaligned().wrapping_add((t6.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t7);
	x10 = i0ae9de9c8bf4cb17(l, lid0, (t2.as_ptr() as *const *const u8).read_unaligned(), 32u32, t8);
	let mut t9: bool = x9;
	if !t9 {
		t9 = x10;
	}
	res = t9;
	return res;
}

/// `k0_pass_header_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9b2a2b6cf15b18b(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `packed_col`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9c37b461257cb30(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	let t0 = idbd574e8f70b9cd0(l, lid0, live, x0, 32u32, 8u32);
	res = x0.wrapping_add((t0 as u64) as usize).wrapping_add((x1.wrapping_mul(136u32) as u64) as usize);
	return res;
}

/// `refs_header_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9c5ec104d5cbdcc(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `uglycl_gate_run_items_n`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9d4602055362e9e(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `wave_semi_write_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica245970ff3bda1a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i4a95e9a6969dccb9(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i4a95e9a6969dccb9(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `replace_rows_replace_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica3ff0eca2c6c8fd(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i51499d663f91626f(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i51499d663f91626f(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `chains_count_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica867274030da435(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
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
		let t11: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_add(1u32).wrapping_mul(16u32).wrapping_add(2528u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(16u32))]);
		let t12 = cat_w(lo(t11), Z1);
		let t13 = i33e515bd44c9eac0(l, lid0, live, arg5, 11u32, t12);
		let t14: R<1> = R([vmvnq_u32(t13[0])]);
		let t15: R<1> = R([vandq_u32(live[0], t14[0])]);
		{
			live = R([vbicq_u32(live[0], t15[0])]);
		}
		if any(&live) {
			let t16 = ieaa5bd40351b21de(l, lid0, live, arg0, arg2);
			let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			i2a6a1dc09c04b4c6(l, lid0, live, t16.as_ptr(), t17, x10);
		}
	}
}

/// `po_joins`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icacde6612e70b88c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z1;
	x3 = id365912a2b789ec8(l, lid0, live, x0, x1b, x1i, x2);
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 64);
	let t3 = i3101405974d17494(l, lid0, live, t2, 26u32);
	let t4 = ne64(x3, t3);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	let mut t6: R<1> = t4;
	if any(&t5) {
		let t7 = ix_on(t5, t0);
		let t8 = ld_u64(x1b as *const u8, t7, 64);
		let t9: R<2>;
		let t10 = bits(&t5);
		if t10.count_ones() <= 2 {
			let t11 = core::mem::transmute::<R<2>, [u32; 32]>(t8);
			let mut t12 = [0u32; 32];
			let mut t13 = t10;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), ((t11[16 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, 25u32);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[16 + j] = (t15 >> 32) as u32;
			}
			t9 = core::mem::transmute::<[u32; 32], R<2>>(t12);
		} else {
			t9 = i3101405974d17494(l, lid0, t5, t8, 25u32);
		}
		let t16 = ne64(x3, t9);
		t6 = R([vbslq_u32(t5[0], t16[0], t6[0])]);
	}
	let t17: R<1> = R([vandq_u32(live[0], t6[0])]);
	let mut t18: R<1> = t6;
	if any(&t17) {
		let t19 = ix_on(t17, t0);
		let t20 = ld_u64(x1b as *const u8, t19, 64);
		let t21: R<2>;
		let t22 = bits(&t17);
		if t22.count_ones() <= 2 {
			let t23 = core::mem::transmute::<R<2>, [u32; 32]>(t20);
			let mut t24 = [0u32; 32];
			let mut t25 = t22;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), ((t23[16 + j] as u64) << 32 | t23[j] as u64) as usize as *const u8, 27u32);
				let t27: u64 = t26 as u64;
				t24[j] = t27 as u32;
				t24[16 + j] = (t27 >> 32) as u32;
			}
			t21 = core::mem::transmute::<[u32; 32], R<2>>(t24);
		} else {
			t21 = i3101405974d17494(l, lid0, t17, t20, 27u32);
		}
		let t28 = ne64(x3, t21);
		t18 = R([vbslq_u32(t17[0], t28[0], t18[0])]);
	}
	res = t18;
	return res;
}

/// `kill_place`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icaddf96784b4e1cc(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<1>, x3: R<1>, x4: R<1>, x5: u32) -> R<1> {
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15] = [Z1; 10];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	x6 = R([vmulq_u32(x4[0], t0[0])]);
	let t1 = iota(x5);
	let mut t2x = [0u32; 16];
	let mut t2y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t2x.as_mut_ptr().add(16 * r), t1[r]); vst1q_u32(t2y.as_mut_ptr().add(16 * r), x6[r]); }
	for j in 0..16 { t2x[j] = (t2x[j] as u32).checked_div(t2y[j] as u32).unwrap_or(0) as u32; }
	let t3: R<1> = R([vld1q_u32(t2x.as_ptr().add(0))]);
	x7 = R([vmulq_u32(t3[0], x6[0])]);
	let mut t4x = [0u32; 16];
	let mut t4y = [0u32; 16];
	for r in 0..1 { vst1q_u32(t4x.as_mut_ptr().add(16 * r), t1[r]); vst1q_u32(t4y.as_mut_ptr().add(16 * r), x4[r]); }
	for j in 0..16 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	let t5: R<1> = R([vld1q_u32(t4x.as_ptr().add(0))]);
	x8 = R([vmulq_u32(t5[0], x4[0])]);
	let t6: R<1> = R([vmlaq_u32(vdupq_n_u32(x5.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
	let t7: R<1> = R([vaddq_u32(x2[0], t6[0])]);
	let t8: R<1> = R([t7[0]]);
	let t9 = x1 + cat_w(t8, Z1);
	x9 = lda_u32(t9, live);
	let t10: R<1> = R([vsubq_u32(t1[0], x8[0])]);
	x10 = R([vaddq_u32(x7[0], t10[0])]);
	let t11: R<1> = R([vsubq_u32(x3[0], x7[0])]);
	let t12: R<1> = R([vcltq_u32(t11[0], x6[0])]);
	let mut t13 = Z1;
	let t14: R<1> = R([vandq_u32(live[0], t12[0])]);
	let t15: R<1> = R([vbicq_u32(live[0], t12[0])]);
	{
		t13 = R([vbslq_u32(t14[0], x3[0], t13[0])]);
	}
	{
		let t16: R<1> = R([vaddq_u32(x7[0], x6[0])]);
		t13 = R([vbslq_u32(t15[0], t16[0], t13[0])]);
	}
	x11 = t13;
	x12 = x7;
	let mut t17 = live;
	loop {
		let t18: R<1> = R([vcltq_u32(x12[0], x11[0])]);
		t17 = R([vandq_u32(t17[0], t18[0])]);
		if !any(&t17) { break; }
		let mut t19 = Z1;
		let t20: R<1> = R([vceqq_u32(x12[0], x8[0])]);
		let t21: R<1> = R([vandq_u32(t17[0], t20[0])]);
		if any(&t21) {
			t19 = R([vorrq_u32(t19[0], t21[0])]);
		}
		let t22: R<1> = R([vbicq_u32(vandq_u32(t17[0], live[0]), t19[0])]);
		if any(&t22) {
			x13 = x12;
			let t23: R<1> = R([vsubq_u32(x11[0], x12[0])]);
			let t24: R<1> = R([vcltq_u32(t23[0], x4[0])]);
			let mut t25 = Z1;
			let t26: R<1> = R([vandq_u32(t22[0], t24[0])]);
			let t27: R<1> = R([vbicq_u32(t22[0], t24[0])]);
			{
				t25 = R([vbslq_u32(t26[0], x11[0], t25[0])]);
			}
			{
				let t28: R<1> = R([vaddq_u32(x12[0], x4[0])]);
				t25 = R([vbslq_u32(t27[0], t28[0], t25[0])]);
			}
			x14 = t25;
			let mut t29 = t22;
			loop {
				let t30: R<1> = R([vcltq_u32(x13[0], x14[0])]);
				t29 = R([vandq_u32(t29[0], t30[0])]);
				if !any(&t29) { break; }
				let t31: R<1> = R([vaddq_u32(x13[0], x14[0])]);
				x15 = R([vshlq_u32(t31[0], vdupq_n_s32(-1))]);
				let t32 = splat(4u32);
				let t33: R<1> = R([vmulq_u32(t32[0], x15[0])]);
				let t34: R<1> = R([vaddq_u32(x2[0], t33[0])]);
				let t35: R<1> = R([t34[0]]);
				let t36 = x1 + cat_w(t35, Z1);
				let t37 = lda_u32(t36, t29);
				let t38: R<1>;
				let t39 = bits(&t29);
				if t39.count_ones() <= 2 {
					let t40 = core::mem::transmute::<R<1>, [u32; 16]>(t37);
					let t41 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
					let mut t42 = [0u32; 16];
					let mut t43 = t39;
					while t43 != 0 {
						let j = t43.trailing_zeros() as usize;
						t43 &= t43 - 1;
						let t44 = i77a8abf871356497(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(16)), t40[j], t41[j]);
						t42[j] = if t44 { u32::MAX } else { 0 };
					}
					t38 = core::mem::transmute::<[u32; 16], R<1>>(t42);
				} else {
					t38 = id6c3322b79c14b0c(l, lid0, t29, x0b, x0i, t37, x9);
				}
				let t45: R<1> = R([vandq_u32(t29[0], t38[0])]);
				{
					let t46 = splat(1u32);
					let t47: R<1> = R([vaddq_u32(x15[0], t46[0])]);
					x13 = R([vbslq_u32(t45[0], t47[0], x13[0])]);
				}
				let t48: R<1> = R([vbicq_u32(t29[0], t38[0])]);
				{
					x14 = R([vbslq_u32(t48[0], x15[0], x14[0])]);
				}
			}
			let t49: R<1> = R([vsubq_u32(x13[0], x12[0])]);
			let t50: R<1> = R([vaddq_u32(x10[0], t49[0])]);
			x10 = R([vbslq_u32(t22[0], t50[0], x10[0])]);
		}
		let t51: R<1> = R([vandq_u32(t17[0], live[0])]);
		let t52: R<1> = R([vaddq_u32(x12[0], x4[0])]);
		x12 = R([vbslq_u32(t51[0], t52[0], x12[0])]);
	}
	res = x10;
	return res;
}

/// `sk_unzigzag`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icb1710e31fa870c1(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	res = (x0.wrapping_shr(1u64 as u32) as i64) ^ ((x0 & 1u64) as i64).wrapping_neg();
	return res;
}

/// `po_range`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icb2f85a527c848a4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<2>, x4: &mut R<1>) -> R<1> {
	let mut x8: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x10, mut x14, mut x15, mut x16] = [Z1; 7];
	let [mut x9, mut x12, mut x13] = [Z2; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = icacde6612e70b88c(l, lid0, live, x0, x1b, x1i, x2);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vbicq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4 = i9f79d2a4834503e6(l, lid0, t2, x0, x1b, x1i, x2, x3, &mut x5);
		let t5: R<1>;
		let t6 = bits(&t2);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<1>, [u32; 16]>(t4);
			let mut t8 = [0u32; 16];
			let mut t9 = t6;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = idcf82539536700f9(l, lid0, splat(u32::MAX), t7[j]);
				t8[j] = t10;
			}
			t5 = core::mem::transmute::<[u32; 16], R<1>>(t8);
		} else {
			t5 = i2b891e2335a1efd6(l, lid0, t2, t4);
		}
		let t11 = splat(2u32);
		let t12: R<1> = R([vcgtq_u32(t5[0], t11[0])]);
		t3 = R([vbslq_u32(t2[0], t12[0], t3[0])]);
	}
	let t13: R<1> = R([vandq_u32(live[0], t3[0])]);
	{
		let t14 = splat(4294967295u32);
		res = R([vbslq_u32(t13[0], t14[0], res[0])]);
		live = R([vbicq_u32(live[0], t13[0])]);
	}
	if any(&live) {
		let t15 = i822a9d35476082fa(l, lid0, live, x0, x1b, x1i, x2, &mut x6, &mut x7);
		let t16 = splat(4294967295u32);
		let t17: R<1> = R([vceqq_u32(t15[0], t16[0])]);
		let t18: R<1> = R([vceqq_u32(x7[0], t16[0])]);
		let t19: R<1> = R([vceqq_u32(x6[0], t16[0])]);
		let t20: R<1> = R([vandq_u32(t18[0], t19[0])]);
		let t21: R<1> = R([vorrq_u32(t17[0], t20[0])]);
		let t22: R<1> = R([vbicq_u32(live[0], t21[0])]);
		let mut t23: R<1> = t21;
		if any(&t22) {
			let t24 = ic28482edadd83ed0(l, lid0, t22, x0, x1b, x1i, x2);
			t23 = R([vbslq_u32(t22[0], t24[0], t23[0])]);
		}
		let t25: R<1> = R([vandq_u32(live[0], t23[0])]);
		{
			res = R([vbslq_u32(t25[0], t16[0], res[0])]);
			live = R([vbicq_u32(live[0], t25[0])]);
		}
		if any(&live) {
			x8 = 0u32;
			let mut t26 = live;
			loop {
				let t27 = iota(x1i);
				let t28 = ix_on(t26, t27);
				let t29 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t28, 64);
				let t30 = splat(x8);
				let t31: R<1> = R([vcltq_u32(t30[0], t29[0])]);
				t26 = R([vandq_u32(t26[0], t31[0])]);
				if !any(&t26) { break; }
				let mut t32 = Z1;
				let t33 = shr64(x3, (x8 as u64) as u32);
				let t34 = splat(1u32);
				let t35: R<1> = R([vandq_u32(t33[0], t34[0])]);
				let t36 = ne64(cat_w(t35, Z1), splat64(0u64));
				let t37: R<1> = R([vbicq_u32(t26[0], t36[0])]);
				let mut t38: R<1> = t36;
				if any(&t37) {
					let t39 = splat(x8);
					let t40 = id365912a2b789ec8(l, lid0, t37, x0, x1b, x1i, t39);
					let t41 = ix_on(t37, t27);
					let t42 = ld_u64(x1b as *const u8, t41, 64);
					let t43: R<2>;
					let t44 = bits(&t37);
					if t44.count_ones() <= 2 {
						let t45 = core::mem::transmute::<R<2>, [u32; 32]>(t42);
						let mut t46 = [0u32; 32];
						let mut t47 = t44;
						while t47 != 0 {
							let j = t47.trailing_zeros() as usize;
							t47 &= t47 - 1;
							let t48 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), ((t45[16 + j] as u64) << 32 | t45[j] as u64) as usize as *const u8, 26u32);
							let t49: u64 = t48 as u64;
							t46[j] = t49 as u32;
							t46[16 + j] = (t49 >> 32) as u32;
						}
						t43 = core::mem::transmute::<[u32; 32], R<2>>(t46);
					} else {
						t43 = i3101405974d17494(l, lid0, t37, t42, 26u32);
					}
					let t50 = ne64(t40, t43);
					t38 = R([vbslq_u32(t37[0], t50[0], t38[0])]);
				}
				let t51: R<1> = R([vbicq_u32(t26[0], t38[0])]);
				let mut t52: R<1> = t38;
				if any(&t51) {
					let t53 = splat(x8);
					let t54 = i2dc6396b99ee1191(l, lid0, t51, x0, x1b, x1i, t53);
					let t55 = splat(2u32);
					let t56: R<1> = R([vcneq_u32(t54[0], t55[0])]);
					t52 = R([vbslq_u32(t51[0], t56[0], t52[0])]);
				}
				let t57: R<1> = R([vandq_u32(t26[0], t52[0])]);
				if any(&t57) {
					t32 = R([vorrq_u32(t32[0], t57[0])]);
				}
				let t58: R<1> = R([vbicq_u32(vandq_u32(t26[0], live[0]), t32[0])]);
				if any(&t58) {
					let t59 = splat(x8);
					x9 = i59dd982aeade6da8(l, lid0, t58, x0, x1b, x1i, t59);
					x10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x11 = 2u32;
					loop {
						if !(x11 < 6u32) { break; }
						let t60: R<1> = R([vbicq_u32(t58[0], x10[0])]);
						let mut t61: R<1> = x10;
						if any(&t60) {
							let t62 = ix_on(t60, t27);
							let t63 = ld_u64(x1b as *const u8, t62, 64);
							let t64: R<2>;
							let t65 = bits(&t60);
							if t65.count_ones() <= 2 {
								let t66 = core::mem::transmute::<R<2>, [u32; 32]>(t63);
								let mut t67 = [0u32; 32];
								let mut t68 = t65;
								while t68 != 0 {
									let j = t68.trailing_zeros() as usize;
									t68 &= t68 - 1;
									let t69 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), ((t66[16 + j] as u64) << 32 | t66[j] as u64) as usize as *const u8, 7u32.wrapping_add(x11));
									let t70: u64 = t69 as u64;
									t67[j] = t70 as u32;
									t67[16 + j] = (t70 >> 32) as u32;
								}
								t64 = core::mem::transmute::<[u32; 32], R<2>>(t67);
							} else {
								t64 = i3101405974d17494(l, lid0, t60, t63, 7u32.wrapping_add(x11));
							}
							let t71 = ne64(t64, splat64(0i64 as u64));
							let t72: R<1> = R([vandq_u32(t60[0], t71[0])]);
							let mut t73: R<1> = t71;
							if any(&t72) {
								let t74 = ix_on(t72, t27);
								let t75 = ld_u64(x1b as *const u8, t74, 64);
								let t76: R<2>;
								let t77 = bits(&t72);
								if t77.count_ones() <= 2 {
									let t78 = core::mem::transmute::<R<2>, [u32; 32]>(t75);
									let mut t79 = [0u32; 32];
									let mut t80 = t77;
									while t80 != 0 {
										let j = t80.trailing_zeros() as usize;
										t80 &= t80 - 1;
										let t81 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), ((t78[16 + j] as u64) << 32 | t78[j] as u64) as usize as *const u8, 7u32.wrapping_add(x11));
										let t82: u64 = t81 as u64;
										t79[j] = t82 as u32;
										t79[16 + j] = (t82 >> 32) as u32;
									}
									t76 = core::mem::transmute::<[u32; 32], R<2>>(t79);
								} else {
									t76 = i3101405974d17494(l, lid0, t72, t75, 7u32.wrapping_add(x11));
								}
								let t83 = eq64(t76, x9);
								t73 = R([vbslq_u32(t72[0], t83[0], t73[0])]);
							}
							t61 = R([vbslq_u32(t60[0], t73[0], t61[0])]);
						}
						x10 = t61;
						let t84 = x11;
						x11 = x11.wrapping_add(1u32);
					}
					let t85: R<1> = R([vmvnq_u32(x10[0])]);
					let t86: R<1> = R([vandq_u32(t58[0], t85[0])]);
					if any(&t86) {
						t32 = R([vorrq_u32(t32[0], t86[0])]);
					}
					let t87: R<1> = R([vbicq_u32(vandq_u32(t58[0], live[0]), t32[0])]);
					if any(&t87) {
						let t88 = splat(x8);
						x14 = ic053f0773d926c7f(l, lid0, t87, x0, x1b, x1i, t88, 0u32, &mut x12);
						let t89 = splat(x8);
						x15 = ic053f0773d926c7f(l, lid0, t87, x0, x1b, x1i, t89, 1u32, &mut x13);
						let t90: R<1> = R([vceqq_u32(x14[0], t34[0])]);
						let t91: R<1> = R([vandq_u32(t87[0], t90[0])]);
						let mut t92: R<1> = t90;
						if any(&t91) {
							let t93 = i62a6bf66543c60c5(l, lid0, t91, x0, x1b, x1i, x15, x13, x3);
							t92 = R([vbslq_u32(t91[0], t93[0], t92[0])]);
						}
						let mut t94 = Z1;
						let t95: R<1> = R([vandq_u32(t87[0], t92[0])]);
						let t96: R<1> = R([vbicq_u32(t87[0], t92[0])]);
						if any(&t95) {
							let t97 = ib882c5f323203184(l, lid0, t95, x0, x1b, x1i, x2, x12, x3);
							t94 = R([vbslq_u32(t95[0], t97[0], t94[0])]);
						}
						{
							t94 = R([vbslq_u32(t96[0], t16[0], t94[0])]);
						}
						x16 = t94;
						let t98: R<1> = R([vceqq_u32(x16[0], t16[0])]);
						let t99: R<1> = R([vceqq_u32(x15[0], t34[0])]);
						let t100: R<1> = R([vandq_u32(t98[0], t99[0])]);
						let t101: R<1> = R([vandq_u32(t87[0], t100[0])]);
						let mut t102: R<1> = t100;
						if any(&t101) {
							let t103 = i62a6bf66543c60c5(l, lid0, t101, x0, x1b, x1i, x14, x12, x3);
							t102 = R([vbslq_u32(t101[0], t103[0], t102[0])]);
						}
						let t104: R<1> = R([vandq_u32(t87[0], t102[0])]);
						if any(&t104) {
							let t105 = ib882c5f323203184(l, lid0, t104, x0, x1b, x1i, x2, x13, x3);
							x16 = R([vbslq_u32(t104[0], t105[0], x16[0])]);
						}
						let t106: R<1> = R([vcneq_u32(x16[0], t16[0])]);
						let t107: R<1> = R([vandq_u32(t87[0], t106[0])]);
						if any(&t107) {
							(*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t107[0], x16[0], (*(core::ptr::addr_of_mut!(*x4) as *mut [R<1>; 1]))[0].0[0])]);
							let t108 = splat(x8);
							res = R([vbslq_u32(t107[0], t108[0], res[0])]);
							live = R([vbicq_u32(live[0], t107[0])]);
						}
					}
				}
				let t109: R<1> = R([vandq_u32(t26[0], live[0])]);
				let t110 = x8;
				x8 = x8.wrapping_add(1u32);
				t26 = R([vandq_u32(t26[0], live[0])]);
			}
			if any(&live) {
				res = R([vbslq_u32(live[0], t16[0], res[0])]);
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}


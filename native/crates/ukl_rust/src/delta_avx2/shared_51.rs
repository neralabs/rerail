//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wave_head_write_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if9aefb50f885edb6(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x39 = [[0u8; 128]; 8];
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
				let t33 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t34 = ie9b6294900e29a40(l, lid0, live, arg1, t31, t32, 5u32, x19, 2u32, t33);
				let t35 = splat(x19.wrapping_mul(8u32));
				let t36: R<1> = R([vaddq_u32(t35[0], x21[0])]);
				let t37 = splat64(x14 as usize as u64);
				x26 = i34384edc517d1117(l, lid0, live, t37, t36);
				let t38 = i1dfa2587f22159a6(l, lid0, live, x11, x14, x15, t0, x18);
				let t39 = splat(4294967295u32);
				let t40: R<1> = R([vcneq_u32(t38[0], t39[0])]);
				let t41: R<1> = R([vandq_u32(live[0], t40[0])]);
				if any(&t41) {
					x27 = i3ba1f9af36165026(l, lid0, t41, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, x16, x10, x18, x19);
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
								let t75 = core::mem::transmute::<R<1>, [u32; 8]>(t71);
								let mut t76 = [0u32; 16];
								let mut t77 = t74;
								while t77 != 0 {
									let j = t77.trailing_zeros() as usize;
									t77 &= t77 - 1;
									let t78 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t75[j]);
									let t79: u64 = t78 as usize as u64;
									t76[j] = t79 as u32;
									t76[8 + j] = (t79 >> 32) as u32;
								}
								t73 = core::mem::transmute::<[u32; 16], R<2>>(t76);
							} else {
								let t80 = splat64(arg0 as usize as u64);
								t73 = i46ba30499d95dd4a(l, lid0, t66, t80, t71);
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
								let t85 = i449dd83c512f0217(l, lid0, t82, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, x31);
								let t86 = bits(&t82);
								if t86.count_ones() <= 2 {
									let t87 = core::mem::transmute::<R<2>, [u32; 16]>(x30);
									let t88 = core::mem::transmute::<R<1>, [u32; 8]>(x23);
									let t89 = core::mem::transmute::<R<2>, [u32; 16]>(t85);
									let mut t90 = t86;
									while t90 != 0 {
										let j = t90.trailing_zeros() as usize;
										t90 &= t90 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t87[8 + j] as u64) << 32 | t87[j] as u64) as usize as *const u8, t88[j], x31, ((t89[8 + j] as u64) << 32 | t89[j] as u64) as i64);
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
								let t95 = i62b715a507b6a4d8(l, lid0, t94, arg0, x11, x14, t34.as_ptr(), x15, x10);
								let t96 = bits(&t94);
								if t96.count_ones() <= 2 {
									let t97 = core::mem::transmute::<R<2>, [u32; 16]>(x30);
									let t98 = core::mem::transmute::<R<1>, [u32; 8]>(x23);
									let t99 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
									let t100 = core::mem::transmute::<R<2>, [u32; 16]>(t95);
									let mut t101 = t96;
									while t101 != 0 {
										let j = t101.trailing_zeros() as usize;
										t101 &= t101 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t97[8 + j] as u64) << 32 | t97[j] as u64) as usize as *const u8, t98[j], t99[j], ((t100[8 + j] as u64) << 32 | t100[j] as u64) as i64);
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
							iaee5656c67a2d849(l, lid0, t66, x30, x23, t103);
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
								let mut t120 = [0u32; 8];
								let mut t121 = t119;
								while t121 != 0 {
									let j = t121.trailing_zeros() as usize;
									t121 &= t121 - 1;
									let t122 = i40475e6f4363a50f(l, lid0, splat(u32::MAX), x11, x14, x15, x10.wrapping_add(j as u32), x18);
									t120[j] = vgetq_lane_u32::<0>(t122[0]);
								}
								t118 = core::mem::transmute::<[u32; 8], R<1>>(t120);
							} else {
								t118 = if32fd5c7eb1b1666(l, lid0, t117, x11, x14, x15, x10, x18);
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
								let t131 = core::mem::transmute::<R<1>, [u32; 8]>(t127);
								let mut t132 = [0u32; 16];
								let mut t133 = t130;
								while t133 != 0 {
									let j = t133.trailing_zeros() as usize;
									t133 &= t133 - 1;
									let t134 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, t131[j]);
									let t135: u64 = t134 as usize as u64;
									t132[j] = t135 as u32;
									t132[8 + j] = (t135 >> 32) as u32;
								}
								t129 = core::mem::transmute::<[u32; 16], R<2>>(t132);
							} else {
								let t136 = splat64(arg0 as usize as u64);
								t129 = i46ba30499d95dd4a(l, lid0, t117, t136, t127);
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
									let t143 = i449dd83c512f0217(l, lid0, t140, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, x34);
									let t144 = bits(&t140);
									if t144.count_ones() <= 2 {
										let t145 = core::mem::transmute::<R<2>, [u32; 16]>(x33);
										let t146 = core::mem::transmute::<R<1>, [u32; 8]>(x32);
										let t147 = core::mem::transmute::<R<2>, [u32; 16]>(t143);
										let mut t148 = t144;
										while t148 != 0 {
											let j = t148.trailing_zeros() as usize;
											t148 &= t148 - 1;
											ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t145[8 + j] as u64) << 32 | t145[j] as u64) as usize as *const u8, t146[j], x34, ((t147[8 + j] as u64) << 32 | t147[j] as u64) as i64);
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
									let t153 = core::mem::transmute::<R<2>, [u32; 16]>(x33);
									let t154 = core::mem::transmute::<R<1>, [u32; 8]>(x32);
									let t155 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
									let t156 = core::mem::transmute::<R<2>, [u32; 16]>(x28);
									let mut t157 = t152;
									while t157 != 0 {
										let j = t157.trailing_zeros() as usize;
										t157 &= t157 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t153[8 + j] as u64) << 32 | t153[j] as u64) as usize as *const u8, t154[j], t155[j], ((t156[8 + j] as u64) << 32 | t156[j] as u64) as i64);
									}
								} else {
									ieada0311f9031904(l, lid0, t139, x33, x32, x24, x28);
								}
								let t158 = splat((-1i32) as u32);
								iaee5656c67a2d849(l, lid0, t139, x33, x32, t158);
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
									let t165 = i449dd83c512f0217(l, lid0, t162, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, x35);
									let t166 = bits(&t162);
									if t166.count_ones() <= 2 {
										let t167 = core::mem::transmute::<R<2>, [u32; 16]>(x33);
										let t168 = core::mem::transmute::<R<1>, [u32; 8]>(x32);
										let t169 = core::mem::transmute::<R<2>, [u32; 16]>(t165);
										let mut t170 = t166;
										while t170 != 0 {
											let j = t170.trailing_zeros() as usize;
											t170 &= t170 - 1;
											ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t167[8 + j] as u64) << 32 | t167[j] as u64) as usize as *const u8, t168[j], x35, ((t169[8 + j] as u64) << 32 | t169[j] as u64) as i64);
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
									let t175 = core::mem::transmute::<R<2>, [u32; 16]>(x33);
									let t176 = core::mem::transmute::<R<1>, [u32; 8]>(x32);
									let t177 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
									let t178 = core::mem::transmute::<R<2>, [u32; 16]>(x29);
									let mut t179 = t174;
									while t179 != 0 {
										let j = t179.trailing_zeros() as usize;
										t179 &= t179 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t175[8 + j] as u64) << 32 | t175[j] as u64) as usize as *const u8, t176[j], t177[j], ((t178[8 + j] as u64) << 32 | t178[j] as u64) as i64);
									}
								} else {
									ieada0311f9031904(l, lid0, t161, x33, x32, x24, x29);
								}
								let t180 = splat(1i32 as u32);
								iaee5656c67a2d849(l, lid0, t161, x33, x32, t180);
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
						let t187 = i3c9670dfa41a49a7(l, lid0, live, x11, x14, x15, t0, x18, x19);
						x37 = i7ab512c7377aa9a8(l, lid0, live, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, x16, t0, x22, t187, x18, x19);
						let t188 = splat(if (t34.as_ptr().wrapping_add(40usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
						x38 = R([vandq_u32(x26[0], t188[0])]);
						let t189: R<1> = R([vandq_u32(live[0], x38[0])]);
						if any(&t189) {
							let t190 = i1f84d36243d8dd78(l, lid0, t189, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, x39.as_mut_ptr() as *const u8, 0u32);
						}
						let t191 = splat(0i32 as u32);
						let t192: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(x36[0]), vreinterpretq_s32_u32(t191[0]))]);
						let t193: R<1> = R([vandq_u32(live[0], t192[0])]);
						if any(&t193) {
							let t194: R<2>;
							let t195 = bits(&t193);
							if t195.count_ones() <= 2 {
								let mut t196 = [0u32; 16];
								let mut t197 = t195;
								while t197 != 0 {
									let j = t197.trailing_zeros() as usize;
									t197 &= t197 - 1;
									let t198 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									let t199: u64 = t198 as usize as u64;
									t196[j] = t199 as u32;
									t196[8 + j] = (t199 >> 32) as u32;
								}
								t194 = core::mem::transmute::<[u32; 16], R<2>>(t196);
							} else {
								let t200 = i23fa898e87babca6(l, lid0, t193, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
								t194 = splat64(t200 as usize as u64);
							}
							x40 = t194;
							let t201 = addrs_w(x40, t193);
							x41 = i26f241999483f2a5(l, lid0, t193, arg0, x14, x16, x37, x24, x20);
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
									let t235 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
									let mut t236 = [0u32; 8];
									let mut t237 = t234;
									while t237 != 0 {
										let j = t237.trailing_zeros() as usize;
										t237 &= t237 - 1;
										let t238 = i096e30986a79374c(l, lid0, splat(u32::MAX), x14, t235[j], 2u32);
										t236[j] = t238;
									}
									t233 = core::mem::transmute::<[u32; 8], R<1>>(t236);
								} else {
									let t239 = splat64(x14 as usize as u64);
									t233 = i5fc9e3d704c246fd(l, lid0, t231, t239, x20, 2u32);
								}
								let t240: R<1>;
								let t241 = bits(&t231);
								if t241.count_ones() <= 2 {
									let t242 = core::mem::transmute::<R<1>, [u32; 8]>(x20);
									let mut t243 = [0u32; 8];
									let mut t244 = t241;
									while t244 != 0 {
										let j = t244.trailing_zeros() as usize;
										t244 &= t244 - 1;
										let t245 = i096e30986a79374c(l, lid0, splat(u32::MAX), x14, t242[j], 1u32);
										t243[j] = t245;
									}
									t240 = core::mem::transmute::<[u32; 8], R<1>>(t243);
								} else {
									let t246 = splat64(x14 as usize as u64);
									t240 = i5fc9e3d704c246fd(l, lid0, t231, t246, x20, 1u32);
								}
								let t247: R<1> = R([vsubq_u32(t240[0], t212[0])]);
								let t248 = splat64(arg0 as usize as u64);
								let t249 = i726eb9c947aab882(l, lid0, t231, t248, t233, x41, t247);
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
									let mut t283 = [0u32; 16];
									let mut t284 = t282;
									while t284 != 0 {
										let j = t284.trailing_zeros() as usize;
										t284 &= t284 - 1;
										let t285 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
										let t286: u64 = t285 as usize as u64;
										t283[j] = t286 as u32;
										t283[8 + j] = (t286 >> 32) as u32;
									}
									t281 = core::mem::transmute::<[u32; 16], R<2>>(t283);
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
								i98815903d58a093c(l, lid0, t280, arg0, x14, t34.as_ptr(), t281, x21, x39.as_mut_ptr() as *const u8, 0u32, x24, t293, t292);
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
							x42 = i46ba30499d95dd4a(l, lid0, live, t300, t298);
							let t301 = addrs_w(x42, live);
							x43 = 0u32;
							let mut t302 = live;
							loop {
								let t303 = splat(x43);
								let t304: R<1> = R([vcltq_u32(t303[0], x24[0])]);
								t302 = R([vandq_u32(t302[0], t304[0])]);
								if !any(&t302) { break; }
								let t305 = i449dd83c512f0217(l, lid0, t302, arg0, x11, x12, x13, x14, t34.as_ptr(), x15, t0, x22, x43);
								let t306 = bits(&t302);
								if t306.count_ones() <= 2 {
									let t307 = core::mem::transmute::<R<2>, [u32; 16]>(x42);
									let t308 = core::mem::transmute::<R<1>, [u32; 8]>(x23);
									let t309 = core::mem::transmute::<R<2>, [u32; 16]>(t305);
									let mut t310 = t306;
									while t310 != 0 {
										let j = t310.trailing_zeros() as usize;
										t310 &= t310 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t307[8 + j] as u64) << 32 | t307[j] as u64) as usize as *const u8, t308[j], x43, ((t309[8 + j] as u64) << 32 | t309[j] as u64) as i64);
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
									let t325 = core::mem::transmute::<R<2>, [u32; 16]>(x42);
									let t326 = core::mem::transmute::<R<1>, [u32; 8]>(x23);
									let t327 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
									let t328 = core::mem::transmute::<R<1>, [u32; 8]>(t323);
									let mut t329 = t324;
									while t329 != 0 {
										let j = t329.trailing_zeros() as usize;
										t329 &= t329 - 1;
										ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t325[8 + j] as u64) << 32 | t325[j] as u64) as usize as *const u8, t326[j], t327[j], ((t328[j] as usize).wrapping_mul(1) as u64) as i64);
									}
								} else {
									let t330 = cat_w(lo(t323), Z1);
									ieada0311f9031904(l, lid0, t314, x42, x23, x24, t330);
								}
							}
							iaee5656c67a2d849(l, lid0, live, x42, x23, x36);
							let t331: R<1> = R([vandq_u32(live[0], x38[0])]);
							if any(&t331) {
								let t332: R<2>;
								let t333 = bits(&t331);
								if t333.count_ones() <= 2 {
									let mut t334 = [0u32; 16];
									let mut t335 = t333;
									while t335 != 0 {
										let j = t335.trailing_zeros() as usize;
										t335 &= t335 - 1;
										let t336 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
										let t337: u64 = t336 as usize as u64;
										t334[j] = t337 as u32;
										t334[8 + j] = (t337 >> 32) as u32;
									}
									t332 = core::mem::transmute::<[u32; 16], R<2>>(t334);
								} else {
									let t338 = i23fa898e87babca6(l, lid0, t331, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									t332 = splat64(t338 as usize as u64);
								}
								let t339 = i26f241999483f2a5(l, lid0, t331, arg0, x14, x16, x37, x24, x20);
								let t340: R<1> = R([vcneq_u32(t339[0], t39[0])]);
								let t341: R<1> = R([vshlq_u32(x21[0], vdupq_n_s32((28u32 & 31) as i32))]);
								let t342 = splat(1u32);
								let t343: R<1> = R([vaddq_u32(x23[0], t342[0])]);
								let t344: R<1> = R([vorrq_u32(t341[0], t343[0])]);
								i98815903d58a093c(l, lid0, t331, arg0, x14, t34.as_ptr(), t332, x21, x39.as_mut_ptr() as *const u8, 0u32, x24, t340, t344);
							}
							let t345: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x36[0]), vreinterpretq_s32_u32(t191[0]))]);
							let t346: R<1> = R([vandq_u32(x38[0], t345[0])]);
							let t347: R<1> = R([vandq_u32(live[0], t346[0])]);
							{
								let t348: R<2>;
								let t349 = bits(&t347);
								if t349.count_ones() <= 2 {
									let mut t350 = [0u32; 16];
									let mut t351 = t349;
									while t351 != 0 {
										let j = t351.trailing_zeros() as usize;
										t351 &= t351 - 1;
										let t352 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
										let t353: u64 = t352 as usize as u64;
										t350[j] = t353 as u32;
										t350[8 + j] = (t353 >> 32) as u32;
									}
									t348 = core::mem::transmute::<[u32; 16], R<2>>(t350);
								} else {
									let t354 = i23fa898e87babca6(l, lid0, t347, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									t348 = splat64(t354 as usize as u64);
								}
								let t355: R<2>;
								let t356 = bits(&t347);
								if t356.count_ones() <= 2 {
									let mut t357 = [0u32; 16];
									let mut t358 = t356;
									while t358 != 0 {
										let j = t358.trailing_zeros() as usize;
										t358 &= t358 - 1;
										let t359 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
										let t360: u64 = t359 as usize as u64;
										t357[j] = t360 as u32;
										t357[8 + j] = (t360 >> 32) as u32;
									}
									t355 = core::mem::transmute::<[u32; 16], R<2>>(t357);
								} else {
									let t361 = i23fa898e87babca6(l, lid0, t347, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									t355 = splat64(t361 as usize as u64);
								}
								let t362 = t355 + splat64(360u64);
								let t363 = lda_u32(t362, t347);
								i48841945a05f40a5(l, lid0, t347, t348, t363, x21, x42, x23);
							}
						}
					}
				}
			}
		}
	}
}

/// `fx_wants`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if9baf0ef4d8a2ea8(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: i32, x2: bool) -> bool {
    let a0: u32 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	if ((a0) == (0u32)) {
		res = 1i32 != 0;
		return res;
	}
	if ((a0) == (1u32)) {
		let mut t0: bool = !x2;
		if !t0 {
			t0 = a1 != 1u32;
		}
		let mut t1: bool = t0;
		if !t1 {
			t1 = x1 < 0i32;
		}
		res = t1;
		return res;
	}
	let mut t2: bool = x2;
	if t2 {
		t2 = a1 == 2u32;
	}
	let mut t3: bool = t2;
	if t3 {
		t3 = x1 > 0i32;
	}
	res = t3;
	return res;
}

/// `refused`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if9cb0dc09e4ef856(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> bool {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	res = (a0.wrapping_add(8usize) as *const u32).read_unaligned() != 0u32;
	return res;
}

/// `xt_full`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if9da0b9424b9f860(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<1>, x5b: *const u8, x5i: u32, x6: R<1>, x7: R<1>, x8: R<1>, x9: R<1>, x10: R<1>, x11: R<1>) -> [[u8; 120]; 8] {
	let mut x12 = [[0u8; 120]; 8];
	let mut live = k;
	let mut res: [[u8; 120]; 8] = [[0u8; 120]; 8];
	if !any(&live) { return res; }
	let t0 = iota(0u32);
	let t1 = words1(t0);
	stj_u64(live, x0, |j| ((x12.as_mut_ptr() as *const u8) as *mut u8).add(t1[j] as usize * 120));
	let t2 = words1(t0);
	stj_u64(live, x1, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t2[j] as usize * 120));
	let t3 = words1(t0);
	stj_u64(live, x2, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t3[j] as usize * 120));
	let t4 = words1(t0);
	stj_u64(live, x3, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t4[j] as usize * 120));
	let t5 = words1(t0);
	stj_u32(live, x4, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t5[j] as usize * 120));
	let t6 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t6[j] != 0 { core::ptr::copy((x5b as *const u8).wrapping_add((x5i.wrapping_add(j as u32) as usize).wrapping_mul(56)), ((x12.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(120)) as *mut u8, 56); } }
	let t7 = words1(t0);
	stj_u32(live, x6, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t7[j] as usize * 120));
	let t8 = words1(t0);
	stj_u32(live, x7, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *mut u8).add(t8[j] as usize * 120));
	let t9 = words1(t0);
	stj_u32(live, x8, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t9[j] as usize * 120));
	let t10 = words1(t0);
	stj_u32(live, x9, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(108u64 as usize) as *mut u8).add(t10[j] as usize * 120));
	let t11 = words1(t0);
	stj_u32(live, x10, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t11[j] as usize * 120));
	let t12 = words1(t0);
	stj_u32(live, x11, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(116u64 as usize) as *mut u8).add(t12[j] as usize * 120));
	for j in 0..8 { { res[j] = (((x12.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(120)) as *const [u8; 120]).read_unaligned(); } }
	return res;
}

/// `pcol_whole`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if9fc53d59e91c29f(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut x2 = Z1;
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(0u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(8u64);
	x3 = i2cab3e7538638aa3(l, lid0, live, t1, x1);
	let t2 = Z1;
	let t3: R<1> = R([vceqq_u32(x2[0], t2[0])]);
	let mut t4 = Z2;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	{
		t4 = R(core::array::from_fn(|r| vbslq_u32(t5[0], x3[r], t4[r])));
	}
	if any(&t6) {
		let t7: R<1> = R([x2[0]]);
		let t8 = shlv64(x3, t7);
		let t9 = x0 + splat64(72u64);
		let t10: R<2>;
		let t11 = bits(&t6);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 16]>(t9);
			let t13 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
			let mut t14 = [0u32; 16];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i69b7e33750a67faf(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as u64 as usize as *const u8, t13[j]);
				let t17: u64 = t16 as u64;
				t14[j] = t17 as u32;
				t14[8 + j] = (t17 >> 32) as u32;
			}
			t10 = core::mem::transmute::<[u32; 16], R<2>>(t14);
		} else {
			t10 = i2cab3e7538638aa3(l, lid0, t6, t9, x1);
		}
		let t18 = t8 | t10;
		t4 = R(core::array::from_fn(|r| vbslq_u32(t6[0], t18[r], t4[r])));
	}
	res = t4;
	return res;
}

/// `ukl_atomic_cas`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa235788f3a6c942(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
	let t2 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
	let mut t3 = [0u32; 8];
	let t4 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t4[j] != 0 { t3[j] = AtomicU32::from_ptr((((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).compare_exchange(t1[j] as u32, t2[j] as u32, Relaxed, Relaxed).unwrap_or_else(|x| x) as u32; } }
	res = R([vld1q_u32(t3.as_ptr().add(0))]);
	return res;
}

/// `made_text`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa4348aa083c0079(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8) -> bool {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x4 = 384u32.wrapping_add(16u32.wrapping_mul(x2));
	x5 = (x0.wrapping_add((x4.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	x6 = (x0.wrapping_add((x4.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
	if ((x5) == (4294967295u32)) {
		res = 0i32 != 0;
		return res;
	}
	let t0 = i6e79adbd32c800ab(l, lid0, live, x1, 328u32.wrapping_add(x5), 328u32.wrapping_add(x5).wrapping_add(x6));
	if any(&live) { core::ptr::copy(t0.as_ptr(), x3 as *mut u8, 24); }
	res = 1i32 != 0;
	return res;
}

/// `change_rows_header_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa758b5c08dc570e(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `px_hash_row`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa8853ba4c459586(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x4 = 2654435769u32 ^ (x2 | x3.wrapping_shl(8u32 as u32));
	x5 = 0u32;
	loop {
		if !(x5 < 16u32) { break; }
		if (((((x3).wrapping_shr((x5) as u32)) & (1u32))) != (0u32)) {
			let t0 = i4f183bad7316eb74(l, lid0, live, x0, x1, x5);
			x4 = i2051413a3e6cf3cc(l, lid0, live, x4, t0);
		}
		let t1 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4 ^ x4.wrapping_shr(15u32 as u32);
	return res;
}

/// `wv_xval`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifafe298c2be39d6c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> R<2> {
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
		let t11 = i85b554d264b6a76f(l, lid0, t5, x0, t10);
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

/// `rr_field`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifafffa1b7f841489(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = ia15e57508cc34329(l, lid0, live, x0, x1);
	let t1 = splat(!2147483648u32);
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	res = R([vshlq_u32(t2[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	return res;
}

/// `sk_sat_add`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifb0ed58d024ed8fa(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = x0 + x1;
	let t1 = lt64(t0, x0);
	let mut t2 = Z2;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		let t5 = splat64(18446744073709551615u64);
		t2 = R(core::array::from_fn(|r| vbslq_u32(t3[0], t5[r], t2[r])));
	}
	{
		let t6 = x0 + x1;
		t2 = R(core::array::from_fn(|r| vbslq_u32(t4[0], t6[r], t2[r])));
	}
	res = t2;
	return res;
}

/// `plan_order_patterns_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifb337cb0dc3335fc(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = id5fcf8ed9112f9b0(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = id5fcf8ed9112f9b0(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wv_step`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifb6c60ab3e8634f3(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x6: u32 = 0;
	let [mut x3, mut x4, mut x5] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i8b008846a4031683(l, lid0, live, x0, x1);
	let t0 = splat(24u32);
	let t1: R<1> = R([vaddq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	x4 = lda_u32(t3, live);
	let t4 = splat(48u32);
	x5 = R([vaddq_u32(x3[0], t4[0])]);
	x6 = 0u32;
	loop {
		let t5 = splat(x6);
		let t6: R<1> = R([vcltq_u32(t5[0], x2[0])]);
		let t7 = splat(x6);
		let t8: R<1> = R([vcltq_u32(t7[0], x4[0])]);
		let t9: R<1> = R([vandq_u32(t6[0], t8[0])]);
		let t10: R<1> = R([vandq_u32(t9[0], live[0])]);
		if !any(&t10) { break; }
		let t11 = splat(8u32);
		let t12: R<1> = R([vaddq_u32(x5[0], t11[0])]);
		let t13: R<1> = R([t12[0]]);
		let t14 = x0 + cat_w(t13, Z1);
		let t15 = lda_u32(t14, live);
		let t16 = splat(4u32);
		let t17: R<1> = R([vmulq_u32(t16[0], t15[0])]);
		let t18: R<1> = R([vaddq_u32(t11[0], t17[0])]);
		let t19: R<1> = R([vmulq_u32(t16[0], t18[0])]);
		x5 = R([vaddq_u32(x5[0], t19[0])]);
		let t20 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `rr_view`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifbc44c644352c743(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>) {
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6, mut x8] = [Z1; 5];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(36u64);
	x3 = lda_u8(t0, live);
	let t1 = x0 + splat64(37u64);
	x4 = lda_u8(t1, live);
	let t2 = x0 + splat64(38u64);
	x5 = lda_u8(t2, live);
	let t3: R<1> = R([vshlq_u32(x4[0], vdupq_n_s32((4u32 & 31) as i32))]);
	let t4: R<1> = R([vorrq_u32(x3[0], t3[0])]);
	let t5: R<1> = R([vshlq_u32(x5[0], vdupq_n_s32((8u32 & 31) as i32))]);
	let t6: R<1> = R([vorrq_u32(t4[0], t5[0])]);
	let t7 = x0 + splat64(10u64);
	let t8 = lda_u8(t7, live);
	let t9: R<1> = R([vshlq_u32(t8[0], vdupq_n_s32((12u32 & 31) as i32))]);
	x6 = R([vorrq_u32(t6[0], t9[0])]);
	x7 = 0u32;
	loop {
		if !(x7 < 4u32) { break; }
		let t10 = x0 + splat64(32u32.wrapping_add(x7) as u64);
		let t11 = lda_u8(t10, live);
		let t12: R<1> = R([vshlq_u32(t11[0], vdupq_n_s32((16u32.wrapping_add(4u32.wrapping_mul(x7)) & 31) as i32))]);
		x6 = R([vorrq_u32(x6[0], t12[0])]);
		let t13 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	x8 = i0802e85d949ee57f(l, lid0, live, x0, 84u64);
	x9 = 0u32;
	loop {
		if !(x9 < 34u32) { break; }
		let t14 = x2 + splat64((x9 as u64).wrapping_mul(4u64));
		let t15 = Z1;
		sta_u32(t14, live, t15);
		let t16 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t17 = i0802e85d949ee57f(l, lid0, live, x0, 24u64);
	let t18 = x2 + splat64(1u64.wrapping_mul(4u64));
	sta_u32(t18, live, t17);
	let t19 = x2 + splat64(3u64.wrapping_mul(4u64));
	let t20 = splat(16u32);
	sta_u32(t19, live, t20);
	let t21 = x2 + splat64(4u64.wrapping_mul(4u64));
	sta_u32(t21, live, x6);
	let t22 = i0802e85d949ee57f(l, lid0, live, x0, 44u64);
	let t23 = x2 + splat64(5u64.wrapping_mul(4u64));
	sta_u32(t23, live, t22);
	let t24 = x2 + splat64(6u64.wrapping_mul(4u64));
	let t25 = splat(1u32);
	sta_u32(t24, live, t25);
	let t26: R<1> = R([vaddq_u32(t25[0], x3[0])]);
	let t27 = x2 + splat64(7u64.wrapping_mul(4u64));
	sta_u32(t27, live, t26);
	let t28: R<1> = R([vaddq_u32(t25[0], x3[0])]);
	let t29: R<1> = R([vaddq_u32(t28[0], x4[0])]);
	let t30 = x2 + splat64(8u64.wrapping_mul(4u64));
	sta_u32(t30, live, t29);
	let t31: R<1> = R([vaddq_u32(t25[0], x3[0])]);
	let t32: R<1> = R([vaddq_u32(t31[0], x4[0])]);
	let t33: R<1> = R([vaddq_u32(t32[0], x5[0])]);
	let t34 = x2 + splat64(9u64.wrapping_mul(4u64));
	sta_u32(t34, live, t33);
	let t35 = i0802e85d949ee57f(l, lid0, live, x0, 40u64);
	let t36 = x2 + splat64(10u64.wrapping_mul(4u64));
	sta_u32(t36, live, t35);
	x10 = 0u32;
	loop {
		if !(x10 < 8u32) { break; }
		let t37 = i0802e85d949ee57f(l, lid0, live, x0, 48u32.wrapping_add(4u32.wrapping_mul(x10)) as u64);
		let t38 = x2 + splat64((11u32.wrapping_add(x10) as u64).wrapping_mul(4u64));
		sta_u32(t38, live, t37);
		let t39 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	let t40 = x2 + splat64(19u64.wrapping_mul(4u64));
	let t41 = splat(255u32);
	sta_u32(t40, live, t41);
	let t42 = x2 + splat64(20u64.wrapping_mul(4u64));
	let t43 = splat(14641u32);
	sta_u32(t42, live, t43);
	let t44 = i0802e85d949ee57f(l, lid0, live, x0, 16u64);
	let t45 = x2 + splat64(23u64.wrapping_mul(4u64));
	sta_u32(t45, live, t44);
	let t46 = i0802e85d949ee57f(l, lid0, live, x0, 80u64);
	let t47 = x2 + splat64(24u64.wrapping_mul(4u64));
	sta_u32(t47, live, t46);
	let t48 = i0802e85d949ee57f(l, lid0, live, x0, 12u64);
	let t49: R<1> = R([vaddq_u32(t48[0], t25[0])]);
	let t50 = x2 + splat64(25u64.wrapping_mul(4u64));
	sta_u32(t50, live, t49);
	let t51: R<1> = R([x8[0]]);
	let t52 = lt64(cat_w(t51, Z1), x1);
	let mut t53 = Z1;
	let t54: R<1> = R([vandq_u32(live[0], t52[0])]);
	let t55: R<1> = R([vbicq_u32(live[0], t52[0])]);
	{
		let t56 = splat(7u32);
		let t57: R<1> = R([vaddq_u32(x8[0], t56[0])]);
		let t58: R<1> = R([vshlq_u32(t57[0], vdupq_n_s32(-3))]);
		let t59 = splat(8u32);
		let t60: R<1> = R([vmulq_u32(t58[0], t59[0])]);
		t53 = R([vbslq_u32(t54[0], t60[0], t53[0])]);
	}
	{
		let t61 = Z1;
		t53 = R([vbslq_u32(t55[0], t61[0], t53[0])]);
	}
	let t62 = x2 + splat64(30u64.wrapping_mul(4u64));
	sta_u32(t62, live, t53);
}

/// `wv_map_entry`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifbcc59a35dbedf93(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: *const u8, x3: R<1>, x4b: *const u8, x4i: u32, x5: R<1>) -> R<1> {
    let a0: *const u8 = (x2.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x2.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x8, mut x10] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = (a0.wrapping_add(360usize) as *const u32).read_unaligned();
	if ((x6) == (0u32)) {
		res = Z1;
		return res;
	}
	x7 = x6.wrapping_sub(1u32);
	let t0 = ia346d8ac53f5ba74(l, lid0, live, x3, x4b, x4i, x5);
	let t1 = splat(x7);
	x8 = R([vandq_u32(t0[0], t1[0])]);
	x9 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = splat(if x9 <= x7 { u32::MAX } else { 0 });
		t2 = R([vandq_u32(t2[0], t3[0])]);
		if !any(&t2) { break; }
		let t4 = splat(4u32);
		let t5: R<1> = R([vmulq_u32(t4[0], x8[0])]);
		let t6 = splat(328u32);
		let t7: R<1> = R([vaddq_u32(t6[0], t5[0])]);
		let t8 = ix_on(t2, t7);
		x10 = ld_u32(a1 as *const u8, t8, 1);
		let t9 = Z1;
		let t10: R<1> = R([vceqq_u32(x10[0], t9[0])]);
		let t11: R<1> = R([vandq_u32(t2[0], t10[0])]);
		{
			res = R([vbslq_u32(t11[0], t9[0], res[0])]);
			live = R([vbicq_u32(live[0], t11[0])]);
		}
		let t12: R<1> = R([vandq_u32(t2[0], live[0])]);
		if any(&t12) {
			let t13: R<1> = R([vshlq_u32(x10[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
			let t14 = splat(7u32);
			let t15: R<1> = R([vandq_u32(t13[0], t14[0])]);
			let t16: R<1> = R([vceqq_u32(t15[0], x3[0])]);
			let t17: R<1> = R([vandq_u32(t12[0], t16[0])]);
			let mut t18: R<1> = t16;
			if any(&t17) {
				let t19 = i3376c8caa6d59ff4(l, lid0, t17, x0, x1, x2, x3, x10, x4b, x4i, x5);
				t18 = R([vbslq_u32(t17[0], t19[0], t18[0])]);
			}
			let t20: R<1> = R([vandq_u32(t12[0], t18[0])]);
			{
				res = R([vbslq_u32(t20[0], x10[0], res[0])]);
				live = R([vbicq_u32(live[0], t20[0])]);
			}
			let t21: R<1> = R([vandq_u32(t12[0], live[0])]);
			if any(&t21) {
				let t22 = splat(1u32);
				let t23: R<1> = R([vaddq_u32(x8[0], t22[0])]);
				let t24 = splat(x7);
				x8 = R([vandq_u32(t23[0], t24[0])]);
			}
		}
		let t25: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t26 = x9;
		x9 = x9.wrapping_add(1u32);
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
	if any(&live) {
		let t27 = Z1;
		res = R([vbslq_u32(live[0], t27[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `claim`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifbf29e6a87ce9f48(l: &Launch, lid0: u32, k: R<1>, arg5: *const u8, x1: u32, x2: u32, x3: u32) -> R<1> {
	let mut x4: *const u8 = core::ptr::null();
	let [mut x5, mut x6, mut x7] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x4 = arg5.wrapping_add((60u32.wrapping_add(x1) as u64).wrapping_mul(4u64) as usize);
	x5 = splat((x4 as *const u32).read_unaligned());
	let mut t0 = live;
	loop {
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = R([vandq_u32(t0[0], t1[0])]);
		if !any(&t0) { break; }
		let t2 = splat(x3);
		let t3: R<1> = R([vaddq_u32(x5[0], t2[0])]);
		let t4 = splat(1u32);
		let t5: R<1> = R([vsubq_u32(t3[0], t4[0])]);
		let t6 = splat(!x3.wrapping_sub(1u32));
		x6 = R([vandq_u32(t5[0], t6[0])]);
		let t7: R<1> = R([x6[0]]);
		let t8 = splat64(((x2 as u64) as usize as *const u8) as usize as u64) + cat_w(t7, Z1);
		let t9 = cat_w(lo(t8), hi(t8));
		let t10 = i33e515bd44c9eac0(l, lid0, t0, arg5, x1, t9);
		let t11: R<1> = R([vmvnq_u32(t10[0])]);
		let t12: R<1> = R([vandq_u32(t0[0], t11[0])]);
		{
			let t13 = splat(4294967295u32);
			res = R([vbslq_u32(t12[0], t13[0], res[0])]);
			live = R([vbicq_u32(live[0], t12[0])]);
		}
		let t14: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t14) {
			let t15 = splat(x2);
			let t16: R<1> = R([vaddq_u32(x6[0], t15[0])]);
			let t17 = splat64(x4 as usize as u64);
			x7 = ifa235788f3a6c942(l, lid0, t14, t17, x5, t16);
			let t18: R<1> = R([vceqq_u32(x7[0], x5[0])]);
			let t19: R<1> = R([vandq_u32(t14[0], t18[0])]);
			{
				res = R([vbslq_u32(t19[0], x6[0], res[0])]);
				live = R([vbicq_u32(live[0], t19[0])]);
			}
			let t20: R<1> = R([vandq_u32(t14[0], live[0])]);
			if any(&t20) {
				x5 = x7;
			}
		}
		let t21: R<1> = R([vandq_u32(t0[0], live[0])]);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	res
}

/// `rr_extra`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifc18ab832c9fc59e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = ie73f551d53e0ac68(l, lid0, live, x0, x1);
	let t1 = splat(2147483648u32);
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	let t3 = Z1;
	res = R([vcneq_u32(t2[0], t3[0])]);
	return res;
}

/// `sk_page_at`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifc23fee657993e91(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>) -> R<1> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x2 = x1 - splat64((x0.wrapping_add(24usize) as *const i64).read_unaligned() as u64);
	let t0 = ge64s(x1, splat64((x0.wrapping_add(24usize) as *const i64).read_unaligned() as u64));
	let t1 = ge64s(x2, splat64(0i64 as u64));
	let t2: R<1> = R([vandq_u32(t0[0], t1[0])]);
	let t3 = lt64s(x2, splat64(4096i64 as u64));
	let t4: R<1> = R([vandq_u32(t2[0], t3[0])]);
	let mut t5 = Z1;
	let t6: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t4[0])]);
	{
		let t8: R<1> = R([x2[0]]);
		t5 = R([vbslq_u32(t6[0], t8[0], t5[0])]);
	}
	{
		let t9 = splat(4294967295u32);
		t5 = R([vbslq_u32(t7[0], t9[0], t5[0])]);
	}
	res = t5;
	return res;
}

/// `st_col`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifc74e0efb45e3bd0(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = x0.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(x1))));
	return res;
}

/// `po_price`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifcb3270e6f561d7c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<2>) -> [[u8; 48]; 8] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x4 = [[0u8; 48]; 8];
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x11, mut x12, mut x13, mut x15] = [Z1; 9];
	let [mut x10, mut x14, mut x16, mut x17] = [Z2; 4];
	let mut live = k;
	let mut res: [[u8; 48]; 8] = [[0u8; 48]; 8];
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	let t1 = iota(0u32);
	let t2 = words1(t1);
	stj_u64(live, t0, |j| ((x4.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 48));
	let t3 = words1(t1);
	stj_u64(live, t0, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t3[j] as usize * 48));
	let t4 = words1(t1);
	stj_u64(live, t0, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t4[j] as usize * 48));
	let t5 = words1(t1);
	stj_u64(live, t0, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t5[j] as usize * 48));
	let t6 = words1(t1);
	stj_u64(live, t0, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t6[j] as usize * 48));
	let t7 = Z1;
	let t8 = words1(t1);
	stj_u32(live, t7, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t8[j] as usize * 48));
	let t9 = words1(t1);
	stj_u32(live, t7, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t9[j] as usize * 48));
	x5 = i01e2b1fbf53ce195(l, lid0, live, x0, x1b, x1i, x2);
	x8 = ie810ec277b2d5012(l, lid0, live, x0, x1b, x1i, x2, x3, &mut x6);
	let t10 = iota(x1i);
	let t11 = ix_on(live, t10);
	let t12 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t11, 64);
	let t13 = ix_on(live, t10);
	let t14 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t13, 64);
	let t15 = splat(1448u32);
	let t16: R<1> = R([vaddq_u32(t14[0], t15[0])]);
	let t17 = splat(4u32);
	let t18: R<1> = R([vmulq_u32(t17[0], x2[0])]);
	let t19: R<1> = R([vaddq_u32(t16[0], t18[0])]);
	let t20: R<1> = R([t19[0]]);
	let t21 = t12 + cat_w(t20, Z1);
	let t22 = lda_u32(t21, live);
	x9 = R([vceqq_u32(t22[0], x8[0])]);
	let t23 = ix_on(live, t10);
	let t24 = ld_u64(x1b.wrapping_add(16u64 as usize) as *const u8, t23, 64);
	let t25 = ix_on(live, t10);
	let t26 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t25, 64);
	let t27 = splat(936u32);
	let t28: R<1> = R([vaddq_u32(t26[0], t27[0])]);
	let t29 = splat(8u32);
	let t30: R<1> = R([vmulq_u32(t29[0], x2[0])]);
	let t31: R<1> = R([vaddq_u32(t28[0], t30[0])]);
	let t32: R<1> = R([t31[0]]);
	let t33 = t24 + cat_w(t32, Z1);
	x10 = lda_u64(t33, live);
	let t34 = i96b817c07c02905d(l, lid0, live, x0, x1b, x1i, x2);
	let t35: R<1> = R([vmvnq_u32(t34[0])]);
	let t36: R<1> = R([vandq_u32(live[0], t35[0])]);
	let mut t37: R<1> = t35;
	if any(&t36) {
		let t38 = ix_on(t36, t10);
		let t39 = ld_u64(x1b as *const u8, t38, 64);
		let t40 = i64c3eb7aecb3493b(l, lid0, t36, x0, x1b, x1i, x2);
		let t41: R<1>;
		let t42 = bits(&t36);
		if t42.count_ones() <= 2 {
			let t43 = core::mem::transmute::<R<2>, [u32; 16]>(t39);
			let t44 = core::mem::transmute::<R<2>, [u32; 16]>(t40);
			let mut t45 = [0u32; 8];
			let mut t46 = t42;
			while t46 != 0 {
				let j = t46.trailing_zeros() as usize;
				t46 &= t46 - 1;
				let t47 = i2010b12be95456c5(l, lid0, splat(u32::MAX), ((t43[8 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8, ((t44[8 + j] as u64) << 32 | t44[j] as u64) as i64);
				t45[j] = if t47 { u32::MAX } else { 0 };
			}
			t41 = core::mem::transmute::<[u32; 8], R<1>>(t45);
		} else {
			t41 = idc24d06265ef9807(l, lid0, t36, t39, t40);
		}
		t37 = R([vbslq_u32(t36[0], t41[0], t37[0])]);
	}
	let t48: R<1> = R([vandq_u32(live[0], t37[0])]);
	if any(&t48) {
		let t49 = splat(1u32);
		let t50 = words1(t1);
		stj_u32(t48, t49, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t50[j] as usize * 48));
		let mut t51 = Z2;
		let t52: R<1> = R([vandq_u32(t48[0], x9[0])]);
		let t53: R<1> = R([vbicq_u32(t48[0], x9[0])]);
		{
			let t54 = lt64(x10, splat64(65536u64));
			let mut t55 = Z2;
			let t56: R<1> = R([vandq_u32(t52[0], t54[0])]);
			let t57: R<1> = R([vbicq_u32(t52[0], t54[0])]);
			{
				t55 = R(core::array::from_fn(|r| vbslq_u32(t56[0], x10[r], t55[r])));
			}
			{
				let t58 = splat64(65536u64);
				t55 = R(core::array::from_fn(|r| vbslq_u32(t57[0], t58[r], t55[r])));
			}
			t51 = R(core::array::from_fn(|r| vbslq_u32(t52[0], t55[r], t51[r])));
		}
		{
			let t59 = splat64(65536u64);
			t51 = R(core::array::from_fn(|r| vbslq_u32(t53[0], t59[r], t51[r])));
		}
		let t60 = words1(t1);
		stj_u64(t48, t51, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t60[j] as usize * 48));
		let mut t61 = Z1;
		let t62: R<1> = R([vandq_u32(t48[0], x9[0])]);
		let t63: R<1> = R([vbicq_u32(t48[0], x9[0])]);
		{
			let t64 = splat(7u32);
			t61 = R([vbslq_u32(t62[0], t64[0], t61[0])]);
		}
		{
			let t65 = splat(5u32);
			t61 = R([vbslq_u32(t63[0], t65[0], t61[0])]);
		}
		let t66 = splat(128u32);
		let t67: R<1> = R([vorrq_u32(t61[0], t66[0])]);
		let t68 = words1(t1);
		stj_u32(t48, t67, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t68[j] as usize * 48));
		let t69 = ix_on(t48, t1);
		let t70 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t69, 48);
		let t71 = words1(t1);
		stj_u64(t48, t70, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t71[j] as usize * 48));
		let t72 = core::mem::transmute::<R<1>, [u32; 8]>(t48);
		for j in 0..8 { if t72[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *const [u8; 48]).read_unaligned(); } }
		live = R([vbicq_u32(live[0], t48[0])]);
	}
	if any(&live) {
		let t73 = id10cb08ae632fed0(l, lid0, live, x0, x1b, x1i, x2, &mut x11, &mut x12);
		let t74 = splat(4294967295u32);
		let t75: R<1> = R([vceqq_u32(t73[0], t74[0])]);
		let t76: R<1> = R([vandq_u32(live[0], t75[0])]);
		let mut t77: R<1> = t75;
		if any(&t76) {
			let t78 = ix_on(t76, t10);
			let t79 = ld_u64(x1b as *const u8, t78, 64);
			let t80 = ib28e046c3439e71b(l, lid0, t76, x0, x1b, x1i, x2);
			let t81 = i01e2b1fbf53ce195(l, lid0, t76, x0, x1b, x1i, x2);
			let t82: R<1>;
			let t83 = bits(&t76);
			if t83.count_ones() <= 2 {
				let t84 = core::mem::transmute::<R<2>, [u32; 16]>(t79);
				let t85 = core::mem::transmute::<R<2>, [u32; 16]>(t80);
				let t86 = core::mem::transmute::<R<1>, [u32; 8]>(t81);
				let mut t87 = [0u32; 8];
				let mut t88 = t83;
				while t88 != 0 {
					let j = t88.trailing_zeros() as usize;
					t88 &= t88 - 1;
					let t89 = iad5eb08a509cbcdc(l, lid0, splat(u32::MAX), ((t84[8 + j] as u64) << 32 | t84[j] as u64) as usize as *const u8, ((t85[8 + j] as u64) << 32 | t85[j] as u64) as i64, t86[j]);
					t87[j] = t89;
				}
				t82 = core::mem::transmute::<[u32; 8], R<1>>(t87);
			} else {
				t82 = if1a36b5535dd44a3(l, lid0, t76, t79, t80, t81);
			}
			let t90: R<1> = R([vcneq_u32(t82[0], t74[0])]);
			t77 = R([vbslq_u32(t76[0], t90[0], t77[0])]);
		}
		let t91: R<1> = R([vandq_u32(live[0], t77[0])]);
		{
			let t92 = core::mem::transmute::<R<1>, [u32; 8]>(t91);
			for j in 0..8 { if t92[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *const [u8; 48]).read_unaligned(); } }
			live = R([vbicq_u32(live[0], t91[0])]);
		}
		if any(&live) {
			let t93: R<1> = R([vcneq_u32(x12[0], t74[0])]);
			let mut t94 = Z1;
			let t95: R<1> = R([vandq_u32(live[0], t93[0])]);
			let t96: R<1> = R([vbicq_u32(live[0], t93[0])]);
			{
				t94 = R([vbslq_u32(t95[0], x12[0], t94[0])]);
			}
			{
				t94 = R([vbslq_u32(t96[0], x11[0], t94[0])]);
			}
			x13 = t94;
			x14 = i1bd796c3afc4e9c0(l, lid0, live, x5, x8, &mut x7);
			let t97 = splat(1u32);
			let t98 = words1(t1);
			stj_u32(live, t97, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *mut u8).add(t98[j] as usize * 48));
			let t99: R<2>;
			let t100 = bits(&live);
			if t100.count_ones() <= 2 {
				let t101 = core::mem::transmute::<R<1>, [u32; 8]>(x13);
				let mut t102 = [0u32; 16];
				let mut t103 = t100;
				while t103 != 0 {
					let j = t103.trailing_zeros() as usize;
					t103 &= t103 - 1;
					let t104 = i7f8d55becd14de51(l, lid0, splat(u32::MAX), a0, t101[j], 0u64, 0u32);
					t102[j] = vgetq_lane_u32::<0>(t104[0]);
					t102[8 + j] = vgetq_lane_u32::<0>(t104[1]);
				}
				t99 = core::mem::transmute::<[u32; 16], R<2>>(t102);
			} else {
				t99 = i1ba972e6b1c11e16(l, lid0, live, a0, x13, t0, t7);
			}
			let t105 = words1(t1);
			stj_u64(live, t99, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t105[j] as usize * 48));
			let t106: R<2>;
			let t107 = bits(&live);
			if t107.count_ones() <= 2 {
				let t108 = core::mem::transmute::<R<1>, [u32; 8]>(x13);
				let t109 = core::mem::transmute::<R<2>, [u32; 16]>(x14);
				let t110 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let mut t111 = [0u32; 16];
				let mut t112 = t107;
				while t112 != 0 {
					let j = t112.trailing_zeros() as usize;
					t112 &= t112 - 1;
					let t113: *const u8 = ((x4.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
					let t114 = i91c4a7721397c5cf(l, lid0, a0, t108[j], (t109[8 + j] as u64) << 32 | t109[j] as u64, t110[j], t113);
					t111[j] = vgetq_lane_u32::<0>(t114[0]);
					t111[8 + j] = vgetq_lane_u32::<0>(t114[1]);
				}
				t106 = core::mem::transmute::<[u32; 16], R<2>>(t111);
			} else {
				t106 = i04085ba3d74aa502(l, lid0, live, a0, x13, x14, x7, (x4.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize), 0u32);
			}
			let t115 = words1(t1);
			stj_u64(live, t106, |j| ((x4.as_mut_ptr() as *const u8) as *mut u8).add(t115[j] as usize * 48));
			let t116 = i96b817c07c02905d(l, lid0, live, x0, x1b, x1i, x2);
			let t117: R<1> = R([vmvnq_u32(t116[0])]);
			let t118: R<1> = R([vandq_u32(live[0], t117[0])]);
			if any(&t118) {
				let t119 = splat64(65536u64);
				let t120 = words1(t1);
				stj_u64(t118, t119, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t120[j] as usize * 48));
				let t121 = splat(5u32);
				let t122 = words1(t1);
				stj_u32(t118, t121, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t122[j] as usize * 48));
				let t123: R<1> = R([vandq_u32(t118[0], x9[0])]);
				{
					let t124 = lt64(x10, splat64(65536u64));
					let mut t125 = Z2;
					let t126: R<1> = R([vandq_u32(t123[0], t124[0])]);
					let t127: R<1> = R([vbicq_u32(t123[0], t124[0])]);
					{
						t125 = R(core::array::from_fn(|r| vbslq_u32(t126[0], x10[r], t125[r])));
					}
					{
						t125 = R(core::array::from_fn(|r| vbslq_u32(t127[0], t119[r], t125[r])));
					}
					let t128 = words1(t1);
					stj_u64(t123, t125, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t128[j] as usize * 48));
					let t129 = splat(7u32);
					let t130 = words1(t1);
					stj_u32(t123, t129, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t130[j] as usize * 48));
				}
				let t131 = ix_on(t118, t1);
				let t132 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t131, 48);
				let t133 = splat(128u32);
				let t134: R<1> = R([vorrq_u32(t132[0], t133[0])]);
				let t135 = words1(t1);
				stj_u32(t118, t134, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t135[j] as usize * 48));
				let t136 = ix_on(t118, t1);
				let t137 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t136, 48);
				let t138 = words1(t1);
				stj_u64(t118, t137, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t138[j] as usize * 48));
				let t139 = core::mem::transmute::<R<1>, [u32; 8]>(t118);
				for j in 0..8 { if t139[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *const [u8; 48]).read_unaligned(); } }
				live = R([vbicq_u32(live[0], t118[0])]);
			}
			if any(&live) {
				let t140 = ix_on(live, t1);
				let t141 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t140, 48);
				x16 = i1908f47426c226e8(l, lid0, live, x0, x1b, x1i, x2, x13, x8, t141, &mut x15);
				let mut t142 = Z2;
				let t143: R<1> = R([vandq_u32(live[0], x9[0])]);
				let t144: R<1> = R([vbicq_u32(live[0], x9[0])]);
				{
					t142 = R(core::array::from_fn(|r| vbslq_u32(t143[0], x10[r], t142[r])));
				}
				{
					t142 = R(core::array::from_fn(|r| vbslq_u32(t144[0], x16[r], t142[r])));
				}
				let t145 = words1(t1);
				stj_u64(live, t142, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t145[j] as usize * 48));
				let mut t146 = Z1;
				let t147: R<1> = R([vandq_u32(live[0], x9[0])]);
				let t148: R<1> = R([vbicq_u32(live[0], x9[0])]);
				{
					let t149 = splat(7u32);
					t146 = R([vbslq_u32(t147[0], t149[0], t146[0])]);
				}
				{
					t146 = R([vbslq_u32(t148[0], x15[0], t146[0])]);
				}
				let t150 = words1(t1);
				stj_u32(live, t146, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t150[j] as usize * 48));
				let t151: R<1> = R([vcneq_u32(x6[0], t7[0])]);
				let t152: R<1> = R([vandq_u32(live[0], t151[0])]);
				if any(&t152) {
					let t153 = ix_on(t152, t1);
					let t154 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t153, 48);
					let t155 = lt64(splat64(65536u64), t154);
					let t156: R<1> = R([vandq_u32(t152[0], t155[0])]);
					{
						let t157 = splat64(65536u64);
						let t158 = words1(t1);
						stj_u64(t156, t157, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t158[j] as usize * 48));
					}
					let t159 = ix_on(t152, t1);
					let t160 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t159, 48);
					let t161 = splat(128u32);
					let t162: R<1> = R([vorrq_u32(t160[0], t161[0])]);
					let t163 = words1(t1);
					stj_u32(t152, t162, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as *mut u8).add(t163[j] as usize * 48));
				}
				let t164 = ix_on(live, t1);
				let t165 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t164, 48);
				let t166 = words1(t1);
				stj_u64(live, t165, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t166[j] as usize * 48));
				let t167: R<1> = R([vcneq_u32(x6[0], t7[0])]);
				let mut t168 = Z2;
				let t169: R<1> = R([vandq_u32(live[0], t167[0])]);
				let t170: R<1> = R([vbicq_u32(live[0], t167[0])]);
				{
					let t171 = splat64(18446744073709551615u64);
					t168 = R(core::array::from_fn(|r| vbslq_u32(t169[0], t171[r], t168[r])));
				}
				if any(&t170) {
					let t172 = ibd3f74d9d00c60e4(l, lid0, t170, x0, x1b, x1i, x2, x3, x16);
					t168 = R(core::array::from_fn(|r| vbslq_u32(t170[0], t172[r], t168[r])));
				}
				x17 = t168;
				let t173 = ne64(x17, splat64(18446744073709551615u64));
				let t174: R<1> = R([vandq_u32(live[0], t173[0])]);
				{
					let t175 = words1(t1);
					stj_u64(t174, x17, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t175[j] as usize * 48));
				}
				let t176 = core::mem::transmute::<R<1>, [u32; 8]>(live);
				for j in 0..8 { if t176[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48)) as *const [u8; 48]).read_unaligned(); } }
				live = R([vbicq_u32(live[0], live[0])]);
			}
		}
	}
	res
}

/// `k0_own`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifcde96c37288530d(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = i96e62f9ad7b0f2c5(l, lid0, live, x0, x1);
	let mut t0: bool = x2 != 4294967295u32;
	if t0 {
		t0 = (x0.wrapping_add((x2.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned() == 9u32;
	}
	let t1: u32;
	if t0 {
		t1 = x2;
	} else {
		t1 = 4294967295u32;
	}
	res = t1;
	return res;
}

/// `ord_place_pass`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifcff0feaf7c64376(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: u32, x7: u32) {
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x8 = ied48224a11c59d7f(l, lid0, live, x1, x2, x4, x5);
	x9 = icbb71b0266e4bfc8(l, lid0, live, x1, x2, x4, x5);
	let t0: R<1>;
	if (4u32) == 4u32 && ((x7.wrapping_mul(4u32).wrapping_add(x8)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t1 = (x3 as *const u8).add((x7.wrapping_mul(4u32).wrapping_add(x8) as usize) * 1);
		t0 = R(core::array::from_fn(|r| vld1q_u32((t1 as *const u32).add(8 * r))));
	} else {
		let mut t2 = Z1;
		if ((x7.wrapping_mul(4u32).wrapping_add(x8)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t3 = (x3 as *const u8).add((x7.wrapping_mul(4u32).wrapping_add(x8) as usize) * 1);
			let t4 = (4u32 as usize) * 1;
			t2 = ldj_u32(|j| t3.add(j * t4) as *const u8);
		} else {
			let t5: R<1> = R([vmlaq_u32(vdupq_n_u32(x7.wrapping_mul(4u32).wrapping_add(x8)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t6 = ix_on(live, t5);
			t2 = ld_u32(x3 as *const u8, t6, 1);
		}
		t0 = t2;
	}
	let t7 = ifd9441cdfaf2e2de(l, lid0, live, x0, x3, x8, x6, (x1.wrapping_add((x2 as u64) as usize) as *const u32).read_unaligned(), x7);
	let t8 = splat(4u32);
	let t9: R<1> = R([vmulq_u32(t8[0], t7[0])]);
	let t10 = splat(x9);
	let t11: R<1> = R([vaddq_u32(t10[0], t9[0])]);
	let t12 = words1(t11);
	stj_u32(live, t0, |j| (x3 as *mut u8).add(t12[j] as usize * 1));
}

/// `ch_fn_word`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd3afb788f5e3f41(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x1[0])]);
	let t2 = splat(1200u32);
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	let t4 = splat(4u32);
	let t5: R<1> = R([vmulq_u32(t4[0], x2[0])]);
	let t6: R<1> = R([vaddq_u32(t3[0], t5[0])]);
	let t7: R<1> = R([t6[0]]);
	let t8 = x0 + cat_w(t7, Z1);
	res = lda_u32(t8, live);
	return res;
}

/// `wv_cell`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd4dd390ded24f8f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: i64, x3: u32, x4: u32, x5: u32) -> R<2> {
	let [mut x6, mut x7] = [Z1; 2];
	let mut x8 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if ((x5) == (0u32)) {
		res = splat64(x2 as u64);
		return res;
	}
	if ((x3) == (6u32)) {
		let t0: u32;
		if ((x5) == (1u32)) {
			t0 = 320u32;
		} else {
			t0 = 324u32;
		}
		res = splat64((((x1.wrapping_add(16usize) as *const *const u8).read_unaligned().wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned() as i64) as u64);
		return res;
	}
	let mut t1: bool = x3 <= 1u32;
	if t1 {
		t1 = x5 == 2u32;
	}
	if t1 {
		let t2 = id93b383fcb895123(l, lid0, live, x1, x4);
		let t3 = splat(4u32);
		let t4: R<1> = R([vmulq_u32(t3[0], t2[0])]);
		let t5 = splat(576u32);
		let t6: R<1> = R([vaddq_u32(t5[0], t4[0])]);
		let t7 = ix_on(live, t6);
		let t8 = ld_u32(x0 as *const u8, t7, 1);
		res = cat_w(lo(t8), Z1);
		return res;
	}
	let mut t9: bool = x3 == 0u32;
	if t9 {
		t9 = x5 == 3u32;
	}
	if t9 {
		let t10 = ic9547b89660574b4(l, lid0, live, (x1.wrapping_add(8usize) as *const *const u8).read_unaligned(), x1.wrapping_add(40usize), x4);
		res = cat_w(lo(t10), Z1);
		return res;
	}
	let mut t11: bool = x3 == 0u32;
	if t11 {
		t11 = x5 == 4u32;
	}
	if t11 {
		let t12 = ie5f5e6748fa9c4c4(l, lid0, live, (x1.wrapping_add(8usize) as *const *const u8).read_unaligned(), x1.wrapping_add(40usize), x4);
		res = cat_w(lo(t12), Z1);
		return res;
	}
	let mut t13: bool = x3 == 2u32;
	if !t13 {
		t13 = x3 == 3u32;
	}
	let mut t14: bool = t13;
	if t14 {
		t14 = x5 == 1u32;
	}
	if t14 {
		x6 = id118a89769277ec0(l, lid0, live, x1, x4);
		let t15 = splat(4294967295u32);
		let t16: R<1> = R([vceqq_u32(x6[0], t15[0])]);
		let mut t17 = Z2;
		let t18: R<1> = R([vandq_u32(live[0], t16[0])]);
		let t19: R<1> = R([vbicq_u32(live[0], t16[0])]);
		{
			let t20 = splat64(((-1i32) as i64) as u64);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t18[0], t20[r], t17[r])));
		}
		{
			let t21 = cat_w(lo(x6), Z1);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t19[0], t21[r], t17[r])));
		}
		res = t17;
		return res;
	}
	let mut t22: bool = x3 == 2u32;
	if t22 {
		t22 = x5 == 2u32;
	}
	if t22 {
		let t23 = i36459058a5d01fbd(l, lid0, live, x1, x4);
		let t24 = splat(111u32);
		let t25: R<1> = R([vaddq_u32(t24[0], t23[0])]);
		let t26 = splat(4u32);
		let t27: R<1> = R([vmulq_u32(t26[0], t25[0])]);
		let t28 = splat(576u32);
		let t29: R<1> = R([vaddq_u32(t28[0], t27[0])]);
		let t30 = ix_on(live, t29);
		let t31 = ld_u32(x0 as *const u8, t30, 1);
		res = cat_w(lo(t31), Z1);
		return res;
	}
	let mut t32: bool = x3 == 3u32;
	if t32 {
		t32 = x5 == 3u32;
	}
	if t32 {
		x7 = id118a89769277ec0(l, lid0, live, x1, x4);
		let t33 = splat(4294967295u32);
		let t34: R<1> = R([vceqq_u32(x7[0], t33[0])]);
		let mut t35 = Z2;
		let t36: R<1> = R([vandq_u32(live[0], t34[0])]);
		let t37: R<1> = R([vbicq_u32(live[0], t34[0])]);
		{
			let t38 = splat64(((-1i32) as i64) as u64);
			t35 = R(core::array::from_fn(|r| vbslq_u32(t36[0], t38[r], t35[r])));
		}
		if any(&t37) {
			let t39: R<2>;
			let t40 = bits(&t37);
			if t40.count_ones() <= 2 {
				let t41 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let mut t42 = [0u32; 16];
				let mut t43 = t40;
				while t43 != 0 {
					let j = t43.trailing_zeros() as usize;
					t43 &= t43 - 1;
					let t44 = if02e9744ff6b5877(l, lid0, splat(u32::MAX), x1, t41[j], x4);
					t42[j] = vgetq_lane_u32::<0>(t44[0]);
					t42[8 + j] = vgetq_lane_u32::<0>(t44[1]);
				}
				t39 = core::mem::transmute::<[u32; 16], R<2>>(t42);
			} else {
				let t45 = splat64(x1 as usize as u64);
				let t46 = splat(x4);
				t39 = i7c9c9e01591edecf(l, lid0, t37, t45, x7, t46);
			}
			t35 = R(core::array::from_fn(|r| vbslq_u32(t37[0], t39[r], t35[r])));
		}
		res = t35;
		return res;
	}
	let mut t47: bool = x3 == 4u32;
	if t47 {
		t47 = x5 == 2u32;
	}
	if t47 {
		let t48 = i1cba9b614f67d330(l, lid0, live, x1, x4);
		res = splat64((t48 as i64) as u64);
		return res;
	}
	let mut t49: bool = x3 == 5u32;
	if t49 {
		t49 = x5 == 2u32;
	}
	if t49 {
		x8 = splat64(0i64 as u64);
		let t50 = splat64(x1 as usize as u64);
		let t51 = splat(x4);
		let t52 = i486a797b39b7cce7(l, lid0, live, t50, t51, &mut x8);
		let t53: R<1> = R([vandq_u32(live[0], t52[0])]);
		{
			res = R(core::array::from_fn(|r| vbslq_u32(t53[0], x8[r], res[r])));
			live = R([vbicq_u32(live[0], t53[0])]);
		}
		if any(&live) {
			let t54: R<1>;
			let t55 = bits(&live);
			if t55.count_ones() <= 2 {
				let mut t56 = [0u32; 8];
				let mut t57 = t55;
				while t57 != 0 {
					let j = t57.trailing_zeros() as usize;
					t57 &= t57 - 1;
					let t58 = i32bf6400d51ced76(l, lid0, splat(u32::MAX), x1, x4);
					t56[j] = t58;
				}
				t54 = core::mem::transmute::<[u32; 8], R<1>>(t56);
			} else {
				let t59 = i32bf6400d51ced76(l, lid0, live, x1, x4);
				t54 = splat(t59);
			}
			let t60 = cat_w(lo(t54), Z1);
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t60[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	if any(&live) {
		let t61 = splat64((x4 as i64) as u64);
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t61[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ix_rank`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd59169baeccdfb9(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: u32) -> R<1> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	let t0 = iota(x2);
	let t1 = splat(!63u32);
	x3 = R([vandq_u32(t0[0], t1[0])]);
	let t2 = splat(64u32);
	let t3: R<1> = R([vaddq_u32(x3[0], t2[0])]);
	let t4: R<1> = R([vcltq_u32(t3[0], x1[0])]);
	let mut t5 = Z1;
	let t6: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t4[0])]);
	{
		let t8: R<1> = R([vaddq_u32(x3[0], t2[0])]);
		t5 = R([vbslq_u32(t6[0], t8[0], t5[0])]);
	}
	{
		t5 = R([vbslq_u32(t7[0], x1[0], t5[0])]);
	}
	x4 = t5;
	x5 = x3;
	x6 = x3;
	let mut t9 = live;
	loop {
		let t10: R<1> = R([vcltq_u32(x6[0], x4[0])]);
		t9 = R([vandq_u32(t9[0], t10[0])]);
		if !any(&t9) { break; }
		let t11: R<1> = R([vcneq_u32(x6[0], t0[0])]);
		let t12: R<1> = R([vandq_u32(t9[0], t11[0])]);
		let mut t13: R<1> = t11;
		if any(&t12) {
			let t14 = i4946f0cb5c58bb96(l, lid0, t12, x0b, x0i, x6, t0);
			t13 = R([vbslq_u32(t12[0], t14[0], t13[0])]);
		}
		let mut t15 = Z1;
		let t16: R<1> = R([vandq_u32(t9[0], t13[0])]);
		let t17: R<1> = R([vbicq_u32(t9[0], t13[0])]);
		{
			let t18 = splat(1u32);
			t15 = R([vbslq_u32(t16[0], t18[0], t15[0])]);
		}
		{
			let t19 = Z1;
			t15 = R([vbslq_u32(t17[0], t19[0], t15[0])]);
		}
		let t20: R<1> = R([vaddq_u32(x5[0], t15[0])]);
		x5 = R([vbslq_u32(t9[0], t20[0], x5[0])]);
		let t21: R<1> = R([vandq_u32(t9[0], live[0])]);
		let t22 = splat(1u32);
		let t23: R<1> = R([vaddq_u32(x6[0], t22[0])]);
		let t24 = x6;
		x6 = t23;
	}
	res = x5;
	return res;
}

/// `ukl_atomic_max`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd5f964c25f260ff(l: &Launch, lid0: u32, k: R<1>, arg5_x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let mut t0 = [0u32; 8];
	for r in 0..1 { vst1q_u32(t0.as_mut_ptr().add(8 * r), live[r]); }
	let mut t1 = [0u32; 8];
	for j in 0..8 { if t0[j] != 0 { t1[j] = AtomicU32::from_ptr(arg5_x0 as *mut u32).fetch_max(x1, Relaxed); } }
	res = R([vld1q_u32(t1.as_ptr().add(0))]);
	return res;
}

/// `ord_place`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifd9441cdfaf2e2de(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, x5: u32) -> R<1> {
	let mut x6: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15] = [Z1; 9];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = x4.wrapping_mul(16u32);
	let t0 = iota(x5);
	let t1 = splat(x6);
	let mut t2x = [0u32; 8];
	let mut t2y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t2x.as_mut_ptr().add(8 * r), t0[r]); vst1q_u32(t2y.as_mut_ptr().add(8 * r), t1[r]); }
	for j in 0..8 { t2x[j] = (t2x[j] as u32).checked_div(t2y[j] as u32).unwrap_or(0) as u32; }
	let t3: R<1> = R([vld1q_u32(t2x.as_ptr().add(0))]);
	let t4 = splat(x6);
	x7 = R([vmulq_u32(t3[0], t4[0])]);
	let t5 = splat(x4);
	let mut t6x = [0u32; 8];
	let mut t6y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t6x.as_mut_ptr().add(8 * r), t0[r]); vst1q_u32(t6y.as_mut_ptr().add(8 * r), t5[r]); }
	for j in 0..8 { t6x[j] = (t6x[j] as u32).checked_div(t6y[j] as u32).unwrap_or(0) as u32; }
	let t7: R<1> = R([vld1q_u32(t6x.as_ptr().add(0))]);
	let t8 = splat(x4);
	x8 = R([vmulq_u32(t7[0], t8[0])]);
	let t9: R<1>;
	if (4u32) == 4u32 && ((x5.wrapping_mul(4u32).wrapping_add(x2)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t10 = (x1 as *const u8).add((x5.wrapping_mul(4u32).wrapping_add(x2) as usize) * 1);
		t9 = R(core::array::from_fn(|r| vld1q_u32((t10 as *const u32).add(8 * r))));
	} else {
		let mut t11 = Z1;
		if ((x5.wrapping_mul(4u32).wrapping_add(x2)) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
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
				let t50 = i19643f5bde274112(l, lid0, t41, x0, t49, x9);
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

/// `merge_ranks_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifdb1335ac7170975(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = ia9208c479d1500b2(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = ia88c326129157283(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = i437c2f88c596cfdc(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = ix_on(live, t13);
		let t21 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t20, 64);
		let t22 = t21 + splat64(20u64);
		let t23 = lda_u32(t22, live);
		let t24: R<1> = R([vcltq_u32(t0[0], t23[0])]);
		let t25: R<1> = R([vandq_u32(live[0], t24[0])]);
		if any(&t25) {
			i270a8e758a5db72d(l, lid0, t25, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, t19.as_ptr() as *const u8, 0u32, x13, x10);
		}
		let t26 = iafa774092d0910a3(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t27: R<1> = R([vcltq_u32(t0[0], t26[0])]);
		let t28: R<1> = R([vandq_u32(live[0], t27[0])]);
		if any(&t28) {
			let t29 = ix_on(t28, t13);
			let t30 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t29, 64);
			let t31 = ix_on(t28, t13);
			let t32 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t31, 64);
			let t33 = i86bfd904adce98a5(l, lid0, t28, t16.as_ptr() as *const u8, 0u32);
			let t34: R<1>;
			let t35 = bits(&t28);
			if t35.count_ones() <= 2 {
				let mut t36 = [0u32; 8];
				let mut t37 = t35;
				while t37 != 0 {
					let j = t37.trailing_zeros() as usize;
					t37 &= t37 - 1;
					let t38: *const u8 = ((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t39 = i31094903b6b44f74(l, lid0, splat(u32::MAX), t38);
					t36[j] = t39;
				}
				t34 = core::mem::transmute::<[u32; 8], R<1>>(t36);
			} else {
				t34 = iafa774092d0910a3(l, lid0, t28, t16.as_ptr() as *const u8, 0u32);
			}
			let t40: R<1>;
			let t41 = bits(&t28);
			if t41.count_ones() <= 2 {
				let t42 = core::mem::transmute::<R<1>, [u32; 8]>(t34);
				let mut t43 = [0u32; 8];
				let mut t44 = t41;
				while t44 != 0 {
					let j = t44.trailing_zeros() as usize;
					t44 &= t44 - 1;
					let t45: *const u8 = ((t33.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16));
					let t46 = i722995c195125eb2(l, lid0, t45, t42[j], x10.wrapping_add(j as u32));
					t43[j] = t46;
				}
				t40 = core::mem::transmute::<[u32; 8], R<1>>(t43);
			} else {
				t40 = ibaf11408bb982f28(l, lid0, t28, t33.as_ptr() as *const u8, 0u32, t34, x10);
			}
			let t47 = splat(4u32);
			let t48: R<1> = R([vmulq_u32(t47[0], t40[0])]);
			let t49: R<1> = R([vaddq_u32(t32[0], t48[0])]);
			let t50: R<1> = R([t49[0]]);
			let t51 = t30 + cat_w(t50, Z1);
			sta_u32(t51, t28, t0);
		}
		let t52 = i0dde794b64ee3e35(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t53 = ix_on(live, t13);
		let t54 = ld_u32((t52.as_ptr() as *const u8) as *const u8, t53, 216);
		let t55 = i0dde794b64ee3e35(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t56 = ix_on(live, t13);
		let t57 = ld_u32((t55.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t56, 216);
		let t58: R<1> = R([vaddq_u32(t54[0], t57[0])]);
		let t59 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t60: R<1> = R([vmulq_u32(t58[0], t59[0])]);
		let t61: R<1> = R([vcltq_u32(t0[0], t60[0])]);
		let t62: R<1> = R([vandq_u32(live[0], t61[0])]);
		if any(&t62) {
			let t63 = ix_on(t62, t13);
			let t64 = ld_u64((t19.as_ptr() as *const u8) as *const u8, t63, 104);
			let t65 = ix_on(t62, t13);
			let t66 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t65, 104);
			let t67 = id5ea74a56baa53b1(l, lid0, t62, t11.as_ptr() as *const u8, 0u32, x13);
			let t68 = idbc23eb20085591f(l, lid0, t62, t19.as_ptr() as *const u8, 0u32, t67.as_ptr() as *const u8, 0u32, x13);
			let t69 = i0dde794b64ee3e35(l, lid0, t62, t11.as_ptr() as *const u8, 0u32);
			let t70 = ix_on(t62, t13);
			let t71 = ld_u32((t69.as_ptr() as *const u8) as *const u8, t70, 216);
			let t72 = i0dde794b64ee3e35(l, lid0, t62, t11.as_ptr() as *const u8, 0u32);
			let t73 = ix_on(t62, t13);
			let t74 = ld_u32((t72.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t73, 216);
			let t75: R<1> = R([vaddq_u32(t71[0], t74[0])]);
			let t76: R<1>;
			let t77 = bits(&t62);
			if t77.count_ones() <= 2 {
				let mut t78 = [0u32; 8];
				let mut t79 = t77;
				while t79 != 0 {
					let j = t79.trailing_zeros() as usize;
					t79 &= t79 - 1;
					let t80: *const u8 = ((t16.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64));
					let t81 = ibb398414e703c345(l, lid0, splat(u32::MAX), t80);
					t78[j] = t81;
				}
				t76 = core::mem::transmute::<[u32; 8], R<1>>(t78);
			} else {
				t76 = iea67eccbc5506dda(l, lid0, t62, t16.as_ptr() as *const u8, 0u32);
			}
			let t82: R<1> = R([vmulq_u32(t75[0], t76[0])]);
			let t83 = ifd59169baeccdfb9(l, lid0, t62, t68.as_ptr() as *const u8, 0u32, t82, x10);
			let t84 = splat(4u32);
			let t85: R<1> = R([vmulq_u32(t84[0], t83[0])]);
			let t86: R<1> = R([vaddq_u32(t66[0], t85[0])]);
			let t87: R<1> = R([t86[0]]);
			let t88 = t64 + cat_w(t87, Z1);
			sta_u32(t88, t62, t0);
		}
	}
}

/// `src_item`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifdb728fab4074299(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, mut x1: R<1>, x2: &mut R<1>, x3: &mut R<1>) -> [[u8; 80]; 8] {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
	let mut x4 = [[0u8; 80]; 8];
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z1; 2];
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	let t0 = i16b54f199ba73658(l, lid0, live, a0, a1);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
	x5 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = splat(if true { u32::MAX } else { 0 });
		t2 = R([vandq_u32(t2[0], t3[0])]);
		if !any(&t2) { break; }
		let t4 = iota(0u32);
		let t5 = ix_on(t2, t4);
		let t6 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t5, 80);
		let t7 = ix_on(t2, t4);
		let t8 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t7, 80);
		x6 = R([vsubq_u32(t6[0], t8[0])]);
		let t9: R<1>;
		let t10 = bits(&t2);
		if t10.count_ones() <= 2 {
			let mut t11 = [0u32; 8];
			let mut t12 = t10;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
				let t14 = iee711960cdf35c4e(l, lid0, splat(u32::MAX), t13);
				t11[j] = t14;
			}
			t9 = core::mem::transmute::<[u32; 8], R<1>>(t11);
		} else {
			t9 = i509417f24d424a76(l, lid0, t2, x4.as_mut_ptr() as *const u8, 0u32);
		}
		x7 = t9;
		let t15: R<1> = R([vaddq_u32(x6[0], x7[0])]);
		let t16: R<1> = R([vcltq_u32(x1[0], t15[0])]);
		let t17 = splat(if x5.wrapping_add(1u32) == a2 { u32::MAX } else { 0 });
		let t18: R<1> = R([vorrq_u32(t16[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(t2[0], t18[0])]);
		if any(&t19) {
			let t20: R<1> = R([vcgeq_u32(x1[0], x6[0])]);
			(*x3) = R([vbslq_u32(t19[0], t20[0], (*x3)[0])]);
			let mut t21 = Z1;
			let t22: R<1> = R([vandq_u32(t19[0], (*x3)[0])]);
			let t23: R<1> = R([vbicq_u32(t19[0], (*x3)[0])]);
			if any(&t22) {
				let t24 = ix_on(t22, t4);
				let t25 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t24, 80);
				let t26 = ix_on(t22, t4);
				let t27 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t26, 80);
				let t28: R<1>;
				let t29 = bits(&t22);
				if t29.count_ones() <= 2 {
					let t30 = core::mem::transmute::<R<2>, [u32; 16]>(t27);
					let mut t31 = [0u32; 8];
					let mut t32 = t29;
					while t32 != 0 {
						let j = t32.trailing_zeros() as usize;
						t32 &= t32 - 1;
						let t33 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), ((t30[8 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8);
						t31[j] = t33;
					}
					t28 = core::mem::transmute::<[u32; 8], R<1>>(t31);
				} else {
					t28 = i802454d4e888592b(l, lid0, t22, t27);
				}
				let t34: R<1> = R([vaddq_u32(t28[0], x1[0])]);
				let t35: R<1> = R([vsubq_u32(t34[0], x6[0])]);
				let t36: R<2>;
				let t37 = bits(&t22);
				if t37.count_ones() <= 2 {
					let t38 = core::mem::transmute::<R<2>, [u32; 16]>(t25);
					let t39 = core::mem::transmute::<R<1>, [u32; 8]>(t35);
					let mut t40 = [0u32; 16];
					let mut t41 = t37;
					while t41 != 0 {
						let j = t41.trailing_zeros() as usize;
						t41 &= t41 - 1;
						let t42 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), ((t38[8 + j] as u64) << 32 | t38[j] as u64) as usize as *const u8, t39[j], 1u32);
						t40[j] = vgetq_lane_u32::<0>(t42[0]);
						t40[8 + j] = vgetq_lane_u32::<0>(t42[1]);
					}
					t36 = core::mem::transmute::<[u32; 16], R<2>>(t40);
				} else {
					let t43 = splat(1u32);
					t36 = i8662c43f4e55a1aa(l, lid0, t22, t25, t35, t43);
				}
				let t44: R<1> = R([t36[0]]);
				t21 = R([vbslq_u32(t22[0], t44[0], t21[0])]);
			}
			if any(&t23) {
				let t45 = ix_on(t23, t4);
				let t46 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t45, 80);
				let t47: R<1> = R([vaddq_u32(t46[0], x1[0])]);
				t21 = R([vbslq_u32(t23[0], t47[0], t21[0])]);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t19[0], t21[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			let t48 = core::mem::transmute::<R<1>, [u32; 8]>(t19);
			for j in 0..8 { if t48[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		let t49: R<1> = R([vandq_u32(t2[0], live[0])]);
		if any(&t49) {
			let t50: R<1> = R([vaddq_u32(x6[0], x7[0])]);
			x1 = R([vsubq_u32(x1[0], t50[0])]);
			let t51 = ix_on(t49, t4);
			let t52 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t51, 80);
			let t53 = splat64(a0 as usize as u64);
			let t54 = i8606449c724b172b(l, lid0, t49, t53, t52);
			let t55 = core::mem::transmute::<R<1>, [u32; 8]>(t49);
			for j in 0..8 { if t55[j] != 0 { core::ptr::copy(((t54.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
		}
		let t56: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t57 = x5;
		x5 = x5.wrapping_add(1u32);
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
	res
}


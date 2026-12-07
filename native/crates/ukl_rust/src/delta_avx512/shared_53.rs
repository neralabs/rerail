//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wave_head_settle_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id9894435099233ac(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x23 = [[0u8; 24]; 16];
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
	let mut x22: u32 = 0;
	let [mut x19, mut x20, mut x21, mut x24, mut x25, mut x26, mut x27, mut x28, mut x29, mut x32, mut x33, mut x34, mut x35, mut x36, mut x37] = [Z1; 15];
	let [mut x30, mut x31, mut x38] = [Z2; 3];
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
		let t16 = splat(1610612737u32);
		let t17: R<1> = R([vcneq_u32(t15[0], t16[0])]);
		let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
		{
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		if any(&live) {
			x17 = (arg2 as *const u32).read_unaligned();
			x18 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
			let t19 = splat64(x15 as usize as u64);
			let t20 = Z1;
			let t21 = i5eb6b67aede8ef98(l, lid0, live, t19, t0, t20);
			let t22 = ix_on(live, t21);
			let t23 = ld_u32(x15 as *const u8, t22, 1);
			let t24 = splat64(x11 as usize as u64);
			let t25 = splat(x17);
			x19 = i3268e3e4b94dcb0a(l, lid0, live, t24, t23, t25);
			x20 = ie00a8a1718ee4510(l, lid0, live, x11, x14, x15, t0, x17);
			x21 = ic92cc287aa5a0ef8(l, lid0, live, x11, x14, x15, t0, x17, x18);
			let t26 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t27 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(15u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t28 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t29 = ie9b6294900e29a40(l, lid0, live, arg1, t26, t27, 5u32, x18, 2u32, t28);
			let t30 = i88e3c2c20244bd84(l, lid0, live, x11, x14, x15, t0, x17, x18, x23.as_mut_ptr() as *const u8, 0u32);
			let t31: R<1> = R([vandq_u32(live[0], t30[0])]);
			if any(&t31) {
				let t32: R<2>;
				let t33 = bits(&t31);
				if t33.count_ones() <= 2 {
					let mut t34 = [0u32; 32];
					let mut t35 = t33;
					while t35 != 0 {
						let j = t35.trailing_zeros() as usize;
						t35 &= t35 - 1;
						let t36 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(17u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						let t37: u64 = t36 as usize as u64;
						t34[j] = t37 as u32;
						t34[16 + j] = (t37 >> 32) as u32;
					}
					t32 = core::mem::transmute::<[u32; 32], R<2>>(t34);
				} else {
					let t38 = i23fa898e87babca6(l, lid0, t31, arg0, (arg1.wrapping_add(17u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					t32 = splat64(t38 as usize as u64);
				}
				let t39 = ifd549face8baa26a(l, lid0, t31, arg0, x11, x12, x13, x14, t29.as_ptr(), x15, x16, t32, t0, x19, x21, x23.as_mut_ptr() as *const u8, 0u32, (arg2.wrapping_add(8usize) as *const u32).read_unaligned(), x17, x18);
				let t40: R<1> = R([vmvnq_u32(t39[0])]);
				let t41: R<1> = R([vandq_u32(t31[0], t40[0])]);
				{
					let t42: R<2>;
					let t43 = bits(&t41);
					if t43.count_ones() <= 2 {
						let mut t44 = [0u32; 32];
						let mut t45 = t43;
						while t45 != 0 {
							let j = t45.trailing_zeros() as usize;
							t45 &= t45 - 1;
							let t46 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t47: u64 = t46 as usize as u64;
							t44[j] = t47 as u32;
							t44[16 + j] = (t47 >> 32) as u32;
						}
						t42 = core::mem::transmute::<[u32; 32], R<2>>(t44);
					} else {
						let t48 = i23fa898e87babca6(l, lid0, t41, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t42 = splat64(t48 as usize as u64);
					}
					i0d994228bff00758(l, lid0, t41, t42, arg5, 3u32);
				}
				live = R([vbicq_u32(live[0], t31[0])]);
			}
			if any(&live) {
				let t49 = i4abf703d0837b218(l, lid0, live, x11, x19);
				let t50: R<1> = R([vandq_u32(live[0], t49[0])]);
				if any(&t50) {
					x24 = ie64d4a454a9e2c78(l, lid0, t50, arg0, x11, x12, x13, x14, t29.as_ptr(), x15, x16, t0, x19, x21, x17, x18);
					let t51: R<1>;
					let t52 = bits(&t50);
					if t52.count_ones() <= 2 {
						let t53 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
						let mut t54 = [0u32; 16];
						let mut t55 = t52;
						while t55 != 0 {
							let j = t55.trailing_zeros() as usize;
							t55 &= t55 - 1;
							let t56 = i0a7eb0a490c131f0(l, lid0, splat(u32::MAX), x11, t53[j]);
							t54[j] = t56;
						}
						t51 = core::mem::transmute::<[u32; 16], R<1>>(t54);
					} else {
						t51 = ifbdf1c5eaa55e07d(l, lid0, t50, x11, x19);
					}
					x25 = t51;
					let t57: R<1>;
					let t58 = bits(&t50);
					if t58.count_ones() <= 2 {
						let mut t59 = [0u32; 16];
						let mut t60 = t58;
						while t60 != 0 {
							let j = t60.trailing_zeros() as usize;
							t60 &= t60 - 1;
							let t61 = iac98eb167ddd3456(l, lid0, splat(u32::MAX), x11, x14, x15, x10.wrapping_add(j as u32), x17);
							t59[j] = vgetq_lane_u32::<0>(t61[0]);
						}
						t57 = core::mem::transmute::<[u32; 16], R<1>>(t59);
					} else {
						t57 = i07d0154cb42a5f54(l, lid0, t50, x11, x14, x15, t0, x17);
					}
					x26 = t57;
					let t62 = splat(4294967295u32);
					let t63: R<1> = R([vceqq_u32(x26[0], t62[0])]);
					let mut t64 = Z1;
					let t65: R<1> = R([vandq_u32(t50[0], t63[0])]);
					let t66: R<1> = R([vbicq_u32(t50[0], t63[0])]);
					{
						t64 = R([vbslq_u32(t65[0], t62[0], t64[0])]);
					}
					if any(&t66) {
						let t67: R<1>;
						let t68 = bits(&t66);
						if t68.count_ones() <= 2 {
							let t69 = core::mem::transmute::<R<1>, [u32; 16]>(x26);
							let mut t70 = [0u32; 16];
							let mut t71 = t68;
							while t71 != 0 {
								let j = t71.trailing_zeros() as usize;
								t71 &= t71 - 1;
								let t72 = i096e30986a79374c(l, lid0, splat(u32::MAX), x14, t69[j], 2u32);
								t70[j] = t72;
							}
							t67 = core::mem::transmute::<[u32; 16], R<1>>(t70);
						} else {
							let t73 = splat64(x14 as usize as u64);
							t67 = i5fc9e3d704c246fd(l, lid0, t66, t73, x26, 2u32);
						}
						t64 = R([vbslq_u32(t66[0], t67[0], t64[0])]);
					}
					x27 = t64;
					x28 = i839886fbcd4be0ab(l, lid0, t50, arg0, x16, x24, x25, x27);
					let t74: R<1> = R([vceqq_u32(x28[0], t62[0])]);
					let mut t75 = Z2;
					let t76: R<1> = R([vandq_u32(t50[0], t74[0])]);
					let t77: R<1> = R([vbicq_u32(t50[0], t74[0])]);
					{
						let t78 = splat64(0i64 as u64);
						t75 = R(core::array::from_fn(|r| vbslq_u32(t76[0], t78[r], t75[r])));
					}
					if any(&t77) {
						let t79 = splat64(arg0 as usize as u64);
						let t80 = i35c2d45e0abb7129(l, lid0, t77, t79, x27, x28, x25);
						t75 = R(core::array::from_fn(|r| vbslq_u32(t77[0], t80[r], t75[r])));
					}
					let t81: R<1>;
					let t82 = bits(&t50);
					if t82.count_ones() <= 2 {
						let t83 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
						let mut t84 = [0u32; 16];
						let mut t85 = t82;
						while t85 != 0 {
							let j = t85.trailing_zeros() as usize;
							t85 &= t85 - 1;
							let t86 = ia9eea6f7ff942b5a(l, lid0, splat(u32::MAX), x16, t83[j]);
							t84[j] = t86;
						}
						t81 = core::mem::transmute::<[u32; 16], R<1>>(t84);
					} else {
						t81 = ibd061457d81b382a(l, lid0, t50, x16, x24);
					}
					let t87 = splat(8u32);
					let t88: R<1> = R([vmulq_u32(t87[0], x25[0])]);
					let t89: R<1> = R([vaddq_u32(t81[0], t88[0])]);
					let t90 = words1(t89);
					stj_u64(t50, t75, |j| (x16 as *mut u8).add(t90[j] as usize * 1));
					let t91: R<2>;
					let t92 = bits(&t50);
					if t92.count_ones() <= 2 {
						let t93 = core::mem::transmute::<R<1>, [u32; 16]>(x24);
						let mut t94 = [0u32; 32];
						let mut t95 = t92;
						while t95 != 0 {
							let j = t95.trailing_zeros() as usize;
							t95 &= t95 - 1;
							let t96 = i6b5f42f5580ce218(l, lid0, splat(u32::MAX), x16, t93[j]);
							let t97: u64 = t96 as u64;
							t94[j] = t97 as u32;
							t94[16 + j] = (t97 >> 32) as u32;
						}
						t91 = core::mem::transmute::<[u32; 32], R<2>>(t94);
					} else {
						t91 = i3428aa567cd1dffa(l, lid0, t50, x16, x24);
					}
					let t98 = eq64(t91, splat64(0i64 as u64));
					let t99: R<1> = R([vandq_u32(t50[0], t98[0])]);
					{
						let t100: R<1>;
						let t101 = bits(&t99);
						if t101.count_ones() <= 2 {
							let mut t102 = [0u32; 16];
							let mut t103 = t101;
							while t103 != 0 {
								let j = t103.trailing_zeros() as usize;
								t103 &= t103 - 1;
								let t104 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x15, x10.wrapping_add(j as u32), 3u32);
								t102[j] = t104;
							}
							t100 = core::mem::transmute::<[u32; 16], R<1>>(t102);
						} else {
							let t105 = splat64(x15 as usize as u64);
							t100 = i5eb6b67aede8ef98(l, lid0, t99, t105, t0, t12);
						}
						let t106 = splat(1879048190u32);
						let t107 = words1(t100);
						stj_u32(t99, t106, |j| (x15 as *mut u8).add(t107[j] as usize * 1));
					}
				}
				let t108: R<1> = R([vbicq_u32(live[0], t49[0])]);
				if any(&t108) {
					let t109 = splat(4294967295u32);
					let t110: R<1> = R([vcneq_u32(x20[0], t109[0])]);
					let t111: R<1> = R([vandq_u32(t108[0], t110[0])]);
					if any(&t111) {
						x29 = ie64d4a454a9e2c78(l, lid0, t111, arg0, x11, x12, x13, x14, t29.as_ptr(), x15, x16, t0, x19, x21, x17, x18);
						let t112: R<1>;
						let t113 = bits(&t111);
						if t113.count_ones() <= 2 {
							let t114 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
							let mut t115 = [0u32; 16];
							let mut t116 = t113;
							while t116 != 0 {
								let j = t116.trailing_zeros() as usize;
								t116 &= t116 - 1;
								let t117 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), x11, t114[j]);
								t115[j] = t117;
							}
							t112 = core::mem::transmute::<[u32; 16], R<1>>(t115);
						} else {
							let t118 = splat64(x11 as usize as u64);
							t112 = i6b371e870e33c626(l, lid0, t111, t118, x19);
						}
						x30 = ided61ca77ca94c2b(l, lid0, t111, arg0, x14, x16, x29, t112, x20);
						let t119 = splat(4u32);
						let t120: R<1> = R([vmulq_u32(t119[0], x29[0])]);
						let t121 = splat(1u32);
						let t122: R<1> = R([vaddq_u32(t120[0], t121[0])]);
						let t123: R<1> = R([vmulq_u32(t119[0], t122[0])]);
						let t124 = splat(384u32);
						let t125: R<1> = R([vaddq_u32(t124[0], t123[0])]);
						let t126 = ix_on(t111, t125);
						let t127 = ld_u32(x16 as *const u8, t126, 1);
						let t128 = sx64(t127);
						x31 = x30 + t128;
						let t129 = lt64s(x31, splat64(0i64 as u64));
						let t130: R<1> = R([vandq_u32(t111[0], t129[0])]);
						if any(&t130) {
							let t131: R<2>;
							let t132 = bits(&t130);
							if t132.count_ones() <= 2 {
								let mut t133 = [0u32; 32];
								let mut t134 = t132;
								while t134 != 0 {
									let j = t134.trailing_zeros() as usize;
									t134 &= t134 - 1;
									let t135 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
									let t136: u64 = t135 as usize as u64;
									t133[j] = t136 as u32;
									t133[16 + j] = (t136 >> 32) as u32;
								}
								t131 = core::mem::transmute::<[u32; 32], R<2>>(t133);
							} else {
								let t137 = i23fa898e87babca6(l, lid0, t130, arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
								t131 = splat64(t137 as usize as u64);
							}
							i0d994228bff00758(l, lid0, t130, t131, arg5, 3u32);
							live = R([vbicq_u32(live[0], t130[0])]);
						}
						let t138: R<1> = R([vandq_u32(t111[0], live[0])]);
						if any(&t138) {
							let t139: R<1> = R([x30[0]]);
							let t140: R<1> = R([vmulq_u32(t119[0], x29[0])]);
							let t141 = splat(2u32);
							let t142: R<1> = R([vaddq_u32(t140[0], t141[0])]);
							let t143: R<1> = R([vmulq_u32(t119[0], t142[0])]);
							let t144: R<1> = R([vaddq_u32(t124[0], t143[0])]);
							let t145 = words1(t144);
							stj_u32(t138, t139, |j| (x16 as *mut u8).add(t145[j] as usize * 1));
							let t146 = eq64(x30, splat64(0i64 as u64));
							let t147 = eq64(x31, splat64(0i64 as u64));
							let t148: R<1> = R([vshrq_n_u32::<31>(t146[0])]);
							let t149: R<1> = R([vshrq_n_u32::<31>(t147[0])]);
							let t150: R<1> = R([vceqq_u32(t148[0], t149[0])]);
							let t151: R<1> = R([vandq_u32(t138[0], t150[0])]);
							{
								let t152: R<1>;
								let t153 = bits(&t151);
								if t153.count_ones() <= 2 {
									let mut t154 = [0u32; 16];
									let mut t155 = t153;
									while t155 != 0 {
										let j = t155.trailing_zeros() as usize;
										t155 &= t155 - 1;
										let t156 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x15, x10.wrapping_add(j as u32), 3u32);
										t154[j] = t156;
									}
									t152 = core::mem::transmute::<[u32; 16], R<1>>(t154);
								} else {
									let t157 = splat64(x15 as usize as u64);
									t152 = i5eb6b67aede8ef98(l, lid0, t151, t157, t0, t12);
								}
								let t158 = splat(1879048190u32);
								let t159 = words1(t152);
								stj_u32(t151, t158, |j| (x15 as *mut u8).add(t159[j] as usize * 1));
							}
						}
					}
					let t160: R<1> = R([vbicq_u32(t108[0], t110[0])]);
					if any(&t160) {
						let t161: R<1>;
						let t162 = bits(&t160);
						if t162.count_ones() <= 2 {
							let mut t163 = [0u32; 16];
							let mut t164 = t162;
							while t164 != 0 {
								let j = t164.trailing_zeros() as usize;
								t164 &= t164 - 1;
								let t165 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x15, x10.wrapping_add(j as u32), 2u32);
								t163[j] = t165;
							}
							t161 = core::mem::transmute::<[u32; 16], R<1>>(t163);
						} else {
							let t166 = splat64(x15 as usize as u64);
							let t167 = splat(2u32);
							t161 = i5eb6b67aede8ef98(l, lid0, t160, t166, t0, t167);
						}
						let t168 = ix_on(t160, t161);
						let t169 = ld_u32(x15 as *const u8, t168, 1);
						let t170 = splat(0i32 as u32);
						let t171: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t169[0]), vreinterpretq_s32_u32(t170[0]))]);
						let t172: R<1> = R([vandq_u32(t160[0], t171[0])]);
						let mut t173: R<1> = t171;
						if any(&t172) {
							let t174: R<1>;
							let t175 = bits(&t172);
							if t175.count_ones() <= 2 {
								let mut t176 = [0u32; 16];
								let mut t177 = t175;
								while t177 != 0 {
									let j = t177.trailing_zeros() as usize;
									t177 &= t177 - 1;
									let t178 = iac98eb167ddd3456(l, lid0, splat(u32::MAX), x11, x14, x15, x10.wrapping_add(j as u32), x17);
									t176[j] = vgetq_lane_u32::<0>(t178[0]);
								}
								t174 = core::mem::transmute::<[u32; 16], R<1>>(t176);
							} else {
								t174 = i07d0154cb42a5f54(l, lid0, t172, x11, x14, x15, t0, x17);
							}
							let t179: R<1> = R([vcneq_u32(t174[0], t109[0])]);
							t173 = R([vbslq_u32(t172[0], t179[0], t173[0])]);
						}
						let t180: R<1> = R([vandq_u32(t160[0], t173[0])]);
						if any(&t180) {
							let t181: R<1>;
							let t182 = bits(&t180);
							if t182.count_ones() <= 2 {
								let mut t183 = [0u32; 16];
								let mut t184 = t182;
								while t184 != 0 {
									let j = t184.trailing_zeros() as usize;
									t184 &= t184 - 1;
									let t185 = iac98eb167ddd3456(l, lid0, splat(u32::MAX), x11, x14, x15, x10.wrapping_add(j as u32), x17);
									t183[j] = vgetq_lane_u32::<0>(t185[0]);
								}
								t181 = core::mem::transmute::<[u32; 16], R<1>>(t183);
							} else {
								t181 = i07d0154cb42a5f54(l, lid0, t180, x11, x14, x15, t0, x17);
							}
							x32 = t181;
							let t186 = splat(2147483647u32);
							x33 = R([vandq_u32(x21[0], t186[0])]);
							let t187 = ie64d4a454a9e2c78(l, lid0, t180, arg0, x11, x12, x13, x14, t29.as_ptr(), x15, x16, t0, x19, x33, x17, x18);
							x34 = R([vcneq_u32(t187[0], t109[0])]);
							x35 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							let t188 = splat(x18.wrapping_mul(8u32));
							let t189: R<1> = R([vaddq_u32(t188[0], x33[0])]);
							let t190: R<1>;
							let t191 = bits(&t180);
							if t191.count_ones() <= 2 {
								let t192 = core::mem::transmute::<R<1>, [u32; 16]>(t189);
								let mut t193 = [0u32; 16];
								let mut t194 = t191;
								while t194 != 0 {
									let j = t194.trailing_zeros() as usize;
									t194 &= t194 - 1;
									let t195 = i793a484afe7d18bd(l, lid0, splat(u32::MAX), x14, t192[j]);
									t193[j] = if t195 { u32::MAX } else { 0 };
								}
								t190 = core::mem::transmute::<[u32; 16], R<1>>(t193);
							} else {
								let t196 = splat64(x14 as usize as u64);
								t190 = i34384edc517d1117(l, lid0, t180, t196, t189);
							}
							let t197 = splat(if (t29.as_ptr().wrapping_add(40usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
							let t198: R<1> = R([vandq_u32(t190[0], t197[0])]);
							let t199: R<1> = R([vandq_u32(t180[0], t198[0])]);
							if any(&t199) {
								x36 = ie64d4a454a9e2c78(l, lid0, t199, arg0, x11, x12, x13, x14, t29.as_ptr(), x15, x16, t0, x19, x21, x17, x18);
								let t200: R<1>;
								let t201 = bits(&t199);
								if t201.count_ones() <= 2 {
									let t202 = core::mem::transmute::<R<1>, [u32; 16]>(x19);
									let mut t203 = [0u32; 16];
									let mut t204 = t201;
									while t204 != 0 {
										let j = t204.trailing_zeros() as usize;
										t204 &= t204 - 1;
										let t205 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), x11, t202[j]);
										t203[j] = t205;
									}
									t200 = core::mem::transmute::<[u32; 16], R<1>>(t203);
								} else {
									let t206 = splat64(x11 as usize as u64);
									t200 = i6b371e870e33c626(l, lid0, t199, t206, x19);
								}
								x37 = i3e55c1767a9e4508(l, lid0, t199, arg0, x14, x16, x36, t200, x32);
								let t207 = splat(4u32);
								let t208: R<1> = R([vmulq_u32(t207[0], x36[0])]);
								let t209 = splat(2u32);
								let t210: R<1> = R([vaddq_u32(t208[0], t209[0])]);
								let t211: R<1> = R([vmulq_u32(t207[0], t210[0])]);
								let t212 = splat(384u32);
								let t213: R<1> = R([vaddq_u32(t212[0], t211[0])]);
								let t214 = ix_on(t199, t213);
								let t215 = ld_u32(x16 as *const u8, t214, 1);
								let t216: R<1> = R([vsubq_u32(t109[0], t215[0])]);
								x38 = cat_w(lo(t216), Z1);
								let t217: R<1> = R([vceqq_u32(x37[0], t109[0])]);
								let t218: R<1> = R([vbicq_u32(t199[0], t217[0])]);
								let mut t219: R<1> = t217;
								if any(&t218) {
									let t220: R<1>;
									let t221 = bits(&t218);
									if t221.count_ones() <= 2 {
										let t222 = core::mem::transmute::<R<1>, [u32; 16]>(x32);
										let mut t223 = [0u32; 16];
										let mut t224 = t221;
										while t224 != 0 {
											let j = t224.trailing_zeros() as usize;
											t224 &= t224 - 1;
											let t225 = i096e30986a79374c(l, lid0, splat(u32::MAX), x14, t222[j], 2u32);
											t223[j] = t225;
										}
										t220 = core::mem::transmute::<[u32; 16], R<1>>(t223);
									} else {
										let t226 = splat64(x14 as usize as u64);
										t220 = i5fc9e3d704c246fd(l, lid0, t218, t226, x32, 2u32);
									}
									let t227: R<1>;
									let t228 = bits(&t218);
									if t228.count_ones() <= 2 {
										let t229 = core::mem::transmute::<R<1>, [u32; 16]>(x32);
										let mut t230 = [0u32; 16];
										let mut t231 = t228;
										while t231 != 0 {
											let j = t231.trailing_zeros() as usize;
											t231 &= t231 - 1;
											let t232 = i096e30986a79374c(l, lid0, splat(u32::MAX), x14, t229[j], 1u32);
											t230[j] = t232;
										}
										t227 = core::mem::transmute::<[u32; 16], R<1>>(t230);
									} else {
										let t233 = splat64(x14 as usize as u64);
										t227 = i5fc9e3d704c246fd(l, lid0, t218, t233, x32, 1u32);
									}
									let t234 = splat(1u32);
									let t235: R<1> = R([vsubq_u32(t227[0], t234[0])]);
									let t236 = splat64(arg0 as usize as u64);
									let t237 = i35c2d45e0abb7129(l, lid0, t218, t236, t220, x37, t235);
									let t238 = lt64s(t237, x38);
									t219 = R([vbslq_u32(t218[0], t238[0], t219[0])]);
								}
								x35 = R([vbslq_u32(t199[0], t219[0], x35[0])]);
							}
							let t239: R<1> = R([vorrq_u32(x34[0], x35[0])]);
							let t240: R<1> = R([vandq_u32(t180[0], t239[0])]);
							{
								let t241: R<1>;
								let t242 = bits(&t240);
								if t242.count_ones() <= 2 {
									let mut t243 = [0u32; 16];
									let mut t244 = t242;
									while t244 != 0 {
										let j = t244.trailing_zeros() as usize;
										t244 &= t244 - 1;
										let t245 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x15, x10.wrapping_add(j as u32), 3u32);
										t243[j] = t245;
									}
									t241 = core::mem::transmute::<[u32; 16], R<1>>(t243);
								} else {
									let t246 = splat64(x15 as usize as u64);
									t241 = i5eb6b67aede8ef98(l, lid0, t240, t246, t0, t12);
								}
								let t247 = splat(1879048191u32);
								let t248 = words1(t241);
								stj_u32(t240, t247, |j| (x15 as *mut u8).add(t248[j] as usize * 1));
							}
						}
					}
				}
			}
		}
	}
}

/// `wv_xfits_but`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id9c6328bb3800e2a(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<1>, x4: R<1>, x5: R<1>) -> R<1> {
	let mut x6: u32 = 0;
	let mut x7 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x0i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 144);
		let t4: R<1>;
		let t5 = bits(&t0);
		if t5.count_ones() <= 2 {
			let t6 = core::mem::transmute::<R<2>, [u32; 32]>(t3);
			let t7 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t8 = [0u32; 16];
			let mut t9 = t5;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t6[16 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8, t7[j]);
				t8[j] = t10;
			}
			t4 = core::mem::transmute::<[u32; 16], R<1>>(t8);
		} else {
			t4 = i6b371e870e33c626(l, lid0, t0, t3, x1);
		}
		let t11 = splat(x6);
		let t12: R<1> = R([vcltq_u32(t11[0], t4[0])]);
		t0 = R([vandq_u32(t0[0], t12[0])]);
		if !any(&t0) { break; }
		let t13: R<1>;
		let t14 = bits(&t0);
		if t14.count_ones() <= 2 {
			let t15 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
			let mut t16 = [0u32; 16];
			let mut t17 = t14;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t15[j], x6);
				t16[j] = t18;
			}
			t13 = core::mem::transmute::<[u32; 16], R<1>>(t16);
		} else {
			let t19 = splat(x6);
			t13 = i76407ef7fb0397e1(l, lid0, t0, x1, t19);
		}
		x7 = t13;
		let t20 = ix_on(t0, t1);
		let t21 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t20, 144);
		let t22: R<1> = R([x7[0]]);
		let t23 = t21 + cat_w(t22, Z1);
		let t24 = lda_u32(t23, t0);
		let t25 = splat(3u32);
		let t26: R<1> = R([vceqq_u32(t24[0], t25[0])]);
		let t27: R<1> = R([vandq_u32(t0[0], t26[0])]);
		if any(&t27) {
			let t28 = ix_on(t27, t1);
			let t29 = ld_u64(x0b as *const u8, t28, 144);
			let t30 = ix_on(t27, t1);
			let t31 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t30, 144);
			let t32 = splat(x6);
			let t33 = i207e83a83be27c4a(l, lid0, t27, t29, t31, x2, x3, x4, t32);
			let t34 = ix_on(t27, t1);
			let t35 = ld_u64(x0b as *const u8, t34, 144);
			let t36 = ix_on(t27, t1);
			let t37 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t36, 144);
			let t38 = ix_on(t27, t1);
			let t39 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t38, 144);
			let t40 = splat(4u32);
			let t41: R<1> = R([vaddq_u32(x7[0], t40[0])]);
			let t42: R<1> = R([t41[0]]);
			let t43 = t39 + cat_w(t42, Z1);
			let t44 = lda_u32(t43, t27);
			let t45: R<1> = R([vshlq_u32(t44[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
			let t46 = splat(255u32);
			let t47: R<1> = R([vandq_u32(t45[0], t46[0])]);
			let t48 = i207e83a83be27c4a(l, lid0, t27, t35, t37, x2, x3, x4, t47);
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
			let t53 = splat(x6);
			let t54: R<1> = R([vcneq_u32(t53[0], x5[0])]);
			let t55: R<1> = R([vandq_u32(t52[0], t54[0])]);
			let mut t56: R<1> = t54;
			if any(&t55) {
				let t57: R<1>;
				let t58 = bits(&t55);
				if t58.count_ones() <= 2 {
					let t59 = core::mem::transmute::<R<1>, [u32; 16]>(x1);
					let mut t60 = [0u32; 16];
					let mut t61 = t58;
					while t61 != 0 {
						let j = t61.trailing_zeros() as usize;
						t61 &= t61 - 1;
						let t62 = i72d6b5eb232a9d4f(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(144)), t59[j], x6);
						t60[j] = vgetq_lane_u32::<0>(t62[0]);
					}
					t57 = core::mem::transmute::<[u32; 16], R<1>>(t60);
				} else {
					let t63 = splat(x6);
					t57 = i7d10cabd64bf9f34(l, lid0, t55, x0b, x0i, x1, t63);
				}
				t56 = R([vbslq_u32(t55[0], t57[0], t56[0])]);
			}
			let t64: R<1> = R([vandq_u32(t52[0], t56[0])]);
			let mut t65: R<1> = t56;
			if any(&t64) {
				let t66 = ix_on(t64, t1);
				let t67 = ld_u64(x0b as *const u8, t66, 144);
				let t68 = ix_on(t64, t1);
				let t69 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t68, 144);
				let t70 = splat(x6);
				let t71 = i207e83a83be27c4a(l, lid0, t64, t67, t69, x2, x3, x4, t70);
				let t72 = splat(x6);
				let t73 = i7c801f889fef729a(l, lid0, t64, x0b, x0i, x1, t72);
				let t74 = ne64(t71, t73);
				t65 = R([vbslq_u32(t64[0], t74[0], t65[0])]);
			}
			let t75: R<1> = R([vandq_u32(t52[0], t65[0])]);
			{
				let t76 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t75[0], t76[0], res[0])]);
				live = R([vbicq_u32(live[0], t75[0])]);
			}
		}
		let t77: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t78 = x6;
		x6 = x6.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t79 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t79[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ch_reads_from`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id9dd9710a31bb56e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = 0u32;
	x5 = (x0.wrapping_add((x1.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	x6 = 0u32;
	loop {
		if !(x6 < x5) { break; }
		x7 = x1.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(x6))));
		x8 = (x0.wrapping_add((x7.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
		let mut t0: bool = (x0.wrapping_add((x7 as u64) as usize) as *const u32).read_unaligned() == 2u32;
		if t0 {
			let t1 = i7e6f951f51af87ab(l, lid0, live, x8);
			t0 = t1 == x2;
		}
		if t0 {
			let t2: u32;
			if ((x3) != (0u32)) {
				t2 = x6;
			} else {
				t2 = iacc2235152d60125(l, lid0, live, x8);
			}
			x4 = x4 | 1u32.wrapping_shl(t2 as u32);
		}
		let t3 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `merge_encplan_items_inner`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id9e30930f64222d4(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i39bffd854542be58(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 16], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i39bffd854542be58(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `runs_get`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida10d64194e4ab8c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t2 = splat(472u32);
	let t3: R<1> = R([vaddq_u32(t2[0], t1[0])]);
	let t4: R<1> = R([t3[0]]);
	let t5 = x0 + cat_w(t4, Z1);
	x3 = lda_u64(t5, live);
	let t6 = splat(376u32);
	let t7: R<1> = R([vaddq_u32(t6[0], x2[0])]);
	let t8: R<1> = R([t7[0]]);
	let t9 = x0 + cat_w(t8, Z1);
	let t10 = lda_u8(t9, live);
	let t11 = Z1;
	let t12: R<1> = R([vcneq_u32(t10[0], t11[0])]);
	let mut t13 = Z2;
	let t14: R<1> = R([vandq_u32(live[0], t12[0])]);
	let t15: R<1> = R([vbicq_u32(live[0], t12[0])]);
	{
		let t16: R<1> = R([vmulq_u32(t0[0], x1[0])]);
		let t17: R<1> = R([t16[0]]);
		let t18 = x3 + cat_w(t17, Z1);
		let t19 = x0 + t18;
		let t20 = lda_u64(t19, t14);
		t13 = R(core::array::from_fn(|r| vbslq_u32(t14[0], t20[r], t13[r])));
	}
	{
		let t21 = splat(4u32);
		let t22: R<1> = R([vmulq_u32(t21[0], x1[0])]);
		let t23: R<1> = R([t22[0]]);
		let t24 = x3 + cat_w(t23, Z1);
		let t25 = x0 + t24;
		let t26 = lda_u32(t25, t15);
		let t27 = sx64(t26);
		t13 = R(core::array::from_fn(|r| vbslq_u32(t15[0], t27[r], t13[r])));
	}
	res = t13;
	return res;
}

/// `wv_mode`.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida19f28e54f02817(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<1>) -> R<2> {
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
		let t7 = i18db69b8642cd2b6(l, lid0, t5, x0b, x0i, x1, x2, x7);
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
				let t29 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
				let t30 = core::mem::transmute::<R<1>, [u32; 16]>(t17);
				let mut t31 = [0u32; 16];
				let mut t32 = t28;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					let t33 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t29[j], t30[j]);
					t31[j] = t33;
				}
				t27 = core::mem::transmute::<[u32; 16], R<1>>(t31);
			} else {
				t27 = i76407ef7fb0397e1(l, lid0, live, x3, t17);
			}
			x8 = t27;
			let t34: R<1>;
			let t35 = bits(&live);
			if t35.count_ones() <= 2 {
				let t36 = core::mem::transmute::<R<1>, [u32; 16]>(x3);
				let mut t37 = [0u32; 16];
				let mut t38 = t35;
				while t38 != 0 {
					let j = t38.trailing_zeros() as usize;
					t38 &= t38 - 1;
					let t39 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t36[j], 1u32);
					t37[j] = t39;
				}
				t34 = core::mem::transmute::<[u32; 16], R<1>>(t37);
			} else {
				let t40 = splat(1u32);
				t34 = i76407ef7fb0397e1(l, lid0, live, x3, t40);
			}
			x9 = t34;
			let t41: R<1>;
			let t42 = bits(&live);
			if t42.count_ones() <= 2 {
				let t43 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
				let t44 = core::mem::transmute::<R<1>, [u32; 16]>(x8);
				let mut t45 = [0u32; 16];
				let mut t46 = t42;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = id042711a209e12bd(l, lid0, splat(u32::MAX), ((t43[16 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8, t44[j]);
					t45[j] = if t47 { u32::MAX } else { 0 };
				}
				t41 = core::mem::transmute::<[u32; 16], R<1>>(t45);
			} else {
				t41 = i8923314ba697ade8(l, lid0, live, x4, x8);
			}
			let t48: R<1> = R([vandq_u32(live[0], t41[0])]);
			if any(&t48) {
				x10 = i18db69b8642cd2b6(l, lid0, t48, x0b, x0i, x1, x2, x8);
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
						let t65 = core::mem::transmute::<R<2>, [u32; 32]>(x4);
						let t66 = core::mem::transmute::<R<1>, [u32; 16]>(x9);
						let mut t67 = [0u32; 16];
						let mut t68 = t64;
						while t68 != 0 {
							let j = t68.trailing_zeros() as usize;
							t68 &= t68 - 1;
							let t69 = id042711a209e12bd(l, lid0, splat(u32::MAX), ((t65[16 + j] as u64) << 32 | t65[j] as u64) as usize as *const u8, t66[j]);
							t67[j] = if t69 { u32::MAX } else { 0 };
						}
						t63 = core::mem::transmute::<[u32; 16], R<1>>(t67);
					} else {
						t63 = i8923314ba697ade8(l, lid0, t61, x4, x9);
					}
					t62 = R([vbslq_u32(t61[0], t63[0], t62[0])]);
				}
				let t70: R<1> = R([vandq_u32(live[0], t62[0])]);
				if any(&t70) {
					x11 = i18db69b8642cd2b6(l, lid0, t70, x0b, x0i, x1, x2, x9);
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

/// `ft_at`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida1ddee9d697f8f3(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i50f14941f585e4f8(l, lid0, live, x0);
	res = 384u32.wrapping_add(4u32.wrapping_mul(t0.wrapping_mul(x1).wrapping_add(x2)));
	return res;
}


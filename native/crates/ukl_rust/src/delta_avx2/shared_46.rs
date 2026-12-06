//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wave_retract_write_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id21e51621d1c336e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x26: [R<2>; 16] = [Z2; 16];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x27: u32 = 0;
	let mut x29: u32 = 0;
	let [mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24] = [Z1; 10];
	let [mut x25, mut x28] = [Z2; 2];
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
		x13 = (arg2.wrapping_add(12usize) as *const u32).read_unaligned();
		x14 = (arg2.wrapping_add(8usize) as *const u32).read_unaligned();
		x15 = i46ebc22fc159fcb3(l, lid0, live, x11, x12, x10, x13, x14);
		let t11: R<1>;
		if (8u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(8u32).wrapping_add(3u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
			let t12 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(3u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
			t11 = R(core::array::from_fn(|r| vld1q_u32((t12 as *const u32).add(8 * r))));
		} else {
			let mut t13 = Z1;
			if ((x10.wrapping_mul(8u32).wrapping_add(3u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t14 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(3u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
				let t15 = (8u32.wrapping_mul(4u32) as usize) * 1;
				t13 = ldj_u32(|j| t14.add(j * t15) as *const u8);
			} else {
				let t16: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(3u32).wrapping_mul(4u32).wrapping_add(480u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
				let t17 = ix_on(live, t16);
				t13 = ld_u32(x12 as *const u8, t17, 1);
			}
			t11 = t13;
		}
		x16 = t11;
		let t18 = splat(4294967295u32);
		let t19: R<1> = R([vceqq_u32(x15[0], t18[0])]);
		let t20 = splat(268435455u32);
		let t21: R<1> = R([vceqq_u32(x16[0], t20[0])]);
		let t22: R<1> = R([vorrq_u32(t19[0], t21[0])]);
		let t23: R<1> = R([vandq_u32(live[0], t22[0])]);
		{
			live = R([vbicq_u32(live[0], t23[0])]);
		}
		if any(&live) {
			let t24: R<1>;
			if (8u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t25 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
				t24 = R(core::array::from_fn(|r| vld1q_u32((t25 as *const u32).add(8 * r))));
			} else {
				let mut t26 = Z1;
				if ((x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
					let t27 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
					let t28 = (8u32.wrapping_mul(4u32) as usize) * 1;
					t26 = ldj_u32(|j| t27.add(j * t28) as *const u8);
				} else {
					let t29: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
					let t30 = ix_on(live, t29);
					t26 = ld_u32(x12 as *const u8, t30, 1);
				}
				t24 = t26;
			}
			x17 = t24;
			let t31: R<1>;
			if (8u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t32 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
				t31 = R(core::array::from_fn(|r| vld1q_u32((t32 as *const u32).add(8 * r))));
			} else {
				let mut t33 = Z1;
				if ((x10.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
					let t34 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
					let t35 = (8u32.wrapping_mul(4u32) as usize) * 1;
					t33 = ldj_u32(|j| t34.add(j * t35) as *const u8);
				} else {
					let t36: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(0u32).wrapping_mul(4u32).wrapping_add(480u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
					let t37 = ix_on(live, t36);
					t33 = ld_u32(x12 as *const u8, t37, 1);
				}
				t31 = t33;
			}
			x18 = t31;
			let t38 = splat64(x11 as usize as u64);
			x19 = i5fc9e3d704c246fd(l, lid0, live, t38, x18, 2u32);
			let t39: R<1>;
			if (8u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(8u32).wrapping_add(1u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
				let t40 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(1u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
				t39 = R(core::array::from_fn(|r| vld1q_u32((t40 as *const u32).add(8 * r))));
			} else {
				let mut t41 = Z1;
				if ((x10.wrapping_mul(8u32).wrapping_add(1u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&live) {
					let t42 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(1u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
					let t43 = (8u32.wrapping_mul(4u32) as usize) * 1;
					t41 = ldj_u32(|j| t42.add(j * t43) as *const u8);
				} else {
					let t44: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(1u32).wrapping_mul(4u32).wrapping_add(480u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
					let t45 = ix_on(live, t44);
					t41 = ld_u32(x12 as *const u8, t45, 1);
				}
				t39 = t41;
			}
			x20 = t39;
			let t46 = splat64(x11 as usize as u64);
			x21 = i5fc9e3d704c246fd(l, lid0, live, t46, x18, 1u32);
			x22 = i1b84dd4e4cb489a6(l, lid0, live, x17);
			x23 = ib927e19b631d6c14(l, lid0, live, x17);
			let t47 = splat(7u32);
			let t48: R<1> = R([vceqq_u32(x17[0], t47[0])]);
			let mut t49 = Z1;
			let t50: R<1> = R([vandq_u32(live[0], t48[0])]);
			let t51: R<1> = R([vbicq_u32(live[0], t48[0])]);
			if any(&t50) {
				let t52: R<1>;
				if (8u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(8u32).wrapping_add(6u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&t50) {
					let t53 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(6u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
					t52 = R(core::array::from_fn(|r| vld1q_u32((t53 as *const u32).add(8 * r))));
				} else {
					let mut t54 = Z1;
					if ((x10.wrapping_mul(8u32).wrapping_add(6u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&t50) {
						let t55 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(6u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
						let t56 = (8u32.wrapping_mul(4u32) as usize) * 1;
						t54 = ldj_u32(|j| t55.add(j * t56) as *const u8);
					} else {
						let t57: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(6u32).wrapping_mul(4u32).wrapping_add(480u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
						let t58 = ix_on(t50, t57);
						t54 = ld_u32(x12 as *const u8, t58, 1);
					}
					t52 = t54;
				}
				t49 = R([vbslq_u32(t50[0], t52[0], t49[0])]);
			}
			{
				t49 = R([vbslq_u32(t51[0], x16[0], t49[0])]);
			}
			x24 = t49;
			let t59: R<1> = R([vceqq_u32(x24[0], t20[0])]);
			let t60: R<1> = R([vandq_u32(live[0], t59[0])]);
			{
				live = R([vbicq_u32(live[0], t60[0])]);
			}
			if any(&live) {
				let t61 = splat(2u32);
				let t62: R<1> = R([vaddq_u32(t61[0], x15[0])]);
				let t63 = ix_on(live, t62);
				let t64 = arg1 as *const u32;
				let mut t65 = Z1;
				let t66 = words1(t63);
				t65 = ldj_u32(|j| t64.add(t66[j] as usize) as *const u8);
				let t67 = splat64(arg0 as usize as u64);
				x25 = i46ba30499d95dd4a(l, lid0, live, t67, t65);
				let t68 = addrs_w(x25, live);
				x27 = 0u32;
				let mut t69 = live;
				loop {
					let t70 = splat(x27);
					let t71: R<1> = R([vcltq_u32(t70[0], x21[0])]);
					t69 = R([vandq_u32(t69[0], t71[0])]);
					if !any(&t69) { break; }
					let t72 = splat64(arg0 as usize as u64);
					let t73 = splat(x27);
					x28 = i726eb9c947aab882(l, lid0, t69, t72, x19, x20, t73);
					let t74 = splat(x27.wrapping_add(1u32));
					let t75: R<1> = R([vcltq_u32(t74[0], x21[0])]);
					let t76: R<1> = R([vandq_u32(t69[0], t75[0])]);
					{
						let t77 = (x27 as u64).wrapping_mul(8u64) as usize / 8;
						x26[t77] = R(core::array::from_fn(|r| vbslq_u32(t76[0], x28[r], x26[t77][r])));
					}
					let t78: R<1> = R([vandq_u32(t69[0], x22[0])]);
					{
						let t79 = bits(&t78);
						if t79.count_ones() <= 2 {
							let t80 = core::mem::transmute::<R<2>, [u32; 16]>(x25);
							let t81 = core::mem::transmute::<R<1>, [u32; 8]>(x16);
							let t82 = core::mem::transmute::<R<2>, [u32; 16]>(x28);
							let mut t83 = t79;
							while t83 != 0 {
								let j = t83.trailing_zeros() as usize;
								t83 &= t83 - 1;
								ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t80[8 + j] as u64) << 32 | t80[j] as u64) as usize as *const u8, t81[j], x27, ((t82[8 + j] as u64) << 32 | t82[j] as u64) as i64);
							}
						} else {
							let t84 = splat(x27);
							ieada0311f9031904(l, lid0, t78, x25, x16, t84, x28);
						}
					}
					let t85: R<1> = R([vandq_u32(t69[0], x23[0])]);
					if any(&t85) {
						let t86 = splat(x27.wrapping_add(1u32));
						let t87: R<1> = R([vceqq_u32(t86[0], x21[0])]);
						let mut t88 = Z2;
						let t89: R<1> = R([vandq_u32(t85[0], t87[0])]);
						let t90: R<1> = R([vbicq_u32(t85[0], t87[0])]);
						if any(&t89) {
							let t91: R<1>;
							if (8u32.wrapping_mul(4u32)) == 4u32 && ((x10.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&t89) {
								let t92 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
								t91 = R(core::array::from_fn(|r| vld1q_u32((t92 as *const u32).add(8 * r))));
							} else {
								let mut t93 = Z1;
								if ((x10.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(480u32)) as u64) + 7 * ((8u32.wrapping_mul(4u32)) as u64) <= u32::MAX as u64 && all(&t89) {
									let t94 = (x12 as *const u8).add((x10.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(480u32) as usize) * 1);
									let t95 = (8u32.wrapping_mul(4u32) as usize) * 1;
									t93 = ldj_u32(|j| t94.add(j * t95) as *const u8);
								} else {
									let t96: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(2u32).wrapping_mul(4u32).wrapping_add(480u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
									let t97 = ix_on(t89, t96);
									t93 = ld_u32(x12 as *const u8, t97, 1);
								}
								t91 = t93;
							}
							let t98: R<1> = R([vsubq_u32(t18[0], t91[0])]);
							let t99 = cat_w(lo(t98), Z1);
							t88 = R(core::array::from_fn(|r| vbslq_u32(t89[0], t99[r], t88[r])));
						}
						{
							t88 = R(core::array::from_fn(|r| vbslq_u32(t90[0], x28[r], t88[r])));
						}
						let t100 = bits(&t85);
						if t100.count_ones() <= 2 {
							let t101 = core::mem::transmute::<R<2>, [u32; 16]>(x25);
							let t102 = core::mem::transmute::<R<1>, [u32; 8]>(x24);
							let t103 = core::mem::transmute::<R<2>, [u32; 16]>(t88);
							let mut t104 = t100;
							while t104 != 0 {
								let j = t104.trailing_zeros() as usize;
								t104 &= t104 - 1;
								ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t101[8 + j] as u64) << 32 | t101[j] as u64) as usize as *const u8, t102[j], x27, ((t103[8 + j] as u64) << 32 | t103[j] as u64) as i64);
							}
						} else {
							let t105 = splat(x27);
							ieada0311f9031904(l, lid0, t85, x25, x24, t105, t88);
						}
					}
					let t106: R<1> = R([vandq_u32(t69[0], live[0])]);
					let t107 = x27;
					x27 = x27.wrapping_add(1u32);
				}
				let t108: R<1> = R([vandq_u32(live[0], x22[0])]);
				{
					let t109 = splat((-1i32) as u32);
					i1795bd3a2d78c4bf(l, lid0, t108, x25, x16, t109);
				}
				let t110: R<1> = R([vandq_u32(live[0], x23[0])]);
				{
					let t111 = splat(1i32 as u32);
					i1795bd3a2d78c4bf(l, lid0, t110, x25, x24, t111);
				}
				if ((x14) != (4u32)) {
					return;
				}
				let t112 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t113 = ie9b6294900e29a40(l, lid0, live, arg1, x12, t112, 2u32, x13, x14, 0u64 as u64 as usize as *const u8);
				let t114 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t115 = splat(1u32);
				let t116: R<1> = R([vsubq_u32(x21[0], t115[0])]);
				let t117: R<1> = R([vshlq_u32(x15[0], vdupq_n_s32((28u32 & 31) as i32))]);
				let t118: R<1> = R([vaddq_u32(x24[0], t115[0])]);
				let t119: R<1> = R([vorrq_u32(t117[0], t118[0])]);
				let t120 = splat64(t114 as usize as u64);
				let t121 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				let t122 = t113.as_ptr();
				i1a9ca8b6f1771897(l, lid0, live, arg0, x11, t122, t120, x15, &mut x26, t116, t121, t119);
				let mut t123 = Z1;
				let t124: R<1> = R([vandq_u32(live[0], x23[0])]);
				let t125: R<1> = R([vbicq_u32(live[0], x23[0])]);
				{
					let t126 = splat(4u32);
					t123 = R([vbslq_u32(t124[0], t126[0], t123[0])]);
				}
				{
					let t127 = splat(3u32);
					t123 = R([vbslq_u32(t125[0], t127[0], t123[0])]);
				}
				let t128: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32).wrapping_add(5u32).wrapping_mul(4u32).wrapping_add(480u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32.wrapping_mul(4u32)))]);
				let t129 = words1(t128);
				stj_u32(live, t123, |j| (x12 as *mut u8).add(t129[j] as usize * 1));
				let t130: R<1> = R([vandq_u32(live[0], x23[0])]);
				{
					let t131: R<2>;
					let t132 = bits(&t130);
					if t132.count_ones() <= 2 {
						let mut t133 = [0u32; 16];
						let mut t134 = t132;
						while t134 != 0 {
							let j = t134.trailing_zeros() as usize;
							t134 &= t134 - 1;
							let t135 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t136: u64 = t135 as usize as u64;
							t133[j] = t136 as u32;
							t133[8 + j] = (t136 >> 32) as u32;
						}
						t131 = core::mem::transmute::<[u32; 16], R<2>>(t133);
					} else {
						let t137 = i23fa898e87babca6(l, lid0, t130, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t131 = splat64(t137 as usize as u64);
					}
					let t138 = splat((x12.wrapping_add(360usize) as *const u32).read_unaligned());
					i48841945a05f40a5(l, lid0, t130, t131, t138, x15, x25, x24);
				}
			}
		}
	}
}

/// `clif_f16_start_stated`.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id22197b571ecb72b(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let [mut x3, mut x5, mut x6, mut x12] = [Z1; 4];
	let [mut x4, mut x7, mut x8, mut x9, mut x10, mut x11] = [Z2; 6];
	let mut live = k;
	let mut res = Z1;
	x3 = R([vshlq_u32(x2[0], vnegq_s32(vdupq_n_s32((3u32 & 31) as i32)))]);
	x4 = ide9609e8fea1c079(l, lid0, live, x0, x1, x3);
	let t0 = splat(8u32);
	x5 = R([vmulq_u32(x3[0], t0[0])]);
	x6 = R([vsubq_u32(x2[0], x5[0])]);
	let t1 = Z1;
	let t2: R<1> = R([vceqq_u32(x6[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4: R<1> = R([x4[0]]);
		res = R([vbslq_u32(t3[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5: R<1>;
		let t6 = bits(&live);
		if t6.count_ones() <= 2 {
			let t7 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t8 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let mut t9 = [0u32; 8];
			let mut t10 = t6;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = i1949ce74b563d1ed(l, lid0, splat(u32::MAX), ((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8, ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8, 1u32);
				t9[j] = t11;
			}
			t5 = core::mem::transmute::<[u32; 8], R<1>>(t9);
		} else {
			t5 = ie7b0a19cc4546f6b(l, lid0, live, x0, x1, 1u32);
		}
		let t12 = splat(1u32);
		let t13: R<1> = R([vceqq_u32(t5[0], t12[0])]);
		let t14: R<1> = R([vandq_u32(t13[0], live[0])]);
		if any(&t14) {
			let t15: R<1> = R([vshlq_u32(x5[0], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))]);
			let t16: R<1>;
			let t17 = bits(&live);
			if t17.count_ones() <= 2 {
				let t18 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t19 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
				let t20 = core::mem::transmute::<R<1>, [u32; 8]>(t15);
				let mut t21 = [0u32; 8];
				let mut t22 = t17;
				while t22 != 0 {
					let j = t22.trailing_zeros() as usize;
					t22 &= t22 - 1;
					let t23 = i232915115eac4db6(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, 2u32, t20[j]);
					t21[j] = t23;
				}
				t16 = core::mem::transmute::<[u32; 8], R<1>>(t21);
			} else {
				t16 = id5fca817e27ac488(l, lid0, live, x0, x1, 2u32, t15);
			}
			let t24 = splat(1023u32);
			let t25: R<1> = R([vandq_u32(x5[0], t24[0])]);
			let t26: R<2>;
			let t27 = bits(&live);
			if t27.count_ones() <= 2 {
				let t28 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t29 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
				let t30 = core::mem::transmute::<R<1>, [u32; 8]>(t16);
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(t25);
				let mut t32 = [0u32; 16];
				let mut t33 = t27;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = ifdf990ae77f4e02b(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, ((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8, t30[j], t31[j], 8u32);
					let t35: u64 = t34;
					t32[j] = t35 as u32;
					t32[8 + j] = (t35 >> 32) as u32;
				}
				t26 = core::mem::transmute::<[u32; 16], R<2>>(t32);
			} else {
				t26 = id54357cdfcf8d192(l, lid0, live, x0, x1, t16, t25, 8u32);
			}
			x7 = t26;
			let t36 = splat(7u32);
			let t37: R<1> = R([vsubq_u32(t36[0], x6[0])]);
			let t38: R<1> = R([vmulq_u32(t37[0], t0[0])]);
			let t39: R<1> = R([t38[0]]);
			let t40 = shrv64(splat64(!0u64), t39);
			x8 = t40 & splat64(!255u64);
			x7 = x7 & x8;
			x9 = R(core::array::from_fn(|r| vmvnq_u32(x7[r])));
			let t41 = x9 & splat64(9187201950435737471u64);
			let t42 = t41 + splat64(9187201950435737471u64);
			let t43 = t42 | x9;
			let t44 = !t43;
			x10 = t44 & splat64(9259542123273814144u64);
			let t45 = x10 & x8;
			let t46 = eq64(t45, splat64(0u64));
			let t47: R<1> = R([vandq_u32(live[0], t46[0])]);
			if any(&t47) {
				let t48 = x7 & splat64(71777214294589695u64);
				let t49 = shr64(x7, 8u64 as u32);
				let t50 = t49 & splat64(71777214294589695u64);
				let t51 = t48 + t50;
				x7 = R(core::array::from_fn(|r| vbslq_u32(t47[0], t51[r], x7[r])));
				let t52 = x7 & splat64(281470681808895u64);
				let t53 = shr64(x7, 16u64 as u32);
				let t54 = t53 & splat64(281470681808895u64);
				let t55 = t52 + t54;
				x7 = R(core::array::from_fn(|r| vbslq_u32(t47[0], t55[r], x7[r])));
				let t56 = splat(4294967295u32);
				let t57: R<1> = R([vandq_u32(x7[0], t56[0])]);
				let t58 = shr64(x7, 32u64 as u32);
				let t59 = cat_w(t57, Z1) + t58;
				x7 = R(core::array::from_fn(|r| vbslq_u32(t47[0], t59[r], x7[r])));
				let t60 = x4 + x7;
				let t61: R<1> = R([t60[0]]);
				res = R([vbslq_u32(t47[0], t61[0], res[0])]);
				live = R([vbicq_u32(live[0], t47[0])]);
			}
		}
		if any(&live) {
			x11 = x4;
			x12 = R([vaddq_u32(x5[0], t12[0])]);
			let mut t62 = live;
			loop {
				let t63: R<1> = R([vcleq_u32(x12[0], x2[0])]);
				t62 = R([vandq_u32(t62[0], t63[0])]);
				if !any(&t62) { break; }
				let t64: R<2>;
				let t65 = bits(&t62);
				if t65.count_ones() <= 2 {
					let t66 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
					let t67 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
					let t68 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
					let mut t69 = [0u32; 16];
					let mut t70 = t65;
					while t70 != 0 {
						let j = t70.trailing_zeros() as usize;
						t70 &= t70 - 1;
						let t71 = ied1403fe4c287308(l, lid0, splat(u32::MAX), ((t66[8 + j] as u64) << 32 | t66[j] as u64) as usize as *const u8, ((t67[8 + j] as u64) << 32 | t67[j] as u64) as usize as *const u8, 1u32, t68[j]);
						t69[j] = vgetq_lane_u32::<0>(t71[0]);
						t69[8 + j] = vgetq_lane_u32::<0>(t71[1]);
					}
					t64 = core::mem::transmute::<[u32; 16], R<2>>(t69);
				} else {
					t64 = i190e9ae4ce8c7bf1(l, lid0, t62, x0, x1, 1u32, x12);
				}
				let t72 = x11 + t64;
				x11 = R(core::array::from_fn(|r| vbslq_u32(t62[0], t72[r], x11[r])));
				let t73: R<1> = R([vandq_u32(t62[0], live[0])]);
				let t74: R<1> = R([vaddq_u32(x12[0], t12[0])]);
				let t75 = x12;
				x12 = t74;
			}
			let t76: R<1> = R([x11[0]]);
			res = R([vbslq_u32(live[0], t76[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `consolidate_seal_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id2754e07a7f53db7(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ie8e9c04db039ddb3(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ie8e9c04db039ddb3(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `clif_f16_start`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id29635c653196f5d(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = id22197b571ecb72b(l, lid0, live, x0, x1, x2);
	let t1 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t2 = lda_u32(t1, live);
	res = idac1e0f63776b4cc(l, lid0, live, t0, t2);
	return res;
}

/// `merge_digests_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id2e7bd7be48bf0a0(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ia1f2cc7bc661e21e(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ia1f2cc7bc661e21e(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `clif_f16_checkpoint`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id2e8933d3af0373f(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 31], x2: R<1>) -> R<2> {
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z2;
	x3 = i52e2ee69e4207cd0(l, lid0, live, x0, &mut (*x1), 3u32);
	let t0: R<1> = R([vshlq_u32(x2[0], vnegq_s32(vdupq_n_s32((7u32 & 31) as i32)))]);
	x4 = i3a77205150eec9cd(l, lid0, live, x0, &mut (*x1), 4u32, t0);
	let t1 = splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32));
	let t2: R<1> = R([vandq_u32(x2[0], t1[0])]);
	let t3: R<1> = R([vmulq_u32(t2[0], x3[0])]);
	let t4 = ia7725bb0e3ff11f9(l, lid0, live, x0, &mut (*x1), x4, t3, 8u32);
	let t5 = i021962cfc8765814(l, lid0, live, x3);
	res = t4 & t5;
	return res;
}

/// `semi_change_semi_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id2ecb3c4445ceaac(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `merge_segments_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id34bffae966f4659(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = ia9208c479d1500b2(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = ia88c326129157283(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		iebc7bbdfb93763bd(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x10);
	}
}

/// `ch_item_flags`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id35bf2747be6f847(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((2560u32.wrapping_add(24u32.wrapping_mul(x1)).wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `wv_level`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id36e140804e3510d(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3b: *const u8, x3i: u32, x4: *const u8, x5: u32) -> R<2> {
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x6, mut x7, mut x11, mut x12, mut x13, mut x14] = [Z1; 6];
	let [mut x9, mut x15, mut x16] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x4 as usize as u64);
	let t1 = iota(x5);
	let t2 = Z1;
	let t3 = i5eb6b67aede8ef98(l, lid0, live, t0, t1, t2);
	let t4 = ix_on(live, t3);
	x6 = ld_u32(x4 as *const u8, t4, 1);
	let t5 = splat64(x1 as usize as u64);
	let t6 = i3efa102eeb2d1d20(l, lid0, live, t5, x6);
	let t7 = splat(24u32);
	let t8: R<1> = R([vaddq_u32(t6[0], t7[0])]);
	let t9 = ix_on(live, t8);
	x7 = ld_u32(x1 as *const u8, t9, 1);
	let t10 = splat64(x2 as usize as u64);
	let t11 = ia99c4d0ea262e8f3(l, lid0, live, arg0, x1, t10, x4, t1, x3b, x3i);
	x9 = splat64(0i64 as u64);
	x10 = 0u32;
	let mut t12 = live;
	let mut t13 = Z1;
	loop {
		let t14 = splat(x10);
		let t15: R<1> = R([vcltq_u32(t14[0], x7[0])]);
		t12 = R([vandq_u32(vbicq_u32(t12[0], t13[0]), t15[0])]);
		if !any(&t12) { break; }
		let mut t16 = Z1;
		let t17: R<1>;
		let t18 = bits(&t12);
		if t18.count_ones() <= 2 {
			let t19 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
			let mut t20 = [0u32; 8];
			let mut t21 = t18;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i6c26bb9a131a7cc4(l, lid0, splat(u32::MAX), x1, t19[j], x10);
				t20[j] = t22;
			}
			t17 = core::mem::transmute::<[u32; 8], R<1>>(t20);
		} else {
			let t23 = splat64(x1 as usize as u64);
			let t24 = splat(x10);
			t17 = ibc0c30cbf3bd0e8e(l, lid0, t12, t23, x6, t24);
		}
		x11 = t17;
		let t25: R<1>;
		let t26 = bits(&t12);
		if t26.count_ones() <= 2 {
			let t27 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
			let mut t28 = [0u32; 8];
			let mut t29 = t26;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = ic848a1b9e59e9e96(l, lid0, splat(u32::MAX), x1, t27[j]);
				t28[j] = t30;
			}
			t25 = core::mem::transmute::<[u32; 8], R<1>>(t28);
		} else {
			let t31 = splat64(x1 as usize as u64);
			t25 = ie3f59bb709e17b41(l, lid0, t12, t31, x11);
		}
		let t32: R<1>;
		let t33 = bits(&t12);
		if t33.count_ones() <= 2 {
			let t34 = core::mem::transmute::<R<1>, [u32; 8]>(t25);
			let mut t35 = [0u32; 8];
			let mut t36 = t33;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				let t37 = i094ffa6fb960e195(l, lid0, splat(u32::MAX), t34[j]);
				t35[j] = if t37 { u32::MAX } else { 0 };
			}
			t32 = core::mem::transmute::<[u32; 8], R<1>>(t35);
		} else {
			t32 = i432ee795c44c84ee(l, lid0, t12, t25);
		}
		let t38: R<1> = R([vandq_u32(t12[0], t32[0])]);
		if any(&t38) {
			t13 = R([vorrq_u32(t13[0], t38[0])]);
		}
		let t39: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t12[0], live[0]), t13[0]), t16[0])]);
		if any(&t39) {
			let t40: R<1>;
			let t41 = bits(&t39);
			if t41.count_ones() <= 2 {
				let t42 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
				let mut t43 = [0u32; 8];
				let mut t44 = t41;
				while t44 != 0 {
					let j = t44.trailing_zeros() as usize;
					t44 &= t44 - 1;
					let t45 = ic5dbd219deeb38f0(l, lid0, splat(u32::MAX), x1, t42[j]);
					t43[j] = t45;
				}
				t40 = core::mem::transmute::<[u32; 8], R<1>>(t43);
			} else {
				let t46 = splat64(x1 as usize as u64);
				t40 = iad5df55d7c5124bd(l, lid0, t39, t46, x11);
			}
			let t47 = splat(4294967295u32);
			let t48: R<1> = R([vceqq_u32(t40[0], t47[0])]);
			let t49: R<1> = R([vbicq_u32(t39[0], t48[0])]);
			let mut t50: R<1> = t48;
			if any(&t49) {
				let t51: R<1>;
				let t52 = bits(&t49);
				if t52.count_ones() <= 2 {
					let t53 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
					let mut t54 = [0u32; 8];
					let mut t55 = t52;
					while t55 != 0 {
						let j = t55.trailing_zeros() as usize;
						t55 &= t55 - 1;
						let t56 = i2eefbc2c77567abc(l, lid0, splat(u32::MAX), x1, t53[j]);
						t54[j] = t56;
					}
					t51 = core::mem::transmute::<[u32; 8], R<1>>(t54);
				} else {
					let t57 = splat64(x1 as usize as u64);
					t51 = i1501218a68f73c85(l, lid0, t49, t57, x11);
				}
				let t58 = splat(255u32);
				let t59: R<1> = R([vcneq_u32(t51[0], t58[0])]);
				t50 = R([vbslq_u32(t49[0], t59[0], t50[0])]);
			}
			let t60: R<1> = R([vbicq_u32(t39[0], t50[0])]);
			let mut t61: R<1> = t50;
			if any(&t60) {
				let t62: R<1>;
				let t63 = bits(&t60);
				if t63.count_ones() <= 2 {
					let t64 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
					let mut t65 = [0u32; 8];
					let mut t66 = t63;
					while t66 != 0 {
						let j = t66.trailing_zeros() as usize;
						t66 &= t66 - 1;
						let t67 = ic848a1b9e59e9e96(l, lid0, splat(u32::MAX), x1, t64[j]);
						t65[j] = t67;
					}
					t62 = core::mem::transmute::<[u32; 8], R<1>>(t65);
				} else {
					let t68 = splat64(x1 as usize as u64);
					t62 = ie3f59bb709e17b41(l, lid0, t60, t68, x11);
				}
				let t69 = splat(7u32);
				let t70: R<1> = R([vceqq_u32(t62[0], t69[0])]);
				t61 = R([vbslq_u32(t60[0], t70[0], t61[0])]);
			}
			let t71: R<1> = R([vandq_u32(t39[0], t61[0])]);
			if any(&t71) {
				t16 = R([vorrq_u32(t16[0], t71[0])]);
			}
			let t72: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t39[0], live[0]), t13[0]), t16[0])]);
			if any(&t72) {
				let t73: R<1>;
				let t74 = bits(&t72);
				if t74.count_ones() <= 2 {
					let t75 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
					let mut t76 = [0u32; 8];
					let mut t77 = t74;
					while t77 != 0 {
						let j = t77.trailing_zeros() as usize;
						t77 &= t77 - 1;
						let t78 = i45f0b33370fd0a0b(l, lid0, splat(u32::MAX), x1, t75[j]);
						t76[j] = t78;
					}
					t73 = core::mem::transmute::<[u32; 8], R<1>>(t76);
				} else {
					let t79 = splat64(x1 as usize as u64);
					t73 = i7c06c1558ed043dc(l, lid0, t72, t79, x11);
				}
				let t80: R<1>;
				let t81 = bits(&t72);
				if t81.count_ones() <= 2 {
					let t82 = core::mem::transmute::<R<1>, [u32; 8]>(t73);
					let mut t83 = [0u32; 8];
					let mut t84 = t81;
					while t84 != 0 {
						let j = t84.trailing_zeros() as usize;
						t84 &= t84 - 1;
						let t85 = i0eef5517b0747716(l, lid0, splat(u32::MAX), x2, t82[j]);
						t83[j] = vgetq_lane_u32::<0>(t85[0]);
					}
					t80 = core::mem::transmute::<[u32; 8], R<1>>(t83);
				} else {
					let t86 = splat64(x2 as usize as u64);
					t80 = id5731f759ce68c43(l, lid0, t72, t86, t73);
				}
				x12 = t80;
				let t87: R<1> = R([vceqq_u32(x12[0], t47[0])]);
				let t88: R<1> = R([vbicq_u32(t72[0], t87[0])]);
				let mut t89: R<1> = t87;
				if any(&t88) {
					let t90: R<1>;
					let t91 = bits(&t88);
					if t91.count_ones() <= 2 {
						let t92 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
						let mut t93 = [0u32; 8];
						let mut t94 = t91;
						while t94 != 0 {
							let j = t94.trailing_zeros() as usize;
							t94 &= t94 - 1;
							let t95 = i096e30986a79374c(l, lid0, splat(u32::MAX), x2, t92[j], 4u32);
							t93[j] = t95;
						}
						t90 = core::mem::transmute::<[u32; 8], R<1>>(t93);
					} else {
						let t96 = splat64(x2 as usize as u64);
						t90 = i5fc9e3d704c246fd(l, lid0, t88, t96, x12, 4u32);
					}
					let t97: R<1> = R([vceqq_u32(t90[0], t47[0])]);
					t89 = R([vbslq_u32(t88[0], t97[0], t89[0])]);
				}
				let t98: R<1> = R([vbicq_u32(t72[0], t89[0])]);
				let mut t99: R<1> = t89;
				if any(&t98) {
					let t100: R<1>;
					let t101 = bits(&t98);
					if t101.count_ones() <= 2 {
						let t102 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
						let mut t103 = [0u32; 8];
						let mut t104 = t101;
						while t104 != 0 {
							let j = t104.trailing_zeros() as usize;
							t104 &= t104 - 1;
							let t105 = i096e30986a79374c(l, lid0, splat(u32::MAX), x2, t102[j], 4u32);
							t103[j] = t105;
						}
						t100 = core::mem::transmute::<[u32; 8], R<1>>(t103);
					} else {
						let t106 = splat64(x2 as usize as u64);
						t100 = i5fc9e3d704c246fd(l, lid0, t98, t106, x12, 4u32);
					}
					let t107: R<1>;
					let t108 = bits(&t98);
					if t108.count_ones() <= 2 {
						let t109 = core::mem::transmute::<R<1>, [u32; 8]>(t100);
						let mut t110 = [0u32; 8];
						let mut t111 = t108;
						while t111 != 0 {
							let j = t111.trailing_zeros() as usize;
							t111 &= t111 - 1;
							let t112 = i793a484afe7d18bd(l, lid0, splat(u32::MAX), x2, t109[j]);
							t110[j] = if t112 { u32::MAX } else { 0 };
						}
						t107 = core::mem::transmute::<[u32; 8], R<1>>(t110);
					} else {
						let t113 = splat64(x2 as usize as u64);
						t107 = i34384edc517d1117(l, lid0, t98, t113, t100);
					}
					let t114: R<1> = R([vmvnq_u32(t107[0])]);
					t99 = R([vbslq_u32(t98[0], t114[0], t99[0])]);
				}
				let t115: R<1> = R([vandq_u32(t72[0], t99[0])]);
				if any(&t115) {
					t16 = R([vorrq_u32(t16[0], t115[0])]);
				}
				let t116: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t72[0], live[0]), t13[0]), t16[0])]);
				if any(&t116) {
					let t117: R<1>;
					let t118 = bits(&t116);
					if t118.count_ones() <= 2 {
						let t119 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
						let mut t120 = [0u32; 8];
						let mut t121 = t118;
						while t121 != 0 {
							let j = t121.trailing_zeros() as usize;
							t121 &= t121 - 1;
							let t122 = ic5dbd219deeb38f0(l, lid0, splat(u32::MAX), x1, t119[j]);
							t120[j] = t122;
						}
						t117 = core::mem::transmute::<[u32; 8], R<1>>(t120);
					} else {
						let t123 = splat64(x1 as usize as u64);
						t117 = iad5df55d7c5124bd(l, lid0, t116, t123, x11);
					}
					let t124 = splat(4u32);
					let t125: R<1> = R([vaddq_u32(t124[0], t117[0])]);
					let t126: R<1>;
					let t127 = bits(&t116);
					if t127.count_ones() <= 2 {
						let t128 = core::mem::transmute::<R<1>, [u32; 8]>(t125);
						let mut t129 = [0u32; 8];
						let mut t130 = t127;
						while t130 != 0 {
							let j = t130.trailing_zeros() as usize;
							t130 &= t130 - 1;
							let t131 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x4, x5.wrapping_add(j as u32), t128[j]);
							t129[j] = t131;
						}
						t126 = core::mem::transmute::<[u32; 8], R<1>>(t129);
					} else {
						let t132 = splat64(x4 as usize as u64);
						t126 = i5eb6b67aede8ef98(l, lid0, t116, t132, t1, t125);
					}
					let t133 = ix_on(t116, t126);
					x13 = ld_u32(x4 as *const u8, t133, 1);
					let t134: R<1>;
					let t135 = bits(&t116);
					if t135.count_ones() <= 2 {
						let t136 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
						let mut t137 = [0u32; 8];
						let mut t138 = t135;
						while t138 != 0 {
							let j = t138.trailing_zeros() as usize;
							t138 &= t138 - 1;
							let t139 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), x1, t136[j]);
							t137[j] = t139;
						}
						t134 = core::mem::transmute::<[u32; 8], R<1>>(t137);
					} else {
						let t140 = splat64(x1 as usize as u64);
						t134 = i4e7f85ed6c92bde8(l, lid0, t116, t140, x11);
					}
					let t141 = splat(2u32);
					let t142: R<1> = R([vceqq_u32(t134[0], t141[0])]);
					let mut t143 = Z1;
					let t144: R<1> = R([vandq_u32(t116[0], t142[0])]);
					let t145: R<1> = R([vbicq_u32(t116[0], t142[0])]);
					if any(&t144) {
						let t146: R<1>;
						let t147 = bits(&t144);
						if t147.count_ones() <= 2 {
							let t148 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
							let mut t149 = [0u32; 8];
							let mut t150 = t147;
							while t150 != 0 {
								let j = t150.trailing_zeros() as usize;
								t150 &= t150 - 1;
								let t151 = i9485cf7ab08bfcc9(l, lid0, splat(u32::MAX), x2, (x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(56)), t148[j]);
								t149[j] = t151;
							}
							t146 = core::mem::transmute::<[u32; 8], R<1>>(t149);
						} else {
							let t152 = splat64(x2 as usize as u64);
							t146 = ie1eeaa6b4dd15968(l, lid0, t144, t152, x3b, x3i, x12);
						}
						t143 = R([vbslq_u32(t144[0], t146[0], t143[0])]);
					}
					{
						t143 = R([vbslq_u32(t145[0], t47[0], t143[0])]);
					}
					x14 = t143;
					let t153: R<1> = R([vceqq_u32(x14[0], t47[0])]);
					let t154 = splat(2147483648u32);
					let t155: R<1> = R([vandq_u32(x13[0], t154[0])]);
					let t156: R<1> = R([vcneq_u32(t155[0], t2[0])]);
					let t157: R<1> = R([vandq_u32(t153[0], t156[0])]);
					let t158: R<1> = R([vandq_u32(t116[0], t157[0])]);
					let mut t159: R<1> = t157;
					if any(&t158) {
						let t160: R<1>;
						let t161 = bits(&t158);
						if t161.count_ones() <= 2 {
							let t162 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
							let mut t163 = [0u32; 8];
							let mut t164 = t161;
							while t164 != 0 {
								let j = t164.trailing_zeros() as usize;
								t164 &= t164 - 1;
								let t165 = i621bfe29fa52caec(l, lid0, splat(u32::MAX), x2, (x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(56)), t162[j]);
								t163[j] = t165;
							}
							t160 = core::mem::transmute::<[u32; 8], R<1>>(t163);
						} else {
							let t166 = splat64(x2 as usize as u64);
							t160 = i2f13e460f4056634(l, lid0, t158, t166, x3b, x3i, x12);
						}
						let t167: R<1> = R([vcneq_u32(t160[0], t47[0])]);
						t159 = R([vbslq_u32(t158[0], t167[0], t159[0])]);
					}
					let t168: R<1> = R([vandq_u32(t116[0], t159[0])]);
					if any(&t168) {
						let t169: R<1>;
						let t170 = bits(&t168);
						if t170.count_ones() <= 2 {
							let t171 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
							let mut t172 = [0u32; 8];
							let mut t173 = t170;
							while t173 != 0 {
								let j = t173.trailing_zeros() as usize;
								t173 &= t173 - 1;
								let t174 = i621bfe29fa52caec(l, lid0, splat(u32::MAX), x2, (x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(56)), t171[j]);
								t172[j] = t174;
							}
							t169 = core::mem::transmute::<[u32; 8], R<1>>(t172);
						} else {
							let t175 = splat64(x2 as usize as u64);
							t169 = i2f13e460f4056634(l, lid0, t168, t175, x3b, x3i, x12);
						}
						let t176: R<1>;
						let t177 = bits(&t168);
						if t177.count_ones() <= 2 {
							let t178 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
							let mut t179 = [0u32; 8];
							let mut t180 = t177;
							while t180 != 0 {
								let j = t180.trailing_zeros() as usize;
								t180 &= t180 - 1;
								let t181 = i621bfe29fa52caec(l, lid0, splat(u32::MAX), x2, (x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(56)), t178[j]);
								t179[j] = t181;
							}
							t176 = core::mem::transmute::<[u32; 8], R<1>>(t179);
						} else {
							let t182 = splat64(x2 as usize as u64);
							t176 = i2f13e460f4056634(l, lid0, t168, t182, x3b, x3i, x12);
						}
						let t183: R<2>;
						let t184 = bits(&t168);
						if t184.count_ones() <= 2 {
							let t185 = core::mem::transmute::<R<1>, [u32; 8]>(t176);
							let mut t186 = [0u32; 16];
							let mut t187 = t184;
							while t187 != 0 {
								let j = t187.trailing_zeros() as usize;
								t187 &= t187 - 1;
								let t188 = ic7abe6beb690d881(l, lid0, splat(u32::MAX), arg0, (x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(56)), t185[j]);
								let t189: u64 = t188 as usize as u64;
								t186[j] = t189 as u32;
								t186[8 + j] = (t189 >> 32) as u32;
							}
							t183 = core::mem::transmute::<[u32; 16], R<2>>(t186);
						} else {
							let t190 = splat64(arg0 as usize as u64);
							t183 = i1dcd8fe2aa850743(l, lid0, t168, t190, x3b, x3i, t176);
						}
						let t191: R<1>;
						let t192 = bits(&t168);
						if t192.count_ones() <= 2 {
							let t193 = core::mem::transmute::<R<2>, [u32; 16]>(t183);
							let mut t194 = [0u32; 8];
							let mut t195 = t192;
							while t195 != 0 {
								let j = t195.trailing_zeros() as usize;
								t195 &= t195 - 1;
								let t196 = i26a8d1968575724a(l, lid0, splat(u32::MAX), ((t193[8 + j] as u64) << 32 | t193[j] as u64) as usize as *const u8);
								t194[j] = t196;
							}
							t191 = core::mem::transmute::<[u32; 8], R<1>>(t194);
						} else {
							t191 = i6cd760f636978dbc(l, lid0, t168, t183);
						}
						let t197 = splat(1u32);
						let t198: R<1> = R([vsubq_u32(t191[0], t197[0])]);
						let t199: R<2>;
						let t200 = bits(&t168);
						if t200.count_ones() <= 2 {
							let t201 = core::mem::transmute::<R<1>, [u32; 8]>(t169);
							let t202 = core::mem::transmute::<R<1>, [u32; 8]>(x13);
							let t203 = core::mem::transmute::<R<1>, [u32; 8]>(t198);
							let mut t204 = [0u32; 16];
							let mut t205 = t200;
							while t205 != 0 {
								let j = t205.trailing_zeros() as usize;
								t205 &= t205 - 1;
								let t206 = i303338d114a2f49b(l, lid0, splat(u32::MAX), arg0, (x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(56)), t201[j], t202[j], t203[j]);
								let t207: u64 = t206 as u64;
								t204[j] = t207 as u32;
								t204[8 + j] = (t207 >> 32) as u32;
							}
							t199 = core::mem::transmute::<[u32; 16], R<2>>(t204);
						} else {
							let t208 = splat64(arg0 as usize as u64);
							t199 = idc16b9573ad81433(l, lid0, t168, t208, x3b, x3i, t169, x13, t198);
						}
						x15 = R(core::array::from_fn(|r| vbslq_u32(t168[0], t199[r], x15[r])));
					}
					let t209: R<1> = R([vbicq_u32(t116[0], t159[0])]);
					if any(&t209) {
						let t210: R<1> = R([vcneq_u32(x14[0], t47[0])]);
						let t211: R<1> = R([vandq_u32(t209[0], t210[0])]);
						if any(&t211) {
							let t212: R<2>;
							let t213 = bits(&t211);
							if t213.count_ones() <= 2 {
								let t214 = core::mem::transmute::<R<1>, [u32; 8]>(x14);
								let mut t215 = [0u32; 16];
								let mut t216 = t213;
								while t216 != 0 {
									let j = t216.trailing_zeros() as usize;
									t216 &= t216 - 1;
									let t217 = ic7abe6beb690d881(l, lid0, splat(u32::MAX), arg0, (x3b as *const u8).wrapping_add((x3i.wrapping_add(j as u32) as usize).wrapping_mul(56)), t214[j]);
									let t218: u64 = t217 as usize as u64;
									t215[j] = t218 as u32;
									t215[8 + j] = (t218 >> 32) as u32;
								}
								t212 = core::mem::transmute::<[u32; 16], R<2>>(t215);
							} else {
								let t219 = splat64(arg0 as usize as u64);
								t212 = i1dcd8fe2aa850743(l, lid0, t211, t219, x3b, x3i, x14);
							}
							x16 = t212;
							let t220 = addrs_w(x16, t211);
							let t221: R<1>;
							let t222 = bits(&t211);
							if t222.count_ones() <= 2 {
								let t223 = core::mem::transmute::<R<2>, [u32; 16]>(x16);
								let mut t224 = [0u32; 8];
								let mut t225 = t222;
								while t225 != 0 {
									let j = t225.trailing_zeros() as usize;
									t225 &= t225 - 1;
									let t226 = i26a8d1968575724a(l, lid0, splat(u32::MAX), ((t223[8 + j] as u64) << 32 | t223[j] as u64) as usize as *const u8);
									t224[j] = t226;
								}
								t221 = core::mem::transmute::<[u32; 8], R<1>>(t224);
							} else {
								t221 = i6cd760f636978dbc(l, lid0, t211, x16);
							}
							let t227 = splat(1u32);
							let t228: R<1> = R([vsubq_u32(t221[0], t227[0])]);
							let t229: R<2>;
							let t230 = bits(&t211);
							if t230.count_ones() <= 2 {
								let t231 = core::mem::transmute::<R<2>, [u32; 16]>(x16);
								let t232 = core::mem::transmute::<R<1>, [u32; 8]>(x13);
								let t233 = core::mem::transmute::<R<1>, [u32; 8]>(t228);
								let mut t234 = [0u32; 16];
								let mut t235 = t230;
								while t235 != 0 {
									let j = t235.trailing_zeros() as usize;
									t235 &= t235 - 1;
									let t236 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t231[8 + j] as u64) << 32 | t231[j] as u64) as usize as *const u8, t232[j], t233[j]);
									let t237: u64 = t236 as u64;
									t234[j] = t237 as u32;
									t234[8 + j] = (t237 >> 32) as u32;
								}
								t229 = core::mem::transmute::<[u32; 16], R<2>>(t234);
							} else {
								t229 = ida10d64194e4ab8c(l, lid0, t211, x16, x13, t228);
							}
							x15 = R(core::array::from_fn(|r| vbslq_u32(t211[0], t229[r], x15[r])));
						}
						let t238: R<1> = R([vbicq_u32(t209[0], t210[0])]);
						if any(&t238) {
							let t239: R<1>;
							let t240 = bits(&t238);
							if t240.count_ones() <= 2 {
								let t241 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
								let mut t242 = [0u32; 8];
								let mut t243 = t240;
								while t243 != 0 {
									let j = t243.trailing_zeros() as usize;
									t243 &= t243 - 1;
									let t244 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), x1, t241[j]);
									t242[j] = t244;
								}
								t239 = core::mem::transmute::<[u32; 8], R<1>>(t242);
							} else {
								let t245 = splat64(x1 as usize as u64);
								t239 = i4e7f85ed6c92bde8(l, lid0, t238, t245, x11);
							}
							let t246: R<1>;
							let t247 = bits(&t238);
							if t247.count_ones() <= 2 {
								let mut t248 = [0u32; 8];
								let mut t249 = t247;
								while t249 != 0 {
									let j = t249.trailing_zeros() as usize;
									t249 &= t249 - 1;
									let t250 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x4, x5.wrapping_add(j as u32), 2u32);
									t248[j] = t250;
								}
								t246 = core::mem::transmute::<[u32; 8], R<1>>(t248);
							} else {
								let t251 = splat64(x4 as usize as u64);
								t246 = i5eb6b67aede8ef98(l, lid0, t238, t251, t1, t141);
							}
							let t252 = ix_on(t238, t246);
							let t253 = ld_u32(x4 as *const u8, t252, 1);
							let t254: R<1>;
							let t255 = bits(&t238);
							if t255.count_ones() <= 2 {
								let t256 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
								let t257 = core::mem::transmute::<R<1>, [u32; 8]>(t239);
								let t258 = core::mem::transmute::<R<1>, [u32; 8]>(t253);
								let mut t259 = [0u32; 8];
								let mut t260 = t255;
								while t260 != 0 {
									let j = t260.trailing_zeros() as usize;
									t260 &= t260 - 1;
									let t261: *const u8 = ((t11.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(120));
									let t262 = i754bee682957cf06(l, lid0, splat(u32::MAX), t261, t256[j], t257[j], t258[j] as i32);
									t259[j] = t262;
								}
								t254 = core::mem::transmute::<[u32; 8], R<1>>(t259);
							} else {
								t254 = i4761ca19c80b7dfd(l, lid0, t238, t11.as_ptr() as *const u8, 0u32, x12, t239, t253);
							}
							let t263: R<1>;
							let t264 = bits(&t238);
							if t264.count_ones() <= 2 {
								let t265 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
								let mut t266 = [0u32; 8];
								let mut t267 = t264;
								while t267 != 0 {
									let j = t267.trailing_zeros() as usize;
									t267 &= t267 - 1;
									let t268 = i096e30986a79374c(l, lid0, splat(u32::MAX), x2, t265[j], 1u32);
									t266[j] = t268;
								}
								t263 = core::mem::transmute::<[u32; 8], R<1>>(t266);
							} else {
								let t269 = splat64(x2 as usize as u64);
								t263 = i5fc9e3d704c246fd(l, lid0, t238, t269, x12, 1u32);
							}
							let t270 = splat(1u32);
							let t271: R<1> = R([vsubq_u32(t263[0], t270[0])]);
							let t272 = splat64(arg0 as usize as u64);
							let t273 = ie66e47c31f67939d(l, lid0, t238, t272, t254, x13, t271);
							x15 = R(core::array::from_fn(|r| vbslq_u32(t238[0], t273[r], x15[r])));
						}
					}
					let t274 = lt64s(x9, x15);
					let t275: R<1> = R([vandq_u32(t116[0], t274[0])]);
					{
						x9 = R(core::array::from_fn(|r| vbslq_u32(t275[0], x15[r], x9[r])));
					}
				}
			}
		}
		let t276: R<1> = R([vbicq_u32(vandq_u32(t12[0], live[0]), t13[0])]);
		let t277 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	res = x9 + splat64(1i64 as u64);
	return res;
}

/// `wv_proposed`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id38850bd0c10e704(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<2>, x4: R<1>) -> R<1> {
	let mut x13 = [[0u8; 208]; 8];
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
	x5 = id5731f759ce68c43(l, lid0, live, t2, t5);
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
	let t23 = i1a56240d19f65836(l, lid0, live, t10, t12, t14, t16, t18, x0b.wrapping_add(40u64 as usize), x0i, t21, t22, t8, t8, t8, t22);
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
	x9 = i4761ca19c80b7dfd(l, lid0, live, t23.as_ptr() as *const u8, 0u32, x5, x6, t34);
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
			let t42 = core::mem::transmute::<R<2>, [u32; 16]>(t39);
			let t43 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
			let mut t44 = [0u32; 8];
			let mut t45 = t41;
			while t45 != 0 {
				let j = t45.trailing_zeros() as usize;
				t45 &= t45 - 1;
				let t46 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t42[8 + j] as u64) << 32 | t42[j] as u64) as usize as *const u8, t43[j], 2u32);
				t44[j] = t46;
			}
			t40 = core::mem::transmute::<[u32; 8], R<1>>(t44);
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
					let t57 = core::mem::transmute::<R<2>, [u32; 16]>(t54);
					let t58 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
					let mut t59 = [0u32; 8];
					let mut t60 = t56;
					while t60 != 0 {
						let j = t60.trailing_zeros() as usize;
						t60 &= t60 - 1;
						let t61 = i9301eb663a8d2ccb(l, lid0, splat(u32::MAX), ((t57[8 + j] as u64) << 32 | t57[j] as u64) as usize as *const u8, t58[j]);
						t59[j] = vgetq_lane_u32::<0>(t61[0]);
					}
					t55 = core::mem::transmute::<[u32; 8], R<1>>(t59);
				} else {
					t55 = ia931b8b27c609d86(l, lid0, t51, t54, x11);
				}
				t50 = R([vbslq_u32(t51[0], t55[0], t50[0])]);
			}
			{
				t50 = R([vbslq_u32(t52[0], t8[0], t50[0])]);
			}
			x12 = t50;
			let t62 = if2f26bad4bb1bb4f(l, lid0, live, t23.as_ptr() as *const u8, 0u32, x2, x5, x9);
			let t63 = core::mem::transmute::<R<1>, [u32; 8]>(live);
			for j in 0..8 { if t63[j] != 0 { core::ptr::copy(((t62.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x13.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
			x14 = idbb6018b887d2e5d(l, lid0, live, x13.as_mut_ptr() as *const u8, 0u32);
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
						let t74 = i528d0ba5eb22eeb9(l, lid0, t70, t73, x11, x14);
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
					let t78 = id0844bb25f5de140(l, lid0, t77, t23.as_ptr() as *const u8, 0u32, x2, x5, x9, x14);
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
							let t96 = core::mem::transmute::<R<2>, [u32; 16]>(t93);
							let t97 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
							let mut t98 = [0u32; 8];
							let mut t99 = t95;
							while t99 != 0 {
								let j = t99.trailing_zeros() as usize;
								t99 &= t99 - 1;
								let t100 = ic5dbd219deeb38f0(l, lid0, splat(u32::MAX), ((t96[8 + j] as u64) << 32 | t96[j] as u64) as usize as *const u8, t97[j]);
								t98[j] = t100;
							}
							t94 = core::mem::transmute::<[u32; 8], R<1>>(t98);
						} else {
							t94 = iad5df55d7c5124bd(l, lid0, t81, t93, x1);
						}
						let t101 = i1a56240d19f65836(l, lid0, t81, t83, t85, t87, t89, t91, x0b.wrapping_add(40u64 as usize), x0i, t22, x2, x5, x9, x14, t94);
						let t102: R<1> = R([vaddq_u32(x4[0], x7[0])]);
						let t103 = i7766463478d1718b(l, lid0, t81, t101.as_ptr() as *const u8, 0u32, x1, 0i32 != 0, x3, t102);
						let t104: R<1> = R([vaddq_u32(x7[0], t103[0])]);
						x7 = R([vbslq_u32(t81[0], t104[0], x7[0])]);
					}
				}
				let t105: R<1> = R([vandq_u32(t64[0], live[0])]);
				let t106 = idbb6018b887d2e5d(l, lid0, t105, x13.as_mut_ptr() as *const u8, 0u32);
				x14 = R([vbslq_u32(t105[0], t106[0], x14[0])]);
			}
			res = R([vbslq_u32(live[0], x7[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `wave_filter_count_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id3a3161e371d5c0e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ia59ce21165bf5551(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ia59ce21165bf5551(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wv_counts`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id3ace252f9b26bff(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: R<1>, x4: u32) -> R<1> {
	let mut x5 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x5 = iaf62aad86f02f2ab(l, lid0, live, x0, x1, x2, x3, x4);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vceqq_u32(x5[0], t0[0])]);
	let t2: R<1> = R([vbicq_u32(live[0], t1[0])]);
	let mut t3: R<1> = t1;
	if any(&t2) {
		let t4: R<1>;
		let t5 = bits(&t2);
		if t5.count_ones() <= 2 {
			let t6 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t7 = [0u32; 8];
			let mut t8 = t5;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x2, t6[j], 0u32);
				t7[j] = t9;
			}
			t4 = core::mem::transmute::<[u32; 8], R<1>>(t7);
		} else {
			let t10 = splat64(x2 as usize as u64);
			let t11 = Z1;
			t4 = i5eb6b67aede8ef98(l, lid0, t2, t10, x3, t11);
		}
		let t12 = ix_on(t2, t4);
		let t13 = ld_u32(x2 as *const u8, t12, 1);
		let t14: R<1>;
		let t15 = bits(&t2);
		if t15.count_ones() <= 2 {
			let t16 = core::mem::transmute::<R<1>, [u32; 8]>(t13);
			let mut t17 = [0u32; 8];
			let mut t18 = t15;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = i6c26bb9a131a7cc4(l, lid0, splat(u32::MAX), x0, t16[j], x4);
				t17[j] = t19;
			}
			t14 = core::mem::transmute::<[u32; 8], R<1>>(t17);
		} else {
			let t20 = splat64(x0 as usize as u64);
			let t21 = splat(x4);
			t14 = ibc0c30cbf3bd0e8e(l, lid0, t2, t20, t13, t21);
		}
		let t22: R<1>;
		let t23 = bits(&t2);
		if t23.count_ones() <= 2 {
			let t24 = core::mem::transmute::<R<1>, [u32; 8]>(t14);
			let mut t25 = [0u32; 8];
			let mut t26 = t23;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = if0ed75b927b07bcc(l, lid0, splat(u32::MAX), x0, t24[j]);
				t25[j] = if t27 { u32::MAX } else { 0 };
			}
			t22 = core::mem::transmute::<[u32; 8], R<1>>(t25);
		} else {
			let t28 = splat64(x0 as usize as u64);
			t22 = ie8d2e14df6c802c5(l, lid0, t2, t28, t14);
		}
		let t29: R<1> = R([vmvnq_u32(t22[0])]);
		t3 = R([vbslq_u32(t2[0], t29[0], t3[0])]);
	}
	let t30: R<1> = R([vandq_u32(live[0], t3[0])]);
	{
		res = R([vbslq_u32(t30[0], t0[0], res[0])]);
		live = R([vbicq_u32(live[0], t30[0])]);
	}
	if any(&live) {
		let t31: R<1>;
		let t32 = bits(&live);
		if t32.count_ones() <= 2 {
			let t33 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
			let mut t34 = [0u32; 8];
			let mut t35 = t32;
			while t35 != 0 {
				let j = t35.trailing_zeros() as usize;
				t35 &= t35 - 1;
				let t36 = i096e30986a79374c(l, lid0, splat(u32::MAX), x1, t33[j], 7u32);
				t34[j] = t36;
			}
			t31 = core::mem::transmute::<[u32; 8], R<1>>(t34);
		} else {
			let t37 = splat64(x1 as usize as u64);
			t31 = i5fc9e3d704c246fd(l, lid0, live, t37, x5, 7u32);
		}
		res = R([vbslq_u32(live[0], t31[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wv_end`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id3e8059377554d53(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: R<1>, x4: u32, x5: u32) -> R<1> {
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11] = [Z1; 6];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x2 as usize as u64);
	let t1 = Z1;
	let t2 = i5eb6b67aede8ef98(l, lid0, live, t0, x3, t1);
	let t3 = ix_on(live, t2);
	x6 = ld_u32(x2 as *const u8, t3, 1);
	let t4 = splat64(x0 as usize as u64);
	let t5 = splat(x4);
	x7 = ibc0c30cbf3bd0e8e(l, lid0, live, t4, x6, t5);
	let t6 = splat64(x0 as usize as u64);
	let t7 = ie3f59bb709e17b41(l, lid0, live, t6, x7);
	let t8 = i432ee795c44c84ee(l, lid0, live, t7);
	let t9: R<1> = R([vmvnq_u32(t8[0])]);
	let t10: R<1> = R([vandq_u32(live[0], t9[0])]);
	{
		let t11 = splat(4294967295u32);
		res = R([vbslq_u32(t10[0], t11[0], res[0])]);
		live = R([vbicq_u32(live[0], t10[0])]);
	}
	if any(&live) {
		let t12: R<1>;
		let t13 = bits(&live);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
			let mut t15 = [0u32; 8];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = ic848a1b9e59e9e96(l, lid0, splat(u32::MAX), x0, t14[j]);
				t15[j] = t17;
			}
			t12 = core::mem::transmute::<[u32; 8], R<1>>(t15);
		} else {
			let t18 = splat64(x0 as usize as u64);
			t12 = ie3f59bb709e17b41(l, lid0, live, t18, x7);
		}
		let t19 = splat(8u32);
		let t20: R<1> = R([vceqq_u32(t12[0], t19[0])]);
		let t21: R<1> = R([vandq_u32(live[0], t20[0])]);
		{
			let t22 = splat(4294967294u32);
			res = R([vbslq_u32(t21[0], t22[0], res[0])]);
			live = R([vbicq_u32(live[0], t21[0])]);
		}
		if any(&live) {
			let t23 = splat(4294967295u32);
			x9 = t23;
			let t24: R<1>;
			let t25 = bits(&live);
			if t25.count_ones() <= 2 {
				let t26 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut t27 = [0u32; 8];
				let mut t28 = t25;
				while t28 != 0 {
					let j = t28.trailing_zeros() as usize;
					t28 &= t28 - 1;
					let t29 = if14f6669d904bb9c(l, lid0, splat(u32::MAX), x0, t26[j]);
					t27[j] = t29;
				}
				t24 = core::mem::transmute::<[u32; 8], R<1>>(t27);
			} else {
				t24 = icd90e39e546fe129(l, lid0, live, x0, x6);
			}
			let t30: R<1> = R([vceqq_u32(t24[0], t1[0])]);
			let t31: R<1> = R([vandq_u32(live[0], t30[0])]);
			if any(&t31) {
				let t32: R<1>;
				let t33 = bits(&t31);
				if t33.count_ones() <= 2 {
					let t34 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
					let mut t35 = [0u32; 8];
					let mut t36 = t33;
					while t36 != 0 {
						let j = t36.trailing_zeros() as usize;
						t36 &= t36 - 1;
						let t37 = iee1d838fefbc5380(l, lid0, splat(u32::MAX), x0, t34[j]);
						t35[j] = t37;
					}
					t32 = core::mem::transmute::<[u32; 8], R<1>>(t35);
				} else {
					let t38 = splat64(x0 as usize as u64);
					t32 = i3efa102eeb2d1d20(l, lid0, t31, t38, x6);
				}
				let t39 = splat(44u32);
				let t40: R<1> = R([vaddq_u32(t32[0], t39[0])]);
				let t41 = ix_on(t31, t40);
				let t42 = ld_u32(x0 as *const u8, t41, 1);
				x8 = R([vbslq_u32(t31[0], t42[0], x8[0])]);
			}
			let t43: R<1> = R([vbicq_u32(live[0], t30[0])]);
			if any(&t43) {
				let t44: R<1>;
				let t45 = bits(&t43);
				if t45.count_ones() <= 2 {
					let t46 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
					let mut t47 = [0u32; 8];
					let mut t48 = t45;
					while t48 != 0 {
						let j = t48.trailing_zeros() as usize;
						t48 &= t48 - 1;
						let t49 = i45f0b33370fd0a0b(l, lid0, splat(u32::MAX), x0, t46[j]);
						t47[j] = t49;
					}
					t44 = core::mem::transmute::<[u32; 8], R<1>>(t47);
				} else {
					let t50 = splat64(x0 as usize as u64);
					t44 = i7c06c1558ed043dc(l, lid0, t43, t50, x7);
				}
				let t51: R<1>;
				let t52 = bits(&t43);
				if t52.count_ones() <= 2 {
					let t53 = core::mem::transmute::<R<1>, [u32; 8]>(t44);
					let mut t54 = [0u32; 8];
					let mut t55 = t52;
					while t55 != 0 {
						let j = t55.trailing_zeros() as usize;
						t55 &= t55 - 1;
						let t56 = i0eef5517b0747716(l, lid0, splat(u32::MAX), x1, t53[j]);
						t54[j] = vgetq_lane_u32::<0>(t56[0]);
					}
					t51 = core::mem::transmute::<[u32; 8], R<1>>(t54);
				} else {
					let t57 = splat64(x1 as usize as u64);
					t51 = id5731f759ce68c43(l, lid0, t43, t57, t44);
				}
				x9 = R([vbslq_u32(t43[0], t51[0], x9[0])]);
				let t58: R<1> = R([vceqq_u32(x9[0], t23[0])]);
				let t59: R<1> = R([vbicq_u32(t43[0], t58[0])]);
				let mut t60: R<1> = t58;
				if any(&t59) {
					let t61: R<1>;
					let t62 = bits(&t59);
					if t62.count_ones() <= 2 {
						let t63 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
						let mut t64 = [0u32; 8];
						let mut t65 = t62;
						while t65 != 0 {
							let j = t65.trailing_zeros() as usize;
							t65 &= t65 - 1;
							let t66 = i096e30986a79374c(l, lid0, splat(u32::MAX), x1, t63[j], 4u32);
							t64[j] = t66;
						}
						t61 = core::mem::transmute::<[u32; 8], R<1>>(t64);
					} else {
						let t67 = splat64(x1 as usize as u64);
						t61 = i5fc9e3d704c246fd(l, lid0, t59, t67, x9, 4u32);
					}
					let t68: R<1> = R([vceqq_u32(t61[0], t23[0])]);
					t60 = R([vbslq_u32(t59[0], t68[0], t60[0])]);
				}
				let t69: R<1> = R([vandq_u32(t43[0], t60[0])]);
				{
					let t70 = splat(4294967293u32);
					res = R([vbslq_u32(t69[0], t70[0], res[0])]);
					live = R([vbicq_u32(live[0], t69[0])]);
				}
				let t71: R<1> = R([vandq_u32(t43[0], live[0])]);
				if any(&t71) {
					let t72: R<1>;
					let t73 = bits(&t71);
					if t73.count_ones() <= 2 {
						let t74 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
						let mut t75 = [0u32; 8];
						let mut t76 = t73;
						while t76 != 0 {
							let j = t76.trailing_zeros() as usize;
							t76 &= t76 - 1;
							let t77 = i096e30986a79374c(l, lid0, splat(u32::MAX), x1, t74[j], 4u32);
							t75[j] = t77;
						}
						t72 = core::mem::transmute::<[u32; 8], R<1>>(t75);
					} else {
						let t78 = splat64(x1 as usize as u64);
						t72 = i5fc9e3d704c246fd(l, lid0, t71, t78, x9, 4u32);
					}
					x8 = R([vbslq_u32(t71[0], t72[0], x8[0])]);
				}
			}
			if any(&live) {
				let t79: R<1> = R([vceqq_u32(x8[0], t23[0])]);
				let t80: R<1> = R([vshlq_u32(x8[0], vdupq_n_s32(-3))]);
				let t81 = splat(x5);
				let t82: R<1> = R([vcneq_u32(t80[0], t81[0])]);
				let t83: R<1> = R([vorrq_u32(t79[0], t82[0])]);
				let t84: R<1> = R([vandq_u32(live[0], t83[0])]);
				{
					res = R([vbslq_u32(t84[0], t23[0], res[0])]);
					live = R([vbicq_u32(live[0], t84[0])]);
				}
				if any(&live) {
					let t85: R<1> = R([vcneq_u32(x9[0], t23[0])]);
					let t86: R<1> = R([vandq_u32(live[0], t85[0])]);
					let mut t87: R<1> = t85;
					if any(&t86) {
						let t88: R<1>;
						let t89 = bits(&t86);
						if t89.count_ones() <= 2 {
							let t90 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
							let mut t91 = [0u32; 8];
							let mut t92 = t89;
							while t92 != 0 {
								let j = t92.trailing_zeros() as usize;
								t92 &= t92 - 1;
								let t93 = if0ed75b927b07bcc(l, lid0, splat(u32::MAX), x0, t90[j]);
								t91[j] = if t93 { u32::MAX } else { 0 };
							}
							t88 = core::mem::transmute::<[u32; 8], R<1>>(t91);
						} else {
							let t94 = splat64(x0 as usize as u64);
							t88 = ie8d2e14df6c802c5(l, lid0, t86, t94, x7);
						}
						t87 = R([vbslq_u32(t86[0], t88[0], t87[0])]);
					}
					let t95: R<1> = R([vandq_u32(live[0], t87[0])]);
					if any(&t95) {
						let t96: R<1>;
						let t97 = bits(&t95);
						if t97.count_ones() <= 2 {
							let t98 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
							let mut t99 = [0u32; 8];
							let mut t100 = t97;
							while t100 != 0 {
								let j = t100.trailing_zeros() as usize;
								t100 &= t100 - 1;
								let t101 = i096e30986a79374c(l, lid0, splat(u32::MAX), x1, t98[j], 7u32);
								t99[j] = t101;
							}
							t96 = core::mem::transmute::<[u32; 8], R<1>>(t99);
						} else {
							let t102 = splat64(x1 as usize as u64);
							t96 = i5fc9e3d704c246fd(l, lid0, t95, t102, x9, 7u32);
						}
						x10 = t96;
						let t103: R<1> = R([vceqq_u32(x10[0], t23[0])]);
						let mut t104 = Z1;
						let t105: R<1> = R([vandq_u32(t95[0], t103[0])]);
						let t106: R<1> = R([vbicq_u32(t95[0], t103[0])]);
						{
							t104 = R([vbslq_u32(t105[0], t23[0], t104[0])]);
						}
						if any(&t106) {
							let t107: R<1>;
							let t108 = bits(&t106);
							if t108.count_ones() <= 2 {
								let t109 = core::mem::transmute::<R<1>, [u32; 8]>(x10);
								let mut t110 = [0u32; 8];
								let mut t111 = t108;
								while t111 != 0 {
									let j = t111.trailing_zeros() as usize;
									t111 &= t111 - 1;
									let t112 = i096e30986a79374c(l, lid0, splat(u32::MAX), x1, t109[j], 4u32);
									t110[j] = t112;
								}
								t107 = core::mem::transmute::<[u32; 8], R<1>>(t110);
							} else {
								let t113 = splat64(x1 as usize as u64);
								t107 = i5fc9e3d704c246fd(l, lid0, t106, t113, x10, 4u32);
							}
							t104 = R([vbslq_u32(t106[0], t107[0], t104[0])]);
						}
						x11 = t104;
						let t114: R<1> = R([vceqq_u32(x11[0], t23[0])]);
						let t115: R<1> = R([vshlq_u32(x11[0], vdupq_n_s32(-3))]);
						let t116 = splat(x5);
						let t117: R<1> = R([vcneq_u32(t115[0], t116[0])]);
						let t118: R<1> = R([vorrq_u32(t114[0], t117[0])]);
						let t119: R<1> = R([vandq_u32(t95[0], t118[0])]);
						{
							let t120 = splat(4294967292u32);
							res = R([vbslq_u32(t119[0], t120[0], res[0])]);
							live = R([vbicq_u32(live[0], t119[0])]);
						}
					}
					if any(&live) {
						let t121: R<1> = R([vandq_u32(x8[0], vdupq_n_u32(7u32))]);
						res = R([vbslq_u32(live[0], t121[0], res[0])]);
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `rr_text`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id3efa93df05beb71(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> [[u8; 24]; 8] {
	let mut x2_0: *const u8 = core::ptr::null();
	let mut x2_16: bool = false;
	let mut x2_17: u8 = 0;
	let mut x2_18: u16 = 0;
	let mut x2_20: u32 = 0;
	let [mut x2_8, mut x2_12] = [Z1; 2];
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	if !any(&live) { return res; }
	x2_0 = 0usize as *const u8;
	let t0 = Z1;
	x2_8 = t0;
	x2_12 = t0;
	x2_16 = false;
	x2_17 = 0u8;
	x2_18 = 0u16;
	x2_20 = 0u32;
	x2_0 = (x0 as *const *const u8).read_unaligned();
	x2_8 = ic9547b89660574b4(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(40usize), x1);
	x2_12 = ie5f5e6748fa9c4c4(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(40usize), x1);
	x2_16 = 0i32 != 0;
	let mut t1 = [[0u8; 24]; 8];
	let t2 = core::mem::transmute::<R<1>, [u32; 8]>(x2_8);
	let t3 = core::mem::transmute::<R<1>, [u32; 8]>(x2_12);
	for j in 0..8 { (t1[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x2_0); (t1[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t2[j]); (t1[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t3[j]); (t1[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t1[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t1[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t1[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..8 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `k0_put`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id3fd4ead39d0f9ab(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: u32, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<2>, x6: R<2>, x7: R<2>) {
	let mut x8 = Z1;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(144u64 as usize) as *const u8, t1, 152);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(36u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t3, 152);
	let t5 = splat(4294967295u32);
	let t6: R<1> = R([vcneq_u32(t4[0], t5[0])]);
	let t7: R<1> = R([vtstq_u32(t2[0], t2[0])]);
	let t8: R<1> = R([vandq_u32(t7[0], t6[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	if any(&t9) {
		let t10: R<1>;
		let t11 = bits(&t9);
		if t11.count_ones() <= 2 {
			let mut t12 = [0u32; 8];
			let mut t13 = t11;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i4c6ac821d056dfff(l, lid0, splat(u32::MAX), x1);
				t12[j] = t14;
			}
			t10 = core::mem::transmute::<[u32; 8], R<1>>(t12);
		} else {
			let t15 = i4c6ac821d056dfff(l, lid0, t9, x1);
			t10 = splat(t15);
		}
		x8 = t10;
		let t16 = ix_on(t9, t0);
		let t17 = ld_u64(x0b.wrapping_add(72u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t16, 152);
		let t18 = ix_on(t9, t0);
		let t19 = ld_u32(x0b.wrapping_add(36u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t18, 152);
		let t20 = bits(&t9);
		if t20.count_ones() <= 2 {
			let t21 = core::mem::transmute::<R<2>, [u32; 16]>(t17);
			let t22 = core::mem::transmute::<R<1>, [u32; 8]>(t19);
			let t23 = core::mem::transmute::<R<2>, [u32; 16]>(x2);
			let mut t24 = t20;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t21[8 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8, t22[j], 0u32, ((t23[8 + j] as u64) << 32 | t23[j] as u64) as i64);
			}
		} else {
			let t25 = Z1;
			ieada0311f9031904(l, lid0, t9, t17, t19, t25, x2);
		}
		let t26 = ix_on(t9, t0);
		let t27 = ld_u64(x0b.wrapping_add(72u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t26, 152);
		let t28 = ix_on(t9, t0);
		let t29 = ld_u32(x0b.wrapping_add(36u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t28, 152);
		let t30 = bits(&t9);
		if t30.count_ones() <= 2 {
			let t31 = core::mem::transmute::<R<2>, [u32; 16]>(t27);
			let t32 = core::mem::transmute::<R<1>, [u32; 8]>(t29);
			let t33 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
			let mut t34 = t30;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t31[8 + j] as u64) << 32 | t31[j] as u64) as usize as *const u8, t32[j], 1u32, ((t33[8 + j] as u64) << 32 | t33[j] as u64) as i64);
			}
		} else {
			let t35 = splat(1u32);
			ieada0311f9031904(l, lid0, t9, t27, t29, t35, x3);
		}
		let t36 = splat(2u32);
		let t37: R<1> = R([vcgtq_u32(x8[0], t36[0])]);
		let t38: R<1> = R([vandq_u32(t37[0], t9[0])]);
		if any(&t38) {
			let t39 = ix_on(t9, t0);
			let t40 = ld_u64(x0b.wrapping_add(72u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t39, 152);
			let t41 = ix_on(t9, t0);
			let t42 = ld_u32(x0b.wrapping_add(36u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t41, 152);
			let t43 = bits(&t9);
			if t43.count_ones() <= 2 {
				let t44 = core::mem::transmute::<R<2>, [u32; 16]>(t40);
				let t45 = core::mem::transmute::<R<1>, [u32; 8]>(t42);
				let t46 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
				let mut t47 = t43;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t44[8 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8, t45[j], 2u32, ((t46[8 + j] as u64) << 32 | t46[j] as u64) as i64);
				}
			} else {
				ieada0311f9031904(l, lid0, t9, t40, t42, t36, x4);
			}
		}
		let t48 = splat(3u32);
		let t49: R<1> = R([vcgtq_u32(x8[0], t48[0])]);
		let t50: R<1> = R([vandq_u32(t49[0], t9[0])]);
		if any(&t50) {
			let t51 = ix_on(t9, t0);
			let t52 = ld_u64(x0b.wrapping_add(72u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t51, 152);
			let t53 = ix_on(t9, t0);
			let t54 = ld_u32(x0b.wrapping_add(36u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t53, 152);
			let t55 = bits(&t9);
			if t55.count_ones() <= 2 {
				let t56 = core::mem::transmute::<R<2>, [u32; 16]>(t52);
				let t57 = core::mem::transmute::<R<1>, [u32; 8]>(t54);
				let t58 = core::mem::transmute::<R<2>, [u32; 16]>(x5);
				let mut t59 = t55;
				while t59 != 0 {
					let j = t59.trailing_zeros() as usize;
					t59 &= t59 - 1;
					ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t56[8 + j] as u64) << 32 | t56[j] as u64) as usize as *const u8, t57[j], 3u32, ((t58[8 + j] as u64) << 32 | t58[j] as u64) as i64);
				}
			} else {
				ieada0311f9031904(l, lid0, t9, t52, t54, t48, x5);
			}
			let t60 = ix_on(t9, t0);
			let t61 = ld_u64(x0b.wrapping_add(72u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t60, 152);
			let t62 = ix_on(t9, t0);
			let t63 = ld_u32(x0b.wrapping_add(36u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t62, 152);
			let t64 = bits(&t9);
			if t64.count_ones() <= 2 {
				let t65 = core::mem::transmute::<R<2>, [u32; 16]>(t61);
				let t66 = core::mem::transmute::<R<1>, [u32; 8]>(t63);
				let t67 = core::mem::transmute::<R<2>, [u32; 16]>(x6);
				let mut t68 = t64;
				while t68 != 0 {
					let j = t68.trailing_zeros() as usize;
					t68 &= t68 - 1;
					ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t65[8 + j] as u64) << 32 | t65[j] as u64) as usize as *const u8, t66[j], 4u32, ((t67[8 + j] as u64) << 32 | t67[j] as u64) as i64);
				}
			} else {
				let t69 = splat(4u32);
				ieada0311f9031904(l, lid0, t9, t61, t63, t69, x6);
			}
			let t70 = ix_on(t9, t0);
			let t71 = ld_u64(x0b.wrapping_add(72u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t70, 152);
			let t72 = ix_on(t9, t0);
			let t73 = ld_u32(x0b.wrapping_add(36u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t72, 152);
			let t74 = bits(&t9);
			if t74.count_ones() <= 2 {
				let t75 = core::mem::transmute::<R<2>, [u32; 16]>(t71);
				let t76 = core::mem::transmute::<R<1>, [u32; 8]>(t73);
				let t77 = core::mem::transmute::<R<2>, [u32; 16]>(x7);
				let mut t78 = t74;
				while t78 != 0 {
					let j = t78.trailing_zeros() as usize;
					t78 &= t78 - 1;
					ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), ((t75[8 + j] as u64) << 32 | t75[j] as u64) as usize as *const u8, t76[j], 5u32, ((t77[8 + j] as u64) << 32 | t77[j] as u64) as i64);
				}
			} else {
				let t79 = splat(5u32);
				ieada0311f9031904(l, lid0, t9, t71, t73, t79, x7);
			}
		}
		let t80 = ix_on(t9, t0);
		let t81 = ld_u64(x0b.wrapping_add(72u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t80, 152);
		let t82 = ix_on(t9, t0);
		let t83 = ld_u32(x0b.wrapping_add(36u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t82, 152);
		let t84 = ix_on(t9, t0);
		let t85 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t84, 152);
		iaee5656c67a2d849(l, lid0, t9, t81, t83, t85);
		let t86 = ix_on(t9, t0);
		let t87 = ld_u32(x0b.wrapping_add(36u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t86, 152);
		let t88 = t87;
		let t89 = splat(1u32);
		let t90: R<1> = R([vaddq_u32(t87[0], t89[0])]);
		let t91 = words1(t0);
		stj_u32(t9, t90, |j| (x0b.wrapping_add(36u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t91[j] as usize * 152));
	}
	let t92 = ix_on(live, t0);
	let t93 = ld_u32(x0b.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t92, 152);
	let t94 = t93;
	let t95 = splat(1u32);
	let t96: R<1> = R([vaddq_u32(t93[0], t95[0])]);
	let t97 = words1(t0);
	stj_u32(live, t96, |j| (x0b.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t97[j] as usize * 152));
}

/// `wv_seeds`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id40017037367d227(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: u32) -> u32 {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x5 = (x2.wrapping_add(352usize) as *const u32).read_unaligned();
	let mut t0: bool = x4 != 3u32;
	if t0 {
		t0 = x5 != 0u32;
	}
	let mut t1: bool = t0;
	if t1 {
		t1 = (x2.wrapping_add(356usize) as *const u32).read_unaligned() != 0u32;
	}
	if t1 {
		res = 0u32;
		return res;
	}
	if ((x4) == (0u32)) {
		let t2 = iedeb8262966b3b5c(l, lid0, live, x1);
		res = (x0.wrapping_add(532usize) as *const u32).read_unaligned().wrapping_mul(t2);
		return res;
	}
	if ((x4) == (1u32)) {
		res = (x0.wrapping_add(544usize) as *const u32).read_unaligned();
		return res;
	}
	let mut t3: bool = x4 == 2u32;
	if t3 {
		t3 = x5 >= 2u32;
	}
	let mut t4: bool = t3;
	if t4 {
		t4 = (x2.wrapping_add(364usize) as *const u32).read_unaligned() != 2u32;
	}
	if t4 {
		let t5 = iaf5fc2e7cff61c76(l, lid0, live, x0, x2);
		res = (x0.wrapping_add(568usize) as *const u32).read_unaligned().wrapping_sub(t5);
		return res;
	}
	if ((x4) == (2u32)) {
		let t6 = iaf5fc2e7cff61c76(l, lid0, live, x0, x2);
		res = (x0.wrapping_add(552usize) as *const u32).read_unaligned().wrapping_sub(t6);
		return res;
	}
	let mut t7: bool = x4 == 4u32;
	if t7 {
		t7 = (x2.wrapping_add(364usize) as *const u32).read_unaligned() == 0u32;
	}
	if t7 {
		res = 0u32;
		return res;
	}
	if ((x5) != (0u32)) {
		res = (x0.wrapping_add(560usize) as *const u32).read_unaligned().wrapping_mul((x3.wrapping_add(320usize) as *const u32).read_unaligned());
		return res;
	}
	let t8 = i95883d5f5c3defea(l, lid0, live, x2);
	res = (x0.wrapping_add(560usize) as *const u32).read_unaligned().wrapping_mul(t8);
	return res;
}

/// `ch_fn_swap`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id448eb15a6b06b6c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(1u32);
	let t1 = i3e91ac5fac0f36e0(l, lid0, live, x0, x1, t0);
	let t2: R<1> = R([vshlq_u32(t1[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	let t3: R<1> = R([vandq_u32(t2[0], t0[0])]);
	let t4 = Z1;
	res = R([vcneq_u32(t3[0], t4[0])]);
	return res;
}

/// `wv_kernel`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id46bae68a696b38f(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) == (4u32)) {
		t0 = 3u32;
	} else {
		let t1: u32;
		if ((x0) == (7u32)) {
			t1 = 1u32;
		} else {
			let t2: u32;
			if ((x0) == (8u32)) {
				t2 = 6u32;
			} else {
				t2 = x0;
			}
			t1 = t2;
		}
		t0 = t1;
	}
	res = t0;
	return res;
}

/// `wv_xknown`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id486bb91e62631e1(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: u32) -> R<1> {
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(x2);
	x3 = i76407ef7fb0397e1(l, lid0, live, x1, t0);
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	let t3 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 120);
	let t4: R<1> = R([x3[0]]);
	let t5 = t3 + cat_w(t4, Z1);
	x4 = lda_u32(t5, live);
	let t6 = splat(1u32);
	let t7: R<1> = R([vceqq_u32(x4[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	if any(&t8) {
		let t9: R<1>;
		let t10 = bits(&t8);
		if t10.count_ones() <= 2 {
			let mut t11 = [0u32; 8];
			let mut t12 = t10;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i88d618e5f0d8cef2(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), x2);
				t11[j] = vgetq_lane_u32::<0>(t13[0]);
			}
			t9 = core::mem::transmute::<[u32; 8], R<1>>(t11);
		} else {
			t9 = if2be57f46fa6b2d9(l, lid0, t8, x0b, x0i, x2);
		}
		let t14 = splat(4294967295u32);
		let t15: R<1> = R([vcneq_u32(t9[0], t14[0])]);
		res = R([vbslq_u32(t8[0], t15[0], res[0])]);
		live = R([vbicq_u32(live[0], t8[0])]);
	}
	if any(&live) {
		let t16 = splat(2u32);
		let t17: R<1> = R([vceqq_u32(x4[0], t16[0])]);
		let t18 = ix_on(live, t1);
		let t19 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t18, 120);
		let t20 = splat(4u32);
		let t21: R<1> = R([vaddq_u32(x3[0], t20[0])]);
		let t22: R<1> = R([t21[0]]);
		let t23 = t19 + cat_w(t22, Z1);
		let t24 = lda_u32(t23, live);
		let t25 = splat(255u32);
		let t26: R<1> = R([vandq_u32(t24[0], t25[0])]);
		let t27 = ix_on(live, t1);
		let t28 = ld_u32(x0b.wrapping_add(96u64 as usize) as *const u8, t27, 120);
		let t29: R<1> = R([vceqq_u32(t26[0], t28[0])]);
		let t30: R<1> = R([vandq_u32(t17[0], t29[0])]);
		let t31: R<1> = R([vandq_u32(live[0], t30[0])]);
		{
			let t32 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t31[0], t32[0], res[0])]);
			live = R([vbicq_u32(live[0], t31[0])]);
		}
		if any(&live) {
			let t33 = ix_on(live, t1);
			let t34 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t33, 120);
			let t35: R<1>;
			let t36 = bits(&live);
			if t36.count_ones() <= 2 {
				let t37 = core::mem::transmute::<R<2>, [u32; 16]>(t34);
				let t38 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let mut t39 = [0u32; 8];
				let mut t40 = t36;
				while t40 != 0 {
					let j = t40.trailing_zeros() as usize;
					t40 &= t40 - 1;
					let t41 = id042711a209e12bd(l, lid0, splat(u32::MAX), ((t37[8 + j] as u64) << 32 | t37[j] as u64) as usize as *const u8, t38[j]);
					t39[j] = if t41 { u32::MAX } else { 0 };
				}
				t35 = core::mem::transmute::<[u32; 8], R<1>>(t39);
			} else {
				t35 = i8923314ba697ade8(l, lid0, live, t34, x3);
			}
			res = R([vbslq_u32(live[0], t35[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `merge_ranges_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id4be07d0c0711657(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t20 = i54ce8d1602b191d5(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t21 = splat(8u32);
		let t22: R<1> = R([vaddq_u32(t20[0], t21[0])]);
		let t23: R<1> = R([vcltq_u32(t0[0], t22[0])]);
		let t24: R<1> = R([vandq_u32(live[0], t23[0])]);
		if any(&t24) {
			let t25 = ic38f217fa0734f66(l, lid0, t24, t11.as_ptr() as *const u8, 0u32, x13);
			let t26 = bits(&t24);
			if t26.count_ones() <= 2 {
				let mut t27 = t26;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28: *const u8 = ((t19.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(104));
					let t29: *const u8 = ((t25.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(120));
					if06b8ef10f4b7d90(l, lid0, x13, t28, t29, x10.wrapping_add(j as u32));
				}
			} else {
				i62b18ab8fea6f35a(l, lid0, t24, x13, t19.as_ptr() as *const u8, 0u32, t25.as_ptr() as *const u8, 0u32, x10);
			}
		}
		let t30 = i0dde794b64ee3e35(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t31 = ix_on(live, t13);
		let t32 = ld_u32((t30.as_ptr() as *const u8) as *const u8, t31, 216);
		let t33 = i0dde794b64ee3e35(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t34 = ix_on(live, t13);
		let t35 = ld_u32((t33.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t34, 216);
		let t36: R<1> = R([vaddq_u32(t32[0], t35[0])]);
		let t37 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t38: R<1> = R([vmulq_u32(t36[0], t37[0])]);
		let t39: R<1> = R([vcltq_u32(t0[0], t38[0])]);
		let t40: R<1> = R([vandq_u32(live[0], t39[0])]);
		if any(&t40) {
			let t41 = id5ea74a56baa53b1(l, lid0, t40, t11.as_ptr() as *const u8, 0u32, x13);
			let t42 = ix_on(t40, t13);
			let t43 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t42, 64);
			let t44 = ix_on(t40, t13);
			let t45 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t44, 104);
			let t46 = ix_on(t40, t13);
			let t47 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t46, 104);
			let t48: R<1>;
			let t49 = bits(&t40);
			if t49.count_ones() <= 2 {
				let t50 = core::mem::transmute::<R<2>, [u32; 16]>(t43);
				let t51 = core::mem::transmute::<R<1>, [u32; 8]>(t45);
				let t52 = core::mem::transmute::<R<1>, [u32; 8]>(t47);
				let mut t53 = [0u32; 8];
				let mut t54 = t49;
				while t54 != 0 {
					let j = t54.trailing_zeros() as usize;
					t54 &= t54 - 1;
					let t55 = ied48224a11c59d7f(l, lid0, splat(u32::MAX), ((t50[8 + j] as u64) << 32 | t50[j] as u64) as usize as *const u8, 32u32, t51[j], t52[j]);
					t53[j] = t55;
				}
				t48 = core::mem::transmute::<[u32; 8], R<1>>(t53);
			} else {
				t48 = i869658fcd4733343(l, lid0, t40, t43, 32u32, t45, t47);
			}
			iff6d9472492c11ee(l, lid0, t40, x13, t19.as_ptr() as *const u8, 0u32, t41.as_ptr() as *const u8, 0u32, t48, x10);
		}
	}
}

/// `consolidate_encwords_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id4e2c5e1b7cd7b49(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = ia9208c479d1500b2(l, lid0, live, arg0, arg1, arg2, 1i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = ia88c326129157283(l, lid0, live, t12, t15);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = iea67eccbc5506dda(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = i437c2f88c596cfdc(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = iafca8c0ebc765a3d(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, t19.as_ptr() as *const u8, 0u32);
		idca3682e3cc14b4f(l, lid0, live, t20.as_ptr() as *const u8, 0u32, x13, x10);
	}
}

/// `desc_row`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id4e36aed394043d9(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let [mut x2, mut x4, mut x5, mut x6] = [Z1; 4];
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = addrs_w(x0, live);
	x2 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
	let t1 = x0 + splat64(8u64);
	let t2: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	x3 = t1;
	let t3 = addrs_w(x3, live);
	x4 = Z1;
	x5 = x2;
	loop {
		let t4: R<1> = R([vcltq_u32(x4[0], x5[0])]);
		let t5: R<1> = R([vandq_u32(t4[0], live[0])]);
		if !any(&t5) { break; }
		let t6: R<1> = R([vaddq_u32(x4[0], x5[0])]);
		x6 = R([vshlq_u32(t6[0], vdupq_n_s32(-1))]);
		let t7: R<1> = R([vshlq_n_u32::<5>(x6[0])]);
		let t8: R<1> = R([vshrq_n_u32::<27>(x6[0])]);
		let t9 = cat_w(t7, t8);
		let t10 = x3 + t9;
		let t11 = lda_u32(t10, live);
		let t12: R<1> = R([vcltq_u32(t11[0], x1[0])]);
		let t13: R<1> = R([vandq_u32(t12[0], live[0])]);
		if any(&t13) {
			let t14 = splat(1u32);
			x4 = R([vaddq_u32(x6[0], t14[0])]);
		} else {
			x5 = x6;
		}
	}
	let t15: R<1> = R([vcltq_u32(x4[0], x2[0])]);
	let t16: R<1> = R([vshlq_n_u32::<5>(x4[0])]);
	let t17: R<1> = R([vshrq_n_u32::<27>(x4[0])]);
	let t18 = cat_w(t16, t17);
	let t19 = x3 + t18;
	let t20 = lda_u32(t19, live);
	let t21: R<1> = R([vceqq_u32(t20[0], x1[0])]);
	let t22: R<1> = R([vandq_u32(t15[0], t21[0])]);
	let mut t23 = Z2;
	let t24: R<1> = R([vandq_u32(live[0], t22[0])]);
	let t25: R<1> = R([vbicq_u32(live[0], t22[0])]);
	{
		let t26: R<1> = R([vshlq_n_u32::<5>(x4[0])]);
		let t27: R<1> = R([vshrq_n_u32::<27>(x4[0])]);
		let t28 = cat_w(t26, t27);
		let t29 = x3 + t28;
		t23 = R(core::array::from_fn(|r| vbslq_u32(t24[0], t29[r], t23[r])));
	}
	{
		let t30 = splat64(0u64);
		t23 = R(core::array::from_fn(|r| vbslq_u32(t25[0], t30[r], t23[r])));
	}
	res = t23;
	return res;
}

/// `ch_agg_result`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id4f3d1922b628de7(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>, x4: R<2>) -> R<1> {
	let mut x5 = [[0u8; 208]; 8];
	let [mut x6, mut x7] = [Z1; 2];
	let mut x8 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = if744221f5e55cc53(l, lid0, live, x0, x2, x3);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
	x6 = idbb6018b887d2e5d(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
	let mut t2 = live;
	loop {
		let t3 = splat(4294967295u32);
		let t4: R<1> = R([vcneq_u32(x6[0], t3[0])]);
		t2 = R([vandq_u32(t2[0], t4[0])]);
		if !any(&t2) { break; }
		let mut t5 = Z1;
		let t6 = splat64(x1 as usize as u64);
		let t7 = i8b940927d6db7cbc(l, lid0, t2, x0, t6, x6);
		let t8: R<1> = R([vmvnq_u32(t7[0])]);
		let t9: R<1> = R([vandq_u32(t2[0], t8[0])]);
		if any(&t9) {
			t5 = R([vorrq_u32(t5[0], t9[0])]);
		}
		let t10: R<1> = R([vbicq_u32(vandq_u32(t2[0], live[0]), t5[0])]);
		if any(&t10) {
			let t11 = i28f2cc2fe7408237(l, lid0, t10, x0, x6);
			let t12 = splat64(((-1i32) as i64) as u64);
			let t13 = splat64(((-1i32) as i64) as u64);
			x7 = i8879e90130c64060(l, lid0, t10, x0, x2, x3, t11, t12, t13);
			let t14: R<1> = R([vcneq_u32(x7[0], t3[0])]);
			let t15: R<1> = R([vandq_u32(t10[0], t14[0])]);
			let mut t16: R<1> = t14;
			if any(&t15) {
				let t17 = cat_w(lo(x7), Z1);
				let t18 = i3fa33d6c9ecdfd8b(l, lid0, t15, x0, x2, t17, &mut x8);
				let t19 = splat(1u32);
				let t20: R<1> = R([vceqq_u32(t18[0], t19[0])]);
				t16 = R([vbslq_u32(t15[0], t20[0], t16[0])]);
			}
			let t21 = eq64(x8, x4);
			let t22: R<1> = R([vandq_u32(t16[0], t21[0])]);
			let t23: R<1> = R([vandq_u32(t10[0], t22[0])]);
			{
				let t24 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t23[0], t24[0], res[0])]);
				live = R([vbicq_u32(live[0], t23[0])]);
			}
		}
		let t25: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t26 = idbb6018b887d2e5d(l, lid0, t25, x5.as_mut_ptr() as *const u8, 0u32);
		x6 = R([vbslq_u32(t25[0], t26[0], x6[0])]);
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
	if any(&live) {
		let t27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(live[0], t27[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}


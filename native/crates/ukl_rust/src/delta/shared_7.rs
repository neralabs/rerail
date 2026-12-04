//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wv_flips`.
pub(super) unsafe fn i263a0c78724369ea(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>, x4: i32) -> R<2> {
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 112);
	let t3 = i263e13c2604cb973(l, lid0, live, t2, x1);
	let t4 = !t3;
	let t5 = live & t4;
	{
		let t6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t5, t6, res);
		live = live & !t5;
	}
	if any(&live) {
		let t7 = ix_on(live, t0);
		let t8 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t7, 112);
		let t9: u32;
		if ((x4) > (0i32)) {
			t9 = 3u32;
		} else {
			t9 = 2u32;
		}
		let t10: R<2>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let t12 = words4(t8);
			let t13 = words2(x2);
			let mut t14 = [0u32; 8];
			let mut t15 = t11;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, t13[j], t9);
				t14[j] = t16;
			}
			t10 = regs2(t14);
		} else {
			t10 = iac98e9ce7091c25a(l, lid0, live, t8, x2, t9);
		}
		x5 = t10;
		let t17 = ix_on(live, t0);
		let t18 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t17, 112);
		let t19: u32;
		if ((x4) > (0i32)) {
			t19 = 2u32;
		} else {
			t19 = 3u32;
		}
		let t20: R<2>;
		let t21 = bits(&live);
		if t21.count_ones() <= 2 {
			let t22 = words4(t18);
			let t23 = words2(x2);
			let mut t24 = [0u32; 8];
			let mut t25 = t21;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t22[8 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8, t23[j], t19);
				t24[j] = t26;
			}
			t20 = regs2(t24);
		} else {
			t20 = iac98e9ce7091c25a(l, lid0, live, t18, x2, t19);
		}
		x6 = t20;
		let t27 = i6ce1b54b64f24803(l, lid0, live, x0b, x0i, x1, x2, x5, x3, x6);
		let t28 = splat(4294967295u32);
		let t29 = ceq_r(t27, t28);
		let t30 = live & t29;
		let mut t31: R<2> = t29;
		if any(&t30) {
			let t32 = i6ce1b54b64f24803(l, lid0, t30, x0b, x0i, x1, x2, x5, x3, x5);
			let t33 = ceq_r(t32, x3);
			t31 = bsl_r(t30, t33, t31);
		}
		res = bsl_r(live, t31, res);
		live = live & !live;
	}
	res
}

/// `st_neg`.
pub(super) unsafe fn i263e13c2604cb973(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(12u32);
	let t1 = x1 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	let t4 = lda_u32(t3, live);
	let t5: R<2> = R(core::array::from_fn(|r| vshlq_u32(t4[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
	let t6 = splat(1u32);
	let t7 = t5 & t6;
	let t8 = Z2;
	res = cne_r(t7, t8);
	return res;
}

/// `merge_place_inner`.
pub(super) unsafe fn i265dc3928df51921(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: *const u8 = core::ptr::null();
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
		let t1 = Z2;
		let t2 = ceq_r(t0, t1);
		let t3 = live & t2;
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<2>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = regs2(t7);
				t4 = t5;
			}
			let mut t10 = Z2;
			let t11 = t3 & t4;
			let t12 = t3 & !t4;
			{
				let t13 = splat(1u32);
				t10 = bsl_r(t11, t13, t10);
			}
			{
				t10 = bsl_r(t12, t1, t10);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t10)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t15 = i7761051ecbad1227(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t16 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = iota(0u32);
	let t18 = ld_u32((t15.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t17, 48);
	let t19 = ia57580007c500a69(l, lid0, splat(u32::MAX), t16, t18);
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	i12d517358c70e972(l, lid0, t15.as_ptr() as *const u8, 0u32, t19.as_ptr() as *const u8, 0u32, x17, x13, x9, x10, arg8);
}

/// `src_place_pass`.
pub(super) unsafe fn i269a7797e86f0e27(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: u32, x3: R<4>, x4: R<2>, x5: R<2>, x6: R<2>, x7: u32) {
	let [mut x8, mut x9] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	x8 = ic7aab19cdb1ec431(l, lid0, live, x1, x2, x4, x5);
	x9 = i955fa142e7515784(l, lid0, live, x1, x2, x4, x5);
	let t0: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x7.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
	let t1 = x8 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x3 + cat_w(t2, Z2);
	let t4 = lda_u32(t3, live);
	let t5 = x1 + splat64(x2 as u64);
	let t6 = lda_u32(t5, live);
	let t7 = ic74458d11641c161(l, lid0, live, x0b, x0i, x3, x8, x6, t6, x7);
	let t8 = splat(4u32);
	let t9 = t8 * t7;
	let t10 = x9 + t9;
	let t11: R<2> = lo(t10);
	let t12 = x3 + cat_w(t11, Z2);
	sta_u32(t12, live, t4);
}

/// `sk_zigzag`.
#[inline]
pub(super) unsafe fn i26baeda43a1752b9(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = shl64(x0, 1i64 as u32);
	let t1 = sar64(x0, 63i64 as u32);
	res = t0 ^ t1;
	return res;
}

/// `ch_lower_fn`.
pub(super) unsafe fn i26dcd8812af50089(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>, x4: R<4>, x5: R<4>, x6: R<2>, x7: &mut R<2>, x8: &mut R<2>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x26: u32 = 0;
	let [mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x27, mut x28, mut x29, mut x30, mut x32, mut x33, mut x34] = [Z2; 21];
	let [mut x9, mut x10, mut x11, mut x31] = [Z4; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x9 = i13051206617fb895(l, lid0, live, x0, x6);
	x10 = i01879d3765351561(l, lid0, live, x0, x6);
	let t0 = splat64(a0 as usize as u64);
	let t1 = splat(a1);
	let t2 = splat(5u32);
	x11 = ib22974c45b223b2c(l, lid0, live, t0, t1, x6, t2);
	x12 = i0c81ca542bd82f83(l, lid0, live, x0, x4, x5, x9, x10);
	let t3 = splat(4294967295u32);
	x15 = t3;
	let t4 = i8c448fd13c227cdd(l, lid0, live, x0, x1, x2, x3, x4, x5, x6, x12, &mut x13, &mut x14);
	let mut t5 = Z2;
	let t6 = live & t4;
	let t7 = live & !t4;
	if any(&t6) {
		let t8 = splat64(x1 as usize as u64);
		let t9 = i94c17951ab2563df(l, lid0, t6, t8, x11, x12, x13, x14, &mut x15);
		t5 = bsl_r(t6, t9, t5);
	}
	{
		t5 = bsl_r(t7, t3, t5);
	}
	x16 = t5;
	let t10 = ceq_r(x16, t3);
	let t11 = live & t10;
	if any(&t11) {
		let t12 = Z2;
		let t13 = ceq_r(x12, t12);
		let mut t14 = Z2;
		let t15 = t11 & t13;
		let t16 = t11 & !t13;
		{
			t14 = bsl_r(t15, t12, t14);
		}
		{
			let t17 = splat(1u32);
			let t18 = x12 - t17;
			t14 = bsl_r(t16, t18, t14);
		}
		let t19: R<2>;
		let t20 = bits(&t11);
		if t20.count_ones() <= 2 {
			let t21 = words4(x11);
			let t22 = words2(t14);
			let mut t23 = [0u32; 8];
			let mut t24 = t20;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = i5e83029d56976f7c(l, lid0, splat(u32::MAX), x1, ((t21[8 + j] as u64) << 32 | t21[j] as u64) as i64, t22[j]);
				t23[j] = t25;
			}
			t19 = regs2(t23);
		} else {
			let t26 = splat64(x1 as usize as u64);
			t19 = ic12f24430eb3240f(l, lid0, t11, t26, x11, t14);
		}
		let t27 = ceq_r(t19, t3);
		let mut t28 = Z2;
		let t29 = t11 & t27;
		let t30 = t11 & !t27;
		{
			let t31 = splat(10u32);
			t28 = bsl_r(t29, t31, t28);
		}
		{
			let t32 = splat(11u32);
			t28 = bsl_r(t30, t32, t28);
		}
		res = bsl_r(t11, t28, res);
		live = live & !t11;
	}
	if any(&live) {
		let t33 = splat(1u32);
		x17 = x12 - t33;
		let t34: R<2>;
		let t35 = bits(&live);
		if t35.count_ones() <= 2 {
			let t36 = words2(x15);
			let mut t37 = [0u32; 8];
			let mut t38 = t35;
			while t38 != 0 {
				let j = t38.trailing_zeros() as usize;
				t38 &= t38 - 1;
				let t39 = ie4851592b68287c0(l, lid0, splat(u32::MAX), x1, t36[j]);
				t37[j] = if t39 { u32::MAX } else { 0 };
			}
			t34 = regs2(t37);
		} else {
			let t40 = splat64(x1 as usize as u64);
			t34 = i7a2a502e4940f35d(l, lid0, live, t40, x15);
		}
		x18 = t34;
		let t41: R<2>;
		let t42 = bits(&live);
		if t42.count_ones() <= 2 {
			let t43 = words2(x15);
			let mut t44 = [0u32; 8];
			let mut t45 = t42;
			while t45 != 0 {
				let j = t45.trailing_zeros() as usize;
				t45 &= t45 - 1;
				let t46 = i7a8b4ad1ad1316b6(l, lid0, splat(u32::MAX), x1, t43[j]);
				t44[j] = t46;
			}
			t41 = regs2(t44);
		} else {
			t41 = i3bfed2004a3b58a6(l, lid0, live, x1, x15);
		}
		x19 = t41;
		x20 = x17;
		x21 = splat(528u32);
		x22 = x17;
		let t47 = Z2;
		let t48 = cne_r(x16, t47);
		let t49 = live & t48;
		{
			let t50 = t33 + x16;
			let t51: R<2>;
			let t52 = bits(&t49);
			if t52.count_ones() <= 2 {
				let t53 = words2(x15);
				let t54 = words2(t50);
				let mut t55 = [0u32; 8];
				let mut t56 = t52;
				while t56 != 0 {
					let j = t56.trailing_zeros() as usize;
					t56 &= t56 - 1;
					let t57 = i657de812c9cb1233(l, lid0, splat(u32::MAX), x1, t53[j], t54[j]);
					t55[j] = t57;
				}
				t51 = regs2(t55);
			} else {
				let t58 = splat64(x1 as usize as u64);
				t51 = i0cdd3a9a31abbbbb(l, lid0, t49, t58, x15, t50);
			}
			x23 = t51;
			let t59: R<2> = R(core::array::from_fn(|r| vshlq_u32(x23[r], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))));
			let t60 = splat(255u32);
			let t61 = t59 & t60;
			x19 = bsl_r(t49, t61, x19);
			let t62: R<2> = R(core::array::from_fn(|r| vshlq_u32(x23[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
			let t63 = splat(15u32);
			let t64 = t62 & t63;
			x20 = bsl_r(t49, t64, x20);
			let t65: R<2> = R(core::array::from_fn(|r| vshlq_u32(x23[r], vnegq_s32(vdupq_n_s32((20u32 & 31) as i32)))));
			x21 = bsl_r(t49, t65, x21);
			let t66: R<2> = R(core::array::from_fn(|r| vshlq_u32(x23[r], vnegq_s32(vdupq_n_s32((4u32 & 31) as i32)))));
			let t67 = t66 & t63;
			let t68: R<2>;
			let t69 = bits(&t49);
			if t69.count_ones() <= 2 {
				let t70 = words2(t67);
				let t71 = words2(x18);
				let mut t72 = [0u32; 8];
				let mut t73 = t69;
				while t73 != 0 {
					let j = t73.trailing_zeros() as usize;
					t73 &= t73 - 1;
					let t74 = ib913d1ed374064b3(l, lid0, splat(u32::MAX), t70[j], t71[j] != 0);
					t72[j] = t74;
				}
				t68 = regs2(t72);
			} else {
				t68 = if076ab38a54b64c7(l, lid0, t49, t67, x18);
			}
			x22 = bsl_r(t49, t68, x22);
		}
		let t75 = splat(4u32);
		let t76 = t75 * x3;
		let t77 = x2 + t76;
		let t78 = splat(9u32);
		let t79 = words2(t77);
		stj_u32(live, t78, |j| (x1 as *mut u8).add(t79[j] as usize * 1));
		let t80: R<2> = lo(x11);
		let t81 = x3 + t33;
		let t82 = t75 * t81;
		let t83 = x2 + t82;
		let t84 = words2(t83);
		stj_u32(live, t80, |j| (x1 as *mut u8).add(t84[j] as usize * 1));
		let t85 = x20 + t33;
		let t86 = splat(2u32);
		let t87 = x3 + t86;
		let t88 = t75 * t87;
		let t89 = x2 + t88;
		let t90 = words2(t89);
		stj_u32(live, t85, |j| (x1 as *mut u8).add(t90[j] as usize * 1));
		let t91 = splat(3u32);
		let t92 = x3 + t91;
		let t93 = t75 * t92;
		let t94 = x2 + t93;
		let t95 = words2(t94);
		stj_u32(live, x19, |j| (x1 as *mut u8).add(t95[j] as usize * 1));
		let t96: R<2> = lo(x9);
		let t97 = x3 + t75;
		let t98 = t75 * t97;
		let t99 = x2 + t98;
		let t100 = words2(t99);
		stj_u32(live, t96, |j| (x1 as *mut u8).add(t100[j] as usize * 1));
		let t101: R<2> = lo(x10);
		let t102 = x3 + t2;
		let t103 = t75 * t102;
		let t104 = x2 + t103;
		let t105 = words2(t104);
		stj_u32(live, t101, |j| (x1 as *mut u8).add(t105[j] as usize * 1));
		let t106 = splat(6u32);
		let t107 = x3 + t106;
		let t108 = t75 * t107;
		let t109 = x2 + t108;
		let t110 = words2(t109);
		stj_u32(live, t3, |j| (x1 as *mut u8).add(t110[j] as usize * 1));
		let t111 = splat(7u32);
		let t112 = x3 + t111;
		let t113 = t75 * t112;
		let t114 = x2 + t113;
		let t115 = words2(t114);
		stj_u32(live, t47, |j| (x1 as *mut u8).add(t115[j] as usize * 1));
		x24 = t3;
		x25 = t47;
		x26 = 0u32;
		let mut t116 = live;
		loop {
			let t117 = splat(x26);
			let t118 = cle_r(t117, x20);
			t116 = t116 & t118;
			if !any(&t116) { break; }
			let t119 = splat(8u32);
			let t120 = x3 + t119;
			let t121 = splat(4u32.wrapping_mul(x26));
			x27 = t120 + t121;
			let t122 = t75 * x27;
			let t123 = x2 + t122;
			let t124 = words2(t123);
			stj_u32(t116, t47, |j| (x1 as *mut u8).add(t124[j] as usize * 1));
			let t125 = splat(x26);
			let t126 = ceq_r(t125, x20);
			let mut t127 = Z2;
			let t128 = t116 & t126;
			let t129 = t116 & !t126;
			{
				t127 = bsl_r(t128, t3, t127);
			}
			{
				let t130: R<2> = R(core::array::from_fn(|r| vshlq_u32(x21[r], vnegq_s32(vdupq_n_s32((4u32.wrapping_mul(x26) & 31) as i32)))));
				let t131 = splat(15u32);
				let t132 = t130 & t131;
				t127 = bsl_r(t129, t132, t127);
			}
			x28 = t127;
			x29 = t111;
			x30 = t47;
			let t133 = splat64(0i64 as u64);
			x31 = t133;
			let t134 = splat(15u32);
			let t135 = cne_r(x28, t134);
			let t136 = t116 & t135;
			if any(&t136) {
				let t137 = splat(x26);
				let t138 = ceq_r(t137, x20);
				let mut t139 = Z2;
				let t140 = t136 & t138;
				let t141 = t136 & !t138;
				{
					t139 = bsl_r(t140, x22, t139);
				}
				if any(&t141) {
					let t142 = splat(14u32);
					let t143 = ceq_r(x28, t142);
					let mut t144 = Z2;
					let t145 = t141 & t143;
					let t146 = t141 & !t143;
					{
						t144 = bsl_r(t145, x17, t144);
					}
					if any(&t146) {
						let t147: R<2>;
						let t148 = bits(&t146);
						if t148.count_ones() <= 2 {
							let t149 = words2(x28);
							let t150 = words2(x18);
							let mut t151 = [0u32; 8];
							let mut t152 = t148;
							while t152 != 0 {
								let j = t152.trailing_zeros() as usize;
								t152 &= t152 - 1;
								let t153 = ib913d1ed374064b3(l, lid0, splat(u32::MAX), t149[j], t150[j] != 0);
								t151[j] = t153;
							}
							t147 = regs2(t151);
						} else {
							t147 = if076ab38a54b64c7(l, lid0, t146, x28, x18);
						}
						t144 = bsl_r(t146, t147, t144);
					}
					t139 = bsl_r(t141, t144, t139);
				}
				x32 = t139;
				let t154 = splat64(x1 as usize as u64);
				x33 = i4600eab26c930514(l, lid0, t136, x0, t154, x4, x5, x6, x32);
				let t155 = ceq_r(x33, t3);
				let mut t156 = Z2;
				let t157 = t136 & t155;
				let t158 = t136 & !t155;
				{
					t156 = bsl_r(t157, t47, t156);
				}
				if any(&t158) {
					let t159 = cat_w(lo(x33), Z2);
					let t160 = iff197201f43448af(l, lid0, t158, x0, x4, t159, &mut x31);
					t156 = bsl_r(t158, t160, t156);
				}
				x29 = bsl_r(t136, t156, x29);
				let t161 = ceq_r(x33, t3);
				let t162 = t136 & t161;
				{
					x31 = bsl_w(t162, t133, x31);
				}
			}
			let t163 = ceq_r(x29, t33);
			let t164 = t116 & t163;
			if any(&t164) {
				let t165: R<2>;
				let t166 = bits(&t164);
				if t166.count_ones() <= 2 {
					let t167 = words2(x2);
					let t168 = words2(x27);
					let t169 = words4(x31);
					let mut t170 = [0u32; 8];
					let mut t171 = t166;
					while t171 != 0 {
						let j = t171.trailing_zeros() as usize;
						t171 &= t171 - 1;
						let t172 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t167[j], t168[j], ((t169[8 + j] as u64) << 32 | t169[j] as u64) as i64);
						t170[j] = t172;
					}
					t165 = regs2(t170);
				} else {
					t165 = i54bcb1da4862f156(l, lid0, t164, x1, x2, x27, x31);
				}
				x34 = t165;
				let t173 = cne_r(x34, t3);
				let t174 = t164 & t173;
				if any(&t174) {
					x29 = bsl_r(t174, t86, x29);
					let t175 = x34 + t33;
					let t176 = t75 * t175;
					let t177 = x2 + t176;
					let t178 = ix_on(t174, t177);
					let t179 = ld_u32(x1 as *const u8, t178, 1);
					x30 = bsl_r(t174, t179, x30);
				}
				let t180 = t164 & !t173;
				if any(&t180) {
					let t181 = splat(x26);
					let t182 = ceq_r(t181, x20);
					let t183 = t180 & t182;
					if any(&t183) {
						x24 = bsl_r(t183, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0], x24);
						let t184 = (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] + t33;
						(*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0] = bsl_r(t183, t184, (*(core::ptr::addr_of_mut!(*x7) as *mut [R<2>; 1]))[0]);
						let t185: R<2>;
						let t186 = bits(&t183);
						if t186.count_ones() <= 2 {
							let t187 = words2(x24);
							let mut t188 = [0u32; 8];
							let mut t189 = t186;
							while t189 != 0 {
								let j = t189.trailing_zeros() as usize;
								t189 &= t189 - 1;
								let t190 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), t187[j], 253u32, 0u32);
								t188[j] = t190;
							}
							t185 = regs2(t188);
						} else {
							let t191 = splat(253u32);
							t185 = ice59b9c68fba87dd(l, lid0, t183, x24, t191, 0u32);
						}
						x30 = bsl_r(t183, t185, x30);
					}
					let t192 = t180 & !t182;
					{
						let t193 = splat(11u32);
						res = bsl_r(t192, t193, res);
						live = live & !t192;
					}
				}
			}
			let t194 = t116 & !t163;
			if any(&t194) {
				let t195 = ceq_r(x29, t106);
				let t196 = t194 & t195;
				if any(&t196) {
					let t197 = splat(x26);
					let t198 = cne_r(t197, x20);
					let t199 = t196 & t198;
					{
						let t200 = splat(11u32);
						res = bsl_r(t199, t200, res);
						live = live & !t199;
					}
				}
				let t201 = t194 & !t195;
				if any(&t201) {
					let t202 = ceq_r(x29, t47);
					let t203 = t201 & t202;
					{
						res = bsl_r(t203, t119, res);
						live = live & !t203;
					}
				}
			}
			let t204 = t116 & live;
			if any(&t204) {
				let t205 = ceq_r(x29, t86);
				let t206 = ceq_r(x29, t75);
				let t207 = t205 | t206;
				let t208 = ceq_r(x29, t2);
				let t209 = t207 | t208;
				let t210 = ceq_r(x29, t111);
				let t211 = t209 | t210;
				let t212 = t204 & t211;
				{
					let t213 = splat(1u32.wrapping_shl(x26 as u32));
					let t214 = x25 | t213;
					x25 = bsl_r(t212, t214, x25);
				}
				let t215 = t75 * x27;
				let t216 = x2 + t215;
				let t217 = words2(t216);
				stj_u32(t204, x29, |j| (x1 as *mut u8).add(t217[j] as usize * 1));
				let t218 = x27 + t33;
				let t219 = t75 * t218;
				let t220 = x2 + t219;
				let t221 = words2(t220);
				stj_u32(t204, x30, |j| (x1 as *mut u8).add(t221[j] as usize * 1));
				let t222: R<2> = lo(x31);
				let t223 = x27 + t86;
				let t224 = t75 * t223;
				let t225 = x2 + t224;
				let t226 = words2(t225);
				stj_u32(t204, t222, |j| (x1 as *mut u8).add(t226[j] as usize * 1));
				let t227 = shr64(x31, 32u64 as u32);
				let t228: R<2> = lo(t227);
				let t229 = x27 + t91;
				let t230 = t75 * t229;
				let t231 = x2 + t230;
				let t232 = words2(t231);
				stj_u32(t204, t228, |j| (x1 as *mut u8).add(t232[j] as usize * 1));
			}
			let t233 = t116 & live;
			let t234 = x26;
			x26 = x26.wrapping_add(1u32);
			t116 = t116 & live;
		}
		if any(&live) {
			let t235 = x3 + t106;
			let t236 = t75 * t235;
			let t237 = x2 + t236;
			let t238 = words2(t237);
			stj_u32(live, x24, |j| (x1 as *mut u8).add(t238[j] as usize * 1));
			let t239 = x3 + t111;
			let t240 = t75 * t239;
			let t241 = x2 + t240;
			let t242 = words2(t241);
			stj_u32(live, x25, |j| (x1 as *mut u8).add(t242[j] as usize * 1));
			let t243 = splat(8u32);
			let t244 = x3 + t243;
			let t245 = x20 + t33;
			let t246 = t75 * t245;
			let t247 = t244 + t246;
			(*(core::ptr::addr_of_mut!(*x8) as *mut [R<2>; 1]))[0] = bsl_r(live, t247, (*(core::ptr::addr_of_mut!(*x8) as *mut [R<2>; 1]))[0]);
			res = bsl_r(live, t47, res);
			live = live & !live;
		}
	}
	res
}

/// `named_row`.
pub(super) unsafe fn i26e4745736502b73(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: R<2>, x3b: *const u8, x3i: u32) -> R<2> {
    let a0: u32 = (x1.wrapping_add(24usize) as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(28usize) as *const u32).read_unaligned();
    let a2: u32 = (x1.wrapping_add(32usize) as *const u32).read_unaligned();
    let a3: u64 = (x1 as *const u64).read_unaligned();
    let a4: u64 = (x1.wrapping_add(8usize) as *const u64).read_unaligned();
	let mut x4 = [0u8; 12];
	let mut x7: [R<4>; 4] = [Z4; 4];
	let mut x9: [R<2>; 3] = [Z2; 3];
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if any(&live) { core::ptr::write_bytes((x4.as_mut_ptr() as *const u8) as *mut u8, 0, 12); }
	((x4.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(a0);
	((x4.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(a1);
	((x4.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(a2);
	x5 = Z2;
	x6 = 0u32;
	loop {
		if !(x6 < 3u32) { break; }
		x8 = 0u32;
		loop {
			if !(x8 < 4u32) { break; }
			let t0: u32 = ((x4.as_mut_ptr() as *const u8).wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(x8);
			let t1 = splat64(arg0 as usize as u64);
			let t2 = splat(a3 as u32);
			let t3 = splat(t0);
			let t4 = ib22974c45b223b2c(l, lid0, live, t1, t2, x2, t3);
			let t5 = (x8 as u64).wrapping_mul(8u64) as usize / 8;
			x7[t5] = bsl_w(live, t4, x7[t5]);
			let t6 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t7 = splat64(arg0 as usize as u64);
		let t8 = splat(a4 as u32);
		let t9 = i190818f17308f481(l, lid0, live, t7, t8, &mut x7, &mut x9);
		let t10 = live & t9;
		{
			let t11 = splat(1u32.wrapping_shl(x6 as u32));
			let t12 = x5 | t11;
			x5 = bsl_r(t10, t12, x5);
			let t13 = iota(x3i);
			let t14 = words2(t13);
			stj_u32(t10, x9[0], |j| (x3b.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t14[j] as usize * 12));
		}
		let t15 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `rr_string`.
pub(super) unsafe fn i26fa57b6060b8a23(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<4>) -> R<2> {
	let mut x4_16: bool = false;
	let mut x4_17: u8 = 0;
	let mut x4_18: u16 = 0;
	let mut x4_20: u32 = 0;
	let [mut x3_8, mut x4_8, mut x3_12, mut x4_12] = [Z2; 4];
	let [mut x3_0, mut x4_0] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i8f41fb9dc06e62e3(l, lid0, live, x0, x1);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x3_0 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t2, 24);
	let t3 = addrs_w(x3_0, live);
	let t4 = ix_on(live, t1);
	x3_8 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t4, 24);
	let t5 = ix_on(live, t1);
	x3_12 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(12) as *const u8, t5, 24);
	let t6 = id0fda6ac88ec5cb5(l, lid0, live, x0, x1);
	let t7 = splat(46u32);
	let t8 = cne_r(t6, t7);
	let t9 = x3_12 - x3_8;
	let t10 = splat(2u32);
	let t11 = clt_r(t9, t10);
	let t12 = t8 | t11;
	let t13: R<2> = lo(x3_8);
	let t14 = x3_0 + cat_w(t13, Z2);
	let t15 = lda_u8(t14, live);
	let t16 = splat(34i32 as u32);
	let t17 = cne_r(t15, t16);
	let t18 = t12 | t17;
	let t19 = splat(1u32);
	let t20 = x3_12 - t19;
	let t21: R<2> = lo(t20);
	let t22 = x3_0 + cat_w(t21, Z2);
	let t23 = lda_u8(t22, live);
	let t24 = cne_r(t23, t16);
	let t25 = t18 | t24;
	let t26 = live & t25;
	{
		let t27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t26, t27, res);
		live = live & !t26;
	}
	if any(&live) {
		x4_0 = splat64((0usize as *const u8) as usize as u64);
		let t28 = addrs_w(x4_0, live);
		let t29 = Z2;
		x4_8 = t29;
		x4_12 = t29;
		x4_16 = false;
		x4_17 = 0u8;
		x4_18 = 0u16;
		x4_20 = 0u32;
		x4_0 = x3_0;
		let t30 = addrs_w(x4_0, live);
		x4_8 = x3_8 + t19;
		x4_12 = x3_12 - t19;
		x4_16 = 1i32 != 0;
		sta_u64(x2, live, x4_0);
		let t31 = x2 + splat64(8u64);
		sta_u32(t31, live, x4_8);
		let t32 = x2 + splat64(12u64);
		sta_u32(t32, live, x4_12);
		let t33 = x2 + splat64(16u64);
		let t34 = words4(t33);
		let t35 = words2(live);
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
		let t43 = words4(x4_0);
		let t44 = words2(x4_8);
		let t45 = words2(x4_12);
		for j in 0..8 { (t42[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t43[8 + j] as u64) << 32 | t43[j] as u64) as usize as *const u8); (t42[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t44[j]); (t42[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t45[j]); (t42[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x4_16); (t42[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x4_17); (t42[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x4_18); (t42[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x4_20); }
		let t46: R<2>;
		let t47 = bits(&live);
		if t47.count_ones() <= 2 {
			let mut t48 = [0u32; 8];
			let mut t49 = t47;
			while t49 != 0 {
				let j = t49.trailing_zeros() as usize;
				t49 &= t49 - 1;
				let t50: *const u8 = ((t42.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t51 = i3e3c10c3adce7187(l, lid0, splat(u32::MAX), t50);
				t48[j] = vgetq_lane_u32::<0>(t51[0]);
			}
			t46 = regs2(t48);
		} else {
			t46 = i51fcfb813d3d8df5(l, lid0, live, t42.as_ptr() as *const u8, 0u32);
		}
		res = bsl_r(live, t46, res);
		live = live & !live;
	}
	res
}

/// `fx_capped`.
pub(super) unsafe fn i270ee26a045d2fe2(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t1, 112);
	let t3 = splat(4u32);
	let t4 = ceq_r(t2, t3);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t5, 112);
	let t7 = splat(1u32);
	let t8 = ceq_r(t6, t7);
	res = t4 & t8;
	return res;
}

/// `delta_net_of`.
pub(super) unsafe fn i2742f359704bf3d7(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9] = [Z2; 4];
	let [mut x3, mut x5] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = splat64(2611923443488327891u64);
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x1i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t2, 80);
		let t4 = splat(x4);
		let t5 = clt_r(t4, t3);
		t0 = t0 & t5;
		if !any(&t0) { break; }
		let t6 = splat(x4);
		let t7 = id32b86ce211559fa(l, lid0, t0, x1b, x1i, x2, t6);
		let t8: R<4>;
		let t9 = bits(&t0);
		if t9.count_ones() <= 2 {
			let t10 = words4(x3);
			let t11 = words4(t7);
			let mut t12 = [0u32; 16];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i643aab572f1ef094(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t10[8 + j] as u64) << 32 | t10[j] as u64, (t11[8 + j] as u64) << 32 | t11[j] as u64);
				let t15: u64 = t14;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t8 = regs4(t12);
		} else {
			let t16 = splat64(0u64);
			t8 = icc0936314fd6ce59(l, lid0, t0, t16, 0u32, x3, t7);
		}
		x3 = bsl_w(t0, t8, x3);
		let t17 = t0 & live;
		let t18 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t19 = splat64(0u64);
	let t20 = splat64(24301u64);
	x3 = icc0936314fd6ce59(l, lid0, live, t19, 0u32, x3, t20);
	let t21 = iota(x0i);
	let t22 = ix_on(live, t21);
	let t23 = ld_u64(x0b as *const u8, t22, 80);
	x5 = i225409e879c226f2(l, lid0, live, t23);
	let t24 = addrs_w(x5, live);
	let t25 = ix_on(live, t21);
	let t26 = ld_u64(x0b as *const u8, t25, 80);
	let t27 = t26 + splat64(632u64);
	x6 = lda_u32(t27, live);
	let t28: R<2> = lo(x3);
	x7 = t28 & x6;
	let mut t29 = live;
	loop {
		let t30 = splat(if true { u32::MAX } else { 0 });
		t29 = t29 & t30;
		if !any(&t29) { break; }
		let t31: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x7[r])));
		let t32: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x7[r])));
		let t33 = cat_w(t31, t32);
		let t34 = x5 + t33;
		let t35: R<2>;
		let t36 = bits(&t29);
		if t36.count_ones() <= 2 {
			let t37 = words4(t34);
			let mut t38 = [0u32; 8];
			let mut t39 = t36;
			while t39 != 0 {
				let j = t39.trailing_zeros() as usize;
				t39 &= t39 - 1;
				let t40 = icb00ca30815f117c(l, lid0, splat(u32::MAX), ((t37[8 + j] as u64) << 32 | t37[j] as u64) as u64 as usize as *const u8);
				t38[j] = t40;
			}
			t35 = regs2(t38);
		} else {
			t35 = ib6e985dd9d3ad122(l, lid0, t29, t34);
		}
		x8 = t35;
		let t41 = Z2;
		let t42 = ceq_r(x8, t41);
		let t43 = t29 & t42;
		{
			let t44 = splat(0i32 as u32);
			res = bsl_r(t43, t44, res);
			live = live & !t43;
		}
		let t45 = t29 & live;
		if any(&t45) {
			x9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x10 = 0u32;
			let mut t46 = t45;
			loop {
				let t47 = iota(x1i);
				let t48 = ix_on(t46, t47);
				let t49 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t48, 80);
				let t50 = splat(x10);
				let t51 = clt_r(t50, t49);
				let t52 = t51 & x9;
				t46 = t46 & t52;
				if !any(&t46) { break; }
				let t53 = ix_on(t46, t21);
				let t54 = ld_u64(x0b as *const u8, t53, 80);
				let t55 = splat(1u32);
				let t56 = x8 - t55;
				let t57: R<4>;
				let t58 = bits(&t46);
				if t58.count_ones() <= 2 {
					let t59 = words4(t54);
					let t60 = words2(t56);
					let mut t61 = [0u32; 16];
					let mut t62 = t58;
					while t62 != 0 {
						let j = t62.trailing_zeros() as usize;
						t62 &= t62 - 1;
						let t63 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t59[8 + j] as u64) << 32 | t59[j] as u64) as usize as *const u8, t60[j], x10);
						let t64: u64 = t63 as u64;
						t61[j] = t64 as u32;
						t61[8 + j] = (t64 >> 32) as u32;
					}
					t57 = regs4(t61);
				} else {
					let t65 = splat(x10);
					t57 = i1c5ec8f209decd30(l, lid0, t46, t54, t56, t65);
				}
				let t66 = splat(x10);
				let t67 = id32b86ce211559fa(l, lid0, t46, x1b, x1i, x2, t66);
				let t68 = eq64(t57, t67);
				x9 = bsl_r(t46, t68, x9);
				let t69 = t46 & live;
				let t70 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t71 = t45 & x9;
			if any(&t71) {
				let t72 = ix_on(t71, t21);
				let t73 = ld_u64(x0b as *const u8, t72, 80);
				let t74: R<2>;
				let t75 = bits(&t71);
				if t75.count_ones() <= 2 {
					let t76 = words4(t73);
					let t77 = words2(x7);
					let mut t78 = [0u32; 8];
					let mut t79 = t75;
					while t79 != 0 {
						let j = t79.trailing_zeros() as usize;
						t79 &= t79 - 1;
						let t80 = i324276ec227befc0(l, lid0, splat(u32::MAX), ((t76[8 + j] as u64) << 32 | t76[j] as u64) as usize as *const u8, t77[j]);
						t78[j] = t80 as u32;
					}
					t74 = regs2(t78);
				} else {
					t74 = i52b2d9e8950f5c65(l, lid0, t71, t73, x7);
				}
				res = bsl_r(t71, t74, res);
				live = live & !t71;
			}
		}
		let t81 = t29 & live;
		let t82 = splat(1u32);
		let t83 = x7 + t82;
		x7 = t83 & x6;
		t29 = t29 & live;
	}
	res
}

/// `house_probe_items_inner`.
pub(super) unsafe fn i2777ff0f99d3c662(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					ie526d3dee86cc62b(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<2>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = regs2(t9);
					t6 = !t7;
				}
				x10 = t6;
				let t12 = x10 & live;
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z2;
				let t14 = live & x10;
				let t15 = live & !x10;
				if any(&t14) {
					let t16: R<2>;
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
							let t24 = i0cff7413b5063a74(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i0cff7413b5063a74(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = bsl_r(t14, t16, t13);
				}
				{
					t13 = bsl_r(t15, t1, t13);
				}
				let t30 = bits(&live);
				let t31 = words2(t13);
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

/// `merge_passes_inner`.
pub(super) unsafe fn i27b16e87f8e78a6c(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
	let [mut x12_16, mut x12_20] = [Z2; 2];
	let mut x12_0 = Z4;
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
	let t2 = cge_r(t0, t1);
	let t3 = !t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5: R<2>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = regs2(t7);
		} else {
			let t10 = ia64281cdbdba3f28(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = bsl_r(t3, t5, t4);
	}
	{
		live = live & !t4;
	}
	if any(&live) {
		let t11 = i7761051ecbad1227(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = ia57580007c500a69(l, lid0, live, t12, t15);
		let t17 = ix_on(live, t13);
		x12_0 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t17, 64);
		let t18 = addrs_w(x12_0, live);
		let t19 = ix_on(live, t13);
		x12_16 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(16) as *const u8, t19, 64);
		let t20 = ix_on(live, t13);
		x12_20 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(20) as *const u8, t20, 64);
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t21 = ix_on(live, t13);
		let t22 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t21, 48);
		i269a7797e86f0e27(l, lid0, live, t11.as_ptr() as *const u8, 0u32, x12_0, 12u32, x12_0, x12_16, x12_20, t22, x10);
	}
}

/// `pl_fold`.
pub(super) unsafe fn i27c361e9640581b1(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: u32) {
	let mut x11: u32 = 0;
	let mut x16: u32 = 0;
	let mut x22: u32 = 0;
	let mut x24: u32 = 0;
	let mut x30: u32 = 0;
	let mut x37: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x12, mut x15, mut x21, mut x23, mut x25, mut x26, mut x27, mut x28, mut x29, mut x36] = [Z2; 16];
	let [mut x13, mut x14, mut x17, mut x18, mut x19, mut x20, mut x31, mut x32, mut x33, mut x34, mut x35, mut x38, mut x39] = [Z4; 13];
	let mut live = k;
	if !any(&live) { return; }
	x5 = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x4.wrapping_mul(1704u32).wrapping_add(336u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(1704u32))));
	let t0: R<2>;
	if (4u32) == 4u32 && ((x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(488usize) as *const u32).read_unaligned())) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
		let t1 = (x1 as *const u8).add((x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(488usize) as *const u32).read_unaligned()) as usize) * 1);
		t0 = R(core::array::from_fn(|r| vld1q_u32((t1 as *const u32).add(4 * r))));
	} else {
		let mut t2 = Z2;
		if ((x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(488usize) as *const u32).read_unaligned())) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&live) {
			let t3 = (x1 as *const u8).add((x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(488usize) as *const u32).read_unaligned()) as usize) * 1);
			let t4 = (4u32 as usize) * 1;
			t2 = ldj_u32(|j| t3.add(j * t4) as *const u8);
		} else {
			let t5: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x4.wrapping_mul(4u32).wrapping_add((x1.wrapping_add(488usize) as *const u32).read_unaligned())), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t6 = ix_on(live, t5);
			t2 = ld_u32(x1 as *const u8, t6, 1);
		}
		t0 = t2;
	}
	x6 = t0;
	let t7 = splat(416u32);
	let t8 = x5 + t7;
	let t9 = Z2;
	let t10 = words2(t8);
	stj_u32(live, t9, |j| (x3 as *mut u8).add(t10[j] as usize * 1));
	let t11 = splat(16u32);
	let t12 = x6 + t11;
	let t13 = ix_on(live, t12);
	x7 = ld_u32(x1 as *const u8, t13, 1);
	let t14 = splat(20u32);
	let t15 = x6 + t14;
	let t16 = ix_on(live, t15);
	x8 = ld_u32(x1 as *const u8, t16, 1);
	let t17 = splat(36u32);
	let t18 = x6 + t17;
	let t19 = ix_on(live, t18);
	x9 = ld_u32(x1 as *const u8, t19, 1);
	let t20 = splat(24u32);
	let t21 = x6 + t20;
	let t22 = ix_on(live, t21);
	x10 = ld_u32(x1 as *const u8, t22, 1);
	let t23 = ceq_r(x8, t9);
	let t24 = t11 * x9;
	let t25 = splat(2528u32);
	let t26 = t25 + t24;
	let t27 = splat(12u32);
	let t28 = t26 + t27;
	let t29 = ix_on(live, t28);
	let t30 = ld_u32(x1 as *const u8, t29, 1);
	let t31 = cne_r(t30, t9);
	let t32 = t23 | t31;
	let t33 = live & t32;
	{
		live = live & !t33;
	}
	if any(&live) {
		let t34 = iota(x4);
		let t35 = i250e6bd00cdb3376(l, lid0, live, x0, x1, x2, x3, t34, x6);
		let t36 = i400d7b5e9d4f446f(l, lid0, live, x3, x5, 0u32);
		x12 = ne64(t36, splat64(0u64));
		x13 = i400d7b5e9d4f446f(l, lid0, live, x3, x5, 1u32);
		x14 = splat64(0u64);
		let t37 = splat(48u32);
		x15 = x6 + t37;
		x16 = 0u32;
		let mut t38 = live;
		loop {
			let t39 = splat(x16);
			let t40 = clt_r(t39, x10);
			let t41 = splat(if x16 < 64u32 { u32::MAX } else { 0 });
			let t42 = t40 & t41;
			t38 = t38 & t42;
			if !any(&t38) { break; }
			let t43: R<4>;
			let t44 = bits(&t38);
			if t44.count_ones() <= 2 {
				let t45 = words2(x5);
				let mut t46 = [0u32; 16];
				let mut t47 = t44;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					let t48 = i2d05040db15fc7f8(l, lid0, splat(u32::MAX), x3, t45[j], x16);
					let t49: u64 = t48;
					t46[j] = t49 as u32;
					t46[8 + j] = (t49 >> 32) as u32;
				}
				t43 = regs4(t46);
			} else {
				t43 = i400d7b5e9d4f446f(l, lid0, t38, x3, x5, x16);
			}
			x17 = t43;
			let t50 = splat(680u32);
			let t51 = x5 + t50;
			let t52 = splat(4u32.wrapping_mul(x16));
			let t53 = t51 + t52;
			let t54 = ix_on(t38, t53);
			let t55 = ld_u32(x3 as *const u8, t54, 1);
			x18 = cat_w(lo(t55), Z2);
			let t56 = lt64(splat64(0u64), x17);
			let t57 = t38 & t56;
			if any(&t57) {
				let t58 = x17 + x18;
				let t59: R<4>;
				let t60 = bits(&t57);
				if t60.count_ones() <= 2 {
					let t61 = words4(x14);
					let t62 = words4(t58);
					let mut t63 = [0u32; 16];
					let mut t64 = t60;
					while t64 != 0 {
						let j = t64.trailing_zeros() as usize;
						t64 &= t64 - 1;
						let t65 = i3945503ec1602e5e(l, lid0, splat(u32::MAX), (t61[8 + j] as u64) << 32 | t61[j] as u64, (t62[8 + j] as u64) << 32 | t62[j] as u64);
						let t66: u64 = t65;
						t63[j] = t66 as u32;
						t63[8 + j] = (t66 >> 32) as u32;
					}
					t59 = regs4(t63);
				} else {
					t59 = i439aef31cc1a78b9(l, lid0, t57, x14, t58);
				}
				x14 = bsl_w(t57, t59, x14);
				let t67 = x15 + t11;
				let t68 = ix_on(t57, t67);
				let t69 = ld_u32(x1 as *const u8, t68, 1);
				x19 = sx64(t69);
				let t70 = x15 + t14;
				let t71 = ix_on(t57, t70);
				let t72 = ld_u32(x1 as *const u8, t71, 1);
				x20 = sx64(t72);
				let t73 = splat(4294967295u32);
				x21 = t73;
				x22 = 0u32;
				let mut t74 = t57;
				loop {
					let t75 = iota(0u32);
					let t76 = ix_on(t74, t75);
					let t77 = ld_u32((t35.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t76, 64);
					let t78 = splat(x22);
					let t79 = clt_r(t78, t77);
					let t80 = ceq_r(x21, t73);
					let t81 = t79 & t80;
					t74 = t74 & t81;
					if !any(&t74) { break; }
					let t82 = ix_on(t74, t75);
					let t83 = ld_u64((t35.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t82, 64);
					let t84 = ix_on(t74, t75);
					let t85 = ld_u64((t35.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t84, 64);
					let t86 = splat(x22);
					x23 = i872f4f810860ad31(l, lid0, t74, x0, t83, t85, t86);
					let t87 = i13051206617fb895(l, lid0, t74, x0, x23);
					let t88 = eq64(t87, x19);
					let t89 = t74 & t88;
					let mut t90: R<2> = t88;
					if any(&t89) {
						let t91 = i01879d3765351561(l, lid0, t89, x0, x23);
						let t92 = eq64(t91, x20);
						t90 = bsl_r(t89, t92, t90);
					}
					let t93 = t74 & t90;
					{
						let t94 = splat(x22);
						x21 = bsl_r(t93, t94, x21);
					}
					let t95 = t74 & live;
					let t96 = x22;
					x22 = x22.wrapping_add(1u32);
				}
				let t97 = cne_r(x21, t73);
				let t98 = t57 & t97;
				if any(&t98) {
					let t99: R<4>;
					let t100 = bits(&t98);
					if t100.count_ones() <= 2 {
						let t101 = words2(x5);
						let mut t102 = [0u32; 16];
						let mut t103 = t100;
						while t103 != 0 {
							let j = t103.trailing_zeros() as usize;
							t103 &= t103 - 1;
							let t104 = i2d05040db15fc7f8(l, lid0, splat(u32::MAX), x3, t101[j], x16.wrapping_add(1u32));
							let t105: u64 = t104;
							t102[j] = t105 as u32;
							t102[8 + j] = (t105 >> 32) as u32;
						}
						t99 = regs4(t102);
					} else {
						t99 = i400d7b5e9d4f446f(l, lid0, t98, x3, x5, x16.wrapping_add(1u32));
					}
					let t106: R<4>;
					let t107 = bits(&t98);
					if t107.count_ones() <= 2 {
						let t108 = words4(t99);
						let mut t109 = [0u32; 16];
						let mut t110 = t107;
						while t110 != 0 {
							let j = t110.trailing_zeros() as usize;
							t110 &= t110 - 1;
							let t111 = ie97479e23b5acb05(l, lid0, splat(u32::MAX), (t108[8 + j] as u64) << 32 | t108[j] as u64, 65536u64);
							let t112: u64 = t111;
							t109[j] = t112 as u32;
							t109[8 + j] = (t112 >> 32) as u32;
						}
						t106 = regs4(t109);
					} else {
						let t113 = splat64(65536u64);
						t106 = ifa48334e9f5ddb03(l, lid0, t98, t99, t113);
					}
					let (mut t114xl, mut t114xh, mut t114yl, mut t114yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
					vst1q_u32(t114xl.as_mut_ptr().add(0), t106[0]); vst1q_u32(t114xh.as_mut_ptr().add(0), t106[2]); vst1q_u32(t114yl.as_mut_ptr().add(0), x17[0]); vst1q_u32(t114yh.as_mut_ptr().add(0), x17[2]);
					vst1q_u32(t114xl.as_mut_ptr().add(4), t106[1]); vst1q_u32(t114xh.as_mut_ptr().add(4), t106[3]); vst1q_u32(t114yl.as_mut_ptr().add(4), x17[1]); vst1q_u32(t114yh.as_mut_ptr().add(4), x17[3]);
					for j in 0..8 { let q = (((t114xh[j] as u64) << 32 | t114xl[j] as u64) as u64).checked_div(((t114yh[j] as u64) << 32 | t114yl[j] as u64) as u64).unwrap_or(0) as u64; t114xl[j] = q as u32; t114xh[j] = (q >> 32) as u32; }
					let t115: R<2> = R([vld1q_u32(t114xl.as_ptr().add(0)), vld1q_u32(t114xl.as_ptr().add(4))]);
					let t116: R<2> = R([vld1q_u32(t114xh.as_ptr().add(0)), vld1q_u32(t114xh.as_ptr().add(4))]);
					let t117 = cat_w(t115, t116);
					let t118 = splat(936u32);
					let t119 = x5 + t118;
					let t120 = splat(8u32);
					let t121 = t120 * x21;
					let t122 = t119 + t121;
					let t123 = words2(t122);
					stj_u64(t98, t117, |j| (x3 as *mut u8).add(t123[j] as usize * 1));
					let t124 = splat(28u32);
					let t125 = x15 + t124;
					let t126 = ix_on(t98, t125);
					let t127 = ld_u32(x1 as *const u8, t126, 1);
					let t128 = splat(1448u32);
					let t129 = x5 + t128;
					let t130 = splat(4u32);
					let t131 = t130 * x21;
					let t132 = t129 + t131;
					let t133 = words2(t132);
					stj_u32(t98, t127, |j| (x3 as *mut u8).add(t133[j] as usize * 1));
				}
			}
			let t134 = splat(8u32);
			let t135 = x15 + t134;
			let t136 = ix_on(t38, t135);
			let t137 = ld_u32(x1 as *const u8, t136, 1);
			let t138 = splat(4u32);
			let t139 = t138 * t137;
			let t140 = t134 + t139;
			let t141 = t138 * t140;
			x15 = x15 + t141;
			let t142 = t38 & live;
			let t143 = x16;
			x16 = x16.wrapping_add(1u32);
		}
		x24 = 0u32;
		let mut t144 = live;
		loop {
			let t145 = splat(1u32);
			let t146 = x10 + t145;
			let t147 = splat(x24);
			let t148 = clt_r(t147, t146);
			let t149 = splat(if x24 < 64u32 { u32::MAX } else { 0 });
			let t150 = t148 & t149;
			t144 = t144 & t150;
			if !any(&t144) { break; }
			let t151 = splat(424u32);
			let t152 = x5 + t151;
			let t153 = splat(4u32.wrapping_mul(x24));
			let t154 = t152 + t153;
			let t155 = words2(t154);
			stj_u32(t144, t9, |j| (x3 as *mut u8).add(t155[j] as usize * 1));
			let t156 = splat(680u32);
			let t157 = x5 + t156;
			let t158 = splat(4u32.wrapping_mul(x24));
			let t159 = t157 + t158;
			let t160 = words2(t159);
			stj_u32(t144, t9, |j| (x3 as *mut u8).add(t160[j] as usize * 1));
			let t161 = t144 & live;
			let t162 = x24;
			x24 = x24.wrapping_add(1u32);
		}
		let t163 = live & x12;
		{
			let t164: R<2> = lo(x13);
			let t165 = splat(420u32);
			let t166 = x5 + t165;
			let t167 = words2(t166);
			stj_u32(t163, t164, |j| (x3 as *mut u8).add(t167[j] as usize * 1));
			let t168 = splat(408u32);
			let t169 = x5 + t168;
			let t170 = words2(t169);
			stj_u64(t163, x14, |j| (x3 as *mut u8).add(t170[j] as usize * 1));
		}
		let t171 = x5 + t11;
		let t172 = ix_on(live, t171);
		x25 = ld_u32(x3 as *const u8, t172, 1);
		x26 = t9;
		let t173 = ceq_r(x25, t9);
		let t174 = live & t173;
		if any(&t174) {
			x27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			let t175 = splat(4294967295u32);
			let t176 = cne_r(x7, t175);
			let t177 = t174 & t176;
			if any(&t177) {
				let t178 = t35.as_ptr() as *const u8;
				let t179 = if88781f810fdb086(l, lid0, t177, x0, t178, 0u32, x7, &mut x28, &mut x29);
				let t180 = cne_r(t179, t175);
				let t181 = cne_r(x29, t175);
				let t182 = t180 & t181;
				let t183 = cne_r(x29, x28);
				let t184 = t182 & t183;
				x27 = bsl_r(t177, t184, x27);
			}
			x30 = 0u32;
			let mut t185 = t174;
			loop {
				let t186 = iota(0u32);
				let t187 = ix_on(t185, t186);
				let t188 = ld_u32((t35.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t187, 64);
				let t189 = splat(x30);
				let t190 = clt_r(t189, t188);
				let t191 = !x27;
				let t192 = t190 & t191;
				t185 = t185 & t192;
				if !any(&t185) { break; }
				let t193 = splat(x30);
				let t194 = cne_r(t193, x7);
				let t195 = t185 & t194;
				let mut t196: R<2> = t194;
				if any(&t195) {
					let t197 = splat(x30);
					let t198 = ifcf3cc98d00476ab(l, lid0, t195, x0, t35.as_ptr() as *const u8, 0u32, t197);
					t196 = bsl_r(t195, t198, t196);
				}
				let t199 = t185 & t196;
				let mut t200: R<2> = t196;
				if any(&t199) {
					let t201 = i3d644ef716cb272d(l, lid0, t199, x0, t35.as_ptr() as *const u8, 0u32, x30);
					let t202 = lt64(splat64(0u64), t201);
					t200 = bsl_r(t199, t202, t200);
				}
				x27 = bsl_r(t185, t200, x27);
				let t203 = t185 & live;
				let t204 = x30;
				x30 = x30.wrapping_add(1u32);
			}
			let t205 = t174 & x27;
			{
				let t206 = splat(1u32);
				x26 = bsl_r(t205, t206, x26);
			}
		}
		let t207 = live & !t173;
		if any(&t207) {
			let t208 = splat(4u32);
			let t209 = cne_r(x25, t208);
			let t210 = t207 & t209;
			if any(&t210) {
				let t211 = splat(408u32);
				let t212 = x5 + t211;
				let t213 = ix_on(t210, t212);
				x31 = ld_u64(x3 as *const u8, t213, 1);
				let t214 = x5 + t9;
				let t215 = ix_on(t210, t214);
				x32 = ld_u64(x3 as *const u8, t215, 1);
				let t216 = splat(420u32);
				let t217 = x5 + t216;
				let t218 = ix_on(t210, t217);
				let t219 = ld_u32(x3 as *const u8, t218, 1);
				x33 = cat_w(lo(t219), Z2);
				let t220 = lt64(splat64(1u64), x33);
				let mut t221 = Z4;
				let t222 = t210 & t220;
				let t223 = t210 & !t220;
				{
					t221 = bsl_w(t222, x33, t221);
				}
				{
					let t224 = splat64(1u64);
					t221 = bsl_w(t223, t224, t221);
				}
				let t225: R<4>;
				let t226 = bits(&t210);
				if t226.count_ones() <= 2 {
					let t227 = words4(x32);
					let t228 = words4(t221);
					let mut t229 = [0u32; 16];
					let mut t230 = t226;
					while t230 != 0 {
						let j = t230.trailing_zeros() as usize;
						t230 &= t230 - 1;
						let t231 = ie97479e23b5acb05(l, lid0, splat(u32::MAX), (t227[8 + j] as u64) << 32 | t227[j] as u64, (t228[8 + j] as u64) << 32 | t228[j] as u64);
						let t232: u64 = t231;
						t229[j] = t232 as u32;
						t229[8 + j] = (t232 >> 32) as u32;
					}
					t225 = regs4(t229);
				} else {
					t225 = ifa48334e9f5ddb03(l, lid0, t210, x32, t221);
				}
				x34 = t225;
				let t233 = lt64(splat64(1u64), x31);
				let mut t234 = Z4;
				let t235 = t210 & t233;
				let t236 = t210 & !t233;
				{
					t234 = bsl_w(t235, x31, t234);
				}
				{
					let t237 = splat64(1u64);
					t234 = bsl_w(t236, t237, t234);
				}
				x35 = t234;
				x36 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x37 = 0u32;
				let mut t238 = t210;
				loop {
					let t239 = iota(0u32);
					let t240 = ix_on(t238, t239);
					let t241 = ld_u32((t35.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t240, 64);
					let t242 = splat(x37);
					let t243 = clt_r(t242, t241);
					t238 = t238 & t243;
					if !any(&t238) { break; }
					let mut t244 = Z2;
					let t245 = splat(x37);
					let t246 = ifcf3cc98d00476ab(l, lid0, t238, x0, t35.as_ptr() as *const u8, 0u32, t245);
					let t247 = !t246;
					let t248 = t238 & t247;
					if any(&t248) {
						t244 = t244 | t248;
					}
					let t249: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t238[r], live[r]), t244[r])));
					if any(&t249) {
						let t250 = splat(152u32);
						let t251 = x5 + t250;
						let t252 = splat(4u32.wrapping_mul(x37));
						let t253 = t251 + t252;
						let t254 = ix_on(t249, t253);
						let t255 = ld_u32(x3 as *const u8, t254, 1);
						x38 = cat_w(lo(t255), Z2);
						x39 = i3d644ef716cb272d(l, lid0, t249, x0, t35.as_ptr() as *const u8, 0u32, x37);
						let t256 = lt64(splat64(0u64), x38);
						let t257 = lt64(x38, x39);
						let t258 = t256 & t257;
						let t259 = t249 & t258;
						{
							let t260: R<4>;
							let t261 = bits(&t259);
							if t261.count_ones() <= 2 {
								let t262 = words4(x35);
								let t263 = words4(x39);
								let mut t264 = [0u32; 16];
								let mut t265 = t261;
								while t265 != 0 {
									let j = t265.trailing_zeros() as usize;
									t265 &= t265 - 1;
									let t266 = ie97479e23b5acb05(l, lid0, splat(u32::MAX), (t262[8 + j] as u64) << 32 | t262[j] as u64, (t263[8 + j] as u64) << 32 | t263[j] as u64);
									let t267: u64 = t266;
									t264[j] = t267 as u32;
									t264[8 + j] = (t267 >> 32) as u32;
								}
								t260 = regs4(t264);
							} else {
								t260 = ifa48334e9f5ddb03(l, lid0, t259, x35, x39);
							}
							let (mut t268xl, mut t268xh, mut t268yl, mut t268yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
							vst1q_u32(t268xl.as_mut_ptr().add(0), t260[0]); vst1q_u32(t268xh.as_mut_ptr().add(0), t260[2]); vst1q_u32(t268yl.as_mut_ptr().add(0), x38[0]); vst1q_u32(t268yh.as_mut_ptr().add(0), x38[2]);
							vst1q_u32(t268xl.as_mut_ptr().add(4), t260[1]); vst1q_u32(t268xh.as_mut_ptr().add(4), t260[3]); vst1q_u32(t268yl.as_mut_ptr().add(4), x38[1]); vst1q_u32(t268yh.as_mut_ptr().add(4), x38[3]);
							for j in 0..8 { let q = (((t268xh[j] as u64) << 32 | t268xl[j] as u64) as u64).checked_div(((t268yh[j] as u64) << 32 | t268yl[j] as u64) as u64).unwrap_or(0) as u64; t268xl[j] = q as u32; t268xh[j] = (q >> 32) as u32; }
							let t269: R<2> = R([vld1q_u32(t268xl.as_ptr().add(0)), vld1q_u32(t268xl.as_ptr().add(4))]);
							let t270: R<2> = R([vld1q_u32(t268xh.as_ptr().add(0)), vld1q_u32(t268xh.as_ptr().add(4))]);
							let t271 = cat_w(t269, t270);
							x35 = bsl_w(t259, t271, x35);
						}
						let t272 = eq64(x31, splat64(0u64));
						let t273 = splat(88u32);
						let t274 = x5 + t273;
						let t275 = splat(x37);
						let t276 = t274 + t275;
						let t277 = ix_on(t249, t276);
						let t278 = ld_u8(x3 as *const u8, t277, 1);
						let t279 = cne_r(t278, t9);
						let t280 = t272 & t279;
						let t281 = lt64(splat64(1u64), x38);
						let mut t282 = Z4;
						let t283 = t249 & t281;
						let t284 = t249 & !t281;
						{
							t282 = bsl_w(t283, x38, t282);
						}
						{
							let t285 = splat64(1u64);
							t282 = bsl_w(t284, t285, t282);
						}
						let t286 = splat64(2u64) * t282;
						let t287 = ge64(x39, t286);
						let t288 = t280 & t287;
						let t289 = t249 & t288;
						{
							let t290 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
							x36 = bsl_r(t289, t290, x36);
						}
					}
					let t291 = t238 & live;
					let t292 = x37;
					x37 = x37.wrapping_add(1u32);
				}
				let t293 = t210 & x12;
				let mut t294: R<2> = x12;
				if any(&t293) {
					let t295 = lt64(x34, splat64(250u64));
					let t296 = ge64(x31, splat64(250u64));
					let t297 = t295 & t296;
					let t298 = t293 & !t297;
					let mut t299: R<2> = t297;
					if any(&t298) {
						let t300: R<4>;
						let t301 = bits(&t298);
						if t301.count_ones() <= 2 {
							let t302 = words4(x34);
							let mut t303 = [0u32; 16];
							let mut t304 = t301;
							while t304 != 0 {
								let j = t304.trailing_zeros() as usize;
								t304 &= t304 - 1;
								let t305 = ie97479e23b5acb05(l, lid0, splat(u32::MAX), 8u64, (t302[8 + j] as u64) << 32 | t302[j] as u64);
								let t306: u64 = t305;
								t303[j] = t306 as u32;
								t303[8 + j] = (t306 >> 32) as u32;
							}
							t300 = regs4(t303);
						} else {
							let t307 = splat64(8u64);
							t300 = ifa48334e9f5ddb03(l, lid0, t298, t307, x34);
						}
						let t308 = lt64(t300, x31);
						t299 = bsl_r(t298, t308, t299);
					}
					t294 = bsl_r(t293, t299, t294);
				}
				let t309 = t210 & t294;
				{
					let t310 = splat(2u32);
					x26 = bsl_r(t309, t310, x26);
				}
				let t311 = t210 & !t294;
				{
					let t312 = ge64(x35, splat64(250u64));
					let t313 = t312 | x36;
					let t314 = t311 & t313;
					{
						let t315 = splat(1u32);
						x26 = bsl_r(t314, t315, x26);
					}
				}
			}
		}
		let t316 = x5 + t7;
		let t317 = words2(t316);
		stj_u32(live, x26, |j| (x3 as *mut u8).add(t317[j] as usize * 1));
	}
}

/// `ukl_min`.
#[inline]
pub(super) unsafe fn i27dadecff22edf84(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) < (x1)) {
		t0 = x0;
	} else {
		t0 = x1;
	}
	res = t0;
	return res;
}

/// `po_group_walk`.
pub(super) unsafe fn i27dda4acd322052e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<4>, x4: R<4>) -> R<4> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x10: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x5, mut x6, mut x11, mut x12, mut x13, mut x14, mut x17, mut x18, mut x19, mut x20] = [Z2; 10];
	let [mut x7, mut x8, mut x9, mut x16, mut x21, mut x22, mut x23, mut x24] = [Z4; 8];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x5 = ic9fb086fe5f7ba05(l, lid0, live, x0, x1b, x1i, x2);
	let t0 = Z2;
	x6 = t0;
	let t1 = id845b8467937f304(l, lid0, live, x0, x1b, x1i, x2);
	let t2 = live & t1;
	{
		let t3 = splat64(18446744073709551615u64);
		res = bsl_w(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4: R<2> = lo(x2);
		let t5 = shlv64(splat64(1u64), t4);
		x7 = x3 | t5;
		x8 = x4;
		let t6 = splat64(0u64);
		x9 = t6;
		x10 = 0u32;
		let mut t7 = live;
		loop {
			let t8 = iota(x1i);
			let t9 = ix_on(t7, t8);
			let t10 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t9, 64);
			let t11 = splat(x10);
			let t12 = clt_r(t11, t10);
			t7 = t7 & t12;
			if !any(&t7) { break; }
			let mut t13 = Z2;
			let t14 = splat(4294967295u32);
			x11 = t14;
			x12 = t14;
			x13 = t0;
			x14 = t0;
			let t15 = splat(x10);
			let t16 = ceq_r(t15, x2);
			let t17 = shr64(x3, (x10 as u64) as u32);
			let t18 = splat(1u32);
			let t19 = lo(t17) & t18;
			let t20 = ne64(cat_w(t19, Z2), splat64(0u64));
			let t21 = t16 | t20;
			let t22 = t7 & !t21;
			let mut t23: R<2> = t21;
			if any(&t22) {
				let t24 = splat(x10);
				let t25 = ifcf3cc98d00476ab(l, lid0, t22, x0, x1b, x1i, t24);
				let t26 = !t25;
				t23 = bsl_r(t22, t26, t23);
			}
			let t27 = t7 & !t23;
			let mut t28: R<2> = t23;
			if any(&t27) {
				let t29 = splat(x10);
				let t30 = id845b8467937f304(l, lid0, t27, x0, x1b, x1i, t29);
				t28 = bsl_r(t27, t30, t28);
			}
			let t31 = t7 & !t28;
			let mut t32: R<2> = t28;
			if any(&t31) {
				let t33 = splat(x10);
				let t34 = if88781f810fdb086(l, lid0, t31, x0, x1b, x1i, t33, &mut x11, &mut x12);
				let t35 = ceq_r(t34, t14);
				t32 = bsl_r(t31, t35, t32);
			}
			let t36 = t7 & t32;
			if any(&t36) {
				t13 = t13 | t36;
			}
			let t37: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t7[r], live[r]), t13[r])));
			if any(&t37) {
				let t38 = splat(x10);
				let t39 = i519b318c68e060c8(l, lid0, t37, x0, x1b, x1i, t38, x7, &mut x13);
				let t40 = ceq_r(x13, t0);
				let t41 = t37 & t40;
				if any(&t41) {
					t13 = t13 | t41;
				}
				let t42: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t37[r], live[r]), t13[r])));
				if any(&t42) {
					x15 = 0u32;
					let mut t43 = t42;
					loop {
						let t44 = splat(x15);
						let t45 = clt_r(t44, x5);
						t43 = t43 & t45;
						if !any(&t43) { break; }
						x16 = splat64(0i64 as u64);
						let t46 = i76174d3c7cb62979(l, lid0, t43, x0, x1b, x1i, x2, x15, &mut x16);
						let t47 = ceq_r(t46, t18);
						let t48 = t43 & t47;
						let mut t49: R<2> = t47;
						if any(&t48) {
							let t50 = i4a14649925b435a4(l, lid0, t48, x0, x1b, x1i, x16, x3);
							let t51 = !t50;
							t49 = bsl_r(t48, t51, t49);
						}
						let t52 = t43 & t49;
						let mut t53: R<2> = t49;
						if any(&t52) {
							let t54 = ibf87eb927ad17164(l, lid0, t52, x0, x1b, x1i, x10, x16);
							let t55 = !t54;
							t53 = bsl_r(t52, t55, t53);
						}
						let t56 = t43 & t53;
						{
							x14 = bsl_r(t56, t18, x14);
						}
						let t57 = t43 & live;
						let t58 = x15;
						x15 = x15.wrapping_add(1u32);
					}
					let t59 = cne_r(x14, t0);
					let t60 = t42 & t59;
					if any(&t60) {
						t13 = t13 | t60;
					}
					let t61: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t42[r], live[r]), t13[r])));
					if any(&t61) {
						let t62 = cne_r(x12, t14);
						let mut t63 = Z2;
						let t64 = t61 & t62;
						let t65 = t61 & !t62;
						{
							t63 = bsl_r(t64, x12, t63);
						}
						{
							t63 = bsl_r(t65, x11, t63);
						}
						x17 = t63;
						let t66 = ceq_r(x17, t14);
						let t67 = t61 & t66;
						if any(&t67) {
							t13 = t13 | t67;
						}
						let t68: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t61[r], live[r]), t13[r])));
						if any(&t68) {
							let t69 = splat(x10);
							x18 = i519b318c68e060c8(l, lid0, t68, x0, x1b, x1i, t69, x3, &mut x13);
							let t70 = ceq_r(x18, t0);
							let t71 = t68 & t70;
							if any(&t71) {
								t13 = t13 | t71;
							}
							let t72: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t68[r], live[r]), t13[r])));
							if any(&t72) {
								x19 = t0;
								x20 = t0;
								x21 = t6;
								let t73 = splat(x10);
								let t74 = ic9fb086fe5f7ba05(l, lid0, t72, x0, x1b, x1i, t73);
								x22 = ic6fe18415dee801c(l, lid0, t72, t74, x18, &mut x19);
								x23 = ib340fd9fe66808b6(l, lid0, t72, a0, x17, x22, x19, &mut x21);
								let t75: R<4>;
								let t76 = bits(&t72);
								if t76.count_ones() <= 2 {
									let t77 = words2(x17);
									let mut t78 = [0u32; 16];
									let mut t79 = t76;
									while t79 != 0 {
										let j = t79.trailing_zeros() as usize;
										t79 &= t79 - 1;
										let t80 = id2b0f0572c80bbc6(l, lid0, splat(u32::MAX), a0, t77[j], 0u64, 0u32);
										t78[j] = vgetq_lane_u32::<0>(t80[0]);
										t78[8 + j] = vgetq_lane_u32::<0>(t80[2]);
									}
									t75 = regs4(t78);
								} else {
									t75 = i977548d325894b7d(l, lid0, t72, a0, x17, t6, t0);
								}
								let t81 = splat(x10);
								x24 = i9f60ca43701cb84f(l, lid0, t72, x0, x1b, x1i, t81, x17, x18, t75, &mut x20);
								let t82 = lt64(x24, x8);
								let t83 = t72 & t82;
								{
									x8 = bsl_w(t83, x24, x8);
								}
								let t84: R<4>;
								let t85 = bits(&t72);
								if t85.count_ones() <= 2 {
									let t86 = words4(x9);
									let t87 = words4(x23);
									let mut t88 = [0u32; 16];
									let mut t89 = t85;
									while t89 != 0 {
										let j = t89.trailing_zeros() as usize;
										t89 &= t89 - 1;
										let t90 = i3945503ec1602e5e(l, lid0, splat(u32::MAX), (t86[8 + j] as u64) << 32 | t86[j] as u64, (t87[8 + j] as u64) << 32 | t87[j] as u64);
										let t91: u64 = t90;
										t88[j] = t91 as u32;
										t88[8 + j] = (t91 >> 32) as u32;
									}
									t84 = regs4(t88);
								} else {
									t84 = i439aef31cc1a78b9(l, lid0, t72, x9, x23);
								}
								x9 = bsl_w(t72, t84, x9);
								x6 = bsl_r(t72, t18, x6);
							}
						}
					}
				}
			}
			let t92 = t7 & live;
			let t93 = x10;
			x10 = x10.wrapping_add(1u32);
		}
		let t94 = cne_r(x6, t0);
		let mut t95 = Z4;
		let t96 = live & t94;
		let t97 = live & !t94;
		if any(&t96) {
			let t98: R<4>;
			let t99 = bits(&t96);
			if t99.count_ones() <= 2 {
				let t100 = words4(x9);
				let mut t101 = [0u32; 16];
				let mut t102 = t99;
				while t102 != 0 {
					let j = t102.trailing_zeros() as usize;
					t102 &= t102 - 1;
					let t103 = ie97479e23b5acb05(l, lid0, splat(u32::MAX), (t100[8 + j] as u64) << 32 | t100[j] as u64, 65536u64);
					let t104: u64 = t103;
					t101[j] = t104 as u32;
					t101[8 + j] = (t104 >> 32) as u32;
				}
				t98 = regs4(t101);
			} else {
				let t105 = splat64(65536u64);
				t98 = ifa48334e9f5ddb03(l, lid0, t96, x9, t105);
			}
			let t106: R<4>;
			let t107 = bits(&t96);
			if t107.count_ones() <= 2 {
				let t108 = words4(x8);
				let t109 = words4(t98);
				let mut t110 = [0u32; 16];
				let mut t111 = t107;
				while t111 != 0 {
					let j = t111.trailing_zeros() as usize;
					t111 &= t111 - 1;
					let t112 = i3945503ec1602e5e(l, lid0, splat(u32::MAX), (t108[8 + j] as u64) << 32 | t108[j] as u64, (t109[8 + j] as u64) << 32 | t109[j] as u64);
					let t113: u64 = t112;
					t110[j] = t113 as u32;
					t110[8 + j] = (t113 >> 32) as u32;
				}
				t106 = regs4(t110);
			} else {
				t106 = i439aef31cc1a78b9(l, lid0, t96, x8, t98);
			}
			t95 = bsl_w(t96, t106, t95);
		}
		{
			let t114 = splat64(18446744073709551615u64);
			t95 = bsl_w(t97, t114, t95);
		}
		res = bsl_w(live, t95, res);
		live = live & !live;
	}
	res
}

/// `cache_grows`.
#[inline]
pub(super) unsafe fn i27e58c64bb71e7c3(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = if6cfa2182ee8fe25(l, lid0, live, x0);
	res = 2u32.wrapping_mul(((x0.wrapping_add(368usize) as *const u64).read_unaligned() as u32).wrapping_add(1u32)) > t0;
	return res;
}

/// `xt_of`.
#[inline]
pub(super) unsafe fn i284309daca7af902(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: R<4>, x3: *const u8, x4: R<2>, x5b: *const u8, x5i: u32) -> [[u8; 112]; 8] {
	let mut live = k;
	let mut res: [[u8; 112]; 8] = [[0u8; 112]; 8];
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat64(x1 as usize as u64);
	let t2 = splat64(x3 as usize as u64);
	let t3 = splat(4294967295u32);
	let t4 = Z2;
	let t5 = i94b4627c15fb5780(l, lid0, live, t0, t1, x2, t2, x4, x5b, x5i, t3, t3, t4, t4, t4, t3);
	for j in 0..8 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(112)) as *const [u8; 112]).read_unaligned(); } }
	return res;
}

/// `cache_col`.
#[inline]
pub(super) unsafe fn i28613eb775501e71(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ix_on(live, x1);
	res = ld_u16(x0.wrapping_add(8u64 as usize).wrapping_add((2u32.wrapping_mul(x2) as u64) as usize) as *const u8, t0, 1);
	return res;
}

/// `sk_label_slot`.
pub(super) unsafe fn i286f656df1121ce3(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>) -> R<2> {
	let mut x2: u32 = 0;
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = ((x0.wrapping_add(48usize) as *const u64).read_unaligned() as u32).wrapping_sub(1u32);
	let t0 = ia759442367c80db3(l, lid0, live, x1);
	let t1: R<2> = lo(t0);
	let t2 = splat(x2);
	x3 = t1 & t2;
	let mut t3 = live;
	loop {
		let t4 = bits(&t3);
		if t4.count_ones() <= 2 {
			let mut t5 = t4;
			while t5 != 0 {
				let j = t5.trailing_zeros() as usize;
				t5 &= t5 - 1;
				let t6 = words4(x1);
				let mut x1_j: i64 = ((t6[8 + j] as u64) << 32 | t6[j] as u64) as i64;
				let t7 = words2(x3);
				let mut x3_j: u32 = t7[j];
				loop {
					let mut t8: bool = (x0.wrapping_add(18768usize).wrapping_add((x3_j as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != (-1i64);
					if t8 {
						t8 = (x0.wrapping_add(18768usize).wrapping_add((x3_j as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != x1_j;
					}
					if !t8 { break; }
					x3_j = x3_j.wrapping_add(1u32) & x2;
				}
				let mut t9 = words2(x3);
				t9[j] = x3_j as u32;
				x3 = regs2(t9);
			}
			break;
		}
		let t10 = ix_on(t3, x3);
		let t11 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t10, 16);
		let t12 = ne64(t11, splat64((-1i64) as u64));
		let t13 = ix_on(t3, x3);
		let t14 = ld_u64(x0.wrapping_add(18768usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const u8, t13, 16);
		let t15 = ne64(t14, x1);
		let t16 = t12 & t15;
		t3 = t3 & t16;
		if !any(&t3) { break; }
		let t17 = splat(1u32);
		let t18 = x3 + t17;
		let t19 = splat(x2);
		let t20 = t18 & t19;
		x3 = bsl_r(t3, t20, x3);
	}
	res = x3;
	return res;
}

/// `px_insert`.
pub(super) unsafe fn i2889758599c467db(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<4>, x4: R<2>) {
	let mut x5: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9, mut x10] = [Z2; 5];
	let mut live = k;
	if !any(&live) { return; }
	x5 = 0u32;
	let t0 = i74cc5bcae0ac2465(l, lid0, live, x1);
	let t1: R<2> = lo(t0);
	let t2 = x0 + cat_w(t1, Z2);
	x6 = lda_u32(t2, live);
	let mut t3 = live;
	loop {
		let t4 = splat(x5);
		let t5 = clt_r(t4, x6);
		t3 = t3 & t5;
		if !any(&t3) { break; }
		let mut t6 = Z2;
		let t7: R<2>;
		let t8 = bits(&t3);
		if t8.count_ones() <= 2 {
			let t9 = words4(x0);
			let t10 = words2(x1);
			let mut t11 = [0u32; 8];
			let mut t12 = t8;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, t10[j], x5, 0u32);
				t11[j] = t13;
			}
			t7 = regs2(t11);
		} else {
			let t14 = splat(x5);
			t7 = i67c4fd54a45ab1bb(l, lid0, t3, x0, x1, t14, 0u32);
		}
		let t15 = cne_r(t7, x2);
		let t16 = t3 & t15;
		if any(&t16) {
			t6 = t6 | t16;
		}
		let t17: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t3[r], live[r]), t6[r])));
		if any(&t17) {
			let t18: R<2>;
			let t19 = bits(&t17);
			if t19.count_ones() <= 2 {
				let t20 = words4(x0);
				let t21 = words2(x1);
				let mut t22 = [0u32; 8];
				let mut t23 = t19;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t20[8 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8, t21[j], x5, 1u32);
					t22[j] = t24;
				}
				t18 = regs2(t22);
			} else {
				let t25 = splat(x5);
				t18 = i67c4fd54a45ab1bb(l, lid0, t17, x0, x1, t25, 1u32);
			}
			x7 = t18;
			let t26: R<2>;
			let t27 = bits(&t17);
			if t27.count_ones() <= 2 {
				let t28 = words4(x0);
				let t29 = words2(x1);
				let mut t30 = [0u32; 8];
				let mut t31 = t27;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8, t29[j], x5, 2u32);
					t30[j] = t32;
				}
				t26 = regs2(t30);
			} else {
				let t33 = splat(x5);
				t26 = i67c4fd54a45ab1bb(l, lid0, t17, x0, x1, t33, 2u32);
			}
			x8 = t26;
			let t34: R<2>;
			let t35 = bits(&t17);
			if t35.count_ones() <= 2 {
				let t36 = words4(x0);
				let t37 = words2(x1);
				let mut t38 = [0u32; 8];
				let mut t39 = t35;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t36[8 + j] as u64) << 32 | t36[j] as u64) as usize as *const u8, t37[j], x5, 3u32);
					t38[j] = t40;
				}
				t34 = regs2(t38);
			} else {
				let t41 = splat(x5);
				t34 = i67c4fd54a45ab1bb(l, lid0, t17, x0, x1, t41, 3u32);
			}
			let t42: R<2>;
			let t43 = bits(&t17);
			if t43.count_ones() <= 2 {
				let t44 = words4(x3);
				let t45 = words2(x4);
				let t46 = words2(x2);
				let t47 = words2(x7);
				let mut t48 = [0u32; 8];
				let mut t49 = t43;
				while t49 != 0 {
					let j = t49.trailing_zeros() as usize;
					t49 &= t49 - 1;
					let t50 = ib3a03386339d061d(l, lid0, splat(u32::MAX), ((t44[8 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8, t45[j], t46[j], t47[j]);
					t48[j] = t50;
				}
				t42 = regs2(t48);
			} else {
				t42 = i6a4358f724cee2bc(l, lid0, t17, x3, x4, x2, x7);
			}
			let t51 = splat(1u32);
			let t52 = x8 - t51;
			let t53 = t42 & t52;
			let t54 = splat(536870911u32);
			let t55 = t53 & t54;
			let t56 = splat(4u32);
			let t57 = t56 * t55;
			x9 = t34 + t57;
			let t58: R<2> = lo(x9);
			let t59 = x0 + cat_w(t58, Z2);
			let t60 = x4 + t51;
			x10 = ie4fc8ca953bb18c1(l, lid0, t17, t59, t60);
			let t61: R<2>;
			let t62 = bits(&t17);
			if t62.count_ones() <= 2 {
				let t63 = words4(x0);
				let t64 = words2(x1);
				let mut t65 = [0u32; 8];
				let mut t66 = t62;
				while t66 != 0 {
					let j = t66.trailing_zeros() as usize;
					t66 &= t66 - 1;
					let t67 = i69957f11a11cb526(l, lid0, splat(u32::MAX), ((t63[8 + j] as u64) << 32 | t63[j] as u64) as usize as *const u8, t64[j], x5, 4u32);
					t65[j] = t67;
				}
				t61 = regs2(t65);
			} else {
				let t68 = splat(x5);
				t61 = i67c4fd54a45ab1bb(l, lid0, t17, x0, x1, t68, 4u32);
			}
			let t69 = t56 * x4;
			let t70 = t61 + t69;
			let t71: R<2> = lo(t70);
			let t72 = x0 + cat_w(t71, Z2);
			sta_u32(t72, t17, x10);
		}
		let t73 = t3 & live;
		let t74 = x5;
		x5 = x5.wrapping_add(1u32);
	}
}

/// `ukl_atomic_add_at`.
#[inline]
pub(super) unsafe fn i28a8f4943cdca8db(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: R<2>, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i19f6ee631142a583(l, lid0, live, x0, x1b, x1i);
	let t1 = splat(x2);
	res = i1e5b5188ef48fa5e(l, lid0, live, t0, t1);
	return res;
}

/// `layer_get`.
pub(super) unsafe fn i28cd41d04e698da9(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t1, 80);
	ieed7a9f8320a919b(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t3, 80);
	let t5 = tst_r(t4, t4);
	let t6 = live & t5;
	if any(&t6) {
		let t7 = ix_on(t6, t0);
		let t8 = ld_u64(x0b as *const u8, t7, 80);
		let t9 = ix_on(t6, t0);
		let t10 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t9, 80);
		let t11 = x1 - t10;
		let t12: R<4>;
		let t13 = bits(&t6);
		if t13.count_ones() <= 2 {
			let t14 = words4(t8);
			let t15 = words2(t11);
			let t16 = words2(x2);
			let mut t17 = [0u32; 16];
			let mut t18 = t13;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j], t16[j]);
				let t20: u64 = t19 as u64;
				t17[j] = t20 as u32;
				t17[8 + j] = (t20 >> 32) as u32;
			}
			t12 = regs4(t17);
		} else {
			t12 = i1c5ec8f209decd30(l, lid0, t6, t8, t11, x2);
		}
		res = bsl_w(t6, t12, res);
		live = live & !t6;
	}
	if any(&live) {
		let t21 = ix_on(live, t0);
		let t22 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t21, 80);
		let t23 = eq64(t22, splat64(0u64));
		let t24 = live & t23;
		if any(&t24) {
			let t25 = ix_on(t24, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 80);
			let t27: R<4>;
			let t28 = bits(&t24);
			if t28.count_ones() <= 2 {
				let t29 = words4(t26);
				let t30 = words2(x1);
				let t31 = words2(x2);
				let mut t32 = [0u32; 16];
				let mut t33 = t28;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8, t30[j], t31[j]);
					t32[j] = vgetq_lane_u32::<0>(t34[0]);
					t32[8 + j] = vgetq_lane_u32::<0>(t34[2]);
				}
				t27 = regs4(t32);
			} else {
				t27 = iafb2cfadabd7f763(l, lid0, t24, t26, x1, x2);
			}
			res = bsl_w(t24, t27, res);
			live = live & !t24;
		}
		if any(&live) {
			let t35 = ix_on(live, t0);
			let t36 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t35, 80);
			let t37 = splat(2u32);
			let t38 = ceq_r(t36, t37);
			let mut t39 = Z4;
			let t40 = live & t38;
			let t41 = live & !t38;
			if any(&t40) {
				let t42 = ix_on(t40, t0);
				let t43 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t42, 80);
				let t44 = ix_on(t40, t0);
				let t45 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t44, 80);
				let t46 = x1 - t45;
				let t47: R<4>;
				let t48 = bits(&t40);
				if t48.count_ones() <= 2 {
					let t49 = words4(t43);
					let t50 = words2(t46);
					let t51 = words2(x2);
					let mut t52 = [0u32; 16];
					let mut t53 = t48;
					while t53 != 0 {
						let j = t53.trailing_zeros() as usize;
						t53 &= t53 - 1;
						let t54 = ifd4caa56b51b686f(l, lid0, splat(u32::MAX), ((t49[8 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, t50[j], t51[j]);
						let t55: u64 = t54 as u64;
						t52[j] = t55 as u32;
						t52[8 + j] = (t55 >> 32) as u32;
					}
					t47 = regs4(t52);
				} else {
					t47 = i80d994ca27dbd6c7(l, lid0, t40, t43, t46, x2);
				}
				t39 = bsl_w(t40, t47, t39);
			}
			if any(&t41) {
				let t56 = ix_on(t41, t0);
				let t57 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t56, 80);
				let t58 = ix_on(t41, t0);
				let t59 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t58, 80);
				let t60 = x1 - t59;
				let t61: R<4>;
				let t62 = bits(&t41);
				if t62.count_ones() <= 2 {
					let t63 = words4(t57);
					let t64 = words2(t60);
					let t65 = words2(x2);
					let mut t66 = [0u32; 16];
					let mut t67 = t62;
					while t67 != 0 {
						let j = t67.trailing_zeros() as usize;
						t67 &= t67 - 1;
						let t68 = i725d74c5282a2592(l, lid0, splat(u32::MAX), ((t63[8 + j] as u64) << 32 | t63[j] as u64) as usize as *const u8, t64[j], t65[j]);
						let t69: u64 = t68 as u64;
						t66[j] = t69 as u32;
						t66[8 + j] = (t69 >> 32) as u32;
					}
					t61 = regs4(t66);
				} else {
					t61 = i65892bd76409583f(l, lid0, t41, t57, t60, x2);
				}
				t39 = bsl_w(t41, t61, t39);
			}
			res = bsl_w(live, t39, res);
			live = live & !live;
		}
	}
	res
}

/// `consolidate_pscan_items_inner`.
pub(super) unsafe fn i28f9aa2c9fe8f72e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z2;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z2;
		let t2 = cne_r(t0, t1);
		let t3 = live & t2;
		{
			live = live & !t3;
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					ie526d3dee86cc62b(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<2>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = regs2(t9);
					t6 = !t7;
				}
				x10 = t6;
				let t12 = x10 & live;
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z2;
				let t14 = live & x10;
				let t15 = live & !x10;
				if any(&t14) {
					let t16: R<2>;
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
							let t24 = i6757b2bf0b357443(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i6757b2bf0b357443(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = bsl_r(t14, t16, t13);
				}
				{
					t13 = bsl_r(t15, t1, t13);
				}
				let t30 = bits(&live);
				let t31 = words2(t13);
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

/// `delta_net_of`.
pub(super) unsafe fn i28fec99b5698d5c6(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: *const u8 = core::ptr::null();
	let mut x6: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x7, mut x8, mut x9] = [Z2; 3];
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = splat64(2611923443488327891u64);
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x1i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t2, 80);
		let t4 = splat(x4);
		let t5 = clt_r(t4, t3);
		t0 = t0 & t5;
		if !any(&t0) { break; }
		let t6 = splat(x4);
		let t7 = id32b86ce211559fa(l, lid0, t0, x1b, x1i, x2, t6);
		let t8: R<4>;
		let t9 = bits(&t0);
		if t9.count_ones() <= 2 {
			let t10 = words4(x3);
			let t11 = words4(t7);
			let mut t12 = [0u32; 16];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i643aab572f1ef094(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t10[8 + j] as u64) << 32 | t10[j] as u64, (t11[8 + j] as u64) << 32 | t11[j] as u64);
				let t15: u64 = t14;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t8 = regs4(t12);
		} else {
			let t16 = splat64(0u64);
			t8 = icc0936314fd6ce59(l, lid0, t0, t16, 0u32, x3, t7);
		}
		x3 = bsl_w(t0, t8, x3);
		let t17 = t0 & live;
		let t18 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t19 = splat64(0u64);
	let t20 = splat64(24301u64);
	x3 = icc0936314fd6ce59(l, lid0, live, t19, 0u32, x3, t20);
	x5 = i72350347cc867eff(l, lid0, live, a0);
	x6 = (a0.wrapping_add(632usize) as *const u32).read_unaligned();
	let t21: R<2> = lo(x3);
	let t22 = splat(x6);
	x7 = t21 & t22;
	let mut t23 = live;
	loop {
		let t24 = splat(if true { u32::MAX } else { 0 });
		t23 = t23 & t24;
		if !any(&t23) { break; }
		let t25: R<2>;
		let t26 = bits(&t23);
		if t26.count_ones() <= 2 {
			let t27 = words2(x7);
			let mut t28 = [0u32; 8];
			let mut t29 = t26;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = icb00ca30815f117c(l, lid0, splat(u32::MAX), (x5 as *const u8).wrapping_add((t27[j] as usize).wrapping_mul(4)));
				t28[j] = t30;
			}
			t25 = regs2(t28);
		} else {
			let t31: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x7[r])));
			let t32: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x7[r])));
			let t33 = cat_w(t31, t32);
			let t34 = splat64(x5 as usize as u64) + t33;
			let t35 = cat_w(lo(t34), hi(t34));
			t25 = ib6e985dd9d3ad122(l, lid0, t23, t35);
		}
		x8 = t25;
		let t36 = Z2;
		let t37 = ceq_r(x8, t36);
		let t38 = t23 & t37;
		{
			let t39 = splat(0i32 as u32);
			res = bsl_r(t38, t39, res);
			live = live & !t38;
		}
		let t40 = t23 & live;
		if any(&t40) {
			x9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x10 = 0u32;
			let mut t41 = t40;
			loop {
				let t42 = iota(x1i);
				let t43 = ix_on(t41, t42);
				let t44 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t43, 80);
				let t45 = splat(x10);
				let t46 = clt_r(t45, t44);
				let t47 = t46 & x9;
				t41 = t41 & t47;
				if !any(&t41) { break; }
				let t48 = splat(1u32);
				let t49 = x8 - t48;
				let t50: R<4>;
				let t51 = bits(&t41);
				if t51.count_ones() <= 2 {
					let t52 = words2(t49);
					let mut t53 = [0u32; 16];
					let mut t54 = t51;
					while t54 != 0 {
						let j = t54.trailing_zeros() as usize;
						t54 &= t54 - 1;
						let t55 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), a0, t52[j], x10);
						let t56: u64 = t55 as u64;
						t53[j] = t56 as u32;
						t53[8 + j] = (t56 >> 32) as u32;
					}
					t50 = regs4(t53);
				} else {
					let t57 = splat64(a0 as usize as u64);
					let t58 = splat(x10);
					t50 = i1c5ec8f209decd30(l, lid0, t41, t57, t49, t58);
				}
				let t59 = splat(x10);
				let t60 = id32b86ce211559fa(l, lid0, t41, x1b, x1i, x2, t59);
				let t61 = eq64(t50, t60);
				x9 = bsl_r(t41, t61, x9);
				let t62 = t41 & live;
				let t63 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t64 = t40 & x9;
			if any(&t64) {
				let t65: R<2>;
				let t66 = bits(&t64);
				if t66.count_ones() <= 2 {
					let t67 = words2(x7);
					let mut t68 = [0u32; 8];
					let mut t69 = t66;
					while t69 != 0 {
						let j = t69.trailing_zeros() as usize;
						t69 &= t69 - 1;
						let t70 = i324276ec227befc0(l, lid0, splat(u32::MAX), a0, t67[j]);
						t68[j] = t70 as u32;
					}
					t65 = regs2(t68);
				} else {
					let t71 = splat64(a0 as usize as u64);
					t65 = i52b2d9e8950f5c65(l, lid0, t64, t71, x7);
				}
				res = bsl_r(t64, t65, res);
				live = live & !t64;
			}
		}
		let t72 = t23 & live;
		let t73 = splat(1u32);
		let t74 = x7 + t73;
		let t75 = splat(x6);
		x7 = t74 & t75;
		t23 = t23 & live;
	}
	res
}

/// `k0_put`.
pub(super) unsafe fn i291dc1c62342b9aa(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: u32, x2: R<4>, x3: R<4>, x4: R<4>, x5: R<4>, x6: R<4>, x7: R<4>) {
	let mut x8 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8(x0b.wrapping_add(144u64 as usize) as *const u8, t1, 152);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(36u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t3, 152);
	let t5 = splat(4294967295u32);
	let t6 = cne_r(t4, t5);
	let t7 = tst_r(t2, t2);
	let t8 = t7 & t6;
	let t9 = live & t8;
	if any(&t9) {
		let t10: R<2>;
		let t11 = bits(&t9);
		if t11.count_ones() <= 2 {
			let mut t12 = [0u32; 8];
			let mut t13 = t11;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = id282c01f3a4089c4(l, lid0, splat(u32::MAX), x1);
				t12[j] = t14;
			}
			t10 = regs2(t12);
		} else {
			let t15 = id282c01f3a4089c4(l, lid0, t9, x1);
			t10 = splat(t15);
		}
		x8 = t10;
		let t16 = ix_on(t9, t0);
		let t17 = ld_u64(x0b.wrapping_add(72u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t16, 152);
		let t18 = ix_on(t9, t0);
		let t19 = ld_u32(x0b.wrapping_add(36u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t18, 152);
		let t20 = bits(&t9);
		if t20.count_ones() <= 2 {
			let t21 = words4(t17);
			let t22 = words2(t19);
			let t23 = words4(x2);
			let mut t24 = t20;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t21[8 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8, t22[j], 0u32, ((t23[8 + j] as u64) << 32 | t23[j] as u64) as i64);
			}
		} else {
			let t25 = Z2;
			i7c9459bd73b0d288(l, lid0, t9, t17, t19, t25, x2);
		}
		let t26 = ix_on(t9, t0);
		let t27 = ld_u64(x0b.wrapping_add(72u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t26, 152);
		let t28 = ix_on(t9, t0);
		let t29 = ld_u32(x0b.wrapping_add(36u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t28, 152);
		let t30 = bits(&t9);
		if t30.count_ones() <= 2 {
			let t31 = words4(t27);
			let t32 = words2(t29);
			let t33 = words4(x3);
			let mut t34 = t30;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t31[8 + j] as u64) << 32 | t31[j] as u64) as usize as *const u8, t32[j], 1u32, ((t33[8 + j] as u64) << 32 | t33[j] as u64) as i64);
			}
		} else {
			let t35 = splat(1u32);
			i7c9459bd73b0d288(l, lid0, t9, t27, t29, t35, x3);
		}
		let t36 = splat(2u32);
		let t37 = cgt_r(x8, t36);
		let t38 = t37 & t9;
		if any(&t38) {
			let t39 = ix_on(t9, t0);
			let t40 = ld_u64(x0b.wrapping_add(72u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t39, 152);
			let t41 = ix_on(t9, t0);
			let t42 = ld_u32(x0b.wrapping_add(36u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t41, 152);
			let t43 = bits(&t9);
			if t43.count_ones() <= 2 {
				let t44 = words4(t40);
				let t45 = words2(t42);
				let t46 = words4(x4);
				let mut t47 = t43;
				while t47 != 0 {
					let j = t47.trailing_zeros() as usize;
					t47 &= t47 - 1;
					ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t44[8 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8, t45[j], 2u32, ((t46[8 + j] as u64) << 32 | t46[j] as u64) as i64);
				}
			} else {
				i7c9459bd73b0d288(l, lid0, t9, t40, t42, t36, x4);
			}
		}
		let t48 = splat(3u32);
		let t49 = cgt_r(x8, t48);
		let t50 = t49 & t9;
		if any(&t50) {
			let t51 = ix_on(t9, t0);
			let t52 = ld_u64(x0b.wrapping_add(72u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t51, 152);
			let t53 = ix_on(t9, t0);
			let t54 = ld_u32(x0b.wrapping_add(36u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t53, 152);
			let t55 = bits(&t9);
			if t55.count_ones() <= 2 {
				let t56 = words4(t52);
				let t57 = words2(t54);
				let t58 = words4(x5);
				let mut t59 = t55;
				while t59 != 0 {
					let j = t59.trailing_zeros() as usize;
					t59 &= t59 - 1;
					ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t56[8 + j] as u64) << 32 | t56[j] as u64) as usize as *const u8, t57[j], 3u32, ((t58[8 + j] as u64) << 32 | t58[j] as u64) as i64);
				}
			} else {
				i7c9459bd73b0d288(l, lid0, t9, t52, t54, t48, x5);
			}
			let t60 = ix_on(t9, t0);
			let t61 = ld_u64(x0b.wrapping_add(72u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t60, 152);
			let t62 = ix_on(t9, t0);
			let t63 = ld_u32(x0b.wrapping_add(36u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t62, 152);
			let t64 = bits(&t9);
			if t64.count_ones() <= 2 {
				let t65 = words4(t61);
				let t66 = words2(t63);
				let t67 = words4(x6);
				let mut t68 = t64;
				while t68 != 0 {
					let j = t68.trailing_zeros() as usize;
					t68 &= t68 - 1;
					ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t65[8 + j] as u64) << 32 | t65[j] as u64) as usize as *const u8, t66[j], 4u32, ((t67[8 + j] as u64) << 32 | t67[j] as u64) as i64);
				}
			} else {
				let t69 = splat(4u32);
				i7c9459bd73b0d288(l, lid0, t9, t61, t63, t69, x6);
			}
			let t70 = ix_on(t9, t0);
			let t71 = ld_u64(x0b.wrapping_add(72u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t70, 152);
			let t72 = ix_on(t9, t0);
			let t73 = ld_u32(x0b.wrapping_add(36u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t72, 152);
			let t74 = bits(&t9);
			if t74.count_ones() <= 2 {
				let t75 = words4(t71);
				let t76 = words2(t73);
				let t77 = words4(x7);
				let mut t78 = t74;
				while t78 != 0 {
					let j = t78.trailing_zeros() as usize;
					t78 &= t78 - 1;
					ia8276a87e970ddf6(l, lid0, splat(u32::MAX), ((t75[8 + j] as u64) << 32 | t75[j] as u64) as usize as *const u8, t76[j], 5u32, ((t77[8 + j] as u64) << 32 | t77[j] as u64) as i64);
				}
			} else {
				let t79 = splat(5u32);
				i7c9459bd73b0d288(l, lid0, t9, t71, t73, t79, x7);
			}
		}
		let t80 = ix_on(t9, t0);
		let t81 = ld_u64(x0b.wrapping_add(72u64 as usize).wrapping_add((x1 as u64).wrapping_mul(8u64) as usize) as *const u8, t80, 152);
		let t82 = ix_on(t9, t0);
		let t83 = ld_u32(x0b.wrapping_add(36u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t82, 152);
		let t84 = ix_on(t9, t0);
		let t85 = ld_u32(x0b.wrapping_add(148u64 as usize) as *const u8, t84, 152);
		ibb48788fdacf9211(l, lid0, t9, t81, t83, t85);
		let t86 = ix_on(t9, t0);
		let t87 = ld_u32(x0b.wrapping_add(36u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t86, 152);
		let t88 = t87;
		let t89 = splat(1u32);
		let t90 = t87 + t89;
		let t91 = words2(t0);
		stj_u32(t9, t90, |j| (x0b.wrapping_add(36u64 as usize).wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t91[j] as usize * 152));
	}
	let t92 = ix_on(live, t0);
	let t93 = ld_u32(x0b.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *const u8, t92, 152);
	let t94 = t93;
	let t95 = splat(1u32);
	let t96 = t93 + t95;
	let t97 = words2(t0);
	stj_u32(live, t96, |j| (x0b.wrapping_add((x1 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t97[j] as usize * 152));
}

/// `chains_count_inner`.
pub(super) unsafe fn i29a2c8e49bb1fe89(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	x10 = x7.wrapping_add(x6.wrapping_sub(x9).wrapping_mul(8u32));
	let t0 = iota(x10);
	let t1 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = cge_r(t0, t1);
	let t3 = !t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5: R<2>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = regs2(t7);
		} else {
			let t10 = ia64281cdbdba3f28(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = bsl_r(t3, t5, t4);
	}
	{
		live = live & !t4;
	}
	if any(&live) {
		let t11: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x10.wrapping_add(1u32).wrapping_mul(16u32).wrapping_add(2528u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(16u32))));
		let t12 = cat_w(lo(t11), Z2);
		let t13 = i232d6db3e563b71e(l, lid0, live, arg5, 11u32, t12);
		let t14 = !t13;
		let t15 = live & t14;
		{
			live = live & !t15;
		}
		if any(&live) {
			let t16 = i75f67c85c0cc976a(l, lid0, live, arg0, arg2);
			let t17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			ica7b7f0f8fcc510f(l, lid0, live, t16.as_ptr(), t17, x10);
		}
	}
}

/// `ic_runs`.
#[inline]
pub(super) unsafe fn i29b115a976c7bf8e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	let t0 = ie0ed307f4b175115(l, lid0, live, x0, 56u32, 8u32);
	res = x0.wrapping_add((t0 as u64) as usize);
	return res;
}

/// `k0_doc`.
pub(super) unsafe fn i29b600bfa9ac520f(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: *const u8, x3: u32) -> [u8; 168] {
	let mut live = splat(u32::MAX);
	let mut res: [u8; 168] = [0u8; 168];
	let t0: u32 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(1u32))) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t1 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t0);
	let t2: u32 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(2u32))) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t3 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t2);
	let t4: u32 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(3u32))) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t5 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t4);
	let t6: u64 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(4u32))) as u64) as usize) as *const u64).read_unaligned();
	let t7: u64 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(6u32))) as u64) as usize) as *const u64).read_unaligned();
	let t8: u64 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x3).wrapping_add(7u32))) as u64) as usize) as *const u64).read_unaligned();
	let t9 = idbdb701b7e3bab3e(l, lid0, splat(u32::MAX), t1, t6, t3, t7, t8, t5, x2);
	res = (t9.as_ptr() as *const [u8; 168]).read_unaligned();
	return res;
}

/// `wv_ends_here`.
pub(super) unsafe fn i2a08ea803d496044(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	let t1 = iota(x2);
	let t2 = Z2;
	let t3 = i3440cf059c1b5924(l, lid0, live, t0, t1, t2);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x1 as *const u8, t4, 1);
	let t6 = splat64(x0 as usize as u64);
	let t7 = splat(x3);
	let t8 = i72803df6c5acb82f(l, lid0, live, t6, t5, t7);
	let t9 = splat64(x0 as usize as u64);
	let t10 = i57573a10148c7564(l, lid0, live, t9, t8);
	res = i9bf1d2051ef4eca5(l, lid0, live, t10);
	return res;
}

/// `cache_open_open_inner`.
pub(super) unsafe fn i2a3ade7091a7036d(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: u64 = 0;
	let mut x13: bool = false;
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
	let t2 = cge_r(t0, t1);
	let t3 = !t2;
	let mut t4: R<2> = t2;
	if any(&t3) {
		let t5: R<2>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = ia64281cdbdba3f28(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = regs2(t7);
		} else {
			let t10 = ia64281cdbdba3f28(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = bsl_r(t3, t5, t4);
	}
	{
		live = live & !t4;
	}
	if any(&live) {
		x11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = (arg2 as *const u64).read_unaligned();
		let mut t11: bool = (x11.wrapping_add(336usize) as *const u64).read_unaligned() == 0u64;
		if t11 {
			t11 = (x11.wrapping_add(328usize) as *const u64).read_unaligned() == x12;
		}
		x13 = t11;
		(x11.wrapping_add(320usize) as *mut u64).write_unaligned(64u64);
		let t12: u32;
		if x13 {
			t12 = 1u32;
		} else {
			t12 = 0u32;
		}
		(x11.wrapping_add(344usize) as *mut u64).write_unaligned(t12 as u64);
		if !(x13) {
			(x11.wrapping_add(352usize) as *mut u64).write_unaligned(0u64);
			(x11.wrapping_add(360usize) as *mut u64).write_unaligned(0u64);
			(x11.wrapping_add(368usize) as *mut u64).write_unaligned(0u64);
			(x11.wrapping_add(376usize) as *mut u64).write_unaligned(0u64);
			(x11.wrapping_add(328usize) as *mut u64).write_unaligned(0u64);
		}
		(x11.wrapping_add(336usize) as *mut u64).write_unaligned(1u64);
	}
}

/// `fx_rounds_own`.
pub(super) unsafe fn i2a5caffcd67de917(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> u32 {
    let a0: u32 = (x1.wrapping_add(32usize) as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(28usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = i7c39b2c8a27be3d3(l, lid0, live, x0, x1, x2);
	let mut t0: bool = x3 != 4294967295u32;
	if t0 {
		t0 = a0 != 0u32;
	}
	let mut t1: bool = t0;
	if t1 {
		t1 = icc4d9245d95b658a(l, lid0, live, x0, a1.wrapping_mul(8u32).wrapping_add(x3));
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

/// `probe_of_key`.
pub(super) unsafe fn i2a6c0b66dd61ee36(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<4>, x3: R<2>, x4: R<2>) -> [[u8; 200]; 8] {
	let mut x5: u64 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: [[u8; 200]; 8] = [[0u8; 200]; 8];
	x5 = 0u64;
	x6 = 0u32;
	loop {
		let t0 = splat(x6);
		let t1 = clt_r(t0, x4);
		let t2 = t1 & live;
		if !any(&t2) { break; }
		x5 = x5 | (x6 as u64).wrapping_shl((4u32.wrapping_mul(x6) as u64) as u32);
		let t3 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t4 = splat64(x5);
	let t5 = icb6a1a6b7f22f2eb(l, lid0, live, x0, x1, x2, x3, t4, x4);
	for j in 0..8 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *const [u8; 200]).read_unaligned(); } }
	return res;
}

/// `rel_own`.
#[inline]
pub(super) unsafe fn i2a7d88ba22bba310(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = i6480e056465cad7e(l, lid0, live, x0, x1.wrapping_add(40u32), x2, x3);
	return res;
}

/// `sk_page_add`.
pub(super) unsafe fn i2aa2da3c20e2ba1b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: u64) -> R<2> {
	let mut x3 = Z2;
	let mut x4 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i68763132ef77cfc5(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = ix_on(live, x3);
		let t5 = x0.wrapping_add(2384usize) as *const u32;
		let mut t6 = Z2;
		let t7 = words2(t4);
		t6 = ldj_u32(|j| t5.add(t7[j] as usize) as *const u8);
		x4 = cat_w(lo(t6), Z2);
		let t8 = eq64(x4, splat64(0u64));
		let t9 = live & t8;
		{
			let t10 = (x0.wrapping_add(32usize) as *const u64).read_unaligned();
			if any(&t9) { (x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(1u64)); }
		}
		let t11 = splat64(2u64) * x4;
		let t12 = t11 * splat64(x2);
		let t13 = t12 + splat64(x2.wrapping_mul(x2));
		let t14 = splat64((x0.wrapping_add(40usize) as *const u64).read_unaligned()) + t13;
		let t15 = words4(t14);
		let t16 = bits(&live);
		if t16 != 0 { let j = 31 - t16.leading_zeros() as usize; (x0.wrapping_add(40usize) as *mut u64).write_unaligned((t15[8 + j] as u64) << 32 | t15[j] as u64); }
		let t17 = ix_on(live, x3);
		let t18 = x0.wrapping_add(2384usize) as *const u32;
		let mut t19 = Z2;
		let t20 = words2(t17);
		t19 = ldj_u32(|j| t18.add(t20[j] as usize) as *const u8);
		let t21 = splat(x2 as u32);
		let t22 = t19 + t21;
		let t23 = words2(x3);
		stj_u32(live, t22, |j| (x0.wrapping_add(2384usize) as *mut u32).add(t23[j] as usize) as *mut u8);
		let t24 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t24, res);
		live = live & !live;
	}
	res
}

/// `k0_reindex`.
pub(super) unsafe fn i2aab61c1047d938d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x4 = 384u32.wrapping_add((x0.wrapping_add(352usize) as *const u64).read_unaligned() as u32);
	x5 = x2;
	let mut t0 = live;
	loop {
		let t1 = iota(x5);
		let t2 = splat(x1);
		let t3 = clt_r(t1, t2);
		t0 = t0 & t3;
		if !any(&t0) { break; }
		let t4 = Z2;
		let t5: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x5.wrapping_mul(4u32).wrapping_add(x4.wrapping_add(32u32))), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
		let t6 = words2(t5);
		stj_u32(t0, t4, |j| (x0 as *mut u8).add(t6[j] as usize * 1));
		let t7 = t0 & live;
		x5 = x5.wrapping_add(x3);
	}
	i33c4e8cd5e2c45f5(l, lid0, live);
	let t8 = iota(x2);
	let t9 = Z2;
	let t10 = ceq_r(t8, t9);
	let t11 = live & t10;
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
			let t14 = clt_r(x7, t13);
			let t15 = t14 & t11;
			if !any(&t15) { break; }
			let t16 = splat(4u32);
			let t17 = x7 + t16;
			let t18 = ix_on(t11, t17);
			let t19 = ld_u32(x0 as *const u8, t18, 1);
			let t20 = cle_r(t19, t16);
			let t21 = ix_on(t11, x7);
			let t22 = ld_u32(x0 as *const u8, t21, 1);
			let t23 = splat(4294967295u32);
			let t24 = cne_r(t22, t23);
			let t25 = t20 & t24;
			let t26 = t25 & t11;
			if any(&t26) {
				let t27 = bits(&t11);
				let t28 = words2(x7);
				let mut t29 = t27;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					ic5d8ae5b97cc6aea(l, lid0, splat(u32::MAX), x0, t28[j]);
				}
			}
			let t30: R<2>;
			let t31 = bits(&t11);
			let t32 = words2(x7);
			let mut t33 = [0u32; 8];
			let mut t34 = t31;
			while t34 != 0 {
				let j = t34.trailing_zeros() as usize;
				t34 &= t34 - 1;
				let t35 = i691bc2074e04df60(l, lid0, splat(u32::MAX), x0, t32[j]);
				t33[j] = t35;
			}
			t30 = regs2(t33);
			x7 = t30;
		}
	}
	i33c4e8cd5e2c45f5(l, lid0, live);
}


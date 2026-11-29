//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `probe_next`.
#[inline(never)]
pub(super) unsafe fn ic44e0ed7c7fc9fb6(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x1 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = and_r(t0, t1);
		if !(any(&t0)) { break; }
		let mut t2 = [Z; 8];
		let mut t3 = t0;
		loop {
			// Lanes part: each its own rounds.
			let t4 = add64(x0, splat64(104u64));
			let t5 = lda_u32(t4, t3);
			let t6 = add64(x0, splat64(108u64));
			let t7 = lda_u32(t6, t3);
			let t8 = clt_r(t5, t7);
			t3 = and_r(t3, t8);
			if !(any(&t3)) { break; }
			let mut t9 = [Z; 8];
			let t10 = add64(x0, splat64(96u64));
			let t11 = lda_u32(t10, t3);
			let t12 = splat(1u32);
			let t13 = ceq_r(t11, t12);
			let mut t14 = [Z; 8];
			let t15 = and_r(t3, t13);
			let t16 = bic_r(t3, t13);
			if any(&t15) {
				let t17 = add64(x0, splat64(8u64));
				let t18 = lda_u64(t17, t15);
				let t19 = add64(x0, splat64(100u64));
				let t20 = lda_u32(t19, t15);
				let t21 = add64(x0, splat64(104u64));
				let t22 = lda_u32(t21, t15);
				let t23: [uint32x4_t; 8];
				let t24 = bits(&t15);
				if t24.count_ones() <= 2 {
					let t25 = words16(t18);
					let t26 = words8(t20);
					let t27 = words8(t22);
					let mut t28 = [0u32; 32];
					let mut t29 = t24;
					while t29 != 0 {
						let j = t29.trailing_zeros() as usize;
						t29 &= t29 - 1;
						let t30 = splat64((((((t25[32 + j] as u64) << 32 | t25[j] as u64) as usize as *const u8)) as usize as u64));
						let t31 = splat(t26[j]);
						let t32 = splat(t27[j]);
						let t33 = ide8276048e29f591(l, lid0, splat(u32::MAX), t30, 0u64, t31, t32);
						t28[j] = vgetq_lane_u32::<0>(t33[0]);
					}
					t23 = regs8(t28);
				} else {
					t23 = ide8276048e29f591(l, lid0, t15, t18, 0u64, t20, t22);
				}
				t14 = bsl_r(t15, t23, t14);
			}
			{
				let t34 = add64(x0, splat64(104u64));
				let t35 = lda_u32(t34, t16);
				t14 = bsl_r(t16, t35, t14);
			}
			x1 = t14;
			let t36 = add64(x0, splat64(104u64));
			let t37 = lda_u32(t36, t3);
			let t38 = t37;
			let t39 = add_r(t37, t12);
			sta_u32(t36, t3, t39);
			let t40 = add64(x0, splat64(8u64));
			let t41 = add64(t40, splat64(32u64));
			let t42 = lda_u32(t41, t3);
			let t43 = clt_r(x1, t42);
			let t44 = add64(x0, splat64(8u64));
			let t45 = add64(t44, splat64(36u64));
			let t46 = lda_u32(t45, t3);
			let t47 = cge_r(x1, t46);
			let t48 = orr_r(t43, t47);
			let t49 = and_r(t3, t48);
			if any(&t49) {
				t9 = orr_r(t9, t49);
			}
			let t50: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t3[r], live[r]), t9[r]));
			if any(&t50) {
				let t51 = add64(x0, splat64(8u64));
				let t52 = add64(x0, splat64(92u64));
				let t53 = lda_u32(t52, t50);
				let t54 = i6e62020662508cc3(l, lid0, t50, t51, x1, t53);
				let t55 = add64(x0, splat64(72u64));
				let t56 = lda_u64(t55, t50);
				let t57 = ne64(t54, t56);
				let t58 = and_r(t50, t57);
				if any(&t58) {
					let t59 = add64(x0, splat64(96u64));
					let t60 = lda_u32(t59, t58);
					let t61 = [Z; 8];
					let t62 = ceq_r(t60, t61);
					let t63 = and_r(t58, t62);
					{
						let t64 = add64(x0, splat64(108u64));
						let t65 = lda_u32(t64, t63);
						let t66 = add64(x0, splat64(104u64));
						sta_u32(t66, t63, t65);
					}
					t9 = orr_r(t9, t58);
				}
				let t67: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t50[r], live[r]), t9[r]));
				if any(&t67) {
					let t68 = addrs_w(x0, t67);
					let t69 = ldj_u64(|j| (t68[j] as *const u8) as *const u8);
					let t70 = add64(x0, splat64(80u64));
					let t71: [usize; 32] = core::array::from_fn(|j| t68[j].wrapping_add((80u64) as u64 as usize));
					let t72 = ldj_u32(|j| (t71[j] as *const u8) as *const u8);
					let t73 = add64(x0, splat64(84u64));
					let t74: [usize; 32] = core::array::from_fn(|j| t68[j].wrapping_add((84u64) as u64 as usize));
					let t75 = ldj_u32(|j| (t74[j] as *const u8) as *const u8);
					let t76 = add64(x0, splat64(8u64));
					let t77: [usize; 32] = core::array::from_fn(|j| t68[j].wrapping_add((8u64) as u64 as usize));
					let t78 = ide3e27d6531772d8(l, lid0, t67, t69, t72, t75, t76, x1);
					let t79 = and_r(t67, t78);
					{
						res = bsl_r(t79, x1, res);
						live = bic_r(live, t79);
					}
				}
			}
			t3 = and_r(t3, live);
		}
		let t80: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t2[r]));
		if any(&t80) {
			let t81 = add64(x0, splat64(88u64));
			let t82 = lda_u32(t81, t80);
			let t83 = splat(4294967295u32);
			let t84 = ceq_r(t82, t83);
			let t85 = and_r(t80, t84);
			{
				res = bsl_r(t85, t83, res);
				live = bic_r(live, t85);
			}
			let t86: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t80[r], live[r]), t2[r]));
			if any(&t86) {
				let t87 = add64(x0, splat64(88u64));
				let t88 = lda_u32(t87, t86);
				i5f86e78053bcceea(l, lid0, t86, x0, t88);
			}
		}
		let t89 = and_r(t0, live);
		t0 = and_r(t0, live);
	}
	res
}

/// `room_add`.
#[inline(never)]
pub(super) unsafe fn ic4802c20716ddabc(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: &mut [[uint32x4_t; 16]; 8]) {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [[Z; 8]; 2];
	let mut live = k;
	if !any(&live) { return; }
	x3 = i09729d12633900ed(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = and_r(live, t1);
	{
		live = bic_r(live, t2);
	}
	if any(&live) {
		x4 = 0u32;
		let t3 = splat(24u32);
		let t4 = add_r(x3, t3);
		let t5: [uint32x4_t; 8] = lo(t4);
		let t6 = add64(x0, cat_w(t5, [Z; 8]));
		x5 = lda_u32(t6, live);
		let mut t7 = live;
		loop {
			// Lanes part: each its own rounds.
			let t8 = splat(x4);
			let t9 = clt_r(t8, x5);
			let t10 = splat(if ((x4) < (8u32)) { u32::MAX } else { 0 });
			let t11 = and_r(t9, t10);
			t7 = and_r(t7, t11);
			if !(any(&t7)) { break; }
			let t12 = ((((x4) as u64)).wrapping_mul(8u64)) as usize / 8;
			let t13 = splat(32u32);
			let t14 = add_r(x3, t13);
			let t15 = splat((4u32).wrapping_mul(x4));
			let t16 = add_r(t14, t15);
			let t17: [uint32x4_t; 8] = lo(t16);
			let t18 = add64(x0, cat_w(t17, [Z; 8]));
			let t19 = lda_u32(t18, t7);
			let t20: [uint32x4_t; 8] = lo(t19);
			let t21 = add64((*x2)[t12], cat_w(t20, [Z; 8]));
			(*x2)[t12] = bsl_w(t7, t21, (*x2)[t12]);
			let t22 = and_r(t7, live);
			let t23 = x4;
			x4 = (x4).wrapping_add(1u32);
		}
	}
}

/// `syms_n`.
#[inline(always)]
pub(super) unsafe fn ic4ba0ba44d1f314f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(328u64));
	let t1 = lda_u64(t0, live);
	res = lo(t1);
	return res;
}

/// `kill_rank`.
#[inline(never)]
pub(super) unsafe fn ic4bbcff312f5ae85(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x4, mut x5, mut x6] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = splat(!(63u32));
	x3 = and_r(x2, t0);
	let t1 = splat(64u32);
	let t2 = add_r(x3, t1);
	let t3 = clt_r(t2, x1);
	let mut t4 = [Z; 8];
	let t5 = and_r(live, t3);
	let t6 = bic_r(live, t3);
	{
		let t7 = add_r(x3, t1);
		t4 = bsl_r(t5, t7, t4);
	}
	{
		t4 = bsl_r(t6, x1, t4);
	}
	x4 = t4;
	x5 = x3;
	x6 = x3;
	let mut t8 = live;
	loop {
		// Lanes part: each its own rounds.
		let t9 = clt_r(x6, x4);
		t8 = and_r(t8, t9);
		if !(any(&t8)) { break; }
		let t10 = cne_r(x6, x2);
		let t11 = and_r(t8, t10);
		let mut t12: [uint32x4_t; 8] = t10;
		if any(&t11) {
			let t13 = i6ea70dedc8a0a76c(l, lid0, t11, x0b, x0i, x6, x2);
			t12 = bsl_r(t11, t13, t12);
		}
		let mut t14 = [Z; 8];
		let t15 = and_r(t8, t12);
		let t16 = bic_r(t8, t12);
		{
			let t17 = splat(1u32);
			t14 = bsl_r(t15, t17, t14);
		}
		{
			let t18 = [Z; 8];
			t14 = bsl_r(t16, t18, t14);
		}
		let t19 = add_r(x5, t14);
		x5 = bsl_r(t8, t19, x5);
		let t20 = and_r(t8, live);
		let t21 = splat(1u32);
		let t22 = add_r(x6, t21);
		let t23 = x6;
		x6 = t22;
	}
	res = x5;
	return res;
}

/// `semi_change_semi_items_inner`.
#[inline(never)]
pub(super) unsafe fn ic50d38b16394025d(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t0 = iota(gid0);
		let t1 = [Z; 8];
		let t2 = cne_r(t0, t1);
		let t3 = and_r(live, t2);
		{
			live = bic_r(live, t3);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t4: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
				if t4 {
					let t5 = i1cf5822ae9a62d6d(l, lid0, live, x9);
					t4 = !(t5);
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					t6 = i208a905d179fe71c(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

/// `semi_group`.
#[inline(never)]
pub(super) unsafe fn ic5231f0034938e07(l: &Launch, lid0: u32, arg0: *const u8, arg2: *const u8, x2: bool, x3: [uint32x4_t; 16], x4: [uint32x4_t; 16], x5: [uint32x4_t; 16], x6: u32, x7: u32, arg8: *const u8, arg8_x9: *const u8) {
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: bool = false;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x19: u32 = 0;
	let mut x22: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let [mut x13, mut x17, mut x18, mut x20, mut x21, mut x23, mut x24, mut x25, mut x27, mut x30, mut x31, mut x32, mut x35, mut x36, mut x37, mut x43, mut x44, mut x45, mut x38_0, mut x39_0, mut x46_0, mut x47_0, mut x48_0, mut x38_4, mut x39_4, mut x46_4, mut x47_4, mut x48_4] = [[Z; 8]; 28];
	let [mut x26, mut x42] = [[Z; 16]; 2];
	let mut live = splat(u32::MAX);
	let t0 = ib9306cf2fa62a21e(l, lid0, splat(u32::MAX), arg2);
	let t1 = i0572970afe3f5df6(l, lid0, splat(u32::MAX), arg2);
	let mut t2: bool = (((t0.as_ptr().wrapping_add(4u64 as usize) as *const u32).read_unaligned()) != (4294967295u32));
	if t2 {
		let mut t3: bool = !(x2);
		if !t3 {
			t3 = (((t1.as_ptr().wrapping_add(4u64 as usize) as *const u32).read_unaligned()) != (4294967295u32));
		}
		t2 = t3;
	}
	x12 = t2;
	let t4 = ne64(x5, splat64(0u64));
	let t5 = splat(if (((t1.as_ptr().wrapping_add(4u64 as usize) as *const u32).read_unaligned()) != (4294967295u32)) { u32::MAX } else { 0 });
	x13 = and_r(t4, t5);
	let t6 = i3a27f8f2f7e794a1(l, lid0, arg0, t0.as_ptr());
	let t7 = i3a27f8f2f7e794a1(l, lid0, arg0, t1.as_ptr());
	let t8: u32;
	if x12 {
		let t9 = iota(0u32);
		let t10 = ld_u32(((t6.as_ptr() as *const u8)).wrapping_add((16u64) as usize) as *const u8, t9, 24);
		let t11 = words8(t10);
		t8 = { let j = 0usize; t11[j] };
	} else {
		t8 = 0u32;
	}
	x16 = t8;
	let mut t12 = splat(if x2 { u32::MAX } else { 0 });
	if (x2) {
		let mut t13 = splat(if x12 { u32::MAX } else { 0 });
		if (x12) {
			let t14 = iota(0u32);
			let t15 = ld_u8(((t6.as_ptr() as *const u8)).wrapping_add((20u64) as usize) as *const u8, t14, 24);
			t13 = core::array::from_fn(|r| vceqzq_u32(t15[r]));
		}
		t12 = orr_r(x13, t13);
	}
	let mut t16 = [Z; 8];
	let t17 = mvn_r(t12);
	if any(&t12) {
		let t18 = iota(0u32);
		let t19 = ix_on(t12, t18);
		let t20 = ld_u32(((t7.as_ptr() as *const u8)).wrapping_add((16u64) as usize) as *const u8, t19, 24);
		t16 = bsl_r(t12, t20, t16);
	}
	{
		let t21 = [Z; 8];
		t16 = bsl_r(t17, t21, t16);
	}
	x17 = t16;
	let mut t22: bool = x12;
	if t22 {
		t22 = x2;
	}
	let mut t23 = splat(if t22 { u32::MAX } else { 0 });
	if (t22) {
		let t24 = iota(0u32);
		let t25 = ld_u8(((t6.as_ptr() as *const u8)).wrapping_add((20u64) as usize) as *const u8, t24, 24);
		t23 = core::array::from_fn(|r| vceqzq_u32(t25[r]));
	}
	x18 = t23;
	x19 = (((arg2.wrapping_add(52u64 as usize) as *const i32).read_unaligned()) as u32);
	let t26 = [Z; 8];
	x20 = t26;
	x21 = t26;
	x22 = x6;
	loop {
		// Full rounds: every lane goes on.
		let t27 = iota(x22);
		let t28 = splat(x16);
		let t29 = clt_r(t27, t28);
		if !all(&t29) { break; }
		x24 = i978453dceee00dc1(l, lid0, splat(u32::MAX), arg0, (t6.as_ptr() as *const u8), 0u32, t27);
		let t30 = splat(4294967295u32);
		let t31 = cne_r(x24, t30);
		let mut t32: [uint32x4_t; 8] = t31;
		if any(&t31) {
			let t33 = i5cef216d0f942055(l, lid0, t31, arg0, arg2, x2, x24, &mut x23);
			let t34 = splat(((0i32) as u32));
			let t35 = cne_r(t33, t34);
			t32 = bsl_r(t31, t35, t32);
		}
		let mut t36 = [Z; 8];
		let t37 = mvn_r(t32);
		{
			let t38 = splat(1u32);
			t36 = bsl_r(t32, t38, t36);
		}
		{
			t36 = bsl_r(t37, t26, t36);
		}
		x20 = add_r(x20, t36);
		x22 = x22.wrapping_add(x7);
	}
	let mut t39 = live;
	loop {
		// Lanes part: each its own rounds.
		let t40 = iota(x22);
		let t41 = splat(x16);
		let t42 = clt_r(t40, t41);
		t39 = and_r(t39, t42);
		if !(any(&t39)) { break; }
		x24 = i978453dceee00dc1(l, lid0, t39, arg0, (t6.as_ptr() as *const u8), 0u32, t40);
		let t43 = splat(4294967295u32);
		let t44 = cne_r(x24, t43);
		let t45 = and_r(t39, t44);
		let mut t46: [uint32x4_t; 8] = t44;
		if any(&t45) {
			let t47 = i5cef216d0f942055(l, lid0, t45, arg0, arg2, x2, x24, &mut x23);
			let t48 = splat(((0i32) as u32));
			let t49 = cne_r(t47, t48);
			t46 = bsl_r(t45, t49, t46);
		}
		let mut t50 = [Z; 8];
		let t51 = and_r(t39, t46);
		let t52 = bic_r(t39, t46);
		{
			let t53 = splat(1u32);
			t50 = bsl_r(t51, t53, t50);
		}
		{
			t50 = bsl_r(t52, t26, t50);
		}
		let t54 = add_r(x20, t50);
		x20 = bsl_r(t39, t54, x20);
		let t55 = and_r(t39, live);
		x22 = x22.wrapping_add(x7);
	}
	let t56 = iota(x6);
	x25 = t56;
	let mut t57 = live;
	loop {
		// Lanes part: each its own rounds.
		let t58 = clt_r(x25, x17);
		t57 = and_r(t57, t58);
		if !(any(&t57)) { break; }
		let mut t59 = [Z; 8];
		let t60 = (t7.as_ptr() as *const u8);
		let t61 = t1.as_ptr();
		let t62 = (arg2.wrapping_add(44u64 as usize) as *const u32).read_unaligned();
		x27 = i1c01ab36a75d9f60(l, lid0, t57, arg0, t60, 0u32, t61, t62, x25, &mut x26);
		let t63 = splat(((0i32) as u32));
		let t64 = ceq_r(x27, t63);
		let t65 = and_r(t57, t64);
		if any(&t65) {
			t59 = orr_r(t59, t65);
		}
		let t66: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t57[r], live[r]), t59[r]));
		if any(&t66) {
			let mut t67 = [Z; 8];
			let t68 = and_r(t66, x13);
			let t69 = bic_r(t66, x13);
			{
				let t70 = splat(1u32);
				t67 = bsl_r(t68, t70, t67);
			}
			{
				t67 = bsl_r(t69, t26, t67);
			}
			let t71 = add_r(x21, t67);
			x21 = bsl_r(t66, t71, x21);
			let t72 = and_r(x18, t66);
			if any(&t72) {
				let t73 = splat64(0u64);
				let t74 = i5e0c39c31cbe6b19(l, lid0, t66, arg0, t0.as_ptr(), (arg2.wrapping_add(40u64 as usize) as *const u32).read_unaligned(), (arg2.wrapping_add(32u64 as usize) as *const u32).read_unaligned(), x26, t63, ((0u64) as u64 as usize as *const u8), t26, t73, t26, x19);
				let t75 = add_r(x20, t74);
				x20 = bsl_r(t66, t75, x20);
			}
		}
		let t76 = and_r(t57, live);
		let t77 = splat(x7);
		let t78 = add_r(x25, t77);
		x25 = bsl_r(t76, t78, x25);
	}
	let t79 = i7f7a5196cb109211(l, lid0, splat(u32::MAX), x20, x6, x7, arg8);
	x20 = splat(t79);
	let t80 = i7f7a5196cb109211(l, lid0, splat(u32::MAX), x21, x6, x7, arg8);
	x21 = splat(t80);
	if (((x6) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x6) as u64) || ((0u32) as u64) > ((x6) as u64 + 31))) {
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t81 = ceq_r(t56, t26);
		let t82 = and_r(live, t81);
		{
			let t83: [uint32x4_t; 8];
			if x12 {
				t83 = i453bbed9668886f2(l, lid0, t82, x3, x20);
			} else {
				t83 = splat(4294967295u32);
			}
			let t84 = bits(&t82);
			if t84 != 0 {
			    let j = 31 - t84.leading_zeros() as usize;
			    (arg8_x9.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t83)[j]);
			}
			let mut t85 = [Z; 8];
			let t86 = and_r(t82, x13);
			let t87 = bic_r(t82, x13);
			if any(&t86) {
				let t88 = i453bbed9668886f2(l, lid0, t86, x5, x21);
				t85 = bsl_r(t86, t88, t85);
			}
			{
				let t89 = splat(4294967295u32);
				t85 = bsl_r(t87, t89, t85);
			}
			let t90 = bits(&t82);
			if t90 != 0 {
			    let j = 31 - t90.leading_zeros() as usize;
			    (arg8_x9.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t85)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x28 = (arg8_x9.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x29 = (arg8_x9.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	x30 = t26;
	x31 = t26;
	x32 = t26;
	x33 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x33) < (x16))) { break; }
		x34 = x6.wrapping_add(x33);
		let t91 = splat(4294967295u32);
		x35 = t91;
		let t92 = iota(x34);
		let t93 = splat(x16);
		let t94 = clt_r(t92, t93);
		let mut t95 = [Z; 8];
		let t96 = mvn_r(t94);
		if any(&t94) {
			let t97: [uint32x4_t; 8];
			let t98 = bits(&t94);
			if t98.count_ones() <= 2 {
				let mut t99 = [0u32; 32];
				let mut t100 = t98;
				while t100 != 0 {
					let j = t100.trailing_zeros() as usize;
					t100 &= t100 - 1;
					let t101: *const u8 = ((t6.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24));
					let t102 = splat((x34).wrapping_add(j as u32));
					let t103 = i38eed6c52917b556(l, lid0, splat(u32::MAX), arg0, t101, t102);
					t99[j] = vgetq_lane_u32::<0>(t103[0]);
				}
				t97 = regs8(t99);
			} else {
				t97 = i978453dceee00dc1(l, lid0, t94, arg0, (t6.as_ptr() as *const u8), 0u32, t92);
			}
			t95 = bsl_r(t94, t97, t95);
		}
		{
			t95 = bsl_r(t96, t91, t95);
		}
		x36 = t95;
		let t104 = cne_r(x36, t91);
		let mut t105 = [Z; 8];
		let t106 = mvn_r(t104);
		if any(&t104) {
			let t107 = i5cef216d0f942055(l, lid0, t104, arg0, arg2, x2, x36, &mut x35);
			t105 = bsl_r(t104, t107, t105);
		}
		{
			let t108 = splat(((0i32) as u32));
			t105 = bsl_r(t106, t108, t105);
		}
		x37 = t105;
		let t109 = splat(((0i32) as u32));
		let t110 = cne_r(x37, t109);
		let mut t111 = [Z; 8];
		let t112 = mvn_r(t110);
		{
			let t113 = splat(1u32);
			t111 = bsl_r(t110, t113, t111);
		}
		{
			t111 = bsl_r(t112, t26, t111);
		}
		let t114 = i43b6a1ad53b56a4d(l, lid0, splat(u32::MAX), t111, x6, x7, arg8);
		let t115 = iota(0u32);
		x38_0 = ld_u32((t114.as_ptr() as *const u8) as *const u8, t115, 8);
		x38_4 = ld_u32((t114.as_ptr() as *const u8).wrapping_add(4) as *const u8, t115, 8);
		let t116 = cne_r(x37, t109);
		let t117 = splat(x19);
		let t118 = ceq_r(x37, t117);
		let t119 = and_r(t116, t118);
		let mut t120 = [Z; 8];
		let t121 = mvn_r(t119);
		{
			let t122 = splat(1u32);
			t120 = bsl_r(t119, t122, t120);
		}
		{
			t120 = bsl_r(t121, t26, t120);
		}
		let t123 = i43b6a1ad53b56a4d(l, lid0, splat(u32::MAX), t120, x6, x7, arg8);
		x39_0 = ld_u32((t123.as_ptr() as *const u8) as *const u8, t115, 8);
		x39_4 = ld_u32((t123.as_ptr() as *const u8).wrapping_add(4) as *const u8, t115, 8);
		let t124 = cne_r(x37, t109);
		let t125 = splat(if ((x28) != (4294967295u32)) { u32::MAX } else { 0 });
		let t126 = and_r(t124, t125);
		if any(&t126) {
			x40 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x40) < ((arg2.wrapping_add(32u64 as usize) as *const u32).read_unaligned()))) { break; }
				let t127 = splat(x28);
				let t128 = add_r(t127, x30);
				let t129 = add_r(t128, x38_0);
				let t130 = splat64(((arg0) as usize as u64));
				let t131 = splat(x40);
				let t132 = i8fcf44acd6d1542d(l, lid0, t126, t130, x35, x36, t131);
				i7849c5cca2f2af3c(l, lid0, t126, x3, t129, x40, t132);
				let t133 = x40;
				x40 = (x40).wrapping_add(1u32);
			}
			let t134 = splat(x28);
			let t135 = add_r(t134, x30);
			let t136 = add_r(t135, x38_0);
			i8354c0011105e940(l, lid0, t126, x3, t136, x37);
		}
		let t137 = cne_r(x37, t109);
		let t138 = splat(x19);
		let t139 = ceq_r(x37, t138);
		let t140 = and_r(t137, t139);
		if any(&t140) {
			let t141 = add_r(x31, x39_0);
			let t142 = splat64(((arg0) as usize as u64));
			let t143 = splat((arg2.wrapping_add(40u64 as usize) as *const u32).read_unaligned());
			let t144 = i8fcf44acd6d1542d(l, lid0, t140, t142, x35, x36, t143);
			i570362f56da570fd(l, lid0, t140, x4, t141, t144);
		}
		x30 = add_r(x30, x38_4);
		x31 = add_r(x31, x39_4);
		x33 = (x33).wrapping_add(x7);
	}
	x41 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t145 = splat(x41);
		let t146 = clt_r(t145, x17);
		if !(any(&t146)) { break; }
		x42 = splat64(((0i64) as u64));
		let t147 = iota(x6.wrapping_add(x41));
		let t148 = splat(u32::MAX);
		let t149 = (t7.as_ptr() as *const u8);
		let t150 = t1.as_ptr();
		let t151 = (arg2.wrapping_add(44u64 as usize) as *const u32).read_unaligned();
		x43 = i1c01ab36a75d9f60(l, lid0, t148, arg0, t149, 0u32, t150, t151, t147, &mut x42);
		let t152 = splat(((1i32) as u32));
		let t153 = ceq_r(x43, t152);
		let t154: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t153[r]));
		let t155 = splat(if (((arg2.wrapping_add(48u64 as usize) as *const u32).read_unaligned()) != (0u32)) { 1 } else { 0 });
		let t156 = cne_r(t154, t155);
		let mut t157 = [Z; 8];
		let t158 = mvn_r(t156);
		{
			t157 = bsl_r(t156, t152, t157);
		}
		{
			let t159 = splat(((-1i32) as u32));
			t157 = bsl_r(t158, t159, t157);
		}
		x44 = t157;
		let t160 = splat(((0i32) as u32));
		let t161 = cne_r(x43, t160);
		let t162 = and_r(x18, t161);
		let mut t163 = [Z; 8];
		let t164 = mvn_r(t162);
		if any(&t162) {
			let t165 = splat64(0u64);
			let t166 = i787af585f82d2054(l, lid0, t162, arg0, t0.as_ptr(), (arg2.wrapping_add(40u64 as usize) as *const u32).read_unaligned(), (arg2.wrapping_add(32u64 as usize) as *const u32).read_unaligned(), x42, x44, ((0u64) as u64 as usize as *const u8), t26, t165, t26, x19);
			t163 = bsl_r(t162, t166, t163);
		}
		{
			t163 = bsl_r(t164, t26, t163);
		}
		x45 = t163;
		let t167 = cne_r(x43, t160);
		let t168 = and_r(x13, t167);
		let mut t169 = [Z; 8];
		let t170 = mvn_r(t168);
		{
			let t171 = splat(1u32);
			t169 = bsl_r(t168, t171, t169);
		}
		{
			t169 = bsl_r(t170, t26, t169);
		}
		let t172 = i43b6a1ad53b56a4d(l, lid0, splat(u32::MAX), t169, x6, x7, arg8);
		let t173 = iota(0u32);
		x46_0 = ld_u32((t172.as_ptr() as *const u8) as *const u8, t173, 8);
		x46_4 = ld_u32((t172.as_ptr() as *const u8).wrapping_add(4) as *const u8, t173, 8);
		let t174 = i43b6a1ad53b56a4d(l, lid0, splat(u32::MAX), x45, x6, x7, arg8);
		x47_0 = ld_u32((t174.as_ptr() as *const u8) as *const u8, t173, 8);
		x47_4 = ld_u32((t174.as_ptr() as *const u8).wrapping_add(4) as *const u8, t173, 8);
		let t175 = splat(x19);
		let t176 = ceq_r(x44, t175);
		let mut t177 = [Z; 8];
		let t178 = mvn_r(t176);
		{
			t177 = bsl_r(t176, x45, t177);
		}
		{
			t177 = bsl_r(t178, t26, t177);
		}
		let t179 = i43b6a1ad53b56a4d(l, lid0, splat(u32::MAX), t177, x6, x7, arg8);
		x48_0 = ld_u32((t179.as_ptr() as *const u8) as *const u8, t173, 8);
		x48_4 = ld_u32((t179.as_ptr() as *const u8).wrapping_add(4) as *const u8, t173, 8);
		let t180 = cne_r(x43, t160);
		let t181 = and_r(x13, t180);
		let t182 = splat(if ((x29) != (4294967295u32)) { u32::MAX } else { 0 });
		let t183 = and_r(t181, t182);
		{
			let t184 = splat(x29);
			let t185 = add_r(t184, x32);
			let t186 = add_r(t185, x46_0);
			i7849c5cca2f2af3c(l, lid0, t183, x5, t186, 0u32, x42);
			let t187 = splat(x29);
			let t188 = add_r(t187, x32);
			let t189 = add_r(t188, x46_0);
			i8354c0011105e940(l, lid0, t183, x5, t189, x43);
		}
		let t190 = cne_r(x45, t26);
		if any(&t190) {
			let t191: *const u8;
			if ((x28) != (4294967295u32)) {
				let t192 = (bits(&t190).trailing_zeros() as usize).min(31);
				let t193 = words16(x3);
				t191 = { let j = t192; (((t193[32 + j] as u64) << 32 | t193[j] as u64) as usize as *const u8) };
			} else {
				t191 = ((0u64) as u64 as usize as *const u8);
			}
			let t194 = splat(x28);
			let t195 = add_r(t194, x30);
			let t196 = add_r(t195, x47_0);
			let t197 = add_r(x31, x48_0);
			let t198 = i787af585f82d2054(l, lid0, t190, arg0, t0.as_ptr(), (arg2.wrapping_add(40u64 as usize) as *const u32).read_unaligned(), (arg2.wrapping_add(32u64 as usize) as *const u32).read_unaligned(), x42, x44, t191, t196, x4, t197, x19);
		}
		x32 = add_r(x32, x46_4);
		x30 = add_r(x30, x47_4);
		x31 = add_r(x31, x48_4);
		x41 = (x41).wrapping_add(x7);
	}
	ib94e29d335e87dd6(l, lid0, splat(u32::MAX));
	if (((x6) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x6) as u64) || ((0u32) as u64) > ((x6) as u64 + 31))) {
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t199 = ceq_r(t56, t26);
		let t200 = and_r(live, t199);
		{
			let t201 = icfad14f70f956f27(l, lid0, t200, x4, x31);
		}
	}
}

/// `ukl_min`.
#[inline(never)]
pub(super) unsafe fn ic66877c3eb8a5d9c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = clt_r(x0, x1);
	let mut t1 = [Z; 8];
	let t2 = and_r(live, t0);
	let t3 = bic_r(live, t0);
	{
		t1 = bsl_r(t2, x0, t1);
	}
	{
		t1 = bsl_r(t3, x1, t1);
	}
	res = t1;
	return res;
}

/// `k0_pass_keep_items_n`.
#[inline(always)]
pub(super) unsafe fn ic69c9fefbe79b9ed(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `docs_of_docs_of_items_inner`.
#[inline(never)]
pub(super) unsafe fn ic71a6ad05dffdff7(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t0 = iota(gid0);
		let t1 = [Z; 8];
		let t2 = cne_r(t0, t1);
		let t3 = and_r(live, t2);
		{
			live = bic_r(live, t3);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t4: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
				if t4 {
					let t5 = i1cf5822ae9a62d6d(l, lid0, live, x9);
					t4 = !(t5);
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					t6 = i2b9d5f1deefa73b9(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

/// `consolidate_xpasses_items_inner`.
#[inline(never)]
pub(super) unsafe fn ic76de6bcb06f8957(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t0 = iota(gid0);
		let t1 = [Z; 8];
		let t2 = cne_r(t0, t1);
		let t3 = and_r(live, t2);
		{
			live = bic_r(live, t3);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t4: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
				if t4 {
					let t5 = i1cf5822ae9a62d6d(l, lid0, live, x9);
					t4 = !(t5);
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t11 = ie8e2209fe7d4f21e(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

/// `layer_part`.
#[inline(never)]
pub(super) unsafe fn ic77ca99ea6de7a9e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let [mut x2, mut x3, mut x4, mut x5] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t1, 4160);
	x2 = i37fe9192d745a96a(l, lid0, live, t2);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t3, 4160);
	x3 = ic9090804ad4f297b(l, lid0, live, t4);
	x4 = x3;
	let mut t5 = live;
	loop {
		// Lanes part: each its own rounds.
		let t6 = clt_r(x2, x3);
		t5 = and_r(t5, t6);
		if !(any(&t5)) { break; }
		let t7 = add_r(x2, x3);
		x5 = core::array::from_fn(|r| vshlq_u32(t7[r], vdupq_n_s32(-1)));
		let t8 = ix_on(t5, t0);
		let t9 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t8, 4160);
		let t10 = [Z; 8];
		let t11 = i29bf871469ed5a6c(l, lid0, t5, t9, x5, t10);
		let t12 = lt64s(t11, x1);
		let t13 = and_r(t5, t12);
		{
			let t14 = splat(1u32);
			let t15 = add_r(x5, t14);
			x2 = bsl_r(t13, t15, x2);
		}
		let t16 = bic_r(t5, t12);
		{
			x3 = bsl_r(t16, x5, x3);
		}
	}
	let t17 = clt_r(x2, x4);
	let t18 = and_r(live, t17);
	let mut t19: [uint32x4_t; 8] = t17;
	if any(&t18) {
		let t20 = ix_on(t18, t0);
		let t21 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t20, 4160);
		let t22 = [Z; 8];
		let t23 = i29bf871469ed5a6c(l, lid0, t18, t21, x2, t22);
		let t24 = eq64(t23, x1);
		t19 = bsl_r(t18, t24, t19);
	}
	let mut t25 = [Z; 8];
	let t26 = and_r(live, t19);
	let t27 = bic_r(live, t19);
	{
		t25 = bsl_r(t26, x2, t25);
	}
	{
		let t28 = splat(4294967295u32);
		t25 = bsl_r(t27, t28, t25);
	}
	res = t25;
	return res;
}

/// `text_ok`.
#[inline(never)]
pub(super) unsafe fn ic807467c954a1f6e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [uint32x4_t; 8] {
	let [mut x1, mut x2, mut x3] = [[Z; 8]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1 = ld_u32((x0b).wrapping_add((8u64) as usize) as *const u8, t1, 24);
	let mut t2 = live;
	loop {
		// Lanes part: each its own rounds.
		let t3 = idda34571213891e4(l, lid0, t2, x0b, x0i, &mut x1, &mut x2);
		x3 = t3;
		let t4 = [Z; 8];
		let t5 = cne_r(t3, t4);
		t2 = and_r(t2, t5);
		if !(any(&t2)) { break; }
		let t6 = splat(4294967295u32);
		let t7 = ceq_r(x3, t6);
		let t8 = and_r(t2, t7);
		{
			let t9 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(t8, t9, res);
			live = bic_r(live, t8);
		}
		t2 = and_r(t2, live);
	}
	if any(&live) {
		let t10 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(live, t10, res);
		live = bic_r(live, live);
	}
	res
}

/// `intern_hash_items_inner`.
#[inline(never)]
pub(super) unsafe fn ic87d9513a42c64e9(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t0 = iota(gid0);
		let t1 = [Z; 8];
		let t2 = cne_r(t0, t1);
		let t3 = and_r(live, t2);
		{
			live = bic_r(live, t3);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t4: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
				if t4 {
					let t5 = i1cf5822ae9a62d6d(l, lid0, live, x9);
					t4 = !(t5);
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t11 = i04a633ee02081c79(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

/// `k0_pass_count_inner`.
#[inline(never)]
pub(super) unsafe fn ic885cedeb77f5418(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x10 = [[0u8; 200]; 32];
	let mut x14 = [[0u8; 136]; 32];
	let mut x8: u32 = 0;
	let mut x20: u32 = 0;
	let [mut x7, mut x9, mut x11, mut x12, mut x13, mut x15, mut x19] = [[Z; 8]; 7];
	let [mut x16, mut x17, mut x18] = [[Z; 16]; 3];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x7 = t0;
	let t1 = (gid0 >> 5);
	x8 = iee8b7f1c84c1c788(l, lid0, arg5, x3, t1, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x8).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x8).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x8).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x8).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t2 = splat(32u32);
	let t3 = mul_r(x7, t2);
	let t4 = iota(gid0);
	x9 = sub_r(t4, t3);
	let t5 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t6 = cge_r(x9, t5);
	let t7 = mvn_r(t6);
	let mut t8: [uint32x4_t; 8] = t6;
	if any(&t7) {
		let t9 = i1cf5822ae9a62d6d(l, lid0, t7, arg5);
		let t10 = splat(if t9 { u32::MAX } else { 0 });
		t8 = bsl_r(t7, t10, t8);
	}
	{
		live = bic_r(live, t8);
	}
	if any(&live) {
		let t11 = splat(4294967295u32);
		x12 = t11;
		let t12 = (x10.as_mut_ptr() as *const u8);
		x13 = iaf03e1f6f270ce3f(l, lid0, live, arg0, arg1, arg2, x9, t12, 0u32, &mut x11);
		let t13 = words8(live);
		for j in 0..32 { if t13[j] != 0 { core::ptr::write_bytes(((x14.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(136)) as *mut u8, 0, 136); } }
		let t14 = words8(live);
		for j in 0..32 { if t14[j] != 0 { core::ptr::write_bytes(((x14.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
		let t15 = iota(0u32);
		let t16 = words8(t15);
		stj_u32(live, t0, |j| ((x14.as_mut_ptr() as *const u8) as *mut u8).add(t16[j] as usize * 136));
		let t17 = words8(live);
		for j in 0..32 { if t17[j] != 0 { core::ptr::write_bytes(((x14.as_mut_ptr() as *const u8).wrapping_add(32) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(136)) as *mut u8, 0, 32); } }
		let t18 = words8(t15);
		stj_u32(live, t0, |j| ((x14.as_mut_ptr() as *const u8).wrapping_add(32) as *mut u8).add(t18[j] as usize * 136));
		let t19 = words8(live);
		for j in 0..32 { if t19[j] != 0 { core::ptr::write_bytes(((x14.as_mut_ptr() as *const u8).wrapping_add(64) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(136)) as *mut u8, 0, 64); } }
		let t20 = splat64(0u64);
		let t21 = words8(t15);
		stj_u64(live, t20, |j| ((x14.as_mut_ptr() as *const u8).wrapping_add(64) as *mut u8).add(t21[j] as usize * 136));
		let t22 = splat(if ((0i32) != 0) { 1 } else { 0 });
		let t23 = words8(t15);
		stj_u8(live, t22, |j| ((x14.as_mut_ptr() as *const u8).wrapping_add(128) as *mut u8).add(t23[j] as usize * 136));
		let t24 = splat(((0i32) as u32));
		let t25 = words8(t15);
		stj_u32(live, t24, |j| ((x14.as_mut_ptr() as *const u8).wrapping_add(132) as *mut u8).add(t25[j] as usize * 136));
		let t26 = (x10.as_mut_ptr() as *const u8);
		let t27 = (x14.as_mut_ptr() as *const u8);
		x15 = i7f23467379c44067(l, lid0, live, t26, 0u32, t27, 0u32, x13, &mut x12);
		let t28 = splat64(((arg0) as usize as u64));
		let t29 = splat((arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x16 = if7427150a26a82ee(l, lid0, live, t28, t29);
		let t30 = addrs_w(x16, live);
		x17 = i8e0ded937e120bda(l, lid0, live, arg0, arg2);
		let t31 = addrs_w(x17, live);
		let t32 = splat64(((arg0) as usize as u64));
		let t33 = splat((arg1.wrapping_add((13u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x18 = if7427150a26a82ee(l, lid0, live, t32, t33);
		let t34 = addrs_w(x18, live);
		x19 = ifa3c062e7d5a68c9(l, lid0, live, x17);
		x20 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x20) < (8u32))) { break; }
			let t35 = ix_on(live, t15);
			let t36 = ld_u32(((x14.as_mut_ptr() as *const u8)).wrapping_add(((((x20) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t35, 136);
			let t37 = i3ca098e3b64bf091(l, lid0, live, x19);
			let t38 = splat(8u32);
			let t39 = mul_r(t38, x9);
			let t40 = splat(x20);
			let t41 = add_r(t39, t40);
			let t42 = splat(4u32);
			let t43 = mul_r(t42, t41);
			let t44 = add_r(t37, t43);
			let t45: [uint32x4_t; 8] = lo(t44);
			let t46 = add64(x16, cat_w(t45, [Z; 8]));
			sta_u32(t46, live, t36);
			let t47 = x20;
			x20 = (x20).wrapping_add(1u32);
		}
		let t48 = cne_r(x15, t11);
		let t49 = and_r(live, t48);
		{
			let t50 = i3ca098e3b64bf091(l, lid0, t49, x19);
			let t51 = splat(8u32);
			let t52 = mul_r(t51, x9);
			let t53 = add_r(t52, t0);
			let t54 = splat(4u32);
			let t55 = mul_r(t54, t53);
			let t56 = add_r(t50, t55);
			let t57: [uint32x4_t; 8] = lo(t56);
			let t58 = add64(x16, cat_w(t57, [Z; 8]));
			sta_u32(t58, t49, t11);
		}
	}
}

/// `text_unicode`.
#[inline(never)]
pub(super) unsafe fn ic8dae6b2e1e4866f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [[Z; 8]; 7];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t1, 24);
	let t3 = clt_r(x2, t2);
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x0b as *const u8, t4, 24);
	let t6: [uint32x4_t; 8] = lo(x2);
	let t7 = add64(t5, cat_w(t6, [Z; 8]));
	let t8 = lda_u8(t7, live);
	let t9 = splat(((123i32) as u32));
	let t10 = ceq_r(t8, t9);
	let t11 = and_r(t3, t10);
	let t12 = and_r(live, t11);
	if any(&t12) {
		let t13 = splat(1u32);
		let t14 = add_r(x2, t13);
		x3 = bsl_r(t12, t14, x3);
		x4 = bsl_r(t12, x3, x4);
		let mut t15 = t12;
		loop {
			let t16 = bits(&t15);
			if t16.count_ones() <= 2 {
				let mut t17 = t16;
				while t17 != 0 {
					let j = t17.trailing_zeros() as usize;
					t17 &= t17 - 1;
					let t18 = words8(x4);
					let mut x4_j: u32 = t18[j];
					loop {
						let mut t19: bool = ((x4_j) < ((((((((x0b as *const u8).wrapping_add((((x0i).wrapping_add(j as u32)) as usize).wrapping_mul(24))) as usize as u64)) as u64)).wrapping_add(12u64) as *const u32).read_unaligned()));
						if t19 {
							t19 = (((((((((x0b as *const u8).wrapping_add((((x0i).wrapping_add(j as u32)) as usize).wrapping_mul(24))) as usize as u64) as *const *const u8).read_unaligned().wrapping_add(((x4_j) as u64) as usize) as *const u8).read_unaligned()) as i32)) != (125i32));
						}
						if !(t19) { break; }
						let t20 = x4_j;
						x4_j = (x4_j).wrapping_add(1u32);
					}
					let mut t21 = words8(x4);
					t21[j] = x4_j as u32;
					x4 = regs8(t21);
				}
				break;
			}
			// Lanes part: each its own rounds.
			let t22 = ix_on(t15, t0);
			let t23 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t22, 24);
			let t24 = clt_r(x4, t23);
			let t25 = ix_on(t15, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 24);
			let t27: [uint32x4_t; 8] = lo(x4);
			let t28 = add64(t26, cat_w(t27, [Z; 8]));
			let t29 = lda_u8(t28, t15);
			let t30 = splat(((125i32) as u32));
			let t31 = cne_r(t29, t30);
			let t32 = and_r(t24, t31);
			t15 = and_r(t15, t32);
			if !(any(&t15)) { break; }
			let t33 = and_r(t15, live);
			let t34 = x4;
			x4 = sub_r(x4, t33);
		}
		let t35 = ix_on(t12, t0);
		let t36 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t35, 24);
		let t37 = clt_r(x4, t36);
		let mut t38 = [Z; 8];
		let t39 = and_r(t12, t37);
		let t40 = bic_r(t12, t37);
		{
			let t41 = add_r(x4, t13);
			t38 = bsl_r(t39, t41, t38);
		}
		{
			t38 = bsl_r(t40, x4, t38);
		}
		x5 = bsl_r(t12, t38, x5);
	}
	let t42 = bic_r(live, t11);
	if any(&t42) {
		x3 = bsl_r(t42, x2, x3);
		let t43 = ix_on(t42, t0);
		let t44 = ld_u64(x0b as *const u8, t43, 24);
		let t45 = ix_on(t42, t0);
		let t46 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t45, 24);
		let t47 = i41956e23d237f1ef(l, lid0, t42, t44, x2, t46, 4u32);
		x5 = bsl_r(t42, t47, x5);
		x4 = bsl_r(t42, t47, x4);
		let t48 = splat(4294967295u32);
		let t49 = ceq_r(x4, t48);
		let t50 = and_r(t42, t49);
		{
			res = bsl_r(t50, t48, res);
			live = bic_r(live, t50);
		}
	}
	if any(&live) {
		let t51 = ix_on(live, t0);
		let t52 = ld_u64(x0b as *const u8, t51, 24);
		x6 = i1f7d6104ba746771(l, lid0, live, t52, x3, x4);
		(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, x5, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
		let t53 = splat(4294967295u32);
		let t54 = ceq_r(x6, t53);
		let t55 = and_r(live, t54);
		{
			res = bsl_r(t55, t53, res);
			live = bic_r(live, t55);
		}
		if any(&live) {
			let t56 = splat(55296u32);
			let t57 = cge_r(x6, t56);
			let t58 = splat(56320u32);
			let t59 = clt_r(x6, t58);
			let t60 = and_r(t57, t59);
			let t61 = splat(1u32);
			let t62 = add_r(x5, t61);
			let t63 = ix_on(live, t0);
			let t64 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t63, 24);
			let t65 = clt_r(t62, t64);
			let t66 = and_r(t60, t65);
			let t67 = ix_on(live, t0);
			let t68 = ld_u64(x0b as *const u8, t67, 24);
			let t69: [uint32x4_t; 8] = lo(x5);
			let t70 = add64(t68, cat_w(t69, [Z; 8]));
			let t71 = lda_u8(t70, live);
			let t72 = splat(((92i32) as u32));
			let t73 = ceq_r(t71, t72);
			let t74 = and_r(t66, t73);
			let t75 = ix_on(live, t0);
			let t76 = ld_u64(x0b as *const u8, t75, 24);
			let t77 = add_r(x5, t61);
			let t78: [uint32x4_t; 8] = lo(t77);
			let t79 = add64(t76, cat_w(t78, [Z; 8]));
			let t80 = lda_u8(t79, live);
			let t81 = splat(((117i32) as u32));
			let t82 = ceq_r(t80, t81);
			let t83 = and_r(t74, t82);
			let t84 = and_r(live, t83);
			if any(&t84) {
				let t85 = ix_on(t84, t0);
				let t86 = ld_u64(x0b as *const u8, t85, 24);
				let t87 = splat(2u32);
				let t88 = add_r(x5, t87);
				let t89 = ix_on(t84, t0);
				let t90 = ld_u32((x0b).wrapping_add((12u64) as usize) as *const u8, t89, 24);
				x7 = i41956e23d237f1ef(l, lid0, t84, t86, t88, t90, 4u32);
				let t91 = ceq_r(x7, t53);
				let mut t92 = [Z; 8];
				let t93 = and_r(t84, t91);
				let t94 = bic_r(t84, t91);
				{
					t92 = bsl_r(t93, t53, t92);
				}
				if any(&t94) {
					let t95 = ix_on(t94, t0);
					let t96 = ld_u64(x0b as *const u8, t95, 24);
					let t97 = add_r(x5, t87);
					let t98: [uint32x4_t; 8];
					let t99 = bits(&t94);
					if t99.count_ones() <= 2 {
						let t100 = words16(t96);
						let t101 = words8(t97);
						let t102 = words8(x7);
						let mut t103 = [0u32; 32];
						let mut t104 = t99;
						while t104 != 0 {
							let j = t104.trailing_zeros() as usize;
							t104 &= t104 - 1;
							let t105 = splat64((((((t100[32 + j] as u64) << 32 | t100[j] as u64) as usize as *const u8)) as usize as u64));
							let t106 = splat(t101[j]);
							let t107 = splat(t102[j]);
							let t108 = i1f7d6104ba746771(l, lid0, splat(u32::MAX), t105, t106, t107);
							t103[j] = vgetq_lane_u32::<0>(t108[0]);
						}
						t98 = regs8(t103);
					} else {
						t98 = i1f7d6104ba746771(l, lid0, t94, t96, t97, x7);
					}
					t92 = bsl_r(t94, t98, t92);
				}
				x8 = t92;
				let t109 = cge_r(x8, t58);
				let t110 = splat(57344u32);
				let t111 = clt_r(x8, t110);
				let t112 = and_r(t109, t111);
				let t113 = and_r(t84, t112);
				if any(&t113) {
					(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t113, x7, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
					let t114 = sub_r(x6, t56);
					let t115: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t114[r], vdupq_n_s32(((10u32) & 31) as i32)));
					let t116 = splat(65536u32);
					let t117 = add_r(t116, t115);
					let t118 = sub_r(x8, t58);
					let t119 = add_r(t117, t118);
					res = bsl_r(t113, t119, res);
					live = bic_r(live, t113);
				}
			}
			if any(&live) {
				let t120 = i9bf4c3f9b1f97555(l, lid0, live, x6);
				let mut t121 = [Z; 8];
				let t122 = and_r(live, t120);
				let t123 = bic_r(live, t120);
				{
					t121 = bsl_r(t122, x6, t121);
				}
				{
					t121 = bsl_r(t123, t53, t121);
				}
				res = bsl_r(live, t121, res);
				live = bic_r(live, live);
			}
		}
	}
	res
}

/// `intern_scan_items_inner`.
#[inline(never)]
pub(super) unsafe fn ic8dc367314b18546(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t0 = iota(gid0);
		let t1 = [Z; 8];
		let t2 = cne_r(t0, t1);
		let t3 = and_r(live, t2);
		{
			live = bic_r(live, t3);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t4: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
				if t4 {
					let t5 = i1cf5822ae9a62d6d(l, lid0, live, x9);
					t4 = !(t5);
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					t6 = i372386069404e716(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

/// `rel_end`.
#[inline(always)]
pub(super) unsafe fn ic9090804ad4f297b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i37fe9192d745a96a(l, lid0, live, x0);
	let t1 = i2bfe064b467540b6(l, lid0, live, x0, 0u64);
	res = add_r(t0, t1);
	return res;
}

/// `ukl_sg_shuffle_xor_u64`.
#[inline(never)]
pub(super) unsafe fn ic927169779220621(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: u32) -> [uint32x4_t; 16] {
	let [mut x2, mut x3] = [[Z; 8]; 2];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	let t0: [uint32x4_t; 8] = lo(x0);
	x2 = ie7650871d2ec2a10(l, lid0, t0, x1);
	let t1 = shr64(x0, ((32u64) as u32));
	let t2: [uint32x4_t; 8] = lo(t1);
	x3 = ie7650871d2ec2a10(l, lid0, t2, x1);
	let t3: [uint32x4_t; 8] = lo(x3);
	let t4 = shl64(cat_w(t3, [Z; 8]), ((32u64) as u32));
	let t5: [uint32x4_t; 8] = lo(x2);
	res = orr_r(t4, cat_w(t5, [Z; 8]));
	return res;
}

/// `k0_pass_place_items_n`.
#[inline(never)]
pub(super) unsafe fn ica029dab74691ef8(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x9 = [Z; 8];
	let [mut x6, mut x7, mut x8] = [[Z; 16]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(((arg0) as usize as u64));
	let t1 = splat((x1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x6 = i335cdf2d5e145d93(l, lid0, live, t0, t1);
	let t2 = addrs_w(x6, live);
	x7 = i260a9cb7e7e91b08(l, lid0, live, arg0, x2);
	let t3 = addrs_w(x7, live);
	let t4 = splat64(((arg0) as usize as u64));
	let t5 = splat((x1.wrapping_add((13u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i335cdf2d5e145d93(l, lid0, live, t4, t5);
	let t6 = addrs_w(x8, live);
	x9 = ifa3c062e7d5a68c9(l, lid0, live, x7);
	let t7 = add64(x6, splat64(320u64));
	let t8: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((320u64) as u64 as usize));
	let t9 = ldj_u64(|j| (t8[j] as *const u8) as *const u8);
	let t10 = ne64(t9, splat64(18446744073709551615u64));
	let mut t11 = [Z; 8];
	let t12 = and_r(live, t10);
	let t13 = bic_r(live, t10);
	{
		let t14 = [Z; 8];
		t11 = bsl_r(t12, t14, t11);
	}
	if any(&t13) {
		let t15: [uint32x4_t; 8];
		let t16 = bits(&t13);
		if t16.count_ones() <= 2 {
			let t17 = words16(x6);
			let t18 = words8(x9);
			let mut t19 = [0u32; 32];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = splat64((((((t17[32 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8)) as usize as u64));
				let t22 = splat(t18[j]);
				let t23 = i394eac75ede6698c(l, lid0, splat(u32::MAX), t21, t22);
				t19[j] = vgetq_lane_u32::<0>(t23[0]);
			}
			t15 = regs8(t19);
		} else {
			t15 = i394eac75ede6698c(l, lid0, t13, x6, x9);
		}
		t11 = bsl_r(t13, t15, t11);
	}
	res = t11;
	return res;
}

/// `phase_ixopen`.
#[inline(never)]
pub(super) unsafe fn icab46e1ececd0ed9(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1b: *const u8, x1i: u32, arg5: *const u8) {
	let mut x3: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x4, mut x5, mut x7, mut x8] = [[Z; 8]; 4];
	let mut live = k;
	if !any(&live) { return; }
	x3 = 0u32;
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = iota(x1i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u32(x1b as *const u8, t2, 200);
		let t4 = splat(x3);
		let t5 = clt_r(t4, t3);
		t0 = and_r(t0, t5);
		if !(any(&t0)) { break; }
		let mut t6 = [Z; 8];
		let t7 = splat(x3);
		x4 = i722b67144445c4a8(l, lid0, t0, x0, x1b, x1i, t7);
		let t8 = ix_on(t0, t1);
		x5 = ld_u32(((x1b).wrapping_add((4u64) as usize)).wrapping_add(((((x3) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t8, 200);
		let t9 = [Z; 8];
		let t10 = add_r(x4, t9);
		let t11: [uint32x4_t; 8] = lo(t10);
		let t12 = add64(x0, cat_w(t11, [Z; 8]));
		sta_u32(t12, t0, x5);
		x6 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			let t13 = splat(x6);
			let t14 = clt_r(t13, x5);
			let t15 = and_r(t14, t0);
			if !(any(&t15)) { break; }
			let t16 = ix_on(t0, t1);
			let t17 = ld_u32((((x1b).wrapping_add((24u64) as usize)).wrapping_add(((((x3) as u64)).wrapping_mul(32u64)) as usize)).wrapping_add(((((x6) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t16, 200);
			let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t17[r], vdupq_n_u32(65535)));
			let t19: [uint32x4_t; 8] = lo(x4);
			let t20 = add64(x0, cat_w(t19, [Z; 8]));
			let t21 = add64(t20, splat64(8u64));
			let t22 = add64(t21, splat64((((2u32).wrapping_mul(x6)) as u64)));
			sta_u16(t22, t0, t18);
			let t23 = x6;
			x6 = (x6).wrapping_add(1u32);
		}
		let t24 = splat(1u32);
		let t25 = ceq_r(x5, t24);
		let t26 = ix_on(t0, t1);
		let t27 = ld_u32((x1b).wrapping_add((184u64) as usize) as *const u8, t26, 200);
		let t28 = splat(32u32);
		let t29 = add_r(t27, t28);
		let t30: [uint32x4_t; 8] = lo(t29);
		let t31 = add64(x0, cat_w(t30, [Z; 8]));
		let t32 = lda_u32(t31, t0);
		let t33 = ceq_r(t32, t24);
		let t34 = and_r(t25, t33);
		let t35 = ix_on(t0, t1);
		let t36 = ld_u32((x1b).wrapping_add((184u64) as usize) as *const u8, t35, 200);
		let t37: [uint32x4_t; 8] = lo(t36);
		let t38 = add64(x0, cat_w(t37, [Z; 8]));
		let t39 = add64(t38, splat64(16u64));
		let t40 = lda_u16(t39, t0);
		let t41 = ix_on(t0, t1);
		let t42 = ld_u32((((x1b).wrapping_add((24u64) as usize)).wrapping_add(((((x3) as u64)).wrapping_mul(32u64)) as usize)).wrapping_add(((0u64).wrapping_mul(4u64)) as usize) as *const u8, t41, 200);
		let t43 = ceq_r(t40, t42);
		let t44 = and_r(t34, t43);
		let t45 = and_r(t44, t0);
		if any(&t45) {
			let t46 = splat(4u32);
			let t47 = add_r(x4, t46);
			let t48: [uint32x4_t; 8] = lo(t47);
			let t49 = add64(x0, cat_w(t48, [Z; 8]));
			sta_u32(t49, t0, t24);
			t6 = orr_r(t6, t0);
		}
		let t50: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t6[r]));
		if any(&t50) {
			let t51 = ix_on(t0, t1);
			let t52 = ld_u32((x1b).wrapping_add((196u64) as usize) as *const u8, t51, 200);
			let t53 = add_r(t52, t24);
			let t54 = splat(4u32);
			let t55 = mul_r(t54, t53);
			let t56 = splat(8u32);
			x7 = i97468fdabc6304b3(l, lid0, t0, arg5, 1u32, t55, t56);
			let t57 = ix_on(t0, t1);
			let t58 = ld_u32((x1b).wrapping_add((188u64) as usize) as *const u8, t57, 200);
			let t59 = cgt_r(t58, t24);
			let mut t60 = [Z; 8];
			let t61 = and_r(t0, t59);
			let t62 = bic_r(t0, t59);
			if any(&t61) {
				let t63 = ix_on(t61, t1);
				let t64 = ld_u32((x1b).wrapping_add((188u64) as usize) as *const u8, t63, 200);
				t60 = bsl_r(t61, t64, t60);
			}
			{
				t60 = bsl_r(t62, t24, t60);
			}
			let t65 = mul_r(t56, t60);
			x8 = i97468fdabc6304b3(l, lid0, t0, arg5, 1u32, t65, t56);
			let t66 = splat(4294967295u32);
			let t67 = ceq_r(x7, t66);
			let t68 = ceq_r(x8, t66);
			let t69 = orr_r(t67, t68);
			let t70 = and_r(t0, t69);
			{
				live = bic_r(live, t70);
			}
			let t71: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t6[r]));
			if any(&t71) {
				let t72 = ix_on(t71, t1);
				let t73 = ld_u32((x1b).wrapping_add((196u64) as usize) as *const u8, t72, 200);
				let t74 = sub_r(t73, t24);
				let t75 = splat(24u32);
				let t76 = add_r(x4, t75);
				let t77: [uint32x4_t; 8] = lo(t76);
				let t78 = add64(x0, cat_w(t77, [Z; 8]));
				let t79 = cat_w(lo(t74), [Z; 8]);
				sta_u64(t78, t71, t79);
				let t80 = add_r(x4, t28);
				let t81 = ix_on(t71, t1);
				let t82 = ld_u32((x1b).wrapping_add((196u64) as usize) as *const u8, t81, 200);
				let t83 = add_r(t82, t24);
				i4dd4f7cf869276c5(l, lid0, t71, x0, t80, x7, t83, 4u32);
				let t84 = splat(40u32);
				let t85 = add_r(x4, t84);
				let t86 = ix_on(t71, t1);
				let t87 = ld_u32((x1b).wrapping_add((188u64) as usize) as *const u8, t86, 200);
				i4dd4f7cf869276c5(l, lid0, t71, x0, t85, x8, t87, 4u32);
				let t88 = splat(48u32);
				let t89 = add_r(x4, t88);
				let t90 = ix_on(t71, t1);
				let t91 = ld_u32((x1b).wrapping_add((188u64) as usize) as *const u8, t90, 200);
				let t92 = mul_r(t54, t91);
				let t93 = add_r(x8, t92);
				let t94 = ix_on(t71, t1);
				let t95 = ld_u32((x1b).wrapping_add((188u64) as usize) as *const u8, t94, 200);
				i4dd4f7cf869276c5(l, lid0, t71, x0, t89, t93, t95, 4u32);
			}
		}
		let t96 = and_r(t0, live);
		let t97 = x3;
		x3 = (x3).wrapping_add(1u32);
		t0 = and_r(t0, live);
	}
}

/// `phase_open`.
#[inline(never)]
pub(super) unsafe fn icb113f1e5a3cbc44(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 16], x3b: *const u8, x3i: u32, x4: u32, arg5: *const u8) {
	let mut x10: [[uint32x4_t; 8]; 16] = [[Z; 8]; 16];
	let mut x12 = [[0u8; 24]; 32];
	let mut x13 = [[0u8; 8]; 32];
	let mut x11: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9, mut x14, mut x15, mut x16, mut x17_36] = [[Z; 8]; 8];
	let mut live = k;
	if !any(&live) { return; }
	x6 = i9225d9aea2f3d601(l, lid0, live, x0b, x0i);
	x7 = i8f5c2dc3a8947b95(l, lid0, live, x1b, x1i);
	x8 = i700a268a2eaa4296(l, lid0, live, x1b, x1i);
	x9 = sub_r(x7, x8);
	x11 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t0 = splat(x11);
		let t1 = clt_r(t0, x6);
		let t2 = and_r(t1, live);
		if !(any(&t2)) { break; }
		let t3 = iota(x0i);
		let t4 = ix_on(live, t3);
		let t5 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t4, 40);
		let t6 = add64(t5, splat64((((32u32).wrapping_add(x11)) as u64)));
		let t7 = lda_u8(t6, live);
		let t8 = splat(1u32);
		let t9 = ceq_r(t7, t8);
		let mut t10 = [Z; 8];
		let t11 = and_r(live, t9);
		let t12 = bic_r(live, t9);
		{
			let t13 = splat(8u32);
			t10 = bsl_r(t11, t13, t10);
		}
		{
			let t14 = splat(65540u32);
			t10 = bsl_r(t12, t14, t10);
		}
		let t15 = ((((x11) as u64)).wrapping_mul(4u64)) as usize / 4;
		x10[t15] = bsl_r(live, t10, x10[t15]);
		let t16 = x11;
		x11 = (x11).wrapping_add(1u32);
	}
	let t17 = words8(live);
	for j in 0..32 { if t17[j] != 0 { core::ptr::write_bytes(((x12.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
	let t18 = splat(65540u32);
	let t19 = iota(0u32);
	let t20 = words8(t19);
	stj_u32(live, t18, |j| ((x12.as_mut_ptr() as *const u8) as *mut u8).add(t20[j] as usize * 24));
	let t21 = splat(8u32);
	let t22 = words8(t19);
	stj_u32(live, t21, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t22[j] as usize * 24));
	let t23 = splat(4u32);
	let t24 = words8(t19);
	stj_u32(live, t23, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t24[j] as usize * 24));
	let t25 = words8(t19);
	stj_u32(live, t23, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u8).add(t25[j] as usize * 24));
	let t26 = words8(t19);
	stj_u32(live, t23, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t26[j] as usize * 24));
	let t27 = words8(t19);
	stj_u32(live, t23, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u8).add(t27[j] as usize * 24));
	let t28 = words8(live);
	for j in 0..32 { if t28[j] != 0 { core::ptr::write_bytes(((x13.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(8)) as *mut u8, 0, 8); } }
	let t29 = words8(t19);
	stj_u32(live, t18, |j| ((x13.as_mut_ptr() as *const u8) as *mut u8).add(t29[j] as usize * 8));
	let t30 = words8(t19);
	stj_u32(live, t23, |j| ((x13.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t30[j] as usize * 8));
	let t31 = iota(x0i);
	let t32 = ix_on(live, t31);
	let t33 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t32, 40);
	let t34 = add64(t33, splat64(48u64));
	let t35 = lda_u8(t34, live);
	x14 = i0c19827b7354471c(l, lid0, live, x2, arg5, 1u32, &mut x10, x6, t35, x8);
	let t36 = splat(6u32);
	let t37 = [Z; 8];
	x15 = i5697a6233616afa8(l, lid0, live, x2, arg5, 1u32, (x12.as_mut_ptr() as *const u8), 0u32, t36, t37, x7);
	let t38 = splat(2u32);
	x16 = i3a7ad2401083f005(l, lid0, live, x2, arg5, 1u32, (x13.as_mut_ptr() as *const u8), 0u32, t38, t37, x9);
	let t39 = splat(4294967295u32);
	let t40 = ceq_r(x14, t39);
	let t41 = ceq_r(x15, t39);
	let t42 = orr_r(t40, t41);
	let t43 = ceq_r(x16, t39);
	let t44 = orr_r(t42, t43);
	let t45 = and_r(live, t44);
	{
		live = bic_r(live, t45);
	}
	if any(&live) {
		let t46 = ix_on(live, t31);
		let t47 = ld_u32((x0b).wrapping_add((32u64) as usize) as *const u8, t46, 40);
		let t48 = cne_r(t47, t39);
		let t49 = and_r(t48, live);
		if any(&t49) {
			let t50 = ix_on(live, t31);
			let t51 = ld_u64(x0b as *const u8, t50, 40);
			let t52 = ix_on(live, t31);
			let t53 = ld_u32((x0b).wrapping_add((32u64) as usize) as *const u8, t52, 40);
			let t54 = if8422deec4cd9356(l, lid0, live, t51, t53);
			let t55 = ix_on(live, t19);
			x17_36 = ld_u32((t54.as_ptr() as *const u8).wrapping_add(36) as *const u8, t55, 64);
			let t56 = ix_on(live, t31);
			let t57 = ld_u32((x0b).wrapping_add((32u64) as usize) as *const u8, t56, 40);
			let t58 = ix_on(live, t31);
			let t59 = ld_u64(x0b as *const u8, t58, 40);
			let t60 = ix_on(live, t31);
			let t61 = ld_u32((x0b).wrapping_add((32u64) as usize) as *const u8, t60, 40);
			let t62 = i335cdf2d5e145d93(l, lid0, live, t59, t61);
			let t63 = add64(t62, splat64(336u64));
			let t64 = lda_u64(t63, live);
			let t65: [uint32x4_t; 8] = lo(t64);
			i68d3929c0d4545d6(l, lid0, live, x2, x14, t57, t65, x17_36);
		}
		let t66 = ia870210322eed996(l, lid0, live, x0b, x0i);
		let t67 = ix_on(live, t19);
		let t68 = ld_u32((t66.as_ptr() as *const u8) as *const u8, t67, 184);
		let t69 = i4b44299efdebbdbf(l, lid0, live, x2, arg5, 1u32, x14, t68, ((1i32) != 0));
		let t70 = mvn_r(t69);
		let t71 = bic_r(live, t70);
		let mut t72: [uint32x4_t; 8] = t70;
		if any(&t71) {
			let t73 = i4b44299efdebbdbf(l, lid0, t71, x2, arg5, 1u32, x15, t37, ((0i32) != 0));
			let t74 = mvn_r(t73);
			t72 = bsl_r(t71, t74, t72);
		}
		let t75 = bic_r(live, t72);
		let mut t76: [uint32x4_t; 8] = t72;
		if any(&t75) {
			let t77 = i4b44299efdebbdbf(l, lid0, t75, x2, arg5, 1u32, x16, t37, ((0i32) != 0));
			let t78 = mvn_r(t77);
			t76 = bsl_r(t75, t78, t76);
		}
		let t79 = and_r(live, t76);
		{
			live = bic_r(live, t79);
		}
		if any(&live) {
			let t80 = i1534d545a4e03154(l, lid0, live, x2, arg5, 1u32, x14, x8);
			let t81 = mvn_r(t80);
			let t82 = bic_r(live, t81);
			let mut t83: [uint32x4_t; 8] = t81;
			if any(&t82) {
				let t84 = i1534d545a4e03154(l, lid0, t82, x2, arg5, 1u32, x16, x9);
				let t85 = mvn_r(t84);
				t83 = bsl_r(t82, t85, t83);
			}
			let t86 = and_r(live, t83);
			{
				live = bic_r(live, t86);
			}
			if any(&live) {
				let t87 = add64(x2, splat64(320u64));
				let t88 = splat64(232u64);
				sta_u64(t87, live, t88);
				let t89 = add64(x2, splat64(328u64));
				let t90 = splat(811155788u32);
				sta_u32(t89, live, t90);
				let t91 = add64(x2, splat64(332u64));
				let t92 = splat(1u32);
				sta_u32(t91, live, t92);
				let t93 = add64(x2, splat64(336u64));
				let t94 = cat_w(lo(x14), [Z; 8]);
				sta_u64(t93, live, t94);
				let t95 = add64(x2, splat64(344u64));
				let t96 = cat_w(lo(x15), [Z; 8]);
				sta_u64(t95, live, t96);
				let t97 = add64(x2, splat64(352u64));
				let t98 = cat_w(lo(x16), [Z; 8]);
				sta_u64(t97, live, t98);
				x18 = 360u32;
				loop {
					// Rounds of one condition: every lane goes on.
					if !(((x18) < (424u32))) { break; }
					let t99 = add64(x2, splat64(((x18) as u64)));
					sta_u32(t99, live, t37);
					x18 = (x18).wrapping_add(4u32);
				}
				x19 = 0u32;
				loop {
					// Rounds of one condition: every lane goes on.
					if !(((x19) < (128u32))) { break; }
					let t100 = ix_on(live, t31);
					let t101 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t100, 40);
					let t102 = add64(t101, splat64(((x19) as u64)));
					let t103 = lda_u32(t102, live);
					let t104 = add64(x2, splat64((((424u32).wrapping_add(x19)) as u64)));
					sta_u32(t104, live, t103);
					x19 = (x19).wrapping_add(4u32);
				}
				let t105 = iota(x3i);
				let t106 = ix_on(live, t105);
				let t107 = ld_u32((x3b).wrapping_add((32u64) as usize) as *const u8, t106, 40);
				let t108 = cat_w(lo(t107), [Z; 8]);
				let t109 = i877373b799177294(l, lid0, live, arg5, x4, t108);
			}
		}
	}
}

/// `clif_rows_put`.
#[inline(never)]
pub(super) unsafe fn iccf51d6c2c99c6bd(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: u32, x4: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x7: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x26: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let [mut x6, mut x9, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x24, mut x27] = [[Z; 8]; 13];
	let [mut x5, mut x8, mut x10, mut x25] = [[Z; 16]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	x5 = t0;
	let t1 = [Z; 8];
	x6 = t1;
	x7 = 0u32;
	x8 = t0;
	x9 = t1;
	x10 = t0;
	x11 = t1;
	x5 = x1;
	x6 = x2;
	x7 = x3;
	x8 = x4;
	let t2 = add64(x5, splat64(4u64));
	let t3 = add64(x0, t2);
	x12 = lda_u32(t3, live);
	let t4 = add64(x5, splat64(20u64));
	let t5 = add64(x0, t4);
	x13 = lda_u32(t5, live);
	let t6 = clt_r(x6, x12);
	x14 = core::array::from_fn(|r| vshrq_n_u32::<31>(t6[r]));
	let t7 = splat(x7);
	let t8 = clt_r(t7, x13);
	x15 = core::array::from_fn(|r| vshrq_n_u32::<31>(t8[r]));
	let t9 = and_r(x14, x15);
	x16 = core::array::from_fn(|r| vandq_u32(t9[r], vdupq_n_u32(255)));
	let t10 = splat(((0i32) as u32));
	let t11 = cne_r(x16, t10);
	let t12 = and_r(live, t11);
	{
		let t13 = i99236b729e9b6154(l, lid0, t12, x0, x5, x6, x7);
		x10 = bsl_w(t12, t13, x10);
		x17 = i9357a3303732992f(l, lid0, t12, x0, x5, x7);
		let t14 = splat(4u32);
		let t15 = ceq_r(x17, t14);
		x18 = core::array::from_fn(|r| vshrq_n_u32::<31>(t15[r]));
		let t16 = cne_r(x18, t10);
		let t17 = and_r(t12, t16);
		{
			x19 = lo(x8);
			let t18 = cat_w(lo(x19), [Z; 8]);
			i7aa9f0eb2019a485(l, lid0, t17, x0, x10, t18);
			x20 = 1u32;
			x21 = x20;
			let t19 = splat(x21);
			x11 = bsl_r(t17, t19, x11);
		}
		let t20 = bic_r(t12, t16);
		{
			i3ee85fc081a2b821(l, lid0, t20, x0, x10, x8);
			x22 = 1u32;
			x23 = x22;
			let t21 = splat(x23);
			x11 = bsl_r(t20, t21, x11);
		}
		x24 = x11;
		x9 = bsl_r(t12, x24, x9);
	}
	let t22 = bic_r(live, t11);
	{
		x25 = add64(x5, splat64(16u64));
		x26 = 1u32;
		x27 = ic336b051b6f0f2e9(l, lid0, t22, x0, x25, x26);
		x28 = 0u32;
		x29 = x28;
		let t23 = splat(x29);
		x9 = bsl_r(t22, t23, x9);
	}
	res = x9;
	return res;
}

/// `merge_xpasses_more`.
#[inline(never)]
pub(super) unsafe fn icd1ad1738d40bd19(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x9, mut x10] = [[Z; 8]; 2];
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i6a028b45a56b99f1(l, lid0, live, arg0, x1, x2, ((0i32) != 0));
	let t1 = splat64(((arg0) as usize as u64));
	let t2 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i335cdf2d5e145d93(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32(((t0.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t5, 40);
	let t7 = i07cae3d296f5f096(l, lid0, live, t3, t6);
	let t8 = splat64(((arg0) as usize as u64));
	let t9 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i335cdf2d5e145d93(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	let t11 = i1a6450ccb336631b(l, lid0, live, (t7.as_ptr() as *const u8), 0u32);
	let t12 = and_r(t11, live);
	if any(&t12) {
		res = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		return res;
	}
	let t13 = ix_on(live, t4);
	let t14 = ld_u64((t7.as_ptr() as *const u8) as *const u8, t13, 64);
	let t15 = i8f5c2dc3a8947b95(l, lid0, live, (t7.as_ptr() as *const u8), 0u32);
	let t16 = splat(24u32);
	x9 = i1841cd4003c69111(l, lid0, live, t14, t16, t15);
	let t17 = ix_on(live, t4);
	let t18 = ld_u64((t7.as_ptr() as *const u8) as *const u8, t17, 64);
	let t19 = ia870210322eed996(l, lid0, live, (t0.as_ptr() as *const u8), 0u32);
	let t20 = ix_on(live, t4);
	let t21 = ld_u32((t19.as_ptr() as *const u8) as *const u8, t20, 184);
	let t22 = i700a268a2eaa4296(l, lid0, live, (t7.as_ptr() as *const u8), 0u32);
	let t23 = mul_r(t21, t22);
	let t24 = splat(32u32);
	x10 = i1841cd4003c69111(l, lid0, live, t18, t24, t23);
	res = orr_r(x9, x10);
	return res;
}

/// `order_open_items_n`.
#[inline(never)]
pub(super) unsafe fn icd7c39f3f068c6bf(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6_120 = [Z; 8];
	let mut x7 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i557b9e2ec4ebb98f(l, lid0, live, arg0, x1, x2);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	let t3 = ld_u8((t0.as_ptr() as *const u8).wrapping_add(120) as *const u8, t2, 128);
	x6_120 = tst_r(t3, t3);
	let t4 = splat64(((arg0) as usize as u64));
	let t5 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = i335cdf2d5e145d93(l, lid0, live, t4, t5);
	let t6 = addrs_w(x7, live);
	let mut t7 = [Z; 8];
	let t8 = and_r(live, x6_120);
	let t9 = bic_r(live, x6_120);
	{
		let t10 = [Z; 8];
		t7 = bsl_r(t8, t10, t7);
	}
	{
		let t11 = splat(1u32);
		t7 = bsl_r(t9, t11, t7);
	}
	res = t7;
	return res;
}

/// `k0_doc`.
#[inline(never)]
pub(super) unsafe fn icdd31180e52d8fa3(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: [uint32x4_t; 16], x2: [uint32x4_t; 16], x3: [uint32x4_t; 8]) -> [[u8; 168]; 32] {
	let mut live = k;
	let mut res: [[u8; 168]; 32] = [[0u8; 168]; 32];
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = mul_r(t0, x3);
	let t2 = splat(1u32);
	let t3 = add_r(t1, t2);
	let t4 = mul_r(t0, t3);
	let t5 = splat(352u32);
	let t6 = add_r(t5, t4);
	let t7: [uint32x4_t; 8] = lo(t6);
	let t8 = add64(x1, cat_w(t7, [Z; 8]));
	let t9 = lda_u64(t8, live);
	let t10: [uint32x4_t; 8] = lo(t9);
	let t11 = splat64(((arg0) as usize as u64));
	let t12 = i335cdf2d5e145d93(l, lid0, live, t11, t10);
	let t13 = mul_r(t0, x3);
	let t14 = splat(4u32);
	let t15 = add_r(t13, t14);
	let t16 = mul_r(t0, t15);
	let t17 = add_r(t5, t16);
	let t18: [uint32x4_t; 8] = lo(t17);
	let t19 = add64(x1, cat_w(t18, [Z; 8]));
	let t20 = lda_u64(t19, live);
	let t21 = mul_r(t0, x3);
	let t22 = splat(2u32);
	let t23 = add_r(t21, t22);
	let t24 = mul_r(t0, t23);
	let t25 = add_r(t5, t24);
	let t26: [uint32x4_t; 8] = lo(t25);
	let t27 = add64(x1, cat_w(t26, [Z; 8]));
	let t28 = lda_u64(t27, live);
	let t29: [uint32x4_t; 8] = lo(t28);
	let t30 = splat64(((arg0) as usize as u64));
	let t31 = i335cdf2d5e145d93(l, lid0, live, t30, t29);
	let t32 = mul_r(t0, x3);
	let t33 = splat(6u32);
	let t34 = add_r(t32, t33);
	let t35 = mul_r(t0, t34);
	let t36 = add_r(t5, t35);
	let t37: [uint32x4_t; 8] = lo(t36);
	let t38 = add64(x1, cat_w(t37, [Z; 8]));
	let t39 = lda_u64(t38, live);
	let t40 = mul_r(t0, x3);
	let t41 = splat(3u32);
	let t42 = add_r(t40, t41);
	let t43 = mul_r(t0, t42);
	let t44 = add_r(t5, t43);
	let t45: [uint32x4_t; 8] = lo(t44);
	let t46 = add64(x1, cat_w(t45, [Z; 8]));
	let t47 = lda_u64(t46, live);
	let t48: [uint32x4_t; 8] = lo(t47);
	let t49 = splat64(((arg0) as usize as u64));
	let t50 = i335cdf2d5e145d93(l, lid0, live, t49, t48);
	let t51 = iefe777c103654daa(l, lid0, live, t12, t20, t31, t39, t50, x2);
	for j in 0..32 { { res[j] = (((t51.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `merge_seal_items_n`.
#[inline(always)]
pub(super) unsafe fn icec580bc440f8f86(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `rr_sym_value`.
#[inline(never)]
pub(super) unsafe fn icf04bbb3d932b561(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t1, 200);
	let t3: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200)));
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200)));
	let t5 = cat_w(lo(t3), lo(t4));
	let t6 = add64(splat64(((x0b) as usize as u64)), t5);
	let t7 = cat_w(lo(t6), hi(t6));
	let t8 = ibf22aa903e7bac76(l, lid0, live, t7, x1);
	let t9 = add64(t8, splat64(4u64));
	let t10 = add64(t2, t9);
	res = lda_u32(t10, live);
	return res;
}

/// `sk_reg`.
#[inline(always)]
pub(super) unsafe fn icf173f8932790d5f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = shr64(x0, ((56u64) as u32));
	res = lo(t0);
	return res;
}

/// `text_next`.
#[inline(never)]
pub(super) unsafe fn icf1f1509d6a8377f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: &mut [uint32x4_t; 8], x2: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
    let a0: u32 = (x0.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a2: bool = (x0.wrapping_add(16u64 as usize) as *const bool).read_unaligned();
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(a0);
	let t1 = cge_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t0);
	let t2 = and_r(live, t1);
	{
		let t3 = [Z; 8];
		res = bsl_r(t2, t3, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t4 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
		let t5 = splat(1u32);
		let t6 = add_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t5);
		(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t6, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
		let t7 = ix_on(live, t4);
		x3 = ld_u8(a1 as *const u8, t7, 1);
		let t8 = splat(92u32);
		let t9 = cne_r(x3, t8);
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vorrq_u32(vdupq_n_u32(if !(a2) { u32::MAX } else { 0 }), t9[r]));
		let t11 = and_r(live, t10);
		if any(&t11) {
			let t12 = splat(128u32);
			let t13 = clt_r(x3, t12);
			let mut t14 = [Z; 8];
			let t15 = and_r(t11, t13);
			let t16 = bic_r(t11, t13);
			{
				t14 = bsl_r(t15, t5, t14);
			}
			{
				let t17 = splat(224u32);
				let t18 = clt_r(x3, t17);
				let mut t19 = [Z; 8];
				let t20 = and_r(t16, t18);
				let t21 = bic_r(t16, t18);
				{
					let t22 = splat(2u32);
					t19 = bsl_r(t20, t22, t19);
				}
				{
					let t23 = splat(240u32);
					let t24 = clt_r(x3, t23);
					let mut t25 = [Z; 8];
					let t26 = and_r(t21, t24);
					let t27 = bic_r(t21, t24);
					{
						let t28 = splat(3u32);
						t25 = bsl_r(t26, t28, t25);
					}
					{
						let t29 = splat(4u32);
						t25 = bsl_r(t27, t29, t25);
					}
					t19 = bsl_r(t21, t25, t19);
				}
				t14 = bsl_r(t16, t19, t14);
			}
			x4 = t14;
			(*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t11, x3, (*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0]);
			x5 = 1u32;
			let mut t30 = t11;
			loop {
				// Lanes part: each its own rounds.
				let t31 = splat(x5);
				let t32 = clt_r(t31, x4);
				let t33 = clt_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t0);
				let t34 = and_r(t32, t33);
				t30 = and_r(t30, t34);
				if !(any(&t30)) { break; }
				let t35 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
				let t36 = add_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t5);
				(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t30, t36, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t37 = ix_on(t30, t35);
				let t38 = ld_u8(a1 as *const u8, t37, 1);
				let t39: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t38[r], vdupq_n_s32((((8u32).wrapping_mul(x5)) & 31) as i32)));
				let t40 = orr_r((*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0], t39);
				(*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t30, t40, (*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t41 = and_r(t30, live);
				let t42 = x5;
				x5 = (x5).wrapping_add(1u32);
			}
			res = bsl_r(t11, x4, res);
			live = bic_r(live, t11);
		}
		if any(&live) {
			let t43 = cge_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t0);
			let t44 = and_r(live, t43);
			if any(&t44) {
				let t45 = i6f2a6b6b49b16ad8(l, lid0, t44, t8, &mut (*x2));
				res = bsl_r(t44, t45, res);
				live = bic_r(live, t44);
			}
			if any(&live) {
				let t46 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
				let t47 = add_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t5);
				(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t47, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
				let t48 = ix_on(live, t46);
				x6 = ld_u8(a1 as *const u8, t48, 1);
				let t49 = [vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6)];
				let t50: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t49[r]));
				let t51: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t50[r]));
				let t52: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t51[r]));
				let t53: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t52[r]));
				let t54: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t53[r]));
				let t55: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t54[r]));
				let t56 = t55;
				't57: {
					let t58: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], Z)));
					if any(&t58) {
						let t59 = splat(34u32);
						let t60 = i6f2a6b6b49b16ad8(l, lid0, t58, t59, &mut (*x2));
						res = bsl_r(t58, t60, res);
						live = bic_r(live, t58);
					}
					let t61: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(1))));
					if any(&t61) {
						let t62 = i6f2a6b6b49b16ad8(l, lid0, t61, t8, &mut (*x2));
						res = bsl_r(t61, t62, res);
						live = bic_r(live, t61);
					}
					let t63: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(2))));
					if any(&t63) {
						let t64 = splat(10u32);
						let t65 = i6f2a6b6b49b16ad8(l, lid0, t63, t64, &mut (*x2));
						res = bsl_r(t63, t65, res);
						live = bic_r(live, t63);
					}
					let t66: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(3))));
					if any(&t66) {
						let t67 = splat(9u32);
						let t68 = i6f2a6b6b49b16ad8(l, lid0, t66, t67, &mut (*x2));
						res = bsl_r(t66, t68, res);
						live = bic_r(live, t66);
					}
					let t69: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(4))));
					if any(&t69) {
						let t70 = splat(13u32);
						let t71 = i6f2a6b6b49b16ad8(l, lid0, t69, t70, &mut (*x2));
						res = bsl_r(t69, t71, res);
						live = bic_r(live, t69);
					}
					let t72: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(5))));
					if any(&t72) {
						let t73 = idd8dc3748e12ce7d(l, lid0, t72, x0, &mut (*x1));
						x7 = bsl_r(t72, t73, x7);
						let t74 = splat(4294967295u32);
						let t75 = ceq_r(x7, t74);
						let mut t76 = [Z; 8];
						let t77 = and_r(t72, t75);
						let t78 = bic_r(t72, t75);
						{
							t76 = bsl_r(t77, t74, t76);
						}
						if any(&t78) {
							let t79 = i6f2a6b6b49b16ad8(l, lid0, t78, x7, &mut (*x2));
							t76 = bsl_r(t78, t79, t76);
						}
						res = bsl_r(t72, t76, res);
						live = bic_r(live, t72);
					}
					let t80: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t56[r], vdupq_n_u32(6))));
					if any(&t80) {
						let t81 = (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0];
						let t82 = sub_r((*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0], t5);
						(*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t80, t82, (*(core::ptr::addr_of_mut!((*x1)) as *mut [[uint32x4_t; 8]; 1]))[0]);
						let t83 = i6f2a6b6b49b16ad8(l, lid0, t80, t8, &mut (*x2));
						res = bsl_r(t80, t83, res);
						live = bic_r(live, t80);
					}
				}
			}
		}
	}
	res
}

/// `merge_places_items_inner`.
#[inline(never)]
pub(super) unsafe fn icfa3e1b335c2aa2b(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t0 = iota(gid0);
		let t1 = [Z; 8];
		let t2 = cne_r(t0, t1);
		let t3 = and_r(live, t2);
		{
			live = bic_r(live, t3);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t4: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
				if t4 {
					let t5 = i1cf5822ae9a62d6d(l, lid0, live, x9);
					t4 = !(t5);
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t11 = i904b047ac611557b(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

/// `parts_seal`.
#[inline(never)]
pub(super) unsafe fn icfad14f70f956f27(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x2: u32 = 0;
	let mut x4: u32 = 0;
	let mut x6: u32 = 0;
	let mut x5 = [Z; 8];
	let mut x3 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x2 = 1u32;
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = splat(x2);
		let t2 = clt_r(t1, x1);
		t0 = and_r(t0, t2);
		if !(any(&t0)) { break; }
		let t3 = add64(x0, splat64((((336u32).wrapping_add((8u32).wrapping_mul(x2))) as u64)));
		x3 = lda_u64(t3, t0);
		x4 = x2;
		loop {
			// Rounds of one condition: every lane goes on.
			let mut t4 = splat(if ((x4) > (0u32)) { u32::MAX } else { 0 });
			if (((x4) > (0u32))) {
				let t5 = add64(x0, splat64((((336u32).wrapping_add((8u32).wrapping_mul((x4).wrapping_sub(1u32)))) as u64)));
				let t6 = lda_u64(t5, t0);
				t4 = lt64s(x3, t6);
			}
			let t7 = and_r(t4, t0);
			if !(any(&t7)) { break; }
			let t8 = add64(x0, splat64((((336u32).wrapping_add((8u32).wrapping_mul((x4).wrapping_sub(1u32)))) as u64)));
			let t9 = lda_u64(t8, t0);
			let t10 = add64(x0, splat64((((336u32).wrapping_add((8u32).wrapping_mul(x4))) as u64)));
			sta_u64(t10, t0, t9);
			let t11 = x4;
			x4 = (x4).wrapping_sub(1u32);
		}
		let t12 = add64(x0, splat64((((336u32).wrapping_add((8u32).wrapping_mul(x4))) as u64)));
		sta_u64(t12, t0, x3);
		let t13 = and_r(t0, live);
		let t14 = x2;
		x2 = (x2).wrapping_add(1u32);
	}
	let t15 = [Z; 8];
	x5 = t15;
	x6 = 0u32;
	let mut t16 = live;
	loop {
		// Lanes part: each its own rounds.
		let t17 = splat(x6);
		let t18 = clt_r(t17, x1);
		t16 = and_r(t16, t18);
		if !(any(&t16)) { break; }
		let t19 = ceq_r(x5, t15);
		let t20 = add64(x0, splat64((((336u32).wrapping_add((8u32).wrapping_mul(x6))) as u64)));
		let t21 = lda_u64(t20, t16);
		let t22 = splat(1u32);
		let t23 = sub_r(x5, t22);
		let t24 = splat(8u32);
		let t25 = mul_r(t24, t23);
		let t26 = splat(336u32);
		let t27 = add_r(t26, t25);
		let t28: [uint32x4_t; 8] = lo(t27);
		let t29 = add64(x0, cat_w(t28, [Z; 8]));
		let t30 = lda_u64(t29, t16);
		let t31 = ne64(t21, t30);
		let t32 = orr_r(t19, t31);
		let t33 = and_r(t32, t16);
		if any(&t33) {
			let t34 = add64(x0, splat64((((336u32).wrapping_add((8u32).wrapping_mul(x6))) as u64)));
			let t35 = lda_u64(t34, t16);
			let t36 = x5;
			x5 = sub_r(x5, t16);
			let t37 = mul_r(t24, t36);
			let t38 = add_r(t26, t37);
			let t39: [uint32x4_t; 8] = lo(t38);
			let t40 = add64(x0, cat_w(t39, [Z; 8]));
			sta_u64(t40, t16, t35);
		}
		let t41 = and_r(t16, live);
		let t42 = x6;
		x6 = (x6).wrapping_add(1u32);
	}
	let t43 = splat(8u32);
	let t44 = mul_r(t43, x5);
	let t45 = splat(16u32);
	let t46 = add_r(t45, t44);
	let t47 = add64(x0, splat64(320u64));
	let t48 = cat_w(lo(t46), [Z; 8]);
	sta_u64(t47, live, t48);
	let t49 = add64(x0, splat64(328u64));
	let t50 = cat_w(lo(x5), [Z; 8]);
	sta_u64(t49, live, t50);
	res = x5;
	return res;
}

/// `consolidate_seal_inner`.
#[inline(never)]
pub(super) unsafe fn icfd718a7a2103775(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x7, mut x9] = [[Z; 8]; 2];
	let mut x12 = [Z; 16];
	let mut live = splat(u32::MAX);
	x7 = [Z; 8];
	let t0 = (gid0 >> 5);
	x8 = iee8b7f1c84c1c788(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x8).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x8).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x8).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x8).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t1 = splat(32u32);
	let t2 = mul_r(x7, t1);
	let t3 = iota(gid0);
	x9 = sub_r(t3, t2);
	let t4 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = mvn_r(t5);
	let mut t7: [uint32x4_t; 8] = t5;
	if any(&t6) {
		let t8 = i1cf5822ae9a62d6d(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t10 = ia2aa659e5846d98b(l, lid0, live, arg0, arg1, arg2, ((1i32) != 0));
		let t11 = splat64(((arg0) as usize as u64));
		let t12 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = if7427150a26a82ee(l, lid0, live, t11, t12);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32(((t10.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t15, 40);
		let t17 = i07cae3d296f5f096(l, lid0, live, t13, t16);
		let t18 = splat64(((arg0) as usize as u64));
		let t19 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = if7427150a26a82ee(l, lid0, live, t18, t19);
		let t20 = addrs_w(x12, live);
		let t21 = i1a6450ccb336631b(l, lid0, live, (t17.as_ptr() as *const u8), 0u32);
		let t22 = mvn_r(t21);
		let t23 = and_r(live, t22);
		if any(&t23) {
			i4b28e1ec67e4c135(l, lid0, t23, (t10.as_ptr() as *const u8), 0u32, x12);
		}
		let t24 = splat64(((arg0) as usize as u64));
		let t25 = splat((arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t26 = if7427150a26a82ee(l, lid0, live, t24, t25);
		i0eb4801678fe63be(l, lid0, live, (t10.as_ptr() as *const u8), 0u32, (t17.as_ptr() as *const u8), 0u32, x12, t26);
	}
}

/// `item_digest`.
#[inline(never)]
pub(super) unsafe fn icff51f614dce44ca(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x3: u32 = 0;
	let mut x4 = [Z; 8];
	let mut x2 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 16];
	x2 = splat64(2611923443488327891u64);
	x3 = 0u32;
	x4 = i9225d9aea2f3d601(l, lid0, live, x0b, x0i);
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = splat(x3);
		let t2 = clt_r(t1, x4);
		t0 = and_r(t0, t2);
		if !(any(&t0)) { break; }
		let t3 = splat(x3);
		let t4 = i487454d9e1f883d4(l, lid0, t0, x0b, x0i, x1, t3);
		let t5 = splat64(0u64);
		let t6 = i3a185f5d84a3618b(l, lid0, t0, t5, 0u64, x2, t4);
		x2 = bsl_w(t0, t6, x2);
		let t7 = and_r(t0, live);
		let t8 = x3;
		x3 = (x3).wrapping_add(1u32);
	}
	let t9 = splat64(0u64);
	let t10 = splat64(24301u64);
	res = i3a185f5d84a3618b(l, lid0, live, t9, 0u64, x2, t10);
	return res;
}

/// `phase_sketch`.
#[inline(never)]
pub(super) unsafe fn icff7d61a757fa532(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 16], x3: [uint32x4_t; 8], x4: u32, x5: u32, arg8: *const u8, arg8_x7: *const u8, arg5: *const u8) {
	let mut x17: u32 = 0;
	let mut x19: u32 = 0;
	let mut x22: u32 = 0;
	let [mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x18, mut x20, mut x21] = [[Z; 8]; 9];
	let [mut x9, mut x10] = [[Z; 16]; 2];
	let mut live = splat(u32::MAX);
	let t0 = add64(x2, splat64(((((383u32) & (!(63u32)))) as u64)));
	let t1 = splat(84352u32);
	let t2 = mul_r(x3, t1);
	let t3: [uint32x4_t; 8] = lo(t2);
	x9 = add64(t0, cat_w(t3, [Z; 8]));
	let t4 = addrs_w(x9, splat(u32::MAX));
	let t5 = splat64(0u64);
	x10 = t5;
	let t6 = addrs_w(x10, splat(u32::MAX));
	let t7 = splat(4294967295u32);
	x11 = t7;
	let t8 = [Z; 8];
	x12 = t8;
	let t9 = iota(x0i);
	let t10 = ld_u32((x0b).wrapping_add((32u64) as usize) as *const u8, t9, 40);
	let t11 = cne_r(t10, t7);
	if any(&t11) {
		let t12 = ld_u64(x0b as *const u8, t9, 40);
		let t13 = ld_u32((x0b).wrapping_add((32u64) as usize) as *const u8, t9, 40);
		x10 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t12, t13);
		let t14 = addrs_w(x10, splat(u32::MAX));
		let t15 = add64(x10, splat64(336u64));
		let t16: [usize; 32] = core::array::from_fn(|j| t14[j].wrapping_add((336u64) as u64 as usize));
		let t17 = ldj_u64(|j| (t16[j] as *const u8) as *const u8);
		x13 = lo(t17);
		let t18 = splat(216u32);
		let t19 = add_r(x13, t18);
		x14 = i1983d2922802057f(l, lid0, splat(u32::MAX), x10, t19, 1u32);
		let t20 = add_r(x13, t18);
		let t21 = i0b4d1a0b8240c5f7(l, lid0, splat(u32::MAX), x10, t20);
		let t22 = splat(8u32);
		let t23 = mul_r(t22, x3);
		let t24 = cgt_r(t21, t23);
		let mut t25: [uint32x4_t; 8] = t24;
		if any(&t24) {
			let t26 = mul_r(t22, x3);
			let t27 = add_r(x14, t26);
			let t28 = i0b4d1a0b8240c5f7(l, lid0, t24, x10, t27);
			let t29 = cgt_r(t28, t8);
			t25 = bsl_r(t24, t29, t25);
		}
		if any(&t25) {
			let t30 = mul_r(t22, x3);
			let t31 = add_r(x14, t30);
			x11 = i1983d2922802057f(l, lid0, splat(u32::MAX), x10, t31, 1u32);
			let t32 = mul_r(t22, x3);
			let t33 = add_r(x14, t32);
			let t34 = i0b4d1a0b8240c5f7(l, lid0, splat(u32::MAX), x10, t33);
			x12 = add_r(x11, t34);
		}
	}
	let t35 = cne_r(x11, t7);
	if any(&t35) {
		ib0292892afb2e7a1(l, lid0, x9, x10, x11, x12, x4, x5);
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x15 = i21aa605487e56a14(l, lid0, splat(u32::MAX), x1);
	x16 = id9cd7abb8bfde04c(l, lid0, splat(u32::MAX), x1);
	if (((x4) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 31))) {
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t36 = iota(x4);
		let t37 = ceq_r(t36, t8);
		let t38 = and_r(live, t37);
		if any(&t38) {
			i0ae8706c63335b20(l, lid0, t38, x9);
			let t39 = cne_r(x11, t7);
			let t40 = and_r(t38, t39);
			let mut t41: [uint32x4_t; 8] = t39;
			if any(&t40) {
				let t42 = i29458a7eb7d2f591(l, lid0, t40, x9, x10, x11, x12);
				let t43 = mvn_r(t42);
				t41 = bsl_r(t40, t43, t41);
			}
			let t44 = and_r(t41, t38);
			if any(&t44) {
				i0ae8706c63335b20(l, lid0, t38, x9);
			}
			x17 = 0u32;
			x18 = iee18d63e4ba89977(l, lid0, t38, x1, x15);
			loop {
				// Rounds of one condition: every lane goes on.
				let t45 = splat(x17);
				let t46 = clt_r(t45, x18);
				let t47 = and_r(t46, t38);
				if !(any(&t47)) { break; }
				let t48 = splat(x17);
				let t49 = i6b54f6785999debc(l, lid0, t38, x1, x15, t48, x3);
				i243947473c052255(l, lid0, t38, x9, t49, 1u64);
				let t50 = x17;
				x17 = (x17).wrapping_add(1u32);
			}
			x19 = 0u32;
			x20 = iee18d63e4ba89977(l, lid0, t38, x1, x16);
			loop {
				// Rounds of one condition: every lane goes on.
				let t51 = splat(x19);
				let t52 = clt_r(t51, x20);
				let t53 = and_r(t52, t38);
				if !(any(&t53)) { break; }
				let t54 = ix_on(t38, t9);
				let t55 = ld_u64(x0b as *const u8, t54, 40);
				let t56 = ix_on(t38, t9);
				let t57 = ld_u32((x0b).wrapping_add((32u64) as usize) as *const u8, t56, 40);
				let t58 = splat(x19);
				let t59 = splat(1u32);
				let t60 = i6b54f6785999debc(l, lid0, t38, x1, x16, t58, t59);
				let t61: [uint32x4_t; 8] = lo(t60);
				let t62 = i6bbbc0db070e134c(l, lid0, t38, t55, t57, t61, x3);
				i7554c79c63aa5c56(l, lid0, t38, x9, t62, 1u64);
				let t63 = x19;
				x19 = (x19).wrapping_add(1u32);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x21 = i785da03a82cb4a9a(l, lid0, x9, t5, 0u32, x4, x5, arg8);
	if (((x4) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 31))) {
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t64 = iota(x4);
		let t65 = ceq_r(t64, t8);
		let t66 = and_r(live, t65);
		{
			let t67 = splat(8u32);
			let t68 = i97468fdabc6304b3(l, lid0, t66, arg5, 1u32, x21, t67);
			let t69 = bits(&t66);
			if t69 != 0 {
			    let j = 31 - t69.leading_zeros() as usize;
			    (arg8_x7.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t68)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x22 = (arg8_x7.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	if ((x22) == (4294967295u32)) {
		return;
	}
	let t70 = i785da03a82cb4a9a(l, lid0, x9, x1, x22, x4, x5, arg8);
	if (((x4) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 31))) {
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t71 = iota(x4);
		let t72 = ceq_r(t71, t8);
		let t73 = and_r(live, t72);
		{
			let t74 = splat(216u32);
			let t75 = add_r(x15, t74);
			let t76 = i1983d2922802057f(l, lid0, t73, x1, t75, 1u32);
			let t77 = splat(8u32);
			let t78 = mul_r(t77, x3);
			let t79 = add_r(t76, t78);
			let t80 = splat(x22);
			i4dd4f7cf869276c5(l, lid0, t73, x1, t79, t80, x21, 1u32);
		}
	}
}

/// `consolidate_sort_items_inner`.
#[inline(never)]
pub(super) unsafe fn id027e0331bc5638e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t0 = iota(gid0);
		let t1 = [Z; 8];
		let t2 = cne_r(t0, t1);
		let t3 = and_r(live, t2);
		{
			live = bic_r(live, t3);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t4: bool = (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
				if t4 {
					let t5 = i1cf5822ae9a62d6d(l, lid0, live, x9);
					t4 = !(t5);
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t11 = i4dc29a5f74f93367(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(31);
					let t13 = words8(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			ia8785de5dfb9ce94(l, lid0, live, arg5, x3);
		}
	}
}

/// `phase_pstarts`.
#[inline(never)]
pub(super) unsafe fn id05829dc9a0ba78f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = [Z; 8];
	let t1 = ceq_r(x2, t0);
	let t2 = bic_r(live, t1);
	let mut t3: [uint32x4_t; 8] = t1;
	if any(&t2) {
		let t4 = i02d40f6c9d289294(l, lid0, t2, x0b, x0i, x1b, x1i, x2);
		let t5 = splat(1u32);
		let t6 = sub_r(x2, t5);
		let t7 = i02d40f6c9d289294(l, lid0, t2, x0b, x0i, x1b, x1i, t6);
		let t8 = ne64(t4, t7);
		t3 = bsl_r(t2, t8, t3);
	}
	let mut t9 = [Z; 8];
	let t10 = and_r(live, t3);
	let t11 = bic_r(live, t3);
	{
		let t12 = splat(1u32);
		t9 = bsl_r(t10, t12, t9);
	}
	{
		t9 = bsl_r(t11, t0, t9);
	}
	let t13 = iota(x1i);
	let t14 = ix_on(live, t13);
	let t15 = ld_u64(x1b as *const u8, t14, 64);
	let t16 = ix_on(live, t13);
	let t17 = ld_u32((x1b).wrapping_add((52u64) as usize) as *const u8, t16, 64);
	let t18 = splat(4u32);
	let t19 = mul_r(t18, x2);
	let t20 = add_r(t17, t19);
	let t21: [uint32x4_t; 8] = lo(t20);
	let t22 = add64(t15, cat_w(t21, [Z; 8]));
	sta_u32(t22, live, t9);
}

/// `rel_own`.
#[inline(always)]
pub(super) unsafe fn id08217066e958d43(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut live = k;
	let mut res = [Z; 16];
	let t0 = splat(40u32);
	let t1 = add_r(x1, t0);
	let t2 = cat_w(lo(t1), [Z; 8]);
	res = ibd2d83a3aa1845a5(l, lid0, live, x0, t2, x2, x3);
	return res;
}

/// `k0_pass_stmts_inner`.
#[inline(never)]
pub(super) unsafe fn id08c491a60f343ed(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let [mut x11, mut x13, mut x18, mut x19, mut x20, mut x23, mut x26, mut x27_0, mut x27_4] = [[Z; 8]; 9];
	let [mut x15, mut x16, mut x17] = [[Z; 16]; 3];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x11 = t0;
	x12 = iee8b7f1c84c1c788(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x12).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x12).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t1 = splat(x8);
	x13 = sub_r(t1, x11);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = and_r(live, t3);
		{
			let t5 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = bic_r(t4, t6);
			let mut t8: [uint32x4_t; 8] = t6;
			if any(&t7) {
				let t9 = i1cf5822ae9a62d6d(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = [Z; 8];
			let t12 = and_r(t4, t8);
			let t13 = bic_r(t4, t8);
			{
				let t14 = splat(1u32);
				t11 = bsl_r(t12, t14, t11);
			}
			{
				t11 = bsl_r(t13, t0, t11);
			}
			let t15 = bits(&t4);
			if t15 != 0 {
			    let j = 31 - t15.leading_zeros() as usize;
			    (arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t11)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x14 = (((arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = splat64(((arg0) as usize as u64));
	let t17 = splat((arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x15 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t16, t17);
	let t18 = addrs_w(x15, splat(u32::MAX));
	x16 = i260a9cb7e7e91b08(l, lid0, splat(u32::MAX), arg0, arg2);
	let t19 = addrs_w(x16, splat(u32::MAX));
	let t20 = splat64(((arg0) as usize as u64));
	let t21 = splat((arg1.wrapping_add((13u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t20, t21);
	let t22 = addrs_w(x17, splat(u32::MAX));
	x18 = ifa3c062e7d5a68c9(l, lid0, splat(u32::MAX), x16);
	x19 = i394eac75ede6698c(l, lid0, splat(u32::MAX), x15, x18);
	let t23 = i3ca098e3b64bf091(l, lid0, splat(u32::MAX), x18);
	let t24 = cgt_r(x19, t0);
	let mut t25 = [Z; 8];
	let t26 = mvn_r(t24);
	{
		t25 = bsl_r(t24, x19, t25);
	}
	{
		let t27 = splat(1u32);
		t25 = bsl_r(t26, t27, t25);
	}
	let t28 = splat(40u32);
	let t29 = mul_r(t28, t25);
	let t30 = add_r(t23, t29);
	let t31 = cat_w(lo(t30), [Z; 8]);
	let t32 = i47f73af11e5c728b(l, lid0, splat(u32::MAX), arg5, 2u32, t31);
	if !(t32) {
		return;
	}
	x20 = t0;
	x21 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t33 = splat(x21);
		let t34 = clt_r(t33, x13);
		if !(any(&t34)) { break; }
		let t35 = add64(x15, splat64((((400u32).wrapping_add((4u32).wrapping_mul(x21))) as u64)));
		let t36: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add(((((400u32).wrapping_add((4u32).wrapping_mul(x21))) as u64)) as u64 as usize));
		let t37 = ldj_u32(|j| (t36[j] as *const u8) as *const u8);
		x20 = add_r(x20, t37);
		let t38 = x21;
		x21 = (x21).wrapping_add(1u32);
	}
	let t39 = icdd31180e52d8fa3(l, lid0, splat(u32::MAX), arg0, x16, x17, x13);
	x23 = i98000ec6418ffc60(l, lid0, splat(u32::MAX), arg0, x16, x13);
	x24 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t40 = splat(x24);
		let t41 = clt_r(t40, x23);
		if !(any(&t41)) { break; }
		x25 = x9.wrapping_add(x24);
		let t42 = iota(x25);
		let t43 = clt_r(t42, x23);
		let mut t44: [uint32x4_t; 8] = t43;
		if any(&t43) {
			let t45 = iota(0u32);
			let t46: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t45[r], vdupq_n_u32(168)));
			let t47: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t45[r], vdupq_n_u32(168)));
			let t48 = cat_w(lo(t46), lo(t47));
			let t49 = add64(splat64((((t39.as_ptr() as *const u8)) as usize as u64)), t48);
			let t50 = cat_w(lo(t49), hi(t49));
			let t51 = ifdf6f5c18983262b(l, lid0, t43, t50, t42);
			t44 = bsl_r(t43, t51, t44);
		}
		x26 = t44;
		let mut t52 = [Z; 8];
		let t53 = mvn_r(x26);
		{
			let t54 = splat(1u32);
			t52 = bsl_r(x26, t54, t52);
		}
		{
			t52 = bsl_r(t53, t0, t52);
		}
		let t55 = i43b6a1ad53b56a4d(l, lid0, splat(u32::MAX), t52, x9, x10, arg8);
		let t56 = iota(0u32);
		x27_0 = ld_u32((t55.as_ptr() as *const u8) as *const u8, t56, 8);
		x27_4 = ld_u32((t55.as_ptr() as *const u8).wrapping_add(4) as *const u8, t56, 8);
		{
			let t57 = i3ca098e3b64bf091(l, lid0, x26, x18);
			let t58 = i394eac75ede6698c(l, lid0, x26, x15, x18);
			let t59 = splat(32u32);
			let t60 = mul_r(t59, t58);
			let t61 = add_r(t57, t60);
			let t62 = add_r(x20, x27_0);
			let t63 = splat(2u32);
			let t64 = mul_r(t63, t62);
			let t65 = add_r(t64, t0);
			let t66 = splat(4u32);
			let t67 = mul_r(t66, t65);
			let t68 = add_r(t61, t67);
			let t69: [uint32x4_t; 8] = lo(t68);
			let t70 = add64(x15, cat_w(t69, [Z; 8]));
			sta_u32(t70, x26, x13);
			let t71 = i3ca098e3b64bf091(l, lid0, x26, x18);
			let t72 = i394eac75ede6698c(l, lid0, x26, x15, x18);
			let t73 = mul_r(t59, t72);
			let t74 = add_r(t71, t73);
			let t75 = add_r(x20, x27_0);
			let t76 = mul_r(t63, t75);
			let t77 = splat(1u32);
			let t78 = add_r(t76, t77);
			let t79 = mul_r(t66, t78);
			let t80 = add_r(t74, t79);
			let t81: [uint32x4_t; 8] = lo(t80);
			let t82 = add64(x15, cat_w(t81, [Z; 8]));
			sta_u32(t82, x26, t42);
		}
		x20 = add_r(x20, x27_4);
		x24 = (x24).wrapping_add(x10);
	}
}


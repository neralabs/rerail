//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `change_rows_change_items_inner`.
#[inline(never)]
pub(super) unsafe fn i3cb99accfd62169e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = [Z; 8];
	let mut live = splat(u32::MAX);
	if false {
		x7 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
			x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			let mut t0 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
			if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
				let t1 = splat64(((x9) as usize as u64));
				let t2 = i1a84ecdfbff114bd(l, lid0, splat(u32::MAX), t1);
				t0 = mvn_r(t2);
			}
			x10 = t0;
			if any(&x10) {
				(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
			}
			let mut t3 = [Z; 8];
			let t4 = mvn_r(x10);
			if any(&x10) {
				let t5: [uint32x4_t; 8];
				let t6 = bits(&x10);
				if t6.count_ones() <= 2 {
					let mut t7 = [0u32; 32];
					let mut t8 = t6;
					while t8 != 0 {
						let j = t8.trailing_zeros() as usize;
						t8 &= t8 - 1;
						let t9: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t10: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t11: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t12: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t13 = i2c3a5325d44b9233(l, lid0, splat(u32::MAX), arg0, t9, t10, x3, t11, t12);
						t7[j] = t13;
					}
					t5 = regs8(t7);
				} else {
					let t14: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t15: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t16: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t17: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t18 = i2c3a5325d44b9233(l, lid0, x10, arg0, t14, t15, x3, t16, t17);
					t5 = splat(t18);
				}
				t3 = bsl_r(x10, t5, t3);
			}
			{
				let t19 = [Z; 8];
				t3 = bsl_r(t4, t19, t3);
			}
			ib0c3144fc9ed2ef8(l, lid0, splat(u32::MAX), x8, x3, t3);
			let t20 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		icbae370a857e0639(l, lid0, splat(u32::MAX), arg5, x3);
	} else if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t21 = iota(gid0);
		let t22 = [Z; 8];
		let t23 = cne_r(t21, t22);
		let t24 = and_r(live, t23);
		{
			live = bic_r(live, t24);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t25 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t26 = splat64(((x9) as usize as u64));
					let t27 = i1a84ecdfbff114bd(l, lid0, live, t26);
					t25 = mvn_r(t27);
				}
				x10 = t25;
				let t28 = and_r(x10, live);
				if any(&t28) {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let mut t29 = [Z; 8];
				let t30 = and_r(live, x10);
				let t31 = bic_r(live, x10);
				if any(&t30) {
					let t32: [uint32x4_t; 8];
					let t33 = bits(&t30);
					if t33.count_ones() <= 2 {
						let mut t34 = [0u32; 32];
						let mut t35 = t33;
						while t35 != 0 {
							let j = t35.trailing_zeros() as usize;
							t35 &= t35 - 1;
							let t36: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
							let t37: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
							let t38: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t39: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t40 = i2c3a5325d44b9233(l, lid0, splat(u32::MAX), arg0, t36, t37, x3, t38, t39);
							t34[j] = t40;
						}
						t32 = regs8(t34);
					} else {
						let t41: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t42: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t43: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t44: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t45 = i2c3a5325d44b9233(l, lid0, t30, arg0, t41, t42, x3, t43, t44);
						t32 = splat(t45);
					}
					t29 = bsl_r(t30, t32, t29);
				}
				{
					t29 = bsl_r(t31, t22, t29);
				}
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t29);
				let t46 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			icbae370a857e0639(l, lid0, live, arg5, x3);
		}
	}
}

/// `layer_kills`.
#[inline(never)]
pub(super) unsafe fn i3ccc428766c0a165(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [[Z; 8]; 6];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = ib2726b959b786bfe(l, lid0, live, x0b, x0i, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = and_r(live, t1);
	{
		let t3 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t4 = iota(x0i);
		let t5 = ix_on(live, t4);
		let t6 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t5, 64);
		let t7 = i37fe9192d745a96a(l, lid0, live, t6);
		let t8 = ix_on(live, t4);
		let t9 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t8, 64);
		let t10 = splat(5u32);
		let t11 = i541d022b206bafb5(l, lid0, live, t9, x3, t10);
		let t12: [uint32x4_t; 8] = lo(t11);
		x4 = add_r(t7, t12);
		let t13 = ix_on(live, t4);
		let t14 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t13, 64);
		let t15 = splat(3u32);
		let t16 = i541d022b206bafb5(l, lid0, live, t14, x3, t15);
		x5 = lo(t16);
		x6 = x4;
		x7 = add_r(x4, x5);
		let mut t17 = live;
		loop {
			// Lanes part: each its own rounds.
			let t18 = clt_r(x6, x7);
			t17 = and_r(t17, t18);
			if !(any(&t17)) { break; }
			let t19 = add_r(x6, x7);
			x8 = core::array::from_fn(|r| vshlq_u32(t19[r], vdupq_n_s32(-1)));
			let t20 = ix_on(t17, t4);
			let t21 = ld_u64((x0b).wrapping_add((56u64) as usize) as *const u8, t20, 64);
			i54d201653c56da02(l, lid0, t17, t21, 1u32);
			let t22 = ix_on(t17, t4);
			let t23 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t22, 64);
			let t24 = splat(1u32);
			let t25 = i541d022b206bafb5(l, lid0, t17, t23, x8, t24);
			let t26: [uint32x4_t; 8] = lo(t25);
			let t27 = clt_r(t26, x2);
			let t28 = and_r(t17, t27);
			{
				let t29 = add_r(x8, t24);
				x6 = bsl_r(t28, t29, x6);
			}
			let t30 = bic_r(t17, t27);
			{
				x7 = bsl_r(t30, x8, x7);
			}
		}
		let t31 = add_r(x4, x5);
		let t32 = clt_r(x6, t31);
		let t33 = and_r(live, t32);
		let mut t34: [uint32x4_t; 8] = t32;
		if any(&t33) {
			let t35 = ix_on(t33, t4);
			let t36 = ld_u64((x0b).wrapping_add((16u64) as usize) as *const u8, t35, 64);
			let t37 = splat(1u32);
			let t38 = i541d022b206bafb5(l, lid0, t33, t36, x6, t37);
			let t39: [uint32x4_t; 8] = lo(t38);
			let t40 = ceq_r(t39, x2);
			t34 = bsl_r(t33, t40, t34);
		}
		res = bsl_r(live, t34, res);
		live = bic_r(live, live);
	}
	res
}

/// `cache_index_one`.
#[inline(never)]
pub(super) unsafe fn i3cdb25f3f3ce213e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) {
	let mut x5: [[uint32x4_t; 8]; 4] = [[Z; 8]; 4];
	let mut x6: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x7] = [[Z; 8]; 4];
	let mut live = k;
	if !any(&live) { return; }
	x2 = i957dd3e86c77cd55(l, lid0, live, x0);
	x3 = i8d3a53570ff4dfc9(l, lid0, live, x0);
	let t0 = splat(4u32);
	let t1 = add_r(x1, t0);
	let t2: [uint32x4_t; 8] = lo(t1);
	let t3 = add64(x0, cat_w(t2, [Z; 8]));
	x4 = lda_u32(t3, live);
	x6 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x6) < (4u32))) { break; }
		let t4 = i8150f7a37d234bd7(l, lid0, live, x0, x1, x6);
		let t5 = ((((x6) as u64)).wrapping_mul(4u64)) as usize / 4;
		x5[t5] = bsl_r(live, t4, x5[t5]);
		let t6 = x6;
		x6 = (x6).wrapping_add(1u32);
	}
	let t7: [uint32x4_t; 8] = lo(x1);
	let t8 = add64(x0, cat_w(t7, [Z; 8]));
	let t9 = lda_u32(t8, live);
	let t10 = i5bae7529bb81267d(l, lid0, live, t9, x4, &mut x5);
	let t11 = splat(1u32);
	let t12 = sub_r(x2, t11);
	x7 = and_r(t10, t12);
	let mut t13 = live;
	loop {
		let t14 = bits(&t13);
		if t14.count_ones() <= 2 {
			let mut t15 = t14;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = words16(x0);
				let mut x0_j: *const u8 = (((t16[32 + j] as u64) << 32 | t16[j] as u64) as usize as *const u8);
				let t17 = words8(x2);
				let mut x2_j: u32 = t17[j];
				let t18 = words8(x3);
				let mut x3_j: u32 = t18[j];
				let t19 = words8(x7);
				let mut x7_j: u32 = t19[j];
				loop {
					if !((((x0_j.wrapping_add((((x3_j).wrapping_add((4u32).wrapping_mul(x7_j))) as u64) as usize) as *const u32).read_unaligned()) != (0u32))) { break; }
					x7_j = (((x7_j).wrapping_add(1u32)) & ((x2_j).wrapping_sub(1u32)));
				}
				let mut t20 = words8(x7);
				t20[j] = x7_j as u32;
				x7 = regs8(t20);
			}
			break;
		}
		// Lanes part: each its own rounds.
		let t21 = mul_r(t0, x7);
		let t22 = add_r(x3, t21);
		let t23: [uint32x4_t; 8] = lo(t22);
		let t24 = add64(x0, cat_w(t23, [Z; 8]));
		let t25 = lda_u32(t24, t13);
		let t26 = [Z; 8];
		let t27 = cne_r(t25, t26);
		t13 = and_r(t13, t27);
		if !(any(&t13)) { break; }
		let t28 = add_r(x7, t11);
		let t29 = sub_r(x2, t11);
		let t30 = and_r(t28, t29);
		x7 = bsl_r(t13, t30, x7);
	}
	let t31 = mul_r(t0, x7);
	let t32 = add_r(x3, t31);
	let t33: [uint32x4_t; 8] = lo(t32);
	let t34 = add64(x0, cat_w(t33, [Z; 8]));
	sta_u32(t34, live, x1);
	let t35 = add64(x0, splat64(368u64));
	let t36 = lda_u64(t35, live);
	let t37 = add64(t36, splat64(1u64));
	let t38 = add64(x0, splat64(368u64));
	sta_u64(t38, live, t37);
}

/// `rr_next`.
#[inline(never)]
pub(super) unsafe fn i3d52022d1a64dcbf(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x3 = [Z; 8];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(8u64));
	let t1 = lda_u64(t0, live);
	let t2 = add64(x0, splat64(32u64));
	x3 = i332228072c1af934(l, lid0, live, t1, t2, x2);
	let t3 = add64(x0, splat64(8u64));
	let t4 = lda_u64(t3, live);
	let t5 = add64(x0, splat64(32u64));
	let t6 = i332228072c1af934(l, lid0, live, t4, t5, x1);
	let t7 = clt_r(x3, t6);
	let mut t8 = [Z; 8];
	let t9 = and_r(live, t7);
	let t10 = bic_r(live, t7);
	{
		t8 = bsl_r(t9, x3, t8);
	}
	{
		let t11 = splat(4294967295u32);
		t8 = bsl_r(t10, t11, t8);
	}
	res = t8;
	return res;
}

/// `ord_of`.
#[inline(never)]
pub(super) unsafe fn i3d60db828b02a516(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: [uint32x4_t; 16], x2: [uint32x4_t; 16]) -> [[u8; 128]; 32] {
	let mut x5 = [[0u8; 128]; 32];
	let mut x6: u32 = 0;
	let [mut x3_8, mut x3_12] = [[Z; 8]; 2];
	let [mut x4, mut x3_0] = [[Z; 16]; 2];
	let mut live = k;
	let mut res: [[u8; 128]; 32] = [[0u8; 128]; 32];
	if !any(&live) { return res; }
	x3_0 = lda_u64(x2, live);
	let t0 = add64(x2, splat64(8u64));
	x3_8 = lda_u32(t0, live);
	let t1 = add64(x2, splat64(12u64));
	x3_12 = lda_u32(t1, live);
	let t2 = add64(x1, splat64((1u64).wrapping_mul(4u64)));
	let t3 = lda_u32(t2, live);
	let t4 = splat64(((arg0) as usize as u64));
	x4 = if7427150a26a82ee(l, lid0, live, t4, t3);
	let t5 = addrs_w(x4, live);
	let t6 = add64(x1, splat64((0u64).wrapping_mul(4u64)));
	let t7 = lda_u32(t6, live);
	let t8 = splat64(((arg0) as usize as u64));
	let t9 = i6521578ba54439a8(l, lid0, live, t8, t7);
	let t10 = words8(live);
	for j in 0..32 { if t10[j] != 0 { core::ptr::copy(((t9.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(64)), ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(128)) as *mut u8, 64); } }
	let t11 = iota(0u32);
	let t12 = words8(t11);
	stj_u32(live, x3_8, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((80u64) as usize) as *mut u8).add(t12[j] as usize * 128));
	x6 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		if !(((x6) < (4u32))) { break; }
		let t13 = splat(x6);
		let t14 = clt_r(t13, x3_8);
		let mut t15 = [Z; 8];
		let t16 = and_r(live, t14);
		let t17 = bic_r(live, t14);
		{
			let t18 = shr64(x3_0, (((((16u32).wrapping_mul(x6)) as u64)) as u32));
			let t19: [uint32x4_t; 8] = lo(t18);
			let t20 = splat(65535u32);
			let t21 = and_r(t19, t20);
			t15 = bsl_r(t16, t21, t15);
		}
		{
			let t22 = [Z; 8];
			t15 = bsl_r(t17, t22, t15);
		}
		let t23 = words8(t11);
		stj_u32(live, t15, |j| ((((x5.as_mut_ptr() as *const u8)).wrapping_add((64u64) as usize)).wrapping_add(((((x6) as u64)).wrapping_mul(4u64)) as usize) as *mut u8).add(t23[j] as usize * 128));
		let t24 = x6;
		x6 = (x6).wrapping_add(1u32);
	}
	let t25 = words8(t11);
	stj_u32(live, x3_12, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((88u64) as usize) as *mut u8).add(t25[j] as usize * 128));
	let t26 = i07d524679f94694a(l, lid0, live, x4, x3_12, (x5.as_mut_ptr() as *const u8), 0u32);
	let t27 = splat(4294967295u32);
	let t28 = cne_r(t26, t27);
	let t29: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t28[r]));
	let t30 = words8(t11);
	stj_u8(live, t29, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((120u64) as usize) as *mut u8).add(t30[j] as usize * 128));
	let t31 = ix_on(live, t11);
	let t32 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t31, 128);
	let t33 = ix_on(live, t11);
	let t34 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((32u64) as usize) as *const u8, t33, 128);
	let t35 = sub_r(t32, t34);
	let t36 = words8(t11);
	stj_u32(live, t35, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((92u64) as usize) as *mut u8).add(t36[j] as usize * 128));
	let t37 = ix_on(live, t11);
	let t38 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((92u64) as usize) as *const u8, t37, 128);
	let t39 = splat(64u32);
	let t40 = add_r(t38, t39);
	let t41 = splat(1u32);
	let t42 = sub_r(t40, t41);
	let t43: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t42[r], vdupq_n_s32(-6)));
	let t44 = words8(t11);
	stj_u32(live, t43, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((96u64) as usize) as *mut u8).add(t44[j] as usize * 128));
	let t45 = add64(x4, splat64(352u64));
	let t46: [usize; 32] = core::array::from_fn(|j| t5[j].wrapping_add((352u64) as u64 as usize));
	let t47 = ldj_u64(|j| (t46[j] as *const u8) as *const u8);
	let t48: [uint32x4_t; 8] = lo(t47);
	let t49 = splat(384u32);
	let t50 = add_r(t49, t48);
	let t51 = words8(t11);
	stj_u32(live, t50, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((100u64) as usize) as *mut u8).add(t51[j] as usize * 128));
	let t52 = ix_on(live, t11);
	let t53 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((100u64) as usize) as *const u8, t52, 128);
	let t54 = splat(32u32);
	let t55 = add_r(t53, t54);
	let t56 = words8(t11);
	stj_u32(live, t55, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((104u64) as usize) as *mut u8).add(t56[j] as usize * 128));
	let t57 = ix_on(live, t11);
	let t58 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((104u64) as usize) as *const u8, t57, 128);
	let t59 = ix_on(live, t11);
	let t60 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((92u64) as usize) as *const u8, t59, 128);
	let t61 = splat(4u32);
	let t62 = mul_r(t61, t60);
	let t63 = splat(7u32);
	let t64 = add_r(t62, t63);
	let t65 = splat(!(7u32));
	let t66 = and_r(t64, t65);
	let t67 = add_r(t58, t66);
	let t68 = words8(t11);
	stj_u32(live, t67, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((108u64) as usize) as *mut u8).add(t68[j] as usize * 128));
	let t69 = ix_on(live, t11);
	let t70 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((108u64) as usize) as *const u8, t69, 128);
	let t71 = ix_on(live, t11);
	let t72 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((96u64) as usize) as *const u8, t71, 128);
	let t73 = splat(8u32);
	let t74 = mul_r(t73, t72);
	let t75 = add_r(t70, t74);
	let t76 = words8(t11);
	stj_u32(live, t75, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((112u64) as usize) as *mut u8).add(t76[j] as usize * 128));
	let t77 = ix_on(live, t11);
	let t78 = ld_u32(((x5.as_mut_ptr() as *const u8)).wrapping_add((112u64) as usize) as *const u8, t77, 128);
	let t79 = splat(16u32);
	let t80 = add_r(t78, t79);
	let t81 = words8(t11);
	stj_u32(live, t80, |j| (((x5.as_mut_ptr() as *const u8)).wrapping_add((116u64) as usize) as *mut u8).add(t81[j] as usize * 128));
	for j in 0..32 { { res[j] = (((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(128)) as *const [u8; 128]).read_unaligned(); } }
	return res;
}

/// `ord_rank`.
#[inline(never)]
pub(super) unsafe fn i3d7115bf45e6ef4f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
			let t13 = i991c7121074bb33b(l, lid0, t11, x0b, x0i, x6, x2);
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

/// `cache_find`.
#[inline(never)]
pub(super) unsafe fn i3e558069f4f5f7f3(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let [mut x4, mut x5, mut x6, mut x7] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x4 = i957dd3e86c77cd55(l, lid0, live, x0);
	let t0 = [Z; 8];
	let t1 = ceq_r(x4, t0);
	let t2 = and_r(live, t1);
	{
		let t3 = splat(4294967295u32);
		res = bsl_r(t2, t3, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		x5 = i8d3a53570ff4dfc9(l, lid0, live, x0);
		let t4 = i76cba35325795282(l, lid0, live, x1, x2, x3);
		let t5 = splat(1u32);
		let t6 = sub_r(x4, t5);
		x6 = and_r(t4, t6);
		let mut t7 = live;
		loop {
			// Lanes part: each its own rounds.
			let t8 = splat(if true { u32::MAX } else { 0 });
			t7 = and_r(t7, t8);
			if !(any(&t7)) { break; }
			let t9 = splat(4u32);
			let t10 = mul_r(t9, x6);
			let t11 = add_r(x5, t10);
			let t12: [uint32x4_t; 8] = lo(t11);
			let t13 = add64(x0, cat_w(t12, [Z; 8]));
			x7 = lda_u32(t13, t7);
			let t14 = ceq_r(x7, t0);
			let t15 = and_r(t7, t14);
			{
				let t16 = splat(4294967295u32);
				res = bsl_r(t15, t16, res);
				live = bic_r(live, t15);
			}
			let t17 = and_r(t7, live);
			if any(&t17) {
				let t18 = i47985443d136476e(l, lid0, t17, x0, x7, x1, x2, x3);
				let t19 = and_r(t17, t18);
				{
					res = bsl_r(t19, x7, res);
					live = bic_r(live, t19);
				}
			}
			let t20 = and_r(t7, live);
			let t21 = add_r(x6, t5);
			let t22 = sub_r(x4, t5);
			x6 = and_r(t21, t22);
			t7 = and_r(t7, live);
		}
	}
	res
}

/// `ukl_stc_u64`.
#[inline(never)]
pub(super) unsafe fn i3ee85fc081a2b821(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 16]) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = add64(x0, x1);
	let t1 = splat(7u32);
	let t2 = and_r(lo(t0), t1);
	let t3 = [Z; 8];
	let t4 = ceq_r(t2, t3);
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if ((1i32) != 0) { u32::MAX } else { 0 }), t4[r]));
	let t6 = and_r(live, t5);
	{
		let t7 = add64(x0, x1);
		sta_u64(t7, t6, x2);
	}
	let t8 = bic_r(live, t5);
	{
		i7ef8f07abe801c6f(l, lid0, t8, x0, x1, x2, 64u32);
	}
}

/// `clif_col_get`.
#[inline(never)]
pub(super) unsafe fn i3f44816b75063b16(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x27: u64 = 0;
	let mut x58: u32 = 0;
	let mut x59: u32 = 0;
	let [mut x5, mut x6, mut x12, mut x14, mut x18, mut x19, mut x20, mut x42, mut x45, mut x48, mut x49, mut x50, mut x52, mut x57, mut x60, mut x61, mut x62, mut x63, mut x64, mut x68, mut x69, mut x70, mut x71, mut x72, mut x73, mut x74, mut x75, mut x79] = [[Z; 8]; 28];
	let [mut x4, mut x7, mut x8, mut x9, mut x10, mut x11, mut x13, mut x15, mut x16, mut x17, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34, mut x35, mut x36, mut x37, mut x38, mut x39, mut x40, mut x41, mut x43, mut x44, mut x46, mut x47, mut x51, mut x53, mut x54, mut x55, mut x56, mut x65, mut x66, mut x67, mut x76, mut x77, mut x78, mut x80, mut x81, mut x82, mut x83, mut x84, mut x85, mut x86, mut x87, mut x88] = [[Z; 16]; 54];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	x4 = t0;
	let t1 = [Z; 8];
	x5 = t1;
	x6 = t1;
	x7 = t0;
	x8 = t0;
	x9 = t0;
	x10 = t0;
	x11 = t0;
	x12 = t1;
	x13 = t0;
	x14 = t1;
	x15 = t0;
	x16 = t0;
	x17 = t0;
	x18 = t1;
	x19 = t1;
	x20 = t1;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x21 = cat_w(lo(x5), [Z; 8]);
	x22 = cat_w(lo(x6), [Z; 8]);
	let t2: [uint32x4_t; 8] = lo(x21);
	let t3 = splat(63u32);
	let t4 = and_r(t2, t3);
	let t5: [uint32x4_t; 8] = lo(t4);
	x23 = shrv64(x22, t5);
	x24 = add64(x23, splat64(1u64));
	let t6 = i9dbcb51de1196870(l, lid0, live, x24);
	x25 = cat_w(lo(t6), [Z; 8]);
	x26 = sub64(splat64(63u64), x25);
	x27 = 1u64;
	let t7: [uint32x4_t; 8] = lo(x26);
	let t8 = and_r(t7, t3);
	let t9: [uint32x4_t; 8] = lo(t8);
	x28 = shlv64(splat64(x27), t9);
	x29 = add64(x28, splat64(18446744073709551615u64));
	let t10: [uint32x4_t; 8] = lo(x21);
	let t11 = and_r(t10, t3);
	let t12: [uint32x4_t; 8] = lo(t11);
	x30 = shlv64(x29, t12);
	x31 = sub64(x22, x30);
	x32 = add64(x21, x26);
	x33 = add64(x32, splat64(18446744073709551614u64));
	let t13: [uint32x4_t; 8] = lo(x33);
	let t14 = and_r(t13, t3);
	let t15: [uint32x4_t; 8] = lo(t14);
	x34 = shrv64(x31, t15);
	x35 = shl64(x26, ((2u64) as u32));
	x36 = add64(x35, x34);
	let t16: [uint32x4_t; 8] = lo(x33);
	let t17 = and_r(t16, t3);
	let t18: [uint32x4_t; 8] = lo(t17);
	x37 = shlv64(splat64(x27), t18);
	x38 = add64(x37, splat64(18446744073709551615u64));
	x7 = and_r(x31, x38);
	x39 = shl64(x36, ((3u64) as u32));
	x40 = add64(x4, x39);
	let t19 = add64(x40, splat64(8u64));
	let t20 = add64(x0, t19);
	x8 = lda_u64(t20, live);
	let t21 = splat(1u32);
	let t22 = and_r(lo(x8), t21);
	x41 = cat_w(lo(t22), [Z; 8]);
	let t23 = ne64(x41, splat64(0u64));
	x42 = core::array::from_fn(|r| vshrq_n_u32::<31>(t23[r]));
	let t24 = splat(((0i32) as u32));
	let t25 = cne_r(x42, t24);
	let t26 = and_r(live, t25);
	if any(&t26) {
		x43 = and_r(x8, splat64(18446744073709551614u64));
		x44 = add64(x4, x43);
		x45 = lo(x7);
		x46 = if895a9bd842349f9(l, lid0, t26, x0, x44, x45);
		x47 = x46;
		x9 = bsl_w(t26, x47, x9);
	}
	let t27 = bic_r(live, t25);
	if any(&t27) {
		let t28 = add64(x0, x4);
		x48 = lda_u32(t28, t27);
		let t29 = i8f7e2b042a67635c(l, lid0, t27, x0, x4, x5, x6);
		x10 = bsl_w(t27, t29, x10);
		let t30 = splat(4u32);
		let t31 = ceq_r(x48, t30);
		x49 = core::array::from_fn(|r| vshrq_n_u32::<31>(t31[r]));
		let t32 = cne_r(x49, t24);
		let t33 = and_r(t27, t32);
		if any(&t33) {
			let t34 = add64(x0, x10);
			let t35 = lda_u32(t34, t33);
			x12 = bsl_r(t33, t35, x12);
			let t36 = cat_w(lo(x12), [Z; 8]);
			x13 = bsl_w(t33, t36, x13);
			let t37 = add64(x4, splat64(4u64));
			let t38 = add64(x0, t37);
			let t39 = lda_u32(t38, t33);
			x14 = bsl_r(t33, t39, x14);
			let t40 = ceq_r(x14, t1);
			x50 = core::array::from_fn(|r| vshrq_n_u32::<31>(t40[r]));
			let t41 = cne_r(x50, t24);
			let t42 = and_r(t33, t41);
			if any(&t42) {
				x51 = x13;
				x15 = bsl_w(t42, x51, x15);
			}
			let t43 = bic_r(t33, t41);
			if any(&t43) {
				let t44 = splat(((18446744071562067968u64) as u32));
				let t45 = ceq_r(x14, t44);
				x52 = core::array::from_fn(|r| vshrq_n_u32::<31>(t45[r]));
				let t46 = cne_r(x52, t24);
				let t47 = and_r(t43, t46);
				if any(&t47) {
					x53 = sx64(x12);
					x54 = x53;
					x16 = bsl_w(t47, x54, x16);
				}
				let t48 = bic_r(t43, t46);
				if any(&t48) {
					x55 = sx64(x14);
					x56 = shl64(x55, ((3u64) as u32));
					let t49 = add64(x4, x56);
					x17 = bsl_w(t48, t49, x17);
					let t50 = add64(x0, x17);
					x57 = lda_u32(t50, t48);
					x58 = 0u32;
					x59 = x58;
					x60 = x57;
					let t51 = splat(x59);
					x18 = bsl_r(t48, t51, x18);
					x19 = bsl_r(t48, x60, x19);
					let mut t52 = t48;
					let mut t53 = [Z; 8];
					loop {
						// Lanes part: each its own rounds.
						let t54 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
						t52 = core::array::from_fn(|r| vandq_u32(vbicq_u32(t52[r], t53[r]), t54[r]));
						if !(any(&t52)) { break; }
						let mut t55 = [Z; 8];
						let t56 = clt_r(x18, x19);
						x61 = core::array::from_fn(|r| vshrq_n_u32::<31>(t56[r]));
						let t57 = cne_r(x61, t24);
						let t58 = and_r(t52, t57);
						if any(&t58) {
							x62 = sub_r(x19, x18);
							x63 = core::array::from_fn(|r| vshlq_u32(x62[r], vnegq_s32(vdupq_n_s32(((1u32) & 31) as i32))));
							x64 = add_r(x18, x63);
							x65 = cat_w(lo(x64), [Z; 8]);
							x66 = shl64(x65, ((3u64) as u32));
							x67 = add64(x17, x66);
							let t59 = add64(x67, splat64(8u64));
							let t60 = add64(x0, t59);
							x68 = lda_u32(t60, t58);
							let t61 = cle_r(x68, x6);
							x69 = core::array::from_fn(|r| vshrq_n_u32::<31>(t61[r]));
							x70 = add_r(x64, t21);
							let t62 = cne_r(x69, t24);
							let mut t63 = [Z; 8];
							let t64 = and_r(t58, t62);
							let t65 = bic_r(t58, t62);
							{
								t63 = bsl_r(t64, x70, t63);
							}
							{
								t63 = bsl_r(t65, x18, t63);
							}
							x71 = t63;
							let t66 = cne_r(x69, t24);
							let mut t67 = [Z; 8];
							let t68 = and_r(t58, t66);
							let t69 = bic_r(t58, t66);
							{
								t67 = bsl_r(t68, x19, t67);
							}
							{
								t67 = bsl_r(t69, x64, t67);
							}
							x72 = t67;
							x73 = x71;
							x74 = x72;
							x18 = bsl_r(t58, x73, x18);
							x19 = bsl_r(t58, x74, x19);
							t55 = orr_r(t55, t58);
						}
						let t70 = bic_r(t52, t57);
						if any(&t70) {
							x75 = x18;
							x20 = bsl_r(t70, x75, x20);
							t53 = orr_r(t53, t70);
						}
					}
					let t71 = and_r(t48, live);
					if any(&t71) {
						x76 = cat_w(lo(x20), [Z; 8]);
						x77 = shl64(x76, ((3u64) as u32));
						x78 = add64(x17, x77);
						let t72 = add64(x78, splat64(4u64));
						let t73 = add64(x0, t72);
						x79 = lda_u32(t73, t71);
						x80 = cat_w(lo(x79), [Z; 8]);
						x81 = shl64(x80, ((32u64) as u32));
						x82 = orr_r(x81, x13);
						x83 = x82;
						x16 = bsl_w(t71, x83, x16);
					}
				}
				let t74 = and_r(t43, live);
				if any(&t74) {
					x84 = x16;
					x15 = bsl_w(t74, x84, x15);
				}
			}
			let t75 = and_r(t33, live);
			if any(&t75) {
				x85 = x15;
				x11 = bsl_w(t75, x85, x11);
			}
		}
		let t76 = bic_r(t27, t32);
		if any(&t76) {
			let t77 = add64(x0, x10);
			x86 = lda_u64(t77, t76);
			x87 = x86;
			x11 = bsl_w(t76, x87, x11);
		}
		let t78 = and_r(t27, live);
		if any(&t78) {
			x88 = x11;
			x9 = bsl_w(t78, x88, x9);
		}
	}
	if any(&live) {
		res = bsl_w(live, x9, res);
		live = bic_r(live, live);
	}
	res
}

/// `merge_places_inner`.
#[inline(never)]
pub(super) unsafe fn i3fa22061c3fc961e(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let t0 = splat64(((arg1) as usize as u64));
	let mut arg1_w: [uint32x4_t; 16] = t0;
	let t1 = splat64(((arg2) as usize as u64));
	let mut arg2_w: [uint32x4_t; 16] = t1;
	let t2 = splat64(((arg4) as usize as u64));
	let mut arg4_w: [uint32x4_t; 16] = t2;
	let t3 = splat64(((arg5) as usize as u64));
	let mut arg5_w: [uint32x4_t; 16] = t3;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x14] = [[Z; 8]; 4];
	let mut x12 = [Z; 16];
	let mut live = splat(u32::MAX);
	x7 = [Z; 8];
	let t4 = iota(gid0);
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t4[r], vdupq_n_s32(-5)));
	x8 = ib21ad43f25f07742(l, lid0, arg5_w, x3, t5, &mut x7);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x8, t6);
	{
		live = bic_r(live, t7);
	}
	if any(&live) {
		let t8 = splat(a0);
		let t9 = mul_r(x8, t8);
		let t10: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t9[r]));
		let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t9[r]));
		let t12 = cat_w(t10, t11);
		arg1_w = add64(arg1_w, t12);
		let t13 = addrs_w(arg1_w, live);
		let t14 = splat(a1);
		let t15 = mul_r(x8, t14);
		let t16: [uint32x4_t; 8] = lo(t15);
		arg2_w = add64(arg2_w, cat_w(t16, [Z; 8]));
		let t17 = addrs_w(arg2_w, live);
		let t18 = splat((((107u32) & (!(15u32)))).wrapping_add(192u32));
		let t19 = mul_r(x8, t18);
		let t20: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t19[r]));
		let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t19[r]));
		let t22 = cat_w(t20, t21);
		arg4_w = add64(arg4_w, t22);
		let t23 = addrs_w(arg4_w, live);
		let t24 = splat((((107u32) & (!(15u32)))).wrapping_add(192u32));
		let t25 = mul_r(x8, t24);
		let t26: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t25[r]));
		let t27: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t25[r]));
		let t28 = cat_w(t26, t27);
		arg5_w = add64(arg5_w, t28);
		let t29 = addrs_w(arg5_w, live);
		let t30 = splat(32u32);
		let t31 = mul_r(x7, t30);
		x9 = sub_r(t4, t31);
		let t32 = add64(arg4_w, splat64(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64)));
		let t33: [usize; 32] = core::array::from_fn(|j| t23[j].wrapping_add((((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64)) as u64 as usize));
		let t34 = ldj_u32(|j| (t33[j] as *const u8) as *const u8);
		let t35 = cge_r(x9, t34);
		let t36 = bic_r(live, t35);
		let mut t37: [uint32x4_t; 8] = t35;
		if any(&t36) {
			let t38 = i1a84ecdfbff114bd(l, lid0, t36, arg5_w);
			t37 = bsl_r(t36, t38, t37);
		}
		let t39 = and_r(live, t37);
		{
			live = bic_r(live, t39);
		}
		if any(&live) {
			let t40 = ie7cf7afd1c6d7b43(l, lid0, live, arg0, arg1_w, arg2_w, ((0i32) != 0));
			let t41 = add64(arg1_w, splat64((1u64).wrapping_mul(4u64)));
			let t42: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(((1u64).wrapping_mul(4u64)) as u64 as usize));
			let t43 = ldj_u32(|j| (t42[j] as *const u8) as *const u8);
			let t44 = splat64(((arg0) as usize as u64));
			let t45 = if7427150a26a82ee(l, lid0, live, t44, t43);
			let t46 = iota(0u32);
			let t47 = ix_on(live, t46);
			let t48 = ld_u32(((t40.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t47, 40);
			let t49 = i07cae3d296f5f096(l, lid0, live, t45, t48);
			let t50 = add64(arg1_w, splat64((1u64).wrapping_mul(4u64)));
			let t51: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(((1u64).wrapping_mul(4u64)) as u64 as usize));
			let t52 = ldj_u32(|j| (t51[j] as *const u8) as *const u8);
			let t53 = splat64(((arg0) as usize as u64));
			x12 = if7427150a26a82ee(l, lid0, live, t53, t52);
			let t54 = addrs_w(x12, live);
			let t55 = add64(arg1_w, splat64((2u64).wrapping_mul(4u64)));
			let t56: [usize; 32] = core::array::from_fn(|j| t13[j].wrapping_add(((2u64).wrapping_mul(4u64)) as u64 as usize));
			let t57 = ldj_u32(|j| (t56[j] as *const u8) as *const u8);
			let t58 = splat64(((arg0) as usize as u64));
			let t59 = if7427150a26a82ee(l, lid0, live, t58, t57);
			let t60 = ix_on(live, t46);
			let t61 = ld_u32(((t40.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t60, 40);
			let t62 = i59cad0beffe4ce0c(l, lid0, live, (t40.as_ptr() as *const u8), 0u32);
			let t63 = ix_on(live, t46);
			let t64 = ld_u32((t62.as_ptr() as *const u8) as *const u8, t63, 184);
			let t65 = i700a268a2eaa4296(l, lid0, live, (t49.as_ptr() as *const u8), 0u32);
			let t66 = mul_r(t64, t65);
			let t67 = i543239df0bdaf391(l, lid0, live, t59, t61, t66);
			let t68 = ix_on(live, t46);
			let t69 = ld_u64((t49.as_ptr() as *const u8) as *const u8, t68, 64);
			let t70 = ix_on(live, t46);
			let t71 = ld_u32(((t67.as_ptr() as *const u8)).wrapping_add((24u64) as usize) as *const u8, t70, 40);
			let t72 = ix_on(live, t46);
			let t73 = ld_u32(((t67.as_ptr() as *const u8)).wrapping_add((28u64) as usize) as *const u8, t72, 40);
			x14 = i2f55bcabb67d7702(l, lid0, live, t69, t30, t71, t73);
			let t74 = i8f5c2dc3a8947b95(l, lid0, live, (t49.as_ptr() as *const u8), 0u32);
			let t75 = clt_r(x9, t74);
			let t76 = and_r(live, t75);
			if any(&t76) {
				i88ea56770d9906b2(l, lid0, t76, (t40.as_ptr() as *const u8), 0u32, (t49.as_ptr() as *const u8), 0u32, x12, x9);
			}
			let t77 = i59cad0beffe4ce0c(l, lid0, live, (t40.as_ptr() as *const u8), 0u32);
			let t78 = ix_on(live, t46);
			let t79 = ld_u32((t77.as_ptr() as *const u8) as *const u8, t78, 184);
			let t80 = i700a268a2eaa4296(l, lid0, live, (t49.as_ptr() as *const u8), 0u32);
			let t81 = mul_r(t79, t80);
			let t82 = clt_r(x9, t81);
			let t83 = and_r(live, t82);
			if any(&t83) {
				let t84 = i1f937ad230ade49f(l, lid0, t83, (t40.as_ptr() as *const u8), 0u32, x12);
				ibb8569faf2525908(l, lid0, t83, x12, (t67.as_ptr() as *const u8), 0u32, (t84.as_ptr() as *const u8), 0u32, x14, x9);
			}
			let t85 = i59cad0beffe4ce0c(l, lid0, live, (t40.as_ptr() as *const u8), 0u32);
			let t86 = ix_on(live, t46);
			let t87 = ld_u32((t85.as_ptr() as *const u8) as *const u8, t86, 184);
			let t88 = i1f937ad230ade49f(l, lid0, live, (t40.as_ptr() as *const u8), 0u32, x12);
			let t89 = ix_on(live, t46);
			let t90 = ld_u32(((t88.as_ptr() as *const u8)).wrapping_add((196u64) as usize) as *const u8, t89, 200);
			let t91 = splat(1u32);
			let t92 = add_r(t90, t91);
			let t93 = mul_r(t87, t92);
			let t94 = clt_r(x9, t93);
			let t95 = and_r(live, t94);
			if any(&t95) {
				let t96 = i1f937ad230ade49f(l, lid0, t95, (t40.as_ptr() as *const u8), 0u32, x12);
				i66cdf4765abefeca(l, lid0, t95, x12, (t67.as_ptr() as *const u8), 0u32, (t96.as_ptr() as *const u8), 0u32, x14, x9);
			}
		}
	}
}

/// `phase_seal`.
#[inline(never)]
pub(super) unsafe fn i40cc99efdeb55726(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 16], x3: [uint32x4_t; 16]) {
	let [mut x4, mut x5, mut x6] = [[Z; 8]; 3];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 64);
	let t3 = add64(t2, splat64(8u64));
	x4 = lda_u32(t3, live);
	let t4 = [Z; 8];
	x5 = t4;
	x6 = t4;
	let t5 = ceq_r(x4, t4);
	let t6 = and_r(live, t5);
	if any(&t6) {
		let t7 = i21aa605487e56a14(l, lid0, t6, x2);
		let t8 = iee18d63e4ba89977(l, lid0, t6, x2, t7);
		x5 = bsl_r(t6, t8, x5);
		let t9 = id9cd7abb8bfde04c(l, lid0, t6, x2);
		let t10 = iee18d63e4ba89977(l, lid0, t6, x2, t9);
		x6 = bsl_r(t6, t10, x6);
		let t11 = add64(x2, splat64(360u64));
		sta_u32(t11, t6, x5);
		let t12 = add64(x2, splat64(364u64));
		sta_u32(t12, t6, x6);
		let t13 = i336ea059f4954a88(l, lid0, t6, x2);
		let t14 = iee18d63e4ba89977(l, lid0, t6, x2, t13);
		let t15 = add64(x2, splat64(368u64));
		sta_u32(t15, t6, t14);
		let t16 = ix_on(t6, t0);
		let t17 = ld_u64(x1b as *const u8, t16, 64);
		let t18 = add64(t17, splat64(40u64));
		let t19 = lda_u64(t18, t6);
		let t20 = add64(x2, splat64(376u64));
		sta_u64(t20, t6, t19);
		let t21 = add64(x2, splat64(332u64));
		let t22 = splat(2u32);
		sta_u32(t21, t6, t22);
	}
	let t23 = eq64(x3, splat64(0u64));
	let t24 = and_r(t23, live);
	if any(&t24) {
		return;
	}
	let t25 = add64(x3, splat64(320u64));
	let t26 = splat64(48u64);
	sta_u64(t25, live, t26);
	let t27 = add64(x3, splat64(328u64));
	let t28 = cat_w(lo(x4), [Z; 8]);
	sta_u64(t27, live, t28);
	let t29 = i8f5c2dc3a8947b95(l, lid0, live, x1b, x1i);
	let t30 = add64(x3, splat64(336u64));
	let t31 = cat_w(lo(t29), [Z; 8]);
	sta_u64(t30, live, t31);
	let t32 = add64(x3, splat64(344u64));
	let t33 = cat_w(lo(x5), [Z; 8]);
	sta_u64(t32, live, t33);
	let t34 = add64(x3, splat64(352u64));
	let t35 = cat_w(lo(x6), [Z; 8]);
	sta_u64(t34, live, t35);
	let t36 = ceq_r(x4, t4);
	let mut t37 = [Z; 16];
	let t38 = and_r(live, t36);
	let t39 = bic_r(live, t36);
	if any(&t38) {
		let t40 = iota(x0i);
		let t41 = ix_on(t38, t40);
		let t42 = ld_u64(x0b as *const u8, t41, 40);
		let t43 = ix_on(t38, t40);
		let t44 = ld_u32((x0b).wrapping_add((32u64) as usize) as *const u8, t43, 40);
		let t45: [uint32x4_t; 8] = lo(x5);
		let t46: [uint32x4_t; 8] = lo(x6);
		let t47 = add64(cat_w(t45, [Z; 8]), cat_w(t46, [Z; 8]));
		let t48: [uint32x4_t; 16];
		let t49 = bits(&t38);
		if t49.count_ones() <= 2 {
			let t50 = words16(t42);
			let t51 = words8(t44);
			let t52 = words16(t47);
			let mut t53 = [0u32; 64];
			let mut t54 = t49;
			while t54 != 0 {
				let j = t54.trailing_zeros() as usize;
				t54 &= t54 - 1;
				let t55 = splat64((((((t50[32 + j] as u64) << 32 | t50[j] as u64) as usize as *const u8)) as usize as u64));
				let t56 = splat(t51[j]);
				let t57 = splat64(((t52[32 + j] as u64) << 32 | t52[j] as u64));
				let t58 = i219d514c88e18084(l, lid0, splat(u32::MAX), t55, t56, t57);
				t53[j] = vgetq_lane_u32::<0>(t58[0]);
				t53[32 + j] = vgetq_lane_u32::<0>(t58[8]);
			}
			t48 = regs16(t53);
		} else {
			t48 = i219d514c88e18084(l, lid0, t38, t42, t44, t47);
		}
		t37 = bsl_w(t38, t48, t37);
	}
	{
		let t59 = splat64(0u64);
		t37 = bsl_w(t39, t59, t37);
	}
	let t60 = add64(x3, splat64(360u64));
	sta_u64(t60, live, t37);
}

/// `delta_wide`.
#[inline(always)]
pub(super) unsafe fn i415a98285a3d2ec4(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: *const u8) -> [uint32x4_t; 16] {
    let a0: u32 = (x1.wrapping_add(8u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x1 as *const u32).read_unaligned();
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(((((a0).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
	res = add64(t0, splat64(((((a1).wrapping_mul(36u32)) as u64)).wrapping_mul(4u64)));
	return res;
}

/// `consolidate_pscan_inner`.
#[inline(never)]
pub(super) unsafe fn i4177cacc2f632dc3(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x18: u32 = 0;
	let [mut x11, mut x13] = [[Z; 8]; 2];
	let mut x17 = [Z; 16];
	let mut live = splat(u32::MAX);
	let t0 = [Z; 8];
	x11 = t0;
	let t1 = splat64(((arg5) as usize as u64));
	let t2 = splat(x8);
	x12 = icf065a5c001492ad(l, lid0, t1, x3, t2, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = (arg1).wrapping_add((((((((x12).wrapping_mul(a0)) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg2 = (arg2).wrapping_add(((((((x12).wrapping_mul(a1)) as u64)) as u64 as usize as *const u8)) as usize);
	arg4 = (arg4).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	arg5 = (arg5).wrapping_add((((((((x12).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)) as u64 as usize as *const u8)) as usize);
	let t3 = splat(x8);
	x13 = sub_r(t3, x11);
	if (((x9) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 31))) {
	} else if false {
		let t4 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t5 = cge_r(x13, t4);
		let t6 = mvn_r(t5);
		let mut t7: [uint32x4_t; 8] = t5;
		if any(&t6) {
			let t8 = splat64(((arg5) as usize as u64));
			let t9 = i1a84ecdfbff114bd(l, lid0, t6, t8);
			t7 = bsl_r(t6, t9, t7);
		}
		let mut t10 = [Z; 8];
		let t11 = mvn_r(t7);
		{
			let t12 = splat(1u32);
			t10 = bsl_r(t7, t12, t10);
		}
		{
			t10 = bsl_r(t11, t0, t10);
		}
		(arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(vgetq_lane_u32::<3>(t10[7]));
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t13 = iota(x9);
		let t14 = ceq_r(t13, t0);
		let t15 = and_r(live, t14);
		{
			let t16 = splat((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t17 = cge_r(x13, t16);
			let t18 = bic_r(t15, t17);
			let mut t19: [uint32x4_t; 8] = t17;
			if any(&t18) {
				let t20 = splat64(((arg5) as usize as u64));
				let t21 = i1a84ecdfbff114bd(l, lid0, t18, t20);
				t19 = bsl_r(t18, t21, t19);
			}
			let mut t22 = [Z; 8];
			let t23 = and_r(t15, t19);
			let t24 = bic_r(t15, t19);
			{
				let t25 = splat(1u32);
				t22 = bsl_r(t23, t25, t22);
			}
			{
				t22 = bsl_r(t24, t0, t22);
			}
			let t26 = bits(&t15);
			if t26 != 0 {
			    let j = 31 - t26.leading_zeros() as usize;
			    (arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(t22)[j]);
			}
		}
	}
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	x14 = (((arg8.wrapping_add((0u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32));
	i5fd0095a33e0e8fd(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t27 = splat64(((arg1) as usize as u64));
	let t28 = splat64(((arg2) as usize as u64));
	let t29 = ib8fc55fb9ed5af71(l, lid0, splat(u32::MAX), arg0, t27, t28, ((1i32) != 0));
	let t30 = splat64(((arg0) as usize as u64));
	let t31 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t32 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t30, t31);
	let t33 = iota(0u32);
	let t34 = ld_u32(((t29.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t33, 40);
	let t35 = i07cae3d296f5f096(l, lid0, splat(u32::MAX), t32, t34);
	let t36 = splat64(((arg0) as usize as u64));
	let t37 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t36, t37);
	let t38 = addrs_w(x17, splat(u32::MAX));
	let t39 = splat64(((arg0) as usize as u64));
	let t40 = splat((arg1.wrapping_add((3u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t41 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t39, t40);
	let t42 = ld_u32(((t29.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t33, 40);
	let t43 = ia870210322eed996(l, lid0, splat(u32::MAX), (t29.as_ptr() as *const u8), 0u32);
	let t44 = ld_u32((t43.as_ptr() as *const u8) as *const u8, t33, 184);
	let t45 = i700a268a2eaa4296(l, lid0, splat(u32::MAX), (t35.as_ptr() as *const u8), 0u32);
	let t46 = mul_r(t44, t45);
	let t47 = i543239df0bdaf391(l, lid0, splat(u32::MAX), t41, t42, t46);
	i8a7f71fe75c8d1ad(l, lid0, (t35.as_ptr() as *const u8), 0u32, x17, x9, x10, arg8, arg5);
	i7e6feff1af442c86(l, lid0, (t35.as_ptr() as *const u8), 0u32, (t47.as_ptr() as *const u8), 0u32, x9, x10, arg8_x7);
}

/// `sk_sign`.
#[inline(never)]
pub(super) unsafe fn i418b6eb0f5b75b66(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = splat(1u32);
	let t1 = and_r(lo(x0), t0);
	let t2 = eq64(cat_w(t1, [Z; 8]), splat64(0u64));
	let mut t3 = [Z; 8];
	let t4 = and_r(live, t2);
	let t5 = bic_r(live, t2);
	{
		let t6 = splat(((1i32) as u32));
		t3 = bsl_r(t4, t6, t3);
	}
	{
		let t7 = splat(((-1i32) as u32));
		t3 = bsl_r(t5, t7, t3);
	}
	res = t3;
	return res;
}

/// `text_ascii`.
#[inline(never)]
pub(super) unsafe fn i41956e23d237f1ef(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: u32) -> [uint32x4_t; 8] {
	let [mut x4, mut x5] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(x3);
	let t1 = add_r(x1, t0);
	x4 = ic66877c3eb8a5d9c(l, lid0, live, t1, x2);
	x5 = x1;
	let mut t2 = live;
	loop {
		// Lanes part: each its own rounds.
		let t3 = clt_r(x5, x4);
		t2 = and_r(t2, t3);
		if !(any(&t2)) { break; }
		let t4: [uint32x4_t; 8] = lo(x5);
		let t5 = add64(x0, cat_w(t4, [Z; 8]));
		let t6 = lda_u8(t5, t2);
		let t7 = splat(128u32);
		let t8 = cge_r(t6, t7);
		let t9 = and_r(t2, t8);
		{
			let t10 = splat(4294967295u32);
			res = bsl_r(t9, t10, res);
			live = bic_r(live, t9);
		}
		let t11 = and_r(t2, live);
		let t12 = splat(1u32);
		let t13 = add_r(x5, t12);
		let t14 = x5;
		x5 = t13;
		t2 = and_r(t2, live);
	}
	if any(&live) {
		res = bsl_r(live, x4, res);
		live = bic_r(live, live);
	}
	res
}

/// `text_next`.
#[inline(never)]
pub(super) unsafe fn i420e63f6aa4114ac(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [[Z; 8]; 4];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = addrs_w(x1, live);
	let t1 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
	let t2 = add64(x0, splat64(12u64));
	let t3 = lda_u32(t2, live);
	let t4 = cge_r(t1, t3);
	let t5 = and_r(live, t4);
	{
		let t6 = [Z; 8];
		res = bsl_r(t5, t6, res);
		live = bic_r(live, t5);
	}
	if any(&live) {
		let t7 = addrs_w(x0, live);
		let t8 = ldj_u64(|j| (t7[j] as *const u8) as *const u8);
		let t9 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
		let t10 = t9;
		let t11 = splat(1u32);
		let t12 = add_r(t9, t11);
		sta_u32(x1, live, t12);
		let t13: [uint32x4_t; 8] = lo(t10);
		let t14 = add64(t8, cat_w(t13, [Z; 8]));
		x3 = lda_u8(t14, live);
		let t15 = add64(x0, splat64(16u64));
		let t16: [usize; 32] = core::array::from_fn(|j| t7[j].wrapping_add((16u64) as u64 as usize));
		let t17 = ldj_u8(|j| (t16[j] as *const u8) as *const u8);
		let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vceqzq_u32(t17[r]));
		let t19 = splat(92u32);
		let t20 = cne_r(x3, t19);
		let t21 = orr_r(t18, t20);
		let t22 = and_r(live, t21);
		if any(&t22) {
			let t23 = splat(128u32);
			let t24 = clt_r(x3, t23);
			let mut t25 = [Z; 8];
			let t26 = and_r(t22, t24);
			let t27 = bic_r(t22, t24);
			{
				t25 = bsl_r(t26, t11, t25);
			}
			{
				let t28 = splat(224u32);
				let t29 = clt_r(x3, t28);
				let mut t30 = [Z; 8];
				let t31 = and_r(t27, t29);
				let t32 = bic_r(t27, t29);
				{
					let t33 = splat(2u32);
					t30 = bsl_r(t31, t33, t30);
				}
				{
					let t34 = splat(240u32);
					let t35 = clt_r(x3, t34);
					let mut t36 = [Z; 8];
					let t37 = and_r(t32, t35);
					let t38 = bic_r(t32, t35);
					{
						let t39 = splat(3u32);
						t36 = bsl_r(t37, t39, t36);
					}
					{
						let t40 = splat(4u32);
						t36 = bsl_r(t38, t40, t36);
					}
					t30 = bsl_r(t32, t36, t30);
				}
				t25 = bsl_r(t27, t30, t25);
			}
			x4 = t25;
			sta_u32(x2, t22, x3);
			x5 = 1u32;
			let mut t41 = t22;
			loop {
				// Lanes part: each its own rounds.
				let t42 = splat(x5);
				let t43 = clt_r(t42, x4);
				let t44 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
				let t45 = add64(x0, splat64(12u64));
				let t46: [usize; 32] = core::array::from_fn(|j| t7[j].wrapping_add((12u64) as u64 as usize));
				let t47 = ldj_u32(|j| (t46[j] as *const u8) as *const u8);
				let t48 = clt_r(t44, t47);
				let t49 = and_r(t43, t48);
				t41 = and_r(t41, t49);
				if !(any(&t41)) { break; }
				let t50 = lda_u32(x2, t41);
				let t51 = ldj_u64(|j| (t7[j] as *const u8) as *const u8);
				let t52 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
				let t53 = t52;
				let t54 = add_r(t52, t11);
				sta_u32(x1, t41, t54);
				let t55: [uint32x4_t; 8] = lo(t53);
				let t56 = add64(t51, cat_w(t55, [Z; 8]));
				let t57 = lda_u8(t56, t41);
				let t58: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t57[r], vdupq_n_s32((((8u32).wrapping_mul(x5)) & 31) as i32)));
				let t59 = orr_r(t50, t58);
				sta_u32(x2, t41, t59);
				let t60 = and_r(t41, live);
				let t61 = x5;
				x5 = (x5).wrapping_add(1u32);
			}
			res = bsl_r(t22, x4, res);
			live = bic_r(live, t22);
		}
		if any(&live) {
			let t62 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
			let t63 = add64(x0, splat64(12u64));
			let t64: [usize; 32] = core::array::from_fn(|j| t7[j].wrapping_add((12u64) as u64 as usize));
			let t65 = ldj_u32(|j| (t64[j] as *const u8) as *const u8);
			let t66 = cge_r(t62, t65);
			let t67 = and_r(live, t66);
			if any(&t67) {
				let t68 = if6f4339d55d3330b(l, lid0, t67, t19, x2);
				res = bsl_r(t67, t68, res);
				live = bic_r(live, t67);
			}
			if any(&live) {
				let t69 = ldj_u64(|j| (t7[j] as *const u8) as *const u8);
				let t70 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
				let t71 = t70;
				let t72 = add_r(t70, t11);
				sta_u32(x1, live, t72);
				let t73: [uint32x4_t; 8] = lo(t71);
				let t74 = add64(t69, cat_w(t73, [Z; 8]));
				x6 = lda_u8(t74, live);
				let t75 = [vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6), vdupq_n_u32(6)];
				let t76: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t75[r]));
				let t77: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t76[r]));
				let t78: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t77[r]));
				let t79: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t78[r]));
				let t80: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t79[r]));
				let t81: [uint32x4_t; 8] = core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t80[r]));
				let t82 = t81;
				't83: {
					let t84: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t82[r], Z)));
					if any(&t84) {
						let t85 = splat(34u32);
						let t86 = if6f4339d55d3330b(l, lid0, t84, t85, x2);
						res = bsl_r(t84, t86, res);
						live = bic_r(live, t84);
					}
					let t87: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t82[r], vdupq_n_u32(1))));
					if any(&t87) {
						let t88 = if6f4339d55d3330b(l, lid0, t87, t19, x2);
						res = bsl_r(t87, t88, res);
						live = bic_r(live, t87);
					}
					let t89: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t82[r], vdupq_n_u32(2))));
					if any(&t89) {
						let t90 = splat(10u32);
						let t91 = if6f4339d55d3330b(l, lid0, t89, t90, x2);
						res = bsl_r(t89, t91, res);
						live = bic_r(live, t89);
					}
					let t92: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t82[r], vdupq_n_u32(3))));
					if any(&t92) {
						let t93 = splat(9u32);
						let t94 = if6f4339d55d3330b(l, lid0, t92, t93, x2);
						res = bsl_r(t92, t94, res);
						live = bic_r(live, t92);
					}
					let t95: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t82[r], vdupq_n_u32(4))));
					if any(&t95) {
						let t96 = splat(13u32);
						let t97 = if6f4339d55d3330b(l, lid0, t95, t96, x2);
						res = bsl_r(t95, t97, res);
						live = bic_r(live, t95);
					}
					let t98: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t82[r], vdupq_n_u32(5))));
					if any(&t98) {
						let t99 = i930dc5d5fcad72db(l, lid0, t98, x0, x1);
						x7 = bsl_r(t98, t99, x7);
						let t100 = splat(4294967295u32);
						let t101 = ceq_r(x7, t100);
						let mut t102 = [Z; 8];
						let t103 = and_r(t98, t101);
						let t104 = bic_r(t98, t101);
						{
							t102 = bsl_r(t103, t100, t102);
						}
						if any(&t104) {
							let t105: [uint32x4_t; 8];
							let t106 = bits(&t104);
							if t106.count_ones() <= 2 {
								let t107 = words8(x7);
								let t108 = words16(x2);
								let mut t109 = [0u32; 32];
								let mut t110 = t106;
								while t110 != 0 {
									let j = t110.trailing_zeros() as usize;
									t110 &= t110 - 1;
									let t111 = splat(t107[j]);
									let t112 = ib8b3c6d213d2d5ab(l, lid0, splat(u32::MAX), t111, (((t108[32 + j] as u64) << 32 | t108[j] as u64) as usize as *const u8));
									t109[j] = vgetq_lane_u32::<0>(t112[0]);
								}
								t105 = regs8(t109);
							} else {
								t105 = if6f4339d55d3330b(l, lid0, t104, x7, x2);
							}
							t102 = bsl_r(t104, t105, t102);
						}
						res = bsl_r(t98, t102, res);
						live = bic_r(live, t98);
					}
					let t113: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t82[r], vdupq_n_u32(6))));
					if any(&t113) {
						let t114 = ldj_u32(|j| (t0[j] as *const u8) as *const u8);
						let t115 = t114;
						let t116 = sub_r(t114, t11);
						sta_u32(x1, t113, t116);
						let t117 = if6f4339d55d3330b(l, lid0, t113, t19, x2);
						res = bsl_r(t113, t117, res);
						live = bic_r(live, t113);
					}
				}
			}
		}
	}
	res
}

/// `sk_vput`.
#[inline(never)]
pub(super) unsafe fn i429dce74af194ebf(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], mut x1: [uint32x4_t; 8], mut x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	loop {
		// Rounds of one condition: every lane goes on.
		let t0 = ge64(x2, splat64(128u64));
		let t1 = and_r(t0, live);
		if !(any(&t1)) { break; }
		let t2 = orr_r(x2, splat64(128u64));
		let t3: [uint32x4_t; 8] = lo(t2);
		let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t3[r], vdupq_n_u32(255)));
		let t5 = splat(1u32);
		let t6 = add_r(x1, t5);
		let t7 = x1;
		x1 = t6;
		let t8: [uint32x4_t; 8] = lo(t7);
		let t9 = add64(x0, cat_w(t8, [Z; 8]));
		sta_u8(t9, live, t4);
		x2 = shr64(x2, ((7u64) as u32));
	}
	let t10: [uint32x4_t; 8] = lo(x2);
	let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vandq_u32(t10[r], vdupq_n_u32(255)));
	let t12 = splat(1u32);
	let t13 = add_r(x1, t12);
	let t14 = x1;
	x1 = t13;
	let t15: [uint32x4_t; 8] = lo(t14);
	let t16 = add64(x0, cat_w(t15, [Z; 8]));
	sta_u8(t16, live, t11);
	res = x1;
	return res;
}

/// `clif_col_get`.
#[inline(never)]
pub(super) unsafe fn i42b30cd954848b5f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let mut x27: u64 = 0;
	let mut x58: u32 = 0;
	let mut x59: u32 = 0;
	let [mut x5, mut x6, mut x12, mut x14, mut x18, mut x19, mut x20, mut x42, mut x45, mut x48, mut x49, mut x50, mut x52, mut x57, mut x60, mut x61, mut x62, mut x63, mut x64, mut x68, mut x69, mut x70, mut x71, mut x72, mut x73, mut x74, mut x75, mut x79] = [[Z; 8]; 28];
	let [mut x4, mut x7, mut x8, mut x9, mut x10, mut x11, mut x13, mut x15, mut x16, mut x17, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34, mut x35, mut x36, mut x37, mut x38, mut x39, mut x40, mut x41, mut x43, mut x44, mut x46, mut x47, mut x51, mut x53, mut x54, mut x55, mut x56, mut x65, mut x66, mut x67, mut x76, mut x77, mut x78, mut x80, mut x81, mut x82, mut x83, mut x84, mut x85, mut x86, mut x87, mut x88] = [[Z; 16]; 54];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	x4 = t0;
	let t1 = [Z; 8];
	x5 = t1;
	x6 = t1;
	x7 = t0;
	x8 = t0;
	x9 = t0;
	x10 = t0;
	x11 = t0;
	x12 = t1;
	x13 = t0;
	x14 = t1;
	x15 = t0;
	x16 = t0;
	x17 = t0;
	x18 = t1;
	x19 = t1;
	x20 = t1;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x21 = cat_w(lo(x5), [Z; 8]);
	x22 = cat_w(lo(x6), [Z; 8]);
	let t2: [uint32x4_t; 8] = lo(x21);
	let t3 = splat(63u32);
	let t4 = and_r(t2, t3);
	let t5: [uint32x4_t; 8] = lo(t4);
	x23 = shrv64(x22, t5);
	x24 = add64(x23, splat64(1u64));
	let t6 = i9dbcb51de1196870(l, lid0, live, x24);
	x25 = cat_w(lo(t6), [Z; 8]);
	x26 = sub64(splat64(63u64), x25);
	x27 = 1u64;
	let t7: [uint32x4_t; 8] = lo(x26);
	let t8 = and_r(t7, t3);
	let t9: [uint32x4_t; 8] = lo(t8);
	x28 = shlv64(splat64(x27), t9);
	x29 = add64(x28, splat64(18446744073709551615u64));
	let t10: [uint32x4_t; 8] = lo(x21);
	let t11 = and_r(t10, t3);
	let t12: [uint32x4_t; 8] = lo(t11);
	x30 = shlv64(x29, t12);
	x31 = sub64(x22, x30);
	x32 = add64(x21, x26);
	x33 = add64(x32, splat64(18446744073709551614u64));
	let t13: [uint32x4_t; 8] = lo(x33);
	let t14 = and_r(t13, t3);
	let t15: [uint32x4_t; 8] = lo(t14);
	x34 = shrv64(x31, t15);
	x35 = shl64(x26, ((2u64) as u32));
	x36 = add64(x35, x34);
	let t16: [uint32x4_t; 8] = lo(x33);
	let t17 = and_r(t16, t3);
	let t18: [uint32x4_t; 8] = lo(t17);
	x37 = shlv64(splat64(x27), t18);
	x38 = add64(x37, splat64(18446744073709551615u64));
	x7 = and_r(x31, x38);
	x39 = shl64(x36, ((3u64) as u32));
	x40 = add64(x4, x39);
	let t19 = add64(x40, splat64(8u64));
	let t20 = add64(x0, t19);
	x8 = lda_u64(t20, live);
	let t21 = splat(1u32);
	let t22 = and_r(lo(x8), t21);
	x41 = cat_w(lo(t22), [Z; 8]);
	let t23 = ne64(x41, splat64(0u64));
	x42 = core::array::from_fn(|r| vshrq_n_u32::<31>(t23[r]));
	let t24 = splat(((0i32) as u32));
	let t25 = cne_r(x42, t24);
	let t26 = and_r(t25, live);
	if any(&t26) {
		x43 = and_r(x8, splat64(18446744073709551614u64));
		x44 = add64(x4, x43);
		x45 = lo(x7);
		x46 = i0f2685abc2e04998(l, lid0, live, x0, x44, x45);
		x47 = x46;
		x9 = x47;
	} else {
		let t27 = add64(x0, x4);
		x48 = lda_u32(t27, live);
		x10 = i8f7e2b042a67635c(l, lid0, live, x0, x4, x5, x6);
		let t28 = splat(4u32);
		let t29 = ceq_r(x48, t28);
		x49 = core::array::from_fn(|r| vshrq_n_u32::<31>(t29[r]));
		let t30 = cne_r(x49, t24);
		let t31 = and_r(t30, live);
		if any(&t31) {
			let t32 = add64(x0, x10);
			x12 = lda_u32(t32, live);
			x13 = cat_w(lo(x12), [Z; 8]);
			let t33 = add64(x4, splat64(4u64));
			let t34 = add64(x0, t33);
			x14 = lda_u32(t34, live);
			let t35 = ceq_r(x14, t1);
			x50 = core::array::from_fn(|r| vshrq_n_u32::<31>(t35[r]));
			let t36 = cne_r(x50, t24);
			let t37 = and_r(t36, live);
			if any(&t37) {
				x51 = x13;
				x15 = x51;
			} else {
				let t38 = splat(((18446744071562067968u64) as u32));
				let t39 = ceq_r(x14, t38);
				x52 = core::array::from_fn(|r| vshrq_n_u32::<31>(t39[r]));
				let t40 = cne_r(x52, t24);
				let t41 = and_r(t40, live);
				if any(&t41) {
					x53 = sx64(x12);
					x54 = x53;
					x16 = x54;
				} else {
					x55 = sx64(x14);
					x56 = shl64(x55, ((3u64) as u32));
					x17 = add64(x4, x56);
					let t42 = add64(x0, x17);
					x57 = lda_u32(t42, live);
					x58 = 0u32;
					x59 = x58;
					x60 = x57;
					x18 = splat(x59);
					x19 = x60;
					let mut t43 = live;
					let mut t44 = [Z; 8];
					loop {
						// Lanes part: each its own rounds.
						let t45 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
						t43 = core::array::from_fn(|r| vandq_u32(vbicq_u32(t43[r], t44[r]), t45[r]));
						if !(any(&t43)) { break; }
						let mut t46 = [Z; 8];
						let t47 = clt_r(x18, x19);
						x61 = core::array::from_fn(|r| vshrq_n_u32::<31>(t47[r]));
						let t48 = cne_r(x61, t24);
						let t49 = and_r(t48, t43);
						if any(&t49) {
							let t50 = sub_r(x19, x18);
							x62 = bsl_r(t43, t50, x62);
							let t51: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x62[r], vnegq_s32(vdupq_n_s32(((1u32) & 31) as i32))));
							x63 = bsl_r(t43, t51, x63);
							let t52 = add_r(x18, x63);
							x64 = bsl_r(t43, t52, x64);
							let t53 = cat_w(lo(x64), [Z; 8]);
							x65 = bsl_w(t43, t53, x65);
							let t54 = shl64(x65, ((3u64) as u32));
							x66 = bsl_w(t43, t54, x66);
							let t55 = add64(x17, x66);
							x67 = bsl_w(t43, t55, x67);
							let t56 = add64(x67, splat64(8u64));
							let t57 = add64(x0, t56);
							let t58 = lda_u32(t57, t43);
							x68 = bsl_r(t43, t58, x68);
							let t59 = cle_r(x68, x6);
							let t60: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t59[r]));
							x69 = bsl_r(t43, t60, x69);
							let t61 = add_r(x64, t21);
							x70 = bsl_r(t43, t61, x70);
							let t62 = cne_r(x69, t24);
							let mut t63 = [Z; 8];
							let t64 = and_r(t43, t62);
							let t65 = bic_r(t43, t62);
							{
								t63 = bsl_r(t64, x70, t63);
							}
							{
								t63 = bsl_r(t65, x18, t63);
							}
							x71 = bsl_r(t43, t63, x71);
							let t66 = cne_r(x69, t24);
							let mut t67 = [Z; 8];
							let t68 = and_r(t43, t66);
							let t69 = bic_r(t43, t66);
							{
								t67 = bsl_r(t68, x19, t67);
							}
							{
								t67 = bsl_r(t69, x64, t67);
							}
							x72 = bsl_r(t43, t67, x72);
							x73 = bsl_r(t43, x71, x73);
							x74 = bsl_r(t43, x72, x74);
							x18 = bsl_r(t43, x73, x18);
							x19 = bsl_r(t43, x74, x19);
							t46 = orr_r(t46, t43);
						} else {
							x75 = bsl_r(t43, x18, x75);
							x20 = bsl_r(t43, x75, x20);
							t44 = orr_r(t44, t43);
						}
					}
					x76 = cat_w(lo(x20), [Z; 8]);
					x77 = shl64(x76, ((3u64) as u32));
					x78 = add64(x17, x77);
					let t70 = add64(x78, splat64(4u64));
					let t71 = add64(x0, t70);
					x79 = lda_u32(t71, live);
					x80 = cat_w(lo(x79), [Z; 8]);
					x81 = shl64(x80, ((32u64) as u32));
					x82 = orr_r(x81, x13);
					x83 = x82;
					x16 = x83;
				}
				x84 = x16;
				x15 = x84;
			}
			x85 = x15;
			x11 = x85;
		} else {
			let t72 = add64(x0, x10);
			x86 = lda_u64(t72, live);
			x87 = x86;
			x11 = x87;
		}
		x88 = x11;
		x9 = x88;
	}
	res = x9;
	return res;
}

/// `rr_lang_name`.
#[inline(never)]
pub(super) unsafe fn i42c2ba695c96a8c0(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [[u8; 24]; 32] {
	let mut x6_16: bool = false;
	let mut x6_17: u8 = 0;
	let mut x6_18: u16 = 0;
	let mut x6_20: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x5, mut x6_8, mut x6_12] = [[Z; 8]; 6];
	let mut x6_0 = [Z; 16];
	let mut live = k;
	let mut res: [[u8; 24]; 32] = [[0u8; 24]; 32];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(328u64));
	x2 = lda_u32(t0, live);
	let t1 = add64(x0, splat64(332u64));
	x3 = lda_u32(t1, live);
	let t2 = splat(4u32);
	let t3 = mul_r(t2, x2);
	let t4 = splat(336u32);
	x4 = add_r(t4, t3);
	let t5 = mul_r(t2, x3);
	x5 = add_r(x4, t5);
	x6_0 = splat64((((0usize as *const u8)) as usize as u64));
	let t6 = addrs_w(x6_0, live);
	let t7 = [Z; 8];
	x6_8 = t7;
	x6_12 = t7;
	x6_16 = false;
	x6_17 = 0u8;
	x6_18 = 0u16;
	x6_20 = 0u32;
	x6_0 = x0;
	let t8 = addrs_w(x6_0, live);
	let t9 = cgt_r(x1, t7);
	let mut t10 = [Z; 8];
	let t11 = and_r(live, t9);
	let t12 = bic_r(live, t9);
	{
		let t13 = splat(1u32);
		let t14 = sub_r(x1, t13);
		let t15 = mul_r(t2, t14);
		let t16 = add_r(x4, t15);
		let t17: [uint32x4_t; 8] = lo(t16);
		let t18 = add64(x0, cat_w(t17, [Z; 8]));
		let t19 = lda_u32(t18, t11);
		t10 = bsl_r(t11, t19, t10);
	}
	{
		t10 = bsl_r(t12, t7, t10);
	}
	x6_8 = add_r(x5, t10);
	let t20 = mul_r(t2, x1);
	let t21 = add_r(x4, t20);
	let t22: [uint32x4_t; 8] = lo(t21);
	let t23 = add64(x0, cat_w(t22, [Z; 8]));
	let t24 = lda_u32(t23, live);
	x6_12 = add_r(x5, t24);
	x6_16 = ((0i32) != 0);
	let mut t25 = [[0u8; 24]; 32];
	let t26 = words16(x6_0);
	let t27 = words8(x6_8);
	let t28 = words8(x6_12);
	for j in 0..32 { (t25[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned((((t26[32 + j] as u64) << 32 | t26[j] as u64) as usize as *const u8)); (t25[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t27[j]); (t25[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t28[j]); (t25[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x6_16); (t25[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x6_17); (t25[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x6_18); (t25[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x6_20); }
	for j in 0..32 { { res[j] = (((t25.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `drop_parts_drop_items_inner`.
#[inline(never)]
pub(super) unsafe fn i4352c4825e6ab44d(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = [Z; 8];
	let mut live = splat(u32::MAX);
	if false {
		x7 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
			x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			let mut t0 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
			if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
				let t1 = splat64(((x9) as usize as u64));
				let t2 = i1a84ecdfbff114bd(l, lid0, splat(u32::MAX), t1);
				t0 = mvn_r(t2);
			}
			x10 = t0;
			if any(&x10) {
				(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
			}
			let mut t3 = [Z; 8];
			let t4 = mvn_r(x10);
			if any(&x10) {
				let t5: [uint32x4_t; 8];
				let t6 = bits(&x10);
				if t6.count_ones() <= 2 {
					let mut t7 = [0u32; 32];
					let mut t8 = t6;
					while t8 != 0 {
						let j = t8.trailing_zeros() as usize;
						t8 &= t8 - 1;
						let t9: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t10: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t11: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t12: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t13 = i83f6766475c279f2(l, lid0, splat(u32::MAX), arg0, t9, t10, x3, t11, t12);
						t7[j] = t13;
					}
					t5 = regs8(t7);
				} else {
					let t14: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t15: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t16: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t17: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t18 = i83f6766475c279f2(l, lid0, x10, arg0, t14, t15, x3, t16, t17);
					t5 = splat(t18);
				}
				t3 = bsl_r(x10, t5, t3);
			}
			{
				let t19 = [Z; 8];
				t3 = bsl_r(t4, t19, t3);
			}
			ib0c3144fc9ed2ef8(l, lid0, splat(u32::MAX), x8, x3, t3);
			let t20 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		icbae370a857e0639(l, lid0, splat(u32::MAX), arg5, x3);
	} else if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t21 = iota(gid0);
		let t22 = [Z; 8];
		let t23 = cne_r(t21, t22);
		let t24 = and_r(live, t23);
		{
			live = bic_r(live, t24);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t25 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t26 = splat64(((x9) as usize as u64));
					let t27 = i1a84ecdfbff114bd(l, lid0, live, t26);
					t25 = mvn_r(t27);
				}
				x10 = t25;
				let t28 = and_r(x10, live);
				if any(&t28) {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let mut t29 = [Z; 8];
				let t30 = and_r(live, x10);
				let t31 = bic_r(live, x10);
				if any(&t30) {
					let t32: [uint32x4_t; 8];
					let t33 = bits(&t30);
					if t33.count_ones() <= 2 {
						let mut t34 = [0u32; 32];
						let mut t35 = t33;
						while t35 != 0 {
							let j = t35.trailing_zeros() as usize;
							t35 &= t35 - 1;
							let t36: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
							let t37: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
							let t38: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t39: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t40 = i83f6766475c279f2(l, lid0, splat(u32::MAX), arg0, t36, t37, x3, t38, t39);
							t34[j] = t40;
						}
						t32 = regs8(t34);
					} else {
						let t41: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t42: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t43: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t44: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t45 = i83f6766475c279f2(l, lid0, t30, arg0, t41, t42, x3, t43, t44);
						t32 = splat(t45);
					}
					t29 = bsl_r(t30, t32, t29);
				}
				{
					t29 = bsl_r(t31, t22, t29);
				}
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t29);
				let t46 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			icbae370a857e0639(l, lid0, live, arg5, x3);
		}
	}
}

/// `merge_passes_items_inner`.
#[inline(never)]
pub(super) unsafe fn i43f0f329cec06857(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = [Z; 8];
	let mut live = splat(u32::MAX);
	if false {
		x7 = 0u32;
		loop {
			// Rounds of one condition: every lane goes on.
			if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
			x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
			let mut t0 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
			if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
				let t1 = splat64(((x9) as usize as u64));
				let t2 = i1a84ecdfbff114bd(l, lid0, splat(u32::MAX), t1);
				t0 = mvn_r(t2);
			}
			x10 = t0;
			if any(&x10) {
				(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
			}
			let mut t3 = [Z; 8];
			let t4 = mvn_r(x10);
			if any(&x10) {
				let t5: [uint32x4_t; 8];
				let t6 = bits(&x10);
				if t6.count_ones() <= 2 {
					let mut t7 = [0u32; 32];
					let mut t8 = t6;
					while t8 != 0 {
						let j = t8.trailing_zeros() as usize;
						t8 &= t8 - 1;
						let t9: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t10: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t11: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t12: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t13 = i71e201c7a26d8303(l, lid0, splat(u32::MAX), arg0, t9, t10, x3, t11, t12);
						t7[j] = vgetq_lane_u32::<0>(t13[0]);
					}
					t5 = regs8(t7);
				} else {
					let t14: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
					let t15: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
					let t16: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					let t17: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
					t5 = i71e201c7a26d8303(l, lid0, x10, arg0, t14, t15, x3, t16, t17);
				}
				t3 = bsl_r(x10, t5, t3);
			}
			{
				let t18 = [Z; 8];
				t3 = bsl_r(t4, t18, t3);
			}
			ib0c3144fc9ed2ef8(l, lid0, splat(u32::MAX), x8, x3, t3);
			let t19 = x7;
			x7 = (x7).wrapping_add(1u32);
		}
		icbae370a857e0639(l, lid0, splat(u32::MAX), arg5, x3);
	} else if (((gid0) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t20 = iota(gid0);
		let t21 = [Z; 8];
		let t22 = cne_r(t20, t21);
		let t23 = and_r(live, t22);
		{
			live = bic_r(live, t23);
		}
		if any(&live) {
			x7 = 0u32;
			loop {
				// Rounds of one condition: every lane goes on.
				if !(((x7) < ((x3.wrapping_add(8u64 as usize) as *const u32).read_unaligned()))) { break; }
				x8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
				let mut t24 = splat(if (((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32)) { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t25 = splat64(((x9) as usize as u64));
					let t26 = i1a84ecdfbff114bd(l, lid0, live, t25);
					t24 = mvn_r(t26);
				}
				x10 = t24;
				let t27 = and_r(x10, live);
				if any(&t27) {
					(x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(((x8.wrapping_add(((((160u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()).wrapping_add(1u32));
				}
				let mut t28 = [Z; 8];
				let t29 = and_r(live, x10);
				let t30 = bic_r(live, x10);
				if any(&t29) {
					let t31: [uint32x4_t; 8];
					let t32 = bits(&t29);
					if t32.count_ones() <= 2 {
						let mut t33 = [0u32; 32];
						let mut t34 = t32;
						while t34 != 0 {
							let j = t34.trailing_zeros() as usize;
							t34 &= t34 - 1;
							let t35: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
							let t36: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
							let t37: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t38: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
							let t39 = i71e201c7a26d8303(l, lid0, splat(u32::MAX), arg0, t35, t36, x3, t37, t38);
							t33[j] = vgetq_lane_u32::<0>(t39[0]);
						}
						t31 = regs8(t33);
					} else {
						let t40: *const u8 = arg1.wrapping_add(((((x7).wrapping_mul((x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize);
						let t41: *const u8 = arg2.wrapping_add((((x7).wrapping_mul((x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned())) as u64) as usize);
						let t42: *const u8 = arg4.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						let t43: *const u8 = arg5.wrapping_add(((((x7).wrapping_mul((((107u32) & (!(15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64) as usize);
						t31 = i71e201c7a26d8303(l, lid0, t29, arg0, t40, t41, x3, t42, t43);
					}
					t28 = bsl_r(t29, t31, t28);
				}
				{
					t28 = bsl_r(t30, t21, t28);
				}
				ib0c3144fc9ed2ef8(l, lid0, live, x8, x3, t28);
				let t44 = x7;
				x7 = (x7).wrapping_add(1u32);
			}
			icbae370a857e0639(l, lid0, live, arg5, x3);
		}
	}
}

/// `k0_term`.
#[inline(never)]
pub(super) unsafe fn i447ca9777f6865c8(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8], x3: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x6 = [[0u8; 24]; 32];
	let mut x7 = [[0u8; 24]; 32];
	let mut x8 = [[0u8; 24]; 32];
	let mut x9 = [[0u8; 16]; 32];
	let mut x4 = [Z; 8];
	let mut x5 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200)));
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200)));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = add64(splat64(((x0b) as usize as u64)), t3);
	let t5 = cat_w(lo(t4), hi(t4));
	x4 = i93348e91ec15e7a7(l, lid0, live, t5, x2);
	let t6 = splat(42u32);
	let t7 = ceq_r(x4, t6);
	let t8 = and_r(live, t7);
	if any(&t8) {
		loop {
			let t9 = words8(t8);
			for j in 0..32 { if t9[j] != 0 { core::ptr::write_bytes(((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
			let t10 = ix_on(t8, t0);
			let t11 = ld_u64((x0b).wrapping_add((168u64) as usize) as *const u8, t10, 200);
			let t12 = iota(0u32);
			let t13 = words8(t12);
			stj_u64(t8, t11, |j| ((x6.as_mut_ptr() as *const u8) as *mut u8).add(t13[j] as usize * 24));
			let t14 = cat_w(lo(x2), [Z; 8]);
			let t15 = words8(t12);
			stj_u64(t8, t14, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t15[j] as usize * 24));
			let t16 = i039c6aea1a4f3fb1(l, lid0, t8, x0b, x0i, x2);
			let t17 = words8(t12);
			stj_u64(t8, t16, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t17[j] as usize * 24));
			let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t12[r], vdupq_n_u32(24)));
			let t19: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t12[r], vdupq_n_u32(24)));
			let t20 = cat_w(lo(t18), lo(t19));
			let t21 = add64(splat64((((x6.as_mut_ptr() as *const u8)) as usize as u64)), t20);
			let t22 = cat_w(lo(t21), hi(t21));
			ib4accc27c4548351(l, lid0, t8, x1b, x1i, 3u32, t22);
			if !(((0i32) != 0)) { break; }
		}
	}
	let t23 = bic_r(live, t7);
	if any(&t23) {
		let t24 = splat(46u32);
		let t25 = ceq_r(x4, t24);
		let t26 = and_r(t23, t25);
		if any(&t26) {
			let t27 = icf04bbb3d932b561(l, lid0, t26, x0b, x0i, x2);
			let t28 = [Z; 8];
			let t29 = ceq_r(t27, t28);
			let t30 = and_r(t26, t29);
			if any(&t30) {
				let mut t31 = t30;
				loop {
					(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t31, x2, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
					res = bsl_r(t31, t28, res);
					live = bic_r(live, t31);
					t31 = and_r(t31, live);
					if any(&t31) {
						let t32 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
						t31 = and_r(t31, t32);
					}
					if !(any(&t31)) { break; }
				}
			}
			let t33 = and_r(t26, live);
			if any(&t33) {
				loop {
					let t34 = words8(t33);
					for j in 0..32 { if t34[j] != 0 { core::ptr::write_bytes(((x7.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
					let t35 = ix_on(t33, t0);
					let t36 = ld_u64((x0b).wrapping_add((168u64) as usize) as *const u8, t35, 200);
					let t37 = iota(0u32);
					let t38 = words8(t37);
					stj_u64(t33, t36, |j| ((x7.as_mut_ptr() as *const u8) as *mut u8).add(t38[j] as usize * 24));
					let t39 = cat_w(lo(x2), [Z; 8]);
					let t40 = words8(t37);
					stj_u64(t33, t39, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t40[j] as usize * 24));
					let t41 = icf04bbb3d932b561(l, lid0, t33, x0b, x0i, x2);
					let t42 = cat_w(lo(t41), [Z; 8]);
					let t43 = words8(t37);
					stj_u64(t33, t42, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t43[j] as usize * 24));
					let t44: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t37[r], vdupq_n_u32(24)));
					let t45: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t37[r], vdupq_n_u32(24)));
					let t46 = cat_w(lo(t44), lo(t45));
					let t47 = add64(splat64((((x7.as_mut_ptr() as *const u8)) as usize as u64)), t46);
					let t48 = cat_w(lo(t47), hi(t47));
					ib4accc27c4548351(l, lid0, t33, x1b, x1i, 4u32, t48);
					if !(((0i32) != 0)) { break; }
				}
			}
		}
		let t49 = bic_r(t23, t25);
		if any(&t49) {
			let t50 = splat(44u32);
			let t51 = ceq_r(x4, t50);
			let t52 = and_r(t49, t51);
			if any(&t52) {
				let t53 = i15dd7f3f1bb8c2aa(l, lid0, t52, x0b, x0i, x2, &mut x5);
				let t54 = mvn_r(t53);
				let t55 = and_r(t52, t54);
				if any(&t55) {
					let mut t56 = t55;
					loop {
						(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t56, x2, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
						let t57 = splat(1u32);
						res = bsl_r(t56, t57, res);
						live = bic_r(live, t56);
						t56 = and_r(t56, live);
						if any(&t56) {
							let t58 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
							t56 = and_r(t56, t58);
						}
						if !(any(&t56)) { break; }
					}
				}
				let t59 = and_r(t52, live);
				if any(&t59) {
					loop {
						let t60 = words8(t59);
						for j in 0..32 { if t60[j] != 0 { core::ptr::write_bytes(((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
						let t61 = ix_on(t59, t0);
						let t62 = ld_u64((x0b).wrapping_add((168u64) as usize) as *const u8, t61, 200);
						let t63 = iota(0u32);
						let t64 = words8(t63);
						stj_u64(t59, t62, |j| ((x8.as_mut_ptr() as *const u8) as *mut u8).add(t64[j] as usize * 24));
						let t65 = cat_w(lo(x2), [Z; 8]);
						let t66 = words8(t63);
						stj_u64(t59, t65, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t66[j] as usize * 24));
						let t67 = words8(t63);
						stj_u64(t59, x5, |j| ((x8.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t67[j] as usize * 24));
						let t68: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t63[r], vdupq_n_u32(24)));
						let t69: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t63[r], vdupq_n_u32(24)));
						let t70 = cat_w(lo(t68), lo(t69));
						let t71 = add64(splat64((((x8.as_mut_ptr() as *const u8)) as usize as u64)), t70);
						let t72 = cat_w(lo(t71), hi(t71));
						ib4accc27c4548351(l, lid0, t59, x1b, x1i, 5u32, t72);
						if !(((0i32) != 0)) { break; }
					}
				}
			}
			let t73 = bic_r(t49, t51);
			if any(&t73) {
				let t74 = splat(43u32);
				let t75 = ceq_r(x4, t74);
				let t76 = and_r(t73, t75);
				if any(&t76) {
					loop {
						let t77 = words8(t76);
						for j in 0..32 { if t77[j] != 0 { core::ptr::write_bytes(((x9.as_mut_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(16)) as *mut u8, 0, 16); } }
						let t78 = ix_on(t76, t0);
						let t79 = ld_u64((x0b).wrapping_add((168u64) as usize) as *const u8, t78, 200);
						let t80 = iota(0u32);
						let t81 = words8(t80);
						stj_u64(t76, t79, |j| ((x9.as_mut_ptr() as *const u8) as *mut u8).add(t81[j] as usize * 16));
						let t82 = cat_w(lo(x2), [Z; 8]);
						let t83 = words8(t80);
						stj_u64(t76, t82, |j| ((x9.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t83[j] as usize * 16));
						let t84: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<4>(t80[r]));
						let t85: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<28>(t80[r]));
						let t86 = cat_w(t84, t85);
						let t87 = add64(splat64((((x9.as_mut_ptr() as *const u8)) as usize as u64)), t86);
						let t88 = cat_w(lo(t87), hi(t87));
						ib4accc27c4548351(l, lid0, t76, x1b, x1i, 6u32, t88);
						if !(((0i32) != 0)) { break; }
					}
				}
				let t89 = bic_r(t73, t75);
				if any(&t89) {
					let mut t90 = t89;
					loop {
						(*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(t90, x2, (*(core::ptr::addr_of_mut!((*x3)) as *mut [[uint32x4_t; 8]; 1]))[0]);
						let t91 = splat(2u32);
						res = bsl_r(t90, t91, res);
						live = bic_r(live, t90);
						t90 = and_r(t90, live);
						if any(&t90) {
							let t92 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
							t90 = and_r(t90, t92);
						}
						if !(any(&t90)) { break; }
					}
				}
			}
		}
	}
	if any(&live) {
		let t93 = splat(4294967295u32);
		res = bsl_r(live, t93, res);
		live = bic_r(live, live);
	}
	res
}

/// `ukl_atomic_add`.
#[inline(always)]
pub(super) unsafe fn i4495698c5e742f9c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = words16(x0);
	let t1 = words8(x1);
	let mut t2 = [0u32; 32];
	let t3 = words8(live);
	for j in 0..32 { if t3[j] != 0 { t2[j] = AtomicU32::from_ptr(((((t0[32 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32)).fetch_add((t1[j] as u32), Relaxed) as u32; } }
	return res;
}

/// `runs_claim`.
#[inline(never)]
pub(super) unsafe fn i453bbed9668886f2(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x2, mut x3] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add64(x0, splat64(332u64));
	x2 = lda_u32(t0, live);
	let t1 = add64(x0, splat64(336u64));
	x3 = i80271ceade114d9a(l, lid0, live, t1, x1);
	let t2 = add_r(x3, x1);
	let t3 = cgt_r(t2, x2);
	let t4 = and_r(live, t3);
	if any(&t4) {
		let t5 = add64(x0, splat64(340u64));
		let t6 = add_r(x3, x1);
		let t7 = cgt_r(x3, x2);
		let mut t8 = [Z; 8];
		let t9 = and_r(t4, t7);
		let t10 = bic_r(t4, t7);
		{
			t8 = bsl_r(t9, x3, t8);
		}
		{
			t8 = bsl_r(t10, x2, t8);
		}
		let t11 = sub_r(t6, t8);
		let t12 = i4495698c5e742f9c(l, lid0, t4, t5, t11);
		let t13 = splat(4294967295u32);
		res = bsl_r(t4, t13, res);
		live = bic_r(live, t4);
	}
	if any(&live) {
		res = bsl_r(live, x3, res);
		live = bic_r(live, live);
	}
	res
}

/// `clif_f16_checkpoint`.
#[inline(never)]
pub(super) unsafe fn i4631c6e7df163db5(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let [mut x3, mut x4] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 16];
	x3 = i17bbadc2c6bf636e(l, lid0, live, x0, x1, 3u32);
	let t0: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32(((7u32) & 31) as i32))));
	x4 = ifcd263dbd07d4c81(l, lid0, live, x0, x1, 4u32, t0);
	let t1 = splat(((1024u32).checked_div(8u32).unwrap_or(0)).wrapping_sub(1u32));
	let t2 = and_r(x2, t1);
	let t3 = mul_r(t2, x3);
	let t4 = i885df60e8180445f(l, lid0, live, x0, x1, x4, t3, 8u32);
	let t5 = i782cd39214e5e9d5(l, lid0, live, x3);
	res = and_r(t4, t5);
	return res;
}

/// `order_open_items_n`.
#[inline(never)]
pub(super) unsafe fn i463ed7ec0e8168f5(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6_120 = [Z; 8];
	let mut x7 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(((x1) as usize as u64));
	let t1 = splat64(((x2) as usize as u64));
	let t2 = ica7389230d298e3d(l, lid0, live, arg0, t0, t1);
	let t3 = iota(0u32);
	let t4 = ix_on(live, t3);
	let t5 = ld_u8((t2.as_ptr() as *const u8).wrapping_add(120) as *const u8, t4, 128);
	x6_120 = tst_r(t5, t5);
	let t6 = splat64(((arg0) as usize as u64));
	let t7 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = i335cdf2d5e145d93(l, lid0, live, t6, t7);
	let t8 = addrs_w(x7, live);
	let mut t9 = [Z; 8];
	let t10 = and_r(live, x6_120);
	let t11 = bic_r(live, x6_120);
	{
		let t12 = [Z; 8];
		t9 = bsl_r(t10, t12, t9);
	}
	{
		let t13 = splat(1u32);
		t9 = bsl_r(t11, t13, t9);
	}
	res = t9;
	return res;
}

/// `kill_place`.
#[inline(never)]
pub(super) unsafe fn i470fb7775e1d9bf9(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: [uint32x4_t; 8], x5: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15] = [[Z; 8]; 10];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(16u32);
	x6 = mul_r(x4, t0);
	let mut t1x = [0u32; 32];
	let mut t1y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t1x.as_mut_ptr().add(4 * r), x5[r]); vst1q_u32(t1y.as_mut_ptr().add(4 * r), x6[r]); }
	for j in 0..32 { t1x[j] = (t1x[j] as u32).checked_div(t1y[j] as u32).unwrap_or(0) as u32; }
	let t2: [uint32x4_t; 8] = [vld1q_u32(t1x.as_ptr().add(0)), vld1q_u32(t1x.as_ptr().add(4)), vld1q_u32(t1x.as_ptr().add(8)), vld1q_u32(t1x.as_ptr().add(12)), vld1q_u32(t1x.as_ptr().add(16)), vld1q_u32(t1x.as_ptr().add(20)), vld1q_u32(t1x.as_ptr().add(24)), vld1q_u32(t1x.as_ptr().add(28))];
	x7 = mul_r(t2, x6);
	let mut t3x = [0u32; 32];
	let mut t3y = [0u32; 32];
	for r in 0..8 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x5[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), x4[r]); }
	for j in 0..32 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	let t4: [uint32x4_t; 8] = [vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4)), vld1q_u32(t3x.as_ptr().add(8)), vld1q_u32(t3x.as_ptr().add(12)), vld1q_u32(t3x.as_ptr().add(16)), vld1q_u32(t3x.as_ptr().add(20)), vld1q_u32(t3x.as_ptr().add(24)), vld1q_u32(t3x.as_ptr().add(28))];
	x8 = mul_r(t4, x4);
	let t5 = splat(4u32);
	let t6 = mul_r(t5, x5);
	let t7 = add_r(x2, t6);
	let t8: [uint32x4_t; 8] = lo(t7);
	let t9 = add64(x1, cat_w(t8, [Z; 8]));
	x9 = lda_u32(t9, live);
	let t10 = sub_r(x5, x8);
	x10 = add_r(x7, t10);
	let t11 = sub_r(x3, x7);
	let t12 = clt_r(t11, x6);
	let mut t13 = [Z; 8];
	let t14 = and_r(live, t12);
	let t15 = bic_r(live, t12);
	{
		t13 = bsl_r(t14, x3, t13);
	}
	{
		let t16 = add_r(x7, x6);
		t13 = bsl_r(t15, t16, t13);
	}
	x11 = t13;
	x12 = x7;
	let mut t17 = live;
	loop {
		// Lanes part: each its own rounds.
		let t18 = clt_r(x12, x11);
		t17 = and_r(t17, t18);
		if !(any(&t17)) { break; }
		let mut t19 = [Z; 8];
		let t20 = ceq_r(x12, x8);
		let t21 = and_r(t17, t20);
		if any(&t21) {
			t19 = orr_r(t19, t21);
		}
		let t22: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t17[r], live[r]), t19[r]));
		if any(&t22) {
			x13 = x12;
			let t23 = sub_r(x11, x12);
			let t24 = clt_r(t23, x4);
			let mut t25 = [Z; 8];
			let t26 = and_r(t22, t24);
			let t27 = bic_r(t22, t24);
			{
				t25 = bsl_r(t26, x11, t25);
			}
			{
				let t28 = add_r(x12, x4);
				t25 = bsl_r(t27, t28, t25);
			}
			x14 = t25;
			let mut t29 = t22;
			loop {
				// Lanes part: each its own rounds.
				let t30 = clt_r(x13, x14);
				t29 = and_r(t29, t30);
				if !(any(&t29)) { break; }
				let t31 = add_r(x13, x14);
				x15 = core::array::from_fn(|r| vshlq_u32(t31[r], vdupq_n_s32(-1)));
				let t32 = mul_r(t5, x15);
				let t33 = add_r(x2, t32);
				let t34: [uint32x4_t; 8] = lo(t33);
				let t35 = add64(x1, cat_w(t34, [Z; 8]));
				let t36 = lda_u32(t35, t29);
				let t37 = i6ea70dedc8a0a76c(l, lid0, t29, x0b, x0i, t36, x9);
				let t38 = and_r(t29, t37);
				{
					let t39 = splat(1u32);
					let t40 = add_r(x15, t39);
					x13 = bsl_r(t38, t40, x13);
				}
				let t41 = bic_r(t29, t37);
				{
					x14 = bsl_r(t41, x15, x14);
				}
			}
			let t42 = sub_r(x13, x12);
			let t43 = add_r(x10, t42);
			x10 = bsl_r(t22, t43, x10);
		}
		let t44 = and_r(t17, live);
		let t45 = add_r(x12, x4);
		x12 = bsl_r(t44, t45, x12);
	}
	if any(&live) {
		res = bsl_r(live, x10, res);
		live = bic_r(live, live);
	}
	res
}

/// `clif_t_hop`.
#[inline(never)]
pub(super) unsafe fn i4739ec65ac1b3af8(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = add_r(x2, x3);
	let t1 = splat(1u32);
	let t2 = add_r(x2, t1);
	let t3 = iea075fc73dd7856a(l, lid0, live, t0, t2);
	let t4 = add64(x1, splat64(((((4u32).checked_div(4u32).unwrap_or(0)) as u64)).wrapping_mul(4u64)));
	let t5 = lda_u32(t4, live);
	let t6 = ic66877c3eb8a5d9c(l, lid0, live, t3, t5);
	let t7 = add_r(x2, t1);
	res = iea075fc73dd7856a(l, lid0, live, t6, t7);
	return res;
}

/// `order_seal_items_n`.
#[inline(never)]
pub(super) unsafe fn i477d7890511105fa(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6_120 = [Z; 8];
	let mut x7 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(((x1) as usize as u64));
	let t1 = splat64(((x2) as usize as u64));
	let t2 = ica7389230d298e3d(l, lid0, live, arg0, t0, t1);
	let t3 = iota(0u32);
	let t4 = ix_on(live, t3);
	let t5 = ld_u8((t2.as_ptr() as *const u8).wrapping_add(120) as *const u8, t4, 128);
	x6_120 = tst_r(t5, t5);
	let t6 = splat64(((arg0) as usize as u64));
	let t7 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = i335cdf2d5e145d93(l, lid0, live, t6, t7);
	let t8 = addrs_w(x7, live);
	let mut t9 = [Z; 8];
	let t10 = and_r(live, x6_120);
	let t11 = bic_r(live, x6_120);
	{
		let t12 = [Z; 8];
		t9 = bsl_r(t10, t12, t9);
	}
	{
		let t13 = splat(1u32);
		t9 = bsl_r(t11, t13, t9);
	}
	res = t9;
	return res;
}

/// `cache_is_key`.
#[inline(never)]
pub(super) unsafe fn i47985443d136476e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0: [uint32x4_t; 8] = lo(x1);
	let t1 = add64(x0, cat_w(t0, [Z; 8]));
	let t2 = lda_u32(t1, live);
	let t3 = cne_r(t2, x2);
	let t4 = splat(4u32);
	let t5 = add_r(x1, t4);
	let t6: [uint32x4_t; 8] = lo(t5);
	let t7 = add64(x0, cat_w(t6, [Z; 8]));
	let t8 = lda_u32(t7, live);
	let t9 = cne_r(t8, x3);
	let t10 = orr_r(t3, t9);
	let t11 = and_r(live, t10);
	{
		let t12 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(t11, t12, res);
		live = bic_r(live, t11);
	}
	if any(&live) {
		x5 = 0u32;
		let mut t13 = live;
		loop {
			// Lanes part: each its own rounds.
			let t14 = splat(x5);
			let t15 = clt_r(t14, x3);
			t13 = and_r(t13, t15);
			if !(any(&t13)) { break; }
			let t16 = i8150f7a37d234bd7(l, lid0, t13, x0, x1, x5);
			let t17 = add64(x4, splat64((((x5) as u64)).wrapping_mul(4u64)));
			let t18 = lda_u32(t17, t13);
			let t19 = cne_r(t16, t18);
			let t20 = and_r(t13, t19);
			{
				let t21 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
				res = bsl_r(t20, t21, res);
				live = bic_r(live, t20);
			}
			let t22 = and_r(t13, live);
			let t23 = x5;
			x5 = (x5).wrapping_add(1u32);
			t13 = and_r(t13, live);
		}
		if any(&live) {
			let t24 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(live, t24, res);
			live = bic_r(live, live);
		}
	}
	res
}

/// `order_passes_more`.
#[inline(never)]
pub(super) unsafe fn i47c65baa010f8482(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let [mut x6_92, mut x6_112] = [[Z; 8]; 2];
	let mut x7 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(((x1) as usize as u64));
	let t1 = splat64(((x2) as usize as u64));
	let t2 = ica7389230d298e3d(l, lid0, live, arg0, t0, t1);
	let t3 = iota(0u32);
	let t4 = ix_on(live, t3);
	x6_92 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(92) as *const u8, t4, 128);
	let t5 = ix_on(live, t3);
	x6_112 = ld_u32((t2.as_ptr() as *const u8).wrapping_add(112) as *const u8, t5, 128);
	let t6 = splat64(((arg0) as usize as u64));
	let t7 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = i335cdf2d5e145d93(l, lid0, live, t6, t7);
	let t8 = addrs_w(x7, live);
	res = i1841cd4003c69111(l, lid0, live, x7, x6_112, x6_92);
	return res;
}

/// `ix_rank`.
#[inline(never)]
pub(super) unsafe fn i47f96667c9a515f7(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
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
			let t13 = i49e51b4e0e2fa993(l, lid0, t11, x0b, x0i, x6, x2);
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

/// `kept_of`.
#[inline(never)]
pub(super) unsafe fn i48a42912f31eb31c(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: [uint32x4_t; 16], x5: [uint32x4_t; 8], x6: *const u8, x7: [uint32x4_t; 8], x8: [uint32x4_t; 16], x9: [uint32x4_t; 8], x10: u32) -> [uint32x4_t; 8] {
    let a0: u32 = (x1.wrapping_add(4u64 as usize) as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x12, mut x13] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i934bee8f0ae348a1(l, lid0, live, arg0, a0, x2, x4);
	x12 = [Z; 8];
	let t1 = iota(0u32);
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(112)));
	let t3: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(112)));
	let t4 = cat_w(lo(t2), lo(t3));
	let t5 = add64(splat64((((t0.as_ptr() as *const u8)) as usize as u64)), t4);
	let t6 = cat_w(lo(t5), hi(t5));
	x13 = i92188b4c0cf2cf9b(l, lid0, live, t6);
	let mut t7 = live;
	loop {
		// Lanes part: each its own rounds.
		let t8 = splat(4294967295u32);
		let t9 = cne_r(x13, t8);
		t7 = and_r(t7, t9);
		if !(any(&t7)) { break; }
		let mut t10 = [Z; 8];
		let t11 = ie185faf56f24debc(l, lid0, t7, arg0, x1, x13);
		let t12 = mvn_r(t11);
		let t13 = and_r(t7, t12);
		if any(&t13) {
			t10 = orr_r(t10, t13);
		}
		let t14: [uint32x4_t; 8] = core::array::from_fn(|r| vbicq_u32(vandq_u32(t7[r], live[r]), t10[r]));
		if any(&t14) {
			if ((x6) != (((0u64) as u64 as usize as *const u8))) {
				x14 = 0u32;
				loop {
					// Rounds of one condition: every lane goes on.
					if !(((x14) < (x3))) { break; }
					let t15 = add_r(x7, x12);
					let t16 = splat64(((arg0) as usize as u64));
					let t17 = splat(a0);
					let t18 = splat(x14);
					let t19 = i196bcfb8995b5b01(l, lid0, t14, t16, t17, x13, t18);
					let t20 = splat64(((x6) as usize as u64));
					i7849c5cca2f2af3c(l, lid0, t14, t20, t15, x14, t19);
					let t21 = x14;
					x14 = (x14).wrapping_add(1u32);
				}
				let t22 = add_r(x7, x12);
				let t23 = splat64(((x6) as usize as u64));
				i8354c0011105e940(l, lid0, t14, t23, t22, x5);
			}
			let t24 = ne64(x8, splat64(0u64));
			let t25 = splat(x10);
			let t26 = ceq_r(x5, t25);
			let t27 = and_r(t24, t26);
			let t28 = and_r(t27, t14);
			if any(&t28) {
				let t29 = add_r(x9, x12);
				i570362f56da570fd(l, lid0, t14, x8, t29, x4);
			}
			let t30 = x12;
			x12 = sub_r(x12, t14);
		}
		let t31 = and_r(t7, live);
		let t32: [uint32x4_t; 8] = core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(112)));
		let t33: [uint32x4_t; 8] = core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(112)));
		let t34 = cat_w(lo(t32), lo(t33));
		let t35 = add64(splat64((((t0.as_ptr() as *const u8)) as usize as u64)), t34);
		let t36 = cat_w(lo(t35), hi(t35));
		let t37 = i92188b4c0cf2cf9b(l, lid0, t31, t36);
		x13 = bsl_r(t31, t37, x13);
	}
	if any(&live) {
		res = bsl_r(live, x12, res);
		live = bic_r(live, live);
	}
	res
}

/// `sk_count`.
#[inline(never)]
pub(super) unsafe fn i48fbc30fa6886ba1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 16]) {
	let mut x3 = [Z; 8];
	let mut live = k;
	if !any(&live) { return; }
	x3 = i38d9e425a9a89bac(l, lid0, live, x1);
	let t0 = add64(x0, splat64(336u64));
	let t1: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r]));
	let t2: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r]));
	let t3 = cat_w(t1, t2);
	let t4 = add64(t0, t3);
	let t5 = lda_u32(t4, live);
	let t6 = i418b6eb0f5b75b66(l, lid0, live, x1);
	let t7: [uint32x4_t; 8] = lo(x2);
	let t8 = mul_r(t6, t7);
	let t9 = add_r(t5, t8);
	let t10 = add64(x0, splat64(336u64));
	let t11: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r]));
	let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r]));
	let t13 = cat_w(t11, t12);
	let t14 = add64(t10, t13);
	sta_u32(t14, live, t9);
}

/// `clif_bloom_hash`.
#[inline(never)]
pub(super) unsafe fn i49512e7e16c42d4f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: u64, x2: [uint32x4_t; 16]) -> [uint32x4_t; 16] {
	let mut x3: u64 = 0;
	let [mut x5, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20] = [[Z; 8]; 15];
	let [mut x4, mut x6, mut x21, mut x22, mut x23, mut x24] = [[Z; 16]; 6];
	let mut live = k;
	let mut res = [Z; 16];
	x3 = 0u64;
	x4 = splat64(0u64);
	x3 = x1;
	x4 = x2;
	x5 = lo(x4);
	x6 = shr64(x4, ((32u64) as u32));
	x7 = lo(x6);
	let t0 = splat(((18446744072069020081u64) as u32));
	x8 = mul_r(x7, t0);
	x9 = eor_r(x5, x8);
	x10 = core::array::from_fn(|r| vshlq_u32(x9[r], vnegq_s32(vdupq_n_s32(((16u32) & 31) as i32))));
	x11 = eor_r(x9, x10);
	let t1 = splat(((18446744071661406827u64) as u32));
	x12 = mul_r(x11, t1);
	x13 = core::array::from_fn(|r| vshlq_u32(x12[r], vnegq_s32(vdupq_n_s32(((13u32) & 31) as i32))));
	x14 = eor_r(x12, x13);
	let t2 = splat(((18446744072681074229u64) as u32));
	x15 = mul_r(x14, t2);
	x16 = core::array::from_fn(|r| vshlq_u32(x15[r], vnegq_s32(vdupq_n_s32(((16u32) & 31) as i32))));
	x17 = eor_r(x15, x16);
	let t3 = splat(668265263u32);
	x18 = mul_r(x17, t3);
	x19 = core::array::from_fn(|r| vshlq_u32(x18[r], vnegq_s32(vdupq_n_s32(((15u32) & 31) as i32))));
	x20 = eor_r(x18, x19);
	x21 = cat_w(lo(x17), [Z; 8]);
	x22 = cat_w(lo(x20), [Z; 8]);
	x23 = shl64(x22, ((32u64) as u32));
	x24 = orr_r(x23, x21);
	res = x24;
	return res;
}

/// `rr_counted`.
#[inline(never)]
pub(super) unsafe fn i49649507f09e4211(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = i2fbcb23ccdec153b(l, lid0, live, x0, x1);
	let t1 = mvn_r(t0);
	let t2 = and_r(live, t1);
	let mut t3: [uint32x4_t; 8] = t1;
	if any(&t2) {
		let t4 = i93348e91ec15e7a7(l, lid0, t2, x0, x1);
		let t5 = splat(51u32);
		let t6 = clt_r(t4, t5);
		t3 = bsl_r(t2, t6, t3);
	}
	res = t3;
	return res;
}

/// `r64`.
#[inline(always)]
pub(super) unsafe fn i496d2f7bebc13b53(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	let t0 = splat(63u32);
	let t1 = add_r(x0, t0);
	let t2 = splat(!(63u32));
	res = and_r(t1, t2);
	return res;
}


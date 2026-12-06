//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `probe_of_cols`.
pub(super) unsafe fn i6ee0a3cce9d92274(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<4>, x3: R<2>, x4: R<4>, x5: R<2>) -> [[u8; 208]; 8] {
	let mut x6 = [[0u8; 208]; 8];
	let mut live = k;
	let mut res: [[u8; 208]; 8] = [[0u8; 208]; 8];
	if !any(&live) { return res; }
	let t0 = i4adc73ec7020fc0b(l, lid0, live, x0, x1);
	let t1 = words2(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
	let t2 = iota(0u32);
	let t3 = words2(t2);
	stj_u32(live, x5, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(136u64 as usize) as *mut u8).add(t3[j] as usize * 208));
	let t4 = words2(t2);
	stj_u64(live, x2, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t4[j] as usize * 208));
	let t5 = words2(t2);
	stj_u32(live, x3, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(128u64 as usize) as *mut u8).add(t5[j] as usize * 208));
	let t6 = words2(t2);
	stj_u64(live, x4, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t6[j] as usize * 208));
	let t7 = words2(t2);
	stj_u64(live, x4, |j| ((x6.as_mut_ptr() as *const u8).wrapping_add(120u64 as usize) as *mut u8).add(t7[j] as usize * 208));
	for j in 0..8 { { res[j] = (((x6.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *const [u8; 208]).read_unaligned(); } }
	return res;
}

/// `clif_f16_number`.
pub(super) unsafe fn i6ee6f88f6e6b6aa5(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4, mut x5] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
	let t1 = i8c4b0bf47ab15e17(l, lid0, live, x0, x1, 0u32, t0);
	let t2 = splat(1023u32);
	let t3 = x2 & t2;
	let t4 = ic65a01c882b55ec6(l, lid0, live, x0, x1, t1, t3, 1u32);
	x3 = lo(t4);
	x4 = iac9fa283c5a82b22(l, lid0, live, x0, x1, 76u32);
	let t5 = clt_r(x3, x4);
	let t6 = live & t5;
	{
		res = bsl_r(t6, x3, res);
		live = live & !t6;
	}
	if any(&live) {
		let t7: R<4>;
		let t8 = bits(&live);
		let t9 = words4(x0);
		let t10 = words4(x1);
		let t11 = words2(x2);
		let mut t12 = [0u32; 16];
		let mut t13 = t8;
		while t13 != 0 {
			let j = t13.trailing_zeros() as usize;
			t13 &= t13 - 1;
			let t14 = i9ffe2023ea0d1fe7(l, lid0, ((t9[8 + j] as u64) << 32 | t9[j] as u64) as usize as *const u8, ((t10[8 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8, 0u32, t11[j]);
			let t15: u64 = t14;
			t12[j] = t15 as u32;
			t12[8 + j] = (t15 >> 32) as u32;
		}
		t7 = regs4(t12);
		x5 = lo(t7);
		let t16 = x3 - x4;
		let t17: R<2>;
		let t18 = bits(&live);
		if t18.count_ones() <= 2 {
			let t19 = words4(x0);
			let t20 = words4(x1);
			let mut t21 = [0u32; 8];
			let mut t22 = t18;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = ie952ef4b7529861b(l, lid0, splat(u32::MAX), ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, ((t20[8 + j] as u64) << 32 | t20[j] as u64) as usize as *const u8, 80u32);
				t21[j] = t23;
			}
			t17 = regs2(t21);
		} else {
			t17 = iac9fa283c5a82b22(l, lid0, live, x0, x1, 80u32);
		}
		let t24 = t16 * t17;
		let t25 = x4 + t24;
		let t26 = t25 + x5;
		res = bsl_r(live, t26, res);
		live = live & !live;
	}
	res
}

/// `wv_find`.
pub(super) unsafe fn i6ef184c6712c21d3(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: R<2>, x9: R<2>, x10: R<2>, x11: u32, x12: u32) -> R<2> {
	let mut x13: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x14, mut x16] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x13 = (x7.wrapping_add(320usize) as *const u32).read_unaligned().wrapping_sub(1u32);
	let t0 = idea83360a710abb4(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x8, x9, x10);
	let t1 = splat(x13);
	x14 = t0 & t1;
	x15 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = splat(if x15 <= x13 { u32::MAX } else { 0 });
		t2 = t2 & t3;
		if !any(&t2) { break; }
		let t4 = splat(4u32);
		let t5 = t4 * x14;
		let t6 = Z2;
		let t7 = t5 + t6;
		let t8 = t4 * t7;
		let t9 = splat(384u32);
		let t10 = t9 + t8;
		let t11 = ix_on(t2, t10);
		x16 = ld_u32(x7 as *const u8, t11, 1);
		let t12 = ceq_r(x16, t6);
		let t13 = t2 & t12;
		{
			let t14 = splat(4294967295u32);
			res = bsl_r(t13, t14, res);
			live = live & !t13;
		}
		let t15 = t2 & live;
		if any(&t15) {
			let t16 = splat(1u32);
			let t17 = x16 - t16;
			let t18 = i44ea7862af04affb(l, lid0, t15, arg0, x1, x2, x3, x4, x5, x6, x8, x9, x10, t17, x11, x12);
			let t19 = t15 & t18;
			{
				res = bsl_r(t19, x14, res);
				live = live & !t19;
			}
			let t20 = t15 & live;
			if any(&t20) {
				let t21 = x14 + t16;
				let t22 = splat(x13);
				x14 = t21 & t22;
			}
		}
		let t23 = t2 & live;
		let t24 = x15;
		x15 = x15.wrapping_add(1u32);
		t2 = t2 & live;
	}
	if any(&live) {
		let t25 = splat(4294967295u32);
		res = bsl_r(live, t25, res);
		live = live & !live;
	}
	res
}

/// `intern_made_scan_items_inner`.
pub(super) unsafe fn i6ef217e3c97114cb(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = icb1ec1eda8131f9b(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = icb1ec1eda8131f9b(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `delta_below`.
pub(super) unsafe fn i6f108149736d4ed5(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(64u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(809911634u32);
	let t3 = ceq_r(t1, t2);
	let t4 = x0 + splat64(68u64);
	let t5 = lda_u32(t4, live);
	let t6 = Z2;
	let t7 = cgt_r(t5, t6);
	let t8 = t3 & t7;
	let mut t9 = Z2;
	let t10 = live & t8;
	let t11 = live & !t8;
	{
		let t12 = x0 + splat64(72u64);
		let t13 = lda_u32(t12, t10);
		t9 = bsl_r(t10, t13, t9);
	}
	{
		let t14 = splat(4294967295u32);
		t9 = bsl_r(t11, t14, t9);
	}
	res = t9;
	return res;
}

/// `wave_head_count_items_inner`.
pub(super) unsafe fn i6f1dc9395aee50b9(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = id00edba513386468(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = id00edba513386468(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `runs_get`.
pub(super) unsafe fn i6f40dc79b0e1cf37(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> i64 {
	let mut x3: u64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	x3 = (x0.wrapping_add((472u32.wrapping_add(8u32.wrapping_mul(x2)) as u64) as usize) as *const u64).read_unaligned();
	let t0: i64;
	if (((((x0.wrapping_add((((376u32).wrapping_add(x2)) as u64) as usize) as *const u8).read_unaligned()) as u32)) != (0u32)) {
		t0 = (x0.wrapping_add(x3.wrapping_add(8u32.wrapping_mul(x1) as u64) as usize) as *const i64).read_unaligned();
	} else {
		t0 = (x0.wrapping_add(x3.wrapping_add(4u32.wrapping_mul(x1) as u64) as usize) as *const i32).read_unaligned() as i64;
	}
	res = t0;
	return res;
}

/// `row_before`.
pub(super) unsafe fn i6f412e9793d8b4e4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2b: *const u8, x2i: R<2>, x3: R<2>) -> R<2> {
    let a0: u32 = (x0.wrapping_add(56usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(24usize) as *const *const u8).read_unaligned();
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x4 < a0 { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		x5 = (a1.wrapping_add((x4 as u64) as usize) as *const u8).read_unaligned() as u32;
		let t2 = splat(x5);
		x6 = iafd14c18336caf38(l, lid0, t0, x0, x1, t2);
		let t3 = splat(x5);
		x7 = i86d79f21cbc1c474(l, lid0, t0, x2b, x2i, x3, t3);
		let t4 = ne64(x6, x7);
		let t5 = t0 & t4;
		{
			let t6 = lt64s(x6, x7);
			res = bsl_r(t5, t6, res);
			live = live & !t5;
		}
		let t7 = t0 & live;
		let t8 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t9, res);
		live = live & !live;
	}
	res
}

/// `rr_text`.
pub(super) unsafe fn i6f522408235fa469(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> [[u8; 24]; 8] {
	let mut x2_16: bool = false;
	let mut x2_17: u8 = 0;
	let mut x2_18: u16 = 0;
	let mut x2_20: u32 = 0;
	let [mut x2_8, mut x2_12] = [Z2; 2];
	let mut x2_0 = Z4;
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	if !any(&live) { return res; }
	x2_0 = splat64((0usize as *const u8) as usize as u64);
	let t0 = addrs_w(x2_0, live);
	let t1 = Z2;
	x2_8 = t1;
	x2_12 = t1;
	x2_16 = false;
	x2_17 = 0u8;
	x2_18 = 0u16;
	x2_20 = 0u32;
	let t2 = addrs_w(x0, live);
	x2_0 = ldj_u64(|j| (t2[j] as *const u8) as *const u8);
	let t3 = addrs_w(x2_0, live);
	let t4 = x0 + splat64(8u64);
	let t5: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t6 = ldj_u64(|j| (t5[j] as *const u8) as *const u8);
	let t7 = x0 + splat64(40u64);
	let t8: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(40u64 as u64 as usize));
	x2_8 = i83c91bf0d058a1d6(l, lid0, live, t6, t7, x1);
	let t9 = x0 + splat64(8u64);
	let t10: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(8u64 as u64 as usize));
	let t11 = ldj_u64(|j| (t10[j] as *const u8) as *const u8);
	let t12 = x0 + splat64(40u64);
	let t13: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(40u64 as u64 as usize));
	x2_12 = i7f37d605964808df(l, lid0, live, t11, t12, x1);
	x2_16 = 0i32 != 0;
	let mut t14 = [[0u8; 24]; 8];
	let t15 = words4(x2_0);
	let t16 = words2(x2_8);
	let t17 = words2(x2_12);
	for j in 0..8 { (t14[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t15[8 + j] as u64) << 32 | t15[j] as u64) as usize as *const u8); (t14[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t16[j]); (t14[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t17[j]); (t14[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t14[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t14[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t14[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..8 { { res[j] = (((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `src_get`.
pub(super) unsafe fn i6f540e9ca254dc0e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> R<4> {
    let a0: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
	let mut x5: u32 = 0;
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	if ((a0) != (((0u64) as u64 as usize as *const u8))) {
		let t0 = i6f40dc79b0e1cf37(l, lid0, live, a0, x1, x2);
		res = splat64(t0 as u64);
		return res;
	}
	let t1 = splat(x1);
	let t2 = iea6fa43b7b742426(l, lid0, live, x0, t1, &mut x3, &mut x4);
	let mut t3 = Z4;
	let t4 = live & x4;
	let t5 = live & !x4;
	if any(&t4) {
		let t6 = splat64(a1 as usize as u64);
		let t7 = splat(a2);
		let t8 = splat(x2);
		let t9 = ibc47929f9d0a8856(l, lid0, t4, t6, t7, x3, t8);
		t3 = bsl_w(t4, t9, t3);
	}
	if any(&t5) {
		let t10 = splat(x2);
		let t11 = i5cc1bed2d3229447(l, lid0, t5, t2.as_ptr(), x3, t10);
		t3 = bsl_w(t5, t11, t3);
	}
	res = t3;
	return res;
}

/// `ch_binds_var`.
pub(super) unsafe fn i6f846ffac2ebf84d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: R<4>, x3: R<4>, x4: R<2>, x5: R<4>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x8 = Z2;
	let [mut x6, mut x7] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(a0 as usize as u64);
	let t1 = splat(a1);
	let t2 = splat(4u32);
	x6 = ib22974c45b223b2c(l, lid0, live, t0, t1, x4, t2);
	let t3 = i655228825d41843c(l, lid0, live, x1, 27u32);
	let t4 = eq64(x6, t3);
	let t5 = live & t4;
	if any(&t5) {
		let t6 = i13051206617fb895(l, lid0, t5, x0, x4);
		let t7 = i01879d3765351561(l, lid0, t5, x0, x4);
		let t8 = splat64(((-1i32) as i64) as u64);
		x8 = ie1c1eedb49888e82(l, lid0, t5, x0, x2, x3, t6, t7, t8);
		let t9 = splat(4294967295u32);
		let t10 = cne_r(x8, t9);
		let t11 = t5 & t10;
		let mut t12: R<2> = t10;
		if any(&t11) {
			let t13 = cat_w(lo(x8), Z2);
			let t14 = ic09a6fd44be45b2f(l, lid0, t11, x0, x2, t13, &mut x7);
			let t15 = splat(1u32);
			let t16 = ceq_r(t14, t15);
			t12 = bsl_r(t11, t16, t12);
		}
		let t17 = eq64(x7, x5);
		let t18 = t12 & t17;
		res = bsl_r(t5, t18, res);
		live = live & !t5;
	}
	if any(&live) {
		let t19: R<4>;
		let t20 = bits(&live);
		if t20.count_ones() <= 2 {
			let t21 = words4(x1);
			let mut t22 = [0u32; 16];
			let mut t23 = t20;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), ((t21[8 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8, 24u32);
				let t25: u64 = t24 as u64;
				t22[j] = t25 as u32;
				t22[8 + j] = (t25 >> 32) as u32;
			}
			t19 = regs4(t22);
		} else {
			t19 = i655228825d41843c(l, lid0, live, x1, 24u32);
		}
		let t26 = eq64(x6, t19);
		let t27 = live & t26;
		let mut t28: R<2> = t26;
		if any(&t27) {
			let t29 = i2e9e1a21b568a077(l, lid0, t27, x0, x1, x2, x3, x4, x5);
			t28 = bsl_r(t27, t29, t28);
		}
		res = bsl_r(live, t28, res);
		live = live & !live;
	}
	res
}

/// `seq_b`.
pub(super) unsafe fn i6fba4a318daf0acb(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> [[u8; 32]; 8] {
	let mut x3_16: u32 = 0;
	let mut x3_28: u32 = 0;
	let [mut x3_0, mut x3_4, mut x3_8, mut x3_12, mut x3_20, mut x3_24] = [Z2; 6];
	let mut live = k;
	let mut res: [[u8; 32]; 8] = [[0u8; 32]; 8];
	if !any(&live) { return res; }
	let t0 = Z2;
	let t1 = ceq_r(x2, t0);
	let mut t2 = Z2;
	let t3 = live & t1;
	let t4 = live & !t1;
	{
		let t5 = splat(3u32);
		t2 = bsl_r(t3, t5, t2);
	}
	{
		let t6 = splat(4u32);
		t2 = bsl_r(t4, t6, t2);
	}
	x3_0 = t2;
	x3_4 = x1;
	x3_8 = x2;
	x3_12 = x1;
	x3_16 = 0u32;
	let t7 = iota(x0i);
	let t8 = ix_on(live, t7);
	let t9 = ld_u64(x0b as *const u8, t8, 192);
	let t10 = ix_on(live, t7);
	let t11 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t10, 192);
	let t12 = t11 + x1;
	let t13 = i7ec964a92e5c1526(l, lid0, live, x0b, x0i, t12, t0, t0);
	let t14 = splat(56u32);
	let t15 = t13 + t14;
	let t16: R<2> = lo(t15);
	let t17 = t9 + cat_w(t16, Z2);
	let t18 = lda_u32(t17, live);
	x3_20 = t18 + x2;
	x3_24 = ibea17162546cb275(l, lid0, live, x0b, x0i, x1, x2, t0);
	x3_28 = 64u32;
	let mut t19 = [[0u8; 32]; 8];
	let t20 = words2(x3_0);
	let t21 = words2(x3_4);
	let t22 = words2(x3_8);
	let t23 = words2(x3_12);
	let t24 = words2(x3_20);
	let t25 = words2(x3_24);
	for j in 0..8 { (t19[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t20[j]); (t19[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t21[j]); (t19[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t22[j]); (t19[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t23[j]); (t19[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(x3_16); (t19[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t24[j]); (t19[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t25[j]); (t19[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x3_28); }
	for j in 0..8 { { res[j] = (((t19.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
	return res;
}

/// `wv_known`.
pub(super) unsafe fn i6fc59f1b4ef46230(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2> = lo(x1);
	let t1 = x0 + cat_w(t0, Z2);
	x2 = lda_u32(t1, live);
	let t2 = splat(2u32);
	let t3 = ceq_r(x2, t2);
	let t4 = splat(4u32);
	let t5 = ceq_r(x2, t4);
	let t6 = t3 | t5;
	let t7 = splat(5u32);
	let t8 = ceq_r(x2, t7);
	res = t6 | t8;
	return res;
}

/// `ukl_sg_inclusive_sum`.
#[inline]
pub(super) unsafe fn i6febb20068fdc779(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = i55f9ebaafbad9858(l, lid0, live, x0, x1);
	return res;
}

/// `sk_add_shared`.
pub(super) unsafe fn i6fecfff11814710f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>) -> R<4> {
	let [mut x3, mut x4] = [Z2; 2];
	let [mut x2, mut x5] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x2 = ia759442367c80db3(l, lid0, live, x1);
	x3 = id3920262b53e903a(l, lid0, live, x2);
	x4 = i43d0fbee369d1fce(l, lid0, live, x2);
	ib2ebf4934e4a0fa4(l, lid0, live, x0, x3, x4);
	let t0 = ice2ec0769c6f4f4a(l, lid0, live, x2);
	let t1 = i9d70ab63abee4082(l, lid0, live, x2);
	i5913919535e29cd7(l, lid0, live, x0.wrapping_add(336usize), t0, t1);
	if (((x0.wrapping_add(8usize) as *const u64).read_unaligned()) == (3u64)) {
		let t2 = ib0878767ac240d2f(l, lid0, live, x3, x4);
		let t3 = splat(1u32);
		i8a7bcc05fe540ca0(l, lid0, live, x0.wrapping_add(51536usize), t2, t3);
		res = splat64(0u64);
		return res;
	}
	let t4 = i68763132ef77cfc5(l, lid0, live, x0, x1);
	let t5: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t4[r])));
	let t6: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t4[r])));
	let t7 = cat_w(t5, t6);
	let t8 = splat64(x0.wrapping_add(2384usize) as usize as u64) + t7;
	let t9 = cat_w(lo(t8), hi(t8));
	let t10 = splat(1u32);
	let t11 = i1e5b5188ef48fa5e(l, lid0, live, t9, t10);
	x5 = cat_w(lo(t11), Z2);
	let t12 = splat64(2u64) * x5;
	res = t12 + splat64(1u64);
	return res;
}

/// `clif_rows_at`.
pub(super) unsafe fn i700e2779ad82688c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = 0u32;
	x5 = 0u32;
	x6 = 0u32;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x7 = (x0.wrapping_add((x4.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
	x8 = i71ceda5bf5278232(l, lid0, live, x0, x4, x6);
	x9 = ief37e0268e2e6fe0(l, lid0, live, x0, x8, x7, x5);
	res = x9;
	return res;
}

/// `wv_own_set_chain`.
pub(super) unsafe fn i706233bc64b08379(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> R<2> {
    let a0: *const u8 = (x0.wrapping_add(24usize) as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
    let a2: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a3: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a4: u32 = (x0.wrapping_add(40usize).wrapping_add(36usize) as *const u32).read_unaligned();
	let mut x1: u32 = 0;
	let mut x2: u32 = 0;
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i42df9b8a8d868343(l, lid0, live, a0, a1, 0u32);
	x1 = (a0.wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned();
	let t1 = i5360d3009e6c665d(l, lid0, live, a2, x1);
	let t2: u32 = (a2.wrapping_add((t1.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	x2 = i8b4ab68150035ed2(l, lid0, live, a2, x1, t2);
	let t3 = if0a5a4c89b79c623(l, lid0, live, a2, x2);
	let mut t4: bool = t3 != 6u32;
	if !t4 {
		t4 = i6e4935fbf878fea9(l, lid0, live, a2, x2);
	}
	if t4 {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t5 = i363b06b5ed58c25c(l, lid0, live, a2, x2);
	x3 = i2b9699e1792e407b(l, lid0, live, a3, t5);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x3, t6);
	let mut t8 = Z2;
	let t9 = live & t7;
	let t10 = live & !t7;
	{
		t8 = bsl_r(t9, t6, t8);
	}
	if any(&t10) {
		let t11: R<2>;
		let t12 = bits(&t10);
		if t12.count_ones() <= 2 {
			let t13 = words2(x3);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i32782b651db07a7e(l, lid0, splat(u32::MAX), a3, x0.wrapping_add(40usize), t13[j]);
				t14[j] = t16;
			}
			t11 = regs2(t14);
		} else {
			let t17 = splat64(a3 as usize as u64);
			t11 = ic7bc473933786b7b(l, lid0, t10, t17, x0.wrapping_add(40usize), x3);
		}
		t8 = bsl_r(t10, t11, t8);
	}
	x4 = t8;
	let t18 = cne_r(x4, t6);
	let t19 = live & t18;
	let mut t20: R<2> = t18;
	if any(&t19) {
		let t21 = splat(a4.wrapping_mul(8u32));
		let t22 = t21 + x4;
		let t23: R<2>;
		let t24 = bits(&t19);
		if t24.count_ones() <= 2 {
			let t25 = words2(t22);
			let mut t26 = [0u32; 8];
			let mut t27 = t24;
			while t27 != 0 {
				let j = t27.trailing_zeros() as usize;
				t27 &= t27 - 1;
				let t28 = icc4d9245d95b658a(l, lid0, splat(u32::MAX), a3, t25[j]);
				t26[j] = if t28 { u32::MAX } else { 0 };
			}
			t23 = regs2(t26);
		} else {
			let t29 = splat64(a3 as usize as u64);
			t23 = i8012ae76150c141c(l, lid0, t19, t29, t22);
		}
		t20 = bsl_r(t19, t23, t20);
	}
	res = t20;
	return res;
}

/// `rg_next`.
pub(super) unsafe fn i7070d7e2f660838b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = x1 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	let t4 = lda_u32(t3, live);
	let t5 = splat(4u32);
	let t6 = t5 * t4;
	let t7 = t0 + t6;
	let t8 = t5 * t7;
	res = x1 + t8;
	return res;
}

/// `enc_for_reads`.
pub(super) unsafe fn i708b60f102502794(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> [[u8; 64]; 8] {
	let mut x2: u32 = 0;
	let mut x3: u64 = 0;
	let [mut x4_0, mut x4_4, mut x4_8, mut x4_12, mut x4_16, mut x4_20, mut x4_24, mut x4_28, mut x4_32, mut x4_36, mut x4_40, mut x4_44, mut x4_48, mut x4_52, mut x4_56, mut x4_60] = [Z2; 16];
	let mut live = k;
	let mut res: [[u8; 64]; 8] = [[0u8; 64]; 8];
	if !any(&live) { return res; }
	let t0 = ib4940f469f105292(l, lid0, live, x0, 32u32);
	x3 = i15a3dc5b36c3c512(l, lid0, live, t0.as_ptr());
	let t1: R<2> = lo(x1);
	let t2 = ge64(splat64(x3), cat_w(t1, Z2));
	let t3: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x3 >= 2u64 { u32::MAX } else { 0 }), t2[r])));
	let t4 = t3 & live;
	if any(&t4) {
		let t5 = i3fc7d3a6ccc7683d(l, lid0, live, t0.as_ptr(), x1);
		let t6 = iota(0u32);
		let t7 = ix_on(live, t6);
		x4_0 = ld_u32((t5.as_ptr() as *const u8) as *const u8, t7, 64);
		let t8 = ix_on(live, t6);
		x4_4 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(4) as *const u8, t8, 64);
		let t9 = ix_on(live, t6);
		x4_8 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(8) as *const u8, t9, 64);
		let t10 = ix_on(live, t6);
		x4_12 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(12) as *const u8, t10, 64);
		let t11 = ix_on(live, t6);
		x4_16 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(16) as *const u8, t11, 64);
		let t12 = ix_on(live, t6);
		x4_20 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(20) as *const u8, t12, 64);
		let t13 = ix_on(live, t6);
		x4_24 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(24) as *const u8, t13, 64);
		let t14 = ix_on(live, t6);
		x4_28 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(28) as *const u8, t14, 64);
		let t15 = ix_on(live, t6);
		x4_32 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(32) as *const u8, t15, 64);
		let t16 = ix_on(live, t6);
		x4_36 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(36) as *const u8, t16, 64);
		let t17 = ix_on(live, t6);
		x4_40 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(40) as *const u8, t17, 64);
		let t18 = ix_on(live, t6);
		x4_44 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(44) as *const u8, t18, 64);
		let t19 = ix_on(live, t6);
		x4_48 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(48) as *const u8, t19, 64);
		let t20 = ix_on(live, t6);
		x4_52 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(52) as *const u8, t20, 64);
		let t21 = ix_on(live, t6);
		x4_56 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(56) as *const u8, t21, 64);
		let t22 = ix_on(live, t6);
		x4_60 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(60) as *const u8, t22, 64);
		let t23 = splat(5u32);
		let t24 = ceq_r(x4_0, t23);
		let t25 = t24 & live;
		if any(&t25) {
			let mut t26 = [[0u8; 64]; 8];
			let t27 = words2(x4_0);
			let t28 = words2(x4_4);
			let t29 = words2(x4_8);
			let t30 = words2(x4_12);
			let t31 = words2(x4_16);
			let t32 = words2(x4_20);
			let t33 = words2(x4_24);
			let t34 = words2(x4_28);
			let t35 = words2(x4_32);
			let t36 = words2(x4_36);
			let t37 = words2(x4_40);
			let t38 = words2(x4_44);
			let t39 = words2(x4_48);
			let t40 = words2(x4_52);
			let t41 = words2(x4_56);
			let t42 = words2(x4_60);
			for j in 0..8 { (t26[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t27[j]); (t26[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t28[j]); (t26[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t29[j]); (t26[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t30[j]); (t26[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t31[j]); (t26[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t32[j]); (t26[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t33[j]); (t26[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(t34[j]); (t26[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(t35[j]); (t26[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t36[j]); (t26[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(t37[j]); (t26[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(t38[j]); (t26[j].as_mut_ptr().add(48) as *mut u32).write_unaligned(t39[j]); (t26[j].as_mut_ptr().add(52) as *mut u32).write_unaligned(t40[j]); (t26[j].as_mut_ptr().add(56) as *mut u32).write_unaligned(t41[j]); (t26[j].as_mut_ptr().add(60) as *mut u32).write_unaligned(t42[j]); }
			for j in 0..8 { { res[j] = (((t26.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
			return res;
		}
	}
	let t43 = i3e465b6921b1ab87(l, lid0, live, t0.as_ptr());
	for j in 0..8 { { res[j] = (t43.as_ptr() as *const [u8; 64]).read_unaligned(); } }
	return res;
}

/// `packed_col`.
#[inline]
pub(super) unsafe fn i709023ec907c37f3(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	let t0 = ie0ed307f4b175115(l, lid0, live, x0, 32u32, 8u32);
	res = x0.wrapping_add((t0 as u64) as usize).wrapping_add((x1.wrapping_mul(136u32) as u64) as usize);
	return res;
}

/// `wv_head_col`.
pub(super) unsafe fn i709da8a4f937d87c(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<2>, x8: R<2>, x9: u32) -> R<4> {
    let a0: *const u8 = (x5.wrapping_add(24usize) as *const *const u8).read_unaligned();
	let mut x11: u32 = 0;
	let mut x10 = Z2;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat64(x6 as usize as u64);
	let t1 = Z2;
	let t2 = i3440cf059c1b5924(l, lid0, live, t0, x7, t1);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x6 as *const u8, t3, 1);
	let t5 = i4d09d2c046d1e3a3(l, lid0, live, x1, t4);
	let t6 = cne_r(t5, t1);
	let t7 = live & t6;
	if any(&t7) {
		let t8 = splat64(x4 as usize as u64);
		let t9 = ic62722e6e7455203(l, lid0, t7, arg0, x1, t8, x6, x7, x5);
		let t10: R<2>;
		let t11 = bits(&t7);
		if t11.count_ones() <= 2 {
			let t12 = words2(x8);
			let mut t13 = [0u32; 8];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i810d499c41928af9(l, lid0, splat(u32::MAX), t12[j], x9);
				t13[j] = t15;
			}
			t10 = regs2(t13);
		} else {
			let t16 = splat(x9);
			t10 = ia1359a0fdae0f49b(l, lid0, t7, x8, t16);
		}
		let t17 = idec66320c88c271f(l, lid0, t7, t9.as_ptr() as *const u8, 0u32, t10);
		res = bsl_w(t7, t17, res);
		live = live & !t7;
	}
	if any(&live) {
		let t18: R<2>;
		let t19 = bits(&live);
		if t19.count_ones() <= 2 {
			let t20 = words2(x7);
			let mut t21 = [0u32; 8];
			let mut t22 = t19;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x6, t20[j], 1u32);
				t21[j] = t23;
			}
			t18 = regs2(t21);
		} else {
			let t24 = splat64(x6 as usize as u64);
			let t25 = splat(1u32);
			t18 = i3440cf059c1b5924(l, lid0, live, t24, x7, t25);
		}
		let t26 = ix_on(live, t18);
		x10 = ld_u32(x6 as *const u8, t26, 1);
		let t27 = ia258e27c05138de0(l, lid0, live, arg0, x2, x10, x3, a0);
		let t28: R<4>;
		let t29 = bits(&live);
		if t29.count_ones() <= 2 {
			let t30 = words2(x10);
			let mut t31 = [0u32; 16];
			let mut t32 = t29;
			while t32 != 0 {
				let j = t32.trailing_zeros() as usize;
				t32 &= t32 - 1;
				let t33 = i3fb2d955a343f832(l, lid0, splat(u32::MAX), x2, t30[j]);
				let t34: u64 = t33 as u64;
				t31[j] = t34 as u32;
				t31[8 + j] = (t34 >> 32) as u32;
			}
			t28 = regs4(t31);
		} else {
			t28 = i0f38248479890c42(l, lid0, live, x2, x10);
		}
		let t35: R<2>;
		let t36 = bits(&live);
		if t36.count_ones() <= 2 {
			let t37 = words2(x8);
			let mut t38 = [0u32; 8];
			let mut t39 = t36;
			while t39 != 0 {
				let j = t39.trailing_zeros() as usize;
				t39 &= t39 - 1;
				let t40 = i810d499c41928af9(l, lid0, splat(u32::MAX), t37[j], x9);
				t38[j] = t40;
			}
			t35 = regs2(t38);
		} else {
			let t41 = splat(x9);
			t35 = ia1359a0fdae0f49b(l, lid0, live, x8, t41);
		}
		let t42: R<4>;
		let t43 = bits(&live);
		if t43.count_ones() <= 2 {
			let t44 = words4(t28);
			let t45 = words2(x7);
			let t46 = words2(t35);
			let mut t47 = [0u32; 16];
			let mut t48 = t43;
			while t48 != 0 {
				let j = t48.trailing_zeros() as usize;
				t48 &= t48 - 1;
				let t49: *const u8 = ((t27.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
				let t50 = ia5f98582ec483adc(l, lid0, splat(u32::MAX), x1, t49, ((t44[8 + j] as u64) << 32 | t44[j] as u64) as i64, x6, t45[j], t46[j]);
				t47[j] = vgetq_lane_u32::<0>(t50[0]);
				t47[8 + j] = vgetq_lane_u32::<0>(t50[2]);
			}
			t42 = regs4(t47);
		} else {
			let t51 = iota(0u32);
			let t52: R<2> = R(core::array::from_fn(|r| vmulq_u32(t51[r], vdupq_n_u32(176))));
			let t53: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t51[r], vdupq_n_u32(176))));
			let t54 = cat_w(lo(t52), lo(t53));
			let t55 = splat64((t27.as_ptr() as *const u8) as usize as u64) + t54;
			let t56 = cat_w(lo(t55), hi(t55));
			t42 = if5a4be2c0427eaed(l, lid0, live, x1, t56, t28, x6, x7, t35);
		}
		res = bsl_w(live, t42, res);
		live = live & !live;
	}
	res
}

/// `merge_places_inner`.
pub(super) unsafe fn i70c2aa5f7bc518e8(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	let mut x15 = Z2;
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
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = i31dbde9244ca8182(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = ix_on(live, t13);
		let t21 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t20, 64);
		let t22 = ix_on(live, t13);
		let t23 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t22, 104);
		let t24 = ix_on(live, t13);
		let t25 = ld_u32((t19.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t24, 104);
		x15 = ic7aab19cdb1ec431(l, lid0, live, t21, 32u32, t23, t25);
		let t26 = ix_on(live, t13);
		let t27 = ld_u64((t11.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t26, 48);
		let t28 = ie97465fd132fcc5e(l, lid0, live, t27);
		let t29 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t30 = t28 * t29;
		let t31 = clt_r(t0, t30);
		let t32 = live & t31;
		if any(&t32) {
			let t33 = i4367f4c19bc20b8b(l, lid0, t32, t11.as_ptr() as *const u8, 0u32, x13);
			i1dfe8a14702a896f(l, lid0, t32, t11.as_ptr() as *const u8, 0u32, x13, t33.as_ptr() as *const u8, 0u32, x10);
		}
		let t34 = i64061235876550ca(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t35 = clt_r(t0, t34);
		let t36 = live & t35;
		if any(&t36) {
			i5252260cdb397e23(l, lid0, t36, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, x10);
		}
		let t37 = if71359aadf1d9fd1(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t38 = ix_on(live, t13);
		let t39 = ld_u32((t37.as_ptr() as *const u8) as *const u8, t38, 216);
		let t40 = if71359aadf1d9fd1(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t41 = ix_on(live, t13);
		let t42 = ld_u32((t40.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t41, 216);
		let t43 = t39 + t42;
		let t44 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t45 = t43 * t44;
		let t46 = clt_r(t0, t45);
		let t47 = live & t46;
		if any(&t47) {
			let t48 = i4367f4c19bc20b8b(l, lid0, t47, t11.as_ptr() as *const u8, 0u32, x13);
			id4fdcd67feb3052b(l, lid0, t47, x13, t19.as_ptr() as *const u8, 0u32, t48.as_ptr() as *const u8, 0u32, x15, x10);
		}
		let t49 = if71359aadf1d9fd1(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t50 = ix_on(live, t13);
		let t51 = ld_u32((t49.as_ptr() as *const u8) as *const u8, t50, 216);
		let t52 = i4367f4c19bc20b8b(l, lid0, live, t11.as_ptr() as *const u8, 0u32, x13);
		let t53 = ix_on(live, t13);
		let t54 = ld_u32((t52.as_ptr() as *const u8).wrapping_add(228u64 as usize) as *const u8, t53, 312);
		let t55 = splat(1u32);
		let t56 = t54 + t55;
		let t57 = t51 * t56;
		let t58 = clt_r(t0, t57);
		let t59 = live & t58;
		if any(&t59) {
			let t60 = i4367f4c19bc20b8b(l, lid0, t59, t11.as_ptr() as *const u8, 0u32, x13);
			let t61 = bits(&t59);
			if t61.count_ones() <= 2 {
				let t62 = words2(x15);
				let mut t63 = t61;
				while t63 != 0 {
					let j = t63.trailing_zeros() as usize;
					t63 &= t63 - 1;
					let t64: *const u8 = ((t19.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(104));
					let t65: *const u8 = ((t60.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(312));
					i8ed4fdab4c5b9d61(l, lid0, x13, t64, t65, t62[j], x10.wrapping_add(j as u32));
				}
			} else {
				i12d9a258c735a3ef(l, lid0, t59, x13, t19.as_ptr() as *const u8, 0u32, t60.as_ptr() as *const u8, 0u32, x15, x10);
			}
		}
	}
}

/// `wv_xbound`.
pub(super) unsafe fn i70d5de10f9659685(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<2> {
	let mut x10 = [[0u8; 208]; 8];
	let mut x18 = [[0u8; 208]; 8];
	let mut x21: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x19, mut x20] = [Z2; 17];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 120);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 120);
	let t5 = id903ea0259d66032(l, lid0, live, t4, x1);
	x2 = i1a46d011370c78c3(l, lid0, live, t2, t5);
	let t6 = ix_on(live, t0);
	let t7 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t6, 120);
	x3 = i781c451ddbdf025e(l, lid0, live, t7, x1);
	let t8 = splat(4294967295u32);
	let t9 = ceq_r(x2, t8);
	let t10 = live & t9;
	{
		let t11 = Z2;
		res = bsl_r(t10, t11, res);
		live = live & !t10;
	}
	if any(&live) {
		let t12 = splat(2u32);
		let t13 = ceq_r(x3, t12);
		let t14 = live & t13;
		if any(&t14) {
			let t15 = ix_on(t14, t0);
			let t16 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t15, 120);
			let t17: R<2>;
			let t18 = bits(&t14);
			if t18.count_ones() <= 2 {
				let t19 = words4(t16);
				let t20 = words2(x2);
				let mut t21 = [0u32; 8];
				let mut t22 = t18;
				while t22 != 0 {
					let j = t22.trailing_zeros() as usize;
					t22 &= t22 - 1;
					let t23: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t24 = i32782b651db07a7e(l, lid0, splat(u32::MAX), ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, t23, t20[j]);
					t21[j] = t24;
				}
				t17 = regs2(t21);
			} else {
				t17 = i9dc78484e9b0ed48(l, lid0, t14, t16, x0b.wrapping_add(40u64 as usize), x0i, x2);
			}
			x4 = t17;
			let t25 = cne_r(x4, t8);
			let t26 = t14 & t25;
			if any(&t26) {
				let t27: R<2>;
				let t28 = bits(&t26);
				if t28.count_ones() <= 2 {
					let t29 = words2(x4);
					let mut t30 = [0u32; 8];
					let mut t31 = t28;
					while t31 != 0 {
						let j = t31.trailing_zeros() as usize;
						t31 &= t31 - 1;
						let t32: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
						let t33 = i96e579cacd6ed857(l, lid0, splat(u32::MAX), t32, t29[j]);
						t30[j] = t33;
					}
					t27 = regs2(t30);
				} else {
					t27 = ib02e2bdb232ec22f(l, lid0, t26, x0b.wrapping_add(40u64 as usize), x0i, x4);
				}
				x5 = t27;
				let t34: R<2>;
				let t35 = bits(&t26);
				if t35.count_ones() <= 2 {
					let t36 = words2(x4);
					let mut t37 = [0u32; 8];
					let mut t38 = t35;
					while t38 != 0 {
						let j = t38.trailing_zeros() as usize;
						t38 &= t38 - 1;
						let t39: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
						let t40 = i37f9ef6056d9171c(l, lid0, splat(u32::MAX), t39, t36[j]);
						t37[j] = t40;
					}
					t34 = regs2(t37);
				} else {
					t34 = i4a9041f1e6132c11(l, lid0, t26, x0b.wrapping_add(40u64 as usize), x0i, x4);
				}
				x6 = t34;
				let t41 = clt_r(x5, x6);
				let mut t42 = Z2;
				let t43 = t26 & t41;
				let t44 = t26 & !t41;
				{
					let t45 = x6 - x5;
					t42 = bsl_r(t43, t45, t42);
				}
				{
					let t46 = Z2;
					t42 = bsl_r(t44, t46, t42);
				}
				res = bsl_r(t26, t42, res);
				live = live & !t26;
			}
			let t47 = t14 & live;
			if any(&t47) {
				let t48: R<2>;
				let t49 = bits(&t47);
				if t49.count_ones() <= 2 {
					let mut t50 = [0u32; 8];
					let mut t51 = t49;
					while t51 != 0 {
						let j = t51.trailing_zeros() as usize;
						t51 &= t51 - 1;
						let t52: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
						let t53 = ie1b68fc475318d13(l, lid0, splat(u32::MAX), t52);
						t50[j] = if t53 { u32::MAX } else { 0 };
					}
					t48 = regs2(t50);
				} else {
					t48 = id69bfeaa6e3fcff4(l, lid0, t47, x0b.wrapping_add(40u64 as usize), x0i);
				}
				let t54 = !t48;
				let t55 = t47 & t54;
				{
					let t56 = Z2;
					res = bsl_r(t55, t56, res);
					live = live & !t55;
				}
			}
		}
		let t57 = live & !t13;
		if any(&t57) {
			let t58 = ix_on(t57, t0);
			let t59 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t58, 120);
			let t60 = ix_on(t57, t0);
			let t61 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t60, 120);
			let t62 = ix_on(t57, t0);
			let t63 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t62, 120);
			let t64: R<2>;
			let t65 = bits(&t57);
			if t65.count_ones() <= 2 {
				let t66 = words4(t61);
				let t67 = words2(t63);
				let mut t68 = [0u32; 8];
				let mut t69 = t65;
				while t69 != 0 {
					let j = t69.trailing_zeros() as usize;
					t69 &= t69 - 1;
					let t70 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), ((t66[8 + j] as u64) << 32 | t66[j] as u64) as usize as *const u8, t67[j], 2u32);
					t68[j] = t70;
				}
				t64 = regs2(t68);
			} else {
				t64 = i3440cf059c1b5924(l, lid0, t57, t61, t63, t12);
			}
			let t71: R<2> = lo(t64);
			let t72 = t59 + cat_w(t71, Z2);
			let t73 = lda_u32(t72, t57);
			let t74: R<2>;
			let t75 = bits(&t57);
			if t75.count_ones() <= 2 {
				let t76 = words2(x2);
				let t77 = words2(x3);
				let t78 = words2(t73);
				let mut t79 = [0u32; 8];
				let mut t80 = t75;
				while t80 != 0 {
					let j = t80.trailing_zeros() as usize;
					t80 &= t80 - 1;
					let t81 = i93b0ad20c28ad0e4(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t76[j], t77[j], t78[j] as i32);
					t79[j] = t81;
				}
				t74 = regs2(t79);
			} else {
				t74 = i8f09894f348f5fe2(l, lid0, t57, x0b, x0i, x2, x3, t73);
			}
			x7 = t74;
			let t82 = ix_on(t57, t0);
			let t83 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t82, 120);
			let t84: R<2>;
			let t85 = bits(&t57);
			if t85.count_ones() <= 2 {
				let t86 = words4(t83);
				let t87 = words2(x2);
				let mut t88 = [0u32; 8];
				let mut t89 = t85;
				while t89 != 0 {
					let j = t89.trailing_zeros() as usize;
					t89 &= t89 - 1;
					let t90: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t91 = i71722801c4105559(l, lid0, splat(u32::MAX), ((t86[8 + j] as u64) << 32 | t86[j] as u64) as usize as *const u8, t90, t87[j]);
					t88[j] = t91;
				}
				t84 = regs2(t88);
			} else {
				t84 = i24bb00784a5d78bb(l, lid0, t57, t83, x0b.wrapping_add(40u64 as usize), x0i, x2);
			}
			x8 = t84;
			let t92 = cne_r(x8, t8);
			let mut t93 = Z2;
			let t94 = t57 & t92;
			let t95 = t57 & !t92;
			if any(&t94) {
				let t96 = i6b3b2752f266d730(l, lid0, t94, x0b, x0i, x1, x8);
				t93 = bsl_r(t94, t96, t93);
			}
			{
				let t97 = Z2;
				t93 = bsl_r(t95, t97, t93);
			}
			x9 = t93;
			let t98 = ceq_r(x7, t8);
			let t99 = t57 & t98;
			{
				res = bsl_r(t99, x9, res);
				live = live & !t99;
			}
			let t100 = t57 & live;
			if any(&t100) {
				let t101 = splat(4u32);
				let t102 = ceq_r(x3, t101);
				let t103 = t100 & t102;
				let mut t104: R<2> = t102;
				if any(&t103) {
					let t105 = ix_on(t103, t0);
					let t106 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t105, 120);
					let t107: R<2>;
					let t108 = bits(&t103);
					if t108.count_ones() <= 2 {
						let t109 = words4(t106);
						let t110 = words2(x2);
						let mut t111 = [0u32; 8];
						let mut t112 = t108;
						while t112 != 0 {
							let j = t112.trailing_zeros() as usize;
							t112 &= t112 - 1;
							let t113 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t109[8 + j] as u64) << 32 | t109[j] as u64) as usize as *const u8, t110[j], 2u32);
							t111[j] = t113;
						}
						t107 = regs2(t111);
					} else {
						t107 = iac98e9ce7091c25a(l, lid0, t103, t106, x2, 2u32);
					}
					let t114 = ceq_r(t107, t8);
					t104 = bsl_r(t103, t114, t104);
				}
				let t115 = t100 & t104;
				{
					let t116 = Z2;
					res = bsl_r(t115, t116, res);
					live = live & !t115;
				}
				let t117 = t100 & live;
				if any(&t117) {
					let t118 = if98810e6065349c6(l, lid0, t117, x0b, x0i, x1, x2, x7);
					let t119 = words2(t117);
					for j in 0..8 { if t119[j] != 0 { core::ptr::copy(((t118.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x10.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
					i1bd40961e2ef5ccc(l, lid0, t117, x0b, x0i, x10.as_mut_ptr() as *const u8, 0u32, x1, x2, x8);
					let t120 = i9d8e7056e1d1f90e(l, lid0, t117, x10.as_mut_ptr() as *const u8, 0u32);
					let t121 = t120 + x9;
					res = bsl_r(t117, t121, res);
					live = live & !t117;
				}
			}
		}
		if any(&live) {
			let t122 = ix_on(live, t0);
			let t123 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t122, 120);
			let t124: R<2>;
			let t125 = bits(&live);
			if t125.count_ones() <= 2 {
				let t126 = words4(t123);
				let t127 = words2(x2);
				let mut t128 = [0u32; 8];
				let mut t129 = t125;
				while t129 != 0 {
					let j = t129.trailing_zeros() as usize;
					t129 &= t129 - 1;
					let t130 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t126[8 + j] as u64) << 32 | t126[j] as u64) as usize as *const u8, t127[j], 2u32);
					t128[j] = t130;
				}
				t124 = regs2(t128);
			} else {
				t124 = iac98e9ce7091c25a(l, lid0, live, t123, x2, 2u32);
			}
			x11 = t124;
			let t131 = ix_on(live, t0);
			let t132 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t131, 120);
			let t133: R<2>;
			let t134 = bits(&live);
			if t134.count_ones() <= 2 {
				let t135 = words4(t132);
				let t136 = words2(x2);
				let mut t137 = [0u32; 8];
				let mut t138 = t134;
				while t138 != 0 {
					let j = t138.trailing_zeros() as usize;
					t138 &= t138 - 1;
					let t139 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t135[8 + j] as u64) << 32 | t135[j] as u64) as usize as *const u8, t136[j], 3u32);
					t137[j] = t139;
				}
				t133 = regs2(t137);
			} else {
				t133 = iac98e9ce7091c25a(l, lid0, live, t132, x2, 3u32);
			}
			x12 = t133;
			let t140 = ix_on(live, t0);
			let t141 = ld_u64(x0b as *const u8, t140, 120);
			let t142: R<2>;
			let t143 = bits(&live);
			if t143.count_ones() <= 2 {
				let t144 = words4(t141);
				let t145 = words2(x11);
				let mut t146 = [0u32; 8];
				let mut t147 = t143;
				while t147 != 0 {
					let j = t147.trailing_zeros() as usize;
					t147 &= t147 - 1;
					let t148 = ifee354f3b36d2602(l, lid0, splat(u32::MAX), ((t144[8 + j] as u64) << 32 | t144[j] as u64) as usize as *const u8, t145[j]);
					t146[j] = vgetq_lane_u32::<0>(t148[0]);
				}
				t142 = regs2(t146);
			} else {
				t142 = icc4964c5f18c2c5d(l, lid0, live, t141, x11);
			}
			x13 = t142;
			let t149 = ix_on(live, t0);
			let t150 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t149, 120);
			let t151: R<2>;
			let t152 = bits(&live);
			if t152.count_ones() <= 2 {
				let t153 = words4(t150);
				let t154 = words2(x1);
				let mut t155 = [0u32; 8];
				let mut t156 = t152;
				while t156 != 0 {
					let j = t156.trailing_zeros() as usize;
					t156 &= t156 - 1;
					let t157 = ia5d73a627542e81d(l, lid0, splat(u32::MAX), ((t153[8 + j] as u64) << 32 | t153[j] as u64) as usize as *const u8, t154[j]);
					t155[j] = if t157 { u32::MAX } else { 0 };
				}
				t151 = regs2(t155);
			} else {
				t151 = i263e13c2604cb973(l, lid0, live, t150, x1);
			}
			let mut t158 = Z2;
			let t159 = live & t151;
			let t160 = live & !t151;
			{
				let t161 = splat((-1i32) as u32);
				t158 = bsl_r(t159, t161, t158);
			}
			{
				let t162 = splat(1i32 as u32);
				t158 = bsl_r(t160, t162, t158);
			}
			x14 = t158;
			let t163: R<2>;
			let t164 = bits(&live);
			if t164.count_ones() <= 2 {
				let mut t165 = [0u32; 8];
				let mut t166 = t164;
				while t166 != 0 {
					let j = t166.trailing_zeros() as usize;
					t166 &= t166 - 1;
					let t167 = i706233bc64b08379(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)));
					t165[j] = vgetq_lane_u32::<0>(t167[0]);
				}
				t163 = regs2(t165);
			} else {
				t163 = ic527d3cc2ad0c658(l, lid0, live, x0b, x0i);
			}
			x15 = t163;
			let t168: R<2>;
			let t169 = bits(&live);
			if t169.count_ones() <= 2 {
				let t170 = words2(x14);
				let t171 = words2(x15);
				let mut t172 = [0u32; 8];
				let mut t173 = t169;
				while t173 != 0 {
					let j = t173.trailing_zeros() as usize;
					t173 &= t173 - 1;
					let t174: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t175 = i37f8312f771a9f55(l, lid0, splat(u32::MAX), t174, t170[j] as i32, t171[j] != 0);
					t172[j] = if t175 { u32::MAX } else { 0 };
				}
				t168 = regs2(t172);
			} else {
				t168 = i5662ff3d3174ab39(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, x14, x15);
			}
			x16 = t168;
			let t176: R<2> = R(core::array::from_fn(|r| vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x14[r])))));
			let t177: R<2>;
			let t178 = bits(&live);
			if t178.count_ones() <= 2 {
				let t179 = words2(t176);
				let t180 = words2(x15);
				let mut t181 = [0u32; 8];
				let mut t182 = t178;
				while t182 != 0 {
					let j = t182.trailing_zeros() as usize;
					t182 &= t182 - 1;
					let t183: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t184 = i37f8312f771a9f55(l, lid0, splat(u32::MAX), t183, t179[j] as i32, t180[j] != 0);
					t181[j] = if t184 { u32::MAX } else { 0 };
				}
				t177 = regs2(t181);
			} else {
				t177 = i5662ff3d3174ab39(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, t176, x15);
			}
			x17 = t177;
			let t185 = ceq_r(x12, t8);
			let t186 = live & t185;
			if any(&t186) {
				let t187 = ceq_r(x11, t8);
				let t188 = !x17;
				let t189 = t187 | t188;
				let t190 = t186 & t189;
				{
					let t191 = Z2;
					res = bsl_r(t190, t191, res);
					live = live & !t190;
				}
				let t192 = t186 & live;
				if any(&t192) {
					let t193 = ix_on(t192, t0);
					let t194 = ld_u64(x0b as *const u8, t193, 120);
					let t195 = i4adc73ec7020fc0b(l, lid0, t192, t194, x11);
					let t196 = words2(t192);
					for j in 0..8 { if t196[j] != 0 { core::ptr::copy(((t195.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x18.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
					let t197 = i9d8e7056e1d1f90e(l, lid0, t192, x18.as_mut_ptr() as *const u8, 0u32);
					res = bsl_r(t192, t197, res);
					live = live & !t192;
				}
			}
			if any(&live) {
				let mut t198 = Z2;
				let t199 = live & x16;
				let t200 = live & !x16;
				if any(&t199) {
					let t201 = ix_on(t199, t0);
					let t202 = ld_u64(x0b as *const u8, t201, 120);
					let t203: R<2>;
					let t204 = bits(&t199);
					if t204.count_ones() <= 2 {
						let t205 = words4(t202);
						let t206 = words2(x12);
						let mut t207 = [0u32; 8];
						let mut t208 = t204;
						while t208 != 0 {
							let j = t208.trailing_zeros() as usize;
							t208 &= t208 - 1;
							let t209 = ifee354f3b36d2602(l, lid0, splat(u32::MAX), ((t205[8 + j] as u64) << 32 | t205[j] as u64) as usize as *const u8, t206[j]);
							t207[j] = vgetq_lane_u32::<0>(t209[0]);
						}
						t203 = regs2(t207);
					} else {
						t203 = icc4964c5f18c2c5d(l, lid0, t199, t202, x12);
					}
					let t210 = t203 - x13;
					t198 = bsl_r(t199, t210, t198);
				}
				{
					let t211 = Z2;
					t198 = bsl_r(t200, t211, t198);
				}
				x19 = t198;
				let t212 = ceq_r(x11, t8);
				let t213 = !x17;
				let t214 = t212 | t213;
				let t215 = live & t214;
				{
					res = bsl_r(t215, x19, res);
					live = live & !t215;
				}
				if any(&live) {
					x20 = x12;
					let mut t216 = live;
					loop {
						let t217 = cne_r(x20, t8);
						let t218 = cne_r(x20, x11);
						let t219 = t217 & t218;
						t216 = t216 & t219;
						if !any(&t216) { break; }
						let t220 = ix_on(t216, t0);
						let t221 = ld_u64(x0b as *const u8, t220, 120);
						let t222 = ief9a5e5d927dcf60(l, lid0, t216, t221, x20);
						let t223 = iota(0u32);
						let t224 = ix_on(t216, t223);
						let t225 = ld_u32((t222.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t224, 80);
						x20 = bsl_r(t216, t225, x20);
					}
					let t226 = cne_r(x20, x11);
					let t227 = live & t226;
					{
						let t228 = x19 + x13;
						res = bsl_r(t227, t228, res);
						live = live & !t227;
					}
					if any(&live) {
						x20 = x12;
						let mut t229 = live;
						loop {
							let t230 = cne_r(x20, x11);
							t229 = t229 & t230;
							if !any(&t229) { break; }
							let t231 = ix_on(t229, t0);
							let t232 = ld_u64(x0b as *const u8, t231, 120);
							let t233 = ief9a5e5d927dcf60(l, lid0, t229, t232, x20);
							let t234: R<2>;
							let t235 = bits(&t229);
							if t235.count_ones() <= 2 {
								let mut t236 = [0u32; 8];
								let mut t237 = t235;
								while t237 != 0 {
									let j = t237.trailing_zeros() as usize;
									t237 &= t237 - 1;
									let t238: *const u8 = ((t233.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
									let t239 = i81b359a77dc94dac(l, lid0, splat(u32::MAX), t238);
									t236[j] = t239;
								}
								t234 = regs2(t236);
							} else {
								t234 = i3236d08c000a06c2(l, lid0, t229, t233.as_ptr() as *const u8, 0u32);
							}
							let t240 = x19 + t234;
							x19 = bsl_r(t229, t240, x19);
							let t241 = iota(0u32);
							let t242 = ix_on(t229, t241);
							x20 = ld_u32((t233.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t242, 80);
							let t243 = t229 & live;
						}
						res = bsl_r(live, x19, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `rr_sym_text`.
#[inline]
pub(super) unsafe fn i70eaec09a0f80a70(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i615bbdcd81715c06(l, lid0, live, x0, x1);
	res = ((x0.wrapping_add(16usize) as *const *const u8).read_unaligned().wrapping_add(t0 as usize) as *const u32).read_unaligned();
	return res;
}

/// `ch_pv_rel`.
pub(super) unsafe fn i70eef726af2808da(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2b: *const u8, x2i: u32, x3: R<2>) -> R<4> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(4294967294u32);
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	if any(&t2) {
		let t3 = iota(x2i);
		let t4 = ix_on(t2, t3);
		let t5 = ld_u32(x2b.wrapping_add(24u64 as usize) as *const u8, t4, 56);
		let t6 = ix_on(t2, t3);
		let t7 = ld_u32(x2b.wrapping_add(32u64 as usize) as *const u8, t6, 56);
		let t8: R<2>;
		let t9 = bits(&t2);
		if t9.count_ones() <= 2 {
			let t10 = words4(x1);
			let t11 = words2(t7);
			let mut t12 = [0u32; 8];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), ((t10[8 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8, t11[j], 8u32);
				t12[j] = t14;
			}
			t8 = regs2(t12);
		} else {
			t8 = i1d6107b802806e0e(l, lid0, t2, x1, t7, 8u32);
		}
		let t15: R<2>;
		let t16 = bits(&t2);
		if t16.count_ones() <= 2 {
			let t17 = words2(t5);
			let t18 = words2(t8);
			let mut t19 = [0u32; 8];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i3d262e0f29fd5481(l, lid0, splat(u32::MAX), t17[j], t18[j], 2u32);
				t19[j] = t21;
			}
			t15 = regs2(t19);
		} else {
			let t22 = splat(2u32);
			t15 = i4b434390852ada62(l, lid0, t2, t5, t8, t22);
		}
		let t23 = cat_w(lo(t15), Z2);
		res = bsl_w(t2, t23, res);
		live = live & !t2;
	}
	if any(&live) {
		x4 = ia9a266d3c9bdcd5d(l, lid0, live, x0, x1, x2b, x2i, x3);
		let t24 = splat(4294967295u32);
		let t25 = cne_r(x4, t24);
		let t26 = live & t25;
		if any(&t26) {
			let t27 = iota(x2i);
			let t28 = ix_on(t26, t27);
			let t29 = ld_u32(x2b.wrapping_add(24u64 as usize) as *const u8, t28, 56);
			let t30: R<2>;
			let t31 = bits(&t26);
			if t31.count_ones() <= 2 {
				let t32 = words4(x1);
				let t33 = words2(x4);
				let mut t34 = [0u32; 8];
				let mut t35 = t31;
				while t35 != 0 {
					let j = t35.trailing_zeros() as usize;
					t35 &= t35 - 1;
					let t36 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), ((t32[8 + j] as u64) << 32 | t32[j] as u64) as usize as *const u8, t33[j], 8u32);
					t34[j] = t36;
				}
				t30 = regs2(t34);
			} else {
				t30 = i1d6107b802806e0e(l, lid0, t26, x1, x4, 8u32);
			}
			let t37: R<2>;
			let t38 = bits(&t26);
			if t38.count_ones() <= 2 {
				let t39 = words2(t29);
				let t40 = words2(t30);
				let mut t41 = [0u32; 8];
				let mut t42 = t38;
				while t42 != 0 {
					let j = t42.trailing_zeros() as usize;
					t42 &= t42 - 1;
					let t43 = i3d262e0f29fd5481(l, lid0, splat(u32::MAX), t39[j], t40[j], 0u32);
					t41[j] = t43;
				}
				t37 = regs2(t41);
			} else {
				let t44 = Z2;
				t37 = i4b434390852ada62(l, lid0, t26, t29, t30, t44);
			}
			let t45 = cat_w(lo(t37), Z2);
			res = bsl_w(t26, t45, res);
			live = live & !t26;
		}
		if any(&live) {
			let t46 = splat64(a0 as usize as u64);
			let t47 = splat(a1);
			let t48 = splat(5u32);
			let t49 = ib22974c45b223b2c(l, lid0, live, t46, t47, x3, t48);
			res = bsl_w(live, t49, res);
			live = live & !live;
		}
	}
	res
}

/// `layer_serves`.
pub(super) unsafe fn i716590d17d40a01a(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x3, mut x6, mut x8, mut x9, mut x10] = [Z2; 5];
	let mut x7 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z2;
	let t1 = ceq_r(x2, t0);
	let t2 = t1 & live;
	if any(&t2) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t3 = iota(x0i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x0b.wrapping_add(56u64 as usize) as *const u8, t4, 80);
	x3 = cle_r(x2, t5);
	x4 = 0u32;
	let mut t6 = live;
	loop {
		let t7 = bits(&t6);
		if t7.count_ones() <= 2 {
			let mut t8 = t7;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = words4(x1);
				let mut x1_j: u64 = (t9[8 + j] as u64) << 32 | t9[j] as u64;
				let t10 = words2(x2);
				let mut x2_j: u32 = t10[j];
				let t11 = words2(x3);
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
				let mut t14 = words2(x3);
				t14[j] = if x3_j { u32::MAX } else { 0 };
				x3 = regs2(t14);
			}
			break;
		}
		let t15 = splat(x4);
		let t16 = clt_r(t15, x2);
		let t17 = t16 & x3;
		t6 = t6 & t17;
		if !any(&t6) { break; }
		let t18 = ix_on(t6, t3);
		let t19 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t18, 80);
		let t20 = t19 + splat64(x4 as u64);
		let t21 = lda_u8(t20, t6);
		let t22 = shr64(x1, (4u32.wrapping_mul(x4) as u64) as u32);
		let t23: R<2> = lo(t22);
		let t24 = splat(15u32);
		let t25 = t23 & t24;
		let t26 = ceq_r(t21, t25);
		x3 = bsl_r(t6, t26, x3);
		let t27 = t6 & live;
		let t28 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t29 = live & x3;
	{
		let t30 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t29, t30, res);
		live = live & !t29;
	}
	if any(&live) {
		let t31 = splat(1u32);
		let t32 = ceq_r(x2, t31);
		let t33 = ix_on(live, t3);
		let t34 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t33, 80);
		let t35 = ne64(t34, splat64(0u64));
		let t36 = t32 & t35;
		let t37 = ix_on(live, t3);
		let t38 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t37, 80);
		let t39 = splat(2u32);
		let t40 = cne_r(t38, t39);
		let t41 = t36 & t40;
		let t42 = live & t41;
		let mut t43: R<2> = t41;
		if any(&t42) {
			let t44 = ix_on(t42, t3);
			let t45 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t44, 80);
			let t46: R<2> = lo(x1);
			let t47 = splat(15u32);
			let t48 = t46 & t47;
			let t49: R<4>;
			let t50 = bits(&t42);
			if t50.count_ones() <= 2 {
				let t51 = words4(t45);
				let t52 = words2(t48);
				let mut t53 = [0u32; 16];
				let mut t54 = t50;
				while t54 != 0 {
					let j = t54.trailing_zeros() as usize;
					t54 &= t54 - 1;
					let t55 = i628b15295eef7236(l, lid0, splat(u32::MAX), ((t51[8 + j] as u64) << 32 | t51[j] as u64) as usize as *const u8, t52[j]);
					let t56: u64 = t55 as usize as u64;
					t53[j] = t56 as u32;
					t53[8 + j] = (t56 >> 32) as u32;
				}
				t49 = regs4(t53);
			} else {
				t49 = i36d67f34075042e9(l, lid0, t42, t45, t48);
			}
			let t57 = ne64(t49, splat64(0u64));
			t43 = bsl_r(t42, t57, t43);
		}
		let t58 = live & t43;
		{
			let t59 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t58, t59, res);
			live = live & !t58;
		}
		if any(&live) {
			x5 = 0u32;
			let t60: R<2>;
			let t61 = bits(&live);
			if t61.count_ones() <= 2 {
				let mut t62 = [0u32; 8];
				let mut t63 = t61;
				while t63 != 0 {
					let j = t63.trailing_zeros() as usize;
					t63 &= t63 - 1;
					let t64 = i8eb4362199b4fe16(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(80)));
					t62[j] = t64;
				}
				t60 = regs2(t62);
			} else {
				t60 = if0d8b5b59f0be40f(l, lid0, live, x0b, x0i);
			}
			x6 = t60;
			let mut t65 = live;
			loop {
				let t66 = splat(x5);
				let t67 = clt_r(t66, x6);
				t65 = t65 & t67;
				if !any(&t65) { break; }
				let t68: R<4>;
				let t69 = bits(&t65);
				if t69.count_ones() <= 2 {
					let mut t70 = [0u32; 16];
					let mut t71 = t69;
					while t71 != 0 {
						let j = t71.trailing_zeros() as usize;
						t71 &= t71 - 1;
						let t72 = ic74a0ba20f882411(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(80)), x5);
						let t73: u64 = t72 as usize as u64;
						t70[j] = t73 as u32;
						t70[8 + j] = (t73 >> 32) as u32;
					}
					t68 = regs4(t70);
				} else {
					t68 = ia40b53429d39a233(l, lid0, t65, x0b, x0i, x5);
				}
				x7 = t68;
				let t74 = addrs_w(x7, t65);
				let t75 = x7 + splat64(0u64);
				let t76: [usize; 8] = core::array::from_fn(|j| t74[j].wrapping_add(0u64 as u64 as usize));
				x8 = ldj_u32(|j| (t76[j] as *const u8) as *const u8);
				let t77 = x7 + splat64(4u64);
				let t78: [usize; 8] = core::array::from_fn(|j| t74[j].wrapping_add(4u64 as u64 as usize));
				x9 = ldj_u32(|j| (t78[j] as *const u8) as *const u8);
				let t79 = ceq_r(x9, t39);
				let t80 = splat(3u32);
				let t81 = ceq_r(x9, t80);
				let t82 = t79 | t81;
				let mut t83 = Z2;
				let t84 = t65 & t82;
				let t85 = t65 & !t82;
				{
					let t86 = cge_r(x8, x2);
					let t87: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t86[r])));
					t83 = bsl_r(t84, t87, t83);
				}
				{
					let t88 = ceq_r(x9, t0);
					let t89 = ceq_r(x8, x2);
					let t90 = t88 & t89;
					let t91: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t90[r])));
					t83 = bsl_r(t85, t91, t83);
				}
				x10 = tst_r(t83, t83);
				x11 = 0u32;
				let mut t92 = t65;
				loop {
					let t93 = splat(x11);
					let t94 = clt_r(t93, x2);
					let t95 = t94 & x10;
					t92 = t92 & t95;
					if !any(&t92) { break; }
					let t96: R<2>;
					let t97 = bits(&t92);
					if t97.count_ones() <= 2 {
						let t98 = words4(x7);
						let mut t99 = [0u32; 8];
						let mut t100 = t97;
						while t100 != 0 {
							let j = t100.trailing_zeros() as usize;
							t100 &= t100 - 1;
							let t101 = i5420a553dc7525b2(l, lid0, splat(u32::MAX), ((t98[8 + j] as u64) << 32 | t98[j] as u64) as usize as *const u8, x11);
							t99[j] = t101;
						}
						t96 = regs2(t99);
					} else {
						let t102 = splat(x11);
						t96 = ifb0d6a70d95b3f3a(l, lid0, t92, x7, t102);
					}
					let t103 = shr64(x1, (4u32.wrapping_mul(x11) as u64) as u32);
					let t104: R<2> = lo(t103);
					let t105 = splat(15u32);
					let t106 = t104 & t105;
					let t107 = ceq_r(t96, t106);
					x10 = bsl_r(t92, t107, x10);
					let t108 = t92 & live;
					let t109 = x11;
					x11 = x11.wrapping_add(1u32);
				}
				let t110 = t65 & x10;
				{
					let t111 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t110, t111, res);
					live = live & !t110;
				}
				let t112 = t65 & live;
				let t113 = x5;
				x5 = x5.wrapping_add(1u32);
				t65 = t65 & live;
			}
			if any(&live) {
				let t114 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(live, t114, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `ch_derived`.
pub(super) unsafe fn i716b424fdf467c2e(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>) -> R<2> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if ((a0) == (4294967295u32)) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	x2 = 0u32;
	x3 = ic456bd3858f50895(l, lid0, live, a1, a0);
	let mut t0 = live;
	loop {
		let t1 = splat(if x2 < x3 { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = iccacc8b505a3d838(l, lid0, t0, a1, a0, x2);
		let t3 = t0 & t2;
		let mut t4: R<2> = t2;
		if any(&t3) {
			let t5 = i19d93625fe46e577(l, lid0, t3, a1, a0, x2, 2u32);
			let t6 = eq64(t5, x1);
			t4 = bsl_r(t3, t6, t4);
		}
		let t7 = t0 & t4;
		{
			let t8 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t7, t8, res);
			live = live & !t7;
		}
		let t9 = t0 & live;
		let t10 = x2;
		x2 = x2.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t11 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t11, res);
		live = live & !live;
	}
	res
}

/// `fx_rounds_own`.
pub(super) unsafe fn i71722801c4105559(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> u32 {
    let a0: u32 = (x1.wrapping_add(40usize) as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(36usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = i32782b651db07a7e(l, lid0, live, x0, x1, x2);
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

/// `k0_atom`.
pub(super) unsafe fn i717269a01fee105b(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<4>, x6: R<2>, x7: &mut R<2>) -> R<2> {
	let [mut x9, mut x10] = [Z2; 2];
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		x9 = i73fa7489af46464e(l, lid0, t0, x0b, x0i, x6, &mut x8, &mut (*x7));
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x9, t1);
		let t3 = t0 & t2;
		{
			res = bsl_r(t3, x9, res);
			live = live & !t3;
		}
		t0 = t0 & live;
		if any(&t0) {
			let t4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			t0 = t0 & t4;
		}
		if !any(&t0) { break; }
	}
	if any(&live) {
		let t5 = iota(x0i);
		let t6 = ix_on(live, t5);
		let t7 = ld_u64(x0b.wrapping_add(176u64 as usize) as *const u8, t6, 288);
		let t8 = sx64(x3);
		let t9 = sx64(x4);
		let t10 = cat_w(lo(x2), Z2);
		i291dc1c62342b9aa(l, lid0, live, x1b, x1i, 1u32, t7, t10, t8, t9, x5, x8);
		let t11: R<2>;
		let t12 = bits(&live);
		if t12.count_ones() <= 2 {
			let t13 = words2(x6);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i0b010f8b7f2bb112(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(288)), t13[j], 30u32);
				t14[j] = vgetq_lane_u32::<0>(t16[0]);
			}
			t11 = regs2(t14);
		} else {
			let t17: R<2> = R(core::array::from_fn(|r| vmulq_u32(t5[r], vdupq_n_u32(288))));
			let t18: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t5[r], vdupq_n_u32(288))));
			let t19 = cat_w(lo(t17), lo(t18));
			let t20 = splat64(x0b as usize as u64) + t19;
			let t21 = cat_w(lo(t20), hi(t20));
			t11 = i52a52a764aff6ca5(l, lid0, live, t21, x6, 30u32);
		}
		x10 = t11;
		let t22 = splat(4294967295u32);
		let t23 = ceq_r(x10, t22);
		let mut t24 = Z2;
		let t25 = live & t23;
		let t26 = live & !t23;
		{
			t24 = bsl_r(t25, t22, t24);
		}
		if any(&t26) {
			let t27 = idc628bba28151cda(l, lid0, t26, x0b, x0i, x1b, x1i, x2, x3, x4, x10, &mut (*x7));
			t24 = bsl_r(t26, t27, t24);
		}
		res = bsl_r(live, t24, res);
		live = live & !live;
	}
	res
}

/// `wv_map_holds`.
pub(super) unsafe fn i71abc4c4e246f1bd(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: *const u8, x3: R<2>, x4: R<2>, x5b: *const u8, x5i: u32, x6: R<2>) -> R<2> {
    let a0: *const u8 = (x2.wrapping_add(8usize) as *const *const u8).read_unaligned();
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x8, mut x9, mut x10] = [Z2; 4];
	let mut x12 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(268435455u32);
	let t1 = x4 & t0;
	let t2 = splat(1u32);
	x7 = t1 - t2;
	let t3 = splat(2147483648u32);
	let t4 = x4 & t3;
	let t5 = Z2;
	let t6 = cne_r(t4, t5);
	let t7 = live & t6;
	if any(&t7) {
		let t8 = splat(8u32);
		let t9 = t8 * x7;
		let t10 = t9 + t5;
		let t11 = splat(4u32);
		let t12 = t11 * t10;
		let t13 = splat(480u32);
		let t14 = t13 + t12;
		let t15 = ix_on(t7, t14);
		x8 = ld_u32(a0 as *const u8, t15, 1);
		let t16: R<2>;
		let t17 = bits(&t7);
		if t17.count_ones() <= 2 {
			let t18 = words4(x1);
			let t19 = words2(x8);
			let mut t20 = [0u32; 8];
			let mut t21 = t17;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], 2u32);
				t20[j] = t22;
			}
			t16 = regs2(t20);
		} else {
			t16 = iac98e9ce7091c25a(l, lid0, t7, x1, x8, 2u32);
		}
		x9 = t16;
		let t23 = t8 * x7;
		let t24 = t23 + t2;
		let t25 = t11 * t24;
		let t26 = t13 + t25;
		let t27 = ix_on(t7, t26);
		x10 = ld_u32(a0 as *const u8, t27, 1);
		x11 = 0u32;
		let mut t28 = t7;
		loop {
			let t29 = splat(x11);
			let t30 = clt_r(t29, x6);
			t28 = t28 & t30;
			if !any(&t28) { break; }
			let t31 = splat(x11);
			let t32 = iea76f0c8991c66be(l, lid0, t28, x0, x1, x8, x9, x10, t31);
			let t33 = iota(x5i);
			let t34 = ix_on(t28, t33);
			let t35 = ld_u64(x5b.wrapping_add((x11 as u64).wrapping_mul(8u64) as usize) as *const u8, t34, 128);
			let t36 = ne64(t32, t35);
			let t37 = t28 & t36;
			{
				let t38 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t37, t38, res);
				live = live & !t37;
			}
			let t39 = t28 & live;
			let t40 = x11;
			x11 = x11.wrapping_add(1u32);
			t28 = t28 & live;
		}
		let t41 = t7 & live;
		if any(&t41) {
			let t42 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t41, t42, res);
			live = live & !t41;
		}
	}
	if any(&live) {
		let t43: R<4>;
		let t44 = bits(&live);
		if t44.count_ones() <= 2 {
			let t45 = words4(x0);
			let t46 = words2(x3);
			let mut t47 = [0u32; 16];
			let mut t48 = t44;
			while t48 != 0 {
				let j = t48.trailing_zeros() as usize;
				t48 &= t48 - 1;
				let t49 = iec06a9e3618a3b3a(l, lid0, splat(u32::MAX), ((t45[8 + j] as u64) << 32 | t45[j] as u64) as usize as *const u8, x2, t46[j]);
				let t50: u64 = t49 as usize as u64;
				t47[j] = t50 as u32;
				t47[8 + j] = (t50 >> 32) as u32;
			}
			t43 = regs4(t47);
		} else {
			t43 = iff24b5ab0e9fa887(l, lid0, live, x0, x2, x3);
		}
		x12 = t43;
		let t51 = addrs_w(x12, live);
		x13 = 0u32;
		let mut t52 = live;
		loop {
			let t53 = splat(x13);
			let t54 = clt_r(t53, x6);
			t52 = t52 & t54;
			if !any(&t52) { break; }
			let t55: R<4>;
			let t56 = bits(&t52);
			if t56.count_ones() <= 2 {
				let t57 = words4(x12);
				let t58 = words2(x7);
				let mut t59 = [0u32; 16];
				let mut t60 = t56;
				while t60 != 0 {
					let j = t60.trailing_zeros() as usize;
					t60 &= t60 - 1;
					let t61 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t57[8 + j] as u64) << 32 | t57[j] as u64) as usize as *const u8, t58[j], x13);
					let t62: u64 = t61 as u64;
					t59[j] = t62 as u32;
					t59[8 + j] = (t62 >> 32) as u32;
				}
				t55 = regs4(t59);
			} else {
				let t63 = splat(x13);
				t55 = i1c5ec8f209decd30(l, lid0, t52, x12, x7, t63);
			}
			let t64 = iota(x5i);
			let t65 = ix_on(t52, t64);
			let t66 = ld_u64(x5b.wrapping_add((x13 as u64).wrapping_mul(8u64) as usize) as *const u8, t65, 128);
			let t67 = ne64(t55, t66);
			let t68 = t52 & t67;
			{
				let t69 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t68, t69, res);
				live = live & !t68;
			}
			let t70 = t52 & live;
			let t71 = x13;
			x13 = x13.wrapping_add(1u32);
			t52 = t52 & live;
		}
		if any(&live) {
			let t72 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t72, res);
			live = live & !live;
		}
	}
	res
}

/// `ch_step_arg`.
pub(super) unsafe fn i71c34491d04b3719(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, x2: R<4>, x3: R<4>, x4: R<2>, x5: R<2>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x8 = Z2;
	let [mut x6, mut x7] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = i13051206617fb895(l, lid0, live, x0, x4);
	x7 = i01879d3765351561(l, lid0, live, x0, x4);
	let t0 = splat(1u32);
	let t1 = x5 + t0;
	let t2 = icfb3d2082cf714c9(l, lid0, live, x0, x2, x3, x6, x7);
	x8 = ceq_r(t1, t2);
	let t3 = live & x8;
	let mut t4: R<2> = x8;
	if any(&t3) {
		let t5 = splat64(a0 as usize as u64);
		let t6 = splat(a1);
		let t7 = splat(4u32);
		let t8 = ib22974c45b223b2c(l, lid0, t3, t5, t6, x4, t7);
		let t9: R<4>;
		let t10 = bits(&t3);
		if t10.count_ones() <= 2 {
			let t11 = words4(x1);
			let mut t12 = [0u32; 16];
			let mut t13 = t10;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, 27u32);
				let t15: u64 = t14 as u64;
				t12[j] = t15 as u32;
				t12[8 + j] = (t15 >> 32) as u32;
			}
			t9 = regs4(t12);
		} else {
			t9 = i655228825d41843c(l, lid0, t3, x1, 27u32);
		}
		let t16 = eq64(t8, t9);
		t4 = bsl_r(t3, t16, t4);
	}
	let mut t17 = Z4;
	let t18 = live & t4;
	let t19 = live & !t4;
	{
		let t20 = splat64(((-1i32) as i64) as u64);
		t17 = bsl_w(t18, t20, t17);
	}
	{
		let t21 = cat_w(lo(x5), Z2);
		t17 = bsl_w(t19, t21, t17);
	}
	res = ie1c1eedb49888e82(l, lid0, live, x0, x2, x3, x6, x7, t17);
	return res;
}

/// `clif_rows_col`.
pub(super) unsafe fn i71ceda5bf5278232(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = 0u32;
	x4 = 0u32;
	x3 = x1;
	x4 = x2;
	x5 = (x0.wrapping_add((x3.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	x6 = (x5 as i32) as u32;
	x7 = x3.wrapping_add(24u32);
	x8 = x7 & (18446744073709551608u64 as u32);
	x9 = x6.wrapping_mul(8u32);
	x10 = x8.wrapping_add(x9);
	x11 = x4;
	x12 = x11.wrapping_mul(776u32);
	x13 = x10.wrapping_add(x12);
	res = x13;
	return res;
}

/// `enc_form`.
pub(super) unsafe fn i71d15240d8745ba2(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: i64, x2: i64) -> i64 {
	let mut x3: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	x3 = 1i64.wrapping_shl(18i64 as u32).wrapping_sub(1i64);
	if ((x0) == (0u32)) {
		res = x1;
		return res;
	}
	if ((x0) == (1u32)) {
		res = x1.wrapping_shr(18i64 as u32);
		return res;
	}
	if ((x0) == (2u32)) {
		res = x1 & x3;
		return res;
	}
	if ((x0) == (3u32)) {
		res = (x1 as u64).wrapping_sub(x2 as u64) as i64;
		return res;
	}
	if ((x0) == (4u32)) {
		res = (x1.wrapping_shr(18i64 as u32) as u64).wrapping_sub(x2.wrapping_shr(18i64 as u32) as u64) as i64;
		return res;
	}
	res = (x1 & x3).wrapping_sub(x2 & x3);
	return res;
}

/// `ch_before`.
pub(super) unsafe fn i71fc5231e12c376c(l: &Launch, lid0: u32, k: R<2>, x0: i64, x1: i64, x2: i64, x3: i64) -> bool {
	let mut live = k;
	let mut res: bool = false;
	let mut t0: bool = x0 < x2;
	if !t0 {
		let mut t1: bool = x0 == x2;
		if t1 {
			t1 = x1 < x3;
		}
		t0 = t1;
	}
	res = t0;
	return res;
}

/// `k0_index_one`.
pub(super) unsafe fn i721977ba6ac56a3d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) {
	let mut x4 = [0u8; 16];
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x5 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x2 = if6cfa2182ee8fe25(l, lid0, live, x0);
	x3 = ia472937c579aa773(l, lid0, live, x0);
	if any(&live) { core::ptr::write_bytes((x4.as_mut_ptr() as *const u8) as *mut u8, 0, 16); }
	((x4.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(0u32);
	((x4.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u32).write_unaligned(0u32);
	((x4.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u32).write_unaligned(0u32);
	((x4.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u32).write_unaligned(0u32);
	let t0 = ix_on(live, x1);
	let t1 = ld_u32(x0 as *const u8, t0, 1);
	let t2 = id5f3bfe3600ac355(l, lid0, live, t1, 0u32, x4.as_mut_ptr() as *const u8);
	let t3 = splat(x2.wrapping_sub(1u32));
	x5 = t2 & t3;
	let mut t4 = live;
	loop {
		let t5 = splat(if true { u32::MAX } else { 0 });
		t4 = t4 & t5;
		if !any(&t4) { break; }
		let t6 = splat(4u32);
		let t7 = t6 * x5;
		let t8: R<2> = lo(t7);
		let t9 = splat64(x0.wrapping_add((x3 as u64) as usize) as usize as u64) + cat_w(t8, Z2);
		let t10 = cat_w(lo(t9), hi(t9));
		let t11 = Z2;
		let t12 = ife9d57c6dc79fc4e(l, lid0, t4, t10, t11, x1);
		let t13 = ceq_r(t12, t11);
		let t14 = t4 & t13;
		{
			live = live & !t14;
		}
		let t15 = t4 & live;
		let t16 = splat(1u32);
		let t17 = x5 + t16;
		let t18 = splat(x2.wrapping_sub(1u32));
		x5 = t17 & t18;
		t4 = t4 & live;
	}
}


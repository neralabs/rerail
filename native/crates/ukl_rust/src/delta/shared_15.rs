//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `consolidate_encsum_items_inner`.
pub(super) unsafe fn i498c52d40fffafd2(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i90b50608b272300f(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i90b50608b272300f(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wv_px_first`.
pub(super) unsafe fn i499a6fae6da17f07(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, x5: R<2>) -> R<2> {
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x7 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x6 <= x3 { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2: R<2>;
		let t3 = bits(&t0);
		if t3.count_ones() <= 2 {
			let mut t4 = [0u32; 8];
			let mut t5 = t3;
			while t5 != 0 {
				let j = t5.trailing_zeros() as usize;
				t5 &= t5 - 1;
				let t6 = ifc2dc792248371e5(l, lid0, splat(u32::MAX), x0, x6);
				t4[j] = t6;
			}
			t2 = regs2(t4);
		} else {
			let t7 = ifc2dc792248371e5(l, lid0, t0, x0, x6);
			t2 = splat(t7);
		}
		let t8: R<2>;
		let t9 = bits(&t0);
		if t9.count_ones() <= 2 {
			let t10 = words2(t2);
			let mut t11 = [0u32; 8];
			let mut t12 = t9;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i62155d9512bf46fa(l, lid0, splat(u32::MAX), x0, t10[j]);
				t11[j] = t13;
			}
			t8 = regs2(t11);
		} else {
			let t14 = splat64(x0 as usize as u64);
			t8 = i3235ebf0dfd9f4aa(l, lid0, t0, t14, t2);
		}
		let t15 = splat(24u32);
		let t16 = t8 + t15;
		let t17 = ix_on(t0, t16);
		x7 = ld_u32(x0 as *const u8, t17, 1);
		x8 = 1u32;
		let mut t18 = t0;
		loop {
			let t19 = splat(x8);
			let t20 = clt_r(t19, x7);
			let mut t21: bool = x6 < x3;
			if !t21 {
				t21 = x8 < x4;
			}
			let t22 = splat(if t21 { u32::MAX } else { 0 });
			let t23 = t20 & t22;
			t18 = t18 & t23;
			if !any(&t18) { break; }
			let t24: R<2>;
			let t25 = bits(&t18);
			if t25.count_ones() <= 2 {
				let mut t26 = [0u32; 8];
				let mut t27 = t25;
				while t27 != 0 {
					let j = t27.trailing_zeros() as usize;
					t27 &= t27 - 1;
					let t28 = iee72b981b358870e(l, lid0, splat(u32::MAX), x0, x1, x2, x6, x8);
					t26[j] = vgetq_lane_u32::<0>(t28[0]);
				}
				t24 = regs2(t26);
			} else {
				t24 = iee72b981b358870e(l, lid0, t18, x0, x1, x2, x6, x8);
			}
			let t29 = ceq_r(t24, x5);
			let t30 = t18 & t29;
			{
				let t31 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t30, t31, res);
				live = live & !t30;
			}
			let t32 = t18 & live;
			let t33 = x8;
			x8 = x8.wrapping_add(1u32);
			t18 = t18 & live;
		}
		let t34 = t0 & live;
		let t35 = x6;
		x6 = x6.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t36 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t36, res);
		live = live & !live;
	}
	res
}

/// `ukl_sg_min`.
#[inline]
pub(super) unsafe fn i4a382eaf33a9c0b3(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = i9587f3e8e66a8949(l, lid0, live, x0);
	return res;
}

/// `wv_pcol`.
pub(super) unsafe fn i4a4c198a407b641c(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
    let a0: u32 = (x0.wrapping_add(100usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a2: u32 = (x0.wrapping_add(116usize) as *const u32).read_unaligned();
	let mut x2: u32 = 0;
	let [mut x3, mut x4] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if ((a0) == (4294967295u32)) {
		res = splat(4294967295u32);
		return res;
	}
	x2 = 0u32;
	let mut t0 = live;
	loop {
		let t1: R<2>;
		let t2 = bits(&t0);
		if t2.count_ones() <= 2 {
			let mut t3 = [0u32; 8];
			let mut t4 = t2;
			while t4 != 0 {
				let j = t4.trailing_zeros() as usize;
				t4 &= t4 - 1;
				let t5 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), a1, a0);
				t3[j] = t5;
			}
			t1 = regs2(t3);
		} else {
			let t6 = i39bde8eeb991a296(l, lid0, t0, a1, a0);
			t1 = splat(t6);
		}
		let t7 = splat(x2);
		let t8 = clt_r(t7, t1);
		t0 = t0 & t8;
		if !any(&t0) { break; }
		let t9: R<2>;
		let t10 = bits(&t0);
		if t10.count_ones() <= 2 {
			let mut t11 = [0u32; 8];
			let mut t12 = t10;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i810d499c41928af9(l, lid0, splat(u32::MAX), a0, x2);
				t11[j] = t13;
			}
			t9 = regs2(t11);
		} else {
			let t14 = i810d499c41928af9(l, lid0, t0, a0, x2);
			t9 = splat(t14);
		}
		x3 = t9;
		let t15 = splat(4u32);
		let t16 = x3 + t15;
		let t17 = ix_on(t0, t16);
		x4 = ld_u32(a1 as *const u8, t17, 1);
		let t18 = ix_on(t0, x3);
		let t19 = ld_u32(a1 as *const u8, t18, 1);
		let t20 = splat(2u32);
		let t21 = ceq_r(t19, t20);
		let t22 = t0 & t21;
		let mut t23: R<2> = t21;
		if any(&t22) {
			let t24 = splat(255u32);
			let t25 = x4 & t24;
			let t26 = splat(a2);
			let t27 = ceq_r(t25, t26);
			t23 = bsl_r(t22, t27, t23);
		}
		let t28: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
		let t29 = splat(255u32);
		let t30 = t28 & t29;
		let t31 = splat(x1);
		let t32 = ceq_r(t30, t31);
		let t33 = t23 & t32;
		let t34 = t0 & t33;
		{
			let t35 = splat(x2);
			res = bsl_r(t34, t35, res);
			live = live & !t34;
		}
		let t36 = t0 & live;
		let t37 = x2;
		x2 = x2.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t38 = splat(4294967295u32);
		res = bsl_r(live, t38, res);
		live = live & !live;
	}
	res
}

/// `i128_lt`.
pub(super) unsafe fn i4ac21a9caf4ece9e(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 16);
	let t3 = iota(x1i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t4, 88);
	let t6 = lt64s(t2, t5);
	let t7 = live & !t6;
	let mut t8: R<2> = t6;
	if any(&t7) {
		let t9 = ix_on(t7, t0);
		let t10 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t9, 16);
		let t11 = ix_on(t7, t3);
		let t12 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t11, 88);
		let t13 = eq64(t10, t12);
		let t14 = ix_on(t7, t0);
		let t15 = ld_u64(x0b as *const u8, t14, 16);
		let t16 = ix_on(t7, t3);
		let t17 = ld_u64(x1b as *const u8, t16, 88);
		let t18 = lt64(t15, t17);
		let t19 = t13 & t18;
		t8 = bsl_r(t7, t19, t8);
	}
	res = t8;
	return res;
}

/// `kctx`.
pub(super) unsafe fn i4b04de308366e025(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> [[u8; 16]; 8] {
	let [mut x1_8, mut x1_12] = [Z2; 2];
	let mut x1_0 = Z4;
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1_0 = ld_u64(x0b as *const u8, t1, 64);
	let t2 = addrs_w(x1_0, live);
	let t3 = ix_on(live, t0);
	x1_8 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t3, 64);
	let t4 = ix_on(live, t0);
	x1_12 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t4, 64);
	let mut t5 = [[0u8; 16]; 8];
	let t6 = words4(x1_0);
	let t7 = words2(x1_8);
	let t8 = words2(x1_12);
	for j in 0..8 { (t5[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8); (t5[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t7[j]); (t5[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t8[j]); }
	for j in 0..8 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `ukl_popcount64`.
#[inline]
pub(super) unsafe fn i4b09f1674e15d1ae(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = R(core::array::from_fn(|r| vaddq_u32(vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[r])))), vpaddlq_u16(vpaddlq_u8(vcntq_u8(vreinterpretq_u8_u32(x0[r + 2])))))));
	return res;
}

/// `by_pos`.
#[inline]
pub(super) unsafe fn i4b30c8fc9936e08b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: u32) -> R<2> {
    let a0: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(a0);
	let t1 = t0 + x1;
	let t2 = iota(x2.wrapping_add(a0));
	res = i4826cab66bce2f14(l, lid0, live, x0, t1, t2);
	return res;
}

/// `wave_gate_pick_inner`.
pub(super) unsafe fn i4b401240067afcb7(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: *const u8 = core::ptr::null();
	let mut x13 = Z2;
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
		let t11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = ibd9704073a446717(l, lid0, live, arg1, t11, 0u64 as u64 as usize as *const u8, 2u32, (arg2.wrapping_add(4usize) as *const u32).read_unaligned(), (arg2 as *const u32).read_unaligned(), 0u64 as u64 as usize as *const u8);
		let t13 = i3ddee5ce3541c095(l, lid0, live, t12.as_ptr(), t0);
		let t14 = !t13;
		let t15 = live & t14;
		{
			live = live & !t15;
		}
		if any(&live) {
			x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(10u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x13 = i10f8f4ce6b9f29da(l, lid0, live, x12.wrapping_add(320usize), 1u32);
			let t16 = splat(4u32);
			let t17 = t16 * x13;
			let t18 = splat(384u32);
			let t19 = t18 + t17;
			let t20 = words2(t19);
			stj_u32(live, t0, |j| (x12 as *mut u8).add(t20[j] as usize * 1));
		}
	}
}

/// `enc_end_field`.
pub(super) unsafe fn i4bc1bbeb77100948(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<6>(x0[r])));
	let t1: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<26>(x0[r])));
	let t2 = cat_w(t0, t1);
	let t3 = splat64((63u64 as usize as *const u8) as usize as u64) + t2;
	let (mut t4xl, mut t4xh, mut t4yl, mut t4yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
	vst1q_u32(t4xl.as_mut_ptr().add(0), t3[0]); vst1q_u32(t4xh.as_mut_ptr().add(0), t3[2]); vst1q_u32(t4yl.as_mut_ptr().add(0), x1[0]); vst1q_u32(t4yh.as_mut_ptr().add(0), Z);
	vst1q_u32(t4xl.as_mut_ptr().add(4), t3[1]); vst1q_u32(t4xh.as_mut_ptr().add(4), t3[3]); vst1q_u32(t4yl.as_mut_ptr().add(4), x1[1]); vst1q_u32(t4yh.as_mut_ptr().add(4), Z);
	for j in 0..8 { let q = (((t4xh[j] as u64) << 32 | t4xl[j] as u64) as u64).checked_div(((t4yh[j] as u64) << 32 | t4yl[j] as u64) as u64).unwrap_or(0) as u64; t4xl[j] = q as u32; t4xh[j] = (q >> 32) as u32; }
	let t5: R<2> = R([vld1q_u32(t4xl.as_ptr().add(0)), vld1q_u32(t4xl.as_ptr().add(4))]);
	let t6: R<2> = R([vld1q_u32(t4xh.as_ptr().add(0)), vld1q_u32(t4xh.as_ptr().add(4))]);
	let t7 = cat_w(t5, t6);
	x3 = t7 + splat64(1u64);
	let t8: R<2> = lo(x2);
	let t9 = lt64(x3, cat_w(t8, Z2));
	let mut t10 = Z2;
	let t11 = live & t9;
	let t12 = live & !t9;
	{
		let t13: R<2> = lo(x3);
		t10 = bsl_r(t11, t13, t10);
	}
	{
		t10 = bsl_r(t12, x2, t10);
	}
	res = t10;
	return res;
}

/// `rec_a`.
pub(super) unsafe fn i4bda9d76e9432d3a(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t1, 192);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(88u64 as usize) as *const u8, t3, 192);
	let t5 = x1 * t4;
	let t6 = t5 + x2;
	let t7 = splat(6u32);
	let t8 = t6 * t7;
	let t9 = t8 + x3;
	let t10 = splat(64u32);
	let t11 = t9 * t10;
	res = t2 + t11;
	return res;
}

/// `text_len`.
pub(super) unsafe fn i4bf635fb74c9c5ec(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> R<2> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let [mut x1, mut x2, mut x3, mut x4] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x1 = splat(a0);
	let t0 = Z2;
	x4 = t0;
	let mut t1 = live;
	loop {
		let t2 = i11cc80dd59980fbb(l, lid0, t1, x0, &mut x1, &mut x2);
		x3 = t2;
		let t3 = cne_r(t2, t0);
		let t4 = splat(4294967295u32);
		let t5 = cne_r(x3, t4);
		let t6 = t3 & t5;
		t1 = t1 & t6;
		if !any(&t1) { break; }
		let t7 = x4 + x3;
		x4 = bsl_r(t1, t7, x4);
	}
	res = x4;
	return res;
}

/// `row_is`.
pub(super) unsafe fn i4bf7899116352ed3(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z2;
	x4 = 0u32;
	x5 = i2d0516deba327b22(l, lid0, live, x0b, x0i);
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2 = clt_r(t1, x5);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = splat(x4);
		let t4 = id32b86ce211559fa(l, lid0, t0, x1b, x1i, x2, t3);
		let t5 = splat(x4);
		let t6 = i11ada322d8ad9d5c(l, lid0, t0, x0b, x0i, x3, t5);
		let t7 = ne64(t4, t6);
		let t8 = t0 & t7;
		{
			let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t8, t9, res);
			live = live & !t8;
		}
		let t10 = t0 & live;
		let t11 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t12 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t12, res);
		live = live & !live;
	}
	res
}

/// `sk_reading`.
pub(super) unsafe fn i4bfb639dc8479bf4(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: &mut [R<4>; 3]) -> R<2> {
	let mut x4 = [[0u8; 24]; 8];
	let mut x10: u32 = 0;
	let mut x12: u32 = 0;
	let mut x18: u64 = 0;
	let mut x21: u64 = 0;
	let mut x24: u64 = 0;
	let mut x28: u64 = 0;
	let [mut x5, mut x9, mut x11] = [Z2; 3];
	let [mut x6, mut x7, mut x8, mut x13, mut x14, mut x15, mut x16, mut x17, mut x19, mut x20, mut x22, mut x23, mut x25, mut x26, mut x27, mut x29, mut x30] = [Z4; 17];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(0u32);
	let t1 = words2(t0);
	stj_u64(live, x0, |j| ((x4.as_mut_ptr() as *const u8) as *mut u8).add(t1[j] as usize * 24));
	let t2 = words2(t0);
	stj_u32(live, x1, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t2[j] as usize * 24));
	let t3 = words2(t0);
	stj_u32(live, x2, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(12u64 as usize) as *mut u8).add(t3[j] as usize * 24));
	let t4 = splat(if 1i32 != 0 { 1 } else { 0 });
	let t5 = words2(t0);
	stj_u8(live, t4, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t5[j] as usize * 24));
	let t6 = i1553032534d0b7f9(l, lid0, live, x4.as_mut_ptr() as *const u8, 0u32);
	let t7 = splat(1u32);
	let t8 = cne_r(t6, t7);
	let t9 = live & t8;
	{
		let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t9, t10, res);
		live = live & !t9;
	}
	if any(&live) {
		x5 = i1553032534d0b7f9(l, lid0, live, x4.as_mut_ptr() as *const u8, 0u32);
		let t11: R<4>;
		let t12 = bits(&live);
		if t12.count_ones() <= 2 {
			let mut t13 = [0u32; 16];
			let mut t14 = t12;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t16 = i5ad7abb50c6bcaf2(l, lid0, t15);
				let t17: u64 = t16;
				t13[j] = t17 as u32;
				t13[8 + j] = (t17 >> 32) as u32;
			}
			t11 = regs4(t13);
		} else {
			t11 = i08719beb2fe0c168(l, lid0, live, x4.as_mut_ptr() as *const u8, 0u32);
		}
		x6 = t11;
		let t18 = splat64(0u64);
		x7 = t18;
		x8 = t18;
		let t19 = Z2;
		x9 = t19;
		x10 = 0u32;
		loop {
			if !(x10 < 256u32) { break; }
			x11 = i1553032534d0b7f9(l, lid0, live, x4.as_mut_ptr() as *const u8, 0u32);
			let t20: R<4>;
			let t21 = bits(&live);
			if t21.count_ones() <= 2 {
				let t22 = words2(x11);
				let mut t23 = [0u32; 16];
				let mut t24 = t21;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = ie4a2ab6ed93f6271(l, lid0, splat(u32::MAX), t22[j]);
					let t26: u64 = t25;
					t23[j] = t26 as u32;
					t23[8 + j] = (t26 >> 32) as u32;
				}
				t20 = regs4(t23);
			} else {
				t20 = i37d3393ec7c5d0aa(l, lid0, live, x11);
			}
			x7 = x7 + t20;
			let t27 = ceq_r(x11, t19);
			let mut t28 = Z2;
			let t29 = live & t27;
			let t30 = live & !t27;
			{
				t28 = bsl_r(t29, t7, t28);
			}
			{
				t28 = bsl_r(t30, t19, t28);
			}
			x9 = x9 + t28;
			let t31 = x10;
			x10 = x10.wrapping_add(1u32);
		}
		x12 = 0u32;
		loop {
			if !(x12 < 256u32) { break; }
			let t32: R<4>;
			let t33 = bits(&live);
			if t33.count_ones() <= 2 {
				let mut t34 = [0u32; 16];
				let mut t35 = t33;
				while t35 != 0 {
					let j = t35.trailing_zeros() as usize;
					t35 &= t35 - 1;
					let t36: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
					let t37 = i5ad7abb50c6bcaf2(l, lid0, t36);
					let t38: u64 = t37;
					t34[j] = t38 as u32;
					t34[8 + j] = (t38 >> 32) as u32;
				}
				t32 = regs4(t34);
			} else {
				t32 = i08719beb2fe0c168(l, lid0, live, x4.as_mut_ptr() as *const u8, 0u32);
			}
			let t39: R<4>;
			let t40 = bits(&live);
			if t40.count_ones() <= 2 {
				let t41 = words4(t32);
				let mut t42 = [0u32; 16];
				let mut t43 = t40;
				while t43 != 0 {
					let j = t43.trailing_zeros() as usize;
					t43 &= t43 - 1;
					let t44 = id27ebf0e7ff51748(l, lid0, splat(u32::MAX), (t41[8 + j] as u64) << 32 | t41[j] as u64);
					let t45: u64 = t44 as u64;
					t42[j] = t45 as u32;
					t42[8 + j] = (t45 >> 32) as u32;
				}
				t39 = regs4(t42);
			} else {
				t39 = icd685fd906a1fa87(l, lid0, live, t32);
			}
			let t46: R<2> = lo(t39);
			x13 = sx64(t46);
			let t47 = lt64s(x13, splat64(0i64 as u64));
			let mut t48 = Z4;
			let t49 = live & t47;
			let t50 = live & !t47;
			{
				let t51 = splat64(0u64) - x13;
				t48 = bsl_w(t49, t51, t48);
			}
			{
				t48 = bsl_w(t50, x13, t48);
			}
			x14 = t48;
			let t52 = x14 * x14;
			let t53: R<4>;
			let t54 = bits(&live);
			if t54.count_ones() <= 2 {
				let t55 = words4(x8);
				let t56 = words4(t52);
				let mut t57 = [0u32; 16];
				let mut t58 = t54;
				while t58 != 0 {
					let j = t58.trailing_zeros() as usize;
					t58 &= t58 - 1;
					let t59 = i3945503ec1602e5e(l, lid0, splat(u32::MAX), (t55[8 + j] as u64) << 32 | t55[j] as u64, (t56[8 + j] as u64) << 32 | t56[j] as u64);
					let t60: u64 = t59;
					t57[j] = t60 as u32;
					t57[8 + j] = (t60 >> 32) as u32;
				}
				t53 = regs4(t57);
			} else {
				t53 = i439aef31cc1a78b9(l, lid0, live, x8, t52);
			}
			x8 = t53;
			let t61 = x12;
			x12 = x12.wrapping_add(1u32);
		}
		let t62: R<4>;
		let t63 = bits(&live);
		if t63.count_ones() <= 2 {
			let mut t64 = [0u32; 16];
			let mut t65 = t63;
			while t65 != 0 {
				let j = t65.trailing_zeros() as usize;
				t65 &= t65 - 1;
				let t66: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t67 = i5ad7abb50c6bcaf2(l, lid0, t66);
				let t68: u64 = t67;
				t64[j] = t68 as u32;
				t64[8 + j] = (t68 >> 32) as u32;
			}
			t62 = regs4(t64);
		} else {
			t62 = i08719beb2fe0c168(l, lid0, live, x4.as_mut_ptr() as *const u8, 0u32);
		}
		x15 = t62;
		x16 = t18;
		x17 = t18;
		let t69 = ix_on(live, t0);
		let t70 = ld_u8((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t69, 24);
		let t71: R<2> = R(core::array::from_fn(|r| vceqzq_u32(t70[r])));
		let t72 = live & t71;
		{
			let t73 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t72, t73, res);
			live = live & !t72;
		}
		if any(&live) {
			let t74 = ceq_r(x5, t19);
			let t75 = live & t74;
			if any(&t75) {
				let t76 = lt64(splat64(64u64), x15);
				let t77 = t75 & t76;
				{
					let t78 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t77, t78, res);
					live = live & !t77;
				}
				let t79 = t75 & live;
				if any(&t79) {
					x18 = 0u64;
					let mut t80 = t79;
					loop {
						let t81 = lt64(splat64(x18), x15);
						let t82 = t80 & t81;
						let mut t83: R<2> = t81;
						if any(&t82) {
							let t84 = ix_on(t82, t0);
							let t85 = ld_u8((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t84, 24);
							let t86 = tst_r(t85, t85);
							t83 = bsl_r(t82, t86, t83);
						}
						t80 = t80 & t83;
						if !any(&t80) { break; }
						let t87: R<4>;
						let t88 = bits(&t80);
						if t88.count_ones() <= 2 {
							let mut t89 = [0u32; 16];
							let mut t90 = t88;
							while t90 != 0 {
								let j = t90.trailing_zeros() as usize;
								t90 &= t90 - 1;
								let t91: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
								let t92 = i5ad7abb50c6bcaf2(l, lid0, t91);
								let t93: u64 = t92;
								t89[j] = t93 as u32;
								t89[8 + j] = (t93 >> 32) as u32;
							}
							t87 = regs4(t89);
						} else {
							t87 = i08719beb2fe0c168(l, lid0, t80, x4.as_mut_ptr() as *const u8, 0u32);
						}
						let t94: R<4>;
						let t95 = bits(&t80);
						if t95.count_ones() <= 2 {
							let mut t96 = [0u32; 16];
							let mut t97 = t95;
							while t97 != 0 {
								let j = t97.trailing_zeros() as usize;
								t97 &= t97 - 1;
								let t98: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
								let t99 = i5ad7abb50c6bcaf2(l, lid0, t98);
								let t100: u64 = t99;
								t96[j] = t100 as u32;
								t96[8 + j] = (t100 >> 32) as u32;
							}
							t94 = regs4(t96);
						} else {
							t94 = i08719beb2fe0c168(l, lid0, t80, x4.as_mut_ptr() as *const u8, 0u32);
						}
						x19 = t94;
						let t101 = lt64s(splat64(0i64 as u64), x19);
						let mut t102 = Z2;
						let t103 = t80 & t101;
						let t104 = t80 & !t101;
						{
							t102 = bsl_r(t103, t7, t102);
						}
						{
							t102 = bsl_r(t104, t19, t102);
						}
						let t105: R<2> = lo(t102);
						let t106 = x16 + cat_w(t105, Z2);
						x16 = bsl_w(t80, t106, x16);
						let t107 = x19 * x19;
						let t108 = x17 + t107;
						x17 = bsl_w(t80, t108, x17);
						let t109 = t80 & live;
						let t110 = x18;
						x18 = x18.wrapping_add(1u64);
					}
				}
			}
			let t111 = live & !t74;
			if any(&t111) {
				let t112 = ceq_r(x5, t7);
				let t113 = t111 & t112;
				if any(&t113) {
					let t114: R<4>;
					let t115 = bits(&t113);
					if t115.count_ones() <= 2 {
						let mut t116 = [0u32; 16];
						let mut t117 = t115;
						while t117 != 0 {
							let j = t117.trailing_zeros() as usize;
							t117 &= t117 - 1;
							let t118: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
							let t119 = i5ad7abb50c6bcaf2(l, lid0, t118);
							let t120: u64 = t119;
							t116[j] = t120 as u32;
							t116[8 + j] = (t120 >> 32) as u32;
						}
						t114 = regs4(t116);
					} else {
						t114 = i08719beb2fe0c168(l, lid0, t113, x4.as_mut_ptr() as *const u8, 0u32);
					}
					x20 = t18;
					x21 = 0u64;
					let mut t121 = t113;
					loop {
						let t122 = lt64(splat64(x21), x15);
						let t123 = t121 & t122;
						let mut t124: R<2> = t122;
						if any(&t123) {
							let t125 = ix_on(t123, t0);
							let t126 = ld_u8((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t125, 24);
							let t127 = tst_r(t126, t126);
							t124 = bsl_r(t123, t127, t124);
						}
						t121 = t121 & t124;
						if !any(&t121) { break; }
						let t128: R<4>;
						let t129 = bits(&t121);
						if t129.count_ones() <= 2 {
							let mut t130 = [0u32; 16];
							let mut t131 = t129;
							while t131 != 0 {
								let j = t131.trailing_zeros() as usize;
								t131 &= t131 - 1;
								let t132: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
								let t133 = i5ad7abb50c6bcaf2(l, lid0, t132);
								let t134: u64 = t133;
								t130[j] = t134 as u32;
								t130[8 + j] = (t134 >> 32) as u32;
							}
							t128 = regs4(t130);
						} else {
							t128 = i08719beb2fe0c168(l, lid0, t121, x4.as_mut_ptr() as *const u8, 0u32);
						}
						x22 = t128;
						x20 = x20 + x22;
						let t135 = eq64(x22, splat64(0u64));
						let t136: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x21 > 0u64 { u32::MAX } else { 0 }), t135[r])));
						let t137 = ge64(x20, splat64(4096u64));
						let t138 = t136 | t137;
						let t139 = t121 & t138;
						{
							let t140 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							res = bsl_r(t139, t140, res);
							live = live & !t139;
						}
						let t141 = t121 & live;
						if any(&t141) {
							let t142: R<4>;
							let t143 = bits(&t141);
							if t143.count_ones() <= 2 {
								let mut t144 = [0u32; 16];
								let mut t145 = t143;
								while t145 != 0 {
									let j = t145.trailing_zeros() as usize;
									t145 &= t145 - 1;
									let t146: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
									let t147 = i5ad7abb50c6bcaf2(l, lid0, t146);
									let t148: u64 = t147;
									t144[j] = t148 as u32;
									t144[8 + j] = (t148 >> 32) as u32;
								}
								t142 = regs4(t144);
							} else {
								t142 = i08719beb2fe0c168(l, lid0, t141, x4.as_mut_ptr() as *const u8, 0u32);
							}
							x23 = t142;
							let t149 = x23 * x23;
							let t150 = x17 + t149;
							x17 = bsl_w(t141, t150, x17);
						}
						let t151 = t121 & live;
						let t152 = x21;
						x21 = x21.wrapping_add(1u64);
						t121 = t121 & live;
					}
					let t153 = t113 & live;
					if any(&t153) {
						x16 = bsl_w(t153, x15, x16);
					}
				}
				let t154 = t111 & !t112;
				if any(&t154) {
					let t155 = splat(2u32);
					let t156 = ceq_r(x5, t155);
					let t157 = t154 & t156;
					if any(&t157) {
						x24 = 0u64;
						let mut t158 = t157;
						loop {
							let t159 = lt64(splat64(x24), x15);
							let t160 = t158 & t159;
							let mut t161: R<2> = t159;
							if any(&t160) {
								let t162 = ix_on(t160, t0);
								let t163 = ld_u8((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t162, 24);
								let t164 = tst_r(t163, t163);
								t161 = bsl_r(t160, t164, t161);
							}
							t158 = t158 & t161;
							if !any(&t158) { break; }
							let t165: R<4>;
							let t166 = bits(&t158);
							if t166.count_ones() <= 2 {
								let mut t167 = [0u32; 16];
								let mut t168 = t166;
								while t168 != 0 {
									let j = t168.trailing_zeros() as usize;
									t168 &= t168 - 1;
									let t169: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
									let t170 = i5ad7abb50c6bcaf2(l, lid0, t169);
									let t171: u64 = t170;
									t167[j] = t171 as u32;
									t167[8 + j] = (t171 >> 32) as u32;
								}
								t165 = regs4(t167);
							} else {
								t165 = i08719beb2fe0c168(l, lid0, t158, x4.as_mut_ptr() as *const u8, 0u32);
							}
							x25 = t165;
							let t172: R<4>;
							let t173 = bits(&t158);
							if t173.count_ones() <= 2 {
								let mut t174 = [0u32; 16];
								let mut t175 = t173;
								while t175 != 0 {
									let j = t175.trailing_zeros() as usize;
									t175 &= t175 - 1;
									let t176: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
									let t177 = i5ad7abb50c6bcaf2(l, lid0, t176);
									let t178: u64 = t177;
									t174[j] = t178 as u32;
									t174[8 + j] = (t178 >> 32) as u32;
								}
								t172 = regs4(t174);
							} else {
								t172 = i08719beb2fe0c168(l, lid0, t158, x4.as_mut_ptr() as *const u8, 0u32);
							}
							x26 = t172;
							let t179 = ge64(x25, splat64(4294967296u64));
							let t180 = t158 & t179;
							{
								let t181 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								res = bsl_r(t180, t181, res);
								live = live & !t180;
							}
							let t182 = t158 & live;
							if any(&t182) {
								let t183 = lt64(splat64(0u64), x26);
								let t184 = t182 & t183;
								{
									let t185 = x16 + splat64(1u64);
									let t186 = x16;
									x16 = bsl_w(t184, t185, x16);
									let t187 = x26 * x26;
									let t188 = x17 + t187;
									x17 = bsl_w(t184, t188, x17);
								}
							}
							let t189 = t158 & live;
							let t190 = x24;
							x24 = x24.wrapping_add(1u64);
							t158 = t158 & live;
						}
						let t191 = t157 & live;
						if any(&t191) {
							let t192 = lt64(splat64(1024u64), x15);
							let t193 = t191 & t192;
							{
								let t194 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								res = bsl_r(t193, t194, res);
								live = live & !t193;
							}
						}
					}
					let t195 = t154 & !t156;
					if any(&t195) {
						let t196 = splat(3u32);
						let t197 = ceq_r(x5, t196);
						let t198 = t195 & t197;
						if any(&t198) {
							x27 = t18;
							x28 = 0u64;
							let mut t199 = t198;
							loop {
								let t200 = lt64(splat64(x28), x15);
								let t201 = t199 & t200;
								let mut t202: R<2> = t200;
								if any(&t201) {
									let t203 = ix_on(t201, t0);
									let t204 = ld_u8((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t203, 24);
									let t205 = tst_r(t204, t204);
									t202 = bsl_r(t201, t205, t202);
								}
								t199 = t199 & t202;
								if !any(&t199) { break; }
								let t206: R<4>;
								let t207 = bits(&t199);
								if t207.count_ones() <= 2 {
									let mut t208 = [0u32; 16];
									let mut t209 = t207;
									while t209 != 0 {
										let j = t209.trailing_zeros() as usize;
										t209 &= t209 - 1;
										let t210: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
										let t211 = i5ad7abb50c6bcaf2(l, lid0, t210);
										let t212: u64 = t211;
										t208[j] = t212 as u32;
										t208[8 + j] = (t212 >> 32) as u32;
									}
									t206 = regs4(t208);
								} else {
									t206 = i08719beb2fe0c168(l, lid0, t199, x4.as_mut_ptr() as *const u8, 0u32);
								}
								x29 = t206;
								x27 = x27 + x29;
								let t213 = eq64(x29, splat64(0u64));
								let t214: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x28 > 0u64 { u32::MAX } else { 0 }), t213[r])));
								let t215 = ge64(x27, splat64(256u64.wrapping_mul(32u64)));
								let t216 = t214 | t215;
								let t217 = t199 & t216;
								{
									let t218 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
									res = bsl_r(t217, t218, res);
									live = live & !t217;
								}
								let t219 = t199 & live;
								if any(&t219) {
									let t220: R<4>;
									let t221 = bits(&t219);
									if t221.count_ones() <= 2 {
										let mut t222 = [0u32; 16];
										let mut t223 = t221;
										while t223 != 0 {
											let j = t223.trailing_zeros() as usize;
											t223 &= t223 - 1;
											let t224: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
											let t225 = i5ad7abb50c6bcaf2(l, lid0, t224);
											let t226: u64 = t225;
											t222[j] = t226 as u32;
											t222[8 + j] = (t226 >> 32) as u32;
										}
										t220 = regs4(t222);
									} else {
										t220 = i08719beb2fe0c168(l, lid0, t219, x4.as_mut_ptr() as *const u8, 0u32);
									}
								}
								let t227 = t199 & live;
								let t228 = x28;
								x28 = x28.wrapping_add(1u64);
								t199 = t199 & live;
							}
							let t229 = t198 & live;
							if any(&t229) {
								let t230: R<4>;
								let t231 = bits(&t229);
								if t231.count_ones() <= 2 {
									let t232 = words4(x7);
									let t233 = words2(x9);
									let t234 = words4(x6);
									let mut t235 = [0u32; 16];
									let mut t236 = t231;
									while t236 != 0 {
										let j = t236.trailing_zeros() as usize;
										t236 &= t236 - 1;
										let t237 = i9573d799b0dcb8e8(l, lid0, splat(u32::MAX), (t232[8 + j] as u64) << 32 | t232[j] as u64, t233[j], (t234[8 + j] as u64) << 32 | t234[j] as u64);
										let t238: u64 = t237;
										t235[j] = t238 as u32;
										t235[8 + j] = (t238 >> 32) as u32;
									}
									t230 = regs4(t235);
								} else {
									t230 = ia92856104926a4ca(l, lid0, t229, x7, x9, x6);
								}
								x16 = bsl_w(t229, t230, x16);
								let t239: R<4>;
								let t240 = bits(&t229);
								if t240.count_ones() <= 2 {
									let t241 = words4(x6);
									let t242 = words4(x6);
									let mut t243 = [0u32; 16];
									let mut t244 = t240;
									while t244 != 0 {
										let j = t244.trailing_zeros() as usize;
										t244 &= t244 - 1;
										let t245 = ie97479e23b5acb05(l, lid0, splat(u32::MAX), (t241[8 + j] as u64) << 32 | t241[j] as u64, (t242[8 + j] as u64) << 32 | t242[j] as u64);
										let t246: u64 = t245;
										t243[j] = t246 as u32;
										t243[8 + j] = (t246 >> 32) as u32;
									}
									t239 = regs4(t243);
								} else {
									t239 = ifa48334e9f5ddb03(l, lid0, t229, x6, x6);
								}
								x30 = t239;
								let t247 = lt64(x8, x6);
								let mut t248 = Z4;
								let t249 = t229 & t247;
								let t250 = t229 & !t247;
								{
									t248 = bsl_w(t249, x6, t248);
								}
								{
									let t251 = lt64(x30, x8);
									let mut t252 = Z4;
									let t253 = t250 & t251;
									let t254 = t250 & !t251;
									{
										t252 = bsl_w(t253, x30, t252);
									}
									{
										t252 = bsl_w(t254, x8, t252);
									}
									t248 = bsl_w(t250, t252, t248);
								}
								x17 = bsl_w(t229, t248, x17);
							}
						}
						let t255 = t195 & !t197;
						{
							let t256 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							res = bsl_r(t255, t256, res);
							live = live & !t255;
						}
					}
				}
			}
			if any(&live) {
				let t257 = ix_on(live, t0);
				let t258 = ld_u8((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t257, 24);
				let t259: R<2> = R(core::array::from_fn(|r| vceqzq_u32(t258[r])));
				let t260 = live & !t259;
				let mut t261: R<2> = t259;
				if any(&t260) {
					let t262 = ix_on(t260, t0);
					let t263 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t262, 24);
					let t264 = cne_r(t263, x2);
					t261 = bsl_r(t260, t264, t261);
				}
				let t265 = live & t261;
				{
					let t266 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t265, t266, res);
					live = live & !t265;
				}
				if any(&live) {
					(*x3)[0] = bsl_w(live, x6, (*x3)[0]);
					(*x3)[1] = bsl_w(live, x16, (*x3)[1]);
					(*x3)[2] = bsl_w(live, x17, (*x3)[2]);
					let t267 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(live, t267, res);
					live = live & !live;
				}
			}
		}
	}
	res
}

/// `merge_rowsout_inner`.
pub(super) unsafe fn i4c16021fc807483b(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t11 = i57a1c2a52ee79454(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t14, 48);
		let t16 = ia57580007c500a69(l, lid0, live, t12, t15);
		x13 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t17 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t18 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t19 = i31dbde9244ca8182(l, lid0, live, t17, t11.as_ptr() as *const u8, 0u32, t18);
		let t20 = i64061235876550ca(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t21 = clt_r(t0, t20);
		let t22 = live & t21;
		if any(&t22) {
			ibbb9f81ebbcbfb3c(l, lid0, t22, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x10);
			iaf76167d32f02a8c(l, lid0, t22, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x10);
		}
		let t23 = if71359aadf1d9fd1(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t24 = ix_on(live, t13);
		let t25 = ld_u32((t23.as_ptr() as *const u8) as *const u8, t24, 216);
		let t26 = if71359aadf1d9fd1(l, lid0, live, t11.as_ptr() as *const u8, 0u32);
		let t27 = ix_on(live, t13);
		let t28 = ld_u32((t26.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t27, 216);
		let t29 = t25 + t28;
		let t30 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t31 = t29 * t30;
		let t32 = clt_r(t0, t31);
		let t33 = live & t32;
		if any(&t33) {
			let t34 = i4367f4c19bc20b8b(l, lid0, t33, t11.as_ptr() as *const u8, 0u32, x13);
			ia16c03e2c7f14445(l, lid0, t33, x13, t19.as_ptr() as *const u8, 0u32, t34.as_ptr() as *const u8, 0u32, x10);
		}
		let t35 = ix_on(live, t13);
		let t36 = ld_u64((t11.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t35, 48);
		let t37 = ie97465fd132fcc5e(l, lid0, live, t36);
		let t38 = i85c279888c4e1613(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t39 = id6a5a87afdb46d2f(l, lid0, live, t38);
		let t40 = t37 * t39;
		let t41 = clt_r(t0, t40);
		let t42 = live & t41;
		if any(&t42) {
			let t43 = i4367f4c19bc20b8b(l, lid0, t42, t11.as_ptr() as *const u8, 0u32, x13);
			let t44 = bits(&t42);
			if t44.count_ones() <= 2 {
				let mut t45 = t44;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46: *const u8 = ((t11.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
					let t47: *const u8 = ((t43.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(312));
					i64d6ece3a8b3b436(l, lid0, t46, x13, t47, x10.wrapping_add(j as u32));
				}
			} else {
				iab6a1fa3f51efe73(l, lid0, t42, t11.as_ptr() as *const u8, 0u32, x13, t43.as_ptr() as *const u8, 0u32, x10);
			}
		}
	}
}

/// `merge_open_items_n`.
#[inline]
pub(super) unsafe fn i4c4ae921d2e5a9dc(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `rr_sym_value`.
#[inline]
pub(super) unsafe fn i4cc6d9b977b01ede(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i615bbdcd81715c06(l, lid0, live, x0, x1);
	res = ((x0.wrapping_add(16usize) as *const *const u8).read_unaligned().wrapping_add(t0.wrapping_add(4u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `col_val`.
pub(super) unsafe fn i4cd05dd80ba711de(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = x1 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	let t4 = lda_u32(t3, live);
	let t5 = splat(12u32);
	let t6 = x1 + t5;
	let t7: R<2> = lo(t6);
	let t8 = x0 + cat_w(t7, Z2);
	let t9 = lda_u32(t8, live);
	let t10: R<2> = lo(t9);
	let t11 = shl64(cat_w(t10, Z2), 32u64 as u32);
	let t12: R<2> = lo(t4);
	res = cat_w(t12, Z2) | t11;
	return res;
}

/// `cache_find`.
pub(super) unsafe fn i4cdfbbebd37ec974(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: *const u8) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = if6cfa2182ee8fe25(l, lid0, live, x0);
	if ((x4) == (0u32)) {
		res = 4294967295u32;
		return res;
	}
	x5 = ia472937c579aa773(l, lid0, live, x0);
	let t0 = i8b0e142c3b13ecea(l, lid0, live, x1, x2, x3);
	x6 = t0 & x4.wrapping_sub(1u32);
	't1: loop {
		if !true { break; }
		x7 = (x0.wrapping_add((x5.wrapping_add(4u32.wrapping_mul(x6)) as u64) as usize) as *const u32).read_unaligned();
		if ((x7) == (0u32)) {
			res = 4294967295u32;
			return res;
		}
		let t2 = ib7152969f18dc84c(l, lid0, live, x0, x7, x1, x2, x3);
		if t2 {
			res = x7;
			return res;
		}
		x6 = x6.wrapping_add(1u32) & x4.wrapping_sub(1u32);
	}
	res
}

/// `cd_n`.
#[inline]
pub(super) unsafe fn i4ced0396fb2023ef(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(320u64);
	res = lda_u32(t0, live);
	return res;
}

/// `po_bound`.
pub(super) unsafe fn i4d1b0eb222d89fb5(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<4>, x3: R<4>) -> R<2> {
	let mut x5: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x4, mut x6, mut x10] = [Z2; 3];
	let [mut x7, mut x11] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t1, 64);
	let t3 = Z2;
	let t4 = cne_r(t2, t3);
	let t5 = live & t4;
	if any(&t5) {
		let t6 = ix_on(t5, t0);
		let t7 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t6, 64);
		let t8 = ix_on(t5, t0);
		let t9 = ld_u64(x1b.wrapping_add(32u64 as usize) as *const u8, t8, 64);
		let t10 = splat64(((-1i32) as i64) as u64);
		let t11 = splat64(((-1i32) as i64) as u64);
		x4 = i0fef4c6c6236848c(l, lid0, t5, x0, t7, t9, t10, t11);
		x5 = 0u32;
		let mut t12 = t5;
		loop {
			let t13 = splat(x5);
			let t14 = clt_r(t13, x4);
			t12 = t12 & t14;
			if !any(&t12) { break; }
			let t15 = ix_on(t12, t0);
			let t16 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t15, 64);
			let t17 = ix_on(t12, t0);
			let t18 = ld_u64(x1b.wrapping_add(32u64 as usize) as *const u8, t17, 64);
			let t19 = splat64(((-1i32) as i64) as u64);
			let t20 = splat64(((-1i32) as i64) as u64);
			let t21 = splat64((x5 as i64) as u64);
			x6 = i6b9055e007f22be3(l, lid0, t12, x0, t16, t18, t19, t20, t21);
			let t22 = splat(4294967295u32);
			let t23 = cne_r(x6, t22);
			let t24 = t12 & t23;
			let mut t25: R<2> = t23;
			if any(&t24) {
				let t26 = ix_on(t24, t0);
				let t27 = ld_u64(x1b.wrapping_add(24u64 as usize) as *const u8, t26, 64);
				let t28 = cat_w(lo(x6), Z2);
				let t29 = idda650566f6ef327(l, lid0, t24, x0, t27, t28, &mut x7);
				let t30 = splat(1u32);
				let t31 = ceq_r(t29, t30);
				t25 = bsl_r(t24, t31, t25);
			}
			let t32 = eq64(x7, x2);
			let t33 = t25 & t32;
			let t34 = t12 & t33;
			{
				let t35 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t34, t35, res);
				live = live & !t34;
			}
			let t36 = t12 & live;
			let t37 = x5;
			x5 = x5.wrapping_add(1u32);
			t12 = t12 & live;
		}
	}
	if any(&live) {
		x8 = 0u32;
		let mut t38 = live;
		loop {
			let t39 = ix_on(t38, t0);
			let t40 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t39, 64);
			let t41 = splat(x8);
			let t42 = clt_r(t41, t40);
			t38 = t38 & t42;
			if !any(&t38) { break; }
			let mut t43 = Z2;
			let t44 = shr64(x3, (x8 as u64) as u32);
			let t45 = splat(1u32);
			let t46 = lo(t44) & t45;
			let t47 = eq64(cat_w(t46, Z2), splat64(0u64));
			let t48 = t38 & t47;
			if any(&t48) {
				t43 = t43 | t48;
			}
			let t49: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t38[r], live[r]), t43[r])));
			if any(&t49) {
				x9 = 0u32;
				let t50 = splat(x8);
				x10 = id7807d52205fa905(l, lid0, t49, x0, x1b, x1i, t50);
				let mut t51 = t49;
				loop {
					let t52 = splat(x9);
					let t53 = clt_r(t52, x10);
					t51 = t51 & t53;
					if !any(&t51) { break; }
					let t54 = splat(x8);
					let t55 = i5fa93626591b6e89(l, lid0, t51, x0, x1b, x1i, t54, x9, &mut x11);
					let t56 = ceq_r(t55, t45);
					let t57 = eq64(x11, x2);
					let t58 = t56 & t57;
					let t59 = t51 & t58;
					{
						let t60 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(t59, t60, res);
						live = live & !t59;
					}
					let t61 = t51 & live;
					let t62 = x9;
					x9 = x9.wrapping_add(1u32);
					t51 = t51 & live;
				}
			}
			let t63 = t38 & live;
			let t64 = x8;
			x8 = x8.wrapping_add(1u32);
			t38 = t38 & live;
		}
		if any(&live) {
			let t65 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t65, res);
			live = live & !live;
		}
	}
	res
}

/// `delta_below`.
pub(super) unsafe fn i4d30c9917c76c0df(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(64u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(809911634u32);
	let t3 = ceq_r(t1, t2);
	let t4 = live & t3;
	let mut t5: R<2> = t3;
	if any(&t4) {
		let t6 = x0 + splat64(68u64);
		let t7 = lda_u32(t6, t4);
		let t8 = Z2;
		let t9 = cgt_r(t7, t8);
		t5 = bsl_r(t4, t9, t5);
	}
	let mut t10 = Z2;
	let t11 = live & t5;
	let t12 = live & !t5;
	{
		let t13 = x0 + splat64(72u64);
		let t14 = lda_u32(t13, t11);
		t10 = bsl_r(t11, t14, t10);
	}
	{
		let t15 = splat(4294967295u32);
		t10 = bsl_r(t12, t15, t10);
	}
	res = t10;
	return res;
}

/// `part_of`.
pub(super) unsafe fn i4d4aebb0ba173ccf(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>) -> R<4> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 48);
	let t3 = t2 + splat64(4u64);
	x3 = lda_u32(t3, live);
	let t4 = splat(4294967295u32);
	let t5 = ceq_r(x3, t4);
	let mut t6 = Z4;
	let t7 = live & t5;
	let t8 = live & !t5;
	{
		let t9 = splat64(0i64 as u64);
		t6 = bsl_w(t7, t9, t6);
	}
	if any(&t8) {
		let t10 = iota(x1i);
		let t11 = ix_on(t8, t10);
		let t12 = ld_u64(x1b as *const u8, t11, 64);
		let t13 = ix_on(t8, t10);
		let t14 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t13, 64);
		let t15 = splat(4u32);
		let t16 = t15 * x2;
		let t17 = t14 + t16;
		let t18: R<2> = lo(t17);
		let t19 = t12 + cat_w(t18, Z2);
		let t20 = lda_u32(t19, t8);
		let t21 = i11ada322d8ad9d5c(l, lid0, t8, x0b, x0i, t20, x3);
		t6 = bsl_w(t8, t21, t6);
	}
	res = t6;
	return res;
}

/// `probe_col`.
#[inline]
pub(super) unsafe fn i4d6c91b83dbac2f6(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = ((x0.wrapping_add(112usize) as *const u64).read_unaligned().wrapping_shr((4u32.wrapping_mul(x1) as u64) as u32) as u32) & 15u32;
	return res;
}

/// `text_ascii`.
pub(super) unsafe fn i4d6d972c4caa7c28(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = i27dadecff22edf84(l, lid0, live, x1.wrapping_add(x3), x2);
	x5 = x1;
	't0: loop {
		if !(x5 < x4) { break; }
		if (((((x0.wrapping_add(((x5) as u64) as usize) as *const u8).read_unaligned()) as u32)) >= (128u32)) {
			res = 4294967295u32;
			return res;
		}
		let t1 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `ic_data`.
#[inline]
pub(super) unsafe fn i4d701c88fb99c125(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	let t0 = ie0ed307f4b175115(l, lid0, live, x0, 48u32, 8u32);
	res = x0.wrapping_add((t0 as u64) as usize);
	return res;
}

/// `text_unicode`.
pub(super) unsafe fn i4d76665deb731139(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: &mut R<2>) -> R<2> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 7];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
	let t0 = splat(a0);
	let t1 = clt_r(x2, t0);
	let t2 = live & t1;
	let mut t3: R<2> = t1;
	if any(&t2) {
		let t4 = ix_on(t2, x2);
		let t5 = ld_u8(a1 as *const u8, t4, 1);
		let t6 = splat(123i32 as u32);
		let t7 = ceq_r(t5, t6);
		t3 = bsl_r(t2, t7, t3);
	}
	let t8 = live & t3;
	if any(&t8) {
		let t9 = splat(1u32);
		let t10 = x2 + t9;
		x3 = bsl_r(t8, t10, x3);
		x4 = bsl_r(t8, x3, x4);
		let mut t11 = t8;
		loop {
			let t12 = bits(&t11);
			if t12.count_ones() <= 2 {
				let mut t13 = t12;
				while t13 != 0 {
					let j = t13.trailing_zeros() as usize;
					t13 &= t13 - 1;
					let t14 = words2(x4);
					let mut x4_j: u32 = t14[j];
					loop {
						let mut t15: bool = x4_j < a0;
						if t15 {
							t15 = ((a1.wrapping_add((x4_j as u64) as usize) as *const u8).read_unaligned() as i32) != 125i32;
						}
						if !t15 { break; }
						let t16 = x4_j;
						x4_j = x4_j.wrapping_add(1u32);
					}
					let mut t17 = words2(x4);
					t17[j] = x4_j as u32;
					x4 = regs2(t17);
				}
				break;
			}
			let t18 = clt_r(x4, t0);
			let t19 = t11 & t18;
			let mut t20: R<2> = t18;
			if any(&t19) {
				let t21 = ix_on(t19, x4);
				let t22 = ld_u8(a1 as *const u8, t21, 1);
				let t23 = splat(125i32 as u32);
				let t24 = cne_r(t22, t23);
				t20 = bsl_r(t19, t24, t20);
			}
			t11 = t11 & t20;
			if !any(&t11) { break; }
			let t25 = t11 & live;
			let t26 = x4;
			x4 = x4 - t25;
		}
		let t27 = clt_r(x4, t0);
		let mut t28 = Z2;
		let t29 = t8 & t27;
		let t30 = t8 & !t27;
		{
			let t31 = x4 + t9;
			t28 = bsl_r(t29, t31, t28);
		}
		{
			t28 = bsl_r(t30, x4, t28);
		}
		x5 = bsl_r(t8, t28, x5);
	}
	let t32 = live & !t3;
	if any(&t32) {
		x3 = bsl_r(t32, x2, x3);
		let t33: R<2>;
		let t34 = bits(&t32);
		if t34.count_ones() <= 2 {
			let t35 = words2(x2);
			let mut t36 = [0u32; 8];
			let mut t37 = t34;
			while t37 != 0 {
				let j = t37.trailing_zeros() as usize;
				t37 &= t37 - 1;
				let t38 = i4d6d972c4caa7c28(l, lid0, splat(u32::MAX), a1, t35[j], a0, 4u32);
				t36[j] = t38;
			}
			t33 = regs2(t36);
		} else {
			let t39 = splat64(a1 as usize as u64);
			t33 = ia06205cb649db67e(l, lid0, t32, t39, x2, t0, 4u32);
		}
		x5 = bsl_r(t32, t33, x5);
		x4 = bsl_r(t32, t33, x4);
		let t40 = splat(4294967295u32);
		let t41 = ceq_r(x4, t40);
		let t42 = t32 & t41;
		{
			res = bsl_r(t42, t40, res);
			live = live & !t42;
		}
	}
	if any(&live) {
		let t43: R<2>;
		let t44 = bits(&live);
		if t44.count_ones() <= 2 {
			let t45 = words2(x3);
			let t46 = words2(x4);
			let mut t47 = [0u32; 8];
			let mut t48 = t44;
			while t48 != 0 {
				let j = t48.trailing_zeros() as usize;
				t48 &= t48 - 1;
				let t49 = i9a2495a57453add1(l, lid0, splat(u32::MAX), a1, t45[j], t46[j]);
				t47[j] = t49;
			}
			t43 = regs2(t47);
		} else {
			let t50 = splat64(a1 as usize as u64);
			t43 = i9d202145cd399286(l, lid0, live, t50, x3, x4);
		}
		x6 = t43;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, x5, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		let t51 = splat(4294967295u32);
		let t52 = ceq_r(x6, t51);
		let t53 = live & t52;
		{
			res = bsl_r(t53, t51, res);
			live = live & !t53;
		}
		if any(&live) {
			let t54 = splat(55296u32);
			let t55 = cge_r(x6, t54);
			let t56 = splat(56320u32);
			let t57 = clt_r(x6, t56);
			let t58 = t55 & t57;
			let t59 = live & t58;
			let mut t60: R<2> = t58;
			if any(&t59) {
				let t61 = splat(1u32);
				let t62 = x5 + t61;
				let t63 = clt_r(t62, t0);
				t60 = bsl_r(t59, t63, t60);
			}
			let t64 = live & t60;
			let mut t65: R<2> = t60;
			if any(&t64) {
				let t66 = ix_on(t64, x5);
				let t67 = ld_u8(a1 as *const u8, t66, 1);
				let t68 = splat(92i32 as u32);
				let t69 = ceq_r(t67, t68);
				t65 = bsl_r(t64, t69, t65);
			}
			let t70 = live & t65;
			let mut t71: R<2> = t65;
			if any(&t70) {
				let t72 = splat(1u32);
				let t73 = x5 + t72;
				let t74 = ix_on(t70, t73);
				let t75 = ld_u8(a1 as *const u8, t74, 1);
				let t76 = splat(117i32 as u32);
				let t77 = ceq_r(t75, t76);
				t71 = bsl_r(t70, t77, t71);
			}
			let t78 = live & t71;
			if any(&t78) {
				let t79 = splat(2u32);
				let t80 = x5 + t79;
				let t81: R<2>;
				let t82 = bits(&t78);
				if t82.count_ones() <= 2 {
					let t83 = words2(t80);
					let mut t84 = [0u32; 8];
					let mut t85 = t82;
					while t85 != 0 {
						let j = t85.trailing_zeros() as usize;
						t85 &= t85 - 1;
						let t86 = i4d6d972c4caa7c28(l, lid0, splat(u32::MAX), a1, t83[j], a0, 4u32);
						t84[j] = t86;
					}
					t81 = regs2(t84);
				} else {
					let t87 = splat64(a1 as usize as u64);
					t81 = ia06205cb649db67e(l, lid0, t78, t87, t80, t0, 4u32);
				}
				x7 = t81;
				let t88 = ceq_r(x7, t51);
				let mut t89 = Z2;
				let t90 = t78 & t88;
				let t91 = t78 & !t88;
				{
					t89 = bsl_r(t90, t51, t89);
				}
				if any(&t91) {
					let t92 = x5 + t79;
					let t93: R<2>;
					let t94 = bits(&t91);
					if t94.count_ones() <= 2 {
						let t95 = words2(t92);
						let t96 = words2(x7);
						let mut t97 = [0u32; 8];
						let mut t98 = t94;
						while t98 != 0 {
							let j = t98.trailing_zeros() as usize;
							t98 &= t98 - 1;
							let t99 = i9a2495a57453add1(l, lid0, splat(u32::MAX), a1, t95[j], t96[j]);
							t97[j] = t99;
						}
						t93 = regs2(t97);
					} else {
						let t100 = splat64(a1 as usize as u64);
						t93 = i9d202145cd399286(l, lid0, t91, t100, t92, x7);
					}
					t89 = bsl_r(t91, t93, t89);
				}
				x8 = t89;
				let t101 = cge_r(x8, t56);
				let t102 = splat(57344u32);
				let t103 = clt_r(x8, t102);
				let t104 = t101 & t103;
				let t105 = t78 & t104;
				if any(&t105) {
					(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t105, x7, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
					let t106 = x6 - t54;
					let t107: R<2> = R(core::array::from_fn(|r| vshlq_u32(t106[r], vdupq_n_s32((10u32 & 31) as i32))));
					let t108 = splat(65536u32);
					let t109 = t108 + t107;
					let t110 = x8 - t56;
					let t111 = t109 + t110;
					res = bsl_r(t105, t111, res);
					live = live & !t105;
				}
			}
			if any(&live) {
				let t112: R<2>;
				let t113 = bits(&live);
				if t113.count_ones() <= 2 {
					let t114 = words2(x6);
					let mut t115 = [0u32; 8];
					let mut t116 = t113;
					while t116 != 0 {
						let j = t116.trailing_zeros() as usize;
						t116 &= t116 - 1;
						let t117 = i7a843731b7f7d17b(l, lid0, splat(u32::MAX), t114[j]);
						t115[j] = if t117 { u32::MAX } else { 0 };
					}
					t112 = regs2(t115);
				} else {
					t112 = i39de85c81bc55f60(l, lid0, live, x6);
				}
				let mut t118 = Z2;
				let t119 = live & t112;
				let t120 = live & !t112;
				{
					t118 = bsl_r(t119, x6, t118);
				}
				{
					t118 = bsl_r(t120, t51, t118);
				}
				res = bsl_r(live, t118, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `wave_head_size_inner`.
pub(super) unsafe fn i4d89276d51bbca87(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x19: *const u8 = core::ptr::null();
	let mut x20: u32 = 0;
	let [mut x15, mut x18] = [Z2; 2];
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
		x11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x13 = 0u32;
		x14 = 16u32;
		x15 = Z2;
		x16 = (arg2 as *const u32).read_unaligned();
		x17 = 0u32;
		let mut t11 = live;
		loop {
			let t12: R<2>;
			let t13 = bits(&t11);
			if t13.count_ones() <= 2 {
				let mut t14 = [0u32; 8];
				let mut t15 = t13;
				while t15 != 0 {
					let j = t15.trailing_zeros() as usize;
					t15 &= t15 - 1;
					let t16 = ib088d4c63183690b(l, lid0, splat(u32::MAX), x11);
					t14[j] = t16;
				}
				t12 = regs2(t14);
			} else {
				let t17 = ib088d4c63183690b(l, lid0, t11, x11);
				t12 = splat(t17);
			}
			let t18 = splat(x17);
			let t19 = clt_r(t18, t12);
			t11 = t11 & t19;
			if !any(&t11) { break; }
			let t20: R<2>;
			let t21 = bits(&t11);
			if t21.count_ones() <= 2 {
				let mut t22 = [0u32; 8];
				let mut t23 = t21;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x11, x17, 3u32);
					t22[j] = t24;
				}
				t20 = regs2(t22);
			} else {
				let t25 = i42df9b8a8d868343(l, lid0, t11, x11, x17, 3u32);
				t20 = splat(t25);
			}
			let t26 = ix_on(t11, t20);
			let t27 = ld_u32(x11 as *const u8, t26, 1);
			let t28: R<2> = R(core::array::from_fn(|r| vshlq_u32(t27[r], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))));
			let t29 = splat(6u32);
			let t30 = ceq_r(t28, t29);
			let t31 = t30 & t11;
			if any(&t31) {
				let t32: R<2>;
				let t33 = bits(&t11);
				if t33.count_ones() <= 2 {
					let mut t34 = [0u32; 8];
					let mut t35 = t33;
					while t35 != 0 {
						let j = t35.trailing_zeros() as usize;
						t35 &= t35 - 1;
						let t36 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x11, x17, 0u32);
						t34[j] = t36;
					}
					t32 = regs2(t34);
				} else {
					let t37 = i42df9b8a8d868343(l, lid0, t11, x11, x17, 0u32);
					t32 = splat(t37);
				}
				let t38 = ix_on(t11, t32);
				let t39 = ld_u32(x11 as *const u8, t38, 1);
				let t40: R<2>;
				let t41 = bits(&t11);
				if t41.count_ones() <= 2 {
					let t42 = words2(t39);
					let mut t43 = [0u32; 8];
					let mut t44 = t41;
					while t44 != 0 {
						let j = t44.trailing_zeros() as usize;
						t44 &= t44 - 1;
						let t45 = ice037572c33bfb1c(l, lid0, splat(u32::MAX), x12, t42[j], x16);
						t43[j] = t45;
					}
					t40 = regs2(t43);
				} else {
					let t46 = splat64(x12 as usize as u64);
					let t47 = splat(x16);
					t40 = ie16671381d69cfbf(l, lid0, t11, t46, t39, t47);
				}
				let t48: R<2>;
				let t49 = bits(&t11);
				if t49.count_ones() <= 2 {
					let t50 = words2(t40);
					let mut t51 = [0u32; 8];
					let mut t52 = t49;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), x12, t50[j]);
						t51[j] = t53;
					}
					t48 = regs2(t51);
				} else {
					let t54 = splat64(x12 as usize as u64);
					t48 = icbe997ebadc373c4(l, lid0, t11, t54, t40);
				}
				x18 = t48;
				let t55 = x13;
				x13 = x13.wrapping_add(1u32);
				let t56 = cgt_r(x18, x15);
				let t57 = t56 & t11;
				if any(&t57) {
					x15 = bsl_r(t11, x18, x15);
				}
			}
			let t58 = t11 & live;
			let t59 = x17;
			x17 = x17.wrapping_add(1u32);
		}
		loop {
			if !(x14 < 2u32.wrapping_mul(x13)) { break; }
			x14 = x14.wrapping_mul(2u32);
		}
		let t60 = splat(8u32);
		let t61 = t60 * x15;
		let t62 = splat(x14);
		let t63 = t61 * t62;
		let t64 = splat(384u32.wrapping_add(16u32.wrapping_mul(x14)));
		let t65 = t64 + t63;
		let t66 = cat_w(lo(t65), Z2);
		let t67 = ic39b5577d2f0ba3d(l, lid0, live, arg5, 4u32, t66);
		if !(t67) {
			return;
		}
		x19 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		(x19.wrapping_add(320usize) as *mut u32).write_unaligned(x14);
		let t68 = bits(&live);
		if t68 != 0 {
		    let j = 31 - t68.leading_zeros() as usize;
		    (x19.wrapping_add(324usize) as *mut u32).write_unaligned(words2(x15)[j]);
		}
		x20 = 0u32;
		loop {
			if !(x20 < 4u32.wrapping_mul(x14)) { break; }
			(x19.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(x20)) as u64) as usize) as *mut u32).write_unaligned(0u32);
			let t69 = x20;
			x20 = x20.wrapping_add(1u32);
		}
	}
}

/// `fx_rounds_own`.
pub(super) unsafe fn i4d9554465195c778(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i7c39eae2be8cedfd(l, lid0, live, x0, x1b, x1i, x2);
	let t0 = splat(4294967295u32);
	let t1 = cne_r(x3, t0);
	let t2 = live & t1;
	let mut t3: R<2> = t1;
	if any(&t2) {
		let t4 = iota(x1i);
		let t5 = ix_on(t2, t4);
		let t6 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t5, 56);
		let t7 = Z2;
		let t8 = cne_r(t6, t7);
		t3 = bsl_r(t2, t8, t3);
	}
	let t9 = live & t3;
	let mut t10: R<2> = t3;
	if any(&t9) {
		let t11 = iota(x1i);
		let t12 = ix_on(t9, t11);
		let t13 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t12, 56);
		let t14 = splat(8u32);
		let t15 = t13 * t14;
		let t16 = t15 + x3;
		let t17: R<2>;
		let t18 = bits(&t9);
		if t18.count_ones() <= 2 {
			let t19 = words4(x0);
			let t20 = words2(t16);
			let mut t21 = [0u32; 8];
			let mut t22 = t18;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = icc4d9245d95b658a(l, lid0, splat(u32::MAX), ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, t20[j]);
				t21[j] = if t23 { u32::MAX } else { 0 };
			}
			t17 = regs2(t21);
		} else {
			t17 = i8012ae76150c141c(l, lid0, t9, x0, t16);
		}
		t10 = bsl_r(t9, t17, t10);
	}
	let mut t24 = Z2;
	let t25 = live & t10;
	let t26 = live & !t10;
	{
		t24 = bsl_r(t25, x3, t24);
	}
	{
		t24 = bsl_r(t26, t0, t24);
	}
	res = t24;
	return res;
}

/// `wv_run_get`.
#[inline]
pub(super) unsafe fn i4da8f52c4bf75780(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: *const u8, x2: R<2>, x3: R<2>, x4: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = i601f1bf88c9e30ed(l, lid0, live, x0, x1, x2);
	let t1 = splat(268435455u32);
	let t2 = x3 & t1;
	res = i1c5ec8f209decd30(l, lid0, live, t0, t2, x4);
	return res;
}

/// `intern_place`.
pub(super) unsafe fn i4db7a8dd5bc3acdd(l: &Launch, lid0: u32, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32, x5: u32, x6: u32) {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x7: u32 = 0;
	let mut live = splat(u32::MAX);
	if ((x3) == (0u32)) {
		return;
	}
	x7 = x2;
	loop {
		if !(x7 < x2.wrapping_add(x3)) { break; }
		let t0 = ib161abb0e61ee47a(l, lid0, splat(u32::MAX), x0, 72u32, 8u32);
		let t1: u64 = (a0.wrapping_add((t0.wrapping_add(8u32.wrapping_mul(x7)) as u64) as usize) as *const u64).read_unaligned();
		ife88ce0fc75013cc(l, lid0, splat(u32::MAX), x0, x1.wrapping_add(x7), t1);
		let t2 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	i7dda15b2e283c783(l, lid0, splat(u32::MAX), x0, 56u32, x4.wrapping_add(x3));
	i7dda15b2e283c783(l, lid0, splat(u32::MAX), x0, 40u32, x5.wrapping_add(x6));
	i7dda15b2e283c783(l, lid0, splat(u32::MAX), x0, 32u32, x2.wrapping_add(x3));
}

/// `wv_down`.
#[inline]
pub(super) unsafe fn i4de9470dc72e4c0a(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	res = x0 != 6u32;
	return res;
}

/// `enc_region`.
pub(super) unsafe fn i4e0b5e16c8068612(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32, x5: u32, x6: u32, x7: u32) {
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x8 = ((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned() as u64) as usize) as *const u32).read_unaligned();
	x9 = (x0.wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(64u32).wrapping_add(x8.wrapping_mul(32u32));
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9 as u64) as usize) as *mut u32).write_unaligned(x1);
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(x2);
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned());
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(x3);
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(16u32) as u64) as usize) as *mut u32).write_unaligned(x4);
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(20u32) as u64) as usize) as *mut u32).write_unaligned(x5);
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(24u32) as u64) as usize) as *mut u32).write_unaligned(x6);
	((x0 as *const *const u8).read_unaligned().wrapping_add((x9.wrapping_add(28u32) as u64) as usize) as *mut u32).write_unaligned(x7);
	((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned() as u64) as usize) as *mut u32).write_unaligned(x8.wrapping_add(1u32));
	((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(((x0 as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(60usize) as *const u32).read_unaligned().wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned().wrapping_add(x2));
}

/// `rl`.
#[inline]
pub(super) unsafe fn i4e5e03d51a50f3d7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(x1).wrapping_add(x2))) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `text_next`.
pub(super) unsafe fn i4e80f12e2638dc1c(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: &mut R<2>, x2: &mut R<2>) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t1, 32);
	let t3 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t2);
	let t4 = live & t3;
	{
		let t5 = Z2;
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any(&live) {
		let t6 = ix_on(live, t0);
		let t7 = ld_u64(x0b as *const u8, t6, 32);
		let t8 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
		let t9 = splat(1u32);
		let t10 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t10, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
		let t11: R<2> = lo(t8);
		let t12 = t7 + cat_w(t11, Z2);
		x3 = lda_u8(t12, live);
		let t13 = ix_on(live, t0);
		let t14 = ld_u8(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 32);
		let t15: R<2> = R(core::array::from_fn(|r| vceqzq_u32(t14[r])));
		let t16 = splat(92u32);
		let t17 = cne_r(x3, t16);
		let t18 = t15 | t17;
		let t19 = live & t18;
		if any(&t19) {
			let t20 = splat(128u32);
			let t21 = clt_r(x3, t20);
			let mut t22 = Z2;
			let t23 = t19 & t21;
			let t24 = t19 & !t21;
			{
				t22 = bsl_r(t23, t9, t22);
			}
			{
				let t25 = splat(224u32);
				let t26 = clt_r(x3, t25);
				let mut t27 = Z2;
				let t28 = t24 & t26;
				let t29 = t24 & !t26;
				{
					let t30 = splat(2u32);
					t27 = bsl_r(t28, t30, t27);
				}
				{
					let t31 = splat(240u32);
					let t32 = clt_r(x3, t31);
					let mut t33 = Z2;
					let t34 = t29 & t32;
					let t35 = t29 & !t32;
					{
						let t36 = splat(3u32);
						t33 = bsl_r(t34, t36, t33);
					}
					{
						let t37 = splat(4u32);
						t33 = bsl_r(t35, t37, t33);
					}
					t27 = bsl_r(t29, t33, t27);
				}
				t22 = bsl_r(t24, t27, t22);
			}
			x4 = t22;
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t19, x3, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			x5 = 1u32;
			let mut t38 = t19;
			loop {
				let t39 = splat(x5);
				let t40 = clt_r(t39, x4);
				let t41 = t38 & t40;
				let mut t42: R<2> = t40;
				if any(&t41) {
					let t43 = ix_on(t41, t0);
					let t44 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t43, 32);
					let t45 = clt_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t44);
					t42 = bsl_r(t41, t45, t42);
				}
				t38 = t38 & t42;
				if !any(&t38) { break; }
				let t46 = ix_on(t38, t0);
				let t47 = ld_u64(x0b as *const u8, t46, 32);
				let t48 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
				let t49 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t38, t49, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t50: R<2> = lo(t48);
				let t51 = t47 + cat_w(t50, Z2);
				let t52 = lda_u8(t51, t38);
				let t53: R<2> = R(core::array::from_fn(|r| vshlq_u32(t52[r], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))));
				let t54 = (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] | t53;
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t38, t54, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
				let t55 = t38 & live;
				let t56 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = bsl_r(t19, x4, res);
			live = live & !t19;
		}
		if any(&live) {
			let t57 = ix_on(live, t0);
			let t58 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t57, 32);
			let t59 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t58);
			let t60 = live & t59;
			if any(&t60) {
				let t61 = iccbc0c3bac0a0114(l, lid0, t60, t16, &mut (*x2));
				res = bsl_r(t60, t61, res);
				live = live & !t60;
			}
			if any(&live) {
				let t62 = ix_on(live, t0);
				let t63 = ld_u64(x0b as *const u8, t62, 32);
				let t64 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
				let t65 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t9;
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t65, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
				let t66: R<2> = lo(t64);
				let t67 = t63 + cat_w(t66, Z2);
				x6 = lda_u8(t67, live);
				let t68 = R([vdupq_n_u32(6), vdupq_n_u32(6)]);
				let t69: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t68[r])));
				let t70: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t69[r])));
				let t71: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t70[r])));
				let t72: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t71[r])));
				let t73: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t72[r])));
				let t74: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t73[r])));
				let t75 = t74;
				't76: {
					let t77: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t75[r], Z))));
					if any(&t77) {
						let t78 = splat(34u32);
						let t79 = iccbc0c3bac0a0114(l, lid0, t77, t78, &mut (*x2));
						res = bsl_r(t77, t79, res);
						live = live & !t77;
					}
					let t80: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t75[r], vdupq_n_u32(1)))));
					if any(&t80) {
						let t81 = iccbc0c3bac0a0114(l, lid0, t80, t16, &mut (*x2));
						res = bsl_r(t80, t81, res);
						live = live & !t80;
					}
					let t82: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t75[r], vdupq_n_u32(2)))));
					if any(&t82) {
						let t83 = splat(10u32);
						let t84 = iccbc0c3bac0a0114(l, lid0, t82, t83, &mut (*x2));
						res = bsl_r(t82, t84, res);
						live = live & !t82;
					}
					let t85: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t75[r], vdupq_n_u32(3)))));
					if any(&t85) {
						let t86 = splat(9u32);
						let t87 = iccbc0c3bac0a0114(l, lid0, t85, t86, &mut (*x2));
						res = bsl_r(t85, t87, res);
						live = live & !t85;
					}
					let t88: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t75[r], vdupq_n_u32(4)))));
					if any(&t88) {
						let t89 = splat(13u32);
						let t90 = iccbc0c3bac0a0114(l, lid0, t88, t89, &mut (*x2));
						res = bsl_r(t88, t90, res);
						live = live & !t88;
					}
					let t91: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t75[r], vdupq_n_u32(5)))));
					if any(&t91) {
						let t92 = ibe77d7236265a11a(l, lid0, t91, x0b, x0i, &mut (*x1));
						x7 = bsl_r(t91, t92, x7);
						let t93 = splat(4294967295u32);
						let t94 = ceq_r(x7, t93);
						let mut t95 = Z2;
						let t96 = t91 & t94;
						let t97 = t91 & !t94;
						{
							t95 = bsl_r(t96, t93, t95);
						}
						if any(&t97) {
							let t98 = iccbc0c3bac0a0114(l, lid0, t97, x7, &mut (*x2));
							t95 = bsl_r(t97, t98, t95);
						}
						res = bsl_r(t91, t95, res);
						live = live & !t91;
					}
					let t99: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t75[r], vdupq_n_u32(6)))));
					if any(&t99) {
						let t100 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
						let t101 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] - t9;
						(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t99, t101, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
						let t102 = iccbc0c3bac0a0114(l, lid0, t99, t16, &mut (*x2));
						res = bsl_r(t99, t102, res);
						live = live & !t99;
					}
				}
			}
		}
	}
	res
}

/// `wv_head_col`.
pub(super) unsafe fn i4e83098e1f61c1eb(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<2>, x8: R<2>, x9: u32) -> R<4> {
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
	let t5 = i5ea6efd146c1e7fe(l, lid0, live, x1, t4);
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
		let t17 = i2b68f9dc0741a3a9(l, lid0, t7, t9.as_ptr() as *const u8, 0u32, t10);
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
		let t27 = i340d0c9cdf78bee2(l, lid0, live, arg0, x2, x10, x3, a0);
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
				let t50 = i0c51d6f7f200e446(l, lid0, splat(u32::MAX), x1, t49, ((t44[8 + j] as u64) << 32 | t44[j] as u64) as i64, x6, t45[j], t46[j]);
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
			t42 = iead073cef3f67566(l, lid0, live, x1, t56, t28, x6, x7, t35);
		}
		res = bsl_w(live, t42, res);
		live = live & !live;
	}
	res
}

/// `rr_sym_value`.
pub(super) unsafe fn i4e86f360fea9c0f6(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 34], x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i9fb51323be0dcd70(l, lid0, live, &mut (*x0), x1);
	let t1 = t0 + splat64(4u64);
	let t2 = (*x0)[2] + t1;
	res = lda_u32(t2, live);
	return res;
}

/// `part_at`.
pub(super) unsafe fn i4e95350f6e635b18(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> [[u8; 24]; 8] {
	let [mut x2_0, mut x2_4, mut x2_8, mut x2_12, mut x2_16, mut x2_20] = [Z2; 6];
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(56u64 as usize) as *const u8, t3, 64);
	let t5 = splat(4u32);
	let t6 = t5 * x1;
	let t7 = t4 + t6;
	let t8: R<2> = lo(t7);
	let t9 = t2 + cat_w(t8, Z2);
	x2_0 = lda_u32(t9, live);
	let t10 = ix_on(live, t0);
	let t11 = ld_u64(x0b as *const u8, t10, 64);
	let t12 = ix_on(live, t0);
	let t13 = ld_u32(x0b.wrapping_add(56u64 as usize) as *const u8, t12, 64);
	let t14 = splat(1u32);
	let t15 = x1 + t14;
	let t16 = t5 * t15;
	let t17 = t13 + t16;
	let t18: R<2> = lo(t17);
	let t19 = t11 + cat_w(t18, Z2);
	x2_4 = lda_u32(t19, live);
	let t20 = ix_on(live, t0);
	let t21 = ld_u64(x0b as *const u8, t20, 64);
	let t22 = ix_on(live, t0);
	let t23 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t22, 64);
	let t24 = t5 * x2_0;
	let t25 = t23 + t24;
	let t26: R<2> = lo(t25);
	let t27 = t21 + cat_w(t26, Z2);
	x2_8 = lda_u32(t27, live);
	let t28 = ix_on(live, t0);
	let t29 = ld_u64(x0b as *const u8, t28, 64);
	let t30 = ix_on(live, t0);
	let t31 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t30, 64);
	let t32 = t5 * x2_4;
	let t33 = t31 + t32;
	let t34: R<2> = lo(t33);
	let t35 = t29 + cat_w(t34, Z2);
	let t36 = lda_u32(t35, live);
	x2_12 = t36 - x2_8;
	let t37 = x2_4 - x2_0;
	x2_16 = t37 - x2_12;
	x2_20 = x2_0 - x2_8;
	let mut t38 = [[0u8; 24]; 8];
	let t39 = words2(x2_0);
	let t40 = words2(x2_4);
	let t41 = words2(x2_8);
	let t42 = words2(x2_12);
	let t43 = words2(x2_16);
	let t44 = words2(x2_20);
	for j in 0..8 { (t38[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t39[j]); (t38[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t40[j]); (t38[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t41[j]); (t38[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t42[j]); (t38[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t43[j]); (t38[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t44[j]); }
	for j in 0..8 { { res[j] = (((t38.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `i128_line`.
pub(super) unsafe fn i4e9a4694a0dd4863(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<4>) -> [[u8; 16]; 8] {
	let [mut x2, mut x3, mut x4_0, mut x4_8] = [Z4; 4];
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	if !any(&live) { return res; }
	let t0: R<2> = lo(x0);
	x2 = cat_w(t0, Z2) * x1;
	let t1 = cat_w(lo(x0), Z2);
	let t2 = i384f727807f98c14(l, lid0, live, t1, x1);
	let t3 = lt64s(x1, splat64(0i64 as u64));
	let mut t4 = Z4;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		let t7 = cat_w(lo(x0), Z2);
		t4 = bsl_w(t5, t7, t4);
	}
	{
		let t8 = splat64(0u64);
		t4 = bsl_w(t6, t8, t4);
	}
	x3 = t2 - t4;
	let t9 = shr64(x2, 16u64 as u32);
	let t10 = shl64(x3, 48u64 as u32);
	x4_0 = t9 | t10;
	x4_8 = sar64(x3, 16i64 as u32);
	let mut t11 = [[0u8; 16]; 8];
	let t12 = words4(x4_0);
	let t13 = words4(x4_8);
	for j in 0..8 { (t11[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t12[8 + j] as u64) << 32 | t12[j] as u64); (t11[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t13[8 + j] as u64) << 32 | t13[j] as u64) as i64); }
	for j in 0..8 { { res[j] = (((t11.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `clif_f16_start`.
#[inline]
pub(super) unsafe fn i4ec1fb4bc2bd3e9d(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 29], x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = icdbd63afadd22b3e(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = (92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	res = if09668606600aa7b(l, lid0, live, t0, *((*x1)[t1 / 8].as_mut_ptr().add((t1 % 8 / 4) * 2) as *mut R<2>));
	return res;
}

/// `ukl_stc_window`.
pub(super) unsafe fn i4eeba803173490f2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u64, mut x2: u64, x3: u32) {
	let mut x4: *const u8 = core::ptr::null();
	let mut x5: u32 = 0;
	let mut x6: u64 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x4 = (x0.wrapping_add(x1 as usize) as usize).wrapping_sub((((((x0 as usize as u64).wrapping_add(x1) & 7u64) as u32) as u64) as u64 as usize as *const u8) as usize) as *const u8;
	x5 = (((x0 as usize as u64).wrapping_add(x1) & 7u64) as u32).wrapping_mul(8u32);
	x6 = i344bf3fe82f86c8c(l, lid0, live, x3);
	x2 = x2 & x6;
	(x4 as *mut u64).write_unaligned(((x4 as *const u64).read_unaligned() & (!x6.wrapping_shl((x5 as u64) as u32))) | x2.wrapping_shl((x5 as u64) as u32));
	let mut t0: bool = x5 != 0u32;
	if t0 {
		t0 = x5.wrapping_add(x3) > 64u32;
	}
	if t0 {
		x7 = 64u32.wrapping_sub(x5);
		(x4.wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut u64).write_unaligned(((x4.wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const u64).read_unaligned() & (!x6.wrapping_shr((x7 as u64) as u32))) | x2.wrapping_shr((x7 as u64) as u32));
	}
}

/// `wv_counts`.
pub(super) unsafe fn i4f49256f8d20c8e1(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32) -> R<2> {
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x5 = i76649c5a99dbdd2d(l, lid0, live, x0, x1, x2, x3, x4);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x5, t0);
	let t2 = live & !t1;
	let mut t3: R<2> = t1;
	if any(&t2) {
		let t4: R<2>;
		let t5 = bits(&t2);
		if t5.count_ones() <= 2 {
			let mut t6 = [0u32; 8];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x2, x3, 0u32);
				t6[j] = t8;
			}
			t4 = regs2(t6);
		} else {
			let t9 = i42df9b8a8d868343(l, lid0, t2, x2, x3, 0u32);
			t4 = splat(t9);
		}
		let t10 = ix_on(t2, t4);
		let t11 = ld_u32(x2 as *const u8, t10, 1);
		let t12: R<2>;
		let t13 = bits(&t2);
		if t13.count_ones() <= 2 {
			let t14 = words2(t11);
			let mut t15 = [0u32; 8];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = ice037572c33bfb1c(l, lid0, splat(u32::MAX), x0, t14[j], x4);
				t15[j] = t17;
			}
			t12 = regs2(t15);
		} else {
			let t18 = splat64(x0 as usize as u64);
			let t19 = splat(x4);
			t12 = i72803df6c5acb82f(l, lid0, t2, t18, t11, t19);
		}
		let t20: R<2>;
		let t21 = bits(&t2);
		if t21.count_ones() <= 2 {
			let t22 = words2(t12);
			let mut t23 = [0u32; 8];
			let mut t24 = t21;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = i6e4935fbf878fea9(l, lid0, splat(u32::MAX), x0, t22[j]);
				t23[j] = if t25 { u32::MAX } else { 0 };
			}
			t20 = regs2(t23);
		} else {
			let t26 = splat64(x0 as usize as u64);
			t20 = ib20786128e90e4c4(l, lid0, t2, t26, t12);
		}
		let t27 = !t20;
		t3 = bsl_r(t2, t27, t3);
	}
	let t28 = live & t3;
	{
		res = bsl_r(t28, t0, res);
		live = live & !t28;
	}
	if any(&live) {
		let t29: R<2>;
		let t30 = bits(&live);
		if t30.count_ones() <= 2 {
			let t31 = words2(x5);
			let mut t32 = [0u32; 8];
			let mut t33 = t30;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				let t34 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x1, t31[j], 7u32);
				t32[j] = t34;
			}
			t29 = regs2(t32);
		} else {
			let t35 = splat64(x1 as usize as u64);
			t29 = iac98e9ce7091c25a(l, lid0, live, t35, x5, 7u32);
		}
		res = bsl_r(live, t29, res);
		live = live & !live;
	}
	res
}

/// `rec_a`.
#[inline]
pub(super) unsafe fn i4fb2673becf516c2(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
    let a0: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(88usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = a0.wrapping_add(x1.wrapping_mul(a1).wrapping_add(x2).wrapping_mul(6u32).wrapping_add(x3).wrapping_mul(64u32));
	return res;
}

/// `rel_get`.
#[inline]
pub(super) unsafe fn i4fb7f6b3b6655369(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = ibddd6bdb488dd3d3(l, lid0, live, x0, 0u32, x1, x2, 0u64);
	return res;
}

/// `parts_put`.
#[inline]
pub(super) unsafe fn i4ffaa5eee5fc2c74(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<4>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(8u32);
	let t1 = t0 * x1;
	let t2 = splat(336u32);
	let t3 = t2 + t1;
	let t4 = words2(t3);
	stj_u64(live, x2, |j| (x0 as *mut u8).add(t4[j] as usize * 1));
}

/// `clif_rows_at`.
pub(super) unsafe fn i5017dbf7737d8b03(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: u32) -> R<2> {
	let mut x6: u32 = 0;
	let [mut x4, mut x5, mut x7, mut x8, mut x9] = [Z2; 5];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z2;
	x4 = t0;
	x5 = t0;
	x6 = 0u32;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = splat(8u32);
	let t2 = x4 + t1;
	let t3 = ix_on(live, t2);
	x7 = ld_u32(x0 as *const u8, t3, 1);
	let t4 = splat64(x0 as usize as u64);
	let t5 = splat(x6);
	x8 = i20806e5a1a1214f9(l, lid0, live, t4, x4, t5);
	x9 = id08793eb1f8b5ee0(l, lid0, live, x0, x8, x7, x5);
	res = x9;
	return res;
}

/// `k0_total`.
pub(super) unsafe fn i504d712a2aafa43e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1 = t0 * x1;
	let t2 = splat(420u32);
	let t3 = t2 + t1;
	let t4: R<2> = lo(t3);
	let t5 = x0 + cat_w(t4, Z2);
	res = lda_u32(t5, live);
	return res;
}

/// `keys_of`.
pub(super) unsafe fn i506ec0c0a150216d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> [u8; 216] {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut x1 = [0u8; 216];
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x4: bool = false;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: bool = false;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut live = k;
	let mut res: [u8; 216] = [0u8; 216];
	if !any(&live) { return res; }
	((x1.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(0u32);
	x2 = i20fd5c7dce12d036(l, lid0, live, x0);
	x3 = (a0.wrapping_add(24usize) as *const u32).read_unaligned();
	x4 = 0i32 != 0;
	x5 = 0u32;
	't0: loop {
		if !(x5 < x3) { break; }
		't1: {
			let t2 = ic8b6703c8ebe9a0a(l, lid0, live, a0, x5);
			if ((t2) != (8u32)) {
				break 't1;
			}
			let t3: *const u8 = (x1.as_mut_ptr() as *const u8).wrapping_add(56usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(32u64) as usize);
			x6 = i0b6ba7e4077188ea(l, lid0, live, a0, x5, t3);
			x7 = x6 == x2;
			x8 = 0u32;
			loop {
				let mut t4: bool = x8 < x6;
				if t4 {
					t4 = x7;
				}
				if !t4 { break; }
				x7 = ((x1.as_mut_ptr() as *const u8).wrapping_add(56usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(32u64) as usize).wrapping_add((x8 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == x8;
				let t5 = x8;
				x8 = x8.wrapping_add(1u32);
			}
			let mut t6: bool = x4;
			if !t6 {
				t6 = x7;
			}
			x4 = t6;
			((x1.as_mut_ptr() as *const u8).wrapping_add(36usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(8u32);
			let t7 = ((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned();
			((x1.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned().wrapping_add(1u32));
			((x1.as_mut_ptr() as *const u8).wrapping_add(16usize).wrapping_add((t7 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x6);
		}
		let t8 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	let mut t9: bool = x2 <= 8u32;
	if t9 {
		t9 = !x4;
	}
	if t9 {
		x9 = 0u32;
		loop {
			if !(x9 < x2) { break; }
			((x1.as_mut_ptr() as *const u8).wrapping_add(56usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(32u64) as usize).wrapping_add((x9 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x9);
			let t10 = x9;
			x9 = x9.wrapping_add(1u32);
		}
		((x1.as_mut_ptr() as *const u8).wrapping_add(36usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(8u32);
		let t11 = ((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned();
		((x1.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned().wrapping_add(1u32));
		((x1.as_mut_ptr() as *const u8).wrapping_add(16usize).wrapping_add((t11 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x2);
	}
	((x1.as_mut_ptr() as *const u8).wrapping_add(4usize) as *mut u32).write_unaligned(((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned());
	x10 = 0u32;
	't12: loop {
		if !(x10 < x3) { break; }
		't13: {
			x11 = ic8b6703c8ebe9a0a(l, lid0, live, a0, x10);
			if ((((x11) & (1u32))) == (0u32)) {
				break 't13;
			}
			((x1.as_mut_ptr() as *const u8).wrapping_add(36usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x11);
			let t14: *const u8 = (x1.as_mut_ptr() as *const u8).wrapping_add(56usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(32u64) as usize);
			let t15 = i0b6ba7e4077188ea(l, lid0, live, a0, x10, t14);
			((x1.as_mut_ptr() as *const u8).wrapping_add(16usize).wrapping_add((((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned() as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t15);
			let t16 = ((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned();
			((x1.as_mut_ptr() as *const u8) as *mut u32).write_unaligned(((x1.as_mut_ptr() as *const u8) as *const u32).read_unaligned().wrapping_add(1u32));
		}
		let t17 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	((x1.as_mut_ptr() as *const u8).wrapping_add(12usize) as *mut u32).write_unaligned(0u32);
	x12 = 0u32;
	loop {
		if !(x12 < x3) { break; }
		let mut t18: bool = (a0.wrapping_add(12usize) as *const u32).read_unaligned() != 0u32;
		if t18 {
			let t19 = ic8b6703c8ebe9a0a(l, lid0, live, a0, x12);
			t18 = t19 == 32u32;
		}
		let t20: u32;
		if t18 {
			t20 = 1u32;
		} else {
			t20 = 0u32;
		}
		((x1.as_mut_ptr() as *const u8).wrapping_add(12usize) as *mut u32).write_unaligned(((x1.as_mut_ptr() as *const u8).wrapping_add(12usize) as *const u32).read_unaligned().wrapping_add(t20));
		let t21 = x12;
		x12 = x12.wrapping_add(1u32);
	}
	let t22: u32;
	if (((a0.wrapping_add(12usize) as *const u32).read_unaligned()) == (3u32)) {
		t22 = x2;
	} else {
		t22 = 0u32;
	}
	((x1.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut u32).write_unaligned(((x1.as_mut_ptr() as *const u8).wrapping_add(12usize) as *const u32).read_unaligned().wrapping_add(t22));
	res = ((x1.as_mut_ptr() as *const u8) as *const [u8; 216]).read_unaligned();
	return res;
}

/// `probe_built`.
pub(super) unsafe fn i509872dcbe6e1a0a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<4>, x3: R<2>, x4b: *const u8, x4i: u32) -> R<4> {
	let mut x7: u32 = 0;
	let mut x6 = Z2;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	let t1 = iota(x4i);
	let t2 = words2(t1);
	stj_u64(live, t0, |j| (x4b as *mut u8).add(t2[j] as usize * 48));
	let t3 = Z2;
	let t4 = ceq_r(x3, t3);
	let t5 = live & t4;
	if any(&t5) {
		let t6: R<4>;
		let t7 = bits(&t5);
		if t7.count_ones() <= 2 {
			let t8 = words2(x1);
			let t9 = words4(x2);
			let t10 = words2(x3);
			let mut t11 = [0u32; 16];
			let mut t12 = t7;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = if64aabf2e3ced2d4(l, lid0, splat(u32::MAX), x0, t8[j], (t9[8 + j] as u64) << 32 | t9[j] as u64, t10[j]);
				t11[j] = vgetq_lane_u32::<0>(t13[0]);
				t11[8 + j] = vgetq_lane_u32::<0>(t13[2]);
			}
			t6 = regs4(t11);
		} else {
			t6 = ide76b2cb4f51e029(l, lid0, t5, x0, x1, x2, x3);
		}
		res = bsl_w(t5, t6, res);
		live = live & !t5;
	}
	if any(&live) {
		x5 = t0;
		x6 = x1;
		let mut t14 = live;
		loop {
			let t15 = splat(4294967295u32);
			let t16 = cne_r(x6, t15);
			t14 = t14 & t16;
			if !any(&t14) { break; }
			let t17 = splat64(x0 as usize as u64);
			let t18 = ic82fd22c545d7b01(l, lid0, t14, t17, x6);
			let t19 = x5 + splat64(1u64);
			x5 = bsl_w(t14, t19, x5);
			let t20: R<2>;
			let t21 = bits(&t14);
			if t21.count_ones() <= 2 {
				let t22 = words4(x2);
				let t23 = words2(x3);
				let mut t24 = [0u32; 8];
				let mut t25 = t21;
				while t25 != 0 {
					let j = t25.trailing_zeros() as usize;
					t25 &= t25 - 1;
					let t26: *const u8 = ((t18.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
					let t27 = i6bab11052000fd37(l, lid0, splat(u32::MAX), t26, (t22[8 + j] as u64) << 32 | t22[j] as u64, t23[j]);
					t24[j] = if t27 { u32::MAX } else { 0 };
				}
				t20 = regs2(t24);
			} else {
				t20 = i70683742783917c3(l, lid0, t14, t18.as_ptr() as *const u8, 0u32, x2, x3);
			}
			let t28 = !t20;
			let t29 = t14 & t28;
			if any(&t29) {
				let t30 = ix_on(t29, t1);
				let t31 = ld_u64(x4b as *const u8, t30, 48);
				let t32 = iota(0u32);
				let t33 = ix_on(t29, t32);
				let t34 = ld_u32((t18.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t33, 80);
				let t35 = ix_on(t29, t32);
				let t36 = ld_u32((t18.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t35, 80);
				let t37 = t34 - t36;
				let t38: R<2> = lo(t37);
				let t39 = t31 + cat_w(t38, Z2);
				let t40 = words2(t1);
				stj_u64(t29, t39, |j| (x4b as *mut u8).add(t40[j] as usize * 48));
			}
			let t41 = iota(0u32);
			let t42 = ix_on(t14, t41);
			x6 = ld_u32((t18.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t42, 80);
			let t43 = t14 & live;
		}
		res = bsl_w(live, x5, res);
		live = live & !live;
	}
	res
}

/// `consolidate_places_items_inner`.
pub(super) unsafe fn i509e9d25d753dd0f(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i6e833c30df1d3e1e(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i6e833c30df1d3e1e(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ukl_max`.
#[inline]
pub(super) unsafe fn i510e486e7e244b00(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32) -> u32 {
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

/// `ch_view_arity`.
pub(super) unsafe fn i513bcf6c9d7ca284(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u32 {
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

/// `wv_terms_from`.
pub(super) unsafe fn i519535595313cd10(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) -> u32 {
	let mut x2: bool = false;
	let mut x3: bool = false;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x1.wrapping_add(364usize) as *const u32).read_unaligned() == 1u32;
	x3 = 1i32 != 0;
	x4 = 0u32;
	loop {
		if !(x4 < 8u32) { break; }
		let t0: u32;
		if x2 {
			t0 = (x1.wrapping_add((448u32.wrapping_add(4u32.wrapping_mul(x4)) as u64) as usize) as *const u32).read_unaligned();
		} else {
			t0 = 0u32;
		}
		if ((((x1.wrapping_add((((384u32).wrapping_add((8u32).wrapping_mul(x4))) as u64) as usize) as *const u32).read_unaligned()).wrapping_add(t0)) < ((x1.wrapping_add(((((384u32).wrapping_add((8u32).wrapping_mul(x4))).wrapping_add(4u32)) as u64) as usize) as *const u32).read_unaligned())) {
			x3 = 0i32 != 0;
		}
		let t1 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let mut t2: bool = (x1.wrapping_add(352usize) as *const u32).read_unaligned() == 1u32;
	if !t2 {
		t2 = x3;
	}
	let t3: u32;
	if t2 {
		t3 = (x0.wrapping_add(536usize) as *const u32).read_unaligned();
	} else {
		t3 = 0u32;
	}
	res = t3;
	return res;
}

/// `wv_rfits`.
pub(super) unsafe fn i519a032ee3feae1a(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<4>, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = iota(x0i);
		let t2 = ix_on(t0, t1);
		let t3 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 120);
		let t4: R<2>;
		let t5 = bits(&t0);
		if t5.count_ones() <= 2 {
			let t6 = words4(t3);
			let t7 = words2(x1);
			let mut t8 = [0u32; 8];
			let mut t9 = t5;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), ((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8, t7[j]);
				t8[j] = t10;
			}
			t4 = regs2(t8);
		} else {
			t4 = icbe997ebadc373c4(l, lid0, t0, t3, x1);
		}
		let t11 = splat(x4);
		let t12 = clt_r(t11, t4);
		t0 = t0 & t12;
		if !any(&t0) { break; }
		let t13: R<2>;
		let t14 = bits(&t0);
		if t14.count_ones() <= 2 {
			let t15 = words2(x1);
			let mut t16 = [0u32; 8];
			let mut t17 = t14;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i810d499c41928af9(l, lid0, splat(u32::MAX), t15[j], x4);
				t16[j] = t18;
			}
			t13 = regs2(t16);
		} else {
			let t19 = splat(x4);
			t13 = ia1359a0fdae0f49b(l, lid0, t0, x1, t19);
		}
		x5 = t13;
		let t20 = ix_on(t0, t1);
		let t21 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t20, 120);
		let t22: R<2> = lo(x5);
		let t23 = t21 + cat_w(t22, Z2);
		let t24 = lda_u32(t23, t0);
		let t25 = splat(3u32);
		let t26 = ceq_r(t24, t25);
		let t27 = t0 & t26;
		if any(&t27) {
			let t28: R<4>;
			let t29 = bits(&t27);
			if t29.count_ones() <= 2 {
				let t30 = words4(x2);
				let t31 = words2(x3);
				let mut t32 = [0u32; 16];
				let mut t33 = t29;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t30[8 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8, t31[j], x4);
					let t35: u64 = t34 as u64;
					t32[j] = t35 as u32;
					t32[8 + j] = (t35 >> 32) as u32;
				}
				t28 = regs4(t32);
			} else {
				let t36 = splat(x4);
				t28 = i1c5ec8f209decd30(l, lid0, t27, x2, x3, t36);
			}
			let t37 = ix_on(t27, t1);
			let t38 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t37, 120);
			let t39 = splat(4u32);
			let t40 = x5 + t39;
			let t41: R<2> = lo(t40);
			let t42 = t38 + cat_w(t41, Z2);
			let t43 = lda_u32(t42, t27);
			let t44: R<2> = R(core::array::from_fn(|r| vshlq_u32(t43[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
			let t45 = splat(255u32);
			let t46 = t44 & t45;
			let t47: R<4>;
			let t48 = bits(&t27);
			if t48.count_ones() <= 2 {
				let t49 = words4(x2);
				let t50 = words2(x3);
				let t51 = words2(t46);
				let mut t52 = [0u32; 16];
				let mut t53 = t48;
				while t53 != 0 {
					let j = t53.trailing_zeros() as usize;
					t53 &= t53 - 1;
					let t54 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t49[8 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, t50[j], t51[j]);
					let t55: u64 = t54 as u64;
					t52[j] = t55 as u32;
					t52[8 + j] = (t55 >> 32) as u32;
				}
				t47 = regs4(t52);
			} else {
				t47 = i1c5ec8f209decd30(l, lid0, t27, x2, x3, t46);
			}
			let t56 = ne64(t28, t47);
			let t57 = t27 & t56;
			{
				let t58 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t57, t58, res);
				live = live & !t57;
			}
		}
		let t59 = t0 & !t26;
		if any(&t59) {
			let t60 = ix_on(t59, t1);
			let t61 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t60, 120);
			let t62: R<2>;
			let t63 = bits(&t59);
			if t63.count_ones() <= 2 {
				let t64 = words4(t61);
				let t65 = words2(x5);
				let mut t66 = [0u32; 8];
				let mut t67 = t63;
				while t67 != 0 {
					let j = t67.trailing_zeros() as usize;
					t67 &= t67 - 1;
					let t68 = ib45829c242896b34(l, lid0, splat(u32::MAX), ((t64[8 + j] as u64) << 32 | t64[j] as u64) as usize as *const u8, t65[j]);
					t66[j] = if t68 { u32::MAX } else { 0 };
				}
				t62 = regs2(t66);
			} else {
				t62 = i6fc59f1b4ef46230(l, lid0, t59, t61, x5);
			}
			let t69 = t59 & t62;
			let mut t70: R<2> = t62;
			if any(&t69) {
				let t71: R<4>;
				let t72 = bits(&t69);
				if t72.count_ones() <= 2 {
					let t73 = words4(x2);
					let t74 = words2(x3);
					let mut t75 = [0u32; 16];
					let mut t76 = t72;
					while t76 != 0 {
						let j = t76.trailing_zeros() as usize;
						t76 &= t76 - 1;
						let t77 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t73[8 + j] as u64) << 32 | t73[j] as u64) as usize as *const u8, t74[j], x4);
						let t78: u64 = t77 as u64;
						t75[j] = t78 as u32;
						t75[8 + j] = (t78 >> 32) as u32;
					}
					t71 = regs4(t75);
				} else {
					let t79 = splat(x4);
					t71 = i1c5ec8f209decd30(l, lid0, t69, x2, x3, t79);
				}
				let t80 = ib1b6c33306a322c0(l, lid0, t69, x0b, x0i, x5);
				let t81 = ne64(t71, t80);
				t70 = bsl_r(t69, t81, t70);
			}
			let t82 = t59 & t70;
			{
				let t83 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t82, t83, res);
				live = live & !t82;
			}
		}
		let t84 = t0 & live;
		let t85 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t86 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t86, res);
		live = live & !live;
	}
	res
}


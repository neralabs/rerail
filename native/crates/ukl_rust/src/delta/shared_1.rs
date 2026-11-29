//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `phase_freeze`.
pub(super) unsafe fn i000aafac2e7ac601(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = i7e9ddf756fd72bc6(l, lid0, live, x1);
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	let t3 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t2, 40);
	let t4 = t3 + splat64(48u64);
	let t5 = lda_u8(t4, live);
	let t6 = ice2c6aa683adfae9(l, lid0, live, x0b, x0i);
	let t7 = iota(0u32);
	let t8 = ix_on(live, t7);
	let t9 = ld_u32((t6.as_ptr() as *const u8) as *const u8, t8, 184);
	i7a90c79964fffb49(l, lid0, live, x1, t0, t5, t9);
	let t10 = ib5943c7806a6750c(l, lid0, live, x1);
	let t11 = Z2;
	i7a90c79964fffb49(l, lid0, live, x1, t10, t11, t11);
	let t12 = i0cfbf23dbc87b2ca(l, lid0, live, x1);
	i7a90c79964fffb49(l, lid0, live, x1, t12, t11, t11);
}

/// `sk_vlen`.
pub(super) unsafe fn i005315b70f6ef787(l: &Launch, lid0: u32, k: R<2>, mut x0: R<4>) -> u32 {
	let mut x1: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = 1u32;
	loop {
		let t0 = ge64(x0, splat64(128u64));
		let t1 = t0 & live;
		if !any(&t1) { break; }
		let t2 = x1;
		x1 = x1.wrapping_add(1u32);
		x0 = shr64(x0, 7u64 as u32);
	}
	res = x1;
	return res;
}

/// `consolidate_sort_items_inner`.
pub(super) unsafe fn i015bab7e0804394c(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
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
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = ia64281cdbdba3f28(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t11 = idbf3fcce705fbf1c(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(7);
					let t13 = words2(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `ukl_sg_shuffle_xor_u64`.
pub(super) unsafe fn i019acc75ad7e3ec8(l: &Launch, lid0: u32, x0: R<4>, x1: u32) -> R<4> {
	let [mut x2, mut x3] = [Z2; 2];
	let mut live = splat(u32::MAX);
	let mut res = Z4;
	let t0: R<2> = lo(x0);
	x2 = i02ddb411f03190c7(l, lid0, t0, x1);
	let t1 = shr64(x0, 32u64 as u32);
	let t2: R<2> = lo(t1);
	x3 = i02ddb411f03190c7(l, lid0, t2, x1);
	let t3: R<2> = lo(x3);
	let t4 = shl64(cat_w(t3, Z2), 32u64 as u32);
	let t5: R<2> = lo(x2);
	res = t4 | cat_w(t5, Z2);
	return res;
}

/// `own_hash`.
pub(super) unsafe fn i01c4d03d7ee57a1c(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<4>, x4: R<2>) -> R<4> {
	let mut x6: u32 = 0;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x5 = splat64(2611923443488327891u64);
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x6);
		let t2 = clt_r(t1, x4);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = x3 + splat64((x6 as u64).wrapping_mul(4u64));
		let t4 = lda_u32(t3, t0);
		let t5 = i860d51f7b15f5bed(l, lid0, t0, x0, x1, x2, t4);
		let t6 = i06d6c318889a1118(l, lid0, t0, x0, 0u64, x5, t5);
		x5 = bsl_w(t0, t6, x5);
		let t7 = t0 & live;
		let t8 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `phase_ixhash`.
pub(super) unsafe fn i01e13a854b6b4d74(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<2>) {
	let mut x4 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t1, 200);
	let mut t3x = [0u32; 8];
	let mut t3y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t3x.as_mut_ptr().add(4 * r), x3[r]); vst1q_u32(t3y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..8 { t3x[j] = (t3x[j] as u32).checked_div(t3y[j] as u32).unwrap_or(0) as u32; }
	x4 = R([vld1q_u32(t3x.as_ptr().add(0)), vld1q_u32(t3x.as_ptr().add(4))]);
	let t4 = i3693d2357ac36d4b(l, lid0, live, x0, x2b, x2i, x4);
	let mut t5 = Z4;
	let t6 = live & t4;
	let t7 = live & !t4;
	{
		let t8 = splat64(0u64);
		t5 = bsl_w(t6, t8, t5);
	}
	if any(&t7) {
		let t9 = ix_on(t7, t0);
		let t10 = ld_u32(x2b.wrapping_add(184u64 as usize) as *const u8, t9, 200);
		let t11 = ix_on(t7, t0);
		let t12 = ld_u32(x2b.wrapping_add(188u64 as usize) as *const u8, t11, 200);
		let mut t13x = [0u32; 8];
		let mut t13y = [0u32; 8];
		for r in 0..2 { vst1q_u32(t13x.as_mut_ptr().add(4 * r), x3[r]); vst1q_u32(t13y.as_mut_ptr().add(4 * r), t12[r]); }
		for j in 0..8 { t13x[j] = (t13x[j] as u32).checked_rem(t13y[j] as u32).unwrap_or(0) as u32; }
		let t14: R<2> = R([vld1q_u32(t13x.as_ptr().add(0)), vld1q_u32(t13x.as_ptr().add(4))]);
		let t15: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
		let t16: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
		let t17 = cat_w(lo(t15), lo(t16));
		let t18 = splat64(x2b.wrapping_add(24u64 as usize) as usize as u64) + t17;
		let t19 = cat_w(lo(t18), hi(t18));
		let t20: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x4[r])));
		let t21: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x4[r])));
		let t22 = cat_w(t20, t21);
		let t23 = t19 + t22;
		let t24: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
		let t25: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
		let t26 = cat_w(lo(t24), lo(t25));
		let t27 = splat64(x2b.wrapping_add(4u64 as usize) as usize as u64) + t26;
		let t28 = cat_w(lo(t27), hi(t27));
		let t29: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x4[r])));
		let t30: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x4[r])));
		let t31 = cat_w(t29, t30);
		let t32 = t28 + t31;
		let t33 = lda_u32(t32, t7);
		let t34: R<4>;
		let t35 = bits(&t7);
		if t35.count_ones() <= 2 {
			let t36 = words4(x0);
			let t37 = words2(t10);
			let t38 = words2(t14);
			let t39 = words4(t23);
			let t40 = words2(t33);
			let mut t41 = [0u32; 16];
			let mut t42 = t35;
			while t42 != 0 {
				let j = t42.trailing_zeros() as usize;
				t42 &= t42 - 1;
				let t43 = splat64((((t36[8 + j] as u64) << 32 | t36[j] as u64) as usize as *const u8) as usize as u64);
				let t44 = splat(t37[j]);
				let t45 = splat(t38[j]);
				let t46 = splat64((t39[8 + j] as u64) << 32 | t39[j] as u64);
				let t47 = splat(t40[j]);
				let t48 = i01c4d03d7ee57a1c(l, lid0, splat(u32::MAX), t43, t44, t45, t46, t47);
				t41[j] = vgetq_lane_u32::<0>(t48[0]);
				t41[8 + j] = vgetq_lane_u32::<0>(t48[2]);
			}
			t34 = regs4(t41);
		} else {
			t34 = i01c4d03d7ee57a1c(l, lid0, t7, x0, t10, t14, t23, t33);
		}
		t5 = bsl_w(t7, t34, t5);
	}
	let t49 = iota(x1i);
	let t50 = ix_on(live, t49);
	let t51 = ld_u64(x1b as *const u8, t50, 40);
	let t52 = ix_on(live, t49);
	let t53 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t52, 40);
	let t54 = splat(8u32);
	let t55 = t54 * x3;
	let t56 = t53 + t55;
	let t57: R<2> = lo(t56);
	let t58 = t51 + cat_w(t57, Z2);
	sta_u64(t58, live, t5);
}

/// `phase_gone`.
pub(super) unsafe fn i01f0c41fb42b23bd(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<4>, x3: R<2>) {
	let [mut x4, mut x6, mut x5_0, mut x5_16, mut x5_20] = [Z2; 5];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x1b as *const u8, t3, 64);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x1b.wrapping_add(16u64 as usize) as *const u8, t5, 64);
	let t7 = ix_on(live, t0);
	let t8 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t7, 64);
	let t9 = splat(24u32);
	let t10 = i7b686d80dd133358(l, lid0, live, t4, t9, t6, t8);
	let t11 = splat(4u32);
	let t12 = t11 * x3;
	let t13 = t10 + t12;
	let t14: R<2> = lo(t13);
	let t15 = t2 + cat_w(t14, Z2);
	x4 = lda_u32(t15, live);
	let t16 = ix_on(live, t0);
	let t17 = ld_u64(x1b as *const u8, t16, 64);
	let t18 = ix_on(live, t0);
	let t19 = ld_u32(x1b.wrapping_add(24u64 as usize) as *const u8, t18, 64);
	let t20 = t11 * x4;
	let t21 = t19 + t20;
	let t22: R<2> = lo(t21);
	let t23 = t17 + cat_w(t22, Z2);
	let t24 = lda_u32(t23, live);
	let t25 = i4e95350f6e635b18(l, lid0, live, x1b, x1i, t24);
	let t26 = iota(0u32);
	let t27 = ix_on(live, t26);
	x5_0 = ld_u32((t25.as_ptr() as *const u8) as *const u8, t27, 24);
	let t28 = ix_on(live, t26);
	x5_16 = ld_u32((t25.as_ptr() as *const u8).wrapping_add(16) as *const u8, t28, 24);
	let t29 = ix_on(live, t26);
	x5_20 = ld_u32((t25.as_ptr() as *const u8).wrapping_add(20) as *const u8, t29, 24);
	x6 = x3 - x5_0;
	let t30 = cge_r(x6, x5_16);
	let t31 = live & t30;
	{
		live = live & !t31;
	}
	if any(&live) {
		let t32 = i0cfbf23dbc87b2ca(l, lid0, live, x2);
		let t33 = x5_20 + x6;
		let t34 = i218c989061feeee2(l, lid0, live, x0b, x0i, x1b, x1i, x5_0);
		i5367c6b9f8ed34ff(l, lid0, live, x2, t32, t33, 0u32, t34);
		let t35 = i0cfbf23dbc87b2ca(l, lid0, live, x2);
		let t36 = x5_20 + x6;
		let t37 = ix_on(live, t0);
		let t38 = ld_u64(x1b as *const u8, t37, 64);
		let t39 = ix_on(live, t0);
		let t40 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t39, 64);
		let t41 = t11 * x4;
		let t42 = t40 + t41;
		let t43: R<2> = lo(t42);
		let t44 = t38 + cat_w(t43, Z2);
		let t45 = lda_u32(t44, live);
		let t46 = cat_w(lo(t45), Z2);
		i5367c6b9f8ed34ff(l, lid0, live, x2, t35, t36, 1u32, t46);
	}
}

/// `clif_col_sealed`.
#[inline(never)]
pub(super) unsafe fn i02539fde27678a1d(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<4> {
	let mut x28: u64 = 0;
	let mut x32: u64 = 0;
	let mut x64: u64 = 0;
	let mut x65: u64 = 0;
	let mut x85: u64 = 0;
	let mut x89: u64 = 0;
	let mut x97: u64 = 0;
	let mut x98: u64 = 0;
	let mut x140: u64 = 0;
	let mut x144: u64 = 0;
	let mut x182: u64 = 0;
	let mut x186: u64 = 0;
	let mut x234: u64 = 0;
	let mut x238: u64 = 0;
	let [mut x4, mut x6, mut x27, mut x31, mut x33, mut x35, mut x40, mut x56, mut x63, mut x83, mut x84, mut x88, mut x90, mut x92, mut x100, mut x116, mut x137, mut x138, mut x143, mut x159, mut x180, mut x185, mut x188, mut x190, mut x237] = [Z2; 25];
	let [mut x3, mut x5, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x29, mut x30, mut x34, mut x36, mut x37, mut x38, mut x39, mut x41, mut x42, mut x43, mut x44, mut x45, mut x46, mut x47, mut x48, mut x49, mut x50, mut x51, mut x52, mut x53, mut x54, mut x55, mut x57, mut x58, mut x59, mut x60, mut x61, mut x62, mut x66, mut x67, mut x68, mut x69, mut x70, mut x71, mut x72, mut x73, mut x74, mut x75, mut x76, mut x77, mut x78, mut x79, mut x80, mut x81, mut x82, mut x86, mut x87, mut x91, mut x93, mut x94, mut x95, mut x96, mut x99, mut x101, mut x102, mut x103, mut x104, mut x105, mut x106, mut x107, mut x108, mut x109, mut x110, mut x111, mut x112, mut x113, mut x114, mut x115, mut x117, mut x118, mut x119, mut x120, mut x121, mut x122, mut x123, mut x124, mut x125, mut x126, mut x127, mut x128, mut x129, mut x130, mut x131, mut x132, mut x133, mut x134, mut x135, mut x136, mut x139, mut x141, mut x142, mut x145, mut x146, mut x147, mut x148, mut x149, mut x150, mut x151, mut x152, mut x153, mut x154, mut x155, mut x156, mut x157, mut x158, mut x160, mut x161, mut x162, mut x163, mut x164, mut x165, mut x166, mut x167, mut x168, mut x169, mut x170, mut x171, mut x172, mut x173, mut x174, mut x175, mut x176, mut x177, mut x178, mut x179, mut x181, mut x183, mut x184, mut x187, mut x189, mut x191, mut x192, mut x193, mut x194, mut x195, mut x196, mut x197, mut x198, mut x199, mut x200, mut x201, mut x202, mut x203, mut x204, mut x205, mut x206, mut x207, mut x208, mut x209, mut x210, mut x211, mut x212, mut x213, mut x214, mut x215, mut x216, mut x217, mut x218, mut x219, mut x220, mut x221, mut x222, mut x223, mut x224, mut x225, mut x226, mut x227, mut x228, mut x229, mut x230, mut x231, mut x232, mut x233, mut x235, mut x236, mut x239, mut x240, mut x241, mut x242, mut x243, mut x244, mut x245, mut x246, mut x247, mut x248, mut x249, mut x250, mut x251, mut x252, mut x253, mut x254, mut x255, mut x256, mut x257, mut x258] = [Z4; 217];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	x3 = t0;
	let t1 = Z2;
	x4 = t1;
	x5 = t0;
	x6 = t1;
	x7 = t0;
	x8 = t0;
	x9 = t0;
	x10 = t0;
	x11 = t0;
	x12 = t0;
	x13 = t0;
	x14 = t0;
	x15 = t0;
	x16 = t0;
	x17 = t0;
	x18 = t0;
	x19 = t0;
	x20 = t0;
	x21 = t0;
	x22 = t0;
	x23 = t0;
	x24 = t0;
	x25 = t0;
	x26 = t0;
	x3 = x1;
	x4 = x2;
	x5 = cat_w(lo(x4), Z2);
	let t2 = x0 + x3;
	x6 = lda_u32(t2, live);
	let t3 = x3 + splat64(4u64);
	let t4 = x0 + t3;
	x27 = lda_u32(t4, live);
	x7 = cat_w(lo(x27), Z2);
	let t5 = x3 + splat64(24u64);
	let t6 = x0 + t5;
	x8 = lda_u64(t6, live);
	x28 = 1u64;
	let t7: R<2> = lo(x7);
	let t8 = splat(63u32);
	let t9 = t7 & t8;
	let t10: R<2> = lo(t9);
	x29 = shlv64(splat64(x28), t10);
	x30 = x29 + splat64(18446744073709551615u64);
	let t11 = ge64(x7, splat64(64u64));
	x31 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t11[r])));
	x32 = 18446744073709551615u64;
	let t12 = splat(0i32 as u32);
	let t13 = cne_r(x31, t12);
	let mut t14 = Z4;
	let t15 = live & t13;
	let t16 = live & !t13;
	{
		let t17 = splat64(x32);
		t14 = bsl_w(t15, t17, t14);
	}
	{
		t14 = bsl_w(t16, x30, t14);
	}
	x9 = t14;
	let t18 = ceq_r(x6, t1);
	x33 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t18[r])));
	let t19 = cne_r(x33, t12);
	let t20 = t19 & live;
	if any(&t20) {
		x34 = x8;
		x10 = x34;
	} else {
		let t21 = x3 + splat64(48u64);
		let t22 = x0 + t21;
		x35 = lda_u32(t22, live);
		x36 = sx64(x35);
		x37 = x3 + splat64(48u64);
		x38 = x37 & splat64(18446744073709551608u64);
		x39 = x36 * splat64(8u64);
		x11 = x38 + x39;
		let t23 = splat(1u32);
		let t24 = ceq_r(x6, t23);
		x40 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t24[r])));
		let t25 = cne_r(x40, t12);
		let t26 = t25 & live;
		if any(&t26) {
			x41 = x5 * x7;
			x42 = shr64(x41, 6u64 as u32);
			let t27 = lo(x41) & t8;
			x43 = cat_w(lo(t27), Z2);
			x44 = shl64(x42, 3u64 as u32);
			x45 = x11 + x44;
			let t28 = x0 + x45;
			x46 = lda_u64(t28, live);
			let t29 = x45 + splat64(8u64);
			let t30 = x0 + t29;
			x47 = lda_u64(t30, live);
			let t31: R<2> = lo(x43);
			let t32 = t31 & t8;
			let t33: R<2> = lo(t32);
			x48 = shrv64(x46, t33);
			x49 = shl64(x47, 1u64 as u32);
			x50 = splat64(63u64) - x43;
			let t34: R<2> = lo(x50);
			let t35 = t34 & t8;
			let t36: R<2> = lo(t35);
			x51 = shlv64(x49, t36);
			x52 = x48 | x51;
			x53 = x52 & x9;
			x54 = x8 + x53;
			x55 = x54;
			x12 = x55;
		} else {
			let t37 = splat(3u32);
			let t38 = ceq_r(x6, t37);
			x56 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t38[r])));
			let t39 = cne_r(x56, t12);
			let t40 = t39 & live;
			if any(&t40) {
				let t41 = x3 + splat64(32u64);
				let t42 = x0 + t41;
				x57 = lda_u64(t42, live);
				let t43 = x3 + splat64(40u64);
				let t44 = x0 + t43;
				x14 = lda_u64(t44, live);
				x58 = sar64(x57, 16i64 as u32);
				let t45 = splat(65535u32);
				let t46 = lo(x57) & t45;
				x59 = cat_w(lo(t46), Z2);
				x60 = x5 * x58;
				x61 = x5 * x59;
				x62 = shr64(x61, 16u64 as u32);
				x15 = x60 + x62;
				let t47 = eq64(x7, splat64(0u64));
				x63 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t47[r])));
				x16 = x5 * x7;
				let t48 = cne_r(x63, t12);
				let t49 = t48 & live;
				if any(&t49) {
					x64 = 0u64;
					x65 = x64;
					x17 = splat64(x65);
				} else {
					x66 = shr64(x16, 6u64 as u32);
					let t50 = lo(x16) & t8;
					x67 = cat_w(lo(t50), Z2);
					x68 = shl64(x66, 3u64 as u32);
					x69 = x11 + x68;
					let t51 = x0 + x69;
					x70 = lda_u64(t51, live);
					let t52 = x69 + splat64(8u64);
					let t53 = x0 + t52;
					x71 = lda_u64(t53, live);
					let t54: R<2> = lo(x67);
					let t55 = t54 & t8;
					let t56: R<2> = lo(t55);
					x72 = shrv64(x70, t56);
					x73 = shl64(x71, 1u64 as u32);
					x74 = splat64(63u64) - x67;
					let t57: R<2> = lo(x74);
					let t58 = t57 & t8;
					let t59: R<2> = lo(t58);
					x75 = shlv64(x73, t59);
					x76 = x72 | x75;
					x77 = x76 & x9;
					x78 = x77;
					x17 = x78;
				}
				x79 = x8 + x15;
				x80 = x79 + x14;
				x81 = x80 + x17;
				x82 = x81;
				x13 = x82;
			} else {
				let t60 = splat(2u32);
				let t61 = ceq_r(x6, t60);
				x83 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t61[r])));
				let t62 = cne_r(x83, t12);
				let t63 = t62 & live;
				if any(&t63) {
					let t64 = x3 + splat64(12u64);
					let t65 = x0 + t64;
					x84 = lda_u32(t65, live);
					x19 = cat_w(lo(x84), Z2);
					x85 = 1u64;
					let t66: R<2> = lo(x19);
					let t67 = t66 & t8;
					let t68: R<2> = lo(t67);
					x86 = shlv64(splat64(x85), t68);
					x87 = x86 + splat64(18446744073709551615u64);
					let t69 = ge64(x19, splat64(64u64));
					x88 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t69[r])));
					x89 = 18446744073709551615u64;
					let t70 = cne_r(x88, t12);
					let mut t71 = Z4;
					let t72 = live & t70;
					let t73 = live & !t70;
					{
						let t74 = splat64(x89);
						t71 = bsl_w(t72, t74, t71);
					}
					{
						t71 = bsl_w(t73, x87, t71);
					}
					x20 = t71;
					let t75 = x3 + splat64(16u64);
					let t76 = x0 + t75;
					x90 = lda_u32(t76, live);
					x91 = cat_w(lo(x90), Z2);
					let t77 = x3 + splat64(56u64);
					let t78 = x0 + t77;
					x92 = lda_u32(t78, live);
					x93 = sx64(x92);
					x94 = x3 + splat64(56u64);
					x95 = x94 & splat64(18446744073709551608u64);
					x96 = x93 * splat64(8u64);
					x21 = x95 + x96;
					x97 = 0u64;
					x98 = x97;
					x99 = x91;
					x22 = splat64(x98);
					x23 = x99;
					't79: loop {
						if !(1i32 != 0) { break; }
						't80: {
							x25 = x23 - x22;
							let t81 = lt64(splat64(1u64), x25);
							x100 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t81[r])));
							let t82 = cne_r(x100, t12);
							let t83 = t82 & live;
							if any(&t83) {
								x101 = shr64(x25, 1u64 as u32);
								x102 = x22 + x101;
								x103 = x102 * x19;
								x104 = shr64(x103, 6u64 as u32);
								let t84 = lo(x103) & t8;
								x105 = cat_w(lo(t84), Z2);
								x106 = shl64(x104, 3u64 as u32);
								x107 = x21 + x106;
								let t85 = x0 + x107;
								x108 = lda_u64(t85, live);
								let t86 = x107 + splat64(8u64);
								let t87 = x0 + t86;
								x109 = lda_u64(t87, live);
								let t88: R<2> = lo(x105);
								let t89 = t88 & t8;
								let t90: R<2> = lo(t89);
								x110 = shrv64(x108, t90);
								x111 = shl64(x109, 1u64 as u32);
								x112 = splat64(63u64) - x105;
								let t91: R<2> = lo(x112);
								let t92 = t91 & t8;
								let t93: R<2> = lo(t92);
								x113 = shlv64(x111, t93);
								x114 = x110 | x113;
								x115 = x114 & x20;
								let t94 = ge64(x5, x115);
								x116 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t94[r])));
								let t95 = cne_r(x116, t12);
								let mut t96 = Z4;
								let t97 = live & t95;
								let t98 = live & !t95;
								{
									t96 = bsl_w(t97, x102, t96);
								}
								{
									t96 = bsl_w(t98, x22, t96);
								}
								x117 = t96;
								let t99 = cne_r(x116, t12);
								let mut t100 = Z4;
								let t101 = live & t99;
								let t102 = live & !t99;
								{
									t100 = bsl_w(t101, x23, t100);
								}
								{
									t100 = bsl_w(t102, x102, t100);
								}
								x118 = t100;
								x119 = x117;
								x120 = x118;
								x22 = x119;
								x23 = x120;
								break 't80;
							} else {
								x121 = x22;
								x24 = x121;
								break 't79;
							}
						}
					}
					x122 = x24 * x7;
					x123 = shr64(x122, 6u64 as u32);
					let t103 = lo(x122) & t8;
					x124 = cat_w(lo(t103), Z2);
					x125 = shl64(x123, 3u64 as u32);
					x126 = x11 + x125;
					let t104 = x0 + x126;
					x127 = lda_u64(t104, live);
					let t105 = x126 + splat64(8u64);
					let t106 = x0 + t105;
					x128 = lda_u64(t106, live);
					let t107: R<2> = lo(x124);
					let t108 = t107 & t8;
					let t109: R<2> = lo(t108);
					x129 = shrv64(x127, t109);
					x130 = shl64(x128, 1u64 as u32);
					x131 = splat64(63u64) - x124;
					let t110: R<2> = lo(x131);
					let t111 = t110 & t8;
					let t112: R<2> = lo(t111);
					x132 = shlv64(x130, t112);
					x133 = x129 | x132;
					x134 = x133 & x9;
					x135 = x8 + x134;
					x136 = x135;
					x18 = x136;
				} else {
					let t113 = splat(5u32);
					let t114 = ceq_r(x6, t113);
					x137 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t114[r])));
					let t115 = cne_r(x137, t12);
					let t116 = t115 & live;
					if any(&t116) {
						let t117 = x3 + splat64(12u64);
						let t118 = x0 + t117;
						x138 = lda_u32(t118, live);
						x139 = cat_w(lo(x138), Z2);
						x140 = 1u64;
						let t119: R<2> = lo(x139);
						let t120 = t119 & t8;
						let t121: R<2> = lo(t120);
						x141 = shlv64(splat64(x140), t121);
						x142 = x141 + splat64(18446744073709551615u64);
						let t122 = ge64(x139, splat64(64u64));
						x143 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t122[r])));
						x144 = 18446744073709551615u64;
						let t123 = cne_r(x143, t12);
						let mut t124 = Z4;
						let t125 = live & t123;
						let t126 = live & !t123;
						{
							let t127 = splat64(x144);
							t124 = bsl_w(t125, t127, t124);
						}
						{
							t124 = bsl_w(t126, x142, t124);
						}
						x145 = t124;
						x146 = x5 * x139;
						x147 = shr64(x146, 6u64 as u32);
						let t128 = lo(x146) & t8;
						x148 = cat_w(lo(t128), Z2);
						x149 = shl64(x147, 3u64 as u32);
						x150 = x11 + x149;
						let t129 = x0 + x150;
						x151 = lda_u64(t129, live);
						let t130 = x150 + splat64(8u64);
						let t131 = x0 + t130;
						x152 = lda_u64(t131, live);
						let t132: R<2> = lo(x148);
						let t133 = t132 & t8;
						let t134: R<2> = lo(t133);
						x153 = shrv64(x151, t134);
						x154 = shl64(x152, 1u64 as u32);
						x155 = splat64(63u64) - x148;
						let t135: R<2> = lo(x155);
						let t136 = t135 & t8;
						let t137: R<2> = lo(t136);
						x156 = shlv64(x154, t137);
						x157 = x153 | x156;
						x158 = x157 & x145;
						let t138 = x3 + splat64(56u64);
						let t139 = x0 + t138;
						x159 = lda_u32(t139, live);
						x160 = sx64(x159);
						x161 = x3 + splat64(56u64);
						x162 = x161 & splat64(18446744073709551608u64);
						x163 = x160 * splat64(8u64);
						x164 = x162 + x163;
						x165 = x158 * x7;
						x166 = shr64(x165, 6u64 as u32);
						let t140 = lo(x165) & t8;
						x167 = cat_w(lo(t140), Z2);
						x168 = shl64(x166, 3u64 as u32);
						x169 = x164 + x168;
						let t141 = x0 + x169;
						x170 = lda_u64(t141, live);
						let t142 = x169 + splat64(8u64);
						let t143 = x0 + t142;
						x171 = lda_u64(t143, live);
						let t144: R<2> = lo(x167);
						let t145 = t144 & t8;
						let t146: R<2> = lo(t145);
						x172 = shrv64(x170, t146);
						x173 = shl64(x171, 1u64 as u32);
						x174 = splat64(63u64) - x167;
						let t147: R<2> = lo(x174);
						let t148 = t147 & t8;
						let t149: R<2> = lo(t148);
						x175 = shlv64(x173, t149);
						x176 = x172 | x175;
						x177 = x176 & x9;
						x178 = x8 + x177;
						x179 = x178;
						x26 = x179;
					} else {
						let t150 = x3 + splat64(12u64);
						let t151 = x0 + t150;
						x180 = lda_u32(t151, live);
						x181 = cat_w(lo(x180), Z2);
						x182 = 1u64;
						let t152: R<2> = lo(x181);
						let t153 = t152 & t8;
						let t154: R<2> = lo(t153);
						x183 = shlv64(splat64(x182), t154);
						x184 = x183 + splat64(18446744073709551615u64);
						let t155 = ge64(x181, splat64(64u64));
						x185 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t155[r])));
						x186 = 18446744073709551615u64;
						let t156 = cne_r(x185, t12);
						let mut t157 = Z4;
						let t158 = live & t156;
						let t159 = live & !t156;
						{
							let t160 = splat64(x186);
							t157 = bsl_w(t158, t160, t157);
						}
						{
							t157 = bsl_w(t159, x184, t157);
						}
						x187 = t157;
						let t161 = x3 + splat64(16u64);
						let t162 = x0 + t161;
						x188 = lda_u32(t162, live);
						x189 = cat_w(lo(x188), Z2);
						let t163 = x3 + splat64(56u64);
						let t164 = x0 + t163;
						x190 = lda_u32(t164, live);
						x191 = sx64(x190);
						x192 = x3 + splat64(56u64);
						x193 = x192 & splat64(18446744073709551608u64);
						x194 = x191 * splat64(8u64);
						x195 = x193 + x194;
						x196 = x189 * x7;
						x197 = x196 + splat64(63u64);
						x198 = shr64(x197, 6u64 as u32);
						x199 = x198 + splat64(1u64);
						x200 = shl64(x199, 6u64 as u32);
						x201 = shr64(x5, 7u64 as u32);
						x202 = x201 * x7;
						x203 = shr64(x202, 6u64 as u32);
						let t165 = lo(x202) & t8;
						x204 = cat_w(lo(t165), Z2);
						x205 = shl64(x203, 3u64 as u32);
						x206 = x195 + x205;
						let t166 = x0 + x206;
						x207 = lda_u64(t166, live);
						let t167 = x206 + splat64(8u64);
						let t168 = x0 + t167;
						x208 = lda_u64(t168, live);
						let t169: R<2> = lo(x204);
						let t170 = t169 & t8;
						let t171: R<2> = lo(t170);
						x209 = shrv64(x207, t171);
						x210 = shl64(x208, 1u64 as u32);
						x211 = splat64(63u64) - x204;
						let t172: R<2> = lo(x211);
						let t173 = t172 & t8;
						let t174: R<2> = lo(t173);
						x212 = shlv64(x210, t174);
						x213 = x209 | x212;
						x214 = x213 & x9;
						x215 = x201 * x181;
						x216 = x200 + x215;
						x217 = shr64(x216, 6u64 as u32);
						let t175 = lo(x216) & t8;
						x218 = cat_w(lo(t175), Z2);
						x219 = shl64(x217, 3u64 as u32);
						x220 = x195 + x219;
						let t176 = x0 + x220;
						x221 = lda_u64(t176, live);
						let t177 = x220 + splat64(8u64);
						let t178 = x0 + t177;
						x222 = lda_u64(t178, live);
						let t179: R<2> = lo(x218);
						let t180 = t179 & t8;
						let t181: R<2> = lo(t180);
						x223 = shrv64(x221, t181);
						x224 = shl64(x222, 1u64 as u32);
						x225 = splat64(63u64) - x218;
						let t182: R<2> = lo(x225);
						let t183 = t182 & t8;
						let t184: R<2> = lo(t183);
						x226 = shlv64(x224, t184);
						x227 = x223 | x226;
						x228 = x227 & x187;
						let t185 = splat(127u32);
						let t186 = lo(x228) & t185;
						x229 = cat_w(lo(t186), Z2);
						x230 = shr64(x228, 7u64 as u32);
						let t187 = lo(x5) & t185;
						x231 = cat_w(lo(t187), Z2);
						x232 = x231 * x229;
						x233 = x230 + x232;
						x234 = 1u64;
						let t188: R<2> = lo(x229);
						let t189 = t188 & t8;
						let t190: R<2> = lo(t189);
						x235 = shlv64(splat64(x234), t190);
						x236 = x235 + splat64(18446744073709551615u64);
						let t191 = ge64(x229, splat64(64u64));
						x237 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t191[r])));
						x238 = 18446744073709551615u64;
						let t192 = cne_r(x237, t12);
						let mut t193 = Z4;
						let t194 = live & t192;
						let t195 = live & !t192;
						{
							let t196 = splat64(x238);
							t193 = bsl_w(t194, t196, t193);
						}
						{
							t193 = bsl_w(t195, x236, t193);
						}
						x239 = t193;
						x240 = shr64(x233, 6u64 as u32);
						let t197 = lo(x233) & t8;
						x241 = cat_w(lo(t197), Z2);
						x242 = shl64(x240, 3u64 as u32);
						x243 = x11 + x242;
						let t198 = x0 + x243;
						x244 = lda_u64(t198, live);
						let t199 = x243 + splat64(8u64);
						let t200 = x0 + t199;
						x245 = lda_u64(t200, live);
						let t201: R<2> = lo(x241);
						let t202 = t201 & t8;
						let t203: R<2> = lo(t202);
						x246 = shrv64(x244, t203);
						x247 = shl64(x245, 1u64 as u32);
						x248 = splat64(63u64) - x241;
						let t204: R<2> = lo(x248);
						let t205 = t204 & t8;
						let t206: R<2> = lo(t205);
						x249 = shlv64(x247, t206);
						x250 = x246 | x249;
						x251 = x250 & x239;
						x252 = x8 + x214;
						x253 = x252 + x251;
						x254 = x253;
						x26 = x254;
					}
					x255 = x26;
					x18 = x255;
				}
				x256 = x18;
				x13 = x256;
			}
			x257 = x13;
			x12 = x257;
		}
		x258 = x12;
		x10 = x258;
	}
	res = x10;
	return res;
}

/// `merge_sketch_items_inner`.
pub(super) unsafe fn i025d534ce3922c60(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10: bool = false;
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
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t4: bool = (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
				if t4 {
					let t5 = ia64281cdbdba3f28(l, lid0, live, x9);
					t4 = !t5;
				}
				x10 = t4;
				if x10 {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let t6: u32;
				if x10 {
					let t7: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
					let t8: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
					let t9: *const u8 = arg4.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t10: *const u8 = arg5.wrapping_add((x7.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let t11 = i7e343eb2609bfc35(l, lid0, live, arg0, t7, t8, x3, t9, t10);
					let t12 = (bits(&live).trailing_zeros() as usize).min(7);
					let t13 = words2(t11);
					t6 = { let j = t12; t13[j] };
				} else {
					t6 = 0u32;
				}
				let t14 = splat(t6);
				i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t14);
				let t15 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `delta_sort_items`.
pub(super) unsafe fn i027129817c8647d9(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2> = lo(x1);
	let t1 = x0 + cat_w(t0, Z2);
	let t2 = lda_u32(t1, live);
	let t3 = clt_r(t2, x2);
	let mut t4 = Z2;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		t4 = bsl_r(t5, x2, t4);
	}
	{
		let t7 = Z2;
		t4 = bsl_r(t6, t7, t4);
	}
	res = t4;
	return res;
}

/// `ukl_sg_shuffle_xor`.
#[inline]
pub(super) unsafe fn i02ddb411f03190c7(l: &Launch, lid0: u32, x0: R<2>, x1: u32) -> R<2> {
	let mut live = splat(u32::MAX);
	let mut res = Z2;
	let t0 = words2(x0);
	let t1 = splat(x1 & 7u32);
	let t2 = words2(t1);
	let mut t3 = [0u32; 8];
	for j in 0..8 { let v: u32 = match Some((j ^ t2[j] as usize) & 7) { Some(s) if (255u32 >> s) & 1 != 0 => t0[s], Some(_) if !false => 0, _ => 0 }; t3[j] = v; }
	res = regs2(t3);
	return res;
}

/// `atom_hash`.
pub(super) unsafe fn i03388faa8848b682(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> R<4> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let mut x7: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let [mut x1, mut x2] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x1 = splat64(2611923443488327891u64);
	let t0 = splat64(0u64);
	x2 = t0;
	x3 = splat(a0);
	let t1 = Z2;
	x6 = t1;
	let mut t2 = live;
	loop {
		let t3 = i44c528bc40db4058(l, lid0, t2, x0, &mut x3, &mut x4);
		x5 = t3;
		let t4 = cne_r(t3, t1);
		let t5 = splat(4294967295u32);
		let t6 = cne_r(x5, t5);
		let t7 = t4 & t6;
		t2 = t2 & t7;
		if !any(&t2) { break; }
		x7 = 0u32;
		let mut t8 = t2;
		loop {
			let t9 = splat(x7);
			let t10 = clt_r(t9, x5);
			t8 = t8 & t10;
			if !any(&t8) { break; }
			let t11: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x7) & 31) as i32)))));
			let t12 = splat(255u32);
			let t13 = t11 & t12;
			let t14: R<2> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
			let t15 = splat(8u32);
			let t16 = t15 * t14;
			let t17: R<2> = lo(t13);
			let t18: R<2> = lo(t16);
			let t19 = shlv64(cat_w(t17, Z2), t18);
			let t20 = x2 | t19;
			x2 = bsl_w(t8, t20, x2);
			let t21: R<2> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
			let t22 = splat(7u32);
			let t23 = ceq_r(t21, t22);
			let t24 = t8 & t23;
			{
				let t25 = i0a4e63736ece0b4f(l, lid0, t24, x1, x2);
				x1 = bsl_w(t24, t25, x1);
				x2 = bsl_w(t24, t0, x2);
			}
			let t26 = t8 & live;
			let t27 = x7;
			x7 = x7.wrapping_add(1u32);
			let t28 = x6;
			x6 = x6 - t26;
		}
	}
	let t29: R<2> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
	let t30 = cne_r(t29, t1);
	let t31 = live & t30;
	{
		let t32 = i0a4e63736ece0b4f(l, lid0, t31, x1, x2);
		x1 = bsl_w(t31, t32, x1);
	}
	let t33 = cat_w(lo(x6), Z2);
	res = i0a4e63736ece0b4f(l, lid0, live, x1, t33);
	return res;
}

/// `clif_f16_columns`.
#[inline]
pub(super) unsafe fn i04a02a0bfd8b94c1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = 20u32.wrapping_add(4u32.wrapping_mul(x2));
	res = ifae9b95e5cbf8944(l, lid0, live, x0, &mut (*x1), t0);
	return res;
}

/// `order_fences_inner`.
pub(super) unsafe fn i04b9b446991bf469(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x7, mut x9] = [Z2; 2];
	let mut x11 = Z4;
	let mut live = splat(u32::MAX);
	x7 = Z2;
	let t0 = gid0 >> 3;
	x8 = i7b4ee6ed0a185912(l, lid0, arg5, x3, t0, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(8u32);
	let t2 = x7 * t1;
	let t3 = iota(gid0);
	x9 = t3 - t2;
	let t4 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = cge_r(x9, t4);
	let t6 = !t5;
	let mut t7: R<2> = t5;
	if any(&t6) {
		let t8 = ia64281cdbdba3f28(l, lid0, t6, arg5);
		let t9 = splat(if t8 { u32::MAX } else { 0 });
		t7 = bsl_r(t6, t9, t7);
	}
	{
		live = live & !t7;
	}
	if any(&live) {
		let t10 = i42e1195c32c9c696(l, lid0, live, arg0, arg1, arg2);
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x11 = ia3e80698c8502d14(l, lid0, live, t11, t12);
		let t13 = addrs_w(x11, live);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(104u64 as usize) as *const u8, t15, 128);
		let t17 = splat(4u32);
		let t18 = t17 * x9;
		let t19 = splat(64u32);
		let t20 = t18 * t19;
		let t21 = t16 + t20;
		let t22: R<2> = lo(t21);
		let t23 = x11 + cat_w(t22, Z2);
		let t24 = lda_u32(t23, live);
		let t25 = ix_on(live, t14);
		let t26 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(64u64 as usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u8, t25, 128);
		let t27 = id27c66168a80a98a(l, lid0, live, t10.as_ptr() as *const u8, 0u32, t24, t26);
		let t28 = ix_on(live, t14);
		let t29 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(108u64 as usize) as *const u8, t28, 128);
		let t30 = t1 * x9;
		let t31 = t29 + t30;
		let t32: R<2> = lo(t31);
		let t33 = x11 + cat_w(t32, Z2);
		sta_u64(t33, live, t27);
	}
}

/// `k0_text`.
#[inline]
pub(super) unsafe fn i0507a62c8f65f5b6(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = id872255d7cbe1861(l, lid0, live, x0b, x0i, x1);
	res = cat_w(lo(t0), Z2);
	return res;
}

/// `merge_place_items_n`.
pub(super) unsafe fn i0517150ac4f97e9d(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut x7: u32 = 0;
	let mut x6_36 = Z2;
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i8054ef426f3d5374(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i85bc70d2d1fc67db(l, lid0, live, t3, t4);
	let t6 = ie013b1464237841f(l, lid0, live, t5, x6_36);
	let t7 = splat64(arg0 as usize as u64);
	let t8 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i85bc70d2d1fc67db(l, lid0, live, t7, t8);
	let t9 = addrs_w(x8, live);
	let t10 = ie237a1a96c1a4737(l, lid0, live, t6.as_ptr() as *const u8, 0u32);
	let mut t11 = Z2;
	let t12 = live & t10;
	let t13 = live & !t10;
	{
		let t14 = Z2;
		t11 = bsl_r(t12, t14, t11);
	}
	if any(&t13) {
		let t15 = ix_on(t13, t1);
		let t16 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(12u64 as usize) as *const u8, t15, 64);
		t11 = bsl_r(t13, t16, t11);
	}
	res = t11;
	return res;
}

/// `same_cols`.
pub(super) unsafe fn i0532aadc00e7b513(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: u32, x2: R<2>, x3: R<4>, x4: R<2>, x5: u32) -> R<2> {
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	x6 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x6 < x5 { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = splat64(arg0 as usize as u64);
		let t3 = splat(x1);
		let t4 = splat(x6);
		let t5 = i9d21ad827c5e558c(l, lid0, t0, t2, t3, x2, t4);
		let t6 = splat(x6);
		let t7 = i1c5ec8f209decd30(l, lid0, t0, x3, x4, t6);
		let t8 = ne64(t5, t7);
		let t9 = t0 & t8;
		{
			let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t9, t10, res);
			live = live & !t9;
		}
		let t11 = t0 & live;
		let t12 = x6;
		x6 = x6.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t13 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t13, res);
		live = live & !live;
	}
	res
}

/// `phase_seal`.
pub(super) unsafe fn i057a99dfddc655c8(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<4>, x3: R<4>) {
	let [mut x4, mut x5, mut x6] = [Z2; 3];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 64);
	let t3 = t2 + splat64(8u64);
	x4 = lda_u32(t3, live);
	let t4 = Z2;
	x5 = t4;
	x6 = t4;
	let t5 = ceq_r(x4, t4);
	let t6 = live & t5;
	if any(&t6) {
		let t7 = i7e9ddf756fd72bc6(l, lid0, t6, x2);
		let t8 = if7097fcf22841b78(l, lid0, t6, x2, t7);
		x5 = bsl_r(t6, t8, x5);
		let t9 = i0cfbf23dbc87b2ca(l, lid0, t6, x2);
		let t10 = if7097fcf22841b78(l, lid0, t6, x2, t9);
		x6 = bsl_r(t6, t10, x6);
		let t11 = x2 + splat64(360u64);
		sta_u32(t11, t6, x5);
		let t12 = x2 + splat64(364u64);
		sta_u32(t12, t6, x6);
		let t13 = ib5943c7806a6750c(l, lid0, t6, x2);
		let t14 = if7097fcf22841b78(l, lid0, t6, x2, t13);
		let t15 = x2 + splat64(368u64);
		sta_u32(t15, t6, t14);
		let t16 = ix_on(t6, t0);
		let t17 = ld_u64(x1b as *const u8, t16, 64);
		let t18 = t17 + splat64(40u64);
		let t19 = lda_u64(t18, t6);
		let t20 = x2 + splat64(376u64);
		sta_u64(t20, t6, t19);
		let t21 = x2 + splat64(332u64);
		let t22 = splat(2u32);
		sta_u32(t21, t6, t22);
	}
	let t23 = eq64(x3, splat64(0u64));
	let t24 = live & t23;
	{
		live = live & !t24;
	}
	if any(&live) {
		let t25 = x3 + splat64(320u64);
		let t26 = splat64(48u64);
		sta_u64(t25, live, t26);
		let t27 = x3 + splat64(328u64);
		let t28 = cat_w(lo(x4), Z2);
		sta_u64(t27, live, t28);
		let t29 = i64061235876550ca(l, lid0, live, x1b, x1i);
		let t30 = x3 + splat64(336u64);
		let t31 = cat_w(lo(t29), Z2);
		sta_u64(t30, live, t31);
		let t32 = x3 + splat64(344u64);
		let t33 = cat_w(lo(x5), Z2);
		sta_u64(t32, live, t33);
		let t34 = x3 + splat64(352u64);
		let t35 = cat_w(lo(x6), Z2);
		sta_u64(t34, live, t35);
		let t36 = ceq_r(x4, t4);
		let mut t37 = Z4;
		let t38 = live & t36;
		let t39 = live & !t36;
		if any(&t38) {
			let t40 = iota(x0i);
			let t41 = ix_on(t38, t40);
			let t42 = ld_u64(x0b as *const u8, t41, 40);
			let t43 = ix_on(t38, t40);
			let t44 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t43, 40);
			let t45: R<2> = lo(x5);
			let t46: R<2> = lo(x6);
			let t47 = cat_w(t45, Z2) + cat_w(t46, Z2);
			let t48: R<4>;
			let t49 = bits(&t38);
			if t49.count_ones() <= 2 {
				let t50 = words4(t42);
				let t51 = words2(t44);
				let t52 = words4(t47);
				let mut t53 = [0u32; 16];
				let mut t54 = t49;
				while t54 != 0 {
					let j = t54.trailing_zeros() as usize;
					t54 &= t54 - 1;
					let t55 = splat64((((t50[8 + j] as u64) << 32 | t50[j] as u64) as usize as *const u8) as usize as u64);
					let t56 = splat(t51[j]);
					let t57 = splat64((t52[8 + j] as u64) << 32 | t52[j] as u64);
					let t58 = id4c08ac87ea6e14c(l, lid0, splat(u32::MAX), t55, t56, t57);
					t53[j] = vgetq_lane_u32::<0>(t58[0]);
					t53[8 + j] = vgetq_lane_u32::<0>(t58[2]);
				}
				t48 = regs4(t53);
			} else {
				t48 = id4c08ac87ea6e14c(l, lid0, t38, t42, t44, t47);
			}
			t37 = bsl_w(t38, t48, t37);
		}
		{
			let t59 = splat64(0u64);
			t37 = bsl_w(t39, t59, t37);
		}
		let t60 = x3 + splat64(360u64);
		sta_u64(t60, live, t37);
	}
}

/// `k_arity`.
pub(super) unsafe fn i0688f9e0db7e786f(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> R<2> {
	let mut x1 = [[0u8; 32]; 8];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = words2(live);
	for j in 0..8 { if t0[j] != 0 { core::ptr::write_bytes(((x1.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *mut u8, 0, 32); } }
	let t1 = splat(3u32);
	let t2 = iota(0u32);
	let t3 = words2(t2);
	stj_u32(live, t1, |j| ((x1.as_mut_ptr() as *const u8) as *mut u8).add(t3[j] as usize * 32));
	let t4 = splat(6u32);
	let t5 = words2(t2);
	stj_u32(live, t4, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t5[j] as usize * 32));
	let t6 = words2(t2);
	stj_u32(live, t4, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t6[j] as usize * 32));
	let t7 = words2(t2);
	stj_u32(live, t1, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u8).add(t7[j] as usize * 32));
	let t8 = words2(t2);
	stj_u32(live, t1, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t8[j] as usize * 32));
	let t9 = words2(t2);
	stj_u32(live, t1, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u8).add(t9[j] as usize * 32));
	let t10 = splat(2u32);
	let t11 = words2(t2);
	stj_u32(live, t10, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(24) as *mut u8).add(t11[j] as usize * 32));
	let t12 = words2(t2);
	stj_u32(live, t10, |j| ((x1.as_mut_ptr() as *const u8).wrapping_add(28) as *mut u8).add(t12[j] as usize * 32));
	let t13 = ix_on(live, t2);
	res = ld_u32((x1.as_mut_ptr() as *const u8).wrapping_add((x0 as u64).wrapping_mul(4u64) as usize) as *const u8, t13, 32);
	return res;
}

/// `intern_hash_inner`.
pub(super) unsafe fn i068fb1e2c6755406(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let [mut x7, mut x9, mut x13, mut x14] = [Z2; 4];
	let [mut x15, mut x16] = [Z4; 2];
	let mut live = splat(u32::MAX);
	let t0 = Z2;
	x7 = t0;
	let t1 = gid0 >> 3;
	x8 = i7b4ee6ed0a185912(l, lid0, arg5, x3, t1, &mut x7);
	if ((x8) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x8.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x8.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x8.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t2 = splat(8u32);
	let t3 = x7 * t2;
	let t4 = iota(gid0);
	x9 = t4 - t3;
	let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t6 = cge_r(x9, t5);
	let t7 = !t6;
	let mut t8: R<2> = t6;
	if any(&t7) {
		let t9 = ia64281cdbdba3f28(l, lid0, t7, arg5);
		let t10 = splat(if t9 { u32::MAX } else { 0 });
		t8 = bsl_r(t7, t10, t8);
	}
	{
		live = live & !t8;
	}
	if any(&live) {
		let t11 = if8296ff75c7aad60(l, lid0, live, arg0, arg1, arg2);
		let t12 = splat64(arg0 as usize as u64);
		let t13 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t14 = ia3e80698c8502d14(l, lid0, live, t12, t13);
		let t15 = if27bf974fa23f35c(l, lid0, live, t14);
		let t16 = iota(0u32);
		let t17: R<2> = R(core::array::from_fn(|r| vmulq_u32(t16[r], vdupq_n_u32(168))));
		let t18: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t16[r], vdupq_n_u32(168))));
		let t19 = cat_w(lo(t17), lo(t18));
		let t20 = splat64((t11.as_ptr() as *const u8) as usize as u64) + t19;
		let t21 = cat_w(lo(t20), hi(t20));
		let t22 = i81816b1d63076b1b(l, lid0, live, t21, x9);
		x13 = t0;
		x14 = t0;
		let t23 = ix_on(live, t16);
		let t24 = ld_u8((t22.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t23, 56);
		let t25 = tst_r(t24, t24);
		let t26 = live & t25;
		if any(&t26) {
			let t27 = i23ffb3a93369f9ca(l, lid0, t26, t22.as_ptr() as *const u8, 0u32);
			let t28 = iada36ea425845a54(l, lid0, t26, t15.as_ptr() as *const u8, 0u32, t22.as_ptr() as *const u8, 0u32, t27);
			x13 = bsl_r(t26, t28, x13);
			let t29 = splat(4294967295u32);
			let t30 = ceq_r(x13, t29);
			let t31 = t26 & t30;
			if any(&t31) {
				let t32 = ix_on(t31, t16);
				let t33 = ld_u8((t22.as_ptr() as *const u8).wrapping_add(49u64 as usize) as *const u8, t32, 56);
				let t34 = tst_r(t33, t33);
				let mut t35 = Z2;
				let t36 = t31 & t34;
				let t37 = t31 & !t34;
				{
					t35 = bsl_r(t36, t29, t35);
				}
				{
					let t38 = splat(4294967294u32);
					t35 = bsl_r(t37, t38, t35);
				}
				x13 = bsl_r(t31, t35, x13);
			}
		}
		let t39 = ix_on(live, t16);
		let t40 = ld_u8((t22.as_ptr() as *const u8).wrapping_add(50u64 as usize) as *const u8, t39, 56);
		let t41 = tst_r(t40, t40);
		let t42 = live & t41;
		if any(&t42) {
			let t43 = i23ffb3a93369f9ca(l, lid0, t42, (t22.as_ptr() as *const u8).wrapping_add(24u64 as usize), 0u32);
			let t44 = iada36ea425845a54(l, lid0, t42, t15.as_ptr() as *const u8, 0u32, (t22.as_ptr() as *const u8).wrapping_add(24u64 as usize), 0u32, t43);
			x14 = bsl_r(t42, t44, x14);
			let t45 = splat(4294967295u32);
			let t46 = ceq_r(x14, t45);
			let t47 = t42 & t46;
			{
				x14 = bsl_r(t47, t45, x14);
			}
		}
		let t48 = splat64(arg0 as usize as u64);
		let t49 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x15 = ia3e80698c8502d14(l, lid0, live, t48, t49);
		let t50 = addrs_w(x15, live);
		let t51: R<2> = R(core::array::from_fn(|r| vmulq_u32(t16[r], vdupq_n_u32(168))));
		let t52: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t16[r], vdupq_n_u32(168))));
		let t53 = cat_w(lo(t51), lo(t52));
		let t54 = splat64((t11.as_ptr() as *const u8) as usize as u64) + t53;
		let t55 = cat_w(lo(t54), hi(t54));
		x16 = i353a211a8494d5a8(l, lid0, live, t55, x9);
		let t56 = x15 + x16;
		sta_u32(t56, live, x13);
		let t57 = x16 + splat64(4u64);
		let t58 = x15 + t57;
		sta_u32(t58, live, x14);
	}
}

/// `kept_of`.
pub(super) unsafe fn i06b204fb6733769e(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: R<4>, x5: R<2>, x6: *const u8, x7: R<2>, x8: R<4>, x9: R<2>, x10: u32) -> R<2> {
    let a0: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x12, mut x13] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i29449ef87ecca910(l, lid0, live, arg0, a0, x2, x4);
	x12 = Z2;
	let t1 = iota(0u32);
	let t2: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(112))));
	let t3: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(112))));
	let t4 = cat_w(lo(t2), lo(t3));
	let t5 = splat64((t0.as_ptr() as *const u8) as usize as u64) + t4;
	let t6 = cat_w(lo(t5), hi(t5));
	x13 = i0e83d87207e7c1ea(l, lid0, live, t6);
	let mut t7 = live;
	loop {
		let t8 = splat(4294967295u32);
		let t9 = cne_r(x13, t8);
		t7 = t7 & t9;
		if !any(&t7) { break; }
		let mut t10 = Z2;
		let t11 = i33c94cd02b6a4acc(l, lid0, t7, arg0, x1, x13);
		let t12 = !t11;
		let t13 = t7 & t12;
		if any(&t13) {
			t10 = t10 | t13;
		}
		let t14: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t7[r], live[r]), t10[r])));
		if any(&t14) {
			if ((x6) != (((0u64) as u64 as usize as *const u8))) {
				x14 = 0u32;
				loop {
					if !(x14 < x3) { break; }
					let t15 = x7 + x12;
					let t16 = splat64(arg0 as usize as u64);
					let t17 = splat(a0);
					let t18 = splat(x14);
					let t19 = i0c5bef5d659de285(l, lid0, t14, t16, t17, x13, t18);
					let t20 = splat64(x6 as usize as u64);
					i38db9bbbc7b2a317(l, lid0, t14, t20, t15, x14, t19);
					let t21 = x14;
					x14 = x14.wrapping_add(1u32);
				}
				let t22 = x7 + x12;
				let t23 = splat64(x6 as usize as u64);
				ieb155301f9059575(l, lid0, t14, t23, t22, x5);
			}
			let t24 = ne64(x8, splat64(0u64));
			let t25 = splat(x10);
			let t26 = ceq_r(x5, t25);
			let t27 = t24 & t26;
			let t28 = t14 & t27;
			{
				let t29 = x9 + x12;
				i616b75bd3178b45a(l, lid0, t28, x8, t29, x4);
			}
			let t30 = x12;
			x12 = x12 - t14;
		}
		let t31 = t7 & live;
		let t32: R<2> = R(core::array::from_fn(|r| vmulq_u32(t1[r], vdupq_n_u32(112))));
		let t33: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t1[r], vdupq_n_u32(112))));
		let t34 = cat_w(lo(t32), lo(t33));
		let t35 = splat64((t0.as_ptr() as *const u8) as usize as u64) + t34;
		let t36 = cat_w(lo(t35), hi(t35));
		let t37 = i0e83d87207e7c1ea(l, lid0, t31, t36);
		x13 = bsl_r(t31, t37, x13);
	}
	res = x12;
	return res;
}

/// `clif_rel_key_mix`.
pub(super) unsafe fn i06d6c318889a1118(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u64, x2: R<4>, x3: R<4>) -> R<4> {
	let mut x4: u64 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x9, mut x10] = [Z4; 6];
	let mut live = k;
	let mut res = Z4;
	x4 = 0u64;
	let t0 = splat64(0u64);
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	x7 = x5 ^ x6;
	x8 = x7 * splat64(11400714819323198485u64);
	x9 = shr64(x8, 29u64 as u32);
	x10 = x8 ^ x9;
	res = x10;
	return res;
}

/// `ukl_tg_barrier`.
#[inline]
pub(super) unsafe fn i07563fa947a53de0(l: &Launch, lid0: u32, k: R<2>) {
	let mut live = k;
	if !any(&live) { return; }
}

/// `layer_kills`.
pub(super) unsafe fn i0779306d93dc6b0e(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z2; 6];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i0ff2a950785d143f(l, lid0, live, x0b, x0i, x1);
	let t0 = splat(4294967295u32);
	let t1 = ceq_r(x3, t0);
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		let t4 = iota(x0i);
		let t5 = ix_on(live, t4);
		let t6 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t5, 4160);
		let t7 = ied1a1717c6a5b3c8(l, lid0, live, t6);
		let t8 = ix_on(live, t4);
		let t9 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t8, 4160);
		let t10 = splat(5u32);
		let t11 = i10bbd5460fca6469(l, lid0, live, t9, x3, t10);
		let t12: R<2> = lo(t11);
		x4 = t7 + t12;
		let t13 = ix_on(live, t4);
		let t14 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t13, 4160);
		let t15 = splat(3u32);
		let t16 = i10bbd5460fca6469(l, lid0, live, t14, x3, t15);
		x5 = lo(t16);
		x6 = x4;
		x7 = x4 + x5;
		let mut t17 = live;
		loop {
			let t18 = clt_r(x6, x7);
			t17 = t17 & t18;
			if !any(&t17) { break; }
			let t19 = x6 + x7;
			x8 = R(core::array::from_fn(|r| vshlq_u32(t19[r], vdupq_n_s32(-1))));
			let t20 = ix_on(t17, t4);
			let t21 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t20, 4160);
			ieed7a9f8320a919b(l, lid0, t17, t21, 1u32);
			let t22 = ix_on(t17, t4);
			let t23 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t22, 4160);
			let t24 = splat(1u32);
			let t25 = i10bbd5460fca6469(l, lid0, t17, t23, x8, t24);
			let t26: R<2> = lo(t25);
			let t27 = clt_r(t26, x2);
			let t28 = t17 & t27;
			{
				let t29 = x8 + t24;
				x6 = bsl_r(t28, t29, x6);
			}
			let t30 = t17 & !t27;
			{
				x7 = bsl_r(t30, x8, x7);
			}
		}
		let t31 = x4 + x5;
		let t32 = clt_r(x6, t31);
		let t33 = live & t32;
		let mut t34: R<2> = t32;
		if any(&t33) {
			let t35 = ix_on(t33, t4);
			let t36 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t35, 4160);
			let t37 = splat(1u32);
			let t38 = i10bbd5460fca6469(l, lid0, t33, t36, x6, t37);
			let t39: R<2> = lo(t38);
			let t40 = ceq_r(t39, x2);
			t34 = bsl_r(t33, t40, t34);
		}
		res = bsl_r(live, t34, res);
		live = live & !live;
	}
	res
}

/// `ukl_sg_sum_native`.
#[inline]
pub(super) unsafe fn i07894f43a3499c32(l: &Launch, lid0: u32, k: R<2>, x0: R<2>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = bits(&live);
	let t1 = words2(x0);
	let mut t2: u32 = 0;
	for j in 0..8 { if (t0 >> j) & 1 != 0 { let (r, x) = (t2, t1[j] as u32); t2 = r.wrapping_add(x); } }
	res = t2 as u32;
	return res;
}

/// `ukl_tg_sum`.
pub(super) unsafe fn i095ce40603a4dd25(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: u32, x2: u32, arg8: *const u8) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x8 = Z2;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x4 = x1 & 7u32;
	x5 = x1 >> 3;
	x6 = x2.checked_div(8u32).unwrap_or(0);
	if ((x6) <= (1u32)) {
		res = i67b9bdc4ea8e86ce(l, lid0, live, x0);
		return res;
	}
	x7 = i67b9bdc4ea8e86ce(l, lid0, live, x0);
	let t0 = iota(x4);
	let t1 = Z2;
	let t2 = ceq_r(t0, t1);
	let t3 = live & t2;
	{
		if any(&t3) { (arg8.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x7); }
	}
	i07563fa947a53de0(l, lid0, live);
	x8 = t1;
	x9 = x4;
	let mut t4 = live;
	loop {
		let t5 = bits(&t4);
		if t5.count_ones() <= 2 {
			let mut t6 = t5;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = words2(x8);
				let mut x8_j: u32 = t7[j];
				let mut x9_j: u32 = x9.wrapping_add(j as u32);
				loop {
					if !(x9_j < x6) { break; }
					x8_j = x8_j.wrapping_add((arg8.wrapping_add((x9_j as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					x9_j = x9_j.wrapping_add(8u32);
				}
				let mut t8 = words2(x8);
				t8[j] = x8_j as u32;
				x8 = regs2(t8);
			}
			break;
		}
		let t9 = iota(x9);
		let t10 = splat(x6);
		let t11 = clt_r(t9, t10);
		t4 = t4 & t11;
		if !any(&t4) { break; }
		let mut t12: R<2>;
		if all(&t4) {
			let t13 = (arg8 as *const u32).add(x9 as usize);
			t12 = R([vld1q_u32(t13.add(0)), vld1q_u32(t13.add(4))]);
		} else {
			let t14 = ix_on(t4, t9);
			let t15 = arg8 as *const u32;
			let mut t16 = Z2;
			let t17 = words2(t14);
			t16 = ldj_u32(|j| t15.add(t17[j] as usize) as *const u8);
			t12 = t16;
		}
		let t18 = x8 + t12;
		x8 = bsl_r(t4, t18, x8);
		let t19 = t4 & live;
		x9 = x9.wrapping_add(8u32);
	}
	x10 = i67b9bdc4ea8e86ce(l, lid0, live, x8);
	i07563fa947a53de0(l, lid0, live);
	res = x10;
	return res;
}

/// `sk_count`.
pub(super) unsafe fn i09af2ee84df78b3d(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<4>) {
	let mut x3 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x3 = ice2ec0769c6f4f4a(l, lid0, live, x1);
	let t0 = x0 + splat64(336u64);
	let t1: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r])));
	let t2: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r])));
	let t3 = cat_w(t1, t2);
	let t4 = t0 + t3;
	let t5 = lda_u32(t4, live);
	let t6 = i9d70ab63abee4082(l, lid0, live, x1);
	let t7: R<2> = lo(x2);
	let t8 = t6 * t7;
	let t9 = t5 + t8;
	let t10 = x0 + splat64(336u64);
	let t11: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x3[r])));
	let t12: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x3[r])));
	let t13 = cat_w(t11, t12);
	let t14 = t10 + t13;
	sta_u32(t14, live, t9);
}

/// `atom_mix`.
#[inline]
pub(super) unsafe fn i0a4e63736ece0b4f(l: &Launch, lid0: u32, k: R<2>, mut x0: R<4>, x1: R<4>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = x0 ^ x1;
	x0 = t0 * splat64(11400714819323198485u64);
	let t1 = shr64(x0, 29u64 as u32);
	res = x0 ^ t1;
	return res;
}

/// `rr_sym_value`.
pub(super) unsafe fn i0ac4c53e50909020(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 200);
	let t3: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(200))));
	let t4: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(200))));
	let t5 = cat_w(lo(t3), lo(t4));
	let t6 = splat64(x0b as usize as u64) + t5;
	let t7 = cat_w(lo(t6), hi(t6));
	let t8 = i353a211a8494d5a8(l, lid0, live, t7, x1);
	let t9 = t8 + splat64(4u64);
	let t10 = t2 + t9;
	res = lda_u32(t10, live);
	return res;
}

/// `ord_of`.
pub(super) unsafe fn i0ae43ebfef2b5ed9(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8) -> [[u8; 128]; 8] {
	let mut x5 = [[0u8; 128]; 8];
	let mut x6: u32 = 0;
	let mut x3_0: u64 = 0;
	let mut x3_8: u32 = 0;
	let mut x3_12: u32 = 0;
	let mut x4 = Z4;
	let mut live = k;
	let mut res: [[u8; 128]; 8] = [[0u8; 128]; 8];
	if !any(&live) { return res; }
	x3_0 = (x2 as *const u64).read_unaligned();
	x3_8 = (x2.wrapping_add(8) as *const u32).read_unaligned();
	x3_12 = (x2.wrapping_add(12) as *const u32).read_unaligned();
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x4 = i85bc70d2d1fc67db(l, lid0, live, t0, t1);
	let t2 = addrs_w(x4, live);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i863d58e2cddbc513(l, lid0, live, t3, t4);
	let t6 = words2(live);
	for j in 0..8 { if t6[j] != 0 { core::ptr::copy(((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)), ((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(128)) as *mut u8, 64); } }
	let t7 = splat(x3_8);
	let t8 = iota(0u32);
	let t9 = words2(t8);
	stj_u32(live, t7, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(80u64 as usize) as *mut u8).add(t9[j] as usize * 128));
	x6 = 0u32;
	loop {
		if !(x6 < 4u32) { break; }
		let t10: u32;
		if ((x6) < (x3_8)) {
			t10 = (x3_0.wrapping_shr((16u32.wrapping_mul(x6) as u64) as u32) as u32) & 65535u32;
		} else {
			t10 = 0u32;
		}
		let t11 = splat(t10);
		let t12 = words2(t8);
		stj_u32(live, t11, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(64u64 as usize).wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *mut u8).add(t12[j] as usize * 128));
		let t13 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t14 = splat(x3_12);
	let t15 = words2(t8);
	stj_u32(live, t14, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(88u64 as usize) as *mut u8).add(t15[j] as usize * 128));
	let t16 = icce289fc699035b6(l, lid0, live, x4, x3_12, x5.as_mut_ptr() as *const u8, 0u32);
	let t17 = splat(4294967295u32);
	let t18 = cne_r(t16, t17);
	let t19: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t18[r])));
	let t20 = words2(t8);
	stj_u8(live, t19, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(120u64 as usize) as *mut u8).add(t20[j] as usize * 128));
	let t21 = ix_on(live, t8);
	let t22 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t21, 128);
	let t23 = ix_on(live, t8);
	let t24 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t23, 128);
	let t25 = t22 - t24;
	let t26 = words2(t8);
	stj_u32(live, t25, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(92u64 as usize) as *mut u8).add(t26[j] as usize * 128));
	let t27 = ix_on(live, t8);
	let t28 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(92u64 as usize) as *const u8, t27, 128);
	let t29 = splat(64u32);
	let t30 = t28 + t29;
	let t31 = splat(1u32);
	let t32 = t30 - t31;
	let t33: R<2> = R(core::array::from_fn(|r| vshlq_u32(t32[r], vdupq_n_s32(-6))));
	let t34 = words2(t8);
	stj_u32(live, t33, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t34[j] as usize * 128));
	let t35 = x4 + splat64(352u64);
	let t36: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(352u64 as u64 as usize));
	let t37 = ldj_u64(|j| (t36[j] as *const u8) as *const u8);
	let t38: R<2> = lo(t37);
	let t39 = splat(384u32);
	let t40 = t39 + t38;
	let t41 = words2(t8);
	stj_u32(live, t40, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *mut u8).add(t41[j] as usize * 128));
	let t42 = ix_on(live, t8);
	let t43 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(100u64 as usize) as *const u8, t42, 128);
	let t44 = splat(32u32);
	let t45 = t43 + t44;
	let t46 = words2(t8);
	stj_u32(live, t45, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *mut u8).add(t46[j] as usize * 128));
	let t47 = ix_on(live, t8);
	let t48 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(104u64 as usize) as *const u8, t47, 128);
	let t49 = ix_on(live, t8);
	let t50 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(92u64 as usize) as *const u8, t49, 128);
	let t51 = splat(4u32);
	let t52 = t51 * t50;
	let t53 = splat(7u32);
	let t54 = t52 + t53;
	let t55 = splat(!7u32);
	let t56 = t54 & t55;
	let t57 = t48 + t56;
	let t58 = words2(t8);
	stj_u32(live, t57, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(108u64 as usize) as *mut u8).add(t58[j] as usize * 128));
	let t59 = ix_on(live, t8);
	let t60 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(108u64 as usize) as *const u8, t59, 128);
	let t61 = ix_on(live, t8);
	let t62 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *const u8, t61, 128);
	let t63 = splat(8u32);
	let t64 = t63 * t62;
	let t65 = t60 + t64;
	let t66 = words2(t8);
	stj_u32(live, t65, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t66[j] as usize * 128));
	let t67 = ix_on(live, t8);
	let t68 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *const u8, t67, 128);
	let t69 = splat(16u32);
	let t70 = t68 + t69;
	let t71 = words2(t8);
	stj_u32(live, t70, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(116u64 as usize) as *mut u8).add(t71[j] as usize * 128));
	for j in 0..8 { { res[j] = (((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(128)) as *const [u8; 128]).read_unaligned(); } }
	return res;
}

/// `rr_lang_names`.
#[inline]
pub(super) unsafe fn i0b3293532b113252(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(332u64);
	res = lda_u32(t0, live);
	return res;
}

/// `ukl_tg_exclusive_max`.
pub(super) unsafe fn i0b37bc2e7fa0b135(l: &Launch, lid0: u32, x0: R<2>, x1: u32, x2: u32, arg8: *const u8) -> [[u8; 8]; 8] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15_4: u32 = 0;
	let [mut x7, mut x9, mut x10, mut x15_0] = [Z2; 4];
	let mut live = splat(u32::MAX);
	let mut res: [[u8; 8]; 8] = [[0u8; 8]; 8];
	x4 = x1 & 7u32;
	x5 = x1 >> 3;
	x6 = x2.checked_div(8u32).unwrap_or(0);
	x7 = x0;
	x8 = 1u32;
	loop {
		if !(x8 < 8u32) { break; }
		x9 = if6a0d53e184e9146(l, lid0, splat(u32::MAX), x7, x8);
		let t0 = cgt_r(x9, x7);
		let t1 = iota(x4);
		let t2 = splat(x8);
		let t3 = cge_r(t1, t2);
		let t4 = t3 & t0;
		{
			x7 = bsl_r(t4, x9, x7);
		}
		x8 = x8.wrapping_shl(1u32 as u32);
	}
	x10 = if6a0d53e184e9146(l, lid0, splat(u32::MAX), x7, 1u32);
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t5 = iota(x4);
		let t6 = Z2;
		let t7 = ceq_r(t5, t6);
		let t8 = live & t7;
		{
			x10 = bsl_r(t8, t6, x10);
		}
	}
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((7u32) as u64) < ((x4) as u64) || ((7u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t9 = iota(x4);
		let t10 = splat(7u32);
		let t11 = ceq_r(t9, t10);
		let t12 = live & t11;
		{
			let t13 = bits(&t12);
			if t13 != 0 {
			    let j = 31 - t13.leading_zeros() as usize;
			    (arg8.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(x7)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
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
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	let t16 = splat(x11);
	let t17 = cgt_r(t16, x10);
	let mut t18 = Z2;
	let t19 = !t17;
	{
		let t20 = splat(x11);
		t18 = bsl_r(t17, t20, t18);
	}
	{
		t18 = bsl_r(t19, x10, t18);
	}
	x15_0 = t18;
	x15_4 = x12;
	let mut t21 = [[0u8; 8]; 8];
	let t22 = words2(x15_0);
	for j in 0..8 { (t21[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t22[j]); (t21[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(x15_4); }
	for j in 0..8 { { res[j] = (((t21.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
	return res;
}

/// `shape_ix_key`.
pub(super) unsafe fn i0b5d542d32e8c481(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32, x2: R<4>) -> R<2> {
	let mut x3: u32 = 0;
	let mut x5: u32 = 0;
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = 64u32.wrapping_add(x1.wrapping_mul(16u32));
	let t0 = x0 + splat64(x3.wrapping_add(4u32) as u64);
	x4 = lda_u32(t0, live);
	x5 = 0u32;
	loop {
		let t1 = splat(x5);
		let t2 = clt_r(t1, x4);
		let t3 = t2 & live;
		if !any(&t3) { break; }
		let t4 = x0 + splat64(x3.wrapping_add(8u32).wrapping_add(x5) as u64);
		let t5 = lda_u8(t4, live);
		let t6 = x2 + splat64((x5 as u64).wrapping_mul(4u64));
		sta_u32(t6, live, t5);
		let t7 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `state_get`.
#[inline]
pub(super) unsafe fn i0c5bef5d659de285(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = i8cf3167f87344fbf(l, lid0, live, x0, x1, x2);
	let t1 = i4f33b62979af996e(l, lid0, live, x0, t0);
	res = ie9711a7bc2548ad6(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `layer_get`.
pub(super) unsafe fn i0caef8937fbe1bc5(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t1, 64);
	ieed7a9f8320a919b(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 64);
	res = i10bbd5460fca6469(l, lid0, live, t4, x1, x2);
	return res;
}

/// `gone_rel`.
#[inline]
pub(super) unsafe fn i0cfbf23dbc87b2ca(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(352u64);
	let t1 = lda_u64(t0, live);
	res = lo(t1);
	return res;
}

/// `ukl_clz64`.
#[inline]
pub(super) unsafe fn i0cfeab65699c236e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = R(core::array::from_fn(|r| vbslq_u32(vceqzq_u32(x0[r + 2]), vaddq_u32(vclzq_u32(x0[r]), vdupq_n_u32(32)), vclzq_u32(x0[r + 2]))));
	return res;
}

/// `state_get`.
#[inline]
pub(super) unsafe fn i0d04cc5cf512392b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = i4c5515736cf5a08c(l, lid0, live, x0, x1, x2);
	let t1 = i4f33b62979af996e(l, lid0, live, x0, t0);
	res = id9d844eb7b4a947c(l, lid0, live, t1.as_ptr() as *const u8, 0u32, x2, x3);
	return res;
}

/// `consolidate_open_inner`.
pub(super) unsafe fn i0d15b0d452aa547c(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x18: u32 = 0;
	let [mut x11, mut x13] = [Z2; 2];
	let mut x17 = Z4;
	let mut live = splat(u32::MAX);
	let t0 = Z2;
	x11 = t0;
	x12 = i7b4ee6ed0a185912(l, lid0, arg5, x3, x8, &mut x11);
	if ((x12) == (4294967295u32)) {
		return;
	}
	arg1 = arg1.wrapping_add(((x12.wrapping_mul(a0) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg2 = arg2.wrapping_add(((x12.wrapping_mul(a1) as u64) as u64 as usize as *const u8) as usize);
	arg4 = arg4.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	arg5 = arg5.wrapping_add(((x12.wrapping_mul((107u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as u64 as usize as *const u8) as usize);
	let t1 = splat(x8);
	x13 = t1 - x11;
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t2 = iota(x9);
		let t3 = ceq_r(t2, t0);
		let t4 = live & t3;
		{
			let t5 = splat((arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			let t6 = cge_r(x13, t5);
			let t7 = t4 & !t6;
			let mut t8: R<2> = t6;
			if any(&t7) {
				let t9 = ia64281cdbdba3f28(l, lid0, t7, arg5);
				let t10 = splat(if t9 { u32::MAX } else { 0 });
				t8 = bsl_r(t7, t10, t8);
			}
			let mut t11 = Z2;
			let t12 = t4 & t8;
			let t13 = t4 & !t8;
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
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t11)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t16 = i8054ef426f3d5374(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t17 = splat64(arg0 as usize as u64);
	let t18 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t17, t18);
	let t20 = iota(0u32);
	let t21 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t22 = ie013b1464237841f(l, lid0, splat(u32::MAX), t19, t21);
	let t23 = splat64(arg0 as usize as u64);
	let t24 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	i24c40516e951543a(l, lid0, t22.as_ptr() as *const u8, 0u32, x9, x10, arg8);
	let t26 = iota(x9);
	let t27 = cne_r(t26, t0);
	let t28 = !t27;
	let mut t29: R<2> = t27;
	if any(&t28) {
		let t30 = ie237a1a96c1a4737(l, lid0, t28, t22.as_ptr() as *const u8, 0u32);
		t29 = bsl_r(t28, t30, t29);
	}
	{
		live = live & !t29;
	}
	if any(&live) {
		let t31 = splat64(arg0 as usize as u64);
		let t32 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t33 = i85bc70d2d1fc67db(l, lid0, live, t31, t32);
		let t34 = ix_on(live, t20);
		let t35 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t34, 40);
		let t36 = i57cae44a7d4446b8(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t37 = ix_on(live, t20);
		let t38 = ld_u32((t36.as_ptr() as *const u8) as *const u8, t37, 184);
		let t39 = i85c279888c4e1613(l, lid0, live, t22.as_ptr() as *const u8, 0u32);
		let t40 = t38 * t39;
		let t41 = iabc79fb61febd41e(l, lid0, live, t33, t35, t40);
		i1968e94feeefa134(l, lid0, live, t16.as_ptr() as *const u8, 0u32, t22.as_ptr() as *const u8, 0u32, x17, t41.as_ptr() as *const u8, 0u32, 3u32, arg5);
		let t42 = ia64281cdbdba3f28(l, lid0, live, arg5);
		if !(t42) {
			let t43 = i64bbb9076a6f9d24(l, lid0, live, t16.as_ptr() as *const u8, 0u32, x17);
			i21dcbf5c5cd9afd0(l, lid0, live, x17, t43.as_ptr() as *const u8, 0u32, arg5);
		}
	}
}

/// `kill_place_pass`.
pub(super) unsafe fn i0da09f3ec0214b5b(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2: u32, x3: R<4>, x4: R<2>, x5: R<2>, x6: R<2>, x7: R<2>) {
	let [mut x8, mut x9] = [Z2; 2];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(x2);
	x8 = i7b686d80dd133358(l, lid0, live, x1, t0, x4, x5);
	let t1 = splat(x2);
	x9 = i7da03fe01ac64df7(l, lid0, live, x1, t1, x4, x5);
	let t2 = splat(4u32);
	let t3 = t2 * x7;
	let t4 = x8 + t3;
	let t5: R<2> = lo(t4);
	let t6 = x3 + cat_w(t5, Z2);
	let t7 = lda_u32(t6, live);
	let t8 = x1 + splat64(x2 as u64);
	let t9 = lda_u32(t8, live);
	let t10 = ie790b9add3f96f2a(l, lid0, live, x0b, x0i, x3, x8, x6, t9, x7);
	let t11 = t2 * t10;
	let t12 = x9 + t11;
	let t13: R<2> = lo(t12);
	let t14 = x3 + cat_w(t13, Z2);
	sta_u32(t14, live, t7);
}

/// `ukl_tg_reduce64`.
pub(super) unsafe fn i0dea0a9cf780e39b(l: &Launch, lid0: u32, x0: u32, mut x1: R<4>, x2: u32, x3: u32, arg8: *const u8) -> R<4> {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x9 = Z4;
	let mut live = splat(u32::MAX);
	let mut res = Z4;
	x5 = x2 & 7u32;
	x6 = x2 >> 3;
	x7 = x3.checked_div(8u32).unwrap_or(0);
	x8 = 1u32;
	loop {
		if !(x8 < 8u32) { break; }
		let t0 = i019acc75ad7e3ec8(l, lid0, x1, x8);
		x1 = i0e61047c43d6bf21(l, lid0, x0, x1, t0);
		x8 = x8.wrapping_shl(1u32 as u32);
	}
	if ((x7) <= (1u32)) {
		res = x1;
		return res;
	}
	if (((x5) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x5) as u64) || ((0u32) as u64) > ((x5) as u64 + 7))) {
	} else {
		let t1 = iota(x5);
		let t2 = Z2;
		let t3 = ceq_r(t1, t2);
		let t4 = live & t3;
		{
			let t5: R<2> = lo(x1);
			let t6 = bits(&t4);
			if t6 != 0 {
			    let j = 31 - t6.leading_zeros() as usize;
			    (arg8.wrapping_add((2u32.wrapping_mul(x6) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t5)[j]);
			}
			let t7 = shr64(x1, 32u64 as u32);
			let t8: R<2> = lo(t7);
			let t9 = bits(&t4);
			if t9 != 0 {
			    let j = 31 - t9.leading_zeros() as usize;
			    (arg8.wrapping_add((2u32.wrapping_mul(x6).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t8)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x9 = splat64(((arg8.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64));
	x10 = 1u32;
	loop {
		if !(x10 < x7) { break; }
		let t10: u64 = ((arg8.wrapping_add((2u32.wrapping_mul(x10).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((arg8.wrapping_add((2u32.wrapping_mul(x10) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64);
		let t11 = splat64(t10);
		x9 = id57c30c4e10b62dc(l, lid0, x0, x9, t11);
		let t12 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	res = x9;
	return res;
}

/// `layer_part_of`.
pub(super) unsafe fn i0e53b5faac52d80e(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t1, 64);
	let t3 = splat(4294967295u32);
	let t4 = ceq_r(t2, t3);
	let mut t5 = Z4;
	let t6 = live & t4;
	let t7 = live & !t4;
	{
		let t8 = splat64(0i64 as u64);
		t5 = bsl_w(t6, t8, t5);
	}
	if any(&t7) {
		let t9 = ix_on(t7, t0);
		let t10 = ld_u32(x0b.wrapping_add(48u64 as usize) as *const u8, t9, 64);
		let t11 = id9d844eb7b4a947c(l, lid0, t7, x0b, x0i, x1, t10);
		t5 = bsl_w(t7, t11, t5);
	}
	res = t5;
	return res;
}

/// `ukl_reduce64`.
pub(super) unsafe fn i0e61047c43d6bf21(l: &Launch, lid0: u32, x0: u32, x1: R<4>, x2: R<4>) -> R<4> {
	let mut x3 = Z2;
	let mut live = splat(u32::MAX);
	let mut res = Z4;
	if ((x0) == (0u32)) {
		res = x1 + x2;
		return res;
	}
	x3 = lt64s(x1, x2);
	let t0: R<4>;
	if ((x0) == (1u32)) {
		let mut t1 = Z4;
		let t2 = !x3;
		{
			t1 = bsl_w(x3, x1, t1);
		}
		{
			t1 = bsl_w(t2, x2, t1);
		}
		t0 = t1;
	} else {
		let mut t3 = Z4;
		let t4 = !x3;
		{
			t3 = bsl_w(x3, x2, t3);
		}
		{
			t3 = bsl_w(t4, x1, t3);
		}
		t0 = t3;
	}
	res = t0;
	return res;
}

/// `probe_next`.
pub(super) unsafe fn i0e83d87207e7c1ea(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<2> {
	let mut x1 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		let t1 = splat(if true { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let mut t2 = Z2;
		let mut t3 = t0;
		loop {
			let t4 = x0 + splat64(104u64);
			let t5 = lda_u32(t4, t3);
			let t6 = x0 + splat64(108u64);
			let t7 = lda_u32(t6, t3);
			let t8 = clt_r(t5, t7);
			t3 = t3 & t8;
			if !any(&t3) { break; }
			let mut t9 = Z2;
			let t10 = x0 + splat64(96u64);
			let t11 = lda_u32(t10, t3);
			let t12 = splat(1u32);
			let t13 = ceq_r(t11, t12);
			let mut t14 = Z2;
			let t15 = t3 & t13;
			let t16 = t3 & !t13;
			if any(&t15) {
				let t17 = x0 + splat64(8u64);
				let t18 = lda_u64(t17, t15);
				let t19 = x0 + splat64(100u64);
				let t20 = lda_u32(t19, t15);
				let t21 = x0 + splat64(104u64);
				let t22 = lda_u32(t21, t15);
				let t23: R<2>;
				let t24 = bits(&t15);
				if t24.count_ones() <= 2 {
					let t25 = words4(t18);
					let t26 = words2(t20);
					let t27 = words2(t22);
					let mut t28 = [0u32; 8];
					let mut t29 = t24;
					while t29 != 0 {
						let j = t29.trailing_zeros() as usize;
						t29 &= t29 - 1;
						let t30 = splat64((((t25[8 + j] as u64) << 32 | t25[j] as u64) as usize as *const u8) as usize as u64);
						let t31 = splat(t26[j]);
						let t32 = splat(t27[j]);
						let t33 = i404005bbc0bf0ff4(l, lid0, splat(u32::MAX), t30, 0u64, t31, t32);
						t28[j] = vgetq_lane_u32::<0>(t33[0]);
					}
					t23 = regs2(t28);
				} else {
					t23 = i404005bbc0bf0ff4(l, lid0, t15, t18, 0u64, t20, t22);
				}
				t14 = bsl_r(t15, t23, t14);
			}
			{
				let t34 = x0 + splat64(104u64);
				let t35 = lda_u32(t34, t16);
				t14 = bsl_r(t16, t35, t14);
			}
			x1 = t14;
			let t36 = x0 + splat64(104u64);
			let t37 = lda_u32(t36, t3);
			let t38 = t37;
			let t39 = t37 + t12;
			sta_u32(t36, t3, t39);
			let t40 = x0 + splat64(8u64);
			let t41 = t40 + splat64(32u64);
			let t42 = lda_u32(t41, t3);
			let t43 = clt_r(x1, t42);
			let t44 = x0 + splat64(8u64);
			let t45 = t44 + splat64(36u64);
			let t46 = lda_u32(t45, t3);
			let t47 = cge_r(x1, t46);
			let t48 = t43 | t47;
			let t49 = t3 & t48;
			if any(&t49) {
				t9 = t9 | t49;
			}
			let t50: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t3[r], live[r]), t9[r])));
			if any(&t50) {
				let t51 = x0 + splat64(8u64);
				let t52 = x0 + splat64(92u64);
				let t53 = lda_u32(t52, t50);
				let t54 = ia7d11524b9efdcd3(l, lid0, t50, t51, x1, t53);
				let t55 = x0 + splat64(72u64);
				let t56 = lda_u64(t55, t50);
				let t57 = ne64(t54, t56);
				let t58 = t50 & t57;
				if any(&t58) {
					let t59 = x0 + splat64(96u64);
					let t60 = lda_u32(t59, t58);
					let t61 = Z2;
					let t62 = ceq_r(t60, t61);
					let t63 = t58 & t62;
					{
						let t64 = x0 + splat64(108u64);
						let t65 = lda_u32(t64, t63);
						let t66 = x0 + splat64(104u64);
						sta_u32(t66, t63, t65);
					}
					t9 = t9 | t58;
				}
				let t67: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t50[r], live[r]), t9[r])));
				if any(&t67) {
					let t68 = addrs_w(x0, t67);
					let t69 = ldj_u64(|j| (t68[j] as *const u8) as *const u8);
					let t70 = x0 + splat64(80u64);
					let t71: [usize; 8] = core::array::from_fn(|j| t68[j].wrapping_add(80u64 as u64 as usize));
					let t72 = ldj_u32(|j| (t71[j] as *const u8) as *const u8);
					let t73 = x0 + splat64(84u64);
					let t74: [usize; 8] = core::array::from_fn(|j| t68[j].wrapping_add(84u64 as u64 as usize));
					let t75 = ldj_u32(|j| (t74[j] as *const u8) as *const u8);
					let t76 = x0 + splat64(8u64);
					let t77: [usize; 8] = core::array::from_fn(|j| t68[j].wrapping_add(8u64 as u64 as usize));
					let t78 = i328410b84a940a3b(l, lid0, t67, t69, t72, t75, t76, x1);
					let t79 = t67 & t78;
					{
						res = bsl_r(t79, x1, res);
						live = live & !t79;
					}
				}
			}
			t3 = t3 & live;
		}
		let t80: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t0[r], live[r]), t2[r])));
		if any(&t80) {
			let t81 = x0 + splat64(88u64);
			let t82 = lda_u32(t81, t80);
			let t83 = splat(4294967295u32);
			let t84 = ceq_r(t82, t83);
			let t85 = t80 & t84;
			{
				res = bsl_r(t85, t83, res);
				live = live & !t85;
			}
			let t86: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t80[r], live[r]), t2[r])));
			if any(&t86) {
				let t87 = x0 + splat64(88u64);
				let t88 = lda_u32(t87, t86);
				id9682077d8bb9511(l, lid0, t86, x0, t88);
			}
		}
		let t89 = t0 & live;
		t0 = t0 & live;
	}
	res
}

/// `ukl_tg_exclusive_sum`.
pub(super) unsafe fn i0f499d605d2cc203(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: u32, x2: u32, arg8: *const u8) -> [[u8; 8]; 8] {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x8, mut x9, mut x10, mut x11, mut x12, mut x7_0, mut x7_4] = [Z2; 7];
	let mut live = k;
	let mut res: [[u8; 8]; 8] = [[0u8; 8]; 8];
	if !any(&live) { return res; }
	x4 = x1 & 7u32;
	x5 = x1 >> 3;
	x6 = x2.checked_div(8u32).unwrap_or(0);
	if ((x6) <= (1u32)) {
		x8 = Z2;
		let t0 = iota(x4);
		x9 = i24f139d26e4ebc99(l, lid0, live, x0, t0, &mut x8);
		x7_0 = x9 - x0;
		x7_4 = x8;
		let mut t1 = [[0u8; 8]; 8];
		let t2 = words2(x7_0);
		let t3 = words2(x7_4);
		for j in 0..8 { (t1[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t2[j]); (t1[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t3[j]); }
		for j in 0..8 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
		return res;
	}
	let t4 = iota(x4);
	x10 = i6febb20068fdc779(l, lid0, live, x0, t4);
	let t5 = splat(7u32);
	let t6 = ceq_r(t4, t5);
	let t7 = live & t6;
	{
		let t8 = bits(&t7);
		if t8 != 0 {
		    let j = 31 - t8.leading_zeros() as usize;
		    (arg8.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(x10)[j]);
		}
	}
	i07563fa947a53de0(l, lid0, live);
	if ((x6) <= (8u32)) {
		let t9 = splat(x6);
		let t10 = clt_r(t4, t9);
		let mut t11 = Z2;
		let t12 = live & t10;
		let t13 = live & !t10;
		if any(&t12) {
			let mut t14: R<2>;
			if all(&t12) {
				let t15 = (arg8 as *const u32).add(x4 as usize);
				t14 = R([vld1q_u32(t15.add(0)), vld1q_u32(t15.add(4))]);
			} else {
				let t16 = ix_on(t12, t4);
				let t17 = arg8 as *const u32;
				let mut t18 = Z2;
				let t19 = words2(t16);
				t18 = ldj_u32(|j| t17.add(t19[j] as usize) as *const u8);
				t14 = t18;
			}
			t11 = bsl_r(t12, t14, t11);
		}
		{
			let t20 = Z2;
			t11 = bsl_r(t13, t20, t11);
		}
		x11 = t11;
		x12 = i6febb20068fdc779(l, lid0, live, x11, t4);
		let t21 = x12 - x11;
		let t22 = splat(x5);
		let t23 = id32fa7f0a36c2bff(l, lid0, live, t21, t22);
		let t24 = t23 + x10;
		x7_0 = t24 - x0;
		x7_4 = id32fa7f0a36c2bff(l, lid0, live, x12, t5);
	} else {
		let t25 = iota(x1);
		let t26 = Z2;
		let t27 = ceq_r(t25, t26);
		let t28 = live & t27;
		{
			x13 = 0u32;
			x14 = 0u32;
			loop {
				if !(x14 < x6) { break; }
				x15 = (arg8.wrapping_add((x14 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
				if any(&t28) { (arg8.wrapping_add((x14 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x13); }
				x13 = x13.wrapping_add(x15);
				let t29 = x14;
				x14 = x14.wrapping_add(1u32);
			}
			if any(&t28) { (arg8.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x13); }
		}
		i07563fa947a53de0(l, lid0, live);
		let t30 = splat((arg8.wrapping_add((x5 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t31 = t30 + x10;
		x7_0 = t31 - x0;
		x7_4 = splat((arg8.wrapping_add((x6 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	}
	i07563fa947a53de0(l, lid0, live);
	let mut t32 = [[0u8; 8]; 8];
	let t33 = words2(x7_0);
	let t34 = words2(x7_4);
	for j in 0..8 { (t32[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t33[j]); (t32[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t34[j]); }
	for j in 0..8 { { res[j] = (((t32.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *const [u8; 8]).read_unaligned(); } }
	return res;
}

/// `replace_rows_replace_items_n`.
#[inline]
pub(super) unsafe fn i0f7d46afe00846ee(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `layer_part`.
pub(super) unsafe fn i0ff2a950785d143f(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>) -> R<2> {
	let [mut x2, mut x3, mut x4, mut x5] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 4160);
	x2 = ied1a1717c6a5b3c8(l, lid0, live, t2);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 4160);
	x3 = i4a899bcd0288cc4e(l, lid0, live, t4);
	x4 = x3;
	let mut t5 = live;
	loop {
		let t6 = clt_r(x2, x3);
		t5 = t5 & t6;
		if !any(&t5) { break; }
		let t7 = x2 + x3;
		x5 = R(core::array::from_fn(|r| vshlq_u32(t7[r], vdupq_n_s32(-1))));
		let t8 = ix_on(t5, t0);
		let t9 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t8, 4160);
		let t10 = Z2;
		let t11 = i10bbd5460fca6469(l, lid0, t5, t9, x5, t10);
		let t12 = lt64s(t11, x1);
		let t13 = t5 & t12;
		{
			let t14 = splat(1u32);
			let t15 = x5 + t14;
			x2 = bsl_r(t13, t15, x2);
		}
		let t16 = t5 & !t12;
		{
			x3 = bsl_r(t16, x5, x3);
		}
	}
	let t17 = clt_r(x2, x4);
	let t18 = live & t17;
	let mut t19: R<2> = t17;
	if any(&t18) {
		let t20 = ix_on(t18, t0);
		let t21 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t20, 4160);
		let t22 = Z2;
		let t23 = i10bbd5460fca6469(l, lid0, t18, t21, x2, t22);
		let t24 = eq64(t23, x1);
		t19 = bsl_r(t18, t24, t19);
	}
	let mut t25 = Z2;
	let t26 = live & t19;
	let t27 = live & !t19;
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

/// `rel_get`.
#[inline]
pub(super) unsafe fn i10bbd5460fca6469(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = if105b0ee6e2ca53f(l, lid0, live, x0, 0u64, x1, x2, 0u64);
	return res;
}

/// `k0_pass_scan_items_n`.
#[inline]
pub(super) unsafe fn i131cb315b1b13886(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `ukl_atomic_cas`.
#[inline]
pub(super) unsafe fn i141511a9b46e88c6(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = words4(x0);
	let t1 = words2(x1);
	let t2 = words2(x2);
	let mut t3 = [0u32; 8];
	let t4 = words2(live);
	for j in 0..8 { if t4[j] != 0 { t3[j] = AtomicU32::from_ptr((((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).compare_exchange(t1[j] as u32, t2[j] as u32, Relaxed, Relaxed).unwrap_or_else(|x| x) as u32; } }
	return res;
}

/// `refuse`.
#[inline]
pub(super) unsafe fn i146bee5e3689b34e(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: u32) {
	let mut live = k;
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = t2 + splat64(8u64);
	let t4 = Z2;
	let t5 = splat(x1);
	let t6 = i141511a9b46e88c6(l, lid0, live, t3, t4, t5);
}

/// `ukl_sg_shuffle_up_u64`.
pub(super) unsafe fn i149db4536e109112(l: &Launch, lid0: u32, x0: R<4>, x1: u32) -> R<4> {
	let [mut x2, mut x3] = [Z2; 2];
	let mut live = splat(u32::MAX);
	let mut res = Z4;
	let t0: R<2> = lo(x0);
	x2 = if6a0d53e184e9146(l, lid0, splat(u32::MAX), t0, x1);
	let t1 = shr64(x0, 32u64 as u32);
	let t2: R<2> = lo(t1);
	x3 = if6a0d53e184e9146(l, lid0, splat(u32::MAX), t2, x1);
	let t3: R<2> = lo(x3);
	let t4 = shl64(cat_w(t3, Z2), 32u64 as u32);
	let t5: R<2> = lo(x2);
	res = t4 | cat_w(t5, Z2);
	return res;
}

/// `rr_child`.
pub(super) unsafe fn i15f01c7f5d5558a0(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>, x2: u32) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	x3 = ic2a091f93934a422(l, lid0, live, &mut (*x0), x1);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3 = iaab6fcae240f99c6(l, lid0, t0, &mut (*x0), x3);
		let t4 = splat(x2);
		let t5 = ceq_r(t3, t4);
		let t6 = t0 & t5;
		{
			res = bsl_r(t6, x3, res);
			live = live & !t6;
		}
		let t7 = t0 & live;
		x3 = i50896507fcba47ff(l, lid0, t7, &mut (*x0), x1, x3);
		t0 = t0 & live;
	}
	if any(&live) {
		let t8 = splat(4294967295u32);
		res = bsl_r(live, t8, res);
		live = live & !live;
	}
	res
}

/// `state_end`.
pub(super) unsafe fn i161e9e68252a271d(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if ((x1) == (4294967295u32)) {
		t0 = 0u32;
	} else {
		let t1 = splat64(arg0 as usize as u64);
		let t2 = splat(x1);
		let t3 = i4f33b62979af996e(l, lid0, live, t1, t2);
		let t4 = iota(0u32);
		let t5 = ix_on(live, t4);
		let t6 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 64);
		let t7 = (bits(&live).trailing_zeros() as usize).min(7);
		let t8 = words2(t6);
		t0 = { let j = t7; t8[j] };
	}
	res = t0;
	return res;
}

/// `layer_part_of`.
pub(super) unsafe fn i1636b42110b2ebbe(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(48u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(4294967295u32);
	let t3 = ceq_r(t1, t2);
	let mut t4 = Z4;
	let t5 = live & t3;
	let t6 = live & !t3;
	{
		let t7 = splat64(0i64 as u64);
		t4 = bsl_w(t5, t7, t4);
	}
	if any(&t6) {
		let t8 = x0 + splat64(48u64);
		let t9 = lda_u32(t8, t6);
		let t10 = ifc2a40900fa1a2f6(l, lid0, t6, x0, x1, t9);
		t4 = bsl_w(t6, t10, t4);
	}
	res = t4;
	return res;
}

/// `clif_col_get`.
#[inline(never)]
pub(super) unsafe fn i17ddb2e0468f3019(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>, x3: R<2>) -> R<4> {
	let mut x27: u64 = 0;
	let mut x58: u32 = 0;
	let mut x59: u32 = 0;
	let [mut x5, mut x6, mut x12, mut x14, mut x18, mut x19, mut x20, mut x42, mut x45, mut x48, mut x49, mut x50, mut x52, mut x57, mut x60, mut x61, mut x62, mut x63, mut x64, mut x68, mut x69, mut x70, mut x71, mut x72, mut x73, mut x74, mut x75, mut x79] = [Z2; 28];
	let [mut x4, mut x7, mut x8, mut x9, mut x10, mut x11, mut x13, mut x15, mut x16, mut x17, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x28, mut x29, mut x30, mut x31, mut x32, mut x33, mut x34, mut x35, mut x36, mut x37, mut x38, mut x39, mut x40, mut x41, mut x43, mut x44, mut x46, mut x47, mut x51, mut x53, mut x54, mut x55, mut x56, mut x65, mut x66, mut x67, mut x76, mut x77, mut x78, mut x80, mut x81, mut x82, mut x83, mut x84, mut x85, mut x86, mut x87, mut x88] = [Z4; 54];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	x4 = t0;
	let t1 = Z2;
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
	x21 = cat_w(lo(x5), Z2);
	x22 = cat_w(lo(x6), Z2);
	let t2: R<2> = lo(x21);
	let t3 = splat(63u32);
	let t4 = t2 & t3;
	let t5: R<2> = lo(t4);
	x23 = shrv64(x22, t5);
	x24 = x23 + splat64(1u64);
	let t6 = i0cfeab65699c236e(l, lid0, live, x24);
	x25 = cat_w(lo(t6), Z2);
	x26 = splat64(63u64) - x25;
	x27 = 1u64;
	let t7: R<2> = lo(x26);
	let t8 = t7 & t3;
	let t9: R<2> = lo(t8);
	x28 = shlv64(splat64(x27), t9);
	x29 = x28 + splat64(18446744073709551615u64);
	let t10: R<2> = lo(x21);
	let t11 = t10 & t3;
	let t12: R<2> = lo(t11);
	x30 = shlv64(x29, t12);
	x31 = x22 - x30;
	x32 = x21 + x26;
	x33 = x32 + splat64(18446744073709551614u64);
	let t13: R<2> = lo(x33);
	let t14 = t13 & t3;
	let t15: R<2> = lo(t14);
	x34 = shrv64(x31, t15);
	x35 = shl64(x26, 2u64 as u32);
	x36 = x35 + x34;
	let t16: R<2> = lo(x33);
	let t17 = t16 & t3;
	let t18: R<2> = lo(t17);
	x37 = shlv64(splat64(x27), t18);
	x38 = x37 + splat64(18446744073709551615u64);
	x7 = x31 & x38;
	x39 = shl64(x36, 3u64 as u32);
	x40 = x4 + x39;
	let t19 = x40 + splat64(8u64);
	let t20 = x0 + t19;
	x8 = lda_u64(t20, live);
	let t21 = splat(1u32);
	let t22 = lo(x8) & t21;
	x41 = cat_w(lo(t22), Z2);
	let t23 = ne64(x41, splat64(0u64));
	x42 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t23[r])));
	let t24 = splat(0i32 as u32);
	let t25 = cne_r(x42, t24);
	let t26 = t25 & live;
	if any(&t26) {
		x43 = x8 & splat64(18446744073709551614u64);
		x44 = x4 + x43;
		x45 = lo(x7);
		x46 = i02539fde27678a1d(l, lid0, live, x0, x44, x45);
		x47 = x46;
		x9 = x47;
	} else {
		let t27 = x0 + x4;
		x48 = lda_u32(t27, live);
		x10 = idfe89e68de9b5423(l, lid0, live, x0, x4, x5, x6);
		let t28 = splat(4u32);
		let t29 = ceq_r(x48, t28);
		x49 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t29[r])));
		let t30 = cne_r(x49, t24);
		let t31 = t30 & live;
		if any(&t31) {
			let t32 = x0 + x10;
			x12 = lda_u32(t32, live);
			x13 = cat_w(lo(x12), Z2);
			let t33 = x4 + splat64(4u64);
			let t34 = x0 + t33;
			x14 = lda_u32(t34, live);
			let t35 = ceq_r(x14, t1);
			x50 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t35[r])));
			let t36 = cne_r(x50, t24);
			let t37 = t36 & live;
			if any(&t37) {
				x51 = x13;
				x15 = x51;
			} else {
				let t38 = splat(18446744071562067968u64 as u32);
				let t39 = ceq_r(x14, t38);
				x52 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t39[r])));
				let t40 = cne_r(x52, t24);
				let t41 = t40 & live;
				if any(&t41) {
					x53 = sx64(x12);
					x54 = x53;
					x16 = x54;
				} else {
					x55 = sx64(x14);
					x56 = shl64(x55, 3u64 as u32);
					x17 = x4 + x56;
					let t42 = x0 + x17;
					x57 = lda_u32(t42, live);
					x58 = 0u32;
					x59 = x58;
					x60 = x57;
					x18 = splat(x59);
					x19 = x60;
					't43: loop {
						if !(1i32 != 0) { break; }
						't44: {
							let t45 = clt_r(x18, x19);
							x61 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t45[r])));
							let t46 = cne_r(x61, t24);
							let t47 = t46 & live;
							if any(&t47) {
								x62 = x19 - x18;
								x63 = R(core::array::from_fn(|r| vshlq_u32(x62[r], vnegq_s32(vdupq_n_s32((1u32 & 31) as i32)))));
								x64 = x18 + x63;
								x65 = cat_w(lo(x64), Z2);
								x66 = shl64(x65, 3u64 as u32);
								x67 = x17 + x66;
								let t48 = x67 + splat64(8u64);
								let t49 = x0 + t48;
								x68 = lda_u32(t49, live);
								let t50 = cle_r(x68, x6);
								x69 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t50[r])));
								x70 = x64 + t21;
								let t51 = cne_r(x69, t24);
								let mut t52 = Z2;
								let t53 = live & t51;
								let t54 = live & !t51;
								{
									t52 = bsl_r(t53, x70, t52);
								}
								{
									t52 = bsl_r(t54, x18, t52);
								}
								x71 = t52;
								let t55 = cne_r(x69, t24);
								let mut t56 = Z2;
								let t57 = live & t55;
								let t58 = live & !t55;
								{
									t56 = bsl_r(t57, x19, t56);
								}
								{
									t56 = bsl_r(t58, x64, t56);
								}
								x72 = t56;
								x73 = x71;
								x74 = x72;
								x18 = x73;
								x19 = x74;
								break 't44;
							} else {
								x75 = x18;
								x20 = x75;
								break 't43;
							}
						}
					}
					x76 = cat_w(lo(x20), Z2);
					x77 = shl64(x76, 3u64 as u32);
					x78 = x17 + x77;
					let t59 = x78 + splat64(4u64);
					let t60 = x0 + t59;
					x79 = lda_u32(t60, live);
					x80 = cat_w(lo(x79), Z2);
					x81 = shl64(x80, 32u64 as u32);
					x82 = x81 | x13;
					x83 = x82;
					x16 = x83;
				}
				x84 = x16;
				x15 = x84;
			}
			x85 = x15;
			x11 = x85;
		} else {
			let t61 = x0 + x10;
			x86 = lda_u64(t61, live);
			x87 = x86;
			x11 = x87;
		}
		x88 = x11;
		x9 = x88;
	}
	res = x9;
	return res;
}

/// `rows_init`.
pub(super) unsafe fn i17dea64837486ef8(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: &mut R<2>, x4: R<2>, x5: u32) {
	let mut x6: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x6 = 0u32;
	loop {
		let t0 = splat(x6);
		let t1 = clt_r(t0, x4);
		let t2 = t1 & live;
		if !any(&t2) { break; }
		let t3 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t4 = splat(255u32);
		let t5 = (*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[t3] & t4;
		let t6 = splat(x6.wrapping_mul(776u32));
		let t7 = x2 + t6;
		let t8 = Z2;
		let t9 = t7 + t8;
		let t10: R<2> = lo(t9);
		let t11 = x0 + cat_w(t10, Z2);
		sta_u32(t11, live, t5);
		let t12 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		let t13 = splat(65540u32);
		let t14 = ceq_r((*(core::ptr::addr_of_mut!(*x3) as *mut [R<2>; 1]))[t12], t13);
		let mut t15 = Z2;
		let t16 = live & t14;
		let t17 = live & !t14;
		{
			let t18 = splat((-2147483648i32) as u32);
			t15 = bsl_r(t16, t18, t15);
		}
		{
			let t19 = splat(0i32 as u32);
			t15 = bsl_r(t17, t19, t15);
		}
		let t20 = splat(x6.wrapping_mul(776u32));
		let t21 = x2 + t20;
		let t22 = splat(4u32);
		let t23 = t21 + t22;
		let t24: R<2> = lo(t23);
		let t25 = x0 + cat_w(t24, Z2);
		sta_u32(t25, live, t15);
		let t26 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t27 = splat(8u32);
	let t28 = x1 + t27;
	let t29: R<2> = lo(t28);
	let t30 = x0 + cat_w(t29, Z2);
	let t31 = splat(x5);
	sta_u32(t30, live, t31);
	let t32 = splat(20u32);
	let t33 = x1 + t32;
	let t34: R<2> = lo(t33);
	let t35 = x0 + cat_w(t34, Z2);
	sta_u32(t35, live, x4);
	let t36 = splat(24u32);
	let t37 = x1 + t36;
	i50b1cfffbbf9ec63(l, lid0, live, x0, t37, x2, x4, 8u32);
}

/// `sk_label_grow`.
pub(super) unsafe fn i188178ebc98745e2(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x1, mut x9] = [Z2; 2];
	let [mut x4, mut x7, mut x8] = [Z4; 3];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(48u64);
	let t1 = lda_u64(t0, live);
	x1 = lo(t1);
	let t2 = x0 + splat64(56u64);
	let t3 = lda_u64(t2, live);
	let t4: R<2> = lo(t3);
	let t5 = splat(1u32);
	let t6 = t4 + t5;
	let t7 = splat(2u32);
	let t8 = t7 * t6;
	let t9 = cle_r(t8, x1);
	let t10 = splat(2048u32);
	let t11 = cge_r(x1, t10);
	let t12 = t9 | t11;
	let t13 = t12 & live;
	if any(&t13) {
		return;
	}
	x2 = 0u32;
	loop {
		let t14 = splat(x2);
		let t15 = clt_r(t14, x1);
		let t16 = t15 & live;
		if !any(&t16) { break; }
		x3 = 0u32;
		loop {
			if !(x3 < 2u32) { break; }
			let t17 = x0 + splat64(18768u64);
			let t18 = t17 + splat64((x2 as u64).wrapping_mul(16u64));
			let t19 = t18 + splat64((x3 as u64).wrapping_mul(8u64));
			x4 = lda_u64(t19, live);
			let t20: R<2> = lo(x4);
			let t21 = x0 + splat64(51536u64);
			let t22 = t21 + splat64((4u32.wrapping_mul(x2).wrapping_add(2u32.wrapping_mul(x3)) as u64).wrapping_mul(4u64));
			sta_u32(t22, live, t20);
			let t23 = shr64(x4, 32u64 as u32);
			let t24: R<2> = lo(t23);
			let t25 = x0 + splat64(51536u64);
			let t26 = t25 + splat64((4u32.wrapping_mul(x2).wrapping_add(2u32.wrapping_mul(x3)).wrapping_add(1u32) as u64).wrapping_mul(4u64));
			sta_u32(t26, live, t24);
			let t27 = x3;
			x3 = x3.wrapping_add(1u32);
		}
		let t28 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	let t29 = t7 * x1;
	let t30 = x0 + splat64(48u64);
	let t31 = cat_w(lo(t29), Z2);
	sta_u64(t30, live, t31);
	x5 = 0u32;
	loop {
		let t32 = t7 * x1;
		let t33 = splat(x5);
		let t34 = clt_r(t33, t32);
		let t35 = t34 & live;
		if !any(&t35) { break; }
		let t36 = x0 + splat64(18768u64);
		let t37 = t36 + splat64((x5 as u64).wrapping_mul(16u64));
		let t38 = t37 + splat64(0u64.wrapping_mul(8u64));
		let t39 = splat64((-1i64) as u64);
		sta_u64(t38, live, t39);
		let t40 = x0 + splat64(18768u64);
		let t41 = t40 + splat64((x5 as u64).wrapping_mul(16u64));
		let t42 = t41 + splat64(1u64.wrapping_mul(8u64));
		let t43 = splat64(0i64 as u64);
		sta_u64(t42, live, t43);
		let t44 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	let t45 = x0 + splat64(56u64);
	let t46 = splat64(0u64);
	sta_u64(t45, live, t46);
	x6 = 0u32;
	let mut t47 = live;
	loop {
		let t48 = splat(x6);
		let t49 = clt_r(t48, x1);
		t47 = t47 & t49;
		if !any(&t47) { break; }
		let mut t50 = Z2;
		let t51 = x0 + splat64(51536u64);
		let t52 = t51 + splat64((4u32.wrapping_mul(x6) as u64).wrapping_mul(4u64));
		let t53 = lda_u32(t52, t47);
		let t54 = x0 + splat64(51536u64);
		let t55 = t54 + splat64((4u32.wrapping_mul(x6).wrapping_add(1u32) as u64).wrapping_mul(4u64));
		let t56 = lda_u32(t55, t47);
		let t57: R<2> = lo(t56);
		let t58 = shl64(cat_w(t57, Z2), 32u64 as u32);
		let t59: R<2> = lo(t53);
		x7 = cat_w(t59, Z2) | t58;
		let t60 = x0 + splat64(51536u64);
		let t61 = t60 + splat64((4u32.wrapping_mul(x6).wrapping_add(2u32) as u64).wrapping_mul(4u64));
		let t62 = lda_u32(t61, t47);
		let t63 = x0 + splat64(51536u64);
		let t64 = t63 + splat64((4u32.wrapping_mul(x6).wrapping_add(3u32) as u64).wrapping_mul(4u64));
		let t65 = lda_u32(t64, t47);
		let t66: R<2> = lo(t65);
		let t67 = shl64(cat_w(t66, Z2), 32u64 as u32);
		let t68: R<2> = lo(t62);
		x8 = cat_w(t68, Z2) | t67;
		let t69 = eq64(x7, splat64((-1i64) as u64));
		let t70 = t69 & t47;
		if any(&t70) {
			t50 = t50 | t47;
		}
		let t71: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t47[r], live[r]), t50[r])));
		if any(&t71) {
			x9 = i1faac4a8ce5bb07b(l, lid0, t47, x0, x7);
			let t72 = x0 + splat64(18768u64);
			let t73: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x9[r])));
			let t74: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x9[r])));
			let t75 = cat_w(t73, t74);
			let t76 = t72 + t75;
			let t77 = t76 + splat64(0u64.wrapping_mul(8u64));
			sta_u64(t77, t47, x7);
			let t78 = x0 + splat64(18768u64);
			let t79: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<4>(x9[r])));
			let t80: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<28>(x9[r])));
			let t81 = cat_w(t79, t80);
			let t82 = t78 + t81;
			let t83 = t82 + splat64(1u64.wrapping_mul(8u64));
			sta_u64(t83, t47, x8);
			let t84 = x0 + splat64(56u64);
			let t85 = lda_u64(t84, t47);
			let t86 = t85;
			let t87 = t85 + splat64(1u64);
			sta_u64(t84, t47, t87);
		}
		let t88 = t47 & live;
		let t89 = x6;
		x6 = x6.wrapping_add(1u32);
	}
}

/// `layer_get`.
pub(super) unsafe fn i18c3fdac4e196ee9(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(56u64 as usize) as *const u8, t1, 4160);
	ieed7a9f8320a919b(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b as *const u8, t3, 4160);
	res = i10bbd5460fca6469(l, lid0, live, t4, x1, x2);
	return res;
}

/// `ukl_tg_reduce64`.
pub(super) unsafe fn i18e6e90727f0c81e(l: &Launch, lid0: u32, x0: u32, mut x1: R<4>, x2: u32, x3: u32, arg8_x4: *const u8) -> R<4> {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x9 = Z4;
	let mut live = splat(u32::MAX);
	let mut res = Z4;
	x5 = x2 & 7u32;
	x6 = x2 >> 3;
	x7 = x3.checked_div(8u32).unwrap_or(0);
	x8 = 1u32;
	loop {
		if !(x8 < 8u32) { break; }
		let t0 = i019acc75ad7e3ec8(l, lid0, x1, x8);
		x1 = i0e61047c43d6bf21(l, lid0, x0, x1, t0);
		x8 = x8.wrapping_shl(1u32 as u32);
	}
	if ((x7) <= (1u32)) {
		res = x1;
		return res;
	}
	if (((x5) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x5) as u64) || ((0u32) as u64) > ((x5) as u64 + 7))) {
	} else {
		let t1 = iota(x5);
		let t2 = Z2;
		let t3 = ceq_r(t1, t2);
		let t4 = live & t3;
		{
			let t5: R<2> = lo(x1);
			let t6 = bits(&t4);
			if t6 != 0 {
			    let j = 31 - t6.leading_zeros() as usize;
			    (arg8_x4.wrapping_add((2u32.wrapping_mul(x6) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t5)[j]);
			}
			let t7 = shr64(x1, 32u64 as u32);
			let t8: R<2> = lo(t7);
			let t9 = bits(&t4);
			if t9 != 0 {
			    let j = 31 - t9.leading_zeros() as usize;
			    (arg8_x4.wrapping_add((2u32.wrapping_mul(x6).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words2(t8)[j]);
			}
		}
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	x9 = splat64(((arg8_x4.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((arg8_x4.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64));
	x10 = 1u32;
	loop {
		if !(x10 < x7) { break; }
		let t10: u64 = ((arg8_x4.wrapping_add((2u32.wrapping_mul(x10).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl(32u64 as u32) | ((arg8_x4.wrapping_add((2u32.wrapping_mul(x10) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64);
		let t11 = splat64(t10);
		x9 = id57c30c4e10b62dc(l, lid0, x0, x9, t11);
		let t12 = x10;
		x10 = x10.wrapping_add(1u32);
	}
	i07563fa947a53de0(l, lid0, splat(u32::MAX));
	res = x9;
	return res;
}

/// `phase_open`.
pub(super) unsafe fn i1968e94feeefa134(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<4>, x3b: *const u8, x3i: u32, x4: u32, arg5: *const u8) {
	let mut x10: [R<2>; 16] = [Z2; 16];
	let mut x12 = [[0u8; 24]; 8];
	let mut x13 = [[0u8; 8]; 8];
	let mut x11: u32 = 0;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9, mut x14, mut x15, mut x16, mut x17_36] = [Z2; 8];
	let mut live = k;
	if !any(&live) { return; }
	x6 = i44320737b8ba6a8a(l, lid0, live, x0b, x0i);
	x7 = i64061235876550ca(l, lid0, live, x1b, x1i);
	x8 = i85c279888c4e1613(l, lid0, live, x1b, x1i);
	x9 = x7 - x8;
	x11 = 0u32;
	loop {
		let t0 = splat(x11);
		let t1 = clt_r(t0, x6);
		let t2 = t1 & live;
		if !any(&t2) { break; }
		let t3 = iota(x0i);
		let t4 = ix_on(live, t3);
		let t5 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t4, 40);
		let t6 = t5 + splat64(32u32.wrapping_add(x11) as u64);
		let t7 = lda_u8(t6, live);
		let t8 = splat(1u32);
		let t9 = ceq_r(t7, t8);
		let mut t10 = Z2;
		let t11 = live & t9;
		let t12 = live & !t9;
		{
			let t13 = splat(8u32);
			t10 = bsl_r(t11, t13, t10);
		}
		{
			let t14 = splat(65540u32);
			t10 = bsl_r(t12, t14, t10);
		}
		let t15 = (x11 as u64).wrapping_mul(4u64) as usize / 4;
		x10[t15] = bsl_r(live, t10, x10[t15]);
		let t16 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	let t17 = words2(live);
	for j in 0..8 { if t17[j] != 0 { core::ptr::write_bytes(((x12.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
	let t18 = splat(65540u32);
	let t19 = iota(0u32);
	let t20 = words2(t19);
	stj_u32(live, t18, |j| ((x12.as_mut_ptr() as *const u8) as *mut u8).add(t20[j] as usize * 24));
	let t21 = splat(8u32);
	let t22 = words2(t19);
	stj_u32(live, t21, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t22[j] as usize * 24));
	let t23 = splat(4u32);
	let t24 = words2(t19);
	stj_u32(live, t23, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t24[j] as usize * 24));
	let t25 = words2(t19);
	stj_u32(live, t23, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u8).add(t25[j] as usize * 24));
	let t26 = words2(t19);
	stj_u32(live, t23, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t26[j] as usize * 24));
	let t27 = words2(t19);
	stj_u32(live, t23, |j| ((x12.as_mut_ptr() as *const u8).wrapping_add(20) as *mut u8).add(t27[j] as usize * 24));
	let t28 = words2(live);
	for j in 0..8 { if t28[j] != 0 { core::ptr::write_bytes(((x13.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(8)) as *mut u8, 0, 8); } }
	let t29 = words2(t19);
	stj_u32(live, t18, |j| ((x13.as_mut_ptr() as *const u8) as *mut u8).add(t29[j] as usize * 8));
	let t30 = words2(t19);
	stj_u32(live, t23, |j| ((x13.as_mut_ptr() as *const u8).wrapping_add(4) as *mut u8).add(t30[j] as usize * 8));
	let t31 = iota(x0i);
	let t32 = ix_on(live, t31);
	let t33 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t32, 40);
	let t34 = t33 + splat64(48u64);
	let t35 = lda_u8(t34, live);
	x14 = if1c89bf2609d897b(l, lid0, live, x2, arg5, 1u32, &mut x10, x6, t35, x8);
	let t36 = splat(6u32);
	let t37 = Z2;
	x15 = i9af5b71340ae90ad(l, lid0, live, x2, arg5, 1u32, x12.as_mut_ptr() as *const u8, 0u32, t36, t37, x7);
	let t38 = splat(2u32);
	x16 = i28a0845dfc625b50(l, lid0, live, x2, arg5, 1u32, x13.as_mut_ptr() as *const u8, 0u32, t38, t37, x9);
	let t39 = splat(4294967295u32);
	let t40 = ceq_r(x14, t39);
	let t41 = ceq_r(x15, t39);
	let t42 = t40 | t41;
	let t43 = ceq_r(x16, t39);
	let t44 = t42 | t43;
	let t45 = live & t44;
	{
		live = live & !t45;
	}
	if any(&live) {
		let t46 = ix_on(live, t31);
		let t47 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t46, 40);
		let t48 = cne_r(t47, t39);
		let t49 = t48 & live;
		if any(&t49) {
			let t50 = ix_on(live, t31);
			let t51 = ld_u64(x0b as *const u8, t50, 40);
			let t52 = ix_on(live, t31);
			let t53 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t52, 40);
			let t54 = i863d58e2cddbc513(l, lid0, live, t51, t53);
			let t55 = ix_on(live, t19);
			x17_36 = ld_u32((t54.as_ptr() as *const u8).wrapping_add(36) as *const u8, t55, 64);
			let t56 = ix_on(live, t31);
			let t57 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t56, 40);
			let t58 = ix_on(live, t31);
			let t59 = ld_u64(x0b as *const u8, t58, 40);
			let t60 = ix_on(live, t31);
			let t61 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t60, 40);
			let t62 = i85bc70d2d1fc67db(l, lid0, live, t59, t61);
			let t63 = t62 + splat64(336u64);
			let t64 = lda_u64(t63, live);
			let t65: R<2> = lo(t64);
			i6b63a674e6131382(l, lid0, live, x2, x14, t57, t65, x17_36);
		}
		let t66 = i57cae44a7d4446b8(l, lid0, live, x0b, x0i);
		let t67 = ix_on(live, t19);
		let t68 = ld_u32((t66.as_ptr() as *const u8) as *const u8, t67, 184);
		let t69 = ia6674cb8a6c5092c(l, lid0, live, x2, arg5, 1u32, x14, t68, 1i32 != 0);
		let t70 = !t69;
		let t71 = live & !t70;
		let mut t72: R<2> = t70;
		if any(&t71) {
			let t73 = ia6674cb8a6c5092c(l, lid0, t71, x2, arg5, 1u32, x15, t37, 0i32 != 0);
			let t74 = !t73;
			t72 = bsl_r(t71, t74, t72);
		}
		let t75 = live & !t72;
		let mut t76: R<2> = t72;
		if any(&t75) {
			let t77 = ia6674cb8a6c5092c(l, lid0, t75, x2, arg5, 1u32, x16, t37, 0i32 != 0);
			let t78 = !t77;
			t76 = bsl_r(t75, t78, t76);
		}
		let t79 = live & t76;
		{
			live = live & !t79;
		}
		if any(&live) {
			let t80 = i8e0083b918851b97(l, lid0, live, x2, arg5, 1u32, x14, x8);
			let t81 = !t80;
			let t82 = live & !t81;
			let mut t83: R<2> = t81;
			if any(&t82) {
				let t84 = i8e0083b918851b97(l, lid0, t82, x2, arg5, 1u32, x16, x9);
				let t85 = !t84;
				t83 = bsl_r(t82, t85, t83);
			}
			let t86 = live & t83;
			{
				live = live & !t86;
			}
			if any(&live) {
				let t87 = x2 + splat64(320u64);
				let t88 = splat64(232u64);
				sta_u64(t87, live, t88);
				let t89 = x2 + splat64(328u64);
				let t90 = splat(811155788u32);
				sta_u32(t89, live, t90);
				let t91 = x2 + splat64(332u64);
				let t92 = splat(1u32);
				sta_u32(t91, live, t92);
				let t93 = x2 + splat64(336u64);
				let t94 = cat_w(lo(x14), Z2);
				sta_u64(t93, live, t94);
				let t95 = x2 + splat64(344u64);
				let t96 = cat_w(lo(x15), Z2);
				sta_u64(t95, live, t96);
				let t97 = x2 + splat64(352u64);
				let t98 = cat_w(lo(x16), Z2);
				sta_u64(t97, live, t98);
				x18 = 360u32;
				loop {
					if !(x18 < 424u32) { break; }
					let t99 = x2 + splat64(x18 as u64);
					sta_u32(t99, live, t37);
					x18 = x18.wrapping_add(4u32);
				}
				x19 = 0u32;
				loop {
					if !(x19 < 128u32) { break; }
					let t100 = ix_on(live, t31);
					let t101 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t100, 40);
					let t102 = t101 + splat64(x19 as u64);
					let t103 = lda_u32(t102, live);
					let t104 = x2 + splat64(424u32.wrapping_add(x19) as u64);
					sta_u32(t104, live, t103);
					x19 = x19.wrapping_add(4u32);
				}
				let t105 = iota(x3i);
				let t106 = ix_on(live, t105);
				let t107 = ld_u32(x3b.wrapping_add(32u64 as usize) as *const u8, t106, 40);
				let t108 = cat_w(lo(t107), Z2);
				let t109 = i232d6db3e563b71e(l, lid0, live, arg5, x4, t108);
			}
		}
	}
}


//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `src_of`.
pub(super) unsafe fn iedefa7f9f3d1457f(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: bool) -> [[u8; 40]; 8] {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x4_0: *const u8 = core::ptr::null();
	let mut x5_0: u32 = 0;
	let mut x5_4: u32 = 0;
	let mut x5_8: u32 = 0;
	let mut x4_24: u32 = 0;
	let mut x4_28: u32 = 0;
	let mut x4_32: u32 = 0;
	let [mut x6, mut x4_36] = [Z2; 2];
	let [mut x4_8, mut x4_16] = [Z4; 2];
	let mut live = k;
	let mut res: [[u8; 40]; 8] = [[0u8; 40]; 8];
	if !any(&live) { return res; }
	x4_0 = arg0;
	if x3 {
		let t0 = splat64(arg0 as usize as u64);
		let t1 = splat((x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x4_8 = ia3e80698c8502d14(l, lid0, live, t0, t1);
		let t2 = addrs_w(x4_8, live);
		let t3 = x4_8 + splat64(344u64);
		let t4: [usize; 8] = core::array::from_fn(|j| t2[j].wrapping_add(344u64 as u64 as usize));
		x4_16 = t3;
		let t5 = addrs_w(x4_16, live);
		x4_32 = (x2 as *const u32).read_unaligned();
		x4_36 = ibac6f3f262721009(l, lid0, live, x4_8);
		x4_24 = 4294967295u32;
		x4_28 = 0u32;
		let mut t6 = [[0u8; 40]; 8];
		let t7 = words4(x4_8);
		let t8 = words4(x4_16);
		let t9 = words2(x4_36);
		for j in 0..8 { (t6[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0); (t6[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(((t7[8 + j] as u64) << 32 | t7[j] as u64) as usize as *const u8); (t6[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8); (t6[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x4_24); (t6[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28); (t6[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32); (t6[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t9[j]); }
		for j in 0..8 { { res[j] = (((t6.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
		return res;
	}
	x5_0 = (x2 as *const u32).read_unaligned();
	x5_4 = (x2.wrapping_add(4) as *const u32).read_unaligned();
	x5_8 = (x2.wrapping_add(8) as *const u32).read_unaligned();
	x4_8 = splat64(0u64);
	let t10 = addrs_w(x4_8, live);
	x4_24 = x5_0;
	x4_28 = x5_4;
	x4_32 = x5_8;
	let t11 = splat64(arg0 as usize as u64);
	let t12 = splat(x5_0);
	let t13 = ia3e80698c8502d14(l, lid0, live, t11, t12);
	x4_16 = t13 + splat64(424u64);
	let t14 = addrs_w(x4_16, live);
	x4_36 = Z2;
	x6 = splat(x5_0);
	x7 = 0u32;
	loop {
		if !(x7 < x5_4) { break; }
		let t15 = splat64(arg0 as usize as u64);
		let t16 = i4f33b62979af996e(l, lid0, live, t15, x6);
		let t17 = iota(0u32);
		let t18 = ix_on(live, t17);
		let t19 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t18, 64);
		let t20 = ix_on(live, t17);
		let t21 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t20, 64);
		let t22 = t19 - t21;
		let t23 = icead6929ba76b776(l, lid0, live, t16.as_ptr() as *const u8, 0u32);
		let t24 = t22 + t23;
		x4_36 = x4_36 + t24;
		let t25 = ix_on(live, t17);
		x6 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t25, 64);
		let t26 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let mut t27 = [[0u8; 40]; 8];
	let t28 = words4(x4_8);
	let t29 = words4(x4_16);
	let t30 = words2(x4_36);
	for j in 0..8 { (t27[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x4_0); (t27[j].as_mut_ptr().add(8) as *mut *const u8).write_unaligned(((t28[8 + j] as u64) << 32 | t28[j] as u64) as usize as *const u8); (t27[j].as_mut_ptr().add(16) as *mut *const u8).write_unaligned(((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8); (t27[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x4_24); (t27[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28); (t27[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32); (t27[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(t30[j]); }
	for j in 0..8 { { res[j] = (((t27.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
	return res;
}

/// `clif_f16_end_of`.
#[inline]
pub(super) unsafe fn iedf631575d1eea6a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i20c1c2f647fdbb8d(l, lid0, live, x0, x1, x2);
	res = i82fb0a6a0a57f8c2(l, lid0, live, x0, x1, x2, t0);
	return res;
}

/// `runs_set`.
pub(super) unsafe fn iedffcc8985d70d1a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: u32, x3: R<4>) {
	let mut x4 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(472u32.wrapping_add(8u32.wrapping_mul(x2)) as u64);
	x4 = lda_u64(t0, live);
	let t1 = x0 + splat64(376u32.wrapping_add(x2) as u64);
	let t2 = lda_u8(t1, live);
	let t3 = Z2;
	let t4 = cne_r(t2, t3);
	let t5 = live & t4;
	{
		let t6 = splat(8u32);
		let t7 = t6 * x1;
		let t8: R<2> = lo(t7);
		let t9 = x4 + cat_w(t8, Z2);
		let t10 = x0 + t9;
		sta_u64(t10, t5, x3);
	}
	let t11 = live & !t4;
	{
		let t12: R<2> = lo(x3);
		let t13 = splat(4u32);
		let t14 = t13 * x1;
		let t15: R<2> = lo(t14);
		let t16 = x4 + cat_w(t15, Z2);
		let t17 = x0 + t16;
		sta_u32(t17, t11, t12);
	}
}

/// `delta_touch`.
#[inline]
pub(super) unsafe fn ieed7a9f8320a919b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1 = live & t0;
	{
		let t2 = splat(x1);
		let t3 = i1e5b5188ef48fa5e(l, lid0, t1, x0, t2);
	}
}

/// `consolidate_count_items_inner`.
pub(super) unsafe fn ief363944285ad31e(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i43cc84ada4f688c5(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `src_less`.
pub(super) unsafe fn ief4c7ec2dfb79888(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	x3 = i4106dc9d961d69ff(l, lid0, live, x0b, x0i, x1, x2);
	let t0 = splat(0i32 as u32);
	let t1: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x3[r]), vreinterpretq_s32_u32(t0[r]))));
	let t2 = ceq_r(x3, t0);
	let t3 = clt_r(x1, x2);
	let t4 = t2 & t3;
	res = t1 | t4;
	return res;
}

/// `atom_is`.
pub(super) unsafe fn ief9ab8021b58e043(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2b: *const u8, x2i: u32) -> R<2> {
	let mut x9: u32 = 0;
	let [mut x6, mut x7, mut x8] = [Z2; 3];
	let [mut x3, mut x4, mut x5] = [Z4; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = if0f44f51c8598e87(l, lid0, live, x0b, x0i, 88u32, 1u32);
	let t0 = eq64(x1, splat64(0u64));
	let mut t1 = Z4;
	let t2 = live & t0;
	let t3 = live & !t0;
	{
		let t4 = splat64(0u64);
		t1 = bsl_w(t2, t4, t1);
	}
	if any(&t3) {
		let t5 = x1 - splat64(1u64);
		let t6: R<4>;
		let t7 = bits(&t3);
		if t7.count_ones() <= 2 {
			let t8 = words4(t5);
			let mut t9 = [0u32; 16];
			let mut t10 = t7;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = splat64((t8[8 + j] as u64) << 32 | t8[j] as u64);
				let t12 = i3ef2e6037b3adfc2(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(16)), t11);
				t9[j] = vgetq_lane_u32::<0>(t12[0]);
				t9[8 + j] = vgetq_lane_u32::<0>(t12[2]);
			}
			t6 = regs4(t9);
		} else {
			t6 = i68321b031149ebd5(l, lid0, t3, x0b, x0i, t5);
		}
		t1 = bsl_w(t3, t6, t1);
	}
	x4 = t1;
	x5 = i68321b031149ebd5(l, lid0, live, x0b, x0i, x1);
	let t13 = iota(x2i);
	let t14 = ix_on(live, t13);
	x6 = ld_u32(x2b.wrapping_add(8u64 as usize) as *const u8, t14, 24);
	let mut t15 = live;
	loop {
		let t16 = i44a5e5a4a2c24335(l, lid0, t15, x2b, x2i, &mut x6, &mut x7);
		x8 = bsl_r(t15, t16, x8);
		let t17 = Z2;
		let t18 = cne_r(t16, t17);
		let t19 = splat(4294967295u32);
		let t20 = cne_r(x8, t19);
		let t21 = t18 & t20;
		t15 = t15 & t21;
		if !any(&t15) { break; }
		x9 = 0u32;
		let mut t22 = t15;
		loop {
			let t23 = splat(x9);
			let t24 = clt_r(t23, x8);
			t22 = t22 & t24;
			if !any(&t22) { break; }
			let t25 = ge64(x4, x5);
			let t26 = iota(x0i);
			let t27 = ix_on(t22, t26);
			let t28 = ld_u64(x0b as *const u8, t27, 16);
			let t29 = x3 + x4;
			let t30 = t28 + t29;
			let t31 = lda_u8(t30, t22);
			let t32: R<2> = R(core::array::from_fn(|r| vshlq_u32(x7[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))));
			let t33 = splat(255u32);
			let t34 = t32 & t33;
			let t35 = cne_r(t31, t34);
			let t36 = t25 | t35;
			let t37 = t22 & t36;
			{
				let t38 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t37, t38, res);
				live = live & !t37;
			}
			let t39 = t22 & live;
			let t40 = x9;
			x9 = x9.wrapping_add(1u32);
			let t41 = x4 + splat64(1u64);
			let t42 = x4;
			x4 = bsl_w(t39, t41, x4);
			t22 = t22 & live;
		}
		t15 = t15 & live;
	}
	if any(&live) {
		let t43 = Z2;
		let t44 = ceq_r(x8, t43);
		let t45 = eq64(x4, x5);
		let t46 = t44 & t45;
		res = bsl_r(live, t46, res);
		live = live & !live;
	}
	res
}

/// `merge_seal_items_n`.
#[inline]
pub(super) unsafe fn iefa17ee6a8d06f1b(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `clif_f16_start_stated`.
#[inline(never)]
pub(super) unsafe fn if02d94e405c39a60(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<2>) -> R<2> {
	let [mut x3, mut x5, mut x6, mut x12] = [Z2; 4];
	let [mut x4, mut x7, mut x8, mut x9, mut x10, mut x11] = [Z4; 6];
	let mut live = k;
	let mut res = Z2;
	x3 = R(core::array::from_fn(|r| vshlq_u32(x2[r], vnegq_s32(vdupq_n_s32((3u32 & 31) as i32)))));
	x4 = ic227eeac31c379bc(l, lid0, live, x0, &mut (*x1), x3);
	let t0 = splat(8u32);
	x5 = x3 * t0;
	x6 = x2 - x5;
	let t1 = Z2;
	let t2 = ceq_r(x6, t1);
	let t3 = live & t2;
	{
		let t4: R<2> = lo(x4);
		res = bsl_r(t3, t4, res);
		live = live & !t3;
	}
	if any(&live) {
		let t5 = i34c2528f203ceb3f(l, lid0, live, x0, &mut (*x1), 1u32);
		let t6 = splat(1u32);
		let t7 = ceq_r(t5, t6);
		let t8 = live & t7;
		if any(&t8) {
			let t9: R<2> = R(core::array::from_fn(|r| vshlq_u32(x5[r], vnegq_s32(vdupq_n_s32((10u32 & 31) as i32)))));
			let t10 = i27659de0b5698625(l, lid0, t8, x0, &mut (*x1), 2u32, t9);
			let t11 = splat(1023u32);
			let t12 = x5 & t11;
			x7 = i7156d73922a7b8ca(l, lid0, t8, x0, &mut (*x1), t10, t12, 8u32);
			let t13 = splat(7u32);
			let t14 = t13 - x6;
			let t15 = t14 * t0;
			let t16: R<2> = lo(t15);
			let t17 = shrv64(splat64(!0u64), t16);
			x8 = t17 & splat64(!255u64);
			x7 = x7 & x8;
			x9 = R(core::array::from_fn(|r| vmvnq_u32(x7[r])));
			let t18 = x9 & splat64(9187201950435737471u64);
			let t19 = t18 + splat64(9187201950435737471u64);
			let t20 = t19 | x9;
			let t21 = !t20;
			x10 = t21 & splat64(9259542123273814144u64);
			let t22 = x10 & x8;
			let t23 = eq64(t22, splat64(0u64));
			let t24 = t8 & t23;
			if any(&t24) {
				let t25 = x7 & splat64(71777214294589695u64);
				let t26 = shr64(x7, 8u64 as u32);
				let t27 = t26 & splat64(71777214294589695u64);
				let t28 = t25 + t27;
				x7 = bsl_w(t24, t28, x7);
				let t29 = x7 & splat64(281470681808895u64);
				let t30 = shr64(x7, 16u64 as u32);
				let t31 = t30 & splat64(281470681808895u64);
				let t32 = t29 + t31;
				x7 = bsl_w(t24, t32, x7);
				let t33 = splat(4294967295u32);
				let t34 = lo(x7) & t33;
				let t35 = shr64(x7, 32u64 as u32);
				let t36 = cat_w(t34, Z2) + t35;
				x7 = bsl_w(t24, t36, x7);
				let t37 = x4 + x7;
				let t38: R<2> = lo(t37);
				res = bsl_r(t24, t38, res);
				live = live & !t24;
			}
		}
		if any(&live) {
			x11 = x4;
			x12 = x5 + t6;
			let mut t39 = live;
			loop {
				let t40 = cle_r(x12, x2);
				t39 = t39 & t40;
				if !any(&t39) { break; }
				let t41 = iaf4f384d9e8f5e36(l, lid0, t39, x0, &mut (*x1), 1u32, x12);
				let t42 = x11 + t41;
				x11 = bsl_w(t39, t42, x11);
				let t43 = t39 & live;
				let t44 = x12 + t6;
				let t45 = x12;
				x12 = t44;
			}
			let t46: R<2> = lo(x11);
			res = bsl_r(live, t46, res);
			live = live & !live;
		}
	}
	res
}

/// `k0_pass_place_items_inner`.
pub(super) unsafe fn if03a8ad5ae104990(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i21435ef6c41af668(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `clif_rows_col`.
pub(super) unsafe fn if0453ac4a31baddb(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<4> {
	let [mut x4, mut x5] = [Z2; 2];
	let [mut x3, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13] = [Z4; 9];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x3 = splat64(0u64);
	x4 = Z2;
	x3 = x1;
	x4 = x2;
	let t0 = x3 + splat64(24u64);
	let t1 = x0 + t0;
	x5 = lda_u32(t1, live);
	x6 = sx64(x5);
	x7 = x3 + splat64(24u64);
	x8 = x7 & splat64(18446744073709551608u64);
	x9 = x6 * splat64(8u64);
	x10 = x8 + x9;
	x11 = cat_w(lo(x4), Z2);
	x12 = x11 * splat64(776u64);
	x13 = x10 + x12;
	res = x13;
	return res;
}

/// `clif_rows_width`.
pub(super) unsafe fn if0858e134b995513(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: u32) -> R<2> {
	let mut x4: u32 = 0;
	let mut x6 = Z2;
	let [mut x3, mut x5] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = splat64(0u64);
	x4 = 0u32;
	x3 = x1;
	x4 = x2;
	let t0 = splat(x4);
	x5 = if0453ac4a31baddb(l, lid0, live, x0, x3, t0);
	let t1 = x0 + x5;
	x6 = lda_u32(t1, live);
	res = x6;
	return res;
}

/// `ix_of`.
pub(super) unsafe fn if095d4b4a46fb21a(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>) -> [[u8; 200]; 8] {
	let mut x2 = [[0u8; 200]; 8];
	let mut live = k;
	let mut res: [[u8; 200]; 8] = [[0u8; 200]; 8];
	if !any(&live) { return res; }
	let t0 = ice2c6aa683adfae9(l, lid0, live, x0b, x0i);
	let t1 = words2(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(((t0.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(184)), ((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 184); } }
	let t2 = i7e9ddf756fd72bc6(l, lid0, live, x1);
	let t3 = iota(0u32);
	let t4 = words2(t3);
	stj_u32(live, t2, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(184u64 as usize) as *mut u8).add(t4[j] as usize * 200));
	let t5 = ix_on(live, t3);
	let t6 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(184u64 as usize) as *const u8, t5, 200);
	let t7 = if7097fcf22841b78(l, lid0, live, x1, t6);
	let t8 = words2(t3);
	stj_u32(live, t7, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(188u64 as usize) as *mut u8).add(t8[j] as usize * 200));
	let t9 = ix_on(live, t3);
	let t10 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(184u64 as usize) as *const u8, t9, 200);
	let t11 = splat(8u32);
	let t12 = t10 + t11;
	let t13: R<2> = lo(t12);
	let t14 = x1 + cat_w(t13, Z2);
	let t15 = lda_u32(t14, live);
	let t16 = words2(t3);
	stj_u32(live, t15, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(192u64 as usize) as *mut u8).add(t16[j] as usize * 200));
	let t17 = splat(1u32);
	let t18 = words2(t3);
	stj_u32(live, t17, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(196u64 as usize) as *mut u8).add(t18[j] as usize * 200));
	let mut t19 = live;
	loop {
		let t20 = ix_on(t19, t3);
		let t21 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(196u64 as usize) as *const u8, t20, 200);
		let t22 = ix_on(t19, t3);
		let t23 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(188u64 as usize) as *const u8, t22, 200);
		let t24 = clt_r(t21, t23);
		t19 = t19 & t24;
		if !any(&t19) { break; }
		let t25 = ix_on(t19, t3);
		let t26 = ld_u32((x2.as_mut_ptr() as *const u8).wrapping_add(196u64 as usize) as *const u8, t25, 200);
		let t27 = splat(2u32);
		let t28 = t26 * t27;
		let t29 = words2(t3);
		stj_u32(t19, t28, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(196u64 as usize) as *mut u8).add(t29[j] as usize * 200));
	}
	for j in 0..8 { { res[j] = (((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *const [u8; 200]).read_unaligned(); } }
	return res;
}

/// `ukl_min`.
pub(super) unsafe fn if09668606600aa7b(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = clt_r(x0, x1);
	let mut t1 = Z2;
	let t2 = live & t0;
	let t3 = live & !t0;
	{
		t1 = bsl_r(t2, x0, t1);
	}
	{
		t1 = bsl_r(t3, x1, t1);
	}
	res = t1;
	return res;
}

/// `merge_digests_inner`.
pub(super) unsafe fn if0a21333e60633f7(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t16 = iedefa7f9f3d1457f(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t17 = splat64(arg0 as usize as u64);
	let t18 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t19 = ia3e80698c8502d14(l, lid0, splat(u32::MAX), t17, t18);
	let t20 = iota(0u32);
	let t21 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t22 = ie013b1464237841f(l, lid0, splat(u32::MAX), t19, t21);
	let t23 = splat64(arg0 as usize as u64);
	let t24 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = ia3e80698c8502d14(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	let t26 = splat64(arg0 as usize as u64);
	let t27 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t28 = ia3e80698c8502d14(l, lid0, splat(u32::MAX), t26, t27);
	let t29 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t20, 40);
	let t30 = ice2c6aa683adfae9(l, lid0, splat(u32::MAX), t16.as_ptr() as *const u8, 0u32);
	let t31 = ld_u32((t30.as_ptr() as *const u8) as *const u8, t20, 184);
	let t32 = i85c279888c4e1613(l, lid0, splat(u32::MAX), t22.as_ptr() as *const u8, 0u32);
	let t33 = t31 * t32;
	let t34 = iabc79fb61febd41e(l, lid0, splat(u32::MAX), t28, t29, t33);
	ic1a194b360da8a0f(l, lid0, t16.as_ptr() as *const u8, 0u32, t22.as_ptr() as *const u8, 0u32, t34.as_ptr() as *const u8, 0u32, x13, x9, x10, arg8_x7);
}

/// `atoms_span`.
pub(super) unsafe fn if0f44f51c8598e87(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: u32, x2: u32) -> R<4> {
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 16);
	x3 = t2 + splat64(x1 as u64);
	let t3 = x3 & splat64(!(x2.wrapping_sub(1u32) as u64));
	let t4 = ix_on(live, t0);
	let t5 = ld_u64(x0b as *const u8, t4, 16);
	let t6 = t5 + x3;
	let t7 = lda_u32(t6, live);
	let t8 = sx64(t7);
	let t9 = t8 * splat64((x2 as i64) as u64);
	res = t3 + t9;
	return res;
}

/// `clif_rel_get`.
pub(super) unsafe fn if105b0ee6e2ca53f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: u64, x2: R<2>, x3: R<2>, x4: u64) -> R<4> {
	let mut x5: u64 = 0;
	let mut x8: u64 = 0;
	let mut x16: u64 = 0;
	let mut x41: u64 = 0;
	let [mut x6, mut x7, mut x12, mut x15, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x26, mut x27, mut x28, mut x29, mut x34, mut x35, mut x39, mut x40] = [Z2; 18];
	let [mut x9, mut x10, mut x11, mut x13, mut x14, mut x23, mut x24, mut x25, mut x30, mut x31, mut x32, mut x33, mut x36, mut x37, mut x38, mut x42, mut x43] = [Z4; 17];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x5 = 0u64;
	let t0 = Z2;
	x6 = t0;
	x7 = t0;
	x8 = 0u64;
	let t1 = splat64(0u64);
	x9 = t1;
	x10 = t1;
	x11 = t1;
	x12 = t0;
	x13 = t1;
	x5 = x1;
	x6 = x2;
	x7 = x3;
	x8 = x4;
	let t2 = x0 + splat64(x5.wrapping_add(144u64));
	x14 = lda_u64(t2, live);
	let t3 = ne64(x14, splat64(0u64));
	x15 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t3[r])));
	let t4 = splat(0i32 as u32);
	let t5 = cne_r(x15, t4);
	let t6 = live & t5;
	if any(&t6) {
		x16 = x5;
		x10 = splat64(x16);
		let mut t7 = t6;
		let mut t8 = Z2;
		loop {
			let t9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			t7 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t7[r], t8[r]), t9[r])));
			if !any(&t7) { break; }
			let mut t10 = Z2;
			let t11 = x10 + splat64(8u64);
			let t12 = x0 + t11;
			x17 = lda_u32(t12, t7);
			let t13 = x10 + splat64(144u64);
			let t14 = x0 + t13;
			x13 = lda_u64(t14, t7);
			let t15 = clt_r(x6, x17);
			x18 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t15[r])));
			let t16 = ne64(x13, splat64(0u64));
			x19 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t16[r])));
			let t17 = x18 & x19;
			x20 = R(core::array::from_fn(|r| vandq_u32(t17[r], vdupq_n_u32(255))));
			let t18 = cne_r(x20, t4);
			let t19 = t7 & t18;
			if any(&t19) {
				let t20 = x10 + splat64(4u64);
				let t21 = x0 + t20;
				x21 = lda_u32(t21, t19);
				let t22 = splat(64u32);
				x22 = x21 & t22;
				let t23 = cne_r(x22, t0);
				let mut t24 = Z4;
				let t25 = t19 & t23;
				let t26 = t19 & !t23;
				{
					let t27 = splat64(x8);
					t24 = bsl_w(t25, t27, t24);
				}
				{
					t24 = bsl_w(t26, x10, t24);
				}
				x23 = t24;
				x24 = x23 + x13;
				let t28 = x10 + splat64(152u64);
				let t29 = x0 + t28;
				x25 = lda_u64(t29, t19);
				let t30 = x10 + splat64(160u64);
				let t31 = x0 + t30;
				x26 = lda_u32(t31, t19);
				let t32 = ne64(x25, splat64(0u64));
				x27 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t32[r])));
				let t33 = clt_r(x6, x26);
				x28 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t33[r])));
				let t34 = x27 & x28;
				x29 = R(core::array::from_fn(|r| vandq_u32(t34[r], vdupq_n_u32(255))));
				x30 = x10 + x25;
				let t35 = cne_r(x29, t4);
				let mut t36 = Z4;
				let t37 = t19 & t35;
				let t38 = t19 & !t35;
				{
					t36 = bsl_w(t37, x30, t36);
				}
				{
					t36 = bsl_w(t38, x24, t36);
				}
				x31 = t36;
				x32 = x31;
				x10 = bsl_w(t19, x32, x10);
				t10 = t10 | t19;
			}
			let t39 = t7 & !t18;
			if any(&t39) {
				x33 = x10;
				x34 = x17;
				x11 = bsl_w(t39, x33, x11);
				x12 = bsl_r(t39, x34, x12);
				t8 = t8 | t39;
			}
		}
		x35 = x6 - x12;
		x36 = x11 + splat64(40u64);
		x37 = i735ffd71a8536684(l, lid0, t6, x0, x36, x35, x7);
		x38 = x37;
		x9 = bsl_w(t6, x38, x9);
	}
	let t40 = live & !t5;
	if any(&t40) {
		let t41 = x0 + splat64(x5.wrapping_add(8u64));
		x39 = lda_u32(t41, t40);
		x40 = x6 - x39;
		x41 = x5.wrapping_add(40u64);
		let t42 = splat64(x41);
		x42 = i735ffd71a8536684(l, lid0, t40, x0, t42, x40, x7);
		x43 = x42;
		x9 = bsl_w(t40, x43, x9);
	}
	res = x9;
	return res;
}

/// `rel_create`.
pub(super) unsafe fn if1c89bf2609d897b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, arg5: *const u8, x2: u32, x3: &mut [R<2>; 16], x4: R<2>, x5: R<2>, x6: R<2>) -> R<2> {
	let mut x9: u32 = 0;
	let [mut x7, mut x8, mut x10] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(1u32);
	let t1 = x4 + t0;
	let t2 = splat(776u32);
	let t3 = t1 * t2;
	let t4 = splat(256u32);
	x7 = t4 + t3;
	let t5 = splat(64u32);
	x8 = i9768c76b245be2e4(l, lid0, live, arg5, x2, x7, t5);
	let t6 = splat(4294967295u32);
	let t7 = ceq_r(x8, t6);
	let t8 = live & t7;
	{
		res = bsl_r(t8, t6, res);
		live = live & !t8;
	}
	if any(&live) {
		x9 = 0u32;
		loop {
			let t9 = splat(x9);
			let t10 = clt_r(t9, x7);
			let t11 = t10 & live;
			if !any(&t11) { break; }
			let t12 = splat(x9);
			let t13 = x8 + t12;
			let t14: R<2> = lo(t13);
			let t15 = x0 + cat_w(t14, Z2);
			let t16 = splat64(0u64);
			sta_u64(t15, live, t16);
			x9 = x9.wrapping_add(8u32);
		}
		let t17 = Z2;
		let t18 = x8 + t17;
		let t19: R<2> = lo(t18);
		let t20 = x0 + cat_w(t19, Z2);
		sta_u32(t20, live, x4);
		let t21 = splat(208u32);
		let t22 = x8 + t21;
		let t23: R<2> = lo(t22);
		let t24 = x0 + cat_w(t23, Z2);
		sta_u32(t24, live, t6);
		let t25 = ceq_r(x5, t6);
		let mut t26 = Z2;
		let t27 = live & t25;
		let t28 = live & !t25;
		{
			t26 = bsl_r(t27, t17, t26);
		}
		{
			t26 = bsl_r(t28, x5, t26);
		}
		let t29: R<2> = R(core::array::from_fn(|r| vandq_u32(t26[r], vdupq_n_u32(65535))));
		let t30: R<2> = lo(x8);
		let t31 = x0 + cat_w(t30, Z2);
		let t32 = t31 + splat64(16u64);
		sta_u16(t32, live, t29);
		let t33 = ceq_r(x5, t6);
		let mut t34 = Z2;
		let t35 = live & t33;
		let t36 = live & !t33;
		{
			t34 = bsl_r(t35, t17, t34);
		}
		{
			t34 = bsl_r(t36, t0, t34);
		}
		let t37 = splat(32u32);
		let t38 = x8 + t37;
		let t39: R<2> = lo(t38);
		let t40 = x0 + cat_w(t39, Z2);
		sta_u32(t40, live, t34);
		let t41 = splat(40u32);
		let t42 = x8 + t41;
		let t43 = x8 + t4;
		let t44 = i66a0ee5af13893a2(l, lid0, live, x6);
		ie8dbfec99de2da5c(l, lid0, live, x0, t42, t43, &mut (*x3), x4, t44);
		x10 = t17;
		x10 = splat(4u32);
		let t45 = splat(72u32);
		let t46 = x8 + t45;
		let t47 = x8 + t4;
		let t48 = x4 * t2;
		let t49 = t47 + t48;
		i17dea64837486ef8(l, lid0, live, x0, t46, t49, &mut x10, t0, 6u32);
		res = bsl_r(live, x8, res);
		live = live & !live;
	}
	res
}

/// `cache_is_key`.
pub(super) unsafe fn if1f04a7064ca33ed(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<4>) -> R<2> {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2> = lo(x1);
	let t1 = x0 + cat_w(t0, Z2);
	let t2 = lda_u32(t1, live);
	let t3 = cne_r(t2, x2);
	let t4 = splat(4u32);
	let t5 = x1 + t4;
	let t6: R<2> = lo(t5);
	let t7 = x0 + cat_w(t6, Z2);
	let t8 = lda_u32(t7, live);
	let t9 = cne_r(t8, x3);
	let t10 = t3 | t9;
	let t11 = t10 & live;
	if any(&t11) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	x5 = 0u32;
	let mut t12 = live;
	loop {
		let t13 = splat(x5);
		let t14 = clt_r(t13, x3);
		t12 = t12 & t14;
		if !any(&t12) { break; }
		let t15 = i3f58c4cdc71b408e(l, lid0, t12, x0, x1, x5);
		let t16 = x4 + splat64((x5 as u64).wrapping_mul(4u64));
		let t17 = lda_u32(t16, t12);
		let t18 = cne_r(t15, t17);
		let t19 = t18 & t12;
		if any(&t19) {
			let t20 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t12, t20, res);
			live = live & !t12;
		}
		let t21 = t12 & live;
		let t22 = x5;
		x5 = x5.wrapping_add(1u32);
		t12 = t12 & live;
	}
	if any(&live) {
		let t23 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t23, res);
		return res;
	}
	res
}

/// `atoms_of`.
pub(super) unsafe fn if27bf974fa23f35c(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> [[u8; 16]; 8] {
	let [mut x1_0, mut x1_8] = [Z4; 2];
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	if !any(&live) { return res; }
	x1_0 = splat64((0usize as *const u8) as usize as u64);
	let t0 = addrs_w(x1_0, live);
	x1_8 = splat64(0u64);
	x1_0 = x0;
	let t1 = addrs_w(x1_0, live);
	let t2 = x0 + splat64(40u64);
	x1_8 = lda_u64(t2, live);
	let mut t3 = [[0u8; 16]; 8];
	let t4 = words4(x1_0);
	let t5 = words4(x1_8);
	for j in 0..8 { (t3[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t4[8 + j] as u64) << 32 | t4[j] as u64) as usize as *const u8); (t3[j].as_mut_ptr().add(8) as *mut u64).write_unaligned((t5[8 + j] as u64) << 32 | t5[j] as u64); }
	for j in 0..8 { { res[j] = (((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `merge_rowsout_items_n`.
pub(super) unsafe fn if31b054d180bf6c0(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i8054ef426f3d5374(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = splat64(arg0 as usize as u64);
	let t2 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i85bc70d2d1fc67db(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 40);
	let t7 = ie013b1464237841f(l, lid0, live, t3, t6);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i85bc70d2d1fc67db(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	let t11 = ie237a1a96c1a4737(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let mut t12 = Z2;
	let t13 = live & t11;
	let t14 = live & !t11;
	{
		let t15 = Z2;
		t12 = bsl_r(t13, t15, t12);
	}
	if any(&t14) {
		let t16 = i64061235876550ca(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t17 = i57cae44a7d4446b8(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t18 = ix_on(t14, t4);
		let t19 = ld_u32((t17.as_ptr() as *const u8) as *const u8, t18, 184);
		let t20 = i85c279888c4e1613(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t21 = t19 * t20;
		let t22: R<2>;
		let t23 = bits(&t14);
		if t23.count_ones() <= 2 {
			let t24 = words2(t16);
			let t25 = words2(t21);
			let mut t26 = [0u32; 8];
			let mut t27 = t23;
			while t27 != 0 {
				let j = t27.trailing_zeros() as usize;
				t27 &= t27 - 1;
				let t28 = splat(t24[j]);
				let t29 = splat(t25[j]);
				let t30 = i82ac3939e193989a(l, lid0, splat(u32::MAX), t28, t29);
				t26[j] = vgetq_lane_u32::<0>(t30[0]);
			}
			t22 = regs2(t26);
		} else {
			t22 = i82ac3939e193989a(l, lid0, t14, t16, t21);
		}
		t12 = bsl_r(t14, t22, t12);
	}
	res = t12;
	return res;
}

/// `k0_nodes`.
pub(super) unsafe fn if3346008455946a2(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: R<4>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = t0 * x2;
	let t2 = splat(3u32);
	let t3 = t1 + t2;
	let t4 = t0 * t3;
	let t5 = splat(352u32);
	let t6 = t5 + t4;
	let t7: R<2> = lo(t6);
	let t8 = x1 + cat_w(t7, Z2);
	let t9 = lda_u64(t8, live);
	let t10: R<2> = lo(t9);
	let t11 = splat64(arg0 as usize as u64);
	let t12 = i85bc70d2d1fc67db(l, lid0, live, t11, t10);
	let t13 = t12 + splat64(328u64);
	let t14 = lda_u64(t13, live);
	res = lo(t14);
	return res;
}

/// `merge_passes_inner`.
pub(super) unsafe fn if447ccf9609265a2(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x7, mut x9, mut x11_16, mut x11_20] = [Z2; 4];
	let [mut x12, mut x11_0] = [Z4; 2];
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
		let t10 = iedefa7f9f3d1457f(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = ia3e80698c8502d14(l, lid0, live, t11, t12);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t15, 40);
		let t17 = ie013b1464237841f(l, lid0, live, t13, t16);
		let t18 = ix_on(live, t14);
		x11_0 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t18, 64);
		let t19 = addrs_w(x11_0, live);
		let t20 = ix_on(live, t14);
		x11_16 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(16) as *const u8, t20, 64);
		let t21 = ix_on(live, t14);
		x11_20 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(20) as *const u8, t21, 64);
		let t22 = splat64(arg0 as usize as u64);
		let t23 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = ia3e80698c8502d14(l, lid0, live, t22, t23);
		let t24 = addrs_w(x12, live);
		let t25 = ix_on(live, t14);
		let t26 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t25, 40);
		i2a2463f8f4e7a661(l, lid0, live, t10.as_ptr() as *const u8, 0u32, x11_0, 12u32, x11_0, x11_16, x11_20, t26, x9);
	}
}

/// `sk_decode_in`.
pub(super) unsafe fn if45ac2c94d20cf75(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>, x3: R<2>, x4: bool) -> R<2> {
	let mut x5 = [[0u8; 24]; 8];
	let mut x16 = [[0u8; 24]; 8];
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u64 = 0;
	let mut x17: u64 = 0;
	let mut x19: u64 = 0;
	let mut x22: u64 = 0;
	let mut x6 = Z2;
	let [mut x9, mut x12, mut x14, mut x15, mut x18, mut x20, mut x21, mut x23] = [Z4; 8];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = words2(live);
	for j in 0..8 { if t0[j] != 0 { core::ptr::write_bytes(((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 0, 24); } }
	let t1 = iota(0u32);
	let t2 = words2(t1);
	stj_u64(live, x1, |j| ((x5.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 24));
	let t3 = words2(t1);
	stj_u32(live, x2, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(8) as *mut u8).add(t3[j] as usize * 24));
	let t4 = words2(t1);
	stj_u32(live, x3, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(12) as *mut u8).add(t4[j] as usize * 24));
	let t5 = splat(if 1i32 != 0 { 1 } else { 0 });
	let t6 = words2(t1);
	stj_u8(live, t5, |j| ((x5.as_mut_ptr() as *const u8).wrapping_add(16) as *mut u8).add(t6[j] as usize * 24));
	let t7 = i3e4ad8d6b67ffdc0(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
	let t8 = splat(1u32);
	let t9 = cne_r(t7, t8);
	let t10 = t9 & live;
	if any(&t10) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	x6 = i3e4ad8d6b67ffdc0(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
	i6eb3ab090d767fc8(l, lid0, live, x0);
	let t11 = i98c6d415438699b0(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
	sta_u64(x0, live, t11);
	x7 = 0u32;
	loop {
		if !(x7 < 256u32) { break; }
		let t12 = i3e4ad8d6b67ffdc0(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
		let t13 = x0 + splat64(80u64);
		let t14 = t13 + splat64(x7 as u64);
		sta_u8(t14, live, t12);
		let t15 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	x8 = 0u32;
	loop {
		if !(x8 < 256u32) { break; }
		let t16 = i98c6d415438699b0(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
		let t17 = icd685fd906a1fa87(l, lid0, live, t16);
		let t18: R<2> = lo(t17);
		let t19 = x0 + splat64(336u64);
		let t20 = t19 + splat64((x8 as u64).wrapping_mul(4u64));
		sta_u32(t20, live, t18);
		let t21 = x8;
		x8 = x8.wrapping_add(1u32);
	}
	x9 = i98c6d415438699b0(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
	let t22 = ix_on(live, t1);
	let t23 = ld_u8((x5.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t22, 24);
	let t24: R<2> = R(core::array::from_fn(|r| vceqzq_u32(t23[r])));
	let t25 = t24 & live;
	if any(&t25) {
		res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	let t26 = Z2;
	let t27 = ceq_r(x6, t26);
	let t28 = t27 & live;
	if any(&t28) {
		let t29 = lt64(splat64(64u64), x9);
		let t30 = t29 & live;
		if any(&t30) {
			res = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			return res;
		}
		x10 = 0u32;
		loop {
			let t31 = lt64(splat64(x10 as u64), x9);
			let t32 = t31 & live;
			if !any(&t32) { break; }
			let t33 = i98c6d415438699b0(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
			let t34 = icd685fd906a1fa87(l, lid0, live, t33);
			let t35 = x0 + splat64(1360u64);
			let t36 = t35 + splat64((x10 as u64).wrapping_mul(16u64));
			let t37 = t36 + splat64(0u64.wrapping_mul(8u64));
			sta_u64(t37, live, t34);
			let t38 = i98c6d415438699b0(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
			let t39 = x0 + splat64(1360u64);
			let t40 = t39 + splat64((x10 as u64).wrapping_mul(16u64));
			let t41 = t40 + splat64(1u64.wrapping_mul(8u64));
			sta_u64(t41, live, t38);
			let t42 = x0 + splat64(16u64);
			let t43 = splat64(x10.wrapping_add(1u32) as u64);
			sta_u64(t42, live, t43);
			let t44 = x10;
			x10 = x10.wrapping_add(1u32);
		}
	} else {
		let t45 = ceq_r(x6, t8);
		let t46 = t45 & live;
		if any(&t46) {
			let t47 = i98c6d415438699b0(l, lid0, live, x5.as_mut_ptr() as *const u8, 0u32);
			let t48 = icd685fd906a1fa87(l, lid0, live, t47);
			let t49 = x0 + splat64(24u64);
			sta_u64(t49, live, t48);
			if !(x4) {
				x11 = 0u32;
				loop {
					if !(x11 < 4096u32) { break; }
					let t50 = x0 + splat64(2384u64);
					let t51 = t50 + splat64((x11 as u64).wrapping_mul(4u64));
					sta_u32(t51, live, t26);
					let t52 = x11;
					x11 = x11.wrapping_add(1u32);
				}
			}
			let t53 = x0 + splat64(40u64);
			let t54 = splat64(0u64);
			sta_u64(t53, live, t54);
			let t55 = x0 + splat64(32u64);
			sta_u64(t55, live, t54);
			x12 = t54;
			x13 = 0u64;
			let mut t56 = live;
			loop {
				let t57 = lt64(splat64(x13), x9);
				t56 = t56 & t57;
				if !any(&t56) { break; }
				x14 = i98c6d415438699b0(l, lid0, t56, x5.as_mut_ptr() as *const u8, 0u32);
				x12 = x12 + x14;
				let t58 = eq64(x14, splat64(0u64));
				let t59: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x13 > 0u64 { u32::MAX } else { 0 }), t58[r])));
				let t60 = ge64(x12, splat64(4096u64));
				let t61 = t59 | t60;
				let t62 = t61 & t56;
				if any(&t62) {
					let t63 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t56, t63, res);
					live = live & !t56;
				}
				let t64 = t56 & live;
				if any(&t64) {
					x15 = i98c6d415438699b0(l, lid0, t56, x5.as_mut_ptr() as *const u8, 0u32);
					let t65: R<2> = lo(x15);
					let t66 = x0 + splat64(2384u64);
					let t67 = x12 * splat64(4u64);
					let t68 = t66 + t67;
					sta_u32(t68, t56, t65);
					let t69 = x0 + splat64(32u64);
					let t70 = lda_u64(t69, t56);
					let t71 = t70;
					let t72 = t70 + splat64(1u64);
					sta_u64(t69, t56, t72);
					let t73 = x0 + splat64(40u64);
					let t74 = lda_u64(t73, t56);
					let t75 = x15 * x15;
					let t76 = t74 + t75;
					sta_u64(t73, t56, t76);
				}
				let t77 = t56 & live;
				let t78 = x13;
				x13 = x13.wrapping_add(1u64);
				t56 = t56 & live;
			}
			if any(&live) {
				let t79 = x0 + splat64(8u64);
				let t80 = splat64(1u64);
				sta_u64(t79, live, t80);
				let t81 = x0 + splat64(16u64);
				let t82 = splat64(18446744073709551615u64);
				sta_u64(t81, live, t82);
			}
		} else {
			let t83 = splat(2u32);
			let t84 = ceq_r(x6, t83);
			let t85 = t84 & live;
			if any(&t85) {
				let t86 = words2(live);
				for j in 0..8 { if t86[j] != 0 { core::ptr::copy(((x5.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)), ((x16.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *mut u8, 24); } }
				x17 = 0u64;
				let mut t87 = live;
				loop {
					let t88 = lt64(splat64(x17), x9);
					t87 = t87 & t88;
					if !any(&t87) { break; }
					x18 = i98c6d415438699b0(l, lid0, t87, x5.as_mut_ptr() as *const u8, 0u32);
					let t89 = i98c6d415438699b0(l, lid0, t87, x5.as_mut_ptr() as *const u8, 0u32);
					let t90 = ica40f2af5d38ade3(l, lid0, t87, x18);
					let t91 = !t90;
					let t92 = t91 & t87;
					if any(&t92) {
						let t93 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(t87, t93, res);
						live = live & !t87;
					}
					let t94 = t87 & live;
					let t95 = x17;
					x17 = x17.wrapping_add(1u64);
					t87 = t87 & live;
				}
				if any(&live) {
					let t96 = lt64(splat64(1024u64), x9);
					let t97 = ix_on(live, t1);
					let t98 = ld_u8((x5.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t97, 24);
					let t99: R<2> = R(core::array::from_fn(|r| vceqzq_u32(t98[r])));
					let t100 = t96 | t99;
					let t101 = t100 & live;
					if any(&t101) {
						let t102 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(live, t102, res);
						return res;
					}
					i588d315592b8772c(l, lid0, live, x0);
					x19 = 0u64;
					loop {
						let t103 = lt64(splat64(x19), x9);
						let t104 = t103 & live;
						if !any(&t104) { break; }
						x20 = i98c6d415438699b0(l, lid0, live, x16.as_mut_ptr() as *const u8, 0u32);
						let t105 = i98c6d415438699b0(l, lid0, live, x16.as_mut_ptr() as *const u8, 0u32);
						i255d4ad9ce79d6e5(l, lid0, live, x0, x20, t105);
						let t106 = x19;
						x19 = x19.wrapping_add(1u64);
					}
				}
			} else {
				let t107 = splat(3u32);
				let t108 = ceq_r(x6, t107);
				let t109 = t108 & live;
				if any(&t109) {
					if !(x4) {
						iebaad2b65e66b48b(l, lid0, live, x0);
					}
					x21 = splat64(0u64);
					x22 = 0u64;
					let mut t110 = live;
					loop {
						let t111 = lt64(splat64(x22), x9);
						t110 = t110 & t111;
						if !any(&t110) { break; }
						x23 = i98c6d415438699b0(l, lid0, t110, x5.as_mut_ptr() as *const u8, 0u32);
						x21 = x21 + x23;
						let t112 = eq64(x23, splat64(0u64));
						let t113: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x22 > 0u64 { u32::MAX } else { 0 }), t112[r])));
						let t114 = ge64(x21, splat64(8192u64));
						let t115 = t113 | t114;
						let t116 = t115 & t110;
						if any(&t116) {
							let t117 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							res = bsl_r(t110, t117, res);
							live = live & !t110;
						}
						let t118 = t110 & live;
						if any(&t118) {
							let t119 = i98c6d415438699b0(l, lid0, t110, x5.as_mut_ptr() as *const u8, 0u32);
							let t120: R<2> = lo(t119);
							let t121 = x0 + splat64(51536u64);
							let t122 = x21 * splat64(4u64);
							let t123 = t121 + t122;
							sta_u32(t123, t110, t120);
						}
						let t124 = t110 & live;
						let t125 = x22;
						x22 = x22.wrapping_add(1u64);
						t110 = t110 & live;
					}
					if any(&live) {
						let t126 = x0 + splat64(8u64);
						let t127 = splat64(3u64);
						sta_u64(t126, live, t127);
						let t128 = x0 + splat64(16u64);
						let t129 = splat64(18446744073709551615u64);
						sta_u64(t128, live, t129);
					}
				} else {
					let t130 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(live, t130, res);
					return res;
				}
			}
		}
	}
	if any(&live) {
		let t131 = ix_on(live, t1);
		let t132 = ld_u8((x5.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t131, 24);
		let t133 = ix_on(live, t1);
		let t134 = ld_u32((x5.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t133, 24);
		let t135 = ceq_r(t134, x3);
		let t136 = tst_r(t132, t132);
		let t137 = t136 & t135;
		res = bsl_r(live, t137, res);
		return res;
	}
	res
}

/// `clif_f16_first_child`.
pub(super) unsafe fn if4abea60e297efbc(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = ib0678de897f35600(l, lid0, live, x0, &mut (*x1), x2);
	let t1 = splat(1u32);
	let t2 = cgt_r(t0, t1);
	let mut t3 = Z2;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		let t6 = x2 + t1;
		t3 = bsl_r(t4, t6, t3);
	}
	{
		let t7 = splat(4294967295u32);
		t3 = bsl_r(t5, t7, t3);
	}
	res = t3;
	return res;
}

/// `rr_string`.
pub(super) unsafe fn if4d58f04a2202c0a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2b: *const u8, x2i: u32) -> R<2> {
	let mut x4_16: bool = false;
	let mut x4_17: u8 = 0;
	let mut x4_18: u16 = 0;
	let mut x4_20: u32 = 0;
	let [mut x3_8, mut x4_8, mut x3_12, mut x4_12] = [Z2; 4];
	let [mut x3_0, mut x4_0] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = ie3d34ad9004e7a4a(l, lid0, live, x0, x1);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x3_0 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t2, 24);
	let t3 = addrs_w(x3_0, live);
	let t4 = ix_on(live, t1);
	x3_8 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t4, 24);
	let t5 = ix_on(live, t1);
	x3_12 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(12) as *const u8, t5, 24);
	let t6 = i3cf1675c2f2643a6(l, lid0, live, x0, x1);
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
		let t31 = iota(x2i);
		let t32 = words2(t31);
		stj_u64(live, x4_0, |j| (x2b as *mut u8).add(t32[j] as usize * 56));
		let t33 = words2(t31);
		stj_u32(live, x4_8, |j| (x2b.wrapping_add(8) as *mut u8).add(t33[j] as usize * 56));
		let t34 = words2(t31);
		stj_u32(live, x4_12, |j| (x2b.wrapping_add(12) as *mut u8).add(t34[j] as usize * 56));
		let t35 = splat(if x4_16 { 1 } else { 0 });
		let t36 = words2(t31);
		stj_u8(live, t35, |j| (x2b.wrapping_add(16) as *mut u8).add(t36[j] as usize * 56));
		let t37 = splat(x4_17 as u32);
		let t38 = words2(t31);
		stj_u8(live, t37, |j| (x2b.wrapping_add(17) as *mut u8).add(t38[j] as usize * 56));
		let t39 = splat(x4_18 as u32);
		let t40 = words2(t31);
		stj_u16(live, t39, |j| (x2b.wrapping_add(18) as *mut u8).add(t40[j] as usize * 56));
		let t41 = splat(x4_20);
		let t42 = words2(t31);
		stj_u32(live, t41, |j| (x2b.wrapping_add(20) as *mut u8).add(t42[j] as usize * 56));
		let mut t43 = [[0u8; 24]; 8];
		let t44 = words4(x4_0);
		let t45 = words2(x4_8);
		let t46 = words2(x4_12);
		for j in 0..8 { (t43[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t44[8 + j] as u64) << 32 | t44[j] as u64) as usize as *const u8); (t43[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t45[j]); (t43[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t46[j]); (t43[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x4_16); (t43[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x4_17); (t43[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x4_18); (t43[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x4_20); }
		let t47 = i6ca2d50e1632541e(l, lid0, live, t43.as_ptr() as *const u8, 0u32);
		res = bsl_r(live, t47, res);
		live = live & !live;
	}
	res
}

/// `clif_col_sealed`.
#[inline(never)]
pub(super) unsafe fn if4f0d908b534f61c(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<4> {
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
	let t20 = live & t19;
	if any(&t20) {
		x34 = x8;
		x10 = bsl_w(t20, x34, x10);
	}
	let t21 = live & !t19;
	if any(&t21) {
		let t22 = x3 + splat64(48u64);
		let t23 = x0 + t22;
		x35 = lda_u32(t23, t21);
		x36 = sx64(x35);
		x37 = x3 + splat64(48u64);
		x38 = x37 & splat64(18446744073709551608u64);
		x39 = x36 * splat64(8u64);
		x11 = x38 + x39;
		let t24 = splat(1u32);
		let t25 = ceq_r(x6, t24);
		x40 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t25[r])));
		let t26 = cne_r(x40, t12);
		let t27 = t21 & t26;
		if any(&t27) {
			x41 = x5 * x7;
			x42 = shr64(x41, 6u64 as u32);
			let t28 = lo(x41) & t8;
			x43 = cat_w(lo(t28), Z2);
			x44 = shl64(x42, 3u64 as u32);
			x45 = x11 + x44;
			let t29 = x0 + x45;
			x46 = lda_u64(t29, t27);
			let t30 = x45 + splat64(8u64);
			let t31 = x0 + t30;
			x47 = lda_u64(t31, t27);
			let t32: R<2> = lo(x43);
			let t33 = t32 & t8;
			let t34: R<2> = lo(t33);
			x48 = shrv64(x46, t34);
			x49 = shl64(x47, 1u64 as u32);
			x50 = splat64(63u64) - x43;
			let t35: R<2> = lo(x50);
			let t36 = t35 & t8;
			let t37: R<2> = lo(t36);
			x51 = shlv64(x49, t37);
			x52 = x48 | x51;
			x53 = x52 & x9;
			x54 = x8 + x53;
			x55 = x54;
			x12 = bsl_w(t27, x55, x12);
		}
		let t38 = t21 & !t26;
		if any(&t38) {
			let t39 = splat(3u32);
			let t40 = ceq_r(x6, t39);
			x56 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t40[r])));
			let t41 = cne_r(x56, t12);
			let t42 = t38 & t41;
			if any(&t42) {
				let t43 = x3 + splat64(32u64);
				let t44 = x0 + t43;
				x57 = lda_u64(t44, t42);
				let t45 = x3 + splat64(40u64);
				let t46 = x0 + t45;
				x14 = lda_u64(t46, t42);
				x58 = sar64(x57, 16i64 as u32);
				let t47 = splat(65535u32);
				let t48 = lo(x57) & t47;
				x59 = cat_w(lo(t48), Z2);
				x60 = x5 * x58;
				x61 = x5 * x59;
				x62 = shr64(x61, 16u64 as u32);
				x15 = x60 + x62;
				let t49 = eq64(x7, splat64(0u64));
				x63 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t49[r])));
				x16 = x5 * x7;
				let t50 = cne_r(x63, t12);
				let t51 = t42 & t50;
				{
					x64 = 0u64;
					x65 = x64;
					let t52 = splat64(x65);
					x17 = bsl_w(t51, t52, x17);
				}
				let t53 = t42 & !t50;
				{
					x66 = shr64(x16, 6u64 as u32);
					let t54 = lo(x16) & t8;
					x67 = cat_w(lo(t54), Z2);
					x68 = shl64(x66, 3u64 as u32);
					x69 = x11 + x68;
					let t55 = x0 + x69;
					x70 = lda_u64(t55, t53);
					let t56 = x69 + splat64(8u64);
					let t57 = x0 + t56;
					x71 = lda_u64(t57, t53);
					let t58: R<2> = lo(x67);
					let t59 = t58 & t8;
					let t60: R<2> = lo(t59);
					x72 = shrv64(x70, t60);
					x73 = shl64(x71, 1u64 as u32);
					x74 = splat64(63u64) - x67;
					let t61: R<2> = lo(x74);
					let t62 = t61 & t8;
					let t63: R<2> = lo(t62);
					x75 = shlv64(x73, t63);
					x76 = x72 | x75;
					x77 = x76 & x9;
					x78 = x77;
					x17 = bsl_w(t53, x78, x17);
				}
				x79 = x8 + x15;
				x80 = x79 + x14;
				x81 = x80 + x17;
				x82 = x81;
				x13 = bsl_w(t42, x82, x13);
			}
			let t64 = t38 & !t41;
			if any(&t64) {
				let t65 = splat(2u32);
				let t66 = ceq_r(x6, t65);
				x83 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t66[r])));
				let t67 = cne_r(x83, t12);
				let t68 = t64 & t67;
				if any(&t68) {
					let t69 = x3 + splat64(12u64);
					let t70 = x0 + t69;
					x84 = lda_u32(t70, t68);
					x19 = cat_w(lo(x84), Z2);
					x85 = 1u64;
					let t71: R<2> = lo(x19);
					let t72 = t71 & t8;
					let t73: R<2> = lo(t72);
					x86 = shlv64(splat64(x85), t73);
					x87 = x86 + splat64(18446744073709551615u64);
					let t74 = ge64(x19, splat64(64u64));
					x88 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t74[r])));
					x89 = 18446744073709551615u64;
					let t75 = cne_r(x88, t12);
					let mut t76 = Z4;
					let t77 = t68 & t75;
					let t78 = t68 & !t75;
					{
						let t79 = splat64(x89);
						t76 = bsl_w(t77, t79, t76);
					}
					{
						t76 = bsl_w(t78, x87, t76);
					}
					x20 = t76;
					let t80 = x3 + splat64(16u64);
					let t81 = x0 + t80;
					x90 = lda_u32(t81, t68);
					x91 = cat_w(lo(x90), Z2);
					let t82 = x3 + splat64(56u64);
					let t83 = x0 + t82;
					x92 = lda_u32(t83, t68);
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
					let mut t84 = t68;
					let mut t85 = Z2;
					loop {
						let t86 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						t84 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t84[r], t85[r]), t86[r])));
						if !any(&t84) { break; }
						let mut t87 = Z2;
						x25 = x23 - x22;
						let t88 = lt64(splat64(1u64), x25);
						x100 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t88[r])));
						let t89 = cne_r(x100, t12);
						let t90 = t84 & t89;
						if any(&t90) {
							x101 = shr64(x25, 1u64 as u32);
							x102 = x22 + x101;
							x103 = x102 * x19;
							x104 = shr64(x103, 6u64 as u32);
							let t91 = lo(x103) & t8;
							x105 = cat_w(lo(t91), Z2);
							x106 = shl64(x104, 3u64 as u32);
							x107 = x21 + x106;
							let t92 = x0 + x107;
							x108 = lda_u64(t92, t90);
							let t93 = x107 + splat64(8u64);
							let t94 = x0 + t93;
							x109 = lda_u64(t94, t90);
							let t95: R<2> = lo(x105);
							let t96 = t95 & t8;
							let t97: R<2> = lo(t96);
							x110 = shrv64(x108, t97);
							x111 = shl64(x109, 1u64 as u32);
							x112 = splat64(63u64) - x105;
							let t98: R<2> = lo(x112);
							let t99 = t98 & t8;
							let t100: R<2> = lo(t99);
							x113 = shlv64(x111, t100);
							x114 = x110 | x113;
							x115 = x114 & x20;
							let t101 = ge64(x5, x115);
							x116 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t101[r])));
							let t102 = cne_r(x116, t12);
							let mut t103 = Z4;
							let t104 = t90 & t102;
							let t105 = t90 & !t102;
							{
								t103 = bsl_w(t104, x102, t103);
							}
							{
								t103 = bsl_w(t105, x22, t103);
							}
							x117 = t103;
							let t106 = cne_r(x116, t12);
							let mut t107 = Z4;
							let t108 = t90 & t106;
							let t109 = t90 & !t106;
							{
								t107 = bsl_w(t108, x23, t107);
							}
							{
								t107 = bsl_w(t109, x102, t107);
							}
							x118 = t107;
							x119 = x117;
							x120 = x118;
							x22 = bsl_w(t90, x119, x22);
							x23 = bsl_w(t90, x120, x23);
							t87 = t87 | t90;
						}
						let t110 = t84 & !t89;
						if any(&t110) {
							x121 = x22;
							x24 = bsl_w(t110, x121, x24);
							t85 = t85 | t110;
						}
					}
					x122 = x24 * x7;
					x123 = shr64(x122, 6u64 as u32);
					let t111 = lo(x122) & t8;
					x124 = cat_w(lo(t111), Z2);
					x125 = shl64(x123, 3u64 as u32);
					x126 = x11 + x125;
					let t112 = x0 + x126;
					x127 = lda_u64(t112, t68);
					let t113 = x126 + splat64(8u64);
					let t114 = x0 + t113;
					x128 = lda_u64(t114, t68);
					let t115: R<2> = lo(x124);
					let t116 = t115 & t8;
					let t117: R<2> = lo(t116);
					x129 = shrv64(x127, t117);
					x130 = shl64(x128, 1u64 as u32);
					x131 = splat64(63u64) - x124;
					let t118: R<2> = lo(x131);
					let t119 = t118 & t8;
					let t120: R<2> = lo(t119);
					x132 = shlv64(x130, t120);
					x133 = x129 | x132;
					x134 = x133 & x9;
					x135 = x8 + x134;
					x136 = x135;
					x18 = bsl_w(t68, x136, x18);
				}
				let t121 = t64 & !t67;
				if any(&t121) {
					let t122 = splat(5u32);
					let t123 = ceq_r(x6, t122);
					x137 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t123[r])));
					let t124 = cne_r(x137, t12);
					let t125 = t121 & t124;
					{
						let t126 = x3 + splat64(12u64);
						let t127 = x0 + t126;
						x138 = lda_u32(t127, t125);
						x139 = cat_w(lo(x138), Z2);
						x140 = 1u64;
						let t128: R<2> = lo(x139);
						let t129 = t128 & t8;
						let t130: R<2> = lo(t129);
						x141 = shlv64(splat64(x140), t130);
						x142 = x141 + splat64(18446744073709551615u64);
						let t131 = ge64(x139, splat64(64u64));
						x143 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t131[r])));
						x144 = 18446744073709551615u64;
						let t132 = cne_r(x143, t12);
						let mut t133 = Z4;
						let t134 = t125 & t132;
						let t135 = t125 & !t132;
						{
							let t136 = splat64(x144);
							t133 = bsl_w(t134, t136, t133);
						}
						{
							t133 = bsl_w(t135, x142, t133);
						}
						x145 = t133;
						x146 = x5 * x139;
						x147 = shr64(x146, 6u64 as u32);
						let t137 = lo(x146) & t8;
						x148 = cat_w(lo(t137), Z2);
						x149 = shl64(x147, 3u64 as u32);
						x150 = x11 + x149;
						let t138 = x0 + x150;
						x151 = lda_u64(t138, t125);
						let t139 = x150 + splat64(8u64);
						let t140 = x0 + t139;
						x152 = lda_u64(t140, t125);
						let t141: R<2> = lo(x148);
						let t142 = t141 & t8;
						let t143: R<2> = lo(t142);
						x153 = shrv64(x151, t143);
						x154 = shl64(x152, 1u64 as u32);
						x155 = splat64(63u64) - x148;
						let t144: R<2> = lo(x155);
						let t145 = t144 & t8;
						let t146: R<2> = lo(t145);
						x156 = shlv64(x154, t146);
						x157 = x153 | x156;
						x158 = x157 & x145;
						let t147 = x3 + splat64(56u64);
						let t148 = x0 + t147;
						x159 = lda_u32(t148, t125);
						x160 = sx64(x159);
						x161 = x3 + splat64(56u64);
						x162 = x161 & splat64(18446744073709551608u64);
						x163 = x160 * splat64(8u64);
						x164 = x162 + x163;
						x165 = x158 * x7;
						x166 = shr64(x165, 6u64 as u32);
						let t149 = lo(x165) & t8;
						x167 = cat_w(lo(t149), Z2);
						x168 = shl64(x166, 3u64 as u32);
						x169 = x164 + x168;
						let t150 = x0 + x169;
						x170 = lda_u64(t150, t125);
						let t151 = x169 + splat64(8u64);
						let t152 = x0 + t151;
						x171 = lda_u64(t152, t125);
						let t153: R<2> = lo(x167);
						let t154 = t153 & t8;
						let t155: R<2> = lo(t154);
						x172 = shrv64(x170, t155);
						x173 = shl64(x171, 1u64 as u32);
						x174 = splat64(63u64) - x167;
						let t156: R<2> = lo(x174);
						let t157 = t156 & t8;
						let t158: R<2> = lo(t157);
						x175 = shlv64(x173, t158);
						x176 = x172 | x175;
						x177 = x176 & x9;
						x178 = x8 + x177;
						x179 = x178;
						x26 = bsl_w(t125, x179, x26);
					}
					let t159 = t121 & !t124;
					{
						let t160 = x3 + splat64(12u64);
						let t161 = x0 + t160;
						x180 = lda_u32(t161, t159);
						x181 = cat_w(lo(x180), Z2);
						x182 = 1u64;
						let t162: R<2> = lo(x181);
						let t163 = t162 & t8;
						let t164: R<2> = lo(t163);
						x183 = shlv64(splat64(x182), t164);
						x184 = x183 + splat64(18446744073709551615u64);
						let t165 = ge64(x181, splat64(64u64));
						x185 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t165[r])));
						x186 = 18446744073709551615u64;
						let t166 = cne_r(x185, t12);
						let mut t167 = Z4;
						let t168 = t159 & t166;
						let t169 = t159 & !t166;
						{
							let t170 = splat64(x186);
							t167 = bsl_w(t168, t170, t167);
						}
						{
							t167 = bsl_w(t169, x184, t167);
						}
						x187 = t167;
						let t171 = x3 + splat64(16u64);
						let t172 = x0 + t171;
						x188 = lda_u32(t172, t159);
						x189 = cat_w(lo(x188), Z2);
						let t173 = x3 + splat64(56u64);
						let t174 = x0 + t173;
						x190 = lda_u32(t174, t159);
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
						let t175 = lo(x202) & t8;
						x204 = cat_w(lo(t175), Z2);
						x205 = shl64(x203, 3u64 as u32);
						x206 = x195 + x205;
						let t176 = x0 + x206;
						x207 = lda_u64(t176, t159);
						let t177 = x206 + splat64(8u64);
						let t178 = x0 + t177;
						x208 = lda_u64(t178, t159);
						let t179: R<2> = lo(x204);
						let t180 = t179 & t8;
						let t181: R<2> = lo(t180);
						x209 = shrv64(x207, t181);
						x210 = shl64(x208, 1u64 as u32);
						x211 = splat64(63u64) - x204;
						let t182: R<2> = lo(x211);
						let t183 = t182 & t8;
						let t184: R<2> = lo(t183);
						x212 = shlv64(x210, t184);
						x213 = x209 | x212;
						x214 = x213 & x9;
						x215 = x201 * x181;
						x216 = x200 + x215;
						x217 = shr64(x216, 6u64 as u32);
						let t185 = lo(x216) & t8;
						x218 = cat_w(lo(t185), Z2);
						x219 = shl64(x217, 3u64 as u32);
						x220 = x195 + x219;
						let t186 = x0 + x220;
						x221 = lda_u64(t186, t159);
						let t187 = x220 + splat64(8u64);
						let t188 = x0 + t187;
						x222 = lda_u64(t188, t159);
						let t189: R<2> = lo(x218);
						let t190 = t189 & t8;
						let t191: R<2> = lo(t190);
						x223 = shrv64(x221, t191);
						x224 = shl64(x222, 1u64 as u32);
						x225 = splat64(63u64) - x218;
						let t192: R<2> = lo(x225);
						let t193 = t192 & t8;
						let t194: R<2> = lo(t193);
						x226 = shlv64(x224, t194);
						x227 = x223 | x226;
						x228 = x227 & x187;
						let t195 = splat(127u32);
						let t196 = lo(x228) & t195;
						x229 = cat_w(lo(t196), Z2);
						x230 = shr64(x228, 7u64 as u32);
						let t197 = lo(x5) & t195;
						x231 = cat_w(lo(t197), Z2);
						x232 = x231 * x229;
						x233 = x230 + x232;
						x234 = 1u64;
						let t198: R<2> = lo(x229);
						let t199 = t198 & t8;
						let t200: R<2> = lo(t199);
						x235 = shlv64(splat64(x234), t200);
						x236 = x235 + splat64(18446744073709551615u64);
						let t201 = ge64(x229, splat64(64u64));
						x237 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t201[r])));
						x238 = 18446744073709551615u64;
						let t202 = cne_r(x237, t12);
						let mut t203 = Z4;
						let t204 = t159 & t202;
						let t205 = t159 & !t202;
						{
							let t206 = splat64(x238);
							t203 = bsl_w(t204, t206, t203);
						}
						{
							t203 = bsl_w(t205, x236, t203);
						}
						x239 = t203;
						x240 = shr64(x233, 6u64 as u32);
						let t207 = lo(x233) & t8;
						x241 = cat_w(lo(t207), Z2);
						x242 = shl64(x240, 3u64 as u32);
						x243 = x11 + x242;
						let t208 = x0 + x243;
						x244 = lda_u64(t208, t159);
						let t209 = x243 + splat64(8u64);
						let t210 = x0 + t209;
						x245 = lda_u64(t210, t159);
						let t211: R<2> = lo(x241);
						let t212 = t211 & t8;
						let t213: R<2> = lo(t212);
						x246 = shrv64(x244, t213);
						x247 = shl64(x245, 1u64 as u32);
						x248 = splat64(63u64) - x241;
						let t214: R<2> = lo(x248);
						let t215 = t214 & t8;
						let t216: R<2> = lo(t215);
						x249 = shlv64(x247, t216);
						x250 = x246 | x249;
						x251 = x250 & x239;
						x252 = x8 + x214;
						x253 = x252 + x251;
						x254 = x253;
						x26 = bsl_w(t159, x254, x26);
					}
					x255 = x26;
					x18 = bsl_w(t121, x255, x18);
				}
				x256 = x18;
				x13 = bsl_w(t64, x256, x13);
			}
			x257 = x13;
			x12 = bsl_w(t38, x257, x12);
		}
		x258 = x12;
		x10 = bsl_w(t21, x258, x10);
	}
	res = x10;
	return res;
}

/// `sk_cell`.
pub(super) unsafe fn if539e22d375b85b3(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat(32u32);
	let t1 = x0 * t0;
	let t2: u32;
	if ((x1) < (32u32)) {
		t2 = x1;
	} else {
		t2 = 32u32;
	}
	let t3 = splat(t2);
	let t4 = t1 + t3;
	let t5 = splat(1u32);
	res = t4 - t5;
	return res;
}

/// `merge_ranges_items_n`.
pub(super) unsafe fn if5c83d832ef742cb(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i8054ef426f3d5374(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = splat64(arg0 as usize as u64);
	let t2 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i85bc70d2d1fc67db(l, lid0, live, t1, t2);
	let t4 = iota(0u32);
	let t5 = ix_on(live, t4);
	let t6 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t5, 40);
	let t7 = ie013b1464237841f(l, lid0, live, t3, t6);
	let t8 = splat64(arg0 as usize as u64);
	let t9 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i85bc70d2d1fc67db(l, lid0, live, t8, t9);
	let t10 = addrs_w(x8, live);
	let t11 = ie237a1a96c1a4737(l, lid0, live, t7.as_ptr() as *const u8, 0u32);
	let mut t12 = Z2;
	let t13 = live & t11;
	let t14 = live & !t11;
	{
		let t15 = Z2;
		t12 = bsl_r(t13, t15, t12);
	}
	if any(&t14) {
		let t16 = i44320737b8ba6a8a(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t17 = splat(8u32);
		let t18 = t16 + t17;
		let t19 = i57cae44a7d4446b8(l, lid0, t14, t0.as_ptr() as *const u8, 0u32);
		let t20 = ix_on(t14, t4);
		let t21 = ld_u32((t19.as_ptr() as *const u8) as *const u8, t20, 184);
		let t22 = i85c279888c4e1613(l, lid0, t14, t7.as_ptr() as *const u8, 0u32);
		let t23 = t21 * t22;
		let t24: R<2>;
		let t25 = bits(&t14);
		if t25.count_ones() <= 2 {
			let t26 = words2(t18);
			let t27 = words2(t23);
			let mut t28 = [0u32; 8];
			let mut t29 = t25;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = splat(t26[j]);
				let t31 = splat(t27[j]);
				let t32 = i82ac3939e193989a(l, lid0, splat(u32::MAX), t30, t31);
				t28[j] = vgetq_lane_u32::<0>(t32[0]);
			}
			t24 = regs2(t28);
		} else {
			t24 = i82ac3939e193989a(l, lid0, t14, t18, t23);
		}
		t12 = bsl_r(t14, t24, t12);
	}
	res = t12;
	return res;
}

/// `phase_pscan`.
pub(super) unsafe fn if6124757c1fcd85f(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1: R<4>, x2: u32, x3: u32, arg8: *const u8, arg5: *const u8) {
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x6, mut x7, mut x10, mut x11_0, mut x11_4] = [Z2; 5];
	let mut live = splat(u32::MAX);
	x6 = i64061235876550ca(l, lid0, splat(u32::MAX), x0b, x0i);
	let t0 = Z2;
	x7 = t0;
	x8 = 0u32;
	loop {
		let t1 = splat(x8);
		let t2 = clt_r(t1, x6);
		if !any(&t2) { break; }
		x9 = x2.wrapping_add(x8);
		let t3 = iota(x9);
		let t4 = clt_r(t3, x6);
		let mut t5 = Z2;
		let t6 = !t4;
		if any(&t4) {
			let t7 = iota(x0i);
			let t8 = ix_on(t4, t7);
			let t9 = ld_u64(x0b as *const u8, t8, 64);
			let t10 = ix_on(t4, t7);
			let t11 = ld_u32(x0b.wrapping_add(52u64 as usize) as *const u8, t10, 64);
			let t12: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t13 = t11 + t12;
			let t14: R<2> = lo(t13);
			let t15 = t9 + cat_w(t14, Z2);
			let t16 = lda_u32(t15, t4);
			t5 = bsl_r(t4, t16, t5);
		}
		{
			t5 = bsl_r(t6, t0, t5);
		}
		x10 = t5;
		let t17 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), x10, x2, x3, arg8);
		let t18 = iota(0u32);
		x11_0 = ld_u32((t17.as_ptr() as *const u8) as *const u8, t18, 8);
		x11_4 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(4) as *const u8, t18, 8);
		let t19 = clt_r(t3, x6);
		if any(&t19) {
			let t20 = cne_r(x10, t0);
			let t21 = t19 & t20;
			if any(&t21) {
				let t22 = iota(x0i);
				let t23 = ix_on(t21, t22);
				let t24 = ld_u64(x0b as *const u8, t23, 64);
				let t25 = ix_on(t21, t22);
				let t26 = ld_u32(x0b.wrapping_add(56u64 as usize) as *const u8, t25, 64);
				let t27 = x7 + x11_0;
				let t28 = splat(4u32);
				let t29 = t28 * t27;
				let t30 = t26 + t29;
				let t31: R<2> = lo(t30);
				let t32 = t24 + cat_w(t31, Z2);
				sta_u32(t32, t21, t3);
			}
			let t33 = x7 + x11_0;
			let t34 = t33 + x10;
			let t35 = splat(1u32);
			let t36 = t34 - t35;
			let t37 = iota(x0i);
			let t38 = ix_on(t19, t37);
			let t39 = ld_u64(x0b as *const u8, t38, 64);
			let t40 = ix_on(t19, t37);
			let t41 = ld_u32(x0b.wrapping_add(24u64 as usize) as *const u8, t40, 64);
			let t42: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t43 = t41 + t42;
			let t44: R<2> = lo(t43);
			let t45 = t39 + cat_w(t44, Z2);
			sta_u32(t45, t19, t36);
		}
		x7 = x7 + x11_4;
		x8 = x8.wrapping_add(x3);
	}
	if (((x2) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x2) as u64) || ((0u32) as u64) > ((x2) as u64 + 7))) {
		return;
	} else {
		let t46 = iota(x2);
		let t47 = cne_r(t46, t0);
		let t48 = live & t47;
		{
			live = live & !t48;
		}
		if any(&live) {
			let t49 = iota(x0i);
			let t50 = ix_on(live, t49);
			let t51 = ld_u64(x0b as *const u8, t50, 64);
			let t52 = ix_on(live, t49);
			let t53 = ld_u32(x0b.wrapping_add(56u64 as usize) as *const u8, t52, 64);
			let t54 = splat(4u32);
			let t55 = t54 * x7;
			let t56 = t53 + t55;
			let t57: R<2> = lo(t56);
			let t58 = t51 + cat_w(t57, Z2);
			sta_u32(t58, live, x6);
			let t59 = ix_on(live, t49);
			let t60 = ld_u64(x0b as *const u8, t59, 64);
			let t61 = t60 + splat64(20u64);
			sta_u32(t61, live, x7);
			let t62 = ib5943c7806a6750c(l, lid0, live, x1);
			let t63 = i8e0083b918851b97(l, lid0, live, x1, arg5, 1u32, t62, x7);
		}
	}
}

/// `ukl_sg_shuffle_up`.
pub(super) unsafe fn if6a0d53e184e9146(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: u32) -> R<2> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = bits(&live);
	let t1 = words2(x0);
	let t2 = splat(x1);
	let t3 = words2(t2);
	let mut t4 = [0u32; 8];
	for j in 0..8 { let v: u32 = match (j as usize).checked_sub(t3[j] as usize) { Some(s) if (t0 >> s) & 1 != 0 => t1[s], Some(_) if !true => 0, _ => t1[j] }; t4[j] = v; }
	x2 = regs2(t4);
	let t5 = iota(lid0);
	let t6 = splat(x1);
	let t7 = cge_r(t5, t6);
	let mut t8 = Z2;
	let t9 = live & t7;
	let t10 = live & !t7;
	{
		t8 = bsl_r(t9, x2, t8);
	}
	{
		t8 = bsl_r(t10, x0, t8);
	}
	res = t8;
	return res;
}

/// `rel_own_len`.
pub(super) unsafe fn if7097fcf22841b78(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(40u32);
	let t1 = x1 + t0;
	let t2 = Z2;
	let t3 = t1 + t2;
	let t4: R<2> = lo(t3);
	let t5 = x0 + cat_w(t4, Z2);
	res = lda_u32(t5, live);
	return res;
}

/// `docs_of_docs_of_items_n`.
#[inline]
pub(super) unsafe fn if71d5b67cf53d272(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `doc_of`.
pub(super) unsafe fn if8296ff75c7aad60(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, arg1: *const u8, arg2: *const u8) -> [[u8; 168]; 8] {
	let mut x3_0: u64 = 0;
	let mut x3_16: u64 = 0;
	let mut live = k;
	let mut res: [[u8; 168]; 8] = [[0u8; 168]; 8];
	if !any(&live) { return res; }
	x3_0 = (arg2 as *const u64).read_unaligned();
	x3_16 = (arg2.wrapping_add(16) as *const u64).read_unaligned();
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat((arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = ia3e80698c8502d14(l, lid0, live, t0, t1);
	let t3 = splat64(arg0 as usize as u64);
	let t4 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = ia3e80698c8502d14(l, lid0, live, t3, t4);
	let t6 = splat64(arg0 as usize as u64);
	let t7 = splat((arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t8 = ia3e80698c8502d14(l, lid0, live, t6, t7);
	let t9 = splat64(arg0 as usize as u64);
	let t10 = splat((arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t11 = ia3e80698c8502d14(l, lid0, live, t9, t10);
	let t12 = splat64(x3_0);
	let t13 = splat64(x3_16);
	let t14 = i4c8fadfa41542ed9(l, lid0, live, t2, t12, t5, t13, t8, t11);
	for j in 0..8 { { res[j] = (((t14.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168)) as *const [u8; 168]).read_unaligned(); } }
	return res;
}

/// `cache_index_one`.
pub(super) unsafe fn if9361c2061f3f1df(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) {
	let mut x5: [R<2>; 4] = [Z2; 4];
	let mut x6: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x7] = [Z2; 4];
	let mut live = k;
	if !any(&live) { return; }
	x2 = i664deaf38b72b8fe(l, lid0, live, x0);
	x3 = idaceecb81b4f4f0d(l, lid0, live, x0);
	let t0 = splat(4u32);
	let t1 = x1 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	x4 = lda_u32(t3, live);
	x6 = 0u32;
	loop {
		if !(x6 < 4u32) { break; }
		let t4 = i3f58c4cdc71b408e(l, lid0, live, x0, x1, x6);
		let t5 = (x6 as u64).wrapping_mul(4u64) as usize / 4;
		x5[t5] = bsl_r(live, t4, x5[t5]);
		let t6 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	let t7: R<2> = lo(x1);
	let t8 = x0 + cat_w(t7, Z2);
	let t9 = lda_u32(t8, live);
	let t10 = i92b8cb5a55573a52(l, lid0, live, t9, x4, &mut x5);
	let t11 = splat(1u32);
	let t12 = x2 - t11;
	x7 = t10 & t12;
	let mut t13 = live;
	loop {
		let t14 = bits(&t13);
		if t14.count_ones() <= 2 {
			let mut t15 = t14;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = words4(x0);
				let mut x0_j: *const u8 = ((t16[8 + j] as u64) << 32 | t16[j] as u64) as usize as *const u8;
				let t17 = words2(x2);
				let mut x2_j: u32 = t17[j];
				let t18 = words2(x3);
				let mut x3_j: u32 = t18[j];
				let t19 = words2(x7);
				let mut x7_j: u32 = t19[j];
				loop {
					if !((x0_j.wrapping_add((x3_j.wrapping_add(4u32.wrapping_mul(x7_j)) as u64) as usize) as *const u32).read_unaligned() != 0u32) { break; }
					x7_j = x7_j.wrapping_add(1u32) & x2_j.wrapping_sub(1u32);
				}
				let mut t20 = words2(x7);
				t20[j] = x7_j as u32;
				x7 = regs2(t20);
			}
			break;
		}
		let t21 = t0 * x7;
		let t22 = x3 + t21;
		let t23: R<2> = lo(t22);
		let t24 = x0 + cat_w(t23, Z2);
		let t25 = lda_u32(t24, t13);
		let t26 = Z2;
		let t27 = cne_r(t25, t26);
		t13 = t13 & t27;
		if !any(&t13) { break; }
		let t28 = x7 + t11;
		let t29 = x2 - t11;
		let t30 = t28 & t29;
		x7 = bsl_r(t13, t30, x7);
	}
	let t31 = t0 * x7;
	let t32 = x3 + t31;
	let t33: R<2> = lo(t32);
	let t34 = x0 + cat_w(t33, Z2);
	sta_u32(t34, live, x1);
	let t35 = x0 + splat64(368u64);
	let t36 = lda_u64(t35, live);
	let t37 = t36 + splat64(1u64);
	let t38 = x0 + splat64(368u64);
	sta_u64(t38, live, t37);
}

/// `merge_seal_items_inner`.
pub(super) unsafe fn ifad56235bb6d36ad(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					t6 = iefa17ee6a8d06f1b(l, lid0, live, arg0, t7, t8, x3, t9, t10);
				} else {
					t6 = 0u32;
				}
				let t11 = splat(t6);
				i6f5cf80dd2ffc61f(l, lid0, live, x8, x3, t11);
				let t12 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			i39f04e20a4b5c70e(l, lid0, live, arg5, x3);
		}
	}
}

/// `clif_f16_view`.
#[inline]
pub(super) unsafe fn ifae9b95e5cbf8944(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: &mut [R<4>; 21], x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = (x2.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize;
	res = *((*x1)[t0 / 8].as_mut_ptr().add((t0 % 8 / 4) * 2) as *mut R<2>);
	return res;
}

/// `semi_change_semi_items_n`.
#[inline]
pub(super) unsafe fn ifbc28ab93f782049(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `layer_get`.
pub(super) unsafe fn ifc2a40900fa1a2f6(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(56u64);
	let t1 = lda_u64(t0, live);
	ieed7a9f8320a919b(l, lid0, live, t1, 1u32);
	let t2 = lda_u64(x0, live);
	res = i10bbd5460fca6469(l, lid0, live, t2, x1, x2);
	return res;
}

/// `order_seal_items_n`.
pub(super) unsafe fn ifc54318637938f63(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> R<2> {
	let mut x6_120 = Z2;
	let mut x7 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i0ae43ebfef2b5ed9(l, lid0, live, arg0, x1, x2);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	let t3 = ld_u8((t0.as_ptr() as *const u8).wrapping_add(120) as *const u8, t2, 128);
	x6_120 = tst_r(t3, t3);
	let t4 = splat64(arg0 as usize as u64);
	let t5 = splat((x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = i85bc70d2d1fc67db(l, lid0, live, t4, t5);
	let t6 = addrs_w(x7, live);
	let mut t7 = Z2;
	let t8 = live & x6_120;
	let t9 = live & !x6_120;
	{
		let t10 = Z2;
		t7 = bsl_r(t8, t10, t7);
	}
	{
		let t11 = splat(1u32);
		t7 = bsl_r(t9, t11, t7);
	}
	res = t7;
	return res;
}

/// `rr_sym_text`.
#[inline]
pub(super) unsafe fn ifcc8e73c2f3f0142(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 25], x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i3d1da6b21d3d2044(l, lid0, live, &mut (*x0), x1);
	let t1 = (*x0)[2] + t0;
	res = lda_u32(t1, live);
	return res;
}

/// `part_of`.
pub(super) unsafe fn ifd04a1058f1d8cea(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>) -> R<4> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 40);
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
		let t21 = i3d1ce76389f87e89(l, lid0, t8, x0b, x0i, t20, x3);
		t6 = bsl_w(t8, t21, t6);
	}
	res = t6;
	return res;
}

/// `atom_is`.
pub(super) unsafe fn ifd3d36bedc978f1c(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<4>, x2b: *const u8, x2i: u32) -> R<2> {
	let mut x9: u32 = 0;
	let [mut x6, mut x7, mut x8] = [Z2; 3];
	let [mut x3, mut x4, mut x5] = [Z4; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = if0f44f51c8598e87(l, lid0, live, x0b, x0i, 88u32, 1u32);
	let t0 = eq64(x1, splat64(0u64));
	let mut t1 = Z4;
	let t2 = live & t0;
	let t3 = live & !t0;
	{
		let t4 = splat64(0u64);
		t1 = bsl_w(t2, t4, t1);
	}
	if any(&t3) {
		let t5 = x1 - splat64(1u64);
		let t6: R<4>;
		let t7 = bits(&t3);
		if t7.count_ones() <= 2 {
			let t8 = words4(t5);
			let mut t9 = [0u32; 16];
			let mut t10 = t7;
			while t10 != 0 {
				let j = t10.trailing_zeros() as usize;
				t10 &= t10 - 1;
				let t11 = splat64((t8[8 + j] as u64) << 32 | t8[j] as u64);
				let t12 = i3ef2e6037b3adfc2(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(16)), t11);
				t9[j] = vgetq_lane_u32::<0>(t12[0]);
				t9[8 + j] = vgetq_lane_u32::<0>(t12[2]);
			}
			t6 = regs4(t9);
		} else {
			t6 = i68321b031149ebd5(l, lid0, t3, x0b, x0i, t5);
		}
		t1 = bsl_w(t3, t6, t1);
	}
	x4 = t1;
	x5 = i68321b031149ebd5(l, lid0, live, x0b, x0i, x1);
	let t13 = iota(x2i);
	let t14 = ix_on(live, t13);
	x6 = ld_u32(x2b.wrapping_add(8u64 as usize) as *const u8, t14, 56);
	let mut t15 = live;
	loop {
		let t16 = ia89d061b1b891f53(l, lid0, t15, x2b, x2i, &mut x6, &mut x7);
		x8 = bsl_r(t15, t16, x8);
		let t17 = Z2;
		let t18 = cne_r(t16, t17);
		let t19 = splat(4294967295u32);
		let t20 = cne_r(x8, t19);
		let t21 = t18 & t20;
		t15 = t15 & t21;
		if !any(&t15) { break; }
		x9 = 0u32;
		let mut t22 = t15;
		loop {
			let t23 = splat(x9);
			let t24 = clt_r(t23, x8);
			t22 = t22 & t24;
			if !any(&t22) { break; }
			let t25 = ge64(x4, x5);
			let t26 = iota(x0i);
			let t27 = ix_on(t22, t26);
			let t28 = ld_u64(x0b as *const u8, t27, 16);
			let t29 = x3 + x4;
			let t30 = t28 + t29;
			let t31 = lda_u8(t30, t22);
			let t32: R<2> = R(core::array::from_fn(|r| vshlq_u32(x7[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))));
			let t33 = splat(255u32);
			let t34 = t32 & t33;
			let t35 = cne_r(t31, t34);
			let t36 = t25 | t35;
			let t37 = t22 & t36;
			{
				let t38 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t37, t38, res);
				live = live & !t37;
			}
			let t39 = t22 & live;
			let t40 = x9;
			x9 = x9.wrapping_add(1u32);
			let t41 = x4 + splat64(1u64);
			let t42 = x4;
			x4 = bsl_w(t39, t41, x4);
			t22 = t22 & live;
		}
		t15 = t15 & live;
	}
	if any(&live) {
		let t43 = Z2;
		let t44 = ceq_r(x8, t43);
		let t45 = eq64(x4, x5);
		let t46 = t44 & t45;
		res = bsl_r(live, t46, res);
		live = live & !live;
	}
	res
}

/// `rr_extra`.
#[inline]
pub(super) unsafe fn ifd904db136616135(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i77bc69b4eb9a8c28(l, lid0, live, x0, x1);
	let t1 = splat(2147483648u32);
	let t2 = t0 & t1;
	let t3 = Z2;
	res = cne_r(t2, t3);
	return res;
}

/// `merge_places_inner`.
pub(super) unsafe fn ifd9e8aee6912d291(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x7, mut x9, mut x14] = [Z2; 3];
	let mut x12 = Z4;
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
		let t10 = iedefa7f9f3d1457f(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t11 = splat64(arg0 as usize as u64);
		let t12 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = ia3e80698c8502d14(l, lid0, live, t11, t12);
		let t14 = iota(0u32);
		let t15 = ix_on(live, t14);
		let t16 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t15, 40);
		let t17 = ie013b1464237841f(l, lid0, live, t13, t16);
		let t18 = splat64(arg0 as usize as u64);
		let t19 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = ia3e80698c8502d14(l, lid0, live, t18, t19);
		let t20 = addrs_w(x12, live);
		let t21 = splat64(arg0 as usize as u64);
		let t22 = splat((arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t23 = ia3e80698c8502d14(l, lid0, live, t21, t22);
		let t24 = ix_on(live, t14);
		let t25 = ld_u32((t10.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t24, 40);
		let t26 = ice2c6aa683adfae9(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t27 = ix_on(live, t14);
		let t28 = ld_u32((t26.as_ptr() as *const u8) as *const u8, t27, 184);
		let t29 = i85c279888c4e1613(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t30 = t28 * t29;
		let t31 = iabc79fb61febd41e(l, lid0, live, t23, t25, t30);
		let t32 = ix_on(live, t14);
		let t33 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t32, 64);
		let t34 = ix_on(live, t14);
		let t35 = ld_u32((t31.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t34, 40);
		let t36 = ix_on(live, t14);
		let t37 = ld_u32((t31.as_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t36, 40);
		let t38 = splat(32u32);
		x14 = i7b686d80dd133358(l, lid0, live, t33, t38, t35, t37);
		let t39 = i64061235876550ca(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t40 = clt_r(x9, t39);
		let t41 = live & t40;
		if any(&t41) {
			i01f0c41fb42b23bd(l, lid0, t41, t10.as_ptr() as *const u8, 0u32, t17.as_ptr() as *const u8, 0u32, x12, x9);
		}
		let t42 = ice2c6aa683adfae9(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t43 = ix_on(live, t14);
		let t44 = ld_u32((t42.as_ptr() as *const u8) as *const u8, t43, 184);
		let t45 = i85c279888c4e1613(l, lid0, live, t17.as_ptr() as *const u8, 0u32);
		let t46 = t44 * t45;
		let t47 = clt_r(x9, t46);
		let t48 = live & t47;
		if any(&t48) {
			let t49 = if095d4b4a46fb21a(l, lid0, t48, t10.as_ptr() as *const u8, 0u32, x12);
			i74c9ca4d95b8b2f3(l, lid0, t48, x12, t31.as_ptr() as *const u8, 0u32, t49.as_ptr() as *const u8, 0u32, x14, x9);
		}
		let t50 = ice2c6aa683adfae9(l, lid0, live, t10.as_ptr() as *const u8, 0u32);
		let t51 = ix_on(live, t14);
		let t52 = ld_u32((t50.as_ptr() as *const u8) as *const u8, t51, 184);
		let t53 = if095d4b4a46fb21a(l, lid0, live, t10.as_ptr() as *const u8, 0u32, x12);
		let t54 = ix_on(live, t14);
		let t55 = ld_u32((t53.as_ptr() as *const u8).wrapping_add(196u64 as usize) as *const u8, t54, 200);
		let t56 = splat(1u32);
		let t57 = t55 + t56;
		let t58 = t52 * t57;
		let t59 = clt_r(x9, t58);
		let t60 = live & t59;
		if any(&t60) {
			let t61 = if095d4b4a46fb21a(l, lid0, t60, t10.as_ptr() as *const u8, 0u32, x12);
			ib14df1659986a7f1(l, lid0, t60, x12, t31.as_ptr() as *const u8, 0u32, t61.as_ptr() as *const u8, 0u32, x14, x9);
		}
	}
}

/// `sk_rho`.
pub(super) unsafe fn ifdc090c5cd4618af(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> u32 {
	let mut x2: u32 = 0;
	let mut x1 = Z4;
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = shl64(x0, 8u64 as u32);
	x1 = t0 | splat64(128u64);
	x2 = 0u32;
	loop {
		let t1 = x1 & splat64(9223372036854775808u64);
		let t2 = eq64(t1, splat64(0u64));
		let t3 = t2 & live;
		if !any(&t3) { break; }
		x1 = shl64(x1, 1u64 as u32);
		let t4 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = x2.wrapping_add(1u32);
	return res;
}

/// `runs_claim`.
pub(super) unsafe fn ifdd8b38b53c3bef1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let [mut x2, mut x3] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(332u64);
	x2 = lda_u32(t0, live);
	let t1 = x0 + splat64(336u64);
	x3 = i1e5b5188ef48fa5e(l, lid0, live, t1, x1);
	let t2 = x3 + x1;
	let t3 = cgt_r(t2, x2);
	let t4 = live & t3;
	if any(&t4) {
		let t5 = x0 + splat64(340u64);
		let t6 = x3 + x1;
		let t7 = cgt_r(x3, x2);
		let mut t8 = Z2;
		let t9 = t4 & t7;
		let t10 = t4 & !t7;
		{
			t8 = bsl_r(t9, x3, t8);
		}
		{
			t8 = bsl_r(t10, x2, t8);
		}
		let t11 = t6 - t8;
		let t12 = i1e5b5188ef48fa5e(l, lid0, t4, t5, t11);
		let t13 = splat(4294967295u32);
		res = bsl_r(t4, t13, res);
		live = live & !t4;
	}
	if any(&live) {
		res = bsl_r(live, x3, res);
		live = live & !live;
	}
	res
}

/// `consolidate_count_inner`.
pub(super) unsafe fn ife98d4cfae1089cc(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x20: u32 = 0;
	let [mut x11, mut x13, mut x21, mut x22, mut x16_24, mut x16_28, mut x16_32, mut x15_36] = [Z2; 8];
	let [mut x17, mut x16_0] = [Z4; 2];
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
	let t17 = iota(0u32);
	x15_36 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(36) as *const u8, t17, 40);
	let t18 = splat64(arg0 as usize as u64);
	let t19 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t20 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t18, t19);
	let t21 = ie013b1464237841f(l, lid0, splat(u32::MAX), t20, x15_36);
	x16_0 = ld_u64((t21.as_ptr() as *const u8) as *const u8, t17, 64);
	let t22 = addrs_w(x16_0, splat(u32::MAX));
	x16_24 = ld_u32((t21.as_ptr() as *const u8).wrapping_add(24) as *const u8, t17, 64);
	x16_28 = ld_u32((t21.as_ptr() as *const u8).wrapping_add(28) as *const u8, t17, 64);
	x16_32 = ld_u32((t21.as_ptr() as *const u8).wrapping_add(32) as *const u8, t17, 64);
	let t23 = splat64(arg0 as usize as u64);
	let t24 = splat((arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x17 = i85bc70d2d1fc67db(l, lid0, splat(u32::MAX), t23, t24);
	let t25 = addrs_w(x17, splat(u32::MAX));
	x18 = 0u32;
	x19 = 0u32;
	x20 = 0u32;
	loop {
		if !(x20 < 64u32) { break; }
		let t26 = splat(64u32);
		let t27 = x13 * t26;
		let t28 = splat(x20);
		let t29 = t27 + t28;
		let t30 = iota(x9);
		x21 = t29 + t30;
		let t31 = clt_r(x21, x15_36);
		let t32 = iota(x9.wrapping_add(x20));
		let t33 = clt_r(t32, t26);
		let t34 = t33 & t31;
		let mut t35 = Z2;
		let t36 = !t34;
		{
			let t37 = splat(4u32);
			let t38 = t37 * x21;
			let t39 = x16_24 + t38;
			let t40: R<2> = lo(t39);
			let t41 = x16_0 + cat_w(t40, Z2);
			let t42 = lda_u32(t41, t34);
			t35 = bsl_r(t34, t42, t35);
		}
		{
			let t43 = splat(0i32 as u32);
			t35 = bsl_r(t36, t43, t35);
		}
		x22 = t35;
		let t44 = splat(0i32 as u32);
		let t45 = cne_r(x22, t44);
		let mut t46 = Z2;
		let t47 = !t45;
		{
			let t48 = splat(1u32);
			t46 = bsl_r(t45, t48, t46);
		}
		{
			t46 = bsl_r(t47, t0, t46);
		}
		let t49 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), t46, x9, x10, arg8);
		x18 = x18.wrapping_add(t49);
		let t50: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x22[r]), vreinterpretq_s32_u32(t44[r]))));
		let mut t51 = Z2;
		let t52 = !t50;
		{
			let t53 = splat(1u32);
			t51 = bsl_r(t50, t53, t51);
		}
		{
			t51 = bsl_r(t52, t0, t51);
		}
		let t54 = i095ce40603a4dd25(l, lid0, splat(u32::MAX), t51, x9, x10, arg8);
		x19 = x19.wrapping_add(t54);
		x20 = x20.wrapping_add(x10);
	}
	if (((x9) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x9) as u64) || ((0u32) as u64) > ((x9) as u64 + 7))) {
	} else {
		let t55 = iota(x9);
		let t56 = ceq_r(t55, t0);
		let t57 = live & t56;
		{
			let t58 = splat(4u32);
			let t59 = t58 * x13;
			let t60 = x16_28 + t59;
			let t61: R<2> = lo(t60);
			let t62 = x16_0 + cat_w(t61, Z2);
			let t63 = splat(x18);
			sta_u32(t62, t57, t63);
			let t64 = t58 * x13;
			let t65 = x16_32 + t64;
			let t66: R<2> = lo(t65);
			let t67 = x16_0 + cat_w(t66, Z2);
			let t68 = splat(x19);
			sta_u32(t67, t57, t68);
		}
	}
}

/// `ukl_atomic_cas`.
pub(super) unsafe fn ife9d57c6dc79fc4e(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = words4(x0);
	let t1 = words2(x1);
	let t2 = words2(x2);
	let mut t3 = [0u32; 8];
	let t4 = words2(live);
	for j in 0..8 { if t4[j] != 0 { t3[j] = AtomicU32::from_ptr((((t0[8 + j] as u64) << 32 | t0[j] as u64) as usize as *const u8) as *mut u32).compare_exchange(t1[j] as u32, t2[j] as u32, Relaxed, Relaxed).unwrap_or_else(|x| x) as u32; } }
	res = R([vld1q_u32(t3.as_ptr().add(0)), vld1q_u32(t3.as_ptr().add(4))]);
	return res;
}

/// `atom_hash`.
pub(super) unsafe fn iff7a477f82953ede(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<4> {
	let mut x7: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6] = [Z2; 4];
	let [mut x1, mut x2] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x1 = splat64(2611923443488327891u64);
	let t0 = splat64(0u64);
	x2 = t0;
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	x3 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 32);
	let t3 = Z2;
	x6 = t3;
	let mut t4 = live;
	loop {
		let t5 = i1a4b3ee8b4ce57d1(l, lid0, t4, x0b, x0i, &mut x3, &mut x4);
		x5 = t5;
		let t6 = cne_r(t5, t3);
		let t7 = splat(4294967295u32);
		let t8 = cne_r(x5, t7);
		let t9 = t6 & t8;
		t4 = t4 & t9;
		if !any(&t4) { break; }
		x7 = 0u32;
		let mut t10 = t4;
		loop {
			let t11 = splat(x7);
			let t12 = clt_r(t11, x5);
			t10 = t10 & t12;
			if !any(&t10) { break; }
			let t13: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x7) & 31) as i32)))));
			let t14 = splat(255u32);
			let t15 = t13 & t14;
			let t16: R<2> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
			let t17 = splat(8u32);
			let t18 = t17 * t16;
			let t19: R<2> = lo(t15);
			let t20: R<2> = lo(t18);
			let t21 = shlv64(cat_w(t19, Z2), t20);
			let t22 = x2 | t21;
			x2 = bsl_w(t10, t22, x2);
			let t23: R<2> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
			let t24 = splat(7u32);
			let t25 = ceq_r(t23, t24);
			let t26 = t10 & t25;
			{
				let t27 = i0a4e63736ece0b4f(l, lid0, t26, x1, x2);
				x1 = bsl_w(t26, t27, x1);
				x2 = bsl_w(t26, t0, x2);
			}
			let t28 = t10 & live;
			let t29 = x7;
			x7 = x7.wrapping_add(1u32);
			let t30 = x6;
			x6 = x6 - t28;
		}
	}
	let t31: R<2> = R(core::array::from_fn(|r| vandq_u32(x6[r], vdupq_n_u32(7u32))));
	let t32 = cne_r(t31, t3);
	let t33 = live & t32;
	{
		let t34 = i0a4e63736ece0b4f(l, lid0, t33, x1, x2);
		x1 = bsl_w(t33, t34, x1);
	}
	let t35 = cat_w(lo(x6), Z2);
	res = i0a4e63736ece0b4f(l, lid0, live, x1, t35);
	return res;
}


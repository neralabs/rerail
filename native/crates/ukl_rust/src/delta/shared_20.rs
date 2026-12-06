//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `consolidate_open_items_inner`.
pub(super) unsafe fn i6a3e40a8a25e77f7(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = id299990b2b7877f5(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = id299990b2b7877f5(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `px_hash_row`.
pub(super) unsafe fn i6a4358f724cee2bc(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut x5: u32 = 0;
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	let t0: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vdupq_n_s32((8u32 & 31) as i32))));
	let t1 = x2 | t0;
	let t2 = splat(2654435769u32);
	x4 = t2 ^ t1;
	x5 = 0u32;
	loop {
		if !(x5 < 16u32) { break; }
		let t3: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((x5 & 31) as i32)))));
		let t4 = splat(1u32);
		let t5 = t3 & t4;
		let t6 = Z2;
		let t7 = cne_r(t5, t6);
		let t8 = live & t7;
		{
			let t9: R<4>;
			let t10 = bits(&t8);
			if t10.count_ones() <= 2 {
				let t11 = words4(x0);
				let t12 = words2(x1);
				let mut t13 = [0u32; 16];
				let mut t14 = t10;
				while t14 != 0 {
					let j = t14.trailing_zeros() as usize;
					t14 &= t14 - 1;
					let t15 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t11[8 + j] as u64) << 32 | t11[j] as u64) as usize as *const u8, t12[j], x5);
					let t16: u64 = t15 as u64;
					t13[j] = t16 as u32;
					t13[8 + j] = (t16 >> 32) as u32;
				}
				t9 = regs4(t13);
			} else {
				let t17 = splat(x5);
				t9 = i1c5ec8f209decd30(l, lid0, t8, x0, x1, t17);
			}
			let t18: R<2>;
			let t19 = bits(&t8);
			if t19.count_ones() <= 2 {
				let t20 = words2(x4);
				let t21 = words4(t9);
				let mut t22 = [0u32; 8];
				let mut t23 = t19;
				while t23 != 0 {
					let j = t23.trailing_zeros() as usize;
					t23 &= t23 - 1;
					let t24 = if3e6ac3194b83575(l, lid0, splat(u32::MAX), t20[j], ((t21[8 + j] as u64) << 32 | t21[j] as u64) as i64);
					t22[j] = t24;
				}
				t18 = regs2(t22);
			} else {
				t18 = i025fb9e8d7c8f80d(l, lid0, t8, x4, t9);
			}
			x4 = bsl_r(t8, t18, x4);
		}
		let t25 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	let t26: R<2> = R(core::array::from_fn(|r| vshlq_u32(x4[r], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))));
	res = x4 ^ t26;
	return res;
}

/// `ic_data`.
#[inline]
pub(super) unsafe fn i6a77f5b9a2577c76(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = splat(48u32);
	let t1 = i1c43e472eaa43ec5(l, lid0, live, x0, t0, 8u32);
	let t2: R<2> = lo(t1);
	res = x0 + cat_w(t2, Z2);
	return res;
}

/// `delta_runs_slots`.
pub(super) unsafe fn i6a8e7296763d5c50(l: &Launch, lid0: u32, k: R<2>, x0: u64) -> u64 {
	let mut x1: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x1 = 16u64;
	loop {
		if !(x1 < 2u64.wrapping_mul(x0)) { break; }
		x1 = x1.wrapping_mul(2u64);
	}
	res = x1;
	return res;
}

/// `probe_of`.
pub(super) unsafe fn i6ac70ac5cfc1c630(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: u32, x3: R<4>) -> [[u8; 208]; 8] {
	let mut x4 = [[0u8; 208]; 8];
	let mut live = k;
	let mut res: [[u8; 208]; 8] = [[0u8; 208]; 8];
	if !any(&live) { return res; }
	let t0 = ib9cfc5f245b6f12e(l, lid0, live, x0, x1);
	let t1 = words2(live);
	for j in 0..8 { if t1[j] != 0 { core::ptr::copy(t0.as_ptr(), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
	let t2 = splat(1u32);
	let t3 = iota(0u32);
	let t4 = words2(t3);
	stj_u32(live, t2, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(136u64 as usize) as *mut u8).add(t4[j] as usize * 208));
	let t5 = splat64(x2 as u64);
	let t6 = words2(t3);
	stj_u64(live, t5, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(112u64 as usize) as *mut u8).add(t6[j] as usize * 208));
	let t7 = words2(t3);
	stj_u64(live, x3, |j| ((x4.as_mut_ptr() as *const u8).wrapping_add(96u64 as usize) as *mut u8).add(t7[j] as usize * 208));
	for j in 0..8 { { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *const [u8; 208]).read_unaligned(); } }
	return res;
}

/// `i128_max`.
#[inline]
pub(super) unsafe fn i6ace19d42906bf5d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) -> [u8; 16] {
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	let t0 = i7e223387545d92bf(l, lid0, live, x0, x1);
	let t1 = i20c3674eb50ee109(l, lid0, live, t0, x1, x0);
	res = (t1.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `ukl_atomic_store`.
#[inline]
pub(super) unsafe fn i6af184a55b33fc5a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) {
	let mut live = k;
	if !any(&live) { return; }
	sta_u32(x0, live, x1);
}

/// `blob_find`.
pub(super) unsafe fn i6b099275b80062bc(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: &mut [R<4>; 4], x3: &mut [R<2>; 3]) -> R<2> {
	let mut x4 = [0u8; 208];
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = 0u64.wrapping_mul(8u64) as usize / 8;
	let t1 = i5d3e5b9508453e67(l, lid0, live, x0, x1, 0u32, (*x2)[t0]);
	if any(&live) { core::ptr::copy(t1.as_ptr(), (x4.as_mut_ptr() as *const u8) as *mut u8, 208); }
	x5 = i0c7a78dfb0748a75(l, lid0, live, x4.as_mut_ptr() as *const u8);
	let mut t2 = live;
	loop {
		let t3 = splat(4294967295u32);
		let t4 = cne_r(x5, t3);
		t2 = t2 & t4;
		if !any(&t2) { break; }
		let mut t5 = Z2;
		x6 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x7 = 1u32;
		let mut t6 = t2;
		loop {
			let t7: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x7 < 4u32 { u32::MAX } else { 0 }), x6[r])));
			t6 = t6 & t7;
			if !any(&t6) { break; }
			let t8 = splat(x7);
			let t9 = i85a42443cdd6af6a(l, lid0, t6, x0, x1, x5, t8);
			let t10 = (x7 as u64).wrapping_mul(8u64) as usize / 8;
			let t11 = eq64(t9, (*x2)[t10]);
			x6 = bsl_r(t6, t11, x6);
			let t12 = t6 & live;
			let t13 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		let t14 = !x6;
		let t15 = t2 & t14;
		if any(&t15) {
			t5 = t5 | t15;
		}
		let t16: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t2[r], live[r]), t5[r])));
		if any(&t16) {
			let t17 = splat(4u32);
			let t18 = i85a42443cdd6af6a(l, lid0, t16, x0, x1, x5, t17);
			let t19: R<2> = lo(t18);
			(*x3)[0] = bsl_r(t16, t19, (*x3)[0]);
			let t20 = splat(5u32);
			let t21 = i85a42443cdd6af6a(l, lid0, t16, x0, x1, x5, t20);
			let t22: R<2> = lo(t21);
			(*x3)[1] = bsl_r(t16, t22, (*x3)[1]);
			let t23 = splat(6u32);
			let t24 = i85a42443cdd6af6a(l, lid0, t16, x0, x1, x5, t23);
			let t25: R<2> = lo(t24);
			(*x3)[2] = bsl_r(t16, t25, (*x3)[2]);
			let t26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t16, t26, res);
			live = live & !t16;
		}
		let t27 = t2 & live;
		let t28 = i0c7a78dfb0748a75(l, lid0, t27, x4.as_mut_ptr() as *const u8);
		x5 = bsl_r(t27, t28, x5);
		t2 = t2 & live;
	}
	if any(&live) {
		let t29 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(live, t29, res);
		live = live & !live;
	}
	res
}

/// `wv_run_bound`.
pub(super) unsafe fn i6b3b2752f266d730(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>) -> R<2> {
	let [mut x3, mut x4, mut x5, mut x7] = [Z2; 4];
	let mut x6 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = idc387e634f61b641(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i);
	let t1 = live & t0;
	{
		let t2 = Z2;
		res = bsl_r(t1, t2, res);
		live = live & !t1;
	}
	if any(&live) {
		let t3 = Z2;
		x3 = t3;
		x4 = id8d6f703d6bd43d6(l, lid0, live, x0b, x0i, x1, x2, &mut x3);
		x5 = t3;
		let t4 = splat(4294967295u32);
		let t5 = ceq_r(x4, t4);
		let t6 = live & t5;
		{
			res = bsl_r(t6, t3, res);
			live = live & !t6;
		}
		if any(&live) {
			let t7 = iota(x0i);
			let t8 = ix_on(live, t7);
			let t9 = ld_u64(x0b as *const u8, t8, 120);
			let t10: R<4>;
			let t11 = bits(&live);
			if t11.count_ones() <= 2 {
				let t12 = words4(t9);
				let t13 = words2(x2);
				let mut t14 = [0u32; 16];
				let mut t15 = t11;
				while t15 != 0 {
					let j = t15.trailing_zeros() as usize;
					t15 &= t15 - 1;
					let t16: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t17 = iec06a9e3618a3b3a(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, t16, t13[j]);
					let t18: u64 = t17 as usize as u64;
					t14[j] = t18 as u32;
					t14[8 + j] = (t18 >> 32) as u32;
				}
				t10 = regs4(t14);
			} else {
				t10 = i267111b96051d50f(l, lid0, live, t9, x0b.wrapping_add(40u64 as usize), x0i, x2);
			}
			x6 = t10;
			let t19 = addrs_w(x6, live);
			let t20 = ix_on(live, t7);
			let t21 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(16u64 as usize) as *const u8, t20, 120);
			let t22: R<2> = lo(x4);
			let t23 = t21 + cat_w(t22, Z2);
			x7 = lda_u32(t23, live);
			let mut t24 = live;
			loop {
				let t25 = cne_r(x7, t3);
				t24 = t24 & t25;
				if !any(&t24) { break; }
				let t26 = splat(1u32);
				let t27 = x7 - t26;
				let t28 = ia5b7b2b766321851(l, lid0, t24, x0b, x0i, x1, x6, t27);
				let t29 = t24 & t28;
				{
					let t30 = x5;
					x5 = x5 - t29;
				}
				let t31 = t24 & live;
				if any(&t31) {
					let t32 = ix_on(t31, t7);
					let t33 = ld_u64(x0b.wrapping_add(40u64 as usize).wrapping_add(16u64 as usize) as *const u8, t32, 120);
					let t34 = x7 - t26;
					let t35 = splat(4u32);
					let t36 = t35 * t34;
					let t37 = x3 + t36;
					let t38: R<2> = lo(t37);
					let t39 = t33 + cat_w(t38, Z2);
					x7 = lda_u32(t39, t31);
				}
			}
			res = bsl_r(live, x5, res);
			live = live & !live;
		}
	}
	res
}

/// `refs_header_items_inner`.
pub(super) unsafe fn i6b6b5f9993e4db7b(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i17c745d6183412e9(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i17c745d6183412e9(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `member_serves`.
pub(super) unsafe fn i6bab11052000fd37(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u64, x2: u32) -> bool {
    let a0: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	if ((x2) == (0u32)) {
		res = 0i32 != 0;
		return res;
	}
	let t0: i32;
	if a0 {
		t0 = ((a1.wrapping_add((648u32.wrapping_add(8u32.wrapping_mul((x1 as u32) & 15u32)) as u64) as usize) as *const u64).read_unaligned() != 0u64) as i32;
	} else {
		let t1 = i9d3d6e130e646e21(l, lid0, live, x0, x1, x2);
		t0 = t1 as i32;
	}
	res = t0 != 0;
	return res;
}

/// `stats_of`.
pub(super) unsafe fn i6bcabdf1de04efc4(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) -> [u8; 120] {
	let mut x2 = [0u8; 120];
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut live = k;
	let mut res: [u8; 120] = [0u8; 120];
	if !any(&live) { return res; }
	x3 = i20fd5c7dce12d036(l, lid0, live, x0);
	let t0 = i120d37b0b793a85f(l, lid0, live, x0, x1);
	if any(&live) { core::ptr::copy(t0.as_ptr(), (x2.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u8, 80); }
	let t1 = ib9507f17ac7b4be4(l, lid0, live, x1);
	((x2.as_mut_ptr() as *const u8).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t1);
	let t2 = i9d514009506246fc(l, lid0, live, x1);
	((x2.as_mut_ptr() as *const u8).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t2);
	let t3 = ieae8c45a690e4b58(l, lid0, live, x1);
	((x2.as_mut_ptr() as *const u8).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t3);
	((x2.as_mut_ptr() as *const u8).wrapping_add(12usize).wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x3);
	((x2.as_mut_ptr() as *const u8).wrapping_add(12usize).wrapping_add(1u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(6u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(12usize).wrapping_add(2u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(2u32);
	x4 = 0u32;
	loop {
		if !(x4 < 3u32) { break; }
		let t4: u32;
		if ((x4) == (0u32)) {
			t4 = id0f7700759e2e227(l, lid0, live, (x2.as_mut_ptr() as *const u8).wrapping_add(40usize));
		} else {
			let t5: u32 = ((x2.as_mut_ptr() as *const u8).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
			t4 = iab27b13fd62717fc(l, lid0, live, x1, t5);
		}
		((x2.as_mut_ptr() as *const u8).wrapping_add(24usize).wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t4.wrapping_add(1024u32).wrapping_sub(1u32).checked_div(1024u32).unwrap_or(0));
		let t6 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 120]).read_unaligned();
	return res;
}

/// `tr_key_col`.
pub(super) unsafe fn i6bd444bf63986925(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x4 = x1;
	x5 = 0u32;
	't0: loop {
		if !(x5.wrapping_add(x2) < x3) { break; }
		't1: {
			if (((((x0).wrapping_shr(((8u32).wrapping_add(x5)) as u32)) & (1u32))) == (0u32)) {
				break 't1;
			}
			if ((x4) == (0u32)) {
				res = x5;
				return res;
			}
			let t2 = x4;
			x4 = x4.wrapping_sub(1u32);
		}
		let t3 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	if ((((x0) & (255u32))) != (0u32)) {
		if ((x4) == (0u32)) {
			res = (x0 & 255u32).wrapping_sub(1u32);
			return res;
		}
		let t4 = x4;
		x4 = x4.wrapping_sub(1u32);
	}
	res = x3.wrapping_sub(1u32);
	return res;
}

/// `sk_vput`.
pub(super) unsafe fn i6bfa34284e90deaa(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, mut x1: R<2>, mut x2: R<4>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		let t1 = ge64(x2, splat64(128u64));
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = x2 | splat64(128u64);
		let t3: R<2> = lo(t2);
		let t4: R<2> = R(core::array::from_fn(|r| vandq_u32(t3[r], vdupq_n_u32(255))));
		let t5 = x1;
		x1 = x1 - t0;
		let t6 = words2(t5);
		stj_u8(t0, t4, |j| (x0 as *mut u8).add(t6[j] as usize * 1));
		let t7 = t0 & live;
		let t8 = shr64(x2, 7u64 as u32);
		x2 = bsl_w(t7, t8, x2);
	}
	let t9: R<2> = lo(x2);
	let t10: R<2> = R(core::array::from_fn(|r| vandq_u32(t9[r], vdupq_n_u32(255))));
	let t11 = splat(1u32);
	let t12 = x1 + t11;
	let t13 = x1;
	x1 = t12;
	let t14 = words2(t13);
	stj_u8(live, t10, |j| (x0 as *mut u8).add(t14[j] as usize * 1));
	res = x1;
	return res;
}

/// `wv_doc`.
pub(super) unsafe fn i6c1d39899fb75aec(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: R<2>, x3: *const u8, x4: *const u8) -> [u8; 176] {
	let mut x5 = [0u8; 176];
	let mut live = k;
	let mut res: [u8; 176] = [0u8; 176];
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = t0 * x2;
	let t2 = splat(1u32);
	let t3 = t1 + t2;
	let t4 = t0 * t3;
	let t5 = splat(352u32);
	let t6 = t5 + t4;
	let t7 = ix_on(live, t6);
	let t8 = ld_u64(x1 as *const u8, t7, 1);
	let t9: R<2> = lo(t8);
	let t10 = splat64(arg0 as usize as u64);
	let t11 = i09ae6b003498f218(l, lid0, live, t10, t9);
	let t12 = t0 * x2;
	let t13 = splat(4u32);
	let t14 = t12 + t13;
	let t15 = t0 * t14;
	let t16 = t5 + t15;
	let t17 = ix_on(live, t16);
	let t18 = ld_u64(x1 as *const u8, t17, 1);
	let t19 = t0 * x2;
	let t20 = splat(2u32);
	let t21 = t19 + t20;
	let t22 = t0 * t21;
	let t23 = t5 + t22;
	let t24 = ix_on(live, t23);
	let t25 = ld_u64(x1 as *const u8, t24, 1);
	let t26: R<2> = lo(t25);
	let t27 = splat64(arg0 as usize as u64);
	let t28 = i09ae6b003498f218(l, lid0, live, t27, t26);
	let t29 = t0 * x2;
	let t30 = splat(6u32);
	let t31 = t29 + t30;
	let t32 = t0 * t31;
	let t33 = t5 + t32;
	let t34 = ix_on(live, t33);
	let t35 = ld_u64(x1 as *const u8, t34, 1);
	let t36 = t0 * x2;
	let t37 = splat(7u32);
	let t38 = t36 + t37;
	let t39 = t0 * t38;
	let t40 = t5 + t39;
	let t41 = ix_on(live, t40);
	let t42 = ld_u64(x1 as *const u8, t41, 1);
	let t43 = t0 * x2;
	let t44 = splat(3u32);
	let t45 = t43 + t44;
	let t46 = t0 * t45;
	let t47 = t5 + t46;
	let t48 = ix_on(live, t47);
	let t49 = ld_u64(x1 as *const u8, t48, 1);
	let t50: R<2> = lo(t49);
	let t51 = splat64(arg0 as usize as u64);
	let t52 = i09ae6b003498f218(l, lid0, live, t51, t50);
	let t53 = i238a7e931521c78f(l, lid0, live, t11, t18, t28, t35, t42, t52, x3);
	if any(&live) { core::ptr::copy(t53.as_ptr(), (x5.as_mut_ptr() as *const u8) as *mut u8, 176); }
	((x5.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(x4);
	res = ((x5.as_mut_ptr() as *const u8) as *const [u8; 176]).read_unaligned();
	return res;
}

/// `ch_lower`.
pub(super) unsafe fn i6c2783ac40340feb(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>, x4: R<2>, x5: *const u8, x6: R<2>, x7: bool) -> R<2> {
	let mut x8 = [[0u8; 56]; 8];
	let mut x21: u32 = 0;
	let mut x29: u32 = 0;
	let mut x35: u32 = 0;
	let mut x38: u32 = 0;
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let mut x42: u32 = 0;
	let mut x56: u32 = 0;
	let mut x64: u32 = 0;
	let mut x77: u32 = 0;
	let mut x85: u32 = 0;
	let [mut x11, mut x12, mut x14, mut x15, mut x19, mut x20, mut x22, mut x23, mut x24, mut x25, mut x26, mut x28, mut x31, mut x32, mut x33, mut x34, mut x36, mut x37, mut x41, mut x43, mut x44, mut x49, mut x50, mut x51, mut x52, mut x53, mut x54, mut x55, mut x58, mut x59, mut x60, mut x61, mut x62, mut x63, mut x65, mut x66, mut x67, mut x68, mut x69, mut x71, mut x72, mut x73, mut x74, mut x75, mut x76, mut x79, mut x80, mut x81, mut x82, mut x83, mut x84, mut x87, mut x88, mut x89, mut x90] = [Z2; 55];
	let [mut x9, mut x10, mut x13, mut x16, mut x17, mut x18, mut x27, mut x30, mut x45, mut x46, mut x47, mut x48, mut x57, mut x70, mut x78, mut x86] = [Z4; 16];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(0u32);
	let t1: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(56))));
	let t2: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(56))));
	let t3 = cat_w(lo(t1), lo(t2));
	let t4 = splat64((x8.as_mut_ptr() as *const u8) as usize as u64) + t3;
	let t5 = cat_w(lo(t4), hi(t4));
	let t6 = id9aed9c14c9db3ca(l, lid0, live, x0, x1, x2, x3, t5);
	let t7 = !t6;
	let t8 = live & t7;
	{
		let t9 = Z2;
		res = bsl_r(t8, t9, res);
		live = live & !t8;
	}
	if any(&live) {
		let t10 = ix_on(live, t0);
		x9 = ld_u64((x8.as_mut_ptr() as *const u8) as *const u8, t10, 56);
		let t11 = ix_on(live, t0);
		x10 = ld_u64((x8.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t11, 56);
		let t12 = ix_on(live, t0);
		x11 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t12, 56);
		x12 = ib360deddde8ce5f7(l, lid0, live, x0, x1, x9, x10);
		let t13: R<4>;
		let t14 = bits(&live);
		if t14.count_ones() <= 2 {
			let mut t15 = [0u32; 16];
			let mut t16 = t14;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17: *const u8 = ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56));
				let t18 = i2d6e256cceacb57e(l, lid0, x1, t17);
				let t19: u64 = t18 as u64;
				t15[j] = t19 as u32;
				t15[8 + j] = (t19 >> 32) as u32;
			}
			t13 = regs4(t15);
		} else {
			t13 = iefbdf98cc4056d93(l, lid0, live, x1, x8.as_mut_ptr() as *const u8, 0u32);
		}
		x13 = t13;
		x14 = ie756332fb99b4538(l, lid0, live, x0, x1, x8.as_mut_ptr() as *const u8, 0u32);
		let t20: R<2>;
		let t21 = bits(&live);
		if t21.count_ones() <= 2 {
			let mut t22 = [0u32; 8];
			let mut t23 = t21;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24: *const u8 = ((x8.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(56));
				let t25 = i1faeeb107d76fb8c(l, lid0, x1, t24);
				t22[j] = t25;
			}
			t20 = regs2(t22);
		} else {
			t20 = i120fd7bd47484a35(l, lid0, live, x1, x8.as_mut_ptr() as *const u8, 0u32);
		}
		x15 = t20;
		let t26: R<4>;
		let t27 = bits(&live);
		if t27.count_ones() <= 2 {
			let mut t28 = [0u32; 16];
			let mut t29 = t27;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 26u32);
				let t31: u64 = t30 as u64;
				t28[j] = t31 as u32;
				t28[8 + j] = (t31 >> 32) as u32;
			}
			t26 = regs4(t28);
		} else {
			let t32 = i2d811dd0d40d6ed8(l, lid0, live, x1, 26u32);
			t26 = splat64(t32 as u64);
		}
		x16 = t26;
		let t33: R<4>;
		let t34 = bits(&live);
		if t34.count_ones() <= 2 {
			let mut t35 = [0u32; 16];
			let mut t36 = t34;
			while t36 != 0 {
				let j = t36.trailing_zeros() as usize;
				t36 &= t36 - 1;
				let t37 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 25u32);
				let t38: u64 = t37 as u64;
				t35[j] = t38 as u32;
				t35[8 + j] = (t38 >> 32) as u32;
			}
			t33 = regs4(t35);
		} else {
			let t39 = i2d811dd0d40d6ed8(l, lid0, live, x1, 25u32);
			t33 = splat64(t39 as u64);
		}
		x17 = t33;
		let t40: R<4>;
		let t41 = bits(&live);
		if t41.count_ones() <= 2 {
			let mut t42 = [0u32; 16];
			let mut t43 = t41;
			while t43 != 0 {
				let j = t43.trailing_zeros() as usize;
				t43 &= t43 - 1;
				let t44 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 27u32);
				let t45: u64 = t44 as u64;
				t42[j] = t45 as u32;
				t42[8 + j] = (t45 >> 32) as u32;
			}
			t40 = regs4(t42);
		} else {
			let t46 = i2d811dd0d40d6ed8(l, lid0, live, x1, 27u32);
			t40 = splat64(t46 as u64);
		}
		x18 = t40;
		let t47 = splat(4294967295u32);
		x19 = t47;
		let t48 = Z2;
		x20 = t48;
		x21 = 0u32;
		let mut t49 = live;
		loop {
			let t50 = splat(x21);
			let t51 = clt_r(t50, x11);
			t49 = t49 & t51;
			if !any(&t49) { break; }
			let t52 = splat64(x1 as usize as u64);
			let t53 = splat(x21);
			let t54 = ibf5c35ea65c5f29a(l, lid0, t49, x0, t52, x8.as_mut_ptr() as *const u8, 0u32, t53);
			let t55 = splat64(x1 as usize as u64);
			let t56 = if5b8ea083169c527(l, lid0, t49, x0, t55, x8.as_mut_ptr() as *const u8, 0u32, t54);
			let t57: R<2>;
			let t58 = bits(&t49);
			if t58.count_ones() <= 2 {
				let t59 = words4(t56);
				let mut t60 = [0u32; 8];
				let mut t61 = t58;
				while t61 != 0 {
					let j = t61.trailing_zeros() as usize;
					t61 &= t61 - 1;
					let t62 = icbed154f2bface7a(l, lid0, splat(u32::MAX), x1, ((t59[8 + j] as u64) << 32 | t59[j] as u64) as i64);
					t60[j] = if t62 { u32::MAX } else { 0 };
				}
				t57 = regs2(t60);
			} else {
				let t63 = splat64(x1 as usize as u64);
				t57 = i8b09ae887d7f6382(l, lid0, t49, t63, t56);
			}
			let t64 = !t57;
			let t65 = t49 & t64;
			if any(&t65) {
				let t66 = x20;
				x20 = x20 - t65;
				let t67 = ix_on(t65, t0);
				let t68 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t67, 56);
				let t69 = cgt_r(t68, t48);
				let t70 = ix_on(t65, t0);
				let t71 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t70, 56);
				let t72 = ceq_r(x20, t71);
				let t73 = t69 & t72;
				let t74 = t65 & t73;
				{
					let t75 = splat(x21);
					x19 = bsl_r(t74, t75, x19);
				}
			}
			let t76 = t49 & live;
			let t77 = x21;
			x21 = x21.wrapping_add(1u32);
		}
		let t78 = ix_on(live, t0);
		let t79 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t78, 56);
		let t80 = ceq_r(t79, t48);
		let t81 = !x12;
		let t82 = t80 & t81;
		let t83 = ix_on(live, t0);
		let t84 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t83, 56);
		let t85 = splat(1u32);
		let t86 = x20 + t85;
		let t87 = ceq_r(t84, t86);
		x22 = t82 & t87;
		let t88: R<2> = lo(x9);
		let t89 = x4 + t48;
		let t90 = words2(t89);
		stj_u32(live, t88, |j| (x1 as *mut u8).add(t90[j] as usize * 1));
		let t91: R<2> = lo(x10);
		let t92 = splat(4u32);
		let t93 = x4 + t92;
		let t94 = words2(t93);
		stj_u32(live, t91, |j| (x1 as *mut u8).add(t94[j] as usize * 1));
		let t95: R<2> = lo(x13);
		let t96 = splat(8u32);
		let t97 = x4 + t96;
		let t98 = words2(t97);
		stj_u32(live, t95, |j| (x1 as *mut u8).add(t98[j] as usize * 1));
		let t99 = i64f240ad09e85dbc(l, lid0, live, x0, x9);
		let t100 = splat(12u32);
		let t101 = x4 + t100;
		let t102 = words2(t101);
		stj_u32(live, t99, |j| (x1 as *mut u8).add(t102[j] as usize * 1));
		let t103 = splat(16u32);
		let t104 = x4 + t103;
		let t105 = words2(t104);
		stj_u32(live, x19, |j| (x1 as *mut u8).add(t105[j] as usize * 1));
		let mut t106 = Z2;
		let t107 = live & x12;
		let t108 = live & !x12;
		{
			t106 = bsl_r(t107, t48, t106);
		}
		{
			let mut t109 = Z2;
			let t110 = t108 & x22;
			let t111 = t108 & !x22;
			{
				let t112 = splat(2u32);
				t109 = bsl_r(t110, t112, t109);
			}
			{
				t109 = bsl_r(t111, t85, t109);
			}
			t106 = bsl_r(t108, t109, t106);
		}
		x23 = t106;
		let t113 = ix_on(live, t0);
		let t114 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t113, 56);
		let t115 = ceq_r(t114, t85);
		let t116 = live & t115;
		{
			let mut t117 = Z2;
			let t118 = t116 & x12;
			let t119 = t116 & !x12;
			{
				let t120 = splat(5u32);
				t117 = bsl_r(t118, t120, t117);
			}
			{
				let t121 = splat(3u32);
				t117 = bsl_r(t119, t121, t117);
			}
			x23 = bsl_r(t116, t117, x23);
		}
		let t122 = ix_on(live, t0);
		let t123 = ld_u32((x8.as_mut_ptr() as *const u8).wrapping_add(28u64 as usize) as *const u8, t122, 56);
		let t124 = splat(2u32);
		let t125 = ceq_r(t123, t124);
		let t126 = live & t125;
		{
			let mut t127 = Z2;
			let t128 = t126 & x12;
			let t129 = t126 & !x12;
			{
				let t130 = splat(6u32);
				t127 = bsl_r(t128, t130, t127);
			}
			{
				t127 = bsl_r(t129, t92, t127);
			}
			x23 = bsl_r(t126, t127, x23);
		}
		let t131 = splat(20u32);
		let t132 = x4 + t131;
		let t133 = words2(t132);
		stj_u32(live, x23, |j| (x1 as *mut u8).add(t133[j] as usize * 1));
		let mut t134 = Z2;
		let t135 = live & x22;
		let t136 = live & !x22;
		{
			t134 = bsl_r(t135, t85, t134);
		}
		{
			t134 = bsl_r(t136, t48, t134);
		}
		let t137 = x11 + t134;
		let t138 = splat(24u32);
		let t139 = x4 + t138;
		let t140 = words2(t139);
		stj_u32(live, t137, |j| (x1 as *mut u8).add(t140[j] as usize * 1));
		let t141 = splat(28u32);
		let t142 = x4 + t141;
		let t143 = words2(t142);
		stj_u32(live, t48, |j| (x1 as *mut u8).add(t143[j] as usize * 1));
		let t144 = splat(32u32);
		let t145 = x4 + t144;
		let t146 = words2(t145);
		stj_u32(live, x14, |j| (x1 as *mut u8).add(t146[j] as usize * 1));
		let t147 = splat(36u32);
		let t148 = x4 + t147;
		let t149 = words2(t148);
		stj_u32(live, x2, |j| (x1 as *mut u8).add(t149[j] as usize * 1));
		let t150 = splat(40u32);
		let t151 = x4 + t150;
		let t152 = words2(t151);
		stj_u32(live, x3, |j| (x1 as *mut u8).add(t152[j] as usize * 1));
		let t153 = splat(44u32);
		let t154 = x4 + t153;
		let t155 = words2(t154);
		stj_u32(live, t48, |j| (x1 as *mut u8).add(t155[j] as usize * 1));
		x24 = t100;
		x25 = t48;
		x26 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x27 = splat64(0u64);
		let t156 = live & x22;
		if any(&t156) {
			let t157 = t92 * x24;
			let t158 = x4 + t157;
			let t159 = splat(7u32);
			let t160 = words2(t158);
			stj_u32(t156, t159, |j| (x1 as *mut u8).add(t160[j] as usize * 1));
			let t161: R<2> = lo(x13);
			let t162 = x24 + t85;
			let t163 = t92 * t162;
			let t164 = x4 + t163;
			let t165 = words2(t164);
			stj_u32(t156, t161, |j| (x1 as *mut u8).add(t165[j] as usize * 1));
			let t166 = x24 + t124;
			let t167 = t92 * t166;
			let t168 = x4 + t167;
			let t169 = words2(t168);
			stj_u32(t156, x14, |j| (x1 as *mut u8).add(t169[j] as usize * 1));
			let t170 = splat(3u32);
			let t171 = x24 + t170;
			let t172 = t92 * t171;
			let t173 = x4 + t172;
			let t174 = splat(511u32);
			let t175 = words2(t173);
			stj_u32(t156, t174, |j| (x1 as *mut u8).add(t175[j] as usize * 1));
			let t176 = x24 + t92;
			let t177 = t92 * t176;
			let t178 = x4 + t177;
			let t179 = words2(t178);
			stj_u32(t156, t47, |j| (x1 as *mut u8).add(t179[j] as usize * 1));
			let t180 = splat(5u32);
			let t181 = x24 + t180;
			let t182 = t92 * t181;
			let t183 = x4 + t182;
			let t184 = words2(t183);
			stj_u32(t156, t47, |j| (x1 as *mut u8).add(t184[j] as usize * 1));
			let t185 = splat(6u32);
			let t186 = x24 + t185;
			let t187 = t92 * t186;
			let t188 = x4 + t187;
			let t189 = words2(t188);
			stj_u32(t156, t48, |j| (x1 as *mut u8).add(t189[j] as usize * 1));
			x28 = t48;
			x29 = 0u32;
			let mut t190 = t156;
			loop {
				let t191 = splat(x29);
				let t192 = clt_r(t191, x14);
				t190 = t190 & t192;
				if !any(&t190) { break; }
				let t193 = x8.as_mut_ptr() as *const u8;
				x31 = ifb258d5b1b3d8a49(l, lid0, t190, x0, x1, t193, 0u32, x29, &mut x30);
				x32 = t48;
				let t194 = x24 + t96;
				let t195 = splat(4u32.wrapping_mul(x29));
				x33 = t194 + t195;
				let t196 = t92 * x33;
				let t197 = x4 + t196;
				let t198 = words2(t197);
				stj_u32(t190, t48, |j| (x1 as *mut u8).add(t198[j] as usize * 1));
				let t199 = ceq_r(x31, t85);
				let t200 = t190 & t199;
				if any(&t200) {
					let t201: R<2>;
					let t202 = bits(&t200);
					if t202.count_ones() <= 2 {
						let t203 = words2(x4);
						let t204 = words2(x33);
						let t205 = words4(x30);
						let mut t206 = [0u32; 8];
						let mut t207 = t202;
						while t207 != 0 {
							let j = t207.trailing_zeros() as usize;
							t207 &= t207 - 1;
							let t208 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t203[j], t204[j], ((t205[8 + j] as u64) << 32 | t205[j] as u64) as i64);
							t206[j] = t208;
						}
						t201 = regs2(t206);
					} else {
						t201 = i54bcb1da4862f156(l, lid0, t200, x1, x4, x33, x30);
					}
					x34 = t201;
					let t209 = cne_r(x34, t47);
					let t210 = t200 & t209;
					if any(&t210) {
						x31 = bsl_r(t210, t170, x31);
						let t211 = x34 + t85;
						let t212 = t92 * t211;
						let t213 = x4 + t212;
						let t214 = ix_on(t210, t213);
						let t215 = ld_u32(x1 as *const u8, t214, 1);
						x32 = bsl_r(t210, t215, x32);
					}
					let t216 = t200 & !t209;
					{
						let t217: R<2>;
						let t218 = bits(&t216);
						if t218.count_ones() <= 2 {
							let mut t219 = [0u32; 8];
							let mut t220 = t218;
							while t220 != 0 {
								let j = t220.trailing_zeros() as usize;
								t220 &= t220 - 1;
								let t221 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), 0u32, 254u32, x29);
								t219[j] = t221;
							}
							t217 = regs2(t219);
						} else {
							let t222 = i1810c14a5cd977f1(l, lid0, t216, 0u32, 254u32, x29);
							t217 = splat(t222);
						}
						x32 = bsl_r(t216, t217, x32);
					}
				}
				let t223 = t190 & !t199;
				if any(&t223) {
					let t224 = ceq_r(x31, t185);
					let t225 = t223 & t224;
					{
						res = bsl_r(t225, t185, res);
						live = live & !t225;
					}
					let t226 = t223 & !t224;
					if any(&t226) {
						let t227 = ceq_r(x31, t48);
						let t228 = t226 & t227;
						{
							res = bsl_r(t228, t96, res);
							live = live & !t228;
						}
					}
				}
				let t229 = t190 & live;
				if any(&t229) {
					let t230 = ceq_r(x31, t92);
					let t231 = ceq_r(x31, t180);
					let t232 = t230 | t231;
					let t233 = t229 & t232;
					{
						let t234 = splat(1u32.wrapping_shl(x29 as u32));
						let t235 = x28 | t234;
						x28 = bsl_r(t233, t235, x28);
					}
					let t236 = t92 * x33;
					let t237 = x4 + t236;
					let t238 = words2(t237);
					stj_u32(t229, x31, |j| (x1 as *mut u8).add(t238[j] as usize * 1));
					let t239 = x33 + t85;
					let t240 = t92 * t239;
					let t241 = x4 + t240;
					let t242 = words2(t241);
					stj_u32(t229, x32, |j| (x1 as *mut u8).add(t242[j] as usize * 1));
					let t243: R<2> = lo(x30);
					let t244 = x33 + t124;
					let t245 = t92 * t244;
					let t246 = x4 + t245;
					let t247 = words2(t246);
					stj_u32(t229, t243, |j| (x1 as *mut u8).add(t247[j] as usize * 1));
					let t248 = shr64(x30, 32u64 as u32);
					let t249: R<2> = lo(t248);
					let t250 = x33 + t170;
					let t251 = t92 * t250;
					let t252 = x4 + t251;
					let t253 = words2(t252);
					stj_u32(t229, t249, |j| (x1 as *mut u8).add(t253[j] as usize * 1));
				}
				let t254 = t190 & live;
				let t255 = x29;
				x29 = x29.wrapping_add(1u32);
				t190 = t190 & live;
			}
			let t256 = t156 & live;
			if any(&t256) {
				let t257 = x24 + t159;
				let t258 = t92 * t257;
				let t259 = x4 + t258;
				let t260 = words2(t259);
				stj_u32(t256, x28, |j| (x1 as *mut u8).add(t260[j] as usize * 1));
				let t261 = t92 * x14;
				let t262 = t96 + t261;
				let t263 = x24 + t262;
				x24 = bsl_r(t256, t263, x24);
				x25 = bsl_r(t256, t85, x25);
				let t264 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x26 = bsl_r(t256, t264, x26);
			}
		}
		if any(&live) {
			x35 = 0u32;
			let mut t265 = live;
			loop {
				let t266 = splat(x35);
				let t267 = clt_r(t266, x11);
				t265 = t265 & t267;
				if !any(&t265) { break; }
				let mut t268 = Z2;
				x36 = t47;
				let t269 = cne_r(x19, t47);
				let t270: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x35 == 0u32 { u32::MAX } else { 0 }), t269[r])));
				let t271 = t265 & t270;
				{
					x36 = bsl_r(t271, x19, x36);
				}
				let t272 = t265 & !t270;
				if any(&t272) {
					let t273 = cne_r(x19, t47);
					let t274: R<2> = R(core::array::from_fn(|r| vorrq_u32(vdupq_n_u32(if x35 > 0u32 { u32::MAX } else { 0 }), t273[r])));
					x37 = t274 | x22;
					x38 = 0u32;
					let mut t275 = t272;
					loop {
						let t276 = splat(x38);
						let t277 = clt_r(t276, x11);
						let t278 = ceq_r(x36, t47);
						let t279 = t277 & t278;
						let t280 = t279 & x37;
						t275 = t275 & t280;
						if !any(&t275) { break; }
						let t281 = shr64(x27, (x38 as u64) as u32);
						let t282 = lo(t281) & t85;
						let t283 = eq64(cat_w(t282, Z2), splat64(0u64));
						let t284 = t275 & t283;
						let mut t285: R<2> = t283;
						if any(&t284) {
							let t286 = i44b98b27539ae1db(l, lid0, t284, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, x4, x24, x38, x12, x22, x13);
							t285 = bsl_r(t284, t286, t285);
						}
						let t287 = t275 & t285;
						{
							let t288 = splat(x38);
							x36 = bsl_r(t287, t288, x36);
						}
						let t289 = t275 & live;
						let t290 = x38;
						x38 = x38.wrapping_add(1u32);
					}
					let t291 = ceq_r(x36, t47);
					let t292 = t272 & t291;
					if any(&t292) {
						x39 = 0u32;
						let mut t293 = t292;
						loop {
							let t294 = splat(x39);
							let t295 = clt_r(t294, x11);
							let t296 = ceq_r(x36, t47);
							let t297 = t295 & t296;
							t293 = t293 & t297;
							if !any(&t293) { break; }
							let t298 = shr64(x27, (x39 as u64) as u32);
							let t299 = lo(t298) & t85;
							let t300 = eq64(cat_w(t299, Z2), splat64(0u64));
							let t301 = t293 & t300;
							let mut t302: R<2> = t300;
							if any(&t301) {
								let t303 = splat(x39);
								let t304 = i14ce50b5449b24fb(l, lid0, t301, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, t303, x27, x4, x24);
								let t305 = !t304;
								t302 = bsl_r(t301, t305, t302);
							}
							let t306 = t293 & t302;
							{
								let t307 = splat(x39);
								x36 = bsl_r(t306, t307, x36);
							}
							let t308 = t293 & live;
							let t309 = x39;
							x39 = x39.wrapping_add(1u32);
						}
						x40 = 0u32;
						let mut t310 = t292;
						loop {
							let t311 = bits(&t310);
							if t311.count_ones() <= 2 {
								let mut t312 = t311;
								while t312 != 0 {
									let j = t312.trailing_zeros() as usize;
									t312 &= t312 - 1;
									let t313 = words2(x11);
									let mut x11_j: u32 = t313[j];
									let t314 = words4(x27);
									let mut x27_j: u64 = (t314[8 + j] as u64) << 32 | t314[j] as u64;
									let t315 = words2(x36);
									let mut x36_j: u32 = t315[j];
									let mut x40_j: u32 = x40;
									loop {
										let mut t316: bool = x40_j < x11_j;
										if t316 {
											t316 = x36_j == 4294967295u32;
										}
										if !t316 { break; }
										if (((((x27_j).wrapping_shr((((x40_j) as u64)) as u32)) & (1u64))) == (0u64)) {
											x36_j = x40_j;
										}
										let t317 = x40_j;
										x40_j = x40_j.wrapping_add(1u32);
									}
									let mut t318 = words2(x36);
									t318[j] = x36_j as u32;
									x36 = regs2(t318);
								}
								break;
							}
							let t319 = splat(x40);
							let t320 = clt_r(t319, x11);
							let t321 = ceq_r(x36, t47);
							let t322 = t320 & t321;
							t310 = t310 & t322;
							if !any(&t310) { break; }
							let t323 = shr64(x27, (x40 as u64) as u32);
							let t324 = lo(t323) & t85;
							let t325 = eq64(cat_w(t324, Z2), splat64(0u64));
							let t326 = t310 & t325;
							{
								let t327 = splat(x40);
								x36 = bsl_r(t326, t327, x36);
							}
							let t328 = t310 & live;
							let t329 = x40;
							x40 = x40.wrapping_add(1u32);
						}
						let mut t330 = splat(if x7 { u32::MAX } else { 0 });
						if (x7) {
							t330 = ib529c0c554a33167(l, lid0, t292, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, x36);
						}
						let t331 = t292 & t330;
						if any(&t331) {
							x41 = t47;
							x42 = 0u32;
							let mut t332 = t331;
							loop {
								let t333 = ceq_r(x41, t47);
								let t334: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x42 < 64u32 { u32::MAX } else { 0 }), t333[r])));
								t332 = t332 & t334;
								if !any(&t332) { break; }
								let t335 = splat(x42);
								let t336 = x6 + t335;
								let t337 = ix_on(t332, t336);
								x43 = ld_u8(x5 as *const u8, t337, 1);
								let t338 = clt_r(x43, x11);
								let t339: R<2> = lo(x43);
								let t340 = shrv64(x27, t339);
								let t341 = lo(t340) & t85;
								let t342 = eq64(cat_w(t341, Z2), splat64(0u64));
								let t343 = t338 & t342;
								let t344 = t332 & t343;
								let mut t345: R<2> = t343;
								if any(&t344) {
									let t346 = ib529c0c554a33167(l, lid0, t344, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, x43);
									t345 = bsl_r(t344, t346, t345);
								}
								let t347 = t332 & t345;
								let mut t348: R<2> = t345;
								if any(&t347) {
									let t349 = i14ce50b5449b24fb(l, lid0, t347, x0, x1, x8.as_mut_ptr() as *const u8, 0u32, x43, x27, x4, x24);
									let t350 = !t349;
									t348 = bsl_r(t347, t350, t348);
								}
								let t351 = t332 & t348;
								{
									x41 = bsl_r(t351, x43, x41);
								}
								let t352 = t332 & live;
								let t353 = x42;
								x42 = x42.wrapping_add(1u32);
							}
							let t354 = cne_r(x41, t47);
							let t355 = t331 & t354;
							{
								x36 = bsl_r(t355, x41, x36);
							}
						}
					}
				}
				let t356: R<2> = lo(x36);
				let t357 = shlv64(splat64(1u64), t356);
				let t358 = x27 | t357;
				x27 = bsl_w(t265, t358, x27);
				let t359 = splat64(x1 as usize as u64);
				x44 = ibf5c35ea65c5f29a(l, lid0, t265, x0, t359, x8.as_mut_ptr() as *const u8, 0u32, x36);
				let t360 = splat64(x1 as usize as u64);
				let t361 = x8.as_mut_ptr() as *const u8;
				ia60fcf037ffa9099(l, lid0, t265, x0, t360, t361, 0u32, x44, &mut x45, &mut x46);
				let t362 = splat64(x1 as usize as u64);
				x47 = if5b8ea083169c527(l, lid0, t265, x0, t362, x8.as_mut_ptr() as *const u8, 0u32, x44);
				let t363 = splat64(x1 as usize as u64);
				x48 = i70eef726af2808da(l, lid0, t265, x0, t363, x8.as_mut_ptr() as *const u8, 0u32, x44);
				let t364 = splat64(x1 as usize as u64);
				x49 = ia4a9bd3923c9bf4c(l, lid0, t265, x0, t364, x8.as_mut_ptr() as *const u8, 0u32, x44);
				let t365 = eq64(x47, x18);
				let t366 = t265 & t365;
				if any(&t366) {
					x50 = x24;
					x51 = idadfd8d37cdb6fff(l, lid0, t366, x0, x1, x4, x24, x9, x10, x44, &mut x25, &mut x50);
					let t367 = cne_r(x51, t48);
					let t368 = t366 & t367;
					{
						res = bsl_r(t368, x51, res);
						live = live & !t368;
					}
					let t369: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t366[r], live[r]), t268[r])));
					if any(&t369) {
						x24 = bsl_r(t369, x50, x24);
						t268 = t268 | t369;
					}
				}
				let t370: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t265[r], live[r]), t268[r])));
				if any(&t370) {
					let t371 = cne_r(x19, t47);
					x52 = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x35 == 0u32 { u32::MAX } else { 0 }), t371[r])));
					let t372 = ceq_r(x19, t47);
					let t373 = eq64(x47, x16);
					let t374 = t372 | t373;
					let mut t375 = Z2;
					let t376 = t370 & t374;
					let t377 = t370 & !t374;
					{
						t375 = bsl_r(t376, t48, t375);
					}
					{
						let mut t378 = Z2;
						let t379 = t377 & x52;
						let t380 = t377 & !x52;
						{
							t378 = bsl_r(t379, t124, t378);
						}
						{
							let t381 = clt_r(x36, x19);
							let mut t382 = Z2;
							let t383 = t380 & t381;
							let t384 = t380 & !t381;
							{
								t382 = bsl_r(t383, t92, t382);
							}
							{
								let t385 = splat(3u32);
								t382 = bsl_r(t384, t385, t382);
							}
							t378 = bsl_r(t380, t382, t378);
						}
						t375 = bsl_r(t377, t378, t375);
					}
					x53 = t375;
					x54 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x55 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					x56 = 0u32;
					let mut t386 = t370;
					loop {
						let t387 = splat(x56);
						let t388 = clt_r(t387, x49);
						t386 = t386 & t388;
						if !any(&t386) { break; }
						let t389 = splat64(x1 as usize as u64);
						let t390 = splat(x56);
						let t391 = x8.as_mut_ptr() as *const u8;
						x58 = i7962c6eeff60a577(l, lid0, t386, x0, t389, t391, 0u32, x44, t390, &mut x57);
						let t392 = ceq_r(x58, t48);
						let t393 = t386 & t392;
						{
							res = bsl_r(t393, t96, res);
							live = live & !t393;
						}
						let t394 = t386 & live;
						if any(&t394) {
							let t395 = ceq_r(x58, t85);
							let t396 = t394 & t395;
							let mut t397: R<2> = t395;
							if any(&t396) {
								let t398: R<2>;
								let t399 = bits(&t396);
								if t399.count_ones() <= 2 {
									let t400 = words2(x4);
									let t401 = words2(x24);
									let t402 = words4(x57);
									let mut t403 = [0u32; 8];
									let mut t404 = t399;
									while t404 != 0 {
										let j = t404.trailing_zeros() as usize;
										t404 &= t404 - 1;
										let t405 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t400[j], t401[j], ((t402[8 + j] as u64) << 32 | t402[j] as u64) as i64);
										t403[j] = t405;
									}
									t398 = regs2(t403);
								} else {
									t398 = i54bcb1da4862f156(l, lid0, t396, x1, x4, x24, x57);
								}
								let t406 = ceq_r(t398, t47);
								t397 = bsl_r(t396, t406, t397);
							}
							let t407 = t394 & t397;
							{
								let t408 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x54 = bsl_r(t407, t408, x54);
							}
							let t409 = splat(6u32);
							let t410 = ceq_r(x58, t409);
							let t411 = t394 & t410;
							{
								let t412 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x55 = bsl_r(t411, t412, x55);
							}
						}
						let t413 = t386 & live;
						let t414 = x56;
						x56 = x56.wrapping_add(1u32);
						t386 = t386 & live;
					}
					let t415: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t370[r], live[r]), t268[r])));
					if any(&t415) {
						let t416 = eq64(x47, x16);
						let mut t417 = Z2;
						let t418 = t415 & t416;
						let t419 = t415 & !t416;
						{
							t417 = bsl_r(t418, t47, t417);
						}
						if any(&t419) {
							let t420: R<2>;
							let t421 = bits(&t419);
							if t421.count_ones() <= 2 {
								let t422 = words4(x48);
								let t423 = words2(x49);
								let mut t424 = [0u32; 8];
								let mut t425 = t421;
								while t425 != 0 {
									let j = t425.trailing_zeros() as usize;
									t425 &= t425 - 1;
									let t426 = i0eb8d705886288cd(l, lid0, splat(u32::MAX), x1, ((t422[8 + j] as u64) << 32 | t422[j] as u64) as i64, t423[j]);
									t424[j] = t426;
								}
								t420 = regs2(t424);
							} else {
								let t427 = splat64(x1 as usize as u64);
								t420 = iec951196566f6949(l, lid0, t419, t427, x48, x49);
							}
							t417 = bsl_r(t419, t420, t417);
						}
						x59 = t417;
						x62 = t48;
						let t428 = eq64(x47, x16);
						let t429 = t415 & t428;
						if any(&t429) {
							x63 = t47;
							x64 = 0u32;
							let mut t430 = t429;
							loop {
								let t431 = ceq_r(x63, t47);
								let t432: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x64 < 6u32 { u32::MAX } else { 0 }), t431[r])));
								t430 = t430 & t432;
								if !any(&t430) { break; }
								let t433: R<4>;
								let t434 = bits(&t430);
								if t434.count_ones() <= 2 {
									let mut t435 = [0u32; 16];
									let mut t436 = t434;
									while t436 != 0 {
										let j = t436.trailing_zeros() as usize;
										t436 &= t436 - 1;
										let t437 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x64));
										let t438: u64 = t437 as u64;
										t435[j] = t438 as u32;
										t435[8 + j] = (t438 >> 32) as u32;
									}
									t433 = regs4(t435);
								} else {
									let t439 = i2d811dd0d40d6ed8(l, lid0, t430, x1, 7u32.wrapping_add(x64));
									t433 = splat64(t439 as u64);
								}
								let t440 = ne64(t433, splat64(0i64 as u64));
								let t441 = t430 & t440;
								let mut t442: R<2> = t440;
								if any(&t441) {
									let t443: R<4>;
									let t444 = bits(&t441);
									if t444.count_ones() <= 2 {
										let mut t445 = [0u32; 16];
										let mut t446 = t444;
										while t446 != 0 {
											let j = t446.trailing_zeros() as usize;
											t446 &= t446 - 1;
											let t447 = i2d811dd0d40d6ed8(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x64));
											let t448: u64 = t447 as u64;
											t445[j] = t448 as u32;
											t445[8 + j] = (t448 >> 32) as u32;
										}
										t443 = regs4(t445);
									} else {
										let t449 = i2d811dd0d40d6ed8(l, lid0, t441, x1, 7u32.wrapping_add(x64));
										t443 = splat64(t449 as u64);
									}
									let t450 = eq64(t443, x48);
									t442 = bsl_r(t441, t450, t442);
								}
								let t451 = t430 & t442;
								{
									let t452 = splat(x64);
									x63 = bsl_r(t451, t452, x63);
								}
								let t453 = t430 & live;
								let t454 = x64;
								x64 = x64.wrapping_add(1u32);
							}
							let t455 = ceq_r(x63, t47);
							let t456 = t429 & t455;
							{
								let t457 = splat(7u32);
								res = bsl_r(t456, t457, res);
								live = live & !t456;
							}
							let t458: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t429[r], live[r]), t268[r])));
							if any(&t458) {
								let t459 = x54 | x55;
								let t460 = t458 & t459;
								{
									let t461 = splat(5u32);
									res = bsl_r(t460, t461, res);
									live = live & !t460;
								}
								let t462: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t458[r], live[r]), t268[r])));
								if any(&t462) {
									let t463 = splat(5u32);
									x60 = bsl_r(t462, t463, x60);
									x61 = bsl_r(t462, x63, x61);
								}
							}
						}
						let t464 = t415 & !t428;
						if any(&t464) {
							let t465 = eq64(x47, x17);
							let t466 = t464 & t465;
							if any(&t466) {
								let t467 = !x52;
								let t468 = t467 & x54;
								let t469 = t466 & t468;
								{
									res = bsl_r(t469, t92, res);
									live = live & !t469;
								}
								let t470: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t466[r], live[r]), t268[r])));
								if any(&t470) {
									let mut t471 = Z2;
									let t472 = t470 & x52;
									let t473 = t470 & !x52;
									{
										t471 = bsl_r(t472, t85, t471);
									}
									{
										t471 = bsl_r(t473, t92, t471);
									}
									x60 = bsl_r(t470, t471, x60);
									let t474 = ceq_r(x59, t47);
									let mut t475 = Z2;
									let t476 = t470 & t474;
									let t477 = t470 & !t474;
									{
										let t478 = splat(255u32);
										t475 = bsl_r(t476, t478, t475);
									}
									{
										t475 = bsl_r(t477, x59, t475);
									}
									x61 = bsl_r(t470, t475, x61);
									x62 = bsl_r(t470, t85, x62);
								}
							}
							let t479 = t464 & !t465;
							if any(&t479) {
								let t480 = !x12;
								let t481 = x55 & t480;
								let t482 = !x22;
								let t483 = t481 & t482;
								let t484 = x54 | t483;
								let t485 = t479 & !t484;
								let mut t486: R<2> = t484;
								if any(&t485) {
									let t487 = !x12;
									let t488 = t485 & t487;
									let mut t489: R<2> = t487;
									if any(&t488) {
										let t490 = eq64(x48, x13);
										let t491 = t488 & !t490;
										let mut t492: R<2> = t490;
										if any(&t491) {
											let t493 = i716b424fdf467c2e(l, lid0, t491, x0, x48);
											t492 = bsl_r(t491, t493, t492);
										}
										t489 = bsl_r(t488, t492, t489);
									}
									t486 = bsl_r(t485, t489, t486);
								}
								x65 = t486;
								let t494 = x65 & x26;
								let t495 = x52 | t494;
								let mut t496 = Z2;
								let t497 = t479 & t495;
								let t498 = t479 & !t495;
								{
									t496 = bsl_r(t497, t85, t496);
								}
								{
									let mut t499 = Z2;
									let t500 = t498 & x65;
									let t501 = t498 & !x65;
									{
										t499 = bsl_r(t500, t124, t499);
									}
									{
										let t502 = splat(3u32);
										t499 = bsl_r(t501, t502, t499);
									}
									t496 = bsl_r(t498, t499, t496);
								}
								x60 = bsl_r(t479, t496, x60);
								let t503 = ceq_r(x59, t47);
								let mut t504 = Z2;
								let t505 = t479 & t503;
								let t506 = t479 & !t503;
								{
									let t507 = splat(255u32);
									t504 = bsl_r(t505, t507, t504);
								}
								{
									t504 = bsl_r(t506, x59, t504);
								}
								x61 = bsl_r(t479, t504, x61);
							}
						}
						let t508: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t415[r], live[r]), t268[r])));
						if any(&t508) {
							x66 = t47;
							x67 = splat(255u32);
							let t509 = ceq_r(x60, t85);
							let t510 = ceq_r(x60, t124);
							let t511 = t509 | t510;
							let t512 = t508 & t511;
							if any(&t512) {
								let t513 = ceq_r(x59, t47);
								let mut t514 = Z2;
								let t515 = t512 & t513;
								let t516 = t512 & !t513;
								{
									t514 = bsl_r(t515, t47, t514);
								}
								if any(&t516) {
									let t517: R<2>;
									let t518 = bits(&t516);
									if t518.count_ones() <= 2 {
										let t519 = words2(x59);
										let mut t520 = [0u32; 8];
										let mut t521 = t518;
										while t521 != 0 {
											let j = t521.trailing_zeros() as usize;
											t521 &= t521 - 1;
											let t522 = icf4397005e52595b(l, lid0, splat(u32::MAX), t519[j]);
											t520[j] = t522;
										}
										t517 = regs2(t520);
									} else {
										t517 = i85d1fdb37ae7eb81(l, lid0, t516, x59);
									}
									t514 = bsl_r(t516, t517, t514);
								}
								x68 = t514;
								x69 = t47;
								let t523 = cne_r(x68, t47);
								let t524 = t512 & t523;
								if any(&t524) {
									let t525 = splat64(x1 as usize as u64);
									let t526 = x8.as_mut_ptr() as *const u8;
									let t527 = i7962c6eeff60a577(l, lid0, t524, x0, t525, t526, 0u32, x44, x68, &mut x70);
									let t528 = ceq_r(t527, t85);
									let t529 = t524 & t528;
									if any(&t529) {
										let t530: R<2>;
										let t531 = bits(&t529);
										if t531.count_ones() <= 2 {
											let t532 = words2(x4);
											let t533 = words2(x24);
											let t534 = words4(x70);
											let mut t535 = [0u32; 8];
											let mut t536 = t531;
											while t536 != 0 {
												let j = t536.trailing_zeros() as usize;
												t536 &= t536 - 1;
												let t537 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t532[j], t533[j], ((t534[8 + j] as u64) << 32 | t534[j] as u64) as i64);
												t535[j] = t537;
											}
											t530 = regs2(t535);
										} else {
											t530 = i54bcb1da4862f156(l, lid0, t529, x1, x4, x24, x70);
										}
										x71 = t530;
										let t538 = cne_r(x71, t47);
										let t539 = t529 & t538;
										if any(&t539) {
											let t540 = x71 + t85;
											let t541 = t92 * t540;
											let t542 = x4 + t541;
											let t543 = ix_on(t539, t542);
											x72 = ld_u32(x1 as *const u8, t543, 1);
											let t544: R<2>;
											let t545 = bits(&t539);
											if t545.count_ones() <= 2 {
												let t546 = words2(x72);
												let mut t547 = [0u32; 8];
												let mut t548 = t545;
												while t548 != 0 {
													let j = t548.trailing_zeros() as usize;
													t548 &= t548 - 1;
													let t549 = ia25fcd562dabfb73(l, lid0, splat(u32::MAX), t546[j]);
													t547[j] = t549;
												}
												t544 = regs2(t547);
											} else {
												t544 = i08a8dcbf66ebc119(l, lid0, t539, x72);
											}
											let t550 = splat(6u32);
											let t551 = clt_r(t544, t550);
											let t552 = t539 & t551;
											let mut t553: R<2> = t551;
											if any(&t552) {
												let t554: R<2>;
												let t555 = bits(&t552);
												if t555.count_ones() <= 2 {
													let t556 = words2(x72);
													let mut t557 = [0u32; 8];
													let mut t558 = t555;
													while t558 != 0 {
														let j = t558.trailing_zeros() as usize;
														t558 &= t558 - 1;
														let t559 = i0e1cf35503f2806a(l, lid0, splat(u32::MAX), t556[j]);
														t557[j] = t559;
													}
													t554 = regs2(t557);
												} else {
													t554 = i573ef13bf854d876(l, lid0, t552, x72);
												}
												let t560: R<2>;
												let t561 = bits(&t552);
												if t561.count_ones() <= 2 {
													let t562 = words2(x72);
													let mut t563 = [0u32; 8];
													let mut t564 = t561;
													while t564 != 0 {
														let j = t564.trailing_zeros() as usize;
														t564 &= t564 - 1;
														let t565 = ia25fcd562dabfb73(l, lid0, splat(u32::MAX), t562[j]);
														t563[j] = t565;
													}
													t560 = regs2(t563);
												} else {
													t560 = i08a8dcbf66ebc119(l, lid0, t552, x72);
												}
												let t566: R<2>;
												let t567 = bits(&t552);
												if t567.count_ones() <= 2 {
													let t568 = words2(t560);
													let mut t569 = [0u32; 8];
													let mut t570 = t567;
													while t570 != 0 {
														let j = t570.trailing_zeros() as usize;
														t570 &= t570 - 1;
														let t571 = icf4397005e52595b(l, lid0, splat(u32::MAX), t568[j]);
														t569[j] = t571;
													}
													t566 = regs2(t569);
												} else {
													t566 = i85d1fdb37ae7eb81(l, lid0, t552, t560);
												}
												let t572 = ceq_r(t554, t566);
												t553 = bsl_r(t552, t572, t553);
											}
											let t573 = t539 & t553;
											{
												x69 = bsl_r(t573, x72, x69);
											}
										}
									}
								}
								let t574 = cne_r(x69, t47);
								let t575 = t512 & t574;
								{
									let t576: R<2>;
									let t577 = bits(&t575);
									if t577.count_ones() <= 2 {
										let t578 = words2(x69);
										let mut t579 = [0u32; 8];
										let mut t580 = t577;
										while t580 != 0 {
											let j = t580.trailing_zeros() as usize;
											t580 &= t580 - 1;
											let t581 = ia7539ad540ac8326(l, lid0, splat(u32::MAX), t578[j]);
											t579[j] = t581;
										}
										t576 = regs2(t579);
									} else {
										t576 = ia483ae27748a776f(l, lid0, t575, x69);
									}
									x67 = bsl_r(t575, t576, x67);
								}
								let t582 = t512 & !t574;
								{
									let t583 = splat(6u32);
									let t584 = ceq_r(x59, t583);
									let t585 = x12 & t584;
									let t586 = !t585;
									let t587 = t586 | x52;
									let t588 = t582 & t587;
									{
										x66 = bsl_r(t588, x25, x66);
										x67 = bsl_r(t588, x25, x67);
										let t589 = x25;
										x25 = x25 - t588;
									}
								}
							}
							let t590 = splat64(x1 as usize as u64);
							x73 = ia9a266d3c9bdcd5d(l, lid0, t508, x0, t590, x8.as_mut_ptr() as *const u8, 0u32, x44);
							let t591 = ceq_r(x73, t47);
							let mut t592 = Z2;
							let t593 = t508 & t591;
							let t594 = t508 & !t591;
							{
								t592 = bsl_r(t593, t48, t592);
							}
							if any(&t594) {
								let t595: R<2>;
								let t596 = bits(&t594);
								if t596.count_ones() <= 2 {
									let t597 = words2(x73);
									let mut t598 = [0u32; 8];
									let mut t599 = t596;
									while t599 != 0 {
										let j = t599.trailing_zeros() as usize;
										t599 &= t599 - 1;
										let t600 = i9b49dc4b75345b9c(l, lid0, splat(u32::MAX), x1, t597[j], 12u32);
										t598[j] = t600;
									}
									t595 = regs2(t598);
								} else {
									let t601 = splat64(x1 as usize as u64);
									t595 = i1d6107b802806e0e(l, lid0, t594, t601, x73, 12u32);
								}
								t592 = bsl_r(t594, t595, t592);
							}
							x74 = t592;
							let t602 = splat64(x1 as usize as u64);
							x75 = i298280097249a5bc(l, lid0, t508, x0, t602, x8.as_mut_ptr() as *const u8, 0u32, x44);
							let t603 = t92 * x24;
							let t604 = x4 + t603;
							let t605 = words2(t604);
							stj_u32(t508, x60, |j| (x1 as *mut u8).add(t605[j] as usize * 1));
							let t606: R<2> = lo(x48);
							let t607 = x24 + t85;
							let t608 = t92 * t607;
							let t609 = x4 + t608;
							let t610 = words2(t609);
							stj_u32(t508, t606, |j| (x1 as *mut u8).add(t610[j] as usize * 1));
							let t611 = x24 + t124;
							let t612 = t92 * t611;
							let t613 = x4 + t612;
							let t614 = words2(t613);
							stj_u32(t508, x49, |j| (x1 as *mut u8).add(t614[j] as usize * 1));
							let t615: R<2> = lo(x45);
							let t616 = x24 + t92;
							let t617 = t92 * t616;
							let t618 = x4 + t617;
							let t619 = words2(t618);
							stj_u32(t508, t615, |j| (x1 as *mut u8).add(t619[j] as usize * 1));
							let t620: R<2> = lo(x46);
							let t621 = splat(5u32);
							let t622 = x24 + t621;
							let t623 = t92 * t622;
							let t624 = x4 + t623;
							let t625 = words2(t624);
							stj_u32(t508, t620, |j| (x1 as *mut u8).add(t625[j] as usize * 1));
							let t626 = splat(6u32);
							let t627 = x24 + t626;
							let t628 = t92 * t627;
							let t629 = x4 + t628;
							let t630 = words2(t629);
							stj_u32(t508, x66, |j| (x1 as *mut u8).add(t630[j] as usize * 1));
							x76 = t48;
							x77 = 0u32;
							let mut t631 = t508;
							loop {
								let t632 = splat(x77);
								let t633 = clt_r(t632, x49);
								t631 = t631 & t633;
								if !any(&t631) { break; }
								let t634 = splat64(x1 as usize as u64);
								let t635 = splat(x77);
								let t636 = x8.as_mut_ptr() as *const u8;
								x79 = i7962c6eeff60a577(l, lid0, t631, x0, t634, t636, 0u32, x44, t635, &mut x78);
								x80 = t48;
								let t637 = x24 + t96;
								let t638 = splat(4u32.wrapping_mul(x77));
								x81 = t637 + t638;
								let t639 = t92 * x81;
								let t640 = x4 + t639;
								let t641 = words2(t640);
								stj_u32(t631, t48, |j| (x1 as *mut u8).add(t641[j] as usize * 1));
								let t642 = ceq_r(x79, t85);
								let t643 = t631 & t642;
								if any(&t643) {
									let t644: R<2>;
									let t645 = bits(&t643);
									if t645.count_ones() <= 2 {
										let t646 = words2(x4);
										let t647 = words2(x81);
										let t648 = words4(x78);
										let mut t649 = [0u32; 8];
										let mut t650 = t645;
										while t650 != 0 {
											let j = t650.trailing_zeros() as usize;
											t650 &= t650 - 1;
											let t651 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t646[j], t647[j], ((t648[8 + j] as u64) << 32 | t648[j] as u64) as i64);
											t649[j] = t651;
										}
										t644 = regs2(t649);
									} else {
										t644 = i54bcb1da4862f156(l, lid0, t643, x1, x4, x81, x78);
									}
									x82 = t644;
									let t652 = cne_r(x82, t47);
									let t653 = cge_r(x82, x24);
									let t654 = t652 & t653;
									let t655 = t643 & t654;
									if any(&t655) {
										let t656 = splat(3u32);
										x79 = bsl_r(t655, t656, x79);
										let t657 = x82 + t85;
										let t658 = t92 * t657;
										let t659 = x4 + t658;
										let t660 = ix_on(t655, t659);
										let t661 = ld_u32(x1 as *const u8, t660, 1);
										x80 = bsl_r(t655, t661, x80);
									}
									let t662 = t643 & !t654;
									if any(&t662) {
										let t663 = cne_r(x82, t47);
										let t664 = t662 & t663;
										if any(&t664) {
											x79 = bsl_r(t664, t124, x79);
											let t665 = x82 + t85;
											let t666 = t92 * t665;
											let t667 = x4 + t666;
											let t668 = ix_on(t664, t667);
											let t669 = ld_u32(x1 as *const u8, t668, 1);
											x80 = bsl_r(t664, t669, x80);
										}
										let t670 = t662 & !t663;
										{
											let t671 = cne_r(x59, t47);
											let t672 = x12 & t671;
											let t673 = splat(if x77 == 0u32 { u32::MAX } else { 0 });
											let t674 = t672 & t673;
											let t675 = t670 & t674;
											{
												let t676: R<2>;
												let t677 = bits(&t675);
												if t677.count_ones() <= 2 {
													let mut t678 = [0u32; 8];
													let mut t679 = t677;
													while t679 != 0 {
														let j = t679.trailing_zeros() as usize;
														t679 &= t679 - 1;
														let t680 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
														t678[j] = t680;
													}
													t676 = regs2(t678);
												} else {
													let t681 = i1810c14a5cd977f1(l, lid0, t675, 255u32, 255u32, 0u32);
													t676 = splat(t681);
												}
												x80 = bsl_r(t675, t676, x80);
											}
											let t682 = t670 & !t674;
											{
												let t683 = ceq_r(x59, t47);
												let mut t684 = Z2;
												let t685 = t682 & t683;
												let t686 = t682 & !t683;
												{
													let t687 = splat(254u32);
													t684 = bsl_r(t685, t687, t684);
												}
												{
													t684 = bsl_r(t686, x59, t684);
												}
												let t688: R<2>;
												let t689 = bits(&t682);
												if t689.count_ones() <= 2 {
													let t690 = words2(x67);
													let t691 = words2(t684);
													let mut t692 = [0u32; 8];
													let mut t693 = t689;
													while t693 != 0 {
														let j = t693.trailing_zeros() as usize;
														t693 &= t693 - 1;
														let t694 = i1810c14a5cd977f1(l, lid0, splat(u32::MAX), t690[j], t691[j], x77);
														t692[j] = t694;
													}
													t688 = regs2(t692);
												} else {
													t688 = ice59b9c68fba87dd(l, lid0, t682, x67, t684, x77);
												}
												x80 = bsl_r(t682, t688, x80);
											}
										}
									}
								}
								let t695 = ceq_r(x79, t124);
								let t696 = ceq_r(x79, t92);
								let t697 = t695 | t696;
								let t698 = ceq_r(x79, t621);
								let t699 = t697 | t698;
								let t700 = t631 & t699;
								{
									let t701 = splat(1u32.wrapping_shl(x77 as u32));
									let t702 = x76 | t701;
									x76 = bsl_r(t700, t702, x76);
								}
								let t703 = t92 * x81;
								let t704 = x4 + t703;
								let t705 = words2(t704);
								stj_u32(t631, x79, |j| (x1 as *mut u8).add(t705[j] as usize * 1));
								let t706 = x81 + t85;
								let t707 = t92 * t706;
								let t708 = x4 + t707;
								let t709 = words2(t708);
								stj_u32(t631, x80, |j| (x1 as *mut u8).add(t709[j] as usize * 1));
								let t710: R<2> = lo(x78);
								let t711 = x81 + t124;
								let t712 = t92 * t711;
								let t713 = x4 + t712;
								let t714 = words2(t713);
								stj_u32(t631, t710, |j| (x1 as *mut u8).add(t714[j] as usize * 1));
								let t715 = shr64(x78, 32u64 as u32);
								let t716: R<2> = lo(t715);
								let t717 = splat(3u32);
								let t718 = x81 + t717;
								let t719 = t92 * t718;
								let t720 = x4 + t719;
								let t721 = words2(t720);
								stj_u32(t631, t716, |j| (x1 as *mut u8).add(t721[j] as usize * 1));
								let t722 = t631 & live;
								let t723 = x77;
								x77 = x77.wrapping_add(1u32);
							}
							let t724: R<2> = R(core::array::from_fn(|r| vshlq_u32(t85[r], vreinterpretq_s32_u32(vandq_u32(x74[r], vdupq_n_u32(31))))));
							x83 = t724 - t85;
							let t725: R<2> = R(core::array::from_fn(|r| vshlq_u32(x53[r], vdupq_n_s32((8u32 & 31) as i32))));
							let t726 = x61 | t725;
							let t727: R<2> = R(core::array::from_fn(|r| vshlq_u32(x62[r], vdupq_n_s32((16u32 & 31) as i32))));
							let t728 = t726 | t727;
							let t729 = x76 & x83;
							let t730 = ceq_r(t729, x83);
							let t731 = x75 & t730;
							let mut t732 = Z2;
							let t733 = t508 & t731;
							let t734 = t508 & !t731;
							{
								let t735 = splat(536870912u32);
								t732 = bsl_r(t733, t735, t732);
							}
							{
								t732 = bsl_r(t734, t48, t732);
							}
							let t736 = t728 | t732;
							let t737 = splat(3u32);
							let t738 = x24 + t737;
							let t739 = t92 * t738;
							let t740 = x4 + t739;
							let t741 = words2(t740);
							stj_u32(t508, t736, |j| (x1 as *mut u8).add(t741[j] as usize * 1));
							let t742 = splat(7u32);
							let t743 = x24 + t742;
							let t744 = t92 * t743;
							let t745 = x4 + t744;
							let t746 = words2(t745);
							stj_u32(t508, x76, |j| (x1 as *mut u8).add(t746[j] as usize * 1));
							let t747 = t92 * x49;
							let t748 = t96 + t747;
							let t749 = x24 + t748;
							x24 = bsl_r(t508, t749, x24);
							let t750 = ne64(x47, x16);
							let t751 = t508 & t750;
							{
								let t752 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								x26 = bsl_r(t751, t752, x26);
							}
						}
					}
				}
				let t753 = t265 & live;
				let t754 = x35;
				x35 = x35.wrapping_add(1u32);
				t265 = t265 & live;
			}
			if any(&live) {
				let t755 = live & x22;
				if any(&t755) {
					let t756 = t92 * x24;
					let t757 = x4 + t756;
					let t758 = words2(t757);
					stj_u32(t755, t96, |j| (x1 as *mut u8).add(t758[j] as usize * 1));
					let t759: R<2> = lo(x13);
					let t760 = x24 + t85;
					let t761 = t92 * t760;
					let t762 = x4 + t761;
					let t763 = words2(t762);
					stj_u32(t755, t759, |j| (x1 as *mut u8).add(t763[j] as usize * 1));
					let t764 = x24 + t124;
					let t765 = t92 * t764;
					let t766 = x4 + t765;
					let t767 = words2(t766);
					stj_u32(t755, t48, |j| (x1 as *mut u8).add(t767[j] as usize * 1));
					let t768 = splat(3u32);
					let t769 = x24 + t768;
					let t770 = t92 * t769;
					let t771 = x4 + t770;
					let t772 = splat(255u32);
					let t773 = words2(t771);
					stj_u32(t755, t772, |j| (x1 as *mut u8).add(t773[j] as usize * 1));
					let t774 = x24 + t92;
					let t775 = t92 * t774;
					let t776 = x4 + t775;
					let t777 = words2(t776);
					stj_u32(t755, t47, |j| (x1 as *mut u8).add(t777[j] as usize * 1));
					let t778 = splat(5u32);
					let t779 = x24 + t778;
					let t780 = t92 * t779;
					let t781 = x4 + t780;
					let t782 = words2(t781);
					stj_u32(t755, t47, |j| (x1 as *mut u8).add(t782[j] as usize * 1));
					let t783 = splat(6u32);
					let t784 = x24 + t783;
					let t785 = t92 * t784;
					let t786 = x4 + t785;
					let t787 = words2(t786);
					stj_u32(t755, t47, |j| (x1 as *mut u8).add(t787[j] as usize * 1));
					let t788 = splat(7u32);
					let t789 = x24 + t788;
					let t790 = t92 * t789;
					let t791 = x4 + t790;
					let t792 = words2(t791);
					stj_u32(t755, t48, |j| (x1 as *mut u8).add(t792[j] as usize * 1));
					let t793 = x4 + t141;
					let t794 = words2(t793);
					stj_u32(t755, x25, |j| (x1 as *mut u8).add(t794[j] as usize * 1));
					res = bsl_r(t755, t48, res);
					live = live & !t755;
				}
				if any(&live) {
					let t795 = t92 * x24;
					let t796 = x4 + t795;
					let t797 = splat(6u32);
					let t798 = words2(t796);
					stj_u32(live, t797, |j| (x1 as *mut u8).add(t798[j] as usize * 1));
					let t799: R<2> = lo(x13);
					let t800 = x24 + t85;
					let t801 = t92 * t800;
					let t802 = x4 + t801;
					let t803 = words2(t802);
					stj_u32(live, t799, |j| (x1 as *mut u8).add(t803[j] as usize * 1));
					let t804 = x24 + t124;
					let t805 = t92 * t804;
					let t806 = x4 + t805;
					let t807 = words2(t806);
					stj_u32(live, x14, |j| (x1 as *mut u8).add(t807[j] as usize * 1));
					let t808 = splat(255u32);
					let t809 = t808 | x15;
					let t810 = splat(3u32);
					let t811 = x24 + t810;
					let t812 = t92 * t811;
					let t813 = x4 + t812;
					let t814 = words2(t813);
					stj_u32(live, t809, |j| (x1 as *mut u8).add(t814[j] as usize * 1));
					let t815 = x24 + t92;
					let t816 = t92 * t815;
					let t817 = x4 + t816;
					let t818 = words2(t817);
					stj_u32(live, t47, |j| (x1 as *mut u8).add(t818[j] as usize * 1));
					let t819 = splat(5u32);
					let t820 = x24 + t819;
					let t821 = t92 * t820;
					let t822 = x4 + t821;
					let t823 = words2(t822);
					stj_u32(live, t47, |j| (x1 as *mut u8).add(t823[j] as usize * 1));
					let t824 = x24 + t797;
					let t825 = t92 * t824;
					let t826 = x4 + t825;
					let t827 = words2(t826);
					stj_u32(live, t47, |j| (x1 as *mut u8).add(t827[j] as usize * 1));
					x84 = bsl_r(live, t48, x84);
					x85 = 0u32;
					let mut t828 = live;
					loop {
						let t829 = splat(x85);
						let t830 = clt_r(t829, x14);
						t828 = t828 & t830;
						if !any(&t828) { break; }
						let t831 = x8.as_mut_ptr() as *const u8;
						x87 = ifb258d5b1b3d8a49(l, lid0, t828, x0, x1, t831, 0u32, x85, &mut x86);
						x88 = t48;
						let t832 = x24 + t96;
						let t833 = splat(4u32.wrapping_mul(x85));
						x89 = t832 + t833;
						let t834 = ceq_r(x87, t85);
						let t835 = t828 & t834;
						if any(&t835) {
							let t836: R<2>;
							let t837 = bits(&t835);
							if t837.count_ones() <= 2 {
								let t838 = words2(x4);
								let t839 = words2(x24);
								let t840 = words4(x86);
								let mut t841 = [0u32; 8];
								let mut t842 = t837;
								while t842 != 0 {
									let j = t842.trailing_zeros() as usize;
									t842 &= t842 - 1;
									let t843 = if61539b47c5bb02b(l, lid0, splat(u32::MAX), x1, t838[j], t839[j], ((t840[8 + j] as u64) << 32 | t840[j] as u64) as i64);
									t841[j] = t843;
								}
								t836 = regs2(t841);
							} else {
								t836 = i54bcb1da4862f156(l, lid0, t835, x1, x4, x24, x86);
							}
							x90 = t836;
							let t844 = ceq_r(x90, t47);
							let t845 = t835 & t844;
							{
								res = bsl_r(t845, t797, res);
								live = live & !t845;
							}
							let t846 = t835 & live;
							if any(&t846) {
								x87 = bsl_r(t846, t124, x87);
								let t847 = x90 + t85;
								let t848 = t92 * t847;
								let t849 = x4 + t848;
								let t850 = ix_on(t846, t849);
								let t851 = ld_u32(x1 as *const u8, t850, 1);
								x88 = bsl_r(t846, t851, x88);
							}
						}
						let t852 = t828 & !t834;
						if any(&t852) {
							let t853 = ceq_r(x87, t797);
							let t854 = t852 & t853;
							{
								res = bsl_r(t854, t797, res);
								live = live & !t854;
							}
							let t855 = t852 & !t853;
							if any(&t855) {
								let t856 = ceq_r(x87, t48);
								let t857 = t855 & t856;
								{
									res = bsl_r(t857, t96, res);
									live = live & !t857;
								}
							}
						}
						let t858 = t828 & live;
						if any(&t858) {
							let t859 = splat(1u32.wrapping_shl(x85 as u32));
							let t860 = x84 | t859;
							x84 = bsl_r(t858, t860, x84);
							let t861 = t92 * x89;
							let t862 = x4 + t861;
							let t863 = words2(t862);
							stj_u32(t858, x87, |j| (x1 as *mut u8).add(t863[j] as usize * 1));
							let t864 = x89 + t85;
							let t865 = t92 * t864;
							let t866 = x4 + t865;
							let t867 = words2(t866);
							stj_u32(t858, x88, |j| (x1 as *mut u8).add(t867[j] as usize * 1));
							let t868: R<2> = lo(x86);
							let t869 = x89 + t124;
							let t870 = t92 * t869;
							let t871 = x4 + t870;
							let t872 = words2(t871);
							stj_u32(t858, t868, |j| (x1 as *mut u8).add(t872[j] as usize * 1));
							let t873 = shr64(x86, 32u64 as u32);
							let t874: R<2> = lo(t873);
							let t875 = x89 + t810;
							let t876 = t92 * t875;
							let t877 = x4 + t876;
							let t878 = words2(t877);
							stj_u32(t858, t874, |j| (x1 as *mut u8).add(t878[j] as usize * 1));
						}
						let t879 = t828 & live;
						let t880 = x85;
						x85 = x85.wrapping_add(1u32);
						t828 = t828 & live;
					}
					if any(&live) {
						let t881 = splat(7u32);
						let t882 = x24 + t881;
						let t883 = t92 * t882;
						let t884 = x4 + t883;
						let t885 = words2(t884);
						stj_u32(live, x84, |j| (x1 as *mut u8).add(t885[j] as usize * 1));
						let t886 = x4 + t141;
						let t887 = words2(t886);
						stj_u32(live, x25, |j| (x1 as *mut u8).add(t887[j] as usize * 1));
						res = bsl_r(live, t48, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `seq_val`.
pub(super) unsafe fn i6c4a3188e424e46d(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<2>) -> R<4> {
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x3 = i542d66b5a4a13bb3(l, lid0, live, x0b, x0i, x1b, x1i, x2);
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b as *const u8, t1, 32);
	let t3 = Z2;
	let t4 = ceq_r(t2, t3);
	let mut t5 = Z4;
	let t6 = live & t4;
	let t7 = live & !t4;
	if any(&t6) {
		let t8 = ix_on(t6, t0);
		let t9 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t8, 32);
		let t10 = ix_on(t6, t0);
		let t11 = ld_u32(x1b.wrapping_add(8u64 as usize) as *const u8, t10, 32);
		let t12 = splat(3u32);
		let t13 = cge_r(t11, t12);
		let t14 = i636ba8dcf43a2c62(l, lid0, t6, x0b, x0i, x1b, x1i, x2, t13);
		let t15: R<4>;
		let t16 = bits(&t6);
		if t16.count_ones() <= 2 {
			let t17 = words2(t9);
			let t18 = words4(x3);
			let t19 = words4(t14);
			let mut t20 = [0u32; 16];
			let mut t21 = t16;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i71d15240d8745ba2(l, lid0, splat(u32::MAX), t17[j], ((t18[8 + j] as u64) << 32 | t18[j] as u64) as i64, ((t19[8 + j] as u64) << 32 | t19[j] as u64) as i64);
				let t23: u64 = t22 as u64;
				t20[j] = t23 as u32;
				t20[8 + j] = (t23 >> 32) as u32;
			}
			t15 = regs4(t20);
		} else {
			t15 = i442736a7501b38d7(l, lid0, t6, t9, x3, t14);
		}
		t5 = bsl_w(t6, t15, t5);
	}
	{
		t5 = bsl_w(t7, x3, t5);
	}
	res = t5;
	return res;
}

/// `clif_rows_width`.
pub(super) unsafe fn i6cd2522239985681(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: u32) -> R<2> {
	let mut x4: u32 = 0;
	let [mut x3, mut x5, mut x6] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = Z2;
	x4 = 0u32;
	x3 = x1;
	x4 = x2;
	let t0 = splat64(x0 as usize as u64);
	let t1 = splat(x4);
	x5 = i20806e5a1a1214f9(l, lid0, live, t0, x3, t1);
	let t2 = ix_on(live, x5);
	x6 = ld_u32(x0 as *const u8, t2, 1);
	res = x6;
	return res;
}

/// `wave_head_claim_items_inner`.
pub(super) unsafe fn i6cf4c98fc8f33ba6(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i437ec60fb4d00375(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i437ec60fb4d00375(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `delta_key_slot`.
#[inline]
pub(super) unsafe fn i6d69a71eb8b38c81(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = x0 * splat64(11400714819323198485u64);
	let t1 = shr64(t0, 32u64 as u32);
	let t2: R<2> = lo(t1);
	res = t2 & x1;
	return res;
}

/// `rg_of`.
pub(super) unsafe fn i6d8422068c784585(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: &mut R<2>, x3: &mut R<2>, x4: &mut R<2>) -> R<2> {
	let mut x7: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(12u32);
	let t1 = x1 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	let t4 = lda_u32(t3, live);
	let t5 = splat(234881024u32);
	let t6 = t4 & t5;
	x5 = R(core::array::from_fn(|r| vshlq_u32(t6[r], vnegq_s32(vdupq_n_s32((25u32 & 31) as i32)))));
	let t7 = Z2;
	let t8 = ceq_r(x5, t7);
	let t9 = live & t8;
	{
		let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t9, t10, res);
		live = live & !t9;
	}
	if any(&live) {
		x6 = x1;
		x7 = 0u32;
		let mut t11 = live;
		loop {
			let t12 = splat(x7);
			let t13 = clt_r(t12, x5);
			t11 = t11 & t13;
			if !any(&t11) { break; }
			let t14: R<2>;
			let t15 = bits(&t11);
			if t15.count_ones() <= 2 {
				let t16 = words4(x0);
				let t17 = words2(x6);
				let mut t18 = [0u32; 8];
				let mut t19 = t15;
				while t19 != 0 {
					let j = t19.trailing_zeros() as usize;
					t19 &= t19 - 1;
					let t20 = if14152933540cd73(l, lid0, splat(u32::MAX), ((t16[8 + j] as u64) << 32 | t16[j] as u64) as usize as *const u8, t17[j]);
					t18[j] = t20;
				}
				t14 = regs2(t18);
			} else {
				t14 = i7070d7e2f660838b(l, lid0, t11, x0, x6);
			}
			x6 = bsl_r(t11, t14, x6);
			let t21 = t11 & live;
			let t22 = x7;
			x7 = x7.wrapping_add(1u32);
		}
		(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(live, x6, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
		let t23 = id465dc5f03b933f9(l, lid0, live, x0, x1, x6, &mut (*x3), &mut (*x4));
		res = bsl_r(live, t23, res);
		live = live & !live;
	}
	res
}

/// `wave_head_write_items_inner`.
pub(super) unsafe fn i6d93cd8200698ce1(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ib0b661c789cd88e0(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ib0b661c789cd88e0(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `merge_encruns_inner`.
pub(super) unsafe fn i6db7cde49bc4e4f7(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t20 = i67fb54258533faf9(l, lid0, live, t11.as_ptr() as *const u8, 0u32, t16.as_ptr() as *const u8, 0u32, x13, t19.as_ptr() as *const u8, 0u32);
		id444f7ec7de6f59e(l, lid0, live, t20.as_ptr() as *const u8, 0u32, x10);
	}
}

/// `intern_made_hash_items_n`.
#[inline]
pub(super) unsafe fn i6de3f7c1bbefd496(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = (t0.wrapping_add(320usize) as *const u32).read_unaligned().wrapping_sub((t1.wrapping_add(324usize) as *const u32).read_unaligned());
	return res;
}

/// `wv_proposed`.
pub(super) unsafe fn i6e006ebe2999beb4(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<4>, x4: R<2>) -> R<2> {
	let mut x13 = [[0u8; 208]; 8];
	let mut x8: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x11, mut x12, mut x14] = [Z2; 8];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 120);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 120);
	let t5 = id903ea0259d66032(l, lid0, live, t4, x2);
	x5 = i1a46d011370c78c3(l, lid0, live, t2, t5);
	let t6 = ix_on(live, t0);
	let t7 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t6, 120);
	x6 = i781c451ddbdf025e(l, lid0, live, t7, x2);
	let t8 = Z2;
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
	let t21 = ic0feac778f5355a9(l, lid0, live, t20, x1);
	let t22 = splat(4294967295u32);
	let t23 = i926b6ac31b2c1475(l, lid0, live, t10, t12, t14, t16, t18, x0b.wrapping_add(40u64 as usize), x0i, t21, t22, t8, t8, t8, t22);
	let t24 = ix_on(live, t0);
	let t25 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t24, 120);
	let t26 = ix_on(live, t0);
	let t27 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t26, 120);
	let t28 = ix_on(live, t0);
	let t29 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t28, 120);
	let t30 = splat(2u32);
	let t31 = i3440cf059c1b5924(l, lid0, live, t27, t29, t30);
	let t32: R<2> = lo(t31);
	let t33 = t25 + cat_w(t32, Z2);
	let t34 = lda_u32(t33, live);
	x9 = i8f09894f348f5fe2(l, lid0, live, t23.as_ptr() as *const u8, 0u32, x5, x6, t34);
	let t35 = ceq_r(x9, t22);
	let t36 = live & t35;
	{
		res = bsl_r(t36, t8, res);
		live = live & !t36;
	}
	if any(&live) {
		let t37 = splat(4u32);
		x10 = ceq_r(x6, t37);
		let t38 = ix_on(live, t0);
		let t39 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t38, 120);
		let t40: R<2>;
		let t41 = bits(&live);
		if t41.count_ones() <= 2 {
			let t42 = words4(t39);
			let t43 = words2(x5);
			let mut t44 = [0u32; 8];
			let mut t45 = t41;
			while t45 != 0 {
				let j = t45.trailing_zeros() as usize;
				t45 &= t45 - 1;
				let t46 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), ((t42[8 + j] as u64) << 32 | t42[j] as u64) as usize as *const u8, t43[j], 2u32);
				t44[j] = t46;
			}
			t40 = regs2(t44);
		} else {
			t40 = iac98e9ce7091c25a(l, lid0, live, t39, x5, 2u32);
		}
		x11 = t40;
		let t47 = ceq_r(x11, t22);
		let t48 = x10 & t47;
		let t49 = live & t48;
		{
			res = bsl_r(t49, t8, res);
			live = live & !t49;
		}
		if any(&live) {
			let mut t50 = Z2;
			let t51 = live & x10;
			let t52 = live & !x10;
			if any(&t51) {
				let t53 = ix_on(t51, t0);
				let t54 = ld_u64(x0b as *const u8, t53, 120);
				let t55: R<2>;
				let t56 = bits(&t51);
				if t56.count_ones() <= 2 {
					let t57 = words4(t54);
					let t58 = words2(x11);
					let mut t59 = [0u32; 8];
					let mut t60 = t56;
					while t60 != 0 {
						let j = t60.trailing_zeros() as usize;
						t60 &= t60 - 1;
						let t61 = ifee354f3b36d2602(l, lid0, splat(u32::MAX), ((t57[8 + j] as u64) << 32 | t57[j] as u64) as usize as *const u8, t58[j]);
						t59[j] = vgetq_lane_u32::<0>(t61[0]);
					}
					t55 = regs2(t59);
				} else {
					t55 = icc4964c5f18c2c5d(l, lid0, t51, t54, x11);
				}
				t50 = bsl_r(t51, t55, t50);
			}
			{
				t50 = bsl_r(t52, t8, t50);
			}
			x12 = t50;
			let t62 = if98810e6065349c6(l, lid0, live, t23.as_ptr() as *const u8, 0u32, x2, x5, x9);
			let t63 = words2(live);
			for j in 0..8 { if t63[j] != 0 { core::ptr::copy(((t62.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x13.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
			x14 = i4e5e18e2fe9aab18(l, lid0, live, x13.as_mut_ptr() as *const u8, 0u32);
			let mut t64 = live;
			loop {
				let t65 = cne_r(x14, t22);
				t64 = t64 & t65;
				if !any(&t64) { break; }
				let mut t66 = Z2;
				let t67 = t64 & x10;
				let mut t68: R<2> = x10;
				if any(&t67) {
					let t69 = cge_r(x14, x12);
					let t70 = t67 & !t69;
					let mut t71: R<2> = t69;
					if any(&t70) {
						let t72 = ix_on(t70, t0);
						let t73 = ld_u64(x0b as *const u8, t72, 120);
						let t74 = ifd16ebe0544f57d1(l, lid0, t70, t73, x11, x14);
						let t75 = !t74;
						t71 = bsl_r(t70, t75, t71);
					}
					t68 = bsl_r(t67, t71, t68);
				}
				let t76 = t64 & t68;
				if any(&t76) {
					t66 = t66 | t76;
				}
				let t77: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t64[r], live[r]), t66[r])));
				if any(&t77) {
					let t78 = i903a3c66284ba1ea(l, lid0, t77, t23.as_ptr() as *const u8, 0u32, x2, x5, x9, x14);
					let t79 = !t78;
					let t80 = t77 & t79;
					if any(&t80) {
						t66 = t66 | t80;
					}
					let t81: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t77[r], live[r]), t66[r])));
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
						let t94: R<2>;
						let t95 = bits(&t81);
						if t95.count_ones() <= 2 {
							let t96 = words4(t93);
							let t97 = words2(x1);
							let mut t98 = [0u32; 8];
							let mut t99 = t95;
							while t99 != 0 {
								let j = t99.trailing_zeros() as usize;
								t99 &= t99 - 1;
								let t100 = ia8c1ceacce0f0c69(l, lid0, splat(u32::MAX), ((t96[8 + j] as u64) << 32 | t96[j] as u64) as usize as *const u8, t97[j]);
								t98[j] = t100;
							}
							t94 = regs2(t98);
						} else {
							t94 = ic0feac778f5355a9(l, lid0, t81, t93, x1);
						}
						let t101 = i926b6ac31b2c1475(l, lid0, t81, t83, t85, t87, t89, t91, x0b.wrapping_add(40u64 as usize), x0i, t22, x2, x5, x9, x14, t94);
						let t102 = x4 + x7;
						let t103 = id767eae3d8b852db(l, lid0, t81, t101.as_ptr() as *const u8, 0u32, x1, 0i32 != 0, x3, t102);
						let t104 = x7 + t103;
						x7 = bsl_r(t81, t104, x7);
					}
				}
				let t105 = t64 & live;
				let t106 = i4e5e18e2fe9aab18(l, lid0, t105, x13.as_mut_ptr() as *const u8, 0u32);
				x14 = bsl_r(t105, t106, x14);
			}
			res = bsl_r(live, x7, res);
			live = live & !live;
		}
	}
	res
}

/// `wv_present`.
pub(super) unsafe fn i6e17878b31cc4215(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2b: *const u8, x2i: u32, x3: R<2>, x4: R<2>, x5: R<2>, x6: R<2>, x7: R<2>) -> R<2> {
	let mut x11: [R<4>; 16] = [Z4; 16];
	let mut x12: u32 = 0;
	let [mut x8, mut x10, mut x13, mut x14] = [Z2; 4];
	let mut x9 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iac98e9ce7091c25a(l, lid0, live, x1, x3, 1u32);
	let t1 = splat(1u32);
	x8 = t0 - t1;
	x9 = iea76f0c8991c66be(l, lid0, live, x0, x1, x3, x5, x6, x8);
	let t2 = i8c247c23cc22bd14(l, lid0, live, x2b, x2i);
	let t3 = iota(x2i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x2b.wrapping_add(48u64 as usize) as *const u8, t4, 120);
	let t6: R<2> = lo(t5);
	let t7 = lt64s(cat_w(t6, Z2), x9);
	let t8 = t2 & t7;
	let t9 = live & t8;
	{
		let t10 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t9, t10, res);
		live = live & !t9;
	}
	if any(&live) {
		let t11: R<2>;
		let t12 = bits(&live);
		if t12.count_ones() <= 2 {
			let mut t13 = [0u32; 8];
			let mut t14 = t12;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ib6294ed1fdc3a1aa(l, lid0, splat(u32::MAX), (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120)));
				t13[j] = if t15 { u32::MAX } else { 0 };
			}
			t11 = regs2(t13);
		} else {
			t11 = i8c247c23cc22bd14(l, lid0, live, x2b, x2i);
		}
		let t16 = ix_on(live, t3);
		let t17 = ld_u32(x2b.wrapping_add(48u64 as usize) as *const u8, t16, 120);
		let t18: R<2> = lo(t17);
		let t19 = eq64(x9, cat_w(t18, Z2));
		x10 = t11 & t19;
		x12 = 0u32;
		let mut t20 = live;
		loop {
			let t21 = splat(x12);
			let t22 = clt_r(t21, x8);
			t20 = t20 & t22;
			if !any(&t20) { break; }
			let t23 = splat(x12);
			let t24 = iea76f0c8991c66be(l, lid0, t20, x0, x1, x3, x5, x6, t23);
			let t25 = (x12 as u64).wrapping_mul(8u64) as usize / 8;
			x11[t25] = bsl_w(t20, t24, x11[t25]);
			let t26 = t20 & live;
			let t27 = x12;
			x12 = x12.wrapping_add(1u32);
		}
		x13 = i89f0bb591a6d4947(l, lid0, live, x0, x1, x2b, x2i, x4, &mut x11, x8);
		let t28 = Z2;
		let t29 = ceq_r(x13, t28);
		let t30 = live & t29;
		{
			let t31 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t30, t31, res);
			live = live & !t30;
		}
		if any(&live) {
			let t32 = splat(2147483648u32);
			let t33 = x13 & t32;
			let t34 = cne_r(t33, t28);
			let t35 = live & t34;
			{
				let t36 = !x10;
				res = bsl_r(t35, t36, res);
				live = live & !t35;
			}
			if any(&live) {
				let t37 = splat(268435455u32);
				let t38 = x13 & t37;
				x14 = t38 - t1;
				let t39 = live & x7;
				let mut t40: R<2> = x7;
				if any(&t39) {
					let t41: R<2>;
					let t42 = bits(&t39);
					if t42.count_ones() <= 2 {
						let t43 = words2(x4);
						let mut t44 = [0u32; 8];
						let mut t45 = t42;
						while t45 != 0 {
							let j = t45.trailing_zeros() as usize;
							t45 &= t45 - 1;
							let t46 = i96e579cacd6ed857(l, lid0, splat(u32::MAX), (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t43[j]);
							t44[j] = t46;
						}
						t41 = regs2(t44);
					} else {
						t41 = ib02e2bdb232ec22f(l, lid0, t39, x2b, x2i, x4);
					}
					let t47 = cge_r(x14, t41);
					t40 = bsl_r(t39, t47, t40);
				}
				let t48 = live & t40;
				let mut t49: R<2> = t40;
				if any(&t48) {
					let t50: R<2>;
					let t51 = bits(&t48);
					if t51.count_ones() <= 2 {
						let t52 = words2(x4);
						let mut t53 = [0u32; 8];
						let mut t54 = t51;
						while t54 != 0 {
							let j = t54.trailing_zeros() as usize;
							t54 &= t54 - 1;
							let t55 = i88757a78aa575d89(l, lid0, splat(u32::MAX), (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t52[j]);
							t53[j] = t55;
						}
						t50 = regs2(t53);
					} else {
						t50 = i1d90177fe1bf76b0(l, lid0, t48, x2b, x2i, x4);
					}
					let t56 = clt_r(x14, t50);
					t49 = bsl_r(t48, t56, t49);
				}
				let t57 = live & t49;
				let mut t58: R<2> = t49;
				if any(&t57) {
					let t59: R<2>;
					let t60 = bits(&t57);
					if t60.count_ones() <= 2 {
						let mut t61 = [0u32; 8];
						let mut t62 = t60;
						while t62 != 0 {
							let j = t62.trailing_zeros() as usize;
							t62 &= t62 - 1;
							let t63 = i7a0335b93e6afd38(l, lid0, splat(u32::MAX), (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120)));
							t61[j] = if t63 { u32::MAX } else { 0 };
						}
						t59 = regs2(t61);
					} else {
						t59 = idc387e634f61b641(l, lid0, t57, x2b, x2i);
					}
					let t64 = t57 & !t59;
					let mut t65: R<2> = t59;
					if any(&t64) {
						let t66: R<4>;
						let t67 = bits(&t64);
						if t67.count_ones() <= 2 {
							let t68 = words4(x0);
							let t69 = words2(x4);
							let mut t70 = [0u32; 16];
							let mut t71 = t67;
							while t71 != 0 {
								let j = t71.trailing_zeros() as usize;
								t71 &= t71 - 1;
								let t72 = iec06a9e3618a3b3a(l, lid0, splat(u32::MAX), ((t68[8 + j] as u64) << 32 | t68[j] as u64) as usize as *const u8, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t69[j]);
								let t73: u64 = t72 as usize as u64;
								t70[j] = t73 as u32;
								t70[8 + j] = (t73 >> 32) as u32;
							}
							t66 = regs4(t70);
						} else {
							t66 = i267111b96051d50f(l, lid0, t64, x0, x2b, x2i, x4);
						}
						let t74: R<2>;
						let t75 = bits(&t64);
						if t75.count_ones() <= 2 {
							let t76 = words4(t66);
							let t77 = words2(x14);
							let mut t78 = [0u32; 8];
							let mut t79 = t75;
							while t79 != 0 {
								let j = t79.trailing_zeros() as usize;
								t79 &= t79 - 1;
								let t80 = i529b6981f76f2f69(l, lid0, splat(u32::MAX), ((t76[8 + j] as u64) << 32 | t76[j] as u64) as usize as *const u8, t77[j]);
								t78[j] = t80 as u32;
							}
							t74 = regs2(t78);
						} else {
							t74 = i3a9a1e2bf6fa96be(l, lid0, t64, t66, x14);
						}
						let t81 = splat(0i32 as u32);
						let t82: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t74[r]), vreinterpretq_s32_u32(t81[r]))));
						t65 = bsl_r(t64, t82, t65);
					}
					t58 = bsl_r(t57, t65, t58);
				}
				res = bsl_r(live, t58, res);
				live = live & !live;
			}
		}
	}
	res
}

/// `state_get`.
#[inline]
pub(super) unsafe fn i6e3b84fd150c9c06(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	let t0 = ifa46a9c4b99a643c(l, lid0, live, x0, x1, x2);
	let t1 = splat64(x0 as usize as u64);
	let t2 = ief9a5e5d927dcf60(l, lid0, live, t1, t0);
	let t3 = splat(x2);
	let t4 = splat(x3);
	res = i28cd41d04e698da9(l, lid0, live, t2.as_ptr() as *const u8, 0u32, t3, t4);
	return res;
}

/// `st_counted`.
#[inline]
pub(super) unsafe fn i6e4935fbf878fea9(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	res = ((x0.wrapping_add((x1.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() & 16777216u32) != 0u32;
	return res;
}

/// `refuse`.
#[inline]
pub(super) unsafe fn i6e6ec539398cf4ef(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut live = k;
	let t0 = i407ac983444e93e1(l, lid0, live, a0.wrapping_add(8usize), 0u32, x1);
}

/// `ch_ar_steps`.
pub(super) unsafe fn i6e7edefae61f4597(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(24u32);
	let t1 = x1 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	res = lda_u64(t3, live);
	return res;
}

/// `consolidate_places_items_n`.
pub(super) unsafe fn i6e833c30df1d3e1e(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i736016fbe3cc6873(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i09079509f58307b1(l, lid0, live, t2.as_ptr());
		let t6 = i506ec0c0a150216d(l, lid0, live, t0.as_ptr());
		let t7 = i506ec0c0a150216d(l, lid0, live, t0.as_ptr());
		let t8 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
		let t9: u32 = (t6.as_ptr() as *const u32).read_unaligned().wrapping_add((t7.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t8);
		let t10 = i77d0fa05e70b412e(l, lid0, live, t5, t9);
		let t11 = i506ec0c0a150216d(l, lid0, live, t0.as_ptr());
		let t12 = ib06c396f4e9470e4(l, lid0, live, t0.as_ptr(), x8);
		let t13: u32 = (t11.as_ptr() as *const u32).read_unaligned().wrapping_mul((t12.as_ptr().wrapping_add(228usize) as *const u32).read_unaligned().wrapping_add(1u32));
		let t14 = i77d0fa05e70b412e(l, lid0, live, t10, t13);
		let t15 = ie887d30dd9d84611(l, lid0, live, (t0.as_ptr().wrapping_add(16usize) as *const *const u8).read_unaligned());
		let t16 = i5530df9743aa1ba0(l, lid0, live, t2.as_ptr());
		t4 = i77d0fa05e70b412e(l, lid0, live, t14, t15.wrapping_mul(t16));
	}
	res = t4;
	return res;
}

/// `rr_sym_text`.
#[inline]
pub(super) unsafe fn i6e8d8feb772a9430(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 36], x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i7ee35b1b067c6292(l, lid0, live, &mut (*x0), x1);
	let t1 = (*x0)[2] + t0;
	res = lda_u32(t1, live);
	return res;
}

/// `clif_f16_slot`.
#[inline]
pub(super) unsafe fn i6ece1af9d7a50d59(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	res = i7403ab9df5a606ff(l, lid0, live, x0, x1, 0u32, x2);
	return res;
}

/// `po_qmul`.
pub(super) unsafe fn i6ed99ee7df14066b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>) -> R<4> {
	let [mut x2, mut x3] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	let t0 = ge64(splat64(4294967295u64), x0);
	let t1 = ge64(splat64(4294967295u64), x1);
	let t2 = t0 & t1;
	let t3 = live & t2;
	{
		let t4 = x0 * x1;
		let t5 = shr64(t4, 16u64 as u32);
		res = bsl_w(t3, t5, res);
		live = live & !t3;
	}
	if any(&live) {
		let t6 = ge64(x0, x1);
		let mut t7 = Z4;
		let t8 = live & t6;
		let t9 = live & !t6;
		{
			t7 = bsl_w(t8, x0, t7);
		}
		{
			t7 = bsl_w(t9, x1, t7);
		}
		x2 = t7;
		let t10 = ge64(x0, x1);
		let mut t11 = Z4;
		let t12 = live & t10;
		let t13 = live & !t10;
		{
			t11 = bsl_w(t12, x1, t11);
		}
		{
			t11 = bsl_w(t13, x0, t11);
		}
		x3 = t11;
		let t14 = shr64(x2, 16u64 as u32);
		let t15: R<4>;
		let t16 = bits(&live);
		if t16.count_ones() <= 2 {
			let t17 = words4(t14);
			let t18 = words4(x3);
			let mut t19 = [0u32; 16];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = ie97479e23b5acb05(l, lid0, splat(u32::MAX), (t17[8 + j] as u64) << 32 | t17[j] as u64, (t18[8 + j] as u64) << 32 | t18[j] as u64);
				let t22: u64 = t21;
				t19[j] = t22 as u32;
				t19[8 + j] = (t22 >> 32) as u32;
			}
			t15 = regs4(t19);
		} else {
			t15 = ifa48334e9f5ddb03(l, lid0, live, t14, x3);
		}
		res = bsl_w(live, t15, res);
		live = live & !live;
	}
	res
}


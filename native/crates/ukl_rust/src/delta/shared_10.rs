//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `merge_stats_items_inner`.
#[inline(never)]
pub(super) unsafe fn iadaa6687efec9d64(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i90a86e4b62283e86(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `ukl_sg_shuffle_up_u64`.
#[inline(never)]
pub(super) unsafe fn iadf79724ebd4bb05(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: u32) -> [uint32x4_t; 16] {
	let [mut x2, mut x3] = [[Z; 8]; 2];
	let mut live = splat(u32::MAX);
	let mut res = [Z; 16];
	let t0: [uint32x4_t; 8] = lo(x0);
	x2 = ie1c7fb03cd3b9ffd(l, lid0, splat(u32::MAX), t0, x1);
	let t1 = shr64(x0, ((32u64) as u32));
	let t2: [uint32x4_t; 8] = lo(t1);
	x3 = ie1c7fb03cd3b9ffd(l, lid0, splat(u32::MAX), t2, x1);
	let t3: [uint32x4_t; 8] = lo(x3);
	let t4 = shl64(cat_w(t3, [Z; 8]), ((32u64) as u32));
	let t5: [uint32x4_t; 8] = lo(x2);
	res = orr_r(t4, cat_w(t5, [Z; 8]));
	return res;
}

/// `replace_rows_replace_items_inner`.
#[inline(never)]
pub(super) unsafe fn iae5dc1d17ff8f2c6(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					t6 = i064c35ef319d2115(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `atoms_find`.
#[inline(never)]
pub(super) unsafe fn iae7982b2505b1af1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let mut x10 = [Z; 8];
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9] = [[Z; 16]; 7];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = i044d2751e96232d5(l, lid0, live, x0b, x0i, 0u32);
	let t0 = i044d2751e96232d5(l, lid0, live, x0b, x0i, 32u32);
	x4 = add64(x3, t0);
	x5 = i044d2751e96232d5(l, lid0, live, x0b, x0i, 48u32);
	x6 = i259c5b2d5cdd4e9a(l, lid0, live, x0b, x0i, 80u32, 8u32);
	x7 = and_r(x2, splat64(18446744069414584320u64));
	x8 = and_r(x2, x5);
	let mut t1 = live;
	loop {
		// Lanes part: each its own rounds.
		let t2 = splat(if true { u32::MAX } else { 0 });
		t1 = and_r(t1, t2);
		if !(any(&t1)) { break; }
		let t3 = iota(x0i);
		let t4 = ix_on(t1, t3);
		let t5 = ld_u64(x0b as *const u8, t4, 16);
		let t6 = mul64(splat64(8u64), x8);
		let t7 = add64(x6, t6);
		let t8 = add64(t5, t7);
		x9 = lda_u64(t8, t1);
		let t9 = eq64(x9, splat64(0u64));
		let t10 = and_r(t1, t9);
		{
			let t11 = splat(4294967295u32);
			res = bsl_r(t10, t11, res);
			live = bic_r(live, t10);
		}
		let t12 = and_r(t1, live);
		if any(&t12) {
			let t13: [uint32x4_t; 8] = lo(x9);
			let t14 = splat(1u32);
			x10 = sub_r(t13, t14);
			let t15 = and_r(x9, splat64(18446744069414584320u64));
			let t16 = eq64(t15, x7);
			let t17: [uint32x4_t; 8] = lo(x10);
			let t18 = ge64(cat_w(t17, [Z; 8]), x3);
			let t19 = and_r(t16, t18);
			let t20: [uint32x4_t; 8] = lo(x10);
			let t21 = lt64(cat_w(t20, [Z; 8]), x4);
			let t22 = and_r(t19, t21);
			let t23 = and_r(t12, t22);
			let mut t24: [uint32x4_t; 8] = t22;
			if any(&t23) {
				let t25: [uint32x4_t; 8] = lo(x10);
				let t26 = sub64(cat_w(t25, [Z; 8]), x3);
				let t27 = ife2980b2005b82f9(l, lid0, t23, x0b, x0i, t26, x1b, x1i);
				t24 = bsl_r(t23, t27, t24);
			}
			let t28 = and_r(t12, t24);
			{
				res = bsl_r(t28, x10, res);
				live = bic_r(live, t28);
			}
		}
		let t29 = and_r(t1, live);
		let t30 = add64(x8, splat64(1u64));
		x8 = and_r(t30, x5);
		t1 = and_r(t1, live);
	}
	res
}

/// `clif_rows_get`.
#[inline(never)]
pub(super) unsafe fn iaecfcebbf4ca5aef(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
	let [mut x5, mut x6, mut x7] = [[Z; 8]; 3];
	let [mut x4, mut x8, mut x9] = [[Z; 16]; 3];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	x4 = splat64(0u64);
	let t0 = [Z; 8];
	x5 = t0;
	x6 = t0;
	x4 = x1;
	x5 = x2;
	x6 = x3;
	let t1 = add64(x4, splat64(8u64));
	let t2 = add64(x0, t1);
	x7 = lda_u32(t2, live);
	x8 = ie3ebcf7546d715cd(l, lid0, live, x0, x4, x6);
	x9 = i03136b75b21845f1(l, lid0, live, x0, x8, x7, x5);
	res = x9;
	return res;
}

/// `k0_item`.
#[inline(never)]
pub(super) unsafe fn iaf03e1f6f270ce3f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: [uint32x4_t; 8], x4b: *const u8, x4i: u32, x5: &mut [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x9 = [Z; 8];
	let [mut x6, mut x7, mut x8] = [[Z; 16]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat64(((arg0) as usize as u64));
	let t1 = splat((arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x6 = if7427150a26a82ee(l, lid0, live, t0, t1);
	let t2 = addrs_w(x6, live);
	x7 = i8e0ded937e120bda(l, lid0, live, arg0, arg2);
	let t3 = addrs_w(x7, live);
	let t4 = splat64(((arg0) as usize as u64));
	let t5 = splat((arg1.wrapping_add((13u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = if7427150a26a82ee(l, lid0, live, t4, t5);
	let t6 = addrs_w(x8, live);
	x9 = ifa3c062e7d5a68c9(l, lid0, live, x7);
	let t7 = i3ca098e3b64bf091(l, lid0, live, x9);
	let t8 = i394eac75ede6698c(l, lid0, live, x6, x9);
	let t9 = splat(32u32);
	let t10 = mul_r(t9, t8);
	let t11 = add_r(t7, t10);
	let t12 = splat(2u32);
	let t13 = mul_r(t12, x3);
	let t14 = [Z; 8];
	let t15 = add_r(t13, t14);
	let t16 = splat(4u32);
	let t17 = mul_r(t16, t15);
	let t18 = add_r(t11, t17);
	let t19: [uint32x4_t; 8] = lo(t18);
	let t20 = add64(x6, cat_w(t19, [Z; 8]));
	let t21 = lda_u32(t20, live);
	(*(core::ptr::addr_of_mut!((*x5)) as *mut [[uint32x4_t; 8]; 1]))[0] = bsl_r(live, t21, (*(core::ptr::addr_of_mut!((*x5)) as *mut [[uint32x4_t; 8]; 1]))[0]);
	let t22 = if776546995c2e081(l, lid0, live, arg0, x7, x8, (*(core::ptr::addr_of_mut!((*x5)) as *mut [[uint32x4_t; 8]; 1]))[0]);
	let t23 = words8(live);
	for j in 0..32 { if t23[j] != 0 { core::ptr::copy(((t22.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(168)), (x4b as *const u8).wrapping_add((((x4i).wrapping_add(j as u32)) as usize).wrapping_mul(200)) as *mut u8, 168); } }
	let t24 = ie796b11575408d11(l, lid0, live, x7, (*(core::ptr::addr_of_mut!((*x5)) as *mut [[uint32x4_t; 8]; 1]))[0]);
	let t25 = iota(x4i);
	let t26 = words8(t25);
	stj_u64(live, t24, |j| ((x4b).wrapping_add((168u64) as usize) as *mut u8).add(t26[j] as usize * 200));
	let t27 = add64(x6, splat64(384u64));
	let t28: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((384u64) as u64 as usize));
	let t29 = ldj_u32(|j| (t28[j] as *const u8) as *const u8);
	let t30 = cat_w(lo(t29), [Z; 8]);
	let t31 = words8(t25);
	stj_u64(live, t30, |j| ((x4b).wrapping_add((176u64) as usize) as *mut u8).add(t31[j] as usize * 200));
	let t32 = add64(x6, splat64(388u64));
	let t33: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((388u64) as u64 as usize));
	let t34 = ldj_u32(|j| (t33[j] as *const u8) as *const u8);
	let t35 = cat_w(lo(t34), [Z; 8]);
	let t36 = words8(t25);
	stj_u64(live, t35, |j| ((x4b).wrapping_add((184u64) as usize) as *mut u8).add(t36[j] as usize * 200));
	let t37 = add64(x6, splat64(392u64));
	let t38: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add((392u64) as u64 as usize));
	let t39 = ldj_u32(|j| (t38[j] as *const u8) as *const u8);
	let t40 = cat_w(lo(t39), [Z; 8]);
	let t41 = words8(t25);
	stj_u64(live, t40, |j| ((x4b).wrapping_add((192u64) as usize) as *mut u8).add(t41[j] as usize * 200));
	let t42 = i3ca098e3b64bf091(l, lid0, live, x9);
	let t43 = i394eac75ede6698c(l, lid0, live, x6, x9);
	let t44 = mul_r(t9, t43);
	let t45 = add_r(t42, t44);
	let t46 = mul_r(t12, x3);
	let t47 = splat(1u32);
	let t48 = add_r(t46, t47);
	let t49 = mul_r(t16, t48);
	let t50 = add_r(t45, t49);
	let t51: [uint32x4_t; 8] = lo(t50);
	let t52 = add64(x6, cat_w(t51, [Z; 8]));
	res = lda_u32(t52, live);
	return res;
}

/// `sk_clear_form`.
#[inline(never)]
pub(super) unsafe fn ib0292892afb2e7a1(l: &Launch, lid0: u32, x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8], x4: u32, x5: u32) {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x6 = [Z; 8];
	let mut live = splat(u32::MAX);
	let t0 = sub_r(x3, x2);
	let t1 = splat(2u32);
	let t2 = cge_r(t0, t1);
	let mut t3 = [Z; 8];
	let t4 = mvn_r(t2);
	{
		let t5 = splat(1u32);
		let t6 = add_r(x2, t5);
		let t7: [uint32x4_t; 8] = lo(t6);
		let t8 = add64(x1, cat_w(t7, [Z; 8]));
		let t9 = lda_u8(t8, t2);
		t3 = bsl_r(t2, t9, t3);
	}
	{
		let t10 = splat(4294967295u32);
		t3 = bsl_r(t4, t10, t3);
	}
	x6 = t3;
	let t11 = splat(1u32);
	let t12 = ceq_r(x6, t11);
	if any(&t12) {
		x7 = x4;
		loop {
			// Full rounds: every lane goes on.
			let t13 = iota(x7);
			let t14 = splat(4096u32);
			let t15 = clt_r(t13, t14);
			if !all(&t15) { break; }
			let t16 = add64(x0, splat64(2384u64));
			let t17: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t13[r]));
			let t18: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t13[r]));
			let t19 = cat_w(t17, t18);
			let t20 = add64(t16, t19);
			let t21 = [Z; 8];
			staf_u32(t20, t21);
			x7 = x7.wrapping_add(x5);
		}
		let mut t22 = live;
		loop {
			// Lanes part: each its own rounds.
			let t23 = iota(x7);
			let t24 = splat(4096u32);
			let t25 = clt_r(t23, t24);
			t22 = and_r(t22, t25);
			if !(any(&t22)) { break; }
			let t26 = add64(x0, splat64(2384u64));
			let t27: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t23[r]));
			let t28: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t23[r]));
			let t29 = cat_w(t27, t28);
			let t30 = add64(t26, t29);
			let t31 = [Z; 8];
			sta_u32(t30, t22, t31);
			let t32 = and_r(t22, live);
			x7 = x7.wrapping_add(x5);
		}
	}
	let t33 = splat(3u32);
	let t34 = ceq_r(x6, t33);
	if any(&t34) {
		x8 = x4;
		loop {
			// Full rounds: every lane goes on.
			let t35 = iota(x8);
			let t36 = splat(8192u32);
			let t37 = clt_r(t35, t36);
			if !all(&t37) { break; }
			let t38 = add64(x0, splat64(51536u64));
			let t39: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t35[r]));
			let t40: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t35[r]));
			let t41 = cat_w(t39, t40);
			let t42 = add64(t38, t41);
			let t43 = [Z; 8];
			staf_u32(t42, t43);
			x8 = x8.wrapping_add(x5);
		}
		let mut t44 = live;
		loop {
			// Lanes part: each its own rounds.
			let t45 = iota(x8);
			let t46 = splat(8192u32);
			let t47 = clt_r(t45, t46);
			t44 = and_r(t44, t47);
			if !(any(&t44)) { break; }
			let t48 = add64(x0, splat64(51536u64));
			let t49: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<2>(t45[r]));
			let t50: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<30>(t45[r]));
			let t51 = cat_w(t49, t50);
			let t52 = add64(t48, t51);
			let t53 = [Z; 8];
			sta_u32(t52, t44, t53);
			let t54 = and_r(t44, live);
			x8 = x8.wrapping_add(x5);
		}
	}
}

/// `change_rows_change_inner`.
#[inline(never)]
pub(super) unsafe fn ib037f6e5ea143973(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x12: u32 = 0;
	let mut x14: bool = false;
	let [mut x11, mut x13] = [[Z; 8]; 2];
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
	let t17 = splat((arg1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t18 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t16, t17);
	let t19 = splat64(((arg0) as usize as u64));
	let t20 = splat((arg1.wrapping_add((2u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t21 = i335cdf2d5e145d93(l, lid0, splat(u32::MAX), t19, t20);
	let t22 = splat64(0u64);
	iee485a6fd257a607(l, lid0, arg0, arg2, ((0i32) != 0), t18, t21, t22, x9, x10, arg8, arg8_x7);
}

/// `cache_order`.
#[inline(never)]
pub(super) unsafe fn ib08308174cc03bc1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: u32, x2b: *const u8, x2i: u32) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32((x2b).wrapping_add((80u64) as usize) as *const u8, t1, 128);
	let t3 = splat(x1);
	let t4: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_n_u32::<7>(t0[r]));
	let t5: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<25>(t0[r]));
	let t6 = cat_w(t4, t5);
	let t7 = add64(splat64((((x2b).wrapping_add((64u64) as usize)) as usize as u64)), t6);
	let t8 = cat_w(lo(t7), hi(t7));
	res = i1efecec48e1ca961(l, lid0, live, x0, t3, t2, t8);
	return res;
}

/// `order_open_items_n`.
#[inline(never)]
pub(super) unsafe fn ib0bc910d45ac4de0(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6_120 = [Z; 8];
	let mut x7 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i9643958cd9458e55(l, lid0, live, arg0, x1, x2);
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

/// `delta_set_grid`.
#[inline(never)]
pub(super) unsafe fn ib0c3144fc9ed2ef8(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: *const u8, x1: *const u8, x2: [uint32x4_t; 8]) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = bits(&live);
	if t0 != 0 {
	    let j = 31 - t0.leading_zeros() as usize;
	    (x0.wrapping_add(((((0u32).wrapping_add((x1 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(words8(x2)[j]);
	}
	let t1: u32;
	if (((x1.wrapping_add(4u64 as usize) as *const u32).read_unaligned()) != (0u32)) {
		let t2 = (bits(&live).trailing_zeros() as usize).min(31);
		let t3 = words8(x2);
		t1 = { let j = t2; t3[j] };
	} else {
		let t4 = splat(32u32);
		let t5 = add_r(x2, t4);
		let t6 = splat(1u32);
		let t7 = sub_r(t5, t6);
		let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t7[r], vdupq_n_s32(-5)));
		let t9 = (bits(&live).trailing_zeros() as usize).min(31);
		let t10 = words8(t8);
		t1 = { let j = t9; t10[j] };
	}
	(x0.wrapping_add(((((64u32).wrapping_add((3u32).wrapping_mul((x1 as *const u32).read_unaligned()))) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t1);
	(x0.wrapping_add((((((64u32).wrapping_add((3u32).wrapping_mul((x1 as *const u32).read_unaligned()))).wrapping_add(1u32)) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	(x0.wrapping_add((((((64u32).wrapping_add((3u32).wrapping_mul((x1 as *const u32).read_unaligned()))).wrapping_add(2u32)) as u64)).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
}

/// `consolidate_xpasses_more`.
#[inline(never)]
pub(super) unsafe fn ib135dc1c6a9887dd(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x9, mut x10] = [[Z; 8]; 2];
	let mut x8 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i6a028b45a56b99f1(l, lid0, live, arg0, x1, x2, ((1i32) != 0));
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

/// `src_diff`.
#[inline(never)]
pub(super) unsafe fn ib181d6c6b9691b5d(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x2, mut x3] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t1, 40);
	let t3 = ne64(t2, splat64(0u64));
	let t4 = and_r(live, t3);
	if any(&t4) {
		let t5 = ix_on(t4, t0);
		let t6 = ld_u64((x0b).wrapping_add((8u64) as usize) as *const u8, t5, 40);
		let t7 = i1bcaf7f851e93a68(l, lid0, t4, t6, x1);
		res = bsl_r(t4, t7, res);
		live = bic_r(live, t4);
	}
	if any(&live) {
		let t8 = i8f257991d8bab0a4(l, lid0, live, x0b, x0i, x1, &mut x2, &mut x3);
		let mut t9 = [Z; 8];
		let t10 = and_r(live, x3);
		let t11 = bic_r(live, x3);
		{
			let t12 = splat(((-1i32) as u32));
			t9 = bsl_r(t10, t12, t9);
		}
		{
			let t13 = splat(((1i32) as u32));
			t9 = bsl_r(t11, t13, t9);
		}
		res = bsl_r(live, t9, res);
		live = bic_r(live, live);
	}
	res
}

/// `probe_next`.
#[inline(never)]
pub(super) unsafe fn ib358d8040809e9c7(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16]) -> [uint32x4_t; 8] {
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
				let t54 = i7d5081ff8117d543(l, lid0, t50, t51, x1, t53);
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
					let t78 = i4e3e2142f867175f(l, lid0, t67, t69, t72, t75, t76, x1);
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
				i3e0804ad04199876(l, lid0, t86, x0, t88);
			}
		}
		let t89 = and_r(t0, live);
		t0 = and_r(t0, live);
	}
	res
}

/// `clif_col_get`.
#[inline(never)]
pub(super) unsafe fn ib35c6e788a6671c0(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8], x3: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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
		x46 = i4e2d8c971f96b2bd(l, lid0, t26, x0, x44, x45);
		x47 = x46;
		x9 = bsl_w(t26, x47, x9);
	}
	let t27 = bic_r(live, t25);
	if any(&t27) {
		let t28 = add64(x0, x4);
		x48 = lda_u32(t28, t27);
		x10 = i8f7e2b042a67635c(l, lid0, t27, x0, x4, x5, x6);
		let t29 = splat(4u32);
		let t30 = ceq_r(x48, t29);
		x49 = core::array::from_fn(|r| vshrq_n_u32::<31>(t30[r]));
		let t31 = cne_r(x49, t24);
		let t32 = and_r(t31, t27);
		if any(&t32) {
			let t33 = add64(x0, x10);
			let t34 = lda_u32(t33, t27);
			x12 = bsl_r(t27, t34, x12);
			let t35 = cat_w(lo(x12), [Z; 8]);
			x13 = bsl_w(t27, t35, x13);
			let t36 = add64(x4, splat64(4u64));
			let t37 = add64(x0, t36);
			let t38 = lda_u32(t37, t27);
			x14 = bsl_r(t27, t38, x14);
			let t39 = ceq_r(x14, t1);
			let t40: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t39[r]));
			x50 = bsl_r(t27, t40, x50);
			let t41 = cne_r(x50, t24);
			let t42 = and_r(t41, t27);
			if any(&t42) {
				x51 = bsl_w(t27, x13, x51);
				x15 = bsl_w(t27, x51, x15);
			} else {
				let t43 = splat(((18446744071562067968u64) as u32));
				let t44 = ceq_r(x14, t43);
				let t45: [uint32x4_t; 8] = core::array::from_fn(|r| vshrq_n_u32::<31>(t44[r]));
				x52 = bsl_r(t27, t45, x52);
				let t46 = cne_r(x52, t24);
				let t47 = and_r(t46, t27);
				if any(&t47) {
					let t48 = sx64(x12);
					x53 = bsl_w(t27, t48, x53);
					x54 = bsl_w(t27, x53, x54);
					x16 = bsl_w(t27, x54, x16);
				} else {
					let t49 = sx64(x14);
					x55 = bsl_w(t27, t49, x55);
					let t50 = shl64(x55, ((3u64) as u32));
					x56 = bsl_w(t27, t50, x56);
					let t51 = add64(x4, x56);
					x17 = bsl_w(t27, t51, x17);
					let t52 = add64(x0, x17);
					let t53 = lda_u32(t52, t27);
					x57 = bsl_r(t27, t53, x57);
					x58 = 0u32;
					x59 = x58;
					x60 = bsl_r(t27, x57, x60);
					let t54 = splat(x59);
					x18 = bsl_r(t27, t54, x18);
					x19 = bsl_r(t27, x60, x19);
					let mut t55 = t27;
					let mut t56 = [Z; 8];
					loop {
						// Lanes part: each its own rounds.
						let t57 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
						t55 = core::array::from_fn(|r| vandq_u32(vbicq_u32(t55[r], t56[r]), t57[r]));
						if !(any(&t55)) { break; }
						let mut t58 = [Z; 8];
						let t59 = clt_r(x18, x19);
						x61 = core::array::from_fn(|r| vshrq_n_u32::<31>(t59[r]));
						let t60 = cne_r(x61, t24);
						let t61 = and_r(t55, t60);
						if any(&t61) {
							x62 = sub_r(x19, x18);
							x63 = core::array::from_fn(|r| vshlq_u32(x62[r], vnegq_s32(vdupq_n_s32(((1u32) & 31) as i32))));
							x64 = add_r(x18, x63);
							x65 = cat_w(lo(x64), [Z; 8]);
							x66 = shl64(x65, ((3u64) as u32));
							x67 = add64(x17, x66);
							let t62 = add64(x67, splat64(8u64));
							let t63 = add64(x0, t62);
							x68 = lda_u32(t63, t61);
							let t64 = cle_r(x68, x6);
							x69 = core::array::from_fn(|r| vshrq_n_u32::<31>(t64[r]));
							x70 = add_r(x64, t21);
							let t65 = cne_r(x69, t24);
							let mut t66 = [Z; 8];
							let t67 = and_r(t61, t65);
							let t68 = bic_r(t61, t65);
							{
								t66 = bsl_r(t67, x70, t66);
							}
							{
								t66 = bsl_r(t68, x18, t66);
							}
							x71 = t66;
							let t69 = cne_r(x69, t24);
							let mut t70 = [Z; 8];
							let t71 = and_r(t61, t69);
							let t72 = bic_r(t61, t69);
							{
								t70 = bsl_r(t71, x19, t70);
							}
							{
								t70 = bsl_r(t72, x64, t70);
							}
							x72 = t70;
							x73 = x71;
							x74 = x72;
							x18 = bsl_r(t61, x73, x18);
							x19 = bsl_r(t61, x74, x19);
							t58 = orr_r(t58, t61);
						}
						let t73 = bic_r(t55, t60);
						if any(&t73) {
							x75 = x18;
							x20 = bsl_r(t73, x75, x20);
							t56 = orr_r(t56, t73);
						}
					}
					let t74 = cat_w(lo(x20), [Z; 8]);
					x76 = bsl_w(t27, t74, x76);
					let t75 = shl64(x76, ((3u64) as u32));
					x77 = bsl_w(t27, t75, x77);
					let t76 = add64(x17, x77);
					x78 = bsl_w(t27, t76, x78);
					let t77 = add64(x78, splat64(4u64));
					let t78 = add64(x0, t77);
					let t79 = lda_u32(t78, t27);
					x79 = bsl_r(t27, t79, x79);
					let t80 = cat_w(lo(x79), [Z; 8]);
					x80 = bsl_w(t27, t80, x80);
					let t81 = shl64(x80, ((32u64) as u32));
					x81 = bsl_w(t27, t81, x81);
					let t82 = orr_r(x81, x13);
					x82 = bsl_w(t27, t82, x82);
					x83 = bsl_w(t27, x82, x83);
					x16 = bsl_w(t27, x83, x16);
				}
				x84 = bsl_w(t27, x16, x84);
				x15 = bsl_w(t27, x84, x15);
			}
			x85 = bsl_w(t27, x15, x85);
			x11 = bsl_w(t27, x85, x11);
		} else {
			let t83 = add64(x0, x10);
			let t84 = lda_u64(t83, t27);
			x86 = bsl_w(t27, t84, x86);
			x87 = bsl_w(t27, x86, x87);
			x11 = bsl_w(t27, x87, x11);
		}
		x88 = x11;
		x9 = bsl_w(t27, x88, x9);
	}
	res = x9;
	return res;
}

/// `cache_next`.
#[inline(never)]
pub(super) unsafe fn ib3908c25c50cfd4b(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let [mut x2, mut x3] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(24u32);
	let t1 = add_r(x1, t0);
	let t2: [uint32x4_t; 8] = lo(t1);
	let t3 = add64(x0, cat_w(t2, [Z; 8]));
	x2 = lda_u32(t3, live);
	let t4 = splat(28u32);
	let t5 = add_r(x1, t4);
	let t6: [uint32x4_t; 8] = lo(t5);
	let t7 = add64(x0, cat_w(t6, [Z; 8]));
	x3 = lda_u32(t7, live);
	let t8 = splat(32u32);
	let t9 = add_r(x1, t8);
	let t10 = splat(4u32);
	let t11 = mul_r(t10, x2);
	let t12 = splat(7u32);
	let t13 = add_r(t11, t12);
	let t14 = splat(!(7u32));
	let t15 = and_r(t13, t14);
	let t16 = add_r(t9, t15);
	let t17 = splat(8u32);
	let t18 = mul_r(t17, x3);
	res = add_r(t16, t18);
	return res;
}

/// `merge_rowsout_items_inner`.
#[inline(never)]
pub(super) unsafe fn ib402c13a3a9ebc38(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = iaab8b3539e0a85ea(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `merge_xpasses_items_inner`.
#[inline(never)]
pub(super) unsafe fn ib41545ddf9b51c25(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = ide21871ddd86c050(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `consolidate_seal_items_n`.
#[inline(always)]
pub(super) unsafe fn ib41bc70139ba6a39(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `order_passes_more`.
#[inline(never)]
pub(super) unsafe fn ib4367276845ad7b1(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let [mut x6_92, mut x6_112] = [[Z; 8]; 2];
	let mut x7 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i9643958cd9458e55(l, lid0, live, arg0, x1, x2);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_92 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(92) as *const u8, t2, 128);
	let t3 = ix_on(live, t1);
	x6_112 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(112) as *const u8, t3, 128);
	let t4 = splat64(((arg0) as usize as u64));
	let t5 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = i335cdf2d5e145d93(l, lid0, live, t4, t5);
	let t6 = addrs_w(x7, live);
	res = i1841cd4003c69111(l, lid0, live, x7, x6_112, x6_92);
	return res;
}

/// `merge_segments_items_inner`.
#[inline(never)]
pub(super) unsafe fn ib46269eaacbd1f4b(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i0cc2aa53abe8e62d(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `k0_put`.
#[inline(never)]
pub(super) unsafe fn ib4accc27c4548351(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: u32, x2: [uint32x4_t; 16]) {
	let mut x3: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u8((x0b).wrapping_add((128u64) as usize) as *const u8, t1, 136);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(((x0b).wrapping_add((32u64) as usize)).wrapping_add(((((x1) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t3, 136);
	let t5 = splat(4294967295u32);
	let t6 = cne_r(t4, t5);
	let t7 = tst_r(t2, t2);
	let t8 = and_r(t7, t6);
	let t9 = and_r(live, t8);
	if any(&t9) {
		x3 = 0u32;
		let mut t10 = t9;
		loop {
			// Lanes part: each its own rounds.
			let t11 = i31b1213b5ff1af03(l, lid0, t10, x1);
			let t12 = splat(x3);
			let t13 = clt_r(t12, t11);
			t10 = and_r(t10, t13);
			if !(any(&t10)) { break; }
			let t14 = ix_on(t10, t0);
			let t15 = ld_u64(((x0b).wrapping_add((64u64) as usize)).wrapping_add(((((x1) as u64)).wrapping_mul(8u64)) as usize) as *const u8, t14, 136);
			let t16 = ix_on(t10, t0);
			let t17 = ld_u32(((x0b).wrapping_add((32u64) as usize)).wrapping_add(((((x1) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t16, 136);
			let t18 = add64(x2, splat64((((x3) as u64)).wrapping_mul(8u64)));
			let t19 = lda_u64(t18, t10);
			id90aa6635912d5e6(l, lid0, t10, t15, t17, x3, t19);
			let t20 = and_r(t10, live);
			let t21 = x3;
			x3 = (x3).wrapping_add(1u32);
		}
		let t22 = ix_on(t9, t0);
		let t23 = ld_u64(((x0b).wrapping_add((64u64) as usize)).wrapping_add(((((x1) as u64)).wrapping_mul(8u64)) as usize) as *const u8, t22, 136);
		let t24 = ix_on(t9, t0);
		let t25 = ld_u32(((x0b).wrapping_add((32u64) as usize)).wrapping_add(((((x1) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t24, 136);
		let t26 = ix_on(t9, t0);
		let t27 = ld_u32((x0b).wrapping_add((132u64) as usize) as *const u8, t26, 136);
		i8354c0011105e940(l, lid0, t9, t23, t25, t27);
		let t28 = ix_on(t9, t0);
		let t29 = ld_u32(((x0b).wrapping_add((32u64) as usize)).wrapping_add(((((x1) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t28, 136);
		let t30 = t29;
		let t31 = splat(1u32);
		let t32 = add_r(t29, t31);
		let t33 = words8(t0);
		stj_u32(t9, t32, |j| (((x0b).wrapping_add((32u64) as usize)).wrapping_add(((((x1) as u64)).wrapping_mul(4u64)) as usize) as *mut u8).add(t33[j] as usize * 136));
	}
	let t34 = ix_on(live, t0);
	let t35 = ld_u32((x0b).wrapping_add(((((x1) as u64)).wrapping_mul(4u64)) as usize) as *const u8, t34, 136);
	let t36 = t35;
	let t37 = splat(1u32);
	let t38 = add_r(t35, t37);
	let t39 = words8(t0);
	stj_u32(live, t38, |j| ((x0b).wrapping_add(((((x1) as u64)).wrapping_mul(4u64)) as usize) as *mut u8).add(t39[j] as usize * 136));
}

/// `live_row`.
#[inline(never)]
pub(super) unsafe fn ib4c95bf2723d1eaf(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8], x2: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [[Z; 8]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x3 = x1;
	let mut t0 = live;
	loop {
		// Lanes part: each its own rounds.
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = and_r(t0, t2);
		if !(any(&t0)) { break; }
		let t3 = iota(x0i);
		let t4 = ix_on(t0, t3);
		let t5 = ld_u64(x0b as *const u8, t4, 40);
		let t6 = i6521578ba54439a8(l, lid0, t0, t5, x3);
		x5 = i4fa2be3badc2de4b(l, lid0, t0, x0b, x0i, (t6.as_ptr() as *const u8), 0u32, x2);
		let t7 = cne_r(x5, t1);
		let t8 = and_r(t0, t7);
		let mut t9: [uint32x4_t; 8] = t7;
		if any(&t8) {
			let t10 = ix_on(t8, t3);
			let t11 = ld_u64(x0b as *const u8, t10, 40);
			let t12 = id6691f50f3c4da7c(l, lid0, t8, t11, x1, x5);
			t9 = bsl_r(t8, t12, t9);
		}
		let t13 = and_r(t0, t9);
		{
			res = bsl_r(t13, x5, res);
			live = bic_r(live, t13);
		}
		let t14 = and_r(t0, live);
		if any(&t14) {
			let t15 = iota(0u32);
			let t16 = ix_on(t14, t15);
			x3 = ld_u32(((t6.as_ptr() as *const u8)).wrapping_add((40u64) as usize) as *const u8, t16, 64);
		}
		let t17 = and_r(t0, live);
		t0 = and_r(t0, live);
	}
	if any(&live) {
		let t18 = splat(4294967295u32);
		res = bsl_r(live, t18, res);
		live = bic_r(live, live);
	}
	res
}

/// `consolidate_passes_items_n`.
#[inline(never)]
pub(super) unsafe fn ib4fb92e1473e244a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x6_36 = [Z; 8];
	let [mut x8, mut x7_0] = [[Z; 16]; 2];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i6a028b45a56b99f1(l, lid0, live, arg0, x1, x2, ((1i32) != 0));
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x6_36 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(36) as *const u8, t2, 40);
	let t3 = splat64(((arg0) as usize as u64));
	let t4 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t5 = i335cdf2d5e145d93(l, lid0, live, t3, t4);
	let t6 = i07cae3d296f5f096(l, lid0, live, t5, x6_36);
	let t7 = ix_on(live, t1);
	x7_0 = ld_u64((t6.as_ptr() as *const u8) as *const u8, t7, 64);
	let t8 = addrs_w(x7_0, live);
	let t9 = splat64(((arg0) as usize as u64));
	let t10 = splat((x1.wrapping_add((1u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x8 = i335cdf2d5e145d93(l, lid0, live, t9, t10);
	let t11 = addrs_w(x8, live);
	let t12 = splat(12u32);
	res = ief2a7f47b6ddd250(l, lid0, live, x7_0, t12, x6_36);
	return res;
}

/// `consolidate_ranges_inner`.
#[inline(never)]
pub(super) unsafe fn ib50eb5b0f47f721b(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
    let a0: u32 = (x3.wrapping_add(12u64 as usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16u64 as usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: u32 = 0;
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
		let t21 = splat64(((arg0) as usize as u64));
		let t22 = splat((arg1.wrapping_add((3u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t23 = if7427150a26a82ee(l, lid0, live, t21, t22);
		let t24 = ix_on(live, t14);
		let t25 = ld_u32(((t10.as_ptr() as *const u8)).wrapping_add((36u64) as usize) as *const u8, t24, 40);
		let t26 = i59cad0beffe4ce0c(l, lid0, live, (t10.as_ptr() as *const u8), 0u32);
		let t27 = ix_on(live, t14);
		let t28 = ld_u32((t26.as_ptr() as *const u8) as *const u8, t27, 184);
		let t29 = i700a268a2eaa4296(l, lid0, live, (t17.as_ptr() as *const u8), 0u32);
		let t30 = mul_r(t28, t29);
		let t31 = i543239df0bdaf391(l, lid0, live, t23, t25, t30);
		let t32 = i9225d9aea2f3d601(l, lid0, live, (t10.as_ptr() as *const u8), 0u32);
		let t33 = splat(8u32);
		let t34 = add_r(t32, t33);
		let t35 = clt_r(x9, t34);
		let t36 = and_r(live, t35);
		if any(&t36) {
			let t37 = i9225d9aea2f3d601(l, lid0, t36, (t10.as_ptr() as *const u8), 0u32);
			let t38 = i5b6da504ba9f24fe(l, lid0, t36, x12, t37);
			i64e426ca231596f2(l, lid0, t36, x12, (t31.as_ptr() as *const u8), 0u32, (t38.as_ptr() as *const u8), 0u32, x9);
		}
		let t39 = i59cad0beffe4ce0c(l, lid0, live, (t10.as_ptr() as *const u8), 0u32);
		let t40 = ix_on(live, t14);
		let t41 = ld_u32((t39.as_ptr() as *const u8) as *const u8, t40, 184);
		let t42 = i700a268a2eaa4296(l, lid0, live, (t17.as_ptr() as *const u8), 0u32);
		let t43 = mul_r(t41, t42);
		let t44 = clt_r(x9, t43);
		let t45 = and_r(live, t44);
		if any(&t45) {
			let t46 = i1f937ad230ade49f(l, lid0, t45, (t10.as_ptr() as *const u8), 0u32, x12);
			let t47 = ix_on(t45, t14);
			let t48 = ld_u64((t17.as_ptr() as *const u8) as *const u8, t47, 64);
			let t49 = ix_on(t45, t14);
			let t50 = ld_u32(((t31.as_ptr() as *const u8)).wrapping_add((24u64) as usize) as *const u8, t49, 40);
			let t51 = ix_on(t45, t14);
			let t52 = ld_u32(((t31.as_ptr() as *const u8)).wrapping_add((28u64) as usize) as *const u8, t51, 40);
			let t53 = i2f55bcabb67d7702(l, lid0, t45, t48, t1, t50, t52);
			i2f7c799406637bc1(l, lid0, t45, x12, (t31.as_ptr() as *const u8), 0u32, (t46.as_ptr() as *const u8), 0u32, t53, x9);
		}
	}
}

/// `text_it`.
#[inline(never)]
pub(super) unsafe fn ib53200c6c133f469(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32) -> [[u8; 40]; 32] {
	let mut x1_28: u32 = 0;
	let mut x1_32: u32 = 0;
	let mut x1_36: u32 = 0;
	let [mut x1_0, mut x1_4, mut x1_8, mut x1_12, mut x1_16, mut x1_20, mut x1_24] = [[Z; 8]; 7];
	let mut live = k;
	let mut res: [[u8; 40]; 32] = [[0u8; 40]; 32];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1_0 = ld_u32(x0b as *const u8, t1, 32);
	let t2 = ix_on(live, t0);
	x1_4 = ld_u32(x0b.wrapping_add(4) as *const u8, t2, 32);
	let t3 = ix_on(live, t0);
	x1_8 = ld_u32(x0b.wrapping_add(8) as *const u8, t3, 32);
	let t4 = ix_on(live, t0);
	x1_12 = ld_u32(x0b.wrapping_add(12) as *const u8, t4, 32);
	let t5 = ix_on(live, t0);
	x1_16 = ld_u32(x0b.wrapping_add(16) as *const u8, t5, 32);
	let t6 = ix_on(live, t0);
	x1_20 = ld_u32(x0b.wrapping_add(20) as *const u8, t6, 32);
	let t7 = ix_on(live, t0);
	x1_24 = ld_u32((x0b).wrapping_add((8u64) as usize) as *const u8, t7, 32);
	x1_28 = 0u32;
	x1_32 = 0u32;
	x1_36 = 0u32;
	let mut t8 = [[0u8; 40]; 32];
	let t9 = words8(x1_0);
	let t10 = words8(x1_4);
	let t11 = words8(x1_8);
	let t12 = words8(x1_12);
	let t13 = words8(x1_16);
	let t14 = words8(x1_20);
	let t15 = words8(x1_24);
	for j in 0..32 { (t8[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t9[j]); (t8[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t10[j]); (t8[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t11[j]); (t8[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t12[j]); (t8[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t13[j]); (t8[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t14[j]); (t8[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t15[j]); (t8[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x1_28); (t8[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x1_32); (t8[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x1_36); }
	for j in 0..32 { { res[j] = (((t8.as_ptr() as *const u8) as *const u8).wrapping_add((((0u32).wrapping_add(j as u32)) as usize).wrapping_mul(40)) as *const [u8; 40]).read_unaligned(); } }
	return res;
}

/// `phase_pscan`.
#[inline(never)]
pub(super) unsafe fn ib65a609eac2f1a1b(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: u32, x3: u32, arg8: *const u8, arg5: *const u8) {
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x6, mut x7, mut x10, mut x11_0, mut x11_4] = [[Z; 8]; 5];
	let mut live = splat(u32::MAX);
	x6 = i8f5c2dc3a8947b95(l, lid0, splat(u32::MAX), x0b, x0i);
	let t0 = [Z; 8];
	x7 = t0;
	x8 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t1 = splat(x8);
		let t2 = clt_r(t1, x6);
		if !(any(&t2)) { break; }
		x9 = x2.wrapping_add(x8);
		let t3 = iota(x9);
		let t4 = clt_r(t3, x6);
		let mut t5 = [Z; 8];
		let t6 = mvn_r(t4);
		if any(&t4) {
			let t7 = iota(x0i);
			let t8 = ix_on(t4, t7);
			let t9 = ld_u64(x0b as *const u8, t8, 64);
			let t10 = ix_on(t4, t7);
			let t11 = ld_u32((x0b).wrapping_add((52u64) as usize) as *const u8, t10, 64);
			let t12: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32)));
			let t13 = add_r(t11, t12);
			let t14: [uint32x4_t; 8] = lo(t13);
			let t15 = add64(t9, cat_w(t14, [Z; 8]));
			let t16 = lda_u32(t15, t4);
			t5 = bsl_r(t4, t16, t5);
		}
		{
			t5 = bsl_r(t6, t0, t5);
		}
		x10 = t5;
		let t17 = i43b6a1ad53b56a4d(l, lid0, splat(u32::MAX), x10, x2, x3, arg8);
		let t18 = iota(0u32);
		x11_0 = ld_u32((t17.as_ptr() as *const u8) as *const u8, t18, 8);
		x11_4 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(4) as *const u8, t18, 8);
		let t19 = clt_r(t3, x6);
		if any(&t19) {
			let t20 = cne_r(x10, t0);
			let t21 = and_r(t19, t20);
			if any(&t21) {
				let t22 = iota(x0i);
				let t23 = ix_on(t21, t22);
				let t24 = ld_u64(x0b as *const u8, t23, 64);
				let t25 = ix_on(t21, t22);
				let t26 = ld_u32((x0b).wrapping_add((56u64) as usize) as *const u8, t25, 64);
				let t27 = add_r(x7, x11_0);
				let t28 = splat(4u32);
				let t29 = mul_r(t28, t27);
				let t30 = add_r(t26, t29);
				let t31: [uint32x4_t; 8] = lo(t30);
				let t32 = add64(t24, cat_w(t31, [Z; 8]));
				sta_u32(t32, t21, t3);
			}
			let t33 = add_r(x7, x11_0);
			let t34 = add_r(t33, x10);
			let t35 = splat(1u32);
			let t36 = sub_r(t34, t35);
			let t37 = iota(x0i);
			let t38 = ix_on(t19, t37);
			let t39 = ld_u64(x0b as *const u8, t38, 64);
			let t40 = ix_on(t19, t37);
			let t41 = ld_u32((x0b).wrapping_add((24u64) as usize) as *const u8, t40, 64);
			let t42: [uint32x4_t; 8] = core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32)));
			let t43 = add_r(t41, t42);
			let t44: [uint32x4_t; 8] = lo(t43);
			let t45 = add64(t39, cat_w(t44, [Z; 8]));
			sta_u32(t45, t19, t36);
		}
		x7 = add_r(x7, x11_4);
		x8 = (x8).wrapping_add(x3);
	}
	if (((x2) as u64 + 31) <= u32::MAX as u64 && (((0u32) as u64) < ((x2) as u64) || ((0u32) as u64) > ((x2) as u64 + 31))) {
		return;
	} else {
		// Lanes part: the chunk's lanes on both sides of the bound.
		let t46 = iota(x2);
		let t47 = cne_r(t46, t0);
		let t48 = and_r(live, t47);
		{
			live = bic_r(live, t48);
		}
		if any(&live) {
			let t49 = iota(x0i);
			let t50 = ix_on(live, t49);
			let t51 = ld_u64(x0b as *const u8, t50, 64);
			let t52 = ix_on(live, t49);
			let t53 = ld_u32((x0b).wrapping_add((56u64) as usize) as *const u8, t52, 64);
			let t54 = splat(4u32);
			let t55 = mul_r(t54, x7);
			let t56 = add_r(t53, t55);
			let t57: [uint32x4_t; 8] = lo(t56);
			let t58 = add64(t51, cat_w(t57, [Z; 8]));
			sta_u32(t58, live, x6);
			let t59 = ix_on(live, t49);
			let t60 = ld_u64(x0b as *const u8, t59, 64);
			let t61 = add64(t60, splat64(20u64));
			sta_u32(t61, live, x7);
			let t62 = i336ea059f4954a88(l, lid0, live, x1);
			let t63 = i1534d545a4e03154(l, lid0, live, x1, arg5, 1u32, t62, x7);
		}
	}
}

/// `rr_number`.
#[inline(never)]
pub(super) unsafe fn ib660548da04d8878(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: &mut [[uint32x4_t; 16]; 25], x1: [uint32x4_t; 8], x2: &mut [uint32x4_t; 16]) -> [uint32x4_t; 8] {
	let [mut x4, mut x5, mut x8, mut x3_8, mut x3_12] = [[Z; 8]; 5];
	let [mut x6, mut x7, mut x3_0] = [[Z; 16]; 3];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = i0517f1dee7f62eee(l, lid0, live, &mut (*x0), x1);
	let t1 = splat(44u32);
	let t2 = cne_r(t0, t1);
	let t3 = and_r(live, t2);
	{
		let t4 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
		res = bsl_r(t3, t4, res);
		live = bic_r(live, t3);
	}
	if any(&live) {
		let t5 = i7de19a53f870d677(l, lid0, live, &mut (*x0), x1);
		let t6 = iota(0u32);
		let t7 = ix_on(live, t6);
		x3_0 = ld_u64((t5.as_ptr() as *const u8) as *const u8, t7, 24);
		let t8 = addrs_w(x3_0, live);
		let t9 = ix_on(live, t6);
		x3_8 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(8) as *const u8, t9, 24);
		let t10 = ix_on(live, t6);
		x3_12 = ld_u32((t5.as_ptr() as *const u8).wrapping_add(12) as *const u8, t10, 24);
		x4 = x3_8;
		let t11 = clt_r(x4, x3_12);
		let t12: [uint32x4_t; 8] = lo(x4);
		let t13 = add64(x3_0, cat_w(t12, [Z; 8]));
		let t14 = lda_u8(t13, live);
		let t15 = splat(((45i32) as u32));
		let t16 = ceq_r(t14, t15);
		x5 = and_r(t11, t16);
		let t17 = clt_r(x4, x3_12);
		let t18: [uint32x4_t; 8] = lo(x4);
		let t19 = add64(x3_0, cat_w(t18, [Z; 8]));
		let t20 = lda_u8(t19, live);
		let t21 = ceq_r(t20, t15);
		let t22: [uint32x4_t; 8] = lo(x4);
		let t23 = add64(x3_0, cat_w(t22, [Z; 8]));
		let t24 = lda_u8(t23, live);
		let t25 = splat(((43i32) as u32));
		let t26 = ceq_r(t24, t25);
		let t27 = orr_r(t21, t26);
		let t28 = and_r(t17, t27);
		let t29 = and_r(live, t28);
		{
			let t30 = x4;
			x4 = sub_r(x4, t29);
		}
		let t31 = ceq_r(x4, x3_12);
		let t32 = and_r(live, t31);
		{
			let t33 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
			res = bsl_r(t32, t33, res);
			live = bic_r(live, t32);
		}
		if any(&live) {
			x6 = splat64(0u64);
			let mut t34 = [Z; 16];
			let t35 = and_r(live, x5);
			let t36 = bic_r(live, x5);
			{
				let t37 = splat64(9223372036854775808u64);
				t34 = bsl_w(t35, t37, t34);
			}
			{
				let t38 = splat64(9223372036854775807u64);
				t34 = bsl_w(t36, t38, t34);
			}
			x7 = t34;
			let mut t39 = live;
			loop {
				// Lanes part: each its own rounds.
				let t40 = clt_r(x4, x3_12);
				t39 = and_r(t39, t40);
				if !(any(&t39)) { break; }
				let t41: [uint32x4_t; 8] = lo(x4);
				let t42 = add64(x3_0, cat_w(t41, [Z; 8]));
				let t43 = lda_u8(t42, t39);
				let t44 = splat(48u32);
				x8 = sub_r(t43, t44);
				let t45 = splat(9u32);
				let t46 = cgt_r(x8, t45);
				let t47: [uint32x4_t; 8] = lo(x8);
				let t48 = sub64(x7, cat_w(t47, [Z; 8]));
				let t49 = splat(10u32);
				let (mut t50xl, mut t50xh, mut t50yl, mut t50yh) = ([0u32; 32], [0u32; 32], [0u32; 32], [0u32; 32]);
				vst1q_u32(t50xl.as_mut_ptr().add(0), t48[0]); vst1q_u32(t50xh.as_mut_ptr().add(0), t48[8]); vst1q_u32(t50yl.as_mut_ptr().add(0), t49[0]); vst1q_u32(t50yh.as_mut_ptr().add(0), Z);
				vst1q_u32(t50xl.as_mut_ptr().add(4), t48[1]); vst1q_u32(t50xh.as_mut_ptr().add(4), t48[9]); vst1q_u32(t50yl.as_mut_ptr().add(4), t49[1]); vst1q_u32(t50yh.as_mut_ptr().add(4), Z);
				vst1q_u32(t50xl.as_mut_ptr().add(8), t48[2]); vst1q_u32(t50xh.as_mut_ptr().add(8), t48[10]); vst1q_u32(t50yl.as_mut_ptr().add(8), t49[2]); vst1q_u32(t50yh.as_mut_ptr().add(8), Z);
				vst1q_u32(t50xl.as_mut_ptr().add(12), t48[3]); vst1q_u32(t50xh.as_mut_ptr().add(12), t48[11]); vst1q_u32(t50yl.as_mut_ptr().add(12), t49[3]); vst1q_u32(t50yh.as_mut_ptr().add(12), Z);
				vst1q_u32(t50xl.as_mut_ptr().add(16), t48[4]); vst1q_u32(t50xh.as_mut_ptr().add(16), t48[12]); vst1q_u32(t50yl.as_mut_ptr().add(16), t49[4]); vst1q_u32(t50yh.as_mut_ptr().add(16), Z);
				vst1q_u32(t50xl.as_mut_ptr().add(20), t48[5]); vst1q_u32(t50xh.as_mut_ptr().add(20), t48[13]); vst1q_u32(t50yl.as_mut_ptr().add(20), t49[5]); vst1q_u32(t50yh.as_mut_ptr().add(20), Z);
				vst1q_u32(t50xl.as_mut_ptr().add(24), t48[6]); vst1q_u32(t50xh.as_mut_ptr().add(24), t48[14]); vst1q_u32(t50yl.as_mut_ptr().add(24), t49[6]); vst1q_u32(t50yh.as_mut_ptr().add(24), Z);
				vst1q_u32(t50xl.as_mut_ptr().add(28), t48[7]); vst1q_u32(t50xh.as_mut_ptr().add(28), t48[15]); vst1q_u32(t50yl.as_mut_ptr().add(28), t49[7]); vst1q_u32(t50yh.as_mut_ptr().add(28), Z);
				for j in 0..32 { let q = (((t50xh[j] as u64) << 32 | t50xl[j] as u64) as u64).checked_div(((t50yh[j] as u64) << 32 | t50yl[j] as u64) as u64).unwrap_or(0) as u64; t50xl[j] = q as u32; t50xh[j] = (q >> 32) as u32; }
				let t51: [uint32x4_t; 8] = [vld1q_u32(t50xl.as_ptr().add(0)), vld1q_u32(t50xl.as_ptr().add(4)), vld1q_u32(t50xl.as_ptr().add(8)), vld1q_u32(t50xl.as_ptr().add(12)), vld1q_u32(t50xl.as_ptr().add(16)), vld1q_u32(t50xl.as_ptr().add(20)), vld1q_u32(t50xl.as_ptr().add(24)), vld1q_u32(t50xl.as_ptr().add(28))];
				let t52: [uint32x4_t; 8] = [vld1q_u32(t50xh.as_ptr().add(0)), vld1q_u32(t50xh.as_ptr().add(4)), vld1q_u32(t50xh.as_ptr().add(8)), vld1q_u32(t50xh.as_ptr().add(12)), vld1q_u32(t50xh.as_ptr().add(16)), vld1q_u32(t50xh.as_ptr().add(20)), vld1q_u32(t50xh.as_ptr().add(24)), vld1q_u32(t50xh.as_ptr().add(28))];
				let t53 = cat_w(t51, t52);
				let t54 = lt64(t53, x6);
				let t55 = orr_r(t46, t54);
				let t56 = and_r(t39, t55);
				{
					let t57 = splat(if ((0i32) != 0) { u32::MAX } else { 0 });
					res = bsl_r(t56, t57, res);
					live = bic_r(live, t56);
				}
				let t58 = and_r(t39, live);
				if any(&t58) {
					let t59 = mul64(x6, splat64(10u64));
					let t60: [uint32x4_t; 8] = lo(x8);
					let t61 = add64(t59, cat_w(t60, [Z; 8]));
					x6 = bsl_w(t58, t61, x6);
				}
				let t62 = and_r(t39, live);
				let t63 = splat(1u32);
				let t64 = add_r(x4, t63);
				let t65 = x4;
				x4 = t64;
				t39 = and_r(t39, live);
			}
			if any(&live) {
				let mut t66 = [Z; 16];
				let t67 = and_r(live, x5);
				let t68 = bic_r(live, x5);
				{
					let t69 = sub64(splat64(0u64), x6);
					t66 = bsl_w(t67, t69, t66);
				}
				{
					t66 = bsl_w(t68, x6, t66);
				}
				(*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 16]; 1]))[0] = bsl_w(live, t66, (*(core::ptr::addr_of_mut!((*x2)) as *mut [[uint32x4_t; 16]; 1]))[0]);
				let t70 = splat(if ((1i32) != 0) { u32::MAX } else { 0 });
				res = bsl_r(live, t70, res);
				live = bic_r(live, live);
			}
		}
	}
	res
}

/// `layer_index_on`.
#[inline(never)]
pub(super) unsafe fn ib7bbebdcc82f8fe6(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1: [uint32x4_t; 8]) -> [uint32x4_t; 8] {
	let mut x2: u32 = 0;
	let mut x4: u32 = 0;
	let [mut x3, mut x5] = [[Z; 8]; 2];
	let mut x6 = [Z; 16];
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	x2 = 112u32;
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 64);
	let t3 = add64(t2, splat64(((x2) as u64)));
	let t4 = lda_u32(t3, live);
	let t5 = sx64(t4);
	let t6 = mul64(t5, splat64(((8i64) as u64)));
	let t7 = add64(splat64(((((((x2) & (!(7u32)))) as i64)) as u64)), t6);
	x3 = lo(t7);
	x4 = 0u32;
	let t8 = ix_on(live, t0);
	let t9 = ld_u64(x0b as *const u8, t8, 64);
	let t10 = add64(t9, splat64(36u64));
	x5 = lda_u32(t10, live);
	let mut t11 = live;
	loop {
		// Lanes part: each its own rounds.
		let t12 = splat(x4);
		let t13 = clt_r(t12, x5);
		t11 = and_r(t11, t13);
		if !(any(&t11)) { break; }
		let t14 = ix_on(t11, t0);
		let t15 = ld_u64(x0b as *const u8, t14, 64);
		let t16: [uint32x4_t; 8] = lo(x3);
		let t17 = add64(t15, cat_w(t16, [Z; 8]));
		x6 = add64(t17, splat64((((x4).wrapping_mul(120u32)) as u64)));
		let t18 = addrs_w(x6, t11);
		let t19 = add64(x6, splat64(0u64));
		let t20: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add((0u64) as u64 as usize));
		let t21 = ldj_u32(|j| (t20[j] as *const u8) as *const u8);
		let t22 = splat(1u32);
		let t23 = ceq_r(t21, t22);
		let t24 = add64(x6, splat64(4u64));
		let t25: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add((4u64) as u64 as usize));
		let t26 = ldj_u32(|j| (t25[j] as *const u8) as *const u8);
		let t27 = [Z; 8];
		let t28 = ceq_r(t26, t27);
		let t29 = and_r(t23, t28);
		let t30 = add64(x6, splat64(8u64));
		let t31: [usize; 32] = core::array::from_fn(|j| t18[j].wrapping_add((8u64) as u64 as usize));
		let t32 = ldj_u16(|j| (t31[j] as *const u8) as *const u8);
		let t33 = ceq_r(t32, x1);
		let t34 = and_r(t29, t33);
		let t35 = and_r(t11, t34);
		{
			let t36 = splat(x4);
			res = bsl_r(t35, t36, res);
			live = bic_r(live, t35);
		}
		let t37 = and_r(t11, live);
		let t38 = x4;
		x4 = (x4).wrapping_add(1u32);
		t11 = and_r(t11, live);
	}
	if any(&live) {
		let t39 = splat(4294967295u32);
		res = bsl_r(live, t39, res);
		live = bic_r(live, live);
	}
	res
}

/// `k0_pass_stmts_items_n`.
#[inline(never)]
pub(super) unsafe fn ib8123dbe4e282ffc(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> [uint32x4_t; 8] {
	let mut x11: u32 = 0;
	let [mut x9, mut x10] = [[Z; 8]; 2];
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
	x10 = [Z; 8];
	x11 = 0u32;
	loop {
		// Rounds of one condition: every lane goes on.
		let t7 = splat(x11);
		let t8 = clt_r(t7, x9);
		let t9 = and_r(t8, live);
		if !(any(&t9)) { break; }
		let t10 = add64(x6, splat64((((400u32).wrapping_add((4u32).wrapping_mul(x11))) as u64)));
		let t11: [usize; 32] = core::array::from_fn(|j| t2[j].wrapping_add(((((400u32).wrapping_add((4u32).wrapping_mul(x11))) as u64)) as u64 as usize));
		let t12 = ldj_u32(|j| (t11[j] as *const u8) as *const u8);
		x10 = add_r(x10, t12);
		let t13 = x11;
		x11 = (x11).wrapping_add(1u32);
	}
	let t14 = splat(4u32);
	let t15 = mul_r(t14, x9);
	let t16 = splat(400u32);
	let t17 = add_r(t16, t15);
	let t18: [uint32x4_t; 8] = lo(t17);
	let t19 = add64(x6, cat_w(t18, [Z; 8]));
	sta_u32(t19, live, x10);
	res = x9;
	return res;
}

/// `text_utf8`.
#[inline(never)]
pub(super) unsafe fn ib8b3c6d213d2d5ab(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 8], x1: *const u8) -> [uint32x4_t; 8] {
	let mut live = k;
	let mut res = [Z; 8];
	if !any(&live) { return res; }
	let t0 = splat(128u32);
	let t1 = clt_r(x0, t0);
	let t2 = and_r(live, t1);
	if any(&t2) {
		let t3 = bits(&t2);
		if t3 != 0 {
		    let j = 31 - t3.leading_zeros() as usize;
		    (x1 as *mut u32).write_unaligned(words8(x0)[j]);
		}
		let t4 = splat(1u32);
		res = bsl_r(t2, t4, res);
		live = bic_r(live, t2);
	}
	if any(&live) {
		let t5 = splat(2048u32);
		let t6 = clt_r(x0, t5);
		let t7 = and_r(live, t6);
		if any(&t7) {
			let t8: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32(((6u32) & 31) as i32))));
			let t9 = splat(192u32);
			let t10 = orr_r(t9, t8);
			let t11 = splat(63u32);
			let t12 = and_r(x0, t11);
			let t13 = orr_r(t0, t12);
			let t14: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t13[r], vdupq_n_s32(((8u32) & 31) as i32)));
			let t15 = orr_r(t10, t14);
			let t16 = bits(&t7);
			if t16 != 0 {
			    let j = 31 - t16.leading_zeros() as usize;
			    (x1 as *mut u32).write_unaligned(words8(t15)[j]);
			}
			let t17 = splat(2u32);
			res = bsl_r(t7, t17, res);
			live = bic_r(live, t7);
		}
		if any(&live) {
			let t18 = splat(65536u32);
			let t19 = clt_r(x0, t18);
			let t20 = and_r(live, t19);
			if any(&t20) {
				let t21: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32(((12u32) & 31) as i32))));
				let t22 = splat(224u32);
				let t23 = orr_r(t22, t21);
				let t24: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32(((6u32) & 31) as i32))));
				let t25 = splat(63u32);
				let t26 = and_r(t24, t25);
				let t27 = orr_r(t0, t26);
				let t28: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t27[r], vdupq_n_s32(((8u32) & 31) as i32)));
				let t29 = orr_r(t23, t28);
				let t30 = and_r(x0, t25);
				let t31 = orr_r(t0, t30);
				let t32: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t31[r], vdupq_n_s32(((16u32) & 31) as i32)));
				let t33 = orr_r(t29, t32);
				let t34 = bits(&t20);
				if t34 != 0 {
				    let j = 31 - t34.leading_zeros() as usize;
				    (x1 as *mut u32).write_unaligned(words8(t33)[j]);
				}
				let t35 = splat(3u32);
				res = bsl_r(t20, t35, res);
				live = bic_r(live, t20);
			}
			if any(&live) {
				let t36: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32(((18u32) & 31) as i32))));
				let t37 = splat(240u32);
				let t38 = orr_r(t37, t36);
				let t39: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32(((12u32) & 31) as i32))));
				let t40 = splat(63u32);
				let t41 = and_r(t39, t40);
				let t42 = orr_r(t0, t41);
				let t43: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t42[r], vdupq_n_s32(((8u32) & 31) as i32)));
				let t44 = orr_r(t38, t43);
				let t45: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(x0[r], vnegq_s32(vdupq_n_s32(((6u32) & 31) as i32))));
				let t46 = and_r(t45, t40);
				let t47 = orr_r(t0, t46);
				let t48: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t47[r], vdupq_n_s32(((16u32) & 31) as i32)));
				let t49 = orr_r(t44, t48);
				let t50 = and_r(x0, t40);
				let t51 = orr_r(t0, t50);
				let t52: [uint32x4_t; 8] = core::array::from_fn(|r| vshlq_u32(t51[r], vdupq_n_s32(((24u32) & 31) as i32)));
				let t53 = orr_r(t49, t52);
				let t54 = bits(&live);
				if t54 != 0 {
				    let j = 31 - t54.leading_zeros() as usize;
				    (x1 as *mut u32).write_unaligned(words8(t53)[j]);
				}
				let t55 = splat(4u32);
				res = bsl_r(live, t55, res);
				live = bic_r(live, live);
			}
		}
	}
	res
}

/// `phase_sketch`.
#[inline(never)]
pub(super) unsafe fn ib8d24cb978d18bd2(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1: [uint32x4_t; 16], x2: [uint32x4_t; 16], x3: [uint32x4_t; 8], x4: u32, x5: u32, arg8: *const u8, arg8_x7: *const u8, arg5: *const u8) {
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
				let t42 = i36ab3d30e35c5ebf(l, lid0, t40, x9, x10, x11, x12);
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
				let t49 = i46a8b681fd0a900f(l, lid0, t38, x1, x15, t48, x3);
				i0154aeb42982d8be(l, lid0, t38, x9, t49, 1u64);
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
				let t60 = i46a8b681fd0a900f(l, lid0, t38, x1, x16, t58, t59);
				let t61: [uint32x4_t; 8] = lo(t60);
				let t62 = i82e3a1265395c029(l, lid0, t38, t55, t57, t61, x3);
				i31109209d37b6156(l, lid0, t38, x9, t62, 1u64);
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

/// `consolidate_stats_items_inner`.
#[inline(never)]
pub(super) unsafe fn ib9163c70755e7cee(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
					let t11 = i2f8458dfa60b24d4(l, lid0, live, arg0, t7, t8, x3, t9, t10);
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

/// `side_a`.
#[inline(never)]
pub(super) unsafe fn ib9306cf2fa62a21e(l: &Launch, lid0: u32, k: [uint32x4_t; 8], arg2: *const u8) -> [u8; 8] {
	let mut x1_0: u32 = 0;
	let mut x1_4: u32 = 0;
	let mut live = k;
	let mut res: [u8; 8] = [0u8; 8];
	if !any(&live) { return res; }
	x1_0 = 0u32;
	x1_4 = 0u32;
	x1_0 = (((arg2 as *const u64).read_unaligned()) as u32);
	x1_4 = (((arg2.wrapping_add(8u64 as usize) as *const u64).read_unaligned()) as u32);
	let mut t0 = [0u8; 8];
	(t0.as_mut_ptr().add(0) as *mut u32).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(4) as *mut u32).write_unaligned(x1_4);
	res = (t0.as_ptr() as *const [u8; 8]).read_unaligned();
	return res;
}

/// `ukl_tg_barrier_device`.
#[inline(always)]
pub(super) unsafe fn ib94e29d335e87dd6(l: &Launch, lid0: u32, k: [uint32x4_t; 8]) {
	let mut live = k;
	if !any(&live) { return; }
}

/// `phase_segments`.
#[inline(never)]
pub(super) unsafe fn ibb1177a3b3299f4a(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: [uint32x4_t; 8]) {
	let [mut x3, mut x4, mut x5] = [[Z; 8]; 3];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 64);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32((x1b).wrapping_add((16u64) as usize) as *const u8, t3, 64);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32((x1b).wrapping_add((20u64) as usize) as *const u8, t5, 64);
	let t7 = splat(12u32);
	x3 = i2f55bcabb67d7702(l, lid0, live, t2, t7, t4, t6);
	let t8 = [Z; 8];
	let t9 = cgt_r(x2, t8);
	let t10 = and_r(live, t9);
	let mut t11: [uint32x4_t; 8] = t9;
	if any(&t10) {
		let t12 = ix_on(t10, t0);
		let t13 = ld_u64(x1b as *const u8, t12, 64);
		let t14 = splat(1u32);
		let t15 = sub_r(x2, t14);
		let t16 = splat(4u32);
		let t17 = mul_r(t16, t15);
		let t18 = add_r(x3, t17);
		let t19: [uint32x4_t; 8] = lo(t18);
		let t20 = add64(t13, cat_w(t19, [Z; 8]));
		let t21 = lda_u32(t20, t10);
		let t22 = ix_on(t10, t0);
		let t23 = ld_u64(x1b as *const u8, t22, 64);
		let t24 = mul_r(t16, x2);
		let t25 = add_r(x3, t24);
		let t26: [uint32x4_t; 8] = lo(t25);
		let t27 = add64(t23, cat_w(t26, [Z; 8]));
		let t28 = lda_u32(t27, t10);
		let t29 = id6e20259df636abd(l, lid0, t10, x0b, x0i, t21, t28);
		let t30 = splat(((0i32) as u32));
		let t31 = ceq_r(t29, t30);
		t11 = bsl_r(t10, t31, t11);
	}
	let t32 = and_r(live, t11);
	if any(&t32) {
		let t33 = ix_on(t32, t0);
		let t34 = ld_u64(x1b as *const u8, t33, 64);
		let t35 = ix_on(t32, t0);
		let t36 = ld_u32((x1b).wrapping_add((24u64) as usize) as *const u8, t35, 64);
		let t37 = splat(4u32);
		let t38 = mul_r(t37, x2);
		let t39 = add_r(t36, t38);
		let t40: [uint32x4_t; 8] = lo(t39);
		let t41 = add64(t34, cat_w(t40, [Z; 8]));
		let t42 = splat(((0i32) as u32));
		sta_u32(t41, t32, t42);
		live = bic_r(live, t32);
	}
	if any(&live) {
		let t43 = splat(((0i32) as u32));
		x4 = t43;
		x5 = x2;
		let mut t44 = live;
		loop {
			// Lanes part: each its own rounds.
			let t45 = iota(x0i);
			let t46 = ix_on(t44, t45);
			let t47 = ld_u32((x0b).wrapping_add((36u64) as usize) as *const u8, t46, 40);
			let t48 = clt_r(x5, t47);
			let t49 = and_r(t44, t48);
			let mut t50: [uint32x4_t; 8] = t48;
			if any(&t49) {
				let t51 = ceq_r(x5, x2);
				let t52 = bic_r(t49, t51);
				let mut t53: [uint32x4_t; 8] = t51;
				if any(&t52) {
					let t54 = ix_on(t52, t0);
					let t55 = ld_u64(x1b as *const u8, t54, 64);
					let t56 = splat(4u32);
					let t57 = mul_r(t56, x5);
					let t58 = add_r(x3, t57);
					let t59: [uint32x4_t; 8] = lo(t58);
					let t60 = add64(t55, cat_w(t59, [Z; 8]));
					let t61 = lda_u32(t60, t52);
					let t62 = ix_on(t52, t0);
					let t63 = ld_u64(x1b as *const u8, t62, 64);
					let t64 = mul_r(t56, x2);
					let t65 = add_r(x3, t64);
					let t66: [uint32x4_t; 8] = lo(t65);
					let t67 = add64(t63, cat_w(t66, [Z; 8]));
					let t68 = lda_u32(t67, t52);
					let t69 = id6e20259df636abd(l, lid0, t52, x0b, x0i, t61, t68);
					let t70 = ceq_r(t69, t43);
					t53 = bsl_r(t52, t70, t53);
				}
				t50 = bsl_r(t49, t53, t50);
			}
			t44 = and_r(t44, t50);
			if !(any(&t44)) { break; }
			let t71 = ix_on(t44, t0);
			let t72 = ld_u64(x1b as *const u8, t71, 64);
			let t73 = splat(4u32);
			let t74 = mul_r(t73, x5);
			let t75 = add_r(x3, t74);
			let t76: [uint32x4_t; 8] = lo(t75);
			let t77 = add64(t72, cat_w(t76, [Z; 8]));
			let t78 = lda_u32(t77, t44);
			let t79 = ib181d6c6b9691b5d(l, lid0, t44, x0b, x0i, t78);
			let t80 = add_r(x4, t79);
			x4 = bsl_r(t44, t80, x4);
			let t81 = and_r(t44, live);
			let t82 = splat(1u32);
			let t83 = add_r(x5, t82);
			let t84 = x5;
			x5 = t83;
		}
		let t85 = splat(((-1i32) as u32));
		let t86: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t85[r])));
		let t87 = splat(((1i32) as u32));
		let t88: [uint32x4_t; 8] = core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t87[r])));
		let t89 = orr_r(t86, t88);
		let t90 = and_r(live, t89);
		if any(&t90) {
			i271033618fbe2cdf(l, lid0, t90, x1b, x1i, 1u32);
		}
		let t91 = splat(((-1i32) as u32));
		let t92: [uint32x4_t; 8] = core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t91[r])));
		let mut t93 = [Z; 8];
		let t94 = and_r(live, t92);
		let t95 = bic_r(live, t92);
		{
			let t96 = splat(((-1i32) as u32));
			t93 = bsl_r(t94, t96, t93);
		}
		{
			let t97: [uint32x4_t; 8] = core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x4[r]), vreinterpretq_s32_u32(t87[r])));
			let mut t98 = [Z; 8];
			let t99 = and_r(t95, t97);
			let t100 = bic_r(t95, t97);
			{
				t98 = bsl_r(t99, t87, t98);
			}
			{
				t98 = bsl_r(t100, x4, t98);
			}
			t93 = bsl_r(t95, t98, t93);
		}
		let t101 = ix_on(live, t0);
		let t102 = ld_u64(x1b as *const u8, t101, 64);
		let t103 = ix_on(live, t0);
		let t104 = ld_u32((x1b).wrapping_add((24u64) as usize) as *const u8, t103, 64);
		let t105 = splat(4u32);
		let t106 = mul_r(t105, x2);
		let t107 = add_r(t104, t106);
		let t108: [uint32x4_t; 8] = lo(t107);
		let t109 = add64(t102, cat_w(t108, [Z; 8]));
		sta_u32(t109, live, t93);
	}
}

/// `clif_col_sealed`.
#[inline(never)]
pub(super) unsafe fn ibb283a7d1b7c284f(l: &Launch, lid0: u32, k: [uint32x4_t; 8], x0: [uint32x4_t; 16], x1: [uint32x4_t; 16], x2: [uint32x4_t; 8]) -> [uint32x4_t; 16] {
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
	let [mut x4, mut x6, mut x27, mut x31, mut x33, mut x35, mut x40, mut x56, mut x63, mut x83, mut x84, mut x88, mut x90, mut x92, mut x100, mut x116, mut x137, mut x138, mut x143, mut x159, mut x180, mut x185, mut x188, mut x190, mut x237] = [[Z; 8]; 25];
	let [mut x3, mut x5, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x24, mut x25, mut x26, mut x29, mut x30, mut x34, mut x36, mut x37, mut x38, mut x39, mut x41, mut x42, mut x43, mut x44, mut x45, mut x46, mut x47, mut x48, mut x49, mut x50, mut x51, mut x52, mut x53, mut x54, mut x55, mut x57, mut x58, mut x59, mut x60, mut x61, mut x62, mut x66, mut x67, mut x68, mut x69, mut x70, mut x71, mut x72, mut x73, mut x74, mut x75, mut x76, mut x77, mut x78, mut x79, mut x80, mut x81, mut x82, mut x86, mut x87, mut x91, mut x93, mut x94, mut x95, mut x96, mut x99, mut x101, mut x102, mut x103, mut x104, mut x105, mut x106, mut x107, mut x108, mut x109, mut x110, mut x111, mut x112, mut x113, mut x114, mut x115, mut x117, mut x118, mut x119, mut x120, mut x121, mut x122, mut x123, mut x124, mut x125, mut x126, mut x127, mut x128, mut x129, mut x130, mut x131, mut x132, mut x133, mut x134, mut x135, mut x136, mut x139, mut x141, mut x142, mut x145, mut x146, mut x147, mut x148, mut x149, mut x150, mut x151, mut x152, mut x153, mut x154, mut x155, mut x156, mut x157, mut x158, mut x160, mut x161, mut x162, mut x163, mut x164, mut x165, mut x166, mut x167, mut x168, mut x169, mut x170, mut x171, mut x172, mut x173, mut x174, mut x175, mut x176, mut x177, mut x178, mut x179, mut x181, mut x183, mut x184, mut x187, mut x189, mut x191, mut x192, mut x193, mut x194, mut x195, mut x196, mut x197, mut x198, mut x199, mut x200, mut x201, mut x202, mut x203, mut x204, mut x205, mut x206, mut x207, mut x208, mut x209, mut x210, mut x211, mut x212, mut x213, mut x214, mut x215, mut x216, mut x217, mut x218, mut x219, mut x220, mut x221, mut x222, mut x223, mut x224, mut x225, mut x226, mut x227, mut x228, mut x229, mut x230, mut x231, mut x232, mut x233, mut x235, mut x236, mut x239, mut x240, mut x241, mut x242, mut x243, mut x244, mut x245, mut x246, mut x247, mut x248, mut x249, mut x250, mut x251, mut x252, mut x253, mut x254, mut x255, mut x256, mut x257, mut x258] = [[Z; 16]; 217];
	let mut live = k;
	let mut res = [Z; 16];
	if !any(&live) { return res; }
	let t0 = splat64(0u64);
	x3 = t0;
	let t1 = [Z; 8];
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
	x5 = cat_w(lo(x4), [Z; 8]);
	let t2 = add64(x0, x3);
	x6 = lda_u32(t2, live);
	let t3 = add64(x3, splat64(4u64));
	let t4 = add64(x0, t3);
	x27 = lda_u32(t4, live);
	x7 = cat_w(lo(x27), [Z; 8]);
	let t5 = add64(x3, splat64(24u64));
	let t6 = add64(x0, t5);
	x8 = lda_u64(t6, live);
	x28 = 1u64;
	let t7: [uint32x4_t; 8] = lo(x7);
	let t8 = splat(63u32);
	let t9 = and_r(t7, t8);
	let t10: [uint32x4_t; 8] = lo(t9);
	x29 = shlv64(splat64(x28), t10);
	x30 = add64(x29, splat64(18446744073709551615u64));
	let t11 = ge64(x7, splat64(64u64));
	x31 = core::array::from_fn(|r| vshrq_n_u32::<31>(t11[r]));
	x32 = 18446744073709551615u64;
	let t12 = splat(((0i32) as u32));
	let t13 = cne_r(x31, t12);
	let mut t14 = [Z; 16];
	let t15 = and_r(live, t13);
	let t16 = bic_r(live, t13);
	{
		let t17 = splat64(x32);
		t14 = bsl_w(t15, t17, t14);
	}
	{
		t14 = bsl_w(t16, x30, t14);
	}
	x9 = t14;
	let t18 = ceq_r(x6, t1);
	x33 = core::array::from_fn(|r| vshrq_n_u32::<31>(t18[r]));
	let t19 = cne_r(x33, t12);
	let t20 = and_r(t19, live);
	if any(&t20) {
		x34 = x8;
		x10 = x34;
	} else {
		let t21 = add64(x3, splat64(48u64));
		let t22 = add64(x0, t21);
		x35 = lda_u32(t22, live);
		x36 = sx64(x35);
		x37 = add64(x3, splat64(48u64));
		x38 = and_r(x37, splat64(18446744073709551608u64));
		x39 = mul64(x36, splat64(8u64));
		x11 = add64(x38, x39);
		let t23 = splat(1u32);
		let t24 = ceq_r(x6, t23);
		x40 = core::array::from_fn(|r| vshrq_n_u32::<31>(t24[r]));
		let t25 = cne_r(x40, t12);
		let t26 = and_r(t25, live);
		if any(&t26) {
			x41 = mul64(x5, x7);
			x42 = shr64(x41, ((6u64) as u32));
			let t27 = and_r(lo(x41), t8);
			x43 = cat_w(lo(t27), [Z; 8]);
			x44 = shl64(x42, ((3u64) as u32));
			x45 = add64(x11, x44);
			let t28 = add64(x0, x45);
			x46 = lda_u64(t28, live);
			let t29 = add64(x45, splat64(8u64));
			let t30 = add64(x0, t29);
			x47 = lda_u64(t30, live);
			let t31: [uint32x4_t; 8] = lo(x43);
			let t32 = and_r(t31, t8);
			let t33: [uint32x4_t; 8] = lo(t32);
			x48 = shrv64(x46, t33);
			x49 = shl64(x47, ((1u64) as u32));
			x50 = sub64(splat64(63u64), x43);
			let t34: [uint32x4_t; 8] = lo(x50);
			let t35 = and_r(t34, t8);
			let t36: [uint32x4_t; 8] = lo(t35);
			x51 = shlv64(x49, t36);
			x52 = orr_r(x48, x51);
			x53 = and_r(x52, x9);
			x54 = add64(x8, x53);
			x55 = x54;
			x12 = x55;
		} else {
			let t37 = splat(3u32);
			let t38 = ceq_r(x6, t37);
			x56 = core::array::from_fn(|r| vshrq_n_u32::<31>(t38[r]));
			let t39 = cne_r(x56, t12);
			let t40 = and_r(t39, live);
			if any(&t40) {
				let t41 = add64(x3, splat64(32u64));
				let t42 = add64(x0, t41);
				x57 = lda_u64(t42, live);
				let t43 = add64(x3, splat64(40u64));
				let t44 = add64(x0, t43);
				x14 = lda_u64(t44, live);
				x58 = sar64(x57, ((16i64) as u32));
				let t45 = splat(65535u32);
				let t46 = and_r(lo(x57), t45);
				x59 = cat_w(lo(t46), [Z; 8]);
				x60 = mul64(x5, x58);
				x61 = mul64(x5, x59);
				x62 = shr64(x61, ((16u64) as u32));
				x15 = add64(x60, x62);
				let t47 = eq64(x7, splat64(0u64));
				x63 = core::array::from_fn(|r| vshrq_n_u32::<31>(t47[r]));
				x16 = mul64(x5, x7);
				let t48 = cne_r(x63, t12);
				let t49 = and_r(t48, live);
				if any(&t49) {
					x64 = 0u64;
					x65 = x64;
					x17 = splat64(x65);
				} else {
					x66 = shr64(x16, ((6u64) as u32));
					let t50 = and_r(lo(x16), t8);
					x67 = cat_w(lo(t50), [Z; 8]);
					x68 = shl64(x66, ((3u64) as u32));
					x69 = add64(x11, x68);
					let t51 = add64(x0, x69);
					x70 = lda_u64(t51, live);
					let t52 = add64(x69, splat64(8u64));
					let t53 = add64(x0, t52);
					x71 = lda_u64(t53, live);
					let t54: [uint32x4_t; 8] = lo(x67);
					let t55 = and_r(t54, t8);
					let t56: [uint32x4_t; 8] = lo(t55);
					x72 = shrv64(x70, t56);
					x73 = shl64(x71, ((1u64) as u32));
					x74 = sub64(splat64(63u64), x67);
					let t57: [uint32x4_t; 8] = lo(x74);
					let t58 = and_r(t57, t8);
					let t59: [uint32x4_t; 8] = lo(t58);
					x75 = shlv64(x73, t59);
					x76 = orr_r(x72, x75);
					x77 = and_r(x76, x9);
					x78 = x77;
					x17 = x78;
				}
				x79 = add64(x8, x15);
				x80 = add64(x79, x14);
				x81 = add64(x80, x17);
				x82 = x81;
				x13 = x82;
			} else {
				let t60 = splat(2u32);
				let t61 = ceq_r(x6, t60);
				x83 = core::array::from_fn(|r| vshrq_n_u32::<31>(t61[r]));
				let t62 = cne_r(x83, t12);
				let t63 = and_r(t62, live);
				if any(&t63) {
					let t64 = add64(x3, splat64(12u64));
					let t65 = add64(x0, t64);
					x84 = lda_u32(t65, live);
					x19 = cat_w(lo(x84), [Z; 8]);
					x85 = 1u64;
					let t66: [uint32x4_t; 8] = lo(x19);
					let t67 = and_r(t66, t8);
					let t68: [uint32x4_t; 8] = lo(t67);
					x86 = shlv64(splat64(x85), t68);
					x87 = add64(x86, splat64(18446744073709551615u64));
					let t69 = ge64(x19, splat64(64u64));
					x88 = core::array::from_fn(|r| vshrq_n_u32::<31>(t69[r]));
					x89 = 18446744073709551615u64;
					let t70 = cne_r(x88, t12);
					let mut t71 = [Z; 16];
					let t72 = and_r(live, t70);
					let t73 = bic_r(live, t70);
					{
						let t74 = splat64(x89);
						t71 = bsl_w(t72, t74, t71);
					}
					{
						t71 = bsl_w(t73, x87, t71);
					}
					x20 = t71;
					let t75 = add64(x3, splat64(16u64));
					let t76 = add64(x0, t75);
					x90 = lda_u32(t76, live);
					x91 = cat_w(lo(x90), [Z; 8]);
					let t77 = add64(x3, splat64(56u64));
					let t78 = add64(x0, t77);
					x92 = lda_u32(t78, live);
					x93 = sx64(x92);
					x94 = add64(x3, splat64(56u64));
					x95 = and_r(x94, splat64(18446744073709551608u64));
					x96 = mul64(x93, splat64(8u64));
					x21 = add64(x95, x96);
					x97 = 0u64;
					x98 = x97;
					x99 = x91;
					x22 = splat64(x98);
					x23 = x99;
					't79: loop {
						if !(((1i32) != 0)) { break; }
						't80: {
							x25 = sub64(x23, x22);
							let t81 = lt64(splat64(1u64), x25);
							x100 = core::array::from_fn(|r| vshrq_n_u32::<31>(t81[r]));
							let t82 = cne_r(x100, t12);
							let t83 = and_r(t82, live);
							if any(&t83) {
								x101 = shr64(x25, ((1u64) as u32));
								x102 = add64(x22, x101);
								x103 = mul64(x102, x19);
								x104 = shr64(x103, ((6u64) as u32));
								let t84 = and_r(lo(x103), t8);
								x105 = cat_w(lo(t84), [Z; 8]);
								x106 = shl64(x104, ((3u64) as u32));
								x107 = add64(x21, x106);
								let t85 = add64(x0, x107);
								x108 = lda_u64(t85, live);
								let t86 = add64(x107, splat64(8u64));
								let t87 = add64(x0, t86);
								x109 = lda_u64(t87, live);
								let t88: [uint32x4_t; 8] = lo(x105);
								let t89 = and_r(t88, t8);
								let t90: [uint32x4_t; 8] = lo(t89);
								x110 = shrv64(x108, t90);
								x111 = shl64(x109, ((1u64) as u32));
								x112 = sub64(splat64(63u64), x105);
								let t91: [uint32x4_t; 8] = lo(x112);
								let t92 = and_r(t91, t8);
								let t93: [uint32x4_t; 8] = lo(t92);
								x113 = shlv64(x111, t93);
								x114 = orr_r(x110, x113);
								x115 = and_r(x114, x20);
								let t94 = ge64(x5, x115);
								x116 = core::array::from_fn(|r| vshrq_n_u32::<31>(t94[r]));
								let t95 = cne_r(x116, t12);
								let mut t96 = [Z; 16];
								let t97 = and_r(live, t95);
								let t98 = bic_r(live, t95);
								{
									t96 = bsl_w(t97, x102, t96);
								}
								{
									t96 = bsl_w(t98, x22, t96);
								}
								x117 = t96;
								let t99 = cne_r(x116, t12);
								let mut t100 = [Z; 16];
								let t101 = and_r(live, t99);
								let t102 = bic_r(live, t99);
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
					x122 = mul64(x24, x7);
					x123 = shr64(x122, ((6u64) as u32));
					let t103 = and_r(lo(x122), t8);
					x124 = cat_w(lo(t103), [Z; 8]);
					x125 = shl64(x123, ((3u64) as u32));
					x126 = add64(x11, x125);
					let t104 = add64(x0, x126);
					x127 = lda_u64(t104, live);
					let t105 = add64(x126, splat64(8u64));
					let t106 = add64(x0, t105);
					x128 = lda_u64(t106, live);
					let t107: [uint32x4_t; 8] = lo(x124);
					let t108 = and_r(t107, t8);
					let t109: [uint32x4_t; 8] = lo(t108);
					x129 = shrv64(x127, t109);
					x130 = shl64(x128, ((1u64) as u32));
					x131 = sub64(splat64(63u64), x124);
					let t110: [uint32x4_t; 8] = lo(x131);
					let t111 = and_r(t110, t8);
					let t112: [uint32x4_t; 8] = lo(t111);
					x132 = shlv64(x130, t112);
					x133 = orr_r(x129, x132);
					x134 = and_r(x133, x9);
					x135 = add64(x8, x134);
					x136 = x135;
					x18 = x136;
				} else {
					let t113 = splat(5u32);
					let t114 = ceq_r(x6, t113);
					x137 = core::array::from_fn(|r| vshrq_n_u32::<31>(t114[r]));
					let t115 = cne_r(x137, t12);
					let t116 = and_r(t115, live);
					if any(&t116) {
						let t117 = add64(x3, splat64(12u64));
						let t118 = add64(x0, t117);
						x138 = lda_u32(t118, live);
						x139 = cat_w(lo(x138), [Z; 8]);
						x140 = 1u64;
						let t119: [uint32x4_t; 8] = lo(x139);
						let t120 = and_r(t119, t8);
						let t121: [uint32x4_t; 8] = lo(t120);
						x141 = shlv64(splat64(x140), t121);
						x142 = add64(x141, splat64(18446744073709551615u64));
						let t122 = ge64(x139, splat64(64u64));
						x143 = core::array::from_fn(|r| vshrq_n_u32::<31>(t122[r]));
						x144 = 18446744073709551615u64;
						let t123 = cne_r(x143, t12);
						let mut t124 = [Z; 16];
						let t125 = and_r(live, t123);
						let t126 = bic_r(live, t123);
						{
							let t127 = splat64(x144);
							t124 = bsl_w(t125, t127, t124);
						}
						{
							t124 = bsl_w(t126, x142, t124);
						}
						x145 = t124;
						x146 = mul64(x5, x139);
						x147 = shr64(x146, ((6u64) as u32));
						let t128 = and_r(lo(x146), t8);
						x148 = cat_w(lo(t128), [Z; 8]);
						x149 = shl64(x147, ((3u64) as u32));
						x150 = add64(x11, x149);
						let t129 = add64(x0, x150);
						x151 = lda_u64(t129, live);
						let t130 = add64(x150, splat64(8u64));
						let t131 = add64(x0, t130);
						x152 = lda_u64(t131, live);
						let t132: [uint32x4_t; 8] = lo(x148);
						let t133 = and_r(t132, t8);
						let t134: [uint32x4_t; 8] = lo(t133);
						x153 = shrv64(x151, t134);
						x154 = shl64(x152, ((1u64) as u32));
						x155 = sub64(splat64(63u64), x148);
						let t135: [uint32x4_t; 8] = lo(x155);
						let t136 = and_r(t135, t8);
						let t137: [uint32x4_t; 8] = lo(t136);
						x156 = shlv64(x154, t137);
						x157 = orr_r(x153, x156);
						x158 = and_r(x157, x145);
						let t138 = add64(x3, splat64(56u64));
						let t139 = add64(x0, t138);
						x159 = lda_u32(t139, live);
						x160 = sx64(x159);
						x161 = add64(x3, splat64(56u64));
						x162 = and_r(x161, splat64(18446744073709551608u64));
						x163 = mul64(x160, splat64(8u64));
						x164 = add64(x162, x163);
						x165 = mul64(x158, x7);
						x166 = shr64(x165, ((6u64) as u32));
						let t140 = and_r(lo(x165), t8);
						x167 = cat_w(lo(t140), [Z; 8]);
						x168 = shl64(x166, ((3u64) as u32));
						x169 = add64(x164, x168);
						let t141 = add64(x0, x169);
						x170 = lda_u64(t141, live);
						let t142 = add64(x169, splat64(8u64));
						let t143 = add64(x0, t142);
						x171 = lda_u64(t143, live);
						let t144: [uint32x4_t; 8] = lo(x167);
						let t145 = and_r(t144, t8);
						let t146: [uint32x4_t; 8] = lo(t145);
						x172 = shrv64(x170, t146);
						x173 = shl64(x171, ((1u64) as u32));
						x174 = sub64(splat64(63u64), x167);
						let t147: [uint32x4_t; 8] = lo(x174);
						let t148 = and_r(t147, t8);
						let t149: [uint32x4_t; 8] = lo(t148);
						x175 = shlv64(x173, t149);
						x176 = orr_r(x172, x175);
						x177 = and_r(x176, x9);
						x178 = add64(x8, x177);
						x179 = x178;
						x26 = x179;
					} else {
						let t150 = add64(x3, splat64(12u64));
						let t151 = add64(x0, t150);
						x180 = lda_u32(t151, live);
						x181 = cat_w(lo(x180), [Z; 8]);
						x182 = 1u64;
						let t152: [uint32x4_t; 8] = lo(x181);
						let t153 = and_r(t152, t8);
						let t154: [uint32x4_t; 8] = lo(t153);
						x183 = shlv64(splat64(x182), t154);
						x184 = add64(x183, splat64(18446744073709551615u64));
						let t155 = ge64(x181, splat64(64u64));
						x185 = core::array::from_fn(|r| vshrq_n_u32::<31>(t155[r]));
						x186 = 18446744073709551615u64;
						let t156 = cne_r(x185, t12);
						let mut t157 = [Z; 16];
						let t158 = and_r(live, t156);
						let t159 = bic_r(live, t156);
						{
							let t160 = splat64(x186);
							t157 = bsl_w(t158, t160, t157);
						}
						{
							t157 = bsl_w(t159, x184, t157);
						}
						x187 = t157;
						let t161 = add64(x3, splat64(16u64));
						let t162 = add64(x0, t161);
						x188 = lda_u32(t162, live);
						x189 = cat_w(lo(x188), [Z; 8]);
						let t163 = add64(x3, splat64(56u64));
						let t164 = add64(x0, t163);
						x190 = lda_u32(t164, live);
						x191 = sx64(x190);
						x192 = add64(x3, splat64(56u64));
						x193 = and_r(x192, splat64(18446744073709551608u64));
						x194 = mul64(x191, splat64(8u64));
						x195 = add64(x193, x194);
						x196 = mul64(x189, x7);
						x197 = add64(x196, splat64(63u64));
						x198 = shr64(x197, ((6u64) as u32));
						x199 = add64(x198, splat64(1u64));
						x200 = shl64(x199, ((6u64) as u32));
						x201 = shr64(x5, ((7u64) as u32));
						x202 = mul64(x201, x7);
						x203 = shr64(x202, ((6u64) as u32));
						let t165 = and_r(lo(x202), t8);
						x204 = cat_w(lo(t165), [Z; 8]);
						x205 = shl64(x203, ((3u64) as u32));
						x206 = add64(x195, x205);
						let t166 = add64(x0, x206);
						x207 = lda_u64(t166, live);
						let t167 = add64(x206, splat64(8u64));
						let t168 = add64(x0, t167);
						x208 = lda_u64(t168, live);
						let t169: [uint32x4_t; 8] = lo(x204);
						let t170 = and_r(t169, t8);
						let t171: [uint32x4_t; 8] = lo(t170);
						x209 = shrv64(x207, t171);
						x210 = shl64(x208, ((1u64) as u32));
						x211 = sub64(splat64(63u64), x204);
						let t172: [uint32x4_t; 8] = lo(x211);
						let t173 = and_r(t172, t8);
						let t174: [uint32x4_t; 8] = lo(t173);
						x212 = shlv64(x210, t174);
						x213 = orr_r(x209, x212);
						x214 = and_r(x213, x9);
						x215 = mul64(x201, x181);
						x216 = add64(x200, x215);
						x217 = shr64(x216, ((6u64) as u32));
						let t175 = and_r(lo(x216), t8);
						x218 = cat_w(lo(t175), [Z; 8]);
						x219 = shl64(x217, ((3u64) as u32));
						x220 = add64(x195, x219);
						let t176 = add64(x0, x220);
						x221 = lda_u64(t176, live);
						let t177 = add64(x220, splat64(8u64));
						let t178 = add64(x0, t177);
						x222 = lda_u64(t178, live);
						let t179: [uint32x4_t; 8] = lo(x218);
						let t180 = and_r(t179, t8);
						let t181: [uint32x4_t; 8] = lo(t180);
						x223 = shrv64(x221, t181);
						x224 = shl64(x222, ((1u64) as u32));
						x225 = sub64(splat64(63u64), x218);
						let t182: [uint32x4_t; 8] = lo(x225);
						let t183 = and_r(t182, t8);
						let t184: [uint32x4_t; 8] = lo(t183);
						x226 = shlv64(x224, t184);
						x227 = orr_r(x223, x226);
						x228 = and_r(x227, x187);
						let t185 = splat(127u32);
						let t186 = and_r(lo(x228), t185);
						x229 = cat_w(lo(t186), [Z; 8]);
						x230 = shr64(x228, ((7u64) as u32));
						let t187 = and_r(lo(x5), t185);
						x231 = cat_w(lo(t187), [Z; 8]);
						x232 = mul64(x231, x229);
						x233 = add64(x230, x232);
						x234 = 1u64;
						let t188: [uint32x4_t; 8] = lo(x229);
						let t189 = and_r(t188, t8);
						let t190: [uint32x4_t; 8] = lo(t189);
						x235 = shlv64(splat64(x234), t190);
						x236 = add64(x235, splat64(18446744073709551615u64));
						let t191 = ge64(x229, splat64(64u64));
						x237 = core::array::from_fn(|r| vshrq_n_u32::<31>(t191[r]));
						x238 = 18446744073709551615u64;
						let t192 = cne_r(x237, t12);
						let mut t193 = [Z; 16];
						let t194 = and_r(live, t192);
						let t195 = bic_r(live, t192);
						{
							let t196 = splat64(x238);
							t193 = bsl_w(t194, t196, t193);
						}
						{
							t193 = bsl_w(t195, x236, t193);
						}
						x239 = t193;
						x240 = shr64(x233, ((6u64) as u32));
						let t197 = and_r(lo(x233), t8);
						x241 = cat_w(lo(t197), [Z; 8]);
						x242 = shl64(x240, ((3u64) as u32));
						x243 = add64(x11, x242);
						let t198 = add64(x0, x243);
						x244 = lda_u64(t198, live);
						let t199 = add64(x243, splat64(8u64));
						let t200 = add64(x0, t199);
						x245 = lda_u64(t200, live);
						let t201: [uint32x4_t; 8] = lo(x241);
						let t202 = and_r(t201, t8);
						let t203: [uint32x4_t; 8] = lo(t202);
						x246 = shrv64(x244, t203);
						x247 = shl64(x245, ((1u64) as u32));
						x248 = sub64(splat64(63u64), x241);
						let t204: [uint32x4_t; 8] = lo(x248);
						let t205 = and_r(t204, t8);
						let t206: [uint32x4_t; 8] = lo(t205);
						x249 = shlv64(x247, t206);
						x250 = orr_r(x246, x249);
						x251 = and_r(x250, x239);
						x252 = add64(x8, x214);
						x253 = add64(x252, x251);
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


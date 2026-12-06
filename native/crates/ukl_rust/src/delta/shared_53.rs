//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `k0_pass_place_items_inner`.
pub(super) unsafe fn ifbd59188107c32ac(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i1fa30abd8e00a5bb(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i1fa30abd8e00a5bb(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wv_counts`.
pub(super) unsafe fn ifbe57e5b4724ae5a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: R<2>, x4: u32) -> R<2> {
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x5 = i6c3538c2df6a1f50(l, lid0, live, x0, x1, x2, x3, x4);
	let t0 = splat64(x2 as usize as u64);
	let t1 = Z2;
	let t2 = i3440cf059c1b5924(l, lid0, live, t0, x3, t1);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x2 as *const u8, t3, 1);
	let t5 = splat64(x0 as usize as u64);
	let t6 = splat(x4);
	x6 = iff65a2ae1240dfca(l, lid0, live, t5, t4, t6);
	let t7 = splat(4294967295u32);
	let t8 = ceq_r(x5, t7);
	let t9 = live & !t8;
	let mut t10: R<2> = t8;
	if any(&t9) {
		let t11: R<2>;
		let t12 = bits(&t9);
		if t12.count_ones() <= 2 {
			let t13 = words2(x6);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = i6e4935fbf878fea9(l, lid0, splat(u32::MAX), x0, t13[j]);
				t14[j] = if t16 { u32::MAX } else { 0 };
			}
			t11 = regs2(t14);
		} else {
			let t17 = splat64(x0 as usize as u64);
			t11 = ib20786128e90e4c4(l, lid0, t9, t17, x6);
		}
		let t18 = !t11;
		t10 = bsl_r(t9, t18, t10);
	}
	let t19 = live & !t10;
	let mut t20: R<2> = t10;
	if any(&t19) {
		let t21: R<2>;
		let t22 = bits(&t19);
		if t22.count_ones() <= 2 {
			let t23 = words2(x6);
			let mut t24 = [0u32; 8];
			let mut t25 = t22;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i283980a6afa5ba60(l, lid0, splat(u32::MAX), x0, t23[j]);
				t24[j] = if t26 { u32::MAX } else { 0 };
			}
			t21 = regs2(t24);
		} else {
			t21 = i967fdf03d8304e3e(l, lid0, t19, x0, x6);
		}
		t20 = bsl_r(t19, t21, t20);
	}
	let t27 = live & !t20;
	let mut t28: R<2> = t20;
	if any(&t27) {
		let t29: R<2>;
		let t30 = bits(&t27);
		if t30.count_ones() <= 2 {
			let t31 = words2(x3);
			let mut t32 = [0u32; 8];
			let mut t33 = t30;
			while t33 != 0 {
				let j = t33.trailing_zeros() as usize;
				t33 &= t33 - 1;
				let t34 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x2, t31[j], 0u32);
				t32[j] = t34;
			}
			t29 = regs2(t32);
		} else {
			let t35 = splat64(x2 as usize as u64);
			t29 = i3440cf059c1b5924(l, lid0, t27, t35, x3, t1);
		}
		let t36 = ix_on(t27, t29);
		let t37 = ld_u32(x2 as *const u8, t36, 1);
		let t38: R<2>;
		let t39 = bits(&t27);
		if t39.count_ones() <= 2 {
			let t40 = words2(t37);
			let mut t41 = [0u32; 8];
			let mut t42 = t39;
			while t42 != 0 {
				let j = t42.trailing_zeros() as usize;
				t42 &= t42 - 1;
				let t43 = i983199f8459acd4d(l, lid0, splat(u32::MAX), x0, t40[j]);
				t41[j] = if t43 { u32::MAX } else { 0 };
			}
			t38 = regs2(t41);
		} else {
			t38 = ied814df0b1f3f900(l, lid0, t27, x0, t37);
		}
		t28 = bsl_r(t27, t38, t28);
	}
	let t44 = live & t28;
	{
		res = bsl_r(t44, t7, res);
		live = live & !t44;
	}
	if any(&live) {
		let t45: R<2>;
		let t46 = bits(&live);
		if t46.count_ones() <= 2 {
			let t47 = words2(x5);
			let mut t48 = [0u32; 8];
			let mut t49 = t46;
			while t49 != 0 {
				let j = t49.trailing_zeros() as usize;
				t49 &= t49 - 1;
				let t50 = i4e5e03d51a50f3d7(l, lid0, splat(u32::MAX), x1, t47[j], 7u32);
				t48[j] = t50;
			}
			t45 = regs2(t48);
		} else {
			let t51 = splat64(x1 as usize as u64);
			t45 = iac98e9ce7091c25a(l, lid0, live, t51, x5, 7u32);
		}
		res = bsl_r(live, t45, res);
		live = live & !live;
	}
	res
}

/// `gone_one`.
pub(super) unsafe fn ifbf7c7d56ed73c2c(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: u32, x2: u32, x3: *const u8, x4: u32, x5: u32, x6: *const u8, x7: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0: R<2>;
	if ((x5) != (0u32)) {
		t0 = i0566ee45851f1e2e(l, lid0, live, arg0, x1, x2, x3, x4, x5.wrapping_sub(1u32), x6, x7);
	} else {
		t0 = i76ba62ef6f89f1f9(l, lid0, live, arg0, x1, x2, x3, x4, x6, x7);
	}
	res = t0;
	return res;
}

/// `sk_page_remove`.
pub(super) unsafe fn ifbf9035fa4b2c381(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<4>, mut x2: u64) {
	let t0 = splat64(x2);
	let mut x2_w: R<4> = t0;
	let mut x3 = Z2;
	let mut x4 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	x3 = i68763132ef77cfc5(l, lid0, live, x0, x1);
	let t1 = splat(4294967295u32);
	let t2 = ceq_r(x3, t1);
	let t3 = live & t2;
	{
		live = live & !t3;
	}
	if any(&live) {
		let t4 = ix_on(live, x3);
		let t5 = x0.wrapping_add(2384usize) as *const u32;
		let mut t6 = Z2;
		let t7 = words2(t4);
		t6 = ldj_u32(|j| t5.add(t7[j] as usize) as *const u8);
		x4 = cat_w(lo(t6), Z2);
		let t8 = lt64(x2_w, x4);
		let mut t9 = Z4;
		let t10 = live & t8;
		let t11 = live & !t8;
		{
			t9 = bsl_w(t10, x2_w, t9);
		}
		{
			t9 = bsl_w(t11, x4, t9);
		}
		x2_w = t9;
		let t12 = eq64(x2_w, splat64(0u64));
		let t13 = live & t12;
		{
			live = live & !t13;
		}
		if any(&live) {
			let t14 = splat64(2u64) * x4;
			let t15 = t14 * x2_w;
			let t16 = x2_w * x2_w;
			let t17 = t15 - t16;
			let t18 = splat64((x0.wrapping_add(40usize) as *const u64).read_unaligned()) - t17;
			let t19 = words4(t18);
			let t20 = bits(&live);
			if t20 != 0 { let j = 31 - t20.leading_zeros() as usize; (x0.wrapping_add(40usize) as *mut u64).write_unaligned((t19[8 + j] as u64) << 32 | t19[j] as u64); }
			let t21 = ix_on(live, x3);
			let t22 = x0.wrapping_add(2384usize) as *const u32;
			let mut t23 = Z2;
			let t24 = words2(t21);
			t23 = ldj_u32(|j| t22.add(t24[j] as usize) as *const u8);
			let t25: R<2> = lo(x2_w);
			let t26 = t23 - t25;
			let t27 = words2(x3);
			stj_u32(live, t26, |j| (x0.wrapping_add(2384usize) as *mut u32).add(t27[j] as usize) as *mut u8);
			let t28 = ix_on(live, x3);
			let t29 = x0.wrapping_add(2384usize) as *const u32;
			let mut t30 = Z2;
			let t31 = words2(t28);
			t30 = ldj_u32(|j| t29.add(t31[j] as usize) as *const u8);
			let t32 = Z2;
			let t33 = ceq_r(t30, t32);
			let t34 = live & t33;
			{
				let t35 = (x0.wrapping_add(32usize) as *const u64).read_unaligned();
				if any(&t34) { (x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_sub(1u64)); }
			}
		}
	}
}

/// `probe_cmp`.
pub(super) unsafe fn ifc126db09d5a6d0f(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let [mut x5, mut x6] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2 = clt_r(t1, x3);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3: R<2>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = words4(x0);
			let mut t6 = [0u32; 8];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, x4);
				t6[j] = t8;
			}
			t3 = regs2(t6);
		} else {
			let t9 = splat(x4);
			t3 = icf0024cbfeca44f8(l, lid0, t0, x0, t9);
		}
		x5 = i28cd41d04e698da9(l, lid0, t0, x1b, x1i, x2, t3);
		let t10: R<4>;
		let t11 = bits(&t0);
		if t11.count_ones() <= 2 {
			let t12 = words4(x0);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x4);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[8 + j] = (t16 >> 32) as u32;
			}
			t10 = regs4(t13);
		} else {
			t10 = i67f0783701390ef3(l, lid0, t0, x0, x4);
		}
		x6 = t10;
		let t17 = ne64(x5, x6);
		let t18 = t0 & t17;
		{
			let t19 = lt64s(x5, x6);
			let mut t20 = Z2;
			let t21 = t18 & t19;
			let t22 = t18 & !t19;
			{
				let t23 = splat((-1i32) as u32);
				t20 = bsl_r(t21, t23, t20);
			}
			{
				let t24 = splat(1i32 as u32);
				t20 = bsl_r(t22, t24, t20);
			}
			res = bsl_r(t18, t20, res);
			live = live & !t18;
		}
		let t25 = t0 & live;
		let t26 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t27 = splat(0i32 as u32);
		res = bsl_r(live, t27, res);
		live = live & !live;
	}
	res
}

/// `probe_cmp`.
pub(super) unsafe fn ifc3ddf8ff6cedc77(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let [mut x5, mut x6] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2 = clt_r(t1, x3);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3: R<2>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = words4(x0);
			let mut t6 = [0u32; 8];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, x4);
				t6[j] = t8;
			}
			t3 = regs2(t6);
		} else {
			let t9 = splat(x4);
			t3 = icf0024cbfeca44f8(l, lid0, t0, x0, t9);
		}
		x5 = ie90e66d41d6f32eb(l, lid0, t0, x1b, x1i, x2, t3);
		let t10: R<4>;
		let t11 = bits(&t0);
		if t11.count_ones() <= 2 {
			let t12 = words4(x0);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x4);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[8 + j] = (t16 >> 32) as u32;
			}
			t10 = regs4(t13);
		} else {
			t10 = i67f0783701390ef3(l, lid0, t0, x0, x4);
		}
		x6 = t10;
		let t17 = ne64(x5, x6);
		let t18 = t0 & t17;
		{
			let t19 = lt64s(x5, x6);
			let mut t20 = Z2;
			let t21 = t18 & t19;
			let t22 = t18 & !t19;
			{
				let t23 = splat((-1i32) as u32);
				t20 = bsl_r(t21, t23, t20);
			}
			{
				let t24 = splat(1i32 as u32);
				t20 = bsl_r(t22, t24, t20);
			}
			res = bsl_r(t18, t20, res);
			live = live & !t18;
		}
		let t25 = t0 & live;
		let t26 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t27 = splat(0i32 as u32);
		res = bsl_r(live, t27, res);
		live = live & !live;
	}
	res
}

/// `state_owner`.
pub(super) unsafe fn ifc56bd0ba8570b03(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4_44: u32 = 0;
	let mut x4_48: u32 = 0;
	let mut x4_52: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = x1;
	't0: loop {
		if !(x3 != 4294967295u32) { break; }
		let t1 = i73e42819266dde6d(l, lid0, live, x0, x3);
		x4_44 = (t1.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
		x4_48 = (t1.as_ptr().wrapping_add(48) as *const u32).read_unaligned();
		x4_52 = (t1.as_ptr().wrapping_add(52) as *const u32).read_unaligned();
		if ((x2) >= (x4_44)) {
			let t2: u32;
			if ((x2) < (x4_48)) {
				t2 = x3;
			} else {
				t2 = 4294967295u32;
			}
			res = t2;
			return res;
		}
		x3 = x4_52;
	}
	res = 4294967295u32;
	return res;
}

/// `wave_gate_lowest_items_inner`.
pub(super) unsafe fn ifc6c0e9afde5720b(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = iae8bbbbdcee838e6(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = iae8bbbbdcee838e6(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `atoms_of`.
pub(super) unsafe fn ifcad5b58eb78c146(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> [u8; 16] {
	let mut x1_0: *const u8 = core::ptr::null();
	let mut x1_8: u32 = 0;
	let mut x1_12: u32 = 0;
	let mut live = k;
	let mut res: [u8; 16] = [0u8; 16];
	if !any(&live) { return res; }
	x1_0 = 0usize as *const u8;
	x1_8 = 0u32;
	x1_12 = 0u32;
	x1_0 = x0;
	x1_8 = (x0.wrapping_add(40usize) as *const u32).read_unaligned();
	let mut t0 = [0u8; 16];
	(t0.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x1_0);
	(t0.as_mut_ptr().add(8) as *mut u32).write_unaligned(x1_8);
	(t0.as_mut_ptr().add(12) as *mut u32).write_unaligned(x1_12);
	res = (t0.as_ptr() as *const [u8; 16]).read_unaligned();
	return res;
}

/// `wv_wclaim`.
#[inline(never)]
pub(super) unsafe fn ifcd4124c79be81c9(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: R<2>, x9: u32, x10: u32, x11: &mut [R<2>; 6]) -> R<2> {
	let [mut x12, mut x13] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x6 as usize as u64);
	let t1 = splat(3u32);
	let t2 = i3440cf059c1b5924(l, lid0, live, t0, x8, t1);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x6 as *const u8, t3, 1);
	let t5: R<2> = R(core::array::from_fn(|r| vshlq_u32(t4[r], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))));
	let t6 = splat(6u32);
	let t7 = cne_r(t5, t6);
	let t8 = live & !t7;
	let mut t9: R<2> = t7;
	if any(&t8) {
		let t10 = i5ae07e9178535bf4(l, lid0, t8, x1, x4, x6, x8, x9, x10, &mut (*x11));
		let t11 = !t10;
		t9 = bsl_r(t8, t11, t9);
	}
	let t12 = live & t9;
	{
		let t13 = splat(4294967295u32);
		res = bsl_r(t12, t13, res);
		live = live & !t12;
	}
	if any(&live) {
		let t14: R<2>;
		let t15 = bits(&live);
		if t15.count_ones() <= 2 {
			let t16 = words2(x8);
			let mut t17 = [0u32; 8];
			let mut t18 = t15;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x6, t16[j], 0u32);
				t17[j] = t19;
			}
			t14 = regs2(t17);
		} else {
			let t20 = splat64(x6 as usize as u64);
			let t21 = Z2;
			t14 = i3440cf059c1b5924(l, lid0, live, t20, x8, t21);
		}
		let t22 = ix_on(live, t14);
		let t23 = ld_u32(x6 as *const u8, t22, 1);
		let t24: R<2>;
		let t25 = bits(&live);
		if t25.count_ones() <= 2 {
			let t26 = words2(t23);
			let mut t27 = [0u32; 8];
			let mut t28 = t25;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = i8b4ab68150035ed2(l, lid0, splat(u32::MAX), x1, t26[j], x9);
				t27[j] = t29;
			}
			t24 = regs2(t27);
		} else {
			let t30 = splat64(x1 as usize as u64);
			let t31 = splat(x9);
			t24 = iff65a2ae1240dfca(l, lid0, live, t30, t23, t31);
		}
		x12 = t24;
		x13 = i7fe85baba45ef451(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x12, (*x11)[1], (*x11)[4], x9, x10);
		let t32 = splat(4294967295u32);
		let t33 = cne_r(x13, t32);
		let t34 = live & t33;
		let mut t35: R<2> = t33;
		if any(&t34) {
			let t36: R<2>;
			let t37 = bits(&t34);
			if t37.count_ones() <= 2 {
				let t38 = words2(x13);
				let mut t39 = [0u32; 8];
				let mut t40 = t37;
				while t40 != 0 {
					let j = t40.trailing_zeros() as usize;
					t40 &= t40 - 1;
					let t41 = i8822c234cfc1ffca(l, lid0, splat(u32::MAX), x7, t38[j], 0u32);
					t39[j] = t41;
				}
				t36 = regs2(t39);
			} else {
				t36 = i31d303d93b7d97e8(l, lid0, t34, x7, x13, 0u32);
			}
			let t42 = ix_on(t34, t36);
			let t43 = ld_u32(x7 as *const u8, t42, 1);
			let t44 = splat(1u32);
			let t45 = x8 + t44;
			let t46 = ceq_r(t43, t45);
			t35 = bsl_r(t34, t46, t35);
		}
		let mut t47 = Z2;
		let t48 = live & t35;
		let t49 = live & !t35;
		{
			t47 = bsl_r(t48, x13, t47);
		}
		{
			t47 = bsl_r(t49, t32, t47);
		}
		res = bsl_r(live, t47, res);
		live = live & !live;
	}
	res
}

/// `ch_part_counted`.
pub(super) unsafe fn ifcec8203f9b66e13(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> bool {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = ia3d5b505a668f2cf(l, lid0, live, x0, x1);
	x2 = ((x0.wrapping_add((t0.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() & 234881024u32).wrapping_shr(25u32 as u32);
	x3 = (x0.wrapping_add((x1.wrapping_add(20u32) as u64) as usize) as *const u32).read_unaligned();
	let mut t1: bool = x3 == 3u32;
	if !t1 {
		t1 = x3 == 5u32;
	}
	let mut t2: bool = t1;
	if !t2 {
		t2 = x2 == 3u32;
	}
	let mut t3: bool = t2;
	if !t3 {
		t3 = x2 == 4u32;
	}
	res = t3;
	return res;
}

/// `rec_b`.
#[inline]
pub(super) unsafe fn ifd164391b4825da7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
    let a0: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(92usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = a0.wrapping_add(2u32.wrapping_mul(x1).wrapping_add(x2).wrapping_mul(a1).wrapping_add(x3).wrapping_mul(64u32));
	return res;
}

/// `po_rows`.
pub(super) unsafe fn ifd16b0a137973559(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: u32) -> R<4> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
	let [mut x3, mut x4, mut x5] = [Z2; 3];
	let mut live = k;
	let mut res = Z4;
	let t0 = splat(x2);
	let t1 = i4579016d8ac9ffbf(l, lid0, live, x0, x1b, x1i, t0, &mut x3, &mut x4);
	let t2 = splat(4294967295u32);
	let t3 = ceq_r(t1, t2);
	let t4 = live & t3;
	{
		let t5 = splat64(0u64);
		res = bsl_w(t4, t5, res);
		live = live & !t4;
	}
	if any(&live) {
		let t6 = cne_r(x4, t2);
		let mut t7 = Z2;
		let t8 = live & t6;
		let t9 = live & !t6;
		{
			t7 = bsl_r(t8, x4, t7);
		}
		{
			t7 = bsl_r(t9, x3, t7);
		}
		x5 = t7;
		let t10 = ceq_r(x5, t2);
		let mut t11 = Z4;
		let t12 = live & t10;
		let t13 = live & !t10;
		{
			let t14 = splat64(0u64);
			t11 = bsl_w(t12, t14, t11);
		}
		if any(&t13) {
			let t15: R<4>;
			let t16 = bits(&t13);
			if t16.count_ones() <= 2 {
				let t17 = words2(x5);
				let mut t18 = [0u32; 16];
				let mut t19 = t16;
				while t19 != 0 {
					let j = t19.trailing_zeros() as usize;
					t19 &= t19 - 1;
					let t20 = ic710de0741d355c7(l, lid0, splat(u32::MAX), a0, t17[j], 0u64, 0u32);
					t18[j] = vgetq_lane_u32::<0>(t20[0]);
					t18[8 + j] = vgetq_lane_u32::<0>(t20[2]);
				}
				t15 = regs4(t18);
			} else {
				let t21 = splat64(0u64);
				let t22 = Z2;
				t15 = ib2d5cb9a8be0cedc(l, lid0, t13, a0, x5, t21, t22);
			}
			t11 = bsl_w(t13, t15, t11);
		}
		res = bsl_w(live, t11, res);
		live = live & !live;
	}
	res
}

/// `state_live`.
pub(super) unsafe fn ifd16ebe0544f57d1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	x3 = i38679ee84258c964(l, lid0, live, x0, x1, x2);
	let t0 = splat(4294967295u32);
	let t1 = cne_r(x3, t0);
	let t2 = live & t1;
	let mut t3: R<2> = t1;
	if any(&t2) {
		let t4 = ief9a5e5d927dcf60(l, lid0, t2, x0, x3);
		let t5 = i8f21f7a4087aa8cf(l, lid0, t2, x0, x1, x3, t4.as_ptr() as *const u8, 0u32, x2);
		t3 = bsl_r(t2, t5, t3);
	}
	res = t3;
	return res;
}

/// `consolidate_sort_items_n`.
pub(super) unsafe fn ifd2e654668e58685(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = idd32b09375fe1f49(l, lid0, live, arg0, x1, x2, 1i32 != 0);
	let t1 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i8011cc25480912c7(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = ib0eeb4d2eb0ebbbe(l, lid0, live, t0.as_ptr(), t2.as_ptr(), x5);
	let t3 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = i414dac7ff152dbf2(l, lid0, live, (t0.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned(), t3, (x2.wrapping_add(8usize) as *const u32).read_unaligned(), x8.wrapping_add(432usize));
	res = x9;
	return res;
}

/// `merge_xpasses_items_inner`.
pub(super) unsafe fn ifd48a9b0181774af(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i4099ef71abfaffa2(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i4099ef71abfaffa2(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `ranged_get`.
pub(super) unsafe fn ifd4caa56b51b686f(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> i64 {
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: *const u8 = core::ptr::null();
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: i64 = 0;
	let mut x8: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	let t0 = ie0ed307f4b175115(l, lid0, live, x0, 8u32, 4u32);
	x3 = x0.wrapping_add((t0 as u64) as usize).wrapping_add((x2.wrapping_mul(24u32) as u64) as usize);
	let t1 = ie0ed307f4b175115(l, lid0, live, x3, 16u32, 8u32);
	x4 = x3.wrapping_add((t1 as u64) as usize);
	x5 = x1.wrapping_shr(12u32 as u32);
	x6 = x1 & 4095u32;
	if (((x3.wrapping_add(8usize) as *const u32).read_unaligned()) == (1u32)) {
		res = i858d8ff0e83197a8(l, lid0, live, x4.wrapping_add((x5.wrapping_mul(64u32) as u64) as usize), x6);
		return res;
	}
	x7 = i858d8ff0e83197a8(l, lid0, live, x4.wrapping_add((2u32.wrapping_mul(x5).wrapping_mul(64u32) as u64) as usize), x6);
	let t2: *const u8 = x4.wrapping_add((2u32.wrapping_mul(x5).wrapping_add(1u32).wrapping_mul(64u32) as u64) as usize);
	x8 = i858d8ff0e83197a8(l, lid0, live, t2, x6);
	res = ((x7 as u64).wrapping_shl(((x3.wrapping_add(4usize) as *const u32).read_unaligned() as u64) as u32) | (x8 as u64)) as i64;
	return res;
}

/// `runs_diff`.
pub(super) unsafe fn ifdb3816370b19eb4(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = x0 + splat64(600u64);
	let t1 = lda_u64(t0, live);
	let t2 = splat(4u32);
	let t3 = t2 * x1;
	let t4: R<2> = lo(t3);
	let t5 = t1 + cat_w(t4, Z2);
	let t6 = x0 + t5;
	sta_u32(t6, live, x2);
	if532d5805b2f1cbc(l, lid0, live, x0, x1, x2);
}

/// `state_end`.
pub(super) unsafe fn ifdbc22b1ff5e4746(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if ((x1) == (4294967295u32)) {
		t0 = 0u32;
	} else {
		let t1 = i73e42819266dde6d(l, lid0, live, x0, x1);
		t0 = (t1.as_ptr().wrapping_add(48usize) as *const u32).read_unaligned();
	}
	res = t0;
	return res;
}

/// `hp_swap`.
#[inline]
pub(super) unsafe fn ifdceafa231460336(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32, x3: u32) {
	let mut x4: i64 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x4 = (x0.wrapping_add(((x1 as *const u32).read_unaligned().wrapping_add(8u32.wrapping_mul(x2)) as u64) as usize) as *const i64).read_unaligned();
	(x0.wrapping_add(((x1 as *const u32).read_unaligned().wrapping_add(8u32.wrapping_mul(x2)) as u64) as usize) as *mut i64).write_unaligned((x0.wrapping_add(((x1 as *const u32).read_unaligned().wrapping_add(8u32.wrapping_mul(x3)) as u64) as usize) as *const i64).read_unaligned());
	(x0.wrapping_add(((x1 as *const u32).read_unaligned().wrapping_add(8u32.wrapping_mul(x3)) as u64) as usize) as *mut i64).write_unaligned(x4);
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

/// `extra_col`.
pub(super) unsafe fn ife423366230c8253(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, mut x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = 0u32;
	't0: loop {
		if !(x2 < (x0.wrapping_add(24usize) as *const u32).read_unaligned()) { break; }
		let t1 = ic8b6703c8ebe9a0a(l, lid0, live, x0, x2);
		let mut t2: bool = t1 == 32u32;
		if t2 {
			let t3 = x1;
			x1 = x1.wrapping_sub(1u32);
			t2 = t3 == 0u32;
		}
		if t2 {
			res = (x0.wrapping_add((64u32.wrapping_add(x2.wrapping_mul(16u32)).wrapping_add(8u32) as u64) as usize) as *const u8).read_unaligned() as u32;
			return res;
		}
		let t4 = x2;
		x2 = x2.wrapping_add(1u32);
	}
	res = x1;
	return res;
}

/// `k0_agg`.
pub(super) unsafe fn ife46589ee2e49917(l: &Launch, lid0: u32, k: R<2>, x0: &mut [R<4>; 36], x1b: *const u8, x1i: u32, x2: R<2>, x3: R<2>, x4: R<2>, x5: &mut R<2>) -> R<2> {
	let mut x6: *const u8 = core::ptr::null();
	let [mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x20] = [Z2; 14];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x7 = i860bfbfeb8515542(l, lid0, live, &mut (*x0), x4, 34u32);
	x8 = i860bfbfeb8515542(l, lid0, live, &mut (*x0), x4, 36u32);
	let t0 = splat(4294967295u32);
	let t1 = cne_r(x8, t0);
	let t2 = live & t1;
	let mut t3: R<2> = t1;
	if any(&t2) {
		let t4 = i99a4191c8c8b927e(l, lid0, t2, &mut (*x0), x8);
		let t5 = splat(35u32);
		let t6 = ceq_r(t4, t5);
		t3 = bsl_r(t2, t6, t3);
	}
	x9 = t3;
	let mut t7 = Z2;
	let t8 = live & x9;
	let t9 = live & !x9;
	{
		t7 = bsl_r(t8, x8, t7);
	}
	{
		t7 = bsl_r(t9, x7, t7);
	}
	x10 = t7;
	let mut t10 = Z2;
	let t11 = live & x9;
	let t12 = live & !x9;
	{
		t10 = bsl_r(t11, x7, t10);
	}
	{
		t10 = bsl_r(t12, x8, t10);
	}
	x11 = t10;
	let t13 = ceq_r(x11, t0);
	let t14 = live & t13;
	if any(&t14) {
		let mut t15 = t14;
		loop {
			(*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0] = bsl_r(t15, x4, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
			let t16 = splat(12u32);
			res = bsl_r(t15, t16, res);
			live = live & !t15;
			t15 = t15 & live;
			if any(&t15) {
				let t17 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				t15 = t15 & t17;
			}
			if !any(&t15) { break; }
		}
	}
	if any(&live) {
		let t18 = i860bfbfeb8515542(l, lid0, live, &mut (*x0), x10, 41u32);
		let t19 = cne_r(t18, t0);
		let t20 = live & !t19;
		let mut t21: R<2> = t19;
		if any(&t20) {
			let t22 = i860bfbfeb8515542(l, lid0, t20, &mut (*x0), x10, 42u32);
			let t23 = cne_r(t22, t0);
			t21 = bsl_r(t20, t23, t21);
		}
		let t24 = live & t21;
		if any(&t24) {
			let mut t25 = t24;
			loop {
				(*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0] = bsl_r(t25, x10, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
				let t26 = splat(21u32);
				res = bsl_r(t25, t26, res);
				live = live & !t25;
				t25 = t25 & live;
				if any(&t25) {
					let t27 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					t25 = t25 & t27;
				}
				if !any(&t25) { break; }
			}
		}
		if any(&live) {
			x12 = i860bfbfeb8515542(l, lid0, live, &mut (*x0), x10, 35u32);
			let t28 = sx64(x3);
			let t29 = ceq_r(x12, t0);
			let mut t30 = Z4;
			let t31 = live & t29;
			let t32 = live & !t29;
			{
				t30 = bsl_w(t31, (*x0)[32], t30);
			}
			if any(&t32) {
				let t33 = ide7203f96e6b3b64(l, lid0, t32, &mut (*x0), x12);
				t30 = bsl_w(t32, t33, t30);
			}
			let t34 = cat_w(lo(x2), Z2);
			let t35 = splat64(((-1i32) as i64) as u64);
			i291dc1c62342b9aa(l, lid0, live, x1b, x1i, 1u32, (*x0)[22], t34, t28, t35, (*x0)[31], t30);
			x13 = i860bfbfeb8515542(l, lid0, live, &mut (*x0), x10, 11u32);
			let t36 = cne_r(x13, t0);
			let t37 = live & t36;
			if any(&t37) {
				let t38 = sx64(x3);
				let t39 = cat_w(lo(x2), Z2);
				let t40 = splat64(((-1i32) as i64) as u64);
				let t41 = splat64(0i64 as u64);
				let t42 = cat_w(lo(x13), Z2);
				i291dc1c62342b9aa(l, lid0, t37, x1b, x1i, 2u32, (*x0)[22], t39, t38, t40, t41, t42);
				let mut t43 = t37;
				loop {
					x14 = i31473e0e80c748a9(l, lid0, t43, &mut (*x0), x1b, x1i, x13, &mut (*x5));
					let t44 = cne_r(x14, t0);
					let t45 = t43 & t44;
					{
						res = bsl_r(t45, x14, res);
						live = live & !t45;
					}
					t43 = t43 & live;
					if any(&t43) {
						let t46 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t43 = t43 & t46;
					}
					if !any(&t43) { break; }
				}
			}
			if any(&live) {
				let t47 = sx64(x3);
				let t48 = cat_w(lo(x2), Z2);
				let t49 = splat64(((-1i32) as i64) as u64);
				let t50 = splat64(((-1i32) as i64) as u64);
				let t51 = cat_w(lo(x11), Z2);
				i291dc1c62342b9aa(l, lid0, live, x1b, x1i, 2u32, (*x0)[22], t48, t47, t49, t50, t51);
				let mut t52 = live;
				loop {
					x15 = i31473e0e80c748a9(l, lid0, t52, &mut (*x0), x1b, x1i, x11, &mut (*x5));
					let t53 = cne_r(x15, t0);
					let t54 = t52 & t53;
					{
						res = bsl_r(t54, x15, res);
						live = live & !t54;
					}
					t52 = t52 & live;
					if any(&t52) {
						let t55 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						t52 = t52 & t55;
					}
					if !any(&t52) { break; }
				}
				if any(&live) {
					x16 = i860bfbfeb8515542(l, lid0, live, &mut (*x0), x10, 27u32);
					let t56 = ceq_r(x16, t0);
					let t57 = live & t56;
					if any(&t57) {
						let mut t58 = t57;
						loop {
							(*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0] = bsl_r(t58, x10, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
							let t59 = splat(22u32);
							res = bsl_r(t58, t59, res);
							live = live & !t58;
							t58 = t58 & live;
							if any(&t58) {
								let t60 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
								t58 = t58 & t60;
							}
							if !any(&t58) { break; }
						}
					}
					if any(&live) {
						let t61 = i99a4191c8c8b927e(l, lid0, live, &mut (*x0), x16);
						let t62 = splat(23u32);
						let t63 = cne_r(t61, t62);
						let t64 = live & t63;
						if any(&t64) {
							let mut t65 = t64;
							loop {
								(*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0] = bsl_r(t65, x16, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
								let t66 = splat(8u32);
								res = bsl_r(t65, t66, res);
								live = live & !t65;
								t65 = t65 & live;
								if any(&t65) {
									let t67 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
									t65 = t65 & t67;
								}
								if !any(&t65) { break; }
							}
						}
						if any(&live) {
							x17 = splat(0i32 as u32);
							x18 = id7b78e7d020d5b1a(l, lid0, live, &mut (*x0), x16);
							let mut t68 = live;
							loop {
								let t69 = cne_r(x18, t0);
								t68 = t68 & t69;
								if !any(&t68) { break; }
								let mut t70 = Z2;
								let t71 = i316d2a12fcf9c57d(l, lid0, t68, &mut (*x0), x18);
								let t72 = !t71;
								let t73 = t68 & t72;
								if any(&t73) {
									t70 = t70 | t73;
								}
								let t74: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t68[r], live[r]), t70[r])));
								if any(&t74) {
									let mut t75 = t74;
									loop {
										x20 = i75803de1237530d7(l, lid0, t75, &mut (*x0), x1b, x1i, x2, x3, x17, x18, &mut x19, &mut (*x5));
										let t76 = cne_r(x20, t0);
										let t77 = t75 & t76;
										{
											res = bsl_r(t77, x20, res);
											live = live & !t77;
										}
										t75 = t75 & live;
										if any(&t75) {
											let t78 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
											t75 = t75 & t78;
										}
										if !any(&t75) { break; }
									}
									let t79: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t74[r], live[r]), t70[r])));
									if any(&t79) {
										let t80 = cne_r(x19, t0);
										let t81 = t79 & t80;
										if any(&t81) {
											let mut t82 = t81;
											loop {
												(*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0] = bsl_r(t82, x18, (*(core::ptr::addr_of_mut!(*x5) as *mut [R<2>; 1]))[0]);
												let t83 = splat(19u32);
												res = bsl_r(t82, t83, res);
												live = live & !t82;
												t82 = t82 & live;
												if any(&t82) {
													let t84 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
													t82 = t82 & t84;
												}
												if !any(&t82) { break; }
											}
										}
										let t85: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t79[r], live[r]), t70[r])));
										if any(&t85) {
											let t86 = x17;
											x17 = x17 - t85;
										}
									}
								}
								let t87 = t68 & live;
								let t88 = i9c7fe64791786153(l, lid0, t87, &mut (*x0), x16, x18);
								x18 = bsl_r(t87, t88, x18);
								t68 = t68 & live;
							}
							if any(&live) {
								res = bsl_r(live, t0, res);
								live = live & !live;
							}
						}
					}
				}
			}
		}
	}
	res
}

/// `atoms_place`.
pub(super) unsafe fn ife88ce0fc75013cc(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u64) {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x3 = ib161abb0e61ee47a(l, lid0, live, x0, 80u32, 8u32);
	x4 = i0770a6795668aa05(l, lid0, live, x0, 48u32);
	x5 = (x2 as u32) & x4;
	loop {
		if !(((x0 as *const *const u8).read_unaligned().wrapping_add((x3.wrapping_add(8u32.wrapping_mul(x5)) as u64) as usize) as *const u32).read_unaligned() != 0u32) { break; }
		x5 = x5.wrapping_add(1u32) & x4;
	}
	((x0 as *const *const u8).read_unaligned().wrapping_add((x3.wrapping_add(8u32.wrapping_mul(x5)).wrapping_add(4u32) as u64) as usize) as *mut u32).write_unaligned(x2.wrapping_shr(32u64 as u32) as u32);
	((x0 as *const *const u8).read_unaligned().wrapping_add((x3.wrapping_add(8u32.wrapping_mul(x5)) as u64) as usize) as *mut u32).write_unaligned(x1.wrapping_add(1u32));
}

/// `wv_known_mask`.
pub(super) unsafe fn ife986f66a3317ca9(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut x3: u32 = 0;
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	x2 = Z2;
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1: R<2>;
		let t2 = bits(&t0);
		if t2.count_ones() <= 2 {
			let t3 = words4(x0);
			let t4 = words2(x1);
			let mut t5 = [0u32; 8];
			let mut t6 = t2;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = i39bde8eeb991a296(l, lid0, splat(u32::MAX), ((t3[8 + j] as u64) << 32 | t3[j] as u64) as usize as *const u8, t4[j]);
				t5[j] = t7;
			}
			t1 = regs2(t5);
		} else {
			t1 = icbe997ebadc373c4(l, lid0, t0, x0, x1);
		}
		let t8 = splat(x3);
		let t9 = clt_r(t8, t1);
		t0 = t0 & t9;
		if !any(&t0) { break; }
		let t10: R<2>;
		let t11 = bits(&t0);
		if t11.count_ones() <= 2 {
			let t12 = words2(x1);
			let mut t13 = [0u32; 8];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i810d499c41928af9(l, lid0, splat(u32::MAX), t12[j], x3);
				t13[j] = t15;
			}
			t10 = regs2(t13);
		} else {
			let t16 = splat(x3);
			t10 = ia1359a0fdae0f49b(l, lid0, t0, x1, t16);
		}
		let t17: R<2>;
		let t18 = bits(&t0);
		if t18.count_ones() <= 2 {
			let t19 = words4(x0);
			let t20 = words2(t10);
			let mut t21 = [0u32; 8];
			let mut t22 = t18;
			while t22 != 0 {
				let j = t22.trailing_zeros() as usize;
				t22 &= t22 - 1;
				let t23 = ib45829c242896b34(l, lid0, splat(u32::MAX), ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, t20[j]);
				t21[j] = if t23 { u32::MAX } else { 0 };
			}
			t17 = regs2(t21);
		} else {
			t17 = i6fc59f1b4ef46230(l, lid0, t0, x0, t10);
		}
		let t24 = t0 & t17;
		{
			let t25 = splat(1u32.wrapping_shl(x3 as u32));
			let t26 = x2 | t25;
			x2 = bsl_r(t24, t26, x2);
		}
		let t27 = t0 & live;
		let t28 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	res = x2;
	return res;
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

/// `kill_place`.
pub(super) unsafe fn ifea1c13c539d0861(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32, x5: u32) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	x6 = x4.wrapping_mul(16u32);
	x7 = x5.checked_div(x6).unwrap_or(0).wrapping_mul(x6);
	x8 = x5.checked_div(x4).unwrap_or(0).wrapping_mul(x4);
	x9 = (x1.wrapping_add((x2.wrapping_add(4u32.wrapping_mul(x5)) as u64) as usize) as *const u32).read_unaligned();
	x10 = x7.wrapping_add(x5.wrapping_sub(x8));
	let t0: u32;
	if (((x3).wrapping_sub(x7)) < (x6)) {
		t0 = x3;
	} else {
		t0 = x7.wrapping_add(x6);
	}
	x11 = t0;
	x12 = x7;
	't1: loop {
		if !(x12 < x11) { break; }
		't2: {
			if ((x12) == (x8)) {
				break 't2;
			}
			x13 = x12;
			let t3: u32;
			if (((x11).wrapping_sub(x12)) < (x4)) {
				t3 = x11;
			} else {
				t3 = x12.wrapping_add(x4);
			}
			x14 = t3;
			loop {
				if !(x13 < x14) { break; }
				x15 = x13.wrapping_add(x14).checked_div(2u32).unwrap_or(0);
				let t4: u32 = (x1.wrapping_add((x2.wrapping_add(4u32.wrapping_mul(x15)) as u64) as usize) as *const u32).read_unaligned();
				let t5 = i7abf894af2b501d6(l, lid0, splat(u32::MAX), x0, t4, x9);
				if t5 {
					x13 = x15.wrapping_add(1u32);
				} else {
					x14 = x15;
				}
			}
			x10 = x10.wrapping_add(x13.wrapping_sub(x12));
		}
		x12 = x12.wrapping_add(x4);
	}
	res = x10;
	return res;
}

/// `k0_pass_stmts_items_inner`.
pub(super) unsafe fn ifebf145ba2577152(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i1950c1a1ef5ec05b(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i1950c1a1ef5ec05b(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `px_at`.
#[inline]
pub(super) unsafe fn ifecf60dd9925c101(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 328u32.wrapping_add(4u32.wrapping_mul(x0));
	return res;
}

/// `state_end`.
pub(super) unsafe fn ifee354f3b36d2602(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0: R<2>;
	if ((x1) == (4294967295u32)) {
		t0 = Z2;
	} else {
		let t1 = i4560adcb0cc2c4fa(l, lid0, live, x0, x1);
		let t2 = iota(0u32);
		let t3 = ix_on(live, t2);
		t0 = ld_u32((t1.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t3, 80);
	}
	res = t0;
	return res;
}

/// `intern_made_scan_inner`.
pub(super) unsafe fn iff1e37c5f91edd25(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x16 = [0u8; 24];
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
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
		let t11 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t12 = ifcad5b58eb78c146(l, lid0, live, t11);
		x13 = (x11.wrapping_add(320usize) as *const u32).read_unaligned();
		x14 = (x11.wrapping_add(324usize) as *const u32).read_unaligned();
		't13: loop {
			if !(x14 < x13) { break; }
			't14: {
				x15 = 384u32.wrapping_add(16u32.wrapping_mul(x14));
				let mut t15: bool = (x11.wrapping_add((x15 as u64) as usize) as *const u64).read_unaligned() != 18446744073709551615u64;
				if !t15 {
					let t16 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
					let t17 = i5fbbf1cb85558746(l, lid0, live, x11, t16, x14, x16.as_mut_ptr() as *const u8);
					t15 = !t17;
				}
				if t15 {
					break 't14;
				}
				let t18 = i1614eca7a3f59555(l, lid0, live, t12.as_ptr(), x16.as_mut_ptr() as *const u8);
				let t19 = words2(t18);
				let t20 = bits(&live);
				if t20 != 0 { let j = 31 - t20.leading_zeros() as usize; (x11.wrapping_add((x15 as u64) as usize) as *mut u64).write_unaligned((t19[j] as usize).wrapping_mul(1) as u64); }
			}
			let t21 = x14;
			x14 = x14.wrapping_add(1u32);
		}
		(x11.wrapping_add(324usize) as *mut u32).write_unaligned(x13);
	}
}

/// `fx_runs`.
pub(super) unsafe fn iff24b5ab0e9fa887(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: *const u8, x2: R<2>) -> R<4> {
    let a0: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a1: u32 = (x1.wrapping_add(32usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(a1);
	let t1 = t0 + x2;
	let t2 = ix_on(live, t1);
	let t3 = a0 as *const u32;
	let mut t4 = Z2;
	let t5 = words2(t2);
	t4 = ldj_u32(|j| t3.add(t5[j] as usize) as *const u8);
	res = i09ae6b003498f218(l, lid0, live, x0, t4);
	return res;
}

/// `delta_net_of`.
pub(super) unsafe fn iff4ebd37a1d09a7a(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: R<2>, x2: R<2>) -> R<2> {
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
		let t1 = ix_on(t0, x1i);
		let t2 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t1, 80);
		let t3 = splat(x4);
		let t4 = clt_r(t3, t2);
		t0 = t0 & t4;
		if !any(&t0) { break; }
		let t5 = splat(x4);
		let t6 = i86d79f21cbc1c474(l, lid0, t0, x1b, x1i, x2, t5);
		let t7: R<4>;
		let t8 = bits(&t0);
		if t8.count_ones() <= 2 {
			let t9 = words4(x3);
			let t10 = words4(t6);
			let mut t11 = [0u32; 16];
			let mut t12 = t8;
			while t12 != 0 {
				let j = t12.trailing_zeros() as usize;
				t12 &= t12 - 1;
				let t13 = i643aab572f1ef094(l, lid0, splat(u32::MAX), 0u64 as u64 as usize as *const u8, 0u32, (t9[8 + j] as u64) << 32 | t9[j] as u64, (t10[8 + j] as u64) << 32 | t10[j] as u64);
				let t14: u64 = t13;
				t11[j] = t14 as u32;
				t11[8 + j] = (t14 >> 32) as u32;
			}
			t7 = regs4(t11);
		} else {
			let t15 = splat64(0u64);
			t7 = icc0936314fd6ce59(l, lid0, t0, t15, 0u32, x3, t6);
		}
		x3 = bsl_w(t0, t7, x3);
		let t16 = t0 & live;
		let t17 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t18 = splat64(0u64);
	let t19 = splat64(24301u64);
	x3 = icc0936314fd6ce59(l, lid0, live, t18, 0u32, x3, t19);
	x5 = i72350347cc867eff(l, lid0, live, a0);
	x6 = (a0.wrapping_add(632usize) as *const u32).read_unaligned();
	let t20: R<2> = lo(x3);
	let t21 = splat(x6);
	x7 = t20 & t21;
	let mut t22 = live;
	loop {
		let t23 = splat(if true { u32::MAX } else { 0 });
		t22 = t22 & t23;
		if !any(&t22) { break; }
		let t24: R<2>;
		let t25 = bits(&t22);
		if t25.count_ones() <= 2 {
			let t26 = words2(x7);
			let mut t27 = [0u32; 8];
			let mut t28 = t25;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = icb00ca30815f117c(l, lid0, splat(u32::MAX), (x5 as *const u8).wrapping_add((t26[j] as usize).wrapping_mul(4)));
				t27[j] = t29;
			}
			t24 = regs2(t27);
		} else {
			let t30: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x7[r])));
			let t31: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x7[r])));
			let t32 = cat_w(t30, t31);
			let t33 = splat64(x5 as usize as u64) + t32;
			let t34 = cat_w(lo(t33), hi(t33));
			t24 = ib6e985dd9d3ad122(l, lid0, t22, t34);
		}
		x8 = t24;
		let t35 = Z2;
		let t36 = ceq_r(x8, t35);
		let t37 = t22 & t36;
		{
			let t38 = splat(0i32 as u32);
			res = bsl_r(t37, t38, res);
			live = live & !t37;
		}
		let t39 = t22 & live;
		if any(&t39) {
			x9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x10 = 0u32;
			let mut t40 = t39;
			loop {
				let t41 = ix_on(t40, x1i);
				let t42 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t41, 80);
				let t43 = splat(x10);
				let t44 = clt_r(t43, t42);
				let t45 = t44 & x9;
				t40 = t40 & t45;
				if !any(&t40) { break; }
				let t46 = splat(1u32);
				let t47 = x8 - t46;
				let t48: R<4>;
				let t49 = bits(&t40);
				if t49.count_ones() <= 2 {
					let t50 = words2(t47);
					let mut t51 = [0u32; 16];
					let mut t52 = t49;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), a0, t50[j], x10);
						let t54: u64 = t53 as u64;
						t51[j] = t54 as u32;
						t51[8 + j] = (t54 >> 32) as u32;
					}
					t48 = regs4(t51);
				} else {
					let t55 = splat64(a0 as usize as u64);
					let t56 = splat(x10);
					t48 = i1c5ec8f209decd30(l, lid0, t40, t55, t47, t56);
				}
				let t57 = splat(x10);
				let t58 = i86d79f21cbc1c474(l, lid0, t40, x1b, x1i, x2, t57);
				let t59 = eq64(t48, t58);
				x9 = bsl_r(t40, t59, x9);
				let t60 = t40 & live;
				let t61 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t62 = t39 & x9;
			if any(&t62) {
				let t63: R<2>;
				let t64 = bits(&t62);
				if t64.count_ones() <= 2 {
					let t65 = words2(x7);
					let mut t66 = [0u32; 8];
					let mut t67 = t64;
					while t67 != 0 {
						let j = t67.trailing_zeros() as usize;
						t67 &= t67 - 1;
						let t68 = i324276ec227befc0(l, lid0, splat(u32::MAX), a0, t65[j]);
						t66[j] = t68 as u32;
					}
					t63 = regs2(t66);
				} else {
					let t69 = splat64(a0 as usize as u64);
					t63 = i52b2d9e8950f5c65(l, lid0, t62, t69, x7);
				}
				res = bsl_r(t62, t63, res);
				live = live & !t62;
			}
		}
		let t70 = t22 & live;
		let t71 = splat(1u32);
		let t72 = x7 + t71;
		let t73 = splat(x6);
		x7 = t72 & t73;
		t22 = t22 & live;
	}
	res
}

/// `probe_outside`.
pub(super) unsafe fn iff53036a05841522(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2: R<2>) -> R<2> {
	let mut x3 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(184u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(4294967295u32);
	let t3 = ceq_r(t1, t2);
	let t4 = live & t3;
	{
		let t5 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t4, t5, res);
		live = live & !t4;
	}
	if any(&live) {
		let t6 = x0 + splat64(184u64);
		let t7 = lda_u32(t6, live);
		x3 = id32b86ce211559fa(l, lid0, live, x1b, x1i, x2, t7);
		let t8 = x0 + splat64(192u64);
		let t9 = lda_u64(t8, live);
		let t10 = lt64s(x3, t9);
		let t11 = x0 + splat64(200u64);
		let t12 = lda_u64(t11, live);
		let t13 = lt64s(t12, x3);
		let t14 = t10 | t13;
		res = bsl_r(live, t14, res);
		live = live & !live;
	}
	res
}

/// `probe_none`.
pub(super) unsafe fn iff5571600e310d7d(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> [u8; 208] {
	let mut x2 = [0u8; 208];
	let mut live = k;
	let mut res: [u8; 208] = [0u8; 208];
	if !any(&live) { return res; }
	((x2.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x0);
	((x2.as_mut_ptr() as *const u8).wrapping_add(140usize) as *mut u32).write_unaligned(x1);
	((x2.as_mut_ptr() as *const u8).wrapping_add(144usize) as *mut u32).write_unaligned(4294967295u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(148usize) as *mut u32).write_unaligned(x1);
	((x2.as_mut_ptr() as *const u8).wrapping_add(136usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(152usize) as *mut u32).write_unaligned(2u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(156usize) as *mut u32).write_unaligned(4294967295u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(160usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(164usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(168usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(172usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(176usize) as *mut u64).write_unaligned(0u64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(184usize) as *mut u32).write_unaligned(4294967295u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(192usize) as *mut i64).write_unaligned(0i64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(200usize) as *mut i64).write_unaligned(0i64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(0u64 as u64 as usize as *const u8);
	((x2.as_mut_ptr() as *const u8).wrapping_add(128usize) as *mut u32).write_unaligned(0u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(132usize) as *mut u32).write_unaligned(4294967295u32);
	((x2.as_mut_ptr() as *const u8).wrapping_add(96usize) as *mut i64).write_unaligned(0i64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(104usize) as *mut i64).write_unaligned(0i64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(112usize) as *mut u64).write_unaligned(0u64);
	((x2.as_mut_ptr() as *const u8).wrapping_add(120usize) as *mut u64).write_unaligned(0u64);
	res = ((x2.as_mut_ptr() as *const u8) as *const [u8; 208]).read_unaligned();
	return res;
}

/// `wv_step`.
pub(super) unsafe fn iff65a2ae1240dfca(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<2> {
	let mut x6: u32 = 0;
	let [mut x3, mut x4, mut x5] = [Z2; 3];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = ic4722b9aa74024dd(l, lid0, live, x0, x1);
	let t0 = splat(24u32);
	let t1 = x3 + t0;
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	x4 = lda_u32(t3, live);
	let t4 = splat(48u32);
	x5 = x3 + t4;
	x6 = 0u32;
	let mut t5 = live;
	loop {
		let t6 = bits(&t5);
		if t6.count_ones() <= 2 {
			let mut t7 = t6;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = words4(x0);
				let mut x0_j: *const u8 = ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8;
				let t9 = words2(x2);
				let mut x2_j: u32 = t9[j];
				let t10 = words2(x4);
				let mut x4_j: u32 = t10[j];
				let t11 = words2(x5);
				let mut x5_j: u32 = t11[j];
				let mut x6_j: u32 = x6;
				loop {
					let mut t12: bool = x6_j < x2_j;
					if t12 {
						t12 = x6_j < x4_j;
					}
					if !t12 { break; }
					x5_j = x5_j.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul((x0_j.wrapping_add((x5_j.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()))));
					let t13 = x6_j;
					x6_j = x6_j.wrapping_add(1u32);
				}
				let mut t14 = words2(x5);
				t14[j] = x5_j as u32;
				x5 = regs2(t14);
			}
			break;
		}
		let t15 = splat(x6);
		let t16 = clt_r(t15, x2);
		let t17 = splat(x6);
		let t18 = clt_r(t17, x4);
		let t19 = t16 & t18;
		t5 = t5 & t19;
		if !any(&t5) { break; }
		let t20 = splat(8u32);
		let t21 = x5 + t20;
		let t22: R<2> = lo(t21);
		let t23 = x0 + cat_w(t22, Z2);
		let t24 = lda_u32(t23, t5);
		let t25 = splat(4u32);
		let t26 = t25 * t24;
		let t27 = t20 + t26;
		let t28 = t25 * t27;
		let t29 = x5 + t28;
		x5 = bsl_r(t5, t29, x5);
		let t30 = t5 & live;
		let t31 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `merge_passes_items_inner`.
pub(super) unsafe fn iffba30d21bf8b187(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i767fbd2cdd00b70c(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i767fbd2cdd00b70c(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `chains_place_items_n`.
#[inline]
pub(super) unsafe fn iffd6eb248d0b419a(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = i96dd00cb5a01aa24(l, lid0, live, arg0, x2);
	return res;
}

/// `wave_source_write_inner`.
pub(super) unsafe fn iffd7f16c412772ad(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: *const u8 = core::ptr::null();
	let mut x12: *const u8 = core::ptr::null();
	let mut x14: u32 = 0;
	let mut x16: u32 = 0;
	let [mut x13, mut x15, mut x17, mut x19, mut x20, mut x21, mut x22, mut x23] = [Z2; 8];
	let mut x18 = Z4;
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
		x12 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t11 = splat64(x12 as usize as u64);
		let t12 = splat(3u32);
		let t13 = i3440cf059c1b5924(l, lid0, live, t11, t0, t12);
		let t14 = ix_on(live, t13);
		x13 = ld_u32(x12 as *const u8, t14, 1);
		x14 = (arg2 as *const u32).read_unaligned();
		let t15: R<2> = R(core::array::from_fn(|r| vshlq_u32(x13[r], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))));
		let t16 = splat(1u32);
		let t17 = cne_r(t15, t16);
		let t18 = live & t17;
		{
			live = live & !t18;
		}
		if any(&live) {
			let t19 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x15 = i810073abf27248ad(l, lid0, live, x11, t19, x12, x10, x14, 1u32, (arg2.wrapping_add(8usize) as *const u32).read_unaligned());
			let t20 = splat(4294967295u32);
			let t21 = ceq_r(x15, t20);
			let t22 = live & t21;
			{
				live = live & !t22;
			}
			if any(&live) {
				let t23 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t24 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t25 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(18u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t26 = ibd9704073a446717(l, lid0, live, arg1, t23, t24, 8u32, (arg2.wrapping_add(12usize) as *const u32).read_unaligned(), (arg2.wrapping_add(8usize) as *const u32).read_unaligned(), t25);
				x17 = i7e971682b1fe31dd(l, lid0, live, x11, x12, x10, x14);
				let mut t27 = Z4;
				let t28 = live & x17;
				let t29 = live & !x17;
				if any(&t28) {
					let t30: R<4>;
					let t31 = bits(&t28);
					if t31.count_ones() <= 2 {
						let mut t32 = [0u32; 16];
						let mut t33 = t31;
						while t33 != 0 {
							let j = t33.trailing_zeros() as usize;
							t33 &= t33 - 1;
							let t34 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t35: u64 = t34 as usize as u64;
							t32[j] = t35 as u32;
							t32[8 + j] = (t35 >> 32) as u32;
						}
						t30 = regs4(t32);
					} else {
						let t36 = if760e5411abc21d8(l, lid0, t28, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t30 = splat64(t36 as usize as u64);
					}
					t27 = bsl_w(t28, t30, t27);
				}
				if any(&t29) {
					let t37: R<4>;
					let t38 = bits(&t29);
					if t38.count_ones() <= 2 {
						let mut t39 = [0u32; 16];
						let mut t40 = t38;
						while t40 != 0 {
							let j = t40.trailing_zeros() as usize;
							t40 &= t40 - 1;
							let t41 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t42: u64 = t41 as usize as u64;
							t39[j] = t42 as u32;
							t39[8 + j] = (t42 >> 32) as u32;
						}
						t37 = regs4(t39);
					} else {
						let t43 = if760e5411abc21d8(l, lid0, t29, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t37 = splat64(t43 as usize as u64);
					}
					t27 = bsl_w(t29, t37, t27);
				}
				x18 = t27;
				let t44 = addrs_w(x18, live);
				let t45 = splat(268435455u32);
				x19 = x13 & t45;
				let t46 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t47 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t48 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t49 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				x20 = ief1a0b1efc52f44f(l, lid0, live, arg0, x11, t46, t47, t48, t49, t26.as_ptr(), x12, x10, x15, 1u32);
				let t50 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t51 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t52 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t53 = if760e5411abc21d8(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				x21 = i615307f8df8d68da(l, lid0, live, arg0, x11, t50, t51, t52, t53, t26.as_ptr(), x12, x10, x15, 1u32, x18, x19);
				x22 = x19 + x21;
				let mut t54 = live;
				loop {
					let t55 = x19 + x20;
					let t56 = clt_r(x22, t55);
					t54 = t54 & t56;
					if !any(&t54) { break; }
					let t57 = bits(&t54);
					if t57.count_ones() <= 2 {
						let t58 = words4(x18);
						let t59 = words2(x22);
						let mut t60 = t57;
						while t60 != 0 {
							let j = t60.trailing_zeros() as usize;
							t60 &= t60 - 1;
							if95e4e6dd2e959f3(l, lid0, splat(u32::MAX), ((t58[8 + j] as u64) << 32 | t58[j] as u64) as usize as *const u8, t59[j]);
						}
					} else {
						i086009866102a0b9(l, lid0, t54, x18, x22);
					}
					let t61 = t54 & live;
					let t62 = x22 + t16;
					let t63 = x22;
					x22 = t62;
				}
				let mut t64: bool = 1u32 == 1u32;
				if !t64 {
					t64 = 1u32 == 2u32;
				}
				let t65 = !x17;
				let t66: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if t64 { u32::MAX } else { 0 }), t65[r])));
				let t67 = Z2;
				let t68 = cne_r(x21, t67);
				let t69 = t66 & t68;
				let t70 = live & t69;
				{
					let t71: R<4>;
					let t72 = bits(&t70);
					if t72.count_ones() <= 2 {
						let mut t73 = [0u32; 16];
						let mut t74 = t72;
						while t74 != 0 {
							let j = t74.trailing_zeros() as usize;
							t74 &= t74 - 1;
							let t75 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t76: u64 = t75 as usize as u64;
							t73[j] = t76 as u32;
							t73[8 + j] = (t76 >> 32) as u32;
						}
						t71 = regs4(t73);
					} else {
						let t77 = if760e5411abc21d8(l, lid0, t70, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t71 = splat64(t77 as usize as u64);
					}
					i7d58d311ce219c5e(l, lid0, t70, t71, 328u32, x21);
				}
				let mut t78: bool = 1u32 == 1u32;
				if !t78 {
					t78 = 1u32 == 2u32;
				}
				let t79 = !x17;
				let t80: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if t78 { u32::MAX } else { 0 }), t79[r])));
				let t81 = cne_r(x21, t67);
				let t82 = t80 & t81;
				let t83 = live & t82;
				let mut t84: R<2> = t82;
				if any(&t83) {
					let t85: R<2>;
					let t86 = bits(&t83);
					if t86.count_ones() <= 2 {
						let t87 = words2(x15);
						let mut t88 = [0u32; 8];
						let mut t89 = t86;
						while t89 != 0 {
							let j = t89.trailing_zeros() as usize;
							t89 &= t89 - 1;
							let t90 = i14e1b1f88298d9e3(l, lid0, splat(u32::MAX), x11, t87[j]);
							t88[j] = if t90 { u32::MAX } else { 0 };
						}
						t85 = regs2(t88);
					} else {
						t85 = i086fb20c1506afcf(l, lid0, t83, x11, x15);
					}
					t84 = bsl_r(t83, t85, t84);
				}
				let t91 = live & t84;
				{
					let t92: R<4>;
					let t93 = bits(&t91);
					if t93.count_ones() <= 2 {
						let mut t94 = [0u32; 16];
						let mut t95 = t93;
						while t95 != 0 {
							let j = t95.trailing_zeros() as usize;
							t95 &= t95 - 1;
							let t96 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t97: u64 = t96 as usize as u64;
							t94[j] = t97 as u32;
							t94[8 + j] = (t97 >> 32) as u32;
						}
						t92 = regs4(t94);
					} else {
						let t98 = if760e5411abc21d8(l, lid0, t91, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t92 = splat64(t98 as usize as u64);
					}
					i7d58d311ce219c5e(l, lid0, t91, t92, 376u32, x21);
				}
				let t99 = !x17;
				let t100: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if 1u32 == 2u32 { u32::MAX } else { 0 }), t99[r])));
				let mut t101 = Z2;
				let t102 = live & t100;
				let t103 = live & !t100;
				if any(&t102) {
					let t104: R<4>;
					let t105 = bits(&t102);
					if t105.count_ones() <= 2 {
						let mut t106 = [0u32; 16];
						let mut t107 = t105;
						while t107 != 0 {
							let j = t107.trailing_zeros() as usize;
							t107 &= t107 - 1;
							let t108 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t109: u64 = t108 as usize as u64;
							t106[j] = t109 as u32;
							t106[8 + j] = (t109 >> 32) as u32;
						}
						t104 = regs4(t106);
					} else {
						let t110 = if760e5411abc21d8(l, lid0, t102, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t104 = splat64(t110 as usize as u64);
					}
					let t111: R<4>;
					let t112 = bits(&t102);
					if t112.count_ones() <= 2 {
						let mut t113 = [0u32; 16];
						let mut t114 = t112;
						while t114 != 0 {
							let j = t114.trailing_zeros() as usize;
							t114 &= t114 - 1;
							let t115 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t116: u64 = t115 as usize as u64;
							t113[j] = t116 as u32;
							t113[8 + j] = (t116 >> 32) as u32;
						}
						t111 = regs4(t113);
					} else {
						let t117 = if760e5411abc21d8(l, lid0, t102, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t111 = splat64(t117 as usize as u64);
					}
					let t118: R<4>;
					let t119 = bits(&t102);
					if t119.count_ones() <= 2 {
						let mut t120 = [0u32; 16];
						let mut t121 = t119;
						while t121 != 0 {
							let j = t121.trailing_zeros() as usize;
							t121 &= t121 - 1;
							let t122 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t123: u64 = t122 as usize as u64;
							t120[j] = t123 as u32;
							t120[8 + j] = (t123 >> 32) as u32;
						}
						t118 = regs4(t120);
					} else {
						let t124 = if760e5411abc21d8(l, lid0, t102, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t118 = splat64(t124 as usize as u64);
					}
					let t125 = iea78d6fcbf45ff9c(l, lid0, t102, arg0, x11, t104, t111, t118, t26.as_ptr(), x12, x10, x15);
					t101 = bsl_r(t102, t125, t101);
				}
				{
					t101 = bsl_r(t103, t67, t101);
				}
				x23 = t101;
				let t126 = cne_r(x23, t67);
				let t127 = live & t126;
				{
					let t128: R<4>;
					let t129 = bits(&t127);
					if t129.count_ones() <= 2 {
						let mut t130 = [0u32; 16];
						let mut t131 = t129;
						while t131 != 0 {
							let j = t131.trailing_zeros() as usize;
							t131 &= t131 - 1;
							let t132 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t133: u64 = t132 as usize as u64;
							t130[j] = t133 as u32;
							t130[8 + j] = (t133 >> 32) as u32;
						}
						t128 = regs4(t130);
					} else {
						let t134 = if760e5411abc21d8(l, lid0, t127, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t128 = splat64(t134 as usize as u64);
					}
					i7d58d311ce219c5e(l, lid0, t127, t128, 336u32, x23);
				}
			}
		}
	}
}

/// `wv_find`.
pub(super) unsafe fn iffe6abc2116e9e24(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: R<2>, x9: R<2>, x10: R<2>, x11: u32, x12: u32) -> R<2> {
	let mut x13: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x14, mut x16] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x13 = (x7.wrapping_add(320usize) as *const u32).read_unaligned().wrapping_sub(1u32);
	let t0 = ib5f8b7ba1e626067(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x8, x9, x10);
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
			let t18 = ic60906abdd8b1244(l, lid0, t15, arg0, x1, x2, x3, x4, x5, x6, x8, x9, x10, t17, x11, x12);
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


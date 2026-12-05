//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `sk_sat_mul`.
pub(super) unsafe fn ifa48334e9f5ddb03(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>) -> R<4> {
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z4; 7];
	let mut live = k;
	let mut res = Z4;
	x2 = shr64(x0, 32u64 as u32);
	let t0 = splat(4294967295u32);
	let t1 = lo(x0) & t0;
	x3 = cat_w(lo(t1), Z2);
	x4 = shr64(x1, 32u64 as u32);
	let t2 = lo(x1) & t0;
	x5 = cat_w(lo(t2), Z2);
	let t3 = ne64(x2, splat64(0u64));
	let t4 = ne64(x4, splat64(0u64));
	let t5 = t3 & t4;
	let t6 = live & t5;
	{
		let t7 = splat64(18446744073709551615u64);
		res = bsl_w(t6, t7, res);
		live = live & !t6;
	}
	if any(&live) {
		let t8 = x2 * x5;
		let t9 = x3 * x4;
		x6 = t8 + t9;
		let t10 = lt64(splat64(4294967295u64), x6);
		let t11 = live & t10;
		{
			let t12 = splat64(18446744073709551615u64);
			res = bsl_w(t11, t12, res);
			live = live & !t11;
		}
		if any(&live) {
			x7 = x3 * x5;
			let t13 = shl64(x6, 32u64 as u32);
			x8 = x7 + t13;
			let t14 = lt64(x8, x7);
			let mut t15 = Z4;
			let t16 = live & t14;
			let t17 = live & !t14;
			{
				let t18 = splat64(18446744073709551615u64);
				t15 = bsl_w(t16, t18, t15);
			}
			{
				t15 = bsl_w(t17, x8, t15);
			}
			res = bsl_w(live, t15, res);
			live = live & !live;
		}
	}
	res
}

/// `sk_label_add`.
pub(super) unsafe fn ifa49ba47416eaa35(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: i64, x2: u64) -> bool {
	let mut x3: u32 = 0;
	let mut x4: u64 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let t0 = i19fcaa672e9c3893(l, lid0, live, x1);
	if !(t0) {
		res = 0i32 != 0;
		return res;
	}
	let mut t1: bool = (x0.wrapping_add(56usize) as *const u64).read_unaligned() >= 1024u64;
	if t1 {
		let t2 = if1e07663626b592f(l, lid0, live, x0, x1);
		t1 = (x0.wrapping_add(18768usize).wrapping_add((t2 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() == (-1i64);
	}
	if t1 {
		res = 0i32 != 0;
		return res;
	}
	icb9bd5c53a915464(l, lid0, live, x0);
	x3 = if1e07663626b592f(l, lid0, live, x0, x1);
	if (((x0.wrapping_add(18768usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((0u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) == (-1i64)) {
		(x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(x1);
		(x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned(0i64);
		let t3 = (x0.wrapping_add(56usize) as *const u64).read_unaligned();
		(x0.wrapping_add(56usize) as *mut u64).write_unaligned((x0.wrapping_add(56usize) as *const u64).read_unaligned().wrapping_add(1u64));
	} else {
		if (((x0.wrapping_add(18768usize).wrapping_add((((x3) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) == (0i64)) {
			let t4 = (x0.wrapping_add(72usize) as *const u64).read_unaligned();
			(x0.wrapping_add(72usize) as *mut u64).write_unaligned((x0.wrapping_add(72usize) as *const u64).read_unaligned().wrapping_sub(1u64));
		}
	}
	x4 = (x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
	(x0.wrapping_add(64usize) as *mut u64).write_unaligned((x0.wrapping_add(64usize) as *const u64).read_unaligned().wrapping_add(2u64.wrapping_mul(x4).wrapping_mul(x2).wrapping_add(x2.wrapping_mul(x2))));
	(x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *mut i64).write_unaligned((x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned().wrapping_add(x2 as i64));
	res = 1i32 != 0;
	return res;
}

/// `own_live`.
pub(super) unsafe fn ifa7671f4e731d03a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>, x3b: *const u8, x3i: u32, x4: R<2>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x6 = Z2;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i97aba4e36655b56f(l, lid0, live, x3b, x3i, x4);
	let t1 = !t0;
	let t2 = live & t1;
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t2, t3, res);
		live = live & !t2;
	}
	if any(&live) {
		x5 = ib1e2701c2bff8491(l, lid0, live, x3b, x3i, x4);
		x6 = x1;
		let mut t4 = live;
		loop {
			let t5 = cne_r(x6, x2);
			t4 = t4 & t5;
			if !any(&t4) { break; }
			let t6 = ic82fd22c545d7b01(l, lid0, t4, x0, x6);
			let t7 = i33345a86d4d350b1(l, lid0, t4, t6.as_ptr() as *const u8, 0u32, x3b, x3i, x5, x4);
			let t8 = t4 & t7;
			{
				let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t8, t9, res);
				live = live & !t8;
			}
			let t10 = t4 & live;
			if any(&t10) {
				let t11 = iota(0u32);
				let t12 = ix_on(t10, t11);
				x6 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t12, 80);
			}
			let t13 = t4 & live;
			t4 = t4 & live;
		}
		if any(&live) {
			let t14 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t14, res);
			live = live & !live;
		}
	}
	res
}

/// `plan_lines_fold_items_n`.
#[inline]
pub(super) unsafe fn ifa8118d9fab40c17(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = (t0.wrapping_add(452usize) as *const u32).read_unaligned();
	return res;
}

/// `src_written`.
pub(super) unsafe fn ifa83f7d732412d41(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> bool {
    let a0: *const u8 = (x0.wrapping_add(24usize) as *const *const u8).read_unaligned();
	let mut x1: *const u8 = core::ptr::null();
	let mut x2: bool = false;
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: bool = false;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x1 = a0;
	x2 = 1i32 != 0;
	x3 = 0u32;
	loop {
		if !(x3 < (x1.wrapping_add(24usize) as *const u32).read_unaligned()) { break; }
		x4 = ic8b6703c8ebe9a0a(l, lid0, live, x1, x3);
		let mut t0: bool = x2;
		if t0 {
			let mut t1: bool = x4 == 8u32;
			if !t1 {
				t1 = x4 == 16u32;
			}
			let mut t2: bool = t1;
			if !t2 {
				t2 = x4 == 32u32;
			}
			let mut t3: bool = t2;
			if !t3 {
				t3 = (x4 & (!6u32)) == 1u32;
			}
			t0 = t3;
		}
		x2 = t0;
		let t4 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	x5 = (x1.wrapping_add(12usize) as *const u32).read_unaligned();
	x6 = 0i32 != 0;
	x7 = 0u32;
	loop {
		if !(x7 < (x1.wrapping_add(24usize) as *const u32).read_unaligned()) { break; }
		let mut t5: bool = x6;
		if !t5 {
			let t6 = ic8b6703c8ebe9a0a(l, lid0, live, x1, x7);
			t5 = t6 == 32u32;
		}
		x6 = t5;
		let t7 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let mut t8: bool = x2;
	if t8 {
		t8 = x5 <= 3u32;
	}
	let mut t9: bool = t8;
	if t9 {
		let mut t10: bool = x5 == 2u32;
		if t10 {
			t10 = x6;
		}
		t9 = !t10;
	}
	let mut t11: bool = t9;
	if t11 {
		t11 = (x1.wrapping_add(0usize) as *const u32).read_unaligned() <= 16u32;
	}
	res = t11;
	return res;
}

/// `src_item`.
pub(super) unsafe fn ifaa5b667fd283aa0(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, mut x1: R<2>, x2: &mut R<2>, x3: &mut R<2>) -> [[u8; 80]; 8] {
	let mut x4 = [[0u8; 80]; 8];
	let mut x5: u32 = 0;
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 80]; 8] = [[0u8; 80]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 192);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t3, 192);
	let t5 = ic82fd22c545d7b01(l, lid0, live, t2, t4);
	let t6 = words2(live);
	for j in 0..8 { if t6[j] != 0 { core::ptr::copy(((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
	x5 = 0u32;
	let mut t7 = live;
	loop {
		let t8 = splat(if true { u32::MAX } else { 0 });
		t7 = t7 & t8;
		if !any(&t7) { break; }
		let t9 = iota(0u32);
		let t10 = ix_on(t7, t9);
		let t11 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t10, 80);
		let t12 = ix_on(t7, t9);
		let t13 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t12, 80);
		x6 = t11 - t13;
		let t14: R<2>;
		let t15 = bits(&t7);
		if t15.count_ones() <= 2 {
			let mut t16 = [0u32; 8];
			let mut t17 = t15;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18: *const u8 = ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
				let t19 = i90ec3571dd8c45c9(l, lid0, splat(u32::MAX), t18);
				t16[j] = t19;
			}
			t14 = regs2(t16);
		} else {
			t14 = i20da1b892bfed53a(l, lid0, t7, x4.as_mut_ptr() as *const u8, 0u32);
		}
		x7 = t14;
		let t20 = x6 + x7;
		let t21 = clt_r(x1, t20);
		let t22 = t7 & !t21;
		let mut t23: R<2> = t21;
		if any(&t22) {
			let t24 = ix_on(t22, t0);
			let t25 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t24, 192);
			let t26 = splat(x5.wrapping_add(1u32));
			let t27 = ceq_r(t26, t25);
			t23 = bsl_r(t22, t27, t23);
		}
		let t28 = t7 & t23;
		if any(&t28) {
			let t29 = cge_r(x1, x6);
			(*x3) = bsl_r(t28, t29, *x3);
			let mut t30 = Z2;
			let t31 = t28 & (*x3);
			let t32 = t28 & !(*x3);
			if any(&t31) {
				let t33 = ix_on(t31, t9);
				let t34 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t33, 80);
				let t35 = ix_on(t31, t9);
				let t36 = ld_u64((x4.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t35, 80);
				let t37: R<2>;
				let t38 = bits(&t31);
				if t38.count_ones() <= 2 {
					let t39 = words4(t36);
					let mut t40 = [0u32; 8];
					let mut t41 = t38;
					while t41 != 0 {
						let j = t41.trailing_zeros() as usize;
						t41 &= t41 - 1;
						let t42 = i155e2e3d3c310fd2(l, lid0, splat(u32::MAX), ((t39[8 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8);
						t40[j] = t42;
					}
					t37 = regs2(t40);
				} else {
					t37 = ied1a1717c6a5b3c8(l, lid0, t31, t36);
				}
				let t43 = t37 + x1;
				let t44 = t43 - x6;
				let t45: R<4>;
				let t46 = bits(&t31);
				if t46.count_ones() <= 2 {
					let t47 = words4(t34);
					let t48 = words2(t44);
					let mut t49 = [0u32; 16];
					let mut t50 = t46;
					while t50 != 0 {
						let j = t50.trailing_zeros() as usize;
						t50 &= t50 - 1;
						let t51 = idffe825b81b7c7dd(l, lid0, splat(u32::MAX), ((t47[8 + j] as u64) << 32 | t47[j] as u64) as usize as *const u8, t48[j], 1u32);
						t49[j] = vgetq_lane_u32::<0>(t51[0]);
						t49[8 + j] = vgetq_lane_u32::<0>(t51[2]);
					}
					t45 = regs4(t49);
				} else {
					let t52 = splat(1u32);
					t45 = iafb2cfadabd7f763(l, lid0, t31, t34, t44, t52);
				}
				let t53: R<2> = lo(t45);
				t30 = bsl_r(t31, t53, t30);
			}
			if any(&t32) {
				let t54 = ix_on(t32, t9);
				let t55 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t54, 80);
				let t56 = t55 + x1;
				t30 = bsl_r(t32, t56, t30);
			}
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(t28, t30, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			let t57 = words2(t28);
			for j in 0..8 { if t57[j] != 0 { res[j] = (((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *const [u8; 80]).read_unaligned(); } }
			live = live & !t28;
		}
		let t58 = t7 & live;
		if any(&t58) {
			let t59 = x6 + x7;
			x1 = x1 - t59;
			let t60 = ix_on(t58, t0);
			let t61 = ld_u64(x0b as *const u8, t60, 192);
			let t62 = ix_on(t58, t9);
			let t63 = ld_u32((x4.as_mut_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t62, 80);
			let t64 = ic82fd22c545d7b01(l, lid0, t58, t61, t63);
			let t65 = words2(t58);
			for j in 0..8 { if t65[j] != 0 { core::ptr::copy(((t64.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), ((x4.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)) as *mut u8, 80); } }
		}
		let t66 = t7 & live;
		let t67 = x5;
		x5 = x5.wrapping_add(1u32);
		t7 = t7 & live;
	}
	res
}

/// `ch_single`.
pub(super) unsafe fn ifaaddb657c01ec76(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<4>, x3: R<4>) -> R<2> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x5: bool = false;
	let [mut x4, mut x6, mut x10, mut x11] = [Z2; 4];
	let [mut x7, mut x8, mut x9, mut x12] = [Z4; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	x5 = 1i32 != 0;
	x6 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	let t0 = splat64(0i64 as u64);
	x7 = t0;
	x8 = t0;
	x9 = t0;
	x10 = i0394297a2d3236d8(l, lid0, live, x0, x2, x3, 1i32 != 0, t0, t0);
	let mut t1 = live;
	loop {
		let t2 = splat(4294967295u32);
		let t3 = cne_r(x10, t2);
		t1 = t1 & t3;
		if !any(&t1) { break; }
		let mut t4 = Z2;
		x7 = i1402d12c24b15e5d(l, lid0, t1, x0, x10);
		x8 = ic73746ec1e691f71(l, lid0, t1, x0, x10);
		x5 = 0i32 != 0;
		let t5 = splat64(a0 as usize as u64);
		let t6 = splat(a1);
		let t7 = splat(4u32);
		let t8 = i6fd4fd02b9903dc0(l, lid0, t1, t5, t6, x10, t7);
		let t9: R<2>;
		let t10 = bits(&t1);
		if t10.count_ones() <= 2 {
			let t11 = words4(t8);
			let mut t12 = [0u32; 8];
			let mut t13 = t10;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = icbed154f2bface7a(l, lid0, splat(u32::MAX), x1, ((t11[8 + j] as u64) << 32 | t11[j] as u64) as i64);
				t12[j] = if t14 { u32::MAX } else { 0 };
			}
			t9 = regs2(t12);
		} else {
			let t15 = splat64(x1 as usize as u64);
			t9 = i8b09ae887d7f6382(l, lid0, t1, t15, t8);
		}
		let t16 = t1 & t9;
		if any(&t16) {
			t4 = t4 | t16;
		}
		let t17: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t1[r], live[r]), t4[r])));
		if any(&t17) {
			let t18 = splat(5u32);
			let t19 = i6fd4fd02b9903dc0(l, lid0, t17, t5, t6, x10, t18);
			let t20 = i0fef4c6c6236848c(l, lid0, t17, x0, x2, x3, x7, x8);
			let t21: R<2>;
			let t22 = bits(&t17);
			if t22.count_ones() <= 2 {
				let t23 = words4(t19);
				let t24 = words2(t20);
				let mut t25 = [0u32; 8];
				let mut t26 = t22;
				while t26 != 0 {
					let j = t26.trailing_zeros() as usize;
					t26 &= t26 - 1;
					let t27 = i0eb8d705886288cd(l, lid0, splat(u32::MAX), x1, ((t23[8 + j] as u64) << 32 | t23[j] as u64) as i64, t24[j]);
					t25[j] = t27;
				}
				t21 = regs2(t25);
			} else {
				let t28 = splat64(x1 as usize as u64);
				t21 = iec951196566f6949(l, lid0, t17, t28, t19, t20);
			}
			let t29 = ceq_r(t21, t2);
			let t30 = t17 & t29;
			{
				let t31 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t30, t31, res);
				live = live & !t30;
			}
			let t32: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t17[r], live[r]), t4[r])));
			if any(&t32) {
				x11 = i6b9055e007f22be3(l, lid0, t32, x0, x2, x3, x7, x8, t0);
				let t33 = ceq_r(x11, t2);
				let t34 = t32 & t33;
				{
					let t35 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
					res = bsl_r(t34, t35, res);
					live = live & !t34;
				}
				let t36: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t32[r], live[r]), t4[r])));
				if any(&t36) {
					let t37 = cat_w(lo(x11), Z2);
					let t38 = idda650566f6ef327(l, lid0, t36, x0, x2, t37, &mut x12);
					let t39 = splat(1u32);
					let t40 = cne_r(t38, t39);
					let t41 = t36 & t40;
					{
						let t42 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(t41, t42, res);
						live = live & !t41;
					}
					let t43: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t36[r], live[r]), t4[r])));
					if any(&t43) {
						let t44 = ne64(x9, x12);
						let t45 = x6 & t44;
						let t46 = t43 & t45;
						{
							let t47 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							res = bsl_r(t46, t47, res);
							live = live & !t46;
						}
						let t48: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t43[r], live[r]), t4[r])));
						if any(&t48) {
							let t49 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
							x4 = bsl_r(t48, t49, x4);
							let t50 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
							x6 = bsl_r(t48, t50, x6);
							x9 = bsl_w(t48, x12, x9);
						}
					}
				}
			}
		}
		let t51 = t1 & live;
		let t52 = i0394297a2d3236d8(l, lid0, t51, x0, x2, x3, x5, x7, x8);
		x10 = bsl_r(t51, t52, x10);
		t1 = t1 & live;
	}
	if any(&live) {
		res = bsl_r(live, x4, res);
		live = live & !live;
	}
	res
}

/// `st_view`.
#[inline]
pub(super) unsafe fn ifb066e14d7cc12e7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() & 255u32;
	return res;
}

/// `entry_col`.
pub(super) unsafe fn ifb0d6a70d95b3f3a(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(8u64);
	let t1 = splat(2u32);
	let t2 = t1 * x1;
	let t3: R<2> = lo(t2);
	let t4 = t0 + cat_w(t3, Z2);
	res = lda_u16(t4, live);
	return res;
}

/// `one_level`.
pub(super) unsafe fn ifb2e1012eac5fd6e(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: u32) -> R<2> {
	let mut x9 = [[0u8; 200]; 8];
	let [mut x3, mut x4, mut x5, mut x6, mut x8, mut x10, mut x12, mut x13] = [Z2; 8];
	let [mut x7, mut x11] = [Z4; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = i2d0516deba327b22(l, lid0, live, x0b, x0i);
	let t1 = splat(1u32);
	x3 = t0 - t1;
	let t2 = iota(x1i);
	let t3 = ix_on(live, t2);
	let t4 = ld_u64(x1b as *const u8, t3, 64);
	let t5 = ix_on(live, t2);
	let t6 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t5, 64);
	let t7: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
	let t8 = t6 + t7;
	let t9: R<2> = lo(t8);
	let t10 = t4 + cat_w(t9, Z2);
	x4 = lda_u32(t10, live);
	let t11 = iota(x2);
	x5 = t11;
	x6 = iota(x2.wrapping_add(1u32));
	let t12 = iota(x0i);
	let t13 = ix_on(live, t12);
	let t14 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 48);
	x7 = i7e57535812a06708(l, lid0, live, t14, x3);
	let mut t15 = live;
	loop {
		let t16 = Z2;
		let t17 = cgt_r(x5, t16);
		let t18 = t15 & t17;
		let mut t19: R<2> = t17;
		if any(&t18) {
			let t20 = ix_on(t18, t2);
			let t21 = ld_u64(x1b as *const u8, t20, 64);
			let t22 = ix_on(t18, t2);
			let t23 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t22, 64);
			let t24 = x5 - t1;
			let t25 = splat(4u32);
			let t26 = t25 * t24;
			let t27 = t23 + t26;
			let t28: R<2> = lo(t27);
			let t29 = t21 + cat_w(t28, Z2);
			let t30 = lda_u32(t29, t18);
			let t31 = i29ace69b467b92a3(l, lid0, t18, x0b, x0i, x7, x3, t30, x4);
			t19 = bsl_r(t18, t31, t19);
		}
		t15 = t15 & t19;
		if !any(&t15) { break; }
		let t32 = x5;
		x5 = x5 + t15;
	}
	let mut t33 = live;
	loop {
		let t34: R<2>;
		let t35 = bits(&t33);
		if t35.count_ones() <= 2 {
			let mut t36 = [0u32; 8];
			let mut t37 = t35;
			while t37 != 0 {
				let j = t37.trailing_zeros() as usize;
				t37 &= t37 - 1;
				let t38 = i09079509f58307b1(l, lid0, splat(u32::MAX), (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(64)));
				t36[j] = t38;
			}
			t34 = regs2(t36);
		} else {
			t34 = i64061235876550ca(l, lid0, t33, x1b, x1i);
		}
		let t39 = clt_r(x6, t34);
		let t40 = t33 & t39;
		let mut t41: R<2> = t39;
		if any(&t40) {
			let t42 = ix_on(t40, t2);
			let t43 = ld_u64(x1b as *const u8, t42, 64);
			let t44 = ix_on(t40, t2);
			let t45 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t44, 64);
			let t46 = splat(4u32);
			let t47 = t46 * x6;
			let t48 = t45 + t47;
			let t49: R<2> = lo(t48);
			let t50 = t43 + cat_w(t49, Z2);
			let t51 = lda_u32(t50, t40);
			let t52 = i29ace69b467b92a3(l, lid0, t40, x0b, x0i, x7, x3, t51, x4);
			t41 = bsl_r(t40, t52, t41);
		}
		t33 = t33 & t41;
		if !any(&t33) { break; }
		let t53 = x6;
		x6 = x6 - t33;
	}
	x8 = x5;
	let mut t54 = live;
	loop {
		let t55 = clt_r(x8, x6);
		t54 = t54 & t55;
		if !any(&t54) { break; }
		let t56 = cne_r(x8, t11);
		let t57 = t54 & t56;
		let mut t58: R<2> = t56;
		if any(&t57) {
			let t59 = ix_on(t57, t2);
			let t60 = ld_u64(x1b as *const u8, t59, 64);
			let t61 = ix_on(t57, t2);
			let t62 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t61, 64);
			let t63 = splat(4u32);
			let t64 = t63 * x8;
			let t65 = t62 + t64;
			let t66: R<2> = lo(t65);
			let t67 = t60 + cat_w(t66, Z2);
			let t68 = lda_u32(t67, t57);
			let t69 = ceq_r(t68, t1);
			t58 = bsl_r(t57, t69, t58);
		}
		let t70 = t54 & t58;
		{
			let t71 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t70, t71, res);
			live = live & !t70;
		}
		let t72 = t54 & live;
		let t73 = x8 + t1;
		let t74 = x8;
		x8 = t73;
		t54 = t54 & live;
	}
	if any(&live) {
		let t75 = ix_on(live, t12);
		let t76 = ld_u64(x0b as *const u8, t75, 48);
		let t77 = ix_on(live, t12);
		let t78 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t77, 48);
		let t79 = ix_on(live, t12);
		let t80 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t79, 48);
		let t81 = icb6a1a6b7f22f2eb(l, lid0, live, t76, t78, t80, x4, x7, x3);
		let t82 = words2(live);
		for j in 0..8 { if t82[j] != 0 { core::ptr::copy(((t81.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x9.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
		x10 = ia1e5bde1aff41bb7(l, lid0, live, x9.as_mut_ptr() as *const u8, 0u32);
		let mut t83 = live;
		loop {
			let t84 = splat(4294967295u32);
			let t85 = cne_r(x10, t84);
			t83 = t83 & t85;
			if !any(&t83) { break; }
			let t86 = ix_on(t83, t12);
			let t87 = ld_u64(x0b as *const u8, t86, 48);
			let t88 = ix_on(t83, t12);
			let t89 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t88, 48);
			x11 = i6fd4fd02b9903dc0(l, lid0, t83, t87, t89, x10, x3);
			x12 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			x13 = x5;
			let mut t90 = t83;
			loop {
				let t91 = clt_r(x13, x6);
				let t92 = !x12;
				let t93 = t91 & t92;
				t90 = t90 & t93;
				if !any(&t90) { break; }
				let t94 = ix_on(t90, t2);
				let t95 = ld_u64(x1b as *const u8, t94, 64);
				let t96 = ix_on(t90, t2);
				let t97 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t96, 64);
				let t98 = splat(4u32);
				let t99 = t98 * x13;
				let t100 = t97 + t99;
				let t101: R<2> = lo(t100);
				let t102 = t95 + cat_w(t101, Z2);
				let t103 = lda_u32(t102, t90);
				let t104 = cne_r(t103, t1);
				let t105 = t90 & t104;
				let mut t106: R<2> = t104;
				if any(&t105) {
					let t107 = ix_on(t105, t2);
					let t108 = ld_u64(x1b as *const u8, t107, 64);
					let t109 = ix_on(t105, t2);
					let t110 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t109, 64);
					let t111 = t98 * x13;
					let t112 = t110 + t111;
					let t113: R<2> = lo(t112);
					let t114 = t108 + cat_w(t113, Z2);
					let t115 = lda_u32(t114, t105);
					let t116 = i11ada322d8ad9d5c(l, lid0, t105, x0b, x0i, t115, x3);
					let t117 = eq64(t116, x11);
					t106 = bsl_r(t105, t117, t106);
				}
				x12 = bsl_r(t90, t106, x12);
				let t118 = t90 & live;
				let t119 = x13;
				x13 = x13 - t118;
			}
			let t120 = !x12;
			let t121 = t83 & t120;
			{
				let t122 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t121, t122, res);
				live = live & !t121;
			}
			let t123 = t83 & live;
			x10 = ia1e5bde1aff41bb7(l, lid0, t123, x9.as_mut_ptr() as *const u8, 0u32);
			t83 = t83 & live;
		}
		if any(&live) {
			let t124 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(live, t124, res);
			live = live & !live;
		}
	}
	res
}

/// `uglycl_gate_run_items_inner`.
pub(super) unsafe fn ifb5469049bfd0151(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i8c42ab8d187c551f(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i8c42ab8d187c551f(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `runs_net`.
#[inline]
pub(super) unsafe fn ifb57c48b9450edad(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> i32 {
	let mut live = k;
	let mut res: i32 = 0;
	let t0 = i82bd232b6bfb46f6(l, lid0, live, x0, x1);
	res = i324276ec227befc0(l, lid0, live, x0, t0);
	return res;
}

/// `clif_rel_get`.
pub(super) unsafe fn ifb775c7899067a58(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u64) -> R<4> {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u64 = 0;
	let mut x14: u64 = 0;
	let mut x15: u8 = 0;
	let mut x16: u32 = 0;
	let mut x17: u32 = 0;
	let mut x18: u8 = 0;
	let mut x19: u8 = 0;
	let mut x20: u8 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u64 = 0;
	let mut x26: u32 = 0;
	let mut x27: u8 = 0;
	let mut x28: u8 = 0;
	let mut x29: u8 = 0;
	let mut x30: u32 = 0;
	let mut x31: u32 = 0;
	let mut x32: u32 = 0;
	let mut x33: u32 = 0;
	let mut x34: u32 = 0;
	let mut x35: u32 = 0;
	let mut x36: u32 = 0;
	let mut x39: u32 = 0;
	let mut x40: u32 = 0;
	let mut x41: u32 = 0;
	let [mut x9, mut x37, mut x38, mut x42, mut x43] = [Z4; 5];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x5 = 0u32;
	x6 = 0u32;
	x7 = 0u32;
	x8 = 0u32;
	x9 = splat64(0u64);
	x10 = 0u32;
	x11 = 0u32;
	x12 = 0u32;
	x13 = 0u64;
	x5 = x1;
	x6 = x2;
	x7 = x3;
	x8 = x4 as u32;
	x14 = (x0.wrapping_add((x5.wrapping_add(144u32) as u64) as usize) as *const u64).read_unaligned();
	x15 = (x14 != 0u64) as u8;
	if ((((x15) as i32)) != (0i32)) {
		x16 = x5;
		x10 = x16;
		't0: loop {
			if !(1i32 != 0) { break; }
			't1: {
				x17 = (x0.wrapping_add((x10.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
				x13 = (x0.wrapping_add((x10.wrapping_add(144u32) as u64) as usize) as *const u64).read_unaligned();
				x18 = (x6 < x17) as u8;
				x19 = (x13 != 0u64) as u8;
				x20 = ((x18 as i32) & (x19 as i32)) as u8;
				if ((((x20) as i32)) != (0i32)) {
					x21 = (x0.wrapping_add((x10.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
					x22 = x21 & 64u32;
					let t2: u32;
					if ((x22) != (0u32)) {
						t2 = x8;
					} else {
						t2 = x10;
					}
					x23 = t2;
					x24 = x23.wrapping_add(x13 as u32);
					x25 = (x0.wrapping_add((x10.wrapping_add(152u32) as u64) as usize) as *const u64).read_unaligned();
					x26 = (x0.wrapping_add((x10.wrapping_add(160u32) as u64) as usize) as *const u32).read_unaligned();
					x27 = (x25 != 0u64) as u8;
					x28 = (x6 < x26) as u8;
					x29 = ((x27 as i32) & (x28 as i32)) as u8;
					x30 = x10.wrapping_add(x25 as u32);
					let t3: u32;
					if ((((x29) as i32)) != (0i32)) {
						t3 = x30;
					} else {
						t3 = x24;
					}
					x31 = t3;
					x32 = x31;
					x10 = x32;
					break 't1;
				} else {
					x33 = x10;
					x34 = x17;
					x11 = x33;
					x12 = x34;
					break 't0;
				}
			}
		}
		x35 = x6.wrapping_sub(x12);
		x36 = x11.wrapping_add(40u32);
		x37 = i6480e056465cad7e(l, lid0, live, x0, x36, x35, x7);
		x38 = x37;
		x9 = x38;
	} else {
		x39 = (x0.wrapping_add((x5.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned();
		x40 = x6.wrapping_sub(x39);
		x41 = x5.wrapping_add(40u32);
		x42 = i6480e056465cad7e(l, lid0, live, x0, x41, x40, x7);
		x43 = x42;
		x9 = x43;
	}
	res = x9;
	return res;
}

/// `rr_field`.
#[inline]
pub(super) unsafe fn ifba2ebb051417312(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i9b8a89e6882b2313(l, lid0, live, x0, x1);
	let t1 = splat(!2147483648u32);
	let t2 = t0 & t1;
	res = R(core::array::from_fn(|r| vshlq_u32(t2[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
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

/// `phase_ixmarks`.
pub(super) unsafe fn ifbcaff300286d894(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<2>, x4: u32) {
	let [mut x5, mut x6, mut x7, mut x8, mut x10, mut x11, mut x12, mut x13] = [Z2; 8];
	let mut x9 = Z4;
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t1, 312);
	let t3 = iota(x4);
	let mut t4x = [0u32; 8];
	let mut t4y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t4x.as_mut_ptr().add(4 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..8 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	x5 = R([vld1q_u32(t4x.as_ptr().add(0)), vld1q_u32(t4x.as_ptr().add(4))]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t5, 312);
	let mut t7x = [0u32; 8];
	let mut t7y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t7x.as_mut_ptr().add(4 * r), t3[r]); vst1q_u32(t7y.as_mut_ptr().add(4 * r), t6[r]); }
	for j in 0..8 { t7x[j] = (t7x[j] as u32).checked_rem(t7y[j] as u32).unwrap_or(0) as u32; }
	x6 = R([vld1q_u32(t7x.as_ptr().add(0)), vld1q_u32(t7x.as_ptr().add(4))]);
	let t8 = ix_on(live, t0);
	let t9 = ld_u32(x2b as *const u8, t8, 312);
	let t10 = cge_r(x5, t9);
	let t11 = live & t10;
	{
		live = live & !t11;
	}
	if any(&live) {
		x7 = i2363d4b5ee35b12f(l, lid0, live, x0, x2b, x2i, x5);
		let t12 = i102e6ccedea24673(l, lid0, live, x0, x2b, x2i, x5);
		let t13 = live & t12;
		{
			live = live & !t13;
		}
		if any(&live) {
			let t14 = iota(x1i);
			let t15 = ix_on(live, t14);
			let t16 = ld_u64(x1b as *const u8, t15, 104);
			let t17: R<2> = R(core::array::from_fn(|r| vmlaq_u32(vdupq_n_u32(x4.wrapping_mul(4u32)), vld1q_u32(LANE[r].as_ptr()), vdupq_n_u32(4u32))));
			let t18 = x3 + t17;
			let t19: R<2> = lo(t18);
			let t20 = t16 + cat_w(t19, Z2);
			x8 = lda_u32(t20, live);
			let t21 = ix_on(live, t14);
			let t22 = ld_u64(x1b as *const u8, t21, 104);
			let t23 = ix_on(live, t14);
			let t24 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t23, 104);
			let t25 = splat(8u32);
			let t26 = t25 * x8;
			let t27 = t24 + t26;
			let t28: R<2> = lo(t27);
			let t29 = t22 + cat_w(t28, Z2);
			x9 = lda_u64(t29, live);
			let t30 = splat(32u32);
			let t31 = x7 + t30;
			let t32 = splat64(x0 as usize as u64);
			let t33 = i1c43e472eaa43ec5(l, lid0, live, t32, t31, 4u32);
			let t34: R<2> = lo(x9);
			let t35 = ix_on(live, t0);
			let t36 = ld_u32(x2b.wrapping_add(228u64 as usize) as *const u8, t35, 312);
			let t37 = splat(1u32);
			let t38 = t36 - t37;
			let t39 = t34 & t38;
			let t40 = splat(4u32);
			let t41 = t40 * t39;
			let t42 = t33 + t41;
			let t43 = ix_on(live, t42);
			x10 = ld_u32(x0 as *const u8, t43, 1);
			let t44 = shr64(x9, 32u64 as u32);
			let t45: R<2> = lo(t44);
			let t46 = splat(!1u32);
			x11 = t45 & t46;
			x12 = x6;
			let mut t47 = live;
			let mut t48 = Z2;
			loop {
				let t49 = cgt_r(x12, x10);
				let t50 = x12 + t25;
				let t51 = cgt_r(t50, x6);
				let t52 = t49 & t51;
				t47 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t47[r], t48[r]), t52[r])));
				if !any(&t47) { break; }
				let mut t53 = Z2;
				let t54 = ix_on(t47, t14);
				let t55 = ld_u64(x1b as *const u8, t54, 104);
				let t56 = ix_on(t47, t0);
				let t57 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t56, 312);
				let t58 = x5 * t57;
				let t59 = t58 + x12;
				let t60 = t59 - t37;
				let t61 = t40 * t60;
				let t62 = x3 + t61;
				let t63: R<2> = lo(t62);
				let t64 = t55 + cat_w(t63, Z2);
				x13 = lda_u32(t64, t47);
				let t65 = ix_on(t47, t14);
				let t66 = ld_u64(x1b as *const u8, t65, 104);
				let t67 = ix_on(t47, t14);
				let t68 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t67, 104);
				let t69 = t25 * x13;
				let t70 = t68 + t69;
				let t71: R<2> = lo(t70);
				let t72 = t66 + cat_w(t71, Z2);
				let t73 = lda_u64(t72, t47);
				let t74 = shr64(t73, 32u64 as u32);
				let t75: R<2> = lo(t74);
				let t76 = splat(!1u32);
				let t77 = t75 & t76;
				let t78 = cne_r(t77, x11);
				let t79 = t47 & t78;
				if any(&t79) {
					t53 = t53 | t79;
				}
				let t80: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t47[r], live[r]), t48[r]), t53[r])));
				if any(&t80) {
					let t81 = ix_on(t80, t0);
					let t82 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t81, 312);
					let mut t83x = [0u32; 8];
					let mut t83y = [0u32; 8];
					for r in 0..2 { vst1q_u32(t83x.as_mut_ptr().add(4 * r), x13[r]); vst1q_u32(t83y.as_mut_ptr().add(4 * r), t82[r]); }
					for j in 0..8 { t83x[j] = (t83x[j] as u32).checked_rem(t83y[j] as u32).unwrap_or(0) as u32; }
					let t84: R<2> = R([vld1q_u32(t83x.as_ptr().add(0)), vld1q_u32(t83x.as_ptr().add(4))]);
					let t85 = ix_on(t80, t0);
					let t86 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t85, 312);
					let mut t87x = [0u32; 8];
					let mut t87y = [0u32; 8];
					for r in 0..2 { vst1q_u32(t87x.as_mut_ptr().add(4 * r), x8[r]); vst1q_u32(t87y.as_mut_ptr().add(4 * r), t86[r]); }
					for j in 0..8 { t87x[j] = (t87x[j] as u32).checked_rem(t87y[j] as u32).unwrap_or(0) as u32; }
					let t88: R<2> = R([vld1q_u32(t87x.as_ptr().add(0)), vld1q_u32(t87x.as_ptr().add(4))]);
					let t89: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(312))));
					let t90: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(312))));
					let t91 = cat_w(lo(t89), lo(t90));
					let t92 = splat64(x2b.wrapping_add(56u64 as usize) as usize as u64) + t91;
					let t93 = cat_w(lo(t92), hi(t92));
					let t94: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<5>(x5[r])));
					let t95: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<27>(x5[r])));
					let t96 = cat_w(t94, t95);
					let t97 = t93 + t96;
					let t98: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(312))));
					let t99: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(312))));
					let t100 = cat_w(lo(t98), lo(t99));
					let t101 = splat64(x2b.wrapping_add(16u64 as usize) as usize as u64) + t100;
					let t102 = cat_w(lo(t101), hi(t101));
					let t103: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x5[r])));
					let t104: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x5[r])));
					let t105 = cat_w(t103, t104);
					let t106 = t102 + t105;
					let t107 = lda_u32(t106, t80);
					let t108 = i5e1441da4a381b51(l, lid0, t80, x2b.wrapping_add(232u64 as usize), x2i, t84, t88, t97, t107);
					let t109 = t80 & t108;
					if any(&t109) {
						let t110 = splat(48u32);
						let t111 = x7 + t110;
						let t112: R<2>;
						let t113 = bits(&t109);
						if t113.count_ones() <= 2 {
							let t114 = words2(t111);
							let mut t115 = [0u32; 8];
							let mut t116 = t113;
							while t116 != 0 {
								let j = t116.trailing_zeros() as usize;
								t116 &= t116 - 1;
								let t117 = ie0ed307f4b175115(l, lid0, splat(u32::MAX), x0, t114[j], 4u32);
								t115[j] = t117;
							}
							t112 = regs2(t115);
						} else {
							let t118 = splat64(x0 as usize as u64);
							t112 = i1c43e472eaa43ec5(l, lid0, t109, t118, t111, 4u32);
						}
						let t119 = t40 * x6;
						let t120 = t112 + t119;
						let t121 = ix_on(t109, t120);
						let t122 = ld_u32(x0 as *const u8, t121, 1);
						let t123 = t122 | t37;
						let t124 = words2(t120);
						stj_u32(t109, t123, |j| (x0 as *mut u8).add(t124[j] as usize * 1));
					}
					t48 = t48 | t80;
				}
				let t125: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t47[r], live[r]), t48[r])));
				let t126 = x12;
				x12 = x12 + t125;
			}
		}
	}
}

/// `delta_work`.
pub(super) unsafe fn ifbde9d973cc876c7(l: &Launch, lid0: u32, k: R<2>, x0: R<4>) -> R<4> {
	let [mut x1, mut x2] = [Z4; 2];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = addrs_w(x0, live);
	x1 = ldj_u64(|j| (t0[j] as *const u8) as *const u8);
	let t1 = x0 + splat64(8u64);
	let t2: [usize; 8] = core::array::from_fn(|j| t0[j].wrapping_add(8u64 as u64 as usize));
	let t3 = x1 - splat64(1u64);
	let t4 = t3 * splat64(32u64);
	x2 = t1 + t4;
	let t5 = addrs_w(x2, live);
	let t6 = ne64(x1, splat64(0u64));
	let t7 = live & t6;
	let mut t8: R<2> = t6;
	if any(&t7) {
		let t9 = ldj_u32(|j| (t5[j] as *const u8) as *const u8);
		let t10 = splat(4294967295u32);
		let t11 = ceq_r(t9, t10);
		t8 = bsl_r(t7, t11, t8);
	}
	let mut t12 = Z4;
	let t13 = live & t8;
	let t14 = live & !t8;
	{
		let t15 = x2 + splat64(16u64);
		let t16: [usize; 8] = core::array::from_fn(|j| t5[j].wrapping_add(16u64 as u64 as usize));
		let t17 = ldj_u64(|j| (t16[j] as *const u8) as *const u8);
		let t18 = t17 + splat64(320u64);
		t12 = bsl_w(t13, t18, t12);
	}
	{
		let t19 = splat64(0u64);
		t12 = bsl_w(t14, t19, t12);
	}
	res = t12;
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

/// `po_search`.
pub(super) unsafe fn ifc0b97b6682fb6c9(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<4>, x3: *const u8, x4: R<2>, x5: *const u8) -> R<2> {
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x21: u32 = 0;
	let mut x23: u32 = 0;
	let mut x26: u32 = 0;
	let mut x29: u32 = 0;
	let mut x43: u32 = 0;
	let [mut x6, mut x8, mut x13, mut x14, mut x15, mut x19, mut x20, mut x22, mut x24, mut x25, mut x27, mut x28, mut x33, mut x34, mut x35, mut x36, mut x37, mut x39, mut x40, mut x41, mut x42] = [Z2; 21];
	let [mut x10, mut x11, mut x12, mut x16, mut x17, mut x18, mut x30, mut x31, mut x32, mut x38] = [Z4; 10];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z2;
	x6 = t0;
	x7 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = iota(x1i);
		let t3 = ix_on(t1, t2);
		let t4 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t3, 64);
		let t5 = splat(x7);
		let t6 = clt_r(t5, t4);
		t1 = t1 & t6;
		if !any(&t1) { break; }
		let mut t7 = Z2;
		let t8 = shr64(x2, (x7 as u64) as u32);
		let t9 = splat(1u32);
		let t10 = lo(t8) & t9;
		let t11 = ne64(cat_w(t10, Z2), splat64(0u64));
		let t12 = t1 & !t11;
		let mut t13: R<2> = t11;
		if any(&t12) {
			let t14 = splat(x7);
			let t15 = iddd8c05f07b42186(l, lid0, t12, x0, x1b, x1i, t14);
			let t16 = !t15;
			t13 = bsl_r(t12, t16, t13);
		}
		let t17 = t1 & t13;
		if any(&t17) {
			t7 = t7 | t17;
		}
		let t18: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t1[r], live[r]), t7[r])));
		if any(&t18) {
			let t19 = splat(12u32);
			let t20 = ceq_r(x6, t19);
			let t21 = t18 & t20;
			{
				let t22 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t21, t22, res);
				live = live & !t21;
			}
			let t23: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t18[r], live[r]), t7[r])));
			if any(&t23) {
				let t24 = splat(114688u32);
				let t25 = x4 + t24;
				let t26 = t25 + x6;
				let t27 = splat((x7 as u8) as u32);
				let t28 = words2(t26);
				stj_u8(t23, t27, |j| (x3 as *mut u8).add(t28[j] as usize * 1));
				let t29 = x6;
				x6 = x6 - t23;
			}
		}
		let t30 = t1 & live;
		let t31 = x7;
		x7 = x7.wrapping_add(1u32);
		t1 = t1 & live;
	}
	if any(&live) {
		let t32 = splat(2u32);
		let t33 = clt_r(x6, t32);
		let t34 = live & t33;
		{
			let t35 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = bsl_r(t34, t35, res);
			live = live & !t34;
		}
		if any(&live) {
			let t36 = splat(1u32);
			x8 = R(core::array::from_fn(|r| vshlq_u32(t36[r], vreinterpretq_s32_u32(vandq_u32(x6[r], vdupq_n_u32(31))))));
			x9 = 0u32;
			let mut t37 = live;
			loop {
				let t38 = splat(x9);
				let t39 = clt_r(t38, x8);
				t37 = t37 & t39;
				if !any(&t37) { break; }
				let t40 = splat(24u32.wrapping_mul(x9));
				let t41 = x4 + t40;
				let t42 = splat64(18446744073709551615u64);
				let t43 = words2(t41);
				stj_u64(t37, t42, |j| (x3 as *mut u8).add(t43[j] as usize * 1));
				let t44 = t37 & live;
				let t45 = x9;
				x9 = x9.wrapping_add(1u32);
			}
			x10 = x2;
			let t46 = splat64(0u64);
			x11 = t46;
			x12 = splat64(65536u64);
			let t47 = i95cb9ef44901b168(l, lid0, live, x0, x1b, x1i, &mut x10, &mut x11, &mut x12);
			let t48 = !t47;
			let t49 = live & t48;
			{
				let t50 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = bsl_r(t49, t50, res);
				live = live & !t49;
			}
			if any(&live) {
				let t51: R<2>;
				let t52 = bits(&live);
				if t52.count_ones() <= 2 {
					let t53 = words2(x4);
					let t54 = words2(x6);
					let t55 = words4(x10);
					let mut t56 = [0u32; 8];
					let mut t57 = t52;
					while t57 != 0 {
						let j = t57.trailing_zeros() as usize;
						t57 &= t57 - 1;
						let t58 = if1cf36945f8fbd4c(l, lid0, splat(u32::MAX), x3, t53[j], t54[j], (t55[8 + j] as u64) << 32 | t55[j] as u64);
						t56[j] = t58;
					}
					t51 = regs2(t56);
				} else {
					t51 = i33edcec6add2c627(l, lid0, live, x3, x4, x6, x10);
				}
				x13 = t51;
				let t59 = splat(24u32);
				let t60 = t59 * x13;
				let t61 = x4 + t60;
				let t62 = words2(t61);
				stj_u64(live, x11, |j| (x3 as *mut u8).add(t62[j] as usize * 1));
				let t63 = t59 * x13;
				let t64 = x4 + t63;
				let t65 = splat(8u32);
				let t66 = t64 + t65;
				let t67 = words2(t66);
				stj_u64(live, x12, |j| (x3 as *mut u8).add(t67[j] as usize * 1));
				let t68 = t59 * x13;
				let t69 = x4 + t68;
				let t70 = splat(16u32);
				let t71 = t69 + t70;
				let t72 = words2(t71);
				stj_u64(live, x10, |j| (x3 as *mut u8).add(t72[j] as usize * 1));
				let t73 = splat(98304u32);
				let t74 = x4 + t73;
				let t75 = splat(4u32);
				let t76 = t75 * x13;
				let t77 = t74 + t76;
				let t78 = splat(4294967295u32);
				let t79 = words2(t77);
				stj_u32(live, t78, |j| (x3 as *mut u8).add(t79[j] as usize * 1));
				x14 = bsl_r(live, x13, x14);
				let mut t80 = live;
				loop {
					let t81 = clt_r(x14, x8);
					t80 = t80 & t81;
					if !any(&t80) { break; }
					let mut t82 = Z2;
					let t83 = t59 * x14;
					x15 = x4 + t83;
					let t84 = ix_on(t80, x15);
					x16 = ld_u64(x3 as *const u8, t84, 1);
					let t85 = eq64(x16, splat64(18446744073709551615u64));
					let t86 = t80 & t85;
					if any(&t86) {
						t82 = t82 | t86;
					}
					let t87: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t80[r], live[r]), t82[r])));
					if any(&t87) {
						let t88 = x15 + t65;
						let t89 = ix_on(t87, t88);
						x17 = ld_u64(x3 as *const u8, t89, 1);
						let t90 = x15 + t70;
						let t91 = ix_on(t87, t90);
						x18 = ld_u64(x3 as *const u8, t91, 1);
						x19 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						x20 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						x21 = 0u32;
						let mut t92 = t87;
						loop {
							let t93 = splat(x21);
							let t94 = clt_r(t93, x6);
							t92 = t92 & t94;
							if !any(&t92) { break; }
							let t95 = splat(114688u32);
							let t96 = x4 + t95;
							let t97 = splat(x21);
							let t98 = t96 + t97;
							let t99 = ix_on(t92, t98);
							x22 = ld_u8(x3 as *const u8, t99, 1);
							let t100: R<2> = R(core::array::from_fn(|r| vshlq_u32(x14[r], vnegq_s32(vdupq_n_s32((x21 & 31) as i32)))));
							let t101 = t100 & t36;
							let t102 = ceq_r(t101, t0);
							let t103: R<2> = lo(x22);
							let t104 = shrv64(x18, t103);
							let t105 = lo(t104) & t36;
							let t106 = eq64(cat_w(t105, Z2), splat64(0u64));
							let t107 = t102 & t106;
							let t108 = t92 & t107;
							let mut t109: R<2> = t107;
							if any(&t108) {
								let t110 = i5cd841a25b0b3aba(l, lid0, t108, x0, x1b, x1i, x22, x18);
								t109 = bsl_r(t108, t110, t109);
							}
							let t111 = t92 & t109;
							{
								let t112 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x19 = bsl_r(t111, t112, x19);
							}
							let t113 = t92 & live;
							let t114 = x21;
							x21 = x21.wrapping_add(1u32);
						}
						x23 = 0u32;
						let mut t115 = t87;
						loop {
							let t116 = splat(x23);
							let t117 = clt_r(t116, x6);
							t115 = t115 & t117;
							if !any(&t115) { break; }
							let mut t118 = Z2;
							let t119 = splat(114688u32);
							let t120 = x4 + t119;
							let t121 = splat(x23);
							let t122 = t120 + t121;
							let t123 = ix_on(t115, t122);
							x24 = ld_u8(x3 as *const u8, t123, 1);
							let t124: R<2> = R(core::array::from_fn(|r| vshlq_u32(x14[r], vnegq_s32(vdupq_n_s32((x23 & 31) as i32)))));
							let t125 = t124 & t36;
							let t126 = cne_r(t125, t0);
							let t127: R<2> = lo(x24);
							let t128 = shrv64(x18, t127);
							let t129 = lo(t128) & t36;
							let t130 = ne64(cat_w(t129, Z2), splat64(0u64));
							let t131 = t126 | t130;
							let t132 = t115 & t131;
							if any(&t132) {
								t118 = t118 | t132;
							}
							let t133: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t115[r], live[r]), t118[r])));
							if any(&t133) {
								let t134 = t133 & x19;
								let mut t135: R<2> = x19;
								if any(&t134) {
									let t136 = i5cd841a25b0b3aba(l, lid0, t134, x0, x1b, x1i, x24, x18);
									let t137 = !t136;
									t135 = bsl_r(t134, t137, t135);
								}
								let t138 = t133 & t135;
								if any(&t138) {
									t118 = t118 | t138;
								}
								let t139: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t133[r], live[r]), t118[r])));
								if any(&t139) {
									let t140 = i2061e4840c40a936(l, lid0, t139, x0, x1b, x1i, x24, x18, &mut x25);
									let t141 = cne_r(t140, t0);
									let t142 = t139 & t141;
									{
										let t143 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
										x20 = bsl_r(t142, t143, x20);
									}
								}
							}
							let t144 = t115 & live;
							let t145 = x23;
							x23 = x23.wrapping_add(1u32);
						}
						x26 = 0u32;
						let mut t146 = t87;
						loop {
							let t147 = splat(x26);
							let t148 = clt_r(t147, x6);
							t146 = t146 & t148;
							if !any(&t146) { break; }
							let mut t149 = Z2;
							let t150 = splat(114688u32);
							let t151 = x4 + t150;
							let t152 = splat(x26);
							let t153 = t151 + t152;
							let t154 = ix_on(t146, t153);
							x27 = ld_u8(x3 as *const u8, t154, 1);
							let t155: R<2> = R(core::array::from_fn(|r| vshlq_u32(x14[r], vnegq_s32(vdupq_n_s32((x26 & 31) as i32)))));
							let t156 = t155 & t36;
							let t157 = cne_r(t156, t0);
							let t158: R<2> = lo(x27);
							let t159 = shrv64(x18, t158);
							let t160 = lo(t159) & t36;
							let t161 = ne64(cat_w(t160, Z2), splat64(0u64));
							let t162 = t157 | t161;
							let t163 = t146 & t162;
							if any(&t163) {
								t149 = t149 | t163;
							}
							let t164: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t146[r], live[r]), t149[r])));
							if any(&t164) {
								let t165 = t164 & x19;
								let mut t166: R<2> = x19;
								if any(&t165) {
									let t167 = i5cd841a25b0b3aba(l, lid0, t165, x0, x1b, x1i, x27, x18);
									let t168 = !t167;
									t166 = bsl_r(t165, t168, t166);
								}
								let t169 = t164 & t166;
								if any(&t169) {
									t149 = t149 | t169;
								}
								let t170: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t164[r], live[r]), t149[r])));
								if any(&t170) {
									let t171 = t170 & x20;
									let mut t172: R<2> = x20;
									if any(&t171) {
										let t173 = i2061e4840c40a936(l, lid0, t171, x0, x1b, x1i, x27, x18, &mut x28);
										let t174 = ceq_r(t173, t0);
										t172 = bsl_r(t171, t174, t172);
									}
									let t175 = t170 & t172;
									if any(&t175) {
										t149 = t149 | t175;
									}
									let t176: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t170[r], live[r]), t149[r])));
									if any(&t176) {
										let t177 = ie9c0154efc03ee5d(l, lid0, t176, x0, x1b, x1i, x27, x18);
										let t178 = iota(0u32);
										let t179 = ix_on(t176, t178);
										let t180 = ld_u32((t177.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t179, 48);
										let t181 = ceq_r(t180, t0);
										let t182 = t176 & t181;
										{
											let t183 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
											res = bsl_r(t182, t183, res);
											live = live & !t182;
										}
										let t184: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t176[r], live[r]), t149[r])));
										if any(&t184) {
											let t185: R<4>;
											let t186 = bits(&t184);
											if t186.count_ones() <= 2 {
												let t187 = words4(x16);
												let t188 = words4(x17);
												let mut t189 = [0u32; 16];
												let mut t190 = t186;
												while t190 != 0 {
													let j = t190.trailing_zeros() as usize;
													t190 &= t190 - 1;
													let t191: *const u8 = ((t177.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
													let t192 = i43ec83f4a3e2ab28(l, lid0, splat(u32::MAX), t191, (t187[8 + j] as u64) << 32 | t187[j] as u64, (t188[8 + j] as u64) << 32 | t188[j] as u64);
													let t193: u64 = t192;
													t189[j] = t193 as u32;
													t189[8 + j] = (t193 >> 32) as u32;
												}
												t185 = regs4(t189);
											} else {
												t185 = i04604ba59332ca76(l, lid0, t184, t177.as_ptr() as *const u8, 0u32, x16, x17);
											}
											x30 = t185;
											let t194 = ix_on(t184, t178);
											let t195 = ld_u64((t177.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t194, 48);
											let t196: R<4>;
											let t197 = bits(&t184);
											if t197.count_ones() <= 2 {
												let t198 = words4(x17);
												let t199 = words4(t195);
												let mut t200 = [0u32; 16];
												let mut t201 = t197;
												while t201 != 0 {
													let j = t201.trailing_zeros() as usize;
													t201 &= t201 - 1;
													let t202 = ie070f1a2064cd147(l, lid0, splat(u32::MAX), (t198[8 + j] as u64) << 32 | t198[j] as u64, (t199[8 + j] as u64) << 32 | t199[j] as u64);
													let t203: u64 = t202;
													t200[j] = t203 as u32;
													t200[8 + j] = (t203 >> 32) as u32;
												}
												t196 = regs4(t200);
											} else {
												t196 = i6ed99ee7df14066b(l, lid0, t184, x17, t195);
											}
											x31 = t196;
											let t204: R<2> = lo(x27);
											let t205 = shlv64(splat64(1u64), t204);
											x32 = x18 | t205;
											let t206 = i95cb9ef44901b168(l, lid0, t184, x0, x1b, x1i, &mut x32, &mut x30, &mut x31);
											let t207 = !t206;
											let t208 = t184 & t207;
											{
												let t209 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
												res = bsl_r(t208, t209, res);
												live = live & !t208;
											}
											let t210: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t184[r], live[r]), t149[r])));
											if any(&t210) {
												let t211: R<2>;
												let t212 = bits(&t210);
												if t212.count_ones() <= 2 {
													let t213 = words2(x4);
													let t214 = words2(x6);
													let t215 = words4(x32);
													let mut t216 = [0u32; 8];
													let mut t217 = t212;
													while t217 != 0 {
														let j = t217.trailing_zeros() as usize;
														t217 &= t217 - 1;
														let t218 = if1cf36945f8fbd4c(l, lid0, splat(u32::MAX), x3, t213[j], t214[j], (t215[8 + j] as u64) << 32 | t215[j] as u64);
														t216[j] = t218;
													}
													t211 = regs2(t216);
												} else {
													t211 = i33edcec6add2c627(l, lid0, t210, x3, x4, x6, x32);
												}
												x33 = t211;
												let t219 = t59 * x33;
												x34 = x4 + t219;
												let t220 = ix_on(t210, x34);
												let t221 = ld_u64(x3 as *const u8, t220, 1);
												let t222 = lt64(x30, t221);
												let t223 = t210 & t222;
												{
													let t224 = words2(x34);
													stj_u64(t223, x30, |j| (x3 as *mut u8).add(t224[j] as usize * 1));
													let t225 = x34 + t65;
													let t226 = words2(t225);
													stj_u64(t223, x31, |j| (x3 as *mut u8).add(t226[j] as usize * 1));
													let t227 = x34 + t70;
													let t228 = words2(t227);
													stj_u64(t223, x32, |j| (x3 as *mut u8).add(t228[j] as usize * 1));
													let t229 = splat(x26.wrapping_shl(16u32 as u32));
													let t230 = x14 | t229;
													let t231 = x4 + t73;
													let t232 = t75 * x33;
													let t233 = t231 + t232;
													let t234 = words2(t233);
													stj_u32(t223, t230, |j| (x3 as *mut u8).add(t234[j] as usize * 1));
												}
											}
										}
									}
								}
							}
							let t235 = t146 & live;
							let t236 = x26;
							x26 = x26.wrapping_add(1u32);
							t146 = t146 & live;
						}
					}
					let t237 = t80 & live;
					let t238 = x14;
					x14 = x14 - t237;
					t80 = t80 & live;
				}
				if any(&live) {
					x35 = x8 - t36;
					let t239 = t59 * x35;
					let t240 = x4 + t239;
					let t241 = ix_on(live, t240);
					let t242 = ld_u64(x3 as *const u8, t241, 1);
					let t243 = eq64(t242, splat64(18446744073709551615u64));
					let t244 = live & t243;
					{
						let t245 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(t244, t245, res);
						live = live & !t244;
					}
					if any(&live) {
						x36 = bsl_r(live, t0, x36);
						x37 = bsl_r(live, x35, x37);
						let mut t246 = live;
						loop {
							let t247 = bits(&t246);
							if t247.count_ones() <= 2 {
								let mut t248 = t247;
								while t248 != 0 {
									let j = t248.trailing_zeros() as usize;
									t248 &= t248 - 1;
									let t249 = words2(x4);
									let mut x4_j: u32 = t249[j];
									let t250 = words2(x36);
									let mut x36_j: u32 = t250[j];
									let t251 = words2(x37);
									let mut x37_j: u32 = t251[j];
									loop {
										if !((x3.wrapping_add((x4_j.wrapping_add(98304u32).wrapping_add(4u32.wrapping_mul(x37_j)) as u64) as usize) as *const u32).read_unaligned() != 4294967295u32) { break; }
										let t252 = x36_j;
										x36_j = x36_j.wrapping_add(1u32);
										x37_j = (x3.wrapping_add((x4_j.wrapping_add(98304u32).wrapping_add(4u32.wrapping_mul(x37_j)) as u64) as usize) as *const u32).read_unaligned() & 65535u32;
									}
									let mut t253 = words2(x36);
									t253[j] = x36_j as u32;
									x36 = regs2(t253);
									let mut t254 = words2(x37);
									t254[j] = x37_j as u32;
									x37 = regs2(t254);
								}
								break;
							}
							let t255 = x4 + t73;
							let t256 = t75 * x37;
							let t257 = t255 + t256;
							let t258 = ix_on(t246, t257);
							let t259 = ld_u32(x3 as *const u8, t258, 1);
							let t260 = cne_r(t259, t78);
							t246 = t246 & t260;
							if !any(&t246) { break; }
							let t261 = x36;
							x36 = x36 - t246;
							let t262 = t246 & live;
							if any(&t262) {
								let t263 = x4 + t73;
								let t264 = t75 * x37;
								let t265 = t263 + t264;
								let t266 = ix_on(t262, t265);
								let t267 = ld_u32(x3 as *const u8, t266, 1);
								let t268 = splat(65535u32);
								x37 = t267 & t268;
							}
						}
						x38 = bsl_w(live, t46, x38);
						x39 = bsl_r(live, x36, x39);
						x40 = bsl_r(live, x35, x40);
						let mut t269 = live;
						loop {
							let t270 = x4 + t73;
							let t271 = t75 * x40;
							let t272 = t270 + t271;
							let t273 = ix_on(t269, t272);
							let t274 = ld_u32(x3 as *const u8, t273, 1);
							let t275 = cne_r(t274, t78);
							t269 = t269 & t275;
							if !any(&t269) { break; }
							let t276 = splat(114688u32);
							let t277 = x4 + t276;
							let t278 = x4 + t73;
							let t279 = t75 * x40;
							let t280 = t278 + t279;
							let t281 = ix_on(t269, t280);
							let t282 = ld_u32(x3 as *const u8, t281, 1);
							let t283: R<2> = R(core::array::from_fn(|r| vshlq_u32(t282[r], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))));
							let t284 = t277 + t283;
							let t285 = ix_on(t269, t284);
							x41 = ld_u8(x3 as *const u8, t285, 1);
							let t286 = x39 - t36;
							let t287 = x39;
							x39 = t286;
							let t288: R<2> = R(core::array::from_fn(|r| vandq_u32(x41[r], vdupq_n_u32(255))));
							let t289 = iota(x1i);
							let t290 = ix_on(t269, t289);
							let t291 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t290, 64);
							let t292 = t291 + t59;
							let t293 = t292 + x39;
							let t294 = words2(t293);
							stj_u8(t269, t288, |j| (x5 as *mut u8).add(t294[j] as usize * 1));
							let t295: R<2> = lo(x41);
							let t296 = shlv64(splat64(1u64), t295);
							let t297 = x38 | t296;
							x38 = bsl_w(t269, t297, x38);
							let t298 = t269 & live;
							if any(&t298) {
								let t299 = x4 + t73;
								let t300 = t75 * x40;
								let t301 = t299 + t300;
								let t302 = ix_on(t298, t301);
								let t303 = ld_u32(x3 as *const u8, t302, 1);
								let t304 = splat(65535u32);
								x40 = t303 & t304;
							}
						}
						x42 = bsl_r(live, x36, x42);
						x43 = 0u32;
						loop {
							if !(x43 < 64u32) { break; }
							let t305 = shr64(x38, (x43 as u64) as u32);
							let t306 = lo(t305) & t36;
							let t307 = eq64(cat_w(t306, Z2), splat64(0u64));
							let t308 = live & t307;
							if any(&t308) {
								let t309 = iota(x1i);
								let t310 = ix_on(t308, t309);
								let t311 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t310, 64);
								let t312 = t311 + t59;
								let t313 = t312 + x42;
								let t314 = splat((x43 as u8) as u32);
								let t315 = words2(t313);
								stj_u8(t308, t314, |j| (x5 as *mut u8).add(t315[j] as usize * 1));
								let t316 = x42;
								x42 = x42 - t308;
							}
							let t317 = x43;
							x43 = x43.wrapping_add(1u32);
						}
						let t318 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						res = bsl_r(live, t318, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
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

/// `wv_px_chain`.
pub(super) unsafe fn ifc2dc792248371e5(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = (x0.wrapping_add(520usize) as *const u32).read_unaligned();
	let t0: u32;
	if ((x1) < (x2)) {
		t0 = id0261111f972eda2(l, lid0, live, x0, 520u32, x1);
	} else {
		t0 = id0261111f972eda2(l, lid0, live, x0, 528u32, x1.wrapping_sub(x2));
	}
	res = t0;
	return res;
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

/// `k0_pass_stmts_inner`.
pub(super) unsafe fn ifc61fb0af1d64c15(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: *const u8 = core::ptr::null();
	let mut x16: *const u8 = core::ptr::null();
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
	let mut x19: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x24: u32 = 0;
	let mut x25: u32 = 0;
	let [mut x20, mut x26, mut x27_0, mut x27_4] = [Z2; 4];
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
	x15 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x16 = ib13af61765e5a2b3(l, lid0, splat(u32::MAX), arg0, arg2);
	x17 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x18 = i6416d751ff0676a5(l, lid0, splat(u32::MAX), x16);
	x19 = i9df818d002f3de21(l, lid0, splat(u32::MAX), x15, x18);
	let t15 = i70452d9e111f4238(l, lid0, splat(u32::MAX), x18);
	let t16: u32;
	if ((x19) > (0u32)) {
		t16 = x19;
	} else {
		t16 = 1u32;
	}
	let t17 = i8e0c80718530827d(l, lid0, splat(u32::MAX), arg5, 2u32, t15.wrapping_add(44u32.wrapping_mul(t16)) as u64);
	if !(t17) {
		return;
	}
	let t18 = Z2;
	x20 = t18;
	x21 = 0u32;
	loop {
		if !(x21 < x13) { break; }
		let t19 = splat((x15.wrapping_add((420u32.wrapping_add(4u32.wrapping_mul(x21)) as u64) as usize) as *const u32).read_unaligned());
		x20 = x20 + t19;
		let t20 = x21;
		x21 = x21.wrapping_add(1u32);
	}
	let t21 = ib28306d6ee9446db(l, lid0, arg0, x16, x17, x13);
	x23 = i7e1e5d25ad7f6620(l, lid0, arg0, x16, x13);
	x24 = 0u32;
	loop {
		if !(x24 < x23) { break; }
		x25 = x9.wrapping_add(x24);
		let t22 = iota(x25);
		let t23 = splat(x23);
		let t24 = clt_r(t22, t23);
		let mut t25: R<2> = t24;
		if any(&t24) {
			let t26: R<2>;
			let t27 = bits(&t24);
			if t27.count_ones() <= 2 {
				let mut t28 = [0u32; 8];
				let mut t29 = t27;
				while t29 != 0 {
					let j = t29.trailing_zeros() as usize;
					t29 &= t29 - 1;
					let t30 = iec229073dafd6695(l, lid0, t21.as_ptr(), x25.wrapping_add(j as u32));
					t28[j] = vgetq_lane_u32::<0>(t30[0]);
				}
				t26 = regs2(t28);
			} else {
				t26 = i741d2d3e57ad0b95(l, lid0, t24, t21.as_ptr(), x25);
			}
			t25 = bsl_r(t24, t26, t25);
		}
		x26 = t25;
		let mut t31 = Z2;
		let t32 = !x26;
		{
			let t33 = splat(1u32);
			t31 = bsl_r(x26, t33, t31);
		}
		{
			t31 = bsl_r(t32, t18, t31);
		}
		let t34 = i0f499d605d2cc203(l, lid0, splat(u32::MAX), t31, x9, x10, arg8);
		let t35 = iota(0u32);
		x27_0 = ld_u32((t34.as_ptr() as *const u8) as *const u8, t35, 8);
		x27_4 = ld_u32((t34.as_ptr() as *const u8).wrapping_add(4) as *const u8, t35, 8);
		{
			let t36: R<2>;
			let t37 = bits(&x26);
			if t37.count_ones() <= 2 {
				let mut t38 = [0u32; 8];
				let mut t39 = t37;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = i70452d9e111f4238(l, lid0, splat(u32::MAX), x18);
					t38[j] = t40;
				}
				t36 = regs2(t38);
			} else {
				let t41 = i70452d9e111f4238(l, lid0, x26, x18);
				t36 = splat(t41);
			}
			let t42: R<2>;
			let t43 = bits(&x26);
			if t43.count_ones() <= 2 {
				let mut t44 = [0u32; 8];
				let mut t45 = t43;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46 = i9df818d002f3de21(l, lid0, splat(u32::MAX), x15, x18);
					t44[j] = t46;
				}
				t42 = regs2(t44);
			} else {
				let t47 = i9df818d002f3de21(l, lid0, x26, x15, x18);
				t42 = splat(t47);
			}
			let t48 = splat(36u32);
			let t49 = t48 * t42;
			let t50 = t36 + t49;
			let t51 = x20 + x27_0;
			let t52 = splat(2u32);
			let t53 = t52 * t51;
			let t54 = t53 + t18;
			let t55 = splat(4u32);
			let t56 = t55 * t54;
			let t57 = t50 + t56;
			let t58 = splat(x13);
			let t59 = words2(t57);
			stj_u32(x26, t58, |j| (x15 as *mut u8).add(t59[j] as usize * 1));
			let t60: R<2>;
			let t61 = bits(&x26);
			if t61.count_ones() <= 2 {
				let mut t62 = [0u32; 8];
				let mut t63 = t61;
				while t63 != 0 {
					let j = t63.trailing_zeros() as usize;
					t63 &= t63 - 1;
					let t64 = i70452d9e111f4238(l, lid0, splat(u32::MAX), x18);
					t62[j] = t64;
				}
				t60 = regs2(t62);
			} else {
				let t65 = i70452d9e111f4238(l, lid0, x26, x18);
				t60 = splat(t65);
			}
			let t66: R<2>;
			let t67 = bits(&x26);
			if t67.count_ones() <= 2 {
				let mut t68 = [0u32; 8];
				let mut t69 = t67;
				while t69 != 0 {
					let j = t69.trailing_zeros() as usize;
					t69 &= t69 - 1;
					let t70 = i9df818d002f3de21(l, lid0, splat(u32::MAX), x15, x18);
					t68[j] = t70;
				}
				t66 = regs2(t68);
			} else {
				let t71 = i9df818d002f3de21(l, lid0, x26, x15, x18);
				t66 = splat(t71);
			}
			let t72 = t48 * t66;
			let t73 = t60 + t72;
			let t74 = x20 + x27_0;
			let t75 = t52 * t74;
			let t76 = splat(1u32);
			let t77 = t75 + t76;
			let t78 = t55 * t77;
			let t79 = t73 + t78;
			let t80 = words2(t79);
			stj_u32(x26, t22, |j| (x15 as *mut u8).add(t80[j] as usize * 1));
		}
		x20 = x20 + x27_4;
		x24 = x24.wrapping_add(x10);
	}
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

/// `ch_item_reads`.
pub(super) unsafe fn ifdb6d66a478e3793(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> bool {
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	x4 = (x0.wrapping_add((x1.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((2592u32.wrapping_add(16u32.wrapping_mul(x2)) as u64) as usize) as *const u32).read_unaligned())) as u64) as usize) as *const u32).read_unaligned();
	x5 = x4.wrapping_add(48u32);
	x6 = 0u32;
	x7 = (x0.wrapping_add((x4.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	't0: loop {
		if !(x6 < x7) { break; }
		let mut t1: bool = (x0.wrapping_add((x5.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned() == x3;
		if t1 {
			t1 = ((x0.wrapping_add((x5.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() & 255u32) == 255u32;
		}
		if t1 {
			res = 1i32 != 0;
			return res;
		}
		x5 = x5.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul((x0.wrapping_add((x5.wrapping_add(8u32) as u64) as usize) as *const u32).read_unaligned()))));
		let t2 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = 0i32 != 0;
	return res;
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

/// `fx_runs`.
pub(super) unsafe fn ifdd55757cc152651(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1b: *const u8, x1i: u32, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 120);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x1b.wrapping_add(32u64 as usize) as *const u8, t3, 120);
	let t5 = t4 + x2;
	let t6: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t5[r])));
	let t7: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t5[r])));
	let t8 = cat_w(t6, t7);
	let t9 = t2 + t8;
	let t10 = lda_u32(t9, live);
	res = ie202a0027e2fa3ee(l, lid0, live, x0, t10);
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

/// `phase_enc`.
pub(super) unsafe fn ife4644190d1ddb81(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: u32) {
	let mut x9: [R<4>; 6] = [Z4; 6];
	let mut x10: [R<4>; 6] = [Z4; 6];
	let mut x11: [R<4>; 6] = [Z4; 6];
	let mut x12: [R<4>; 6] = [Z4; 6];
	let mut x13: [R<4>; 6] = [Z4; 6];
	let mut x14: [R<4>; 6] = [Z4; 6];
	let mut x16: [R<4>; 6] = [Z4; 6];
	let mut x15: [R<4>; 6] = [Z4; 6];
	let mut x17: [R<4>; 6] = [Z4; 6];
	let mut x18: [R<2>; 6] = [Z2; 6];
	let mut x5: u32 = 0;
	let mut x27: u32 = 0;
	let mut x32: u32 = 0;
	let mut x34: u32 = 0;
	let mut x37: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x6, mut x7, mut x8, mut x23, mut x24, mut x28, mut x38] = [Z2; 10];
	let [mut x19, mut x20, mut x21, mut x22, mut x25, mut x26, mut x29, mut x30, mut x31, mut x33, mut x35_0, mut x36_0, mut x35_8, mut x36_8] = [Z4; 14];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(88u64 as usize) as *const u8, t1, 192);
	let t3 = iota(x1);
	let mut t4x = [0u32; 8];
	let mut t4y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t4x.as_mut_ptr().add(4 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(4 * r), t2[r]); }
	for j in 0..8 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	x2 = R([vld1q_u32(t4x.as_ptr().add(0)), vld1q_u32(t4x.as_ptr().add(4))]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(88u64 as usize) as *const u8, t5, 192);
	let mut t7x = [0u32; 8];
	let mut t7y = [0u32; 8];
	for r in 0..2 { vst1q_u32(t7x.as_mut_ptr().add(4 * r), t3[r]); vst1q_u32(t7y.as_mut_ptr().add(4 * r), t6[r]); }
	for j in 0..8 { t7x[j] = (t7x[j] as u32).checked_rem(t7y[j] as u32).unwrap_or(0) as u32; }
	x3 = R([vld1q_u32(t7x.as_ptr().add(0)), vld1q_u32(t7x.as_ptr().add(4))]);
	let t8 = ix_on(live, t0);
	let t9 = ld_u64(x0b.wrapping_add(32u64 as usize).wrapping_add(16u64 as usize) as *const u8, t8, 192);
	x4 = ia65966b9b312e88a(l, lid0, live, x0b.wrapping_add(80u64 as usize), x0i, t9, x2);
	let t10 = Z2;
	let t11 = ceq_r(x4, t10);
	let t12 = live & t11;
	{
		live = live & !t12;
	}
	if any(&live) {
		let t13 = ix_on(live, t0);
		let t14 = ld_u32(x0b.wrapping_add(80u64 as usize).wrapping_add(72u64 as usize) as *const u8, t13, 192);
		let t15 = splat(2u32);
		let t16 = ceq_r(t14, t15);
		let mut t17 = Z2;
		let t18 = live & t16;
		let t19 = live & !t16;
		{
			let t20 = splat(128u32);
			let t21 = x3 * t20;
			let t22: R<2> = R(core::array::from_fn(|r| vshlq_u32(t21[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
			t17 = bsl_r(t18, t22, t17);
		}
		{
			t17 = bsl_r(t19, t10, t17);
		}
		let t23 = if0f246f94cd13376(l, lid0, live, x0b.wrapping_add(80u64 as usize), x0i, x2, t10, t17);
		let t24 = splat(128u32);
		let t25 = x3 * t24;
		let t26 = iota(0u32);
		let t27 = ix_on(live, t26);
		let t28 = ld_u32((t23.as_ptr() as *const u8).wrapping_add(16u64 as usize) as *const u8, t27, 32);
		x6 = t25 - t28;
		let t29 = ix_on(live, t26);
		let t30 = ld_u32((t23.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t29, 32);
		let t31 = x6 + t24;
		x7 = i3fbb7c903d16894b(l, lid0, live, t30, t31);
		let t32 = splat(6u32);
		x8 = ceq_r(x4, t32);
		x19 = i35d9cab48509a4d3(l, lid0, live, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t10);
		x20 = i0881f5d584297174(l, lid0, live, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t10, x8);
		let t33 = ix_on(live, t26);
		let t34 = ld_u32((t23.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t33, 32);
		let t35 = splat(1u32);
		let t36 = t34 - t35;
		x21 = i35d9cab48509a4d3(l, lid0, live, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t36);
		let t37 = ix_on(live, t26);
		let t38 = ld_u32((t23.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t37, 32);
		let t39 = t38 - t35;
		x22 = i0881f5d584297174(l, lid0, live, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t39, x8);
		x23 = cgt_r(x6, t10);
		x24 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		let mut t40 = Z4;
		let t41 = live & x23;
		let t42 = live & !x23;
		if any(&t41) {
			let t43 = x6 - t35;
			let t44 = i35d9cab48509a4d3(l, lid0, t41, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t43);
			t40 = bsl_w(t41, t44, t40);
		}
		{
			let t45 = splat64(0i64 as u64);
			t40 = bsl_w(t42, t45, t40);
		}
		x25 = t40;
		let mut t46 = Z4;
		let t47 = live & x23;
		let t48 = live & !x23;
		if any(&t47) {
			let t49 = x6 - t35;
			let t50 = i0881f5d584297174(l, lid0, t47, x0b, x0i, t23.as_ptr() as *const u8, 0u32, t49, x8);
			t46 = bsl_w(t47, t50, t46);
		}
		{
			let t51 = splat64(0i64 as u64);
			t46 = bsl_w(t48, t51, t46);
		}
		x26 = t46;
		x27 = 0u32;
		let mut t52 = live;
		loop {
			let t53 = splat(x27);
			let t54 = clt_r(t53, x4);
			t52 = t52 & t54;
			if !any(&t52) { break; }
			let t55: R<4>;
			let t56 = bits(&t52);
			if t56.count_ones() <= 2 {
				let t57 = words4(x19);
				let t58 = words4(x20);
				let mut t59 = [0u32; 16];
				let mut t60 = t56;
				while t60 != 0 {
					let j = t60.trailing_zeros() as usize;
					t60 &= t60 - 1;
					let t61 = i71d15240d8745ba2(l, lid0, splat(u32::MAX), x27, ((t57[8 + j] as u64) << 32 | t57[j] as u64) as i64, ((t58[8 + j] as u64) << 32 | t58[j] as u64) as i64);
					let t62: u64 = t61 as u64;
					t59[j] = t62 as u32;
					t59[8 + j] = (t62 >> 32) as u32;
				}
				t55 = regs4(t59);
			} else {
				let t63 = splat(x27);
				t55 = i442736a7501b38d7(l, lid0, t52, t63, x19, x20);
			}
			let t64 = x27 as usize;
			x9[t64] = bsl_w(t52, t55, x9[t64]);
			let t65 = x27 as usize;
			let t66: R<4>;
			let t67 = bits(&t52);
			if t67.count_ones() <= 2 {
				let t68 = words4(x21);
				let t69 = words4(x22);
				let mut t70 = [0u32; 16];
				let mut t71 = t67;
				while t71 != 0 {
					let j = t71.trailing_zeros() as usize;
					t71 &= t71 - 1;
					let t72 = i71d15240d8745ba2(l, lid0, splat(u32::MAX), x27, ((t68[8 + j] as u64) << 32 | t68[j] as u64) as i64, ((t69[8 + j] as u64) << 32 | t69[j] as u64) as i64);
					let t73: u64 = t72 as u64;
					t70[j] = t73 as u32;
					t70[8 + j] = (t73 >> 32) as u32;
				}
				t66 = regs4(t70);
			} else {
				let t74 = splat(x27);
				t66 = i442736a7501b38d7(l, lid0, t52, t74, x21, x22);
			}
			let t75 = ix_on(t52, t26);
			let t76 = ld_u32((t23.as_ptr() as *const u8).wrapping_add(20u64 as usize) as *const u8, t75, 32);
			let t77: R<4>;
			let t78 = bits(&t52);
			if t78.count_ones() <= 2 {
				let t79 = words4(x9[t65]);
				let t80 = words4(t66);
				let t81 = words2(t76);
				let mut t82 = [0u32; 16];
				let mut t83 = t78;
				while t83 != 0 {
					let j = t83.trailing_zeros() as usize;
					t83 &= t83 - 1;
					let t84 = ibd7d757c3beef502(l, lid0, splat(u32::MAX), ((t79[8 + j] as u64) << 32 | t79[j] as u64) as i64, ((t80[8 + j] as u64) << 32 | t80[j] as u64) as i64, t81[j]);
					let t85: u64 = t84 as u64;
					t82[j] = t85 as u32;
					t82[8 + j] = (t85 >> 32) as u32;
				}
				t77 = regs4(t82);
			} else {
				t77 = ib8bc61976d86f639(l, lid0, t52, x9[t65], t66, t76);
			}
			let t86 = x27 as usize;
			x10[t86] = bsl_w(t52, t77, x10[t86]);
			let t87 = x27 as usize;
			let t88 = splat64(9223372036854775807i64 as u64);
			x11[t87] = bsl_w(t52, t88, x11[t87]);
			let t89 = x27 as usize;
			let t90 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
			x12[t89] = bsl_w(t52, t90, x12[t89]);
			let t91: R<4>;
			let t92 = bits(&t52);
			if t92.count_ones() <= 2 {
				let t93 = words4(x25);
				let t94 = words4(x26);
				let mut t95 = [0u32; 16];
				let mut t96 = t92;
				while t96 != 0 {
					let j = t96.trailing_zeros() as usize;
					t96 &= t96 - 1;
					let t97 = i71d15240d8745ba2(l, lid0, splat(u32::MAX), x27, ((t93[8 + j] as u64) << 32 | t93[j] as u64) as i64, ((t94[8 + j] as u64) << 32 | t94[j] as u64) as i64);
					let t98: u64 = t97 as u64;
					t95[j] = t98 as u32;
					t95[8 + j] = (t98 >> 32) as u32;
				}
				t91 = regs4(t95);
			} else {
				let t99 = splat(x27);
				t91 = i442736a7501b38d7(l, lid0, t52, t99, x25, x26);
			}
			let t100 = x27 as usize;
			x13[t100] = bsl_w(t52, t91, x13[t100]);
			let t101 = x27 as usize;
			let t102 = splat64(!0u64);
			x14[t101] = bsl_w(t52, t102, x14[t101]);
			let t103 = x27 as usize;
			let t104 = splat64(9223372036854775807i64 as u64);
			x16[t103] = bsl_w(t52, t104, x16[t103]);
			let t105 = x27 as usize;
			let t106 = splat64(0u64);
			x15[t105] = bsl_w(t52, t106, x15[t105]);
			let t107 = x27 as usize;
			let t108 = splat64((-9223372036854775807i64).wrapping_sub(1i64) as u64);
			x17[t107] = bsl_w(t52, t108, x17[t107]);
			let t109 = x27 as usize;
			x18[t109] = bsl_r(t52, t10, x18[t109]);
			let t110 = t52 & live;
			let t111 = x27;
			x27 = x27.wrapping_add(1u32);
		}
		x28 = x6;
		let mut t112 = live;
		loop {
			let t113 = clt_r(x28, x7);
			t112 = t112 & t113;
			if !any(&t112) { break; }
			x29 = i35d9cab48509a4d3(l, lid0, t112, x0b, x0i, t23.as_ptr() as *const u8, 0u32, x28);
			x30 = i0881f5d584297174(l, lid0, t112, x0b, x0i, t23.as_ptr() as *const u8, 0u32, x28, x8);
			x31 = x29 - x30;
			let t114 = x29 ^ x30;
			let t115 = x29 ^ x31;
			let t116 = t114 & t115;
			let t117 = lt64s(t116, splat64(0i64 as u64));
			let t118 = x8 & t117;
			let t119 = x24 | t118;
			x24 = bsl_r(t112, t119, x24);
			x32 = 0u32;
			let mut t120 = t112;
			loop {
				let t121 = splat(x32);
				let t122 = clt_r(t121, x4);
				t120 = t120 & t122;
				if !any(&t120) { break; }
				let t123: R<4>;
				let t124 = bits(&t120);
				if t124.count_ones() <= 2 {
					let t125 = words4(x29);
					let t126 = words4(x30);
					let mut t127 = [0u32; 16];
					let mut t128 = t124;
					while t128 != 0 {
						let j = t128.trailing_zeros() as usize;
						t128 &= t128 - 1;
						let t129 = i71d15240d8745ba2(l, lid0, splat(u32::MAX), x32, ((t125[8 + j] as u64) << 32 | t125[j] as u64) as i64, ((t126[8 + j] as u64) << 32 | t126[j] as u64) as i64);
						let t130: u64 = t129 as u64;
						t127[j] = t130 as u32;
						t127[8 + j] = (t130 >> 32) as u32;
					}
					t123 = regs4(t127);
				} else {
					let t131 = splat(x32);
					t123 = i442736a7501b38d7(l, lid0, t120, t131, x29, x30);
				}
				x33 = t123;
				let t132 = x32 as usize;
				let t133 = lt64s(x33, x11[t132]);
				let mut t134 = Z4;
				let t135 = t120 & t133;
				let t136 = t120 & !t133;
				{
					t134 = bsl_w(t135, x33, t134);
				}
				{
					let t137 = x32 as usize;
					t134 = bsl_w(t136, x11[t137], t134);
				}
				let t138 = x32 as usize;
				x11[t138] = bsl_w(t120, t134, x11[t138]);
				let t139 = x32 as usize;
				let t140 = lt64s(x12[t139], x33);
				let mut t141 = Z4;
				let t142 = t120 & t140;
				let t143 = t120 & !t140;
				{
					t141 = bsl_w(t142, x33, t141);
				}
				{
					let t144 = x32 as usize;
					t141 = bsl_w(t143, x12[t144], t141);
				}
				let t145 = x32 as usize;
				x12[t145] = bsl_w(t120, t141, x12[t145]);
				let t146 = x32 as usize;
				let t147 = !x23;
				let t148 = t120 & !t147;
				let mut t149: R<2> = t147;
				if any(&t148) {
					let t150 = x32 as usize;
					let t151 = ne64(x33, x13[t150]);
					t149 = bsl_r(t148, t151, t149);
				}
				let mut t152 = Z2;
				let t153 = t120 & t149;
				let t154 = t120 & !t149;
				{
					t152 = bsl_r(t153, t35, t152);
				}
				{
					t152 = bsl_r(t154, t10, t152);
				}
				let t155 = x18[t146] + t152;
				x18[t146] = bsl_r(t120, t155, x18[t146]);
				let t156 = x32 as usize;
				x13[t156] = bsl_w(t120, x33, x13[t156]);
				let t157 = x32 as usize;
				let t158 = x32 as usize;
				let t159 = i3d2399c3f172273a(l, lid0, t120, x33, x9[t157], x28, x10[t158]);
				let t160 = x32 as usize;
				x35_0 = x14[t160];
				let t161 = x32 as usize;
				x35_8 = x16[t161];
				let t162 = x32 as usize;
				x36_0 = x15[t162];
				let t163 = x32 as usize;
				x36_8 = x17[t163];
				let mut t164 = [[0u8; 16]; 8];
				let t165 = words4(x35_0);
				let t166 = words4(x35_8);
				for j in 0..8 { (t164[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t165[8 + j] as u64) << 32 | t165[j] as u64); (t164[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t166[8 + j] as u64) << 32 | t166[j] as u64) as i64); }
				let t167 = ied962f397d2749ce(l, lid0, t120, t164.as_ptr() as *const u8, 0u32, t159.as_ptr() as *const u8, 0u32);
				let t168 = ix_on(t120, t26);
				x35_0 = ld_u64((t167.as_ptr() as *const u8) as *const u8, t168, 16);
				let t169 = ix_on(t120, t26);
				x35_8 = ld_u64((t167.as_ptr() as *const u8).wrapping_add(8) as *const u8, t169, 16);
				let mut t170 = [[0u8; 16]; 8];
				let t171 = words4(x36_0);
				let t172 = words4(x36_8);
				for j in 0..8 { (t170[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t171[8 + j] as u64) << 32 | t171[j] as u64); (t170[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t172[8 + j] as u64) << 32 | t172[j] as u64) as i64); }
				let t173 = i70098e6a60d7e9a0(l, lid0, t120, t170.as_ptr() as *const u8, 0u32, t159.as_ptr() as *const u8, 0u32);
				let t174 = ix_on(t120, t26);
				x36_0 = ld_u64((t173.as_ptr() as *const u8) as *const u8, t174, 16);
				let t175 = ix_on(t120, t26);
				x36_8 = ld_u64((t173.as_ptr() as *const u8).wrapping_add(8) as *const u8, t175, 16);
				let t176 = x32 as usize;
				x14[t176] = bsl_w(t120, x35_0, x14[t176]);
				let t177 = x32 as usize;
				x16[t177] = bsl_w(t120, x35_8, x16[t177]);
				let t178 = x32 as usize;
				x15[t178] = bsl_w(t120, x36_0, x15[t178]);
				let t179 = x32 as usize;
				x17[t179] = bsl_w(t120, x36_8, x17[t179]);
				let t180 = t120 & live;
				let t181 = x32;
				x32 = x32.wrapping_add(1u32);
			}
			x23 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			let t182 = t112 & live;
			let t183 = x28 + t35;
			let t184 = x28;
			x28 = t183;
		}
		x37 = 0u32;
		let mut t185 = live;
		loop {
			let t186 = splat(x37);
			let t187 = clt_r(t186, x4);
			t185 = t185 & t187;
			if !any(&t185) { break; }
			let t188: R<2>;
			let t189 = bits(&t185);
			if t189.count_ones() <= 2 {
				let t190 = words2(x2);
				let t191 = words2(x3);
				let mut t192 = [0u32; 8];
				let mut t193 = t189;
				while t193 != 0 {
					let j = t193.trailing_zeros() as usize;
					t193 &= t193 - 1;
					let t194: *const u8 = (x0b.wrapping_add(80u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(192));
					let t195 = i4fb2673becf516c2(l, lid0, splat(u32::MAX), t194, t190[j], t191[j], x37);
					t192[j] = t195;
				}
				t188 = regs2(t192);
			} else {
				let t196 = splat(x37);
				t188 = i4bda9d76e9432d3a(l, lid0, t185, x0b.wrapping_add(80u64 as usize), x0i, x2, x3, t196);
			}
			x38 = t188;
			let t197 = x37 as usize;
			let t198 = ix_on(t185, t0);
			let t199 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t198, 192);
			let t200: R<2> = lo(x38);
			let t201 = t199 + cat_w(t200, Z2);
			sta_u64(t201, t185, x11[t197]);
			let t202 = x37 as usize;
			let t203 = ix_on(t185, t0);
			let t204 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t203, 192);
			let t205 = splat(8u32);
			let t206 = x38 + t205;
			let t207: R<2> = lo(t206);
			let t208 = t204 + cat_w(t207, Z2);
			sta_u64(t208, t185, x12[t202]);
			let t209 = x37 as usize;
			let t210 = ix_on(t185, t0);
			let t211 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t210, 192);
			let t212 = splat(16u32);
			let t213 = x38 + t212;
			let t214: R<2> = lo(t213);
			let t215 = t211 + cat_w(t214, Z2);
			sta_u64(t215, t185, x14[t209]);
			let t216 = x37 as usize;
			let t217 = ix_on(t185, t0);
			let t218 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t217, 192);
			let t219 = splat(24u32);
			let t220 = x38 + t219;
			let t221: R<2> = lo(t220);
			let t222 = t218 + cat_w(t221, Z2);
			sta_u64(t222, t185, x16[t216]);
			let t223 = x37 as usize;
			let t224 = ix_on(t185, t0);
			let t225 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t224, 192);
			let t226 = splat(32u32);
			let t227 = x38 + t226;
			let t228: R<2> = lo(t227);
			let t229 = t225 + cat_w(t228, Z2);
			sta_u64(t229, t185, x15[t223]);
			let t230 = x37 as usize;
			let t231 = ix_on(t185, t0);
			let t232 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t231, 192);
			let t233 = splat(40u32);
			let t234 = x38 + t233;
			let t235: R<2> = lo(t234);
			let t236 = t232 + cat_w(t235, Z2);
			sta_u64(t236, t185, x17[t230]);
			let t237 = x37 as usize;
			let t238: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x37 == 0u32 { u32::MAX } else { 0 }), x24[r])));
			let mut t239 = Z2;
			let t240 = t185 & t238;
			let t241 = t185 & !t238;
			{
				let t242 = splat(65536u32);
				t239 = bsl_r(t240, t242, t239);
			}
			{
				t239 = bsl_r(t241, t10, t239);
			}
			let t243 = x18[t237] | t239;
			let t244 = ix_on(t185, t0);
			let t245 = ld_u64(x0b.wrapping_add(80u64 as usize) as *const u8, t244, 192);
			let t246 = splat(56u32);
			let t247 = x38 + t246;
			let t248: R<2> = lo(t247);
			let t249 = t245 + cat_w(t248, Z2);
			sta_u32(t249, t185, t243);
			let t250 = t185 & live;
			let t251 = x37;
			x37 = x37.wrapping_add(1u32);
		}
	}
}

/// `kept_of`.
pub(super) unsafe fn ife617ff503668fa5(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: R<4>, x5: R<2>, x6: *const u8, x7: R<2>, x8: *const u8, x9: R<2>, x10: u32) -> R<2> {
    let a0: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut x11 = [[0u8; 200]; 8];
	let mut x14: u32 = 0;
	let [mut x12, mut x13] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(arg0 as usize as u64);
	let t1 = splat(a0);
	let t2 = i851e628b688fdd07(l, lid0, live, t0, t1, x2, x4);
	let t3 = words2(live);
	for j in 0..8 { if t3[j] != 0 { core::ptr::copy(((t2.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x11.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
	x12 = Z2;
	x13 = ia1e5bde1aff41bb7(l, lid0, live, x11.as_mut_ptr() as *const u8, 0u32);
	let mut t4 = live;
	loop {
		let t5 = splat(4294967295u32);
		let t6 = cne_r(x13, t5);
		t4 = t4 & t6;
		if !any(&t4) { break; }
		let mut t7 = Z2;
		let t8 = i2c88893302ea3fb6(l, lid0, t4, arg0, x1, x13);
		let t9 = !t8;
		let t10 = t4 & t9;
		if any(&t10) {
			t7 = t7 | t10;
		}
		let t11: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t4[r], live[r]), t7[r])));
		if any(&t11) {
			if ((x6) != (((0u64) as u64 as usize as *const u8))) {
				x14 = 0u32;
				loop {
					if !(x14 < x3) { break; }
					let t12 = x7 + x12;
					let t13 = splat64(arg0 as usize as u64);
					let t14 = splat(x14);
					let t15 = i84e7ce2ad4dc3766(l, lid0, t11, t13, t1, x13, t14);
					let t16 = bits(&t11);
					if t16.count_ones() <= 2 {
						let t17 = words2(t12);
						let t18 = words4(t15);
						let mut t19 = t16;
						while t19 != 0 {
							let j = t19.trailing_zeros() as usize;
							t19 &= t19 - 1;
							ia8276a87e970ddf6(l, lid0, splat(u32::MAX), x6, t17[j], x14, ((t18[8 + j] as u64) << 32 | t18[j] as u64) as i64);
						}
					} else {
						let t20 = splat64(x6 as usize as u64);
						let t21 = splat(x14);
						i82f47eb9807485e2(l, lid0, t11, t20, t12, t21, t15);
					}
					let t22 = x14;
					x14 = x14.wrapping_add(1u32);
				}
				let t23 = x7 + x12;
				let t24 = splat64(x6 as usize as u64);
				ic32ca02fe5bc3792(l, lid0, t11, t24, t23, x5);
			}
			let t25 = splat(x10);
			let t26 = ceq_r(x5, t25);
			let t27: R<2> = R(core::array::from_fn(|r| vandq_u32(vdupq_n_u32(if x8 != (0u64 as u64 as usize as *const u8) { u32::MAX } else { 0 }), t26[r])));
			let t28 = t11 & t27;
			{
				let t29 = x9 + x12;
				let t30 = bits(&t28);
				if t30.count_ones() <= 2 {
					let t31 = words2(t29);
					let t32 = words4(x4);
					let mut t33 = t30;
					while t33 != 0 {
						let j = t33.trailing_zeros() as usize;
						t33 &= t33 - 1;
						i48e67b186993ebd1(l, lid0, splat(u32::MAX), x8, t31[j], ((t32[8 + j] as u64) << 32 | t32[j] as u64) as i64);
					}
				} else {
					i4ffaa5eee5fc2c74(l, lid0, t28, x8, t29, x4);
				}
			}
			let t34 = x12;
			x12 = x12 - t11;
		}
		let t35 = t4 & live;
		let t36 = ia1e5bde1aff41bb7(l, lid0, t35, x11.as_mut_ptr() as *const u8, 0u32);
		x13 = bsl_r(t35, t36, x13);
	}
	res = x12;
	return res;
}

/// `k0_pass_place_items_n`.
pub(super) unsafe fn ife6d16f2ab6a1b66(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: *const u8 = core::ptr::null();
	let mut x7: *const u8 = core::ptr::null();
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x6 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x7 = ib13af61765e5a2b3(l, lid0, live, arg0, x2);
	x8 = if760e5411abc21d8(l, lid0, live, arg0, (x1.wrapping_add(14u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	x9 = i6416d751ff0676a5(l, lid0, live, x7);
	let t0: u32;
	if (((x6.wrapping_add(320usize) as *const u64).read_unaligned()) != (18446744073709551615u64)) {
		t0 = 0u32;
	} else {
		t0 = i9df818d002f3de21(l, lid0, live, x6, x9);
	}
	res = t0;
	return res;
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


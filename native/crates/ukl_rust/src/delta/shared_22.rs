//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `consolidate_encplan_items_inner`.
pub(super) unsafe fn i7dfae6501fa9582a(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i45e4d7c979133a5b(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i45e4d7c979133a5b(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `k0_nodes`.
#[inline]
pub(super) unsafe fn i7e1e5d25ad7f6620(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: u32) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	let t0: u32 = (x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x2).wrapping_add(2u32))) as u64) as usize) as *const u64).read_unaligned() as u32;
	let t1 = if760e5411abc21d8(l, lid0, splat(u32::MAX), arg0, t0);
	let t2: *const u8 = t1.wrapping_add((x1.wrapping_add((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(x2).wrapping_add(6u32))) as u64) as usize) as *const u64).read_unaligned() as usize);
	res = i020a41f1fc91f3cf(l, lid0, splat(u32::MAX), t2, 24u64);
	return res;
}

/// `i128_lt`.
pub(super) unsafe fn i7e223387545d92bf(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8) -> bool {
    let a0: i64 = (x0.wrapping_add(8usize) as *const i64).read_unaligned();
    let a1: i64 = (x1.wrapping_add(8usize) as *const i64).read_unaligned();
    let a2: u64 = (x0 as *const u64).read_unaligned();
    let a3: u64 = (x1 as *const u64).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let mut t0: bool = a0 < a1;
	if !t0 {
		let mut t1: bool = a0 == a1;
		if t1 {
			t1 = a2 < a3;
		}
		t0 = t1;
	}
	res = t0;
	return res;
}

/// `i128_sub`.
pub(super) unsafe fn i7e40a0e4af61aa62(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> [[u8; 16]; 8] {
	let [mut x2_0, mut x2_8] = [Z4; 2];
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 16);
	let t3 = iota(x1i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u64(x1b as *const u8, t4, 16);
	x2_0 = t2 - t5;
	let t6 = ix_on(live, t0);
	let t7 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t6, 16);
	let t8 = ix_on(live, t3);
	let t9 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t8, 16);
	let t10 = t7 - t9;
	let t11 = ix_on(live, t0);
	let t12 = ld_u64(x0b as *const u8, t11, 16);
	let t13 = ix_on(live, t3);
	let t14 = ld_u64(x1b as *const u8, t13, 16);
	let t15 = lt64(t12, t14);
	let mut t16 = Z2;
	let t17 = live & t15;
	let t18 = live & !t15;
	{
		let t19 = splat(1u32);
		t16 = bsl_r(t17, t19, t16);
	}
	{
		let t20 = Z2;
		t16 = bsl_r(t18, t20, t16);
	}
	let t21: R<2> = lo(t16);
	x2_8 = t10 - cat_w(t21, Z2);
	let mut t22 = [[0u8; 16]; 8];
	let t23 = words4(x2_0);
	let t24 = words4(x2_8);
	for j in 0..8 { (t22[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t23[8 + j] as u64) << 32 | t23[j] as u64); (t22[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t24[8 + j] as u64) << 32 | t24[j] as u64) as i64); }
	for j in 0..8 { { res[j] = (((t22.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `choice_bytes`.
pub(super) unsafe fn i7e41c95dae8e91a7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u64 {
    let a0: u32 = (x0 as *const u32).read_unaligned();
    let a1: u64 = (x0.wrapping_add(48usize) as *const u64).read_unaligned();
    let a2: u64 = (x0.wrapping_add(56usize) as *const u64).read_unaligned();
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	let t0: u64;
	if ((a0) == (0u32)) {
		t0 = 0u64;
	} else {
		t0 = 8u64.wrapping_mul(a1.wrapping_add(a2));
	}
	res = t0;
	return res;
}

/// `key_cols`.
pub(super) unsafe fn i7e57535812a06708(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<4> {
	let mut x3: u32 = 0;
	let mut x2 = Z4;
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	x2 = splat64(0u64);
	x3 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = bits(&t0);
		if t1.count_ones() <= 2 {
			let mut t2 = t1;
			while t2 != 0 {
				let j = t2.trailing_zeros() as usize;
				t2 &= t2 - 1;
				let t3 = words4(x0);
				let mut x0_j: *const u8 = ((t3[8 + j] as u64) << 32 | t3[j] as u64) as usize as *const u8;
				let t4 = words2(x1);
				let mut x1_j: u32 = t4[j];
				let t5 = words4(x2);
				let mut x2_j: u64 = (t5[8 + j] as u64) << 32 | t5[j] as u64;
				let mut x3_j: u32 = x3;
				loop {
					if !(x3_j < x1_j) { break; }
					x2_j = x2_j | ((x0_j.wrapping_add((48u32.wrapping_add(x3_j) as u64) as usize) as *const u8).read_unaligned() as u64).wrapping_shl((4u32.wrapping_mul(x3_j) as u64) as u32);
					let t6 = x3_j;
					x3_j = x3_j.wrapping_add(1u32);
				}
				let mut t7 = words4(x2);
				t7[j] = x2_j as u32;
				t7[8 + j] = (x2_j as u64 >> 32) as u32;
				x2 = regs4(t7);
			}
			break;
		}
		let t8 = splat(x3);
		let t9 = clt_r(t8, x1);
		t0 = t0 & t9;
		if !any(&t0) { break; }
		let t10 = x0 + splat64(48u32.wrapping_add(x3) as u64);
		let t11 = lda_u8(t10, t0);
		let t12: R<2> = lo(t11);
		let t13 = shl64(cat_w(t12, Z2), (4u32.wrapping_mul(x3) as u64) as u32);
		let t14 = x2 | t13;
		x2 = bsl_w(t0, t14, x2);
		let t15 = t0 & live;
		let t16 = x3;
		x3 = x3.wrapping_add(1u32);
	}
	res = x2;
	return res;
}

/// `wv_bound`.
pub(super) unsafe fn i7e64ed4ba6b8268e(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: u32, x9: R<2>, x10: u32) -> R<2> {
	let mut x13: u32 = 0;
	let [mut x11, mut x12, mut x14, mut x15] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	x11 = i57573a10148c7564(l, lid0, live, t0, x9);
	let t1 = i9bf1d2051ef4eca5(l, lid0, live, x11);
	let t2 = live & t1;
	if any(&t2) {
		let t3 = splat64(0u64);
		let t4 = Z2;
		let t5 = i924b4bc8ae4847fb(l, lid0, t2, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, t3, t4);
		res = bsl_r(t2, t5, res);
		live = live & !t2;
	}
	if any(&live) {
		let t6: R<2>;
		let t7 = bits(&live);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 0u32);
				t8[j] = t10;
			}
			t6 = regs2(t8);
		} else {
			let t11 = splat64(x7 as usize as u64);
			let t12 = iota(x8);
			let t13 = Z2;
			t6 = i3440cf059c1b5924(l, lid0, live, t11, t12, t13);
		}
		let t14 = ix_on(live, t6);
		let t15 = ld_u32(x7 as *const u8, t14, 1);
		let t16: R<2>;
		let t17 = bits(&live);
		if t17.count_ones() <= 2 {
			let t18 = words2(t15);
			let mut t19 = [0u32; 8];
			let mut t20 = t17;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = ic9e63fa5ddec24e2(l, lid0, splat(u32::MAX), x1, t18[j]);
				t19[j] = t21;
			}
			t16 = regs2(t19);
		} else {
			t16 = i5ea6efd146c1e7fe(l, lid0, live, x1, t15);
		}
		let t22 = Z2;
		let t23 = ceq_r(t16, t22);
		let t24 = live & t23;
		if any(&t24) {
			let t25 = splat(3u32);
			let t26 = ceq_r(x11, t25);
			let t27 = splat(4u32);
			let t28 = ceq_r(x11, t27);
			let t29 = t26 | t28;
			let t30 = t24 & t29;
			{
				let t31 = splat(1u32);
				res = bsl_r(t30, t31, res);
				live = live & !t30;
			}
			let t32 = t24 & live;
			if any(&t32) {
				let t33 = splat(1u32);
				let t34 = cne_r(x11, t33);
				let t35 = splat(2u32);
				let t36 = cne_r(x11, t35);
				let t37 = t34 & t36;
				let t38 = t32 & t37;
				if any(&t38) {
					let t39 = splat64(0u64);
					let t40 = i924b4bc8ae4847fb(l, lid0, t38, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, t39, t22);
					res = bsl_r(t38, t40, res);
					live = live & !t38;
				}
				let t41 = t32 & live;
				if any(&t41) {
					let t42: R<2>;
					let t43 = bits(&t41);
					if t43.count_ones() <= 2 {
						let mut t44 = [0u32; 8];
						let mut t45 = t43;
						while t45 != 0 {
							let j = t45.trailing_zeros() as usize;
							t45 &= t45 - 1;
							let t46 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 1u32);
							t44[j] = t46;
						}
						t42 = regs2(t44);
					} else {
						let t47 = splat64(x7 as usize as u64);
						let t48 = iota(x8);
						t42 = i3440cf059c1b5924(l, lid0, t41, t47, t48, t33);
					}
					let t49 = ix_on(t41, t42);
					x12 = ld_u32(x7 as *const u8, t49, 1);
					let t50 = iddf31b00df11b380(l, lid0, t41, arg0, x2, x12, x3);
					let t51: R<4>;
					let t52 = bits(&t41);
					if t52.count_ones() <= 2 {
						let t53 = words2(x12);
						let mut t54 = [0u32; 16];
						let mut t55 = t52;
						while t55 != 0 {
							let j = t55.trailing_zeros() as usize;
							t55 &= t55 - 1;
							let t56 = i3fb2d955a343f832(l, lid0, splat(u32::MAX), x2, t53[j]);
							let t57: u64 = t56 as u64;
							t54[j] = t57 as u32;
							t54[8 + j] = (t57 >> 32) as u32;
						}
						t51 = regs4(t54);
					} else {
						t51 = i0f38248479890c42(l, lid0, t41, x2, x12);
					}
					let t58: R<2>;
					let t59 = bits(&t41);
					if t59.count_ones() <= 2 {
						let t60 = words4(t51);
						let t61 = words2(x9);
						let mut t62 = [0u32; 8];
						let mut t63 = t59;
						while t63 != 0 {
							let j = t63.trailing_zeros() as usize;
							t63 &= t63 - 1;
							let t64: *const u8 = ((t50.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t65 = ifb8a3b91482cdae0(l, lid0, x1, t64, ((t60[8 + j] as u64) << 32 | t60[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t61[j]);
							t62[j] = vgetq_lane_u32::<0>(t65[0]);
						}
						t58 = regs2(t62);
					} else {
						let t66 = iota(0u32);
						let t67: R<2> = R(core::array::from_fn(|r| vmulq_u32(t66[r], vdupq_n_u32(168))));
						let t68: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t66[r], vdupq_n_u32(168))));
						let t69 = cat_w(lo(t67), lo(t68));
						let t70 = splat64((t50.as_ptr() as *const u8) as usize as u64) + t69;
						let t71 = cat_w(lo(t70), hi(t70));
						t58 = i723c65d529f6f8a4(l, lid0, t41, x1, t71, t51, x7, x8, x9);
					}
					res = bsl_r(t41, t58, res);
					live = live & !t41;
				}
			}
		}
		if any(&live) {
			let t72 = splat(1u32);
			let t73 = ceq_r(x11, t72);
			let t74 = live & t73;
			if any(&t74) {
				let t75 = splat64(x4 as usize as u64);
				let t76 = iota(x8);
				let t77 = ic10f40986f653ef1(l, lid0, t74, arg0, x1, t75, x7, t76, x6);
				let t78 = ib26a2f3922d902b1(l, lid0, t74, t77.as_ptr() as *const u8, 0u32, x9);
				res = bsl_r(t74, t78, res);
				live = live & !t74;
			}
			if any(&live) {
				let t79 = splat(2u32);
				let t80 = ceq_r(x11, t79);
				let t81 = live & t80;
				if any(&t81) {
					x14 = t22;
					x15 = t22;
					let t82 = splat64(x4 as usize as u64);
					let t83 = iota(x8);
					let t84 = ic10f40986f653ef1(l, lid0, t81, arg0, x1, t82, x7, t83, x6);
					let t85 = t84.as_ptr() as *const u8;
					let t86 = ied985cffd9b81bef(l, lid0, t81, t85, 0u32, x9, &mut x14, &mut x15);
					res = bsl_r(t81, x14, res);
					live = live & !t81;
				}
				if any(&live) {
					let t87 = splat(3u32);
					let t88 = ceq_r(x11, t87);
					let t89 = splat(4u32);
					let t90 = ceq_r(x11, t89);
					let t91 = t88 | t90;
					let t92 = live & t91;
					{
						res = bsl_r(t92, t72, res);
						live = live & !t92;
					}
					if any(&live) {
						let t93 = splat64(0u64);
						let t94 = i924b4bc8ae4847fb(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, t93, t22);
						res = bsl_r(live, t94, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}

/// `replace_rows_header_items_n`.
#[inline]
pub(super) unsafe fn i7e8ae8518216e1b7(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `tot_a`.
pub(super) unsafe fn i7ec964a92e5c1526(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>, x2: R<2>, x3: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t1, 192);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(96u64 as usize) as *const u8, t3, 192);
	let t5 = x1 * t4;
	let t6 = t5 + x2;
	let t7 = splat(6u32);
	let t8 = t6 * t7;
	let t9 = t8 + x3;
	let t10 = splat(128u32);
	let t11 = t9 * t10;
	res = t2 + t11;
	return res;
}

/// `probe_id`.
#[inline]
pub(super) unsafe fn i7edaf2175777dc02(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = ((x0.wrapping_add(16usize) as *const *const u8).read_unaligned().wrapping_add(((x0.wrapping_add(172usize) as *const u32).read_unaligned().wrapping_add(4u32.wrapping_mul(x1)) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `wv_next`.
pub(super) unsafe fn i7ee05278b78f67fe(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if ((x1) == (2u32)) {
		res = i7bd3ed22fae52435(l, lid0, live, x0, x2, x3);
		return res;
	}
	if ((x1) == (3u32)) {
		let t0 = i920e942b95977ca7(l, lid0, live, x0);
		let t1: u32;
		if (((x3).wrapping_add(1u32)) < (t0)) {
			t1 = x3.wrapping_add(1u32);
		} else {
			t1 = 4294967295u32;
		}
		res = splat(t1);
		return res;
	}
	res = splat(4294967295u32);
	return res;
}

/// `text_next`.
pub(super) unsafe fn i7f1a38ec8da207b9(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: &mut R<2>, x2: &mut R<2>) -> R<2> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a2: bool = (x0.wrapping_add(16usize) as *const bool).read_unaligned();
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(a0);
	let t1 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t0);
	let t2 = t1 & live;
	if any(&t2) {
		res = Z2;
		return res;
	}
	let t3 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
	let t4 = splat(1u32);
	let t5 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t4;
	(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t5, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
	let t6 = ix_on(live, t3);
	x3 = ld_u8(a1 as *const u8, t6, 1);
	let t7 = splat(92u32);
	let t8 = cne_r(x3, t7);
	let t9: R<2> = R(core::array::from_fn(|r| vorrq_u32(vdupq_n_u32(if !a2 { u32::MAX } else { 0 }), t8[r])));
	let t10 = t9 & live;
	if any(&t10) {
		let t11 = splat(128u32);
		let t12 = clt_r(x3, t11);
		let mut t13 = Z2;
		let t14 = live & t12;
		let t15 = live & !t12;
		{
			t13 = bsl_r(t14, t4, t13);
		}
		{
			let t16 = splat(224u32);
			let t17 = clt_r(x3, t16);
			let mut t18 = Z2;
			let t19 = t15 & t17;
			let t20 = t15 & !t17;
			{
				let t21 = splat(2u32);
				t18 = bsl_r(t19, t21, t18);
			}
			{
				let t22 = splat(240u32);
				let t23 = clt_r(x3, t22);
				let mut t24 = Z2;
				let t25 = t20 & t23;
				let t26 = t20 & !t23;
				{
					let t27 = splat(3u32);
					t24 = bsl_r(t25, t27, t24);
				}
				{
					let t28 = splat(4u32);
					t24 = bsl_r(t26, t28, t24);
				}
				t18 = bsl_r(t20, t24, t18);
			}
			t13 = bsl_r(t15, t18, t13);
		}
		x4 = t13;
		(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(live, x3, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
		x5 = 1u32;
		loop {
			let t29 = splat(x5);
			let t30 = clt_r(t29, x4);
			let t31 = clt_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t0);
			let t32 = t30 & t31;
			let t33 = t32 & live;
			if !any(&t33) { break; }
			let t34 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
			let t35 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t4;
			(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t35, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
			let t36 = ix_on(live, t34);
			let t37 = ld_u8(a1 as *const u8, t36, 1);
			let t38: R<2> = R(core::array::from_fn(|r| vshlq_u32(t37[r], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))));
			let t39 = (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] | t38;
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0] = bsl_r(live, t39, (*(core::ptr::addr_of_mut!(*x2) as *mut [R<2>; 1]))[0]);
			let t40 = x5;
			x5 = x5.wrapping_add(1u32);
		}
		res = x4;
		return res;
	}
	let t41 = cge_r((*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0], t0);
	let t42 = t41 & live;
	if any(&t42) {
		let t43 = ic7522f5274724e6c(l, lid0, live, t7, &mut (*x2));
		res = splat(t43);
		return res;
	}
	let t44 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
	let t45 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] + t4;
	(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(live, t45, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
	let t46 = ix_on(live, t44);
	x6 = ld_u8(a1 as *const u8, t46, 1);
	let t47 = R([vdupq_n_u32(6), vdupq_n_u32(6)]);
	let t48: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t47[r])));
	let t49: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t48[r])));
	let t50: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t49[r])));
	let t51: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t50[r])));
	let t52: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t51[r])));
	let t53: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t52[r])));
	let t54 = t53;
	't55: {
		let t56: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t54[r], Z))));
		if any(&t56) {
			let t57 = splat(34u32);
			let t58 = ic7522f5274724e6c(l, lid0, t56, t57, &mut (*x2));
			let t59 = splat(t58);
			res = bsl_r(t56, t59, res);
			live = live & !t56;
		}
		let t60: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t54[r], vdupq_n_u32(1)))));
		if any(&t60) {
			let t61 = ic7522f5274724e6c(l, lid0, t60, t7, &mut (*x2));
			let t62 = splat(t61);
			res = bsl_r(t60, t62, res);
			live = live & !t60;
		}
		let t63: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t54[r], vdupq_n_u32(2)))));
		if any(&t63) {
			let t64 = splat(10u32);
			let t65 = ic7522f5274724e6c(l, lid0, t63, t64, &mut (*x2));
			let t66 = splat(t65);
			res = bsl_r(t63, t66, res);
			live = live & !t63;
		}
		let t67: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t54[r], vdupq_n_u32(3)))));
		if any(&t67) {
			let t68 = splat(9u32);
			let t69 = ic7522f5274724e6c(l, lid0, t67, t68, &mut (*x2));
			let t70 = splat(t69);
			res = bsl_r(t67, t70, res);
			live = live & !t67;
		}
		let t71: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t54[r], vdupq_n_u32(4)))));
		if any(&t71) {
			let t72 = splat(13u32);
			let t73 = ic7522f5274724e6c(l, lid0, t71, t72, &mut (*x2));
			let t74 = splat(t73);
			res = bsl_r(t71, t74, res);
			live = live & !t71;
		}
		let t75: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t54[r], vdupq_n_u32(5)))));
		if any(&t75) {
			let t76 = i9ade2e9a9ddd9a9e(l, lid0, t75, x0, &mut (*x1));
			x7 = bsl_r(t75, t76, x7);
			let t77 = splat(4294967295u32);
			let t78 = ceq_r(x7, t77);
			let mut t79 = Z2;
			let t80 = t75 & t78;
			let t81 = t75 & !t78;
			{
				t79 = bsl_r(t80, t77, t79);
			}
			if any(&t81) {
				let t82 = ic7522f5274724e6c(l, lid0, t81, x7, &mut (*x2));
				let t83 = splat(t82);
				t79 = bsl_r(t81, t83, t79);
			}
			res = bsl_r(t75, t79, res);
			live = live & !t75;
		}
		let t84: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t54[r], vdupq_n_u32(6)))));
		if any(&t84) {
			let t85 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0];
			let t86 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] - t4;
			(*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0] = bsl_r(t84, t86, (*(core::ptr::addr_of_mut!(*x1) as *mut [R<2>; 1]))[0]);
			let t87 = ic7522f5274724e6c(l, lid0, t84, t7, &mut (*x2));
			let t88 = splat(t87);
			res = bsl_r(t84, t88, res);
			live = live & !t84;
		}
	}
	res
}

/// `merge_sort_items_inner`.
pub(super) unsafe fn i7f1e15ac7533a062(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i433cfc3027aea9ec(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i433cfc3027aea9ec(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `runs_index`.
pub(super) unsafe fn i7f36615dcdab47b1(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) {
	let mut x9: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x10, mut x12, mut x14, mut x16, mut x18, mut x19, mut x21, mut x22, mut x24, mut x25] = [Z2; 14];
	let [mut x3, mut x4, mut x11, mut x15, mut x17, mut x20, mut x23] = [Z4; 7];
	let mut live = k;
	if !any(&live) { return; }
	x3 = i89841401eb335ebe(l, lid0, live, x0, x1);
	idcd9b65822c55cf7(l, lid0, live);
	x4 = i225409e879c226f2(l, lid0, live, x0);
	let t0 = addrs_w(x4, live);
	let t1 = x0 + splat64(632u64);
	x5 = lda_u32(t1, live);
	let t2: R<2> = lo(x3);
	x6 = t2 & x5;
	x7 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	let mut t3 = live;
	let mut t4 = Z2;
	loop {
		let t5 = splat(if true { u32::MAX } else { 0 });
		t3 = R(core::array::from_fn(|r| vandq_u32(vbicq_u32(t3[r], t4[r]), t5[r])));
		if !any(&t3) { break; }
		let mut t6 = Z2;
		let t7: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x6[r])));
		let t8: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x6[r])));
		let t9 = cat_w(t7, t8);
		let t10 = x4 + t9;
		let t11: R<2>;
		let t12 = bits(&t3);
		if t12.count_ones() <= 2 {
			let t13 = words4(t10);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = icb00ca30815f117c(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as u64 as usize as *const u8);
				t14[j] = t16;
			}
			t11 = regs2(t14);
		} else {
			t11 = ib6e985dd9d3ad122(l, lid0, t3, t10);
		}
		x8 = t11;
		let t17 = Z2;
		let t18 = ceq_r(x8, t17);
		let t19 = t3 & t18;
		if any(&t19) {
			let t20: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x6[r])));
			let t21: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x6[r])));
			let t22 = cat_w(t20, t21);
			let t23 = x4 + t22;
			let t24 = splat(1u32);
			let t25 = x1 + t24;
			let t26 = ife9d57c6dc79fc4e(l, lid0, t19, t23, t17, t25);
			x8 = bsl_r(t19, t26, x8);
			let t27 = ceq_r(x8, t17);
			let t28 = t19 & t27;
			if any(&t28) {
				let t29 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				x7 = bsl_r(t28, t29, x7);
				t4 = t4 | t28;
			}
			let t30: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t19[r], live[r]), t4[r]), t6[r])));
			if any(&t30) {
				let t31 = splat(4294967295u32);
				let t32 = ceq_r(x8, t31);
				let t33 = t30 & t32;
				if any(&t33) {
					t6 = t6 | t33;
				}
			}
		}
		let t34: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t3[r], live[r]), t4[r]), t6[r])));
		if any(&t34) {
			let t35 = bits(&t34);
			if t35.count_ones() <= 2 {
				let mut t36 = t35;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					idcd9b65822c55cf7(l, lid0, splat(u32::MAX));
				}
			} else {
				idcd9b65822c55cf7(l, lid0, t34);
			}
			let t37 = splat(1u32);
			let t38 = x8 - t37;
			let t39: R<2>;
			let t40 = bits(&t34);
			if t40.count_ones() <= 2 {
				let t41 = words4(x0);
				let t42 = words2(t38);
				let t43 = words2(x1);
				let mut t44 = [0u32; 8];
				let mut t45 = t40;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46 = i5eb7d00ccccb48d8(l, lid0, splat(u32::MAX), ((t41[8 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8, t42[j], t43[j]);
					t44[j] = if t46 { u32::MAX } else { 0 };
				}
				t39 = regs2(t44);
			} else {
				t39 = ib31cdc434f95ab52(l, lid0, t34, x0, t38, x1);
			}
			let t47 = t34 & t39;
			if any(&t47) {
				t4 = t4 | t47;
			}
			let t48: R<2> = R(core::array::from_fn(|r| vbicq_u32(vbicq_u32(vandq_u32(t34[r], live[r]), t4[r]), t6[r])));
			if any(&t48) {
				let t49 = x6 + t37;
				let t50 = t49 & x5;
				x6 = bsl_r(t48, t50, x6);
			}
		}
		let t51: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t3[r], live[r]), t4[r])));
	}
	let t52 = x0 + splat64(608u64);
	let t53 = lda_u64(t52, live);
	let t54 = splat(4u32);
	let t55 = t54 * x1;
	let t56: R<2> = lo(t55);
	let t57 = t53 + cat_w(t56, Z2);
	let t58 = x0 + t57;
	sta_u32(t58, live, x6);
	let t59 = live & x7;
	if any(&t59) {
		x9 = 0u32;
		let t60: R<2>;
		let t61 = bits(&t59);
		if t61.count_ones() <= 2 {
			let t62 = words4(x0);
			let mut t63 = [0u32; 8];
			let mut t64 = t61;
			while t64 != 0 {
				let j = t64.trailing_zeros() as usize;
				t64 &= t64 - 1;
				let t65 = i41f7a573c6422e95(l, lid0, splat(u32::MAX), ((t62[8 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8);
				t63[j] = t65;
			}
			t60 = regs2(t63);
		} else {
			t60 = i61236e0dd72aa90f(l, lid0, t59, x0);
		}
		x10 = t60;
		let mut t66 = t59;
		loop {
			let t67 = splat(x9);
			let t68 = clt_r(t67, x10);
			t66 = t66 & t68;
			if !any(&t66) { break; }
			let mut t69 = Z2;
			let t70 = x0 + splat64(648u32.wrapping_add(8u32.wrapping_mul(x9)) as u64);
			x11 = lda_u64(t70, t66);
			let t71 = eq64(x11, splat64(0u64));
			let t72 = t66 & t71;
			if any(&t72) {
				t69 = t69 | t72;
			}
			let t73: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t66[r], live[r]), t69[r])));
			if any(&t73) {
				let t74 = x0 + x11;
				let t75: R<4>;
				let t76 = bits(&t73);
				if t76.count_ones() <= 2 {
					let t77 = words4(x0);
					let t78 = words2(x1);
					let mut t79 = [0u32; 16];
					let mut t80 = t76;
					while t80 != 0 {
						let j = t80.trailing_zeros() as usize;
						t80 &= t80 - 1;
						let t81 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t77[8 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8, t78[j], x9);
						let t82: u64 = t81 as u64;
						t79[j] = t82 as u32;
						t79[8 + j] = (t82 >> 32) as u32;
					}
					t75 = regs4(t79);
				} else {
					let t83 = splat(x9);
					t75 = i1c5ec8f209decd30(l, lid0, t73, x0, x1, t83);
				}
				let t84: R<2>;
				let t85 = bits(&t73);
				if t85.count_ones() <= 2 {
					let t86 = words4(t75);
					let t87 = words2(x5);
					let mut t88 = [0u32; 8];
					let mut t89 = t85;
					while t89 != 0 {
						let j = t89.trailing_zeros() as usize;
						t89 &= t89 - 1;
						let t90 = i0564154e4e0dd4d3(l, lid0, splat(u32::MAX), ((t86[8 + j] as u64) << 32 | t86[j] as u64) as i64, t87[j]);
						t88[j] = t90;
					}
					t84 = regs2(t88);
				} else {
					t84 = i6d69a71eb8b38c81(l, lid0, t73, t75, x5);
				}
				let t91: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(t84[r])));
				let t92: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(t84[r])));
				let t93 = cat_w(t91, t92);
				let t94 = t74 + t93;
				let t95 = splat(1u32);
				let t96 = x1 + t95;
				x12 = ie4fc8ca953bb18c1(l, lid0, t73, t94, t96);
				let t97: R<4>;
				let t98 = bits(&t73);
				if t98.count_ones() <= 2 {
					let t99 = words4(x11);
					let t100 = words2(x5);
					let mut t101 = [0u32; 16];
					let mut t102 = t98;
					while t102 != 0 {
						let j = t102.trailing_zeros() as usize;
						t102 &= t102 - 1;
						let t103 = ie86df168e04c778f(l, lid0, splat(u32::MAX), (t99[8 + j] as u64) << 32 | t99[j] as u64, t100[j]);
						let t104: u64 = t103;
						t101[j] = t104 as u32;
						t101[8 + j] = (t104 >> 32) as u32;
					}
					t97 = regs4(t101);
				} else {
					t97 = ib9319917d47ffa77(l, lid0, t73, x11, x5);
				}
				let t105 = t54 * x1;
				let t106: R<2> = lo(t105);
				let t107 = t97 + cat_w(t106, Z2);
				let t108 = x0 + t107;
				sta_u32(t108, t73, x12);
			}
			let t109 = t66 & live;
			let t110 = x9;
			x9 = x9.wrapping_add(1u32);
		}
	}
	let t111 = splat(0i32 as u32);
	let t112: R<2> = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(x2[r]), vreinterpretq_s32_u32(t111[r]))));
	let t113 = live & t112;
	{
		x13 = 0u32;
		let t114: R<2>;
		let t115 = bits(&t113);
		if t115.count_ones() <= 2 {
			let t116 = words4(x0);
			let mut t117 = [0u32; 8];
			let mut t118 = t115;
			while t118 != 0 {
				let j = t118.trailing_zeros() as usize;
				t118 &= t118 - 1;
				let t119 = i41f7a573c6422e95(l, lid0, splat(u32::MAX), ((t116[8 + j] as u64) << 32 | t116[j] as u64) as usize as *const u8);
				t117[j] = t119;
			}
			t114 = regs2(t117);
		} else {
			t114 = i61236e0dd72aa90f(l, lid0, t113, x0);
		}
		x14 = t114;
		let mut t120 = t113;
		loop {
			let t121 = splat(x13);
			let t122 = clt_r(t121, x14);
			t120 = t120 & t122;
			if !any(&t120) { break; }
			let t123: R<4>;
			let t124 = bits(&t120);
			if t124.count_ones() <= 2 {
				let t125 = words4(x0);
				let t126 = words2(x1);
				let mut t127 = [0u32; 16];
				let mut t128 = t124;
				while t128 != 0 {
					let j = t128.trailing_zeros() as usize;
					t128 &= t128 - 1;
					let t129 = i6f40dc79b0e1cf37(l, lid0, splat(u32::MAX), ((t125[8 + j] as u64) << 32 | t125[j] as u64) as usize as *const u8, t126[j], x13);
					let t130: u64 = t129 as u64;
					t127[j] = t130 as u32;
					t127[8 + j] = (t130 >> 32) as u32;
				}
				t123 = regs4(t127);
			} else {
				let t131 = splat(x13);
				t123 = i1c5ec8f209decd30(l, lid0, t120, x0, x1, t131);
			}
			x15 = t123;
			let t132 = x0 + splat64(376u32.wrapping_add(x13) as u64);
			let t133 = lda_u8(t132, t120);
			let t134 = splat(1u32);
			x16 = ceq_r(t133, t134);
			x17 = x15 ^ splat64(9223372036854775808u64);
			let mut t135 = Z2;
			let t136 = t120 & x16;
			let t137 = t120 & !x16;
			{
				let t138: R<2> = lo(x17);
				t135 = bsl_r(t136, t138, t135);
			}
			{
				let t139: R<2> = lo(x15);
				let t140 = splat(2147483648u32);
				let t141 = t139 ^ t140;
				t135 = bsl_r(t137, t141, t135);
			}
			x18 = t135;
			let mut t142 = Z2;
			let t143 = t120 & x16;
			let t144 = t120 & !x16;
			{
				let t145 = shr64(x17, 32u64 as u32);
				let t146: R<2> = lo(t145);
				t142 = bsl_r(t143, t146, t142);
			}
			{
				let t147 = Z2;
				t142 = bsl_r(t144, t147, t142);
			}
			x19 = t142;
			let t148 = x0 + splat64(776u64);
			x20 = t148 + splat64(16u32.wrapping_mul(x13) as u64);
			let t149 = addrs_w(x20, t120);
			let t150: R<2>;
			let t151 = bits(&t120);
			if t151.count_ones() <= 2 {
				let t152 = words4(x20);
				let mut t153 = [0u32; 8];
				let mut t154 = t151;
				while t154 != 0 {
					let j = t154.trailing_zeros() as usize;
					t154 &= t154 - 1;
					let t155 = icb00ca30815f117c(l, lid0, splat(u32::MAX), ((t152[8 + j] as u64) << 32 | t152[j] as u64) as usize as *const u8);
					t153[j] = t155;
				}
				t150 = regs2(t153);
			} else {
				t150 = ib6e985dd9d3ad122(l, lid0, t120, x20);
			}
			let t156 = clt_r(x18, t150);
			let t157 = t120 & t156;
			{
				let t158 = i30f3bc89144e4eaa(l, lid0, t157, x20, x18);
			}
			let t159 = x20 + splat64(1u64.wrapping_mul(4u64));
			let t160: [usize; 8] = core::array::from_fn(|j| t149[j].wrapping_add(1u64.wrapping_mul(4u64) as u64 as usize));
			let t161: R<2>;
			let t162 = bits(&t120);
			if t162.count_ones() <= 2 {
				let t163 = words4(t159);
				let mut t164 = [0u32; 8];
				let mut t165 = t162;
				while t165 != 0 {
					let j = t165.trailing_zeros() as usize;
					t165 &= t165 - 1;
					let t166 = icb00ca30815f117c(l, lid0, splat(u32::MAX), ((t163[8 + j] as u64) << 32 | t163[j] as u64) as u64 as usize as *const u8);
					t164[j] = t166;
				}
				t161 = regs2(t164);
			} else {
				t161 = ib6e985dd9d3ad122(l, lid0, t120, t159);
			}
			let t167 = cgt_r(x18, t161);
			let t168 = t120 & t167;
			{
				let t169 = x20 + splat64(1u64.wrapping_mul(4u64));
				let t170: [usize; 8] = core::array::from_fn(|j| t149[j].wrapping_add(1u64.wrapping_mul(4u64) as u64 as usize));
				let t171 = i574d8ee121029aee(l, lid0, t168, t169, x18);
			}
			let t172 = x20 + splat64(2u64.wrapping_mul(4u64));
			let t173: [usize; 8] = core::array::from_fn(|j| t149[j].wrapping_add(2u64.wrapping_mul(4u64) as u64 as usize));
			let t174: R<2>;
			let t175 = bits(&t120);
			if t175.count_ones() <= 2 {
				let t176 = words4(t172);
				let mut t177 = [0u32; 8];
				let mut t178 = t175;
				while t178 != 0 {
					let j = t178.trailing_zeros() as usize;
					t178 &= t178 - 1;
					let t179 = icb00ca30815f117c(l, lid0, splat(u32::MAX), ((t176[8 + j] as u64) << 32 | t176[j] as u64) as u64 as usize as *const u8);
					t177[j] = t179;
				}
				t174 = regs2(t177);
			} else {
				t174 = ib6e985dd9d3ad122(l, lid0, t120, t172);
			}
			let t180 = clt_r(x19, t174);
			let t181 = t120 & t180;
			{
				let t182 = x20 + splat64(2u64.wrapping_mul(4u64));
				let t183: [usize; 8] = core::array::from_fn(|j| t149[j].wrapping_add(2u64.wrapping_mul(4u64) as u64 as usize));
				let t184 = i30f3bc89144e4eaa(l, lid0, t181, t182, x19);
			}
			let t185 = x20 + splat64(3u64.wrapping_mul(4u64));
			let t186: [usize; 8] = core::array::from_fn(|j| t149[j].wrapping_add(3u64.wrapping_mul(4u64) as u64 as usize));
			let t187: R<2>;
			let t188 = bits(&t120);
			if t188.count_ones() <= 2 {
				let t189 = words4(t185);
				let mut t190 = [0u32; 8];
				let mut t191 = t188;
				while t191 != 0 {
					let j = t191.trailing_zeros() as usize;
					t191 &= t191 - 1;
					let t192 = icb00ca30815f117c(l, lid0, splat(u32::MAX), ((t189[8 + j] as u64) << 32 | t189[j] as u64) as u64 as usize as *const u8);
					t190[j] = t192;
				}
				t187 = regs2(t190);
			} else {
				t187 = ib6e985dd9d3ad122(l, lid0, t120, t185);
			}
			let t193 = cgt_r(x19, t187);
			let t194 = t120 & t193;
			{
				let t195 = x20 + splat64(3u64.wrapping_mul(4u64));
				let t196: [usize; 8] = core::array::from_fn(|j| t149[j].wrapping_add(3u64.wrapping_mul(4u64) as u64 as usize));
				let t197 = i574d8ee121029aee(l, lid0, t194, t195, x19);
			}
			let t198 = t120 & live;
			let t199 = x13;
			x13 = x13.wrapping_add(1u32);
		}
	}
	let t200 = i5ec5b396dcd46c47(l, lid0, live, x0);
	let t201: R<2> = R(core::array::from_fn(|r| vshlq_n_u32::<2>(x6[r])));
	let t202: R<2> = R(core::array::from_fn(|r| vshrq_n_u32::<30>(x6[r])));
	let t203 = cat_w(t201, t202);
	let t204 = t200 + t203;
	x21 = i1e5b5188ef48fa5e(l, lid0, live, t204, x2);
	let t205 = ceq_r(x21, t111);
	let t206 = cne_r(x2, t111);
	let t207 = t205 & t206;
	let mut t208 = Z2;
	let t209 = live & t207;
	let t210 = live & !t207;
	{
		let t211 = splat(1i32 as u32);
		t208 = bsl_r(t209, t211, t208);
	}
	{
		t208 = bsl_r(t210, t111, t208);
	}
	let t212 = cne_r(x21, t111);
	let t213 = x21 + x2;
	let t214 = ceq_r(t213, t111);
	let t215 = t212 & t214;
	let mut t216 = Z2;
	let t217 = live & t215;
	let t218 = live & !t215;
	{
		let t219 = splat(1i32 as u32);
		t216 = bsl_r(t217, t219, t216);
	}
	{
		t216 = bsl_r(t218, t111, t216);
	}
	x22 = t208 - t216;
	let t220 = cne_r(x22, t111);
	let t221 = live & t220;
	{
		let t222 = x0 + splat64(644u64);
		let t223 = i1e5b5188ef48fa5e(l, lid0, t221, t222, x22);
	}
	let t224 = sx64(x2);
	x23 = x3 * t224;
	let t225 = x0 + splat64(636u64);
	let t226: R<2> = lo(x23);
	x24 = i1e5b5188ef48fa5e(l, lid0, live, t225, t226);
	let t227: R<2> = lo(x23);
	let t228 = x24 + t227;
	let t229 = clt_r(t228, x24);
	let mut t230 = Z2;
	let t231 = live & t229;
	let t232 = live & !t229;
	{
		let t233 = splat(1u32);
		t230 = bsl_r(t231, t233, t230);
	}
	{
		let t234 = Z2;
		t230 = bsl_r(t232, t234, t230);
	}
	x25 = t230;
	let t235 = x0 + splat64(640u64);
	let t236 = shr64(x23, 32u64 as u32);
	let t237: R<2> = lo(t236);
	let t238 = t237 + x25;
	let t239 = i1e5b5188ef48fa5e(l, lid0, live, t235, t238);
}

/// `clif_f16_end`.
pub(super) unsafe fn i7f37d605964808df(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: R<2>) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x3 = i83c91bf0d058a1d6(l, lid0, live, x0, x1, x2);
	let t0 = i2ef7c4dd2d25830d(l, lid0, live, x0, x1, x2);
	let t1 = i5e81ecd502428075(l, lid0, live, t0, x3);
	let t2 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t3 = lda_u32(t2, live);
	res = if09668606600aa7b(l, lid0, live, t1, t3);
	return res;
}

/// `consolidate_sort_items_inner`.
pub(super) unsafe fn i7f39d293b0d4b155(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ie9c5c3c9b405b910(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ie9c5c3c9b405b910(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wave_retract_header_items_inner`.
pub(super) unsafe fn i7f571f81338bdb04(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i3420f9cf4ffcaaa4(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = regs2(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i3420f9cf4ffcaaa4(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `sw_of`.
pub(super) unsafe fn i7f6576c8cc8f6078(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: u32) -> [u8; 104] {
    let a0: u32 = (x1.wrapping_add(44usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x1.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut x3 = [0u8; 104];
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x4_0: u32 = 0;
	let mut x4_8: u32 = 0;
	let mut x4_12: u32 = 0;
	let mut live = k;
	let mut res: [u8; 104] = [0u8; 104];
	if !any(&live) { return res; }
	((x3.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x0);
	let t0 = i506ec0c0a150216d(l, lid0, live, x1);
	x4_0 = (t0.as_ptr() as *const u32).read_unaligned();
	x4_8 = (t0.as_ptr().wrapping_add(8) as *const u32).read_unaligned();
	x4_12 = (t0.as_ptr().wrapping_add(12) as *const u32).read_unaligned();
	x5 = a0;
	x6 = x4_0.wrapping_add(x4_8).wrapping_mul(x2);
	let t1 = id485d043f084d5f2(l, lid0, live, 320u32);
	x7 = t1.wrapping_add(4194304u32);
	x8 = x5.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	((x3.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut u32).write_unaligned(x7);
	x7 = id485d043f084d5f2(l, lid0, live, x7.wrapping_add(8u32.wrapping_mul(x5)));
	((x3.as_mut_ptr() as *const u8).wrapping_add(12usize) as *mut u32).write_unaligned(x7);
	x7 = id485d043f084d5f2(l, lid0, live, x7.wrapping_add(8u32.wrapping_mul(x8.wrapping_add(1u32))));
	((x3.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut u32).write_unaligned(x7);
	let t2 = i407b4bff98b9e255(l, lid0, live, x5);
	x7 = id485d043f084d5f2(l, lid0, live, x7.wrapping_add(16u32.wrapping_mul(t2)));
	((x3.as_mut_ptr() as *const u8).wrapping_add(20usize) as *mut u32).write_unaligned(x7);
	x7 = id485d043f084d5f2(l, lid0, live, x7.wrapping_add(8u32.wrapping_mul(x6)));
	((x3.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut u32).write_unaligned(x7);
	x7 = id485d043f084d5f2(l, lid0, live, x7.wrapping_add(4u32.wrapping_mul(x6)));
	((x3.as_mut_ptr() as *const u8).wrapping_add(28usize) as *mut u32).write_unaligned(x7);
	x7 = id485d043f084d5f2(l, lid0, live, x7.wrapping_add(4u32.wrapping_mul(x6)));
	((x3.as_mut_ptr() as *const u8).wrapping_add(64usize) as *mut u32).write_unaligned(x2);
	let t3 = i20fd5c7dce12d036(l, lid0, live, x1);
	((x3.as_mut_ptr() as *const u8).wrapping_add(68usize) as *mut u32).write_unaligned(t3);
	((x3.as_mut_ptr() as *const u8).wrapping_add(72usize) as *mut u32).write_unaligned((a1.wrapping_add(12usize) as *const u32).read_unaligned());
	((x3.as_mut_ptr() as *const u8).wrapping_add(76usize) as *mut u32).write_unaligned(x4_12);
	((x3.as_mut_ptr() as *const u8).wrapping_add(80usize) as *mut u32).write_unaligned(x4_8);
	((x3.as_mut_ptr() as *const u8).wrapping_add(84usize) as *mut u32).write_unaligned(x4_0);
	((x3.as_mut_ptr() as *const u8).wrapping_add(88usize) as *mut u32).write_unaligned(x2.wrapping_add(128u32).wrapping_sub(1u32).checked_div(128u32).unwrap_or(0));
	((x3.as_mut_ptr() as *const u8).wrapping_add(92usize) as *mut u32).write_unaligned(x2.wrapping_add(128u32).checked_div(128u32).unwrap_or(0));
	let t4: u32;
	if ((((x3.as_mut_ptr() as *const u8).wrapping_add(72usize) as *const u32).read_unaligned()) == (2u32)) {
		t4 = x2.wrapping_add(4096u32).wrapping_sub(1u32).wrapping_shr(12u32 as u32);
	} else {
		t4 = 1u32;
	}
	((x3.as_mut_ptr() as *const u8).wrapping_add(96usize) as *mut u32).write_unaligned(t4);
	let t5: u32;
	if ((((x3.as_mut_ptr() as *const u8).wrapping_add(72usize) as *const u32).read_unaligned()) == (0u32)) {
		t5 = 0u32;
	} else {
		t5 = ((x3.as_mut_ptr() as *const u8).wrapping_add(68usize) as *const u32).read_unaligned().wrapping_add(2u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(80usize) as *const u32).read_unaligned()));
	}
	((x3.as_mut_ptr() as *const u8).wrapping_add(100usize) as *mut u32).write_unaligned(t5);
	let t6: u32;
	if ((((x3.as_mut_ptr() as *const u8).wrapping_add(72usize) as *const u32).read_unaligned()) == (2u32)) {
		t6 = 2u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(68usize) as *const u32).read_unaligned()).wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(96usize) as *const u32).read_unaligned());
	} else {
		t6 = 4u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(68usize) as *const u32).read_unaligned()).wrapping_add(6u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(76usize) as *const u32).read_unaligned()));
	}
	x9 = t6;
	((x3.as_mut_ptr() as *const u8).wrapping_add(36usize) as *mut u32).write_unaligned(x7);
	let t7: u32 = x7.wrapping_add(384u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(100usize) as *const u32).read_unaligned()).wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(88usize) as *const u32).read_unaligned()));
	x7 = id485d043f084d5f2(l, lid0, live, t7);
	((x3.as_mut_ptr() as *const u8).wrapping_add(40usize) as *mut u32).write_unaligned(x7);
	let t8: u32 = x7.wrapping_add(768u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(100usize) as *const u32).read_unaligned()).wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(96usize) as *const u32).read_unaligned()));
	x7 = id485d043f084d5f2(l, lid0, live, t8);
	((x3.as_mut_ptr() as *const u8).wrapping_add(44usize) as *mut u32).write_unaligned(x7);
	let t9: u32 = x7.wrapping_add(128u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(76usize) as *const u32).read_unaligned()).wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(92usize) as *const u32).read_unaligned()));
	x7 = id485d043f084d5f2(l, lid0, live, t9);
	((x3.as_mut_ptr() as *const u8).wrapping_add(48usize) as *mut u32).write_unaligned(x7);
	let t10: u32 = x7.wrapping_add(256u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(76usize) as *const u32).read_unaligned()));
	x7 = id485d043f084d5f2(l, lid0, live, t10);
	((x3.as_mut_ptr() as *const u8).wrapping_add(52usize) as *mut u32).write_unaligned(x7);
	let t11: u32 = x7.wrapping_add(4u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(80usize) as *const u32).read_unaligned()).wrapping_mul(x2.wrapping_add(1u32)));
	x7 = id485d043f084d5f2(l, lid0, live, t11);
	((x3.as_mut_ptr() as *const u8).wrapping_add(56usize) as *mut u32).write_unaligned(x7);
	let t12: u32 = x7.wrapping_add(8u32.wrapping_mul(((x3.as_mut_ptr() as *const u8).wrapping_add(80usize) as *const u32).read_unaligned()).wrapping_mul(x2));
	x7 = id485d043f084d5f2(l, lid0, live, t12);
	((x3.as_mut_ptr() as *const u8).wrapping_add(60usize) as *mut u32).write_unaligned(x7);
	x7 = id485d043f084d5f2(l, lid0, live, x7.wrapping_add(64u32).wrapping_add(32u32.wrapping_mul(x9)));
	((x3.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut u32).write_unaligned(x7);
	res = ((x3.as_mut_ptr() as *const u8) as *const [u8; 104]).read_unaligned();
	return res;
}

/// `ic_mask`.
pub(super) unsafe fn i7f6e73bf88b6e7ad(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u64 {
	let mut live = k;
	let mut res: u64 = 0;
	let t0: u64;
	if ((x0) == (0u32)) {
		t0 = 0u64;
	} else {
		let t1: u64;
		if ((x0) >= (64u32)) {
			t1 = !0u64;
		} else {
			t1 = 1u64.wrapping_shl((x0 as u64) as u32).wrapping_sub(1u64);
		}
		t0 = t1;
	}
	res = t0;
	return res;
}

/// `clif_rows_put`.
pub(super) unsafe fn i7f76bbd538fb5359(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>, x2: R<2>, x3: u32, x4: R<4>) -> R<2> {
	let mut x7: u32 = 0;
	let mut x20: u32 = 0;
	let mut x21: u32 = 0;
	let mut x22: u32 = 0;
	let mut x23: u32 = 0;
	let mut x26: u32 = 0;
	let mut x28: u32 = 0;
	let mut x29: u32 = 0;
	let [mut x5, mut x6, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x18, mut x19, mut x24, mut x25, mut x27] = [Z2; 16];
	let mut x8 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = Z2;
	x5 = t0;
	x6 = t0;
	x7 = 0u32;
	x8 = splat64(0u64);
	x9 = t0;
	x10 = t0;
	x11 = t0;
	x5 = x1;
	x6 = x2;
	x7 = x3;
	x8 = x4;
	let t1 = splat(4u32);
	let t2 = x5 + t1;
	let t3 = ix_on(live, t2);
	x12 = ld_u32(x0 as *const u8, t3, 1);
	let t4 = splat(20u32);
	let t5 = x5 + t4;
	let t6 = ix_on(live, t5);
	x13 = ld_u32(x0 as *const u8, t6, 1);
	let t7 = clt_r(x6, x12);
	x14 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t7[r])));
	let t8 = splat(x7);
	let t9 = clt_r(t8, x13);
	x15 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t9[r])));
	let t10 = x14 & x15;
	x16 = R(core::array::from_fn(|r| vandq_u32(t10[r], vdupq_n_u32(255))));
	let t11 = splat(0i32 as u32);
	let t12 = cne_r(x16, t11);
	let t13 = live & t12;
	if any(&t13) {
		let t14: R<2>;
		let t15 = bits(&t13);
		if t15.count_ones() <= 2 {
			let t16 = words2(x5);
			let t17 = words2(x6);
			let mut t18 = [0u32; 8];
			let mut t19 = t15;
			while t19 != 0 {
				let j = t19.trailing_zeros() as usize;
				t19 &= t19 - 1;
				let t20 = i700e2779ad82688c(l, lid0, splat(u32::MAX), x0, t16[j], t17[j], x7);
				t18[j] = t20;
			}
			t14 = regs2(t18);
		} else {
			t14 = i5017dbf7737d8b03(l, lid0, t13, x0, x5, x6, x7);
		}
		x10 = t14;
		let t21: R<2>;
		let t22 = bits(&t13);
		if t22.count_ones() <= 2 {
			let t23 = words2(x5);
			let mut t24 = [0u32; 8];
			let mut t25 = t22;
			while t25 != 0 {
				let j = t25.trailing_zeros() as usize;
				t25 &= t25 - 1;
				let t26 = i958082dde5b34fc0(l, lid0, splat(u32::MAX), x0, t23[j], x7);
				t24[j] = t26;
			}
			t21 = regs2(t24);
		} else {
			t21 = i6cd2522239985681(l, lid0, t13, x0, x5, x7);
		}
		x17 = t21;
		let t27 = ceq_r(x17, t1);
		x18 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t27[r])));
		let t28 = cne_r(x18, t11);
		let t29 = t13 & t28;
		{
			x19 = lo(x8);
			let t30 = bits(&t29);
			if t30.count_ones() <= 2 {
				let t31 = words2(x10);
				let t32 = words2(x19);
				let mut t33 = t30;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					i5e2abd9e06a7ee54(l, lid0, splat(u32::MAX), x0, (t31[j] as usize).wrapping_mul(1) as u64, (t32[j] as usize).wrapping_mul(1) as u64);
				}
			} else {
				let t34 = cat_w(lo(x10), Z2);
				i4080d8288ba4dbeb(l, lid0, t29, x0, t34, core::ptr::null::<u8>(), x19);
			}
			x20 = 1u32;
			x21 = x20;
			let t35 = splat(x21);
			x11 = bsl_r(t29, t35, x11);
		}
		let t36 = t13 & !t28;
		{
			let t37 = bits(&t36);
			if t37.count_ones() <= 2 {
				let t38 = words2(x10);
				let t39 = words4(x8);
				let mut t40 = t37;
				while t40 != 0 {
					let j = t40.trailing_zeros() as usize;
					t40 &= t40 - 1;
					i39eb7ea86864fd13(l, lid0, splat(u32::MAX), x0, (t38[j] as usize).wrapping_mul(1) as u64, (t39[8 + j] as u64) << 32 | t39[j] as u64);
				}
			} else {
				let t41 = cat_w(lo(x10), Z2);
				i488ccdf68f33ad5e(l, lid0, t36, x0, t41, x8);
			}
			x22 = 1u32;
			x23 = x22;
			let t42 = splat(x23);
			x11 = bsl_r(t36, t42, x11);
		}
		x24 = x11;
		x9 = bsl_r(t13, x24, x9);
	}
	let t43 = live & !t12;
	{
		let t44 = splat(16u32);
		x25 = x5 + t44;
		x26 = 1u32;
		x27 = i28a8f4943cdca8db(l, lid0, t43, x0, core::ptr::null::<u8>(), x25, x26);
		x28 = 0u32;
		x29 = x28;
		let t45 = splat(x29);
		x9 = bsl_r(t43, t45, x9);
	}
	res = x9;
	return res;
}

/// `rr_child`.
pub(super) unsafe fn i7f7e7f8eb739d3e6(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: u32) -> R<2> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z2;
	x3 = i72547d548afc46df(l, lid0, live, x0, x1);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2 = cne_r(x3, t1);
		t0 = t0 & t2;
		if !any(&t0) { break; }
		let t3: R<2>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = words4(x0);
			let t6 = words2(x3);
			let mut t7 = [0u32; 8];
			let mut t8 = t4;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i3c2be5ec5c907793(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, t6[j]);
				t7[j] = vgetq_lane_u32::<0>(t9[0]);
			}
			t3 = regs2(t7);
		} else {
			t3 = i13b170812632ec14(l, lid0, t0, x0, x3);
		}
		let t10 = splat(x2);
		let t11 = ceq_r(t3, t10);
		let t12 = t0 & t11;
		{
			res = bsl_r(t12, x3, res);
			live = live & !t12;
		}
		let t13 = t0 & live;
		let t14: R<2>;
		let t15 = bits(&t13);
		if t15.count_ones() <= 2 {
			let t16 = words4(x0);
			let t17 = words2(x1);
			let t18 = words2(x3);
			let mut t19 = [0u32; 8];
			let mut t20 = t15;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i7bd3ed22fae52435(l, lid0, splat(u32::MAX), ((t16[8 + j] as u64) << 32 | t16[j] as u64) as usize as *const u8, t17[j], t18[j]);
				t19[j] = vgetq_lane_u32::<0>(t21[0]);
			}
			t14 = regs2(t19);
		} else {
			t14 = ib76dbaa90689c1a3(l, lid0, t13, x0, x1, x3);
		}
		x3 = t14;
		t0 = t0 & live;
	}
	if any(&live) {
		let t22 = splat(4294967295u32);
		res = bsl_r(live, t22, res);
		live = live & !live;
	}
	res
}

/// `phase_ixmarks`.
pub(super) unsafe fn i7f9190b12deeb220(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<2>, x4: u32) {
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
					let t108 = ic96277abcc26489d(l, lid0, t80, x2b.wrapping_add(232u64 as usize), x2i, t84, t88, t97, t107);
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

/// `work_of`.
pub(super) unsafe fn i8011cc25480912c7(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> [u8; 64] {
	let mut x3: u32 = 0;
	let mut x2_0: *const u8 = core::ptr::null();
	let mut x2_8: u32 = 0;
	let mut x2_12: u32 = 0;
	let mut x2_16: u32 = 0;
	let mut x2_20: u32 = 0;
	let mut x2_24: u32 = 0;
	let mut x2_28: u32 = 0;
	let mut x2_32: u32 = 0;
	let mut x2_36: u32 = 0;
	let mut x2_40: u32 = 0;
	let mut x2_44: u32 = 0;
	let mut x2_48: u32 = 0;
	let mut x2_52: u32 = 0;
	let mut x2_56: u32 = 0;
	let mut x2_60: u32 = 0;
	let mut live = k;
	let mut res: [u8; 64] = [0u8; 64];
	if !any(&live) { return res; }
	let t0 = id485d043f084d5f2(l, lid0, live, 560u32);
	x2_0 = x0.wrapping_add((t0 as u64) as usize);
	x2_8 = x1;
	x2_12 = x1.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
	x3 = 64u32;
	x2_16 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_20 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_24 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_28 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x2_12.wrapping_add(1u32))));
	x2_32 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x2_12.wrapping_add(1u32))));
	x2_36 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_40 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_44 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_48 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1.wrapping_add(1u32))));
	x2_52 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1)));
	x2_56 = x3;
	x3 = id485d043f084d5f2(l, lid0, live, x3.wrapping_add(4u32.wrapping_mul(x1.wrapping_add(1u32))));
	x2_60 = x3;
	let mut t1 = [0u8; 64];
	(t1.as_mut_ptr().add(0) as *mut *const u8).write_unaligned(x2_0);
	(t1.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
	(t1.as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12);
	(t1.as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16);
	(t1.as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20);
	(t1.as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24);
	(t1.as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28);
	(t1.as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32);
	(t1.as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36);
	(t1.as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40);
	(t1.as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44);
	(t1.as_mut_ptr().add(48) as *mut u32).write_unaligned(x2_48);
	(t1.as_mut_ptr().add(52) as *mut u32).write_unaligned(x2_52);
	(t1.as_mut_ptr().add(56) as *mut u32).write_unaligned(x2_56);
	(t1.as_mut_ptr().add(60) as *mut u32).write_unaligned(x2_60);
	res = (t1.as_ptr() as *const [u8; 64]).read_unaligned();
	return res;
}

/// `wv_levelled`.
pub(super) unsafe fn i8012ae76150c141c(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(324u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(128u32);
	let t3 = t2 * x1;
	let t4 = t1 + t3;
	let t5 = splat(8u32);
	let t6 = t4 + t5;
	let t7: R<2> = lo(t6);
	let t8 = x0 + cat_w(t7, Z2);
	let t9 = lda_u32(t8, live);
	let t10 = Z2;
	res = cne_r(t9, t10);
	return res;
}

/// `wv_put`.
pub(super) unsafe fn i801f0b8e448c8dac(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: *const u8, x3: u32, x4: i32, x5: u32, x6: u32) {
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x7 = if736152a29a6eb13(l, lid0, live, x0);
	x8 = i42df9b8a8d868343(l, lid0, live, x2, x3, 0u32);
	x9 = 0u32;
	loop {
		if !(x9 < x7) { break; }
		let t0: u32;
		if ((x9) == (3u32)) {
			t0 = 0u32;
		} else {
			let t1 = i42df9b8a8d868343(l, lid0, live, x0, x1, x9);
			t0 = (x0.wrapping_add((t1 as u64) as usize) as *const u32).read_unaligned();
		}
		(x2.wrapping_add((x8.wrapping_add(4u32.wrapping_mul(x9)) as u64) as usize) as *mut u32).write_unaligned(t0);
		let t2 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let t3 = i42df9b8a8d868343(l, lid0, live, x0, x1, 2u32);
	(x2.wrapping_add((x8.wrapping_add(8u32) as u64) as usize) as *mut u32).write_unaligned(((x0.wrapping_add((t3 as u64) as usize) as *const u32).read_unaligned() as i32).wrapping_mul(x4) as u32);
	if ((x5) != (4294967295u32)) {
		(x2.wrapping_add((x8.wrapping_add(4u32.wrapping_mul(4u32.wrapping_add(x5))) as u64) as usize) as *mut u32).write_unaligned(x6);
	}
}

/// `sk_register`.
pub(super) unsafe fn i8023114378e37f59(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = 32u32;
	let mut t0 = live;
	loop {
		let t1 = splat(if x2 > 0u32 { u32::MAX } else { 0 });
		t0 = t0 & t1;
		if !any(&t0) { break; }
		let t2 = splat(32u32);
		let t3 = x1 * t2;
		let t4 = splat(x2);
		let t5 = t3 + t4;
		let t6 = splat(1u32);
		let t7 = t5 - t6;
		let t8 = ix_on(t0, t7);
		let t9 = x0.wrapping_add(51536usize) as *const u32;
		let mut t10 = Z2;
		let t11 = words2(t8);
		t10 = ldj_u32(|j| t9.add(t11[j] as usize) as *const u8);
		let t12 = Z2;
		let t13 = cgt_r(t10, t12);
		let t14 = t0 & t13;
		{
			let t15 = splat((x2 as u8) as u32);
			res = bsl_r(t14, t15, res);
			live = live & !t14;
		}
		let t16 = t0 & live;
		let t17 = x2;
		x2 = x2.wrapping_sub(1u32);
		t0 = t0 & live;
	}
	if any(&live) {
		let t18 = splat(0u8 as u32);
		res = bsl_r(live, t18, res);
		live = live & !live;
	}
	res
}

/// `wv_seeds`.
pub(super) unsafe fn i8048b1c987e0f35b(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: u32) -> u32 {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x5 = (x2.wrapping_add(352usize) as *const u32).read_unaligned();
	let mut t0: bool = x4 != 3u32;
	if t0 {
		t0 = x5 != 0u32;
	}
	let mut t1: bool = t0;
	if t1 {
		t1 = (x2.wrapping_add(356usize) as *const u32).read_unaligned() != 0u32;
	}
	if t1 {
		res = 0u32;
		return res;
	}
	if ((x4) == (0u32)) {
		let t2 = i6416d751ff0676a5(l, lid0, live, x1);
		res = (x0.wrapping_add(500usize) as *const u32).read_unaligned().wrapping_mul(t2);
		return res;
	}
	if ((x4) == (1u32)) {
		res = (x0.wrapping_add(512usize) as *const u32).read_unaligned();
		return res;
	}
	let mut t3: bool = x4 == 2u32;
	if t3 {
		t3 = x5 >= 2u32;
	}
	let mut t4: bool = t3;
	if t4 {
		t4 = (x2.wrapping_add(364usize) as *const u32).read_unaligned() != 2u32;
	}
	if t4 {
		let t5 = i519535595313cd10(l, lid0, live, x0, x2);
		res = (x0.wrapping_add(536usize) as *const u32).read_unaligned().wrapping_sub(t5);
		return res;
	}
	if ((x4) == (2u32)) {
		let t6 = i519535595313cd10(l, lid0, live, x0, x2);
		res = (x0.wrapping_add(520usize) as *const u32).read_unaligned().wrapping_sub(t6);
		return res;
	}
	let mut t7: bool = x4 == 4u32;
	if t7 {
		t7 = (x2.wrapping_add(364usize) as *const u32).read_unaligned() == 0u32;
	}
	if t7 {
		res = 0u32;
		return res;
	}
	if ((x5) != (0u32)) {
		res = (x0.wrapping_add(528usize) as *const u32).read_unaligned().wrapping_mul((x3.wrapping_add(320usize) as *const u32).read_unaligned());
		return res;
	}
	let t8 = id97af64fc56f8a79(l, lid0, live, x2);
	res = (x0.wrapping_add(528usize) as *const u32).read_unaligned().wrapping_mul(t8);
	return res;
}

/// `text_next`.
pub(super) unsafe fn i8085fc318a6d94b6(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32) -> R<2> {
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b as *const u8, t1, 40);
	let t3 = iota(x0i);
	let t4 = ix_on(live, t3);
	let t5 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t4, 40);
	let t6 = cge_r(t2, t5);
	let t7 = live & t6;
	{
		let t8 = Z2;
		res = bsl_r(t7, t8, res);
		live = live & !t7;
	}
	if any(&live) {
		let t9 = ix_on(live, t3);
		let t10 = ld_u64(x0b as *const u8, t9, 40);
		let t11 = ix_on(live, t0);
		let t12 = ld_u32(x1b as *const u8, t11, 40);
		let t13 = t12;
		let t14 = splat(1u32);
		let t15 = t12 + t14;
		let t16 = words2(t0);
		stj_u32(live, t15, |j| (x1b as *mut u8).add(t16[j] as usize * 40));
		let t17: R<2> = lo(t13);
		let t18 = t10 + cat_w(t17, Z2);
		x3 = lda_u8(t18, live);
		let t19 = ix_on(live, t3);
		let t20 = ld_u8(x0b.wrapping_add(16u64 as usize) as *const u8, t19, 40);
		let t21: R<2> = R(core::array::from_fn(|r| vceqzq_u32(t20[r])));
		let t22 = splat(92u32);
		let t23 = cne_r(x3, t22);
		let t24 = t21 | t23;
		let t25 = live & t24;
		if any(&t25) {
			let t26 = splat(128u32);
			let t27 = clt_r(x3, t26);
			let mut t28 = Z2;
			let t29 = t25 & t27;
			let t30 = t25 & !t27;
			{
				t28 = bsl_r(t29, t14, t28);
			}
			{
				let t31 = splat(224u32);
				let t32 = clt_r(x3, t31);
				let mut t33 = Z2;
				let t34 = t30 & t32;
				let t35 = t30 & !t32;
				{
					let t36 = splat(2u32);
					t33 = bsl_r(t34, t36, t33);
				}
				{
					let t37 = splat(240u32);
					let t38 = clt_r(x3, t37);
					let mut t39 = Z2;
					let t40 = t35 & t38;
					let t41 = t35 & !t38;
					{
						let t42 = splat(3u32);
						t39 = bsl_r(t40, t42, t39);
					}
					{
						let t43 = splat(4u32);
						t39 = bsl_r(t41, t43, t39);
					}
					t33 = bsl_r(t35, t39, t33);
				}
				t28 = bsl_r(t30, t33, t28);
			}
			x4 = t28;
			let t44 = iota(x2i);
			let t45 = words2(t44);
			stj_u32(t25, x3, |j| (x2b as *mut u8).add(t45[j] as usize * 40));
			x5 = 1u32;
			let mut t46 = t25;
			loop {
				let t47 = splat(x5);
				let t48 = clt_r(t47, x4);
				let t49 = ix_on(t46, t0);
				let t50 = ld_u32(x1b as *const u8, t49, 40);
				let t51 = ix_on(t46, t3);
				let t52 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t51, 40);
				let t53 = clt_r(t50, t52);
				let t54 = t48 & t53;
				t46 = t46 & t54;
				if !any(&t46) { break; }
				let t55 = ix_on(t46, t44);
				let t56 = ld_u32(x2b as *const u8, t55, 40);
				let t57 = ix_on(t46, t3);
				let t58 = ld_u64(x0b as *const u8, t57, 40);
				let t59 = ix_on(t46, t0);
				let t60 = ld_u32(x1b as *const u8, t59, 40);
				let t61 = t60;
				let t62 = t60 + t14;
				let t63 = words2(t0);
				stj_u32(t46, t62, |j| (x1b as *mut u8).add(t63[j] as usize * 40));
				let t64: R<2> = lo(t61);
				let t65 = t58 + cat_w(t64, Z2);
				let t66 = lda_u8(t65, t46);
				let t67: R<2> = R(core::array::from_fn(|r| vshlq_u32(t66[r], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))));
				let t68 = t56 | t67;
				let t69 = words2(t44);
				stj_u32(t46, t68, |j| (x2b as *mut u8).add(t69[j] as usize * 40));
				let t70 = t46 & live;
				let t71 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = bsl_r(t25, x4, res);
			live = live & !t25;
		}
		if any(&live) {
			let t72 = ix_on(live, t0);
			let t73 = ld_u32(x1b as *const u8, t72, 40);
			let t74 = ix_on(live, t3);
			let t75 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t74, 40);
			let t76 = cge_r(t73, t75);
			let t77 = live & t76;
			if any(&t77) {
				let t78: R<2>;
				let t79 = bits(&t77);
				if t79.count_ones() <= 2 {
					let mut t80 = [0u32; 8];
					let mut t81 = t79;
					while t81 != 0 {
						let j = t81.trailing_zeros() as usize;
						t81 &= t81 - 1;
						let t82 = iea4ea46c36fcc1b9(l, lid0, splat(u32::MAX), 92u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
						t80[j] = t82;
					}
					t78 = regs2(t80);
				} else {
					t78 = idba3517b20a6818b(l, lid0, t77, t22, x2b, x2i);
				}
				res = bsl_r(t77, t78, res);
				live = live & !t77;
			}
			if any(&live) {
				let t83 = ix_on(live, t3);
				let t84 = ld_u64(x0b as *const u8, t83, 40);
				let t85 = ix_on(live, t0);
				let t86 = ld_u32(x1b as *const u8, t85, 40);
				let t87 = t86;
				let t88 = t86 + t14;
				let t89 = words2(t0);
				stj_u32(live, t88, |j| (x1b as *mut u8).add(t89[j] as usize * 40));
				let t90: R<2> = lo(t87);
				let t91 = t84 + cat_w(t90, Z2);
				x6 = lda_u8(t91, live);
				let t92 = R([vdupq_n_u32(6), vdupq_n_u32(6)]);
				let t93: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(117u32)), vdupq_n_u32(5), t92[r])));
				let t94: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(114u32)), vdupq_n_u32(4), t93[r])));
				let t95: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(116u32)), vdupq_n_u32(3), t94[r])));
				let t96: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(110u32)), vdupq_n_u32(2), t95[r])));
				let t97: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(92u32)), vdupq_n_u32(1), t96[r])));
				let t98: R<2> = R(core::array::from_fn(|r| vbslq_u32(vceqq_u32(x6[r], vdupq_n_u32(34u32)), Z, t97[r])));
				let t99 = t98;
				't100: {
					let t101: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t99[r], Z))));
					if any(&t101) {
						let t102: R<2>;
						let t103 = bits(&t101);
						if t103.count_ones() <= 2 {
							let mut t104 = [0u32; 8];
							let mut t105 = t103;
							while t105 != 0 {
								let j = t105.trailing_zeros() as usize;
								t105 &= t105 - 1;
								let t106 = iea4ea46c36fcc1b9(l, lid0, splat(u32::MAX), 34u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t104[j] = t106;
							}
							t102 = regs2(t104);
						} else {
							let t107 = splat(34u32);
							t102 = idba3517b20a6818b(l, lid0, t101, t107, x2b, x2i);
						}
						res = bsl_r(t101, t102, res);
						live = live & !t101;
					}
					let t108: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t99[r], vdupq_n_u32(1)))));
					if any(&t108) {
						let t109: R<2>;
						let t110 = bits(&t108);
						if t110.count_ones() <= 2 {
							let mut t111 = [0u32; 8];
							let mut t112 = t110;
							while t112 != 0 {
								let j = t112.trailing_zeros() as usize;
								t112 &= t112 - 1;
								let t113 = iea4ea46c36fcc1b9(l, lid0, splat(u32::MAX), 92u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t111[j] = t113;
							}
							t109 = regs2(t111);
						} else {
							t109 = idba3517b20a6818b(l, lid0, t108, t22, x2b, x2i);
						}
						res = bsl_r(t108, t109, res);
						live = live & !t108;
					}
					let t114: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t99[r], vdupq_n_u32(2)))));
					if any(&t114) {
						let t115: R<2>;
						let t116 = bits(&t114);
						if t116.count_ones() <= 2 {
							let mut t117 = [0u32; 8];
							let mut t118 = t116;
							while t118 != 0 {
								let j = t118.trailing_zeros() as usize;
								t118 &= t118 - 1;
								let t119 = iea4ea46c36fcc1b9(l, lid0, splat(u32::MAX), 10u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t117[j] = t119;
							}
							t115 = regs2(t117);
						} else {
							let t120 = splat(10u32);
							t115 = idba3517b20a6818b(l, lid0, t114, t120, x2b, x2i);
						}
						res = bsl_r(t114, t115, res);
						live = live & !t114;
					}
					let t121: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t99[r], vdupq_n_u32(3)))));
					if any(&t121) {
						let t122: R<2>;
						let t123 = bits(&t121);
						if t123.count_ones() <= 2 {
							let mut t124 = [0u32; 8];
							let mut t125 = t123;
							while t125 != 0 {
								let j = t125.trailing_zeros() as usize;
								t125 &= t125 - 1;
								let t126 = iea4ea46c36fcc1b9(l, lid0, splat(u32::MAX), 9u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t124[j] = t126;
							}
							t122 = regs2(t124);
						} else {
							let t127 = splat(9u32);
							t122 = idba3517b20a6818b(l, lid0, t121, t127, x2b, x2i);
						}
						res = bsl_r(t121, t122, res);
						live = live & !t121;
					}
					let t128: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t99[r], vdupq_n_u32(4)))));
					if any(&t128) {
						let t129: R<2>;
						let t130 = bits(&t128);
						if t130.count_ones() <= 2 {
							let mut t131 = [0u32; 8];
							let mut t132 = t130;
							while t132 != 0 {
								let j = t132.trailing_zeros() as usize;
								t132 &= t132 - 1;
								let t133 = iea4ea46c36fcc1b9(l, lid0, splat(u32::MAX), 13u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t131[j] = t133;
							}
							t129 = regs2(t131);
						} else {
							let t134 = splat(13u32);
							t129 = idba3517b20a6818b(l, lid0, t128, t134, x2b, x2i);
						}
						res = bsl_r(t128, t129, res);
						live = live & !t128;
					}
					let t135: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t99[r], vdupq_n_u32(5)))));
					if any(&t135) {
						let t136: R<2>;
						let t137 = bits(&t135);
						if t137.count_ones() <= 2 {
							let mut t138 = [0u32; 8];
							let mut t139 = t137;
							while t139 != 0 {
								let j = t139.trailing_zeros() as usize;
								t139 &= t139 - 1;
								let t140 = i950209009d5215f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40)), (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t138[j] = t140;
							}
							t136 = regs2(t138);
						} else {
							t136 = i2c3802fc8bd18872(l, lid0, t135, x0b, x0i, x1b, x1i);
						}
						x7 = bsl_r(t135, t136, x7);
						let t141 = splat(4294967295u32);
						let t142 = ceq_r(x7, t141);
						let mut t143 = Z2;
						let t144 = t135 & t142;
						let t145 = t135 & !t142;
						{
							t143 = bsl_r(t144, t141, t143);
						}
						if any(&t145) {
							let t146: R<2>;
							let t147 = bits(&t145);
							if t147.count_ones() <= 2 {
								let t148 = words2(x7);
								let mut t149 = [0u32; 8];
								let mut t150 = t147;
								while t150 != 0 {
									let j = t150.trailing_zeros() as usize;
									t150 &= t150 - 1;
									let t151 = iea4ea46c36fcc1b9(l, lid0, splat(u32::MAX), t148[j], (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
									t149[j] = t151;
								}
								t146 = regs2(t149);
							} else {
								t146 = idba3517b20a6818b(l, lid0, t145, x7, x2b, x2i);
							}
							t143 = bsl_r(t145, t146, t143);
						}
						res = bsl_r(t135, t143, res);
						live = live & !t135;
					}
					let t152: R<2> = R(core::array::from_fn(|r| vandq_u32(live[r], vcleq_u32(t99[r], vdupq_n_u32(6)))));
					if any(&t152) {
						let t153 = ix_on(t152, t0);
						let t154 = ld_u32(x1b as *const u8, t153, 40);
						let t155 = t154;
						let t156 = t154 - t14;
						let t157 = words2(t0);
						stj_u32(t152, t156, |j| (x1b as *mut u8).add(t157[j] as usize * 40));
						let t158: R<2>;
						let t159 = bits(&t152);
						if t159.count_ones() <= 2 {
							let mut t160 = [0u32; 8];
							let mut t161 = t159;
							while t161 != 0 {
								let j = t161.trailing_zeros() as usize;
								t161 &= t161 - 1;
								let t162 = iea4ea46c36fcc1b9(l, lid0, splat(u32::MAX), 92u32, (x2b as *const u8).wrapping_add((x2i.wrapping_add(j as u32) as usize).wrapping_mul(40)));
								t160[j] = t162;
							}
							t158 = regs2(t160);
						} else {
							t158 = idba3517b20a6818b(l, lid0, t152, t22, x2b, x2i);
						}
						res = bsl_r(t152, t158, res);
						live = live & !t152;
					}
				}
			}
		}
	}
	res
}

/// `sk_register`.
pub(super) unsafe fn i80c36ebfa4a2e5c8(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32) -> u8 {
	let mut x2: u32 = 0;
	let mut live = k;
	let mut res: u8 = 0;
	if !any(&live) { return res; }
	x2 = 32u32;
	't0: loop {
		if !(x2 > 0u32) { break; }
		if (((x0.wrapping_add(51536usize).wrapping_add(((((((x1).wrapping_mul(32u32)).wrapping_add(x2)).wrapping_sub(1u32)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) > (0u32)) {
			res = x2 as u8;
			return res;
		}
		let t1 = x2;
		x2 = x2.wrapping_sub(1u32);
	}
	res = 0u8;
	return res;
}

/// `sk_log2_q30`.
pub(super) unsafe fn i80d8433f1d113168(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: R<2>) -> R<4> {
	let mut x4: u32 = 0;
	let [mut x1, mut x2, mut x3] = [Z4; 3];
	let mut live = k;
	let mut res = Z4;
	let t0: R<2> = lo(x0i);
	let t1 = splat64(x0b as usize as u64) + cat_w(t0, Z2);
	let t2 = cat_w(lo(t1), hi(t1));
	let t3 = i0cfeab65699c236e(l, lid0, live, t2);
	let t4: R<2> = lo(t3);
	x1 = splat64(63u64) - cat_w(t4, Z2);
	let t5: R<2> = lo(x0i);
	let t6 = splat64(x0b as usize as u64) + cat_w(t5, Z2);
	let t7 = cat_w(lo(t6), hi(t6));
	let t8 = shl64(t7, 30u64 as u32);
	let t9: R<2> = lo(x1);
	x2 = shrv64(t8, t9);
	x3 = splat64(0u64);
	x4 = 0u32;
	loop {
		if !(x4 < 30u32) { break; }
		let t10 = x2 * x2;
		x2 = shr64(t10, 30u64 as u32);
		x3 = shl64(x3, 1u64 as u32);
		let t11 = ge64(x2, splat64(1u64.wrapping_shl(31u64 as u32)));
		let t12 = live & t11;
		{
			let t13 = shr64(x2, 1u64 as u32);
			x2 = bsl_w(t12, t13, x2);
			let t14 = x3 | splat64(1u64);
			x3 = bsl_w(t12, t14, x3);
		}
		let t15 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t16 = shl64(x1, 30u64 as u32);
	res = t16 | x3;
	return res;
}

/// `ranged_get`.
pub(super) unsafe fn i80d994ca27dbd6c7(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let [mut x5, mut x6] = [Z2; 2];
	let [mut x3, mut x4, mut x7, mut x8] = [Z4; 4];
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(8u32);
	let t1 = i1c43e472eaa43ec5(l, lid0, live, x0, t0, 4u32);
	let t2: R<2> = lo(t1);
	let t3 = x0 + cat_w(t2, Z2);
	let t4 = splat(24u32);
	let t5 = x2 * t4;
	let t6: R<2> = lo(t5);
	x3 = t3 + cat_w(t6, Z2);
	let t7 = addrs_w(x3, live);
	let t8 = splat(16u32);
	let t9 = i1c43e472eaa43ec5(l, lid0, live, x3, t8, 8u32);
	let t10: R<2> = lo(t9);
	x4 = x3 + cat_w(t10, Z2);
	let t11 = addrs_w(x4, live);
	x5 = R(core::array::from_fn(|r| vshlq_u32(x1[r], vnegq_s32(vdupq_n_s32((12u32 & 31) as i32)))));
	let t12 = splat(4095u32);
	x6 = x1 & t12;
	let t13 = x3 + splat64(8u64);
	let t14: [usize; 8] = core::array::from_fn(|j| t7[j].wrapping_add(8u64 as u64 as usize));
	let t15 = ldj_u32(|j| (t14[j] as *const u8) as *const u8);
	let t16 = splat(1u32);
	let t17 = ceq_r(t15, t16);
	let t18 = live & t17;
	if any(&t18) {
		let t19 = splat(64u32);
		let t20 = x5 * t19;
		let t21: R<2> = lo(t20);
		let t22 = x4 + cat_w(t21, Z2);
		let t23: R<4>;
		let t24 = bits(&t18);
		if t24.count_ones() <= 2 {
			let t25 = words4(t22);
			let t26 = words2(x6);
			let mut t27 = [0u32; 16];
			let mut t28 = t24;
			while t28 != 0 {
				let j = t28.trailing_zeros() as usize;
				t28 &= t28 - 1;
				let t29 = i858d8ff0e83197a8(l, lid0, splat(u32::MAX), ((t25[8 + j] as u64) << 32 | t25[j] as u64) as u64 as usize as *const u8, t26[j]);
				let t30: u64 = t29 as u64;
				t27[j] = t30 as u32;
				t27[8 + j] = (t30 >> 32) as u32;
			}
			t23 = regs4(t27);
		} else {
			t23 = i9429ea1a8ac414d9(l, lid0, t18, t22, x6);
		}
		res = bsl_w(t18, t23, res);
		live = live & !t18;
	}
	if any(&live) {
		let t31 = splat(2u32);
		let t32 = t31 * x5;
		let t33 = splat(64u32);
		let t34 = t32 * t33;
		let t35: R<2> = lo(t34);
		let t36 = x4 + cat_w(t35, Z2);
		let t37: R<4>;
		let t38 = bits(&live);
		if t38.count_ones() <= 2 {
			let t39 = words4(t36);
			let t40 = words2(x6);
			let mut t41 = [0u32; 16];
			let mut t42 = t38;
			while t42 != 0 {
				let j = t42.trailing_zeros() as usize;
				t42 &= t42 - 1;
				let t43 = i858d8ff0e83197a8(l, lid0, splat(u32::MAX), ((t39[8 + j] as u64) << 32 | t39[j] as u64) as u64 as usize as *const u8, t40[j]);
				let t44: u64 = t43 as u64;
				t41[j] = t44 as u32;
				t41[8 + j] = (t44 >> 32) as u32;
			}
			t37 = regs4(t41);
		} else {
			t37 = i9429ea1a8ac414d9(l, lid0, live, t36, x6);
		}
		x7 = t37;
		let t45 = t31 * x5;
		let t46 = t45 + t16;
		let t47 = t46 * t33;
		let t48: R<2> = lo(t47);
		let t49 = x4 + cat_w(t48, Z2);
		let t50: R<4>;
		let t51 = bits(&live);
		if t51.count_ones() <= 2 {
			let t52 = words4(t49);
			let t53 = words2(x6);
			let mut t54 = [0u32; 16];
			let mut t55 = t51;
			while t55 != 0 {
				let j = t55.trailing_zeros() as usize;
				t55 &= t55 - 1;
				let t56 = i858d8ff0e83197a8(l, lid0, splat(u32::MAX), ((t52[8 + j] as u64) << 32 | t52[j] as u64) as u64 as usize as *const u8, t53[j]);
				let t57: u64 = t56 as u64;
				t54[j] = t57 as u32;
				t54[8 + j] = (t57 >> 32) as u32;
			}
			t50 = regs4(t54);
		} else {
			t50 = i9429ea1a8ac414d9(l, lid0, live, t49, x6);
		}
		x8 = t50;
		let t58 = x3 + splat64(4u64);
		let t59: [usize; 8] = core::array::from_fn(|j| t7[j].wrapping_add(4u64 as u64 as usize));
		let t60 = ldj_u32(|j| (t59[j] as *const u8) as *const u8);
		let t61: R<2> = lo(t60);
		let t62 = shlv64(x7, t61);
		let t63 = t62 | x8;
		res = bsl_w(live, t63, res);
		live = live & !live;
	}
	res
}

/// `st_col`.
#[inline]
pub(super) unsafe fn i810d499c41928af9(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = x0.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(x1))));
	return res;
}

/// `ukl_atomic_cas`.
#[inline]
pub(super) unsafe fn i813e3ae44051dae3(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let mut t0 = [0u32; 8];
	let t1 = words2(live);
	for j in 0..8 { if t1[j] != 0 { t0[j] = AtomicU32::from_ptr(x0 as *mut u32).compare_exchange(x1 as u32, x2 as u32, Relaxed, Relaxed).unwrap_or_else(|x| x) as u32; } }
	res = R([vld1q_u32(t0.as_ptr().add(0)), vld1q_u32(t0.as_ptr().add(4))]);
	return res;
}

/// `scan_gather`.
pub(super) unsafe fn i81449de98578a493(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: *const u8, x2: R<2>, x3: R<2>, x4: u32, x5: *const u8, x6: u32, x7: u32, arg8: *const u8) -> u64 {
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x13, mut x14_0, mut x14_4] = [Z2; 3];
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	x9 = 0u32;
	let t0 = splat(x4);
	x10 = ie582e0d07ffefe09(l, lid0, live, t0, x6, arg8);
	x11 = ie582e0d07ffefe09(l, lid0, live, x3, x6, arg8);
	loop {
		let mut t1: bool = x9 < x7;
		if t1 {
			t1 = x10 < x11;
		}
		if !t1 { break; }
		x12 = x6.wrapping_add(x10);
		let t2 = iota(x12);
		let t3 = clt_r(t2, x3);
		let t4 = live & t3;
		let mut t5: R<2> = t3;
		if any(&t4) {
			let t6: R<2>;
			let t7 = bits(&t4);
			if t7.count_ones() <= 2 {
				let t8 = words2(x2);
				let mut t9 = [0u32; 8];
				let mut t10 = t7;
				while t10 != 0 {
					let j = t10.trailing_zeros() as usize;
					t10 &= t10 - 1;
					let t11 = id24ae86ab81fe725(l, lid0, x0, x1, t8[j], x12.wrapping_add(j as u32));
					t9[j] = if t11 { u32::MAX } else { 0 };
				}
				t6 = regs2(t9);
			} else {
				t6 = icd652ada8d801c58(l, lid0, t4, x0, x1, x2, t2);
			}
			t5 = bsl_r(t4, t6, t5);
		}
		x13 = t5;
		let mut t12 = Z2;
		let t13 = live & x13;
		let t14 = live & !x13;
		{
			let t15 = splat(1u32);
			t12 = bsl_r(t13, t15, t12);
		}
		{
			let t16 = Z2;
			t12 = bsl_r(t14, t16, t12);
		}
		let t17 = i0f499d605d2cc203(l, lid0, live, t12, x6, x7, arg8);
		let t18 = iota(0u32);
		let t19 = ix_on(live, t18);
		x14_0 = ld_u32((t17.as_ptr() as *const u8) as *const u8, t19, 8);
		let t20 = ix_on(live, t18);
		x14_4 = ld_u32((t17.as_ptr() as *const u8).wrapping_add(4) as *const u8, t20, 8);
		let t21 = splat(x9);
		let t22 = t21 + x14_0;
		let t23 = splat(x7);
		let t24 = clt_r(t22, t23);
		let t25 = x13 & t24;
		let t26 = live & t25;
		{
			let t27 = splat(x9);
			let t28 = t27 + x14_0;
			let t29 = words2(t28);
			stj_u32(t26, t2, |j| (x5 as *mut u32).add(t29[j] as usize) as *mut u8);
		}
		let t30 = splat(x9);
		let t31 = t30 + x14_0;
		let t32 = splat(x7);
		let t33 = cge_r(t31, t32);
		let t34 = x13 & t33;
		let mut t35 = Z2;
		let t36 = live & t34;
		let t37 = live & !t34;
		{
			t35 = bsl_r(t36, t2, t35);
		}
		{
			let t38 = splat(4294967295u32);
			t35 = bsl_r(t37, t38, t35);
		}
		x15 = i2e0b654f51d69200(l, lid0, live, t35, x6, x7, arg8);
		let t39: u32;
		if ((x15) != (4294967295u32)) {
			t39 = x15;
		} else {
			let t40: u32;
			if (((x10).wrapping_add(x7)) < (x11)) {
				t40 = x10.wrapping_add(x7);
			} else {
				t40 = x11;
			}
			t39 = t40;
		}
		let t41 = splat(t39);
		x10 = ie582e0d07ffefe09(l, lid0, live, t41, x6, arg8);
		let t42 = splat(x9);
		let t43 = t42 + x14_4;
		let t44 = splat(x7);
		let t45 = clt_r(t43, t44);
		let mut t46 = Z2;
		let t47 = live & t45;
		let t48 = live & !t45;
		{
			let t49 = splat(x9);
			let t50 = t49 + x14_4;
			t46 = bsl_r(t47, t50, t46);
		}
		{
			let t51 = splat(x7);
			t46 = bsl_r(t48, t51, t46);
		}
		x9 = ie582e0d07ffefe09(l, lid0, live, t46, x6, arg8);
	}
	i07563fa947a53de0(l, lid0, live);
	res = (x10 as u64).wrapping_shl(32u64 as u32) | (x9 as u64);
	return res;
}

/// `wv_own_set_chain`.
pub(super) unsafe fn i818d8f54b485131b(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let [mut x1, mut x2, mut x3, mut x4] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t1, 112);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t3, 112);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t5, 112);
	let t7 = Z2;
	let t8 = i3440cf059c1b5924(l, lid0, live, t4, t6, t7);
	let t9: R<2> = lo(t8);
	let t10 = t2 + cat_w(t9, Z2);
	x1 = lda_u32(t10, live);
	let t11 = ix_on(live, t0);
	let t12 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t11, 112);
	let t13 = ix_on(live, t0);
	let t14 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t13, 112);
	let t15 = ix_on(live, t0);
	let t16 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t15, 112);
	let t17 = i3235ebf0dfd9f4aa(l, lid0, live, t16, x1);
	let t18 = splat(24u32);
	let t19 = t17 + t18;
	let t20: R<2> = lo(t19);
	let t21 = t14 + cat_w(t20, Z2);
	let t22 = lda_u32(t21, live);
	x2 = i72803df6c5acb82f(l, lid0, live, t12, x1, t22);
	let t23 = ix_on(live, t0);
	let t24 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t23, 112);
	let t25 = i57573a10148c7564(l, lid0, live, t24, x2);
	let t26 = splat(6u32);
	let t27 = cne_r(t25, t26);
	let t28 = live & !t27;
	let mut t29: R<2> = t27;
	if any(&t28) {
		let t30 = ix_on(t28, t0);
		let t31 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t30, 112);
		let t32: R<2>;
		let t33 = bits(&t28);
		if t33.count_ones() <= 2 {
			let t34 = words4(t31);
			let t35 = words2(x2);
			let mut t36 = [0u32; 8];
			let mut t37 = t33;
			while t37 != 0 {
				let j = t37.trailing_zeros() as usize;
				t37 &= t37 - 1;
				let t38 = i6e4935fbf878fea9(l, lid0, splat(u32::MAX), ((t34[8 + j] as u64) << 32 | t34[j] as u64) as usize as *const u8, t35[j]);
				t36[j] = if t38 { u32::MAX } else { 0 };
			}
			t32 = regs2(t36);
		} else {
			t32 = ib20786128e90e4c4(l, lid0, t28, t31, x2);
		}
		t29 = bsl_r(t28, t32, t29);
	}
	let t39 = live & t29;
	{
		let t40 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = bsl_r(t39, t40, res);
		live = live & !t39;
	}
	if any(&live) {
		let t41 = ix_on(live, t0);
		let t42 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t41, 112);
		let t43 = ix_on(live, t0);
		let t44 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t43, 112);
		let t45: R<2>;
		let t46 = bits(&live);
		if t46.count_ones() <= 2 {
			let t47 = words4(t44);
			let t48 = words2(x2);
			let mut t49 = [0u32; 8];
			let mut t50 = t46;
			while t50 != 0 {
				let j = t50.trailing_zeros() as usize;
				t50 &= t50 - 1;
				let t51 = i363b06b5ed58c25c(l, lid0, splat(u32::MAX), ((t47[8 + j] as u64) << 32 | t47[j] as u64) as usize as *const u8, t48[j]);
				t49[j] = t51;
			}
			t45 = regs2(t49);
		} else {
			t45 = id903ea0259d66032(l, lid0, live, t44, x2);
		}
		let t52: R<2>;
		let t53 = bits(&live);
		if t53.count_ones() <= 2 {
			let t54 = words4(t42);
			let t55 = words2(t45);
			let mut t56 = [0u32; 8];
			let mut t57 = t53;
			while t57 != 0 {
				let j = t57.trailing_zeros() as usize;
				t57 &= t57 - 1;
				let t58 = i2b9699e1792e407b(l, lid0, splat(u32::MAX), ((t54[8 + j] as u64) << 32 | t54[j] as u64) as usize as *const u8, t55[j]);
				t56[j] = vgetq_lane_u32::<0>(t58[0]);
			}
			t52 = regs2(t56);
		} else {
			t52 = i1a46d011370c78c3(l, lid0, live, t42, t45);
		}
		x3 = t52;
		let t59 = splat(4294967295u32);
		let t60 = ceq_r(x3, t59);
		let mut t61 = Z2;
		let t62 = live & t60;
		let t63 = live & !t60;
		{
			t61 = bsl_r(t62, t59, t61);
		}
		if any(&t63) {
			let t64 = ix_on(t63, t0);
			let t65 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t64, 112);
			let t66: R<2>;
			let t67 = bits(&t63);
			if t67.count_ones() <= 2 {
				let t68 = words4(t65);
				let t69 = words2(x3);
				let mut t70 = [0u32; 8];
				let mut t71 = t67;
				while t71 != 0 {
					let j = t71.trailing_zeros() as usize;
					t71 &= t71 - 1;
					let t72: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(112));
					let t73 = i7c39b2c8a27be3d3(l, lid0, splat(u32::MAX), ((t68[8 + j] as u64) << 32 | t68[j] as u64) as usize as *const u8, t72, t69[j]);
					t70[j] = t73;
				}
				t66 = regs2(t70);
			} else {
				t66 = iff449c080cb7f5a0(l, lid0, t63, t65, x0b.wrapping_add(40u64 as usize), x0i, x3);
			}
			t61 = bsl_r(t63, t66, t61);
		}
		x4 = t61;
		let t74 = cne_r(x4, t59);
		let t75 = live & t74;
		let mut t76: R<2> = t74;
		if any(&t75) {
			let t77 = ix_on(t75, t0);
			let t78 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t77, 112);
			let t79 = ix_on(t75, t0);
			let t80 = ld_u32(x0b.wrapping_add(40u64 as usize).wrapping_add(28u64 as usize) as *const u8, t79, 112);
			let t81 = splat(8u32);
			let t82 = t80 * t81;
			let t83 = t82 + x4;
			let t84: R<2>;
			let t85 = bits(&t75);
			if t85.count_ones() <= 2 {
				let t86 = words4(t78);
				let t87 = words2(t83);
				let mut t88 = [0u32; 8];
				let mut t89 = t85;
				while t89 != 0 {
					let j = t89.trailing_zeros() as usize;
					t89 &= t89 - 1;
					let t90 = icc4d9245d95b658a(l, lid0, splat(u32::MAX), ((t86[8 + j] as u64) << 32 | t86[j] as u64) as usize as *const u8, t87[j]);
					t88[j] = if t90 { u32::MAX } else { 0 };
				}
				t84 = regs2(t88);
			} else {
				t84 = i8012ae76150c141c(l, lid0, t75, t78, t83);
			}
			t76 = bsl_r(t75, t84, t76);
		}
		res = bsl_r(live, t76, res);
		live = live & !live;
	}
	res
}

/// `ord_passes`.
pub(super) unsafe fn i81a1ec6efbb41758(l: &Launch, lid0: u32, k: R<2>, x0: u32) -> u32 {
	let mut x1: u32 = 0;
	let mut x2: u64 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	x1 = 0u32;
	x2 = 64u64;
	loop {
		if !(x2 < (x0 as u64)) { break; }
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
		x2 = x2.wrapping_mul(16u64);
	}
	res = x1;
	return res;
}

/// `member_kills_n`.
pub(super) unsafe fn i81b359a77dc94dac(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> u32 {
    let a0: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
    let a1: u32 = (x0.wrapping_add(48usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(44usize) as *const u32).read_unaligned();
    let a3: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0: u32;
	if a0 {
		t0 = a1.wrapping_sub(a2);
	} else {
		let t1 = i75e0822080ef6781(l, lid0, live, a3);
		let t2 = i155e2e3d3c310fd2(l, lid0, live, a3);
		t0 = t1.wrapping_sub(t2);
	}
	res = t0;
	return res;
}

/// `clif_f16_columns`.
#[inline]
pub(super) unsafe fn i81d4b4ae07135b6b(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<4>, x2: u32) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	res = iac9fa283c5a82b22(l, lid0, live, x0, x1, 20u32.wrapping_add(4u32.wrapping_mul(x2)));
	return res;
}

/// `wv_bound`.
pub(super) unsafe fn i81ed58b0db4080a9(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: u32, x9: R<2>, x10: u32) -> R<2> {
	let mut x13: u32 = 0;
	let [mut x11, mut x12, mut x14, mut x15] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	x11 = i57573a10148c7564(l, lid0, live, t0, x9);
	let t1 = i9bf1d2051ef4eca5(l, lid0, live, x11);
	let t2 = live & t1;
	if any(&t2) {
		let t3 = splat64(0u64);
		let t4 = Z2;
		let t5 = ib44e12bbe29473d5(l, lid0, t2, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, t3, t4);
		res = bsl_r(t2, t5, res);
		live = live & !t2;
	}
	if any(&live) {
		let t6: R<2>;
		let t7 = bits(&live);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 0u32);
				t8[j] = t10;
			}
			t6 = regs2(t8);
		} else {
			let t11 = splat64(x7 as usize as u64);
			let t12 = iota(x8);
			let t13 = Z2;
			t6 = i3440cf059c1b5924(l, lid0, live, t11, t12, t13);
		}
		let t14 = ix_on(live, t6);
		let t15 = ld_u32(x7 as *const u8, t14, 1);
		let t16: R<2>;
		let t17 = bits(&live);
		if t17.count_ones() <= 2 {
			let t18 = words2(t15);
			let mut t19 = [0u32; 8];
			let mut t20 = t17;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = ic9e63fa5ddec24e2(l, lid0, splat(u32::MAX), x1, t18[j]);
				t19[j] = t21;
			}
			t16 = regs2(t19);
		} else {
			t16 = i5ea6efd146c1e7fe(l, lid0, live, x1, t15);
		}
		let t22 = Z2;
		let t23 = ceq_r(t16, t22);
		let t24 = live & t23;
		if any(&t24) {
			let t25 = splat(3u32);
			let t26 = ceq_r(x11, t25);
			let t27 = splat(4u32);
			let t28 = ceq_r(x11, t27);
			let t29 = t26 | t28;
			let t30 = t24 & t29;
			{
				let t31 = splat(1u32);
				res = bsl_r(t30, t31, res);
				live = live & !t30;
			}
			let t32 = t24 & live;
			if any(&t32) {
				let t33 = splat(1u32);
				let t34 = cne_r(x11, t33);
				let t35 = splat(2u32);
				let t36 = cne_r(x11, t35);
				let t37 = t34 & t36;
				let t38 = t32 & t37;
				if any(&t38) {
					let t39 = splat64(0u64);
					let t40 = ib44e12bbe29473d5(l, lid0, t38, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, t39, t22);
					res = bsl_r(t38, t40, res);
					live = live & !t38;
				}
				let t41 = t32 & live;
				if any(&t41) {
					let t42: R<2>;
					let t43 = bits(&t41);
					if t43.count_ones() <= 2 {
						let mut t44 = [0u32; 8];
						let mut t45 = t43;
						while t45 != 0 {
							let j = t45.trailing_zeros() as usize;
							t45 &= t45 - 1;
							let t46 = i42df9b8a8d868343(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 1u32);
							t44[j] = t46;
						}
						t42 = regs2(t44);
					} else {
						let t47 = splat64(x7 as usize as u64);
						let t48 = iota(x8);
						t42 = i3440cf059c1b5924(l, lid0, t41, t47, t48, t33);
					}
					let t49 = ix_on(t41, t42);
					x12 = ld_u32(x7 as *const u8, t49, 1);
					let t50 = iddf31b00df11b380(l, lid0, t41, arg0, x2, x12, x3);
					let t51: R<4>;
					let t52 = bits(&t41);
					if t52.count_ones() <= 2 {
						let t53 = words2(x12);
						let mut t54 = [0u32; 16];
						let mut t55 = t52;
						while t55 != 0 {
							let j = t55.trailing_zeros() as usize;
							t55 &= t55 - 1;
							let t56 = i3fb2d955a343f832(l, lid0, splat(u32::MAX), x2, t53[j]);
							let t57: u64 = t56 as u64;
							t54[j] = t57 as u32;
							t54[8 + j] = (t57 >> 32) as u32;
						}
						t51 = regs4(t54);
					} else {
						t51 = i0f38248479890c42(l, lid0, t41, x2, x12);
					}
					let t58: R<2>;
					let t59 = bits(&t41);
					if t59.count_ones() <= 2 {
						let t60 = words4(t51);
						let t61 = words2(x9);
						let mut t62 = [0u32; 8];
						let mut t63 = t59;
						while t63 != 0 {
							let j = t63.trailing_zeros() as usize;
							t63 &= t63 - 1;
							let t64: *const u8 = ((t50.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t65 = ifb8a3b91482cdae0(l, lid0, x1, t64, ((t60[8 + j] as u64) << 32 | t60[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t61[j]);
							t62[j] = vgetq_lane_u32::<0>(t65[0]);
						}
						t58 = regs2(t62);
					} else {
						let t66 = iota(0u32);
						let t67: R<2> = R(core::array::from_fn(|r| vmulq_u32(t66[r], vdupq_n_u32(168))));
						let t68: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t66[r], vdupq_n_u32(168))));
						let t69 = cat_w(lo(t67), lo(t68));
						let t70 = splat64((t50.as_ptr() as *const u8) as usize as u64) + t69;
						let t71 = cat_w(lo(t70), hi(t70));
						t58 = i723c65d529f6f8a4(l, lid0, t41, x1, t71, t51, x7, x8, x9);
					}
					res = bsl_r(t41, t58, res);
					live = live & !t41;
				}
			}
		}
		if any(&live) {
			let t72 = splat(1u32);
			let t73 = ceq_r(x11, t72);
			let t74 = live & t73;
			if any(&t74) {
				let t75 = splat64(x4 as usize as u64);
				let t76 = iota(x8);
				let t77 = ic10f40986f653ef1(l, lid0, t74, arg0, x1, t75, x7, t76, x6);
				let t78 = i829442d865ce6731(l, lid0, t74, t77.as_ptr() as *const u8, 0u32, x9);
				res = bsl_r(t74, t78, res);
				live = live & !t74;
			}
			if any(&live) {
				let t79 = splat(2u32);
				let t80 = ceq_r(x11, t79);
				let t81 = live & t80;
				if any(&t81) {
					x14 = t22;
					x15 = t22;
					let t82 = splat64(x4 as usize as u64);
					let t83 = iota(x8);
					let t84 = ic10f40986f653ef1(l, lid0, t81, arg0, x1, t82, x7, t83, x6);
					let t85 = t84.as_ptr() as *const u8;
					let t86 = i5ab88d051193380b(l, lid0, t81, t85, 0u32, x9, &mut x14, &mut x15);
					res = bsl_r(t81, x14, res);
					live = live & !t81;
				}
				if any(&live) {
					let t87 = splat(3u32);
					let t88 = ceq_r(x11, t87);
					let t89 = splat(4u32);
					let t90 = ceq_r(x11, t89);
					let t91 = t88 | t90;
					let t92 = live & t91;
					{
						res = bsl_r(t92, t72, res);
						live = live & !t92;
					}
					if any(&live) {
						let t93 = splat64(0u64);
						let t94 = ib44e12bbe29473d5(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, t93, t22);
						res = bsl_r(live, t94, res);
						live = live & !live;
					}
				}
			}
		}
	}
	res
}


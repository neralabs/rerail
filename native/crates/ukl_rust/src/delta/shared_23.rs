//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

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

/// `wv_xbound`.
pub(super) unsafe fn i6e2c083dc4d1a87d(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) -> R<2> {
	let mut x2 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x2 = i1a9365e6d24cc4e9(l, lid0, live, x0b, x0i, x1);
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 120);
	let t3 = splat(12u32);
	let t4 = x1 + t3;
	let t5: R<2> = lo(t4);
	let t6 = t2 + cat_w(t5, Z2);
	let t7 = lda_u32(t6, live);
	let t8 = splat(536870912u32);
	let t9 = t7 & t8;
	let t10 = Z2;
	let t11 = ceq_r(t9, t10);
	let t12 = live & t11;
	{
		res = bsl_r(t12, x2, res);
		live = live & !t12;
	}
	if any(&live) {
		let t13 = ix_on(live, t0);
		let t14 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t13, 120);
		let t15: R<2>;
		let t16 = bits(&live);
		if t16.count_ones() <= 2 {
			let t17 = words4(t14);
			let t18 = words2(x1);
			let mut t19 = [0u32; 8];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i0f1bf1c1546fc93c(l, lid0, splat(u32::MAX), ((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, t18[j]);
				t19[j] = t21;
			}
			t15 = regs2(t19);
		} else {
			t15 = i781c451ddbdf025e(l, lid0, live, t14, x1);
		}
		let t22 = splat(2u32);
		let t23 = ceq_r(t15, t22);
		let mut t24 = Z2;
		let t25 = live & t23;
		let t26 = live & !t23;
		{
			let t27 = t22 * x2;
			t24 = bsl_r(t25, t27, t24);
		}
		{
			let t28 = splat(1u32);
			let t29 = x2 + t28;
			t24 = bsl_r(t26, t29, t24);
		}
		res = bsl_r(live, t24, res);
		live = live & !live;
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

/// `wn_hash`.
pub(super) unsafe fn i6ed79ba649b7e745(l: &Launch, lid0: u32, k: R<2>, x0: R<2>, x1: &mut [R<4>; 17], x2: R<2>) -> R<2> {
	let mut x4: u32 = 0;
	let mut x3 = Z2;
	let mut x5 = Z4;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(2654435769u32);
	x3 = t0 ^ x0;
	x4 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x4);
		let t3 = clt_r(t2, x2);
		t1 = t1 & t3;
		if !any(&t1) { break; }
		let t4 = (x4 as u64).wrapping_mul(8u64) as usize / 8;
		x5 = (*x1)[t4];
		let t5: R<2> = lo(x5);
		let t6 = x3 ^ t5;
		let t7 = splat(2246822519u32);
		let t8 = t6 * t7;
		x3 = bsl_r(t1, t8, x3);
		let t9 = shr64(x5, 32u64 as u32);
		let t10: R<2> = lo(t9);
		let t11 = x3 ^ t10;
		let t12 = splat(3266489917u32);
		let t13 = t11 * t12;
		x3 = bsl_r(t1, t13, x3);
		let t14 = t1 & live;
		let t15 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t16: R<2> = R(core::array::from_fn(|r| vshlq_u32(x3[r], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))));
	res = x3 ^ t16;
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

/// `st_key_ar`.
pub(super) unsafe fn i6ef72e7722b16952(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: R<2>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = splat64(x0 as usize as u64);
	let t1 = icbe997ebadc373c4(l, lid0, live, t0, x1);
	let t2 = ib8b2640ec058dfff(l, lid0, live, x0, x1);
	let mut t3 = Z2;
	let t4 = live & t2;
	let t5 = live & !t2;
	{
		let t6 = splat(1u32);
		t3 = bsl_r(t4, t6, t3);
	}
	{
		let t7 = Z2;
		t3 = bsl_r(t5, t7, t3);
	}
	res = t1 - t3;
	return res;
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

/// `ch_agg_rel`.
#[inline]
pub(super) unsafe fn i71750972badcb608(l: &Launch, lid0: u32, k: R<2>, x0: u32, x1: u32, x2: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = (2147483648u32 | x0.wrapping_shl(8u32 as u32)) | 4u32.wrapping_mul(x1).wrapping_add(x2);
	return res;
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

/// `wv_wclaim`.
#[inline(never)]
pub(super) unsafe fn i71dfc7df81428290(l: &Launch, lid0: u32, k: R<2>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: R<2>, x9: u32, x10: u32, x11: &mut [R<2>; 6]) -> R<2> {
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
		let t10 = i319e2496cfc316f5(l, lid0, t8, x1, x4, x6, x8, x9, x10, &mut (*x11));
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
		x13 = i73dd01ec948a113e(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x12, (*x11)[1], (*x11)[4], x9, x10);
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

/// `ch_ar_x`.
pub(super) unsafe fn i7210498683b14960(l: &Launch, lid0: u32, k: R<2>, x0: R<4>, x1: R<2>, x2: R<2>) -> R<4> {
	let mut live = k;
	let mut res = Z4;
	if !any(&live) { return res; }
	let t0 = splat(48u32);
	let t1 = x1 + t0;
	let t2 = splat(8u32);
	let t3 = t2 * x2;
	let t4 = t1 + t3;
	let t5: R<2> = lo(t4);
	let t6 = x0 + cat_w(t5, Z2);
	res = lda_u64(t6, live);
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

/// `probe_open`.
pub(super) unsafe fn i7226f928743f31d4(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32, x1: R<2>) {
	let mut x2: u32 = 0;
	let mut x6: u32 = 0;
	let mut x9: u32 = 0;
	let mut x15: u32 = 0;
	let mut x17: u32 = 0;
	let [mut x4, mut x5, mut x10, mut x12, mut x13, mut x14, mut x19, mut x20, mut x21, mut x8_0, mut x8_4] = [Z2; 11];
	let [mut x3, mut x7, mut x11, mut x16, mut x18] = [Z4; 5];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b as *const u8, t1, 208);
	let t3 = ief9a5e5d927dcf60(l, lid0, live, t2, x1);
	let t4 = words2(live);
	for j in 0..8 { if t4[j] != 0 { core::ptr::copy(((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), (x0b.wrapping_add(16u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 80); } }
	let t5 = words2(t0);
	stj_u32(live, x1, |j| (x0b.wrapping_add(144u64 as usize) as *mut u8).add(t5[j] as usize * 208));
	let t6 = iota(0u32);
	let t7 = ix_on(live, t6);
	let t8 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t7, 80);
	let t9 = words2(t0);
	stj_u32(live, t8, |j| (x0b.wrapping_add(148u64 as usize) as *mut u8).add(t9[j] as usize * 208));
	let t10 = ix_on(live, t6);
	let t11 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t10, 80);
	let t12 = words2(t0);
	stj_u32(live, t11, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t12[j] as usize * 208));
	let t13 = ix_on(live, t6);
	let t14 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t13, 80);
	let t15 = words2(t0);
	stj_u32(live, t14, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t15[j] as usize * 208));
	let t16 = splat(2u32);
	let t17 = words2(t0);
	stj_u32(live, t16, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t17[j] as usize * 208));
	let t18 = ix_on(live, t6);
	let t19 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t18, 80);
	let t20 = ix_on(live, t6);
	let t21 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t20, 80);
	let t22 = ceq_r(t19, t21);
	let t23 = ix_on(live, t0);
	let t24 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t23, 208);
	let t25 = Z2;
	let t26 = ceq_r(t24, t25);
	let t27 = ix_on(live, t0);
	let t28 = ld_u32(x0b.wrapping_add(184u64 as usize) as *const u8, t27, 208);
	let t29 = splat(4294967295u32);
	let t30 = ceq_r(t28, t29);
	let t31 = t26 & t30;
	let t32 = t22 | t31;
	let t33 = live & t32;
	{
		live = live & !t33;
	}
	if any(&live) {
		let t34 = ix_on(live, t6);
		let t35 = ld_u8((t3.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t34, 80);
		let t36 = tst_r(t35, t35);
		let t37 = live & t36;
		if any(&t37) {
			let t38 = ix_on(t37, t0);
			let t39 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t38, 208);
			let t40 = ceq_r(t39, t25);
			let t41 = t37 & t40;
			{
				live = live & !t41;
			}
			let t42 = t37 & live;
			if any(&t42) {
				let t43: R<2>;
				let t44 = bits(&t42);
				if t44.count_ones() <= 2 {
					let mut t45 = [0u32; 8];
					let mut t46 = t44;
					while t46 != 0 {
						let j = t46.trailing_zeros() as usize;
						t46 &= t46 - 1;
						let t47 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), 0u32);
						t45[j] = t47;
					}
					t43 = regs2(t45);
				} else {
					let t48: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
					let t49: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
					let t50 = cat_w(lo(t48), lo(t49));
					let t51 = splat64(x0b as usize as u64) + t50;
					let t52 = cat_w(lo(t51), hi(t51));
					t43 = icf0024cbfeca44f8(l, lid0, t42, t52, t25);
				}
				let t53 = splat(16u32);
				let t54 = clt_r(t43, t53);
				let mut t55 = Z4;
				let t56 = t42 & t54;
				let t57 = t42 & !t54;
				if any(&t56) {
					let t58 = ix_on(t56, t6);
					let t59 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t58, 80);
					let t60: R<2>;
					let t61 = bits(&t56);
					if t61.count_ones() <= 2 {
						let mut t62 = [0u32; 8];
						let mut t63 = t61;
						while t63 != 0 {
							let j = t63.trailing_zeros() as usize;
							t63 &= t63 - 1;
							let t64 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), 0u32);
							t62[j] = t64;
						}
						t60 = regs2(t62);
					} else {
						let t65: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
						let t66: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
						let t67 = cat_w(lo(t65), lo(t66));
						let t68 = splat64(x0b as usize as u64) + t67;
						let t69 = cat_w(lo(t68), hi(t68));
						t60 = icf0024cbfeca44f8(l, lid0, t56, t69, t25);
					}
					let t70 = splat(8u32);
					let t71 = t70 * t60;
					let t72 = splat(648u32);
					let t73 = t72 + t71;
					let t74: R<2> = lo(t73);
					let t75 = t59 + cat_w(t74, Z2);
					let t76 = lda_u64(t75, t56);
					t55 = bsl_w(t56, t76, t55);
				}
				{
					let t77 = splat64(0u64);
					t55 = bsl_w(t57, t77, t55);
				}
				x3 = t55;
				let t78 = eq64(x3, splat64(0u64));
				let t79 = t42 & t78;
				{
					live = live & !t79;
				}
				let t80 = t42 & live;
				if any(&t80) {
					let t81 = ix_on(t80, t6);
					let t82 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t81, 80);
					let t83 = t82 + splat64(632u64);
					x4 = lda_u32(t83, t80);
					let t84 = splat(3u32);
					let t85 = words2(t0);
					stj_u32(t80, t84, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t85[j] as usize * 208));
					let t86: R<4>;
					let t87 = bits(&t80);
					if t87.count_ones() <= 2 {
						let t88 = words4(x3);
						let t89 = words2(x4);
						let mut t90 = [0u32; 16];
						let mut t91 = t87;
						while t91 != 0 {
							let j = t91.trailing_zeros() as usize;
							t91 &= t91 - 1;
							let t92 = ie86df168e04c778f(l, lid0, splat(u32::MAX), (t88[8 + j] as u64) << 32 | t88[j] as u64, t89[j]);
							let t93: u64 = t92;
							t90[j] = t93 as u32;
							t90[8 + j] = (t93 >> 32) as u32;
						}
						t86 = regs4(t90);
					} else {
						t86 = ib9319917d47ffa77(l, lid0, t80, x3, x4);
					}
					let t94 = words2(t0);
					stj_u64(t80, t86, |j| (x0b.wrapping_add(176u64 as usize) as *mut u8).add(t94[j] as usize * 208));
					let t95 = ix_on(t80, t6);
					let t96 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t95, 80);
					let t97: R<4>;
					let t98 = bits(&t80);
					if t98.count_ones() <= 2 {
						let mut t99 = [0u32; 16];
						let mut t100 = t98;
						while t100 != 0 {
							let j = t100.trailing_zeros() as usize;
							t100 &= t100 - 1;
							let t101 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), 0u32);
							let t102: u64 = t101 as u64;
							t99[j] = t102 as u32;
							t99[8 + j] = (t102 >> 32) as u32;
						}
						t97 = regs4(t99);
					} else {
						let t103: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
						let t104: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
						let t105 = cat_w(lo(t103), lo(t104));
						let t106 = splat64(x0b as usize as u64) + t105;
						let t107 = cat_w(lo(t106), hi(t106));
						t97 = i67f0783701390ef3(l, lid0, t80, t107, 0u32);
					}
					let t108: R<2>;
					let t109 = bits(&t80);
					if t109.count_ones() <= 2 {
						let t110 = words4(t97);
						let t111 = words2(x4);
						let mut t112 = [0u32; 8];
						let mut t113 = t109;
						while t113 != 0 {
							let j = t113.trailing_zeros() as usize;
							t113 &= t113 - 1;
							let t114 = i0564154e4e0dd4d3(l, lid0, splat(u32::MAX), ((t110[8 + j] as u64) << 32 | t110[j] as u64) as i64, t111[j]);
							t112[j] = t114;
						}
						t108 = regs2(t112);
					} else {
						t108 = i6d69a71eb8b38c81(l, lid0, t80, t97, x4);
					}
					let t115 = splat(4u32);
					let t116 = t115 * t108;
					let t117: R<2> = lo(t116);
					let t118 = x3 + cat_w(t117, Z2);
					let t119 = t96 + t118;
					let t120 = lda_u32(t119, t80);
					let t121 = words2(t0);
					stj_u32(t80, t120, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t121[j] as usize * 208));
					let t122 = words2(t0);
					stj_u32(t80, t25, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t122[j] as usize * 208));
					live = live & !t80;
				}
			}
		}
		if any(&live) {
			let t123 = ix_on(live, t0);
			let t124 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t123, 208);
			let t125 = cne_r(t124, t25);
			let t126 = live & t125;
			let mut t127: R<2> = t125;
			if any(&t126) {
				let t128: R<2>;
				let t129 = bits(&t126);
				if t129.count_ones() <= 2 {
					let t130 = words2(x1);
					let mut t131 = [0u32; 8];
					let mut t132 = t129;
					while t132 != 0 {
						let j = t132.trailing_zeros() as usize;
						t132 &= t132 - 1;
						let t133 = ica391756c013cc73(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), t130[j]);
						t131[j] = if t133 { u32::MAX } else { 0 };
					}
					t128 = regs2(t131);
				} else {
					t128 = i8f440a4f0255d90c(l, lid0, t126, x0b, x0i, x1);
				}
				let t134 = !t128;
				t127 = bsl_r(t126, t134, t127);
			}
			let t135 = live & t127;
			if any(&t135) {
				let t136 = ix_on(t135, t0);
				let t137 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t136, 208);
				let t138 = words2(t0);
				stj_u32(t135, t137, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t138[j] as usize * 208));
				live = live & !t135;
			}
			if any(&live) {
				let t139 = i39accb3d71732151(l, lid0, live, x0b, x0i, t3.as_ptr() as *const u8, 0u32);
				let t140 = live & t139;
				{
					live = live & !t140;
				}
				if any(&live) {
					let t141 = ix_on(live, t0);
					let t142 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t141, 208);
					let t143 = ceq_r(t142, t25);
					let t144 = live & t143;
					{
						live = live & !t144;
					}
					if any(&live) {
						x5 = t25;
						let mut t145 = live;
						loop {
							let t146 = ix_on(t145, t0);
							let t147 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t146, 208);
							let t148 = clt_r(x5, t147);
							let t149 = ix_on(t145, t6);
							let t150 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(56u64 as usize) as *const u8, t149, 80);
							let t151 = clt_r(x5, t150);
							let t152 = t148 & t151;
							let t153 = t145 & t152;
							let mut t154: R<2> = t152;
							if any(&t153) {
								let t155 = ix_on(t153, t6);
								let t156 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t155, 80);
								let t157: R<2> = lo(x5);
								let t158 = t156 + cat_w(t157, Z2);
								let t159 = lda_u8(t158, t153);
								let t160: R<2>;
								let t161 = bits(&t153);
								if t161.count_ones() <= 2 {
									let t162 = words2(x5);
									let mut t163 = [0u32; 8];
									let mut t164 = t161;
									while t164 != 0 {
										let j = t164.trailing_zeros() as usize;
										t164 &= t164 - 1;
										let t165 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), t162[j]);
										t163[j] = t165;
									}
									t160 = regs2(t163);
								} else {
									let t166: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
									let t167: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
									let t168 = cat_w(lo(t166), lo(t167));
									let t169 = splat64(x0b as usize as u64) + t168;
									let t170 = cat_w(lo(t169), hi(t169));
									t160 = icf0024cbfeca44f8(l, lid0, t153, t170, x5);
								}
								let t171 = ceq_r(t159, t160);
								t154 = bsl_r(t153, t171, t154);
							}
							t145 = t145 & t154;
							if !any(&t145) { break; }
							let t172 = x5;
							x5 = x5 - t145;
						}
						x6 = 0u32;
						let mut t173 = live;
						loop {
							let mut t174 = splat(if x6 < 2u32 { u32::MAX } else { 0 });
							if (((x6) < (2u32))) {
								let t175 = ix_on(t173, t0);
								let t176 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t175, 208);
								t174 = clt_r(x5, t176);
							}
							t173 = t173 & t174;
							if !any(&t173) { break; }
							let mut t177 = Z2;
							let mut t178 = splat(if x6 == 1u32 { u32::MAX } else { 0 });
							if (((x6) == (1u32))) {
								let t179 = ix_on(t173, t0);
								let t180 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t179, 208);
								let t181 = splat(1u32);
								t178 = ceq_r(t180, t181);
							}
							let t182 = ix_on(t173, t6);
							let t183 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t182, 80);
							let t184 = ne64(t183, splat64(0u64));
							let t185 = t178 & t184;
							let t186 = ix_on(t173, t6);
							let t187 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t186, 80);
							let t188 = cne_r(t187, t16);
							let t189 = t185 & t188;
							let t190 = t173 & t189;
							if any(&t190) {
								let t191 = ix_on(t190, t6);
								let t192 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t191, 80);
								let t193: R<2>;
								let t194 = bits(&t190);
								if t194.count_ones() <= 2 {
									let mut t195 = [0u32; 8];
									let mut t196 = t194;
									while t196 != 0 {
										let j = t196.trailing_zeros() as usize;
										t196 &= t196 - 1;
										let t197 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), 0u32);
										t195[j] = t197;
									}
									t193 = regs2(t195);
								} else {
									let t198: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
									let t199: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
									let t200 = cat_w(lo(t198), lo(t199));
									let t201 = splat64(x0b as usize as u64) + t200;
									let t202 = cat_w(lo(t201), hi(t201));
									t193 = icf0024cbfeca44f8(l, lid0, t190, t202, t25);
								}
								let t203: R<4>;
								let t204 = bits(&t190);
								if t204.count_ones() <= 2 {
									let t205 = words4(t192);
									let t206 = words2(t193);
									let mut t207 = [0u32; 16];
									let mut t208 = t204;
									while t208 != 0 {
										let j = t208.trailing_zeros() as usize;
										t208 &= t208 - 1;
										let t209 = i628b15295eef7236(l, lid0, splat(u32::MAX), ((t205[8 + j] as u64) << 32 | t205[j] as u64) as usize as *const u8, t206[j]);
										let t210: u64 = t209 as usize as u64;
										t207[j] = t210 as u32;
										t207[8 + j] = (t210 >> 32) as u32;
									}
									t203 = regs4(t207);
								} else {
									t203 = i36d67f34075042e9(l, lid0, t190, t192, t193);
								}
								x7 = t203;
								let t211 = addrs_w(x7, t190);
								let t212 = ne64(x7, splat64(0u64));
								let t213 = t190 & t212;
								if any(&t213) {
									let t214: R<4>;
									let t215 = bits(&t213);
									if t215.count_ones() <= 2 {
										let mut t216 = [0u32; 16];
										let mut t217 = t215;
										while t217 != 0 {
											let j = t217.trailing_zeros() as usize;
											t217 &= t217 - 1;
											let t218 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), 0u32);
											let t219: u64 = t218 as u64;
											t216[j] = t219 as u32;
											t216[8 + j] = (t219 >> 32) as u32;
										}
										t214 = regs4(t216);
									} else {
										let t220: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
										let t221: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
										let t222 = cat_w(lo(t220), lo(t221));
										let t223 = splat64(x0b as usize as u64) + t222;
										let t224 = cat_w(lo(t223), hi(t223));
										t214 = i67f0783701390ef3(l, lid0, t213, t224, 0u32);
									}
									let t225 = i581794477f5ef7a3(l, lid0, t213, x7, t214);
									let t226 = ix_on(t213, t6);
									let t227 = ld_u32((t225.as_ptr() as *const u8) as *const u8, t226, 8);
									x8_0 = bsl_r(t213, t227, x8_0);
									let t228 = ix_on(t213, t6);
									let t229 = ld_u32((t225.as_ptr() as *const u8).wrapping_add(4) as *const u8, t228, 8);
									x8_4 = bsl_r(t213, t229, x8_4);
									let t230 = splat(5u32);
									let t231 = words2(t0);
									stj_u32(t213, t230, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t231[j] as usize * 208));
									let t232 = x7 + splat64(136u64);
									let t233: [usize; 8] = core::array::from_fn(|j| t211[j].wrapping_add(136u64 as u64 as usize));
									let t234 = ix_on(t213, t6);
									let t235 = ld_u64((t3.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t234, 80);
									let t236 = t232 - t235;
									let t237: u64 = 1i64 as u64;
									let t238 = splat(t237 as u32);
									let t239 = splat((t237 >> 32) as u32);
									let (mut t240xl, mut t240xh, mut t240yl, mut t240yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
									vst1q_u32(t240xl.as_mut_ptr().add(0), t236[0]); vst1q_u32(t240xh.as_mut_ptr().add(0), t236[2]); vst1q_u32(t240yl.as_mut_ptr().add(0), t238[0]); vst1q_u32(t240yh.as_mut_ptr().add(0), t239[0]);
									vst1q_u32(t240xl.as_mut_ptr().add(4), t236[1]); vst1q_u32(t240xh.as_mut_ptr().add(4), t236[3]); vst1q_u32(t240yl.as_mut_ptr().add(4), t238[1]); vst1q_u32(t240yh.as_mut_ptr().add(4), t239[1]);
									for j in 0..8 { let q = (((t240xh[j] as u64) << 32 | t240xl[j] as u64) as i64).checked_div(((t240yh[j] as u64) << 32 | t240yl[j] as u64) as i64).unwrap_or(0) as u64; t240xl[j] = q as u32; t240xh[j] = (q >> 32) as u32; }
									let t241: R<2> = R([vld1q_u32(t240xl.as_ptr().add(0)), vld1q_u32(t240xl.as_ptr().add(4))]);
									let t242: R<2> = R([vld1q_u32(t240xh.as_ptr().add(0)), vld1q_u32(t240xh.as_ptr().add(4))]);
									let t243 = cat_w(t241, t242);
									let t244: R<2> = lo(t243);
									let t245 = words2(t0);
									stj_u32(t213, t244, |j| (x0b.wrapping_add(172u64 as usize) as *mut u8).add(t245[j] as usize * 208));
									let t246 = words2(t0);
									stj_u32(t213, x8_0, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t246[j] as usize * 208));
									let t247 = words2(t0);
									stj_u32(t213, x8_4, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t247[j] as usize * 208));
									live = live & !t213;
								}
							}
							let t248: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t173[r], live[r]), t177[r])));
							if any(&t248) {
								x9 = 0u32;
								let t249: R<2>;
								let t250 = bits(&t248);
								if t250.count_ones() <= 2 {
									let mut t251 = [0u32; 8];
									let mut t252 = t250;
									while t252 != 0 {
										let j = t252.trailing_zeros() as usize;
										t252 &= t252 - 1;
										let t253: *const u8 = ((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
										let t254 = i8eb4362199b4fe16(l, lid0, splat(u32::MAX), t253);
										t251[j] = t254;
									}
									t249 = regs2(t251);
								} else {
									t249 = if0d8b5b59f0be40f(l, lid0, t248, t3.as_ptr() as *const u8, 0u32);
								}
								x10 = t249;
								let mut t255 = t248;
								loop {
									let t256 = splat(x9);
									let t257 = clt_r(t256, x10);
									t255 = t255 & t257;
									if !any(&t255) { break; }
									let mut t258 = Z2;
									let t259: R<4>;
									let t260 = bits(&t255);
									if t260.count_ones() <= 2 {
										let mut t261 = [0u32; 16];
										let mut t262 = t260;
										while t262 != 0 {
											let j = t262.trailing_zeros() as usize;
											t262 &= t262 - 1;
											let t263: *const u8 = ((t3.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
											let t264 = ic74a0ba20f882411(l, lid0, splat(u32::MAX), t263, x9);
											let t265: u64 = t264 as usize as u64;
											t261[j] = t265 as u32;
											t261[8 + j] = (t265 >> 32) as u32;
										}
										t259 = regs4(t261);
									} else {
										t259 = ia40b53429d39a233(l, lid0, t255, t3.as_ptr() as *const u8, 0u32, x9);
									}
									x11 = t259;
									let t266 = addrs_w(x11, t255);
									let t267 = x11 + splat64(0u64);
									let t268: [usize; 8] = core::array::from_fn(|j| t266[j].wrapping_add(0u64 as u64 as usize));
									x12 = ldj_u32(|j| (t268[j] as *const u8) as *const u8);
									let t269 = x11 + splat64(4u64);
									let t270: [usize; 8] = core::array::from_fn(|j| t266[j].wrapping_add(4u64 as u64 as usize));
									x13 = ldj_u32(|j| (t270[j] as *const u8) as *const u8);
									let t271: R<2>;
									if ((x6) == (0u32)) {
										let t272 = ceq_r(x13, t16);
										let t273 = ix_on(t255, t0);
										let t274 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t273, 208);
										let t275 = cge_r(x12, t274);
										let t276 = t272 & t275;
										t271 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t276[r])));
									} else {
										let t277 = ceq_r(x13, t25);
										let t278 = ix_on(t255, t0);
										let t279 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t278, 208);
										let t280 = ceq_r(x12, t279);
										let t281 = t277 & t280;
										t271 = R(core::array::from_fn(|r| vshrq_n_u32::<31>(t281[r])));
									}
									x14 = tst_r(t271, t271);
									x15 = 0u32;
									let mut t282 = t255;
									loop {
										let t283 = ix_on(t282, t0);
										let t284 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t283, 208);
										let t285 = splat(x15);
										let t286 = clt_r(t285, t284);
										let t287 = t286 & x14;
										t282 = t282 & t287;
										if !any(&t282) { break; }
										let t288: R<2>;
										let t289 = bits(&t282);
										if t289.count_ones() <= 2 {
											let t290 = words4(x11);
											let mut t291 = [0u32; 8];
											let mut t292 = t289;
											while t292 != 0 {
												let j = t292.trailing_zeros() as usize;
												t292 &= t292 - 1;
												let t293 = i5420a553dc7525b2(l, lid0, splat(u32::MAX), ((t290[8 + j] as u64) << 32 | t290[j] as u64) as usize as *const u8, x15);
												t291[j] = t293;
											}
											t288 = regs2(t291);
										} else {
											let t294 = splat(x15);
											t288 = ifb0d6a70d95b3f3a(l, lid0, t282, x11, t294);
										}
										let t295: R<2>;
										let t296 = bits(&t282);
										if t296.count_ones() <= 2 {
											let mut t297 = [0u32; 8];
											let mut t298 = t296;
											while t298 != 0 {
												let j = t298.trailing_zeros() as usize;
												t298 &= t298 - 1;
												let t299 = i4d6c91b83dbac2f6(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), x15);
												t297[j] = t299;
											}
											t295 = regs2(t297);
										} else {
											let t300: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
											let t301: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
											let t302 = cat_w(lo(t300), lo(t301));
											let t303 = splat64(x0b as usize as u64) + t302;
											let t304 = cat_w(lo(t303), hi(t303));
											let t305 = splat(x15);
											t295 = icf0024cbfeca44f8(l, lid0, t282, t304, t305);
										}
										let t306 = ceq_r(t288, t295);
										x14 = bsl_r(t282, t306, x14);
										let t307 = t282 & live;
										let t308 = x15;
										x15 = x15.wrapping_add(1u32);
									}
									let t309 = !x14;
									let t310 = t255 & t309;
									if any(&t310) {
										t258 = t258 | t310;
									}
									let t311: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t255[r], live[r]), t258[r])));
									if any(&t311) {
										if ((x6) == (0u32)) {
											let t312 = splat(4u32);
											let t313 = words2(t0);
											stj_u32(t311, t312, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t313[j] as usize * 208));
											let t314: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
											let t315: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
											let t316 = cat_w(lo(t314), lo(t315));
											let t317 = splat64(x0b as usize as u64) + t316;
											let t318 = cat_w(lo(t317), hi(t317));
											i861a343857d6449d(l, lid0, t311, t318, x11);
											live = live & !t311;
										}
										let t319: R<2> = R(core::array::from_fn(|r| vbicq_u32(vandq_u32(t311[r], live[r]), t258[r])));
										if any(&t319) {
											x16 = splat64(2611923443488327891u64);
											x17 = 0u32;
											let mut t320 = t319;
											loop {
												let t321 = ix_on(t320, t0);
												let t322 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t321, 208);
												let t323 = splat(x17);
												let t324 = clt_r(t323, t322);
												t320 = t320 & t324;
												if !any(&t320) { break; }
												let t325 = ix_on(t320, t6);
												let t326 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t325, 80);
												let t327: R<4>;
												let t328 = bits(&t320);
												if t328.count_ones() <= 2 {
													let mut t329 = [0u32; 16];
													let mut t330 = t328;
													while t330 != 0 {
														let j = t330.trailing_zeros() as usize;
														t330 &= t330 - 1;
														let t331 = ic0ae91276da04f33(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(208)), x17);
														let t332: u64 = t331 as u64;
														t329[j] = t332 as u32;
														t329[8 + j] = (t332 >> 32) as u32;
													}
													t327 = regs4(t329);
												} else {
													let t333: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
													let t334: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
													let t335 = cat_w(lo(t333), lo(t334));
													let t336 = splat64(x0b as usize as u64) + t335;
													let t337 = cat_w(lo(t336), hi(t336));
													t327 = i67f0783701390ef3(l, lid0, t320, t337, x17);
												}
												let t338: R<4>;
												let t339 = bits(&t320);
												if t339.count_ones() <= 2 {
													let t340 = words4(t326);
													let t341 = words4(x16);
													let t342 = words4(t327);
													let mut t343 = [0u32; 16];
													let mut t344 = t339;
													while t344 != 0 {
														let j = t344.trailing_zeros() as usize;
														t344 &= t344 - 1;
														let t345 = i643aab572f1ef094(l, lid0, splat(u32::MAX), ((t340[8 + j] as u64) << 32 | t340[j] as u64) as usize as *const u8, 0u32, (t341[8 + j] as u64) << 32 | t341[j] as u64, (t342[8 + j] as u64) << 32 | t342[j] as u64);
														let t346: u64 = t345;
														t343[j] = t346 as u32;
														t343[8 + j] = (t346 >> 32) as u32;
													}
													t338 = regs4(t343);
												} else {
													t338 = icc0936314fd6ce59(l, lid0, t320, t326, 0u32, x16, t327);
												}
												x16 = bsl_w(t320, t338, x16);
												let t347 = t320 & live;
												let t348 = x17;
												x17 = x17.wrapping_add(1u32);
											}
											let t349 = ix_on(t319, t6);
											let t350 = ld_u64((t3.as_ptr() as *const u8) as *const u8, t349, 80);
											let t351: R<4>;
											let t352 = bits(&t319);
											if t352.count_ones() <= 2 {
												let t353 = words4(t350);
												let t354 = words4(x16);
												let mut t355 = [0u32; 16];
												let mut t356 = t352;
												while t356 != 0 {
													let j = t356.trailing_zeros() as usize;
													t356 &= t356 - 1;
													let t357 = i3e811829acc2f529(l, lid0, splat(u32::MAX), ((t353[8 + j] as u64) << 32 | t353[j] as u64) as usize as *const u8, 0u32, x9, (t354[8 + j] as u64) << 32 | t354[j] as u64);
													let t358: u64 = t357;
													t355[j] = t358 as u32;
													t355[8 + j] = (t358 >> 32) as u32;
												}
												t351 = regs4(t355);
											} else {
												t351 = i121ee0d20bc50bf1(l, lid0, t319, t350, 0u32, x9, x16);
											}
											x18 = t351;
											let t359 = splat(1u32);
											let t360 = words2(t0);
											stj_u32(t319, t359, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t360[j] as usize * 208));
											let t361 = splat(x9);
											let t362 = words2(t0);
											stj_u32(t319, t361, |j| (x0b.wrapping_add(156u64 as usize) as *mut u8).add(t362[j] as usize * 208));
											let t363 = shr64(x18, 32u64 as u32);
											let t364: R<2> = lo(t363);
											let t365 = words2(t0);
											stj_u32(t319, t364, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t365[j] as usize * 208));
											let t366 = ix_on(t319, t0);
											let t367 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t366, 208);
											let t368: R<2> = lo(x18);
											let t369 = t367 + t368;
											let t370 = words2(t0);
											stj_u32(t319, t369, |j| (x0b.wrapping_add(164u64 as usize) as *mut u8).add(t370[j] as usize * 208));
											live = live & !t319;
										}
									}
									let t371 = t255 & live;
									let t372 = x9;
									x9 = x9.wrapping_add(1u32);
									t255 = t255 & live;
								}
							}
							let t373 = t173 & live;
							let t374 = x6;
							x6 = x6.wrapping_add(1u32);
							t173 = t173 & live;
						}
						if any(&live) {
							let t375 = ceq_r(x5, t25);
							let t376 = live & t375;
							{
								live = live & !t376;
							}
							if any(&live) {
								let t377 = ix_on(live, t6);
								x19 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t377, 80);
								let t378 = ix_on(live, t6);
								x20 = ld_u32((t3.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t378, 80);
								let mut t379 = live;
								loop {
									let t380 = clt_r(x19, x20);
									t379 = t379 & t380;
									if !any(&t379) { break; }
									let t381 = x19 + x20;
									x21 = R(core::array::from_fn(|r| vshlq_u32(t381[r], vdupq_n_s32(-1))));
									let t382: R<2> = R(core::array::from_fn(|r| vmulq_u32(t0[r], vdupq_n_u32(208))));
									let t383: R<2> = R(core::array::from_fn(|r| vmulhiq_u32(t0[r], vdupq_n_u32(208))));
									let t384 = cat_w(lo(t382), lo(t383));
									let t385 = splat64(x0b as usize as u64) + t384;
									let t386 = cat_w(lo(t385), hi(t385));
									let t387 = ifc126db09d5a6d0f(l, lid0, t379, t386, t3.as_ptr() as *const u8, 0u32, x21, x5);
									let t388 = splat(0i32 as u32);
									let t389: R<2> = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(t387[r]), vreinterpretq_s32_u32(t388[r]))));
									let t390 = t379 & t389;
									{
										let t391 = splat(1u32);
										let t392 = x21 + t391;
										x19 = bsl_r(t390, t392, x19);
									}
									let t393 = t379 & !t389;
									{
										x20 = bsl_r(t393, x21, x20);
									}
								}
								let t394 = words2(t0);
								stj_u32(live, t25, |j| (x0b.wrapping_add(152u64 as usize) as *mut u8).add(t394[j] as usize * 208));
								let t395 = words2(t0);
								stj_u32(live, x5, |j| (x0b.wrapping_add(168u64 as usize) as *mut u8).add(t395[j] as usize * 208));
								let t396 = words2(t0);
								stj_u32(live, x19, |j| (x0b.wrapping_add(160u64 as usize) as *mut u8).add(t396[j] as usize * 208));
							}
						}
					}
				}
			}
		}
	}
}

/// `runs_keys`.
#[inline]
pub(super) unsafe fn i72350347cc867eff(l: &Launch, lid0: u32, k: R<2>, x0: *const u8) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	res = x0.wrapping_add((x0.wrapping_add(616usize) as *const u64).read_unaligned() as usize);
	return res;
}

/// `packed_get`.
pub(super) unsafe fn i725d74c5282a2592(l: &Launch, lid0: u32, k: R<2>, x0: *const u8, x1: u32, x2: u32) -> i64 {
	let mut x3: *const u8 = core::ptr::null();
	let mut x4: i64 = 0;
	let mut x5: i64 = 0;
	let mut x6: u32 = 0;
	let mut x7: i64 = 0;
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	x3 = i709023ec907c37f3(l, lid0, live, x0, x2);
	if (((x3.wrapping_add(4usize) as *const u32).read_unaligned()) == (0u32)) {
		res = i60f50eb3de826f5d(l, lid0, live, x3, x1);
		return res;
	}
	let t0 = i709023ec907c37f3(l, lid0, live, x0, 0u32);
	x4 = i60f50eb3de826f5d(l, lid0, live, t0, x1);
	x5 = i858d8ff0e83197a8(l, lid0, live, x3.wrapping_add(8usize), x1);
	x6 = (x3.wrapping_add(0usize) as *const u32).read_unaligned();
	if ((x6) == (0u32)) {
		res = x5.wrapping_add(x4);
		return res;
	}
	let t1 = i858d8ff0e83197a8(l, lid0, live, x3.wrapping_add(72usize), x1);
	x7 = t1.wrapping_add(x4 & 1i64.wrapping_shl((x6 as i64) as u32).wrapping_sub(1i64));
	res = ((x5.wrapping_add(x4.wrapping_shr((x6 as i64) as u32)) as u64).wrapping_shl((x6 as u64) as u32) | (x7 as u64)) as i64;
	return res;
}

/// `text_len`.
pub(super) unsafe fn i7290521960c4fbd7(l: &Launch, lid0: u32, k: R<2>, x0b: *const u8, x0i: u32) -> R<2> {
	let [mut x1, mut x2, mut x3, mut x4] = [Z2; 4];
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	x1 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 32);
	let t2 = Z2;
	x4 = t2;
	let mut t3 = live;
	loop {
		let t4 = i65d3f2a85b7d1d24(l, lid0, t3, x0b, x0i, &mut x1, &mut x2);
		x3 = t4;
		let t5 = cne_r(t4, t2);
		let t6 = splat(4294967295u32);
		let t7 = cne_r(x3, t6);
		let t8 = t5 & t7;
		t3 = t3 & t8;
		if !any(&t3) { break; }
		let t9 = x4 + x3;
		x4 = bsl_r(t3, t9, x4);
	}
	res = x4;
	return res;
}


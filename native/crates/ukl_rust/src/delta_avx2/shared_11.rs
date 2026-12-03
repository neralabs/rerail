//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `layer_get`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i40203ab05b57a920(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(72u64 as usize) as *const u8, t1, 80);
	if7e9bece56f26c96(l, lid0, live, t2, 1u32);
	let t3 = ix_on(live, t0);
	let t4 = ld_u8(x0b.wrapping_add(64u64 as usize) as *const u8, t3, 80);
	let t5: R<1> = R([vtstq_u32(t4[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	if any(&t6) {
		let t7 = ix_on(t6, t0);
		let t8 = ld_u64(x0b as *const u8, t7, 80);
		let t9 = ix_on(t6, t0);
		let t10 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t9, 80);
		let t11: R<1> = R([vsubq_u32(x1[0], t10[0])]);
		let t12: R<2>;
		let t13 = bits(&t6);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<2>, [u32; 16]>(t8);
			let t15 = core::mem::transmute::<R<1>, [u32; 8]>(t11);
			let t16 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t17 = [0u32; 16];
			let mut t18 = t13;
			while t18 != 0 {
				let j = t18.trailing_zeros() as usize;
				t18 &= t18 - 1;
				let t19 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8, t15[j], t16[j]);
				let t20: u64 = t19 as u64;
				t17[j] = t20 as u32;
				t17[8 + j] = (t20 >> 32) as u32;
			}
			t12 = core::mem::transmute::<[u32; 16], R<2>>(t17);
		} else {
			t12 = ida10d64194e4ab8c(l, lid0, t6, t8, t11, x2);
		}
		res = R(core::array::from_fn(|r| vbslq_u32(t6[0], t12[r], res[r])));
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t21 = ix_on(live, t0);
		let t22 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t21, 80);
		let t23 = eq64(t22, splat64(0u64));
		let t24: R<1> = R([vandq_u32(live[0], t23[0])]);
		if any(&t24) {
			let t25 = ix_on(t24, t0);
			let t26 = ld_u64(x0b as *const u8, t25, 80);
			let t27: R<2>;
			let t28 = bits(&t24);
			if t28.count_ones() <= 2 {
				let t29 = core::mem::transmute::<R<2>, [u32; 16]>(t26);
				let t30 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t32 = [0u32; 16];
				let mut t33 = t28;
				while t33 != 0 {
					let j = t33.trailing_zeros() as usize;
					t33 &= t33 - 1;
					let t34 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), ((t29[8 + j] as u64) << 32 | t29[j] as u64) as usize as *const u8, t30[j], t31[j]);
					t32[j] = vgetq_lane_u32::<0>(t34[0]);
					t32[8 + j] = vgetq_lane_u32::<0>(t34[1]);
				}
				t27 = core::mem::transmute::<[u32; 16], R<2>>(t32);
			} else {
				t27 = i8662c43f4e55a1aa(l, lid0, t24, t26, x1, x2);
			}
			res = R(core::array::from_fn(|r| vbslq_u32(t24[0], t27[r], res[r])));
			live = R([vbicq_u32(live[0], t24[0])]);
		}
		if any(&live) {
			let t35 = ix_on(live, t0);
			let t36 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t35, 80);
			let t37 = splat(2u32);
			let t38: R<1> = R([vceqq_u32(t36[0], t37[0])]);
			let mut t39 = Z2;
			let t40: R<1> = R([vandq_u32(live[0], t38[0])]);
			let t41: R<1> = R([vbicq_u32(live[0], t38[0])]);
			if any(&t40) {
				let t42 = ix_on(t40, t0);
				let t43 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t42, 80);
				let t44 = ix_on(t40, t0);
				let t45 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t44, 80);
				let t46: R<1> = R([vsubq_u32(x1[0], t45[0])]);
				let t47: R<2>;
				let t48 = bits(&t40);
				if t48.count_ones() <= 2 {
					let t49 = core::mem::transmute::<R<2>, [u32; 16]>(t43);
					let t50 = core::mem::transmute::<R<1>, [u32; 8]>(t46);
					let t51 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
					let mut t52 = [0u32; 16];
					let mut t53 = t48;
					while t53 != 0 {
						let j = t53.trailing_zeros() as usize;
						t53 &= t53 - 1;
						let t54 = i24e2a540df547c1d(l, lid0, splat(u32::MAX), ((t49[8 + j] as u64) << 32 | t49[j] as u64) as usize as *const u8, t50[j], t51[j]);
						let t55: u64 = t54 as u64;
						t52[j] = t55 as u32;
						t52[8 + j] = (t55 >> 32) as u32;
					}
					t47 = core::mem::transmute::<[u32; 16], R<2>>(t52);
				} else {
					t47 = i22e1dc45614ecf98(l, lid0, t40, t43, t46, x2);
				}
				t39 = R(core::array::from_fn(|r| vbslq_u32(t40[0], t47[r], t39[r])));
			}
			if any(&t41) {
				let t56 = ix_on(t41, t0);
				let t57 = ld_u64(x0b.wrapping_add(32u64 as usize) as *const u8, t56, 80);
				let t58 = ix_on(t41, t0);
				let t59 = ld_u32(x0b.wrapping_add(44u64 as usize) as *const u8, t58, 80);
				let t60: R<1> = R([vsubq_u32(x1[0], t59[0])]);
				let t61: R<2>;
				let t62 = bits(&t41);
				if t62.count_ones() <= 2 {
					let t63 = core::mem::transmute::<R<2>, [u32; 16]>(t57);
					let t64 = core::mem::transmute::<R<1>, [u32; 8]>(t60);
					let t65 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
					let mut t66 = [0u32; 16];
					let mut t67 = t62;
					while t67 != 0 {
						let j = t67.trailing_zeros() as usize;
						t67 &= t67 - 1;
						let t68 = i9eed04bc3e56aedf(l, lid0, splat(u32::MAX), ((t63[8 + j] as u64) << 32 | t63[j] as u64) as usize as *const u8, t64[j], t65[j]);
						let t69: u64 = t68 as u64;
						t66[j] = t69 as u32;
						t66[8 + j] = (t69 >> 32) as u32;
					}
					t61 = core::mem::transmute::<[u32; 16], R<2>>(t66);
				} else {
					t61 = i87ee83fcd475e0d9(l, lid0, t41, t57, t60, x2);
				}
				t39 = R(core::array::from_fn(|r| vbslq_u32(t41[0], t61[r], t39[r])));
			}
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t39[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `wv_cout`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i40475e6f4363a50f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = ia86fc9e79bc454af(l, lid0, live, x0, x1, x2, x3, x4);
	let t1 = splat64(x1 as usize as u64);
	let t2 = i5fc9e3d704c246fd(l, lid0, live, t1, t0, 4u32);
	res = R([vandq_u32(t2[0], vdupq_n_u32(7u32))]);
	return res;
}

/// `ch_w64`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i408024fafb680a6c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(4u32);
	let t1: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t2: R<1> = R([vaddq_u32(x1[0], t1[0])]);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x0 as *const u8, t3, 1);
	let t5: R<1> = R([vmulq_u32(t0[0], x2[0])]);
	let t6: R<1> = R([vaddq_u32(x1[0], t5[0])]);
	let t7: R<1> = R([vaddq_u32(t6[0], t0[0])]);
	let t8 = ix_on(live, t7);
	let t9 = ld_u32(x0 as *const u8, t8, 1);
	let t10: R<1> = R([t9[0]]);
	let t11 = shl64(cat_w(t10, Z1), 32u64 as u32);
	let t12: R<1> = R([t4[0]]);
	res = cat_w(t12, Z1) | t11;
	return res;
}

/// `consolidate_digests_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i40c454a3f7c06883(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z1;
		let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			live = R([vbicq_u32(live[0], t3[0])]);
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					i07c9c1b771c1a842(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<1>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 8], R<1>>(t9);
					t6 = R([vmvnq_u32(t7[0])]);
				}
				x10 = t6;
				let t12: R<1> = R([vandq_u32(x10[0], live[0])]);
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z1;
				let t14: R<1> = R([vandq_u32(live[0], x10[0])]);
				let t15: R<1> = R([vbicq_u32(live[0], x10[0])]);
				if any(&t14) {
					let t16: R<1>;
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
							let t24 = i21d2b84271414bae(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i21d2b84271414bae(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(t13);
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

/// `wv_wave`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i40d7fc972253f69e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = ib46858e26e0899ab(l, lid0, live, x0, x1);
	res = (x0.wrapping_add((t0.wrapping_add(20u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `text_next`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i40fa696889852631(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: &mut R<1>, x2: &mut R<1>) -> R<1> {
    let a0: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a2: bool = (x0.wrapping_add(16usize) as *const bool).read_unaligned();
	let mut x5: u32 = 0;
	let [mut x3, mut x4, mut x6, mut x7] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(a0);
	let t1: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = Z1;
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
		let t5 = splat(1u32);
		let t6: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t5[0])]);
		(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t6[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
		let t7 = ix_on(live, t4);
		x3 = ld_u8(a1 as *const u8, t7, 1);
		let t8 = splat(92u32);
		let t9: R<1> = R([vcneq_u32(x3[0], t8[0])]);
		let t10: R<1> = R([vorrq_u32(vdupq_n_u32(if !a2 { u32::MAX } else { 0 }), t9[0])]);
		let t11: R<1> = R([vandq_u32(live[0], t10[0])]);
		if any(&t11) {
			let t12 = splat(128u32);
			let t13: R<1> = R([vcltq_u32(x3[0], t12[0])]);
			let mut t14 = Z1;
			let t15: R<1> = R([vandq_u32(t11[0], t13[0])]);
			let t16: R<1> = R([vbicq_u32(t11[0], t13[0])]);
			{
				t14 = R([vbslq_u32(t15[0], t5[0], t14[0])]);
			}
			{
				let t17 = splat(224u32);
				let t18: R<1> = R([vcltq_u32(x3[0], t17[0])]);
				let mut t19 = Z1;
				let t20: R<1> = R([vandq_u32(t16[0], t18[0])]);
				let t21: R<1> = R([vbicq_u32(t16[0], t18[0])]);
				{
					let t22 = splat(2u32);
					t19 = R([vbslq_u32(t20[0], t22[0], t19[0])]);
				}
				{
					let t23 = splat(240u32);
					let t24: R<1> = R([vcltq_u32(x3[0], t23[0])]);
					let mut t25 = Z1;
					let t26: R<1> = R([vandq_u32(t21[0], t24[0])]);
					let t27: R<1> = R([vbicq_u32(t21[0], t24[0])]);
					{
						let t28 = splat(3u32);
						t25 = R([vbslq_u32(t26[0], t28[0], t25[0])]);
					}
					{
						let t29 = splat(4u32);
						t25 = R([vbslq_u32(t27[0], t29[0], t25[0])]);
					}
					t19 = R([vbslq_u32(t21[0], t25[0], t19[0])]);
				}
				t14 = R([vbslq_u32(t16[0], t19[0], t14[0])]);
			}
			x4 = t14;
			(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t11[0], x3[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
			x5 = 1u32;
			let mut t30 = t11;
			loop {
				let t31 = splat(x5);
				let t32: R<1> = R([vcltq_u32(t31[0], x4[0])]);
				let t33: R<1> = R([vcltq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t0[0])]);
				let t34: R<1> = R([vandq_u32(t32[0], t33[0])]);
				t30 = R([vandq_u32(t30[0], t34[0])]);
				if !any(&t30) { break; }
				let t35 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
				let t36: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t5[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t30[0], t36[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t37 = ix_on(t30, t35);
				let t38 = ld_u8(a1 as *const u8, t37, 1);
				let t39: R<1> = R([vshlq_u32(t38[0], vdupq_n_s32((8u32.wrapping_mul(x5) & 31) as i32))]);
				let t40: R<1> = R([vorrq_u32((*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0], t39[0])]);
				(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t30[0], t40[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
				let t41: R<1> = R([vandq_u32(t30[0], live[0])]);
				let t42 = x5;
				x5 = x5.wrapping_add(1u32);
			}
			res = R([vbslq_u32(t11[0], x4[0], res[0])]);
			live = R([vbicq_u32(live[0], t11[0])]);
		}
		if any(&live) {
			let t43: R<1> = R([vcgeq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t0[0])]);
			let t44: R<1> = R([vandq_u32(live[0], t43[0])]);
			if any(&t44) {
				let t45 = i7d881ea48724f194(l, lid0, t44, t8, &mut (*x2));
				res = R([vbslq_u32(t44[0], t45[0], res[0])]);
				live = R([vbicq_u32(live[0], t44[0])]);
			}
			if any(&live) {
				let t46 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
				let t47: R<1> = R([vaddq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t5[0])]);
				(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t47[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
				let t48 = ix_on(live, t46);
				x6 = ld_u8(a1 as *const u8, t48, 1);
				let t49 = R([vdupq_n_u32(6)]);
				let t50: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(117u32)), vdupq_n_u32(5), t49[0])]);
				let t51: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(114u32)), vdupq_n_u32(4), t50[0])]);
				let t52: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(116u32)), vdupq_n_u32(3), t51[0])]);
				let t53: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(110u32)), vdupq_n_u32(2), t52[0])]);
				let t54: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(92u32)), vdupq_n_u32(1), t53[0])]);
				let t55: R<1> = R([vbslq_u32(vceqq_u32(x6[0], vdupq_n_u32(34u32)), Z, t54[0])]);
				let t56 = t55;
				't57: {
					let t58: R<1> = R([vandq_u32(live[0], vcleq_u32(t56[0], Z))]);
					if any(&t58) {
						let t59 = splat(34u32);
						let t60 = i7d881ea48724f194(l, lid0, t58, t59, &mut (*x2));
						res = R([vbslq_u32(t58[0], t60[0], res[0])]);
						live = R([vbicq_u32(live[0], t58[0])]);
					}
					let t61: R<1> = R([vandq_u32(live[0], vcleq_u32(t56[0], vdupq_n_u32(1)))]);
					if any(&t61) {
						let t62 = i7d881ea48724f194(l, lid0, t61, t8, &mut (*x2));
						res = R([vbslq_u32(t61[0], t62[0], res[0])]);
						live = R([vbicq_u32(live[0], t61[0])]);
					}
					let t63: R<1> = R([vandq_u32(live[0], vcleq_u32(t56[0], vdupq_n_u32(2)))]);
					if any(&t63) {
						let t64 = splat(10u32);
						let t65 = i7d881ea48724f194(l, lid0, t63, t64, &mut (*x2));
						res = R([vbslq_u32(t63[0], t65[0], res[0])]);
						live = R([vbicq_u32(live[0], t63[0])]);
					}
					let t66: R<1> = R([vandq_u32(live[0], vcleq_u32(t56[0], vdupq_n_u32(3)))]);
					if any(&t66) {
						let t67 = splat(9u32);
						let t68 = i7d881ea48724f194(l, lid0, t66, t67, &mut (*x2));
						res = R([vbslq_u32(t66[0], t68[0], res[0])]);
						live = R([vbicq_u32(live[0], t66[0])]);
					}
					let t69: R<1> = R([vandq_u32(live[0], vcleq_u32(t56[0], vdupq_n_u32(4)))]);
					if any(&t69) {
						let t70 = splat(13u32);
						let t71 = i7d881ea48724f194(l, lid0, t69, t70, &mut (*x2));
						res = R([vbslq_u32(t69[0], t71[0], res[0])]);
						live = R([vbicq_u32(live[0], t69[0])]);
					}
					let t72: R<1> = R([vandq_u32(live[0], vcleq_u32(t56[0], vdupq_n_u32(5)))]);
					if any(&t72) {
						let t73 = idd72bf3c478e7af9(l, lid0, t72, x0, &mut (*x1));
						x7 = R([vbslq_u32(t72[0], t73[0], x7[0])]);
						let t74 = splat(4294967295u32);
						let t75: R<1> = R([vceqq_u32(x7[0], t74[0])]);
						let mut t76 = Z1;
						let t77: R<1> = R([vandq_u32(t72[0], t75[0])]);
						let t78: R<1> = R([vbicq_u32(t72[0], t75[0])]);
						{
							t76 = R([vbslq_u32(t77[0], t74[0], t76[0])]);
						}
						if any(&t78) {
							let t79 = i7d881ea48724f194(l, lid0, t78, x7, &mut (*x2));
							t76 = R([vbslq_u32(t78[0], t79[0], t76[0])]);
						}
						res = R([vbslq_u32(t72[0], t76[0], res[0])]);
						live = R([vbicq_u32(live[0], t72[0])]);
					}
					let t80: R<1> = R([vandq_u32(live[0], vcleq_u32(t56[0], vdupq_n_u32(6)))]);
					if any(&t80) {
						let t81 = (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0];
						let t82: R<1> = R([vsubq_u32((*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0], t5[0])]);
						(*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0] = R([vbslq_u32(t80[0], t82[0], (*(core::ptr::addr_of_mut!(*x1) as *mut [R<1>; 1]))[0].0[0])]);
						let t83 = i7d881ea48724f194(l, lid0, t80, t8, &mut (*x2));
						res = R([vbslq_u32(t80[0], t83[0], res[0])]);
						live = R([vbicq_u32(live[0], t80[0])]);
					}
				}
			}
		}
	}
	res
}

/// `wv_xoutputs`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4146846b15ac0d63(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<1>, x3: R<2>, x4: R<1>) -> R<1> {
	let [mut x5, mut x6] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 88);
	x5 = ie3f59bb709e17b41(l, lid0, live, t2, x2);
	let t3 = splat(1u32);
	let t4: R<1> = R([vceqq_u32(x5[0], t3[0])]);
	let t5 = splat(2u32);
	let t6: R<1> = R([vceqq_u32(x5[0], t5[0])]);
	let t7: R<1> = R([vorrq_u32(t4[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	if any(&t8) {
		let t9 = i086cbb7c1c1e975f(l, lid0, t8, x0b, x0i, x2, 0i32 != 0, x3, x4);
		res = R([vbslq_u32(t8[0], t9[0], res[0])]);
		live = R([vbicq_u32(live[0], t8[0])]);
	}
	if any(&live) {
		let t10 = splat(7u32);
		let t11: R<1> = R([vceqq_u32(x5[0], t10[0])]);
		let t12: R<1> = R([vandq_u32(live[0], t11[0])]);
		if any(&t12) {
			let t13 = i05af49fabbb0c47d(l, lid0, t12, x0b, x0i, x1, x2);
			let mut t14 = Z1;
			let t15: R<1> = R([vandq_u32(t12[0], t13[0])]);
			let t16: R<1> = R([vbicq_u32(t12[0], t13[0])]);
			{
				t14 = R([vbslq_u32(t15[0], t3[0], t14[0])]);
			}
			{
				let t17 = Z1;
				t14 = R([vbslq_u32(t16[0], t17[0], t14[0])]);
			}
			x6 = R([vbslq_u32(t12[0], t14[0], x6[0])]);
		}
		let t18: R<1> = R([vbicq_u32(live[0], t11[0])]);
		if any(&t18) {
			let t19 = splat(4u32);
			let t20: R<1> = R([vceqq_u32(x5[0], t19[0])]);
			let t21: R<1> = R([vandq_u32(t18[0], t20[0])]);
			let mut t22: R<1> = t20;
			if any(&t21) {
				let t23 = ix_on(t21, t0);
				let t24 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t23, 88);
				let t25: R<1>;
				let t26 = bits(&t21);
				if t26.count_ones() <= 2 {
					let t27 = core::mem::transmute::<R<2>, [u32; 16]>(t24);
					let t28 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
					let mut t29 = [0u32; 8];
					let mut t30 = t26;
					while t30 != 0 {
						let j = t30.trailing_zeros() as usize;
						t30 &= t30 - 1;
						let t31 = if7097213ed0d2a53(l, lid0, splat(u32::MAX), ((t27[8 + j] as u64) << 32 | t27[j] as u64) as usize as *const u8, t28[j]);
						t29[j] = t31;
					}
					t25 = core::mem::transmute::<[u32; 8], R<1>>(t29);
				} else {
					t25 = i4e7f85ed6c92bde8(l, lid0, t21, t24, x2);
				}
				let t32: R<1> = R([vceqq_u32(t25[0], t19[0])]);
				t22 = R([vbslq_u32(t21[0], t32[0], t22[0])]);
			}
			let t33: R<1> = R([vandq_u32(t18[0], t22[0])]);
			if any(&t33) {
				let t34 = iff1bd49d2fc73cfe(l, lid0, t33, x0b, x0i, x2, 0u32);
				let t35: R<1> = R([vmvnq_u32(t34[0])]);
				let t36: R<1> = R([vandq_u32(t33[0], t35[0])]);
				let mut t37: R<1> = t35;
				if any(&t36) {
					let t38 = iff1bd49d2fc73cfe(l, lid0, t36, x0b, x0i, x2, 1u32);
					let t39: R<1> = R([vmvnq_u32(t38[0])]);
					t37 = R([vbslq_u32(t36[0], t39[0], t37[0])]);
				}
				let mut t40 = Z1;
				let t41: R<1> = R([vandq_u32(t33[0], t37[0])]);
				let t42: R<1> = R([vbicq_u32(t33[0], t37[0])]);
				{
					t40 = R([vbslq_u32(t41[0], t3[0], t40[0])]);
				}
				{
					let t43 = Z1;
					t40 = R([vbslq_u32(t42[0], t43[0], t40[0])]);
				}
				x6 = R([vbslq_u32(t33[0], t40[0], x6[0])]);
			}
			let t44: R<1> = R([vbicq_u32(t18[0], t22[0])]);
			if any(&t44) {
				let t45 = splat(3u32);
				let t46: R<1> = R([vceqq_u32(x5[0], t45[0])]);
				let t47: R<1> = R([vceqq_u32(x5[0], t19[0])]);
				let t48: R<1> = R([vorrq_u32(t46[0], t47[0])]);
				let t49: R<1> = R([vandq_u32(t44[0], t48[0])]);
				if any(&t49) {
					let t50 = splat64(0u64);
					let t51 = Z1;
					let t52 = i086cbb7c1c1e975f(l, lid0, t49, x0b, x0i, x2, 1i32 != 0, t50, t51);
					let t53: R<1> = R([vcgtq_u32(t52[0], t51[0])]);
					let t54 = ix_on(t49, t0);
					let t55 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t54, 88);
					let t56: R<1>;
					let t57 = bits(&t49);
					if t57.count_ones() <= 2 {
						let t58 = core::mem::transmute::<R<2>, [u32; 16]>(t55);
						let t59 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
						let mut t60 = [0u32; 8];
						let mut t61 = t57;
						while t61 != 0 {
							let j = t61.trailing_zeros() as usize;
							t61 &= t61 - 1;
							let t62 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), ((t58[8 + j] as u64) << 32 | t58[j] as u64) as usize as *const u8, t59[j]);
							t60[j] = if t62 { u32::MAX } else { 0 };
						}
						t56 = core::mem::transmute::<[u32; 8], R<1>>(t60);
					} else {
						t56 = i9b718872bf565273(l, lid0, t49, t55, x2);
					}
					let t63: R<1> = R([vshrq_n_u32::<31>(t53[0])]);
					let t64: R<1> = R([vshrq_n_u32::<31>(t56[0])]);
					let t65: R<1> = R([vcneq_u32(t63[0], t64[0])]);
					let mut t66 = Z1;
					let t67: R<1> = R([vandq_u32(t49[0], t65[0])]);
					let t68: R<1> = R([vbicq_u32(t49[0], t65[0])]);
					{
						t66 = R([vbslq_u32(t67[0], t3[0], t66[0])]);
					}
					{
						t66 = R([vbslq_u32(t68[0], t51[0], t66[0])]);
					}
					x6 = R([vbslq_u32(t49[0], t66[0], x6[0])]);
				}
				let t69: R<1> = R([vbicq_u32(t44[0], t48[0])]);
				if any(&t69) {
					let t70 = ix_on(t69, t0);
					let t71 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t70, 88);
					let t72: R<1>;
					let t73 = bits(&t69);
					if t73.count_ones() <= 2 {
						let t74 = core::mem::transmute::<R<2>, [u32; 16]>(t71);
						let t75 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
						let mut t76 = [0u32; 8];
						let mut t77 = t73;
						while t77 != 0 {
							let j = t77.trailing_zeros() as usize;
							t77 &= t77 - 1;
							let t78 = i2eefbc2c77567abc(l, lid0, splat(u32::MAX), ((t74[8 + j] as u64) << 32 | t74[j] as u64) as usize as *const u8, t75[j]);
							t76[j] = t78;
						}
						t72 = core::mem::transmute::<[u32; 8], R<1>>(t76);
					} else {
						t72 = i1501218a68f73c85(l, lid0, t69, t71, x2);
					}
					let t79: R<1>;
					let t80 = bits(&t69);
					if t80.count_ones() <= 2 {
						let t81 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
						let mut t82 = [0u32; 8];
						let mut t83 = t80;
						while t83 != 0 {
							let j = t83.trailing_zeros() as usize;
							t83 &= t83 - 1;
							let t84 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t81[j], 0u32);
							t82[j] = t84;
						}
						t79 = core::mem::transmute::<[u32; 8], R<1>>(t82);
					} else {
						let t85 = Z1;
						t79 = i76407ef7fb0397e1(l, lid0, t69, x2, t85);
					}
					let t86 = ie07eaa6d37855dd5(l, lid0, t69, x0b, x0i, t79);
					let t87: R<1>;
					let t88 = bits(&t69);
					if t88.count_ones() <= 2 {
						let t89 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
						let mut t90 = [0u32; 8];
						let mut t91 = t88;
						while t91 != 0 {
							let j = t91.trailing_zeros() as usize;
							t91 &= t91 - 1;
							let t92 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t89[j], 1u32);
							t90[j] = t92;
						}
						t87 = core::mem::transmute::<[u32; 8], R<1>>(t90);
					} else {
						t87 = i76407ef7fb0397e1(l, lid0, t69, x2, t3);
					}
					let t93 = ie07eaa6d37855dd5(l, lid0, t69, x0b, x0i, t87);
					let t94: R<1>;
					let t95 = bits(&t69);
					if t95.count_ones() <= 2 {
						let t96 = core::mem::transmute::<R<1>, [u32; 8]>(t72);
						let t97 = core::mem::transmute::<R<2>, [u32; 16]>(t86);
						let t98 = core::mem::transmute::<R<2>, [u32; 16]>(t93);
						let mut t99 = [0u32; 8];
						let mut t100 = t95;
						while t100 != 0 {
							let j = t100.trailing_zeros() as usize;
							t100 &= t100 - 1;
							let t101 = i8228aa2bb06dde08(l, lid0, splat(u32::MAX), t96[j], ((t97[8 + j] as u64) << 32 | t97[j] as u64) as i64, ((t98[8 + j] as u64) << 32 | t98[j] as u64) as i64);
							t99[j] = if t101 { u32::MAX } else { 0 };
						}
						t94 = core::mem::transmute::<[u32; 8], R<1>>(t99);
					} else {
						t94 = i567d57b89b0971a2(l, lid0, t69, t72, t86, t93);
					}
					let mut t102 = Z1;
					let t103: R<1> = R([vandq_u32(t69[0], t94[0])]);
					let t104: R<1> = R([vbicq_u32(t69[0], t94[0])]);
					{
						t102 = R([vbslq_u32(t103[0], t3[0], t102[0])]);
					}
					{
						let t105 = Z1;
						t102 = R([vbslq_u32(t104[0], t105[0], t102[0])]);
					}
					x6 = R([vbslq_u32(t69[0], t102[0], x6[0])]);
				}
			}
		}
		let t106: R<1> = R([vceqq_u32(x6[0], t3[0])]);
		let t107 = ne64(x3, splat64(0u64));
		let t108: R<1> = R([vandq_u32(t106[0], t107[0])]);
		let t109: R<1> = R([vandq_u32(live[0], t108[0])]);
		if any(&t109) {
			let t110 = ix_on(t109, t0);
			let t111 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t110, 88);
			let t112 = ix_on(t109, t0);
			let t113 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t112, 88);
			let t114 = bits(&t109);
			if t114.count_ones() <= 2 {
				let t115 = core::mem::transmute::<R<2>, [u32; 16]>(t111);
				let t116 = core::mem::transmute::<R<1>, [u32; 8]>(t113);
				let t117 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
				let t118 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let mut t119 = t114;
				while t119 != 0 {
					let j = t119.trailing_zeros() as usize;
					t119 &= t119 - 1;
					i98747490a51aa722(l, lid0, splat(u32::MAX), ((t115[8 + j] as u64) << 32 | t115[j] as u64) as usize as *const u8, t116[j], ((t117[8 + j] as u64) << 32 | t117[j] as u64) as usize as *const u8, t118[j], 1i32, 4294967295u32, 0u32);
				}
			} else {
				let t120 = splat(1i32 as u32);
				let t121 = splat(4294967295u32);
				let t122 = Z1;
				i69f38b0511cbefe1(l, lid0, t109, t111, t113, x3, x4, t120, t121, t122);
			}
		}
		res = R([vbslq_u32(live[0], x6[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `ch_lower`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i417b1c756a00aecc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: R<1>) -> R<1> {
    let a0: *const u8 = (x0 as *const *const u8).read_unaligned();
    let a1: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
    let a2: u32 = (x0.wrapping_add(12usize) as *const u32).read_unaligned();
	let mut x15: bool = false;
	let mut x26: u32 = 0;
	let mut x33: u32 = 0;
	let mut x36: u32 = 0;
	let mut x37: u32 = 0;
	let mut x48: u32 = 0;
	let mut x57: u32 = 0;
	let mut x68: u32 = 0;
	let mut x76: u32 = 0;
	let [mut x8, mut x11, mut x12, mut x13, mut x14, mut x18, mut x19, mut x20, mut x21, mut x22, mut x23, mut x25, mut x27, mut x29, mut x30, mut x31, mut x32, mut x34, mut x35, mut x38, mut x43, mut x44, mut x45, mut x46, mut x47, mut x49, mut x51, mut x52, mut x53, mut x54, mut x55, mut x56, mut x58, mut x59, mut x60, mut x61, mut x62, mut x63, mut x65, mut x66, mut x67, mut x69, mut x71, mut x72, mut x73, mut x74, mut x75, mut x77, mut x79, mut x80, mut x81, mut x82] = [Z1; 52];
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x16, mut x17, mut x24, mut x28, mut x39, mut x40, mut x41, mut x42, mut x50, mut x64, mut x70, mut x78] = [Z2; 17];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i3da385f39f390f6a(l, lid0, live, x0, x2);
	let t1 = splat(4294967295u32);
	let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
	{
		let t4 = Z1;
		res = R([vbslq_u32(t3[0], t4[0], res[0])]);
		live = R([vbicq_u32(live[0], t3[0])]);
	}
	if any(&live) {
		let t5 = splat64(a0 as usize as u64);
		let t6 = splat(a1);
		let t7 = iota(x2);
		let t8 = Z1;
		x5 = ie66e47c31f67939d(l, lid0, live, t5, t6, t7, t8);
		let t9 = splat(1u32);
		x6 = ie66e47c31f67939d(l, lid0, live, t5, t6, t7, t9);
		let t10 = splat(2u32);
		x7 = ie66e47c31f67939d(l, lid0, live, t5, t6, t7, t10);
		x8 = if1ff9f1e2bdf224a(l, lid0, live, x0, x1, x5, x6);
		let t11: R<2>;
		let t12 = bits(&live);
		if t12.count_ones() <= 2 {
			let mut t13 = [0u32; 16];
			let mut t14 = t12;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 23u32);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[8 + j] = (t16 >> 32) as u32;
			}
			t11 = core::mem::transmute::<[u32; 16], R<2>>(t13);
		} else {
			let t17 = i33c18fc931fb820f(l, lid0, live, x1, 23u32);
			t11 = splat64(t17 as u64);
		}
		x9 = t11;
		let t18: R<2>;
		let t19 = bits(&live);
		if t19.count_ones() <= 2 {
			let mut t20 = [0u32; 16];
			let mut t21 = t19;
			while t21 != 0 {
				let j = t21.trailing_zeros() as usize;
				t21 &= t21 - 1;
				let t22 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 22u32);
				let t23: u64 = t22 as u64;
				t20[j] = t23 as u32;
				t20[8 + j] = (t23 >> 32) as u32;
			}
			t18 = core::mem::transmute::<[u32; 16], R<2>>(t20);
		} else {
			let t24 = i33c18fc931fb820f(l, lid0, live, x1, 22u32);
			t18 = splat64(t24 as u64);
		}
		x10 = t18;
		x11 = t1;
		x12 = t1;
		x13 = t8;
		x14 = t8;
		x15 = 1i32 != 0;
		let t25 = splat64(0i64 as u64);
		x16 = t25;
		x17 = t25;
		x18 = ic72bc09b318b1479(l, lid0, live, x0, x5, x6, 1i32 != 0, t25, t25);
		let mut t26 = live;
		loop {
			let t27: R<1> = R([vcneq_u32(x18[0], t1[0])]);
			t26 = R([vandq_u32(t26[0], t27[0])]);
			if !any(&t26) { break; }
			x16 = i28f2cc2fe7408237(l, lid0, t26, x0, x18);
			x17 = ia88efc4e3f2d8073(l, lid0, t26, x0, x18);
			x15 = 0i32 != 0;
			let t28 = splat(a2);
			let t29 = splat(4u32);
			let t30 = ie66e47c31f67939d(l, lid0, t26, t5, t28, x18, t29);
			let t31 = ne64(t30, x9);
			let t32: R<1> = R([vandq_u32(t26[0], t31[0])]);
			{
				let t33 = x14;
				x14 = R([vsubq_u32(x14[0], t32[0])]);
				let t34 = splat(x3);
				let t35: R<1> = R([vceqq_u32(x14[0], t34[0])]);
				let t36: R<1> = R([vandq_u32(vdupq_n_u32(if x3 > 0u32 { u32::MAX } else { 0 }), t35[0])]);
				let t37: R<1> = R([vandq_u32(t32[0], t36[0])]);
				{
					x11 = R([vbslq_u32(t37[0], x18[0], x11[0])]);
					x12 = R([vbslq_u32(t37[0], x13[0], x12[0])]);
				}
			}
			let t38 = x13;
			x13 = R([vsubq_u32(x13[0], t26[0])]);
			let t39: R<1> = R([vandq_u32(t26[0], live[0])]);
			x18 = ic72bc09b318b1479(l, lid0, t39, x0, x5, x6, x15, x16, x17);
		}
		let t40: R<1> = R([vmvnq_u32(x8[0])]);
		let t41: R<1> = R([vaddq_u32(x14[0], t9[0])]);
		let t42 = splat(x3);
		let t43: R<1> = R([vceqq_u32(t42[0], t41[0])]);
		x19 = R([vandq_u32(t40[0], t43[0])]);
		let t44 = splat64(((-1i32) as i64) as u64);
		let t45 = splat64(((-1i32) as i64) as u64);
		x20 = i1388327020df8f2e(l, lid0, live, x0, x5, x6, t44, t45);
		let t46: R<1> = R([x5[0]]);
		let t47: R<1> = R([vaddq_u32(x4[0], t8[0])]);
		let t48 = words1(t47);
		stj_u32(live, t46, |j| (x1 as *mut u8).add(t48[j] as usize * 1));
		let t49: R<1> = R([x6[0]]);
		let t50 = splat(4u32);
		let t51: R<1> = R([vaddq_u32(x4[0], t50[0])]);
		let t52 = words1(t51);
		stj_u32(live, t49, |j| (x1 as *mut u8).add(t52[j] as usize * 1));
		let t53: R<1> = R([x7[0]]);
		let t54 = splat(8u32);
		let t55: R<1> = R([vaddq_u32(x4[0], t54[0])]);
		let t56 = words1(t55);
		stj_u32(live, t53, |j| (x1 as *mut u8).add(t56[j] as usize * 1));
		let t57 = ica30380865ada59d(l, lid0, live, x0, x5);
		let t58 = splat(12u32);
		let t59: R<1> = R([vaddq_u32(x4[0], t58[0])]);
		let t60 = words1(t59);
		stj_u32(live, t57, |j| (x1 as *mut u8).add(t60[j] as usize * 1));
		let t61 = splat(16u32);
		let t62: R<1> = R([vaddq_u32(x4[0], t61[0])]);
		let t63 = words1(t62);
		stj_u32(live, x12, |j| (x1 as *mut u8).add(t63[j] as usize * 1));
		let mut t64 = Z1;
		let t65: R<1> = R([vandq_u32(live[0], x8[0])]);
		let t66: R<1> = R([vbicq_u32(live[0], x8[0])]);
		{
			t64 = R([vbslq_u32(t65[0], t8[0], t64[0])]);
		}
		{
			let mut t67 = Z1;
			let t68: R<1> = R([vandq_u32(t66[0], x19[0])]);
			let t69: R<1> = R([vbicq_u32(t66[0], x19[0])]);
			{
				t67 = R([vbslq_u32(t68[0], t10[0], t67[0])]);
			}
			{
				t67 = R([vbslq_u32(t69[0], t9[0], t67[0])]);
			}
			t64 = R([vbslq_u32(t66[0], t67[0], t64[0])]);
		}
		let t70 = splat(20u32);
		let t71: R<1> = R([vaddq_u32(x4[0], t70[0])]);
		let t72 = words1(t71);
		stj_u32(live, t64, |j| (x1 as *mut u8).add(t72[j] as usize * 1));
		let mut t73 = Z1;
		let t74: R<1> = R([vandq_u32(live[0], x19[0])]);
		let t75: R<1> = R([vbicq_u32(live[0], x19[0])]);
		{
			t73 = R([vbslq_u32(t74[0], t9[0], t73[0])]);
		}
		{
			t73 = R([vbslq_u32(t75[0], t8[0], t73[0])]);
		}
		let t76: R<1> = R([vaddq_u32(x13[0], t73[0])]);
		let t77 = splat(24u32);
		let t78: R<1> = R([vaddq_u32(x4[0], t77[0])]);
		let t79 = words1(t78);
		stj_u32(live, t76, |j| (x1 as *mut u8).add(t79[j] as usize * 1));
		let t80 = splat(28u32);
		let t81: R<1> = R([vaddq_u32(x4[0], t80[0])]);
		let t82 = words1(t81);
		stj_u32(live, t8, |j| (x1 as *mut u8).add(t82[j] as usize * 1));
		let t83 = splat(32u32);
		let t84: R<1> = R([vaddq_u32(x4[0], t83[0])]);
		let t85 = words1(t84);
		stj_u32(live, x20, |j| (x1 as *mut u8).add(t85[j] as usize * 1));
		let t86 = splat(36u32);
		let t87: R<1> = R([vaddq_u32(x4[0], t86[0])]);
		let t88 = words1(t87);
		stj_u32(live, t7, |j| (x1 as *mut u8).add(t88[j] as usize * 1));
		let t89 = splat(40u32);
		let t90: R<1> = R([vaddq_u32(x4[0], t89[0])]);
		let t91 = splat(x3);
		let t92 = words1(t90);
		stj_u32(live, t91, |j| (x1 as *mut u8).add(t92[j] as usize * 1));
		let t93 = splat(44u32);
		let t94: R<1> = R([vaddq_u32(x4[0], t93[0])]);
		let t95 = words1(t94);
		stj_u32(live, t8, |j| (x1 as *mut u8).add(t95[j] as usize * 1));
		x21 = t58;
		x22 = t8;
		x23 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		x24 = splat64(0u64);
		let t96: R<1> = R([vandq_u32(live[0], x19[0])]);
		if any(&t96) {
			let t97: R<1> = R([vmulq_u32(t50[0], x21[0])]);
			let t98: R<1> = R([vaddq_u32(x4[0], t97[0])]);
			let t99 = splat(7u32);
			let t100 = words1(t98);
			stj_u32(t96, t99, |j| (x1 as *mut u8).add(t100[j] as usize * 1));
			let t101: R<1> = R([x7[0]]);
			let t102: R<1> = R([vaddq_u32(x21[0], t9[0])]);
			let t103: R<1> = R([vmulq_u32(t50[0], t102[0])]);
			let t104: R<1> = R([vaddq_u32(x4[0], t103[0])]);
			let t105 = words1(t104);
			stj_u32(t96, t101, |j| (x1 as *mut u8).add(t105[j] as usize * 1));
			let t106: R<1> = R([vaddq_u32(x21[0], t10[0])]);
			let t107: R<1> = R([vmulq_u32(t50[0], t106[0])]);
			let t108: R<1> = R([vaddq_u32(x4[0], t107[0])]);
			let t109 = words1(t108);
			stj_u32(t96, x20, |j| (x1 as *mut u8).add(t109[j] as usize * 1));
			let t110 = splat(3u32);
			let t111: R<1> = R([vaddq_u32(x21[0], t110[0])]);
			let t112: R<1> = R([vmulq_u32(t50[0], t111[0])]);
			let t113: R<1> = R([vaddq_u32(x4[0], t112[0])]);
			let t114 = splat(511u32);
			let t115 = words1(t113);
			stj_u32(t96, t114, |j| (x1 as *mut u8).add(t115[j] as usize * 1));
			let t116: R<1> = R([vaddq_u32(x21[0], t50[0])]);
			let t117: R<1> = R([vmulq_u32(t50[0], t116[0])]);
			let t118: R<1> = R([vaddq_u32(x4[0], t117[0])]);
			let t119 = words1(t118);
			stj_u32(t96, t1, |j| (x1 as *mut u8).add(t119[j] as usize * 1));
			let t120 = splat(5u32);
			let t121: R<1> = R([vaddq_u32(x21[0], t120[0])]);
			let t122: R<1> = R([vmulq_u32(t50[0], t121[0])]);
			let t123: R<1> = R([vaddq_u32(x4[0], t122[0])]);
			let t124 = words1(t123);
			stj_u32(t96, t1, |j| (x1 as *mut u8).add(t124[j] as usize * 1));
			let t125 = splat(6u32);
			let t126: R<1> = R([vaddq_u32(x21[0], t125[0])]);
			let t127: R<1> = R([vmulq_u32(t50[0], t126[0])]);
			let t128: R<1> = R([vaddq_u32(x4[0], t127[0])]);
			let t129 = words1(t128);
			stj_u32(t96, t8, |j| (x1 as *mut u8).add(t129[j] as usize * 1));
			x25 = t8;
			x26 = 0u32;
			let mut t130 = t96;
			loop {
				let t131 = splat(x26);
				let t132: R<1> = R([vcltq_u32(t131[0], x20[0])]);
				t130 = R([vandq_u32(t130[0], t132[0])]);
				if !any(&t130) { break; }
				let t133 = splat64(((-1i32) as i64) as u64);
				let t134 = splat64(((-1i32) as i64) as u64);
				let t135 = splat(x26);
				x27 = i56fd48f299ad019e(l, lid0, t130, x0, x5, x6, t133, t134, t135);
				let t136: R<1> = R([vceqq_u32(x27[0], t1[0])]);
				let t137: R<1> = R([vandq_u32(t130[0], t136[0])]);
				{
					res = R([vbslq_u32(t137[0], t54[0], res[0])]);
					live = R([vbicq_u32(live[0], t137[0])]);
				}
				let t138: R<1> = R([vandq_u32(t130[0], live[0])]);
				if any(&t138) {
					let t139 = cat_w(lo(x27), Z1);
					x29 = i1485cfebbeb1e879(l, lid0, t138, x0, x5, t139, &mut x28);
					x30 = t8;
					let t140: R<1> = R([vaddq_u32(x21[0], t54[0])]);
					let t141 = splat(4u32.wrapping_mul(x26));
					x31 = R([vaddq_u32(t140[0], t141[0])]);
					let t142: R<1> = R([vmulq_u32(t50[0], x31[0])]);
					let t143: R<1> = R([vaddq_u32(x4[0], t142[0])]);
					let t144 = words1(t143);
					stj_u32(t138, t8, |j| (x1 as *mut u8).add(t144[j] as usize * 1));
					let t145: R<1> = R([vceqq_u32(x29[0], t9[0])]);
					let t146: R<1> = R([vandq_u32(t138[0], t145[0])]);
					if any(&t146) {
						let t147: R<1>;
						let t148 = bits(&t146);
						if t148.count_ones() <= 2 {
							let t149 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
							let t150 = core::mem::transmute::<R<1>, [u32; 8]>(x31);
							let t151 = core::mem::transmute::<R<2>, [u32; 16]>(x28);
							let mut t152 = [0u32; 8];
							let mut t153 = t148;
							while t153 != 0 {
								let j = t153.trailing_zeros() as usize;
								t153 &= t153 - 1;
								let t154 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t149[j], t150[j], ((t151[8 + j] as u64) << 32 | t151[j] as u64) as i64);
								t152[j] = t154;
							}
							t147 = core::mem::transmute::<[u32; 8], R<1>>(t152);
						} else {
							t147 = i942dc814623c258a(l, lid0, t146, x1, x4, x31, x28);
						}
						x32 = t147;
						let t155: R<1> = R([vcneq_u32(x32[0], t1[0])]);
						let t156: R<1> = R([vandq_u32(t146[0], t155[0])]);
						if any(&t156) {
							x29 = R([vbslq_u32(t156[0], t110[0], x29[0])]);
							let t157: R<1> = R([vaddq_u32(x32[0], t9[0])]);
							let t158: R<1> = R([vmulq_u32(t50[0], t157[0])]);
							let t159: R<1> = R([vaddq_u32(x4[0], t158[0])]);
							let t160 = ix_on(t156, t159);
							let t161 = ld_u32(x1 as *const u8, t160, 1);
							x30 = R([vbslq_u32(t156[0], t161[0], x30[0])]);
						}
						let t162: R<1> = R([vbicq_u32(t146[0], t155[0])]);
						{
							let t163: R<1>;
							let t164 = bits(&t162);
							if t164.count_ones() <= 2 {
								let mut t165 = [0u32; 8];
								let mut t166 = t164;
								while t166 != 0 {
									let j = t166.trailing_zeros() as usize;
									t166 &= t166 - 1;
									let t167 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), 0u32, 254u32, x26);
									t165[j] = t167;
								}
								t163 = core::mem::transmute::<[u32; 8], R<1>>(t165);
							} else {
								let t168 = ia74b283322bfa4b0(l, lid0, t162, 0u32, 254u32, x26);
								t163 = splat(t168);
							}
							x30 = R([vbslq_u32(t162[0], t163[0], x30[0])]);
						}
					}
					let t169: R<1> = R([vbicq_u32(t138[0], t145[0])]);
					if any(&t169) {
						let t170: R<1> = R([vceqq_u32(x29[0], t125[0])]);
						let t171: R<1> = R([vandq_u32(t169[0], t170[0])]);
						{
							res = R([vbslq_u32(t171[0], t125[0], res[0])]);
							live = R([vbicq_u32(live[0], t171[0])]);
						}
						let t172: R<1> = R([vbicq_u32(t169[0], t170[0])]);
						if any(&t172) {
							let t173: R<1> = R([vceqq_u32(x29[0], t8[0])]);
							let t174: R<1> = R([vandq_u32(t172[0], t173[0])]);
							{
								res = R([vbslq_u32(t174[0], t54[0], res[0])]);
								live = R([vbicq_u32(live[0], t174[0])]);
							}
						}
					}
					let t175: R<1> = R([vandq_u32(t138[0], live[0])]);
					if any(&t175) {
						let t176: R<1> = R([vceqq_u32(x29[0], t50[0])]);
						let t177: R<1> = R([vceqq_u32(x29[0], t120[0])]);
						let t178: R<1> = R([vorrq_u32(t176[0], t177[0])]);
						let t179: R<1> = R([vandq_u32(t175[0], t178[0])]);
						{
							let t180 = splat(1u32.wrapping_shl(x26 as u32));
							let t181: R<1> = R([vorrq_u32(x25[0], t180[0])]);
							x25 = R([vbslq_u32(t179[0], t181[0], x25[0])]);
						}
						let t182: R<1> = R([vmulq_u32(t50[0], x31[0])]);
						let t183: R<1> = R([vaddq_u32(x4[0], t182[0])]);
						let t184 = words1(t183);
						stj_u32(t175, x29, |j| (x1 as *mut u8).add(t184[j] as usize * 1));
						let t185: R<1> = R([vaddq_u32(x31[0], t9[0])]);
						let t186: R<1> = R([vmulq_u32(t50[0], t185[0])]);
						let t187: R<1> = R([vaddq_u32(x4[0], t186[0])]);
						let t188 = words1(t187);
						stj_u32(t175, x30, |j| (x1 as *mut u8).add(t188[j] as usize * 1));
						let t189: R<1> = R([x28[0]]);
						let t190: R<1> = R([vaddq_u32(x31[0], t10[0])]);
						let t191: R<1> = R([vmulq_u32(t50[0], t190[0])]);
						let t192: R<1> = R([vaddq_u32(x4[0], t191[0])]);
						let t193 = words1(t192);
						stj_u32(t175, t189, |j| (x1 as *mut u8).add(t193[j] as usize * 1));
						let t194 = shr64(x28, 32u64 as u32);
						let t195: R<1> = R([t194[0]]);
						let t196: R<1> = R([vaddq_u32(x31[0], t110[0])]);
						let t197: R<1> = R([vmulq_u32(t50[0], t196[0])]);
						let t198: R<1> = R([vaddq_u32(x4[0], t197[0])]);
						let t199 = words1(t198);
						stj_u32(t175, t195, |j| (x1 as *mut u8).add(t199[j] as usize * 1));
					}
				}
				let t200: R<1> = R([vandq_u32(t130[0], live[0])]);
				let t201 = x26;
				x26 = x26.wrapping_add(1u32);
				t130 = R([vandq_u32(t130[0], live[0])]);
			}
			let t202: R<1> = R([vandq_u32(t96[0], live[0])]);
			if any(&t202) {
				let t203: R<1> = R([vaddq_u32(x21[0], t99[0])]);
				let t204: R<1> = R([vmulq_u32(t50[0], t203[0])]);
				let t205: R<1> = R([vaddq_u32(x4[0], t204[0])]);
				let t206 = words1(t205);
				stj_u32(t202, x25, |j| (x1 as *mut u8).add(t206[j] as usize * 1));
				let t207: R<1> = R([vmulq_u32(t50[0], x20[0])]);
				let t208: R<1> = R([vaddq_u32(t54[0], t207[0])]);
				let t209: R<1> = R([vaddq_u32(x21[0], t208[0])]);
				x21 = R([vbslq_u32(t202[0], t209[0], x21[0])]);
				x22 = R([vbslq_u32(t202[0], t9[0], x22[0])]);
				let t210 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x23 = R([vbslq_u32(t202[0], t210[0], x23[0])]);
			}
		}
		if any(&live) {
			x33 = 0u32;
			let mut t211 = live;
			loop {
				let t212 = splat(x33);
				let t213: R<1> = R([vcltq_u32(t212[0], x13[0])]);
				t211 = R([vandq_u32(t211[0], t213[0])]);
				if !any(&t211) { break; }
				x34 = t1;
				let t214: R<1> = R([vcneq_u32(x11[0], t1[0])]);
				let t215: R<1> = R([vandq_u32(vdupq_n_u32(if x33 == 0u32 { u32::MAX } else { 0 }), t214[0])]);
				let t216: R<1> = R([vandq_u32(t211[0], t215[0])]);
				{
					x34 = R([vbslq_u32(t216[0], x12[0], x34[0])]);
				}
				let t217: R<1> = R([vbicq_u32(t211[0], t215[0])]);
				if any(&t217) {
					let t218: R<1> = R([vcneq_u32(x11[0], t1[0])]);
					let t219: R<1> = R([vorrq_u32(vdupq_n_u32(if x33 > 0u32 { u32::MAX } else { 0 }), t218[0])]);
					x35 = R([vorrq_u32(t219[0], x19[0])]);
					x36 = 0u32;
					let mut t220 = t217;
					loop {
						let t221 = splat(x36);
						let t222: R<1> = R([vcltq_u32(t221[0], x13[0])]);
						let t223: R<1> = R([vceqq_u32(x34[0], t1[0])]);
						let t224: R<1> = R([vandq_u32(t222[0], t223[0])]);
						let t225: R<1> = R([vandq_u32(t224[0], x35[0])]);
						t220 = R([vandq_u32(t220[0], t225[0])]);
						if !any(&t220) { break; }
						let t226 = shr64(x24, (x36 as u64) as u32);
						let t227: R<1> = R([vandq_u32(t226[0], t9[0])]);
						let t228 = eq64(cat_w(t227, Z1), splat64(0u64));
						let t229: R<1> = R([vandq_u32(t220[0], t228[0])]);
						let mut t230: R<1> = t228;
						if any(&t229) {
							let t231 = splat(x36);
							let t232 = i1b243a080f240a19(l, lid0, t229, x0, x5, x6, t231);
							let t233 = ice01e54217db5bf4(l, lid0, t229, x0, x1, x4, x21, x5, x6, t232, x8, x19, x7);
							t230 = R([vbslq_u32(t229[0], t233[0], t230[0])]);
						}
						let t234: R<1> = R([vandq_u32(t220[0], t230[0])]);
						{
							let t235 = splat(x36);
							x34 = R([vbslq_u32(t234[0], t235[0], x34[0])]);
						}
						let t236: R<1> = R([vandq_u32(t220[0], live[0])]);
						let t237 = x36;
						x36 = x36.wrapping_add(1u32);
					}
					x37 = 0u32;
					let mut t238 = t217;
					loop {
						let t239 = bits(&t238);
						if t239.count_ones() <= 2 {
							let mut t240 = t239;
							while t240 != 0 {
								let j = t240.trailing_zeros() as usize;
								t240 &= t240 - 1;
								let t241 = core::mem::transmute::<R<1>, [u32; 8]>(x13);
								let mut x13_j: u32 = t241[j];
								let t242 = core::mem::transmute::<R<2>, [u32; 16]>(x24);
								let mut x24_j: u64 = (t242[8 + j] as u64) << 32 | t242[j] as u64;
								let t243 = core::mem::transmute::<R<1>, [u32; 8]>(x34);
								let mut x34_j: u32 = t243[j];
								let mut x37_j: u32 = x37;
								loop {
									let mut t244: bool = x37_j < x13_j;
									if t244 {
										t244 = x34_j == 4294967295u32;
									}
									if !t244 { break; }
									if (((((x24_j).wrapping_shr((((x37_j) as u64)) as u32)) & (1u64))) == (0u64)) {
										x34_j = x37_j;
									}
									let t245 = x37_j;
									x37_j = x37_j.wrapping_add(1u32);
								}
								let mut t246 = words1(x34);
								t246[j] = x34_j as u32;
								x34 = regs1(t246);
							}
							break;
						}
						let t247 = splat(x37);
						let t248: R<1> = R([vcltq_u32(t247[0], x13[0])]);
						let t249: R<1> = R([vceqq_u32(x34[0], t1[0])]);
						let t250: R<1> = R([vandq_u32(t248[0], t249[0])]);
						t238 = R([vandq_u32(t238[0], t250[0])]);
						if !any(&t238) { break; }
						let t251 = shr64(x24, (x37 as u64) as u32);
						let t252: R<1> = R([vandq_u32(t251[0], t9[0])]);
						let t253 = eq64(cat_w(t252, Z1), splat64(0u64));
						let t254: R<1> = R([vandq_u32(t238[0], t253[0])]);
						{
							let t255 = splat(x37);
							x34 = R([vbslq_u32(t254[0], t255[0], x34[0])]);
						}
						let t256: R<1> = R([vandq_u32(t238[0], live[0])]);
						let t257 = x37;
						x37 = x37.wrapping_add(1u32);
					}
				}
				let t258: R<1> = R([x34[0]]);
				let t259 = shlv64(splat64(1u64), t258);
				x24 = x24 | t259;
				x38 = i1b243a080f240a19(l, lid0, t211, x0, x5, x6, x34);
				x39 = i28f2cc2fe7408237(l, lid0, t211, x0, x38);
				x40 = ia88efc4e3f2d8073(l, lid0, t211, x0, x38);
				let t260 = splat(a2);
				x41 = ie66e47c31f67939d(l, lid0, t211, t5, t260, x38, t50);
				let t261 = splat(5u32);
				x42 = ie66e47c31f67939d(l, lid0, t211, t5, t260, x38, t261);
				x43 = i1388327020df8f2e(l, lid0, t211, x0, x5, x6, x39, x40);
				let t262: R<1> = R([vcneq_u32(x11[0], t1[0])]);
				x44 = R([vandq_u32(vdupq_n_u32(if x33 == 0u32 { u32::MAX } else { 0 }), t262[0])]);
				let t263: R<1> = R([vceqq_u32(x11[0], t1[0])]);
				let t264 = eq64(x41, x9);
				let t265: R<1> = R([vorrq_u32(t263[0], t264[0])]);
				let mut t266 = Z1;
				let t267: R<1> = R([vandq_u32(t211[0], t265[0])]);
				let t268: R<1> = R([vbicq_u32(t211[0], t265[0])]);
				{
					t266 = R([vbslq_u32(t267[0], t8[0], t266[0])]);
				}
				{
					let mut t269 = Z1;
					let t270: R<1> = R([vandq_u32(t268[0], x44[0])]);
					let t271: R<1> = R([vbicq_u32(t268[0], x44[0])]);
					{
						t269 = R([vbslq_u32(t270[0], t10[0], t269[0])]);
					}
					{
						let t272: R<1> = R([vcltq_u32(x34[0], x12[0])]);
						let mut t273 = Z1;
						let t274: R<1> = R([vandq_u32(t271[0], t272[0])]);
						let t275: R<1> = R([vbicq_u32(t271[0], t272[0])]);
						{
							t273 = R([vbslq_u32(t274[0], t50[0], t273[0])]);
						}
						{
							let t276 = splat(3u32);
							t273 = R([vbslq_u32(t275[0], t276[0], t273[0])]);
						}
						t269 = R([vbslq_u32(t271[0], t273[0], t269[0])]);
					}
					t266 = R([vbslq_u32(t268[0], t269[0], t266[0])]);
				}
				x45 = t266;
				x46 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x47 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				x48 = 0u32;
				let mut t277 = t211;
				loop {
					let t278 = splat(x48);
					let t279: R<1> = R([vcltq_u32(t278[0], x43[0])]);
					t277 = R([vandq_u32(t277[0], t279[0])]);
					if !any(&t277) { break; }
					let t280 = splat(x48);
					x49 = i56fd48f299ad019e(l, lid0, t277, x0, x5, x6, x39, x40, t280);
					let t281: R<1> = R([vceqq_u32(x49[0], t1[0])]);
					let t282: R<1> = R([vandq_u32(t277[0], t281[0])]);
					{
						res = R([vbslq_u32(t282[0], t54[0], res[0])]);
						live = R([vbicq_u32(live[0], t282[0])]);
					}
					let t283: R<1> = R([vandq_u32(t277[0], live[0])]);
					if any(&t283) {
						let t284 = cat_w(lo(x49), Z1);
						x51 = i1485cfebbeb1e879(l, lid0, t283, x0, x5, t284, &mut x50);
						let t285: R<1> = R([vceqq_u32(x51[0], t8[0])]);
						let t286: R<1> = R([vandq_u32(t283[0], t285[0])]);
						{
							res = R([vbslq_u32(t286[0], t54[0], res[0])]);
							live = R([vbicq_u32(live[0], t286[0])]);
						}
						let t287: R<1> = R([vandq_u32(t283[0], live[0])]);
						if any(&t287) {
							let t288: R<1> = R([vceqq_u32(x51[0], t9[0])]);
							let t289: R<1> = R([vandq_u32(t287[0], t288[0])]);
							let mut t290: R<1> = t288;
							if any(&t289) {
								let t291: R<1>;
								let t292 = bits(&t289);
								if t292.count_ones() <= 2 {
									let t293 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
									let t294 = core::mem::transmute::<R<1>, [u32; 8]>(x21);
									let t295 = core::mem::transmute::<R<2>, [u32; 16]>(x50);
									let mut t296 = [0u32; 8];
									let mut t297 = t292;
									while t297 != 0 {
										let j = t297.trailing_zeros() as usize;
										t297 &= t297 - 1;
										let t298 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t293[j], t294[j], ((t295[8 + j] as u64) << 32 | t295[j] as u64) as i64);
										t296[j] = t298;
									}
									t291 = core::mem::transmute::<[u32; 8], R<1>>(t296);
								} else {
									t291 = i942dc814623c258a(l, lid0, t289, x1, x4, x21, x50);
								}
								let t299: R<1> = R([vceqq_u32(t291[0], t1[0])]);
								t290 = R([vbslq_u32(t289[0], t299[0], t290[0])]);
							}
							let t300: R<1> = R([vandq_u32(t287[0], t290[0])]);
							{
								let t301 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x46 = R([vbslq_u32(t300[0], t301[0], x46[0])]);
							}
							let t302 = splat(6u32);
							let t303: R<1> = R([vceqq_u32(x51[0], t302[0])]);
							let t304: R<1> = R([vandq_u32(t287[0], t303[0])]);
							{
								let t305 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x47 = R([vbslq_u32(t304[0], t305[0], x47[0])]);
							}
						}
					}
					let t306: R<1> = R([vandq_u32(t277[0], live[0])]);
					let t307 = x48;
					x48 = x48.wrapping_add(1u32);
					t277 = R([vandq_u32(t277[0], live[0])]);
				}
				let t308: R<1> = R([vandq_u32(t211[0], live[0])]);
				if any(&t308) {
					let t309 = eq64(x41, x9);
					let mut t310 = Z1;
					let t311: R<1> = R([vandq_u32(t308[0], t309[0])]);
					let t312: R<1> = R([vbicq_u32(t308[0], t309[0])]);
					{
						t310 = R([vbslq_u32(t311[0], t1[0], t310[0])]);
					}
					if any(&t312) {
						let t313: R<1>;
						let t314 = bits(&t312);
						if t314.count_ones() <= 2 {
							let t315 = core::mem::transmute::<R<2>, [u32; 16]>(x42);
							let t316 = core::mem::transmute::<R<1>, [u32; 8]>(x43);
							let mut t317 = [0u32; 8];
							let mut t318 = t314;
							while t318 != 0 {
								let j = t318.trailing_zeros() as usize;
								t318 &= t318 - 1;
								let t319 = iad5eb08a509cbcdc(l, lid0, splat(u32::MAX), x1, ((t315[8 + j] as u64) << 32 | t315[j] as u64) as i64, t316[j]);
								t317[j] = t319;
							}
							t313 = core::mem::transmute::<[u32; 8], R<1>>(t317);
						} else {
							t313 = i21085499b6ed55be(l, lid0, t312, x1, x42, x43);
						}
						t310 = R([vbslq_u32(t312[0], t313[0], t310[0])]);
					}
					x52 = t310;
					x55 = t8;
					let t320 = eq64(x41, x9);
					let t321: R<1> = R([vandq_u32(t308[0], t320[0])]);
					if any(&t321) {
						x56 = t1;
						x57 = 0u32;
						let mut t322 = t321;
						loop {
							let t323: R<1> = R([vceqq_u32(x56[0], t1[0])]);
							let t324: R<1> = R([vandq_u32(vdupq_n_u32(if x57 < 6u32 { u32::MAX } else { 0 }), t323[0])]);
							t322 = R([vandq_u32(t322[0], t324[0])]);
							if !any(&t322) { break; }
							let t325: R<2>;
							let t326 = bits(&t322);
							if t326.count_ones() <= 2 {
								let mut t327 = [0u32; 16];
								let mut t328 = t326;
								while t328 != 0 {
									let j = t328.trailing_zeros() as usize;
									t328 &= t328 - 1;
									let t329 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x57));
									let t330: u64 = t329 as u64;
									t327[j] = t330 as u32;
									t327[8 + j] = (t330 >> 32) as u32;
								}
								t325 = core::mem::transmute::<[u32; 16], R<2>>(t327);
							} else {
								let t331 = i33c18fc931fb820f(l, lid0, t322, x1, 7u32.wrapping_add(x57));
								t325 = splat64(t331 as u64);
							}
							let t332 = ne64(t325, splat64(0i64 as u64));
							let t333: R<1> = R([vandq_u32(t322[0], t332[0])]);
							let mut t334: R<1> = t332;
							if any(&t333) {
								let t335: R<2>;
								let t336 = bits(&t333);
								if t336.count_ones() <= 2 {
									let mut t337 = [0u32; 16];
									let mut t338 = t336;
									while t338 != 0 {
										let j = t338.trailing_zeros() as usize;
										t338 &= t338 - 1;
										let t339 = i33c18fc931fb820f(l, lid0, splat(u32::MAX), x1, 7u32.wrapping_add(x57));
										let t340: u64 = t339 as u64;
										t337[j] = t340 as u32;
										t337[8 + j] = (t340 >> 32) as u32;
									}
									t335 = core::mem::transmute::<[u32; 16], R<2>>(t337);
								} else {
									let t341 = i33c18fc931fb820f(l, lid0, t333, x1, 7u32.wrapping_add(x57));
									t335 = splat64(t341 as u64);
								}
								let t342 = eq64(t335, x42);
								t334 = R([vbslq_u32(t333[0], t342[0], t334[0])]);
							}
							let t343: R<1> = R([vandq_u32(t322[0], t334[0])]);
							{
								let t344 = splat(x57);
								x56 = R([vbslq_u32(t343[0], t344[0], x56[0])]);
							}
							let t345: R<1> = R([vandq_u32(t322[0], live[0])]);
							let t346 = x57;
							x57 = x57.wrapping_add(1u32);
						}
						let t347: R<1> = R([vceqq_u32(x56[0], t1[0])]);
						let t348: R<1> = R([vandq_u32(t321[0], t347[0])]);
						{
							let t349 = splat(7u32);
							res = R([vbslq_u32(t348[0], t349[0], res[0])]);
							live = R([vbicq_u32(live[0], t348[0])]);
						}
						let t350: R<1> = R([vandq_u32(t321[0], live[0])]);
						if any(&t350) {
							let t351: R<1> = R([vorrq_u32(x46[0], x47[0])]);
							let t352: R<1> = R([vandq_u32(t350[0], t351[0])]);
							{
								res = R([vbslq_u32(t352[0], t261[0], res[0])]);
								live = R([vbicq_u32(live[0], t352[0])]);
							}
							let t353: R<1> = R([vandq_u32(t350[0], live[0])]);
							if any(&t353) {
								x53 = R([vbslq_u32(t353[0], t261[0], x53[0])]);
								x54 = R([vbslq_u32(t353[0], x56[0], x54[0])]);
							}
						}
					}
					let t354: R<1> = R([vbicq_u32(t308[0], t320[0])]);
					if any(&t354) {
						let t355 = eq64(x41, x10);
						let t356: R<1> = R([vandq_u32(t354[0], t355[0])]);
						if any(&t356) {
							let t357: R<1> = R([vmvnq_u32(x44[0])]);
							let t358: R<1> = R([vandq_u32(t357[0], x46[0])]);
							let t359: R<1> = R([vandq_u32(t356[0], t358[0])]);
							{
								res = R([vbslq_u32(t359[0], t50[0], res[0])]);
								live = R([vbicq_u32(live[0], t359[0])]);
							}
							let t360: R<1> = R([vandq_u32(t356[0], live[0])]);
							if any(&t360) {
								let mut t361 = Z1;
								let t362: R<1> = R([vandq_u32(t360[0], x44[0])]);
								let t363: R<1> = R([vbicq_u32(t360[0], x44[0])]);
								{
									t361 = R([vbslq_u32(t362[0], t9[0], t361[0])]);
								}
								{
									t361 = R([vbslq_u32(t363[0], t50[0], t361[0])]);
								}
								x53 = R([vbslq_u32(t360[0], t361[0], x53[0])]);
								let t364: R<1> = R([vceqq_u32(x52[0], t1[0])]);
								let mut t365 = Z1;
								let t366: R<1> = R([vandq_u32(t360[0], t364[0])]);
								let t367: R<1> = R([vbicq_u32(t360[0], t364[0])]);
								{
									let t368 = splat(255u32);
									t365 = R([vbslq_u32(t366[0], t368[0], t365[0])]);
								}
								{
									t365 = R([vbslq_u32(t367[0], x52[0], t365[0])]);
								}
								x54 = R([vbslq_u32(t360[0], t365[0], x54[0])]);
								x55 = R([vbslq_u32(t360[0], t9[0], x55[0])]);
							}
						}
						let t369: R<1> = R([vbicq_u32(t354[0], t355[0])]);
						if any(&t369) {
							let t370: R<1> = R([vmvnq_u32(x8[0])]);
							let t371: R<1> = R([vandq_u32(x47[0], t370[0])]);
							let t372: R<1> = R([vmvnq_u32(x19[0])]);
							let t373: R<1> = R([vandq_u32(t371[0], t372[0])]);
							let t374: R<1> = R([vorrq_u32(x46[0], t373[0])]);
							let t375: R<1> = R([vbicq_u32(t369[0], t374[0])]);
							let mut t376: R<1> = t374;
							if any(&t375) {
								let t377: R<1> = R([vmvnq_u32(x8[0])]);
								let t378: R<1> = R([vandq_u32(t375[0], t377[0])]);
								let mut t379: R<1> = t377;
								if any(&t378) {
									let t380 = eq64(x42, x7);
									let t381: R<1> = R([vbicq_u32(t378[0], t380[0])]);
									let mut t382: R<1> = t380;
									if any(&t381) {
										let t383 = i754acf1eb9c44677(l, lid0, t381, x0, x42);
										t382 = R([vbslq_u32(t381[0], t383[0], t382[0])]);
									}
									t379 = R([vbslq_u32(t378[0], t382[0], t379[0])]);
								}
								t376 = R([vbslq_u32(t375[0], t379[0], t376[0])]);
							}
							x58 = t376;
							let t384: R<1> = R([vandq_u32(x58[0], x23[0])]);
							let t385: R<1> = R([vorrq_u32(x44[0], t384[0])]);
							let mut t386 = Z1;
							let t387: R<1> = R([vandq_u32(t369[0], t385[0])]);
							let t388: R<1> = R([vbicq_u32(t369[0], t385[0])]);
							{
								t386 = R([vbslq_u32(t387[0], t9[0], t386[0])]);
							}
							{
								let mut t389 = Z1;
								let t390: R<1> = R([vandq_u32(t388[0], x58[0])]);
								let t391: R<1> = R([vbicq_u32(t388[0], x58[0])]);
								{
									t389 = R([vbslq_u32(t390[0], t10[0], t389[0])]);
								}
								{
									let t392 = splat(3u32);
									t389 = R([vbslq_u32(t391[0], t392[0], t389[0])]);
								}
								t386 = R([vbslq_u32(t388[0], t389[0], t386[0])]);
							}
							x53 = R([vbslq_u32(t369[0], t386[0], x53[0])]);
							let t393: R<1> = R([vceqq_u32(x52[0], t1[0])]);
							let mut t394 = Z1;
							let t395: R<1> = R([vandq_u32(t369[0], t393[0])]);
							let t396: R<1> = R([vbicq_u32(t369[0], t393[0])]);
							{
								let t397 = splat(255u32);
								t394 = R([vbslq_u32(t395[0], t397[0], t394[0])]);
							}
							{
								t394 = R([vbslq_u32(t396[0], x52[0], t394[0])]);
							}
							x54 = R([vbslq_u32(t369[0], t394[0], x54[0])]);
						}
					}
					let t398: R<1> = R([vandq_u32(t308[0], live[0])]);
					if any(&t398) {
						x59 = t1;
						x60 = splat(255u32);
						let t399: R<1> = R([vceqq_u32(x53[0], t9[0])]);
						let t400: R<1> = R([vceqq_u32(x53[0], t10[0])]);
						let t401: R<1> = R([vorrq_u32(t399[0], t400[0])]);
						let t402: R<1> = R([vandq_u32(t398[0], t401[0])]);
						if any(&t402) {
							let t403: R<1> = R([vceqq_u32(x52[0], t1[0])]);
							let mut t404 = Z1;
							let t405: R<1> = R([vandq_u32(t402[0], t403[0])]);
							let t406: R<1> = R([vbicq_u32(t402[0], t403[0])]);
							{
								t404 = R([vbslq_u32(t405[0], t1[0], t404[0])]);
							}
							if any(&t406) {
								let t407: R<1>;
								let t408 = bits(&t406);
								if t408.count_ones() <= 2 {
									let t409 = core::mem::transmute::<R<1>, [u32; 8]>(x52);
									let mut t410 = [0u32; 8];
									let mut t411 = t408;
									while t411 != 0 {
										let j = t411.trailing_zeros() as usize;
										t411 &= t411 - 1;
										let t412 = i3d6e11819a6812e6(l, lid0, splat(u32::MAX), t409[j]);
										t410[j] = t412;
									}
									t407 = core::mem::transmute::<[u32; 8], R<1>>(t410);
								} else {
									t407 = i353605ab1b6da8e1(l, lid0, t406, x52);
								}
								t404 = R([vbslq_u32(t406[0], t407[0], t404[0])]);
							}
							x61 = t404;
							x62 = t1;
							let t413: R<1> = R([vcneq_u32(x61[0], t1[0])]);
							let t414: R<1> = R([vandq_u32(t402[0], t413[0])]);
							if any(&t414) {
								x63 = i56fd48f299ad019e(l, lid0, t414, x0, x5, x6, x39, x40, x61);
								let t415: R<1> = R([vcneq_u32(x63[0], t1[0])]);
								let t416: R<1> = R([vandq_u32(t414[0], t415[0])]);
								let mut t417: R<1> = t415;
								if any(&t416) {
									let t418 = cat_w(lo(x63), Z1);
									let t419 = i1485cfebbeb1e879(l, lid0, t416, x0, x5, t418, &mut x64);
									let t420: R<1> = R([vceqq_u32(t419[0], t9[0])]);
									t417 = R([vbslq_u32(t416[0], t420[0], t417[0])]);
								}
								let t421: R<1> = R([vandq_u32(t414[0], t417[0])]);
								if any(&t421) {
									let t422: R<1>;
									let t423 = bits(&t421);
									if t423.count_ones() <= 2 {
										let t424 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
										let t425 = core::mem::transmute::<R<1>, [u32; 8]>(x21);
										let t426 = core::mem::transmute::<R<2>, [u32; 16]>(x64);
										let mut t427 = [0u32; 8];
										let mut t428 = t423;
										while t428 != 0 {
											let j = t428.trailing_zeros() as usize;
											t428 &= t428 - 1;
											let t429 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t424[j], t425[j], ((t426[8 + j] as u64) << 32 | t426[j] as u64) as i64);
											t427[j] = t429;
										}
										t422 = core::mem::transmute::<[u32; 8], R<1>>(t427);
									} else {
										t422 = i942dc814623c258a(l, lid0, t421, x1, x4, x21, x64);
									}
									x65 = t422;
									let t430: R<1> = R([vcneq_u32(x65[0], t1[0])]);
									let t431: R<1> = R([vandq_u32(t421[0], t430[0])]);
									if any(&t431) {
										let t432: R<1> = R([vaddq_u32(x65[0], t9[0])]);
										let t433: R<1> = R([vmulq_u32(t50[0], t432[0])]);
										let t434: R<1> = R([vaddq_u32(x4[0], t433[0])]);
										let t435 = ix_on(t431, t434);
										x66 = ld_u32(x1 as *const u8, t435, 1);
										let t436: R<1>;
										let t437 = bits(&t431);
										if t437.count_ones() <= 2 {
											let t438 = core::mem::transmute::<R<1>, [u32; 8]>(x66);
											let mut t439 = [0u32; 8];
											let mut t440 = t437;
											while t440 != 0 {
												let j = t440.trailing_zeros() as usize;
												t440 &= t440 - 1;
												let t441 = i4d7abf1f3b9c786e(l, lid0, splat(u32::MAX), t438[j]);
												t439[j] = t441;
											}
											t436 = core::mem::transmute::<[u32; 8], R<1>>(t439);
										} else {
											t436 = i417e6678c131dda1(l, lid0, t431, x66);
										}
										let t442 = splat(6u32);
										let t443: R<1> = R([vcltq_u32(t436[0], t442[0])]);
										let t444: R<1> = R([vandq_u32(t431[0], t443[0])]);
										let mut t445: R<1> = t443;
										if any(&t444) {
											let t446: R<1>;
											let t447 = bits(&t444);
											if t447.count_ones() <= 2 {
												let t448 = core::mem::transmute::<R<1>, [u32; 8]>(x66);
												let mut t449 = [0u32; 8];
												let mut t450 = t447;
												while t450 != 0 {
													let j = t450.trailing_zeros() as usize;
													t450 &= t450 - 1;
													let t451 = iacc2235152d60125(l, lid0, splat(u32::MAX), t448[j]);
													t449[j] = t451;
												}
												t446 = core::mem::transmute::<[u32; 8], R<1>>(t449);
											} else {
												t446 = i8befe95a94bef25a(l, lid0, t444, x66);
											}
											let t452: R<1>;
											let t453 = bits(&t444);
											if t453.count_ones() <= 2 {
												let t454 = core::mem::transmute::<R<1>, [u32; 8]>(x66);
												let mut t455 = [0u32; 8];
												let mut t456 = t453;
												while t456 != 0 {
													let j = t456.trailing_zeros() as usize;
													t456 &= t456 - 1;
													let t457 = i4d7abf1f3b9c786e(l, lid0, splat(u32::MAX), t454[j]);
													t455[j] = t457;
												}
												t452 = core::mem::transmute::<[u32; 8], R<1>>(t455);
											} else {
												t452 = i417e6678c131dda1(l, lid0, t444, x66);
											}
											let t458: R<1>;
											let t459 = bits(&t444);
											if t459.count_ones() <= 2 {
												let t460 = core::mem::transmute::<R<1>, [u32; 8]>(t452);
												let mut t461 = [0u32; 8];
												let mut t462 = t459;
												while t462 != 0 {
													let j = t462.trailing_zeros() as usize;
													t462 &= t462 - 1;
													let t463 = i3d6e11819a6812e6(l, lid0, splat(u32::MAX), t460[j]);
													t461[j] = t463;
												}
												t458 = core::mem::transmute::<[u32; 8], R<1>>(t461);
											} else {
												t458 = i353605ab1b6da8e1(l, lid0, t444, t452);
											}
											let t464: R<1> = R([vceqq_u32(t446[0], t458[0])]);
											t445 = R([vbslq_u32(t444[0], t464[0], t445[0])]);
										}
										let t465: R<1> = R([vandq_u32(t431[0], t445[0])]);
										{
											x62 = R([vbslq_u32(t465[0], x66[0], x62[0])]);
										}
									}
								}
							}
							let t466: R<1> = R([vcneq_u32(x62[0], t1[0])]);
							let t467: R<1> = R([vandq_u32(t402[0], t466[0])]);
							{
								let t468: R<1>;
								let t469 = bits(&t467);
								if t469.count_ones() <= 2 {
									let t470 = core::mem::transmute::<R<1>, [u32; 8]>(x62);
									let mut t471 = [0u32; 8];
									let mut t472 = t469;
									while t472 != 0 {
										let j = t472.trailing_zeros() as usize;
										t472 &= t472 - 1;
										let t473 = i7e6f951f51af87ab(l, lid0, splat(u32::MAX), t470[j]);
										t471[j] = t473;
									}
									t468 = core::mem::transmute::<[u32; 8], R<1>>(t471);
								} else {
									t468 = iede3aa064b7dd162(l, lid0, t467, x62);
								}
								x60 = R([vbslq_u32(t467[0], t468[0], x60[0])]);
							}
							let t474: R<1> = R([vbicq_u32(t402[0], t466[0])]);
							{
								let t475 = splat(6u32);
								let t476: R<1> = R([vceqq_u32(x52[0], t475[0])]);
								let t477: R<1> = R([vandq_u32(x8[0], t476[0])]);
								let t478: R<1> = R([vmvnq_u32(t477[0])]);
								let t479: R<1> = R([vorrq_u32(t478[0], x44[0])]);
								let t480: R<1> = R([vandq_u32(t474[0], t479[0])]);
								{
									x59 = R([vbslq_u32(t480[0], x22[0], x59[0])]);
									x60 = R([vbslq_u32(t480[0], x22[0], x60[0])]);
									let t481 = x22;
									x22 = R([vsubq_u32(x22[0], t480[0])]);
								}
							}
						}
						let t482: R<1> = R([vmulq_u32(t50[0], x21[0])]);
						let t483: R<1> = R([vaddq_u32(x4[0], t482[0])]);
						let t484 = words1(t483);
						stj_u32(t398, x53, |j| (x1 as *mut u8).add(t484[j] as usize * 1));
						let t485: R<1> = R([x42[0]]);
						let t486: R<1> = R([vaddq_u32(x21[0], t9[0])]);
						let t487: R<1> = R([vmulq_u32(t50[0], t486[0])]);
						let t488: R<1> = R([vaddq_u32(x4[0], t487[0])]);
						let t489 = words1(t488);
						stj_u32(t398, t485, |j| (x1 as *mut u8).add(t489[j] as usize * 1));
						let t490: R<1> = R([vaddq_u32(x21[0], t10[0])]);
						let t491: R<1> = R([vmulq_u32(t50[0], t490[0])]);
						let t492: R<1> = R([vaddq_u32(x4[0], t491[0])]);
						let t493 = words1(t492);
						stj_u32(t398, x43, |j| (x1 as *mut u8).add(t493[j] as usize * 1));
						let t494: R<1> = R([vshlq_u32(x45[0], vdupq_n_s32((8u32 & 31) as i32))]);
						let t495: R<1> = R([vorrq_u32(x54[0], t494[0])]);
						let t496: R<1> = R([vshlq_u32(x55[0], vdupq_n_s32((16u32 & 31) as i32))]);
						let t497: R<1> = R([vorrq_u32(t495[0], t496[0])]);
						let t498 = splat(3u32);
						let t499: R<1> = R([vaddq_u32(x21[0], t498[0])]);
						let t500: R<1> = R([vmulq_u32(t50[0], t499[0])]);
						let t501: R<1> = R([vaddq_u32(x4[0], t500[0])]);
						let t502 = words1(t501);
						stj_u32(t398, t497, |j| (x1 as *mut u8).add(t502[j] as usize * 1));
						let t503: R<1> = R([x39[0]]);
						let t504: R<1> = R([vaddq_u32(x21[0], t50[0])]);
						let t505: R<1> = R([vmulq_u32(t50[0], t504[0])]);
						let t506: R<1> = R([vaddq_u32(x4[0], t505[0])]);
						let t507 = words1(t506);
						stj_u32(t398, t503, |j| (x1 as *mut u8).add(t507[j] as usize * 1));
						let t508: R<1> = R([x40[0]]);
						let t509: R<1> = R([vaddq_u32(x21[0], t261[0])]);
						let t510: R<1> = R([vmulq_u32(t50[0], t509[0])]);
						let t511: R<1> = R([vaddq_u32(x4[0], t510[0])]);
						let t512 = words1(t511);
						stj_u32(t398, t508, |j| (x1 as *mut u8).add(t512[j] as usize * 1));
						let t513 = splat(6u32);
						let t514: R<1> = R([vaddq_u32(x21[0], t513[0])]);
						let t515: R<1> = R([vmulq_u32(t50[0], t514[0])]);
						let t516: R<1> = R([vaddq_u32(x4[0], t515[0])]);
						let t517 = words1(t516);
						stj_u32(t398, x59, |j| (x1 as *mut u8).add(t517[j] as usize * 1));
						x67 = t8;
						x68 = 0u32;
						let mut t518 = t398;
						loop {
							let t519 = splat(x68);
							let t520: R<1> = R([vcltq_u32(t519[0], x43[0])]);
							t518 = R([vandq_u32(t518[0], t520[0])]);
							if !any(&t518) { break; }
							let t521 = splat(x68);
							x69 = i56fd48f299ad019e(l, lid0, t518, x0, x5, x6, x39, x40, t521);
							let t522 = cat_w(lo(x69), Z1);
							x71 = i1485cfebbeb1e879(l, lid0, t518, x0, x5, t522, &mut x70);
							x72 = t8;
							let t523: R<1> = R([vaddq_u32(x21[0], t54[0])]);
							let t524 = splat(4u32.wrapping_mul(x68));
							x73 = R([vaddq_u32(t523[0], t524[0])]);
							let t525: R<1> = R([vmulq_u32(t50[0], x73[0])]);
							let t526: R<1> = R([vaddq_u32(x4[0], t525[0])]);
							let t527 = words1(t526);
							stj_u32(t518, t8, |j| (x1 as *mut u8).add(t527[j] as usize * 1));
							let t528: R<1> = R([vceqq_u32(x71[0], t9[0])]);
							let t529: R<1> = R([vandq_u32(t518[0], t528[0])]);
							if any(&t529) {
								let t530: R<1>;
								let t531 = bits(&t529);
								if t531.count_ones() <= 2 {
									let t532 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
									let t533 = core::mem::transmute::<R<1>, [u32; 8]>(x73);
									let t534 = core::mem::transmute::<R<2>, [u32; 16]>(x70);
									let mut t535 = [0u32; 8];
									let mut t536 = t531;
									while t536 != 0 {
										let j = t536.trailing_zeros() as usize;
										t536 &= t536 - 1;
										let t537 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t532[j], t533[j], ((t534[8 + j] as u64) << 32 | t534[j] as u64) as i64);
										t535[j] = t537;
									}
									t530 = core::mem::transmute::<[u32; 8], R<1>>(t535);
								} else {
									t530 = i942dc814623c258a(l, lid0, t529, x1, x4, x73, x70);
								}
								x74 = t530;
								let t538: R<1> = R([vcneq_u32(x74[0], t1[0])]);
								let t539: R<1> = R([vcgeq_u32(x74[0], x21[0])]);
								let t540: R<1> = R([vandq_u32(t538[0], t539[0])]);
								let t541: R<1> = R([vandq_u32(t529[0], t540[0])]);
								if any(&t541) {
									x71 = R([vbslq_u32(t541[0], t498[0], x71[0])]);
									let t542: R<1> = R([vaddq_u32(x74[0], t9[0])]);
									let t543: R<1> = R([vmulq_u32(t50[0], t542[0])]);
									let t544: R<1> = R([vaddq_u32(x4[0], t543[0])]);
									let t545 = ix_on(t541, t544);
									let t546 = ld_u32(x1 as *const u8, t545, 1);
									x72 = R([vbslq_u32(t541[0], t546[0], x72[0])]);
								}
								let t547: R<1> = R([vbicq_u32(t529[0], t540[0])]);
								if any(&t547) {
									let t548: R<1> = R([vcneq_u32(x74[0], t1[0])]);
									let t549: R<1> = R([vandq_u32(t547[0], t548[0])]);
									if any(&t549) {
										x71 = R([vbslq_u32(t549[0], t10[0], x71[0])]);
										let t550: R<1> = R([vaddq_u32(x74[0], t9[0])]);
										let t551: R<1> = R([vmulq_u32(t50[0], t550[0])]);
										let t552: R<1> = R([vaddq_u32(x4[0], t551[0])]);
										let t553 = ix_on(t549, t552);
										let t554 = ld_u32(x1 as *const u8, t553, 1);
										x72 = R([vbslq_u32(t549[0], t554[0], x72[0])]);
									}
									let t555: R<1> = R([vbicq_u32(t547[0], t548[0])]);
									{
										let t556: R<1> = R([vcneq_u32(x52[0], t1[0])]);
										let t557: R<1> = R([vandq_u32(x8[0], t556[0])]);
										let t558 = splat(if x68 == 0u32 { u32::MAX } else { 0 });
										let t559: R<1> = R([vandq_u32(t557[0], t558[0])]);
										let t560: R<1> = R([vandq_u32(t555[0], t559[0])]);
										{
											let t561: R<1>;
											let t562 = bits(&t560);
											if t562.count_ones() <= 2 {
												let mut t563 = [0u32; 8];
												let mut t564 = t562;
												while t564 != 0 {
													let j = t564.trailing_zeros() as usize;
													t564 &= t564 - 1;
													let t565 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), 255u32, 255u32, 0u32);
													t563[j] = t565;
												}
												t561 = core::mem::transmute::<[u32; 8], R<1>>(t563);
											} else {
												let t566 = ia74b283322bfa4b0(l, lid0, t560, 255u32, 255u32, 0u32);
												t561 = splat(t566);
											}
											x72 = R([vbslq_u32(t560[0], t561[0], x72[0])]);
										}
										let t567: R<1> = R([vbicq_u32(t555[0], t559[0])]);
										{
											let t568: R<1> = R([vceqq_u32(x52[0], t1[0])]);
											let mut t569 = Z1;
											let t570: R<1> = R([vandq_u32(t567[0], t568[0])]);
											let t571: R<1> = R([vbicq_u32(t567[0], t568[0])]);
											{
												let t572 = splat(254u32);
												t569 = R([vbslq_u32(t570[0], t572[0], t569[0])]);
											}
											{
												t569 = R([vbslq_u32(t571[0], x52[0], t569[0])]);
											}
											let t573: R<1>;
											let t574 = bits(&t567);
											if t574.count_ones() <= 2 {
												let t575 = core::mem::transmute::<R<1>, [u32; 8]>(x60);
												let t576 = core::mem::transmute::<R<1>, [u32; 8]>(t569);
												let mut t577 = [0u32; 8];
												let mut t578 = t574;
												while t578 != 0 {
													let j = t578.trailing_zeros() as usize;
													t578 &= t578 - 1;
													let t579 = ia74b283322bfa4b0(l, lid0, splat(u32::MAX), t575[j], t576[j], x68);
													t577[j] = t579;
												}
												t573 = core::mem::transmute::<[u32; 8], R<1>>(t577);
											} else {
												t573 = i0ccbb6aa19eaf48c(l, lid0, t567, x60, t569, x68);
											}
											x72 = R([vbslq_u32(t567[0], t573[0], x72[0])]);
										}
									}
								}
							}
							let t580: R<1> = R([vceqq_u32(x71[0], t10[0])]);
							let t581: R<1> = R([vceqq_u32(x71[0], t50[0])]);
							let t582: R<1> = R([vorrq_u32(t580[0], t581[0])]);
							let t583: R<1> = R([vceqq_u32(x71[0], t261[0])]);
							let t584: R<1> = R([vorrq_u32(t582[0], t583[0])]);
							let t585: R<1> = R([vandq_u32(t518[0], t584[0])]);
							{
								let t586 = splat(1u32.wrapping_shl(x68 as u32));
								let t587: R<1> = R([vorrq_u32(x67[0], t586[0])]);
								x67 = R([vbslq_u32(t585[0], t587[0], x67[0])]);
							}
							let t588: R<1> = R([vmulq_u32(t50[0], x73[0])]);
							let t589: R<1> = R([vaddq_u32(x4[0], t588[0])]);
							let t590 = words1(t589);
							stj_u32(t518, x71, |j| (x1 as *mut u8).add(t590[j] as usize * 1));
							let t591: R<1> = R([vaddq_u32(x73[0], t9[0])]);
							let t592: R<1> = R([vmulq_u32(t50[0], t591[0])]);
							let t593: R<1> = R([vaddq_u32(x4[0], t592[0])]);
							let t594 = words1(t593);
							stj_u32(t518, x72, |j| (x1 as *mut u8).add(t594[j] as usize * 1));
							let t595: R<1> = R([x70[0]]);
							let t596: R<1> = R([vaddq_u32(x73[0], t10[0])]);
							let t597: R<1> = R([vmulq_u32(t50[0], t596[0])]);
							let t598: R<1> = R([vaddq_u32(x4[0], t597[0])]);
							let t599 = words1(t598);
							stj_u32(t518, t595, |j| (x1 as *mut u8).add(t599[j] as usize * 1));
							let t600 = shr64(x70, 32u64 as u32);
							let t601: R<1> = R([t600[0]]);
							let t602: R<1> = R([vaddq_u32(x73[0], t498[0])]);
							let t603: R<1> = R([vmulq_u32(t50[0], t602[0])]);
							let t604: R<1> = R([vaddq_u32(x4[0], t603[0])]);
							let t605 = words1(t604);
							stj_u32(t518, t601, |j| (x1 as *mut u8).add(t605[j] as usize * 1));
							let t606: R<1> = R([vandq_u32(t518[0], live[0])]);
							let t607 = x68;
							x68 = x68.wrapping_add(1u32);
						}
						let t608 = splat(7u32);
						let t609: R<1> = R([vaddq_u32(x21[0], t608[0])]);
						let t610: R<1> = R([vmulq_u32(t50[0], t609[0])]);
						let t611: R<1> = R([vaddq_u32(x4[0], t610[0])]);
						let t612 = words1(t611);
						stj_u32(t398, x67, |j| (x1 as *mut u8).add(t612[j] as usize * 1));
						let t613: R<1> = R([vmulq_u32(t50[0], x43[0])]);
						let t614: R<1> = R([vaddq_u32(t54[0], t613[0])]);
						let t615: R<1> = R([vaddq_u32(x21[0], t614[0])]);
						x21 = R([vbslq_u32(t398[0], t615[0], x21[0])]);
						let t616 = ne64(x41, x9);
						let t617: R<1> = R([vandq_u32(t398[0], t616[0])]);
						{
							let t618 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
							x23 = R([vbslq_u32(t617[0], t618[0], x23[0])]);
						}
					}
				}
				let t619: R<1> = R([vandq_u32(t211[0], live[0])]);
				let t620 = x33;
				x33 = x33.wrapping_add(1u32);
				t211 = R([vandq_u32(t211[0], live[0])]);
			}
			if any(&live) {
				let t621: R<1> = R([vandq_u32(live[0], x19[0])]);
				if any(&t621) {
					let t622: R<1> = R([vmulq_u32(t50[0], x21[0])]);
					let t623: R<1> = R([vaddq_u32(x4[0], t622[0])]);
					let t624 = words1(t623);
					stj_u32(t621, t54, |j| (x1 as *mut u8).add(t624[j] as usize * 1));
					let t625: R<1> = R([x7[0]]);
					let t626: R<1> = R([vaddq_u32(x21[0], t9[0])]);
					let t627: R<1> = R([vmulq_u32(t50[0], t626[0])]);
					let t628: R<1> = R([vaddq_u32(x4[0], t627[0])]);
					let t629 = words1(t628);
					stj_u32(t621, t625, |j| (x1 as *mut u8).add(t629[j] as usize * 1));
					let t630: R<1> = R([vaddq_u32(x21[0], t10[0])]);
					let t631: R<1> = R([vmulq_u32(t50[0], t630[0])]);
					let t632: R<1> = R([vaddq_u32(x4[0], t631[0])]);
					let t633 = words1(t632);
					stj_u32(t621, t8, |j| (x1 as *mut u8).add(t633[j] as usize * 1));
					let t634 = splat(3u32);
					let t635: R<1> = R([vaddq_u32(x21[0], t634[0])]);
					let t636: R<1> = R([vmulq_u32(t50[0], t635[0])]);
					let t637: R<1> = R([vaddq_u32(x4[0], t636[0])]);
					let t638 = splat(255u32);
					let t639 = words1(t637);
					stj_u32(t621, t638, |j| (x1 as *mut u8).add(t639[j] as usize * 1));
					let t640: R<1> = R([vaddq_u32(x21[0], t50[0])]);
					let t641: R<1> = R([vmulq_u32(t50[0], t640[0])]);
					let t642: R<1> = R([vaddq_u32(x4[0], t641[0])]);
					let t643 = words1(t642);
					stj_u32(t621, t1, |j| (x1 as *mut u8).add(t643[j] as usize * 1));
					let t644 = splat(5u32);
					let t645: R<1> = R([vaddq_u32(x21[0], t644[0])]);
					let t646: R<1> = R([vmulq_u32(t50[0], t645[0])]);
					let t647: R<1> = R([vaddq_u32(x4[0], t646[0])]);
					let t648 = words1(t647);
					stj_u32(t621, t1, |j| (x1 as *mut u8).add(t648[j] as usize * 1));
					let t649 = splat(6u32);
					let t650: R<1> = R([vaddq_u32(x21[0], t649[0])]);
					let t651: R<1> = R([vmulq_u32(t50[0], t650[0])]);
					let t652: R<1> = R([vaddq_u32(x4[0], t651[0])]);
					let t653 = words1(t652);
					stj_u32(t621, t1, |j| (x1 as *mut u8).add(t653[j] as usize * 1));
					let t654 = splat(7u32);
					let t655: R<1> = R([vaddq_u32(x21[0], t654[0])]);
					let t656: R<1> = R([vmulq_u32(t50[0], t655[0])]);
					let t657: R<1> = R([vaddq_u32(x4[0], t656[0])]);
					let t658 = words1(t657);
					stj_u32(t621, t8, |j| (x1 as *mut u8).add(t658[j] as usize * 1));
					let t659: R<1> = R([vaddq_u32(x4[0], t80[0])]);
					let t660 = words1(t659);
					stj_u32(t621, x22, |j| (x1 as *mut u8).add(t660[j] as usize * 1));
					res = R([vbslq_u32(t621[0], t8[0], res[0])]);
					live = R([vbicq_u32(live[0], t621[0])]);
				}
				if any(&live) {
					let t661: R<1> = R([vmulq_u32(t50[0], x21[0])]);
					let t662: R<1> = R([vaddq_u32(x4[0], t661[0])]);
					let t663 = splat(6u32);
					let t664 = words1(t662);
					stj_u32(live, t663, |j| (x1 as *mut u8).add(t664[j] as usize * 1));
					let t665: R<1> = R([x7[0]]);
					let t666: R<1> = R([vaddq_u32(x21[0], t9[0])]);
					let t667: R<1> = R([vmulq_u32(t50[0], t666[0])]);
					let t668: R<1> = R([vaddq_u32(x4[0], t667[0])]);
					let t669 = words1(t668);
					stj_u32(live, t665, |j| (x1 as *mut u8).add(t669[j] as usize * 1));
					let t670: R<1> = R([vaddq_u32(x21[0], t10[0])]);
					let t671: R<1> = R([vmulq_u32(t50[0], t670[0])]);
					let t672: R<1> = R([vaddq_u32(x4[0], t671[0])]);
					let t673 = words1(t672);
					stj_u32(live, x20, |j| (x1 as *mut u8).add(t673[j] as usize * 1));
					let t674 = splat(3u32);
					let t675: R<1> = R([vaddq_u32(x21[0], t674[0])]);
					let t676: R<1> = R([vmulq_u32(t50[0], t675[0])]);
					let t677: R<1> = R([vaddq_u32(x4[0], t676[0])]);
					let t678 = splat(255u32);
					let t679 = words1(t677);
					stj_u32(live, t678, |j| (x1 as *mut u8).add(t679[j] as usize * 1));
					let t680: R<1> = R([vaddq_u32(x21[0], t50[0])]);
					let t681: R<1> = R([vmulq_u32(t50[0], t680[0])]);
					let t682: R<1> = R([vaddq_u32(x4[0], t681[0])]);
					let t683 = words1(t682);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t683[j] as usize * 1));
					let t684 = splat(5u32);
					let t685: R<1> = R([vaddq_u32(x21[0], t684[0])]);
					let t686: R<1> = R([vmulq_u32(t50[0], t685[0])]);
					let t687: R<1> = R([vaddq_u32(x4[0], t686[0])]);
					let t688 = words1(t687);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t688[j] as usize * 1));
					let t689: R<1> = R([vaddq_u32(x21[0], t663[0])]);
					let t690: R<1> = R([vmulq_u32(t50[0], t689[0])]);
					let t691: R<1> = R([vaddq_u32(x4[0], t690[0])]);
					let t692 = words1(t691);
					stj_u32(live, t1, |j| (x1 as *mut u8).add(t692[j] as usize * 1));
					x75 = t8;
					x76 = 0u32;
					let mut t693 = live;
					loop {
						let t694 = splat(x76);
						let t695: R<1> = R([vcltq_u32(t694[0], x20[0])]);
						t693 = R([vandq_u32(t693[0], t695[0])]);
						if !any(&t693) { break; }
						let t696 = splat64(((-1i32) as i64) as u64);
						let t697 = splat64(((-1i32) as i64) as u64);
						let t698 = splat(x76);
						x77 = i56fd48f299ad019e(l, lid0, t693, x0, x5, x6, t696, t697, t698);
						let t699: R<1> = R([vceqq_u32(x77[0], t1[0])]);
						let t700: R<1> = R([vandq_u32(t693[0], t699[0])]);
						{
							res = R([vbslq_u32(t700[0], t54[0], res[0])]);
							live = R([vbicq_u32(live[0], t700[0])]);
						}
						let t701: R<1> = R([vandq_u32(t693[0], live[0])]);
						if any(&t701) {
							let t702 = cat_w(lo(x77), Z1);
							x79 = i1485cfebbeb1e879(l, lid0, t701, x0, x5, t702, &mut x78);
							x80 = t8;
							let t703: R<1> = R([vaddq_u32(x21[0], t54[0])]);
							let t704 = splat(4u32.wrapping_mul(x76));
							x81 = R([vaddq_u32(t703[0], t704[0])]);
							let t705: R<1> = R([vceqq_u32(x79[0], t9[0])]);
							let t706: R<1> = R([vandq_u32(t701[0], t705[0])]);
							if any(&t706) {
								let t707: R<1>;
								let t708 = bits(&t706);
								if t708.count_ones() <= 2 {
									let t709 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
									let t710 = core::mem::transmute::<R<1>, [u32; 8]>(x21);
									let t711 = core::mem::transmute::<R<2>, [u32; 16]>(x78);
									let mut t712 = [0u32; 8];
									let mut t713 = t708;
									while t713 != 0 {
										let j = t713.trailing_zeros() as usize;
										t713 &= t713 - 1;
										let t714 = ia571c110b6cd7139(l, lid0, splat(u32::MAX), x1, t709[j], t710[j], ((t711[8 + j] as u64) << 32 | t711[j] as u64) as i64);
										t712[j] = t714;
									}
									t707 = core::mem::transmute::<[u32; 8], R<1>>(t712);
								} else {
									t707 = i942dc814623c258a(l, lid0, t706, x1, x4, x21, x78);
								}
								x82 = t707;
								let t715: R<1> = R([vceqq_u32(x82[0], t1[0])]);
								let t716: R<1> = R([vandq_u32(t706[0], t715[0])]);
								{
									res = R([vbslq_u32(t716[0], t663[0], res[0])]);
									live = R([vbicq_u32(live[0], t716[0])]);
								}
								let t717: R<1> = R([vandq_u32(t706[0], live[0])]);
								if any(&t717) {
									x79 = R([vbslq_u32(t717[0], t10[0], x79[0])]);
									let t718: R<1> = R([vaddq_u32(x82[0], t9[0])]);
									let t719: R<1> = R([vmulq_u32(t50[0], t718[0])]);
									let t720: R<1> = R([vaddq_u32(x4[0], t719[0])]);
									let t721 = ix_on(t717, t720);
									let t722 = ld_u32(x1 as *const u8, t721, 1);
									x80 = R([vbslq_u32(t717[0], t722[0], x80[0])]);
								}
							}
							let t723: R<1> = R([vbicq_u32(t701[0], t705[0])]);
							if any(&t723) {
								let t724: R<1> = R([vceqq_u32(x79[0], t663[0])]);
								let t725: R<1> = R([vandq_u32(t723[0], t724[0])]);
								{
									res = R([vbslq_u32(t725[0], t663[0], res[0])]);
									live = R([vbicq_u32(live[0], t725[0])]);
								}
								let t726: R<1> = R([vbicq_u32(t723[0], t724[0])]);
								if any(&t726) {
									let t727: R<1> = R([vceqq_u32(x79[0], t8[0])]);
									let t728: R<1> = R([vandq_u32(t726[0], t727[0])]);
									{
										res = R([vbslq_u32(t728[0], t54[0], res[0])]);
										live = R([vbicq_u32(live[0], t728[0])]);
									}
								}
							}
							let t729: R<1> = R([vandq_u32(t701[0], live[0])]);
							if any(&t729) {
								let t730 = splat(1u32.wrapping_shl(x76 as u32));
								let t731: R<1> = R([vorrq_u32(x75[0], t730[0])]);
								x75 = R([vbslq_u32(t729[0], t731[0], x75[0])]);
								let t732: R<1> = R([vmulq_u32(t50[0], x81[0])]);
								let t733: R<1> = R([vaddq_u32(x4[0], t732[0])]);
								let t734 = words1(t733);
								stj_u32(t729, x79, |j| (x1 as *mut u8).add(t734[j] as usize * 1));
								let t735: R<1> = R([vaddq_u32(x81[0], t9[0])]);
								let t736: R<1> = R([vmulq_u32(t50[0], t735[0])]);
								let t737: R<1> = R([vaddq_u32(x4[0], t736[0])]);
								let t738 = words1(t737);
								stj_u32(t729, x80, |j| (x1 as *mut u8).add(t738[j] as usize * 1));
								let t739: R<1> = R([x78[0]]);
								let t740: R<1> = R([vaddq_u32(x81[0], t10[0])]);
								let t741: R<1> = R([vmulq_u32(t50[0], t740[0])]);
								let t742: R<1> = R([vaddq_u32(x4[0], t741[0])]);
								let t743 = words1(t742);
								stj_u32(t729, t739, |j| (x1 as *mut u8).add(t743[j] as usize * 1));
								let t744 = shr64(x78, 32u64 as u32);
								let t745: R<1> = R([t744[0]]);
								let t746: R<1> = R([vaddq_u32(x81[0], t674[0])]);
								let t747: R<1> = R([vmulq_u32(t50[0], t746[0])]);
								let t748: R<1> = R([vaddq_u32(x4[0], t747[0])]);
								let t749 = words1(t748);
								stj_u32(t729, t745, |j| (x1 as *mut u8).add(t749[j] as usize * 1));
							}
						}
						let t750: R<1> = R([vandq_u32(t693[0], live[0])]);
						let t751 = x76;
						x76 = x76.wrapping_add(1u32);
						t693 = R([vandq_u32(t693[0], live[0])]);
					}
					if any(&live) {
						let t752 = splat(7u32);
						let t753: R<1> = R([vaddq_u32(x21[0], t752[0])]);
						let t754: R<1> = R([vmulq_u32(t50[0], t753[0])]);
						let t755: R<1> = R([vaddq_u32(x4[0], t754[0])]);
						let t756 = words1(t755);
						stj_u32(live, x75, |j| (x1 as *mut u8).add(t756[j] as usize * 1));
						let t757: R<1> = R([vaddq_u32(x4[0], t80[0])]);
						let t758 = words1(t757);
						stj_u32(live, x22, |j| (x1 as *mut u8).add(t758[j] as usize * 1));
						res = R([vbslq_u32(live[0], t8[0], res[0])]);
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `ch_loc_src`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i417e6678c131dda1(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vshlq_u32(x0[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
	let t1 = splat(255u32);
	res = R([vandq_u32(t0[0], t1[0])]);
	return res;
}

/// `k0_atom`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i418117ece12194ca(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>, x4: R<2>, x5: R<1>, x6: &mut R<1>) -> R<1> {
	let [mut x8, mut x9] = [Z1; 2];
	let mut x7 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let mut t0 = live;
	loop {
		x8 = i5d02f5d1d602ff7b(l, lid0, t0, x0b, x0i, x5, &mut x7, &mut (*x6));
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x8[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(t0[0], t2[0])]);
		{
			res = R([vbslq_u32(t3[0], x8[0], res[0])]);
			live = R([vbicq_u32(live[0], t3[0])]);
		}
		t0 = R([vandq_u32(t0[0], live[0])]);
		if any(&t0) {
			let t4 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			t0 = R([vandq_u32(t0[0], t4[0])]);
		}
		if !any(&t0) { break; }
	}
	if any(&live) {
		let t5 = iota(x0i);
		let t6 = ix_on(live, t5);
		let t7 = ld_u64(x0b.wrapping_add(168u64 as usize) as *const u8, t6, 200);
		let t8 = sx64(x3);
		let t9 = cat_w(lo(x2), Z1);
		if3f1a9374d8e26e1(l, lid0, live, x1b, x1i, 1u32, t7, t9, t8, (-1i32) as i64, x4, x7);
		let t10: R<1>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
			let mut t13 = [0u32; 8];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = iaae5ffe804bb2e46(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t12[j], 30u32);
				t13[j] = vgetq_lane_u32::<0>(t15[0]);
			}
			t10 = core::mem::transmute::<[u32; 8], R<1>>(t13);
		} else {
			let t16: R<1> = R([vmulq_u32(t5[0], vdupq_n_u32(200))]);
			let t17: R<1> = R([vmulhiq_u32(t5[0], vdupq_n_u32(200))]);
			let t18 = cat_w(lo(t16), lo(t17));
			let t19 = splat64(x0b as usize as u64) + t18;
			let t20 = cat_w(lo(t19), hi(t19));
			t10 = i2f77d4d6f25d474c(l, lid0, live, t20, x5, 30u32);
		}
		x9 = t10;
		let t21 = splat(4294967295u32);
		let t22: R<1> = R([vceqq_u32(x9[0], t21[0])]);
		let mut t23 = Z1;
		let t24: R<1> = R([vandq_u32(live[0], t22[0])]);
		let t25: R<1> = R([vbicq_u32(live[0], t22[0])]);
		{
			t23 = R([vbslq_u32(t24[0], t21[0], t23[0])]);
		}
		if any(&t25) {
			let t26 = ib440ec4fb55525b1(l, lid0, t25, x0b, x0i, x1b, x1i, x2, x3, x9, &mut (*x6));
			t23 = R([vbslq_u32(t25[0], t26[0], t23[0])]);
		}
		res = R([vbslq_u32(live[0], t23[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `intern_hash_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i41e7de692909803d(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z1;
		let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			live = R([vbicq_u32(live[0], t3[0])]);
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					i07c9c1b771c1a842(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<1>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 8], R<1>>(t9);
					t6 = R([vmvnq_u32(t7[0])]);
				}
				x10 = t6;
				let t12: R<1> = R([vandq_u32(x10[0], live[0])]);
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z1;
				let t14: R<1> = R([vandq_u32(live[0], x10[0])]);
				let t15: R<1> = R([vbicq_u32(live[0], x10[0])]);
				if any(&t14) {
					let t16: R<1>;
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
							let t24 = i5e0ae8cd6d6e8ce2(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i5e0ae8cd6d6e8ce2(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(t13);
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

/// `fx_wants`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i41f8e7476d06a35e(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: i32, x2: bool) -> bool {
    let a0: u32 = (x0.wrapping_add(32usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	if ((a0) == (0u32)) {
		res = 1i32 != 0;
		return res;
	}
	if ((a0) == (1u32)) {
		let mut t0: bool = !x2;
		if !t0 {
			t0 = a1 != 1u32;
		}
		let mut t1: bool = t0;
		if !t1 {
			t1 = x1 < 0i32;
		}
		res = t1;
		return res;
	}
	let mut t2: bool = x2;
	if t2 {
		t2 = a1 == 2u32;
	}
	let mut t3: bool = t2;
	if t3 {
		t3 = x1 > 0i32;
	}
	res = t3;
	return res;
}

/// `sk_zigzag`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i421b93e78ad0d1d4(l: &Launch, lid0: u32, x0: i64) -> u64 {
	let mut live = splat(u32::MAX);
	let mut res: u64 = 0;
	res = (x0.wrapping_shl(1i64 as u32) ^ x0.wrapping_shr(63i64 as u32)) as u64;
	return res;
}

/// `wv_is_end`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i432ee795c44c84ee(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(6u32);
	let t1: R<1> = R([vceqq_u32(x0[0], t0[0])]);
	let t2 = splat(8u32);
	let t3: R<1> = R([vceqq_u32(x0[0], t2[0])]);
	res = R([vorrq_u32(t1[0], t3[0])]);
	return res;
}

/// `rr_first`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4340704f39043bdc(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	res = ief41f95d6ccb89c5(l, lid0, live, (x0.wrapping_add(8usize) as *const *const u8).read_unaligned(), x0.wrapping_add(32usize), x1);
	return res;
}

/// `merge_places_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4345bc92ea12dbf9(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if8f9aedd80c5c525(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i31094903b6b44f74(l, lid0, live, t2.as_ptr());
		let t6 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t7 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t8 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		let t9: u32 = (t6.as_ptr() as *const u32).read_unaligned().wrapping_add((t7.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t8);
		let t10 = i3587e9efd9ca59e9(l, lid0, live, t5, t9);
		let t11 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t12 = i78f67fed557d87ff(l, lid0, live, t0.as_ptr(), x8);
		let t13: u32 = (t11.as_ptr() as *const u32).read_unaligned().wrapping_mul((t12.as_ptr().wrapping_add(228usize) as *const u32).read_unaligned().wrapping_add(1u32));
		let t14 = i3587e9efd9ca59e9(l, lid0, live, t10, t13);
		let t15 = ic2fb3db72f4cba9e(l, lid0, live, (t0.as_ptr().wrapping_add(16usize) as *const *const u8).read_unaligned());
		let t16 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		t4 = i3587e9efd9ca59e9(l, lid0, live, t14, t15.wrapping_mul(t16));
	}
	res = t4;
	return res;
}

/// `i128_sub`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i434faa4ceb7b98e4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32) -> [[u8; 16]; 8] {
    let a0: u64 = (x0 as *const u64).read_unaligned();
    let a1: i64 = (x0.wrapping_add(8usize) as *const i64).read_unaligned();
	let [mut x2_0, mut x2_8] = [Z2; 2];
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 16);
	x2_0 = splat64(a0) - t2;
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x1b.wrapping_add(8u64 as usize) as *const u8, t3, 16);
	let t5 = splat64(a1 as u64) - t4;
	let t6 = ix_on(live, t0);
	let t7 = ld_u64(x1b as *const u8, t6, 16);
	let t8 = lt64(splat64(a0), t7);
	let mut t9 = Z1;
	let t10: R<1> = R([vandq_u32(live[0], t8[0])]);
	let t11: R<1> = R([vbicq_u32(live[0], t8[0])]);
	{
		let t12 = splat(1u32);
		t9 = R([vbslq_u32(t10[0], t12[0], t9[0])]);
	}
	{
		let t13 = Z1;
		t9 = R([vbslq_u32(t11[0], t13[0], t9[0])]);
	}
	let t14: R<1> = R([t9[0]]);
	x2_8 = t5 - cat_w(t14, Z1);
	let mut t15 = [[0u8; 16]; 8];
	let t16 = core::mem::transmute::<R<2>, [u32; 16]>(x2_0);
	let t17 = core::mem::transmute::<R<2>, [u32; 16]>(x2_8);
	for j in 0..8 { (t15[j].as_mut_ptr().add(0) as *mut u64).write_unaligned((t16[8 + j] as u64) << 32 | t16[j] as u64); (t15[j].as_mut_ptr().add(8) as *mut i64).write_unaligned(((t17[8 + j] as u64) << 32 | t17[j] as u64) as i64); }
	for j in 0..8 { { res[j] = (((t15.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `delta_stopped`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i43961c6d73e6846f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> bool {
	let mut live = k;
	let mut res: bool = false;
	if !any(&live) { return res; }
	let mut t0: bool = (x0.wrapping_add(90u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	if !t0 {
		t0 = (x0.wrapping_add(91u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	}
	res = t0;
	return res;
}

/// `merge_passes_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i439f6da715f1cebc(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x13: *const u8 = core::ptr::null();
	let [mut x12_16, mut x12_20] = [Z1; 2];
	let mut x12_0 = Z2;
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
	let t2: R<1> = R([vcgeq_u32(t0[0], t1[0])]);
	let t3: R<1> = R([vmvnq_u32(t2[0])]);
	let mut t4: R<1> = t2;
	if any(&t3) {
		let t5: R<1>;
		let t6 = bits(&t3);
		if t6.count_ones() <= 2 {
			let mut t7 = [0u32; 8];
			let mut t8 = t6;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
				t7[j] = if t9 { u32::MAX } else { 0 };
			}
			t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
		} else {
			let t10 = i43961c6d73e6846f(l, lid0, t3, arg5);
			t5 = splat(if t10 { u32::MAX } else { 0 });
		}
		t4 = R([vbslq_u32(t3[0], t5[0], t4[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t4[0])]);
	}
	if any(&live) {
		let t11 = i2e8a740feb0b898f(l, lid0, live, arg0, arg1, arg2, 0i32 != 0);
		let t12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t13 = iota(0u32);
		let t14 = ix_on(live, t13);
		let t15 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t14, 40);
		let t16 = ia88c326129157283(l, lid0, live, t12, t15);
		let t17 = ix_on(live, t13);
		x12_0 = ld_u64((t16.as_ptr() as *const u8) as *const u8, t17, 64);
		let t18 = addrs_w(x12_0, live);
		let t19 = ix_on(live, t13);
		x12_16 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(16) as *const u8, t19, 64);
		let t20 = ix_on(live, t13);
		x12_20 = ld_u32((t16.as_ptr() as *const u8).wrapping_add(20) as *const u8, t20, 64);
		x13 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t21 = ix_on(live, t13);
		let t22 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t21, 40);
		i5486a958fb096564(l, lid0, live, t11.as_ptr() as *const u8, 0u32, x12_0, 12u32, x12_0, x12_16, x12_20, t22, x10);
	}
}

/// `phase_freeze`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i43b050164629515a(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8) {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
	let mut live = k;
	if !any(&live) { return; }
	let t0 = i5d1e6755a9f85b05(l, lid0, live, x1);
	let t1 = i7e18a80d14e51ea7(l, lid0, live, x0);
	if34c62a603e7e2dc(l, lid0, live, x1, t0, (a0.wrapping_add(48usize) as *const u8).read_unaligned() as u32, (t1.as_ptr() as *const u32).read_unaligned());
	let t2 = i51ca57f8c0a59267(l, lid0, live, x0, x1);
	let t3 = i089732c819d78a5d(l, lid0, live, t2.as_ptr());
	let t4 = i5d1e6755a9f85b05(l, lid0, live, x1);
	(x1.wrapping_add((t4.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(t3);
	let t5 = ib8f6ffb1bfcd4b89(l, lid0, live, x1);
	if34c62a603e7e2dc(l, lid0, live, x1, t5, 0u32, 0u32);
	let t6 = i5f24ed675e925d7d(l, lid0, live, x1);
	if34c62a603e7e2dc(l, lid0, live, x1, t6, 0u32, 0u32);
}

/// `cands_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i43d14417e5c076d2(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8) -> [u8; 24] {
    let a0: u32 = (x1 as *const u32).read_unaligned();
    let a1: u32 = (x1.wrapping_add(4usize) as *const u32).read_unaligned();
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x2_0: u32 = 0;
	let mut x2_4: u32 = 0;
	let mut x2_8: u32 = 0;
	let mut x2_12: u32 = 0;
	let mut x2_16: u32 = 0;
	let mut x2_20: bool = false;
	let mut x2_21: u8 = 0;
	let mut x2_22: u16 = 0;
	let mut live = splat(u32::MAX);
	let mut res: [u8; 24] = [0u8; 24];
	x2_0 = a0;
	x2_4 = a1;
	x2_8 = i79a67b89af92e6ed(l, lid0, splat(u32::MAX), arg0, a0);
	x2_12 = i79a67b89af92e6ed(l, lid0, splat(u32::MAX), arg0, a1);
	x3 = a1;
	x4 = 0u32;
	loop {
		let mut t0: bool = x3 != 4294967295u32;
		if t0 {
			t0 = x3 != a0;
		}
		if !t0 { break; }
		let t1 = iccf92246b536d40a(l, lid0, splat(u32::MAX), arg0, x3);
		let t2 = ib1c631c7e82f2595(l, lid0, splat(u32::MAX), t1.as_ptr());
		x4 = x4.wrapping_add(t2);
		x3 = (t1.as_ptr().wrapping_add(52usize) as *const u32).read_unaligned();
	}
	let mut t3: bool = a0 == 4294967295u32;
	if !t3 {
		t3 = x3 != a0;
	}
	x2_20 = t3;
	let t4: u32;
	if x2_20 {
		let t5: u32;
		if ((x2_8) > (x2_12)) {
			t5 = x2_8;
		} else {
			t5 = x2_12;
		}
		t4 = t5;
	} else {
		t4 = x2_12.wrapping_sub(x2_8).wrapping_add(x4);
	}
	x2_16 = t4;
	let mut t6 = [0u8; 24];
	(t6.as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0);
	(t6.as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4);
	(t6.as_mut_ptr().add(8) as *mut u32).write_unaligned(x2_8);
	(t6.as_mut_ptr().add(12) as *mut u32).write_unaligned(x2_12);
	(t6.as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16);
	(t6.as_mut_ptr().add(20) as *mut bool).write_unaligned(x2_20);
	(t6.as_mut_ptr().add(21) as *mut u8).write_unaligned(x2_21);
	(t6.as_mut_ptr().add(22) as *mut u16).write_unaligned(x2_22);
	res = (t6.as_ptr() as *const [u8; 24]).read_unaligned();
	return res;
}

/// `consolidate_stats_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i43d95e22d1862129(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
	let gid0 = l.group[0] * l.block[0] + lid0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: *const u8 = core::ptr::null();
	let mut x10 = Z1;
	let mut live = splat(u32::MAX);
	if (((gid0) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((gid0) as u64) || ((0u32) as u64) > ((gid0) as u64 + 7))) {
		return;
	} else {
		let t0 = iota(gid0);
		let t1 = Z1;
		let t2: R<1> = R([vcneq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			live = R([vbicq_u32(live[0], t3[0])]);
		}
		if any(&live) {
			if (((x3 as *const u32).read_unaligned()) == (0u32)) {
				let t4 = bits(&live);
				let mut t5 = t4;
				while t5 != 0 {
					let j = t5.trailing_zeros() as usize;
					t5 &= t5 - 1;
					i07c9c1b771c1a842(l, lid0, arg0);
				}
			}
			x7 = 0u32;
			loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
				let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32 { u32::MAX } else { 0 });
				if ((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) != (0u32))) {
					let t7: R<1>;
					let t8 = bits(&live);
					let mut t9 = [0u32; 8];
					let mut t10 = t8;
					while t10 != 0 {
						let j = t10.trailing_zeros() as usize;
						t10 &= t10 - 1;
						let t11 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), x9);
						t9[j] = if t11 { u32::MAX } else { 0 };
					}
					t7 = core::mem::transmute::<[u32; 8], R<1>>(t9);
					t6 = R([vmvnq_u32(t7[0])]);
				}
				x10 = t6;
				let t12: R<1> = R([vandq_u32(x10[0], live[0])]);
				if any(&t12) {
					(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
				}
				let mut t13 = Z1;
				let t14: R<1> = R([vandq_u32(live[0], x10[0])]);
				let t15: R<1> = R([vbicq_u32(live[0], x10[0])]);
				if any(&t14) {
					let t16: R<1>;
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
							let t24 = ic7c327144948ab2e(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ic7c327144948ab2e(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
						t16 = splat(t29);
					}
					t13 = R([vbslq_u32(t14[0], t16[0], t13[0])]);
				}
				{
					t13 = R([vbslq_u32(t15[0], t1[0], t13[0])]);
				}
				let t30 = bits(&live);
				let t31 = core::mem::transmute::<R<1>, [u32; 8]>(t13);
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

/// `fx_rounds_own`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i43f6c8d4c7fa56ef(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = ie2eafda16d6e3230(l, lid0, live, x0, x1b, x1i, x2);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x3[0], t0[0])]);
	let t2 = iota(x1i);
	let t3 = ix_on(live, t2);
	let t4 = ld_u32(x1b.wrapping_add(32u64 as usize) as *const u8, t3, 88);
	let t5 = Z1;
	let t6: R<1> = R([vcneq_u32(t4[0], t5[0])]);
	let t7: R<1> = R([vandq_u32(t1[0], t6[0])]);
	let t8: R<1> = R([vandq_u32(live[0], t7[0])]);
	let mut t9: R<1> = t7;
	if any(&t8) {
		let t10 = ix_on(t8, t2);
		let t11 = ld_u32(x1b.wrapping_add(28u64 as usize) as *const u8, t10, 88);
		let t12 = splat(8u32);
		let t13: R<1> = R([vmulq_u32(t11[0], t12[0])]);
		let t14: R<1> = R([vaddq_u32(t13[0], x3[0])]);
		let t15: R<1>;
		let t16 = bits(&t8);
		if t16.count_ones() <= 2 {
			let t17 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t18 = core::mem::transmute::<R<1>, [u32; 8]>(t14);
			let mut t19 = [0u32; 8];
			let mut t20 = t16;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i793a484afe7d18bd(l, lid0, splat(u32::MAX), ((t17[8 + j] as u64) << 32 | t17[j] as u64) as usize as *const u8, t18[j]);
				t19[j] = if t21 { u32::MAX } else { 0 };
			}
			t15 = core::mem::transmute::<[u32; 8], R<1>>(t19);
		} else {
			t15 = i34384edc517d1117(l, lid0, t8, x0, t14);
		}
		t9 = R([vbslq_u32(t8[0], t15[0], t9[0])]);
	}
	let mut t22 = Z1;
	let t23: R<1> = R([vandq_u32(live[0], t9[0])]);
	let t24: R<1> = R([vbicq_u32(live[0], t9[0])]);
	{
		t22 = R([vbslq_u32(t23[0], x3[0], t22[0])]);
	}
	{
		t22 = R([vbslq_u32(t24[0], t0[0], t22[0])]);
	}
	res = t22;
	return res;
}

/// `merge_passes_more`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4464444c16b1aa87(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> bool {
	let mut x8: *const u8 = core::ptr::null();
	let mut x7_0: *const u8 = core::ptr::null();
	let mut x6_36: u32 = 0;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	let t0 = if8f9aedd80c5c525(l, lid0, splat(u32::MAX), arg0, x1, x2, 0i32 != 0);
	x6_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	let t1 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, splat(u32::MAX), t1, x6_36);
	x7_0 = (t2.as_ptr() as *const *const u8).read_unaligned();
	x8 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i0ae9de9c8bf4cb17(l, lid0, x7_0, 12u32, x6_36);
	return res;
}


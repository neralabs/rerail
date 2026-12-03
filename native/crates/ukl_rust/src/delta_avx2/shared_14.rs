//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `sk_end_few`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4923f20d84116f98(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: u64) {
	let mut x4: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let [mut x5, mut x6] = [Z1; 2];
	let mut x3 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	x3 = x1 & splat64((!4096i64.wrapping_sub(1i64)) as u64);
	x4 = (x0.wrapping_add(16usize) as *const u64).read_unaligned() as u32;
	x5 = ib7c24f594b631e17(l, lid0, live, x1);
	x6 = ib7c24f594b631e17(l, lid0, live, x1);
	x7 = 0u32;
	loop {
		if !(x7 < x4) { break; }
		let t0 = ge64s(splat64((x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64), x3);
		let t1: R<1> = R([vandq_u32(x5[0], t0[0])]);
		let t2 = splat64((x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64) - x3;
		let t3 = lt64s(t2, splat64(4096i64 as u64));
		x5 = R([vandq_u32(t1[0], t3[0])]);
		let t4: R<1> = R([vandq_u32(live[0], x6[0])]);
		let mut t5: R<1> = x6;
		if any(&t4) {
			let t6: R<1>;
			let t7 = bits(&t4);
			if t7.count_ones() <= 2 {
				let mut t8 = [0u32; 8];
				let mut t9 = t7;
				while t9 != 0 {
					let j = t9.trailing_zeros() as usize;
					t9 &= t9 - 1;
					let t10: i64 = (x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
					let t11 = i0811a12302195364(l, lid0, splat(u32::MAX), t10);
					t8[j] = if t11 { u32::MAX } else { 0 };
				}
				t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
			} else {
				let t12: i64 = (x0.wrapping_add(1360usize).wrapping_add((x7 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
				let t13 = i0811a12302195364(l, lid0, t4, t12);
				t6 = splat(if t13 { u32::MAX } else { 0 });
			}
			t5 = R([vbslq_u32(t4[0], t6[0], t5[0])]);
		}
		x6 = t5;
		let t14 = x7;
		x7 = x7.wrapping_add(1u32);
	}
	let t15: R<1> = R([vandq_u32(live[0], x5[0])]);
	if any(&t15) {
		x8 = 0u32;
		loop {
			if !(x8 < 4096u32) { break; }
			if any(&t15) { (x0.wrapping_add(2384usize).wrapping_add((x8 as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(0u32); }
			let t16 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t17 = core::mem::transmute::<R<2>, [u32; 16]>(x3);
		let t18 = bits(&t15);
		if t18 != 0 { let j = 31 - t18.leading_zeros() as usize; (x0.wrapping_add(24usize) as *mut i64).write_unaligned(((t17[8 + j] as u64) << 32 | t17[j] as u64) as i64); }
		if any(&t15) { (x0.wrapping_add(32usize) as *mut u64).write_unaligned(0u64); }
		if any(&t15) { (x0.wrapping_add(40usize) as *mut u64).write_unaligned(0u64); }
		x9 = 0u32;
		loop {
			if !(x9 < x4) { break; }
			let t19: u32;
			if (((x0.wrapping_add(1360usize).wrapping_add((((x9) as u64)).wrapping_mul(16u64) as usize).wrapping_add((1u64).wrapping_mul(8u64) as usize) as *const i64).read_unaligned()) > (0i64)) {
				t19 = 1u32;
			} else {
				t19 = 0u32;
			}
			if any(&t15) { (x0.wrapping_add(32usize) as *mut u64).write_unaligned((x0.wrapping_add(32usize) as *const u64).read_unaligned().wrapping_add(t19 as u64)); }
			let t20 = splat64((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64) - x3;
			let t21: R<1> = R([t20[0]]);
			let t22 = splat((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u32);
			let t23 = words1(t21);
			stj_u32(t15, t22, |j| (x0.wrapping_add(2384usize) as *mut u32).add(t23[j] as usize) as *mut u8);
			if any(&t15) { (x0.wrapping_add(40usize) as *mut u64).write_unaligned((x0.wrapping_add(40usize) as *const u64).read_unaligned().wrapping_add(((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64).wrapping_mul((x0.wrapping_add(1360usize).wrapping_add((x9 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64))); }
			let t24 = x9;
			x9 = x9.wrapping_add(1u32);
		}
		let t25: R<1>;
		let t26 = bits(&t15);
		if t26.count_ones() <= 2 {
			let t27 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let mut t28 = [0u32; 8];
			let mut t29 = t26;
			while t29 != 0 {
				let j = t29.trailing_zeros() as usize;
				t29 &= t29 - 1;
				let t30 = i6872a027d986fbe8(l, lid0, splat(u32::MAX), x0, ((t27[8 + j] as u64) << 32 | t27[j] as u64) as i64, x2);
				t28[j] = if t30 { u32::MAX } else { 0 };
			}
			t25 = core::mem::transmute::<[u32; 8], R<1>>(t28);
		} else {
			t25 = i100fd5a2e5555371(l, lid0, t15, x0, x1, x2);
		}
		if any(&t15) { (x0.wrapping_add(8usize) as *mut u64).write_unaligned(1u64); }
		if any(&t15) { (x0.wrapping_add(16usize) as *mut u64).write_unaligned(18446744073709551615u64); }
	}
	let t31: R<1> = R([vbicq_u32(live[0], x5[0])]);
	if any(&t31) {
		let t32: R<1> = R([vandq_u32(t31[0], x6[0])]);
		if any(&t32) {
			let t33 = bits(&t32);
			if t33.count_ones() <= 2 {
				let mut t34 = t33;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					i81cd153d6211179d(l, lid0, splat(u32::MAX), x0);
				}
			} else {
				i81cd153d6211179d(l, lid0, t32, x0);
			}
			x10 = 0u32;
			loop {
				if !(x10 < x4) { break; }
				let t35 = bits(&t32);
				if t35.count_ones() <= 2 {
					let mut t36 = t35;
					while t36 != 0 {
						let j = t36.trailing_zeros() as usize;
						t36 &= t36 - 1;
						let t37: i64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
						let t38: u64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
						i35b2ba8b658743f1(l, lid0, splat(u32::MAX), x0, t37, t38);
					}
				} else {
					let t39: i64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
					let t40: u64 = (x0.wrapping_add(1360usize).wrapping_add((x10 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
					i35b2ba8b658743f1(l, lid0, t32, x0, t39, t40);
				}
				let t41 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t42: R<1>;
			let t43 = bits(&t32);
			if t43.count_ones() <= 2 {
				let t44 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
				let mut t45 = [0u32; 8];
				let mut t46 = t43;
				while t46 != 0 {
					let j = t46.trailing_zeros() as usize;
					t46 &= t46 - 1;
					let t47 = id4f92de0a7d7b1fd(l, lid0, splat(u32::MAX), x0, ((t44[8 + j] as u64) << 32 | t44[j] as u64) as i64, x2);
					t45[j] = if t47 { u32::MAX } else { 0 };
				}
				t42 = core::mem::transmute::<[u32; 8], R<1>>(t45);
			} else {
				t42 = i01c8bcdbaa983924(l, lid0, t32, x0, x1, x2);
			}
		}
		let t48: R<1> = R([vbicq_u32(t31[0], x6[0])]);
		if any(&t48) {
			let t49 = bits(&t48);
			if t49.count_ones() <= 2 {
				let mut t50 = t49;
				while t50 != 0 {
					let j = t50.trailing_zeros() as usize;
					t50 &= t50 - 1;
					i799eab891560be4c(l, lid0, splat(u32::MAX), x0);
				}
			} else {
				i799eab891560be4c(l, lid0, t48, x0);
			}
			x11 = 0u32;
			loop {
				if !(x11 < x4) { break; }
				let t51 = bits(&t48);
				if t51.count_ones() <= 2 {
					let mut t52 = t51;
					while t52 != 0 {
						let j = t52.trailing_zeros() as usize;
						t52 &= t52 - 1;
						let t53: i64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
						let t54: u64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
						i5762d2261d77eb42(l, lid0, splat(u32::MAX), x0, t53, t54);
					}
				} else {
					let t55: i64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned();
					let t56: u64 = (x0.wrapping_add(1360usize).wrapping_add((x11 as u64).wrapping_mul(16u64) as usize).wrapping_add(1u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() as u64;
					i5762d2261d77eb42(l, lid0, t48, x0, t55, t56);
				}
				let t57 = x11;
				x11 = x11.wrapping_add(1u32);
			}
			let t58 = bits(&t48);
			if t58.count_ones() <= 2 {
				let t59 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
				let mut t60 = t58;
				while t60 != 0 {
					let j = t60.trailing_zeros() as usize;
					t60 &= t60 - 1;
					i5762d2261d77eb42(l, lid0, splat(u32::MAX), x0, ((t59[8 + j] as u64) << 32 | t59[j] as u64) as i64, x2);
				}
			} else {
				i14f3a14b315b983d(l, lid0, t48, x0, x1, x2);
			}
			let t61 = bits(&t48);
			if t61.count_ones() <= 2 {
				let mut t62 = t61;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					id69a61805849c379(l, lid0, splat(u32::MAX), x0);
				}
			} else {
				id69a61805849c379(l, lid0, t48, x0);
			}
		}
	}
}

/// `ukl_sg_min_native`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4932fbab06ffa229(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = bits(&live);
	let t1 = core::mem::transmute::<R<1>, [u32; 8]>(x0);
	let mut t2: u32 = u32::MAX;
	for j in 0..8 { if (t0 >> j) & 1 != 0 { let (r, x) = (t2, t1[j] as u32); t2 = r.min(x); } }
	res = t2 as u32;
	return res;
}

/// `probe_bound`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4941c3d9e10b43bd(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let mut x3: u32 = 0;
	let mut x17: u32 = 0;
	let mut x21: u32 = 0;
	let mut x24: u32 = 0;
	let mut x28: u32 = 0;
	let mut x30: u32 = 0;
	let [mut x1, mut x2, mut x4, mut x5, mut x7, mut x9, mut x10, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x18, mut x20, mut x25, mut x27, mut x23_0, mut x23_4] = [Z1; 19];
	let [mut x6, mut x8, mut x19, mut x22, mut x26, mut x29] = [Z2; 6];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	x1 = t0;
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	x2 = ld_u32(x0b.wrapping_add(136u64 as usize) as *const u8, t2, 200);
	let mut t3 = live;
	loop {
		let t4 = splat(4294967295u32);
		let t5: R<1> = R([vcneq_u32(x2[0], t4[0])]);
		t3 = R([vandq_u32(t3[0], t5[0])]);
		if !any(&t3) { break; }
		let mut t6 = Z1;
		let t7 = ix_on(t3, t1);
		let t8 = ld_u64(x0b as *const u8, t7, 200);
		let t9 = i8606449c724b172b(l, lid0, t3, t8, x2);
		x4 = x2;
		let t10 = iota(0u32);
		let t11 = ix_on(t3, t10);
		let t12 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t11, 80);
		let t13 = ix_on(t3, t10);
		let t14 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t13, 80);
		x5 = R([vsubq_u32(t12[0], t14[0])]);
		let t15 = ix_on(t3, t10);
		let t16 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t15, 80);
		x2 = R([vbslq_u32(t3[0], t16[0], x2[0])]);
		let t17 = core::mem::transmute::<R<1>, [u32; 8]>(t3);
		for j in 0..8 { if t17[j] != 0 { core::ptr::copy(((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80)), (x0b.wrapping_add(16u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 80); } }
		let t18: R<1> = R([vceqq_u32(x5[0], t0[0])]);
		let t19: R<1> = R([vandq_u32(t3[0], t18[0])]);
		if any(&t19) {
			t6 = R([vorrq_u32(t6[0], t19[0])]);
		}
		let t20: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t6[0])]);
		if any(&t20) {
			let t21 = ix_on(t20, t10);
			let t22 = ld_u8((t9.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t21, 80);
			let t23: R<1> = R([vtstq_u32(t22[0], t22[0])]);
			let t24: R<1> = R([vandq_u32(t20[0], t23[0])]);
			if any(&t24) {
				let t25 = ix_on(t24, t1);
				let t26 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t25, 200);
				let t27: R<1> = R([vcneq_u32(t26[0], t0[0])]);
				let mut t28 = Z2;
				let t29: R<1> = R([vandq_u32(t24[0], t27[0])]);
				let t30: R<1> = R([vbicq_u32(t24[0], t27[0])]);
				if any(&t29) {
					let t31 = ix_on(t29, t10);
					let t32 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t31, 80);
					let t33: R<1>;
					let t34 = bits(&t29);
					if t34.count_ones() <= 2 {
						let mut t35 = [0u32; 8];
						let mut t36 = t34;
						while t36 != 0 {
							let j = t36.trailing_zeros() as usize;
							t36 &= t36 - 1;
							let t37 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
							t35[j] = t37;
						}
						t33 = core::mem::transmute::<[u32; 8], R<1>>(t35);
					} else {
						let t38: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
						let t39: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
						let t40 = cat_w(lo(t38), lo(t39));
						let t41 = splat64(x0b as usize as u64) + t40;
						let t42 = cat_w(lo(t41), hi(t41));
						t33 = i046cb95311d890c8(l, lid0, t29, t42, t0);
					}
					let t43 = splat(8u32);
					let t44: R<1> = R([vmulq_u32(t43[0], t33[0])]);
					let t45 = splat(648u32);
					let t46: R<1> = R([vaddq_u32(t45[0], t44[0])]);
					let t47: R<1> = R([t46[0]]);
					let t48 = t32 + cat_w(t47, Z1);
					let t49 = lda_u64(t48, t29);
					t28 = R(core::array::from_fn(|r| vbslq_u32(t29[0], t49[r], t28[r])));
				}
				{
					let t50 = splat64(0u64);
					t28 = R(core::array::from_fn(|r| vbslq_u32(t30[0], t50[r], t28[r])));
				}
				x6 = t28;
				let t51 = eq64(x6, splat64(0u64));
				let t52: R<1> = R([vandq_u32(t24[0], t51[0])]);
				if any(&t52) {
					let t53: R<1> = R([vaddq_u32(x1[0], x5[0])]);
					x1 = R([vbslq_u32(t52[0], t53[0], x1[0])]);
					t6 = R([vorrq_u32(t6[0], t52[0])]);
				}
				let t54: R<1> = R([vbicq_u32(vandq_u32(t24[0], live[0]), t6[0])]);
				if any(&t54) {
					let t55 = ix_on(t54, t10);
					let t56 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t55, 80);
					let t57 = t56 + splat64(632u64);
					x7 = lda_u32(t57, t54);
					let t58: R<2>;
					let t59 = bits(&t54);
					if t59.count_ones() <= 2 {
						let t60 = core::mem::transmute::<R<2>, [u32; 16]>(x6);
						let t61 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
						let mut t62 = [0u32; 16];
						let mut t63 = t59;
						while t63 != 0 {
							let j = t63.trailing_zeros() as usize;
							t63 &= t63 - 1;
							let t64 = i76770aa9d4fe605b(l, lid0, splat(u32::MAX), (t60[8 + j] as u64) << 32 | t60[j] as u64, t61[j]);
							let t65: u64 = t64;
							t62[j] = t65 as u32;
							t62[8 + j] = (t65 >> 32) as u32;
						}
						t58 = core::mem::transmute::<[u32; 16], R<2>>(t62);
					} else {
						t58 = i37f75ddbc29308b4(l, lid0, t54, x6, x7);
					}
					x8 = t58;
					let t66 = ix_on(t54, t10);
					let t67 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t66, 80);
					let t68: R<2>;
					let t69 = bits(&t54);
					if t69.count_ones() <= 2 {
						let mut t70 = [0u32; 16];
						let mut t71 = t69;
						while t71 != 0 {
							let j = t71.trailing_zeros() as usize;
							t71 &= t71 - 1;
							let t72 = ic9d296e850b525cf(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
							let t73: u64 = t72 as u64;
							t70[j] = t73 as u32;
							t70[8 + j] = (t73 >> 32) as u32;
						}
						t68 = core::mem::transmute::<[u32; 16], R<2>>(t70);
					} else {
						let t74: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
						let t75: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
						let t76 = cat_w(lo(t74), lo(t75));
						let t77 = splat64(x0b as usize as u64) + t76;
						let t78 = cat_w(lo(t77), hi(t77));
						t68 = i0482d33391214f16(l, lid0, t54, t78, 0u32);
					}
					let t79: R<1>;
					let t80 = bits(&t54);
					if t80.count_ones() <= 2 {
						let t81 = core::mem::transmute::<R<2>, [u32; 16]>(t68);
						let t82 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
						let mut t83 = [0u32; 8];
						let mut t84 = t80;
						while t84 != 0 {
							let j = t84.trailing_zeros() as usize;
							t84 &= t84 - 1;
							let t85 = i87318ad3e22927be(l, lid0, splat(u32::MAX), ((t81[8 + j] as u64) << 32 | t81[j] as u64) as i64, t82[j]);
							t83[j] = t85;
						}
						t79 = core::mem::transmute::<[u32; 8], R<1>>(t83);
					} else {
						t79 = i3e5aa0d5c66006d2(l, lid0, t54, t68, x7);
					}
					let t86 = splat(4u32);
					let t87: R<1> = R([vmulq_u32(t86[0], t79[0])]);
					let t88: R<1> = R([t87[0]]);
					let t89 = x6 + cat_w(t88, Z1);
					let t90 = t67 + t89;
					x9 = lda_u32(t90, t54);
					let mut t91 = t54;
					loop {
						let t92: R<1> = R([vcneq_u32(x9[0], t0[0])]);
						t91 = R([vandq_u32(t91[0], t92[0])]);
						if !any(&t91) { break; }
						let t93 = ix_on(t91, t10);
						let t94 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t93, 80);
						let t95: R<1> = R([vaddq_u32(t94[0], x9[0])]);
						let t96 = splat(1u32);
						let t97: R<1> = R([vsubq_u32(t95[0], t96[0])]);
						let t98 = ix_on(t91, t1);
						let t99 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t98, 200);
						let t100: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
						let t101: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
						let t102 = cat_w(lo(t100), lo(t101));
						let t103 = splat64(x0b as usize as u64) + t102;
						let t104 = cat_w(lo(t103), hi(t103));
						let t105 = i23c98e95319e4c9a(l, lid0, t91, t104, t9.as_ptr() as *const u8, 0u32, t97, t99);
						let t106 = splat(0i32 as u32);
						let t107: R<1> = R([vceqq_u32(t105[0], t106[0])]);
						let t108: R<1> = R([vandq_u32(t91[0], t107[0])]);
						{
							let t109 = x1;
							x1 = R([vsubq_u32(x1[0], t108[0])]);
						}
						let t110: R<1> = R([vandq_u32(t91[0], live[0])]);
						if any(&t110) {
							let t111 = ix_on(t110, t10);
							let t112 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t111, 80);
							let t113: R<1> = R([vsubq_u32(x9[0], t96[0])]);
							let t114: R<1> = R([vmulq_u32(t86[0], t113[0])]);
							let t115: R<1> = R([t114[0]]);
							let t116 = x8 + cat_w(t115, Z1);
							let t117 = t112 + t116;
							let t118 = lda_u32(t117, t110);
							x9 = R([vbslq_u32(t110[0], t118[0], x9[0])]);
						}
					}
					t6 = R([vorrq_u32(t6[0], t54[0])]);
				}
			}
			let t119: R<1> = R([vbicq_u32(vandq_u32(t20[0], live[0]), t6[0])]);
			if any(&t119) {
				let t120 = ix_on(t119, t1);
				let t121 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t120, 200);
				let t122: R<1> = R([vcneq_u32(t121[0], t0[0])]);
				let t123: R<1> = R([vandq_u32(t119[0], t122[0])]);
				let mut t124: R<1> = t122;
				if any(&t123) {
					let t125: R<1>;
					let t126 = bits(&t123);
					if t126.count_ones() <= 2 {
						let t127 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
						let mut t128 = [0u32; 8];
						let mut t129 = t126;
						while t129 != 0 {
							let j = t129.trailing_zeros() as usize;
							t129 &= t129 - 1;
							let t130 = ifdb46eb232545f15(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t127[j]);
							t128[j] = if t130 { u32::MAX } else { 0 };
						}
						t125 = core::mem::transmute::<[u32; 8], R<1>>(t128);
					} else {
						let t131: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
						let t132: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
						let t133 = cat_w(lo(t131), lo(t132));
						let t134 = splat64(x0b as usize as u64) + t133;
						let t135 = cat_w(lo(t134), hi(t134));
						t125 = i48e8effa91166151(l, lid0, t123, t135, x4);
					}
					let t136: R<1> = R([vmvnq_u32(t125[0])]);
					t124 = R([vbslq_u32(t123[0], t136[0], t124[0])]);
				}
				let t137: R<1> = R([vandq_u32(t119[0], t124[0])]);
				if any(&t137) {
					t6 = R([vorrq_u32(t6[0], t137[0])]);
				}
				let t138: R<1> = R([vbicq_u32(vandq_u32(t119[0], live[0]), t6[0])]);
				if any(&t138) {
					let t139: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
					let t140: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
					let t141 = cat_w(lo(t139), lo(t140));
					let t142 = splat64(x0b as usize as u64) + t141;
					let t143 = cat_w(lo(t142), hi(t142));
					let t144 = i4652f31644d596e4(l, lid0, t138, t143, t9.as_ptr() as *const u8, 0u32);
					let t145: R<1> = R([vandq_u32(t138[0], t144[0])]);
					if any(&t145) {
						let t146 = ix_on(t145, t1);
						let t147 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t146, 200);
						let t148 = ix_on(t145, t1);
						let t149 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t148, 200);
						let t150: R<1> = R([vsubq_u32(t147[0], t149[0])]);
						let t151: R<1> = R([vaddq_u32(x1[0], t150[0])]);
						x1 = R([vbslq_u32(t145[0], t151[0], x1[0])]);
						t6 = R([vorrq_u32(t6[0], t145[0])]);
					}
					let t152: R<1> = R([vbicq_u32(vandq_u32(t138[0], live[0]), t6[0])]);
					if any(&t152) {
						let t153 = ix_on(t152, t1);
						let t154 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t153, 200);
						let t155: R<1> = R([vceqq_u32(t154[0], t0[0])]);
						let t156: R<1> = R([vandq_u32(t152[0], t155[0])]);
						if any(&t156) {
							let t157: R<1> = R([vaddq_u32(x1[0], x5[0])]);
							x1 = R([vbslq_u32(t156[0], t157[0], x1[0])]);
							t6 = R([vorrq_u32(t6[0], t156[0])]);
						}
						let t158: R<1> = R([vbicq_u32(vandq_u32(t152[0], live[0]), t6[0])]);
						if any(&t158) {
							x10 = t0;
							let mut t159 = t158;
							loop {
								let t160 = ix_on(t159, t1);
								let t161 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t160, 200);
								let t162: R<1> = R([vcltq_u32(x10[0], t161[0])]);
								let t163 = ix_on(t159, t10);
								let t164 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(56u64 as usize) as *const u8, t163, 80);
								let t165: R<1> = R([vcltq_u32(x10[0], t164[0])]);
								let t166: R<1> = R([vandq_u32(t162[0], t165[0])]);
								let t167: R<1> = R([vandq_u32(t159[0], t166[0])]);
								let mut t168: R<1> = t166;
								if any(&t167) {
									let t169 = ix_on(t167, t10);
									let t170 = ld_u64((t9.as_ptr() as *const u8).wrapping_add(24u64 as usize) as *const u8, t169, 80);
									let t171: R<1> = R([x10[0]]);
									let t172 = t170 + cat_w(t171, Z1);
									let t173 = lda_u8(t172, t167);
									let t174: R<1>;
									let t175 = bits(&t167);
									if t175.count_ones() <= 2 {
										let t176 = core::mem::transmute::<R<1>, [u32; 8]>(x10);
										let mut t177 = [0u32; 8];
										let mut t178 = t175;
										while t178 != 0 {
											let j = t178.trailing_zeros() as usize;
											t178 &= t178 - 1;
											let t179 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), t176[j]);
											t177[j] = t179;
										}
										t174 = core::mem::transmute::<[u32; 8], R<1>>(t177);
									} else {
										let t180: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
										let t181: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
										let t182 = cat_w(lo(t180), lo(t181));
										let t183 = splat64(x0b as usize as u64) + t182;
										let t184 = cat_w(lo(t183), hi(t183));
										t174 = i046cb95311d890c8(l, lid0, t167, t184, x10);
									}
									let t185: R<1> = R([vceqq_u32(t173[0], t174[0])]);
									t168 = R([vbslq_u32(t167[0], t185[0], t168[0])]);
								}
								t159 = R([vandq_u32(t159[0], t168[0])]);
								if !any(&t159) { break; }
								let t186 = x10;
								x10 = R([vsubq_u32(x10[0], t159[0])]);
							}
							let t187 = ix_on(t158, t1);
							let t188 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t187, 200);
							let t189: R<1> = R([vceqq_u32(x10[0], t188[0])]);
							let t190: R<1> = R([vandq_u32(t158[0], t189[0])]);
							if any(&t190) {
								let t191 = ix_on(t190, t10);
								x11 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t191, 80);
								let t192 = ix_on(t190, t10);
								x12 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t192, 80);
								let mut t193 = t190;
								loop {
									let t194: R<1> = R([vcltq_u32(x11[0], x12[0])]);
									t193 = R([vandq_u32(t193[0], t194[0])]);
									if !any(&t193) { break; }
									let t195: R<1> = R([vaddq_u32(x11[0], x12[0])]);
									x13 = R([vshlq_u32(t195[0], vdupq_n_s32(-1))]);
									let t196: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
									let t197: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
									let t198 = cat_w(lo(t196), lo(t197));
									let t199 = splat64(x0b as usize as u64) + t198;
									let t200 = cat_w(lo(t199), hi(t199));
									let t201 = i23c98e95319e4c9a(l, lid0, t193, t200, t9.as_ptr() as *const u8, 0u32, x13, x10);
									let t202 = splat(0i32 as u32);
									let t203: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t201[0]), vreinterpretq_s32_u32(t202[0]))]);
									let t204: R<1> = R([vandq_u32(t193[0], t203[0])]);
									{
										let t205 = splat(1u32);
										let t206: R<1> = R([vaddq_u32(x13[0], t205[0])]);
										x11 = R([vbslq_u32(t204[0], t206[0], x11[0])]);
									}
									let t207: R<1> = R([vbicq_u32(t193[0], t203[0])]);
									{
										x12 = R([vbslq_u32(t207[0], x13[0], x12[0])]);
									}
								}
								x14 = x11;
								let t208 = ix_on(t190, t10);
								x12 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t208, 80);
								let mut t209 = t190;
								loop {
									let t210: R<1> = R([vcltq_u32(x11[0], x12[0])]);
									t209 = R([vandq_u32(t209[0], t210[0])]);
									if !any(&t209) { break; }
									let t211: R<1> = R([vaddq_u32(x11[0], x12[0])]);
									x15 = R([vshlq_u32(t211[0], vdupq_n_s32(-1))]);
									let t212: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
									let t213: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
									let t214 = cat_w(lo(t212), lo(t213));
									let t215 = splat64(x0b as usize as u64) + t214;
									let t216 = cat_w(lo(t215), hi(t215));
									let t217 = i23c98e95319e4c9a(l, lid0, t209, t216, t9.as_ptr() as *const u8, 0u32, x15, x10);
									let t218 = splat(0i32 as u32);
									let t219: R<1> = R([vcleq_s32(vreinterpretq_s32_u32(t217[0]), vreinterpretq_s32_u32(t218[0]))]);
									let t220: R<1> = R([vandq_u32(t209[0], t219[0])]);
									{
										let t221 = splat(1u32);
										let t222: R<1> = R([vaddq_u32(x15[0], t221[0])]);
										x11 = R([vbslq_u32(t220[0], t222[0], x11[0])]);
									}
									let t223: R<1> = R([vbicq_u32(t209[0], t219[0])]);
									{
										x12 = R([vbslq_u32(t223[0], x15[0], x12[0])]);
									}
								}
								let t224: R<1> = R([vsubq_u32(x11[0], x14[0])]);
								let t225: R<1> = R([vaddq_u32(x1[0], t224[0])]);
								x1 = R([vbslq_u32(t190[0], t225[0], x1[0])]);
								t6 = R([vorrq_u32(t6[0], t190[0])]);
							}
							let t226: R<1> = R([vbicq_u32(vandq_u32(t158[0], live[0]), t6[0])]);
							if any(&t226) {
								x16 = t4;
								x17 = 0u32;
								let t227: R<1>;
								let t228 = bits(&t226);
								if t228.count_ones() <= 2 {
									let mut t229 = [0u32; 8];
									let mut t230 = t228;
									while t230 != 0 {
										let j = t230.trailing_zeros() as usize;
										t230 &= t230 - 1;
										let t231: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
										let t232 = id58af15ebada9a13(l, lid0, splat(u32::MAX), t231);
										t229[j] = t232;
									}
									t227 = core::mem::transmute::<[u32; 8], R<1>>(t229);
								} else {
									t227 = i1d154bedb7f4de09(l, lid0, t226, t9.as_ptr() as *const u8, 0u32);
								}
								x18 = t227;
								let mut t233 = t226;
								loop {
									let t234 = splat(x17);
									let t235: R<1> = R([vcltq_u32(t234[0], x18[0])]);
									let t236: R<1> = R([vceqq_u32(x16[0], t4[0])]);
									let t237: R<1> = R([vandq_u32(t235[0], t236[0])]);
									t233 = R([vandq_u32(t233[0], t237[0])]);
									if !any(&t233) { break; }
									let mut t238 = Z1;
									let t239: R<2>;
									let t240 = bits(&t233);
									if t240.count_ones() <= 2 {
										let mut t241 = [0u32; 16];
										let mut t242 = t240;
										while t242 != 0 {
											let j = t242.trailing_zeros() as usize;
											t242 &= t242 - 1;
											let t243: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
											let t244 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), t243, x17);
											let t245: u64 = t244 as usize as u64;
											t241[j] = t245 as u32;
											t241[8 + j] = (t245 >> 32) as u32;
										}
										t239 = core::mem::transmute::<[u32; 16], R<2>>(t241);
									} else {
										t239 = i8c672693af5a6bcf(l, lid0, t233, t9.as_ptr() as *const u8, 0u32, x17);
									}
									x19 = t239;
									let t246 = addrs_w(x19, t233);
									let t247 = x19 + splat64(4u64);
									let t248: [usize; 8] = core::array::from_fn(|j| t246[j].wrapping_add(4u64 as u64 as usize));
									let t249 = ldj_u32(|j| (t248[j] as *const u8) as *const u8);
									let t250 = splat(2u32);
									let t251: R<1> = R([vceqq_u32(t249[0], t250[0])]);
									let t252 = x19 + splat64(0u64);
									let t253: [usize; 8] = core::array::from_fn(|j| t246[j].wrapping_add(0u64 as u64 as usize));
									let t254 = ldj_u32(|j| (t253[j] as *const u8) as *const u8);
									let t255 = ix_on(t233, t1);
									let t256 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t255, 200);
									let t257: R<1> = R([vcgeq_u32(t254[0], t256[0])]);
									x20 = R([vandq_u32(t251[0], t257[0])]);
									x21 = 0u32;
									let mut t258 = t233;
									loop {
										let t259 = ix_on(t258, t1);
										let t260 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t259, 200);
										let t261 = splat(x21);
										let t262: R<1> = R([vcltq_u32(t261[0], t260[0])]);
										let t263: R<1> = R([vandq_u32(t262[0], x20[0])]);
										t258 = R([vandq_u32(t258[0], t263[0])]);
										if !any(&t258) { break; }
										let t264: R<1>;
										let t265 = bits(&t258);
										if t265.count_ones() <= 2 {
											let t266 = core::mem::transmute::<R<2>, [u32; 16]>(x19);
											let mut t267 = [0u32; 8];
											let mut t268 = t265;
											while t268 != 0 {
												let j = t268.trailing_zeros() as usize;
												t268 &= t268 - 1;
												let t269 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t266[8 + j] as u64) << 32 | t266[j] as u64) as usize as *const u8, x21);
												t267[j] = t269;
											}
											t264 = core::mem::transmute::<[u32; 8], R<1>>(t267);
										} else {
											let t270 = splat(x21);
											t264 = i71630803d8011a34(l, lid0, t258, x19, t270);
										}
										let t271: R<1>;
										let t272 = bits(&t258);
										if t272.count_ones() <= 2 {
											let mut t273 = [0u32; 8];
											let mut t274 = t272;
											while t274 != 0 {
												let j = t274.trailing_zeros() as usize;
												t274 &= t274 - 1;
												let t275 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x21);
												t273[j] = t275;
											}
											t271 = core::mem::transmute::<[u32; 8], R<1>>(t273);
										} else {
											let t276: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
											let t277: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
											let t278 = cat_w(lo(t276), lo(t277));
											let t279 = splat64(x0b as usize as u64) + t278;
											let t280 = cat_w(lo(t279), hi(t279));
											let t281 = splat(x21);
											t271 = i046cb95311d890c8(l, lid0, t258, t280, t281);
										}
										let t282: R<1> = R([vceqq_u32(t264[0], t271[0])]);
										x20 = R([vbslq_u32(t258[0], t282[0], x20[0])]);
										let t283: R<1> = R([vandq_u32(t258[0], live[0])]);
										let t284 = x21;
										x21 = x21.wrapping_add(1u32);
									}
									let t285: R<1> = R([vmvnq_u32(x20[0])]);
									let t286: R<1> = R([vandq_u32(t233[0], t285[0])]);
									if any(&t286) {
										t238 = R([vorrq_u32(t238[0], t286[0])]);
									}
									let t287: R<1> = R([vbicq_u32(vandq_u32(t233[0], live[0]), t238[0])]);
									if any(&t287) {
										let t288: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
										let t289: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
										let t290 = cat_w(lo(t288), lo(t289));
										let t291 = splat64(x0b as usize as u64) + t290;
										let t292 = cat_w(lo(t291), hi(t291));
										i9d7706b14bce48e2(l, lid0, t287, t292, x19);
										let t293 = ix_on(t287, t1);
										let t294 = ld_u32(x0b.wrapping_add(160u64 as usize) as *const u8, t293, 200);
										let t295 = ix_on(t287, t1);
										let t296 = ld_u32(x0b.wrapping_add(156u64 as usize) as *const u8, t295, 200);
										let t297: R<1> = R([vsubq_u32(t294[0], t296[0])]);
										x16 = R([vbslq_u32(t287[0], t297[0], x16[0])]);
									}
									let t298: R<1> = R([vandq_u32(t233[0], live[0])]);
									let t299 = x17;
									x17 = x17.wrapping_add(1u32);
								}
								let t300: R<1> = R([vceqq_u32(x16[0], t4[0])]);
								let t301 = ix_on(t226, t1);
								let t302 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t301, 200);
								let t303 = splat(1u32);
								let t304: R<1> = R([vceqq_u32(t302[0], t303[0])]);
								let t305: R<1> = R([vandq_u32(t300[0], t304[0])]);
								let t306 = ix_on(t226, t10);
								let t307 = ld_u64((t9.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t306, 80);
								let t308 = ne64(t307, splat64(0u64));
								let t309: R<1> = R([vandq_u32(t305[0], t308[0])]);
								let t310 = ix_on(t226, t10);
								let t311 = ld_u32((t9.as_ptr() as *const u8).wrapping_add(40u64 as usize) as *const u8, t310, 80);
								let t312 = splat(2u32);
								let t313: R<1> = R([vcneq_u32(t311[0], t312[0])]);
								let t314: R<1> = R([vandq_u32(t309[0], t313[0])]);
								let t315: R<1> = R([vandq_u32(t226[0], t314[0])]);
								if any(&t315) {
									let t316 = ix_on(t315, t10);
									let t317 = ld_u64((t9.as_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8, t316, 80);
									let t318: R<1>;
									let t319 = bits(&t315);
									if t319.count_ones() <= 2 {
										let mut t320 = [0u32; 8];
										let mut t321 = t319;
										while t321 != 0 {
											let j = t321.trailing_zeros() as usize;
											t321 &= t321 - 1;
											let t322 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
											t320[j] = t322;
										}
										t318 = core::mem::transmute::<[u32; 8], R<1>>(t320);
									} else {
										let t323: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
										let t324: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
										let t325 = cat_w(lo(t323), lo(t324));
										let t326 = splat64(x0b as usize as u64) + t325;
										let t327 = cat_w(lo(t326), hi(t326));
										t318 = i046cb95311d890c8(l, lid0, t315, t327, t0);
									}
									let t328: R<2>;
									let t329 = bits(&t315);
									if t329.count_ones() <= 2 {
										let t330 = core::mem::transmute::<R<2>, [u32; 16]>(t317);
										let t331 = core::mem::transmute::<R<1>, [u32; 8]>(t318);
										let mut t332 = [0u32; 16];
										let mut t333 = t329;
										while t333 != 0 {
											let j = t333.trailing_zeros() as usize;
											t333 &= t333 - 1;
											let t334 = i82c196956b6d4d35(l, lid0, splat(u32::MAX), ((t330[8 + j] as u64) << 32 | t330[j] as u64) as usize as *const u8, t331[j]);
											let t335: u64 = t334 as usize as u64;
											t332[j] = t335 as u32;
											t332[8 + j] = (t335 >> 32) as u32;
										}
										t328 = core::mem::transmute::<[u32; 16], R<2>>(t332);
									} else {
										t328 = i041a820f3f3153ad(l, lid0, t315, t317, t318);
									}
									x22 = t328;
									let t336 = addrs_w(x22, t315);
									let t337 = ne64(x22, splat64(0u64));
									let t338: R<1> = R([vandq_u32(t315[0], t337[0])]);
									if any(&t338) {
										let t339: R<2>;
										let t340 = bits(&t338);
										if t340.count_ones() <= 2 {
											let mut t341 = [0u32; 16];
											let mut t342 = t340;
											while t342 != 0 {
												let j = t342.trailing_zeros() as usize;
												t342 &= t342 - 1;
												let t343 = ic9d296e850b525cf(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), 0u32);
												let t344: u64 = t343 as u64;
												t341[j] = t344 as u32;
												t341[8 + j] = (t344 >> 32) as u32;
											}
											t339 = core::mem::transmute::<[u32; 16], R<2>>(t341);
										} else {
											let t345: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
											let t346: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
											let t347 = cat_w(lo(t345), lo(t346));
											let t348 = splat64(x0b as usize as u64) + t347;
											let t349 = cat_w(lo(t348), hi(t348));
											t339 = i0482d33391214f16(l, lid0, t338, t349, 0u32);
										}
										let t350 = i76916c19f6a6947e(l, lid0, t338, x22, t339);
										let t351 = ix_on(t338, t10);
										let t352 = ld_u32((t350.as_ptr() as *const u8) as *const u8, t351, 8);
										x23_0 = R([vbslq_u32(t338[0], t352[0], x23_0[0])]);
										let t353 = ix_on(t338, t10);
										let t354 = ld_u32((t350.as_ptr() as *const u8).wrapping_add(4) as *const u8, t353, 8);
										x23_4 = R([vbslq_u32(t338[0], t354[0], x23_4[0])]);
										let t355: R<1> = R([vsubq_u32(x23_4[0], x23_0[0])]);
										x16 = R([vbslq_u32(t338[0], t355[0], x16[0])]);
									}
								}
								x24 = 0u32;
								let t356: R<1>;
								let t357 = bits(&t226);
								if t357.count_ones() <= 2 {
									let mut t358 = [0u32; 8];
									let mut t359 = t357;
									while t359 != 0 {
										let j = t359.trailing_zeros() as usize;
										t359 &= t359 - 1;
										let t360: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
										let t361 = id58af15ebada9a13(l, lid0, splat(u32::MAX), t360);
										t358[j] = t361;
									}
									t356 = core::mem::transmute::<[u32; 8], R<1>>(t358);
								} else {
									t356 = i1d154bedb7f4de09(l, lid0, t226, t9.as_ptr() as *const u8, 0u32);
								}
								x25 = t356;
								let mut t362 = t226;
								loop {
									let t363 = splat(x24);
									let t364: R<1> = R([vcltq_u32(t363[0], x25[0])]);
									let t365: R<1> = R([vceqq_u32(x16[0], t4[0])]);
									let t366: R<1> = R([vandq_u32(t364[0], t365[0])]);
									t362 = R([vandq_u32(t362[0], t366[0])]);
									if !any(&t362) { break; }
									let mut t367 = Z1;
									let t368: R<2>;
									let t369 = bits(&t362);
									if t369.count_ones() <= 2 {
										let mut t370 = [0u32; 16];
										let mut t371 = t369;
										while t371 != 0 {
											let j = t371.trailing_zeros() as usize;
											t371 &= t371 - 1;
											let t372: *const u8 = ((t9.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
											let t373 = i2c591d154bbbacce(l, lid0, splat(u32::MAX), t372, x24);
											let t374: u64 = t373 as usize as u64;
											t370[j] = t374 as u32;
											t370[8 + j] = (t374 >> 32) as u32;
										}
										t368 = core::mem::transmute::<[u32; 16], R<2>>(t370);
									} else {
										t368 = i8c672693af5a6bcf(l, lid0, t362, t9.as_ptr() as *const u8, 0u32, x24);
									}
									x26 = t368;
									let t375 = addrs_w(x26, t362);
									let t376 = x26 + splat64(4u64);
									let t377: [usize; 8] = core::array::from_fn(|j| t375[j].wrapping_add(4u64 as u64 as usize));
									let t378 = ldj_u32(|j| (t377[j] as *const u8) as *const u8);
									let t379: R<1> = R([vceqq_u32(t378[0], t0[0])]);
									let t380 = x26 + splat64(0u64);
									let t381: [usize; 8] = core::array::from_fn(|j| t375[j].wrapping_add(0u64 as u64 as usize));
									let t382 = ldj_u32(|j| (t381[j] as *const u8) as *const u8);
									let t383 = ix_on(t362, t1);
									let t384 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t383, 200);
									let t385: R<1> = R([vceqq_u32(t382[0], t384[0])]);
									x27 = R([vandq_u32(t379[0], t385[0])]);
									x28 = 0u32;
									let mut t386 = t362;
									loop {
										let t387 = ix_on(t386, t1);
										let t388 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t387, 200);
										let t389 = splat(x28);
										let t390: R<1> = R([vcltq_u32(t389[0], t388[0])]);
										let t391: R<1> = R([vandq_u32(t390[0], x27[0])]);
										t386 = R([vandq_u32(t386[0], t391[0])]);
										if !any(&t386) { break; }
										let t392: R<1>;
										let t393 = bits(&t386);
										if t393.count_ones() <= 2 {
											let t394 = core::mem::transmute::<R<2>, [u32; 16]>(x26);
											let mut t395 = [0u32; 8];
											let mut t396 = t393;
											while t396 != 0 {
												let j = t396.trailing_zeros() as usize;
												t396 &= t396 - 1;
												let t397 = i812924939c0dbe85(l, lid0, splat(u32::MAX), ((t394[8 + j] as u64) << 32 | t394[j] as u64) as usize as *const u8, x28);
												t395[j] = t397;
											}
											t392 = core::mem::transmute::<[u32; 8], R<1>>(t395);
										} else {
											let t398 = splat(x28);
											t392 = i71630803d8011a34(l, lid0, t386, x26, t398);
										}
										let t399: R<1>;
										let t400 = bits(&t386);
										if t400.count_ones() <= 2 {
											let mut t401 = [0u32; 8];
											let mut t402 = t400;
											while t402 != 0 {
												let j = t402.trailing_zeros() as usize;
												t402 &= t402 - 1;
												let t403 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x28);
												t401[j] = t403;
											}
											t399 = core::mem::transmute::<[u32; 8], R<1>>(t401);
										} else {
											let t404: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
											let t405: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
											let t406 = cat_w(lo(t404), lo(t405));
											let t407 = splat64(x0b as usize as u64) + t406;
											let t408 = cat_w(lo(t407), hi(t407));
											let t409 = splat(x28);
											t399 = i046cb95311d890c8(l, lid0, t386, t408, t409);
										}
										let t410: R<1> = R([vceqq_u32(t392[0], t399[0])]);
										x27 = R([vbslq_u32(t386[0], t410[0], x27[0])]);
										let t411: R<1> = R([vandq_u32(t386[0], live[0])]);
										let t412 = x28;
										x28 = x28.wrapping_add(1u32);
									}
									let t413: R<1> = R([vmvnq_u32(x27[0])]);
									let t414: R<1> = R([vandq_u32(t362[0], t413[0])]);
									if any(&t414) {
										t367 = R([vorrq_u32(t367[0], t414[0])]);
									}
									let t415: R<1> = R([vbicq_u32(vandq_u32(t362[0], live[0]), t367[0])]);
									if any(&t415) {
										x29 = splat64(2611923443488327891u64);
										x30 = 0u32;
										let mut t416 = t415;
										loop {
											let t417 = ix_on(t416, t1);
											let t418 = ld_u32(x0b.wrapping_add(132u64 as usize) as *const u8, t417, 200);
											let t419 = splat(x30);
											let t420: R<1> = R([vcltq_u32(t419[0], t418[0])]);
											t416 = R([vandq_u32(t416[0], t420[0])]);
											if !any(&t416) { break; }
											let t421 = ix_on(t416, t10);
											let t422 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t421, 80);
											let t423: R<2>;
											let t424 = bits(&t416);
											if t424.count_ones() <= 2 {
												let mut t425 = [0u32; 16];
												let mut t426 = t424;
												while t426 != 0 {
													let j = t426.trailing_zeros() as usize;
													t426 &= t426 - 1;
													let t427 = ic9d296e850b525cf(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(200)), x30);
													let t428: u64 = t427 as u64;
													t425[j] = t428 as u32;
													t425[8 + j] = (t428 >> 32) as u32;
												}
												t423 = core::mem::transmute::<[u32; 16], R<2>>(t425);
											} else {
												let t429: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(200))]);
												let t430: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(200))]);
												let t431 = cat_w(lo(t429), lo(t430));
												let t432 = splat64(x0b as usize as u64) + t431;
												let t433 = cat_w(lo(t432), hi(t432));
												t423 = i0482d33391214f16(l, lid0, t416, t433, x30);
											}
											let t434: R<2>;
											let t435 = bits(&t416);
											if t435.count_ones() <= 2 {
												let t436 = core::mem::transmute::<R<2>, [u32; 16]>(t422);
												let t437 = core::mem::transmute::<R<2>, [u32; 16]>(x29);
												let t438 = core::mem::transmute::<R<2>, [u32; 16]>(t423);
												let mut t439 = [0u32; 16];
												let mut t440 = t435;
												while t440 != 0 {
													let j = t440.trailing_zeros() as usize;
													t440 &= t440 - 1;
													let t441 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), ((t436[8 + j] as u64) << 32 | t436[j] as u64) as usize as *const u8, 0u32, (t437[8 + j] as u64) << 32 | t437[j] as u64, (t438[8 + j] as u64) << 32 | t438[j] as u64);
													let t442: u64 = t441;
													t439[j] = t442 as u32;
													t439[8 + j] = (t442 >> 32) as u32;
												}
												t434 = core::mem::transmute::<[u32; 16], R<2>>(t439);
											} else {
												t434 = i9746db4fcee249a6(l, lid0, t416, t422, 0u32, x29, t423);
											}
											x29 = R(core::array::from_fn(|r| vbslq_u32(t416[0], t434[r], x29[r])));
											let t443: R<1> = R([vandq_u32(t416[0], live[0])]);
											let t444 = x30;
											x30 = x30.wrapping_add(1u32);
										}
										let t445 = ix_on(t415, t10);
										let t446 = ld_u64((t9.as_ptr() as *const u8) as *const u8, t445, 80);
										let t447: R<2>;
										let t448 = bits(&t415);
										if t448.count_ones() <= 2 {
											let t449 = core::mem::transmute::<R<2>, [u32; 16]>(t446);
											let t450 = core::mem::transmute::<R<2>, [u32; 16]>(x29);
											let mut t451 = [0u32; 16];
											let mut t452 = t448;
											while t452 != 0 {
												let j = t452.trailing_zeros() as usize;
												t452 &= t452 - 1;
												let t453 = i3d892b08e7df27b8(l, lid0, splat(u32::MAX), ((t449[8 + j] as u64) << 32 | t449[j] as u64) as usize as *const u8, 0u32, x24, (t450[8 + j] as u64) << 32 | t450[j] as u64);
												let t454: u64 = t453;
												t451[j] = t454 as u32;
												t451[8 + j] = (t454 >> 32) as u32;
											}
											t447 = core::mem::transmute::<[u32; 16], R<2>>(t451);
										} else {
											t447 = ic27d7adb93d375ca(l, lid0, t415, t446, 0u32, x24, x29);
										}
										let t455: R<1> = R([t447[0]]);
										x16 = R([vbslq_u32(t415[0], t455[0], x16[0])]);
									}
									let t456: R<1> = R([vandq_u32(t362[0], live[0])]);
									let t457 = x24;
									x24 = x24.wrapping_add(1u32);
								}
								let t458: R<1> = R([vceqq_u32(x16[0], t4[0])]);
								let mut t459 = Z1;
								let t460: R<1> = R([vandq_u32(t226[0], t458[0])]);
								let t461: R<1> = R([vbicq_u32(t226[0], t458[0])]);
								{
									t459 = R([vbslq_u32(t460[0], x5[0], t459[0])]);
								}
								{
									t459 = R([vbslq_u32(t461[0], x16[0], t459[0])]);
								}
								let t462: R<1> = R([vaddq_u32(x1[0], t459[0])]);
								x1 = R([vbslq_u32(t226[0], t462[0], x1[0])]);
							}
						}
					}
				}
			}
		}
		let t463: R<1> = R([vandq_u32(t3[0], live[0])]);
	}
	res = x1;
	return res;
}

/// `delta_unfold`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i494f05c6933cbcdb(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	{
		let t2 = x0 + splat64(2u64.wrapping_mul(4u64));
		let t3 = splat(x1);
		let t4 = i6f740536c8e71488(l, lid0, t1, t2, t3);
	}
}

/// `choice_bytes`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i49a101448e8aa1ce(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u64 {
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

/// `chains_count_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i49b9bc60d0ff60ed(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = i66cbcdea38c251b5(l, lid0, live, arg0, x2);
	return res;
}

/// `one_level`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i49c5cfd927dceb57(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: u32) -> R<1> {
	let mut x9: u32 = 0;
	let [mut x3, mut x4, mut x5, mut x6, mut x8, mut x10, mut x12, mut x13] = [Z1; 8];
	let [mut x7, mut x11] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i19ec44f86206fddd(l, lid0, live, x0b, x0i);
	let t1 = splat(1u32);
	x3 = R([vsubq_u32(t0[0], t1[0])]);
	let t2 = iota(x1i);
	let t3 = ix_on(live, t2);
	let t4 = ld_u64(x1b as *const u8, t3, 64);
	let t5 = ix_on(live, t2);
	let t6 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t5, 64);
	let t7: R<1> = R([vmlaq_u32(vdupq_n_u32(x2.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
	let t8: R<1> = R([vaddq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([t8[0]]);
	let t10 = t4 + cat_w(t9, Z1);
	x4 = lda_u32(t10, live);
	let t11 = iota(x2);
	x5 = t11;
	x6 = iota(x2.wrapping_add(1u32));
	let t12 = iota(x0i);
	let t13 = ix_on(live, t12);
	let t14 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t13, 40);
	x7 = i996b45b1f757e0a0(l, lid0, live, t14, x3);
	let mut t15 = live;
	loop {
		let t16 = Z1;
		let t17: R<1> = R([vcgtq_u32(x5[0], t16[0])]);
		let t18: R<1> = R([vandq_u32(t15[0], t17[0])]);
		let mut t19: R<1> = t17;
		if any(&t18) {
			let t20 = ix_on(t18, t2);
			let t21 = ld_u64(x1b as *const u8, t20, 64);
			let t22 = ix_on(t18, t2);
			let t23 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t22, 64);
			let t24: R<1> = R([vsubq_u32(x5[0], t1[0])]);
			let t25 = splat(4u32);
			let t26: R<1> = R([vmulq_u32(t25[0], t24[0])]);
			let t27: R<1> = R([vaddq_u32(t23[0], t26[0])]);
			let t28: R<1> = R([t27[0]]);
			let t29 = t21 + cat_w(t28, Z1);
			let t30 = lda_u32(t29, t18);
			let t31 = i7912ee2bba313bd8(l, lid0, t18, x0b, x0i, x7, x3, t30, x4);
			t19 = R([vbslq_u32(t18[0], t31[0], t19[0])]);
		}
		t15 = R([vandq_u32(t15[0], t19[0])]);
		if !any(&t15) { break; }
		let t32 = x5;
		x5 = R([vaddq_u32(x5[0], t15[0])]);
	}
	let mut t33 = live;
	loop {
		let t34: R<1>;
		let t35 = bits(&t33);
		if t35.count_ones() <= 2 {
			let mut t36 = [0u32; 8];
			let mut t37 = t35;
			while t37 != 0 {
				let j = t37.trailing_zeros() as usize;
				t37 &= t37 - 1;
				let t38 = i31094903b6b44f74(l, lid0, splat(u32::MAX), (x1b as *const u8).wrapping_add((x1i.wrapping_add(j as u32) as usize).wrapping_mul(64)));
				t36[j] = t38;
			}
			t34 = core::mem::transmute::<[u32; 8], R<1>>(t36);
		} else {
			t34 = iafa774092d0910a3(l, lid0, t33, x1b, x1i);
		}
		let t39: R<1> = R([vcltq_u32(x6[0], t34[0])]);
		let t40: R<1> = R([vandq_u32(t33[0], t39[0])]);
		let mut t41: R<1> = t39;
		if any(&t40) {
			let t42 = ix_on(t40, t2);
			let t43 = ld_u64(x1b as *const u8, t42, 64);
			let t44 = ix_on(t40, t2);
			let t45 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t44, 64);
			let t46 = splat(4u32);
			let t47: R<1> = R([vmulq_u32(t46[0], x6[0])]);
			let t48: R<1> = R([vaddq_u32(t45[0], t47[0])]);
			let t49: R<1> = R([t48[0]]);
			let t50 = t43 + cat_w(t49, Z1);
			let t51 = lda_u32(t50, t40);
			let t52 = i7912ee2bba313bd8(l, lid0, t40, x0b, x0i, x7, x3, t51, x4);
			t41 = R([vbslq_u32(t40[0], t52[0], t41[0])]);
		}
		t33 = R([vandq_u32(t33[0], t41[0])]);
		if !any(&t33) { break; }
		let t53 = x6;
		x6 = R([vsubq_u32(x6[0], t33[0])]);
	}
	x8 = x5;
	let mut t54 = live;
	loop {
		let t55: R<1> = R([vcltq_u32(x8[0], x6[0])]);
		t54 = R([vandq_u32(t54[0], t55[0])]);
		if !any(&t54) { break; }
		let t56: R<1> = R([vcneq_u32(x8[0], t11[0])]);
		let t57 = ix_on(t54, t2);
		let t58 = ld_u64(x1b as *const u8, t57, 64);
		let t59 = ix_on(t54, t2);
		let t60 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t59, 64);
		let t61 = splat(4u32);
		let t62: R<1> = R([vmulq_u32(t61[0], x8[0])]);
		let t63: R<1> = R([vaddq_u32(t60[0], t62[0])]);
		let t64: R<1> = R([t63[0]]);
		let t65 = t58 + cat_w(t64, Z1);
		let t66 = lda_u32(t65, t54);
		let t67: R<1> = R([vceqq_u32(t66[0], t1[0])]);
		let t68: R<1> = R([vandq_u32(t56[0], t67[0])]);
		let t69: R<1> = R([vandq_u32(t54[0], t68[0])]);
		{
			let t70 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t69[0], t70[0], res[0])]);
			live = R([vbicq_u32(live[0], t69[0])]);
		}
		let t71: R<1> = R([vandq_u32(t54[0], live[0])]);
		let t72: R<1> = R([vaddq_u32(x8[0], t1[0])]);
		let t73 = x8;
		x8 = t72;
		t54 = R([vandq_u32(t54[0], live[0])]);
	}
	if any(&live) {
		let t74 = ix_on(live, t12);
		let t75 = ld_u64(x0b as *const u8, t74, 40);
		let t76 = ix_on(live, t12);
		let t77 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t76, 40);
		let t78 = ix_on(live, t12);
		let t79 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t78, 40);
		let t80 = i170282aff6eec04c(l, lid0, live, t75, t77, t79, x4, x7, x3);
		x10 = ie4bf016da11178c8(l, lid0, live, t80.as_ptr() as *const u8, 0u32);
		let mut t81 = live;
		loop {
			let t82 = splat(4294967295u32);
			let t83: R<1> = R([vcneq_u32(x10[0], t82[0])]);
			t81 = R([vandq_u32(t81[0], t83[0])]);
			if !any(&t81) { break; }
			let t84 = ix_on(t81, t12);
			let t85 = ld_u64(x0b as *const u8, t84, 40);
			let t86 = ix_on(t81, t12);
			let t87 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t86, 40);
			x11 = ie66e47c31f67939d(l, lid0, t81, t85, t87, x10, x3);
			x12 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			x13 = x5;
			let mut t88 = t81;
			loop {
				let t89: R<1> = R([vcltq_u32(x13[0], x6[0])]);
				let t90: R<1> = R([vmvnq_u32(x12[0])]);
				let t91: R<1> = R([vandq_u32(t89[0], t90[0])]);
				t88 = R([vandq_u32(t88[0], t91[0])]);
				if !any(&t88) { break; }
				let t92 = ix_on(t88, t2);
				let t93 = ld_u64(x1b as *const u8, t92, 64);
				let t94 = ix_on(t88, t2);
				let t95 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t94, 64);
				let t96 = splat(4u32);
				let t97: R<1> = R([vmulq_u32(t96[0], x13[0])]);
				let t98: R<1> = R([vaddq_u32(t95[0], t97[0])]);
				let t99: R<1> = R([t98[0]]);
				let t100 = t93 + cat_w(t99, Z1);
				let t101 = lda_u32(t100, t88);
				let t102: R<1> = R([vcneq_u32(t101[0], t1[0])]);
				let t103: R<1> = R([vandq_u32(t88[0], t102[0])]);
				let mut t104: R<1> = t102;
				if any(&t103) {
					let t105 = ix_on(t103, t2);
					let t106 = ld_u64(x1b as *const u8, t105, 64);
					let t107 = ix_on(t103, t2);
					let t108 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t107, 64);
					let t109: R<1> = R([vmulq_u32(t96[0], x13[0])]);
					let t110: R<1> = R([vaddq_u32(t108[0], t109[0])]);
					let t111: R<1> = R([t110[0]]);
					let t112 = t106 + cat_w(t111, Z1);
					let t113 = lda_u32(t112, t103);
					let t114 = i218fe4c6db533ea3(l, lid0, t103, x0b, x0i, t113, x3);
					let t115 = eq64(t114, x11);
					t104 = R([vbslq_u32(t103[0], t115[0], t104[0])]);
				}
				x12 = R([vbslq_u32(t88[0], t104[0], x12[0])]);
				let t116: R<1> = R([vandq_u32(t88[0], live[0])]);
				let t117 = x13;
				x13 = R([vsubq_u32(x13[0], t116[0])]);
			}
			let t118: R<1> = R([vmvnq_u32(x12[0])]);
			let t119: R<1> = R([vandq_u32(t81[0], t118[0])]);
			{
				let t120 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t119[0], t120[0], res[0])]);
				live = R([vbicq_u32(live[0], t119[0])]);
			}
			let t121: R<1> = R([vandq_u32(t81[0], live[0])]);
			x10 = ie4bf016da11178c8(l, lid0, t121, t80.as_ptr() as *const u8, 0u32);
			t81 = R([vandq_u32(t81[0], live[0])]);
		}
		if any(&live) {
			let t122 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t122[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `wave_join_write_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i49d6fbe3f59a0b70(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i2c55cc5cea730e3f(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i2c55cc5cea730e3f(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `clif_bloom_mask`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a2018214846db0e(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<2>) -> R<2> {
	let mut x5: u64 = 0;
	let mut x8: u64 = 0;
	let mut x13: u64 = 0;
	let mut x18: u64 = 0;
	let mut x23: u64 = 0;
	let mut x28: u64 = 0;
	let [mut x3, mut x6, mut x7, mut x11, mut x12, mut x16, mut x17, mut x21, mut x22, mut x26, mut x27] = [Z1; 11];
	let [mut x4, mut x9, mut x10, mut x14, mut x15, mut x19, mut x20, mut x24, mut x25, mut x29, mut x30] = [Z2; 11];
	let mut live = k;
	let mut res = Z2;
	x3 = Z1;
	x4 = splat64(0u64);
	x3 = x1;
	x4 = x2;
	x5 = 0u64;
	let t0 = shr64(x4, 0u64 as u32);
	x6 = R([t0[0]]);
	let t1 = splat(63u32);
	x7 = R([vandq_u32(x6[0], t1[0])]);
	x8 = 1u64;
	let t2: R<1> = R([vandq_u32(x7[0], t1[0])]);
	let t3: R<1> = R([t2[0]]);
	x9 = shlv64(splat64(x8), t3);
	x10 = splat64(x5) | x9;
	let t4 = shr64(x4, 6u64 as u32);
	x11 = R([t4[0]]);
	x12 = R([vandq_u32(x11[0], t1[0])]);
	x13 = 1u64;
	let t5: R<1> = R([vandq_u32(x12[0], t1[0])]);
	let t6: R<1> = R([t5[0]]);
	x14 = shlv64(splat64(x13), t6);
	x15 = x10 | x14;
	let t7 = shr64(x4, 12u64 as u32);
	x16 = R([t7[0]]);
	x17 = R([vandq_u32(x16[0], t1[0])]);
	x18 = 1u64;
	let t8: R<1> = R([vandq_u32(x17[0], t1[0])]);
	let t9: R<1> = R([t8[0]]);
	x19 = shlv64(splat64(x18), t9);
	x20 = x15 | x19;
	let t10 = shr64(x4, 18u64 as u32);
	x21 = R([t10[0]]);
	x22 = R([vandq_u32(x21[0], t1[0])]);
	x23 = 1u64;
	let t11: R<1> = R([vandq_u32(x22[0], t1[0])]);
	let t12: R<1> = R([t11[0]]);
	x24 = shlv64(splat64(x23), t12);
	x25 = x20 | x24;
	let t13 = shr64(x4, 24u64 as u32);
	x26 = R([t13[0]]);
	x27 = R([vandq_u32(x26[0], t1[0])]);
	x28 = 1u64;
	let t14: R<1> = R([vandq_u32(x27[0], t1[0])]);
	let t15: R<1> = R([t14[0]]);
	x29 = shlv64(splat64(x28), t15);
	x30 = x25 | x29;
	res = x30;
	return res;
}

/// `rr_text`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a277d8b419d237e(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 25], x1: R<1>) -> [[u8; 24]; 8] {
	let mut x2_16: bool = false;
	let mut x2_17: u8 = 0;
	let mut x2_18: u16 = 0;
	let mut x2_20: u32 = 0;
	let [mut x2_8, mut x2_12] = [Z1; 2];
	let mut x2_0 = Z2;
	let mut live = k;
	let mut res: [[u8; 24]; 8] = [[0u8; 24]; 8];
	if !any(&live) { return res; }
	x2_0 = splat64((0usize as *const u8) as usize as u64);
	let t0 = addrs_w(x2_0, live);
	let t1 = Z1;
	x2_8 = t1;
	x2_12 = t1;
	x2_16 = false;
	x2_17 = 0u8;
	x2_18 = 0u16;
	x2_20 = 0u32;
	x2_0 = (*x0)[0];
	let t2 = addrs_w(x2_0, live);
	let t3 = (*x0)[1];
	x2_8 = i5718bfe1b5c8a0ec(l, lid0, live, t3, &mut (*((*x0)[4..].as_mut_ptr() as *mut [R<2>; 21])), x1);
	let t4 = (*x0)[1];
	x2_12 = if567056383183118(l, lid0, live, t4, &mut (*((*x0)[4..].as_mut_ptr() as *mut [R<2>; 21])), x1);
	x2_16 = 0i32 != 0;
	let mut t5 = [[0u8; 24]; 8];
	let t6 = core::mem::transmute::<R<2>, [u32; 16]>(x2_0);
	let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x2_8);
	let t8 = core::mem::transmute::<R<1>, [u32; 8]>(x2_12);
	for j in 0..8 { (t5[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t6[8 + j] as u64) << 32 | t6[j] as u64) as usize as *const u8); (t5[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t7[j]); (t5[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t8[j]); (t5[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x2_16); (t5[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x2_17); (t5[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x2_18); (t5[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); }
	for j in 0..8 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24)) as *const [u8; 24]).read_unaligned(); } }
	return res;
}

/// `wave_semi_scan_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a55b97627a9cbaa(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `ukl_stc_u64`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a6f4be587adc416(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u64, x2: u64) {
	let mut live = k;
	if !any(&live) { return; }
	let mut t0: bool = 1i32 != 0;
	if t0 {
		t0 = (((x0 as usize as u64).wrapping_add(x1) & 7u64) as u32) == 0u32;
	}
	if t0 {
		(x0.wrapping_add(x1 as usize) as *mut u64).write_unaligned(x2);
	} else {
		i61a0e71d612ff442(l, lid0, live, x0, x1, x2, 64u32);
	}
}

/// `wave_semi_write_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4a95e9a6969dccb9(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = i6c8e98bfafafbb28(l, lid0, live, t0);
	return res;
}

/// `intern_scan_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b45caf064e54282(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ibd03912201acf7ca(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ibd03912201acf7ca(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `shape_ix_key`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b513513f7fb3c00(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32, x2: R<2>) -> R<1> {
	let mut x3: u32 = 0;
	let mut x5: u32 = 0;
	let mut x4 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = 64u32.wrapping_add(x1.wrapping_mul(16u32));
	let t0 = x0 + splat64(x3.wrapping_add(4u32) as u64);
	x4 = lda_u32(t0, live);
	x5 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = splat(x5);
		let t3: R<1> = R([vcltq_u32(t2[0], x4[0])]);
		t1 = R([vandq_u32(t1[0], t3[0])]);
		if !any(&t1) { break; }
		let t4 = x0 + splat64(x3.wrapping_add(8u32).wrapping_add(x5) as u64);
		let t5 = lda_u8(t4, t1);
		let t6 = x2 + splat64((x5 as u64).wrapping_mul(4u64));
		sta_u32(t6, t1, t5);
		let t7: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t8 = x5;
		x5 = x5.wrapping_add(1u32);
	}
	res = x4;
	return res;
}

/// `tot_a`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b515f2edafd1adb(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(40u64 as usize) as *const u8, t1, 184);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(96u64 as usize) as *const u8, t3, 184);
	let t5: R<1> = R([vmulq_u32(x1[0], t4[0])]);
	let t6: R<1> = R([vaddq_u32(t5[0], x2[0])]);
	let t7 = splat(6u32);
	let t8: R<1> = R([vmulq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([vaddq_u32(t8[0], x3[0])]);
	let t10 = splat(128u32);
	let t11: R<1> = R([vmulq_u32(t9[0], t10[0])]);
	res = R([vaddq_u32(t2[0], t11[0])]);
	return res;
}

/// `wv_find`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b63a2c60bb061b1(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: R<1>, x9: R<1>, x10: R<1>, x11: u32, x12: u32) -> R<1> {
	let mut x13: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x14, mut x16] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x13 = (x7.wrapping_add(320usize) as *const u32).read_unaligned().wrapping_sub(1u32);
	let t0 = i4f7c9cb5bbb745c0(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x8, x9, x10);
	let t1 = splat(x13);
	x14 = R([vandq_u32(t0[0], t1[0])]);
	x15 = 0u32;
	let mut t2 = live;
	loop {
		let t3 = splat(if x15 <= x13 { u32::MAX } else { 0 });
		t2 = R([vandq_u32(t2[0], t3[0])]);
		if !any(&t2) { break; }
		let t4 = splat(4u32);
		let t5: R<1> = R([vmulq_u32(t4[0], x14[0])]);
		let t6 = Z1;
		let t7: R<1> = R([vaddq_u32(t5[0], t6[0])]);
		let t8: R<1> = R([vmulq_u32(t4[0], t7[0])]);
		let t9 = splat(384u32);
		let t10: R<1> = R([vaddq_u32(t9[0], t8[0])]);
		let t11 = ix_on(t2, t10);
		x16 = ld_u32(x7 as *const u8, t11, 1);
		let t12: R<1> = R([vceqq_u32(x16[0], t6[0])]);
		let t13: R<1> = R([vandq_u32(t2[0], t12[0])]);
		{
			let t14 = splat(4294967295u32);
			res = R([vbslq_u32(t13[0], t14[0], res[0])]);
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		let t15: R<1> = R([vandq_u32(t2[0], live[0])]);
		if any(&t15) {
			let t16 = splat(1u32);
			let t17: R<1> = R([vsubq_u32(x16[0], t16[0])]);
			let t18 = id95314cc67d81503(l, lid0, t15, arg0, x1, x2, x3, x4, x5, x6, x8, x9, x10, t17, x11, x12);
			let t19: R<1> = R([vandq_u32(t15[0], t18[0])]);
			{
				res = R([vbslq_u32(t19[0], x14[0], res[0])]);
				live = R([vbicq_u32(live[0], t19[0])]);
			}
			let t20: R<1> = R([vandq_u32(t15[0], live[0])]);
			if any(&t20) {
				let t21: R<1> = R([vaddq_u32(x14[0], t16[0])]);
				let t22 = splat(x13);
				x14 = R([vandq_u32(t21[0], t22[0])]);
			}
		}
		let t23: R<1> = R([vandq_u32(t2[0], live[0])]);
		let t24 = x15;
		x15 = x15.wrapping_add(1u32);
		t2 = R([vandq_u32(t2[0], live[0])]);
	}
	if any(&live) {
		let t25 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t25[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `is_delta`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b7806d9e7fd4f05(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(328u64);
	let t1 = lda_u32(t0, live);
	let t2 = splat(810440018u32);
	res = R([vceqq_u32(t1[0], t2[0])]);
	return res;
}

/// `merge_digests_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4b8f72cd215aa8a5(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15: u32 = 0;
	let mut x16: u32 = 0;
	let mut x17: *const u8 = core::ptr::null();
	let mut x18: u32 = 0;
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
		let t1 = Z1;
		let t2: R<1> = R([vceqq_u32(t0[0], t1[0])]);
		let t3: R<1> = R([vandq_u32(live[0], t2[0])]);
		{
			let mut t4 = splat(if x13 >= (arg4.wrapping_add((0u32.wrapping_add(a2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() { u32::MAX } else { 0 });
			if !(((x13) >= ((arg4.wrapping_add(((((0u32).wrapping_add(a2)) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()))) {
				let t5: R<1>;
				let t6 = bits(&t3);
				let mut t7 = [0u32; 8];
				let mut t8 = t6;
				while t8 != 0 {
					let j = t8.trailing_zeros() as usize;
					t8 &= t8 - 1;
					let t9 = i43961c6d73e6846f(l, lid0, splat(u32::MAX), arg5);
					t7[j] = if t9 { u32::MAX } else { 0 };
				}
				t5 = core::mem::transmute::<[u32; 8], R<1>>(t7);
				t4 = t5;
			}
			let mut t10 = Z1;
			let t11: R<1> = R([vandq_u32(t3[0], t4[0])]);
			let t12: R<1> = R([vbicq_u32(t3[0], t4[0])]);
			{
				let t13 = splat(1u32);
				t10 = R([vbslq_u32(t11[0], t13[0], t10[0])]);
			}
			{
				t10 = R([vbslq_u32(t12[0], t1[0], t10[0])]);
			}
			let t14 = bits(&t3);
			if t14 != 0 {
			    let j = 31 - t14.leading_zeros() as usize;
			    (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t10)[j]);
			}
		}
	}
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	x14 = (arg8.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned() != 0u32;
	i20df2760bcb5ce2d(l, lid0, splat(u32::MAX));
	if x14 {
		return;
	}
	let t15 = i2e8a740feb0b898f(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 0i32 != 0);
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = iota(0u32);
	let t18 = ld_u32((t15.as_ptr() as *const u8).wrapping_add(36u64 as usize) as *const u8, t17, 40);
	let t19 = ia88c326129157283(l, lid0, splat(u32::MAX), t16, t18);
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t20 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t21 = iea67eccbc5506dda(l, lid0, splat(u32::MAX), t19.as_ptr() as *const u8, 0u32);
	let t22 = ib593f34075ff0641(l, lid0, splat(u32::MAX), t20, t15.as_ptr() as *const u8, 0u32, t21);
	i67627301c816d0a1(l, lid0, t15.as_ptr() as *const u8, 0u32, t19.as_ptr() as *const u8, 0u32, t22.as_ptr() as *const u8, 0u32, x13, x9, x10, arg8_x7);
}

/// `delta_net_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4bde28e73024b731(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: *const u8, x2: R<1>) -> R<1> {
    let a0: u32 = (x1.wrapping_add(56usize) as *const u32).read_unaligned();
	let mut x4: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x6, mut x7, mut x8, mut x9] = [Z1; 4];
	let [mut x3, mut x5] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = splat64(2611923443488327891u64);
	x4 = 0u32;
	loop {
		if !(x4 < a0) { break; }
		let t0 = splat(x4);
		let t1 = i5ed71a725af5884e(l, lid0, live, x1, x2, t0);
		let t2 = splat64(0u64);
		x3 = i9746db4fcee249a6(l, lid0, live, t2, 0u32, x3, t1);
		let t3 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	let t4 = splat64(0u64);
	let t5 = splat64(24301u64);
	x3 = i9746db4fcee249a6(l, lid0, live, t4, 0u32, x3, t5);
	let t6 = iota(x0i);
	let t7 = ix_on(live, t6);
	let t8 = ld_u64(x0b as *const u8, t7, 80);
	x5 = i57147dbb4485bbdb(l, lid0, live, t8);
	let t9 = addrs_w(x5, live);
	let t10 = ix_on(live, t6);
	let t11 = ld_u64(x0b as *const u8, t10, 80);
	let t12 = t11 + splat64(632u64);
	x6 = lda_u32(t12, live);
	let t13: R<1> = R([x3[0]]);
	x7 = R([vandq_u32(t13[0], x6[0])]);
	let mut t14 = live;
	loop {
		let t15 = splat(if true { u32::MAX } else { 0 });
		t14 = R([vandq_u32(t14[0], t15[0])]);
		if !any(&t14) { break; }
		let t16: R<1> = R([vshlq_n_u32::<2>(x7[0])]);
		let t17: R<1> = R([vshrq_n_u32::<30>(x7[0])]);
		let t18 = cat_w(t16, t17);
		let t19 = x5 + t18;
		let t20: R<1>;
		let t21 = bits(&t14);
		if t21.count_ones() <= 2 {
			let t22 = core::mem::transmute::<R<2>, [u32; 16]>(t19);
			let mut t23 = [0u32; 8];
			let mut t24 = t21;
			while t24 != 0 {
				let j = t24.trailing_zeros() as usize;
				t24 &= t24 - 1;
				let t25 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t22[8 + j] as u64) << 32 | t22[j] as u64) as u64 as usize as *const u8);
				t23[j] = t25;
			}
			t20 = core::mem::transmute::<[u32; 8], R<1>>(t23);
		} else {
			t20 = i37864869d0862691(l, lid0, t14, t19);
		}
		x8 = t20;
		let t26 = Z1;
		let t27: R<1> = R([vceqq_u32(x8[0], t26[0])]);
		let t28: R<1> = R([vandq_u32(t14[0], t27[0])]);
		{
			let t29 = splat(0i32 as u32);
			res = R([vbslq_u32(t28[0], t29[0], res[0])]);
			live = R([vbicq_u32(live[0], t28[0])]);
		}
		let t30: R<1> = R([vandq_u32(t14[0], live[0])]);
		if any(&t30) {
			x9 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			x10 = 0u32;
			let mut t31 = t30;
			loop {
				let t32: R<1> = R([vandq_u32(vdupq_n_u32(if x10 < a0 { u32::MAX } else { 0 }), x9[0])]);
				t31 = R([vandq_u32(t31[0], t32[0])]);
				if !any(&t31) { break; }
				let t33 = ix_on(t31, t6);
				let t34 = ld_u64(x0b as *const u8, t33, 80);
				let t35 = splat(1u32);
				let t36: R<1> = R([vsubq_u32(x8[0], t35[0])]);
				let t37: R<2>;
				let t38 = bits(&t31);
				if t38.count_ones() <= 2 {
					let t39 = core::mem::transmute::<R<2>, [u32; 16]>(t34);
					let t40 = core::mem::transmute::<R<1>, [u32; 8]>(t36);
					let mut t41 = [0u32; 16];
					let mut t42 = t38;
					while t42 != 0 {
						let j = t42.trailing_zeros() as usize;
						t42 &= t42 - 1;
						let t43 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t39[8 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8, t40[j], x10);
						let t44: u64 = t43 as u64;
						t41[j] = t44 as u32;
						t41[8 + j] = (t44 >> 32) as u32;
					}
					t37 = core::mem::transmute::<[u32; 16], R<2>>(t41);
				} else {
					let t45 = splat(x10);
					t37 = ida10d64194e4ab8c(l, lid0, t31, t34, t36, t45);
				}
				let t46 = splat(x10);
				let t47 = i5ed71a725af5884e(l, lid0, t31, x1, x2, t46);
				let t48 = eq64(t37, t47);
				x9 = R([vbslq_u32(t31[0], t48[0], x9[0])]);
				let t49: R<1> = R([vandq_u32(t31[0], live[0])]);
				let t50 = x10;
				x10 = x10.wrapping_add(1u32);
			}
			let t51: R<1> = R([vandq_u32(t30[0], x9[0])]);
			if any(&t51) {
				let t52 = ix_on(t51, t6);
				let t53 = ld_u64(x0b as *const u8, t52, 80);
				let t54: R<1>;
				let t55 = bits(&t51);
				if t55.count_ones() <= 2 {
					let t56 = core::mem::transmute::<R<2>, [u32; 16]>(t53);
					let t57 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
					let mut t58 = [0u32; 8];
					let mut t59 = t55;
					while t59 != 0 {
						let j = t59.trailing_zeros() as usize;
						t59 &= t59 - 1;
						let t60 = i97e47de068cd17ae(l, lid0, splat(u32::MAX), ((t56[8 + j] as u64) << 32 | t56[j] as u64) as usize as *const u8, t57[j]);
						t58[j] = t60 as u32;
					}
					t54 = core::mem::transmute::<[u32; 8], R<1>>(t58);
				} else {
					t54 = icf1759c879d72208(l, lid0, t51, t53, x7);
				}
				res = R([vbslq_u32(t51[0], t54[0], res[0])]);
				live = R([vbicq_u32(live[0], t51[0])]);
			}
		}
		let t61: R<1> = R([vandq_u32(t14[0], live[0])]);
		let t62 = splat(1u32);
		let t63: R<1> = R([vaddq_u32(x7[0], t62[0])]);
		x7 = R([vandq_u32(t63[0], x6[0])]);
		t14 = R([vandq_u32(t14[0], live[0])]);
	}
	res
}

/// `clif_rows_width`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c0345905153113b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32) -> u32 {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = 0u32;
	x4 = 0u32;
	x3 = x1;
	x4 = x2;
	x5 = icfa297f5b042d1cb(l, lid0, live, x0, x3, x4);
	x6 = (x0.wrapping_add((x5 as u64) as usize) as *const u32).read_unaligned();
	res = x6;
	return res;
}

/// `merge_enckeys_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c63e6bc559bb054(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9_76: u32 = 0;
	let mut x9_92: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = if8f9aedd80c5c525(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(36usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t4 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
	let t5 = i8529fe52b165be2c(l, lid0, live, t3, t0.as_ptr(), t4);
	x9_76 = (t5.as_ptr().wrapping_add(76) as *const u32).read_unaligned();
	x9_92 = (t5.as_ptr().wrapping_add(92) as *const u32).read_unaligned();
	let t6 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t7: u32;
	if t6 {
		t7 = 0u32;
	} else {
		t7 = 2u32.wrapping_mul(x9_76).wrapping_mul(x9_92);
	}
	res = t7;
	return res;
}

/// `own_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c9e20c4cdd79149(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: *const u8) -> [[u8; 72]; 8] {
	let mut x2 = [[0u8; 72]; 8];
	let mut live = k;
	let mut res: [[u8; 72]; 8] = [[0u8; 72]; 8];
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	let t1 = iota(0u32);
	let t2 = words1(t1);
	stj_u64(live, t0, |j| ((x2.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 72));
	let t3 = i90a502af94061c4f(l, lid0, live, 560u32);
	let t4 = splat64(x1.wrapping_add((t3 as u64) as usize) as usize as u64);
	let t5 = words1(t1);
	stj_u64(live, t4, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t5[j] as usize * 72));
	let t6 = splat((x1.wrapping_add(336usize) as *const u64).read_unaligned() as u32);
	let t7 = words1(t1);
	stj_u32(live, t6, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t7[j] as usize * 72));
	let t8 = iota(x0i);
	let t9 = ix_on(live, t8);
	let t10 = ld_u32(x0b.wrapping_add(36u64 as usize) as *const u8, t9, 40);
	let t11 = ia88c326129157283(l, lid0, live, x1, t10);
	let t12 = ix_on(live, t1);
	let t13 = ld_u32((t11.as_ptr() as *const u8).wrapping_add(60u64 as usize) as *const u8, t12, 64);
	let t14 = words1(t1);
	stj_u32(live, t13, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(20u64 as usize) as *mut u8).add(t14[j] as usize * 72));
	let t15 = ix_on(live, t8);
	let t16 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t15, 40);
	let t17 = t16 + splat64(12u64);
	let t18 = lda_u32(t17, live);
	let t19 = Z1;
	let t20: R<1> = R([vcneq_u32(t18[0], t19[0])]);
	let t21: R<1> = R([vshrq_n_u32::<31>(t20[0])]);
	let t22 = words1(t1);
	stj_u8(live, t21, |j| ((x2.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t22[j] as usize * 72));
	let t23 = core::mem::transmute::<R<1>, [u32; 8]>(live);
	for j in 0..8 { if t23[j] != 0 { core::ptr::copy((x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(40)), ((x2.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(72)) as *mut u8, 40); } }
	for j in 0..8 { { res[j] = (((x2.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(72)) as *const [u8; 72]).read_unaligned(); } }
	return res;
}

/// `clif_f16_end_of`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ce7fc3f2b7fd128(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = iff269e26c8f9e34e(l, lid0, live, x0, x1, x2);
	res = iee3a3e14b9716773(l, lid0, live, x0, x1, x2, t0);
	return res;
}

/// `change_rows_change_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ce8aae76d67fdb1(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `clif_f16_start`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ce8cec11fe88405(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i4f52d341ecedc41c(l, lid0, live, x0, x1, x2);
	let t1 = x1 + splat64((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64));
	let t2 = lda_u32(t1, live);
	res = idac1e0f63776b4cc(l, lid0, live, t0, t2);
	return res;
}

/// `i128_max`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d053d48d59f3043(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32) -> [[u8; 16]; 8] {
	let mut live = k;
	let mut res: [[u8; 16]; 8] = [[0u8; 16]; 8];
	let t0 = i372f517e2ef7337d(l, lid0, live, x0b, x0i, x1b, x1i);
	let t1 = i927d5541c11323ba(l, lid0, live, t0, x1b, x1i, x0b, x0i);
	for j in 0..8 { { res[j] = (((t1.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(16)) as *const [u8; 16]).read_unaligned(); } }
	return res;
}

/// `rec_a`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d3fc0f9a8c091bd(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
    let a0: u32 = (x0.wrapping_add(36usize) as *const u32).read_unaligned();
    let a1: u32 = (x0.wrapping_add(88usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = a0.wrapping_add(x1.wrapping_mul(a1).wrapping_add(x2).wrapping_mul(6u32).wrapping_add(x3).wrapping_mul(64u32));
	return res;
}

/// `ch_loc_src`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d7abf1f3b9c786e(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = x0.wrapping_shr(8u32 as u32) & 255u32;
	return res;
}

/// `clif_rows_col`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d811ae6bb673851(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x10, mut x11, mut x12, mut x13] = [Z1; 11];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	x3 = t0;
	x4 = t0;
	x3 = x1;
	x4 = x2;
	let t1 = splat(24u32);
	let t2: R<1> = R([vaddq_u32(x3[0], t1[0])]);
	let t3: R<1> = R([t2[0]]);
	let t4 = x0 + cat_w(t3, Z1);
	x5 = lda_u32(t4, live);
	x6 = x5;
	x7 = R([vaddq_u32(x3[0], t1[0])]);
	let t5 = splat(18446744073709551608u64 as u32);
	x8 = R([vandq_u32(x7[0], t5[0])]);
	let t6 = splat(8u32);
	x9 = R([vmulq_u32(x6[0], t6[0])]);
	x10 = R([vaddq_u32(x8[0], x9[0])]);
	x11 = x4;
	let t7 = splat(776u32);
	x12 = R([vmulq_u32(x11[0], t7[0])]);
	x13 = R([vaddq_u32(x10[0], x12[0])]);
	res = x13;
	return res;
}

/// `wave_filter_write_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d8f865f7f255006(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = if352d85262c0d3d9(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = if352d85262c0d3d9(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wv_bound`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4daf0042a4389c59(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: u32, x9: R<1>, x10: u32) -> R<1> {
	let mut x13: u32 = 0;
	let [mut x11, mut x12] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat64(x1 as usize as u64);
	x11 = ie3f59bb709e17b41(l, lid0, live, t0, x9);
	let t1 = i432ee795c44c84ee(l, lid0, live, x11);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	if any(&t2) {
		let t3 = splat64(0u64);
		let t4 = Z1;
		let t5 = ide4d4120f10c06ed(l, lid0, t2, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, t3, t4);
		res = R([vbslq_u32(t2[0], t5[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t6: R<1>;
		let t7 = bits(&live);
		if t7.count_ones() <= 2 {
			let mut t8 = [0u32; 8];
			let mut t9 = t7;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 0u32);
				t8[j] = t10;
			}
			t6 = core::mem::transmute::<[u32; 8], R<1>>(t8);
		} else {
			let t11 = splat64(x7 as usize as u64);
			let t12 = iota(x8);
			let t13 = Z1;
			t6 = i5eb6b67aede8ef98(l, lid0, live, t11, t12, t13);
		}
		let t14 = ix_on(live, t6);
		let t15 = ld_u32(x7 as *const u8, t14, 1);
		let t16: R<1>;
		let t17 = bits(&live);
		if t17.count_ones() <= 2 {
			let t18 = core::mem::transmute::<R<1>, [u32; 8]>(t15);
			let mut t19 = [0u32; 8];
			let mut t20 = t17;
			while t20 != 0 {
				let j = t20.trailing_zeros() as usize;
				t20 &= t20 - 1;
				let t21 = i40d7fc972253f69e(l, lid0, splat(u32::MAX), x1, t18[j]);
				t19[j] = t21;
			}
			t16 = core::mem::transmute::<[u32; 8], R<1>>(t19);
		} else {
			t16 = ie87b9e27d1fb4d24(l, lid0, live, x1, t15);
		}
		let t22 = Z1;
		let t23: R<1> = R([vceqq_u32(t16[0], t22[0])]);
		let t24: R<1> = R([vandq_u32(live[0], t23[0])]);
		if any(&t24) {
			let t25 = splat(3u32);
			let t26: R<1> = R([vceqq_u32(x11[0], t25[0])]);
			let t27 = splat(4u32);
			let t28: R<1> = R([vceqq_u32(x11[0], t27[0])]);
			let t29: R<1> = R([vorrq_u32(t26[0], t28[0])]);
			let t30: R<1> = R([vandq_u32(t24[0], t29[0])]);
			{
				let t31 = splat(1u32);
				res = R([vbslq_u32(t30[0], t31[0], res[0])]);
				live = R([vbicq_u32(live[0], t30[0])]);
			}
			let t32: R<1> = R([vandq_u32(t24[0], live[0])]);
			if any(&t32) {
				let t33 = splat(1u32);
				let t34: R<1> = R([vcneq_u32(x11[0], t33[0])]);
				let t35 = splat(2u32);
				let t36: R<1> = R([vcneq_u32(x11[0], t35[0])]);
				let t37: R<1> = R([vandq_u32(t34[0], t36[0])]);
				let t38: R<1> = R([vandq_u32(t32[0], t37[0])]);
				if any(&t38) {
					let t39 = splat64(0u64);
					let t40 = ide4d4120f10c06ed(l, lid0, t38, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, t39, t22);
					res = R([vbslq_u32(t38[0], t40[0], res[0])]);
					live = R([vbicq_u32(live[0], t38[0])]);
				}
				let t41: R<1> = R([vandq_u32(t32[0], live[0])]);
				if any(&t41) {
					let t42: R<1>;
					let t43 = bits(&t41);
					if t43.count_ones() <= 2 {
						let mut t44 = [0u32; 8];
						let mut t45 = t43;
						while t45 != 0 {
							let j = t45.trailing_zeros() as usize;
							t45 &= t45 - 1;
							let t46 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), x7, x8.wrapping_add(j as u32), 1u32);
							t44[j] = t46;
						}
						t42 = core::mem::transmute::<[u32; 8], R<1>>(t44);
					} else {
						let t47 = splat64(x7 as usize as u64);
						let t48 = iota(x8);
						t42 = i5eb6b67aede8ef98(l, lid0, t41, t47, t48, t33);
					}
					let t49 = ix_on(t41, t42);
					x12 = ld_u32(x7 as *const u8, t49, 1);
					let t50 = ie25ddbdbebf5c963(l, lid0, t41, arg0, x2, x12, x3);
					let t51: R<2>;
					let t52 = bits(&t41);
					if t52.count_ones() <= 2 {
						let t53 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
						let mut t54 = [0u32; 16];
						let mut t55 = t52;
						while t55 != 0 {
							let j = t55.trailing_zeros() as usize;
							t55 &= t55 - 1;
							let t56 = ia972730bb9d6a055(l, lid0, splat(u32::MAX), x2, t53[j]);
							let t57: u64 = t56 as u64;
							t54[j] = t57 as u32;
							t54[8 + j] = (t57 >> 32) as u32;
						}
						t51 = core::mem::transmute::<[u32; 16], R<2>>(t54);
					} else {
						t51 = iad27f547e8f12d89(l, lid0, t41, x2, x12);
					}
					let t58: R<1>;
					let t59 = bits(&t41);
					if t59.count_ones() <= 2 {
						let t60 = core::mem::transmute::<R<2>, [u32; 16]>(t51);
						let t61 = core::mem::transmute::<R<1>, [u32; 8]>(x9);
						let mut t62 = [0u32; 8];
						let mut t63 = t59;
						while t63 != 0 {
							let j = t63.trailing_zeros() as usize;
							t63 &= t63 - 1;
							let t64: *const u8 = ((t50.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(168));
							let t65 = ie84c2984cf147376(l, lid0, x1, t64, ((t60[8 + j] as u64) << 32 | t60[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t61[j]);
							t62[j] = vgetq_lane_u32::<0>(t65[0]);
						}
						t58 = core::mem::transmute::<[u32; 8], R<1>>(t62);
					} else {
						let t66 = iota(0u32);
						let t67: R<1> = R([vmulq_u32(t66[0], vdupq_n_u32(168))]);
						let t68: R<1> = R([vmulhiq_u32(t66[0], vdupq_n_u32(168))]);
						let t69 = cat_w(lo(t67), lo(t68));
						let t70 = splat64((t50.as_ptr() as *const u8) as usize as u64) + t69;
						let t71 = cat_w(lo(t70), hi(t70));
						t58 = id67bac8229ae6200(l, lid0, t41, x1, t71, t51, x7, x8, x9);
					}
					res = R([vbslq_u32(t41[0], t58[0], res[0])]);
					live = R([vbicq_u32(live[0], t41[0])]);
				}
			}
		}
		if any(&live) {
			let t72 = splat(1u32);
			let t73: R<1> = R([vceqq_u32(x11[0], t72[0])]);
			let t74 = splat(2u32);
			let t75: R<1> = R([vceqq_u32(x11[0], t74[0])]);
			let t76: R<1> = R([vorrq_u32(t73[0], t75[0])]);
			let t77: R<1> = R([vandq_u32(live[0], t76[0])]);
			if any(&t77) {
				let t78 = iota(x8);
				let t79 = i66203369f83ff588(l, lid0, t77, arg0, x1, x4, x7, t78, x6);
				let t80 = ib9718e6af4cb60f0(l, lid0, t77, t79.as_ptr() as *const u8, 0u32, x9);
				res = R([vbslq_u32(t77[0], t80[0], res[0])]);
				live = R([vbicq_u32(live[0], t77[0])]);
			}
			if any(&live) {
				let t81 = splat(3u32);
				let t82: R<1> = R([vceqq_u32(x11[0], t81[0])]);
				let t83 = splat(4u32);
				let t84: R<1> = R([vceqq_u32(x11[0], t83[0])]);
				let t85: R<1> = R([vorrq_u32(t82[0], t84[0])]);
				let t86: R<1> = R([vandq_u32(live[0], t85[0])]);
				{
					res = R([vbslq_u32(t86[0], t72[0], res[0])]);
					live = R([vbicq_u32(live[0], t86[0])]);
				}
				if any(&live) {
					let t87 = splat64(0u64);
					let t88 = ide4d4120f10c06ed(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, t87, t22);
					res = R([vbslq_u32(live[0], t88[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `own_row`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4dd30a4097cfd1d6(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<1> {
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x3, mut x5, mut x6, mut x8, mut x9, mut x10, mut x15] = [Z1; 7];
	let [mut x4, mut x7, mut x11, mut x13] = [Z2; 4];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t1, 80);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t3, 80);
	let t5: R<1> = R([vceqq_u32(t2[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	{
		let t7 = splat(4294967295u32);
		res = R([vbslq_u32(t6[0], t7[0], res[0])]);
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t8 = ix_on(live, t0);
		let t9 = ld_u64(x1b as *const u8, t8, 80);
		let t10 = t9 + splat64(36u64);
		let t11 = lda_u32(t10, live);
		let t12 = Z1;
		let t13: R<1> = R([vceqq_u32(t11[0], t12[0])]);
		let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
		if any(&t14) {
			let t15 = ix_on(t14, t0);
			x3 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t15, 80);
			let mut t16 = t14;
			loop {
				let t17 = ix_on(t16, t0);
				let t18 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t17, 80);
				let t19: R<1> = R([vcltq_u32(x3[0], t18[0])]);
				t16 = R([vandq_u32(t16[0], t19[0])]);
				if !any(&t16) { break; }
				let t20 = i9f4a00b5f101dfef(l, lid0, t16, x0b, x0i, x1b, x1i, x3, x2);
				let t21: R<1> = R([vandq_u32(t16[0], t20[0])]);
				{
					res = R([vbslq_u32(t21[0], x3[0], res[0])]);
					live = R([vbicq_u32(live[0], t21[0])]);
				}
				let t22: R<1> = R([vandq_u32(t16[0], live[0])]);
				let t23 = splat(1u32);
				let t24: R<1> = R([vaddq_u32(x3[0], t23[0])]);
				let t25 = x3;
				x3 = t24;
				t16 = R([vandq_u32(t16[0], live[0])]);
			}
			let t26: R<1> = R([vandq_u32(t14[0], live[0])]);
			if any(&t26) {
				let t27 = splat(4294967295u32);
				res = R([vbslq_u32(t26[0], t27[0], res[0])]);
				live = R([vbicq_u32(live[0], t26[0])]);
			}
		}
		if any(&live) {
			let t28 = ix_on(live, t0);
			let t29 = ld_u64(x1b as *const u8, t28, 80);
			let t30 = ix_on(live, t0);
			let t31 = ld_u64(x1b as *const u8, t30, 80);
			let t32: R<1>;
			let t33 = bits(&live);
			if t33.count_ones() <= 2 {
				let t34 = core::mem::transmute::<R<2>, [u32; 16]>(t31);
				let mut t35 = [0u32; 8];
				let mut t36 = t33;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					let t37 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), ((t34[8 + j] as u64) << 32 | t34[j] as u64) as usize as *const u8, 112u32, 8u32);
					t35[j] = t37;
				}
				t32 = core::mem::transmute::<[u32; 8], R<1>>(t35);
			} else {
				let t38 = splat(112u32);
				t32 = i9b1c3f4b861184ea(l, lid0, live, t31, t38, 8u32);
			}
			let t39: R<1> = R([t32[0]]);
			x4 = t29 + cat_w(t39, Z1);
			let t40 = addrs_w(x4, live);
			let t41 = x4 + splat64(0u64);
			let t42: [usize; 8] = core::array::from_fn(|j| t40[j].wrapping_add(0u64 as u64 as usize));
			x5 = ldj_u32(|j| (t42[j] as *const u8) as *const u8);
			let t43 = x4 + splat64(4u64);
			let t44: [usize; 8] = core::array::from_fn(|j| t40[j].wrapping_add(4u64 as u64 as usize));
			let t45 = ldj_u32(|j| (t44[j] as *const u8) as *const u8);
			let t46: R<1> = R([vcneq_u32(t45[0], t12[0])]);
			let t47: R<1> = R([vandq_u32(live[0], t46[0])]);
			if any(&t47) {
				let t48 = x4 + splat64(8u64);
				let t49: [usize; 8] = core::array::from_fn(|j| t40[j].wrapping_add(8u64 as u64 as usize));
				x6 = ldj_u16(|j| (t49[j] as *const u8) as *const u8);
				x7 = i218fe4c6db533ea3(l, lid0, t47, x0b, x0i, x2, x6);
				let t50 = ix_on(t47, t0);
				x8 = ld_u32(x1b.wrapping_add(44u64 as usize) as *const u8, t50, 80);
				let t51 = ix_on(t47, t0);
				x9 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t51, 80);
				let mut t52 = t47;
				loop {
					let t53: R<1> = R([vcltq_u32(x8[0], x9[0])]);
					t52 = R([vandq_u32(t52[0], t53[0])]);
					if !any(&t52) { break; }
					let t54: R<1> = R([vaddq_u32(x8[0], x9[0])]);
					x10 = R([vshlq_u32(t54[0], vdupq_n_s32(-1))]);
					let t55 = ie6dfbb56dc12d7be(l, lid0, t52, x1b, x1i, x10, x6);
					let t56 = lt64s(t55, x7);
					let t57: R<1> = R([vandq_u32(t52[0], t56[0])]);
					{
						let t58 = splat(1u32);
						let t59: R<1> = R([vaddq_u32(x10[0], t58[0])]);
						x8 = R([vbslq_u32(t57[0], t59[0], x8[0])]);
					}
					let t60: R<1> = R([vbicq_u32(t52[0], t56[0])]);
					{
						x9 = R([vbslq_u32(t60[0], x10[0], x9[0])]);
					}
				}
				let mut t61 = t47;
				loop {
					let t62 = ix_on(t61, t0);
					let t63 = ld_u32(x1b.wrapping_add(48u64 as usize) as *const u8, t62, 80);
					let t64: R<1> = R([vcltq_u32(x8[0], t63[0])]);
					let t65: R<1> = R([vandq_u32(t61[0], t64[0])]);
					let mut t66: R<1> = t64;
					if any(&t65) {
						let t67 = ie6dfbb56dc12d7be(l, lid0, t65, x1b, x1i, x8, x6);
						let t68 = eq64(t67, x7);
						t66 = R([vbslq_u32(t65[0], t68[0], t66[0])]);
					}
					t61 = R([vandq_u32(t61[0], t66[0])]);
					if !any(&t61) { break; }
					let t69 = i9f4a00b5f101dfef(l, lid0, t61, x0b, x0i, x1b, x1i, x8, x2);
					let t70: R<1> = R([vandq_u32(t61[0], t69[0])]);
					{
						res = R([vbslq_u32(t70[0], x8[0], res[0])]);
						live = R([vbicq_u32(live[0], t70[0])]);
					}
					let t71: R<1> = R([vandq_u32(t61[0], live[0])]);
					let t72 = splat(1u32);
					let t73: R<1> = R([vaddq_u32(x8[0], t72[0])]);
					let t74 = x8;
					x8 = t73;
					t61 = R([vandq_u32(t61[0], live[0])]);
				}
				let t75: R<1> = R([vandq_u32(t47[0], live[0])]);
				if any(&t75) {
					let t76 = splat(4294967295u32);
					res = R([vbslq_u32(t75[0], t76[0], res[0])]);
					live = R([vbicq_u32(live[0], t75[0])]);
				}
			}
			if any(&live) {
				x11 = splat64(2611923443488327891u64);
				x12 = 0u32;
				let mut t77 = live;
				loop {
					let t78 = splat(x12);
					let t79: R<1> = R([vcltq_u32(t78[0], x5[0])]);
					t77 = R([vandq_u32(t77[0], t79[0])]);
					if !any(&t77) { break; }
					let t80 = ix_on(t77, t0);
					let t81 = ld_u64(x1b as *const u8, t80, 80);
					let t82 = x4 + splat64(8u64);
					let t83: [usize; 8] = core::array::from_fn(|j| t40[j].wrapping_add(8u64 as u64 as usize));
					let t84 = t82 + splat64(2u32.wrapping_mul(x12) as u64);
					let t85: [usize; 8] = core::array::from_fn(|j| t83[j].wrapping_add((2u32.wrapping_mul(x12) as u64) as u64 as usize));
					let t86 = ldj_u16(|j| (t85[j] as *const u8) as *const u8);
					let t87 = i218fe4c6db533ea3(l, lid0, t77, x0b, x0i, x2, t86);
					let t88: R<2>;
					let t89 = bits(&t77);
					if t89.count_ones() <= 2 {
						let t90 = core::mem::transmute::<R<2>, [u32; 16]>(t81);
						let t91 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
						let t92 = core::mem::transmute::<R<2>, [u32; 16]>(t87);
						let mut t93 = [0u32; 16];
						let mut t94 = t89;
						while t94 != 0 {
							let j = t94.trailing_zeros() as usize;
							t94 &= t94 - 1;
							let t95 = iaf83e601bf64e9f9(l, lid0, splat(u32::MAX), ((t90[8 + j] as u64) << 32 | t90[j] as u64) as usize as *const u8, 0u32, (t91[8 + j] as u64) << 32 | t91[j] as u64, (t92[8 + j] as u64) << 32 | t92[j] as u64);
							let t96: u64 = t95;
							t93[j] = t96 as u32;
							t93[8 + j] = (t96 >> 32) as u32;
						}
						t88 = core::mem::transmute::<[u32; 16], R<2>>(t93);
					} else {
						t88 = i9746db4fcee249a6(l, lid0, t77, t81, 0u32, x11, t87);
					}
					x11 = R(core::array::from_fn(|r| vbslq_u32(t77[0], t88[r], x11[r])));
					let t97: R<1> = R([vandq_u32(t77[0], live[0])]);
					let t98 = x12;
					x12 = x12.wrapping_add(1u32);
				}
				let t99 = ix_on(live, t0);
				let t100 = ld_u64(x1b as *const u8, t99, 80);
				let t101: R<2>;
				let t102 = bits(&live);
				if t102.count_ones() <= 2 {
					let t103 = core::mem::transmute::<R<2>, [u32; 16]>(t100);
					let t104 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
					let mut t105 = [0u32; 16];
					let mut t106 = t102;
					while t106 != 0 {
						let j = t106.trailing_zeros() as usize;
						t106 &= t106 - 1;
						let t107 = i3d892b08e7df27b8(l, lid0, splat(u32::MAX), ((t103[8 + j] as u64) << 32 | t103[j] as u64) as usize as *const u8, 0u32, 0u32, (t104[8 + j] as u64) << 32 | t104[j] as u64);
						let t108: u64 = t107;
						t105[j] = t108 as u32;
						t105[8 + j] = (t108 >> 32) as u32;
					}
					t101 = core::mem::transmute::<[u32; 16], R<2>>(t105);
				} else {
					t101 = ic27d7adb93d375ca(l, lid0, live, t100, 0u32, 0u32, x11);
				}
				x13 = t101;
				x14 = 0u32;
				let mut t109 = live;
				loop {
					let t110: R<1> = R([x13[0]]);
					let t111 = splat(x14);
					let t112: R<1> = R([vcltq_u32(t111[0], t110[0])]);
					t109 = R([vandq_u32(t109[0], t112[0])]);
					if !any(&t109) { break; }
					let t113 = ix_on(t109, t0);
					let t114 = ld_u64(x1b as *const u8, t113, 80);
					let t115 = shr64(x13, 32u64 as u32);
					let t116: R<1> = R([t115[0]]);
					let t117 = splat(x14);
					let t118: R<1> = R([vaddq_u32(t116[0], t117[0])]);
					let t119: R<1>;
					let t120 = bits(&t109);
					if t120.count_ones() <= 2 {
						let t121 = core::mem::transmute::<R<2>, [u32; 16]>(t114);
						let t122 = core::mem::transmute::<R<1>, [u32; 8]>(t118);
						let mut t123 = [0u32; 8];
						let mut t124 = t120;
						while t124 != 0 {
							let j = t124.trailing_zeros() as usize;
							t124 &= t124 - 1;
							let t125 = i865fa900732b7e2f(l, lid0, splat(u32::MAX), ((t121[8 + j] as u64) << 32 | t121[j] as u64) as usize as *const u8, 0u32, 0u32, t122[j]);
							t123[j] = t125;
						}
						t119 = core::mem::transmute::<[u32; 8], R<1>>(t123);
					} else {
						t119 = ibaa008ab1e0cd56f(l, lid0, t109, t114, 0u32, t12, t118);
					}
					x15 = t119;
					let t126 = i9f4a00b5f101dfef(l, lid0, t109, x0b, x0i, x1b, x1i, x15, x2);
					let t127: R<1> = R([vandq_u32(t109[0], t126[0])]);
					{
						res = R([vbslq_u32(t127[0], x15[0], res[0])]);
						live = R([vbicq_u32(live[0], t127[0])]);
					}
					let t128: R<1> = R([vandq_u32(t109[0], live[0])]);
					let t129 = x14;
					x14 = x14.wrapping_add(1u32);
					t109 = R([vandq_u32(t109[0], live[0])]);
				}
				if any(&live) {
					let t130 = splat(4294967295u32);
					res = R([vbslq_u32(live[0], t130[0], res[0])]);
					live = R([vbicq_u32(live[0], live[0])]);
				}
			}
		}
	}
	res
}

/// `house_probe_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e08250c9b31b211(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `own_live`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e0b300a0bb2f78c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3b: *const u8, x3i: u32, x4: R<1>) -> R<1> {
	let mut x7: u32 = 0;
	let mut x6 = Z1;
	let mut x5 = Z2;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i339977a5a530a9c8(l, lid0, live, x3b, x3i, x4);
	let t1: R<1> = R([vmvnq_u32(t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x5 = i6916e5a333186ecc(l, lid0, live, x3b, x3i, x4);
		x6 = x1;
		let mut t4 = live;
		loop {
			let t5: R<1> = R([vcneq_u32(x6[0], x2[0])]);
			t4 = R([vandq_u32(t4[0], t5[0])]);
			if !any(&t4) { break; }
			let t6 = i8606449c724b172b(l, lid0, t4, x0, x6);
			let t7 = ia78093b078aa8657(l, lid0, t4, t6.as_ptr() as *const u8, 0u32, x3b, x3i, x5, x4);
			let t8: R<1> = R([vandq_u32(t4[0], t7[0])]);
			{
				let t9 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t8[0], t9[0], res[0])]);
				live = R([vbicq_u32(live[0], t8[0])]);
			}
			let t10: R<1> = R([vandq_u32(t4[0], live[0])]);
			if any(&t10) {
				let t11 = iota(0u32);
				let t12 = ix_on(t10, t11);
				x6 = ld_u32((t6.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t12, 80);
			}
			let t13: R<1> = R([vandq_u32(t4[0], live[0])]);
			t4 = R([vandq_u32(t4[0], live[0])]);
		}
		if any(&live) {
			let t14 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t14[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `text_len`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e49c56be9947465(l: &Launch, lid0: u32, x0: *const u8) -> R<1> {
    let a0: u32 = (x0.wrapping_add(8usize) as *const u32).read_unaligned();
	let [mut x1, mut x2, mut x3, mut x4] = [Z1; 4];
	let mut live = splat(u32::MAX);
	let mut res = Z1;
	x1 = splat(a0);
	let t0 = Z1;
	x4 = t0;
	let mut t1 = live;
	loop {
		let t2 = i40fa696889852631(l, lid0, t1, x0, &mut x1, &mut x2);
		x3 = t2;
		let t3: R<1> = R([vcneq_u32(t2[0], t0[0])]);
		let t4 = splat(4294967295u32);
		let t5: R<1> = R([vcneq_u32(x3[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(t3[0], t5[0])]);
		t1 = R([vandq_u32(t1[0], t6[0])]);
		if !any(&t1) { break; }
		let t7: R<1> = R([vaddq_u32(x4[0], x3[0])]);
		x4 = R([vbslq_u32(t1[0], t7[0], x4[0])]);
	}
	res = x4;
	return res;
}

/// `k0_pass_docs_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e4e09772ec9ec45(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0 = i57debe07090db760(l, lid0, live, arg0, x2);
	res = iedeb8262966b3b5c(l, lid0, live, t0);
	return res;
}

/// `st_side`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e7f85ed6c92bde8(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(12u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	let t4 = lda_u32(t3, live);
	let t5: R<1> = R([vshlq_u32(t4[0], vnegq_s32(vdupq_n_s32((8u32 & 31) as i32)))]);
	let t6 = splat(255u32);
	res = R([vandq_u32(t5[0], t6[0])]);
	return res;
}


//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `order_passes_again_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic51db7522864a415(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
			x7 = 0u32;
			't4: loop {
				if !(x7 < (x3.wrapping_add(8usize) as *const u32).read_unaligned()) { break; }
				't5: {
					x8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					x9 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
					let mut t6 = splat(if (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() == 0u32 { u32::MAX } else { 0 });
					if !((((x8.wrapping_add(((((32u32).wrapping_add((x3 as *const u32).read_unaligned())) as u64)).wrapping_mul(4u64) as usize) as *const u32).read_unaligned()) == (0u32))) {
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
						t6 = t7;
					}
					let t12: R<1> = R([vandq_u32(t6[0], live[0])]);
					if any(&t12) {
						let t13 = bits(&live);
						let mut t14 = t13;
						while t14 != 0 {
							let j = t14.trailing_zeros() as usize;
							t14 &= t14 - 1;
							if86a1b14a932516f(l, lid0, x8, x3, 0u32);
						}
						break 't5;
					}
					let t15: R<1>;
					let t16 = bits(&live);
					let mut t17 = [0u32; 8];
					let mut t18 = t16;
					while t18 != 0 {
						let j = t18.trailing_zeros() as usize;
						t18 &= t18 - 1;
						let t19: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t20: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t21: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t22: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t23 = ia8b2df14cf17a28e(l, lid0, arg0, t19, t20, x3, t21, t22);
						t17[j] = if t23 { u32::MAX } else { 0 };
					}
					t15 = core::mem::transmute::<[u32; 8], R<1>>(t17);
					x10 = t15;
					let mut t24 = Z1;
					let t25: R<1> = R([vandq_u32(live[0], x10[0])]);
					let t26: R<1> = R([vbicq_u32(live[0], x10[0])]);
					{
						let t27 = splat(1u32);
						t24 = R([vbslq_u32(t25[0], t27[0], t24[0])]);
					}
					{
						t24 = R([vbslq_u32(t26[0], t1[0], t24[0])]);
					}
					let t28 = bits(&live);
					if t28 != 0 {
					    let j = 31 - t28.leading_zeros() as usize;
					    (x8.wrapping_add((32u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(t24)[j]);
					}
					let t29: R<1> = R([vandq_u32(x10[0], live[0])]);
					if any(&t29) {
						(x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned((x8.wrapping_add((160u32.wrapping_add((x3 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned().wrapping_add(1u32));
					}
					let mut t30 = Z1;
					let t31: R<1> = R([vandq_u32(live[0], x10[0])]);
					let t32: R<1> = R([vbicq_u32(live[0], x10[0])]);
					if any(&t31) {
						let t33: R<1>;
						let t34 = bits(&t31);
						if t34.count_ones() <= 2 {
							let mut t35 = [0u32; 8];
							let mut t36 = t34;
							while t36 != 0 {
								let j = t36.trailing_zeros() as usize;
								t36 &= t36 - 1;
								let t37: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
								let t38: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
								let t39: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t40: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
								let t41 = i0164eb24be01000b(l, lid0, splat(u32::MAX), arg0, t37, t38, x3, t39, t40);
								t35[j] = t41;
							}
							t33 = core::mem::transmute::<[u32; 8], R<1>>(t35);
						} else {
							let t42: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
							let t43: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
							let t44: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t45: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
							let t46 = i0164eb24be01000b(l, lid0, t31, arg0, t42, t43, x3, t44, t45);
							t33 = splat(t46);
						}
						t30 = R([vbslq_u32(t31[0], t33[0], t30[0])]);
					}
					{
						t30 = R([vbslq_u32(t32[0], t1[0], t30[0])]);
					}
					let t47 = bits(&live);
					let t48 = core::mem::transmute::<R<1>, [u32; 8]>(t30);
					let mut t49 = t47;
					while t49 != 0 {
						let j = t49.trailing_zeros() as usize;
						t49 &= t49 - 1;
						if86a1b14a932516f(l, lid0, x8, x3, t48[j]);
					}
				}
				let t50 = x7;
				x7 = x7.wrapping_add(1u32);
			}
			let t51 = bits(&live);
			let mut t52 = t51;
			while t52 != 0 {
				let j = t52.trailing_zeros() as usize;
				t52 &= t52 - 1;
				i8a5db54fa690bdfb(l, lid0, arg5, x3);
			}
		}
	}
}

/// `fx_runs`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic53d5b3159084c5f(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x1i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x1b as *const u8, t1, 120);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x1b.wrapping_add(32u64 as usize) as *const u8, t3, 120);
	let t5: R<1> = R([vaddq_u32(t4[0], x2[0])]);
	let t6: R<1> = R([vshlq_n_u32::<2>(t5[0])]);
	let t7: R<1> = R([vshrq_n_u32::<30>(t5[0])]);
	let t8 = cat_w(t6, t7);
	let t9 = t2 + t8;
	let t10 = lda_u32(t9, live);
	res = icec95f702faee30a(l, lid0, live, x0, t10);
	return res;
}

/// `rr_string`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic548c703440f7314(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 37], x1: R<1>, x2: R<2>) -> R<1> {
	let mut x4_16: bool = false;
	let mut x4_17: u8 = 0;
	let mut x4_18: u16 = 0;
	let mut x4_20: u32 = 0;
	let [mut x3_8, mut x4_8, mut x3_12, mut x4_12] = [Z1; 4];
	let [mut x3_0, mut x4_0] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i10775900fcd9b6a1(l, lid0, live, &mut (*x0), x1);
	let t1 = iota(0u32);
	let t2 = ix_on(live, t1);
	x3_0 = ld_u64((t0.as_ptr() as *const u8) as *const u8, t2, 24);
	let t3 = addrs_w(x3_0, live);
	let t4 = ix_on(live, t1);
	x3_8 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(8) as *const u8, t4, 24);
	let t5 = ix_on(live, t1);
	x3_12 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(12) as *const u8, t5, 24);
	let t6 = i556e993bc294b943(l, lid0, live, &mut (*x0), x1);
	let t7 = splat(46u32);
	let t8: R<1> = R([vcneq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([vbicq_u32(live[0], t8[0])]);
	let mut t10: R<1> = t8;
	if any(&t9) {
		let t11: R<1> = R([vsubq_u32(x3_12[0], x3_8[0])]);
		let t12 = splat(2u32);
		let t13: R<1> = R([vcltq_u32(t11[0], t12[0])]);
		t10 = R([vbslq_u32(t9[0], t13[0], t10[0])]);
	}
	let t14: R<1> = R([vbicq_u32(live[0], t10[0])]);
	let mut t15: R<1> = t10;
	if any(&t14) {
		let t16: R<1> = R([x3_8[0]]);
		let t17 = x3_0 + cat_w(t16, Z1);
		let t18 = lda_u8(t17, t14);
		let t19 = splat(34i32 as u32);
		let t20: R<1> = R([vcneq_u32(t18[0], t19[0])]);
		t15 = R([vbslq_u32(t14[0], t20[0], t15[0])]);
	}
	let t21: R<1> = R([vbicq_u32(live[0], t15[0])]);
	let mut t22: R<1> = t15;
	if any(&t21) {
		let t23 = splat(1u32);
		let t24: R<1> = R([vsubq_u32(x3_12[0], t23[0])]);
		let t25: R<1> = R([t24[0]]);
		let t26 = x3_0 + cat_w(t25, Z1);
		let t27 = lda_u8(t26, t21);
		let t28 = splat(34i32 as u32);
		let t29: R<1> = R([vcneq_u32(t27[0], t28[0])]);
		t22 = R([vbslq_u32(t21[0], t29[0], t22[0])]);
	}
	let t30: R<1> = R([vandq_u32(live[0], t22[0])]);
	{
		let t31 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t30[0], t31[0], res[0])]);
		live = R([vbicq_u32(live[0], t30[0])]);
	}
	if any(&live) {
		x4_0 = splat64((0usize as *const u8) as usize as u64);
		let t32 = addrs_w(x4_0, live);
		let t33 = Z1;
		x4_8 = t33;
		x4_12 = t33;
		x4_16 = false;
		x4_17 = 0u8;
		x4_18 = 0u16;
		x4_20 = 0u32;
		x4_0 = x3_0;
		let t34 = addrs_w(x4_0, live);
		let t35 = splat(1u32);
		x4_8 = R([vaddq_u32(x3_8[0], t35[0])]);
		x4_12 = R([vsubq_u32(x3_12[0], t35[0])]);
		x4_16 = 1i32 != 0;
		sta_u64(x2, live, x4_0);
		let t36 = x2 + splat64(8u64);
		sta_u32(t36, live, x4_8);
		let t37 = x2 + splat64(12u64);
		sta_u32(t37, live, x4_12);
		let t38 = x2 + splat64(16u64);
		let t39 = core::mem::transmute::<R<2>, [u32; 16]>(t38);
		let t40 = core::mem::transmute::<R<1>, [u32; 8]>(live);
		for j in 0..8 { if t40[j] != 0 { ((((t39[8 + j] as u64) << 32 | t39[j] as u64) as usize as *const u8) as *mut u8).write_unaligned(x4_16 as u8); } }
		let t41 = x2 + splat64(17u64);
		let t42 = splat(x4_17 as u32);
		sta_u8(t41, live, t42);
		let t43 = x2 + splat64(18u64);
		let t44 = splat(x4_18 as u32);
		sta_u16(t43, live, t44);
		let t45 = x2 + splat64(20u64);
		let t46 = splat(x4_20);
		sta_u32(t45, live, t46);
		let mut t47 = [[0u8; 24]; 8];
		let t48 = core::mem::transmute::<R<2>, [u32; 16]>(x4_0);
		let t49 = core::mem::transmute::<R<1>, [u32; 8]>(x4_8);
		let t50 = core::mem::transmute::<R<1>, [u32; 8]>(x4_12);
		for j in 0..8 { (t47[j].as_mut_ptr().add(0) as *mut *const u8).write_unaligned(((t48[8 + j] as u64) << 32 | t48[j] as u64) as usize as *const u8); (t47[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t49[j]); (t47[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t50[j]); (t47[j].as_mut_ptr().add(16) as *mut bool).write_unaligned(x4_16); (t47[j].as_mut_ptr().add(17) as *mut u8).write_unaligned(x4_17); (t47[j].as_mut_ptr().add(18) as *mut u16).write_unaligned(x4_18); (t47[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x4_20); }
		let t51: R<1>;
		let t52 = bits(&live);
		if t52.count_ones() <= 2 {
			let mut t53 = [0u32; 8];
			let mut t54 = t52;
			while t54 != 0 {
				let j = t54.trailing_zeros() as usize;
				t54 &= t54 - 1;
				let t55: *const u8 = ((t47.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(24));
				let t56 = i72aa38478b55d311(l, lid0, splat(u32::MAX), t55);
				t53[j] = vgetq_lane_u32::<0>(t56[0]);
			}
			t51 = core::mem::transmute::<[u32; 8], R<1>>(t53);
		} else {
			t51 = i31162753cfad07ba(l, lid0, live, t47.as_ptr() as *const u8, 0u32);
		}
		res = R([vbslq_u32(live[0], t51[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `po_search`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic57e7a7dcdd8b05b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2: R<2>, x3: *const u8, x4: R<1>, x5: *const u8) -> R<1> {
	let mut x7: u32 = 0;
	let mut x9: u32 = 0;
	let mut x21: u32 = 0;
	let mut x23: u32 = 0;
	let mut x26: u32 = 0;
	let mut x29: u32 = 0;
	let mut x43: u32 = 0;
	let [mut x6, mut x8, mut x13, mut x14, mut x15, mut x19, mut x20, mut x22, mut x24, mut x25, mut x27, mut x28, mut x33, mut x34, mut x35, mut x36, mut x37, mut x39, mut x40, mut x41, mut x42] = [Z1; 21];
	let [mut x10, mut x11, mut x12, mut x16, mut x17, mut x18, mut x30, mut x31, mut x32, mut x38] = [Z2; 10];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	x6 = t0;
	x7 = 0u32;
	let mut t1 = live;
	loop {
		let t2 = iota(x1i);
		let t3 = ix_on(t1, t2);
		let t4 = ld_u32(x1b.wrapping_add(52u64 as usize) as *const u8, t3, 64);
		let t5 = splat(x7);
		let t6: R<1> = R([vcltq_u32(t5[0], t4[0])]);
		t1 = R([vandq_u32(t1[0], t6[0])]);
		if !any(&t1) { break; }
		let mut t7 = Z1;
		let t8 = shr64(x2, (x7 as u64) as u32);
		let t9 = splat(1u32);
		let t10: R<1> = R([vandq_u32(t8[0], t9[0])]);
		let t11 = ne64(cat_w(t10, Z1), splat64(0u64));
		let t12: R<1> = R([vbicq_u32(t1[0], t11[0])]);
		let mut t13: R<1> = t11;
		if any(&t12) {
			let t14 = splat(x7);
			let t15 = i4101e55c92d2002a(l, lid0, t12, x0, x1b, x1i, t14);
			let t16: R<1> = R([vmvnq_u32(t15[0])]);
			t13 = R([vbslq_u32(t12[0], t16[0], t13[0])]);
		}
		let t17: R<1> = R([vandq_u32(t1[0], t13[0])]);
		if any(&t17) {
			t7 = R([vorrq_u32(t7[0], t17[0])]);
		}
		let t18: R<1> = R([vbicq_u32(vandq_u32(t1[0], live[0]), t7[0])]);
		if any(&t18) {
			let t19 = splat(12u32);
			let t20: R<1> = R([vceqq_u32(x6[0], t19[0])]);
			let t21: R<1> = R([vandq_u32(t18[0], t20[0])]);
			{
				let t22 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t21[0], t22[0], res[0])]);
				live = R([vbicq_u32(live[0], t21[0])]);
			}
			let t23: R<1> = R([vbicq_u32(vandq_u32(t18[0], live[0]), t7[0])]);
			if any(&t23) {
				let t24 = splat(114688u32);
				let t25: R<1> = R([vaddq_u32(x4[0], t24[0])]);
				let t26: R<1> = R([vaddq_u32(t25[0], x6[0])]);
				let t27 = splat((x7 as u8) as u32);
				let t28 = words1(t26);
				stj_u8(t23, t27, |j| (x3 as *mut u8).add(t28[j] as usize * 1));
				let t29 = x6;
				x6 = R([vsubq_u32(x6[0], t23[0])]);
			}
		}
		let t30: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t31 = x7;
		x7 = x7.wrapping_add(1u32);
		t1 = R([vandq_u32(t1[0], live[0])]);
	}
	if any(&live) {
		let t32 = splat(2u32);
		let t33: R<1> = R([vcltq_u32(x6[0], t32[0])]);
		let t34: R<1> = R([vandq_u32(live[0], t33[0])]);
		{
			let t35 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(t34[0], t35[0], res[0])]);
			live = R([vbicq_u32(live[0], t34[0])]);
		}
		if any(&live) {
			let t36 = splat(1u32);
			x8 = R([vshlq_u32(t36[0], vreinterpretq_s32_u32(vandq_u32(x6[0], vdupq_n_u32(31))))]);
			x9 = 0u32;
			let mut t37 = live;
			loop {
				let t38 = splat(x9);
				let t39: R<1> = R([vcltq_u32(t38[0], x8[0])]);
				t37 = R([vandq_u32(t37[0], t39[0])]);
				if !any(&t37) { break; }
				let t40 = splat(24u32.wrapping_mul(x9));
				let t41: R<1> = R([vaddq_u32(x4[0], t40[0])]);
				let t42 = splat64(18446744073709551615u64);
				let t43 = words1(t41);
				stj_u64(t37, t42, |j| (x3 as *mut u8).add(t43[j] as usize * 1));
				let t44: R<1> = R([vandq_u32(t37[0], live[0])]);
				let t45 = x9;
				x9 = x9.wrapping_add(1u32);
			}
			x10 = x2;
			let t46 = splat64(0u64);
			x11 = t46;
			x12 = splat64(65536u64);
			let t47 = i6f061ea008aa02dc(l, lid0, live, x0, x1b, x1i, &mut x10, &mut x11, &mut x12);
			let t48: R<1> = R([vmvnq_u32(t47[0])]);
			let t49: R<1> = R([vandq_u32(live[0], t48[0])]);
			{
				let t50 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t49[0], t50[0], res[0])]);
				live = R([vbicq_u32(live[0], t49[0])]);
			}
			if any(&live) {
				let t51: R<1>;
				let t52 = bits(&live);
				if t52.count_ones() <= 2 {
					let t53 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
					let t54 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
					let t55 = core::mem::transmute::<R<2>, [u32; 16]>(x10);
					let mut t56 = [0u32; 8];
					let mut t57 = t52;
					while t57 != 0 {
						let j = t57.trailing_zeros() as usize;
						t57 &= t57 - 1;
						let t58 = i9768bd297959f993(l, lid0, splat(u32::MAX), x3, t53[j], t54[j], (t55[8 + j] as u64) << 32 | t55[j] as u64);
						t56[j] = t58;
					}
					t51 = core::mem::transmute::<[u32; 8], R<1>>(t56);
				} else {
					t51 = i3f46e71fc505f031(l, lid0, live, x3, x4, x6, x10);
				}
				x13 = t51;
				let t59 = splat(24u32);
				let t60: R<1> = R([vmulq_u32(t59[0], x13[0])]);
				let t61: R<1> = R([vaddq_u32(x4[0], t60[0])]);
				let t62 = words1(t61);
				stj_u64(live, x11, |j| (x3 as *mut u8).add(t62[j] as usize * 1));
				let t63: R<1> = R([vmulq_u32(t59[0], x13[0])]);
				let t64: R<1> = R([vaddq_u32(x4[0], t63[0])]);
				let t65 = splat(8u32);
				let t66: R<1> = R([vaddq_u32(t64[0], t65[0])]);
				let t67 = words1(t66);
				stj_u64(live, x12, |j| (x3 as *mut u8).add(t67[j] as usize * 1));
				let t68: R<1> = R([vmulq_u32(t59[0], x13[0])]);
				let t69: R<1> = R([vaddq_u32(x4[0], t68[0])]);
				let t70 = splat(16u32);
				let t71: R<1> = R([vaddq_u32(t69[0], t70[0])]);
				let t72 = words1(t71);
				stj_u64(live, x10, |j| (x3 as *mut u8).add(t72[j] as usize * 1));
				let t73 = splat(98304u32);
				let t74: R<1> = R([vaddq_u32(x4[0], t73[0])]);
				let t75 = splat(4u32);
				let t76: R<1> = R([vmulq_u32(t75[0], x13[0])]);
				let t77: R<1> = R([vaddq_u32(t74[0], t76[0])]);
				let t78 = splat(4294967295u32);
				let t79 = words1(t77);
				stj_u32(live, t78, |j| (x3 as *mut u8).add(t79[j] as usize * 1));
				x14 = R([vbslq_u32(live[0], x13[0], x14[0])]);
				let mut t80 = live;
				loop {
					let t81: R<1> = R([vcltq_u32(x14[0], x8[0])]);
					t80 = R([vandq_u32(t80[0], t81[0])]);
					if !any(&t80) { break; }
					let mut t82 = Z1;
					let t83: R<1> = R([vmulq_u32(t59[0], x14[0])]);
					x15 = R([vaddq_u32(x4[0], t83[0])]);
					let t84 = ix_on(t80, x15);
					x16 = ld_u64(x3 as *const u8, t84, 1);
					let t85 = eq64(x16, splat64(18446744073709551615u64));
					let t86: R<1> = R([vandq_u32(t80[0], t85[0])]);
					if any(&t86) {
						t82 = R([vorrq_u32(t82[0], t86[0])]);
					}
					let t87: R<1> = R([vbicq_u32(vandq_u32(t80[0], live[0]), t82[0])]);
					if any(&t87) {
						let t88: R<1> = R([vaddq_u32(x15[0], t65[0])]);
						let t89 = ix_on(t87, t88);
						x17 = ld_u64(x3 as *const u8, t89, 1);
						let t90: R<1> = R([vaddq_u32(x15[0], t70[0])]);
						let t91 = ix_on(t87, t90);
						x18 = ld_u64(x3 as *const u8, t91, 1);
						x19 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						x20 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						x21 = 0u32;
						let mut t92 = t87;
						loop {
							let t93 = splat(x21);
							let t94: R<1> = R([vcltq_u32(t93[0], x6[0])]);
							t92 = R([vandq_u32(t92[0], t94[0])]);
							if !any(&t92) { break; }
							let t95 = splat(114688u32);
							let t96: R<1> = R([vaddq_u32(x4[0], t95[0])]);
							let t97 = splat(x21);
							let t98: R<1> = R([vaddq_u32(t96[0], t97[0])]);
							let t99 = ix_on(t92, t98);
							x22 = ld_u8(x3 as *const u8, t99, 1);
							let t100: R<1> = R([vshlq_u32(x14[0], vnegq_s32(vdupq_n_s32((x21 & 31) as i32)))]);
							let t101: R<1> = R([vandq_u32(t100[0], t36[0])]);
							let t102: R<1> = R([vceqq_u32(t101[0], t0[0])]);
							let t103: R<1> = R([x22[0]]);
							let t104 = shrv64(x18, t103);
							let t105: R<1> = R([vandq_u32(t104[0], t36[0])]);
							let t106 = eq64(cat_w(t105, Z1), splat64(0u64));
							let t107: R<1> = R([vandq_u32(t102[0], t106[0])]);
							let t108: R<1> = R([vandq_u32(t92[0], t107[0])]);
							let mut t109: R<1> = t107;
							if any(&t108) {
								let t110 = i67b29eecf24bf9e2(l, lid0, t108, x0, x1b, x1i, x22, x18);
								t109 = R([vbslq_u32(t108[0], t110[0], t109[0])]);
							}
							let t111: R<1> = R([vandq_u32(t92[0], t109[0])]);
							let mut t112: R<1> = t109;
							if any(&t111) {
								let t113 = i13efe7c061d4d514(l, lid0, t111, x0, x1b, x1i, x22, x18);
								t112 = R([vbslq_u32(t111[0], t113[0], t112[0])]);
							}
							let t114: R<1> = R([vandq_u32(t92[0], t112[0])]);
							{
								let t115 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
								x19 = R([vbslq_u32(t114[0], t115[0], x19[0])]);
							}
							let t116: R<1> = R([vandq_u32(t92[0], live[0])]);
							let t117 = x21;
							x21 = x21.wrapping_add(1u32);
						}
						x23 = 0u32;
						let mut t118 = t87;
						loop {
							let t119 = splat(x23);
							let t120: R<1> = R([vcltq_u32(t119[0], x6[0])]);
							t118 = R([vandq_u32(t118[0], t120[0])]);
							if !any(&t118) { break; }
							let mut t121 = Z1;
							let t122 = splat(114688u32);
							let t123: R<1> = R([vaddq_u32(x4[0], t122[0])]);
							let t124 = splat(x23);
							let t125: R<1> = R([vaddq_u32(t123[0], t124[0])]);
							let t126 = ix_on(t118, t125);
							x24 = ld_u8(x3 as *const u8, t126, 1);
							let t127: R<1> = R([vshlq_u32(x14[0], vnegq_s32(vdupq_n_s32((x23 & 31) as i32)))]);
							let t128: R<1> = R([vandq_u32(t127[0], t36[0])]);
							let t129: R<1> = R([vcneq_u32(t128[0], t0[0])]);
							let t130: R<1> = R([x24[0]]);
							let t131 = shrv64(x18, t130);
							let t132: R<1> = R([vandq_u32(t131[0], t36[0])]);
							let t133 = ne64(cat_w(t132, Z1), splat64(0u64));
							let t134: R<1> = R([vorrq_u32(t129[0], t133[0])]);
							let t135: R<1> = R([vbicq_u32(t118[0], t134[0])]);
							let mut t136: R<1> = t134;
							if any(&t135) {
								let t137 = i67b29eecf24bf9e2(l, lid0, t135, x0, x1b, x1i, x24, x18);
								let t138: R<1> = R([vmvnq_u32(t137[0])]);
								t136 = R([vbslq_u32(t135[0], t138[0], t136[0])]);
							}
							let t139: R<1> = R([vandq_u32(t118[0], t136[0])]);
							if any(&t139) {
								t121 = R([vorrq_u32(t121[0], t139[0])]);
							}
							let t140: R<1> = R([vbicq_u32(vandq_u32(t118[0], live[0]), t121[0])]);
							if any(&t140) {
								let t141: R<1> = R([vandq_u32(t140[0], x19[0])]);
								let mut t142: R<1> = x19;
								if any(&t141) {
									let t143 = i13efe7c061d4d514(l, lid0, t141, x0, x1b, x1i, x24, x18);
									let t144: R<1> = R([vmvnq_u32(t143[0])]);
									t142 = R([vbslq_u32(t141[0], t144[0], t142[0])]);
								}
								let t145: R<1> = R([vandq_u32(t140[0], t142[0])]);
								if any(&t145) {
									t121 = R([vorrq_u32(t121[0], t145[0])]);
								}
								let t146: R<1> = R([vbicq_u32(vandq_u32(t140[0], live[0]), t121[0])]);
								if any(&t146) {
									let t147 = i29fae1f0b2d2139a(l, lid0, t146, x0, x1b, x1i, x24, x18, &mut x25);
									let t148: R<1> = R([vcneq_u32(t147[0], t0[0])]);
									let t149: R<1> = R([vandq_u32(t146[0], t148[0])]);
									{
										let t150 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
										x20 = R([vbslq_u32(t149[0], t150[0], x20[0])]);
									}
								}
							}
							let t151: R<1> = R([vandq_u32(t118[0], live[0])]);
							let t152 = x23;
							x23 = x23.wrapping_add(1u32);
						}
						x26 = 0u32;
						let mut t153 = t87;
						loop {
							let t154 = splat(x26);
							let t155: R<1> = R([vcltq_u32(t154[0], x6[0])]);
							t153 = R([vandq_u32(t153[0], t155[0])]);
							if !any(&t153) { break; }
							let mut t156 = Z1;
							let t157 = splat(114688u32);
							let t158: R<1> = R([vaddq_u32(x4[0], t157[0])]);
							let t159 = splat(x26);
							let t160: R<1> = R([vaddq_u32(t158[0], t159[0])]);
							let t161 = ix_on(t153, t160);
							x27 = ld_u8(x3 as *const u8, t161, 1);
							let t162: R<1> = R([vshlq_u32(x14[0], vnegq_s32(vdupq_n_s32((x26 & 31) as i32)))]);
							let t163: R<1> = R([vandq_u32(t162[0], t36[0])]);
							let t164: R<1> = R([vcneq_u32(t163[0], t0[0])]);
							let t165: R<1> = R([x27[0]]);
							let t166 = shrv64(x18, t165);
							let t167: R<1> = R([vandq_u32(t166[0], t36[0])]);
							let t168 = ne64(cat_w(t167, Z1), splat64(0u64));
							let t169: R<1> = R([vorrq_u32(t164[0], t168[0])]);
							let t170: R<1> = R([vbicq_u32(t153[0], t169[0])]);
							let mut t171: R<1> = t169;
							if any(&t170) {
								let t172 = i67b29eecf24bf9e2(l, lid0, t170, x0, x1b, x1i, x27, x18);
								let t173: R<1> = R([vmvnq_u32(t172[0])]);
								t171 = R([vbslq_u32(t170[0], t173[0], t171[0])]);
							}
							let t174: R<1> = R([vandq_u32(t153[0], t171[0])]);
							if any(&t174) {
								t156 = R([vorrq_u32(t156[0], t174[0])]);
							}
							let t175: R<1> = R([vbicq_u32(vandq_u32(t153[0], live[0]), t156[0])]);
							if any(&t175) {
								let t176: R<1> = R([vandq_u32(t175[0], x19[0])]);
								let mut t177: R<1> = x19;
								if any(&t176) {
									let t178 = i13efe7c061d4d514(l, lid0, t176, x0, x1b, x1i, x27, x18);
									let t179: R<1> = R([vmvnq_u32(t178[0])]);
									t177 = R([vbslq_u32(t176[0], t179[0], t177[0])]);
								}
								let t180: R<1> = R([vandq_u32(t175[0], t177[0])]);
								if any(&t180) {
									t156 = R([vorrq_u32(t156[0], t180[0])]);
								}
								let t181: R<1> = R([vbicq_u32(vandq_u32(t175[0], live[0]), t156[0])]);
								if any(&t181) {
									let t182: R<1> = R([vandq_u32(t181[0], x20[0])]);
									let mut t183: R<1> = x20;
									if any(&t182) {
										let t184 = i29fae1f0b2d2139a(l, lid0, t182, x0, x1b, x1i, x27, x18, &mut x28);
										let t185: R<1> = R([vceqq_u32(t184[0], t0[0])]);
										t183 = R([vbslq_u32(t182[0], t185[0], t183[0])]);
									}
									let t186: R<1> = R([vandq_u32(t181[0], t183[0])]);
									if any(&t186) {
										t156 = R([vorrq_u32(t156[0], t186[0])]);
									}
									let t187: R<1> = R([vbicq_u32(vandq_u32(t181[0], live[0]), t156[0])]);
									if any(&t187) {
										let t188 = i81183a5f34f44bef(l, lid0, t187, x0, x1b, x1i, x27, x18);
										let t189 = iota(0u32);
										let t190 = ix_on(t187, t189);
										let t191 = ld_u32((t188.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t190, 48);
										let t192: R<1> = R([vceqq_u32(t191[0], t0[0])]);
										let t193: R<1> = R([vandq_u32(t187[0], t192[0])]);
										{
											let t194 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
											res = R([vbslq_u32(t193[0], t194[0], res[0])]);
											live = R([vbicq_u32(live[0], t193[0])]);
										}
										let t195: R<1> = R([vbicq_u32(vandq_u32(t187[0], live[0]), t156[0])]);
										if any(&t195) {
											let t196: R<2>;
											let t197 = bits(&t195);
											if t197.count_ones() <= 2 {
												let t198 = core::mem::transmute::<R<2>, [u32; 16]>(x16);
												let t199 = core::mem::transmute::<R<2>, [u32; 16]>(x17);
												let mut t200 = [0u32; 16];
												let mut t201 = t197;
												while t201 != 0 {
													let j = t201.trailing_zeros() as usize;
													t201 &= t201 - 1;
													let t202: *const u8 = ((t188.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(48));
													let t203 = if970ca69a8884664(l, lid0, splat(u32::MAX), t202, (t198[8 + j] as u64) << 32 | t198[j] as u64, (t199[8 + j] as u64) << 32 | t199[j] as u64);
													let t204: u64 = t203;
													t200[j] = t204 as u32;
													t200[8 + j] = (t204 >> 32) as u32;
												}
												t196 = core::mem::transmute::<[u32; 16], R<2>>(t200);
											} else {
												t196 = i85081aa5721dca26(l, lid0, t195, t188.as_ptr() as *const u8, 0u32, x16, x17);
											}
											x30 = t196;
											let t205 = ix_on(t195, t189);
											let t206 = ld_u64((t188.as_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t205, 48);
											let t207: R<2>;
											let t208 = bits(&t195);
											if t208.count_ones() <= 2 {
												let t209 = core::mem::transmute::<R<2>, [u32; 16]>(x17);
												let t210 = core::mem::transmute::<R<2>, [u32; 16]>(t206);
												let mut t211 = [0u32; 16];
												let mut t212 = t208;
												while t212 != 0 {
													let j = t212.trailing_zeros() as usize;
													t212 &= t212 - 1;
													let t213 = ib808d7228f9513aa(l, lid0, splat(u32::MAX), (t209[8 + j] as u64) << 32 | t209[j] as u64, (t210[8 + j] as u64) << 32 | t210[j] as u64);
													let t214: u64 = t213;
													t211[j] = t214 as u32;
													t211[8 + j] = (t214 >> 32) as u32;
												}
												t207 = core::mem::transmute::<[u32; 16], R<2>>(t211);
											} else {
												t207 = i20b42e3bc53d17de(l, lid0, t195, x17, t206);
											}
											x31 = t207;
											let t215: R<1> = R([x27[0]]);
											let t216 = shlv64(splat64(1u64), t215);
											x32 = x18 | t216;
											let t217 = i6f061ea008aa02dc(l, lid0, t195, x0, x1b, x1i, &mut x32, &mut x30, &mut x31);
											let t218: R<1> = R([vmvnq_u32(t217[0])]);
											let t219: R<1> = R([vandq_u32(t195[0], t218[0])]);
											{
												let t220 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
												res = R([vbslq_u32(t219[0], t220[0], res[0])]);
												live = R([vbicq_u32(live[0], t219[0])]);
											}
											let t221: R<1> = R([vbicq_u32(vandq_u32(t195[0], live[0]), t156[0])]);
											if any(&t221) {
												let t222: R<1>;
												let t223 = bits(&t221);
												if t223.count_ones() <= 2 {
													let t224 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
													let t225 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
													let t226 = core::mem::transmute::<R<2>, [u32; 16]>(x32);
													let mut t227 = [0u32; 8];
													let mut t228 = t223;
													while t228 != 0 {
														let j = t228.trailing_zeros() as usize;
														t228 &= t228 - 1;
														let t229 = i9768bd297959f993(l, lid0, splat(u32::MAX), x3, t224[j], t225[j], (t226[8 + j] as u64) << 32 | t226[j] as u64);
														t227[j] = t229;
													}
													t222 = core::mem::transmute::<[u32; 8], R<1>>(t227);
												} else {
													t222 = i3f46e71fc505f031(l, lid0, t221, x3, x4, x6, x32);
												}
												x33 = t222;
												let t230: R<1> = R([vmulq_u32(t59[0], x33[0])]);
												x34 = R([vaddq_u32(x4[0], t230[0])]);
												let t231 = ix_on(t221, x34);
												let t232 = ld_u64(x3 as *const u8, t231, 1);
												let t233 = lt64(x30, t232);
												let t234: R<1> = R([vandq_u32(t221[0], t233[0])]);
												{
													let t235 = words1(x34);
													stj_u64(t234, x30, |j| (x3 as *mut u8).add(t235[j] as usize * 1));
													let t236: R<1> = R([vaddq_u32(x34[0], t65[0])]);
													let t237 = words1(t236);
													stj_u64(t234, x31, |j| (x3 as *mut u8).add(t237[j] as usize * 1));
													let t238: R<1> = R([vaddq_u32(x34[0], t70[0])]);
													let t239 = words1(t238);
													stj_u64(t234, x32, |j| (x3 as *mut u8).add(t239[j] as usize * 1));
													let t240 = splat(x26.wrapping_shl(16u32 as u32));
													let t241: R<1> = R([vorrq_u32(x14[0], t240[0])]);
													let t242: R<1> = R([vaddq_u32(x4[0], t73[0])]);
													let t243: R<1> = R([vmulq_u32(t75[0], x33[0])]);
													let t244: R<1> = R([vaddq_u32(t242[0], t243[0])]);
													let t245 = words1(t244);
													stj_u32(t234, t241, |j| (x3 as *mut u8).add(t245[j] as usize * 1));
												}
											}
										}
									}
								}
							}
							let t246: R<1> = R([vandq_u32(t153[0], live[0])]);
							let t247 = x26;
							x26 = x26.wrapping_add(1u32);
							t153 = R([vandq_u32(t153[0], live[0])]);
						}
					}
					let t248: R<1> = R([vandq_u32(t80[0], live[0])]);
					let t249 = x14;
					x14 = R([vsubq_u32(x14[0], t248[0])]);
					t80 = R([vandq_u32(t80[0], live[0])]);
				}
				if any(&live) {
					x35 = R([vsubq_u32(x8[0], t36[0])]);
					let t250: R<1> = R([vmulq_u32(t59[0], x35[0])]);
					let t251: R<1> = R([vaddq_u32(x4[0], t250[0])]);
					let t252 = ix_on(live, t251);
					let t253 = ld_u64(x3 as *const u8, t252, 1);
					let t254 = eq64(t253, splat64(18446744073709551615u64));
					let t255: R<1> = R([vandq_u32(live[0], t254[0])]);
					{
						let t256 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(t255[0], t256[0], res[0])]);
						live = R([vbicq_u32(live[0], t255[0])]);
					}
					if any(&live) {
						x36 = R([vbslq_u32(live[0], t0[0], x36[0])]);
						x37 = R([vbslq_u32(live[0], x35[0], x37[0])]);
						let mut t257 = live;
						loop {
							let t258 = bits(&t257);
							if t258.count_ones() <= 2 {
								let mut t259 = t258;
								while t259 != 0 {
									let j = t259.trailing_zeros() as usize;
									t259 &= t259 - 1;
									let t260 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
									let mut x4_j: u32 = t260[j];
									let t261 = core::mem::transmute::<R<1>, [u32; 8]>(x36);
									let mut x36_j: u32 = t261[j];
									let t262 = core::mem::transmute::<R<1>, [u32; 8]>(x37);
									let mut x37_j: u32 = t262[j];
									loop {
										if !((x3.wrapping_add((x4_j.wrapping_add(98304u32).wrapping_add(4u32.wrapping_mul(x37_j)) as u64) as usize) as *const u32).read_unaligned() != 4294967295u32) { break; }
										let t263 = x36_j;
										x36_j = x36_j.wrapping_add(1u32);
										x37_j = (x3.wrapping_add((x4_j.wrapping_add(98304u32).wrapping_add(4u32.wrapping_mul(x37_j)) as u64) as usize) as *const u32).read_unaligned() & 65535u32;
									}
									let mut t264 = words1(x36);
									t264[j] = x36_j as u32;
									x36 = regs1(t264);
									let mut t265 = words1(x37);
									t265[j] = x37_j as u32;
									x37 = regs1(t265);
								}
								break;
							}
							let t266: R<1> = R([vaddq_u32(x4[0], t73[0])]);
							let t267: R<1> = R([vmulq_u32(t75[0], x37[0])]);
							let t268: R<1> = R([vaddq_u32(t266[0], t267[0])]);
							let t269 = ix_on(t257, t268);
							let t270 = ld_u32(x3 as *const u8, t269, 1);
							let t271: R<1> = R([vcneq_u32(t270[0], t78[0])]);
							t257 = R([vandq_u32(t257[0], t271[0])]);
							if !any(&t257) { break; }
							let t272 = x36;
							x36 = R([vsubq_u32(x36[0], t257[0])]);
							let t273: R<1> = R([vandq_u32(t257[0], live[0])]);
							if any(&t273) {
								let t274: R<1> = R([vaddq_u32(x4[0], t73[0])]);
								let t275: R<1> = R([vmulq_u32(t75[0], x37[0])]);
								let t276: R<1> = R([vaddq_u32(t274[0], t275[0])]);
								let t277 = ix_on(t273, t276);
								let t278 = ld_u32(x3 as *const u8, t277, 1);
								let t279 = splat(65535u32);
								x37 = R([vandq_u32(t278[0], t279[0])]);
							}
						}
						x38 = R(core::array::from_fn(|r| vbslq_u32(live[0], t46[r], x38[r])));
						x39 = R([vbslq_u32(live[0], x36[0], x39[0])]);
						x40 = R([vbslq_u32(live[0], x35[0], x40[0])]);
						let mut t280 = live;
						loop {
							let t281: R<1> = R([vaddq_u32(x4[0], t73[0])]);
							let t282: R<1> = R([vmulq_u32(t75[0], x40[0])]);
							let t283: R<1> = R([vaddq_u32(t281[0], t282[0])]);
							let t284 = ix_on(t280, t283);
							let t285 = ld_u32(x3 as *const u8, t284, 1);
							let t286: R<1> = R([vcneq_u32(t285[0], t78[0])]);
							t280 = R([vandq_u32(t280[0], t286[0])]);
							if !any(&t280) { break; }
							let t287 = splat(114688u32);
							let t288: R<1> = R([vaddq_u32(x4[0], t287[0])]);
							let t289: R<1> = R([vaddq_u32(x4[0], t73[0])]);
							let t290: R<1> = R([vmulq_u32(t75[0], x40[0])]);
							let t291: R<1> = R([vaddq_u32(t289[0], t290[0])]);
							let t292 = ix_on(t280, t291);
							let t293 = ld_u32(x3 as *const u8, t292, 1);
							let t294: R<1> = R([vshlq_u32(t293[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
							let t295: R<1> = R([vaddq_u32(t288[0], t294[0])]);
							let t296 = ix_on(t280, t295);
							x41 = ld_u8(x3 as *const u8, t296, 1);
							let t297: R<1> = R([vsubq_u32(x39[0], t36[0])]);
							let t298 = x39;
							x39 = t297;
							let t299: R<1> = R([vandq_u32(x41[0], vdupq_n_u32(255))]);
							let t300 = iota(x1i);
							let t301 = ix_on(t280, t300);
							let t302 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t301, 64);
							let t303: R<1> = R([vaddq_u32(t302[0], t59[0])]);
							let t304: R<1> = R([vaddq_u32(t303[0], x39[0])]);
							let t305 = words1(t304);
							stj_u8(t280, t299, |j| (x5 as *mut u8).add(t305[j] as usize * 1));
							let t306: R<1> = R([x41[0]]);
							let t307 = shlv64(splat64(1u64), t306);
							let t308 = x38 | t307;
							x38 = R(core::array::from_fn(|r| vbslq_u32(t280[0], t308[r], x38[r])));
							let t309: R<1> = R([vandq_u32(t280[0], live[0])]);
							if any(&t309) {
								let t310: R<1> = R([vaddq_u32(x4[0], t73[0])]);
								let t311: R<1> = R([vmulq_u32(t75[0], x40[0])]);
								let t312: R<1> = R([vaddq_u32(t310[0], t311[0])]);
								let t313 = ix_on(t309, t312);
								let t314 = ld_u32(x3 as *const u8, t313, 1);
								let t315 = splat(65535u32);
								x40 = R([vandq_u32(t314[0], t315[0])]);
							}
						}
						x42 = R([vbslq_u32(live[0], x36[0], x42[0])]);
						x43 = 0u32;
						loop {
							if !(x43 < 64u32) { break; }
							let t316 = shr64(x38, (x43 as u64) as u32);
							let t317: R<1> = R([vandq_u32(t316[0], t36[0])]);
							let t318 = eq64(cat_w(t317, Z1), splat64(0u64));
							let t319: R<1> = R([vandq_u32(live[0], t318[0])]);
							if any(&t319) {
								let t320 = iota(x1i);
								let t321 = ix_on(t319, t320);
								let t322 = ld_u32(x1b.wrapping_add(56u64 as usize) as *const u8, t321, 64);
								let t323: R<1> = R([vaddq_u32(t322[0], t59[0])]);
								let t324: R<1> = R([vaddq_u32(t323[0], x42[0])]);
								let t325 = splat((x43 as u8) as u32);
								let t326 = words1(t324);
								stj_u8(t319, t325, |j| (x5 as *mut u8).add(t326[j] as usize * 1));
								let t327 = x42;
								x42 = R([vsubq_u32(x42[0], t319[0])]);
							}
							let t328 = x43;
							x43 = x43.wrapping_add(1u32);
						}
						let t329 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
						res = R([vbslq_u32(live[0], t329[0], res[0])]);
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `wv_px_code`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic58fd18bbabcca99(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32, x3: u32, x4: u32) -> R<1> {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let [mut x7, mut x8] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	let t0 = i15fcd1a59d87bbe6(l, lid0, live, x0, x3);
	x5 = iefafc038501827ae(l, lid0, live, x0, t0, x4);
	x6 = ic848a1b9e59e9e96(l, lid0, live, x0, x5);
	let t1 = i094ffa6fb960e195(l, lid0, live, x6);
	let mut t2: bool = t1;
	if !t2 {
		let t3 = i2eefbc2c77567abc(l, lid0, live, x0, x5);
		t2 = t3 != 255u32;
	}
	let mut t4: bool = t2;
	if !t4 {
		t4 = x6 == 7u32;
	}
	let mut t5: bool = t4;
	if !t5 {
		t5 = x6 == 5u32;
	}
	let mut t6: bool = t5;
	if !t6 {
		let t7 = if7097213ed0d2a53(l, lid0, live, x0, x5);
		t6 = t7 == 2u32;
	}
	if t6 {
		res = Z1;
		return res;
	}
	let t8 = i45f0b33370fd0a0b(l, lid0, live, x0, x5);
	x7 = i0eef5517b0747716(l, lid0, live, x1, t8);
	let t9 = splat(4294967295u32);
	let t10: R<1> = R([vceqq_u32(x7[0], t9[0])]);
	let t11: R<1> = R([vandq_u32(live[0], t10[0])]);
	{
		let t12 = Z1;
		res = R([vbslq_u32(t11[0], t12[0], res[0])]);
		live = R([vbicq_u32(live[0], t11[0])]);
	}
	if any(&live) {
		let t13: R<1>;
		let t14 = bits(&live);
		if t14.count_ones() <= 2 {
			let t15 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
			let mut t16 = [0u32; 8];
			let mut t17 = t14;
			while t17 != 0 {
				let j = t17.trailing_zeros() as usize;
				t17 &= t17 - 1;
				let t18 = i096e30986a79374c(l, lid0, splat(u32::MAX), x1, t15[j], 4u32);
				t16[j] = t18;
			}
			t13 = core::mem::transmute::<[u32; 8], R<1>>(t16);
		} else {
			let t19 = splat64(x1 as usize as u64);
			t13 = i5fc9e3d704c246fd(l, lid0, live, t19, x7, 4u32);
		}
		x8 = t13;
		let t20: R<1> = R([vceqq_u32(x8[0], t9[0])]);
		let t21: R<1> = R([vshlq_u32(x8[0], vdupq_n_s32(-3))]);
		let t22 = splat(x2);
		let t23: R<1> = R([vcneq_u32(t21[0], t22[0])]);
		let t24: R<1> = R([vorrq_u32(t20[0], t23[0])]);
		let t25: R<1> = R([vbicq_u32(live[0], t24[0])]);
		let mut t26: R<1> = t24;
		if any(&t25) {
			let t27: R<1>;
			let t28 = bits(&t25);
			if t28.count_ones() <= 2 {
				let t29 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
				let mut t30 = [0u32; 8];
				let mut t31 = t28;
				while t31 != 0 {
					let j = t31.trailing_zeros() as usize;
					t31 &= t31 - 1;
					let t32 = i793a484afe7d18bd(l, lid0, splat(u32::MAX), x1, t29[j]);
					t30[j] = if t32 { u32::MAX } else { 0 };
				}
				t27 = core::mem::transmute::<[u32; 8], R<1>>(t30);
			} else {
				let t33 = splat64(x1 as usize as u64);
				t27 = i34384edc517d1117(l, lid0, t25, t33, x8);
			}
			let t34: R<1> = R([vmvnq_u32(t27[0])]);
			t26 = R([vbslq_u32(t25[0], t34[0], t26[0])]);
		}
		let t35: R<1> = R([vandq_u32(live[0], t26[0])]);
		{
			let t36 = Z1;
			res = R([vbslq_u32(t35[0], t36[0], res[0])]);
			live = R([vbicq_u32(live[0], t35[0])]);
		}
		if any(&live) {
			let t37: R<1> = R([vandq_u32(x8[0], vdupq_n_u32(7u32))]);
			let t38: R<1>;
			let t39 = bits(&live);
			if t39.count_ones() <= 2 {
				let mut t40 = [0u32; 8];
				let mut t41 = t39;
				while t41 != 0 {
					let j = t41.trailing_zeros() as usize;
					t41 &= t41 - 1;
					let t42 = id0b07d7c33c54756(l, lid0, splat(u32::MAX), x0, x5);
					t40[j] = vgetq_lane_u32::<0>(t42[0]);
				}
				t38 = core::mem::transmute::<[u32; 8], R<1>>(t40);
			} else {
				t38 = id0b07d7c33c54756(l, lid0, live, x0, x5);
			}
			let t43: R<1> = R([vshlq_u32(t38[0], vdupq_n_s32((8u32 & 31) as i32))]);
			let t44: R<1> = R([vorrq_u32(t37[0], t43[0])]);
			let t45 = splat(1u32);
			let t46: R<1> = R([vaddq_u32(t44[0], t45[0])]);
			res = R([vbslq_u32(live[0], t46[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `phase_ixplace`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic59d194876c7ff52(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: R<1>, x4: u32) {
	let [mut x5, mut x6, mut x7, mut x8, mut x9] = [Z1; 5];
	let mut live = k;
	if !any(&live) { return; }
	let t0 = iota(x2i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t1, 312);
	let t3 = iota(x4);
	let mut t4x = [0u32; 8];
	let mut t4y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t4x.as_mut_ptr().add(8 * r), t3[r]); vst1q_u32(t4y.as_mut_ptr().add(8 * r), t2[r]); }
	for j in 0..8 { t4x[j] = (t4x[j] as u32).checked_div(t4y[j] as u32).unwrap_or(0) as u32; }
	x5 = R([vld1q_u32(t4x.as_ptr().add(0))]);
	let t5 = ix_on(live, t0);
	let t6 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t5, 312);
	let mut t7x = [0u32; 8];
	let mut t7y = [0u32; 8];
	for r in 0..1 { vst1q_u32(t7x.as_mut_ptr().add(8 * r), t3[r]); vst1q_u32(t7y.as_mut_ptr().add(8 * r), t6[r]); }
	for j in 0..8 { t7x[j] = (t7x[j] as u32).checked_rem(t7y[j] as u32).unwrap_or(0) as u32; }
	x6 = R([vld1q_u32(t7x.as_ptr().add(0))]);
	let t8 = ix_on(live, t0);
	let t9 = ld_u32(x2b as *const u8, t8, 312);
	let t10: R<1> = R([vcgeq_u32(x5[0], t9[0])]);
	let t11: R<1> = R([vandq_u32(live[0], t10[0])]);
	{
		live = R([vbicq_u32(live[0], t11[0])]);
	}
	if any(&live) {
		x7 = i8f44aee08e46e8f5(l, lid0, live, x0, x2b, x2i, x5);
		let t12 = iota(x1i);
		let t13 = ix_on(live, t12);
		let t14 = ld_u64(x1b as *const u8, t13, 104);
		let t15: R<1> = R([vmlaq_u32(vdupq_n_u32(x4.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
		let t16: R<1> = R([vaddq_u32(x3[0], t15[0])]);
		let t17: R<1> = R([t16[0]]);
		let t18 = t14 + cat_w(t17, Z1);
		x8 = lda_u32(t18, live);
		let t19 = ix_on(live, t0);
		let t20 = ld_u32(x2b.wrapping_add(4u64 as usize) as *const u8, t19, 312);
		let t21: R<1> = R([vcgeq_u32(x5[0], t20[0])]);
		let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
		if any(&t22) {
			let t23 = ix_on(t22, t0);
			let t24 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t23, 312);
			let mut t25x = [0u32; 8];
			let mut t25y = [0u32; 8];
			for r in 0..1 { vst1q_u32(t25x.as_mut_ptr().add(8 * r), x8[r]); vst1q_u32(t25y.as_mut_ptr().add(8 * r), t24[r]); }
			for j in 0..8 { t25x[j] = (t25x[j] as u32).checked_rem(t25y[j] as u32).unwrap_or(0) as u32; }
			x9 = R([vld1q_u32(t25x.as_ptr().add(0))]);
			let t26 = ix_on(t22, t0);
			let t27 = ld_u32(x2b.wrapping_add(224u64 as usize) as *const u8, t26, 312);
			let t28: R<1> = R([vaddq_u32(t27[0], x9[0])]);
			let t29 = splat(40u32);
			let t30: R<1> = R([vaddq_u32(x7[0], t29[0])]);
			let t31: R<1>;
			let t32 = bits(&t22);
			if t32.count_ones() <= 2 {
				let t33 = core::mem::transmute::<R<1>, [u32; 8]>(t30);
				let mut t34 = [0u32; 8];
				let mut t35 = t32;
				while t35 != 0 {
					let j = t35.trailing_zeros() as usize;
					t35 &= t35 - 1;
					let t36 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x0, t33[j], 4u32);
					t34[j] = t36;
				}
				t31 = core::mem::transmute::<[u32; 8], R<1>>(t34);
			} else {
				let t37 = splat64(x0 as usize as u64);
				t31 = i9b1c3f4b861184ea(l, lid0, t22, t37, t30, 4u32);
			}
			let t38 = splat(4u32);
			let t39: R<1> = R([vmulq_u32(t38[0], x6[0])]);
			let t40: R<1> = R([vaddq_u32(t31[0], t39[0])]);
			let t41 = words1(t40);
			stj_u32(t22, t28, |j| (x0 as *mut u8).add(t41[j] as usize * 1));
			let t42 = splat(72u32);
			let t43: R<1> = R([vaddq_u32(x7[0], t42[0])]);
			let t44: R<1>;
			let t45 = bits(&t22);
			if t45.count_ones() <= 2 {
				let t46 = core::mem::transmute::<R<1>, [u32; 8]>(t43);
				let mut t47 = [0u32; 8];
				let mut t48 = t45;
				while t48 != 0 {
					let j = t48.trailing_zeros() as usize;
					t48 &= t48 - 1;
					let t49 = i6cd9c82ced3f1e84(l, lid0, splat(u32::MAX), x0, t46[j]);
					t47[j] = t49;
				}
				t44 = core::mem::transmute::<[u32; 8], R<1>>(t47);
			} else {
				let t50 = splat64(x0 as usize as u64);
				t44 = ia794f45399d118eb(l, lid0, t22, t50, t43);
			}
			let t51 = Z1;
			let t52: R<1> = R([vcneq_u32(t44[0], t51[0])]);
			let t53: R<1> = R([vandq_u32(t22[0], t52[0])]);
			if any(&t53) {
				let t54: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(312))]);
				let t55: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(312))]);
				let t56 = cat_w(lo(t54), lo(t55));
				let t57 = splat64(x2b.wrapping_add(56u64 as usize) as usize as u64) + t56;
				let t58 = cat_w(lo(t57), hi(t57));
				let t59: R<1> = R([vshlq_n_u32::<5>(x5[0])]);
				let t60: R<1> = R([vshrq_n_u32::<27>(x5[0])]);
				let t61 = cat_w(t59, t60);
				let t62 = t58 + t61;
				let t63: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(312))]);
				let t64: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(312))]);
				let t65 = cat_w(lo(t63), lo(t64));
				let t66 = splat64(x2b.wrapping_add(16u64 as usize) as usize as u64) + t65;
				let t67 = cat_w(lo(t66), hi(t66));
				let t68: R<1> = R([vshlq_n_u32::<2>(x5[0])]);
				let t69: R<1> = R([vshrq_n_u32::<30>(x5[0])]);
				let t70 = cat_w(t68, t69);
				let t71 = t67 + t70;
				let t72 = lda_u32(t71, t53);
				let t73 = i618943ff97541d33(l, lid0, t53, x2b.wrapping_add(232u64 as usize), x2i, x9, t62, t72);
				let t74: R<1> = R([vandq_u32(t73[0], vdupq_n_u32(255))]);
				let t75: R<1> = R([vaddq_u32(x7[0], t42[0])]);
				let t76: R<1>;
				let t77 = bits(&t53);
				if t77.count_ones() <= 2 {
					let t78 = core::mem::transmute::<R<1>, [u32; 8]>(t75);
					let mut t79 = [0u32; 8];
					let mut t80 = t77;
					while t80 != 0 {
						let j = t80.trailing_zeros() as usize;
						t80 &= t80 - 1;
						let t81 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x0, t78[j], 1u32);
						t79[j] = t81;
					}
					t76 = core::mem::transmute::<[u32; 8], R<1>>(t79);
				} else {
					let t82 = splat64(x0 as usize as u64);
					t76 = i9b1c3f4b861184ea(l, lid0, t53, t82, t75, 1u32);
				}
				let t83: R<1> = R([t76[0]]);
				let t84 = splat64(x0 as usize as u64) + cat_w(t83, Z1);
				let t85 = cat_w(lo(t84), hi(t84));
				let t86: R<1> = R([x6[0]]);
				let t87 = t85 + cat_w(t86, Z1);
				sta_u8(t87, t53, t74);
			}
			let t88 = splat(56u32);
			let t89: R<1> = R([vaddq_u32(x7[0], t88[0])]);
			let t90: R<1>;
			let t91 = bits(&t22);
			if t91.count_ones() <= 2 {
				let t92 = core::mem::transmute::<R<1>, [u32; 8]>(t89);
				let mut t93 = [0u32; 8];
				let mut t94 = t91;
				while t94 != 0 {
					let j = t94.trailing_zeros() as usize;
					t94 &= t94 - 1;
					let t95 = i6cd9c82ced3f1e84(l, lid0, splat(u32::MAX), x0, t92[j]);
					t93[j] = t95;
				}
				t90 = core::mem::transmute::<[u32; 8], R<1>>(t93);
			} else {
				let t96 = splat64(x0 as usize as u64);
				t90 = ia794f45399d118eb(l, lid0, t22, t96, t89);
			}
			let t97: R<1> = R([vcneq_u32(t90[0], t51[0])]);
			let t98: R<1> = R([vandq_u32(x6[0], vdupq_n_u32(63u32))]);
			let t99: R<1> = R([vceqq_u32(t98[0], t51[0])]);
			let t100: R<1> = R([vandq_u32(t97[0], t99[0])]);
			let t101: R<1> = R([vandq_u32(t22[0], t100[0])]);
			if any(&t101) {
				let t102: R<1> = R([vmulq_u32(t0[0], vdupq_n_u32(312))]);
				let t103: R<1> = R([vmulhiq_u32(t0[0], vdupq_n_u32(312))]);
				let t104 = cat_w(lo(t102), lo(t103));
				let t105 = splat64(x2b.wrapping_add(56u64 as usize) as usize as u64) + t104;
				let t106 = cat_w(lo(t105), hi(t105));
				let t107: R<1> = R([vshlq_n_u32::<5>(x5[0])]);
				let t108: R<1> = R([vshrq_n_u32::<27>(x5[0])]);
				let t109 = cat_w(t107, t108);
				let t110 = t106 + t109;
				let t111 = t110 + splat64(0u64.wrapping_mul(4u64));
				let t112 = lda_u32(t111, t101);
				let t113 = ie539951eba46bfff(l, lid0, t101, x2b.wrapping_add(232u64 as usize), x2i, x9, t112);
				let t114: R<1> = R([vaddq_u32(x7[0], t88[0])]);
				let t115: R<1>;
				let t116 = bits(&t101);
				if t116.count_ones() <= 2 {
					let t117 = core::mem::transmute::<R<1>, [u32; 8]>(t114);
					let mut t118 = [0u32; 8];
					let mut t119 = t116;
					while t119 != 0 {
						let j = t119.trailing_zeros() as usize;
						t119 &= t119 - 1;
						let t120 = idbd574e8f70b9cd0(l, lid0, splat(u32::MAX), x0, t117[j], 8u32);
						t118[j] = t120;
					}
					t115 = core::mem::transmute::<[u32; 8], R<1>>(t118);
				} else {
					let t121 = splat64(x0 as usize as u64);
					t115 = i9b1c3f4b861184ea(l, lid0, t101, t121, t114, 8u32);
				}
				let t122: R<1> = R([vshlq_u32(x6[0], vdupq_n_s32(-6))]);
				let t123 = splat(8u32);
				let t124: R<1> = R([vmulq_u32(t123[0], t122[0])]);
				let t125: R<1> = R([vaddq_u32(t115[0], t124[0])]);
				let t126 = words1(t125);
				stj_u64(t101, t113, |j| (x0 as *mut u8).add(t126[j] as usize * 1));
			}
			live = R([vbicq_u32(live[0], t22[0])]);
		}
		if any(&live) {
			let t127 = i72ab192a562ec65d(l, lid0, live, x0, x2b, x2i, x5);
			let t128: R<1> = R([vandq_u32(live[0], t127[0])]);
			{
				live = R([vbicq_u32(live[0], t128[0])]);
			}
			if any(&live) {
				let t129 = ix_on(live, t0);
				let t130 = ld_u32(x2b.wrapping_add(224u64 as usize) as *const u8, t129, 312);
				let t131 = ix_on(live, t0);
				let t132 = ld_u32(x2b.wrapping_add(220u64 as usize) as *const u8, t131, 312);
				let mut t133x = [0u32; 8];
				let mut t133y = [0u32; 8];
				for r in 0..1 { vst1q_u32(t133x.as_mut_ptr().add(8 * r), x8[r]); vst1q_u32(t133y.as_mut_ptr().add(8 * r), t132[r]); }
				for j in 0..8 { t133x[j] = (t133x[j] as u32).checked_rem(t133y[j] as u32).unwrap_or(0) as u32; }
				let t134: R<1> = R([vld1q_u32(t133x.as_ptr().add(0))]);
				let t135: R<1> = R([vaddq_u32(t130[0], t134[0])]);
				let t136 = splat(40u32);
				let t137: R<1> = R([vaddq_u32(x7[0], t136[0])]);
				let t138 = splat64(x0 as usize as u64);
				let t139 = i9b1c3f4b861184ea(l, lid0, live, t138, t137, 4u32);
				let t140 = splat(4u32);
				let t141: R<1> = R([vmulq_u32(t140[0], x6[0])]);
				let t142: R<1> = R([vaddq_u32(t139[0], t141[0])]);
				let t143 = words1(t142);
				stj_u32(live, t135, |j| (x0 as *mut u8).add(t143[j] as usize * 1));
				let t144 = ix_on(live, t12);
				let t145 = ld_u64(x1b as *const u8, t144, 104);
				let t146 = ix_on(live, t12);
				let t147 = ld_u32(x1b.wrapping_add(20u64 as usize) as *const u8, t146, 104);
				let t148 = splat(8u32);
				let t149: R<1> = R([vmulq_u32(t148[0], x8[0])]);
				let t150: R<1> = R([vaddq_u32(t147[0], t149[0])]);
				let t151: R<1> = R([t150[0]]);
				let t152 = t145 + cat_w(t151, Z1);
				let t153 = lda_u64(t152, live);
				let t154 = shr64(t153, 32u64 as u32);
				let t155: R<1> = R([t154[0]]);
				let t156 = splat(!1u32);
				let t157: R<1> = R([vandq_u32(t155[0], t156[0])]);
				let t158 = splat(48u32);
				let t159: R<1> = R([vaddq_u32(x7[0], t158[0])]);
				let t160 = splat64(x0 as usize as u64);
				let t161 = i9b1c3f4b861184ea(l, lid0, live, t160, t159, 4u32);
				let t162: R<1> = R([vmulq_u32(t140[0], x6[0])]);
				let t163: R<1> = R([vaddq_u32(t161[0], t162[0])]);
				let t164 = words1(t163);
				stj_u32(live, t157, |j| (x0 as *mut u8).add(t164[j] as usize * 1));
			}
		}
	}
}

/// `layer_kills`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5af1c098e64a06c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<1>) -> R<1> {
    let a0: *const u8 = (x0.wrapping_add(16usize) as *const *const u8).read_unaligned();
    let a1: *const u8 = (x0.wrapping_add(8usize) as *const *const u8).read_unaligned();
    let a2: *const u8 = (x0.wrapping_add(72usize) as *const *const u8).read_unaligned();
	let [mut x3, mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 6];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i30ce89e133ba0158(l, lid0, live, x0, x1);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vceqq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	{
		let t3 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t4: R<1>;
		let t5 = bits(&live);
		if t5.count_ones() <= 2 {
			let mut t6 = [0u32; 8];
			let mut t7 = t5;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = ie713fe6cb41d6eb5(l, lid0, splat(u32::MAX), a0);
				t6[j] = t8;
			}
			t4 = core::mem::transmute::<[u32; 8], R<1>>(t6);
		} else {
			let t9 = ie713fe6cb41d6eb5(l, lid0, live, a0);
			t4 = splat(t9);
		}
		let t10: R<2>;
		let t11 = bits(&live);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), a1, t12[j], 5u32);
				t13[j] = vgetq_lane_u32::<0>(t15[0]);
				t13[8 + j] = vgetq_lane_u32::<0>(t15[1]);
			}
			t10 = core::mem::transmute::<[u32; 16], R<2>>(t13);
		} else {
			let t16 = splat64(a1 as usize as u64);
			let t17 = splat(5u32);
			t10 = i8662c43f4e55a1aa(l, lid0, live, t16, x3, t17);
		}
		let t18: R<1> = R([t10[0]]);
		x4 = R([vaddq_u32(t4[0], t18[0])]);
		let t19: R<2>;
		let t20 = bits(&live);
		if t20.count_ones() <= 2 {
			let t21 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t22 = [0u32; 16];
			let mut t23 = t20;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), a1, t21[j], 3u32);
				t22[j] = vgetq_lane_u32::<0>(t24[0]);
				t22[8 + j] = vgetq_lane_u32::<0>(t24[1]);
			}
			t19 = core::mem::transmute::<[u32; 16], R<2>>(t22);
		} else {
			let t25 = splat64(a1 as usize as u64);
			let t26 = splat(3u32);
			t19 = i8662c43f4e55a1aa(l, lid0, live, t25, x3, t26);
		}
		x5 = R([t19[0]]);
		x6 = x4;
		x7 = R([vaddq_u32(x4[0], x5[0])]);
		let mut t27 = live;
		loop {
			let t28: R<1> = R([vcltq_u32(x6[0], x7[0])]);
			t27 = R([vandq_u32(t27[0], t28[0])]);
			if !any(&t27) { break; }
			let t29: R<1> = R([vaddq_u32(x6[0], x7[0])]);
			x8 = R([vshlq_u32(t29[0], vdupq_n_s32(-1))]);
			i1f5086f597907bbb(l, lid0, t27, a2, 1u32);
			let t30: R<2>;
			let t31 = bits(&t27);
			if t31.count_ones() <= 2 {
				let t32 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
				let mut t33 = [0u32; 16];
				let mut t34 = t31;
				while t34 != 0 {
					let j = t34.trailing_zeros() as usize;
					t34 &= t34 - 1;
					let t35 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), a0, t32[j], 1u32);
					t33[j] = vgetq_lane_u32::<0>(t35[0]);
					t33[8 + j] = vgetq_lane_u32::<0>(t35[1]);
				}
				t30 = core::mem::transmute::<[u32; 16], R<2>>(t33);
			} else {
				let t36 = splat64(a0 as usize as u64);
				let t37 = splat(1u32);
				t30 = i8662c43f4e55a1aa(l, lid0, t27, t36, x8, t37);
			}
			let t38: R<1> = R([t30[0]]);
			let t39: R<1> = R([vcltq_u32(t38[0], x2[0])]);
			let t40: R<1> = R([vandq_u32(t27[0], t39[0])]);
			{
				let t41 = splat(1u32);
				let t42: R<1> = R([vaddq_u32(x8[0], t41[0])]);
				x6 = R([vbslq_u32(t40[0], t42[0], x6[0])]);
			}
			let t43: R<1> = R([vbicq_u32(t27[0], t39[0])]);
			{
				x7 = R([vbslq_u32(t43[0], x8[0], x7[0])]);
			}
		}
		let t44: R<1> = R([vaddq_u32(x4[0], x5[0])]);
		let t45: R<1> = R([vcltq_u32(x6[0], t44[0])]);
		let t46: R<1> = R([vandq_u32(live[0], t45[0])]);
		let mut t47: R<1> = t45;
		if any(&t46) {
			let t48: R<2>;
			let t49 = bits(&t46);
			if t49.count_ones() <= 2 {
				let t50 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut t51 = [0u32; 16];
				let mut t52 = t49;
				while t52 != 0 {
					let j = t52.trailing_zeros() as usize;
					t52 &= t52 - 1;
					let t53 = i3a417d984f1399d3(l, lid0, splat(u32::MAX), a0, t50[j], 1u32);
					t51[j] = vgetq_lane_u32::<0>(t53[0]);
					t51[8 + j] = vgetq_lane_u32::<0>(t53[1]);
				}
				t48 = core::mem::transmute::<[u32; 16], R<2>>(t51);
			} else {
				let t54 = splat64(a0 as usize as u64);
				let t55 = splat(1u32);
				t48 = i8662c43f4e55a1aa(l, lid0, t46, t54, x6, t55);
			}
			let t56: R<1> = R([t48[0]]);
			let t57: R<1> = R([vceqq_u32(t56[0], x2[0])]);
			t47 = R([vbslq_u32(t46[0], t57[0], t47[0])]);
		}
		res = R([vbslq_u32(live[0], t47[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `plan_order_order_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5b2a7800ead58d5(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	if (((x2.wrapping_add(80usize) as *const u64).read_unaligned()) != (0u64)) {
		let t0 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(13u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		res = (t0.wrapping_add(320usize) as *const u32).read_unaligned();
		return res;
	}
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(11u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	res = (t1.wrapping_add(452usize) as *const u32).read_unaligned();
	return res;
}

/// `wv_end_rel`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5b5d6f1b3e0a733(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: *const u8, x3: u32, x4: u32) -> R<1> {
	let mut x5: u32 = 0;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = ida1ddee9d697f8f3(l, lid0, live, x2, x3, 0u32);
	x5 = (x2.wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned();
	let t1 = i40d7fc972253f69e(l, lid0, live, x0, x5);
	let t2: R<1>;
	if ((t1) == (0u32)) {
		t2 = splat(4294967295u32);
	} else {
		let t3 = iefafc038501827ae(l, lid0, live, x0, x5, x4);
		let t4 = i45f0b33370fd0a0b(l, lid0, live, x0, t3);
		t2 = i0eef5517b0747716(l, lid0, live, x1, t4);
	}
	res = t2;
	return res;
}

/// `consolidate_rowsout_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5b6b1ce5aad9de5(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ie4ffb1111e92134f(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ie4ffb1111e92134f(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `px_word`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5c4b77ac9088e54(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i0bd1cdfa0cb3bdb2(l, lid0, live, x1);
	res = (x0.wrapping_add((t0.wrapping_add(4u32).wrapping_add(4u32.wrapping_mul(5u32.wrapping_mul(x2).wrapping_add(x3))) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `st_adds`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5dbd219deeb38f0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `sk_vput`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5de1b2bef998174(l: &Launch, lid0: u32, x0: *const u8, mut x1: u32, mut x2: u64) -> u32 {
	let mut live = splat(u32::MAX);
	let mut res: u32 = 0;
	loop {
		if !(x2 >= 128u64) { break; }
		let t0 = x1;
		x1 = x1.wrapping_add(1u32);
		(x0.wrapping_add((t0 as u64) as usize) as *mut u8).write_unaligned((x2 | 128u64) as u8);
		x2 = x2.wrapping_shr(7u64 as u32);
	}
	let t1 = x1;
	x1 = x1.wrapping_add(1u32);
	(x0.wrapping_add((t1 as u64) as usize) as *mut u8).write_unaligned(x2 as u8);
	res = x1;
	return res;
}

/// `rr_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5ea95a42490b92f(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u64, x2: *const u8, x3: u64, x4: u64, x5: *const u8, x6: *const u8) -> [u8; 176] {
	let mut x7 = [0u8; 176];
	let mut live = k;
	let mut res: [u8; 176] = [0u8; 176];
	if !any(&live) { return res; }
	((x7.as_mut_ptr() as *const u8) as *mut *const u8).write_unaligned(x0.wrapping_add(x1 as usize));
	((x7.as_mut_ptr() as *const u8).wrapping_add(8usize) as *mut *const u8).write_unaligned(x2.wrapping_add(x3 as usize));
	((x7.as_mut_ptr() as *const u8).wrapping_add(16usize) as *mut *const u8).write_unaligned(x5);
	((x7.as_mut_ptr() as *const u8).wrapping_add(24usize) as *mut *const u8).write_unaligned(x6);
	((x7.as_mut_ptr() as *const u8).wrapping_add(32usize) as *mut *const u8).write_unaligned(0u64 as u64 as usize as *const u8);
	let t0: *const u8 = ((x7.as_mut_ptr() as *const u8).wrapping_add(8usize) as *const *const u8).read_unaligned();
	ife3eae1a980f51a3(l, lid0, live, t0, x4, (x7.as_mut_ptr() as *const u8).wrapping_add(40usize));
	res = ((x7.as_mut_ptr() as *const u8) as *const [u8; 176]).read_unaligned();
	return res;
}

/// `consolidate_encruns_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5ffda4af05ec9a6(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i655c724776d1b671(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i655c724776d1b671(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `rr_lang_names`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic639b04a99bb38ef(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add(332usize) as *const u32).read_unaligned();
	return res;
}

/// `ic_line`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6522407b9f492f1(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<2>) -> R<2> {
	let [mut x2, mut x3] = [Z2; 2];
	let mut live = k;
	let mut res = Z2;
	let t0: R<1> = R([x1[0]]);
	let t1: R<1> = R([x0[0]]);
	let t2: R<1> = R([t0[0]]);
	x2 = cat_w(t1, Z1) * cat_w(t2, Z1);
	let t3 = sar64(x1, 32i64 as u32);
	let t4: R<1> = R([x0[0]]);
	x3 = cat_w(t4, Z1) * t3;
	let t5 = shl64(x3, 16u64 as u32);
	let t6 = shr64(x2, 16u64 as u32);
	res = t5 + t6;
	return res;
}

/// `phase_pscan`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic652fa61e81613c7(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32, x3: u32, arg8: *const u8, arg5: *const u8) {
	let mut x6: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x7, mut x10, mut x11_0, mut x11_4] = [Z1; 4];
	let mut live = splat(u32::MAX);
	x6 = i31094903b6b44f74(l, lid0, splat(u32::MAX), x0);
	let t0 = Z1;
	x7 = t0;
	x8 = 0u32;
	loop {
		if !(x8 < x6) { break; }
		x9 = x2.wrapping_add(x8);
		let t1 = iota(x9);
		let t2 = splat(x6);
		let t3: R<1> = R([vcltq_u32(t1[0], t2[0])]);
		let mut t4 = Z1;
		let t5: R<1> = R([vmvnq_u32(t3[0])]);
		if any(&t3) {
			let t6: R<1>;
			if (4u32) == 4u32 && ((x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(52usize) as *const u32).read_unaligned())) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t3) {
				let t7 = ((x0 as *const *const u8).read_unaligned() as *const u8).add((x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(52usize) as *const u32).read_unaligned()) as usize) * 1);
				t6 = R(core::array::from_fn(|r| vld1q_u32((t7 as *const u32).add(8 * r))));
			} else {
				let mut t8 = Z1;
				if ((x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(52usize) as *const u32).read_unaligned())) as u64) + 7 * ((4u32) as u64) <= u32::MAX as u64 && all(&t3) {
					let t9 = ((x0 as *const *const u8).read_unaligned() as *const u8).add((x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(52usize) as *const u32).read_unaligned()) as usize) * 1);
					let t10 = (4u32 as usize) * 1;
					t8 = ldj_u32(|j| t9.add(j * t10) as *const u8);
				} else {
					let t11: R<1> = R([vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(52usize) as *const u32).read_unaligned())), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
					let t12 = ix_on(t3, t11);
					t8 = ld_u32((x0 as *const *const u8).read_unaligned() as *const u8, t12, 1);
				}
				t6 = t8;
			}
			t4 = R([vbslq_u32(t3[0], t6[0], t4[0])]);
		}
		{
			t4 = R([vbslq_u32(t5[0], t0[0], t4[0])]);
		}
		x10 = t4;
		let t13 = ib959f363e7329cc2(l, lid0, splat(u32::MAX), x10, x2, x3, arg8);
		let t14 = iota(0u32);
		x11_0 = ld_u32((t13.as_ptr() as *const u8) as *const u8, t14, 8);
		x11_4 = ld_u32((t13.as_ptr() as *const u8).wrapping_add(4) as *const u8, t14, 8);
		if (((x9) as u64 + 7) <= u32::MAX as u64 && ((x9) as u64) >= ((x6) as u64)) {
		} else if ((x9) as u64 + 7) < ((x6) as u64) {
			let t15: R<1> = R([vcneq_u32(x10[0], t0[0])]);
			{
				let t16: R<1> = R([vaddq_u32(x7[0], x11_0[0])]);
				let t17 = splat(4u32);
				let t18: R<1> = R([vmulq_u32(t17[0], t16[0])]);
				let t19 = splat((x0.wrapping_add(56usize) as *const u32).read_unaligned());
				let t20: R<1> = R([vaddq_u32(t19[0], t18[0])]);
				let t21 = words1(t20);
				stj_u32(t15, t1, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t21[j] as usize * 1));
			}
			let t22: R<1> = R([vaddq_u32(x7[0], x11_0[0])]);
			let t23: R<1> = R([vaddq_u32(t22[0], x10[0])]);
			let t24 = splat(1u32);
			let t25: R<1> = R([vsubq_u32(t23[0], t24[0])]);
			let t26: R<1> = R([vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(24usize) as *const u32).read_unaligned())), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t27 = words1(t26);
			stjf_u32(t25, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t27[j] as usize * 1));
		} else {
			let t28 = splat(x6);
			let t29: R<1> = R([vcltq_u32(t1[0], t28[0])]);
			let t30: R<1> = R([vandq_u32(live[0], t29[0])]);
			{
				let t31: R<1> = R([vcneq_u32(x10[0], t0[0])]);
				let t32: R<1> = R([vandq_u32(t30[0], t31[0])]);
				{
					let t33: R<1> = R([vaddq_u32(x7[0], x11_0[0])]);
					let t34 = splat(4u32);
					let t35: R<1> = R([vmulq_u32(t34[0], t33[0])]);
					let t36 = splat((x0.wrapping_add(56usize) as *const u32).read_unaligned());
					let t37: R<1> = R([vaddq_u32(t36[0], t35[0])]);
					let t38 = words1(t37);
					stj_u32(t32, t1, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t38[j] as usize * 1));
				}
				let t39: R<1> = R([vaddq_u32(x7[0], x11_0[0])]);
				let t40: R<1> = R([vaddq_u32(t39[0], x10[0])]);
				let t41 = splat(1u32);
				let t42: R<1> = R([vsubq_u32(t40[0], t41[0])]);
				let t43: R<1> = R([vmlaq_u32(vdupq_n_u32(x9.wrapping_mul(4u32).wrapping_add((x0.wrapping_add(24usize) as *const u32).read_unaligned())), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
				let t44 = words1(t43);
				stj_u32(t30, t42, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t44[j] as usize * 1));
			}
		}
		x7 = R([vaddq_u32(x7[0], x11_4[0])]);
		x8 = x8.wrapping_add(x3);
	}
	if (((x2) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x2) as u64) || ((0u32) as u64) > ((x2) as u64 + 7))) {
		return;
	} else {
		let t45 = iota(x2);
		let t46: R<1> = R([vcneq_u32(t45[0], t0[0])]);
		let t47: R<1> = R([vandq_u32(live[0], t46[0])]);
		{
			live = R([vbicq_u32(live[0], t47[0])]);
		}
		if any(&live) {
			let t48 = splat(4u32);
			let t49: R<1> = R([vmulq_u32(t48[0], x7[0])]);
			let t50 = splat((x0.wrapping_add(56usize) as *const u32).read_unaligned());
			let t51: R<1> = R([vaddq_u32(t50[0], t49[0])]);
			let t52 = splat(x6);
			let t53 = words1(t51);
			stj_u32(live, t52, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t53[j] as usize * 1));
			let t54 = bits(&live);
			if t54 != 0 {
			    let j = 31 - t54.leading_zeros() as usize;
			    ((x0 as *const *const u8).read_unaligned().wrapping_add(20usize) as *mut u32).write_unaligned(core::mem::transmute::<R<1>, [u32; 8]>(x7)[j]);
			}
			let t55: R<1>;
			let t56 = bits(&live);
			let mut t57 = [0u32; 8];
			let mut t58 = t56;
			while t58 != 0 {
				let j = t58.trailing_zeros() as usize;
				t58 &= t58 - 1;
				let t59 = ib8f6ffb1bfcd4b89(l, lid0, splat(u32::MAX), x1);
				t57[j] = t59;
			}
			t55 = core::mem::transmute::<[u32; 8], R<1>>(t57);
			let t60 = ic121fe5739a21196(l, lid0, live, x1, arg5, 1u32, t55, x7);
		}
	}
}

/// `refs_header_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic655205f4cd1e91a(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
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
		let t11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		i98c0c782d35841cc(l, lid0, live, t11, arg2.wrapping_add(0usize), 30u32);
	}
}

/// `enc_end_field`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6997628f4ae36ea(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x3 = Z2;
	let mut live = k;
	let mut res = Z1;
	let t0: R<1> = R([vshlq_n_u32::<6>(x0[0])]);
	let t1: R<1> = R([vshrq_n_u32::<26>(x0[0])]);
	let t2 = cat_w(t0, t1);
	let t3 = splat64((63u64 as usize as *const u8) as usize as u64) + t2;
	let (mut t4xl, mut t4xh, mut t4yl, mut t4yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
	vst1q_u32(t4xl.as_mut_ptr().add(0), t3[0]); vst1q_u32(t4xh.as_mut_ptr().add(0), t3[1]); vst1q_u32(t4yl.as_mut_ptr().add(0), x1[0]); vst1q_u32(t4yh.as_mut_ptr().add(0), Z);
	for j in 0..8 { let q = (((t4xh[j] as u64) << 32 | t4xl[j] as u64) as u64).checked_div(((t4yh[j] as u64) << 32 | t4yl[j] as u64) as u64).unwrap_or(0) as u64; t4xl[j] = q as u32; t4xh[j] = (q >> 32) as u32; }
	let t5: R<1> = R([vld1q_u32(t4xl.as_ptr().add(0))]);
	let t6: R<1> = R([vld1q_u32(t4xh.as_ptr().add(0))]);
	let t7 = cat_w(t5, t6);
	x3 = t7 + splat64(1u64);
	let t8: R<1> = R([x2[0]]);
	let t9 = lt64(x3, cat_w(t8, Z1));
	let mut t10 = Z1;
	let t11: R<1> = R([vandq_u32(live[0], t9[0])]);
	let t12: R<1> = R([vbicq_u32(live[0], t9[0])]);
	{
		let t13: R<1> = R([x3[0]]);
		t10 = R([vbslq_u32(t11[0], t13[0], t10[0])]);
	}
	{
		t10 = R([vbslq_u32(t12[0], x2[0], t10[0])]);
	}
	res = t10;
	return res;
}

/// `ukl_atomic_load`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6a60a85d1b7b2a5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0 as *const u32).read_unaligned();
	return res;
}

/// `sk_byte`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6e841ff9eba1675(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t1, 24);
	let t3 = ix_on(live, t0);
	let t4 = ld_u32(x0b.wrapping_add(12u64 as usize) as *const u8, t3, 24);
	let t5: R<1> = R([vcgeq_u32(t2[0], t4[0])]);
	let t6: R<1> = R([vandq_u32(live[0], t5[0])]);
	if any(&t6) {
		let t7 = splat(if 0i32 != 0 { 1 } else { 0 });
		let t8 = words1(t0);
		stj_u8(t6, t7, |j| (x0b.wrapping_add(16u64 as usize) as *mut u8).add(t8[j] as usize * 24));
		let t9 = splat(0u8 as u32);
		res = R([vbslq_u32(t6[0], t9[0], res[0])]);
		live = R([vbicq_u32(live[0], t6[0])]);
	}
	if any(&live) {
		let t10 = ix_on(live, t0);
		let t11 = ld_u64(x0b as *const u8, t10, 24);
		let t12 = ix_on(live, t0);
		let t13 = ld_u32(x0b.wrapping_add(8u64 as usize) as *const u8, t12, 24);
		let t14 = t13;
		let t15 = splat(1u32);
		let t16: R<1> = R([vaddq_u32(t13[0], t15[0])]);
		let t17 = words1(t0);
		stj_u32(live, t16, |j| (x0b.wrapping_add(8u64 as usize) as *mut u8).add(t17[j] as usize * 24));
		let t18: R<1> = R([t14[0]]);
		let t19 = t11 + cat_w(t18, Z1);
		let t20 = lda_u8(t19, live);
		res = R([vbslq_u32(live[0], t20[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `replace_rows_replace_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6ea27bba525dfd1(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
    let a0: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a2: u32 = (x3 as *const u32).read_unaligned();
	let mut x11: u32 = 0;
	let mut x12: u32 = 0;
	let mut x13: u32 = 0;
	let mut x14: bool = false;
	let mut x15_0: u32 = 0;
	let mut x15_4: u32 = 0;
	let mut x15_8: u64 = 0;
	let mut x15_16: u32 = 0;
	let mut x15_20: u32 = 0;
	let mut x15_24: u32 = 0;
	let mut x15_28: u32 = 0;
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
	x15_0 = (arg2 as *const u32).read_unaligned();
	x15_4 = (arg2.wrapping_add(4) as *const u32).read_unaligned();
	x15_8 = (arg2.wrapping_add(8) as *const u64).read_unaligned();
	x15_16 = (arg2.wrapping_add(16) as *const u32).read_unaligned();
	x15_20 = (arg2.wrapping_add(20) as *const u32).read_unaligned();
	x15_24 = (arg2.wrapping_add(24) as *const u32).read_unaligned();
	x15_28 = (arg2.wrapping_add(28) as *const u32).read_unaligned();
	let mut t15 = [0u8; 32];
	(t15.as_mut_ptr().add(0) as *mut u32).write_unaligned(x15_0);
	(t15.as_mut_ptr().add(4) as *mut u32).write_unaligned(x15_4);
	(t15.as_mut_ptr().add(8) as *mut u64).write_unaligned(x15_8);
	(t15.as_mut_ptr().add(16) as *mut u32).write_unaligned(x15_16);
	(t15.as_mut_ptr().add(20) as *mut u32).write_unaligned(x15_20);
	(t15.as_mut_ptr().add(24) as *mut u32).write_unaligned(x15_24);
	(t15.as_mut_ptr().add(28) as *mut u32).write_unaligned(x15_28);
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	i6285619820cabe63(l, lid0, arg0, t15.as_ptr(), t16.wrapping_add(x15_8 as usize), t17, x9, x10, arg8, arg8_x7);
}

/// `probe_price`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6f8f23f7f0abda2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u64, x3: u32) -> R<2> {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let [mut x5, mut x8] = [Z1; 2];
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x4 = splat64(0u64);
	x5 = splat(x1);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x5[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = splat64(x0 as usize as u64);
		let t4 = i6822bfd85dc4834e(l, lid0, t0, t3, x5);
		x7 = (x2 as u32) & 15u32;
		let t5 = iota(0u32);
		let t6 = ix_on(t0, t5);
		let t7 = ld_u8((t4.as_ptr() as *const u8).wrapping_add(64u64 as usize) as *const u8, t6, 80);
		let t8: R<1> = R([vtstq_u32(t7[0], t7[0])]);
		let mut t9 = Z1;
		let t10: R<1> = R([vandq_u32(t0[0], t8[0])]);
		let t11: R<1> = R([vbicq_u32(t0[0], t8[0])]);
		if any(&t10) {
			let mut t12 = splat(if x3 > 0u32 { u32::MAX } else { 0 });
			if (((x3) > (0u32))) {
				let t13 = ix_on(t10, t5);
				let t14 = ld_u64((t4.as_ptr() as *const u8) as *const u8, t13, 80);
				let t15 = t14 + splat64(648u32.wrapping_add(8u32.wrapping_mul(x7)) as u64);
				let t16 = lda_u64(t15, t10);
				t12 = ne64(t16, splat64(0u64));
			}
			let t17: R<1> = R([vshrq_n_u32::<31>(t12[0])]);
			t9 = R([vbslq_u32(t10[0], t17[0], t9[0])]);
		}
		if any(&t11) {
			let t18: R<1>;
			let t19 = bits(&t11);
			if t19.count_ones() <= 2 {
				let mut t20 = [0u32; 8];
				let mut t21 = t19;
				while t21 != 0 {
					let j = t21.trailing_zeros() as usize;
					t21 &= t21 - 1;
					let t22: *const u8 = ((t4.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
					let t23 = i1b7af77037dc3ee4(l, lid0, splat(u32::MAX), t22, x2, x3);
					t20[j] = if t23 { u32::MAX } else { 0 };
				}
				t18 = core::mem::transmute::<[u32; 8], R<1>>(t20);
			} else {
				let t24 = splat64(x2);
				let t25 = splat(x3);
				t18 = i7645494af888d4f3(l, lid0, t11, t4.as_ptr() as *const u8, 0u32, t24, t25);
			}
			let t26: R<1> = R([vshrq_n_u32::<31>(t18[0])]);
			t9 = R([vbslq_u32(t11[0], t26[0], t9[0])]);
		}
		x8 = R([vtstq_u32(t9[0], t9[0])]);
		let mut t27 = Z2;
		let t28: R<1> = R([vandq_u32(t0[0], x8[0])]);
		let t29: R<1> = R([vbicq_u32(t0[0], x8[0])]);
		{
			let t30 = splat64(1u64);
			t27 = R(core::array::from_fn(|r| vbslq_u32(t28[0], t30[r], t27[r])));
		}
		if any(&t29) {
			let t31 = ix_on(t29, t5);
			let t32 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(48u64 as usize) as *const u8, t31, 80);
			let t33 = ix_on(t29, t5);
			let t34 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(44u64 as usize) as *const u8, t33, 80);
			let t35: R<1> = R([vsubq_u32(t32[0], t34[0])]);
			let t36 = cat_w(lo(t35), Z1);
			t27 = R(core::array::from_fn(|r| vbslq_u32(t29[0], t36[r], t27[r])));
		}
		let t37 = x4 + t27;
		x4 = R(core::array::from_fn(|r| vbslq_u32(t0[0], t37[r], x4[r])));
		let t38 = ix_on(t0, t5);
		x5 = ld_u32((t4.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t38, 80);
		let t39: R<1> = R([vandq_u32(t0[0], live[0])]);
	}
	res = x4;
	return res;
}

/// `delta_start`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic721b411d5885232(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let [mut x2, mut x3] = [Z1; 2];
	let mut x4 = Z2;
	let mut live = k;
	let mut res = Z1;
	x2 = Z1;
	x3 = x1;
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x3[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3: R<2>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t6 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t7 = [0u32; 16];
			let mut t8 = t4;
			while t8 != 0 {
				let j = t8.trailing_zeros() as usize;
				t8 &= t8 - 1;
				let t9 = i23fa898e87babca6(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, t6[j]);
				let t10: u64 = t9 as usize as u64;
				t7[j] = t10 as u32;
				t7[8 + j] = (t10 >> 32) as u32;
			}
			t3 = core::mem::transmute::<[u32; 16], R<2>>(t7);
		} else {
			t3 = icec95f702faee30a(l, lid0, t0, x0, x3);
		}
		x4 = t3;
		let t11 = addrs_w(x4, t0);
		let t12: R<1>;
		let t13 = bits(&t0);
		if t13.count_ones() <= 2 {
			let t14 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
			let mut t15 = [0u32; 8];
			let mut t16 = t13;
			while t16 != 0 {
				let j = t16.trailing_zeros() as usize;
				t16 &= t16 - 1;
				let t17 = i9d717b69ec7f538a(l, lid0, splat(u32::MAX), ((t14[8 + j] as u64) << 32 | t14[j] as u64) as usize as *const u8);
				t15[j] = if t17 { u32::MAX } else { 0 };
			}
			t12 = core::mem::transmute::<[u32; 8], R<1>>(t15);
		} else {
			t12 = i4b7806d9e7fd4f05(l, lid0, t0, x4);
		}
		let t18: R<1> = R([vmvnq_u32(t12[0])]);
		let t19: R<1> = R([vandq_u32(t0[0], t18[0])]);
		if any(&t19) {
			let t20: R<1>;
			let t21 = bits(&t19);
			if t21.count_ones() <= 2 {
				let t22 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
				let mut t23 = [0u32; 8];
				let mut t24 = t21;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = if298084b9426c423(l, lid0, splat(u32::MAX), ((t22[8 + j] as u64) << 32 | t22[j] as u64) as usize as *const u8);
					t23[j] = t25;
				}
				t20 = core::mem::transmute::<[u32; 8], R<1>>(t23);
			} else {
				t20 = ia97d57fe6c103476(l, lid0, t19, x4);
			}
			let t26: R<1> = R([vaddq_u32(x2[0], t20[0])]);
			res = R([vbslq_u32(t19[0], t26[0], res[0])]);
			live = R([vbicq_u32(live[0], t19[0])]);
		}
		let t27: R<1> = R([vandq_u32(t0[0], live[0])]);
		if any(&t27) {
			let t28: R<1>;
			let t29 = bits(&t27);
			if t29.count_ones() <= 2 {
				let t30 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
				let mut t31 = [0u32; 8];
				let mut t32 = t29;
				while t32 != 0 {
					let j = t32.trailing_zeros() as usize;
					t32 &= t32 - 1;
					let t33 = idb16c44b2d552bb4(l, lid0, splat(u32::MAX), ((t30[8 + j] as u64) << 32 | t30[j] as u64) as usize as *const u8);
					t31[j] = t33;
				}
				t28 = core::mem::transmute::<[u32; 8], R<1>>(t31);
			} else {
				t28 = ifffd04008e69d207(l, lid0, t27, x4);
			}
			let t34: R<1> = R([vaddq_u32(x2[0], t28[0])]);
			x2 = R([vbslq_u32(t27[0], t34[0], x2[0])]);
			let t35: R<1>;
			let t36 = bits(&t27);
			if t36.count_ones() <= 2 {
				let t37 = core::mem::transmute::<R<2>, [u32; 16]>(x4);
				let mut t38 = [0u32; 8];
				let mut t39 = t36;
				while t39 != 0 {
					let j = t39.trailing_zeros() as usize;
					t39 &= t39 - 1;
					let t40 = i62d8bbccd25488cd(l, lid0, splat(u32::MAX), ((t37[8 + j] as u64) << 32 | t37[j] as u64) as usize as *const u8);
					t38[j] = t40;
				}
				t35 = core::mem::transmute::<[u32; 8], R<1>>(t38);
			} else {
				t35 = i435eafb5f81714af(l, lid0, t27, x4);
			}
			x3 = t35;
		}
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		res = R([vbslq_u32(live[0], x2[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `parts_get`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7474d6b40a5db1b(l: &Launch, lid0: u32, x0: *const u8, x1: u32) -> i64 {
	let mut live = splat(u32::MAX);
	let mut res: i64 = 0;
	res = (x0.wrapping_add((336u32.wrapping_add(8u32.wrapping_mul(x1)) as u64) as usize) as *const i64).read_unaligned();
	return res;
}

/// `ch_view_arity`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic77ae4622f2e0427(l: &Launch, lid0: u32, k: R<1>, x0: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) == (0u32)) {
		t0 = 5u32;
	} else {
		let mut t1: bool = x0 == 2u32;
		if !t1 {
			t1 = x0 == 3u32;
		}
		let t2: u32;
		if t1 {
			t2 = 4u32;
		} else {
			t2 = 3u32;
		}
		t0 = t2;
	}
	res = t0;
	return res;
}

/// `wv_run_get`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic78c190d9eb7bc33(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>, x4: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0 = i7b2cf60ee98fb425(l, lid0, live, x0, x1b, x1i, x2);
	let t1 = splat(268435455u32);
	let t2: R<1> = R([vandq_u32(x3[0], t1[0])]);
	res = ida10d64194e4ab8c(l, lid0, live, t0, t2, x4);
	return res;
}

/// `rel_continue_far`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7a97ec65ebd02c0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: u32, x3: u32, x4: u32) {
	let mut live = k;
	if !any(&live) { return; }
	let t0 = splat(8u32);
	let t1: R<1> = R([vaddq_u32(x1[0], t0[0])]);
	let t2 = splat(x4);
	let t3 = words1(t1);
	stj_u32(live, t2, |j| (x0 as *mut u8).add(t3[j] as usize * 1));
	let t4 = splat(208u32);
	let t5: R<1> = R([vaddq_u32(x1[0], t4[0])]);
	let t6 = splat(x2);
	let t7 = words1(t5);
	stj_u32(live, t6, |j| (x0 as *mut u8).add(t7[j] as usize * 1));
	let t8 = splat(144u32);
	let t9: R<1> = R([vaddq_u32(x1[0], t8[0])]);
	let t10 = splat64((x3 as i64) as u64);
	let t11 = words1(t9);
	stj_u64(live, t10, |j| (x0 as *mut u8).add(t11[j] as usize * 1));
	let t12 = splat(4u32);
	let t13: R<1> = R([vaddq_u32(x1[0], t12[0])]);
	let t14 = ix_on(live, t13);
	let t15 = ld_u32(x0 as *const u8, t14, 1);
	let t16 = splat(82u32);
	let t17: R<1> = R([vorrq_u32(t15[0], t16[0])]);
	let t18 = words1(t13);
	stj_u32(live, t17, |j| (x0 as *mut u8).add(t18[j] as usize * 1));
}

/// `fx_runs`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7abe6beb690d881(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> *const u8 {
    let a0: *const u8 = (x1 as *const *const u8).read_unaligned();
    let a1: u32 = (x1.wrapping_add(32usize) as *const u32).read_unaligned();
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	if !any(&live) { return res; }
	let t0: u32 = (a0.wrapping_add((a1.wrapping_add(x2) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	res = i23fa898e87babca6(l, lid0, live, x0, t0);
	return res;
}

/// `drop_parts_drop_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7b9d6ba740827b6(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `ix_rank`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic8095228b0cf4e38(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: u32) -> R<1> {
	let [mut x3, mut x4, mut x5, mut x6] = [Z1; 4];
	let mut live = k;
	let mut res = Z1;
	let t0 = iota(x2);
	let t1 = splat(!63u32);
	x3 = R([vandq_u32(t0[0], t1[0])]);
	let t2 = splat(64u32);
	let t3: R<1> = R([vaddq_u32(x3[0], t2[0])]);
	let t4: R<1> = R([vcltq_u32(t3[0], x1[0])]);
	let mut t5 = Z1;
	let t6: R<1> = R([vandq_u32(live[0], t4[0])]);
	let t7: R<1> = R([vbicq_u32(live[0], t4[0])]);
	{
		let t8: R<1> = R([vaddq_u32(x3[0], t2[0])]);
		t5 = R([vbslq_u32(t6[0], t8[0], t5[0])]);
	}
	{
		t5 = R([vbslq_u32(t7[0], x1[0], t5[0])]);
	}
	x4 = t5;
	x5 = x3;
	x6 = x3;
	let mut t9 = live;
	loop {
		let t10: R<1> = R([vcltq_u32(x6[0], x4[0])]);
		t9 = R([vandq_u32(t9[0], t10[0])]);
		if !any(&t9) { break; }
		let t11: R<1> = R([vcneq_u32(x6[0], t0[0])]);
		let t12: R<1> = R([vandq_u32(t9[0], t11[0])]);
		let mut t13: R<1> = t11;
		if any(&t12) {
			let t14 = ide2c47bc9dc87c6e(l, lid0, t12, x0b, x0i, x6, t0);
			t13 = R([vbslq_u32(t12[0], t14[0], t13[0])]);
		}
		let mut t15 = Z1;
		let t16: R<1> = R([vandq_u32(t9[0], t13[0])]);
		let t17: R<1> = R([vbicq_u32(t9[0], t13[0])]);
		{
			let t18 = splat(1u32);
			t15 = R([vbslq_u32(t16[0], t18[0], t15[0])]);
		}
		{
			let t19 = Z1;
			t15 = R([vbslq_u32(t17[0], t19[0], t15[0])]);
		}
		let t20: R<1> = R([vaddq_u32(x5[0], t15[0])]);
		x5 = R([vbslq_u32(t9[0], t20[0], x5[0])]);
		let t21: R<1> = R([vandq_u32(t9[0], live[0])]);
		let t22 = splat(1u32);
		let t23: R<1> = R([vaddq_u32(x6[0], t22[0])]);
		let t24 = x6;
		x6 = t23;
	}
	res = x5;
	return res;
}

/// `st_op`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic848a1b9e59e9e96(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1 as u64) as usize) as *const u32).read_unaligned();
	return res;
}

/// `wv_xv`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic84eac1b1ad2807e(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: u32) -> R<2> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = splat(x2);
	x3 = i76407ef7fb0397e1(l, lid0, live, x1, t0);
	let t1 = iota(x0i);
	let t2 = ix_on(live, t1);
	let t3 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t2, 120);
	let t4: R<1> = R([x3[0]]);
	let t5 = t3 + cat_w(t4, Z1);
	let t6 = lda_u32(t5, live);
	let t7 = splat(1u32);
	let t8: R<1> = R([vceqq_u32(t6[0], t7[0])]);
	let t9: R<1> = R([vandq_u32(live[0], t8[0])]);
	if any(&t9) {
		let t10 = ix_on(t9, t1);
		let t11 = ld_u64(x0b as *const u8, t10, 120);
		let t12 = ix_on(t9, t1);
		let t13 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t12, 120);
		let t14 = ix_on(t9, t1);
		let t15 = ld_u32(x0b.wrapping_add(104u64 as usize) as *const u8, t14, 120);
		let t16 = ix_on(t9, t1);
		let t17 = ld_u32(x0b.wrapping_add(108u64 as usize) as *const u8, t16, 120);
		let t18 = ix_on(t9, t1);
		let t19 = ld_u32(x0b.wrapping_add(112u64 as usize) as *const u8, t18, 120);
		let t20: R<1>;
		let t21 = bits(&t9);
		if t21.count_ones() <= 2 {
			let mut t22 = [0u32; 8];
			let mut t23 = t21;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = i2f40d1b7ade6a9fb(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), x2);
				t22[j] = vgetq_lane_u32::<0>(t24[0]);
			}
			t20 = core::mem::transmute::<[u32; 8], R<1>>(t22);
		} else {
			t20 = ifc304f42108edd5c(l, lid0, t9, x0b, x0i, x2);
		}
		let t25 = i87c11cc810f7b933(l, lid0, t9, t11, t13, t15, t17, t19, t20);
		res = R(core::array::from_fn(|r| vbslq_u32(t9[0], t25[r], res[r])));
		live = R([vbicq_u32(live[0], t9[0])]);
	}
	if any(&live) {
		let t26 = i65cc6459e811a284(l, lid0, live, x0b, x0i, x3);
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t26[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `rr_child`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic893dc187270bc1e(l: &Launch, lid0: u32, k: R<1>, x0: &mut [R<2>; 37], x1: R<1>, x2: u32) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	x3 = ifb7751064146a5fd(l, lid0, live, &mut (*x0), x1);
	let mut t0 = live;
	loop {
		let t1 = splat(4294967295u32);
		let t2: R<1> = R([vcneq_u32(x3[0], t1[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3 = i071053aeb67db445(l, lid0, t0, &mut (*x0), x3);
		let t4 = splat(x2);
		let t5: R<1> = R([vceqq_u32(t3[0], t4[0])]);
		let t6: R<1> = R([vandq_u32(t0[0], t5[0])]);
		{
			res = R([vbslq_u32(t6[0], x3[0], res[0])]);
			live = R([vbicq_u32(live[0], t6[0])]);
		}
		let t7: R<1> = R([vandq_u32(t0[0], live[0])]);
		x3 = i6b002a890f52fc94(l, lid0, t7, &mut (*x0), x1, x3);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t8 = splat(4294967295u32);
		res = R([vbslq_u32(live[0], t8[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `member_kills`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic8cb599f3538252b(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1b: *const u8, x1i: R<1>, x2: R<2>, x3: R<1>) -> R<1> {
    let a0: bool = (x0.wrapping_add(64usize) as *const bool).read_unaligned();
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0: R<1>;
	if a0 {
		let t1 = i180ca8d5ab5706b0(l, lid0, live, x0, x1b, x1i, x3);
		let t2 = splat(0i32 as u32);
		let t3: R<1> = R([vcltq_s32(vreinterpretq_s32_u32(t1[0]), vreinterpretq_s32_u32(t2[0]))]);
		t0 = R([vshrq_n_u32::<31>(t3[0])]);
	} else {
		let t4 = ic9c97a18f7cd0212(l, lid0, live, x0, x2, x3);
		t0 = R([vshrq_n_u32::<31>(t4[0])]);
	}
	res = R([vtstq_u32(t0[0], t0[0])]);
	return res;
}


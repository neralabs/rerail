//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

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

/// `wv_pcol`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic5fe213c60ba298e(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<1> {
	let mut x2: u32 = 0;
	let [mut x3, mut x4] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(100u64 as usize) as *const u8, t1, 120);
	let t3 = splat(4294967295u32);
	let t4: R<1> = R([vceqq_u32(t2[0], t3[0])]);
	let t5: R<1> = R([vandq_u32(live[0], t4[0])]);
	{
		res = R([vbslq_u32(t5[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t5[0])]);
	}
	if any(&live) {
		x2 = 0u32;
		let mut t6 = live;
		loop {
			let t7 = ix_on(t6, t0);
			let t8 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t7, 120);
			let t9 = ix_on(t6, t0);
			let t10 = ld_u32(x0b.wrapping_add(100u64 as usize) as *const u8, t9, 120);
			let t11: R<1>;
			let t12 = bits(&t6);
			if t12.count_ones() <= 2 {
				let t13 = core::mem::transmute::<R<2>, [u32; 16]>(t8);
				let t14 = core::mem::transmute::<R<1>, [u32; 8]>(t10);
				let mut t15 = [0u32; 8];
				let mut t16 = t12;
				while t16 != 0 {
					let j = t16.trailing_zeros() as usize;
					t16 &= t16 - 1;
					let t17 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as usize as *const u8, t14[j]);
					t15[j] = t17;
				}
				t11 = core::mem::transmute::<[u32; 8], R<1>>(t15);
			} else {
				t11 = i6b371e870e33c626(l, lid0, t6, t8, t10);
			}
			let t18 = splat(x2);
			let t19: R<1> = R([vcltq_u32(t18[0], t11[0])]);
			t6 = R([vandq_u32(t6[0], t19[0])]);
			if !any(&t6) { break; }
			let t20 = ix_on(t6, t0);
			let t21 = ld_u32(x0b.wrapping_add(100u64 as usize) as *const u8, t20, 120);
			let t22: R<1>;
			let t23 = bits(&t6);
			if t23.count_ones() <= 2 {
				let t24 = core::mem::transmute::<R<1>, [u32; 8]>(t21);
				let mut t25 = [0u32; 8];
				let mut t26 = t23;
				while t26 != 0 {
					let j = t26.trailing_zeros() as usize;
					t26 &= t26 - 1;
					let t27 = ifc74e0efb45e3bd0(l, lid0, splat(u32::MAX), t24[j], x2);
					t25[j] = t27;
				}
				t22 = core::mem::transmute::<[u32; 8], R<1>>(t25);
			} else {
				let t28 = splat(x2);
				t22 = i76407ef7fb0397e1(l, lid0, t6, t21, t28);
			}
			x3 = t22;
			let t29 = ix_on(t6, t0);
			let t30 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t29, 120);
			let t31 = splat(4u32);
			let t32: R<1> = R([vaddq_u32(x3[0], t31[0])]);
			let t33: R<1> = R([t32[0]]);
			let t34 = t30 + cat_w(t33, Z1);
			x4 = lda_u32(t34, t6);
			let t35 = ix_on(t6, t0);
			let t36 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t35, 120);
			let t37: R<1> = R([x3[0]]);
			let t38 = t36 + cat_w(t37, Z1);
			let t39 = lda_u32(t38, t6);
			let t40 = splat(2u32);
			let t41: R<1> = R([vceqq_u32(t39[0], t40[0])]);
			let t42 = splat(255u32);
			let t43: R<1> = R([vandq_u32(x4[0], t42[0])]);
			let t44 = ix_on(t6, t0);
			let t45 = ld_u32(x0b.wrapping_add(116u64 as usize) as *const u8, t44, 120);
			let t46: R<1> = R([vceqq_u32(t43[0], t45[0])]);
			let t47: R<1> = R([vandq_u32(t41[0], t46[0])]);
			let t48: R<1> = R([vshlq_u32(x4[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
			let t49: R<1> = R([vandq_u32(t48[0], t42[0])]);
			let t50: R<1> = R([vceqq_u32(t49[0], x1[0])]);
			let t51: R<1> = R([vandq_u32(t47[0], t50[0])]);
			let t52: R<1> = R([vandq_u32(t6[0], t51[0])]);
			{
				let t53 = splat(x2);
				res = R([vbslq_u32(t52[0], t53[0], res[0])]);
				live = R([vbicq_u32(live[0], t52[0])]);
			}
			let t54: R<1> = R([vandq_u32(t6[0], live[0])]);
			let t55 = x2;
			x2 = x2.wrapping_add(1u32);
			t6 = R([vandq_u32(t6[0], live[0])]);
		}
		if any(&live) {
			res = R([vbslq_u32(live[0], t3[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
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

/// `phase_digests`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic63060529503c2b5(l: &Launch, lid0: u32, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2b: *const u8, x2i: u32, x3: u32, x4: u32, x5: u32, arg8_x6: *const u8) {
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let [mut x7, mut x11] = [Z1; 2];
	let [mut x8, mut x12, mut x13_0, mut x13_8] = [Z2; 4];
	let mut live = splat(u32::MAX);
	x7 = iafa774092d0910a3(l, lid0, splat(u32::MAX), x1b, x1i);
	let t0 = splat64(0u64);
	x8 = t0;
	x9 = 0u32;
	loop {
		if !(x9 < 64u32) { break; }
		x10 = x4.wrapping_add(x3.wrapping_mul(64u32).wrapping_add(x9));
		let t1 = iota(x10);
		let t2: R<1> = R([vcltq_u32(t1[0], x7[0])]);
		let t3 = iota(x4.wrapping_add(x9));
		let t4 = splat(64u32);
		let t5: R<1> = R([vcltq_u32(t3[0], t4[0])]);
		x11 = R([vandq_u32(t5[0], t2[0])]);
		x12 = t0;
		if any(&x11) {
			let t6 = iota(x1i);
			let t7 = ix_on(x11, t6);
			let t8 = ld_u64(x1b as *const u8, t7, 64);
			let t9 = ix_on(x11, t6);
			let t10 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t9, 64);
			let t11: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t12: R<1> = R([vaddq_u32(t10[0], t11[0])]);
			let t13: R<1> = R([t12[0]]);
			let t14 = t8 + cat_w(t13, Z1);
			let t15 = lda_u32(t14, x11);
			let t16 = ie5b9073d02b9ced9(l, lid0, x11, x0b, x0i, t15);
			x12 = R(core::array::from_fn(|r| vbslq_u32(x11[0], t16[r], x12[r])));
			let t17 = ix_on(x11, t6);
			let t18 = ld_u64(x1b as *const u8, t17, 64);
			let t19 = ix_on(x11, t6);
			let t20 = ld_u32(x1b.wrapping_add(40u64 as usize) as *const u8, t19, 64);
			let t21: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(4u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(4u32))]);
			let t22: R<1> = R([vaddq_u32(t20[0], t21[0])]);
			let t23: R<1> = R([t22[0]]);
			let t24 = t18 + cat_w(t23, Z1);
			let t25 = lda_u32(t24, x11);
			let t26 = splat(1u32);
			let t27: R<1> = R([vceqq_u32(t25[0], t26[0])]);
			let mut t28 = Z2;
			let t29: R<1> = R([vandq_u32(x11[0], t27[0])]);
			let t30: R<1> = R([vbicq_u32(x11[0], t27[0])]);
			{
				t28 = R(core::array::from_fn(|r| vbslq_u32(t29[0], x12[r], t28[r])));
			}
			{
				let t31 = splat64(0u64) - x12;
				t28 = R(core::array::from_fn(|r| vbslq_u32(t30[0], t31[r], t28[r])));
			}
			x12 = R(core::array::from_fn(|r| vbslq_u32(x11[0], t28[r], x12[r])));
		}
		let t32 = i39744ced93c9e87a(l, lid0, x12, x4, x5, arg8_x6);
		let t33 = iota(0u32);
		x13_0 = ld_u64((t32.as_ptr() as *const u8) as *const u8, t33, 16);
		x13_8 = ld_u64((t32.as_ptr() as *const u8).wrapping_add(8) as *const u8, t33, 16);
		if any(&x11) {
			let t34 = x8 + x13_0;
			let t35 = iota(x2i);
			let t36 = ix_on(x11, t35);
			let t37 = ld_u64(x2b as *const u8, t36, 104);
			let t38 = ix_on(x11, t35);
			let t39 = ld_u32(x2b.wrapping_add(8u64 as usize) as *const u8, t38, 104);
			let t40: R<1> = R([vmlaq_u32(vdupq_n_u32(x10.wrapping_mul(8u32)), vld1q_u32(LANE[0].as_ptr()), vdupq_n_u32(8u32))]);
			let t41: R<1> = R([vaddq_u32(t39[0], t40[0])]);
			let t42: R<1> = R([t41[0]]);
			let t43 = t37 + cat_w(t42, Z1);
			sta_u64(t43, x11, t34);
		}
		x8 = x8 + x13_8;
		x9 = x9.wrapping_add(x5);
	}
	if (((x4) as u64 + 7) <= u32::MAX as u64 && (((0u32) as u64) < ((x4) as u64) || ((0u32) as u64) > ((x4) as u64 + 7))) {
	} else {
		let t44 = iota(x4);
		let t45 = Z1;
		let t46: R<1> = R([vceqq_u32(t44[0], t45[0])]);
		let t47: R<1> = R([vandq_u32(live[0], t46[0])]);
		if any(&t47) {
			let t48 = iota(x2i);
			let t49 = ix_on(t47, t48);
			let t50 = ld_u64(x2b as *const u8, t49, 104);
			let t51 = ix_on(t47, t48);
			let t52 = ld_u32(x2b.wrapping_add(12u64 as usize) as *const u8, t51, 104);
			let t53 = splat(8u32.wrapping_mul(x3));
			let t54: R<1> = R([vaddq_u32(t52[0], t53[0])]);
			let t55: R<1> = R([t54[0]]);
			let t56 = t50 + cat_w(t55, Z1);
			sta_u64(t56, t47, x8);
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

/// `atom_is`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic6c85442021b11c9(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>, x2: *const u8) -> R<1> {
    let a0: u32 = (x2.wrapping_add(8usize) as *const u32).read_unaligned();
    let a1: *const u8 = (x0 as *const *const u8).read_unaligned();
	let mut x3: u32 = 0;
	let mut x9: u32 = 0;
	let [mut x4, mut x5, mut x6, mut x7, mut x8] = [Z1; 5];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = if4f8b1f886891105(l, lid0, live, x0, 88u32, 1u32);
	let t0 = Z1;
	let t1: R<1> = R([vceqq_u32(x1[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		t2 = R([vbslq_u32(t3[0], t0[0], t2[0])]);
	}
	if any(&t4) {
		let t5 = splat(1u32);
		let t6: R<1> = R([vsubq_u32(x1[0], t5[0])]);
		let t7: R<1>;
		let t8 = bits(&t4);
		if t8.count_ones() <= 2 {
			let t9 = core::mem::transmute::<R<1>, [u32; 8]>(t6);
			let mut t10 = [0u32; 8];
			let mut t11 = t8;
			while t11 != 0 {
				let j = t11.trailing_zeros() as usize;
				t11 &= t11 - 1;
				let t12 = i8eaea66ddcbc26ce(l, lid0, splat(u32::MAX), x0, t9[j]);
				t10[j] = t12;
			}
			t7 = core::mem::transmute::<[u32; 8], R<1>>(t10);
		} else {
			t7 = ifdd4ef724b8c941a(l, lid0, t4, x0, t6);
		}
		t2 = R([vbslq_u32(t4[0], t7[0], t2[0])]);
	}
	x4 = t2;
	x5 = ifdd4ef724b8c941a(l, lid0, live, x0, x1);
	x6 = splat(a0);
	let mut t13 = live;
	loop {
		let t14 = idc7d0578fbe271c7(l, lid0, t13, x2, &mut x6, &mut x7);
		x8 = R([vbslq_u32(t13[0], t14[0], x8[0])]);
		let t15: R<1> = R([vcneq_u32(t14[0], t0[0])]);
		let t16 = splat(4294967295u32);
		let t17: R<1> = R([vcneq_u32(x8[0], t16[0])]);
		let t18: R<1> = R([vandq_u32(t15[0], t17[0])]);
		t13 = R([vandq_u32(t13[0], t18[0])]);
		if !any(&t13) { break; }
		x9 = 0u32;
		let mut t19 = t13;
		loop {
			let t20 = splat(x9);
			let t21: R<1> = R([vcltq_u32(t20[0], x8[0])]);
			t19 = R([vandq_u32(t19[0], t21[0])]);
			if !any(&t19) { break; }
			let t22: R<1> = R([vcgeq_u32(x4[0], x5[0])]);
			let t23 = splat(x3);
			let t24: R<1> = R([vaddq_u32(t23[0], x4[0])]);
			let t25 = ix_on(t19, t24);
			let t26 = ld_u8(a1 as *const u8, t25, 1);
			let t27: R<1> = R([vshlq_u32(x7[0], vnegq_s32(vdupq_n_s32((8u32.wrapping_mul(x9) & 31) as i32)))]);
			let t28 = splat(255u32);
			let t29: R<1> = R([vandq_u32(t27[0], t28[0])]);
			let t30: R<1> = R([vcneq_u32(t26[0], t29[0])]);
			let t31: R<1> = R([vorrq_u32(t22[0], t30[0])]);
			let t32: R<1> = R([vandq_u32(t31[0], t19[0])]);
			if any(&t32) {
				let t33 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
				res = R([vbslq_u32(t19[0], t33[0], res[0])]);
				live = R([vbicq_u32(live[0], t19[0])]);
			}
			let t34: R<1> = R([vandq_u32(t19[0], live[0])]);
			let t35 = x9;
			x9 = x9.wrapping_add(1u32);
			let t36 = x4;
			x4 = R([vsubq_u32(x4[0], t34[0])]);
			t19 = R([vandq_u32(t19[0], live[0])]);
		}
		t13 = R([vandq_u32(t13[0], live[0])]);
	}
	if any(&live) {
		let t37: R<1> = R([vceqq_u32(x8[0], t0[0])]);
		let t38: R<1> = R([vceqq_u32(x4[0], x5[0])]);
		let t39: R<1> = R([vandq_u32(t37[0], t38[0])]);
		res = R([vbslq_u32(live[0], t39[0], res[0])]);
		return res;
	}
	res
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

/// `wv_holds`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7312f85ff3fe4e0(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<2>, x3: *const u8, x4: u32, x5: R<1>) -> R<1> {
	let mut x8 = Z1;
	let [mut x6, mut x7] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	let t0 = Z1;
	let t1 = i76407ef7fb0397e1(l, lid0, live, x5, t0);
	let t2 = iota(x4);
	x6 = i7e257d5346403a40(l, lid0, live, x0, x1, x2, x3, t2, t1);
	let t3 = splat(1u32);
	let t4 = i76407ef7fb0397e1(l, lid0, live, x5, t3);
	x7 = i7e257d5346403a40(l, lid0, live, x0, x1, x2, x3, t2, t4);
	let t5 = splat64(x0 as usize as u64);
	x8 = i1501218a68f73c85(l, lid0, live, t5, x5);
	let t6: R<1> = R([vceqq_u32(x8[0], t0[0])]);
	let t7: R<1> = R([vandq_u32(live[0], t6[0])]);
	{
		let t8 = eq64(x6, x7);
		res = R([vbslq_u32(t7[0], t8[0], res[0])]);
		live = R([vbicq_u32(live[0], t7[0])]);
	}
	if any(&live) {
		let t9: R<1> = R([vceqq_u32(x8[0], t3[0])]);
		let t10: R<1> = R([vandq_u32(live[0], t9[0])]);
		{
			let t11 = ne64(x6, x7);
			res = R([vbslq_u32(t10[0], t11[0], res[0])]);
			live = R([vbicq_u32(live[0], t10[0])]);
		}
		if any(&live) {
			let t12 = splat(2u32);
			let t13: R<1> = R([vceqq_u32(x8[0], t12[0])]);
			let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
			{
				let t15 = lt64s(x6, x7);
				res = R([vbslq_u32(t14[0], t15[0], res[0])]);
				live = R([vbicq_u32(live[0], t14[0])]);
			}
			if any(&live) {
				let t16 = splat(3u32);
				let t17: R<1> = R([vceqq_u32(x8[0], t16[0])]);
				let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
				{
					let t19 = ge64s(x7, x6);
					res = R([vbslq_u32(t18[0], t19[0], res[0])]);
					live = R([vbicq_u32(live[0], t18[0])]);
				}
				if any(&live) {
					let t20 = splat(4u32);
					let t21: R<1> = R([vceqq_u32(x8[0], t20[0])]);
					let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
					{
						let t23 = lt64s(x7, x6);
						res = R([vbslq_u32(t22[0], t23[0], res[0])]);
						live = R([vbicq_u32(live[0], t22[0])]);
					}
					if any(&live) {
						let t24 = ge64s(x6, x7);
						res = R([vbslq_u32(live[0], t24[0], res[0])]);
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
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

/// `ch_ar_k`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic749f2aafec7a6e5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	if !any(&live) { return res; }
	res = ((x0.wrapping_add((x1.wrapping_add(0u32) as u64) as usize) as *const u32).read_unaligned() as i32) as i64;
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

/// `ch_mark_ranges`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7d1cc5687e4b559(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: u32, x3: u32, x4: u32) {
	let mut x5: u32 = 0;
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: u32 = 0;
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11: u32 = 0;
	let mut x12: bool = false;
	let mut x13: u32 = 0;
	let mut x14: u32 = 0;
	let mut x15: u32 = 0;
	let mut live = k;
	if !any(&live) { return; }
	x5 = (x0.wrapping_add((x4.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
	x6 = x4.wrapping_add(48u32);
	x7 = 0u32;
	loop {
		if !(x7 < x5) { break; }
		x8 = i5b5ab549180cda2f(l, lid0, live, x0, x6);
		x9 = (x0.wrapping_add((x6.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned();
		x10 = (x0.wrapping_add((x6.wrapping_add(24u32) as u64) as usize) as *const u32).read_unaligned();
		x11 = x9 & (!503316480u32);
		x12 = 0i32 != 0;
		let t0 = i997dc84347e70e5b(l, lid0, live, x0, x6);
		let mut t1: bool = t0;
		if t1 {
			t1 = x10 != 4294967295u32;
		}
		if t1 {
			x13 = x8;
			x14 = x7.wrapping_add(1u32);
			loop {
				if !(x14 < x5) { break; }
				let mut t2: bool = (x0.wrapping_add((x13 as u64) as usize) as *const u32).read_unaligned() == 5u32;
				if t2 {
					let t3: u32 = (x0.wrapping_add((x13.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned() & 255u32;
					t2 = i0032fb816d5aa25d(l, lid0, live, t3);
				}
				let mut t4: bool = t2;
				if t4 {
					let t5 = id9dd9710a31bb56e(l, lid0, live, x0, x13, x10, 0u32);
					t4 = t5 != 0u32;
				}
				if t4 {
					x12 = 1i32 != 0;
				}
				x13 = i5b5ab549180cda2f(l, lid0, live, x0, x13);
				let t6 = x14;
				x14 = x14.wrapping_add(1u32);
			}
		}
		if x12 {
			x15 = (x0.wrapping_add((x6.wrapping_add(4u32) as u64) as usize) as *const u32).read_unaligned();
			let mut t7: bool = x15 == x3;
			if !t7 {
				t7 = i5e79a6bc5ac8e27c(l, lid0, live, x0, x1, x2, x15, x3);
			}
			if t7 {
				x11 = x11 | 268435456u32;
			} else {
				let t8 = i697136f59540b4c5(l, lid0, live, x0, x6, x5.wrapping_sub(1u32).wrapping_sub(x7));
				x11 = x11 | t8.wrapping_shl(25u32 as u32);
			}
		}
		(x0.wrapping_add((x6.wrapping_add(12u32) as u64) as usize) as *mut u32).write_unaligned(x11);
		x6 = x8;
		let t9 = x7;
		x7 = x7.wrapping_add(1u32);
	}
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

/// `wave_filter_write_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic8d3e6c62afe5c94(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
	let [mut x13, mut x15, mut x17, mut x19, mut x20, mut x21, mut x22, mut x23] = [Z1; 8];
	let mut x18 = Z2;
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
		x11 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(0u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		x12 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t11 = splat64(x12 as usize as u64);
		let t12 = splat(3u32);
		let t13 = i5eb6b67aede8ef98(l, lid0, live, t11, t0, t12);
		let t14 = ix_on(live, t13);
		x13 = ld_u32(x12 as *const u8, t14, 1);
		x14 = (arg2 as *const u32).read_unaligned();
		let t15: R<1> = R([vshlq_u32(x13[0], vnegq_s32(vdupq_n_s32((28u32 & 31) as i32)))]);
		let t16 = splat(5u32);
		let t17: R<1> = R([vcneq_u32(t15[0], t16[0])]);
		let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
		{
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		if any(&live) {
			let t19 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x15 = i4061e19edf9df42d(l, lid0, live, x11, t19, x12, x10, x14, 5u32, (arg2.wrapping_add(8usize) as *const u32).read_unaligned());
			let t20 = splat(4294967295u32);
			let t21: R<1> = R([vceqq_u32(x15[0], t20[0])]);
			let t22: R<1> = R([vandq_u32(live[0], t21[0])]);
			{
				live = R([vbicq_u32(live[0], t22[0])]);
			}
			if any(&live) {
				let t23 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t24 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(16u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t25 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(18u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t26 = ie9b6294900e29a40(l, lid0, live, arg1, t23, t24, 8u32, (arg2.wrapping_add(12usize) as *const u32).read_unaligned(), (arg2.wrapping_add(8usize) as *const u32).read_unaligned(), t25);
				x17 = i6e88b0b4f766674f(l, lid0, live, x11, x12, x10, x14);
				let mut t27 = Z2;
				let t28: R<1> = R([vandq_u32(live[0], x17[0])]);
				let t29: R<1> = R([vbicq_u32(live[0], x17[0])]);
				if any(&t28) {
					let t30: R<2>;
					let t31 = bits(&t28);
					if t31.count_ones() <= 2 {
						let mut t32 = [0u32; 16];
						let mut t33 = t31;
						while t33 != 0 {
							let j = t33.trailing_zeros() as usize;
							t33 &= t33 - 1;
							let t34 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t35: u64 = t34 as usize as u64;
							t32[j] = t35 as u32;
							t32[8 + j] = (t35 >> 32) as u32;
						}
						t30 = core::mem::transmute::<[u32; 16], R<2>>(t32);
					} else {
						let t36 = i23fa898e87babca6(l, lid0, t28, arg0, (arg1.wrapping_add(7u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t30 = splat64(t36 as usize as u64);
					}
					t27 = R(core::array::from_fn(|r| vbslq_u32(t28[0], t30[r], t27[r])));
				}
				if any(&t29) {
					let t37: R<2>;
					let t38 = bits(&t29);
					if t38.count_ones() <= 2 {
						let mut t39 = [0u32; 16];
						let mut t40 = t38;
						while t40 != 0 {
							let j = t40.trailing_zeros() as usize;
							t40 &= t40 - 1;
							let t41 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t42: u64 = t41 as usize as u64;
							t39[j] = t42 as u32;
							t39[8 + j] = (t42 >> 32) as u32;
						}
						t37 = core::mem::transmute::<[u32; 16], R<2>>(t39);
					} else {
						let t43 = i23fa898e87babca6(l, lid0, t29, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t37 = splat64(t43 as usize as u64);
					}
					t27 = R(core::array::from_fn(|r| vbslq_u32(t29[0], t37[r], t27[r])));
				}
				x18 = t27;
				let t44 = addrs_w(x18, live);
				let t45 = splat(268435455u32);
				x19 = R([vandq_u32(x13[0], t45[0])]);
				let t46 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t47 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t48 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t49 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				x20 = i9eea5cdcd05cafec(l, lid0, live, arg0, x11, t46, t47, t48, t49, t26.as_ptr(), x12, x10, x15, 5u32);
				let t50 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t51 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t52 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t53 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				x21 = i009d77262df1d60a(l, lid0, live, arg0, x11, t50, t51, t52, t53, t26.as_ptr(), x12, x10, x15, 5u32, x18, x19);
				x22 = R([vaddq_u32(x19[0], x21[0])]);
				let mut t54 = live;
				loop {
					let t55: R<1> = R([vaddq_u32(x19[0], x20[0])]);
					let t56: R<1> = R([vcltq_u32(x22[0], t55[0])]);
					t54 = R([vandq_u32(t54[0], t56[0])]);
					if !any(&t54) { break; }
					let t57 = bits(&t54);
					if t57.count_ones() <= 2 {
						let t58 = core::mem::transmute::<R<2>, [u32; 16]>(x18);
						let t59 = core::mem::transmute::<R<1>, [u32; 8]>(x22);
						let mut t60 = t57;
						while t60 != 0 {
							let j = t60.trailing_zeros() as usize;
							t60 &= t60 - 1;
							ia4d682d569154817(l, lid0, splat(u32::MAX), ((t58[8 + j] as u64) << 32 | t58[j] as u64) as usize as *const u8, t59[j]);
						}
					} else {
						i5ac83b123c673d8f(l, lid0, t54, x18, x22);
					}
					let t61: R<1> = R([vandq_u32(t54[0], live[0])]);
					let t62 = splat(1u32);
					let t63: R<1> = R([vaddq_u32(x22[0], t62[0])]);
					let t64 = x22;
					x22 = t63;
				}
				let mut t65: bool = 5u32 == 1u32;
				if !t65 {
					t65 = 5u32 == 2u32;
				}
				let t66: R<1> = R([vmvnq_u32(x17[0])]);
				let t67: R<1> = R([vandq_u32(vdupq_n_u32(if t65 { u32::MAX } else { 0 }), t66[0])]);
				let t68 = Z1;
				let t69: R<1> = R([vcneq_u32(x21[0], t68[0])]);
				let t70: R<1> = R([vandq_u32(t67[0], t69[0])]);
				let t71: R<1> = R([vandq_u32(live[0], t70[0])]);
				{
					let t72: R<2>;
					let t73 = bits(&t71);
					if t73.count_ones() <= 2 {
						let mut t74 = [0u32; 16];
						let mut t75 = t73;
						while t75 != 0 {
							let j = t75.trailing_zeros() as usize;
							t75 &= t75 - 1;
							let t76 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t77: u64 = t76 as usize as u64;
							t74[j] = t77 as u32;
							t74[8 + j] = (t77 >> 32) as u32;
						}
						t72 = core::mem::transmute::<[u32; 16], R<2>>(t74);
					} else {
						let t78 = i23fa898e87babca6(l, lid0, t71, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t72 = splat64(t78 as usize as u64);
					}
					i18dd5391171cd949(l, lid0, t71, t72, 328u32, x21);
				}
				let mut t79: bool = 5u32 == 1u32;
				if !t79 {
					t79 = 5u32 == 2u32;
				}
				let t80: R<1> = R([vmvnq_u32(x17[0])]);
				let t81: R<1> = R([vandq_u32(vdupq_n_u32(if t79 { u32::MAX } else { 0 }), t80[0])]);
				let t82: R<1> = R([vcneq_u32(x21[0], t68[0])]);
				let t83: R<1> = R([vandq_u32(t81[0], t82[0])]);
				let t84: R<1> = R([vandq_u32(live[0], t83[0])]);
				let mut t85: R<1> = t83;
				if any(&t84) {
					let t86: R<1>;
					let t87 = bits(&t84);
					if t87.count_ones() <= 2 {
						let t88 = core::mem::transmute::<R<1>, [u32; 8]>(x15);
						let mut t89 = [0u32; 8];
						let mut t90 = t87;
						while t90 != 0 {
							let j = t90.trailing_zeros() as usize;
							t90 &= t90 - 1;
							let t91 = ice186aa41091bec4(l, lid0, splat(u32::MAX), x11, t88[j]);
							t89[j] = if t91 { u32::MAX } else { 0 };
						}
						t86 = core::mem::transmute::<[u32; 8], R<1>>(t89);
					} else {
						t86 = i7748aecea744287c(l, lid0, t84, x11, x15);
					}
					t85 = R([vbslq_u32(t84[0], t86[0], t85[0])]);
				}
				let t92: R<1> = R([vandq_u32(live[0], t85[0])]);
				{
					let t93: R<2>;
					let t94 = bits(&t92);
					if t94.count_ones() <= 2 {
						let mut t95 = [0u32; 16];
						let mut t96 = t94;
						while t96 != 0 {
							let j = t96.trailing_zeros() as usize;
							t96 &= t96 - 1;
							let t97 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t98: u64 = t97 as usize as u64;
							t95[j] = t98 as u32;
							t95[8 + j] = (t98 >> 32) as u32;
						}
						t93 = core::mem::transmute::<[u32; 16], R<2>>(t95);
					} else {
						let t99 = i23fa898e87babca6(l, lid0, t92, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t93 = splat64(t99 as usize as u64);
					}
					i18dd5391171cd949(l, lid0, t92, t93, 376u32, x21);
				}
				let t100: R<1> = R([vmvnq_u32(x17[0])]);
				let t101: R<1> = R([vandq_u32(vdupq_n_u32(if 5u32 == 2u32 { u32::MAX } else { 0 }), t100[0])]);
				let mut t102 = Z1;
				let t103: R<1> = R([vandq_u32(live[0], t101[0])]);
				let t104: R<1> = R([vbicq_u32(live[0], t101[0])]);
				if any(&t103) {
					let t105: R<2>;
					let t106 = bits(&t103);
					if t106.count_ones() <= 2 {
						let mut t107 = [0u32; 16];
						let mut t108 = t106;
						while t108 != 0 {
							let j = t108.trailing_zeros() as usize;
							t108 &= t108 - 1;
							let t109 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t110: u64 = t109 as usize as u64;
							t107[j] = t110 as u32;
							t107[8 + j] = (t110 >> 32) as u32;
						}
						t105 = core::mem::transmute::<[u32; 16], R<2>>(t107);
					} else {
						let t111 = i23fa898e87babca6(l, lid0, t103, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t105 = splat64(t111 as usize as u64);
					}
					let t112 = i89b272d7b5a9a1d9(l, lid0, t103, arg0, x11, t105, t26.as_ptr(), x12, x10, x15);
					t102 = R([vbslq_u32(t103[0], t112[0], t102[0])]);
				}
				{
					t102 = R([vbslq_u32(t104[0], t68[0], t102[0])]);
				}
				x23 = t102;
				let t113: R<1> = R([vcneq_u32(x23[0], t68[0])]);
				let t114: R<1> = R([vandq_u32(live[0], t113[0])]);
				{
					let t115: R<2>;
					let t116 = bits(&t114);
					if t116.count_ones() <= 2 {
						let mut t117 = [0u32; 16];
						let mut t118 = t116;
						while t118 != 0 {
							let j = t118.trailing_zeros() as usize;
							t118 &= t118 - 1;
							let t119 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
							let t120: u64 = t119 as usize as u64;
							t117[j] = t120 as u32;
							t117[8 + j] = (t120 >> 32) as u32;
						}
						t115 = core::mem::transmute::<[u32; 16], R<2>>(t117);
					} else {
						let t121 = i23fa898e87babca6(l, lid0, t114, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
						t115 = splat64(t121 as usize as u64);
					}
					i18dd5391171cd949(l, lid0, t114, t115, 336u32, x23);
				}
			}
		}
	}
}

/// `merge_xpasses_more`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9362513f1dc6773(l: &Launch, lid0: u32, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> bool {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut x9: bool = false;
	let mut x10: bool = false;
	let mut live = splat(u32::MAX);
	let mut res: bool = false;
	let t0 = i25387e31e9d877d6(l, lid0, splat(u32::MAX), arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, splat(u32::MAX), t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, splat(u32::MAX), t2.as_ptr());
	if t3 {
		res = 0i32 != 0;
		return res;
	}
	let t4 = i31094903b6b44f74(l, lid0, splat(u32::MAX), t2.as_ptr());
	x9 = i0ae9de9c8bf4cb17(l, lid0, (t2.as_ptr() as *const *const u8).read_unaligned(), 24u32, t4);
	let t5 = i7e18a80d14e51ea7(l, lid0, splat(u32::MAX), t0.as_ptr());
	let t6 = i7e18a80d14e51ea7(l, lid0, splat(u32::MAX), t0.as_ptr());
	let t7 = ibb398414e703c345(l, lid0, splat(u32::MAX), t2.as_ptr());
	let t8: u32 = (t5.as_ptr() as *const u32).read_unaligned().wrapping_add((t6.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t7);
	x10 = i0ae9de9c8bf4cb17(l, lid0, (t2.as_ptr() as *const *const u8).read_unaligned(), 32u32, t8);
	let mut t9: bool = x9;
	if !t9 {
		t9 = x10;
	}
	res = t9;
	return res;
}

/// `ch_pv_agg`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic93c42f92a049708(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2b: *const u8, x2i: u32, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = splat(4294967294u32);
	let t1: R<1> = R([vceqq_u32(x3[0], t0[0])]);
	let t2 = splat(4294967295u32);
	let t3: R<1> = R([vceqq_u32(x3[0], t2[0])]);
	let t4: R<1> = R([vorrq_u32(t1[0], t3[0])]);
	let t5: R<1> = R([vbicq_u32(live[0], t4[0])]);
	let mut t6: R<1> = t4;
	if any(&t5) {
		let t7 = i8b940927d6db7cbc(l, lid0, t5, x0, x1, x3);
		let t8: R<1> = R([vmvnq_u32(t7[0])]);
		t6 = R([vbslq_u32(t5[0], t8[0], t6[0])]);
	}
	let t9: R<1> = R([vandq_u32(live[0], t6[0])]);
	{
		res = R([vbslq_u32(t9[0], t2[0], res[0])]);
		live = R([vbicq_u32(live[0], t9[0])]);
	}
	if any(&live) {
		let t10 = iota(x2i);
		let t11 = ix_on(live, t10);
		let t12 = ld_u32(x2b.wrapping_add(36u64 as usize) as *const u8, t11, 128);
		let t13 = ix_on(live, t10);
		let t14 = ld_u32(x2b.wrapping_add(40u64 as usize) as *const u8, t13, 128);
		let t15 = i28f2cc2fe7408237(l, lid0, live, x0, x3);
		let t16: R<1>;
		let t17 = bits(&live);
		if t17.count_ones() <= 2 {
			let t18 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t19 = core::mem::transmute::<R<1>, [u32; 8]>(t12);
			let t20 = core::mem::transmute::<R<1>, [u32; 8]>(t14);
			let t21 = core::mem::transmute::<R<2>, [u32; 16]>(t15);
			let mut t22 = [0u32; 8];
			let mut t23 = t17;
			while t23 != 0 {
				let j = t23.trailing_zeros() as usize;
				t23 &= t23 - 1;
				let t24 = i71ccc3968c3258ec(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8, t19[j], t20[j], ((t21[8 + j] as u64) << 32 | t21[j] as u64) as i64);
				t22[j] = t24;
			}
			t16 = core::mem::transmute::<[u32; 8], R<1>>(t22);
		} else {
			t16 = i5f72a46661748bb1(l, lid0, live, x1, t12, t14, t15);
		}
		res = R([vbslq_u32(live[0], t16[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wv_cell`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic942b5ce8c0200df(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: i64, x3: u32, x4: u32, x5: u32) -> R<2> {
	let [mut x6, mut x7] = [Z1; 2];
	let mut x8 = Z2;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	if ((x5) == (0u32)) {
		res = splat64(x2 as u64);
		return res;
	}
	if ((x3) == (6u32)) {
		let t0: u32;
		if ((x5) == (1u32)) {
			t0 = 320u32;
		} else {
			t0 = 324u32;
		}
		res = splat64((((x1.wrapping_add(16usize) as *const *const u8).read_unaligned().wrapping_add((t0 as u64) as usize) as *const u32).read_unaligned() as i64) as u64);
		return res;
	}
	let mut t1: bool = x3 <= 1u32;
	if t1 {
		t1 = x5 == 2u32;
	}
	if t1 {
		let t2 = id93b383fcb895123(l, lid0, live, x1, x4);
		let t3 = splat(4u32);
		let t4: R<1> = R([vmulq_u32(t3[0], t2[0])]);
		let t5 = splat(608u32);
		let t6: R<1> = R([vaddq_u32(t5[0], t4[0])]);
		let t7 = ix_on(live, t6);
		let t8 = ld_u32(x0 as *const u8, t7, 1);
		res = cat_w(lo(t8), Z1);
		return res;
	}
	let mut t9: bool = x3 == 0u32;
	if t9 {
		t9 = x5 == 3u32;
	}
	if t9 {
		let t10 = ic9547b89660574b4(l, lid0, live, (x1.wrapping_add(8usize) as *const *const u8).read_unaligned(), x1.wrapping_add(40usize), x4);
		res = cat_w(lo(t10), Z1);
		return res;
	}
	let mut t11: bool = x3 == 0u32;
	if t11 {
		t11 = x5 == 4u32;
	}
	if t11 {
		let t12 = ie5f5e6748fa9c4c4(l, lid0, live, (x1.wrapping_add(8usize) as *const *const u8).read_unaligned(), x1.wrapping_add(40usize), x4);
		res = cat_w(lo(t12), Z1);
		return res;
	}
	let mut t13: bool = x3 == 2u32;
	if !t13 {
		t13 = x3 == 3u32;
	}
	let mut t14: bool = t13;
	if t14 {
		t14 = x5 == 1u32;
	}
	if t14 {
		x6 = id118a89769277ec0(l, lid0, live, x1, x4);
		let t15 = splat(4294967295u32);
		let t16: R<1> = R([vceqq_u32(x6[0], t15[0])]);
		let mut t17 = Z2;
		let t18: R<1> = R([vandq_u32(live[0], t16[0])]);
		let t19: R<1> = R([vbicq_u32(live[0], t16[0])]);
		{
			let t20 = splat64(((-1i32) as i64) as u64);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t18[0], t20[r], t17[r])));
		}
		{
			let t21 = cat_w(lo(x6), Z1);
			t17 = R(core::array::from_fn(|r| vbslq_u32(t19[0], t21[r], t17[r])));
		}
		res = t17;
		return res;
	}
	let mut t22: bool = x3 == 2u32;
	if t22 {
		t22 = x5 == 2u32;
	}
	if t22 {
		let t23 = i36459058a5d01fbd(l, lid0, live, x1, x4);
		let t24 = splat(111u32);
		let t25: R<1> = R([vaddq_u32(t24[0], t23[0])]);
		let t26 = splat(4u32);
		let t27: R<1> = R([vmulq_u32(t26[0], t25[0])]);
		let t28 = splat(608u32);
		let t29: R<1> = R([vaddq_u32(t28[0], t27[0])]);
		let t30 = ix_on(live, t29);
		let t31 = ld_u32(x0 as *const u8, t30, 1);
		res = cat_w(lo(t31), Z1);
		return res;
	}
	let mut t32: bool = x3 == 3u32;
	if t32 {
		t32 = x5 == 3u32;
	}
	if t32 {
		x7 = id118a89769277ec0(l, lid0, live, x1, x4);
		let t33 = splat(4294967295u32);
		let t34: R<1> = R([vceqq_u32(x7[0], t33[0])]);
		let mut t35 = Z2;
		let t36: R<1> = R([vandq_u32(live[0], t34[0])]);
		let t37: R<1> = R([vbicq_u32(live[0], t34[0])]);
		{
			let t38 = splat64(((-1i32) as i64) as u64);
			t35 = R(core::array::from_fn(|r| vbslq_u32(t36[0], t38[r], t35[r])));
		}
		if any(&t37) {
			let t39: R<2>;
			let t40 = bits(&t37);
			if t40.count_ones() <= 2 {
				let t41 = core::mem::transmute::<R<1>, [u32; 8]>(x7);
				let mut t42 = [0u32; 16];
				let mut t43 = t40;
				while t43 != 0 {
					let j = t43.trailing_zeros() as usize;
					t43 &= t43 - 1;
					let t44 = if02e9744ff6b5877(l, lid0, splat(u32::MAX), x1, t41[j], x4);
					t42[j] = vgetq_lane_u32::<0>(t44[0]);
					t42[8 + j] = vgetq_lane_u32::<0>(t44[1]);
				}
				t39 = core::mem::transmute::<[u32; 16], R<2>>(t42);
			} else {
				let t45 = splat64(x1 as usize as u64);
				let t46 = splat(x4);
				t39 = i7c9c9e01591edecf(l, lid0, t37, t45, x7, t46);
			}
			t35 = R(core::array::from_fn(|r| vbslq_u32(t37[0], t39[r], t35[r])));
		}
		res = t35;
		return res;
	}
	let mut t47: bool = x3 == 4u32;
	if t47 {
		t47 = x5 == 2u32;
	}
	if t47 {
		let t48 = i1cba9b614f67d330(l, lid0, live, x1, x4);
		res = splat64((t48 as i64) as u64);
		return res;
	}
	let mut t49: bool = x3 == 5u32;
	if t49 {
		t49 = x5 == 2u32;
	}
	if t49 {
		x8 = splat64(0i64 as u64);
		let t50 = splat64(x1 as usize as u64);
		let t51 = splat(x4);
		let t52 = i486a797b39b7cce7(l, lid0, live, t50, t51, &mut x8);
		let t53: R<1> = R([vandq_u32(live[0], t52[0])]);
		{
			res = R(core::array::from_fn(|r| vbslq_u32(t53[0], x8[r], res[r])));
			live = R([vbicq_u32(live[0], t53[0])]);
		}
		if any(&live) {
			let t54: R<1>;
			let t55 = bits(&live);
			if t55.count_ones() <= 2 {
				let mut t56 = [0u32; 8];
				let mut t57 = t55;
				while t57 != 0 {
					let j = t57.trailing_zeros() as usize;
					t57 &= t57 - 1;
					let t58 = i32bf6400d51ced76(l, lid0, splat(u32::MAX), x1, x4);
					t56[j] = t58;
				}
				t54 = core::mem::transmute::<[u32; 8], R<1>>(t56);
			} else {
				let t59 = i32bf6400d51ced76(l, lid0, live, x1, x4);
				t54 = splat(t59);
			}
			let t60 = cat_w(lo(t54), Z1);
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t60[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	if any(&live) {
		let t61 = splat64((x4 as i64) as u64);
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t61[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `clif_f16_start`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9547b89660574b4(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: u32) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = i7695187dc5b9870f(l, lid0, live, x0, x1, x2);
	let t1: u32 = (x1.wrapping_add((92u32.checked_div(4u32).unwrap_or(0) as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned();
	let t2 = splat(t1);
	res = idac1e0f63776b4cc(l, lid0, live, t0, t2);
	return res;
}

/// `k0_pass_header_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9b2a2b6cf15b18b(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `packed_col`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9c37b461257cb30(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> *const u8 {
	let mut live = k;
	let mut res: *const u8 = core::ptr::null();
	let t0 = idbd574e8f70b9cd0(l, lid0, live, x0, 32u32, 8u32);
	res = x0.wrapping_add((t0 as u64) as usize).wrapping_add((x1.wrapping_mul(136u32) as u64) as usize);
	return res;
}

/// `refs_header_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9c5ec104d5cbdcc(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `layer_kills`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9c97a18f7cd0212(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<2>, x2: R<1>) -> R<1> {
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
			i468a533547b74c1d(l, lid0, t27, a2, 1u32);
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

/// `uglycl_gate_run_items_n`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9d4602055362e9e(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	res = 1u32;
	return res;
}

/// `k0_pass_count_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica6d3d3302685e2d(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ie455c9b78b38a967(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ie455c9b78b38a967(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wv_proposed`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica6edae9baab5bed(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<2>, x4: R<1>) -> R<1> {
	let mut x13 = [[0u8; 208]; 8];
	let mut x8: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x9, mut x10, mut x11, mut x12, mut x14] = [Z1; 8];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 120);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 120);
	let t5 = i7c06c1558ed043dc(l, lid0, live, t4, x2);
	x5 = id5731f759ce68c43(l, lid0, live, t2, t5);
	let t6 = ix_on(live, t0);
	let t7 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t6, 120);
	x6 = i4e7f85ed6c92bde8(l, lid0, live, t7, x2);
	let t8 = Z1;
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
	let t21 = iad5df55d7c5124bd(l, lid0, live, t20, x1);
	let t22 = splat(4294967295u32);
	let t23 = i1a56240d19f65836(l, lid0, live, t10, t12, t14, t16, t18, x0b.wrapping_add(40u64 as usize), x0i, t21, t22, t8, t8, t8, t22);
	let t24 = ix_on(live, t0);
	let t25 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t24, 120);
	let t26 = ix_on(live, t0);
	let t27 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t26, 120);
	let t28 = ix_on(live, t0);
	let t29 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t28, 120);
	let t30 = splat(2u32);
	let t31 = i5eb6b67aede8ef98(l, lid0, live, t27, t29, t30);
	let t32: R<1> = R([t31[0]]);
	let t33 = t25 + cat_w(t32, Z1);
	let t34 = lda_u32(t33, live);
	x9 = i4761ca19c80b7dfd(l, lid0, live, t23.as_ptr() as *const u8, 0u32, x5, x6, t34);
	let t35: R<1> = R([vceqq_u32(x9[0], t22[0])]);
	let t36: R<1> = R([vandq_u32(live[0], t35[0])]);
	{
		res = R([vbslq_u32(t36[0], t8[0], res[0])]);
		live = R([vbicq_u32(live[0], t36[0])]);
	}
	if any(&live) {
		let t37 = splat(4u32);
		x10 = R([vceqq_u32(x6[0], t37[0])]);
		let t38 = ix_on(live, t0);
		let t39 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t38, 120);
		let t40: R<1>;
		let t41 = bits(&live);
		if t41.count_ones() <= 2 {
			let t42 = core::mem::transmute::<R<2>, [u32; 16]>(t39);
			let t43 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
			let mut t44 = [0u32; 8];
			let mut t45 = t41;
			while t45 != 0 {
				let j = t45.trailing_zeros() as usize;
				t45 &= t45 - 1;
				let t46 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t42[8 + j] as u64) << 32 | t42[j] as u64) as usize as *const u8, t43[j], 2u32);
				t44[j] = t46;
			}
			t40 = core::mem::transmute::<[u32; 8], R<1>>(t44);
		} else {
			t40 = i5fc9e3d704c246fd(l, lid0, live, t39, x5, 2u32);
		}
		x11 = t40;
		let t47: R<1> = R([vceqq_u32(x11[0], t22[0])]);
		let t48: R<1> = R([vandq_u32(x10[0], t47[0])]);
		let t49: R<1> = R([vandq_u32(live[0], t48[0])]);
		{
			res = R([vbslq_u32(t49[0], t8[0], res[0])]);
			live = R([vbicq_u32(live[0], t49[0])]);
		}
		if any(&live) {
			let mut t50 = Z1;
			let t51: R<1> = R([vandq_u32(live[0], x10[0])]);
			let t52: R<1> = R([vbicq_u32(live[0], x10[0])]);
			if any(&t51) {
				let t53 = ix_on(t51, t0);
				let t54 = ld_u64(x0b as *const u8, t53, 120);
				let t55: R<1>;
				let t56 = bits(&t51);
				if t56.count_ones() <= 2 {
					let t57 = core::mem::transmute::<R<2>, [u32; 16]>(t54);
					let t58 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
					let mut t59 = [0u32; 8];
					let mut t60 = t56;
					while t60 != 0 {
						let j = t60.trailing_zeros() as usize;
						t60 &= t60 - 1;
						let t61 = i9301eb663a8d2ccb(l, lid0, splat(u32::MAX), ((t57[8 + j] as u64) << 32 | t57[j] as u64) as usize as *const u8, t58[j]);
						t59[j] = vgetq_lane_u32::<0>(t61[0]);
					}
					t55 = core::mem::transmute::<[u32; 8], R<1>>(t59);
				} else {
					t55 = ia931b8b27c609d86(l, lid0, t51, t54, x11);
				}
				t50 = R([vbslq_u32(t51[0], t55[0], t50[0])]);
			}
			{
				t50 = R([vbslq_u32(t52[0], t8[0], t50[0])]);
			}
			x12 = t50;
			let t62 = iddc85b22e4096544(l, lid0, live, t23.as_ptr() as *const u8, 0u32, x2, x5, x9);
			let t63 = core::mem::transmute::<R<1>, [u32; 8]>(live);
			for j in 0..8 { if t63[j] != 0 { core::ptr::copy(((t62.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)), ((x13.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(208)) as *mut u8, 208); } }
			x14 = idbb6018b887d2e5d(l, lid0, live, x13.as_mut_ptr() as *const u8, 0u32);
			let mut t64 = live;
			loop {
				let t65: R<1> = R([vcneq_u32(x14[0], t22[0])]);
				t64 = R([vandq_u32(t64[0], t65[0])]);
				if !any(&t64) { break; }
				let mut t66 = Z1;
				let t67: R<1> = R([vandq_u32(t64[0], x10[0])]);
				let mut t68: R<1> = x10;
				if any(&t67) {
					let t69: R<1> = R([vcgeq_u32(x14[0], x12[0])]);
					let t70: R<1> = R([vbicq_u32(t67[0], t69[0])]);
					let mut t71: R<1> = t69;
					if any(&t70) {
						let t72 = ix_on(t70, t0);
						let t73 = ld_u64(x0b as *const u8, t72, 120);
						let t74 = i528d0ba5eb22eeb9(l, lid0, t70, t73, x11, x14);
						let t75: R<1> = R([vmvnq_u32(t74[0])]);
						t71 = R([vbslq_u32(t70[0], t75[0], t71[0])]);
					}
					t68 = R([vbslq_u32(t67[0], t71[0], t68[0])]);
				}
				let t76: R<1> = R([vandq_u32(t64[0], t68[0])]);
				if any(&t76) {
					t66 = R([vorrq_u32(t66[0], t76[0])]);
				}
				let t77: R<1> = R([vbicq_u32(vandq_u32(t64[0], live[0]), t66[0])]);
				if any(&t77) {
					let t78 = ifbc94761d64ae89d(l, lid0, t77, t23.as_ptr() as *const u8, 0u32, x2, x5, x9, x14);
					let t79: R<1> = R([vmvnq_u32(t78[0])]);
					let t80: R<1> = R([vandq_u32(t77[0], t79[0])]);
					if any(&t80) {
						t66 = R([vorrq_u32(t66[0], t80[0])]);
					}
					let t81: R<1> = R([vbicq_u32(vandq_u32(t77[0], live[0]), t66[0])]);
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
						let t94: R<1>;
						let t95 = bits(&t81);
						if t95.count_ones() <= 2 {
							let t96 = core::mem::transmute::<R<2>, [u32; 16]>(t93);
							let t97 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
							let mut t98 = [0u32; 8];
							let mut t99 = t95;
							while t99 != 0 {
								let j = t99.trailing_zeros() as usize;
								t99 &= t99 - 1;
								let t100 = ic5dbd219deeb38f0(l, lid0, splat(u32::MAX), ((t96[8 + j] as u64) << 32 | t96[j] as u64) as usize as *const u8, t97[j]);
								t98[j] = t100;
							}
							t94 = core::mem::transmute::<[u32; 8], R<1>>(t98);
						} else {
							t94 = iad5df55d7c5124bd(l, lid0, t81, t93, x1);
						}
						let t101 = i1a56240d19f65836(l, lid0, t81, t83, t85, t87, t89, t91, x0b.wrapping_add(40u64 as usize), x0i, t22, x2, x5, x9, x14, t94);
						let t102: R<1> = R([vaddq_u32(x4[0], x7[0])]);
						let t103 = i9f0084b2d1c3ef34(l, lid0, t81, t101.as_ptr() as *const u8, 0u32, x1, 0i32 != 0, x3, t102);
						let t104: R<1> = R([vaddq_u32(x7[0], t103[0])]);
						x7 = R([vbslq_u32(t81[0], t104[0], x7[0])]);
					}
				}
				let t105: R<1> = R([vandq_u32(t64[0], live[0])]);
				let t106 = idbb6018b887d2e5d(l, lid0, t105, x13.as_mut_ptr() as *const u8, 0u32);
				x14 = R([vbslq_u32(t105[0], t106[0], x14[0])]);
			}
			res = R([vbslq_u32(live[0], x7[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `rl_cell`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica9710b0a36b9977(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<1>, x3: R<1>, x4: R<1>, x5: R<1>) -> R<2> {
	let mut x7: [R<2>; 4] = [Z2; 4];
	let mut x9: [R<1>; 3] = [Z1; 3];
	let mut x8: u32 = 0;
	let mut x6 = Z1;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	x6 = i7c5854f00846a4b7(l, lid0, live, x1, x2, x5);
	let t0 = splat(4294967295u32);
	let t1: R<1> = R([vcneq_u32(x6[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	if any(&t2) {
		let t3 = ie66e47c31f67939d(l, lid0, t2, x0, x3, x4, x6);
		res = R(core::array::from_fn(|r| vbslq_u32(t2[0], t3[r], res[r])));
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		x8 = 0u32;
		loop {
			if !(x8 < 4u32) { break; }
			let t4 = splat(11u32.wrapping_add(x8));
			let t5 = ie66e47c31f67939d(l, lid0, live, x0, x3, x4, t4);
			let t6 = (x8 as u64).wrapping_mul(8u64) as usize / 8;
			x7[t6] = R(core::array::from_fn(|r| vbslq_u32(live[0], t5[r], x7[t6][r])));
			let t7 = x8;
			x8 = x8.wrapping_add(1u32);
		}
		let t8: R<1>;
		let t9 = bits(&live);
		if t9.count_ones() <= 2 {
			let t10 = core::mem::transmute::<R<2>, [u32; 16]>(x1);
			let t11 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let mut t12 = [0u32; 8];
			let mut t13 = t9;
			while t13 != 0 {
				let j = t13.trailing_zeros() as usize;
				t13 &= t13 - 1;
				let t14 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t10[8 + j] as u64) << 32 | t10[j] as u64) as usize as *const u8, t11[j], 6u32);
				t12[j] = t14;
			}
			t8 = core::mem::transmute::<[u32; 8], R<1>>(t12);
		} else {
			t8 = i5fc9e3d704c246fd(l, lid0, live, x1, x2, 6u32);
		}
		let t15 = iffd8c6d8b107631e(l, lid0, live, x0, t8, &mut x7, &mut x9);
		let t16: R<1> = R([vmvnq_u32(t15[0])]);
		let t17: R<1> = R([vandq_u32(live[0], t16[0])]);
		{
			let t18 = splat64(0i64 as u64);
			res = R(core::array::from_fn(|r| vbslq_u32(t17[0], t18[r], res[r])));
			live = R([vbicq_u32(live[0], t17[0])]);
		}
		if any(&live) {
			let t19: R<2>;
			let t20 = bits(&live);
			if t20.count_ones() <= 2 {
				let t21 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t22 = core::mem::transmute::<R<1>, [u32; 8]>(x9[0]);
				let mut t23 = [0u32; 16];
				let mut t24 = t20;
				while t24 != 0 {
					let j = t24.trailing_zeros() as usize;
					t24 &= t24 - 1;
					let t25 = i23fa898e87babca6(l, lid0, splat(u32::MAX), ((t21[8 + j] as u64) << 32 | t21[j] as u64) as usize as *const u8, t22[j]);
					let t26: u64 = t25 as usize as u64;
					t23[j] = t26 as u32;
					t23[8 + j] = (t26 >> 32) as u32;
				}
				t19 = core::mem::transmute::<[u32; 16], R<2>>(t23);
			} else {
				t19 = i46ba30499d95dd4a(l, lid0, live, x0, x9[0]);
			}
			let t27 = splat(324u32);
			let t28: R<1> = R([vaddq_u32(x9[1][0], t27[0])]);
			let t29: R<1> = R([t28[0]]);
			let t30 = t19 + cat_w(t29, Z1);
			let t31 = lda_u32(t30, live);
			let t32 = cat_w(lo(t31), Z1);
			res = R(core::array::from_fn(|r| vbslq_u32(live[0], t32[r], res[r])));
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `runs_index`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icab140079632206c(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) {
	let mut x9: u32 = 0;
	let mut x13: u32 = 0;
	let [mut x5, mut x6, mut x7, mut x8, mut x10, mut x12, mut x14, mut x16, mut x18, mut x19, mut x21, mut x22, mut x24, mut x25] = [Z1; 14];
	let [mut x3, mut x4, mut x11, mut x15, mut x17, mut x20, mut x23] = [Z2; 7];
	let mut live = k;
	if !any(&live) { return; }
	x3 = i114086e47bc78d80(l, lid0, live, x0, x1);
	i072aa7279677628a(l, lid0, live);
	x4 = i57147dbb4485bbdb(l, lid0, live, x0);
	let t0 = addrs_w(x4, live);
	let t1 = x0 + splat64(632u64);
	x5 = lda_u32(t1, live);
	let t2: R<1> = R([x3[0]]);
	x6 = R([vandq_u32(t2[0], x5[0])]);
	x7 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
	let mut t3 = live;
	let mut t4 = Z1;
	loop {
		let t5 = splat(if true { u32::MAX } else { 0 });
		t3 = R([vandq_u32(vbicq_u32(t3[0], t4[0]), t5[0])]);
		if !any(&t3) { break; }
		let mut t6 = Z1;
		let t7: R<1> = R([vshlq_n_u32::<2>(x6[0])]);
		let t8: R<1> = R([vshrq_n_u32::<30>(x6[0])]);
		let t9 = cat_w(t7, t8);
		let t10 = x4 + t9;
		let t11: R<1>;
		let t12 = bits(&t3);
		if t12.count_ones() <= 2 {
			let t13 = core::mem::transmute::<R<2>, [u32; 16]>(t10);
			let mut t14 = [0u32; 8];
			let mut t15 = t12;
			while t15 != 0 {
				let j = t15.trailing_zeros() as usize;
				t15 &= t15 - 1;
				let t16 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t13[8 + j] as u64) << 32 | t13[j] as u64) as u64 as usize as *const u8);
				t14[j] = t16;
			}
			t11 = core::mem::transmute::<[u32; 8], R<1>>(t14);
		} else {
			t11 = i37864869d0862691(l, lid0, t3, t10);
		}
		x8 = t11;
		let t17 = Z1;
		let t18: R<1> = R([vceqq_u32(x8[0], t17[0])]);
		let t19: R<1> = R([vandq_u32(t3[0], t18[0])]);
		if any(&t19) {
			let t20: R<1> = R([vshlq_n_u32::<2>(x6[0])]);
			let t21: R<1> = R([vshrq_n_u32::<30>(x6[0])]);
			let t22 = cat_w(t20, t21);
			let t23 = x4 + t22;
			let t24 = splat(1u32);
			let t25: R<1> = R([vaddq_u32(x1[0], t24[0])]);
			let t26 = ifa235788f3a6c942(l, lid0, t19, t23, t17, t25);
			x8 = R([vbslq_u32(t19[0], t26[0], x8[0])]);
			let t27: R<1> = R([vceqq_u32(x8[0], t17[0])]);
			let t28: R<1> = R([vandq_u32(t19[0], t27[0])]);
			if any(&t28) {
				let t29 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
				x7 = R([vbslq_u32(t28[0], t29[0], x7[0])]);
				t4 = R([vorrq_u32(t4[0], t28[0])]);
			}
			let t30: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t19[0], live[0]), t4[0]), t6[0])]);
			if any(&t30) {
				let t31 = splat(4294967295u32);
				let t32: R<1> = R([vceqq_u32(x8[0], t31[0])]);
				let t33: R<1> = R([vandq_u32(t30[0], t32[0])]);
				if any(&t33) {
					t6 = R([vorrq_u32(t6[0], t33[0])]);
				}
			}
		}
		let t34: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t3[0], live[0]), t4[0]), t6[0])]);
		if any(&t34) {
			let t35 = bits(&t34);
			if t35.count_ones() <= 2 {
				let mut t36 = t35;
				while t36 != 0 {
					let j = t36.trailing_zeros() as usize;
					t36 &= t36 - 1;
					i072aa7279677628a(l, lid0, splat(u32::MAX));
				}
			} else {
				i072aa7279677628a(l, lid0, t34);
			}
			let t37 = splat(1u32);
			let t38: R<1> = R([vsubq_u32(x8[0], t37[0])]);
			let t39: R<1>;
			let t40 = bits(&t34);
			if t40.count_ones() <= 2 {
				let t41 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t42 = core::mem::transmute::<R<1>, [u32; 8]>(t38);
				let t43 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t44 = [0u32; 8];
				let mut t45 = t40;
				while t45 != 0 {
					let j = t45.trailing_zeros() as usize;
					t45 &= t45 - 1;
					let t46 = i796fff9e652aac03(l, lid0, splat(u32::MAX), ((t41[8 + j] as u64) << 32 | t41[j] as u64) as usize as *const u8, t42[j], t43[j]);
					t44[j] = if t46 { u32::MAX } else { 0 };
				}
				t39 = core::mem::transmute::<[u32; 8], R<1>>(t44);
			} else {
				t39 = i39d22d4a3cbc8516(l, lid0, t34, x0, t38, x1);
			}
			let t47: R<1> = R([vandq_u32(t34[0], t39[0])]);
			if any(&t47) {
				t4 = R([vorrq_u32(t4[0], t47[0])]);
			}
			let t48: R<1> = R([vbicq_u32(vbicq_u32(vandq_u32(t34[0], live[0]), t4[0]), t6[0])]);
			if any(&t48) {
				let t49: R<1> = R([vaddq_u32(x6[0], t37[0])]);
				let t50: R<1> = R([vandq_u32(t49[0], x5[0])]);
				x6 = R([vbslq_u32(t48[0], t50[0], x6[0])]);
			}
		}
		let t51: R<1> = R([vbicq_u32(vandq_u32(t3[0], live[0]), t4[0])]);
	}
	let t52 = x0 + splat64(608u64);
	let t53 = lda_u64(t52, live);
	let t54 = splat(4u32);
	let t55: R<1> = R([vmulq_u32(t54[0], x1[0])]);
	let t56: R<1> = R([t55[0]]);
	let t57 = t53 + cat_w(t56, Z1);
	let t58 = x0 + t57;
	sta_u32(t58, live, x6);
	let t59: R<1> = R([vandq_u32(live[0], x7[0])]);
	if any(&t59) {
		x9 = 0u32;
		let t60: R<1>;
		let t61 = bits(&t59);
		if t61.count_ones() <= 2 {
			let t62 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let mut t63 = [0u32; 8];
			let mut t64 = t61;
			while t64 != 0 {
				let j = t64.trailing_zeros() as usize;
				t64 &= t64 - 1;
				let t65 = i26a8d1968575724a(l, lid0, splat(u32::MAX), ((t62[8 + j] as u64) << 32 | t62[j] as u64) as usize as *const u8);
				t63[j] = t65;
			}
			t60 = core::mem::transmute::<[u32; 8], R<1>>(t63);
		} else {
			t60 = i6cd760f636978dbc(l, lid0, t59, x0);
		}
		x10 = t60;
		let mut t66 = t59;
		loop {
			let t67 = splat(x9);
			let t68: R<1> = R([vcltq_u32(t67[0], x10[0])]);
			t66 = R([vandq_u32(t66[0], t68[0])]);
			if !any(&t66) { break; }
			let mut t69 = Z1;
			let t70 = x0 + splat64(648u32.wrapping_add(8u32.wrapping_mul(x9)) as u64);
			x11 = lda_u64(t70, t66);
			let t71 = eq64(x11, splat64(0u64));
			let t72: R<1> = R([vandq_u32(t66[0], t71[0])]);
			if any(&t72) {
				t69 = R([vorrq_u32(t69[0], t72[0])]);
			}
			let t73: R<1> = R([vbicq_u32(vandq_u32(t66[0], live[0]), t69[0])]);
			if any(&t73) {
				let t74 = x0 + x11;
				let t75: R<2>;
				let t76 = bits(&t73);
				if t76.count_ones() <= 2 {
					let t77 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
					let t78 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
					let mut t79 = [0u32; 16];
					let mut t80 = t76;
					while t80 != 0 {
						let j = t80.trailing_zeros() as usize;
						t80 &= t80 - 1;
						let t81 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t77[8 + j] as u64) << 32 | t77[j] as u64) as usize as *const u8, t78[j], x9);
						let t82: u64 = t81 as u64;
						t79[j] = t82 as u32;
						t79[8 + j] = (t82 >> 32) as u32;
					}
					t75 = core::mem::transmute::<[u32; 16], R<2>>(t79);
				} else {
					let t83 = splat(x9);
					t75 = ida10d64194e4ab8c(l, lid0, t73, x0, x1, t83);
				}
				let t84: R<1>;
				let t85 = bits(&t73);
				if t85.count_ones() <= 2 {
					let t86 = core::mem::transmute::<R<2>, [u32; 16]>(t75);
					let t87 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
					let mut t88 = [0u32; 8];
					let mut t89 = t85;
					while t89 != 0 {
						let j = t89.trailing_zeros() as usize;
						t89 &= t89 - 1;
						let t90 = i87318ad3e22927be(l, lid0, splat(u32::MAX), ((t86[8 + j] as u64) << 32 | t86[j] as u64) as i64, t87[j]);
						t88[j] = t90;
					}
					t84 = core::mem::transmute::<[u32; 8], R<1>>(t88);
				} else {
					t84 = i3e5aa0d5c66006d2(l, lid0, t73, t75, x5);
				}
				let t91: R<1> = R([vshlq_n_u32::<2>(t84[0])]);
				let t92: R<1> = R([vshrq_n_u32::<30>(t84[0])]);
				let t93 = cat_w(t91, t92);
				let t94 = t74 + t93;
				let t95 = splat(1u32);
				let t96: R<1> = R([vaddq_u32(x1[0], t95[0])]);
				x12 = ie38ad06321b9039b(l, lid0, t73, t94, t96);
				let t97: R<2>;
				let t98 = bits(&t73);
				if t98.count_ones() <= 2 {
					let t99 = core::mem::transmute::<R<2>, [u32; 16]>(x11);
					let t100 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
					let mut t101 = [0u32; 16];
					let mut t102 = t98;
					while t102 != 0 {
						let j = t102.trailing_zeros() as usize;
						t102 &= t102 - 1;
						let t103 = i76770aa9d4fe605b(l, lid0, splat(u32::MAX), (t99[8 + j] as u64) << 32 | t99[j] as u64, t100[j]);
						let t104: u64 = t103;
						t101[j] = t104 as u32;
						t101[8 + j] = (t104 >> 32) as u32;
					}
					t97 = core::mem::transmute::<[u32; 16], R<2>>(t101);
				} else {
					t97 = i37f75ddbc29308b4(l, lid0, t73, x11, x5);
				}
				let t105: R<1> = R([vmulq_u32(t54[0], x1[0])]);
				let t106: R<1> = R([t105[0]]);
				let t107 = t97 + cat_w(t106, Z1);
				let t108 = x0 + t107;
				sta_u32(t108, t73, x12);
			}
			let t109: R<1> = R([vandq_u32(t66[0], live[0])]);
			let t110 = x9;
			x9 = x9.wrapping_add(1u32);
		}
	}
	let t111 = splat(0i32 as u32);
	let t112: R<1> = R([vcgtq_s32(vreinterpretq_s32_u32(x2[0]), vreinterpretq_s32_u32(t111[0]))]);
	let t113: R<1> = R([vandq_u32(live[0], t112[0])]);
	{
		x13 = 0u32;
		let t114: R<1>;
		let t115 = bits(&t113);
		if t115.count_ones() <= 2 {
			let t116 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let mut t117 = [0u32; 8];
			let mut t118 = t115;
			while t118 != 0 {
				let j = t118.trailing_zeros() as usize;
				t118 &= t118 - 1;
				let t119 = i26a8d1968575724a(l, lid0, splat(u32::MAX), ((t116[8 + j] as u64) << 32 | t116[j] as u64) as usize as *const u8);
				t117[j] = t119;
			}
			t114 = core::mem::transmute::<[u32; 8], R<1>>(t117);
		} else {
			t114 = i6cd760f636978dbc(l, lid0, t113, x0);
		}
		x14 = t114;
		let mut t120 = t113;
		loop {
			let t121 = splat(x13);
			let t122: R<1> = R([vcltq_u32(t121[0], x14[0])]);
			t120 = R([vandq_u32(t120[0], t122[0])]);
			if !any(&t120) { break; }
			let t123: R<2>;
			let t124 = bits(&t120);
			if t124.count_ones() <= 2 {
				let t125 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let t126 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t127 = [0u32; 16];
				let mut t128 = t124;
				while t128 != 0 {
					let j = t128.trailing_zeros() as usize;
					t128 &= t128 - 1;
					let t129 = i4f183bad7316eb74(l, lid0, splat(u32::MAX), ((t125[8 + j] as u64) << 32 | t125[j] as u64) as usize as *const u8, t126[j], x13);
					let t130: u64 = t129 as u64;
					t127[j] = t130 as u32;
					t127[8 + j] = (t130 >> 32) as u32;
				}
				t123 = core::mem::transmute::<[u32; 16], R<2>>(t127);
			} else {
				let t131 = splat(x13);
				t123 = ida10d64194e4ab8c(l, lid0, t120, x0, x1, t131);
			}
			x15 = t123;
			let t132 = x0 + splat64(376u32.wrapping_add(x13) as u64);
			let t133 = lda_u8(t132, t120);
			let t134 = splat(1u32);
			x16 = R([vceqq_u32(t133[0], t134[0])]);
			x17 = x15 ^ splat64(9223372036854775808u64);
			let mut t135 = Z1;
			let t136: R<1> = R([vandq_u32(t120[0], x16[0])]);
			let t137: R<1> = R([vbicq_u32(t120[0], x16[0])]);
			{
				let t138: R<1> = R([x17[0]]);
				t135 = R([vbslq_u32(t136[0], t138[0], t135[0])]);
			}
			{
				let t139: R<1> = R([x15[0]]);
				let t140 = splat(2147483648u32);
				let t141: R<1> = R([veorq_u32(t139[0], t140[0])]);
				t135 = R([vbslq_u32(t137[0], t141[0], t135[0])]);
			}
			x18 = t135;
			let mut t142 = Z1;
			let t143: R<1> = R([vandq_u32(t120[0], x16[0])]);
			let t144: R<1> = R([vbicq_u32(t120[0], x16[0])]);
			{
				let t145 = shr64(x17, 32u64 as u32);
				let t146: R<1> = R([t145[0]]);
				t142 = R([vbslq_u32(t143[0], t146[0], t142[0])]);
			}
			{
				let t147 = Z1;
				t142 = R([vbslq_u32(t144[0], t147[0], t142[0])]);
			}
			x19 = t142;
			let t148 = x0 + splat64(776u64);
			x20 = t148 + splat64(16u32.wrapping_mul(x13) as u64);
			let t149 = addrs_w(x20, t120);
			let t150: R<1>;
			let t151 = bits(&t120);
			if t151.count_ones() <= 2 {
				let t152 = core::mem::transmute::<R<2>, [u32; 16]>(x20);
				let mut t153 = [0u32; 8];
				let mut t154 = t151;
				while t154 != 0 {
					let j = t154.trailing_zeros() as usize;
					t154 &= t154 - 1;
					let t155 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t152[8 + j] as u64) << 32 | t152[j] as u64) as usize as *const u8);
					t153[j] = t155;
				}
				t150 = core::mem::transmute::<[u32; 8], R<1>>(t153);
			} else {
				t150 = i37864869d0862691(l, lid0, t120, x20);
			}
			let t156: R<1> = R([vcltq_u32(x18[0], t150[0])]);
			let t157: R<1> = R([vandq_u32(t120[0], t156[0])]);
			{
				let t158 = ief8cf77f0f135748(l, lid0, t157, x20, x18);
			}
			let t159 = x20 + splat64(1u64.wrapping_mul(4u64));
			let t160: [usize; 8] = core::array::from_fn(|j| t149[j].wrapping_add(1u64.wrapping_mul(4u64) as u64 as usize));
			let t161: R<1>;
			let t162 = bits(&t120);
			if t162.count_ones() <= 2 {
				let t163 = core::mem::transmute::<R<2>, [u32; 16]>(t159);
				let mut t164 = [0u32; 8];
				let mut t165 = t162;
				while t165 != 0 {
					let j = t165.trailing_zeros() as usize;
					t165 &= t165 - 1;
					let t166 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t163[8 + j] as u64) << 32 | t163[j] as u64) as u64 as usize as *const u8);
					t164[j] = t166;
				}
				t161 = core::mem::transmute::<[u32; 8], R<1>>(t164);
			} else {
				t161 = i37864869d0862691(l, lid0, t120, t159);
			}
			let t167: R<1> = R([vcgtq_u32(x18[0], t161[0])]);
			let t168: R<1> = R([vandq_u32(t120[0], t167[0])]);
			{
				let t169 = x20 + splat64(1u64.wrapping_mul(4u64));
				let t170: [usize; 8] = core::array::from_fn(|j| t149[j].wrapping_add(1u64.wrapping_mul(4u64) as u64 as usize));
				let t171 = i44b6f6fa60418a4c(l, lid0, t168, t169, x18);
			}
			let t172 = x20 + splat64(2u64.wrapping_mul(4u64));
			let t173: [usize; 8] = core::array::from_fn(|j| t149[j].wrapping_add(2u64.wrapping_mul(4u64) as u64 as usize));
			let t174: R<1>;
			let t175 = bits(&t120);
			if t175.count_ones() <= 2 {
				let t176 = core::mem::transmute::<R<2>, [u32; 16]>(t172);
				let mut t177 = [0u32; 8];
				let mut t178 = t175;
				while t178 != 0 {
					let j = t178.trailing_zeros() as usize;
					t178 &= t178 - 1;
					let t179 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t176[8 + j] as u64) << 32 | t176[j] as u64) as u64 as usize as *const u8);
					t177[j] = t179;
				}
				t174 = core::mem::transmute::<[u32; 8], R<1>>(t177);
			} else {
				t174 = i37864869d0862691(l, lid0, t120, t172);
			}
			let t180: R<1> = R([vcltq_u32(x19[0], t174[0])]);
			let t181: R<1> = R([vandq_u32(t120[0], t180[0])]);
			{
				let t182 = x20 + splat64(2u64.wrapping_mul(4u64));
				let t183: [usize; 8] = core::array::from_fn(|j| t149[j].wrapping_add(2u64.wrapping_mul(4u64) as u64 as usize));
				let t184 = ief8cf77f0f135748(l, lid0, t181, t182, x19);
			}
			let t185 = x20 + splat64(3u64.wrapping_mul(4u64));
			let t186: [usize; 8] = core::array::from_fn(|j| t149[j].wrapping_add(3u64.wrapping_mul(4u64) as u64 as usize));
			let t187: R<1>;
			let t188 = bits(&t120);
			if t188.count_ones() <= 2 {
				let t189 = core::mem::transmute::<R<2>, [u32; 16]>(t185);
				let mut t190 = [0u32; 8];
				let mut t191 = t188;
				while t191 != 0 {
					let j = t191.trailing_zeros() as usize;
					t191 &= t191 - 1;
					let t192 = ic6a60a85d1b7b2a5(l, lid0, splat(u32::MAX), ((t189[8 + j] as u64) << 32 | t189[j] as u64) as u64 as usize as *const u8);
					t190[j] = t192;
				}
				t187 = core::mem::transmute::<[u32; 8], R<1>>(t190);
			} else {
				t187 = i37864869d0862691(l, lid0, t120, t185);
			}
			let t193: R<1> = R([vcgtq_u32(x19[0], t187[0])]);
			let t194: R<1> = R([vandq_u32(t120[0], t193[0])]);
			{
				let t195 = x20 + splat64(3u64.wrapping_mul(4u64));
				let t196: [usize; 8] = core::array::from_fn(|j| t149[j].wrapping_add(3u64.wrapping_mul(4u64) as u64 as usize));
				let t197 = i44b6f6fa60418a4c(l, lid0, t194, t195, x19);
			}
			let t198: R<1> = R([vandq_u32(t120[0], live[0])]);
			let t199 = x13;
			x13 = x13.wrapping_add(1u32);
		}
	}
	let t200 = if3dd915c981a8c52(l, lid0, live, x0);
	let t201: R<1> = R([vshlq_n_u32::<2>(x6[0])]);
	let t202: R<1> = R([vshrq_n_u32::<30>(x6[0])]);
	let t203 = cat_w(t201, t202);
	let t204 = t200 + t203;
	x21 = i71bb1b75f391f696(l, lid0, live, t204, x2);
	let t205: R<1> = R([vceqq_u32(x21[0], t111[0])]);
	let t206: R<1> = R([vcneq_u32(x2[0], t111[0])]);
	let t207: R<1> = R([vandq_u32(t205[0], t206[0])]);
	let mut t208 = Z1;
	let t209: R<1> = R([vandq_u32(live[0], t207[0])]);
	let t210: R<1> = R([vbicq_u32(live[0], t207[0])]);
	{
		let t211 = splat(1i32 as u32);
		t208 = R([vbslq_u32(t209[0], t211[0], t208[0])]);
	}
	{
		t208 = R([vbslq_u32(t210[0], t111[0], t208[0])]);
	}
	let t212: R<1> = R([vcneq_u32(x21[0], t111[0])]);
	let t213: R<1> = R([vaddq_u32(x21[0], x2[0])]);
	let t214: R<1> = R([vceqq_u32(t213[0], t111[0])]);
	let t215: R<1> = R([vandq_u32(t212[0], t214[0])]);
	let mut t216 = Z1;
	let t217: R<1> = R([vandq_u32(live[0], t215[0])]);
	let t218: R<1> = R([vbicq_u32(live[0], t215[0])]);
	{
		let t219 = splat(1i32 as u32);
		t216 = R([vbslq_u32(t217[0], t219[0], t216[0])]);
	}
	{
		t216 = R([vbslq_u32(t218[0], t111[0], t216[0])]);
	}
	x22 = R([vsubq_u32(t208[0], t216[0])]);
	let t220: R<1> = R([vcneq_u32(x22[0], t111[0])]);
	let t221: R<1> = R([vandq_u32(live[0], t220[0])]);
	{
		let t222 = x0 + splat64(644u64);
		let t223 = i71bb1b75f391f696(l, lid0, t221, t222, x22);
	}
	let t224 = sx64(x2);
	x23 = x3 * t224;
	let t225 = x0 + splat64(636u64);
	let t226: R<1> = R([x23[0]]);
	x24 = i71bb1b75f391f696(l, lid0, live, t225, t226);
	let t227: R<1> = R([x23[0]]);
	let t228: R<1> = R([vaddq_u32(x24[0], t227[0])]);
	let t229: R<1> = R([vcltq_u32(t228[0], x24[0])]);
	let mut t230 = Z1;
	let t231: R<1> = R([vandq_u32(live[0], t229[0])]);
	let t232: R<1> = R([vbicq_u32(live[0], t229[0])]);
	{
		let t233 = splat(1u32);
		t230 = R([vbslq_u32(t231[0], t233[0], t230[0])]);
	}
	{
		let t234 = Z1;
		t230 = R([vbslq_u32(t232[0], t234[0], t230[0])]);
	}
	x25 = t230;
	let t235 = x0 + splat64(640u64);
	let t236 = shr64(x23, 32u64 as u32);
	let t237: R<1> = R([t236[0]]);
	let t238: R<1> = R([vaddq_u32(t237[0], x25[0])]);
	let t239 = i71bb1b75f391f696(l, lid0, live, t235, t238);
}

/// `rr_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icab30169416d06a4(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<2>, x2: R<2>, x3: R<2>, x4: R<2>, x5: R<2>, x6: *const u8) -> [[u8; 176]; 8] {
	let mut x7 = [[0u8; 176]; 8];
	let mut live = k;
	let mut res: [[u8; 176]; 8] = [[0u8; 176]; 8];
	if !any(&live) { return res; }
	let t0 = x0 + x1;
	let t1 = iota(0u32);
	let t2 = words1(t1);
	stj_u64(live, t0, |j| ((x7.as_mut_ptr() as *const u8) as *mut u8).add(t2[j] as usize * 176));
	let t3 = x2 + x3;
	let t4 = words1(t1);
	stj_u64(live, t3, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *mut u8).add(t4[j] as usize * 176));
	let t5 = words1(t1);
	stj_u64(live, x5, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(16u64 as usize) as *mut u8).add(t5[j] as usize * 176));
	let t6 = splat64(x6 as usize as u64);
	let t7 = words1(t1);
	stj_u64(live, t6, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(24u64 as usize) as *mut u8).add(t7[j] as usize * 176));
	let t8 = splat64(0u64);
	let t9 = words1(t1);
	stj_u64(live, t8, |j| ((x7.as_mut_ptr() as *const u8).wrapping_add(32u64 as usize) as *mut u8).add(t9[j] as usize * 176));
	let t10 = ix_on(live, t1);
	let t11 = ld_u64((x7.as_mut_ptr() as *const u8).wrapping_add(8u64 as usize) as *const u8, t10, 176);
	let t12: R<1> = R([vmulq_u32(t1[0], vdupq_n_u32(176))]);
	let t13: R<1> = R([vmulhiq_u32(t1[0], vdupq_n_u32(176))]);
	let t14 = cat_w(lo(t12), lo(t13));
	let t15 = splat64((x7.as_mut_ptr() as *const u8).wrapping_add(40u64 as usize) as usize as u64) + t14;
	let t16 = cat_w(lo(t15), hi(t15));
	ifbc44c644352c743(l, lid0, live, t11, x4, t16);
	for j in 0..8 { { res[j] = (((x7.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176)) as *const [u8; 176]).read_unaligned(); } }
	return res;
}

/// `sk_unzigzag`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icb1710e31fa870c1(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> i64 {
	let mut live = k;
	let mut res: i64 = 0;
	res = (x0.wrapping_shr(1u64 as u32) as i64) ^ ((x0 & 1u64) as i64).wrapping_neg();
	return res;
}

/// `part_of`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icb38245571dbff2c(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1b: *const u8, x1i: u32, x2: R<1>) -> R<2> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z2;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 48);
	let t3 = t2 + splat64(4u64);
	x3 = lda_u32(t3, live);
	let t4 = splat(4294967295u32);
	let t5: R<1> = R([vceqq_u32(x3[0], t4[0])]);
	let mut t6 = Z2;
	let t7: R<1> = R([vandq_u32(live[0], t5[0])]);
	let t8: R<1> = R([vbicq_u32(live[0], t5[0])]);
	{
		let t9 = splat64(0i64 as u64);
		t6 = R(core::array::from_fn(|r| vbslq_u32(t7[0], t9[r], t6[r])));
	}
	if any(&t8) {
		let t10 = iota(x1i);
		let t11 = ix_on(t8, t10);
		let t12 = ld_u64(x1b as *const u8, t11, 64);
		let t13 = ix_on(t8, t10);
		let t14 = ld_u32(x1b.wrapping_add(36u64 as usize) as *const u8, t13, 64);
		let t15 = splat(4u32);
		let t16: R<1> = R([vmulq_u32(t15[0], x2[0])]);
		let t17: R<1> = R([vaddq_u32(t14[0], t16[0])]);
		let t18: R<1> = R([t17[0]]);
		let t19 = t12 + cat_w(t18, Z1);
		let t20 = lda_u32(t19, t8);
		let t21 = ie9973d9df5f86198(l, lid0, t8, x0b, x0i, t20, x3);
		t6 = R(core::array::from_fn(|r| vbslq_u32(t8[0], t21[r], t6[r])));
	}
	res = t6;
	return res;
}


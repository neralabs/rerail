//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use crate::x86::avx2::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use super::shared::*;

/// `wave_retract_header_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if5a3c6d254cd4565(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = iab5889ed5bddec01(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = iab5889ed5bddec01(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `fr_stride`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if5adf496533b22be(l: &Launch, lid0: u32, k: R<1>, x0: R<2>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = x0 + splat64(324u64);
	res = lda_u32(t0, live);
	return res;
}

/// `wv_step`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if5c1a8d9aa4812fb(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>) -> R<1> {
	let mut x6: u32 = 0;
	let [mut x3, mut x4, mut x5] = [Z1; 3];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = i8b008846a4031683(l, lid0, live, x0, x1);
	let t0 = splat(24u32);
	let t1: R<1> = R([vaddq_u32(x3[0], t0[0])]);
	let t2: R<1> = R([t1[0]]);
	let t3 = x0 + cat_w(t2, Z1);
	x4 = lda_u32(t3, live);
	let t4 = splat(48u32);
	x5 = R([vaddq_u32(x3[0], t4[0])]);
	x6 = 0u32;
	let mut t5 = live;
	loop {
		let t6 = bits(&t5);
		if t6.count_ones() <= 2 {
			let mut t7 = t6;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let mut x0_j: *const u8 = ((t8[8 + j] as u64) << 32 | t8[j] as u64) as usize as *const u8;
				let t9 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut x2_j: u32 = t9[j];
				let t10 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let mut x4_j: u32 = t10[j];
				let t11 = core::mem::transmute::<R<1>, [u32; 8]>(x5);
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
				let mut t14 = words1(x5);
				t14[j] = x5_j as u32;
				x5 = regs1(t14);
			}
			break;
		}
		let t15 = splat(x6);
		let t16: R<1> = R([vcltq_u32(t15[0], x2[0])]);
		let t17 = splat(x6);
		let t18: R<1> = R([vcltq_u32(t17[0], x4[0])]);
		let t19: R<1> = R([vandq_u32(t16[0], t18[0])]);
		t5 = R([vandq_u32(t5[0], t19[0])]);
		if !any(&t5) { break; }
		let t20 = splat(8u32);
		let t21: R<1> = R([vaddq_u32(x5[0], t20[0])]);
		let t22: R<1> = R([t21[0]]);
		let t23 = x0 + cat_w(t22, Z1);
		let t24 = lda_u32(t23, t5);
		let t25 = splat(4u32);
		let t26: R<1> = R([vmulq_u32(t25[0], t24[0])]);
		let t27: R<1> = R([vaddq_u32(t20[0], t26[0])]);
		let t28: R<1> = R([vmulq_u32(t25[0], t27[0])]);
		let t29: R<1> = R([vaddq_u32(x5[0], t28[0])]);
		x5 = R([vbslq_u32(t5[0], t29[0], x5[0])]);
		let t30: R<1> = R([vandq_u32(t5[0], live[0])]);
		let t31 = x6;
		x6 = x6.wrapping_add(1u32);
	}
	res = x5;
	return res;
}

/// `wv_xv`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if5d8b6475710a138(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: u32) -> R<2> {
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
		let t26 = ibe19898f08db31f1(l, lid0, live, x0b, x0i, x3);
		res = R(core::array::from_fn(|r| vbslq_u32(live[0], t26[r], res[r])));
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `consolidate_open_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if5dd374b840a91ad(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, arg8: *const u8, arg8_x7: *const u8, x8: u32, x9: u32, x10: u32) {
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
	let t15 = i25387e31e9d877d6(l, lid0, splat(u32::MAX), arg0, arg1, arg2, 1i32 != 0);
	let t16 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t17 = i69f60da5feb217b2(l, lid0, splat(u32::MAX), t16, (t15.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x17 = i23fa898e87babca6(l, lid0, splat(u32::MAX), arg0, (arg1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	i60e4fcb998168fd8(l, lid0, t17.as_ptr(), x9, x10, arg8);
	let t18 = iota(x9);
	let t19 = Z1;
	let t20: R<1> = R([vcneq_u32(t18[0], t19[0])]);
	let t21: R<1> = R([vmvnq_u32(t20[0])]);
	let mut t22: R<1> = t20;
	if any(&t21) {
		let t23: R<1>;
		let t24 = bits(&t21);
		if t24.count_ones() <= 2 {
			let mut t25 = [0u32; 8];
			let mut t26 = t24;
			while t26 != 0 {
				let j = t26.trailing_zeros() as usize;
				t26 &= t26 - 1;
				let t27 = if9cb0dc09e4ef856(l, lid0, splat(u32::MAX), t17.as_ptr());
				t25[j] = if t27 { u32::MAX } else { 0 };
			}
			t23 = core::mem::transmute::<[u32; 8], R<1>>(t25);
		} else {
			let t28 = if9cb0dc09e4ef856(l, lid0, t21, t17.as_ptr());
			t23 = splat(if t28 { u32::MAX } else { 0 });
		}
		t22 = R([vbslq_u32(t21[0], t23[0], t22[0])]);
	}
	{
		live = R([vbicq_u32(live[0], t22[0])]);
	}
	if any(&live) {
		let t29 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(4u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t30 = i86f4558e6ca85366(l, lid0, live, (t15.as_ptr().wrapping_add(24usize) as *const *const u8).read_unaligned(), t29, (arg2.wrapping_add(8usize) as *const u32).read_unaligned(), x17.wrapping_add(432usize));
		if !(t30) {
			i8d932a5564efb227(l, lid0, live, t17.as_ptr(), 6u32);
			return;
		}
		let t31 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
		let t32 = ibb398414e703c345(l, lid0, live, t17.as_ptr());
		let t33 = ice8caa1ae42aa2e5(l, lid0, live, t31, t15.as_ptr(), t32);
		ice00ea28bb6c504d(l, lid0, live, t15.as_ptr(), t17.as_ptr(), x17, t33.as_ptr(), 3u32, arg5);
		let t34 = i43961c6d73e6846f(l, lid0, live, arg5);
		if !(t34) {
			let t35 = i224b40db9777a11f(l, lid0, live, t15.as_ptr(), x17);
			ib37bb9af0327c48c(l, lid0, live, x17, t35.as_ptr(), arg5);
		}
		let t36 = i43961c6d73e6846f(l, lid0, live, arg5);
		if !(t36) {
			let t37 = i224b40db9777a11f(l, lid0, live, t15.as_ptr(), x17);
			i8112210e92a1cc94(l, lid0, live, t15.as_ptr(), x17, t37.as_ptr(), arg5);
		}
	}
}

/// `ch_head`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if6753cef51633a2d(l: &Launch, lid0: u32, k: R<1>, x0: u64) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	let t0: u32;
	if ((x0) == (18446744073709551615u64)) {
		t0 = 4294967295u32;
	} else {
		t0 = x0 as u32;
	}
	res = t0;
	return res;
}

/// `probe_cmp`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if6b13a3521e8319a(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1b: *const u8, x1i: u32, x2: R<1>, x3: R<1>) -> R<1> {
	let mut x4: u32 = 0;
	let [mut x5, mut x6] = [Z2; 2];
	let mut live = k;
	let mut res = Z1;
	x4 = 0u32;
	let mut t0 = live;
	loop {
		let t1 = splat(x4);
		let t2: R<1> = R([vcltq_u32(t1[0], x3[0])]);
		t0 = R([vandq_u32(t0[0], t2[0])]);
		if !any(&t0) { break; }
		let t3: R<1>;
		let t4 = bits(&t0);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let mut t6 = [0u32; 8];
			let mut t7 = t4;
			while t7 != 0 {
				let j = t7.trailing_zeros() as usize;
				t7 &= t7 - 1;
				let t8 = ia5c16cbc3ac1a6ed(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, x4);
				t6[j] = t8;
			}
			t3 = core::mem::transmute::<[u32; 8], R<1>>(t6);
		} else {
			let t9 = splat(x4);
			t3 = i046cb95311d890c8(l, lid0, t0, x0, t9);
		}
		x5 = i35defc4da4cbaf50(l, lid0, t0, x1b, x1i, x2, t3);
		let t10: R<2>;
		let t11 = bits(&t0);
		if t11.count_ones() <= 2 {
			let t12 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let mut t13 = [0u32; 16];
			let mut t14 = t11;
			while t14 != 0 {
				let j = t14.trailing_zeros() as usize;
				t14 &= t14 - 1;
				let t15 = ibbf8b7bab701af3c(l, lid0, splat(u32::MAX), ((t12[8 + j] as u64) << 32 | t12[j] as u64) as usize as *const u8, x4);
				let t16: u64 = t15 as u64;
				t13[j] = t16 as u32;
				t13[8 + j] = (t16 >> 32) as u32;
			}
			t10 = core::mem::transmute::<[u32; 16], R<2>>(t13);
		} else {
			t10 = ib450a0b110bca58b(l, lid0, t0, x0, x4);
		}
		x6 = t10;
		let t17 = ne64(x5, x6);
		let t18: R<1> = R([vandq_u32(t0[0], t17[0])]);
		{
			let t19 = lt64s(x5, x6);
			let mut t20 = Z1;
			let t21: R<1> = R([vandq_u32(t18[0], t19[0])]);
			let t22: R<1> = R([vbicq_u32(t18[0], t19[0])]);
			{
				let t23 = splat((-1i32) as u32);
				t20 = R([vbslq_u32(t21[0], t23[0], t20[0])]);
			}
			{
				let t24 = splat(1i32 as u32);
				t20 = R([vbslq_u32(t22[0], t24[0], t20[0])]);
			}
			res = R([vbslq_u32(t18[0], t20[0], res[0])]);
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		let t25: R<1> = R([vandq_u32(t0[0], live[0])]);
		let t26 = x4;
		x4 = x4.wrapping_add(1u32);
		t0 = R([vandq_u32(t0[0], live[0])]);
	}
	if any(&live) {
		let t27 = splat(0i32 as u32);
		res = R([vbslq_u32(live[0], t27[0], res[0])]);
		live = R([vbicq_u32(live[0], live[0])]);
	}
	res
}

/// `wv_kernel`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if6b32ef2b360713a(l: &Launch, lid0: u32, k: R<1>, x0: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(4u32);
	let t1: R<1> = R([vceqq_u32(x0[0], t0[0])]);
	let mut t2 = Z1;
	let t3: R<1> = R([vandq_u32(live[0], t1[0])]);
	let t4: R<1> = R([vbicq_u32(live[0], t1[0])]);
	{
		let t5 = splat(3u32);
		t2 = R([vbslq_u32(t3[0], t5[0], t2[0])]);
	}
	{
		let t6 = splat(7u32);
		let t7: R<1> = R([vceqq_u32(x0[0], t6[0])]);
		let mut t8 = Z1;
		let t9: R<1> = R([vandq_u32(t4[0], t7[0])]);
		let t10: R<1> = R([vbicq_u32(t4[0], t7[0])]);
		{
			let t11 = splat(1u32);
			t8 = R([vbslq_u32(t9[0], t11[0], t8[0])]);
		}
		{
			let t12 = splat(8u32);
			let t13: R<1> = R([vceqq_u32(x0[0], t12[0])]);
			let mut t14 = Z1;
			let t15: R<1> = R([vandq_u32(t10[0], t13[0])]);
			let t16: R<1> = R([vbicq_u32(t10[0], t13[0])]);
			{
				let t17 = splat(6u32);
				t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
			}
			{
				t14 = R([vbslq_u32(t16[0], x0[0], t14[0])]);
			}
			t8 = R([vbslq_u32(t10[0], t14[0], t8[0])]);
		}
		t2 = R([vbslq_u32(t4[0], t8[0], t2[0])]);
	}
	res = t2;
	return res;
}

/// `cache_hash`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if6c95a7c3fe7bfbf(l: &Launch, lid0: u32, k: R<1>, x0: u32, x1: u32, x2: *const u8) -> u32 {
	let mut x3: u64 = 0;
	let mut x4: u32 = 0;
	let mut x5: u64 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x3 = 0u64;
	x4 = 0u32;
	loop {
		if !(x4 < x1) { break; }
		x3 = x3 | ((x2.wrapping_add((x4 as u64).wrapping_mul(4u64) as usize) as *const u32).read_unaligned() as u64).wrapping_shl((16u32.wrapping_mul(x4) as u64) as u32);
		let t0 = x4;
		x4 = x4.wrapping_add(1u32);
	}
	x5 = ((x0 as u64) ^ (x1 as u64).wrapping_shl(40u64 as u32)).wrapping_mul(11400714819323198485u64);
	x5 = x5 ^ x3.wrapping_mul(14029467366897019727u64);
	x5 = x5 ^ x5.wrapping_shr(29u64 as u32);
	res = x5.wrapping_shr(32u64 as u32) as u32;
	return res;
}

/// `atoms_place`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if6cda26ab58397d6(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: R<2>) {
	let mut x3: u32 = 0;
	let mut x4: u32 = 0;
	let mut x5 = Z1;
	let mut live = k;
	if !any(&live) { return; }
	x3 = if4f8b1f886891105(l, lid0, live, x0, 80u32, 8u32);
	x4 = ib4824771414547f4(l, lid0, live, x0, 48u32);
	let t0: R<1> = R([x2[0]]);
	let t1 = splat(x4);
	x5 = R([vandq_u32(t0[0], t1[0])]);
	loop {
		let t2 = splat(8u32);
		let t3: R<1> = R([vmulq_u32(t2[0], x5[0])]);
		let t4 = splat(x3);
		let t5: R<1> = R([vaddq_u32(t4[0], t3[0])]);
		let t6 = ix_on(live, t5);
		let t7 = ld_u32((x0 as *const *const u8).read_unaligned() as *const u8, t6, 1);
		let t8 = Z1;
		let t9: R<1> = R([vcneq_u32(t7[0], t8[0])]);
		let t10: R<1> = R([vandq_u32(t9[0], live[0])]);
		if !any(&t10) { break; }
		let t11 = splat(1u32);
		let t12: R<1> = R([vaddq_u32(x5[0], t11[0])]);
		let t13 = splat(x4);
		x5 = R([vandq_u32(t12[0], t13[0])]);
	}
	let t14 = shr64(x2, 32u64 as u32);
	let t15: R<1> = R([t14[0]]);
	let t16 = splat(8u32);
	let t17: R<1> = R([vmulq_u32(t16[0], x5[0])]);
	let t18 = splat(x3);
	let t19: R<1> = R([vaddq_u32(t18[0], t17[0])]);
	let t20 = splat(4u32);
	let t21: R<1> = R([vaddq_u32(t19[0], t20[0])]);
	let t22 = words1(t21);
	stj_u32(live, t15, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t22[j] as usize * 1));
	let t23: R<1> = R([vmulq_u32(t16[0], x5[0])]);
	let t24 = splat(x3);
	let t25: R<1> = R([vaddq_u32(t24[0], t23[0])]);
	let t26 = splat(x1.wrapping_add(1u32));
	let t27 = words1(t25);
	stj_u32(live, t26, |j| ((x0 as *const *const u8).read_unaligned() as *mut u8).add(t27[j] as usize * 1));
}

/// `ic_words`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if6dd6dcdac8c3b8a(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<2> {
	let mut live = k;
	let mut res = Z2;
	let t0: R<1> = R([x1[0]]);
	let t1 = x0 * cat_w(t0, Z1);
	let t2 = t1 + splat64(63u64);
	let t3 = splat(64u32);
	let (mut t4xl, mut t4xh, mut t4yl, mut t4yh) = ([0u32; 8], [0u32; 8], [0u32; 8], [0u32; 8]);
	vst1q_u32(t4xl.as_mut_ptr().add(0), t2[0]); vst1q_u32(t4xh.as_mut_ptr().add(0), t2[1]); vst1q_u32(t4yl.as_mut_ptr().add(0), t3[0]); vst1q_u32(t4yh.as_mut_ptr().add(0), Z);
	for j in 0..8 { let q = (((t4xh[j] as u64) << 32 | t4xl[j] as u64) as u64).checked_div(((t4yh[j] as u64) << 32 | t4yl[j] as u64) as u64).unwrap_or(0) as u64; t4xl[j] = q as u32; t4xh[j] = (q >> 32) as u32; }
	let t5: R<1> = R([vld1q_u32(t4xl.as_ptr().add(0))]);
	let t6: R<1> = R([vld1q_u32(t4xh.as_ptr().add(0))]);
	let t7 = cat_w(t5, t6);
	res = t7 + splat64(1u64);
	return res;
}

/// `enc_dict`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if701eb9e5f1a40d5(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: R<1>) -> [[u8; 64]; 8] {
    let a0: u32 = (x0.wrapping_add(84usize) as *const u32).read_unaligned();
    let a1: i64 = (x0 as *const i64).read_unaligned();
    let a2: bool = (x0.wrapping_add(88usize) as *const bool).read_unaligned();
    let a3: u32 = (x0.wrapping_add(160usize) as *const u32).read_unaligned();
    let a4: u64 = (x0.wrapping_add(240usize) as *const u64).read_unaligned();
	let mut x2_0: u32 = 0;
	let mut x2_4: u32 = 0;
	let mut x2_16: u32 = 0;
	let mut x2_20: u32 = 0;
	let mut x2_24: u32 = 0;
	let mut x2_28: u32 = 0;
	let mut x2_32: u32 = 0;
	let mut x2_36: u32 = 0;
	let mut x2_40: u32 = 0;
	let mut x2_44: u32 = 0;
	let [mut x3, mut x2_8, mut x2_12] = [Z1; 3];
	let [mut x4, mut x5, mut x2_48, mut x2_56] = [Z2; 4];
	let mut live = k;
	let mut res: [[u8; 64]; 8] = [[0u8; 64]; 8];
	if !any(&live) { return res; }
	let t0 = id5b56aa1e377c4f9(l, lid0, live, a0, a1);
	x2_0 = (t0.as_ptr() as *const u32).read_unaligned();
	x2_4 = (t0.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
	x2_8 = splat((t0.as_ptr().wrapping_add(8) as *const u32).read_unaligned());
	x2_12 = splat((t0.as_ptr().wrapping_add(12) as *const u32).read_unaligned());
	x2_16 = (t0.as_ptr().wrapping_add(16) as *const u32).read_unaligned();
	x2_20 = (t0.as_ptr().wrapping_add(20) as *const u32).read_unaligned();
	x2_24 = (t0.as_ptr().wrapping_add(24) as *const u32).read_unaligned();
	x2_28 = (t0.as_ptr().wrapping_add(28) as *const u32).read_unaligned();
	x2_32 = (t0.as_ptr().wrapping_add(32) as *const u32).read_unaligned();
	x2_36 = (t0.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
	x2_40 = (t0.as_ptr().wrapping_add(40) as *const u32).read_unaligned();
	x2_44 = (t0.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
	x2_48 = splat64((t0.as_ptr().wrapping_add(48) as *const u64).read_unaligned());
	x2_56 = splat64((t0.as_ptr().wrapping_add(56) as *const u64).read_unaligned());
	let t1 = splat(2u32);
	let t2: R<1> = R([vcltq_u32(x1[0], t1[0])]);
	let t3: R<1> = R([vorrq_u32(vdupq_n_u32(if a2 { u32::MAX } else { 0 }), t2[0])]);
	let t4: R<1> = R([vandq_u32(t3[0], live[0])]);
	if any(&t4) {
		let mut t5 = [[0u8; 64]; 8];
		let t6 = core::mem::transmute::<R<1>, [u32; 8]>(x2_8);
		let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x2_12);
		let t8 = core::mem::transmute::<R<2>, [u32; 16]>(x2_48);
		let t9 = core::mem::transmute::<R<2>, [u32; 16]>(x2_56);
		for j in 0..8 { (t5[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0); (t5[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4); (t5[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t6[j]); (t5[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t7[j]); (t5[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16); (t5[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); (t5[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24); (t5[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28); (t5[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32); (t5[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36); (t5[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40); (t5[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44); (t5[j].as_mut_ptr().add(48) as *mut u64).write_unaligned((t8[8 + j] as u64) << 32 | t8[j] as u64); (t5[j].as_mut_ptr().add(56) as *mut u64).write_unaligned((t9[8 + j] as u64) << 32 | t9[j] as u64); }
		for j in 0..8 { { res[j] = (((t5.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
		return res;
	}
	let t10 = splat(1u32);
	let t11: R<1> = R([vsubq_u32(x1[0], t10[0])]);
	let t12 = cat_w(lo(t11), Z1);
	x3 = i36ce1f07c91d220a(l, lid0, live, t12);
	let t13 = splat64(a0 as u64);
	x4 = if6dd6dcdac8c3b8a(l, lid0, live, t13, x3);
	let t14 = cat_w(lo(x1), Z1);
	let t15 = splat(a3);
	x5 = if6dd6dcdac8c3b8a(l, lid0, live, t14, t15);
	let t16 = x4 + x5;
	let t17 = ge64(t16, splat64(a4));
	let t18: R<1> = R([vandq_u32(t17[0], live[0])]);
	if any(&t18) {
		let mut t19 = [[0u8; 64]; 8];
		let t20 = core::mem::transmute::<R<1>, [u32; 8]>(x2_8);
		let t21 = core::mem::transmute::<R<1>, [u32; 8]>(x2_12);
		let t22 = core::mem::transmute::<R<2>, [u32; 16]>(x2_48);
		let t23 = core::mem::transmute::<R<2>, [u32; 16]>(x2_56);
		for j in 0..8 { (t19[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0); (t19[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4); (t19[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t20[j]); (t19[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t21[j]); (t19[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16); (t19[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); (t19[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24); (t19[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28); (t19[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32); (t19[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36); (t19[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40); (t19[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44); (t19[j].as_mut_ptr().add(48) as *mut u64).write_unaligned((t22[8 + j] as u64) << 32 | t22[j] as u64); (t19[j].as_mut_ptr().add(56) as *mut u64).write_unaligned((t23[8 + j] as u64) << 32 | t23[j] as u64); }
		for j in 0..8 { { res[j] = (((t19.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
		return res;
	}
	x2_0 = 5u32;
	x2_4 = a3;
	x2_8 = x3;
	x2_12 = x1;
	x2_48 = x4;
	x2_56 = x5;
	let mut t24 = [[0u8; 64]; 8];
	let t25 = core::mem::transmute::<R<1>, [u32; 8]>(x2_8);
	let t26 = core::mem::transmute::<R<1>, [u32; 8]>(x2_12);
	let t27 = core::mem::transmute::<R<2>, [u32; 16]>(x2_48);
	let t28 = core::mem::transmute::<R<2>, [u32; 16]>(x2_56);
	for j in 0..8 { (t24[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(x2_0); (t24[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(x2_4); (t24[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t25[j]); (t24[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t26[j]); (t24[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(x2_16); (t24[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(x2_20); (t24[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(x2_24); (t24[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x2_28); (t24[j].as_mut_ptr().add(32) as *mut u32).write_unaligned(x2_32); (t24[j].as_mut_ptr().add(36) as *mut u32).write_unaligned(x2_36); (t24[j].as_mut_ptr().add(40) as *mut u32).write_unaligned(x2_40); (t24[j].as_mut_ptr().add(44) as *mut u32).write_unaligned(x2_44); (t24[j].as_mut_ptr().add(48) as *mut u64).write_unaligned((t27[8 + j] as u64) << 32 | t27[j] as u64); (t24[j].as_mut_ptr().add(56) as *mut u64).write_unaligned((t28[8 + j] as u64) << 32 | t28[j] as u64); }
	for j in 0..8 { { res[j] = (((t24.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(64)) as *const [u8; 64]).read_unaligned(); } }
	return res;
}

/// `drop_part`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if706b010b66f0600(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32, x2: R<2>, x3: *const u8, x4: R<1>, x5: i32) -> R<1> {
	let mut x6: [R<1>; 65] = [Z1; 65];
	let mut x7: [R<1>; 65] = [Z1; 65];
	let mut x9: u32 = 0;
	let mut x12: u32 = 0;
	let mut x14: u32 = 0;
	let [mut x8, mut x11, mut x13, mut x10_0, mut x10_4] = [Z1; 5];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x8 = Z1;
	x9 = 0u32;
	loop {
		if !(x9 < x1) { break; }
		let t0 = i7ba4dd9251d6829a(l, lid0, live, x0.wrapping_add((x9 as u64).wrapping_mul(80u64) as usize), x2);
		let t1 = iota(0u32);
		let t2 = ix_on(live, t1);
		x10_0 = ld_u32((t0.as_ptr() as *const u8) as *const u8, t2, 8);
		let t3 = ix_on(live, t1);
		x10_4 = ld_u32((t0.as_ptr() as *const u8).wrapping_add(4) as *const u8, t3, 8);
		let t4 = x9 as usize;
		x6[t4] = R([vbslq_u32(live[0], x10_0[0], x6[t4][0])]);
		let t5 = x9 as usize;
		x7[t5] = R([vbslq_u32(live[0], x10_4[0], x7[t5][0])]);
		let t6 = x9;
		x9 = x9.wrapping_add(1u32);
	}
	let mut t7 = live;
	loop {
		let t8 = splat(if true { u32::MAX } else { 0 });
		t7 = R([vandq_u32(t7[0], t8[0])]);
		if !any(&t7) { break; }
		let mut t9 = Z1;
		let t10 = splat(4294967295u32);
		x11 = t10;
		x12 = 0u32;
		loop {
			if !(x12 < x1) { break; }
			let t11 = x12 as usize;
			let t12 = x12 as usize;
			let t13: R<1> = R([vcltq_u32(x6[t11][0], x7[t12][0])]);
			let t14: R<1> = R([vandq_u32(t7[0], t13[0])]);
			let mut t15: R<1> = t13;
			if any(&t14) {
				let t16: R<1> = R([vceqq_u32(x11[0], t10[0])]);
				let t17: R<1> = R([vbicq_u32(t14[0], t16[0])]);
				let mut t18: R<1> = t16;
				if any(&t17) {
					let t19 = x12 as usize;
					let t20: R<1> = R([vshlq_n_u32::<2>(x11[0])]);
					let t21: R<1> = R([vshrq_n_u32::<30>(x11[0])]);
					let t22 = cat_w(t20, t21);
					let t23: [u32; 8] = words1(t17);
					let t24: [u32; 8] = core::array::from_fn(|j| if t23[j] != 0 { let e = words1(lo(t22))[j] / 4; assert!(e < 65); e } else { 0 });
					let t25 = regs1(core::array::from_fn(|j| *(x6.as_ptr() as *const u32).add(t24[j] as usize * 8 + j)));
					let t26 = i47f214bdcd4d8fcd(l, lid0, t17, x0.wrapping_add((x12 as u64).wrapping_mul(80u64) as usize), x6[t19], x0, x11, t25);
					t18 = R([vbslq_u32(t17[0], t26[0], t18[0])]);
				}
				t15 = R([vbslq_u32(t14[0], t18[0], t15[0])]);
			}
			let t27: R<1> = R([vandq_u32(t7[0], t15[0])]);
			{
				let t28 = splat(x12);
				x11 = R([vbslq_u32(t27[0], t28[0], x11[0])]);
			}
			let t29 = x12;
			x12 = x12.wrapping_add(1u32);
		}
		let t30: R<1> = R([vceqq_u32(x11[0], t10[0])]);
		let t31: R<1> = R([vandq_u32(t7[0], t30[0])]);
		{
			res = R([vbslq_u32(t31[0], x8[0], res[0])]);
			live = R([vbicq_u32(live[0], t31[0])]);
		}
		let t32: R<1> = R([vbicq_u32(vandq_u32(t7[0], live[0]), t9[0])]);
		if any(&t32) {
			let t33: R<1> = R([vshlq_n_u32::<2>(x11[0])]);
			let t34: R<1> = R([vshrq_n_u32::<30>(x11[0])]);
			let t35 = cat_w(t33, t34);
			let t36: [u32; 8] = words1(t32);
			let t37: [u32; 8] = core::array::from_fn(|j| if t36[j] != 0 { let e = words1(lo(t35))[j] / 4; assert!(e < 65); e } else { 0 });
			let t38 = regs1(core::array::from_fn(|j| *(x6.as_ptr() as *const u32).add(t37[j] as usize * 8 + j)));
			let t39 = t38;
			let t40 = splat(1u32);
			let t41: R<1> = R([vaddq_u32(t38[0], t40[0])]);
			let t42: [u32; 8] = words1(t32);
			let t43 = words1(t41);
			for j in 0..8 { if t42[j] != 0 { for h in 0..1 { *(x6.as_mut_ptr() as *mut u32).add(t37[j] as usize * 8 + h * 8 + j) = t43[h * 8 + j]; } } }
			x13 = t39;
			let t44 = ix_on(t32, x11);
			let t45 = ld_u8(x0.wrapping_add(64u64 as usize) as *const u8, t44, 80);
			let t46: R<1> = R([vtstq_u32(t45[0], t45[0])]);
			let t47: R<1> = R([vandq_u32(t32[0], t46[0])]);
			let mut t48: R<1> = t46;
			if any(&t47) {
				let t49 = i382fbde85a53b908(l, lid0, t47, x0, x11, x13);
				let t50 = ne64(t49, x2);
				t48 = R([vbslq_u32(t47[0], t50[0], t48[0])]);
			}
			let t51: R<1> = R([vandq_u32(t32[0], t48[0])]);
			if any(&t51) {
				t9 = R([vorrq_u32(t9[0], t51[0])]);
			}
			let t52: R<1> = R([vbicq_u32(vandq_u32(t32[0], live[0]), t9[0])]);
			if any(&t52) {
				let t53 = i1e6e2dc1079fe8ee(l, lid0, t52, x0, x11, x2, x13);
				let t54: R<1> = R([vandq_u32(t52[0], t53[0])]);
				if any(&t54) {
					t9 = R([vorrq_u32(t9[0], t54[0])]);
				}
				let t55: R<1> = R([vbicq_u32(vandq_u32(t52[0], live[0]), t9[0])]);
				if any(&t55) {
					if ((x3) != (((0u64) as u64 as usize as *const u8))) {
						x14 = 0u32;
						let mut t56 = t55;
						loop {
							let t57 = ix_on(t56, x11);
							let t58 = ld_u32(x0.wrapping_add(56u64 as usize) as *const u8, t57, 80);
							let t59 = splat(x14);
							let t60: R<1> = R([vcltq_u32(t59[0], t58[0])]);
							t56 = R([vandq_u32(t56[0], t60[0])]);
							if !any(&t56) { break; }
							let t61: R<1> = R([vaddq_u32(x4[0], x8[0])]);
							let t62 = splat(x14);
							let t63 = i53f67c9294f978b8(l, lid0, t56, x0, x11, x13, t62);
							let t64 = bits(&t56);
							if t64.count_ones() <= 2 {
								let t65 = core::mem::transmute::<R<1>, [u32; 8]>(t61);
								let t66 = core::mem::transmute::<R<2>, [u32; 16]>(t63);
								let mut t67 = t64;
								while t67 != 0 {
									let j = t67.trailing_zeros() as usize;
									t67 &= t67 - 1;
									ie8cfb02f572f0a47(l, lid0, splat(u32::MAX), x3, t65[j], x14, ((t66[8 + j] as u64) << 32 | t66[j] as u64) as i64);
								}
							} else {
								let t68 = splat64(x3 as usize as u64);
								let t69 = splat(x14);
								ib268247b768f5e80(l, lid0, t56, t68, t61, t69, t63);
							}
							let t70: R<1> = R([vandq_u32(t56[0], live[0])]);
							let t71 = x14;
							x14 = x14.wrapping_add(1u32);
						}
						let t72: R<1> = R([vaddq_u32(x4[0], x8[0])]);
						let t73 = splat64(x3 as usize as u64);
						let t74 = splat(x5 as u32);
						i85354f40b8bb50f2(l, lid0, t55, t73, t72, t74);
					}
					let t75 = x8;
					x8 = R([vsubq_u32(x8[0], t55[0])]);
				}
			}
		}
		let t76: R<1> = R([vandq_u32(t7[0], live[0])]);
		t7 = R([vandq_u32(t7[0], live[0])]);
	}
	res
}

/// `clif_f16_length`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if70886651ce998a8(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: &mut [R<2>; 29], x2: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = i5a8c6a36946a59ce(l, lid0, live, x0, &mut (*x1), 2u32, x2);
	res = R([t0[0]]);
	return res;
}

/// `st_side`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if7097213ed0d2a53(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> u32 {
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	res = (x0.wrapping_add((x1.wrapping_add(12u32) as u64) as usize) as *const u32).read_unaligned().wrapping_shr(8u32 as u32) & 255u32;
	return res;
}

/// `wv_row_hash`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if73ab736a8697f02(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: R<1>, x8: R<1>, x9: R<1>) -> R<1> {
	let mut x11: u32 = 0;
	let mut x10 = Z1;
	let mut x12 = Z2;
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(2654435769u32);
	x10 = R([veorq_u32(t0[0], x9[0])]);
	x11 = 0u32;
	let mut t1 = live;
	loop {
		let t2: R<1>;
		let t3 = bits(&t1);
		if t3.count_ones() <= 2 {
			let t4 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
			let mut t5 = [0u32; 8];
			let mut t6 = t3;
			while t6 != 0 {
				let j = t6.trailing_zeros() as usize;
				t6 &= t6 - 1;
				let t7 = iab2b78b9b400bc01(l, lid0, splat(u32::MAX), x1, t4[j]);
				t5[j] = t7;
			}
			t2 = core::mem::transmute::<[u32; 8], R<1>>(t5);
		} else {
			let t8 = splat64(x1 as usize as u64);
			t2 = i6b371e870e33c626(l, lid0, t1, t8, x8);
		}
		let t9 = splat(x11);
		let t10: R<1> = R([vcltq_u32(t9[0], t2[0])]);
		t1 = R([vandq_u32(t1[0], t10[0])]);
		if !any(&t1) { break; }
		x12 = iebb36b977a9e5daf(l, lid0, t1, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x11);
		let t11: R<1> = R([x12[0]]);
		let t12: R<1> = R([veorq_u32(x10[0], t11[0])]);
		let t13 = splat(2246822519u32);
		let t14: R<1> = R([vmulq_u32(t12[0], t13[0])]);
		x10 = R([vbslq_u32(t1[0], t14[0], x10[0])]);
		let t15 = shr64(x12, 32u64 as u32);
		let t16: R<1> = R([t15[0]]);
		let t17: R<1> = R([veorq_u32(x10[0], t16[0])]);
		let t18 = splat(3266489917u32);
		let t19: R<1> = R([vmulq_u32(t17[0], t18[0])]);
		x10 = R([vbslq_u32(t1[0], t19[0], x10[0])]);
		let t20: R<1> = R([vandq_u32(t1[0], live[0])]);
		let t21 = x11;
		x11 = x11.wrapping_add(1u32);
	}
	let t22: R<1> = R([vshlq_u32(x10[0], vnegq_s32(vdupq_n_s32((15u32 & 31) as i32)))]);
	res = R([veorq_u32(x10[0], t22[0])]);
	return res;
}

/// `merge_ranks_items_n`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if75c70fdfb518d91(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8) -> u32 {
	let mut x6: u32 = 0;
	let mut x7: u32 = 0;
	let mut x8: *const u8 = core::ptr::null();
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	let t0 = i25387e31e9d877d6(l, lid0, live, arg0, x1, x2, 0i32 != 0);
	let t1 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t2 = i69f60da5feb217b2(l, lid0, live, t1, (t0.as_ptr().wrapping_add(44usize) as *const u32).read_unaligned());
	x8 = i23fa898e87babca6(l, lid0, live, arg0, (x1.wrapping_add(1u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
	let t3 = if9cb0dc09e4ef856(l, lid0, live, t2.as_ptr());
	let t4: u32;
	if t3 {
		t4 = 0u32;
	} else {
		let t5 = i31094903b6b44f74(l, lid0, live, t2.as_ptr());
		let t6: u32 = ((t2.as_ptr() as *const *const u8).read_unaligned().wrapping_add(20usize) as *const u32).read_unaligned();
		let t7 = i3587e9efd9ca59e9(l, lid0, live, t6, t5);
		let t8 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t9 = i7e18a80d14e51ea7(l, lid0, live, t0.as_ptr());
		let t10 = ibb398414e703c345(l, lid0, live, t2.as_ptr());
		let t11: u32 = (t8.as_ptr() as *const u32).read_unaligned().wrapping_add((t9.as_ptr().wrapping_add(8usize) as *const u32).read_unaligned()).wrapping_mul(t10);
		t4 = i3587e9efd9ca59e9(l, lid0, live, t7, t11);
	}
	res = t4;
	return res;
}

/// `wv_next`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if75fca6ecef52684(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>, x2: R<1>, x3: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(2u32);
	let t1: R<1> = R([vceqq_u32(x1[0], t0[0])]);
	let t2: R<1> = R([vandq_u32(live[0], t1[0])]);
	if any(&t2) {
		let t3: R<1>;
		let t4 = bits(&t2);
		if t4.count_ones() <= 2 {
			let t5 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
			let t6 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let t7 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
			let mut t8 = [0u32; 8];
			let mut t9 = t4;
			while t9 != 0 {
				let j = t9.trailing_zeros() as usize;
				t9 &= t9 - 1;
				let t10 = i12baef0a07bfcedf(l, lid0, splat(u32::MAX), ((t5[8 + j] as u64) << 32 | t5[j] as u64) as usize as *const u8, t6[j], t7[j]);
				t8[j] = vgetq_lane_u32::<0>(t10[0]);
			}
			t3 = core::mem::transmute::<[u32; 8], R<1>>(t8);
		} else {
			t3 = iaac5add01b2a5aa3(l, lid0, t2, x0, x2, x3);
		}
		res = R([vbslq_u32(t2[0], t3[0], res[0])]);
		live = R([vbicq_u32(live[0], t2[0])]);
	}
	if any(&live) {
		let t11 = splat(3u32);
		let t12: R<1> = R([vceqq_u32(x1[0], t11[0])]);
		let t13: R<1> = R([vandq_u32(live[0], t12[0])]);
		if any(&t13) {
			let t14 = splat(1u32);
			let t15: R<1> = R([vaddq_u32(x3[0], t14[0])]);
			let t16: R<1>;
			let t17 = bits(&t13);
			if t17.count_ones() <= 2 {
				let t18 = core::mem::transmute::<R<2>, [u32; 16]>(x0);
				let mut t19 = [0u32; 8];
				let mut t20 = t17;
				while t20 != 0 {
					let j = t20.trailing_zeros() as usize;
					t20 &= t20 - 1;
					let t21 = i3c46e1469933f40d(l, lid0, splat(u32::MAX), ((t18[8 + j] as u64) << 32 | t18[j] as u64) as usize as *const u8);
					t19[j] = t21;
				}
				t16 = core::mem::transmute::<[u32; 8], R<1>>(t19);
			} else {
				t16 = i603cbd761f180792(l, lid0, t13, x0);
			}
			let t22: R<1> = R([vcltq_u32(t15[0], t16[0])]);
			let mut t23 = Z1;
			let t24: R<1> = R([vandq_u32(t13[0], t22[0])]);
			let t25: R<1> = R([vbicq_u32(t13[0], t22[0])]);
			{
				let t26: R<1> = R([vaddq_u32(x3[0], t14[0])]);
				t23 = R([vbslq_u32(t24[0], t26[0], t23[0])]);
			}
			{
				let t27 = splat(4294967295u32);
				t23 = R([vbslq_u32(t25[0], t27[0], t23[0])]);
			}
			res = R([vbslq_u32(t13[0], t23[0], res[0])]);
			live = R([vbicq_u32(live[0], t13[0])]);
		}
		if any(&live) {
			let t28 = splat(4294967295u32);
			res = R([vbslq_u32(live[0], t28[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `ukl_sg_inclusive_sum_total`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if7de10d30ee36032(l: &Launch, lid0: u32, k: R<1>, x0: R<1>, x1: R<1>, x2: &mut R<1>) -> R<1> {
	let mut x3 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x3 = idcc264b50ac979e0(l, lid0, live, x0, x1);
	let t0 = splat(7u32);
	let t1 = idb2b372f05ad580c(l, lid0, live, x3, t0);
	(*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0] = R([vbslq_u32(live[0], t1[0], (*(core::ptr::addr_of_mut!(*x2) as *mut [R<1>; 1]))[0].0[0])]);
	res = x3;
	return res;
}

/// `delta_touch`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if7e9bece56f26c96(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: u32) {
	let mut live = k;
	let t0 = ne64(x0, splat64(0u64));
	let t1: R<1> = R([vandq_u32(live[0], t0[0])]);
	{
		let t2 = splat(x1);
		let t3 = i71bb1b75f391f696(l, lid0, t1, x0, t2);
	}
}

/// `enc_put`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if8019d6e66fbc845(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: *const u8, x2: R<1>, x3: *const u8, x4: R<1>, x5: u32, x6: R<1>, x7: u32, arg5: *const u8) -> R<1> {
    let a0: u32 = (x3 as *const u32).read_unaligned();
    let a1: u32 = (x3.wrapping_add(4usize) as *const u32).read_unaligned();
    let a2: u32 = (x3.wrapping_add(16usize) as *const u32).read_unaligned();
    let a3: u32 = (x3.wrapping_add(8usize) as *const u32).read_unaligned();
    let a4: u32 = (x3.wrapping_add(12usize) as *const u32).read_unaligned();
    let a5: i64 = (x3.wrapping_add(24usize) as *const i64).read_unaligned();
    let a6: i64 = (x3.wrapping_add(32usize) as *const i64).read_unaligned();
    let a7: i64 = (x3.wrapping_add(40usize) as *const i64).read_unaligned();
    let a8: u64 = (x3.wrapping_add(48usize) as *const u64).read_unaligned();
    let a9: u64 = (x3.wrapping_add(56usize) as *const u64).read_unaligned();
	let mut x9: u32 = 0;
	let mut x10: u32 = 0;
	let mut x11 = Z1;
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = Z1;
	let t1: R<1> = R([vaddq_u32(x2[0], t0[0])]);
	let t2 = splat(a0);
	let t3 = words1(t1);
	stj_u32(live, t2, |j| (x0 as *mut u8).add(t3[j] as usize * 1));
	let t4 = splat(4u32);
	let t5: R<1> = R([vaddq_u32(x2[0], t4[0])]);
	let t6 = splat(a1);
	let t7 = words1(t5);
	stj_u32(live, t6, |j| (x0 as *mut u8).add(t7[j] as usize * 1));
	let t8 = splat(8u32);
	let t9: R<1> = R([vaddq_u32(x2[0], t8[0])]);
	let t10 = splat(a2);
	let t11 = words1(t9);
	stj_u32(live, t10, |j| (x0 as *mut u8).add(t11[j] as usize * 1));
	let t12 = splat(12u32);
	let t13: R<1> = R([vaddq_u32(x2[0], t12[0])]);
	let t14 = splat(a3);
	let t15 = words1(t13);
	stj_u32(live, t14, |j| (x0 as *mut u8).add(t15[j] as usize * 1));
	let t16 = splat(16u32);
	let t17: R<1> = R([vaddq_u32(x2[0], t16[0])]);
	let t18 = splat(a4);
	let t19 = words1(t17);
	stj_u32(live, t18, |j| (x0 as *mut u8).add(t19[j] as usize * 1));
	let t20: R<1> = R([vaddq_u32(x2[0], t16[0])]);
	let t21: R<1> = R([vaddq_u32(t20[0], t4[0])]);
	let t22 = words1(t21);
	stj_u32(live, t0, |j| (x0 as *mut u8).add(t22[j] as usize * 1));
	let t23 = splat(24u32);
	let t24: R<1> = R([vaddq_u32(x2[0], t23[0])]);
	let t25 = splat64(a5 as u64);
	let t26 = words1(t24);
	stj_u64(live, t25, |j| (x0 as *mut u8).add(t26[j] as usize * 1));
	let t27 = splat(32u32);
	let t28: R<1> = R([vaddq_u32(x2[0], t27[0])]);
	let t29 = splat64(a6 as u64);
	let t30 = words1(t28);
	stj_u64(live, t29, |j| (x0 as *mut u8).add(t30[j] as usize * 1));
	let t31 = splat(40u32);
	let t32: R<1> = R([vaddq_u32(x2[0], t31[0])]);
	let t33 = splat64(a7 as u64);
	let t34 = words1(t32);
	stj_u64(live, t33, |j| (x0 as *mut u8).add(t34[j] as usize * 1));
	let t35 = splat(48u32);
	let t36: R<1> = R([vaddq_u32(x2[0], t35[0])]);
	i2fda202160dbcb07(l, lid0, live, x0, t36, t0, t0, 8u32);
	let t37 = splat(56u32);
	let t38: R<1> = R([vaddq_u32(x2[0], t37[0])]);
	i2fda202160dbcb07(l, lid0, live, x0, t38, t0, t0, 8u32);
	if ((a0) == (0u32)) {
		res = splat(if 1i32 != 0 { u32::MAX } else { 0 });
		return res;
	}
	x9 = a8 as u32;
	x10 = a9 as u32;
	x11 = ifbf29e6a87ce9f48(l, lid0, live, arg5, 1u32, 8u32.wrapping_mul(x9.wrapping_add(x10)), 8u32);
	let t39 = splat(4294967295u32);
	let t40: R<1> = R([vceqq_u32(x11[0], t39[0])]);
	let t41: R<1> = R([vandq_u32(live[0], t40[0])]);
	{
		let t42 = splat(if 0i32 != 0 { u32::MAX } else { 0 });
		res = R([vbslq_u32(t41[0], t42[0], res[0])]);
		live = R([vbicq_u32(live[0], t41[0])]);
	}
	if any(&live) {
		let t43: R<1> = R([vaddq_u32(x2[0], t35[0])]);
		let t44 = bits(&live);
		if t44.count_ones() <= 2 {
			let t45 = core::mem::transmute::<R<1>, [u32; 8]>(t43);
			let t46 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
			let mut t47 = t44;
			while t47 != 0 {
				let j = t47.trailing_zeros() as usize;
				t47 &= t47 - 1;
				i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x0, t45[j], t46[j], x9, 8u32);
			}
		} else {
			let t48 = splat(x9);
			i2fda202160dbcb07(l, lid0, live, x0, t43, x11, t48, 8u32);
		}
		let t49 = bits(&live);
		if t49.count_ones() <= 2 {
			let t50 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
			let t51 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
			let t52 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
			let mut t53 = t49;
			while t53 != 0 {
				let j = t53.trailing_zeros() as usize;
				t53 &= t53 - 1;
				icd6fecdc31029bc9(l, lid0, splat(u32::MAX), x1, t50[j], x9, 0u32, t51[j], x5, t52[j], x7);
			}
		} else {
			let t54 = splat(x9);
			i91c9cea29e1987fd(l, lid0, live, x1, x2, t54, 0u32, x4, x5, x6, x7);
		}
		if ((x10) == (0u32)) {
			let t55 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t55[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
		if any(&live) {
			let t56: R<1> = R([vaddq_u32(x2[0], t37[0])]);
			let t57 = splat(8u32.wrapping_mul(x9));
			let t58: R<1> = R([vaddq_u32(x11[0], t57[0])]);
			let t59 = bits(&live);
			if t59.count_ones() <= 2 {
				let t60 = core::mem::transmute::<R<1>, [u32; 8]>(t56);
				let t61 = core::mem::transmute::<R<1>, [u32; 8]>(t58);
				let mut t62 = t59;
				while t62 != 0 {
					let j = t62.trailing_zeros() as usize;
					t62 &= t62 - 1;
					i0dbf0ffad259971c(l, lid0, splat(u32::MAX), x0, t60[j], t61[j], x10, 8u32);
				}
			} else {
				let t63 = splat(x10);
				i2fda202160dbcb07(l, lid0, live, x0, t56, t58, t63, 8u32);
			}
			let t64 = bits(&live);
			if t64.count_ones() <= 2 {
				let t65 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let t66 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
				let t67 = core::mem::transmute::<R<1>, [u32; 8]>(x6);
				let mut t68 = t64;
				while t68 != 0 {
					let j = t68.trailing_zeros() as usize;
					t68 &= t68 - 1;
					icd6fecdc31029bc9(l, lid0, splat(u32::MAX), x1, t65[j], x10, 1u32, t66[j], x5, t67[j], x7);
				}
			} else {
				let t69 = splat(x10);
				i91c9cea29e1987fd(l, lid0, live, x1, x2, t69, 1u32, x4, x5, x6, x7);
			}
			let t70 = splat(if 1i32 != 0 { u32::MAX } else { 0 });
			res = R([vbslq_u32(live[0], t70[0], res[0])]);
			live = R([vbicq_u32(live[0], live[0])]);
		}
	}
	res
}

/// `seq_line`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if80fce03cd422c47(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>, x2: R<1>, x3: R<1>) -> [[u8; 32]; 8] {
	let mut x4_28: u32 = 0;
	let [mut x4_0, mut x4_4, mut x4_8, mut x4_12, mut x4_16, mut x4_20, mut x4_24] = [Z1; 7];
	let mut live = k;
	let mut res: [[u8; 32]; 8] = [[0u8; 32]; 8];
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t1, 192);
	let t3: R<1> = R([vcltq_u32(x1[0], t2[0])]);
	let mut t4 = Z1;
	let t5: R<1> = R([vandq_u32(live[0], t3[0])]);
	let t6: R<1> = R([vbicq_u32(live[0], t3[0])]);
	{
		let t7 = Z1;
		t4 = R([vbslq_u32(t5[0], t7[0], t4[0])]);
	}
	if any(&t6) {
		let t8 = ix_on(t6, t0);
		let t9 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t8, 192);
		let t10 = ix_on(t6, t0);
		let t11 = ld_u32(x0b.wrapping_add(80u64 as usize) as *const u8, t10, 192);
		let t12: R<1> = R([vaddq_u32(t9[0], t11[0])]);
		let t13: R<1> = R([vcltq_u32(x1[0], t12[0])]);
		let mut t14 = Z1;
		let t15: R<1> = R([vandq_u32(t6[0], t13[0])]);
		let t16: R<1> = R([vbicq_u32(t6[0], t13[0])]);
		{
			let t17 = splat(1u32);
			t14 = R([vbslq_u32(t15[0], t17[0], t14[0])]);
		}
		{
			let t18 = splat(2u32);
			t14 = R([vbslq_u32(t16[0], t18[0], t14[0])]);
		}
		t4 = R([vbslq_u32(t6[0], t14[0], t4[0])]);
	}
	x4_0 = t4;
	x4_4 = x1;
	x4_8 = x2;
	let t19 = ix_on(live, t0);
	let t20 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t19, 192);
	let t21: R<1> = R([vcltq_u32(x1[0], t20[0])]);
	let mut t22 = Z1;
	let t23: R<1> = R([vandq_u32(live[0], t21[0])]);
	let t24: R<1> = R([vbicq_u32(live[0], t21[0])]);
	{
		let t25 = Z1;
		t22 = R([vbslq_u32(t23[0], t25[0], t22[0])]);
	}
	if any(&t24) {
		let t26 = ix_on(t24, t0);
		let t27 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t26, 192);
		let t28 = ix_on(t24, t0);
		let t29 = ld_u32(x0b.wrapping_add(80u64 as usize) as *const u8, t28, 192);
		let t30: R<1> = R([vaddq_u32(t27[0], t29[0])]);
		let t31: R<1> = R([vcltq_u32(x1[0], t30[0])]);
		let mut t32 = Z1;
		let t33: R<1> = R([vandq_u32(t24[0], t31[0])]);
		let t34: R<1> = R([vbicq_u32(t24[0], t31[0])]);
		if any(&t33) {
			let t35 = ix_on(t33, t0);
			let t36 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t35, 192);
			let t37: R<1> = R([vsubq_u32(x1[0], t36[0])]);
			t32 = R([vbslq_u32(t33[0], t37[0], t32[0])]);
		}
		if any(&t34) {
			let t38 = ix_on(t34, t0);
			let t39 = ld_u32(x0b.wrapping_add(68u64 as usize) as *const u8, t38, 192);
			let t40: R<1> = R([vsubq_u32(x1[0], t39[0])]);
			let t41 = ix_on(t34, t0);
			let t42 = ld_u32(x0b.wrapping_add(80u64 as usize) as *const u8, t41, 192);
			let t43: R<1> = R([vsubq_u32(t40[0], t42[0])]);
			t32 = R([vbslq_u32(t34[0], t43[0], t32[0])]);
		}
		t22 = R([vbslq_u32(t24[0], t32[0], t22[0])]);
	}
	x4_12 = t22;
	let t44 = ix_on(live, t0);
	let t45 = ld_u32(x0b.wrapping_add(72u64 as usize) as *const u8, t44, 192);
	let t46 = splat(2u32);
	let t47: R<1> = R([vceqq_u32(t45[0], t46[0])]);
	let mut t48 = Z1;
	let t49: R<1> = R([vandq_u32(live[0], t47[0])]);
	let t50: R<1> = R([vbicq_u32(live[0], t47[0])]);
	{
		let t51: R<1> = R([vshlq_u32(x3[0], vdupq_n_s32((12u32 & 31) as i32))]);
		t48 = R([vbslq_u32(t49[0], t51[0], t48[0])]);
	}
	{
		let t52 = Z1;
		t48 = R([vbslq_u32(t50[0], t52[0], t48[0])]);
	}
	x4_16 = t48;
	let t53 = ix_on(live, t0);
	let t54 = ld_u32(x0b.wrapping_add(72u64 as usize) as *const u8, t53, 192);
	let t55: R<1> = R([vceqq_u32(t54[0], t46[0])]);
	let mut t56 = Z1;
	let t57: R<1> = R([vandq_u32(live[0], t55[0])]);
	let t58: R<1> = R([vbicq_u32(live[0], t55[0])]);
	if any(&t57) {
		let t59 = ix_on(t57, t0);
		let t60 = ld_u32(x0b.wrapping_add(64u64 as usize) as *const u8, t59, 192);
		let t61: R<1> = R([vsubq_u32(t60[0], x4_16[0])]);
		let t62: R<1>;
		let t63 = bits(&t57);
		if t63.count_ones() <= 2 {
			let t64 = core::mem::transmute::<R<1>, [u32; 8]>(t61);
			let mut t65 = [0u32; 8];
			let mut t66 = t63;
			while t66 != 0 {
				let j = t66.trailing_zeros() as usize;
				t66 &= t66 - 1;
				let t67 = if2bb1c37882e3a77(l, lid0, splat(u32::MAX), 4096u32, t64[j]);
				t65[j] = t67;
			}
			t62 = core::mem::transmute::<[u32; 8], R<1>>(t65);
		} else {
			let t68 = splat(4096u32);
			t62 = i64966da535ac2d9c(l, lid0, t57, t68, t61);
		}
		t56 = R([vbslq_u32(t57[0], t62[0], t56[0])]);
	}
	if any(&t58) {
		let t69 = ix_on(t58, t0);
		let t70 = ld_u32(x0b.wrapping_add(64u64 as usize) as *const u8, t69, 192);
		t56 = R([vbslq_u32(t58[0], t70[0], t56[0])]);
	}
	x4_20 = t56;
	let t71: R<1> = R([vshlq_u32(x4_16[0], vdupq_n_s32(-7))]);
	x4_24 = i10f917c933bdc701(l, lid0, live, x0b, x0i, x1, t71, x2);
	x4_28 = 384u32;
	let mut t72 = [[0u8; 32]; 8];
	let t73 = core::mem::transmute::<R<1>, [u32; 8]>(x4_0);
	let t74 = core::mem::transmute::<R<1>, [u32; 8]>(x4_4);
	let t75 = core::mem::transmute::<R<1>, [u32; 8]>(x4_8);
	let t76 = core::mem::transmute::<R<1>, [u32; 8]>(x4_12);
	let t77 = core::mem::transmute::<R<1>, [u32; 8]>(x4_16);
	let t78 = core::mem::transmute::<R<1>, [u32; 8]>(x4_20);
	let t79 = core::mem::transmute::<R<1>, [u32; 8]>(x4_24);
	for j in 0..8 { (t72[j].as_mut_ptr().add(0) as *mut u32).write_unaligned(t73[j]); (t72[j].as_mut_ptr().add(4) as *mut u32).write_unaligned(t74[j]); (t72[j].as_mut_ptr().add(8) as *mut u32).write_unaligned(t75[j]); (t72[j].as_mut_ptr().add(12) as *mut u32).write_unaligned(t76[j]); (t72[j].as_mut_ptr().add(16) as *mut u32).write_unaligned(t77[j]); (t72[j].as_mut_ptr().add(20) as *mut u32).write_unaligned(t78[j]); (t72[j].as_mut_ptr().add(24) as *mut u32).write_unaligned(t79[j]); (t72[j].as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28); }
	for j in 0..8 { { res[j] = (((t72.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(32)) as *const [u8; 32]).read_unaligned(); } }
	return res;
}

/// `ch_fn_swap`.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if8216ae3a36ffdfc(l: &Launch, lid0: u32, k: R<1>, x0: R<2>, x1: R<1>) -> R<1> {
	let mut live = k;
	let mut res = Z1;
	let t0 = splat(1u32);
	let t1 = ifd3afb788f5e3f41(l, lid0, live, x0, x1, t0);
	let t2: R<1> = R([vshlq_u32(t1[0], vnegq_s32(vdupq_n_s32((16u32 & 31) as i32)))]);
	let t3: R<1> = R([vandq_u32(t2[0], t0[0])]);
	let t4 = Z1;
	res = R([vcneq_u32(t3[0], t4[0])]);
	return res;
}

/// `wave_join_write_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if82faa027b6cf685(l: &Launch, lid0: u32, arg0: *const u8, mut arg1: *const u8, mut arg2: *const u8, x3: *const u8, mut arg4: *const u8, mut arg5: *const u8, x6: u32, x7: u32) {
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
		let t16 = splat(2u32);
		let t17: R<1> = R([vcneq_u32(t15[0], t16[0])]);
		let t18: R<1> = R([vandq_u32(live[0], t17[0])]);
		{
			live = R([vbicq_u32(live[0], t18[0])]);
		}
		if any(&live) {
			let t19 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
			x15 = i566f639857e32893(l, lid0, live, x11, t19, x12, x10, x14, 2u32);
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
				x17 = id8f91d3b44be06f4(l, lid0, live, x11, x12, x10, x14);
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
				x20 = i1d488c613d1eb16c(l, lid0, live, arg0, x11, t46, t47, t48, t49, t26.as_ptr(), x12, x10, x15, 2u32);
				let t50 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(2u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t51 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(3u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t52 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(5u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				let t53 = i23fa898e87babca6(l, lid0, live, arg0, (arg1.wrapping_add(6u64.wrapping_mul(4u64) as usize) as *const u32).read_unaligned());
				x21 = ibae575c015d6bee0(l, lid0, live, arg0, x11, t50, t51, t52, t53, t26.as_ptr(), x12, x10, x15, 2u32, x18, x19);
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
				let mut t65: bool = 2u32 == 1u32;
				if !t65 {
					t65 = 2u32 == 2u32;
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
				let mut t79: bool = 2u32 == 1u32;
				if !t79 {
					t79 = 2u32 == 2u32;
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
				let t101: R<1> = R([vandq_u32(vdupq_n_u32(if 2u32 == 2u32 { u32::MAX } else { 0 }), t100[0])]);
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
					let t112 = i63eebb4bf329b0a8(l, lid0, t103, arg0, x11, t105, t26.as_ptr(), x12, x10, x15);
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

/// `sk_label_slot`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if83b8e17a12650f2(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: i64) -> u32 {
	let mut x2: u32 = 0;
	let mut x3: u32 = 0;
	let mut live = k;
	let mut res: u32 = 0;
	if !any(&live) { return res; }
	x2 = ((x0.wrapping_add(48usize) as *const u64).read_unaligned() as u32).wrapping_sub(1u32);
	let t0 = i39a4a961c3a90a2e(l, lid0, live, x1);
	x3 = (t0 as u32) & x2;
	loop {
		let mut t1: bool = (x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != (-1i64);
		if t1 {
			t1 = (x0.wrapping_add(18768usize).wrapping_add((x3 as u64).wrapping_mul(16u64) as usize).wrapping_add(0u64.wrapping_mul(8u64) as usize) as *const i64).read_unaligned() != x1;
		}
		if !t1 { break; }
		x3 = x3.wrapping_add(1u32) & x2;
	}
	res = x3;
	return res;
}

/// `uglycl_gate_run_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if83c95d3af24c3f6(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = ic9d4602055362e9e(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = ic9d4602055362e9e(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `delta_set_grid`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if86a1b14a932516f(l: &Launch, lid0: u32, x0: *const u8, x1: *const u8, x2: u32) {
	let mut live = splat(u32::MAX);
	(x0.wrapping_add((0u32.wrapping_add((x1 as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(x2);
	let t0: u32;
	if (((x1.wrapping_add(4usize) as *const u32).read_unaligned()) != (0u32)) {
		t0 = x2;
	} else {
		t0 = x2.wrapping_add(8u32).wrapping_sub(1u32).checked_div(8u32).unwrap_or(0);
	}
	(x0.wrapping_add((64u32.wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(t0);
	(x0.wrapping_add((64u32.wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())).wrapping_add(1u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
	(x0.wrapping_add((64u32.wrapping_add(3u32.wrapping_mul((x1 as *const u32).read_unaligned())).wrapping_add(2u32) as u64).wrapping_mul(4u64) as usize) as *mut u32).write_unaligned(1u32);
}

/// `wv_bound`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if8a7a88d336b5a0c(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: u32, x9: R<1>, x10: u32) -> R<1> {
    let a0: *const u8 = (x6.wrapping_add(24usize) as *const *const u8).read_unaligned();
	let mut x13: u32 = 0;
	let [mut x11, mut x12, mut x14, mut x15] = [Z1; 4];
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
		let t5 = i53234ef7a6556434(l, lid0, t2, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, t3, t4);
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
					let t40 = i53234ef7a6556434(l, lid0, t38, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, t39, t22);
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
					let t50 = iec23a81d45c15c0a(l, lid0, t41, arg0, x2, x12, x3, a0);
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
							let t64: *const u8 = ((t50.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(176));
							let t65 = i4b3c2b511ddf25a3(l, lid0, x1, t64, ((t60[8 + j] as u64) << 32 | t60[j] as u64) as i64, x7, x8.wrapping_add(j as u32), t61[j]);
							t62[j] = vgetq_lane_u32::<0>(t65[0]);
						}
						t58 = core::mem::transmute::<[u32; 8], R<1>>(t62);
					} else {
						let t66 = iota(0u32);
						let t67: R<1> = R([vmulq_u32(t66[0], vdupq_n_u32(176))]);
						let t68: R<1> = R([vmulhiq_u32(t66[0], vdupq_n_u32(176))]);
						let t69 = cat_w(lo(t67), lo(t68));
						let t70 = splat64((t50.as_ptr() as *const u8) as usize as u64) + t69;
						let t71 = cat_w(lo(t70), hi(t70));
						t58 = i0dc94fb61e2c38fb(l, lid0, t41, x1, t71, t51, x7, x8, x9);
					}
					res = R([vbslq_u32(t41[0], t58[0], res[0])]);
					live = R([vbicq_u32(live[0], t41[0])]);
				}
			}
		}
		if any(&live) {
			let t72 = splat(1u32);
			let t73: R<1> = R([vceqq_u32(x11[0], t72[0])]);
			let t74: R<1> = R([vandq_u32(live[0], t73[0])]);
			if any(&t74) {
				let t75 = splat64(x4 as usize as u64);
				let t76 = iota(x8);
				let t77 = ib4277bccd8f0705b(l, lid0, t74, arg0, x1, t75, x7, t76, x6);
				let t78 = if9295ad085f90e8a(l, lid0, t74, t77.as_ptr() as *const u8, 0u32, x9);
				res = R([vbslq_u32(t74[0], t78[0], res[0])]);
				live = R([vbicq_u32(live[0], t74[0])]);
			}
			if any(&live) {
				let t79 = splat(2u32);
				let t80: R<1> = R([vceqq_u32(x11[0], t79[0])]);
				let t81: R<1> = R([vandq_u32(live[0], t80[0])]);
				if any(&t81) {
					x14 = t22;
					x15 = t22;
					let t82 = splat64(x4 as usize as u64);
					let t83 = iota(x8);
					let t84 = ib4277bccd8f0705b(l, lid0, t81, arg0, x1, t82, x7, t83, x6);
					let t85 = t84.as_ptr() as *const u8;
					let t86 = idcd60f122cc86227(l, lid0, t81, t85, 0u32, x9, &mut x14, &mut x15);
					res = R([vbslq_u32(t81[0], x14[0], res[0])]);
					live = R([vbicq_u32(live[0], t81[0])]);
				}
				if any(&live) {
					let t87 = splat(3u32);
					let t88: R<1> = R([vceqq_u32(x11[0], t87[0])]);
					let t89 = splat(4u32);
					let t90: R<1> = R([vceqq_u32(x11[0], t89[0])]);
					let t91: R<1> = R([vorrq_u32(t88[0], t90[0])]);
					let t92: R<1> = R([vandq_u32(live[0], t91[0])]);
					{
						res = R([vbslq_u32(t92[0], t72[0], res[0])]);
						live = R([vbicq_u32(live[0], t92[0])]);
					}
					if any(&live) {
						let t93 = splat64(0u64);
						let t94 = i53234ef7a6556434(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, t93, t22);
						res = R([vbslq_u32(live[0], t94[0], res[0])]);
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `enc_for_reads`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if8aece492cbed11c(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u32) -> [u8; 64] {
	let mut x2: u32 = 0;
	let mut x3: u64 = 0;
	let mut x4_0: u32 = 0;
	let mut x4_4: u32 = 0;
	let mut x4_8: u32 = 0;
	let mut x4_12: u32 = 0;
	let mut x4_16: u32 = 0;
	let mut x4_20: u32 = 0;
	let mut x4_24: u32 = 0;
	let mut x4_28: u32 = 0;
	let mut x4_32: u32 = 0;
	let mut x4_36: u32 = 0;
	let mut x4_40: u32 = 0;
	let mut x4_44: u32 = 0;
	let mut x4_48: u32 = 0;
	let mut x4_52: u32 = 0;
	let mut x4_56: u32 = 0;
	let mut x4_60: u32 = 0;
	let mut live = k;
	let mut res: [u8; 64] = [0u8; 64];
	if !any(&live) { return res; }
	let t0 = i99ba57168d0dc66d(l, lid0, live, x0, 32u32);
	x3 = i0ad452a6699a07a1(l, lid0, live, t0.as_ptr());
	let mut t1: bool = x3 >= 2u64;
	if t1 {
		t1 = (x1 as u64) <= x3;
	}
	if t1 {
		let t2 = if0995d2b912835fc(l, lid0, live, t0.as_ptr(), x1);
		x4_0 = (t2.as_ptr() as *const u32).read_unaligned();
		x4_4 = (t2.as_ptr().wrapping_add(4) as *const u32).read_unaligned();
		x4_8 = (t2.as_ptr().wrapping_add(8) as *const u32).read_unaligned();
		x4_12 = (t2.as_ptr().wrapping_add(12) as *const u32).read_unaligned();
		x4_16 = (t2.as_ptr().wrapping_add(16) as *const u32).read_unaligned();
		x4_20 = (t2.as_ptr().wrapping_add(20) as *const u32).read_unaligned();
		x4_24 = (t2.as_ptr().wrapping_add(24) as *const u32).read_unaligned();
		x4_28 = (t2.as_ptr().wrapping_add(28) as *const u32).read_unaligned();
		x4_32 = (t2.as_ptr().wrapping_add(32) as *const u32).read_unaligned();
		x4_36 = (t2.as_ptr().wrapping_add(36) as *const u32).read_unaligned();
		x4_40 = (t2.as_ptr().wrapping_add(40) as *const u32).read_unaligned();
		x4_44 = (t2.as_ptr().wrapping_add(44) as *const u32).read_unaligned();
		x4_48 = (t2.as_ptr().wrapping_add(48) as *const u32).read_unaligned();
		x4_52 = (t2.as_ptr().wrapping_add(52) as *const u32).read_unaligned();
		x4_56 = (t2.as_ptr().wrapping_add(56) as *const u32).read_unaligned();
		x4_60 = (t2.as_ptr().wrapping_add(60) as *const u32).read_unaligned();
		if ((x4_0) == (5u32)) {
			let mut t3 = [0u8; 64];
			(t3.as_mut_ptr().add(0) as *mut u32).write_unaligned(x4_0);
			(t3.as_mut_ptr().add(4) as *mut u32).write_unaligned(x4_4);
			(t3.as_mut_ptr().add(8) as *mut u32).write_unaligned(x4_8);
			(t3.as_mut_ptr().add(12) as *mut u32).write_unaligned(x4_12);
			(t3.as_mut_ptr().add(16) as *mut u32).write_unaligned(x4_16);
			(t3.as_mut_ptr().add(20) as *mut u32).write_unaligned(x4_20);
			(t3.as_mut_ptr().add(24) as *mut u32).write_unaligned(x4_24);
			(t3.as_mut_ptr().add(28) as *mut u32).write_unaligned(x4_28);
			(t3.as_mut_ptr().add(32) as *mut u32).write_unaligned(x4_32);
			(t3.as_mut_ptr().add(36) as *mut u32).write_unaligned(x4_36);
			(t3.as_mut_ptr().add(40) as *mut u32).write_unaligned(x4_40);
			(t3.as_mut_ptr().add(44) as *mut u32).write_unaligned(x4_44);
			(t3.as_mut_ptr().add(48) as *mut u32).write_unaligned(x4_48);
			(t3.as_mut_ptr().add(52) as *mut u32).write_unaligned(x4_52);
			(t3.as_mut_ptr().add(56) as *mut u32).write_unaligned(x4_56);
			(t3.as_mut_ptr().add(60) as *mut u32).write_unaligned(x4_60);
			res = (t3.as_ptr() as *const [u8; 64]).read_unaligned();
			return res;
		}
	}
	let t4 = i6a3b36628f030456(l, lid0, live, t0.as_ptr());
	res = (t4.as_ptr() as *const [u8; 64]).read_unaligned();
	return res;
}

/// `merge_pscan_items_inner`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if8dd5adce0bfac78(l: &Launch, lid0: u32, arg0: *const u8, arg1: *const u8, arg2: *const u8, x3: *const u8, arg4: *const u8, arg5: *const u8) {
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
							let t24 = i4a0d388e267783c3(l, lid0, splat(u32::MAX), arg0, t20, t21, x3, t22, t23);
							t18[j] = t24;
						}
						t16 = core::mem::transmute::<[u32; 8], R<1>>(t18);
					} else {
						let t25: *const u8 = arg1.wrapping_add((x7.wrapping_mul((x3.wrapping_add(12usize) as *const u32).read_unaligned()) as u64).wrapping_mul(4u64) as usize);
						let t26: *const u8 = arg2.wrapping_add((x7.wrapping_mul((x3.wrapping_add(16usize) as *const u32).read_unaligned()) as u64) as usize);
						let t27: *const u8 = arg4.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t28: *const u8 = arg5.wrapping_add((x7.wrapping_mul((137u32 & (!15u32)).wrapping_add(192u32)) as u64).wrapping_mul(4u64) as usize);
						let t29 = i4a0d388e267783c3(l, lid0, t14, arg0, t25, t26, x3, t27, t28);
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

/// `wv_xbound`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if9295ad085f90e8a(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: u32, x1: R<1>) -> R<1> {
	let mut x10 = [[0u8; 200]; 8];
	let mut x18 = [[0u8; 200]; 8];
	let mut x21: u32 = 0;
	let [mut x2, mut x3, mut x4, mut x5, mut x6, mut x7, mut x8, mut x9, mut x11, mut x12, mut x13, mut x14, mut x15, mut x16, mut x17, mut x19, mut x20] = [Z1; 17];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	let t0 = iota(x0i);
	let t1 = ix_on(live, t0);
	let t2 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t1, 120);
	let t3 = ix_on(live, t0);
	let t4 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t3, 120);
	let t5 = i7c06c1558ed043dc(l, lid0, live, t4, x1);
	x2 = id5731f759ce68c43(l, lid0, live, t2, t5);
	let t6 = ix_on(live, t0);
	let t7 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t6, 120);
	x3 = i4e7f85ed6c92bde8(l, lid0, live, t7, x1);
	let t8 = splat(4294967295u32);
	let t9: R<1> = R([vceqq_u32(x2[0], t8[0])]);
	let t10: R<1> = R([vandq_u32(live[0], t9[0])]);
	{
		let t11 = Z1;
		res = R([vbslq_u32(t10[0], t11[0], res[0])]);
		live = R([vbicq_u32(live[0], t10[0])]);
	}
	if any(&live) {
		let t12 = splat(2u32);
		let t13: R<1> = R([vceqq_u32(x3[0], t12[0])]);
		let t14: R<1> = R([vandq_u32(live[0], t13[0])]);
		if any(&t14) {
			let t15 = ix_on(t14, t0);
			let t16 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t15, 120);
			let t17: R<1>;
			let t18 = bits(&t14);
			if t18.count_ones() <= 2 {
				let t19 = core::mem::transmute::<R<2>, [u32; 16]>(t16);
				let t20 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t21 = [0u32; 8];
				let mut t22 = t18;
				while t22 != 0 {
					let j = t22.trailing_zeros() as usize;
					t22 &= t22 - 1;
					let t23: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t24 = i9485cf7ab08bfcc9(l, lid0, splat(u32::MAX), ((t19[8 + j] as u64) << 32 | t19[j] as u64) as usize as *const u8, t23, t20[j]);
					t21[j] = t24;
				}
				t17 = core::mem::transmute::<[u32; 8], R<1>>(t21);
			} else {
				t17 = ia4ee76a0e62a3888(l, lid0, t14, t16, x0b.wrapping_add(40u64 as usize), x0i, x2);
			}
			x4 = t17;
			let t25: R<1> = R([vcneq_u32(x4[0], t8[0])]);
			let t26: R<1> = R([vandq_u32(t14[0], t25[0])]);
			if any(&t26) {
				let t27: R<1>;
				let t28 = bits(&t26);
				if t28.count_ones() <= 2 {
					let t29 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
					let mut t30 = [0u32; 8];
					let mut t31 = t28;
					while t31 != 0 {
						let j = t31.trailing_zeros() as usize;
						t31 &= t31 - 1;
						let t32: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
						let t33 = i652e6620f433241a(l, lid0, splat(u32::MAX), t32, t29[j]);
						t30[j] = t33;
					}
					t27 = core::mem::transmute::<[u32; 8], R<1>>(t30);
				} else {
					t27 = i91ca01abcac2a8ea(l, lid0, t26, x0b.wrapping_add(40u64 as usize), x0i, x4);
				}
				x5 = t27;
				let t34: R<1>;
				let t35 = bits(&t26);
				if t35.count_ones() <= 2 {
					let t36 = core::mem::transmute::<R<1>, [u32; 8]>(x4);
					let mut t37 = [0u32; 8];
					let mut t38 = t35;
					while t38 != 0 {
						let j = t38.trailing_zeros() as usize;
						t38 &= t38 - 1;
						let t39: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
						let t40 = i7081941516efe9cd(l, lid0, splat(u32::MAX), t39, t36[j]);
						t37[j] = t40;
					}
					t34 = core::mem::transmute::<[u32; 8], R<1>>(t37);
				} else {
					t34 = id13d1be244013cc4(l, lid0, t26, x0b.wrapping_add(40u64 as usize), x0i, x4);
				}
				x6 = t34;
				let t41: R<1> = R([vcltq_u32(x5[0], x6[0])]);
				let mut t42 = Z1;
				let t43: R<1> = R([vandq_u32(t26[0], t41[0])]);
				let t44: R<1> = R([vbicq_u32(t26[0], t41[0])]);
				{
					let t45: R<1> = R([vsubq_u32(x6[0], x5[0])]);
					t42 = R([vbslq_u32(t43[0], t45[0], t42[0])]);
				}
				{
					let t46 = Z1;
					t42 = R([vbslq_u32(t44[0], t46[0], t42[0])]);
				}
				res = R([vbslq_u32(t26[0], t42[0], res[0])]);
				live = R([vbicq_u32(live[0], t26[0])]);
			}
			let t47: R<1> = R([vandq_u32(t14[0], live[0])]);
			if any(&t47) {
				let t48: R<1>;
				let t49 = bits(&t47);
				if t49.count_ones() <= 2 {
					let mut t50 = [0u32; 8];
					let mut t51 = t49;
					while t51 != 0 {
						let j = t51.trailing_zeros() as usize;
						t51 &= t51 - 1;
						let t52: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
						let t53 = i1f502b1cead83b08(l, lid0, splat(u32::MAX), t52);
						t50[j] = if t53 { u32::MAX } else { 0 };
					}
					t48 = core::mem::transmute::<[u32; 8], R<1>>(t50);
				} else {
					t48 = iaa3ef0401bca74b0(l, lid0, t47, x0b.wrapping_add(40u64 as usize), x0i);
				}
				let t54: R<1> = R([vmvnq_u32(t48[0])]);
				let t55: R<1> = R([vandq_u32(t47[0], t54[0])]);
				{
					let t56 = Z1;
					res = R([vbslq_u32(t55[0], t56[0], res[0])]);
					live = R([vbicq_u32(live[0], t55[0])]);
				}
			}
		}
		let t57: R<1> = R([vbicq_u32(live[0], t13[0])]);
		if any(&t57) {
			let t58 = ix_on(t57, t0);
			let t59 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t58, 120);
			let t60 = ix_on(t57, t0);
			let t61 = ld_u64(x0b.wrapping_add(24u64 as usize) as *const u8, t60, 120);
			let t62 = ix_on(t57, t0);
			let t63 = ld_u32(x0b.wrapping_add(32u64 as usize) as *const u8, t62, 120);
			let t64: R<1>;
			let t65 = bits(&t57);
			if t65.count_ones() <= 2 {
				let t66 = core::mem::transmute::<R<2>, [u32; 16]>(t61);
				let t67 = core::mem::transmute::<R<1>, [u32; 8]>(t63);
				let mut t68 = [0u32; 8];
				let mut t69 = t65;
				while t69 != 0 {
					let j = t69.trailing_zeros() as usize;
					t69 &= t69 - 1;
					let t70 = ida1ddee9d697f8f3(l, lid0, splat(u32::MAX), ((t66[8 + j] as u64) << 32 | t66[j] as u64) as usize as *const u8, t67[j], 2u32);
					t68[j] = t70;
				}
				t64 = core::mem::transmute::<[u32; 8], R<1>>(t68);
			} else {
				t64 = i5eb6b67aede8ef98(l, lid0, t57, t61, t63, t12);
			}
			let t71: R<1> = R([t64[0]]);
			let t72 = t59 + cat_w(t71, Z1);
			let t73 = lda_u32(t72, t57);
			let t74: R<1>;
			let t75 = bits(&t57);
			if t75.count_ones() <= 2 {
				let t76 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let t77 = core::mem::transmute::<R<1>, [u32; 8]>(x3);
				let t78 = core::mem::transmute::<R<1>, [u32; 8]>(t73);
				let mut t79 = [0u32; 8];
				let mut t80 = t75;
				while t80 != 0 {
					let j = t80.trailing_zeros() as usize;
					t80 &= t80 - 1;
					let t81 = i754bee682957cf06(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t76[j], t77[j], t78[j] as i32);
					t79[j] = t81;
				}
				t74 = core::mem::transmute::<[u32; 8], R<1>>(t79);
			} else {
				t74 = i7a9abf01ebb4155a(l, lid0, t57, x0b, x0i, x2, x3, t73);
			}
			x7 = t74;
			let t82 = ix_on(t57, t0);
			let t83 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t82, 120);
			let t84: R<1>;
			let t85 = bits(&t57);
			if t85.count_ones() <= 2 {
				let t86 = core::mem::transmute::<R<2>, [u32; 16]>(t83);
				let t87 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t88 = [0u32; 8];
				let mut t89 = t85;
				while t89 != 0 {
					let j = t89.trailing_zeros() as usize;
					t89 &= t89 - 1;
					let t90: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t91 = i621bfe29fa52caec(l, lid0, splat(u32::MAX), ((t86[8 + j] as u64) << 32 | t86[j] as u64) as usize as *const u8, t90, t87[j]);
					t88[j] = t91;
				}
				t84 = core::mem::transmute::<[u32; 8], R<1>>(t88);
			} else {
				t84 = i94906cee77530d09(l, lid0, t57, t83, x0b.wrapping_add(40u64 as usize), x0i, x2);
			}
			x8 = t84;
			let t92: R<1> = R([vcneq_u32(x8[0], t8[0])]);
			let mut t93 = Z1;
			let t94: R<1> = R([vandq_u32(t57[0], t92[0])]);
			let t95: R<1> = R([vbicq_u32(t57[0], t92[0])]);
			if any(&t94) {
				let t96 = icc265623ca98f61a(l, lid0, t94, x0b, x0i, x1, x8);
				t93 = R([vbslq_u32(t94[0], t96[0], t93[0])]);
			}
			{
				let t97 = Z1;
				t93 = R([vbslq_u32(t95[0], t97[0], t93[0])]);
			}
			x9 = t93;
			let t98: R<1> = R([vceqq_u32(x7[0], t8[0])]);
			let t99: R<1> = R([vandq_u32(t57[0], t98[0])]);
			{
				res = R([vbslq_u32(t99[0], x9[0], res[0])]);
				live = R([vbicq_u32(live[0], t99[0])]);
			}
			let t100: R<1> = R([vandq_u32(t57[0], live[0])]);
			if any(&t100) {
				let t101 = splat(4u32);
				let t102: R<1> = R([vceqq_u32(x3[0], t101[0])]);
				let t103: R<1> = R([vandq_u32(t100[0], t102[0])]);
				let mut t104: R<1> = t102;
				if any(&t103) {
					let t105 = ix_on(t103, t0);
					let t106 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t105, 120);
					let t107: R<1>;
					let t108 = bits(&t103);
					if t108.count_ones() <= 2 {
						let t109 = core::mem::transmute::<R<2>, [u32; 16]>(t106);
						let t110 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
						let mut t111 = [0u32; 8];
						let mut t112 = t108;
						while t112 != 0 {
							let j = t112.trailing_zeros() as usize;
							t112 &= t112 - 1;
							let t113 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t109[8 + j] as u64) << 32 | t109[j] as u64) as usize as *const u8, t110[j], 2u32);
							t111[j] = t113;
						}
						t107 = core::mem::transmute::<[u32; 8], R<1>>(t111);
					} else {
						t107 = i5fc9e3d704c246fd(l, lid0, t103, t106, x2, 2u32);
					}
					let t114: R<1> = R([vceqq_u32(t107[0], t8[0])]);
					t104 = R([vbslq_u32(t103[0], t114[0], t104[0])]);
				}
				let t115: R<1> = R([vandq_u32(t100[0], t104[0])]);
				{
					let t116 = Z1;
					res = R([vbslq_u32(t115[0], t116[0], res[0])]);
					live = R([vbicq_u32(live[0], t115[0])]);
				}
				let t117: R<1> = R([vandq_u32(t100[0], live[0])]);
				if any(&t117) {
					let t118 = if53c8b4404fcc523(l, lid0, t117, x0b, x0i, x1, x2, x7);
					let t119 = core::mem::transmute::<R<1>, [u32; 8]>(t117);
					for j in 0..8 { if t119[j] != 0 { core::ptr::copy(((t118.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x10.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
					let t120 = bits(&t117);
					if t120.count_ones() <= 2 {
						let t121 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
						let t122 = core::mem::transmute::<R<1>, [u32; 8]>(x8);
						let mut t123 = t120;
						while t123 != 0 {
							let j = t123.trailing_zeros() as usize;
							t123 &= t123 - 1;
							let t124: *const u8 = ((x10.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200));
							id0e1e64fd7711eec(l, lid0, (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)), t124, t121[j], t122[j]);
						}
					} else {
						ib4ca710456e16bb2(l, lid0, t117, x0b, x0i, x10.as_mut_ptr() as *const u8, 0u32, x2, x8);
					}
					let t125 = i2ea6c39812691e26(l, lid0, t117, x10.as_mut_ptr() as *const u8, 0u32);
					let t126: R<1> = R([vaddq_u32(t125[0], x9[0])]);
					res = R([vbslq_u32(t117[0], t126[0], res[0])]);
					live = R([vbicq_u32(live[0], t117[0])]);
				}
			}
		}
		if any(&live) {
			let t127 = ix_on(live, t0);
			let t128 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t127, 120);
			let t129: R<1>;
			let t130 = bits(&live);
			if t130.count_ones() <= 2 {
				let t131 = core::mem::transmute::<R<2>, [u32; 16]>(t128);
				let t132 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t133 = [0u32; 8];
				let mut t134 = t130;
				while t134 != 0 {
					let j = t134.trailing_zeros() as usize;
					t134 &= t134 - 1;
					let t135 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t131[8 + j] as u64) << 32 | t131[j] as u64) as usize as *const u8, t132[j], 2u32);
					t133[j] = t135;
				}
				t129 = core::mem::transmute::<[u32; 8], R<1>>(t133);
			} else {
				t129 = i5fc9e3d704c246fd(l, lid0, live, t128, x2, 2u32);
			}
			x11 = t129;
			let t136 = ix_on(live, t0);
			let t137 = ld_u64(x0b.wrapping_add(16u64 as usize) as *const u8, t136, 120);
			let t138: R<1>;
			let t139 = bits(&live);
			if t139.count_ones() <= 2 {
				let t140 = core::mem::transmute::<R<2>, [u32; 16]>(t137);
				let t141 = core::mem::transmute::<R<1>, [u32; 8]>(x2);
				let mut t142 = [0u32; 8];
				let mut t143 = t139;
				while t143 != 0 {
					let j = t143.trailing_zeros() as usize;
					t143 &= t143 - 1;
					let t144 = i096e30986a79374c(l, lid0, splat(u32::MAX), ((t140[8 + j] as u64) << 32 | t140[j] as u64) as usize as *const u8, t141[j], 3u32);
					t142[j] = t144;
				}
				t138 = core::mem::transmute::<[u32; 8], R<1>>(t142);
			} else {
				t138 = i5fc9e3d704c246fd(l, lid0, live, t137, x2, 3u32);
			}
			x12 = t138;
			let t145 = ix_on(live, t0);
			let t146 = ld_u64(x0b as *const u8, t145, 120);
			let t147: R<1>;
			let t148 = bits(&live);
			if t148.count_ones() <= 2 {
				let t149 = core::mem::transmute::<R<2>, [u32; 16]>(t146);
				let t150 = core::mem::transmute::<R<1>, [u32; 8]>(x11);
				let mut t151 = [0u32; 8];
				let mut t152 = t148;
				while t152 != 0 {
					let j = t152.trailing_zeros() as usize;
					t152 &= t152 - 1;
					let t153 = i938f9523f840a0f6(l, lid0, splat(u32::MAX), ((t149[8 + j] as u64) << 32 | t149[j] as u64) as usize as *const u8, t150[j]);
					t151[j] = vgetq_lane_u32::<0>(t153[0]);
				}
				t147 = core::mem::transmute::<[u32; 8], R<1>>(t151);
			} else {
				t147 = i488fa10261a77d8f(l, lid0, live, t146, x11);
			}
			x13 = t147;
			let t154 = ix_on(live, t0);
			let t155 = ld_u64(x0b.wrapping_add(8u64 as usize) as *const u8, t154, 120);
			let t156: R<1>;
			let t157 = bits(&live);
			if t157.count_ones() <= 2 {
				let t158 = core::mem::transmute::<R<2>, [u32; 16]>(t155);
				let t159 = core::mem::transmute::<R<1>, [u32; 8]>(x1);
				let mut t160 = [0u32; 8];
				let mut t161 = t157;
				while t161 != 0 {
					let j = t161.trailing_zeros() as usize;
					t161 &= t161 - 1;
					let t162 = ia7b8c25dc87fa410(l, lid0, splat(u32::MAX), ((t158[8 + j] as u64) << 32 | t158[j] as u64) as usize as *const u8, t159[j]);
					t160[j] = if t162 { u32::MAX } else { 0 };
				}
				t156 = core::mem::transmute::<[u32; 8], R<1>>(t160);
			} else {
				t156 = i9b718872bf565273(l, lid0, live, t155, x1);
			}
			let mut t163 = Z1;
			let t164: R<1> = R([vandq_u32(live[0], t156[0])]);
			let t165: R<1> = R([vbicq_u32(live[0], t156[0])]);
			{
				let t166 = splat((-1i32) as u32);
				t163 = R([vbslq_u32(t164[0], t166[0], t163[0])]);
			}
			{
				let t167 = splat(1i32 as u32);
				t163 = R([vbslq_u32(t165[0], t167[0], t163[0])]);
			}
			x14 = t163;
			let t168: R<1>;
			let t169 = bits(&live);
			if t169.count_ones() <= 2 {
				let mut t170 = [0u32; 8];
				let mut t171 = t169;
				while t171 != 0 {
					let j = t171.trailing_zeros() as usize;
					t171 &= t171 - 1;
					let t172 = idd44e0b624a00982(l, lid0, splat(u32::MAX), (x0b as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120)));
					t170[j] = vgetq_lane_u32::<0>(t172[0]);
				}
				t168 = core::mem::transmute::<[u32; 8], R<1>>(t170);
			} else {
				t168 = i6eba7e3af786765c(l, lid0, live, x0b, x0i);
			}
			x15 = t168;
			let t173: R<1>;
			let t174 = bits(&live);
			if t174.count_ones() <= 2 {
				let t175 = core::mem::transmute::<R<1>, [u32; 8]>(x14);
				let t176 = core::mem::transmute::<R<1>, [u32; 8]>(x15);
				let mut t177 = [0u32; 8];
				let mut t178 = t174;
				while t178 != 0 {
					let j = t178.trailing_zeros() as usize;
					t178 &= t178 - 1;
					let t179: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t180 = if9baf0ef4d8a2ea8(l, lid0, splat(u32::MAX), t179, t175[j] as i32, t176[j] != 0);
					t177[j] = if t180 { u32::MAX } else { 0 };
				}
				t173 = core::mem::transmute::<[u32; 8], R<1>>(t177);
			} else {
				t173 = ied8bc0491e164e28(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, x14, x15);
			}
			x16 = t173;
			let t181: R<1> = R([vreinterpretq_u32_s32(vnegq_s32(vreinterpretq_s32_u32(x14[0])))]);
			let t182: R<1>;
			let t183 = bits(&live);
			if t183.count_ones() <= 2 {
				let t184 = core::mem::transmute::<R<1>, [u32; 8]>(t181);
				let t185 = core::mem::transmute::<R<1>, [u32; 8]>(x15);
				let mut t186 = [0u32; 8];
				let mut t187 = t183;
				while t187 != 0 {
					let j = t187.trailing_zeros() as usize;
					t187 &= t187 - 1;
					let t188: *const u8 = (x0b.wrapping_add(40u64 as usize) as *const u8).wrapping_add((x0i.wrapping_add(j as u32) as usize).wrapping_mul(120));
					let t189 = if9baf0ef4d8a2ea8(l, lid0, splat(u32::MAX), t188, t184[j] as i32, t185[j] != 0);
					t186[j] = if t189 { u32::MAX } else { 0 };
				}
				t182 = core::mem::transmute::<[u32; 8], R<1>>(t186);
			} else {
				t182 = ied8bc0491e164e28(l, lid0, live, x0b.wrapping_add(40u64 as usize), x0i, t181, x15);
			}
			x17 = t182;
			let t190: R<1> = R([vceqq_u32(x12[0], t8[0])]);
			let t191: R<1> = R([vandq_u32(live[0], t190[0])]);
			if any(&t191) {
				let t192: R<1> = R([vceqq_u32(x11[0], t8[0])]);
				let t193: R<1> = R([vmvnq_u32(x17[0])]);
				let t194: R<1> = R([vorrq_u32(t192[0], t193[0])]);
				let t195: R<1> = R([vandq_u32(t191[0], t194[0])]);
				{
					let t196 = Z1;
					res = R([vbslq_u32(t195[0], t196[0], res[0])]);
					live = R([vbicq_u32(live[0], t195[0])]);
				}
				let t197: R<1> = R([vandq_u32(t191[0], live[0])]);
				if any(&t197) {
					let t198 = ix_on(t197, t0);
					let t199 = ld_u64(x0b as *const u8, t198, 120);
					let t200 = i834f346c3d6670a6(l, lid0, t197, t199, x11);
					let t201 = core::mem::transmute::<R<1>, [u32; 8]>(t197);
					for j in 0..8 { if t201[j] != 0 { core::ptr::copy(((t200.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)), ((x18.as_mut_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(200)) as *mut u8, 200); } }
					let t202 = i2ea6c39812691e26(l, lid0, t197, x18.as_mut_ptr() as *const u8, 0u32);
					res = R([vbslq_u32(t197[0], t202[0], res[0])]);
					live = R([vbicq_u32(live[0], t197[0])]);
				}
			}
			if any(&live) {
				let mut t203 = Z1;
				let t204: R<1> = R([vandq_u32(live[0], x16[0])]);
				let t205: R<1> = R([vbicq_u32(live[0], x16[0])]);
				if any(&t204) {
					let t206 = ix_on(t204, t0);
					let t207 = ld_u64(x0b as *const u8, t206, 120);
					let t208: R<1>;
					let t209 = bits(&t204);
					if t209.count_ones() <= 2 {
						let t210 = core::mem::transmute::<R<2>, [u32; 16]>(t207);
						let t211 = core::mem::transmute::<R<1>, [u32; 8]>(x12);
						let mut t212 = [0u32; 8];
						let mut t213 = t209;
						while t213 != 0 {
							let j = t213.trailing_zeros() as usize;
							t213 &= t213 - 1;
							let t214 = i938f9523f840a0f6(l, lid0, splat(u32::MAX), ((t210[8 + j] as u64) << 32 | t210[j] as u64) as usize as *const u8, t211[j]);
							t212[j] = vgetq_lane_u32::<0>(t214[0]);
						}
						t208 = core::mem::transmute::<[u32; 8], R<1>>(t212);
					} else {
						t208 = i488fa10261a77d8f(l, lid0, t204, t207, x12);
					}
					let t215: R<1> = R([vsubq_u32(t208[0], x13[0])]);
					t203 = R([vbslq_u32(t204[0], t215[0], t203[0])]);
				}
				{
					let t216 = Z1;
					t203 = R([vbslq_u32(t205[0], t216[0], t203[0])]);
				}
				x19 = t203;
				let t217: R<1> = R([vceqq_u32(x11[0], t8[0])]);
				let t218: R<1> = R([vmvnq_u32(x17[0])]);
				let t219: R<1> = R([vorrq_u32(t217[0], t218[0])]);
				let t220: R<1> = R([vandq_u32(live[0], t219[0])]);
				{
					res = R([vbslq_u32(t220[0], x19[0], res[0])]);
					live = R([vbicq_u32(live[0], t220[0])]);
				}
				if any(&live) {
					x20 = x12;
					let mut t221 = live;
					loop {
						let t222: R<1> = R([vcneq_u32(x20[0], t8[0])]);
						let t223: R<1> = R([vcneq_u32(x20[0], x11[0])]);
						let t224: R<1> = R([vandq_u32(t222[0], t223[0])]);
						t221 = R([vandq_u32(t221[0], t224[0])]);
						if !any(&t221) { break; }
						let t225 = ix_on(t221, t0);
						let t226 = ld_u64(x0b as *const u8, t225, 120);
						let t227 = i6822bfd85dc4834e(l, lid0, t221, t226, x20);
						let t228 = iota(0u32);
						let t229 = ix_on(t221, t228);
						let t230 = ld_u32((t227.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t229, 80);
						x20 = R([vbslq_u32(t221[0], t230[0], x20[0])]);
					}
					let t231: R<1> = R([vcneq_u32(x20[0], x11[0])]);
					let t232: R<1> = R([vandq_u32(live[0], t231[0])]);
					{
						let t233: R<1> = R([vaddq_u32(x19[0], x13[0])]);
						res = R([vbslq_u32(t232[0], t233[0], res[0])]);
						live = R([vbicq_u32(live[0], t232[0])]);
					}
					if any(&live) {
						x20 = x12;
						let mut t234 = live;
						loop {
							let t235: R<1> = R([vcneq_u32(x20[0], x11[0])]);
							t234 = R([vandq_u32(t234[0], t235[0])]);
							if !any(&t234) { break; }
							let t236 = ix_on(t234, t0);
							let t237 = ld_u64(x0b as *const u8, t236, 120);
							let t238 = i6822bfd85dc4834e(l, lid0, t234, t237, x20);
							let t239: R<1>;
							let t240 = bits(&t234);
							if t240.count_ones() <= 2 {
								let mut t241 = [0u32; 8];
								let mut t242 = t240;
								while t242 != 0 {
									let j = t242.trailing_zeros() as usize;
									t242 &= t242 - 1;
									let t243: *const u8 = ((t238.as_ptr() as *const u8) as *const u8).wrapping_add((0u32.wrapping_add(j as u32) as usize).wrapping_mul(80));
									let t244 = ib1c631c7e82f2595(l, lid0, splat(u32::MAX), t243);
									t241[j] = t244;
								}
								t239 = core::mem::transmute::<[u32; 8], R<1>>(t241);
							} else {
								t239 = i54e2521cc0e44927(l, lid0, t234, t238.as_ptr() as *const u8, 0u32);
							}
							let t245: R<1> = R([vaddq_u32(x19[0], t239[0])]);
							x19 = R([vbslq_u32(t234[0], t245[0], x19[0])]);
							let t246 = iota(0u32);
							let t247 = ix_on(t234, t246);
							x20 = ld_u32((t238.as_ptr() as *const u8).wrapping_add(52u64 as usize) as *const u8, t247, 80);
							let t248: R<1> = R([vandq_u32(t234[0], live[0])]);
						}
						res = R([vbslq_u32(live[0], x19[0], res[0])]);
						live = R([vbicq_u32(live[0], live[0])]);
					}
				}
			}
		}
	}
	res
}

/// `enc_field_bits`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if92f26b78b5905cb(l: &Launch, lid0: u32, k: R<1>, x0: u64, x1: u32, x2: u64, x3: u32) -> u64 {
	let mut x4: u64 = 0;
	let mut live = k;
	let mut res: u64 = 0;
	x4 = (x3 as u64).wrapping_mul(64u64);
	let mut t0: bool = x0 >= x4.wrapping_add(64u64);
	if !t0 {
		t0 = x0.wrapping_add(x1 as u64) <= x4;
	}
	if t0 {
		res = 0u64;
		return res;
	}
	let t1: u64;
	if ((x0) >= (x4)) {
		t1 = x2.wrapping_shl(((x0.wrapping_sub(x4) as u32) as u64) as u32);
	} else {
		t1 = x2.wrapping_shr(((x4.wrapping_sub(x0) as u32) as u64) as u32);
	}
	res = t1;
	return res;
}

/// `wv_find`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if94c15a786b4195e(l: &Launch, lid0: u32, k: R<1>, arg0: *const u8, x1: *const u8, x2: *const u8, x3: *const u8, x4: *const u8, x5: *const u8, x6: *const u8, x7: *const u8, x8: R<1>, x9: R<1>, x10: R<1>, x11: u32, x12: u32) -> R<1> {
	let mut x13: u32 = 0;
	let mut x15: u32 = 0;
	let [mut x14, mut x16] = [Z1; 2];
	let mut live = k;
	let mut res = Z1;
	if !any(&live) { return res; }
	x13 = (x7.wrapping_add(320usize) as *const u32).read_unaligned().wrapping_sub(1u32);
	let t0 = if73ab736a8697f02(l, lid0, live, arg0, x1, x2, x3, x4, x5, x6, x8, x9, x10);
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
			let t18 = i0de994a4de4f16ab(l, lid0, t15, arg0, x1, x2, x3, x4, x5, x6, x8, x9, x10, t17, x11, x12);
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

/// `sk_atomic_less`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if95734dc60f87a8b(l: &Launch, lid0: u32, k: R<1>, x0b: *const u8, x0i: R<1>) {
	let [mut x2, mut x3] = [Z1; 2];
	let mut x1 = Z2;
	let mut live = k;
	if !any(&live) { return; }
	let t0: R<1> = R([vshlq_n_u32::<2>(x0i[0])]);
	let t1: R<1> = R([vshrq_n_u32::<30>(x0i[0])]);
	let t2 = cat_w(t0, t1);
	let t3 = splat64(x0b as usize as u64) + t2;
	x1 = cat_w(lo(t3), hi(t3));
	x2 = lda_u32(x1, live);
	let mut t4 = live;
	loop {
		let t5 = Z1;
		let t6: R<1> = R([vcneq_u32(x2[0], t5[0])]);
		t4 = R([vandq_u32(t4[0], t6[0])]);
		if !any(&t4) { break; }
		let t7 = splat(1u32);
		let t8: R<1> = R([vsubq_u32(x2[0], t7[0])]);
		x3 = ifa235788f3a6c942(l, lid0, t4, x1, x2, t8);
		let t9: R<1> = R([vceqq_u32(x3[0], x2[0])]);
		let t10: R<1> = R([vandq_u32(t4[0], t9[0])]);
		{
			live = R([vbicq_u32(live[0], t10[0])]);
		}
		let t11: R<1> = R([vandq_u32(t4[0], live[0])]);
		if any(&t11) {
			x2 = x3;
		}
		let t12: R<1> = R([vandq_u32(t4[0], live[0])]);
		t4 = R([vandq_u32(t4[0], live[0])]);
	}
}

/// `po_added`.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if970ca69a8884664(l: &Launch, lid0: u32, k: R<1>, x0: *const u8, x1: u64, x2: u64) -> u64 {
    let a0: u64 = (x0 as *const u64).read_unaligned();
    let a1: u64 = (x0.wrapping_add(16usize) as *const u64).read_unaligned();
    let a2: u64 = (x0.wrapping_add(32usize) as *const u64).read_unaligned();
	let mut live = k;
	let mut res: u64 = 0;
	if !any(&live) { return res; }
	let t0 = i656208bb0ca58c3e(l, lid0, live, a0, 65536u64);
	let t1 = ic48619a771d6bc6f(l, lid0, live, t0, a1);
	let t2 = ib808d7228f9513aa(l, lid0, live, x2, t1);
	let t3 = ic48619a771d6bc6f(l, lid0, live, x1, t2);
	let t4 = i656208bb0ca58c3e(l, lid0, live, a2, 65536u64);
	res = ic48619a771d6bc6f(l, lid0, live, t3, t4);
	return res;
}

